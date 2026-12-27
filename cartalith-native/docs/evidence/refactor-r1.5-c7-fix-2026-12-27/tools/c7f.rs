//! C-7's fix (`volc.young_after_ice`): each world off and on, on the check's seeds and the builder's. Made of the check's `c7v.rs`, with three things more: the flat plates at 1 m,
//! each young volcano's summit planned against finished, and the older ground K7 bares against a world that never had the young ones, on every world. `wire.py` puts it into
//! cartalith-godot's library tests with looks into the stages (`cartalith_engine::SEEN`) and takes it all out again; never part of the build.
//! V_SEEDS: which worlds (all without it). V_SIDE=1: also the world whose young cones were never stamped (VAR 8) and the one whose cones are laid on that world's ground (VAR 16).
//! V_TWICE=1: the switch on twice, compared. V_NO_TOWNS=1: no towns (half the time). V_GPU=1: on the graphics card.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::{volcano_attr, EdificeKind, PlacedEdifice};
use std::sync::atomic::Ordering::Relaxed;

/// Seed, km, planet, archetype, latitudes, the strongest ice, cells across.
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, bool, usize);
const COLD: Option<(f64, f64)> = Some((74.0, 61.0));
const HOT: Option<(f64, f64)> = Some((12.0, 2.0));
/// The builder's cold, mild and hot.
const COLD_B: Option<(f64, f64)> = Some((72.0, 60.0));
const COOL_B: Option<(f64, f64)> = Some((58.0, 48.0));
const HOT_B: Option<(f64, f64)> = Some((14.0, 4.0));
const W: &[Row] = &[
    (9101, 400.0, false, "earth", COLD, false, 1024), (9102, 800.0, false, "rift", COLD, false, 1024), (9103, 800.0, false, "volcanic", HOT, false, 1024),
    (9104, 600.0, false, "volcanic", None, false, 1024), (9105, 1200.0, false, "archipelago", None, false, 1024), (9106, 1000.0, false, "earth", HOT, false, 1024),
    (9107, 1600.0, false, "supercontinent", COLD, false, 1024), (9108, 2400.0, false, "volcanic", COLD, false, 1024), (9109, 500.0, false, "archipelago", COLD, false, 1024),
    (9110, 800.0, false, "rift", None, false, 2048),
    (9201, 40_075.0, true, "volcanic", None, false, 1024), (9202, 9_000.0, true, "archipelago", None, false, 1024), (9203, 4_000.0, true, "volcanic", None, false, 1024),
    (9301, 800.0, false, "rift", COLD, true, 1024), (9302, 1000.0, false, "earth", COLD, true, 1024),
    // The builder's.
    (7101, 300.0, false, "earth", COLD_B, false, 1024), (7102, 500.0, false, "rift", COLD_B, false, 1024), (7103, 800.0, false, "archipelago", COLD_B, false, 1024), (7104, 800.0, false, "rift", COOL_B, false, 1024),
    (7105, 800.0, false, "earth", None, false, 1024), (7106, 800.0, false, "volcanic", HOT_B, false, 1024), (7107, 1200.0, false, "rift", COLD_B, false, 1024), (7108, 1600.0, false, "earth", COLD_B, true, 1024),
    (7113, 800.0, false, "classic", COLD_B, false, 1024), (7201, 40_075.0, true, "earth", None, false, 1024), (7205, 20_000.0, true, "volcanic", None, false, 1024), (7206, 12_000.0, true, "rift", None, false, 1024),
];

