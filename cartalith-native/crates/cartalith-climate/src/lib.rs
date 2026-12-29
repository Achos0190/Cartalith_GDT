//! temperature, wind, rainfall
//!
//! Ported in pipeline order starting Phase 1 (MVP_SCOPE.md).

use rayon::prelude::*;

pub mod geoid;
pub mod koppen;
pub mod tides;
pub mod windthrow;

// `smoothstep()` (reference HTML line 7569). One implementation, in
// `cartalith-jsmath` — this copy guarded a zero width but not a NaN one, and
// the reference's `||` is JS truthiness, which is falsy for both.
// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_cos, js_exp, js_hypot, js_pow, js_sin, smoothstep};
use cartalith_terrain::{bil_c, sample_arr};

/// This file's own Earth-default axial tilt (reference HTML line 5099) —
/// `insolationContrastK` is normalized to `1.0` here so `equatorTemp`/
/// `poleTemp` keep their exact existing meaning at Earth's default tilt.
const OBLIQUITY_REF_DEG: f64 = 23.4;

/// The P2 Legendre term `insolation_contrast_k` normalizes against: how far
/// axial tilt pushes annual-mean insolation contrast away from a non-tilted
/// planet's `-2.0` baseline. Shared, unexported helper — only meaningful
/// relative to `OBLIQUITY_REF_DEG`, never called with a raw result on its own.
fn obliquity_s2(tilt_deg: f64) -> f64 {
    let s = js_sin(tilt_deg * std::f64::consts::PI / 180.0);
    3.0 * s * s - 2.0
}

/// `insolationContrastK()` (reference HTML line 5101): the P2
/// energy-balance-model approximation of annual-mean insolation contrast
/// vs. axial tilt (North & Coakley 1979), normalized to `1.0` at Earth's
/// own 23.4° default.
fn insolation_contrast_k(tilt_deg: f64) -> f64 {
    obliquity_s2(tilt_deg) / obliquity_s2(OBLIQUITY_REF_DEG)
}

/// `rotationContrastK()` (reference HTML line 5105): a slower rotator's
/// weaker Coriolis constraint flattens the pole-equator gradient.
fn rotation_contrast_k(rotation_hours: f64) -> f64 {
    js_pow(24.0 / rotation_hours.max(1.0), 0.25)
}

/// `climEffectiveEquatorTemp()` (reference HTML line 5115): the one place
/// `equatorTemp`/`poleTemp`'s *contrast* is scaled by planet params —
/// `poleTemp` stays the fixed anchor, only the spread above it scales.
pub(crate) fn clim_effective_equator_temp(equator_temp: f64, pole_temp: f64, tilt_deg: f64, rotation_hours: f64) -> f64 {
    pole_temp + (equator_temp - pole_temp) * insolation_contrast_k(tilt_deg) * rotation_contrast_k(rotation_hours)
}

/// `metersPerUnit()` (reference HTML line 4951): converts the `[0,1]`
/// height field into real meters, anchored so `1.0 - seaLevel` (the
/// above-sea fraction of the field's range) maps to `peakM`.
pub(crate) fn meters_per_unit(peak_m: f64, sea_level: f64) -> f64 {
    let denom = 1.0 - sea_level;
    let denom = if denom == 0.0 { 1e-6 } else { denom };
    peak_m / denom
}

/// `latAt()` (reference HTML line 4965): world mode spans the whole
/// planet pole-to-pole; a region uses the configured `latN`/`latS` band.
/// `pub` for `cartalith-engine`'s geology stage (GF-1), which reads the same
/// latitude the climate does rather than a second copy of this formula.
pub fn lat_at(y: usize, gh: usize, world: bool, lat_n: f64, lat_s: f64) -> f64 {
    let denom = (gh.max(2) - 1) as f64;
    if world {
        90.0 - (y as f64 / denom) * 180.0
    } else {
        lat_n + (y as f64 / denom) * (lat_s - lat_n)
    }
}

/// Max additional cooling (°C) at full ice cover, strength 1 (reference
/// HTML line 5054).
const ALB_COOL: f64 = 9.0;

/// `applyCryosphereAlbedo()` (reference HTML lines 5055-5062): a 6-pass
/// damped relaxation toward a colder equilibrium wherever ice forms.
/// No-op when `k` isn't positive (`state.climate.albedo` defaults to `0`
/// — the app's own default path never runs this loop).
///
/// `temp` stays `f32` throughout, matching JS's `Float32Array` in place —
/// each pass's `temp[i]=...` rounds to `f32` on store, and the *next*
/// pass's `smoothstep(1,-6,temp[i])` reads that rounded value back, not
/// a full-precision running `f64`. `base` is captured once before any
/// pass runs (JS: `new Float32Array(temp)`, a snapshot) and never
/// re-rounded.
fn apply_cryosphere_albedo(temp: &mut [f32], k: f64) {
    // `!(k > 0.0)`, not `k <= 0.0`: JS's `!(k>0)` is true for NaN too
    // (NaN>0 is false), matching this project's NaN-safety convention
    // (cartalith-rust-conventions) of treating NaN as "off" rather than
    // panicking or silently running with it. `k <= 0.0` would flip that
    // — NaN<=0.0 is also false, so it would NOT early-return.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(k > 0.0) {
        return;
    }
    let base: Vec<f32> = temp.to_vec();
    for _ in 0..6 {
        // Each pass reads only `temp[i]`'s own previous value and the
        // frozen `base[i]` -- independent per cell within one pass, but
        // the 6 passes are sequential (each reads the previous pass's
        // output), same "parallel within, sequential across" shape as
        // `blur_coarse`'s multi-pass loop below.
        temp.par_iter_mut().enumerate().for_each(|(i, t)| {
            let ice = smoothstep(1.0, -6.0, *t as f64);
            let v = *t as f64 * 0.5 + (base[i] as f64 - k * ALB_COOL * ice) * 0.5;
            *t = v as f32;
        });
    }
}

/// The climate/planet parameters `computeTemperature()` reads off
/// `state.climate`/`state.planet`/`state.seaLevel` — bundled since
/// they're the formula's real tuning knobs, the same reasoning
/// `HeightParams` in `cartalith-terrain` uses.
pub struct ClimateParams {
    pub world: bool,
    pub lat_n: f64,
    pub lat_s: f64,
    pub pole_temp: f64,
    pub equator_temp: f64,
    pub tilt_deg: f64,
    pub rotation_hours: f64,
    pub lapse_rate: f64,
    pub g: f64,
    pub sea_level: f64,
    pub peak_m: f64,
    pub albedo_k: f64,
}

/// `computeTemperature()` (reference HTML lines 5119-5143), CPU path only
/// — GPU is unavailable headless and JS falls back to this exact code
/// when it is, or when a geoid/albedo is active (neither the shader
/// supports). Latitude-band base temperature, cooled by altitude above
/// sea level (lapse rate scaled by gravity), then optionally relaxed
/// toward a colder cryosphere equilibrium.
///
/// `geo_field` (the geoid's per-cell sea-level offset) is `None` here —
/// `buildGeoid` itself isn't ported yet, but `state.planet.geoid.enabled`
/// defaults to `false`, where JS's own `geoAt()` always returns `0`
/// anyway, so `None` matches the app's own default path exactly rather
/// than approximating it.
pub fn compute_temperature(
    gw: usize,
    gh: usize,
    field: &[f32],
    geo_field: Option<&[f32]>,
    p: &ClimateParams,
) -> Vec<f32> {
    let mpu = meters_per_unit(p.peak_m, p.sea_level);
    let eq_eff = clim_effective_equator_temp(p.equator_temp, p.pole_temp, p.tilt_deg, p.rotation_hours);
    let mut temp = vec![0f32; gw * gh];
    // Each output row is `f(input, y, x)` -- no cross-cell dependency,
    // rows independent, safe to parallelize per row.
    temp.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        let lat = lat_at(y, gh, p.world, p.lat_n, p.lat_s) * std::f64::consts::PI / 180.0;
        let t_sea = p.pole_temp + (eq_eff - p.pole_temp) * js_cos(lat).max(0.0);
        for (x, t) in row.iter_mut().enumerate() {
            let i = y * gw + x;
            let geo = geo_field.map_or(0.0, |g| g[i] as f64);
            let above_sea = ((field[i] as f64 - geo - p.sea_level).max(0.0)) * mpu;
            *t = (t_sea - p.lapse_rate * p.g * (above_sea / 1000.0)) as f32;
        }
    });
    apply_cryosphere_albedo(&mut temp, p.albedo_k);
    temp
}

// `Math.round` (ties toward `+Infinity`), from `cartalith-jsmath`.
use cartalith_jsmath::js_round;

/// `circulationCells()` (reference HTML lines 5299-5302): planet
/// rotation/size/gravity set how many latitude wind bands the planet
/// gets (a faster/smaller/lighter-gravity planet has stronger Coriolis
/// constraint → more, narrower cells). JS's `p.rotationHours||24` etc.
/// fall back on `0` (falsy in JS); mirrored here for `0.0` specifically.
fn circulation_cells(rotation_hours: f64, radius_rel: f64, g: f64) -> i32 {
    let rh = if rotation_hours != 0.0 { rotation_hours } else { 24.0 };
    let rr = if radius_rel != 0.0 { radius_rel } else { 1.0 };
    let gg = if g != 0.0 { g } else { 1.0 };
    let rel = (24.0 / rh) * rr / gg.sqrt();
    (js_round(3.0 * rel.sqrt()) as i32).clamp(1, 8)
}

/// `satCap()` (reference HTML line 5295): Clausius-Clapeyron-ish warm-air
/// moisture-holding capacity.
fn sat_cap(t: f64) -> f64 {
    0.16 * js_exp(0.058 * t)
}

/// How a coarse weather-grid field is brought up to the full grid: the three
/// places [`finish_weather_grid`] and [`apply_climate_moisture_correctors`]
/// sample the `ww x wh` grid at every full-resolution cell.
///
/// **Why it exists** (`TERRAIN_STREAK_SPIKE_2026-10-18.md`, a measurement
/// spike; owner, 2026-10-18, "measure a fix first"): bilinear reconstruction
/// is only C0 -- its gradient jumps on every coarse grid line -- so the
/// up-sampled rain field carries a square lattice of creases about
/// `gw / 240` cells apart, aligned with the axes (measured on the app's worlds
/// there; the earlier report's 1.69-2.02 axis-over-diagonal ratio on 314159).
/// A uniform cubic B-spline is C2 (de Boor, *A Practical Guide to Splines*,
/// 1978, ch. IX), so it has no crease to align.
///
/// **Who picks which (owner Ruling CM, 2026-10-18).** The shipped app runs
/// [`CoarseUpsample::CubicBSpline`] (`cartalith_engine::ClimateInputParams::
/// rain_bspline`, on in `cartalith-engine`'s `params::defaults()`); the parity
/// baseline (`WorldParams::defaults`, `js_reference`) and every JS golden run
/// [`CoarseUpsample::Bilinear`].
///
/// **What it must never do:** change [`CoarseUpsample::Bilinear`]'s numbers.
/// That arm calls [`bil_c`], the reference's `bilC`, by control flow, and every
/// public entry point that does not take this enum passes `Bilinear`
/// (`golden_parity_weather.rs` and every JS golden downstream of rain).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CoarseUpsample {
    /// The reference's `bilC`: every golden and the parity baseline.
    #[default]
    Bilinear,
    /// Uniform cubic B-spline over the 4 x 4 nodes around the sample: the
    /// shipped app's (Ruling CM). It is
    /// an approximating kernel applied to the node values directly (no
    /// prefilter), so it also smooths by the B-spline's own `[1, 4, 1] / 6`
    /// at the nodes -- a labelled judgement: the field is already three box
    /// blurs deep ([`finish_weather_grid`]), so the extra smoothing is small
    /// beside the lattice it removes.
    CubicBSpline,
}

