//! OG-11b/c's independent check: my own measuring module, wired into `cartalith-godot`'s tests by `wire.py` for scratch builds only. `OGV_OLD` (a scratch
//! patch in `stages/late.rs`) gives the repairs their old behaviour while `seam_fit` stays on, so that the rows alone are compared.
#![allow(dead_code)]
use cartalith_engine::{WorldParams, WorldState};
use cartalith_terrain::edifice_pits::EdificeFrame;
use cartalith_terrain::open_sea::open_sea;
use cartalith_terrain::volcano_attr as va;
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

/// World `n` of my own list, at the app's settings: planets (`km` 0) with 14 to 44 plates, or regions; six kinds of world in turn; seeds no other lane used.
fn world(n: usize, gw: usize, km: f64) -> WorldParams {
    let planet = km == 0.0;
    let gh = if planet { gw / 2 } else { crate::reference_grid_h(gw, false) };
    let mut p = crate::with_call_args(crate::params::defaults(), 910_007 + 6_101 * n as i32, if planet { 40_075.0 } else { km }, gw, gh);
    (p.world, p.use_gpu) = (planet, false);
    if planet { p.tect.plates = 14 + n * 7 % 31 }
    let names: Vec<&str> = crate::ARCHETYPES.iter().map(|(n, _)| *n).collect();
    if n % 3 != 0 {
        p.world_structure = crate::archetype_knobs_str(names[n % names.len()]).expect("archetype");
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn causal(p: &mut WorldParams) { (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (true, true, true) }
/// SAFETY of every `set_var` here: one test thread; the patched stages read it on this thread.
fn old(on: bool) { unsafe { if on { std::env::set_var("OGV_OLD", "1") } else { std::env::remove_var("OGV_OLD") } } }

/// The rule written again from its sentence: a sea (cells under the level joined along an edge) is open when it touches the map's edge, or is the largest, the first of two.
fn mine(f: &[f32], sea: f64, gw: usize, gh: usize, wrap: bool, largest: bool) -> Vec<bool> {
    let mut id = vec![usize::MAX; gw * gh];
    let mut seas: Vec<(usize, bool)> = Vec::new();
    for s in 0..gw * gh {
        if f64::from(f[s]) >= sea || id[s] != usize::MAX { continue }
        let (k, mut st) = (seas.len(), vec![(s % gw, s / gw)]);
        seas.push((0, false));
        id[s] = k;
        while let Some((x, y)) = st.pop() {
            seas[k].0 += 1;
            seas[k].1 |= y == 0 || y == gh - 1 || (!wrap && (x == 0 || x == gw - 1));
            let mut go = |x: usize, y: usize| if f64::from(f[y * gw + x]) < sea && id[y * gw + x] == usize::MAX { id[y * gw + x] = k; st.push((x, y)) };
            if x > 0 { go(x - 1, y) } else if wrap { go(gw - 1, y) }
            if x < gw - 1 { go(x + 1, y) } else if wrap { go(0, y) }
            if y > 0 { go(x, y - 1) }
            if y < gh - 1 { go(x, y + 1) }
        }
    }
    let top = seas.iter().map(|s| s.0).max().unwrap_or(0);
    let first = seas.iter().position(|s| s.0 == top);
    id.iter().map(|&k| k != usize::MAX && (seas[k].1 || (largest && Some(k) == first))).collect()
}

/// **Seas of my own making**, and 400 rough ones. On a planet also against the water map: its ocean must be open, and what is open and no ocean must touch a pole.
#[test]
#[ignore = "a measurement"]
fn seas() {
    let (gw, gh) = (40usize, 20usize);
    type Sea = fn(i64, i64) -> bool;
    let maps: Vec<(&str, Sea)> = vec![
        ("two oceans, both off the poles", |x, y| (4..12).contains(&y) && (3..15).contains(&x) || (6..15).contains(&y) && (22..36).contains(&x)),
        ("an ocean that misses the poles", |_, y| (5..14).contains(&y)),
        ("an inland sea larger than the ocean at the pole", |x, y| y < 2 && (5..15).contains(&x) || (8..16).contains(&y) && (10..30).contains(&x)),
        ("an ocean joined only over the date line, a larger one if it were not", |x, y| (5..12).contains(&y) && !(9..30).contains(&x) || (14..18).contains(&y) && (12..28).contains(&x)),
        ("two seas that touch at a corner, both off the poles", |x, y| (4..8).contains(&y) && (4..12).contains(&x) || (8..12).contains(&y) && (12..18).contains(&x)),
        ("two seas that touch at a corner over the date line", |x, y| (4..8).contains(&y) && (32..40).contains(&x) || (8..12).contains(&y) && (0..7).contains(&x)),
        ("no sea", |_, _| false),
        ("all sea", |_, _| true),
        ("one cell of land", |x, y| (x, y) != (20, 10)),
        ("one cell of sea", |x, y| (x, y) == (0, 10)),
    ];
    let mut bad = 0;
    let mut look = |name: String, f: &[f32], print: bool| {
        for (wrap, largest) in [(true, true), (true, false), (false, false), (false, true)] {
            let got = open_sea(f, 0.42, gw, gh, wrap, largest);
            let same = got == mine(f, 0.42, gw, gh, wrap, largest);
            bad += usize::from(!same);
            let mut more = String::new();
            if wrap && largest {
                let w = cartalith_civ::build_water_bodies(f, gw, gh, 0.42, true, None).classification;
                let under = |i: usize| f[i] < 0.42;
                let shut = (0..gw * gh).filter(|&i| under(i) && w[i] == 1 && !got[i]).count();
                let polar = (0..gw * gh).filter(|&i| under(i) && w[i] != 1 && got[i]).count();
                let pole = mine(f, 0.42, gw, gh, true, false);
                let stray = (0..gw * gh).filter(|&i| under(i) && w[i] != 1 && got[i] && !pole[i]).count();
                bad += shut + stray;
                more = format!("|the water map's ocean not open {shut}, open and no ocean {polar}, of them off the poles {stray}");
            }
            if print { println!("SEA|{name}|wrap {wrap} largest {largest}|under the level {}, open {}|as my own rule {same}{more}", f.iter().filter(|&&v| v < 0.42).count(), got.iter().filter(|&&o| o).count()); }
        }
    };
    for (name, sea) in &maps {
        let f: Vec<f32> = (0..gw * gh).map(|i| if sea((i % gw) as i64, (i / gw) as i64) { 0.3 } else { 0.6 }).collect();
        look(name.to_string(), &f, true);
    }
    let mut h = 77u32;
    for k in 0..400 {
        let share = 0.2 + 0.0015 * k as f32;
        let f: Vec<f32> = (0..gw * gh).map(|_| { h = h.wrapping_mul(1_664_525).wrapping_add(1_013_904_223); if (h >> 8) as f32 / 16_777_216.0 < share { 0.3 } else { 0.6 } }).collect();
        look(format!("rough {k}"), &f, false);
    }
    println!("SEA|400 rough maps and the ten above|answers unlike my own rule or the water map: {bad}");
}

fn civ(ws: &WorldState, p: &WorldParams) -> crate::CivData {
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    crate::compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// **What the two rows move**: `OGV_N` planets and `OGV_R` regions, `OGV_GW` cells wide. `OGV_CAUSAL=1` in the new order with both ages. `OGV_LAND` the land's share, `OGV_KM` another width.
#[test]
#[ignore = "a measurement"]
fn fifty() {
    let (gw, new) = (env("OGV_GW", 2048), env("OGV_CAUSAL", 1) == 1);
    let mut tot = [[0usize; 8]; 2];
    for n in 0..env("OGV_N", 25) + env("OGV_R", 25) {
        let planet = n < env("OGV_N", 25);
        let mut p = world(n, gw, if planet { 0.0 } else { [300.0, 600.0, 800.0, 1500.0, 3500.0][n % 5] });
        if let Ok(l) = std::env::var("OGV_LAND") { (p.world_structure.enabled, p.world_structure.continentality) = (true, l.parse().unwrap()) }
        if let Ok(k) = std::env::var("OGV_KM") { p.map_width_km = k.parse().unwrap() }
        cartalith_engine::resolve_peak(&mut p);
        if new { causal(&mut p) }
        p.seam_fit = planet;
        let made = |o: bool| { let mut q = p.clone(); q.largest_sea_open = !o; old(o); let ws = cartalith_engine::generate_terrain(&q); old(false); ws };
        let (a, b) = (made(true), made(false));
        let gh = p.gh;
        let m = p.peak_m / (1.0 - a.sea_level);
        let d = |i: usize| f64::from((a.field[i] - b.field[i]).abs()) * m;
        let moved: Vec<usize> = (0..gw * gh).filter(|&i| a.field[i] != b.field[i]).collect();
        let most = moved.iter().copied().max_by(|&x, &y| d(x).total_cmp(&d(y))).unwrap_or(0);
        let far = moved.iter().filter(|&&i| planet && (i % gw).min(gw - 1 - i % gw) > 40).count();
        let vol = moved.iter().filter(|&&i| b.volcanic_field[i] > 0.0).count();
        let wb = |w: &WorldState| cartalith_civ::build_water_bodies(&w.field, gw, gh, w.sea_level, planet, Some(&w.rainfall)).classification;
        let (wa, wb) = (wb(&a), wb(&b));
        let ocean = |w: &[u8]| w.iter().filter(|&&c| c == 1).count();
        let lake = |w: &[u8]| w.iter().filter(|&&c| c == 2).count();
        let sunk = |w: &WorldState| w.field.iter().filter(|&&v| f64::from(v) < w.sea_level).count();
        let other = wa.iter().zip(&wb).filter(|(x, y)| x != y).count();
        let rule = open_sea(&a.field, a.sea_level, gw, gh, false, false).iter().zip(&open_sea(&a.field, a.sea_level, gw, gh, planet, true)).filter(|(x, y)| x != y).count();
        let towns = if moved.is_empty() { String::from("not asked") } else {
            let (ca, cb) = (civ(&a, &p), civ(&b, &p));
            let key = |s: &cartalith_civ::NamedSettlement| (s.placement.x, s.placement.y, s.name.clone());
            format!("{} > {}, the same place and name {}", ca.settlements.len(), cb.settlements.len(), ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| key(q) == key(s))).count())
        };
        println!("FIFTY|{n}|{}|{:.0} km|sea rule differs on {rule}|cells moved {}, over 1 m {}, far from the line {far}, on volcanoes {vol}, most {:.1} m at {},{}|water map cells changed {other}: ocean {} > {}, lake {} > {}|under the sea level {} > {}|towns {towns}|not finite {}", if planet { "planet" } else { "region" }, p.map_width_km,
            moved.len(), moved.iter().filter(|&&i| d(i) > 1.0).count(), d(most), most % gw, most / gw, ocean(&wa), ocean(&wb), lake(&wa), lake(&wb), sunk(&a), sunk(&b), b.field.iter().filter(|v| !v.is_finite()).count());
        let t = &mut tot[usize::from(!planet)];
        for (k, v) in [1, usize::from(!moved.is_empty()), moved.len(), usize::from(other > 0), other, lake(&wa), lake(&wb), usize::from(rule > 0)].into_iter().enumerate() { t[k] += v }
    }
    for (k, t) in ["planets", "regions"].iter().zip(tot) { println!("FIFTYSUM|{k}|new order and ages {new}|worlds {}, moved {}, cells {}|water map changed on {}, cells {}|lake cells {} > {}|the sea rule differs on {}", t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7]); }
}

/// The builder's world whose one cell moves 1 048 m: a planet 2 400 km round, seed 50538, volcanic, today's settings in the new order. The ground before and after the breach, both ways, and after the whole run.
#[test]
#[ignore = "a measurement"]
fn cell() {
    let gw = env("OGV_GW", 1024);
    for ages in [false, true] {
        let mut p = crate::with_call_args(crate::params::defaults(), 50_538, 40_075.0, gw, gw / 2);
        (p.world, p.use_gpu, p.tect.plates) = (true, false, 36);
        p.world_structure = crate::archetype_knobs_str("volcanic").unwrap();
        cartalith_engine::apply_world_structure_derivation(&mut p);
        p.map_width_km = 2400.0;
        if let Ok(l) = std::env::var("OGV_LAND") { (p.world_structure.enabled, p.world_structure.continentality) = (true, l.parse().unwrap()) }
        cartalith_engine::resolve_peak(&mut p);
        (p.causal_tail, p.seam_fit, p.crater.own_age, p.volc.age_weathering) = (true, true, ages, ages);
        println!("LOOK|== ages {ages}");
        let made = |o: bool| { old(o); let ws = cartalith_engine::generate_terrain(&p); old(false); ws };
        let (a, b) = (made(true), made(false));
        let m = p.peak_m / (1.0 - a.sea_level);
        let mut l: Vec<(f64, usize)> = (0..a.field.len()).filter(|&i| a.field[i] != b.field[i]).map(|i| (f64::from(b.field[i] - a.field[i]) * m, i)).collect();
        l.sort_by(|x, y| y.0.abs().total_cmp(&x.0.abs()));
        println!("LOOK|moved {}|{}", l.len(), l.iter().take(14).map(|(d, i)| format!("{:+.0} m at {},{}", d, i % gw, i / gw)).collect::<Vec<_>>().join("; "));
        if l.is_empty() { continue }
        let (y, chan) = (env("OGV_Y", 251), |w: &WorldState, i: usize| w.channels.as_ref().is_some_and(|c| c.chan[i] != 0));
        for (what, w) in [("finished, old", &a), ("finished, new", &b)] {
            println!("LOOK|{what}");
            for yy in y - 5..=y + 5 { println!("LOOK|{yy}|{}", (-6i64..=8).map(|q| { let i = yy * gw + q.rem_euclid(gw as i64) as usize; format!("{:>6.0}{} ", (f64::from(w.field[i]) - w.sea_level) * m, if chan(w, i) { "r" } else { " " }) }).collect::<String>()); }
        }
    }
}

/// **The tiles ask the volcano's own marks.** Worlds made with the switch off and on, as made, turned and reopened: how many volcanoes over the edge the frame finds as one or as two, and, for the
/// worlds a user has today, whether the frame is the one of before (`wrap` false).
#[test]
#[ignore = "a measurement"]
fn frames() {
    let gw = env("OGV_GW", 512);
    let small = env("OGV_SMALL", 1) == 1;
    // The question the tiles ask (`LodSnapshot::build`), copied.
    let asks = |w: &WorldState| w.volcanoes.iter().flat_map(|v| v.iter()).any(|e| va::stands_over_the_line(e, &w.volcanic_field, gw));
    for (fit, aged) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut t = [0usize; 12];
        for n in 0..env("OGV_N", 40) {
            let mut p = world(n, gw, 0.0);
            if small { (p.map_width_km, p.volc.count) = (800.0, 60); cartalith_engine::resolve_peak(&mut p) }
            (p.seam_fit, p.volc.age_weathering, p.crater.own_age, p.causal_tail) = (fit, aged, aged, aged);
            let mut ws = cartalith_engine::generate_terrain(&p);
            t[0] += 1;
            for turned in [false, true] {
                if turned { cartalith_engine::center::center_landmasses(&mut ws, gw, p.gh, true); }
                let wrap = asks(&ws);
                let (was, now) = (EdificeFrame::from_volcanic_field(&ws.volcanic_field, gw, p.gh, false), EdificeFrame::from_volcanic_field(&ws.volcanic_field, gw, p.gh, wrap));
                // Whose volcano is each cell: by its peak's place.
                let who = |f: &EdificeFrame, i: usize| (f.owner[i] != EdificeFrame::NONE).then(|| { let e = &f.edifices[f.owner[i] as usize]; (e.cx as usize, e.cy as usize) });
                let differ = (0..gw * p.gh).filter(|&i| who(&was, i) != who(&now, i)).count();
                let k = if turned { 6 } else { 1 };
                t[k] += usize::from(wrap);
                t[k + 1] += usize::from(differ > 0);
                t[k + 2] += differ;
                // Volcanoes with a stamp over the line: does the far half have the near half's volcano?
                for e in ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| e.r > 6.0 && !matches!(e.kind, Some(cartalith_terrain::EdificeKind::Dome | cartalith_terrain::EdificeKind::Maar)) && va::stands_over_the_line(e, &ws.volcanic_field, gw)) {
                    let c = e.cy.round() as usize * gw + (e.cx.round() as usize).min(gw - 1);
                    let far = e.cy.round() as usize * gw + if e.cx > gw as f64 / 2.0 { 0 } else { gw - 1 };
                    t[k + 3] += 1;
                    t[k + 4] += usize::from(who(&now, c).is_some() && who(&now, c) == who(&now, far));
                    if who(&now, c).is_none() || who(&now, c) != who(&now, far) {
                        let idx = va::VolcanoIndex::round(ws.volcanoes.as_ref().unwrap(), gw, p.gh, |e| va::stands_over_the_line(e, &ws.volcanic_field, gw));
                        let own = |i: usize| idx.winner_at((i % gw) as f64, (i / gw) as f64).map(|h| (h.edifice.cx as i64, h.edifice.cy as i64));
                        println!("FRAME|not one: world {n}, turned {turned}, volcano at {:.1},{:.1} r {:.1}: by the table the near cell is {:?}'s, the far one {:?}'s; the frame says {:?} and {:?}; rows within 2 cells of the frame's two {:?}", e.cx, e.cy, e.r, own(c), own(far), who(&now, c), who(&now, far), [who(&now, c), who(&now, far)].map(|q| q.map_or(0, |q| ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|r| { let d = (r.cx - q.0 as f64).abs(); d.min(gw as f64 - d).hypot(r.cy - q.1 as f64) <= 2.0 }).count())));
                    }
                }
                if n % 8 == 0 {
                    let back = crate::project_bridge::save_and_reopen_for_tests(&p, &ws, None).ws.expect("reopens");
                    assert_eq!((asks(&back), &back.volcanic_field), (wrap, &ws.volcanic_field), "world {n} reopened");
                    t[11] += 1;
                }
            }
        }
        println!("FRAME|switch {fit}, ages and new order {aged}|worlds {}|as made: asked round {}, frames unlike before {}, cells {}, volcanoes over the line {} of them one {}|turned: asked round {}, unlike before {}, cells {}, over the line {} of them one {}|reopened alike {}", t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11]);
    }
}

