//! **Lake balance: what share of the rain-test lakes the balance removes, measured four ways on the worlds the
//! earlier figures came from** (2026-12-07; `OUTSTANDING_WORK.md` row "Lake balance: ... removed share 93/65/65 %
//! vs harness 74-90 % unexplained", audit C 2026-11-12).
//!
//! The balance (`cartalith_civ::lake_balance`) is one implementation, so two figures that differ are two different
//! MEASURES or two different INPUTS (world width in km, GPU on or off, basin routing, the runoff share), never two
//! implementations. This harness prints, for each world configuration and each inflow share, every candidate
//! "removed share" side by side so the difference is a column, not a guess:
//!
//! - `cells_dried / rain_lake_cells`: of the cells the rain test calls lake (`build_water_bodies`), the share the
//!   balance turns to land (`LakeBalanceReport::cells_dried`, the playa floor);
//! - `vanish / lakes`: of the lakes (pools holding at least one rain-test lake cell, the harness's unit), the share
//!   the balance empties entirely (`balanced` empty);
//! - `shrink+vanish / lakes`: the same plus every lake that keeps under 90 % of its cells (the harness's `Shrink`
//!   threshold, `SAME_SHARE`);
//! - `pool_cells_not_held / pool_cells`: of every cell of every pool (deep ground under the fill level, wet or dry),
//!   the share the balance does not hold; this counts the dry pools the rain test never called lake, which is why
//!   it is the largest;
//! - `non_spilling pool share`: pools whose inflow cannot cover the evaporation at the spill level.
//!
//! Two further columns: how much of the water the inflow pays for the margin rule's second `LAKE_DEPTH` then
//! discards in non-spilling pools (`pools: the inflow pays for N cells`), and the lake total under owner Ruling JN's
//! rule (`lake_pools(.., inflow_fill: true)`, every paid cell of a non-spilling pool under its level), plus a share
//! sweep of both. Finding (2026-12-07, `STATUS.md`): the margin is applied twice, once to define the pool under its
//! spill level and again under the lowered balanced level, so a shallow pool is all lake (it spills) or all playa
//! whatever its inflow (on seed 51203 the pools of 1 255 and 199 cells whose inflow pays for 85 % and 79 % of their
//! area hold nothing; their deepest cells are 2.05 and 1.75 `LAKE_DEPTH` under the spill); the margin rule's total
//! is a staircase in the share. Until Ruling JN was built this harness priced the inflow-fill rule with its own walk;
//! since then both arms are the shipped `lake_pools`, so the figures are the shipped balance's.
//!
//! **Must never** pin a value or change generated output: it only reports. Never un-ignore it (it generates
//! large worlds).
//!
//! ```text
//! cargo test --release -p cartalith-godot --test params_it lake_removed_share_measurement:: -- --ignored --nocapture --test-threads=1
//! ```
//! `LRS_CONFIGS` is a comma list of names (default all): `h246371`, `h483920`, `h912345` (the harness's worlds, GPU
//! off, 1 200 km for the two small ones), `a483920`, `a912345` (the app's width, 40 075 km), `o51203` (the owner's
//! 2048 x 1024 world from `fixtures/owner_world_51203_params.txt`, with the three switches a New World turns on).
//! `LRS_GPU=1` runs the GPU stages. `LRS_BASIN=0` switches basin routing off (the rules before Ruling EV, which is
//! what the 2026-11-12 figures were made under).
#![allow(dead_code)]

// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use cartalith_civ::lake_balance::{RUNOFF_SHARE, RUNOFF_SHARE_FILL, lake_pools};
use cartalith_civ::{LAKE_DEPTH, build_water_bodies};
use cartalith_engine::{WorldParams, generate_terrain};

/// The window of cells the owner's 2026-11-13 screenshots show (`river_basin_routing_measurement.rs`), `x0, y0, x1, y1`.
const OWNER_WINDOW: (usize, usize, usize, usize) = (35, 50, 295, 463);

/// The harness's "shrink" threshold: a lake keeping under 90 % of its cells counts as shrunk (`lake_balance_harness.rs`).
const SAME_SHARE: f64 = 0.10;

