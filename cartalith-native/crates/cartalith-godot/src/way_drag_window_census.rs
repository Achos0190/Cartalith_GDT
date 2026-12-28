//! ET-D4 commit cost (2026-11-29): the windowed, early-stopping router on the
//! worlds the app makes.
//!
//! `cartalith-civ`'s `tests/civ_it/route_leg_window.rs` is the gate on fixture terrain;
//! this is the same claim on generated worlds: the three main worlds of
//! [`crate::way_census`] (the owner's 2048-wide wrapped world at routing scale
//! 0.5 and two 1024-wide ones), the router context `WorldGen::route_commit`
//! builds (generated ways plus credited raw edges), and drags shaped as the shell
//! makes them: control points every [`SPACING`] cells along a wobbling line,
//! smoothed by `civ_catmull_rom_sample` at the default spacing, cut into one guide
//! per leg by `infra_tools_bridge::leg_sections`, at the default corridor and pull.
//! Drags run across the map, along all four edges, through the x seam and
//! diagonally; the owner's world is run a second time with the x-wrap on, where
//! one drag crosses the seam. Every leg is routed guided and unguided through
//! `civ_dijkstra_path_guided` and through the whole-map oracle
//! `civ_dijkstra_path_guided_whole_map`, and must agree to the bit; then each
//! drag's whole commit is timed both ways.
//!
//! `#[ignore]`d: a measurement over three generated worlds, minutes in release.
//! Run alone:
//! `cargo test --release -p cartalith-godot --lib way_drag_window_census -- --ignored --nocapture --test-threads 1`.

use std::time::Instant;

use crate::infra_tools_bridge::{self, DEFAULT_CORRIDOR, DEFAULT_PULL, DEFAULT_SMOOTH_SPACING, leg_sections};
use crate::way_census::{MAIN, civ_for, params_for};
use cartalith_civ::tools::{self, DijkstraPath, ManualWayType, RouteContext, RouteGuide, RouteMode, WayRef};

/// Control-point spacing of a census drag, cells: the shell's default
/// `WAY_DRAG_SPACING_CELLS` (Ruling HJ).
const SPACING: f64 = 6.0;

/// Bit-level equality of two router results.
fn same(a: &DijkstraPath, b: &DijkstraPath) -> bool {
    let bits = |p: &DijkstraPath| p.pts.iter().map(|q| (q.0.to_bits(), q.1.to_bits())).collect::<Vec<_>>();
    bits(a) == bits(b) && a.brks == b.brks && a.km.to_bits() == b.km.to_bits() && a.reachable == b.reachable
}

/// Control points every [`SPACING`] cells from `a` to `b`, displaced sideways by
/// `wob * sin`, clamped into the grid. `x` is taken modulo `gw` on a wrapped
/// world, so a drag can run through the seam the way a pointer does.
fn controls(a: (f64, f64), b: (f64, f64), wob: f64, gw: usize, gh: usize, wrap: bool) -> Vec<(f64, f64)> {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    let n = ((len / SPACING).ceil() as usize).max(1) + 1;
    let mut out: Vec<(f64, f64)> = Vec::new();
    for k in 0..n {
        let t = k as f64 / (n - 1) as f64;
        let mut x = a.0 + (b.0 - a.0) * t;
        if wrap {
            x = x.rem_euclid(gw as f64);
        }
        let y = a.1 + (b.1 - a.1) * t + wob * (t * 7.0).sin();
        let p = (x.clamp(0.0, gw as f64 - 1.0), y.clamp(0.0, gh as f64 - 1.0));
        if out.last() != Some(&p) {
            out.push(p);
        }
    }
    out
}

