//! The checker's measures of r1.5-c11 (`refactor-r1.5-c11-verify-2026-12-27/tools/v11.rs`), on this branch: the letter f for `sea_floor_earth`, the share of a flow
//! that comes out of a lake again, and the test `rules` (one world, the walk's rules by turns); its `cause`, `fixtures` and `timing` are left out.
//! Worlds are made by the app's path (`params::defaults`, `with_call_args`, the archetype table, `resolve_peak`). V_SEEDS picks worlds, V_GW another grid.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::lava_flows::{FlowEnd, FlowSource, LavaFlows, TraceInput};
use cartalith_terrain::{volcano_attr, EdificeKind, PlacedEdifice, T_ON, T_SEEN, V_TUNE};
use std::sync::atomic::Ordering::SeqCst;

type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, usize, i32);
const COLD: Option<(f64, f64)> = Some((73.0, 60.0));
const HOT: Option<(f64, f64)> = Some((14.0, 2.0));
/// 25 worlds of the checker's own (55xx), then the builder's fifteen "volcanic" ones and his two ordinary maps on which towns move.
const W: &[Row] = &[
    (5501, 400.0, false, "volcanic", None, 1024, 0), (5502, 800.0, false, "volcanic", COLD, 1024, 0), (5503, 1200.0, false, "volcanic", HOT, 1024, 0), (5504, 2000.0, false, "volcanic", None, 1024, 0),
    (5505, 600.0, false, "archipelago", None, 1024, 0), (5506, 1000.0, false, "archipelago", HOT, 1024, 0), (5507, 500.0, false, "rift", None, 1024, 0), (5508, 900.0, false, "rift", None, 1024, 0),
    (5509, 1500.0, false, "rift", COLD, 1024, 0), (5510, 350.0, false, "earth", None, 1024, 0), (5511, 800.0, false, "earth", COLD, 1024, 0), (5512, 1600.0, false, "earth", None, 1024, 0),
    (5513, 1200.0, false, "supercontinent", None, 1024, 0), (5514, 800.0, false, "classic", None, 1024, 0), (5515, 800.0, false, "classic", None, 1024, 0), (5516, 800.0, false, "classic", None, 1024, 0),
    (5517, 400.0, false, "classic", None, 1024, 0), (5518, 1600.0, false, "classic", None, 1024, 0), (5519, 800.0, false, "classic", None, 1024, 0),
    (5520, 40_075.0, true, "volcanic", None, 1024, 0), (5521, 20_000.0, true, "archipelago", None, 1024, 0), (5522, 40_075.0, true, "earth", None, 1024, 0), (5523, 6_000.0, true, "volcanic", None, 1024, 0),
    (5524, 12_000.0, true, "rift", None, 1024, 0), (5525, 10_000.0, true, "volcanic", None, 1024, 0),
    (9601, 350.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0), (9604, 1400.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0), (9606, 2000.0, false, "volcanic", None, 1024, 0), (9607, 600.0, false, "volcanic", None, 512, 0),
    (9610, 12_000.0, true, "volcanic", None, 1024, 0), (9611, 3_000.0, true, "volcanic", None, 256, 120), (9103, 800.0, false, "volcanic", Some((12.0, 2.0)), 1024, 0), (7106, 800.0, false, "volcanic", Some((14.0, 4.0)), 1024, 0),
    (9414, 3_000.0, true, "volcanic", None, 256, 120), (9419, 3_000.0, true, "volcanic", None, 256, 120), (9104, 600.0, false, "volcanic", None, 1024, 0), (9108, 2400.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0),
    (9201, 40_075.0, true, "volcanic", None, 1024, 0), (9203, 4_000.0, true, "volcanic", None, 1024, 0), (7205, 20_000.0, true, "volcanic", None, 1024, 0),
    (24601, 800.0, false, "classic", None, 1024, 0), (123456, 800.0, false, "classic", None, 1024, 0),
];

