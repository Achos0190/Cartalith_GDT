//! The volcano rules of 2026-12-27 through whole worlds: C-11's height limit and the lava's course reach the stages that act on them. The rules are tested where they live: `cartalith_terrain::height_limit_m` and `cartalith_terrain::lava_flows`.

use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::EdificeKind;

/// A small Classic world with the app's volcano rules under a sea at `sea`; 1.56 km a cell.
fn params(seed: i32, sea: f64) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model) = (400.0, sea, 6000.0, false, true);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.lava_bench) = (true, true, true, true, true);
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

/// Protects: under a high sea, where a drawn metre comes to 5.6 of the map's, no volcano of a finished world stands over the highest of its kind, the years' wear
/// apart. MUTATION: `height_limit: limited` in `edifice_model` as `false` (five and more stand over it then).
#[test]
fn the_height_limit_reaches_the_world() {
    let p = params(24601, 0.84);
    let h = heights(&p, &generate_terrain(&p));
    assert!(h.len() >= 40, "premise: {} volcanoes", h.len());
    assert!(h.iter().all(|(h, top)| *h <= top + 1.0), "{h:?}");
}

/// Protects the limit of groups (owner, 2026-12-27) through whole worlds, by both placers of volcanoes: no cell stands more over the land without volcanoes than 4 900 m where only stratocones and scoria cones
/// lie on it, nor 10 200 where a shield does, a scoria cone's 424 m apart; as sums hundreds did. A classic world, so the land under the volcanoes is that of the world without any.
/// MUTATIONS: `Room::of(edifice)` in either placer as `None`; red.
#[test]
fn overlapping_volcanoes_share_their_limit() {
    for (seed, provinces) in [(2, true), (4, false)] {
        let mut p = params(seed, 0.42);
        (p.volc.provinces, p.volc.count, p.volc.kind_caldera, p.volc.lava_bench, p.tect.orogen_relief, p.tect.high_ceiling) = (provinces, 150, true, false, true, true);
        let bare = { let mut q = p.clone(); q.volc.count = 0; generate_terrain(&q).field };
        let w = generate_terrain(&p);
        let t = w.volcanoes.clone().expect("a table");
        let m = p.peak_m / (1.0 - w.sea_level);
        let bar = |i: usize| {
            let shield = t.iter().any(|e| e.kind == Some(EdificeKind::Shield) && ((i % p.gw) as f64 - e.cx).hypot((i / p.gw) as f64 - e.cy) < e.r);
            424.0 + if shield { 10_200.0 } else { 4900.0 }
        };
        let over = (0..bare.len()).filter(|&i| f64::from(w.field[i] - bare[i]) * m > bar(i)).count();
        assert_eq!(over, 0, "seed {seed}: cells over the bar");
    }
}

/// Protects: a lava bench is built where the flow ends that keeps to the ground: the benches of a world are those `lava_benches` builds on the same world without them, by that course and, on some world,
/// not by the straight one. MUTATION: `true` in `late::lava_benches`' call as `false`.
#[test]
fn the_lava_course_reaches_the_benches() {
    let mut told_apart = 0;
    for seed in 1..=12 {
        let mut p = params(seed, 0.42);
        p.map_width_km = 200.0; // under 1.2 km a cell: over that no bench is built
        let with = generate_terrain(&p);
        p.volc.lava_bench = false;
        let without = generate_terrain(&p);
        let by = |course: bool| {
            let mut f = without.field.to_vec();
            cartalith_terrain::lava_flows::lava_benches(without.volcanoes.as_ref().expect("a table"), &mut f, p.gw, p.gh, p.sea_level, 200.0 / p.gw as f64, p.peak_m / (1.0 - p.sea_level), course);
            f
        };
        let own = by(true);
        assert!(own[..] == with.field[..], "seed {seed}: other benches");
        told_apart += usize::from(by(false) != own);
    }
    assert!(told_apart > 0, "no bench tells the two courses apart");
}
