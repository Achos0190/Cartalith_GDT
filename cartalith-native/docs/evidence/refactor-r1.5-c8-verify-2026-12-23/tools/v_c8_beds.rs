//! C-8 check, fault 5b: is each bed lifted once and by what the land rose, and is the river the cause of the large single-cell
//! changes? Needs `probe.py`. Worlds of my own (1 024 cells) and the builder's 673 m one (2 048).
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;
use cartalith_engine::{c8v, generate_terrain, WorldParams, WorldState, WorldStructureParams};
fn app(w: usize, seed: i32, km: f64, belts: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (w, w * 1311 / 2048, seed, km, false);
    if belts {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn run(p: &WorldParams, hold: u8, nudge: Vec<(usize, f32)>) -> (WorldState, Vec<f32>) {
    *c8v::HOLD.lock().unwrap() = hold;
    *c8v::NUDGE.lock().unwrap() = nudge;
    c8v::LIFTS.lock().unwrap().clear();
    let w = generate_terrain(p);
    let u = c8v::UNCUT.lock().unwrap().clone();
    (w, u)
}
/// Largest change in metres, cells over 10 m and over 50 m, river cells that differ.
fn diff(a: &[f32], b: &[f32], mpu: f64) -> (f64, usize, usize) {
    a.iter().zip(b).fold((0.0, 0, 0), |(m, t, f), (x, y)| {
        let d = (*x as f64 - *y as f64).abs() * mpu;
        (d.max(m), t + usize::from(d > 10.0), f + usize::from(d > 50.0))
    })
}
fn rivers(a: &WorldState, b: &WorldState) -> usize {
    a.channels.as_ref().unwrap().chan.iter().zip(&b.channels.as_ref().unwrap().chan).filter(|(x, y)| x != y).count()
}
#[test]
#[ignore]
fn beds() {
    let mut cold = app(1024, 5150, 900.0, true);
    (cold.climate.lat_n, cold.climate.lat_s) = (80.0, 60.0);
    for (name, p) in [("400 km", app(1024, 606, 400.0, false)), ("1500 km belts", app(1024, 7001, 1500.0, true)), ("900 km cold belts", cold), ("builder's 3200 km belts", app(2048, 12345, 3200.0, true))] {
        for causal in [false, true] {
            let p = WorldParams { causal_tail: causal, ..p.clone() };
            let (a, ua) = run(&p, 1, vec![]);
            let mpu = p.peak_m / (1.0 - a.sea_level);
            assert!(c8v::LIFTS.lock().unwrap().is_empty(), "off lifted a bed");
            let l = WorldParams { rebound_lifts_beds: true, ..p.clone() };
            let (b, ub) = run(&l, 0, vec![]);
            println!("V8 == {name}, {}", if causal { "causal" } else { "today" });
            for r in c8v::LIFTS.lock().unwrap().iter() {
                println!("V8   rebound: {} cells with two beds, {} lifted; land rose on {} cells, at most {:.1} m; largest gap between bed and land {:.4} m", r.0, r.1, r.4, r.3 * mpu, r.2 * mpu);
            }
            let (un, full) = (diff(&ua, &ub, mpu), diff(&a.field, &b.field, mpu));
            println!("V8   lifted: before the carve at most {:.1} m ({} over 10); end at most {:.1} m ({} over 10, {} over 50); river cells that differ {}", un.0, un.1, full.0, full.1, full.2, rivers(&a, &b));
            // The same lifted world, cut along the unlifted world's rivers.
            let (c, uc) = run(&l, 2, vec![]);
            let (un, full) = (diff(&ua, &uc, mpu), diff(&a.field, &c.field, mpu));
            println!("V8   lifted, rivers held: before the carve at most {:.1} m; end at most {:.1} m ({} over 10, {} over 50); river cells that differ {}", un.0, full.0, full.1, full.2, rivers(&a, &c));
            // Nudges: one dry cell 1 mm (or the smallest step the number has) up, at places of a fixed stride of mine.
            let land: Vec<usize> = (0..a.field.len()).filter(|&i| a.field[i] as f64 > a.sea_level + 20.0 / mpu).collect();
            let mut said = Vec::new();
            for k in 0..5 {
                let i = land[(land.len() / 5 * k + land.len() / 13) % land.len()];
                let (e, _) = run(&p, 0, vec![(i, (0.0015 / mpu) as f32)]);
                let d = diff(&a.field, &e.field, mpu);
                said.push(format!("{:.1} m/{} rivers", d.0, rivers(&a, &e)));
            }
            let (e, _) = run(&p, 0, land.iter().skip(17).step_by(500).map(|&i| (i, (0.0015 / mpu) as f32)).collect());
            let d = diff(&a.field, &e.field, mpu);
            println!("V8   nudges, one cell by 1.5 mm: {}; every 500th land cell: {:.1} m, {} over 10, {} rivers", said.join(", "), d.0, d.1, rivers(&a, &e));
        }
    }
}

/// Where the change that is left with the rivers held arises: the same two runs, compared before and after the belt breach.
#[test]
#[ignore]
fn breach() {
    let mut cold = app(1024, 5150, 900.0, true);
    (cold.climate.lat_n, cold.climate.lat_s) = (80.0, 60.0);
    for (name, p) in [("900 km cold belts", cold), ("builder's 3200 km belts", app(2048, 12345, 3200.0, true))] {
        for causal in [false, true] {
            let p = WorldParams { causal_tail: causal, ..p.clone() };
            let (a, _) = run(&p, 1, vec![]);
            let cut_was = c8v::CUT.lock().unwrap().clone();
            let was = c8v::BREACH.lock().unwrap().clone();
            let (b, _) = run(&WorldParams { rebound_lifts_beds: true, ..p.clone() }, 2, vec![]);
            let cut_now = c8v::CUT.lock().unwrap().clone();
            let now = c8v::BREACH.lock().unwrap().clone();
            let mpu = p.peak_m / (1.0 - a.sea_level);
            let [x, y, z] = [(&was[0], &now[0]), (&was[1], &now[1]), (&a.field.to_vec(), &b.field.to_vec())].map(|(s, t)| diff(s, t, mpu));
            println!("V8B {name}, {}, rivers held: just after the carve {:.1} m, before the breach {:.1} m, after it {:.1} m, at the end {:.1} m", if causal { "causal" } else { "today" }, diff(&cut_was, &cut_now, mpu).0, x.0, y.0, z.0);
        }
    }
}
