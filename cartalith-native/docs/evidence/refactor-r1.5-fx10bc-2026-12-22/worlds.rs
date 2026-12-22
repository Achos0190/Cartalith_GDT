
/// FX-10b/c's before/after record on six app-setting worlds: every field's digest (`TUNE|world|field|digest`) and every
/// sea lane (`SEA|world|n|length bits|digest of its points|points`), so a moved field is named and a moved lane is told
/// from a last digit of its length. Not committed to the tree: `docs/evidence/refactor-r1.5-fx10bc-2026-12-22/`.
#[test]
#[ignore = "measurement: six worlds, for a before/after comparison"]
fn fx10bc_worlds() {
    let arms: [(&str, i32, f64, &dyn Fn(&mut WorldParams)); 6] = [
        ("app 800 km", 912_345, 800.0, &|_| {}),
        ("app 3200 km", 31_337, 3200.0, &|_| {}),
        ("tilt 35", 12_345, 1600.0, &|p| p.planet.axial_tilt_deg = 35.0),
        ("manual wind 130", 12_345, 1600.0, &|p| (p.climate.wind_manual, p.climate.wind_dir_deg) = (true, 130.0)),
        ("river density 2", 483_920, 800.0, &|p| p.river_density = 2.0),
        ("whole world", 71_077_345, 40_075.0, &|_| {}),
    ];
    for (name, seed, km, tune) in arms {
        let (ws, civ, _, p) = crate::fh_r2_baseline::generate_world_tuned(seed, km, 6, 384, tune);
        fx10bc_print(name, &p, &ws, &civ);
    }
    // GT-world's own world, whose sea lanes moved.
    let p = app_params(2048, 12_345);
    let ws = cartalith_engine::generate_terrain(&p);
    let civ = fresh_civ(&p, &ws);
    fx10bc_print("GT-world", &p, &ws, &civ);
    // `LANES_TO=<file>`: that world's lanes and its sea mask at a quarter of the grid, for a picture.
    if let Ok(to) = std::env::var("LANES_TO") {
        let mut out = format!("GRID {} {}\n", p.gw / 4, p.gh / 4);
        for y in 0..p.gh / 4 {
            out.extend((0..p.gw / 4).map(|x| if f64::from(ws.field[y * 4 * p.gw + x * 4]) < ws.sea_level { '1' } else { '0' }));
            out.push('\n');
        }
        for r in &civ.sea_routes {
            out += &format!("LANE {}|{}\n", r.name, r.pts.iter().map(|q| format!("{:?} {:?}", q.0, q.1)).collect::<Vec<_>>().join(","));
        }
        std::fs::write(to, out).expect("writes");
    }
}

/// Prints one world's lines for [`fx10bc_worlds`].
fn fx10bc_print(name: &str, p: &WorldParams, ws: &WorldState, civ: &CivData) {
    {
        for (k, v) in route_lines(p, ws, Some(civ)) {
            println!("TUNE|{name}|{k}|{v:016x}");
        }
        for (n, r) in civ.sea_routes.iter().enumerate() {
            let mut h = Fnv::new();
            for q in &r.pts {
                q.0.dig(&mut h);
                q.1.dig(&mut h);
            }
            println!("SEA|{name}|{n}|{:016x}|{:016x}|{}", r.km.to_bits(), h.0, r.pts.len());
        }
        for (n, w) in civ.ways.iter().enumerate() {
            let mut h = Fnv::new();
            for q in &w.pts {
                q.0.dig(&mut h);
                q.1.dig(&mut h);
            }
            println!("WAY|{name}|{n}|{:016x}|{:016x}|{}", w.km.to_bits(), h.0, w.pts.len());
        }
        for s in &civ.settlements {
            println!("TOWN|{name}|{}|{},{}|{}|{:?}|{}", s.tid, s.placement.x, s.placement.y, s.pop, s.placement.kind, s.placement.faction);
        }
    }
}
