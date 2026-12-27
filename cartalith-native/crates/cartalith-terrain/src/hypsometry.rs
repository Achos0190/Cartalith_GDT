//! **Ruling IH: land heights remapped toward Earth's hypsometric curve** (owner, 2026-11-29;
//! `HEIGHT_DISTRIBUTION_SCOPE.md` method H1).
//!
//! **Why it exists.** Every land cell's metres are `(h - sea) / (1 - sea) * peak_m`, linear in the
//! normalised field, and the substrate's own distribution puts the median land cell at about 0.44
//! of the peak (2.4-3.3 km, the scope's §2), where Earth's median land elevation is 420.5 m
//! (ETOPO1, Eakins & Sharman 2012, as computed by Simpson & Simpson 2018, arXiv:1810.08658,
//! Table 2; Kossinna 1931 gives 466 m by the same method). Raising the peak lifted all land with
//! it, so a planet turned two thirds frozen (Ruling IE's report).
//!
//! **What it does.** One monotone curve over the land only, once, after the sea level is settled
//! and before erosion ([`remap_land_heights`]): with `u = (h - sea) / (1 - sea)` and `U` the
//! world's highest land `u` and `v = u / U`, an unprotected cell goes to
//! `U * ((1 - a) v^gamma + a v)` ([`LINEAR_SHARE`] `a`), `gamma >= 1` fitted per world by bisection
//! so the land median lands on [`EARTH_MEDIAN_LAND_M`]. The small linear share keeps a gradient
//! down to the coast: a pure power has zero slope at `v = 0`, which flattened the coastal plain to a
//! few metres and let the later coastal and estuary passes cut it under the sea (measured on the
//! first build, 2026-11-29: 426-612 land cells per world flipped to sea). The coast
//! (`u = 0`) and the highest point (`u = U`) are fixed points, so the land mask is unchanged and
//! the crest keeps its height; among unprotected cells the height order is kept. A cell's
//! protection weight `w = min(1, protect / `[`PROTECT_FULL_AT`]`)` (the engine passes the larger of
//! the orogen belt weight, `orogen::belt_weight`, and the volcanic edifice weight, `volcanic_field`;
//! Ruling IH's "high plateaus inside orogen belts are protected" and its kept crests) blends `u' = w u + (1 - w) remap(u)`, so belt interiors (a Tibet-like plateau) keep
//! their height and the blend fades out with the belt's own smooth edge. Protected cells get no
//! climate term (owner, Ruling IH: *"The plateaus should follow the climate simulation"*).
//!
//! **Ruling II's follow-ups** (owner, 2026-11-29; `WorldParams::hypsometry_ii`, off unless asked
//! for, so Ruling IH's worlds keep their bits). Closed basins keep their depth below their sill
//! ([`remap_land_heights`]' `basins`, [`spill_and_basin_weight`]): the curve's lowland slope of about
//! [`LINEAR_SHARE`] had flattened them under the lake classifier's depth, and lake area roughly
//! halved at 800-2 400 km. And the belt's protection is spread outward ([`soften_belt_skirt`],
//! [`SKIRT_KM`]) so a protected plateau does not meet the lowered plain as a wall. With `basins`, a
//! basin's floor sits its old depth under its remapped sill, so the height order kept above
//! holds for cells in no basin only.
//!
//! **Ruling IL: a gentler remap** (owner, 2026-11-29; `WorldParams::hypsometry_il`, off unless asked
//! for). Each unprotected cell keeps [`IL_KEEP_SHARE`] of its own height on top of the curve's
//! (`remap_land_heights`' `keep`): `u' = k u + (1 - k) remap(u)`. The lowland then keeps a quarter of its
//! old height and of its old spread, so its climate lies between Ruling II's and the remap-off world's
//! without any climate term. Protected cells, basin depths, the coast, the crest and the height order are
//! all kept (each is kept by both terms of the blend). The land median is no longer on Earth's 420 m: it
//! sits at about 0.9-1.1 km (measured, `peak_refit_harness::measure_lowland_remap_il`), which the owner
//! accepted ("lowlands may sit somewhat above Earth's curve").
//!
//! **Ruling KI: Ruling IL's lift bounded in metres** (owner, 2026-12-13, "Fix before refactor";
//! `WorldParams::hypsometry_ki`, off unless asked for). Ruling IL's lift on a cell, `k (u - remap(u))`, grows
//! with the cell's own height, so with the peak and the map width: foothills and belt skirts at 0.5-2 km on
//! Ruling II's map rose 0.3-0.9 km, and by the lapse alone (every newly frozen cell is explained by the lapse
//! times its lift, no residual from albedo or currents) all frozen land stood 18-33 % above Ruling II's world.
//! With `lift_cap_m` each cell's lift passes through [`ki_lift_knee`] at [`KI_LIFT_CAP_M`]: a lowland lift is
//! kept almost whole, a large one comes out near the cap. The climate model is unchanged (Ruling IN item 1).
//! Everything Ruling IL keeps is still kept: the knee is strictly increasing, never above the lift, and zero
//! where the lift is zero.
//!
//! **Ruling KQ (d): a world its belts mostly protect keeps its lakes** (owner, 2026-12-15;
//! `WorldParams::hypsometry_kq`, off unless asked for). Where the protected land alone holds the land median above the
//! target, no gamma reaches it: the fit ran to [`GAMMA_MAX`], every unprotected cell fell to about
//! [`LINEAR_SHARE`] of its height, and the shallow basins left were drained by the later passes (51203, Earth-like,
//! 2 400 km: 1 177 lake cells without the remap, 1 with it). With `refit_free` such a world, and no other, is
//! fitted over the land the curve can move ([`remap_land_heights`]).
//!
//! **What it must never do.**
//! - Move a cell across the land/sea split at this stage: a sea cell is never touched, and the curve
//!   is positive for every `u > 0` (a cell that f32 rounding would put on the sea keeps its height).
//! - Raise any cell (`gamma >= 1` and `u / U <= 1`).
//! - Run on the parity path: the engine reaches it only through `WorldParams::hypsometry_earth`,
//!   `false` in `WorldParams::defaults` and every golden (`DECISIONS.md` §7p).
//! - Read the host's `libm`: the power is `js_exp(gamma * js_log(v))` and Ruling KI's knee uses
//!   multiplies and square roots only, so a seeded world is the same on every platform.

use cartalith_jsmath::{js_exp, js_log};

/// Earth's median land elevation, metres: 420.5 m (ETOPO1's hypsographic curve, Eakins & Sharman
/// 2012, NOAA NGDC; the median computed by Simpson & Simpson 2018, arXiv:1810.08658, Table 2).
/// The fit target, in absolute metres at every map width (Ruling IH: one rule at every width).
pub const EARTH_MEDIAN_LAND_M: f64 = 420.5;

/// The steepest curve the fit may take. Labelled judgement: at 8 a cell at half the crest falls to
/// 0.4 % of it; a world that would need more (most of its land protected) stops here and is
/// reported above target rather than flattened further.
pub const GAMMA_MAX: f64 = 8.0;

/// The linear share `a` of the curve (module doc): a twentieth of each unprotected cell's own
/// height above the sea is kept on top of the power term, so the lowest land keeps a gradient to the
/// coast (a cell that stood 1 km up keeps at least 50 m). Labelled judgement, chosen against the
/// first build's floor (a flat 10 m shelf under every cell the power sent lower).
pub const LINEAR_SHARE: f64 = 0.05;

/// The protection weight at and above which a cell is fully protected (`w = min(1, protect /
/// PROTECT_FULL_AT)`). 0.5: the harness's plateau cells are belt cells with weight 0.5 and over
/// (`peak_refit_harness::measure_height_distribution`); with the raw weight they kept only 92 % of
/// their height on the first build (2026-11-29). Labelled judgement.
pub const PROTECT_FULL_AT: f32 = 0.5;

/// **Ruling IJ** (`cartalith_engine::climate_base_shift_c`): the substrate's lowland, as a share of
/// `peak_m` -- the mean of `(h - sea) / (1 - sea)` over the land the remap puts below 1 000 m, taken
/// on the same cells of the world generated without the remap. MEASURED, not fitted to the bar:
/// `peak_refit_harness::measure_lowland_climate`, five seeds (483920, 912345, 246371, 83744, 51203)
/// at 800 / 1 200 / 2 400 km, `params::defaults()` (`docs/evidence/lowland-climate-ij-2026-11-29/`).
pub const LOWLAND_SUBSTRATE_SHARE: f64 = 0.342;

