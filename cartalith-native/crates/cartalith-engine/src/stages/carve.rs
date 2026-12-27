//! Stage S19, the carve block, and its stages S19a to S19h: the erosion on the first rain, the rivers, and the climate
//! refresh. See the parent module for the rules these functions keep.

use super::{Causal, GenState, Here, RiverNetwork, Routing, Settled};
use crate::{sea_level_base_temps, Geology, RockContext, WorldParams};
use cartalith_climate::{
    apply_climate_moisture_correctors_with, apply_ocean_currents, compute_temperature, simulate_weather_with, ClimateParams, WeatherParams,
};
use cartalith_erosion::{recompute_resistance_after_erosion, CoastalParams, StreamPowerParams};
use cartalith_hydrology::{
    build_channels_routed_with, carve_channel_network, carve_graded_network, compute_flow_with, river_width_scale_k, routing_view_with,
    strahler_from_receivers, trace_river_polylines, valley_half_width, ChannelResult, RiverGrade,
};

/// **The light block, S19a to S19d**: the rivers' and slopes' erosion of the whole land on the first rain, and the rock it
/// exposes. A sub-driver, so its four stages keep one order and one `pre` whatever order the tail runs in. Called only with
/// `carve_rivers`. Reads `s`; rewrites `st` through the stages it calls.
pub(crate) fn light_block(p: &WorldParams, s: &Settled<'_>, st: &mut GenState) {
    // The surface before the block: the rebound's reference (S19a) and what S19d measures the cut from.
    let pre = st.field.clone();
    light_erosion(p, s.sea_level, &s.rock, s.constructed, s.uplift_field, &st.resistance_field, &st.rainfall, &pre, &mut st.geology, &mut st.field);
    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);
    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
    dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field);
}

/// **S19a, the light erosion** (stream power, then isostatic rebound): natural valley networks. DERIVES.
///
/// - Reads: `rainfall` (S17's), `resistance_field` (S7's), `uplift_field` (the uplift source: S4e's signed stress, or under RX-05 the belt's envelope), `pre` (the rebound's
///   reference), `rock`.
/// - Writes: `field`; the column when the rock processes are on, and its bed boundary, lifted by the rebound, also with
///   `rebound_lifts_beds`.
///
/// Skipped where S15 `constructed` the surface (Ruling BY).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
fn light_erosion(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    constructed: bool,
    uplift_field: &[f32],
    resistance_field: &[f32],
    rainfall: &[f32],
    pre: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // (1) light physical erosion pass -- natural, discharge-weighted
    // valley networks. `rainfall` here is still the PRE-carve field
    // JS computed in S17; refreshClimate() doesn't run again until
    // step (3), exactly matching the reference's own read order.
    // `max(4, round(iters·0.6))` today; GF-7's clock scales it by τ
    // (linear, §4.12) only with the processes on and τ ≠ 1.
    let light_iters = rock.clock.light_pass_iters(p.stream.iters).n;
    let stream_params = StreamPowerParams {
        k: p.stream.k,
        uplift: p.stream.uplift,
        deposit: p.stream.deposit,
        climate_k: p.stream.climate_k,
        iters: light_iters,
        resist: p.tect.resist,
        g: p.planet.g,
        world,
        sea: sea_level,
    };
    // GF-11 (§4.16, Ruling BY): once construction has denuded the
    // surface (the relief switch on, and not skipped) these two do not run; GF-12's
    // uplift-driven stage, which §4.16 puts in their place, is not built
    // (Ruling BY item 1), so nothing replaces them. That is the arm
    // GF-11's pre-registered bars were measured on.
    // `p.streak.skip_light_pass` is the streak spike's ablation (off at both
    // boundaries; `StreakSpikeParams`): it removes exactly these two calls.
    if !constructed && !p.streak.skip_light_pass {
        rock.stream_power(geology, field, uplift_field, resistance_field, rainfall, gw, gh, &stream_params);
        rock.rebound(geology, field, pre, gw, gh, p.tect.blur_r, world);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19a light stream power", "field" => field);
}

/// **S19b, the threshold hillslope** (GF-3, `GEOLOGY_FIRST_SCOPE.md` §4.3): slopes over their rock's angle shed talus.
/// Reads the column; writes `field` and the column. Nothing with the rock processes off (the app).
fn threshold_hillslope(p: &WorldParams, sea_level: f64, rock: &RockContext, geology: &mut Geology, field: &mut [f32]) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // GF-3 (§4.3): the threshold hillslope, in §3.1's order -- after
    // stream power and its rebound, before the channels are traced, so the
    // network and the carve describe the relaxed surface. It runs only
    // with `geology_processes` on, and only here: §3.1 places it once, in
    // the light pass that `carve_rivers` already gates (§3.2 item 2).
    rock.threshold_hillslope(geology, field, gw, gh, world, p.map_width_km, sea_level, p.peak_m);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19b threshold hillslope", "field" => field);
}

