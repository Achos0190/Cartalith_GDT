//! The checker's own measures of branch r1.5-c11 (four switches), written without the builder's. `wire.py` puts it into cartalith-godot's library tests.
//! Worlds are made by the app's path (`params::defaults`, `with_call_args`, the archetype table, `resolve_peak`). V_SEEDS picks worlds, V_GW another grid.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::lava_flows::{FlowEnd, FlowSource, LavaFlows, TraceInput};
use cartalith_terrain::{volcano_attr, EdificeKind, PlacedEdifice, V_SEEN};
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

/// Letters: l lava course, h height limit, c craters.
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
    (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out) = (on.contains('l'), on.contains('h'), on.contains('c')); p.sea_floor_earth = on.contains('f'); cartalith_terrain::V_SUM.store(on.contains('s'), SeqCst);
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
        let mut lo = f64::MAX; let (mut up, mut lake, mut n) = (0.0f64, 0usize, 0usize);
        let (mut sharp, mut path, mut len) = (0usize, vec![], 0.0);
        for s in l.pts.windows(2) {
            let (x0, y0, x1, y1) = (f64::from(s[0].x), f64::from(s[0].y), f64::from(s[1].x), f64::from(s[1].y));
            let d = (x1 - x0).hypot(y1 - y0); len += d * km;
            let k = (d / 0.1).ceil().max(1.0) as usize;
            for j in 0..=k { let f = j as f64 / k as f64; let (x, y) = (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f); let v = bil(h, gw, gh, x, y); lo = lo.min(v); up = up.max(v - lo); n += 1; lake += usize::from(wb[(y.round() as usize).min(gh - 1) * gw + (x.round() as usize).min(gw - 1)] == 2); }
            path.push((x1 - x0, y1 - y0));
        }
        for s in path.windows(2) { let (a, b) = (s[0], s[1]); let c = (a.0 * b.0 + a.1 * b.1) / (a.0.hypot(a.1) * b.0.hypot(b.1)).max(1e-9); sharp += usize::from(c < 0.0); }
        let (a, b) = (l.pts[0], l.pts[l.pts.len() - 1]);
        let net = (f64::from(b.x) - f64::from(a.x)).hypot(f64::from(b.y) - f64::from(a.y)) * km;
        let area: f64 = l.pts.windows(2).map(|s| f64::from(s[1].x - s[0].x).hypot(f64::from(s[1].y - s[0].y)) * km * f64::from(s[0].hw_km + s[1].hw_km)).sum();
        let endc = wb[(b.y.round() as usize).min(gh - 1) * gw + (b.x.round() as usize).min(gw - 1)];
        let line = p.world && (f64::from(b.x) < 1.5 || f64::from(b.x) > gw as f64 - 2.5);
        println!("F|{tag}|{}|{gw}|{}|{}|{:?}|{:?}|{:.0}|{:.0}|{}|{:?}|{len:.3}|{:.3}|{net:.3}|{area:.4}|{up:.1}|{:.1}|{:?}|{endc}|{:.3}|{sharp}|{line}|{}", w.0, p.world, p.map_width_km, e.kind.unwrap(), e.setting, volcano_attr::years(e), l.years, l.basaltic, l.source, l.len_km,
            bil(h, gw, gh, f64::from(b.x), f64::from(b.y)), l.end, lake as f64 / n.max(1) as f64, l.pts.len());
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
        // What stands there of it alone: the ground S8 found, the pile all cones made on it, how many lie over the summit, and the foot's ring without the cells of other cones.
        let sees = V_SEEN.lock().unwrap(); let see = |k: &str| sees.iter().rev().find(|s| s.0 == k).map(|s| &s.1);
        let (mut at, mut best, mut clean) = (0, f64::MIN, vec![]); let all: Vec<_> = ws.volcanoes.as_ref().unwrap().iter().enumerate().filter(|(_, o)| stamped(o, km)).collect();
        for y in (e.cy as i64 - r).max(0)..=(e.cy as i64 + r).min(gh as i64 - 1) { for a in e.cx as i64 - r..=e.cx as i64 + r {
            let x = if p.world { a.rem_euclid(gw as i64) } else if a >= 0 && a < gw as i64 { a } else { continue };
            let j = y as usize * gw + x as usize; let d = dist(e, x as f64, y as f64, gw, p.world) / e.r;
            if d <= 0.4 && h[j] > best { best = h[j]; at = j; }
            if d > 1.0 && d <= 1.3 && all.iter().all(|(m, o)| *m == i || dist(o, x as f64, y as f64, gw, p.world) > o.r) { clean.push(h[j]); }
        } }
        let (cx, cy) = ((e.cx.round() as usize).min(gw - 1), (e.cy.round() as usize).min(gh - 1)); let m = |k: &str, j: usize| see(k).map_or(f64::NAN, |f| (f64::from(f[j]) - ws.sea_level) * k_of(p, ws));
        let over: Vec<f64> = all.iter().filter(|(_, o)| dist(o, (at % gw) as f64, (at / gw) as f64, gw, p.world) < o.r * 0.7).map(|(_, o)| o.h * k).collect();
        println!("G|{tag}|{}|{}|{i}|{:?}|own {:.0}|summit {best:.0} at {},{}|centre {:.0}|under summit {:.0}|pile at summit {:.0}|pile at centre {:.0}|cones over the summit {} heights {:?}|ring {foot:.0}|clean ring n {} p50 {:.0}", w.0, w.3, e.kind.unwrap(), e.h * k, at % gw, at / gw, h[cy * gw + cx], m("s8 in", at), m("s8 out", at) - m("s8 in", at), m("s8 out", cy * gw + cx) - m("s8 in", cy * gw + cx), over.len(), over.iter().map(|v| v.round()).collect::<Vec<_>>(), clean.len(), q(clean.clone(), 0.5));
        drop(sees);
        println!("E|{tag}|{}|{gw}|{}|{i}|{:?}|{:?}|{:.0}|{:.3}|{:.1}|{top:.1}|{foot:.1}|{:.1}|{},{}", w.0, w.3, e.kind.unwrap(), e.setting, volcano_attr::years(e), e.r * km, e.h * k, top - foot, e.cx, e.cy);
    }
}

