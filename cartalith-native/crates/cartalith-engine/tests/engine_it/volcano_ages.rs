//! C-5 through whole worlds: that the engine has each stamp weathered by its own years. The law itself is tested where
//! it lives, `cartalith_terrain::{volcano_age, volcano_kinds}`; the check of C-5 found that nothing held the wiring.

use cartalith_engine::{generate_terrain, WorldParams};
use cartalith_terrain::{volcano_age::weathering, volcano_kinds, EdificeKind};

/// A Classic world of the app's volcano rules with many volcanoes and nothing that moves land after them: no carve, no ice, no
/// crater. 1.56 km a cell, so scoria cones and domes are a few cells wide.
fn params(seed: i32) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model) = (400.0, 0.42, 6000.0, false, true);
    (p.crater.physical_model, p.crater.count) = (true, 0);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law) = (true, true, true, true);
    v.count = 60;
    p
}

/// Protects: S8 stamps each volcano as high as the law leaves it at its own years, and the world records that it did. The same draws made a
/// hundredth as old give the same volcanoes at the same places, and both tables come back to the same fresh heights.
/// MUTATION, in `stages::relief::edifice_model`: `age_weathering: false`; red.
#[test]
fn every_volcano_is_as_high_as_its_years_leave_it() {
    let mut old = 0;
    for seed in [24601, 314159, 71077345] {
        let p = params(seed);
        let mut q = p.clone();
        q.volc.age *= 0.01;
        let [young, aged] = [&q, &p].map(generate_terrain);
        assert!(young.volcanoes_aged && aged.volcanoes_aged);
        let (a, b) = (young.volcanoes.expect("a table"), aged.volcanoes.expect("a table"));
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b.iter()) {
            assert_eq!((a.cx, a.cy, a.r), (b.cx, b.cy, b.r), "a volcano moved");
            let left = |e: &cartalith_terrain::PlacedEdifice| weathering(e.kind.expect("a kind"), false, e.years.expect("years")).height;
            let (fresh, want) = (a.h / left(a), b.h / left(b));
            assert!((fresh - want).abs() <= 1e-9 * want, "{:?} of {:?} years: {fresh} and {want}", b.kind, b.years);
            old += usize::from(left(b) < 0.9 && left(a) > 0.95);
        }
        assert!(young.field != aged.field, "seed {seed}: the ground did not move");
    }
    assert!(old >= 5, "only {old} volcanoes are worn by a tenth: too few to say anything");
}

/// Protects: the switch reaches the calderas of S13: cutting them into the finished cones by the aged rule gives the engine's own
/// ground, bit for bit, and by the age-blind rule another. MUTATION, in `stages::relief::old_volcano_kinds`:
/// `reprofile_calderas(.., false)`; red.
#[test]
fn calderas_are_cut_as_old_as_their_cones() {
    let mut cut = 0;
    for seed in [24601, 314159, 71077345] {
        let mut p = params(seed);
        let bare = generate_terrain(&p);
        p.volc.kind_caldera = true;
        let on = generate_terrain(&p);
        // As S13 cuts them: out of the volcanoes as they were joined, in the metres of the map.
        let model = |aged| cartalith_terrain::EdificeModel::Morphometric { m_per_unit: p.peak_m / (1.0 - bare.sea_level), cinder_grid_law: true, age_weathering: aged, height_limit: true };
        let by = |aged: bool| {
            let room = cartalith_terrain::volcano_piles::Room::of(model(aged)).expect("a limit");
            let (mut f, mut rows) = (bare.field.to_vec(), bare.volcanoes.as_ref().expect("a table").to_vec());
            let n = volcano_kinds::reprofile_calderas(p.gw, p.gh, &mut f, &mut rows, p.map_width_km / p.gw as f64, 1.0, aged, false, Some(room)).calderas;
            (f, n)
        };
        let ((aged, n), (blind, _)) = (by(true), by(false));
        assert!(aged[..] == on.field[..], "seed {seed}: the engine cut other calderas");
        cut += if blind == aged { 0 } else { n };
    }
    assert!(cut >= 3, "only {cut} calderas: too few to say anything");
}

/// Protects NQ-6's other half: a map with edges has no seam. No dome's disc and no maar's crater reaches over the left or the right
/// edge of a regional map, while on the same map made a planet some do, which shows the volcanoes do stand near enough.
/// MUTATION, in `stages::late::late_kinds`: `wrap` as `true`; red.
#[test]
fn late_kinds_cross_a_planets_seam_and_no_regional_maps_edge() {
    let (mut across, mut kinds) = ([0usize; 2], [0usize; 2]);
    for (n, world) in [false, true].into_iter().enumerate() {
        for seed in 0..72 {
            let mut p = params(9000 + seed);
            // A narrow map, so many volcanoes stand by an edge.
            (p.gw, p.gh) = (96, 64);
            (p.world, p.volc.count, p.volc.kind_dome, p.volc.kind_maar) = (world, 120, true, true);
            for e in generate_terrain(&p).volcanoes.expect("a table").iter() {
                let r = match e.kind {
                    Some(EdificeKind::Dome) => e.r,
                    Some(EdificeKind::Maar) => e.r / volcano_kinds::MAAR_OUTER,
                    _ => continue,
                };
                kinds[n] += 1;
                across[n] += usize::from(e.cx - r < 0.0 || e.cx + r > p.gw as f64 - 1.0);
            }
        }
    }
    assert_eq!(across[0], 0, "a dome or a maar hangs over the edge of a regional map");
    assert!(across[1] >= 2, "only {} of {kinds:?} cross a planet's seam: the fixture proves nothing", across[1]);
}