/// **S19c, karst** (GF-5, `GEOLOGY_FIRST_SCOPE.md` §4.6): dissolution on exposed soluble rock. Reads `rainfall` (S17's) and
/// the column; writes `field` and the column. Nothing with `geology_karst` off.
fn karst(p: &WorldParams, sea_level: f64, rock: &RockContext, rainfall: &[f32], geology: &mut Geology, field: &mut [f32]) {
    // GF-5 (§4.6, §3.1's order: after the threshold hillslope, before
    // glacial): karst dissolution on exposed soluble rock, reading the
    // priming climate's `rainfall` (the post-carve refresh is S19h).
    // Only with `geology_karst` on; otherwise no statement runs.
    rock.karst(p.geology_karst, geology, field, rainfall, sea_level, p.peak_m);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19c karst", "field" => field);
}

/// **S19d, dynamic lithology** (`recomputeResistanceAfterErosion`): the cut since `pre` exposes other rock. Reads `pre` and
/// `field`; writes `resistance_field`. Nothing with `tect.dynamic_lithology` off (both boundaries).
fn dynamic_lithology(p: &WorldParams, pre: &[f32], field: &[f32], resistance_field: &mut [f32]) {
    if p.tect.dynamic_lithology {
        // recomputeResistanceAfterErosion(reference HTML line 3144):
        // JS's own call site (`eroFinish`) passes no `opts`, so `k`
        // uses the function's built-in default of 6.0.
        recompute_resistance_after_erosion(resistance_field, pre, field, 6.0);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19d dynamic lithology", "resistance_field" => resistance_field);
}

/// **S19e, ice ahead of the trace** (GF-4, Ruling CH): the reference order's place for the ice on a world with the rock
/// processes on; every other world's ice is S20b, the same process under its own trace row.
/// Reads `temperature` (S17's, the only one yet); writes `field`, `resistance_field` and the column.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn rock_glacial(
    p: &WorldParams,
    here: Here,
    sea_level: f64,
    rock: &RockContext,
    temperature: &[f32],
    geology: &mut Geology,
    resistance_field: &mut [f32],
    field: &mut Vec<f32>,
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // GF-4 (Ruling CH; `GEOLOGY_FIRST_SCOPE.md` §3.2 item 2, §4.4): with
    // the processes on, glacial runs here, ahead of the trace and of the
    // coastal pass (§3.1's order: glacial, rebound, coastal), reading
    // rock, so the network and the carve describe the surface the ice
    // left. It reads the priming climate's `temperature` (the only one
    // computed by now; the post-carve refresh is S19h). Off -- the app
    // and the parity path -- it stays in S20's passes, after the
    // trace, rock-blind, as before. This moves every processes-on world
    // that runs glacial (the app's own parameters do); none ships.
    if here.0 && p.passes.glacial {
        rock.glacial(geology, resistance_field, field, temperature, gw, gh, sea_level, world, p);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19e rock glacial", "field" => field, "resistance_field" => resistance_field);
}

/// **S19f, the coastal pass ahead of the trace** (GF-4, `GEOLOGY_FIRST_SCOPE.md` §4.5), with `passes.coastal`; in the reference's
/// order a world without a carve runs it in S20, in the causal one every world runs it here. Reads `rainfall` through its own flow over `routing`; writes `field` and the column.
pub(crate) fn coastal(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // GF-4 (`GEOLOGY_FIRST_SCOPE.md` §3.2 item 2, §4.5): the coastal pass
    // runs here, ahead of the trace, whenever it is on, so the channel
    // network and the carve describe the surface it leaves. After the
    // trace (where it ran until GF-4) it turned land the trace had
    // already routed through into sea: measured on the app's own worlds
    // with the pass on, 154 to 1 933 ocean cells on river paths per seed
    // at 2048 x 1311 against B8's hard 0, and 0 on every seed after the
    // move (`cartalith-godot/tests/params_it/gf4_glacial_coastal.rs`, `gf4_bars`;
    // `GEOLOGY_FIRST_SCOPE.md` §7 "GF-4 measured"). Off -- the app and the parity path today --
    // nothing here runs. With `carve_rivers` off there is no trace, and
    // the pass stays in S20's passes.
    //
    // Its estuary cut reads a discharge; here that is the same quantity
    // the passes block used to hand it (rain-weighted flow over the
    // routing surface), taken on this pre-trace surface, so it costs one
    // extra flow accumulation on worlds with the pass on.
    if p.passes.coastal {
        let route = routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt);
        let coast_flow = compute_flow_with(gw, gh, &route, Some(rainfall), true, world, routing.rough.as_ref());
        drop(route);
        rock.coastal(
            geology,
            field,
            &coast_flow,
            gw,
            gh,
            sea_level,
            world,
            p.planet.g,
            &CoastalParams {
                wave_str: p.passes.wave_str,
                estuary_depth: p.passes.estuary_depth,
                marsh_band: p.passes.marsh_band,
                // Saturating in τ when GF-7's clock acts (§4.12).
                passes: rock.clock.coastal_passes(p.passes.coastal_passes).n,
            },
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19f coastal", "field" => field);
}

/// What [`river_trace`] hands [`river_carve`]: the network on the uncarved surface, and what the carve cuts it with.
pub(crate) struct TracedRivers {
    /// The channel network, its `slope` released and its drawn `intensity` stamped.
    ch: ChannelResult,
    /// Strahler order per cell.
    order: Vec<i16>,
    /// Each run as a polyline, in cells.
    polys: Vec<Vec<(f64, f64)>>,
    /// Each run's carve half-width, in cells.
    half_ws: Vec<f64>,
    /// The depression-filled routing surface, whose filled hollows the carve leaves standing as lakes; `None` without
    /// integrated drainage, where nothing is filled.
    lake_surface: Option<Vec<f32>>,
    /// The discharge the network was found with, rain-weighted cells: what a river of the causal order cuts its bed by.
    flow: Vec<f32>,
}

/// **The river network of a land**, as the trace finds it: the routing surface, the discharge over it on karst's runoff, and the
/// channels. The first half of [`river_trace`], and all of K2 ([`super::late::water_sites`]), so the two agree on what a river is.
/// Not a stage: it prints no trace row. Writes nothing.
#[allow(clippy::type_complexity)] // three products of one pass, named by both callers
pub(super) fn network<'a>(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &Geology,
    field: &'a [f32],
) -> (std::borrow::Cow<'a, [f32]>, Vec<f32>, ChannelResult) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // One routing surface for BOTH trees -- the accumulation and the
    // channel network's own receivers (`RC_ENGINE_CHANGES.md` §6g: filling
    // one and not the other makes the flow and the traced network describe
    // two different objects). Slope stays on the real field inside
    // `build_channels_routed`.
    let route = routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt);
    // GF-5 (§4.6, §3.1: "flow uses permeability-reduced runoff"): with
    // `geology_karst` on, the network's accumulation seeds with the
    // runoff permeable outcrops leave at the surface; off, `rainfall`
    // itself (borrowed: the same call as before).
    let runoff = rock.runoff(p.geology_karst, geology, field, rainfall, sea_level);
    let flow_for_network = compute_flow_with(gw, gh, &route, Some(&runoff), true, world, routing.rough.as_ref());
    drop(runoff);

    // (2) vector network -> distance-field channel carve + lock
    let ch = build_channels_routed_with(
        field,
        &route,
        &flow_for_network,
        gw,
        gh,
        sea_level,
        world,
        p.river_density,
        p.map_width_km,
        // The integrated path drops the slope ease away from density 1
        // (`build_channels_routed`'s `integrated` section, owner
        // 2026-10-05); off, this is the reference's threshold.
        routing.integrate,
        // Ruling ER: channels follow the rough accumulation tree.
        routing.rough.as_ref(),
    );
    (route, flow_for_network, ch)
}

