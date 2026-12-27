//! **The app hands the seam fixes their `wrap`** (R1.5 RX-07, RX-08, Ruling LC item 32). The rules are tested where they
//! live (`cartalith_terrain::infer::chamfer_dist` and its callers); this file tests that `compute_civilisation` and the
//! map layers ask for them. Before it, every `world` in those calls could be `false` and the suite stayed green
//! (`docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/README.md`, finding 6).
//!
//! **How:** a planet has no first column. The same planet cut at another column must give the same answer, moved along.
//! A pass that stops at the edge gives another answer beside the old cut and beside the new one.
//!
//! **What it must never do:** compare a pass that is known to stop at the edge still (`OUTSTANDING_WORK.md`, LC-32): the
//! coast and river terms of the suitability, relief windows, the drawn ground.

use super::*;
use cartalith_civ::{NamedSettlement, SettlementKind, SettlementPlacement};

/// Grid width. 128 generates in about a second in a debug build; a labelled choice.
const GW: usize = 128;
/// `v` of a map `GW` wide, cut at column `k`: column 0 of the result is column `k` of `v`.
fn cut<T: Copy>(v: &[T], k: usize) -> Vec<T> {
    (0..v.len()).map(|i| v[i / GW * GW + (i % GW + k) % GW]).collect()
}

/// `ws` cut at column `k`, every field `compute_civilisation` and the layers below read. Its rivers are dropped by the
/// caller first: a receiver is a cell index, which a cut would have to renumber.
fn cut_world(ws: &mut cartalith_engine::WorldState, k: usize) {
    use std::sync::Arc;
    assert!(ws.channels.is_none() && ws.stream_order.is_none(), "drop the river network first");
    for f in [&mut ws.field, &mut ws.temperature, &mut ws.rainfall, &mut ws.flow_discharge, &mut ws.age_field, &mut ws.crust_field, &mut ws.resistance_field, &mut ws.volcanic_field] {
        *f = Arc::new(cut(f, k));
    }
    ws.shear_field = cut(&ws.shear_field, k);
    ws.boundary_type = cut(&ws.boundary_type, k);
}