/// Protects: the windowed guided router returns, for every leg of every simulated drag on three generated worlds and the
/// owner's world again with the x-wrap on, a path equal bit for bit to the whole-map oracle's, so a window never changes a
/// route. It also asserts the census reached enough legs (over 100, over 50 reachable), a leg crossing the seam on the
/// wrapped run and at least one leg that had to relax, so a vacuous pass is a failure. Timings are printed, not asserted.
#[test]
#[ignore = "measurement; run alone in release"]
fn windowed_router_matches_whole_map_on_generated_worlds() {
    let mut total = (0usize, 0usize, 0usize); // legs, guided reachable, guided blocked
    // The three main worlds as the census helpers make them (not wrapped), and
    // the owner's world again with the x-wrap on, so legs cross the seam.
    let runs = [(MAIN[0], false), (MAIN[1], false), (MAIN[2], false), (MAIN[0], true)];
    for (s, wrap) in runs {
        let mut p = params_for(&s, true);
        p.world |= wrap;
        let ws = cartalith_engine::generate_terrain(&p);
        let civ = civ_for(&ws, &p);
        let (gw, gh) = (p.gw, p.gh);
        let inputs = infra_tools_bridge::RouteInputs::build(
            &ws, gw, gh, p.world, p.map_width_km, p.river_density, RouteMode::Land, None, p.lake_balance, p.lake_inflow_fill, false,
        );
        let credited = tools::civ_credited_road_edges(&civ.ways, &civ.road_edges);
        let edge_polys = tools::civ_road_edge_polylines(&credited, gw);
        let way_refs: Vec<WayRef> = tools::civ_network_way_refs(&civ.ways, &[], &edge_polys);
        let ctx = RouteContext {
            field: &ws.field,
            water_bodies: &inputs.water_bodies,
            biome: inputs.biome.as_deref(),
            river_order: inputs.river_order.as_deref(),
            places: &civ.settlements,
            ways: &way_refs,
            gw,
            gh,
            sea: ws.sea_level,
            world: p.world, wrap_slope: p.world,
            map_width_km: p.map_width_km,
            corridors: inputs.corridors.as_deref(),
            flow: Some(&ws.flow_discharge),
            flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
        };
        let (w, h) = (gw as f64, gh as f64);
        let drags = [
            ((0.15 * w, 0.30 * h), (0.85 * w, 0.32 * h), 8.0),
            ((0.10 * w, 0.70 * h), (0.60 * w, 0.40 * h), 14.0),
            ((0.05 * w, 0.0), (0.45 * w, 0.0), 0.0),
            ((0.50 * w, h - 1.0), (0.95 * w, h - 1.0), 0.0),
            ((0.0, 0.10 * h), (0.0, 0.90 * h), 0.0),
            ((w - 1.0, 0.10 * h), (w - 1.0, 0.90 * h), 0.0),
            ((0.92 * w, 0.50 * h), (1.08 * w, 0.55 * h), 5.0),
        ];
        let (mut legs, mut ok, mut blocked, mut seam) = (0usize, 0usize, 0usize, 0usize);
        let (mut t_new, mut t_old) = (0f64, 0f64);
        for &(a, b, wob) in &drags {
            let c = controls(a, b, wob, gw, gh, p.world);
            if c.len() < 2 {
                continue;
            }
            let line = cartalith_civ::civ_catmull_rom_sample(&c, DEFAULT_SMOOTH_SPACING);
            let sections = leg_sections(&line, &c);
            let guides: Vec<RouteGuide> = sections.iter().map(|s| RouteGuide { pts: s, half_width: DEFAULT_CORRIDOR, pull: DEFAULT_PULL }).collect();
            for k in 0..c.len() - 1 {
                let (s0, e0) = (c[k], c[k + 1]);
                if (s0.0 - e0.0).abs() > w / 2.0 {
                    seam += 1;
                }
                for g in [Some(&guides[k]), None] {
                    let n = tools::civ_dijkstra_path_guided(&ctx, s0.0, s0.1, e0.0, e0.1, RouteMode::Land, g);
                    let o = tools::civ_dijkstra_path_guided_whole_map(&ctx, s0.0, s0.1, e0.0, e0.1, RouteMode::Land, g);
                    assert!(same(&n, &o), "{}: leg {k} {s0:?}->{e0:?} guided {} differs\nnew {n:?}\nold {o:?}", s.tag, g.is_some());
                    if g.is_some() {
                        if o.reachable { ok += 1 } else { blocked += 1 }
                    }
                }
                legs += 1;
            }
            let t = Instant::now();
            let _ = tools::civ_commit_way_guided(&ctx, &c, ManualWayType::Road, Some(&guides));
            t_new += t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            for k in 0..c.len() - 1 {
                let o = tools::civ_dijkstra_path_guided_whole_map(&ctx, c[k].0, c[k].1, c[k + 1].0, c[k + 1].1, RouteMode::Land, Some(&guides[k]));
                if !o.reachable {
                    let _ = tools::civ_dijkstra_path_guided_whole_map(&ctx, c[k].0, c[k].1, c[k + 1].0, c[k + 1].1, RouteMode::Land, None);
                }
            }
            t_old += t.elapsed().as_secs_f64() * 1e3;
        }
        println!(
            "{} {gw}x{gh} world={}: {legs} legs identical (guided reachable {ok}, guided blocked {blocked}, seam legs {seam}); commits {t_new:.0} ms windowed vs {t_old:.0} ms whole-map",
            s.tag, p.world
        );
        assert!(legs > 100 && ok > 50, "{}: the census reached too few legs", s.tag);
        assert!(!p.world || seam > 0, "{}: a wrapped run with no seam leg", s.tag);
        total = (total.0 + legs, total.1 + ok, total.2 + blocked);
    }
    println!("all worlds: {} legs, guided reachable {}, guided blocked {}", total.0, total.1, total.2);
    assert!(total.2 > 0, "no leg had to relax: the census never reached that branch");
}