fn k_of(p: &WorldParams, ws: &WorldState) -> f64 { p.peak_m / (1.0 - ws.sea_level) }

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

/// The islands of `b` (4 cells and more) on which `a` has no land at all: their size, the height of their top, and whether a cone's middle lies on them.
fn new_islands(tag: &str, w: &Row, p: &WorldParams, a: &[f64], b: &[f64], ws: &WorldState) {
    let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let t = ws.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()); let mut done = vec![false; n];
    for s in 0..n { if done[s] || b[s] <= 0.0 { continue; } let (mut st, mut c) = (vec![s], vec![]); done[s] = true; while let Some(i) = st.pop() { c.push(i); for j in nb(i, gw, gh, p.world) { if !done[j] && b[j] > 0.0 { done[j] = true; st.push(j); } } }
        if c.len() < 4 || c.iter().any(|&i| a[i] > 0.0) { continue; }
        let top = c.iter().copied().max_by(|x, y| b[*x].total_cmp(&b[*y])).unwrap();
        let cone = t.iter().filter(|e| stamped(e, km)).map(|e| (dist(e, (top % gw) as f64, (top / gw) as f64, gw, p.world) / e.r, e)).min_by(|x, y| x.0.total_cmp(&y.0));
        println!("I|{tag}|{}|cells {}|km2 {:.2}|top {:.0} m|mean {:.0} m|nearest cone {:?} at {:.2} of its radius", w.0, c.len(), c.len() as f64 * km * km, b[top], c.iter().map(|&i| b[i]).sum::<f64>() / c.len() as f64, cone.map(|c| c.1.kind.unwrap()), cone.map_or(9.0, |c| c.0)); }
}
/// Where two arms first differ off the cones: the ground at S8's door, at S11, at S12 and the finished one, and the rain.
fn first_differs(tag: &str, w: &Row, p: &WorldParams, a: &(WorldState, Vec<f64>, Vec<(&'static str, Vec<f32>)>), b: (&WorldState, &[f64], &[(&'static str, Vec<f32>)])) {
    let (gw, km) = (p.gw, p.map_width_km / p.gw as f64); let cs: Vec<_> = a.0.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| stamped(e, km)).collect();
    let off: Vec<bool> = (0..a.1.len()).map(|i| cs.iter().all(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) > e.r + 1.0)).collect(); let sea = a.0.sea_level; let k = k_of(p, &a.0);
    let line = |x: &[f32], y: &[f32], land: bool| { let v: Vec<f64> = (0..x.len()).filter(|&i| off[i] && (f64::from(x[i]) > sea) == land).map(|i| (f64::from(y[i]) - f64::from(x[i])).abs() * k).collect(); format!("{} of {} max {:.2}", v.iter().filter(|v| **v > 0.0).count(), v.len(), v.iter().copied().fold(0.0, f64::max)) };
    let flips = |x: &[f32], y: &[f32]| (0..x.len()).filter(|&i| off[i] && (f64::from(x[i]) > sea) != (f64::from(y[i]) > sea)).count();
    let mut out = vec![]; for key in ["s8 in", "s11", "s12"] { let f = |v: &[(&'static str, Vec<f32>)]| v.iter().rev().find(|x| x.0 == key).unwrap().1.clone(); let (x, y) = (f(&a.2), f(b.2)); out.push(format!("{key}: land {} ; sea {} ; sides {}", line(&x, &y, true), line(&x, &y, false), flips(&x, &y))); }
    let rain: Vec<f64> = (0..a.1.len()).filter(|&i| off[i] && a.1[i] > 0.0).map(|i| f64::from((a.0.rainfall[i] - b.0.rainfall[i]).abs())).collect(); let temp: Vec<f64> = (0..a.1.len()).filter(|&i| off[i] && a.1[i] > 0.0).map(|i| f64::from((a.0.temperature[i] - b.0.temperature[i]).abs())).collect();
    println!("D1|{tag}|{}|sea level {:.6} > {:.6}|{}|end: land {} ; sides {}|rain p50 {:.4} p95 {:.4}|temperature p50 {:.4} p95 {:.4}", w.0, a.0.sea_level, b.0.sea_level, out.join("|"), line(&a.0.field, &b.0.field, true), flips(&a.0.field, &b.0.field), q(rain.clone(), 0.5), q(rain, 0.95), q(temp.clone(), 0.5), q(temp, 0.95));
}

/// The arms: off; l; h; hc; lhc (V_ARMS, comma separated, "-" for off). Every line of each, and what moved against off.
#[test]
#[ignore]
fn worlds() {
    let arms = std::env::var("V_ARMS").unwrap_or("-,l,h,c,lhc".into());
    for w in rows() {
        let mut off: Option<((WorldState, Vec<f64>, Vec<(&'static str, Vec<f32>)>), CivData)> = None; let mut limit: Option<Vec<f64>> = None;
        for arm in arms.split(',') {
            V_SEEN.lock().unwrap().clear();
            let p = world(w, arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); let c = civ_of(&ws, &p); let seen = V_SEEN.lock().unwrap().clone();
            println!(); world_line(arm, w, &p, &ws, &h, Some(&c));
            flows(arm, w, &p, &ws, &h, &c.water_bodies); if arm != "l" && arm != "c" { cones(arm, w, &p, &ws, &h); }
            shape(arm, w, &p, &ws, &h, &c.water_bodies); craters(arm, w, &p, &ws, &c);
            if arm == "h" { limit = Some(h.clone()); } if arm.contains('f') { if let Some(l) = &limit { new_islands(arm, w, &p, l, &h, &ws); } }
            match &off { None => off = Some(((ws, h, seen), c)), Some(o) => { moved(arm, w, &p, (&o.0.0, &o.0.1, &o.1), (&ws, &h, &c)); first_differs(arm, w, &p, &o.0, (&ws, &h, &seen)); } }
        }
    }
}

fn volcano(cx: f64, cy: f64, r: f64, kind: EdificeKind, years: f64, crater: Option<(f64, f64)>) -> PlacedEdifice {
    PlacedEdifice { setting: cartalith_terrain::VolcanicSetting::Arc, cx, cy, r, h: 0.1, kind: Some(kind), age: 0.0, years: Some(years), crater, rift_bearing: None }
}
fn civ_kept(ws: &WorldState, p: &WorldParams, keep: Option<KeptCiv>) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], keep, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}
/// Craters of every sort set under towns of finished worlds: how many settlements stand in the crater (and, for a living one, in its zone) without and with the rule.
#[test]
#[ignore]
fn fixtures() {
    let v = std::env::var("V_FIX").unwrap_or("5511,5504,5523".into());
    for seed in v.split(',').map(|s| s.parse::<i32>().unwrap()) {
        let w = W.iter().find(|w| w.0 == seed).unwrap();
        let (off, on) = (world(w, "-"), world(w, "c")); let mut ws = generate_terrain(&off); let (gw, gh, km) = (off.gw, off.gh, off.map_width_km / off.gw as f64);
        ws.volcanoes = Some(std::sync::Arc::new(vec![]));
        let bare = civ_of(&ws, &off); let soil = soil_of(&ws, &off); let mid = cartalith_civ::timeline::civ_soil_reference(&soil, &ws.field, ws.sea_level);
        let so = |s: &cartalith_civ::NamedSettlement| f64::from(soil[s.placement.y * gw + s.placement.x]);
        let at: Vec<(f64, f64, f64)> = bare.settlements.iter().map(|s| (s.placement.x as f64, s.placement.y as f64, so(s))).collect();
        let lakes: Vec<(f64, f64, f64)> = at.iter().filter_map(|a| (0..gw * gh).filter(|&i| bare.water_bodies[i] == 2).map(|i| ((i % gw) as f64, (i / gw) as f64)).map(|(x, y)| ((x - a.0).hypot(y - a.1), x, y)).min_by(|p, q| p.0.total_cmp(&q.0)).filter(|b| b.0 <= 4.0).map(|b| (b.1, b.2, 0.0))).collect();
        let r = 24.0; let c = Some((0.1, 0.25));
        let line: Vec<(f64, f64, f64)> = if off.world { at.iter().filter(|a| a.0 < 8.0).map(|a| (gw as f64 - 1.0, a.1, a.2)).chain(at.iter().filter(|a| a.0 > gw as f64 - 9.0).map(|a| (0.0, a.1, a.2))).collect() } else { vec![] };
        let cases: Vec<(&str, Vec<(f64, f64, f64)>, EdificeKind, f64, Option<(f64, f64)>)> = vec![
            ("living, 20 years", at.clone(), EdificeKind::Strato, 20.0, c), ("living, 499 999 years", at.clone(), EdificeKind::Shield, 499_999.0, c), ("dead, 500 001 years, good soil", at.iter().copied().filter(|a| a.2 >= mid).collect(), EdificeKind::Strato, 500_001.0, c),
            ("dead, poor soil", at.iter().copied().filter(|a| a.2 < mid).collect(), EdificeKind::Strato, 5e6, c), ("living caldera on a lake", lakes, EdificeKind::Strato, 20.0, Some((0.05, 0.4))), ("living, over the date line", line, EdificeKind::Strato, 20.0, Some((0.1, 0.5)))];
        println!("\nX|{seed}|cell {km:.2} km, {} settlements of them {} villages, middle soil {mid:.4}", at.len(), bare.village_tids.len());
        for (name, places, kind, years, crater) in cases {
            if places.is_empty() { println!("X|{seed}|{name}: no place to try"); continue; }
            let (mut a, mut b, mut good, mut n, mut kept_bad, mut total) = (0, 0, 0, 0, 0, vec![]);
            for part in 0..places.len().min(4) {
                let t: Vec<PlacedEdifice> = places.iter().skip(part).step_by(4).map(|p| volcano(p.0, p.1, r, kind, years, crater)).collect(); n += t.len();
                let rim = r * crater.unwrap().1; let reach = if years < 500_000.0 { rim + (4.0 / km).min((r - rim) / 2.0) } else { rim };
                ws.volcanoes = Some(std::sync::Arc::new(t.clone()));
                let inside = |c: &CivData| c.settlements.iter().filter(|s| t.iter().any(|e| dist(e, s.placement.x as f64, s.placement.y as f64, gw, off.world) <= reach)).cloned().collect::<Vec<_>>();
                let (x, y) = (civ_of(&ws, &off), civ_of(&ws, &on)); let (ix, iy) = (inside(&x), inside(&y));
                a += ix.len(); b += iy.len(); good += iy.iter().filter(|s| so(s) >= mid).count(); total.push((x.settlements.len(), y.settlements.len()));
                // A layer that is kept keeps every place; `Seed villages` over it founds none in the zone.
                let keep = |v: bool| KeptCiv { rock_column: x.rock_column, seed_villages: v, settlements: x.settlements.clone(), next_tid: x.next_tid, village_tids: x.village_tids.clone(), way_tids: cartalith_civ::timeline::civ_way_tid_index(&x.ways, &x.settlements) };
                let k = civ_kept(&ws, &on, Some(keep(false))); kept_bad += usize::from(k.settlements.iter().map(|s| (s.tid, s.placement.x, s.placement.y)).ne(x.settlements.iter().map(|s| (s.tid, s.placement.x, s.placement.y))));
                let v = civ_kept(&ws, &on, Some(keep(true))); let old: std::collections::HashSet<u64> = x.settlements.iter().map(|s| s.tid).collect(); kept_bad += inside(&v).iter().filter(|s| !old.contains(&s.tid)).count();
            }
            println!("X|{seed}|{name}: {n} craters; settlements in the crater or its zone without the rule {a}, with it {b} (on good soil {good}); settlements in all {total:?}; kept places moved or villages sown there {kept_bad}");
        }
    }
}

/// Seconds a world takes, off and with all three on, in turn; the drawing's flow tracing apart. V_REP times.
#[test]
#[ignore]
fn timing() {
    for w in rows() {
        let mut t: [Vec<f64>; 4] = Default::default();
        for _ in 0..std::env::var("V_REP").map_or(3, |v| v.parse().unwrap()) {
            for (k, arm) in ["-", "lhcf"].iter().enumerate() {
                let p = world(w, arm); let s = std::time::Instant::now(); let ws = generate_terrain(&p); t[k].push(s.elapsed().as_secs_f64());
                let s = std::time::Instant::now(); let _ = civ_of(&ws, &p); t[2 + k].push(s.elapsed().as_secs_f64());
            }
        }
        let f = |v: &Vec<f64>| format!("{:.2} ({:.2}..{:.2})", q(v.clone(), 0.5), q(v.clone(), 0.0), q(v.clone(), 1.0));
        println!("\nD|{}|{}|{} cells|land off {} on {}|civilisation off {} on {}", w.0, w.3, world(w, "-").gw, f(&t[0]), f(&t[1]), f(&t[2]), f(&t[3]));
    }
}

/// Land that the later stages make of the sea (sea when the rivers start, land at the end, off the volcanoes), in each arm: how much, how high, how deep the sea was there, whether a river runs by, in what patches.
#[test]
#[ignore]
fn mouths() {
    for w in rows() { for arm in ["-", "h", "hf"] {
        V_SEEN.lock().unwrap().clear();
        let p = world(w, arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64);
        let was = V_SEEN.lock().unwrap().iter().rev().find(|x| x.0 == "s12").unwrap().1.clone(); let k = p.peak_m / (1.0 - ws.sea_level); let was: Vec<f64> = was.iter().map(|&v| (f64::from(v) - ws.sea_level) * k).collect();
        let cs: Vec<_> = ws.volcanoes.as_ref().map_or(vec![], |v| v.iter().filter(|e| stamped(e, km)).collect()); let off = |i: usize| cs.iter().all(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) > e.r);
        let new: Vec<bool> = (0..n).map(|i| was[i] < 0.0 && h[i] > 0.0 && off(i)).collect(); let v: Vec<usize> = (0..n).filter(|&i| new[i]).collect();
        let chan = ws.channels.as_ref().map(|c| c.chan.clone()).unwrap_or_default(); let by = v.iter().filter(|&&i| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); (-3..=3i64).any(|b| (-3..=3i64).any(|a| { let (c, d) = (x + a, y + b); c >= 0 && d >= 0 && c < gw as i64 && d < gh as i64 && chan.get(d as usize * gw + c as usize).is_some_and(|q| *q != 0) })) }).count();
        let mut seen = vec![false; n]; let mut size = vec![]; for &s in &v { if seen[s] { continue; } let mut st = vec![s]; seen[s] = true; let mut c = 0; while let Some(i) = st.pop() { c += 1; for j in nb(i, gw, gh, p.world) { if new[j] && !seen[j] { seen[j] = true; st.push(j); } } } size.push(f64::from(c)); }
        // Islets: whole islands of the finished map, by size, that hold no cell that was land when the rivers started.
        let mut at = vec![false; n]; let (mut fresh, mut one) = (0, 0); let mut all1 = 0; for s0 in 0..n { if at[s0] || h[s0] <= 0.0 { continue; } let mut st = vec![s0]; at[s0] = true; let (mut c, mut old) = (0, false); while let Some(i) = st.pop() { c += 1; old |= !new[i]; for j in nb(i, gw, gh, p.world) { if h[j] > 0.0 && !at[j] { at[j] = true; st.push(j); } } } if !old { fresh += 1; one += usize::from(c == 1); } all1 += usize::from(c == 1); }
        let gone = (0..n).filter(|&i| was[i] > 0.0 && h[i] < 0.0 && off(i)).count(); let land = h.iter().filter(|v| **v > 0.0).count();
        println!("\nR|{arm}|fresh islands {fresh}, of one cell {one}; one-cell islands in all {all1}|{}|{}|{} cells of {land} land ({:.2} %), {gone} land cells lost|within 3 cells of a river {by}|height m p50 {:.1} p95 {:.1} max {:.0}|the sea there was m deep p50 {:.0} p95 {:.0}|patches {} cells p50 {:.0} most {:.0}", w.0, w.3, v.len(), 100.0 * v.len() as f64 / land as f64,
            q(v.iter().map(|&i| h[i]).collect(), 0.5), q(v.iter().map(|&i| h[i]).collect(), 0.95), v.iter().map(|&i| h[i]).fold(0.0, f64::max), q(v.iter().map(|&i| -was[i]).collect(), 0.5), q(v.iter().map(|&i| -was[i]).collect(), 0.95), size.len(), q(size.clone(), 0.5), size.iter().copied().fold(0.0, f64::max));
    } }
}

