//! C-9 verifier (2026-12-23): the measurements of the check, HEAD only (it names `collapse_below_sea`). Throw-away test module wired in by
//! `wire_c9v.py`; prints `C9V|` lines, asserts nothing but the two property tests.
//!   c9v_scan      terrain only, switch off and on: which candidate worlds have a caldera floor that goes under the sea (`C9V_LIST` or the built-in list)
//!   c9v_check     with the civilisation, per world: water map, towns, roads, lanes, rivers against the floors; the land outside them (`C9V_NORIVER=1`: no river carving)
//!   c9v_synthetic calderas over the date line, two overlapping, one at the corner, a supervolcano over the date line: the terrain functions at app depth law
//!   c9v_settle_property   200 random floor sets: the order of the depths holds, none is raised, none is deeper than 300 m (or than it was), cells outside the list stay
use super::c9v_common::*;
use cartalith_terrain::volcano_kinds::{calderas_below_the_sea, reprofile_calderas, settle_calderas, stamp_supervolcano, SuperSite};
use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting};
use std::collections::VecDeque;

const CAND: &[(&str, i32, f64, &str, bool)] = &[
    ("c01", 1301, 800.0, "archipelago", false), ("c02", 2417, 800.0, "isl", false), ("c03", 3529, 400.0, "volcanic", false), ("c04", 4639, 1600.0, "volcanic", false),
    ("c05", 5743, 800.0, "archipelago", false), ("c06", 6857, 150.0, "classic", false), ("c07", 7963, 800.0, "earth", false), ("c08", 8191, 3200.0, "volcanic", false),
    ("c09", 9227, 800.0, "isl", false), ("c10", 10331, 400.0, "archipelago", false), ("c11", 11443, 1600.0, "isl", false), ("c12", 12553, 800.0, "volcanic", false),
    ("c13", 13669, 2400.0, "archipelago", false), ("c14", 14771, 800.0, "rift", false), ("c15", 15887, 300.0, "volcanic", false), ("c16", 16993, 800.0, "supercontinent", false),
    ("c17", 17107, 1600.0, "archipelago", false), ("c18", 18211, 800.0, "volcanic", false), ("c19", 19333, 40_075.0, "volcanic", true), ("c20", 20431, 40_075.0, "archipelago", true),
    ("c21", 21557, 800.0, "isl", false), ("c22", 22669, 600.0, "volcanic", false), ("c23", 23761, 1200.0, "archipelago", false), ("c24", 24877, 800.0, "volcanic", false),
    ("c25", 25981, 2400.0, "volcanic", true), ("c26", 27091, 800.0, "classic", false), ("c27", 28201, 450.0, "isl", false), ("c28", 29303, 1600.0, "volcanic", false),
    ("c29", 30409, 800.0, "archipelago", false), ("c30", 31511, 200.0, "volcanic", false), ("c31", 32611, 40_075.0, "isl", true), ("c32", 33713, 800.0, "volcanic", false),
    ("c33", 34819, 1000.0, "isl", false), ("c34", 35923, 800.0, "volcanic", false), ("c35", 37021, 500.0, "archipelago", false), ("c36", 38123, 1600.0, "isl", false),
];

fn terrain(p: &cartalith_engine::WorldParams, on: bool, norivers: bool) -> cartalith_engine::WorldState {
    let mut q = p.clone();
    q.collapse_below_sea = on;
    if norivers { q.carve_rivers = false; }
    cartalith_engine::generate_terrain(&q)
}

#[test]
#[ignore]
fn c9v_scan() {
    for (tag, seed, km, arche, planet) in list(CAND) {
        let p = world(seed, km, &arche, gw(), planet);
        let (a, b) = (terrain(&p, false, false), terrain(&p, true, false));
        let sea = a.sea_level;
        let f = (0..p.gw * p.gh).filter(|&i| f64::from(a.field[i]) > sea && f64::from(b.field[i]) <= sea).count();
        println!("C9V|SCAN|{tag},{seed},{km},{arche},{}|floor cells {f}|sea equal {}|changed {}", u8::from(planet), a.sea_level == b.sea_level, (0..p.gw * p.gh).filter(|&i| a.field[i] != b.field[i]).count());
    }
}

