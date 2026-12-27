//! C-7 with the bare thickness (`volc.young_after_ice`): the second check's measuring code (`refactor-r1.5-c7-fix-verify-2026-12-27/tools/c7w.rs`), with these changes.
//! - Its worlds and the first check's and the builder's: 41.
//! - No `bare` world any more: the rule is the bare one. Beside what K8 laid stands what the thickness alone would make: the stamp's own profile of every late cone, summed, on the ground K8 found, led through the ceiling. So the measure
//!   of cliffs and of sea made land is the check's, against that. The profile is held against S8's land less the land of `never`, outside the summit craters, which S13 gives the stratocones anew.
//! - Where the steep places of the finished map come from, and the valleys on the cones' flanks.
//! `wire.py` puts it into cartalith-godot's library tests with looks into the stages, and takes it all out again; never part of the build.
//!
//! Each world is made three times: `off`; `on`; and `never`: the volcanoes that wait are not stamped by S8 at all, with the sea level, top, curve and crater scale of `on`; it uses none of C-7's code.
//! W_SEEDS: which worlds. W_AT="x,y;x,y": also those cells through every stage. W_TIME=<runs>: only the time of the four stages, on W_KM (km) and W_GW (cells) if given. W_GPU=1: on the card.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::{EdificeKind, PlacedEdifice};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

/// Seed, km, planet, archetype, latitudes, the strongest ice, cells across, volcanoes (0: the archetype's own).
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, bool, usize, i32);
const COLD: Option<(f64, f64)> = Some((74.0, 61.0));
const COLD_B: Option<(f64, f64)> = Some((72.0, 60.0));
const HOT: Option<(f64, f64)> = Some((12.0, 2.0));
const W: &[Row] = &[
    // This check's own.
    (9601, 350.0, false, "volcanic", COLD, false, 1024, 0), (9602, 700.0, false, "rift", None, false, 1024, 0), (9603, 1000.0, false, "archipelago", HOT, false, 1024, 0),
    (9604, 1400.0, false, "volcanic", COLD, false, 1024, 0), (9605, 500.0, false, "earth", COLD, true, 1024, 0), (9606, 2000.0, false, "volcanic", None, false, 1024, 0),
    (9607, 600.0, false, "volcanic", None, false, 512, 0), (9608, 900.0, false, "archipelago", None, false, 256, 0), (9612, 450.0, false, "archipelago", COLD, true, 1024, 0),
    (9609, 40_075.0, true, "archipelago", None, false, 1024, 0), (9610, 12_000.0, true, "volcanic", None, false, 1024, 0), (9611, 3_000.0, true, "volcanic", None, false, 256, 120),
    // The worst known ones, as the first check wrote them down.
    (9101, 400.0, false, "earth", COLD, false, 1024, 0), (9102, 800.0, false, "rift", COLD, false, 1024, 0), (9103, 800.0, false, "volcanic", HOT, false, 1024, 0), (9105, 1200.0, false, "archipelago", None, false, 1024, 0),
    (9109, 500.0, false, "archipelago", COLD, false, 1024, 0), (9301, 800.0, false, "rift", COLD, true, 1024, 0), (7106, 800.0, false, "volcanic", Some((14.0, 4.0)), false, 1024, 0),
    (7108, 1600.0, false, "earth", Some((72.0, 60.0)), true, 1024, 0), (9414, 3_000.0, true, "volcanic", None, false, 256, 120), (9419, 3_000.0, true, "volcanic", None, false, 256, 120),
    // The rest of the first check's and of the builder's.
    (9104, 600.0, false, "volcanic", None, false, 1024, 0), (9106, 1000.0, false, "earth", HOT, false, 1024, 0), (9107, 1600.0, false, "supercontinent", COLD, false, 1024, 0), (9108, 2400.0, false, "volcanic", COLD, false, 1024, 0),
    (9110, 800.0, false, "rift", None, false, 2048, 0), (9302, 1000.0, false, "earth", COLD, true, 1024, 0),
    (9201, 40_075.0, true, "volcanic", None, false, 1024, 0), (9202, 9_000.0, true, "archipelago", None, false, 1024, 0), (9203, 4_000.0, true, "volcanic", None, false, 1024, 0),
    (7101, 300.0, false, "earth", COLD_B, false, 1024, 0), (7102, 500.0, false, "rift", COLD_B, false, 1024, 0), (7103, 800.0, false, "archipelago", COLD_B, false, 1024, 0), (7104, 800.0, false, "rift", Some((58.0, 48.0)), false, 1024, 0),
    (7105, 800.0, false, "earth", None, false, 1024, 0), (7107, 1200.0, false, "rift", COLD_B, false, 1024, 0), (7113, 800.0, false, "classic", COLD_B, false, 1024, 0),
    (7201, 40_075.0, true, "earth", None, false, 1024, 0), (7205, 20_000.0, true, "volcanic", None, false, 1024, 0), (7206, 12_000.0, true, "rift", None, false, 1024, 0),
];

