//! **Stage S20, the generation-time erosion passes** (`ErosionPassParams`): the reference's manual erosion ops, one function
//! each, S20a to S20i. The app runs the ice only; with every toggle off (the parity default) none does anything. Each tests its
//! own toggle and prints its trace row either way. Their order is the tail driver's ([`crate::tails`]); in the reference's, the
//! ice reads the last climate there is (S19h's, or S17's on a world without a carve) and the rivers are not traced again
//! after them; in the causal one they run between the light erosion and the rivers, and K1 and K6 are that order's refreshes. See the parent module for the rules these functions keep.

use super::{Here, Routing};
use crate::{refresh_climate_routed, Geology, RockContext, WorldParams};
use cartalith_climate::tides::{compute_tide_field, TideParams};
use cartalith_climate::{ClimateParams, WeatherParams};
use cartalith_erosion::{
    apply_tidal_sedimentation, recompute_resistance_after_erosion, route_sediment, velocity_erode_kernel, CoastalParams, StreamPowerParams,
    VelocityParams,
};
use cartalith_hydrology::compute_flow_routed_with;

/// **S20a, velocity erosion** (`passes.velocity`; reference HTML line 3995): a shallow-water simulation. Reads `rainfall`;
/// writes `field`.
pub(crate) fn velocity_pass(p: &WorldParams, sea_level: f64, rainfall: &[f32], field: &mut [f32]) {
    let (gw, gh) = (p.gw, p.gh);
    let q = &p.passes;
    if q.velocity {
        // veloParams() (reference HTML line 3995), verbatim -- including
        // its own `Math.max(10,Math.min(160,...))` on the iteration count.
        let vp = VelocityParams {
            iters: q.velo_iters.clamp(10, 160),
            dt: 0.02,
            gravity: 9.8 * p.planet.g,
            rain_rate: 0.012,
            evap: 0.05,
            capacity: 0.5 + 1.5 * q.velo_strength,
            erode_k: 0.05 + 0.5 * q.velo_strength,
            deposit_k: 0.25,
            min_slope: 0.001,
            centrifugal_k: 1.4 * q.velo_meander,
            sea: sea_level,
        };
        // The returned water/vx/vy are the reference's Velocity debug
        // view and Pillar-3 flow-map, neither of which this port has a
        // consumer for -- dropped rather than carried on `WorldState`.
        // `veloFinish()` is deliberately *not* an isostatic rebound: the
        // reference's own comment says so ("it's a full hydraulic sim").
        let _ = velocity_erode_kernel(field, Some(rainfall), gw, gh, &vp);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20a velocity", "ran" => q.velocity, "field" => field);
}

/// **S20b, the ice** (`passes.glacial`): the app's one pass. Reads `temperature` (S19h's, or S17's without a carve; K1's, of the
/// very land it meets, in the causal order); writes `field`, `resistance_field` and the column. The reference order runs it here on
/// every world whose ice S19e did not run, the causal order on every world.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn glacial_pass(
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
    let q = &p.passes;
    if here.0 && q.glacial {
        rock.glacial(geology, resistance_field, field, temperature, gw, gh, sea_level, world, p);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20b glacial", "ran" => here.0 && q.glacial, "field" => field, "resistance_field" => resistance_field, "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith));
}

/// **S20c, the coastal pass on the discharge it is handed** (`passes.coastal`): the reference order's place for it on a world
/// without a carve (S18's `flow_discharge`); S19f, which accumulates its own flow, serves every other. Writes `field` and the
/// column.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn coastal_pass(
    p: &WorldParams,
    here: Here,
    sea_level: f64,
    rock: &RockContext,
    flow_discharge: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let q = &p.passes;
    if here.0 && q.coastal {
        rock.coastal(
            geology,
            field,
            flow_discharge,
            gw,
            gh,
            sea_level,
            world,
            p.planet.g,
            &CoastalParams {
                wave_str: q.wave_str,
                estuary_depth: q.estuary_depth,
                marsh_band: q.marsh_band,
                // Saturating in τ when GF-7's clock acts (§4.12).
                passes: rock.clock.coastal_passes(q.coastal_passes).n,
            },
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20c coastal", "ran" => here.0 && q.coastal, "field" => field, "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith));
}

/// **S20d, hillslope diffusion** (`passes.hillslope`). Reads and writes `field`.
pub(crate) fn hillslope_pass(p: &WorldParams, world_top: f32, field: &mut [f32]) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let q = &p.passes;
    if q.hillslope {
        // The one call site that knows the map's real extent, so the one
        // that can correct for it. `diffuse_d` is a coefficient over a
        // one-cell Laplacian, so it must scale as 1/cell_km^2; without
        // this a 5 km region and a 40 000 km world diffused identically,
        // wrong by the same 64 000 000x factor `DECISIONS.md` §7l cites
        // for craters. Exactly 1.0 at the app's own 800 km / 2048 default,
        // so nothing moves there. `DECISIONS.md` §7m.
        let d_scale =
            cartalith_erosion::hillslope_extent_scale(p.map_width_km, gw, q.diffuse_d);
        // `world_top`: 1.0 unless Ruling DB's higher ceiling is on.
        cartalith_erosion::hillslope_diffuse_to(field, gw, gh, q.diffuse_passes, q.diffuse_d, d_scale, world, world_top);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20d hillslope", "ran" => q.hillslope, "field" => field);
}

