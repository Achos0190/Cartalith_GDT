//! **The seam wraps `seam_wiring_tests.rs` could not hold** (R1.5, Ruling LC item 32): the slope of the village
//! tracks, the Fjord layer, and the ocean distance in placement. Each could be switched off alone and every test stayed
//! green (`docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/README.md`, section 10).
//!
//! **How:** the ground is drawn by hand over a small planet, so that only a pass that looks across the date line can
//! see what decides the answer.

use super::*;
use cartalith_civ::{NamedSettlement, SettlementKind, SettlementPlacement, WayType};

/// Grid width of the drawn planets; a labelled choice, small enough for a debug build.
const GW: usize = 64;

/// A generated planet 320 km round with its ground replaced by `ground(x, y)` in height units, its rivers and flow
/// dropped, so that nothing left over from the generation decides a route or a mask. The sea level is the app's.
fn drawn_planet(ground: impl Fn(usize, usize) -> f32) -> (cartalith_engine::WorldState, cartalith_engine::WorldParams) {
    let gh = reference_grid_h(GW, true);
    let mut p = with_call_args(params::defaults(), 7, 320.0, GW, gh);
    (p.world, p.use_gpu) = (true, false);
    cartalith_engine::resolve_peak(&mut p);
    let mut ws = cartalith_engine::generate_terrain(&p);
    (ws.channels, ws.stream_order, ws.river_mask, ws.river_floor) = (None, None, None, None);
    ws.field = std::sync::Arc::new((0..GW * gh).map(|i| ground(i % GW, i / GW)).collect());
    ws.flow_discharge = std::sync::Arc::new(vec![0.0; GW * gh]);
    (ws, p)
}

/// Protects: Recompute civilisation on a planet asks the village tracks for the slope across the date line. Flat land
/// with a step between the last column and the first. A village in column 0 has a town 20 cells down that column and
/// another 21 cells east on the flat. Seen across the line the first column is steep, and the track goes east; with the
/// line taken as a map edge the nearer town down the column wins.
/// MUTATION: `wrap_slope: false` in `compute_civilisation`'s village-track `RouteContext`.
#[test]
fn a_village_track_on_a_planet_counts_the_step_at_the_date_line() {
    // Heights 0.5 and 1.0: both land; across the line the first column is four times as dear as flat ground.
    let (ws, p) = drawn_planet(|x, _| if x < GW / 2 { 0.5 } else { 1.0 });
    let place = |tid: u64, x: usize, y: usize, kind, capital| NamedSettlement {
        tid,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital, kind, coastal: false },
        name: format!("T{tid}"),
        pop: 1_000,
    };
    let keep = KeptCiv {
        rock_column: false,
        seed_villages: false,
        settlements: vec![place(1, 0, 6, SettlementKind::Capital, true), place(2, 0, 26, SettlementKind::Hamlet, false), place(3, 21, 26, SettlementKind::Town, false)],
        next_tid: 4,
        village_tids: [2].into_iter().collect(),
        way_tids: Default::default(),
    };
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, ws.sea_floor_settled, &p);
    let civ = compute_civilisation_with(&|_| {}, &ws, p.gw, p.gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep), (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    let tracks: Vec<u64> = civ.ways.iter().filter(|w| w.way_type == WayType::Ancient).map(|w| civ.settlements[w.b_idx].tid).collect();
    assert_eq!(tracks, [3], "one track, to the town on the flat");
}

/// Protects: placement on a planet measures a site's distance to the ocean across the date line, and near the ocean it
/// looks 30 km for a water's edge, not 12. The sea is the last three columns and a river runs down column 4, three
/// cells of 5 km from the first column: only the ocean across the line lets a town at column 0 move to the river bank.
/// MUTATIONS: `false` for `world` after `opts.port_reach` in `compute_civilisation`'s placement call; `false` for
/// `wrap_ocean` at `civ_ocean_dist_field` in `cartalith-civ`.
#[test]
fn a_town_by_the_date_line_reaches_a_river_bank_because_the_ocean_is_near() {
    // Sea level is 0.42; the land rises slowly from the first column, so nothing on it is a lake.
    let (mut ws, p) = drawn_planet(|x, _| if x >= GW - 3 { 0.3 } else { 0.55 + 0.002 * x as f32 });
    ws.flow_discharge = std::sync::Arc::new((0..ws.field.len()).map(|i| if i % GW == 4 { 1.0e4 } else { 0.0 }).collect());
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, ws.sea_floor_settled, &p);
    let civ = compute_civilisation_with(&|_| {}, &ws, p.gw, p.gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    let by_the_line: Vec<usize> = civ.settlements.iter().map(|s| s.placement.x).filter(|&x| x < 8).collect();
    assert!(!by_the_line.is_empty(), "premise: towns between the date line and the river");
    assert!(by_the_line.iter().all(|&x| x == 3 || x == 5), "each beside the river: columns {by_the_line:?}");
}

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
