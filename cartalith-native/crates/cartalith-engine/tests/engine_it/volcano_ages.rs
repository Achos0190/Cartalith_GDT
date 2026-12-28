//! C-5 (`volc.age_weathering`) through whole worlds: that the engine hands the switch to each stamp. The law itself is tested where
//! it lives, `cartalith_terrain::{volcano_age, volcano_kinds}`; the check of C-5 found that nothing held the wiring.

use cartalith_engine::{generate_terrain, WorldParams};
use cartalith_terrain::{volcano_age::weathering, volcano_kinds, EdificeKind};

/// A Classic world of the app's volcano rules with many volcanoes and nothing that moves land after them: no carve, no ice, no
/// crater. 1.56 km a cell, so scoria cones and domes are a few cells wide.
fn params(seed: i32, aged: bool) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, seed);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers, p.geology_model) = (400.0, 0.42, 6000.0, false, true);
    (p.crater.physical_model, p.crater.count) = (true, 0);
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law, v.maar_water_sites) = (true, true, true, true, true);
    (v.count, v.age_weathering) = (60, aged);
    p
}

/// Protects: the switch reaches the stamp of S8, and the world records it. The same volcanoes stand at the same places, and each is as high as the law
/// leaves it at its own years, where without the switch it is lowered by half its age draw.
/// MUTATION, in `stages::relief::volcanism`: `age_weathering: false`; red.
#[test]
fn every_volcano_is_as_high_as_its_years_leave_it() {
    let mut old = 0;
    for seed in [24601, 314159, 71077345] {
        let [off, on] = [false, true].map(|aged| generate_terrain(&params(seed, aged)));
        assert_eq!((off.volcanoes_aged, on.volcanoes_aged), (false, true));
        let (a, b) = (off.volcanoes.expect("a table"), on.volcanoes.expect("a table"));
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b.iter()) {
            assert_eq!((a.cx, a.cy, a.r, a.years), (b.cx, b.cy, b.r, b.years), "a volcano moved");
            let w = weathering(b.kind.expect("a kind"), false, b.years.expect("years"));
            let want = a.h / (1.0 - 0.5 * a.age) * w.height;
            assert!((b.h - want).abs() <= 1e-12 * want, "{:?} of {:?} years: {} for {want}", b.kind, b.years, b.h);
            old += usize::from(w.height < 0.9);
        }
        assert!(off.field != on.field, "seed {seed}: the ground did not move");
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
        let mut p = params(seed, true);
        let bare = generate_terrain(&p);
        p.volc.kind_caldera = true;
        let on = generate_terrain(&p);
        let by = |aged: bool| {
            let (mut f, mut rows) = (bare.field.to_vec(), bare.volcanoes.as_ref().expect("a table").to_vec());
            let n = volcano_kinds::reprofile_calderas(p.gw, p.gh, &mut f, &mut rows, p.map_width_km / p.gw as f64, 1.0, aged, false, None).calderas;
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
/// MUTATION, in `stages::late::late_kinds`: `wrap: p.volc.age_weathering` without `p.world`; red.
#[test]
fn late_kinds_cross_a_planets_seam_and_no_regional_maps_edge() {
    let (mut across, mut kinds) = ([0usize; 2], [0usize; 2]);
    for (n, world) in [false, true].into_iter().enumerate() {
        for seed in 0..24 {
            let mut p = params(9000 + seed, true);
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
