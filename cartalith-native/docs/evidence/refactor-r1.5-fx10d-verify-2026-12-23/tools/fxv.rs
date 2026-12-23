//! FX-10d's before/after record (temporary child module of `world_digest`, hung in by `hook.py`, never committed there): twenty worlds with the app's own
//! settings, every field digest, settlement, road, lane and town plan as text lines, and the raw heights as files, so that two builds can be compared by name.
use super::*;
use cartalith_civ::town_freeze as tf;
use cartalith_civ::urban_adapter::{run_layout, um_place_context_with, PlaceOverrides, UrbanWorld};

type Tune = &'static (dyn Fn(&mut WorldParams) + Sync);

/// Thirty worlds of the checker's own: seeds no lane used (the first is the builder's bench planet). Name, seed, km, factions, grid width.
fn worlds() -> Vec<(String, i32, f64, i32, usize)> {
    let mut v = vec![("bench".into(), 12_345, 40_075.0, 6, 2048)];
    for i in 0..13 { v.push((format!("planet{i}"), 730_003 + 8_117 * i, 40_075.0, 5 + i % 4, if i < 7 { 2048 } else { 1024 })) }
    for (i, km) in [150.0, 250.0, 300.0, 400.0, 500.0, 600.0, 800.0, 800.0, 800.0, 1000.0, 1200.0, 1600.0, 2000.0, 2500.0, 3200.0, 3200.0].into_iter().enumerate() { v.push((format!("r{km}-{i}"), 650_011 + 9_203 * i as i32, km, 4 + i as i32 % 4, if i % 3 == 0 { 2048 } else { 1024 })) }
    v
}

/// What one world is: its raw heights, river cells, and its places, roads, lanes and town plans as lines.
struct Made { sea: f64, unit: f64, field: Vec<f32>, river: Vec<bool>, flow: Vec<f32>, recv: Vec<i32>, lines: Vec<String> }
fn made(seed: i32, km: f64, factions: i32, gw: usize) -> Made {
    let (ws, civ, gh, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, factions, gw, &|_| {});
    let mut lines = Vec::new();
        for s in &civ.settlements {
            let q = &s.placement;
            lines.push(format!("S|{}|{},{}|{}|{:?}|{}|{}|{}", s.tid, q.x, q.y, s.pop, q.kind, q.faction, q.coastal, s.name));
        }
        let line = |pts: &[(f64, f64)]| pts.iter().map(|q| format!("{:.3},{:.3}", q.0, q.1)).collect::<Vec<_>>().join(" ");
        for (i, y) in civ.ways.iter().enumerate() {
            lines.push(format!("W|{i}|{:?}|{}-{}|{:.4}|{}", y.way_type, y.a_idx, y.b_idx, y.km, line(&y.pts)));
        }
        for (i, y) in civ.sea_routes.iter().enumerate() {
            lines.push(format!("L|{i}|{}|{:.4}|{}", y.name, y.km, line(&y.pts)));
        }
        // The town plans, with the app's switches, on the traced rivers (the drawn ones need the running app).
        let polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
            (Some(o), Some(ch)) => cartalith_hydrology::trace_river_polylines(o, &ch.recv, gw, gh, 1),
            _ => Vec::new(),
        };
        let uw = UrbanWorld {
            field: &ws.field, flow: &ws.flow_discharge, water_bodies: &civ.water_bodies, order: ws.stream_order.as_deref(), river_polys: &polys, gw, gh,
            sea_level: ws.sea_level, map_width_km: p.map_width_km, flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
            world_seed: seed, river_kind_from_map: p.urban_river_kind_map, map_water: None,
        };
        let others: Vec<(f64, f64, f64)> = civ.settlements.iter().map(|o| (o.placement.x as f64, o.placement.y as f64, o.pop as f64)).collect();
        for s in &civ.settlements {
            let over = PlaceOverrides {
                faith: civ.town_faith(s), wall_hug: p.urban_wall_hug, riverbank: p.urban_riverbank, street_village: p.urban_street_village,
                market_scale: p.urban_market_scale, harbour_front: p.urban_harbour_front, river_stretch: p.urban_river_stretch.then_some(others.as_slice()),
                burgage: p.urban_burgage, market_road_bank: p.urban_market_road_bank, water_widen: p.urban_growth_water_widen,
                town_bridge_search: p.urban_town_bridge_search, parallel_streets: p.urban_parallel_streets, snap_inputs: p.urban_snap_inputs, ..Default::default()
            };
            let ctx = um_place_context_with(&uw, s, &civ.ways, &over);
            let site = tf::site_hash(&ctx);
            let l = run_layout(&ctx, None).map(|l| {
                let e = tf::encode(&l);
                (tf::layout_hash(&e), l.buildings.len(), l.blocks.len())
            });
            lines.push(format!("T|{}|{},{}|{}|{l:?}|{site}", s.tid, s.placement.x, s.placement.y, s.pop));
        }
    let ch = ws.channels.as_ref().unwrap();
    Made { sea: ws.sea_level, unit: p.peak_m / (1.0 - ws.sea_level), field: ws.field.to_vec(), river: ch.chan.iter().map(|&c| c != 0).collect(), flow: ws.flow_discharge.to_vec(), recv: ch.recv.clone(), lines }
}
fn told(name: &str, what: &str, a: &Made, b: &Made) {
    let cells = |t: f64| a.field.iter().zip(&b.field).filter(|(x, y)| f64::from((**x - **y).abs()) * a.unit > t).count();
    let most = a.field.iter().zip(&b.field).map(|(x, y)| f64::from((x - y).abs())).fold(0f64, f64::max) * a.unit;
    let riv = a.river.iter().zip(&b.river).filter(|(x, y)| x != y).count();
    let gone = |k: &str| { let s: std::collections::HashSet<&String> = b.lines.iter().collect(); let v: Vec<&String> = a.lines.iter().filter(|l| l.starts_with(k)).collect(); format!("{} of {}", v.iter().filter(|l| !s.contains(*l)).count(), v.len()) };
    println!("FXV|{name}|{what}|sea {}|heights unlike {}, over 0.1 m {}, over 1 m {}, over 100 m {}, most {most:.4} m|river cells unlike {riv} of {}|places {}|roads {}|lanes {}|town plans {}", a.sea == b.sea, a.field.iter().zip(&b.field).filter(|(x, y)| x != y).count(), cells(0.1), cells(1.0), cells(100.0), a.river.iter().filter(|r| **r).count(), gone("S|"), gone("W|"), gone("L|"), gone("T|"));
}

