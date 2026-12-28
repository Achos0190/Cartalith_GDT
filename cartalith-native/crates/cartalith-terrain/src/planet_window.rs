//! **BR-1: a region map is a window onto a planet's plates** (owner Ruling KC D1, 2026-12-13: *"Window onto a
//! planet"*; `MOUNTAIN_BELT_REALISM_STUDY.md` section 6 cause C2 and section 7.1, BR-1 (a)).
//!
//! **What.** Under World Structure, a region map (one that does not wrap, narrower than [`PLANET_KM`]) takes its
//! plates from a planet-scale layout instead of scattering the archetype's whole plate count inside its own
//! rectangle. The plate count is laid out over a 40 075 km planet ([`planet_plates`]); the map is placed on that
//! planet as a window, centred near a converging margin ([`window_centre`]); and every map cell takes the plate
//! nearest its warped planet position ([`window_plates`]). An 800 km map then sees the one or two margins that cross
//! it, as long arcs, where it used to hold a planet's whole network (21-27 junctions in 800 x 512 km, 250 to 1 300
//! times Earth's density; study section 5.2).
//!
//! **Why.** The study traced the port's belts drawn as polygon outlines with T-junctions to this (cause C2,
//! measured): `build_plates` takes no kilometres, so the plate count was the same at 800 km as at 40 075 km. Real
//! belts cross an 800 km window as one arc (study section 2.2), and a real belt width needs a margin several belt
//! widths long.
//!
//! **Crust.** A window is far smaller than a plate, so the crust cannot be one value per plate the way
//! `build_plates`' World Structure branch gives each of its plates one: a plate under half the map would make that
//! half all continent or all ocean, and the archetype's land share (`apply_world_structure_sea_level`) would then
//! flood or drain it. In a window the crust is set per cell ([`window_crust`]): the region's own continentality
//! field, pulled toward each planet plate's own crust (its `base`, `build_plates`' draw), and re-cut so the
//! archetype's land share plus a shelf ([`CONTINENT_PER_LAND`]) is continental on every map. Where an oceanic plate meets a continental one the coast is
//! pulled to the margin, so ocean-continent subduction survives; a margin is then typed by the crust on its two
//! sides where it runs ([`crate::compute_stress_typed`]), and erosion resistance reads the same crust
//! ([`resistance_from_crust`]).
//!
//! **Coast.** The continentality field is smooth below about a hundred kilometres (three octaves of value noise across
//! the map) and the plate-base blur smooths everything below a few cells, so the first BR-1 coasts were the level
//! sets of a smooth ramp: blobs and lozenge-shaped seas, box-counting dimension 1.01-1.08 where eight real coasts
//! measure 1.01-1.27, most of them above 1.14 (`cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`). Two things make a window's coast a
//! coast ([`window_crust`]): the continentality field is read through the margins' own fine warp, so the crust's
//! outline bends at 320 to 20 km instead of following a lozenge; and fractal relief ([`coast_detail_km`]) is laid on
//! the continental margin after the blur, so capes, inlets and islands form at every scale down to two cells, and
//! nowhere else (it fades out inland and in the deep ocean).
//!
//! **Must never.** Run for a world map (`world`), whose plates stay `build_plates`' and `assign_plates`' byte for
//! byte ([`applies`]). Let the grid's resolution decide where a margin falls: the planet and the window are in
//! kilometres and the grid only samples them at cell centres, so the New World preview and the peak law's proxy grid
//! see the same window as the full map (`the_window_is_the_same_window_at_any_resolution`).

use cartalith_jsmath::{js_cos, js_pow, js_round, js_sin};
use cartalith_noise::{pfbm, pvnoise, vnoise};
use cartalith_rng::Mulberry32;
use rayon::prelude::*;

use crate::{assign_plates, btype, build_plates, classify_boundary, compute_warp, crust_base, stress_edge, Plate};

/// The planet's circumference, km: Earth's equator (40 075.017 km, WGS 84), the width of the world maps the app
/// makes at its planet extent. A map at least this wide is the whole planet and never a window ([`applies`]).
pub const PLANET_KM: f64 = 40_075.0;

/// The planet layout's grid, cells (78.3 km a cell). Lloyd relaxation ([`build_plates`]) and the choice of the
/// window's margin ([`window_centre`]) run on it; a map cell's plate never does (it is found at the cell's own planet
/// position). 2:1, the world map's own aspect (the app's planet is 2 048 x 1 024). Labelled judgement: the size only
/// moves where Lloyd settles a centre (its grid dependence, as `collision_energy_cm_yr`'s proxy grid notes), and at
/// this size the relaxation costs `PLANET_GW * PLANET_GH * plates * lloyd` distance tests (2.1 M at 16 plates and one
/// iteration).
pub const PLANET_GW: usize = 512;
/// See [`PLANET_GW`].
pub const PLANET_GH: usize = 256;

/// The share of the planet's rows above and below the band a window's margin is chosen from: a sixth each way keeps
/// the choice within 60 degrees of the equator, the band the study measured Earth's belts in (study section 5.3).
/// Labelled judgement: the planet is drawn equirectangular, so a window far poleward would be a stretched slice.
const POLAR_SHARE: f64 = 1.0 / 6.0;

/// How far the window's centre may sit from the margin point it was placed on, as a share of the window's shorter
/// side, so the belt is not always in the middle of the map. Labelled judgement: at 0.3 the margin point stays at
/// least a fifth of the shorter side inside the map whatever the direction.
pub const WINDOW_OFFSET_SHARE: f64 = 0.3;

/// The window placement's own random stream, `seed ^ WINDOW_SALT`, so it draws nothing from `build_plates`' stream.
/// An arbitrary constant.
const WINDOW_SALT: u32 = 0x8a1e_7b41;

/// Spacing of the lattice the margins' warp is evaluated on, km, at the least (see [`WarpLattice`]): a quarter of the
/// finest [`FINE_WARP_LAMBDA_KM`] octave, so that octave is drawn with four nodes to its wavelength. Labelled
/// judgement.
const WARP_LATTICE_KM: f64 = 4.0;
/// The most lattice nodes across the map's width: the spacing grows past [`WARP_LATTICE_KM`] on a map wider than
/// 4 096 km so the lattice stays near a million nodes (a 39 000 km map: 38 km), and the fine octaves shorter than
/// four spacings are left out ([`fine_warp_km`]), as a cell could not show them. Labelled judgement.
const WARP_LATTICE_MAX_ACROSS: f64 = 1024.0;

