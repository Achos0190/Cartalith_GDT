
/// **OG-11b and OG-11c on 20 worlds**, both orders: what the new open-sea rule and the wrap move. For a planet `seam_fit` is on in both arms and the rows'
/// own part is taken by the environment (`OG_OLD`, read by the scratch patch); for a region the arm is `largest_sea_open`. `OG|...` lines.
#[test]
#[ignore = "OG-11's counts"]
fn og11() {
    let (planets, regions) = (std::env::var("OG_PLANETS").unwrap_or("10".into()).parse::<i32>().unwrap(), std::env::var("OG_REGIONS").unwrap_or("10".into()).parse::<i32>().unwrap());
    let gw: usize = std::env::var("OG_GW").unwrap_or("2048".into()).parse().unwrap();
    let archs = ["classic", "earth", "supercontinent", "archipelago", "rift", "volcanic"];
    for n in 0..planets + regions {
        let planet = n < planets;
        let (k, seed) = (n as usize, 11_003 + 7_907 * n);
        let km = if planet { 40_075.0 } else { [400.0, 800.0, 1600.0, 3200.0][k % 4] };
        let gh = if planet { gw / 2 } else { crate::reference_grid_h(gw, false) };
        let mut p = crate::with_call_args(crate::params::defaults(), seed, km, gw, gh);
        (p.world, p.use_gpu, p.tect.plates) = (planet, false, if planet { 36 } else { p.tect.plates });
        let arch = archs[k % 6];
        if arch != "classic" {
            p.world_structure = crate::archetype_knobs_str(arch).unwrap();
            cartalith_engine::apply_world_structure_derivation(&mut p);
        }
        // The hard cases: little sea (`OG_CONT`, the land's share), another width (`OG_KM`).
        if let Ok(c) = std::env::var("OG_CONT") {
            p.world_structure.enabled = true;
            p.world_structure.continentality = c.parse().unwrap();
        }
        if let Ok(k) = std::env::var("OG_KM") {
            p.map_width_km = k.parse().unwrap();
        }
        let km = p.map_width_km;
        cartalith_engine::resolve_peak(&mut p);
        for causal in [false, true] {
            let made = |new: bool| {
                let mut p = p.clone();
                (p.causal_tail, p.seam_fit, p.largest_sea_open) = (causal, planet, !planet && new);
                // SAFETY: one test on one thread; the patched stages read it on this thread.
                unsafe { if new { std::env::remove_var("OG_OLD") } else { std::env::set_var("OG_OLD", "1") } }
                let ws = cartalith_engine::generate_terrain(&p);
                let wb = cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, planet, Some(&ws.rainfall));
                (ws, wb.classification)
            };
            let ((a, wa), (b, wb)) = (made(false), made(true));
            let m = p.peak_m / (1.0 - a.sea_level);
            let rule = |wrap, largest| cartalith_terrain::open_sea::open_sea(&b.field, b.sea_level, gw, gh, wrap, largest);
            let (o, q) = (rule(false, false), rule(planet, true));
            let flags = o.iter().zip(&q).filter(|(x, y)| x != y).count();
            // Lakes as the water map draws them, joined along edges, round a planet.
            let lakes = |w: &[u8]| {
                let mut seen = vec![false; w.len()];
                let mut sizes = Vec::new();
                for s in 0..w.len() {
                    if w[s] != 2 || seen[s] { continue }
                    let (mut st, mut c) = (vec![s], 0usize);
                    seen[s] = true;
                    while let Some(i) = st.pop() {
                        c += 1;
                        let (x, y) = (i % gw, i / gw);
                        for (xx, yy) in [(x as i64 - 1, y as i64), (x as i64 + 1, y as i64), (x as i64, y as i64 - 1), (x as i64, y as i64 + 1)] {
                            let xx = if planet { xx.rem_euclid(gw as i64) } else { xx };
                            if xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 { continue }
                            let j = yy as usize * gw + xx as usize;
                            if w[j] == 2 && !seen[j] { seen[j] = true; st.push(j) }
                        }
                    }
                    sizes.push(c);
                }
                (sizes.len(), sizes.iter().filter(|&&c| c <= 3).count(), sizes.iter().sum::<usize>())
            };
            let d: Vec<f64> = (0..gw * gh).map(|i| f64::from((a.field[i] - b.field[i]).abs()) * m).collect();
            let cells = d.iter().filter(|&&v| v > 0.0).count();
            let far = (0..gw * gh).filter(|&i| d[i] > 0.0 && (i % gw).min(gw - 1 - i % gw) > gw / 16).count();
            let big = d.iter().filter(|&&v| v > 1.0).count();
            let most = (0..gw * gh).max_by(|&x, &y| d[x].total_cmp(&d[y])).unwrap();
            let water = wa.iter().zip(&wb).filter(|(x, y)| x != y).count();
            let sea = |w: &cartalith_engine::WorldState, x: &[u8]| (0..gw * gh).filter(|&i| f64::from(w.field[i]) < w.sea_level && x[i] == 1).count();
            let edge = (0..gw).any(|x| wb[x] == 1 || wb[(gh - 1) * gw + x] == 1) || (!planet && (0..gh).any(|y| wb[y * gw] == 1 || wb[y * gw + gw - 1] == 1));
            println!("OG|{}|{arch} {seed} {km} km|causal {causal}|open-sea flags {flags}|cells moved {cells}, over 1 m {big}, far from the line {far}, most {:.0} m at {},{}|lakes {:?} > {:?} (all, 1 to 3 cells, cells)|water map cells {water}|sea cells {} > {}|the ocean touches an edge {edge}", if planet { "planet" } else { "region" }, d[most], most % gw, most / gw, lakes(&wa), lakes(&wb), sea(&a, &wa), sea(&b, &wb));
        }
    }
}