/// Open water by 4- or 8-connectivity over `field <= sea`; `true` where the component touches the map's edge (a planet's date line is no edge).
fn open_to_edge(field: &[f32], sea: f64, w: usize, h: usize, planet: bool, eight: bool) -> Vec<bool> {
    let wet = |i: usize| f64::from(field[i]) <= sea;
    let mut seen = vec![false; w * h];
    let mut open = vec![false; w * h];
    for s in 0..w * h {
        if !wet(s) || seen[s] { continue; }
        let (mut comp, mut q, mut edge) = (vec![s], VecDeque::from([s]), false);
        seen[s] = true;
        while let Some(i) = q.pop_front() {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            if y == 0 || y == h as i64 - 1 || (!planet && (x == 0 || x == w as i64 - 1)) { edge = true; }
            for dy in -1i64..=1 { for dx in -1i64..=1 {
                if (dx == 0 && dy == 0) || (!eight && dx != 0 && dy != 0) { continue; }
                let (ny, mut nx) = (y + dy, x + dx);
                if ny < 0 || ny >= h as i64 { continue; }
                if planet { nx = nx.rem_euclid(w as i64); } else if nx < 0 || nx >= w as i64 { continue; }
                let j = ny as usize * w + nx as usize;
                if wet(j) && !seen[j] { seen[j] = true; comp.push(j); q.push_back(j); }
            } }
        }
        if edge { comp.iter().for_each(|&i| open[i] = true); }
    }
    open
}