/// The margins' own sinuosity below the planet warp's scale: each octave of [`fine_warp_km`] moves a cell's planet
/// position by up to this share of its wavelength, along x and along y. The planet warp (`compute_warp`'s world
/// branch on the planet grid) bends a margin only over wavelengths of 417 km and more, so on an 800 km map a margin
/// was a ruler line (the first BR-1 frames, 2026-12-13); real plate margins bend at every scale down to tens of km
/// (the Himalayan front's syntaxes, the Fars arc's salients). Labelled judgement, 0.2: the 320 km octave swings a
/// margin by up to 64 km, the 20 km one by 4 km; self-similar, so a margin reads alike at every zoom.
const FINE_WARP_K: f64 = 0.2;
/// The fine warp's octave wavelengths, km: 320 (below the planet warp's 417) halving to 20 (about 50 cells of an
/// 800 km map). Each is rounded to divide the planet's circumference, so the warp wraps round the planet as the
/// planet warp does. Labelled judgement.
const FINE_WARP_LAMBDA_KM: [f64; 5] = [320.0, 160.0, 80.0, 40.0, 20.0];
/// Seed offset of the fine warp's octaves (two noise fields each, x and y), clear of the planet warp's +17, +101,
/// +213 and +331. An arbitrary constant.
const FINE_WARP_SEED: i32 = 7919;

/// How far a planet plate's own crust (its `base`, in `±[0.55, 1]`) pulls the region's continentality (in
/// `[-1, 1]`) before the field is re-cut ([`window_crust`]). At 0.5 a plate edge where an oceanic plate meets a
/// continental one steps the field by 0.55 to 1.0, so the coast mostly follows that margin (the Andes' arrangement)
/// while the region's own field still draws coasts, gulfs and islands inside a plate. Labelled judgement; at 0 the
/// coast ignores the margins and ocean-continent subduction almost vanishes (adjacent cells nearly always share a
/// crust type), which the BR-1 evidence ablates (`cartalith-native/docs/evidence/mountain-belt-br1-2026-12-13/`).
pub const PLATE_CRUST_PULL: f64 = 0.5;

/// Continental crust per unit of land: Earth's continents, shelves and slopes included, are 210.4 million km^2, 41 %
/// of the surface, and 30.6 % of that area is under the sea (Cogley 1984, *Continental margins and the extent and
/// number of the continents*, Reviews of Geophysics 22(2), 101-122), so continental crust is `1 / (1 - 0.306)` times
/// the land. [`window_crust`] makes this share of a window continental, so the sea level the archetype's land share
/// sets (`apply_world_structure_sea_level`) cuts through continental crust and leaves a shelf. Measured, 2026-12-13
/// (the BR-1 evidence, section 3; five seeds): with the crust's share equal to the land share the coast fell on the
/// crust's step and land started high (land p10 120-429 m at 800 km, 370-1 060 m at 12 800 km; land median 336-765
/// and 661-1 656 m); with the shelf, p10 19-99 and 40-74 m (coastal plains) and median 199-548 and 406-722 m, about
/// the 420.5 m Earth median the hypsometry remap aims at.
pub const CONTINENT_PER_LAND: f64 = 1.0 / (1.0 - 0.306);

/// Seed offset of the warp the continentality field is read through ([`window_crust`]), so the crust's outline does
/// not bend in step with the margins (it is the same octaves, [`fine_warp_km`], on its own noise). An arbitrary
/// constant.
const CRUST_WARP_SEED: i32 = 733;

/// The coast detail's top octave, km: [`coast_detail_km`] runs from here down to two cells. Labelled judgement: below
/// the fine warp's 320 km top, so the warp bends the outline and the detail roughens it; the continentality field's
/// own finest octave is about 120 km on an 800 km map.
const COAST_DETAIL_TOP_KM: f64 = 160.0;
/// The coast detail's top-octave amplitude, in the continentality field's units (`[-1, 1]`, before [`window_crust`]'s
/// re-cut and scale). Labelled judgement, measured 2026-12-13 on five seeds at 800 and 3 200 km (the coast-detail
/// evidence, sections 2 and 4): 0.3 puts the coast's box-counting dimension at 1.05-1.18 at 800 km and 1.17-1.24 at
/// 3 200 km, inside the 1.01-1.27 the same ruler reads on eight real coasts at 800 km, against 1.00-1.10 before BR-1
/// and 1.01-1.08 with BR-1 alone. 0.4 moved it by under 0.02 and added shoals.
pub const COAST_DETAIL_K: f64 = 0.3;
/// The coast detail's Hurst exponent: each octave's amplitude is `2^-H` of the one above, so the fine octaves carry
/// more of the relief than `fbm`'s halving (`H` = 1, whose level sets are smooth curves). Labelled judgement: at 0.6
/// the 800 km dimension read 1.04-1.10 on three seeds, about 0.02 under 0.5's; 0.5 is Brownian relief, and the
/// smooth continental ramp the coast sits on keeps the measured dimension well under Brownian's 1.5.
const COAST_DETAIL_H: f64 = 0.5;
/// How far the coast detail reaches from the coast, in crust units (the window's crust is in `[-1, 1]`, continental
/// from 0): full at the coast's own crust level, fading linearly to nothing this far inland or seaward. Labelled
/// judgement: without the fade the detail pitted flat interiors with sea-level holes and mottled the ocean floor (the
/// evidence's section 4); a fade of 0.1 inland (full seaward) gave 1.05-1.10 at 800 km.
const COAST_DETAIL_BAND: f64 = 0.4;
/// Seed offset of the coast detail's octaves. An arbitrary constant, clear of [`FINE_WARP_SEED`]'s.
const COAST_DETAIL_SEED: i32 = 6007;

/// Fractal relief at a map position in km, in the continentality field's units: octaves of value noise from
/// [`COAST_DETAIL_TOP_KM`] halving down to `min_lambda_km`, the top one [`COAST_DETAIL_K`] in amplitude, each next one
/// `2^-H` of the one above ([`COAST_DETAIL_H`]). Mean zero.
fn coast_detail_km(x_km: f64, y_km: f64, seed: i32, min_lambda_km: f64) -> f64 {
    let (mut lambda, mut amp, mut sum, mut o) = (COAST_DETAIL_TOP_KM, COAST_DETAIL_K, 0.0, 0);
    let fall = js_pow(0.5f64, COAST_DETAIL_H);
    while lambda >= min_lambda_km {
        sum += amp * (vnoise(x_km / lambda, y_km / lambda, seed.wrapping_add(COAST_DETAIL_SEED + o)) * 2.0 - 1.0);
        lambda *= 0.5;
        amp *= fall;
        o += 1;
    }
    sum
}

/// Bilinear read of a row-major `gw`-wide field at fractional cell `(fx, fy)`, clamped to the field.
///
/// Not [`crate::bil_c`] (REFACTOR_PLAN.md D-9): at the last column and row this one weighs the cell before the edge by
/// zero instead of reading the edge cell twice. Equal for finite fields, another value beside an infinity or a NaN.
fn bilinear(f: &[f32], gw: usize, fx: f64, fy: f64) -> f64 {
    let gh = f.len() / gw;
    let (fx, fy) = (fx.clamp(0.0, (gw - 1) as f64), fy.clamp(0.0, (gh - 1) as f64));
    let (x0, y0) = ((fx as usize).min(gw.saturating_sub(2)), (fy as usize).min(gh.saturating_sub(2)));
    let (x1, y1) = ((x0 + 1).min(gw - 1), (y0 + 1).min(gh - 1));
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let v = |x: usize, y: usize| f[y * gw + x] as f64;
    (v(x0, y0) * (1.0 - tx) + v(x1, y0) * tx) * (1.0 - ty) + (v(x0, y1) * (1.0 - tx) + v(x1, y1) * tx) * ty
}