/// [`bil_c`] or the cubic B-spline, by `up` -- the one dispatch point, so the
/// bilinear arm is the reference's expression and nothing else.
fn coarse_sample(a: &[f32], fx: f64, fy: f64, ww: usize, wh: usize, wrap_x: bool, up: CoarseUpsample) -> f64 {
    match up {
        CoarseUpsample::Bilinear => bil_c(a, fx, fy, ww, wh, wrap_x),
        CoarseUpsample::CubicBSpline => bspline_c(a, fx, fy, ww, wh, wrap_x),
    }
}

/// Uniform cubic B-spline sample of the coarse grid at `(fx, fy)` with
/// [`bil_c`]'s edge rules: `x` wraps when `wrap_x`, otherwise both axes clamp
/// (the outside node repeats the edge value). The weights are the standard
/// basis `(1-t)^3/6, (3t^3-6t^2+4)/6, (-3t^3+3t^2+3t+1)/6, t^3/6` (de Boor
/// 1978), which sum to 1 and are non-negative, so the result stays inside the
/// range of the 16 nodes it reads -- a rain field in `[0, 1]` stays there.
fn bspline_c(a: &[f32], fx: f64, fy: f64, ww: usize, wh: usize, wrap_x: bool) -> f64 {
    let fx = if wrap_x { ((fx % ww as f64) + ww as f64) % ww as f64 } else { fx.clamp(0.0, ww as f64 - 1.0) };
    let fy = fy.clamp(0.0, wh as f64 - 1.0);
    let (x0, y0) = (fx.floor() as i64, fy.floor() as i64);
    let w = |t: f64| -> [f64; 4] {
        let t2 = t * t;
        let t3 = t2 * t;
        [(1.0 - t).powi(3) / 6.0, (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0, (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0, t3 / 6.0]
    };
    let (wx, wy) = (w(fx - x0 as f64), w(fy - y0 as f64));
    let ix = |x: i64| -> usize { if wrap_x { x.rem_euclid(ww as i64) as usize } else { x.clamp(0, ww as i64 - 1) as usize } };
    let iy = |y: i64| -> usize { y.clamp(0, wh as i64 - 1) as usize };
    let mut s = 0.0;
    for (j, wyj) in wy.iter().enumerate() {
        let row = iy(y0 - 1 + j as i64) * ww;
        for (k, wxk) in wx.iter().enumerate() {
            s += wyj * wxk * a[row + ix(x0 - 1 + k as i64)] as f64;
        }
    }
    s
}

/// `blurCoarse()` (reference HTML line 5543): separable 3-tap box blur —
/// kills row/column banding without flattening large rain shadows the
/// way a wider Gaussian would. Mutates `a` in place, `passes` times.
fn blur_coarse(a: &mut [f32], ww: usize, wh: usize, wrap_x: bool, passes: i32) {
    let mut t = vec![0f32; a.len()];
    for _ in 0..passes {
        // Unlike `cartalith-terrain::gauss_blur`'s box_h/box_v, this 3-tap
        // blur reads its 3 neighbours directly per output cell (no
        // running-sum carried across the loop), so both passes are
        // trivially per-row/per-cell independent -- no row/column
        // restructuring needed, just parallelize the row chunks. The two
        // passes stay sequential (the second reads `t`, the first pass's
        // full output).
        t.par_chunks_mut(ww).enumerate().for_each(|(y, trow)| {
            for (x, tv) in trow.iter_mut().enumerate() {
                let xl = if wrap_x {
                    (x + ww - 1) % ww
                } else if x > 0 {
                    x - 1
                } else {
                    0
                };
                let xr = if wrap_x {
                    (x + 1) % ww
                } else if x < ww - 1 {
                    x + 1
                } else {
                    ww - 1
                };
                *tv = ((a[y * ww + xl] as f64 + a[y * ww + x] as f64 + a[y * ww + xr] as f64) / 3.0) as f32;
            }
        });
        a.par_chunks_mut(ww).enumerate().for_each(|(y, arow)| {
            let yu = if y > 0 { y - 1 } else { 0 };
            let yd = if y < wh - 1 { y + 1 } else { wh - 1 };
            for (x, av) in arow.iter_mut().enumerate() {
                *av = ((t[yu * ww + x] as f64 + t[y * ww + x] as f64 + t[yd * ww + x] as f64) / 3.0) as f32;
            }
        });
    }
}

/// Tuning knobs `deflectFlow()`'s own `opts` bag takes (reference HTML
/// line 5315-5319) — JS defaults noted per field; both call sites this
/// port has (`build_wind`'s terrain deflection) override them.
pub struct DeflectFlowParams {
    pub strength: f64,
    pub k1: f64,
    pub k2: f64,
    pub gap_k: f64,
    pub iterations: i32,
    pub block_blur: i32,
}

/// `deflectFlow()` (reference HTML lines 5315-5357): the component of
/// `(u,v)` pointing INTO rising `block` is reduced and redirected
/// tangentially along the block field's local contour, iterated with
/// light blending so the deflection propagates upstream of a ridge/
/// coastline rather than only appearing on top of it (linearised
/// hill-flow theory, Jackson & Hunt 1975). Gap/strait acceleration comes
/// from the block field's own Laplacian. Pure; shared by `build_wind`'s
/// terrain deflection and `compute_ocean_current`'s hard coastline (both
/// call sites in this file).
///
/// Every intermediate value here is `f64` arithmetic over `f32`-stored
/// inputs, rounded to `f32` only at each `Float32Array` write point
/// (`nu`/`nv`/`u`/`v`) — matching JS's own read-as-full-precision,
/// write-rounds-to-f32 typed-array semantics, the same discipline
/// `stamp_one_volcano` documents for the same reason.
pub fn deflect_flow(
    u0: &[f32],
    v0: &[f32],
    block0: &[f32],
    ww: usize,
    wh: usize,
    wrap_x: bool,
    p: &DeflectFlowParams,
) -> (Vec<f32>, Vec<f32>) {
    let n = ww * wh;
    let k1 = p.k1 * p.strength;
    let k2 = p.k2 * p.strength;
    let gap_k = p.gap_k * p.strength;

    let mut u: Vec<f32> = u0.to_vec();
    let mut v: Vec<f32> = v0.to_vec();
    let mut b: Vec<f32> = block0.to_vec();
    blur_coarse(&mut b, ww, wh, wrap_x, p.block_blur);

    let mut bgx = vec![0f32; n];
    let mut bgy = vec![0f32; n];
    let mut lap = vec![0f32; n];
    // Per-cell, fixed 3x3 read of the frozen (already-blurred) `b` --
    // independent across cells, safe to parallelize by row.
    bgx.par_chunks_mut(ww)
        .zip(bgy.par_chunks_mut(ww))
        .zip(lap.par_chunks_mut(ww))
        .enumerate()
        .for_each(|(y, ((bgx_row, bgy_row), lap_row))| {
            let xl_of = |x: usize| if wrap_x { (x + ww - 1) % ww } else if x > 0 { x - 1 } else { 0 };
            let xr_of = |x: usize| if wrap_x { (x + 1) % ww } else if x + 1 < ww { x + 1 } else { ww - 1 };
            let yu = if y > 0 { y - 1 } else { 0 };
            let yd = if y + 1 < wh { y + 1 } else { wh - 1 };
            for x in 0..ww {
                let xl = xl_of(x);
                let xr = xr_of(x);
                bgx_row[x] = ((b[y * ww + xr] as f64 - b[y * ww + xl] as f64) * 0.5) as f32;
                bgy_row[x] = ((b[yd * ww + x] as f64 - b[yu * ww + x] as f64) * 0.5) as f32;
                lap_row[x] = (b[y * ww + xl] as f64 + b[y * ww + xr] as f64 + b[yu * ww + x] as f64
                    + b[yd * ww + x] as f64
                    - 4.0 * b[y * ww + x] as f64) as f32;
            }
        });

    if p.strength > 0.0 {
        for _ in 0..p.iterations {
            // Each cell reads only its own index `i` of `u`/`v`/`bgx`/`bgy`
            // (frozen at the start of this iteration) -- independent per
            // cell, but the iterations themselves are sequential (each
            // reads the previous iteration's `u`/`v`).
            let mut nu = vec![0f32; n];
            let mut nv = vec![0f32; n];
            nu.par_iter_mut().zip(nv.par_iter_mut()).enumerate().for_each(|(i, (nu_i, nv_i))| {
                let dot = u[i] as f64 * bgx[i] as f64 + v[i] as f64 * bgy[i] as f64;
                if dot > 0.0 {
                    let gn = js_hypot(bgx[i] as f64, bgy[i] as f64) + 1e-6;
                    let nx = bgx[i] as f64 / gn;
                    let ny = bgy[i] as f64 / gn;
                    let rem = (k1 * dot).min(0.9 * dot);
                    let mut uu = u[i] as f64 - rem * nx;
                    let mut vv = v[i] as f64 - rem * ny;
                    let px = -ny;
                    let py = nx;
                    let sign = if u[i] as f64 * px + v[i] as f64 * py >= 0.0 { 1.0 } else { -1.0 };
                    let tang = k2 * dot;
                    uu += sign * tang * px;
                    vv += sign * tang * py;
                    *nu_i = uu as f32;
                    *nv_i = vv as f32;
                } else {
                    *nu_i = u[i];
                    *nv_i = v[i];
                }
            });
            let mut bu = nu.clone();
            let mut bv = nv.clone();
            blur_coarse(&mut bu, ww, wh, wrap_x, 1);
            blur_coarse(&mut bv, ww, wh, wrap_x, 1);
            u.par_iter_mut().zip(v.par_iter_mut()).enumerate().for_each(|(i, (u_i, v_i))| {
                *u_i = (nu[i] as f64 * 0.7 + bu[i] as f64 * 0.3) as f32;
                *v_i = (nv[i] as f64 * 0.7 + bv[i] as f64 * 0.3) as f32;
            });
        }
    }

    u.par_iter_mut().zip(v.par_iter_mut()).zip(lap.par_iter()).for_each(|((u_i, v_i), lap_i)| {
        let m = (1.0 + gap_k * *lap_i as f64 * 3.0).clamp(0.45, 2.4);
        let sp = js_hypot(*u_i as f64, *v_i as f64);
        if sp > 1e-6 {
            let t = sp * m;
            *u_i = (*u_i as f64 / sp * t) as f32;
            *v_i = (*v_i as f64 / sp * t) as f32;
        }
    });

    (u, v)
}

/// `buildWind()` (reference HTML lines 5464-5535). Prevailing latitude-band
/// winds (band count from `circulation_cells`), an optional pressure-
/// gradient + Coriolis perturbation from a smoothed temperature proxy
/// (warm = thermal low) when `tc` is supplied and `press_k > 0`, then —
/// when `elev` is supplied — `deflectFlow`'s terrain-deflection block
/// (mountains block/split flow, gaps/straits accelerate it) plus a
/// high-altitude thin-air damping term. `elev`/`sea_level` mirror JS's
/// `opts.elev`/`state.seaLevel`; every caller in this port supplies both
/// (`simulate_weather`'s own `eh` coarse elevation array), matching JS's
/// own v1.78 "no longer a toggle" default -- the only caller in the
/// reference that omits `opts.elev` is `currentWindField` (a debug-view
/// helper this port hasn't ported).
#[allow(clippy::too_many_arguments)]
fn build_wind(
    ww: usize,
    wh: usize,
    step: f64,
    tc: Option<&[f32]>,
    decl: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    wind_manual: bool,
    wind_dir_deg: f64,
    press_k: f64,
    rotation_hours: f64,
    elev: Option<(&[f32], f64)>,
) -> (Vec<f32>, Vec<f32>) {
    let n = ww * wh;
    let mut wx = vec![0f32; n];
    let mut wy = vec![0f32; n];
    let lat_of = |y: usize| -> f64 {
        if world {
            90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
        } else {
            lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (lat_s - lat_n)
        }
    };
    if !world && wind_manual {
        let rad = wind_dir_deg * std::f64::consts::PI / 180.0;
        let ux = (js_cos(rad) * step) as f32;
        let uy = (js_sin(rad) * step) as f32;
        wx.fill(ux);
        wy.fill(uy);
    } else {
        let cells = circulation_cells(rotation_hours, 1.0, 1.0);
        let band_w = 90.0 / cells as f64;
        wx.par_chunks_mut(ww).zip(wy.par_chunks_mut(ww)).enumerate().for_each(|(y, (wx_row, wy_row))| {
            let lat = lat_of(y);
            let a = (lat - decl).abs();
            let band = ((a / band_w).floor() as i32).min(cells - 1);
            let zx: f64 = if band % 2 == 0 { -1.0 } else { 1.0 };
            let tilt = if band == cells - 1 && band % 2 == 0 && cells > 1 {
                0.15
            } else {
                0.35
            };
            let my = if band % 2 == 0 {
                (if lat > 0.0 { 1.0 } else { -1.0 }) * tilt
            } else {
                (if lat > 0.0 { -1.0 } else { 1.0 }) * tilt
            };
            let l = js_hypot(zx, my);
            let l = if l == 0.0 { 1.0 } else { l };
            let ux = (zx / l * step) as f32;
            let uy = (my / l * step) as f32;
            wx_row.fill(ux);
            wy_row.fill(uy);
        });
    }
    let kp = press_k;
    if let Some(tc) = tc
        && kp > 0.0
    {
        let wrap_x = world;
        let p = cartalith_terrain::gauss_blur(tc, 2.0, ww, wh, wrap_x);
        let mut gx = vec![0f64; n];
        let mut gy = vec![0f64; n];
        let omega = 24.0 / if rotation_hours != 0.0 { rotation_hours } else { 24.0 };
        // Per-cell, fixed-neighbour read of the frozen pressure field `p`
        // -- independent across cells, parallel by row. `mx` becomes a
        // separate max-reduction below: max is associative/commutative for
        // real (non-NaN) values, so the reduced result is bit-identical to
        // the sequential running-max regardless of visitation order --
        // unlike a running sum, there's no rounding-order dependency.
        gx.par_chunks_mut(ww).zip(gy.par_chunks_mut(ww)).enumerate().for_each(|(y, (gx_row, gy_row))| {
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(wh - 1);
            let lat_r = lat_of(y) * std::f64::consts::PI / 180.0;
            let f = js_sin(lat_r) * omega;
            let geo_w = (((lat_r.abs() * 180.0 / std::f64::consts::PI) - 5.0) / 10.0).clamp(0.0, 1.0);
            for x in 0..ww {
                let xm = if wrap_x { (x + ww - 1) % ww } else { x.saturating_sub(1) };
                let xp = if wrap_x { (x + 1) % ww } else { (x + 1).min(ww - 1) };
                let d_pdx = -(p[y * ww + xp] as f64 - p[y * ww + xm] as f64) * 0.5;
                let d_pdy_s = -(p[yp * ww + x] as f64 - p[ym * ww + x] as f64) * 0.5;
                let (mut ux, mut uy) = (0.0f64, 0.0f64);
                if geo_w > 0.0 {
                    let inv = (if f < 0.0 { -1.0 } else { 1.0 }) / f.abs().max(0.25);
                    ux = inv * d_pdy_s * geo_w;
                    uy = -inv * d_pdx * geo_w;
                }
                let dgw = (1.0 - geo_w) * 1.5;
                ux += -d_pdx * dgw;
                uy += -d_pdy_s * dgw;
                gx_row[x] = ux;
                gy_row[x] = uy;
            }
        });
        let mx = gx
            .par_iter()
            .zip(gy.par_iter())
            .map(|(gxv, gyv)| js_hypot(*gxv, *gyv))
            .reduce(|| 1e-9f64, f64::max);
        let sc = (step * 0.8) / mx * kp;
        let cap = step * 1.8;
        wx.par_iter_mut().zip(wy.par_iter_mut()).enumerate().for_each(|(i, (wx_i, wy_i))| {
            let mut ux = *wx_i as f64 + gx[i] * sc;
            let mut uy = *wy_i as f64 + gy[i] * sc;
            let m = js_hypot(ux, uy);
            if m > cap {
                ux *= cap / m;
                uy *= cap / m;
            }
            *wx_i = ux as f32;
            *wy_i = uy as f32;
        });
    }
    // deflectFlow terrain-deflection block (reference HTML lines 5521-5535):
    // mountains block/split flow, gaps/straits accelerate it -- the one
    // physical mechanism the pressure/Coriolis step above never modeled
    // (it reacts to temperature, not real elevation).
    if let Some((elev, sea)) = elev {
        let mut block = vec![0f32; n];
        block.par_iter_mut().enumerate().for_each(|(i, b)| {
            let h = elev[i] as f64;
            let land = (((h - (sea - 0.02)) / 0.04).clamp(0.0, 1.0)) * 0.12;
            let mtn = ((h - (sea - 0.03)) / 0.43).clamp(0.0, 1.0);
            *b = (land + mtn).min(1.0) as f32;
        });
        let deflect_params = DeflectFlowParams { strength: 1.0, k1: 0.6, k2: 0.65, gap_k: 0.32, iterations: 16, block_blur: 2 };
        let (du, dv) = deflect_flow(&wx, &wy, &block, ww, wh, world, &deflect_params);
        wx.par_iter_mut().zip(wy.par_iter_mut()).enumerate().for_each(|(i, (wx_i, wy_i))| {
            // elevation-band damping: thin high-altitude air slows/
            // simplifies near-surface flow.
            let damp = 0.55 * (((elev[i] as f64 - (sea + 0.30)) / 0.32).clamp(0.0, 1.0));
            *wx_i = (du[i] as f64 * (1.0 - damp)) as f32;
            *wy_i = (dv[i] as f64 * (1.0 - damp)) as f32;
        });
    }
    (wx, wy)
}

/// The Wind debug view's own field (`u`/`v` plus the sampling grid and peak
/// speed), mirroring `currentWindField()` (reference HTML lines 5555-5569)
/// exactly: the same coarse `ww`×`wh` grid every other debug preview in this
/// port uses (`min(GW,240)`), a lapse-rate-cooled sea-level temperature
/// proxy (elevation above sea, no geoid term — this port has no geoid field,
/// `cartalith-engine`'s own `PlanetParams` doc comment already gives the
/// reasoning for why that's bit-identical to the reference's own
/// `geoidField` being absent), fed through the same [`build_wind`] the live
/// weather simulation uses.
///
/// **Deliberately uncached, matching the reference's own cost.**
/// `currentWindField()` is called fresh every render frame the Wind view is
/// active (`renderNow`'s own `dbg==='wind'` branch reads it, not a
/// once-per-pick cache) — this mirrors that, and every caller in this port
/// only calls it when the Wind debug view is actually selected, the same
/// "derive when picked, keep nothing after" rule [`ocean_sst_anomaly`] and
/// `cartalith_render::sample`'s own debug rasters already follow.
pub struct WindFieldResult {
    pub u: Vec<f32>,
    pub v: Vec<f32>,
    pub ww: usize,
    pub wh: usize,
    pub max_speed: f64,
}

/// Builds one [`WindFieldResult`] frame: ports `currentWindField()`
/// (reference HTML lines 5555-5569), so its own doc comment above (on the
/// return type) carries the citation and the deliberate no-cache rule this
/// function must keep. Long parameter list mirrors the reference's own
/// direct reads off `state.planet.*` — `#[allow]` rather than a params
/// struct so a caller can see every input at the call site during parity
/// review, per this port's existing convention for debug-view builders.
#[allow(clippy::too_many_arguments)]
pub fn current_wind_field(
    gw: usize,
    gh: usize,
    field: &[f32],
    sea: f64,
    peak_m: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    equator_temp: f64,
    pole_temp: f64,
    tilt_deg: f64,
    rotation_hours: f64,
    lapse_rate: f64,
    wind_manual: bool,
    wind_dir_deg: f64,
    press_k: f64,
) -> WindFieldResult {
    let ww = gw.min(240);
    let wh = (js_round(ww as f64 * gh as f64 / gw.max(1) as f64) as usize).max(2);
    let n = ww * wh;
    let step = 3.0;
    // `climEffectiveEquatorTemp()`/`metersPerUnit()` (reference HTML lines
    // 5115/4951) — the same two helpers `ocean_sst_anomaly` and
    // `cartalith_render::sample::FieldRefs::elevation_m` already use, not restated.
    let eq_eff = clim_effective_equator_temp(equator_temp, pole_temp, tilt_deg, rotation_hours);
    let mpu = peak_m / if (1.0 - sea) != 0.0 { 1.0 - sea } else { 1e-6 };

    let lat_of = |y: usize| -> f64 {
        if world {
            90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
        } else {
            lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (lat_s - lat_n)
        }
    };

    let mut tc = vec![0f32; n];
    let mut elev_c = vec![0f32; n];
    tc.par_chunks_mut(ww).zip(elev_c.par_chunks_mut(ww)).enumerate().for_each(|(y, (tc_row, elev_row))| {
        let lat_r = lat_of(y) * std::f64::consts::PI / 180.0;
        let t_sea = pole_temp + (eq_eff - pole_temp) * js_cos(lat_r).max(0.0);
        for x in 0..ww {
            let fx = x as f64 / (ww as f64 - 1.0) * (gw as f64 - 1.0);
            let fy = y as f64 / (wh as f64 - 1.0) * (gh as f64 - 1.0);
            let h = sample_arr(field, fx, fy, gw, gh);
            elev_row[x] = h as f32;
            tc_row[x] = (t_sea - lapse_rate * (h - sea).max(0.0) * mpu / 1000.0) as f32;
        }
    });

    let (u, v) = build_wind(
        ww, wh, step, Some(&tc), 0.0, world, lat_n, lat_s, wind_manual, wind_dir_deg, press_k, rotation_hours,
        Some((&elev_c, sea)),
    );
    let max_speed =
        u.par_iter().zip(v.par_iter()).map(|(&uu, &vv)| js_hypot(uu as f64, vv as f64)).reduce(|| 1e-6, f64::max);
    WindFieldResult { u, v, ww, wh, max_speed }
}

/// Tuning knobs `computeOceanCurrent()`'s own `opts` bag takes (reference
/// HTML lines 5368-5369) — this port's one call site (`ocean_sst_anomaly`)
/// passes JS's own defaults (an empty `{}` in JS resolves to
/// `gap_k: 0.4, iterations: 20, bend_k: 0.9, western: true`).
pub struct OceanCurrentParams {
    pub gap_k: f64,
    pub iterations: i32,
    pub bend_k: f64,
    pub western: bool,
    /// The depth, in units of height, from which the bottom no longer slows a current: [`SHELF`], or [`shelf_over`].
    pub shelf: f64,
}

/// The reference's own figure for [`OceanCurrentParams::shelf`] (`_clamp(depth/0.12,0,1)`, reference HTML line 5401), in units of height: 1 840 m on an ordinary map under a peak of 8 900 m.
pub const SHELF: f64 = 0.12;

/// [`OceanCurrentParams::shelf`] on a world with the level `sea`: the reference's figure, and where the floor is `settled`
/// ([`cartalith_terrain::sea_floor`]) as many metres as on an ordinary map. A settled sea at 0.84 is 0.065 units deep at the mean, so read by the
/// reference's figure the whole ocean was a shelf and its currents ran at half their speed, with the coasts they warm and cool.
#[must_use]
pub fn shelf_over(sea: f64, settled: bool) -> f64 {
    SHELF * cartalith_terrain::sea_floor::ordinary_unit(sea, settled)
}

/// A 2D ocean-current vector field (`u`/`v` zero on land) plus the ocean
/// mask `computeOceanCurrent` derived it against.
pub struct OceanCurrentResult {
    pub u: Vec<f32>,
    pub v: Vec<f32>,
    pub ocean: Vec<u8>,
}

/// `computeOceanCurrent()` (reference HTML lines 5368-5462): a genuine 2D
/// ocean-current vector field — Ekman-rotated (~25° right of wind in the
/// N hemisphere, left in the S; Ekman 1905) from the (terrain-deflected)
/// wind, run through `deflect_flow` again against a HARD coastline (vs.
/// wind's soft elevation ramp), then a continental-shelf friction term
/// (shallow water damps flow) and a western-intensification heuristic
/// (subtropical gyres pile transport on a basin's western edge — Sverdrup
/// 1947 / Stommel 1948). The heuristic is a distance-to-coast proxy, NOT a
/// solved beta-plane model — disclosed, not oversold, matching the
/// reference's own method notes. `u`/`v` are zero on land.
#[allow(clippy::too_many_arguments)]
pub fn compute_ocean_current(
    wx: &[f32],
    wy: &[f32],
    elev_c: &[f32],
    ww: usize,
    wh: usize,
    wrap_x: bool,
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    p: &OceanCurrentParams,
) -> OceanCurrentResult {
    let lat_of = |y: usize| -> f64 {
        if world {
            90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
        } else {
            lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (lat_s - lat_n)
        }
    };
    let n = ww * wh;
    let ang = 25.0 * std::f64::consts::PI / 180.0;
    let mut cu = vec![0f32; n];
    let mut cv = vec![0f32; n];
    let mut ocean = vec![0u8; n];
    let mut block = vec![0f32; n];
    // Per-cell, reads only `wx`/`wy`/`elev_c` at the same index -- rows
    // independent, safe to parallelize.
    cu.par_chunks_mut(ww)
        .zip(cv.par_chunks_mut(ww))
        .zip(ocean.par_chunks_mut(ww))
        .zip(block.par_chunks_mut(ww))
        .enumerate()
        .for_each(|(y, (((cu_row, cv_row), ocean_row), block_row))| {
            let lat = lat_of(y);
            let sgn = if lat >= 0.0 { 1.0 } else { -1.0 };
            let c_a = js_cos(ang * sgn);
            let s_a = js_sin(ang * sgn);
            for x in 0..ww {
                let i = y * ww + x;
                let is_ocean = (elev_c[i] as f64) < sea;
                ocean_row[x] = if is_ocean { 1 } else { 0 };
                block_row[x] = if is_ocean { 0.0 } else { 1.0 };
                if !is_ocean {
                    continue;
                }
                let ux = wx[i] as f64;
                let uy = wy[i] as f64;
                cu_row[x] = ((ux * c_a - uy * s_a) * 0.55) as f32;
                cv_row[x] = ((ux * s_a + uy * c_a) * 0.55) as f32;
            }
        });

    let deflect_params =
        DeflectFlowParams { strength: 1.0, k1: 0.7, k2: 0.85, gap_k: p.gap_k, iterations: p.iterations, block_blur: 6 };
    let (mut u_c, mut v_c) = deflect_flow(&cu, &cv, &block, ww, wh, wrap_x, &deflect_params);

    u_c.par_iter_mut().zip(v_c.par_iter_mut()).enumerate().for_each(|(i, (u_i, v_i))| {
        if ocean[i] == 0 {
            *u_i = 0.0;
            *v_i = 0.0;
            return;
        }
        let depth = sea - elev_c[i] as f64;
        let shelf = (depth / p.shelf).clamp(0.0, 1.0);
        *u_i = (*u_i as f64 * shelf) as f32;
        *v_i = (*v_i as f64 * shelf) as f32;
    });

    // Western-intensification heuristic: per-row west/east coast-distance
    // scan, a speed boost on whichever side is closer to open ocean, and a
    // poleward/equatorward bend derived from the same proximity terms.
    // `west_dist`'s own scan carries a running accumulator WITHIN one row
    // (same "per-row independent, within-row sequential" shape as
    // `cartalith-terrain::gauss_blur`'s box_h) -- parallelize by row.
    if p.western {
        let search_r = (ww as f64 * 0.28).max(10.0);
        u_c.par_chunks_mut(ww).zip(v_c.par_chunks_mut(ww)).enumerate().for_each(|(y, (u_row, v_row))| {
            let row_off = y * ww;
            let mut west_dist = vec![0f32; ww];
            let mut acc = search_r + 1.0;
            let passes = if wrap_x { 2 } else { 1 };
            for _ in 0..passes {
                #[allow(clippy::needless_range_loop)]
                for x in 0..ww {
                    let i = row_off + x;
                    acc = if (elev_c[i] as f64) >= sea { 0.0 } else { (acc + 1.0).min(search_r + 1.0) };
                    west_dist[x] = acc as f32;
                }
            }
            let lat_here = lat_of(y);
            let lat_next = lat_of((y + 1).min(wh - 1));
            let pole_sign = if lat_next.abs() >= lat_here.abs() { 1.0 } else { -1.0 };
            #[allow(clippy::needless_range_loop)]
            for x in 0..ww {
                let i = row_off + x;
                if ocean[i] == 0 {
                    continue;
                }
                let mut east_dist = search_r + 1.0;
                let mut s = 1usize;
                while (s as f64) <= search_r {
                    let xx = if wrap_x { (x + s) % ww } else { x + s };
                    if !wrap_x && xx >= ww {
                        break;
                    }
                    if (elev_c[row_off + xx] as f64) >= sea {
                        east_dist = s as f64;
                        break;
                    }
                    s += 1;
                }
                let wd = west_dist[x] as f64;
                if wd < east_dist {
                    let boost =
                        1.0 + 0.9 * (1.0 - wd / search_r).clamp(0.0, 1.0) * (east_dist / search_r).clamp(0.0, 1.0);
                    u_row[x] = (u_row[x] as f64 * boost) as f32;
                    v_row[x] = (v_row[x] as f64 * boost) as f32;
                }
                let w_bend = (1.0 - wd / search_r).clamp(0.0, 1.0) * (east_dist / search_r).clamp(0.0, 1.0);
                let e_bend = (1.0 - east_dist / search_r).clamp(0.0, 1.0) * (wd / search_r).clamp(0.0, 1.0);
                if w_bend > 0.0 || e_bend > 0.0 {
                    let sp = js_hypot(u_row[x] as f64, v_row[x] as f64);
                    v_row[x] = (v_row[x] as f64 + pole_sign * p.bend_k * (w_bend - 0.45 * e_bend) * sp) as f32;
                }
            }
        });
    }

    OceanCurrentResult { u: u_c, v: v_c, ocean }
}

/// `currentOceanField()` (reference HTML lines 5577-5598), minus its SST
/// term: the coarse ocean-current **vector** field the Ocean-currents debug
/// view previews — terrain-deflected [`build_wind`] at `decl = 0` (annual
/// mean) → Ekman-rotated [`compute_ocean_current`], on the same
/// `min(GW,240)`-wide coarse grid every other debug preview here uses.
///
/// Split out of [`ocean_sst_anomaly`] rather than copied beside it: the two
/// need byte-identical currents (the anomaly view and the animated-streak
/// overlay must agree about which way the Gulf Stream runs), and the
/// reference's own `currentOceanField` shipped a *different* answer to that
/// question for a whole version series because it was a second copy.
///
/// `u`/`v` are zero on land; `ocean` is the mask
/// [`compute_ocean_current`] derived them against. Uncached, like every
/// debug-view derivation in this port — callers only reach it while the
/// view is actually up.
#[allow(clippy::too_many_arguments)]
pub fn current_ocean_field(
    gw: usize,
    gh: usize,
    field: &[f32],
    ww: usize,
    wh: usize,
    wrap_x: bool,
    step: f64,
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    equator_temp: f64,
    pole_temp: f64,
    tilt_deg: f64,
    rotation_hours: f64,
    wind_manual: bool,
    wind_dir_deg: f64,
    press_k: f64,
    shelf: f64,
) -> OceanCurrentResult {
    let lat_of = |y: usize| -> f64 {
        if world {
            90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
        } else {
            lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (lat_s - lat_n)
        }
    };
    let nc = ww * wh;
    let eq_eff = clim_effective_equator_temp(equator_temp, pole_temp, tilt_deg, rotation_hours);
    let t_sea_at =
        |lat: f64| -> f64 { pole_temp + (eq_eff - pole_temp) * js_cos(lat * std::f64::consts::PI / 180.0).max(0.0) };

    // No lapse-rate cooling here, unlike `current_wind_field`'s own `tc` --
    // this is `currentOceanField()`'s flat sea-surface temperature (reference
    // line 5585, `tc[y*WW+x]=ts`), not the wind view's elevation-cooled air.
    let mut tc = vec![0f32; nc];
    tc.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        let ts = t_sea_at(lat_of(y)) as f32;
        row.fill(ts);
    });

    let mut elev_c = vec![0f32; nc];
    elev_c.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        for (x, ev) in row.iter_mut().enumerate() {
            let fx = x as f64 / (ww as f64 - 1.0) * (gw as f64 - 1.0);
            let fy = y as f64 / (wh as f64 - 1.0) * (gh as f64 - 1.0);
            *ev = sample_arr(field, fx, fy, gw, gh) as f32;
        }
    });

    let (wx, wy) = build_wind(
        ww,
        wh,
        step,
        Some(&tc),
        0.0,
        world,
        lat_n,
        lat_s,
        wind_manual,
        wind_dir_deg,
        press_k,
        rotation_hours,
        Some((&elev_c, sea)),
    );

    let cur_params = OceanCurrentParams { gap_k: 0.4, iterations: 20, bend_k: 0.9, western: true, shelf };
    compute_ocean_current(&wx, &wy, &elev_c, ww, wh, wrap_x, sea, world, lat_n, lat_s, &cur_params)
}