/// Letters: l lava course, h height limit, c craters, f sea floor.
fn world(w: &Row, on: &str) -> WorldParams {
    let gw = std::env::var("V_GW").ok().and_then(|v| v.parse().ok()).unwrap_or(w.5);
    let mut p = with_call_args(params::defaults(), w.0, w.1, gw, reference_grid_h(gw, w.2));
    (p.world, p.use_gpu) = (w.2, false);
    if let Some((_, k, ..)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { assert_eq!(w.3, "classic"); p.world_structure.enabled = false; }
    if w.6 > 0 { p.volc.count = w.6; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out) = (on.contains('l'), on.contains('h'), on.contains('c'));
    p.sea_floor_earth = on.contains('f');
    // s: the volcanoes added up, as before the groups' limit (`wire.py`'s switch in the measuring build).
    cartalith_terrain::V_SUM.store(on.contains('s'), std::sync::atomic::Ordering::SeqCst);
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn civ_of(ws: &WorldState, p: &WorldParams) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}
fn rows() -> Vec<&'static Row> {
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    W.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())).collect()
}
fn q(mut v: Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> { let k = p.peak_m / (1.0 - ws.sea_level); ws.field.iter().map(|&v| (f64::from(v) - ws.sea_level) * k).collect() }
fn bil(f: &[f64], gw: usize, gh: usize, x: f64, y: f64) -> f64 {
    let (x, y) = (x.clamp(0.0, (gw - 1) as f64), y.clamp(0.0, (gh - 1) as f64)); let (a, b) = (x as usize, y as usize); let (c, d) = ((a + 1).min(gw - 1), (b + 1).min(gh - 1)); let (u, v) = (x - a as f64, y - b as f64);
    (f[b * gw + a] * (1.0 - u) + f[b * gw + c] * u) * (1.0 - v) + (f[d * gw + a] * (1.0 - u) + f[d * gw + c] * u) * v
}
fn dist(e: &PlacedEdifice, x: f64, y: f64, gw: usize, wrap: bool) -> f64 { let d = x - e.cx; let d = if wrap { d - gw as f64 * (d / gw as f64).round() } else { d }; d.hypot(y - e.cy) }
fn nb(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = (i % gw, i / gw); let mut v = vec![];
    if x > 0 { v.push(i - 1) } else if wrap { v.push(i + gw - 1) } if x + 1 < gw { v.push(i + 1) } else if wrap { v.push(i + 1 - gw) } if y > 0 { v.push(i - gw) } if y + 1 < gh { v.push(i + gw) } v
}
fn stamped(e: &PlacedEdifice, km: f64) -> bool { matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) || (e.kind == Some(EdificeKind::Cinder) && !cartalith_terrain::cinder_floor_culled(km)) }

/// Every flow the map draws, by the app's constructor.
fn flows(tag: &str, w: &Row, p: &WorldParams, ws: &WorldState, h: &[f64], wb: &[u8]) {
    let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64);
    let Some(t) = ws.volcanoes.as_ref() else { return };
    let a = { let mut a = render::TerrainAppearance::default(); a.lava_flows = 1.0; a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a };
    let idx = render::volcano_index_for(t, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, p.world.then_some(&ws.volcanic_field[..]));
    let Some(fl) = idx.lava_flows() else { return };
    for l in fl.flows() {
        let e = &t[l.edifice as usize];
        let mut lo = f64::MAX; let (mut up, mut lake, mut n, mut out) = (0.0f64, 0usize, 0usize, 0usize);
        let (mut sharp, mut path, mut len) = (0usize, vec![], 0.0);
        for s in l.pts.windows(2) {
            let (x0, y0, x1, y1) = (f64::from(s[0].x), f64::from(s[0].y), f64::from(s[1].x), f64::from(s[1].y));
            let d = (x1 - x0).hypot(y1 - y0); len += d * km;
            let k = (d / 0.1).ceil().max(1.0) as usize;
            for j in 0..=k { let f = j as f64 / k as f64; let (x, y) = (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f); let v = bil(h, gw, gh, x, y); lo = lo.min(v); up = up.max(v - lo); n += 1; let c = wb[(y.round() as usize).min(gh - 1) * gw + (x.round() as usize).min(gw - 1)]; lake += usize::from(c == 2); out += usize::from(c == 0 && lake > 0); }
            path.push((x1 - x0, y1 - y0));
        }
        for s in path.windows(2) { let (a, b) = (s[0], s[1]); let c = (a.0 * b.0 + a.1 * b.1) / (a.0.hypot(a.1) * b.0.hypot(b.1)).max(1e-9); sharp += usize::from(c < 0.0); }
        let (a, b) = (l.pts[0], l.pts[l.pts.len() - 1]);
        let net = (f64::from(b.x) - f64::from(a.x)).hypot(f64::from(b.y) - f64::from(a.y)) * km;
        let area: f64 = l.pts.windows(2).map(|s| f64::from(s[1].x - s[0].x).hypot(f64::from(s[1].y - s[0].y)) * km * f64::from(s[0].hw_km + s[1].hw_km)).sum();
        let endc = wb[(b.y.round() as usize).min(gh - 1) * gw + (b.x.round() as usize).min(gw - 1)];
        let line = p.world && (f64::from(b.x) < 1.5 || f64::from(b.x) > gw as f64 - 2.5);
        println!("F|{tag}|{}|{gw}|{}|{}|{:?}|{:?}|{:.0}|{:.0}|{}|{:?}|{len:.3}|{:.3}|{net:.3}|{area:.4}|{up:.1}|{:.1}|{:?}|{endc}|{:.3}|{sharp}|{line}|{}|{:.3}", w.0, p.world, p.map_width_km, e.kind.unwrap(), e.setting, volcano_attr::years(e), l.years, l.basaltic, l.source, l.len_km,
            bil(h, gw, gh, f64::from(b.x), f64::from(b.y)), l.end, lake as f64 / n.max(1) as f64, l.pts.len(), out as f64 / n.max(1) as f64);
    }
}

