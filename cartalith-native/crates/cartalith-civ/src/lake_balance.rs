//! **RR-6, the per-basin lake water balance** (`RIVER_REALISM_SCOPE.md` RR-6;
//! owner Ruling ES item 4 "Measure first", then Ruling ET, 2026-11-12: *"In
//! regards to the lakes, make it the new default on setting"*).
//!
//! Today ([`crate::build_water_bodies`]) every pooled above-sea cell deeper
//! than [`crate::LAKE_DEPTH`] and wetter than [`crate::LAKE_RAIN`] is lake, and
//! every lake stands at its spill height whatever feeds it. The balance
//! (`LAKE_FILL_RESEARCH.md` Part 1(b)) lets a closed lake's area adjust until
//! evaporation over it matches its inflow: a lake holds water only where
//! inflow covers evaporation, otherwise it is smaller or a **playa**.
//!
//! **Unit: a pool**, a 4-connected component of above-sea cells deeper than
//! `LAKE_DEPTH` under the fill level, whatever their rain (the balance
//! replaces the per-cell rain test). Per pool:
//! * inflow `I` = the highest routed discharge (`flow_discharge`, rain-weighted
//!   cell-units, mean 1 a cell) among its cells: the water the network brings
//!   to it, the rain on the pool included; **times [`RUNOFF_SHARE`]** in
//!   production (owner choice 2026-11-13, *"Runoff share of rain"*), because
//!   only a fraction of the rain that falls on a catchment reaches a basin as
//!   water (the rest is evaporated or transpired on the way);
//! * evaporation per pool cell `e(T) = EVAP_AT_25 * clamp(T, 0, T_MAX) / 25`
//!   in the same cell-units;
//! * the balanced lake is the lowest `k` cells (by height) with
//!   `sum(e) <= I`; all cells means the pool spills and keeps its level; a
//!   balanced lake cell must stand `LAKE_DEPTH` under the balanced level
//!   (the margin rule), or, under owner Ruling JN (2026-12-07,
//!   `WorldParams::lake_inflow_fill`), merely under it: a pool that does not
//!   spill holds every cell its inflow pays for, so its lake grows with its
//!   inflow instead of jumping from all playa to all lake.
//!
//! **One implementation.** [`lake_pools`] is called by [`apply_lake_balance`]
//! (generation) and by `cartalith-godot/tests/params_it/lake_balance_harness.rs` (the
//! measurement), so the harness cannot drift from what ships.
//!
//! **A playa** is the dry floor of a pool the balance emptied. It is *not* a
//! new water-body class: the classification stays 0/1/2 so every consumer of
//! lakes keeps its meaning, and the cell is land, drawn by the climate biome
//! beneath it (arid country reads as sand). Recorded as the minimal choice in
//! Ruling ET. The dried floor is marked separately in `WaterBodies::playa`
//! (built by `render::water_bodies_floored_balanced`), which the salt-flat tint
//! and the trade salt-lake source read; it never moves the classification.
//!
//! Must never run with a missing or wrong-length flow or temperature field
//! (no value is not a plausible value: the classification is then left as
//! `build_water_bodies` made it), and never touches an ocean or below-sea cell.

use crate::{LAKE_DEPTH, WaterBodies};

/// Open-water evaporation at a mean annual temperature of 25 degrees C, in the
/// discharge's cell-units (1 = the map's mean rain per cell). **Labelled
/// judgement** (RR-6 harness, Ruling ES): tropical open-water evaporation of
/// about 2 m a year against a global mean precipitation near 1 m a year
/// (textbook orders, SECONDARY), so a warm lake cell loses about twice a mean
/// cell's rain.
pub const EVAP_AT_25: f64 = 2.0;
/// The temperature above which evaporation stops rising in this proxy.
/// **Labelled judgement** (the Thornthwaite-shaped curve flattens in the
/// tropics; 35 C is the upper end of the mean annual temperatures the climate
/// stage produces).
pub const T_MAX: f64 = 35.0;
/// The reference temperature of [`EVAP_AT_25`].
const T_REF: f64 = 25.0;