/// Whether a map is a window onto the planet: it does not wrap and is narrower than the planet. A world map, or a
/// map with no width, is the whole planet (the `build_plates` path).
#[must_use]
pub fn applies(world: bool, map_width_km: f64) -> bool {
    !world && map_width_km > 0.0 && map_width_km < PLANET_KM
}

/// Kilometres per planet-grid cell.
fn planet_cell_km() -> f64 {
    PLANET_KM / PLANET_GW as f64
}

/// The shorter way round the planet from one x to another, in planet cells (`assign_plates`' world wrap).
fn wrap_dx(dx: f64) -> f64 {
    let pw = PLANET_GW as f64;
    dx - js_round(dx / pw) * pw
}

/// The planet's plates, in planet-grid cells: `build_plates` on the planet grid, wrapped in x, with no World
/// Structure reclassification, so each keeps its own draw of crust (`base`; 45 % oceanic, the reference's classic
/// rule). `n` is the archetype's plate count, now a count for the planet.
#[must_use]
pub fn planet_plates(seed: i32, n: usize, lloyd: usize) -> Vec<Plate> {
    build_plates(PLANET_GW, PLANET_GH, seed as u32, n, lloyd, true, None)
}

/// The planet's warp amplitude in planet cells, `compute_warp`'s `warp * 0.18 * gw` on the planet grid, or `None`
/// where `compute_warp` itself returns none (below half a cell).
fn planet_warp_amp(warp: f64) -> Option<f64> {
    let amp = warp * 0.18 * PLANET_GW as f64;
    (amp >= 0.5).then_some(amp)
}

/// The planet's warp at a fractional planet position, in planet cells: `compute_warp`'s own world-branch formula
/// (`wf = 3 / gw`, periodic in x with period 3, domain-warped once) evaluated off the grid, so a map cell's margin
/// does not snap to the 78 km planet grid. Equal to `compute_warp(PLANET_GW, PLANET_GH, ..)` at whole cells but for
/// that function's `f32` store.
fn planet_warp_at(px: f64, py: f64, seed: i32, amp: f64) -> (f64, f64) {
    let wf = 3.0 / PLANET_GW as f64;
    let (xf, yf) = (px.rem_euclid(PLANET_GW as f64) * wf, py * wf);
    let qx = pfbm(xf, yf, seed + 17, 3);
    let qy = pfbm(xf, yf, seed + 101, 3);
    let wx = pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 213, 3) - 0.5;
    let wy = pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 331, 3) - 0.5;
    (wx * 2.0 * amp, wy * 2.0 * amp)
}

/// The fine warp at a planet position in km (x unwrapped), in km: [`FINE_WARP_LAMBDA_KM`]'s octaves of value noise,
/// each wrapping round the planet, each moving the position by up to [`FINE_WARP_K`] of its wavelength; octaves
/// shorter than `min_lambda_km` are left out (a coarse grid cannot show them, and leaving them out keeps every grid
/// of one map on the same warp: `min_lambda_km` depends on the map's width only).
fn fine_warp_km(x_km: f64, y_km: f64, seed: i32, min_lambda_km: f64) -> (f64, f64) {
    let (mut dx, mut dy) = (0.0, 0.0);
    for (o, &lambda) in FINE_WARP_LAMBDA_KM.iter().enumerate() {
        if lambda < min_lambda_km {
            break;
        }
        let period = js_round(PLANET_KM / lambda);
        let lambda = PLANET_KM / period;
        let s = seed.wrapping_add(FINE_WARP_SEED + 2 * o as i32);
        let (u, v) = (x_km / lambda, y_km / lambda);
        dx += FINE_WARP_K * lambda * (pvnoise(u, v, s, period as i32) * 2.0 - 1.0);
        dy += FINE_WARP_K * lambda * (pvnoise(u, v, s + 1, period as i32) * 2.0 - 1.0);
    }
    (dx, dy)
}

/// The margins' warp (the planet's, [`planet_warp_at`], plus the fine one, [`fine_warp_km`]) evaluated on a lattice
/// in planet coordinates over the window and read bilinearly: 24 to 34 noise samples a node instead of a cell (an
/// 8 192-wide map has 67 M cells). The nodes sit at whole multiples of the spacing on the planet, and the spacing
/// depends on the map's width in km only, so every grid of one map reads the same lattice.
struct WarpLattice {
    x0: f64,
    y0: f64,
    step: f64,
    nx: usize,
    ny: usize,
    w: Vec<(f64, f64)>,
}

impl WarpLattice {
    /// The lattice covering planet x in `[px0, px1]` and y in `[py0, py1]` (planet cells, x unwrapped), `step`
    /// planet cells apart; `amp` is the planet warp's amplitude (`None`: no planet warp, the fine warp alone).
    fn new(px0: f64, px1: f64, py0: f64, py1: f64, step: f64, seed: i32, amp: Option<f64>) -> Self {
        let (ix0, iy0) = ((px0 / step).floor(), (py0 / step).floor());
        let nx = ((px1 / step).ceil() - ix0) as usize + 2;
        let ny = ((py1 / step).ceil() - iy0) as usize + 2;
        let (x0, y0) = (ix0 * step, iy0 * step);
        let ckm = planet_cell_km();
        let min_lambda_km = 4.0 * step * ckm;
        let mut w = vec![(0.0, 0.0); nx * ny];
        w.par_chunks_mut(nx).enumerate().for_each(|(j, row)| {
            for (i, out) in row.iter_mut().enumerate() {
                let (px, py) = (x0 + i as f64 * step, y0 + j as f64 * step);
                let (ax, ay) = amp.map_or((0.0, 0.0), |a| planet_warp_at(px, py, seed, a));
                let (fx, fy) = fine_warp_km(px * ckm, py * ckm, seed, min_lambda_km);
                *out = (ax + fx / ckm, ay + fy / ckm);
            }
        });
        Self { x0, y0, step, nx, ny, w }
    }

