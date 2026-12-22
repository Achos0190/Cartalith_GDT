//! **The tail drivers**: the two orders in which the surface processes run (S19 to S24), from the first erosion to the last
//! change of the land. `generate_terrain_inner` runs the head (S1 to S18), calls the one `WorldParams::causal_tail` asks for,
//! and packs the world (S25). Both call the same stages.
//!
//! A driver holds **where** a stage runs, a stage ([`crate::stages`]) holds what it does and whether the user asked for it.
//! Neither knows the switch: it is read once, where the driver is chosen. So a driver is a straight list of stage calls: no stage sits under a condition but the named gate `carve_rivers`, and a
//! process with two possible places is told by [`Here`] whether this is its place. `tests/stage_graph.rs` reads the lists off
//! this text, holds them to those rules and to the order rules, and names every gate and placement.

use crate::stages::{carve, late, passes, GenState, Here, Settled};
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
        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, &mut st.geology, &mut st.field);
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
        s.stress_field,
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
        s.stress_field,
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
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, &mut st.field);
    late::supervolcano_row(p, s.sea_level, s.super_site, &mut st.volcanoes);
    let chan = st.river.as_ref().map(|r| r.channels.chan.as_slice());
    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, chan, &mut st.volcanoes, &mut st.field);
    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);
    late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::lava_benches(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);
}

/// **The causal order** (`CAUSAL_ORDER_DESIGN.md` §4.2, stages 16 to 26; owner Ruling LC item 11), with
/// `WorldParams::causal_tail`: each process before the ones that act on its result, the river carve last, the climate closed
/// on the finished land.
///
/// **Not that order yet.** It starts as a copy of [`tail_reference`], call for call, so that R1.5's C-2 moves named lines and
/// every move shows in `stage_graph.txt`. Reads and writes as [`tail_reference`].
pub(crate) fn tail_causal(
    p: &WorldParams,
    s: &Settled<'_>,
    orogen_belt: Option<Vec<u8>>,
    land_at_remap: Option<Vec<bool>>,
    st: &mut GenState,
) {
    if p.carve_rivers {
        // The marks fall where the reference's do ([`tail_reference`] says why); `advance` never goes back.
        crate::progress::advance(crate::progress::EROSION);
        carve::light_block(p, s, st);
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
        crate::progress::advance(crate::progress::HYDROLOGY);
        let traced = carve::river_trace(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &st.geology, &st.field);
        let river = carve::river_carve(p, s.sea_level, &s.rock, traced, &mut st.geology, &mut st.field);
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
        crate::progress::advance(crate::progress::EROSION);
        crate::progress::advance(crate::progress::HYDROLOGY);
        crate::progress::advance(crate::progress::CLIMATE);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19 carve block", "ran" => p.carve_rivers, "field" => st.field, "rock_top" => st.geology.column().map(|c| &c.rock_top), "rock_sub" => st.geology.column().map(|c| &c.rock_sub), "contact" => st.geology.column().map(|c| &c.contact), "regolith" => st.geology.column().map(|c| &c.regolith), "volcanic_setting" => st.geology.column().map(|c| &c.volcanic_setting), "construction" => format!("{:?}", st.geology.column().map(|c| &c.construction)));
    passes::velocity_pass(p, s.sea_level, &st.rainfall, &mut st.field);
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
    passes::coastal_pass(p, Here(!p.carve_rivers), s.sea_level, &s.rock, &st.flow_discharge, &mut st.geology, &mut st.field);
    passes::hillslope_pass(p, s.world_top, &mut st.field);
    passes::evolve_cycles(
        p,
        s.sea_level,
        s.routing,
        &s.rock,
        s.climate_params,
        s.weather_params,
        s.stress_field,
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
        s.stress_field,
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
    late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);
    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, &mut st.field);
    late::supervolcano_row(p, s.sea_level, s.super_site, &mut st.volcanoes);
    let chan = st.river.as_ref().map(|r| r.channels.chan.as_slice());
    late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall, chan, &mut st.volcanoes, &mut st.field);
    late::flood_basalt_row(p, s.sea_level, s.base_raw, &st.field, &mut st.volcanoes);
    late::dry_active_craters(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::lava_benches(p, s.sea_level, st.volcanoes.as_ref(), &mut st.field);
    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);
}
