//! **The seam wraps `seam_wiring_tests.rs` could not hold** (R1.5, Ruling LC item 32): here the Fjord layer. The slope
//! of the village tracks and the ocean distance in placement are `cartalith_civ`'s `pipeline/pass_tests.rs`. Each could be switched off
//! alone and every test stayed green (`docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/README.md`, section 10).
//!
//! **How:** the ground is drawn by hand over a small planet, so that only a pass that looks across the date line can
//! see what decides the answer.

use super::*;
use cartalith_civ::pipeline::fixtures::{GW, drawn_planet};

/// Protects: the Fjord layer on a planet measures its distance to the coast across the date line. Cold, broken ground
/// with the only sea in the last four columns: column 0 is its shore, sixty cells from it the other way round.
/// MUTATION: `false` for `f.world` in the `"fjord"` arm of `sample_bridge::debug_raster`.
#[test]
fn the_fjord_layer_finds_a_shore_across_the_date_line() {
    let (mut ws, p) = drawn_planet(|x, y| if x >= GW - 4 { 0.1 } else if (x + y) % 2 == 0 { 0.5 } else { 0.9 });
    let n = ws.field.len();
    // Minus one degree: inside the glacial band once the reference's seven degrees of ice age are taken off.
    ws.temperature = std::sync::Arc::new(vec![-1.0; n]);
    let layer = |world: bool| {
        let base = cartalith_engine::sea_level_base_temps(&p);
        let f = sample_bridge::FieldRefs {
            gw: p.gw, gh: p.gh, world, sea_level: ws.sea_level, sea_floor: ws.sea_floor_settled, peak_m: p.peak_m, map_width_km: p.map_width_km,
            field: &ws.field, temperature: &ws.temperature, rainfall: &ws.rainfall, flow_discharge: &ws.flow_discharge, stream_order: None, channel_recv: None,
            plate_id: &ws.plate_id, boundary_mask: &ws.boundary_mask, boundary_type: &ws.boundary_type, stress_field: &ws.stress_field,
            age_field: &ws.age_field, crust_field: &ws.crust_field, resistance_field: &ws.resistance_field, volcanic_field: &ws.volcanic_field, shear_field: &ws.shear_field,
            water_bodies: None, territory: None, settlements: None, faction_colors: Vec::new(),
            lat_n: p.climate.lat_n, lat_s: p.climate.lat_s, equator_temp: base.0, pole_temp: base.1, tilt_deg: p.planet.axial_tilt_deg, rotation_hours: p.planet.rotation_hours,
            lapse_rate: p.climate.lapse_rate, wind_manual: p.climate.wind_manual, wind_dir_deg: p.climate.wind_dir_deg, press_k: p.climate.press_k, current_k: p.climate.current_k,
            climate: &p.climate, g: p.planet.g, seed: p.tect.seed, geology: Err("not read by this layer"), civ_rock_column: false,
        };
        sample_bridge::debug_raster(&f, "fjord").expect("fjord").as_chunks::<4>().0.to_vec()
    };
    // A land cell far from any coast, whichever way round: the layer's plain colour.
    let plain = layer(false)[10 * GW + GW / 2];
    let shore = |v: &[[u8; 4]]| v[10 * GW];
    assert_eq!(shore(&layer(false)), plain, "premise: on a flat map column 0 is far inland");
    assert_ne!(shore(&layer(true)), plain, "on a planet column 0 is a fjord coast");
}
