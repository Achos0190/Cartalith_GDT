//! tectonics, height formula, normalize, volcanism, world-structure archetypes
//!
//! Ported in pipeline order starting Phase 1 (MVP_SCOPE.md).

use cartalith_noise::{fbm, pfbm, pridged, pvnoise, ridged, vnoise};
use cartalith_rng::Mulberry32;
use rayon::prelude::*;

pub mod amplify;
pub mod analysis;
pub mod belt;
pub mod country;
pub mod crater_age;
pub mod volcano_age;
pub mod volcano_attr;
pub mod volcano_kinds;
pub mod volcano_piles;
pub mod young_cones;
pub mod lava_flows;
pub mod rift_trend;
pub mod center;
pub mod edifice_furrows;
pub mod edifice_pits;
pub mod fjord;
pub mod foreland;
pub mod geology;
pub mod hypsometry;
pub mod orogen;
pub mod planet_window;
#[cfg(test)]
mod seam_tests;
pub mod infer;
pub mod open_sea;
pub mod landform;
pub mod region_edit;
pub mod region_paint;
pub mod sculpt;
pub mod sea_floor;
pub mod tile_render;
pub mod vector;
// Refactor gate GT-trace (REFACTOR_PLAN.md G0-c): the stage-trace printer, compiled only under the `stage-trace`
// feature; `stage_trace!` below expands to nothing without it.
#[cfg(feature = "stage-trace")]
pub mod stage_trace;

/// Prints one stage-trace line (`stage_trace::emit`): the function, the stage, and `name => value` pairs, each value
/// read through `stage_trace::TraceValue`. Compiled in only with the `stage-trace` feature (`REFACTOR_PLAN.md` G0-c);
/// must never write to its arguments.
#[cfg(feature = "stage-trace")]
#[macro_export]
macro_rules! stage_trace {
    ($func:expr, $stage:expr $(, $name:expr => $val:expr)* $(,)?) => {
        $crate::stage_trace::emit($func, $stage, &[$(($name, $crate::stage_trace::TraceValue::trace_value(&$val))),*])
    };
}

/// The `stage-trace` feature is off: the macro expands to nothing, so its arguments are never compiled or evaluated
/// (the zero-cost half of `REFACTOR_PLAN.md` G0-c).
#[cfg(not(feature = "stage-trace"))]
#[macro_export]
macro_rules! stage_trace {
    ($($t:tt)*) => {};
}

// `Math.round`, `Math.sin`, `Math.cos` and `Math.atan2` with JS semantics.
//
// `js_round` was written here as `(x + 0.5).floor()` with a doc comment calling
// it "the standard exact equivalent"; it is not, and `JS_SEMANTICS_AUDIT.md`
// §3.1 measured the single input where it differs from V8
// (`0.49999999999999994`, where it gives 1 and `Math.round` gives 0). The
// comment was corrected in place at the time and the implementation left,
// because editing six crates under an active fork was the wrong trade. There
// is one implementation now, in `cartalith-jsmath`, and it is the
// fractional-part form that is right on that input too.
//
// `js_sin`/`js_cos`/`js_atan2` are `build_plates`' world-wrap circular mean --
// audit §4.4's `-terrain:372`, which it reported and did *not* change because
// `js_atan2` alone could not fix it. See that call site.
use cartalith_jsmath::{js_atan2, js_cos, js_exp, js_hypot, js_log, js_log2, js_pow, js_round, js_sin};

/// `computeWarp()` / `computeWarpPrep()` / `warpParams()` (reference HTML,
/// lines 2621-2735) — domain-warped fbm producing the per-cell (x, y)
/// displacement later stages sample through (e.g. `assignPlates`'s
/// `ax=warpX?x+warpX[i]:x`).
///
/// Returns `None` when `warp * 0.18 * gw < 0.5` — the JS engine's own
/// threshold below which it treats the warp field as absent (`warpX=null`)
/// rather than computing a negligible one. The JS version also caches
/// across calls (`_warpCacheSeed`/`_warpCacheAmt`); that's a perf
/// optimisation with no effect on output values, so it isn't reproduced
/// here — memoizing belongs to whichever orchestration layer calls this,
/// if it ever needs to.
///
/// Stores through `f32` (matching `Float32Array` in JS): every cell is
/// computed in `f64` and rounded to `f32` at the point of storage, exactly
/// where JS's own `Float32Array` assignment would round it — later stages
/// reading `warpX[i]` read that already-rounded value, not the full-`f64`
/// intermediate, so this rounding point matters for parity.
pub fn compute_warp(
    gw: usize,
    gh: usize,
    seed: i32,
    warp: f64,
    world: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let amp = warp * 0.18 * (gw as f64);
    if amp < 0.5 {
        return None;
    }
    let wf = if world { 3.0 / gw as f64 } else { 2.5 / gw as f64 };
    let p_x: i32 = 3;
    let n = gw * gh;
    let mut warp_x = vec![0f32; n];
    let mut warp_y = vec![0f32; n];
    // Rows are independent (`warp_x[i]`/`warp_y[i]` depend only on `x, y`,
    // never another cell), so parallelizing across rows changes only which
    // core computes which row, not any value -- output is bit-for-bit
    // identical to the sequential version (CPU_MULTITHREADING_SCOPE.md).
    warp_x
        .par_chunks_mut(gw)
        .zip(warp_y.par_chunks_mut(gw))
        .enumerate()
        .for_each(|(y, (wx_row, wy_row))| {
            for x in 0..gw {
                let xf = x as f64 * wf;
                let yf = y as f64 * wf;
                let qx = if world {
                    pfbm(xf, yf, seed + 17, p_x)
                } else {
                    fbm(xf, yf, seed + 17)
                };
                let qy = if world {
                    pfbm(xf, yf, seed + 101, p_x)
                } else {
                    fbm(xf, yf, seed + 101)
                };
                let wx = if world {
                    pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 213, p_x) - 0.5
                } else {
                    fbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 213) - 0.5
                };
                let wy = if world {
                    pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 331, p_x) - 0.5
                } else {
                    fbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 331) - 0.5
                };
                wx_row[x] = (wx * 2.0 * amp) as f32;
                wy_row[x] = (wy * 2.0 * amp) as f32;
            }
        });
    Some((warp_x, warp_y))
}

/// One tectonic plate: centre position, drift velocity, and crust "base"
/// height contribution (positive = continental, negative = oceanic).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub base: f64,
}

/// The world-structure continentality field and its reclassification
/// parameter, passed together since JS only reads either when both
/// `state.world_structure.enabled` is true AND the field itself exists
/// (`generateContinentalityField` leaves it `null` when disabled) — one
/// `Option` captures that combined condition.
pub struct WorldStructure<'a> {
    pub ocean_depth: f64,
    pub continental_field: &'a [f32],
}

/// The distances to the eight D8 neighbours, row-major by `(dy + 1) * 3 + (dx + 1)`: `1.0` for the four orthogonal
/// ones, `sqrt(2)` for the four diagonal ones, `0.0` for the centre, which no caller reads as a distance. The one
/// table of the stream-power routing (`cartalith-erosion`) and of the drainage tree (`cartalith-hydrology`), so the
/// two measure a slope over the same step.
///
/// Built by the loop the reference writes, not pinned as nine literals: a literal table would be a second definition
/// to keep in step for no gain. The nine values are bit-identical under `Math.hypot` and `f64::hypot` (hydrology's
/// `slope_hypot_divergence_is_measured_not_assumed` asserts it). Must never be read for the centre cell.
#[inline]
pub fn d8_table() -> [f64; 9] {
    let mut d8 = [0f64; 9];
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            d8[((dy + 1) * 3 + (dx + 1)) as usize] = js_hypot(dx as f64, dy as f64);
        }
    }
    d8
}

/// Bilinear sample on a coarse `ww`×`wh` grid, with optional x-wrap —
/// `bilC()` (reference HTML line 5537). The one corner sampler of the
/// workspace: terrain's coarse fields, the climate grid
/// (`cartalith-climate`), the map sampler in `cartalith-godot`
/// (`sample_bridge::bil_c`; FU-01, X-08, Ruling LC item 18) and, without
/// the wrap, every reader of [`sample_arr`].
///
/// The wrap is the reference's `((x%n)+n)%n`: its outer `%` keeps the result
/// below `ww` even for a tiny negative `fx`, where `rem_euclid` rounds up to
/// `ww` itself and would read outside the row. Must never be called with a
/// zero-sized grid.
#[inline]
pub fn bil_c(a: &[f32], fx: f64, fy: f64, ww: usize, wh: usize, wrap_x: bool) -> f64 {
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

/// `sampleArr(a, fx, fy)` (reference HTML line 10242): bilinear sample of a
/// grid-resolution field at a fractional cell position, clamped to the grid
/// on both axes. The reference writes it out beside `bilC`; its clamp, its
/// corners and the order of its additions are [`bil_c`]'s without the wrap,
/// so it is that call.
///
/// Never wraps, even in world mode. That is the reference's behaviour and it
/// is also the right one for an export: the raster's left and right edges
/// are the plate's edges, not a seam to blend across. Must never be called
/// with a zero-sized grid: a caller that can hold one checks it first.
#[inline]
pub fn sample_arr(a: &[f32], fx: f64, fy: f64, gw: usize, gh: usize) -> f64 {
    bil_c(a, fx, fy, gw, gh, false)
}

/// `generateContinentalityField()` (reference HTML lines 2556-2589) —
/// World-Structure's continentality/fragmentation archetype knobs turned
/// into the per-cell field `build_plates` reclassifies plate crust from.
/// Caller passes `world_structure.enabled` up front; this returns `None`
/// for that case rather than reproducing JS's `continentalField=null`
/// module-global convention (`build_plates`'s own `Option<WorldStructure>`
/// already models "disabled" the same way).
///
/// Runs on a coarse grid (`min(gw,240)` wide, matching every other
/// coarse-grid stage in this port) then bilinear-upsamples — a smooth
/// low-frequency field has no reason to pay full resolution. Percentile-
/// normalized via an `O(N)` histogram (not a full sort) so exactly
/// `continentality`'s fraction of coarse cells land above zero, then
/// rescaled to `[-1,1]` by the larger-magnitude extreme.
#[allow(clippy::too_many_arguments)]
pub fn generate_continentality_field(
    gw: usize,
    gh: usize,
    world: bool,
    seed: i32,
    continentality: f64,
    fragmentation: f64,
) -> Vec<f32> {
    let cfw = gw.min(240);
    let cfh = (js_round(cfw as f64 * gh as f64 / gw as f64) as usize).max(2);
    let n = cfw * cfh;
    let field_seed = seed ^ 0x00c0_ffee;
    let freq = 0.3 + fragmentation * 2.7;
    let p_x = (js_round(freq) as i32).max(2);

    let mut raw = vec![0f32; n];
    for y in 0..cfh {
        for x in 0..cfw {
            let nx = x as f64 / cfw as f64 * freq;
            let ny = y as f64 / cfh as f64 * freq;
            let mut vv = 0f64;
            let mut amp = 0.5f64;
            let mut fr = 1f64;
            let mut nrm = 0f64;
            for o in 0..3 {
                let sample = if world {
                    pvnoise(nx * fr, ny * fr, field_seed + o * 131, (p_x * (1 << o)).max(2))
                } else {
                    vnoise(nx * fr, ny * fr, field_seed + o * 131)
                };
                vv += amp * sample;
                nrm += amp;
                amp *= 0.5;
                fr *= 2.0;
            }
            raw[y * cfw + x] = (vv / nrm) as f32;
        }
    }

    // Histogram bin count for the percentile-threshold search below --
    // matches the reference HTML's own literal (line 2556 region), a
    // resolution/perf tradeoff, not a cited value.
    const BINS: usize = 2000;
    let mut hist = vec![0i32; BINS];
    let mut hmin = f64::INFINITY;
    let mut hmax = f64::NEG_INFINITY;
    for &v in &raw {
        let v = v as f64;
        if v < hmin {
            hmin = v;
        }
        if v > hmax {
            hmax = v;
        }
    }
    let h_range = if hmax - hmin != 0.0 { hmax - hmin } else { 1.0 };
    for &v in &raw {
        let bin = (((v as f64 - hmin) / h_range * BINS as f64) as usize).min(BINS - 1);
        hist[bin] += 1;
    }
    let target = ((1.0 - continentality) * n as f64).floor() as i64;
    let mut cum_count = 0i64;
    let mut thresh = hmin;
    for (b, &count) in hist.iter().enumerate() {
        cum_count += count as i64;
        if cum_count >= target {
            thresh = hmin + b as f64 / BINS as f64 * h_range;
            break;
        }
    }

    let mut cmin = f64::INFINITY;
    let mut cmax = f64::NEG_INFINITY;
    for v in &mut raw {
        let shifted = (*v as f64 - thresh) as f32;
        *v = shifted;
        let v = shifted as f64;
        if v < cmin {
            cmin = v;
        }
        if v > cmax {
            cmax = v;
        }
    }
    let c_range = cmin.abs().max(cmax.abs()).max(1e-6);
    for v in &mut raw {
        *v = (*v as f64 / c_range) as f32;
    }

    let wrap_x = world;
    let mut continental_field = vec![0f32; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let fx = x as f64 / (gw as f64 - 1.0) * (cfw as f64 - 1.0);
            let fy = y as f64 / (gh as f64 - 1.0) * (cfh as f64 - 1.0);
            continental_field[y * gw + x] = bil_c(&raw, fx, fy, cfw, cfh, wrap_x) as f32;
        }
    }
    continental_field
}

/// `applyWorldStructureSeaLevel()` (reference HTML lines 2603-2617): a
/// World-Structure archetype promises a land/ocean ratio via
/// `continentality`, but the height field's own actual distribution
/// (reshaped independently by that archetype's `tectonicEnergy`/
/// `oceanDepth`) won't generally cross zero at the fixed default sea
/// level — so this re-measures the ACTUAL generated field's histogram
/// and picks the threshold that yields exactly the promised land
/// fraction, the same percentile technique
/// `generate_continentality_field` already uses. Returns the new sea
/// level; caller applies it (this crate has no `state.seaLevel` to
/// mutate).
pub fn apply_world_structure_sea_level(field: &[f32], continentality: f64) -> f64 {
    let n = field.len();
    // Same histogram-bin resolution as `generate_continentality_field`'s own
    // percentile search, applied here to the real height field instead.
    const BINS: usize = 2000;
    let mut hist = vec![0i32; BINS];
    let mut hmin = f64::INFINITY;
    let mut hmax = f64::NEG_INFINITY;
    for &f in field {
        let f = f as f64;
        if f < hmin {
            hmin = f;
        }
        if f > hmax {
            hmax = f;
        }
    }
    let h_range = if hmax - hmin != 0.0 { hmax - hmin } else { 1.0 };
    for &f in field {
        let bin = (((f as f64 - hmin) / h_range * BINS as f64) as usize).min(BINS - 1);
        hist[bin] += 1;
    }
    let target = ((1.0 - continentality) * n as f64).floor() as i64;
    let mut cum = 0i64;
    let mut thresh = hmin;
    for (b, &count) in hist.iter().enumerate() {
        cum += count as i64;
        if cum >= target {
            thresh = hmin + b as f64 / BINS as f64 * h_range;
            break;
        }
    }
    thresh.clamp(0.05, 0.95)
}

/// **The World Structure sea level on an exact order statistic** (CB-4, `tect.belt_causal` only; owner decision of
/// 2026-12-15 under the realism rule; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.8, the B13a kill row). The same job as
/// [`apply_world_structure_sea_level`], the level that puts `1 - continentality` of the cells under the sea, without its
/// 2 000-bin histogram. That solve returns the *lower edge of the bin* where the sea's count is reached, so every cell of
/// the coast's bin (a few metres to about fifteen, by the map's peak) goes to land: on a 3 200 km window whose lowland sits near the coast the
/// land share ran +0.0073 over the archetype's (31337, CB-3b's README section 9), and bar B13a allows 0.005.
///
/// The level is the midpoint between the `target`-th and the `target + 1`-th smallest values, `target =
/// floor((1 - continentality) n)` as the histogram's own: exactly `target` cells lie under it and the rest above it, so
/// a comparison with `<`, `<=`, `>` or `>=` classifies every cell alike (unless two cells tie at the coast, which then
/// both sit on the same side). Clamped to `0.05..=0.95` as the reference's is, so a degenerate archetype keeps its
/// bounds. A field with no sea (`target` 0) or all sea (`target >= n`) answers its lowest or highest value, then clamped.
///
/// The switch-off path keeps [`apply_world_structure_sea_level`], golden-pinned: nothing calls this unless the causal
/// belt was drawn. Must never be called on an empty field.
///
/// # Panics
/// If `field` is empty.
pub fn exact_world_structure_sea_level(field: &[f32], continentality: f64) -> f64 {
    assert!(!field.is_empty(), "exact_world_structure_sea_level: an empty field");
    let n = field.len();
    let target = (((1.0 - continentality) * n as f64).floor().max(0.0) as usize).min(n);
    let mut order = field.to_vec();
    let level = if target == 0 {
        f64::from(order.iter().copied().fold(f32::INFINITY, f32::min))
    } else if target >= n {
        f64::from(order.iter().copied().fold(f32::NEG_INFINITY, f32::max))
    } else {
        // `select_nth_unstable_by(target)` puts the `target + 1`-th smallest at `target` and every smaller value left
        // of it, so the `target`-th smallest is the largest of the left part.
        let (left, hi, _) = order.select_nth_unstable_by(target, f32::total_cmp);
        let lo = left.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        (f64::from(lo) + f64::from(*hi)) / 2.0
    };
    level.clamp(0.05, 0.95)
}

/// `buildPlates()` (reference HTML, lines 2740-2766): seeds `n` plates at
/// random positions/velocities/crust type, then relaxes their positions
/// toward their own Voronoi-cell centroids for `lloyd_iters` iterations
/// (brute-force nearest-plate per cell — `assignPlates`'s JFA replaces
/// this cost for the *final* per-pixel assignment, but this relaxation
/// step is its own, separate O(iters × cells × plates) loop in the
/// original and is ported as such).
///
/// `world` wrapping uses a circular mean (`atan2` of summed sin/cos) for
/// the x coordinate rather than a plain average, so a plate whose cell
/// straddles the map seam doesn't get pulled toward the middle.
pub fn build_plates(
    gw: usize,
    gh: usize,
    seed: u32,
    n: usize,
    lloyd_iters: usize,
    world: bool,
    world_structure: Option<WorldStructure>,
) -> Vec<Plate> {
    let mut rng = Mulberry32::new(seed);
    let mut plates: Vec<Plate> = (0..n)
        .map(|_| {
            let oceanic = rng.next_f64() < 0.45;
            let x = rng.next_f64() * gw as f64;
            let y = rng.next_f64() * gh as f64;
            let vx = rng.next_f64() * 2.0 - 1.0;
            let vy = rng.next_f64() * 2.0 - 1.0;
            let sign = if oceanic { -1.0 } else { 1.0 };
            let base = sign * (0.55 + 0.45 * rng.next_f64());
            Plate { x, y, vx, vy, base }
        })
        .collect();

    for _ in 0..lloyd_iters {
        let mut sx = vec![0f64; n];
        let mut sy = vec![0f64; n];
        let mut c = vec![0f64; n];
        let mut sxs = vec![0f64; n];
        let mut sxc = vec![0f64; n];
        for y in 0..gh {
            for x in 0..gw {
                let mut best = 0usize;
                let mut bd = f64::INFINITY;
                for (p, plate) in plates.iter().enumerate() {
                    let mut dx = x as f64 - plate.x;
                    if world {
                        dx -= js_round(dx / gw as f64) * gw as f64;
                    }
                    let dy = y as f64 - plate.y;
                    let d = dx * dx + dy * dy;
                    if d < bd {
                        bd = d;
                        best = p;
                    }
                }
                if world {
                    // `js_sin`/`js_cos`, not `f64::sin`/`f64::cos`. See the
                    // circular mean below -- the divergence enters HERE, in the
                    // accumulation, before `atan2` is ever called.
                    let th = x as f64 / gw as f64 * std::f64::consts::PI * 2.0;
                    sxs[best] += js_sin(th);
                    sxc[best] += js_cos(th);
                } else {
                    sx[best] += x as f64;
                }
                sy[best] += y as f64;
                c[best] += 1.0;
            }
        }
        for p in 0..n {
            if c[p] != 0.0 {
                plates[p].x = if world {
                    // `JS_SEMANTICS_AUDIT.md` §4.4's `-terrain:372`, fixed.
                    //
                    // The audit reported this site and deliberately did **not**
                    // change it, because at the time only `js_atan2` existed:
                    // Rust's own `sin`/`cos` already produce a different
                    // `(sum sin, sum cos)` pair from V8's on 92 of 2 000
                    // synthetic plates, *before* `atan2` is reached, so
                    // swapping in `js_atan2` alone moved the result from
                    // 98/2000 disagreeing to 7/2000 -- an improvement that
                    // leaves the site differently wrong, which is worse than
                    // leaving it alone because the next reader would believe
                    // it had been handled. "Fix this in the same pass that
                    // lands `js_sin`/`js_cos`, not before, and fix all three
                    // together."
                    //
                    // This is that pass. All three are `cartalith-jsmath`'s
                    // now, and the accumulation above uses the other two.
                    //
                    // It matters because of `-terrain:347`: the next Lloyd
                    // iteration's `dx = x as f64 - plate.x` feeds a
                    // nearest-plate argmin, which is structurally the same
                    // discrete-decision hazard as the river receiver in §2.3,
                    // one iteration removed. (`-terrain:385` quantises through
                    // `js_round` and was measured safe either way.)
                    (js_atan2(sxs[p], sxc[p]) / (std::f64::consts::PI * 2.0) + 1.0) * gw as f64
                        % gw as f64
                } else {
                    sx[p] / c[p]
                };
                plates[p].y = sy[p] / c[p];
            }
        }
    }

    if let Some(ws) = world_structure {
        for plate in &mut plates {
            let xi = js_round(plate.x).clamp(0.0, gw as f64 - 1.0) as usize;
            let yi = js_round(plate.y).clamp(0.0, gh as f64 - 1.0) as usize;
            plate.base = crust_base(ws.continental_field[yi * gw + xi] as f64, ws.ocean_depth);
        }
    }

    plates
}

/// A plate's crust ("base") from the continentality value `cval` (in `[-1, 1]`, negative = ocean) where it stands:
/// `0.6 + 0.4 * cval` on a continent, `-(0.5 + 0.5 * |cval|) * (0.5 + 0.5 * ocean_depth)` at sea (reference HTML
/// v2.10 lines 2758-2765, `buildPlates`' World Structure branch, which this was lifted out of unchanged so BR-1's window
/// can set the crust per cell, `planet_window::window_crust`). Must stay the one place this rule is written.
#[must_use]
pub fn crust_base(cval: f64, ocean_depth: f64) -> f64 {
    let d_scale = 0.5 + ocean_depth * 0.5;
    if cval >= 0.0 {
        0.6 + cval * 0.4
    } else {
        -(0.5 + cval.abs() * 0.5) * d_scale
    }
}

/// `assignPlates()` (reference HTML lines 2771-2810): Jump Flood Algorithm
/// Voronoi rasterization — O(N log N) instead of the O(N × plates)
/// brute-force nested loop `build_plates`'s own Lloyd step still uses.
/// Returns one plate index per cell (row-major, `y*gw+x`).
///
/// `u16`, not `usize`: `tect.plates` is capped at 40 by its own `ParamSpec`
/// (`cartalith-engine`'s `params.rs`, clamped on every set) and the
/// World-Structure override clamps to `4..=40` as well, so eight bytes a cell
/// held a number below 41. 2 B/cell instead of 8 is 15.36 MiB off a
/// 2 048 × 1 311 world's peak *and* its resident set
/// (`MEMORY_OPTIMIZATION_SCOPE.md` R4). Callers index `plates[]` with
/// `as usize` at the read.
///
/// Two precision details matter for parity, not just the algorithm shape:
/// - `bestD2` is a `Float32Array` in JS, so the running best distance is
///   rounded to `f32` on every write, and later comparisons read that
///   rounded value back — an `f64` accumulator here would occasionally
///   pick a different winner on a near-tie. `best_d2: Vec<f32>` replicates
///   the rounding point exactly.
/// - The world-wrap distance correction (`ddx-Math.round(ddx/GW)*GW`)
///   needs `js_round`, same trap as `build_plates`.
pub fn assign_plates(
    gw: usize,
    gh: usize,
    world: bool,
    plates: &[Plate],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
) -> Vec<u16> {
    let n = gw * gh;
    let np = plates.len();
    let px: Vec<f64> = plates.iter().map(|p| p.x).collect();
    let py: Vec<f64> = plates.iter().map(|p| p.y).collect();

    let mut nearest = vec![-1i32; n];
    let mut best_d2 = vec![1e30f32; n];

    for p in 0..np {
        // JS `PX[p]|0`: ToInt32 truncates toward zero, matching `as i32`.
        let cx = px[p] as i32;
        let cy = (py[p] as i32).clamp(0, gh as i32 - 1);
        // JS only bounds the upper side of wx_ (`cx<GW?cx:0`) — a
        // negative cx (never produced by this crate's own seeding, but
        // preserved for faithfulness) falls through to a negative index,
        // which a JS TypedArray write silently no-ops on. Mirror that: skip.
        if cx < 0 || cx >= gw as i32 {
            continue;
        }
        let wy = cy.clamp(0, gh as i32 - 1) as usize;
        let i = wy * gw + cx as usize;
        nearest[i] = p as i32;
        best_d2[i] = 0.0;
    }

    let max_dim = gw.max(gh) as f64;
    let max_step = 1u32 << (js_log2(max_dim).ceil() as u32);
    let mut step_u = max_step >> 1;
    while step_u >= 1 {
        let step = step_u as i64;
        for y in 0..gh {
            for x in 0..gw {
                let i = y * gw + x;
                let ax = x as f64 + warp_x.map_or(0.0, |w| w[i] as f64);
                let ay = y as f64 + warp_y.map_or(0.0, |w| w[i] as f64);
                // JS `for(dy=-step; dy<=step; dy+=step)` visits exactly
                // three offsets — -step, 0, +step — never a full range.
                for &dy in &[-step, 0, step] {
                    for &dx in &[-step, 0, step] {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = x as i64 + dx;
                        let ny = y as i64 + dy;
                        let nx = if world {
                            ((nx % gw as i64) + gw as i64) % gw as i64
                        } else if nx < 0 || nx >= gw as i64 {
                            continue;
                        } else {
                            nx
                        };
                        if ny < 0 || ny >= gh as i64 {
                            continue;
                        }
                        let j = ny as usize * gw + nx as usize;
                        let p = nearest[j];
                        if p < 0 {
                            continue;
                        }
                        let p = p as usize;
                        let mut ddx = ax - px[p];
                        if world {
                            ddx -= js_round(ddx / gw as f64) * gw as f64;
                        }
                        let ddy = ay - py[p];
                        let d2 = ddx * ddx + ddy * ddy;
                        if d2 < best_d2[i] as f64 {
                            best_d2[i] = d2 as f32;
                            nearest[i] = p as i32;
                        }
                    }
                }
            }
        }
        if step_u == 1 {
            break;
        }
        step_u >>= 1;
    }

    let mut plate_id = vec![0u16; n];
    for i in 0..n {
        if nearest[i] >= 0 {
            plate_id[i] = nearest[i] as u16;
            continue;
        }
        let x = i % gw;
        let y = i / gw;
        let ax = x as f64 + warp_x.map_or(0.0, |w| w[i] as f64);
        let ay = y as f64 + warp_y.map_or(0.0, |w| w[i] as f64);
        let mut best = 0usize;
        let mut bd = f64::INFINITY;
        for p in 0..np {
            let mut dx = ax - px[p];
            if world {
                dx -= js_round(dx / gw as f64) * gw as f64;
            }
            let dy = ay - py[p];
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                best = p;
            }
        }
        plate_id[i] = best as u16;
    }
    plate_id
}

/// `slopeAt(x, y)` (reference HTML line 7584): the central-difference slope of `field` at cell `(x, y)`, in the field's
/// own units a cell. In `x` a `world` map wraps; every other edge cell reads itself for the neighbour it lacks, so `y`
/// clamps at both poles.
///
/// The one copy for what a world or a journey is computed from: soil, towns, routes and the planner (`cartalith-civ`),
/// wind-throw (`cartalith-climate`) and the tidal marsh (`cartalith-erosion`). The drawing side keeps its own
/// (`RenderCtx::slope_at`, `sample_bridge::slope_at` and `pack::slope_at` in `cartalith-godot`): they end in
/// `f64::hypot`, another last bit than this one, and no world reads them.
///
/// The final `Math.hypot` is [`js_hypot`], **not** `f64::hypot`. This is a
/// measured 1-ulp divergence, not a precaution: the urban block-2 golden's
/// `Small/cornerClamped` profile disagreed on `slope_n` alone, and the two
/// candidate expressions were run in `node` v24.19.0 over the failing cell's
/// own operands (`a = 0x3f58938000000000`, `b = 0x3f7a9fc000000000`):
///
/// | | `slopeAt(95,63) * GW` |
/// |---|---|
/// | `Math.hypot(a,b)` — the reference, and the captured golden | `0x3fe47e2979e9bda9` |
/// | `Math.sqrt(a*a+b*b)` — what `f64::hypot` returns here | `0x3fe47e2979e9bda8` |
///
/// `build_slope_field` in `cartalith-civ` truncates to `f32` and so never saw
/// it; `slope_n` on its `urban_adapter::SiteProfile` is `f64` and did. Must
/// never round through `f32`, and must never be asked for a cell outside the
/// grid.
#[inline]
pub fn slope_at(field: &[f32], gw: usize, gh: usize, world: bool, x: usize, y: usize) -> f64 {
    let (xl, xr) = if world {
        ((x + gw - 1) % gw, (x + 1) % gw)
    } else {
        (
            if x > 0 { x - 1 } else { x },
            if x + 1 < gw { x + 1 } else { x },
        )
    };
    let (yu, yd) = (
        if y > 0 { y - 1 } else { y },
        if y + 1 < gh { y + 1 } else { y },
    );
    let l = field[y * gw + xl] as f64;
    let r = field[y * gw + xr] as f64;
    let u = field[yu * gw + x] as f64;
    let d = field[yd * gw + x] as f64;
    js_hypot((r - l) * 0.5, (d - u) * 0.5)
}

/// `boxH()` (reference HTML line 2511): horizontal sliding-window box
/// blur, for this crate's stages and for the map renderer. The running sum (`acc`) stays `f64` throughout — matching JS,
/// where `acc` is a plain number even though it sums `Float32Array`
/// reads — and is only rounded to `f32` at the point of writing `dst`.
///
/// The wrapped window ends use [`cartalith_jsmath::wrap_index`] rather than
/// `((v % w) + w) % w` (Ruling JP, `PERFORMANCE_TECHNIQUES_RESEARCH.md`
/// section 6.1: two 64-bit divisions a pixel, four a pixel with both ends).
/// It is the same integer for every offset, so every operand and its order
/// are untouched; `blur_tests::box_h_matches_the_division_form` holds it to
/// the old expression. Must never change which cell is read, only how the
/// index is computed.
pub fn box_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64, wrap: bool) {
    debug_assert_eq!(src.len(), w * h);
    debug_assert_eq!(dst.len(), w * h);
    let norm = 1.0 / (2.0 * r as f64 + 1.0);
    let wi = w as i64;
    // Each row's running sum only reads/writes within that row -- rows are
    // independent, so chunking `dst`/`src` by row and processing chunks in
    // parallel is exact, not approximate (CPU_MULTITHREADING_SCOPE.md).
    dst.par_chunks_mut(w)
        .zip(src.par_chunks(w))
        .for_each(|(dst_row, src_row)| {
            let mut acc = 0.0f64;
            if wrap {
                for k in -r..=r {
                    let idx = cartalith_jsmath::wrap_index(k, wi) as usize;
                    acc += src_row[idx] as f64;
                }
            } else {
                for k in -r..=r {
                    let idx = k.clamp(0, wi - 1) as usize;
                    acc += src_row[idx] as f64;
                }
            }
            // `x` also drives the running-sum update below, not just the
            // `dst_row` index -- an iterator/enumerate rewrite wouldn't be
            // clearer here, same reasoning as this crate's other running-
            // sum/sliding-window loops.
            #[allow(clippy::needless_range_loop)]
            for x in 0..w {
                dst_row[x] = (acc * norm) as f32;
                let xi = x as i64;
                if wrap {
                    let o = cartalith_jsmath::wrap_index(xi - r, wi);
                    let i = cartalith_jsmath::wrap_index(xi + r + 1, wi);
                    acc += src_row[i as usize] as f64 - src_row[o as usize] as f64;
                } else {
                    let o = (xi - r).clamp(0, wi - 1) as usize;
                    let i = (xi + r + 1).clamp(0, wi - 1) as usize;
                    acc += src_row[i] as f64 - src_row[o] as f64;
                }
            }
        });
}

/// `boxV()` (reference HTML line 2512): vertical sliding-window box blur.
/// Always clamps at the top/bottom edge — maps don't wrap pole-to-pole,
/// only (optionally) east-west, so unlike `box_h` there's no wrap variant.
///
/// **Cache-blocked (Ruling JP, `PERFORMANCE_TECHNIQUES_RESEARCH.md` sections
/// 6.5 and 7.2).** The old form gave one task one column, so each of its
/// `h` steps read one `f32` from a row `w * 4` bytes away from the last:
/// every read pulled a 64-byte line to use 4 bytes of it, and the
/// column-major scratch then needed a serial strided copy back. This form
/// gives one task [`BOX_V_BLOCK`] adjacent columns, so every source read is
/// a contiguous run of one row, and each column keeps its **own** `f64`
/// running sum, initialised over the same `k` sequence and updated with the
/// same `acc += src[i] as f64 - src[o] as f64` in the same `y` order. Lanes
/// never mix, so every output is the old output bit for bit
/// (`blur_tests::box_v_matches_the_column_at_a_time_form`); only which task
/// computes which column, and in what memory order, changed. Measured about 8
/// times faster on the whole three-pass blur at 2048 wide; the figures are in
/// `evidence/perf-jp-landed-2026-12-07/README.md`.
///
/// **[`BOX_V_BAND`] rows at a time** (`REFACTOR_PLAN.md` step X1). The blocks
/// write into a scratch that holds one band (block-major:
/// `(block * rows + y) * BOX_V_BLOCK + lane`), which is copied into `dst` one
/// row per task before the next band starts; the running sums live on from
/// band to band, so no addition moves. Until X1 the scratch held the whole
/// grid, 4 bytes a cell: the map renderer, which joined this blur then, runs
/// it over export rasters and budgets their memory without a scratch
/// (`export_raster_core.rs::PEAK_BYTES_PER_PIXEL` in `cartalith-godot`). Must never
/// seed the sums again for a later band: a fresh sum rounds otherwise than a
/// running one.
///
/// Must never mix lanes (a shared accumulator would reorder the additions),
/// and must handle a last block narrower than [`BOX_V_BLOCK`] (`bw`).
pub fn box_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
    let norm = 1.0 / (2.0 * r as f64 + 1.0);
    let hi = h as i64;
    let nb = w.div_ceil(BOX_V_BLOCK);
    let rows = BOX_V_BAND.min(h);
    let mut sums = vec![[0f64; BOX_V_BLOCK]; nb];
    sums.par_iter_mut().enumerate().for_each(|(bi, acc)| {
        let x0 = bi * BOX_V_BLOCK;
        let bw = BOX_V_BLOCK.min(w - x0);
        for k in -r..=r {
            let idx = k.clamp(0, hi - 1) as usize;
            let row = &src[idx * w + x0..idx * w + x0 + bw];
            for (a, &v) in acc.iter_mut().zip(row) {
                *a += v as f64;
            }
        }
    });
    let mut scratch = vec![0f32; nb * BOX_V_BLOCK * rows];
    for (band, drows) in dst[..w * h].chunks_mut(w * rows).enumerate() {
        let y0 = band * rows;
        let band_rows = drows.len() / w;
        scratch.par_chunks_mut(BOX_V_BLOCK * rows).zip(&mut sums).enumerate().for_each(|(bi, (blk, acc))| {
            let x0 = bi * BOX_V_BLOCK;
            let bw = BOX_V_BLOCK.min(w - x0);
            for y in 0..band_rows {
                let out = &mut blk[y * BOX_V_BLOCK..y * BOX_V_BLOCK + bw];
                for (o, &a) in out.iter_mut().zip(acc.iter()) {
                    *o = (a * norm) as f32;
                }
                let yi = (y0 + y) as i64;
                let o = (yi - r).clamp(0, hi - 1) as usize;
                let i = (yi + r + 1).clamp(0, hi - 1) as usize;
                let row_in = &src[i * w + x0..i * w + x0 + bw];
                let row_out = &src[o * w + x0..o * w + x0 + bw];
                for ((a, &vi), &vo) in acc.iter_mut().zip(row_in).zip(row_out) {
                    *a += vi as f64 - vo as f64;
                }
            }
        });
        drows.par_chunks_mut(w).enumerate().for_each(|(y, drow)| {
            for bi in 0..nb {
                let x0 = bi * BOX_V_BLOCK;
                let bw = BOX_V_BLOCK.min(w - x0);
                let from = (bi * rows + y) * BOX_V_BLOCK;
                drow[x0..x0 + bw].copy_from_slice(&scratch[from..from + bw]);
            }
        });
    }
}

/// Columns one [`box_v`] task blurs together: 16 `f32` is one 64-byte cache
/// line of a source row, so each row read is a whole line. Chosen by the
/// micro-benchmark of `PERFORMANCE_TECHNIQUES_RESEARCH.md` section 7.2
/// (a measurement, not a derivation); it changes speed only, never a value.
const BOX_V_BLOCK: usize = 16;

/// Rows [`box_v`] blurs before it copies them into place, so its scratch is
/// this many rows and not the whole grid. 64 from a measurement of 32, 64, 128
/// and 256 at 2048 x 1311 and 8192 x 5244 (`evidence/refactor-r2-x1-2026-12-28/`):
/// the quickest or level with it at both, 2 MiB of scratch at the larger where
/// the whole grid took 164. It changes speed and memory only, never a value.
const BOX_V_BAND: usize = 64;

