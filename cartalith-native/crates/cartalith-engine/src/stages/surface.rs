//! Stages S14 to S18: the rock under the settled relief, and the first drainage and climate on it, before anything erodes.
//! See the parent module for the rules these functions keep.

use super::{BeltRockRecord, Cb7Record, Here, Routing};
use crate::{geo_clock, sea_level_base_temps, Geology, GeologyAbsent, RockContext, WorldParams};
use cartalith_climate::{
    apply_climate_moisture_correctors_with, apply_ocean_currents, compute_temperature, simulate_weather_with, ClimateParams, WeatherParams,
};
use cartalith_hydrology::{compute_flow_with, routing_view_with};
use cartalith_terrain::StressResult;
use std::sync::Arc;

/// **S14, the geology column** (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1): the rock under every cell, and the volcano
/// table the world keeps (`None` when empty). DERIVES from the relief and the tectonics.
///
/// - Reads: `field`, `sea_level`, `base_raw`, `stress`'s boundaries, `volcanic_field`, `volcano_trace` (by value: this is
///   its last reader), `belt_rock` and `cb7_rock` (the belt's stage 6 and CB-8's cut), `cover` (S4l's, by value likewise).
/// - Writes: nothing but its result.
///
/// Here because every input is final and none is a product of erosion or climate. The bed boundary is an absolute height, so
/// erosion after this exposes the right rock to every reader that passes the current field. With `geology_processes` off (the
/// app) karst (S19c, its own switch) still writes the column, and a rebound lifts the boundary with the land only with
/// `rebound_lifts_beds`; the regolith stays as made (`stage_graph.txt`, `geology <- field`).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn geology_column(
    p: &WorldParams,
    sea_level: f64,
    base_raw: &[f32],
    stress: &StressResult,
    volcanic_field: &[f32],
    mut volcano_trace: Option<cartalith_terrain::VolcanoTrace>,
    belt_rock: Option<&BeltRockRecord>,
    cb7_rock: Option<&Cb7Record>,
    mut cover: Option<cartalith_terrain::geology::cover::Cover>,
    field: &[f32],
) -> (Geology, Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // ---- GEOLOGY (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1) ----
    // After volcanism, craters, the clamp and sea level; before the first
    // flow. Every input is final here and none is a product of erosion or of
    // climate -- which is what makes this the model and not the legacy
    // `build_lithology` label (defined on the finished, eroded, rained-on
    // surface). With `geology_processes` on (GF-2) the landform stages
    // read it through `RockContext` (§4.1, §4.2, §4.9).
    let geology = if p.geology_model {
        let row_lat: Vec<f64> =
            (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
        let cell_km = p.map_width_km / gw as f64;
        // C-10: where no causal belt has set the cover's depths before eroding (S4k; the first call counts), they are read here, on the
        // ground without its volcanoes.
        if let Some(c) = cover.as_mut() {
            let ground = without_volcanoes(field, volcanic_field, volcano_trace.as_ref());
            c.set_depth(&cartalith_terrain::geology::cover::Ground {
                field: &ground,
                sea: sea_level,
                m_per_unit: p.peak_m / (1.0 - sea_level).max(1e-6),
                zone: belt_rock.map(|b| b.0.as_slice()),
                lift_m: &[],
            });
        }
        Geology::Column(Box::new(cartalith_terrain::geology::build_geology(&cartalith_terrain::geology::GeologyInputs {
            gw,
            gh,
            world,
            seed: p.tect.seed,
            field,
            sea_level,
            peak_m: p.peak_m,
            crust: base_raw,
            boundary_mask: &stress.boundary_mask,
            boundary_type: &stress.boundary_type,
            volcanic_field,
            volcano: volcano_trace.as_ref(),
            row_lat_deg: &row_lat,
            blur_r: p.tect.blur_r,
            // LB-4 (owner Ruling KE LD5): where BR-2's belts were drawn, a collision's rock follows their zones in km.
            // CB-7 (`tect.belt_rock`): stage 6 cut as CB-8 cut it (`None` with the switch off: LB-4 as before).
            belt: belt_rock.map(|(zone, fold, frame)| cartalith_terrain::geology::BeltRock {
                zone,
                frame: *frame,
                fold,
                cb7: cb7_rock.map(|(beds, cut_m)| cartalith_terrain::geology::Cb7Rock { beds, cut_m }),
            }),
            cover: cover.as_ref().map(|cover| cartalith_terrain::geology::CoverRock {
                cover,
                cell_km,
                cut_m: cb7_rock.map_or(&[], |(_, cut_m)| cut_m.as_slice()),
            }),
        })))
    } else {
        Geology::Absent(GeologyAbsent::ModelOff)
    };
    // VA-1: keep the edifice table (small: one record per volcano) and drop
    // the per-cell winner, which nothing after the geology stage reads. An
    // empty table is no record (`WorldState::volcanoes`' doc).
    let volcanoes = volcano_trace.take().map(|t| t.edifices).filter(|e| !e.is_empty()).map(Arc::new);
    drop(volcano_trace);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S14 geology", "rock_top" => geology.column().map(|c| &c.rock_top), "rock_sub" => geology.column().map(|c| &c.rock_sub), "contact" => geology.column().map(|c| &c.contact), "regolith" => geology.column().map(|c| &c.regolith), "volcanic_setting" => geology.column().map(|c| &c.volcanic_setting), "volcanoes" => format!("{volcanoes:?}"));
    (geology, volcanoes)
}

/// The ground under the volcanoes: `field` less what each edifice raised (`volcanic_field` times its height, as the stamps add it). What the ages wore off the
/// sediments is read here (C-10): a cone is not old high ground.
fn without_volcanoes(field: &[f32], volcanic_field: &[f32], trace: Option<&cartalith_terrain::VolcanoTrace>) -> Vec<f32> {
    let Some(t) = trace else { return field.to_vec() };
    (0..field.len()).map(|i| field[i] - t.winner_at(i).map_or(0.0, |e| (f64::from(volcanic_field[i]) * e.h) as f32)).collect()
}

/// The gate every rock-reading process after S14 goes through ([`RockContext`]), from the column S14 made. Pure; must
/// never be `on` without a column.
pub(crate) fn rock_context(p: &WorldParams, sea_level: f64, world_top: f32, geology: &Geology) -> RockContext {
    // GF-2: whether the landform stages (S15, S19, S20) read the column. Off
    // whenever the column is absent (`geology_model` off: the parity path) or
    // `geology_processes` is off (the app today, §5.6) -- and then every call
    // they make is the legacy statement, verbatim.
    let rock_on = p.geology_processes && geology.column().is_some();
    RockContext {
        on: rock_on,
        lift_beds: rock_on || p.rebound_lifts_beds,
        contrast: p.tect.resist,
        r_expose: cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea_level, p.peak_m) as f32,
        // GF-7 (§4.12): the clock shares the rock gate, so with the processes
        // off (the app today) or at τ = 1 every count they read is today's.
        clock: geo_clock::GeoClock::new(rock_on, p.geo_age),
        // 1.0 unless Ruling DB's higher ceiling is on (S10's `world_top`).
        top: world_top,
    }
}

