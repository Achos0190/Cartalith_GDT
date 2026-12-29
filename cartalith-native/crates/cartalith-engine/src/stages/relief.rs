//! Stages S2, S3 and S5 to S13: the inputs, and the relief from the substrate's field to the settled land and sea. The
//! substrate itself (S4) is `tectonic_substrate`. See the parent module for the rules these functions keep.

use cartalith_jsmath::js_atan2;
use super::{BeltRockRecord, OrogenRelief, RawLand, Routing, SeaSolver, YoungGround};
use crate::{
    late_breach_cells, level_land, open_gpu_set, orogen_relief_stage, BeltEnvelope, Cb8Ground, WorldParams,
};
use cartalith_terrain::{
    apply_world_structure_sea_level, compute_resistance, generate_continentality_field, stamp_craters_on, Plate, StressResult,
};
use cartalith_terrain::{
    hypsometry::{LandCurve, LandFit},
    volcano_kinds::SuperSite,
    young_cones,
};

/// **S2, continentality** (`generateContinentalityField`): where the continents lie, `None` on a classic world. ADDS: a
/// root input, positional noise from the seed.
///
/// Reads `world_structure` and the seed; writes the returned field, which only the substrate (S4) reads. Before the
/// substrate because the plates take their crust from it.
pub(crate) fn continentality(p: &WorldParams) -> Option<Vec<f32>> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // generateContinentalityField(): a no-op (`None`) at World-Structure's
    // default `enabled:false` -- bit-identical to omitting it entirely.
    let continental_field = if p.world_structure.enabled {
        Some(generate_continentality_field(
            gw,
            gh,
            world,
            p.tect.seed,
            p.world_structure.continentality,
            p.world_structure.fragmentation,
        ))
    } else {
        None
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S2 continentality", "continental_field" => continental_field);
    continental_field
}

/// **S3, the device set and the routing switches**: the GPU devices this generation may use, and [`Routing`], built once
/// so every flow routing below (S16, S18, S19f, S19g, S20, K1, K6) and the stored world route one tree.
///
/// Reads `use_gpu`, `integrate_drainage`, `rough_routing`, `basin_routing`, the seed and the grid. Writes the returned
/// pair, and records the opened backend for the diagnostics report. Must run before the substrate, the only stage that
/// dispatches to a device.
pub(crate) fn devices_and_routing(p: &WorldParams) -> (Option<cartalith_gpu::GpuDeviceSet>, Routing) {
    // ---- GPU_LAYER_INTEGRATION_SCOPE.md milestone 6: opt-in partial-GPU
    // substrate path. `p.use_gpu=false` (the default) takes the exact same
    // code path as before this milestone -- every `if p.use_gpu` branch
    // below is additive, never altering the `else` arm's behaviour.
    //
    // Milestone 8 (context reuse): one `GpuDevice` is requested here, once,
    // and threaded through every stage below via the `_with` wrappers --
    // milestone 6 found each of the five GPU dispatches paying its own
    // ~1.3-1.4s adapter/device handshake independently, the dominant cost
    // at every size this port ships at by default below 2048x2048. A
    // `None` here (no adapter, or device-creation failure) makes every
    // stage below fall through to its existing CPU fallback exactly as it
    // did before this milestone -- one failure point instead of five
    // independent (and independently wasteful) retries of a failing
    // handshake.
    //
    // Multi-GPU (`GUI_GAP_REGISTER.md` PR-01/PR-02/PR-04/PR-05): the single
    // `init_gpu_shared_device()` call became `init_gpu_device_set()`, which
    // honours the process-wide device selection and multi-GPU mode. With no
    // preference set -- the default, and what every existing test and every
    // untouched install has -- the set holds exactly one device, obtained by
    // the exact same `PowerPreference::HighPerformance` request as before,
    // so nothing below changes. `gpu_allowed_for_grid` is the VRAM budget
    // gate and is unconditionally `true` while no budget is set.
    //
    // `supports_grid` is the second gate, and it is a *hard device* limit
    // rather than the user-set budget `gpu_allowed_for_grid` applies: a
    // whole-grid dispatch binds a `gw*gh*f32` storage buffer, and a device
    // opened with limits below that does not fail softly -- `create_bind_group`
    // raises a wgpu validation error, which panics, which takes the Godot
    // process down (`cartalith-rust-conventions`). Found by measurement, not by
    // reading: `use_gpu = true` at 8192² (a `RESOLUTION_PRESETS` entry, with the
    // shell's GPU default of on) died on exactly that during
    // `PERFORMANCE_BENCHMARKS.md`'s run. `cartalith-gpu` now opens devices at
    // the adapter's own ceilings, which covers every size this port offers on
    // real hardware; this check is what makes an adapter that still cannot
    // reach a size fall back to CPU (`HARDWARE_ACCELERATION.md` §27) instead.
    let gpu_set = open_gpu_set(p);

    // What this generation actually opened, for `diagnostic_report.gd` to
    // report instead of inferring (owner ruling 19, 2026-09-06, deleted the
    // Performance window this used to be read for; the reading moved to
    // Diagnostics). Recorded HERE and not beside the
    // `record_usage` call at the tail of `generate_terrain_inner`: that one is inside an
    // `if let Some(set)`, so a CPU-only run would leave the last GPU run's
    // reading standing. Every path through this line has just decided, so
    // both answers -- a backend, or "no device at all" -- are written on every
    // call. See `multi::record_opened_backend`.
    cartalith_gpu::record_opened_backend(gpu_set.as_ref());

    // Flow accumulation is CPU on both paths (Ruling EZ item 3,
    // [`GPU_PATH_KERNELS`]): the milestone 9 kernel gave the same bits on the
    // PC, the 6T and the Pad 3, but was slower than the CPU on the Pad (132
    // against 101 ms), and the app's defaults (rough routing) never reached
    // it anyway. Its pipeline is therefore no longer built per world either.
    // Ruling ER: the routing roughness, built once and handed to every flow
    // routing below and to the channel network, so the accumulation tree and
    // the channel tree are one tree. `None` (rough routing off, or no
    // integrated drainage) is plain D8: every call below is then the call it
    // was before, cell for cell.
    // The basin-routing tilt (2026-11-13; `WorldParams::basin_routing`), the
    // same for every routing surface below so the accumulation and channel
    // trees are one tree. `Breadth` (off, or no integrated drainage) is the
    // surface every call below built before, cell for cell.
    let routing = Routing::of(p);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S3 routing", "gpu_set" => gpu_set.is_some(), "rough_seed" => routing.rough_seed, "tilt" => format!("{:?}", routing.tilt));
    (gpu_set, routing)
}

/// **S5, the island arcs and the choice of sea solver** (CB-4, CB-4b; owner Ruling KR).
///
/// Reads the causal belt's record (`None` where none was drawn) and the substrate's `field`. Writes nothing but the
/// returned [`SeaSolver`], which S10 and S11 solve with. Before the relief stage, which moves the field the arcs are
/// judged on and drops the record.
pub(crate) fn arc_islands_sea(p: &WorldParams, belt_env: Option<&BeltEnvelope>, field: &[f32]) -> SeaSolver {
    // CB-3 (`tect.belt_causal`, a causal belt drawn): the sea level the substrate levelled the ground against (study
    // section 11.1, stage 3, step 1, `S0`'s), `None` everywhere else. The world does not keep it: every later level is
    // solved after the volcanoes (section 11.8's fallback for bar B13a: kept, `S0`'s level left a rim of land a few metres
    // high round the coasts, +0.010 of the map on 3 200 km 31337 and +0.007 on 71077345, measured 2026-12-14, against
    // 0.005), on the exact order statistic under the switch ([`SeaSolver::solve`]). Read to skip the old remap site and to
    // choose the solve; the rest of stage 3's record is a harness's.
    // CB-4b (owner Ruling KR): the cells an island arc raised out of `S0`'s sea stand on arc crust, so the solve leaves
    // them out of its pool (`belt::arc_islands` says why); empty off the front tier.
    let arc_islands: Option<Vec<bool>> = belt_env
        .filter(|b| b.front)
        .map(|b| cartalith_terrain::belt::arc_islands(&b.raw0, field, &b.arc, b.sea, 1.0 - p.world_structure.continentality))
        .filter(|m| m.iter().any(|&k| k));
    let causal_sea = belt_env.map(|b| b.sea);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S5 arc islands", "arc_islands" => arc_islands, "causal_sea" => causal_sea);
    SeaSolver { arc_islands, causal_sea, settled: None }
}