/// The owner's 123-row World info dump over the app's defaults, with the three switches a New World now turns on
/// (rough routing, the lake balance, shared trunks), as `river_basin_routing_measurement.rs` builds its `after` arm.
fn owner_world() -> WorldParams {
    let mut p = params::defaults();
    for line in include_str!("../fixtures/owner_world_51203_params.txt").lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let (k, v) = (k.trim(), v.trim());
        let val = match v {
            "true" => params::Value::Bool(true),
            "false" => params::Value::Bool(false),
            num => params::Value::Num(num.parse::<f64>().unwrap_or_else(|_| panic!("unparsable {k}: {num}"))),
        };
        assert_eq!(params::set(&mut p, k, val), params::Outcome::Applied, "{k}");
    }
    (p.gw, p.gh, p.tect.seed, p.map_width_km) = (2048, 1024, 51_203, 40_075.0);
    p.rough_routing = true;
    p.lake_balance = true;
    p.civ.merge_ways = true;
    p
}

/// The parameters of a named configuration; an unknown name panics so a typo cannot pass for a world.
fn config(name: &str) -> WorldParams {
    let mut p = params::defaults();
    match name {
        "h246371" => (p.gw, p.gh, p.tect.seed, p.map_width_km, p.river_density) = (2048, 1311, 246_371, 40_075.0, 1.55),
        "h483920" | "h912345" => (p.gw, p.gh, p.tect.seed, p.map_width_km, p.river_density) = (1024, 656, name[1..].parse().unwrap(), 1_200.0, 1.0),
        "a483920" | "a912345" => (p.gw, p.gh, p.tect.seed, p.map_width_km) = (1024, 656, name[1..].parse().unwrap(), 40_075.0),
        "o51203" => p = owner_world(),
        other => panic!("unknown configuration {other}"),
    }
    p.use_gpu = std::env::var("LRS_GPU").is_ok_and(|v| v == "1");
    if std::env::var("LRS_BASIN").is_ok_and(|v| v == "0") {
        p.basin_routing = false;
    }
    p
}

