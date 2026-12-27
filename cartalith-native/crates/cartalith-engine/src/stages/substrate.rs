//! Stage S4, the tectonic substrate, in its stages S4a to S4k: from the plates to the land's first height. `tectonic_substrate`
//! drives them, for generation and for the New World preview alike, so none may record progress or a GPU backend (that
//! function's doc says why). See the parent module for the rules these functions keep.

use crate::{
    belt_replaces_stamp, gate_peak_m, level_land, peak_from_energy, peak_from_energy_earth, plate_base_blur_r, substrate_basin_ref,
    world_structure_orogeny_ks, BeltEnvelope, WorldParams, PEAK_CM_PER_UNIT,
};
use cartalith_terrain::planet_window::PlanetFrame;
use cartalith_terrain::{
    assign_plates, build_age_field, build_orogeny_field, build_plates, compute_flexure, compute_height, compute_heterogeneity, compute_warp,
    gauss_blur, normalize_field, smooth_orogeny, tag_boundary_types, trace_boundaries, HeightParams, OrogenyParams, Plate, StressResult,
    WorldStructure,
};

/// **S4a, the domain warp** (`buildWarp`): per-cell offsets that bend the plate edges and the noise, `None` where the warp
/// is under half a cell. ADDS: a root input, positional noise from the seed.
pub(crate) fn warp(p: &WorldParams) -> Option<(Vec<f32>, Vec<f32>)> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Warp is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]): its
    // GPU kernel's f32 value noise gave a different field on each device
    // measured (PC `b6f9c648`, 6T `abb0cb86`), and every later stage inherits
    // the warp, so the GPU world was a different world per device. The
    // split-tiles mode's row bands (`warp_grid_gpu_split`) split only this
    // kernel, so that mode has nothing to split in generation now.
    let warp = compute_warp(gw, gh, p.tect.seed, p.tect.warp, world);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4a warp", "warp_x" => warp.as_ref().map(|w| &w.0), "warp_y" => warp.as_ref().map(|w| &w.1));
    warp
}

/// **S4b, the plates**: their centres, motions and bases, and in a planet window (BR-1) the per-cell plate map and the map's
/// frame on the planet. ADDS: a root input. Draws the plate stream (a window's, the planet's);
/// S4j draws the planet's again from the same seed for a causal belt, a second copy and not a continuation. No other stage may.
///
/// Reads the seed, `tect.lloyd`, `tect.warp`, the derived plate count and, off a window, the continentality field (each
/// plate's base). `windowed` is whether BR-1's window applies.
#[allow(clippy::type_complexity)] // the plates, then the window's plate map and frame, which exist together or not at all
pub(crate) fn plates(
    p: &WorldParams,
    tect_plates: usize,
    window_km: f64,
    windowed: bool,
    world_structure_arg: Option<WorldStructure<'_>>,
) -> (Vec<Plate>, Option<Vec<u16>>, Option<PlanetFrame>) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // BR-1 (owner Ruling KC D1): a region under World Structure is a window
    // onto a planet's plates. Its plates and per-cell plate map come from
    // `planet_window::window_plates` (CPU: a nearest-plate search at each
    // cell's planet position, not the JFA), and its crust per cell from
    // `window_crust`; the map's own warp still shapes heterogeneity and height
    // (S4i, S4k). Off (the switch, a world map, a Classic world) nothing here moves.
    let (plates, window_id, window_frame) = if windowed {
        let (plates, id, frame) = cartalith_terrain::planet_window::window_plates(gw, gh, window_km, p.tect.seed, tect_plates, p.tect.lloyd, p.tect.warp);
        (plates, Some(id), Some(frame))
    } else {
        (build_plates(gw, gh, p.tect.seed as u32, tect_plates, p.tect.lloyd, world, world_structure_arg), None, None)
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4b plates", "plates" => format!("{plates:?}"), "window_frame" => format!("{window_frame:?}"));
    (plates, window_id, window_frame)
}