/// Which part of a changed world moves the towns: today's world with one part after another taken from the world with the limit and the floor, and that world with the landmass score's two maxima held at today's.
#[test]
#[ignore]
fn why() {
    for w in rows() {
        let far = |a: &CivData, b: &CivData| { let at: std::collections::HashSet<_> = b.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect(); a.settlements.iter().filter(|s| !at.contains(&(s.placement.x, s.placement.y))).count() };
        let (p, r) = (world(w, "-"), world(w, "hf")); let (a, b) = (generate_terrain(&p), generate_terrain(&r)); let ca = civ_of(&a, &p); let held = *cartalith_civ::V_LAST.lock().unwrap();
        let cb = civ_of(&b, &r); let mut o = vec![format!("all {}", far(&ca, &cb))];
        *cartalith_civ::V_HOLD.lock().unwrap() = held; o.push(format!("(control: today again, held {})", far(&ca, &civ_of(&a, &p)))); o.push(format!("all, landmass maxima held {}", far(&ca, &civ_of(&b, &r)))); *cartalith_civ::V_HOLD.lock().unwrap() = None;
        let mut x = generate_terrain(&p); let (s, t) = (a.sea_level, b.sea_level); let mut f = a.field.to_vec(); for i in 0..f.len() { if f64::from(a.field[i]) < s && f64::from(b.field[i]) < t { f[i] = b.field[i]; } } x.field = f.into(); o.push(format!("sea depth only {}", far(&ca, &civ_of(&x, &p))));
        let mut y = generate_terrain(&p); y.rainfall = b.rainfall.clone(); y.temperature = b.temperature.clone(); o.push(format!("rain and temperature only {}", far(&ca, &civ_of(&y, &p))));
        let mut z = generate_terrain(&p); let mut m = 0; let mut f = a.field.to_vec(); for i in 0..f.len() { let (l, k) = (f64::from(a.field[i]) >= s, f64::from(b.field[i]) >= t); if l != k { f[i] = b.field[i]; m += 1; } } z.field = f.into(); o.push(format!("coast only ({m} cells) {}", far(&ca, &civ_of(&z, &p))));
        println!("\nY|{}|{}|towns {}|moved by: {}", w.0, w.3, ca.settlements.len(), o.join("; "));
    }
}