/// **S19g1, the river trace** (the first half of the census's S19g): flow, the channel network, orders, polylines and widths. DERIVES.
///
/// Reads `field`, `rainfall` (S17's in the reference's order, the rain of the land before it was eroded; K1's in the causal one), the
/// column (karst runoff, carve widths) and `routing`. Writes nothing but its result. After every erosion of the block, so the network describes the surface it is cut into. In the
/// reference's order later field writers leave the channels and orders stale; in the causal order there are none but the carve.
pub(crate) fn river_trace(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    rainfall: &[f32],
    geology: &Geology,
    field: &[f32],
) -> TracedRivers {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let (route, flow_for_network, mut ch) = network(p, sea_level, routing, rock, rainfall, geology, field);
    // Kept past the channel build for one more reader: the carve
    // leaves the depressions this surface fills standing as lakes rather
    // than trenching their rims (`carve_channel_network`, Ruling BD). Only
    // the integrated surface is an owned fill; without integration it is
    // the field itself, and there are no filled depressions to keep.
    let lake_surface: Option<Vec<f32>> = match route {
        std::borrow::Cow::Owned(v) => Some(v),
        std::borrow::Cow::Borrowed(_) => None,
    };
    // `MEMORY_OPTIMIZATION_SCOPE.md` R2: `ChannelResult::slope` has no
    // reader anywhere in this workspace -- `strahler_from_receivers` and
    // `trace_river_polylines` below take `recv`/`chan` only, and the
    // slope-area test that produced it already consumed it inside
    // `build_channels`. Released here rather than deleted from
    // `build_channels` itself, because `golden_parity_river.rs` asserts
    // it cell for cell against the JS reference and that check is worth
    // more than the transient it costs for the length of one call.
    // 10.24 MiB a world at 2048x1311, off the resident set for good.
    ch.slope = Vec::new();
    let order = strahler_from_receivers(&ch.recv, &flow_for_network, &ch.chan);
    let polys = trace_river_polylines(&order, &ch.recv, gw, gh, 1);

    let width_k = river_width_scale_k(p.map_width_km);

    // The drawn river's width, which until 2026-08-30 did not exist: the
    // renderer tested `chan[i] != 0`, so every river was one grid cell
    // wide whatever its order and whatever the world's real extent. This
    // is the reference's own disc stamp (HTML 4528-4543), and it is
    // computed here rather than in `build_channels` because it needs
    // Strahler order, which is `strahler_from_receivers`' output above.
    //
    // Costs one `gw*gh` f32 grid, and is skipped entirely when the stamp
    // would be uniform anyway -- see `stamp_river_intensity`'s own note on
    // the 0.5 half-width floor, which binds at world scale.
    //
    // `river_render_area_bar` is recorded as v2.72's second, independent
    // gate -- "a detection ease is not a display threshold" -- but v2.72
    // is not a real source version (owner, 2026-09-28); this gate is a
    // port-original improvement, not a v2.72 port -- see `STATUS.md` --
    // on top of
    // `river_flow_thresh`'s own already-eased channelization threshold
    // above. See `stamp_river_intensity`'s own doc comment for why this
    // is a per-cell drainage bar and not a re-use of `river_flow_thresh`.
    ch.intensity = cartalith_hydrology::stamp_river_intensity(
        field,
        &flow_for_network,
        &ch.chan,
        &ch.recv,
        &order,
        gw,
        gh,
        world,
        cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
        width_k,
        cartalith_hydrology::river_render_area_bar(p.map_width_km),
    );

    let mut half_ws: Vec<f64> = polys
        .iter()
        .map(|poly| {
            let &(lx, ly) = poly.last().expect("trace_river_polylines only returns polylines with >=2 points");
            let li = ((ly as i64) * gw as i64 + lx as i64).clamp(0, (gw * gh) as i64 - 1) as usize;
            valley_half_width(order[li]) * width_k
        })
        .collect();
    // `carveRiverValleys`' per-run `enforceChannelDescent` loop, replaced
    // by one carve over the whole network (Ruling BD, RV-1): the per-run
    // loop left pits at confluences, on every diagonal step and wherever a
    // lowland floor walked under sea level, and `build_water_bodies`
    // classified each one as a lake. See `carve_channel_network`.
    // GF-6 (§4.7): with `geology_carve` and the rock gate on, each run's
    // half-width takes its `ω`; off, nothing here runs.
    rock.carve_widths(p.geology_carve, geology, field, gw, gh, sea_level, &polys, &mut half_ws);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19g1 river trace", "recv" => ch.recv, "chan" => ch.chan, "intensity" => ch.intensity, "order" => order, "runs" => polys.len(), "half_ws" => half_ws, "lake_surface" => lake_surface);
    TracedRivers { ch, order, polys, half_ws, lake_surface, flow: flow_for_network }
}