/// **S15, construction** (GF-11, `GEOLOGY_FIRST_SCOPE.md` §4.14, §4.16): lowers the structural surface through the column.
/// Returns whether it lowered this world, in which case S19a does not run.
///
/// Reads `rock`'s gate and clock, `stress`, `base_raw` and `sea_level`. Writes `field` and the column's `construction`
/// record. Off in the app (`relief_model`, `geology_processes`), and skipped with its reason recorded under World
/// Structure. Before the priming drainage, so the first flow and climate read the constructed surface (§4.16's order).
pub(crate) fn construction(
    p: &WorldParams,
    sea_level: f64,
    rock: &RockContext,
    base_raw: &[f32],
    stress: &StressResult,
    geology: &mut Geology,
    field: &mut [f32],
) -> bool {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // ---- CONSTRUCTION (GF-11, `GEOLOGY_FIRST_SCOPE.md` §4.14, §4.16) ----
    // With the relief switch on (and the rock gate, which it needs): lower
    // the structural surface through the column just derived from it, fill
    // what that opens, and record the structural surface on the column. The
    // priming flow and climate below then read the constructed surface
    // (§4.16's order). Off, this block is skipped and nothing below differs.
    if rock.on && p.relief_model {
        if let Some(column) = geology.column_mut() {
            if p.world_structure.enabled {
                // The budget's orogeny term is not available here, and GF-11
                // was measured without world-structure; see the variant.
                column.construction =
                    cartalith_terrain::geology::Construction::Skipped(cartalith_terrain::geology::ConstructionSkip::WorldStructureOn);
            } else {
                // A skip (no land, no two-layer land) is recorded on the
                // column by the call itself, and leaves `field` untouched.
                let _ = cartalith_erosion::construct_relief(
                    field,
                    column,
                    &cartalith_erosion::ConstructionInputs {
                        gw,
                        gh,
                        world,
                        sea: sea_level,
                        peak_m: p.peak_m,
                        blur_r: p.tect.blur_r,
                        // The clock's clamped τ, the same value every count
                        // under the gate reads.
                        tau: rock.clock.age(),
                        contrast: p.tect.resist,
                        stress: &stress.stress_field,
                        boundary_mask: &stress.boundary_mask,
                        boundary_type: &stress.boundary_type,
                        crust: base_raw,
                    },
                );
            }
        }
    }
    // Whether construction actually lowered this world. A requested but
    // skipped construction (its reason is on the column) leaves the light
    // pass to run as it does without the switch, so a skip yields the
    // processes-on world rather than one with no denudation at all.
    let constructed = matches!(
        geology.column().map(|c| &c.construction),
        Some(cartalith_terrain::geology::Construction::Built { .. })
    );
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S15 construction", "ran" => rock.on && p.relief_model, "constructed" => constructed, "field" => field);
    constructed
}

