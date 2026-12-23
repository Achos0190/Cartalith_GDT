//! C-8's before and after: the same ten worlds with the civilisation on `build_lithology`'s label (`label`) and on the rock column
//! (`column`), through the app's own `compute_civilisation`. Prints `C8|world|arm|name|value`; `table.py` makes the tables.
//! Not part of the build: `wire.py` puts it into the library's tests, and takes it out again.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};
const GW: usize = 2048;

/// The worlds: name, seed, width in km, a world of continents and belts, a planet, latitudes of a polar map.
const WORLDS: [(&str, i32, f64, bool, bool, Option<(f64, f64)>); 10] = [
    ("k150", 4242, 150.0, false, false, None),
    ("k400", 1999, 400.0, false, false, None),
    ("k800", 12345, 800.0, false, false, None),
    ("k800b", 24601, 800.0, true, false, None),
    ("k800ice", 810_621, 800.0, true, false, Some((85.0, 65.0))),
    ("k1600", 90210, 1600.0, false, false, None),
    ("k1600b", 31337, 1600.0, true, false, None),
    ("k3200b", 555, 3200.0, true, false, None),
    ("planet", 777, 40_075.0, true, true, None),
    ("planet2", 24601, 40_075.0, true, true, None),
];

fn world(i: usize) -> WorldParams {
    let (_, seed, km, belts, planet, lat) = WORLDS[i];
    let mut p = with_call_args(params::defaults(), seed, km, GW, reference_grid_h(GW, planet));
    (p.world, p.use_gpu) = (planet, false);
    if belts {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some(l) = lat { (p.climate.lat_n, p.climate.lat_s) = l; }
    cartalith_engine::resolve_peak(&mut p);
    if std::env::var("C8_CAUSAL").is_ok() { p.causal_tail = true; }
    if std::env::var("C8_COVER").is_ok() { (p.geology_cover, p.rebound_lifts_beds) = (true, true); }
    p
}

fn civ(ws: &cartalith_engine::WorldState, p: &WorldParams, column: bool) -> CivData {
    let mut c = p.civ.clone();
    c.rock_column = column;
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &c, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

#[test]
#[ignore]
fn c8_compare() {
    let only = std::env::var("C8_WORLDS").ok();
    let beds = std::env::var("C8_BEDS").is_ok();
    for i in 0..WORLDS.len() {
        let name = WORLDS[i].0;
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| w == name)) { continue; }
        let p = world(i);
        let mut worlds = vec![("", generate_terrain(&p))];
        if beds { worlds.push(("+beds", generate_terrain(&WorldParams { rebound_lifts_beds: true, ..p.clone() }))); }
        let mut first: Option<Vec<(usize, usize, i64)>> = None;
        for (tag, ws) in &worlds {
            let (gw, gh, sea) = (p.gw, p.gh, ws.sea_level);
            let land: Vec<usize> = (0..gw * gh).filter(|&i| f64::from(ws.field[i]) >= sea).collect();
            // A planet's rows shrink towards the poles: every share is of the area, not of the cells (`sample_bridge`'s latitude).
            let area = |i: usize| if p.world { cartalith_jsmath::js_cos((90.0 - (i / gw) as f64 / (gh - 1) as f64 * 180.0).to_radians()) } else { 1.0 };
            let n: f64 = land.iter().map(|&i| area(i)).sum();
            let cell_km2 = (p.map_width_km / gw as f64).powi(2);
            let label = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
            let open = cartalith_civ::column_lithology(ws.geology.column().expect("a column"), &ws.field, sea, p.peak_m);
            println!("C8|{name}|both{tag}|land_cells|{}", land.len());
            println!("C8|{name}|both{tag}|same_class|{:.4}", land.iter().filter(|&&i| label[i] == open[i]).map(|&i| area(i)).sum::<f64>() / n);
            // How often each class of the label is each class of the column: 7 x 7, share of the land.
            let mut m = [[0f64; 7]; 7];
            for &i in &land { m[label[i] as usize][open[i] as usize] += area(i); }
            for (a, r) in m.iter().enumerate() { println!("C8|{name}|both{tag}|from_{a}|{}", r.map(|c| format!("{:.4}", c / n)).join(" ")); }
            for arm in [false, true] {
                if !tag.is_empty() && !arm { continue; }
                let a = format!("{}{tag}", if arm { "column" } else { "label" });
                let say = |k: &str, v: String| println!("C8|{name}|{a}|{k}|{v}");
                let lith = if arm { &open } else { &label };
                let mut share = [0f64; 7];
                for &i in &land { share[lith[i] as usize] += area(i); }
                say("classes", share.map(|c| format!("{:.4}", c / n)).join(" "));
                let c = civ(ws, &p, arm);
                let slope = cartalith_civ::build_slope_field(&ws.field, gw, gh, p.world);
                let soil = cartalith_civ::build_soil_fertility(lith, &ws.temperature, &ws.rainfall, &slope, &ws.age_field);
                let mut s: Vec<(f64, f64)> = land.iter().map(|&i| (f64::from(soil[i]), area(i))).collect();
                s.sort_by(|a, b| a.0.total_cmp(&b.0));
                say("soil_mean", format!("{:.4}", s.iter().map(|a| a.0 * a.1).sum::<f64>() / n));
                let mut below = 0.0;
                say("soil_p90", format!("{:.4}", s.iter().find(|a| { below += a.1; below > n * 0.9 }).unwrap().0));
                let biome = cartalith_civ::build_biome_raster(&c.water_bodies, &ws.temperature, &ws.rainfall);
                let r = cartalith_civ::build_resource_potentials(lith, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome),
                    &ws.field, &ws.rainfall, &ws.age_field, gw, gh, sea, Some(&ws.volcanic_field), true, false, p.world);
                // Where each is found at all (share of the land), and how much there is on the average land cell.
                for (k, v) in landmark_resource_pairs(&r) {
                    let (mut found, mut sum) = (0.0, 0.0);
                    for &i in &land { if v[i] > 0.0 { found += area(i); sum += f64::from(v[i]) * area(i); } }
                    say(&format!("res_{k}"), format!("{:.4} {:.4}", found / n, sum / n));
                }
                let by = |k: cartalith_civ::SettlementKind| c.settlements.iter().filter(|s| s.placement.kind == k).count();
                use cartalith_civ::SettlementKind as K;
                say("towns", c.settlements.len().to_string());
                say("kinds", format!("metropolis {} capital {} city {} town {} village {} hamlet {}", by(K::Metropolis), c.settlements.iter().filter(|s| s.placement.capital).count(), by(K::City), by(K::Town), by(K::Village), by(K::Hamlet)));
                say("people_in_towns", c.settlements.iter().map(|s| s.pop as i64).sum::<i64>().to_string());
                say("people_on_land", format!("{:.0}", land.iter().map(|&i| f64::from(c.dens[i]) * cell_km2 * area(i)).sum::<f64>()));
                say("ways", format!("{} {}", c.ways.len(), c.sea_routes.len()));
                for (what, pick) in [("sells", 0), ("buys", 1)] {
                    let mut t = std::collections::BTreeMap::new();
                    for b in &c.trade_balances { for k in if pick == 0 { &b.exports } else { &b.imports } { *t.entry(*k).or_insert(0usize) += 1; } }
                    say(what, t.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
                }
                let here: Vec<(usize, usize, i64)> = c.settlements.iter().map(|s| (s.placement.x, s.placement.y, s.pop as i64)).collect();
                match &first {
                    None => first = Some(here),
                    Some(was) => {
                        let near = |d: usize| was.iter().filter(|a| here.iter().any(|b| a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)) <= d)).count();
                        say("stay", format!("{} of {} on their cell, {} within 3 cells", near(0), was.len(), near(3)));
                        // The ten largest of before: does a place still stand within 3 cells?
                        let mut big = was.clone();
                        big.sort_by_key(|a| -a.2);
                        big.truncate(10);
                        say("largest_stay", big.iter().filter(|a| here.iter().any(|b| a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)) <= 3)).count().to_string());
                    }
                }
            }
        }
    }
}
