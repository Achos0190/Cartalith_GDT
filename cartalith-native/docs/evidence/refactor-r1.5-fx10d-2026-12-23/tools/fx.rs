//! FX-10d's before/after record (temporary child module of `world_digest`, hung in by `hook.py`, never committed there): twenty worlds with the app's own
//! settings, every field digest, settlement, road, lane and town plan as text lines, and the raw heights as files, so that two builds can be compared by name.
use super::*;
use cartalith_civ::town_freeze as tf;
use cartalith_civ::urban_adapter::{run_layout, um_place_context_with, PlaceOverrides, UrbanWorld};

type Tune = &'static (dyn Fn(&mut WorldParams) + Sync);

/// Name, seed, width in km, factions, grid width, tune. 40 075 km is a planet.
fn worlds() -> Vec<(&'static str, i32, f64, i32, usize, Tune)> {
    fn arch(p: &mut WorldParams) {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.15, fragmentation: 0.90, tectonic_energy: 0.80, ocean_depth: 0.30, hotspot_density: 0.50 };
        cartalith_engine::apply_world_structure_derivation(p);
    }
    vec![
        ("benchplanet", 12_345, 40_075.0, 6, 2048, &|_| {}),
        ("r150a", 4_242, 150.0, 4, 768, &|_| {}),
        ("r150b", 61_803, 150.0, 5, 768, &|_| {}),
        ("r250", 2_024, 250.0, 5, 768, &|_| {}),
        ("r400a", 1_999, 400.0, 6, 768, &|_| {}),
        ("r400b", 77_013, 400.0, 6, 768, &|_| {}),
        ("r600", 31_337, 600.0, 6, 768, &|_| {}),
        ("r800a", 12_345, 800.0, 6, 2048, &|_| {}),
        ("r800b", 246_371, 800.0, 6, 768, &|_| {}),
        ("r800c", 483_920, 800.0, 6, 768, &|_| {}),
        ("r800d", 8, 800.0, 7, 768, &|_| {}),
        ("arch800", 24_601, 800.0, 6, 768, &arch),
        ("r1200", 1_066, 1200.0, 6, 768, &|_| {}),
        ("r1600a", 90_210, 1600.0, 5, 768, &|_| {}),
        ("r1600b", 5_150, 1600.0, 8, 768, &|_| {}),
        ("r3200a", 555, 3200.0, 8, 1024, &|_| {}),
        ("r3200b", 1_618, 3200.0, 8, 1024, &|_| {}),
        ("planet-a", 2_718, 40_075.0, 6, 1024, &|_| {}),
        ("planet-b", 9_001, 40_075.0, 6, 1024, &|_| {}),
        ("planet-c", 66, 40_075.0, 6, 1024, &|_| {}),
        ("planet-d", 141_421, 40_075.0, 9, 1024, &|p| p.tect.plates = 24),
    ]
}

/// Prints the record. `FX_DUMP` is the folder for the raw heights; `FX_WORLDS` picks worlds by name.
#[test]
#[ignore = "a measurement"]
fn fx_worlds() {
    let dump = std::env::var("FX_DUMP").expect("FX_DUMP");
    let pick = std::env::var("FX_WORLDS").ok();
    for (name, seed, km, factions, gw, tune) in worlds() {
        if pick.as_ref().is_some_and(|w| !w.split(',').any(|x| x == name)) {
            continue;
        }
        let (ws, civ, gh, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, factions, gw, tune);
        for (k, v) in route_lines(&p, &ws, Some(&civ)) {
            println!("SMV|{name}|D|{k}|{v:016x}");
        }
        println!("SMV|{name}|N|sea level|{:?}", ws.sea_level);
        println!("SMV|{name}|N|peak m|{:?}", p.peak_m);
        println!("SMV|{name}|N|land|{}", ws.field.iter().filter(|&&v| f64::from(v) >= ws.sea_level).count());
        println!("SMV|{name}|N|lake cells|{}", civ.water_bodies.iter().filter(|&&b| b == 2).count());
        println!("SMV|{name}|N|river cells|{}", ws.river_mask.as_ref().map_or(0, |m| m.iter().filter(|&&v| v as f64 > 0.0).count()));
        for s in &civ.settlements {
            let q = &s.placement;
            println!("SMV|{name}|S|{}|{},{}|{}|{:?}|{}|{}|{}", s.tid, q.x, q.y, s.pop, q.kind, q.faction, q.coastal, s.name);
        }
        let line = |pts: &[(f64, f64)]| pts.iter().map(|q| format!("{:.3},{:.3}", q.0, q.1)).collect::<Vec<_>>().join(" ");
        for (i, y) in civ.ways.iter().enumerate() {
            println!("SMV|{name}|W|{i}|{:?}|{}-{}|{:.4}|{}", y.way_type, y.a_idx, y.b_idx, y.km, line(&y.pts));
        }
        for (i, y) in civ.sea_routes.iter().enumerate() {
            println!("SMV|{name}|L|{i}|{}|{:.4}|{}", y.name, y.km, line(&y.pts));
        }
        std::fs::write(format!("{dump}/{name}.f32"), ws.field.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        if let Some(m) = &ws.river_mask {
            std::fs::write(format!("{dump}/{name}.riv"), m.iter().map(|&v| u8::from(v as f64 > 0.0)).collect::<Vec<u8>>()).unwrap();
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
                // `FX_TOWN=world:tid,...` writes those towns' stored geometry, for a picture or a count of what moved.
                if std::env::var("FX_TOWN").is_ok_and(|w| w.split(',').any(|x| x == format!("{name}:{}", s.tid))) {
                    std::fs::write(format!("{dump}/{name}_{}.json", s.tid), tf::canonical(&e)).unwrap();
                }
                (tf::layout_hash(&e), l.buildings.len(), l.blocks.len())
            });
            println!("SMV|{name}|T|{}|{},{}|{}|{l:?}|{site}", s.tid, s.placement.x, s.placement.y, s.pop);
        }
    }
}
