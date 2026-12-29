//! **The tail driver**: the order in which the surface processes run (S19 to S24, K1 to K8), from the first erosion to the last
//! change of the land. `generate_terrain_inner` runs the head (S1 to S18), calls it, and packs the world (S25).
//!
//! The driver holds **where** a stage runs, a stage ([`crate::stages`]) holds what it does and whether the user asked for it.
//! So the driver is a straight list of stage calls: no stage sits under a condition but the named gate `carve_rivers`.
//! `tests/stage_graph.rs` reads the list off this text, holds it to that rule and to the order rules, and names every gate.
//! The HTML's order stood beside it until RR-5 (2026-12-29, Ruling LE).

use crate::stages::{carve, late, passes, GenState, Settled};
use crate::WorldParams;

/// **The causal order** (`CAUSAL_ORDER_DESIGN.md` §4.2, stages 16 to 26, as `FR1.md` §2.3 h corrects it; owner Ruling LC items
/// 11 and 22): each process before the ones that act on its result, the river carve the last to
/// move the land, the climate closed on the finished land. `stage_graph.txt` gives the reason of every place, line by line.
///
/// Reads `s`; takes `orogen_belt` and `land_at_remap` because S22 and S24 are their last readers; rewrites `st`. The volcanoes younger than the ice are lifted off first and laid down after the last erosion pass
/// (K7, K8), with `volc.young_after_ice`. One order for every world: nothing here runs at another place because the rock
/// processes, the ice or the carve is off, and both refreshes always run. What is still older than it could be, by design:
/// the trace, the water sites and the coastal pass read the climate of the land before the ice (`climate_on_eroded`), because a second weather run
/// just for them is not worth its time (`CAUSAL_ORDER_DESIGN.md` §4.5).
pub(crate) fn tail(
    p: &WorldParams,
    s: &Settled<'_>,
    orogen_belt: Option<Vec<u8>>,
    land_at_remap: Option<Vec<bool>>,
    st: &mut GenState,
) {
    // The progress marks stand outside the gate: a world without a carve passes them just the same.
    crate::progress::advance(crate::progress::EROSION);
    // The volcanoes younger than the ice had not erupted yet (C-7): off the land until it has gone.
    let young = late::young_cones_off(p, s.sea_level, s.world_top, s.young_ground, s.volcanic_field, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);
    // The long past: rivers and slopes wear the land under the first climate.
    if p.carve_rivers {
        carve::light_block(p, s, st);
    }
    passes::velocity_pass(p, s.sea_level, &st.rainfall, &mut st.field);
    // The ice age: the climate of the eroded land, and at once the ice it allows (I-4; Ruling LC item 22: on every world).
    passes::climate_on_eroded(
        p,
        s.sea_level,
        s.routing,
        s.climate_params,
        s.weather_params,
        &st.field,
        &mut st.temperature,
        &mut st.rainfall,
        &mut st.flow_discharge,
    );
    passes::glacial_pass(
        p,
        s.sea_level,
        &s.rock,
        &st.temperature,
        &mut st.geology,
        &mut st.resistance_field,
        &mut st.field,
    );
    // Its own flow, over the surface it is about to cut: the ice has just moved the drainage its estuaries follow.
    carve::coastal(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
    passes::hillslope_pass(p, s.world_top, &mut st.field);
    passes::evolve_cycles(
        p,
        s.sea_level,
        s.routing,
        &s.rock,
        s.climate_params,
        s.weather_params,
        s.uplift_field,
        &mut st.geology,
        &mut st.field,
        &mut st.resistance_field,
        &mut st.temperature,
        &mut st.rainfall,
        &mut st.flow_discharge,
    );
    passes::sediment_fill(
        p,
        s.sea_level,
        s.routing,
        &s.rock,
        s.uplift_field,
        &st.resistance_field,
        &st.rainfall,
        &mut st.geology,
        &mut st.field,
        &mut st.flow_discharge,
    );
    passes::tidal_flats(p, s.sea_level, &mut st.field);
    passes::erode_finish_clamp(p, s.world_top, &mut st.field);
    // The young volcanoes and their forms, and the repairs, on ground no erosion will touch again but the rivers.
    late::young_cones_on(p, s.sea_level, s.world_top, young, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);
    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);
    let open_sea = late::open_sea(p, s.sea_level, &st.field);
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, open_sea.as_deref(), &mut st.field);
    late::supervolcano_row(p, s.sea_level, s.super_site, &mut st.volcanoes);
    let water = late::water_sites(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, st.volcanoes.as_ref(), &st.field);
    let ground = water.is_some().then(|| st.field.clone());
    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, water.as_deref(), &mut st.volcanoes, &mut st.field);
    let vents = late::vent_ground(ground, &st.field);
    late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), open_sea.as_deref(), &mut st.field);
    late::lava_benches(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::coast_hold(p, s.sea_level, land_at_remap, s.caldera_floors, &mut st.field);
    // Today's rivers, on the finished land: the last to move it (I-1).
    crate::progress::advance(crate::progress::HYDROLOGY);
    if p.carve_rivers {
        // Sited beside the rivers, a dome or a maar must not turn them: they are traced on the land without it, and cut the land with it.
        let land = late::land_to_trace(&vents, &st.field);
        let traced = carve::river_trace(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, &land);
        drop(land);
        let uncut = p.tect.dynamic_lithology.then(|| st.field.clone());
        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, &mut st.geology, &mut st.field);
        carve::carve_lithology(uncut, &st.field, &mut st.resistance_field);
        st.river = Some(river);
    }
    // Today's climate, on the land as it is returned, on every world (I-3).
    crate::progress::advance(crate::progress::CLIMATE);
    passes::closing_refresh(
        p,
        s.sea_level,
        s.routing,
        s.climate_params,
        s.weather_params,
        &st.field,
        &mut st.temperature,
        &mut st.rainfall,
        &mut st.flow_discharge,
    );
    // Moves no cell: the basalt's row, placed on the finished land.
    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);
}