/// One row of numbers for one world, one share, over the cells `keep` selects (the whole map, or the owner's window).
/// The columns are the margin rule's (the balance before Ruling JN); `fill_share` prices Ruling JN's rule beside it,
/// pool by pool, at its own share (`RUNOFF_SHARE_FILL` in the app).
fn report(label: &str, ws: &cartalith_engine::WorldState, p: &WorldParams, share: f64, fill_share: f64, keep: &dyn Fn(usize) -> bool) {
    let (gw, gh, wrap, sea) = (p.gw, p.gh, p.world, ws.sea_level);
    let flood = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
    let pools = lake_pools(&ws.field, &ws.flow_discharge, &ws.temperature, &flood.fill_level, gw, gh, sea, wrap, 1.0, share, false);
    // Ruling JN's rule at its share: the same pools (the pool walk reads neither the share nor the rule), in order.
    let filled = lake_pools(&ws.field, &ws.flow_discharge, &ws.temperature, &flood.fill_level, gw, gh, sea, wrap, 1.0, fill_share, true);
    assert_eq!(pools.len(), filled.len(), "one pool walk under both rules");
    let rain_lake = |i: usize| flood.classification[i] == 2 && ws.field[i] as f64 > sea;
    let (mut l0, mut b_in_l0, mut dried, mut flooded) = (0usize, 0usize, 0usize, 0usize);
    let (mut lakes, mut vanish, mut shrunk) = (0usize, 0usize, 0usize);
    let (mut pool_cells, mut held_cells, mut nonspill, mut nonspill_cells, mut l0_in_nonspill) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut npools = 0usize;
    let (mut paid, mut held_nonspill, mut paid_none_held) = (0usize, 0usize, 0usize);
    let (mut fill_held, mut fill_pools_paid_none) = (0usize, 0usize);
    let (mut fill_paid, mut fill_held_nonspill) = (0usize, 0usize);
    // The cells a non-spilling pool's inflow can pay for, before any filter: the same walk as `lake_pools` (cells by
    // height, evaporation accumulated against the inflow), so the gap between this and what a rule holds is exactly that
    // rule's cost. Counted over the pool's cells in `keep`.
    let paid_of = |q: &cartalith_civ::lake_balance::LakePool| -> usize {
        let mut by_h: Vec<usize> = q.cells.clone();
        by_h.sort_by(|&a, &b| ws.field[a].total_cmp(&ws.field[b]));
        let mut acc = 0.0;
        let mut k = 0usize;
        for &i in &by_h {
            let e = cartalith_civ::lake_balance::lake_evaporation(ws.temperature[i]);
            if acc + e > q.inflow {
                break;
            }
            acc += e;
            k += 1;
        }
        by_h[..k].iter().filter(|&&i| keep(i)).count()
    };
    for (q, f) in pools.iter().zip(&filled) {
        let sel: Vec<usize> = q.cells.iter().copied().filter(|&i| keep(i)).collect();
        if sel.is_empty() {
            continue;
        }
        npools += 1;
        let fill_now = f.balanced.iter().filter(|&&i| keep(i)).count();
        fill_held += fill_now;
        // A pool whose inflow pays for its lowest cell (the walk's first step) and that holds nothing: the margin rule's
        // cliff; under Ruling JN's rule it can only be a tie at the level, so this column should read 0.
        let lowest = f.cells.iter().copied().min_by(|&a, &b| ws.field[a].total_cmp(&ws.field[b])).expect("a pool has a cell");
        if !f.spills && f.balanced.is_empty() && f.inflow >= cartalith_civ::lake_balance::lake_evaporation(ws.temperature[lowest]) {
            fill_pools_paid_none += 1;
        }
        if !f.spills {
            fill_paid += paid_of(f);
            fill_held_nonspill += fill_now;
        }
        let held: std::collections::HashSet<usize> = q.balanced.iter().copied().collect();
        let today = sel.iter().filter(|&&i| rain_lake(i)).count();
        let now = sel.iter().filter(|&&i| held.contains(&i)).count();
        let kept_of_today = sel.iter().filter(|&&i| rain_lake(i) && held.contains(&i)).count();
        l0 += today;
        b_in_l0 += kept_of_today;
        dried += today - kept_of_today;
        flooded += now - kept_of_today;
        pool_cells += sel.len();
        held_cells += now;
        if !q.spills {
            // The margin rule's cost: what the inflow pays for (`paid_of`) against what the `LAKE_DEPTH` margin holds.
            let k = paid_of(q);
            paid += k;
            held_nonspill += sel.iter().filter(|&&i| held.contains(&i)).count();
            if k > 0 && q.balanced.is_empty() {
                paid_none_held += 1;
            }
            nonspill += 1;
            nonspill_cells += sel.len();
            l0_in_nonspill += today;
        }
        if today > 0 && std::env::var("LRS_POOLS").is_ok() {
            let (cx, cy) = (sel.iter().map(|&i| i % gw).sum::<usize>() / sel.len(), sel.iter().map(|&i| i / gw).sum::<usize>() / sel.len());
            let t = sel.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / sel.len() as f64;
            // How deep the pool is under its spill level, in `LAKE_DEPTH`s: a pool whose deepest cell is under two of
            // them cannot hold a partial lake, because a balanced cell must stand one `LAKE_DEPTH` under the lowered level.
            let deepest = sel.iter().map(|&i| (flood.fill_level[i] - ws.field[i]) as f64 / LAKE_DEPTH).fold(0.0, f64::max);
            println!("    pool at ({cx}, {cy}): {} cells, rain-test lake {today} -> held {now} (kept {kept_of_today}), inflow {:.1}, evaporation at spill {:.1}, spills {}, mean T {t:.1}, deepest cell {deepest:.2} LAKE_DEPTH under the spill", sel.len(), q.inflow, q.e_spill, q.spills);
        }
        if today > 0 {
            lakes += 1;
            if kept_of_today == 0 {
                vanish += 1;
            }
            if (now as f64) < today as f64 * (1.0 - SAME_SHARE) {
                shrunk += 1;
            }
        }
    }
    // The harness's own validity: the fixture reaches the code (a world with rain-test lakes and pools), and over the
    // whole map the walk above agrees cell for cell with what `apply_lake_balance` reports, so a figure printed here is
    // the shipped balance's and not a second implementation's (the module doc's "one implementation").
    if label == "whole map" {
        assert!(l0 > 0 && npools > 0, "{label}: no rain-test lake or no pool -- the fixture did not reach the code");
        let mut wb = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
        let rep = cartalith_civ::lake_balance::apply_lake_balance(&mut wb, &ws.field, &ws.flow_discharge, &ws.temperature, gw, gh, sea, wrap, share, false);
        assert_eq!((npools, dried, flooded), (rep.pools, rep.cells_dried, rep.cells_flooded), "the harness's walk must equal apply_lake_balance's report");
        let mut wf = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
        cartalith_civ::lake_balance::apply_lake_balance(&mut wf, &ws.field, &ws.flow_discharge, &ws.temperature, gw, gh, sea, wrap, fill_share, true);
        let lake_in_pools = filled.iter().flat_map(|q| q.cells.iter()).filter(|&&i| wf.classification[i] == 2).count();
        assert_eq!(lake_in_pools, fill_held, "Ruling JN's arm: the pools' lake cells must equal apply_lake_balance's classification");
    }
    let pc = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "  {label} share {share:.2}: pools {npools} | rain-test lake cells {l0}, kept {b_in_l0}, dried {dried} ({:.0} %), flooded {flooded} | lakes {lakes}: vanish {vanish} ({:.0} %), shrink-or-vanish {} ({:.0} %) | pool cells {pool_cells}, not held {} ({:.0} %) | non-spilling pools {nonspill} ({:.0} % of pools, {:.0} % of pool cells, {:.0} % of rain-test lake cells)",
        pc(dried, l0),
        pc(vanish, lakes),
        vanish.max(shrunk),
        pc(vanish.max(shrunk), lakes),
        pool_cells - held_cells,
        pc(pool_cells - held_cells, pool_cells),
        pc(nonspill, npools),
        pc(nonspill_cells, pool_cells),
        pc(l0_in_nonspill, l0),
    );
    println!(
        "    non-spilling pools: the inflow pays for {paid} cells, the LAKE_DEPTH margin then holds {held_nonspill} ({:.0} % of what was paid); {paid_none_held} pools are paid for at least one cell and hold none",
        pc(held_nonspill, paid)
    );
    println!(
        "    total balanced lake cells: margin rule {held_cells}; Ruling JN's inflow fill at share {fill_share:.2}: {fill_held} ({:+.0} %), {fill_pools_paid_none} non-spilling pools with a paid cell hold none; the rain test held {l0}",
        100.0 * (fill_held as f64 / held_cells.max(1) as f64 - 1.0)
    );
    println!(
        "    inflow fill at share {fill_share:.2}, non-spilling pools: the inflow pays for {fill_paid} cells, the rule holds {fill_held_nonspill} ({:.0} % of what was paid)",
        pc(fill_held_nonspill, fill_paid)
    );
}