/// Every world on this platform and on the one beside it, in one program; `FXV_DUMP=<dir>` keeps the first arm for the other program, `FXV_AGAINST=<dir>` compares with it.
#[test]
#[ignore = "a measurement"]
fn arms() {
    use std::sync::atomic::Ordering::Relaxed;
    let pick = std::env::var("FXV_WORLDS").ok();
    for (name, seed, km, factions, gw) in worlds() {
        if pick.as_ref().is_some_and(|w| !w.split(',').any(|x| x == name)) { continue }
        crate::plat::calls();
        crate::plat::OFF.store(false, Relaxed);
        let a = made(seed, km, factions, gw);
        let calls = crate::plat::calls();
        println!("FXV|{name}|calls of the platform while made|{calls}");
        // No call, no second arm: there is nothing the other platform could answer.
        if calls != "no call" {
        crate::plat::OFF.store(true, Relaxed);
        let b = made(seed, km, factions, gw);
        crate::plat::OFF.store(false, Relaxed);
        told(&name, "this platform against the one beside it", &a, &b);
        }
        let bytes = |m: &Made| -> Vec<u8> { m.field.iter().flat_map(|v| v.to_le_bytes()).chain(m.river.iter().map(|&r| u8::from(r))).chain(m.recv.iter().flat_map(|v| v.to_le_bytes())).chain(m.flow.iter().flat_map(|v| v.to_le_bytes())).collect() };
        if let Ok(d) = std::env::var("FXV_DUMP") { std::fs::write(format!("{d}/{name}.bin"), bytes(&a)).unwrap(); std::fs::write(format!("{d}/{name}.txt"), format!("{:?}\n{}", a.sea, a.lines.join("\n"))).unwrap(); }
        if let Ok(d) = std::env::var("FXV_AGAINST") {
            let (raw, text) = (std::fs::read(format!("{d}/{name}.bin")).unwrap(), std::fs::read_to_string(format!("{d}/{name}.txt")).unwrap());
            let n = a.field.len();
            let f = |i: usize| f32::from_le_bytes(raw[i..i + 4].try_into().unwrap());
            let mut l = text.lines();
            let old = Made { sea: l.next().unwrap().parse().unwrap(), unit: a.unit, field: (0..n).map(|i| f(4 * i)).collect(), river: (0..n).map(|i| raw[4 * n + i] != 0).collect(), recv: (0..n).map(|i| i32::from_le_bytes(raw[5 * n + 4 * i..5 * n + 4 * i + 4].try_into().unwrap())).collect(), flow: (0..n).map(|i| f(9 * n + 4 * i)).collect(), lines: l.map(String::from).collect() };
            told(&name, "before FX-10d against after, this platform", &old, &a);
            // Where a river changed its next cell: the heights of the two next cells, each world's own.
            let mut t: Vec<usize> = (0..n).filter(|&i| old.recv[i] != a.recv[i] && (old.river[i] || a.river[i])).collect();
            t.sort_by(|&x, &y| a.flow[y].total_cmp(&a.flow[x]));
            for &i in t.iter().take(4) { println!("FXV|{name}|next cell unlike at {},{}|flow {:.0} and {:.0}|before {} after {}", i % gw, i / gw, old.flow[i], a.flow[i], old.recv[i] - i as i32, a.recv[i] - i as i32); }
        }
    }
}