/// `gaussBlur()` (reference HTML line 2513), the CPU/golden-parity path —
/// JS's own reference falls back to exactly this code when its GPU path is
/// unavailable headless, so parity only needs this branch. This port also
/// has a GPU kernel (`cartalith_gpu::gauss_blur_grid_gpu_with`, dispatched
/// from `cartalith-engine`'s `generate_terrain_inner` when `p.use_gpu` is
/// set); this function is that path's own CPU fallback, and the golden-
/// verified reference for both. Three box-blur passes (H then V each time)
/// approximate a Gaussian, alternating between two buffers exactly as JS
/// does (`boxH(a,b,...); boxV(b,a,...)`, three times, `a` holds the
/// result).
///
/// `r<1` returns an unmodified copy — a real, observable early-exit, not
/// an optimization to skip.
pub fn gauss_blur(src: &[f32], r: f64, w: usize, h: usize, wrap_x: bool) -> Vec<f32> {
    if r < 1.0 {
        return src.to_vec();
    }
    let pr = js_round(r / 1.6).max(1.0) as i64;
    let mut a = src.to_vec();
    let mut b = vec![0f32; src.len()];
    for _ in 0..3 {
        box_h(&a, &mut b, w, h, pr, wrap_x);
        box_v(&b, &mut a, w, h, pr);
    }
    a
}

/// Boundary type codes matching JS's `BTYPE` object exactly (reference
/// HTML line 2816) — used as plain `u8` rather than a Rust enum since
/// `boundaryType` is a `Uint8Array` in the original and later stages
/// (orogeny, rendering) index color/behavior tables by this number
/// directly.
pub mod btype {
    pub const NONE: u8 = 0; // not a boundary cell
    pub const COLLISION: u8 = 1; // continent-continent convergence
    pub const SUBDUCTION_OC: u8 = 2; // ocean-continent convergence
    pub const ARC_OO: u8 = 3; // ocean-ocean convergence (island arc)
    pub const RIFT: u8 = 4; // divergence
    pub const TRANSFORM: u8 = 5; // shear-dominant margin
}

/// `classifyBoundary()` (reference HTML line 2825): shear-dominant pairs
/// are transforms regardless of crust type; otherwise convergence splits
/// by ocean/continent combination, divergence is a rift.
pub(crate) fn classify_boundary(ocean_a: bool, ocean_b: bool, c: f64, s: f64) -> u8 {
    if s.abs() > 1.5 * c.abs() {
        return btype::TRANSFORM;
    }
    if c > 0.0 {
        if ocean_a && ocean_b {
            btype::ARC_OO
        } else if ocean_a != ocean_b {
            btype::SUBDUCTION_OC
        } else {
            btype::COLLISION
        }
    } else {
        btype::RIFT
    }
}

/// One boundary edge in `compute_stress`'s loop: the scanning cell on plate
/// `pa` meets a neighbour on plate `pb`. Returns `(c, s, mag, bt)` —
/// convergence and shear projected onto the boundary normal/tangent, their
/// `|c|+|s|` magnitude, and the edge's `classify_boundary` type.
///
/// A function of the plate PAIR alone, which is what lets the GPU path
/// (`cartalith-engine`'s `compute_stress_gpu`) tabulate it once per pair
/// instead of per edge. Split out of `compute_stress` rather than copied, so
/// both paths run exactly this arithmetic.
#[inline]
pub fn stress_edge(pa: &Plate, pb: &Plate, vel: f64) -> (f64, f64, f64, u8) {
    let mut nx = pb.x - pa.x;
    let mut ny = pb.y - pa.y;
    let nl = js_hypot(nx, ny);
    let nl = if nl == 0.0 || nl.is_nan() { 1.0 } else { nl };
    nx /= nl;
    ny /= nl;
    let tx = -ny;
    let ty = nx;
    let c = ((pa.vx - pb.vx) * nx + (pa.vy - pb.vy) * ny) * vel;
    let s = ((pa.vx - pb.vx) * tx + (pa.vy - pb.vy) * ty) * vel;
    let mag = c.abs() + s.abs();
    (c, s, mag, classify_boundary(pa.base < 0.0, pb.base < 0.0, c, s))
}

/// `compute_stress`'s closing step for each blurred field: divide by the
/// largest `|v|`, floored at `1e-6`. `mx` is a plain (f64) JS variable, not a
/// typed-array element — so the division happens in f64 before rounding
/// back to f32 on store.
pub fn normalize_by_abs_max(field: &mut [f32]) {
    let mut mx = 1e-6f64;
    for &v in field.iter() {
        let v = (v as f64).abs();
        if v > mx {
            mx = v;
        }
    }
    for v in field.iter_mut() {
        *v = (*v as f64 / mx) as f32;
    }
}

/// Output of `compute_stress` — `boundaryMask`/`boundaryType`/
/// `stressField`/`shearField` bundled together since JS computes all four
/// in the same pass.
pub struct StressResult {
    pub boundary_mask: Vec<u8>,
    pub boundary_type: Vec<u8>,
    pub stress_field: Vec<f32>,
    pub shear_field: Vec<f32>,
}

/// `computeStress()` (reference HTML lines 2819-2848): walks each cell's
/// right/down neighbors (plus, under world-wrap, the row-wrap neighbor at
/// the right edge — a cell never checks left/up, since each boundary is
/// still marked on *both* sides when found from one direction), and where
/// two different plates meet, accumulates convergence (`C`) and shear
/// (`S`) stress from the plates' relative velocity projected onto the
/// boundary normal/tangent.
///
/// `raw`/`rawS`/`domMag` are `Float32Array` in JS, and critically `+=`
/// writes directly into them — each accumulation step rounds to `f32`
/// immediately, not once at the end like `gauss_blur`'s internal `f64`
/// accumulator. A cell touched by multiple boundary edges genuinely
/// accumulates with per-step rounding, so these fields use `f32` math
/// throughout, not an `f64` running sum cast down afterward.
pub fn compute_stress(
    gw: usize,
    gh: usize,
    world: bool,
    plate_id: &[u16],
    plates: &[Plate],
    vel: f64,
    blur_r: f64,
) -> StressResult {
    compute_stress_typed(gw, gh, world, plate_id, plates, vel, blur_r, None)
}

/// [`compute_stress`], with each margin edge typed by the crust of the two cells it joins when `crust` is given
/// (negative = oceanic) instead of by the two plates' `base`: BR-1's window (`planet_window`, owner Ruling KC D1),
/// where one plate spans both continent and ocean, so a margin is a collision where it crosses a continent, a
/// subduction where it runs along a coast and an island arc at sea. The stress, the shear and the mask never read
/// the crust, so they are `compute_stress`'s whatever `crust` holds; with `None` this is `compute_stress` exactly.
#[allow(clippy::too_many_arguments)]
pub fn compute_stress_typed(
    gw: usize,
    gh: usize,
    world: bool,
    plate_id: &[u16],
    plates: &[Plate],
    vel: f64,
    blur_r: f64,
    crust: Option<&[f32]>,
) -> StressResult {
    let n = gw * gh;
    let mut raw = vec![0f32; n];
    let mut raw_s = vec![0f32; n];
    let mut dom_mag = vec![0f32; n];
    let mut boundary_mask = vec![0u8; n];
    let mut boundary_type = vec![0u8; n];

    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            let a = plate_id[i] as usize;
            // At most three forward neighbours, in the reference's order. A
            // fixed array, not a per-cell `Vec` (2026-11-15): the heap
            // allocation per cell was most of this loop's cost on the 6T
            // (`PERFORMANCE_BENCHMARKS.md` §12.6); the visiting order, and so
            // every addition below, is unchanged.
            let mut neighbors = [0usize; 3];
            let mut nn = 0usize;
            if x + 1 < gw {
                neighbors[nn] = i + 1;
                nn += 1;
            }
            if y + 1 < gh {
                neighbors[nn] = i + gw;
                nn += 1;
            }
            if world && x == gw - 1 {
                neighbors[nn] = y * gw;
                nn += 1;
            }
            for &j in &neighbors[..nn] {
                let b = plate_id[j] as usize;
                if b == a {
                    continue;
                }
                boundary_mask[i] = 1;
                boundary_mask[j] = 1;
                let (c, s, mag, bt) = stress_edge(&plates[a], &plates[b], vel);
                let bt = crust.map_or(bt, |cr| classify_boundary(cr[i] < 0.0, cr[j] < 0.0, c, s));
                // `raw[i] as f64 + c` (not `raw[i] + c as f32`): JS adds
                // the full f64 C to the f64-promoted array read and
                // rounds once — truncating c to f32 first would
                // double-round and can disagree with JS on the ULP.
                raw[i] = (raw[i] as f64 + c) as f32;
                raw[j] = (raw[j] as f64 + c) as f32;
                raw_s[i] = (raw_s[i] as f64 + s) as f32;
                raw_s[j] = (raw_s[j] as f64 + s) as f32;
                if mag >= dom_mag[i] as f64 {
                    dom_mag[i] = mag as f32;
                    boundary_type[i] = bt;
                }
                if mag >= dom_mag[j] as f64 {
                    dom_mag[j] = mag as f32;
                    boundary_type[j] = bt;
                }
            }
        }
    }

    // The two blurs read separate inputs: side by side, each unchanged.
    let (stress_field, shear_field) = rayon::join(
        || {
            let mut f = gauss_blur(&raw, blur_r, gw, gh, world);
            normalize_by_abs_max(&mut f);
            f
        },
        || {
            let mut f = gauss_blur(&raw_s, blur_r, gw, gh, world);
            normalize_by_abs_max(&mut f);
            f
        },
    );

    StressResult {
        boundary_mask,
        boundary_type,
        stress_field,
        shear_field,
    }
}

/// `computeFlexure()` (reference HTML lines 3105-3111): seeds a field
/// from `stressField` only at boundary cells, blurs it wide (3x the
/// normal blur radius — flexural wavelength is much longer than the
/// stress wavelength that produced it), then normalizes by max
/// magnitude.
pub fn compute_flexure(
    gw: usize,
    gh: usize,
    boundary_mask: &[u8],
    stress_field: &[f32],
    blur_r: f64,
    world: bool,
) -> Vec<f32> {
    let n = gw * gh;
    let mut raw = vec![0f32; n];
    for i in 0..n {
        if boundary_mask[i] != 0 {
            raw[i] = stress_field[i];
        }
    }
    let broad = gauss_blur(&raw, blur_r * 3.0, gw, gh, world);
    let mut mx = 1e-6f64;
    for &v in &broad {
        let v = (v as f64).abs();
        if v > mx {
            mx = v;
        }
    }
    broad.iter().map(|&v| (v as f64 / mx) as f32).collect()
}

/// `distanceToBoundary()` + the `ageField` normalization step that always
/// immediately follows it in `buildTectonicSubstrate` (reference HTML
/// lines 2860-2879 for the transform, 2779-2783 for the normalize) —
/// bundled into one function since nothing else in the pipeline reads the
/// raw chamfer distances, only the normalized `[0,1]` age.
///
/// Two-pass chamfer distance transform (forward pass top-left→bottom-right,
/// backward pass bottom-right→top-left) from every boundary cell — `1.4142`
/// is a literal diagonal-step cost in the original, not `2f64.sqrt()`
/// (`1.4142135...`), and must match exactly, not just approximately.
/// `wrap` (LC-32, Ruling LC item 32; `WorldParams::seam_fit`): on a planet the distance runs across the date line, so the age
/// is the same whichever column the map is cut at. The original has no such argument ("a margin distance that wraps around
/// the seam" is a gap its own source notes); `false` is its transform bit for bit.
pub fn build_age_field(gw: usize, gh: usize, boundary_mask: &[u8], wrap: bool) -> Vec<f32> {
    // Deliberately the literal `1.4142`, not `SQRT_2` (1.41421356...) --
    // matches the JS source's own diagonal-step constant exactly, not an
    // "improved" more-precise approximation of root 2.
    #[allow(clippy::approx_constant)]
    let d = infer::chamfer(boundary_mask, gw, gh, wrap, 1.4142);
    let mut maxd = 1e-6f64;
    for &v in &d {
        let v = v as f64;
        if v < 1e8 && v > maxd {
            maxd = v;
        }
    }
    d.iter().map(|&v| ((v as f64 / maxd).min(1.0)) as f32).collect()
}

/// `REF_CELLKM`/`TERRAIN_DETAIL_MAX_K`/`terrainDetailK()` (reference HTML,
/// near line 2636): raises relief-noise frequency once the map's real
/// cell size drops below the app's own literal default (800km / 2048px).
/// A no-op (returns 1) at or above that reference — only genuinely finer
/// configurations ease, capped at `TERRAIN_DETAIL_MAX_K`.
pub fn terrain_detail_k(gw: usize, map_width_km: f64) -> f64 {
    const REF_CELLKM: f64 = 800.0 / 2048.0; // the app's own 800km/2048px default, see doc above
    const TERRAIN_DETAIL_MAX_K: f64 = 16.0; // ease/detail multiplier cap, see doc above
    let mwk = if map_width_km > 0.0 { map_width_km } else { 800.0 };
    let cell_km = mwk / gw as f64;
    (REF_CELLKM / cell_km).clamp(1.0, TERRAIN_DETAIL_MAX_K)
}

/// `riverCoarseEase()` (reference HTML, near line 2672) —
/// `terrainDetailK`'s sibling on the size axis rather than the
/// resolution axis: eases the channel-initiation threshold for a
/// region/world *larger* than the app's own 800km default (finer
/// relief at small scale made drainage measurably sparser without this;
/// `docs/research/scale-invariant-terrain.md`). No-op at/below 800km,
/// same `TERRAIN_DETAIL_MAX_K` cap as `terrain_detail_k`, deliberately
/// never blended with grid width — a first cut that did regressed this
/// file's own low-resolution test battery, per the reference's own
/// comment.
pub fn river_coarse_ease(map_width_km: f64) -> f64 {
    const TERRAIN_DETAIL_MAX_K: f64 = 16.0; // same ease cap as terrain_detail_k, see doc above
    let mwk = if map_width_km > 0.0 { map_width_km } else { 800.0 };
    (mwk / 800.0).clamp(1.0, TERRAIN_DETAIL_MAX_K)
}

/// The share of the map's width, west of the date line, over which [`on_the_circle`] fades from one end of the noise into the
/// other. A labelled judgement: narrow enough to leave seven eighths of a planet as they were, wide enough that the fade does not
/// show: the finished land inside it is at most 4 % steeper than without it, and a quarter is no better (three planets,
/// `docs/evidence/refactor-r1.5-lc32-2026-12-23/README.md`).
const SEAM_BAND: f64 = 0.125;

/// Noise that meets itself at the date line (LC-32, Ruling LC item 32). `noise(x)` is a pattern read at a place `x` in cells on
/// a map `gw` cells round, whose own cycle need not fit `gw`: read at 0 and at `gw` it gives two answers. This reads it at `x`
/// brought into `0..gw` and, over the last [`SEAM_BAND`] of the way round, fades linearly into the same pattern one turn back,
/// which runs on into `noise(0)`. `build_geoid` (`cartalith-climate`) joins its noise the same way, over the whole width.
///
/// Outside the band, and for a place that is not warped over the edge, the answer is `noise(x)` bit for bit. Must never be used
/// on a map that is not a whole planet.
fn on_the_circle(x: f64, gw: usize, noise: impl Fn(f64) -> f64) -> f64 {
    let gw = gw as f64;
    let x = x.rem_euclid(gw);
    let n = noise(x);
    let t = (x / gw - (1.0 - SEAM_BAND)) / SEAM_BAND;
    if t <= 0.0 { n } else { n * (1.0 - t) + noise(x - gw) * t }
}

/// `computeHeterogeneity()` + `fillHeteroRows()` + `heteroParams()`
/// (reference HTML lines 3117-3125): low-frequency noise modulated by
/// tectonic age — old stable cratons show more internal diversity than
/// young near-boundary crust.
///
/// JS groups seed/hf/world into a params object only because fillHeteroRows
/// is shared between the sync and Web-Worker-pool paths; this port has no
/// worker pool to share with, so a bespoke struct here would exist solely
/// to satisfy this lint, not to serve a second caller.
///
/// `seam` (LC-32, `WorldParams::seam_fit`; read with `world` only): the noise meets itself at the date line
/// ([`on_the_circle`]). The reference's does not: 1.5 cycles round the map of a pattern that repeats every 2, the largest part
/// of the land's misfit there. `false` is the reference bit for bit.
#[allow(clippy::too_many_arguments)]
pub fn compute_heterogeneity(
    gw: usize,
    gh: usize,
    seed: i32,
    map_width_km: f64,
    world: bool,
    seam: bool,
    age: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
) -> Vec<f32> {
    let n = gw * gh;
    let hetero_seed = seed ^ 0x44bb;
    let hf = 1.5 * terrain_detail_k(gw, map_width_km);
    let oct = (js_round(hf).max(2.0)) as i32;
    // The noise repeats every `oct` units and the map is `hf` round, 1.5 against 2 on a planet of ordinary cells. Where it fits, the
    // fade would give the same numbers for more work.
    let joins = world && seam && hf % f64::from(oct) != 0.0;
    let mut out = vec![0f32; n];
    // Per-row parallel: `out[i]` depends only on `x, y, age[i]` and the
    // (read-only) warp fields, never another cell -- exact, not
    // approximate (CPU_MULTITHREADING_SCOPE.md). The max-finding/rescale
    // passes below stay sequential: a single O(n) scan is not the
    // bottleneck here (the fbm calls above are), and max is the only
    // reduction, so parallelizing it would add risk for no measurable gain.
    out.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        #[allow(clippy::needless_range_loop)] // x also drives i, wx, wy below
        for x in 0..gw {
            let i = y * gw + x;
            let wx = x as f64 + warp_x.map_or(0.0, |w| w[i] as f64);
            let wy = y as f64 + warp_y.map_or(0.0, |w| w[i] as f64);
            let low_n = if world {
                let noise = |x: f64| pfbm(x * hf / gw as f64, wy * hf / gw as f64, hetero_seed, oct);
                if joins { on_the_circle(wx, gw, noise) } else { noise(wx) }
            } else {
                fbm(wx * hf / gw as f64, wy * hf / gw as f64, hetero_seed)
            } - 0.5;
            row[x] = (low_n * (0.3 + 0.7 * age[i] as f64)) as f32;
        }
    });
    let mut mx = 1e-6f64;
    for &v in &out {
        let v = (v as f64).abs();
        if v > mx {
            mx = v;
        }
    }
    for v in &mut out {
        *v = (*v as f64 / mx) as f32;
    }
    out
}

/// `computeResistance()` (reference HTML lines 3132-3139): erosion
/// resistance from crust type (continental base = harder) and tectonic
/// age (older = more resistant). Used later to spatially modulate
/// stream-power erodibility.
pub fn compute_resistance(
    gw: usize,
    gh: usize,
    plate_id: &[u16],
    plates: &[Plate],
    age_field: &[f32],
) -> Vec<f32> {
    let n = gw * gh;
    let mut resistance = vec![0f32; n];
    // `resistance[i] = f(plate_id[i], age_field[i])` -- no cross-cell
    // dependency, exact under parallel execution (CPU_MULTITHREADING_SCOPE.md).
    resistance.par_iter_mut().enumerate().for_each(|(i, r)| {
        let pl = plates[plate_id[i] as usize];
        let crustal = pl.base.max(0.0);
        *r = (crustal * 0.6 + age_field[i] as f64 * 0.4).min(1.0) as f32;
    });
    resistance
}

/// The tectonic "formula weights" `heightParams()` bundles in JS
/// (`state.tect.alpha`/`.beta`/`.age`/`.flexure`/`.hetero`/`.ridged`) —
/// grouped here because they're a real conceptual unit (the height
/// formula's own tuning knobs), unlike `compute_heterogeneity`'s params,
/// which JS only bundles to share code with a worker pool this port
/// doesn't have.
pub struct HeightParams {
    pub nf: f64,
    pub seed: i32,
    pub a: f64,
    pub b: f64,
    pub age_inf: f64,
    pub fwt: f64,
    pub hwt: f64,
    pub world: bool,
    /// LC-32 (`WorldParams::seam_fit`; read with `world` only): the roughness meets itself at the date line where the map is not
    /// a whole number of its cycles round ([`on_the_circle`]): a map marked as a whole world but only a few hundred km wide.
    pub seam: bool,
    pub ridged: bool,
}

/// `fillHeightRows()` / `heightParams()` (reference HTML lines 2335-2344)
/// — **the height formula**: tectonic base + boundary stress/orogeny +
/// flexure + heterogeneity + ridged/value-noise roughness, damped by
/// tectonic age. `MVP_SCOPE.md` point 2: reproduce exactly, do not
/// improve (`DECISIONS.md` §7) — this function is a literal transcription
/// of the JS formula's term order and weights, not a reformulation.
#[allow(clippy::too_many_arguments)]
pub fn compute_height(
    gw: usize,
    gh: usize,
    base_field: &[f32],
    stress: &[f32],
    flex: &[f32],
    hetero: &[f32],
    age: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    oro: Option<&[f32]>,
    p: &HeightParams,
) -> Vec<f32> {
    let n = gw * gh;
    // The noise repeats every 5 units; `nf` is 5 on a planet of ordinary cells, which fits.
    let joins = p.world && p.seam && p.nf % 5.0 != 0.0;
    let mut field = vec![0f32; n];
    // `field[i]` reads only cell `i`'s own inputs across every field
    // parameter here -- no cross-cell dependency, exact under parallel
    // execution (CPU_MULTITHREADING_SCOPE.md). This is the most
    // fbm/pridged-heavy per-cell loop in the crate, so the real timing win
    // is expected to come mostly from here.
    field.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        #[allow(clippy::needless_range_loop)] // x also drives i, wx, wy below
        for x in 0..gw {
            let i = y * gw + x;
            let sf = stress[i] as f64;
            let t = match oro {
                Some(o) => o[i] as f64 + sf.min(0.0),
                None => sf,
            };
            let bs = base_field[i] as f64;
            let rug = js_exp(-(age[i] as f64) * (1.0 + p.age_inf * 6.0));
            let wx = x as f64 + warp_x.map_or(0.0, |w| w[i] as f64);
            let wy = y as f64 + warp_y.map_or(0.0, |w| w[i] as f64);
            let nx = wx * p.nf / gw as f64;
            let ny = wy * p.nf / gw as f64;
            let n_val = (if p.world {
                let noise = |x: f64| {
                    let nx = x * p.nf / gw as f64;
                    if p.ridged { pridged(nx, ny, p.seed, 5) } else { pfbm(nx, ny, p.seed, 5) }
                };
                if joins { on_the_circle(wx, gw, noise) } else { noise(wx) }
            } else if p.ridged {
                ridged(nx, ny, p.seed)
            } else {
                fbm(nx, ny, p.seed)
            }) - 0.5;
            row[x] = (0.5
                + p.a * (0.40 * bs + 0.50 * t)
                + p.fwt * flex[i] as f64
                + p.hwt * hetero[i] as f64
                + p.b * n_val * (0.25 + 0.75 * rug)) as f32;
        }
    });
    field
}

/// `normalize()` (reference HTML lines 4930-4935), CPU path only — the
/// GPU path is unavailable headless, and JS itself falls back to this
/// exact code when it is. Min-max stretch to `[0,1]` (`MVP_SCOPE.md`
/// point 3); `mx-mn||1` guards a flat field (JS's `||` treats `0` as
/// falsy, so a zero range falls back to dividing by `1`, not `NaN`).
pub fn normalize_field(field: &[f32]) -> Vec<f32> {
    let mut mn = f64::INFINITY;
    let mut mx = f64::NEG_INFINITY;
    for &v in field {
        let v = v as f64;
        if v < mn {
            mn = v;
        }
        if v > mx {
            mx = v;
        }
    }
    let range = mx - mn;
    let range = if range == 0.0 { 1.0 } else { range };
    field.iter().map(|&v| ((v as f64 - mn) / range) as f32).collect()
}

/// `FEATURE_RADIUS_MAX_FRAC`/`clampFeatureRadiusCells()` (reference HTML,
/// near line 3485): a single volcano or crater can't exceed ~12% of the
/// shorter grid axis, however large its real-km radius would compute to.
const FEATURE_RADIUS_MAX_FRAC: f64 = 0.12;

/// Caps `rad_cells` at [`FEATURE_RADIUS_MAX_FRAC`] of the shorter grid axis.
fn clamp_feature_radius_cells(rad_cells: f64, gw: usize, gh: usize) -> f64 {
    rad_cells.min(gw.min(gh) as f64 * FEATURE_RADIUS_MAX_FRAC)
}

/// Adds `delta` to `field[i]` and rounds to `f32` immediately — mirrors a
/// single JS `field[i]+=delta` on a `Float32Array`. `stampOneCrater` calls
/// this multiple times per cell (crater bowl, rim, basin ringing), and
/// each is its own read-modify-write-with-rounding step in JS, not one
/// `f64` accumulation rounded once at the end — see the doc comment on
/// `stamp_one_crater` for why that distinction is load-bearing here.
fn add_rounded(field: &mut [f32], i: usize, delta: f64) {
    field[i] = (field[i] as f64 + delta) as f32;
}

/// Which edifice profile the volcanism stamps build.
///
/// # What the reference actually does, and what it does not
///
/// `stampOneVolcano` (reference HTML lines 3466-3473) is **not** a Gaussian —
/// it is a power-law cone, `H*(1-t)^(1.6-age*0.8)`, mildly concave-up. But it
/// is a *single* profile: the same exponent shapes a 200 m scoria cone and a
/// 7 000 m shield, and the 70/25/5 size roll in `placeSizedVolcano` varies only
/// height and radius (and all three classes land at the same ~1:10 aspect). No
/// edifice-type distinction exists anywhere in it, and `FUNCTION_INDEX.md`'s
/// one-line summary of it — "cone with crater and noise" — is wrong on the last
/// word: there is no roughness term at all.
///
/// Its summit depression is exactly the thing this lane was opened for.
/// `add -= H*0.5*(1-t/0.16)` subtracts a linear inverted cone from the profile,
/// so the deepest point is a *point* at dead centre: no flat floor, no
/// ring-fault wall. It is a crater painted on a cone, not a collapse.
///
/// [`EdificeModel::Reference`] is that code, unchanged and still what every
/// golden pins. [`EdificeModel::Morphological`] replaces the profile with three
/// shapes chosen by the volcanic setting `stamp_volcanoes_provinces` already
/// classifies and then discards, a summit depression that is a genuine
/// collapse, and two-scale flank relief.
///
/// **Gated, and the two boundaries default differently.**
/// `cartalith_engine::WorldParams::defaults()` keeps `edifice_model: false` —
/// every golden pins the reference's single-cone profile, so the engine
/// crate's own default cannot move it. `cartalith_engine::params::defaults()`
/// — what the shipping app actually generates with — sets it `true`.
/// It moves the height field, so lithology, biomes, carrying capacity,
/// settlements, roads and sea routes move with it — the same blast radius
/// `DECISIONS.md` §7l had to authorise for craters, and that authorisation
/// was *for craters*. Corrected 2026-09-27: this previously said "default-off
/// at both boundaries", which stopped being true once the app turned it on.
///
/// `Eq` was dropped 2026-10-24 (VA-5): [`EdificeModel::Morphometric`] carries
/// an `f64`. Nothing compared the model by `Eq` alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum EdificeModel {
    /// `stampOneVolcano` exactly.
    #[default]
    Reference,
    /// Setting-driven shield/stratocone/scoria-cone profiles, a collapsed
    /// summit, and multi-scale flank relief.
    Morphological,
    /// [`Self::Morphological`] with VA-5's morphometry corrections
    /// (`VOLCANO_APPEARANCE_RESEARCH.md` §6.4, owner Ruling CW: "cinder
    /// footprint and Strato crater first"): a scoria cone's radius from its
    /// height at the fresh H/W of [`CINDER_FRESH_HW`] instead of the
    /// reference's 2-10 km draw, and a summit crater of
    /// [`STRATO_CRATER_KM`] on every stratocone but a minority
    /// ([`STRATO_CALDERA_SHARE`], picked by position) that keeps the
    /// caldera. `m_per_unit` is the engine's metres per normalised height
    /// unit (`peak_m / (1 - sea)`), the factor that turns the stamp's own
    /// normalised summit height into the metres the cone will stand. No RNG
    /// draw is added or moved: the reference's radius draw is still made and
    /// then overridden, so the stream (and every edifice's position, setting
    /// and age) is the morphological model's exactly. Behind
    /// `VolcanismParams::morphometry`: off on the parity path, on in the app
    /// since owner Ruling CX item 1 (2026-10-24).
    ///
    /// `cinder_grid_law` (owner Ruling CX item 4, 2026-10-24): size a scoria
    /// cone to the height it will **keep** in the final field
    /// ([`CINDER_KEPT_SHARE`] of its stamped height), never below
    /// [`CINDER_MIN_RADIUS_CELLS`] grid cells, instead of to the stamped
    /// height. `false` is VA-5's law exactly.
    ///
    /// `gully_by_kind` (owner Ruling CO item 2, 2026-12-01 build): the flank
    /// gullies spaced in kilometres by kind ([`gully_spacing_km`]), faded out
    /// where the grid cannot hold that spacing, and cut no deeper than
    /// [`EDIFICE_GULLY_CONE_CAP`] of the cone's own height above its toe, so a
    /// gully floor falls all the way to the toe ([`Edifice::by_kind`]).
    /// `false` is the shipped 4-cell law exactly, by control flow.
    ///
    /// `cinder_floor_cull` (owner Ruling IU item 4, option E, 2026-12-05):
    /// a scoria cone whose grid floor ([`CINDER_MIN_RADIUS_CELLS`] x the cell's
    /// km) exceeds [`CINDER_CULL_FLOOR_KM`] on the ground is **not stamped**
    /// into the world (see [`cinder_floor_culled`]): no height and no
    /// `volcanic_field` claim; its table row (pin, mark, colour) is recorded
    /// exactly as before.
    /// Needs `cinder_grid_law` (the floor only exists under it). `false`
    /// stamps every cone, by control flow.
    ///
    /// `age_weathering` (R1.5 step C-5, owner Ruling LC item 11, CO-1): the
    /// height, the summit crater and the flank gullies follow the edifice's
    /// own years by kind ([`volcano_age::weathering`], [`Edifice::aged`]), in
    /// place of the draw's one damping for all. No draw is added and
    /// `volcanic_field` does not move. `gully_by_kind` is not read with it
    /// (Ruling JG keeps that law off; the ageing has its own gully term).
    /// `false` is the age-blind stamp, by control flow.
    ///
    /// `height_limit` (R1.5 step C-11, owner Ruling LC item 61): no volcano
    /// stands higher than [`height_limit_m`] allows its kind. It only lowers,
    /// before the scoria cone's radius is taken from the height. No draw
    /// moves. Where volcanoes overlap they are joined within the same limits
    /// and not added up ([`volcano_piles`]). `false` keeps every height and
    /// every sum, by control flow.
    Morphometric { m_per_unit: f64, cinder_grid_law: bool, gully_by_kind: bool, cinder_floor_cull: bool, age_weathering: bool, height_limit: bool },
}

/// The metres one drawn metre may stand for, [`height_limit_m`]: `0.9 / (1 - 0.42)`, about 1.55.
///
/// The stamp divides a drawn height by the peak and multiplies by 0.9; the map reads a unit as `peak / (1 - sea)` metres. So one
/// drawn metre becomes `0.9 / (1 - sea)` metres, more the higher the sea stands: 1.55 at the reference's own sea level of 0.42
/// (`state.sea`, `WorldParams::defaults`), 5.8 at 0.84. The heights were chosen on a map at 0.42, so what they come to there is what
/// they were meant to be, and an ordinary map keeps it.
pub const DRAWN_METRE_STANDS: f64 = 0.9 / (1.0 - 0.42);

/// The highest scoria cone, metres from its base to its crater's rim: Paricutin, 424 m over the fields it grew in (as Wikipedia gives it; no source was found that
/// names a higher one, nor one that calls it the highest). Most stay under 300 m (`VOLCANO_APPEARANCE_RESEARCH.md` section 2.2).
pub const HIGHEST_CINDER_M: f64 = 424.0;
/// The highest stratocone, metres from base to summit: Kilimanjaro, about 4 900 m over its plateau (Wikipedia). Most arc cones stand 2 000 to 2 500 m
/// (Davidson and De Silva 2000).
pub const HIGHEST_STRATO_M: f64 = 4900.0;
/// The highest shield, metres from base to summit: Mauna Kea, about 10 200 m from the floor of the ocean (USGS).
pub const HIGHEST_SHIELD_M: f64 = 10_200.0;

/// **What a volcano drawn `drawn_m` metres high may stand at most**, metres from its base to the tip of its cone (R1.5 step C-11, owner Ruling LC item 61):
/// what the draw comes to on a map at the reference's sea level ([`DRAWN_METRE_STANDS`]), and never over the highest of its kind on Earth.
///
/// A scoria cone's crater is so wide that its tip is never there: what stands is the rim, `(1 - rim)^b` of the tip, so its limit is the
/// tip over a rim of [`HIGHEST_CINDER_M`]. The kinds this is not asked for (domes, maars, the supervolcano, flood basalt) have their own sizes in metres
/// (`volcano_kinds`) and no limit here.
pub fn height_limit_m(kind: EdificeKind, drawn_m: f64) -> f64 {
    let highest = match kind {
        EdificeKind::Cinder => {
            let s = edifice_shape(kind);
            HIGHEST_CINDER_M / edifice_cone(1.0, s.a, s.b, s.rim)
        }
        EdificeKind::Strato => HIGHEST_STRATO_M,
        EdificeKind::Shield => HIGHEST_SHIELD_M,
        EdificeKind::Dome | EdificeKind::Maar | EdificeKind::Supervolcano | EdificeKind::FloodBasalt => f64::INFINITY,
    };
    (drawn_m * DRAWN_METRE_STANDS).min(highest)
}

/// **Ruling CX item 4**: the share of its stamped height a scoria cone keeps
/// in the final field, measured, not cited: VA-5's census (five app worlds,
/// 2048 x 1311 at 800 km, 2026-10-24) read a median of 0.42-0.46 of the
/// stamped height at every radius of at least 2.5 cells (erosion, diffusion
/// and the field's renormalisation take the rest). A radius sized to the
/// stamped height therefore drew cones about half as steep as the cited
/// fresh H/W (0.06-0.12 against 0.15-0.21); sized to this share of it, the
/// final cones read 0.13-0.17 (`STATUS.md`, 2026-10-24).
pub const CINDER_KEPT_SHARE: f64 = 0.45;

/// **Ruling CX item 4**: the smallest radius, in grid cells, the grid-aware
/// cinder law gives a cone. Measured, not cited: the two census cones under
/// 2.5 cells kept 0.31 of their height against 0.42-0.46 above it, so a
/// narrower cone loses its shape to the grid. A cone the law would make
/// narrower stays at this floor and stands less steep than the cited ratio
/// (the honest limit of a 0.39 km cell). Floors of 2.0 and 2.5 measured
/// alike on four of the five worlds.
pub const CINDER_MIN_RADIUS_CELLS: f64 = 2.5;

/// **Ruling IU item 4 (option E)**: the widest a scoria cone's grid floor may
/// be on the ground before the cone is left out of the height field, km. The
/// owner's number (2026-12-05): a real cone is under a few km across, so a
/// floor that forces one past 5 km of radius (a cell wider than 2 km, i.e.
/// every world-scale map: 19.6 km at 40 075 km across 2048 cells) draws a
/// blob that is not a cone; 800 km (0.39 km a cell) and 3 000 km (1.46 km) sit
/// under it, so those worlds are untouched.
pub const CINDER_CULL_FLOOR_KM: f64 = 5.0;

/// Whether Ruling IU item 4's cull applies to a cone drawn at `cell_km` per
/// cell: the grid floor on the ground is strictly over [`CINDER_CULL_FLOOR_KM`].
/// Must never: depend on the cone's height or position (the cull is a
/// property of the grid's resolution, so a world is culled whole or not at
/// all), or fire for a cell at or under 2 km.
pub fn cinder_floor_culled(cell_km: f64) -> bool {
    CINDER_MIN_RADIUS_CELLS * cell_km > CINDER_CULL_FLOOR_KM
}

/// A fresh scoria cone's height over its basal width: `Hco = 0.179 Wco`
/// (Wood 1980, N = 9, r = 0.98, matching Porter 1972's Mauna Kea cones;
/// research §2.2).
pub const CINDER_FRESH_HW: f64 = 0.179;

/// The radius, km, of the summit crater a stratocone without a caldera
/// carries: Pike & Clow 1981's commonest stratocone class has a crater
/// under 1.0-1.5 km across (research §2.2), so 0.6 km of radius (a
/// judgement inside that band).
pub const STRATO_CRATER_KM: f64 = 0.6;

/// The share of stratocones that keep the collapse caldera under
/// [`EdificeModel::Morphometric`]. A judgement: the research names no
/// global share; Pike & Clow class the caldera stratocone as the less
/// common one. Picked by a hash of the centre, never an RNG draw.
pub const STRATO_CALDERA_SHARE: f64 = 0.2;

/// A summit crater's depth below its rim as a fraction of the edifice
/// height, for a stratocone without a caldera. A judgement: a crater, not a
/// collapse, about a quarter of the caldera's 0.35.
pub const STRATO_CRATER_DEPTH: f64 = 0.08;

/// The volcanic setting a placement was made in.
///
/// This is not new information: `stampVolcanoesProvinces` already rolls
/// arc/rift/hotspot per province and hands it to `placeProvinceVolcanoes`,
/// which uses it to pick *where* the volcano goes and then throws it away.
/// Nothing downstream of placement has ever seen it. Driving the edifice
/// profile from it is plumbing, not classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolcanicSetting {
    /// Convergent margin. Andesitic stratocones.
    Arc,
    /// Divergent margin. Basaltic, fissure-fed: low shields and scoria cones.
    Rift,
    /// Intraplate chain. Basaltic shields.
    Hotspot,
    /// `stamp_volcanoes_simple`, which classifies nothing.
    Unclassified,
}