/// **Ruling IJ**: the same cells' mean height after the remap, metres. MEASURED on the same worlds as
/// [`LOWLAND_SUBSTRATE_SHARE`]; the remap fits the land median to [`EARTH_MEDIAN_LAND_M`] in
/// absolute metres at every width, so this is close to constant.
pub const LOWLAND_EARTH_MEAN_M: f64 = 302.0;

/// **Ruling IL**: the share of each unprotected land cell's own height above the sea kept on top of
/// the curve's (`remap_land_heights`' `keep`). **Labelled judgement, chosen by measurement**
/// (2026-11-29, `cartalith-godot`'s `peak_refit_harness::measure_lowland_remap_il`, five seeds at 800 /
/// 1 200 / 2 400 km and the planet, `docs/evidence/lowland-remap-il-2026-11-29/`) against the owner's
/// guides: desert and savanna back to 50-70 % or more of the way from Ruling IJ's world (nearly none) to
/// Ruling II's, snow near II's, the lowland allowed up to II's warmth ("Lowlands can come up to a good
/// 19?"), and an Earth-width planet's lowland bands near Earth's zonal means. At 0.25 desert and savanna
/// come 75-94 % of the way (seed means per width), the frozen share at and above 3 km stays under II's,
/// all frozen land is 11-33 % above II's, the lowland mean is 15-19 C at 800-2 400 km (II 18.6-21.3), and
/// the planet's land below 500 m is within 3 C of Earth's zonal means from 80 N to 50 S. 0.4 kept savanna
/// at 49-76 % but put frozen land 17-66 % above II's; 0.5 and 0.55 took savanna under half at 1 200-2 400
/// km. Owner's choice, 2026-11-29: a quarter, with Ruling IJ's base shift off.
pub const IL_KEEP_SHARE: f64 = 0.25;

/// **Ruling KI**: the height in metres that Ruling IL's lift on one cell approaches and never reaches
/// (`remap_land_heights`' `lift_cap_m`, through [`ki_lift_knee`]). **Labelled judgement, chosen by
/// measurement** (2026-12-13/14, `cartalith-godot`'s `peak_refit_harness::measure_frozen_ki`, five seeds at 800 /
/// 1 200 / 2 400 km on the app's Classic worlds, `docs/evidence/frozen-heights-ki-2026-12-13/`) against the owner's
/// guide of about 15 % more frozen land than Ruling II's world. At 575 m all frozen land is 14.3 / 15.0 / 15.3 %
/// above II's (seed means; Ruling IL's unbounded lift: 18.4 / 23.4 / 33.0 %). Swept: this knee at 400 / 500 / 650 m
/// gave 10-11 / 13 / 15-18 %; a `tanh` cap at 300-600 m 7-15 % but warmed the lowland more, since it trims small
/// lifts too; a hard `min` at 450 m 12-14 % with a crease at the cap's contour; Ruling IL's share lowered to 0.20
/// gave 13 / 16 / 22 %, still growing with the width, because a share scales with the peak and a metres bound does not.
pub const KI_LIFT_CAP_M: f64 = 575.0;

/// **Ruling KI's knee**: a lift `l` (in `u` units) passed through `l / (1 + (l / c)^4)^(1/4)`, so a lift
/// well under the cap `c` is kept almost whole (98.5 % of it at `c / 2`), one at the cap comes out at 84 %
/// of `c`, and no lift exceeds `c`. Why this shape: Ruling IL's lift is `k (u - remap(u))`, which grows with
/// the cell's own height and so with the peak and the map width; a bound in metres takes the foothills'
/// and belt skirts' 0.4-1 km lifts back toward the cap while leaving the lowland's lift, and the climate
/// that comes out of it, nearly as Ruling IL set them. Smooth and strictly increasing (its slope is
/// `(1 + q^4)^(-5/4)` with `q = l / c`, in `(0, 1]`), so the remapped heights keep their order and draw no
/// crease along the cap's contour, which a hard `min` would. Multiplies and two square roots only
/// (IEEE-exact on every platform, no host `libm`), so a seeded world is the same everywhere.
///
/// Must never return more than `l`, or more than `c` for any lift a world makes (only past about ten
/// thousand caps does rounding reach `c` itself), or change the sign of `l`. A lift at or under 0 (a
/// basin floor the remap's floor put above the cell's own height) and a cap at or under 0 pass `l`
/// unchanged.
#[must_use]
pub fn ki_lift_knee(l: f64, c: f64) -> f64 {
    if l <= 0.0 || c <= 0.0 {
        return l;
    }
    let q = l / c;
    let q2 = q * q;
    l / (1.0 + q2 * q2).sqrt().sqrt()
}

/// The most land cells the median fit samples (every `k`-th land cell, deterministic): the fit's
/// cost stays flat at 2048 x 1311. Judgement; a 200 000-sample median is within a few hundredths of
/// a per cent of the full one.
const FIT_SAMPLES: usize = 200_000;

/// The grid a basin-keeping remap needs (Ruling II, `WorldParams::hypsometry_ii`): its size and
/// whether it wraps east-west (a planet), so [`remap_land_heights`] can find the field's closed
/// basins itself ([`spill_and_basin_weight`]).
#[derive(Debug, Clone, Copy)]
pub struct BasinGrid {
    pub gw: usize,
    pub gh: usize,
    pub wrap: bool,
}

/// Remaps land heights in place (see the module doc) and returns the fitted `gamma` (1.0: no cell
/// moved, because the land median was already at or below the target, or there is no land).
/// `protect`, when given, is a per-cell weight (`>= PROTECT_FULL_AT` is fully protected).
///
/// `basins`, when given (Ruling II, `WorldParams::hypsometry_ii`), keeps every closed basin's depth
/// below its sill: the field's depression-filled surface is found ([`spill_and_basin_weight`]), and
/// a cell `d` under its spill level `s` is remapped as **its spill level's remap minus `d`**, with
/// one protection weight for the whole basin (the least on it and its rim), floored at the linear
/// share of the remapped spill level (so it stays land). So a basin's sill comes down with the land
/// around it and the basin keeps its depth, in metres, under it. Why: the curve's slope on the lowland is about
/// [`LINEAR_SHARE`], so without this a 40 m-deep basin came out a few metres deep, under the lake
/// classifier's fixed normalised depth (`cartalith_civ::LAKE_DEPTH`, 32-55 m at 800-2 400 km), and
/// the carve and erosion passes then breached what was left (measured 2026-11-29,
/// `peak_refit_harness::measure_lowland_lakes`: pooled cells deeper than `LAKE_DEPTH` fell 3-30x at
/// the remap itself). One weight per basin because a protection gradient across a basin (a belt's
/// skirt) otherwise tilts it by the gradient times the plateau-to-plain drop, hundreds of metres,
/// which emptied it (measured with the skirt on, before the shared weight: 912345 at 800 km kept
/// 29 of 2 157 pooled cells). A cell in no basin is remapped exactly as without `basins`. The result
/// is still never above the cell's own height, and never on the sea.
///
/// `keep` (Ruling IL, [`IL_KEEP_SHARE`]; `0.0` for Ruling IH's and II's remaps) blends each land cell's
/// result back toward its own height: `k u + (1 - k) remap(u)`. The curve is still fitted with the median
/// on `target_m` before the blend, so the blended median sits above it. `0.0` is bit-for-bit the remap
/// without the blend (`0 * u + 1 * r == r`). Must be in `[0, 1]`: outside, a cell could rise or fall under
/// the sea.
///
/// `lift_cap_m` (Ruling KI, [`KI_LIFT_CAP_M`]; `None` for Ruling IH's, II's and IL's remaps) bounds that
/// blend's lift: a cell comes out at `remap(u) + knee(k (u - remap(u)))` ([`ki_lift_knee`], the cap in metres
/// over `peak_m`), so no cell rises more than the cap above its curve value. `None` is the blend above bit for bit
/// (the same expression, chosen by control flow); with `keep` at 0 the cap has no lift to bound and the curve
/// comes out unchanged. The curve and its fit are the
/// same either way.
///
/// `refit_free` (Ruling KQ (d), `WorldParams::hypsometry_kq`; `false` for every earlier remap) changes only a world
/// whose land median cannot reach the target at any gamma up to [`GAMMA_MAX`], because protected cells hold it up: the
/// fit is then taken over the cells the curve can move (weight under 1), so they get Earth's median and their own
/// land's relief instead of being flattened to pay for the belt. The whole land's median then stands above
/// `target_m`, as it did before (it was out of reach). It may answer 1.0, no cell moved, when the movable land is
/// already at or under the target. Why not every world: fitting each on its movable land lifts the medians and the
/// frozen land the owner accepted with Rulings KI and KJ (measured,
/// `docs/evidence/belt-lakes-51203-2026-12-15/`). With no `protect`, or a reachable target, it is bit for bit the
/// remap without it.
///
/// # Panics
/// If `protect` is given and is not `field.len()` long, or `basins` does not describe `field`.
#[allow(clippy::too_many_arguments)] // Rulings IL, KI and KQ each add one scalar; a struct with one production caller is not worth a type.
pub fn remap_land_heights(field: &mut [f32], sea: f64, peak_m: f64, protect: Option<&[f32]>, basins: Option<BasinGrid>, target_m: f64, keep: f64, lift_cap_m: Option<f64>, refit_free: bool) -> f64 {
    remap_land_heights_on(field, sea, peak_m, protect, basins.map(|g| (g, None)), target_m, keep, lift_cap_m, refit_free)
}