/// Why the temperature of the land moves between "no switch" and "all" (land in both, off the volcanoes, |change| in degrees, p50 and p95): in all; what the height's own change makes (lapse rate); what the
/// currents make, of these the part that comes from the coast and the islands (the finished map's land over today's sea) and the part that comes from the depth of the sea.
#[test]
#[ignore]
fn why_temp() {
    for w in rows() {
        let make = |arm: &str| { let p = world(w, arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); (p, ws, h) };
        let (a, b) = (make("-"), make("hf")); let (gw, gh, n, km) = (a.0.gw, a.0.gh, a.0.gw * a.0.gh, a.0.map_width_km / a.0.gw as f64); let sea = a.1.sea_level;
        assert!((sea - b.1.sea_level).abs() < 1e-9, "one sea level");
        let cs: Vec<_> = a.1.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| stamped(e, km)).collect();
        let at: Vec<usize> = (0..n).filter(|&i| a.2[i] > 0.0 && b.2[i] > 0.0 && cs.iter().all(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, a.0.world) > e.r + 1.0)).collect();
        let warm = |f: &[f32], p: &WorldParams, shelf: f64| -> Vec<f64> {
            let (mut t, mut r) = (vec![0f32; n], vec![0f32; n]); let q = cartalith_engine::weather_params_for(p, sea);
            cartalith_climate::apply_ocean_currents(gw, gh, f, &mut t, &mut r, sea, p.world, q.lat_n, q.lat_s, q.equator_temp, q.pole_temp, q.tilt_deg, q.rotation_hours, q.wind_manual, q.wind_dir_deg, q.press_k, q.current_k, shelf);
            t.iter().map(|v| f64::from(*v)).collect() };
        // Today's sea under the finished map's coast: where both are sea the old depth, elsewhere the new ground.
        let coast: Vec<f32> = (0..n).map(|i| if a.2[i] < 0.0 && b.2[i] < 0.0 { a.1.field[i] } else { b.1.field[i] }).collect();
        let (c0, c1, cm) = (warm(&a.1.field, &a.0, cartalith_climate::SHELF), warm(&b.1.field, &b.0, cartalith_climate::shelf_over(sea, b.1.sea_floor_settled)), warm(&coast, &a.0, cartalith_climate::SHELF));
        let share = warm(&b.1.field, &b.0, cartalith_climate::SHELF);
        let say = |f: &dyn Fn(usize) -> f64| { let v: Vec<f64> = at.iter().map(|&i| f(i).abs()).collect(); format!("{:.3} {:.3}", q(v.clone(), 0.5), q(v, 0.95)) };
        let lapse = a.0.climate.lapse_rate * a.0.planet.g / 1000.0;
        println!("\nY2|{}|{}|{} land cells|all {}|height {}|height's change m {}|currents {}|of the coast and islands {}|of the depth {}|of the depth, the shelf a share {}|the rest {}", w.0, w.3, at.len(), say(&|i| f64::from(b.1.temperature[i] - a.1.temperature[i])), say(&|i| lapse * (b.2[i] - a.2[i])), say(&|i| b.2[i] - a.2[i]),
            say(&|i| c1[i] - c0[i]), say(&|i| cm[i] - c0[i]), say(&|i| c1[i] - cm[i]), say(&|i| share[i] - cm[i]), say(&|i| f64::from(b.1.temperature[i] - a.1.temperature[i]) + lapse * (b.2[i] - a.2[i]) - (c1[i] - c0[i])));
        // How the land itself moved, with its sign, by its distance from today's sea.
        let mut near = vec![f64::MAX; n]; let mut ring: Vec<usize> = (0..n).filter(|&i| a.2[i] <= 0.0).collect(); for &i in &ring { near[i] = 0.0; } let mut d = 0.0;
        while !ring.is_empty() { d += 1.0; let mut next = vec![]; for i in ring { for j in nb(i, gw, gh, a.0.world) { if near[j] == f64::MAX { near[j] = d; next.push(j); } } } ring = next; }
        let by = |lo: f64, hi: f64| { let v: Vec<f64> = at.iter().filter(|&&i| near[i] >= lo && near[i] < hi).map(|&i| b.2[i] - a.2[i]).collect(); let up = v.iter().filter(|x| **x > 0.0).count(); format!("{} cells, higher {:.2}, p5 {:.0} p50 {:.0} p95 {:.0}", v.len(), up as f64 / v.len().max(1) as f64, q(v.clone(), 0.05), q(v.clone(), 0.5), q(v, 0.95)) };
        println!("\nY3|{}|{}|within 3 cells of the sea: {}|4 to 10: {}|farther: {}", w.0, w.3, by(1.0, 4.0), by(4.0, 11.0), by(11.0, 1e9));
    }
}
/// The river cells that climb more than 50 m to the next, in each arm: where, how high both lie, how far the nearest volcano is in its radii, its years, and how the ground stood when the rivers were cut.
#[test]
#[ignore]
fn climbs() {
    for w in rows() { for arm in ["-", "h", "hf"] {
        V_SEEN.lock().unwrap().clear();
        let p = world(w, arm); let ws = generate_terrain(&p); let h = metres(&ws, &p); let c = civ_of(&ws, &p); let (gw, km) = (p.gw, p.map_width_km / p.gw as f64); let Some(ch) = ws.channels.as_ref() else { continue };
        for i in 0..h.len() { if ch.chan[i] == 0 || ch.recv[i] < 0 { continue; } let r = ch.recv[i] as usize; if h[r] - h[i] <= 50.0 || c.water_bodies[i] == 2 || c.water_bodies[r] == 2 { continue; }
            let e = ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| stamped(e, km)).min_by(|x, y| { let d = |e: &PlacedEdifice| dist(e, (r % gw) as f64, (r / gw) as f64, gw, p.world) / e.r; d(x).total_cmp(&d(y)) });
            println!("\nZ|{arm}|{}|{},{} at {:.0} m > {},{} at {:.0} m|next cell's nearest volcano {:?} of {:.0} years at {:.2} of its radius|cells that drain into it {}", w.0, i % gw, i / gw, h[i], r % gw, r / gw, h[r], e.map(|e| e.kind.unwrap()), e.map_or(0.0, |e| volcano_attr::years(e)), e.map_or(9.0, |e| dist(e, (r % gw) as f64, (r / gw) as f64, gw, p.world) / e.r), ch.recv.iter().filter(|q| **q == i as i32).count()); }
    } }
}