/// One stamped edifice, as the GF-1 geology stage needs it: where it is, how
/// big, how tall (the normalised height `stamp_one_volcano` computed), and
/// the setting it was placed in.
///
/// VA-0/VA-1 (`VOLCANO_APPEARANCE_RESEARCH.md` §7, owner Ruling CW) added
/// `kind` and `age`: before them the morphology and the per-edifice age draw
/// were used to shape the stamp and then discarded, so no consumer could tell
/// a fresh cinder cone from a 2 Ma shield. Both are recorded from values the
/// stamp already had in hand -- no new draw, no new arithmetic on `field` --
/// so recording them cannot move a generated byte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedEdifice {
    pub setting: VolcanicSetting,
    pub cx: f64,
    pub cy: f64,
    /// Radius in cells, after `stamp_one_volcano`'s own `max(2)`.
    pub r: f64,
    /// Summit height in normalised units, `stamp_one_volcano`'s own `h`.
    pub h: f64,
    /// The morphology the stamp drew, or `None` under
    /// [`EdificeModel::Reference`], which draws the reference's one-exponent
    /// cone and has no morphology to record (never a guessed kind: a reader
    /// dashes it).
    pub kind: Option<EdificeKind>,
    /// The edifice's own age draw, `0..=1`, exactly as `stamp_one_volcano`
    /// received it (`place_province_volcanoes`' `rng * volc_age`, or a
    /// hotspot chain's age-progressive value). Read it as years only through
    /// [`volcano_attr::years`]; never read the draw itself as years.
    pub age: f64,
    /// The edifice's age in years, under the age map it was recorded with:
    /// `Some(`[`volcano_attr::respread_age_years`]`(age))` for every edifice
    /// stamped since owner Ruling CX item 2 (2026-10-24) re-spread the ages,
    /// and `None` for a table saved before it, which [`volcano_attr::years`]
    /// reads under Ruling CW's map (`legacy_age_years`) so an old project
    /// reopens with the ages, activity and colours it was saved with. Derived
    /// from `age` alone and recorded so a row names its own map; generation
    /// never reads it back.
    pub years: Option<f64>,
    /// `(floor, rim)` of this edifice's summit depression as fractions of
    /// its radius, when it differs from its kind's shape table: a VA-5
    /// stratocone with a summit crater instead of a caldera
    /// ([`EdificeModel::Morphometric`]). `None` is the kind's own table
    /// ([`volcano_attr::zones`] answers either way).
    pub crater: Option<(f64, f64)>,
    /// The trend of the rift this edifice sits on, radians in `0..PI` (an
    /// axis; `atan2(dy, dx)` on the grid), read off the plate boundary at
    /// generation by [`rift_trend::rift_trend`] (owner Ruling DB item 1,
    /// 2026-10-25). `Some` only for a [`VolcanicSetting::Rift`] edifice whose
    /// vent has a boundary within reach, and only in a table generated since
    /// the ruling: `None` for every other edifice and for every table saved
    /// before it, which then reopens as it was saved (no fissure is drawn and
    /// a shield's rift zones keep their hashed bearing). Recorded beside the
    /// edifice, never read back by generation: no generated value moves.
    pub rift_bearing: Option<f64>,
}

/// What the volcano stampers record when asked (`*_traced`): every edifice,
/// and per cell the index of the one that won `volcanic_field`'s max.
/// Transient -- the engine builds the geology column from it and drops it.
#[derive(Clone, Debug)]
pub struct VolcanoTrace {
    pub edifices: Vec<PlacedEdifice>,
    /// Index into `edifices`, or [`VolcanoTrace::NONE`] where no edifice
    /// raised `volcanic_field` above 0.
    pub winner: Vec<u32>,
}

impl VolcanoTrace {
    /// No edifice won this cell. Not an index: the stampers place at most
    /// `volc_count` (an `i32`) edifices, far below `u32::MAX`.
    pub const NONE: u32 = u32::MAX;

    /// An empty trace over `n` cells: no edifices placed yet, every cell
    /// unwon.
    pub fn new(n: usize) -> Self {
        VolcanoTrace { edifices: Vec::new(), winner: vec![Self::NONE; n] }
    }

    /// The edifice that won cell `i`, if any.
    pub fn winner_at(&self, i: usize) -> Option<&PlacedEdifice> {
        match self.winner.get(i).copied() {
            Some(Self::NONE) | None => None,
            Some(k) => self.edifices.get(k as usize),
        }
    }
}

/// The edifice morphologies this model distinguishes: the three the stampers
/// draw ([`edifice_kind`]) and VA-6's four kinds, which only
/// `volcano_kinds` makes.
///
/// `pub` since VA-1 (Ruling CW) so the per-volcano record
/// ([`PlacedEdifice::kind`]) can carry it to the save and the renderer; its
/// shape constants ([`edifice_shape`]) stay private to this crate, and
/// [`volcano_attr::zone_fractions`] is the one read-only view of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdificeKind {
    /// Scoria/cinder cone: small, near-straight-sided at the angle of repose,
    /// with a summit crater that is a large fraction of its own base.
    Cinder,
    /// Stratovolcano: steep near the summit, decaying to a long gentle apron —
    /// strongly concave-up in cross-section.
    Strato,
    /// Shield: broad flat summit region, low mid-flank slope, tapering toe.
    Shield,
    /// VA-6 lava dome (`volcano_kinds::late_kinds`): a low, flat-topped
    /// dome of viscous dacite on a stratocone's upper flank. Never drawn by
    /// [`edifice_kind`]: only `volcano_kinds` makes one, and stamps it with
    /// its own profile.
    Dome,
    /// VA-6 maar (`volcano_kinds::late_kinds`): a phreatomagmatic crater cut
    /// below the ground in a low tuff ring, beside a scoria cone where the
    /// ground holds water. Never drawn by [`edifice_kind`].
    Maar,
    /// VA-6 supervolcano (owner Ruling DJ item 3, 2026-10-25): an old, quiet
    /// collapse caldera with an ash apron where a hotspot sits under a
    /// continent (`volcano_kinds::supervolcano_site`). Never drawn by
    /// [`edifice_kind`]: the youngest continental hotspot edifice's row is
    /// re-kinded to it once its caldera is stamped
    /// (`volcano_kinds::record_supervolcano`); at most one a world.
    Supervolcano,
    /// VA-6 flood basalt (owner Ruling DJ item 4): a large igneous province
    /// at the old end of a continental hotspot track, **render-only** -- it
    /// never moves the height field; its row only tells Satellite relief to
    /// draw a dark trap plateau (`volcano_kinds::flood_basalt_row`). Never
    /// drawn by [`edifice_kind`].
    FloodBasalt,
}

/// One edifice morphology's shape constants, for `h(t) = H*(1 - t^a)^b` over
/// the normalized radius `t ∈ [0,1]`.
///
/// Choosing that two-exponent family (rather than the reference's one-exponent
/// `(1-t)^p`) is what buys the shield: with `a = 1` the summit slope is
/// `-b·H/R`, non-zero for every `b`, so a flat summit is unreachable — and
/// `b < 1`, the only way to get a convex flank out of one exponent, sends the
/// slope at the toe to infinity. `a = 2` puts a zero-slope summit and a
/// zero-slope toe on the same curve with the maximum slope in between, which is
/// the shield profile.
#[derive(Clone, Copy, Debug)]
struct EdificeShape {
    /// Radial exponent. `1.0` = summit is a cone tip; `2.0` = flat summit.
    a: f64,
    /// Summit exponent. Larger = steeper summit and longer gentle apron.
    b: f64,
    /// Summit-depression rim, as a fraction of the edifice radius.
    rim: f64,
    /// Flat-floor radius, as a fraction of the edifice radius.
    floor: f64,
    /// Floor depth below the rim, as a fraction of the edifice height.
    depth: f64,
    /// Flank relief amplitude, as a fraction of the edifice height.
    rough: f64,
}

/// Shape constants per morphology.
///
/// The slopes these produce, at the reference's own height/radius draws:
/// a stratocone (2 000 m over 20 km) reaches ~15° near the summit against the
/// reference cone's ~9°, and a shield (5 000 m over 55 km) peaks at ~8° on the
/// mid-flank with a level summit. Both are still gentler than the real thing
/// (a scoria cone stands at 30-33°, a stratocone summit at ~30°) because the
/// *footprints* are the reference's and they are far too wide for the heights
/// drawn with them — 1:10 for every class. Widening the aspect ratio is a
/// separate change with a separate blast radius; this lane changes shape only.
///
/// Summit-depression geometry, in edifice-radius fractions:
/// - Scoria cones carry proportionally huge craters — a real one's crater is a
///   third of its base diameter — hence `rim: 0.38`.
/// - `Strato`'s 0.35-of-height collapse is Crater-Lake-shaped: the summit is
///   gone, not dimpled.
/// - Shield calderas are shallow relative to a vast edifice (Mokuʻāweoweo is
///   ~180 m on a ~4 km-high shield, so ~0.045); `depth: 0.10` overstates that
///   deliberately, because at grid resolution a truer value rounds to nothing.
///   Same reasoning for `rim: 0.12` against a real ~0.05.
fn edifice_shape(kind: EdificeKind) -> EdificeShape {
    match kind {
        EdificeKind::Cinder => {
            EdificeShape { a: 1.0, b: 1.15, rim: 0.38, floor: 0.16, depth: 0.30, rough: 0.05 }
        }
        EdificeKind::Strato => {
            EdificeShape { a: 1.0, b: 2.60, rim: 0.24, floor: 0.11, depth: 0.35, rough: 0.10 }
        }
        EdificeKind::Shield => {
            EdificeShape { a: 2.0, b: 1.40, rim: 0.12, floor: 0.05, depth: 0.10, rough: 0.05 }
        }
        // VA-6's two kinds are never stamped through `Edifice` (their own
        // profiles are in `volcano_kinds`); these rows exist for
        // `volcano_attr::zone_fractions`. A dome has no summit depression; a
        // maar's crater rim is `1 / MAAR_OUTER` of its record's radius (the
        // tuff ring's outer edge) and its floor `0.3 / MAAR_OUTER`.
        EdificeKind::Dome => EdificeShape { a: 4.0, b: 0.5, rim: 0.0, floor: 0.0, depth: 0.0, rough: 0.0 },
        EdificeKind::Maar => EdificeShape {
            a: 2.0,
            b: 1.0,
            rim: 1.0 / volcano_kinds::MAAR_OUTER,
            floor: 0.3 / volcano_kinds::MAAR_OUTER,
            depth: 0.0,
            rough: 0.0,
        },
        // Ruling DJ: a supervolcano row's radius is its ash apron's reach
        // along the caldera's long axis (`SUPER_APRON_OUT` semi-major axes),
        // so the caldera's rim is `1 / SUPER_APRON_OUT` of it and its floor
        // the ring-fault wall's inner edge (`0.85` of the rim, the stamp's
        // own wall). The row records the same pair in `crater`; this row is
        // the fallback a reader without it gets. A flood basalt has no
        // summit depression (`volcano_attr::summit_zone_t` answers `None`).
        EdificeKind::Supervolcano => EdificeShape {
            a: 1.0,
            b: 1.0,
            rim: 1.0 / volcano_kinds::SUPER_APRON_OUT,
            floor: 0.85 / volcano_kinds::SUPER_APRON_OUT,
            depth: 0.0,
            rough: 0.0,
        },
        EdificeKind::FloodBasalt => EdificeShape { a: 1.0, b: 1.0, rim: 0.0, floor: 0.0, depth: 0.0, rough: 0.0 },
    }
}

/// Which edifice a setting builds at a given size class.
///
/// **Takes no RNG.** `size_roll` is the `r` draw `place_sized_volcano` has
/// already made for the 70/25/5 height/radius classes, reused rather than
/// re-drawn, so switching the model on cannot shift the random stream by a
/// single call — which is what makes `volcanic_field` bit-identical between the
/// two models and gives `volcano_edifice.rs` its stream test.
fn edifice_kind(setting: VolcanicSetting, size_roll: f64) -> EdificeKind {
    let big = size_roll >= 0.70;
    match setting {
        // Subduction arcs build stratocones, with scoria cones as the small
        // parasitic and monogenetic vents around them.
        VolcanicSetting::Arc => {
            if big {
                EdificeKind::Strato
            } else {
                EdificeKind::Cinder
            }
        }
        // Divergent margins are basaltic: low shields and scoria cones. A rift
        // stratocone is the wrong magma.
        VolcanicSetting::Rift => {
            if big {
                EdificeKind::Shield
            } else {
                EdificeKind::Cinder
            }
        }
        // Hotspots are shields at every size — a small one is a young shield,
        // not a different edifice.
        VolcanicSetting::Hotspot => EdificeKind::Shield,
        // `stamp_volcanoes_simple` classifies nothing, so fall back to the
        // reference's own three size-class labels ("small cinder cones,
        // stratovolcanoes, large shields" — `place_sized_volcano`'s own doc).
        VolcanicSetting::Unclassified => {
            if size_roll < 0.70 {
                EdificeKind::Cinder
            } else if size_roll < 0.95 {
                EdificeKind::Strato
            } else {
                EdificeKind::Shield
            }
        }
    }
}

/// Target spacing between radial gullies at mid-flank, in cells. Below about
/// three the gullies alias into per-cell noise; above about six a small cone
/// gets two of them and reads as lopsided rather than dissected.
const EDIFICE_GULLY_SPACING_CELLS: f64 = 4.0;

/// **Ruling CO item 2**: the mid-flank spacing between radial gullies a kind
/// is dissected at, in kilometres, under [`EdificeModel::Morphometric`]'s
/// `gully_by_kind`. Labelled judgements, ranked by the cited behaviour
/// (`VOLCANO_APPEARANCE_RESEARCH.md` §2.3), not cited spacings: the research
/// cites no spacing in kilometres for any kind.
/// - Strato 1.5 km: the spacing the shipped 4-cell law gives at 800 km
///   (`archive/EDIFICE_AND_STREAKS_2026-10-18.md`, "close to real
///   radial-valley spacing", itself a judgement), so an 800 km stratocone
///   keeps its gullies.
/// - Cinder 0.3 km: scoria-cone gullies are rills on a cone 1-5 km across
///   (Wood 1980's Colton stage 3); always finer than the app's grid, so the
///   fade below removes them at generation and the tile furrows
///   (`edifice_furrows`) draw them at zoom.
/// - Shield 6 km, four times the stratocone's: basaltic shields are
///   dissected far less than stratocones ("as Mauna Loa is", the follow-up's
///   recommendation 4).
/// Every other kind carries no roughness (`EdificeShape::rough` 0), so its
/// value is never read; it answers the stratocone's.
fn gully_spacing_km(kind: EdificeKind) -> f64 {
    match kind {
        EdificeKind::Cinder => 0.3,
        EdificeKind::Shield => 6.0,
        _ => 1.5,
    }
}

/// **Ruling CO item 2**: the spacing, in cells, at and above which a gully is
/// cut at full depth, and the one below which it is not cut at all; between
/// them the depth fades by a smoothstep. The upper bound is the shipped
/// [`EDIFICE_GULLY_SPACING_CELLS`] (the spacing below which the gullies
/// alias into per-cell noise, its own doc); the lower is half of it, a
/// labelled judgement: a 2-cell period is the grid's Nyquist limit.
const EDIFICE_GULLY_FADE_CELLS: (f64, f64) = (2.0, EDIFICE_GULLY_SPACING_CELLS);

/// **Ruling CO item 2**: the most a gully may cut, as a share of the cone's
/// own height above its toe at the same radius. Because the cap falls with
/// the cone, the gully floor falls monotonically to the toe and leaves no
/// closed hollow on the lower flank (the pit mechanism of
/// `archive/EDIFICE_AND_STREAKS_2026-10-18.md`: the shipped `4u(1-u)`
/// envelope shallows faster than a concave cone falls). 0.5 is a labelled
/// judgement: a gully never removes more than half the ground standing
/// above the plain where it runs.
const EDIFICE_GULLY_CONE_CAP: f64 = 0.5;

/// **Ruling CO item 2**: the share of the flank below the summit depression's
/// rim over which the capped gully's depth ramps in (smoothstep), counted from
/// where the gullies begin: the rim, or the final pit fill's summit zone
/// (`edifice_pits::SUMMIT_T`) where that lies lower. A labelled
/// judgement; the unit test `capped_gullies_leave_no_closed_hollow` checks
/// that the ramp never out-climbs the cone's fall for any kind.
const EDIFICE_GULLY_RAMP_U: f64 = 0.25;

/// **Ruling CO item 2**: how far a capped gully wanders sideways, in gully
/// spacings, as it runs down the flank. Below 1/3 the bearing warp stays
/// monotone (`pvnoise`'s slope is at most 1.5 per unit, doubled), so every
/// gully keeps its depth profile along its course and cannot pinch into a
/// hollow. A labelled judgement, the furrows' own 0.3 meander rounded down.
const EDIFICE_GULLY_MEANDER: f64 = 0.25;

/// Base frequency of the flank's fbm term, per cell. `fbm` runs six octaves,
/// so this sets the *coarsest* lobe (~17 cells) and the finest lands at about
/// half a cell — that spread is the "multi-scale" part; one octave here would
/// be per-cell hash noise, which is what a heightfield least needs.
const EDIFICE_LUMP_FREQ_PER_CELL: f64 = 0.06;

/// How far age lerps the summit exponent toward `1.0` (a straight cone) by
/// `age = 1`. Same direction the reference's own `1.6 - age*0.8` moves in —
/// older edifices are rounder — but expressed as a fraction of the distance to
/// a straight cone, so it can never push `b` below `1.0`, where the toe slope
/// would diverge.
const EDIFICE_AGE_ROUNDING: f64 = 0.5;

/// The uncollapsed edifice profile, `H*(1 - t^a)^b`.
///
/// Held apart from [`Edifice::add_at`] because both the collapse and the flank
/// relief are defined *relative to it* — the caldera wall has to meet it at the
/// rim, and the roughness is a residual on top of it — so a test can measure
/// either one by subtracting this.
fn edifice_cone(h: f64, a: f64, b: f64, t: f64) -> f64 {
    h * js_pow(1.0 - js_pow(t, a), b)
}

/// One edifice's precomputed profile: everything in `stamp_one_volcano`'s
/// per-cell loop that does not vary per cell.
#[derive(Clone, Copy, Debug)]
struct Edifice {
    s: EdificeShape,
    /// Normalized peak height, the reference's own `H`.
    h: f64,
    /// Age-adjusted summit exponent.
    b: f64,
    /// Profile height at the depression rim, and on its floor.
    rim_h: f64,
    floor_h: f64,
    /// Radial gully count, and this edifice's own noise salt.
    gullies: i32,
    salt: i32,
    /// `Some((fade, r))` under Ruling CO item 2 ([`Edifice::by_kind`]): the
    /// gully depth's resolved weight in `[0, 1]` at mid-flank and the radius in
    /// cells, and the gullies cut capped by the cone. `None` is the shipped
    /// symmetric `4u(1-u)` gully term.
    capped: Option<(f64, f64)>,
    /// `Some` on an edifice weathered by its years ([`Edifice::aged`]);
    /// `None` is the age-blind profile by control flow.
    worn: Option<Worn>,
}

/// What [`Edifice::aged`] adds to the fresh profile.
#[derive(Clone, Copy, Debug)]
struct Worn {
    /// The summit's rounding: the squared radius (as a share of the edifice's)
    /// the cone's tip is cut back to. 0 is a fresh tip.
    tip2: f64,
    /// The height over which the crater rim's crest is rounded; 0 is sharp.
    soft: f64,
    /// [`volcano_age::Weathering::crater`] and [`volcano_age::Weathering::gully`].
    crater: f64,
    gully: f64,
}

/// How far the crest of a filled crater's rim is worn round, as a share of
/// the crater's fresh depth ([`volcano_age::soft_min`]'s `k`; the crest loses a
/// quarter of it). A labelled judgement: a crest that loses 15 % of the
/// crater's depth reads as worn, and the fill has taken the rest.
const WORN_RIM_SHARE: f64 = 0.6;

/// The least height an aged edifice's gully leaves, as a share of its cone's
/// height there: a gully never cuts to the plain the cone stands on, which on
/// the lower flank would dig a closed hollow at the toe. A labelled judgement;
/// low, because a cap of half the cone ([`EDIFICE_GULLY_CONE_CAP`]) flattened
/// the radial fan the owner kept (Ruling JG).
const WORN_GULLY_FLOOR: f64 = 0.15;

impl Edifice {
    /// Precompute for a peak height `h` (already age-damped), a radius of
    /// `r` cells, at centre `(cx, cy)`.
    fn new(s: EdificeShape, h: f64, r: f64, cx: f64, cy: f64, age: f64) -> Self {
        let b = s.b - age * EDIFICE_AGE_ROUNDING * (s.b - 1.0);
        let rim_h = edifice_cone(h, s.a, b, s.rim);
        // A caldera floor sits above the surrounding plain (Crater Lake's is
        // ~1 880 m against a ~1 600 m apron), and this term is *added* to the
        // field, so a negative floor would excavate pre-existing terrain the
        // collapse never touched. Deliberately **not** clamped at zero here:
        // the sign of `rim_h - h*depth` is independent of `h`, and `age` only
        // raises `rim_h`, so whether it can go negative is decided entirely by
        // the shape table — which `caldera_floor_is_flat_and_has_extent` checks
        // for all three morphologies. A `.max(0.0)` would silently reshape a
        // mis-tuned constant into a flat-topped edifice instead of failing.
        let floor_h = rim_h - h * s.depth;
        // Circumference at mid-flank is 2*pi*(r/2) = pi*r cells.
        let gullies = ((std::f64::consts::PI * r / EDIFICE_GULLY_SPACING_CELLS).round() as i32)
            .clamp(6, 48);
        // Deterministic per-edifice salt from the centre. Deliberately not an
        // RNG draw: see `edifice_kind`.
        let salt = ((cx * 7919.0) as i32) ^ ((cy * 104_729.0) as i32).wrapping_mul(31);
        Edifice { s, h, b, rim_h, floor_h, gullies, salt, capped: None, worn: None }
    }

    /// An edifice weathered by `w` ([`volcano_age::weathering`] of its own
    /// kind and years), whose summit now stands at `h` (the fresh height times
    /// `w.height`: what the table's row records).
    ///
    /// A scoria cone wastes as a whole, so its profile is the fresh one scaled
    /// down (Wood 1980: the height falls, the crater's share of the base does
    /// not). Every other kind loses its height at the summit only: the cone is
    /// read at `sqrt(t^2 (1 - tip2) + tip2)`, never less than `t`, so weathering
    /// raises no part of the cone and leaves the ground between the gullies at
    /// the old surface (the planezes of Davidson & De Silva 2000's stage 3).
    #[allow(clippy::too_many_arguments)]
    fn aged(s: EdificeShape, kind: EdificeKind, w: volcano_age::Weathering, h: f64, r: f64, cx: f64, cy: f64) -> Self {
        let wastes_whole = kind == EdificeKind::Cinder;
        let tip2 = if wastes_whole { 0.0 } else { js_pow((1.0 - js_pow(w.height, 1.0 / s.b)).max(0.0), 2.0 / s.a) };
        let mut e = Edifice::new(s, if wastes_whole { h } else { h / w.height }, r, cx, cy, 0.0);
        e.worn = Some(Worn { tip2, soft: WORN_RIM_SHARE * s.depth * e.h * (1.0 - w.crater), crater: w.crater, gully: w.gully });
        e.rim_h = e.cone_at(s.rim);
        e.floor_h = e.rim_h - e.h * s.depth;
        e
    }

    /// **Ruling CO item 2**: this edifice re-dissected by kind on a grid of
    /// `cell_km` kilometres a cell, radius `r` cells. The gullies are spaced
    /// [`gully_spacing_km`] apart at mid-flank, never closer than
    /// [`EDIFICE_GULLY_SPACING_CELLS`] (the count keeps the shipped
    /// `clamp(6, 48)`), and their depth fades out below that spacing
    /// ([`EDIFICE_GULLY_FADE_CELLS`]) instead of aliasing. Never called on the
    /// parity path or with the switch off.
    fn by_kind(mut self, kind: EdificeKind, r: f64, cell_km: f64) -> Self {
        let sp = gully_spacing_km(kind) / cell_km;
        let (lo, hi) = EDIFICE_GULLY_FADE_CELLS;
        let w = ((sp - lo) / (hi - lo)).clamp(0.0, 1.0);
        self.gullies = ((std::f64::consts::PI * r / sp.max(hi)).round() as i32).clamp(6, 48);
        self.capped = Some((w * w * (3.0 - 2.0 * w), r));
        self
    }

    /// How far the crater or caldera lies under its own rim at `t`: [`Self::add_at`] and this together are the edifice filled to its rim. 0 outside the rim.
    fn hollow_at(&self, t: f64) -> f64 {
        if t >= self.s.rim {
            return 0.0;
        }
        let q = ((t - self.s.floor) / (self.s.rim - self.s.floor)).clamp(0.0, 1.0);
        (self.rim_h - self.floor_h) * (1.0 - q * q * (3.0 - 2.0 * q)) * self.worn.map_or(1.0, |w| w.crater)
    }

    /// This edifice's uncollapsed profile at `t`.
    fn cone_at(&self, t: f64) -> f64 {
        let t = match self.worn {
            Some(w) if w.tip2 > 0.0 => (t * t * (1.0 - w.tip2) + w.tip2).sqrt().min(1.0),
            _ => t,
        };
        edifice_cone(self.h, self.s.a, self.b, t)
    }

    /// [`Self::add_at`] of an aged edifice ([`Self::aged`]).
    ///
    /// Inside the rim the fresh crater, filled to `w.crater` of its depth; the
    /// rim's crest and a filled summit are rounded together ([`Worn::soft`]).
    /// The flank keeps the age-blind stamp's gully pattern (one spacing, one
    /// noise), so the radial fan does not move; only its depth follows age: the
    /// age-blind relief up to its own depth, and past that cut downward only,
    /// never below [`WORN_GULLY_FLOOR`] of the cone. At `w` =
    /// [`volcano_age::Weathering::FRESH`] this is the fresh cone and crater with
    /// the lumps and no gully.
    fn worn_at(&self, w: Worn, t: f64, theta: f64, x: f64, y: f64) -> f64 {
        let mut body = volcano_age::soft_min(self.cone_at(t), self.rim_h, w.soft);
        if t < self.s.rim {
            body -= self.hollow_at(t);
        }
        let u = (t - self.s.rim) / (1.0 - self.s.rim);
        if u <= 0.0 {
            return body;
        }
        let relief = self.h * self.s.rough * 4.0 * u * (1.0 - u);
        let ang = (theta * std::f64::consts::FRAC_1_PI * 0.5 + 0.5) * self.gullies as f64;
        let p = pridged(ang, t * 2.2, self.salt, self.gullies);
        let cut = w.gully.min(1.0) * (1.0 - 2.0 * p) - (w.gully - 1.0).max(0.0) * 2.0 * p;
        let lumps = 2.0 * fbm(x * EDIFICE_LUMP_FREQ_PER_CELL, y * EDIFICE_LUMP_FREQ_PER_CELL, self.salt ^ 0x2f1b) - 1.0;
        (body + relief * 0.65 * cut).max(WORN_GULLY_FLOOR * body) + relief * 0.35 * lumps
    }

    /// Height added at normalized radius `t ∈ [0,1]`, bearing `theta`, in cell
    /// `(x, y)`.
    fn add_at(&self, t: f64, theta: f64, x: f64, y: f64) -> f64 {
        if let Some(w) = self.worn {
            return self.worn_at(w, t, theta, x, y);
        }
        let mut add = self.cone_at(t);
        if t < self.s.rim {
            // A *collapsed* summit, not a crater subtracted from a cone: the
            // profile inside the ring fault is replaced outright by a flat
            // floor and a smoothstep wall. Smoothstep meets the cone at the rim
            // with matching value *and* matching (zero) slope, so the wall
            // reads as a scarp with a rounded lip rather than a crease.
            let w = ((t - self.s.floor) / (self.s.rim - self.s.floor)).clamp(0.0, 1.0);
            add = self.floor_h + (self.rim_h - self.floor_h) * (w * w * (3.0 - 2.0 * w));
        }
        // Flank relief: exactly zero inside the depression and at the toe,
        // peaking on the mid-flank.
        let u = (t - self.s.rim) / (1.0 - self.s.rim);
        if u > 0.0 {
            let flank = 4.0 * u * (1.0 - u);
            // Bearing mapped onto [0, gullies) and sampled with `pridged`'s
            // matching period, so the noise closes across the +/-pi seam
            // instead of leaving a radial scar there. The radial axis advances
            // ~2.2 units over the whole flank against the angular axis'
            // `gullies`, which is what elongates the structures radially —
            // barrancas, not blobs. Ridged noise is *inverted* here: its sharp
            // high ridges become the incised gullies.
            let ang = (theta * std::f64::consts::FRAC_1_PI * 0.5 + 0.5) * self.gullies as f64;
            if let Some((fade, r)) = self.capped {
                // Ruling CO item 2: incision only, from a profile across the
                // bearing that does not change down the flank (a fixed second
                // coordinate), warped sideways by a monotone meander. Each
                // gully so keeps one depth share `p` along its course, and its
                // floor `cone - p*depth` falls to the toe because `depth` is
                // capped by the cone itself.
                let wob = EDIFICE_GULLY_MEANDER * (2.0 * pvnoise(ang, t * 1.5, self.salt ^ 0x51d3, self.gullies) - 1.0);
                let p = pridged(ang - wob, 0.5, self.salt, self.gullies);
                // The gullies begin no higher than the summit zone the final
                // pit fill protects (`edifice_pits::SUMMIT_T`), so every
                // hollow later stages cut in a gully is one the fill drains.
                // Measured (2026-12-06, `tests/render_it/co2_volcano_gullies.rs`): begun
                // at the rim, 71077345's 157-cell stratocone kept 199 closed
                // hollows at t 0.2-0.4, all inside that zone (with the lump
                // term removed: 245 in all, so the lumps were not the cause).
                // The ramp keeps its width (a share of the flank below the
                // rim), so it reduces to `u / EDIFICE_GULLY_RAMP_U` wherever
                // the rim already lies outside the zone.
                let start = self.s.rim.max(crate::edifice_pits::SUMMIT_T);
                let ramp = ((t - start) / (EDIFICE_GULLY_RAMP_U * (1.0 - self.s.rim))).clamp(0.0, 1.0);
                // The gullies converge toward the summit, so their spacing
                // there falls below the grid even where it holds at
                // mid-flank: fade them by the spacing at this radius as well
                // (measured: without it 71077345's upper flanks gained
                // aliased hollows, 90 -> 251 on its edifices).
                let (lo, hi) = EDIFICE_GULLY_FADE_CELLS;
                let wl = ((std::f64::consts::TAU * t * r / self.gullies as f64 - lo) / (hi - lo)).clamp(0.0, 1.0);
                let ramp = ramp * ramp * (3.0 - 2.0 * ramp) * wl * wl * (3.0 - 2.0 * wl);
                // 1.3 = twice the shipped term's 0.65: the shipped gully's
                // crest-to-floor relief, now all of it cut downward.
                let depth = (self.h * self.s.rough * 1.3 * fade * ramp)
                    .min(EDIFICE_GULLY_CONE_CAP * self.cone_at(t));
                let lumps = 2.0 * fbm(x * EDIFICE_LUMP_FREQ_PER_CELL, y * EDIFICE_LUMP_FREQ_PER_CELL, self.salt ^ 0x2f1b) - 1.0;
                return add - p * depth + self.h * self.s.rough * flank * lumps * 0.35;
            }
            let gully = 1.0 - 2.0 * pridged(ang, t * 2.2, self.salt, self.gullies);
            let lumps = 2.0
                * fbm(
                    x * EDIFICE_LUMP_FREQ_PER_CELL,
                    y * EDIFICE_LUMP_FREQ_PER_CELL,
                    self.salt ^ 0x2f1b,
                )
                - 1.0;
            add += self.h * self.s.rough * flank * (gully * 0.65 + lumps * 0.35);
        }
        add
    }
}

/// Geometry of the morphological edifice model. Private items, so these are
/// unit tests rather than an integration suite; the end-to-end behaviour
/// (random stream, whole-field divergence) is in
/// `tests/terrain_it/volcano_edifice.rs`.
#[cfg(test)]
mod edifice_tests {
    use super::*;

    /// A stratocone at the reference's own mid-class draw: 2 000 m over a 20 km
    /// radius on a 4 000 m peak, freshly built.
    fn strato() -> Edifice {
        let h = (2000.0 / 4000.0) * 0.9;
        Edifice::new(edifice_shape(EdificeKind::Strato), h, 40.0, 100.0, 100.0, 0.0)
    }

    /// The stratocone's shape aged to `years` with a summit crater (`collapse` false) or a caldera, its summit at `h`.
    fn aged(kind: EdificeKind, collapse: bool, years: f64, h: f64) -> Edifice {
        let mut s = edifice_shape(kind);
        if kind == EdificeKind::Strato && !collapse {
            (s.floor, s.rim, s.depth) = (0.027, 0.06, STRATO_CRATER_DEPTH);
        }
        let w = volcano_age::weathering(kind, collapse, years);
        Edifice::aged(s, kind, w, h * w.height, 40.0, 100.0, 100.0)
    }