/// [`remap_land_heights`] with Ruling II's basins read on another surface: `basins` carries the grid and, optionally,
/// `basin_ref`, a field in `field`'s own units over the same `sea` (the ground with something added, an envelope), whose
/// closed basins the remap keeps in place of `field`'s own. A `None` reference is [`remap_land_heights`] bit for bit (one
/// body, the basins read on `field`).
///
/// Each basin cell of the reference is remapped against its **overflow point**, the cell the reference's
/// Priority-Flood spills it over ([`spill_and_basin_weight`]'s fill, which carries that cell): its depth is taken on
/// `field`, as the overflow point's `field` height less its own, and the overflow level as that point's `field` height.
/// So the overflow point comes out where the curve puts its ground, the floor that depth under it, and once the same
/// addition is joined again the basin is as deep on the joined surface as before the levelling (exactly where the
/// addition is a sum, ground plus envelope, and the floor does not reach the linear-share floor). A cell the reference
/// pools that stands on `field` at or over its overflow point's height is remapped as in no basin.
///
/// Why (Ruling LA (an), 2026-12-20; `docs/evidence/cb9-belt-effects-2026-12-20/README.md`): under the causal belts the
/// engine levels the ground before the belt's envelope joins it (CB-3), so a basin the envelope rims (an upland hollow
/// behind a range) is no basin of the ground, and the levelling flattened it: 71077345 at 800 km on the app's 2 048-cell
/// grid kept 701 of the 3 823 lake cells it has unlevelled. Why on the ground and not the reference's own depth: the
/// reference's depth `d` already holds the envelope's difference `de` between the overflow point and the floor, and
/// remapping the floor as `curve(u + d) - d` while the overflow point's ground goes to `curve(u + d - de)` left the joined
/// basin about `(1 - slope) de` deeper than before (the first build, `ee86f99b`; its verifier measured 140 m going to
/// 205 m at `de` 100 m, and on 71077345 34 774 cells ending deeper, mostly making new lakes rather than keeping the old).
///
/// Must never: change a cell `field` has at or under `sea`; nor, called with no reference, differ by a bit from
/// [`remap_land_heights`] (it is that function's body).
///
/// # Panics
/// As [`remap_land_heights`], and if the reference is not `field.len()` long.
#[allow(clippy::too_many_arguments)] // as `remap_land_heights`, the reference folded into `basins`.
pub fn remap_land_heights_on(field: &mut [f32], sea: f64, peak_m: f64, protect: Option<&[f32]>, basins: Option<(BasinGrid, Option<&[f32]>)>, target_m: f64, keep: f64, lift_cap_m: Option<f64>, refit_free: bool) -> f64 {
    remap_land_heights_as(field, sea, peak_m, protect, basins, target_m, keep, lift_cap_m, LandFit::Own { refit_free }).map_or(1.0, |c| c.gamma)
}

/// The curve a levelling laid a world's land on: its exponent, and the highest land it was drawn up to, in shares of the range above the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandCurve {
    pub gamma: f64,
    pub top: f64,
}

/// Which curve [`remap_land_heights_as`] lays the land on.
#[derive(Clone, Copy, Debug)]
pub enum LandFit {
    /// The field's own, fitted as [`remap_land_heights`] says.
    Own { refit_free: bool },
    /// The one an earlier levelling gave, `None` where that moved nothing: then this moves nothing either.
    As(Option<LandCurve>),
}

