//! RX-06's measurement (`REFACTOR_PLAN.md` OG-8): how far the three sea-level ESTIMATES the relief stages scale to are
//! from the level the finished map ends with, on World-Structure worlds. Measure only. NOT part of the build: it is
//! copied to `cartalith-godot/tests/rx06_sea_estimates.rs` with `rx06_capture.patch` applied to `cartalith-engine`, run,
//! and both removed again (see the README's "How to run").
//!
//! The three estimates (all in the normalised field's units; `m_per_unit = peak_m / (1 - sea)`):
//! - `sea0` (S6, `relief::orogen_relief`): `apply_world_structure_sea_level` on the substrate's field, before the relief;
//! - `sea_volc` (S8, `relief::volcanism`'s `sea_for_scale`): the same function on the field after S6, before the cones;
//! - `sea_crater` (S10, `relief::craters`'s `sea_for_scale`, only with `crater.own_age` and the physical model).
//! The reference is the finished world's `sea_level`.
//!
//! Arms: `app` is `params::defaults()` (what the app generates today, so `sea_crater` is absent), `own_age` adds
//! `crater.own_age` (what SW-1 will switch on). Twenty worlds: five seeds by four continentalities, 800 km region,
//! 320 x 205 cells, CPU only, in memory. Prints `RX06|...` lines; asserts nothing.

#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use cartalith_engine::{WorldParams, WorldStructureParams};

const SEEDS: [i32; 5] = [12345, 31337, 4242, 810621, 71077345];
const CONT: [f64; 4] = [0.20, 0.35, 0.50, 0.70];

fn world(seed: i32, cont: f64, own_age: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.map_width_km, p.world, p.use_gpu) = (320, 205, 800.0, false, false);
    p.tect.seed = seed;
    p.world_structure =
        WorldStructureParams { enabled: true, continentality: cont, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    p.crater.own_age = own_age;
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// Protects nothing: it prints. One line per world and arm.
#[test]
#[ignore]
fn rx06_sea_estimates() {
    for own_age in [false, true] {
        for &seed in &SEEDS {
            for &cont in &CONT {
                let p = world(seed, cont, own_age);
                cartalith_engine::RX06_CAPTURE.lock().unwrap().clear();
                let ws = cartalith_engine::generate_terrain(&p);
                let cap = cartalith_engine::RX06_CAPTURE.lock().unwrap().clone();
                let fin = ws.sea_level;
                let land = ws.field.iter().filter(|&&h| f64::from(h) >= fin).count() as f64 / ws.field.len() as f64;
                let mut line = format!("RX06|arm={}|seed={seed}|cont={cont}|peak_m={:.0}|final={fin:.5}|land={land:.4}", if own_age { "own_age" } else { "app" }, p.peak_m);
                for (name, est) in cap {
                    // `m_per_unit` the stage used over the one the finished map has: the factor a cone or a crater is
                    // off by (below 1: too low).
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