/// **S20e, `evolveCoupled(cycles)`** (`passes.evolve_cycles`; reference HTML lines 4270-4279): stream power, rebound, the resistance
/// update and a climate refresh per cycle, so each cycle's rain follows the last one's relief. Writes everything it takes
/// by `&mut`. Nothing at 0 cycles (both boundaries).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn evolve_cycles(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    uplift_field: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
    resistance_field: &mut [f32],
    temperature: &mut Vec<f32>,
    rainfall: &mut Vec<f32>,
    flow_discharge: &mut Vec<f32>,
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let q = &p.passes;
    // ---- evolveCoupled(cycles) (reference HTML lines 4270-4279) ----
    // Pure orchestration in the reference too; the per-cycle
    // `refreshClimate()` is the whole point -- the rain driving the next
    // cycle's incision reflects the orography the last one built.
    for _ in 0..q.evolve_cycles.max(0) {
        let pre = field.to_vec();
        let sp = StreamPowerParams {
            k: p.stream.k,
            uplift: p.stream.uplift,
            deposit: p.stream.deposit,
            climate_k: p.stream.climate_k,
            // evolveCoupled's own `Math.max(4,Math.round(iters*0.6))`,
            // scaled by GF-7's clock only when it acts (§4.12).
            iters: rock.clock.light_pass_iters(p.stream.iters).n,
            resist: p.tect.resist,
            g: p.planet.g,
            world,
            sea: sea_level,
        };
        rock.stream_power(geology, field, uplift_field, resistance_field, rainfall, gw, gh, &sp);
        rock.rebound(geology, field, &pre, gw, gh, p.tect.blur_r, world);
        if p.tect.dynamic_lithology {
            recompute_resistance_after_erosion(resistance_field, &pre, field, 6.0);
        }
        refresh_climate_routed(
            p,
            sea_level,
            routing,
            field,
            climate_params,
            weather_params,
            temperature,
            rainfall,
            flow_discharge,
        );
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20e evolve cycles", "ran" => q.evolve_cycles > 0, "field" => field, "resistance_field" => resistance_field, "temperature" => temperature, "rainfall" => rainfall, "flow_discharge" => flow_discharge, "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith));
}

/// **S20f, `depositSediment()`** (`passes.sediment_fill`; reference HTML lines 4310-4320): erodes, then routes what was cut to where
/// the flow drops it. Reads `rainfall`, `resistance_field`, `uplift_field`; writes `field`, the column and
/// `flow_discharge` (the carved surface's, which S20i replaces).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn sediment_fill(
    p: &WorldParams,
    sea_level: f64,
    routing: &Routing,
    rock: &RockContext,
    uplift_field: &[f32],
    resistance_field: &[f32],
    rainfall: &[f32],
    geology: &mut Geology,
    field: &mut [f32],
    flow_discharge: &mut Vec<f32>,
) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let q = &p.passes;
    if q.sediment_fill {
        let pre = field.to_vec();
        let sp = StreamPowerParams {
            k: p.stream.k,
            uplift: p.stream.uplift,
            deposit: p.stream.deposit,
            climate_k: p.stream.climate_k,
            // `iters` today; `max(4, round(iters·τ))` when GF-7's clock
            // acts (§4.12).
            iters: rock.clock.sediment_fill_iters(p.stream.iters).n,
            resist: p.tect.resist,
            g: p.planet.g,
            world,
            sea: sea_level,
        };
        rock.stream_power(geology, field, uplift_field, resistance_field, rainfall, gw, gh, &sp);
        // the eroded column *is* the sediment supply
        let mut supply = vec![0f32; gw * gh];
        for i in 0..gw * gh {
            let d = (pre[i] as f64 - field[i] as f64) as f32;
            if d > 0.0 {
                supply[i] = d;
            }
        }
        // discharge on the carved surface, before routing
        *flow_discharge =
            compute_flow_routed_with(gw, gh, field, Some(rainfall), true, world, sea_level, routing.integrate, routing.rough.as_ref(), routing.tilt);
        // GF-2 (§4.9): what routing deposits is regolith.
        let pre_route = rock.on.then(|| field.to_vec());
        route_sediment(field, flow_discharge, &supply, gw, gh, sea_level, q.sediment_capacity, world);
        rock.deposit(geology, pre_route.as_deref(), field);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20f sediment fill", "ran" => q.sediment_fill, "field" => field, "flow_discharge" => flow_discharge, "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith));
}

