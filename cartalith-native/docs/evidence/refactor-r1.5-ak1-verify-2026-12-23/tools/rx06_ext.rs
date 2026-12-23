//! RX-06, wider (the verifier's check of 2026-12-23): the builder measured 800 km windows only, `params::defaults()` and `crater.own_age`.
//! Here: 3 200 km windows (640 x 410), planets (40 075 km round, 512 x 256), and a third arm "default after SW-1": `causal_tail`
//! (LC-31 with it), `crater.own_age`, `volc.age_weathering` and, on a planet, `seam_fit`. Measure only; prints `RX06X|` lines.
//! NOT part of the build: copied to `cartalith-godot/tests/` with the builder's `rx06_capture.patch` applied to `cartalith-engine`,
//! run once, and both removed again. Same capture and same "scale" as the builder's `rx06_sea_estimates.rs`.

#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use cartalith_engine::{WorldParams, WorldStructureParams};

fn world(kind: &str, seed: i32, cont: f64, arm: &str) -> WorldParams {
    let mut p = params::defaults();
    p.use_gpu = false;
    match kind {
        "w3200" => (p.gw, p.gh, p.map_width_km, p.world) = (640, 410, 3200.0, false),
        _ => (p.gw, p.gh, p.map_width_km, p.world) = (512, 256, 40_075.0, true),
    }
    p.tect.seed = seed;
    p.world_structure =
        WorldStructureParams { enabled: true, continentality: cont, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    match arm {
        "own_age" => p.crater.own_age = true,
        "after_sw1" => {
            p.crater.own_age = true;
            p.causal_tail = true;
            p.volc.age_weathering = true;
            p.seam_fit = p.world;
        }
        _ => {}
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// Protects nothing: it prints one line per world and arm. `RX06X_KIND` picks the kind, `RX06X_SEEDS` the seed list.
#[test]
#[ignore]
fn rx06_wider() {
    let kind = std::env::var("RX06X_KIND").unwrap_or_else(|_| "w3200".into());
    let seeds: Vec<i32> = std::env::var("RX06X_SEEDS").unwrap_or_else(|_| "12345,4242,810621".into()).split(',').map(|s| s.parse().unwrap()).collect();
    for arm in ["app", "own_age", "after_sw1"] {
        for &seed in &seeds {
            for cont in [0.30, 0.55] {
                let p = world(&kind, seed, cont, arm);
                cartalith_engine::RX06_CAPTURE.lock().unwrap().clear();
                let ws = cartalith_engine::generate_terrain(&p);
                let cap = cartalith_engine::RX06_CAPTURE.lock().unwrap().clone();
                let fin = ws.sea_level;
                let land = ws.field.iter().filter(|&&h| f64::from(h) >= fin).count() as f64 / ws.field.len() as f64;
                let mut line = format!("RX06X|kind={kind}|arm={arm}|seed={seed}|cont={cont}|peak_m={:.0}|final={fin:.5}|land={land:.4}", p.peak_m);
                for (name, est) in cap {
                    let scale = (1.0 - fin) / (1.0 - est).max(1e-6);
                    let (lo, hi) = (est.min(fin), est.max(fin));
                    let between = ws.field.iter().filter(|&&h| (lo..hi).contains(&f64::from(h))).count() as f64 / ws.field.len() as f64;
                    line += &format!("|{name}={est:.5}|{name}_err={:+.5}|{name}_scale={scale:.4}|{name}_between={between:.4}", est - fin);
                }
                println!("{line}");
            }
        }
    }
}