/// [`remap_land_heights_on`] (its body), which can also level a field **as another was levelled**: with [`LandFit::As`] nothing is fitted, so land that is the
/// same in both fields comes out the same to the bit, and only what differs differs. For the ground under the young volcanoes, levelled again without them
/// (C-7, `cartalith_terrain::young_cones`): a fit of its own would move the whole map. Returns the curve, `None` when no cell moved.
///
/// Must never be given a curve of a world with another `sea`: its `top` is read from that sea.
#[allow(clippy::too_many_arguments)] // as `remap_land_heights_on`.
pub fn remap_land_heights_as(field: &mut [f32], sea: f64, peak_m: f64, protect: Option<&[f32]>, basins: Option<(BasinGrid, Option<&[f32]>)>, target_m: f64, keep: f64, lift_cap_m: Option<f64>, fit: LandFit) -> Option<LandCurve> {
    if let Some(w) = protect {
        assert_eq!(w.len(), field.len(), "hypsometry: protect weight is not the field's size");
    }
    if let Some((g, r)) = basins {
        assert_eq!(g.gw * g.gh, field.len(), "hypsometry: basin grid is not the field's size");
        assert!(r.is_none_or(|r| r.len() == field.len()), "hypsometry: basin reference is not the field's size");
    }
    let span = (1.0 - sea).max(1e-9);
    let land: Vec<usize> = (0..field.len()).filter(|&i| field[i] as f64 > sea).collect();
    if land.is_empty() || peak_m <= 0.0 || matches!(fit, LandFit::As(None)) {
        return None;
    }
    let u = |i: usize| (field[i] as f64 - sea) / span;
    let top = match fit {
        LandFit::As(Some(given)) => given.top,
        _ => land.iter().map(|&i| u(i)).fold(0.0, f64::max),
    };
    let own_wt: Vec<f64> = match protect {
        Some(w) => w.iter().map(|&w| (f64::from(w) / f64::from(PROTECT_FULL_AT)).clamp(0.0, 1.0)).collect(),
        None => Vec::new(),
    };
    // Each cell's overflow point and each basin's shared weight (both `None` without `basins`).
    // Ruling LA (an): the basins are read on the reference where one is given (the causal belts' joined surface).
    let (pour, basin_wt) = match basins {
        Some((g, r)) => {
            let (_, w, pour) = spill_pour_and_basin_weight(r.unwrap_or(field), sea, &own_wt, g);
            (Some(pour), Some(w))
        }
        None => (None, None),
    };
    let wt = |i: usize| match basin_wt.as_ref().and_then(|b| b[i]) {
        Some(w) => w,
        None => own_wt.get(i).copied().unwrap_or(0.0),
    };
    // The cell's depth on `field` under its overflow point's `field` height, in `u` units (0 without `basins`, and on
    // every cell in no basin, whose overflow point is itself). Without a reference the overflow point's height is the
    // fill level itself (the fill copies it), so this is the depth under the spill as before, bit for bit; with one it
    // is the reference's depth less the reference's addition at the overflow point over the floor's (Ruling LA (an)).
    let depth = |i: usize| pour.as_ref().map_or(0.0, |p| ((f64::from(field[p[i] as usize]) - f64::from(field[i])) / span).max(0.0));
    let curve = |ui: f64, gamma: f64| {
        let v = (ui / top).min(1.0);
        if v > 0.0 { top * ((1.0 - LINEAR_SHARE) * js_exp(gamma * js_log(v)) + LINEAR_SHARE * v) } else { 0.0 }
    };
    // In no basin (`d == 0`): Ruling IH's blend, unchanged. In a basin: the spill level's blend, less the depth.
    let remap = |ui: f64, d: f64, w: f64, gamma: f64| {
        if d > 0.0 {
            let lvl = ui + d;
            let sill = w * lvl + (1.0 - w) * curve(lvl, gamma);
            // Floored at the linear share of the remapped sill: a basin deeper than the height its sill now
            // stands above the sea takes 95 % of that height as its depth and stays land (the land mask never
            // moves here).
            (sill - d).max(LINEAR_SHARE * sill)
        } else {
            w * ui + (1.0 - w) * curve(ui, gamma)
        }
    };
    let step = (land.len() / FIT_SAMPLES).max(1);
    let mut sample: Vec<(f64, f64, f64)> = land.iter().step_by(step).map(|&i| (u(i), depth(i), wt(i))).collect();
    let median_of = |sample: &[(f64, f64, f64)], gamma: f64| {
        let mut v: Vec<f64> = sample.iter().map(|&(ui, d, w)| remap(ui, d, w, gamma)).collect();
        let k = v.len() / 2;
        *v.select_nth_unstable_by(k, f64::total_cmp).1
    };
    let target = target_m / peak_m;
    // Ruling KQ (d): protected land holds the median out of reach, so fit the land the curve can move instead.
    if matches!(fit, LandFit::Own { refit_free: true }) && median_of(&sample, GAMMA_MAX) >= target {
        let free: Vec<_> = sample.iter().copied().filter(|&(_, _, w)| w < 1.0).collect();
        // Nothing movable: the curve moves no cell whatever gamma is, so the whole sample stands.
        if !free.is_empty() {
            sample = free;
        }
    }
    let median = |gamma: f64| median_of(&sample, gamma);
    let gamma = if let LandFit::As(Some(given)) = fit {
        given.gamma
    } else if median(1.0) <= target {
        return None;
    } else if median(GAMMA_MAX) >= target {
        GAMMA_MAX
    } else {
        // The remapped median falls monotonically with gamma; 40 halvings of [1, 8] is below 1e-11.
        let (mut lo, mut hi) = (1.0, GAMMA_MAX);
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if median(mid) > target { lo = mid } else { hi = mid }
        }
        hi
    };
    // Ruling KI: the lift's bound in `u` units; `None` keeps Ruling IL's blend below, expression for expression.
    let cap = lift_cap_m.map(|m| m / peak_m);
    let new: Vec<f32> = land
        .iter()
        .map(|&i| {
            let (ui, r) = (u(i), remap(u(i), depth(i), wt(i), gamma));
            let v = match cap {
                Some(c) => r + ki_lift_knee(keep * (ui - r), c),
                None => keep * ui + (1.0 - keep) * r,
            };
            (sea + v * span) as f32
        })
        .collect();
    for (&i, h) in land.iter().zip(new) {
        // f32 rounding must never put a land cell on or under the sea.
        if h as f64 > sea {
            field[i] = h;
        }
    }
    Some(LandCurve { gamma, top })
}

/// The field's depression-filled surface and each closed basin's shared protection weight, for
/// [`remap_land_heights`]' `basins`. The fill is a plain Priority-Flood (Barnes, Lehman & Mulla 2014,
/// without the epsilon, so a flat is not a basin), 4-connected like the lake classifier
/// (`cartalith_civ::build_water_bodies`), seeded where that classifier seeds it: every sea cell, the
/// top and bottom rows, and the side columns unless `wrap`. A basin is a 4-connected set of land cells
/// strictly under their fill level; its weight is the least `own_wt` over its cells and their
/// 4-neighbours (the rim holds the sill), `None` outside any basin. `own_wt` may be empty (no
/// protection: every basin's weight is 0). Must never change the field.
pub fn spill_and_basin_weight(field: &[f32], sea: f64, own_wt: &[f64], g: BasinGrid) -> (Vec<f32>, Vec<Option<f64>>) {
    let (fill, w, _) = spill_pour_and_basin_weight(field, sea, own_wt, g);
    (fill, w)
}