/// **S6, orogen relief** (Ruling CU item 1; [`orogen_relief_stage`] does the work): lift, gullies and dissection on the
/// orogen belt, and CB-8's erosion on a causal one. ADDS the relief term; the dissection DERIVES from the surface.
///
/// - Reads: `oro` and `stress` (`compute_height`'s uplift term), `belt_rock`'s zones, `belt_env` (CB-8's envelope, rise
///   and beds), and `sea0`, an estimate of the level S11 settles (`CAUSAL_ORDER_DESIGN.md` §4.5 keeps it, named).
/// - Writes: `field`, and [`OrogenRelief`]. Nothing with `tect.orogen_relief` off (the parity path).
///
/// After the substrate and before volcanism, so the cones stand on the ridged belt. Takes `oro` and `belt_env` by value
/// because it is their last reader and must free both before the volcano fields are allocated. Outside the drawn
/// belts its dissection reads no rock; with `relief_reads_rock` (C-4) the country there then wears by the rock of the belt's stage 6 column.
pub(crate) fn orogen_relief(
    p: &WorldParams,
    oro: Option<Vec<f32>>,
    stress: &StressResult,
    belt_rock: Option<&BeltRockRecord>,
    mut belt_env: Option<BeltEnvelope>,
    field: &mut [f32],
) -> OrogenRelief {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // ---- OROGEN RELIEF (Ruling CU item 1; `TectonicParams::orogen_relief`) ----
    // After the substrate and before volcanism, so the cones stand on the
    // ridged belt. Off (the parity path) nothing here runs. The term reads
    // `compute_height`'s own uplift term `t` (rebuilt here exactly as that
    // function forms it) and judges land against the sea level this world will
    // be split at: `p.sea_level` on a classic world, the archetype's histogram
    // anchor otherwise (re-taken after volcanism, S11; the term never moves a
    // cell across the split, so the anchor's sea/land count is unchanged).
    let mut orogen_belt: Option<Vec<u8>> = None;
    // The belt weight itself, kept for Ruling IH's plateau protection (`hypsometry_earth`) only.
    let mut belt_weight: Option<Vec<f32>> = None;
    // CB-7 (`tect.belt_rock`): stage 6 and CB-8's cut in metres, carried to the geology stage; `None` with it off.
    let mut cb7_rock: Option<(cartalith_terrain::geology::beds::BeltBeds, Vec<f32>)> = None;
    if p.tect.orogen_relief {
        let t: Vec<f32> = match oro.as_deref() {
            Some(o) => o.iter().zip(&stress.stress_field).map(|(&o, &s)| (o as f64 + (s as f64).min(0.0)) as f32).collect(),
            None => stress.stress_field.clone(),
        };
        let sea0 = if p.world_structure.enabled {
            apply_world_structure_sea_level(field, p.world_structure.continentality)
        } else {
            p.sea_level
        };
        let tune = cartalith_terrain::orogen::OrogenTuning::default();
        // CB-0 (`tect.belt_causal`, Rulings KK and KM): the zones the belt drew, where one was drawn (`belt_rock` is
        // `None` on Classic worlds, without a planet frame and where Ruling KF's gate kept the stamps). Off, `None`,
        // and the relief and S22's breach are as before by control flow.
        let causal_zone = belt_rock.filter(|_| p.tect.belt_causal).map(|(zone, _, _)| zone.as_slice());
        // CB-8 (study section 11.10, "CB-8's build specification, rock-free", steps 1-3): where a causal belt is drawn,
        // `None` with the switch off or no causal belt drawn ([`orogen_relief_stage`] says what it changes).
        let cb8 = belt_env
            .as_ref()
            .zip(belt_rock)
            .filter(|(b, _)| p.tect.belt_causal && !b.rise.is_empty())
            .map(|(b, (zone, _, frame))| Cb8Ground { zone, env_m: &b.env_m, rise: &b.rise, cell_km: frame.cell_km, beds: b.beds.as_ref(), country: p.relief_reads_rock });
        let (belt, cut_m) = orogen_relief_stage(
            field,
            &cartalith_terrain::orogen::OrogenInputs {
                gw,
                gh,
                world,
                seed: p.tect.seed,
                map_width_km: p.map_width_km,
                peak_m: p.peak_m,
                sea: sea0,
                t: &t,
                irregular: p.tect.orogen_gully_irregular,
                zone: causal_zone,
            },
            cb8,
            &tune,
        );
        // CB-7: stage 6 and CB-8's cut, for the finished geology (G-R8).
        cb7_rock = belt_env.as_mut().and_then(|b| b.beds.take()).map(|b| (b, cut_m));
        orogen_belt = Some(late_breach_cells(&belt, tune.dissect_pin_below, causal_zone));
        belt_weight = Some(belt);
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S6 orogen relief", "ran" => p.tect.orogen_relief, "field" => field, "orogen_belt" => orogen_belt, "belt_weight" => belt_weight, "cb7_cut_m" => cb7_rock.as_ref().map(|c| &c.1));
    drop(oro);
    // Stage 3's record served the relief stage (CB-8) and the sea solve's choice; the stream power reads its envelope only
    // where RX-05's pattern is on.
    let uplift_env = uplift_envelope(p, belt_env);
    OrogenRelief { orogen_belt, belt_weight, cb7_rock, uplift_env }
}

/// **RX-05: the pattern of the stream power's uplift under the causal belt.** The kernel's uplift source was S4e's signed
/// boundary stress, whose positive part is a blur along the plate boundaries and says nothing of where the belt stands once
/// `tect.belt_causal` draws the ranges by their own envelope. Where the belt was drawn, the strength `stream.uplift` is not
/// 0 and the switch is on, the envelope `E` ([`BeltEnvelope::env_m`], metres per cell, 0 off the belts) is the source
/// instead: the ranges rise where they stand. The kernel scales any source by its own maximum, so metres are fine.
///
/// **Dormant by structure**: with `stream.uplift` at 0, which both defaults have, or `belt_causal` off, or no belt drawn
/// (Classic, no planet frame), this returns `None` and the stress is read as before; and at strength 0 the stream power
/// multiplies whatever it reads by 0 (`u = ... * stream.uplift`), so the source could not matter anyway. The field is
/// `gw * gh` long or it is not used (a record of another size would be read out of step). Takes the record by value: its other fields are of no use after S6, so this is where
/// it ends, as before. Must never be given a pattern the strength did not ask for: that is the whole of "no default world
/// moves".
pub(crate) fn uplift_envelope(p: &WorldParams, belt_env: Option<BeltEnvelope>) -> Option<Vec<f32>> {
    belt_env.filter(|b| p.tect.belt_causal && p.stream.uplift != 0.0 && b.env_m.len() == p.gw * p.gh).map(|b| b.env_m)
}

/// **S7, the rock-resistance field** (`computeResistance`): how hard each cell is to cut. DERIVES from the crust and its
/// age.
///
/// Reads `base_raw` and `age_field` in a planet window, else `plate_id`, `plates` and `age_field`. Writes the returned
/// field, which S19a, S19d and S20 read. Runs ahead of the relief stage (S6) because rock comes before the relief cut
/// into it (`CAUSAL_ORDER_DESIGN.md` CO-9; moved there by R1.5's C-1, so the ids no longer run in number order). The move
/// changed no value: S6 writes none of this stage's inputs and does not read its output (C-4 found no bed in it and reads the rock column instead).
pub(crate) fn resistance(
    p: &WorldParams,
    window: bool,
    base_raw: &[f32],
    age_field: &[f32],
    plate_id: &[u16],
    plates: &[Plate],
) -> Vec<f32> {
    let (gw, gh) = (p.gw, p.gh);
    // Was computed between heterogeneity and orogeny, inside what is now the
    // substrate; moved out of it unchanged. A pure function of `plate_id`,
    // `plates` and `age_field`, all final before it in either position, and
    // nothing in the substrate reads it -- so the order cannot change a byte
    // (verified: `nwprev_generate_identity`, NWP-1 acceptance (i)).
    // BR-1: in a window the crust is per cell (`base_raw`), not per plate.
    let resistance_field = if window {
        cartalith_terrain::planet_window::resistance_from_crust(base_raw, age_field)
    } else {
        compute_resistance(gw, gh, plate_id, plates, age_field)
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S7 resistance", "resistance_field" => resistance_field);
    resistance_field
}

/// **S6b, the frame**: the world's sea level and its land curve, settled on the volcanoes as they were drawn (C-11), and, with
/// `sea_floor_earth` (C-13), the sea floor brought to Earth's depths. REWRITES the sea, with the switch.
///
/// **Why.** Both answers come from the whole map, volcanoes included: S11 solves an archetype's level for its share of land, S12 draws its curve up to the highest land. So a
/// volcano that is lower than before, or one that reaches the surface again, moved every coast and every hill of the map by a little, and with them towns hundreds of
/// kilometres away (24601: 13 of 44, none by a volcano). A volcano changes its own ground and not the map's frame. The frame is therefore the one the volcanoes as drawn
/// give, without their height limit and on the floor as it was: S8 to S12 run once on a copy. Fitting without any volcano would be simpler,
/// and would move the land of every map once more: its highest land is mostly a volcano.
///
/// - Reads: what S8, S9 and S12 read, and `field`, the land before the volcanoes. Draws the volcano and crater streams on the copy: a second copy of the same draws, as S4j's plates are.
/// - Writes: `sea.settled`, the level, which S8 to S12 keep ([`SeaSolver::solve`]); `field` under it ([`cartalith_terrain::sea_floor`]). Returns the curve for S12,
///   `LandFit::As(None)` where S12 moves nothing.
///
/// After S6, whose trenches the floor must hold, and before S8, so the volcanoes stand on the settled floor and their heights count from it.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn frame_as_drawn(
    p: &WorldParams,
    volc_count: i32,
    stress: &StressResult,
    plate_id: &[u16],
    plates: &[Plate],
    belt_weight: Option<&[f32]>,
    belt_drawn: bool,
    sea: &mut SeaSolver,
    field: &mut [f32],
) -> LandFit {
    let (mut drawn, mut marks) = (field.to_vec(), vec![0f32; field.len()]);
    volcanism(p, false, sea, volc_count, stress, plate_id, plates, &mut drawn, &mut marks);
    let crater_relief = craters(p, sea, belt_weight, &mut drawn, &mut vec![0f32; field.len()]);
    let (_, early_sea) = ceiling(p, sea, &mut drawn);
    let level = settle_sea_level(p, sea, early_sea, &drawn);
    let curve = levels_land(p, sea.causal_sea)
        .then(|| level_with_belts(p, level, belt_weight, &marks, crater_relief.as_deref(), own_fit(p, belt_drawn), &mut drawn))
        .flatten();
    sea.settled = Some(level);
    if p.sea_floor_earth {
        let earths = ocean_depths(p);
        cartalith_terrain::sea_floor::settle_sea_floor(field, level, p.peak_m / (1.0 - level).max(1e-6), earths);
    }
    LandFit::As(curve)
}

/// How many times Earth's depths the settled floor of `p` has ([`cartalith_terrain::sea_floor::earths_depths`]): what the "Ocean depth" slider says, and 1 on a world without a World Structure,
/// whose rows the slider is one of. For S6b and the New World preview ([`crate::preview`]).
pub(crate) fn ocean_depths(p: &WorldParams) -> f64 {
    if p.world_structure.enabled { cartalith_terrain::sea_floor::earths_depths(p.world_structure.ocean_depth) } else { 1.0 }
}

/// The edifice model `p` asks for: S8 stamps by it, and K7 and K8 ([`super::late`]) must rebuild the same stamps. `EdificeModel::Reference` is
/// `stampOneVolcano` exactly; the morphological ones are opt-in (`VolcanismParams::edifice_model`).
///
/// `sea`: the sea level the metres per unit are read at, asked only where the model has them. It is the same for S8 (S6b settled it) and for K8.
/// `limited`: no volcano stands higher than its kind may (C-11). `false` for S6b's copy alone.
pub(crate) fn edifice_model(p: &WorldParams, limited: bool, sea: impl FnOnce() -> f64) -> cartalith_terrain::EdificeModel {
    use cartalith_terrain::EdificeModel;
    let v = &p.volc;
    match (v.edifice_model, v.morphometry) {
        (false, _) => EdificeModel::Reference,
        (true, false) => EdificeModel::Morphological,
        (true, true) => EdificeModel::Morphometric {
            m_per_unit: p.peak_m / (1.0 - sea()).max(1e-6),
            cinder_grid_law: v.cinder_grid_law,
            // C-5: by its own years.
            age_weathering: true,
            height_limit: limited,
        },
    }
}

/// How S8 stamped this world's volcanoes, for what takes the young ones off, bares their rock and lays them down (K7, K8, K10). Its top and its sea level are the world's:
/// the height limit is in metres, and what lifts a cone off a pile must read them as the stamps did.
pub(crate) fn stamped(p: &WorldParams, sea_level: f64, world_top: f32) -> young_cones::Stamped {
    young_cones::Stamped {
        gw: p.gw,
        gh: p.gh,
        wrap: p.world,
        cell_km: p.map_width_km / p.gw as f64,
        top: f64::from(world_top),
        model: edifice_model(p, true, || sea_level),
    }
}

/// **S8, volcanism** (`stampVolcanoes`, reference HTML lines 3474-3478): places the edifices and stamps them. ADDS.
///
/// - Reads: `stress` (the boundary mask, field and types choose the sites), `plate_id`, `plates`, `volc_count` (S1's), and
///   for the cinder law `sea_for_scale`, an estimate of the sea level S11 settles, solved here on the field without
///   volcanoes (a named estimate, like S6's `sea0`: no signature shows it), or the level itself where S6b settled it (`sea`). Draws the volcano stream (`seed ^ 0x5bf03635`), which no
///   other stage may draw.
/// - Writes: `field`, `volcanic_field`, and the returned edifice table with each rift edifice's trend (`None` with the
///   geology model off or no volcano).
///
/// After the relief stage, so the cones stand on the ridged belt; before the craters, the reference's order. Every
/// edifice is stamped here, the young ones too, because the sea level, the land and the rock are settled on the land with all of
/// them. The tail then lifts the young ones off and lays them down after the ice (C-7; K7, K8).
///
/// `limited`: [`edifice_model`]'s.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn volcanism(
    p: &WorldParams,
    limited: bool,
    sea: &SeaSolver,
    volc_count: i32,
    stress: &StressResult,
    plate_id: &[u16],
    plates: &[Plate],
    field: &mut [f32],
    volcanic_field: &mut [f32],
) -> Option<cartalith_terrain::VolcanoTrace> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // GF-1: with the geology model on, the stampers also record each edifice
    // and its setting (arc/rift/hotspot), which they otherwise discard after
    // placement. Recording only -- `field` and `volcanic_field` are the same
    // bytes either way. Dropped once the geology stage has read it.
    let mut volcano_trace = (p.geology_model && volc_count > 0).then(|| cartalith_terrain::VolcanoTrace::new(gw * gh));
    if volc_count > 0 {
        // VA-5: the stamp's normalised heights stand at `peak_m / (1 -
        // sea)` metres per unit (`cartalith_terrain::geology::m_to_norm`'s
        // relation), with the sea level as configured -- a World
        // Structure archetype re-anchors it later, after the stamps.
        // Ruling CX item 4: with the grid-aware cinder law, the metres
        // per unit the FINAL field will have -- on a World Structure
        // world the sea is re-anchored after the stamps
        // (`apply_world_structure_sea_level`, S11), so it is estimated
        // here from the same rule on the pre-volcano field. Measured: on
        // 24601's archipelago the configured sea gave 6 897 m per unit
        // where the final field has 12 557, so every cone the law sized
        // stood about 1.8 times as steep as intended (H/W 0.28, mean
        // flank 44°, past scoria's angle of repose); with the estimate,
        // H/W 0.167 and 29.9°. Without the law the configured sea is
        // kept, VA-5's arithmetic exactly.
        let sea_for_scale = || {
            if p.volc.cinder_grid_law && p.world_structure.enabled {
                cartalith_terrain::apply_world_structure_sea_level(field, p.world_structure.continentality)
            } else {
                p.sea_level
            }
        };
        // Under S6b's frame the level is known, and no estimate.
        let edifice = edifice_model(p, limited, || sea.settled.unwrap_or_else(sea_for_scale));
        // stampVolcanoes() (reference HTML lines 3474-3478): dispatches on
        // state.volc.provinces, JS default true.
        if p.volc.provinces {
            cartalith_terrain::stamp_volcanoes_provinces_traced(
                gw,
                gh,
                p.tect.seed as u32,
                p.map_width_km,
                p.peak_m,
                &stress.boundary_mask,
                &stress.stress_field,
                p.volc.exclude_transform.then_some(&stress.boundary_type[..]),
                plate_id,
                plates,
                volc_count,
                p.volc.age,
                field,
                volcanic_field,
                edifice,
                volcano_trace.as_mut(),
                p.tect.orogen_relief,
                world,
            );
        } else {
            cartalith_terrain::stamp_volcanoes_simple_traced(
                gw,
                gh,
                p.tect.seed as u32,
                p.map_width_km,
                p.peak_m,
                &stress.boundary_mask,
                volc_count,
                p.volc.age,
                field,
                volcanic_field,
                edifice,
                volcano_trace.as_mut(),
                p.tect.orogen_relief,
                world,
            );
        }
    }
    // Owner Ruling DB item 1 (2026-10-25): every rift edifice records the
    // trend of the plate boundary it sits on (`rift_trend`), read from this
    // generation's own plate field, which nothing after this point keeps.
    // Recorded beside the edifice only: no field value moves, and every other
    // setting keeps `None`.
    if let Some(t) = volcano_trace.as_mut() {
        for e in t.edifices.iter_mut().filter(|e| e.setting == cartalith_terrain::VolcanicSetting::Rift) {
            e.rift_bearing = cartalith_terrain::rift_trend::rift_trend(plate_id, plates, gw, gh, world, e.cx, e.cy);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S8 volcanism", "field" => field, "volcanic_field" => volcanic_field, "edifices" => format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices)));
    volcano_trace
}

/// **S9, craters** (`stampCraters`; `DECISIONS.md` §7l for the physical count). ADDS.
///
/// Reads the crater parameters, `planet.g` and `passes.diffuse_d`; draws the two crater streams (`seed ^ 0x9E37_79B1`,
/// `seed ^ 0x27d4eb2f`). Writes `field` and `impact_field`. After the volcanoes, the reference's order (HTML lines
/// 3365-3369).
///
/// With `physical_model` (C-6b) each crater wears by its own age and by `belt_weight` (S6's) where
/// it struck, from a depth in metres. The metres need the level S11 settles, so it is estimated here on the field before the
/// craters (a named estimate, like S6's `sea0`). Returns what the craters added to each cell, where S12 will level the ground
/// under them; `None` without it or where the substrate levelled it already.
pub(crate) fn craters(
    p: &WorldParams,
    sea: &SeaSolver,
    belt_weight: Option<&[f32]>,
    field: &mut [f32],
    impact_field: &mut [f32],
) -> Option<Vec<f32>> {
    let (gw, gh) = (p.gw, p.gh);
    let ground = p.crater.physical_model.then(|| {
        // S10's first step: a World Structure world's level is solved on the field as the old top leaves it.
        let sea_for_scale = if p.world_structure.enabled { sea.solve(p, &under_old_top(field)) } else { p.sea_level };
        cartalith_terrain::crater_age::CraterGround { m_per_unit: p.peak_m / (1.0 - sea_for_scale).max(1e-6), belt: belt_weight }
    });
    let before = (p.crater.physical_model && levels_land(p, sea.causal_sea)).then(|| field.to_vec());
    // Craters as a density over the map's real area, not an absolute count
    // (`DECISIONS.md` §7l). `physical_model: false` restores the reference's
    // own path exactly.
    let crater_d_min = cartalith_terrain::crater_min_diameter_km(p.map_width_km, gw);
    let crater_count = if p.crater.physical_model {
        let height_km = p.map_width_km * gh as f64 / gw.max(1) as f64;
        cartalith_terrain::auto_crater_count(
            p.tect.seed as u32,
            p.crater.count,
            p.map_width_km * height_km,
            crater_d_min,
            p.crater.surface_age_myr,
        )
    } else {
        p.crater.count
    };
    stamp_craters_on(
        gw,
        gh,
        p.tect.seed as u32,
        p.map_width_km,
        p.planet.g,
        crater_count,
        p.crater.age,
        p.crater.physical_model,
        crater_d_min,
        // One geological exposure age drives both how many craters accumulated
        // and how far each has since relaxed -- see
        // `cartalith_terrain::crater_degradation_tau`. Inert under
        // `physical_model: false`.
        p.crater.surface_age_myr,
        // One world, one diffusivity: crater relaxation is the same physics as
        // `hillslope_diffuse` (`DECISIONS.md` §7m) at a different scale, so it
        // reads the same coefficient rather than a private anchor -- owner
        // ruling 2, 2026-09-02, §7l-ii. Read RAW, not through
        // `hillslope_extent_scale`: that correction is a discretisation fix for
        // S20's one-cell Laplacian, while `crater_degradation_tau` works in
        // km and Myr and wants the physical quantity. Read whether or not
        // `passes.hillslope` is on, because a diffusivity is a property of the
        // landscape rather than of which passes the user enabled. Also inert
        // under `physical_model: false`.
        p.passes.diffuse_d,
        // The grey-bar fix (owner, 2026-12-21: "Fix the grey bar", and "Shouldn't
        // be behind a switch, default behaviour"): with H2's soft top on, a
        // crater clamps only the cells it changed, and only at the bottom, so
        // it no longer flattens soft-top volcano ground to a rectangle of 1.0.
        // Gated on the same condition the volcano stamps' `soft_top` is (the
        // orogen switch), which is what put ground above 1 before this stage
        // and what saturates the top after it (`soft_ceiling_to`, S10). Off,
        // the reference's square-window clamp runs unchanged.
        p.tect.orogen_relief,
        ground.as_ref(),
        field,
        impact_field,
        p.world,
    );
    let crater_relief = before.map(|b| field.iter().zip(b).map(|(&h, b)| h - b).collect());
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S9 craters", "field" => field, "impact_field" => impact_field, "crater_count" => crater_count);
    crater_relief
}

/// `field` as the reference's own top leaves it: saturated smoothly toward 1, clamped to `[0, 1]`. What the sea level is solved
/// on ([`ceiling`] says why), and what S9 estimates that level from. One body, so the estimate cannot drift from the solve.
fn under_old_top(field: &[f32]) -> Vec<f32> {
    field.iter().map(|&v| (cartalith_terrain::orogen::soft_ceiling(v as f64) as f32).clamp(0.0, 1.0)).collect()
}

/// `field` under the world's own top, which it returns: S10's squeeze and clamp, once for the planned land and the ground under the young volcanoes
/// ([`ground_under_young`]). `early_sea` as [`ceiling`] settled it. Must never be run twice on one field: the squeeze is not its own fixed point.
fn under_top(p: &WorldParams, early_sea: Option<f64>, field: &mut [f32]) -> f32 {
    // Ruling IE (`WorldParams::peak_earth`): the cones are capped near 1.3x `peak_m`, not twice it.
    let headroom = if p.peak_earth { cartalith_terrain::orogen::EARTH_CONE_HEADROOM } else { cartalith_terrain::orogen::HIGH_CEILING_HEADROOM };
    let top = early_sea.map_or(1.0, |s| cartalith_terrain::orogen::high_ceiling_top_with(s, headroom));
    if p.tect.orogen_relief {
        for v in field.iter_mut() {
            *v = cartalith_terrain::orogen::soft_ceiling_to(*v as f64, top) as f32;
        }
    }
    // The clamp bounds the bottom at 0 and the top at the world's ceiling: 1
    // as the reference clips, or the higher top under Ruling DB (where the
    // saturation above already holds the field under it).
    let world_top = top as f32;
    for v in field.iter_mut() {
        *v = v.clamp(0.0, world_top);
    }
    world_top
}

/// **S10, the ceiling** (H2 of Ruling CU item 1; Ruling DB item 3): saturates the summits smoothly toward the world's top
/// and clamps the field to `[0, top]`. Returns the world's top (exactly 1.0, the reference's clip, without the higher
/// ceiling) and the sea level the higher ceiling has to settle first.
///
/// Reads and writes `field`; reads `sea` to solve that early level on the field as the old top would have left it. After
/// every stamp that can lift ground past the top, and before S11 so the solve reads a bounded field.
pub(crate) fn ceiling(p: &WorldParams, sea: &SeaSolver, field: &mut [f32]) -> (f32, Option<f64>) {
    // H2 (Ruling CU item 1, app-side): with the orogen switch on, the stamps
    // above did not cut summits flat at 1 (`soft_top`) and the relief term may
    // have lifted crests past 1, so the top saturates smoothly here first; the
    // clamp below then bounds only the bottom. Off, the clamp alone runs, as
    // the reference does.
    //
    // Ruling DB item 3 (`TectonicParams::high_ceiling`): the same smooth top
    // saturating toward `orogen::high_ceiling_top(sea_level)` instead of 1 --
    // twice the world's land range above the sea, so twice `peak_m` in metres
    // whatever the sea level. Because that top depends on the sea level, the
    // sea level is settled first, and from the field as the old top would
    // have left it (through `soft_ceiling` and the clamp at 1): the World
    // Structure solve bins the histogram over the field's own min..max, so a
    // higher maximum would widen every bin and move the threshold by up to
    // one bin, which moves coasts on a flat archipelago (Ruling DA's
    // cone-scaling trial failed 24601's bars this way). Read through the old
    // top, the solve sees the same numbers as before, so the sea level is
    // identical by construction. Off, the order is the reference's: top,
    // clamp, then the solve on the clamped field.
    let high_top = p.tect.orogen_relief && p.tect.high_ceiling;
    let early_sea: Option<f64> = if high_top {
        Some(if p.world_structure.enabled {
            sea.solve(p, &under_old_top(field))
        } else {
            p.sea_level
        })
    } else {
        None
    };
    let world_top = under_top(p, early_sea, field);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S10 ceiling", "field" => field, "world_top" => world_top, "early_sea" => early_sea);
    (world_top, early_sea)
}

/// **S11, the sea level** (`applyWorldStructureSeaLevel`): the level every later stage splits land from sea at. Solved here
/// once; nothing may write it again.
///
/// Reads `early_sea` (S10's, under the higher ceiling), else `field` through `sea`, else `sea_level` as configured.
/// Writes nothing but its result. After the ceiling because the solve bins the field's own range.
pub(crate) fn settle_sea_level(p: &WorldParams, sea: &SeaSolver, early_sea: Option<f64>, field: &[f32]) -> f64 {
    // applyWorldStructureSeaLevel() (reference HTML lines 2603-2617): a
    // no-op at World-Structure's default `enabled:false` -- `sea_level`
    // stays `p.sea_level` unchanged. When enabled, re-anchors sea level
    // against the ACTUAL generated field's histogram so the archetype's
    // promised land fraction holds regardless of how tectonicEnergy/
    // oceanDepth reshaped the height distribution -- everything from here
    // down reads `sea_level`, not `p.sea_level`. Under Ruling DB the level
    // was settled in S10 (`early_sea`), from the old-top field. CB-3: under a
    // causal belt too ([`arc_islands_sea`] says why).
    let sea_level = if let Some(s) = early_sea {
        s
    } else if p.world_structure.enabled {
        sea.solve(p, field)
    } else {
        p.sea_level
    };
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S11 sea level", "sea_level" => sea_level);
    sea_level
}

/// Whether S12 levels this world's land, asked by S12 itself, by S9, which keeps its craters' relief for it, and by K9, which keeps for K10 what S12 will level by. CB-3 (`tect.belt_causal`, a causal belt drawn): there the land
/// was levelled in the substrate, before the envelope joined (`causal_sea` is that branch's sea level), and nothing levels it again.
fn levels_land(p: &WorldParams, causal_sea: Option<f64>) -> bool {
    p.hypsometry_earth && causal_sea.is_none()
}

/// The fit of a world that settles its own land curve. Ruling KQ (d) (`WorldParams::hypsometry_kq`): the refit only where belts were drawn in km. Classic worlds and shut gates
/// also reach `GAMMA_MAX` now and then, and their heights are the ones Rulings KI and KJ accepted.
fn own_fit(p: &WorldParams, belt_drawn: bool) -> LandFit {
    LandFit::Own { refit_free: p.hypsometry_kq && belt_drawn }
}

/// The levelling of the land between its belts and volcanoes ([`level_land`]), once for S12's planned land and for the ground under the young volcanoes
/// ([`ground_under_young`]). `belt_weight` and `marks` are what it spares, `crater_relief` as [`remap_land`] says, `fit` the curve. Returns the curve.
fn level_with_belts(p: &WorldParams, sea_level: f64, belt_weight: Option<&[f32]>, marks: &[f32], crater_relief: Option<&[f32]>, fit: LandFit, field: &mut [f32]) -> Option<LandCurve> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Ruling II (`WorldParams::hypsometry_ii`): the belt's protection spread outward so the
    // plateau's drop to the plain is not a wall, and each basin's depth kept below its sill.
    // Off, the belt's own weight and no basin rule: exactly Ruling IH's remap.
    let skirt = belt_weight.map(|b| {
        if p.hypsometry_ii {
            let r = (cartalith_terrain::hypsometry::SKIRT_KM / (p.map_width_km / gw as f64)).round().max(0.0) as i64;
            cartalith_terrain::hypsometry::soften_belt_skirt(b, gw, gh, r, world)
        } else {
            b.to_vec()
        }
    });
    let protect: Vec<f32> = match skirt.as_deref() {
        Some(b) => b.iter().zip(marks).map(|(&b, &v)| b.max(v)).collect(),
        None => marks.to_vec(),
    };
    let mut curve = None;
    let mut level = |f: &mut [f32]| curve = level_land(p, f, sea_level, Some(&protect), fit, None, gw, gh, world);
    match crater_relief {
        Some(r) => cartalith_terrain::crater_age::level_under_craters(field, r, sea_level, level),
        None => level(field),
    }
    curve
}