    /// The heights of 720 bearings round the ring at `t`, as `(mean, standard deviation)`.
    fn ring(e: &Edifice, t: f64) -> (f64, f64) {
        let v: Vec<f64> = (0..720)
            .map(|k| {
                let a = (k as f64 / 720.0 - 0.5) * std::f64::consts::TAU;
                e.add_at(t, a, 100.0 + 40.0 * t * a.cos(), 100.0 + 40.0 * t * a.sin())
            })
            .collect();
        let m = v.iter().sum::<f64>() / 720.0;
        (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / 720.0).sqrt())
    }

    /// Protects CO-1's "under 10 000 years: fresh": a young aged edifice is the cone and the crater the shape table names,
    /// as an age-0 edifice has them, and carries no gully (its ring varies by the lumps alone).
    /// MUTATION: `worn_at`'s `cut` without its `w.gully.min(1.0)` factor gullies a young cone.
    #[test]
    fn a_young_edifice_is_as_built() {
        for (k, c) in [(EdificeKind::Cinder, true), (EdificeKind::Strato, true), (EdificeKind::Strato, false), (EdificeKind::Shield, true)] {
            let y = aged(k, c, 9_000.0, 0.45);
            let fresh = Edifice::new(y.s, 0.45, 40.0, 100.0, 100.0, 0.0);
            for i in 0..=20 {
                let t = y.s.rim * i as f64 / 20.0;
                assert!((y.add_at(t, 0.3, 90.0, 95.0) - fresh.add_at(t, 0.3, 90.0, 95.0)).abs() < 1e-12, "{k:?} inside the rim at t {t}");
            }
            for t in [0.5, 0.7, 0.9] {
                assert!((y.cone_at(t) - fresh.cone_at(t)).abs() < 1e-12);
                assert!(ring(&y, t).1 < 0.5 * ring(&fresh, t).1, "{k:?} at t {t}: a gullied ring");
            }
        }
    }

    /// Protects CO-1 and CO-3's "an old volcano is lower, rounder, gullied, its crater filled", per kind, and that
    /// weathering raises no part of the cone itself. MUTATION: `tip2: 0.0` in `Edifice::aged` leaves the tip sharp.
    #[test]
    fn an_old_edifice_is_lower_rounder_filled_and_gullied() {
        for (k, c) in [(EdificeKind::Cinder, true), (EdificeKind::Strato, true), (EdificeKind::Strato, false), (EdificeKind::Shield, true)] {
            let (y, o) = (aged(k, c, 9_000.0, 0.45), aged(k, c, 3.0e6, 0.45));
            for i in 0..=50 {
                let t = i as f64 / 50.0;
                assert!(o.cone_at(t) <= y.cone_at(t) + 1e-12, "{k:?} at t {t}: the old cone stands above the young one");
            }
            assert!(o.cone_at(0.0) < 0.75 * y.cone_at(0.0), "{k:?} hardly lower");
            // The depression: rim crest over floor, against the young one's.
            let depth = |e: &Edifice| (0..=100).map(|i| ring(e, 1.2 * e.s.rim * i as f64 / 100.0).0).fold(f64::MIN, f64::max) - e.add_at(0.0, 0.0, 100.0, 100.0);
            assert!(depth(&o) < 0.1 * depth(&y), "{k:?}: old depression {} of {}", depth(&o), depth(&y));
            // Gullied where the cone still stands: more relief round the mid-flank ring for its height than a young one.
            assert!(ring(&o, 0.5).1 / o.h > 2.0 * ring(&y, 0.5).1 / y.h, "{k:?}: not gullied");
        }
        // Rounder: the old stratocone's upper cone is flatter than the young one's (its fall over the first tenth of the radius).
        let fall = |e: &Edifice| (e.cone_at(0.0) - e.cone_at(0.1)) / e.cone_at(0.1);
        let (y, o) = (aged(EdificeKind::Strato, false, 9_000.0, 0.45), aged(EdificeKind::Strato, false, 3.0e6, 0.45));
        assert!(fall(&o) < 0.5 * fall(&y), "{} against {}", fall(&o), fall(&y));
    }

    /// Protects the toe: however old, a gully leaves [`WORN_GULLY_FLOOR`] of the cone standing, so it never digs under
    /// the plain (a closed hollow at the foot). The lumps are taken back out, as in `capped_gullies_leave_no_closed_hollow`.
    /// MUTATION: `WORN_GULLY_FLOOR` at -9.0.
    #[test]
    fn an_old_gully_never_cuts_under_the_plain() {
        let o = aged(EdificeKind::Strato, true, 3.0e6, 0.45);
        for t in [0.6, 0.75, 0.9] {
            for k in 0..720 {
                let a = (k as f64 / 720.0 - 0.5) * std::f64::consts::TAU;
                let (x, y) = (100.0 + 40.0 * t * a.cos(), 100.0 + 40.0 * t * a.sin());
                let u = (t - o.s.rim) / (1.0 - o.s.rim);
                let lumps = 2.0 * fbm(x * EDIFICE_LUMP_FREQ_PER_CELL, y * EDIFICE_LUMP_FREQ_PER_CELL, o.salt ^ 0x2f1b) - 1.0;
                let v = o.add_at(t, a, x, y) - o.h * o.s.rough * 4.0 * u * (1.0 - u) * 0.35 * lumps;
                assert!(v > 0.14 * o.cone_at(t).min(o.rim_h), "t {t}, bearing {a}: {v}");
            }
        }
    }

    /// A shield at the reference's own large-class draw: 5 000 m (clamped to
    /// the 0.95 normalized-height ceiling) over a 55 km radius on a 4 000 m
    /// peak.
    fn shield() -> Edifice {
        let h = (5000.0 / 4000.0_f64).min(0.95) * 0.9;
        Edifice::new(edifice_shape(EdificeKind::Shield), h, 110.0, 100.0, 100.0, 0.0)
    }

    /// A scoria/cinder cone at the reference's own small-class draw: 600 m
    /// over a 20 km radius on a 4 000 m peak.
    fn cinder() -> Edifice {
        let h = (600.0 / 4000.0) * 0.9;
        Edifice::new(edifice_shape(EdificeKind::Cinder), h, 40.0, 100.0, 100.0, 0.0)
    }

    /// Protects: the gap this lane exists to close, stated as a test on the *reference's*
    /// own expression: its summit dip has no floor at all. `H*(1-t)^1.6 -
    /// H*0.5*(1-t/0.16)` is strictly increasing outward from `t = 0`, so the
    /// single deepest point is dead centre — a V-notch, i.e. a crater painted
    /// on a cone.
    #[test]
    fn the_reference_summit_dip_is_a_point_not_a_floor() {
        // Protects: the reference's own summit dip has no floor at all --
        // it is a V-notch, the gap this lane exists to close.
        let h = 0.45;
        let ref_add = |t: f64| {
            let mut a = h * (1.0 - t).powf(1.6);
            if t < 0.16 {
                a -= h * 0.5 * (1.0 - t / 0.16);
            }
            a
        };
        let centre = ref_add(0.0);
        for k in 1..16 {
            let t = k as f64 * 0.16 / 16.0;
            assert!(
                ref_add(t) > centre + 1e-9,
                "reference dip should rise immediately from the centre at t={t}"
            );
        }
    }

    /// Protects: the replacement: a genuinely flat floor of real extent out to `floor`,
    /// then a rise. Both halves matter — "flat out to `floor`" alone is
    /// vacuously true if `floor` is zero, which is exactly the degenerate
    /// point-bottomed shape this lane exists to remove.
    #[test]
    fn caldera_floor_is_flat_and_has_extent() {
        // Protects: the replacement caldera floor is genuinely flat and
        // has real extent -- not the degenerate point-bottomed shape it
        // replaces.
        let r_cells = 40.0;
        for e in [cinder(), strato(), shield()] {
            let centre = e.add_at(0.0, 0.0, 0.0, 0.0);
            assert!(centre > 0.0, "floor must sit above the edifice base, got {centre}");
            for k in 0..=8 {
                let t = e.s.floor * k as f64 / 8.0;
                let v = e.add_at(t, 0.7, 3.0, 5.0);
                assert!((v - centre).abs() < 1e-12, "floor is not flat at t={t}: {v} vs {centre}");
            }
            // A floor narrower than two cells is not a floor, it is the
            // reference's point with extra arithmetic.
            assert!(
                2.0 * e.s.floor * r_cells >= 2.0,
                "floor spans only {} cells on a {r_cells}-cell radius",
                2.0 * e.s.floor * r_cells
            );
            assert!(
                e.add_at(e.s.floor * 1.4, 0.7, 3.0, 5.0) > centre + 1e-9,
                "the wall does not begin outside the floor"
            );
        }
    }

    /// Protects: the three morphologies are actually three shapes, and each one's
    /// summit steepness is ordered the way its geology says: a scoria cone is
    /// nearly straight-sided, a stratocone is strongly concave-up, a shield is
    /// level at the top.
    #[test]
    fn the_three_morphologies_are_distinct() {
        // Protects: the three morphologies really are three shapes, each
        // ordered by summit steepness and relative caldera size the way
        // its geology says.
        let d = 1e-4;
        let slope = |e: &Edifice, t: f64| ((e.cone_at(t + d) - e.cone_at(t)) / d).abs();
        let (c, st, sh) = (cinder(), strato(), shield());
        assert!(
            slope(&c, 0.0) < slope(&st, 0.0),
            "a scoria cone should be less peaked at the summit than a stratocone"
        );
        assert!(slope(&sh, 0.0) < slope(&c, 0.0), "a shield should be the flattest at the summit");
        // Scoria cones carry proportionally the largest summit crater, shields
        // the smallest relative to their own footprint.
        assert!(c.s.rim > st.s.rim, "a scoria cone's crater should be wider in proportion");
        assert!(st.s.rim > sh.s.rim, "a shield caldera should be the narrowest in proportion");
        assert!(st.s.depth > sh.s.depth, "a stratocone collapse should be deeper than a shield's");
    }

    /// Protects: A shield's flanks are gentler than a stratocone's at the same height,
    /// and it tapers into the plain instead of ending in a scarp. The taper is
    /// what needs `b > 1`: at `b = 1` the profile `h(1-t^2)` reaches the toe at
    /// full slope.
    #[test]
    fn shield_flanks_are_gentler_and_taper() {
        // Protects: a shield's flanks are gentler than a stratocone's at
        // the same height, and taper into the plain rather than ending in
        // a scarp.
        let h = 0.45;
        let st = Edifice::new(edifice_shape(EdificeKind::Strato), h, 40.0, 0.0, 0.0, 0.0);
        let sh = Edifice::new(edifice_shape(EdificeKind::Shield), h, 40.0, 0.0, 0.0, 0.0);
        let d = 1e-4;
        let max_slope = |e: &Edifice| {
            (0..1000)
                .map(|k| {
                    let t = k as f64 / 1000.0;
                    ((e.cone_at(t + d) - e.cone_at(t)) / d).abs()
                })
                .fold(0.0f64, f64::max)
        };
        assert!(
            max_slope(&sh) < max_slope(&st),
            "a shield should be gentler everywhere than a stratocone of the same height: {} vs {}",
            max_slope(&sh),
            max_slope(&st)
        );
        // Measured against the shield's own steepest flank, so the assertion is
        // about shape rather than scale: at `b = 1` the toe *is* the steepest
        // point (ratio 1.0); at `b = 1.4` it is a few percent of it.
        let toe = ((sh.cone_at(1.0) - sh.cone_at(1.0 - d)) / d).abs();
        assert!(
            toe < 0.15 * max_slope(&sh),
            "a shield should taper into the plain, toe slope {toe} against max {}",
            max_slope(&sh)
        );
    }

    /// Ruling CO item 2's incision at `(t, theta)`: what the capped gully
    /// removes from the cone plus the (bearing-independent at fixed `x, y`)
    /// lump term. Test-side arithmetic over `add_at`, never a copy of the
    /// gully formula.
    fn incision(e: &Edifice, t: f64, theta: f64) -> f64 {
        let u = (t - e.s.rim) / (1.0 - e.s.rim);
        let lumps = 2.0 * fbm(3.0 * EDIFICE_LUMP_FREQ_PER_CELL, 5.0 * EDIFICE_LUMP_FREQ_PER_CELL, e.salt ^ 0x2f1b) - 1.0;
        e.cone_at(t) + e.h * e.s.rough * 4.0 * u * (1.0 - u) * lumps * 0.35 - e.add_at(t, theta, 3.0, 5.0)
    }

    /// Protects: the by-kind gullies begin no higher than the summit zone the
    /// final pit fill protects (`edifice_pits::SUMMIT_T`), so the fill can
    /// drain every hollow later stages cut in them; begun at the rim, the
    /// 157-cell stratocone of 71077345 kept 199 undrained hollows there
    /// (2026-12-06, `tests/render_it/co2_volcano_gullies.rs`). A stratocone (rim 0.24)
    /// is checked just inside the zone and just below it.
    /// MUTATION: `self.s.rim.max(crate::edifice_pits::SUMMIT_T)` -> `self.s.rim`
    /// cuts gullies at t 0.38 and this goes red.
    #[test]
    fn capped_gullies_begin_below_the_fill_summit_zone() {
        let e = strato().by_kind(EdificeKind::Strato, 40.0, 0.1);
        let inside = max_incision(&e, 0.38);
        let below = max_incision(&e, 0.48);
        assert!(inside.abs() < 1e-12, "a gully cut inside the fill's summit zone: {inside}");
        assert!(below > 1e-3, "no gully just below the summit zone: {below}");
    }

    /// The largest incision over 1 440 bearings at `t`.
    fn max_incision(e: &Edifice, t: f64) -> f64 {
        (0..1440).map(|k| incision(e, t, -std::f64::consts::PI + k as f64 * std::f64::consts::TAU / 1440.0)).fold(0.0, f64::max)
    }

    /// Protects: Ruling CO item 2's spacing in kilometres by kind, read as a
    /// gully count on grids fine enough to hold it (literals from
    /// `round(pi * r / (km / cell_km))`), the shipped `clamp(6, 48)` kept,
    /// and the shipped law untouched when `by_kind` is not called.
    /// MUTATION: change any of `gully_spacing_km`'s three values and its
    /// count goes red.
    #[test]
    fn gullies_by_kind_are_spaced_in_kilometres() {
        let by = |k: EdificeKind, r: f64, c: f64| Edifice::new(edifice_shape(k), 0.45, r, 0.0, 0.0, 0.0).by_kind(k, r, c);
        assert_eq!(by(EdificeKind::Strato, 100.0, 0.1).gullies, 21, "1.5 km at 0.1 km a cell is 15 cells");
        assert_eq!(by(EdificeKind::Shield, 100.0, 0.5).gullies, 26, "6 km at 0.5 km a cell is 12 cells");
        assert_eq!(by(EdificeKind::Cinder, 40.0, 0.03).gullies, 13, "0.3 km at 0.03 km a cell is 10 cells");
        // Coarser than the alias floor the count is the shipped one (4 cells).
        assert_eq!(by(EdificeKind::Strato, 40.0, 0.8).gullies, 31);
        assert_eq!(by(EdificeKind::Strato, 400.0, 0.1).gullies, 48, "the cap is kept");
        assert_eq!(Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, 40.0, 0.0, 0.0, 0.0).capped, None);
    }

    /// Protects: the fade below the alias floor -- full depth at 4 cells and
    /// over, none at 2 and under, a smoothstep between (0.5 at 3 cells) -- and
    /// that a faded gully cuts nothing at all.
    /// MUTATION: `EDIFICE_GULLY_FADE_CELLS.0` 2.0 -> 1.0 makes the 3-cell
    /// weight 0.74, and this goes red.
    #[test]
    fn gullies_finer_than_the_grid_fade_out() {
        let by = |c: f64| Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, 40.0, 0.0, 0.0, 0.0).by_kind(EdificeKind::Strato, 40.0, c);
        assert_eq!(by(1.5 / 3.0).capped.map(|c| c.0), Some(0.5));
        assert_eq!(by(1.5 / 4.0).capped.map(|c| c.0), Some(1.0));
        assert_eq!(by(1.5 / 2.0).capped.map(|c| c.0), Some(0.0));
        let gone = by(1.0);
        for t in [0.3, 0.5, 0.8, 0.97] {
            assert!(max_incision(&gone, t).abs() < 1e-12, "a faded gully cut ground at t={t}");
        }
    }

    /// Protects: the depth law -- capped at half the cone's height above its
    /// toe on a stratocone's lower flank, the shipped crest-to-floor relief
    /// (1.3 of `h * rough`) on a shield's mid-flank where the cap does not
    /// bind, and half of that at half the ramp.
    /// MUTATION: `EDIFICE_GULLY_CONE_CAP` 0.5 -> 0.6 or 0.4, the `1.3` -> 1.0,
    /// or `EDIFICE_GULLY_RAMP_U` 0.25 -> 0.5 each turn one bound red.
    #[test]
    fn the_cone_caps_the_gully_depth() {
        let st = Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, 40.0, 0.0, 0.0, 0.0).by_kind(EdificeKind::Strato, 40.0, 0.1);
        for t in [0.8, 0.9, 0.97] {
            let share = max_incision(&st, t) / st.cone_at(t);
            assert!(share <= 0.5 + 1e-9 && share > 0.42, "strato t={t}: incision {share} of the cone");
        }
        let sh = Edifice::new(edifice_shape(EdificeKind::Shield), 0.6, 100.0, 0.0, 0.0, 0.0).by_kind(EdificeKind::Shield, 100.0, 0.5);
        // `u` counted from where the gullies begin (the fill's summit zone on
        // a shield, whose rim lies inside it), in shares of the flank.
        let at_u = |u: f64| max_incision(&sh, sh.s.rim.max(crate::edifice_pits::SUMMIT_T) + u * (1.0 - sh.s.rim));
        let full = at_u(0.5) / (sh.h * sh.s.rough);
        assert!(full <= 1.3 + 1e-9 && full > 1.1, "shield mid-flank relief {full} of h*rough");
        let half = at_u(0.125) / at_u(0.5);
        assert!((half - 0.5).abs() < 0.03, "half-way up the ramp the gully is {half} deep, not half");
    }

    /// Protects: the gullies fade out toward the summit where they converge
    /// below the grid (2 cells apart at t = 0.25 on this fixture, 4 at
    /// t = 0.5), even when they hold at mid-flank.
    /// MUTATION: drop the local weight (`* wl * wl * (3.0 - 2.0 * wl)`) and
    /// the upper flank is cut at full depth: red.
    #[test]
    fn converging_gullies_fade_near_the_summit() {
        let e = Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, 40.0, 0.0, 0.0, 0.0).by_kind(EdificeKind::Strato, 40.0, 0.375);
        assert_eq!(e.gullies, 31);
        let (up, mid) = (max_incision(&e, 0.25), max_incision(&e, 0.5));
        assert!(mid > 0.0 && up < 0.01 * mid, "upper flank incision {up} against mid-flank {mid}");
    }

    /// Protects: the gullies wander sideways down the flank instead of
    /// running as straight spokes (the incision profile across the bearing
    /// differs between the upper and lower flank).
    /// MUTATION: `EDIFICE_GULLY_MEANDER` 0.25 -> 0.0 makes the two profiles
    /// identical, and this goes red.
    #[test]
    fn capped_gullies_meander() {
        let sh = Edifice::new(edifice_shape(EdificeKind::Shield), 0.6, 100.0, 0.0, 0.0, 0.0).by_kind(EdificeKind::Shield, 100.0, 0.5);
        let prof = |t: f64| {
            let m = max_incision(&sh, t);
            (0..720).map(|k| incision(&sh, t, -std::f64::consts::PI + k as f64 * std::f64::consts::TAU / 720.0) / m).collect::<Vec<f64>>()
        };
        let (a, b) = (prof(0.5), prof(0.95));
        let diff = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        assert!(diff > 0.1, "the profile barely moved down the flank: {diff}");
    }

    /// Protects: Ruling CO item 2's point -- a capped gully leaves no closed
    /// hollow on the flank or at the toe, where the shipped law leaves many
    /// (the pit mechanism of `archive/EDIFICE_AND_STREAKS_2026-10-18.md`).
    /// One edifice of each dissected kind on a flat plane, on a grid fine
    /// enough to hold its spacing at full depth; a hollow is a cell strictly
    /// below its four neighbours outside the summit depression, counted on
    /// the cone and its gullies with the (unchanged) lump term taken out.
    /// MUTATION: `EDIFICE_GULLY_CONE_CAP` 0.5 -> 5.0 (no cap) cuts the floor
    /// below the plain at the toe and this goes red.
    #[test]
    fn capped_gullies_leave_no_closed_hollow() {
        let n = 121usize;
        let c = 60.0;
        let r = 56.0;
        for (k, h, cell_km) in [(EdificeKind::Strato, 0.45, 0.1), (EdificeKind::Shield, 0.6, 0.5), (EdificeKind::Cinder, 0.2, 0.03)] {
            let shipped = Edifice::new(edifice_shape(k), h, r, c, c, 0.0);
            let capped = shipped.by_kind(k, r, cell_km);
            let hollows = |e: &Edifice| {
                let f: Vec<f64> = (0..n * n)
                    .map(|i| {
                        let (x, y) = ((i % n) as f64, (i / n) as f64);
                        let (dx, dy) = (x - c, y - c);
                        let t = dx.hypot(dy) / r;
                        if t > 1.0 { 0.0 } else {
                            let u = ((t - e.s.rim) / (1.0 - e.s.rim)).max(0.0);
                            let lumps = 2.0 * fbm(x * EDIFICE_LUMP_FREQ_PER_CELL, y * EDIFICE_LUMP_FREQ_PER_CELL, e.salt ^ 0x2f1b) - 1.0;
                            // The lump term taken back out: it is not a gully, it
                            // is unchanged by the ruling, and on a stratocone's
                            // gentle lower flank it leaves hollows of its own
                            // (108 here with it in, against 524 under the
                            // shipped law), which the shipped final-field fill
                            // (`edifice_pits`) drains.
                            e.add_at(t, js_atan2(dy, dx), x, y) - e.h * e.s.rough * 4.0 * u * (1.0 - u) * lumps * 0.35
                        }
                    })
                    .collect();
                let mut count = 0;
                for y in 1..n - 1 {
                    for x in 1..n - 1 {
                        let (dx, dy) = (x as f64 - c, y as f64 - c);
                        if dx.hypot(dy) / r <= e.s.rim + 0.02 {
                            continue;
                        }
                        let v = f[y * n + x];
                        if [f[y * n + x - 1], f[y * n + x + 1], f[(y - 1) * n + x], f[(y + 1) * n + x]].iter().all(|&o| o > v) {
                            count += 1;
                        }
                    }
                }
                count
            };
            let (old, new) = (hollows(&shipped), hollows(&capped));
            println!("{k:?}: hollows shipped {old} capped {new}");
            assert_eq!(new, 0, "{k:?}: the capped gullies left {new} closed hollows (shipped law: {old})");
            if k == EdificeKind::Strato {
                assert!(old > 100, "the fixture no longer reproduces the shipped law's hollows ({old})");
            }
        }
    }

    /// Protects: gullies are spaced by arc length, not by a fixed count, so a small cone
    /// and a large shield are both dissected at a legible scale.
    #[test]
    fn gullies_are_spaced_by_arc_length() {
        // Protects: gullies are spaced by arc length within a legible
        // band, clamped at both ends rather than scaling per-cell forever.
        for r in [6.0, 12.0, 40.0, 90.0] {
            let e = Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, r, 0.0, 0.0, 0.0);
            // Arc length between gullies at mid-flank, in cells.
            let spacing = std::f64::consts::PI * r / e.gullies as f64;
            assert!(
                (3.0..=6.0).contains(&spacing),
                "gully spacing at r={r} is {spacing} cells, outside the legible band"
            );
        }
        // Outside that band the clamp takes over, and its two bounds are the
        // whole behaviour there: a 2-cell cone still gets a full ring rather
        // than three stripes, and a 200-cell shield stops adding gullies it
        // cannot resolve.
        let at = |r: f64| Edifice::new(edifice_shape(EdificeKind::Strato), 0.45, r, 0.0, 0.0, 0.0).gullies;
        assert_eq!(at(2.0), 6, "tiny edifices should floor at a full ring of gullies");
        assert_eq!(at(200.0), 48, "huge edifices should cap rather than sub-divide per cell");
    }

    /// Protects: the floor sits `depth` of the edifice height below the rim, and the wall
    /// climbs monotonically from one to the other.
    #[test]
    fn caldera_wall_climbs_from_floor_to_rim() {
        // Protects: the caldera wall climbs monotonically from the floor
        // to the rim, and the total rise equals the collapse depth.
        let e = strato();
        let floor = e.add_at(0.0, 0.0, 0.0, 0.0);
        let rim = e.cone_at(e.s.rim);
        assert!(
            (rim - floor - e.h * e.s.depth).abs() < 1e-12,
            "collapse depth wrong: rim {rim}, floor {floor}, h {}",
            e.h
        );
        let mut prev = floor;
        for k in 1..=40 {
            let t = e.s.rim * k as f64 / 40.0;
            let v = e.add_at(t, 0.0, 0.0, 0.0);
            assert!(v >= prev - 1e-12, "wall dips at t={t}: {v} < {prev}");
            prev = v;
        }
        assert!((prev - rim).abs() < 1e-9, "wall does not reach the rim: {prev} vs {rim}");
    }

    /// Protects: the wall meets the outer flank with matching value *and* slope — the
    /// smoothstep's whole job. A crease here would read as a painted-on ring.
    #[test]
    fn caldera_rim_is_smooth() {
        // Protects: the wall meets the outer flank with matching value and
        // slope at the rim -- no crease that would read as a painted-on
        // ring.
        let e = strato();
        let d = 1e-5;
        let inner = (e.add_at(e.s.rim - d, 0.0, 0.0, 0.0) - e.add_at(e.s.rim - 2.0 * d, 0.0, 0.0, 0.0)) / d;
        let outer = (e.cone_at(e.s.rim + 2.0 * d) - e.cone_at(e.s.rim + d)) / d;
        // Inner slope is ~0 (smoothstep flattens at 1); the cone is descending.
        assert!(inner.abs() < 1e-3, "wall arrives at the rim with slope {inner}");
        assert!(outer < 0.0, "flank should descend outward, got {outer}");
    }

    /// Protects: A shield has a level summit; a stratocone does not. This is the whole
    /// point of the two-exponent family — with `a = 1` a flat summit is
    /// unreachable at any `b`.
    #[test]
    fn shield_summit_is_level_and_stratocone_summit_is_not() {
        // Protects: a shield has a level summit and a stratocone does not
        // -- the payoff of the two-exponent shape family over one exponent.
        let d = 1e-4;
        let sh = shield();
        let st = strato();
        let sh_slope = ((sh.cone_at(d) - sh.cone_at(0.0)) / d).abs();
        let st_slope = ((st.cone_at(d) - st.cone_at(0.0)) / d).abs();
        assert!(sh_slope < 1e-3, "shield summit should be level, slope {sh_slope}");
        assert!(st_slope > 0.5, "stratocone summit should be steep, slope {st_slope}");
    }

    /// Protects: the stratocone is steeper at the summit than the reference's one cone,
    /// and gentler at the base: that is what "concave-up" buys, and it is what
    /// distinguishes a stratovolcano from the reference's single shape.
    #[test]
    fn stratocone_is_more_concave_than_the_reference_cone() {
        // Protects: the stratocone is steeper than the reference's single
        // power-law cone near the summit and gentler on the apron -- the
        // concave-up shape a stratovolcano needs.
        let e = strato();
        let refc = |t: f64| e.h * (1.0 - t).powf(1.6);
        let d = 1e-4;
        let slope = |f: &dyn Fn(f64) -> f64, t: f64| ((f(t + d) - f(t)) / d).abs();
        let near = 0.30;
        let far = 0.80;
        assert!(
            slope(&|t| e.cone_at(t), near) > slope(&refc, near),
            "stratocone should be steeper than the reference cone near the summit"
        );
        assert!(
            slope(&|t| e.cone_at(t), far) < slope(&refc, far),
            "stratocone should be gentler than the reference cone on the apron"
        );
    }

    /// Protects: age rounds the profile toward a straight cone, the same direction the
    /// reference's `1.6 - age*0.8` moves in, and never past it — below `b = 1`
    /// the toe slope diverges.
    #[test]
    fn age_rounds_the_profile_but_never_past_a_straight_cone() {
        // Protects: age lowers the summit exponent toward a straight cone,
        // the same direction as the reference's own age term, but never
        // past b = 1 where the toe slope would diverge.
        let s = edifice_shape(EdificeKind::Strato);
        let fresh = Edifice::new(s, 0.45, 40.0, 0.0, 0.0, 0.0);
        let old = Edifice::new(s, 0.45, 40.0, 0.0, 0.0, 1.0);
        assert!(old.b < fresh.b, "age should lower the summit exponent");
        assert!(old.b > 1.0, "age must never push b to or below 1.0, got {}", old.b);
        assert!((fresh.b - s.b).abs() < 1e-12);
    }

    /// Protects: the setting picks the morphology; the size roll only picks the class
    /// within it. Same roll, three settings, three different answers.
    #[test]
    fn edifice_kind_follows_the_setting() {
        // Protects: volcanic setting picks the morphology; the size roll
        // only picks the class within it -- same roll, three settings,
        // three different edifice kinds.
        let mid = 0.80;
        assert_eq!(edifice_kind(VolcanicSetting::Arc, mid), EdificeKind::Strato);
        assert_eq!(edifice_kind(VolcanicSetting::Rift, mid), EdificeKind::Shield);
        assert_eq!(edifice_kind(VolcanicSetting::Hotspot, mid), EdificeKind::Shield);
        assert_eq!(edifice_kind(VolcanicSetting::Unclassified, mid), EdificeKind::Strato);
        // Hotspots are shields at every size; arcs and rifts build scoria cones
        // at the small end.
        for roll in [0.0, 0.35, 0.69, 0.70, 0.94, 0.95, 0.999] {
            assert_eq!(edifice_kind(VolcanicSetting::Hotspot, roll), EdificeKind::Shield);
        }
        assert_eq!(edifice_kind(VolcanicSetting::Arc, 0.69), EdificeKind::Cinder);
        assert_eq!(edifice_kind(VolcanicSetting::Rift, 0.69), EdificeKind::Cinder);
        assert_eq!(edifice_kind(VolcanicSetting::Unclassified, 0.96), EdificeKind::Shield);
    }

    /// Protects: flank relief is exactly zero inside the depression and at the toe, so it
    /// can neither fill the caldera nor leave a rough edge where the edifice
    /// meets the surrounding terrain.
    #[test]
    fn flank_relief_vanishes_at_the_rim_and_the_toe() {
        // Protects: flank relief is exactly zero inside the depression and
        // at the toe -- it cannot fill the caldera or leave a rough seam
        // against the surrounding terrain.
        let e = strato();
        assert!(
            (e.add_at(1.0, 0.4, 7.0, 11.0) - e.cone_at(1.0)).abs() < 1e-12,
            "relief should vanish at the toe"
        );
        for k in 0..=6 {
            let t = e.s.rim * k as f64 / 6.0;
            let residual = e.add_at(t, 0.4, 7.0, 11.0) - e.add_at(t, 2.9, 41.0, 3.0);
            assert!(residual.abs() < 1e-12, "relief leaked inside the caldera at t={t}");
        }
    }

    /// Protects: the relief is real, signed, and structured around the edifice rather
    /// than a constant offset — this is the assertion that would catch the
    /// silently-empty case the project has been bitten by four times.
    #[test]
    fn flank_relief_is_present_and_structured() {
        // Protects: flank relief is real, signed and structured around the
        // edifice rather than a constant offset -- catches the
        // silently-empty case this project has been bitten by before.
        let e = strato();
        let t = 0.6;
        let n = 256;
        let mut vals = Vec::with_capacity(n);
        for k in 0..n {
            let theta = -std::f64::consts::PI + 2.0 * std::f64::consts::PI * k as f64 / n as f64;
            let x = 100.0 + 40.0 * t * theta.cos();
            let y = 100.0 + 40.0 * t * theta.sin();
            vals.push(e.add_at(t, theta, x, y) - e.cone_at(t));
        }
        let max = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let min = vals.iter().cloned().fold(f64::INFINITY, f64::min);
        assert!(max > 1e-4, "relief has no positive lobe: max {max}");
        assert!(min < -1e-4, "relief has no incision: min {min}");
        let crossings = vals.windows(2).filter(|w| (w[0] < 0.0) != (w[1] < 0.0)).count();
        assert!(
            crossings >= 6,
            "relief around the flank is not structured (only {crossings} sign changes)"
        );
    }

    /// Protects: both relief terms are live, isolated from each other.
    ///
    /// `add_at`'s gully term is a function of `(t, theta)` alone and its fbm
    /// term of `(x, y)` alone, so holding one pair fixed while varying the other
    /// measures exactly one of them. Physically the two pairs move together on a
    /// real edifice; here they are separable, which is what lets a zeroed
    /// frequency or a zeroed blend weight fail loudly instead of hiding behind
    /// the other term.
    #[test]
    fn both_relief_scales_are_live() {
        // Protects: the gully term and the fbm lump term are both live and
        // isolated from each other -- a zeroed frequency or blend weight
        // in either would otherwise hide behind the other.
        for e in [cinder(), strato(), shield()] {
            let t = 0.6;
            // Same cell, two bearings a half-gully apart: only the gully term moves.
            let half = std::f64::consts::PI / e.gullies as f64;
            let angular =
                (e.add_at(t, 0.3 + half, 100.0, 100.0) - e.add_at(t, 0.3, 100.0, 100.0)).abs();
            assert!(angular > 1e-6, "the gully term is dead: angular variation {angular}");
            // Same (t, theta), two cells: only the fbm term moves.
            let spatial = (e.add_at(t, 0.3, 100.0, 100.0) - e.add_at(t, 0.3, 137.0, 91.0)).abs();
            assert!(spatial > 1e-6, "the fbm term is dead: spatial variation {spatial}");
            // Same bearing and cell, two radii, with the mid-flank envelope
            // divided out so only the gully term's *radial* axis is left. Drop
            // that axis and gullies become perfectly straight radial stripes.
            let relief_over_envelope = |t: f64| {
                let u = (t - e.s.rim) / (1.0 - e.s.rim);
                (e.add_at(t, 0.3, 100.0, 100.0) - e.cone_at(t)) / (4.0 * u * (1.0 - u))
            };
            let radial = (relief_over_envelope(0.75) - relief_over_envelope(0.45)).abs();
            assert!(radial > 1e-6, "gullies do not vary down the flank: {radial}");
        }
    }

    /// Protects: two edifices at different centres get different relief. The salt is
    /// derived from the centre — deliberately, rather than from an RNG draw —
    /// so a whole volcanic province does not come out stamped from one mould.
    #[test]
    fn relief_is_decorrelated_by_edifice_centre() {
        // Protects: two edifices at different centres get different
        // relief -- the salt is derived from the centre, deliberately, so
        // a whole province is not stamped from one mould.
        let s = edifice_shape(EdificeKind::Strato);
        let base = Edifice::new(s, 0.45, 40.0, 100.0, 100.0, 0.0);
        let moved_x = Edifice::new(s, 0.45, 40.0, 143.0, 100.0, 0.0);
        let moved_y = Edifice::new(s, 0.45, 40.0, 100.0, 167.0, 0.0);
        let sample = |e: &Edifice| e.add_at(0.6, 0.3, 100.0, 100.0);
        assert_ne!(sample(&base), sample(&moved_x), "the salt ignores the centre's x");
        assert_ne!(sample(&base), sample(&moved_y), "the salt ignores the centre's y");
    }

    /// Protects: the setting reaches the stamp through `place_sized_volcano`, on the same
    /// RNG stream: identical seed and placement, two settings, two fields.
    #[test]
    fn setting_changes_what_place_sized_volcano_stamps() {
        // Protects: the volcanic setting reaches the stamp through
        // place_sized_volcano, on the same RNG stream -- identical seed
        // and placement, two settings, two different fields.
        let (gw, gh) = (64usize, 64usize);
        let stamp = |setting| {
            let mut field = vec![0f32; gw * gh];
            let mut volc = vec![0f32; gw * gh];
            let mut rng = Mulberry32::new(7);
            let plan = place_sized_volcano(gw, gh, 800.0, 4000.0, 32.0, 32.0, &mut rng, 0.1, setting, EdificeModel::Morphological);
            stamp_planned(gw, gh, &mut field, &mut volc, 4000.0, plan.as_slice(), None, false, false, None);
            (field, volc)
        };
        let (arc, arc_v) = stamp(VolcanicSetting::Arc);
        let (hot, hot_v) = stamp(VolcanicSetting::Hotspot);
        assert_eq!(arc_v, hot_v, "the volcanic-field mark depends on placement only");
        assert!(arc.iter().any(|&v| v > 0.0), "arc stamp wrote nothing");
        assert_ne!(arc, hot, "arc and hotspot should build different edifices");
    }
}

/// `stampOneVolcano()` (reference HTML lines 3466-3473): radial cone with
/// an optional caldera dip (a summit depression once the volcano is tall
/// enough), and an age-damped volcanic-field mark for later biome/texture
/// use.
///
/// `shape` is `None` for [`EdificeModel::Reference`] — the JS code below runs
/// untouched — and `Some` for the morphological model, which replaces the
/// per-cell `add` and nothing else. The bounding box, the `d > R` cut, the
/// rounding-then-clamp order and the `volcanic_field` mark are shared: that
/// mark is `(1-t)*(1-age)`, a function of placement alone, so it is
/// bit-identical under both models by construction.
///
/// The `field[i]+=add; if(field[i]>1)... else if(field[i]<0)...` sequence
/// needs its rounding-then-clamp order preserved exactly: JS rounds the
/// sum to `f32` *first* (the real `Float32Array` store), then clamps
/// based on that *rounded* value. Clamping the pre-rounding `f64` sum
/// instead (the natural-looking Rust translation) can disagree right at
/// the boundary — a sum just under `1.0` in `f64` can round *up* past
/// `1.0` in `f32`, or vice versa, and only checking post-rounding catches
/// the case JS actually clamps.
///
/// Returns the edifice, where it has a kind and stands: what [`volcano_piles`]
/// lays when `field` is `None`.
#[allow(clippy::too_many_arguments)]
fn stamp_one_volcano(
    gw: usize,
    gh: usize,
    // The land it raises. `None` (`EdificeModel::Morphometric::height_limit`): the row and the marks alone.
    mut field: Option<&mut [f32]>,
    volcanic_field: &mut [f32],
    peak_m: f64,
    cx: f64,
    cy: f64,
    rad_cells: f64,
    height_m: f64,
    age: f64,
    kind: Option<EdificeKind>,
    crater: Option<(f64, f64, f64)>,
    setting: VolcanicSetting,
    mut trace: Option<&mut VolcanoTrace>,
    soft_top: bool,
    gully_cell_km: Option<f64>,
    // Ruling IU item 4: record the row and stamp nothing (the scoria-cone cull).
    bare: bool,
    // C-5 (`EdificeModel::Morphometric::age_weathering`): shape by the edifice's years.
    aged: bool,
    // LC-32 (`WorldParams::seam_fit`): the disc goes on across a planet's date line. `false` cuts it off at the map's edge.
    wrap: bool,
) -> Option<volcano_piles::Cone> {
    // `kind` is `None` for the reference model, whose stamp has no shape; the
    // morphological model's shape is a pure function of the kind, with VA-5's
    // summit crater `(floor, rim, depth)` replacing the table's when given.
    let shape = kind.map(edifice_shape).map(|mut s| {
        if let Some((floor, rim, depth)) = crater {
            s.floor = floor;
            s.rim = rim;
            s.depth = depth;
        }
        s
    });
    let years = volcano_attr::respread_age_years(age);
    // C-5: the shape left after `years`, by kind. `None` with the switch off, and for the reference's cone, which has no
    // kind to weather by; both keep the draw's own damping.
    let worn = kind.filter(|_| aged).map(|k| volcano_age::weathering(k, crater.is_none(), years));
    let h = (height_m / peak_m) * 0.9 * worn.map_or(1.0 - age * 0.5, |w| w.height);
    let r = rad_cells.max(2.0);
    // GF-1: record this edifice so the geology stage can recover which one won
    // each cell's `volcanic_field` max. Recording only; nothing below reads it.
    // VA-1 adds the kind and age the stamp was drawn with (see
    // `PlacedEdifice`'s doc): values already in hand, recorded, never re-read.
    // Ruling CX item 2 adds the age in years under the re-spread map, so the
    // row names the map it was written under (save compatibility).
    let trace_id = trace.as_deref_mut().map(|t| {
        t.edifices.push(PlacedEdifice {
            setting,
            cx,
            cy,
            r,
            h,
            kind,
            age,
            years: Some(years),
            crater: crater.map(|(f, rm, _)| (f, rm)),
            // Filled in by the engine from the plate field after stamping
            // (`rift_trend`), which this stamp does not see.
            rift_bearing: None,
        });
        (t.edifices.len() - 1) as u32
    });
    // Ruling IU item 4 (`bare`, the scoria-cone cull): the row is recorded
    // above and nothing else is done. No height, and no `volcanic_field` or
    // trace-winner claim either: the cone is not on the ground, so the
    // geology column (lithology), `fill_edifice_pits` (which acts on
    // `volcanic_field > 0` ground) and the lake classifier must not treat the
    // disc as edifice. The row still places the pin, the mark and the
    // renderer's colour, which read the table's geometry
    // (`volcano_attr::VolcanoIndex`), not these rasters.
    if bare {
        return None;
    }
    let caldera = height_m > 1000.0;
    // The morphological model gives *every* edifice a summit depression, so it
    // does not consult `caldera`. That is not a loosened threshold, it is the
    // right morphology: a scoria cone always has a summit crater (the 70% class
    // the reference's 1 000 m gate leaves as smooth points), a stratocone
    // usually does, and a shield has a summit pit. The gate stays only on the
    // reference path, where it is `stampOneVolcano`'s own.
    // `gully_cell_km` (Ruling CO item 2): `Some(km per cell)` re-dissects the
    // edifice by kind (`Edifice::by_kind`); `None` is the shipped law.
    let edifice = shape.zip(kind).map(|(s, k)| stamped_edifice(s, k, worn, gully_cell_km, h, r, cx, cy, age));
    let y0 = (((cy - r) as i64).max(0)) as usize;
    let y1 = (((cy + r) as i64).min(gh as i64 - 1)).max(0) as usize;
    for y in y0..=y1 {
        // `at`: the place as the disc sees it, past the edge of the map where it goes on; `x`: its column.
        for at in (cx - r) as i64..=(cx + r) as i64 {
            let Some(x) = volcano_kinds::column(at, gw, wrap) else { continue };
            let dx = at as f64 - cx;
            let dy = y as f64 - cy;
            let d = js_hypot(dx, dy);
            if d > r {
                continue;
            }
            let t = d / r;
            let i = y * gw + x;
            if let Some(field) = field.as_deref_mut() {
                let add = match &edifice {
                    None => {
                        let mut add = h * js_pow(1.0 - t, 1.6 - age * 0.8);
                        if caldera && t < 0.16 {
                            add -= h * 0.5 * (1.0 - t / 0.16);
                        }
                        add
                    }
                    // `js_atan2`, not `f64::atan2`, for the same reason the rest of
                    // this crate uses it: it is a vendored implementation, so a
                    // seeded world renders identically on every platform rather
                    // than tracking whatever libm the host shipped.
                    Some(e) => e.add_at(t, js_atan2(dy, dx), at as f64, y as f64),
                };
                raise(field, i, add, soft_top);
            }
            let candidate = (1.0 - t) * (1.0 - age);
            if let (Some(tr), Some(id)) = (trace.as_deref_mut(), trace_id) {
                // Strictly greater: on a tie the earlier edifice keeps the
                // cell, and the stored value is the same either way.
                if candidate > volcanic_field[i] as f64 {
                    tr.winner[i] = id;
                }
            }
            let vv = candidate.max(volcanic_field[i] as f64);
            volcanic_field[i] = vv as f32;
        }
    }
    edifice.zip(kind).map(|(profile, kind)| volcano_piles::Cone { kind, cx, cy, r, profile, old: volcano_piles::is_old(years) })
}

/// Raises cell `i` by `add`, stored and then clipped as [`stamp_one_volcano`] says: at 0, and at 1 without `soft_top`.
fn raise(field: &mut [f32], i: usize, add: f64, soft_top: bool) {
    add_rounded(field, i, add);
    let stored = field[i] as f64;
    // `soft_top` (H2, app-side; `orogen::soft_ceiling`'s doc): the
    // caller saturates the top smoothly after every stamp has landed,
    // so the stamp keeps what it adds above 1 instead of cutting the
    // summit flat. `false` is the reference's clip, by control flow.
    if stored > 1.0 && !soft_top {
        field[i] = 1.0;
    } else if stored < 0.0 {
        field[i] = 0.0;
    }
}