/// `oceanSSTAnomaly()` (reference HTML lines 5246-5268): wind-driven
/// ocean-current SST anomaly on the coarse weather grid — poleward
/// surface currents carry warm water poleward (warm anomaly), equatorward
/// flow brings cold upwelling (cold anomaly, Benguela/Peru → Atacama/
/// Namib). Returned as a coarse field so `simulate_weather` can fold it
/// into sea temperature BEFORE building winds (closing the real loop:
/// currents → SST → pressure/evaporation → winds → rainfall) and so
/// `apply_ocean_currents` can also use it as a post-hoc correction.
/// `geoidField` omitted, matching `compute_temperature`'s own reasoning —
/// `state.planet.geoid.enabled` defaults `false`.
#[allow(clippy::too_many_arguments)]
pub fn ocean_sst_anomaly(
    gw: usize,
    gh: usize,
    field: &[f32],
    ww: usize,
    wh: usize,
    wrap_x: bool,
    step: f64,
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    equator_temp: f64,
    pole_temp: f64,
    tilt_deg: f64,
    rotation_hours: f64,
    wind_manual: bool,
    wind_dir_deg: f64,
    press_k: f64,
    current_k: f64,
    shelf: f64,
) -> Vec<f32> {
    let lat_of = |y: usize| -> f64 {
        if world {
            90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
        } else {
            lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (lat_s - lat_n)
        }
    };
    let nc = ww * wh;
    let eq_eff = clim_effective_equator_temp(equator_temp, pole_temp, tilt_deg, rotation_hours);
    let t_sea_at =
        |lat: f64| -> f64 { pole_temp + (eq_eff - pole_temp) * js_cos(lat * std::f64::consts::PI / 180.0).max(0.0) };

    // The coarse-grid setup + `computeOceanCurrent` call this shares verbatim
    // with `currentOceanField()` lives in [`current_ocean_field`] -- ONE
    // function answering the question "what is the ocean current here",
    // rather than the two-copies-that-drift shape the reference's own
    // CHANGELOG keeps re-finding (its `currentOceanField` was a wind-`v`
    // stand-in until v1.78 precisely because it was a second copy).
    let cur = current_ocean_field(
        gw,
        gh,
        field,
        ww,
        wh,
        wrap_x,
        step,
        sea,
        world,
        lat_n,
        lat_s,
        equator_temp,
        pole_temp,
        tilt_deg,
        rotation_hours,
        wind_manual,
        wind_dir_deg,
        press_k,
        shelf,
    );

    let mut sst = vec![0f32; nc];
    sst.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        let lat = lat_of(y);
        let a_pole = lat.abs();
        let d_warm = t_sea_at((a_pole - 12.0).max(0.0)) - t_sea_at(lat);
        for (x, s) in row.iter_mut().enumerate() {
            let i = y * ww + x;
            if cur.ocean[i] == 0 {
                *s = 0.0;
                continue;
            }
            let vp = if lat >= 0.0 { -(cur.v[i] as f64) } else { cur.v[i] as f64 };
            let a = (current_k * (vp / step) * d_warm).clamp(-8.0, 8.0);
            *s = a as f32;
        }
    });

    cartalith_terrain::gauss_blur(&sst, js_round(ww as f64 * 0.04).max(2.0), ww, wh, wrap_x)
}