/// The share of a catchment's rain that reaches a basin as inflow (owner choice
/// 2026-11-13, *"Runoff share of rain"*; `DELTA_GEOMETRY_RESEARCH.md` 14.10).
/// **Calibrated judgement, with the literature as its frame, not its source.**
/// Observed mean annual runoff coefficients run from about 0.05 (arid) to 0.6
/// (humid), around 0.35 for the land's global mean (textbook orders,
/// SECONDARY, recalled), and the Budyko/Fu curve (Fu 1981) gives the same
/// span from aridity. This model's inflow is the highest routed discharge in
/// a pool, which carries the rain of the whole upstream catchment, and the
/// Fu share read at the pool's own climate sat at the clamp floor on all
/// three measured worlds (a pool in dry country is fed by a wetter
/// catchment), so a climate-dependent share was measured and dropped:
/// clamped to 0.1..0.6 it shrank the lakes 33 % and 60 % on seeds 483920 and
/// 912345 (and 0.3..0.8 gave 31 % and 50 %), and clamped to 0.5..0.8 it was
/// identical to a flat 0.5. The constant is the one the owner's target
/// selects: with it, lake area on the three measured worlds (246371, 483920,
/// 912345; GPU on) lands within about 20 % of its size before basin routing
/// (`tests/params_it/lake_runoff_measurement.rs`): at 0.58, +7 %, -19 % and +15 %; below
/// about 0.555 seed 483920 is more than 20 % smaller, and at 0.60 a large basin
/// on 912345 spills and its area jumps +31 %, so the window is narrow and the
/// constant sits near its top.
pub const RUNOFF_SHARE: f64 = 0.58;

/// The runoff share under owner Ruling JN's rule (`WorldParams::lake_inflow_fill`, a pool that does not spill
/// holds every cell its inflow pays for). Dropping the second `LAKE_DEPTH` margin keeps water [`RUNOFF_SHARE`]'s
/// calibration had thrown away (+53 % on 246371, +19 % on 483920 at 40 075 km, about 0 on 912345 at 0.58;
/// `docs/evidence/lake-balance-2026-12-07/`), so the share is re-picked for this rule with the same target the
/// owner set on 2026-11-13: lake area on 246371, 483920 and 912345 (GPU on, floored, as the app draws it) near
/// its size before basin routing and near what the margin rule draws at [`RUNOFF_SHARE`]. **Calibrated
/// judgement**, measured on 2026-12-07 by `cartalith-godot/tests/params_it/lake_runoff_measurement.rs` (`BR_GPU=1`, its
/// "inflow fill share sweep" line over 0.25..0.58): 0.45 is the share whose worst world is closest on both
/// counts, cells against before basin routing / against the margin rule: 246371 158 633 (+7.1 % / +5.1 %),
/// 483920 91 321 (+1.7 % / +1.0 %), 912345 17 692 (+2.0 % / -6.8 %). At 0.40 912345 reads -14.4 % against the
/// margin rule; at 0.50 246371 reads +9.1 % against before. The area moves smoothly with the share (no step
/// between 0.25 and 0.58 on any world). Figures in `docs/evidence/lake-inflow-fill-2026-12-07/README.md`.
/// [`RUNOFF_SHARE`] stays what the margin rule reads, so a world made before the ruling regenerates with the
/// lakes it had.
pub const RUNOFF_SHARE_FILL: f64 = 0.45;

/// Evaporation from one lake cell at mean temperature `t`, in cell-units. Linear in `t` between 0 and [`T_MAX`], scaled so 25 C
/// gives [`EVAP_AT_25`]; a colder cell does not go negative and a hotter one does not exceed the [`T_MAX`] value.
pub fn lake_evaporation(t: f32) -> f64 {
    EVAP_AT_25 * (t as f64).clamp(0.0, T_MAX) / T_REF
}

/// One pool and its balance: a closed basin's cells, the cells the balance leaves wet, its inflow and evaporation and whether it
/// spills. Derived data for the water-body pass; it must never be edited by hand, because `level` and `balanced` are one result.
pub struct LakePool {
    /// Every cell of the pool.
    pub cells: Vec<usize>,
    /// The cells that hold water under the balance.
    pub balanced: Vec<usize>,
    /// Inflow `I`.
    pub inflow: f64,
    /// Evaporation over the whole pool (the spill-level area).
    pub e_spill: f64,
    /// Whether the whole pool is held (inflow covers evaporation at spill).
    pub spills: bool,
    /// The balanced surface height: the spill level when `spills`, else the
    /// height of the first cell left dry.
    pub level: f32,
}

