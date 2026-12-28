//! Living craters and water on three sets of worlds: the check's 50, the builder's 51, and 50 more weighted to small volcanic maps. `crater_wire.py` puts this into cartalith-godot's library tests.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};
use cartalith_terrain::{edifice_pits::G_SEEN, volcano_attr::{activity, crater_t, summit_zone_t, zones, Activity, VolcanoIndex}, EdificeKind, PlacedEdifice};
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, usize, i32);
const COLD: Option<(f64, f64)> = Some((73.0, 60.0));
const HOT: Option<(f64, f64)> = Some((14.0, 2.0));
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
    (7101, 300.0, false, "earth", Some((74.0, 61.0)), 1024, 0), (7102, 500.0, false, "rift", Some((74.0, 61.0)), 1024, 0), (9110, 800.0, false, "rift", None, 2048, 0), (9301, 800.0, false, "rift", COLD, 1024, 0),
    (9602, 700.0, false, "rift", None, 1024, 0), (9608, 900.0, false, "archipelago", None, 256, 0), (9612, 450.0, false, "archipelago", COLD, 1024, 0), (483920, 800.0, false, "classic", None, 2048, 0),
];

fn rows() -> Vec<(char, Row)> {
    let mut v: Vec<(char, Row)> = vec![];
    for i in 0..14 { v.push(('C', (61_000 + 37 * i, [300.0, 500.0, 800.0, 800.0, 1200.0, 2000.0, 3000.0][i as usize % 7], false, "classic", None, 1024, 0))); }
    for i in 0..14 { v.push(('C', (62_000 + 41 * i, [250.0, 400.0, 600.0, 800.0, 1000.0, 1500.0, 2500.0][i as usize % 7], false, "volcanic", None, 1024, 0))); }
    for i in 0..10 { v.push(('C', (63_000 + 43 * i, [500.0, 800.0, 1400.0][i as usize % 3], false, ["archipelago", "rift", "earth", "supercontinent"][i as usize % 4], None, 1024, 0))); }
    for i in 0..8 { v.push(('C', (64_000 + 47 * i, [40_075.0, 20_000.0, 10_000.0, 5_000.0][i as usize % 4], true, ["volcanic", "earth", "classic", "archipelago"][(i / 2) as usize % 4], None, 1024, 0))); }
    for i in 0..4 { v.push(('C', (65_000 + 53 * i, 800.0, false, ["volcanic", "archipelago"][i as usize % 2], None, 2048, 0))); }
    for w in W { v.push(('M', *w)); }
    v.push(('M', (-1, 800.0, false, "test", None, 2048, 0)));
    // New: 40 volcanic maps of 250 to 800 km, 6 archipelagos, 4 of 2048 cells.
    for i in 0..40 { v.push(('N', (71_000 + 61 * i, [250.0, 300.0, 350.0, 400.0, 400.0, 500.0, 600.0, 800.0][i as usize % 8], false, "volcanic", None, 1024, 0))); }
    for i in 0..6 { v.push(('N', (74_000 + 67 * i, [300.0, 400.0, 600.0][i as usize % 3], false, "archipelago", None, 1024, 0))); }
    for i in 0..4 { v.push(('N', (75_000 + 71 * i, [400.0, 600.0][i as usize % 2], false, "volcanic", None, 2048, 0))); }
    let (only, set) = (std::env::var("V_SEEDS").unwrap_or_default(), std::env::var("V_SET").unwrap_or("CMN".into()));
    v.retain(|w| set.contains(w.0) && (only.is_empty() || only.split(',').any(|s| s == w.1.0.to_string())));
    v
}
fn world(w: &Row, today: bool) -> WorldParams {
    let mut p = if w.3 == "test" { let mut p = params::defaults(); (p.gw, p.gh, p.tect.seed, p.map_width_km, p.sea_level) = (2048, 1311, 24601, 800.0, 0.42); p } else { with_call_args(params::defaults(), w.0, w.1, w.5, reference_grid_h(w.5, w.2)) };
    (p.world, p.use_gpu) = (w.2, false);
    if let Some((_, k)) = ARCHETYPES.iter().find(|a| a.0 == if w.3 == "test" { "archipelago" } else { w.3 }) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p); if w.3 == "test" { p.tect.planet_window = false; }
    } else { assert_eq!(w.3, "classic"); p.world_structure.enabled = false; }
    if w.6 > 0 { p.volc.count = w.6; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    if today { (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (false, false, false, false); }
    if w.3 != "test" { cartalith_engine::resolve_peak(&mut p); }
    p
}
fn nb8(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v = vec![];
    for dy in -1..=1i64 { for dx in -1..=1i64 { let yy = y + dy; if (dx, dy) == (0, 0) || yy < 0 || yy >= gh as i64 { continue; }
        let xx = if wrap { (x + dx).rem_euclid(gw as i64) } else if x + dx < 0 || x + dx >= gw as i64 { continue } else { x + dx }; v.push(yy as usize * gw + xx as usize); } }
    v
}
fn dist(e: &PlacedEdifice, x: f64, y: f64, gw: usize, wrap: bool) -> f64 { let d = x - e.cx; let d = if wrap { d - gw as f64 * (d / gw as f64).round() } else { d }; (d * d + (y - e.cy).powi(2)).sqrt() }
fn living(e: &PlacedEdifice, km: f64) -> bool { (matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) || (e.kind == Some(EdificeKind::Cinder) && !cartalith_terrain::cinder_floor_culled(km))) && activity(e) == Activity::Active }
fn fnv(h: u64, v: &[f32]) -> u64 { v.iter().fold(h, |h, x| (h ^ u64::from(x.to_bits())).wrapping_mul(0x0100_0000_01b3)) }
#[test]
#[ignore]
fn crater() {
    let mut sum: std::collections::BTreeMap<String, f64> = Default::default(); let mut add = |k: String, v: f64| *sum.entry(k).or_default() += v;
    let arms = std::env::var("V_ARMS").unwrap_or("today,on".into());
    for (set, w) in rows() {
        let mut base: Option<Vec<f32>> = None; let mut line = format!("\nM|{set} {} {} {} km {} {}", w.0, w.3, w.1, w.5, if w.2 { "planet" } else { "" });
        for arm in arms.split(',') {
            let mut p = world(&w, arm == "today"); if arm.ends_with("nostep") { p.volc.dry_active_craters = false; }
            *G_SEEN.lock().unwrap() = None;
            let ws = generate_terrain(&p);
            let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - ws.sea_level); let h: Vec<f64> = ws.field.iter().map(|&v| (f64::from(v) - ws.sea_level) * u).collect();
            println!("\nH|{} {arm}|{:016x}", w.0, [&ws.field[..], &ws.rainfall, &ws.temperature, &ws.flow_discharge, &ws.volcanic_field, &ws.resistance_field].iter().fold(fnv(0xcbf2_9ce4_8422_2325, &[ws.sea_level as f32]), |h, v| fnv(h, v)));
            if std::env::var_os("V_HASH").is_some() { continue; }
            let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec()); let alive: Vec<&PlacedEdifice> = vt.iter().filter(|e| living(e, km)).collect(); let idx = VolcanoIndex::round(&vt, gw, gh, |_| p.world);
            let lakes = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
            let (mut raised, mut most, mut wall, mut plug) = (0, 0f64, 0, 0); let seen = G_SEEN.lock().unwrap().take(); let m = |f: &[f32], i: usize| (f64::from(f[i]) - ws.sea_level) * u;
            if let Some((b, a)) = &seen { for i in 0..n { if a[i] == b[i] { continue; } raised += 1; let up = m(a, i) - m(b, i); most = most.max(up); plug += usize::from(up > 100.0);
                    for j in nb8(i, gw, gh, p.world) { if m(a, i) - m(a, j) > 100.0 && m(b, i) - m(b, j) <= 100.0 { wall += 1; } } } }
            let own = |i: usize| idx.winner_at((i % gw) as f64, (i / gw) as f64).filter(|e| living(e.edifice, km) && e.t < crater_t(e.edifice).unwrap());
            let wet: Vec<usize> = (0..n).filter(|&i| lakes[i] == 2 && own(i).is_some()).collect();
            let near = (0..n).filter(|&i| lakes[i] == 2 && alive.iter().any(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) < (zones(e).unwrap().1 * e.r).max(0.7072))).count();
            // Steps of the finished ground in and round living craters: over 100 m between a crater cell and a neighbour.
            let steep = (0..n).filter(|&i| own(i).is_some() && h[i] > 0.0).map(|i| nb8(i, gw, gh, p.world).iter().filter(|&&j| (h[i] - h[j]).abs() > 100.0).count()).sum::<usize>();
            let moved = base.as_ref().map_or((0, 0.0), |b| (0..n).fold((0, 0f64), |(c, d), i| (c + usize::from(b[i] != ws.field[i]), d.max((m(b, i) - m(&ws.field, i)).abs()))));
            line += &format!("|{arm}: living {} raised {raised} most {most:.0} m plugs {plug} walls {wall} steep {steep} wet {}/{near} top {:.0} land {} moved {} by {:.0}", alive.len(), wet.len(), h.iter().fold(0.0f64, |a, b| a.max(*b)), h.iter().filter(|v| **v > 0.0).count(), moved.0, moved.1);
            for (k, v) in [("living", alive.len() as f64), ("raised", raised as f64), ("raised over 100 m", plug as f64), ("steps over 100 m the drying makes", wall as f64), ("lake cells in a living crater, by owner", wet.len() as f64), ("the same by distance to the rim", near as f64), ("worlds with one", f64::from(u8::from(wet.len() + near > 0))), ("steep", steep as f64), ("worlds moved", f64::from(u8::from(moved.0 > 0))), ("lake cells", lakes.iter().filter(|&&c| c == 2).count() as f64)] { add(format!("{set} {arm:<14} {k}"), v); }
            let mut per = std::collections::BTreeMap::<usize, Vec<usize>>::new(); for &i in &wet { per.entry(own(i).unwrap().index as usize).or_default().push(i); }
            for (k, v) in per { let e = &vt[k]; let b = seen.as_ref().map(|s| &s.0); let r = |f: &dyn Fn(usize) -> f64| format!("{:.0} to {:.0}", v.iter().map(|&i| f(i)).fold(f64::MAX, f64::min), v.iter().map(|&i| f(i)).fold(f64::MIN, f64::max));
                let ring = |lo: f64, hi: f64| { let c: Vec<f64> = (0..n).filter(|&i| { let d = dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world); d >= lo && d < hi }).map(|i| h[i]).collect(); format!("{:.0} to {:.0}", c.iter().fold(f64::MAX, |a, b| a.min(*b)), c.iter().fold(f64::MIN, |a, b| a.max(*b))) }; let ct = crater_t(e).unwrap() * e.r;
                let over: Vec<String> = vt.iter().enumerate().filter(|(j, o)| *j != k && o.crater.is_none() && matches!(o.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) && dist(o, e.cx, e.cy, gw, p.world) < o.r * zones(o).unwrap().1 * 1.25 + ct).map(|(j, o)| format!("{j} {:?} h {:.0} r {:.0}", o.kind.unwrap(), o.h * u, o.r)).collect();
                println!("\nL|{} {arm}|volcano {k} {:?} {:.0} years h {:.0} r {:.1} rim {:.2} at {:.0},{:.0}|{} wet cells, ground {}, before the step {}|crater {} ring to 2 cells {}|in the calderas of {over:?}", w.0, e.kind.unwrap(), e.years.unwrap_or(-1.0), e.h * u, e.r, zones(e).unwrap().1 * e.r, e.cx, e.cy, v.len(), r(&|i| h[i]), b.map_or(String::new(), |b| r(&|i| m(b, i))), ring(0.0, ct), ring(ct, ct + 2.0)); }
            if std::env::var_os("V_WIN").is_some() { let mut done = std::collections::BTreeSet::new(); for &i in &wet { let k = own(i).unwrap().index as usize; if !done.insert(k) { continue; } let e = &vt[k];
                // the lake it belongs to
                let mut comp = vec![false; n]; let mut st = vec![i]; comp[i] = true; let mut c = vec![]; while let Some(a) = st.pop() { c.push(a); for j in nb8(a, gw, gh, p.world) { if lakes[j] == 2 && !comp[j] { comp[j] = true; st.push(j); } } }
                let inside = c.iter().filter(|&&a| own(a).is_some_and(|o| o.index as usize == k)).count();
                println!("\nW|{} {arm}|volcano {k}: its lake {} cells, {inside} in the crater, ground {:.0} to {:.0}", w.0, c.len(), c.iter().map(|&a| h[a]).fold(f64::MAX, f64::min), c.iter().map(|&a| h[a]).fold(f64::MIN, f64::max));
                let rr = 7i64; for y in e.cy as i64 - rr..=e.cy as i64 + rr { let mut l = String::from("W|"); for x in e.cx as i64 - rr..=e.cx as i64 + rr { if x < 0 || y < 0 || x >= gw as i64 || y >= gh as i64 { continue; } let a = y as usize * gw + x as usize; l += &format!("{:>6.0}{}{}", h[a], ["", "~", "L", "?"][(lakes[a] as usize).min(3)], if own(a).is_some_and(|o| o.index as usize == k) { "*" } else { "" }); } println!("{l}"); } } }
            if std::env::var_os("V_NEAR").is_some() { let mut seen = vec![false; n]; for i in 0..n { if lakes[i] != 2 || seen[i] { continue; }
                let mut st = vec![i]; seen[i] = true; let mut c = vec![]; while let Some(a) = st.pop() { c.push(a); for j in nb8(a, gw, gh, p.world) { if lakes[j] == 2 && !seen[j] { seen[j] = true; st.push(j); } } }
                if c.len() < 20 { continue; } let at = |a: usize, e: &PlacedEdifice| dist(e, (a % gw) as f64, (a / gw) as f64, gw, p.world);
                let calderas: Vec<String> = vt.iter().enumerate().filter(|(_, o)| o.crater.is_none() && matches!(o.kind, Some(EdificeKind::Strato | EdificeKind::Shield))).map(|(k, o)| (k, o, c.iter().filter(|&&a| at(a, o) < zones(o).unwrap().1 * o.r).count())).filter(|t| t.2 > 0).map(|(k, o, m)| format!("{k} {:?} h {:.0} {:.0} years: {m}", o.kind.unwrap(), o.h * u, o.years.unwrap_or(-1.0))).collect();
                let close: Vec<String> = alive.iter().filter_map(|e| { let d = c.iter().map(|&a| at(a, e)).fold(f64::MAX, f64::min); (d < 0.4 * e.r).then(|| format!("{:.1} cells from a vent (rim {:.1})", d, zones(e).unwrap().1 * e.r)) }).collect();
                if close.is_empty() { continue; }
                // The surface: the lowest dry cell beside it.
                let shore = c.iter().flat_map(|&a| nb8(a, gw, gh, p.world)).filter(|&j| lakes[j] != 2).map(|j| h[j]).fold(f64::MAX, f64::min);
                println!("\nB|{} {arm}|lake of {} cells, bed {:.0} to {:.0}, lowest shore {shore:.0}|{close:?}|its cells in calderas {calderas:?}", w.0, c.len(), c.iter().map(|&a| h[a]).fold(f64::MAX, f64::min), c.iter().map(|&a| h[a]).fold(f64::MIN, f64::max)); } }
            if std::env::var_os("V_NEAR").is_some() && let Some((b, a)) = &seen { let mut by = std::collections::BTreeMap::<usize, Vec<usize>>::new(); for i in 0..n { if a[i] != b[i] && let Some(o) = own(i) { by.entry(o.index as usize).or_default().push(i); } }
                for (k, v) in by { let e = &vt[k]; let ct = crater_t(e).unwrap() * e.r; let c: Vec<usize> = (0..n).filter(|&i| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) < ct + 1.0).collect(); let mut rim: Vec<f64> = c.iter().filter(|&&i| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) >= zones(e).unwrap().1 * e.r - 0.5).map(|&i| h[i]).collect(); rim.sort_by(f64::total_cmp);
                    let low = |f: &dyn Fn(usize) -> f64| v.iter().map(|&i| f(i)).fold(f64::MAX, f64::min);
                    println!("\nK|{set} {} {arm}|volcano {k} {:?} h {:.0} r {:.1}|{} cells raised by up to {:.0} m, floor {:.0} to {:.0}, middle of the rim {:.0}, the crater is {:.0} m deep", w.0, e.kind.unwrap(), e.h * u, e.r, v.len(), v.iter().map(|&i| m(a, i) - m(b, i)).fold(0.0, f64::max), low(&|i| m(b, i)), low(&|i| h[i]), rim[rim.len() / 2], rim[rim.len() / 2] - low(&|i| h[i])); } }
            if base.is_none() && arm != "today" { base = Some(ws.field.to_vec()); }
        }
        println!("{line}");
    }
    for (k, v) in sum { println!("\nS|{k}|{v}"); }
}