/// **S19g, the river carve** (the census's S19g, second half; Ruling BD, RV-1; `carve_channel_network`): cuts the traced network into the
/// surface. DERIVES.
///
/// How deep a bed lies is the driver's to say: in the reference's order it falls by a fixed share of the height scale at every cell
/// ([`carve_channel_network`]), with `causal` by the river's discharge and the distance ([`carve_graded_network`], Ruling LC items 31
/// and 38).
///
/// Consumes the trace. Writes `field`, the column's regolith when the rock processes are on, and the returned
/// [`RiverNetwork`]. Its `river_floor` is the carved height **here**: in the reference's order S20 to S24 can move those
/// cells after it, in the causal one nothing does (invariant I-2 of `CAUSAL_ORDER_DESIGN.md` §4.4).
pub(crate) fn river_carve(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    traced: TracedRivers,
    causal: Causal,
    geology: &mut Geology,
    field: &mut [f32],
) -> RiverNetwork {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let TracedRivers { ch, order, polys, half_ws, lake_surface, flow } = traced;
    let mut rmask = vec![0u8; gw * gh];
    let mut rfloor = vec![0f32; gw * gh];
    // GF-2 (§4.9): the carve lowers the surface, so it strips regolith
    // before bedrock like any erosion.
    let pre_carve = rock.on.then(|| field.to_vec());
    // The streak spike's ablation (`StreakSpikeParams`, off at both
    // boundaries): `skip_channel_carve` cuts nothing. Off, this is
    // `carve_channel_network` by control flow.
    let cut = if p.streak.skip_channel_carve {
        Vec::new()
    } else {
        let lakes = lake_surface.as_deref();
        // LC-32: a valley beside the date line has both its sides, in both orders.
        let wraps = world && p.seam_fit;
        if causal.0 {
            let grade = RiverGrade { order: &order, flow: &flow, cell_km: p.map_width_km / gw as f64, unit_m: p.peak_m / (1.0 - sea_level) };
            carve_graded_network(field, gw, gh, world, wraps, &polys, &half_ws, &ch.recv, lakes, sea_level, &grade)
        } else {
            carve_channel_network(field, gw, gh, world, wraps, &polys, &half_ws, &ch.recv, lakes, sea_level, 0.0006)
        }
    };
    for i in cut {
        rmask[i] = 1;
    }
    rock.strip(geology, pre_carve.as_deref(), field);
    drop((lake_surface, flow));
    for (i, &m) in rmask.iter().enumerate() {
        if m != 0 {
            rfloor[i] = field[i];
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19g channels and carve", "field" => field, "recv" => ch.recv, "chan" => ch.chan, "intensity" => ch.intensity, "order" => order, "river_mask" => rmask, "river_floor" => rfloor);
    RiverNetwork { channels: ch, stream_order: order, river_mask: rmask, river_floor: rfloor }
}

/// **K5, the lithology after the carve** (FR-1's fault 10, Ruling LC item 22; the causal order's own stage): the river carve, the
/// deepest cut, exposes other rock as the erosion before it did ([`dynamic_lithology`], the same kernel and constant).
///
/// Reads `uncut`, the land before the carve, and `field`; writes `resistance_field`. `uncut` is `None` exactly when
/// `tect.dynamic_lithology` is off (both boundaries), and nothing runs. The reference's order must never call it: there
/// `resistance_field` keeps the strength from before the carve, and a gorge floor reads as soft as the plateau beside it.
pub(crate) fn carve_lithology(uncut: Option<Vec<f32>>, field: &[f32], resistance_field: &mut [f32]) {
    if let Some(uncut) = uncut {
        recompute_resistance_after_erosion(resistance_field, &uncut, field, 6.0);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K5 lithology after carve", "resistance_field" => resistance_field);
}

/// **S19h, the refresh after the carve** (`computeFlow(true); refreshClimate();`): discharge, temperature and rain on the
/// carved land. REPLACES all three.
///
/// Reads the carved `field` and the **priming** `rainfall`, which weights the discharge before the new rain is simulated:
/// the reference's order, and the opposite of [`crate::refresh_climate`]'s, which simulates first. The two are not duplicates and
/// must never be merged. This one belongs to the reference's order alone, where the goldens pin it. The
/// causal order has two refreshes, before the ice and after the last field writer, and both are [`crate::refresh_climate`].
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn postcarve_refresh(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    field: &[f32],
    temperature: &mut Vec<f32>,
    rainfall: &mut Vec<f32>,
    flow_discharge: &mut Vec<f32>,
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    *flow_discharge = {
        let route = routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt);
        compute_flow_with(gw, gh, &route, Some(rainfall), true, world, routing.rough.as_ref())
    };
    *temperature = compute_temperature(gw, gh, field, None, climate_params);
    // CPU on both paths, as S17's (Ruling EZ item 3).
    *rainfall = simulate_weather_with(gw, gh, field, p.climate.w_iters, 0.0, weather_params, p.climate.rain_upsample());
    apply_climate_moisture_correctors_with(
        gw,
        gh,
        field,
        flow_discharge,
        rainfall,
        sea_level,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        p.climate.zonal_k,
        p.climate.rain_upsample(),
    );
    // applyOceanCurrents() -- refreshClimate()'s own next step
    // (reference HTML line 8783: `computeFlow(true); refreshClimate();`).
    if p.climate.currents {
        apply_ocean_currents(
            gw,
            gh,
            field,
            temperature,
            rainfall,
            sea_level,
            world,
            p.climate.lat_n,
            p.climate.lat_s,
            sea_level_base_temps(p).0,
            sea_level_base_temps(p).1,
            p.planet.axial_tilt_deg,
            p.planet.rotation_hours,
            p.climate.wind_manual,
            p.climate.wind_dir_deg,
            p.climate.press_k,
            p.climate.current_k,
            weather_params.shelf,
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S19h refresh", "flow_discharge" => flow_discharge, "temperature" => temperature, "rainfall" => rainfall);
}

/// What the switch hands the river carve.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects (LC-32): a river's valley goes over the date line on a planet with `seam_fit`, in both orders, and never on a planet without it or on a
    /// regional map with it. MUTATION: `world && p.seam_fit` in [`river_carve`] as `world`, as `p.seam_fit` or as `false`.
    #[test]
    fn a_valley_goes_over_the_line_on_a_planet_with_the_switch_only() {
        let (gw, gh) = (32usize, 24usize);
        let n = gw * gh;
        for (world, fit, causal) in [(true, true, false), (true, true, true), (true, false, false), (true, false, true), (false, true, false), (false, true, true)] {
            let mut p = WorldParams::defaults(gw, gh, 1);
            (p.world, p.seam_fit, p.map_width_km) = (world, fit, 32.0);
            // One wide river down the second column.
            let run: Vec<(f64, f64)> = (2..gh - 2).map(|y| (1.5, y as f64 + 0.5)).collect();
            let mut recv = vec![-1i32; n];
            (2..gh - 3).for_each(|y| recv[y * gw + 1] = ((y + 1) * gw + 1) as i32);
            let ch = ChannelResult { recv, chan: vec![0; n], slope: Vec::new(), intensity: Vec::new() };
            let traced = TracedRivers { ch, order: vec![5; n], polys: vec![run], half_ws: vec![5.0], lake_surface: None, flow: vec![5.0e4; n] };
            let before: Vec<f32> = (0..n).map(|i| 0.9 - 0.004 * (i / gw) as f32).collect();
            let mut f = before.clone();
            let mut geology = Geology::Absent(crate::GeologyAbsent::ModelOff);
            let rock = crate::stages::surface::rock_context(&p, 0.42, 1.0, &geology);
            river_carve(&p, 0.42, &rock, traced, Causal(causal), &mut geology, &mut f);
            assert!((0..n).any(|i| i % gw == 0 && f[i] < before[i]), "premise: the valley is cut");
            assert_eq!((0..n).any(|i| i % gw == gw - 1 && f[i] < before[i]), world && fit, "planet {world}, switch {fit}, causal {causal}");
        }
    }
}