/// Every cone: what the table says it stood when new and what stands on the finished ground over its own base.
fn cones(tag: &str, w: &Row, p: &WorldParams, ws: &WorldState, h: &[f64]) {
    let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let k = p.peak_m / (1.0 - ws.sea_level);
    for (i, e) in ws.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()).iter().enumerate().filter(|(_, e)| stamped(e, km)) {
        let (mut top, mut ring) = (f64::NAN, vec![]); let r = (1.35 * e.r + 2.0) as i64;
        for y in (e.cy as i64 - r).max(0)..=(e.cy as i64 + r).min(gh as i64 - 1) { for at in e.cx as i64 - r..=e.cx as i64 + r {
            let x = if p.world { at.rem_euclid(gw as i64) } else if at >= 0 && at < gw as i64 { at } else { continue };
            let d = dist(e, x as f64, y as f64, gw, p.world) / e.r; let v = h[y as usize * gw + x as usize];
            if d <= 0.4 { top = top.max(v); } else if d > 1.0 && d <= 1.3 { ring.push(v); }
        } }
        let foot = q(ring, 0.5);
        println!("E|{tag}|{}|{gw}|{}|{i}|{:?}|{:?}|{:.0}|{:.3}|{:.1}|{top:.1}|{foot:.1}|{:.1}|{},{}", w.0, w.3, e.kind.unwrap(), e.setting, volcano_attr::years(e), e.r * km, e.h * k, top - foot, e.cx, e.cy);
    }
}

fn world_line(tag: &str, w: &Row, p: &WorldParams, ws: &WorldState, h: &[f64], c: Option<&CivData>) -> usize {
    let (gw, gh, n) = (p.gw, p.gh, p.gw * p.gh);
    let land = h.iter().filter(|v| **v > 0.0).count();
    let mut done = vec![false; n]; let (mut isl, mut big) = (0, 0);
    for s in 0..n { if done[s] || h[s] <= 0.0 { continue; } let (mut st, mut c) = (vec![s], 0usize); done[s] = true; while let Some(i) = st.pop() { c += 1; for j in nb(i, gw, gh, p.world) { if !done[j] && h[j] > 0.0 { done[j] = true; st.push(j); } } } isl += usize::from(c >= 4); big += usize::from(c >= 40); }
    let sea: Vec<f64> = h.iter().filter(|v| **v <= 0.0).map(|v| -v).collect(); let ns = sea.len().max(1);
    let deep = sea.iter().filter(|v| **v > 11_000.0).count() as f64 / ns as f64;
    let mut l: Vec<f64> = h.iter().copied().filter(|v| *v > 0.0).collect(); let top = l.iter().copied().fold(f64::MIN, f64::max);
    println!("W|{tag}|{}|{gw}|{}|{:.0}|sea {:.4}|peak {:.0}|unit {:.0}|land {:.4}|top {top:.0}|p50 {:.1}|islands {isl} {big}|floor deepest {:.0} p50 {:.0} p95 {:.0} over 11 km {:.4}|curve -|towns {} villages {} people {}", w.0, w.3, p.map_width_km, ws.sea_level, p.peak_m, p.peak_m / (1.0 - ws.sea_level), land as f64 / n as f64,
        q(l.clone(), 0.5), sea.iter().copied().fold(0.0, f64::max), q(sea.clone(), 0.5), q(sea, 0.95), deep, c.map_or(0, |c| c.settlements.len()), c.map_or(0, |c| c.village_tids.len()), c.map_or(0, |c| c.settlements.iter().map(|s| u64::from(s.pop)).sum::<u64>()));
    land
}