/// **S12, the land-height remap** (owner Ruling IH; [`level_land`]): moves the land's heights onto Earth's curve. REPLACES
/// the land heights, belts and volcanoes protected. Returns the land it kept, for S24's coast hold, and the curve it laid the land on, for
/// [`ground_under_young`] (`None` where it moved nothing).
///
/// - Reads: `sea_level`, `belt_weight` (S6's, by value: this is its last reader), `volcanic_field`, and `causal_sea`: where a causal belt was drawn the substrate levelled the ground already, and this
///   must not level it again.
/// - Writes: `field`. With `hypsometry_earth` off, nothing, and `None`.
///
/// After the sea level, the split it must keep, and before every stage that reads relief. With `crater_relief` (S9's;
/// CO-10) the craters are lifted off, the ground levelled, and each put back at its own depth
/// (`crater_age::level_under_craters`, which says why a protection weight would be wrong); `None` levels them with the ground.
/// The land is laid on `held`, S6b's curve (C-11), and none is fitted here.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn remap_land(
    p: &WorldParams,
    sea_level: f64,
    causal_sea: Option<f64>,
    belt_weight: Option<Vec<f32>>,
    volcanic_field: &[f32],
    crater_relief: Option<Vec<f32>>,
    held: LandFit,
    field: &mut [f32],
) -> (Option<Vec<bool>>, Option<LandCurve>) {
    // ---- Ruling IH: land heights toward Earth's curve (`WorldParams::hypsometry_earth`) ----
    // Here because it needs the settled sea level (the land/sea split it must keep) and must come
    // before every stage that reads relief: the geology column, erosion, rivers, lakes, climate,
    // glaciers and settlements all then see one terrain (`HEIGHT_DISTRIBUTION_SCOPE.md` §4 rejects
    // a metres-only remap, H3, because a field that erodes as a plateau and draws as a lowland
    // disagrees with itself). After the World Structure solve, so the solve reads the field it
    // always read and the coast is the same. Off, nothing runs.
    // The protection weight: the orogen belt (its plateaus) or a volcanic edifice (its own
    // proximity weight, `volcanic_field`), whichever is larger, so the crests -- range summits and
    // the cones that are most worlds' highest points -- keep their heights (Ruling IH).
    // The land the remap kept, so the coast can be held end to end (S24).
    // The coast hold runs where nothing is levelled here too ([`levels_land`]).
    let (mut land_at_remap, mut land_curve) = (None, None);
    if p.hypsometry_earth {
        land_at_remap = Some(field.iter().map(|&h| h as f64 > sea_level).collect::<Vec<bool>>());
    }
    if levels_land(p, causal_sea) {
        land_curve = level_with_belts(p, sea_level, belt_weight.as_deref(), volcanic_field, crater_relief.as_deref(), held, field);
    }
    drop(belt_weight);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S12 land remap", "ran" => levels_land(p, causal_sea), "field" => field, "land_at_remap" => land_at_remap);
    (land_at_remap, land_curve)
}