/// **S4c, the plate map**: the plate each cell lies on (`assignPlates`), or `window_id` where S4b's window made it already.
/// DERIVES from the plates and the warp.
///
/// The first of the two stages with a GPU path; one that ran is appended to `gpu_stages_used`, and any invalid answer from
/// the device falls back to the CPU.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn plate_id(
    p: &WorldParams,
    gpu_device: Option<&cartalith_gpu::GpuDevice>,
    plates: &[Plate],
    window_id: Option<Vec<u16>>,
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    gpu_stages_used: &mut Vec<String>,
) -> Vec<u16> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // `world` reaches the kernel: a world map's plates wrap at the x seam on
    // the GPU exactly as `assign_plates` wraps them on the CPU. Until
    // 2026-09-24 it was never passed, and the kernel had no wrap, so the
    // shipped shell (GPU on at boot) cut every seam-straddling plate in two.
    let plate_id = if let Some(id) = window_id {
        id
    } else if p.use_gpu {
        let plate_x: Vec<f32> = plates.iter().map(|pl| pl.x as f32).collect();
        let plate_y: Vec<f32> = plates.iter().map(|pl| pl.y as f32).collect();
        gpu_device
            .as_ref()
            .and_then(|gpu| {
                cartalith_gpu::assign_plates_grid_gpu_with(gpu, gw as u32, gh as u32, &plate_x, &plate_y, warp_x, warp_y, world)
            })
            // Any unassigned cell => treat as a failed dispatch, fall back. So is
            // an id past the last plate: the CPU stress loop indexes `plates` by
            // it, and an out-of-range index is a panic in the Godot process, not
            // a wrong map (seen once, `cartalith_gpu::read_back`'s lost-device note).
            .filter(|ids| ids.iter().all(|&id| id >= 0 && (id as usize) < plates.len()))
            .map(|ids| {
                gpu_stages_used.push("plate_assignment".to_string());
                ids.into_iter().map(|id| id as u16).collect::<Vec<u16>>()
            })
            .unwrap_or_else(|| assign_plates(gw, gh, world, plates, warp_x, warp_y))
    } else {
        assign_plates(gw, gh, world, plates, warp_x, warp_y)
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4c plate_id", "plate_id" => plate_id);
    plate_id
}

/// **S4d, the window's crust** (BR-1): the crust under each cell and the coast relief laid on it after S4g's blur, both
/// `None` off a window. DERIVES from the continentality field and the plates; the coast relief ADDS noise.
///
/// `window_cf` is the archetype's ocean depth and its continentality field, `Some` exactly in a window.
pub(crate) fn window_crust(
    p: &WorldParams,
    window_km: f64,
    window_cf: Option<(f64, &[f32])>,
    plate_id: &[u16],
    plates: &[Plate],
) -> (Option<Vec<f32>>, Option<Vec<f32>>) {
    let gw = p.gw;
    // In a window the margins are typed by the crust they cross (one plate there
    // spans continent and ocean); `None` is `compute_stress` exactly. The
    // window also returns its coast relief, laid on the base field after the
    // blur in S4g (`planet_window::window_crust`; the BR-1 coast fix, 2026-12-13).
    let (window_crust, coast_relief) = match window_cf.map(|(ocean_depth, cf)| {
        let cell_km = window_km / gw as f64;
        cartalith_terrain::planet_window::window_crust(cf, plate_id, plates, p.world_structure.continentality, ocean_depth, gw, cell_km, p.tect.seed)
    }) {
        Some((crust, relief)) => (Some(crust), Some(relief)),
        None => (None, None),
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4d window crust", "window_crust" => window_crust, "coast_relief" => coast_relief);
    (window_crust, coast_relief)
}

/// **S4e, the plate-boundary stress** (`computeStress`): boundaries, their kinds, the signed stress and the shear.
/// DERIVES from the plates' motions and, in a window, the crust they carry.
pub(crate) fn stress(
    p: &WorldParams,
    tect_vel: f64,
    plate_id: &[u16],
    plates: &[Plate],
    window_crust: Option<&[f32]>,
) -> StressResult {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Stress is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its GPU form is the same on every device measured but slower than the
    // CPU on the 6T (648 against 570 ms), and a GPU stage on some devices only
    // would make two worlds again.
    let stress = cartalith_terrain::compute_stress_typed(gw, gh, world, plate_id, plates, tect_vel, p.tect.blur_r, window_crust);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4e stress", "stress_field" => stress.stress_field, "boundary_mask" => stress.boundary_mask, "boundary_type" => stress.boundary_type, "shear_field" => stress.shear_field);
    stress
}

/// **S4f, the flexure** (`computeFlexure`): the lithosphere's bending beside loaded boundaries. DERIVES from the stress.
pub(crate) fn flexure(p: &WorldParams, stress: &StressResult) -> Vec<f32> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Flexure is CPU on both paths (Ruling EZ item 3, [`GPU_PATH_KERNELS`]):
    // its blur runs at three times the base blur's radius, and the box
    // kernel's per-cell cost grows with the radius, so on the 6T the GPU was
    // slower (485 against 369 ms). `flexure_gpu` stays for the bench.
    let flexure_field = compute_flexure(gw, gh, &stress.boundary_mask, &stress.stress_field, p.tect.blur_r, world);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4f flexure", "flexure_field" => flexure_field);
    flexure_field
}