    /// The warp at a planet position inside the lattice, bilinear between its four nodes.
    fn at(&self, px: f64, py: f64) -> (f64, f64) {
        let fx = ((px - self.x0) / self.step).clamp(0.0, (self.nx - 1) as f64);
        let fy = ((py - self.y0) / self.step).clamp(0.0, (self.ny - 1) as f64);
        let (i, j) = ((fx as usize).min(self.nx - 2), (fy as usize).min(self.ny - 2));
        let (tx, ty) = (fx - i as f64, fy - j as f64);
        let k = j * self.nx + i;
        let (a, b, c, d) = (self.w[k], self.w[k + 1], self.w[k + self.nx], self.w[k + self.nx + 1]);
        let lerp = |p: f64, q: f64, t: f64| p + (q - p) * t;
        (lerp(lerp(a.0, b.0, tx), lerp(c.0, d.0, tx), ty), lerp(lerp(a.1, b.1, tx), lerp(c.1, d.1, tx), ty))
    }
}

/// The planet's plate map on the planet grid ([`PLANET_GW`] x [`PLANET_GH`], x wrapped), with the planet's warp:
/// `assign_plates` over `compute_warp`'s world branch, exactly as [`window_centre`] has always laid it out (moved here
/// unchanged on 2026-12-14 so [`planet_margins`] reads the same map; public since CB-3, whose world unit anchor reads
/// the planet's closing speeds off it, `cartalith_engine::derived_peak_m`). `planet` is in planet cells.
#[must_use]
pub fn planet_plate_map(planet: &[Plate], seed: i32, warp: f64) -> Vec<u16> {
    let (gw, gh) = (PLANET_GW, PLANET_GH);
    let grid_warp = compute_warp(gw, gh, seed, warp, true);
    let (wx, wy) = match &grid_warp {
        Some((a, b)) => (Some(a.as_slice()), Some(b.as_slice())),
        None => (None, None),
    };
    assign_plates(gw, gh, true, planet, wx, wy)
}

/// **One plate pair's boundary on the planet** (CB-2 of the causal belt pipeline, owner Rulings KK and KM;
/// `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1 stage 1, 11.2 row 1 and 11.4), read off [`planet_plate_map`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PairOnPlanet {
    /// The boundary's length, km: the planet grid's edges between the two plates times the cell, times `pi / 4`. A curve
    /// of random direction crosses a square grid's edges `4 / pi` times as often as its length in cells (Cauchy and
    /// Crofton's formula), and a warped plate boundary runs every way; a boundary laid along the grid's axes would be
    /// under-counted by that factor. The study's `L_s`: the length the summit law and the section's bound read, the
    /// same in every window cut from this planet.
    pub length_km: f64,
    /// Where the boundary meets a third plate, planet km (x east of the date line in `[0, PLANET_KM)`, y south of the
    /// north pole): the corner of every 2 x 2 block of planet cells holding three plates or more, at which the two
    /// plates share an edge. A belt plunges to nothing at these points (study section 11.4).
    pub junctions_km: Vec<(f64, f64)>,
}

/// Every plate pair's boundary on the planet, keyed `(lower id, higher id)`.
pub type PlanetMargins = std::collections::BTreeMap<(u16, u16), PairOnPlanet>;

/// **The planet's plate boundaries, pair by pair** (CB-2; see [`PairOnPlanet`]) for a window: `planet` in planet cells
/// (the window's [`planet_plates`]), laid out by [`planet_plate_map`] with the planet's warp, read by [`pair_margins`].
///
/// Why on the planet grid: a margin's summit and the bound on its section's width read the margin's own length
/// (section 11.2: "the same in every window"), and a window sees only the part of a margin that crosses it. Its ends,
/// too, may lie outside the window, and the belt must plunge toward them all the same.
///
/// Must never read a map's grid or size: two windows cut from one planet get the same answer for the same pair.
#[must_use]
pub fn planet_margins(planet: &[Plate], seed: i32, warp: f64) -> PlanetMargins {
    pair_margins(&planet_plate_map(planet, seed, warp), PLANET_GW, PLANET_GH, planet_cell_km())
}

/// **Every plate pair's boundary on a wrapping plate map** `id` (`gw` x `gh`, x wrapped, `cell_km` a cell): the
/// lengths and junctions of [`PairOnPlanet`], in the map's km from its top-left corner. [`planet_margins`] reads the
/// planet grid with it; a world map, which is the planet, reads its own plate map with it.
#[must_use]
pub fn pair_margins(id: &[u16], gw: usize, gh: usize, ckm: f64) -> PlanetMargins {
    let mut out = PlanetMargins::new();
    let key = |a: u16, b: u16| (a.min(b), a.max(b));
    for y in 0..gh {
        for x in 0..gw {
            let (tl, tr) = (id[y * gw + x], id[y * gw + (x + 1) % gw]);
            if tl != tr {
                out.entry(key(tl, tr)).or_default().length_km += 1.0;
            }
            if y + 1 == gh {
                continue;
            }
            let (bl, br) = (id[(y + 1) * gw + x], id[(y + 1) * gw + (x + 1) % gw]);
            if tl != bl {
                out.entry(key(tl, bl)).or_default().length_km += 1.0;
            }
            // The 2 x 2 block with (x, y) at its top left: three plates or more meet at its centre, which is a junction
            // of every pair sharing an edge inside the block.
            let mut seen = [tl, tr, bl, br];
            seen.sort_unstable();
            let distinct = 1 + seen.windows(2).filter(|w| w[0] != w[1]).count();
            if distinct >= 3 {
                let at = (((x + 1) % gw) as f64 * ckm, (y + 1) as f64 * ckm);
                for (p, q) in [(tl, tr), (tl, bl), (tr, br), (bl, br)] {
                    if p != q {
                        let j = &mut out.entry(key(p, q)).or_default().junctions_km;
                        if j.last() != Some(&at) {
                            j.push(at);
                        }
                    }
                }
            }
        }
    }
    for v in out.values_mut() {
        v.length_km *= ckm * std::f64::consts::FRAC_PI_4;
    }
    out
}