/// S13's calderas and summit craters, cut into the stratocones of `edifices` on `field` ([`cartalith_terrain::volcano_kinds::reprofile_calderas`]), where the app's
/// volcanoes have them, joined as S8 joined them (`sea_level`: the metres of the height limit). Once for the planned land and the ground under the young volcanoes. `field` must hold every one of `edifices` as S8 stamped it.
fn cut_calderas(p: &WorldParams, sea_level: f64, world_top: f32, edifices: &mut [cartalith_terrain::PlacedEdifice], field: &mut [f32]) {
    if p.volc.kind_caldera && p.volc.edifice_model && p.volc.morphometry {
        let room = cartalith_terrain::volcano_piles::Room::of(edifice_model(p, true, || sea_level));
        cartalith_terrain::volcano_kinds::reprofile_calderas(p.gw, p.gh, field, edifices, p.map_width_km / p.gw as f64, world_top, true, p.world, room);
    }
}

/// S13's supervolcano at `site`, on `field` and the marks. `edifices` is the whole table after [`cut_calderas`]: the age of its host is read there. Once for
/// the planned land and the ground under the young volcanoes: the site is the planned land's for both.
fn collapse(p: &WorldParams, sea_level: f64, world_top: f32, edifices: &[cartalith_terrain::PlacedEdifice], site: &SuperSite, field: &mut [f32], marks: &mut [f32]) {
    let aged = Some(cartalith_terrain::volcano_kinds::super_years(edifices, site));
    let m_per_unit = p.peak_m / (1.0 - sea_level).max(1e-6);
    cartalith_terrain::volcano_kinds::stamp_supervolcano(field, marks, p.gw, p.gh, site, m_per_unit, world_top, true, aged, p.world);
}

