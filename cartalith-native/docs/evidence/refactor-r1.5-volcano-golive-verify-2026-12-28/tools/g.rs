//! The independent check of the go-live (branch r1.5-volcano-groups at fd91b2c98): the crater mend, the crater rule's distances, acid lakes and lava in lakes,
//! on 50 worlds of the checker's own. `wire.py` puts it into cartalith-godot's library tests, in a tree of its own.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::{edifice_pits::{G_SEEN, G_SUB, G_WIDE}, volcano_attr::{activity, crater_t, summit_zone_t, zones, Activity, VolcanoIndex}, EdificeKind, PlacedEdifice};
use std::sync::atomic::Ordering::SeqCst;

/// seed, km, planet, archetype, cells wide, volcanoes asked for (0: the app's own number). None of the seeds stands in an earlier check.
fn rows() -> Vec<(i32, f64, bool, &'static str, usize, i32)> {
    let mut v = vec![];
    for i in 0..14 { v.push((61_000 + 37 * i, [300.0, 500.0, 800.0, 800.0, 1200.0, 2000.0, 3000.0][i as usize % 7], false, "classic", 1024, 0)); }
    for i in 0..14 { v.push((62_000 + 41 * i, [250.0, 400.0, 600.0, 800.0, 1000.0, 1500.0, 2500.0][i as usize % 7], false, "volcanic", 1024, 0)); }
    for i in 0..10 { v.push((63_000 + 43 * i, [500.0, 800.0, 1400.0][i as usize % 3], false, ["archipelago", "rift", "earth", "supercontinent"][i as usize % 4], 1024, 0)); }
    for i in 0..8 { v.push((64_000 + 47 * i, [40_075.0, 20_000.0, 10_000.0, 5_000.0][i as usize % 4], true, ["volcanic", "earth", "classic", "archipelago"][(i / 2) as usize % 4], 1024, 0)); }
    for i in 0..4 { v.push((65_000 + 53 * i, 800.0, false, ["volcanic", "archipelago"][i as usize % 2], 2048, 0)); }
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    v.retain(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string()));
    v
}
/// `today`: the four generation switches off. Otherwise nothing is set by hand: what is on is what the app's defaults switch on.
fn world(w: &(i32, f64, bool, &'static str, usize, i32), today: bool) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.0, w.1, w.4, reference_grid_h(w.4, w.2));
    (p.world, p.use_gpu) = (w.2, false);
    if let Some((_, k)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { p.world_structure.enabled = false; }
    if w.5 > 0 { p.volc.count = w.5; }
    if today { (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (false, false, false, false); }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn nb8(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v = vec![];
    for dy in -1..=1i64 { for dx in -1..=1i64 { let yy = y + dy; if (dx, dy) == (0, 0) || yy < 0 || yy >= gh as i64 { continue; }
        let xx = if wrap { (x + dx).rem_euclid(gw as i64) } else if x + dx < 0 || x + dx >= gw as i64 { continue } else { x + dx }; v.push(yy as usize * gw + xx as usize); } }
    v
}
fn dist(e: &PlacedEdifice, x: f64, y: f64, gw: usize, wrap: bool) -> f64 { let d = x - e.cx; let d = if wrap { d - gw as f64 * (d / gw as f64).round() } else { d }; (d * d + (y - e.cy).powi(2)).sqrt() }
fn stamped(e: &PlacedEdifice, km: f64) -> bool { matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) || (e.kind == Some(EdificeKind::Cinder) && !cartalith_terrain::cinder_floor_culled(km)) }
fn living(e: &PlacedEdifice, km: f64) -> bool { stamped(e, km) && activity(e) == Activity::Active }

/// The mend. Arms: today (four off), on (as the app ships), wide (on, the step over the whole summit zone as before the mend), none (on, no step).
#[test]
#[ignore]
fn mend() { // V_ARMS: sub = as "on" with the step lifting closed pools under the sea level too
    let mut sum: std::collections::BTreeMap<String, f64> = Default::default(); let mut add = |k: String, v: f64| *sum.entry(k).or_default() += v;
    for w in rows() {
        let mut line = format!("\nM|{} {} {} km {}", w.0, w.3, w.1, if w.2 { "planet" } else { "" });
        for arm in std::env::var("V_ARMS").unwrap_or("today,on,wide,none".into()).split(',') {
            let mut p = world(&w, arm == "today"); if arm == "none" { p.volc.dry_active_craters = false; } G_WIDE.store(arm == "wide", SeqCst); G_SUB.store(arm == "sub", SeqCst); *G_SEEN.lock().unwrap() = None;
            let ws = generate_terrain(&p); G_WIDE.store(false, SeqCst); G_SUB.store(false, SeqCst);
            let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - ws.sea_level); let h: Vec<f64> = ws.field.iter().map(|&v| (f64::from(v) - ws.sea_level) * u).collect();
            let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec()); let alive: Vec<&PlacedEdifice> = vt.iter().filter(|e| living(e, km)).collect(); let idx = VolcanoIndex::round(&vt, gw, gh, |_| p.world);
            let lakes = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
            // What the step did, on the ground it got.
            let (mut raised, mut beyond, mut most, mut wall, mut flat) = (0, 0, 0f64, 0, 0);
            if let Some((b, a)) = G_SEEN.lock().unwrap().take() { let m = |f: &[f32], i: usize| (f64::from(f[i]) - ws.sea_level) * u;
                for i in 0..n { if a[i] == b[i] { continue; } raised += 1; most = most.max(m(&a, i) - m(&b, i));
                    if !alive.iter().any(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) < (zones(e).unwrap().1 * 1.25 * e.r).max(0.7072)) { beyond += 1; }
                    // A wall the step made: a raised cell over 100 m above a neighbour it was not over 100 m above before.
                    for j in nb8(i, gw, gh, p.world) { if m(&a, i) - m(&a, j) > 100.0 && m(&b, i) - m(&b, j) <= 100.0 { wall += 1; } }
                    if nb8(i, gw, gh, p.world).iter().filter(|&&j| a[j] != b[j] && (m(&a, j) - m(&a, i)).abs() < 1.0).count() >= 5 { flat += 1; } } }
            // The finished map: lakes in living craters, by the volcano that owns the cell and by plain distance to the vent.
            let own = (0..n).filter(|&i| lakes[i] == 2 && idx.winner_at((i % gw) as f64, (i / gw) as f64).is_some_and(|e| living(e.edifice, km) && e.t < crater_t(e.edifice).unwrap())).count();
            let near = (0..n).filter(|&i| lakes[i] == 2 && alive.iter().any(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) < (zones(e).unwrap().1 * e.r).max(0.7072))).count();
            // The slope round a living crater, from the crater to two cells beyond the summit zone: lakes, pits over 5 m, steps over 300 m, rivers that climb over 50 m.
            let mut z = [0usize; 5]; let mut seen = vec![false; n];
            for e in &alive { let (a, b) = (crater_t(e).unwrap() * e.r, summit_zone_t(e).unwrap() * e.r + 2.0); let k = b.ceil() as i64;
                for y in (e.cy as i64 - k).max(0)..=(e.cy as i64 + k).min(gh as i64 - 1) { for at in e.cx as i64 - k..=e.cx as i64 + k + 1 { let x = if p.world { at.rem_euclid(gw as i64) } else if at < 0 || at >= gw as i64 { continue } else { at };
                    let i = y as usize * gw + x as usize; let d = dist(e, x as f64, y as f64, gw, p.world); if seen[i] || d < a || d > b || h[i] <= 0.0 { continue; } seen[i] = true; z[0] += 1;
                    let ns = nb8(i, gw, gh, p.world); z[1] += usize::from(lakes[i] == 2); z[2] += usize::from(ns.iter().all(|&j| h[j] > h[i] + 5.0)); z[3] += ns.iter().filter(|&&j| h[i] - h[j] > 300.0).count();
                    if let Some(c) = &ws.channels { if c.chan[i] != 0 && c.recv[i] >= 0 && lakes[i] != 2 && lakes[c.recv[i] as usize] != 2 { z[4] += usize::from(h[c.recv[i] as usize] - h[i] > 50.0); } } } } }
            line += &format!("|{arm}: living {} raised {raised} beyond {beyond} most {most:.0} m walls {wall} flat {flat} lakes in crater {own}/{near} ring {z:?}", alive.len());
            for (k, v) in [("living", alive.len()), ("raised", raised), ("raised beyond the crater", beyond), ("walls", wall), ("flat", flat), ("lake cells in a living crater, by owner", own), ("the same by distance to the rim", near), ("ring cells", z[0]), ("ring lakes", z[1]), ("ring pits", z[2]), ("ring steps", z[3]), ("ring climbs", z[4]), ("worlds with a raised cell", usize::from(raised > 0)), ("worlds with a lake in a living crater", usize::from(own + near > 0))] { add(format!("{k} | {arm}"), v as f64); }
        }
        println!("{line}");
    }
    for (k, v) in sum { println!("\nMS|{k}|{v}"); }
}