/// Where the window sits on the planet: its centre in planet cells. A point on a converging margin of the planet's
/// own plate map (on the planet grid, with the planet's warp; a transform edge does not count), drawn with a weight of
/// its closing speed, so a window most often shows a margin that builds mountains, and a faster one more often; then moved by up to
/// [`WINDOW_OFFSET_SHARE`] of the window's shorter side in a random direction, and kept inside the planet's rows.
/// With no converging margin anywhere, any margin; with no margin at all (one plate), the planet's middle.
///
/// Why converging margins with a continent on one side at least: the archetype's `tectonic_energy` is a promise of
/// mountains and its continentality a promise of land, and a window between two oceanic plates holds an island arc
/// at sea with its land somewhere else (measured on the first builds, 2026-12-13: seed 71077345's margin was 67 %
/// island arc, and 12345's 71 % once only converging edges were weighted). Labelled judgement: the study asks for 0-2
/// margins crossing an 800 km window (section 7.1), not for where the window sits.
#[must_use]
pub fn window_centre(planet: &[Plate], seed: i32, warp: f64, map_w_km: f64, map_h_km: f64) -> (f64, f64) {
    let (gw, gh) = (PLANET_GW, PLANET_GH);
    let id = planet_plate_map(planet, seed, warp);
    let row0 = js_round(gh as f64 * POLAR_SHARE) as usize;
    let row1 = gh - row0;
    // Each margin edge as (x, y, weight) at the edge's midpoint; the weight is the closing speed on an edge that
    // converges (`classify_boundary`'s rule: closing, and the shear at most 1.5 times the closing) with continental
    // crust on at least one side, 0 otherwise. The second plate is taken at its copy nearest the first, so a pair
    // across the seam has the normal it has on the sphere.
    let mut edges: Vec<(f64, f64, f64)> = Vec::new();
    for y in row0..row1 {
        for x in 0..gw {
            let i = y * gw + x;
            for (j, ex, ey) in [(y * gw + (x + 1) % gw, x as f64 + 0.5, y as f64), ((y + 1) * gw + x, x as f64, y as f64 + 0.5)] {
                if id[j] != id[i] {
                    let a = planet[id[i] as usize];
                    let mut b = planet[id[j] as usize];
                    b.x = a.x + wrap_dx(b.x - a.x);
                    let (c, sh, _, _) = stress_edge(&a, &b, 1.0);
                    let converging = c > 0.0 && classify_boundary(false, false, c, sh) != btype::TRANSFORM;
                    let continental = a.base >= 0.0 || b.base >= 0.0;
                    edges.push((ex, ey, if converging && continental { c } else { 0.0 }));
                }
            }
        }
    }
    let mut rng = Mulberry32::new((seed as u32) ^ WINDOW_SALT);
    let total: f64 = edges.iter().map(|e| e.2).sum();
    let pick = if edges.is_empty() {
        None
    } else if total > 0.0 {
        let mut r = rng.next_f64() * total;
        // Rounding can leave `r` just short of zero after the last weighted edge: that edge is then the pick.
        let last = edges.iter().rposition(|e| e.2 > 0.0).unwrap_or(0);
        Some(
            edges[..last]
                .iter()
                .position(|e| {
                    r -= e.2;
                    r < 0.0
                })
                .unwrap_or(last),
        )
    } else {
        Some(((rng.next_f64() * edges.len() as f64) as usize).min(edges.len() - 1))
    };
    let (mx, my) = pick.map_or((gw as f64 / 2.0, gh as f64 / 2.0), |k| (edges[k].0, edges[k].1));
    let theta = rng.next_f64() * std::f64::consts::TAU;
    let dist = rng.next_f64() * WINDOW_OFFSET_SHARE * map_w_km.min(map_h_km) / planet_cell_km();
    let cx = (mx + dist * js_cos(theta)).rem_euclid(gw as f64);
    let half_h = map_h_km / 2.0 / planet_cell_km();
    let cy = my + dist * js_sin(theta);
    let cy = if 2.0 * half_h < gh as f64 { cy.clamp(half_h, gh as f64 - half_h) } else { gh as f64 / 2.0 };
    (cx, cy)
}

/// **Where a map lies on the planet**, in planet kilometres: x east from the date line (unwrapped: a window may run
/// past it), y south from the north pole, both in the frame the planet layout ([`planet_plates`]) and the foreland
/// column (`crate::foreland`, LB-1) are written in. A window's frame comes from [`window_plates`]; a world map's is
/// [`PlanetFrame::world`].
///
/// Why: LB-1's column is a function of planet km (study bar LB-B6), so every map must say where its cells are on the
/// planet; the window's own placement ([`window_centre`]) was internal to [`window_plates`] until 2026-12-13.
///
/// Must never be built from a grid index alone: two grids of one map (the New World preview's and the full map's)
/// must give the same planet km for the same place, which `km` does by working from the cell centre in km.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanetFrame {
    /// Planet km of the map's left edge (x of cell column 0's left side).
    pub x0_km: f64,
    /// Planet km of the map's top edge.
    pub y0_km: f64,
    /// The map's cell size, km.
    pub cell_km: f64,
}

impl PlanetFrame {
    /// A world map's frame: the map is the planet, the date line at its left edge and the north pole at its top.
    /// `map_width_km / gw` is its cell size. A wrapping map narrower than [`PLANET_KM`] would read a seam where it
    /// wraps (the column wraps at the planet's width, not the map's); the app's world maps are the planet's width.
    #[must_use]
    pub fn world(map_width_km: f64, gw: usize) -> Self {
        Self { x0_km: 0.0, y0_km: 0.0, cell_km: map_width_km / gw.max(1) as f64 }
    }

    /// The frame of a region that is not a window onto the planet's plates (a Classic world; C-10): its top edge at latitude
    /// `lat_n`, its place round the planet from the seed alone, so that every grid of one world lies at one place.
    #[must_use]
    pub fn region(map_width_km: f64, gw: usize, lat_n: f64, seed: i32) -> Self {
        let y0_km = (90.0 - lat_n.clamp(-90.0, 90.0)) / 180.0 * crate::foreland::PLANET_H_KM;
        Self { x0_km: cartalith_noise::hash(0, 0, seed ^ WINDOW_SALT as i32) * PLANET_KM, y0_km, cell_km: map_width_km / gw.max(1) as f64 }
    }

    /// Planet km of cell `(x, y)`'s centre.
    #[must_use]
    pub fn km(&self, x: usize, y: usize) -> (f64, f64) {
        (self.x0_km + (x as f64 + 0.5) * self.cell_km, self.y0_km + (y as f64 + 0.5) * self.cell_km)
    }
}