/// `applyOceanCurrents()` (reference HTML lines 5270-5288): the post-hoc
/// half of ocean-current coupling — folds `ocean_sst_anomaly`'s field
/// into `temperature` directly over ocean, and into `temperature`/
/// `rainfall` (coast-proximity-weighted, cold current → fog-dry coast,
/// warm → slightly wetter) over nearby land. Distinct from
/// `simulate_weather`'s own (optional) fold of the same anomaly into `tc`
/// *before* building winds — this one runs after, as
/// `refreshClimate()`'s own separate step.
#[allow(clippy::too_many_arguments)]
pub fn apply_ocean_currents(
    gw: usize,
    gh: usize,
    field: &[f32],
    temperature: &mut [f32],
    rainfall: &mut [f32],
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    equator_temp: f64,
    pole_temp: f64,
    tilt_deg: f64,
    rotation_hours: f64,
    wind_manual: bool,
    wind_dir_deg: f64,
    press_k: f64,
    current_k: f64,
    shelf: f64,
) {
    let ww = gw.min(240);
    let wh = (js_round(ww as f64 * gh as f64 / gw as f64) as usize).max(2);
    let wrap_x = world;
    let step = 3.0;

    let sst_b = ocean_sst_anomaly(
        gw,
        gh,
        field,
        ww,
        wh,
        wrap_x,
        step,
        sea,
        world,
        lat_n,
        lat_s,
        equator_temp,
        pole_temp,
        tilt_deg,
        rotation_hours,
        wind_manual,
        wind_dir_deg,
        press_k,
        current_k,
        shelf,
    );

    let mut c_mask = vec![0f32; ww * wh];
    c_mask.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        for (x, m) in row.iter_mut().enumerate() {
            let fx = x as f64 / (ww as f64 - 1.0) * (gw as f64 - 1.0);
            let fy = y as f64 / (wh as f64 - 1.0) * (gh as f64 - 1.0);
            if sample_arr(field, fx, fy, gw, gh) < sea {
                *m = 1.0;
            }
        }
    });
    let c_blur = cartalith_terrain::gauss_blur(&c_mask, js_round(ww as f64 * 0.05).max(2.0), ww, wh, wrap_x);

    // Full-resolution grid, per-cell: reads only the frozen coarse fields
    // (`sst_b`/`c_blur`) via bilinear sample, plus its own index of
    // `field`/`temperature`/`rainfall` -- independent across cells.
    temperature.par_chunks_mut(gw).zip(rainfall.par_chunks_mut(gw)).enumerate().for_each(
        |(y, (temp_row, rain_row))| {
            for x in 0..gw {
                let i = y * gw + x;
                let a = bil_c(
                    &sst_b,
                    x as f64 / (gw as f64 - 1.0) * (ww as f64 - 1.0),
                    y as f64 / (gh as f64 - 1.0) * (wh as f64 - 1.0),
                    ww,
                    wh,
                    wrap_x,
                );
                if (field[i] as f64) < sea {
                    temp_row[x] = (temp_row[x] as f64 + a) as f32;
                } else {
                    let prox = bil_c(
                        &c_blur,
                        x as f64 / (gw as f64 - 1.0) * (ww as f64 - 1.0),
                        y as f64 / (gh as f64 - 1.0) * (wh as f64 - 1.0),
                        ww,
                        wh,
                        wrap_x,
                    );
                    temp_row[x] = (temp_row[x] as f64 + a * prox * 0.6) as f32;
                    let dr = if a < 0.0 { a * prox * 0.10 } else { a * prox * 0.04 };
                    rain_row[x] = (rain_row[x] as f64 + dr).clamp(0.0, 1.0) as f32;
                }
            }
        },
    );
}

