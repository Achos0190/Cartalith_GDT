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

/// Protects the limit of groups (owner, 2026-12-27) through whole worlds, by both placers of volcanoes: with it no cell stands more over the land without volcanoes than 4 900 m where only stratocones and scoria cones
/// lie on it, nor 10 200 where a shield does, a scoria cone's 424 m apart; without it hundreds do. A classic world, so the land under the volcanoes is that of the world without any.
/// MUTATIONS: `Room::of(edifice)` in either placer as `None`; red.
#[test]
fn overlapping_volcanoes_share_their_limit() {
    for (seed, provinces) in [(2, true), (4, false)] {
        let mut p = params(seed, 0.42);
        (p.volc.provinces, p.volc.count, p.volc.kind_caldera, p.volc.lava_bench, p.tect.orogen_relief, p.tect.high_ceiling) = (provinces, 150, true, false, true, true);
        let bare = { let mut q = p.clone(); q.volc.count = 0; generate_terrain(&q).field };
        let mut over = |on: bool| {
            p.volc.height_limit = on;
            let w = generate_terrain(&p);
            let t = w.volcanoes.clone().expect("a table");
            let m = p.peak_m / (1.0 - w.sea_level);
            let bar = |i: usize| {
                let shield = t.iter().any(|e| e.kind == Some(EdificeKind::Shield) && ((i % p.gw) as f64 - e.cx).hypot((i / p.gw) as f64 - e.cy) < e.r);
                424.0 + if shield { 10_200.0 } else { 4900.0 }
            };
            (0..bare.len()).filter(|&i| f64::from(w.field[i] - bare[i]) * m > bar(i)).count()
        };
        assert!(over(false) > 100, "premise, seed {seed}: the sums stand over the bar on {} cells", over(false));
        assert_eq!(over(true), 0, "seed {seed}: cells over the bar");
    }
}

/// Protects the two halves of C-7 on a pile: with no river, slope or ice between them, taking the young cones off (K7) and laying them down (K8) leaves the land as S8 to S13 made it, to 30 m, where the sea level is
/// solved for the world's land and the metres of the limit hang on it. MUTATION: K7 taking them off one by one; red.
#[test]
fn the_young_come_off_a_pile_and_go_on_again() {
    for seed in 1..=4 {
        let mut p = params(seed, 0.42);
        (p.volc.height_limit, p.volc.lava_bench, p.tect.orogen_relief, p.tect.high_ceiling) = (true, false, true, true);
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 1.0, tectonic_energy: 0.9, ocean_depth: 0.8, hotspot_density: 1.0 };
        let with = generate_terrain(&p);
        p.volc.young_after_ice = false;
        let without = generate_terrain(&p);
        assert!(with.sea_level > 0.6, "premise: a level far from the configured 0.42");
        let m = p.peak_m / (1.0 - with.sea_level);
        let off = with.field.iter().zip(without.field.iter()).map(|(a, b)| f64::from((a - b).abs()) * m).fold(0.0, f64::max);
        assert!(off < 30.0, "seed {seed}: off by {off} m");
    }
}

/// Protects: a volcano that is lower than drawn changes its own ground and no other. The sea level and the land curve are settled on the whole map, whose highest land is
/// mostly a volcano, so a limit on heights alone moved every hill of it, and 13 of the 44 towns of 24601 with none of its volcanoes near (the independent check of
/// 2026-12-27). On an ordinary map, and on a world whose sea level is solved for its share of land: the same level to the bit, and every cell ten cells off the cones too.
/// MUTATIONS: `relief::frame_as_drawn`'s `q.volc.height_limit = false` left out; its curve as `LandFit::Own`; `sea.settled` not set.
#[test]
fn a_lower_volcano_moves_its_own_ground_only() {
    let mut lower_tops = [0, 0];
    for (seed, solved) in (1..=6).flat_map(|s| [(s, false), (s, true)]) {
        let mut p = params(seed, 0.42);
        (p.hypsometry_earth, p.hypsometry_il, p.hypsometry_ki, p.tect.orogen_relief, p.tect.high_ceiling, p.peak_earth) = (true, true, true, true, true, true);
        p.volc.lava_bench = false; // a bench lies where a flow reached the sea, off the cone
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: solved, continentality: 0.05, fragmentation: 1.0, tectonic_energy: 0.9, ocean_depth: 0.8, hotspot_density: 1.0 };
        let before = generate_terrain(&p);
        p.volc.height_limit = true;
        let after = generate_terrain(&p);
        let cones = before.volcanoes.as_ref().expect("a table");
        // Ten cells beyond the foot too: a hollow that cones dam is filled to another height.
        let beside = |i: usize| cones.iter().all(|e| ((i % p.gw) as f64 - e.cx).hypot((i / p.gw) as f64 - e.cy) > e.r + 10.0);
        let highest = |w: &WorldState| w.field.iter().copied().fold(0.0, f32::max);
        lower_tops[usize::from(solved)] += usize::from(highest(&before) > highest(&after));
        assert_eq!(before.sea_level.to_bits(), after.sea_level.to_bits(), "seed {seed}, solved {solved}: the sea level");
        let (off, moved) = (0..p.gw * p.gh).filter(|&i| beside(i)).fold((0, 0), |(n, m), i| (n + 1, m + usize::from(before.field[i] != after.field[i])));
        assert!(off > p.gw * p.gh / 8, "premise: {off} cells off every cone");
        assert_eq!(moved, 0, "seed {seed}, solved {solved}: of {off} cells off the cones");
    }
    assert!(lower_tops[0] > 0 && lower_tops[1] > 0, "premise: on some map of each kind the highest land is a volcano, and lower now: {lower_tops:?}");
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
