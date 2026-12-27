//! The third independent check of C-7 (`volc.young_after_ice`, commit d71db464f, the bare thickness): the second check's `c7w.rs`, with these changes.
//! `wire.py` puts it into cartalith-godot's library tests with looks into the stages, and takes it all out again; never part of the build.
//!
//! Each world is made three times: `off`; `on`; and `never`: the volcanoes that wait are not stamped by S8 at all, with the scalars of `on`, so it uses none of C-7's code.
//! `bare` is no world any more but heights worked out here: the late cones' thickness on the ground K8 found, under the world's top. The same harness is also built on the REFUSED rule (`wire.py --refused`), to show that the cliff measures can see a cliff.
//! New: `cliff` (told from steps alone), `spike`, `foot`, `notch`, `through` (rivers that run over a cone), `trough`, the climbing rivers with the ground under them and in `never` too.
//! W_SEEDS, W_AT, W_TIME, W_KM, W_GW, W_GPU as before.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::{EdificeKind, PlacedEdifice};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

/// Seed, km, planet, archetype, latitudes, the strongest ice, cells across, volcanoes (0: the archetype's own).
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, bool, usize, i32);
const COLD: Option<(f64, f64)> = Some((74.0, 61.0));
const HOT: Option<(f64, f64)> = Some((12.0, 2.0));
const W: &[Row] = &[
    // This check's own.
    (9601, 350.0, false, "volcanic", COLD, false, 1024, 0), (9602, 700.0, false, "rift", None, false, 1024, 0), (9603, 1000.0, false, "archipelago", HOT, false, 1024, 0),
    (9604, 1400.0, false, "volcanic", COLD, false, 1024, 0), (9605, 500.0, false, "earth", COLD, true, 1024, 0), (9606, 2000.0, false, "volcanic", None, false, 1024, 0),
    (9607, 600.0, false, "volcanic", None, false, 512, 0), (9608, 900.0, false, "archipelago", None, false, 256, 0), (9612, 450.0, false, "archipelago", COLD, true, 1024, 0),
    (9609, 40_075.0, true, "archipelago", None, false, 1024, 0), (9610, 12_000.0, true, "volcanic", None, false, 1024, 0), (9611, 3_000.0, true, "volcanic", None, false, 256, 120),
    // Seeds no check and no build has used.
    (9701, 250.0, false, "volcanic", COLD, true, 1024, 0), (9702, 1200.0, false, "earth", None, false, 1024, 0), (9703, 600.0, false, "rift", COLD, true, 1024, 0), (9704, 700.0, false, "archipelago", Some((66.0, 52.0)), false, 1024, 0),
    (9705, 6_000.0, true, "volcanic", None, false, 1024, 0), (9706, 900.0, false, "supercontinent", COLD, false, 512, 90),
    // The builder's two with more climbing rivers.
    (9104, 600.0, false, "volcanic", None, false, 1024, 0), (7113, 800.0, false, "classic", Some((72.0, 60.0)), false, 1024, 0),
    // The worst known ones, as the first check wrote them down.
    (9101, 400.0, false, "earth", COLD, false, 1024, 0), (9102, 800.0, false, "rift", COLD, false, 1024, 0), (9103, 800.0, false, "volcanic", HOT, false, 1024, 0), (9105, 1200.0, false, "archipelago", None, false, 1024, 0),
    (9109, 500.0, false, "archipelago", COLD, false, 1024, 0), (9301, 800.0, false, "rift", COLD, true, 1024, 0), (7106, 800.0, false, "volcanic", Some((14.0, 4.0)), false, 1024, 0),
    (7108, 1600.0, false, "earth", Some((72.0, 60.0)), true, 1024, 0), (9414, 3_000.0, true, "volcanic", None, false, 256, 120), (9419, 3_000.0, true, "volcanic", None, false, 256, 120),
];

