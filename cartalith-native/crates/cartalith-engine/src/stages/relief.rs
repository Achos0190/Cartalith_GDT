//! Stages S2, S3 and S5 to S13: the inputs, and the relief from the substrate's field to the settled land and sea. The
//! substrate itself (S4) is `tectonic_substrate`. See the parent module for the rules these functions keep.

use super::{BeltRockRecord, OrogenRelief, Routing, SeaSolver};
use crate::{fill_tilt_for, late_breach_cells, open_gpu_set, orogen_relief_stage, roughness_for, BeltEnvelope, Cb8Ground, WorldParams};
use cartalith_terrain::{apply_world_structure_sea_level, compute_resistance, generate_continentality_field, Plate, StressResult};
use cartalith_terrain::stamp_craters;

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
/// so every flow routing below (S16, S18, S19f, S19g, S19h, S20) and the stored world route one tree.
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
    // `record_usage` call at the tail of this function: that one is inside an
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
    let rough = roughness_for(p);
    let rough_seed = rough.as_ref().map(|_| p.tect.seed as i64);
    // The basin-routing tilt (2026-11-13; `WorldParams::basin_routing`), the
    // same for every routing surface below so the accumulation and channel
    // trees are one tree. `Breadth` (off, or no integrated drainage) is the
    // surface every call below built before, cell for cell.
    let tilt = fill_tilt_for(p);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S3 routing", "gpu_set" => gpu_set.is_some(), "rough_seed" => rough_seed, "tilt" => format!("{tilt:?}"));
    (gpu_set, Routing { integrate: p.integrate_drainage, rough, rough_seed, tilt })
}

/// **S5, the island arcs and the choice of sea solver** (CB-4, CB-4b; owner Ruling KR).
///
/// Reads the causal belt's record (`None` where none was drawn) and the substrate's `field`. Writes nothing but the
/// returned [`SeaSolver`], which S10 and S11 solve with. Before the relief stage, which moves the field the arcs are
/// judged on and drops the record.
pub(crate) fn arc_islands_sea(p: &WorldParams, belt_env: Option<&BeltEnvelope>, field: &[f32]) -> SeaSolver {
    // CB-3 (`tect.belt_causal`, a causal belt drawn): the sea level the substrate levelled the ground against (study
    // section 11.1, stage 3, step 1, `S0`'s), `None` everywhere else. The world does not keep it: every level below is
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
    SeaSolver { arc_islands, causal_sea }
}

/// **S6, orogen relief** (Ruling CU item 1; [`orogen_relief_stage`] does the work): lift, gullies and dissection on the
/// orogen belt, and CB-8's erosion on a causal one. ADDS the relief term; the dissection DERIVES from the surface.
///
/// - Reads: `oro` and `stress` (`compute_height`'s uplift term), `belt_rock`'s zones, `belt_env` (CB-8's envelope, rise
///   and beds), and `sea0`, an estimate of the level S11 settles (`CAUSAL_ORDER_DESIGN.md` §4.5 keeps it, named).
/// - Writes: `field`, and [`OrogenRelief`]. Nothing with `tect.orogen_relief` off (the parity path).
///
/// After the substrate and before volcanism, so the cones stand on the ridged belt. Takes `oro` and `belt_env` by value
/// because it is their last reader and must free both before the volcano fields are allocated. It dissects rock-blind
/// because the resistance field (S7) comes after it; R1.5's C-1 moves S7 up and C-4 lets it read rock.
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
    // anchor otherwise (re-taken after volcanism below; the term never moves a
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
        // and the relief and the breach below are as before by control flow.
        let causal_zone = belt_rock.filter(|_| p.tect.belt_causal).map(|(zone, _, _)| zone.as_slice());
        // CB-8 (study section 11.10, "CB-8's build specification, rock-free", steps 1-3): where a causal belt is drawn,
        // `None` with the switch off or no causal belt drawn ([`orogen_relief_stage`] says what it changes).
        let cb8 = belt_env
            .as_ref()
            .zip(belt_rock)
            .filter(|(b, _)| p.tect.belt_causal && !b.rise.is_empty())
            .map(|(b, (zone, _, frame))| Cb8Ground { zone, env_m: &b.env_m, rise: &b.rise, cell_km: frame.cell_km, beds: b.beds.as_ref() });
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
        if p.hypsometry_earth {
            belt_weight = Some(belt);
        }
    }
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S6 orogen relief", "ran" => p.tect.orogen_relief, "field" => field, "orogen_belt" => orogen_belt, "belt_weight" => belt_weight, "cb7_cut_m" => cb7_rock.as_ref().map(|c| &c.1));
    drop(oro);
    // Stage 3's record served the relief stage (CB-8) and the sea solve's choice; nothing below reads it.
    drop(belt_env);
    OrogenRelief { orogen_belt, belt_weight, cb7_rock }
}

