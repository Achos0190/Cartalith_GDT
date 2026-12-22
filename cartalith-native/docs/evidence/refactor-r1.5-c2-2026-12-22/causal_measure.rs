//! **C-2 measured**: the app's worlds with the causal tail off (`before`) and on (`after`). A throw-away test module of
//! `cartalith-godot`, wired in by `measure.py` (which also puts [`cartalith_engine::ICE_PROBE`] into the engine) and never
//! committed into the crate. It asserts nothing; `measure.py` reads its `CTM|` lines.
//!
//! - `causal_measure`: per world and arm one line per subject (land, lakes, rivers, volcanoes, towns, ice); against the first arm,
//!   what moved. `CM_DUMP=<dir>` writes heights for `coast_metrics.py`. `CM_FRAMES=<dir>` writes frames through the shipped tile path
//!   (the functions are `tests/ki_frames.rs`'), of both arms at the same spots.
//! - Environment: `CM_WORLDS` (tag prefixes, `,`), `CM_GW` (default 2048), `CM_ROCK=1` (rock processes on), `CM_NOICE=1`.

use cartalith_engine::{WorldParams, WorldState, WorldStructureParams};
use std::collections::HashMap;

/// One world: tag, seed, map width km, the Earth-like World Structure on, latitudes (`None`: the app's own).
type Spec = (&'static str, i32, f64, bool, Option<(f64, f64)>);

/// GT-coast's five seeds at 800, 3 200 km and the planet, plus 1 600 km: the 20 belt worlds. Then the classic app worlds,
/// three ice worlds and three warm ones for the owner's condition (Ruling LC item 22).
const WORLDS: [Spec; 34] = [
    ("b800_12345", 12345, 800.0, true, None), ("b800_31337", 31337, 800.0, true, None), ("b800_4242", 4242, 800.0, true, None),
    ("b800_810621", 810_621, 800.0, true, None), ("b800_71077345", 71_077_345, 800.0, true, None),
    ("b1600_12345", 12345, 1600.0, true, None), ("b1600_31337", 31337, 1600.0, true, None), ("b1600_4242", 4242, 1600.0, true, None),
    ("b1600_810621", 810_621, 1600.0, true, None), ("b1600_71077345", 71_077_345, 1600.0, true, None),
    ("b3200_12345", 12345, 3200.0, true, None), ("b3200_31337", 31337, 3200.0, true, None), ("b3200_4242", 4242, 3200.0, true, None),
    ("b3200_810621", 810_621, 3200.0, true, None), ("b3200_71077345", 71_077_345, 3200.0, true, None),
    ("w40k_12345", 12345, 40_075.0, true, None), ("w40k_31337", 31337, 40_075.0, true, None), ("w40k_4242", 4242, 40_075.0, true, None),
    ("w40k_810621", 810_621, 40_075.0, true, None), ("w40k_71077345", 71_077_345, 40_075.0, true, None),
    ("c800_12345", 12345, 800.0, false, None), ("c800_314159", 314_159, 800.0, false, None), ("c800_246371", 246_371, 800.0, false, None),
    ("ice800_810621", 810_621, 800.0, true, Some((85.0, 65.0))), ("ice1600_4242", 4242, 1600.0, true, Some((75.0, 50.0))),
    ("ice3200_31337", 31337, 3200.0, true, Some((78.0, 45.0))),
    ("warm800_12345", 12345, 800.0, true, Some((12.0, 2.0))), ("warm3200_4242", 4242, 3200.0, true, Some((25.0, -5.0))),
    ("warm1600_810621", 810_621, 1600.0, false, Some((20.0, 5.0))),
    ("c800_71077345", 71_077_345, 800.0, false, None), ("near60_4242", 4242, 60.0, false, None), ("near60_99", 99, 60.0, false, None),
    ("near150_4242", 4242, 150.0, false, None), ("near150_7", 7, 150.0, false, None),
];

/// The app's parameters for `s`, the arm's order set, the peak resolved as `WorldGen::generate_sized` does.
fn params(s: &Spec, gw: usize, causal: bool) -> WorldParams {
    let wrap = s.2 >= 40_075.0;
    let gh = crate::reference_grid_h(gw, wrap);
    let mut p = crate::with_call_args(crate::params::defaults(), s.1, s.2, gw, gh);
    (p.world, p.use_gpu, p.causal_tail, p.civ.factions) = (wrap, false, causal, 6);
    if s.3 {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some((n, s)) = s.4 {
        (p.climate.lat_n, p.climate.lat_s) = (n, s);
    }
    let on = |k: &str| std::env::var(k).is_ok_and(|v| v == "1");
    if on("CM_ROCK") {
        p.geology_processes = true;
    }
    if on("CM_NOICE") {
        p.passes.glacial = false;
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// One generated arm.
struct Arm {
    name: &'static str,
    p: WorldParams,
    ws: WorldState,
    civ: crate::CivData,
    probe: Vec<cartalith_engine::IceProbe>,
    /// The land the river carve found.
    uncut: Vec<f32>,
}

/// The app's world and civilisation for `p` (`fh_r2_baseline::finish_world`'s calls), with what the ice was handed.
fn make(name: &'static str, p: WorldParams) -> Arm {
    cartalith_engine::ICE_PROBE.lock().unwrap().clear();
    let ws = cartalith_engine::generate_terrain(&p);
    let probe = std::mem::take(&mut *cartalith_engine::ICE_PROBE.lock().unwrap());
    let uncut = std::mem::take(&mut *cartalith_engine::CARVE_PROBE.lock().unwrap());
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
    let civ = crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    Arm { name, p, ws, civ, probe, uncut }
}

/// The eight neighbours of `i` (and itself last), wrapping in x on a planet.
fn near(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = ((i % gw) as i64, (i / gw) as i64);
    let mut v = Vec::with_capacity(9);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let nx = if wrap { (x + dx).rem_euclid(gw as i64) } else { x + dx };
            if nx >= 0 && nx < gw as i64 && y + dy >= 0 && y + dy < gh as i64 {
                v.push(((y + dy) * gw as i64 + nx) as usize);
            }
        }
    }
    v
}

/// 4-connected bodies of the cells `on`, each as its cells (wrapping in x on a planet).
fn bodies(on: &dyn Fn(usize) -> bool, gw: usize, gh: usize, wrap: bool) -> Vec<Vec<usize>> {
    let mut seen = vec![false; gw * gh];
    let mut out = Vec::new();
    for s in 0..gw * gh {
        if seen[s] || !on(s) {
            continue;
        }
        let (mut cells, mut stack) = (Vec::new(), vec![s]);
        seen[s] = true;
        while let Some(i) = stack.pop() {
            cells.push(i);
            for j in near(i, gw, gh, wrap) {
                let d = (i % gw).abs_diff(j % gw).min(gw - (i % gw).abs_diff(j % gw)) + (i / gw).abs_diff(j / gw);
                if d == 1 && !seen[j] && on(j) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        out.push(cells);
    }
    out
}

/// The owner's condition, points 1 to 4 of the preparation's README, on one arm.
fn ice(tag: &str, a: &Arm) {
    let (gw, gh, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    let rows = cartalith_engine::glacial_ela_rows(gh, wrap, sea, &a.p);
    let passes = |f: &[f32], t: &[f32], i: usize| f64::from(f[i]) >= rows[i / gw] && f64::from(t[i]) < 0.0;
    let mut eroded = vec![false; gw * gh];
    for pr in &a.probe {
        let cold: Vec<bool> = (0..gw * gh).map(|i| passes(&pr.before, &pr.temperature, i)).collect();
        let low: Vec<usize> = (0..gw * gh).filter(|&i| pr.after[i] < pr.before[i]).collect();
        let off = low.iter().filter(|&&i| !near(i, gw, gh, wrap).iter().any(|&j| cold[j])).count();
        low.iter().for_each(|&i| eroded[i] = true);
        // Point 2: the climate of exactly the land the ice was handed.
        let (mut t, mut r, mut q) = (Vec::new(), Vec::new(), Vec::new());
        let (cp, wp) = (cartalith_engine::climate_params_for(&a.p, sea), cartalith_engine::weather_params_for(&a.p, sea));
        cartalith_engine::refresh_climate(&a.p, sea, &pr.before, &cp, &wp, &mut t, &mut r, &mut q);
        let differ = (0..gw * gh).filter(|&i| t[i].to_bits() != pr.temperature[i].to_bits()).count();
        let worst = (0..gw * gh).map(|i| f64::from((t[i] - pr.temperature[i]).abs())).fold(0.0, f64::max);
        let own: Vec<bool> = (0..gw * gh).map(|i| passes(&pr.before, &t, i)).collect();
        let gate = (0..gw * gh).filter(|&i| cold[i] != own[i]).count();
        let wrong = low.iter().filter(|&&i| !near(i, gw, gh, wrap).iter().any(|&j| own[j])).count();
        println!("CTM|{tag}|{}|ice|passing={}|lowered={}|p1_lowered_off_ice={off}|p2_temp_cells_differ={differ}|p2_worst_degC={worst:.3}|p2_gate_cells_differ={gate}|p2_lowered_where_own_climate_has_no_ice={wrong}", a.name, cold.iter().filter(|c| **c).count(), low.len());
    }
    if a.probe.is_empty() {
        println!("CTM|{tag}|{}|ice|not_run=1", a.name);
    }
    // Point 3: the drawn ice, by the renderer's own function on the stored world.
    let pot = crate::render::build_glacier_potential_rows(&a.ws.field, &a.ws.temperature, Some(&a.ws.flow_discharge), gw, gh, &rows, a.p.map_width_km / gw as f64, wrap);
    let (mut t, mut r, mut q) = (Vec::new(), Vec::new(), Vec::new());
    let (cp, wp) = (cartalith_engine::climate_params_for(&a.p, sea), cartalith_engine::weather_params_for(&a.p, sea));
    cartalith_engine::refresh_climate(&a.p, sea, &a.ws.field, &cp, &wp, &mut t, &mut r, &mut q);
    // Drawn against the climate the returned land itself would have. The draw is blurred by one cell.
    // Above a ten-thousandth: under it the blur leaves values further from any ice cell than its own reach of one cell.
    let drawn: Vec<usize> = (0..gw * gh).filter(|&i| pot[i] > 1e-4).collect();
    let speck = (0..gw * gh).filter(|&i| pot[i] > 0.0 && pot[i] <= 1e-4).map(|i| pot[i]).fold(0f32, f32::max);
    let own = |i: usize| near(i, gw, gh, wrap).iter().any(|&j| passes(&a.ws.field, &t, j));
    let off = drawn.iter().filter(|&&i| !own(i)).count();
    let stale = (0..gw * gh).filter(|&i| t[i].to_bits() != a.ws.temperature[i].to_bits()).count();
    let ne = eroded.iter().filter(|e| **e).count();
    let still = (0..gw * gh).filter(|&i| eroded[i] && passes(&a.ws.field, &a.ws.temperature, i)).count();
    let cut = drawn.iter().filter(|&&i| eroded[i]).count();
    println!("CTM|{tag}|{}|drawn_ice|cells={}|p3_off_its_rule={off}|largest_speck_left_out={speck:.1e}|stored_temp_cells_not_own={stale}|eroded={ne}|eroded_still_ice_pct={:.2}|drawn_that_ice_eroded_pct={:.2}", a.name, drawn.len(), 100.0 * still as f64 / ne.max(1) as f64, 100.0 * cut as f64 / drawn.len().max(1) as f64);
}

/// A byte a cell for the maps of `sheets.py`: 1 the ice lowered it, 2 the ice's own two tests held where it was handed the land,
/// 4 they hold on the stored world, 8 ice is drawn there, 16 a river cell, 32 lake, 64 sea.
fn marks(a: &Arm) -> Vec<u8> {
    let (gw, gh) = (a.p.gw, a.p.gh);
    let rows = cartalith_engine::glacial_ela_rows(gh, a.p.world, a.ws.sea_level, &a.p);
    let pot = crate::render::build_glacier_potential_rows(&a.ws.field, &a.ws.temperature, Some(&a.ws.flow_discharge), gw, gh, &rows, a.p.map_width_km / gw as f64, a.p.world);
    let chan = &a.ws.channels.as_ref().unwrap().chan;
    (0..gw * gh).map(|i| {
        let held = |f: &[f32], t: &[f32]| f64::from(f[i]) >= rows[i / gw] && t[i] < 0.0;
        let pr = a.probe.last();
        u8::from(pr.is_some_and(|p| p.after[i] < p.before[i]))
            | u8::from(pr.is_some_and(|p| held(&p.before, &p.temperature))) << 1
            | u8::from(held(&a.ws.field, &a.ws.temperature)) << 2
            | u8::from(pot[i] > 0.5) << 3
            | u8::from(chan[i] != 0) << 4
            | u8::from(a.civ.water_bodies[i] == 2) << 5
            | u8::from(f64::from(a.ws.field[i]) <= a.ws.sea_level) << 6
    }).collect()
}

/// Every other subject of one arm.
#[allow(clippy::too_many_lines)]
fn subjects(tag: &str, a: &Arm) {
    let (gw, gh, wrap, km, ws, civ) = (a.p.gw, a.p.gh, a.p.world, a.p.map_width_km, &a.ws, &a.civ);
    let (n, sea) = (gw * gh, ws.sea_level);
    let mpu = a.p.peak_m / (1.0 - sea);
    let land = |i: usize| f64::from(ws.field[i]) > sea;
    let mut m: Vec<f64> = (0..n).filter(|&i| land(i)).map(|i| (f64::from(ws.field[i]) - sea) * mpu).collect();
    m.sort_by(f64::total_cmp);
    let nl = m.len().max(1) as f64;
    let band = |lo: f64, hi: f64| 100.0 * m.iter().filter(|h| **h >= lo && **h < hi).count() as f64 / nl;
    let mean = |v: &[f32]| (0..n).filter(|&i| land(i)).map(|i| f64::from(v[i])).sum::<f64>() / nl;
    let frozen = (0..n).filter(|&i| land(i) && ws.temperature[i] < 0.0).count();
    println!("CTM|{tag}|{}|land|pct={:.4}|median_m={:.1}|mean_m={:.1}|top_m={:.0}|b0_250={:.2}|b250_500={:.2}|b500_1000={:.2}|b1000_2000={:.2}|b2000_3000={:.2}|b3000_4000={:.2}|b4000_up={:.2}|frozen_pct={:.3}|mean_t={:.3}|mean_rain={:.4}",
        a.name, 100.0 * nl / n as f64, m[m.len() / 2], m.iter().sum::<f64>() / nl, m[m.len() - 1], band(0.0, 250.0), band(250.0, 500.0), band(500.0, 1000.0), band(1000.0, 2000.0), band(2000.0, 3000.0), band(3000.0, 4000.0), band(4000.0, 1e9), 100.0 * frozen as f64 / nl, mean(&ws.temperature), mean(&ws.rainfall));

    // Lakes, on the classification the app draws (`CivData::water_bodies`).
    let wb = &civ.water_bodies;
    let lakes = bodies(&|i| wb[i] == 2, gw, gh, wrap);
    let size = |k: usize| lakes.iter().filter(|l| l.len() <= k).count();
    let flank = lakes.iter().filter(|l| l.len() <= 3 && l.iter().any(|&i| ws.volcanic_field[i] > 0.0)).count();
    println!("CTM|{tag}|{}|lakes|cells={}|bodies={}|one_cell={}|up_to_3={}|flank_up_to_3={flank}|largest={}", a.name, lakes.iter().map(Vec::len).sum::<usize>(), lakes.len(), size(1), size(3), lakes.iter().map(Vec::len).max().unwrap_or(0));

    // Rivers.
    let (ch, order, mask, floor) = (ws.channels.as_ref().unwrap(), ws.stream_order.as_ref().unwrap(), ws.river_mask.as_ref().unwrap(), ws.river_floor.as_ref().unwrap());
    let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, km) / a.p.river_density;
    let rivers = cartalith_hydrology::river_entities(order, &ch.recv, &ws.flow_discharge, &ws.field, gw, gh, 1, cartalith_hydrology::river_flow_thresh(gw, gh, gw, km), cartalith_hydrology::river_width_scale_k(km), wrap);
    let chan = (0..n).filter(|&i| ch.chan[i] != 0).count();
    let under = (0..n).filter(|&i| ch.chan[i] != 0 && land(i) && f64::from(ws.flow_discharge[i]) <= thresh).count();
    // The same count with the greatest discharge within the carve's own half-width of the cell (`half_w_cap`, 4 widths): a carved bed is
    // flat and several cells wide, and the routed water may run beside the traced line in it.
    let reach = (4.0 * cartalith_hydrology::river_width_scale_k(km)).ceil().max(1.0) as i64;
    let swell = |v: &[f32], step: i64, along: bool| -> Vec<f32> {
        (0..n).map(|i| {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            (-step..=step).filter_map(|d| {
                let (u, w) = if along { (x + d, y) } else { (x, y + d) };
                (u >= 0 && u < gw as i64 && w >= 0 && w < gh as i64).then(|| v[(w * gw as i64 + u) as usize])
            }).fold(0f32, f32::max)
        }).collect()
    };
    let wide = swell(&swell(&ws.flow_discharge, reach, true), reach, false);
    let under2 = (0..n).filter(|&i| ch.chan[i] != 0 && land(i) && f64::from(wide[i]) <= thresh).count();
    let (mut path, mut ocean, mut lake) = (0, 0, 0);
    let (mut to_sea, mut to_lake, mut to_land) = (0, 0, 0);
    for r in &rivers {
        for &(x, y) in r.pts.iter().take(r.pts.len().saturating_sub(1)) {
            path += 1;
            match wb[y as usize * gw + x as usize] { 1 => ocean += 1, 2 => lake += 1, _ => {} }
        }
    }
    // Outlets: the channel cells no channel cell takes water from them.
    for i in (0..n).filter(|&i| ch.chan[i] != 0) {
        let r = ch.recv[i];
        if r >= 0 && ch.chan[r as usize] != 0 {
            continue;
        }
        let end = if r >= 0 { r as usize } else { i };
        let edge = !wrap && (end % gw == 0 || end % gw == gw - 1) || end / gw == 0 || end / gw == gh - 1;
        if !land(end) && wb[end] != 2 { to_sea += 1 } else if wb[end] == 2 { to_lake += 1 } else if !edge { to_land += 1 }
    }
    let off = (0..n).filter(|&i| mask[i] != 0 && floor[i].to_bits() != ws.field[i].to_bits()).count();
    // C-3: the river cells the coast hold lifted: at or under the sea when carved, one metre above it now.
    let metre = (sea + cartalith_terrain::geology::m_to_norm(1.0, sea, a.p.peak_m)) as f32;
    let lifted = (0..n).filter(|&i| mask[i] != 0 && f64::from(floor[i]) <= sea && ws.field[i] == metre).count();
    println!("CTM|{tag}|{}|rivers|runs={}|channel_cells={chan}|carved_cells={}|under_threshold={under}|under_threshold_pct={:.3}|bed_under_threshold_pct={:.3}|path_cells={path}|ocean_on_path={ocean}|lake_on_path={lake}|to_sea={to_sea}|to_lake={to_lake}|dead_ends={to_land}|floor_not_land={off}|c3_mouth_cells_lifted={lifted}",
        a.name, rivers.len(), mask.iter().filter(|m| **m != 0).count(), 100.0 * under as f64 / chan.max(1) as f64, 100.0 * under2 as f64 / chan.max(1) as f64);

    // How deep the carve cut, and how deep the river cells lie in the finished land: under the highest of their eight neighbours.
    let cut = |i: usize| (f64::from(a.uncut[i]) - f64::from(floor[i])) * mpu;
    let gorge = |i: usize| near(i, gw, gh, wrap).iter().map(|&j| f64::from(ws.field[j])).fold(0.0, f64::max) * mpu - f64::from(ws.field[i]) * mpu;
    let count = |f: &dyn Fn(usize) -> f64, m: f64| (0..n).filter(|&i| mask[i] != 0 && f(i) > m).count();
    let deepest = (0..n).filter(|&i| mask[i] != 0).max_by(|&x, &y| cut(x).total_cmp(&cut(y))).unwrap_or(0);
    println!("CTM|{tag}|{}|carve|cut_over_50m={}|cut_over_200m={}|cut_over_500m={}|deepest_cut_m={:.0}|deepest_at={},{}|gorge_over_200m={}|gorge_over_500m={}|metres_per_drop={:.2}",
        a.name, count(&cut, 50.0), count(&cut, 200.0), count(&cut, 500.0), cut(deepest), deepest % gw, deepest / gw, count(&gorge, 200.0), count(&gorge, 500.0), 0.0006 * mpu);

    // The comb (`river_comb_harness.rs`' streak): a drawn order-1 run of four cells or more, 90 % of its steps one way, ending at
    // water; for the world and for its worst block of 128 cells, so one bad flank shows (Ruling KS (e)).
    let route = cartalith_hydrology::build_routing_surface(&ws.field, gw, gh, sea, wrap);
    let tree = cartalith_hydrology::flow_receivers(&route, gw, gh, wrap);
    let down: Vec<i32> = (0..n).map(|i| if ch.recv[i] >= 0 { ch.recv[i] } else { tree[i] }).collect();
    let plan = cartalith_hydrology::river_draw_plan(&rivers, &ws.flow_discharge, &ws.field, sea, gw, gh, &down, wb);
    let (mut streaks, mut drawn, mut blocks) = (0, 0, HashMap::<(usize, usize), usize>::new());
    for (i, r) in rivers.iter().enumerate().filter(|(i, _)| plan.parallel_of[*i].is_none()) {
        let _ = i;
        drawn += 1;
        let mouth = r.mouth as usize;
        let shore = near(mouth, gw, gh, wrap).iter().any(|&j| !land(j) || wb[j] != 0);
        let steps: Vec<(i64, i64)> = r.pts.windows(2).map(|p| ((p[1].0.floor() - p[0].0.floor()) as i64, (p[1].1.floor() - p[0].1.floor()) as i64)).collect();
        let best = steps.iter().map(|s| steps.iter().filter(|t| *t == s).count()).max().unwrap_or(0);
        if r.order == 1 && shore && r.pts.len() >= 4 && best as f64 >= 0.9 * steps.len() as f64 {
            streaks += 1;
            *blocks.entry((mouth % gw / 128, mouth / gw / 128)).or_default() += 1;
        }
    }
    println!("CTM|{tag}|{}|comb|drawn_runs={drawn}|streaks={streaks}|streak_pct={:.3}|worst_block={}", a.name, 100.0 * f64::from(streaks) / f64::from(drawn).max(1.0), blocks.values().max().copied().unwrap_or(0));

    // Volcanoes.
    use cartalith_terrain::EdificeKind::{Dome, Maar};
    let rows = ws.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice());
    let (mut wet, mut maars, mut domes, mut wet_active, mut active) = (0, 0, 0, 0, 0);
    for e in rows {
        // Whole cells about the site's own cell, as `late_kinds` tests a crater.
        let inside = |r: f64| -> Vec<usize> { (0..n).filter(|i| ((i % gw) as f64 - e.cx.trunc()).hypot((i / gw) as f64 - e.cy.trunc()) <= r).collect() };
        match e.kind {
            Some(Maar) => {
                maars += 1;
                wet += usize::from(inside(e.r / cartalith_terrain::volcano_kinds::MAAR_OUTER).iter().any(|&i| ch.chan[i] != 0));
            }
            Some(Dome) => domes += 1,
            _ => if cartalith_terrain::volcano_attr::activity(e) == cartalith_terrain::volcano_attr::Activity::Active && let Some(t) = cartalith_terrain::volcano_attr::summit_zone_t(e) {
                active += 1;
                wet_active += usize::from(inside(e.r * t).iter().any(|&i| wb[i] == 2));
            },
        }
    }
    println!("CTM|{tag}|{}|volcanoes|rows={}|domes={domes}|maars={maars}|maars_with_a_river={wet}|active_summits={active}|active_summits_with_a_lake={wet_active}", a.name, rows.len());
}

/// What moved between the two arms.
fn moved(tag: &str, a: &Arm, b: &Arm) {
    let (gw, gh, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    let (n, mpu) = (gw * gh, a.p.peak_m / (1.0 - sea));
    let land = |w: &WorldState, i: usize| f64::from(w.field[i]) > sea;
    let mut dh: Vec<f64> = (0..n).filter(|&i| land(&a.ws, i) || land(&b.ws, i)).map(|i| (f64::from(b.ws.field[i]) - f64::from(a.ws.field[i])).abs() * mpu).filter(|d| *d > 0.0).collect();
    dh.sort_by(f64::total_cmp);
    let q = |f: f64| dh.get(((dh.len() as f64 * f) as usize).min(dh.len().saturating_sub(1))).copied().unwrap_or(0.0);
    let drowned = (0..n).filter(|&i| land(&a.ws, i) && !land(&b.ws, i)).count();
    let risen = (0..n).filter(|&i| !land(&a.ws, i) && land(&b.ws, i)).count();
    let (ca, cb) = (&a.ws.channels.as_ref().unwrap().chan, &b.ws.channels.as_ref().unwrap().chan);
    let same = (0..n).filter(|&i| cb[i] != 0 && near(i, gw, gh, wrap).iter().any(|&j| ca[j] != 0)).count();
    let nb = cb.iter().filter(|c| **c != 0).count();
    let at = |x: &Arm| x.civ.settlements.iter().map(|s| (s.placement.x as f64, s.placement.y as f64)).collect::<Vec<_>>();
    let (sa, sb) = (at(a), at(b));
    let kept = sb.iter().filter(|(x, y)| sa.iter().any(|(u, v)| (x - u).hypot(y - v) <= 3.0)).count();
    use cartalith_terrain::EdificeKind::{Dome, FloodBasalt, Maar};
    let kinds = |x: &Arm, k| x.ws.volcanoes.as_ref().map_or(Vec::new(), |v| v.iter().filter(|e| e.kind == Some(k)).map(|e| (e.cx, e.cy)).collect::<Vec<_>>());
    let gone = |k| { let (u, v) = (kinds(a, k), kinds(b, k)); (u.iter().filter(|s| !v.contains(s)).count(), v.iter().filter(|s| !u.contains(s)).count()) };
    println!("CTM|{tag}|after|moved|sea_level_equal={}|land_cells_changed={}|dh_median_m={:.3}|dh_p95_m={:.1}|dh_max_m={:.0}|land_to_sea={drowned}|sea_to_land={risen}|rivers_within_a_cell_pct={:.2}|settlements={}->{}|settlements_kept={kept}|maars_gone_new={:?}|domes_gone_new={:?}|basalt_gone_new={:?}",
        a.ws.sea_level == b.ws.sea_level, dh.len(), q(0.5), q(0.95), q(1.0), 100.0 * same as f64 / nb.max(1) as f64, sa.len(), sb.len(), gone(Maar), gone(Dome), gone(FloodBasalt));
}

/// Protects nothing: the measurement the module doc describes.
#[test]
#[ignore = "C-2's evidence; run by measure.py"]
fn causal_measure() {
    let gw: usize = std::env::var("CM_GW").ok().map_or(2048, |v| v.parse().unwrap());
    let only = std::env::var("CM_WORLDS").unwrap_or_default();
    for s in WORLDS.iter().filter(|s| only.is_empty() || only.split(',').any(|o| s.0.starts_with(o))) {
        let a = make("before", params(s, gw, false));
        let b = make("after", params(s, gw, true));
        for x in [&a, &b] {
            subjects(s.0, x);
            ice(s.0, x);
            if let Ok(d) = std::env::var("CM_DUMP") {
                let bytes: Vec<u8> = x.ws.field.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write(format!("{d}/{}_{}.height.f32", s.0, x.name), bytes).unwrap();
                std::fs::write(format!("{d}/{}_{}.marks.u8", s.0, x.name), marks(x)).unwrap();
                std::fs::write(format!("{d}/{}_{}.json", s.0, x.name), format!("{{\"gw\":{},\"gh\":{},\"km\":{},\"wrap\":{},\"sea\":{},\"mpu\":{},\"peak_m\":{}}}", x.p.gw, x.p.gh, x.p.map_width_km, x.p.world, x.ws.sea_level, x.p.peak_m / (1.0 - x.ws.sea_level), x.p.peak_m)).unwrap();
            }
        }
        moved(s.0, &a, &b);
        if let Ok(d) = std::env::var("CM_FRAMES") {
            super::causal_frames::frames(&d, s.0, s.1, &[(a.name, &a.p, &a.ws, &a.civ.water_bodies), (b.name, &b.p, &b.ws, &b.civ.water_bodies)]);
        }
    }
}

/// Protects nothing: the time of generation and civilisation, the two orders alternating (which goes first changes every round), one
/// round thrown away. `CM_ARM=before|after` runs that arm alone, once, for the peak memory of the process (`peak_c2.py`).
#[test]
#[ignore = "C-2's evidence; run alone, in release"]
fn causal_time() {
    let gw: usize = std::env::var("CM_GW").ok().map_or(2048, |v| v.parse().unwrap());
    let reps: usize = std::env::var("CM_REPS").ok().map_or(7, |v| v.parse().unwrap());
    let (only, one) = (std::env::var("CM_WORLDS").unwrap_or_default(), std::env::var("CM_ARM").ok());
    cartalith_engine::ensure_thread_pool();
    for s in WORLDS.iter().filter(|s| only.split(',').any(|o| s.0 == o)) {
        for rep in 0..=reps {
            for causal in if rep % 2 == 0 { [false, true] } else { [true, false] } {
                let name = if causal { "after" } else { "before" };
                if one.as_ref().is_some_and(|o| o != name || rep > 0) {
                    continue;
                }
                let p = params(s, gw, causal);
                let t0 = std::time::Instant::now();
                let ws = cartalith_engine::generate_terrain(&p);
                let t1 = std::time::Instant::now();
                let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
                let civ = crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
                let t2 = std::time::Instant::now();
                cartalith_engine::ICE_PROBE.lock().unwrap().clear();
                println!("CTT|{}|{name}|rep={rep}|terrain_ms={:.0}|civ_ms={:.0}|total_ms={:.0}|towns={}", s.0, (t1 - t0).as_secs_f64() * 1e3, (t2 - t1).as_secs_f64() * 1e3, (t2 - t0).as_secs_f64() * 1e3, civ.settlements.len());
            }
        }
    }
}

/// Protects nothing: the moat (parked row; measured, not fixed), as CB-8's `vmoat18.py` reads it but on the finished land: of the dry ground beside a
/// belt (belt weight under 0.05), how much rises away from the nearest belt cell, by distance. The height is read one cell ahead and
/// one behind along that direction.
#[test]
#[ignore = "C-2's evidence; run by hand"]
fn causal_moat() {
    let only = std::env::var("CM_WORLDS").unwrap_or_default();
    for s in WORLDS.iter().filter(|s| only.split(',').any(|o| s.0.starts_with(o))) {
        for causal in [false, true] {
            let p = params(s, 2048, causal);
            let ws = cartalith_engine::generate_terrain(&p);
            cartalith_engine::ICE_PROBE.lock().unwrap().clear();
            let w = cartalith_engine::orogen_belt_weight(&p);
            let (gw, gh, cell, mpu) = (p.gw, p.gh, p.map_width_km / p.gw as f64, p.peak_m / (1.0 - ws.sea_level));
            // Each cell's nearest belt cell, passed on from neighbour to neighbour in order of distance (exact to about a cell).
            let mut from = vec![usize::MAX; gw * gh];
            let mut heap = std::collections::BinaryHeap::new();
            for i in 0..gw * gh {
                if w[i] >= 0.05 {
                    heap.push(std::cmp::Reverse((0u64, i, i)));
                }
            }
            let at = |i: usize| ((i % gw) as f64, (i / gw) as f64);
            let gap = |a: usize, b: usize| { let (dx, dy) = ((at(a).0 - at(b).0).abs(), at(a).1 - at(b).1); let dx = if p.world { dx.min(gw as f64 - dx) } else { dx }; dx.hypot(dy) };
            while let Some(std::cmp::Reverse((_, i, src))) = heap.pop() {
                if from[i] != usize::MAX {
                    continue;
                }
                from[i] = src;
                for j in near(i, gw, gh, p.world) {
                    if from[j] == usize::MAX && gap(j, src) * cell <= 21.0 {
                        heap.push(std::cmp::Reverse(((gap(j, src) * 1e6) as u64, j, src)));
                    }
                }
            }
            let mut out = String::new();
            for (lo, hi) in [(0.0, 5.0), (5.0, 10.0), (10.0, 20.0)] {
                let (mut n, mut up, mut steep) = (0usize, 0usize, 0usize);
                for i in 0..gw * gh {
                    let src = from[i];
                    if src == usize::MAX || src == i || f64::from(ws.field[i]) <= ws.sea_level {
                        continue;
                    }
                    let d = gap(i, src);
                    if d * cell <= lo || d * cell > hi {
                        continue;
                    }
                    let (mut dx, dy) = (at(i).0 - at(src).0, at(i).1 - at(src).1);
                    if p.world && dx.abs() > gw as f64 / 2.0 {
                        dx -= dx.signum() * gw as f64;
                    }
                    let read = |k: f64| -> Option<f64> {
                        let (x, y) = ((at(i).0 + k * dx / d).round() as i64, (at(i).1 + k * dy / d).round() as i64);
                        let x = if p.world { x.rem_euclid(gw as i64) } else { x };
                        (x >= 0 && x < gw as i64 && y >= 0 && y < gh as i64).then(|| f64::from(ws.field[y as usize * gw + x as usize]))
                    };
                    let (Some(a), Some(b)) = (read(1.0), read(-1.0)) else { continue };
                    let slope = (a - b) * mpu / (2.0 * cell);
                    n += 1;
                    up += usize::from(slope > 0.0);
                    steep += usize::from(slope > 10.0);
                }
                out += &format!("|rising_{lo:.0}_{hi:.0}km_pct={:.2}|over_10m_per_km_{lo:.0}_{hi:.0}km_pct={:.2}", 100.0 * up as f64 / n.max(1) as f64, 100.0 * steep as f64 / n.max(1) as f64);
            }
            println!("CTM|{}|{}|moat{out}", s.0, if causal { "after" } else { "before" });
        }
    }
}