/// The crater rule: whether `js_hypot` and std's `hypot` bar the same cells; settlements beside a living crater as shipped. Acid lakes and lava in lakes, today and on.
#[test]
#[ignore]
fn rest() {
    let mut sum: std::collections::BTreeMap<String, f64> = Default::default(); let mut add = |k: String, v: f64| *sum.entry(k).or_default() += v;
    for w in rows() { for today in [true, false] {
        let arm = if today { "today" } else { "on" }; let p = world(&w, today); let ws = generate_terrain(&p); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64);
        let (o, wi) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        let c = compute_civilisation(&ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wi), None, p.lake_balance, p.lake_inflow_fill);
        let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        // Hypot against hypot, at every cell a zone could reach.
        let (mut differ, mut asked) = (0, 0);
        for e in &vt { let Some((_, rim)) = zones(e) else { continue }; let rim = rim * e.r; for reach in [rim, rim + (4.0 / km).min((e.r - rim) * 0.5)] { let k = reach.ceil() as i64 + 1;
            for y in (e.cy as i64 - k).max(0)..=(e.cy as i64 + k).min(gh as i64 - 1) { for x in e.cx as i64 - k..=e.cx as i64 + k { let (a, b) = (x as f64 - e.cx, y as f64 - e.cy); asked += 1; differ += usize::from((a.hypot(b) > reach) != (cartalith_jsmath::js_hypot(a, b) > reach)); } } } }
        let beside = c.settlements.iter().filter(|s| vt.iter().any(|e| stamped(e, km) && activity(e) != Activity::Extinct && { let rim = zones(e).unwrap().1 * e.r; dist(e, s.placement.x as f64, s.placement.y as f64, gw, p.world) <= rim + (4.0 / km).min((e.r - rim) * 0.5) })).count();
        // Lakes that Satellite relief draws acid, as the map classes its water; in the crater or not; and how far the colour moves.
        let mut a = render::TerrainAppearance::for_tier(render::QualityTier::Quality).with_look(render::LOOK_SATELLITE); a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a.npr.sea_floor = ws.sea_floor_settled;
        let idx = render::volcano_index_for(&vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, p.world.then_some(&ws.volcanic_field[..]));
        let base = render::lake_color_depth(&a, render::lake_depth_for(&a, None), 0.5, 0.5, 1.0); let (mut inn, mut out, mut far, mut worst) = (0usize, 0usize, 0f64, 0f64); let mut bodies = std::collections::BTreeMap::<u32, usize>::new();
        for i in 0..n { if c.water_bodies[i] != 2 { continue; } let (x, y) = ((i % gw) as f64, (i / gw) as f64); let t = render::volcano_look::crater_lake(&idx, x, y, km, km, base, 1.0); if t == base { continue; }
            let d = ((t.0 - base.0).powi(2) + (t.1 - base.1).powi(2) + (t.2 - base.2).powi(2)).sqrt(); let e = idx.winner_at(x, y).unwrap();
            if e.t < crater_t(e.edifice).unwrap() { inn += 1; } else { out += 1; far += d; worst = worst.max(d); *bodies.entry(e.index as u32).or_default() += 1; } }
        let lakes = c.water_bodies.iter().filter(|&&v| v == 2).count();
        // Flows with a part in a lake.
        let (mut flows, mut inlake, mut len_in) = (0, 0, 0f64);
        if let Some(f) = idx.lava_flows() { for l in f.flows() { flows += 1; let mut hit = false; for s in l.pts.windows(2) { let (dx, dy) = (f64::from(s[1].x - s[0].x), f64::from(s[1].y - s[0].y)); let d = (dx * dx + dy * dy).sqrt(); let k = (d / 0.1).ceil().max(1.0) as usize;
            for j in 0..k { let q = (j as f64 + 0.5) / k as f64; let (x, y) = (f64::from(s[0].x) + dx * q, f64::from(s[0].y) + dy * q); if c.water_bodies[(y.round().max(0.0) as usize).min(gh - 1) * gw + (x.round().max(0.0) as usize).min(gw - 1)] == 2 { hit = true; len_in += d / k as f64 * km; } } } inlake += usize::from(hit); } }
        println!("\nR|{} {} {} km|{arm}|volcanoes {}|hypot differs {differ} of {asked}|settlements {} beside a living crater {beside}|lake cells {lakes}, acid in a crater {inn}, acid outside {out} ({:.1} km2, {:.4} % of the map) on {} volcanoes, colour moves {:.0} mean {worst:.0} most|flows {flows}, in a lake {inlake}, {len_in:.1} km", w.0, w.3, w.1, vt.len(), c.settlements.len(), out as f64 * km * km, 100.0 * out as f64 / n as f64, bodies.len(), far / out.max(1) as f64);
        for (k, v) in [("hypot differs", differ), ("hypot asked", asked), ("settlements", c.settlements.len()), ("settlements beside a living crater", beside), ("lake cells", lakes), ("acid in a crater", inn), ("acid outside", out), ("worlds with acid outside", usize::from(out > 0)), ("worlds with over 0.01 % acid outside", usize::from(out * 10_000 > n)), ("volcanoes with acid outside", bodies.len()), ("flows", flows), ("flows in a lake", inlake), ("worlds with a flow in a lake", usize::from(inlake > 0))] { add(format!("{k} | {arm}"), v as f64); }
        add(format!("km of flow in a lake | {arm}"), len_in);
    } }
    for (k, v) in sum { println!("\nRS|{k}|{v}"); }
}