/// **S4g, the base field**: `(base_raw, base_field)`, the crust per cell and its blur with the window's coast relief on it.
/// DERIVES.
///
/// Consumes S4d's crust, or takes each cell's plate base. The second of the two stages with a GPU path (S4c's rules).
/// `base_raw` is kept to the end of the world as `WorldState::crust_field`.
pub(crate) fn base_field(
    p: &WorldParams,
    gpu_device: Option<&cartalith_gpu::GpuDevice>,
    plate_id: &[u16],
    plates: &[Plate],
    window_crust: Option<Vec<f32>>,
    coast_relief: Option<Vec<f32>>,
    gpu_stages_used: &mut Vec<String>,
) -> (Vec<f32>, Vec<f32>) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let base_raw: Vec<f32> = match window_crust {
        Some(crust) => crust,
        None => plate_id.iter().map(|&pid| plates[pid as usize].base as f32).collect(),
    };
    let base_blur_r = plate_base_blur_r(&p.tect);
    let base_field = if p.use_gpu {
        match gpu_device.and_then(|gpu| {
            cartalith_gpu::gauss_blur_grid_gpu_with(gpu, &base_raw, base_blur_r, gw as u32, gh as u32, world)
        }) {
            Some(v) => {
                gpu_stages_used.push("base_field_blur".to_string());
                v
            }
            None => gauss_blur(&base_raw, base_blur_r, gw, gh, world),
        }
    } else {
        gauss_blur(&base_raw, base_blur_r, gw, gh, world)
    };

    // BR-1's coast (`planet_window::window_crust`): the window's coast relief
    // goes on after the blur, which would otherwise erase every octave finer
    // than a few cells and leave the coast the level set of a smooth ramp.
    // Outside a window there is none and the base field is the blur's.
    let base_field = match coast_relief {
        Some(relief) => base_field.iter().zip(&relief).map(|(&b, &r)| b + r).collect(),
        None => base_field,
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4g base field", "base_raw" => base_raw, "base_field" => base_field);
    (base_raw, base_field)
}

/// **S4h, the crust's age** (`buildAgeField`): distance from the plate boundaries. DERIVES from the boundary mask.
pub(crate) fn age(p: &WorldParams, stress: &StressResult) -> Vec<f32> {
    let (gw, gh) = (p.gw, p.gh);
    let age_field = build_age_field(gw, gh, &stress.boundary_mask, p.world && p.seam_fit);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4h age", "age_field" => age_field);
    age_field
}

/// **S4i, the crust's heterogeneity** (`computeHeterogeneity`). DERIVES from the age; ADDS warped noise.
pub(crate) fn heterogeneity(p: &WorldParams, age_field: &[f32], warp_x: Option<&[f32]>, warp_y: Option<&[f32]>) -> Vec<f32> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Heterogeneity is CPU on both paths (Ruling EZ item 3,
    // [`GPU_PATH_KERNELS`]): its GPU kernel's f32 noise differed between the
    // devices measured (PC `29a576a9`, 6T `3e7f9860`).
    let heterogeneity_field = compute_heterogeneity(gw, gh, p.tect.seed, p.map_width_km, world, p.seam_fit, age_field, warp_x, warp_y);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4i heterogeneity", "heterogeneity_field" => heterogeneity_field);
    heterogeneity_field
}

/// **S4l, the platform cover** (C-10): the beds that lie on the continents' basement, before anything rises through them. ADDS:
/// noise in planet kilometres, a root input but for the plates' margins; the parity path never runs it.
///
/// `None` without `geology_cover` or without a rock column. `window_frame` is S4b's; a planet map is its own frame, and a classic
/// region lies at its climate's latitude. Must stand before S4j: the belts rise through these beds.
pub(crate) fn platform_cover(
    p: &WorldParams,
    window_km: f64,
    window_frame: Option<PlanetFrame>,
    plates: &[Plate],
) -> Option<cartalith_terrain::geology::cover::Cover> {
    let cover = (p.geology_cover && p.geology_model).then(|| {
        let (gw, gh, world) = (p.gw, p.gh, p.world);
        let frame = match window_frame {
            Some(f) => f,
            None if world => PlanetFrame::world(window_km, gw),
            None => PlanetFrame::region(window_km, gw, p.climate.lat_n, p.tect.seed),
        };
        let row_lat: Vec<f64> = (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
        cartalith_terrain::geology::cover::lay(&cartalith_terrain::geology::cover::CoverInputs {
            gw,
            gh,
            world,
            seed: p.tect.seed,
            frame,
            row_lat_deg: &row_lat,
            plates,
        })
    });
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4l platform cover", "thick_m" => cover.as_ref().map(|c| &c.thick_m), "arch_m" => cover.as_ref().map(|c| &c.arch_m), "beds" => cover.as_ref().map(|c| &c.beds));
    cover
}

/// The height formula (reference HTML lines 3361-3363) over the fields S4a to S4i made, a pure function of the orogeny it is
/// given. A value and not a stage because S4j reads the field without its belt (`S0`, CB-2) before drawing the belt, and
/// S4k reads the field with it. Must never hold a field a later stage changes.
pub(crate) struct HeightFormula<'a> {
    /// The map's width in cells.
    pub(crate) gw: usize,
    /// The map's height in cells.
    pub(crate) gh: usize,
    /// S4g's blurred base.
    pub(crate) base_field: &'a [f32],
    /// S4e's signed stress.
    pub(crate) stress_field: &'a [f32],
    /// S4f's flexure.
    pub(crate) flexure_field: &'a [f32],
    /// S4i's heterogeneity.
    pub(crate) heterogeneity_field: &'a [f32],
    /// S4h's age.
    pub(crate) age_field: &'a [f32],
    /// S4a's warp, eastward; `None` with [`Self::warp_y`].
    pub(crate) warp_x: Option<&'a [f32]>,
    /// S4a's warp, southward.
    pub(crate) warp_y: Option<&'a [f32]>,
    /// The formula's weights ([`height_params`]).
    pub(crate) params: HeightParams,
}