/// What moved between two arms of one world: land by the distance to the nearest cone's foot, coast, rivers, towns.
fn moved(tag: &str, w: &Row, p: &WorldParams, a: (&WorldState, &[f64], &CivData), b: (&WorldState, &[f64], &CivData)) {
    let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64);
    let t = a.0.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()); let cs: Vec<_> = t.iter().filter(|e| stamped(e, km)).collect();
    let out = |x: f64, y: f64| cs.iter().map(|e| (dist(e, x, y, gw, p.world) - e.r) * km).fold(f64::MAX, f64::min);
    let mut bins: [Vec<f64>; 4] = Default::default(); let (mut gone, mut born, mut gone_off, mut born_off) = (0, 0, 0, 0);
    for i in 0..n { let (l, m) = (a.1[i] > 0.0, b.1[i] > 0.0); if !l && !m { continue; } let d = out((i % gw) as f64, (i / gw) as f64); let k = if d <= 0.0 { 0 } else if d <= 10.0 { 1 } else if d <= 50.0 { 2 } else { 3 };
        bins[k].push((b.1[i] - a.1[i]).abs()); if l && !m { gone += 1; gone_off += usize::from(d > 0.0); } if m && !l { born += 1; born_off += usize::from(d > 0.0); } }
    let s: Vec<String> = bins.iter().map(|v| format!("n {} p50 {:.2} p95 {:.2} max {:.0}", v.len(), q(v.clone(), 0.5), q(v.clone(), 0.95), v.iter().copied().fold(0.0, f64::max))).collect();
    let riv = |ws: &WorldState| ws.channels.as_ref().map(|c| c.chan.clone()).unwrap_or_default(); let (ra, rb) = (riv(a.0), riv(b.0));
    let keep = ra.iter().zip(&rb).filter(|(x, y)| **x != 0 && **y != 0).count() as f64 / ra.iter().filter(|x| **x != 0).count().max(1) as f64;
    let near = |x: usize, y: usize, c: &CivData| c.settlements.iter().map(|s| { let d = s.placement.x as f64 - x as f64; let d = if p.world { d - gw as f64 * (d / gw as f64).round() } else { d }; d.hypot(s.placement.y as f64 - y as f64) * km }).fold(f64::MAX, f64::min);
    let (mut same, mut far) = (0, vec![]);
    for s in &a.2.settlements { let (x, y) = (s.placement.x, s.placement.y); let d = near(x, y, b.2); same += usize::from(d == 0.0); if d > 0.0 { far.push((d, out(x as f64, y as f64), (b.1[y * gw + x] - a.1[y * gw + x]))); } }
    println!("M|{tag}|{}|{gw}|{}|on cones: {}|to 10 km: {}|10 to 50: {}|over 50: {}|land gone {gone} (off cones {gone_off}) born {born} (off cones {born_off})|river cells kept {:.4}|towns {} on the same cell {same}, moved {} (over 10 km {}), of the moved ones on a cone or within 10 km {}, ground there moved over 5 m {}|cell sum {:?}", w.0, w.3, s[0], s[1], s[2], s[3], keep, a.2.settlements.len(), far.len(), far.iter().filter(|f| f.0 > 10.0).count(), far.iter().filter(|f| f.1 <= 10.0).count(), far.iter().filter(|f| f.2.abs() > 5.0).count(), n);
}