/// **S16, the priming drainage**: how much land drains through each cell of the uncarved surface, without rain. DERIVES.
///
/// Reads `field`, `sea_level` and `routing`; writes the returned flow, which only S17's moisture correctors read. Before
/// the first climate because that climate needs a drainage and no rain exists yet.
pub(crate) fn priming_drainage(p: &WorldParams, sea_level: f64, routing: &Routing, field: &[f32]) -> Vec<f32> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // ---- natural order: structural drainage -> climate -> discharge-
    // weighted drainage (reference HTML lines 3382-3386) ----
    // Every flow accumulation here is `compute_flow_with`, on both paths
    // (Ruling EZ item 3; milestone 9's GPU kernel is kept in `cartalith-gpu`
    // and measured by `gpu_divergence_bench`).
    //
    // Integrated drainage (`p.integrate_drainage`, `RC_ENGINE_CHANGES.md`
    // §6g): every flow accumulation routes over the depression-filled
    // surface of the field *as it is at that call* -- the carve moves the
    // field between them, so each takes its own. `routing_view` borrows
    // `field` unchanged when the flag is off, so the off path is the old call.
    // The GPU kernel takes the surface the same way the CPU one does: it only
    // orders and picks receivers by the heights it is handed.
    let flow_area = {
        let route = routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt);
        compute_flow_with(gw, gh, &route, None, false, world, routing.rough.as_ref())
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S16 priming drainage", "flow_area" => flow_area);
    flow_area
}