impl HeightFormula<'_> {
    /// `compute_height` with the orogeny `o`, `None` for a map with none (a classic world).
    pub(crate) fn of(&self, o: Option<&[f32]>) -> Vec<f32> {
        compute_height(
            self.gw,
            self.gh,
            self.base_field,
            self.stress_field,
            self.flexure_field,
            self.heterogeneity_field,
            self.age_field,
            self.warp_x,
            self.warp_y,
            o,
            &self.params,
        )
    }
}

/// [`HeightFormula`]'s weights for this world, the reference's `state.tect` values.
pub(crate) fn height_params(p: &WorldParams) -> HeightParams {
    HeightParams {
        nf: 5.0 * cartalith_terrain::terrain_detail_k(p.gw, p.map_width_km),
        seed: p.tect.seed,
        a: p.tect.alpha,
        b: p.tect.beta,
        age_inf: p.tect.age_inf,
        fwt: p.tect.flexure,
        hwt: p.tect.hetero,
        world: p.world,
        seam: p.seam_fit,
        ridged: p.tect.ridged,
    }
}

/// S4j's product: the orogeny S4k raises the land with, and the belt's own record.
pub(crate) struct Orogeny {
    /// The smoothed orogeny field the height formula adds, `None` on a classic world.
    pub(crate) oro: Option<Vec<f32>>,
    /// The smoothed field before the belt joined it, and the belt's zones and fold field (BR-3); `None` where no belt was
    /// drawn.
    pub(crate) stamps: Option<(Vec<f32>, Vec<u8>, Vec<f32>)>,
    /// What stage 3 of the causal belt joins ([`CausalEnvelope`]); `None` off the causal switch.
    pub(crate) envelope: Option<CausalEnvelope>,
    /// [`BeltEnvelope::arc_stamps`].
    pub(crate) arc_stamps: usize,
}

/// CB-2 (`tect.belt_causal`, owner Rulings KK and KM): a causal belt as drawn, before S4k joins it to the ground. Named as
/// the fields of [`BeltEnvelope`] they become.
pub(crate) struct CausalEnvelope {
    /// `S0`, the field without the belt (`compute_height` over the stamps alone).
    pub(crate) raw0: Vec<f32>,
    /// `S0` with the stamps under the drawn zones taken off.
    pub(crate) under: Vec<f32>,
    /// The envelope in metres.
    pub(crate) env_m: Vec<f32>,
    /// The margins as drawn.
    pub(crate) lines: Vec<cartalith_terrain::belt::MarginLine>,
    /// CB-3b: the stamped field's top, the scale the ground is read at.
    pub(crate) top: f32,
    /// CB-4: whether this is the front tier.
    pub(crate) front: bool,
    /// CB-4b: the island arcs' edifices.
    pub(crate) arc: cartalith_terrain::belt::Arcs,
    /// CB-6: the margin's normal per cell (`belt::Belt::normal`), which stage 5's strike reads.
    pub(crate) normal: Vec<[f32; 2]>,
}