fn world(w: &Row) -> WorldParams {
    let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let (km, gw) = (e("W_KM").unwrap_or(w.1), e("W_GW").map_or(w.6, |v| v as usize));
    let mut p = with_call_args(params::defaults(), w.0, km, gw, reference_grid_h(gw, w.2));
    (p.world, p.use_gpu) = (w.2, std::env::var_os("W_GPU").is_some());
    if let Some(a) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        let k = a.1;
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
fn c7y() {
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
                for k in ["k9 ms", "k10 ms", "k7 ms", "k8 ms", "a copy ms", "b take off ms", "c top ms", "d marks ms", "e level ms", "f calderas ms", "g collapse ms", "h lift ms"] { ms.entry(k).or_default().push(f64::from(s[k][0])); }
                let t = ws.volcanoes.as_ref().unwrap();
                let mut r: Vec<f64> = s["rows"].iter().map(|&k| t[k as usize].r).collect();
                r.sort_by(|a, b| b.total_cmp(a));
                cones = format!("{} late cones, radii in cells {:.0?}", r.len(), &r[..r.len().min(6)]);
            }
            let sums: Vec<f64> = (0..runs).map(|i| ms.iter().filter(|(k, _)| k.starts_with('k')).map(|(_, v)| v[i]).sum()).collect();
            say("time", format!("{gw} x {gh}, {:.0} km: {} ms; the four {:.0?} ms; whole world off {:.1?} s, on {:.1?} s; {cones}", p.map_width_km, ms.iter().map(|(k, v)| format!("{} {:.1?}", &k[..k.len() - 3], v)).collect::<Vec<_>>().join(", "), sums, without, all));
            continue;
        }

        // W_REPLAY: the thickness laid at once on K7's ground, nothing worn: how much lower than the planned land does a cone then end, in and outside the crater S13 gives a stratocone.
        if std::env::var_os("W_REPLAY").is_some() {
            let (ws, s, _) = make(&mut p, true, 4);
            let (Some(t), Some(rows)) = (ws.volcanoes.as_ref(), s.get("rows")) else { continue };
            let (mpu, top) = (p.peak_m / (1.0 - ws.sea_level), f64::from(s["world top"][0]));
            let wrapx = |d: f64| if p.world { d - gw as f64 * (d / gw as f64).round() } else { d };
            let far = |e: &PlacedEdifice, i: usize| wrapx((i % gw) as f64 - e.cx).hypot((i / gw) as f64 - e.cy) / e.r;
            for inner in [true, false] {
                let (mut w, mut c) = ((0.0f64, 0usize), [0usize; 3]);
                for i in 0..n {
                    let add = f64::from(s["thick"][i]);
                    if add <= 0.0 || rows.iter().any(|&k| { let e = &t[k as usize]; e.kind == Some(EdificeKind::Strato) && far(e, i) < 0.3 }) != inner { continue; }
                    let g = f64::from(s["k7 out"][i]);
                    let again = cartalith_terrain::orogen::soft_ceiling_to(cartalith_terrain::orogen::soft_ceiling_undone(g, top) + add, top);
                    let short = (f64::from(s["k7 in"][i]) - again) * mpu;
                    c[0] += 1; c[1] += usize::from(short > 100.0); c[2] += usize::from(short > 500.0);
                    if short > w.0 { w = (short, i); }
                }
                let i = w.1; let h = |v: f32| (f64::from(v) - ws.sea_level) * mpu;
                say("replay", format!("{}: of {} cells lower than planned by over 100 m {}, over 500 m {}; most {:.0} m at ({},{}), planned {:.0}, S8 and the levelling left {:.0}, S13 {:.0}, K7's ground {:.0}, thickness {:.0}; {}", if inner { "in a stratocone's crater (under 0.3 of the radius)" } else { "elsewhere on the cones" }, c[0], c[1], c[2], w.0, i % gw, i / gw, h(s["k7 in"][i]), h(s["remap out"][i]), h(s["k7 in"][i]), h(s["k7 out"][i]), f64::from(s["thick"][i]) * mpu, rows.iter().filter(|&&k| far(&t[k as usize], i) <= 1.0).map(|&k| { let e = &t[k as usize]; format!("{:?} {:.0}yr r{:.1} t{:.2}", e.kind.unwrap(), e.years.unwrap(), e.r, far(e, i)) }).collect::<Vec<_>>().join(", ")));
            }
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
        // What the late cones' thickness alone makes of the ground K8 found; the thickness is held against S8's own stamps (off less never), outside the craters S13 gives the stratocones anew.
        let top_u = f64::from(sb["world top"][0]);
        let add = |i: usize| f64::from(sb["thick"][i]);
        let bare: Vec<f64> = m(&(0..n).map(|i| { let g = f64::from(sb["k8 in"][i]); if zone[i] == 2 { g.max(cartalith_terrain::orogen::soft_ceiling_to(cartalith_terrain::orogen::soft_ceiling_undone(g, top_u) + add(i), top_u)) as f32 } else { g as f32 } }).collect::<Vec<f32>>());
        let stamp = |i: usize| f64::from(sb["s8 out"][i]) - f64::from(sd["s8 out"][i]);
        let apart = (0..n).filter(|&i| zone[i] == 2 && rows.iter().all(|&k| !(0.0..0.3).contains(&far(&tb[k], i)))).map(|i| ((add(i) - stamp(i)).abs() * mpu, i)).fold((0.0, 0), |w, v| if v.0 > w.0 { v } else { w });
        let offby = (0..n).map(|i| ((laid[i] - bare[i]).abs(), i)).fold((0.0, 0), |w, v| if v.0 > w.0 { v } else { w });
        say("rule", format!("laid is off the bare thickness by {:.2} m at most at ({},{}); that thickness is off S8's own stamps, outside the craters, by {:.0} m at most at ({},{})", offby.0, offby.1 % gw, offby.1 / gw, apart.0, apart.1 % gw, apart.1 / gw));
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
        { let h = &hb; let v: Vec<usize> = on.iter().copied().filter(|&i| h[i] > 0.0 && step(h, i) > 500.0 && step(&ha, i) < 0.5 * step(h, i)).collect(); say("newwalls", format!("on: finished land on cones with a step over 500 m, twice today's or more: {} of {}", v.len(), on.iter().filter(|&&i| h[i] > 0.0).count())); }
        // Cliffs told without any reference map: between two neighbours, one on a cone, the laid step is over 200 m, and over 100 m more than the ground's step and the thickness's step together (the top only ever draws two heights together).
        let lay = |i: usize| if zone[i] == 2 { add(i).max(0.0) * mpu } else { 0.0 };
        let cliff = |i: usize| nb(i).into_iter().map(|j| ((laid[i] - laid[j]).abs() - (under[i] - under[j]).abs() - (lay(i) - lay(j)).abs(), j)).filter(|v| v.0 > 100.0 && laid[i] > laid[v.1] + 200.0).max_by(|x, y| x.0.total_cmp(&y.0));
        let cl: Vec<Option<(f64, usize)>> = (0..n).map(|i| if zone[i] == 2 { cliff(i) } else { None }).collect();
        let g = groups(&|i| cl[i].is_some() && laid[i] > 0.0, &|_, _| true);
        let w = (0..n).filter(|&i| cl[i].is_some()).max_by(|&i, &j| cl[i].unwrap().0.total_cmp(&cl[j].unwrap().0));
        say("cliff", format!("land cells over a cliff the laying makes {}, all {}, longest run {} cells = {:.0} km; worst {}", g.iter().map(Vec::len).sum::<usize>(), cl.iter().flatten().count(), g.first().map_or(0, Vec::len), g.first().map_or(0, Vec::len) as f64 * km, w.map_or("-".into(), |i| format!("({},{}) {:.0} over {:.0} m, ground {:.0} / {:.0}", i % gw, i / gw, laid[i], laid[cl[i].unwrap().1], under[i], under[cl[i].unwrap().1]))));
        // Finished land steps over 500 m that are at least twice today's: whether the ground had half of it, or the thickness, or the two only together, or neither (then something after the laying made it).
        { let mut c = [0usize; 5]; let mut worst = (0.0, 0); for &i in &on { let s = step(&hb, i); if hb[i] <= 0.0 || s <= 500.0 || step(&ha, i) >= 0.5 * s { continue; } let t = nb(i).iter().map(|&j| (lay(i) - lay(j)).abs()).fold(0.0, f64::max); let k = if step(&under, i) >= 0.5 * s { 0 } else if t >= 0.5 * s { 1 } else if step(&under, i) + t >= 0.9 * s { 2 } else if step(&laid, i) < 0.75 * s { 4 } else { 3 }; c[k] += 1; if s > worst.0 { worst = (s, i); } }
          say("newsteps", format!("finished land steps over 500 m, twice today's: in the ground {}, in the thickness {}, in both together {}, in neither {} ({} of these made after the laying, the rest a little of each); worst {:.0} m at ({},{}), today {:.0}, ground {:.0}, laid {:.0}", c[0], c[1], c[2], c[3] + c[4], c[4], worst.0, worst.1 % gw, worst.1 / gw, step(&ha, worst.1), step(&under, worst.1), step(&laid, worst.1))); }
        // What the stages after the laying (pits, breach, late forms, coast, rivers) cut into the late cones, today and on.
        { let c = |s: &Seen, h: &[f64]| { let b = m(&s["k8 out"]); let v: Vec<(f64, usize)> = on.iter().filter(|&&i| b[i] > 0.0).map(|&i| (b[i] - h[i], i)).collect(); let w = v.iter().copied().fold((0.0, 0), |w, x| if x.0 > w.0 { x } else { w }); format!("over 100 m {}, over 300 m {}, deepest {:.0} m at ({},{})", v.iter().filter(|x| x.0 > 100.0).count(), v.iter().filter(|x| x.0 > 300.0).count(), w.0, w.1 % gw, w.1 / gw) };
          say("cut", format!("land cells of the cones the later stages cut: today {}; on {}", c(&sa, &ha), c(&sb, &hb))); }
        // Where S8's own profile dips under nothing (the foot's roughness) K8 keeps the ground, so the cone ends that much over the plan.
        { let v: Vec<(f64, usize)> = on.iter().map(|&i| (-stamp(i) * mpu, i)).filter(|x| x.0 > 1.0 && laid[x.1] >= under[x.1]).collect(); let w = v.iter().copied().fold((0.0, 0), |w, x| if x.0 > w.0 { x } else { w });
          say("dip", format!("cells whose planned thickness is under nothing {}, over 50 m {}, of these on land {}; most {:.0} m at ({},{}), laid there {:.0} m on the ground, height {:.0}", v.len(), v.iter().filter(|x| x.0 > 50.0).count(), v.iter().filter(|x| x.0 > 50.0 && hb[x.1] > 0.0).count(), w.0, w.1 % gw, w.1 / gw, laid[w.1] - under[w.1], hb[w.1])); }
        // Spikes: a cell over 300 m higher than each of its neighbours, not within a cell and a half of any vent.
        let vented = |i: usize| tb.iter().any(|e| far(e, i) * e.r <= 1.5);
        let spikes = |f: &[f64]| on.iter().copied().filter(|&i| f[i] > 0.0 && f[i] - nb(i).iter().map(|&j| f[j]).fold(f64::MIN, f64::max) > 300.0 && !vented(i)).collect::<Vec<_>>();
        let (s0, s1, s2, s3) = (spikes(&ha), spikes(&hb), spikes(&under), spikes(&plan));
        let w = s1.iter().copied().max_by(|&i, &j| (hb[i] - nb(i).iter().map(|&k| hb[k]).fold(f64::MIN, f64::max)).total_cmp(&(hb[j] - nb(j).iter().map(|&k| hb[k]).fold(f64::MIN, f64::max))));
        say("spike", format!("land on cones over 300 m above all neighbours, no vent by: today {}, on {}, ground before the laying {}, planned {}; worst {}", s0.len(), s1.len(), s2.len(), s3.len(), w.map_or("-".into(), |i| format!("({},{}) {:.0} among {}", i % gw, i / gw, hb[i], near(&hb, i)))));
        // The foot: between a cell on a cone's disc and one off every disc, how much more the finished land steps than the ground did.
        let foot = |f: &[f64], g: &[f64]| { let mut v = vec![]; for &i in &on { for j in nb(i) { if zone[j] != 2 { v.push(((f[i] - f[j]) - (g[i] - g[j]), i)); } } } v };
        { let v = foot(&laid, &under); let w = v.iter().copied().fold((0.0, 0), |w, x| if x.0 > w.0 { x } else { w }); let r = rows.iter().filter(|&&k| far(&tb[k], w.1) <= 1.0).map(|&k| tb[k].r).fold(f64::MAX, f64::min);
          let v10 = v.iter().filter(|x| rows.iter().filter(|&&k| far(&tb[k], x.1) <= 1.0).all(|&k| tb[k].r >= 5.0)).map(|x| x.0).fold(0.0, f64::max);
          let p0 = foot(&see(&sb, "s8 out"), &see(&sd, "s8 out")); 
          say("foot", format!("the laying steps up at the foot by p50 {:.0} p99 {:.0}, most {:.0} m at ({},{}), cone of {r:.1} cells; cones of 5 cells and more: most {v10:.0} m; S8's own stamps: most {:.0} m", q(v.iter().map(|x| x.0).collect(), 0.5), q(v.iter().map(|x| x.0).collect(), 0.99), w.0, w.1 % gw, w.1 / gw, p0.iter().map(|x| x.0).fold(0.0, f64::max))); }
        // Old valleys carried up the flanks: how far a cell lies under the lower of the highest ground within three cells on either side, the deepest of four directions. Kept: under today's, the plan's and the ground's.
        let notch = |f: &[f64], i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let at = |x: i64, y: i64| { let x = if p.world { x.rem_euclid(gw as i64) } else if x < 0 || x >= gw as i64 { return f64::MIN } else { x }; if y < 0 || y >= gh as i64 { f64::MIN } else { f[y as usize * gw + x as usize] } };
            [(1, 0), (0, 1), (1, 1), (1, -1)].iter().map(|&(dx, dy)| (1..=3).map(|k| at(x + k * dx, y + k * dy)).fold(f64::MIN, f64::max).min((1..=3).map(|k| at(x - k * dx, y - k * dy)).fold(f64::MIN, f64::max)) - f[i]).fold(f64::MIN, f64::max) };
        let heart: Vec<usize> = on.iter().copied().filter(|&i| hb[i] > 0.0 && rows.iter().any(|&k| tb[k].r >= 8.0 && (0.3..0.8).contains(&far(&tb[k], i)))).collect();
        { let c = |f: &[f64], d: f64, v: &[usize]| v.iter().filter(|&&i| f[i] > 0.0 && notch(f, i) > d).count();
          let g = groups(&|i| zone[i] == 2 && hb[i] > 0.0 && ha[i] > 0.0 && notch(&hb, i) > 200.0 && notch(&ha, i) < 0.5 * notch(&hb, i), &|_, _| true);
          say("notch", format!("land on cones in a valley over 200 m deep: today {}, on {}, planned {}, ground {}; over 500: today {}, on {}, planned {}; over 1000: today {}, on {}, planned {}; on the middle flanks (0.3 to 0.8 of the radius, cones of 8 cells and more), of {} land cells, over 200: today {}, on {}, planned {}; valleys new against today {} cells, longest {} cells = {:.0} km at {:?}", c(&ha, 200., &on), c(&hb, 200., &on), c(&plan, 200., &on), c(&under, 200., &on), c(&ha, 500., &on), c(&hb, 500., &on), c(&plan, 500., &on), c(&ha, 1000., &on), c(&hb, 1000., &on), c(&plan, 1000., &on), heart.len(), c(&ha, 200., &heart), c(&hb, 200., &heart), c(&plan, 200., &heart), g.iter().map(Vec::len).sum::<usize>(), g.first().map_or(0, Vec::len), g.first().map_or(0, Vec::len) as f64 * km, g.first().map(|v| (v[v.len() / 2] % gw, v[v.len() / 2] / gw)))); }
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
        let (wa, wb, wd) = (lakes(&a), lakes(&b), lakes(&d));
        for (name, ws, h, wt) in [("off", &a, &ha, &wa), ("on", &b, &hb, &wb), ("never", &d, &hd, &wd)] {
            let Some(ch) = ws.channels.as_ref() else { continue };
            // Dry: following the receivers from a river cell ends on land that is no lake and not the map's edge.
            let mut ends = vec![0u8; n]; // 1 wet, 2 dry
            for s in (0..n).filter(|&s| ch.chan[s] != 0) { let mut path = vec![]; let mut i = s; let v = loop { if ends[i] != 0 { break ends[i]; } if h[i] <= 0.0 || wt[i] != 0 { break 1; } path.push(i); if path.len() > n { break 2; } let r = ch.recv[i]; if r < 0 { let (x, y) = (i % gw, i / gw); break if y == 0 || y == gh - 1 || (!p.world && (x == 0 || x == gw - 1)) { 1 } else { 2 }; } i = r as usize; }; for i in path { ends[i] = v; } }
            let up: Vec<(f64, usize)> = (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && h[i] > 0.0).map(|i| (h[ch.recv[i] as usize] - h[i], i)).filter(|v| v.0 > 50.0).collect();
            say("rivers", format!("{name}: cells {}, dry {}, climbing over 50 m {}: in a lake {}, on cones {}, on cones and no lake {}; most {:.0} m; lake cells {}", ch.chan.iter().filter(|&&c| c != 0).count(), (0..n).filter(|&i| ch.chan[i] != 0 && ends[i] == 2).count(), up.len(), up.iter().filter(|v| wt[v.1] == 2).count(), up.iter().filter(|v| zone[v.1] == 2).count(), up.iter().filter(|v| zone[v.1] == 2 && wt[v.1] != 2).count(), up.iter().map(|v| v.0).fold(0.0, f64::max), wt.iter().filter(|&&c| c == 2).count()));
            for v in up.iter().filter(|v| zone[v.1] == 2 || wt[v.1] != 2).take(24) { let (i, r) = (v.1, ch.recv[v.1] as usize); say("climb", format!("{name}: {:.0} m at ({},{}) height {:.0} > {:.0}, lake {}, zone {}; in the ground before the laying {:.0} > {:.0}, before the rivers {:.0} > {:.0}, never {:.0} > {:.0}; {}", v.0, i % gw, i / gw, h[i], h[r], wt[i] == 2, zone[i], under[i], under[r], laid[i], laid[r], hd[i], hd[r], who(i))); }
            // Rivers over a cone: those that come into the disc of a late cone of 8 cells and more from outside, and how near its middle they get.
            let (mut into, mut half, mut third, mut far_in) = (0, 0, 0, (9.0, 0usize, 0usize));
            for &k in rows.iter().filter(|&&k| tb[k].r >= 8.0) { let e = &tb[k];
                for s in (0..n).filter(|&s| ch.chan[s] != 0 && ch.recv[s] >= 0 && h[s] > 0.0 && far(e, s) > 1.0 && far(e, ch.recv[s] as usize) <= 1.0) { let (mut i, mut t, mut steps) = (ch.recv[s] as usize, 1.0f64, 0); while far(e, i) <= 1.0 && h[i] > 0.0 && steps < n { t = t.min(far(e, i)); if ch.recv[i] < 0 { break; } i = ch.recv[i] as usize; steps += 1; }
                    into += 1; half += usize::from(t < 0.6); third += usize::from(t < 0.35); if t < far_in.0 { far_in = (t, s, k); } } }
            say("through", format!("{name}: rivers that come into a late cone's disc from outside {into}, to within 0.6 of its radius {half}, within 0.35 {third}; nearest {:.2} from ({},{}) into the cone at ({:.0},{:.0}) r {:.0}", far_in.0, far_in.1 % gw, far_in.1 / gw, tb[far_in.2].cx, tb[far_in.2].cy, tb[far_in.2].r));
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