/// The profile [`stamp_one_volcano`] lays: weathered by the edifice's years where `worn` is given (C-5), else damped by its age draw, and
/// re-dissected by kind with `gully_cell_km` (Ruling CO item 2). One function, because [`young_cones`] lifts a cone off again and must
/// rebuild exactly this from the table's row.
#[allow(clippy::too_many_arguments)] // the row's fields and the model's two laws
fn stamped_edifice(s: EdificeShape, k: EdificeKind, worn: Option<volcano_age::Weathering>, gully_cell_km: Option<f64>, h: f64, r: f64, cx: f64, cy: f64, age: f64) -> Edifice {
    if let Some(w) = worn {
        return Edifice::aged(s, k, w, h, r, cx, cy);
    }
    let e = Edifice::new(s, h, r, cx, cy, age);
    match gully_cell_km {
        Some(c) => e.by_kind(k, r, c),
        None => e,
    }
}

/// One edifice as [`place_sized_volcano`] planned it: every value the draws and the edifice model settled, and nothing of the ground.
/// What [`stamp_planned`] hands [`stamp_one_volcano`], whose parameters say what each is.
struct PlannedVolcano {
    cx: f64,
    cy: f64,
    rad_cells: f64,
    height_m: f64,
    age: f64,
    kind: Option<EdificeKind>,
    /// `(floor, rim, depth)`.
    crater: Option<(f64, f64, f64)>,
    setting: VolcanicSetting,
    gully_cell_km: Option<f64>,
    bare: bool,
    aged: bool,
}

/// Stamps a whole plan, in the order it was planned (R1.5 C-7, FR-1). No draw reads the ground, so planning every edifice first and
/// stamping them after changes no byte of either the reference's stamps or the app's; the order must stay the plan's, because each
/// stamp rounds and clips on what the one before it left, and the trace's rows follow it.
///
/// With `room` (the height limit) the land is raised once, at the end, by all of them joined ([`volcano_piles`]); the rows and the marks are written as without it.
#[allow(clippy::too_many_arguments)] // `stamp_one_volcano`'s own, less what the plan holds
fn stamp_planned(
    gw: usize,
    gh: usize,
    field: &mut [f32],
    volcanic_field: &mut [f32],
    peak_m: f64,
    plan: &[PlannedVolcano],
    mut trace: Option<&mut VolcanoTrace>,
    soft_top: bool,
    wrap: bool,
    room: Option<volcano_piles::Room>,
) {
    let mut cones = Vec::new();
    for v in plan {
        cones.extend(stamp_one_volcano(
            gw,
            gh,
            room.is_none().then_some(&mut *field),
            volcanic_field,
            peak_m,
            v.cx,
            v.cy,
            v.rad_cells,
            v.height_m,
            v.age,
            v.kind,
            v.crater,
            v.setting,
            trace.as_deref_mut(),
            soft_top,
            v.gully_cell_km,
            v.bare,
            v.aged,
            wrap,
        ));
    }
    if let Some(room) = room {
        volcano_piles::change(gw, gh, wrap, room, &[], &[], &cones, |i, add, _| raise(field, i, add, soft_top));
    }
}

/// `placeSizedVolcano()` (reference HTML lines 3487-3495): picks a
/// power-law size class (70% small cinder cones, 25% stratovolcanoes, 5%
/// large shields) and plans one, which [`stamp_planned`] stamps (the
/// reference stamps it here; no draw reads the ground, so the order is free).
/// Returns `None` (JS: `null`) when `x, y` falls outside the grid — checked *before* any RNG draw, so an
/// out-of-bounds placement consumes zero random numbers, not a partial
/// draw; get this ordering wrong and every subsequent placement in the
/// caller's loop silently uses the wrong random stream.
///
/// The size roll `r` does double duty under [`EdificeModel::Morphological`]:
/// it still picks the height/radius class exactly as the reference does, and
/// [`edifice_kind`] reads the *same already-drawn value* to pick the
/// morphology. No extra draw, so the stream is untouched either way.
#[allow(clippy::too_many_arguments)]
fn place_sized_volcano(
    gw: usize,
    gh: usize,
    map_width_km: f64,
    peak_m: f64,
    x: f64,
    y: f64,
    rng: &mut Mulberry32,
    age: f64,
    setting: VolcanicSetting,
    model: EdificeModel,
) -> Option<PlannedVolcano> {
    if x < 0.0 || y < 0.0 || x >= gw as f64 - 1.0 || y >= gh as f64 - 1.0 {
        return None;
    }
    let cell_km = map_width_km / gw as f64;
    let r = rng.next_f64();
    let mut h_m;
    let rad_km;
    if r < 0.70 {
        h_m = 200.0 + rng.next_f64() * 800.0;
        rad_km = 2.0 + rng.next_f64() * 8.0;
    } else if r < 0.95 {
        h_m = 1000.0 + rng.next_f64() * 2000.0;
        rad_km = 10.0 + rng.next_f64() * 20.0;
    } else {
        h_m = 3000.0 + rng.next_f64() * 4000.0;
        rad_km = 30.0 + rng.next_f64() * 50.0;
    }
    h_m = h_m.min(peak_m * 0.95);
    let kind = match model {
        EdificeModel::Reference => None,
        EdificeModel::Morphological | EdificeModel::Morphometric { .. } => Some(edifice_kind(setting, r)),
    };
    // VA-5 (see `EdificeModel::Morphometric`): overrides of values already
    // drawn, never a new draw.
    let mut rad_km = rad_km;
    let mut crater = None;
    let gully_cell_km = matches!(model, EdificeModel::Morphometric { gully_by_kind: true, .. }).then_some(cell_km);
    let aged = matches!(model, EdificeModel::Morphometric { age_weathering: true, .. });
    let mut bare = false;
    if let EdificeModel::Morphometric { m_per_unit, cinder_grid_law, cinder_floor_cull, height_limit, .. } = model {
        // The metres the cone will stand before age damping: the stamp's own
        // normalised height (`stamp_one_volcano`'s `h` at age 0) times the
        // engine's metres per unit.
        let mut stand_m = h_m / peak_m * 0.9 * m_per_unit;
        // C-11: lowered here, where the drawn metres become the map's, so everything read from the height below and in the
        // table (a cone's width, its crater, a caldera, the years' wear) follows. The hair over the limit is for rounding: at sea level 0.42
        // both sides are the same number worked out in two orders, and an ordinary cone must keep every bit.
        if let Some(limit_m) = kind.filter(|_| height_limit).map(|k| height_limit_m(k, h_m))
            && stand_m > limit_m * (1.0 + 1e-9)
        {
            h_m *= limit_m / stand_m;
            stand_m = limit_m;
        }
        match kind {
            Some(EdificeKind::Cinder) if stand_m.is_finite() && stand_m > 0.0 => {
                rad_km = if cinder_grid_law {
                    // Ruling CX item 4: size to the height the cone keeps,
                    // never below the grid's floor (`CINDER_KEPT_SHARE`,
                    // `CINDER_MIN_RADIUS_CELLS`).
                    // Ruling IU item 4: where the floor itself is over 5 km the
                    // cone is recorded but not stamped.
                    bare = cinder_floor_cull && cinder_floor_culled(cell_km);
                    (CINDER_KEPT_SHARE * stand_m / 1000.0 / (2.0 * CINDER_FRESH_HW)).max(CINDER_MIN_RADIUS_CELLS * cell_km)
                } else {
                    stand_m / 1000.0 / (2.0 * CINDER_FRESH_HW)
                };
            }
            Some(EdificeKind::Strato) => {
                let pick = cartalith_noise::hash((x * 16.0) as i32, (y * 16.0) as i32, 0x5A1D);
                if pick >= STRATO_CALDERA_SHARE {
                    let rim = (STRATO_CRATER_KM / rad_km.max(1e-6)).clamp(0.03, edifice_shape(EdificeKind::Strato).rim);
                    crater = Some((rim * 0.45, rim, STRATO_CRATER_DEPTH));
                }
            }
            _ => {}
        }
    }
    Some(PlannedVolcano {
        cx: x,
        cy: y,
        rad_cells: clamp_feature_radius_cells(rad_km / cell_km, gw, gh),
        height_m: h_m,
        age,
        kind,
        crater,
        setting,
        gully_cell_km,
        bare,
        aged,
    })
}

/// `stampVolcanoesSimple()` (reference HTML lines 3497-3505): dusts
/// volcanoes along plate boundaries (80% of the time, when any exist) or
/// at random, jittered by up to 6 cells.
///
/// **Not the JS default** — `state.volc.provinces` defaults to `true`,
/// which routes through `stamp_volcanoes_provinces` (below; clustered
/// arc/rift/hotspot chains) instead. This is the shared foundation
/// (`stampOneVolcano`/`placeSizedVolcano`) both modes build on, and stays
/// reachable as the `provinces: false` path (`cartalith-engine`'s own
/// `VolcanismParams::provinces`).
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_simple(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
) {
    stamp_volcanoes_simple_shaped(
        gw,
        gh,
        seed,
        map_width_km,
        peak_m,
        boundary_mask,
        volc_count,
        volc_age,
        field,
        volcanic_field,
        EdificeModel::Reference,
    )
}

/// [`stamp_volcanoes_simple`] with the edifice model selectable.
///
/// Additive rather than a parameter on the existing entry point on purpose:
/// the reference-behaviour symbol the golden suites call stays exactly the
/// symbol they call, so no golden's call site has to be edited to add a
/// divergent mode — and nobody can re-baseline one by accident.
///
/// This mode has no province classification (that is what makes it "simple"),
/// so every placement is [`VolcanicSetting::Unclassified`] and the morphology
/// falls back to the reference's own size classes.
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_simple_shaped(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
    edifice: EdificeModel,
) {
    stamp_volcanoes_simple_traced(
        gw,
        gh,
        seed,
        map_width_km,
        peak_m,
        boundary_mask,
        volc_count,
        volc_age,
        field,
        volcanic_field,
        edifice,
        None,
        false,
        false,
    )
}

/// [`stamp_volcanoes_simple_shaped`] that also records, in `trace`, every
/// edifice it stamps and which one won each cell's `volcanic_field` max
/// (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4). `None` is the untraced function by
/// control flow; with `Some`, `field` and `volcanic_field` are bit-identical
/// too, because the trace is only written, never read, here.
///
/// `soft_top` (H2, owner Ruling CU item 1; the engine passes
/// `TectonicParams::orogen_relief`): `true` leaves what a stamp adds above 1
/// for `orogen::soft_ceiling` to saturate, `false` is the reference's clip at 1.
/// `wrap` (LC-32, `WorldParams::seam_fit`): an edifice at a planet's date line is whole; `false` cuts it off at the edge.
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_simple_traced(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
    edifice: EdificeModel,
    trace: Option<&mut VolcanoTrace>,
    soft_top: bool,
    wrap: bool,
) {
    let mut rng = Mulberry32::new(seed ^ 0x5bf03635);
    let bc: Vec<usize> = (0..boundary_mask.len())
        .filter(|&i| boundary_mask[i] != 0)
        .collect();
    let mut plan = Vec::new();
    let mut guard = 0;
    while (plan.len() as i32) < volc_count && guard < volc_count * 40 {
        guard += 1;
        let (mut cx, cy);
        if !bc.is_empty() && rng.next_f64() < 0.8 {
            let idx = bc[(rng.next_f64() * bc.len() as f64) as usize];
            cx = (idx % gw) as f64;
            cy = (idx / gw) as f64;
        } else {
            cx = (rng.next_f64() * gw as f64).floor();
            cy = (rng.next_f64() * gh as f64).floor();
        }
        cx += (rng.next_f64() * 2.0 - 1.0) * 6.0;
        let cy = cy + (rng.next_f64() * 2.0 - 1.0) * 6.0;
        // `rng()*v.age` is a call-site argument in JS, evaluated before
        // placeSizedVolcano's own body runs — the age draw happens
        // *before* the r/hM/radKm draws inside it, not after.
        let age = rng.next_f64() * volc_age;
        plan.extend(place_sized_volcano(gw, gh, map_width_km, peak_m, cx, cy, &mut rng, age, VolcanicSetting::Unclassified, edifice));
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, volcano_piles::Room::of(edifice));
}

/// `classifyBoundaries()` (reference HTML lines 3508-3512): splits plate
/// boundary cells by stress sign — convergent (subduction, `s > 0.05`) vs.
/// divergent (rift, `s < -0.05`). `stress_field` is a per-cell `f32`
/// (`Float32Array` in JS); comparing the `f64`-promoted value against the
/// `f64` literal thresholds, rather than comparing two `f32`s directly,
/// matches how JS itself reads a typed-array element back as a full-width
/// number before the comparison.
///
/// # The transform leak this sign test cannot see
///
/// `stress_field` carries only the **normal** (convergence) component `C`.
/// The tangential component `S` is accumulated separately into `shearField`
/// and never reaches here — so a transform boundary, whose whole signature
/// is *small `|C|`, large `|S|`*, is invisible to a test on the sign of `C`.
/// Worse, `stress_field` is Gaussian-blurred and max-normalized before this
/// runs, so a transform cell inherits its neighbours' convergent stress and
/// reads as a healthy `s > 0.05`. It then lands in `conv` and becomes a
/// volcanic-arc site.
///
/// Measured on a 256x160 grid over 12 seeds (`volcano_transform_boundaries.rs`,
/// `arc_and_rift_pools_are_polluted_by_transform_cells`): of 11 248 cells in
/// the `conv` pool, 3 863 (34%) are cells this crate's own `classify_boundary`
/// types as `btype::TRANSFORM`; the `div` pool is 32% transform. Transform
/// margins are not a major volcanic environment — they produce earthquakes,
/// fault scarps and offset drainage, not stratocones — so a third of every
/// arc and rift is geologically in the wrong place.
///
/// `boundary_type` is the fix, and it is **opt-in**: pass `None` and this is
/// bit-for-bit the reference's own two-pool split (what
/// `golden_parity_volc_provinces.rs` pins). Pass `Some(&stress.boundary_type)`
/// — the field `compute_stress` already returns beside the mask, computed from
/// the raw *unblurred* per-edge `C`/`S` where the shear test is still
/// meaningful — and shear-dominant cells are dropped from both pools.
fn classify_boundaries(
    boundary_mask: &[u8],
    stress_field: &[f32],
    boundary_type: Option<&[u8]>,
) -> (Vec<usize>, Vec<usize>) {
    let mut conv = Vec::new();
    let mut div = Vec::new();
    for i in 0..boundary_mask.len() {
        if boundary_mask[i] == 0 {
            continue;
        }
        // Opt-in only: `None` keeps the reference's exact pools.
        if boundary_type.is_some_and(|bt| bt[i] == btype::TRANSFORM) {
            continue;
        }
        let s = stress_field[i] as f64;
        if s > 0.05 {
            conv.push(i);
        } else if s < -0.05 {
            div.push(i);
        }
    }
    (conv, div)
}

/// `placeProvinceVolcanoes()` (reference HTML lines 3514-3538): places one
/// province's volcanoes — an age-progressive hotspot chain along plate
/// drift, or (arc/rift) boundary-hugging placements spaced along the
/// matching convergent/divergent cell pool, falling back to a scatter
/// around the province centre when that pool has no candidates within
/// `rad_prov`. The reference's own `placed` return array is never read by
/// its one caller (`stamp_volcanoes_provinces` discards it), and it stamps
/// as it places; this appends each edifice to `plan`, in the same order, for
/// [`stamp_planned`].
///
/// Every RNG draw below is its own `let`, in the same left-to-right order
/// the JS source's (multi-draw) argument lists evaluate in —
/// `place_sized_volcano` also takes `rng: &mut Mulberry32`, so inlining
/// draws directly as call arguments the way the JS source reads would
/// need two live mutable borrows of `rng` at once (one held for the `rng`
/// argument itself, one for a later argument's own `.next_f64()` call) and
/// doesn't compile; splitting each draw into its own statement first, in
/// JS's exact argument-evaluation order, is both what compiles and what's
/// order-correct.
#[allow(clippy::too_many_arguments)]
fn place_province_volcanoes(
    gw: usize,
    gh: usize,
    map_width_km: f64,
    peak_m: f64,
    plate_id: &[u16],
    plates: &[Plate],
    kind: &str,
    cx: f64,
    cy: f64,
    rad_prov: f64,
    count: i32,
    conv: &[usize],
    div: &[usize],
    rng: &mut Mulberry32,
    cell_km: f64,
    volc_age: f64,
    edifice: EdificeModel,
    plan: &mut Vec<PlannedVolcano>,
) {
    // The province `kind` the reference draws and then uses only for placement.
    // This is the whole of "the volcanic setting the placement lane classifies"
    // — it already existed, one frame up the stack, and was discarded here.
    let setting = match kind {
        "arc" => VolcanicSetting::Arc,
        "rift" => VolcanicSetting::Rift,
        _ => VolcanicSetting::Hotspot,
    };
    if kind == "hotspot" {
        let pid = plate_id[(cy as usize) * gw + cx as usize] as usize;
        let pl = &plates[pid];
        let (mut ux, mut uy) = (pl.vx, pl.vy);
        let l = js_hypot(ux, uy);
        let l = if l == 0.0 { 1.0 } else { l };
        ux /= l;
        uy /= l;
        let step = (80.0 + rng.next_f64() * 70.0) / cell_km;
        for n in 0..count {
            let t = n as f64 - (count as f64 - 1.0) / 2.0;
            let jx = (rng.next_f64() * 2.0 - 1.0) * 6.0;
            let jy = (rng.next_f64() * 2.0 - 1.0) * 6.0;
            let x = cx + ux * step * t + jx;
            let y = cy + uy * step * t + jy;
            let age = ((n as f64 / (count as f64 - 1.0).max(1.0)) * 0.85 + rng.next_f64() * volc_age * 0.4).min(1.0);
            plan.extend(place_sized_volcano(gw, gh, map_width_km, peak_m, x, y, rng, age, setting, edifice));
        }
        return;
    }

    let pool: &[usize] = if kind == "arc" { conv } else { div };
    let mut cand: Vec<usize> = pool
        .iter()
        .copied()
        .filter(|&i| {
            let x = (i % gw) as f64;
            let y = (i / gw) as f64;
            js_hypot(x - cx, y - cy) <= rad_prov
        })
        .collect();
    let sp = (50.0 + rng.next_f64() * 100.0) / cell_km;

    if cand.is_empty() {
        for _ in 0..count {
            // `6.283`, not `TAU` -- the reference HTML's own literal
            // (line 3530), not a full-precision 2*pi. Matching it exactly
            // is the point (`cartalith-rust-conventions`: match precision,
            // don't improve it).
            #[allow(clippy::approx_constant)]
            let a = rng.next_f64() * 6.283;
            let r = rng.next_f64() * rad_prov * 0.5;
            let age = rng.next_f64() * volc_age;
            plan.extend(place_sized_volcano(gw, gh, map_width_km, peak_m, cx + js_cos(a) * r, cy + js_sin(a) * r, rng, age, setting, edifice));
        }
        return;
    }

    // Fisher-Yates shuffle -- JS's own loop shape exactly
    // (`for(k=cand.length-1;k>0;k--)`), not a library shuffle, since the
    // exact RNG draw sequence is load-bearing for parity.
    for k in (1..cand.len()).rev() {
        let j = (rng.next_f64() * (k as f64 + 1.0)) as usize;
        cand.swap(k, j);
    }

    let mut chosen: Vec<usize> = Vec::new();
    for &i in &cand {
        let x = (i % gw) as f64;
        let y = (i / gw) as f64;
        let ok = chosen.iter().all(|&c| {
            let cxp = (c % gw) as f64;
            let cyp = (c / gw) as f64;
            js_hypot(x - cxp, y - cyp) >= sp
        });
        if ok {
            chosen.push(i);
            if chosen.len() as i32 >= count {
                break;
            }
        }
    }

    let mut pc = 0;
    for &i in &chosen {
        let x = (i % gw) as f64;
        let y = (i / gw) as f64;
        let jx = (rng.next_f64() * 2.0 - 1.0) * 6.0;
        let jy = (rng.next_f64() * 2.0 - 1.0) * 6.0;
        let age = rng.next_f64() * volc_age;
        plan.extend(place_sized_volcano(gw, gh, map_width_km, peak_m, x + jx, y + jy, rng, age, setting, edifice));
        pc += 1;
    }
    while pc < count {
        let base = if !chosen.is_empty() {
            chosen[(rng.next_f64() * chosen.len() as f64) as usize]
        } else {
            cand[(rng.next_f64() * cand.len() as f64) as usize]
        };
        let bx = (base % gw) as f64;
        let by = (base / gw) as f64;
        let jx = (rng.next_f64() * 2.0 - 1.0) * 8.0;
        let jy = (rng.next_f64() * 2.0 - 1.0) * 8.0;
        let age = rng.next_f64() * volc_age;
        plan.extend(place_sized_volcano(gw, gh, map_width_km, peak_m, bx + jx, by + jy, rng, age, setting, edifice));
        pc += 1;
    }
}

/// `stampVolcanoesProvinces()` (reference HTML lines 3540-3556): the JS
/// default (`state.volc.provinces` = `true`) — clusters volcanoes into a
/// handful of provinces (75% arc/subduction, 15% rift, 10% hotspot chain)
/// along plate boundaries rather than dusting them uniformly the way
/// `stamp_volcanoes_simple` does.
///
/// The three settings are already geologically distinct here, and the split
/// is the reference's own: **arc** hugs the convergent pool, **rift** the
/// divergent pool, and **hotspot** takes no boundary at all — it seeds at a
/// uniformly random cell and lays an age-progressive chain along the local
/// plate's drift vector, so a volcano genuinely does not imply a plate
/// boundary here. What was missing is the fourth setting: **transform
/// margins, which are not a volcanic environment and were silently feeding
/// both the arc and rift pools.** `boundary_type` excludes them; see
/// `classify_boundaries` for the measurement and for why `stress_field`
/// alone cannot detect them. `None` reproduces the reference exactly.
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_provinces(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    stress_field: &[f32],
    boundary_type: Option<&[u8]>,
    plate_id: &[u16],
    plates: &[Plate],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
) {
    stamp_volcanoes_provinces_shaped(
        gw,
        gh,
        seed,
        map_width_km,
        peak_m,
        boundary_mask,
        stress_field,
        boundary_type,
        plate_id,
        plates,
        volc_count,
        volc_age,
        field,
        volcanic_field,
        EdificeModel::Reference,
    )
}

/// [`stamp_volcanoes_provinces`] with the edifice model selectable.
///
/// Additive rather than a parameter on the existing entry point, for the reason
/// [`stamp_volcanoes_simple_shaped`] gives.
///
/// This is where the setting actually reaches the edifice: the province `kind`
/// this function already rolls is handed to `place_province_volcanoes`, which
/// (under [`EdificeModel::Morphological`]) now passes it on to
/// [`edifice_kind`] instead of dropping it. Arc provinces build stratocones,
/// rift and hotspot provinces build shields, and the small end of every
/// province builds scoria cones — none of it from a fresh random roll.
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_provinces_shaped(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    stress_field: &[f32],
    boundary_type: Option<&[u8]>,
    plate_id: &[u16],
    plates: &[Plate],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
    edifice: EdificeModel,
) {
    stamp_volcanoes_provinces_traced(
        gw,
        gh,
        seed,
        map_width_km,
        peak_m,
        boundary_mask,
        stress_field,
        boundary_type,
        plate_id,
        plates,
        volc_count,
        volc_age,
        field,
        volcanic_field,
        edifice,
        None,
        false,
        false,
    )
}

/// [`stamp_volcanoes_provinces_shaped`] that also records every edifice and
/// its **setting** in `trace` -- the arc/rift/hotspot roll this function
/// already makes per province and, untraced, throws away after placement.
/// `GEOLOGY_FIRST_SCOPE.md` §2.4 and §4.8 (GF-1): storing it is plumbing, not
/// new classification. `None` is the untraced function by control flow; with
/// `Some`, `field` and `volcanic_field` are bit-identical, because the trace is
/// only written here, never read.
///
/// `soft_top` (H2, owner Ruling CU item 1; the engine passes
/// `TectonicParams::orogen_relief`): `true` leaves what a stamp adds above 1
/// for `orogen::soft_ceiling` to saturate, `false` is the reference's clip at 1.
/// `wrap`: as in [`stamp_volcanoes_simple_traced`].
#[allow(clippy::too_many_arguments)]
pub fn stamp_volcanoes_provinces_traced(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    peak_m: f64,
    boundary_mask: &[u8],
    stress_field: &[f32],
    boundary_type: Option<&[u8]>,
    plate_id: &[u16],
    plates: &[Plate],
    volc_count: i32,
    volc_age: f64,
    field: &mut [f32],
    volcanic_field: &mut [f32],
    edifice: EdificeModel,
    trace: Option<&mut VolcanoTrace>,
    soft_top: bool,
    wrap: bool,
) {
    let mut rng = Mulberry32::new(seed ^ 0x5bf03635);
    let (conv, div) = classify_boundaries(boundary_mask, stress_field, boundary_type);
    let cell_km = map_width_km / gw as f64;
    let n_prov = (js_round(volc_count as f64 / 7.0) as i32).clamp(1, 7);
    let mut remaining = volc_count;
    let mut plan = Vec::new();

    for pi in 0..n_prov {
        if remaining <= 0 {
            break;
        }
        let roll = rng.next_f64();
        let mut kind = if roll < 0.75 {
            "arc"
        } else if roll < 0.90 {
            "rift"
        } else {
            "hotspot"
        };
        if kind == "arc" && conv.is_empty() {
            kind = if !div.is_empty() { "rift" } else { "hotspot" };
        }
        if kind == "rift" && div.is_empty() {
            kind = if !conv.is_empty() { "arc" } else { "hotspot" };
        }

        let (cx, cy, rad_km_p);
        match kind {
            "arc" => {
                let i = conv[(rng.next_f64() * conv.len() as f64) as usize];
                cx = (i % gw) as f64;
                cy = (i / gw) as f64;
                rad_km_p = 100.0 + rng.next_f64() * 200.0;
            }
            "rift" => {
                let i = div[(rng.next_f64() * div.len() as f64) as usize];
                cx = (i % gw) as f64;
                cy = (i / gw) as f64;
                rad_km_p = 200.0 + rng.next_f64() * 400.0;
            }
            _ => {
                cx = (rng.next_f64() * gw as f64).floor();
                cy = (rng.next_f64() * gh as f64).floor();
                rad_km_p = 500.0 + rng.next_f64() * 500.0;
            }
        }

        let prov_left = (n_prov - pi) as f64;
        let mut sub = (js_round(remaining as f64 / prov_left * (0.6 + 0.8 * rng.next_f64())) as i32).max(1);
        if sub > remaining {
            sub = remaining;
        }
        place_province_volcanoes(
            gw,
            gh,
            map_width_km,
            peak_m,
            plate_id,
            plates,
            kind,
            cx,
            cy,
            rad_km_p / cell_km,
            sub,
            &conv,
            &div,
            &mut rng,
            cell_km,
            volc_age,
            edifice,
            &mut plan,
        );
        remaining -= sub;
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, volcano_piles::Room::of(edifice));
}

/// Characteristic width of each of a crater's four topographic features, as a
/// fraction of its **diameter**. These are *read off* the profile
/// `stamp_one_crater` already draws, not chosen — which is why they carry no
/// calibration of their own:
///
/// | feature | where it lives in the profile below | width |
/// |---|---|---|
/// | bowl | `1 - t²` over `t < 1` | `2r` = `1.00 D` |
/// | rim | the annulus `0.85 < t < 1.25` | `0.40 r` = `0.20 D` |
/// | central peak | `t < 0.18` | `0.36 r` = `0.18 D` |
/// | basin rings | `cos(3πt)`, 1.5 cycles over `r` | `0.67 r` = `0.33 D` |
///
/// Diffusion attenuates a feature at a rate set by *its own* length, not the
/// crater's, so `tau` scales as `1/(frac·D)²` — the rim, a fifth of the
/// diameter wide, ages **25x** faster than the bowl it encloses. That is the
/// familiar sequence: a degraded crater is a rimless shallow depression long
/// before it is gone.
const CRATER_FEATURE_BOWL: f64 = 1.0;
const CRATER_FEATURE_RIM: f64 = 0.2; // 0.40r = 0.20D, per the table above
const CRATER_FEATURE_PEAK: f64 = 0.18; // 0.36r = 0.18D, per the table above
const CRATER_FEATURE_RINGS: f64 = 1.0 / 3.0; // 0.67r = 0.33D, per the table above

/// The **shock aureole**'s characteristic width, in the same units as the four
/// topographic fractions above: a multiple of the crater's diameter.
///
/// `impact_field` is not topography. It marks shocked rock and impact melt for
/// the lithology stage, and that signature is emplaced *in the rock* rather
/// than *in the surface* — a crater whose relief has relaxed away still leaves
/// shatter cones and a melt sheet. **The shock record therefore outlives the
/// landform**, and the owner's third ruling of 2026-09-02 is that it should
/// fade rather than stay pristine, not that it should fade at the same rate.
///
/// The rate is expressed the only way this file already knows how — a feature
/// length fed through the same `1/(frac·D)²` law — so it introduces no second
/// mechanism and no second calibration. `2.0` is the shocked zone's own extent:
/// the continuous ejecta blanket and its shock aureole reach roughly one crater
/// *radius* beyond the rim, so the affected patch is about **twice** the
/// crater's diameter across, against the bowl's `1.00 D`. That makes the shock
/// signature's timescale exactly **4x** the bowl's, which is the "gentler than
/// the topographic one" the ruling asks for.
///
/// **This is a ratio chosen inside the existing family, not a fitted number.**
/// The 2:1 extent is the standard order-of-magnitude figure for a continuous
/// ejecta blanket; nothing here claims a shock-annealing rate was measured, and
/// no source in this repository has been checked for one. What is defensible is
/// the *sign and the shape*: monotone decay, slower than the relief, on the
/// same diffusive law. Read `DECISIONS.md` §7l-ii before retuning it.
const CRATER_FEATURE_SHOCK: f64 = 2.0;

/// `stampOneCrater()` (reference HTML lines 3567-3575): a bowl (with an
/// optional central peak for large craters), a raised rim ring, and
/// optional concentric basin ringing for the largest impacts.
///
/// **Three separate `field[i]+=` sites**, not one combined delta — each
/// is its own JS `Float32Array` read-modify-write-round step, and a later
/// conditional reads back the *already-rounded* result of an earlier one
/// (the rim and basin terms both see the bowl term's rounding). `add_rounded`
/// is called once per site to reproduce that, rather than summing all
/// three in `f64` and rounding once — which would occasionally disagree
/// right at the clamp boundary, the same trap `stamp_one_volcano` has.
///
/// `form` says how deep, how high and how worn ([`crater_age::CraterForm`]): by size, below, or by the crater's own age and
/// setting (`CraterParams::own_age`).
///
/// # `tau` in `CraterForm::by_size`: geological degradation, and how it composes with `age`
///
/// `tau` is [`crater_degradation_tau`] for this crater — `None` on the
/// reference path, where every preservation factor is exactly `1.0` and the
/// arithmetic is therefore bit-identical to what it was (multiplying an `f64`
/// by `1.0` is exact, and left-associativity keeps the operand order).
///
/// The two terms **multiply**, and they are not the same quantity:
///
/// - `age` (`CraterParams::age`, 0-1) is an authoring control. It shallows the
///   whole population uniformly, regardless of size, and it is what the user
///   reaches for when they want a worn-looking map. Keeping it as an
///   independent multiplier means it does exactly what it did before, at every
///   setting, under both models.
/// - `tau` is physics, and it is *size-dependent by construction*.
///
/// Folding `age` into `tau` instead — scaling the elapsed time by it, say —
/// was rejected: `age = 0` would then mean "no degradation at all", so a
/// cosmetic-looking slider would silently switch off the physical model, and
/// the parameter's meaning would depend on `crater.physical_model`. A
/// multiplier keeps each term answering exactly one question.
///
/// # `soft_top`: clamp only what the crater touched (the grey-bar fix)
///
/// `false` is the reference's `stampOneCrater`: every cell of the square window
/// (`cx +- 1.3 r`, `cy +- 1.3 r`) is clamped to `[0, 1]`, including the corners
/// and every cell the bowl and rim never reach. That is harmless in the
/// reference, where nothing is above 1 yet. With H2's soft top on (the engine
/// passes `TectonicParams::orogen_relief`, as for the volcano stamps), the
/// volcano stamps keep ground above 1 for `orogen::soft_ceiling` to saturate
/// later, and the reference clamp flattened every such cell in the window to
/// exactly 1.0: a rectangle with a straight wall where the ground outside stayed
/// above 1 (seed 4242, Earth-like, 800 km, the crater at (1513, 972), r = 22;
/// `cartalith-native/docs/evidence/volcano-bar-4242-2026-12-21/README.md`).
///
/// `true` clamps only cells the crater changed (`t < 1.25`, the rim's outer
/// reach) and only at the bottom (0, where the bowl can undershoot); the top is
/// left to `soft_ceiling`, which bounds it smoothly. It must never be passed
/// `true` when nothing saturates the top afterwards (the engine gates it on the
/// orogen switch), or values above 1 would survive generation.
#[allow(clippy::too_many_arguments)]
fn stamp_one_crater(
    gw: usize,
    gh: usize,
    field: &mut [f32],
    impact_field: &mut [f32],
    cx: f64,
    cy: f64,
    rad_cells: f64,
    large: bool,
    basin: bool,
    form: &crater_age::CraterForm,
    soft_top: bool,
    // LC-32 (`WorldParams::seam_fit`): the disc goes on across a planet's date line. `false` cuts it off at the map's edge.
    wrap: bool,
) {
    // `CraterForm::by_size` is the arithmetic that stood here; on the reference path every share is exactly 1.0.
    let &crater_age::CraterForm { depth, rim, bowl_keep, peak_keep, rings_keep, shock_keep } = form;
    let r = rad_cells.max(1.5);
    let y0 = (((cy - r * 1.3) as i64).max(0)) as usize;
    let y1 = (((cy + r * 1.3) as i64).min(gh as i64 - 1)).max(0) as usize;
    for y in y0..=y1 {
        // `at` and `x` as in [`stamp_one_volcano`].
        for at in (cx - r * 1.3) as i64..=(cx + r * 1.3) as i64 {
            let Some(x) = volcano_kinds::column(at, gw, wrap) else { continue };
            let dx = at as f64 - cx;
            let dy = y as f64 - cy;
            let d = js_hypot(dx, dy);
            let t = d / r;
            let i = y * gw + x;
            if t < 1.0 {
                add_rounded(field, i, -depth * bowl_keep * (1.0 - t * t));
                if large && t < 0.18 {
                    add_rounded(field, i, depth * 0.5 * peak_keep * (1.0 - t / 0.18));
                }
            }
            if t > 0.85 && t < 1.25 {
                let rt = 1.0 - (t - 1.05).abs() / 0.2;
                if rt > 0.0 {
                    add_rounded(field, i, rim * rt);
                }
            }
            if basin && t < 1.0 {
                add_rounded(
                    field,
                    i,
                    js_cos(t * std::f64::consts::PI * 3.0) * depth * 0.08 * rings_keep,
                );
            }
            let stored = field[i] as f64;
            if soft_top {
                // The grey-bar fix (see the doc's `soft_top` section): only the
                // cells the bowl or rim reached (`t < 1.25`, the rim term's own
                // bound above), and only the bottom; `soft_ceiling` owns the top.
                if t < 1.25 && stored < 0.0 {
                    field[i] = 0.0;
                }
            } else {
                // The reference's clamp, over the whole square window.
                field[i] = if stored < 0.0 {
                    0.0
                } else if stored > 1.0 {
                    1.0
                } else {
                    field[i]
                };
            }
            // `impact_field` degrades too, but four times slower than the bowl
            // -- the shock record outlives the landform (`CRATER_FEATURE_SHOCK`,
            // `DECISIONS.md` §7l-ii). Owner ruling 3, 2026-09-02, which reverses
            // the "deliberately NOT degraded" note that stood here.
            //
            // **The gate is `tau`, and its real blast radius is smaller than
            // this comment first claimed.** It said damping this field "moves
            // lithology, and through it biomes, carrying capacity, settlement
            // placement, roads and sea routes -- sixteen `cartalith-civ` golden
            // suites", and called that measured. Corrected 2026-09-02:
            // `impact_field` reaches the civ layer nowhere. `grep -rn
            // impact_field crates/cartalith-civ/src/` returns nothing,
            // `build_lithology` takes no impact field, and with the gate
            // deliberately removed `cargo test -p cartalith-civ` passes 27 of 27
            // binaries. The sixteen-suite figure belongs to the crater
            // HEIGHT-field change, where it was real; it was carried across to
            // the wrong field. See `DECISIONS.md` §7l-ii.
            //
            // What the gate genuinely protects: this field is saved
            // (`cartalith-io`) and pinned by `golden_parity_volc_craters`' two
            // reference-extracted `expected_impact` arrays. `tau` is `None`
            // whenever `crater.physical_model` is false, which is what
            // `WorldParams::defaults` is, so `shock_keep` is exactly `1.0` there
            // and those fixtures are bit-identical.
            //
            // The `max` still resolves overlaps in favour of the stronger
            // signature, which is now "fresher or bigger" rather than just
            // "closer to a centre" -- a young crater overprints an ancient one.
            if d < r {
                let vv = ((1.0 - t) * shock_keep).max(impact_field[i] as f64);
                impact_field[i] = vv as f32;
            }
        }
    }
}

/// `stampCraters()` (reference HTML lines 3568-3576): scattered impacts
/// with power-law size classes; large craters (top 1%) additionally
/// reject placements that would overlap an existing large crater, and
/// craters above 200km real radius also get concentric basin ringing.
/// Radius scales as `g^-0.22` — lower gravity, bigger craters for the
/// same impactor (`docs/research/gravity-influence.md`).
/// Terrestrial crater production rate for `D >= 20 km`, craters km⁻² yr⁻¹.
///
/// Grieve & Shoemaker (1994), *The record of past impacts on Earth*, in
/// *Hazards Due to Comets and Asteroids*, pp. 417-462; reproduced in French
/// (1998), *Traces of Catastrophe*. Stated there as **(5.6 ± 2.8) x 10⁻¹⁵**,
/// and the uncertainty is not decorative — it is ±50%.
///
/// **This is the high end of the published estimates**, recorded here so nobody
/// mistakes it for a consensus: Hughes (1981) gives (2.6 ± 0.9) x 10⁻¹⁵ and
/// Hughes (2000) (3.46 ± 0.30) x 10⁻¹⁵, roughly half. Halving this constant is
/// a defensible reading of the literature, not a bug.
pub const CRATER_RATE_D20_PER_KM2_YR: f64 = 5.6e-15;

/// The diameter that rate is quoted for, km.
pub const CRATER_RATE_REF_D_KM: f64 = 20.0;