/// What [`look`] sees: the civilisation, four layers as `(name, pixels)`, and the Contested borders layer's numbers (its
/// picture hatches by the pixel's place, so it cannot be compared moved along).
struct Look {
    civ: CivData,
    layers: Vec<(&'static str, Vec<[u8; 4]>)>,
    influence: Vec<f32>,
}

/// The civilisation of `ws` over kept `places`, through the app's own pass (Recompute civilisation's route, which sites
/// nothing), and the layers whose every input wraps.
fn look(ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams, places: &[NamedSettlement]) -> Look {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, ws.sea_floor_settled, p);
    let keep = KeptCiv { rock_column: false, seed_villages: false, settlements: places.to_vec(), next_tid: 1_000, village_tids: Default::default(), way_tids: Default::default() };
    let civ = compute_civilisation(ws, p.gw, p.gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep), (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    let base = cartalith_engine::sea_level_base_temps(p);
    let f = sample_bridge::FieldRefs {
        gw: p.gw, gh: p.gh, world: true, sea_level: ws.sea_level, sea_floor: ws.sea_floor_settled, peak_m: p.peak_m, map_width_km: p.map_width_km,
        field: &ws.field, temperature: &ws.temperature, rainfall: &ws.rainfall, flow_discharge: &ws.flow_discharge, stream_order: None, channel_recv: None,
        plate_id: &ws.plate_id, boundary_mask: &ws.boundary_mask, boundary_type: &ws.boundary_type, stress_field: &ws.stress_field,
        age_field: &ws.age_field, crust_field: &ws.crust_field, resistance_field: &ws.resistance_field, volcanic_field: &ws.volcanic_field, shear_field: &ws.shear_field,
        water_bodies: Some(&civ.water_bodies), territory: Some(&civ.territory), settlements: Some(&civ.settlements),
        faction_colors: (0..civ.faction_roster.0.len() as i32).map(|i| civ.faction_rgb(i)).collect(),
        lat_n: p.climate.lat_n, lat_s: p.climate.lat_s, equator_temp: base.0, pole_temp: base.1, tilt_deg: p.planet.axial_tilt_deg, rotation_hours: p.planet.rotation_hours,
        lapse_rate: p.climate.lapse_rate, wind_manual: p.climate.wind_manual, wind_dir_deg: p.climate.wind_dir_deg, press_k: p.climate.press_k, current_k: p.climate.current_k,
        climate: &p.climate, g: p.planet.g, seed: p.tect.seed, geology: Err("not read by these layers"), civ_rock_column: false,
    };
    let influence = sample_bridge::territory_influence(&f).expect("two capitals").contested;
    let layers = ["tides", "travel_cost", "water", "rsrc"].map(|id| (id, sample_bridge::debug_raster(&f, id).expect(id).as_chunks().0.to_vec())).to_vec();
    Look { civ, layers, influence }
}

/// Protects: RX-07 and RX-08 in the app. A small planet, with a place on every land cell of its first and last column,
/// against the same planet cut half way round, where those columns are neighbours in the middle of the map: each place
/// has the same water access, minerals (the copper distance) and travel cost, and each layer is the same, moved along,
/// all bit for bit.
///
/// Not held here, because nothing `compute_civilisation` returns shows them alone: `place_settlements_on_rivers`'
/// `wrap_ocean` and the village tracks' `wrap_slope` (their own crate tests hold the rules), and the Fjord layer (no
/// fjord stands at this planet's date line).
/// MUTATION: `false` for `world` in `compute_civilisation`'s `build_water_access`, `build_resource_potentials` or
/// `build_travel_cost`, or for `f.world` in the Tides, Travel cost, Water access, Resources or Contested borders calls.
#[test]
fn a_planet_cut_at_another_column_has_the_same_places_and_layers() {
    let gh = reference_grid_h(GW, true);
    // Seed 79: of seeds 60 to 109 the one where most places at the date line (7) have their nearest water across it.
    let mut p = with_call_args(params::defaults(), 79, 40_075.0, GW, gh);
    (p.world, p.use_gpu) = (true, false);
    cartalith_engine::resolve_peak(&mut p);
    let mut ws = cartalith_engine::generate_terrain(&p);
    (ws.channels, ws.stream_order, ws.river_mask, ws.river_floor) = (None, None, None, None);

    let edge = |i: usize| [0, GW - 1].contains(&(i % GW)) && f64::from(ws.field[i]) >= ws.sea_level;
    let places: Vec<NamedSettlement> = (0..GW * gh).filter(|&i| edge(i)).enumerate().map(|(n, i)| NamedSettlement {
        tid: n as u64 + 1,
        // Two capitals, one of each faction, on different rows.
        placement: SettlementPlacement { x: i % GW, y: i / GW, suit: 0.5, faction: n as i32 % 2 + 1, capital: n == 0 || n == 31, kind: SettlementKind::Town, coastal: false },
        name: format!("T{n}"),
        pop: 1_000,
    }).collect();
    assert!(places.len() > 31, "premise: {} land cells at the date line", places.len());

    let one = look(&ws, &p, &places);
    let k = GW / 2;
    cut_world(&mut ws, k);
    let moved: Vec<NamedSettlement> = places.iter().cloned().map(|mut s| { s.placement.x = (s.placement.x + GW - k) % GW; s }).collect();
    let two = look(&ws, &p, &moved);

    let term = |l: &Look, key: &str| l.civ.explanations.iter().map(|e| e.suit.terms.iter().find(|t| t.key == key).map(|t| t.value)).collect::<Vec<_>>();
    for key in ["water_access", "minerals"] {
        assert!(term(&one, key).iter().flatten().any(|&v| v > 0.0), "premise: {key} counts somewhere");
        assert_eq!(term(&one, key), term(&two, key), "{key} at the date line depends on where the map is cut");
    }
    let cost = |l: &Look| l.civ.explanations.iter().map(|e| e.travel_cost).collect::<Vec<_>>();
    assert_eq!(cost(&one), cost(&two), "the travel cost at the date line depends on where the map is cut");
    for ((id, a), (_, b)) in one.layers.iter().zip(&two.layers) {
        assert!(cut(a, k) == *b, "the {id} layer depends on where the map is cut");
    }
    assert!(cut(&one.influence, k) == two.influence, "Contested borders depends on where the map is cut");
}

/// A cone of radius 9 at column 2 of a planet `gw` by `gh` cells, as its table's row, and its marks: on both sides of the date line, or `cut` off at the edge.
pub(crate) fn cone_over_the_line(gw: usize, gh: usize, cut: bool) -> (cartalith_terrain::PlacedEdifice, Vec<f32>) {
    let e = cartalith_terrain::PlacedEdifice {
        setting: cartalith_terrain::VolcanicSetting::Arc, cx: 2.0, cy: (gh / 2) as f64, r: 9.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Strato), age: 0.0, years: Some(5.0e3), crater: Some((0.05, 0.1)), rift_bearing: None,
    };
    let mark = |i: usize| {
        let x = (i % gw) as f64;
        let x = if x > gw as f64 / 2.0 && !cut { x - gw as f64 } else { x };
        (1.0 - (x - e.cx).hypot((i / gw) as f64 - e.cy) / e.r).max(0.0) as f32
    };
    (e, (0..gw * gh).map(mark).collect())
}

/// Protects (LC-32): the Sample panel names a volcano on both its halves; not where the far half was never stamped, nor on a regional map.
/// MUTATION: `world.then_some(..)` as `None` in `volcano_under`.
#[test]
fn the_sample_panel_names_a_volcano_on_both_sides_of_the_line() {
    let named = |cut: bool, world: bool, x: f64| {
        let (e, marks) = cone_over_the_line(64, 32, cut);
        volcano_under(&[e], &marks, world, 64, x, 16.0).is_some()
    };
    assert!(named(false, true, 3.0) && named(false, true, 61.0) && !named(false, true, 40.0));
    assert!(!named(true, true, 61.0) && !named(false, false, 61.0));
}
