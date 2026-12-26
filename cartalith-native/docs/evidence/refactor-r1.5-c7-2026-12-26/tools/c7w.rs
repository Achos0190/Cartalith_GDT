//! C-7's measuring harness (`volc.young_after_ice`): each world made twice, off and on, and read cone by cone. `wire.py` puts it into cartalith-godot's library tests,
//! with a look into K7, K8 and the ice (`cartalith_engine::SEEN`), and takes it all out again; never part of the build.
//! V_SEEDS: which worlds (all without it). V_GPU=1: on the graphics card. V_GW: cells across (1 024). V_ICE=1: the strongest ice the sliders allow. V_SEAM=1: small planets instead,
//! 256 cells round, and only those with a young cone over the date line.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::{gauss_blur, volcano_attr, EdificeKind, PlacedEdifice};

/// Seed, km, planet, archetype (`ARCHETYPES`; "classic" for none), north and south latitude.
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>);
const COLD: Option<(f64, f64)> = Some((72.0, 60.0));
const COOL: Option<(f64, f64)> = Some((58.0, 48.0));
const HOT: Option<(f64, f64)> = Some((14.0, 4.0));
const W: [Row; 22] = [
    (7101, 300.0, false, "earth", COLD), (7102, 500.0, false, "rift", COLD), (7103, 800.0, false, "archipelago", COLD), (7104, 800.0, false, "rift", COOL),
    (7105, 800.0, false, "earth", None), (7106, 800.0, false, "volcanic", HOT), (7107, 1200.0, false, "rift", COLD), (7108, 1600.0, false, "earth", COLD),
    (7109, 1600.0, false, "earth", COOL), (7110, 2400.0, false, "supercontinent", HOT), (7111, 3200.0, false, "earth", COLD), (7112, 3200.0, false, "volcanic", None),
    (7113, 800.0, false, "classic", COLD), (7114, 1600.0, false, "classic", None),
    (7201, 40_075.0, true, "earth", None), (7202, 40_075.0, true, "volcanic", None), (7203, 40_075.0, true, "archipelago", None), (7204, 40_075.0, true, "supercontinent", None),
    (7205, 20_000.0, true, "volcanic", None), (7206, 12_000.0, true, "rift", None), (7207, 6_000.0, true, "archipelago", None), (7208, 3_000.0, true, "rift", None),
];

fn q(mut v: Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn mean(v: &[f64]) -> f64 { if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 } }