/// Default **geological** surface exposure age, in millions of years.
///
/// # This is not the civilisation Timeline, and must never be wired to it
///
/// Cartalith carries two clocks that differ by six orders of magnitude and are
/// not convertible:
///
/// - the **civilisation** Timeline (`TIMELINE_SCOPE.md`, the year cursor,
///   `civ_apply_recovery`) runs in years to millennia;
/// - **crater accumulation** runs in 10⁴-10⁹ years.
///
/// A settlement founded 300 years ago and a cratered surface 100 Myr old are
/// not points on one axis. Reading the year cursor here would make a
/// civilisation's rise change the crater count, which is nonsense.
///
/// Distinct again from [`CraterParams::age`](../cartalith_engine), which is a
/// **morphological** 0-1 degradation term controlling how worn each crater
/// looks — not how long the surface has been collecting them.
///
/// 100 Myr is chosen because at the app's own default map (800 km wide,
/// 2048x1311) it yields ~92 craters against the reference's default `count` of
/// 100 — so the physical model lands almost exactly where the hand-tuned
/// default already sat. That is a calibration convenience, not a claim about
/// any particular world's history.
pub const CRATER_SURFACE_AGE_MYR: f64 = 100.0;

/// Smallest crater worth generating, in **cells** of diameter.
///
/// Below roughly two cells a crater cannot be resolved by the heightfield at
/// all, so generating it costs time and changes nothing. This is what keeps a
/// 40 000 km world tractable: at 2048 cells one cell is 19.5 km, so the
/// smallest *resolvable* crater there is ~39 km across, not 1 km — and the
/// `D^-2` law means raising the floor that far removes the overwhelming
/// majority of the population. Physics and performance agree here.
pub const CRATER_MIN_DIAM_CELLS: f64 = 2.0;

/// Upper bound on the generated crater count. A guard, not a model: with the
/// resolution-aware floor below, the physical count stays well under this for
/// every configuration Cartalith exposes. Same motivation as
/// `TERRAIN_DETAIL_MAX_K`'s cap — sane worst-case cost.
pub const CRATER_AUTO_MAX: i32 = 4000;

/// The smallest crater diameter this map can actually resolve, km.
pub fn crater_min_diameter_km(map_width_km: f64, gw: usize) -> f64 {
    let cell_km = if map_width_km > 0.0 && gw > 0 { map_width_km / gw as f64 } else { 800.0 / 2048.0 };
    CRATER_D_MIN_KM.max(CRATER_MIN_DIAM_CELLS * cell_km)
}

/// Expected number of craters on this map: `lambda = R20 * T * A * (20/Dmin)^b * I`.
///
/// Each factor is a separate physical quantity, which is the whole point of the
/// rewrite — the reference conflated all of them into one absolute count:
///
/// - `R20` — production rate for `D >= 20 km` ([`CRATER_RATE_D20_PER_KM2_YR`]);
/// - `T` — geological surface age in years ([`CRATER_SURFACE_AGE_MYR`]);
/// - `A` — real map area in km², so a 5 km region and a 40 000 km world differ
///   by the 64 000 000x they actually differ by;
/// - `(20/Dmin)^b` — the cumulative size-frequency law extrapolated from the
///   20 km reference diameter down to the smallest *resolvable* crater;
/// - `I` — the user slider as an intensity multiplier, `count/100`, so the
///   reference's own default of 100 means "physically calibrated" and 200 means
///   twice that.
pub fn crater_lambda(
    crater_count: i32,
    area_km2: f64,
    d_min_km: f64,
    surface_age_myr: f64,
) -> f64 {
    if crater_count <= 0 || !(area_km2 > 0.0) || !(d_min_km > 0.0) || !(surface_age_myr > 0.0) {
        return 0.0;
    }
    let intensity = crater_count as f64 / 100.0;
    let years = surface_age_myr * 1.0e6;
    let size_factor = js_pow(CRATER_RATE_REF_D_KM / d_min_km, CRATER_SFD_EXPONENT);
    let lambda =
        CRATER_RATE_D20_PER_KM2_YR * years * area_km2 * size_factor * intensity;
    lambda.min(CRATER_AUTO_MAX as f64)
}

/// A Poisson draw with mean `lambda`, from this engine's own `Mulberry32`.
///
/// Impacts are independent events in space and time, so the count on any given
/// map is a random variable rather than a constant — two worlds of the same
/// size and intensity should not contain the identical number of craters.
///
/// Knuth's product method below `KNUTH_MAX`; above it `exp(-lambda)` underflows
/// `f64`, so a normal approximation (`N(lambda, sqrt(lambda))`, Box-Muller off
/// the same stream) takes over. The crossover is far above any lambda
/// `crater_lambda`'s cap can produce, so the approximation is a guard rather
/// than a path the shipped defaults take.
pub fn poisson_sample(rng: &mut Mulberry32, lambda: f64) -> i32 {
    const KNUTH_MAX: f64 = 500.0; // crossover to the normal approximation, see doc above
    if lambda <= 0.0 {
        return 0;
    }
    if lambda < KNUTH_MAX {
        let l = js_exp(-lambda);
        let mut k = 0i32;
        let mut p = 1.0f64;
        loop {
            p *= rng.next_f64();
            if p <= l {
                return k;
            }
            k += 1;
            if k > 100_000 {
                return k; // unreachable in practice; refuses to spin forever
            }
        }
    }
    let u1 = rng.next_f64().max(f64::MIN_POSITIVE);
    let u2 = rng.next_f64();
    let z = (-2.0 * js_log(u1)).sqrt() * js_cos(std::f64::consts::TAU * u2);
    (lambda + z * lambda.sqrt()).round().max(0.0) as i32
}

/// Cumulative size-frequency exponent, `N(>=D) ∝ D^-b`.
///
/// `2.0` is the terrestrial large-crater value (Grieve & Dence 1979).
///
/// **Named rather than inlined because it is being used outside the range its
/// evidence covers, deliberately and on the owner's ruling.** The −2 slope is
/// established for `D >= 20 km`; this engine's population runs down to
/// `D = 1 km`, and Oetting et al. (2025) measure a slope near **2.85** for
/// craters ≤10 m, so the real exponent is not constant with size. A piecewise
/// law would be more faithful, but no source in the supplied research gives a
/// terrestrial exponent for the 1-20 km band, and inventing one would be worse
/// than extrapolating a measured one. Tune here when a source exists.
pub const CRATER_SFD_EXPONENT: f64 = 2.0;

/// Diameter bounds of the generated population, km. Chosen to span the
/// reference's own three radius bands (0.5-200 km radius) so the *visual* size
/// range is preserved while the *distribution* across it changes.
pub const CRATER_D_MIN_KM: f64 = 1.0;
pub const CRATER_D_MAX_KM: f64 = 400.0; // upper bound of the reference's own 0.5-200km radius band, see doc above

/// The hillslope diffusivity [`crater_degradation_tau`]'s half-life anchor was
/// calibrated at — the reference's own `state.erosion.diffuseD`, which is
/// `ErosionPassParams::off().diffuse_d` and `params::defaults()`'
/// `passes.diffuse_d` alike.
///
/// **It is a *reference point*, not a default.** `crater_degradation_tau` takes
/// the live `diffuse_d` and divides by this, so the ratio is exactly `1.0` at
/// the shipped configuration and the anchor is preserved bit for bit; move the
/// slider and craters move with it, linearly. Duplicated here rather than
/// imported because `cartalith-terrain` does not depend on `cartalith-engine`
/// (the dependency runs the other way) — `cartalith_engine`'s
/// `the_crater_anchor_matches_the_shipped_diffusivity` asserts the two agree, so
/// a change to either side fails loudly instead of silently re-calibrating
/// craters.
pub const CRATER_DEGRADATION_DIFFUSE_D_REF: f64 = 0.15;

/// Draw one crater diameter (km) from the truncated power-law size-frequency
/// distribution.
///
/// For a cumulative `N(>=D) ∝ D^-b` truncated to `[d_min, d_max]`, the inverse
/// CDF of a uniform `u` is
///
/// ```text
/// D = d_min * [ 1 - u * (1 - (d_min/d_max)^b) ] ^ (-1/b)
/// ```
///
/// which returns `d_min` at `u = 0` and exactly `d_max` at `u = 1`. This
/// replaces the reference's three flat bands (90% at 0.5-5 km radius, 9% at
/// 5-25, 1% at 25-200), which sampled *uniformly inside* each band and so
/// produced far too many large craters relative to small ones.
pub fn crater_diameter_km(u: f64, d_min: f64, d_max: f64, b: f64) -> f64 {
    if !(d_min > 0.0) || !(d_max > d_min) || !(b > 0.0) {
        return d_min.max(0.0);
    }
    let u = u.clamp(0.0, 1.0);
    let ratio_b = js_pow(d_min / d_max, b);
    let denom = 1.0 - u * (1.0 - ratio_b);
    if denom <= 0.0 {
        return d_max;
    }
    (d_min * js_pow(denom, -1.0 / b)).min(d_max)
}

/// Dimensionless diffusive degradation state of a crater, `tau = kappa·T/D²`.
///
/// # Why two craters of the same age do not look the same age
///
/// Crater topography relaxes **diffusively**: material moves downslope at a
/// rate set by the local curvature, so relief decays as `exp(-t/t_diff)` with a
/// characteristic time
///
/// ```text
/// t_diff  ∝  L² / kappa
/// ```
///
/// The `L²` is the entire finding. At one diffusivity a 100 km crater's
/// timescale is **10 000x** a 1 km crater's, so a single surface of a single
/// age has its small craters erased and its large ones barely touched. That is
/// why Earth's crater record is a *preserved subset* rather than a census —
/// the point `DECISIONS.md` §7l left open when it built crater frequency and
/// size but not degradation.
///
/// It is also why the term this replaces was wrong in kind rather than in
/// calibration: `stamp_one_crater`'s `depth * (1 - age*0.8)` is linear in a
/// unitless age and carries no length at all, so a 1 km and a 100 km crater of
/// the same age came out equally fresh.
///
/// # `kappa` is the erosion diffusivity — **moving an erosion slider changes
/// how craters look**
///
/// Owner ruling 2, 2026-09-02: read the real diffusivity rather than keep a
/// private anchor. `hillslope_diffuse` (`cartalith-erosion`, `DECISIONS.md`
/// §7m) is the *same physics at a different scale*, so a world cannot coherently
/// hold two unrelated `kappa`s. `diffuse_d` is therefore an input here, and the
/// coupling runs one way: **turn `Diffusivity D` up and craters relax further at
/// the same surface age.** That is the intended consequence, not a leak — it is
/// called out here, in [`stamp_craters`], and in the parameter's own GUI label,
/// because a coupling nobody can see is worse than no coupling.
///
/// It reads the **raw** `diffuse_d`, not `hillslope_extent_scale`'s corrected
/// value. That correction exists to make a one-cell Laplacian mean the same
/// physical diffusion at any cell size (§7m); it is a discretisation fix for the
/// kernel, not a different `kappa`. This function already works in kilometres
/// and megayears, so it wants the physical quantity, which is the raw one.
/// It also reads it whether or not the hillslope *pass* is enabled: a
/// diffusivity is a property of the landscape, not of which buttons the user
/// pressed, and gating it would freeze craters whenever the pass was off.
///
/// ## The calibration is preserved exactly, and asserted
///
/// **No diffusivity is claimed as measured, and none was taken from a source.**
/// The scale is still pinned the way §7l pinned crater density — one free
/// constant chosen so the default lands where the hand-tuned default already
/// sat:
///
/// > at the default [`CRATER_DEGRADATION_DIFFUSE_D_REF`], a crater of
/// > [`CRATER_D_MIN_KM`], the smallest in the generated population, loses
/// > **half** its relief in one [`CRATER_SURFACE_AGE_MYR`].
///
/// which gives `tau = ln2 · (d/d_ref) · (T/T_ref) · (D_ref/D)²`. At the default
/// `d` the middle factor is exactly `1.0`, so this is **bit-identical** to the
/// private anchor it replaces — `the_default_diffusivity_reproduces_the_old_anchor`
/// asserts that, and `the_anchor_is_a_half_life_for_the_smallest_crater` still
/// asserts the half-life it encodes. Everything else — how a 3 km crater
/// compares to a 30 km one, how 400 Myr compares to 100 — follows from the `L²`
/// law alone.
///
/// The implied `kappa = ln2·D_ref²/T_ref` at that `d` is about **7e-3 m² yr⁻¹**,
/// which does land inside the order of magnitude usually quoted for terrestrial
/// hillslope diffusion (10⁻³-10⁻² m² yr⁻¹). Recorded as an order-of-magnitude
/// sanity check and nothing more: it was chosen for the look, not fitted, and
/// unlike §7l's citations that range has *not* been verified against a paper in
/// this repository. Do not quote this function as a measurement.
///
/// # Three clocks, still three
///
/// `surface_age_myr` here is the **geological** one — the same
/// [`CRATER_SURFACE_AGE_MYR`] that sets how many craters accumulated, now also
/// setting how long they have had to relax. That is the physically right
/// coupling: one exposure age governs both. It is *not* the civilisation
/// Timeline, and it is not the morphological `CraterParams::age`, which stays a
/// separate multiplier — see `stamp_one_crater`.
pub fn crater_degradation_tau(diam_km: f64, surface_age_myr: f64, diffuse_d: f64) -> f64 {
    if !(diam_km > 0.0) || !(surface_age_myr > 0.0) || !(diffuse_d > 0.0) {
        // A pristine surface (T = 0) degrades nothing, a crater with no
        // diameter has nothing to degrade, and a zero diffusivity transports no
        // material. All three are tau = 0, i.e. fully preserved -- NOT
        // "degradation off", which is `None` at the call site.
        return 0.0;
    }
    let ratio = CRATER_D_MIN_KM / diam_km;
    // `diffuse_d / d_ref` is written FIRST and is exactly 1.0 at the default, so
    // multiplying LN_2 by it is exact and the remaining operand order is
    // untouched -- that is what makes the default bit-identical to the private
    // anchor this replaces. Do not reorder these factors.
    std::f64::consts::LN_2
        * (diffuse_d / CRATER_DEGRADATION_DIFFUSE_D_REF)
        * (surface_age_myr / CRATER_SURFACE_AGE_MYR)
        * ratio
        * ratio
}

/// The realised crater count for this map: a Poisson draw about
/// [`crater_lambda`].
///
/// Draws on its own RNG stream, seeded distinctly from the stamper's, so the
/// count and the placement sequence are independent.
pub fn auto_crater_count(
    seed: u32,
    crater_count: i32,
    area_km2: f64,
    d_min_km: f64,
    surface_age_myr: f64,
) -> i32 {
    let lambda = crater_lambda(crater_count, area_km2, d_min_km, surface_age_myr);
    if lambda <= 0.0 {
        return 0;
    }
    let mut rng = Mulberry32::new(seed ^ 0x9E37_79B1);
    poisson_sample(&mut rng, lambda).min(CRATER_AUTO_MAX)
}

/// Stamp `crater_count` craters into `field`.
///
/// `physical` selects the size-frequency law:
///
/// - `false` — the reference's own three flat bands (90% at 0.5-5 km radius,
///   9% at 5-25, 1% at 25-200), sampled uniformly *within* each band. Kept
///   byte-identical so the import/inversion path and any A/B comparison still
///   have the original available.
/// - `true` — a truncated `D^-b` cumulative size-frequency law over
///   `[d_min_km, CRATER_D_MAX_KM]`. **This changes generated terrain and is the
///   shipped default**, on the owner's 2026-09-02 ruling; see `DECISIONS.md`
///   §7l. The band scheme produced far too many large craters relative to
///   small ones, because uniform-within-band ignores that crater frequency
///   rises as roughly the inverse square of diameter.
///
/// The `large`/`basin` morphology thresholds are keyed off the drawn radius in
/// both modes, so a crater of a given size looks the same either way — only how
/// often each size is drawn changes.
///
/// `physical` also selects **degradation** ([`crater_degradation_tau`]): under
/// the physical model each crater relaxes for `surface_age_myr` at a rate set
/// by its own diameter and by `diffuse_d`, so the small ones are worn away while
/// the large ones stay sharp — and the shock record in `impact_field` fades with
/// them, four times more slowly ([`CRATER_FEATURE_SHOCK`]). Both
/// `surface_age_myr` and `diffuse_d` are inert when `physical` is `false` — the
/// reference has no such term, and the reference path stays byte-identical.
///
/// `diffuse_d` is the **erosion** diffusivity (`ErosionPassParams::diffuse_d`,
/// `DECISIONS.md` §7m), read raw. One world, one `kappa`: raising it relaxes
/// craters further at the same surface age. Owner ruling 2, 2026-09-02.
///
/// `soft_top` is passed to every [`stamp_one_crater`]; see that function's
/// `soft_top` section (the grey-bar fix, owner 2026-12-21; default behaviour by
/// the owner's ruling, no switch). `false` is the reference's square-window
/// clamp, byte for byte.
#[allow(clippy::too_many_arguments)]
pub fn stamp_craters(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    g: f64,
    crater_count: i32,
    crater_age: f64,
    physical: bool,
    d_min_km: f64,
    surface_age_myr: f64,
    diffuse_d: f64,
    soft_top: bool,
    field: &mut [f32],
    impact_field: &mut [f32],
) {
    stamp_craters_on(
        gw, gh, seed, map_width_km, g, crater_count, crater_age, physical, d_min_km, surface_age_myr, diffuse_d, soft_top, None,
        field, impact_field, false,
    );
}

/// One crater as [`place_craters`] put it: where, how wide, which features its size gives it, and its age as a share of the
/// surface's (`age_draw`, 0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedCrater {
    pub cx: f64,
    pub cy: f64,
    /// Radius in cells as drawn: gravity-scaled and clamped ([`clamp_feature_radius_cells`]).
    pub rad_cells: f64,
    /// Wide enough for a central peak.
    pub large: bool,
    /// Wide enough for basin rings.
    pub basin: bool,
    pub age_draw: f64,
}

/// Where the craters fall: every draw of the crater stream (`seed ^ 0x27d4eb2f`), in the reference's order, and nothing stamped.
/// Apart from the stamp so that a test or a measurement can name each crater; [`stamp_craters_on`] draws exactly these. The
/// arguments are [`stamp_craters`]'.
#[allow(clippy::too_many_arguments)] // `stamp_craters`' own scalars
pub fn place_craters(gw: usize, gh: usize, seed: u32, map_width_km: f64, g: f64, crater_count: i32, physical: bool, d_min_km: f64) -> Vec<PlacedCrater> {
    let mut out = Vec::new();
    if crater_count <= 0 {
        return out;
    }
    let mut rng = Mulberry32::new(seed ^ 0x27d4eb2f);
    let cell_km = map_width_km / gw as f64;
    let mut big: Vec<(f64, f64, f64)> = Vec::new();
    let mut placed = 0;
    let mut guard = 0;
    while placed < crater_count && guard < crater_count * 40 {
        guard += 1;
        let cx = (rng.next_f64() * gw as f64).floor();
        let cy = (rng.next_f64() * gh as f64).floor();
        let r = rng.next_f64();
        let rad_km;
        let mut large = false;
        let mut basin = false;
        if physical {
            // One draw, one diameter: the power law spans the whole range, so
            // there are no bands to pick between. `r` is that draw -- the RNG
            // is consumed once per crater here versus twice in the band path,
            // which is itself a reason the two sequences diverge.
            let d = crater_diameter_km(r, d_min_km, CRATER_D_MAX_KM, CRATER_SFD_EXPONENT);
            rad_km = d * 0.5;
            // Same morphology thresholds the bands implied, now keyed off the
            // drawn size rather than off which band was chosen.
            if rad_km >= 25.0 {
                large = true;
            }
            if rad_km > 200.0 {
                basin = true;
            }
        } else if r < 0.90 {
            rad_km = 0.5 + rng.next_f64() * 4.5;
        } else if r < 0.99 {
            rad_km = 5.0 + rng.next_f64() * 20.0;
        } else {
            rad_km = 25.0 + rng.next_f64() * 175.0;
            large = true;
            if rad_km > 200.0 {
                basin = true;
            }
        }
        let rad_cells = clamp_feature_radius_cells(rad_km * js_pow(g, -0.22) / cell_km, gw, gh);
        if large {
            let overlaps = big
                .iter()
                .any(|&(bx, by, br)| js_hypot(bx - cx, by - cy) < (br + rad_cells) * 0.8);
            if overlaps {
                continue;
            }
            big.push((cx, cy, rad_cells));
        }
        out.push(PlacedCrater { cx, cy, rad_cells, large, basin, age_draw: rng.next_f64() });
        placed += 1;
    }
    out
}

/// [`stamp_craters`] with each crater worn by its own age and by the ground it struck, when `ground` is given
/// (`CraterParams::own_age`, R1.5 C-6b): its age is its existing draw times `surface_age_myr`, its depth the measured size
/// law's in metres, and `crater_age` sets the wear speed ([`crater_age`]). `None`, or `physical` off, is
/// [`stamp_craters`] bit for bit. Position, size, count and the number of draws are the same either way, so the switch moves no
/// crater.
/// `wrap` (LC-32, `WorldParams::seam_fit`): a crater at a planet's date line is whole, its far part on the other side of the
/// map; `false` cuts it off at the edge.
#[allow(clippy::too_many_arguments)] // `stamp_craters`' own list and one more
pub fn stamp_craters_on(
    gw: usize,
    gh: usize,
    seed: u32,
    map_width_km: f64,
    g: f64,
    crater_count: i32,
    crater_age: f64,
    physical: bool,
    d_min_km: f64,
    surface_age_myr: f64,
    diffuse_d: f64,
    soft_top: bool,
    ground: Option<&crater_age::CraterGround>,
    field: &mut [f32],
    impact_field: &mut [f32],
    wrap: bool,
) {
    for c in place_craters(gw, gh, seed, map_width_km, g, crater_count, physical, d_min_km) {
        // Degrade the crater that is actually *drawn*: `rad_cells` is the
        // gravity-scaled radius after `clamp_feature_radius_cells`, so this is
        // that feature's real diameter.
        let diam_km = c.rad_cells * (map_width_km / gw as f64) * 2.0;
        let form = match ground.filter(|_| physical) {
            Some(on) => {
                // The belt where the crater's centre lies, as the calibration sheet read it.
                let belt = on.belt.map_or(0.0, |b| b[c.cy as usize * gw + c.cx as usize] as f64);
                let k = crater_age::kept(diam_km, c.age_draw * surface_age_myr, belt, crater_age, diffuse_d);
                crater_age::CraterForm::by_own_age(diam_km, k, on.m_per_unit)
            }
            None => {
                let tau = physical.then(|| crater_degradation_tau(diam_km, surface_age_myr, diffuse_d));
                crater_age::CraterForm::by_size(c.rad_cells, c.age_draw * crater_age, tau)
            }
        };
        stamp_one_crater(gw, gh, field, impact_field, c.cx, c.cy, c.rad_cells, c.large, c.basin, &form, soft_top, wrap);
    }
}

/* ===================== T1: boundary polyline graph (docs/research/tectonic-feature-graph.md) =====================
   Turns the per-cell boundary mask into vector polylines so T2+3 (`build_orogeny_field`) can grow
   features ALONG each margin (arc-length parameterised, per-segment type), instead of the blurred
   stress blob. Pure + testable, no RNG and no floating-point-precision concerns (the thinning/tracing
   stage is pure integer/topology; only `poly_meta`'s arc-length and turning-angle use floats, and
   both are ordinary `Math.hypot`/`Math.atan2` calls this port already handles the same way elsewhere).
   World-wrap is deliberately ignored here too (reference HTML's own comment: "a margin crossing the
   x-seam splits in two — a documented refinement for later"), matching upstream. */

/// `thinMask()` (reference HTML lines 2888-2909): Zhang-Suen thinning —
/// reduces a (possibly 2-cell-thick) boundary mask to a 1-pixel skeleton.
/// Two half-steps per pass (even step removes north/east-facing boundary
/// pixels, odd removes south/west-facing), repeated until a full pass
/// deletes nothing. Each half-step reads the mask as it stood BEFORE that
/// half-step's own deletions — `del` is collected during the scan and
/// applied only after it completes, matching JS exactly; deleting
/// in-place while scanning would remove extra pixels a real Zhang-Suen
/// pass wouldn't.
pub fn thin_mask(mask: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut a: Vec<u8> = mask.to_vec();
    let g = |a: &[u8], x: i64, y: i64| -> u8 {
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            0
        } else {
            a[y as usize * w + x as usize]
        }
    };
    let mut changed = true;
    while changed {
        changed = false;
        for step in 0..2 {
            let mut del = Vec::new();
            for y in 0..h {
                for x in 0..w {
                    let idx = y * w + x;
                    if a[idx] == 0 {
                        continue;
                    }
                    let (xi, yi) = (x as i64, y as i64);
                    let p2 = g(&a, xi, yi - 1);
                    let p3 = g(&a, xi + 1, yi - 1);
                    let p4 = g(&a, xi + 1, yi);
                    let p5 = g(&a, xi + 1, yi + 1);
                    let p6 = g(&a, xi, yi + 1);
                    let p7 = g(&a, xi - 1, yi + 1);
                    let p8 = g(&a, xi - 1, yi);
                    let p9 = g(&a, xi - 1, yi - 1);
                    let b = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&b) {
                        continue;
                    }
                    let seq = [p2, p3, p4, p5, p6, p7, p8, p9];
                    let mut a_count = 0;
                    for k in 0..8 {
                        if seq[k] == 0 && seq[(k + 1) % 8] == 1 {
                            a_count += 1;
                        }
                    }
                    if a_count != 1 {
                        continue;
                    }
                    if step == 0 {
                        if p2 * p4 * p6 != 0 || p4 * p6 * p8 != 0 {
                            continue;
                        }
                    } else if p2 * p4 * p8 != 0 || p2 * p6 * p8 != 0 {
                        continue;
                    }
                    del.push(idx);
                }
            }
            if !del.is_empty() {
                changed = true;
                for i in del {
                    a[i] = 0;
                }
            }
        }
    }
    a
}

/// One 8-connected neighbor offset ring, in the exact order the reference
/// HTML's own `N8` array lists them — iteration order is behaviorally
/// significant here (which neighbor `nbrs()` returns *first*, and thus
/// which direction a walk sets off in when a node has more than one
/// unvisited neighbor), not just a style choice.
const N8: [(i64, i64); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

/// In-bounds, mask-set 8-neighbors of `(x, y)`, in [`N8`]'s order.
fn nbrs(a: &[u8], w: usize, h: usize, x: usize, y: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for &(dx, dy) in &N8 {
        let nx = x as i64 + dx;
        let ny = y as i64 + dy;
        if nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h && a[ny as usize * w + nx as usize] != 0 {
            out.push((nx as usize, ny as usize));
        }
    }
    out
}

/// One traced boundary-mask polyline: its grid-cell points plus
/// `_polyMeta()`'s arc-length/curvature/closed-loop metadata. `kind`
/// (one of the `btype` constants) starts at `btype::NONE` — `trace_boundaries`
/// itself only knows geometry; `tag_boundary_types` (`currentBoundaryGraph`'s
/// own per-polyline dominant-boundary-type majority vote) fills it in,
/// matching the JS split between untyped `traceBoundaries` and typed
/// `currentBoundaryGraph`.
#[derive(Debug, Clone, PartialEq)]
pub struct BoundaryPolyline {
    pub pts: Vec<(usize, usize)>,
    pub length: f64,
    pub closed: bool,
    pub curvature: f64,
    pub kind: u8,
}

/// `traceBoundaries()`'s own return value: every traced polyline plus the
/// junction list (`deg >= 3` cells only — degree-1 endpoints chain-walk
/// terminates on too, but JS's own `nodes` array doesn't include them).
pub struct BoundaryGraph {
    pub polylines: Vec<BoundaryPolyline>,
    pub nodes: Vec<(usize, usize)>,
}

/// `_polyMeta()` (reference HTML lines 2910-2920; unchanged in v2.71 at
/// 3765-3776): arc length (sum of per-segment `Math.hypot`), total absolute
/// turning angle normalized by length (`curvature`), and whether the point
/// list closes back on itself.
///
/// `js_hypot`/`js_atan2`, not `f64::hypot`/`f64::atan2`, since the
/// multi-ridge port (2026-12-13): the v2.71 tracer goldens compare these
/// numbers exactly and V8's algorithms are the reference's
/// (`JS_SEMANTICS_AUDIT.md`). Nothing in generation reads `length` or
/// `curvature` (only `pts` and `kind` reach `build_orogeny_field`), so the
/// change moves no generated byte; it must never be given a reader that
/// assumes std's rounding.
fn poly_meta(pts: Vec<(usize, usize)>) -> BoundaryPolyline {
    let mut length = 0.0;
    for i in 1..pts.len() {
        let dx = pts[i].0 as f64 - pts[i - 1].0 as f64;
        let dy = pts[i].1 as f64 - pts[i - 1].1 as f64;
        length += js_hypot(dx, dy);
    }
    let mut turn = 0.0;
    for i in 1..pts.len().saturating_sub(1) {
        let a1 = js_atan2(pts[i].1 as f64 - pts[i - 1].1 as f64, pts[i].0 as f64 - pts[i - 1].0 as f64);
        let a2 = js_atan2(pts[i + 1].1 as f64 - pts[i].1 as f64, pts[i + 1].0 as f64 - pts[i].0 as f64);
        let mut d = a2 - a1;
        while d > std::f64::consts::PI {
            d -= 2.0 * std::f64::consts::PI;
        }
        while d < -std::f64::consts::PI {
            d += 2.0 * std::f64::consts::PI;
        }
        turn += d.abs();
    }
    let n = pts.len();
    let closed = n > 3 && pts[0] == pts[n - 1];
    let curvature = if length > 0.0 { turn / length } else { 0.0 };
    BoundaryPolyline { pts, length, closed, curvature, kind: btype::NONE }
}

/// The largest |dx| or |dy| between two cells: 1 means 8-adjacent (or the
/// same cell), more means apart. The v2.35 walk's "leaves the group" test.
fn chebyshev(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0).max(a.1.abs_diff(b.1))
}

/// Walks one chain starting at node/endpoint `(sx,sy)`, having just
/// stepped to `(fx,fy)` — advances along degree-2 cells until hitting
/// another node/endpoint, a dead end, or closing back on `(sx,sy)`.
/// Marks every cell it steps onto (never the start `(sx,sy)` itself) as
/// `visited`.
///
/// `crossing` selects the v2.35 walk (`RC_ENGINE_CHANGES.md` §6b.1,
/// reference v2.71 lines 3812-3826): under the crossing-number degree an
/// interior cell can carry four neighbours in two groups, so the step
/// prefers a neighbour **not 8-adjacent to the previous cell** (it leaves the
/// group it arrived from; otherwise it ping-pongs inside one group),
/// orthogonal first among those (a stable sort by Manhattan distance, as
/// V8's stable `Array.prototype.sort`); it **claims** every other candidate
/// 8-adjacent to the one it takes (left unvisited, such a cell seeds the
/// loop pass and retraces the chain: v2.35 shipped that, 2.86 points per
/// skeleton cell); and it stops after `cap` steps, `2*(W+H)` (v2.35's
/// `W*H` cap spun one walk to 524 290 points, 94 s of stamping on a 1024
/// world). `crossing == false` is the v2.10 walk, untouched: first
/// neighbour in [`N8`] order, no claim, no cap. Must never mix the two:
/// the v2.10 walk on a crossing-number degree can loop forever.
#[allow(clippy::too_many_arguments)]
fn walk(
    a: &[u8],
    deg: &[u8],
    visited: &mut [u8],
    w: usize,
    h: usize,
    sx: usize,
    sy: usize,
    fx: usize,
    fy: usize,
    crossing: bool,
) -> Vec<(usize, usize)> {
    let cap = 2 * (w + h);
    let mut pts = vec![(sx, sy)];
    let (mut px, mut py) = (sx, sy);
    let (mut cx, mut cy) = (fx, fy);
    let mut n = 0usize;
    loop {
        pts.push((cx, cy));
        visited[cy * w + cx] = 1;
        if deg[cy * w + cx] != 2 {
            break;
        }
        let mut ns: Vec<(usize, usize)> = nbrs(a, w, h, cx, cy).into_iter().filter(|&q| q != (px, py)).collect();
        if ns.is_empty() {
            break;
        }
        if crossing {
            let fwd: Vec<(usize, usize)> = ns.iter().copied().filter(|&q| chebyshev(q, (px, py)) > 1).collect();
            if !fwd.is_empty() {
                ns = fwd;
            }
            ns.sort_by_key(|&q| q.0.abs_diff(cx) + q.1.abs_diff(cy));
            for q in 1..ns.len() {
                if chebyshev(ns[q], ns[0]) <= 1 {
                    visited[ns[q].1 * w + ns[q].0] = 1;
                }
            }
        }
        let (nx, ny) = ns[0];
        px = cx;
        py = cy;
        cx = nx;
        cy = ny;
        if (cx, cy) == (sx, sy) {
            pts.push((cx, cy));
            break;
        }
        if crossing {
            n += 1;
            if n > cap {
                break;
            }
        }
    }
    pts
}

/// The branch count `traceBoundaries` gives a skeleton cell.
///
/// `crossing == true` (v2.35, reference v2.71 lines 3790-3797): the
/// **crossing number**, the count of `0→1` transitions around the 8-ring in
/// `thin_mask`'s own p2..p9 order, i.e. the number of distinct neighbour
/// groups — endpoint 1, interior 2, junction 3+. A cell with neighbours but
/// no transition (all eight set) is interior, 2, not a branch point; an
/// isolated cell is 0. `crossing == false` (v2.10): the raw 8-neighbour
/// count, which calls every cell of an ordinary diagonal staircase a
/// junction (ring `[0,0,0,1,1,0,1,1]`: count 4, crossing number 2; measured
/// at 512 px / 14 plates, 1040 "junctions" against 23 for the crossing
/// number and ~24 for a planar 14-plate graph, `RC_ENGINE_CHANGES.md` §6b.1).
fn branch_count(a: &[u8], w: usize, h: usize, x: usize, y: usize, crossing: bool) -> u8 {
    if !crossing {
        return nbrs(a, w, h, x, y).len() as u8;
    }
    let at = |dx: i64, dy: i64| -> u8 {
        let (nx, ny) = (x as i64 + dx, y as i64 + dy);
        u8::from(nx >= 0 && ny >= 0 && (nx as usize) < w && (ny as usize) < h && a[ny as usize * w + nx as usize] != 0)
    };
    let r = [at(0, -1), at(1, -1), at(1, 0), at(1, 1), at(0, 1), at(-1, 1), at(-1, 0), at(-1, -1)];
    let b: u8 = r.iter().sum();
    let cross = (0..8).filter(|&k| r[k] == 0 && r[(k + 1) % 8] == 1).count() as u8;
    if b == 0 {
        0
    } else if cross == 0 {
        2
    } else {
        cross
    }
}

/// `traceBoundaries()`: thins `boundary_mask` to a 1-px skeleton, then
/// traces it into polylines — chains run between nodes (branch count != 2:
/// endpoints 1, junctions 3+), pure loops (no node) traced separately.
///
/// `crossing_number` picks the reference version, and is
/// `TectonicParams::boundary_crossing_number` at the engine's call site (a
/// §7p switch: on for new worlds, off on the parity path and for saves
/// without the key):
/// - `true`: v2.35 (reference v2.71 lines 3786-3836) — the crossing-number
///   branch count and its walk ([`branch_count`], [`walk`]) — **less one
///   defect**: when the loop pass meets an open chain (its walk ends on a
///   node), it walks back from the start as well and joins the halves, where
///   v2.71 walks one way and then re-walks the same path from every cell it
///   left behind (see the comment there). `golden_parity_orogeny_v236.rs`
///   pins this against v2.71's own source with that one line patched.
/// - `false`: v2.10 (reference v2.10 lines 2921-2952) — the raw neighbour
///   count, which cuts every staircase into one-cell chains.
///
/// **A direct node-to-node edge is walked from both ends** in both versions
/// (the reference's behaviour, not a bug this port introduces): `walk()`
/// never marks its *starting* cell visited, only cells it steps onto — so a
/// one-cell edge between two nodes gets recorded twice, once per endpoint.
/// Ported as-is; deduplicating would be a behavioral improvement over JS,
/// which `cartalith-porting-discipline` reserves for a deliberately logged
/// decision, not a silent "fix" made while porting.
pub fn trace_boundaries(mask: &[u8], w: usize, h: usize, crossing_number: bool) -> BoundaryGraph {
    let a = thin_mask(mask, w, h);

    let mut deg = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            if a[y * w + x] != 0 {
                deg[y * w + x] = branch_count(&a, w, h, x, y, crossing_number);
            }
        }
    }

    let mut nodes = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if a[y * w + x] != 0 && deg[y * w + x] >= 3 {
                nodes.push((x, y));
            }
        }
    }

    let mut visited = vec![0u8; w * h];
    let mut polylines = Vec::new();

    for y in 0..h {
        for x in 0..w {
            if a[y * w + x] == 0 || deg[y * w + x] == 2 {
                continue;
            }
            for (nx, ny) in nbrs(&a, w, h, x, y) {
                if visited[ny * w + nx] != 0 {
                    continue;
                }
                let pts = walk(&a, &deg, &mut visited, w, h, x, y, nx, ny, crossing_number);
                if pts.len() >= 2 {
                    polylines.push(poly_meta(pts));
                }
            }
        }
    }

    for y in 0..h {
        for x in 0..w {
            if a[y * w + x] == 0 || deg[y * w + x] != 2 || visited[y * w + x] != 0 {
                continue;
            }
            visited[y * w + x] = 1;
            let ns = nbrs(&a, w, h, x, y);
            let Some(&(fx, fy)) = ns.first() else {
                continue;
            };
            let mut pts = walk(&a, &deg, &mut visited, w, h, x, y, fx, fy, crossing_number);
            // A deliberate divergence from v2.71 (§7p, 2026-12-13): with the
            // crossing number, a walk from this pass that ends on a node did
            // not find a pure loop but an open chain from its middle, and it
            // must be walked the other way too. Cause: the walk that steps
            // onto a junction claims the cells beside it, which are the first
            // cells of the junction's other branches, so the node pass skips
            // those branches; v2.71 then walks each from the scan's first cell
            // in one direction only, leaving the cells behind it unvisited, so
            // every next cell starts another walk over the same path. Measured
            // on the 800 km Earth-like world, seed 12345: 666 such polylines,
            // 116 866 points (11.0 per skeleton cell, one cell walked 478
            // times) beside the node pass's 44; each re-votes its ocean side
            // and mean stress over a sub-span, and the |max| combine keeps the
            // strongest. Walking back from the start too gives 49 polylines,
            // 0.95 points per skeleton cell, at most 4 walks over a cell, and
            // the same cells stamped less 47 of 10 658. The node pass, the
            // pure loops and every walk step stay v2.71's own.
            if crossing_number && pts.last().is_some_and(|&(ex, ey)| deg[ey * w + ex] != 2) {
                let first = ns[0];
                let back = ns.iter().copied().find(|&q| visited[q.1 * w + q.0] == 0 && chebyshev(q, first) > 1);
                if let Some((bx, by)) = back {
                    let mut joined = walk(&a, &deg, &mut visited, w, h, x, y, bx, by, true);
                    joined.reverse();
                    joined.extend_from_slice(&pts[1..]);
                    pts = joined;
                }
            }
            if pts.len() >= 2 {
                polylines.push(poly_meta(pts));
            }
        }
    }

    BoundaryGraph { polylines, nodes }
}

