//! **The tail drivers**: the two orders in which the surface processes run (S19 to S24), from the first erosion to the last
//! change of the land. `generate_terrain` picks the one `WorldParams::causal_tail` asks for and hands it to `generate_terrain_inner`, which runs
//! the head (S1 to S18), calls it, and packs the world (S25). Both call the same stages.
//!
//! A driver holds **where** a stage runs, a stage ([`crate::stages`]) holds what it does and whether the user asked for it.
//! Neither knows the switch: it is read once, where the driver is chosen. So a driver is a straight list of stage calls: no stage sits under a condition but the named gate `carve_rivers`, and a
//! process with two possible places is told by [`Here`] whether this is its place, one with a rule for each order by [`Causal`] which
//! to follow. `tests/stage_graph.rs` reads the lists off
//! this text, holds them to those rules and to the order rules, and names every gate and placement.

use crate::stages::{carve, late, passes, Causal, GenState, Here, Settled};
use crate::WorldParams;

/// **The reference's order** (`carveRiverValleys`, reference HTML lines 8761-8789, then the port's own stages): light erosion on
/// the first rain, the rivers traced and carved, the climate on the carved land, the erosion passes, the drainage repairs, the
/// late volcano forms and the coast hold.
///
/// Reads `s`; takes `orogen_belt` and `land_at_remap` because S22 and S24 are their last readers; rewrites `st`. The JS
/// goldens stand on this order, so it must never change. What is wrong with it (`CAUSAL_ORDER_DESIGN.md` §4.2): the ice (S20),
/// the repairs (S21, S22), the late volcano forms (S23) and the coast hold (S24) all move the land after S19 has traced and
/// carved the rivers and recorded `river_floor`.
pub(crate) fn tail_reference(
    p: &WorldParams,
    s: &Settled<'_>,
    orogen_belt: Option<Vec<u8>>,
    land_at_remap: Option<Vec<bool>>,
    st: &mut GenState,
) {
    if p.carve_rivers {
        // Erosion (stage 5): the light block is this stage's real, generation-time work (`progress.rs`'s own doc comment
        // on why the earlier climate-priming pass, S17, gets no bump of its own).
        crate::progress::advance(crate::progress::EROSION);
        carve::light_block(p, s, st);
        // The ice reads rock where the rock processes are on, and runs ahead of the trace there (GF-4); S20b's elsewhere.
        carve::rock_glacial(
            p,
            Here(s.rock.on),
            s.sea_level,
            &s.rock,
            &st.temperature,
            &mut st.geology,
            &mut st.resistance_field,
            &mut st.field,
        );
        carve::coastal(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
        // enforceRiverChannels(): always a no-op here -- see the crate's doc comment.
        //
        // Hydrology (stage 6): the trace and the carve produce the `channels`/`stream_order`/`river_mask`/`river_floor`
        // fields `WorldState` actually stores -- this stage's real product.
        crate::progress::advance(crate::progress::HYDROLOGY);
        let traced = carve::river_trace(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, &st.field);
        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, Causal(false), &mut st.geology, &mut st.field);
        // (3) recompute so overlay + rainfall reflect the carved valleys
        //
        // Climate (stage 7): this refresh -- not the priming pass computed before Erosion (S17) -- is the first of climate's
        // stored state on this (default) path. `progress.rs`'s own doc comment explains why the earlier pass gets no bump:
        // showing it would walk the counter backward from Climate to Erosion/Hydrology, which `advance`'s monotonic
        // contract forbids.
        crate::progress::advance(crate::progress::CLIMATE);
        carve::postcarve_refresh(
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
        st.river = Some(river);
    } else {
        // No carve pass this run: S18's `flow_discharge` is Hydrology's whole output and the first climate stands unless a
        // pass below refreshes it -- so Erosion, Hydrology and Climate are all as done as this counter can show. The
        // standalone `passes.*` toggles below are Erosion's own work too, but `advance` is monotonic, so ticking through
        // here does not hide any of it if one fires.
        crate::progress::advance(crate::progress::EROSION);
        crate::progress::advance(crate::progress::HYDROLOGY);
        crate::progress::advance(crate::progress::CLIMATE);
    }
    // The geology column's fields too: the rock passes in the carve block and the erosion passes write it (R2-0 lane A fix, verifier finding).
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19 carve block", "ran" => p.carve_rivers, "field" => st.field, "rock_top" => st.geology.column().map(|c| &c.rock_top), "rock_sub" => st.geology.column().map(|c| &c.rock_sub), "contact" => st.geology.column().map(|c| &c.contact), "regolith" => st.geology.column().map(|c| &c.regolith), "volcanic_setting" => st.geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", st.geology.column().map(|c| &c.construction)));
    // S20: the erosion passes, in the reference's fixed order.
    passes::velocity_pass(p, s.sea_level, &st.rainfall, &mut st.field);
    // GF-4 (Ruling CH): with the rock processes on and a trace, the ice already ran ahead of it (S19e).
    passes::glacial_pass(
        p,
        Here(!(s.rock.on && p.carve_rivers)),
        s.sea_level,
        &s.rock,
        &st.temperature,
        &mut st.geology,
        &mut st.resistance_field,
        &mut st.field,
    );
    // On a world with a carve the coastal pass already ran ahead of the trace (S19f).
    passes::coastal_pass(p, Here(!p.carve_rivers), s.sea_level, &s.rock, &st.flow_discharge, &mut st.geology, &mut st.field);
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
    passes::passes_refresh(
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
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20 erosion passes", "ran" => p.passes.any(), "field" => st.field, "resistance_field" => st.resistance_field, "temperature" => st.temperature, "rainfall" => st.rainfall, "flow_discharge" => st.flow_discharge, "rock_top" => st.geology.column().map(|c| &c.rock_top), "rock_sub" => st.geology.column().map(|c| &c.rock_sub), "contact" => st.geology.column().map(|c| &c.contact), "regolith" => st.geology.column().map(|c| &c.regolith), "volcanic_setting" => st.geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", st.geology.column().map(|c| &c.construction)));
    // S21 to S24: the repairs and the late volcano forms, on the finished field.
    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);
    let open_sea = late::open_sea(p, s.sea_level, &st.field);
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, open_sea.as_deref(), Causal(false), &mut st.field);
    late::supervolcano_row(p, s.sea_level, s.super_site, &mut st.volcanoes);
    let chan = st.river.as_ref().map(|r| r.channels.chan.as_slice());
    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, chan, &mut st.volcanoes, &mut st.field);
    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);
    late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), open_sea.as_deref(), &mut st.field);
    late::lava_benches(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::coast_hold(p, s.sea_level, land_at_remap, s.caldera_floors, &mut st.field);
}

/// **The causal order** (`CAUSAL_ORDER_DESIGN.md` §4.2, stages 16 to 26, as `FR1.md` §2.3 h corrects it; owner Ruling LC items
/// 11 and 22), with `WorldParams::causal_tail`: each process before the ones that act on its result, the river carve the last to
/// move the land, the climate closed on the finished land. `stage_graph.txt` gives the reason of every place, line by line.
///
/// Reads and writes as [`tail_reference`]. The volcanoes younger than the ice are lifted off first and laid down after the last erosion pass
/// (K7, K8), with `volc.young_after_ice`. One order for every world: nothing here runs at another place because the rock
/// processes, the ice or the carve is off, and both refreshes always run. What is still older than it could be, by design:
/// the trace, the water sites and the coastal pass read the climate of the land before the ice (`climate_on_eroded`), because a second weather run
/// just for them is not worth its time (`CAUSAL_ORDER_DESIGN.md` §4.5).
pub(crate) fn tail_causal(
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
        Here(true),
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
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, open_sea.as_deref(), Causal(true), &mut st.field);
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
        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, Causal(true), &mut st.geology, &mut st.field);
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
