
/// C-8 check: 48 small worlds of my own (sizes, planets, belts, cold, both orders), every world, route and civ line of the record folded into one
/// number per world, without the three lines C-8 added. The same file goes into the base and into the branch; the prints must be equal.
#[test]
#[ignore]
fn v_many() {
    for k in 0..48usize {
        let km = [150.0, 400.0, 800.0, 1600.0, 3200.0, 40_075.0][k % 6];
        let world = k % 6 == 5;
        let gw = 256;
        let mut p = crate::with_call_args(crate::params::defaults(), 9000 + 137 * k as i32, km, gw, crate::reference_grid_h(gw, world));
        (p.world, p.use_gpu, p.causal_tail) = (world, false, (k / 6) % 2 == 1);
        if (k / 12) % 2 == 1 {
            p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.35, fragmentation: 0.45, tectonic_energy: 0.65, ocean_depth: 0.55, hotspot_density: 0.30 };
            cartalith_engine::apply_world_structure_derivation(&mut p);
        }
        if k % 7 == 0 && !world { (p.climate.lat_n, p.climate.lat_s) = (82.0, 62.0); }
        p.geology_processes = k >= 42;
        cartalith_engine::resolve_peak(&mut p);
        let ws = cartalith_engine::generate_terrain(&p);
        let civ = fresh_civ(&p, &ws);
        let mut h = Fnv::new();
        let mut n = 0;
        for (name, v) in route_lines(&p, &ws, Some(&civ)) {
            if name.contains("rock_column") || name.contains("rebound_lifts") { continue; }
            h.bytes(name.as_bytes());
            h.bytes(&v.to_le_bytes());
            n += 1;
        }
        println!("VMANY {k} {km} causal={} {} lines {:016x} places {}", p.causal_tail, n, h.0, civ.settlements.len());
    }
}