/// The 4-neighbours of cell `i` on a `gw` by `gh` grid, in the order left, right, up, down; left and right wrap across the seam when `wrap` is set, up and down never do.
fn nb4(i: usize, gw: usize, gh: usize, wrap: bool) -> impl Iterator<Item = usize> {
    let (x, y) = (i % gw, i / gw);
    let l = if x > 0 { Some(i - 1) } else if wrap { Some(i + gw - 1) } else { None };
    let r = if x + 1 < gw { Some(i + 1) } else if wrap { Some(i + 1 - gw) } else { None };
    let u = if y > 0 { Some(i - gw) } else { None };
    let d = if y + 1 < gh { Some(i + gw) } else { None };
    [l, r, u, d].into_iter().flatten()
}

/// The pools of a world and each one's balance at evaporation scale `ek`
/// (`1.0` the model, `0.0` the do-nothing control where every pool spills).
/// `fill` is [`WaterBodies::fill_level`]. `share` scales every pool's inflow:
/// [`RUNOFF_SHARE`] in production, `1.0` the whole discharge (Ruling ET's
/// model, which the harness and the measurement's before arm name explicitly).
/// A `share` that is not finite and in `(0, 1]` returns no pools: nothing is
/// balanced on a guessed value. `inflow_fill` is owner Ruling JN's rule
/// (`WorldParams::lake_inflow_fill`): a pool that does not spill holds every
/// paid cell strictly under its balanced level; `false` keeps the margin rule
/// (a balanced cell must stand `LAKE_DEPTH` under that level), which empties a
/// pool shallower than two `LAKE_DEPTH`s whatever its inflow. A spilling pool
/// is the same under both: every one of its cells already stands `LAKE_DEPTH`
/// under the spill level. Must never hold a cell its inflow does not pay for.
#[allow(clippy::too_many_arguments)]
pub fn lake_pools(field: &[f32], flow: &[f32], temp: &[f32], fill: &[f32], gw: usize, gh: usize, sea: f64, wrap: bool, ek: f64, share: f64, inflow_fill: bool) -> Vec<LakePool> {
    let n = gw * gh;
    if !(share.is_finite() && share > 0.0 && share <= 1.0) {
        return Vec::new();
    }
    let deep = |i: usize| field[i] as f64 > sea && (fill[i] - field[i]) as f64 > LAKE_DEPTH;
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for s in 0..n {
        if seen[s] || !deep(s) {
            continue;
        }
        let mut cells = vec![s];
        seen[s] = true;
        let mut k = 0;
        while k < cells.len() {
            let i = cells[k];
            k += 1;
            for j in nb4(i, gw, gh, wrap) {
                if !seen[j] && deep(j) {
                    seen[j] = true;
                    cells.push(j);
                }
            }
        }
        let inflow = share * cells.iter().map(|&i| flow[i] as f64).filter(|q| q.is_finite()).fold(0.0, f64::max);
        let mut by_h = cells.clone();
        by_h.sort_by(|&a, &b| field[a].total_cmp(&field[b]));
        let e_spill: f64 = cells.iter().map(|&i| ek * lake_evaporation(temp[i])).sum();
        let mut acc = 0.0;
        let mut keep = 0;
        for &i in &by_h {
            let e = ek * lake_evaporation(temp[i]);
            if acc + e > inflow {
                break;
            }
            acc += e;
            keep += 1;
        }
        let spills = keep == by_h.len();
        let level = if spills { cells.iter().map(|&i| fill[i]).fold(f32::MIN, f32::max) } else { field[by_h[keep]] };
        // Ruling JN: the paid cells under the level the budget reaches, judged by the very surface the map will draw
        // for them (`fill - LAKE_DEPTH` after `apply_lake_balance` lowers `fill`), so the classification and the drawn
        // shore cannot disagree by an f32 step; a cell AT the level (a tie with the first dry cell) stands in no
        // water. Otherwise the margin rule, the second `LAKE_DEPTH` the ruling drops. A spilling pool holds every cell
        // under either filter (each pool cell stands `LAKE_DEPTH` under its own fill, and `drawn` is above the spill).
        let balanced: Vec<usize> = if inflow_fill {
            let drawn = inflow_fill_level(level);
            by_h[..keep].iter().copied().filter(|&i| fill[i].min(drawn) as f64 - LAKE_DEPTH > field[i] as f64).collect()
        } else {
            by_h[..keep].iter().copied().filter(|&i| (level - field[i]) as f64 > LAKE_DEPTH).collect()
        };
        out.push(LakePool { cells, balanced, inflow, e_spill, spills, level });
    }
    out
}