fn world(w: &Row) -> WorldParams {
    let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let (km, gw) = (e("W_KM").unwrap_or(w.1), e("W_GW").map_or(w.6, |v| v as usize));
    let mut p = with_call_args(params::defaults(), w.0, km, gw, reference_grid_h(gw, w.2));
    (p.world, p.use_gpu) = (w.2, std::env::var_os("W_GPU").is_some());
    if let Some((_, k, ..)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { p.world_structure.enabled = false; }
    if w.7 > 0 { p.volc.count = w.7; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    if w.5 { (p.passes.glacial_kg, p.passes.glacial_passes) = (1.0, 30); }
    cartalith_engine::resolve_peak(&mut p);
    p
}

type Seen = BTreeMap<&'static str, Vec<f32>>;
/// One world made with the switch `on` and the variant `var` (`cartalith_terrain::W_VAR`), with what the stages showed.
fn make(p: &mut WorldParams, on: bool, var: u32) -> (WorldState, Seen, f64) {
    p.volc.young_after_ice = on;
    cartalith_terrain::W_VAR.store(var, Relaxed);
    cartalith_terrain::W_SEEN.lock().unwrap().clear();
    let t = std::time::Instant::now();
    let ws = generate_terrain(p);
    let s = t.elapsed().as_secs_f64();
    cartalith_terrain::W_VAR.store(0, Relaxed);
    (ws, std::mem::take(&mut *cartalith_terrain::W_SEEN.lock().unwrap()).into_iter().collect(), s)
}
fn q(mut v: Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }

#[test]
#[ignore]
fn c7x() {
    let only = std::env::var("W_SEEDS").unwrap_or_default();
    for w in W.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())) {
        let mut p = world(w);
        let (gw, gh) = (p.gw, p.gh);
        let n = gw * gh;
        let km = p.map_width_km / gw as f64;
        let say = |k: &str, v: String| println!("W|{}|{k}|{v}", w.0);

        if let Ok(runs) = std::env::var("W_TIME") {
            let runs: usize = runs.parse().unwrap();
            let mut ms: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
            let (mut all, mut without) = (vec![], vec![]);
            let mut cones = String::new();
            for _ in 0..runs {
                without.push(make(&mut p, false, 0).2);
                let (ws, s, t) = make(&mut p, true, 0);
                all.push(t);
                for k in ["k9 ms", "k10 ms", "k7 ms", "k8 ms"] { ms.entry(k).or_default().push(f64::from(s[k][0])); }
                let t = ws.volcanoes.as_ref().unwrap();
                let mut r: Vec<f64> = s["rows"].iter().map(|&k| t[k as usize].r).collect();
                r.sort_by(|a, b| b.total_cmp(a));
                cones = format!("{} late cones, radii in cells {:.0?}", r.len(), &r[..r.len().min(6)]);
            }
            let sums: Vec<f64> = (0..runs).map(|i| ms.values().map(|v| v[i]).sum()).collect();
            say("time", format!("{gw} x {gh}, {:.0} km: {} ms; the four {:.0?} ms; whole world off {:.1?} s, on {:.1?} s; {cones}", p.map_width_km, ms.iter().map(|(k, v)| format!("{} {:.1?}", &k[..k.len() - 3], v)).collect::<Vec<_>>().join(", "), sums, without, all));
            continue;
        }

        let (a, sa, _) = make(&mut p, false, 0);
        let (b, sb, _) = make(&mut p, true, 4);
        let (Some(ta), Some(tb)) = (a.volcanoes.as_ref(), b.volcanoes.as_ref()) else { say("none", String::new()); continue };
        let rows: Vec<usize> = sb.get("rows").map_or(vec![], |v| v.iter().map(|&k| k as usize).collect());
        *cartalith_terrain::W_SKIP.lock().unwrap() = rows.iter().map(|&k| (tb[k].cx.to_bits(), tb[k].cy.to_bits())).collect();
        let (d, sd, _) = make(&mut p, false, 1);
        cartalith_terrain::W_SKIP.lock().unwrap().clear();
        let p = p;

        let mpu = p.peak_m / (1.0 - a.sea_level);
        let m = |f: &[f32]| f.iter().map(|&v| (f64::from(v) - a.sea_level) * mpu).collect::<Vec<f64>>();
        let see = |s: &Seen, k: &str| m(&s[k]);
        let (ha, hb, hd) = (m(&a.field), m(&b.field), m(&d.field));
        let kind = |e: &PlacedEdifice, k| e.kind == Some(k);
        let culled = cartalith_terrain::cinder_floor_culled(km);
        let drawn = |e: &PlacedEdifice| kind(e, EdificeKind::Strato) || kind(e, EdificeKind::Shield) || (kind(e, EdificeKind::Cinder) && !culled);
        let mut want: Vec<usize> = (0..tb.len()).filter(|&i| drawn(&tb[i]) && tb[i].years.unwrap() < 10_000.0).collect();
        want.sort_by(|&x, &y| tb[y].years.unwrap().total_cmp(&tb[x].years.unwrap()));
        let sup = tb.iter().any(|e| kind(e, EdificeKind::Supervolcano));
        let top = (f64::from(sb["world top"][0]) - a.sea_level) * mpu;
        say("world", format!("{} {:.0} km {gw}x{gh}, {km:.2} km a cell, sea {:.3}, {mpu:.0} m a unit, top {top:.0} m; stamped {}, late {} (rule by the table {}), supervolcano {sup}; sea level equal {}, marks equal {}; all finite {}, in 0..top {}", w.3, p.map_width_km, a.sea_level, ta.iter().filter(|e| drawn(e)).count(), rows.len(), want == rows || (sup && rows.iter().all(|k| want.contains(k))), a.sea_level.to_bits() == b.sea_level.to_bits() && d.sea_level.to_bits() == b.sea_level.to_bits(), a.volcanic_field == b.volcanic_field, b.field.iter().all(|v| v.is_finite()), b.field.iter().all(|&v| v >= 0.0 && v <= sb["world top"][0])));
        if rows.is_empty() { say("same", format!("{}", a.field == b.field)); continue; }

        let wrapx = |d: f64| if p.world { d - gw as f64 * (d / gw as f64).round() } else { d };
        let far = |e: &PlacedEdifice, i: usize| wrapx((i % gw) as f64 - e.cx).hypot((i / gw) as f64 - e.cy) / e.r;
        let who = |i: usize| rows.iter().filter(|&&k| far(&tb[k], i) <= 1.5).map(|&k| format!("{:?} {:.0}yr r{:.1} h{:.0} t{:.2}", tb[k].kind.unwrap(), tb[k].years.unwrap(), tb[k].r, tb[k].h * mpu, far(&tb[k], i))).collect::<Vec<_>>().join(", ");
        let zone: Vec<u8> = (0..n).map(|i| rows.iter().map(|&k| far(&tb[k], i)).fold(9.0, f64::min)).map(|t| if t <= 1.0 { 2 } else if t <= 1.5 { 1 } else { 0 }).collect();
        let nb = |i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v = Vec::with_capacity(8); for dy in -1..=1i64 { for dx in -1..=1i64 { let (xx, yy) = (if p.world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy); if (dx, dy) != (0, 0) && xx >= 0 && xx < gw as i64 && yy >= 0 && yy < gh as i64 { v.push(yy as usize * gw + xx as usize); } } } v };
        let near = |f: &[f64], i: usize| nb(i).iter().map(|&j| format!("{:.0}", f[j])).collect::<Vec<_>>().join(" ");
        // The connected groups of the cells `is`, neighbours joined where `same` says so; greatest first.
        let groups = |is: &dyn Fn(usize) -> bool, same: &dyn Fn(usize, usize) -> bool| { let mut done = vec![false; n]; let mut g: Vec<Vec<usize>> = vec![]; for s in 0..n { if done[s] || !is(s) { continue; } let (mut v, mut j) = (vec![s], 0); done[s] = true; while j < v.len() { for x in nb(v[j]) { if !done[x] && is(x) && same(v[j], x) { done[x] = true; v.push(x); } } j += 1; } g.push(v); } g.sort_by_key(|v| std::cmp::Reverse(v.len())); g };
        let km2 = km * km;

        // 1. Summits: the highest cell within a third of the radius, planned (S13's land), as the cone alone on its own ground (`never` + the row's height), laid and finished.
        let (plan, laid, under) = (see(&sb, "k7 in"), see(&sb, "k8 out"), see(&sb, "k8 in"));
        for &k in &rows {
            let e = &tb[k];
            let r = (e.r + 1.0) as i64;
            let mut inner = vec![]; let mut ring = vec![];
            for y in (e.cy as i64 - 2 * r).max(0)..=(e.cy as i64 + 2 * r).min(gh as i64 - 1) { for at in e.cx as i64 - 2 * r..=e.cx as i64 + 2 * r { let x = if p.world { at.rem_euclid(gw as i64) } else if at >= 0 && at < gw as i64 { at } else { continue }; let i = y as usize * gw + x as usize; let t = far(e, i); if t <= 1.0 / 3.0 { inner.push(i); } else if t > 1.0 && t <= 1.25 { ring.push(i); } } }
            if inner.is_empty() { say("summit", format!("{:?} ({:.0},{:.0}) off the map", e.kind.unwrap(), e.cx, e.cy)); continue; }
            let hi = |f: &[f64]| inner.iter().map(|&i| f[i]).fold(f64::MIN, f64::max);
            let foot = |f: &[f64]| q(ring.iter().map(|&i| f[i]).collect(), 0.5);
            let one = inner.iter().filter(|&&i| (hb[i] - 1.0).abs() < 0.5).count();
            say("summit", format!("{:?} {:.0}yr ({:.0},{:.0}) r {:.1} = {:.0} km h {:.0} | planned {:.0} today {:.0} laid {:.0} finished {:.0} | ratio {:.2} | bare ground there {:.0}, finished foot {:.0} | cells at 1 m {one} of {}", e.kind.unwrap(), e.years.unwrap(), e.cx, e.cy, e.r, e.r * km, e.h * mpu, hi(&plan), hi(&ha), hi(&laid), hi(&hb), hi(&hb) / hi(&plan), hi(&hd), foot(&hb), inner.len()));
        }

        // 2. Plates: cells at one metre on cones and by them, and any level patch of one height, on land.
        for (name, h, f) in [("off", &ha, &a.field), ("on", &hb, &b.field)] {
            let at1 = groups(&|i| zone[i] == 2 && (h[i] - 1.0).abs() < 0.5, &|_, _| true);
            let flat = groups(&|i| zone[i] == 2 && h[i] > 2.0, &|i, j| f[i] == f[j]);
            let g = flat.first();
            say("plate", format!("{name}: at 1 m on cones {} cells ({:.1} km2), largest {} cells ({:.1} km2); level patch elsewhere on cones: largest {} cells ({:.1} km2) at {:.0} m by ({},{})", at1.iter().map(Vec::len).sum::<usize>(), at1.iter().map(Vec::len).sum::<usize>() as f64 * km2, at1.first().map_or(0, Vec::len), at1.first().map_or(0, Vec::len) as f64 * km2, g.map_or(0, Vec::len), g.map_or(0, Vec::len) as f64 * km2, g.map_or(f64::NAN, |v| h[v[0]]), g.map_or(0, |v| v[0] % gw), g.map_or(0, |v| v[0] / gw)));
        }

        // 3. K7's ground against the world whose late cones were never stamped; and what the past made of either.
        for (what, x, y) in [("k7 ground", see(&sb, "k7 out"), see(&sd, "k7 in")), ("ground before the late stamp", see(&sb, "k8 in"), see(&sd, "k8 in"))] {
            for z in 0..3u8 {
                let v: Vec<f64> = (0..n).filter(|&i| zone[i] == z).map(|i| (x[i] - y[i]).abs()).collect();
                let i = (0..n).filter(|&i| zone[i] == z).max_by(|&i, &j| (x[i] - y[i]).abs().total_cmp(&(x[j] - y[j]).abs()));
                if let Some(i) = i { say("ground", format!("{what}, {}: off by p50 {:.2} p99 {:.2}, most {:.1} m at ({},{}): {:.0} for {:.0}; cells over 1 m {}, over 100 m {} of {}", ["elsewhere", "beside", "on cones"][z as usize], q(v.clone(), 0.5), q(v.clone(), 0.99), (x[i] - y[i]).abs(), i % gw, i / gw, x[i], y[i], v.iter().filter(|d| **d > 1.0).count(), v.iter().filter(|d| **d > 100.0).count(), v.len())); }
            }
        }

        // 4. The laying: cells lowered, cells touched off every disc, the step at the foot, new walls and pits the filling makes, land and level ground it makes.
        let lo = (0..n).filter(|&i| sb["k8 out"][i] < sb["k8 in"][i]).count();
        let outside = (0..n).filter(|&i| zone[i] != 2 && sb["k8 out"][i] != sb["k8 in"][i]).count();
        // What the late cones' thickness alone makes of the ground.
        let top_u = f64::from(sb["world top"][0]);
        let add = |i: usize| f64::from(sb["thick"][i]);
        let rims = (0..n).filter(|&i| zone[i] == 2 && rows.iter().all(|&k| !(0.0..0.3).contains(&far(&tb[k], i))));
        let apart = rims.map(|i| (add(i) - (f64::from(sb["s8 out"][i]) - f64::from(sd["s8 out"][i])).max(0.0)).abs() * mpu).fold(0.0, f64::max);
        let bare: Vec<f64> = m(&(0..n).map(|i| { let g = f64::from(sb["k8 in"][i]); if zone[i] == 2 { g.max(cartalith_terrain::orogen::soft_ceiling_to(cartalith_terrain::orogen::soft_ceiling_undone(g, top_u) + add(i), top_u)) as f32 } else { g as f32 } }).collect::<Vec<f32>>());
        let off_by = (0..n).max_by(|&i, &j| (laid[i] - bare[i]).abs().total_cmp(&(laid[j] - bare[j]).abs())).unwrap();
        say("rule", format!("laid against the thickness worked out apart: off by {:.2} m at most, at ({},{}); cells over 1 m {}; that thickness against S8's own stamps, outside the craters: {apart:.0} m apart at most", (laid[off_by] - bare[off_by]).abs(), off_by % gw, off_by / gw, (0..n).filter(|&i| (laid[i] - bare[i]).abs() > 1.0).count()));
        // A cliff the laying makes: between two neighbours the step grows by more than the thickness differs (in raw height, where the ceiling only ever draws them together).
        let grew = |i: usize, j: usize| (laid[i] - laid[j]).abs() - (under[i] - under[j]).abs() - (add(i).max(0.0) * f64::from(u8::from(zone[i] == 2)) - add(j).max(0.0) * f64::from(u8::from(zone[j] == 2))).abs() * mpu;
        let g1 = (0..n).filter(|&i| zone[i] == 2).flat_map(|i| nb(i).into_iter().map(move |j| (i, j))).map(|(i, j)| (grew(i, j), i)).fold((f64::MIN, 0, 0), |w, v| (w.0.max(v.0), if v.0 > w.0 { v.1 } else { w.1 }, w.2 + usize::from(v.0 > 1.0)));
        say("cliff", format!("a step grew by at most {:.2} m more than the thickness differs, at ({},{}); pairs over 1 m {}", g1.0, g1.1 % gw, g1.1 / gw, g1.2));
        let rim: Vec<(f64, usize)> = (0..n).filter(|&i| zone[i] == 2 && nb(i).iter().any(|&j| zone[j] != 2)).map(|i| (laid[i] - under[i], i)).collect();
        let r1 = rim.iter().max_by(|x, y| x.0.total_cmp(&y.0));
        say("laying", format!("cells lowered {lo}, touched off the discs {outside}; thickness on the outermost ring p50 {:.0} p99 {:.0}, most {:.0} m at {:?}, bare there {:.0}", q(rim.iter().map(|v| v.0).collect(), 0.5), q(rim.iter().map(|v| v.0).collect(), 0.99), r1.map_or(0.0, |v| v.0), r1.map(|v| (v.1 % gw, v.1 / gw)), r1.map_or(0.0, |v| bare[v.1] - under[v.1])));
        let fill = |i: usize| laid[i] - bare[i];
        let step = |f: &[f64], i: usize| nb(i).iter().map(|&j| (f[j] - f[i]).abs()).fold(0.0, f64::max);
        let pit = |f: &[f64], i: usize| nb(i).iter().map(|&j| f[j]).fold(f64::MAX, f64::min) - f[i];
        let on: Vec<usize> = (0..n).filter(|&i| zone[i] == 2).collect();
        let filled: Vec<usize> = on.iter().copied().filter(|&i| fill(i) > 1.0).collect();
        say("fill", format!("cells of cones {}, filled over 1 m {}, over 100 m {}, over 1000 m {}, most {:.0} m", on.len(), filled.len(), filled.iter().filter(|&&i| fill(i) > 100.0).count(), filled.iter().filter(|&&i| fill(i) > 1000.0).count(), filled.iter().map(|&i| fill(i)).fold(0.0, f64::max)));
        // A wall of the filling's own: a step over 200 m where neither the ground nor the bare cone on it has half of that.
        let walls: Vec<usize> = on.iter().copied().filter(|&i| { let s = step(&laid, i); s > 200.0 && s > 2.0 * step(&bare, i).max(step(&under, i)) }).collect();
        let pits: Vec<usize> = on.iter().copied().filter(|&i| pit(&laid, i) > 50.0 && pit(&bare, i) < 10.0).collect();
        let w1 = walls.iter().copied().max_by(|&i, &j| step(&laid, i).total_cmp(&step(&laid, j)));
        say("walls", format!("new steps over 200 m the filling makes {}, worst {}; new pits over 50 m {}; steps over 1000 m on cones: today {}, on {}", walls.len(), w1.map_or("-".into(), |i| format!("{:.0} m (ground {:.0}, bare {:.0}) at ({},{}) height {:.0}", step(&laid, i), step(&under, i), step(&bare, i), i % gw, i / gw, laid[i])), pits.len(), on.iter().filter(|&&i| step(&ha, i) > 1000.0).count(), on.iter().filter(|&&i| step(&hb, i) > 1000.0).count()));
        // Fronts: where the filling stops dead on ground that hardly steps itself (under a quarter of it): a valley just wider than the disc, or a mouth that opens. Between two
        // neighbours, over 200 m, `i` the filled one; `land`: it stands over the sea.
        let front = |i: usize| nb(i).into_iter().filter(|&j| { let d = fill(i) - fill(j); d > 200.0 && (under[i] - under[j]).abs() < 0.25 * d && (laid[i] - laid[j]).abs() > 2.0 * (bare[i] - bare[j]).abs() }).map(|j| (laid[i] - laid[j], j)).max_by(|x, y| x.0.total_cmp(&y.0));
        let fr: Vec<Option<(f64, usize)>> = (0..n).map(|i| if zone[i] == 2 { front(i) } else { None }).collect();
        for (name, land) in [("all", false), ("on land", true)] {
            let is = |i: usize| fr[i].is_some() && (!land || laid[i] > 0.0);
            let g = groups(&is, &|_, _| true);
            let mut v: Vec<(f64, usize, usize)> = (0..n).filter(|&i| is(i)).map(|i| (fr[i].unwrap().0, i, fr[i].unwrap().1)).collect();
            v.sort_by(|x, y| y.0.total_cmp(&x.0));
            say("front", format!("{name}: {} cells, over 500 m {}, over 1000 m {}; longest {} cells = {:.0} km; the same pairs today step p50 {:.0}, on p50 {:.0} m", v.len(), v.iter().filter(|x| x.0 > 500.0).count(), v.iter().filter(|x| x.0 > 1000.0).count(), g.first().map_or(0, Vec::len), g.first().map_or(0, Vec::len) as f64 * km, q(v.iter().map(|x| (ha[x.1] - ha[x.2]).abs()).collect(), 0.5), q(v.iter().map(|x| (hb[x.1] - hb[x.2]).abs()).collect(), 0.5)));
            if land { for x in v.iter().take(4) { say("frontcell", format!("({},{}) over ({},{}): ground {:.0} / {:.0}, bare {:.0} / {:.0}, laid {:.0} / {:.0}, finished {:.0} / {:.0}, today {:.0} / {:.0}; {:.0} degrees; {}", x.1 % gw, x.1 / gw, x.2 % gw, x.2 / gw, under[x.1], under[x.2], bare[x.1], bare[x.2], laid[x.1], laid[x.2], hb[x.1], hb[x.2], ha[x.1], ha[x.2], (x.0 / (km * 1000.0)).atan().to_degrees(), who(x.1))); }
                if let Some(g) = g.first() { let (xs, ys) = (g.iter().map(|i| i % gw), g.iter().map(|i| i / gw)); let set: std::collections::HashSet<(i64, i64)> = g.iter().map(|&i| ((i % gw) as i64, (i / gw) as i64)).collect();
                    let run = [(1, 0), (0, 1), (1, 1), (1, -1)].map(|(dx, dy)| set.iter().map(|&(x, y)| (0..).take_while(|k| set.contains(&(x + k * dx, y + k * dy))).count()).max().unwrap());
                    say("frontline", format!("straight runs in it, cells: along a row {}, a column {}, the two diagonals {} and {}; it spans x {}..{} y {}..{}: {}", run[0], run[1], run[2], run[3], xs.clone().min().unwrap(), xs.max().unwrap(), ys.clone().min().unwrap(), ys.max().unwrap(), who(g[g.len() / 2]))); } }
        }
        // New walls against today's finished map, on land: steps over 500 m where today none over half of it stood.
        // Whether the ground before the cone had it already, or the cone as it was planned has it (its own flank), or neither.
        { let h = &hb; let v: Vec<usize> = on.iter().copied().filter(|&i| h[i] > 0.0 && step(h, i) > 500.0 && step(&ha, i) < 0.5 * step(h, i)).collect();
          let ground = |i: usize| step(&under, i) >= 0.5 * step(h, i);
          let own = |i: usize| nb(i).iter().map(|&j| (add(i) - add(j)).abs() * mpu).fold(0.0, f64::max) >= 0.5 * step(h, i);
          let other: Vec<usize> = v.iter().copied().filter(|&i| !ground(i) && !own(i)).collect();
          say("newwalls", format!("on: finished land on cones with a step over 500 m, twice today's or more: {} of {}; in the ground before the cone {}, else the cone's own flank {}, else {}", v.len(), on.iter().filter(|&&i| h[i] > 0.0).count(), v.iter().filter(|&&i| ground(i)).count(), v.iter().filter(|&&i| !ground(i) && own(i)).count(), other.len()));
          let mut w = v; w.sort_by(|&i, &j| step(h, j).total_cmp(&step(h, i)));
          for i in w.into_iter().take(3) { say("wall", format!("({},{}): step {:.0} m, today {:.0}, ground {:.0}, laid {:.0}; {}", i % gw, i / gw, step(h, i), step(&ha, i), step(&under, i), step(&laid, i), who(i))); } }
        // Valleys on the flanks: how far a cell lies under the lower of the highest ground within three cells on either side, the deepest of four directions.
        let notch = |f: &[f64], i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let at = |x: i64, y: i64| { let x = if p.world { x.rem_euclid(gw as i64) } else if x < 0 || x >= gw as i64 { return f64::MIN } else { x }; if y < 0 || y >= gh as i64 { f64::MIN } else { f[y as usize * gw + x as usize] } };
            [(1, 0), (0, 1), (1, 1), (1, -1)].iter().map(|&(dx, dy)| (1..=3).map(|k| at(x + k * dx, y + k * dy)).fold(f64::MIN, f64::max).min((1..=3).map(|k| at(x - k * dx, y - k * dy)).fold(f64::MIN, f64::max)) - f[i]).fold(f64::MIN, f64::max) };
        let deep = |f: &[f64], by: f64| on.iter().filter(|&&i| f[i] > 0.0 && notch(f, i) > by).count();
        say("notch", format!("land on cones in a valley over 200 m deep: today {}, on {}; over 500 m: today {}, on {}; over 1000 m: today {}, on {}; ground under them over 500 m {}", deep(&ha, 200.0), deep(&hb, 200.0), deep(&ha, 500.0), deep(&hb, 500.0), deep(&ha, 1000.0), deep(&hb, 1000.0), deep(&under, 500.0)));
        // Terraces: land cells of cones all but level (under 1 % to every neighbour) well over the sea, finished.
        let level = |f: &[f64]| on.iter().filter(|&&i| f[i] > 50.0 && step(f, i) < 10.0 * km).count();
        say("terrace", format!("land over 50 m on cones: today {}, on {}; of it all but level: today {}, on {}", on.iter().filter(|&&i| ha[i] > 50.0).count(), on.iter().filter(|&&i| hb[i] > 50.0).count(), level(&ha), level(&hb)));
        // Bays and sounds: sea before the late stamp, still sea under the bare cone, land by the filling alone.
        let bays = groups(&|i| under[i] <= 0.0 && bare[i] <= 0.0 && laid[i] > 0.0, &|_, _| true);
        let was: usize = bays.iter().flatten().filter(|&&i| ha[i] <= 0.0).count();
        say("bays", format!("sea that only the filling makes land {} cells ({:.0} km2), largest {} cells ({:.0} km2) at {:?}; sea in today's map {was}", bays.iter().map(Vec::len).sum::<usize>(), bays.iter().map(Vec::len).sum::<usize>() as f64 * km2, bays.first().map_or(0, Vec::len), bays.first().map_or(0, Vec::len) as f64 * km2, bays.first().map(|v| (v[0] % gw, v[0] / gw))));
        say("coast", format!("finished land {} > {}; land to sea {} (off cones {}), sea to land {} (off cones {})", ha.iter().filter(|v| **v > 0.0).count(), hb.iter().filter(|v| **v > 0.0).count(), (0..n).filter(|&i| ha[i] > 0.0 && hb[i] <= 0.0).count(), (0..n).filter(|&i| zone[i] != 2 && ha[i] > 0.0 && hb[i] <= 0.0).count(), (0..n).filter(|&i| ha[i] <= 0.0 && hb[i] > 0.0).count(), (0..n).filter(|&i| zone[i] != 2 && ha[i] <= 0.0 && hb[i] > 0.0).count()));

        // 5. Water.
        let lakes = |ws: &WorldState| render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification.to_vec();
        let (wa, wb) = (lakes(&a), lakes(&b));
        for (name, ws, h, wt) in [("off", &a, &ha, &wa), ("on", &b, &hb, &wb)] {
            let Some(ch) = ws.channels.as_ref() else { continue };
            // Dry: following the receivers from a river cell ends on land that is no lake and not the map's edge.
            let mut ends = vec![0u8; n]; // 1 wet, 2 dry
            for s in (0..n).filter(|&s| ch.chan[s] != 0) { let mut path = vec![]; let mut i = s; let v = loop { if ends[i] != 0 { break ends[i]; } if h[i] <= 0.0 || wt[i] != 0 { break 1; } path.push(i); if path.len() > n { break 2; } let r = ch.recv[i]; if r < 0 { let (x, y) = (i % gw, i / gw); break if y == 0 || y == gh - 1 || (!p.world && (x == 0 || x == gw - 1)) { 1 } else { 2 }; } i = r as usize; }; for i in path { ends[i] = v; } }
            let up: Vec<(f64, usize)> = (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && h[i] > 0.0).map(|i| (h[ch.recv[i] as usize] - h[i], i)).filter(|v| v.0 > 50.0).collect();
            say("rivers", format!("{name}: cells {}, dry {}, climbing over 50 m {}: in a lake {}, on cones {}, on cones and no lake {}; most {:.0} m; lake cells {}", ch.chan.iter().filter(|&&c| c != 0).count(), (0..n).filter(|&i| ch.chan[i] != 0 && ends[i] == 2).count(), up.len(), up.iter().filter(|v| wt[v.1] == 2).count(), up.iter().filter(|v| zone[v.1] == 2).count(), up.iter().filter(|v| zone[v.1] == 2 && wt[v.1] != 2).count(), up.iter().map(|v| v.0).fold(0.0, f64::max), wt.iter().filter(|&&c| c == 2).count()));
            for v in up.iter().filter(|v| zone[v.1] == 2 || wt[v.1] != 2).take(16) { say("climb", format!("{name}: {:.0} m at ({},{}) height {:.0}, lake {}, zone {}; {}", v.0, v.1 % gw, v.1 / gw, h[v.1], wt[v.1] == 2, zone[v.1], who(v.1))); }
        }
        for (dir, from, to) in [("lost", &wa, &wb), ("new", &wb, &wa)] { for g in groups(&|i| from[i] == 2, &|_, _| true).iter().filter(|g| g.len() >= 4) {
            let kept = g.iter().filter(|&&i| to[i] == 2).count(); if kept * 2 >= g.len() { continue; }
            say("lake", format!("{dir}: {} cells at ({},{}), kept {kept}; on cones {}; height off {:.0}, on {:.0}; late stamp laid {:.0} m on them (middle); dry land in the other map {}", g.len(), g[0] % gw, g[0] / gw, g.iter().filter(|&&i| zone[i] == 2).count(), q(g.iter().map(|&i| ha[i]).collect(), 0.5), q(g.iter().map(|&i| hb[i]).collect(), 0.5), q(g.iter().map(|&i| laid[i] - under[i]).collect(), 0.5), g.iter().filter(|&&i| to[i] == 0).count()));
        } }

        // 6. Towns.
        for (name, ws, h, wt) in [("off", &a, &ha, &wa), ("on", &b, &hb, &wb)] {
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, &p);
            let civ = compute_civilisation(ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            let at: Vec<(usize, u64)> = civ.settlements.iter().map(|s| (s.placement.y as usize * gw + s.placement.x as usize, u64::from(s.pop))).collect();
            let vent = |i: usize| rows.iter().map(|&k| far(&tb[k], i) * tb[k].r * km).fold(f64::MAX, f64::min);
            say("towns", format!("{name}: {}, people {}, in water {}, on late cones {}, within 9 km of a late vent {}", at.len(), at.iter().map(|t| t.1).sum::<u64>(), at.iter().filter(|t| h[t.0] <= 0.0 || wt[t.0] != 0).count(), at.iter().filter(|t| zone[t.0] == 2).count(), at.iter().filter(|t| vent(t.0) < 9.0).count()));
            for t in at.iter().filter(|t| zone[t.0] == 2 || vent(t.0) < 9.0) { say("conetown", format!("{name}: ({},{}) people {} at {:.0} m, vent {:.1} km off, step to a neighbour {:.0} m in {km:.2} km; {}", t.0 % gw, t.0 / gw, t.1, h[t.0], vent(t.0), step(h, t.0), who(t.0))); }
        }

        // 7. The date line: the greatest step of what was laid across it and between other columns.
        if p.world { let jump = |x: usize| (0..gh).map(|y| ((laid[y * gw + x] - under[y * gw + x]) - (laid[y * gw + (x + 1) % gw] - under[y * gw + (x + 1) % gw])).abs()).fold(0.0, f64::max); say("line", format!("late cones over it {}; greatest step of the laid thickness across it {:.0} m, between other columns {:.0} m", rows.iter().filter(|&&k| tb[k].cx - tb[k].r < 0.0 || tb[k].cx + tb[k].r > gw as f64 - 1.0).count(), jump(gw - 1), (0..gw - 1).map(jump).fold(0.0, f64::max))); }

        // 8. The largest changes, traced through the stages.
        let mut at: Vec<(String, usize)> = vec![];
        for z in 0..3u8 { for (land, up) in [(true, 1.0), (true, -1.0), (false, 1.0), (false, -1.0)] {
            let Some(i) = (0..n).filter(|&i| zone[i] == z && (ha[i] > 0.0 || hb[i] > 0.0) == land).max_by(|&i, &j| (up * (hb[i] - ha[i])).total_cmp(&(up * (hb[j] - ha[j])))) else { continue };
            if (hb[i] - ha[i]) * up > 50.0 { at.push((format!("{} {}", ["elsewhere", "beside", "on cones"][z as usize], if land { "land" } else { "sea floor" }), i)); }
        } }
        for s in std::env::var("W_AT").unwrap_or_default().split(';').filter(|s| !s.is_empty()) { let (x, y) = s.split_once(',').unwrap(); at.push(("asked".into(), y.parse::<usize>().unwrap() * gw + x.parse::<usize>().unwrap())); }
        const STAGES: [&str; 12] = ["s8 in", "s8 out", "remap in", "remap out", "k7 in", "k7 out", "ice in", "ice out", "k8 in", "k8 out", "hold in", "hold out"];
        for (name, i) in at {
            say("largest", format!("{name}: {:+.0} m at ({},{}), {:.0} > {:.0} (never {:.0}); neighbours {} > {}; {}", hb[i] - ha[i], i % gw, i / gw, ha[i], hb[i], hd[i], near(&ha, i), near(&hb, i), who(i)));
            for (t, s) in [("off", &sa), ("on", &sb), ("never", &sd)] { say("trace", format!("({},{}) {t}: {}", i % gw, i / gw, STAGES.iter().map(|k| format!("{k} {:.0}", (f64::from(s[k][i]) - a.sea_level) * mpu)).collect::<Vec<_>>().join(", "))); }
            let old: Vec<String> = tb.iter().enumerate().filter(|(k, e)| !rows.contains(k) && drawn(e) && far(e, i) <= 1.0).map(|(_, e)| format!("{:?} {:.0}yr r{:.1} h{:.0} t{:.2} caldera {}", e.kind.unwrap(), e.years.unwrap(), e.r, e.h * mpu, far(e, i), e.crater.is_none() && kind(e, EdificeKind::Strato))).collect();
            if !old.is_empty() { say("older", format!("({},{}): {}", i % gw, i / gw, old.join(", "))); }
        }
    }
}
