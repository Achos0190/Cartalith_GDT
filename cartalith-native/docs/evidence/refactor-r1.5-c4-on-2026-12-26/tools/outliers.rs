//! Which stage makes the few single cells of a finished world that move by over 400 m when C-4 is on (`gpu_pair.rs` found 6 or 7 a world, volcanoes and craters not the cause).
//! One later stage off at a time; then the cells themselves: their height off and on, and the middle of their eight neighbours off and on. Put in and taken out by `gpu_pair.py`.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};

#[test]
#[ignore]
fn outliers() {
    let volcanic = [0.05, 1.00, 0.90, 0.80, 1.00];
    for (seed, km, planet, gpu) in [(2113u32, 3200.0, false, false), (2122, 40_075.0, true, false), (2122, 40_075.0, true, true)] {
        for arm in ["all", "no carve", "no hypsometry", "no lakes"] {
            let made = |on: bool| {
                let k = volcanic;
                let mut p: WorldParams = params::defaults();
                (p.gw, p.gh, p.tect.seed, p.map_width_km, p.world, p.use_gpu) = (1024, if planet { 512 } else { 655 }, seed as _, km, planet, gpu);
                p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
                cartalith_engine::apply_world_structure_derivation(&mut p);
                cartalith_engine::resolve_peak(&mut p);
                p.relief_reads_rock = on;
                match arm { "no carve" => p.carve_rivers = false, "no hypsometry" => p.hypsometry_earth = false, "no lakes" => (p.lake_balance, p.basin_routing, p.integrate_drainage) = (false, false, false), _ => {} }
                let w = generate_terrain(&p);
                (w.field.iter().map(|&v| (f64::from(v) - w.sea_level) * p.peak_m / (1.0 - w.sea_level)).collect::<Vec<f64>>(), p.gw)
            };
            let ((a, gw), (b, _)) = (made(false), made(true));
            let mut c: Vec<usize> = (0..a.len()).filter(|&i| a[i] >= 0.0 && b[i] >= 0.0 && b[i] - a[i] > 400.0).collect();
            c.sort_by(|&x, &y| (b[y] - a[y]).total_cmp(&(b[x] - a[x])));
            let mid = |h: &[f64], i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v: Vec<f64> = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|d| *d != (0, 0)).map(|(dx, dy)| h[((y + dy).clamp(0, (h.len() / gw) as i64 - 1) * gw as i64 + (x + dx).clamp(0, gw as i64 - 1)) as usize]).collect(); v.sort_by(f64::total_cmp); v[4] };
            println!("P|{seed}|{}|{arm}|cells over 400 m: {}", if gpu { "GPU" } else { "CPU" }, c.len());
            for &i in c.iter().take(7) { println!("P|   ({},{}) {:.0} > {:.0}; neighbours {:.0} > {:.0}", i % gw, i / gw, a[i], b[i], mid(&a, i), mid(&b, i)); }
        }
    }
}