#[test]
#[ignore]
fn c9v_check() {
    let norivers = std::env::var("C9V_NORIVER").is_ok();
    for (tag, seed, km, arche, planet) in list(&[]) {
        let p = world(seed, km, &arche, gw(), planet);
        let (w, h) = (p.gw, p.gh);
        let mk = |on: bool| { let mut q = p.clone(); q.collapse_below_sea = on; if norivers { q.carve_rivers = false; } make(&q) };
        let ((a, ca), (b, cb)) = (mk(false), mk(true));
        let sea = a.sea_level;
        let u = p.peak_m / (1.0 - sea);
        let m = |v: f32| (f64::from(v) - sea) * u;
        let f: Vec<usize> = (0..w * h).filter(|&i| f64::from(a.field[i]) > sea && f64::from(b.field[i]) <= sea).collect();
        let fset: std::collections::HashSet<usize> = f.iter().copied().collect();
        let mut dep: Vec<f64> = f.iter().map(|&i| -m(b.field[i])).collect();
        dep.sort_by(f64::total_cmp);
        // Cells that were sea floor already and lie lower now (the sea half of a caldera): the deepest of them, and how many are deeper than 300 m.
        let deeper: Vec<usize> = (0..w * h).filter(|&i| f64::from(a.field[i]) <= sea && b.field[i] < a.field[i]).collect();
        let deeper_max = deeper.iter().map(|&i| -m(b.field[i])).fold(0.0, f64::max);
        let deeper_over = deeper.iter().filter(|&&i| -m(b.field[i]) > 300.01).count();
        println!("C9V|{tag}|{km} km {arche}|floor cells {}|sea equal {}|depth of the floors m: median {:.0}, max {:.4}, over 300.001: {}, over 300.01: {}|sea cells lowered {}, deepest {:.0} m, of them over 300 m {}",
            f.len(), a.sea_level == b.sea_level, dep.get(dep.len() / 2).copied().unwrap_or(0.0), dep.last().copied().unwrap_or(0.0), dep.iter().filter(|&&d| d > 300.001).count(), dep.iter().filter(|&&d| d > 300.01).count(), deeper.len(), deeper_max, deeper_over);
        // The water map: a cell under the sea that is dry, and sea above it; the floors by class.
        let dry_under = |ws: &cartalith_engine::WorldState, c: &crate::CivData| (0..w * h).filter(|&i| f64::from(ws.field[i]) <= sea && c.water_bodies[i] == 0).count();
        let sea_above = |ws: &cartalith_engine::WorldState, c: &crate::CivData| (0..w * h).filter(|&i| f64::from(ws.field[i]) > sea && c.water_bodies[i] == 1).count();
        let cls = |k: u8| f.iter().filter(|&&i| cb.water_bodies[i] == k).count();
        println!("C9V|{tag}|WATER|dry under the sea off {} on {}|sea above the sea off {} on {}|floors: sea {} lake {} dry {}", dry_under(&a, &ca), dry_under(&b, &cb), sea_above(&a, &ca), sea_above(&b, &cb), cls(1), cls(2), cls(0));
        for eight in [false, true] {
            let open = open_to_edge(&b.field, sea, w, h, planet, eight);
            let bad = f.iter().filter(|&&i| (cb.water_bodies[i] == 1) != open[i] && cb.water_bodies[i] != 0).count();
            let bad_open = f.iter().filter(|&&i| open[i] && cb.water_bodies[i] == 2).count();
            let bad_closed = f.iter().filter(|&&i| !open[i] && cb.water_bodies[i] == 1).count();
            println!("C9V|{tag}|BAYLAKE|{}-connected|floors open to the map's edge {}, closed {}|called lake though open {bad_open}, called sea though closed {bad_closed}, either {bad}", if eight { 8 } else { 4 }, f.iter().filter(|&&i| open[i]).count(), f.iter().filter(|&&i| !open[i]).count());
        }
        // Towns, roads, lanes.
        let cell = |x: f64, y: f64| (y as usize).min(h - 1) * w + (x as usize).min(w - 1);
        let wet_town = |ws: &cartalith_engine::WorldState, c: &crate::CivData| c.settlements.iter().filter(|s| { let i = cell(s.placement.x as f64, s.placement.y as f64); c.water_bodies[i] != 0 || f64::from(ws.field[i]) <= sea }).count();
        let road_wet = |ws: &cartalith_engine::WorldState, c: &crate::CivData| c.ways.iter().flat_map(|w| w.pts.iter()).filter(|&&(x, y)| { let i = cell(x, y); c.water_bodies[i] != 0 || f64::from(ws.field[i]) <= sea }).count();
        let road_pts = |c: &crate::CivData| c.ways.iter().map(|w| w.pts.len()).sum::<usize>();
        let road_on_floor = cb.ways.iter().flat_map(|w| w.pts.iter()).filter(|&&(x, y)| fset.contains(&cell(x, y))).count();
        let lane_dry = |ws: &cartalith_engine::WorldState, c: &crate::CivData| c.sea_routes.iter().flat_map(|w| w.pts.iter()).filter(|&&(x, y)| { let i = cell(x, y); c.water_bodies[i] == 0 && f64::from(ws.field[i]) > sea }).count();
        let town_on_floor = cb.settlements.iter().filter(|s| fset.contains(&cell(s.placement.x as f64, s.placement.y as f64))).count();
        println!("C9V|{tag}|TOWNS|{} > {}|in water off {} on {}|on a floor cell {town_on_floor}|ROADS|points {} > {}|on water off {} on {}|on a floor cell {road_on_floor}|LANES|points on dry land off {} on {}",
            ca.settlements.len(), cb.settlements.len(), wet_town(&a, &ca), wet_town(&b, &cb), road_pts(&ca), road_pts(&cb), road_wet(&a, &ca), road_wet(&b, &cb), lane_dry(&a, &ca), lane_dry(&b, &cb));
        // Rivers: channels on a floor, the ends by kind, hollow ends.
        let ends = |ws: &cartalith_engine::WorldState, c: &crate::CivData| {
            let Some(cn) = ws.channels.as_ref() else { return ([0usize; 5], 0usize) };
            let (mut e, mut into_floor) = ([0usize; 5], 0usize);
            for i in 0..w * h {
                if cn.chan[i] == 0 { continue; }
                let r = cn.recv[i];
                if r >= 0 && cn.chan[r as usize] != 0 { continue; }
                let j = if r >= 0 { r as usize } else { i };
                if fset.contains(&j) { into_floor += 1; }
                let (x, y) = (j % w, j / w);
                let edge = y == 0 || y == h - 1 || (!planet && (x == 0 || x == w - 1));
                let lowest = (-1i64..=1).all(|dy| (-1i64..=1).all(|dx| {
                    let (ny, nx) = (y as i64 + dy, if planet { (x as i64 + dx).rem_euclid(w as i64) } else { x as i64 + dx });
                    ny < 0 || ny >= h as i64 || nx < 0 || nx >= w as i64 || ws.field[ny as usize * w + nx as usize] >= ws.field[j]
                }));
                let k = if c.water_bodies[j] == 1 { 0 } else if c.water_bodies[j] == 2 { 1 } else if edge { 2 } else if lowest { 4 } else { 3 };
                e[k] += 1;
            }
            (e, into_floor)
        };
        let (ea, _) = ends(&a, &ca);
        let (eb, into) = ends(&b, &cb);
        let chan_on_floor = b.channels.as_ref().map_or(0, |cn| f.iter().filter(|&&i| cn.chan[i] != 0).count());
        println!("C9V|{tag}|RIVERS|ends [sea, lake, map edge, dry, hollow] off {ea:?} on {eb:?}|channel cells on a floor {chan_on_floor}|river ends on a floor cell {into}");
        // The land outside the floors that moved.
        let near = |i: usize, r: i64| {
            let (x, y) = ((i % w) as i64, (i / w) as i64);
            [&a, &b].iter().any(|ws| ws.channels.as_ref().is_some_and(|cn| (-r..=r).any(|dy| (-r..=r).any(|dx| {
                let (ny, mut nx) = (y + dy, x + dx);
                if planet { nx = nx.rem_euclid(w as i64); }
                ny >= 0 && ny < h as i64 && nx >= 0 && nx < w as i64 && cn.chan[ny as usize * w + nx as usize] != 0
            }))))
        };
        let moved: Vec<usize> = (0..w * h).filter(|&i| a.field[i] != b.field[i] && !fset.contains(&i)).collect();
        let over: Vec<usize> = moved.iter().copied().filter(|&i| (f64::from(a.field[i]) - f64::from(b.field[i])).abs() * u > 1.0).collect();
        let near2 = over.iter().filter(|&&i| near(i, 2)).count();
        let near6 = over.iter().filter(|&&i| near(i, 6)).count();
        let far: Vec<usize> = over.iter().copied().filter(|&i| !near(i, 6)).collect();
        let worst_far = far.iter().map(|&i| (f64::from(a.field[i]) - f64::from(b.field[i])).abs() * u).fold(0.0, f64::max);
        let (ra, rb) = (a.river_mask.as_ref().map(|m| m.len()), b.river_mask.as_ref().map(|m| m.len()));
        println!("C9V|{tag}|OUTSIDE|moved {} cells, over 1 m {}|within 2 cells of a channel {near2}, within 6 {near6}, farther {} (most {worst_far:.1} m)|carve_rivers {}|river mask {ra:?}/{rb:?}", moved.len(), over.len(), far.len(), !norivers);
        if let Some(&i) = far.first() { println!("C9V|{tag}|FAR|first at ({}, {}) by {:.1} m", i % w, i / w, (f64::from(a.field[i]) - f64::from(b.field[i])) * u); }
    }
}