fn world(w: &Row) -> WorldParams {
    let gw = std::env::var("V_GW").map_or(1024, |v| v.parse().unwrap());
    let mut p = with_call_args(params::defaults(), w.0, w.1, gw, reference_grid_h(gw, w.2));
    (p.world, p.use_gpu) = (w.2, std::env::var("V_GPU").is_ok());
    if let Some(a) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        let k = a.1;
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { p.world_structure.enabled = false; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    if std::env::var("V_ICE").is_ok() { (p.passes.glacial_kg, p.passes.glacial_passes) = (1.0, 30); }
    cartalith_engine::resolve_peak(&mut p);
    p
}

fn lakes(p: &WorldParams, ws: &WorldState) -> Vec<u8> {
    render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification.to_vec()
}

/// Every cell within `k` radii of `e`, with its distance in radii; over the date line on a planet.
fn round(e: &PlacedEdifice, p: &WorldParams, k: f64) -> Vec<(usize, f64)> {
    let (r, mut v) = (e.r * k, vec![]);
    for y in ((e.cy - r) as i64).max(0)..=((e.cy + r) as i64).min(p.gh as i64 - 1) {
        for at in (e.cx - r).floor() as i64..=(e.cx + r) as i64 {
            let x = if p.world { at.rem_euclid(p.gw as i64) } else if at >= 0 && at < p.gw as i64 { at } else { continue };
            let t = (at as f64 - e.cx).hypot(y as f64 - e.cy) / e.r;
            if t <= k { v.push((y as usize * p.gw + x as usize, t)); }
        }
    }
    v
}

#[test]
#[ignore]
fn c7w() {
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    let seam = std::env::var("V_SEAM").is_ok();
    let small: Vec<Row> = (8001..8021).map(|s| (s, 3000.0, true, "volcanic", None)).collect();
    for w in if seam { &small[..] } else { &W[..] }.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())) {
        let mut p = world(w);
        let gpu = if p.use_gpu { "GPU" } else { "CPU" };
        let say = |k: &str, v: String| println!("W|{}|{}|{}|{gpu}|{k}|{v}", w.0, w.1, w.3);
        let (gw, gh) = (p.gw, p.gh);
        let n = gw * gh;
        let mut run = |on: bool| { p.volc.young_after_ice = on; cartalith_engine::SEEN.lock().unwrap().clear(); let ws = generate_terrain(&p); (ws, std::mem::take(&mut *cartalith_engine::SEEN.lock().unwrap())) };
        let ((a, sa), (b, sb)) = (run(false), run(true));
        let p = p;
        assert_eq!(a.sea_level.to_bits(), b.sea_level.to_bits());
        assert!(a.volcanic_field == b.volcanic_field && b.field.iter().all(|v| v.is_finite()));
        let mpu = p.peak_m / (1.0 - a.sea_level);
        let m = |f: &[f32]| f.iter().map(|&v| (f64::from(v) - a.sea_level) * mpu).collect::<Vec<f64>>();
        let see = |s: &[(&str, Vec<f32>)], k: &str| s.iter().find(|x| x.0 == k).map(|x| m(&x.1));
        let (ha, hb) = (m(&a.field), m(&b.field));
        let (Some(ta), Some(tb)) = (&a.volcanoes, &b.volcanoes) else { say("none", format!("no volcano; equal {}", a.field == b.field)); continue };
        // Rows S8 planned: they stand first in the table, and domes, maars and the basalt follow.
        let late_kind = |e: &PlacedEdifice| matches!(e.kind, Some(EdificeKind::Dome | EdificeKind::Maar | EdificeKind::FloodBasalt));
        let (pa, pb): (Vec<_>, Vec<_>) = (ta.iter().filter(|e| !late_kind(e)).copied().collect(), tb.iter().filter(|e| !late_kind(e)).copied().collect());
        assert!(pa == pb, "a planned row moved");
        let vents = |t: &[PlacedEdifice], k| t.iter().filter(|e| e.kind == Some(k)).count();
        let rows: Vec<usize> = sb.iter().find(|x| x.0 == "rows").unwrap().1.iter().map(|&v| v as usize).collect();
        let by = |v: &[usize], k| v.iter().filter(|&&i| pb[i].kind == Some(k)).count();
        let years = |i: usize| volcano_attr::years(&pb[i]);
        let young: Vec<usize> = (0..pb.len()).filter(|&i| years(i) < 10_000.0 && matches!(pb[i].kind, Some(EdificeKind::Cinder | EdificeKind::Strato | EdificeKind::Shield))).collect();
        assert!(rows.iter().all(|&i| years(i) < 10_000.0) && rows.windows(2).all(|v| years(v[0]) >= years(v[1])), "an old one waits, or the order is wrong");
        let culled = cartalith_terrain::cinder_floor_culled(p.map_width_km / gw as f64);
        let kept: Vec<usize> = young.iter().copied().filter(|i| !rows.contains(i)).collect();
        let across = rows.iter().filter(|&&k| pb[k].cx - pb[k].r < 0.0 || pb[k].cx + pb[k].r > gw as f64 - 1.0).count();
        if seam && across == 0 { continue; }
        let stay = kept.iter().filter(|&&i| !(culled && pb[i].kind == Some(EdificeKind::Cinder))).count();
        say("count", format!("planned {}; young {}; after the ice {} (scoria {}, strato {}, shield {}); young, too small to be on the map {}; young, taken by the collapse {stay}; supervolcano {}; domes {} > {}, maars {} > {}", pb.len(), young.len(), rows.len(), by(&rows, EdificeKind::Cinder), by(&rows, EdificeKind::Strato), by(&rows, EdificeKind::Shield), kept.len() - stay, vents(tb, EdificeKind::Supervolcano), vents(ta, EdificeKind::Dome), vents(tb, EdificeKind::Dome), vents(ta, EdificeKind::Maar), vents(tb, EdificeKind::Maar)));
        let (off_before, off_after, on_before, on_after) = (see(&sb, "k7 in").unwrap(), see(&sb, "k7 out").unwrap(), see(&sb, "k8 in").unwrap(), see(&sb, "k8 out").unwrap());
        let (ice_a, ice_b): (Vec<f64>, Vec<f64>) = { let d = |s: &[(&str, Vec<f32>)]| match (see(s, "ice in"), see(s, "ice out")) { (Some(x), Some(y)) => x.iter().zip(&y).map(|(x, y)| x - y).collect(), _ => vec![0.0; n] }; (d(&sa), d(&sb)) };
        let ms = &sb.iter().find(|x| x.0 == "ms").unwrap().1;
        say("time", format!("K7 and K8 {:.1} ms on one thread's clock", ms.iter().sum::<f32>()));
        say("world", format!("sea {:.4}, {mpu:.0} m a unit, land {:.3} of the map, middle {:.0} m, highest {:.0} > {:.0} m", a.sea_level, ha.iter().filter(|v| **v > 0.0).count() as f64 / n as f64, q(ha.iter().copied().filter(|v| *v > 0.0).collect(), 0.5), q(ha.clone(), 1.0), q(hb.clone(), 1.0)));
        // The domes and maars, which are sited on the finished cones.
        for (name, t) in [("off", ta), ("on", tb)] { for e in t.iter().filter(|e| matches!(e.kind, Some(EdificeKind::Dome | EdificeKind::Maar))) { say("vent", format!("{name}: {:?} at ({:.1},{:.1}) r {:.1} h {:.0} m, {:.0} yr", e.kind.unwrap(), e.cx, e.cy, e.r, e.h * mpu, volcano_attr::years(e))); } }
        // A dome the new order has none of: what stands on the cells of its parent's cone, where its eight sites lie. '~' a river, '.' the sea.
        for d in ta.iter().filter(|e| e.kind == Some(EdificeKind::Dome) && !tb.iter().any(|o| o.kind == e.kind && (o.cx, o.cy) == (e.cx, e.cy))) {
            let see = |seen: &[(&str, Vec<f32>)], h: &[f64]| { let k2 = &seen.iter().find(|x| x.0 == "k2").unwrap().1; (-3..=3i64).map(|dy| (-3..=3i64).map(|dx| { let i = (d.cy as i64 + dy).clamp(0, gh as i64 - 1) as usize * gw + (d.cx as i64 + dx).rem_euclid(gw as i64) as usize; if h[i] < 0.0 { '.' } else if k2[i] != 0.0 { '~' } else { '#' } }).collect::<String>()).collect::<Vec<_>>().join("/") };
            let late = |seen: &[(&str, Vec<f32>)]| { let v = &seen.iter().find(|x| x.0 == "late").unwrap().1; format!("{} stamped, {} with no site", v[0], v[1]) };
            say("dome", format!("gone or moved from ({:.0},{:.0}); domes {} > {}; 7 by 7 cells round it as the siting saw them: {} > {}", d.cx, d.cy, late(&sa), late(&sb), see(&sa, &ha), see(&sb, &hb)));
        }
        // 1. Where the change is.
        let mut zone = vec![0u8; n]; // 2 in a late cone's disc, 1 within half a radius of it
        for &k in &rows { for (i, t) in round(&pb[k], &p, 1.5) { zone[i] = zone[i].max(if t <= 1.0 { 2 } else { 1 }); } }
        let d: Vec<f64> = (0..n).map(|i| hb[i] - ha[i]).collect();
        for (z, name) in [(2u8, "on the cones"), (1, "beside them"), (0, "elsewhere")] {
            let v: Vec<f64> = (0..n).filter(|&i| zone[i] == z && (ha[i] > 0.0 || hb[i] > 0.0)).map(|i| d[i]).collect();
            if v.is_empty() { continue; }
            let av: Vec<f64> = v.iter().map(|x| x.abs()).collect();
            say("change", format!("{name}: {} land cells ({:.3} of the map); p1 {:.0} p50 {:.1} p99 {:.0}, least {:.0} most {:.0}; moved over 1 m {:.3}, over 100 m {:.4}", v.len(), v.len() as f64 / n as f64, q(v.clone(), 0.01), q(v.clone(), 0.5), q(v.clone(), 0.99), q(v.clone(), 0.0), q(v, 1.0), av.iter().filter(|x| **x > 1.0).count() as f64 / av.len() as f64, av.iter().filter(|x| **x > 100.0).count() as f64 / av.len() as f64));
        }
        // 2. The largest single cells, the stage's own and the finished map's, with their eight neighbours.
        let near = |f: &[f64], i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut s = String::new(); for dy in -1..=1 { for dx in -1..=1 { let xx = if p.world { (x + dx).rem_euclid(gw as i64) } else { (x + dx).clamp(0, gw as i64 - 1) }; s += &format!("{:.0} ", f[(y + dy).clamp(0, gh as i64 - 1) as usize * gw + xx as usize]); } s += "/ "; } s };
        let who = |i: usize| rows.iter().filter_map(|&k| round(&pb[k], &p, 1.5).iter().find(|c| c.0 == i).map(|c| format!("{:?} {:.0} yr r {:.1} at t {:.2}", pb[k].kind.unwrap(), years(k), pb[k].r, c.1))).collect::<Vec<_>>().join(", ");
        for (name, x, y) in [("K7", &off_before, &off_after), ("K8", &on_before, &on_after), ("finished", &ha, &hb)] {
            for up in [true, false] {
                let i = (0..n).max_by(|&i, &j| { let s = if up { 1.0 } else { -1.0 }; (s * (y[i] - x[i])).total_cmp(&(s * (y[j] - x[j]))) }).unwrap();
                if (y[i] - x[i]).abs() > 0.5 { say("largest", format!("{name} {}: {:+.0} m at ({},{}), {}; {}> {}", if up { "up" } else { "down" }, y[i] - x[i], i % gw, i / gw, who(i), near(x, i), near(y, i))); }
            }
        }
        // 3. Cone by cone: does it stand, once, whole, without a wall or a hole; and the marks the ice left on it.
        let four = |i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(move |(a, b)| { let (mut x, y) = (x + a, y + b); if p.world { x = x.rem_euclid(gw as i64); } (x >= 0 && x < gw as i64 && y >= 0 && y < gh as i64).then(|| y as usize * gw + x as usize) }) };
        let stands = |f: &[f64], k: usize| { let c = round(&pb[k], &p, 1.3); let g = |lo: f64, hi: f64| mean(&c.iter().filter(|c| c.1 >= lo && c.1 <= hi).map(|c| f[c.0]).collect::<Vec<_>>()); g(0.0, 0.45) - g(1.0, 1.3) };
        // The deepest notch in the flanks: how far a cell lies under the ground round it, smoothed over a third of the radius.
        let blur = |f: &[f64], r: f64| { let v: Vec<f32> = f.iter().map(|&v| v as f32).collect(); gauss_blur(&v, r, gw, gh, p.world) };
        let notch = |f: &[f64], k: usize| { let s = blur(f, pb[k].r / 3.0); round(&pb[k], &p, 0.8).iter().filter(|c| c.1 > 0.3).map(|c| f64::from(s[c.0]) - f[c.0]).fold(0.0, f64::max) };
        let cut = |ice: &[f64], k: usize| round(&pb[k], &p, 0.9).iter().map(|c| ice[c.0]).fold(0.0, f64::max);
        let (mut lost, mut twice, mut hole, mut wall, mut worst_foot, mut ratio, mut plan_wall, mut plan_worst) = (0, 0, 0, 0, 0f64, vec![], 0, 0f64);
        let alone = |k: usize| !rows.iter().any(|&j| j != k && (pb[j].cx - pb[k].cx).hypot(pb[j].cy - pb[k].cy) < 1.3 * pb[k].r + pb[j].r);
        for &k in &rows {
            let (got, was) = (stands(&hb, k), stands(&ha, k));
            let add = stands(&on_after, k) - stands(&on_before, k);
            // Stands: at least half of what K8 gave it is in the finished map, over the ground it was laid on; and no more than half again.
            let share = (got - stands(&on_before, k)) / add;
            if alone(k) { ratio.push(share); lost += usize::from(share < 0.5); twice += usize::from(share > 1.5); }
            let disc = round(&pb[k], &p, 1.0);
            hole += disc.iter().filter(|c| on_after[c.0] < on_before[c.0] - 0.01).count();
            let inside: std::collections::HashSet<usize> = disc.iter().map(|c| c.0).collect();
            for &(i, _) in &disc { for j in four(i).filter(|j| !inside.contains(j)) {
                let (x, y) = ((on_before[i] - on_before[j]).abs(), (on_after[i] - on_after[j]).abs());
                worst_foot = worst_foot.max(y - x); wall += usize::from(y - x > 50.0);
                let (x, y) = ((off_after[i] - off_after[j]).abs(), (off_before[i] - off_before[j]).abs());
                plan_worst = plan_worst.max(y - x); plan_wall += usize::from(y - x > 50.0);
            } }
            let (ia, ib) = (cut(&ice_a, k), cut(&ice_b, k));
            let e = &pb[k];
            say("cone", format!("{:?} {:.0} yr at ({:.0},{:.0}) r {:.1} cells {:.1} km h {:.0} m; stands {was:.0} > {got:.0} m, on ground that itself stands {:.0} > {:.0} m; share kept {share:.2}; ice cut {ia:.0} m into it before, {ib:.0} m under it now; deepest notch {:.0} > {:.0} m", e.kind.unwrap(), years(k), e.cx, e.cy, e.r, e.r * p.map_width_km / gw as f64, e.h * mpu, stands(&off_after, k), stands(&on_before, k), notch(&ha, k), notch(&hb, k)));
        }
        say("cones", format!("alone {}; lost {lost}, doubled {twice}, share kept p10 {:.2} p50 {:.2} p90 {:.2}; cells lowered by K8 {hole}; at the foot: most a step grew {worst_foot:.0} m, steps grown by over 50 m {wall} (as planned: {plan_worst:.0} m, {plan_wall})", ratio.len(), q(ratio.clone(), 0.1), q(ratio.clone(), 0.5), q(ratio, 0.9)));
        for (name, set) in [("young", rows.clone()), ("old", (0..pb.len()).filter(|&i| years(i) >= 10_000.0 && pb[i].kind != Some(EdificeKind::Supervolcano) && !(culled && pb[i].kind == Some(EdificeKind::Cinder))).collect())] {
            let iced: Vec<usize> = set.into_iter().filter(|&k| cut(&ice_a, k) > 5.0).collect();
            let r = |f: &[f64]| q(iced.iter().map(|&k| notch(f, k) / (pb[k].h * mpu)).collect(), 0.5);
            if !iced.is_empty() { say("ice", format!("{name} cones the ice cut by over 5 m: {}; deepest notch as a share of the cone's height, middle {:.3} > {:.3}", iced.len(), r(&ha), r(&hb))); }
        }
        // The old cones: none may move with the switch, but for what the water and the ice do otherwise beside a young one.
        let still: Vec<f64> = (0..pb.len()).filter(|&i| years(i) >= 10_000.0 && !(culled && pb[i].kind == Some(EdificeKind::Cinder)) && round(&pb[i], &p, 1.0).iter().all(|c| zone[c.0] == 0)).map(|i| round(&pb[i], &p, 1.0).iter().map(|c| d[c.0].abs()).fold(0.0, f64::max)).collect();
        if !still.is_empty() { say("oldcones", format!("clear of the young ones {}; the most a cell of one moved: middle {:.0} m, 9 of 10 under {:.0} m, all under {:.0} m", still.len(), q(still.clone(), 0.5), q(still.clone(), 0.9), q(still, 1.0))); }
        // How much of its stamped height a young cone on land keeps in today's finished map, and in the new one, by kind.
        for kind in [EdificeKind::Cinder, EdificeKind::Strato, EdificeKind::Shield] {
            let on_land = |k: usize| { let c = round(&pb[k], &p, 1.3); c.iter().filter(|c| c.1 > 1.0 && off_after[c.0] > 0.0).count() * 10 > 9 * c.iter().filter(|c| c.1 > 1.0).count() };
            let v: Vec<(f64, f64, f64)> = rows.iter().copied().filter(|&k| pb[k].kind == Some(kind) && on_land(k)).map(|k| { let (g, s) = (stands(&off_after, k), stands(&off_before, k)); ((stands(&ha, k) - g) / (s - g), (stands(&hb, k) - g) / (s - g), stands(&hb, k) / (2000.0 * pb[k].r * p.map_width_km / gw as f64)) }).collect();
            if !v.is_empty() { let c = |f: &dyn Fn(&(f64, f64, f64)) -> f64| { let x: Vec<f64> = v.iter().map(f).collect(); format!("{:.2} {:.2} {:.2}", q(x.clone(), 0.1), q(x.clone(), 0.5), q(x, 0.9)) }; say("kept", format!("{kind:?} on land {}: share of the stamped height, p10 p50 p90: {} > {}", v.len(), c(&|v| v.0), c(&|v| v.1))); }
        }
        // The same for every scoria cone on land, old or young, in today's map: what its rise over the ground round it has lost since it was planned, as a share of its planned rise.
        let all: Vec<f64> = (0..pb.len()).filter(|&k| pb[k].kind == Some(EdificeKind::Cinder) && !culled && round(&pb[k], &p, 1.3).iter().all(|c| off_before[c.0] > 0.0)).map(|k| 1.0 + (stands(&ha, k) - stands(&off_before, k)) / (0.7 * pb[k].h * mpu)).collect();
        if !all.is_empty() { say("scoria", format!("{} on land, all ages: share of the planned height left today p10 {:.2} p50 {:.2} p90 {:.2}", all.len(), q(all.clone(), 0.1), q(all.clone(), 0.5), q(all, 0.9))); }
        let icy = ice_a.iter().filter(|v| **v > 5.0).count();
        say("icy", format!("cells the ice cut by over 5 m: {icy} ({:.4} of the land), most {:.0} m", icy as f64 / ha.iter().filter(|v| **v > 0.0).count() as f64, q(ice_a.clone(), 1.0)));
        // The rivers on them: cells in the inner seven tenths, and the deepest cut there after the cones stood (today: after the planned land).
        let inner: Vec<usize> = { let mut v: Vec<usize> = rows.iter().flat_map(|&k| round(&pb[k], &p, 0.7)).map(|c| c.0).filter(|&i| hb[i] > 0.0).collect(); v.sort(); v.dedup(); v };
        let chans = |ws: &WorldState| inner.iter().filter(|&&i| ws.channels.as_ref().unwrap().chan[i] != 0).count();
        let low = |x: &[f64], y: &[f64]| inner.iter().map(|&i| y[i] - x[i]).fold(0.0, f64::min);
        say("rivers", format!("land cells well up the cones {}; river cells there {} > {}; the most a cell there sank since the cones stood {:.0} > {:.0} m", inner.len(), chans(&a), chans(&b), low(&off_before, &ha), low(&on_after, &hb)));
        // 4. The ground K7 leaves: a pedestal or a moat under the cones, and land it puts under the sea.
        let under: Vec<f64> = rows.iter().map(|&k| stands(&off_after, k)).collect();
        let ringed = |k: usize| { let c: Vec<f64> = round(&pb[k], &p, 1.3).iter().filter(|c| c.1 > 1.0).map(|c| off_after[c.0]).collect(); c.iter().filter(|v| **v > 0.0).count() as f64 > 0.95 * c.len() as f64 };
        let drowned: usize = rows.iter().filter(|&&k| ringed(k)).map(|&k| round(&pb[k], &p, 1.0).iter().filter(|c| off_before[c.0] > 0.0 && off_after[c.0] <= 0.0).count()).sum();
        say("under", format!("ground under the cones over the ground round them p10 {:.0} p50 {:.0} p90 {:.0} m; cells under the sea there on cones inland {drowned}", q(under.clone(), 0.1), q(under.clone(), 0.5), q(under, 0.9)));
        // 5. Water and towns.
        let mut seen = vec![];
        for (name, ws, h) in [("off", &a, &ha), ("on", &b, &hb)] {
            let wb = lakes(&p, ws);
            let ch = ws.channels.as_ref().unwrap();
            let dry = (0..n).filter(|&s| ch.chan[s] != 0).filter(|&s| { let (mut i, mut k) = (s, 0); loop { if h[i] < 0.0 || wb[i] != 0 { break false; } let r = ch.recv[i]; if r < 0 { let (x, y) = (i % gw, i / gw); break !(y == 0 || y == gh - 1 || (!p.world && (x == 0 || x == gw - 1))); } i = r as usize; k += 1; if k > n { break true; } } }).count();
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, &p);
            let civ = compute_civilisation(ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            let at: Vec<usize> = civ.settlements.iter().map(|s| s.placement.y as usize * gw + s.placement.x as usize).collect();
            let wet = at.iter().filter(|&&i| h[i] < 0.0 || wb[i] != 0).count();
            let slope = at.iter().filter(|&&i| rows.iter().any(|&k| round(&pb[k], &p, 0.9).iter().any(|c| c.0 == i))).count();
            let on_cone = |t: &dyn Fn(usize) -> bool| (0..n).filter(|&i| zone[i] == 2 && t(i)).count();
            say(name, format!("rivers {} dry {dry}, on the cones {}; lake cells {}, on the cones {}; land {}; towns {} wet {wet}, on a young cone {slope}; people {}", ch.chan.iter().filter(|&&c| c != 0).count(), on_cone(&|i| ch.chan[i] != 0), wb.iter().filter(|&&c| c == 2).count(), on_cone(&|i| wb[i] == 2), h.iter().filter(|v| **v >= 0.0).count(), at.len(), civ.settlements.iter().map(|s| u64::from(s.pop)).sum::<u64>()));
            if name == "on" { let old: &Vec<usize> = &seen.last().map(|s: &(Vec<u8>, Vec<usize>)| s.1.clone()).unwrap(); let new: Vec<String> = at.iter().filter(|&&i| rows.iter().any(|&k| round(&pb[k], &p, 0.9).iter().any(|c| c.0 == i)) && !old.iter().any(|&o| ((o % gw) as f64 - (i % gw) as f64).hypot((o / gw) as f64 - (i / gw) as f64) < 4.0)).map(|&i| format!("({},{}) {:.0} m, {}, was {:.0} m", i % gw, i / gw, hb[i], who(i), ha[i])).collect(); if !new.is_empty() { say("newtown", new.join("; ")); } }
            seen.push((wb, at));
        }
        // A lake of the old map, away from the cones, that is gone; and the towns that stand where one stood.
        let gone = (0..n).filter(|&i| zone[i] == 0 && seen[0].0[i] == 2 && seen[1].0[i] != 2).count();
        let stayed = seen[1].1.iter().filter(|i| seen[0].1.contains(i)).count();
        say("moved", format!("lake cells away from the cones gone {gone}, come {}; towns in the same cell {stayed} of {}; coast cells: land to sea {}, sea to land {}", (0..n).filter(|&i| zone[i] == 0 && seen[0].0[i] != 2 && seen[1].0[i] == 2).count(), seen[1].1.len(), (0..n).filter(|&i| ha[i] >= 0.0 && hb[i] < 0.0).count(), (0..n).filter(|&i| ha[i] < 0.0 && hb[i] >= 0.0).count()));
        // 6. The rock: where a young cone is the top rock, the lava is as thick as the height K8 added. And 7. the date line.
        let col = b.geology.column().unwrap();
        let rock: Vec<usize> = sb.iter().find(|x| x.0 == "rock").unwrap().1.iter().map(|&v| v as usize).collect();
        let off = rock.iter().filter(|&&i| on_after[i] > on_before[i]).map(|&i| ((f64::from(col.contact[i]) - a.sea_level) * mpu - on_before[i]).abs()).fold(0.0, f64::max);
        say("rock", format!("cells of young lava {}; of them covered by none {}; the lava's floor off the ground it was laid on by at most {off:.2} m", rock.len(), rock.iter().filter(|&&i| on_after[i] <= on_before[i]).count()));
        if p.world {
            let t: Vec<f64> = (0..n).map(|i| on_after[i] - on_before[i]).collect();
            let jump = |x: usize| (0..gh).map(|y| (t[y * gw + x] - t[y * gw + (x + 1) % gw]).abs()).fold(0.0, f64::max);
            say("seam", format!("young cones over the date line {across}; the greatest step of the laid height between two columns: over the line {:.0} m, elsewhere {:.0} m", jump(gw - 1), (0..gw - 1).map(jump).fold(0.0, f64::max)));
        }
    }
}