/// **S4j, the orogeny** (World Structure only): the mountain stamps on the traced boundaries and, on a map that knows where
/// it lies on the planet, the belts in km drawn over them. DERIVES from the stress and the plates; the belt's along-strike
/// noise ADDS.
///
/// - Reads: `stress`, `base_raw`, `plate_id`, `plates`, `belt_frame` (`None`: stamps only), and the height formula, for
///   the field without the belt that a causal belt is drawn on.
/// - Writes nothing but its result.
///
/// After S4a to S4i because the belt reads the field they make; before S4k, which raises the land with it.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn orogeny(
    p: &WorldParams,
    tect_plates: usize,
    tect_vel: f64,
    window_km: f64,
    belt_frame: Option<PlanetFrame>,
    plate_id: &[u16],
    plates: &[Plate],
    stress: &StressResult,
    base_raw: &[f32],
    height: &HeightFormula<'_>,
) -> Orogeny {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let mut envelope: Option<CausalEnvelope> = None;
    let mut stamps: Option<(Vec<f32>, Vec<u8>, Vec<f32>)> = None;
    let mut arc_stamps = 0usize;
    let oro = if p.world_structure.enabled {
        let mut graph = trace_boundaries(&stress.boundary_mask, gw, gh, p.tect.boundary_crossing_number);
        tag_boundary_types(&mut graph, &stress.boundary_type, gw);
        let (fold_k, trench_k, fault_block_k) = world_structure_orogeny_ks(&p.world_structure);
        let belt_inputs = belt_frame.map(|frame| cartalith_terrain::belt::BeltInputs {
            gw,
            gh,
            world,
            frame,
            seed: p.tect.seed,
            plate_id,
            plates,
            vel: tect_vel,
            cm_per_unit: PEAK_CM_PER_UNIT,
            crust: base_raw,
            boundary_type: &stress.boundary_type,
            stress: &stress.stress_field,
            peak_m: p.peak_m,
            trench_k,
            // CB-6 (`tect.belt_causal`; study section 11.10, step 1): under the causal switch BR-3's fold field does not
            // join the envelope; `tect.belt_folds` there turns CB-6's whalebacks on instead (`belt::structure`, in S4k).
            // Off, BR-3's field as before, by control flow.
            folds: p.tect.belt_folds && !p.tect.belt_causal,
            // Ruling KF's gate reads BR-2's sections under CB-2 as well (since CB-4 it chooses the tier, `front` below, and
            // stays `belt::belts_on`); the causal inputs join below, for the belt itself.
            causal: None,
        });
        // Ruling KF (owner, 2026-12-13, with both amendments): the planet and windows of 3 200 km and wider always
        // draw the belts; a narrower window only where it shows a long enough collision margin for a belt of its
        // width (`belt::belts_on`, a pure function of the map's geometry). Otherwise the stamps, as with the switch
        // off (CB-4: the front tier under the switch, below). `window_km` is the map's real width, so the New World
        // preview reads the same rule.
        // CB-3: under the planet unit anchor the gate reads BR-2's sections at the map's own anchor ([`gate_peak_m`]).
        let gate_peak = gate_peak_m(p);
        let gate_open = belt_inputs.as_ref().is_some_and(|inp| {
            cartalith_terrain::belt::belts_on(&cartalith_terrain::belt::BeltInputs { peak_m: gate_peak, ..*inp }, &graph.polylines, window_km)
        });
        // CB-4 (`tect.belt_causal`; owner Ruling KM O1, study section 11.3): the gate no longer chooses between the belt and
        // the stamps but between the full tier and the front tier, so under the switch every framed map draws its collision
        // and ocean-continent margins as a km belt (`front` marks the shut gate); the cell-sized stamps for those margins
        // are gone. With the switch off, as before: the belt where the gate is open and the stamps where it is shut.
        let front = !gate_open && p.tect.belt_causal;
        let belt_inputs = belt_inputs.filter(|_| gate_open || front);
        let oro_params = OrogenyParams {
            blur_r: p.tect.blur_r,
            seed: p.tect.seed,
            shear: Some(&stress.shear_field),
            fold_k,
            trench_k,
            fault_block_k,
        };
        // CB-3b (owner Ruling KP (b), "scale on the old field"): where a causal belt will be drawn, the highest value of
        // the stamped field, `compute_height` over the orogeny with every margin's old stamp (the collision and
        // ocean-continent stamps the belt replaces included, before they are dropped below): the field the map had with
        // its old mountains, the belt-free world bar B13b compares with. `belt::ground_field` reads the causal belt's
        // ground at its scale. `Some` exactly where the switch is on and a belt is drawn (either tier, CB-4), which is the
        // causal branch's condition below; nothing else reads it, so the switch off computes nothing more.
        let stamped_top = belt_inputs.as_ref().filter(|_| p.tect.belt_causal).map(|_| {
            let old = smooth_orogeny(&build_orogeny_field(&graph.polylines, &stress.stress_field, base_raw, gw, gh, &oro_params), gw, gh, p.tect.blur_r, world);
            height.of(Some(&old)).into_iter().fold(f32::NEG_INFINITY, f32::max)
        });
        if belt_inputs.is_some() {
            // CB-4b: the front tier draws island arcs (ocean-ocean margins) as the belt's arcs, so their stamps go too.
            graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, front));
        }
        arc_stamps = graph.polylines.iter().filter(|pl| pl.kind == cartalith_terrain::btype::ARC_OO).count();
        let raw = build_orogeny_field(&graph.polylines, &stress.stress_field, base_raw, gw, gh, &oro_params);
        let mut oro = smooth_orogeny(&raw, gw, gh, p.tect.blur_r, world);
        if let Some(inp) = &belt_inputs {
            let belt = if let Some(top) = stamped_top {
                // CB-2: `S0`, the field without the belt, says which cells lie under the sea (a collision crest plunges
                // where its margin runs out to sea), and each pair's length and junctions come from the planet's grid,
                // for a window and a world map alike, so a margin's length is one number in every map of the planet
                // (bar CB-C4 (b); a world map read on its own 2 048-cell grid gave 7 377 km where the windows gave
                // 7 746 km for one pair, 3 200 km 12345, 2026-12-14).
                let raw0 = height.of(Some(&oro));
                let sea = cartalith_terrain::belt::sea_of(&raw0, 1.0 - p.world_structure.continentality);
                let planet = cartalith_terrain::planet_window::planet_plates(p.tect.seed, tect_plates, p.tect.lloyd);
                let pairs = cartalith_terrain::planet_window::planet_margins(&planet, p.tect.seed, p.tect.warp);
                let summit = if p.peak_earth { peak_from_energy_earth } else { peak_from_energy };
                // CB-7 (Ruling LA (ai)): the zones and `E` read through the rock's warp, with the rock switch and the folds.
                let warp = p.tect.belt_rock && p.tect.belt_folds;
                let causal = cartalith_terrain::belt::Causal { summit, pairs: &pairs, sea: &sea, front, warp };
                let mut belt = cartalith_terrain::belt::build_belt(&cartalith_terrain::belt::BeltInputs { causal: Some(causal), ..*inp });
                // `t_scale` is 0 only where no margin carries stress, and then the uplift is all zeros.
                let per_m = if belt.t_scale > 0.0 { 1.0 / belt.t_scale } else { 0.0 };
                let env_m = belt.uplift.iter().map(|&u| (f64::from(u) * per_m) as f32).collect();
                // The ground the envelope stands on: `S0` with the stamps under the drawn zones taken off
                // (`belt::ground_under`, which says why).
                let under = cartalith_terrain::belt::ground_under(&oro, &belt.zone, gw, gh, world, inp.frame.cell_km);
                let normal = std::mem::take(&mut belt.normal);
                envelope = Some(CausalEnvelope {
                    raw0,
                    under: height.of(Some(&under)),
                    env_m,
                    lines: belt.lines.clone(),
                    top,
                    front,
                    arc: belt.arc.clone(),
                    normal,
                });
                belt
            } else {
                cartalith_terrain::belt::build_belt(inp)
            };
            let before = oro.clone();
            for (o, &b) in oro.iter_mut().zip(&belt.uplift) {
                if b.abs() > o.abs() {
                    *o = b;
                }
            }
            stamps = Some((before, belt.zone, belt.fold));
        }
        Some(oro)
    } else {
        None
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4j orogeny", "oro" => oro, "stamp_before" => stamps.as_ref().map(|s| &s.0), "zone" => stamps.as_ref().map(|s| &s.1), "fold" => stamps.as_ref().map(|s| &s.2), "causal_envelope" => envelope.is_some(), "arc_stamps" => arc_stamps);
    Orogeny { oro, stamps, envelope, arc_stamps }
}