/// Steps, seam and climbing rivers of a finished world.
fn shape(tag: &str, w: &Row, p: &WorldParams, ws: &WorldState, h: &[f64], wb: &[u8]) {
    let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64);
    let step = |i: usize| nb(i, gw, gh, p.world).iter().map(|&j| (h[j].max(0.0) - h[i].max(0.0)).abs()).fold(0.0, f64::max);
    let st: Vec<f64> = (0..n).filter(|&i| h[i] > 0.0).map(step).collect();
    let c = |v: f64| st.iter().filter(|s| **s > v).count();
    let col = |x: usize| { let v: Vec<f64> = (0..gh).map(|y| (h[y * gw + x] - h[y * gw + (x + 1) % gw]).abs()).collect(); q(v, 0.95) };
    let seam = if p.world { let mut o: Vec<f64> = (0..gw - 1).step_by(7).map(col).collect(); let s = col(gw - 1); let m = q(o.clone(), 0.5); format!("p95 step over the line {s:.0}, other columns p50 {m:.0} max {:.0}", o.iter().copied().fold(0.0, f64::max)) } else { "-".into() };
    let (mut climb, mut worst, mut dry) = (0, 0.0f64, 0);
    if let Some(ch) = ws.channels.as_ref() { for i in 0..n { if ch.chan[i] == 0 || ch.recv[i] < 0 { continue; } let r = ch.recv[i] as usize; let u = h[r] - h[i]; if wb[i] == 2 || wb[r] == 2 { continue; } dry += 1; if u > 50.0 { climb += 1; } worst = worst.max(u); } }
    println!("S|{tag}|{}|{gw}|{}|land steps p99 {:.0} max {:.0}, over 500 m {} 1000 m {} 2000 m {}|seam {seam}|river cells off lakes {dry}, climbing over 50 m {climb}, most {worst:.0} m", w.0, w.3, q(st.clone(), 0.99), st.iter().copied().fold(0.0, f64::max), c(500.0), c(1000.0), c(2000.0));
}
/// Settlements at craters, told from the table alone (not by `crater_zone`).
fn craters(tag: &str, w: &Row, p: &WorldParams, ws: &WorldState, c: &CivData) {
    let km = p.map_width_km / p.gw as f64;
    let soil = soil_of(ws, p); let mid = cartalith_civ::timeline::civ_soil_reference(&soil, &ws.field, ws.sea_level);
    let mut seen = [0usize; 4];
    for s in &c.settlements { for e in ws.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()) {
        if e.kind == Some(EdificeKind::FloodBasalt) || (e.kind == Some(EdificeKind::Cinder) && cartalith_terrain::cinder_floor_culled(km)) { continue; }
        let Some((_, rim)) = volcano_attr::zones(e) else { continue };
        let d = dist(e, s.placement.x as f64, s.placement.y as f64, p.gw, p.world) * km; let (r, rim) = (e.r * km, rim * e.r * km); if d > r { continue; }
        let y = volcano_attr::years(e); let live = y < 500_000.0; let so = soil[s.placement.y * p.gw + s.placement.x];
        let k = if live && d <= rim { 0 } else if live && d <= rim + 4.0f64.min((r - rim) / 2.0) { 1 } else if d <= rim { 2 } else { 3 }; seen[k] += 1;
        if k < 3 { println!("T|{tag}|{}|({},{}) {:?} village {} people {}|{:?} of {y:.0} years, r {r:.2} rim {rim:.2}, {d:.2} km from the vent|zone {k}|soil {so:.3} of a middle {mid:.3}", w.0, s.placement.x, s.placement.y, s.placement.kind, c.village_tids.contains(&s.tid), s.pop, e.kind.unwrap()); }
    } }
    println!("C|{tag}|{}|{}|settlements {}|in a living crater {}, by its rim {}, in a dead crater {}, on slopes {}|middle soil {mid:.4}", w.0, w.3, c.settlements.len(), seen[0], seen[1], seen[2], seen[3]);
}
fn soil_of(ws: &WorldState, p: &WorldParams) -> Vec<f32> {
    let slope = cartalith_civ::build_slope_field(&ws.field, p.gw, p.gh, p.world);
    cartalith_civ::build_soil_fertility(&cartalith_civ::civ_lithology(ws, ws.sea_level, p.peak_m, p.civ.rock_column && ws.geology.column().is_some()), &ws.temperature, &ws.rainfall, &slope, &ws.age_field)
}