fn ed(setting: VolcanicSetting, cx: f64, cy: f64, r: f64, h: f64) -> PlacedEdifice {
    PlacedEdifice { setting, cx, cy, r, h, kind: Some(EdificeKind::Strato), age: 0.1, years: Some(5e4), crater: Some((0.02, 0.05)), rift_bearing: None }
}

#[test]
#[ignore]
fn c9v_synthetic() {
    const SEA: f64 = 0.42;
    let mpu = 6000.0 / (1.0 - SEA);
    let depth = |h: f32| (SEA - f64::from(h)) * mpu;
    // (name, wrap, cones, supervolcano site)
    let site = SuperSite { cx: 1.0, cy: 24.0, a: 22.0, b: 9.0, angle: 0.5, by_rule: true, parent: None };
    let cases: Vec<(&str, bool, Vec<PlacedEdifice>, Option<SuperSite>)> = vec![
        ("date line", true, vec![ed(VolcanicSetting::Arc, 1.0, 24.0, 30.0, 0.5)], None),
        ("date line, the far side", true, vec![ed(VolcanicSetting::Arc, 94.5, 24.0, 30.0, 0.5)], None),
        ("two overlapping", false, vec![ed(VolcanicSetting::Arc, 40.0, 24.0, 30.0, 0.5), ed(VolcanicSetting::Arc, 47.0, 24.0, 22.0, 0.35)], None),
        ("map corner", false, vec![ed(VolcanicSetting::Arc, 0.5, 0.5, 30.0, 0.5)], None),
        ("supervolcano on the date line", true, vec![], Some(site)),
        ("supervolcano and a cone over it", true, vec![ed(VolcanicSetting::Arc, 3.0, 26.0, 30.0, 0.4)], Some(SuperSite { cx: 1.0, cy: 24.0, a: 22.0, b: 9.0, angle: 0.5, by_rule: true, parent: None })),
    ];
    for (name, wrap, mut cones, site) in cases {
        let (gw, gh) = (96usize, 48usize);
        let mut field = vec![if site.is_some() { 0.455f32 } else { 0.5 }; gw * gh];
        let before = field.clone();
        let mut vf = vec![0f32; gw * gh];
        reprofile_calderas(gw, gh, &mut field, &mut cones, 8.0, 1.0, true, wrap);
        if let Some(s) = site.as_ref() { stamp_supervolcano(&mut field, &mut vf, gw, gh, s, mpu, 1.0, false, None, wrap); }
        let floors = calderas_below_the_sea(gw, gh, &field, &before, &cones, site.as_ref(), SEA, wrap);
        let pre = field.clone();
        settle_calderas(&mut field, &floors, SEA, mpu);
        let west = floors.iter().filter(|f| f.0 % gw < gw / 2).count();
        let listed: std::collections::HashSet<usize> = floors.iter().map(|f| f.0).collect();
        let outside_moved = (0..gw * gh).filter(|i| !listed.contains(i) && field[*i] != pre[*i]).count();
        let lowered = floors.iter().filter(|f| field[f.0] < pre[f.0]).count();
        let over_sea = floors.iter().filter(|f| f64::from(field[f.0]) > SEA && f64::from(pre[f.0]) <= SEA).count();
        let deepest_after = floors.iter().map(|f| depth(field[f.0])).fold(f64::MIN, f64::max);
        let deepest_before = floors.iter().map(|f| depth(pre[f.0])).fold(f64::MIN, f64::max);
        let dupes = floors.len() - listed.len();
        println!("C9V|SYN|{name}|floors {} (x < {}: {west}, the rest {})|duplicates {dupes}|depth before: deepest {deepest_before:.0} m|after: deepest {deepest_after:.1} m|cells outside the list moved {outside_moved}|lowered {lowered}|brought above the sea {over_sea}|in map {}",
            floors.len(), gw / 2, floors.len() - west, floors.iter().all(|f| f.0 < gw * gh));
    }
}