/// Ruling JN's fill level for a pool balanced at `level`: the largest `f32` whose drawn surface
/// (`fill - LAKE_DEPTH` in `f64`, the arithmetic of `render::shore_margins_with`) does not stand above `level`, so
/// the first dry cell is never drawn wet and every cell the surface stands above is lake. Rounding
/// `level + LAKE_DEPTH` to the nearest `f32` alone can land one step high (a tie at the level then reads wet on
/// the map and dry in the classification). Must never return a level whose surface is above `level`.
pub fn inflow_fill_level(level: f32) -> f32 {
    let d = (level as f64 + LAKE_DEPTH) as f32;
    if d as f64 - LAKE_DEPTH > level as f64 { d.next_down() } else { d }
}

/// What [`apply_lake_balance`] changed: how many pools were examined and how many cells flipped each way. Counts only, so a
/// caller can report or test a pass that changed nothing (all zero, the default).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LakeBalanceReport {
    /// Pools examined.
    pub pools: usize,
    /// Cells that were lake and are now land (playa floor).
    pub cells_dried: usize,
    /// Cells that were land and are now lake (a river feeds a pool the rain
    /// gate left dry).
    pub cells_flooded: usize,
}

/// Applies the balance to a freshly built [`WaterBodies`] (before Ruling CC's
/// floor and the forced lakes, so those see the balanced water): every pool
/// cell is lake exactly when the balance holds it, and a pool that does not
/// spill gets its `fill_level` lowered so the drawn shoreline
/// (`fill_level - LAKE_DEPTH`) contours the same water this classification
/// holds: to the balanced level under the margin rule, to the level plus one
/// `LAKE_DEPTH` under Ruling JN's `inflow_fill` (its cells stand merely under
/// the level, so the drawn surface is the level itself, to within one `f32`
/// step). `flow` and `temp` must be `gw * gh` long or nothing changes and the
/// default report returns. `share` and `inflow_fill` are [`lake_pools`]'s:
/// production passes [`RUNOFF_SHARE`] with the margin rule and
/// [`RUNOFF_SHARE_FILL`] with Ruling JN's, the measurement's before arm `1.0`.
#[allow(clippy::too_many_arguments)]
pub fn apply_lake_balance(wb: &mut WaterBodies, field: &[f32], flow: &[f32], temp: &[f32], gw: usize, gh: usize, sea: f64, world: bool, share: f64, inflow_fill: bool) -> LakeBalanceReport {
    let n = gw * gh;
    let mut rep = LakeBalanceReport::default();
    if n == 0 || field.len() < n || flow.len() != n || temp.len() != n || wb.classification.len() != n || wb.fill_level.len() != n {
        return rep;
    }
    let pools = lake_pools(field, flow, temp, &wb.fill_level, gw, gh, sea, world, 1.0, share, inflow_fill);
    rep.pools = pools.len();
    for q in &pools {
        let keep: std::collections::HashSet<usize> = q.balanced.iter().copied().collect();
        // The drawn surface is `fill_level - LAKE_DEPTH`: the level itself under Ruling JN (cells merely under it are
        // lake), one `LAKE_DEPTH` below it under the margin rule (cells that far under it are lake).
        let drawn = if inflow_fill { inflow_fill_level(q.level) } else { q.level };
        for &i in &q.cells {
            let was = wb.classification[i] == 2;
            let now = keep.contains(&i);
            wb.classification[i] = if now { 2 } else { 0 };
            if was && !now {
                rep.cells_dried += 1;
            } else if !was && now {
                rep.cells_flooded += 1;
            }
            if !q.spills {
                wb.fill_level[i] = wb.fill_level[i].min(drawn);
            }
        }
    }
    rep
}