/// The arms: off; l; h; hc; lhc (V_ARMS, comma separated, "-" for off). Every line of each, and what moved against off.
#[test]
#[ignore]
fn worlds() {
    let arms = std::env::var("V_ARMS").unwrap_or("-,l,h,c,lhc".into());
    for w in rows() {
        let mut off: Option<(WorldState, Vec<f64>, CivData)> = None;
        for arm in arms.split(',') {
            let p = world(w, arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); let c = civ_of(&ws, &p);
            println!(); world_line(arm, w, &p, &ws, &h, Some(&c));
            flows(arm, w, &p, &ws, &h, &c.water_bodies); if arm != "l" && arm != "c" { cones(arm, w, &p, &ws, &h); }
            shape(arm, w, &p, &ws, &h, &c.water_bodies); craters(arm, w, &p, &ws, &c);
            match &off { None => off = Some((ws, h, c)), Some(o) => moved(arm, w, &p, (&o.0, &o.1, &o.2), (&ws, &h, &c)) }
        }
    }
}

/// One world (arm V_ARMS), its flows by each rule of V_RULES (numbers, see `wire.py`): F lines under the rule's number.
#[test]
#[ignore]
fn rules() {
    let (arm, rules) = (std::env::var("V_ARMS").unwrap_or("lhc".into()), std::env::var("V_RULES").unwrap());
    for w in rows() {
        let p = world(w, &arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); let c = civ_of(&ws, &p);
        for r in rules.split(',') { V_TUNE.store(r.parse().unwrap(), SeqCst); flows(r, w, &p, &ws, &h, &c.water_bodies); }
    }
}