#[test]
#[ignore]
fn c9v_settle_property() {
    const SEA: f64 = 0.42;
    let mpu = 5000.0 / (1.0 - SEA);
    let mut s = 0x1234_5678_9abc_def0u64;
    let mut rnd = move || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
    let (mut bad_order, mut bad_cap, mut bad_raise, mut bad_out, mut cases) = (0, 0, 0, 0, 0);
    for _ in 0..200 {
        let n = 3 + (rnd() * 40.0) as usize;
        let depths: Vec<f64> = (0..n).map(|_| { let r = rnd(); if r < 0.2 { rnd() * 120.0 } else { rnd().powf(2.5) * 8000.0 } }).collect();
        let mut field: Vec<f32> = depths.iter().map(|&d| (SEA - d / mpu) as f32).collect();
        field.extend((0..5).map(|_| (SEA + 0.1) as f32));
        let before: Vec<f32> = depths.iter().map(|_| (SEA + 0.05 + rnd() * 0.3) as f32).collect();
        let floors: Vec<(usize, f32)> = (0..n).map(|i| (i, before[i])).collect();
        let pre = field.clone();
        settle_calderas(&mut field, &floors, SEA, mpu);
        let d = |f: &[f32], i: usize| (SEA - f64::from(f[i])) * mpu;
        let mut idx: Vec<usize> = (0..n).collect();
        idx.sort_by(|&a, &b| d(&pre, a).total_cmp(&d(&pre, b)));
        if idx.windows(2).any(|w| d(&field, w[0]) > d(&field, w[1]) + 1e-3) { bad_order += 1; }
        let deepest = (0..n).map(|i| d(&pre, i)).fold(0.0, f64::max);
        let cap = if deepest > 300.0 { 300.0 } else { deepest };
        if (0..n).any(|i| d(&field, i) > cap + 1e-3) { bad_cap += 1; }
        if (0..n).any(|i| d(&field, i) > d(&pre, i) + 1e-3 || field[i] < pre[i]) { bad_raise += 1; }
        if (n..n + 5).any(|i| field[i] != pre[i]) { bad_out += 1; }
        cases += 1;
    }
    println!("C9V|PROP|{cases} cases|order broken {bad_order}|deeper than allowed {bad_cap}|lowered {bad_raise}|outside the list moved {bad_out}");
}

