//! The switches of 2026-12-27 through whole worlds: C-11's height limit (`volc.height_limit`) and the lava course (`volc.lava_course`) reach the
//! stages that act on them. The rules are tested where they live: `cartalith_terrain::height_limit_m` and `cartalith_terrain::lava_flows`.

use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::EdificeKind;

/// A small Classic world with the app's volcano rules under a sea at `sea`; 1.56 km a cell.
fn params(seed: i32, sea: f64) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model, p.causal_tail) = (400.0, sea, 6000.0, false, true, true);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.age_weathering, v.young_after_ice, v.lava_bench) = (true, true, true, true, true, true, true);
    v.count = 60;
    p
}

/// How high each scoria cone, stratocone and shield stands when new, metres from its base, with the highest its kind may (literals: `height_limit_m`'s).
fn heights(p: &WorldParams, w: &WorldState) -> Vec<(f64, f64)> {
    w.volcanoes.as_ref().expect("a table").iter().filter_map(|e| {
        let highest = match e.kind? {
            EdificeKind::Cinder => 735.0,
            EdificeKind::Strato => 4900.0,
            EdificeKind::Shield => 10_200.0,
            _ => return None,
        };
        Some((e.h * p.peak_m / (1.0 - w.sea_level), highest))
    }).collect()
}

/// Protects: under a high sea, where a drawn metre came to 5.6 of the map's, no volcano of a finished world stands over the highest of its kind, the years' wear
/// apart, and as many stand as before. MUTATION: `height_limit: v.height_limit` in `edifice_model` as `false`.
#[test]
fn the_height_limit_reaches_the_world() {
    let mut p = params(24601, 0.84);
    let before = heights(&p, &generate_terrain(&p));
    p.volc.height_limit = true;
    let after = heights(&p, &generate_terrain(&p));
    assert!(before.iter().filter(|(h, top)| h > top).count() >= 5, "premise: volcanoes over the limit without it: {before:?}");
    assert_eq!(before.len(), after.len());
    assert!(after.iter().all(|(h, top)| *h <= top + 1.0), "{after:?}");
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
