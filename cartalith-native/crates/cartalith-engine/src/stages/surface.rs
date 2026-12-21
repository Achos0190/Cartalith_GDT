//! Stages S14 to S18: the rock under the settled relief, and the first drainage and climate on it, before anything erodes.
//! See the parent module for the rules these functions keep.

use super::{BeltRockRecord, Cb7Record};
use crate::{geo_clock, Geology, GeologyAbsent, RockContext, WorldParams};
use cartalith_terrain::StressResult;
use std::sync::Arc;

/// **S14, the geology column** (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1): the rock under every cell, and the volcano
/// table the world keeps (`None` when empty). DERIVES from the relief and the tectonics.
///
/// - Reads: `field`, `sea_level`, `base_raw`, `stress`'s boundaries, `volcanic_field`, `volcano_trace` (by value: this is
///   its last reader), `belt_rock` and `cb7_rock` (the belt's stage 6 and CB-8's cut).
/// - Writes: nothing but its result.
///
/// Here because every input is final and none is a product of erosion or climate. With `geology_processes` off (the app)
/// no later stage updates the column, a stale edge `CAUSAL_ORDER_DESIGN.md` §4.5 keeps.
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
    field: &[f32],
) -> (Geology, Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // ---- GEOLOGY (GF-1, `GEOLOGY_FIRST_SCOPE.md` §2.4, §3.1) ----
    // After volcanism, craters, the clamp and sea level; before the first
    // flow. Every input is final here and none is a product of erosion or of
    // climate -- which is what makes this the model and not the legacy
    // `build_lithology` label (defined on the finished, eroded, rained-on
    // surface). With `geology_processes` on (GF-2) the landform calls below
    // read it through `RockContext` (§4.1, §4.2, §4.9).
    let geology = if p.geology_model {
        let row_lat: Vec<f64> =
            (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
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

/// The gate every rock-reading process after S14 goes through ([`RockContext`]), from the column S14 made. Pure; must
/// never be `on` without a column.
pub(crate) fn rock_context(p: &WorldParams, sea_level: f64, world_top: f32, geology: &Geology) -> RockContext {
    // GF-2: whether the landform processes below read the column. Off
    // whenever the column is absent (`geology_model` off: the parity path) or
    // `geology_processes` is off (the app today, §5.6) -- and then every call
    // below is the legacy statement, verbatim.
    let rock_on = p.geology_processes && geology.column().is_some();
    RockContext {
        on: rock_on,
        contrast: p.tect.resist,
        r_expose: cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea_level, p.peak_m) as f32,
        // GF-7 (§4.12): the clock shares the rock gate, so with the processes
        // off (the app today) or at τ = 1 every count below is today's.
        clock: geo_clock::GeoClock::new(rock_on, p.geo_age),
        // 1.0 unless Ruling DB's higher ceiling is on (`world_top` above).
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
