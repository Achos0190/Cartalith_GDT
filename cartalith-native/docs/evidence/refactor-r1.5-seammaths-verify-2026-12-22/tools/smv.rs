//! Independent check of the seam and maths branches (temporary child module of `world_digest`, not committed to the tree).
//! Prints every field digest, settlement, road, sea lane, lake count and debug layer of the checker's own worlds, so that two trees can be compared by name.
use super::*;
use crate::sample_bridge;

const LAYERS: &[&str] = &["tides", "water", "travel_cost", "fjord", "rsrc", "carry", "settle", "control", "contested", "wind", "ocean", "biome", "temp", "rain"];

pub(super) type Tune = &'static (dyn Fn(&mut WorldParams) + Sync);
/// name, seed, km, factions, grid width, tune. 40 075 km wraps.
pub(super) fn worlds() -> Vec<(&'static str, i32, f64, i32, usize, Tune)> {
    vec![
        ("r800", 55_501, 800.0, 6, 2048, &|_| {}),
        ("r1600", 90_210, 1600.0, 5, 1536, &|_| {}),
        ("r3200", 1_618, 3200.0, 8, 2048, &|_| {}),
        ("r400-rivers", 7_701, 400.0, 4, 1024, &|p| p.river_density = 1.5),
        ("arch800", 271_828, 800.0, 6, 1024, &|p| {
            p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.15, fragmentation: 0.90, tectonic_energy: 0.80, ocean_depth: 0.30, hotspot_density: 0.50 };
            cartalith_engine::apply_world_structure_derivation(p);
        }),
        ("slow-spin", 16_180, 1200.0, 6, 1024, &|p| (p.planet.rotation_hours, p.planet.axial_tilt_deg) = (60.0, 8.0)),
        ("aged-craters", 9_099, 800.0, 6, 1024, &|p| (p.volc.age_weathering, p.crater.own_age) = (true, true)),
        ("planet-a", 2_718, 40_075.0, 6, 2048, &|_| {}),
        ("planet-b", 141_421, 40_075.0, 9, 1536, &|p| p.tect.plates = 24),
        ("planet-c", 66, 40_075.0, 6, 1024, &|p| (p.volc.age_weathering, p.crater.own_age) = (true, true)),
    ]
}

pub(super) fn wanted(name: &str) -> bool {
    std::env::var("SMV_WORLDS").map_or(true, |w| w.split(',').any(|x| x == name))
}

pub(super) fn refs<'a>(p: &'a WorldParams, ws: &'a WorldState, civ: &'a CivData) -> sample_bridge::FieldRefs<'a> {
    let base = cartalith_engine::sea_level_base_temps(p);
    sample_bridge::FieldRefs {
        gw: p.gw, gh: p.gh, world: p.world, sea_level: ws.sea_level, peak_m: p.peak_m, map_width_km: p.map_width_km,
        field: &ws.field, temperature: &ws.temperature, rainfall: &ws.rainfall, flow_discharge: &ws.flow_discharge,
        stream_order: ws.stream_order.as_deref(), channel_recv: ws.channels.as_ref().map(|c| c.recv.as_slice()),
        plate_id: &ws.plate_id, boundary_mask: &ws.boundary_mask, boundary_type: &ws.boundary_type, stress_field: &ws.stress_field,
        age_field: &ws.age_field, crust_field: &ws.crust_field, resistance_field: &ws.resistance_field,
        volcanic_field: &ws.volcanic_field, shear_field: &ws.shear_field, water_bodies: Some(&civ.water_bodies),
        territory: Some(&civ.territory), settlements: Some(&civ.settlements),
        faction_colors: (0..civ.faction_roster.0.len() as i32).map(|i| civ.faction_rgb(i)).collect(),
        lat_n: p.climate.lat_n, lat_s: p.climate.lat_s, equator_temp: base.0, pole_temp: base.1,
        tilt_deg: p.planet.axial_tilt_deg, rotation_hours: p.planet.rotation_hours, lapse_rate: p.climate.lapse_rate,
        wind_manual: p.climate.wind_manual, wind_dir_deg: p.climate.wind_dir_deg, press_k: p.climate.press_k,
        current_k: p.climate.current_k, climate: &p.climate, g: p.planet.g, seed: p.tect.seed,
        geology: ws.geology.column().ok_or("no rock column"),
    }
}