/// The climate parameters `simulate_weather` reads off
/// `state.climate`/`state.planet`/`state.seaLevel` — the formula's real
/// tuning knobs, same reasoning as `ClimateParams`/`HeightParams`.
pub struct WeatherParams {
    pub world: bool,
    pub lat_n: f64,
    pub lat_s: f64,
    pub pole_temp: f64,
    pub equator_temp: f64,
    pub tilt_deg: f64,
    pub rotation_hours: f64,
    pub lapse_rate: f64,
    pub sea_level: f64,
    pub peak_m: f64,
    pub wind_manual: bool,
    pub wind_dir_deg: f64,
    pub press_k: f64,
    pub ocean_hum: f64,
    pub evap: f64,
    pub ocean: f64,
    pub rain_k: f64,
    pub rain_dep: f64,
    pub bulk_evap: bool,
    /// Gates `build_wind`'s `deflectFlow` terrain-deflection block. JS has
    /// no equivalent flag -- v1.78 made this unconditional ("wind and
    /// current should always be coupled to terrain") -- so `false` here is
    /// this port's own deliberate deviation, not a JS default being
    /// mirrored. `deflect_flow` itself is now golden-verified
    /// (`golden_parity_deflect_flow.rs`, bit-exact against real JS output,
    /// three cases including custom knobs and world-wrap), and the wiring
    /// around it in `build_wind` (the `block` field, the `DeflectFlowParams`
    /// constants, the elevation-band damping combine) was checked
    /// line-for-line against reference HTML lines 5521-5535 and matches
    /// exactly. **Defaults `true` here since 2026-08-15**
    /// (`cartalith-engine`'s `WorldParams::defaults()`), matching JS's own
    /// unconditional (always-on) behaviour: `golden_parity_deflect_flow.rs`
    /// and the re-extracted `golden_parity_weather.rs`/`golden_parity_pipeline.rs`
    /// cover it on. `golden_parity_carve.rs` alone still pins it `false`
    /// explicitly, by choice (see that file), not by any remaining default.
    pub terrain_wind_deflection: bool,
    /// Gates folding `ocean_sst_anomaly` into `tc`/`sst_evap` before
    /// `build_wind` runs (reference HTML: `if(c.currents){...}` in
    /// `simulateWeather`'s own loop 2). JS's own default is `true`
    /// ("ocean currents ON by default... integrated into the weather sim
    /// before buildWind"); **this port has matched it since 2026-08-15**
    /// (`cartalith-engine`'s `WorldParams::defaults()`). Now fully
    /// verified: `compute_ocean_current` is golden-tested
    /// (`golden_parity_ocean_current.rs`, bit-exact, including the
    /// western-intensification heuristic -- disclosed as "a
    /// distance-to-coast proxy, not a solved beta-plane model," and
    /// confirmed to actually port that proxy correctly, not just disclose
    /// it); `ocean_sst_anomaly`/`apply_ocean_currents` themselves checked
    /// line-for-line against reference HTML lines 5246-5288 rather than
    /// separately golden-extracted (both read several globals in JS,
    /// unlike their now-parameterized Rust signatures, so a Node
    /// extraction would need the same generate()-driving technique
    /// `stampVolcanoesProvinces` used — direct comparison was enough here
    /// since both are short and every sub-call they make is independently
    /// verified). One deliberate, already-disclosed gap:
    /// `field[i]-geoAt(i)` (JS) vs. plain `field[i]` (this port) --
    /// correct at `state.planet.geoid.enabled`'s default `false`, same
    /// reasoning `compute_temperature` already documents. **Defaults `true`
    /// here since 2026-08-15**, matching JS: `golden_parity_ocean_current.rs`
    /// and the re-extracted `golden_parity_weather.rs` (its own
    /// `currents_case`) cover it on. `golden_parity_carve.rs` alone still
    /// pins it `false` explicitly, by choice, not by any remaining default.
    pub currents: bool,
    pub current_k: f64,
    /// [`OceanCurrentParams::shelf`] for these currents: [`shelf_over`] of this world.
    pub shelf: f64,
}

/// `simulateWeather()` (reference HTML lines 5670-5719) — `MVP_SCOPE.md`
/// point 6's rainfall half: evaporate over sea, advect moisture along
/// wind (semi-Lagrangian backtrace), precipitate on orographic lift +
/// convective excess, iterated `iters` times, then normalized against
/// the 82nd-percentile land rainfall.
///
/// Runs on a coarse grid (`min(gw,240)` wide) like the JS original, then
/// bilinear-samples back up to full resolution.
///
/// **Deferred, matching this port's established pattern** (documented,
/// not silently dropped — see `cartalith-native/docs/CHANGELOG.md`):
/// world-structure continental-interior dryness (consistent with every
/// other world-structure deferral in this port so far). Terrain wind
/// deflection (`build_wind`'s `deflectFlow` block) and ocean-current SST
/// folding (`ocean_sst_anomaly`) are both ported and reachable via
/// `p.terrain_wind_deflection`/`p.currents`; since 2026-08-15 both default
/// `true` here (`cartalith-engine`'s `WorldParams::defaults()`), matching
/// JS's own defaults (unconditional, and `true`, respectively) rather than
/// diverging from them — see their own doc comments
/// (`WeatherParams::terrain_wind_deflection`/
/// `WeatherParams::currents`) for the detail. `geoidField` is
/// also omitted, matching `compute_temperature`'s own reasoning — the
/// default `state.planet.geoid.enabled=false` never reads it either.
pub fn simulate_weather(
    gw: usize,
    gh: usize,
    field: &[f32],
    iters: i32,
    decl: f64,
    p: &WeatherParams,
) -> Vec<f32> {
    simulate_weather_with(gw, gh, field, iters, decl, p, CoarseUpsample::Bilinear)
}