/// Why cells far from the line move where the sea rule differs: for the worlds `OGV_WORLDS`, each moved cell by where it lies (land, open sea by the old rule, by the new one), and by its sign.
#[test]
#[ignore = "a measurement"]
fn why() {
    let gw = env("OGV_GW", 1024);
    for n in std::env::var("OGV_WORLDS").unwrap_or("12,15".into()).split(',').map(|v| v.parse::<usize>().unwrap()) {
        let mut p = world(n, gw, 0.0);
        if env("OGV_CAUSAL", 0) == 1 { causal(&mut p) }
        p.seam_fit = true;
        let made = |o: bool| { old(o); let ws = cartalith_engine::generate_terrain(&p); old(false); ws };
        let (a, b) = (made(true), made(false));
        let m = p.peak_m / (1.0 - a.sea_level);
        let (was, now) = (open_sea(&a.field, a.sea_level, gw, p.gh, false, false), open_sea(&a.field, a.sea_level, gw, p.gh, true, true));
        let mut t = std::collections::BTreeMap::<String, (usize, f64)>::new();
        for i in (0..gw * p.gh).filter(|&i| a.field[i] != b.field[i]) {
            let under = |w: &WorldState| f64::from(w.field[i]) < w.sea_level;
            let d = f64::from(b.field[i] - a.field[i]) * m;
            let e = t.entry(format!("{}, {}: {}", if under(&a) { if under(&b) { "under the sea" } else { "sea made land" } } else if under(&b) { "land made sea" } else { "land" }, match (was[i], now[i]) { (true, true) => "open by both", (true, false) => "open before, not now", (false, true) => "open now, not before", _ => "open by neither" }, if d > 0.0 { "higher now" } else { "lower now" })).or_default();
            (e.0, e.1) = (e.0 + 1, e.1.max(d.abs()));
        }
        let count = |x: &[bool], y: &[bool]| x.iter().zip(y).filter(|(x, y)| **x && !**y).count();
        println!("FIFTY|why {n}|open before and not now {} cells, now and not before {}|{}", count(&was, &now), count(&now, &was), t.iter().map(|(k, (c, d))| format!("{k} {c} cells, at most {d:.0} m")).collect::<Vec<_>>().join("; "));
    }
}
