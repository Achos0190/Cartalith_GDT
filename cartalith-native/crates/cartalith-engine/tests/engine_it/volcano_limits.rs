//! A switch of 2026-12-27 through whole worlds: the lava course (`volc.lava_course`) reaches the stage that acts on it. The rule is tested where it
//! lives: `cartalith_terrain::lava_flows`.

use cartalith_engine::{generate_terrain, WorldParams};

/// A small Classic world with the app's volcano rules under a sea at `sea`; 1.56 km a cell.
fn params(seed: i32, sea: f64) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model, p.causal_tail) = (400.0, sea, 6000.0, false, true, true);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.age_weathering, v.young_after_ice, v.lava_bench) = (true, true, true, true, true, true, true);
    v.count = 60;
    p
}

/// Protects: a lava bench is built where the flow ends that keeps to the ground, so on some world the switch moves one. MUTATION: `p.volc.lava_course` in
/// `late::lava_benches` as `false`.
#[test]
fn the_lava_course_reaches_the_benches() {
    let moved = (1..=12).any(|seed| {
        let mut p = params(seed, 0.42);
        p.map_width_km = 200.0; // under 1.2 km a cell: over that no bench is built
        let before = generate_terrain(&p);
        p.volc.lava_course = true;
        before.field != generate_terrain(&p).field
    });
    assert!(moved, "no bench moved on any seed");
}