/// [`spill_and_basin_weight`], plus each cell's **overflow point** (Ruling LA (an)): the index of the unpooled cell
/// whose height is the cell's fill level, the cell the Priority-Flood reached the basin from; a cell in no basin is its
/// own. So `fill[i] == field[pour[i]]` bit for bit. [`remap_land_heights_on`] reads it to take a reference basin's
/// depth on another surface. Must never change the field or the fill (the pour is carried beside it).
fn spill_pour_and_basin_weight(field: &[f32], sea: f64, own_wt: &[f64], g: BasinGrid) -> (Vec<f32>, Vec<Option<f64>>, Vec<u32>) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let (gw, gh, n) = (g.gw, g.gh, field.len());
    let nbrs = |i: usize| {
        let (x, y) = (i % gw, i / gw);
        let mut v = [usize::MAX; 4];
        if x > 0 { v[0] = i - 1 } else if g.wrap { v[0] = i + gw - 1 }
        if x + 1 < gw { v[1] = i + 1 } else if g.wrap { v[1] = i + 1 - gw }
        if y > 0 { v[2] = i - gw }
        if y + 1 < gh { v[3] = i + gw }
        v
    };
    // Heights as order-preserving keys (`f32::total_cmp`'s bit trick), so the heap needs no float `Ord`.
    let key = |h: f32| {
        let b = h.to_bits() as i32;
        (b ^ ((((b >> 31) as u32) >> 1) as i32)) as i64
    };
    let mut fill = field.to_vec();
    let mut pour: Vec<u32> = (0..n as u32).collect();
    let mut done = vec![false; n];
    let mut heap = BinaryHeap::new();
    for i in 0..n {
        let (x, y) = (i % gw, i / gw);
        if (field[i] as f64) <= sea || y == 0 || y + 1 == gh || (!g.wrap && (x == 0 || x + 1 == gw)) {
            done[i] = true;
            heap.push(Reverse((key(fill[i]), i)));
        }
    }
    while let Some(Reverse((_, i))) = heap.pop() {
        for j in nbrs(i) {
            if j != usize::MAX && !done[j] {
                done[j] = true;
                // Flooded from `i`: `j` spills where `i` does (an unpooled `i` is its own overflow point).
                if fill[i] > fill[j] {
                    pour[j] = pour[i];
                }
                fill[j] = fill[j].max(fill[i]);
                heap.push(Reverse((key(fill[j]), j)));
            }
        }
    }
    let pooled = |i: usize| (field[i] as f64) > sea && fill[i] > field[i];
    let mut out = vec![None; n];
    let mut seen = vec![false; n];
    for s in 0..n {
        if seen[s] || !pooled(s) {
            continue;
        }
        seen[s] = true;
        let (mut cells, mut stack, mut w) = (Vec::new(), vec![s], f64::INFINITY);
        while let Some(i) = stack.pop() {
            cells.push(i);
            w = w.min(own_wt.get(i).copied().unwrap_or(0.0));
            for j in nbrs(i) {
                if j == usize::MAX {
                    continue;
                }
                w = w.min(own_wt.get(j).copied().unwrap_or(0.0));
                if !seen[j] && pooled(j) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        for i in cells {
            out[i] = Some(w);
        }
    }
    (fill, out, pour)
}

/// How far, in km, Ruling II's softened skirt carries the belt's protection out onto the lowered plain
/// ([`soften_belt_skirt`]'s blur radius; two passes reach twice it). **Labelled judgement, chosen by
/// measurement** (2026-11-29, `peak_refit_harness::measure_lowland_lakes`' `SK` rows, five seeds at
/// 800, 1 200 and 2 400 km): the belt weight rises from 0 to full protection over a few tens of km
/// (`orogen::OrogenTuning::belt_km` 30 km, three box passes), so a plateau's whole drop to the
/// remapped plain fell inside that band and the band's median slope doubled against the switch-off
/// world (34 / 29 / 17 m/km off, 62 / 55 / 35 with Ruling IH). At 45 km it is 49 / 46 / 33 with the
/// land median still on Earth's on 14 of 15 worlds (912345 at 800 km: 479 m, the fit at
/// [`GAMMA_MAX`]); 60 km softened more (47 / 43 / 30) but lifted three 800 km medians to 478-557 m,
/// because the skirt protects land the curve must then take from the rest, and 30 km barely moved
/// the slope (55 / 50 / 35). Ruling II: the median and the plateaus take precedence.
pub const SKIRT_KM: f64 = 45.0;

/// **Ruling II: the steep skirt where a protected belt meets the lowered plain, softened.** Returns a
/// protection weight in [`remap_land_heights`]' units: the belt's own full-protection share
/// `w = min(1, belt / PROTECT_FULL_AT)`, spread outward by two box-blur passes of radius `r` cells
/// (`r` from [`SKIRT_KM`]; `wrap` wraps east-west), taking the larger of the two at every cell, then
/// scaled back by [`PROTECT_FULL_AT`]. So the blend from a plateau's height to the curve's is spread
/// over a wider band and the plain near a range climbs to it instead of meeting a wall. Must never
/// lower any cell's protection (it is a `max`), so a plateau the remap protected stays exactly as
/// protected; `r == 0` returns the input's protection unchanged.
pub fn soften_belt_skirt(belt: &[f32], gw: usize, gh: usize, r: i64, wrap: bool) -> Vec<f32> {
    let w: Vec<f32> = belt.iter().map(|&b| (b / PROTECT_FULL_AT).clamp(0.0, 1.0)).collect();
    let mut out = w.clone();
    if r > 0 && gw * gh == belt.len() {
        let mut tmp = vec![0f32; w.len()];
        for _ in 0..2 {
            crate::box_h(&out, &mut tmp, gw, gh, r, wrap);
            crate::box_v(&tmp, &mut out, gw, gh, r);
        }
    }
    out.iter().zip(&w).map(|(&s, &w)| s.max(w) * PROTECT_FULL_AT).collect()
}

/// Tests of [`remap_land_heights`] and the belt protection on synthetic ramps, against literal heights and medians.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the remap's contract: the land mask is unchanged, the highest point keeps its
    /// height, no cell rises, unprotected cells keep their order, a fully protected cell keeps its
    /// height exactly (at weight `PROTECT_FULL_AT`), a half-weight cell sits halfway, and the land
    /// median lands on the target. MUTATION: drop the linear share, swap the bisection's branches,
    /// blend with `1 - w`, or move `PROTECT_FULL_AT` / `EARTH_MEDIAN_LAND_M`, and this goes red.
    #[test]
    fn remap_keeps_coast_crest_order_and_protected_cells() {
        let sea = 0.4;
        let peak = 6000.0;
        // A ramp of land from just above the sea to the crest, plus sea cells.
        let mut f: Vec<f32> = (0..1000).map(|i| (0.3 + 0.7 * i as f64 / 999.0) as f32).collect();
        let before = f.clone();
        let mut w = vec![0f32; f.len()];
        w[900] = 0.5; // one protected high cell, at exactly the full-protection weight
        w[950] = 0.25; // and one half protected
        let g = remap_land_heights(&mut f, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
        assert!(g > 1.0 && g < GAMMA_MAX, "a fitted curve: {g}");
        for i in 0..f.len() {
            assert_eq!(before[i] as f64 > sea, f[i] as f64 > sea, "land mask moved at {i}");
            assert!(f[i] <= before[i], "cell {i} rose");
        }
        assert_eq!(f[999], before[999], "the crest moved");
        assert_eq!(f[900], before[900], "a protected cell moved");
        // Half protected: halfway between its own height and the curve's (its neighbours are on the curve).
        let mid = 0.5 * (before[950] as f64 + 0.5 * (f[949] as f64 + f[951] as f64));
        assert!((f[950] as f64 - mid).abs() < 2e-3, "half-protected cell {} not near {mid}", f[950]);
        let land: Vec<f64> = (0..f.len()).filter(|&i| i != 900 && i != 950 && before[i] as f64 > sea).map(|i| f[i] as f64).collect();
        assert!(land.windows(2).all(|p| p[0] <= p[1]), "height order broken");
        let mut m: Vec<f64> = (0..f.len()).filter(|&i| f[i] as f64 > sea).map(|i| (f[i] as f64 - sea) / (1.0 - sea) * peak).collect();
        m.sort_by(f64::total_cmp);
        let med = m[m.len() / 2];
        assert!((med - 420.5).abs() < 15.0, "median {med} m, want about 420.5");
        // The lowest land cell (a hair above the sea) stays land.
        let first_land = (0..f.len()).find(|&i| before[i] as f64 > sea).unwrap();
        assert!(f[first_land] as f64 > sea);
        // Every unprotected cell keeps at least the linear share of its height: low land keeps a gradient.
        for i in (first_land..f.len()).filter(|&i| i != 900 && i != 950) {
            let (u0, u1) = (before[i] as f64 - sea, f[i] as f64 - sea);
            assert!(u1 >= 0.05 * u0 - 1e-6, "cell {i} lost its linear share: {u1} < 0.05 * {u0}");
        }
    }

    /// Protects: Ruling II's basin rule on a 60 x 60 ramp rising east with one 0.004-deep basin (the lake
    /// classifier's own depth, about 41 m here) whose sill is the cell west of it: with `basins` the basin keeps
    /// its depth below its sill, with and without a protection gradient across it, and no cell rises or goes
    /// under the sea; without, the curve flattens it; and a field with no basin remaps to the same bits with and
    /// without `basins`. MUTATION: drop `- d` (remap the floor as its sill), give each basin cell its own weight
    /// instead of the basin's least, or seed the fill from every cell, and this goes red.
    #[test]
    fn basins_keep_their_depth_and_nothing_else_moves() {
        let (gw, gh, sea, peak) = (60usize, 60usize, 0.4, 6000.0);
        let g = BasinGrid { gw, gh, wrap: false };
        let ramp: Vec<f32> = (0..gw * gh).map(|i| (0.41 + 0.59 * (i % gw) as f64 / (gw - 1) as f64) as f32).collect();
        let (mut a, mut b) = (ramp.clone(), ramp.clone());
        let ga = remap_land_heights(&mut a, sea, peak, None, None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
        let gb = remap_land_heights(&mut b, sea, peak, None, Some(g), EARTH_MEDIAN_LAND_M, 0.0, None, false);
        assert_eq!(ga, gb);
        assert_eq!(a, b, "a field with no basin must not move under the basin rule");
        let mut f = ramp.clone();
        let sill = 30 * gw + 11;
        let pit: Vec<usize> = (28..33).flat_map(|y| (12..17).map(move |x| y * gw + x)).collect();
        for &i in &pit {
            f[i] = f[sill] - 0.004;
        }
        let depth = |h: &[f32]| f64::from(h[sill]) - f64::from(h[30 * gw + 14]);
        let gradient: Vec<f32> = (0..gw * gh).map(|i| 0.5 * (i % gw) as f32 / (gw - 1) as f32).collect();
        for protect in [None, Some(gradient.as_slice())] {
            let (mut with, mut without) = (f.clone(), f.clone());
            remap_land_heights(&mut with, sea, peak, protect, Some(g), EARTH_MEDIAN_LAND_M, 0.0, None, false);
            remap_land_heights(&mut without, sea, peak, protect, None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
            assert!(depth(&without) < 0.002, "premise: the curve alone flattens the basin ({})", depth(&without));
            assert!((depth(&with) - 0.004).abs() < 1e-4, "the basin keeps its 0.004 below its sill: {}", depth(&with));
            for i in 0..f.len() {
                assert!(with[i] <= f[i] && with[i] as f64 > sea, "cell {i} rose or went under the sea");
            }
        }
    }

    /// Protects: Ruling LA (an)'s basin reference (`remap_land_heights_on`): on the 60 x 60 ramp of the test above, a
    /// 5 x 5 pit 0.004 under its east rim (the lake classifier's depth) that the ground leaves open to the west, and a
    /// reference (the ground with an envelope joined: +0.1 on the pit's other rims, +0.01 on the pit and its east rim)
    /// that closes it. Levelled with the reference, the joined surface (levelled ground plus the same envelope) keeps the
    /// pit 0.004 deep under its spill; levelled on the ground's own basins, the curve flattens it. A `None` reference is
    /// `remap_land_heights` bit for bit. The envelope is the same on the pit and its overflow rim here (no difference
    /// `de`); [`an_envelope_step_at_the_overflow_is_not_counted_twice`] covers a step. MUTATION: read the basins on
    /// `field` (`r.unwrap_or(field)` as `field`: no basin, the pit flattened), and this goes red.
    #[test]
    fn a_basin_of_the_reference_keeps_its_depth() {
        let (gw, gh, sea, peak) = (60usize, 60usize, 0.4, 6000.0);
        let g = BasinGrid { gw, gh, wrap: false };
        let ramp: Vec<f32> = (0..gw * gh).map(|i| (0.41 + 0.59 * (i % gw) as f64 / (gw - 1) as f64) as f32).collect();
        let (mut a, mut b) = (ramp.clone(), ramp.clone());
        assert_eq!(
            remap_land_heights(&mut a, sea, peak, None, Some(g), EARTH_MEDIAN_LAND_M, 0.0, None, false),
            remap_land_heights_on(&mut b, sea, peak, None, Some((g, None)), EARTH_MEDIAN_LAND_M, 0.0, None, false)
        );
        assert_eq!(a, b, "no reference: the remap as before");
        let at = |x: usize, y: usize| y * gw + x;
        let mut ground = ramp.clone();
        let mut env = vec![0f32; gw * gh];
        let rim = ramp[at(17, 30)];
        for y in 27..=33 {
            for x in 11..=17 {
                let i = at(x, y);
                let pit = (12..=16).contains(&x) && (28..=32).contains(&y);
                if pit {
                    ground[i] = rim - 0.004;
                }
                env[i] = if pit || (x == 17 && (28..=32).contains(&y)) { 0.01 } else { 0.1 };
            }
        }
        let join = |gr: &[f32]| -> Vec<f32> { gr.iter().zip(&env).map(|(&g, &e)| g + e).collect() };
        let reference = join(&ground);
        let (own_spill, _) = spill_and_basin_weight(&ground, sea, &[], g);
        assert!(own_spill[at(14, 30)] <= ground[at(14, 30)], "premise: the ground alone holds no basin at the pit");
        let depth = |gr: &[f32]| {
            let j = join(gr);
            let (spill, _) = spill_and_basin_weight(&j, sea, &[], g);
            f64::from(spill[at(14, 30)]) - f64::from(j[at(14, 30)])
        };
        assert!((depth(&ground) - 0.004).abs() < 1e-5, "premise: the joined pit is 0.004 deep ({})", depth(&ground));
        let (mut with, mut without) = (ground.clone(), ground.clone());
        remap_land_heights_on(&mut with, sea, peak, None, Some((g, Some(&reference))), EARTH_MEDIAN_LAND_M, 0.0, None, false);
        remap_land_heights_on(&mut without, sea, peak, None, Some((g, None)), EARTH_MEDIAN_LAND_M, 0.0, None, false);
        assert!(depth(&without) < 0.003, "premise: on the ground's own basins the curve flattens the pit ({})", depth(&without));
        assert!((depth(&with) - 0.004).abs() < 1e-4, "the pit keeps its 0.004 under its spill: {}", depth(&with));
        for i in 0..gw * gh {
            assert!(with[i] <= ground[i] && with[i] as f64 > sea, "cell {i} rose or went under the sea");
        }
    }

    /// Protects: Ruling LA (an)'s fix to the first build (`ee86f99b`, its verifier's finding): where the envelope stands
    /// higher on a basin's overflow point than on its floor by `de`, the levelled ground with the envelope joined again
    /// keeps the joined basin's depth. A 60 x 60 ramp falling east (0.01 a cell, so it spills east), a 5 x 5 pit on its
    /// low half (x 42-46, about 1.3 km, where the curve's slope is under 1) 0.004 (40 m) under its east rim on the ground, the envelope 0 on the pit, `de` on the east rim and `de + 0.1` on the
    /// other rims; the joined pit is then `40 m + de` deep. For `de` 100 m and 300 m (sea 0.4, peak 6 000 m: 0.01 and
    /// 0.03), with `keep` 0 and with Ruling IL's share and Ruling KI's cap, the depth after levelling is within 0.05 m of
    /// before. Why so tight: the remap is exact for an additive join (the overflow point lands on the curve, the floor its
    /// ground depth under it, and Ruling IL's and KI's lift is the same on both, as it reads `u - remap(u)`, equal at the
    /// floor and at the overflow point), so only f32 storage is left (about 1e-7 of the field, under a centimetre).
    /// MUTATIONS: the first build's depth, under the reference's spill on the reference
    /// (`f64::from(field[p[i] as usize]) - f64::from(field[i])` read on the reference instead of `field`): the pits end
    /// 140 to 166 m, 340 to 365 m, and with Ruling IL and KI 140 to 160 m, 340 to 359 m (measured 2026-12-20; on the
    /// upper half of the ramp, where the curve is steeper than 1, the same mutant made the pit shallower, 140 to 98 m, so
    /// the error's sign follows the slope); or `pour[j] = pour[i]` as `pour[j] = j as u32` (every basin flattened, 103 m).
    /// Either goes red.
    #[test]
    fn an_envelope_step_at_the_overflow_is_not_counted_twice() {
        let (gw, gh, sea, peak) = (60usize, 60usize, 0.4, 6000.0);
        let g = BasinGrid { gw, gh, wrap: false };
        let to_m = |d: f64| d / (1.0 - sea) * peak;
        let at = |x: usize, y: usize| y * gw + x;
        let ramp: Vec<f32> = (0..gw * gh).map(|i| (0.41 + 0.59 * (gw - 1 - i % gw) as f64 / (gw - 1) as f64) as f32).collect();
        for (de_m, keep, cap) in [(100.0, 0.0, None), (300.0, 0.0, None), (100.0, IL_KEEP_SHARE, Some(KI_LIFT_CAP_M)), (300.0, IL_KEEP_SHARE, Some(KI_LIFT_CAP_M))] {
            let de = (de_m / peak * (1.0 - sea)) as f32;
            let mut ground = ramp.clone();
            let mut env = vec![0f32; gw * gh];
            let rim = ramp[at(47, 30)];
            for y in 27..=33 {
                for x in 41..=47 {
                    let i = at(x, y);
                    let pit = (42..=46).contains(&x) && (28..=32).contains(&y);
                    if pit {
                        ground[i] = rim - 0.004;
                    }
                    env[i] = if pit { 0.0 } else if x == 47 && (28..=32).contains(&y) { de } else { de + 0.1 };
                }
            }
            let join = |gr: &[f32]| -> Vec<f32> { gr.iter().zip(&env).map(|(&g, &e)| g + e).collect() };
            let depth_m = |gr: &[f32]| {
                let j = join(gr);
                let (spill, _) = spill_and_basin_weight(&j, sea, &[], g);
                to_m(f64::from(spill[at(44, 30)]) - f64::from(j[at(44, 30)]))
            };
            let before = depth_m(&ground);
            assert!((before - (40.0 + de_m)).abs() < 0.1, "premise: the joined pit is 40 m + de deep ({before} m)");
            let reference = join(&ground);
            let mut lev = ground.clone();
            remap_land_heights_on(&mut lev, sea, peak, None, Some((g, Some(&reference))), EARTH_MEDIAN_LAND_M, keep, cap, false);
            let after = depth_m(&lev);
            assert!((after - before).abs() < 0.05, "de {de_m} m, keep {keep}: the joined pit was {before:.2} m deep, is {after:.2} m");
            for i in 0..gw * gh {
                assert!(lev[i] <= ground[i] && lev[i] as f64 > sea, "cell {i} rose or went under the sea");
            }
        }
    }

    /// Protects: Ruling II's skirt: protection is never lowered (a belt interior stays fully protected), it is
    /// carried outward over about two radii and no further, and `r = 0` changes nothing. MUTATION: take `min`
    /// instead of `max`, drop the blur passes, or scale back by 1 instead of `PROTECT_FULL_AT`, and this goes red.
    #[test]
    fn skirt_spreads_protection_outward_and_never_lowers_it() {
        let (gw, gh) = (100usize, 4usize);
        let belt: Vec<f32> = (0..gw * gh).map(|i| if i % gw < 50 { 1.0 } else { 0.0 }).collect();
        let soft = soften_belt_skirt(&belt, gw, gh, 5, false);
        for i in 0..gw * gh {
            assert!(soft[i] >= belt[i].min(PROTECT_FULL_AT), "protection lowered at {i}");
        }
        let at = |x: usize| soft[gw + x];
        assert!(at(10) >= PROTECT_FULL_AT && at(49) >= PROTECT_FULL_AT, "the belt interior stays fully protected");
        assert!(at(50) > 0.1 && at(55) > 0.0 && at(55) < at(50), "protection carried out past the edge, falling");
        assert!(at(61) < 1e-6, "and no further than two radii: {}", at(61));
        assert_eq!(soften_belt_skirt(&belt, gw, gh, 0, false), belt.iter().map(|&b| (b / PROTECT_FULL_AT).clamp(0.0, 1.0) * PROTECT_FULL_AT).collect::<Vec<_>>());
    }

    /// Protects: Ruling IL's blend: with `keep` = `IL_KEEP_SHARE` every land cell sits a quarter of the way from the
    /// unblended curve's height (same fitted gamma) to its own, protected cells and the crest do not move, no cell
    /// rises or reaches the sea, and the median ends between the curve's and the substrate's. MUTATION: set
    /// `IL_KEEP_SHARE` to 0.2 or 0.3, blend with `1 - keep`, or drop the blend, and this goes red.
    #[test]
    fn keep_share_blends_each_cell_toward_its_own_height() {
        let (sea, peak) = (0.4, 6000.0);
        let ramp: Vec<f32> = (0..1000).map(|i| (0.3 + 0.7 * i as f64 / 999.0) as f32).collect();
        let mut w = vec![0f32; ramp.len()];
        w[900] = 0.5;
        let (mut a, mut b) = (ramp.clone(), ramp.clone());
        let ga = remap_land_heights(&mut a, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
        let gb = remap_land_heights(&mut b, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, IL_KEEP_SHARE, None, false);
        assert_eq!(ga, gb, "the curve is fitted before the blend");
        let med = |f: &[f32]| {
            let mut m: Vec<f64> = f.iter().filter(|&&h| h as f64 > sea).map(|&h| (h as f64 - sea) / (1.0 - sea) * peak).collect();
            m.sort_by(f64::total_cmp);
            m[m.len() / 2]
        };
        for i in 0..ramp.len() {
            let (u0, ua, ub) = (ramp[i] as f64 - sea, a[i] as f64 - sea, b[i] as f64 - sea);
            if u0 <= 0.0 {
                assert_eq!(b[i], ramp[i], "a sea cell moved at {i}");
                continue;
            }
            // A quarter of its own height plus three quarters of the curve's (a literal 0.25: the share measured
            // against the owner's guides and chosen by the owner).
            assert!((ub - (0.25 * u0 + 0.75 * ua)).abs() < 1e-6, "cell {i}: {ub} is not a quarter of the way from {ua} to {u0}");
            assert!(b[i] <= ramp[i] && ub > 0.0, "cell {i} rose or reached the sea");
        }
        assert_eq!(b[900], ramp[900], "a protected cell moved");
        assert_eq!(b[999], ramp[999], "the crest moved");
        let (m_off, m_a, m_b) = (med(&ramp), med(&a), med(&b));
        assert!(m_a < m_b && m_b < m_off, "median {m_b} m not between the curve's {m_a} and the substrate's {m_off}");
    }

    /// Protects: Ruling KI's knee at literal points: half the cap keeps 98.5 % of the lift (`1 / 1.0625^(1/4)`),
    /// the cap comes out at `2^(-1/4)` of itself, twice it at `2 / 17^(1/4)`, a huge lift stays under the cap, and
    /// a lift at or under 0 or a cap at or under 0 passes unchanged. MUTATION: use `q2` instead of `q2 * q2` (a p=2
    /// knee), drop one `.sqrt()`, or drop the `l <= 0.0` guard (a negative lift's sign survives, but `c <= 0.0`
    /// divides by zero), and this goes red.
    #[test]
    fn knee_keeps_small_lifts_and_holds_large_ones_under_the_cap() {
        let c = 0.1;
        assert!((ki_lift_knee(0.05, c) - 0.05 / 1.0625f64.powf(0.25)).abs() < 1e-15);
        assert!((ki_lift_knee(0.05, c) / 0.05 - 0.98496).abs() < 1e-5, "half the cap keeps 98.5 %");
        assert!((ki_lift_knee(c, c) - c * 2f64.powf(-0.25)).abs() < 1e-15, "the cap comes out at 84 % of itself");
        assert!((ki_lift_knee(2.0 * c, c) - 2.0 * c / 17f64.powf(0.25)).abs() < 1e-15);
        // Ten caps' worth of lift (a 5.75 km lift at the shipped 575 m: far past any measured) comes out 0.99998 of the cap.
        let huge = ki_lift_knee(10.0 * c, c);
        assert!(huge < c && huge > 0.9999 * c, "a large lift approaches the cap from below: {huge}");
        assert_eq!(ki_lift_knee(-0.02, c), -0.02, "a negative lift passes unchanged");
        assert_eq!(ki_lift_knee(0.0, c), 0.0);
        assert_eq!(ki_lift_knee(0.05, 0.0), 0.05, "no cap, no bound");
        // Strictly increasing and never above the lift or the cap, across ten caps' worth of lift.
        let mut prev = 0.0;
        for k in 1..=10_000 {
            let l = k as f64 * 1e-4;
            let y = ki_lift_knee(l, c);
            assert!(y > prev && y <= l && y < c, "lift {l}: {y} after {prev}");
            prev = y;
        }
    }

    /// Protects: Ruling KI's bounded blend in `remap_land_heights`: with a cap every land cell sits at its curve value
    /// plus the knee of Ruling IL's lift (the same fitted gamma), so no cell rises more than the cap above its curve
    /// value and a cell whose lift is a tenth of the cap keeps it almost whole; the height order, the protected cell,
    /// the crest and the sea are kept, and no cell rises. With `keep` at 0 a cap moves nothing, and with no cap the
    /// result is Ruling IL's bit for bit. MUTATION: use `ui` in place of `r` before the knee, or divide the cap by
    /// `span` in place of `peak_m`, and this goes red.
    #[test]
    fn bounded_blend_caps_each_lift_and_keeps_the_rest() {
        let (sea, peak) = (0.4, 6000.0);
        let ramp: Vec<f32> = (0..1000).map(|i| (0.3 + 0.7 * i as f64 / 999.0) as f32).collect();
        let mut w = vec![0f32; ramp.len()];
        w[900] = 0.5;
        let cap_m = 300.0;
        let (mut a, mut il, mut ki) = (ramp.clone(), ramp.clone(), ramp.clone());
        let ga = remap_land_heights(&mut a, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
        remap_land_heights(&mut il, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, IL_KEEP_SHARE, None, false);
        let gk = remap_land_heights(&mut ki, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, IL_KEEP_SHARE, Some(cap_m), false);
        assert_eq!(ga, gk, "the curve is fitted before the bound");
        assert_ne!(il, ki, "premise: the ramp's upper lifts exceed the cap");
        let m = |h: f32| (h as f64 - sea) / (1.0 - sea) * peak;
        let mut small = 0;
        for i in 0..ramp.len() {
            if ramp[i] as f64 <= sea {
                assert_eq!(ki[i], ramp[i], "a sea cell moved at {i}");
                continue;
            }
            let (r, lift_il, lift_ki) = (m(a[i]), m(il[i]) - m(a[i]), m(ki[i]) - m(a[i]));
            assert!(lift_ki <= cap_m + 1e-3 && lift_ki <= lift_il + 1e-3, "cell {i}: lift {lift_ki} m over the cap or IL's {lift_il}");
            assert!(ki[i] <= ramp[i] && m(ki[i]) > 0.0 && m(ki[i]) >= r - 1e-3, "cell {i} rose, reached the sea or fell under its curve value");
            if lift_il > 1.0 && lift_il < 0.1 * cap_m {
                small += 1;
                assert!(lift_ki > 0.999 * lift_il, "cell {i}: a small lift {lift_il} m came out at {lift_ki}");
            }
            if i > 0 && ramp[i - 1] as f64 > sea && i != 900 && i - 1 != 900 {
                assert!(ki[i] >= ki[i - 1], "the height order broke at {i}");
            }
        }
        assert!(small > 10, "premise: the ramp has small lifts ({small})");
        assert_eq!(ki[900], ramp[900], "a protected cell moved");
        assert_eq!(ki[999], ramp[999], "the crest moved");
        // `keep` at 0: a cap has nothing to bound, and the curve comes out bit for bit.
        let mut zero = ramp.clone();
        remap_land_heights(&mut zero, sea, peak, Some(&w), None, EARTH_MEDIAN_LAND_M, 0.0, Some(cap_m), false);
        assert_eq!(zero, a, "a cap with no share moved the curve");
    }

    /// Protects: the shipped bound, `KI_LIFT_CAP_M`, against a literal: every land cell of a 6 km ramp lifts by
    /// `l / (1 + (l / 575 m)^4)^(1/4)` of Ruling IL's lift `l` in metres (the cap measured against the owner's guide of
    /// about 15 % more frozen land than Ruling II's world, `docs/evidence/frozen-heights-ki-2026-12-13/`), and the
    /// ramp's largest lifts reach past the knee. MUTATION: set `KI_LIFT_CAP_M` to 550 or 600, and this goes red.
    #[test]
    fn shipped_cap_is_575_m() {
        let (sea, peak) = (0.4, 6000.0);
        let ramp: Vec<f32> = (0..1000).map(|i| (0.3 + 0.7 * i as f64 / 999.0) as f32).collect();
        let (mut a, mut il, mut ki) = (ramp.clone(), ramp.clone(), ramp.clone());
        remap_land_heights(&mut a, sea, peak, None, None, EARTH_MEDIAN_LAND_M, 0.0, None, false);
        remap_land_heights(&mut il, sea, peak, None, None, EARTH_MEDIAN_LAND_M, IL_KEEP_SHARE, None, false);
        remap_land_heights(&mut ki, sea, peak, None, None, EARTH_MEDIAN_LAND_M, IL_KEEP_SHARE, Some(KI_LIFT_CAP_M), false);
        let m = |h: f32| (h as f64 - sea) / (1.0 - sea) * peak;
        let mut past_knee = 0;
        for i in (0..ramp.len()).filter(|&i| ramp[i] as f64 > sea) {
            let (l, got) = (m(il[i]) - m(a[i]), m(ki[i]) - m(a[i]));
            let want = l / (1.0 + (l / 575.0).powi(4)).powf(0.25);
            assert!((got - want).abs() < 0.05, "cell {i}: lift {got:.3} m, the 575 m knee gives {want:.3} m of {l:.1}");
            past_knee += usize::from(l > 575.0);
        }
        assert!(past_knee > 10, "premise: the ramp's lifts reach past the cap ({past_knee} cells)");
    }

    /// Protects: Ruling KQ (d)'s refit in `remap_land_heights`. Where protected land alone keeps the median out of reach
    /// (60 % of the land protected, at 1 500 m and over) the fit without it stops at the literal 8 and flattens the free
    /// land; with `refit_free` the free land's own median lands on Earth's 420.5 m, at a smaller gamma, and protected
    /// cells, the crest, the coast and the sea still do not move. A world whose median is reachable is bit for bit the
    /// same either way. MUTATIONS: `w < 1.0` as `w >= 0.0` (the whole land again) or as `w >= 1.0`, or dropping
    /// `median_of(&sample, GAMMA_MAX) >= target` (every world refitted), and this goes red.
    #[test]
    fn a_mostly_protected_world_is_fitted_on_its_free_land() {
        let (sea, peak) = (0.4, 6000.0);
        let m = |h: f32| (h as f64 - sea) / (1.0 - sea) * peak;
        // 100 sea cells, 400 free land cells from 10 m to 4 000 m, 600 protected from 1 500 m to the crest.
        let at = |metres: f64| (sea + metres / peak * (1.0 - sea)) as f32;
        let mut f = vec![0.3f32; 100];
        f.extend((0..400).map(|i| at(10.0 + 3990.0 * i as f64 / 399.0)));
        f.extend((0..600).map(|i| at(1500.0 + 4500.0 * i as f64 / 599.0)));
        let w: Vec<f32> = (0..f.len()).map(|i| if i >= 500 { 0.5 } else { 0.0 }).collect();
        let (mut old, mut new) = (f.clone(), f.clone());
        assert_eq!(remap_land_heights(&mut old, sea, peak, Some(&w), None, 420.5, 0.0, None, false), 8.0, "premise: the whole land's median is out of reach");
        let g = remap_land_heights(&mut new, sea, peak, Some(&w), None, 420.5, 0.0, None, true);
        assert!(g > 1.0 && g < 4.0, "a fitted curve: {g}");
        assert!((m(new[300]) - 420.5).abs() < 10.0, "the free land's median {:.0} m is not Earth's", m(new[300]));
        assert!(m(old[300]) < 150.0, "premise: the old fit flattens the free land ({:.0} m)", m(old[300]));
        assert_eq!((&new[..100], &new[500..]), (&f[..100], &f[500..]), "a sea or protected cell moved");
        assert!((100..500).all(|i| new[i] as f64 > sea && new[i] <= f[i]), "a free cell rose or reached the sea");
        // Reachable: 20 % protected. The switch moves nothing.
        let w: Vec<f32> = (0..f.len()).map(|i| if i >= 900 { 0.5 } else { 0.0 }).collect();
        let (mut a, mut b) = (f.clone(), f.clone());
        let ga = remap_land_heights(&mut a, sea, peak, Some(&w), None, 420.5, 0.0, None, false);
        assert!(ga < 8.0, "premise: the median is reachable ({ga})");
        assert_eq!((ga, a), (remap_land_heights(&mut b, sea, peak, Some(&w), None, 420.5, 0.0, None, true), b), "a reachable world moved");
    }

    /// Protects [`LandFit::As`] (C-7's ground): land levelled as another was comes out as the other did, to the bit, wherever the two were the same, though its own curve would be another, for a lower median and for a
    /// lower highest peak alike; and as a land that was not levelled it is not levelled. MUTATIONS: `As` with a top or an exponent of its own; `As(None)` fitted as its own; red.
    #[test]
    fn land_levelled_as_another_differs_only_where_it_differed() {
        let (sea, peak) = (0.4, 6000.0);
        let field: Vec<f32> = (0..400).map(|i| 0.38 + 0.6 * (i as f32 / 400.0)).collect();
        let level = |f: &[f32], fit| {
            let mut f = f.to_vec();
            let curve = remap_land_heights_as(&mut f, sea, peak, None, None, 500.0, 0.0, None, fit);
            (f, curve)
        };
        let own = LandFit::Own { refit_free: false };
        let (whole, curve) = level(&field, own);
        assert!(curve.is_some(), "premise: levelled");
        // A field without the other's higher half: its median and its highest cell are lower.
        let mut low = field.clone();
        low[200..].fill(0.45);
        assert!(level(&low, own).1 != curve, "premise: a curve of its own");
        assert!(level(&low, LandFit::As(curve)).0[..200] == whole[..200]);
        assert_eq!(level(&low, LandFit::As(curve)).1, curve);
        assert!(level(&field, LandFit::As(None)) == (field.clone(), None));
    }

    /// A world already at or under the target is not touched (no lifting toward it).
    /// Protects: the remap's no-lift rule: a world already at or under the target median is returned unchanged (the call answers 1.0), so the remap only ever lowers land.
    #[test]
    fn low_world_is_untouched() {
        let mut f: Vec<f32> = (0..100).map(|i| (0.4 + 0.05 * i as f64 / 99.0) as f32).collect();
        let before = f.clone();
        assert_eq!(remap_land_heights(&mut f, 0.4, 6000.0, None, None, EARTH_MEDIAN_LAND_M, 0.0, None, false), 1.0);
        assert_eq!(f, before);
    }
}
