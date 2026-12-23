//! **The continents wear their sediments** (`WorldParams::geology_cover`, C-10; owner Ruling LC item 43) through whole worlds: that the switch
//! reaches the column a world keeps, and nothing where there is no column. The rules are tested where they live, `cartalith_terrain::geology::cover`
//! and `geology`. Worlds small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::geology::Rock;

/// A small world of continents, `km` wide, with a rock column.
fn world(seed: i32, km: f64, planet: bool, cover: bool) -> WorldParams {
    let mut p = WorldParams::defaults(256, 128, seed);
    (p.map_width_km, p.world, p.geology_model, p.geology_cover) = (km, planet, true, cover);
    p.world_structure = WorldStructureParams { enabled: true, continentality: 0.4, fragmentation: 0.5, tectonic_energy: 0.6, ocean_depth: 0.6, hotspot_density: 0.2 };
    p
}

/// The share of the land whose top rock is limestone, sandstone or shale, and of basement.
fn shares(w: &WorldState) -> (f64, f64) {
    let c = w.geology.column().expect("a column");
    let land: Vec<Rock> = (0..w.field.len()).filter(|&i| f64::from(w.field[i]) >= w.sea_level).map(|i| Rock::from_u8(c.rock_top[i]).unwrap()).collect();
    let share = |of: &[Rock]| land.iter().filter(|r| of.contains(r)).count() as f64 / land.len() as f64;
    (share(&[Rock::Limestone, Rock::Sandstone, Rock::Shale]), share(&[Rock::Granite, Rock::Gneiss, Rock::Schist]))
}

/// Protects: the switch ships off here (D-2), and a world without a rock column, the reference's, is the same to the bit with it on.
/// MUTATION: `&& p.geology_model` dropped in `substrate::platform_cover` changes nothing a world keeps, so what this holds is the default and
/// that no other stage reads the switch.
#[test]
fn a_world_without_a_rock_column_does_not_change() {
    assert!(!WorldParams::defaults(64, 64, 1).geology_cover);
    let made = |cover| generate_terrain(&WorldParams { geology_model: false, ..world(5, 800.0, false, cover) });
    let (a, b) = (made(false), made(true));
    assert!(a.field == b.field && a.geology.column().is_none() && b.geology.column().is_none());
}

/// Protects: on planets and on regions the cover reaches the column a world keeps: sediments are the greater part of the land and the basement
/// the smaller, where it is the other way round without the switch. MUTATIONS: `cover` passed as `None` to `geology_column`; the frame of a region
/// (`PlanetFrame::region`) as the planet's own changes the rock but not this, which `one_planet_point_has_one_cover_on_every_map` holds.
#[test]
fn sediments_cover_the_continents_and_basement_is_the_exception() {
    let mut sum = [[0.0; 2]; 2];
    for (seed, km, planet) in [(777, 40_075.0, true), (5150, 40_075.0, true), (31415, 40_075.0, true), (606, 800.0, false), (24601, 1600.0, false)] {
        for (k, cover) in [false, true].into_iter().enumerate() {
            let (sed, base) = shares(&generate_terrain(&world(seed, km, planet, cover)));
            (sum[k][0], sum[k][1]) = (sum[k][0] + sed / 5.0, sum[k][1] + base / 5.0);
        }
    }
    let [[sed0, base0], [sed1, base1]] = sum;
    assert!(sed0 < base0, "the control: {sed0:.2} sediments, {base0:.2} basement");
    assert!(sed1 > 0.50 && base1 < 0.45, "{sed1:.2} sediments, {base1:.2} basement");
}