/// **S7, the rock-resistance field** (`computeResistance`): how hard each cell is to cut. DERIVES from the crust and its
/// age.
///
/// Reads `base_raw` and `age_field` in a planet window, else `plate_id`, `plates` and `age_field`. Writes the returned
/// field, which S19a, S19d, S19e and S20 read. Its place after the relief stage is an accident of the substrate's
/// extraction: rock comes before relief, and R1.5's C-1 moves it ahead of S6 (an identity today, nothing between reads it).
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
    // substrate; moved after it unchanged. A pure function of `plate_id`,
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

/// **S8, volcanism** (`stampVolcanoes`, reference HTML lines 3474-3478): places the edifices and stamps them. ADDS.
///
/// - Reads: `stress` (the boundary mask, field and types choose the sites), `plate_id`, `plates`, `volc_count` (S1's), and
///   for the cinder law an estimate of the sea level S11 settles. Draws the volcano stream (`seed ^ 0x5bf03635`), which no
///   other stage may draw.
/// - Writes: `field`, `volcanic_field`, and the returned edifice table with each rift edifice's trend (`None` with the
///   geology model off or no volcano).
///
/// After the relief stage, so the cones stand on the ridged belt; before the craters, the reference's order. Every
/// edifice is stamped here, the young ones too, so the carve and the ice cut cones younger than they are: R1.5's C-5
/// ages the stamps and C-7 lays the young ones down after the ice.
pub(crate) fn volcanism(
    p: &WorldParams,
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
        // `EdificeModel::Reference` is `stampOneVolcano` exactly; the
        // morphological model is opt-in and needs its own owner ruling before
        // it can be the default. See `VolcanismParams::edifice_model`.
        let edifice = if p.volc.edifice_model && p.volc.morphometry {
            // VA-5: the stamp's normalised heights stand at `peak_m / (1 -
            // sea)` metres per unit (`cartalith_terrain::geology::m_to_norm`'s
            // relation), with the sea level as configured -- a World
            // Structure archetype re-anchors it later, after the stamps.
            // Ruling CX item 4: with the grid-aware cinder law, the metres
            // per unit the FINAL field will have -- on a World Structure
            // world the sea is re-anchored after the stamps
            // (`apply_world_structure_sea_level`, below), so it is estimated
            // here from the same rule on the pre-volcano field. Measured: on
            // 24601's archipelago the configured sea gave 6 897 m per unit
            // where the final field has 12 557, so every cone the law sized
            // stood about 1.8 times as steep as intended (H/W 0.28, mean
            // flank 44°, past scoria's angle of repose); with the estimate,
            // H/W 0.167 and 29.9°. Without the law the configured sea is
            // kept, VA-5's arithmetic exactly.
            let sea_for_scale = if p.volc.cinder_grid_law && p.world_structure.enabled {
                cartalith_terrain::apply_world_structure_sea_level(field, p.world_structure.continentality)
            } else {
                p.sea_level
            };
            cartalith_terrain::EdificeModel::Morphometric { m_per_unit: p.peak_m / (1.0 - sea_for_scale).max(1e-6), cinder_grid_law: p.volc.cinder_grid_law, gully_by_kind: p.volc.gully_by_kind, cinder_floor_cull: p.volc.cinder_floor_cull }
        } else if p.volc.edifice_model {
            cartalith_terrain::EdificeModel::Morphological
        } else {
            cartalith_terrain::EdificeModel::Reference
        };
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
/// 3365-3369). One exposure age serves every crater whatever ground it struck; R1.5's C-6 gives each its own.
pub(crate) fn craters(p: &WorldParams, field: &mut [f32], impact_field: &mut [f32]) {
    let (gw, gh) = (p.gw, p.gh);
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
    stamp_craters(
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
        // the one-cell Laplacian below, while `crater_degradation_tau` works in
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
        // and what saturates the top after it (`soft_ceiling_to` below). Off,
        // the reference's square-window clamp runs unchanged.
        p.tect.orogen_relief,
        field,
        impact_field,
    );
    cartalith_terrain::stage_trace!("generate_terrain_inner", "S9 craters", "field" => field, "impact_field" => impact_field, "crater_count" => crater_count);
}