/// Item 3: where the land outside the floors moves, and why. Determinism first (the same world twice, switch off), then the size classes of the change
/// outside the floors, whether the cell is land or sea in each world, the largest few with the edifices near them, and the same with no river carving.
#[test]
#[ignore]
fn c9v_diff() {
    for (tag, seed, km, arche, planet) in list(&[]) {
        let p = world(seed, km, &arche, gw(), planet);
        let (w, h) = (p.gw, p.gh);
        let a = terrain(&p, false, false);
        let a2 = terrain(&p, false, false);
        let sea = a.sea_level;
        let u = p.peak_m / (1.0 - sea);
        println!("C9V|{tag}|DET|off twice: cells differ {}", (0..w * h).filter(|&i| a.field[i] != a2.field[i]).count());
        for norivers in [false, true] {
            let (a, b) = (terrain(&p, false, norivers), terrain(&p, true, norivers));
            let fset: std::collections::HashSet<usize> = (0..w * h).filter(|&i| f64::from(a.field[i]) > sea && f64::from(b.field[i]) <= sea).collect();
            let mut cls = [0usize; 5];
            let (mut lost, mut gained, mut both_land, mut both_sea) = (0, 0, 0, 0);
            let mut big: Vec<(f64, usize)> = vec![];
            for i in (0..w * h).filter(|i| a.field[*i] != b.field[*i] && !fset.contains(i)) {
                let d = (f64::from(a.field[i]) - f64::from(b.field[i])).abs() * u;
                cls[if d < 1.0 { 0 } else if d < 10.0 { 1 } else if d < 100.0 { 2 } else if d < 1000.0 { 3 } else { 4 }] += 1;
                let (la, lb) = (f64::from(a.field[i]) > sea, f64::from(b.field[i]) > sea);
                match (la, lb) { (true, true) => both_land += 1, (false, false) => both_sea += 1, (true, false) => lost += 1, _ => gained += 1 }
                big.push((d, i));
            }
            big.sort_by(|x, y| y.0.total_cmp(&x.0));
            println!("C9V|{tag}|DIFF|carve_rivers {}|outside the floors, by size [<1 m, 1-10, 10-100, 100-1000, >1 km] {cls:?}|land in both {both_land}, sea in both {both_sea}, land->sea {lost}, sea->land {gained}", !norivers);
            let (ea, eb) = (a.volcanoes.as_ref().map_or(0, |v| v.len()), b.volcanoes.as_ref().map_or(0, |v| v.len()));
            let same = a.volcanoes.as_ref().zip(b.volcanoes.as_ref()).is_some_and(|(x, y)| x.iter().zip(y.iter()).all(|(p, q)| p.cx == q.cx && p.cy == q.cy && p.r == q.r && p.kind == q.kind));
            println!("C9V|{tag}|EDIFICES|{ea} vs {eb}|same positions and kinds {same}");
            for &(d, i) in big.iter().take(4) {
                let near: Vec<String> = a.volcanoes.as_ref().map_or(vec![], |v| v.iter().filter(|e| (e.cx - (i % w) as f64).hypot(e.cy - (i / w) as f64) < e.r * 1.5).map(|e| format!("{:?}@{:.0},{:.0} r{:.0}", e.kind, e.cx, e.cy, e.r)).collect());
                println!("C9V|{tag}|BIG|({}, {}) {:.0} m|off {:.0} m on {:.0} m|near edifices {near:?}", i % w, i / w, d, (f64::from(a.field[i]) - sea) * u, (f64::from(b.field[i]) - sea) * u);
            }
        }
    }
}