fn world(w: &Row) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.0, w.1, w.6, reference_grid_h(w.6, w.2));
    (p.world, p.use_gpu) = (w.2, std::env::var("V_GPU").is_ok());
    if let Some(a) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        let k = a.1;
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { p.world_structure.enabled = false; }
    if w.6 == 256 { p.volc.count = 120; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    if w.5 { (p.passes.glacial_kg, p.passes.glacial_passes) = (1.0, 30); }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn mean(v: impl Iterator<Item = f64>) -> f64 { let (s, n) = v.fold((0.0, 0), |a, x| (a.0 + x, a.1 + 1)); if n == 0 { f64::NAN } else { s / f64::from(n) } }
fn q(mut v: Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }

#[test]
#[ignore]
fn c7f() {
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    let side = std::env::var("V_SIDE").is_ok();
    // 9401 to 9430: small planets with 120 volcanoes, only to find young cones over the date line.
    let small: Vec<Row> = (9401..=9430).map(|k| (k, 3_000.0, true, "volcanic", None, false, 256)).collect();
    for w in W.iter().chain(&small).filter(|w| if only.is_empty() { w.0 < 9401 } else { only.split(',').any(|s| s == w.0.to_string()) }) {
        let mut p = world(w);
        let (gw, gh) = (p.gw, p.gh);
        let n = gw * gh;
        let km = p.map_width_km / gw as f64;
        let say = |k: &str, v: String| println!("V|{}|{}|{k}|{v}", w.0, w.3);
        type Seen = Vec<(&'static str, Vec<f32>)>;
        let mut run = |on: bool, var: u32| -> (WorldState, Seen) {
            p.volc.young_after_ice = on;
            cartalith_engine::VAR.store(var, Relaxed);
            cartalith_engine::SEEN.lock().unwrap().clear();
            println!("DOMESITE|{} {on} {var}", w.0);
            let ws = generate_terrain(&p);
            cartalith_engine::VAR.store(0, Relaxed);
            (ws, std::mem::take(&mut *cartalith_engine::SEEN.lock().unwrap()))
        };
        let (a, sa) = run(false, 0);
        let (b, sb) = run(true, 0);
        say("same", format!("sea level {}, marks {}, impact {}", a.sea_level.to_bits() == b.sea_level.to_bits(), a.volcanic_field == b.volcanic_field, a.impact_field == b.impact_field));
        if std::env::var("V_TWICE").is_ok() { let (c, _) = run(true, 0); say("twice", format!("field {}, rivers {}, rain {}, table {}", b.field == c.field, b.channels.as_ref().map(|c| &c.chan) == c.channels.as_ref().map(|c| &c.chan), b.rainfall == c.rainfall, b.volcanoes == c.volcanoes)); }
        let extra = side.then(|| { let v8 = run(false, 8); *cartalith_engine::GROUND.lock().unwrap() = v8.1.iter().find(|x| x.0 == "k7 out").unwrap().1.clone(); (v8, run(true, 16)) });
        let p = p;
        let mpu = p.peak_m / (1.0 - a.sea_level);
        let m = |f: &[f32]| f.iter().map(|&v| (f64::from(v) - a.sea_level) * mpu).collect::<Vec<f64>>();
        let see = |s: &Seen, k: &str| m(&s.iter().find(|x| x.0 == k).unwrap_or_else(|| panic!("{k}")).1);
        let (ha, hb) = (m(&a.field), m(&b.field));
        let (Some(ta), Some(tb)) = (&a.volcanoes, &b.volcanoes) else { say("none", String::new()); continue };
        let idx = |k: &str| sb.iter().find(|x| x.0 == k).unwrap().1.iter().map(|&v| v as usize).collect::<Vec<_>>();
        let rows = idx("rows");
        let culled = cartalith_terrain::cinder_floor_culled(km);
        let planned = |e: &PlacedEdifice| matches!(e.kind, Some(EdificeKind::Cinder | EdificeKind::Strato | EdificeKind::Shield));
        let drawn = |e: &PlacedEdifice| planned(e) && !(culled && e.kind == Some(EdificeKind::Cinder));
        // I-6 by the table alone.
        let want: Vec<usize> = { let mut v: Vec<usize> = (0..tb.len()).filter(|&i| drawn(&tb[i]) && tb[i].years.unwrap() < 10_000.0).collect(); v.sort_by(|&x, &y| tb[y].years.unwrap().total_cmp(&tb[x].years.unwrap())); v };
        let sup = tb.iter().any(|e| e.kind == Some(EdificeKind::Supervolcano));
        let count = |t: &[PlacedEdifice], k| t.iter().filter(|e| e.kind == Some(k)).count();
        say("count", format!("{km:.2} km a cell, sea {:.4}, {mpu:.0} m a unit; stamped {}, young {}, held back {} (same set and order {}), supervolcano {sup}; domes {} > {}, maars {} > {}", a.sea_level, ta.iter().filter(|e| drawn(e)).count(), want.len(), rows.len(), rows == want, count(ta, EdificeKind::Dome), count(tb, EdificeKind::Dome), count(ta, EdificeKind::Maar), count(tb, EdificeKind::Maar)));
        if rows.is_empty() { say("same field", format!("{}", a.field == b.field)); continue; }
        let dx = |a: f64, b: f64| { let d = a - b; if p.world { d - gw as f64 * (d / gw as f64).round() } else { d } };
        let far = |e: &PlacedEdifice, i: usize| dx((i % gw) as f64, e.cx).hypot((i / gw) as f64 - e.cy) / e.r;
        let disc = |e: &PlacedEdifice, k: f64| -> Vec<(usize, f64)> { let r = e.r * k + 1.0; let mut v = vec![]; for y in ((e.cy - r) as i64).max(0)..=((e.cy + r) as i64).min(gh as i64 - 1) { for x in (e.cx - r).floor() as i64..=(e.cx + r) as i64 { let x = if p.world { x.rem_euclid(gw as i64) } else if x >= 0 && x < gw as i64 { x } else { continue }; let i = y as usize * gw + x as usize; let t = far(e, i); if t <= k { v.push((i, t)); } } } v };
        let mut zone = vec![0u8; n];
        for &k in &rows { for (i, t) in disc(&tb[k], 1.5) { zone[i] = zone[i].max(if t <= 1.0 { 2 } else { 1 }); } }
        let nb8 = |i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v = vec![]; for ddy in -1..=1i64 { for ddx in -1..=1i64 { if (ddx, ddy) == (0, 0) { continue; } let xx = if p.world { (x + ddx).rem_euclid(gw as i64) } else { x + ddx }; if xx >= 0 && xx < gw as i64 && y + ddy >= 0 && y + ddy < gh as i64 { v.push((y + ddy) as usize * gw + xx as usize); } } } v };
        let near = |f: &[f64], i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); (-1..=1).map(|dy| (-1..=1).map(|dx| { let xx = if p.world { (x + dx).rem_euclid(gw as i64) } else { (x + dx).clamp(0, gw as i64 - 1) }; format!("{:.0}", f[(y + dy).clamp(0, gh as i64 - 1) as usize * gw + xx as usize]) }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" / ") };
        let who = |i: usize| rows.iter().filter(|&&k| far(&tb[k], i) <= 1.5).map(|&k| format!("{:?} {:.0}yr r{:.1} t{:.2}", tb[k].kind.unwrap(), tb[k].years.unwrap(), tb[k].r, far(&tb[k], i))).collect::<Vec<_>>().join(", ");
        const Z: [&str; 3] = ["elsewhere", "beside", "on cones"];

        // 1. The largest single cells of the late stamp and of the finished map, by zone; with how far the cell moved against its own neighbours.
        let (ki, ko, ci, co) = (see(&sb, "k7 in"), see(&sb, "k7 out"), see(&sb, "k8 in"), see(&sb, "k8 out"));
        // V_DUMP=<dir>: finished heights off and on, the land K7 was handed and left, before and after K8 (f32, metres), then the zones (u8), for the checks of the pictures and of single places.
        if let Ok(d) = std::env::var("V_DUMP") { let mut v: Vec<u8> = [&ha, &hb, &ki, &ko, &ci, &co].iter().flat_map(|f| f.iter().flat_map(|&x| (x as f32).to_le_bytes())).collect(); v.extend(&zone); std::fs::write(format!("{d}/{}.bin", w.0), v).unwrap(); say("dump", format!("{gw} {gh} {mpu}")); for &k in &rows { say("row", format!("{:?} {} {} {} {} {}", tb[k].kind.unwrap(), tb[k].years.unwrap(), tb[k].cx, tb[k].cy, tb[k].r, tb[k].h)); } }
        for (name, x, y) in [("lift off", &ki, &ko), ("late stamp", &ci, &co), ("finished", &ha, &hb)] { for z in 0..3u8 { for up in [1.0, -1.0] {
            let Some(i) = (0..n).filter(|&i| zone[i] == z).max_by(|&i, &j| (up * (y[i] - x[i])).total_cmp(&(up * (y[j] - x[j])))) else { continue };
            let d = y[i] - x[i];
            if d * up > 0.5 { let nd: Vec<f64> = nb8(i).iter().map(|&j| y[j] - x[j]).collect(); say("largest", format!("{name}, {}: {d:+.0} m at ({},{}), neighbours moved {:+.0}..{:+.0}; {}; {} > {}", Z[z as usize], i % gw, i / gw, nd.iter().copied().fold(f64::MAX, f64::min), nd.iter().copied().fold(f64::MIN, f64::max), who(i), near(x, i), near(y, i))); }
        } } }
        // 2. One-cell spikes, pits and steps of the finished map: how many, off and on, and the worst that are new.
        let over = |f: &[f64], i: usize| nb8(i).iter().map(|&j| f[j]).fold(f64::MIN, f64::max);
        let under = |f: &[f64], i: usize| nb8(i).iter().map(|&j| f[j]).fold(f64::MAX, f64::min);
        for z in 0..3u8 {
            let cells: Vec<usize> = (0..n).filter(|&i| zone[i] == z && (ha[i] > -200.0 || hb[i] > -200.0)).collect();
            let spike = |f: &[f64], i: usize| f[i] - over(f, i);
            let pit = |f: &[f64], i: usize| under(f, i) - f[i];
            let step = |f: &[f64], i: usize| nb8(i).iter().map(|&j| (f[j] - f[i]).abs()).fold(0.0, f64::max);
            let c = |f: &[f64], g: &dyn Fn(&[f64], usize) -> f64, t: f64| cells.iter().filter(|&&i| g(f, i) > t).count();
            say("single", format!("{}: spikes over 50/200 m {}/{} > {}/{}; pits over 50/200 m {}/{} > {}/{}; steps over 500/2000 m {}/{} > {}/{}", Z[z as usize], c(&ha, &spike, 50.0), c(&ha, &spike, 200.0), c(&hb, &spike, 50.0), c(&hb, &spike, 200.0), c(&ha, &pit, 50.0), c(&ha, &pit, 200.0), c(&hb, &pit, 50.0), c(&hb, &pit, 200.0), c(&ha, &step, 500.0), c(&ha, &step, 2000.0), c(&hb, &step, 500.0), c(&hb, &step, 2000.0)));
            for (name, g) in [("spike", &spike as &dyn Fn(&[f64], usize) -> f64), ("pit", &pit), ("step", &step)] {
                if let Some(&i) = cells.iter().max_by(|&&i, &&j| (g(&hb, i) - g(&ha, i).max(0.0)).total_cmp(&(g(&hb, j) - g(&ha, j).max(0.0)))) { let v = (g(&ha, i).max(0.0), g(&hb, i)); if v.1 - v.0 > 30.0 { say("worst", format!("new {name}, {}: {:.0} > {:.0} m at ({},{}); {}; {} > {}", Z[z as usize], v.0, v.1, i % gw, i / gw, who(i), near(&ha, i), near(&hb, i))); } }
            }
        }
        // 3. What the coast hold lifts, off and on, and from how deep; and the finished shelf it leaves.
        for (name, s, f) in [("off", &sa, &ha), ("on", &sb, &hb)] {
            let (x, y) = (see(s, "hold in"), see(s, "hold out"));
            let l: Vec<(usize, f64)> = (0..n).filter(|&i| y[i] > x[i]).map(|i| (i, y[i] - x[i])).collect();
            let deep = |d: f64| l.iter().filter(|c| c.1 > d).count();
            let top = l.iter().max_by(|a, b| a.1.total_cmp(&b.1));
            say("hold", format!("{name}: lifted {} (on cones {}), over 10 m {}, over 100 m {}, over 1 000 m {}; most {}", l.len(), l.iter().filter(|c| zone[c.0] == 2).count(), deep(10.0), deep(100.0), deep(1000.0), top.map_or("-".into(), |t| format!("{:.0} m at ({},{}): {} > finished {}", t.1, t.0 % gw, t.0 / gw, near(&x, t.0), near(f, t.0)))));
            // Which stage moved the cells it had to lift by over 100 m.
            if name == "on" { let d: Vec<usize> = l.iter().filter(|c| c.1 > 100.0).map(|c| c.0).collect(); if !d.is_empty() { say("holdwhy", ["k7 in", "k7 out", "k8 in", "k8 out", "pits", "breach", "kinds", "hold in", "hold out"].map(|k| { let f = see(s, k); format!("{k} {:.0}", mean(d.iter().map(|&i| f[i]))) }).join(", ")); } }
        }
        // 4. Every young cone: is it there, once?
        for &k in &rows {
            let e = &tb[k];
            let (c, ring) = (disc(e, 0.35), disc(e, 1.3).into_iter().filter(|c| c.1 > 1.0).collect::<Vec<_>>());
            let at = |f: &[f64]| mean(c.iter().map(|c| f[c.0]));
            let round = |f: &[f64]| mean(ring.iter().map(|c| f[c.0]));
            let got = at(&co) - at(&ci);
            let plan = at(&ki) - at(&ko);
            let low = disc(e, 1.0).iter().filter(|c| co[c.0] < ci[c.0] - 0.01).count();
            let edge: std::collections::HashSet<usize> = disc(e, 1.0).iter().map(|c| c.0).collect();
            let mut foot = (0.0, 0usize, 0usize);
            for &i in &edge { for j in nb8(i) { if !edge.contains(&j) { let g = (co[i] - co[j]).abs() - (ci[i] - ci[j]).abs(); if g > foot.0 { foot = (g, i, j); } } } }
            let others = rows.iter().filter(|&&j| j != k && dx(tb[j].cx, e.cx).hypot(tb[j].cy - e.cy) < tb[j].r + e.r).count();
            say("cone", format!("{:?} {:.0}yr ({:.1},{:.1}) r {:.1} = {:.1} km, h {:.0} m, touching {others}; laid {got:.0} of {plan:.0} m planned at the top ({:.2}); finished over its ring {:.0} > {:.0} m; lowered cells {low}; foot step grew at most {:.0} m ({:.0} beside {:.0})", e.kind.unwrap(), e.years.unwrap(), e.cx, e.cy, e.r, e.r * km, e.h * mpu, got / plan, at(&ha) - round(&ha), at(&hb) - round(&hb), foot.0, co[foot.1], co[foot.2]));
        }
        // The plates: cells of young cones at exactly the coast hold's 1 m, and the largest of them in one piece.
        for (name, h) in [("off", &ha), ("on", &hb)] {
            let flat = |i: usize| zone[i] == 2 && (h[i] - 1.0).abs() < 0.05;
            let (mut done, mut big, mut all, mut high) = (vec![false; n], 0, 0, 0);
            for s in 0..n { if done[s] || !flat(s) { continue; } let (mut v, mut j) = (vec![s], 0); done[s] = true; while j < v.len() { for x in nb8(v[j]) { if flat(x) && !done[x] { done[x] = true; v.push(x); } } j += 1; } big = big.max(v.len()); all += v.len(); high += v.iter().filter(|&&i| ha[i] > 100.0).count(); }
            say("plate", format!("{name}: cells at 1 m {all} (of them over 100 m with the switch off {high}), largest {big} cells = {:.1} km2", big as f64 * km * km));
        }
        // Each young volcano's summit: its highest cell within 0.35 radii on the planned land, as it was laid, and finished; and today.
        let (mut kept, mut flat) = (vec![], 0);
        for &k in &rows {
            let hi = |f: &[f64]| disc(&tb[k], 0.35).iter().map(|c| f[c.0]).fold(f64::MIN, f64::max);
            let (p0, l, f, t, g) = (hi(&ki), hi(&co), hi(&hb), hi(&ha), hi(&ci));
            if p0 > 100.0 { kept.push(f / p0); flat += usize::from(f < 2.0); }
            let e = &tb[k];
            // The older volcanoes whose cone covers this summit, with their crater's share of the radius and its depth: a collapse there cut the plan and not the young cone.
            if p0 > 100.0 && f > 1.2 * p0 {
                let old: Vec<String> = tb.iter().enumerate().filter(|(j, o)| !rows.contains(j) && dx(o.cx, e.cx).hypot(o.cy - e.cy) < o.r).map(|(_, o)| format!("{:?} {:.0}yr at t {:.2} of r {:.1}, crater {:?}", o.kind, o.years.unwrap_or(-1.0), dx(o.cx, e.cx).hypot(o.cy - e.cy) / o.r, o.r, o.crater)).collect();
                let c = disc(e, 0.35).iter().map(|c| c.0).max_by(|a, b| hb[*a].total_cmp(&hb[*b])).unwrap();
                say("tall", format!("{:?} {:.0}yr at ({},{}): {}; older ones over it: {}", e.kind.unwrap(), e.years.unwrap(), c % gw, c / gw, ["s8 in", "s8 out", "remap in", "remap out", "k7 in", "k7 out", "k8 in", "k8 out", "hold out"].map(|k| format!("{k} {:.0}", see(&sb, k)[c])).join(", "), old.join("; ")));
            }
            // A summit more than a fifth under its plan: where it lost it, at the plan's own summit cell and round it.
            if p0 > 100.0 && f < 0.8 * p0 {
                let c = disc(e, 0.35).iter().map(|c| c.0).max_by(|a, b| ki[*a].total_cmp(&ki[*b])).unwrap();
                say("short", format!("{:?} {:.0}yr, metres at ({},{}) and its eight neighbours: {}", e.kind.unwrap(), e.years.unwrap(), c % gw, c / gw, ["k7 in", "k7 out", "ice out", "k8 in", "k8 out", "hold in", "hold out"].map(|k| { let f = see(&sb, k); format!("{k} {:.0} [{}]", f[c], nb8(c).iter().map(|&j| format!("{:.0}", f[j])).collect::<Vec<_>>().join(" ")) }).join("; ")));
            }
            say("summit", format!("{:?} {:.0}yr ({:.0},{:.0}) r {:.1} h {:.0} m: planned {p0:.0}, today {t:.0}, ground before it {g:.0}, laid {l:.0}, finished {f:.0} m", e.kind.unwrap(), e.years.unwrap(), e.cx, e.cy, e.r, e.h * mpu));
        }
        say("summits", format!("planned over 100 m: {}; at or under 1 m now {flat}; finished over planned: least {:.2} p10 {:.2} p50 {:.2} most {:.2}; under 0.5: {}", kept.len(), q(kept.clone(), 0.0), q(kept.clone(), 0.1), q(kept.clone(), 0.5), q(kept.clone(), 1.0), kept.iter().filter(|v| **v < 0.5).count()));
        // How much of the ground's own valleys shows through the cone: how far a cell of its flank lies under the lower shoulder of the valley it is in, valleys told by a closing with a disc of
        // a third of the radius, straight from the definition (not the code's own). Before the cone, after it, and today.
        for &k in rows.iter().filter(|&&k| tb[k].r > 9.0) { let e = &tb[k]; let c = (e.r / 3.0).round() as i64;
            let reach: Vec<(i64, i64)> = (-c..=c).flat_map(|y| (-c..=c).map(move |x| (x, y))).filter(|d| d.0 * d.0 + d.1 * d.1 <= c * c).collect();
            let deep = |f: &[f64]| { let (o, w) = (e.r as i64 + 2 * c + 2, 2 * (e.r as i64 + 2 * c + 2) + 1); let (x0, y0) = (e.cx as i64 - o, e.cy as i64 - o);
                let g: Vec<f32> = (0..w * w).map(|j| { let (x, y) = (x0 + j % w, (y0 + j / w).clamp(0, gh as i64 - 1)); f[y as usize * gw + if p.world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) } as usize] as f32 }).collect();
                let go = |g: &[f32], up: bool| (0..w * w).map(|j| { let (x, y) = (j % w, j / w); if x < c || y < c || x >= w - c || y >= w - c { return g[j as usize]; } reach.iter().map(|d| g[(j + d.1 * w + d.0) as usize]).fold(if up { f32::MIN } else { f32::MAX }, |a, b| if up { a.max(b) } else { a.min(b) }) }).collect::<Vec<f32>>();
                let s = go(&go(&g, true), false);
                q((0..w * w).filter(|j| { let (x, y) = ((x0 + j % w) as f64, (y0 + j / w) as f64); let t = (x - e.cx).hypot(y - e.cy) / e.r; (0.15..=0.8).contains(&t) && y >= 0.0 && y < gh as f64 }).map(|j| f64::from(s[j as usize] - g[j as usize])).collect(), 0.95) };
            say("valley", format!("{:?} r {:.0} h {:.0} m ({:.0},{:.0}): the deepest twentieth of its flank lies in a valley {:.0} m deep on the ground, {:.0} m on the cone, today {:.0} m", e.kind.unwrap(), e.r, e.h * mpu, e.cx, e.cy, deep(&ci), deep(&co), deep(&ha)));
        }
        // 5. The rock (duty 3): lava floor on the ground, and the thickness.
        let rock = idx("rock");
        let col = b.geology.column().unwrap();
        let floor = rock.iter().filter(|&&i| co[i] > ci[i]).map(|&i| ((f64::from(col.contact[i]) - a.sea_level) * mpu - ci[i]).abs()).fold(0.0, f64::max);
        say("rock", format!("young lava on {} cells, of them bare {}; floor off by at most {floor:.2} m; soil on it at most {:.4}", rock.len(), rock.iter().filter(|&&i| co[i] <= ci[i]).count(), rock.iter().filter(|&&i| co[i] > ci[i]).map(|&i| col.regolith[i]).fold(0.0, f32::max)));
        // 6. Water: dry rivers, lakes by lake.
        let lakes = |ws: &WorldState| render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification.to_vec();
        let (wa, wb) = (lakes(&a), lakes(&b));
        for (name, ws, h, wt) in [("off", &a, &ha, &wa), ("on", &b, &hb, &wb)] {
            let ch = ws.channels.as_ref().unwrap();
            let dry = (0..n).filter(|&s| ch.chan[s] != 0).filter(|&s| { let mut i = s; for _ in 0..n { if h[i] < 0.0 || wt[i] != 0 { return false; } let r = ch.recv[i]; if r < 0 { let (x, y) = (i % gw, i / gw); return !(y == 0 || y == gh - 1 || (!p.world && (x == 0 || x == gw - 1))); } i = r as usize; } true }).count();
            // A river cell whose receiver lies over it: the water would climb.
            let climb: Vec<f64> = (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && h[i] > 0.0).map(|i| h[ch.recv[i] as usize] - h[i]).filter(|v| *v > 1.0).collect();
            say("water", format!("{name}: river cells {} (on cones {}), dry {dry}, climbing over 1 m {} (over 50 m {}, most {:.0}); lake cells {}", ch.chan.iter().filter(|&&c| c != 0).count(), (0..n).filter(|&i| ch.chan[i] != 0 && zone[i] == 2).count(), climb.len(), climb.iter().filter(|v| **v > 50.0).count(), climb.iter().copied().fold(0.0, f64::max), wt.iter().filter(|&&c| c == 2).count()));
            // Where a river climbs by over 50 m, and which of two things it is: `hollow`, the land before the rivers had the climb already (the river leaves a hollow over its sill, as a lake does), or
            // `cut`, it had not: the river cut the one cell deeper than the next.
            let seen = m(&(if name == "off" { &sa } else { &sb }).iter().find(|x| x.0 == "hold out").unwrap().1);
            let up: Vec<(usize, f64, bool)> = (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && h[i] > 0.0).map(|i| { let r = ch.recv[i] as usize; (i, h[r] - h[i], seen[r] - seen[i] > 1.0) }).filter(|v| v.1 > 50.0).collect();
            let of = |hollow: bool, cone: bool| up.iter().filter(|v| v.2 == hollow && (zone[v.0] == 2) == cone).count();
            say("climb", format!("{name}: over 50 m {}: out of a hollow {} on cones, {} elsewhere; cut {} on cones, {} elsewhere", up.len(), of(true, true), of(true, false), of(false, true), of(false, false)));
            for v in up.iter().filter(|v| zone[v.0] == 2) { let r = ch.recv[v.0] as usize; say("climbs", format!("{name}: +{:.0} m at ({},{}), {}; {}; ground before the cone {:.0}/{:.0}, before the rivers {:.0}/{:.0}, {}", v.1, v.0 % gw, v.0 / gw, if v.2 { "hollow" } else { "cut" }, who(v.0), ci[v.0], ci[r], seen[v.0], seen[r], if wt[v.0] == 2 { "a lake" } else { "dry" })); }
        }
        for (dir, from, to) in [("gone", &wa, &wb), ("come", &wb, &wa)] {
            let mut done = vec![false; n];
            for s in 0..n { if from[s] != 2 || done[s] { continue; } let (mut v, mut j) = (vec![s], 0); done[s] = true; while j < v.len() { for x in nb8(v[j]) { if from[x] == 2 && !done[x] { done[x] = true; v.push(x); } } j += 1; }
                let kept = v.iter().filter(|&&i| to[i] == 2).count();
                if v.len() >= 8 && kept * 2 < v.len() { say("lake", format!("{dir}: {} cells round ({},{}), {kept} in the other map; in zones {:?}; ground {:.0} > {:.0} m, moved {:+.0}..{:+.0}; under water in the other as sea {}; {}", v.len(), v[0] % gw, v[0] / gw, (0..3u8).map(|z| v.iter().filter(|&&i| zone[i] == z).count()).collect::<Vec<_>>(), mean(v.iter().map(|&i| ha[i])), mean(v.iter().map(|&i| hb[i])), v.iter().map(|&i| hb[i] - ha[i]).fold(f64::MAX, f64::min), v.iter().map(|&i| hb[i] - ha[i]).fold(f64::MIN, f64::max), v.iter().filter(|&&i| to[i] == 1).count(), who(v[v.len() / 2]))); }
            }
        }
        say("coast", format!("land to sea {} (elsewhere {}), sea to land {} (elsewhere {}); land {}", (0..n).filter(|&i| ha[i] >= 0.0 && hb[i] < 0.0).count(), (0..n).filter(|&i| zone[i] == 0 && ha[i] >= 0.0 && hb[i] < 0.0).count(), (0..n).filter(|&i| ha[i] < 0.0 && hb[i] >= 0.0).count(), (0..n).filter(|&i| zone[i] == 0 && ha[i] < 0.0 && hb[i] >= 0.0).count(), ha.iter().filter(|v| **v >= 0.0).count()));
        // 7. Towns on young cones: where, how steep, how far from the vent.
        if std::env::var("V_NO_TOWNS").is_err() { for (name, ws, h, wt) in [("off", &a, &ha, &wa), ("on", &b, &hb, &wb)] {
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, &p);
            let civ = compute_civilisation(ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            let slope = |i: usize| nb8(i).iter().map(|&j| { let d = if j % gw != i % gw && j / gw != i / gw { 1.4142 } else { 1.0 }; ((h[j].max(0.0) - h[i]).abs() / (d * km * 1000.0)).atan().to_degrees() }).fold(0.0, f64::max);
            let at: Vec<(usize, u64)> = civ.settlements.iter().map(|s| (s.placement.y as usize * gw + s.placement.x as usize, u64::from(s.pop))).collect();
            say("towns", format!("{name}: {}, in water {}, people {}; slope of all p50 {:.1} p90 {:.1} most {:.1} deg", at.len(), at.iter().filter(|t| h[t.0] < 0.0 || wt[t.0] != 0).count(), at.iter().map(|t| t.1).sum::<u64>(), q(at.iter().map(|t| slope(t.0)).collect(), 0.5), q(at.iter().map(|t| slope(t.0)).collect(), 0.9), q(at.iter().map(|t| slope(t.0)).collect(), 1.0)));
            for t in &at { let on: Vec<String> = rows.iter().filter(|&&k| far(&tb[k], t.0) <= 1.0).map(|&k| format!("{:?} {:.0}yr vent {:.1} km off (t {:.2})", tb[k].kind.unwrap(), tb[k].years.unwrap(), far(&tb[k], t.0) * tb[k].r * km, far(&tb[k], t.0))).collect(); if !on.is_empty() { say("conetown", format!("{name}: ({},{}) pop {} height {:.0} m slope {:.1} deg; {}; the cell {:.0} > {:.0} m", t.0 % gw, t.0 / gw, t.1, h[t.0], slope(t.0), on.join(", "), ha[t.0], hb[t.0])); } }
        } }
        if p.world { let over: Vec<usize> = rows.iter().copied().filter(|&k| tb[k].cx - tb[k].r < 0.0 || tb[k].cx + tb[k].r > gw as f64 - 1.0).collect(); let t: Vec<f64> = (0..n).map(|i| co[i] - ci[i]).collect(); let jump = |x: usize| (0..gh).map(|y| (t[y * gw + x] - t[y * gw + (x + 1) % gw]).abs()).fold(0.0, f64::max); say("line", format!("young cones over the date line {}; greatest step of the laid height across it {:.0} m, elsewhere {:.0} m", over.len(), jump(gw - 1), (0..gw - 1).map(jump).fold(0.0, f64::max))); }
        say("ms", format!("{:?} (K9, K10, K7, K8)", ["k9 ms", "k10 ms", "k7 ms", "k8 ms"].map(|k| sb.iter().find(|x| x.0 == k).unwrap().1[0])));
        let (ia, ib) = (see(&sa, "ice in"), see(&sa, "ice out"));
        let cut: Vec<f64> = ia.iter().zip(&ib).map(|(x, y)| x - y).collect();
        say("ice", format!("off, most cut {:.0} m, on young cones {:.0} m", cut.iter().copied().fold(0.0, f64::max), (0..n).filter(|&i| zone[i] == 2).map(|i| cut[i]).fold(0.0, f64::max)));

        for at in std::env::var("V_AT").unwrap_or_default().split(';').filter(|s| !s.is_empty()) { let (x, y) = at.split_once(',').unwrap(); let i = y.parse::<usize>().unwrap() * gw + x.parse::<usize>().unwrap();
            for (name, s) in [("off", Some(&sa)), ("on", Some(&sb)), ("never", extra.as_ref().map(|e| &e.0.1)), ("true", extra.as_ref().map(|e| &e.1.1))] { if let Some(s) = s { say("at", format!("{at} {name} {}: {}; mark {:.3}, impact {:.3}", who(i), s.iter().filter(|x| x.1.len() == n && x.0 != "rain").map(|x| format!("{} {:.0}", x.0, m(&x.1)[i])).collect::<Vec<_>>().join(", "), a.volcanic_field[i], a.impact_field[i])); } } }
        // 9. The planning copy's marks: the land the cones are laid on against the land of a world that never had them, and against one whose first climate never saw them.
        if let Some(((v8, s8v), (vt, _))) = &extra {
            // What K7's own error does to the finished map: against the world whose cones are laid on the true ground.
            let top_m = (f64::from(cartalith_engine::FORCE.lock().unwrap().1) - a.sea_level) * mpu;
            say("k7error", format!("top of the world {:.0} m; planned cells within a tenth of it {}", top_m, (0..n).filter(|&i| zone[i] == 2 && ki[i] > 0.9 * top_m).count()));
            let truth = see(s8v, "k7 out");
            for (name, lo, hi) in [("planned under half the top", f64::MIN, 0.5), ("half to nine tenths", 0.5, 0.9), ("over nine tenths", 0.9, f64::MAX)] { let t = top_m; let d: Vec<f64> = (0..n).filter(|&i| zone[i] == 2 && ki[i] > lo * t && ki[i] <= hi * t).map(|i| ko[i] - truth[i]).collect(); if !d.is_empty() { say("k7error", format!("{name}: {} cells, ground off by p1 {:.0} p10 {:.0} p50 {:.0} p90 {:.0} p99 {:.0} m", d.len(), q(d.clone(), 0.01), q(d.clone(), 0.1), q(d.clone(), 0.5), q(d.clone(), 0.9), q(d, 0.99))); } }
            for (name, f, what) in [("never stamped", see(s8v, "k7 out"), "k7 out"), ("never stamped", see(s8v, "k8 in"), "k8 in"), ("laid on the true ground", m(&vt.field), "finished")] {
                let g = if what == "finished" { hb.clone() } else { see(&sb, what) };
                for z in 0..3u8 { let d: Vec<f64> = (0..n).filter(|&i| zone[i] == z && (f[i] > 0.0 || g[i] > 0.0)).map(|i| g[i] - f[i]).collect(); if d.is_empty() { continue; }
                    let i = (0..n).filter(|&i| zone[i] == z && (f[i] > 0.0 || g[i] > 0.0)).max_by(|&i, &j| (g[i] - f[i]).abs().total_cmp(&(g[j] - f[j]).abs())).unwrap();
                    say("copy", format!("{what} against {name}, {}: p1 {:.0} p10 {:.1} p50 {:.2} p90 {:.1} p99 {:.0} m, moved over 10 m {:.4}, over 100 m {:.4}; most {:+.0} m at ({},{}) {} {} > {}", Z[z as usize], q(d.clone(), 0.01), q(d.clone(), 0.1), q(d.clone(), 0.5), q(d.clone(), 0.9), q(d.clone(), 0.99), d.iter().filter(|v| v.abs() > 10.0).count() as f64 / d.len() as f64, d.iter().filter(|v| v.abs() > 100.0).count() as f64 / d.len() as f64, g[i] - f[i], i % gw, i / gw, who(i), near(&f, i), near(&g, i))); }
            }
            // By distance from the vent, on cones whose ring is land: the ground after K7 and just before K8, less that of the world without them.
            for what in ["k7 out", "k8 in"] { let (f, g) = (see(s8v, what), see(&sb, what)); for &k in rows.iter().filter(|&&k| tb[k].r > 5.0) { let e = &tb[k]; let d = disc(e, 1.6); if d.iter().filter(|c| c.1 > 1.0 && f[c.0] > 0.0).count() * 10 < 7 * d.iter().filter(|c| c.1 > 1.0).count() { continue; }
                say("ring", format!("{what} {:?} {:.0}yr ({:.0},{:.0}) r {:.0} h {:.0} m: by eighths of the radius {}", e.kind.unwrap(), e.years.unwrap(), e.cx, e.cy, e.r, e.h * mpu, (0..12).map(|b| format!("{:.0}", mean(d.iter().filter(|c| (c.1 * 8.0) as usize == b).map(|c| g[c.0] - f[c.0])))).collect::<Vec<_>>().join(" "))); } }
            let _ = v8;
        }
    }
}