/// **S20g, `applyTidalSedimentation()`** (`passes.tidal_flats`; reference HTML lines 4324-4334): mudflats. Reads and writes `field`.
///
/// Last, as it is in the reference's own source order (immediately
/// after `depositSediment`), and because mudflats accrete onto the
/// coastline the passes above finished shaping.
///
/// The reference's own `if(!tideField) return;` gate is satisfied here
/// by *building* the field: `refreshTides()` recomputes it from the
/// live surface, so reading it off the just-finished `field` is the
/// reference's own ordering, not a shortcut. No geoid (`None`) --
/// `PlanetParams` carries none, the same reasoning `compute_temperature`
/// and `simulate_weather` already give for their own `None`.
///
/// `wrap: p.world` (RX-07, Ruling LC item 32): on a planet the tide sees land across the date line, as the Tides layer
/// does. No switch: no JS golden and no reference world runs this pass on a planet, and a region is unchanged.
pub(crate) fn tidal_flats(p: &WorldParams, sea_level: f64, field: &mut [f32]) {
    let (gw, gh) = (p.gw, p.gh);
    let q = &p.passes;
    if q.tidal_flats {
        let tide = compute_tide_field(
            gw,
            gh,
            field,
            None,
            sea_level,
            &TideParams { g: p.planet.g, wrap: p.world, unit: cartalith_terrain::sea_floor::ordinary_unit(sea_level, p.sea_floor_earth), ..TideParams::default() },
        );
        apply_tidal_sedimentation(field, &tide, sea_level, gw, gh, q.tidal_k);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20g tidal flats", "ran" => q.tidal_flats, "field" => field);
}

/// **S20h, `erodeFinish`'s own clamp statement** (reference HTML line 3894),
/// borrowed from the droplet op's tail. **A deliberate deviation,
/// disclosed** (`CLAUDE.md`'s no-silent-deviation rule): the reference
/// runs this clamp only after the droplet pass, and `veloFinish` /
/// `routeSediment` genuinely can leave a cell outside 0..1 -- velocity
/// erosion carries only a +-1e9 finite guard, and sediment routing adds
/// without an upper bound. In the reference that is a transient a user
/// sees and re-runs past; here it would be baked into a `WorldState`
/// whose 0..1 field range every downstream stage and the renderer both
/// assume (and `generate_terrain`'s own end-to-end test asserts).
/// Applied once for the sequence, after the last pass, so no pass reads
/// a clamped value the reference would have left unclamped; with no pass
/// on (the parity default) nothing is clamped.
/// Not `f32::clamp`: this is the reference's own two-statement
/// `if(f<0)f=0; else if(f>1)f=1;`, transcribed -- the same reason
/// `cartalith_erosion::passes` gives for its own copy of this shape.
///
/// The top is `world_top`, exactly 1.0 unless the world was generated
/// under Ruling DB item 3's higher ceiling, where a clamp at 1 would
/// cut every summit back to the flat cap the ruling removes; the 0..1
/// assumption above then reads 0..`world_top`.
#[allow(clippy::manual_clamp)]
pub(crate) fn erode_finish_clamp(p: &WorldParams, world_top: f32, field: &mut [f32]) {
    if p.passes.any() {
        for v in field.iter_mut() {
            if *v < 0.0 {
                *v = 0.0;
            } else if *v > world_top {
                *v = world_top;
            }
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20h clamp", "field" => field);
}

/// **S20i, the refresh after the passes** ([`crate::refresh_climate`]), on a world with any pass on: `temperature`, `rainfall` and
/// `flow_discharge` on the field the passes left. REPLACES all three, and reads none of them. The last write of each on such
/// a world, although S21 to S24 move the field after it; with no pass on, S19h's stay.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn passes_refresh(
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
    // `computeFlow(true); refreshClimate();` -- the tail every one of
    // these ops has in the reference, paid once for the whole sequence
    // rather than once per pass. Composing several of them in one run is
    // this port's own addition (the reference never does), so there is no
    // reference behaviour to differ from here -- see `ErosionPassParams`.
    if p.passes.any() {
        refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20i refresh", "temperature" => temperature, "rainfall" => rainfall, "flow_discharge" => flow_discharge);
}

/// **K1, the climate on the eroded land** (CO-8; owner Ruling LC item 22; the causal order's own stage): [`crate::refresh_climate`] on the
/// land the ice is about to meet. REPLACES `temperature`, `rainfall` and `flow_discharge`, and reads none of them.
///
/// Read by the ice (its temperature), the coastal pass, the river trace and [`super::late::water_sites`] (its rain).
/// Runs on every world, under no toggle, so none of those ever meets a missing or an older value. Nothing may move
/// the land between it and the ice (I-4): that is what puts the ice where the climate allows it.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn climate_on_eroded(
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
    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K1 climate on eroded", "temperature" => temperature, "rainfall" => rainfall, "flow_discharge" => flow_discharge);
}

/// **K6, the closing refresh** (Q-2, RX-01; the causal order's own stage): [`crate::refresh_climate`] on the finished land, so the world's
/// stored climate and discharge are its own, and a recompute with nothing edited changes nothing. REPLACES `temperature`,
/// `rainfall` and `flow_discharge`, and reads none of them.
///
/// Runs on every world, under no toggle (the reference's S20i runs only with a pass on), and after it nothing may move the land
/// (I-3).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn closing_refresh(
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
    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "K6 closing refresh", "temperature" => temperature, "rainfall" => rainfall, "flow_discharge" => flow_discharge);
}
