//! C-13 through whole worlds (`WorldState::sea_floor_settled`): the stage S6b (`relief::frame_as_drawn`) settles the floor, before the volcanoes, and the sea level stays today's. The curve is
//! tested where it lives (`cartalith_terrain::sea_floor`).

use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::EdificeKind;

/// A small world with little land, so under a high sea (about 0.8), with the app's volcano rules and a trench at Earth's deepest; 3.1 km a cell under a peak of 8 900 m.
fn params(volcanoes: i32) -> WorldParams {
    let mut p = WorldParams::defaults(256, 164, 23);
    (p.map_width_km, p.peak_m, p.carve_rivers) = (800.0, 8900.0, false);
    p.world_structure = WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 1.0, tectonic_energy: 0.9, ocean_depth: 0.8, hotspot_density: 1.0 };
    let v = &mut p.volc;
    (v.exclude_transform, v.edifice_model, v.morphometry, v.cinder_grid_law) = (true, true, true, true);
    (v.count, p.crater.count, p.ws_tect_editable) = (volcanoes, 0, true); // editable: the count is this one and not the archetype's
    p
}

/// Each cell's depth under the sea in metres, less than 0 on land.
fn depths(p: &WorldParams, w: &WorldState) -> Vec<f64> {
    w.field.iter().map(|&h| (w.sea_level - f64::from(h)) * p.peak_m / (1.0 - w.sea_level)).collect()
}

/// The stratocones and shields whose middle stands above the sea.
fn islands(p: &WorldParams, w: &WorldState) -> usize {
    let d = depths(p, w);
    let rows = w.volcanoes.as_ref().expect("a table");
    rows.iter().filter(|e| matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) && d[e.cy as usize * p.gw + e.cx as usize] < 0.0).count()
}

/// Protects: the floor of a finished world lies as deep as Earth's with the "Ocean depth" slider at its default, and as many times that as the slider asks for elsewhere (0.625 at 0, 1.25 at 1: written
/// out). A slider that did nothing is what the check of 2026-12-27 found. MUTATIONS: `settle_sea_floor` not called; its level as `p.sea_level`; its metres per unit as `p.peak_m`;
/// `relief::ocean_depths` as 1.
#[test]
fn a_worlds_sea_is_as_deep_as_earths() {
    let world = |slider: f64| {
        let mut p = params(0);
        p.world_structure.ocean_depth = slider;
        let w = generate_terrain(&p);
        (depths(&p, &w), w)
    };
    for (slider, times) in [(0.60, 1.0), (0.0, 0.625), (1.0, 1.25)] {
        let (d, w) = world(slider);
        let sea: Vec<f64> = d.iter().copied().filter(|d| *d > 0.0).collect();
        let (mean, deepest) = (sea.iter().sum::<f64>() / sea.len() as f64 / times, sea.iter().copied().fold(0.0, f64::max) / times);
        assert!((3500.0..3700.0).contains(&mean) && (10_000.0..10_950.0).contains(&deepest), "slider {slider}: mean {mean:.0} and deepest {deepest:.0}, each over {times}");
        assert!(w.sea_floor_settled, "a generated world records its floor");
    }
}

/// Protects the slider's middle: [`EARTH_ON_SLIDER`] is where the slider stands by default. MUTATION: either changed alone.
#[test]
fn earths_depth_is_the_sliders_default() {
    assert_eq!(WorldParams::defaults(64, 64, 1).world_structure.ocean_depth, cartalith_terrain::sea_floor::EARTH_ON_SLIDER);
}

/// Protects: volcanoes stand on the settled floor, so those tall enough reach the surface, and their islands do not lift the sea over the coasts. MUTATIONS: the floor settled after `volcanism`; the settled level not kept.
#[test]
fn volcanoes_rise_from_the_settled_floor() {
    let (p, bare) = (params(120), params(0));
    let w = generate_terrain(&p);
    let up = islands(&p, &w);
    eprintln!("{up} volcanoes above the sea, level {} against {}", w.sea_level, generate_terrain(&bare).sea_level);
    assert!(up >= 5, "{up} volcanoes above the sea; 2 where the floor lies unsettled");
}

/// Protects: generation hands the currents and the tides a shelf and a tide in metres of an ordinary map where the floor is settled (0.12 units of height at a sea level of 0.42 are 0.0331 at 0.84). The
/// mudflats show the tide: they raise the coast by 802 m at most here, and by 2 030 m with the tide in units of height (the reference's tide is as strong on every map; only that it grows with the sea level
/// is a fault). MUTATIONS: `weather_params_for` handing on `SHELF`; `passes::tidal_flats` leaving `unit` at 1.
#[test]
fn the_currents_and_the_tides_read_a_settled_sea_in_metres() {
    let shelf = |settled| cartalith_engine::weather_params_for(&WorldParams { sea_floor_earth: settled, ..params(0) }, 0.84).shelf;
    assert_eq!(shelf(false), 0.12, "an image's sea, as the image has it");
    assert!((shelf(true) - 0.0331).abs() < 1e-4, "{}", shelf(true));
    let mud = |flats| {
        let mut p = params(0);
        p.passes.tidal_flats = flats;
        let w = generate_terrain(&p);
        depths(&p, &w)
    };
    let most = mud(false).iter().zip(mud(true)).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!((100.0..1200.0).contains(&most), "the mudflats move the coast by {most} m");
}