/// Each lake cell in a living crater as shipped: whose, how high, what the step did with it; and the same worlds with the step lifting closed pools under the sea level too
/// (`G_SUB`: the condition `field[i] >= sea_level` left out; the open sea's pool level is its own bed, so the step cannot lift it).
#[test]
#[ignore]
fn detail() {
    for w in rows() { for (arm, today, sub) in [("today", true, false), ("on", false, false), ("on, closed pools under the sea too", false, true)] {
        let p = world(&w, today); G_SUB.store(sub, SeqCst); *G_SEEN.lock().unwrap() = None; let ws = generate_terrain(&p); G_SUB.store(false, SeqCst); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64);
        let u = p.peak_m / (1.0 - ws.sea_level); let m = |v: f32| (f64::from(v) - ws.sea_level) * u; let (b, a) = G_SEEN.lock().unwrap().take().unwrap_or_default();
        let (o, wi) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        let c = compute_civilisation(&ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wi), None, p.lake_balance, p.lake_inflow_fill);
        let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec()); let idx = VolcanoIndex::round(&vt, gw, gh, |_| p.world);
        let raw = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
        let hit = |c: &[u8]| -> Vec<usize> { (0..n).filter(|&i| c[i] == 2 && idx.winner_at((i % gw) as f64, (i / gw) as f64).is_some_and(|e| living(e.edifice, km) && e.t < crater_t(e.edifice).unwrap())).collect() };
        let (r, d) = (hit(&raw), hit(&c.water_bodies)); let under = |v: &[usize]| v.iter().filter(|&&i| f64::from(ws.field[i]) < ws.sea_level).count();
        println!("\nD|{} {} {} km|{arm}|lake cells in living craters: by the ground alone {} ({} under the sea level), on the map as the app draws it {} ({} under)|cells lifted {}", w.0, w.3, w.1, r.len(), under(&r), d.len(), under(&d), (0..b.len()).filter(|&i| a[i] != b[i]).count());
        let mut per = std::collections::BTreeMap::<usize, Vec<usize>>::new(); for &i in &r { per.entry(idx.winner_at((i % gw) as f64, (i / gw) as f64).unwrap().index as usize).or_default().push(i); }
        for (k, v) in per { let e = &vt[k]; let (rim, _) = (zones(e).unwrap().1 * e.r, 0);
            let mut body = std::collections::HashSet::from([v[0]]); let mut q = vec![v[0]]; while let Some(i) = q.pop() { for j in nb8(i, gw, gh, p.world) { if raw[j] == 2 && body.insert(j) { q.push(j); } } }
            println!("\nDV|{}|{arm}|volcano {k} {:?} {:.0} years, radius {:.1} cells ({:.1} km), rim {rim:.2} cells, at {:.0},{:.0}|{} lake cells in its crater, ground {:.0} to {:.0} m, before the step {:.0} to {:.0} m|the lake is {} cells|the summit's highest cell {:.0} m", w.0, e.kind.unwrap(), e.years.unwrap_or(f64::NAN), e.r, e.r * km, e.cx, e.cy, v.len(),
                v.iter().map(|&i| m(ws.field[i])).fold(f64::MAX, f64::min), v.iter().map(|&i| m(ws.field[i])).fold(f64::MIN, f64::max), v.iter().map(|&i| m(b[i])).fold(f64::MAX, f64::min), v.iter().map(|&i| m(b[i])).fold(f64::MIN, f64::max), body.len(),
                (0..n).filter(|&i| dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) < e.r * 0.4).map(|i| m(ws.field[i])).fold(f64::MIN, f64::max)); }
    } }
}