/// Tests of the lake balance on a 9 by 5 plateau with a three-cell bowl. Test code only.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::build_water_bodies;

    // Width of the test plateau (see the doc on `bowl`).
    const GW: usize = 9;
    // Height of the test plateau.
    const GH: usize = 5;
    // The sea level of the test world, below every plateau and bowl height, so no cell is ocean.
    const SEA: f64 = 0.1;

    /// A 9x5 plateau at 0.6 with a three-cell bowl (heights 0.50, 0.52, 0.54)
    /// in the middle row, so the flood fills it to the rim and every bowl cell
    /// is deeper than `LAKE_DEPTH`. Returns the field and the bowl's indices.
    fn bowl() -> (Vec<f32>, [usize; 3]) {
        let mut f = vec![0.6f32; GW * GH];
        let at = |x: usize| 2 * GW + x;
        f[at(3)] = 0.50;
        f[at(4)] = 0.52;
        f[at(5)] = 0.54;
        (f, [at(3), at(4), at(5)])
    }

    /// Test helper: classifies the bowl world with `rain` everywhere, puts `inflow` on the first bowl cell and `temp` everywhere, runs the balance at full share and returns the water bodies, the report and the bowl's cell indices.
    fn run(inflow: f32, temp: f32, rain: f32) -> (WaterBodies, LakeBalanceReport, [usize; 3]) {
        let (field, cells) = bowl();
        let rainfall = vec![rain; GW * GH];
        let mut wb = build_water_bodies(&field, GW, GH, SEA, false, Some(&rainfall));
        let mut flow = vec![0.0f32; GW * GH];
        flow[cells[0]] = inflow;
        let rep = apply_lake_balance(&mut wb, &field, &flow, &vec![temp; GW * GH], GW, GH, SEA, false, 1.0, false);
        (wb, rep, cells)
    }

    /// Test helper: for each bowl cell, whether the classification calls it a lake (class 2).
    fn lakes(wb: &WaterBodies, cells: [usize; 3]) -> [bool; 3] {
        [wb.classification[cells[0]] == 2, wb.classification[cells[1]] == 2, wb.classification[cells[2]] == 2]
    }

    /// Protects: the evaporation proxy's three literal anchors: 2.0 at 25 C,
    /// flat above 35 C, zero below freezing (the constants' labelled
    /// judgements; a mutant on any one fails here).
    #[test]
    fn evaporation_curve_anchors() {
        assert_eq!(lake_evaporation(25.0), 2.0);
        assert!((lake_evaporation(35.0) - 2.8).abs() < 1e-12);
        assert!((lake_evaporation(50.0) - 2.8).abs() < 1e-12);
        assert_eq!(lake_evaporation(-5.0), 0.0);
    }

    /// Protects: the spill case: inflow 10 covers 3 cells x 2.0, so the whole
    /// bowl stays lake and its fill level is untouched.
    #[test]
    fn inflow_covering_evaporation_keeps_the_whole_lake() {
        let (wb, rep, cells) = run(10.0, 25.0, 1.0);
        assert_eq!(lakes(&wb, cells), [true, true, true]);
        assert_eq!(rep, LakeBalanceReport { pools: 1, cells_dried: 0, cells_flooded: 0 });
        assert!(wb.fill_level[cells[2]] > 0.59, "a spilling pool keeps its spill level");
    }

    /// Protects: the shrink case: inflow 5 pays for two cells (4.0), the
    /// shallowest-bed third dries, and the pool's fill level drops to the
    /// first dry cell's height so the drawn shore agrees (0.54).
    #[test]
    fn partial_inflow_shrinks_the_lake_and_lowers_its_level() {
        let (wb, rep, cells) = run(5.0, 25.0, 1.0);
        assert_eq!(lakes(&wb, cells), [true, true, false]);
        assert_eq!(rep.cells_dried, 1);
        assert_eq!(wb.fill_level[cells[0]], 0.54);
        assert_eq!(wb.fill_level[cells[1]], 0.54);
    }

    /// Protects: the tie: inflow exactly equal to two cells' evaporation (4.0)
    /// holds two cells (`acc + e > inflow` is strict). A `>=` would hold one.
    #[test]
    fn inflow_equal_to_evaporation_holds_the_cell() {
        let (wb, _, cells) = run(4.0, 25.0, 1.0);
        assert_eq!(lakes(&wb, cells), [true, true, false]);
    }

    /// Protects: the playa: inflow 1 cannot pay for even one cell (2.0), so the
    /// whole bowl is dry land and counted as dried.
    #[test]
    fn starved_basin_is_a_playa() {
        let (wb, rep, cells) = run(1.0, 25.0, 1.0);
        assert_eq!(lakes(&wb, cells), [false, false, false]);
        assert_eq!(rep.cells_dried, 3);
        assert!(wb.classification.iter().all(|&c| c != 2));
    }

    /// Protects: the replacement of the rain gate: a bowl the per-cell rain test
    /// leaves dry (rain 0.0 under `LAKE_RAIN`) is a lake when a river feeds it.
    #[test]
    fn river_fed_basin_in_dry_country_is_a_lake() {
        let (field, cells) = bowl();
        let dry = vec![0.0f32; GW * GH];
        let before = build_water_bodies(&field, GW, GH, SEA, false, Some(&dry));
        assert_eq!(lakes(&before, cells), [false, false, false], "premise: the rain test leaves it dry");
        let (wb, rep, cells) = run(10.0, 25.0, 0.0);
        assert_eq!(lakes(&wb, cells), [true, true, true]);
        assert_eq!(rep.cells_flooded, 3);
    }

    /// Protects: the do-nothing control: at 0 C nothing evaporates, so even a
    /// pool with no inflow spills.
    #[test]
    fn no_evaporation_means_every_pool_spills() {
        let (wb, _, cells) = run(0.0, 0.0, 1.0);
        assert_eq!(lakes(&wb, cells), [true, true, true]);
    }

    /// Protects: "no value is not a plausible value": a flow field of the
    /// wrong length changes nothing and reports nothing.
    #[test]
    fn missing_fields_leave_the_classification_alone() {
        let (field, _) = bowl();
        let rain = vec![1.0f32; GW * GH];
        let mut wb = build_water_bodies(&field, GW, GH, SEA, false, Some(&rain));
        let before = wb.classification.clone();
        let rep = apply_lake_balance(&mut wb, &field, &[], &vec![25.0; GW * GH], GW, GH, SEA, false, 1.0, true);
        assert_eq!(rep, LakeBalanceReport::default());
        assert_eq!(wb.classification, before);
    }

    /// Protects: the share's reach into the balance (a literal at each side of
    /// its edge): the bowl's inflow of 10 pays for three cells at 25 C (3 x 2.0
    /// = 6.0). At share 1.0 it is a lake; at share 0.5 only 5.0 arrives and the
    /// shallowest-bed third dries; at share 0.25 (2.5) one cell remains; and a
    /// share outside `(0, 1]` or non-finite balances nothing.
    #[test]
    fn the_runoff_share_scales_the_inflow() {
        let (field, cells) = bowl();
        let rain = vec![1.0f32; GW * GH];
        let mut flow = vec![0.0f32; GW * GH];
        flow[cells[0]] = 10.0;
        let temp = vec![25.0f32; GW * GH];
        let run = |share: f64| {
            let mut wb = build_water_bodies(&field, GW, GH, SEA, false, Some(&rain));
            let rep = apply_lake_balance(&mut wb, &field, &flow, &temp, GW, GH, SEA, false, share, false);
            (lakes(&wb, cells), rep.pools)
        };
        assert_eq!(run(1.0).0, [true, true, true]);
        assert_eq!(run(0.5).0, [true, true, false]);
        assert_eq!(run(0.25).0, [true, false, false]);
        let untouched = lakes(&build_water_bodies(&field, GW, GH, SEA, false, Some(&rain)), cells);
        for bad in [0.0, -0.5, 1.5, f64::NAN, f64::INFINITY] {
            assert_eq!(run(bad), (untouched, 0), "share {bad}");
        }
    }

    /// Protects: the shipped constant against drifting out of the window the
    /// measurement chose it in (0.56 to 0.59, `RUNOFF_SHARE`'s doc). The bounds
    /// are the measurement's, not read back from the constant.
    #[test]
    fn the_shipped_share_is_inside_the_measured_window() {
        assert!((0.56..0.59).contains(&RUNOFF_SHARE));
    }

    /// Protects: Ruling JN's share against drifting out of the window its
    /// sweep measured (`RUNOFF_SHARE_FILL`'s doc; `lake_runoff_measurement`,
    /// 2026-12-07): from about 0.43 to 0.50 every calibration world stays
    /// within 10 % of both its area before basin routing and the margin rule's
    /// area at `RUNOFF_SHARE`; at 0.42 912345 reads -11.4 % against the margin
    /// rule. The bounds are the measurement's, not read back from the constant.
    #[test]
    fn the_inflow_fill_share_is_inside_the_measured_window() {
        assert!((0.43..=0.50).contains(&RUNOFF_SHARE_FILL));
    }

    /// A shallow pool for Ruling JN: the 9x5 plateau at 0.6 with six bowl
    /// cells in the middle row at 0.5900 to 0.5935 (0.0007 apart). Every cell
    /// is deeper than `LAKE_DEPTH` under the rim (0.0065 to 0.0100), the
    /// deepest under two `LAKE_DEPTH`s, and the whole span (0.0035) is under
    /// one `LAKE_DEPTH`, so the margin rule can hold no cell of a pool that
    /// does not spill: the cliff found on seed 51203 (a 1 255-cell pool, 85 %
    /// paid, 2.05 `LAKE_DEPTH` deep, held 0). No comparison sits within
    /// 0.0005 of a threshold, so f32 rounding cannot decide a case.
    fn shallow_pool() -> (Vec<f32>, [usize; 6]) {
        let mut f = vec![0.6f32; GW * GH];
        let at = |x: usize| 2 * GW + x + 1;
        let cells = [at(0), at(1), at(2), at(3), at(4), at(5)];
        for (k, &i) in cells.iter().enumerate() {
            f[i] = 0.5900 + 0.0007 * k as f32;
        }
        (f, cells)
    }

    /// Test helper: the shallow pool balanced at 25 C (2.0 a cell, 12.0 for all six) with inflow 12.0 on its
    /// deepest cell scaled by `share`; returns the water bodies and how many pool cells are lake.
    fn shallow_run(share: f64, inflow_fill: bool) -> (WaterBodies, usize) {
        let (field, cells) = shallow_pool();
        let rain = vec![1.0f32; GW * GH];
        let mut wb = build_water_bodies(&field, GW, GH, SEA, false, Some(&rain));
        assert!(cells.iter().all(|&i| wb.classification[i] == 2), "premise: the flood pools all six cells");
        let mut flow = vec![0.0f32; GW * GH];
        flow[cells[0]] = 12.0;
        apply_lake_balance(&mut wb, &field, &flow, &vec![25.0f32; GW * GH], GW, GH, SEA, false, share, inflow_fill);
        let held = cells.iter().filter(|&&i| wb.classification[i] == 2).count();
        (wb, held)
    }

    /// Protects: Ruling JN's rule against its cliff. Sweeping the share from
    /// 0.01 to 1.00, the margin rule holds 0 cells until the pool spills and
    /// then all six (the premise: the fixture reaches the second margin); the
    /// inflow-fill rule holds exactly the cells the inflow pays for
    /// (`floor(12 * share / 2)`, six once it spills), so the count rises one
    /// cell at a time. Mutants: the inflow-fill branch never taken (the
    /// `held == paid` check), the switch ignored so the margin arm fills too
    /// (the staircase premise).
    #[test]
    fn a_shallow_pool_holds_what_its_inflow_pays_for_with_no_staircase() {
        let (mut fill_seen, mut margin_seen) = (Vec::new(), Vec::new());
        for s in 1..=100 {
            let share = s as f64 / 100.0;
            let paid = ((12.0 * share / 2.0).floor() as usize).min(6);
            let (_, held) = shallow_run(share, true);
            assert_eq!(held, paid, "inflow fill at share {share}: held {held}, paid {paid}");
            fill_seen.push(held);
            margin_seen.push(shallow_run(share, false).1);
        }
        assert!(fill_seen.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] <= 1), "monotone, one cell at a time: {fill_seen:?}");
        assert_eq!(fill_seen.first(), Some(&0));
        assert_eq!(fill_seen.last(), Some(&6));
        // The margin rule's staircase, the premise: nothing until the pool spills at share 1.0.
        assert!(margin_seen[..99].iter().all(|&h| h == 0), "{margin_seen:?}");
        assert_eq!(margin_seen[99], 6);
    }

    /// Protects: the drawn shore agrees with the classification under Ruling
    /// JN: for every pool cell, lake exactly when `fill_level - LAKE_DEPTH`
    /// (the surface `render::shore_margins_with` draws) stands above its bed,
    /// in the shore's own f64 arithmetic; a pool that spills keeps the flood's
    /// spill level. Mutant: the drawn level without `+ LAKE_DEPTH` (the margin
    /// rule's `q.level`) leaves held cells within `LAKE_DEPTH` of the level
    /// drawn dry, and fails here.
    #[test]
    fn the_inflow_fill_shore_contours_the_water_it_holds() {
        let (field, cells) = shallow_pool();
        for share in [0.2, 0.45, 0.7, 0.9] {
            let (wb, held) = shallow_run(share, true);
            assert!(held > 0 && held < 6, "premise: a partial pool at share {share} ({held})");
            for &i in &cells {
                let drawn_wet = wb.fill_level[i] as f64 - LAKE_DEPTH > field[i] as f64;
                assert_eq!(wb.classification[i] == 2, drawn_wet, "share {share}, cell {i}");
            }
        }
        let (wb, held) = shallow_run(1.0, true);
        assert_eq!(held, 6);
        let flood = build_water_bodies(&field, GW, GH, SEA, false, Some(&vec![1.0f32; GW * GH]));
        assert!(cells.iter().all(|&i| wb.fill_level[i] == flood.fill_level[i]), "a spilling pool keeps its spill level");
    }

    /// Protects: [`inflow_fill_level`]'s promise on every bed height of the
    /// shallow pool and across a sweep of levels: the drawn surface never
    /// stands above the level and is within one `f32` step of it. Mutant: the
    /// `next_down` branch dropped (plain rounding) fails on a level whose
    /// `level + LAKE_DEPTH` rounds up.
    #[test]
    fn the_inflow_fill_level_draws_the_surface_at_the_level() {
        let mut rounded_up = 0;
        for k in 0..20_000 {
            let level = 0.30f32 + k as f32 * 3.1e-5;
            let d = inflow_fill_level(level);
            let surface = d as f64 - LAKE_DEPTH;
            assert!(surface <= level as f64, "level {level}: surface {surface} above it");
            assert!(d.next_up() as f64 - LAKE_DEPTH > level as f64, "level {level}: not the largest such f32");
            rounded_up += usize::from((level as f64 + LAKE_DEPTH) as f32 != d);
        }
        assert!(rounded_up > 0, "premise: some levels round up, so the branch is reached");
    }

    /// Protects: a paid cell AT the balanced level (a tie with the first dry
    /// cell) holds no water under Ruling JN: two cells at 0.5907, inflow 5.0
    /// pays for two cells, the level is the second 0.5907, so only 0.5900 is
    /// lake. Mutant: the inflow-fill branch holding every paid cell
    /// (`by_h[..keep]` unfiltered) holds the tied cell.
    #[test]
    fn a_cell_at_the_level_is_the_shore_not_the_lake() {
        let (mut field, cells) = shallow_pool();
        field[cells[2]] = field[cells[1]];
        let rain = vec![1.0f32; GW * GH];
        let mut wb = build_water_bodies(&field, GW, GH, SEA, false, Some(&rain));
        let mut flow = vec![0.0f32; GW * GH];
        flow[cells[0]] = 5.0;
        apply_lake_balance(&mut wb, &field, &flow, &vec![25.0f32; GW * GH], GW, GH, SEA, false, 1.0, true);
        let lake: Vec<bool> = cells.iter().map(|&i| wb.classification[i] == 2).collect();
        assert_eq!(lake, [true, false, false, false, false, false]);
    }
}