/// **K9, the land before the ceiling** (C-7, CO-2): the land with every volcano and crater on it, kept while its summits still stand at the
/// height they were stamped to. DERIVES. K10 takes the young volcanoes off it, which nothing after S10 allows ([`cartalith_terrain::young_cones`] says why).
///
/// - Reads: `field`, the table of S8, and what S12 will level by, where it will.
/// - Returns `None`, and no copy is made, without a volcano under
///   [`cartalith_terrain::volcano_age::FRESH_YEARS`], and without `tect.orogen_relief`: there the stamps cut every summit off at 1, what stood over it is gone, and the volcanoes stay as planned.
pub(crate) fn land_before_ceiling(
    p: &WorldParams,
    sea: &SeaSolver,
    volcano_trace: Option<&cartalith_terrain::VolcanoTrace>,
    belt_weight: Option<&[f32]>,
    crater_relief: Option<&[f32]>,
    field: &[f32],
) -> Option<RawLand> {
    let rows = &volcano_trace.filter(|_| p.tect.orogen_relief)?.edifices;
    // Who waits is no matter of metres or of the top, which are not settled yet.
    if young_cones::held_back(rows, None, &stamped(p, p.sea_level, 1.0)).is_empty() {
        return None;
    }
    let own = |f: Option<&[f32]>| f.map(<[f32]>::to_vec);
    Some(RawLand { field: field.to_vec(), rows: rows.clone(), levelled: levels_land(p, sea.causal_sea).then(|| (own(belt_weight), own(crater_relief))) })
}