/// `currentBoundaryGraph()`'s own per-polyline tagging step (reference
/// HTML lines 2954-2964, minus the `_boundaryGraph` cache — a perf-only
/// detail with no effect on output values, the same reasoning
/// `compute_warp`'s own doc comment gives for not reproducing JS's
/// analogous memoization). For each polyline, counts each `btype` value
/// among its points and sets `.kind` to the most frequent one —
/// `btype::NONE` (0) is excluded from the vote (a polyline touching no
/// classified boundary cell falls back to `NONE` via `kind`'s own
/// `poly_meta` default, not through this function picking it).
pub fn tag_boundary_types(graph: &mut BoundaryGraph, boundary_type: &[u8], gw: usize) {
    for pl in &mut graph.polylines {
        let mut counts = [0i32; 6];
        for &(x, y) in &pl.pts {
            counts[boundary_type[y * gw + x] as usize] += 1;
        }
        let mut best = -1;
        let mut bk = 0u8;
        for (k, &count) in counts.iter().enumerate().skip(1) {
            if count > best {
                best = count;
                bk = k as u8;
            }
        }
        pl.kind = bk;
    }
}

/// A Gaussian bump: `G(u,c,s) = exp(-(u-c)^2/s^2)` (reference HTML line
/// 3032's own inline arrow function).
fn orogeny_g(u: f64, c: f64, s: f64) -> f64 {
    js_exp(-((u - c) * (u - c)) / (s * s))
}

/// Per-boundary-type search radius (reference HTML line 2991's `RADS`
/// map) — `None` for `btype::NONE` or any other value, meaning "this
/// polyline contributes no orogeny stamp" (`build_orogeny_field`'s own
/// skip condition).
fn orogeny_radius(kind: u8, blur_r: f64) -> Option<f64> {
    match kind {
        btype::COLLISION => Some(blur_r * 3.3),
        btype::SUBDUCTION_OC => Some(blur_r * 2.3),
        btype::ARC_OO => Some(blur_r * 3.05),
        btype::RIFT => Some(blur_r * 1.85),
        btype::TRANSFORM => Some(blur_r * 2.0),
        _ => None,
    }
}

/// Tuning knobs `buildOrogenyField()`'s own `opts` bag takes (reference
/// HTML lines 2982-2990). `block_w`/`jitter` (JS: `opts.blockW`/
/// `opts.jitter`) aren't exposed here — this port's one call site
/// (`cartalith-engine`) never overrides either, matching JS's own only
/// caller, so their JS defaults (`0.55`, `0.5`) are hardcoded constants
/// inside `build_orogeny_field` instead of unused knobs threaded through
/// a struct nothing varies (same reasoning `WeatherParams` gives for
/// omitting `radius_rel`).
pub struct OrogenyParams<'a> {
    pub blur_r: f64,
    pub seed: i32,
    pub shear: Option<&'a [f32]>,
    pub fold_k: f64,
    pub trench_k: f64,
    pub fault_block_k: f64,
}

/// `buildOrogenyField()` (reference HTML lines 2965-3071, "T2+T3: tectonic
/// feature kernels") — per-boundary-type uplift/depression profiles
/// stamped along margin polylines, replacing the blurred convergent-stress
/// blob with linear, asymmetric, type-specific landforms: collision
/// (multi-ridge fold + orogenic plateau + foreland-basin depression),
/// subduction/arc (trench + volcanic arc, arc's narrower + has a backarc
/// basin), rift (axial graben + uplifted shoulders, optionally repeated
/// Basin-and-Range fault blocks when `fault_block_k > 0`), and transform
/// (shear-driven linear fault valley + en-echelon pressure ridge/
/// releasing-bend pair, offset by signed shear).
///
/// For each polyline: mean `|stress|`/`|shear|`/signed-shear along its
/// points (skipped entirely if both are negligible), a majority vote for
/// which geometric side is oceanic (sampled ±3 cells along the local
/// normal at up to 16 points), then a signed-distance-field scan
/// (per-segment bounding-box windows, nearest-segment `t`-projection) that
/// finds every cell within that type's search radius. Each found cell's
/// signed distance is wiggled by an `fbm` crest jitter and its overall
/// vigor modulated by a second `fbm` along-strike factor before the
/// per-type profile is evaluated and combined into `U` by `|max|` across
/// overlapping margins (so a junction of two features doesn't double-stack).
///
/// Pure. `polylines` must already be typed (`tag_boundary_types`).
pub fn build_orogeny_field(polylines: &[BoundaryPolyline], stress: &[f32], crust: &[f32], w: usize, h: usize, p: &OrogenyParams) -> Vec<f32> {
    let blur_r = (if p.blur_r == 0.0 { 18.0 } else { p.blur_r }).max(4.0);
    let seed = p.seed;
    let s1 = blur_r * 0.42;
    let d1 = blur_r * 1.0;
    let s2 = blur_r * 0.30;
    let block_w = 0.55 * blur_r;
    let jit = 0.5;

    let n = w * h;
    let mut u = vec![0f32; n];
    // JS: `new Float32Array(W*H)` -- every store narrows to f32, so a
    // later read is the f32-rounded value widened back to f64, not the
    // full-precision f64 that produced it. Keeping these as f64 (a first
    // pass here did) drops that per-cell rounding step JS always takes.
    let mut dist = vec![0f32; n];
    let mut side = vec![0f32; n];
    let mut mark = vec![-1i32; n];
    let mut pid = -1i32;

    for pl in polylines {
        let Some(rad) = orogeny_radius(pl.kind, blur_r) else {
            continue;
        };
        if pl.pts.len() < 2 {
            continue;
        }
        pid += 1;

        let mut amp = 0f64;
        let mut sh_amp = 0f64;
        let mut sh_sig = 0f64;
        for &(x, y) in &pl.pts {
            let i0 = y * w + x;
            amp += (stress[i0] as f64).abs();
            if let Some(shear) = p.shear {
                sh_amp += (shear[i0] as f64).abs();
                sh_sig += shear[i0] as f64;
            }
        }
        let len = pl.pts.len() as f64;
        amp /= len;
        sh_amp /= len;
        sh_sig /= len;
        if amp < 1e-4 && sh_amp < 1e-4 {
            continue;
        }

        // Which geometric side is oceanic? Majority vote over `crust`
        // (<0 = oceanic) sampled +-3 cells along the local normal, at up
        // to 16 points spaced along the polyline. Ties (O-O, C-C) -> -1.
        let q = &pl.pts;
        let step = (q.len() / 16).max(1);
        let mut vote = 0i32;
        let mut k = 1usize;
        while k + 1 < q.len() {
            let (kx1, ky1) = q[k + 1];
            let (kxm1, kym1) = q[k - 1];
            let mut tx = kx1 as f64 - kxm1 as f64;
            let mut ty = ky1 as f64 - kym1 as f64;
            let tl = js_hypot(tx, ty);
            let tl = if tl == 0.0 { 1.0 } else { tl };
            tx /= tl;
            ty /= tl;
            let nx = -ty;
            let ny = tx;
            let (kx, ky) = q[k];
            let xp = (js_round(kx as f64 + nx * 3.0)).clamp(0.0, w as f64 - 1.0) as usize;
            let yp = (js_round(ky as f64 + ny * 3.0)).clamp(0.0, h as f64 - 1.0) as usize;
            let xm = (js_round(kx as f64 - nx * 3.0)).clamp(0.0, w as f64 - 1.0) as usize;
            let ym = (js_round(ky as f64 - ny * 3.0)).clamp(0.0, h as f64 - 1.0) as usize;
            vote += i32::from(crust[yp * w + xp] < 0.0) - i32::from(crust[ym * w + xm] < 0.0);
            k += step;
        }
        let ocean_sign = if vote > 0 { 1.0 } else { -1.0 };

        // Signed distance field around this polyline: nearest-segment
        // scan in per-segment windows.
        let mut touched: Vec<usize> = Vec::new();
        let pts = &pl.pts;
        for s in 0..pts.len() - 1 {
            let (ax, ay) = (pts[s].0 as f64, pts[s].1 as f64);
            let (bx, by) = (pts[s + 1].0 as f64, pts[s + 1].1 as f64);
            let ex = bx - ax;
            let ey = by - ay;
            let e_l2 = { let v = ex * ex + ey * ey; if v == 0.0 { 1.0 } else { v } };
            let x0 = (ax.min(bx) - rad).floor().max(0.0) as usize;
            let x1 = (((ax.max(bx) + rad).ceil()).min(w as f64 - 1.0)) as usize;
            let y0 = (ay.min(by) - rad).floor().max(0.0) as usize;
            let y1 = (((ay.max(by) + rad).ceil()).min(h as f64 - 1.0)) as usize;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let (xf, yf) = (x as f64, y as f64);
                    let t = (((xf - ax) * ex + (yf - ay) * ey) / e_l2).clamp(0.0, 1.0);
                    let dx = xf - (ax + ex * t);
                    let dy = yf - (ay + ey * t);
                    let d = js_hypot(dx, dy);
                    if d > rad {
                        continue;
                    }
                    let i = y * w + x;
                    let sgn = if ex * dy - ey * dx >= 0.0 { 1.0 } else { -1.0 };
                    if mark[i] != pid {
                        mark[i] = pid;
                        dist[i] = d as f32;
                        side[i] = sgn as f32;
                        touched.push(i);
                    } else if d < dist[i] as f64 {
                        dist[i] = d as f32;
                        side[i] = sgn as f32;
                    }
                }
            }
        }

        for &i in &touched {
            let x = i % w;
            let y = i / w;
            let sd = side[i] as f64 * dist[i] as f64;
            let de = sd
                + (fbm(x as f64 / (blur_r * 2.2), y as f64 / (blur_r * 2.2), seed ^ 0x7e11) - 0.5) * jit * blur_r * 2.0;
            let aj = 0.75 + 0.5 * fbm(x as f64 / (blur_r * 3.1), y as f64 / (blur_r * 3.1), seed ^ 0x33aa);
            let dor = -ocean_sign * de;
            let mut amp_here = amp;
            let prof = if pl.kind == btype::COLLISION {
                (orogeny_g(de, 0.0, s1) + 0.5 * orogeny_g(de, d1, s2) + 0.3 * orogeny_g(de, -d1, s2))
                    * (1.0 + p.fold_k * js_cos(2.0 * std::f64::consts::PI * de / d1))
                    + 0.15 * orogeny_g(de, 0.0, blur_r * 0.95)
                    - 0.35 * orogeny_g(de, -blur_r * 1.7, blur_r * 0.5)
            } else if pl.kind == btype::SUBDUCTION_OC {
                -0.9 * p.trench_k * orogeny_g(dor, -blur_r * 0.5, blur_r * 0.30) + 0.75 * orogeny_g(dor, blur_r * 0.8, blur_r * 0.45)
            } else if pl.kind == btype::ARC_OO {
                -0.85 * p.trench_k * orogeny_g(dor, -blur_r * 0.45, blur_r * 0.28) + 0.6 * orogeny_g(dor, blur_r * 0.55, blur_r * 0.30)
                    - 0.22 * orogeny_g(dor, blur_r * 1.5, blur_r * 0.5)
            } else if pl.kind == btype::RIFT {
                let mut prof = -0.45 * orogeny_g(de, 0.0, blur_r * 0.30)
                    + 0.28 * (orogeny_g(de, blur_r * 0.75, blur_r * 0.35) + orogeny_g(de, -blur_r * 0.75, blur_r * 0.35));
                if p.fault_block_k > 0.0 {
                    let uu = de / block_w;
                    let frac = uu - uu.floor();
                    let tilt = js_exp(-2.4 * frac) - 0.36;
                    let env = js_exp(-(de * de) / ((blur_r * 1.7) * (blur_r * 1.7)));
                    prof += p.fault_block_k * 0.55 * tilt * env;
                }
                prof
            } else {
                // T4 transform (San Andreas / Dead Sea / Alpine Fault):
                // driven by shear, not normal stress.
                amp_here = sh_amp;
                let ro = sh_sig * blur_r * 1.2;
                -0.55 * orogeny_g(de, 0.0, blur_r * 0.45) + 0.32 * orogeny_g(de, ro, blur_r * 0.42)
                    - 0.12 * orogeny_g(de, -ro, blur_r * 0.5)
            };
            // JS compares the full f64 `v` against `U[i]` widened back to
            // f64 (reading a Float32Array never truncates further) and
            // only narrows to f32 at the point of storage. Narrowing `v`
            // to f32 before the comparison, as a first pass here did, can
            // flip which side wins when the two magnitudes are within a
            // few ULPs of each other -- matching JS's own order, not just
            // its final stored value, per cartalith-rust-conventions.
            let v = amp_here * aj * prof;
            if v.abs() > (u[i] as f64).abs() {
                u[i] = v as f32;
            }
        }
    }

    u
}

/// `smoothOrogeny()` (reference HTML lines 3077-3080): a light separable
/// box blur on the finished orogeny field — the per-type Gaussian
/// profiles + `|max|` margin-combine + crest-wiggle leave sharp creases;
/// a small blur (radius proportional to `blur_r`) rounds them off.
pub fn smooth_orogeny(u: &[f32], w: usize, h: usize, blur_r: f64, wrap: bool) -> Vec<f32> {
    let r = (js_round((if blur_r == 0.0 { 18.0 } else { blur_r }) * 0.16) as i64).max(1);
    blur_once(u, w, h, r, wrap)
}

/// One pass of the separable box blur at radius `r`: [`box_h`], then [`box_v`], into a new field. [`smooth_orogeny`]'s
/// whole body, and the map renderer's blur for occlusion, wetness, glaciers and local contrast.
///
/// Must never be given a field of another length than the grid: a longer one would be blurred in part, so it panics.
pub fn blur_once(src: &[f32], w: usize, h: usize, r: i64, wrap: bool) -> Vec<f32> {
    assert_eq!(src.len(), w * h, "blur_once: the field is not the {w} x {h} grid");
    let mut b = vec![0f32; src.len()];
    let mut out = vec![0f32; src.len()];
    box_h(src, &mut b, w, h, r, wrap);
    box_v(&b, &mut out, w, h, r);
    out
}

/// Unit tests for `compute_warp`, `thin_mask`, `trace_boundaries` and
/// `tag_boundary_types` — the plate/boundary-graph half of this file.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: CB-4's exact sea level ([`exact_world_structure_sea_level`], under `tect.belt_causal` only): exactly
    /// `floor((1 - continentality) n)` cells lie under it, whatever the field's shape, where the reference's 2 000-bin
    /// solve ([`apply_world_structure_sea_level`], which the switch-off path keeps) returns the lower edge of the coast's
    /// bin and puts the whole bin on land. The fixture is the bad case: the 700th smallest value and a hundred cells
    /// just under it share one bin, so the reference leaves 300 + that bin on land while the exact level leaves 300
    /// (30.0 % of the map, the archetype's). Also pins the level between the two neighbouring values (a `<` or a `<=`
    /// classifies alike) and the degenerate ends. MUTATIONS: the midpoint `(lo + hi) / 2.0` as `lo` or as `hi`
    /// (a cell classified by `>=` then lands on the wrong side: the strict-between check); `select_nth_unstable_by(target`
    /// as `(target - 1` (one cell off: the 300 count); the `.floor()` of `target` dropped (a fraction of a cell rounds up).
    #[test]
    fn exact_sea_level_leaves_exactly_the_promised_share_on_land() {
        // 600 ocean cells spread out, then a hundred crowded just under the coast (the 700th smallest is the top of the
        // crowd), then 300 land cells.
        let mut field: Vec<f32> = (0..600).map(|i| 0.10 + 0.4 * i as f32 / 600.0).collect();
        field.extend((0..100).map(|i| 0.5 + 0.000_000_2 * i as f32));
        field.extend((0..300).map(|i| 0.7 + 0.2 * i as f32 / 300.0));
        let land = |sea: f64| field.iter().filter(|&&v| f64::from(v) > sea).count();
        let exact = exact_world_structure_sea_level(&field, 0.3);
        assert_eq!(land(exact), 300, "exact level {exact}");
        assert_eq!(field.iter().filter(|&&v| f64::from(v) >= exact).count(), 300, "no cell sits on the level");
        assert!(f64::from(field[699]) < exact && exact < f64::from(field[700]), "between the 700th and the 701st: {exact}");
        let binned = apply_world_structure_sea_level(&field, 0.3);
        assert!(land(binned) > 350, "the reference's bin gives the coast's whole bin to land: {} cells", land(binned));
        // Degenerate ends: no sea, all sea (the reference's own clamp holds both).
        assert_eq!(exact_world_structure_sea_level(&[0.2, 0.4, 0.6], 1.0), f64::from(0.2f32));
        assert_eq!(exact_world_structure_sea_level(&[0.2, 0.4, 0.6], 0.0), f64::from(0.6f32));
        assert_eq!(exact_world_structure_sea_level(&[0.0, 0.0, 0.0], 0.5), 0.05);
    }

    /// Protects: compute_warp's `amp < 0.5` early-out returns None
    /// rather than a negligible field.
    #[test]
    fn none_below_threshold() {
        assert!(compute_warp(100, 100, 1, 0.0, false).is_none());
    }

    /// Protects: compute_warp is a pure function of its arguments --
    /// same seed/params always produce the same field.
    #[test]
    fn deterministic_for_same_input() {
        let a = compute_warp(6, 5, 42, 0.6, false);
        let b = compute_warp(6, 5, 42, 0.6, false);
        assert_eq!(a, b);
    }

    // Hand-derived against the Zhang-Suen conditions transcribed from the
    // JS source (see thin_mask's own doc comment).
    /// Protects: a 1px-wide straight line is already a skeleton and
    /// must be a fixed point of thin_mask.
    #[test]
    fn thin_mask_leaves_a_straight_1px_line_untouched() {
        // Endpoints are always kept (B<2 skip); interior cells of a
        // straight line have exactly 2 opposite-side 1-neighbors, which
        // is 2 separate 0->1 transitions around the ring (A=2, not 1),
        // so they're skipped too -- a straight line is a fixed point.
        let mask = vec![1u8, 1, 1, 1, 1];
        let thinned = thin_mask(&mask, 5, 1);
        assert_eq!(thinned, mask);
    }

    /// Protects: thinning converges to a stable skeleton and never
    /// adds pixels back.
    #[test]
    fn thin_mask_is_idempotent_and_never_grows() {
        // A solid 5x4 block: not a fixed point (thinning must remove
        // interior/edge pixels down toward a skeleton), but whatever it
        // converges to must itself be stable under a second pass, and
        // must never have MORE set pixels than the input.
        let (w, h) = (5, 4);
        let mask = vec![1u8; w * h];
        let once = thin_mask(&mask, w, h);
        let twice = thin_mask(&once, w, h);
        assert_eq!(once, twice, "a converged thinning must be a fixed point of another pass");
        let count = |m: &[u8]| m.iter().filter(|&&v| v != 0).count();
        assert!(count(&once) < count(&mask), "thinning a solid block must remove pixels");
        assert!(count(&once) > 0, "thinning must not erase the shape entirely");
    }

    /// Protects: an empty mask has nothing to thin.
    #[test]
    fn thin_mask_all_zero_stays_all_zero() {
        let mask = vec![0u8; 12];
        assert_eq!(thin_mask(&mask, 4, 3), mask);
    }

    /// Protects: a straight 1px line traces as one open polyline with
    /// no spurious junction nodes and zero curvature.
    #[test]
    fn trace_boundaries_traces_a_straight_line_end_to_end() {
        // W=5,H=1, all-ones: two degree-1 endpoints and three degree-2
        // interior cells. `nodes` (the returned list) only reports
        // degree>=3 junctions -- degree-1 endpoints don't count as
        // "nodes" there even though `isNode()`/the walk's own stopping
        // condition (deg != 2) treats them as chain terminators, matching
        // the JS source's own split between the two. Hand-traced:
        // walk(0,0 -> 1,0) advances cell-by-cell to (4,0) (the far
        // endpoint), producing one 5-point chain; (4,0)'s own single
        // neighbor (3,0) is already visited by then, so no second walk
        // starts there.
        // Both branch counts agree on a straight line, so both arms of the
        // tracer must give this one chain.
        let mask = vec![1u8, 1, 1, 1, 1];
        for crossing in [false, true] {
            let g = trace_boundaries(&mask, 5, 1, crossing);
            assert!(g.nodes.is_empty(), "no degree>=3 junctions on a straight line");
            assert_eq!(g.polylines.len(), 1);
            let p = &g.polylines[0];
            assert_eq!(p.pts, vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)]);
            assert!((p.length - 4.0).abs() < 1e-9);
            assert!(!p.closed);
            assert_eq!(p.curvature, 0.0, "a straight line never turns");
        }
    }

    /// Protects: `branch_count`'s v2.35 rule for a cell whose eight
    /// neighbours are all set -- no `0→1` transition, so a crossing number of
    /// 0 -- which the reference reads as interior, 2, not as a node
    /// (`deg = b===0 ? 0 : (cross||2)`, reference v2.71 line 3796), and the
    /// raw count's 8 for the same cell. No thinned mask in the goldens reaches
    /// it (Zhang-Suen rarely leaves one), so it is pinned here.
    #[test]
    fn branch_count_reads_a_full_ring_as_interior() {
        let full = vec![1u8; 9];
        assert_eq!(branch_count(&full, 3, 3, 1, 1, true), 2);
        assert_eq!(branch_count(&full, 3, 3, 1, 1, false), 8);
        let alone = vec![0u8, 0, 0, 0, 1, 0, 0, 0, 0];
        assert_eq!(branch_count(&alone, 3, 3, 1, 1, true), 0, "an isolated cell");
        // The staircase ring §6b.1 quotes, [0,0,0,1,1,0,1,1] in p2..p9 order
        // (N, NE, E, SE, S, SW, W, NW): SE and S in one group, W and NW in the
        // other -- raw count 4, crossing number 2.
        #[rustfmt::skip]
        let stair = vec![
            1, 0, 0,
            1, 1, 0,
            0, 1, 1,
        ];
        assert_eq!(branch_count(&stair, 3, 3, 1, 1, true), 2);
        assert_eq!(branch_count(&stair, 3, 3, 1, 1, false), 4);
    }

    /// Protects: a 2-cell direct edge is recorded once from each
    /// endpoint, matching the reference's own double-count behaviour.
    #[test]
    fn trace_boundaries_walks_a_direct_node_edge_from_both_ends() {
        // A 2-cell mask: both cells are degree-1 endpoints (no degree>=3
        // junction, so `nodes` is empty), each other's only neighbor.
        // Reference HTML's own `traceBoundaries` never marks a walk's
        // STARTING cell visited, so the single edge between them is
        // recorded twice -- once from each end -- documented on
        // `trace_boundaries`'s own doc comment, not a bug this port
        // introduces.
        // v2.35 kept this behaviour (reference v2.71 line 3828 still skips
        // only a visited *neighbour*), so both arms must double-count.
        let mask = vec![1u8, 1];
        for crossing in [false, true] {
            let g = trace_boundaries(&mask, 2, 1, crossing);
            assert!(g.nodes.is_empty());
            assert_eq!(g.polylines.len(), 2);
            assert_eq!(g.polylines[0].pts, vec![(0, 0), (1, 0)]);
            assert_eq!(g.polylines[1].pts, vec![(1, 0), (0, 0)]);
        }
    }

    /// Protects: each polyline's kind is the majority boundary-type
    /// vote over its cells, and a tie keeps the lower type id (JS's
    /// strict `>` comparison), not the last one scanned.
    #[test]
    fn tag_boundary_types_majority_vote_and_tie_break() {
        // Hand-traceable (pure counting + argmax over a fixed 6-entry
        // array) rather than Node-extracted: the JS this mirrors is
        // inlined in currentBoundaryGraph(), which needs boundaryMask/
        // boundaryType/GW/GH globals a Node vm sandbox can't reach (`let`-
        // scoped, never attached to the context object) -- same class of
        // verification T1's thin_mask/trace_boundaries tests already use.
        //
        // Grid (gw=3): row y=0 is [collision, collision, subductionOC];
        // row y=1 is [rift, rift, _]; row y=2 is [subductionOC, arcOO, _].
        #[rustfmt::skip]
        let boundary_type: [u8; 9] = [
            btype::COLLISION, btype::COLLISION, btype::SUBDUCTION_OC,
            btype::RIFT,       btype::RIFT,       btype::NONE,
            btype::SUBDUCTION_OC, btype::ARC_OO,   btype::NONE,
        ];
        let mut graph = BoundaryGraph {
            polylines: vec![
                // 2 collision cells + 1 subduction -> collision wins outright.
                BoundaryPolyline { pts: vec![(0, 0), (1, 0), (2, 0)], length: 0.0, closed: false, curvature: 0.0, kind: btype::NONE },
                // both rift -> rift.
                BoundaryPolyline { pts: vec![(0, 1), (1, 1)], length: 0.0, closed: false, curvature: 0.0, kind: btype::NONE },
                // tie: 1 subductionOC (k=2) vs 1 arcOO (k=3) -- JS's
                // `if(cnt[k]>best)` is strict, so the lower k found first
                // during the k=1..len scan keeps the win, not the last.
                BoundaryPolyline { pts: vec![(0, 2), (1, 2)], length: 0.0, closed: false, curvature: 0.0, kind: btype::NONE },
            ],
            nodes: vec![],
        };
        tag_boundary_types(&mut graph, &boundary_type, 3);
        assert_eq!(graph.polylines[0].kind, btype::COLLISION);
        assert_eq!(graph.polylines[1].kind, btype::RIFT);
        assert_eq!(graph.polylines[2].kind, btype::SUBDUCTION_OC, "tie keeps the lower boundary-type id, matching JS's strict >");
    }
}


/// Tests for the physically-motivated crater population: real-area-driven
/// counts, the inverse-square size-frequency law, and the Poisson draw's
/// mean and variance.
#[cfg(test)]
mod crater_density_tests {
    use super::*;

    /// Area of the app's own untouched default map (800 km wide, 2048x1311).
    fn default_area() -> f64 {
        let h = 800.0 * 1311.0 / 2048.0;
        800.0 * h
    }

    /// Protects: **The calibration claim, asserted rather than asserted-in-prose.**
    /// `CRATER_SURFACE_AGE_MYR` is documented as landing the physical model
    /// near the reference's hand-tuned default of 100 craters on the default
    /// map. If that stops being true the doc comment is a lie, and this is
    /// where it gets caught.
    #[test]
    fn the_physical_model_lands_near_the_references_own_default() {
        // Protects: CRATER_SURFACE_AGE_MYR's calibration claim -- the
        // physical model lands near the reference's hand-tuned default of
        // 100 craters on the default map.
        let d_min = crater_min_diameter_km(800.0, 2048);
        let lambda = crater_lambda(100, default_area(), d_min, CRATER_SURFACE_AGE_MYR);
        assert!(
            (80.0..=110.0).contains(&lambda),
            "lambda {lambda} is no longer near the reference default of 100 -- \
             re-check CRATER_SURFACE_AGE_MYR's doc comment before changing this bound"
        );
    }

    /// Protects: the defect this whole change exists to fix: a 5 km region and a
    /// 40 000 km world get wildly different crater populations, because they
    /// represent areas differing by 64 000 000x.
    #[test]
    fn map_extent_now_drives_the_population() {
        // Protects: crater_lambda scales with real map area, not a fixed
        // per-map count -- a 5km region and a 40 000km world get wildly
        // different populations.
        let region = crater_lambda(
            200,
            5.0 * (5.0 * 1311.0 / 2048.0),
            crater_min_diameter_km(5.0, 2048),
            CRATER_SURFACE_AGE_MYR,
        );
        let world = crater_lambda(
            200,
            40_000.0 * (40_000.0 * 1311.0 / 2048.0),
            crater_min_diameter_km(40_000.0, 2048),
            CRATER_SURFACE_AGE_MYR,
        );
        assert!(region < 1.0, "a 5 km region should rarely hold one crater, got {region}");
        assert!(world > 50.0, "a 40 000 km world should be visibly cratered, got {world}");
        assert!(world <= CRATER_AUTO_MAX as f64, "the guard must still bound it");
    }

    /// Protects: the resolution floor is what keeps a world tractable: at 2048 cells a
    /// 40 000 km map cannot resolve anything under ~39 km, so the `D^-2` law
    /// must not be asked to generate the millions of 1 km craters that would
    /// physically be there.
    #[test]
    fn the_diameter_floor_follows_resolution() {
        // Protects: crater_min_diameter_km floors the diameter at what the
        // grid can actually resolve, instead of generating unresolvable
        // populations of tiny craters on a coarse world.
        let world = crater_min_diameter_km(40_000.0, 2048);
        let default = crater_min_diameter_km(800.0, 2048);
        let region = crater_min_diameter_km(5.0, 2048);
        assert!(world > 35.0, "40 000 km / 2048 cells should floor near 39 km, got {world}");
        assert_eq!(default, CRATER_D_MIN_KM, "the default map resolves below the 1 km floor");
        assert_eq!(region, CRATER_D_MIN_KM, "so does a small region");
        // Without the floor the world's count would be absurd.
        let unfloored = crater_lambda(
            100,
            40_000.0 * 25_605.0,
            CRATER_D_MIN_KM,
            CRATER_SURFACE_AGE_MYR,
        );
        assert_eq!(unfloored, CRATER_AUTO_MAX as f64, "unfloored, it pins the guard");
    }

    /// Protects: the size-frequency law: small craters must vastly outnumber large ones,
    /// which is exactly what the reference's flat bands got wrong.
    #[test]
    fn diameters_follow_the_inverse_square_law() {
        // Protects: crater_diameter_km's inverse-CDF sampling follows the
        // D^-2 size-frequency law -- small craters vastly outnumber large
        // ones, unlike the reference's flat bands.
        // Inverse-CDF endpoints are exact.
        assert_eq!(crater_diameter_km(0.0, 1.0, 400.0, 2.0), 1.0);
        assert!((crater_diameter_km(1.0, 1.0, 400.0, 2.0) - 400.0).abs() < 1e-9);

        // Halving the minimum diameter should roughly quadruple the count of
        // craters above it -- the D^-2 relation, checked on the sampler itself.
        let n = 20_000;
        let draws: Vec<f64> =
            (0..n).map(|i| crater_diameter_km(i as f64 / n as f64, 1.0, 400.0, 2.0)).collect();
        let ge = |d: f64| draws.iter().filter(|&&x| x >= d).count() as f64;
        let ratio = ge(2.0) / ge(4.0);
        assert!(
            (3.0..=5.0).contains(&ratio),
            "N(>=2km)/N(>=4km) = {ratio}, expected ~4 for an inverse-square law"
        );
        // And the population is dominated by the small end.
        assert!(ge(20.0) / ge(1.0) < 0.01, "large craters should be rare");
    }

    /// Protects: poisson: right mean, and genuinely stochastic. Both halves matter -- a
    /// sampler that always returned `lambda` would pass a mean check alone.
    #[test]
    fn the_poisson_draw_has_the_right_mean_and_real_variance() {
        // Protects: poisson_sample has the right mean AND genuine
        // variance -- a sampler that always returned lambda would pass a
        // mean-only check.
        let mut rng = Mulberry32::new(12345);
        let (lambda, n) = (25.0, 4000);
        let mut sum = 0i64;
        let mut distinct = std::collections::BTreeSet::new();
        for _ in 0..n {
            let k = poisson_sample(&mut rng, lambda);
            assert!(k >= 0);
            sum += k as i64;
            distinct.insert(k);
        }
        let mean = sum as f64 / n as f64;
        assert!((mean - lambda).abs() < 1.0, "mean {mean} is not near {lambda}");
        assert!(distinct.len() > 10, "only {} distinct counts", distinct.len());
    }

    /// Protects: deterministic per seed (worlds must be reproducible) and varying across
    /// seeds (or the stochastic half is decorative).
    #[test]
    fn auto_count_is_seed_deterministic_and_seed_varying() {
        // Protects: auto_crater_count is deterministic per seed
        // (reproducible worlds) but varies across seeds (not decorative).
        let (a_km2, d) = (default_area(), crater_min_diameter_km(800.0, 2048));
        let first = auto_crater_count(777, 100, a_km2, d, CRATER_SURFACE_AGE_MYR);
        assert_eq!(first, auto_crater_count(777, 100, a_km2, d, CRATER_SURFACE_AGE_MYR));
        let varied: Vec<i32> =
            (0..24).map(|s| auto_crater_count(s, 100, a_km2, d, CRATER_SURFACE_AGE_MYR)).collect();
        assert!(varied.iter().any(|&v| v != first), "every seed gave {first}");
        assert!(varied.iter().all(|&v| v >= 0));
    }

    /// Protects: zero-guards on every argument, and monotonic in the ones that should be.
    #[test]
    fn lambda_is_guarded_and_monotonic() {
        // Protects: crater_lambda zero-guards every argument and is
        // monotonic in count, area and age.
        let d = CRATER_D_MIN_KM;
        assert_eq!(crater_lambda(0, 1.0e6, d, 100.0), 0.0);
        assert_eq!(crater_lambda(-5, 1.0e6, d, 100.0), 0.0);
        assert_eq!(crater_lambda(100, 0.0, d, 100.0), 0.0);
        assert_eq!(crater_lambda(100, 1.0e6, 0.0, 100.0), 0.0);
        assert_eq!(crater_lambda(100, 1.0e6, d, 0.0), 0.0, "a zero-age surface has no craters");
        assert!(crater_lambda(100, 2.0e5, d, 100.0) > crater_lambda(100, 1.0e5, d, 100.0));
        assert!(crater_lambda(100, 1.0e5, d, 200.0) > crater_lambda(100, 1.0e5, d, 100.0));
        assert!(crater_lambda(200, 1.0e5, d, 100.0) > crater_lambda(100, 1.0e5, d, 100.0));
    }
}

/// Degradation over geological time — the half of `DECISIONS.md` §7l that
/// built crater *frequency* and *size* but left *morphology with age* alone.
#[cfg(test)]
mod crater_degradation_tests {
    use super::*;

    /// Preservation: the fraction of a feature's relief still standing.
    fn keep(frac: f64, tau: f64) -> f64 {
        (-tau / (frac * frac)).exp()
    }

    /// The shipped diffusivity, so every test below reads the anchor's own
    /// configuration unless it is deliberately varying it.
    const D: f64 = CRATER_DEGRADATION_DIFFUSE_D_REF;

    /// Protects: **The anchor, asserted rather than left in prose.** `kappa` is not
    /// measured; it is pinned so a crater of `CRATER_D_MIN_KM` keeps exactly
    /// half its relief after one `CRATER_SURFACE_AGE_MYR` **at the default
    /// erosion diffusivity**. If this stops being true,
    /// `crater_degradation_tau`'s doc comment has become a lie.
    #[test]
    fn the_anchor_is_a_half_life_for_the_smallest_crater() {
        // Protects: kappa is pinned so the smallest crater keeps exactly
        // half its relief after one CRATER_SURFACE_AGE_MYR at the default
        // erosion diffusivity.
        let p = (-crater_degradation_tau(CRATER_D_MIN_KM, CRATER_SURFACE_AGE_MYR, D)).exp();
        assert!(
            (p - 0.5).abs() < 1e-12,
            "a {CRATER_D_MIN_KM} km crater keeps {p} of its relief after \
             {CRATER_SURFACE_AGE_MYR} Myr, not the documented half"
        );
    }

    /// Protects: **Owner ruling 2, 2026-09-02: the calibration survived the rewiring.**
    ///
    /// `crater_degradation_tau` used to carry a private `kappa`; it now reads
    /// `ErosionPassParams::diffuse_d`. The requirement was that the default
    /// configuration land in exactly the same place, and "exactly" is meant
    /// literally: `d/d_ref` is `1.0` bit for bit at the default, so the whole
    /// expression is the old one unchanged.
    ///
    /// The old closed form is written out as a **literal expression** rather
    /// than by calling the function with the reference `d` — otherwise both
    /// sides would move together under any mutation of the constant, which is
    /// the self-snapshotting trap this repository has been bitten by four times.
    #[test]
    fn the_default_diffusivity_reproduces_the_old_anchor() {
        // Protects: owner ruling 2 (2026-09-02) -- rewiring
        // crater_degradation_tau onto ErosionPassParams::diffuse_d landed
        // bit-for-bit on the old closed form at the default diffusivity.
        assert_eq!(
            CRATER_DEGRADATION_DIFFUSE_D_REF, 0.15,
            "the anchor was calibrated at the reference's own state.erosion.diffuseD"
        );
        for &(d_km, t_myr) in &[(1.0, 100.0), (3.0, 250.0), (37.5, 4000.0), (400.0, 1.0)] {
            let ratio = CRATER_D_MIN_KM / d_km;
            let was = std::f64::consts::LN_2 * (t_myr / CRATER_SURFACE_AGE_MYR) * ratio * ratio;
            let now = crater_degradation_tau(d_km, t_myr, 0.15);
            assert_eq!(now, was, "D={d_km} km, T={t_myr} Myr: the anchor moved");
        }
    }

    /// Protects: **The coupling the ruling asked for, and the reason it is documented in
    /// the GUI label**: `tau` is linear in the erosion diffusivity, so doubling
    /// `Diffusivity D` doubles the degradation state and a crater's surviving
    /// relief is squared. A user who touches an erosion slider changes how
    /// craters look, on purpose.
    #[test]
    fn the_erosion_diffusivity_drives_crater_degradation() {
        // Protects: tau is linear in the erosion diffusivity D, end to end
        // through the shipped stamping path, and a zero/negative/NaN D
        // degrades nothing without dividing by zero.
        let base = crater_degradation_tau(4.0, 100.0, D);
        let twice = crater_degradation_tau(4.0, 100.0, D * 2.0);
        assert!(base > 0.0, "the probe must actually degrade something");
        assert!(
            (twice / base - 2.0).abs() < 1e-12,
            "doubling the diffusivity must double tau, got {}",
            twice / base
        );
        // And end to end, on the shipped path: a more diffusive world is flatter
        // at the same surface age, with the craters in the same places.
        let (slow, _) = stamp_probe_d(64.0, true, 200.0, D);
        let (fast, _) = stamp_probe_d(64.0, true, 200.0, D * 4.0);
        assert!(relief(&slow) > 1.0, "the probe stamped nothing to erode");
        assert!(
            relief(&fast) < relief(&slow),
            "a 4x diffusivity left {} of relief against {}",
            relief(&fast),
            relief(&slow)
        );
        // A zero diffusivity transports nothing, so nothing relaxes -- distinct
        // from "degradation off", and it must not divide by zero.
        assert_eq!(crater_degradation_tau(4.0, 100.0, 0.0), 0.0);
        assert_eq!(crater_degradation_tau(4.0, 100.0, -1.0), 0.0);
        assert_eq!(crater_degradation_tau(4.0, 100.0, f64::NAN), 0.0);
    }