/// The map's plates, its per-cell plate map and its [`PlanetFrame`], for a `gw` x `gh` map `map_width_km` wide that is
/// a window onto the planet: `n` plates laid out by [`planet_plates`] on the planet, the window placed by
/// [`window_centre`], and each cell given the plate nearest its warped planet position (x wrapped round the planet, as
/// `assign_plates` wraps a world map). The plates come back in the map's cells (most of their centres lie far outside
/// the map), with their planet velocities and crust, so `compute_stress` and every later reader take them as before.
///
/// `map_width_km` is the map's real width, whatever grid samples it (the New World preview passes the full map's).
/// Never called for a world map ([`applies`]).
#[must_use]
pub fn window_plates(gw: usize, gh: usize, map_width_km: f64, seed: i32, n: usize, lloyd: usize, warp: f64) -> (Vec<Plate>, Vec<u16>, PlanetFrame) {
    let cell_km = map_width_km / gw as f64;
    let planet = planet_plates(seed, n, lloyd);
    let (cx, cy) = window_centre(&planet, seed, warp, map_width_km, cell_km * gh as f64);
    // Planet cells per map cell: a map cell's centre `(x + 0.5, y + 0.5)` sits at
    // `(cx + (x + 0.5) * s - hw, cy + (y + 0.5) * s - hh)` on the planet (x unwrapped).
    let s = cell_km / planet_cell_km();
    let (hw, hh) = (gw as f64 / 2.0 * s, gh as f64 / 2.0 * s);
    let step = WARP_LATTICE_KM.max(map_width_km / WARP_LATTICE_MAX_ACROSS) / planet_cell_km();
    let lattice = WarpLattice::new(cx - hw, cx + hw, cy - hh, cy + hh, step, seed, planet_warp_amp(warp));
    let mut plate_id = vec![0u16; gw * gh];
    plate_id.par_chunks_mut(gw).enumerate().for_each(|(y, row)| {
        let py = cy + (y as f64 + 0.5) * s - hh;
        for (x, out) in row.iter_mut().enumerate() {
            let px = cx + (x as f64 + 0.5) * s - hw;
            let (dwx, dwy) = lattice.at(px, py);
            let (ax, ay) = (px + dwx, py + dwy);
            let mut best = 0usize;
            let mut bd = f64::INFINITY;
            for (k, pl) in planet.iter().enumerate() {
                let dx = wrap_dx(ax - pl.x);
                let dy = ay - pl.y;
                let d = dx * dx + dy * dy;
                if d < bd {
                    bd = d;
                    best = k;
                }
            }
            *out = best as u16;
        }
    });
    let plates = planet
        .iter()
        .map(|pl| Plate { x: (wrap_dx(pl.x - cx) + hw) / s - 0.5, y: (pl.y - cy + hh) / s - 0.5, ..*pl })
        .collect();
    let ckm = planet_cell_km();
    (plates, plate_id, PlanetFrame { x0_km: (cx - hw) * ckm, y0_km: (cy - hh) * ckm, cell_km })
}

/// The window's crust per cell, and the coast's relief, for a `gw`-wide map of `cell_km` cells.
///
/// **Crust** (the first vector), on `build_plates`' World Structure scale ([`crust_base`]: `0.6..1` continental,
/// negative oceanic): the region's continentality field `cf`, read through the margins' fine warp ([`fine_warp_km`],
/// on its own seed, [`CRUST_WARP_SEED`]) so its outline bends at 320 to 20 km rather than drawing lozenges, plus
/// [`PLATE_CRUST_PULL`] times the cell's plate's own crust, re-cut so that the share `continentality *
/// CONTINENT_PER_LAND` (at most all) of the cells is continental, as `generate_continentality_field` cut `cf` at
/// `continentality` (the cut taken exactly, by selection, where the reference bins a histogram), and scaled back into
/// `[-1, 1]`. So every window holds the archetype's land on continental crust with a shelf round it
/// ([`CONTINENT_PER_LAND`]), and the coast leans onto the margins where an oceanic plate meets a continental one.
///
/// **Coast relief** (the second vector), in the base field's units, for the caller to add to the base field *after*
/// its blur (which would erase every octave finer than a few cells): [`coast_detail_km`] at the cell, times `0.4 /
/// range` (the continental slope of [`crust_base`] over the re-cut's scale, so it reads as crust), times a weight that
/// is 1 at the coast's crust level and falls to 0 at [`COAST_DETAIL_BAND`] from it either way. The coast's level is the
/// crust above which the archetype's land share lies (the land is cut from the height field later, by
/// `apply_world_structure_sea_level`, so this is where the coast would fall on the crust alone). Zero, and never
/// computed, outside the band: flat interiors and the ocean floor keep the relief they had.
///
/// `cell_km` is the map's real cell size (the New World preview passes the full map's width over its own grid); the
/// detail's octaves stop at two cells, the warp's at four, so a coarse preview reads the same outline less finely.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn window_crust(
    cf: &[f32],
    plate_id: &[u16],
    plates: &[Plate],
    continentality: f64,
    ocean_depth: f64,
    gw: usize,
    cell_km: f64,
    seed: i32,
) -> (Vec<f32>, Vec<f32>) {
    let at = |i: usize| ((i % gw) as f64 + 0.5, (i / gw) as f64 + 0.5);
    let v: Vec<f64> = plate_id
        .par_iter()
        .enumerate()
        .map(|(i, &id)| {
            let (x, y) = at(i);
            let (dx, dy) = fine_warp_km(x * cell_km, y * cell_km, seed.wrapping_add(CRUST_WARP_SEED), 4.0 * cell_km);
            bilinear(cf, gw, x - 0.5 + dx / cell_km, y - 0.5 + dy / cell_km) + PLATE_CRUST_PULL * plates[id as usize].base
        })
        .collect();
    let n = v.len();
    if n == 0 {
        return (Vec::new(), Vec::new());
    }
    let mut sorted = v.clone();
    let share = (continentality * CONTINENT_PER_LAND).min(1.0);
    let k = (((1.0 - share) * n as f64).floor().max(0.0) as usize).min(n - 1);
    let (_, &mut thresh, _) = sorted.select_nth_unstable_by(k, f64::total_cmp);
    let range = v.iter().fold(1e-6f64, |m, &x| m.max((x - thresh).abs()));
    let kc = (((1.0 - continentality) * n as f64).floor().max(0.0) as usize).min(n - 1);
    let (_, &mut coast_v, _) = sorted.select_nth_unstable_by(kc, f64::total_cmp);
    let coast_c = (coast_v - thresh) / range;
    let relief = v
        .par_iter()
        .enumerate()
        .map(|(i, &x)| {
            let w = 1.0 - ((x - thresh) / range - coast_c).abs() / COAST_DETAIL_BAND;
            if w <= 0.0 {
                return 0.0;
            }
            let (cx, cy) = at(i);
            (w * 0.4 * coast_detail_km(cx * cell_km, cy * cell_km, seed, 2.0 * cell_km) / range) as f32
        })
        .collect();
    (v.par_iter().map(|&x| crust_base((x - thresh) / range, ocean_depth) as f32).collect(), relief)
}