/// Lava that comes out of a lake again: what is seen of "a flow does not end at a lake", as the lake itself hides the lava on it. Lakes by the ground alone (no civilisation, for speed).
#[test]
#[ignore]
fn far_side() {
    let mut sum: std::collections::BTreeMap<String, f64> = Default::default();
    for w in rows() { for today in [true, false] {
        let arm = if today { "today" } else { "on" }; let p = world(&w, today); let ws = generate_terrain(&p); let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        let wb = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification;
        let mut a = render::TerrainAppearance::for_tier(render::QualityTier::Quality).with_look(render::LOOK_SATELLITE); a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a.npr.sea_floor = ws.sea_floor_settled;
        let idx = render::volcano_index_for(&vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, p.world.then_some(&ws.volcanic_field[..])); let (mut flows, mut into, mut out, mut most, mut all) = (0, 0, 0, 0f64, 0f64);
        if let Some(f) = idx.lava_flows() { for l in f.flows() { flows += 1; let (mut wet, mut dry) = (false, 0f64);
            for s in l.pts.windows(2) { let (dx, dy) = (f64::from(s[1].x - s[0].x), f64::from(s[1].y - s[0].y)); let d = (dx * dx + dy * dy).sqrt(); let k = (d / 0.1).ceil().max(1.0) as usize;
                for j in 0..k { let q = (j as f64 + 0.5) / k as f64; let (x, y) = (f64::from(s[0].x) + dx * q, f64::from(s[0].y) + dy * q); match wb[(y.round().max(0.0) as usize).min(gh - 1) * gw + (x.round().max(0.0) as usize).min(gw - 1)] { 2 => wet = true, 0 if wet => dry += d / k as f64, _ => {} } } }
            into += usize::from(wet); if dry >= 1.0 { out += 1; most = most.max(dry * km); all += dry * km; } } }
        println!("\nF|{} {} {} km|{arm}|flows {flows}, into a lake {into}, out of it again for a cell or more {out}, {all:.1} km of lava beyond a lake, {most:.1} km the longest", w.0, w.3, w.1);
        for (k, v) in [("flows", flows as f64), ("into a lake", into as f64), ("out again", out as f64), ("km beyond a lake", all), ("worlds with one", f64::from(u8::from(out > 0)))] { *sum.entry(format!("{k} | {arm}")).or_default() += v; }
    } }
    for (k, v) in sum { println!("\nFS|{k}|{v}"); }
}