/// **K10, the ground under the young volcanoes** (C-7, CO-2): the land S13 left, as it would be had the volcanoes that wait for the ice never been stamped. DERIVES.
/// They come off K9's land, and what stays goes the way the planned land went: under the same top, levelled on the same curve, the same calderas and the same collapse.
///
/// - Reads: `raw` (K9's, by value: this is its last reader; `None`, and there is no ground to tell), `early_sea` and `world_top` (S10's), `land_curve` (S12's), the table
///   and `super_site` (S13's, which say who waits), and `field`, the planned land, for the difference.
/// - Writes nothing: K7 bares the ground, and every stage before it reads the planned land.
///
/// Every scalar is the planned land's, never solved again here, so where no young volcano stood the two are the same to the bit. Where they differ outside a volcano's disc, it dammed
/// a hollow, and the levelling had spared the hollow.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn ground_under_young(
    p: &WorldParams,
    sea_level: f64,
    early_sea: Option<f64>,
    world_top: f32,
    raw: Option<RawLand>,
    land_curve: Option<LandCurve>,
    volcano_trace: Option<&cartalith_terrain::VolcanoTrace>,
    super_site: Option<&SuperSite>,
    field: &[f32],
) -> Option<YoungGround> {
    let (RawLand { field: mut ground, rows: stood, levelled }, table) = (raw?, &volcano_trace?.edifices);
    let s = stamped(p, sea_level, world_top);
    let rows = young_cones::held_back(table, super_site, &s);
    young_cones::take_off(&mut ground, &stood, &rows, &s);
    under_top(p, early_sea, &mut ground);
    if let Some((belt_weight, crater_relief)) = levelled {
        let marks = young_cones::marks_without(&stood, &rows, &s);
        level_with_belts(p, sea_level, belt_weight.as_deref(), &marks, crater_relief.as_deref(), LandFit::As(land_curve), &mut ground);
    }
    let mut others: Vec<_> = stood.iter().enumerate().filter(|(k, _)| !rows.contains(k)).map(|(_, e)| *e).collect();
    cut_calderas(p, sea_level, world_top, &mut others, &mut ground);
    if let Some(site) = super_site {
        // The marks are S13's business: the planned land has them, and nothing reads these.
        collapse(p, sea_level, world_top, table, site, &mut ground, &mut vec![0.0; p.gw * p.gh]);
    }
    let lift = field.iter().zip(&ground).enumerate().filter(|(_, (f, g))| f != g).map(|(i, (&f, &g))| (i, f64::from(f) - f64::from(g))).collect();
    Some(YoungGround { rows, lift })
}