/// **S4k, the height** (reference HTML lines 3361-3363, height then normalise): the land's first field, and the causal
/// belt's record where one was drawn. DERIVES from every field above; the height formula's ridged noise ADDS.
///
/// Reads the height formula, S4j's result (`envelope` by value: this is its last reader), and for the causal branch
/// `stress`, `base_raw` and `belt_frame`. Writes its result and, on the causal branch, the cover's depths (C-10). Three branches: a causal belt
/// ([`causal_height`]), BR-2's belt (`belt::keep_coast`), and no belt (`normalize_field`).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn height(
    p: &WorldParams,
    belt_frame: Option<PlanetFrame>,
    stress: &StressResult,
    base_raw: &[f32],
    height: &HeightFormula<'_>,
    oro: Option<&[f32]>,
    stamps: Option<&(Vec<f32>, Vec<u8>, Vec<f32>)>,
    envelope: Option<CausalEnvelope>,
    arc_stamps: usize,
    cover: &mut Option<cartalith_terrain::geology::cover::Cover>,
) -> (Vec<f32>, Option<BeltEnvelope>) {
    let raw_height = if envelope.is_some() { Vec::new() } else { height.of(oro) };
    // BR-2: the belt shapes the land and does not move the coast (`belt::keep_coast`): the same field without the
    // belt says which cells the sea-level solve (`apply_world_structure_sea_level`, the archetype's land share) will
    // put under the sea, and those keep the values they would have had.
    // CB-2 (`tect.belt_causal`): the envelope joins in metres after the normalisation (`belt::join_envelope`), not
    // through `compute_height`; the coast is held as `keep_coast` holds it.
    // CB-3 (owner Ruling KK item 2; study section 11.1, stage 3): the ground the envelope stands on is levelled first,
    // against `S0`'s sea level, on its own land with no belt protection ([`level_land`], Rulings IH, II, IL and KI,
    // fitted per map as Ruling KM O6 keeps it); then the envelope is added and nothing levels it afterwards
    // (`generate_terrain_inner` skips the old remap site when this branch ran, and solves the world's sea level as
    // before, after the volcanoes).
    // CB-3b (owner Ruling KP (b)): that ground is read at the stamped field's scale (`belt::ground_field`'s `top`), not
    // `S0`'s own, so the plains keep the metres they had with the old mountains before the levelling runs.
    let share = 1.0 - p.world_structure.continentality;
    let mut belt_env = None;
    let field = match (stamps, envelope) {
        (Some((_, zone, fold)), Some(envelope)) => {
            let (field, belt) = causal_height(p, belt_frame, stress, base_raw, zone, fold, share, envelope, arc_stamps, cover);
            belt_env = Some(belt);
            field
        }
        (Some((stamps, zone, _)), None) => cartalith_terrain::belt::keep_coast(&raw_height, &height.of(Some(stamps)), zone, share),
        (None, _) => normalize_field(&raw_height),
    };
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4k height", "field" => field, "causal_belt" => belt_env.is_some());
    (field, belt_env)
}