/// **S17, the priming climate**: `(temperature, rainfall)` on the uncarved surface. DERIVES.
///
/// Reads `field`, `sea_level`, `flow_area` (S16's) and the climate parameters. Writes nothing but its result. S18 and S19
/// read it until S19h replaces it; on a world without a carve S20's passes read it, and with no pass on either it is the
/// climate the world keeps. Before the erosion it drives, by design: it stands in for the past climate that cut
/// the valleys (`CAUSAL_ORDER_DESIGN.md` §2.1, §4.5).
pub(crate) fn priming_climate(
    p: &WorldParams,
    sea_level: f64,
    climate_params: &ClimateParams,
    weather_params: &WeatherParams,
    flow_area: &[f32],
    field: &[f32],
) -> (Vec<f32>, Vec<f32>) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let mut temperature = compute_temperature(gw, gh, field, None, climate_params);
    // decl=0: refreshClimate()'s own simulateWeather(state.climate.wIters)
    // call passes no declination argument, which defaults to 0 (annual
    // mean, no seasonal tilt) -- reference HTML line 5154.
    // Weather is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its GPU loop (milestone 7) differed between the devices measured (PC
    // `effcd018`, 6T `3bcde0dd`: `exp` and division precision) and was slower
    // than the CPU on both (PC 74 / 28 ms, 6T 414 / 359).
    let mut rainfall = simulate_weather_with(gw, gh, field, p.climate.w_iters, 0.0, weather_params, p.climate.rain_upsample());

    // applyClimateMoistureCorrectors() -- unconditional, see
    // cartalith-climate's own doc comment on this function.
    apply_climate_moisture_correctors_with(
        gw,
        gh,
        field,
        flow_area,
        &mut rainfall,
        sea_level,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        p.climate.zonal_k,
        p.climate.rain_upsample(),
    );
    // applyOceanCurrents() (reference HTML lines 5270-5288): gated on
    // p.climate.currents, on by default since 2026-08-15, as in the
    // reference -- see WeatherParams::currents's own doc comment. computeSeasons() stays
    // deferred (crate doc comment).
    if p.climate.currents {
        apply_ocean_currents(
            gw,
            gh,
            field,
            &mut temperature,
            &mut rainfall,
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
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S17 priming climate", "temperature" => temperature, "rainfall" => rainfall);
    (temperature, rainfall)
}

/// **S18, the pre-carve discharge** (`computeFlow(true)` before `carveRiverValleys()`): rain-weighted flow on the uncarved
/// surface. The driver runs it where something reads it: not with `carve_rivers` on, where it is returned **empty** until S19h
/// fills it (`DECISIONS.md` §7f); with it off this is the discharge the world keeps, unless S20 refreshes it.
///
/// Reads `field`, `rainfall`, `sea_level` and `routing`. Nothing may read its result before S19h on a carving world: empty
/// means "not computed", never "dry".
pub(crate) fn precarve_discharge(
    p: &WorldParams,
    here: Here,
    sea_level: f64,
    routing: &Routing,
    rainfall: &[f32],
    field: &[f32],
) -> Vec<f32> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // `computeFlow(true)` before `carveRiverValleys()` (reference HTML line
    // 8760). **Deliberate deviation from the reference's own call order,
    // disclosed here and in `DECISIONS.md` §7f rather than taken silently**
    // (`CLAUDE.md`): in JS `flowField` is a module global the renderer and
    // every overlay may read at any moment, so the reference has to keep it
    // current between the two ops. Here it is a *local*, and when
    // `p.carve_rivers` is on (the default) every statement in the carve
    // block reads `field`, `pre`, `stress`, `resistance_field`,
    // `rainfall` and its own `flow_for_network` -- never `flow_discharge` --
    // before step (3) overwrites it wholesale. So on the default path the
    // call's result is discarded unread: 402 ms of a measured 4.83 s
    // generation at 2048^2 (~8 %), for a skip rather than an algorithm.
    //
    // When `carve_rivers` is off this call **is** the output, so the skip is
    // conditional, never unconditional.
    //
    // `gpu_stages_used` is unaffected: no flow call reaches the GPU (Ruling
    // EZ item 3).
    // `precarve_flow_skip_leaves_generation_bit_identical` holds all of this
    // to `assert_eq!` identity against the unskipped call order.
    let flow_discharge = if here.0 {
        let route = routing_view_with(field, gw, gh, sea_level, world, routing.integrate, routing.tilt);
        compute_flow_with(gw, gh, &route, Some(rainfall), true, world, routing.rough.as_ref())
    } else {
        Vec::new()
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S18 pre-carve discharge", "carve" => p.carve_rivers, "flow_discharge" => flow_discharge);
    flow_discharge
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects C-10's ground under the volcanoes: a cone of 0.2 (its field 1 at the vent, a half beside it) comes off whole, and ground no volcano holds stays. With no table nothing
    /// comes off. MUTATION: the ground handed on with its volcanoes (`field.to_vec()` for every world).
    #[test]
    fn the_sediments_are_worn_on_the_ground_under_the_volcanoes() {
        let mut t = cartalith_terrain::VolcanoTrace::new(4);
        t.edifices.push(cartalith_terrain::PlacedEdifice {
            setting: cartalith_terrain::VolcanicSetting::Unclassified,
            cx: 0.0,
            cy: 0.0,
            r: 2.0,
            h: 0.2,
            kind: None,
            age: 0.0,
            years: None,
            crater: None,
            rift_bearing: None,
        });
        t.winner[..2].fill(0);
        let field = [0.7f32, 0.6, 0.5, 0.5];
        let under = without_volcanoes(&field, &[1.0, 0.5, 0.0, 0.0], Some(&t));
        assert!(under.iter().all(|z| (z - 0.5).abs() < 1e-6), "{under:?}");
        assert_eq!(without_volcanoes(&field, &[1.0; 4], None), field);
    }
}
