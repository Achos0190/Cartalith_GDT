//! Stage S4, the tectonic substrate, in its stages S4a to S4k: from the plates to the land's first height. `tectonic_substrate`
//! drives them, for generation and for the New World preview alike, so none may record progress or a GPU backend (that
//! function's doc says why). See the parent module for the rules these functions keep.

use crate::WorldParams;
use crate::plate_base_blur_r;
use cartalith_terrain::planet_window::PlanetFrame;
use cartalith_terrain::{assign_plates, build_plates, compute_warp, Plate, WorldStructure};
use cartalith_terrain::{build_age_field, compute_flexure, compute_heterogeneity, gauss_blur, StressResult};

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
/// frame on the planet. ADDS: a root input; draws the plate stream (or the window's), which no other stage may draw.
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
    // below. Off (the switch, a world map, a Classic world) nothing here moves.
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
    // blur below (`planet_window::window_crust`; the BR-1 coast fix, 2026-12-13).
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
    let age_field = build_age_field(gw, gh, &stress.boundary_mask);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4h age", "age_field" => age_field);
    age_field
}

/// **S4i, the crust's heterogeneity** (`computeHeterogeneity`). DERIVES from the age; ADDS warped noise.
pub(crate) fn heterogeneity(p: &WorldParams, age_field: &[f32], warp_x: Option<&[f32]>, warp_y: Option<&[f32]>) -> Vec<f32> {
    let (gw, gh, world) = (p.gw, p.gh, p.world);
    // Heterogeneity is CPU on both paths (Ruling EZ item 3,
    // [`GPU_PATH_KERNELS`]): its GPU kernel's f32 noise differed between the
    // devices measured (PC `29a576a9`, 6T `3e7f9860`).
    let heterogeneity_field = compute_heterogeneity(gw, gh, p.tect.seed, p.map_width_km, world, age_field, warp_x, warp_y);
    cartalith_terrain::stage_trace!("tectonic_substrate", "S4i heterogeneity", "heterogeneity_field" => heterogeneity_field);
    heterogeneity_field
}
