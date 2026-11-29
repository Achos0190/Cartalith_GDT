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
//! **What it must never do.**
//! - Move a cell across the land/sea split at this stage: a sea cell is never touched, and the curve
//!   is positive for every `u > 0` (a cell that f32 rounding would put on the sea keeps its height).
//! - Raise any cell (`gamma >= 1` and `u / U <= 1`).
//! - Run on the parity path: the engine reaches it only through `WorldParams::hypsometry_earth`,
//!   `false` in `WorldParams::defaults` and every golden (`DECISIONS.md` §7p).
//! - Read the host's `libm`: the power is `js_exp(gamma * js_log(v))`, so a seeded world is the
//!   same on every platform.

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

/// The most land cells the median fit samples (every `k`-th land cell, deterministic): the fit's
/// cost stays flat at 2048 x 1311. Judgement; a 200 000-sample median is within a few hundredths of
/// a per cent of the full one.
const FIT_SAMPLES: usize = 200_000;

/// Remaps land heights in place (see the module doc) and returns the fitted `gamma` (1.0: no cell
/// moved, because the land median was already at or below the target, or there is no land).
/// `protect`, when given, is a per-cell weight (`>= PROTECT_FULL_AT` is fully protected).
///
/// # Panics
/// If `protect` is given and is not `field.len()` long.
pub fn remap_land_heights(field: &mut [f32], sea: f64, peak_m: f64, protect: Option<&[f32]>, target_m: f64) -> f64 {
    if let Some(w) = protect {
        assert_eq!(w.len(), field.len(), "hypsometry: protect weight is not the field's size");
    }
    let span = (1.0 - sea).max(1e-9);
    let land: Vec<usize> = (0..field.len()).filter(|&i| field[i] as f64 > sea).collect();
    if land.is_empty() || peak_m <= 0.0 {
        return 1.0;
    }
    let u = |i: usize| (field[i] as f64 - sea) / span;
    let top = land.iter().map(|&i| u(i)).fold(0.0, f64::max);
    let wt = |i: usize| protect.map_or(0.0, |w| (f64::from(w[i]) / f64::from(PROTECT_FULL_AT)).clamp(0.0, 1.0));
    let remap = |ui: f64, w: f64, gamma: f64| {
        let v = ui / top;
        let r = if v > 0.0 { top * ((1.0 - LINEAR_SHARE) * js_exp(gamma * js_log(v)) + LINEAR_SHARE * v) } else { 0.0 };
        w * ui + (1.0 - w) * r
    };
    let step = (land.len() / FIT_SAMPLES).max(1);
    let sample: Vec<(f64, f64)> = land.iter().step_by(step).map(|&i| (u(i), wt(i))).collect();
    let median = |gamma: f64| {
        let mut v: Vec<f64> = sample.iter().map(|&(ui, w)| remap(ui, w, gamma)).collect();
        let k = v.len() / 2;
        *v.select_nth_unstable_by(k, f64::total_cmp).1
    };
    let target = target_m / peak_m;
    if median(1.0) <= target {
        return 1.0;
    }
    let gamma = if median(GAMMA_MAX) >= target {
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
    let new: Vec<f32> = land.iter().map(|&i| (sea + remap(u(i), wt(i), gamma) * span) as f32).collect();
    for (&i, h) in land.iter().zip(new) {
        // f32 rounding must never put a land cell on or under the sea.
        if h as f64 > sea {
            field[i] = h;
        }
    }
    gamma
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects the remap's contract: the land mask is unchanged, the highest point keeps its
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
        let g = remap_land_heights(&mut f, sea, peak, Some(&w), EARTH_MEDIAN_LAND_M);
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

    /// A world already at or under the target is not touched (no lifting toward it).
    #[test]
    fn low_world_is_untouched() {
        let mut f: Vec<f32> = (0..100).map(|i| (0.4 + 0.05 * i as f64 / 99.0) as f32).collect();
        let before = f.clone();
        assert_eq!(remap_land_heights(&mut f, 0.4, 6000.0, None, EARTH_MEDIAN_LAND_M), 1.0);
        assert_eq!(f, before);
    }
}