/// [`simulate_weather`] with the final coarse-to-full reconstruction chosen by
/// `up` ([`CoarseUpsample`]). `Bilinear` is [`simulate_weather`] itself --
/// that function is this one's delegation, so the two cannot drift. Must never
/// be reached with anything but `Bilinear` from a golden; the shipped app
/// passes `CubicBSpline` (Ruling CM, `ClimateInputParams::rain_bspline`).
pub fn simulate_weather_with(
    gw: usize,
    gh: usize,
    field: &[f32],
    iters: i32,
    decl: f64,
    p: &WeatherParams,
    up: CoarseUpsample,
) -> Vec<f32> {
    let grid = build_weather_grid(gw, gh, field, decl, p);
    let ww = grid.ww;
    let wh = grid.wh;
    let wrap_x = grid.wrap_x;
    let sea = grid.sea;
    let n = ww * wh;
    let eh = &grid.eh;
    let tc = &grid.tc;
    let sst_evap = &grid.sst_evap;
    let wx = &grid.wx;
    let wy = &grid.wy;
    let step = grid.step;

    let mut w = grid.w_init.clone();
    let mut rain = vec![0f32; n];
    let dry = grid.dry;

    // Each of the 3 passes below is a "gather" over frozen input from the
    // *start* of this iteration (`w`/`w2` each pass reads are not written
    // by that same pass) -- independent per cell within one pass. The
    // `iters` iterations themselves stay sequential (each reads the
    // previous iteration's `w`), same "parallel within, sequential across"
    // shape as `deflect_flow`'s own iteration loop above.
    for _ in 0..iters {
        w.par_iter_mut().enumerate().for_each(|(i, w_i)| {
            if (eh[i] as f64) < sea {
                let cap = grid.ocean_hum.max(sat_cap(tc[i] as f64)) * 1.2;
                let mut e = grid.evap * sst_evap[i] as f64 * grid.ocean;
                if grid.bulk_evap {
                    let u = js_hypot(wx[i] as f64, wy[i] as f64) / step;
                    e *= (0.4 + 0.6 * u) * (1.0 - *w_i as f64 / cap).max(0.0);
                }
                *w_i = (*w_i as f64 + e).min(cap) as f32;
            }
        });
        if !wrap_x {
            let th = 0.15 * step;
            for y in 0..wh {
                let mut i = y * ww;
                if wx[i] as f64 > th && (w[i] as f64) < grid.ocean_hum {
                    w[i] = grid.ocean_hum as f32;
                }
                i = y * ww + ww - 1;
                if (wx[i] as f64) < -th && (w[i] as f64) < grid.ocean_hum {
                    w[i] = grid.ocean_hum as f32;
                }
            }
            for x in 0..ww {
                let mut i = x;
                if wy[i] as f64 > th && (w[i] as f64) < grid.ocean_hum {
                    w[i] = grid.ocean_hum as f32;
                }
                i = (wh - 1) * ww + x;
                if (wy[i] as f64) < -th && (w[i] as f64) < grid.ocean_hum {
                    w[i] = grid.ocean_hum as f32;
                }
            }
        }
        let mut w2 = vec![0f32; n];
        w2.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
            for (x, w2v) in row.iter_mut().enumerate() {
                let i = y * ww + x;
                *w2v = bil_c(&w, x as f64 - wx[i] as f64, y as f64 - wy[i] as f64, ww, wh, wrap_x) as f32;
            }
        });
        w.par_chunks_mut(ww).zip(rain.par_chunks_mut(ww)).enumerate().for_each(|(y, (w_row, rain_row))| {
            for x in 0..ww {
                let i = y * ww + x;
                if (eh[i] as f64) < sea {
                    w_row[x] = w2[i];
                    continue;
                }
                let ux = wx[i] as f64;
                let uy = wy[i] as f64;
                let l = js_hypot(ux, uy);
                let l = if l == 0.0 { 1.0 } else { l };
                let eh_up = bil_c(eh, x as f64 - ux / l, y as f64 - uy / l, ww, wh, wrap_x);
                let oro = w2[i] as f64 * (eh[i] as f64 - eh_up).max(0.0) * grid.rain_k * 9.0;
                let excess = (w2[i] as f64 - sat_cap(tc[i] as f64)).max(0.0);
                let conv = w2[i] as f64 * 0.05;
                let mut pr = (oro + excess * 0.6 + conv) * dry;
                if pr > w2[i] as f64 {
                    pr = w2[i] as f64;
                }
                w_row[x] = (w2[i] as f64 - pr) as f32;
                rain_row[x] = (rain_row[x] as f64 * 0.55 + pr * 0.45) as f32;
            }
        });
    }

    finish_weather_grid_with(eh, rain, ww, wh, wrap_x, sea, gw, gh, up)
}

/// Everything `simulate_weather` computes ONCE before its `iters` loop:
/// static per-cell fields (`eh`/`tc`/`sst_evap`), frozen wind (`wx`/`wy`,
/// `build_wind` runs once, not per-iteration), the loop's own initial `w`
/// state, and the scalar constants the loop body reads every iteration.
/// Extracted (`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 7) so a GPU-backed
/// caller (`cartalith-engine`, which already depends on both this crate and
/// `cartalith-gpu` — this crate itself stays GPU-dependency-free, matching
/// every other subsystem crate's convention) can run the same setup once
/// and feed it to `cartalith_gpu::simulate_weather_loop_gpu_with` instead of
/// the CPU loop below, without duplicating this setup logic. `simulate_weather`
/// itself now calls this directly — pure extraction, not a behavior change;
/// every existing golden-parity test for this function must still pass
/// completely unmodified.
pub struct WeatherGrid {
    pub eh: Vec<f32>,
    pub tc: Vec<f32>,
    pub sst_evap: Vec<f32>,
    pub wx: Vec<f32>,
    pub wy: Vec<f32>,
    /// The loop's `w` state before iteration 0 (`ocean_hum` over sea, 0.10
    /// over land) — GPU callers upload this as-is; the CPU loop clones it.
    pub w_init: Vec<f32>,
    pub ww: usize,
    pub wh: usize,
    pub wrap_x: bool,
    pub sea: f64,
    pub ocean_hum: f64,
    pub evap: f64,
    pub ocean: f64,
    pub rain_k: f64,
    pub dry: f64,
    pub step: f64,
    pub bulk_evap: bool,
}

/// The `simulate_weather` setup half described on [`WeatherGrid`]: builds the
/// coarse elevation/temperature/evaporation fields, optionally folds the
/// ocean-current SST anomaly into sea temperature before wind (`p.currents`),
/// runs `build_wind` once, and seeds the loop's initial humidity state. Must
/// stay side-effect-free and produce byte-identical output to the inlined
/// setup `simulate_weather` used before this extraction — every existing
/// golden-parity test for `simulate_weather` is the check for that.
pub fn build_weather_grid(gw: usize, gh: usize, field: &[f32], decl: f64, p: &WeatherParams) -> WeatherGrid {
    let sea = p.sea_level;
    let mpu = meters_per_unit(p.peak_m, p.sea_level);
    let decl_r = decl * std::f64::consts::PI / 180.0;
    let ww = gw.min(240);
    let wh = ((ww as f64 * gh as f64 / gw as f64).round() as usize).max(2);
    let wrap_x = p.world;
    let n = ww * wh;
    let step = 3.0f64;

    let mut eh = vec![0f32; n];
    let mut tc = vec![0f32; n];
    let mut sst_evap = vec![0f32; n];
    let eq_eff = clim_effective_equator_temp(p.equator_temp, p.pole_temp, p.tilt_deg, p.rotation_hours);
    eh.par_chunks_mut(ww)
        .zip(tc.par_chunks_mut(ww))
        .zip(sst_evap.par_chunks_mut(ww))
        .enumerate()
        .for_each(|(y, ((eh_row, tc_row), sst_row))| {
            let lat = (if p.world {
                90.0 - (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * 180.0
            } else {
                p.lat_n + (y as f64 / (wh.max(1) as f64 - 1.0).max(1.0)) * (p.lat_s - p.lat_n)
            }) * std::f64::consts::PI
                / 180.0;
            let t_sea = p.pole_temp + (eq_eff - p.pole_temp) * js_cos(lat - decl_r).max(0.0);
            let ev_f = 0.2 + 0.8 * ((t_sea + 2.0) / 30.0).clamp(0.0, 1.0);
            for x in 0..ww {
                let fx = x as f64 / (ww as f64 - 1.0) * (gw as f64 - 1.0);
                let fy = y as f64 / (wh as f64 - 1.0) * (gh as f64 - 1.0);
                let h = sample_arr(field, fx, fy, gw, gh);
                eh_row[x] = h as f32;
                tc_row[x] = (t_sea - p.lapse_rate * ((h - sea).max(0.0) * mpu / 1000.0)) as f32;
                sst_row[x] = ev_f as f32;
            }
        });

    // Loop 2 (docs/research/system-coupling-audit.md §2): fold the
    // wind-driven SST anomaly into the sea temperature BEFORE building
    // winds, so warm currents -> lower pressure + more evaporation ->
    // wetter downwind, cold currents -> drier.
    if p.currents {
        let an = ocean_sst_anomaly(
            gw,
            gh,
            field,
            ww,
            wh,
            wrap_x,
            step,
            sea,
            p.world,
            p.lat_n,
            p.lat_s,
            p.equator_temp,
            p.pole_temp,
            p.tilt_deg,
            p.rotation_hours,
            p.wind_manual,
            p.wind_dir_deg,
            p.press_k,
            p.current_k,
            p.shelf,
        );
        tc.par_iter_mut().zip(sst_evap.par_iter_mut()).enumerate().for_each(|(i, (tc_i, sst_i))| {
            if (eh[i] as f64) < sea {
                *tc_i = (*tc_i as f64 + an[i] as f64) as f32;
                *sst_i = (0.2 + 0.8 * ((*tc_i as f64 + 2.0) / 30.0).clamp(0.0, 1.0)) as f32;
            }
        });
    }

    let (wx, wy) = build_wind(
        ww,
        wh,
        step,
        Some(&tc),
        decl,
        p.world,
        p.lat_n,
        p.lat_s,
        p.wind_manual,
        p.wind_dir_deg,
        p.press_k,
        p.rotation_hours,
        if p.terrain_wind_deflection { Some((&eh, sea)) } else { None },
    );

    let mut w_init = vec![0f32; n];
    w_init.par_iter_mut().enumerate().for_each(|(i, w)| {
        *w = if (eh[i] as f64) < sea { p.ocean_hum as f32 } else { 0.10 };
    });
    let dry = 0.4 + p.rain_dep;

    WeatherGrid {
        eh,
        tc,
        sst_evap,
        wx,
        wy,
        w_init,
        ww,
        wh,
        wrap_x,
        sea,
        ocean_hum: p.ocean_hum,
        evap: p.evap,
        ocean: p.ocean,
        rain_k: p.rain_k,
        dry,
        step,
        bulk_evap: p.bulk_evap,
    }
}

/// The `iters` loop's own final `w`/`rain` state (coarse `ww`x`wh` grid) ->
/// `simulate_weather`'s real return value: a 3-pass box blur to kill
/// row/column banding, normalize against the 82nd-percentile land rainfall,
/// bilinear-upsample to the full `gw`x`gh` resolution. Identical whichever
/// path (CPU loop or GPU kernel) produced `rain`/`eh` — this function
/// doesn't know or care which.
#[allow(clippy::too_many_arguments)]
pub fn finish_weather_grid(eh: &[f32], rain: Vec<f32>, ww: usize, wh: usize, wrap_x: bool, sea: f64, gw: usize, gh: usize) -> Vec<f32> {
    finish_weather_grid_with(eh, rain, ww, wh, wrap_x, sea, gw, gh, CoarseUpsample::Bilinear)
}

/// [`finish_weather_grid`] with the up-sample chosen by `up`
/// ([`CoarseUpsample`]). `Bilinear` is that function exactly (it delegates
/// here). Only the final up-sample changes: the blur and the 82nd-percentile
/// normalisation read the coarse grid and are the same either way.
#[allow(clippy::too_many_arguments)]
pub fn finish_weather_grid_with(eh: &[f32], mut rain: Vec<f32>, ww: usize, wh: usize, wrap_x: bool, sea: f64, gw: usize, gh: usize, up: CoarseUpsample) -> Vec<f32> {
    let n = ww * wh;
    debug_assert_eq!(eh.len(), n);
    debug_assert_eq!(rain.len(), n);
    blur_coarse(&mut rain, ww, wh, wrap_x, 3);

    let mut land: Vec<f32> = (0..n).filter(|&i| (eh[i] as f64) >= sea).map(|i| rain[i]).collect();
    // NaN-safety: rain values are bounded, physically-derived quantities
    // (never NaN in practice); total_cmp is the panic-free choice anyway.
    land.sort_by(|a, b| a.total_cmp(b));
    let reference = if land.is_empty() {
        1e-6
    } else {
        let idx = ((land.len() as f64 * 0.82).floor() as usize).min(land.len() - 1);
        (land[idx] as f64).max(1e-6)
    };

    let mut rain_field = vec![0f32; gw * gh];
    rain_field.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        for (x, rf) in row.iter_mut().enumerate() {
            let r = coarse_sample(
                &rain,
                x as f64 / (gw as f64 - 1.0) * (ww as f64 - 1.0),
                y as f64 / (gh as f64 - 1.0) * (wh as f64 - 1.0),
                ww,
                wh,
                wrap_x,
                up,
            );
            let moisture = (r / reference).min(1.0);
            *rf = moisture as f32;
        }
    });
    rain_field
}