/// Erosion resistance from per-cell crust and tectonic age: `compute_resistance`'s formula
/// (`min(1, 0.6 * max(crust, 0) + 0.4 * age)`) with the cell's own crust in place of its plate's `base`, for a window.
#[must_use]
pub fn resistance_from_crust(crust: &[f32], age: &[f32]) -> Vec<f32> {
    crust.par_iter().zip(age).map(|(&c, &a)| ((c as f64).max(0.0) * 0.6 + a as f64 * 0.4).min(1.0) as f32).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the window path never runs for a world map or a map as wide as the planet, and runs for a region.
    /// MUTATION: `map_width_km <= PLANET_KM` for `<` lets a 40 075 km map that does not wrap through.
    #[test]
    fn only_a_region_narrower_than_the_planet_is_a_window() {
        assert!(applies(false, 800.0));
        assert!(applies(false, 40_000.0));
        assert!(!applies(false, 40_075.0), "a map as wide as the planet is the planet");
        assert!(!applies(true, 800.0), "a world map wraps: it is the planet");
        assert!(!applies(false, 0.0), "no width is no window");
    }

    /// Protects: the window's plates are the planet's, re-expressed in map cells, and the map's plate map does not
    /// depend on the grid that samples it (the New World preview and the peak law's proxy grid see the same window):
    /// a 256-wide and a 512-wide grid of one 800 km map agree on the plate under every coarse cell but those beside a
    /// margin; and the window's [`PlanetFrame`] is the same on both grids and puts each plate at its planet km.
    /// MUTATION: reading the warp at the cell's index instead of its planet position (`l.at(x, y)`) moves every margin
    /// with the grid and turns this red; a frame at the window's centre (`x0_km: cx * ckm`) misplaces the plates.
    #[test]
    fn the_window_is_the_same_window_at_any_resolution() {
        let (pa, ida, fa) = window_plates(256, 164, 800.0, 12345, 16, 1, 0.45);
        let (pb, idb, fb) = window_plates(512, 328, 800.0, 12345, 16, 1, 0.45);
        // One map, two grids: the same frame edges, half the cell size.
        assert_eq!((fa.x0_km, fa.y0_km), (fb.x0_km, fb.y0_km));
        assert!((fa.cell_km - 2.0 * fb.cell_km).abs() < 1e-12);
        // The frame puts each plate where the planet has it: map position to planet km, round the planet.
        let ckm = planet_cell_km();
        for (a, q) in pa.iter().zip(&planet_plates(12345, 16, 1)) {
            let dx = (fa.x0_km + (a.x + 0.5) * fa.cell_km - q.x * ckm).rem_euclid(PLANET_KM);
            assert!(dx.min(PLANET_KM - dx) < 1e-6, "{a:?} {q:?} {fa:?}");
            assert!((fa.y0_km + (a.y + 0.5) * fa.cell_km - q.y * ckm).abs() < 1e-6, "{a:?} {q:?} {fa:?}");
        }
        assert_eq!(pa.len(), 16);
        for (a, b) in pa.iter().zip(&pb) {
            // The same planet plate on half-size cells: its distance from the map's middle doubles.
            assert!(((b.x + 0.5 - 256.0) - 2.0 * (a.x + 0.5 - 128.0)).abs() < 1e-6, "{a:?} {b:?}");
            assert!(((b.y + 0.5 - 164.0) - 2.0 * (a.y + 0.5 - 82.0)).abs() < 1e-6, "{a:?} {b:?}");
            assert_eq!((a.vx, a.vy, a.base), (b.vx, b.vy, b.base));
        }
        let (mut differ, mut beside) = (0usize, 0usize);
        for y in 0..164 {
            for x in 0..256 {
                let a = ida[y * 256 + x];
                // Coarse cell (x, y) covers fine cells 2x..2x+1, 2y..2y+1; all four must carry its plate.
                let fine = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|&(dx, dy)| idb[(2 * y + dy) * 512 + 2 * x + dx] == a);
                let edge = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    nx >= 0 && ny >= 0 && nx < 256 && ny < 164 && ida[ny as usize * 256 + nx as usize] != a
                });
                beside += usize::from(edge);
                differ += usize::from(!fine && !edge);
            }
        }
        assert!(beside > 0, "the window must hold a margin for this to test anything");
        assert_eq!(differ, 0, "{beside} coarse cells sit beside a margin");
    }

    /// Protects: an 800 km window holds a few plates, not the planet's sixteen, and at least one margin (the point of
    /// BR-1; the study's bar B9 counts junctions, in the `mrb_belts` harness). Five seeds; two to four plates each.
    /// MUTATION: `window_centre` answering the planet's middle instead of the drawn margin point leaves a seed with
    /// one plate.
    #[test]
    fn an_800_km_window_sees_one_or_two_margins() {
        for seed in [12345, 31337, 4242, 810621, 71077345] {
            let (_, id, _) = window_plates(256, 164, 800.0, seed, 16, 1, 0.45);
            let mut seen = id.clone();
            seen.sort_unstable();
            seen.dedup();
            assert!((2..=4).contains(&seen.len()), "seed {seed}: {} plates in the window", seen.len());
        }
    }

    /// Protects: the window's crust holds the archetype's land plus its shelf exactly (continentality 0.2, so
    /// `0.2 * CONTINENT_PER_LAND` of the cells, 1 153 of 4 000) and leans the coast onto an ocean-continent margin. A
    /// map of two plates split at x = 50, oceanic left and continental right, over a continentality field that knows
    /// nothing of the margin (a gentle slope along y): with the pull the continental cells crowd the right plate; the
    /// share is the same either way. MUTATION: `PLATE_CRUST_PULL` 0.0 leaves the continental cells spread over both
    /// plates; `CONTINENT_PER_LAND` 1.0 (no shelf) makes 800 cells continental.
    #[test]
    fn the_window_crust_keeps_the_share_and_follows_the_plates() {
        let (gw, gh) = (100usize, 40usize);
        let plates = [
            Plate { x: 25.0, y: 20.0, vx: 1.0, vy: 0.0, base: -0.8 },
            Plate { x: 75.0, y: 20.0, vx: -1.0, vy: 0.0, base: 0.8 },
        ];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 50)).collect();
        // A slope along y, plus a hair along x so no two cells tie at the cut.
        let cf: Vec<f32> = (0..gw * gh).map(|i| ((i / gw) as f32 / gh as f32) * 1.2 - 0.6 + (i % gw) as f32 * 1e-5).collect();
        let (crust, _) = window_crust(&cf, &id, &plates, 0.2, 0.6, gw, 8.0, 12345);
        let land = crust.iter().filter(|&&c| c >= 0.0).count();
        // 4 000 - floor((1 - 0.2 / 0.694) * 4 000) = 4 000 - 2 847, with 0.694 = 1 - 0.306 (Cogley 1984).
        assert_eq!(land, 1153, "the archetype's land share plus its shelf");
        let right = crust.iter().enumerate().filter(|&(i, &c)| c >= 0.0 && i % gw >= 50).count();
        assert_eq!(right, land, "every continental cell on the continental plate");
        assert!(crust.iter().all(|&c| (-1.0..=1.0).contains(&c)), "crust_base's scale");
    }

    /// Protects: the crust's outline is not the continentality field's own (the lozenges of the first BR-1 frames): the
    /// field is read through the fine warp, so a field whose continental edge is a straight line across the map gives
    /// a crust whose edge wanders by several cells (an 800 km map, 8 km cells, one plate). MUTATION: reading the field
    /// at the cell itself (`dx`, `dy` dropped from the bilinear read) leaves the edge on one row and turns this red.
    #[test]
    fn the_crust_outline_bends_with_the_margins() {
        let (gw, gh) = (100usize, 64usize);
        let plates = [Plate { x: 50.0, y: 32.0, vx: 0.0, vy: 0.0, base: 0.8 }];
        let id = vec![0u16; gw * gh];
        // Continental below row 32, a smooth slope across it: the field's own edge is the line y = 32.
        let cf: Vec<f32> = (0..gw * gh).map(|i| ((i / gw) as f32 - 31.5) / 32.0).collect();
        let (crust, _) = window_crust(&cf, &id, &plates, 0.35, 0.6, gw, 8.0, 12345);
        let edge: Vec<usize> = (0..gw).map(|x| (0..gh).find(|&y| crust[y * gw + x] >= 0.0).unwrap_or(gh)).collect();
        let (lo, hi) = (edge.iter().min().copied().unwrap_or(0), edge.iter().max().copied().unwrap_or(0));
        assert!(hi - lo >= 4, "the continental edge must bend: rows {lo}..{hi}");
    }

    /// Protects: the coast relief sits at the coast and nowhere else. A map whose crust climbs steadily from deep ocean
    /// to continental interior (a y-slope): the relief is non-zero on the row at the coast's crust level (the
    /// archetype's land share, 0.3, from the top) and exactly zero on the first rows (deep ocean) and the last (the
    /// interior). MUTATION: `COAST_DETAIL_BAND` 4.0 puts relief on the interior's rows; `COAST_DETAIL_K` 0.0 leaves the
    /// coast's row flat.
    #[test]
    fn the_coast_relief_lives_at_the_coast() {
        let (gw, gh) = (100usize, 100usize);
        let plates = [Plate { x: 50.0, y: 50.0, vx: 0.0, vy: 0.0, base: 0.8 }];
        let id = vec![0u16; gw * gh];
        let cf: Vec<f32> = (0..gw * gh).map(|i| ((i / gw) as f32 - 49.5) / 50.0).collect();
        let (_, relief) = window_crust(&cf, &id, &plates, 0.3, 0.6, gw, 8.0, 12345);
        let row = |y: usize| relief[y * gw..(y + 1) * gw].iter().map(|r| r.abs()).fold(0.0f32, f32::max);
        // The land share is the top 0.3 of the rows: the coast's level is near row 70.
        assert!(row(70) > 1e-3, "relief at the coast: {}", row(70));
        assert_eq!(row(2), 0.0, "deep ocean keeps its floor");
        assert_eq!(row(98), 0.0, "the interior keeps its relief");
    }

    /// Protects: with a crust field, `compute_stress_typed` types a margin by the crust of the two cells it joins, so
    /// one margin is a collision across a continent and a subduction where it meets the ocean, and nothing but the
    /// type moves. Two oceanic plates closing head-on across x = 4; the top half continental on both sides, the
    /// bottom half oceanic on the right. MUTATION: reading `cr[i]` for both cells (dropping `cr[j]`) types the bottom
    /// half a collision.
    #[test]
    fn a_margin_is_typed_by_the_crust_it_crosses() {
        use crate::btype;
        let (gw, gh) = (8usize, 6usize);
        let plates = [
            Plate { x: 0.0, y: 3.0, vx: 1.0, vy: 0.0, base: -1.0 },
            Plate { x: 8.0, y: 3.0, vx: -1.0, vy: 0.0, base: -1.0 },
        ];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 4)).collect();
        let crust: Vec<f32> = (0..gw * gh).map(|i| if i / gw >= 3 && i % gw >= 4 { -0.6 } else { 0.8 }).collect();
        let typed = crate::compute_stress_typed(gw, gh, false, &id, &plates, 1.0, 1.0, Some(&crust));
        let bt = &typed.boundary_type;
        assert_eq!((bt[gw + 3], bt[gw + 4]), (btype::COLLISION, btype::COLLISION));
        assert_eq!((bt[4 * gw + 3], bt[4 * gw + 4]), (btype::SUBDUCTION_OC, btype::SUBDUCTION_OC));
        assert_eq!(bt[gw], btype::NONE, "off the margin");
        let plain = crate::compute_stress(gw, gh, false, &id, &plates, 1.0, 1.0);
        assert_eq!(plain.boundary_type[gw + 3], btype::ARC_OO, "by the plates, both oceanic");
        assert_eq!((typed.stress_field, typed.shear_field, typed.boundary_mask), (plain.stress_field, plain.shear_field, plain.boundary_mask));
    }

    /// Protects C-10's place on a planet for a region that is no window onto one: its top edge lies at its own latitude, its place round the planet comes from the
    /// seed, and two grids of one world lie at one place. MUTATION: `lat_n` left out puts every such region at the pole.
    #[test]
    fn a_region_without_a_planet_lies_at_its_own_latitude() {
        for lat in [70.0, 20.0, -35.0] {
            let f = PlanetFrame::region(800.0, 2048, lat, 5);
            let (_, top) = f.km(0, 0);
            assert!((crate::foreland::planet_lat_deg(top) - lat).abs() < 0.01, "{lat}");
            assert_eq!(f.y0_km, PlanetFrame::region(800.0, 256, lat, 5).y0_km);
            assert_eq!(f.x0_km, PlanetFrame::region(800.0, 256, lat, 5).x0_km);
            assert_ne!(f.x0_km, PlanetFrame::region(800.0, 2048, lat, 6).x0_km);
        }
    }

    /// Protects: resistance reads the cell's own crust: continental crust adds 0.6 of itself, oceanic nothing.
    #[test]
    fn resistance_reads_the_cells_crust() {
        let r = resistance_from_crust(&[1.0, -0.8, 0.5], &[0.5, 0.5, 1.0]);
        for (got, want) in r.iter().zip([0.8f32, 0.2, 0.7]) {
            assert!((got - want).abs() < 1e-6, "{r:?}");
        }
    }

    /// Protects: CB-2's pair lengths and junctions ([`pair_margins`]). On a 4 x 4 wrapping map of 10 km cells, plates 0
    /// and 1 side by side over plate 2: 0 and 1 meet on 4 edges (two rows, and again across the seam), each meets 2 on
    /// 2 edges, and the three meet at two corners, one of them on the seam. A boundary's length is its edges times the
    /// cell times `pi / 4` (Cauchy and Crofton). MUTATIONS: `FRAC_PI_4` as `1.0`; `distinct >= 3` as `distinct >= 4`
    /// finds no junction.
    #[test]
    fn a_pair_is_measured_by_its_edges_and_ends_at_its_junctions() {
        let id: Vec<u16> = [0, 0, 1, 1, 0, 0, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2].to_vec();
        let m = pair_margins(&id, 4, 4, 10.0);
        let pi4 = std::f64::consts::PI / 4.0;
        assert_eq!(m.len(), 3, "{m:?}");
        for (pair, edges) in [((0u16, 1u16), 4.0), ((0, 2), 2.0), ((1, 2), 2.0)] {
            assert!((m[&pair].length_km - edges * 10.0 * pi4).abs() < 1e-9, "{pair:?}: {:?}", m[&pair]);
            let mut j = m[&pair].junctions_km.clone();
            j.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(j, vec![(0.0, 20.0), (20.0, 20.0)], "{pair:?}");
        }
    }
}