/// S4k's causal branch, stages 3 to 6 of the belt (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11): the ground levelled under
/// the envelope, the envelope joined, the folds and sheets, what CB-8's erosion will lift back, and the beds. DERIVES in
/// causal order (Ruling KK item 1).
///
/// Consumes `envelope`; reads the belt's `zone` and `fold`, `stress` and `base_raw` for the stage-6 rock. Returns the field
/// and the record S5 and S6 read ([`BeltEnvelope`]). Must level the ground once, before the join, and nothing after it.
#[allow(clippy::too_many_arguments)] // as `height`
fn causal_height(
    p: &WorldParams,
    belt_frame: Option<PlanetFrame>,
    stress: &StressResult,
    base_raw: &[f32],
    zone: &[u8],
    fold: &[f32],
    share: f64,
    envelope: CausalEnvelope,
    arc_stamps: usize,
    cover: &mut Option<cartalith_terrain::geology::cover::Cover>,
) -> (Vec<f32>, BeltEnvelope) {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    let CausalEnvelope { raw0, under, env_m, lines, top, front, arc, normal } = envelope;
    let (mut ground, sea) = cartalith_terrain::belt::ground_field(&raw0, &under, zone, share, top);
    // Ruling LA (an): the levelling finds Ruling II's basins on the ground with the envelope joined (the surface
    // the world will have), and keeps each one's depth on that surface: its floor goes its ground depth under
    // where the curve puts its overflow point's ground, so with the envelope joined again it is as deep as
    // before (`remap_land_heights_on`). Read on the ground alone, the levelling flattened the upland hollows
    // the belt rims (71077345 at 800 km, 2 048 cells: 701 lake cells against 3 823 unlevelled).
    let joined = cartalith_terrain::belt::join_envelope(&raw0, &under, &ground, &env_m, zone, &arc, share, p.peak_m);
    level_land(p, &mut ground, sea, None, cartalith_terrain::hypsometry::LandFit::Own { refit_free: false }, substrate_basin_ref(Some(&joined)), gw, gh, world);
    let s3 = cartalith_terrain::belt::join_envelope(&raw0, &under, &ground, &env_m, zone, &arc, share, p.peak_m);
    // CB-6 (study section 11.10, round 4; Rulings KS, KX and KZ): stage 5 over stage 3, in metres on the join's
    // own scale (`per_m` is `join_envelope`'s): stage 3's own basins filled, then with `tect.belt_folds` the
    // whalebacks and their synclines filled. `belt_frame` is `Some` wherever a belt was drawn (`stamps` is).
    let frame = belt_frame.expect("a causal belt is drawn only with a planet frame");
    let inputs = |folds: bool| cartalith_terrain::belt::structure::StructureInputs {
        gw,
        gh,
        world,
        frame,
        seed: p.tect.seed,
        field: &s3,
        c0: sea,
        per_m: (1.0 - sea) / p.peak_m.max(1.0),
        env_m: &env_m,
        zone,
        normal: &normal,
        boundary_type: &stress.boundary_type,
        folds,
        // Step 5b, the thrust sheets on wide bare flanks (study section 11.10; Ruling LA (e)): read only here,
        // under the causal switch, and by `build_structure` only with the folds on.
        sheets: p.tect.belt_sheets,
        // CB-7's rock types (study section 11.11): likewise, read by `build_structure` only with the folds on.
        rock: p.tect.belt_rock,
    };
    let mut structure = cartalith_terrain::belt::structure::build_structure(&inputs(p.tect.belt_folds));
    let field = std::mem::take(&mut structure.field);
    // CB-8 (study section 11.10, "CB-8's build specification, rock-free", row D5): what each cell's envelope and
    // stage 3's fill raised, which the erosion lifts back while the folds and the thrust sheets stand from the
    // start. Its `bare` is stage 5 with the folds left out (CB-6's own switch-off arm: stage 3 filled; the
    // sheets come only with the folds, so they are left out with them); with the folds off that is the field
    // itself. Only where the relief stage runs, the one place CB-8 does.
    let rise = if p.tect.orogen_relief {
        let bare = if p.tect.belt_folds { cartalith_terrain::belt::structure::build_structure(&inputs(false)).field } else { field.clone() };
        cartalith_terrain::belt::dissect::rise(&raw0, &under, &ground, zone, share, &bare)
    } else {
        Vec::new()
    };
    // CB-7 (study section 11.11, G-R3-G-R5, G-R11): stage 6 on stage 5, where the rock switch, the folds and the
    // relief stage (the only place CB-8 runs) are on.
    let beds = (p.tect.belt_rock && p.tect.belt_folds && p.tect.orogen_relief).then(|| {
        let land: Vec<bool> = s3.iter().map(|&v| f64::from(v) >= sea).collect();
        let mut beds = cartalith_terrain::geology::beds::BeltBeds::new(&cartalith_terrain::geology::beds::BedsInputs {
            gw,
            gh,
            world,
            frame,
            seed: p.tect.seed,
            zone,
            env_m: &env_m,
            land: &land,
            lens_share: &structure.lens_share,
            fill_m: &structure.fill_m,
            sheet_ground: &structure.sheet_ground,
            prism: &structure.prism,
        });
        // The stage-6 column off the intersect ground, before any volcano (CB-8 runs before volcanism), on stage
        // 5 at the sea the belt was joined at: what CB-8's rock read takes off the ground (G-R8).
        let row_lat: Vec<f64> = (0..gh).map(|y| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s)).collect();
        // C-10: how deep the ages wore the cover on this ground. S14 adds CB-8's cut to these depths, so the bed the erosion met
        // and the bed the map shows are one.
        if let Some(c) = cover.as_mut() {
            c.set_depth(&cartalith_terrain::geology::cover::Ground {
                field: &field,
                sea,
                m_per_unit: p.peak_m / (1.0 - sea).max(1e-6),
                zone: Some(zone),
                lift_m: &env_m,
            });
        }
        let col = cartalith_terrain::geology::build_geology(&cartalith_terrain::geology::GeologyInputs {
            gw,
            gh,
            world,
            seed: p.tect.seed,
            field: &field,
            sea_level: sea,
            peak_m: p.peak_m,
            crust: base_raw,
            boundary_mask: &stress.boundary_mask,
            boundary_type: &stress.boundary_type,
            volcanic_field: &vec![0.0; gw * gh],
            volcano: None,
            row_lat_deg: &row_lat,
            blur_r: p.tect.blur_r,
            belt: Some(cartalith_terrain::geology::BeltRock {
                zone,
                frame,
                fold,
                cb7: Some(cartalith_terrain::geology::Cb7Rock { beds: &beds, cut_m: &[] }),
            }),
            cover: cover.as_ref().map(|cover| cartalith_terrain::geology::CoverRock { cover, cell_km: frame.cell_km, cut_m: &[] }),
        });
        beds.set_stage6(&col, &field, p.peak_m / (1.0 - sea).max(1e-6));
        beds
    });
    (field, BeltEnvelope { env_m, lines, raw0, under, ground, sea, front, arc, arc_stamps, structure, rise, beds })
}