/// **S13, the old volcano kinds** (VA-6, Ruling DJ): calderas cut into their cones, and the supervolcano. ADDS.
///
/// - Reads: `sea_level`, `world_top`, `plate_id` and `plates` (the hotspot drift), `base_raw`, the edifice table.
/// - Writes: `field`, `volcanic_field`, the table's caldera rows, and the returned supervolcano site, whose own row S23a
///   writes.
///
/// - Returns too the caldera floors that fell under the sea, each cell with its height before (C-9), for S24, and takes them out of
///   `held`, S12's land that S24 holds above the sea.
///
/// After the sea level and the remap, so no coast moves through the solve; before the geology column and erosion, which
/// act on them as on every edifice. R1.5's C-5 ages both.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn old_volcano_kinds(
    p: &WorldParams,
    sea_level: f64,
    world_top: f32,
    plate_id: &[u16],
    plates: &[Plate],
    base_raw: &[f32],
    mut volcano_trace: Option<&mut cartalith_terrain::VolcanoTrace>,
    held: Option<&mut Vec<bool>>,
    field: &mut [f32],
    volcanic_field: &mut [f32],
) -> (Option<cartalith_terrain::volcano_kinds::SuperSite>, Vec<(usize, f32)>) {
    let (gw, gh) = (p.gw, p.gh);
    // LC-32: as the stamps of S8.
    let wrap = p.world;
    // ---- VA-6 old volcano kinds (calderas, the supervolcano) ----
    // After the sea level is settled, so a World Structure world's solve
    // reads the field without them and no coast moves through it; before the
    // geology column and erosion, which act on them as on every edifice.
    // Each is off in `WorldParams::defaults`, so the parity path skips them
    // by control flow. See `VolcanismParams::kind_caldera`. The flood basalt
    // (Ruling DJ item 4) is render-only and placed with the late kinds.
    // The supervolcano's site, kept for its table row, which is written
    // after the geology column has read the stamped rows (so the column
    // reads exactly the rows it read before the ruling).
    let mut super_site: Option<cartalith_terrain::volcano_kinds::SuperSite> = None;
    // C-9: the ground before any collapse, for the floors that fall under the sea.
    let before = volcano_trace.is_some().then(|| field.to_vec());
    if let Some(t) = volcano_trace.as_mut() {
        let cell_km = p.map_width_km / gw as f64;
        cut_calderas(p, sea_level, world_top, &mut t.edifices, field);
        let drift = |x: f64, y: f64| {
            let pid = plate_id[(y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1)] as usize;
            js_atan2(plates[pid].vy, plates[pid].vx)
        };
        if p.volc.kind_supervolcano
            && let Some(s) = cartalith_terrain::volcano_kinds::supervolcano_site(&t.edifices, field, base_raw, gw, gh, sea_level, cell_km, &drift, p.volc.kinds_force_rare)
        {
            collapse(p, sea_level, world_top, &t.edifices, &s, field, volcanic_field);
            super_site = Some(s);
        }
    }
    let mut floors = Vec::new();
    if let (Some(before), Some(t)) = (before, volcano_trace.as_ref()) {
        floors = cartalith_terrain::volcano_kinds::calderas_below_the_sea(gw, gh, field, &before, &t.edifices, super_site.as_ref(), sea_level, wrap);
        if let Some(held) = held {
            floors.iter().for_each(|f| held[f.0] = false);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S13 old volcano kinds", "field" => field, "volcanic_field" => volcanic_field, "super_site" => format!("{super_site:?}"), "edifices" => format!("{:?}", volcano_trace.as_ref().map(|t| &t.edifices)));
    (super_site, floors)
}

/// What S13 hands S24 of a caldera under the sea. The rest of it is tested through whole worlds (`tests/engine_it/caldera_sea.rs`);
/// of 250 small planets none had such a caldera over the date line, so that is held here. And K10, the ground under the young volcanoes, against that ground itself.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting, VolcanoTrace};

    /// Protects (C-9): a caldera over a planet's date line gives its floor on both sides, and those cells alone leave the hold. MUTATIONS: `wrap` as `false` in `calderas_below_the_sea`'s call; `held[f.0] = false` left out; red.
    #[test]
    fn a_caldera_over_the_date_line_leaves_the_hold_on_both_sides() {
        const GW: usize = 96;
        const GH: usize = 48;
        let mut p = WorldParams::defaults(GW, GH, 1);
        (p.world, p.map_width_km) = (true, 800.0);
        (p.volc.kind_caldera, p.volc.edifice_model, p.volc.morphometry) = (true, true, true);
        let mut t = VolcanoTrace::new(GW * GH);
        // An old arc cone that still has its summit crater: S13 makes a caldera of it.
        t.edifices.push(PlacedEdifice { setting: VolcanicSetting::Arc, cx: 1.0, cy: 24.0, r: 30.0, h: 0.5, kind: Some(EdificeKind::Strato), age: 0.1, years: Some(5e4), crater: Some((0.02, 0.05)), rift_bearing: None });
        let (mut field, mut marks, mut held) = (vec![0.45f32; GW * GH], vec![0f32; GW * GH], vec![true; GW * GH]);
        let (_, floors) = old_volcano_kinds(&p, 0.42, 1.0, &[], &[], &[], Some(&mut t), Some(&mut held), &mut field, &mut marks);
        let side = |west: bool| floors.iter().filter(|f| (f.0 % GW < 48) == west).count();
        assert!(side(true) > 40 && side(false) > 40, "{} and {}", side(true), side(false));
        assert!(floors.iter().all(|f| f.1 == 0.45) && (0..GW * GH).all(|i| held[i] != floors.iter().any(|f| f.0 == i)));
    }

    /// Protects (C-9; the gap its check found): a supervolcano's floor under the sea leaves the hold too, by its own site and not by a cone's rim: here there is
    /// no old arc cone at all. MUTATION: `None` for the site in `calderas_below_the_sea`'s call; red.
    #[test]
    fn a_supervolcanos_floor_below_the_sea_leaves_the_hold() {
        const GW: usize = 96;
        const GH: usize = 64;
        let mut p = WorldParams::defaults(GW, GH, 1);
        (p.map_width_km, p.volc.kind_supervolcano) = (300.0, true);
        let mut t = VolcanoTrace::new(GW * GH);
        t.edifices.push(PlacedEdifice { setting: VolcanicSetting::Hotspot, cx: 48.0, cy: 32.0, r: 12.0, h: 0.1, kind: Some(EdificeKind::Shield), age: 0.1, years: Some(5e4), crater: None, rift_bearing: None });
        let plate = Plate { x: 48.0, y: 32.0, vx: 1.0, vy: 0.0, base: 0.1 };
        // 70 m above the sea, and the caldera is 300 m deep.
        let (mut field, mut marks, mut held) = (vec![0.43f32; GW * GH], vec![0f32; GW * GH], vec![true; GW * GH]);
        let (site, floors) = old_volcano_kinds(&p, 0.42, 1.0, &vec![0; GW * GH], &[plate], &vec![0.1; GW * GH], Some(&mut t), Some(&mut held), &mut field, &mut marks);
        assert!(site.is_some(), "premise: a hotspot under a continent");
        assert!(floors.len() > 20 && floors.iter().all(|f| !held[f.0] && f64::from(field[f.0]) <= 0.42), "{} cells", floors.len());
    }

    /// Protects the metres K7, K8 and K10 lift and lay the young volcanoes by: those of the world's own sea level, as S8 stamped them, and not those of the setting. Taking off and laying on by one
    /// wrong figure nearly cancel in the finished land, so a whole world does not show it; the ice between them would grind the wrong ground. MUTATION: `stamped` reading `p.sea_level`; red.
    #[test]
    fn the_young_are_lifted_in_the_metres_they_were_stamped_in() {
        let mut p = WorldParams::defaults(64, 64, 1);
        (p.sea_level, p.peak_m, p.volc.edifice_model, p.volc.morphometry) = (0.42, 8000.0, true, true);
        let cartalith_terrain::EdificeModel::Morphometric { m_per_unit, .. } = stamped(&p, 0.8, 1.0).model else { panic!("the app's model") };
        assert!((m_per_unit - 40_000.0).abs() < 1e-6, "{m_per_unit}");
    }

    /// Protects S13 on a pile (`cartalith_terrain::volcano_piles`): the calderas are cut out of the volcanoes as they were joined, in the metres of the world's own sea level.
    /// MUTATIONS: `room` as `None` in `cut_calderas`; its metres read at `p.sea_level`; red.
    #[test]
    fn calderas_are_cut_out_of_the_pile() {
        use cartalith_terrain::{volcano_kinds::reprofile_calderas, volcano_piles::Room, EdificeModel};
        const GW: usize = 96;
        const GH: usize = 64;
        let mut p = WorldParams::defaults(GW, GH, 1);
        (p.map_width_km, p.sea_level, p.peak_m) = (200.0, 0.42, 6000.0);
        (p.volc.kind_caldera, p.volc.edifice_model, p.volc.morphometry) = (true, true, true);
        let row = |cx: f64| PlacedEdifice { setting: VolcanicSetting::Arc, cx, cy: 32.0, r: 25.0, h: 0.2, kind: Some(EdificeKind::Strato), age: 0.3, years: Some(5e4), crater: Some((0.02, 0.05)), rift_bearing: None };
        let sea = 0.7;
        let model = EdificeModel::Morphometric { m_per_unit: 6000.0 / (1.0 - sea), cinder_grid_law: false, age_weathering: true, height_limit: true };
        let cut = |by: &dyn Fn(&mut [PlacedEdifice], &mut [f32])| {
            let (mut rows, mut f) = ([row(48.0), row(50.0)], vec![0.9f32; GW * GH]);
            by(&mut rows, &mut f);
            f
        };
        let got = cut(&|rows, f| cut_calderas(&p, sea, 2.0, rows, f));
        let want = |room| cut(&|rows, f| assert_eq!(reprofile_calderas(GW, GH, f, rows, 200.0 / 96.0, 2.0, true, false, room).calderas, 2));
        assert!(got == want(Room::of(model)));
        assert!(got != want(None), "premise: a pile and a sum differ");
    }

    /// Protects S6b (the check of 2026-12-27): the frame, the sea level and the land curve, is the one the volcanoes give as they were drawn, without their height limit, and S8 to S12 take it. A volcano
    /// that is lower than drawn changes its own ground and no other; with the frame of the limited volcanoes 13 of the 44 towns of 24601 moved with none of its volcanoes near. The land here is a plain with a
    /// hill, so its highest land is a volcano. On a map whose level is set and on one that solves it.
    /// MUTATIONS: `volcanism(p, false,` in `frame_as_drawn` as `true`; its curve as `LandFit::Own`; `sea.settled` not set; red.
    #[test]
    fn the_frame_is_the_one_the_volcanoes_give_as_drawn() {
        const GW: usize = 96;
        const GH: usize = 64;
        let n = GW * GH;
        let mut p = WorldParams::defaults(GW, GH, 5);
        (p.map_width_km, p.sea_level, p.peak_m, p.geology_model, p.crater.count) = (400.0, 0.42, 6000.0, true, 0);
        (p.hypsometry_earth, p.hypsometry_il, p.hypsometry_ki, p.tect.orogen_relief, p.tect.high_ceiling, p.peak_earth) = (true, true, true, true, true, true);
        (p.volc.edifice_model, p.volc.morphometry, p.volc.cinder_grid_law, p.volc.provinces) = (true, true, true, false);
        let raw: Vec<f32> = (0..n).map(|i| 0.55 + 0.2 * ((i % GW) as f32 * 0.13).sin() * ((i / GW) as f32 * 0.17).cos()).collect();
        let stress = StressResult { boundary_mask: vec![0; n], boundary_type: vec![0; n], stress_field: vec![0.0; n], shear_field: vec![0.0; n] };
        let plates = [Plate { x: 48.0, y: 32.0, vx: 1.0, vy: 0.0, base: 0.1 }];
        let ids = vec![0u16; n];
        for solved in [false, true] {
            p.world_structure = crate::WorldStructureParams { enabled: solved, continentality: 0.3, fragmentation: 0.5, tectonic_energy: 0.6, ocean_depth: 0.6, hotspot_density: 0.2 };
            // Where the level is set, one high enough for the limit to act.
            p.sea_level = if solved { 0.42 } else { 0.7 };
            let fresh = || SeaSolver { arc_islands: None, causal_sea: None, settled: None };
            let by_hand = |limited: bool| {
                let (sea, mut f, mut marks) = (fresh(), raw.clone(), vec![0f32; n]);
                volcanism(&p, limited, &sea, 12, &stress, &ids, &plates, &mut f, &mut marks);
                let (_, early) = ceiling(&p, &sea, &mut f);
                let level = settle_sea_level(&p, &sea, early, &f);
                (level, level_with_belts(&p, level, None, &marks, None, own_fit(&p, false), &mut f))
            };
            let (mut sea, mut f) = (fresh(), raw.clone());
            let curve = frame_as_drawn(&p, 12, &stress, &ids, &plates, None, false, &mut sea, &mut f);
            let (level, drawn) = by_hand(false);
            assert_eq!(sea.settled.map(f64::to_bits), Some(level.to_bits()), "solved {solved}: the level");
            assert_eq!(format!("{curve:?}"), format!("{:?}", LandFit::As(drawn)), "solved {solved}: the curve");
            assert!(drawn.is_some() && format!("{:?}", by_hand(true)) != format!("{:?}", (level, drawn)), "premise, solved {solved}: the limit would move the frame");
            assert!(f == raw, "the floor is another switch's");
        }
    }

    /// The land S13 leaves of `raw`, with the volcanoes of the draws `(seed, how many, how old at most)` stamped on it one after the other by S8 itself, and what K9 and K10 make of it: the planned land, its table, the levelling's curve and the ground. The curve is `curve` where it is given, else the land's own.
    #[allow(clippy::type_complexity)] // the test reads all of it
    fn settled(p: &WorldParams, raw: &[f32], draws: &[(i32, i32, f64)], curve: Option<LandCurve>) -> (Vec<f32>, Vec<PlacedEdifice>, Option<LandCurve>, Option<YoungGround>) {
        let n = raw.len();
        let stress = StressResult { boundary_mask: vec![0; n], boundary_type: vec![0; n], stress_field: vec![0.0; n], shear_field: vec![0.0; n] };
        let plates = [Plate { x: 48.0, y: 32.0, vx: 1.0, vy: 0.0, base: 0.1 }];
        let (mut f, mut marks, mut t) = (raw.to_vec(), vec![0f32; n], VolcanoTrace::new(n));
        let sea = SeaSolver { arc_islands: None, causal_sea: None, settled: None };
        for &(seed, count, age) in draws {
            let mut p = p.clone();
            (p.tect.seed, p.volc.age) = (seed, age);
            t.edifices.extend(volcanism(&p, true, &sea, count, &stress, &vec![0; n], &plates, &mut f, &mut marks).expect("a table").edifices);
        }
        // Over a plate that sinks: an old stratocone there gets a caldera.
        t.edifices.iter_mut().for_each(|e| e.setting = VolcanicSetting::Arc);
        // Craters: a bowl on open ground and one over the first draw's cones, as S9 would hand them on.
        let craters: Vec<f32> = (0..n).map(|i| [(20.0, 20.0), (70.0, 40.0)].iter().map(|c| -0.05 * (1.0 - ((i % p.gw) as f32 - c.0).hypot((i / p.gw) as f32 - c.1) / 6.0).max(0.0)).sum()).collect();
        f.iter_mut().zip(&craters).for_each(|(h, c)| *h += c);
        let belt: Vec<f32> = (0..n).map(|i| (1.0 - (i % p.gw) as f32 / 30.0).max(0.0)).collect();
        let raw = land_before_ceiling(p, &sea, Some(&t), Some(&belt), Some(&craters), &f);
        let (top, early) = ceiling(p, &sea, &mut f);
        let curve = match curve {
            Some(c) => level_with_belts(p, p.sea_level, Some(&belt), &marks, Some(&craters), LandFit::As(Some(c)), &mut f),
            None => remap_land(p, p.sea_level, None, Some(belt), &marks, Some(craters), own_fit(p, false), &mut f).1,
        };
        let (site, _) = old_volcano_kinds(p, p.sea_level, top, &vec![0; n], &plates, &vec![0.1; n], Some(&mut t), None, &mut f, &mut marks);
        let ground = ground_under_young(p, p.sea_level, early, top, raw, curve, Some(&t), site.as_ref(), &f);
        (f, t.edifices, curve, ground)
    }

    /// Protects K7's promise, stage by stage as the head runs them: the ground it bares is the ground, everywhere, as if the young volcanoes had never been stamped. Under summits the world's top squeezed
    /// flat, on a massif over the top, in a valley a cone dams, over the date line, between old cones that S13 gives calderas; levelled and not; within a tenth of a metre, and to the bit where
    /// no young cone reached and no hollow was dammed. The first build was off by up to 16 km here. And a hard top or old volcanoes alone keep no land at all.
    /// MUTATIONS: the cones taken off after the ceiling; `others` as `stood` or not re-cut; the marks of the planned land, or the curve fitted anew; the old cones' `volcanic_field` left out of `marks`;
    /// `cell_km` over `p.gh`, or `age_weathering` turned round, in `stamped`/`edifice_model` (the check's survivors); each of the two gates of `land_before_ceiling`; red.
    #[test]
    fn the_ground_under_the_young_volcanoes_is_the_ground() {
        const GW: usize = 192;
        const GH: usize = 96;
        // 1.98 km a cell: just fine enough for scoria cones, so a cell told wrongly loses them.
        let base = |levelled: bool| {
            let mut p = WorldParams::defaults(GW, GH, 1);
            (p.world, p.map_width_km, p.sea_level, p.peak_m) = (true, 380.0, 0.42, 6000.0);
            (p.geology_model, p.tect.orogen_relief, p.tect.high_ceiling, p.peak_earth) = (true, true, true, true);
            (p.hypsometry_earth, p.hypsometry_ii, p.hypsometry_il, p.hypsometry_ki) = (levelled, true, true, true);
            let v = &mut p.volc;
            (v.provinces, v.edifice_model, v.morphometry, v.cinder_grid_law, v.kind_caldera) = (false, true, true, true, true);
            p
        };
        // Hills over a plain with a sea in it, a massif over the world's top, and a valley across the map.
        let raw: Vec<f32> = (0..GW * GH).map(|i| {
            let (x, y) = ((i % GW) as f32, (i / GW) as f32);
            let massif = 1.2 * (1.0 - (x - 140.0).hypot(y - 50.0) / 40.0).max(0.0);
            let valley = 0.12 * (1.0 - (y - 30.0 - 0.1 * x).abs() / 3.0).max(0.0);
            0.52 + 0.06 * (x * 0.21).sin() * (y * 0.17).cos() + massif - valley - 0.3 * (1.0 - (x - 60.0).hypot(y - 80.0) / 18.0).max(0.0)
        }).collect();
        let is_young = |e: &PlacedEdifice| e.years.is_some_and(|y| y < cartalith_terrain::volcano_age::FRESH_YEARS);
        for levelled in [true, false] {
            let p = base(levelled);
            // Six volcanoes that are all old, then 25 that are all young: a draw under 0.16 is under 10 000 years.
            let old = (1..60).map(|s| (s, 6, 1.0)).find(|&d| { let t = settled(&p, &raw, &[d], None).1; !t.iter().any(is_young) && t.iter().any(cartalith_terrain::volcano_kinds::is_caldera_cone) }).expect("a draw of old volcanoes only, one with a caldera");
            let (planned, table, curve, ground) = settled(&p, &raw, &[old, (17, 25, 0.12)], None);
            let ground = ground.expect("young volcanoes");
            let (truth, _, _, none) = settled(&p, &raw, &[old], curve);
            assert!(none.is_none(), "land kept for old volcanoes");
            assert_eq!(ground.rows.len(), 25);
            assert_eq!(curve.is_some(), levelled, "premise: S12 moved the land");
            let mut bared = planned.clone();
            ground.lift.iter().for_each(|&(i, by)| bared[i] = (f64::from(bared[i]) - by) as f32);
            let m = p.peak_m / (1.0 - p.sea_level);
            // The two draws are stamped one after the other, so an old cone and a young one that share ground are added and not joined, as one world's would be
            // (`volcano_piles`; `young_worlds_tests::the_young_come_off_a_pile_and_go_on_again` has those): a dozen cells, told apart here.
            let on = |j: usize, rows: &[PlacedEdifice]| rows.iter().any(|e| {
                let dx = ((j % GW) as f64 - e.cx).abs();
                dx.min(GW as f64 - dx).hypot((j / GW) as f64 - e.cy) <= e.r
            });
            let far = |bar: f64| (0..GW * GH).filter(|&j| (f64::from(bared[j]) - f64::from(truth[j])).abs() * m >= bar).collect::<Vec<_>>();
            assert!(far(0.1).iter().all(|&j| on(j, &table[..6]) && on(j, &table[6..])), "levelled {levelled}: the ground is off by a tenth of a metre");
            assert!(far(0.1).len() <= 20 && far(20.0).is_empty(), "levelled {levelled}: {} cells where the two draws overlap", far(0.1).len());
            // The top squeezed summits whose ground lies well under it, and one cone lies over the date line.
            let squeezed = (0..GW * GH).filter(|&i| planned[i] > 1.1 && planned[i] - truth[i] > 0.1).count();
            assert!(squeezed > 200, "premise: {squeezed} cells of squeezed summits");
            assert!(table[6..].iter().any(|e| e.cx - e.r < 0.0 || e.cx + e.r > GW as f64), "premise: over the date line");
            let beside = |i: usize| table[6..].iter().all(|e| { let d = ((i % GW) as f64 - e.cx).abs(); d.min(GW as f64 - d).hypot((i / GW) as f64 - e.cy) > e.r });
            // Levelled, only where a cone had dammed a hollow does the land beside it move: about one cell in a hundred here, and every one with a curve of its own.
            let moved = ground.lift.iter().filter(|l| beside(l.0)).count();
            assert!(moved <= if levelled { GW * GH / 50 } else { 0 }, "{moved} cells moved where no young cone stands");
        }
        let mut p = base(true);
        p.tect.orogen_relief = false;
        assert!(settled(&p, &raw, &[(5, 25, 0.12)], None).3.is_none());
    }
}