    /// Protects: **The finding.** `t_diff ∝ L²/kappa`, so degradation state goes as
    /// `1/D²` — halving the diameter quadruples it, and a 100 km crater's
    /// timescale is 10 000x a 1 km crater's. This is why a single surface of a
    /// single age holds fresh large craters and erased small ones, and why the
    /// linear `1 - age*0.8` this replaces was wrong in kind.
    #[test]
    fn degradation_goes_as_the_inverse_square_of_diameter() {
        // Protects: tau ~ 1/D^2 -- halving the diameter quadruples the
        // degradation timescale, replacing the old linear age falloff.
        let two = crater_degradation_tau(2.0, 100.0, D);
        let four = crater_degradation_tau(4.0, 100.0, D);
        assert!(
            (two / four - 4.0).abs() < 1e-12,
            "halving the diameter must quadruple tau, got {}",
            two / four
        );
        let one = crater_degradation_tau(1.0, 100.0, D);
        let hundred = crater_degradation_tau(100.0, 100.0, D);
        assert!(
            (one / hundred - 10_000.0).abs() < 1e-6,
            "1 km vs 100 km should differ by 10 000x, got {}",
            one / hundred
        );

        // And the consequence, in the terms the old code got wrong: at the
        // default surface age these two craters are NOT equally fresh.
        let small = (-one).exp();
        let large = (-hundred).exp();
        assert!(small < 0.51, "a 1 km crater should be half gone, got {small}");
        assert!(large > 0.9999, "a 100 km crater should be untouched, got {large}");
    }

    /// Protects: diffusive decay is exponential in time, so doubling the surface age
    /// squares what survives. Pins the `exp` form, not just monotonicity.
    #[test]
    fn doubling_the_surface_age_squares_what_survives() {
        // Protects: decay is exponential in time -- doubling the surface
        // age squares the surviving fraction (pins the exp form, not just
        // that older is more degraded).
        let p1 = (-crater_degradation_tau(3.0, 100.0, D)).exp();
        let p2 = (-crater_degradation_tau(3.0, 200.0, D)).exp();
        assert!((p2 - p1 * p1).abs() < 1e-12, "exp({p1}) doubled gave {p2}, not {}", p1 * p1);
        assert!(p2 < p1, "an older surface must be more degraded");
    }

    /// Protects: `tau = 0` is "pristine, fully preserved" — **not** "degradation off",
    /// which is `None` at the call site. Conflating the two would silently make
    /// a brand-new surface behave like the reference path.
    #[test]
    fn a_pristine_surface_and_a_degenerate_crater_degrade_nothing() {
        // Protects: tau = 0 (pristine, fully preserved) is distinct from
        // degradation being off, and every degenerate/NaN input also
        // yields tau = 0 rather than propagating NaN or panicking.
        assert_eq!(crater_degradation_tau(1.0, 0.0, D), 0.0, "T = 0 is a pristine surface");
        assert_eq!(crater_degradation_tau(1.0, -5.0, D), 0.0);
        assert_eq!(crater_degradation_tau(0.0, 100.0, D), 0.0);
        assert_eq!(crater_degradation_tau(f64::NAN, 100.0, D), 0.0);
        assert_eq!(crater_degradation_tau(1.0, f64::NAN, D), 0.0);
        // Preserved, i.e. keep == 1, for every feature.
        assert_eq!(keep(CRATER_FEATURE_RIM, 0.0), 1.0);
    }

    /// Protects: **The other half of the anchor**: the default map must still look like
    /// itself. Averaged over the population the physical model actually draws,
    /// craters keep about three quarters of their relief at the shipped
    /// default — worn, not erased. (The closed form for `b = 2` is
    /// `(1 - e^-τ)/τ` at `τ = ln2`, i.e. 0.721.)
    #[test]
    fn the_default_map_keeps_most_of_its_crater_relief() {
        // Protects: the other half of the anchor -- averaged over the
        // physical model's own size distribution, the default map keeps
        // about three quarters of its crater relief (worn, not erased).
        let d_min = crater_min_diameter_km(800.0, 2048);
        let n = 20_000;
        let mut sum = 0.0;
        for i in 0..n {
            let u = (i as f64 + 0.5) / n as f64;
            let d = crater_diameter_km(u, d_min, CRATER_D_MAX_KM, CRATER_SFD_EXPONENT);
            sum += (-crater_degradation_tau(d, CRATER_SURFACE_AGE_MYR, D)).exp();
        }
        let mean = sum / n as f64;
        assert!(
            (0.65..=0.80).contains(&mean),
            "the population keeps {mean} of its relief at the default -- the anchor was \
             chosen so this stays near 0.72, i.e. close to the map's previous appearance"
        );
    }

    /// Protects: each feature relaxes on **its own** length, not the crater's, so the rim
    /// — a fifth of the diameter wide — ages 25x faster than the bowl. Checked
    /// against the closed form at the crater's centre cell, where the bowl,
    /// the central peak and the first basin ring all land and the rim annulus
    /// does not. Pins all four `CRATER_FEATURE_*` fractions at once.
    #[test]
    fn every_feature_relaxes_on_its_own_length() {
        // Protects: each stamped feature (bowl, rim, peak, rings) relaxes
        // on its own characteristic length, not the crater's diameter --
        // pins all four CRATER_FEATURE_* fractions at once.
        let (gw, gh) = (81usize, 81usize);
        let (tau, rad_cells) = (0.05, 20.0);
        let depth = 0.02 + rad_cells * 0.004; // 0.1, under the 0.4 cap
        let mut field = vec![0.5f32; gw * gh];
        let mut impact = vec![0.0f32; gw * gh];
        stamp_one_crater(
            gw, gh, &mut field, &mut impact, 40.0, 40.0, rad_cells, true, true, &crater_age::CraterForm::by_size(rad_cells, 0.0, Some(tau)), false,
            false,
        );

        // The fractions are written out as literals ON PURPOSE. Reusing the
        // `CRATER_FEATURE_*` constants here would move both sides of the
        // comparison together and the test would survive any mutation of them
        // -- a snapshot of the code by the code, which is the trap this
        // repository has already been bitten by four times.
        let centre =
            -depth * keep(1.0, tau) + depth * 0.5 * keep(0.18, tau) + depth * 0.08 * keep(1.0 / 3.0, tau);
        assert!(
            (field[40 * gw + 40] as f64 - (0.5 + centre)).abs() < 1e-6,
            "centre cell {} != {}",
            field[40 * gw + 40],
            0.5 + centre
        );

        // (61, 40) is exactly t = 1.05, the rim crest, and nothing else reaches
        // it: the bowl and the rings stop at t = 1.
        let crest = depth * 0.25 * keep(0.2, tau);
        assert!(
            (field[40 * gw + 61] as f64 - (0.5 + crest)).abs() < 1e-6,
            "rim crest {} != {}",
            field[40 * gw + 61],
            0.5 + crest
        );
        assert!(crest > 0.0, "the probe must actually raise a rim, or it proves nothing");

        // The point of the exercise: at the same tau the rim is far further
        // gone than the bowl it encloses. A degraded crater is a rimless
        // shallow depression before it is nothing.
        assert!(
            keep(CRATER_FEATURE_RIM, tau) < keep(CRATER_FEATURE_BOWL, tau) * 0.5,
            "the rim must degrade much faster than the bowl"
        );
    }

    /// A real 128x128 stamping run, so the end-to-end tests measure the
    /// shipped path and not a re-implementation of it.
    fn stamp_probe(
        map_width_km: f64,
        physical: bool,
        surface_age_myr: f64,
    ) -> (Vec<f32>, Vec<f32>) {
        stamp_probe_d(map_width_km, physical, surface_age_myr, CRATER_DEGRADATION_DIFFUSE_D_REF)
    }

    /// The same probe with the erosion diffusivity exposed, for the tests that
    /// exercise owner ruling 2's coupling.
    fn stamp_probe_d(
        map_width_km: f64,
        physical: bool,
        surface_age_myr: f64,
        diffuse_d: f64,
    ) -> (Vec<f32>, Vec<f32>) {
        let (gw, gh) = (128usize, 128usize);
        let mut field = vec![0.5f32; gw * gh];
        let mut impact = vec![0.0f32; gw * gh];
        let d_min = crater_min_diameter_km(map_width_km, gw);
        stamp_craters(
            gw, gh, 4242, map_width_km, 1.0, 40, 0.5, physical, d_min, surface_age_myr, diffuse_d, false,
            &mut field, &mut impact,
        );
        (field, impact)
    }

    /// Total absolute deviation of a stamped field from `stamp_probe`'s own
    /// `0.5` background -- a scalar "how much relief is left" measure.
    fn relief(f: &[f32]) -> f64 {
        f.iter().map(|&v| (v as f64 - 0.5).abs()).sum::<f64>()
    }

    /// Protects: end to end over the parameter's whole exposed range (0-4000 Myr): an old
    /// surface is measurably flatter than a young one, the output is not
    /// silently empty, and degradation consumes **no RNG** — the craters land
    /// in the same places at either age, so turning the surface age up wears a
    /// world down instead of reshuffling it. "Same places" is checked on the
    /// *support* of `impact_field` rather than its values, because owner ruling
    /// 3 made those values age-dependent — see
    /// `the_shock_record_fades_but_outlives_the_landform`.
    ///
    /// The **size** of the drop is the second half of the anchor, and it is
    /// bounded on both sides deliberately. At map scale the total relief is
    /// carried by the few largest craters, which are exactly the ones that
    /// barely relax, so 4000 Myr removes only ~13% of it: the map still looks
    /// like itself. A mutation that switched degradation off would push this
    /// ratio to 1.0, and one that over-fired would push it to 0.
    #[test]
    fn an_older_surface_is_flatter_but_identically_placed() {
        // Protects: an old surface is measurably flatter than a young one,
        // by a bounded amount, and degradation consumes no RNG -- craters
        // land in the same places at either age.
        let (young, young_impact) = stamp_probe(128.0, true, 1.0);
        let (old, old_impact) = stamp_probe(128.0, true, 4000.0);
        let touched = |f: &[f32]| f.iter().filter(|&&v| v != 0.5).count();

        assert!(touched(&young) > 200, "only {} cells stamped -- probe is empty", touched(&young));
        assert!(touched(&old) > 200, "only {} cells stamped -- probe is empty", touched(&old));
        let ratio = relief(&old) / relief(&young);
        assert!(
            (0.75..=0.95).contains(&ratio),
            "4000 Myr left {ratio} of the young surface's relief; measured 0.870 when this \
             was written -- 1.0 means degradation stopped firing, near 0 means it took the \
             big craters it should not"
        );
        // Degradation must not consume RNG or move a crater. `impact_field` is
        // written at exactly `d < r` for every stamped crater, so its support is
        // the placement sequence made visible: identical support at two ages
        // means identical placement, while the *values* are free to fade.
        let support = |f: &[f32]| f.iter().map(|&v| v > 0.0).collect::<Vec<_>>();
        assert_eq!(
            support(&young_impact),
            support(&old_impact),
            "degradation moved a crater or consumed RNG: the shock record covers \
             different cells at the two ages"
        );
        assert!(
            young_impact.iter().any(|&v| v > 0.0),
            "the shock record is empty -- the probe proves nothing"
        );
    }

    /// Protects: **Owner ruling 3, 2026-09-02**, and the physics it has to respect.
    ///
    /// `impact_field` marks shocked rock and impact melt for the lithology
    /// stage. It used to be written pristine no matter how relaxed the crater
    /// was, which is wrong — but a relaxed crater still has shatter cones, so
    /// **the shock signature outlives the topography** and the damping must be
    /// gentler than the topographic one, not equal to it.
    ///
    /// Both halves are asserted: it fades (a mutation that dropped the damping
    /// fails the first pair) and it fades *more slowly than the relief* (a
    /// mutation that set `CRATER_FEATURE_SHOCK` to the bowl's `1.0`, or below
    /// it, fails the second).
    #[test]
    fn the_shock_record_fades_but_outlives_the_landform() {
        // Protects: owner ruling 3 -- the shock/impact-melt record fades
        // with age but more slowly than topographic relief does.
        let (young, young_impact) = stamp_probe(64.0, true, 1.0);
        let (old, old_impact) = stamp_probe(64.0, true, 4000.0);
        let total = |f: &[f32]| f.iter().map(|&v| v as f64).sum::<f64>();

        assert!(total(&young_impact) > 1.0, "the young probe wrote no shock record");
        assert!(
            total(&old_impact) < total(&young_impact),
            "the shock record did not fade at all: {} at 4000 Myr vs {} at 1 Myr",
            total(&old_impact),
            total(&young_impact)
        );

        // The ordering that is the whole point. Relief is measured against the
        // 0.5 background `stamp_probe` starts from; the shock record against 0.
        let relief_kept = relief(&old) / relief(&young);
        let shock_kept = total(&old_impact) / total(&young_impact);
        assert!(
            shock_kept > relief_kept,
            "the shock record ({shock_kept}) must outlive the landform ({relief_kept})"
        );
        assert!(shock_kept > 0.0, "the shock record was erased entirely");
    }

    /// Protects: the rate, pinned against the closed form rather than against itself: the
    /// shock aureole is `CRATER_FEATURE_SHOCK` crater diameters across, so its
    /// timescale is that squared — **4x** the bowl's at `1.0 D`.
    ///
    /// The `2.0` is written as a literal here ON PURPOSE, for the same reason
    /// `every_feature_relaxes_on_its_own_length` writes its four out: reusing
    /// the constant would move both sides together and the test would survive
    /// any mutation of it.
    #[test]
    fn the_shock_aureole_relaxes_four_times_slower_than_the_bowl() {
        // Protects: the shock aureole's timescale is the bowl's squared
        // (CRATER_FEATURE_SHOCK = 2.0 crater diameters), pinned against
        // the closed form rather than against itself.
        let (gw, gh) = (81usize, 81usize);
        let (tau, rad_cells) = (0.35, 20.0);
        let mut field = vec![0.5f32; gw * gh];
        let mut impact = vec![0.0f32; gw * gh];
        stamp_one_crater(gw, gh, &mut field, &mut impact, 40.0, 40.0, rad_cells, false, false, &crater_age::CraterForm::by_size(rad_cells, 0.0, Some(tau)), false, false);

        // (50, 40) is t = 0.5 exactly, so the undamped write would be 1 - t = 0.5.
        let probe = impact[40 * gw + 50] as f64;
        let expected = 0.5 * keep(2.0, tau);
        assert!((probe - expected).abs() < 1e-6, "shock at t=0.5 was {probe}, not {expected}");
        assert!(probe < 0.5, "the shock record was not damped at all");
        assert!(
            probe > 0.5 * keep(CRATER_FEATURE_BOWL, tau),
            "the shock record must outlive the bowl it sits in"
        );
    }

    /// Protects: **Golden safety for ruling 3, stated as its own test.** The whole
    /// authorisation rested on the damping being gated by `crater.physical_model`
    /// — `WorldParams::defaults` has it `false`, so sixteen `cartalith-civ`
    /// golden suites read an undamped `impact_field` and stay parity tests.
    /// This asserts the gate directly: on the reference path the shock record is
    /// exactly `1 - t`, at any surface age and any diffusivity.
    #[test]
    fn the_reference_path_writes_an_undamped_shock_record() {
        // Protects: golden safety for ruling 3 -- with physical_model
        // false, the shock record is exactly 1 - t regardless of surface
        // age or diffusivity, so the sixteen cartalith-civ golden suites
        // stay parity tests.
        let (gw, gh) = (81usize, 81usize);
        let mut field = vec![0.5f32; gw * gh];
        let mut impact = vec![0.0f32; gw * gh];
        stamp_one_crater(gw, gh, &mut field, &mut impact, 40.0, 40.0, 20.0, false, false, &crater_age::CraterForm::by_size(20.0, 0.0, None), false, false);
        assert_eq!(impact[40 * gw + 50] as f64, 0.5, "t = 0.5 must write exactly 1 - t");
        assert_eq!(impact[40 * gw + 40] as f64, 1.0, "the centre must write exactly 1.0");

        // And through the real stamper, across the parameter's whole range.
        let (_, a) = stamp_probe_d(128.0, false, 1.0, D);
        let (_, b) = stamp_probe_d(128.0, false, 4000.0, D * 8.0);
        assert_eq!(a, b, "physical_model: false must ignore both age and diffusivity");
        assert!(a.iter().any(|&v| v > 0.0), "the reference probe wrote no shock record");
    }

    /// Protects: the same run on an 8 km map, where every crater the grid can resolve is
    /// about 2 km across — and there the same 4000 Myr erases the population
    /// almost completely.
    ///
    /// **This is the point of the whole change**, and the test above is its
    /// other half: one surface age, one diffusivity, and whether a crater
    /// survives depends entirely on how big it is. Earth's crater record is a
    /// preserved subset rather than a census, which is the question
    /// `DECISIONS.md` §7l left open.
    #[test]
    fn the_same_age_erases_small_craters_and_spares_large_ones() {
        // Protects: the inverse-square degradation law's actual point --
        // at one surface age, kilometre-scale craters are nearly erased
        // while larger ones on the same map are not.
        let (young, _) = stamp_probe(8.0, true, 1.0);
        let (old, _) = stamp_probe(8.0, true, 4000.0);
        assert!(relief(&young) > 1.0, "the young probe stamped nothing to erase");
        let ratio = relief(&old) / relief(&young);
        assert!(
            ratio < 0.05,
            "kilometre-scale craters should be all but gone after 4000 Myr, {ratio} survived"
        );
    }

    /// Protects: **Golden safety.** The reference has no degradation term, so the
    /// reference path must ignore `surface_age_myr` entirely — bit for bit,
    /// which is what keeps `golden_parity_volc_craters`, `golden_parity_carve`,
    /// `golden_parity_pipeline` and the 16 `cartalith-civ` suites untouched.
    #[test]
    fn the_reference_path_ignores_the_surface_age() {
        // Protects: golden safety -- the reference path (physical_model
        // false) is byte-identical across surface ages, which is what
        // keeps the crater golden suites untouched.
        let (a, a_impact) = stamp_probe(128.0, false, 1.0);
        let (b, b_impact) = stamp_probe(128.0, false, 4000.0);
        assert_eq!(a, b, "physical_model: false must be byte-identical at any surface age");
        assert_eq!(a_impact, b_impact);
        assert!(a.iter().any(|&v| v != 0.5), "the reference probe stamped nothing");
    }
}

/// GF-1: the volcano trace records the edifice that won each cell's
/// `volcanic_field` max, and recording changes neither output.
#[cfg(test)]
mod volcano_trace_tests {
    use super::*;

    /// Protects: recording a VolcanoTrace changes neither the height
    /// field nor volcanic_field, and each cell's recorded winner is
    /// whichever edifice actually raised volcanic_field's max there.
    #[test]
    fn trace_keeps_the_max_winner_and_moves_no_output() {
        let (gw, gh) = (64usize, 64usize);
        let run = |traced: bool| {
            let mut field = vec![0.3f32; gw * gh];
            let mut volc = vec![0f32; gw * gh];
            let mut trace = VolcanoTrace::new(gw * gh);
            let mut t = traced.then_some(&mut trace);
            // A big young edifice, then a small old one overlapping its flank.
            stamp_one_volcano(gw, gh, Some(&mut field), &mut volc, 4000.0, 32.0, 32.0, 10.0, 2000.0, 0.0, None, None,
                VolcanicSetting::Arc, t.as_deref_mut(), false, None, false, false, false);
            stamp_one_volcano(gw, gh, Some(&mut field), &mut volc, 4000.0, 38.0, 32.0, 4.0, 500.0, 0.9, None, None,
                VolcanicSetting::Hotspot, t.as_deref_mut(), false, None, false, false, false);
            (field, volc, trace)
        };
        let (f0, v0, _) = run(false);
        let (f1, v1, tr) = run(true);
        assert_eq!(f0.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), f1.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        assert_eq!(v0.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), v1.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        assert_eq!(tr.edifices.len(), 2);
        assert_eq!(tr.edifices[1].setting, VolcanicSetting::Hotspot);
        // (36, 32): the first scores (1 - 0.4) * 1 = 0.6, the second
        // (1 - 0.5) * 0.1 = 0.05 -- the first keeps it.
        assert_eq!(tr.winner[32 * gw + 36], 0);
        // (38, 32), the second's summit: first 0.4, second 1 * 0.1 = 0.1.
        assert_eq!(tr.winner[32 * gw + 38], 0);
        // (41, 32): outside the first (d 9 < 10: 0.1), second (d 3 / 4: 0.025).
        assert_eq!(tr.winner[32 * gw + 41], 0);
        // (43, 32): d 11 from the first (radius 10), d 5 from the second
        // (radius 4) -- inside neither, so no winner.
        assert_eq!(tr.winner[32 * gw + 43], VolcanoTrace::NONE);
        assert!(tr.winner_at(32 * gw + 43).is_none());
        // An isolated edifice wins its own summit and carries its setting.
        let mut field = vec![0.3f32; gw * gh];
        let mut volc = vec![0f32; gw * gh];
        let mut t2 = VolcanoTrace::new(gw * gh);
        stamp_one_volcano(gw, gh, Some(&mut field), &mut volc, 4000.0, 10.0, 10.0, 4.0, 500.0, 0.5, None, None,
            VolcanicSetting::Rift, Some(&mut t2), false, None, false, false, false);
        assert_eq!(t2.winner_at(10 * gw + 10).map(|e| e.setting), Some(VolcanicSetting::Rift));
    }

    /// Protects: Ruling IU item 4's `bare` stamp records the row and touches
    /// nothing else (no height, no `volcanic_field`, no trace winner), and
    /// `cinder_floor_culled`'s line is exactly a 2 km cell (a 5 km floor is
    /// kept, strictly over it culled) -- literals, not the constant.
    /// MUTATION: `>` to `>=` in `cinder_floor_culled` turns the 2.0 case red.
    #[test]
    fn a_bare_stamp_records_the_row_only() {
        let (gw, gh) = (64usize, 64usize);
        let (mut field, mut volc) = (vec![0.5f32; gw * gh], vec![0f32; gw * gh]);
        let mut t = VolcanoTrace::new(gw * gh);
        stamp_one_volcano(gw, gh, Some(&mut field), &mut volc, 4000.0, 32.0, 32.0, 6.0, 500.0, 0.1,
            Some(EdificeKind::Cinder), None, VolcanicSetting::Arc, Some(&mut t), false, None, true, false, false);
        assert_eq!(t.edifices.len(), 1, "the row is kept");
        assert_eq!((t.edifices[0].cx, t.edifices[0].r, t.edifices[0].kind), (32.0, 6.0, Some(EdificeKind::Cinder)));
        assert!(field.iter().all(|&v| v == 0.5), "no height");
        assert!(volc.iter().all(|&v| v == 0.0), "no volcanic_field claim");
        assert!(t.winner.iter().all(|&w| w == VolcanoTrace::NONE), "no winner");
        assert!(!cinder_floor_culled(2.0) && cinder_floor_culled(2.001) && !cinder_floor_culled(1.46) && cinder_floor_culled(19.6));
    }
}

/// Tests of the `soft_top` option of the volcano stamp (H2, Ruling CU item 1).
#[cfg(test)]
mod orogen_soft_top_tests {
    use super::*;

    /// Protects: H2's stamp half (`soft_top`, Ruling CU item 1). On ground at
    /// 0.95 a 3 000 m reference cone rises past 1: with `soft_top` off its
    /// summit is clipped to exactly 1.0 (the reference); on, the stamp keeps
    /// what it adds above 1 for `orogen::soft_ceiling` to saturate later, and
    /// every cell below 1 is the same either way.
    #[test]
    fn soft_top_keeps_the_summit_the_clip_cuts() {
        let (gw, gh) = (48usize, 48usize);
        let run = |soft: bool| {
            let mut field = vec![0.95f32; gw * gh];
            let mut volc = vec![0f32; gw * gh];
            stamp_one_volcano(gw, gh, Some(&mut field), &mut volc, 4000.0, 24.0, 24.0, 10.0, 3000.0, 0.0, None, None, VolcanicSetting::Arc, None, soft, None, false, false, false);
            field
        };
        let (clip, soft) = (run(false), run(true));
        let max = |f: &[f32]| f.iter().copied().fold(f32::MIN, f32::max);
        assert_eq!(max(&clip), 1.0);
        assert!(max(&soft) > 1.2, "{}", max(&soft));
        for (a, b) in clip.iter().zip(&soft) {
            if *b <= 1.0 {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
    }

    /// Protects: the grey-bar fix (`stamp_one_crater`'s `soft_top`, owner
    /// 2026-12-21; seed 4242, Earth-like, 800 km,
    /// `cartalith-native/docs/evidence/volcano-bar-4242-2026-12-21/README.md`).
    /// A crater whose square window lies on a soft-top summit at 1.1 (the
    /// volcano flank there measured up to 1.1426 before the craters) must leave
    /// every cell it never reached (`t >= 1.25`, the window's corners) at its
    /// value above 1, where the reference clamp flattened them to exactly 1.0;
    /// with `soft_top` off the reference clamp is kept, corners at 1.0. On
    /// ground at 0.0 the bowl's undershoot is still clamped to 0 with it on.
    /// Named mutant: `if soft_top {` -> `if false {` (the unconditional
    /// reference clamp) turns this red.
    #[test]
    fn crater_soft_top_keeps_the_ground_it_never_touched() {
        let (gw, gh) = (48usize, 48usize);
        let (cx, cy, r) = (24.0f64, 24.0f64, 10.0f64);
        let run = |base: f32, soft: bool| {
            let mut field = vec![base; gw * gh];
            let mut impact = vec![0f32; gw * gh];
            stamp_one_crater(gw, gh, &mut field, &mut impact, cx, cy, r, false, false, &crater_age::CraterForm::by_size(r, 0.0, None), soft, false);
            field
        };
        let (clip, soft) = (run(1.1, false), run(1.1, true));
        // The window's corner (cx - 1.3 r, cy - 1.3 r) = (11, 11): t = 1.84, untouched.
        let corner = 11 * gw + 11;
        assert_eq!(clip[corner], 1.0, "reference clamp flattens the untouched corner");
        assert_eq!(soft[corner], 1.1f32, "soft top keeps the untouched corner above 1");
        let mut untouched = 0;
        for y in 0..gh {
            for x in 0..gw {
                let t = (x as f64 - cx).hypot(y as f64 - cy) / r;
                if t >= 1.25 {
                    untouched += 1;
                    assert_eq!(soft[y * gw + x], 1.1f32, "({x},{y}) t={t}");
                }
            }
        }
        assert!(untouched > 100, "the window's untouched cells were exercised: {untouched}");
        // The bowl on ground at 0 undershoots; the bottom clamp still holds.
        let low = run(0.0, true);
        assert!(low.iter().all(|&v| v >= 0.0));
        assert_eq!(low[24 * gw + 24], 0.0);
    }
}

/// Tests that the blocked vertical blur and the division-free horizontal wrap
/// are the old implementations' output bit for bit (Ruling JP).
#[cfg(test)]
mod blur_tests {
    use super::*;

    /// The old `box_h`, kept test-only: `((v % w) + w) % w` at every wrap.
    /// It must never be changed to match the new code: it is the oracle.
    /// The `needless_range_loop` allow: `x`/`y` also drive the running-sum updates, as in the originals (an enumerate
    /// rewrite is no clearer).
    #[allow(clippy::needless_range_loop)]
    fn box_h_reference(src: &[f32], dst: &mut [f32], w: usize, r: i64, wrap: bool) {
        let norm = 1.0 / (2.0 * r as f64 + 1.0);
        let wi = w as i64;
        for (dst_row, src_row) in dst.chunks_mut(w).zip(src.chunks(w)) {
            let mut acc = 0.0f64;
            for k in -r..=r {
                let idx = if wrap { (((k % wi) + wi) % wi) as usize } else { k.clamp(0, wi - 1) as usize };
                acc += src_row[idx] as f64;
            }
            for x in 0..w {
                dst_row[x] = (acc * norm) as f32;
                let xi = x as i64;
                if wrap {
                    let o = (((xi - r) % wi) + wi) % wi;
                    let i = (((xi + r + 1) % wi) + wi) % wi;
                    acc += src_row[i as usize] as f64 - src_row[o as usize] as f64;
                } else {
                    let o = (xi - r).clamp(0, wi - 1) as usize;
                    let i = (xi + r + 1).clamp(0, wi - 1) as usize;
                    acc += src_row[i] as f64 - src_row[o] as f64;
                }
            }
        }
    }

    /// The old `box_v`, kept test-only: one column a task into a column-major
    /// scratch, then a strided copy back.
    #[allow(clippy::needless_range_loop)]
    fn box_v_reference(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
        let norm = 1.0 / (2.0 * r as f64 + 1.0);
        let hi = h as i64;
        let mut cols = vec![0f32; w * h];
        for (x, col) in cols.chunks_mut(h).enumerate() {
            let mut acc = 0.0f64;
            for k in -r..=r {
                acc += src[k.clamp(0, hi - 1) as usize * w + x] as f64;
            }
            for y in 0..h {
                col[y] = (acc * norm) as f32;
                let yi = y as i64;
                let o = (yi - r).clamp(0, hi - 1) as usize;
                let i = (yi + r + 1).clamp(0, hi - 1) as usize;
                acc += src[i * w + x] as f64 - src[o * w + x] as f64;
            }
        }
        for x in 0..w {
            for y in 0..h {
                dst[y * w + x] = cols[x * h + y];
            }
        }
    }

    /// A rough field with ties, sea-level steps and a wide value range, so a
    /// rounding difference in the running sum would show: quantised noise
    /// plus a ramp, from a fixed xorshift so the test is deterministic.
    fn field(w: usize, h: usize, seed: u64) -> Vec<f32> {
        let mut s = seed | 1;
        (0..w * h)
            .map(|i| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let q = ((s >> 40) % 64) as f32 / 64.0;
                (i % w) as f32 * 0.37 - (i / w) as f32 * 0.11 + q * 5.0e3 + if s & 7 == 0 { 1.0e-3 } else { 0.0 }
            })
            .collect()
    }

    /// Equal length and every element equal bit for bit (`to_bits`), so `-0.0`
    /// against `0.0` and any last-place rounding count as different; this is the
    /// "bit for bit" the module promises, never an epsilon.
    fn same_bits(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
    }

    /// Shapes that matter to the blocking: narrower than a block, exactly one
    /// block, a ragged last block, a height below the radius, a width
    /// below it (the wrap's far path), one whole band of [`BOX_V_BAND`] rows,
    /// one row more, and three bands with a short last one.
    const SHAPES: [(usize, usize); 11] =
        [(1, 1), (5, 3), (15, 9), (16, 16), (17, 9), (33, 40), (64, 7), (97, 61), (17, 64), (5, 65), (33, 150)];

    /// Protects: `box_v` (blocked) writes the old column-at-a-time `box_v`'s
    /// bits on every shape and radius, including a last block narrower than 16
    /// and radii past the grid's height. A mutant that sizes the last block as
    /// a full one, or shares an accumulator between lanes, fails here.
    #[test]
    fn box_v_matches_the_column_at_a_time_form() {
        for (si, &(w, h)) in SHAPES.iter().enumerate() {
            let src = field(w, h, 0x9E37_79B9 + si as u64);
            for r in [1i64, 2, 8, 20] {
                let (mut a, mut b) = (vec![0f32; w * h], vec![0f32; w * h]);
                box_v(&src, &mut a, w, h, r);
                box_v_reference(&src, &mut b, w, h, r);
                assert!(same_bits(&a, &b), "box_v differs at {w}x{h} r {r}");
            }
        }
    }

    /// Protects: `box_h` with the division-free wrap writes the old
    /// expression's bits with wrap on and off, including a radius wider than
    /// the row (the helper's far path). A mutant that moves either window end
    /// by one column fails here.
    #[test]
    fn box_h_matches_the_division_form() {
        for (si, &(w, h)) in SHAPES.iter().enumerate() {
            let src = field(w, h, 0xC0FF_EE00 + si as u64);
            for r in [1i64, 2, 8, 20] {
                for wrap in [false, true] {
                    let (mut a, mut b) = (vec![0f32; w * h], vec![0f32; w * h]);
                    box_h(&src, &mut a, w, h, r, wrap);
                    box_h_reference(&src, &mut b, w, r, wrap);
                    assert!(same_bits(&a, &b), "box_h differs at {w}x{h} r {r} wrap {wrap}");
                }
            }
        }
    }

    /// The map renderer's own `box_h` (`cartalith-render`'s `render.rs`) until step X1 of `REFACTOR_PLAN.md`, kept
    /// test-only as the oracle, its rows in turn instead of in parallel. It must never be changed to follow the
    /// shared one.
    fn old_render_box_h(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64, wrap: bool) {
        let norm = 1.0 / (2 * r + 1) as f64;
        dst[..w * h].chunks_mut(w).enumerate().for_each(|(y, drow)| {
            let row = y * w;
            let mut acc = 0.0f64;
            let idx = |k: i64| -> usize {
                if wrap {
                    (((k % w as i64) + w as i64) % w as i64) as usize
                } else {
                    k.clamp(0, w as i64 - 1) as usize
                }
            };
            for k in -r..=r {
                acc += src[row + idx(k)] as f64;
            }
            for (x, d) in drow.iter_mut().enumerate() {
                *d = (acc * norm) as f32;
                let o = idx(x as i64 - r);
                let i = idx(x as i64 + r + 1);
                acc += src[row + i] as f64 - src[row + o] as f64;
            }
        });
    }

    /// The map renderer's own `box_v` until step X1, serial as it was; as [`old_render_box_h`].
    fn old_render_box_v(src: &[f32], dst: &mut [f32], w: usize, h: usize, r: i64) {
        let norm = 1.0 / (2 * r + 1) as f64;
        let clamp_y = |k: i64| -> usize { k.clamp(0, h as i64 - 1) as usize };
        for x in 0..w {
            let mut acc = 0.0f64;
            for k in -r..=r {
                acc += src[clamp_y(k) * w + x] as f64;
            }
            for y in 0..h {
                dst[y * w + x] = (acc * norm) as f32;
                let o = clamp_y(y as i64 - r);
                let i = clamp_y(y as i64 + r + 1);
                acc += src[i * w + x] as f64 - src[o * w + x] as f64;
            }
        }
    }

    /// Protects: [`box_h`] and [`box_v`] give the map renderer the bits of the two it had, on every shape, at radii
    /// from one cell to wider than the grid, wrapped and not, on a field of numbers and on one that also holds `-0.0`,
    /// NaN and both infinities (there "equal" is NaN in both). 55 shapes and radii.
    #[test]
    fn the_shared_box_passes_are_the_renderers() {
        let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()));
        for (si, &(w, h)) in SHAPES.iter().enumerate() {
            let plain = field(w, h, 0x5EA_0000 + si as u64);
            let mut odd = plain.clone();
            odd[w * h / 3] = f32::NAN;
            odd[w * h / 2] = f32::INFINITY;
            odd[w * h - 1] = f32::NEG_INFINITY;
            odd[0] = -0.0;
            for r in [1i64, 2, 8, 20, 70] {
                for src in [&plain, &odd] {
                    let (mut a, mut b) = (vec![7f32; w * h], vec![9f32; w * h]);
                    for wrap in [false, true] {
                        box_h(src, &mut a, w, h, r, wrap);
                        old_render_box_h(src, &mut b, w, h, r, wrap);
                        assert!(same(&a, &b), "box_h differs at {w}x{h} r {r} wrap {wrap}");
                    }
                    box_v(src, &mut a, w, h, r);
                    old_render_box_v(src, &mut b, w, h, r);
                    assert!(same(&a, &b), "box_v differs at {w}x{h} r {r}");
                }
            }
        }
    }

    /// Protects: [`smooth_orogeny`] through [`blur_once`] gives the bits of its own two passes until step X1 of
    /// `REFACTOR_PLAN.md` (they started from a copy of the field, not from zeros), wrapped and not, at the default
    /// radius (`blur_r` 0), a radius of one cell and a wide one. 66 cases.
    #[test]
    fn the_one_pass_blur_is_the_orogeny_smoothing_it_replaced() {
        for (si, &(w, h)) in SHAPES.iter().enumerate() {
            let u = field(w, h, 0x0E0_6E00 + si as u64);
            for blur_r in [0.0f64, 1.0, 60.0] {
                for wrap in [false, true] {
                    let r = (js_round((if blur_r == 0.0 { 18.0 } else { blur_r }) * 0.16) as i64).max(1);
                    let mut tmp = vec![0f32; w * h];
                    let mut out = u.to_vec();
                    box_h(&out, &mut tmp, w, h, r, wrap);
                    box_v(&tmp, &mut out, w, h, r);
                    assert!(same_bits(&smooth_orogeny(&u, w, h, blur_r, wrap), &out), "smooth_orogeny differs at {w}x{h} r {blur_r} wrap {wrap}");
                }
            }
        }
    }

    /// Protects: `gauss_blur` as a whole (three H+V passes, the radius
    /// rounding, wrap on and off) equals the same three passes built from the
    /// old two functions, which is the form the golden tests also hold it to.
    #[test]
    fn gauss_blur_matches_the_old_passes() {
        for (si, &(w, h)) in SHAPES.iter().enumerate() {
            let src = field(w, h, 0xABCD_0000 + si as u64);
            for r in [1.0f64, 3.0, 12.0, 30.0] {
                for wrap in [false, true] {
                    let pr = js_round(r / 1.6).max(1.0) as i64;
                    let mut a = src.clone();
                    let mut b = vec![0f32; src.len()];
                    for _ in 0..3 {
                        box_h_reference(&a, &mut b, w, pr, wrap);
                        box_v_reference(&b, &mut a, w, h, pr);
                    }
                    assert!(same_bits(&gauss_blur(&src, r, w, h, wrap), &a), "gauss_blur differs at {w}x{h} r {r} wrap {wrap}");
                }
            }
        }
    }
}
