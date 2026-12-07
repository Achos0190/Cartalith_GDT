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
//! Two further columns price a variant without building it: how much of the water the inflow pays for the shipped
//! `LAKE_DEPTH` margin then discards in non-spilling pools (`pools: the inflow pays for N cells`), and the lake
//! total if a non-spilling pool held every paid cell under its level (`without the second margin`), plus a
//! share sweep of both. Finding (2026-12-07, `STATUS.md`): the margin is applied twice, once to define the pool
//! under its spill level and again under the lowered balanced level, so a shallow pool is all lake (it spills) or
//! all playa whatever its inflow (on seed 51203 the pools of 1 255 and 199 cells whose inflow pays for 85 % and 79 %
//! of their area hold nothing; their deepest cells are 2.05 and 1.75 `LAKE_DEPTH` under the spill); the shipped
//! total is a staircase in the share.
//!
//! **Must never** pin a value or change generated output: it only reports. Never un-ignore it (it generates
//! large worlds).
//!
//! ```text
//! cargo test --release -p cartalith-godot --test lake_removed_share_measurement -- --ignored --nocapture --test-threads=1
//! ```
//! `LRS_CONFIGS` is a comma list of names (default all): `h246371`, `h483920`, `h912345` (the harness's worlds, GPU
//! off, 1 200 km for the two small ones), `a483920`, `a912345` (the app's width, 40 075 km), `o51203` (the owner's
//! 2048 x 1024 world from `fixtures/owner_world_51203_params.txt`, with the three switches a New World turns on).
//! `LRS_GPU=1` runs the GPU stages. `LRS_BASIN=0` switches basin routing off (the rules before Ruling EV, which is
//! what the 2026-11-12 figures were made under).
#![allow(dead_code)]

#[path = "../src/params.rs"]
mod params;

use cartalith_civ::lake_balance::{RUNOFF_SHARE, lake_pools};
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
    for line in include_str!("fixtures/owner_world_51203_params.txt").lines() {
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
fn report(label: &str, ws: &cartalith_engine::WorldState, p: &WorldParams, share: f64, keep: &dyn Fn(usize) -> bool) {
    let (gw, gh, wrap, sea) = (p.gw, p.gh, p.world, ws.sea_level);
    let flood = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
    let pools = lake_pools(&ws.field, &ws.flow_discharge, &ws.temperature, &flood.fill_level, gw, gh, sea, wrap, 1.0, share);
    let rain_lake = |i: usize| flood.classification[i] == 2 && ws.field[i] as f64 > sea;
    let (mut l0, mut b_in_l0, mut dried, mut flooded) = (0usize, 0usize, 0usize, 0usize);
    let (mut lakes, mut vanish, mut shrunk) = (0usize, 0usize, 0usize);
    let (mut pool_cells, mut held_cells, mut nonspill, mut nonspill_cells, mut l0_in_nonspill) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut npools = 0usize;
    let (mut paid, mut held_nonspill, mut paid_none_held, mut paid_strict) = (0usize, 0usize, 0usize, 0usize);
    for q in &pools {
        let sel: Vec<usize> = q.cells.iter().copied().filter(|&i| keep(i)).collect();
        if sel.is_empty() {
            continue;
        }
        npools += 1;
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
            // The cells the inflow can pay for, before the `LAKE_DEPTH` margin `lake_pools` then applies to them: the
            // same walk as `lake_pools` (cells by height, evaporation accumulated against the inflow), so the gap
            // between `paid` and `held` is exactly the margin's cost. Counted over the pool's cells in `keep`.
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
            paid += by_h[..k].iter().filter(|&&i| keep(i)).count();
            // The variant this harness prices without building it: a non-spilling pool holds every paid cell that
            // stands strictly under its balanced level (no second `LAKE_DEPTH`), the drawn shore then contouring at the level.
            let level_h = ws.field[by_h[k]];
            paid_strict += by_h[..k].iter().filter(|&&i| keep(i) && ws.field[i] < level_h).count();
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
        let rep = cartalith_civ::lake_balance::apply_lake_balance(&mut wb, &ws.field, &ws.flow_discharge, &ws.temperature, gw, gh, sea, wrap, share);
        assert_eq!((npools, dried, flooded), (rep.pools, rep.cells_dried, rep.cells_flooded), "the harness's walk must equal apply_lake_balance's report");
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
        "    total balanced lake cells: shipped {held_cells}; without the second margin {} ({:+.0} %); the rain test held {l0}",
        held_cells - held_nonspill + paid_strict,
        100.0 * ((held_cells - held_nonspill + paid_strict) as f64 / held_cells.max(1) as f64 - 1.0)
    );
}

/// Total lake cells over every pool (above-sea, no area floor) at inflow share `share`: as shipped, and for the variant
/// that drops the second `LAKE_DEPTH` margin (a non-spilling pool holds every paid cell strictly under its level).
/// Used for the share sweep that prices the variant against the owner's calibration of [`RUNOFF_SHARE`].
fn totals(ws: &cartalith_engine::WorldState, p: &WorldParams, share: f64) -> (usize, usize) {
    let (gw, gh, wrap, sea) = (p.gw, p.gh, p.world, ws.sea_level);
    let flood = build_water_bodies(&ws.field, gw, gh, sea, wrap, Some(&ws.rainfall));
    let (mut shipped, mut variant) = (0usize, 0usize);
    for q in lake_pools(&ws.field, &ws.flow_discharge, &ws.temperature, &flood.fill_level, gw, gh, sea, wrap, 1.0, share) {
        shipped += q.balanced.len();
        if q.spills {
            variant += q.balanced.len();
        } else {
            let mut by_h = q.cells.clone();
            by_h.sort_by(|&a, &b| ws.field[a].total_cmp(&ws.field[b]));
            let (mut acc, mut k) = (0.0, 0usize);
            for &i in &by_h {
                let e = cartalith_civ::lake_balance::lake_evaporation(ws.temperature[i]);
                if acc + e > q.inflow {
                    break;
                }
                acc += e;
                k += 1;
            }
            let level_h = ws.field[by_h[k]];
            variant += by_h[..k].iter().filter(|&&i| ws.field[i] < level_h).count();
        }
    }
    (shipped, variant)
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
            report("whole map", &ws, &p, share, &|_| true);
        }
        let row: Vec<String> = [0.30, 0.35, 0.40, 0.45, 0.50, 0.55, RUNOFF_SHARE, 0.70, 1.0].iter().map(|&k| {
            let (a, b) = totals(&ws, &p, k);
            format!("k {k:.2}: {a} / {b}")
        }).collect();
        println!("  share sweep, total lake cells shipped / without the second margin: {}", row.join(" | "));
        if name == "o51203" {
            let (x0, y0, x1, y1) = OWNER_WINDOW;
            let gw = p.gw;
            for share in [1.0, RUNOFF_SHARE] {
                report("owner window", &ws, &p, share, &|i| (x0..=x1).contains(&(i % gw)) && (y0..=y1).contains(&(i / gw)));
            }
        }
    }
}