/// `applyClimateMoistureCorrectors()` (reference HTML lines 5188-5225) —
/// **unconditional**, unlike `applyOceanCurrents` (ported as
/// `compute_ocean_current`/`apply_ocean_currents`, gated on
/// `p.climate.currents`, defaulting `true` since 2026-08-15) and
/// `computeSeasons` (gated on `state.climate.seasons`, not yet ported):
/// `refreshClimate()` always runs this after `simulateWeather()`, so it's
/// part of the MVP's default rainfall path, not a stretch-goal deferral.
///
/// Three sequential, in-place corrections to `rain` (each sees the
/// previous one's already-written values, same as JS mutating the one
/// `rainField` array through all three passes):
/// 1. **Coastal proximity** — blur an ocean mask on the coarse weather
///    grid, add up to +0.38 near coastlines (wind-driven advection alone
///    under-wets the immediate coast).
/// 2. **River moisture corridors** — max-pool `flow_field` onto the same
///    coarse grid (a bilinear sample alone would miss narrow single-cell
///    rivers), blur, add up to +0.38 along them.
/// 3. **Latitude climate zones** — sharpens the ITCZ wet belt (±15°) and
///    subtropical dry belt (28°±13°) beyond what 2-D wind advection
///    reaches on its own (no vertical subsidence in this model).
///
/// `geo_field` omitted for the same reason `compute_temperature` omits
/// it: `state.planet.geoid.enabled` defaults `false`, where JS's
/// `geoAt()` always returns `0` anyway.
#[allow(clippy::too_many_arguments)]
pub fn apply_climate_moisture_correctors(
    gw: usize,
    gh: usize,
    field: &[f32],
    flow_field: &[f32],
    rain: &mut [f32],
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    zonal_k: f64,
) {
    apply_climate_moisture_correctors_with(gw, gh, field, flow_field, rain, sea, world, lat_n, lat_s, zonal_k, CoarseUpsample::Bilinear);
}

/// [`apply_climate_moisture_correctors`] with its two coarse-grid boosts (the
/// coastal and the river-corridor one) up-sampled by `up` ([`CoarseUpsample`]).
/// `Bilinear` is that function exactly (it delegates here); the latitude pass
/// reads no coarse grid and is the same either way.
#[allow(clippy::too_many_arguments)]
pub fn apply_climate_moisture_correctors_with(
    gw: usize,
    gh: usize,
    field: &[f32],
    flow_field: &[f32],
    rain: &mut [f32],
    sea: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    zonal_k: f64,
    up: CoarseUpsample,
) {
    let n = gw * gh;
    let ww = gw.min(240);
    let wh = (js_round(ww as f64 * gh as f64 / gw as f64) as usize).max(2);
    let nc = ww * wh;
    let wrap_x = world;

    let field_c = |x: usize, y: usize| -> f64 {
        sample_arr(
            field,
            x as f64 / (ww as f64 - 1.0) * (gw as f64 - 1.0),
            y as f64 / (wh as f64 - 1.0) * (gh as f64 - 1.0),
            gw,
            gh,
        )
    };

    // 1. coastal proximity
    let mut c_mask = vec![0f32; nc];
    c_mask.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        for (x, m) in row.iter_mut().enumerate() {
            if field_c(x, y) < sea {
                *m = 1.0;
            }
        }
    });
    let c_blur = cartalith_terrain::gauss_blur(&c_mask, js_round(ww as f64 * 0.06), ww, wh, wrap_x);
    // Each of the three correction passes below writes `rain[i]` reading
    // only its own previous value plus a frozen coarse-grid bilinear
    // sample -- independent per cell within a pass. The three passes stay
    // sequential relative to each other (each reads the previous pass's
    // `rain` writes), matching JS's own single-array three-pass mutation.
    rain.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        for (x, r) in row.iter_mut().enumerate() {
            let i = y * gw + x;
            if (field[i] as f64) < sea {
                continue;
            }
            let boost = coarse_sample(
                &c_blur,
                x as f64 / (gw as f64 - 1.0) * (ww as f64 - 1.0),
                y as f64 / (gh as f64 - 1.0) * (wh as f64 - 1.0),
                ww,
                wh,
                wrap_x,
                up,
            ) * 0.38;
            *r = ((*r as f64 + boost).min(1.0)) as f32;
        }
    });

    // 2. river moisture corridors
    let f_th = n as f64 * 0.0004;
    // Max is associative/commutative for real values -- a parallel
    // reduction gives the exact same result as the sequential running-max,
    // same reasoning `build_wind`'s own `mx` reduction above uses.
    let f_max = flow_field.par_iter().map(|&f| f as f64).reduce(|| 1e-6f64, f64::max);
    let step = (1usize).max((gw as f64 / ww as f64).ceil() as usize);
    let mut r_mask = vec![0f32; nc];
    r_mask.par_chunks_mut(ww).enumerate().for_each(|(y, row)| {
        for (x, rm) in row.iter_mut().enumerate() {
            let x0 = (x as f64 / ww as f64 * (gw as f64 - 1.0)) as usize;
            let y0 = (y as f64 / wh as f64 * (gh as f64 - 1.0)) as usize;
            let mut mx = 0f64;
            for dy in 0..step {
                for dx in 0..step {
                    let nx_ = (x0 + dx).min(gw - 1);
                    let ny_ = (y0 + dy).min(gh - 1);
                    let fl = flow_field[ny_ * gw + nx_] as f64;
                    if fl > mx {
                        mx = fl;
                    }
                }
            }
            if mx > f_th {
                *rm = ((mx - f_th) / (f_max * 0.04)).min(1.0) as f32;
            }
        }
    });
    let r_blur = cartalith_terrain::gauss_blur(&r_mask, js_round(ww as f64 * 0.012).max(2.0), ww, wh, false);
    rain.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        for (x, r) in row.iter_mut().enumerate() {
            let i = y * gw + x;
            if (field[i] as f64) < sea {
                continue;
            }
            let boost = coarse_sample(
                &r_blur,
                x as f64 / (gw as f64 - 1.0) * (ww as f64 - 1.0),
                y as f64 / (gh as f64 - 1.0) * (wh as f64 - 1.0),
                ww,
                wh,
                false,
                up,
            ) * 0.38;
            *r = ((*r as f64 + boost).min(1.0)) as f32;
        }
    });

    // 3. latitude climate zones
    let (lat_top, lat_bot) = if world { (90.0, -90.0) } else { (lat_n, lat_s) };
    rain.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        let lat = lat_top - (lat_top - lat_bot) * y as f64 / (gh as f64 - 1.0);
        let abs_lat = lat.abs();
        let itcz = (1.0 - abs_lat / 15.0).max(0.0) * 0.22 * zonal_k;
        let sub_dry = (1.0 - (abs_lat - 28.0).abs() / 13.0).max(0.0) * 0.30 * zonal_k;
        for (x, r) in row.iter_mut().enumerate() {
            let i = y * gw + x;
            if (field[i] as f64) < sea {
                continue;
            }
            *r = ((*r as f64 + itcz - sub_dry).clamp(0.0, 1.0)) as f32;
        }
    });
}

/// Non-golden-parity checks for functions this crate exposes that have no
/// direct JS `vm`-extraction fixture of their own (the Wind debug view's own
/// composition of already golden-tested pieces).
#[cfg(test)]
mod tests {
    use super::*;

    /// This crate's own `bil_c` until step X1 of `REFACTOR_PLAN.md`, kept test-only as the oracle. It must never be
    /// changed to follow the shared one.
    fn old_bil_c(a: &[f32], fx: f64, fy: f64, ww: usize, wh: usize, wrap_x: bool) -> f64 {
        let fx = if wrap_x {
            ((fx % ww as f64) + ww as f64) % ww as f64
        } else {
            fx.clamp(0.0, ww as f64 - 1.0)
        };
        let fy = fy.clamp(0.0, wh as f64 - 1.0);
        let x0 = fx as i64;
        let y0 = fy as i64;
        let x1 = if x0 + 1 >= ww as i64 {
            if wrap_x { 0 } else { ww as i64 - 1 }
        } else {
            x0 + 1
        };
        let y1 = (y0 + 1).min(wh as i64 - 1);
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        let (x0, x1, y0, y1) = (x0 as usize, x1 as usize, y0 as usize, y1 as usize);
        let top = a[y0 * ww + x0] as f64 * (1.0 - tx) + a[y0 * ww + x1] as f64 * tx;
        let bot = a[y1 * ww + x0] as f64 * (1.0 - tx) + a[y1 * ww + x1] as f64 * tx;
        top * (1.0 - ty) + bot * ty
    }

    /// This crate's own `sample_arr` until step X1; as [`old_bil_c`].
    fn old_sample_arr(a: &[f32], fx: f64, fy: f64, gw: usize, gh: usize) -> f64 {
        let fx = fx.clamp(0.0, gw as f64 - 1.0);
        let fy = fy.clamp(0.0, gh as f64 - 1.0);
        let x0 = fx as i64;
        let y0 = fy as i64;
        let x1 = if x0 < gw as i64 - 1 { x0 + 1 } else { x0 };
        let y1 = if y0 < gh as i64 - 1 { y0 + 1 } else { y0 };
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        let (x0, x1, y0, y1) = (x0 as usize, x1 as usize, y0 as usize, y1 as usize);
        let top = a[y0 * gw + x0] as f64 * (1.0 - tx) + a[y0 * gw + x1] as f64 * tx;
        let bot = a[y1 * gw + x0] as f64 * (1.0 - tx) + a[y1 * gw + x1] as f64 * tx;
        top * (1.0 - ty) + bot * ty
    }

    /// The map renderer's own `sample_arr` (`cartalith-render`'s `render.rs`) until step X1; as [`old_bil_c`].
    fn old_render_sample_arr(a: &[f32], fx: f64, fy: f64, gw: usize, gh: usize) -> f64 {
        let fx = if fx < 0.0 {
            0.0
        } else if fx > (gw - 1) as f64 {
            (gw - 1) as f64
        } else {
            fx
        };
        let fy = if fy < 0.0 {
            0.0
        } else if fy > (gh - 1) as f64 {
            (gh - 1) as f64
        } else {
            fy
        };
        let x0 = fx as usize;
        let y0 = fy as usize;
        let x1 = if x0 < gw - 1 { x0 + 1 } else { x0 };
        let y1 = if y0 < gh - 1 { y0 + 1 } else { y0 };
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        (a[y0 * gw + x0] as f64 * (1.0 - tx) + a[y0 * gw + x1] as f64 * tx) * (1.0 - ty)
            + (a[y1 * gw + x0] as f64 * (1.0 - tx) + a[y1 * gw + x1] as f64 * tx) * ty
    }