/// Where the land away from the cones first differs between two arms (V_ARMS, two), stage by stage of the tail and field by field of the civilisation: the share
/// of far cells (10 km and more from every cone's foot) that is not the same to the bit, and by how much; and the river step that climbs most in the second arm.
#[test]
#[ignore]
fn trace() {
    let arms = std::env::var("V_ARMS").unwrap(); let arms: Vec<&str> = arms.split(',').collect();
    for w in rows() {
        let run = |arm: &str| { T_SEEN.lock().unwrap().clear(); T_ON.store(true, SeqCst); let p = world(w, arm); let ws = generate_terrain(&p); let c = civ_of(&ws, &p); T_ON.store(false, SeqCst); let t = std::mem::take(&mut *T_SEEN.lock().unwrap()); (p, ws, c, t) };
        let (a, b) = (run(arms[0]), run(arms[1])); let (p, gw) = (&b.0, b.0.gw); let km = p.map_width_km / gw as f64; let k = p.peak_m / (1.0 - b.1.sea_level);
        let t = a.1.volcanoes.as_ref().unwrap(); let cs: Vec<_> = t.iter().filter(|e| stamped(e, km)).collect();
        let far: Vec<usize> = (0..gw * p.gh).filter(|&i| f64::from(a.1.field[i]) > a.1.sea_level && cs.iter().all(|e| (dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) - e.r) * km > 10.0)).collect();
        let diff = |x: &[f32], y: &[f32], unit: f64| { if x.len() != gw * p.gh || y.len() != x.len() { return "-".to_string(); } let d: Vec<f64> = far.iter().map(|&i| f64::from(x[i] - y[i]).abs() * unit).collect(); let n = d.iter().filter(|v| **v > 0.0).count(); let m = d.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap(); format!("moved {:.4} p95 {:.5} p999 {:.5} max {:.5} at {},{}", n as f64 / d.len() as f64, q(d.clone(), 0.95), q(d.clone(), 0.999), m.1, far[m.0] % gw, far[m.0] / gw) };
        // Land in one arm and sea in the other, off every cone's foot.
        let off: Vec<usize> = (0..gw * p.gh).filter(|&i| cs.iter().all(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) > e.r)).collect();
        let coast = |x: &[f32], y: &[f32]| { let l = |v: f32| f64::from(v) > a.1.sea_level; let n = |g: &dyn Fn(usize) -> bool| off.iter().filter(|&&i| g(i)).count(); format!(" | off the cones land new {} gone {} of {}", n(&|i| l(y[i]) && !l(x[i])), n(&|i| l(x[i]) && !l(y[i])), n(&|i| l(x[i]))) };
        println!("\n{} {}: {} far land cells, one unit {k:.0} m", w.0, arms.join(" > "), far.len());
        for (x, y) in a.3.iter().zip(&b.3) { assert_eq!(x.0, y.0); println!("before/at {:24} {:75} rain {}{}", x.0, diff(&x.1, &y.1, if x.2.is_empty() { 1.0 } else { k }), diff(&x.2, &y.2, 1.0), if x.2.is_empty() { String::new() } else { coast(&x.1, &y.1) }); }
        let (mut worst, mut at) = (0.0, (0, 0));
        if let Some(ch) = b.1.channels.as_ref() { for i in 0..gw * p.gh { if ch.chan[i] == 0 || ch.recv[i] < 0 { continue; } let r = ch.recv[i] as usize; if b.2.water_bodies[i] == 2 || b.2.water_bodies[r] == 2 { continue; } let u = f64::from(b.1.field[r] - b.1.field[i]) * k; if u > worst { (worst, at) = (u, (i, r)); } } }
        // Every town that is not where it was: how far its old place lies from a cone's foot, what its old place is worth before and after, and the nearest town now.
        { let (sa, sb) = (&a.3.iter().find(|x| x.0 == "suitability").unwrap().1, &b.3.iter().find(|x| x.0 == "suitability").unwrap().1);
          for (from, to, sf, st, way) in [(&a.2, &b.2, sa, sb, "gone"), (&b.2, &a.2, sb, sa, "new")] { for s in &from.settlements { let (x, y) = (s.placement.x, s.placement.y); if to.settlements.iter().any(|o| (o.placement.x, o.placement.y) == (x, y)) { continue; }
            let near = to.settlements.iter().map(|o| (dist(&PlacedEdifice { cx: x as f64, cy: y as f64, ..t[0].clone() }, o.placement.x as f64, o.placement.y as f64, gw, p.world) * km)).fold(f64::MAX, f64::min); let i = y * gw + x;
            println!("  {way:4} {:?} village {} at {x},{y}: {:.0} km from a cone's foot, worth here {:.4} there {:.4}, ground here {:.1} there {:.1} m, nearest place in the other world {near:.1} km", s.placement.kind, from.village_tids.contains(&s.tid), cs.iter().map(|e| (dist(e, x as f64, y as f64, gw, p.world) - e.r) * km).fold(f64::MAX, f64::min), sf[i], st[i], (f64::from(if way == "gone" { a.1.field[i] } else { b.1.field[i] }) - a.1.sea_level) * k, (f64::from(if way == "gone" { b.1.field[i] } else { a.1.field[i] }) - a.1.sea_level) * k); } } }
        { let ch = b.1.channels.as_ref().unwrap(); println!("  the cells round the start of that step, height m and whether a river runs there: {:?}", (0..9).map(|n| (at.0 as i64 + (n % 3 - 1) + (n / 3 - 1) * gw as i64).clamp(0, (gw * p.gh) as i64 - 1) as usize).map(|i| (((f64::from(b.1.field[i]) - b.1.sea_level) * k).round(), ch.chan[i])).collect::<Vec<_>>()); }
        println!("worst climb {worst:.0} m from {},{} to {},{}; nearest cones {:?}", at.0 % gw, at.0 / gw, at.1 % gw, at.1 / gw, { let mut v: Vec<_> = t.iter().map(|e| (dist(e, (at.1 % gw) as f64, (at.1 / gw) as f64, gw, p.world), e.kind.unwrap(), e.r, volcano_attr::years(e))).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.truncate(3); v });
        for (arm, s) in [(arms[0], &a), (arms[1], &b)] { let m = |v: f32| (f64::from(v) - s.1.sea_level) * k; print!("  {arm}:"); for x in s.3.iter().filter(|x| !x.2.is_empty()) { print!(" {} {:.0}>{:.0}", x.0, m(x.1[at.0]), m(x.1[at.1])); } println!(" final {:.0}>{:.0}, a channel there {:?}", m(s.1.field[at.0]), m(s.1.field[at.1]), s.1.channels.as_ref().map(|c| (c.chan[at.0], c.recv[at.0]))); }
    }
}

/// Seconds to make the land, the arms of V_ARMS by turns, five times each: the least and the middle.
#[test]
#[ignore]
fn timing() {
    let arms = std::env::var("V_ARMS").unwrap(); let arms: Vec<&str> = arms.split(',').collect();
    for w in rows() {
        let mut t = vec![vec![]; arms.len()];
        for _ in 0..5 { for (k, a) in arms.iter().enumerate() { let p = world(w, a); let s = std::time::Instant::now(); std::hint::black_box(generate_terrain(&p)); t[k].push(s.elapsed().as_secs_f64()); } }
        println!(); for (a, v) in arms.iter().zip(t) { println!("D|{}|{}|{a}|least {:.2}|middle {:.2}", w.0, world(w, a).gw, q(v.clone(), 0.0), q(v, 0.5)); }
    }
}
