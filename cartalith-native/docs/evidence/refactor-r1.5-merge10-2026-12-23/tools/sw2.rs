//! SW-2's look at its four fixes together (a throw-away test module, wired in by `wire.py`; asserts nothing): which rock lies open in a sunken caldera's floor and
//! on its rim, whether each town's rock is the panel's, and a caldera below the sea over a planet's date line. `SW2|` lines.
use cartalith_engine::{WorldParams, WorldState};
use std::collections::BTreeMap;
fn make(seed: i32, km: f64, k: Option<[f64; 5]>, gw: usize, planet: bool, volc: Option<i32>) -> (WorldParams, WorldState) {
    let mut p = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, planet));
    (p.world, p.use_gpu) = (planet, false);
    if let Some([a, b, c, d, e]) = k {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: a, fragmentation: b, tectonic_energy: c, ocean_depth: d, hotspot_density: e };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some(n) = volc { p.volc.count = n as _; }
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    (p, ws)
}
/// Per cell: the caldera whose cone it lies on and its share of that cone's radius, the nearest one.
fn at(p: &WorldParams, ws: &WorldState, i: usize) -> Option<(usize, f64)> {
    ws.volcanoes.as_ref()?.iter().enumerate().filter(|(_, e)| cartalith_terrain::volcano_kinds::is_caldera_cone(e)).map(|(n, e)| {
        let dx = ((i % p.gw) as f64 - e.cx).abs();
        (n, (if p.world { dx.min(p.gw as f64 - dx) } else { dx }).hypot((i / p.gw) as f64 - e.cy) / e.r)
    }).min_by(|a, b| a.1.total_cmp(&b.1))
}
#[test]
#[ignore]
fn sw2() {
    for (tag, seed, km, k, planet) in [("arch24601", 24601, 800.0, Some([0.15, 0.90, 0.80, 0.30, 0.50]), false), ("isl8", 8, 800.0, Some([0.05, 0.85, 0.25, 0.85, 1.0]), false), ("m150", 4242, 150.0, None, false), ("p9001", 9001, 40_075.0, Some([0.30, 0.50, 0.60, 0.60, 0.20]), true)] {
        let (p, ws) = make(seed, km, k, 2048, planet, None);
        let col = ws.geology.column().unwrap();
        let expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, ws.sea_level, p.peak_m) as f32;
        let mut h: [BTreeMap<&str, usize>; 4] = Default::default();
        for i in 0..p.gw * p.gh {
            let land = f64::from(ws.field[i]) > ws.sea_level;
            let r = match at(&p, &ws, i) { Some((_, t)) if t < 0.24 => usize::from(land), Some((_, t)) if t < 0.4 && land => 2, _ if land => 3, _ => continue };
            *h[r].entry(col.exposed(i, ws.field[i], expose).map_or("none", |r| r.props().name)).or_default() += 1;
        }
        for (n, m) in ["floor under the sea", "inside the rim, land", "rim and flank to 0.4", "all other land"].iter().zip(&h) {
            let all: usize = m.values().sum();
            println!("SW2|{tag}|{n}|{all} cells|{}", m.iter().map(|(k, v)| format!("{k} {:.1} %", 100.0 * *v as f64 / all.max(1) as f64)).collect::<Vec<_>>().join(", "));
        }
        let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
        let civ = crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
        let lith = cartalith_civ::civ_lithology(&ws, ws.sea_level, p.peak_m, civ.rock_column);
        let old = cartalith_civ::civ_lithology(&ws, ws.sea_level, p.peak_m, false);
        let c: Vec<usize> = civ.settlements.iter().map(|s| (s.placement.y as usize).min(p.gh - 1) * p.gw + (s.placement.x as usize).min(p.gw - 1)).collect();
        println!("SW2|{tag}|towns {}|on the column {}|rock is not the panel's {}|the old label named another {}|in water {}", c.len(), civ.rock_column, c.iter().filter(|&&i| col.exposed(i, ws.field[i], expose).is_none_or(|r| r.props().legacy_class != lith[i])).count(), c.iter().filter(|&&i| old[i] != lith[i]).count(), c.iter().filter(|&&i| civ.water_bodies[i] != 0).count());
    }
    let mut found = 0;
    for seed in 1..=60 {
        let (p, ws) = make(seed, 2400.0, Some([0.15, 0.90, 0.80, 0.30, 0.50]), 512, true, Some(160));
        let near: BTreeMap<usize, [usize; 2]> = (0..p.gw * p.gh).filter(|&i| f64::from(ws.field[i]) <= ws.sea_level).filter_map(|i| at(&p, &ws, i).filter(|a| a.1 < 0.24).map(|a| (a.0, usize::from(i % p.gw < p.gw / 2)))).fold(BTreeMap::new(), |mut m, (n, s)| { m.entry(n).or_insert([0; 2])[s] += 1; m });
        for (n, [e, w]) in near {
            let c = &ws.volcanoes.as_ref().unwrap()[n];
            if e == 0 || w == 0 || (c.cx > 0.24 * c.r && c.cx < p.gw as f64 - 0.24 * c.r) { continue; }
            found += 1;
            let u = p.peak_m / (1.0 - ws.sea_level);
            let col: Vec<f64> = (0..p.gw * p.gh).filter(|&i| f64::from(ws.field[i]) <= ws.sea_level && at(&p, &ws, i).is_some_and(|a| a.0 == n && a.1 < 0.24)).map(|i| (ws.sea_level - f64::from(ws.field[i])) * u).collect();
            let y = c.cy.round() as usize;
            println!("SW2|line|seed {seed}|caldera at {:.1},{:.1} r {:.1}|cells east half {e}, west half {w}|depth to {:.0} m|the two cells at the line {:.0} and {:.0} m under the sea", c.cx, c.cy, c.r, col.iter().copied().fold(0.0, f64::max), (ws.sea_level - f64::from(ws.field[y * p.gw + p.gw - 1])) * u, (ws.sea_level - f64::from(ws.field[y * p.gw])) * u);
        }
    }
    println!("SW2|line|{found} calderas over the date line on 60 planets");
}