#[test]
#[ignore = "a measurement"]
fn smv_worlds() {
    let dump = std::env::var("SMV_DUMP").ok();
    // SMV_PLANETS=seed,seed: more planets with the app's own settings, instead of the list.
    let more: Vec<i32> = std::env::var("SMV_PLANETS").map_or(vec![], |v| v.split(',').map(|x| x.parse().unwrap()).collect());
    let list: Vec<(&'static str, i32, f64, i32, usize, Tune)> = if more.is_empty() { worlds() } else {
        more.iter().map(|&s| (&*Box::leak(format!("planet-{s}").into_boxed_str()), s, 40_075.0, 6, 2048, (&|_: &mut WorldParams| {}) as Tune)).collect()
    };
    for (name, seed, km, factions, gw, tune) in list {
        if more.is_empty() && !wanted(name) { continue }
        let (ws, civ, gh, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, factions, gw, tune);
        for (k, v) in route_lines(&p, &ws, Some(&civ)) {
            println!("SMV|{name}|D|{k}|{v:016x}");
        }
        let land = ws.field.iter().filter(|&&v| f64::from(v) >= ws.sea_level).count();
        println!("SMV|{name}|N|land|{land}");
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
        let f = refs(&p, &ws, &civ);
        for id in LAYERS {
            let Some(px) = sample_bridge::debug_raster(&f, id) else { println!("SMV|{name}|R|{id}|none"); continue };
            let mut h = Fnv::new();
            h.bytes(&px);
            // Mean colour step between neighbouring columns: at the seam, and the median and largest of the others.
            let step = |a: usize, b: usize| (0..gh).map(|y| (0..3).map(|c| f64::from(px[(y * gw + a) * 4 + c].abs_diff(px[(y * gw + b) * 4 + c]))).sum::<f64>()).sum::<f64>() / (3 * gh) as f64;
            let mut o: Vec<f64> = (0..gw - 1).map(|x| step(x, x + 1)).collect();
            o.sort_by(f64::total_cmp);
            println!("SMV|{name}|R|{id}|{:016x}|seam {:.3}|median {:.3}|p99 {:.3}|max {:.3}", h.0, step(gw - 1, 0), o[gw / 2], o[gw * 99 / 100], o[gw - 2]);
            if let Some(d) = &dump { std::fs::write(format!("{d}/{name}_{id}.rgba"), &px).unwrap(); }
        }
        if let Some(d) = &dump {
            for (n, g) in [("territory", &civ.territory), ("provinces", &civ.provinces)] {
                std::fs::write(format!("{d}/{name}_{n}.i32"), g.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
            }
        }
    }
}

/// The size of what `fh_r2_baseline`'s moved columns show: belief shares and relations with the merged tree's code, with the platform's `pow`,
/// and with the seam wraps off, on the baseline's own 20 worlds. Needs the capture and arms patches; prints nothing useful without them.
#[test]
#[ignore = "a measurement"]
fn smv_belief() {
    use cartalith_civ::trade::{trade_flows, TradeInput};
    let run = |seed: i32, km: f64, factions: i32| {
        let (ws, mut civ, gh, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, factions, 384, &|_| {});
        let polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
            (Some(o), Some(ch)) => cartalith_hydrology::trace_river_polylines(o, &ch.recv, 384, gh, 1),
            _ => Vec::new(),
        };
        let uw = cartalith_civ::urban_adapter::UrbanWorld {
            field: &ws.field, flow: &ws.flow_discharge, water_bodies: &civ.water_bodies, order: ws.stream_order.as_deref(), river_polys: &polys, gw: 384, gh,
            sea_level: ws.sea_level, map_width_km: p.map_width_km, flow_thresh: cartalith_hydrology::river_flow_thresh(384, gh, 384, p.map_width_km),
            world_seed: seed, river_kind_from_map: false, map_water: None,
        };
        let tariffs = civ.faction_roster.tariff_rows();
        let flows = trade_flows(&TradeInput { settlements: &civ.settlements, balances: &civ.trade_balances, ways: &civ.ways, map_width_km: p.map_width_km, gw: 384, tariffs: &tariffs }, &uw).flows;
        civ.civ_belief_run(100, &flows);
        let shares: Vec<Vec<f64>> = civ.belief.iter().map(|s| s.share.to_vec()).collect();
        let places: Vec<String> = civ.settlements.iter().map(|s| format!("{}@{},{}:{}:{:?}", s.name, s.placement.x, s.placement.y, s.pop, s.placement.kind)).collect();
        (shares, civ.territory.clone(), places)
    };
    let top = |v: &Vec<f64>| (0..v.len()).max_by(|&a, &b| v[a].total_cmp(&v[b])).unwrap();
    for seed in [12345, 314159, 404, 707, 24601] {
        for km in [800.0, 40_075.0] {
            for f in [6, 24] {
                let now = run(seed, km, f);
                cartalith_jsmath::js_pow(f64::NAN, 12345.0);
                let std = run(seed, km, f);
                cartalith_jsmath::js_pow(f64::NAN, 54321.0);
                // SAFETY: one test thread, and nothing else reads the environment while it runs.
                #[allow(unused_unsafe)]
                unsafe { std::env::set_var("SMV_OFF", "water,copper,ocean,cost,village") };
                let off = run(seed, km, f);
                #[allow(unused_unsafe)]
                unsafe { std::env::remove_var("SMV_OFF") };
                for (what, b) in [("std pow", &std), ("seam wraps off", &off)] {
                    let same = now.0.len() == b.0.len();
                    let worst = now.0.iter().zip(&b.0).flat_map(|(x, y)| x.iter().zip(y).map(|(p, q)| (p - q).abs())).fold(0.0f64, f64::max);
                    println!("BEL|{seed}|{km}|{f}|{what}|settlements {} {}|largest share change {worst:.3e}|main faith changed in {}|territory cells changed {}|settlements changed {}", now.0.len(), b.0.len(),
                        if same { now.0.iter().zip(&b.0).filter(|(x, y)| top(x) != top(y)).count().to_string() } else { "?".into() },
                        now.1.iter().zip(b.1.iter()).filter(|(x, y)| x != y).count(), now.2.iter().zip(&b.2).filter(|(x, y)| x != y).count());
                }
            }
        }
    }
}