    /// Protects: the one corner sampler (`cartalith_terrain::bil_c`) and its form without the wrap (`sample_arr`) give
    /// the bits of the three copies they replaced, for every input a caller can give: grids one cell wide or high,
    /// positions on a cell, between cells, on and past each edge, `-0.0`, NaN and the infinities, and a field that
    /// holds NaN and the infinities itself (there "equal" is NaN in both). 70 positions, each on two fields.
    #[test]
    fn the_shared_samplers_are_the_copies_they_replaced() {
        let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
        let mut finite = 0;
        for (w, h) in [(1usize, 1usize), (1, 4), (4, 1), (2, 2), (7, 5)] {
            let plain: Vec<f32> = (0..w * h).map(|i| if i % 6 == 5 { -0.0 } else { ((i * 37) % 11) as f32 * 0.137 - 0.4 }).collect();
            let mut odd = plain.clone();
            odd[0] = f32::NAN;
            odd[w * h / 2] = f32::INFINITY;
            odd[w * h - 1] = f32::NEG_INFINITY;
            let at = |n: usize| {
                let e = n as f64 - 1.0;
                [-1.0e300, -3.25, -1.0e-17, -0.0, 0.0, 0.3, e - 0.7, e, e + 1.0e-9, e + 0.5, e + 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY]
            };
            let (xs, ys) = (at(w), at(h));
            for (i, &fx) in xs.iter().enumerate() {
                let fy = ys[(i * 5 + 3) % ys.len()];
                for a in [&plain, &odd] {
                    for wrap in [false, true] {
                        assert!(same(bil_c(a, fx, fy, w, h, wrap), old_bil_c(a, fx, fy, w, h, wrap)), "bil_c at ({fx}, {fy}) of {w}x{h}, wrap {wrap}");
                    }
                    let new = sample_arr(a, fx, fy, w, h);
                    assert!(same(new, old_sample_arr(a, fx, fy, w, h)), "climate's sample_arr at ({fx}, {fy}) of {w}x{h}");
                    assert!(same(new, old_render_sample_arr(a, fx, fy, w, h)), "the renderer's sample_arr at ({fx}, {fy}) of {w}x{h}");
                    finite += usize::from(new.is_finite());
                }
            }
        }
        assert!(finite > 50, "the comparison read numbers, not only NaN: {finite}");
    }

    /// A 12 x 9 coarse grid with one spike, the rest a gentle ramp: enough
    /// structure that a wrong weight or a wrong node index moves a sample.
    fn spike_grid() -> (Vec<f32>, usize, usize) {
        let (ww, wh) = (12usize, 9usize);
        let mut a: Vec<f32> = (0..ww * wh).map(|i| 0.1 + 0.02 * (i % ww) as f32 + 0.01 * (i / ww) as f32).collect();
        a[4 * ww + 6] = 1.0;
        (a, ww, wh)
    }

    /// Protects: the `CoarseUpsample::Bilinear` arm is the reference's `bilC`
    /// bit for bit, so every caller that passes it -- every golden and the
    /// parity baseline -- is unchanged by the dispatch; and the
    /// three `_with` entry points at `Bilinear` are the originals exactly.
    #[test]
    fn the_bilinear_arm_is_the_reference_sampler_exactly() {
        let (a, ww, wh) = spike_grid();
        for k in 0..400 {
            let (fx, fy) = (k as f64 * 0.137 - 3.0, k as f64 * 0.071 - 2.0);
            for wrap in [false, true] {
                assert_eq!(coarse_sample(&a, fx, fy, ww, wh, wrap, CoarseUpsample::Bilinear).to_bits(), bil_c(&a, fx, fy, ww, wh, wrap).to_bits());
            }
        }
        let (gw, gh) = (40usize, 28usize);
        let field: Vec<f32> = (0..gw * gh).map(|i| 0.3 + 0.5 * (((i % gw) as f32 * 0.31).sin() * ((i / gw) as f32 * 0.23).cos()).abs()).collect();
        let p = WeatherParams {
            world: false, lat_n: 55.0, lat_s: 5.0, pole_temp: -25.0, equator_temp: 30.0, tilt_deg: 23.4, rotation_hours: 24.0,
            lapse_rate: 6.5, sea_level: 0.42, peak_m: 4000.0, wind_manual: false, wind_dir_deg: 0.0, press_k: 0.6,
            ocean_hum: 1.0, evap: 0.12, ocean: 1.0, rain_k: 1.0, rain_dep: 0.35, bulk_evap: true,
            terrain_wind_deflection: true, currents: false, current_k: 1.0, shelf: SHELF,
        };
        let r0 = simulate_weather(gw, gh, &field, 5, 0.0, &p);
        let r1 = simulate_weather_with(gw, gh, &field, 5, 0.0, &p, CoarseUpsample::Bilinear);
        assert!(r0.iter().zip(&r1).all(|(a, b)| a.to_bits() == b.to_bits()));
        let flow: Vec<f32> = (0..gw * gh).map(|i| (i % 7) as f32).collect();
        let (mut c0, mut c1) = (r0.clone(), r0.clone());
        apply_climate_moisture_correctors(gw, gh, &field, &flow, &mut c0, 0.42, false, 55.0, 5.0, 1.0);
        apply_climate_moisture_correctors_with(gw, gh, &field, &flow, &mut c1, 0.42, false, 55.0, 5.0, 1.0, CoarseUpsample::Bilinear);
        assert!(c0.iter().zip(&c1).all(|(a, b)| a.to_bits() == b.to_bits()));
        // And the B-spline arm is actually a different field (the switch is
        // not inert): positive control.
        let r2 = simulate_weather_with(gw, gh, &field, 5, 0.0, &p, CoarseUpsample::CubicBSpline);
        assert!(r0.iter().zip(&r2).any(|(a, b)| a != b));
    }

    /// Protects: what the cubic B-spline arm is FOR -- no crease on a coarse
    /// grid line. Walking x across the node at `x = 6` (the spike's column),
    /// the bilinear sample's slope jumps there (it is C0); the B-spline's does
    /// not (C2). Also: weights sum to one (a constant grid samples to itself)
    /// and the sample stays inside its nodes' range.
    #[test]
    fn the_bspline_has_no_crease_on_a_grid_line() {
        let (a, ww, wh) = spike_grid();
        let e = 1e-4;
        let slope_jump = |up: CoarseUpsample| {
            let s = |x: f64| coarse_sample(&a, x, 4.0, ww, wh, false, up);
            let left = (s(6.0) - s(6.0 - e)) / e;
            let right = (s(6.0 + e) - s(6.0)) / e;
            (right - left).abs()
        };
        let bil = slope_jump(CoarseUpsample::Bilinear);
        let bsp = slope_jump(CoarseUpsample::CubicBSpline);
        assert!(bil > 1.0, "bilinear should crease at the spike's node: {bil}");
        assert!(bsp < 1e-2, "the B-spline creased: {bsp}");
        let flat = vec![0.37f32; ww * wh];
        for k in 0..50 {
            let v = coarse_sample(&flat, k as f64 * 0.23, k as f64 * 0.17, ww, wh, k % 2 == 0, CoarseUpsample::CubicBSpline);
            assert!((v - 0.37).abs() < 1e-6, "{v}");
        }
        let (lo, hi) = (a.iter().copied().fold(f32::MAX, f32::min) as f64, a.iter().copied().fold(f32::MIN, f32::max) as f64);
        for k in 0..200 {
            let v = coarse_sample(&a, k as f64 * 0.061, k as f64 * 0.043, ww, wh, false, CoarseUpsample::CubicBSpline);
            assert!(v >= lo - 1e-9 && v <= hi + 1e-9);
        }
        // The spike's node is smoothed, not reproduced: at a node the weights
        // are [1, 4, 1] / 6 per axis, so the 1.0 spike keeps 16/36 and its
        // eight ~0.26 neighbours fill the rest -- about 0.589, the labelled
        // smoothing the enum's doc admits. Bilinear returns the node itself.
        let at = coarse_sample(&a, 6.0, 4.0, ww, wh, false, CoarseUpsample::CubicBSpline);
        assert!(at > 0.57 && at < 0.61, "{at}");
        assert_eq!(coarse_sample(&a, 6.0, 4.0, ww, wh, false, CoarseUpsample::Bilinear), 1.0);
    }

    /// `current_wind_field` backs the port's new Wind debug view
    /// (`cartalith-render/src/sample.rs`, `LAYER_GROUPS`'s Climate group) — this is not a
    /// golden-parity fixture (no JS `vm` extraction harness for it exists
    /// yet, unlike `build_wind`/`compute_ocean_current` themselves, which
    /// this function only composes), but it must still produce a real,
    /// non-degenerate, deterministic field over a non-trivial world, the
    /// same "shape fixtures to reach the code" rule every other view in this
    /// port's own debug-raster suite follows.
    #[test]
    fn current_wind_field_is_real_non_uniform_and_deterministic() {
        // Protects: current_wind_field composes already golden-tested pieces
        // (build_wind, circulation_cells) into a real, varying, deterministic
        // field rather than silently degenerating to a flat/zero raster.
        let (gw, gh) = (48usize, 32usize);
        let n = gw * gh;
        // A diagonal ramp with land and water both present, and latitude
        // spanning both hemispheres via lat_n/lat_s -- the same fixture
        // shape `cartalith_render::sample`'s own tests use for exactly this reason.
        let field: Vec<f32> = (0..n).map(|i| (((i % gw) + (i / gw)) as f32) / ((gw + gh) as f32)).collect();

        let r1 = current_wind_field(gw, gh, &field, 0.42, 4000.0, false, 40.0, -10.0, 28.0, -20.0, 23.4, 24.0, 6.5, false, 0.0, 1.0);
        assert_eq!(r1.ww, gw.min(240));
        assert_eq!(r1.wh.max(2), r1.wh);
        assert_eq!(r1.u.len(), r1.ww * r1.wh);
        assert_eq!(r1.v.len(), r1.ww * r1.wh);
        assert!(r1.max_speed > 1e-6, "a real wind field must have non-negligible speed somewhere");

        let first = (r1.u[0], r1.v[0]);
        assert!(r1.u.iter().zip(r1.v.iter()).any(|(&u, &v)| (u, v) != first), "wind must vary across latitude bands, not paint one flat vector");

        let r2 = current_wind_field(gw, gh, &field, 0.42, 4000.0, false, 40.0, -10.0, 28.0, -20.0, 23.4, 24.0, 6.5, false, 0.0, 1.0);
        assert_eq!(r1.u, r2.u, "deterministic for the same inputs");
        assert_eq!(r1.v, r2.v);
    }

    /// `wind_manual` (a fixed user-chosen direction, `!world` only) must
    /// actually override the latitude-band circulation -- every cell's
    /// pre-Coriolis wind should point the same way before terrain
    /// deflection perturbs it.
    #[test]
    fn current_wind_field_wind_manual_sets_a_uniform_direction_over_flat_ground() {
        // Protects: wind_manual actually reaches current_wind_field's call
        // into build_wind and overrides latitude-band circulation, rather
        // than being silently ignored on a flat (no-deflection) world.
        let (gw, gh) = (16usize, 16usize);
        let field = vec![0.6f32; gw * gh]; // flat, above sea -- no terrain deflection to perturb the direction
        let r = current_wind_field(gw, gh, &field, 0.42, 4000.0, false, 40.0, 20.0, 28.0, -20.0, 23.4, 24.0, 6.5, true, 90.0, 0.0);
        // wind_dir_deg=90 (JS convention: 0=+x/east). cos(90)~0, sin(90)=1.
        for (&u, &v) in r.u.iter().zip(r.v.iter()) {
            assert!(u.abs() < 1e-3, "east component should be ~0 at 90 deg, got {u}");
            assert!(v > 0.0, "north component should be positive at 90 deg, got {v}");
        }
    }
}