/// Total lake cells over every pool (above-sea, no area floor) at inflow share `share`: under the margin rule and
/// under Ruling JN's inflow fill, both the shipped `lake_pools`. Used for the share sweep behind
/// [`RUNOFF_SHARE_FILL`] (the inflow fill's share against the margin rule's [`RUNOFF_SHARE`] calibration).
fn totals(ws: &cartalith_engine::WorldState, p: &WorldParams, share: f64) -> (usize, usize) {
    let (gw, gh, wrap, sea) = (p.gw, p.gh, p.world, ws.sea_level);
    let flood = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
    let held = |fill: bool| -> usize {
        lake_pools(&ws.field, &ws.flow_discharge, &ws.temperature, &flood.fill_level, gw, gh, sea, wrap, 1.0, share, fill).iter().map(|q| q.balanced.len()).sum()
    };
    (held(false), held(true))
}

/// Protects: only the harness's own validity (rain-test lakes and pools exist, and over the whole map its walk equals `apply_lake_balance`'s own report). An `#[ignore]`d measurement otherwise: it prints one block per configuration (the module doc lists the columns).
#[test]
#[ignore = "measurement: generates large worlds; run in release, alone"]
fn lake_removed_share_by_measure() {
    let pick = std::env::var("LRS_CONFIGS").unwrap_or_else(|_| "h246371,h483920,h912345,a483920,a912345,o51203".into());
    for name in pick.split(',') {
        let p = config(name);
        let t = std::time::Instant::now();
        let ws = generate_terrain(&p);
        println!(
            "== {name}: seed {}, {}x{}, {} km, density {}, gpu {}, basin_routing {}, sea {:.4}, LAKE_DEPTH {LAKE_DEPTH}, generated in {:.0} s",
            p.tect.seed, p.gw, p.gh, p.map_width_km, p.river_density, p.use_gpu, ws.basin_routing, ws.sea_level, t.elapsed().as_secs_f64()
        );
        for share in [1.0, RUNOFF_SHARE] {
            report("whole map", &ws, &p, share, RUNOFF_SHARE_FILL, &|_| true);
        }
        let row: Vec<String> = [0.25, 0.30, 0.33, 0.35, 0.38, 0.40, 0.42, 0.45, 0.50, 0.55, RUNOFF_SHARE, 0.70, 1.0].iter().map(|&k| {
            let (a, b) = totals(&ws, &p, k);
            format!("k {k:.2}: {a} / {b}")
        }).collect();
        println!("  share sweep, total lake cells margin rule / inflow fill (Ruling JN): {}", row.join(" | "));
        if name == "o51203" {
            let (x0, y0, x1, y1) = OWNER_WINDOW;
            let gw = p.gw;
            for share in [1.0, RUNOFF_SHARE] {
                report("owner window", &ws, &p, share, RUNOFF_SHARE_FILL, &|i| (x0..=x1).contains(&(i % gw)) && (y0..=y1).contains(&(i / gw)));
            }
        }
    }
}
