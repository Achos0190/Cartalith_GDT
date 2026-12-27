//! GPU compute, grown from the original pilot (`GPU_COMPUTE_PILOT_SCOPE.md`,
//! repo root), which proved whether a standalone `wgpu` compute path was
//! viable on this project's actual hardware, scoped to exactly one kernel:
//! `cartalith_noise::vnoise`. Since `GPU_LAYER_INTEGRATION_SCOPE.md` this
//! crate carries seventeen shaders (`shaders/`, counted 2026-09-26: warp,
//! JFA plate assignment, stress, heterogeneity, gauss blur, thermal erosion,
//! resistance, flow, weather, height, biome, carrying capacity, resource
//! potentials, settlement suitability, noise, plus the two `vnoise` pilot
//! shaders), and
//! `use_gpu` is on by default at boot, so the GPU path is what the shipped
//! app actually runs, not merely an experiment CPU could always outvote.
//!
//! No `gdext`/Godot dependency (`ARCHITECTURE.md`'s rule: only
//! `cartalith-godot` touches Godot). CPU stays the reference implementation
//! for every kernel here (`HARDWARE_ACCELERATION.md` §8) — golden-parity
//! tests still gate each GPU path behind [`self_test`] and a documented
//! tolerance (`PARITY_TESTING.md`) — but at the app's own defaults the GPU
//! result is what the user sees.

use cartalith_jsmath::{js_exp, js_log2};
use std::time::Instant;

use bytemuck::{Pod, Zeroable};
// Only the tests still call `create_buffer_init` directly; every dispatch goes
// through the pool (`pool.rs`), which carries its own import.
#[cfg(test)]
use wgpu::util::DeviceExt;

/// Multi-GPU enumeration, selection, VRAM budgeting and split-tiles
/// dispatch (`GUI_GAP_REGISTER.md` PR-01/PR-02/PR-04/PR-05). Re-exported
/// flat, like everything else this crate offers.
mod multi;

/// Phase 2 per-cell affordance fields (biome, carrying capacity, resource
/// potentials, settlement suitability) -- `OUTSTANDING_WORK.md` §2.6.
mod affordance;
pub use affordance::*;

/// `HARDWARE_ACCELERATION.md` §4's `ComputeTier` classifier.
mod tier;
pub use tier::*;

/// The VRAM buffer pool every dispatch draws from (`HARDWARE_ACCELERATION.md`
/// §14, Ruling AZ). Its module doc carries the retention policy and the list
/// of buffers that must be cleared on reuse, and why each one.
mod pool;
use pool::Kind;
pub use pool::{BufferPool, BufferPoolStats, pool_retention_cap_bytes};

/// Shared by this crate's unit tests and by `tests/multi_gpu.rs`, which pulls
/// the same file in with `#[path]`. Test-only, so it never reaches the crate's
/// public surface.
#[cfg(test)]
mod timing_harness;
pub use multi::*;

const SHADER_SRC: &str = include_str!("../shaders/vnoise.wgsl");
/// Secondary experiment: same kernel, `f64` shader arithmetic, gated behind
/// `wgpu::Features::SHADER_F64` (Vulkan-only, native-only, confirmed present
/// on this session's real adapter).
///
/// **Its one remaining consumer is a test**, and deliberately so:
/// `f64_wgsl_is_not_implemented_by_naga_even_though_the_gpu_feature_exists`
/// hands this source straight to `create_shader_module` under a validation
/// error scope, to record that naga (wgpu 30's WGSL front end) implements no
/// `enable f64;` directive at all — the adapter reports the feature and the
/// shading language has no syntax to reach it. That is the finding the pilot
/// produced, so the source stays.
///
/// The `pub fn init_gpu_f64()` that used to wrap it was **deleted 2026-09-06**
/// (`LARGE_ITEM_RULINGS.md` ruling 22, and `UNWIRED_FUNCTIONS.md` question 8
/// which it answers). It had zero callers anywhere in the workspace, and the
/// test above is why it could not acquire one: under wgpu 30's WGSL front end
/// every call fails at shader compilation whatever the adapter reports, and it
/// is the front end and not the hardware that has to move for that to change.
///
/// `#[cfg(test)]` rather than `#[allow(dead_code)]`, because "test-only" is
/// what it now is and the attribute should say so — losing the wrapper made
/// this const dead in a `cargo build`, and silencing that with an `allow`
/// would leave the next reader believing the shipping crate still compiles
/// this shader.
#[cfg(test)]
const SHADER_SRC_F64: &str = include_str!("../shaders/vnoise_f64.wgsl"); // see the doc comment above
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 1: the GPU-safe noise
/// primitive (PCG3D-based `gpu_hash`/`gpu_vnoise`), NOT a port of the pilot's
/// `vnoise.wgsl` above -- see that file's own header comment and
/// `cartalith_noise::gpu_vnoise`'s doc comment for why a redesign was
/// needed instead of a fix.
const SHADER_SRC_GPU_NOISE: &str = include_str!("../shaders/gpu_noise.wgsl");
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: domain warp and crustal
/// heterogeneity, built on `gpu_hash`/`gpu_vnoise` above (via a WGSL
/// `gpu_fbm` combinator duplicated into each shader file -- no cross-file
/// WGSL module include here, see each shader's own header comment).
const SHADER_SRC_GPU_WARP: &str = include_str!("../shaders/gpu_warp.wgsl");
const SHADER_SRC_GPU_HETEROGENEITY: &str = include_str!("../shaders/gpu_heterogeneity.wgsl");
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3: the height formula
/// itself, treating `stress`/`flex`/`hetero`/`age`/`base_field`/`oro` as
/// opaque input buffers (see that document's own "deliberately scoped
/// narrow" note -- plate assignment/stress/flexure/orogeny's own GPU
/// portability is explicitly out of scope here).
const SHADER_SRC_GPU_HEIGHT: &str = include_str!("../shaders/gpu_height.wgsl");
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: separable box blur
/// (`gauss_blur`'s GPU-native direct-sum twin, two entry points --
/// `box_h_main`/`box_v_main`, see that shader's own header for why a
/// direct sum rather than a running-sum port) and `compute_resistance`
/// (trivial, no noise). Neither touches noise, so -- unlike milestones
/// 1-3 -- these may reach genuine three-way JS/CPU/GPU verification, not
/// just an internally-consistent GPU-vs-CPU-twin pair; see the tests
/// below for which this pair actually achieved.
const SHADER_SRC_GPU_GAUSS_BLUR: &str = include_str!("../shaders/gpu_gauss_blur.wgsl");
const SHADER_SRC_GPU_RESISTANCE: &str = include_str!("../shaders/gpu_resistance.wgsl");
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 5: plate assignment via a
/// standard double-buffered Jump Flooding Algorithm -- NOT a port of
/// `cartalith_terrain::assign_plates`'s in-place-mutation variant (see the
/// shader's own header comment for why those are different algorithms, not
/// different implementations of the same one). Verified against
/// brute-force exact-nearest ground truth, not the CPU function directly.
const SHADER_SRC_GPU_JFA_PLATES: &str = include_str!("../shaders/gpu_jfa_plates.wgsl");
const SHADER_SRC_GPU_WEATHER: &str = include_str!("../shaders/gpu_weather.wgsl");
/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 9: D8 flow accumulation,
/// the first genuinely *sequential* CPU algorithm in this pipeline to get
/// a parallel redesign rather than a port. `cartalith_hydrology::
/// compute_flow` sorts all `n` cells by descending height and walks that
/// order; this kernel replaces both the sort and the walk with (1) a
/// per-cell flow-direction pass and (2) `ceil(log2(n))` pointer-doubling
/// rounds over the resulting receiver forest. See the shader's own header
/// for the literature this follows and [`dispatch_gpu_flow`] for the
/// fixed-point accumulation choice that keeps it deterministic.
const SHADER_SRC_GPU_FLOW: &str = include_str!("../shaders/gpu_flow.wgsl");
/// `cartalith_erosion::erode_thermal`'s pass, as a gather (`OUTSTANDING_WORK.md`
/// §2.6). The shader header says why the CPU scatter becomes a gather and what
/// that costs in precision; [`thermal_grid_gpu_with`] is the entry point.
const SHADER_SRC_GPU_THERMAL: &str = include_str!("../shaders/gpu_thermal.wgsl");
/// `cartalith_terrain::compute_stress`'s boundary loop, as a gather over a
/// per-plate-pair table (`OUTSTANDING_WORK.md` §2.6). The shader header says
/// why; [`stress_gather_grid_gpu_with`] is the entry point.
const SHADER_SRC_GPU_STRESS: &str = include_str!("../shaders/gpu_stress.wgsl");

/// Tolerance for the GPU-safe noise kernel vs. its CPU counterpart
/// (`cartalith_noise::gpu_vnoise`). Unlike [`F32_TOLERANCE`] above (which
/// exists to honestly report a *known, expected* divergence), this pair has
/// no cross-precision-regime gap by construction -- both sides are pure
/// `u32` wrapping arithmetic until the final `u32 -> f32` conversion, which
/// is a fully-specified IEEE-754 round-to-nearest operation on both
/// platforms. This tolerance exists only for whatever residual float
/// scheduling differences (e.g. FMA contraction) the bilinear-blend step's
/// multiply-adds might pick up between CPU codegen and the GPU shader
/// compiler -- set from what was actually measured, not assumed, per this
/// project's tolerance discipline (`PARITY_TESTING.md`).
pub const GPU_SAFE_NOISE_TOLERANCE: f64 = 1e-5;

/// Tolerance for `gpu_compute_warp`'s GPU-vs-CPU pair specifically
/// (`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2) -- looser than
/// [`GPU_SAFE_NOISE_TOLERANCE`] for a real, measured, structural reason:
/// `compute_warp` chains TWO nested `gpu_fbm` evaluations per axis (`qx`/
/// `qy` first, then `wx`/`wy` sampled at `xf + 4*qx, yf + 4*qy`), unlike
/// `gpu_heterogeneity`'s single evaluation (which matches within
/// [`GPU_SAFE_NOISE_TOLERANCE`] exactly, confirming the base `gpu_fbm`
/// combinator itself is not the source). Sub-epsilon residual float-
/// scheduling differences (FMA contraction, etc. -- the same category
/// [`GPU_SAFE_NOISE_TOLERANCE`]'s own doc comment already names) in the
/// first evaluation become a coordinate perturbation feeding the second,
/// full 6-octave evaluation, which can amplify it. Measured directly, not
/// assumed: at 512x512, max observed absolute difference was
/// `1.18e-4` — this tolerance is set above that measured value with a
/// small margin, not widened further to make a differently-sized failure
/// disappear (`PARITY_TESTING.md`'s rule, applied here to a GPU/GPU pair
/// instead of a JS/Rust one).
pub const WARP_TOLERANCE: f64 = 2e-4;

/// Tolerance for `gpu_compute_height`'s GPU-vs-CPU pair
/// (`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3). `compute_height` has
/// only ONE `gpu_fbm`/`gpu_ridged` evaluation per cell (unlike `compute_
/// warp`'s two nested ones) -- the same single-evaluation shape as
/// [`gpu_heterogeneity`], not the compounding shape that earned
/// [`WARP_TOLERANCE`] its looser value. Measured directly at 512x512
/// (both `ridged=false` and `ridged=true`): max observed absolute
/// difference was `1.19e-7` -- essentially `f32`'s own machine epsilon,
/// i.e. bit-exact modulo final rounding. Set at [`GPU_SAFE_NOISE_TOLERANCE`]
/// (the tightest tolerance this crate uses, already proven sufficient for
/// the base noise primitive) rather than reusing [`WARP_TOLERANCE`] just
/// because it was the most recently added constant -- borrowing a looser
/// tolerance than what's actually measured would hide, not honestly
/// report, this kernel's real precision.
pub const HEIGHT_TOLERANCE: f64 = GPU_SAFE_NOISE_TOLERANCE;

/// Tolerance for `gpu_gauss_blur`'s GPU-vs-CPU comparison
/// (`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4) -- and, remarkably,
/// against the REAL, untouched, JS-matching `cartalith_terrain::gauss_blur`
/// directly, not a GPU-specific twin (`gpu_gauss_blur_matches_real_cpu_
/// gauss_blur`, a genuine `cartalith-terrain` dev-dependency comparison).
/// The theoretical concern going in was real -- the CPU side accumulates
/// its sliding-window sum in `f64` (only rounding to `f32` on write),
/// while WGSL has no `f64` at all, so this kernel's direct-sum is `f32`-
/// throughout -- but measured directly at 512x512 across three radius/
/// wrap configurations (including a 48-cell-radius window, `2*48+1=97`
/// summed values), the worst observed divergence was `7.15e-7`,
/// essentially `f32` machine epsilon: a bounded linear sum over a modest
/// window turns out not to compound the way milestones 1-3's chaotic,
/// coordinate-perturbing noise evaluations did. Set just above that
/// measured value, not the far looser bound this doc comment originally
/// guessed before running the actual test.
pub const BLUR_TOLERANCE: f64 = 2e-6;

/// Tolerance for `gpu_compute_resistance`'s GPU-vs-CPU comparison --
/// also against the REAL `cartalith_terrain::compute_resistance` directly
/// (`gpu_compute_resistance_matches_real_cpu_compute_resistance`).
/// `compute_resistance` has no noise, no transcendental functions, and no
/// accumulation of any kind -- a single multiply-add-min per cell.
/// Measured at 512x512: worst observed divergence `5.96e-8`, essentially
/// `f32` machine epsilon -- genuine three-way JS/CPU/GPU parity. Set with
/// a comfortable margin (~8x) over that measured value, matching this
/// crate's own convention for a stable, FMA-contraction-scale residual
/// ([`GPU_SAFE_NOISE_TOLERANCE`]'s own doc comment names the same source)
/// rather than the thin ~1.7x margin a first pass gave this constant.
pub const RESISTANCE_TOLERANCE: f64 = 5e-7;

/// **Relative** tolerance for GPU flow accumulation against the real
/// `cartalith_hydrology::compute_flow` -- the only tolerance in this crate
/// that is relative rather than absolute, and the only one comparing two
/// genuinely *different algorithms* rather than two implementations of the
/// same one (see `gpu_flow.wgsl`'s header). Accumulations here span six
/// orders of magnitude within a single grid (1.0 at a ridge crest, ~4.2e6
/// at a 2048x2048 outlet), so an absolute bound would be meaningless at one
/// end or vacuous at the other; the comparison is `|gpu-cpu| / max(cpu,1)`.
///
/// Two error sources, and they have opposite shapes -- which is why this
/// constant is defined against a *threshold* rather than against every
/// cell. The CPU carries a long chain of per-write `f32` roundings
/// (`acc[best] = (acc[best] as f64 + acc[i] as f64) as f32`, thousands deep
/// at a major outlet), so its error grows with accumulation. The GPU rounds
/// each seed once into fixed point and is exact from then on (integer
/// addition), so its absolute error is bounded by half a quantization step
/// per contributing cell -- which makes its *relative* error worst at tiny
/// accumulations built from many small seeds, and shrink as accumulation
/// grows.
///
/// Measured on real generated worlds
/// (`examples/flow_downstream_settlements`): the worst relative error in the
/// whole grid lands on cells accumulating ~1.2 units (2.3e-4 at 512x512,
/// 2.6e-3 at 1024x1024), while at and above the channel-initiation
/// threshold `river_flow_thresh` -- the only regime any downstream consumer
/// actually distinguishes -- it is 1.3e-4 and 3.3e-4 respectively. This
/// constant bounds that second, load-bearing regime;
/// [`FLOW_ANY_CELL_TOLERANCE`] is the loose guard over everything else.
pub const FLOW_TOLERANCE: f64 = 1e-3;

/// Guard on the sub-threshold cells [`FLOW_TOLERANCE`] deliberately
/// excludes -- accumulations of a few units, where a handful of
/// individually-rounded seeds is the entire value, so quantization is the
/// entire error. Not a hydrologically meaningful regime (nothing in this
/// pipeline distinguishes an accumulation of 1.27 from one of 1.28), but
/// bounded rather than unchecked, so a wrong fixed-point scale or a lost
/// doubling round still fails a test.
pub const FLOW_ANY_CELL_TOLERANCE: f64 = 5e-3;

/// Absolute tolerance for the f32 GPU kernel vs. the f64 CPU reference.
///
/// Deliberately loose, and deliberately *not* tightened to make a failing
/// comparison pass: `cartalith_noise::hash`'s own doc comment notes its
/// middle product reaches ~2^61, past `f64`'s own exact-integer range
/// (2^53). `f32`'s 24-bit mantissa loses far more of that magnitude than
/// `f64` does, and WGSL's `f32`->`u32` conversion for out-of-range floats
/// is implementation-defined/saturating, not the wrap-on-truncate Rust's
/// `(x as i64) as u32` guarantees. Both effects compound at every single
/// `hash` call (not just an edge case -- the ~2^61 regime is the norm, see
/// the shader's own comment). This tolerance is set to the value that
/// makes the *actual measured* pass/fail honest, not to paper over it --
/// see `f32_hash_diverges_from_cpu_reference` and `CHANGELOG.md` for what
/// was actually observed.
pub const F32_TOLERANCE: f64 = 1e-4;

/// Matches `vnoise.wgsl`/`gpu_noise.wgsl`'s uniform `Params` field-for-field
/// -- the pilot kernel and [`SHADER_SRC_GPU_NOISE`] share this one layout,
/// which is why [`dispatch_gpu`] works against either context unmodified.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Params {
    seed: i32,
    width: u32,
    height: u32,
    scale: f32,
}

/// Matches `gpu_warp.wgsl`'s `WarpParams` field-for-field, including the
/// explicit padding -- WGSL uniform-address-space structs are commonly
/// required to round to 16-byte multiples by real backends even where the
/// spec's minimum requirement is looser; padding explicitly here avoids
/// relying on that being true only in the strict-minimum case.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct WarpParams {
    seed: i32,
    width: u32,
    height: u32,
    wf: f32,
    amp: f32,
    /// Multi-GPU split-tiles: world row of this band's first row. `0` for
    /// every single-device caller, which is bit-identical to the
    /// pre-split kernel -- see the shader's own comment.
    y_offset: u32,
    /// Rows this dispatch actually writes (`height` for the whole grid).
    band_rows: u32,
    /// World-wrap flag (`OUTSTANDING_WORK.md` §2.6): reuses the slot that
    /// used to be `_pad2` -- same offset, same 32-byte total size, so no
    /// layout change was needed to add it. `0`/`1`, matching the shader's
    /// own `params.world != 0u` check. Warp's periodic branch uses a fixed
    /// p_x=3 (matching `compute_warp`'s own hardcoded local), so unlike
    /// heterogeneity below, no separate `p_x` field is needed here.
    world: u32,
}

/// Matches `gpu_heterogeneity.wgsl`'s `HeteroParams` field-for-field.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct HeteroParams {
    seed: i32,
    width: u32,
    height: u32,
    scale: f32,
    /// World-wrap flag (`OUTSTANDING_WORK.md` §2.6), `0`/`1`.
    world: u32,
    /// `compute_heterogeneity`'s own `oct = round(hf).max(2)`, passed
    /// through as `pfbm`'s period argument -- caller-supplied, since it
    /// depends on grid width and `map_width_km`, unlike warp's fixed 3.
    /// Ignored by the shader when `world` is 0.
    p_x: i32,
    _pad0: u32,
    _pad1: u32,
}

/// Matches `gpu_height.wgsl`'s `HeightParams` field-for-field. 12 `f32`-
/// sized fields = 48 bytes = 3x16, already a multiple of the common
/// uniform-buffer alignment real backends round up to (see `WarpParams`'
/// own comment on why this matters) -- no explicit padding field needed
/// beyond `_pad0`, which exists only to keep the field count even/clean.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct HeightGpuParams {
    seed: i32,
    width: u32,
    height: u32,
    nf: f32,
    a: f32,
    b: f32,
    age_inf: f32,
    fwt: f32,
    hwt: f32,
    ridged: u32,
    has_oro: u32,
    _pad0: f32,
}

/// Matches `gpu_gauss_blur.wgsl`'s `BlurParams` field-for-field -- 32
/// bytes, padded to a multiple of 16 for the uniform buffer.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct BlurParams {
    width: u32,
    height: u32,
    radius: i32,
    wrap: u32,
    /// The box normaliser `1 / (2 * radius + 1)`, computed here in f32
    /// ([`blur_norm`]) rather than in the shader, so no device's division
    /// precision reaches the result (Ruling EZ item 3).
    norm: f32,
    _pad: [u32; 3],
}

/// The box blur's normaliser for box radius `pr`, `1 / (2 pr + 1)` in f32,
/// correctly rounded (CPU IEEE division). Shared by the GPU kernel's
/// uniform and the CPU mirror [`gpu_gauss_blur_grid_cpu`], so the two cannot
/// disagree about it. Must never be computed on the GPU: WGSL allows its f32
/// division 2.5 ULP, and the Adreno 630 and the RX 7800 XT gave different
/// flexure blurs from that division (`PERFORMANCE_BENCHMARKS.md` §12.8).
fn blur_norm(pr: i32) -> f32 {
    1.0 / (2.0 * pr as f32 + 1.0)
}

/// Matches `gpu_thermal.wgsl`'s `ThermalParams` field-for-field -- 16 bytes.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct ThermalParams {
    width: u32,
    height: u32,
    talus: f32,
    _pad: u32,
}

/// Matches `gpu_stress.wgsl`'s `StressParams` field-for-field -- 16 bytes.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct StressParams {
    width: u32,
    height: u32,
    world: u32,
    n_plates: u32,
}

/// Matches `gpu_stress.wgsl`'s `Pair` -- five 4-byte members, stride 20.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct StressPair {
    c: f32,
    s: f32,
    mag: f32,
    mag_below: u32,
    bt: u32,
}

/// Matches `gpu_flow.wgsl`'s `FlowParams` field-for-field -- 4 x u32 = 16
/// bytes, already a multiple of the common uniform-buffer alignment (see
/// [`WarpParams`]' own comment on why that matters).
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct FlowGpuParams {
    width: u32,
    height: u32,
    world: u32,
    _pad0: u32,
}

/// Matches `gpu_weather.wgsl`'s `WeatherParams` field-for-field, including
/// the trailing `_pad` (12 fields, already a multiple of 4 x 4 bytes = 48
/// bytes -- no extra padding needed beyond the one explicit `f32` field).
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct WeatherParams {
    ww: u32,
    wh: u32,
    wrap_x: u32,
    bulk_evap: u32,
    sea: f32,
    ocean_hum: f32,
    evap_c: f32,
    ocean_c: f32,
    rain_k: f32,
    dry: f32,
    step: f32,
    _pad: f32,
}

/// Matches `gpu_resistance.wgsl`'s `ResistanceParams` field-for-field,
/// including its explicit padding to a 16-byte multiple.
#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct ResistanceParams {
    width: u32,
    height: u32,
    _pad0: u32,
    _pad1: u32,
}

/// Matches `gpu_jfa_plates.wgsl`'s `JfaParams` field-for-field -- 16 bytes,
/// re-uploaded once per jump-flood round with a new `step`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct JfaParams {
    width: u32,
    height: u32,
    step: i32,
    /// World-wrap flag, `0`/`1`: reuses the slot that was `_pad0`, so the
    /// uniform stays 16 bytes. See `gpu_jfa_plates.wgsl`'s header.
    world: u32,
}

/// Which path actually produced a [`vnoise_grid`] result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputePath {
    Gpu,
    Cpu,
}

/// Why a GPU context could not be created. Every caller in this workspace
/// treats either variant the same way: fall back to the CPU pipeline
/// (`HARDWARE_ACCELERATION.md` §27) -- this exists for logging/diagnosis,
/// not for branching behaviour.
#[derive(Debug)]
pub enum GpuInitError {
    /// No adapter matched the request -- see [`multi::pick_primary_adapter_for`]
    /// for the auto-pick rules that decide this, including the
    /// never-a-software-fallback guarantee.
    NoAdapter,
    /// An adapter was found but `request_device` itself failed (a feature or
    /// limit the adapter advertised but could not actually grant).
    RequestDevice(wgpu::RequestDeviceError),
}

impl std::fmt::Display for GpuInitError {
    /// Human-readable form for logs; not used for control flow anywhere.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GpuInitError::NoAdapter => write!(f, "no suitable wgpu adapter found"),
            GpuInitError::RequestDevice(e) => write!(f, "wgpu device request failed: {e}"),
        }
    }
}
impl std::error::Error for GpuInitError {}

/// A live GPU context: adapter/device/queue plus the one compute pipeline
/// this pilot needs. Created once, reused across dispatches -- not
/// allocate/destroy-per-call (`HARDWARE_ACCELERATION.md` §14, scoped down
/// here to "one persistent pipeline" since this pilot has only one kernel).
/// §14's *buffer* half is the device's [`BufferPool`] (`pool.rs`), which every
/// context built on a device shares.
pub struct GpuContext {
    pub adapter_name: String,
    pub adapter_vendor: u32,
    pub adapter_backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback: a `wgpu` device that
    /// loses a `map_async` is *gone*, not merely out of room at that size --
    /// measured, the very next `create_buffer_init` on it panics with
    /// "Buffer ... is invalid". Shared (`Arc`) with every context built from
    /// the same device, so one stage's failure closes the GPU path for all of
    /// them. See [`read_back`].
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    /// This device's buffer pool (`pool.rs`), shared by `Arc` with the device
    /// and every context built on it.
    pool: std::sync::Arc<BufferPool>,
}

/// `HARDWARE_ACCELERATION.md` §3/5/31: enumerate hardware at runtime,
/// prefer a high-performance real adapter, never a software fallback.
/// §10: request conservative limits, not `Limits::unlimited()` -- this
/// pilot's own kernel needs exactly one uniform buffer, one storage
/// buffer, and a 8x8x1 workgroup, so `Limits::downlevel_defaults()`
/// (the most restrictive portable baseline wgpu ships) is requested and
/// only raised if adapter capability genuinely requires it.
pub fn init_gpu() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC, wgpu::Features::empty(), "vnoise (f32)", &ONE_STORAGE_OUT_LAYOUT)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 1: the GPU-safe noise
/// primitive's device/pipeline. Same setup discipline as [`init_gpu`]
/// (conservative limits, no fallback adapter) -- reuses [`Params`]'s exact
/// bind-group layout (uniform Params + one storage `f32` buffer), so
/// [`dispatch_gpu`] works unmodified against this context too.
pub fn init_gpu_safe_noise() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC_GPU_NOISE, wgpu::Features::empty(), "gpu_noise (f32, PCG3D)", &ONE_STORAGE_OUT_LAYOUT)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: domain warp needs two
/// storage outputs (warp_x, warp_y) computed together in one dispatch
/// (matching `compute_warp`'s own shape -- `qx`/`qy` are shared between
/// the `wx`/`wy` paths, so splitting into two dispatches would recompute
/// them twice for no benefit).
pub fn init_gpu_warp() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC_GPU_WARP, wgpu::Features::empty(), "gpu_warp (f32, PCG3D fbm)", &TWO_STORAGE_OUT_LAYOUT)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: crustal heterogeneity
/// reads three inputs (age, required; warp_x/warp_y, zero-filled when the
/// caller has no warp field -- see the shader's own header comment) and
/// writes one output (the pre-normalize heterogeneity value; the
/// max-reduce normalize pass runs on CPU after readback).
pub fn init_gpu_heterogeneity() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(
        SHADER_SRC_GPU_HETEROGENEITY,
        wgpu::Features::empty(),
        "gpu_heterogeneity (f32, PCG3D fbm)",
        &HETEROGENEITY_LAYOUT,
    )
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3: the height formula reads
/// 8 input fields (base, stress, flex, hetero, age, warp_x, warp_y, oro)
/// and writes 1 output -- more storage buffers than any prior kernel in
/// this crate needed, past `Limits::downlevel_defaults()`'s conservative
/// baseline (see [`init_gpu_with`]'s own limit-derivation for how this is
/// requested without hand-picking a number).
pub fn init_gpu_height() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC_GPU_HEIGHT, wgpu::Features::empty(), "gpu_height (f32, PCG3D fbm/ridged)", &HEIGHT_LAYOUT)
}

// Bindings 0.. are fixed by convention across every layout in this file:
// binding 0 is always the uniform Params struct, and storage bindings follow
// in the order the shader itself declares them.
/// [`init_gpu`]/[`init_gpu_safe_noise`]'s layout: one uniform, one storage out.
const ONE_STORAGE_OUT_LAYOUT: [wgpu::BindGroupLayoutEntry; 2] =
    [uniform_entry(0), storage_entry(1, false)];
/// [`init_gpu_warp`]'s layout: one uniform, two storage outs (warp_x, warp_y).
const TWO_STORAGE_OUT_LAYOUT: [wgpu::BindGroupLayoutEntry; 3] =
    [uniform_entry(0), storage_entry(1, false), storage_entry(2, false)];
const HETEROGENEITY_LAYOUT: [wgpu::BindGroupLayoutEntry; 5] = [
    uniform_entry(0),
    storage_entry(1, true),
    storage_entry(2, true),
    storage_entry(3, true),
    storage_entry(4, false),
];
const HEIGHT_LAYOUT: [wgpu::BindGroupLayoutEntry; 10] = [
    uniform_entry(0),
    storage_entry(1, true), // base
    storage_entry(2, true), // stress
    storage_entry(3, true), // flex
    storage_entry(4, true), // hetero
    storage_entry(5, true), // age
    storage_entry(6, true), // warp_x
    storage_entry(7, true), // warp_y
    storage_entry(8, true), // oro
    storage_entry(9, false), // out
];
const RESISTANCE_LAYOUT: [wgpu::BindGroupLayoutEntry; 5] = [
    uniform_entry(0),
    storage_entry(1, true), // plate_id
    storage_entry(2, true), // age
    storage_entry(3, true), // crustal_per_plate
    storage_entry(4, false), // out
];
/// Shared by both `box_h_main` and `box_v_main` -- same buffer signature
/// (params, one input, one output), only the shader entry point differs.
const BLUR_LAYOUT: [wgpu::BindGroupLayoutEntry; 3] =
    [uniform_entry(0), storage_entry(1, true), storage_entry(2, false)];
/// `gpu_jfa_plates.wgsl`'s `main` -- one pipeline, dispatched once per
/// JFA step with alternating in/out bind groups (double-buffered), same
/// "single pipeline, many bind groups" shape [`init_gpu_resistance`] uses,
/// not [`GpuBlurContext`]'s two-pipeline shape (JFA has only one shader
/// entry point, unlike blur's `box_h`/`box_v` pair).
const JFA_LAYOUT: [wgpu::BindGroupLayoutEntry; 9] = [
    uniform_entry(0),
    storage_entry(1, true),  // nearest_in
    storage_entry(2, true),  // best_d2_in
    storage_entry(3, false), // nearest_out
    storage_entry(4, false), // best_d2_out
    storage_entry(5, true),  // plate_x
    storage_entry(6, true),  // plate_y
    storage_entry(7, true),  // warp_x
    storage_entry(8, true),  // warp_y
];

/// `gpu_weather.wgsl`'s three entry points (`evap_main`/`advect_main`/
/// `deposit_main`) -- one shared bind group layout across all three,
/// [`GpuBlurContext`]'s "one shader module, many pipelines" shape
/// generalized from two pipelines to three. `w`/`w2`/`rain` are
/// `read_write` even though a given pass only ever touches a subset (e.g.
/// `advect_main` only writes `w2`) -- the layout is fixed once and shared
/// by every pipeline built from it, so it has to satisfy the neediest pass.
/// `gpu_flow.wgsl`'s three entry points (`dir_main`/`scatter_main`/
/// `merge_main`) -- same "one shader module, one layout, several
/// pipelines" shape as [`WEATHER_LAYOUT`]. `acc`/`delta` are declared
/// `atomic<u32>` on the shader side; a bind group layout has no way to
/// express that (an atomic storage array is just a storage buffer as far
/// as the layout is concerned), so they appear here as ordinary
/// `read_write` storage entries.
const FLOW_LAYOUT: [wgpu::BindGroupLayoutEntry; 7] = [
    uniform_entry(0),
    storage_entry(1, true),  // field (heights, read-only throughout)
    storage_entry(2, false), // recv (steepest-descent receiver, written once by dir_main)
    storage_entry(3, false), // ptr (the doubling pointer)
    storage_entry(4, false), // ptr_next (next round's pointer, written by scatter_main)
    storage_entry(5, false), // acc (atomic<u32> fixed-point accumulation)
    storage_entry(6, false), // delta (atomic<u32> per-round deliveries)
];

const WEATHER_LAYOUT: [wgpu::BindGroupLayoutEntry; 9] = [
    uniform_entry(0),
    storage_entry(1, true),  // eh (static elevation, coarse grid)
    storage_entry(2, true),  // tc (static temperature, coarse grid)
    storage_entry(3, true),  // sst_evap (static)
    storage_entry(4, true),  // wx (static wind, frozen for the whole call)
    storage_entry(5, true),  // wy
    storage_entry(6, false), // w (evap: read_write in place; advect: read; deposit: write)
    storage_entry(7, false), // w2 (advect: write; deposit: read)
    storage_entry(8, false), // rain (deposit: read_write accumulate)
];

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: `compute_resistance`,
/// trivial per-cell formula, single pipeline -- reuses [`init_gpu_with`]
/// unchanged, same as every kernel before this one that only needed one
/// shader entry point.
pub fn init_gpu_resistance() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC_GPU_RESISTANCE, wgpu::Features::empty(), "gpu_resistance (f32)", &RESISTANCE_LAYOUT)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 5: plate assignment (JFA).
/// One pipeline, `log2(max(width,height))`-ish dispatches per call
/// (see [`dispatch_gpu_assign_plates`]), all issued within one encoder --
/// same "many passes, one submit" shape [`dispatch_gpu_gauss_blur`]
/// already established.
pub fn init_gpu_jfa_plates() -> Result<GpuContext, GpuInitError> {
    init_gpu_with(SHADER_SRC_GPU_JFA_PLATES, wgpu::Features::empty(), "gpu_jfa_plates (f32, double-buffered JFA)", &JFA_LAYOUT)
}

/// Two pipelines (`box_h_main`, `box_v_main`) sharing one device/queue/
/// bind-group-layout -- `gauss_blur`'s three-pass horizontal-then-
/// vertical structure needs both kernels able to write into buffers the
/// other reads, which a single-pipeline [`GpuContext`] (built for exactly
/// one shader entry point) can't express. A dedicated context type rather
/// than overloading [`GpuContext`] itself, so every existing single-
/// pipeline caller stays untouched.
pub struct GpuBlurContext {
    pub adapter_name: String,
    pub adapter_vendor: u32,
    pub adapter_backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback: a `wgpu` device that
    /// loses a `map_async` is *gone*, not merely out of room at that size --
    /// measured, the very next `create_buffer_init` on it panics with
    /// "Buffer ... is invalid". Shared (`Arc`) with every context built from
    /// the same device, so one stage's failure closes the GPU path for all of
    /// them. See [`read_back`].
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    box_h_pipeline: wgpu::ComputePipeline,
    box_v_pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    /// This device's buffer pool (`pool.rs`), shared by `Arc` with the device
    /// and every context built on it.
    pool: std::sync::Arc<BufferPool>,
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 7: `simulate_weather`'s
/// inner loop -- three pipelines (`evap_main`/`advect_main`/`deposit_main`)
/// from one shared bind group layout, `GpuBlurContext`'s two-pipeline shape
/// generalized to three. Built only via [`init_gpu_weather_with`] (a
/// shared [`GpuDevice`]) -- this kernel runs up to `iters` (70 by default)
/// x 2 dispatches per `generate_terrain` call, so paying a per-call
/// adapter/device handshake independently would have been even more costly
/// here than for the four milestone-8 kernels; there is deliberately no
/// milestone-6-style standalone `init_gpu_weather`. (Milestone 6 put that
/// handshake at ~1.3-1.4 s and it no longer reproduces at that size --
/// [`GpuDevice`] carries the current figure and its range -- which changes
/// how large the saving is, not whether there is one.)
pub struct GpuWeatherContext {
    pub adapter_name: String,
    pub adapter_vendor: u32,
    pub adapter_backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback: a `wgpu` device that
    /// loses a `map_async` is *gone*, not merely out of room at that size --
    /// measured, the very next `create_buffer_init` on it panics with
    /// "Buffer ... is invalid". Shared (`Arc`) with every context built from
    /// the same device, so one stage's failure closes the GPU path for all of
    /// them. See [`read_back`].
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    evap_pipeline: wgpu::ComputePipeline,
    advect_pipeline: wgpu::ComputePipeline,
    deposit_pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    /// This device's buffer pool (`pool.rs`), shared by `Arc` with the device
    /// and every context built on it.
    pool: std::sync::Arc<BufferPool>,
}

/// `_with` sibling pattern (milestone 8): builds on an already-created
/// [`GpuDevice`] instead of requesting a new adapter/device.
pub fn init_gpu_weather_with(gpu: &GpuDevice) -> GpuWeatherContext {
    let shader = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu_weather (f32, gather-shaped wind/rain loop)"),
        source: wgpu::ShaderSource::Wgsl(SHADER_SRC_GPU_WEATHER.into()),
    });

    let bind_group_layout = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cartalith-gpu weather bind group layout"),
        entries: &WEATHER_LAYOUT,
    });

    let pipeline_layout = gpu.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("weather pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });

    let make_pipeline = |label: &str, entry_point: &str| {
        gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(entry_point),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        })
    };

    GpuWeatherContext {
        adapter_name: gpu.adapter_name.clone(),
        adapter_vendor: gpu.adapter_vendor,
        adapter_backend: gpu.adapter_backend,
        device_type: gpu.device_type,
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        lost: std::sync::Arc::clone(&gpu.lost),
        evap_pipeline: make_pipeline("evap pipeline", "evap_main"),
        advect_pipeline: make_pipeline("advect pipeline", "advect_main"),
        deposit_pipeline: make_pipeline("deposit pipeline", "deposit_main"),
        bind_group_layout,
        pool: std::sync::Arc::clone(&gpu.pool),
    }
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 9: D8 flow accumulation --
/// three pipelines (`dir_main`/`scatter_main`/`merge_main`) from one shader
/// module, [`GpuWeatherContext`]'s shape reused. Built only via
/// [`init_gpu_flow_with`] (a shared [`GpuDevice`]), never a standalone
/// per-call adapter/device handshake: `generate_terrain` calls flow
/// accumulation up to four times per generation, so milestone 6's
/// per-call-context mistake would cost four handshakes here on top of
/// everything else. Hold one of these across all four call sites and the
/// shader is compiled once per generation too, not once per call.
pub struct GpuFlowContext {
    pub adapter_name: String,
    pub adapter_vendor: u32,
    pub adapter_backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback: a `wgpu` device that
    /// loses a `map_async` is *gone*, not merely out of room at that size --
    /// measured, the very next `create_buffer_init` on it panics with
    /// "Buffer ... is invalid". Shared (`Arc`) with every context built from
    /// the same device, so one stage's failure closes the GPU path for all of
    /// them. See [`read_back`].
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    dir_pipeline: wgpu::ComputePipeline,
    scatter_pipeline: wgpu::ComputePipeline,
    merge_pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    /// This device's buffer pool (`pool.rs`), shared by `Arc` with the device
    /// and every context built on it.
    pool: std::sync::Arc<BufferPool>,
}

/// `_with` sibling pattern (milestone 8): builds on an already-created
/// [`GpuDevice`] instead of requesting a new adapter/device.
pub fn init_gpu_flow_with(gpu: &GpuDevice) -> GpuFlowContext {
    let shader = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu_flow (D8 direction + pointer-doubling accumulation)"),
        source: wgpu::ShaderSource::Wgsl(SHADER_SRC_GPU_FLOW.into()),
    });

    let bind_group_layout = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cartalith-gpu flow bind group layout"),
        entries: &FLOW_LAYOUT,
    });

    let pipeline_layout = gpu.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("flow pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });

    let make_pipeline = |label: &str, entry_point: &str| {
        gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(label),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: Some(entry_point),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        })
    };

    GpuFlowContext {
        adapter_name: gpu.adapter_name.clone(),
        adapter_vendor: gpu.adapter_vendor,
        adapter_backend: gpu.adapter_backend,
        device_type: gpu.device_type,
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        lost: std::sync::Arc::clone(&gpu.lost),
        dir_pipeline: make_pipeline("flow dir pipeline", "dir_main"),
        scatter_pipeline: make_pipeline("flow scatter pipeline", "scatter_main"),
        merge_pipeline: make_pipeline("flow merge pipeline", "merge_main"),
        bind_group_layout,
        pool: std::sync::Arc::clone(&gpu.pool),
    }
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: `gauss_blur`'s GPU path.
/// Duplicates [`init_gpu_with`]'s adapter/device/queue setup rather than
/// refactoring it to support multiple entry points -- this is the only
/// kernel in this crate needing two pipelines from one shader module, and
/// a one-off dedicated function is a smaller, clearer diff than
/// generalizing the shared helper for a single caller.
pub fn init_gpu_gauss_blur() -> Result<GpuBlurContext, GpuInitError> {
    let instance = multi::compute_instance();

    // Was its own raw `request_adapter(HighPerformance)`, which is the one
    // adapter request in this crate that neither honoured the device
    // preference nor excluded a software rasterizer (2026-09-02 --
    // `multi::GpuDeviceInfo::is_software` has the wgpu-core reading).
    // `pick_primary_adapter` is that same request plus both rules, so this
    // is a deletion rather than a second copy of them.
    let adapter = multi::pick_primary_adapter(&instance).ok_or(GpuInitError::NoAdapter)?;

    let info = adapter.get_info();
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits = limits.using_resolution(adapter.limits());
    let storage_buffers_needed = BLUR_LAYOUT
        .iter()
        .filter(|e| matches!(e.ty, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { .. }, .. }))
        .count() as u32;
    limits.max_storage_buffers_per_shader_stage =
        limits.max_storage_buffers_per_shader_stage.max(storage_buffers_needed);

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("cartalith-gpu blur device"),
        required_features: wgpu::Features::empty(),
        required_limits: limits,
        ..Default::default()
    }))
    .map_err(GpuInitError::RequestDevice)?;

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu_gauss_blur (f32, direct-sum box blur)"),
        source: wgpu::ShaderSource::Wgsl(SHADER_SRC_GPU_GAUSS_BLUR.into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cartalith-gpu blur bind group layout"),
        entries: &BLUR_LAYOUT,
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gauss blur pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });

    let box_h_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("box_h pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("box_h_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    let box_v_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("box_v pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("box_v_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    let lost = std::sync::Arc::<std::sync::atomic::AtomicBool>::default();
    Ok(GpuBlurContext {
        adapter_name: info.name,
        adapter_vendor: info.vendor,
        adapter_backend: info.backend,
        device_type: info.device_type,
        pool: BufferPool::new(device.clone(), queue.clone(), std::sync::Arc::clone(&lost)),
        device,
        queue,
        lost,
        box_h_pipeline,
        box_v_pipeline,
        bind_group_layout,
    })
}

const fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

const fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// The adapter+device+queue triple, before any pipeline is built on top of
/// it -- factored out of what was `init_gpu_with`'s own inline body so
/// [`init_gpu_shared_device`] (milestone 8, GPU context reuse) can request
/// this exact same handshake once and hand it to several pipeline builders,
/// instead of every kernel repeating its own `request_adapter`/
/// `request_device` round trip.
struct RawGpuDevice {
    adapter_name: String,
    adapter_vendor: u32,
    adapter_backend: wgpu::Backend,
    device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback, or once `wgpu` itself
    /// reports it lost: a `wgpu` device that loses a `map_async` is *gone*,
    /// not merely out of room at that size -- measured, the very next
    /// `create_buffer_init` on it panics with "Buffer ... is invalid". Shared
    /// (`Arc`) with every context built from the same device, so one stage's
    /// failure closes the GPU path for all of them. Two sources write it,
    /// both in [`request_gpu_device_from`]: [`read_back`]'s own reactive
    /// catch, and the explicit `set_device_lost_callback` registered right
    /// after this device is created (Ruling Y, `LARGE_ITEM_RULINGS.md`,
    /// 2026-09-21) -- the one that can fire with no dispatch of this crate's
    /// own in flight at all, which matters now that [`multi::init_gpu_device_set`]
    /// can hand the same device back across several `generate_terrain` calls.
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// This device's buffer pool (`pool.rs`), shared by `Arc` with the device
    /// and every context built on it.
    pool: std::sync::Arc<BufferPool>,
}

/// `HARDWARE_ACCELERATION.md` §10: request the minimum actually needed,
/// not `Limits::unlimited()` -- but "minimum needed" depends on how many
/// storage buffers the kernel(s) this device will back actually declare.
/// Still capped by the adapter's own real limit (`using_resolution` below),
/// never requesting more than the hardware actually reports.
fn request_gpu_device(
    required_features: wgpu::Features,
    min_storage_buffers: u32,
    device_label: &str,
) -> Result<RawGpuDevice, GpuInitError> {
    let instance = multi::compute_instance();

    // PR-01: the adapter is now *chosen* rather than always the first
    // `HighPerformance` match -- but only when a selection exists. With no
    // preference set (the default), `pick_primary_adapter` makes the exact
    // same `request_adapter(HighPerformance)` call this function always did.
    let adapter = multi::pick_primary_adapter(&instance).ok_or(GpuInitError::NoAdapter)?;
    request_gpu_device_from(adapter, required_features, min_storage_buffers, device_label)
}

/// [`request_gpu_device`]'s body, for an adapter the caller already chose --
/// which is what split-tiles needs: `init_gpu_device_set` resolves several
/// adapters by key and opens a device on each, and none of them is "the
/// `HighPerformance` one".
fn request_gpu_device_from(
    adapter: wgpu::Adapter,
    required_features: wgpu::Features,
    min_storage_buffers: u32,
    device_label: &str,
) -> Result<RawGpuDevice, GpuInitError> {
    if !adapter.features().contains(required_features) {
        return Err(GpuInitError::NoAdapter);
    }

    let info = adapter.get_info();
    let adapter_limits = adapter.limits();
    let mut limits = wgpu::Limits::downlevel_defaults();
    limits = limits.using_resolution(adapter_limits.clone());
    limits.max_storage_buffers_per_shader_stage =
        limits.max_storage_buffers_per_shader_stage.max(min_storage_buffers);
    // `using_resolution` raises only the three `max_texture_dimension_*`
    // fields; the two *buffer* ceilings stay at `downlevel_defaults()`'s
    // 128 MiB binding / 256 MiB allocation no matter what the card can do.
    // One full-grid `f32` buffer is `w*h*4` bytes, so 128 MiB caps the GPU
    // path at 5792² -- and past it `create_bind_group` does not fall back,
    // it raises a wgpu validation error, which is a **panic** in the Godot
    // process (`cartalith-rust-conventions`: no panic crosses the gdext
    // boundary). Measured, not theorised: `use_gpu = true` at 8192² -- a
    // resolution `new_world_dialog.gd`'s own `RESOLUTION_PRESETS` offers, with
    // the GPU toggle at the shell's default of on -- died with
    // "Buffer binding 1 range 268435456 exceeds `max_*_buffer_binding_size`
    // limit 134217728" while `PERFORMANCE_BENCHMARKS.md` was being measured.
    //
    // Taking the adapter's own reported ceilings keeps
    // `HARDWARE_ACCELERATION.md` §10's rule intact -- this still never asks
    // for more than the hardware reports, it just stops asking for less than
    // the pipeline needs. On this machine both adapters report 2047 MB /
    // 2048 MB, which covers every size in `RESOLUTION_PRESETS`.
    limits.max_storage_buffer_binding_size =
        limits.max_storage_buffer_binding_size.max(adapter_limits.max_storage_buffer_binding_size);
    limits.max_buffer_size = limits.max_buffer_size.max(adapter_limits.max_buffer_size);

    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some(device_label),
        required_features,
        required_limits: limits,
        ..Default::default()
    }))
    .map_err(GpuInitError::RequestDevice)?;

    // Ruling Y (`LARGE_ITEM_RULINGS.md`, 2026-09-21): now that a device can
    // outlive one `generate_terrain` call ([`init_gpu_device_set`]'s cache in
    // `multi.rs`), `lost` needs a source that does not depend on this device
    // ever being asked to do anything. Before this, the only way `lost` was
    // ever set was reactively, from [`read_back`] noticing a failed
    // `map_async` -- which only fires because *this crate* was in the middle
    // of a dispatch. `wgpu`'s own device-lost callback is the explicit
    // signal the ruling asks for: it fires for driver-initiated loss (a GPU
    // reset, `forward_plus`/Vulkan already measured losing this device once,
    // `HARDWARE_ACCELERATION.md`) with no dispatch in flight at all, which a
    // reused-across-calls device can now sit idle through between
    // generations. Registered on the *shared* `lost` flag, not a private one
    // of its own, so a loss reported this way is indistinguishable
    // downstream from one [`read_back`] caught -- [`device_is_unusable`] and
    // every dispatch guard checks the one flag either way.
    let lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let lost_flag = std::sync::Arc::clone(&lost);
        let label = device_label.to_string();
        let name = info.name.clone();
        device.set_device_lost_callback(move |reason, message| {
            eprintln!(
                "cartalith-gpu: device {label:?} ({name}) lost ({reason:?}): {message} -- \
                 the current generation's remaining GPU stages fall back to CPU \
                 (HARDWARE_ACCELERATION.md §27); the next generate_terrain call re-acquires \
                 a fresh device (Ruling Y)"
            );
            lost_flag.store(true, std::sync::atomic::Ordering::Relaxed);
        });
    }

    Ok(RawGpuDevice {
        adapter_name: info.name,
        adapter_vendor: info.vendor,
        adapter_backend: info.backend,
        device_type: info.device_type,
        pool: BufferPool::new(device.clone(), queue.clone(), std::sync::Arc::clone(&lost)),
        device,
        queue,
        lost,
    })
}

/// How many `storage` (not `uniform`) bindings `layout_entries` declares --
/// the number [`request_gpu_device`] needs to raise
/// `max_storage_buffers_per_shader_stage` for a kernel with more storage
/// buffers than `downlevel_defaults()`'s conservative baseline allows.
fn count_storage_buffers(layout_entries: &[wgpu::BindGroupLayoutEntry]) -> u32 {
    layout_entries
        .iter()
        .filter(|e| matches!(e.ty, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { .. }, .. }))
        .count() as u32
}

/// Compile `shader_src` and stand up the single-entry-point pipeline every
/// [`GpuContext`]-shaped kernel in this crate uses, consuming the raw
/// device/queue handshake [`request_gpu_device`]/[`request_gpu_device_from`]
/// already did.
fn build_pipeline(
    raw: RawGpuDevice,
    shader_src: &str,
    label: &str,
    layout_entries: &[wgpu::BindGroupLayoutEntry],
) -> GpuContext {
    let shader = raw.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(shader_src.into()),
    });

    let bind_group_layout = raw.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cartalith-gpu bind group layout"),
        entries: layout_entries,
    });

    let pipeline_layout = raw.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("vnoise pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });

    let pipeline = raw.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("vnoise pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    GpuContext {
        adapter_name: raw.adapter_name,
        adapter_vendor: raw.adapter_vendor,
        adapter_backend: raw.adapter_backend,
        device_type: raw.device_type,
        device: raw.device,
        queue: raw.queue,
        lost: raw.lost,
        pipeline,
        bind_group_layout,
        pool: raw.pool,
    }
}

/// The common body every single-pipeline `init_gpu_*` function
/// (`init_gpu`, `init_gpu_safe_noise`, `init_gpu_warp`, …) delegates to:
/// open a device sized for `layout_entries`' storage-buffer count, then
/// build the one pipeline it needs.
fn init_gpu_with(
    shader_src: &str,
    required_features: wgpu::Features,
    label: &str,
    layout_entries: &[wgpu::BindGroupLayoutEntry],
) -> Result<GpuContext, GpuInitError> {
    let storage_buffers_needed = count_storage_buffers(layout_entries);
    let raw = request_gpu_device(required_features, storage_buffers_needed, "cartalith-gpu pilot device")?;
    Ok(build_pipeline(raw, shader_src, label, layout_entries))
}

/// A shared adapter+device+queue, reusable across several pipeline
/// contexts. `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 6 measured
/// `instance.request_adapter`/`adapter.request_device` (both synchronous
/// driver calls) at ~1.3-1.4s **per stage**, flat regardless of grid size
/// or which shader follows -- the dominant cost at every size
/// `generate_terrain` ships at by default below 2048x2048, since each of
/// its five GPU dispatches (warp, heterogeneity, plate assignment, and two
/// separate `gauss_blur` calls) was paying that handshake independently.
/// `wgpu::Device`/`wgpu::Queue` are cheap `Clone` handles (Arc-backed
/// internally, confirmed by reading `wgpu` 30's own source, not assumed),
/// so building each stage's own pipeline from one shared `GpuDevice`
/// keeps the expensive part paid once per `generate_terrain` call instead
/// of once per stage, without needing `unsafe` or a custom ref-counting
/// scheme.
///
/// **The ~1.3-1.4 s above is milestone 6's number and no longer reproduces.**
/// Re-measured by `measured_device_handshake_and_per_stage_pipeline_build`:
/// **a handshake costs a couple of hundred milliseconds**, and the first one
/// of a process costs somewhat more than the ones after it -- by less than the
/// margin the old "416 ms then ~198 ms" implied. Figures below.
///
/// **Why the figures below all carry a range.** The first version of this
/// comment said "416 ms cold, then ~198 ms". An independent re-run on the same
/// hardware measured **730 ms cold** -- 1.75x the number, and outside the range
/// this comment had already been cited for in two other places. Both were
/// single samples, and this device is demonstrably noisy: a `512x512` GPU
/// timing quoted from a parallel `cargo test` run spanned 596 ms to 2.98 s,
/// while the same measurement run alone spanned 499-506 ms. The test now draws
/// `TIMING_ROUNDS` samples and prints median with min..max, and refuses to
/// print anything at all unless it was started with `--test-threads=1`.
///
/// Re-measured 2026-09-05 by
/// `cargo test --release -p cartalith-gpu measured_device_handshake --`
/// `--ignored --test-threads=1 --nocapture`, run alone, **on one machine**
/// (AMD Radeon RX 7800 XT, Vulkan, discrete -- these are figures about that
/// box and not about GPUs):
///
/// - **Cold handshake: 235 ms.** One sample by construction -- a process has
///   exactly one first handshake, so this is the one number here that cannot
///   be given a spread, and it is reported separately for that reason rather
///   than pooled with the warm ones.
/// - **Warm handshake: 190 ms median (189.7-202.2 ms, n=5).**
/// - **Pipeline builds: medians summing to ~3 ms for all six**, the dearest
///   stage `weather` and the cheapest `jfa_plates` about 4x apart.
///
///   The per-stage figures carried spreads in the test output and lost them
///   here — a verifier caught eight such bare estimates in this pass, in the
///   very prose written to retire single-sample timings (corrected
///   2026-09-05). Run `measured_device_handshake_and_per_stage_pipeline_build`
///   for the numbers with
///   their brackets; the conclusion below needs only the order of magnitude,
///   and quoting three significant figures for a sub-millisecond timing on a
///   noisy device implies a precision the harness does not have.
///
/// Sharing the device is still worth it -- ~190 ms once per stage that would
/// otherwise open its own is a large fraction of a second per generation --
/// and it is far cheaper than milestone 6's 1.3-1.4 s. Two
/// `OUTSTANDING_WORK.md` §2.6 rows lean on the old number and should be read
/// against these:
///
/// - *"Per-pipeline caching across repeated `generate_terrain` calls."*
///   **Built 2026-09-21, Ruling Y (`LARGE_ITEM_RULINGS.md`).** Before that
///   ruling, `generate_terrain` held this device in a local and dropped it at
///   the end, so call two rebuilt one handshake plus every pipeline -- each
///   `*_grid_gpu_with` entry point calls its own `init_gpu_*_with` inside the
///   dispatch rather than accepting a built context (`gpu_flow` is the lone
///   exception, hoisted by milestone 9 because one call uses it four times).
///   The two halves were never close to equal -- ~3 ms of pipeline against
///   ~190 ms of handshake -- so caching *pipelines* was the smaller half by
///   roughly two orders of magnitude; caching the *device* is where the
///   value is. [`multi::init_gpu_device_set`] now caches the opened
///   [`GpuDeviceSet`] process-wide, keyed on the preferences that would
///   decide which adapters open (`selected_keys`, `mode`), and hands out a
///   `.clone()` of it -- cheap, because `wgpu::Device`/`wgpu::Queue` clones
///   are `Arc`-backed handles, not new devices. A cache hit is only served
///   when every device in it still reports [`Self`]'s own `lost` flag as
///   `false`; a lost device (this crate's own `set_device_lost_callback`,
///   just above, or a reactive [`read_back`] failure -- both flags are the
///   same `Arc`) is never handed back, and the *next* call re-opens and
///   re-caches a fresh set instead. `generate_terrain` itself needed no
///   change: it already only ever borrows the set it gets back.
/// - *"Hardware capability cache (§30)"*, re-opened because the handshake was
///   thought to be 1.3-1.4 s. At ~190 ms the original deferral ("nothing
///   expensive enough to cache") is much closer to right than the row
///   supposes. **Re-measure before building anything**, which is what that
///   row asked for and what this note records.
#[derive(Clone)]
pub struct GpuDevice {
    pub adapter_name: String,
    pub adapter_vendor: u32,
    pub adapter_backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// Set once this device has failed a readback, or once `wgpu`'s own
    /// `set_device_lost_callback` reports it lost (both write the one `Arc`
    /// -- see [`RawGpuDevice`]'s own copy of this field for which call sets
    /// which). Shared with every context built from the same device, so one
    /// stage's failure closes the GPU path for all of them, and checked
    /// again before [`multi::init_gpu_device_set`] hands a cached set back
    /// across calls: a device this flag names lost is never reused, only
    /// re-acquired fresh.
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Buffers kept between dispatches and between generations (`pool.rs`).
    /// Every clone of this device -- the process-wide device cache's included
    /// -- shares this one `Arc`, so the pool is released exactly when the
    /// device is.
    pool: std::sync::Arc<BufferPool>,
}

impl GpuDevice {
    /// This device's buffer pool: its counters, and the switch the
    /// with/without-pool measurement uses. Shared with every clone.
    #[must_use]
    pub fn buffer_pool(&self) -> &BufferPool {
        &self.pool
    }
}

/// Sized for the largest bind group among the kernels `generate_terrain`'s
/// `use_gpu` path reuses this device across -- JFA plate assignment's own
/// [`JFA_LAYOUT`] and weather's [`WEATHER_LAYOUT`] tie for the highest, both
/// 8 storage buffers, among six reused kernels (warp needs 2, heterogeneity
/// 4, blur 2, flow 6, JFA 8, weather 8). `wgpu` limits can't be raised after
/// device creation, so this has to be decided up front rather than derived
/// per-pipeline the way [`init_gpu_with`] derives it for a single-use
/// device.
///
/// **This 8 is also what keeps `gpu_height` off the shared device**:
/// [`HEIGHT_LAYOUT`] needs 9, which is why it is the one milestone-1-to-5
/// kernel with no `init_gpu_height_with` sibling. Raising this to 9 is not a
/// free widening -- it raises the request for *every* stage's device, and an
/// adapter that cannot meet it fails at `create_bind_group` with a `wgpu`
/// validation error, which panics, which takes Godot down. See
/// [`dispatch_gpu_height`]'s own section for the decision that leaves it
/// unwired and the measurements behind it.
const REUSED_STAGE_MAX_STORAGE_BUFFERS: u32 = 8;

/// Create the shared device milestone 8's `_with` pipeline builders below
/// (e.g. [`init_gpu_warp_with`]) each build a pipeline on top of, instead
/// of each independently requesting its own adapter/device.
pub fn init_gpu_shared_device() -> Result<GpuDevice, GpuInitError> {
    let raw = request_gpu_device(
        wgpu::Features::empty(),
        REUSED_STAGE_MAX_STORAGE_BUFFERS,
        "cartalith-gpu shared device",
    )?;
    Ok(GpuDevice {
        adapter_name: raw.adapter_name,
        adapter_vendor: raw.adapter_vendor,
        adapter_backend: raw.adapter_backend,
        device_type: raw.device_type,
        device: raw.device,
        queue: raw.queue,
        lost: raw.lost,
        pool: raw.pool,
    })
}

/// [`build_pipeline`]'s counterpart for the shared-device path: reassembles
/// a [`RawGpuDevice`] view from an already-open [`GpuDevice`] (cloning only
/// the cheap `Arc`-backed handles) and hands it to [`build_pipeline`], so the
/// pipeline-building code itself is not duplicated between the two paths.
fn build_pipeline_shared(
    gpu: &GpuDevice,
    shader_src: &str,
    label: &str,
    layout_entries: &[wgpu::BindGroupLayoutEntry],
) -> GpuContext {
    let raw = RawGpuDevice {
        adapter_name: gpu.adapter_name.clone(),
        adapter_vendor: gpu.adapter_vendor,
        adapter_backend: gpu.adapter_backend,
        device_type: gpu.device_type,
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        lost: std::sync::Arc::clone(&gpu.lost),
        pool: std::sync::Arc::clone(&gpu.pool),
    };
    build_pipeline(raw, shader_src, label, layout_entries)
}

/// `_with` sibling of [`init_gpu_warp`] -- builds the same pipeline on an
/// already-created [`GpuDevice`] instead of requesting a new adapter/device.
pub fn init_gpu_warp_with(gpu: &GpuDevice) -> GpuContext {
    build_pipeline_shared(gpu, SHADER_SRC_GPU_WARP, "gpu_warp (f32, PCG3D fbm)", &TWO_STORAGE_OUT_LAYOUT)
}

/// `_with` sibling of [`init_gpu_heterogeneity`].
pub fn init_gpu_heterogeneity_with(gpu: &GpuDevice) -> GpuContext {
    build_pipeline_shared(
        gpu,
        SHADER_SRC_GPU_HETEROGENEITY,
        "gpu_heterogeneity (f32, PCG3D fbm)",
        &HETEROGENEITY_LAYOUT,
    )
}

/// `_with` sibling of [`init_gpu_jfa_plates`].
pub fn init_gpu_jfa_plates_with(gpu: &GpuDevice) -> GpuContext {
    build_pipeline_shared(
        gpu,
        SHADER_SRC_GPU_JFA_PLATES,
        "gpu_jfa_plates (f32, double-buffered JFA)",
        &JFA_LAYOUT,
    )
}

/// `_with` sibling of [`init_gpu_gauss_blur`] -- same two-pipeline
/// (`box_h_main`/`box_v_main`) shape, built on a shared device instead of
/// requesting its own.
pub fn init_gpu_gauss_blur_with(gpu: &GpuDevice) -> GpuBlurContext {
    let shader = gpu.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu_gauss_blur (f32, direct-sum box blur)"),
        source: wgpu::ShaderSource::Wgsl(SHADER_SRC_GPU_GAUSS_BLUR.into()),
    });

    let bind_group_layout = gpu.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("cartalith-gpu blur bind group layout"),
        entries: &BLUR_LAYOUT,
    });

    let pipeline_layout = gpu.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gauss blur pipeline layout"),
        bind_group_layouts: &[Some(&bind_group_layout)],
        ..Default::default()
    });

    let box_h_pipeline = gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("box_h pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("box_h_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });
    let box_v_pipeline = gpu.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("box_v pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some("box_v_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    });

    GpuBlurContext {
        adapter_name: gpu.adapter_name.clone(),
        adapter_vendor: gpu.adapter_vendor,
        adapter_backend: gpu.adapter_backend,
        device_type: gpu.device_type,
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        lost: std::sync::Arc::clone(&gpu.lost),
        pool: std::sync::Arc::clone(&gpu.pool),
        box_h_pipeline,
        box_v_pipeline,
        bind_group_layout,
    }
}

// -- Readback ------------------------------------------------------------------
//
// Every dispatch below ends the same way: copy a storage buffer into a
// `MAP_READ` staging buffer, map it, copy the bytes out, unmap. That tail used
// to be written out ten times with `.expect("buffer map failed")` at the end of
// each, which made a device that cannot complete a readback a *panic* -- and a
// panic inside a loaded GDExtension takes the Godot process with it
// (`cartalith-rust-conventions`). Measured, not theorised: this machine's
// integrated Radeon at 8192² passes every limits check, dispatches, and then
// returns `BufferAsyncError` from the map.
//
// So the tail lives in one place and returns `Option`. A failure does two
// things, and BOTH were needed -- the second was found by re-running the real
// 8192² integrated-GPU generation after only the first was in place:
//
// 1. It records the size against the adapter (`multi::note_readback_failure`),
//    so a *later* generation at that size skips this device up front rather
//    than re-discovering the same wall.
// 2. It marks the live device **lost**. A `wgpu` device that loses a
//    `map_async` is gone, not merely out of room: with only (1) in place, the
//    base-field blur failed gracefully at 8192² and the next stage -- weather,
//    on a 240² coarse grid, far under any size ban -- panicked immediately on
//    a 32-byte uniform buffer with `Buffer with 'weather params' label is
//    invalid`. The flag is shared by `Arc` with every context built from the
//    same device, at every size, for the life of that device. A *new* device
//    (the next `generate_terrain` opens its own) starts clean, so this is not
//    a permanent verdict on the hardware.
//
// `HARDWARE_ACCELERATION.md` §27: a GPU failure transitions to CPU, it does
// not crash.

/// What a dispatch needs from whichever context type it was handed: the live
/// device to poll, the adapter identity to blame if the readback fails, and
/// the shared lost flag. Implemented for all four context types and for
/// [`GpuDevice`] itself -- they all already carry these fields, this only
/// names them once.
trait DispatchDevice {
    /// The live device a dispatch polls and builds buffers/pipelines on.
    fn wgpu_device(&self) -> &wgpu::Device;
    /// `(adapter name, vendor id, backend)` -- what a readback failure is
    /// recorded against ([`multi::note_readback_failure`]).
    fn identity(&self) -> (&str, u32, wgpu::Backend);
    /// The shared lost flag every context built on this device carries --
    /// see [`RawGpuDevice`]'s own doc comment for the two things that set it.
    fn lost(&self) -> &std::sync::atomic::AtomicBool;
}

macro_rules! impl_dispatch_device {
    ($($t:ty),+ $(,)?) => {$(
        impl DispatchDevice for $t {
            /// See [`DispatchDevice::wgpu_device`].
            fn wgpu_device(&self) -> &wgpu::Device {
                &self.device
            }
            /// See [`DispatchDevice::identity`].
            fn identity(&self) -> (&str, u32, wgpu::Backend) {
                (&self.adapter_name, self.adapter_vendor, self.adapter_backend)
            }
            /// See [`DispatchDevice::lost`].
            fn lost(&self) -> &std::sync::atomic::AtomicBool {
                &self.lost
            }
        }
    )+};
}
impl_dispatch_device!(GpuContext, GpuBlurContext, GpuWeatherContext, GpuFlowContext, GpuDevice);

/// Whether this device has already failed a readback (in this session, at this
/// size or smaller) or been lost outright. The one gate every entry point
/// checks before touching the device at all -- including before building a
/// pipeline on it, since a lost device fails those too.
fn device_is_unusable(ctx: &impl DispatchDevice, cells: u64) -> bool {
    if ctx.lost().load(std::sync::atomic::Ordering::Relaxed) {
        return true;
    }
    let (name, vendor, backend) = ctx.identity();
    multi::readback_failure_cells(name, vendor, backend).is_some_and(|at| cells >= at)
}

/// Map `staging`, hand its bytes to `f`, unmap, and return `f`'s result --
/// or `None` if the device could not complete the readback, having first
/// recorded the size and marked the device lost.
///
/// `cells` is the grid the *dispatch* was for, not the length of this
/// particular buffer: a stage reading two half-width buffers still fails at
/// the size it was asked to compute, and that is the size a later stage needs
/// to avoid.
fn read_back<R>(
    ctx: &impl DispatchDevice,
    staging: &wgpu::Buffer,
    cells: u64,
    f: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    let (name, vendor, backend) = ctx.identity();
    let fail = |what: &str| {
        eprintln!(
            "cartalith-gpu: {what} on {name} at {cells} cells -- this device is done for this run; \
             falling back to CPU (HARDWARE_ACCELERATION.md §27)"
        );
        multi::note_readback_failure(name, vendor, backend, cells);
        ctx.lost().store(true, std::sync::atomic::Ordering::Relaxed);
        None::<()>
    };

    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    if let Err(e) = ctx.wgpu_device().poll(wgpu::PollType::wait_indefinitely()) {
        fail(&format!("device poll failed ({e:?})"))?;
    }
    match rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => fail(&format!("buffer map failed ({e:?})"))?,
        Err(e) => fail(&format!("map_async channel closed ({e})"))?,
    }
    // A device that reported loss while this dispatch was in flight (the
    // `set_device_lost_callback` fires during the poll above) may have dropped
    // the submit and still let the map succeed. What is mapped is then not this
    // dispatch's output -- and since `pool.rs`, a reused staging buffer holds
    // its last user's bytes rather than a fresh buffer's zeros, which turned a
    // silently-wrong-but-in-range plate id into an out-of-range one once in a
    // parallel `multi_gpu` run at 8192² on the integrated GPU (not reproduced
    // since). Discard it: the caller falls back to CPU.
    if ctx.lost().load(std::sync::atomic::Ordering::Relaxed) {
        staging.unmap();
        eprintln!(
            "cartalith-gpu: device {name} reported lost during a dispatch at {cells} cells -- discarding the \
             readback, falling back to CPU (HARDWARE_ACCELERATION.md §27)"
        );
        return None;
    }
    let data = match slice.get_mapped_range() {
        Ok(d) => d,
        Err(e) => {
            fail(&format!("get_mapped_range failed ({e:?})"))?;
            return None;
        }
    };
    let out = f(&data);
    drop(data);
    staging.unmap();
    Some(out)
}

/// [`read_back`] for the common case: a whole staging buffer of `T`, copied
/// out as a `Vec<T>`.
fn read_back_vec<T: Pod>(ctx: &impl DispatchDevice, staging: &wgpu::Buffer, cells: u64) -> Option<Vec<T>> {
    read_back(ctx, staging, cells, |bytes| bytemuck::cast_slice::<u8, T>(bytes).to_vec())
}

/// Run one whole-grid dispatch on `gpu`, refusing it up front -- *before the
/// pipeline is even built* -- if the device is lost or already known not to
/// reach this size ([`device_supports_grid`], which now answers on measured
/// readback failures as well as on reported limits).
///
/// The `dispatch` closure builds its own context on purpose: shader-module and
/// pipeline creation are device calls too, and on a lost device they are as
/// unsafe as the dispatch itself.
///
/// The pre-check matters inside a single `generate_terrain` as much as across
/// calls: the engine resolves its device set once, at the top, so without this
/// every one of the six GPU stages would separately build, dispatch, wait and
/// fail on a device the first stage already proved cannot do it.
fn on_grid<T>(gpu: &GpuDevice, width: u32, height: u32, dispatch: impl FnOnce() -> Option<T>) -> Option<T> {
    if device_is_unusable(gpu, u64::from(width) * u64::from(height))
        || !device_supports_grid(gpu, width as usize, height as usize)
    {
        return None;
    }
    dispatch()
}

/// Dispatch the GPU kernel over a `width`x`height` grid, sampling
/// `vnoise(x*scale, y*scale, seed)` at each cell -- read back and return
/// as a plain `Vec<f32>`, row-major (matches `cartalith-noise`'s own
/// convention elsewhere in this workspace).
///
/// `None` if the readback failed; see [`read_back`].
fn dispatch_gpu(ctx: &GpuContext, width: u32, height: u32, seed: i32, scale: f32) -> Option<Vec<f32>> {
    let count = (width * height) as usize;
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;

    ctx.pool.begin_grid(count as u64);
    let params = Params { seed, width, height, scale };
    let params_buf = ctx.pool.init("params", bytemuck::bytes_of(&params), Kind::Uniform);
    // Pooled, not cleared: the kernel writes every cell before the copy reads it.
    let storage_buf = ctx.pool.empty("vnoise out (storage)", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("vnoise out (staging/readback)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("vnoise bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: storage_buf.as_entire_binding() },
        ],
    });

    let mut encoder = ctx
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("vnoise encoder") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("vnoise pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        // 8x8 workgroup (shader-side) -- device limits checked, not hard-coded
        // blind per HARDWARE_ACCELERATION.md §17; this pilot's one kernel is
        // small enough that 8x8 sits well within every downlevel-default limit,
        // so no per-adapter tuning is implemented (nothing to tune yet with one
        // kernel -- see GPU_COMPUTE_PILOT_SCOPE.md's exclusion of a general
        // tunable-dispatch system).
        let wg_x = width.div_ceil(8);
        let wg_y = height.div_ceil(8);
        pass.dispatch_workgroups(wg_x, wg_y, 1);
    }
    encoder.copy_buffer_to_buffer(&storage_buf, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: dispatch `gpu_warp.wgsl`,
/// returning `(warp_x, warp_y)` -- one dispatch computes both, matching
/// `compute_warp`'s own shape (see [`init_gpu_warp`]'s doc comment).
fn dispatch_gpu_warp(ctx: &GpuContext, width: u32, height: u32, seed: i32, wf: f32, amp: f32, world: bool) -> Option<(Vec<f32>, Vec<f32>)> {
    dispatch_gpu_warp_band(ctx, width, height, 0, height, seed, wf, amp, world)
}

/// The row-band form of [`dispatch_gpu_warp`]: computes rows
/// `y_offset .. y_offset + band_rows` of a `width` x `height` grid and
/// returns just that band, `width * band_rows` values per output.
///
/// `warp`'s kernel is the one GPU stage in this pipeline with **no**
/// cross-cell dependency at all -- every output is a pure function of its
/// own `(x, y, seed)`, with no input buffers and no neighbour reads -- so a
/// row band computed alone is bit-identical, on the same device, to the
/// same rows computed as part of the whole grid. That is what makes
/// [`warp_grid_gpu_split`] a real partition rather than an approximation.
/// (Across *different* devices the usual GPU-vs-GPU caveat applies; see
/// that function's own doc comment.)
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_warp_band(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    y_offset: u32,
    band_rows: u32,
    seed: i32,
    wf: f32,
    amp: f32,
    world: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let count = (width * band_rows) as usize;
    let mut bx = vec![0f32; count];
    let mut by = vec![0f32; count];
    dispatch_gpu_warp_band_into(ctx, width, height, y_offset, band_rows, seed, wf, amp, world, &mut bx, &mut by)?;
    Some((bx, by))
}

/// [`dispatch_gpu_warp_band`] writing straight into caller-owned slices.
///
/// This exists for a measured reason, not for style: assembling
/// [`warp_grid_gpu_split`]'s result by concatenating per-band `Vec`s made
/// the split path pay two extra whole-grid memcpys (~134 MB at 4096x4096)
/// that the single-device path does not, which is overhead charged to
/// splitting rather than a property of it. Writing each band's readback
/// directly into its slice of the final buffer removes that asymmetry, so
/// the timing comparison measures the dispatch and not the bookkeeping.
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_warp_band_into(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    y_offset: u32,
    band_rows: u32,
    seed: i32,
    wf: f32,
    amp: f32,
    world: bool,
    out_warp_x: &mut [f32],
    out_warp_y: &mut [f32],
) -> Option<()> {
    let count = (width * band_rows) as usize;
    assert_eq!(out_warp_x.len(), count);
    assert_eq!(out_warp_y.len(), count);
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;

    // The grid is the whole one this band belongs to, not the band itself.
    ctx.pool.begin_grid(u64::from(width) * u64::from(height));
    let params = WarpParams { seed, width, height, wf, amp, y_offset, band_rows, world: world as u32 };
    let params_buf = ctx.pool.init("warp params", bytemuck::bytes_of(&params), Kind::Uniform);
    // Pooled, not cleared: the kernel writes every band cell of both outputs.
    let out_x = ctx.pool.empty("warp_x (storage)", byte_len, Kind::Storage);
    let out_y = ctx.pool.empty("warp_y (storage)", byte_len, Kind::Storage);
    let staging_x = ctx.pool.empty("warp_x (staging)", byte_len, Kind::Staging);
    let staging_y = ctx.pool.empty("warp_y (staging)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("warp bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: out_x.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: out_y.as_entire_binding() },
        ],
    });

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("warp encoder") });
    {
        let mut pass =
            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("warp pass"), timestamp_writes: None });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), band_rows.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_x, 0, &staging_x, 0, byte_len);
    encoder.copy_buffer_to_buffer(&out_y, 0, &staging_y, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    // A band's failure is a failure at the size of the grid it is a band OF --
    // that is the size a later stage has to steer around, not the band's own
    // row count.
    let cells = u64::from(width) * u64::from(height);
    let into = |staging: &wgpu::Buffer, dst: &mut [f32]| {
        read_back(ctx, staging, cells, |bytes| dst.copy_from_slice(bytemuck::cast_slice(bytes)))
    };
    into(&staging_x, out_warp_x)?;
    into(&staging_y, out_warp_y)?;
    Some(())
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: dispatch
/// `gpu_heterogeneity.wgsl`. `age` is required; `warp_x`/`warp_y` should be
/// zero-filled by the caller when there's no real warp field (mirrors
/// `compute_heterogeneity`'s `Option<&[f32]>` -- see the shader's own
/// header comment). Returns the PRE-normalize heterogeneity field --
/// callers do the max-reduce normalize pass on CPU (see
/// [`normalize_by_max_abs`]).
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_heterogeneity(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    hetero_seed: i32,
    scale: f32,
    world: bool,
    p_x: i32,
    age: &[f32],
    warp_x: &[f32],
    warp_y: &[f32],
) -> Option<Vec<f32>> {
    let count = (width * height) as usize;
    assert_eq!(age.len(), count);
    assert_eq!(warp_x.len(), count);
    assert_eq!(warp_y.len(), count);
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;

    ctx.pool.begin_grid(count as u64);
    let params = HeteroParams { seed: hetero_seed, width, height, scale, world: world as u32, p_x, _pad0: 0, _pad1: 0 };
    let params_buf = ctx.pool.init("hetero params", bytemuck::bytes_of(&params), Kind::Uniform);
    let make_input = |label: &str, data: &[f32]| ctx.pool.init(label, bytemuck::cast_slice(data), Kind::Storage);
    let age_buf = make_input("hetero age (storage)", age);
    let warp_x_buf = make_input("hetero warp_x (storage)", warp_x);
    let warp_y_buf = make_input("hetero warp_y (storage)", warp_y);
    // Pooled, not cleared: written in full by the kernel.
    let out_buf = ctx.pool.empty("hetero out (storage)", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("hetero out (staging)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("hetero bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: age_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: warp_x_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: warp_y_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: out_buf.as_entire_binding() },
        ],
    });

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("hetero encoder") });
    {
        let mut pass = encoder
            .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("hetero pass"), timestamp_writes: None });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3: dispatch `gpu_height.wgsl`.
/// `warp_x`/`warp_y` should be zero-filled by the caller when there's no
/// real warp field (matches `compute_height`'s `Option<&[f32]>` the same
/// way [`dispatch_gpu_heterogeneity`] already does). `oro` is different --
/// its ABSENCE changes which formula runs, not just an additive no-op --
/// so `has_oro` is a real parameter, and the `oro` buffer content is
/// ignored by the shader when `has_oro` is `false` (any same-length slice
/// works, including a zero-filled dummy).
///
/// # Why nothing calls this, and why that is correct
///
/// `OUTSTANDING_WORK.md` §2.6 carried this as *"built, verified, and **never
/// called** ... either a real gap or an undocumented decision -- the docs do
/// not say which"*. **Settled 2026-09-03: an undocumented decision, and the
/// right one.** There is no `if p.use_gpu` branch around
/// `cartalith_terrain::compute_height` and there should not be one. Three
/// findings, in the order that decides it:
///
/// 1. **The shared device structurally cannot host this pipeline.**
///    [`HEIGHT_LAYOUT`] binds **9 storage buffers**;
///    [`REUSED_STAGE_MAX_STORAGE_BUFFERS`] -- the limit
///    [`init_gpu_shared_device`] opens every reused stage's device at -- is
///    **8**, sized for JFA, the widest kernel `generate_terrain` actually
///    shares. That is why this is the one milestone-1-to-5 kernel with no
///    `init_gpu_height_with` sibling: it never had a device it could be built
///    on. Wiring it means either raising that limit for *every* stage (a
///    device-request change on a path whose failure mode is a `wgpu`
///    validation error, i.e. a panic, i.e. the Godot process --
///    `cartalith-rust-conventions`, and the measured incident recorded at
///    `generate_terrain`'s own `gpu_allowed_for_grid` check), or giving
///    height its own device and paying a second handshake of **roughly
///    200 ms** ([`GpuDevice`]'s re-measurement, which carries the range).
/// 2. **The speedup on record is against the wrong baseline.** 5.17× / 8.13× /
///    4.84× (milestone 3) compare this kernel to [`gpu_height_grid_cpu`], a
///    **single-threaded `f32` twin written to match the shader**.
///    `generate_terrain` calls `cartalith_terrain::compute_height`, which is
///    `f64` and already `par_chunks_mut` across every core. Against *that*
///    baseline -- `measured_gpu_height_vs_the_real_compute_height`, run alone
///    2026-09-05, medians of five with the range each bracket allows -- the
///    GPU wins **1.95× (1.52..2.01×) at 1024²**.
///
///    **The 2048² figure was refuted and is withdrawn (2026-09-05).** This
///    said "1.06× (1.00..1.08×) at 2048², saving 2.2 ms". A verifier re-ran
///    the same test serially three times, medians of five each, and measured
///    **1.00× (0.98..1.04), 1.00× (0.97..1.03), 1.02× (0.96..1.03)** — the
///    claimed median sits outside all three brackets, and the "saving" spanned
///    +0.10 to -0.17 ms, i.e. it changed sign. **At 2048² no difference is
///    established between this kernel and the function that ships.** Quote no
///    number here; there is not one.
///
///    That this was written by the very pass sent to replace single-sample
///    timings with medians is the point of the rule, not an aside: a median of
///    five on a noisy device is still one sample of the median. A few
///    milliseconds would not buy a handshake two orders of magnitude larger in
///    any case, and it is well inside the run-to-run spread of one generation.
/// 3. **It is the widest bind group in the crate, and that is what limits
///    it.** See `measured_gpu_height_is_bandwidth_bound_at_nine_buffers`: the
///    eight input uploads are **63% (2048²) to 82% (1024²)** of the dispatch
///    median, and this kernel's per-cell cost *rises* **2.19×** from 1024² to
///    2048² (3.92 -> 8.58 ns/cell) while every narrower kernel's falls. Its
///    advantage shrinks exactly where a bigger grid would make it matter.
///
/// So this stays a verified, tested, uncalled kernel -- the same standing as
/// `dispatch_gpu_resistance`, which `GPU_LAYER_INTEGRATION_SCOPE.md` already
/// documents as deliberately unwired at 0.38× (re-measured alone 2026-09-05 by
/// `measured_gpu_blur_and_resistance_timing` at **0.24× at 1024² and 0.13× at
/// 2048²**, so the scope document's figure is optimistic and its conclusion is
/// not). **What would overturn it**: a generation that runs the height stage
/// many times (live sculpt, a parameter sweep) so one handshake amortises, or
/// a kernel reshaped to bind fewer than nine storage buffers. Re-run the two
/// `measured_*` tests named above before acting on either.
///
/// Every figure in this comment is from one machine (AMD Radeon RX 7800 XT,
/// Vulkan, discrete). Re-run before carrying any of them onto another.
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_height(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    seed: i32,
    nf: f32,
    a: f32,
    b: f32,
    age_inf: f32,
    fwt: f32,
    hwt: f32,
    ridged: bool,
    has_oro: bool,
    base_field: &[f32],
    stress: &[f32],
    flex: &[f32],
    hetero: &[f32],
    age: &[f32],
    warp_x: &[f32],
    warp_y: &[f32],
    oro: &[f32],
) -> Option<Vec<f32>> {
    let count = (width * height) as usize;
    assert_eq!(base_field.len(), count);
    assert_eq!(stress.len(), count);
    assert_eq!(flex.len(), count);
    assert_eq!(hetero.len(), count);
    assert_eq!(age.len(), count);
    assert_eq!(warp_x.len(), count);
    assert_eq!(warp_y.len(), count);
    assert_eq!(oro.len(), count);
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;

    let params = HeightGpuParams {
        seed,
        width,
        height,
        nf,
        a,
        b,
        age_inf,
        fwt,
        hwt,
        ridged: ridged as u32,
        has_oro: has_oro as u32,
        _pad0: 0.0,
    };
    ctx.pool.begin_grid(count as u64);
    let params_buf = ctx.pool.init("height params", bytemuck::bytes_of(&params), Kind::Uniform);
    let make_input = |label: &str, data: &[f32]| ctx.pool.init(label, bytemuck::cast_slice(data), Kind::Storage);
    let base_buf = make_input("height base (storage)", base_field);
    let stress_buf = make_input("height stress (storage)", stress);
    let flex_buf = make_input("height flex (storage)", flex);
    let hetero_buf = make_input("height hetero (storage)", hetero);
    let age_buf = make_input("height age (storage)", age);
    let warp_x_buf = make_input("height warp_x (storage)", warp_x);
    let warp_y_buf = make_input("height warp_y (storage)", warp_y);
    let oro_buf = make_input("height oro (storage)", oro);
    // Pooled, not cleared: written in full by the kernel.
    let out_buf = ctx.pool.empty("height out (storage)", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("height out (staging)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("height bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: base_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: stress_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: flex_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: hetero_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 5, resource: age_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 6, resource: warp_x_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 7, resource: warp_y_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 8, resource: oro_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 9, resource: out_buf.as_entire_binding() },
        ],
    });

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("height encoder") });
    {
        let mut pass = encoder
            .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("height pass"), timestamp_writes: None });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: dispatch `gpu_resistance.wgsl`.
/// `crustal_per_plate` is precomputed by the caller as `plates[k].base.
/// max(0.0)` for each plate -- a tiny (`num_plates`-length) CPU-side step,
/// not the per-cell workload this kernel accelerates (see the shader's
/// own header comment).
fn dispatch_gpu_resistance(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    plate_id: &[u32],
    age: &[f32],
    crustal_per_plate: &[f32],
) -> Option<Vec<f32>> {
    let count = (width * height) as usize;
    assert_eq!(plate_id.len(), count);
    assert_eq!(age.len(), count);
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;

    ctx.pool.begin_grid(count as u64);
    let params = ResistanceParams { width, height, _pad0: 0, _pad1: 0 };
    let params_buf = ctx.pool.init("resistance params", bytemuck::bytes_of(&params), Kind::Uniform);
    let plate_id_buf = ctx.pool.init("resistance plate_id (storage)", bytemuck::cast_slice(plate_id), Kind::Storage);
    let age_buf = ctx.pool.init("resistance age (storage)", bytemuck::cast_slice(age), Kind::Storage);
    let crustal_buf =
        ctx.pool.init("resistance crustal_per_plate (storage)", bytemuck::cast_slice(crustal_per_plate), Kind::Storage);
    // Pooled, not cleared: written in full by the kernel.
    let out_buf = ctx.pool.empty("resistance out (storage)", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("resistance out (staging)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("resistance bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: plate_id_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: age_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: crustal_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: out_buf.as_entire_binding() },
        ],
    });

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("resistance encoder") });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("resistance pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: dispatch `gpu_gauss_blur.
/// wgsl`'s two entry points, three passes each (box_h then box_v), all
/// within ONE command encoder -- wgpu sequences compute passes within a
/// single encoder in submission order with an implicit barrier between
/// them, so each pass's writes are visible to the next pass's reads
/// without a CPU round-trip between iterations. Mirrors `gauss_blur`'s own
/// `r<1.0` early-return-copy and `pr=round(r/1.6).max(1.0)` radius
/// derivation exactly (JS `Math.round`/this project's own `js_round` and
/// Rust `f64::round()` agree for the always-positive `r` this function
/// receives -- both round halfway-from-zero, i.e. up, for positive
/// values).
fn dispatch_gpu_gauss_blur(
    ctx: &GpuBlurContext,
    src: &[f32],
    radius: f64,
    width: u32,
    height: u32,
    wrap_x: bool,
) -> Option<Vec<f32>> {
    if radius < 1.0 {
        return Some(src.to_vec());
    }
    let count = (width * height) as usize;
    assert_eq!(src.len(), count);
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;
    let pr = (radius / 1.6).round().max(1.0) as i32;

    let norm = blur_norm(pr);
    let params_h = BlurParams { width, height, radius: pr, wrap: wrap_x as u32, norm, _pad: [0; 3] };
    let params_v = BlurParams { width, height, radius: pr, wrap: 0, norm, _pad: [0; 3] }; // box_v never wraps, matching the CPU box_v
    ctx.pool.begin_grid(count as u64);
    let params_h_buf = ctx.pool.init("blur params (h)", bytemuck::bytes_of(&params_h), Kind::Uniform);
    let params_v_buf = ctx.pool.init("blur params (v)", bytemuck::bytes_of(&params_v), Kind::Uniform);

    // Ping-pong between two storage buffers across the 6 dispatches (3x
    // box_h, 3x box_v), same alternation `gauss_blur` itself does with its
    // own `a`/`b` CPU arrays.
    let buf_a = ctx.pool.init("blur buf a", bytemuck::cast_slice(src), Kind::Storage);
    // Pooled, not cleared: the first `box_h` pass writes every cell of `b`
    // before the first `box_v` pass reads it.
    let buf_b = ctx.pool.empty("blur buf b", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("blur out (staging)", byte_len, Kind::Staging);

    let make_bind_group = |label: &str, params_buf: &wgpu::Buffer, in_buf: &wgpu::Buffer, out_buf: &wgpu::Buffer| {
        ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &ctx.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: in_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: out_buf.as_entire_binding() },
            ],
        })
    };
    // a -> b (box_h), b -> a (box_v), repeated 3 times: a holds the result.
    let bg_h = make_bind_group("blur bg h (a->b)", &params_h_buf, &buf_a, &buf_b);
    let bg_v = make_bind_group("blur bg v (b->a)", &params_v_buf, &buf_b, &buf_a);

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("blur encoder") });
    for _ in 0..3 {
        {
            let mut pass = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("box_h pass"), timestamp_writes: None });
            pass.set_pipeline(&ctx.box_h_pipeline);
            pass.set_bind_group(0, &bg_h, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
        {
            let mut pass = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("box_v pass"), timestamp_writes: None });
            pass.set_pipeline(&ctx.box_v_pipeline);
            pass.set_bind_group(0, &bg_v, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
    }
    encoder.copy_buffer_to_buffer(&buf_a, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 7: `simulate_weather`'s inner
/// loop. `eh`/`tc`/`sst_evap`/`wx`/`wy` are frozen for the whole call
/// (uploaded once); `w` starts pre-initialized by the caller (CPU's own
/// `w[i] = if eh[i]<sea { ocean_hum } else { 0.10 }`, cheap enough on this
/// coarse `ww`x`wh` grid that mirroring it as a fourth WGSL entry point
/// would be pure overhead). Every one of `iters` x 2 dispatches (evap+
/// boundary fused into one, advect, deposit) is encoded into ONE command
/// encoder and submitted ONCE -- matching `gpu_jfa_plates`'s own multi-pass
/// convention -- so the GPU driver can pipeline the whole sequence without
/// a CPU-side sync point between iterations; the only readback is the
/// final `w`/`rain` state after the loop completes.
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_weather(
    ctx: &GpuWeatherContext,
    eh: &[f32],
    tc: &[f32],
    sst_evap: &[f32],
    wx: &[f32],
    wy: &[f32],
    w_init: &[f32],
    ww: u32,
    wh: u32,
    iters: i32,
    sea: f32,
    ocean_hum: f32,
    evap_c: f32,
    ocean_c: f32,
    rain_k: f32,
    dry: f32,
    step: f32,
    bulk_evap: bool,
    wrap_x: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let n = (ww * wh) as usize;
    assert_eq!(eh.len(), n);
    assert_eq!(w_init.len(), n);
    let byte_len = (n * std::mem::size_of::<f32>()) as u64;

    let params = WeatherParams {
        ww,
        wh,
        wrap_x: wrap_x as u32,
        bulk_evap: bulk_evap as u32,
        sea,
        ocean_hum,
        evap_c,
        ocean_c,
        rain_k,
        dry,
        step,
        _pad: 0.0,
    };
    // No `begin_grid`: this is the coarse weather grid, a function of the
    // world grid, so its buffers ride under the world grid's epoch (`pool.rs`,
    // policy 1) rather than flushing it.
    let params_buf = ctx.pool.init("weather params", bytemuck::bytes_of(&params), Kind::Uniform);

    let make_ro = |label: &str, contents: &[f32]| ctx.pool.init(label, bytemuck::cast_slice(contents), Kind::Storage);
    let eh_buf = make_ro("weather eh", eh);
    let tc_buf = make_ro("weather tc", tc);
    let sst_evap_buf = make_ro("weather sst_evap", sst_evap);
    let wx_buf = make_ro("weather wx", wx);
    let wy_buf = make_ro("weather wy", wy);

    let w_buf = ctx.pool.init("weather w", bytemuck::cast_slice(w_init), Kind::Storage);
    // Pooled, not cleared: `advect_main` writes every cell of `w2` before
    // `deposit_main` reads it, and `evap_main` never touches it.
    let w2_buf = ctx.pool.empty("weather w2", byte_len, Kind::Storage);
    // Cleared below: `deposit_main` reads `rain` before writing it.
    let rain_buf = ctx.pool.empty("weather rain", byte_len, Kind::Storage);

    let staging_w = ctx.pool.empty("weather w (staging)", byte_len, Kind::Staging);
    let staging_rain = ctx.pool.empty("weather rain (staging)", byte_len, Kind::Staging);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("weather bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: eh_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: tc_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: sst_evap_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: wx_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 5, resource: wy_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 6, resource: w_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 7, resource: w2_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 8, resource: rain_buf.as_entire_binding() },
        ],
    });

    let wg_x = ww.div_ceil(8);
    let wg_y = wh.div_ceil(8);
    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("weather encoder") });
    // `rain` must start at zero: `deposit_main` computes `rain * 0.55 + ...`,
    // and with `iters == 0` the buffer is read back untouched. A fresh buffer
    // was zero; a pooled one holds its last user's data (`pool.rs`).
    encoder.clear_buffer(&rain_buf, 0, None);
    for _ in 0..iters {
        {
            let mut pass = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("evap pass"), timestamp_writes: None });
            pass.set_pipeline(&ctx.evap_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("advect pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&ctx.advect_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("deposit pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&ctx.deposit_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(wg_x, wg_y, 1);
        }
    }
    encoder.copy_buffer_to_buffer(&w_buf, 0, &staging_w, 0, byte_len);
    encoder.copy_buffer_to_buffer(&rain_buf, 0, &staging_rain, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    let w_out = read_back_vec::<f32>(ctx, &staging_w, n as u64)?;
    let rain_out = read_back_vec::<f32>(ctx, &staging_rain, n as u64)?;
    Some((w_out, rain_out))
}

/// Public `_with` wrapper (milestone 8's shared-device convention, applied
/// here from the start per this milestone's own directive -- this kernel's
/// `iters` (default 70) x 2 dispatches make context reuse matter even more
/// than it did for milestone 8's original four kernels). Returns `(w,
/// rain)`, both length `ww*wh`, matching `simulate_weather`'s own internal
/// coarse-grid state -- callers are responsible for the final blur-then-
/// upsample-to-`gw`x`gh` step (cheap, CPU-only, not part of this kernel;
/// see `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 7 for why).
#[allow(clippy::too_many_arguments)]
pub fn simulate_weather_loop_gpu_with(
    gpu: &GpuDevice,
    eh: &[f32],
    tc: &[f32],
    sst_evap: &[f32],
    wx: &[f32],
    wy: &[f32],
    w_init: &[f32],
    ww: u32,
    wh: u32,
    iters: i32,
    sea: f32,
    ocean_hum: f32,
    evap_c: f32,
    ocean_c: f32,
    rain_k: f32,
    dry: f32,
    step: f32,
    bulk_evap: bool,
    wrap_x: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    // `ww`x`wh` is the coarse weather grid, not the world grid -- the size
    // checked and, on failure, recorded is the one this dispatch actually
    // asked the device for. (The *lost* check inside `on_grid` is what stops
    // this stage after an earlier whole-grid stage killed the device; the size
    // ban alone would wave a 240² grid straight through.)
    on_grid(gpu, ww, wh, || {
        let ctx = init_gpu_weather_with(gpu);
        dispatch_gpu_weather(
            &ctx, eh, tc, sst_evap, wx, wy, w_init, ww, wh, iters, sea, ocean_hum, evap_c, ocean_c, rain_k, dry,
            step, bulk_evap, wrap_x,
        )
    })
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 5: double-buffered JFA plate
/// assignment. `world` wraps the x axis the way `assign_plates` does --
/// neighbour columns modulo `width`, and the distance's x term folded to the
/// nearest periodic image (`gpu_jfa_plates.wgsl`'s header). It used to be
/// unimplemented, and the one caller never passed it, so a world map's plates
/// were assigned on a flat sheet and cut at the seam.
///
/// Seeding (`nearest[home_cell]=p, best_d2=0`) and the CPU-side fallback
/// fill for any cell JFA never reached (`nearest<0`, filled by brute-force
/// nearest-plate search, mirroring `assign_plates`'s own fallback loop)
/// both run on CPU -- seeding is O(plate count), the fallback is expected
/// near-zero-cost in practice (a full JFA sweep down to step=1 reaches
/// essentially every cell), so neither is worth its own GPU kernel.
#[allow(clippy::too_many_arguments)]
fn dispatch_gpu_assign_plates(
    ctx: &GpuContext,
    width: u32,
    height: u32,
    plate_x: &[f32],
    plate_y: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    world: bool,
) -> Option<Vec<i32>> {
    let w = width as usize;
    let h = height as usize;
    let n = w * h;
    let np = plate_x.len();
    assert_eq!(plate_y.len(), np);
    let byte_len_i32 = (n * std::mem::size_of::<i32>()) as u64;
    let byte_len_f32 = (n * std::mem::size_of::<f32>()) as u64;

    // Seed: each plate's own home cell starts at distance 0, matching
    // `assign_plates`'s own seeding loop (clamped y, skip out-of-range x).
    let mut nearest0 = vec![-1i32; n];
    let mut best_d20 = vec![1e30f32; n];
    for (p, (&px, &py)) in plate_x.iter().zip(plate_y.iter()).enumerate() {
        let cx = px as i32;
        if cx < 0 || cx >= width as i32 {
            continue;
        }
        let cy = (py as i32).clamp(0, height as i32 - 1) as usize;
        let i = cy * w + cx as usize;
        nearest0[i] = p as i32;
        best_d20[i] = 0.0;
    }

    let warp_x_owned;
    let warp_x = match warp_x {
        Some(w) => w,
        None => {
            warp_x_owned = vec![0f32; n];
            &warp_x_owned
        }
    };
    let warp_y_owned;
    let warp_y = match warp_y {
        Some(w) => w,
        None => {
            warp_y_owned = vec![0f32; n];
            &warp_y_owned
        }
    };

    let max_dim = w.max(h) as f64;
    let max_step = 1u32 << (js_log2(max_dim).ceil() as u32);
    let mut steps = Vec::new();
    let mut step_u = max_step >> 1;
    loop {
        steps.push(step_u as i32);
        if step_u == 1 {
            break;
        }
        step_u >>= 1;
    }

    ctx.pool.begin_grid(n as u64);
    let make_i32 = |label: &str, contents: &[i32]| ctx.pool.init(label, bytemuck::cast_slice(contents), Kind::Storage);
    let make_f32 = |label: &str, contents: &[f32]| ctx.pool.init(label, bytemuck::cast_slice(contents), Kind::Storage);

    let nearest_a = make_i32("jfa nearest a", &nearest0);
    // Pooled, not cleared: pass 0 reads only `a` and writes every cell of
    // both `b` buffers, before pass 1 reads them.
    let nearest_b = ctx.pool.empty("jfa nearest b", byte_len_i32, Kind::Storage);
    let best_d2_a = make_f32("jfa best_d2 a", &best_d20);
    let best_d2_b = ctx.pool.empty("jfa best_d2 b", byte_len_f32, Kind::Storage);
    let plate_x_buf = make_f32("jfa plate_x", plate_x);
    let plate_y_buf = make_f32("jfa plate_y", plate_y);
    let warp_x_buf = make_f32("jfa warp_x", warp_x);
    let warp_y_buf = make_f32("jfa warp_y", warp_y);

    let staging_nearest = ctx.pool.empty("jfa nearest (staging)", byte_len_i32, Kind::Staging);

    let param_bufs: Vec<pool::PooledBuffer> = steps
        .iter()
        .map(|&step| {
            let params = JfaParams { width, height, step, world: u32::from(world) };
            ctx.pool.init("jfa params", bytemuck::bytes_of(&params), Kind::Uniform)
        })
        .collect();

    let make_bind_group = |label: &str,
                            params_buf: &wgpu::Buffer,
                            nearest_in: &wgpu::Buffer,
                            best_d2_in: &wgpu::Buffer,
                            nearest_out: &wgpu::Buffer,
                            best_d2_out: &wgpu::Buffer| {
        ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &ctx.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: nearest_in.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: best_d2_in.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: nearest_out.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: best_d2_out.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 5, resource: plate_x_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 6, resource: plate_y_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 7, resource: warp_x_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 8, resource: warp_y_buf.as_entire_binding() },
            ],
        })
    };

    // One fresh bind group per pass (each has a distinct `step` uniform),
    // alternating a->b / b->a direction -- same ping-pong shape
    // `dispatch_gpu_gauss_blur` uses, generalized from a fixed 3x2 to N
    // distinct-param passes (N = steps.len(), unknown until `width`/
    // `height` are known, so passes can't be split into two reused bind
    // groups the way blur's fixed 3-iteration loop can).
    let bind_groups: Vec<wgpu::BindGroup> = param_bufs
        .iter()
        .enumerate()
        .map(|(idx, params_buf)| {
            if idx % 2 == 0 {
                make_bind_group("jfa bg a->b", params_buf, &nearest_a, &best_d2_a, &nearest_b, &best_d2_b)
            } else {
                make_bind_group("jfa bg b->a", params_buf, &nearest_b, &best_d2_b, &nearest_a, &best_d2_a)
            }
        })
        .collect();

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("jfa encoder") });
    for bg in &bind_groups {
        let mut pass =
            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("jfa pass"), timestamp_writes: None });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, bg, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    // After an even number of passes (0-indexed: 1,3,5.. => odd count)
    // result lands back in `a`; after an odd pass count it's in `b`.
    let result_in_a = steps.len() % 2 == 0;
    let final_buf = if result_in_a { &nearest_a } else { &nearest_b };
    encoder.copy_buffer_to_buffer(final_buf, 0, &staging_nearest, 0, byte_len_i32);
    ctx.queue.submit(Some(encoder.finish()));

    let mut nearest = read_back_vec::<i32>(ctx, &staging_nearest, n as u64)?;

    // Fallback: any cell JFA never reached (rare/none in practice) gets a
    // brute-force nearest-plate search, matching `assign_plates`'s own
    // fallback loop -- including its world-wrap distance.
    for i in 0..n {
        if nearest[i] >= 0 {
            continue;
        }
        let x = (i % w) as f32;
        let y = (i / w) as f32;
        let ax = x + warp_x[i];
        let ay = y + warp_y[i];
        let mut best = 0i32;
        let mut bd = f32::INFINITY;
        for p in 0..np {
            let dx = wrap_dx(ax - plate_x[p], width, world);
            let dy = ay - plate_y[p];
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                best = p as i32;
            }
        }
        nearest[i] = best;
    }
    Some(nearest)
}

/// The per-cell seed `compute_flow` starts its accumulation from, computed
/// exactly as `cartalith_hydrology::compute_flow`'s own opening block does
/// (`use_rain=false` => 1.0 everywhere; `use_rain=true` => `max(rain,0.05)`
/// rescaled so the seeds sum to `n`). Deliberately duplicated here rather
/// than imported: `cartalith-gpu` depends on `cartalith-hydrology` only as
/// a dev-dependency (milestone 4's convention -- the library never pulls a
/// subsystem crate in, only the test suite does), and this is six lines of
/// arithmetic whose *whole point* is being bit-identical to the CPU
/// function's, so any drift shows up immediately as a divergence in
/// `gpu_flow_matches_real_cpu_compute_flow`.
fn flow_seed(n: usize, rain: Option<&[f32]>, use_rain: bool) -> Vec<f32> {
    let mut acc = vec![0f32; n];
    if use_rain {
        let rain = rain.expect("rain field required when use_rain is true");
        let mut sm = 0.0f64;
        for (v, &r) in acc.iter_mut().zip(rain.iter()) {
            let r = (r as f64).max(0.05);
            *v = r as f32;
            sm += r;
        }
        let k = n as f64 / sm.max(1e-6);
        for v in acc.iter_mut() {
            *v = (*v as f64 * k) as f32;
        }
    } else {
        acc.fill(1.0);
    }
    acc
}

/// Headroom the fixed-point accumulator keeps below `u32::MAX`. The largest
/// value any cell can ever hold is the full seed total (an outlet draining
/// the whole grid), so `total * scale` must fit; capping at 2^31 leaves a
/// full factor-of-two margin for the per-seed rounding that can push the
/// quantized total slightly above the real one.
const FLOW_FIXED_POINT_CEILING: f64 = 2_147_483_648.0;
/// Upper bound on the fixed-point scale, so a tiny grid doesn't pick an
/// absurd shift. 2^24 is where an `f32` stops representing consecutive
/// integers anyway -- finer quantization than that buys nothing once the
/// result is converted back to `f32`.
const FLOW_MAX_FIXED_POINT_SHIFT: u32 = 24;

/// Largest power-of-two fixed-point scale whose worst-case accumulation
/// still fits the `u32` atomics, given the real seed total.
fn flow_fixed_point_scale(total: f64) -> f64 {
    let total = total.max(1.0);
    let mut shift = 0u32;
    while shift < FLOW_MAX_FIXED_POINT_SHIFT && total * ((1u64 << (shift + 1)) as f64) <= FLOW_FIXED_POINT_CEILING {
        shift += 1;
    }
    (1u64 << shift) as f64
}

/// Result of one flow dispatch: the accumulation itself plus the D8
/// receiver field it was computed over (`-1` = pit/outlet). The receivers
/// are the interesting half for verification -- they are the *only* place
/// this kernel can diverge from the CPU function for a reason other than
/// summation order, so the tests read them back directly rather than
/// inferring divergence from the accumulation alone.
pub struct GpuFlowResult {
    pub acc: Vec<f32>,
    pub recv: Vec<i32>,
    /// The fixed-point scale actually chosen for this grid (see
    /// [`flow_fixed_point_scale`]); reported so a caller/test can state the
    /// real quantization step rather than guess at it.
    pub fixed_point_scale: f64,
}

/// D8 flow accumulation on GPU. See `gpu_flow.wgsl`'s header for the
/// algorithm and its literature; this function owns the two decisions that
/// live on the Rust side:
///
/// **Round count.** Pointer doubling reaches every ancestor once `2^k`
/// exceeds the longest flow path. The longest possible path in an `n`-cell
/// single-receiver forest is `n` cells (every edge strictly descends, so no
/// cycles), hence `ceil(log2(n))` rounds is a hard upper bound -- 22 at
/// 2048x2048. No convergence read-back: checking whether every pointer has
/// gone `-1` would cost a map/unmap round trip per round, which is more
/// expensive than simply running the bound (each round is two cheap
/// dispatches), and it would make the dispatch count data-dependent, i.e.
/// the timing unreproducible.
///
/// **Fixed-point accumulation.** WGSL has no atomic float add. Emulating
/// one with a compare-exchange loop would make the answer depend on which
/// thread wins each race, i.e. non-deterministic run to run -- something
/// every GPU milestone in this project has had to rule out. Integer
/// addition is exactly associative and commutative, so `u32` fixed point
/// makes the scatter order-independent *and* bit-reproducible. The cost is
/// quantization: each seed is rounded to the nearest `1/scale`, where
/// `scale` is the largest power of two whose worst-case total still fits
/// (see [`flow_fixed_point_scale`]). At 2048x2048 that is 1/1024 per seed
/// against accumulations reaching ~4.2e6, i.e. a worst-case relative error
/// of ~5e-4 and a typical (random-sign, sqrt-cancelling) one far below
/// that -- comparable to, and at large accumulations better than, the
/// error the CPU's own long chain of `f32` additions already carries.
/// `None` -- CPU fallback, never a panic -- when the readback fails, or when
/// this device already failed one at this size ([`device_supports_grid`]).
/// This is the one dispatch the engine calls through its own context rather
/// than through a `_with` wrapper, so it carries the check itself.
pub fn dispatch_gpu_flow(
    ctx: &GpuFlowContext,
    gw: usize,
    gh: usize,
    field: &[f32],
    rain: Option<&[f32]>,
    use_rain: bool,
    world: bool,
) -> Option<GpuFlowResult> {
    let n = gw * gh;
    assert_eq!(field.len(), n, "field length must be gw*gh");
    if device_is_unusable(ctx, n as u64) {
        return None;
    }
    let width = gw as u32;
    let height = gh as u32;

    let seed = flow_seed(n, rain, use_rain);
    let total: f64 = seed.iter().map(|&v| v as f64).sum();
    let scale = flow_fixed_point_scale(total);
    let acc0: Vec<u32> = seed
        .iter()
        .map(|&v| ((v as f64) * scale).round().clamp(0.0, u32::MAX as f64) as u32)
        .collect();

    let byte_len_u32 = (n * std::mem::size_of::<u32>()) as u64;

    ctx.pool.begin_grid(n as u64);
    let make_init = |label: &str, contents: &[u8]| ctx.pool.init(label, contents, Kind::Storage);
    let make_empty = |label: &str| ctx.pool.empty(label, byte_len_u32, Kind::Storage);

    let field_buf = make_init("flow field", bytemuck::cast_slice(field));
    // Pooled, not cleared: `recv`/`ptr` are both written by `dir_main`, and
    // `ptr_next` by every `scatter_main`, before anything reads them. `delta`
    // is read (`atomicAdd`) before it is written and must start at zero -- a
    // fresh buffer was, a pooled one is not -- so it is cleared on the encoder
    // below, ahead of the first pass (`pool.rs`).
    let recv_buf = make_empty("flow recv");
    let ptr_buf = make_empty("flow ptr");
    let ptr_next_buf = make_empty("flow ptr_next");
    let acc_buf = make_init("flow acc", bytemuck::cast_slice(&acc0));
    let delta_buf = make_empty("flow delta");

    let params = FlowGpuParams { width, height, world: u32::from(world), _pad0: 0 };
    let params_buf = ctx.pool.init("flow params", bytemuck::bytes_of(&params), Kind::Uniform);

    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("flow bind group"),
        layout: &ctx.bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: field_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: recv_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 3, resource: ptr_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 4, resource: ptr_next_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 5, resource: acc_buf.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 6, resource: delta_buf.as_entire_binding() },
        ],
    });

    let staging_acc = ctx.pool.empty("flow acc (staging)", byte_len_u32, Kind::Staging);
    let staging_recv = ctx.pool.empty("flow recv (staging)", byte_len_u32, Kind::Staging);

    let rounds = js_log2(n as f64).ceil().max(1.0) as u32;
    let (gx, gy) = (width.div_ceil(8), height.div_ceil(8));

    let mut encoder =
        ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("flow encoder") });
    encoder.clear_buffer(&delta_buf, 0, None);
    {
        let mut pass = encoder
            .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("flow dir"), timestamp_writes: None });
        pass.set_pipeline(&ctx.dir_pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(gx, gy, 1);
    }
    // One bind group for every round -- unlike JFA (a distinct `step`
    // uniform per pass) nothing per-round is uniform data here, and unlike
    // blur nothing ping-pongs between buffers: `merge_main` copies
    // `ptr_next` back into `ptr` itself. So all `2 * rounds` passes go into
    // one encoder and one submit.
    for _ in 0..rounds {
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("flow scatter"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&ctx.scatter_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(gx, gy, 1);
        }
        {
            let mut pass = encoder
                .begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("flow merge"), timestamp_writes: None });
            pass.set_pipeline(&ctx.merge_pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(gx, gy, 1);
        }
    }
    encoder.copy_buffer_to_buffer(&acc_buf, 0, &staging_acc, 0, byte_len_u32);
    encoder.copy_buffer_to_buffer(&recv_buf, 0, &staging_recv, 0, byte_len_u32);
    ctx.queue.submit(Some(encoder.finish()));

    // One buffer at a time rather than both maps in flight against a single
    // poll: the submit has already happened, so the second map's wait is
    // essentially free, and `read_back` is where the failure bookkeeping lives.
    let acc = read_back(ctx, &staging_acc, n as u64, |bytes| {
        bytemuck::cast_slice::<u8, u32>(bytes).iter().map(|&q| (q as f64 / scale) as f32).collect::<Vec<f32>>()
    })?;
    let recv = read_back_vec::<i32>(ctx, &staging_recv, n as u64)?;

    Some(GpuFlowResult { acc, recv, fixed_point_scale: scale })
}

/// Brute-force exact nearest-plate ground truth (no JFA at all) -- what
/// both `assign_plates` (CPU, in-place JFA) and [`dispatch_gpu_assign_plates`]
/// (GPU, double-buffered JFA) are each an *approximation* of. Used to
/// characterize both JFA variants' real mismatch rate against the true
/// answer, since the two JFA variants are not expected to match each other
/// exactly (see `gpu_jfa_plates.wgsl`'s header comment). `world` measures
/// the x distance on the cylinder, as the kernel it verifies does.
pub fn brute_force_nearest_plate(
    width: u32,
    height: u32,
    plate_x: &[f32],
    plate_y: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    world: bool,
) -> Vec<i32> {
    let w = width as usize;
    let h = height as usize;
    let np = plate_x.len();
    let mut out = vec![0i32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let ax = x as f32 + warp_x.map_or(0.0, |v| v[i]);
            let ay = y as f32 + warp_y.map_or(0.0, |v| v[i]);
            let mut best = 0i32;
            let mut bd = f32::INFINITY;
            for p in 0..np {
                let dx = wrap_dx(ax - plate_x[p], width, world);
                let dy = ay - plate_y[p];
                let d = dx * dx + dy * dy;
                if d < bd {
                    bd = d;
                    best = p as i32;
                }
            }
            out[i] = best;
        }
    }
    out
}

/// The x term of a plate distance on a world map: folded to the nearest
/// periodic image, `ddx - round(ddx / width) * width`, with `round` as
/// `floor(v + 0.5)` to match both `assign_plates`' `js_round` and the
/// kernel's own spelling of it. The identity when `world` is off.
fn wrap_dx(ddx: f32, width: u32, world: bool) -> f32 {
    if world {
        let w = width as f32;
        ddx - (ddx / w + 0.5).floor() * w
    } else {
        ddx
    }
}

/// `compute_heterogeneity`'s trailing max-reduce normalize pass, factored
/// out so both the CPU and GPU paths apply the exact same post-process to
/// their (different, per `DECISIONS.md` §7c) per-cell outputs.
fn normalize_by_max_abs(values: &mut [f32]) {
    let mut mx = 1e-6f64;
    for &v in values.iter() {
        let v = (v as f64).abs();
        if v > mx {
            mx = v;
        }
    }
    for v in values.iter_mut() {
        *v = (*v as f64 / mx) as f32;
    }
}

/// CPU reference for [`dispatch_gpu_warp`] -- calls `cartalith_noise::gpu_fbm`
/// (non-world) or `cartalith_noise::gpu_pfbm` with the fixed p_x=3
/// (`world=true`, matching `compute_warp`'s own hardcoded local) directly
/// (all-`f32`, same shape as [`gpu_safe_noise_grid_cpu`]), not a second
/// reimplementation.
pub fn gpu_warp_grid_cpu(width: u32, height: u32, seed: i32, wf: f32, amp: f32, world: bool) -> (Vec<f32>, Vec<f32>) {
    let n = (width * height) as usize;
    let mut warp_x = vec![0.0f32; n];
    let mut warp_y = vec![0.0f32; n];
    for gy in 0..height {
        for gx in 0..width {
            let i = (gy * width + gx) as usize;
            let xf = gx as f32 * wf;
            let yf = gy as f32 * wf;
            let (wx, wy) = if world {
                let qx = cartalith_noise::gpu_pfbm(xf, yf, seed + 17, 3);
                let qy = cartalith_noise::gpu_pfbm(xf, yf, seed + 101, 3);
                let wx = cartalith_noise::gpu_pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 213, 3) - 0.5;
                let wy = cartalith_noise::gpu_pfbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 331, 3) - 0.5;
                (wx, wy)
            } else {
                let qx = cartalith_noise::gpu_fbm(xf, yf, seed + 17);
                let qy = cartalith_noise::gpu_fbm(xf, yf, seed + 101);
                let wx = cartalith_noise::gpu_fbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 213) - 0.5;
                let wy = cartalith_noise::gpu_fbm(xf + 4.0 * qx, yf + 4.0 * qy, seed + 331) - 0.5;
                (wx, wy)
            };
            warp_x[i] = wx * 2.0 * amp;
            warp_y[i] = wy * 2.0 * amp;
        }
    }
    (warp_x, warp_y)
}

/// CPU reference for [`dispatch_gpu_heterogeneity`], including the
/// normalize pass -- directly comparable to the GPU path's own
/// dispatch-then-[`normalize_by_max_abs`] sequence. `world`/`p_x`: same
/// meaning as [`heterogeneity_grid_gpu_with`]'s own doc comment.
#[allow(clippy::too_many_arguments)]
pub fn gpu_heterogeneity_grid_cpu(
    width: u32,
    height: u32,
    hetero_seed: i32,
    scale: f32,
    world: bool,
    p_x: i32,
    age: &[f32],
    warp_x: &[f32],
    warp_y: &[f32],
) -> Vec<f32> {
    let n = (width * height) as usize;
    let mut out = vec![0.0f32; n];
    for gy in 0..height {
        for gx in 0..width {
            let i = (gy * width + gx) as usize;
            let wx = gx as f32 + warp_x[i];
            let wy = gy as f32 + warp_y[i];
            let raw = if world {
                cartalith_noise::gpu_pfbm(wx * scale, wy * scale, hetero_seed, p_x)
            } else {
                cartalith_noise::gpu_fbm(wx * scale, wy * scale, hetero_seed)
            };
            let low_n = raw - 0.5;
            out[i] = low_n * (0.3 + 0.7 * age[i]);
        }
    }
    normalize_by_max_abs(&mut out);
    out
}

/// CPU reference for [`dispatch_gpu_height`] -- calls `cartalith_noise::
/// gpu_fbm`/`gpu_ridged` directly, same shape as the other `*_grid_cpu`
/// twins above. Non-`world` case only, matching the GPU kernel. `oro`'s
/// absence is expressed as `has_oro: false` (the `oro` slice content is
/// then ignored, mirroring the shader's own `select()`), not by passing
/// an `Option` -- keeps this function's signature directly comparable to
/// [`dispatch_gpu_height`]'s own flat parameter list.
#[allow(clippy::too_many_arguments)]
pub fn gpu_height_grid_cpu(
    width: u32,
    height: u32,
    seed: i32,
    nf: f32,
    a: f32,
    b: f32,
    age_inf: f32,
    fwt: f32,
    hwt: f32,
    ridged: bool,
    has_oro: bool,
    base_field: &[f32],
    stress: &[f32],
    flex: &[f32],
    hetero: &[f32],
    age: &[f32],
    warp_x: &[f32],
    warp_y: &[f32],
    oro: &[f32],
) -> Vec<f32> {
    let n = (width * height) as usize;
    let mut out = vec![0.0f32; n];
    for gy in 0..height {
        for gx in 0..width {
            let i = (gy * width + gx) as usize;
            let sf = stress[i];
            let t = if has_oro { oro[i] + sf.min(0.0) } else { sf };
            let bs = base_field[i];
            let rug = js_exp(f64::from(-age[i] * (1.0 + age_inf * 6.0))) as f32;
            let wx = gx as f32 + warp_x[i];
            let wy = gy as f32 + warp_y[i];
            let nx = wx * nf / width as f32;
            let ny = wy * nf / width as f32;
            let n_val = (if ridged { cartalith_noise::gpu_ridged(nx, ny, seed) } else { cartalith_noise::gpu_fbm(nx, ny, seed) }) - 0.5;
            out[i] = 0.5 + a * (0.40 * bs + 0.50 * t) + fwt * flex[i] + hwt * hetero[i] + b * n_val * (0.25 + 0.75 * rug);
        }
    }
    out
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 4: GPU-shape CPU twin for
/// [`dispatch_gpu_gauss_blur`] -- the same direct-sum-per-cell evaluation
/// the shader performs (not the CPU production `box_h`/`box_v`'s running-
/// sum-in-f64 optimization), so this is directly comparable to the GPU
/// kernel's own arithmetic. The REAL parity question (does this whole
/// approach match `cartalith_terrain::gauss_blur`, the untouched JS-
/// matching function) is answered by a dedicated test importing that
/// crate directly (`cartalith-terrain` as a dev-dependency here), not by
/// this function -- this one exists only so GPU-side determinism/
/// regression tests have a same-shape CPU comparison independent of the
/// three-way question.
pub fn gpu_gauss_blur_grid_cpu(src: &[f32], radius: f64, width: u32, height: u32, wrap_x: bool) -> Vec<f32> {
    if radius < 1.0 {
        return src.to_vec();
    }
    let w = width as i32;
    let h = height as i32;
    let pr = (radius / 1.6).round().max(1.0) as i32;
    let norm = blur_norm(pr);

    let box_h = |input: &[f32], wrap: bool| -> Vec<f32> {
        let mut out = vec![0.0f32; input.len()];
        for y in 0..h {
            for x in 0..w {
                let mut sum = 0.0f32;
                for k in -pr..=pr {
                    let idx = if wrap { ((x + k).rem_euclid(w)) as usize } else { (x + k).clamp(0, w - 1) as usize };
                    sum += input[(y * w) as usize + idx];
                }
                out[(y * w + x) as usize] = sum * norm;
            }
        }
        out
    };
    let box_v = |input: &[f32]| -> Vec<f32> {
        let mut out = vec![0.0f32; input.len()];
        for x in 0..w {
            for y in 0..h {
                let mut sum = 0.0f32;
                for k in -pr..=pr {
                    let idx = (y + k).clamp(0, h - 1);
                    sum += input[(idx * w + x) as usize];
                }
                out[(y * w + x) as usize] = sum * norm;
            }
        }
        out
    };

    let mut a = src.to_vec();
    for _ in 0..3 {
        let b = box_h(&a, wrap_x);
        a = box_v(&b);
    }
    a
}

/// The CPU reference path -- same sampling convention as [`dispatch_gpu`]
/// (`vnoise(x*scale, y*scale, seed)` per cell), so the two are directly
/// comparable. This is not a fallback re-implementation; it calls the
/// exact same `cartalith_noise::vnoise` every other golden-parity test in
/// this workspace already trusts.
pub fn vnoise_grid_cpu(width: u32, height: u32, seed: i32, scale: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; (width * height) as usize];
    for gy in 0..height {
        for gx in 0..width {
            let x = gx as f64 * scale as f64;
            let y = gy as f64 * scale as f64;
            out[(gy * width + gx) as usize] = cartalith_noise::vnoise(x, y, seed) as f32;
        }
    }
    out
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 1: the CPU side of the
/// GPU-safe noise pair. Calls `cartalith_noise::gpu_vnoise` directly (all
/// `f32`, same sampling convention as [`vnoise_grid_cpu`] and
/// [`dispatch_gpu`]'s shader-side `x = gid.x * scale`) so this is directly
/// comparable to the GPU kernel using [`SHADER_SRC_GPU_NOISE`], not a
/// second, independent reimplementation.
pub fn gpu_safe_noise_grid_cpu(width: u32, height: u32, seed: i32, scale: f32) -> Vec<f32> {
    let mut out = vec![0.0f32; (width * height) as usize];
    for gy in 0..height {
        for gx in 0..width {
            let x = gx as f32 * scale;
            let y = gy as f32 * scale;
            out[(gy * width + gx) as usize] = cartalith_noise::gpu_vnoise(x, y, seed);
        }
    }
    out
}

// ===================== GPU_LAYER_INTEGRATION_SCOPE.md milestone 6 =====================
//
// Milestone 6 originally added four public grid-level entry points for the
// kernels a caller outside this crate (`cartalith-engine`) needs to invoke
// end-to-end: domain warp, crustal heterogeneity, flexure/base-field blur,
// and plate assignment -- each building its own single-use `GpuContext`.
// Milestone 8 (below) then added `_with` siblings that take an
// already-created [`GpuDevice`] instead, for context reuse across
// `generate_terrain`'s several GPU stages, and every caller migrated to
// them. The milestone-6 per-call wrappers (`warp_grid_gpu`,
// `heterogeneity_grid_gpu`, `gauss_blur_grid_gpu`, `assign_plates_grid_gpu`)
// had zero callers left anywhere in the workspace and were deleted
// 2026-09-21 (`OUTSTANDING_WORK.md` §2.6, "Delete the seven uncalled
// `cartalith-gpu` public functions") -- only the `_with` siblings remain.

/// Builds its pipeline on an already-created [`GpuDevice`] (milestone 8,
/// context reuse across `generate_terrain`'s several GPU stages) rather
/// than requesting its own adapter/device -- domain warp
/// (`compute_warp`'s GPU sibling, milestone 2's `gpu_compute_warp`/
/// `gpu_fbm`).
///
/// `None` when the device cannot reach this grid -- either because its
/// reported limits say so, or because a readback on it has already failed at
/// this size ([`device_supports_grid`]), or because this dispatch's own
/// readback failed. Every caller falls back to the CPU function
/// (`HARDWARE_ACCELERATION.md` §27); none of them may panic.
/// `world`: `OUTSTANDING_WORK.md` §2.6's world-wrap addition -- `true` runs
/// the periodic (`pfbm`-equivalent, fixed p_x=3) branch instead of the
/// plain-`fbm`-equivalent one, matching `compute_warp`'s own `world` flag.
pub fn warp_grid_gpu_with(
    gpu: &GpuDevice,
    width: u32,
    height: u32,
    seed: i32,
    wf: f32,
    amp: f32,
    world: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    on_grid(gpu, width, height, || {
        let ctx = init_gpu_warp_with(gpu);
        dispatch_gpu_warp(&ctx, width, height, seed, wf, amp, world)
    })
}

/// One row band of [`warp_grid_gpu_with`], on one device: rows
/// `y_offset .. y_offset + rows` of a `width` x `height` grid, returned as
/// `width * rows` values per output.
///
/// The building block [`warp_grid_gpu_split`] dispatches concurrently, and
/// exposed on its own so the band arithmetic can be verified against the
/// whole-grid result on a *single* device, where the two are required to be
/// bit-identical.
#[allow(clippy::too_many_arguments)]
pub fn warp_band_gpu_with(
    gpu: &GpuDevice,
    width: u32,
    height: u32,
    y_offset: u32,
    rows: u32,
    seed: i32,
    wf: f32,
    amp: f32,
    world: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    on_grid(gpu, width, height, || {
        let ctx = init_gpu_warp_with(gpu);
        dispatch_gpu_warp_band(&ctx, width, height, y_offset, rows, seed, wf, amp, world)
    })
}

/// One device's share of a [`warp_grid_gpu_split`] call: which device, which
/// rows, and the disjoint slices of the final buffers it writes into.
struct WarpBandJob<'a> {
    gpu: &'a GpuDevice,
    y_offset: u32,
    rows: u32,
    out_x: &'a mut [f32],
    out_y: &'a mut [f32],
}

/// The `split tiles` multi-GPU mode, for the one stage where a partition is
/// exact (`DCC_SHELL_SPEC.md` §2.5, `GUI_GAP_REGISTER.md` PR-02).
///
/// **Why warp and not another stage.** Splitting a grid across devices is
/// only sound where a cell's output depends on nothing outside its own
/// band. Auditing this pipeline's GPU stages against that test:
///
/// | Stage | Splittable |
/// |---|---|
/// | `gpu_warp` | **yes** — a pure function of `(x, y, seed)`; no input buffers, no neighbour reads at all |
/// | `gpu_heterogeneity`, `gpu_height`, `gpu_resistance` | per-cell, but every one reads several full input fields, so each band would re-upload data it does not use |
/// | `gpu_gauss_blur` | no — a radius-wide halo, and `blur_r * 3` at map scale is a large fraction of the grid |
/// | `gpu_jfa_plates` | no — jump flooding reads at ever-halving strides across the whole grid |
/// | `gpu_flow` | no — pointer doubling walks a receiver forest that spans the grid by construction |
/// | `gpu_weather` | no — advection carries moisture across the whole domain |
///
/// So warp is not the *convenient* choice, it is the only stage in the
/// current pipeline where this mode is a real partition rather than an
/// approximation, and this function says so rather than implying the mode
/// covers generation as a whole.
///
/// **What determinism this keeps, and what it does not.** On one device,
/// a band computed alone is bit-identical to the same rows computed with
/// the whole grid — the kernel reads nothing but its own coordinates. Across
/// *different* devices the ordinary GPU-vs-GPU caveat applies (two shader
/// compilers may contract multiply-adds differently), so a world generated
/// with a given device set is reproducible on that same set, and may differ
/// in the last bits from the same seed on a different set. That is the same
/// class of difference `DECISIONS.md` §7a already accepts between the CPU
/// and GPU paths, now one level finer; nothing about the `use_gpu = false`
/// path is affected.
///
/// Bands are sized by [`split_rows`] from [`set_weights`] and dispatched
/// concurrently, one thread per device — `wgpu`'s `Device`/`Queue` are
/// `Send + Sync`, and each band's readback blocks its own thread, so
/// without threads the devices would simply run one after another.
pub fn warp_grid_gpu_split(
    set: &GpuDeviceSet,
    width: u32,
    height: u32,
    seed: i32,
    wf: f32,
    amp: f32,
    world: bool,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let devices = set.devices();
    let bands = split_rows(height, &set_weights(set));
    let n = (width as usize) * (height as usize);
    let mut out_x = vec![0f32; n];
    let mut out_y = vec![0f32; n];

    // Hand each thread a disjoint `&mut` slice of the final buffers, so a
    // band's readback lands where it belongs with no concatenation pass.
    // `split_at_mut` in a loop is what proves disjointness to the borrow
    // checker; nothing here needs a lock, and nothing needs `unsafe`.
    let mut rest_x = out_x.as_mut_slice();
    let mut rest_y = out_y.as_mut_slice();
    let mut jobs: Vec<WarpBandJob<'_>> = Vec::with_capacity(devices.len());
    for (gpu, &(y0, rows)) in devices.iter().zip(bands.iter()) {
        let take = (width as usize) * (rows as usize);
        let (mine_x, tail_x) = rest_x.split_at_mut(take);
        let (mine_y, tail_y) = rest_y.split_at_mut(take);
        rest_x = tail_x;
        rest_y = tail_y;
        jobs.push(WarpBandJob { gpu, y_offset: y0, rows, out_x: mine_x, out_y: mine_y });
    }

    // One band failing is the whole split failing: the bands that did land are
    // a partial grid, and a partial grid is not an answer. `None` here, and
    // the caller runs the CPU warp over the whole thing.
    let every_band_landed = std::thread::scope(|s| {
        let handles: Vec<_> = jobs
            .into_iter()
            .filter(|job| job.rows != 0)
            .map(|job| {
                s.spawn(move || {
                    let WarpBandJob { gpu, y_offset, rows, out_x, out_y } = job;
                    on_grid(gpu, width, height, || {
                        let ctx = init_gpu_warp_with(gpu);
                        dispatch_gpu_warp_band_into(&ctx, width, height, y_offset, rows, seed, wf, amp, world, out_x, out_y)
                    })
                    .is_some()
                })
            })
            .collect();
        // Collected, not short-circuited: every thread is joined before the
        // verdict, so a later band's failure is recorded too.
        handles.into_iter().map(|h| h.join().unwrap_or(false)).collect::<Vec<bool>>().into_iter().all(|ok| ok)
    });

    every_band_landed.then_some((out_x, out_y))
}

/// Context-reusing sibling of the deleted milestone-6 `heterogeneity_grid_gpu`
/// (see the milestone-6 header comment above) -- crustal heterogeneity's
/// pre-normalize value (`compute_heterogeneity`'s GPU sibling, milestone 2).
/// The caller must still run the CPU max-reduce normalize pass on the
/// result -- this kernel only computes the raw per-cell value, matching
/// `compute_heterogeneity`'s own two-phase shape (loop, then a separate
/// normalize pass over the whole field).
/// `world`/`p_x`: `OUTSTANDING_WORK.md` §2.6's world-wrap addition --
/// `world=true` runs the periodic (`pfbm`-equivalent) branch with period
/// `p_x`, matching `compute_heterogeneity`'s own `oct = round(hf).max(2)`
/// passed as `pfbm`'s period argument. Caller-supplied rather than derived
/// here, since `scale` alone (`hf / width`) does not recover `hf` exactly.
#[allow(clippy::too_many_arguments)]
pub fn heterogeneity_grid_gpu_with(
    gpu: &GpuDevice,
    width: u32,
    height: u32,
    hetero_seed: i32,
    scale: f32,
    world: bool,
    p_x: i32,
    age: &[f32],
    warp_x: &[f32],
    warp_y: &[f32],
) -> Option<Vec<f32>> {
    on_grid(gpu, width, height, || {
        let ctx = init_gpu_heterogeneity_with(gpu);
        dispatch_gpu_heterogeneity(&ctx, width, height, hetero_seed, scale, world, p_x, age, warp_x, warp_y)
    })
}

/// Context-reusing sibling of the deleted milestone-6 `gauss_blur_grid_gpu`
/// (see the milestone-6 header comment above) -- `gauss_blur`'s GPU sibling
/// (milestone 4), used for both `base_field` and, via the caller wrapping
/// `compute_flexure`'s own thin-blur logic, `flexure_field`.
pub fn gauss_blur_grid_gpu_with(
    gpu: &GpuDevice,
    src: &[f32],
    radius: f64,
    width: u32,
    height: u32,
    wrap_x: bool,
) -> Option<Vec<f32>> {
    let cells = u64::from(width) * u64::from(height);
    on_grid(gpu, width, height, || {
        let ctx = init_gpu_gauss_blur_with(gpu);
        let mut out = dispatch_gpu_gauss_blur(&ctx, src, radius, width, height, wrap_x)?;
        let injected = apply_injected_fault(width, height, &mut out);
        vet(gpu, cells, "gaussian blur", injected, || blur_output_plausible(src, &out))?;
        Some(out)
    })
}

/// `passes` rounds of `gpu_thermal.wgsl`, ping-ponged between two storage
/// buffers inside ONE encoder and ONE submit -- the blur's own multi-pass
/// shape, so there is no CPU round-trip between passes and the only readback
/// is the final field. Each pass reads the whole frozen field and writes a
/// fresh one, which is exactly `erode_thermal`'s own pass boundary (its
/// `delta` is built from the start-of-pass `fld` and applied after).
fn dispatch_gpu_thermal(ctx: &GpuContext, src: &[f32], width: u32, height: u32, passes: u32, talus: f32) -> Option<Vec<f32>> {
    let count = (width * height) as usize;
    assert_eq!(src.len(), count);
    if passes == 0 {
        return Some(src.to_vec());
    }
    let byte_len = (count * std::mem::size_of::<f32>()) as u64;
    ctx.pool.begin_grid(count as u64);
    let params = ThermalParams { width, height, talus, _pad: 0 };
    let params_buf = ctx.pool.init("thermal params", bytemuck::bytes_of(&params), Kind::Uniform);
    let buf_a = ctx.pool.init("thermal buf a", bytemuck::cast_slice(src), Kind::Storage);
    // Pooled, not cleared: pass 0 (`passes >= 1` here) writes every cell of
    // `b` before any later pass reads it.
    let buf_b = ctx.pool.empty("thermal buf b", byte_len, Kind::Storage);
    let staging_buf = ctx.pool.empty("thermal out (staging)", byte_len, Kind::Staging);
    let bind = |label: &str, input: &wgpu::Buffer, output: &wgpu::Buffer| {
        ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &ctx.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: input.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: output.as_entire_binding() },
            ],
        })
    };
    let bg_ab = bind("thermal bg a->b", &buf_a, &buf_b);
    let bg_ba = bind("thermal bg b->a", &buf_b, &buf_a);

    let mut encoder = ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("thermal encoder") });
    for k in 0..passes {
        let mut pass =
            encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("thermal pass"), timestamp_writes: None });
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, if k % 2 == 0 { &bg_ab } else { &bg_ba }, &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
    // An odd pass count ends in `b`, an even one back in `a`.
    let result = if passes % 2 == 1 { &buf_b } else { &buf_a };
    encoder.copy_buffer_to_buffer(result, 0, &staging_buf, 0, byte_len);
    ctx.queue.submit(Some(encoder.finish()));

    read_back_vec::<f32>(ctx, &staging_buf, count as u64)
}

/// GPU sibling of `cartalith_erosion::erode_thermal` (`OUTSTANDING_WORK.md`
/// §2.6): `passes` talus-relaxation passes over `src`, each clamped to `[0,1]`
/// as the CPU pass clamps. Returns the relaxed field, or `None` whenever the
/// device cannot take it (lost, below this grid, or a failed readback) -- the
/// caller then runs the CPU pass, `HARDWARE_ACCELERATION.md` §27.
///
/// **Not bit-identical to the CPU pass** (`DECISIONS.md` §7a): the CPU
/// scatter becomes a gather and f64 intermediates become f32 -- see
/// `gpu_thermal.wgsl`'s header. The measured deviation and the tolerance it
/// sets are in `cartalith-engine`'s `erode_op` tests. No `world` argument:
/// `erode_thermal` has none, and never wraps.
pub fn thermal_grid_gpu_with(gpu: &GpuDevice, src: &[f32], width: u32, height: u32, passes: u32, talus: f32) -> Option<Vec<f32>> {
    on_grid(gpu, width, height, || {
        // Same (uniform, read-only in, read-write out) signature as the blur,
        // so the layout is shared rather than restated.
        let ctx = build_pipeline_shared(gpu, SHADER_SRC_GPU_THERMAL, "gpu_thermal (f32, gather)", &BLUR_LAYOUT);
        dispatch_gpu_thermal(&ctx, src, width, height, passes, talus)
    })
}

/// What `compute_stress`'s boundary loop leaves behind, before its blurs:
/// the accumulated convergence and shear, the boundary mask and the
/// dominant boundary type per cell.
pub struct StressGather {
    pub raw: Vec<f32>,
    pub raw_s: Vec<f32>,
    pub boundary_mask: Vec<u8>,
    pub boundary_type: Vec<u8>,
}

/// `cartalith_terrain::compute_stress`'s boundary loop on the GPU, as a
/// gather (`gpu_stress.wgsl`'s header has the derivation). `pairs` is the
/// `n x n` table of `cartalith_terrain::stress_edge(plates[a], plates[b],
/// vel)` indexed `a * n + b`, `a` being the SCANNING cell's plate -- exactly
/// what the CPU loop computes per edge, tabulated once per pair.
///
/// `boundary_mask` and `boundary_type` are bit-identical to the CPU's: the
/// type pick ships `f32(mag)` plus the one bit that says whether rounding
/// went up, which decides the CPU's f64-vs-stored-f32 `>=` exactly. `raw` and
/// `raw_s` add `f32(c)` in f32 where the CPU adds the f64 `c` and rounds once
/// -- principled equivalence (`DECISIONS.md` §7a), measured in
/// `cartalith-engine`. `None` whenever the device cannot take the grid; the
/// caller runs the CPU loop, `HARDWARE_ACCELERATION.md` §27.
pub fn stress_gather_grid_gpu_with(
    gpu: &GpuDevice,
    width: u32,
    height: u32,
    world: bool,
    plate_id: &[u16],
    pairs: &[(f64, f64, f64, u8)],
) -> Option<StressGather> {
    let count = (width * height) as usize;
    assert_eq!(plate_id.len(), count);
    let n_plates = pairs.len().isqrt();
    assert_eq!(n_plates * n_plates, pairs.len(), "pairs must be a square plate x plate table");
    on_grid(gpu, width, height, || {
        let ctx = build_pipeline_shared(gpu, SHADER_SRC_GPU_STRESS, "gpu_stress (f32, gather)", &affordance::PLANAR_LAYOUT);
        let table: Vec<StressPair> = pairs
            .iter()
            .map(|&(c, s, mag, bt)| {
                let hi = mag as f32;
                StressPair { c: c as f32, s: s as f32, mag: hi, mag_below: u32::from(mag < f64::from(hi)), bt: u32::from(bt) }
            })
            .collect();
        let ids: Vec<u32> = plate_id.iter().map(|&p| u32::from(p)).collect();
        let params = StressParams { width, height, world: u32::from(world), n_plates: n_plates as u32 };
        ctx.pool.begin_grid(count as u64);
        let params_buf = ctx.pool.init("stress params", bytemuck::bytes_of(&params), Kind::Uniform);
        let ids_buf = ctx.pool.init("stress plate ids", bytemuck::cast_slice(&ids), Kind::Storage);
        let pairs_buf = ctx.pool.init("stress pair table", bytemuck::cast_slice(&table), Kind::Storage);
        let out_len = (3 * count * std::mem::size_of::<u32>()) as u64;
        // Pooled, not cleared: every cell writes its word in all three planes.
        let out_buf = ctx.pool.empty("stress out", out_len, Kind::Storage);
        let staging_buf = ctx.pool.empty("stress out (staging)", out_len, Kind::Staging);
        let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stress bg"),
            layout: &ctx.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: params_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: ids_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: pairs_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: out_buf.as_entire_binding() },
            ],
        });
        let mut encoder = ctx.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("stress encoder") });
        {
            let mut pass =
                encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("stress pass"), timestamp_writes: None });
            pass.set_pipeline(&ctx.pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
        encoder.copy_buffer_to_buffer(&out_buf, 0, &staging_buf, 0, out_len);
        ctx.queue.submit(Some(encoder.finish()));
        let out = read_back_vec::<u32>(&ctx, &staging_buf, count as u64)?;
        let (raw, rest) = out.split_at(count);
        let (raw_s, meta) = rest.split_at(count);
        Some(StressGather {
            raw: raw.iter().map(|&b| f32::from_bits(b)).collect(),
            raw_s: raw_s.iter().map(|&b| f32::from_bits(b)).collect(),
            boundary_mask: meta.iter().map(|&m| (m & 0xff) as u8).collect(),
            boundary_type: meta.iter().map(|&m| (m >> 8) as u8).collect(),
        })
    })
}

/// Context-reusing sibling of the deleted milestone-6 `assign_plates_grid_gpu`
/// (see the milestone-6 header comment above) -- plate assignment via JFA
/// (`assign_plates`'s GPU sibling, milestone 5). **Not a port of the CPU
/// function** -- the GPU path is double-buffered (frozen-read/separate-write
/// per pass), while the CPU function mutates in-place mid-scan; milestone
/// 5's own verification found the GPU variant is actually *more* accurate
/// against brute-force ground truth, not just different. Returns plate
/// indices as `i32`, matching `dispatch_gpu_assign_plates`'s own output
/// type (the caller casts to `usize` as `assign_plates`'s own return type
/// requires, after checking for `-1`/unassigned cells the same way the CPU
/// path's callers already must). `world` wraps the x axis, as
/// `assign_plates`' own `world` does.
#[allow(clippy::too_many_arguments)]
pub fn assign_plates_grid_gpu_with(
    gpu: &GpuDevice,
    width: u32,
    height: u32,
    plate_x: &[f32],
    plate_y: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    world: bool,
) -> Option<Vec<i32>> {
    let cells = u64::from(width) * u64::from(height);
    on_grid(gpu, width, height, || {
        let ctx = init_gpu_jfa_plates_with(gpu);
        let mut ids = dispatch_gpu_assign_plates(&ctx, width, height, plate_x, plate_y, warp_x, warp_y, world)?;
        let injected = apply_injected_fault(width, height, &mut ids);
        // The readback "succeeded"; that proves nothing (see `vet`).
        vet(gpu, cells, "plate assignment", injected, || {
            plate_ids_plausible(&ids, width, height, plate_x, plate_y, warp_x, warp_y, world)
        })?;
        Some(ids)
    })
}

// -- Result vetting: a readback that succeeds is not a result that is right ---
//
// **The defect (`PERFORMANCE_BENCHMARKS.md` §13.6, reproduced 2026-11-16).** At
// 16 384 x 8 192 on the 9800X3D's integrated Radeon, the plate-assignment
// dispatch returned `Ok` from `map_async` with NO device-lost message and a
// buffer in which every cell was plate 0: 126.8 M of 134.2 M cells differed from
// the CPU's, one distinct id in the whole grid. The driver had dropped the work
// (a watchdog reset or a silently failed submit) and handed back the zeros of a
// buffer it never wrote. [`read_back`] cannot see that -- the map is healthy --
// and the engine's only check (`0 <= id < plates`) passes, because 0 is a valid
// plate. The world that followed was plausible, wrong, and 3x quicker to
// generate (fewer boundaries, so less tectonic work), which is how it was found.
//
// The rule these functions enforce: **a GPU stage's output is evidence only
// once it has been shown to be the stage's output.** Each check is cheap (no
// stage is recomputed) and is sound in one direction only -- it rejects output
// that no correct run can produce, and a rejected run costs a CPU recompute,
// never a wrong world. A rejection records the size against the adapter
// ([`multi::note_readback_failure`], which the Preferences GPU row reads) and
// marks the device lost, exactly as a failed readback does.

/// Grid sizes at which a test has asked every vetted dispatch to hand back a
/// corrupted result ([`inject_zeroed_readback`]). Keyed on the exact grid so a
/// test that injects at 97x53 cannot disturb a parallel test at another size.
static INJECTED_ZEROED: std::sync::Mutex<Vec<(u32, u32)>> = std::sync::Mutex::new(Vec::new());

/// Test hook: make the next vetted dispatches **on a `width` x `height` grid**
/// return all zeros, as the integrated Radeon did at 16k. Returns a guard that
/// removes the injection when dropped. Public (and `doc(hidden)`) only because
/// the engine's CPU-fallback test lives in another crate; production code never
/// calls it, and the list it consults is empty in a shipped run.
#[doc(hidden)]
#[must_use]
pub fn inject_zeroed_readback(width: u32, height: u32) -> ZeroedReadbackGuard {
    if let Ok(mut v) = INJECTED_ZEROED.lock() {
        v.push((width, height));
    }
    ZeroedReadbackGuard { width, height }
}

/// Removes one [`inject_zeroed_readback`] entry on drop.
#[doc(hidden)]
pub struct ZeroedReadbackGuard {
    width: u32,
    height: u32,
}

impl Drop for ZeroedReadbackGuard {
    /// Removes this guard's (width, height) entry, so the injection ends when the guard goes out of scope even if the test panics.
    fn drop(&mut self) {
        if let Ok(mut v) = INJECTED_ZEROED.lock()
            && let Some(i) = v.iter().position(|&g| g == (self.width, self.height))
        {
            v.remove(i);
        }
    }
}

/// Zero `out` when a test injected a fault for this grid (see
/// [`inject_zeroed_readback`]) and say whether it did; otherwise one empty-list
/// lock and nothing else.
fn apply_injected_fault<T: Default + Copy>(width: u32, height: u32, out: &mut [T]) -> bool {
    let hit = INJECTED_ZEROED.lock().is_ok_and(|v| v.contains(&(width, height)));
    if hit {
        out.fill(T::default());
    }
    hit
}

/// Run `plausible`; if it says the output is impossible, print why, record the
/// size against the adapter, mark the device lost and return `None` so the
/// caller falls back to the CPU. Also refuses a result produced on a device
/// whose lost callback fired during or just after the dispatch (the callback
/// can arrive after the map completes).
///
/// `injected` is true only for a test's [`inject_zeroed_readback`]: the result
/// is still refused, but the two process-wide side effects (the size ban and
/// the lost flag, both shared with every concurrently running GPU test) are
/// skipped so one test's simulated fault cannot switch the GPU off for the
/// others.
fn vet(ctx: &impl DispatchDevice, cells: u64, what: &str, injected: bool, plausible: impl FnOnce() -> bool) -> Option<()> {
    let lost = ctx.lost().load(std::sync::atomic::Ordering::Relaxed);
    if !lost && plausible() {
        return Some(());
    }
    if injected {
        eprintln!("cartalith-gpu: {what} result rejected (injected zeroed readback) -- falling back to CPU");
        return None;
    }
    let (name, vendor, backend) = ctx.identity();
    eprintln!(
        "cartalith-gpu: {what} on {name} at {cells} cells returned {} -- discarding it, this device is done for \
         this run; falling back to CPU (HARDWARE_ACCELERATION.md §27)",
        if lost { "after the device was reported lost" } else { "output no correct run can produce" }
    );
    multi::note_readback_failure(name, vendor, backend, cells);
    ctx.lost().store(true, std::sync::atomic::Ordering::Relaxed);
    None
}

/// Whether `ids` can be a plate assignment of this grid. Three tests, each one
/// sound in a single direction (a correct dispatch always passes):
/// 1. length is `width*height` and every id is in `0..plates`;
/// 2. every plate's own home cell holds that plate (the JFA seeds it at
///    distance 0 and a strict `<` never overwrites it; where two plates share
///    a cell the later one wins, as in the seeding loop). This alone rejects an
///    all-zero grid whenever there are two plates;
/// 3. on [`PLATE_SAMPLE`] cells spread evenly over the grid, the assigned
///    plate's warped distance is within 25% (plus 4 cells squared) of the true
///    nearest plate's. Jump flooding is approximate -- 30 of 134 M cells differ
///    from the CPU's own jump flood -- so a few misses are allowed (5% of the
///    sample); a stale, shifted or zeroed grid misses on most.
///
/// The 25% / 4 / 5% figures are labelled judgements, not measurements: wide
/// enough that the approximate flood never trips them (measured 17 of 8.4 M
/// cells differing at 4096, 8 of 33.6 M at 8192), tight enough that a grid of
/// one plate id fails 13 of 14 plates' worth of samples.
#[allow(clippy::too_many_arguments)]
fn plate_ids_plausible(
    ids: &[i32],
    width: u32,
    height: u32,
    plate_x: &[f32],
    plate_y: &[f32],
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    world: bool,
) -> bool {
    let (w, h) = (width as usize, height as usize);
    let np = plate_x.len();
    if ids.len() != w * h || ids.iter().any(|&id| id < 0 || id as usize >= np) {
        return false;
    }
    // Home cells, last writer wins (the kernel's seeding order).
    let mut home: std::collections::HashMap<usize, i32> = std::collections::HashMap::new();
    for (p, (&px, &py)) in plate_x.iter().zip(plate_y).enumerate() {
        let cx = px as i32;
        if cx < 0 || cx >= width as i32 {
            continue;
        }
        let cy = (py as i32).clamp(0, height as i32 - 1) as usize;
        home.insert(cy * w + cx as usize, p as i32);
    }
    if home.iter().any(|(&cell, &p)| ids[cell] != p) {
        return false;
    }
    // Sampled near-optimality. The stride is odd so rows and columns both vary.
    let n = w * h;
    let stride = (n / PLATE_SAMPLE).max(1) | 1;
    let d2 = |cell: usize, p: usize| -> f64 {
        let (x, y) = ((cell % w) as f64, (cell / w) as f64);
        let ax = x + warp_x.map_or(0.0, |v| f64::from(v[cell]));
        let ay = y + warp_y.map_or(0.0, |v| f64::from(v[cell]));
        let mut dx = ax - f64::from(plate_x[p]);
        if world {
            dx -= (dx / w as f64).round() * w as f64;
        }
        let dy = ay - f64::from(plate_y[p]);
        dx * dx + dy * dy
    };
    let (mut sampled, mut bad) = (0usize, 0usize);
    let mut cell = 0usize;
    while cell < n {
        let best = (0..np).map(|p| d2(cell, p)).fold(f64::INFINITY, f64::min);
        if d2(cell, ids[cell] as usize) > best * 1.25 + 4.0 {
            bad += 1;
        }
        sampled += 1;
        cell += stride;
    }
    bad * 20 <= sampled
}

/// How many cells [`plate_ids_plausible`] spot-checks against the exact nearest
/// plate. Each costs `plates` distance evaluations, so 4096 is microseconds;
/// the figure is a labelled judgement (enough that a 5% tolerance means
/// something, few enough to be free beside a 134 M-cell dispatch).
const PLATE_SAMPLE: usize = 4096;

/// Whether `out` can be the blur of `src`: same length, finite, inside the
/// input's range (a box average cannot leave it; the slack is f32 rounding),
/// and not constant unless the input is. Rejects the all-zero readback of a
/// dropped dispatch whenever the input is not itself all zero, and cannot
/// reject a correct blur.
fn blur_output_plausible(src: &[f32], out: &[f32]) -> bool {
    if out.len() != src.len() || src.is_empty() {
        return out.len() == src.len();
    }
    let range = |v: &[f32]| v.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &x| (lo.min(x), hi.max(x)));
    if out.iter().any(|x| !x.is_finite()) {
        return false;
    }
    let (slo, shi) = range(src);
    let (olo, ohi) = range(out);
    let slack = 1e-4 * (shi - slo).abs().max(f32::EPSILON) + 1e-6;
    olo >= slo - slack && ohi <= shi + slack && (shi == slo || ohi > olo)
}

/// `HARDWARE_ACCELERATION.md` §9's self-test, made concrete: run the real
/// kernel on a small known grid, compare against the CPU reference within
/// [`F32_TOLERANCE`]. This *is* the correctness gate -- [`vnoise_grid`]
/// refuses the GPU path unless this returns `true`.
pub fn self_test(ctx: &GpuContext) -> bool {
    const W: u32 = 8; // small enough to run every session's self-test cheaply
    const H: u32 = 8; // matches W: the gate grid is square
    const SEED: i32 = 12345; // arbitrary fixed seed -- only determinism across the two paths matters here, not the seed's value
    const SCALE: f32 = 0.37; // fractional coords -- exercises interpolation, not just lattice points

    // A device that cannot even read back an 8x8 grid fails the gate, which
    // is exactly what a self-test is for.
    let Some(gpu) = dispatch_gpu(ctx, W, H, SEED, SCALE) else {
        return false;
    };
    let cpu = vnoise_grid_cpu(W, H, SEED, SCALE);

    gpu.iter().zip(cpu.iter()).all(|(g, c)| ((*g as f64) - (*c as f64)).abs() <= F32_TOLERANCE)
}

/// Result of a [`vnoise_grid`] call: the values, which path produced them,
/// and (when GPU was attempted) how long each stage took -- this pilot's
/// actual deliverable is these numbers, not the values themselves
/// (`GPU_COMPUTE_PILOT_SCOPE.md` item 5).
pub struct VnoiseResult {
    pub values: Vec<f32>,
    pub path: ComputePath,
    pub gpu_dispatch_and_readback: Option<std::time::Duration>,
    pub cpu_duration: std::time::Duration,
}

/// The one public entry point a caller actually wants: try GPU (gated by
/// [`self_test`]), fall back to CPU on any failure --
/// `HARDWARE_ACCELERATION.md` §27 (GPU failure must never crash the
/// application, must transition to CPU) and §8 (CPU is the reference
/// implementation, always correct, always available).
pub fn vnoise_grid(ctx: Option<&GpuContext>, width: u32, height: u32, seed: i32, scale: f32) -> VnoiseResult {
    if let Some(ctx) = ctx
        && self_test(ctx)
    {
        let t0 = Instant::now();
        // A failed readback falls THROUGH to the CPU path below rather than
        // returning -- §27's "transition to CPU", and the reported
        // `ComputePath` stays honest about which path produced the values.
        if let Some(values) = dispatch_gpu(ctx, width, height, seed, scale) {
            let gpu_time = t0.elapsed();
            let t1 = Instant::now();
            let _ = vnoise_grid_cpu(width, height, seed, scale); // for the honest side-by-side timing below
            let cpu_time = t1.elapsed();
            return VnoiseResult {
                values,
                path: ComputePath::Gpu,
                gpu_dispatch_and_readback: Some(gpu_time),
                cpu_duration: cpu_time,
            };
        }
    }
    let t0 = Instant::now();
    let values = vnoise_grid_cpu(width, height, seed, scale);
    let cpu_time = t0.elapsed();
    VnoiseResult { values, path: ComputePath::Cpu, gpu_dispatch_and_readback: None, cpu_duration: cpu_time }
}

/// This crate's whole GPU/CPU-parity contract lives here: every
/// `dispatch_gpu_*` kernel above is exercised against its CPU twin at a real
/// field size, plus a determinism check (same inputs, same seed, twice) and,
/// for the wired kernels, a `measured_*` timing test that prints a median
/// (see the "quote a timing" preflight rule in root `MISTAKES.md`). Helper
/// fns (`try_gpu*`, `assert_finite_and_bounded`, `argv`,
/// `weather_test_field_and_params`) do not themselves carry `#[test]` and are
/// documented individually below.
#[cfg(test)]
#[allow(clippy::excessive_precision)] // milestone 7's weather test reuses a real f32 fixture verbatim, matching cartalith-climate's own golden_parity_weather.rs convention
mod tests {
    use super::*;

    // -- Readback shims --------------------------------------------------
    //
    // Every `dispatch_gpu_*` returns `Option` now, because the shipped path
    // has to fall back to CPU when a device cannot complete a readback. A
    // *test* must do the opposite: a readback failure here means the kernel
    // under test never ran, and silently comparing nothing against nothing is
    // exactly the "silently-empty golden output" failure this project has
    // already been bitten by four times (root `CLAUDE.md`). These same-named
    // wrappers shadow the glob import above (an item in the module wins over
    // a glob), so each test body reads unchanged and any failure is loud.
    macro_rules! unwrapping_dispatch {
        ($name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty) => {
            #[allow(clippy::too_many_arguments)]
            fn $name($($arg: $ty),*) -> $ret {
                super::$name($($arg),*).expect(concat!(stringify!($name), ": GPU readback failed in a test"))
            }
        };
    }
    unwrapping_dispatch!(dispatch_gpu(ctx: &GpuContext, width: u32, height: u32, seed: i32, scale: f32) -> Vec<f32>);
    unwrapping_dispatch!(dispatch_gpu_warp(ctx: &GpuContext, width: u32, height: u32, seed: i32, wf: f32, amp: f32, world: bool) -> (Vec<f32>, Vec<f32>));
    unwrapping_dispatch!(dispatch_gpu_heterogeneity(ctx: &GpuContext, width: u32, height: u32, hetero_seed: i32, scale: f32, world: bool, p_x: i32, age: &[f32], warp_x: &[f32], warp_y: &[f32]) -> Vec<f32>);
    unwrapping_dispatch!(dispatch_gpu_height(ctx: &GpuContext, width: u32, height: u32, seed: i32, nf: f32, a: f32, b: f32, age_inf: f32, fwt: f32, hwt: f32, ridged: bool, has_oro: bool, base_field: &[f32], stress: &[f32], flex: &[f32], hetero: &[f32], age: &[f32], warp_x: &[f32], warp_y: &[f32], oro: &[f32]) -> Vec<f32>);
    unwrapping_dispatch!(dispatch_gpu_gauss_blur(ctx: &GpuBlurContext, src: &[f32], radius: f64, width: u32, height: u32, wrap_x: bool) -> Vec<f32>);
    unwrapping_dispatch!(dispatch_gpu_resistance(ctx: &GpuContext, width: u32, height: u32, plate_id: &[u32], age: &[f32], crustal_per_plate: &[f32]) -> Vec<f32>);
    unwrapping_dispatch!(dispatch_gpu_assign_plates(ctx: &GpuContext, width: u32, height: u32, plate_x: &[f32], plate_y: &[f32], warp_x: Option<&[f32]>, warp_y: Option<&[f32]>, world: bool) -> Vec<i32>);
    unwrapping_dispatch!(dispatch_gpu_flow(ctx: &GpuFlowContext, gw: usize, gh: usize, field: &[f32], rain: Option<&[f32]>, use_rain: bool, world: bool) -> GpuFlowResult);

    /// Shared setup for the `vnoise` pilot kernel's tests: `None` on any
    /// device-init failure, so a caller can `eprintln!` a skip line and
    /// `return` early rather than panic on a machine with no usable adapter.
    fn try_gpu() -> Option<GpuContext> {
        init_gpu().ok()
    }

    /// Protects: this session's real hardware can open a wgpu adapter at
    /// all -- every other test in this module is a no-op skip if this one
    /// fails, so it is the load-bearing "is there a GPU here" check.
    #[test]
    fn gpu_context_creates_on_this_hardware() {
        let ctx = try_gpu();
        assert!(ctx.is_some(), "expected a usable wgpu adapter on this session's real hardware");
        let ctx = ctx.unwrap();
        eprintln!(
            "adapter: {} vendor={:#x} backend={:?} device_type={:?}",
            ctx.adapter_name, ctx.adapter_vendor, ctx.adapter_backend, ctx.device_type
        );
    }

    /// Protects: ruling Y (`LARGE_ITEM_RULINGS.md`, 2026-09-21): the `set_device_lost_callback`
    /// registered in `request_gpu_device_from` really does flip the shared
    /// `lost` flag when `wgpu` reports the device gone -- not merely "the
    /// callback compiles and is never proven to run".
    ///
    /// `wgpu`'s own device-loss test surface has no hook to simulate a
    /// driver-level reset (the actual `forward_plus`/Vulkan loss this
    /// project has already measured, `HARDWARE_ACCELERATION.md`) from a
    /// unit test on any machine, real GPU or not -- there is no fault to
    /// inject from here. But `Device::destroy()` is real, public `wgpu` API
    /// documented to report `DeviceLostReason::Destroyed` through exactly
    /// this callback (confirmed by reading `wgpu-core`'s own
    /// `device_destroy`/`Device::maintain`, not assumed from the docs
    /// alone: destroy marks the device invalid, and the closure fires once
    /// its queue is next observed empty), so it is a real signal from `wgpu`
    /// itself, not a value this test pokes in by hand the way
    /// `multi.rs`'s `init_gpu_device_set_reuses_a_healthy_device_and_drops_a_lost_one`
    /// has to. This is the one end of that chain this test proves; the other
    /// end (the cache's reaction) is that one's job.
    #[test]
    fn device_lost_callback_flips_the_shared_flag() {
        // Protects: Ruling Y -- `set_device_lost_callback` really flips the
        // shared `lost` flag when `wgpu` reports the device gone (proven via
        // a real `Device::destroy()`, not a hand-poked value).
        let Ok(gpu) = init_gpu_shared_device() else {
            eprintln!("no GPU available on this run -- skipping (needs a real adapter to destroy)");
            return;
        };
        assert!(!gpu.lost.load(std::sync::atomic::Ordering::Relaxed), "a freshly opened device must not start lost");

        gpu.device.destroy();
        // The lost closure fires once the device's queue is observed empty
        // (`wgpu-core`'s `Device::maintain`), which a poll drives -- the
        // same call `read_back` already makes to wait out a real dispatch.
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());

        assert!(
            gpu.lost.load(std::sync::atomic::Ordering::Relaxed),
            "destroy() must reach the registered set_device_lost_callback and flip the shared flag"
        );
    }

    /// Protects: this is the pilot's actual correctness gate (`GPU_COMPUTE_PILOT_SCOPE.md`
    /// "Done means" #2) -- not a smoke test to skip if inconvenient.
    #[test]
    fn gpu_self_test_result_is_reported_honestly() {
        // Protects: `GPU_COMPUTE_PILOT_SCOPE.md` "Done means" #2 -- the
        // self-test runs on real hardware and its pass/fail is reported
        // honestly, not skipped as inconvenient.
        let Some(ctx) = try_gpu() else {
            eprintln!("no GPU available on this run -- self-test not applicable, CPU fallback covers this case (see gpu_fallback_path_matches_cpu_reference)");
            return;
        };
        let passed = self_test(&ctx);
        eprintln!("GPU self-test (f32 kernel vs f64 CPU reference, tol={F32_TOLERANCE}): {}", if passed { "PASS" } else { "FAIL" });
        // Deliberately not asserted here -- see f32_hash_diverges_from_cpu_reference
        // for the documented, expected-to-fail comparison and why.
    }

    /// Protects: `GPU_COMPUTE_PILOT_SCOPE.md` "Done means" #3: the real correctness
    /// question, at a real field size, checked by an actual test.
    #[test]
    fn f32_hash_diverges_from_cpu_reference() {
        // Protects: `GPU_COMPUTE_PILOT_SCOPE.md` "Done means" #3 -- the
        // pilot kernel's f32-vs-f64 divergence at a real field size is
        // measured and printed, the pilot's documented headline finding.
        let Some(ctx) = try_gpu() else {
            eprintln!("no GPU available -- skipping (documented finding requires real hardware)");
            return;
        };
        let w = 128u32;
        let h = 128u32;
        let seed = 24601;
        let scale = 0.05f32;
        let gpu = dispatch_gpu(&ctx, w, h, seed, scale);
        let cpu = vnoise_grid_cpu(w, h, seed, scale);
        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > F32_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "f32 GPU vs f64 CPU at {w}x{h}: {mismatches}/{} cells exceed tol={F32_TOLERANCE}, max_abs_diff={max_abs_diff}",
            w * h
        );
        // This is the pilot's headline finding: documented as an expected,
        // measured divergence, not asserted pass/fail either way here --
        // CHANGELOG.md records the actual numbers from this run.
    }

    /// Protects: `GPU_COMPUTE_PILOT_SCOPE.md` "Done means" #4: the CPU fallback path
    /// must be actually exercised, not merely present.
    #[test]
    fn gpu_fallback_path_matches_cpu_reference() {
        // Protects: `GPU_COMPUTE_PILOT_SCOPE.md` "Done means" #4 -- passing
        // `ctx = None` really takes the CPU path and reproduces the exact
        // golden-verified CPU result, not an approximation of it.
        let w = 32u32;
        let h = 32u32;
        let seed = 777;
        let scale = 0.1f32;
        // ctx = None forces the no-GPU branch regardless of real hardware.
        let result = vnoise_grid(None, w, h, seed, scale);
        assert_eq!(result.path, ComputePath::Cpu);
        let reference = vnoise_grid_cpu(w, h, seed, scale);
        assert_eq!(result.values, reference, "CPU fallback must produce the exact already-golden-verified CPU result");
    }

    /// Protects: `vnoise_grid_cpu` is a pure function of its arguments --
    /// two calls with identical seed/scale/size produce byte-identical
    /// output. The CPU path is the fallback every session can reach, so
    /// its determinism cannot depend on hardware or GPU availability.
    #[test]
    fn cpu_path_is_deterministic() {
        let a = vnoise_grid_cpu(16, 16, 42, 0.2);
        let b = vnoise_grid_cpu(16, 16, 42, 0.2);
        assert_eq!(a, b);
    }

    /// Protects: `GPU_COMPUTE_PILOT_SCOPE.md` item 5 / "Done means" #5: real measured
    /// numbers, independent of whether this particular kernel is
    /// correctness-viable (it isn't, see `f32_hash_diverges_from_cpu_reference`)
    /// -- dispatch/readback overhead characteristics are still real data
    /// about this hardware, useful for judging future GPU-compute
    /// candidates that don't share `hash`'s f64-precision dependency.
    /// Uses `dispatch_gpu` directly (bypasses `self_test` gating) since
    /// this measures raw hardware/API overhead, not correctness.
    #[test]
    fn measured_gpu_vs_cpu_timing() {
        // Protects: `GPU_COMPUTE_PILOT_SCOPE.md` item 5 -- real dispatch/
        // readback overhead numbers for the pilot kernel across four field
        // sizes, printed honestly whether GPU wins or loses.
        let Some(ctx) = try_gpu() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        // Warm up: first dispatch pays one-time pipeline/driver JIT cost.
        let _ = dispatch_gpu(&ctx, 8, 8, 1, 0.5);
        let quote = timings_quotable("measured_gpu_vs_cpu_timing");
        if quote {
            eprintln!("vnoise pilot kernel {}", device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type));
        }

        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let seed = 24601;
            let scale = 0.02f32;
            let n = (w * h) as usize;

            let (gpu_t, gpu) = timed_for(quote, || dispatch_gpu(&ctx, w, h, seed, scale));
            let (cpu_t, cpu) = timed_for(quote, || vnoise_grid_cpu(w, h, seed, scale));

            assert_eq!(gpu.len(), n, "GPU field is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu.len(), n, "CPU field is the wrong length -- the call that was timed produced nothing usable");

            if quote {
                eprintln!(
                    "{w}x{h} ({n} cells): GPU dispatch+readback = {gpu_t}, CPU (single-thread) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    // ===================== GPU_LAYER_INTEGRATION_SCOPE.md milestone 1 =====================
    // The GPU-safe noise pair (`cartalith_noise::gpu_hash`/`gpu_vnoise` vs.
    // `SHADER_SRC_GPU_NOISE`) -- verified CPU vs. GPU directly, NOT against
    // the JS reference (`DECISIONS.md` §7a: this pair is a deliberate
    // redesign, not required to match JS at all).

    /// Shared setup for the GPU-safe noise pair's (`gpu_hash`/`gpu_vnoise`)
    /// tests -- same skip-on-`None` convention as [`try_gpu`], for the
    /// milestone-1 pipeline (`SHADER_SRC_GPU_NOISE`) rather than the pilot's
    /// non-portable `hash` kernel.
    fn try_gpu_safe_noise() -> Option<GpuContext> {
        init_gpu_safe_noise().ok()
    }

    /// Protects: this IS the milestone's correctness gate (`GPU_LAYER_INTEGRATION_
    /// SCOPE.md` "Done means": CPU/GPU verified identical or within a real
    /// tolerance) -- run at a real field size, not a toy grid, and asserted
    /// (unlike the old pilot's `f32_hash_diverges_from_cpu_reference`,
    /// which documented an *expected* failure -- this one is expected to
    /// pass, by design, and the test enforces that).
    #[test]
    fn gpu_safe_noise_matches_cpu_reference_at_real_field_size() {
        // Protects: milestone 1's correctness gate -- the GPU-safe noise
        // pair (`gpu_hash`/`gpu_vnoise`) matches its CPU twin within
        // GPU_SAFE_NOISE_TOLERANCE at a real 512x512 field, asserted (not
        // merely reported) because this pair is expected to pass by design.
        let Some(ctx) = try_gpu_safe_noise() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let w = 512u32;
        let h = 512u32;
        let seed = 24601;
        let scale = 0.05f32;
        let gpu = dispatch_gpu(&ctx, w, h, seed, scale);
        let cpu = gpu_safe_noise_grid_cpu(w, h, seed, scale);
        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > GPU_SAFE_NOISE_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu-safe noise, GPU vs CPU at {w}x{h}: {mismatches}/{} cells exceed tol={GPU_SAFE_NOISE_TOLERANCE}, max_abs_diff={max_abs_diff}",
            w * h
        );
        assert_eq!(mismatches, 0, "GPU-safe noise pair diverged from its own CPU counterpart -- see max_abs_diff above; this pair has no known precision-regime gap, so any divergence is a real bug to root-cause, not a tolerance to widen");
    }

    /// Protects: an 8x8 grid -- the same small size [`self_test`] itself
    /// uses for the pilot kernel -- passes the safe-noise pair's own
    /// tolerance, so the self-test-sized case is not a blind spot left
    /// uncovered by the real-field-size test above.
    #[test]
    fn gpu_safe_noise_self_test_passes() {
        let Some(ctx) = try_gpu_safe_noise() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        const W: u32 = 8; // small enough to run every session's self-test cheaply
        const H: u32 = 8; // matches W: the gate grid is square
        const SEED: i32 = 12345; // arbitrary fixed seed -- only cross-path agreement matters, not the seed's value
        const SCALE: f32 = 0.37; // fractional coords -- exercises interpolation, not just lattice points
        let gpu = dispatch_gpu(&ctx, W, H, SEED, SCALE);
        let cpu = gpu_safe_noise_grid_cpu(W, H, SEED, SCALE);
        let passed =
            gpu.iter().zip(cpu.iter()).all(|(g, c)| ((*g as f64) - (*c as f64)).abs() <= GPU_SAFE_NOISE_TOLERANCE);
        assert!(passed, "self-test grid: GPU-safe noise GPU output diverged from its CPU counterpart");
    }

    /// Protects: `gpu_safe_noise_grid_cpu` is a pure function of its
    /// arguments, same contract as `cpu_path_is_deterministic` above but
    /// for the safe-noise pair's own CPU twin.
    #[test]
    fn gpu_safe_noise_cpu_path_is_deterministic() {
        let a = gpu_safe_noise_grid_cpu(16, 16, 42, 0.2);
        let b = gpu_safe_noise_grid_cpu(16, 16, 42, 0.2);
        assert_eq!(a, b);
    }

    /// Protects: `GPU_LAYER_INTEGRATION_SCOPE.md` "Done means": the pilot's own
    /// numbers (4.46x at 512x512, up to 19.55x at 2048x2048) were measured
    /// against the non-portable `hash` kernel and are not confirmed for
    /// this new one -- re-measured here at the same sizes, same honest
    /// methodology (report a loss as legitimately as a win).
    #[test]
    fn measured_gpu_safe_noise_vs_cpu_timing() {
        // Protects: the GPU-safe noise pair's own timing, re-measured at the
        // pilot's sizes rather than assumed to inherit the (non-portable
        // `hash`-kernel) pilot numbers.
        let Some(ctx) = try_gpu_safe_noise() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        // Warm up: first dispatch pays one-time pipeline/driver JIT cost.
        let _ = dispatch_gpu(&ctx, 8, 8, 1, 0.5);
        let quote = timings_quotable("measured_gpu_safe_noise_vs_cpu_timing");
        if quote {
            eprintln!("gpu-safe noise {}", device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type));
        }

        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let seed = 24601;
            let scale = 0.02f32;
            let n = (w * h) as usize;

            let (gpu_t, gpu) = timed_for(quote, || dispatch_gpu(&ctx, w, h, seed, scale));
            let (cpu_t, cpu) = timed_for(quote, || gpu_safe_noise_grid_cpu(w, h, seed, scale));

            assert_eq!(gpu.len(), n, "GPU field is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu.len(), n, "CPU field is the wrong length -- the call that was timed produced nothing usable");
            // The timed output must also be right: parity with the CPU twin on the same input.
            assert_matches_cpu(&gpu, &cpu, GPU_SAFE_NOISE_TOLERANCE, &format!("gpu-safe noise {w}x{h}"));

            if quote {
                eprintln!(
                    "gpu-safe noise {w}x{h} ({n} cells): GPU dispatch+readback = {gpu_t}, CPU (single-thread) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    /// Protects: secondary pilot experiment: `wgpu::Features::SHADER_F64` is present
    /// on this adapter (confirmed -- see `CHANGELOG.md`), which raised the
    /// question of whether an `f64`-arithmetic WGSL kernel could reproduce
    /// the CPU reference exactly where the f32 kernel could not. It cannot
    /// be tried at all: naga (wgpu 30's WGSL front end) does not implement
    /// `enable f64;` -- its `EnableExtensions` type
    /// (`naga::front::wgsl::parse::directive::enable_extension`) lists
    /// `f16`/`wgpu_int16`/ray-tracing/mesh-shader extensions but no `f64`
    /// entry at all. The GPU and the `wgpu::Features` API both expose the
    /// capability; the WGSL shader language, as wgpu 30 compiles it, has
    /// no syntax to use it. This test captures that failure as data
    /// (`device.push_error_scope`/`pop_error_scope`, not a panic) rather
    /// than asserting a pass/fail on a path that was never reachable.
    /// (A raw-SPIR-V shader source could bypass WGSL entirely and use f64
    /// directly -- genuinely possible, but hand-authoring/generating SPIR-V
    /// is well outside `GPU_COMPUTE_PILOT_SCOPE.md`'s "port the formula"
    /// scope; flagged here as a real door, deliberately not opened.)
    #[test]
    fn f64_wgsl_is_not_implemented_by_naga_even_though_the_gpu_feature_exists() {
        // Protects: captures naga's rejection of WGSL `enable f64;` as data
        // (an error-scope pop, not a panic) so a future naga upgrade that
        // adds f64 support is discovered here rather than silently assumed
        // still absent.
        let instance = multi::compute_instance();
        let Ok(adapter) = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        })) else {
            eprintln!("no adapter -- skipping");
            return;
        };
        let supports_feature = adapter.features().contains(wgpu::Features::SHADER_F64);
        eprintln!("wgpu::Features::SHADER_F64 reported by adapter: {supports_feature}");
        if !supports_feature {
            eprintln!("this adapter doesn't even report the feature -- nothing further to test");
            return;
        }
        let Ok((device, _queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("f64 probe device"),
            required_features: wgpu::Features::SHADER_F64,
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        })) else {
            eprintln!("device request with SHADER_F64 failed -- skipping");
            return;
        };
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let _shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("f64 probe shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SRC_F64.into()),
        });
        let err = pollster::block_on(scope.pop());
        match err {
            Some(e) => eprintln!("confirmed: WGSL `enable f64;` rejected by naga -- {e}"),
            None => eprintln!(
                "unexpected: `enable f64;` was accepted -- naga's f64 support may have landed since this pilot was written, re-check its EnableExtensions list"
            ),
        }
    }

    // ===================== GPU_LAYER_INTEGRATION_SCOPE.md milestone 2 =====================
    // Domain warp + crustal heterogeneity on GPU. No JS-reference comparison
    // (there isn't one, per `DECISIONS.md` §7a/§7c) -- verified by GPU-side
    // determinism, statistical sanity, and (for warp) a written debug image.

    /// Shared setup for the domain-warp kernel's (`gpu_warp.wgsl`) tests --
    /// same skip-on-`None` convention as [`try_gpu`].
    fn try_gpu_warp() -> Option<GpuContext> {
        init_gpu_warp().ok()
    }

    /// Shared setup for the crustal-heterogeneity kernel's
    /// (`gpu_heterogeneity.wgsl`) tests -- same skip-on-`None` convention as
    /// [`try_gpu`].
    fn try_gpu_heterogeneity() -> Option<GpuContext> {
        init_gpu_heterogeneity().ok()
    }

    /// Shared statistical-sanity assertion for kernels with no JS reference
    /// to golden-match against (`DECISIONS.md` §7a/§7c): every value must be
    /// finite and fall in `[lo, hi]`, `what` naming the field in the panic
    /// message.
    fn assert_finite_and_bounded(values: &[f32], lo: f32, hi: f32, what: &str) {
        for &v in values {
            assert!(v.is_finite(), "{what}: found non-finite value {v}");
            assert!((lo..=hi).contains(&v), "{what}: value {v} out of expected range [{lo},{hi}]");
        }
    }

    /// Parity assertion shared by the timing tests, so a timed GPU dispatch is also checked
    /// for correctness: `gpu` and `cpu` (the same inputs through the GPU kernel and its CPU
    /// twin) must have equal length and agree in every cell within `tol`. Panics naming
    /// `what`, the worst difference and the mismatch count. It never inspects timing.
    fn assert_matches_cpu(gpu: &[f32], cpu: &[f32], tol: f64, what: &str) {
        assert_eq!(gpu.len(), cpu.len(), "{what}: GPU and CPU fields differ in length");
        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            // `!(d <= tol)` rather than `d > tol` so a NaN on either side counts as a mismatch.
            if !(d <= tol) {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        assert_eq!(
            mismatches, 0,
            "{what}: {mismatches}/{} cells exceed tol={tol}, max_abs_diff={max_abs_diff}",
            gpu.len()
        );
    }

    /// Protects: milestone 2's correctness gate for `gpu_warp.wgsl` -- GPU
    /// and CPU domain-warp fields agree within WARP_TOLERANCE at a real
    /// 512x512 size, and every output value is finite and in range.
    #[test]
    fn gpu_warp_matches_cpu_reference_at_real_field_size() {
        let Some(ctx) = try_gpu_warp() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let seed = 24601;
        let wf = 2.5 / w as f32;
        let amp = 40.0f32;
        let (gx, gy) = dispatch_gpu_warp(&ctx, w, h, seed, wf, amp, false);
        let (cx, cy) = gpu_warp_grid_cpu(w, h, seed, wf, amp, false);
        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gx.iter().chain(gy.iter()).zip(cx.iter().chain(cy.iter())) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > WARP_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_warp GPU vs CPU at {w}x{h}: {mismatches}/{} cells (both x,y) exceed tol={WARP_TOLERANCE}, max_abs_diff={max_abs_diff}",
            (w * h * 2)
        );
        assert_eq!(mismatches, 0, "gpu_warp GPU/CPU diverged beyond {WARP_TOLERANCE} -- see max_abs_diff above");
        assert_finite_and_bounded(&gx, -2.0 * amp, 2.0 * amp, "warp_x");
        assert_finite_and_bounded(&gy, -2.0 * amp, 2.0 * amp, "warp_y");
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.6 "World-wrap support for the milestone 1-5
    /// kernels": same shape as
    /// [`gpu_warp_matches_cpu_reference_at_real_field_size`], `world=true`.
    /// Same [`WARP_TOLERANCE`] as the non-world case -- the periodic branch
    /// runs the identical `gpu_pvnoise`/`gpu_pfbm` primitive on both sides
    /// (Rust and WGSL), so it carries no new precision-gap class beyond the
    /// two-nested-fbm-evaluations amplification the non-world case already
    /// measured and priced into that tolerance.
    #[test]
    fn gpu_warp_matches_cpu_reference_world_wrap() {
        // Protects: OUTSTANDING_WORK.md §2.6, world-wrap for gpu_warp -- GPU/
        // CPU agree with `world=true`, and the field actually tiles at the
        // p_x=3 period `compute_warp` hardcodes (not merely close in value).
        let Some(ctx) = try_gpu_warp() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let seed = 24601;
        let wf = 3.0 / w as f32; // world=true's own wf, matching compute_warp's `3.0/gw`
        let amp = 40.0f32;
        let (gx, gy) = dispatch_gpu_warp(&ctx, w, h, seed, wf, amp, true);
        let (cx, cy) = gpu_warp_grid_cpu(w, h, seed, wf, amp, true);
        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gx.iter().chain(gy.iter()).zip(cx.iter().chain(cy.iter())) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > WARP_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_warp (world=true) GPU vs CPU at {w}x{h}: {mismatches}/{} cells (both x,y) exceed tol={WARP_TOLERANCE}, max_abs_diff={max_abs_diff}",
            (w * h * 2)
        );
        assert_eq!(mismatches, 0, "gpu_warp (world=true) GPU/CPU diverged beyond {WARP_TOLERANCE} -- see max_abs_diff above");
        assert_finite_and_bounded(&gx, -2.0 * amp, 2.0 * amp, "warp_x (world)");
        assert_finite_and_bounded(&gy, -2.0 * amp, 2.0 * amp, "warp_y (world)");

        // The whole point of `world=true`: the field must actually tile on
        // a cylinder at the fixed p_x=3 period `compute_warp` hardcodes.
        // Sampled at x=0 vs x=3*(1/wf) grid-space, i.e. 3 full lattice
        // periods away in the pre-`wf`-scaled coordinate `compute_warp`
        // feeds pvnoise -- reproduced here via two independent GPU
        // dispatches at x-offset columns 0 and `3 * round(1/wf)`.
        let period_cols = (3.0 / wf).round() as u32;
        if period_cols > 0 && period_cols < w {
            let row = 10usize;
            let i0 = row * w as usize;
            let i1 = row * w as usize + period_cols as usize;
            if i1 < gx.len() {
                let d = (gx[i0] as f64 - gx[i1] as f64).abs();
                assert!(d < 1e-2, "gpu_warp world=true did not tile at its own p_x=3 period: {} vs {} (diff {d})", gx[i0], gx[i1]);
            }
        }
    }

    /// Protects: same seed/size/params dispatched twice on GPU produce
    /// byte-identical warp fields.
    #[test]
    fn gpu_warp_deterministic_across_runs() {
        let Some(ctx) = try_gpu_warp() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (a_x, a_y) = dispatch_gpu_warp(&ctx, 64, 64, 42, 0.05, 20.0, false);
        let (b_x, b_y) = dispatch_gpu_warp(&ctx, 64, 64, 42, 0.05, 20.0, false);
        assert_eq!(a_x, b_x, "gpu_warp not deterministic across runs (x)");
        assert_eq!(a_y, b_y, "gpu_warp not deterministic across runs (y)");
    }

    /// Protects: qualitative sanity check (`DECISIONS.md` §7a: "judged by looking at
    /// it") -- writes a small grayscale PGM of the GPU warp_x field so it can
    /// actually be viewed, not just statistically summarized. PGM (not PNG)
    /// deliberately: trivial ASCII-header + raw-bytes format, no extra
    /// dependency for a one-off debug dump.
    #[test]
    fn gpu_warp_debug_image_written_for_visual_check() {
        // Protects: a viewable PGM of the GPU warp_x field is actually
        // written to disk -- the qualitative half of §7a's "judged by
        // looking at it" bar, which a numeric-only test cannot cover.
        let Some(ctx) = try_gpu_warp() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (256u32, 256u32);
        let (warp_x, _) = dispatch_gpu_warp(&ctx, w, h, 24601, 2.5 / w as f32, 40.0, false);
        let mut mn = f32::INFINITY;
        let mut mx = f32::NEG_INFINITY;
        for &v in &warp_x {
            mn = mn.min(v);
            mx = mx.max(v);
        }
        let range = (mx - mn).max(1e-6);
        let mut bytes = Vec::with_capacity((w * h) as usize);
        for &v in &warp_x {
            bytes.push((((v - mn) / range) * 255.0) as u8);
        }
        let path = std::env::temp_dir().join("cartalith_gpu_warp_debug.pgm");
        let mut file_contents = format!("P5\n{w} {h}\n255\n").into_bytes();
        file_contents.extend_from_slice(&bytes);
        std::fs::write(&path, &file_contents).expect("failed to write debug PGM");
        eprintln!("wrote GPU warp_x debug image to {} (range [{mn},{mx}]) -- open it to visually confirm no banding/lattice artifacts", path.display());
    }

    /// Protects: milestone 2's correctness gate for `gpu_heterogeneity.
    /// wgsl` -- GPU and CPU (both post-normalize_by_max_abs) agree within
    /// tolerance at a real 512x512 size with a non-trivial age field.
    #[test]
    fn gpu_heterogeneity_matches_cpu_reference_at_real_field_size() {
        let Some(ctx) = try_gpu_heterogeneity() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let n = (w * h) as usize;
        let seed = 24601;
        let hetero_seed = seed ^ 0x44bb;
        let scale = 1.5 * 12.0 / w as f32; // representative hf/gw, hf ~ 1.5*terrain_detail_k
        // Real-shaped, deterministic synthetic age field (not all-zero/all-one,
        // which wouldn't exercise the `0.3 + 0.7*age` term meaningfully).
        let age: Vec<f32> = (0..n).map(|i| ((i * 2654435761u32 as usize) % 1000) as f32 / 1000.0).collect();
        let warp_x = vec![0.0f32; n]; // no-warp case: zero-filled, matches Option::None on CPU
        let warp_y = vec![0.0f32; n];

        let mut gpu = dispatch_gpu_heterogeneity(&ctx, w, h, hetero_seed, scale, false, 0, &age, &warp_x, &warp_y);
        normalize_by_max_abs(&mut gpu);
        let cpu = gpu_heterogeneity_grid_cpu(w, h, hetero_seed, scale, false, 0, &age, &warp_x, &warp_y);

        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > GPU_SAFE_NOISE_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_heterogeneity GPU vs CPU at {w}x{h}: {mismatches}/{n} cells exceed tol={GPU_SAFE_NOISE_TOLERANCE}, max_abs_diff={max_abs_diff}"
        );
        assert_eq!(mismatches, 0, "gpu_heterogeneity GPU/CPU diverged beyond {GPU_SAFE_NOISE_TOLERANCE} -- see max_abs_diff above");
        assert_finite_and_bounded(&gpu, -1.0, 1.0, "heterogeneity (post-normalize)");
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.6: same shape as
    /// [`gpu_heterogeneity_matches_cpu_reference_at_real_field_size`],
    /// `world=true` with `p_x` matching `compute_heterogeneity`'s own
    /// `oct = round(hf).max(2)` for this test's `hf` (`1.5 * 12.0 = 18.0`).
    #[test]
    fn gpu_heterogeneity_matches_cpu_reference_world_wrap() {
        // Protects: OUTSTANDING_WORK.md §2.6, world-wrap for gpu_heterogeneity
        // -- GPU/CPU agree with `world=true` and `p_x` set to
        // `compute_heterogeneity`'s own `oct` derivation.
        let Some(ctx) = try_gpu_heterogeneity() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let n = (w * h) as usize;
        let seed = 24601;
        let hetero_seed = seed ^ 0x44bb;
        let hf = 18.0f64; // 1.5 * terrain_detail_k's representative value, matching the non-world test's `scale`
        let scale = (hf / w as f64) as f32;
        let p_x = (hf.round() as i32).max(2); // compute_heterogeneity's own `oct`
        let age: Vec<f32> = (0..n).map(|i| ((i * 2654435761u32 as usize) % 1000) as f32 / 1000.0).collect();
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];

        let mut gpu = dispatch_gpu_heterogeneity(&ctx, w, h, hetero_seed, scale, true, p_x, &age, &warp_x, &warp_y);
        normalize_by_max_abs(&mut gpu);
        let cpu = gpu_heterogeneity_grid_cpu(w, h, hetero_seed, scale, true, p_x, &age, &warp_x, &warp_y);

        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > GPU_SAFE_NOISE_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_heterogeneity (world=true, p_x={p_x}) GPU vs CPU at {w}x{h}: {mismatches}/{n} cells exceed tol={GPU_SAFE_NOISE_TOLERANCE}, max_abs_diff={max_abs_diff}"
        );
        assert_eq!(mismatches, 0, "gpu_heterogeneity (world=true) GPU/CPU diverged beyond {GPU_SAFE_NOISE_TOLERANCE} -- see max_abs_diff above");
        assert_finite_and_bounded(&gpu, -1.0, 1.0, "heterogeneity world=true (post-normalize)");
    }

    /// Protects: same seed/size/params dispatched twice (each normalized
    /// the same way) produce byte-identical heterogeneity fields.
    #[test]
    fn gpu_heterogeneity_deterministic_across_runs() {
        let Some(ctx) = try_gpu_heterogeneity() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let n = 32 * 32;
        let age = vec![0.5f32; n];
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];
        let mut a = dispatch_gpu_heterogeneity(&ctx, 32, 32, 42, 0.1, false, 0, &age, &warp_x, &warp_y);
        let mut b = dispatch_gpu_heterogeneity(&ctx, 32, 32, 42, 0.1, false, 0, &age, &warp_x, &warp_y);
        normalize_by_max_abs(&mut a);
        normalize_by_max_abs(&mut b);
        assert_eq!(a, b, "gpu_heterogeneity not deterministic across runs");
    }

    /// Protects: real timing at the pilot's own tested sizes -- milestone 1's numbers
    /// were for the bare noise kernel; these two functions do meaningfully
    /// more per-cell work (up to 4 `gpu_fbm` calls per warp cell, each 6
    /// octaves), so the ratios are not assumed to carry over unchanged.
    #[test]
    fn measured_gpu_warp_vs_cpu_timing() {
        // Protects: real dispatch/readback overhead for `gpu_warp` across
        // four field sizes, re-measured rather than assumed from milestone
        // 1's bare-noise-kernel numbers (this kernel does up to 4 `gpu_fbm`
        // calls per cell).
        let Some(ctx) = try_gpu_warp() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        let _ = dispatch_gpu_warp(&ctx, 8, 8, 1, 0.5, 10.0, false); // warm up
        let quote = timings_quotable("measured_gpu_warp_vs_cpu_timing");
        if quote {
            eprintln!("gpu_warp {}", device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type));
        }
        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let seed = 24601;
            let wf = 2.5 / w as f32;
            let amp = 40.0f32;
            let n = (w * h) as usize;

            let (gpu_t, gpu) = timed_for(quote, || dispatch_gpu_warp(&ctx, w, h, seed, wf, amp, false));
            let (cpu_t, cpu) = timed_for(quote, || gpu_warp_grid_cpu(w, h, seed, wf, amp, false));

            assert_eq!((gpu.0.len(), gpu.1.len()), (n, n), "GPU warp field is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!((cpu.0.len(), cpu.1.len()), (n, n), "CPU warp field is the wrong length -- the call that was timed produced nothing usable");
            // The timed output must also be right: parity with the CPU twin on the same input.
            assert_matches_cpu(&gpu.0, &cpu.0, WARP_TOLERANCE, &format!("gpu_warp x {w}x{h}"));
            assert_matches_cpu(&gpu.1, &cpu.1, WARP_TOLERANCE, &format!("gpu_warp y {w}x{h}"));

            if quote {
                eprintln!(
                    "gpu_warp {w}x{h} ({n} cells): GPU dispatch+readback = {gpu_t}, CPU (single-thread) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    /// Protects: measures, does not gate: dispatch plus readback time for `gpu_heterogeneity` against
    /// its single-threaded CPU twin at four field sizes. Timing is never asserted. The only assertions are that each
    /// timed dispatch and each timed CPU call returned a field of the expected length and that
    /// the two agree within `GPU_SAFE_NOISE_TOLERANCE` after max-abs normalisation; the
    /// figures print only when `timings_quotable` allows (`--test-threads=1`).
    #[test]
    fn measured_gpu_heterogeneity_vs_cpu_timing() {
        let Some(ctx) = try_gpu_heterogeneity() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        let warm_n = 64;
        let warm_age = vec![0.5f32; warm_n];
        let warm_zero = vec![0.0f32; warm_n];
        let _ = dispatch_gpu_heterogeneity(&ctx, 8, 8, 1, 0.5, false, 0, &warm_age, &warm_zero, &warm_zero); // warm up
        let quote = timings_quotable("measured_gpu_heterogeneity_vs_cpu_timing");
        if quote {
            eprintln!("gpu_heterogeneity {}", device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type));
        }

        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let n = (w * h) as usize;
            let hetero_seed = 24601 ^ 0x44bb;
            let scale = 1.5 * 12.0 / w as f32;
            // A varying age field, not a constant: both outputs are max-abs normalised, which
            // cancels any constant age factor, so a uniform age would hide a wrong age term.
            let age: Vec<f32> = (0..n).map(|i| ((i * 2654435761u32 as usize) % 1000) as f32 / 1000.0).collect();
            let warp_x = vec![0.0f32; n];
            let warp_y = vec![0.0f32; n];

            let (gpu_t, mut gpu) = timed_for(quote, || {
                dispatch_gpu_heterogeneity(&ctx, w, h, hetero_seed, scale, false, 0, &age, &warp_x, &warp_y)
            });
            let (cpu_t, cpu) =
                timed_for(quote, || gpu_heterogeneity_grid_cpu(w, h, hetero_seed, scale, false, 0, &age, &warp_x, &warp_y));

            assert_eq!(gpu.len(), n, "GPU field is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu.len(), n, "CPU field is the wrong length -- the call that was timed produced nothing usable");
            // The timed output must also be right: the CPU twin is already max-abs normalised,
            // so the raw GPU field is normalised the same way (as the parity test does) first.
            normalize_by_max_abs(&mut gpu);
            assert_matches_cpu(&gpu, &cpu, GPU_SAFE_NOISE_TOLERANCE, &format!("gpu_heterogeneity {w}x{h}"));

            if quote {
                eprintln!(
                    "gpu_heterogeneity {w}x{h} ({n} cells): GPU dispatch+readback = {gpu_t}, CPU (single-thread) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    // GPU_LAYER_INTEGRATION_SCOPE.md milestone 3: the height formula
    // itself. Same verification shape as warp/heterogeneity above -- no
    // JS-reference comparison (§7c), GPU-side determinism + statistical
    // sanity + a debug image + real timing.

    /// Shared setup for the height-formula kernel's (`gpu_height.wgsl`)
    /// tests -- same skip-on-`None` convention as [`try_gpu`].
    fn try_gpu_height() -> Option<GpuContext> {
        init_gpu_height().ok()
    }

    /// `(base, stress, flex, hetero, age)` -- named to avoid a 5-tuple of
    /// `Vec<f32>` tripping `clippy::type_complexity` at every call site.
    type HeightTestFields = (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>);

    /// Deterministic synthetic input fields sized `w*h`, distinct per field
    /// so a mis-wired binding (e.g. `stress` accidentally reading `flex`'s
    /// buffer) would show up as a wrong-shaped result rather than silently
    /// matching by coincidence -- same reasoning `gpu_heterogeneity`'s own
    /// non-trivial synthetic `age` field already applied.
    fn synthetic_height_inputs(n: usize) -> HeightTestFields {
        let base: Vec<f32> = (0..n).map(|i| ((i * 2654435761u32 as usize) % 1000) as f32 / 1000.0 - 0.5).collect();
        let stress: Vec<f32> = (0..n).map(|i| ((i * 40503u32 as usize) % 1000) as f32 / 1000.0 - 0.5).collect();
        let flex: Vec<f32> = (0..n).map(|i| ((i * 2246822519u32 as usize) % 1000) as f32 / 1000.0 * 0.2).collect();
        let hetero: Vec<f32> = (0..n).map(|i| ((i * 3266489917u32 as usize) % 1000) as f32 / 1000.0 - 0.5).collect();
        let age: Vec<f32> = (0..n).map(|i| ((i * 668265263u32 as usize) % 1000) as f32 / 1000.0).collect();
        (base, stress, flex, hetero, age)
    }

    /// Protects: milestone 3's correctness gate for `gpu_height.wgsl` --
    /// GPU and CPU height fields agree within HEIGHT_TOLERANCE at a real
    /// 512x512 size, for both ridged=false and ridged=true.
    #[test]
    fn gpu_height_matches_cpu_reference_at_real_field_size() {
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping (requires real hardware)");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let n = (w * h) as usize;
        let seed = 24601;
        let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];
        let oro = vec![0.0f32; n]; // has_oro=false below -- content ignored, matches shader's select()
        let (nf, a, b, age_inf, fwt, hwt) = (5.0f32, 0.5f32, 0.3f32, 0.5f32, 0.15f32, 0.1f32);

        for ridged in [false, true] {
            let gpu = dispatch_gpu_height(
                &ctx, w, h, seed, nf, a, b, age_inf, fwt, hwt, ridged, false, &base, &stress, &flex, &hetero, &age,
                &warp_x, &warp_y, &oro,
            );
            let cpu = gpu_height_grid_cpu(
                w, h, seed, nf, a, b, age_inf, fwt, hwt, ridged, false, &base, &stress, &flex, &hetero, &age, &warp_x,
                &warp_y, &oro,
            );
            let mut max_abs_diff = 0.0f64;
            let mut mismatches = 0usize;
            for (g, c) in gpu.iter().zip(cpu.iter()) {
                let d = ((*g as f64) - (*c as f64)).abs();
                if d > HEIGHT_TOLERANCE {
                    mismatches += 1;
                }
                if d > max_abs_diff {
                    max_abs_diff = d;
                }
            }
            eprintln!(
                "gpu_height (ridged={ridged}) GPU vs CPU at {w}x{h}: {mismatches}/{n} cells exceed tol={HEIGHT_TOLERANCE}, max_abs_diff={max_abs_diff}"
            );
            assert_eq!(
                mismatches, 0,
                "gpu_height (ridged={ridged}) GPU/CPU diverged beyond {HEIGHT_TOLERANCE} -- see max_abs_diff above"
            );
            assert_finite_and_bounded(&gpu, -10.0, 10.0, "height");
        }
    }

    /// Protects: the shader's has_oro `select()` genuinely branches on the
    /// oro buffer rather than silently ignoring it either way.
    /// Regression guard for the has_oro branch specifically: an oro field
    /// that actually differs from `min(stress, 0)` must change the output,
    /// proving the shader's `select()` genuinely branches rather than
    /// silently ignoring the oro buffer either way.
    #[test]
    fn gpu_height_has_oro_true_changes_the_formula() {
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (16u32, 16u32);
        let n = (w * h) as usize;
        let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];
        let oro_zero = vec![0.0f32; n];
        let oro_large = vec![5.0f32; n]; // deliberately far from min(stress,0)
        let (nf, a, b, age_inf, fwt, hwt) = (5.0f32, 0.5f32, 0.3f32, 0.5f32, 0.15f32, 0.1f32);

        let without_oro = dispatch_gpu_height(
            &ctx, w, h, 1, nf, a, b, age_inf, fwt, hwt, false, false, &base, &stress, &flex, &hetero, &age, &warp_x,
            &warp_y, &oro_zero,
        );
        let with_oro = dispatch_gpu_height(
            &ctx, w, h, 1, nf, a, b, age_inf, fwt, hwt, false, true, &base, &stress, &flex, &hetero, &age, &warp_x,
            &warp_y, &oro_large,
        );
        assert_ne!(without_oro, with_oro, "has_oro=true with a distinctly different oro field produced identical output -- select() branch not exercised");
    }

    /// Protects: same seed/size/params dispatched twice produce
    /// byte-identical height fields.
    #[test]
    fn gpu_height_deterministic_across_runs() {
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let n = 32 * 32;
        let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];
        let oro = vec![0.0f32; n];
        let a = dispatch_gpu_height(
            &ctx, 32, 32, 42, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero, &age,
            &warp_x, &warp_y, &oro,
        );
        let b = dispatch_gpu_height(
            &ctx, 32, 32, 42, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero, &age,
            &warp_x, &warp_y, &oro,
        );
        assert_eq!(a, b, "gpu_height not deterministic across runs");
    }

    /// Protects: qualitative sanity check (`DECISIONS.md` §7a) -- writes a small
    /// grayscale PGM of a real GPU height field.
    #[test]
    fn gpu_height_debug_image_written_for_visual_check() {
        // Protects: a viewable PGM of a real GPU height field is actually
        // written to disk.
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (256u32, 256u32);
        let n = (w * h) as usize;
        let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
        let warp_x = vec![0.0f32; n];
        let warp_y = vec![0.0f32; n];
        let oro = vec![0.0f32; n];
        let height = dispatch_gpu_height(
            &ctx, w, h, 24601, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero, &age,
            &warp_x, &warp_y, &oro,
        );
        let mut mn = f32::INFINITY;
        let mut mx = f32::NEG_INFINITY;
        for &v in &height {
            mn = mn.min(v);
            mx = mx.max(v);
        }
        let range = (mx - mn).max(1e-6);
        let mut bytes = Vec::with_capacity(n);
        for &v in &height {
            bytes.push((((v - mn) / range) * 255.0) as u8);
        }
        let path = std::env::temp_dir().join("cartalith_gpu_height_debug.pgm");
        let mut file_contents = format!("P5\n{w} {h}\n255\n").into_bytes();
        file_contents.extend_from_slice(&bytes);
        std::fs::write(&path, &file_contents).expect("failed to write debug PGM");
        eprintln!("wrote GPU height debug image to {} (range [{mn},{mx}]) -- open it to visually confirm no banding/lattice artifacts", path.display());
    }

    // The timing harness every `measured_*` test below uses -- `Timing`,
    // `timed`, `timed_for`, `ratio`, `timings_quotable`, `device_note` --
    // lives in `src/timing_harness.rs` so `tests/multi_gpu.rs` can pull the
    // identical one in with `#[path]`. Two definitions of "how a timing is
    // taken" is how two of them drift apart.
    use crate::timing_harness::*;

    /// The timing harness's own tests. They live here rather than beside it
    /// because `tests/multi_gpu.rs` compiles that file a second time via
    /// `#[path]`, where `cfg(test)` is also set -- so a test module inside it
    /// would run twice, in two binaries, for no extra coverage.
    mod harness_tests {
        use std::time::Duration;

        use crate::timing_harness::*;

        /// Protects: the property the doc comment claims, asserted independently of the
        /// value: odd so the median is a real sample, and above one so there is a
        /// range to report. `TIMING_ROUNDS = 1` or `= 4` must fail here.
        #[test]
        fn timing_rounds_is_an_odd_number_above_one() {
            // Protects: TIMING_ROUNDS is odd (so the median is a real sample,
            // not an average of two) and above one (so there is a range).
            assert_eq!(TIMING_ROUNDS % 2, 1, "an even sample count makes the median an average of two samples");
            assert!(TIMING_ROUNDS > 1, "one sample has no range, which is the whole defect this harness exists to fix");
        }

        /// Protects: `timed` calls its closure exactly `rounds` times,
        /// returns the LAST value produced, and its Timing keeps
        /// min <= median <= max.
        #[test]
        fn timed_draws_exactly_the_rounds_asked_for_and_orders_them() {
            let mut calls = 0usize;
            let (t, last) = timed(3, || {
                calls += 1;
                calls
            });
            assert_eq!(calls, 3, "timed must call f once per round");
            assert_eq!(last, 3, "timed must return the last value produced, not the first");
            assert_eq!(t.rounds, 3);
            assert!(t.min <= t.median && t.median <= t.max, "min <= median <= max");
        }

        /// Protects: `timed_for(false, ...)` samples once, not
        /// TIMING_ROUNDS times -- a run that cannot print a figure must
        /// not pay for the full sample cost.
        #[test]
        fn timed_for_draws_one_sample_when_it_may_not_quote() {
            let mut calls = 0usize;
            let (t, ()) = timed_for(false, || calls += 1);
            assert_eq!(calls, 1, "a run that cannot print a figure must not pay for five samples");
            assert_eq!(t.rounds, 1);
        }

        /// Protects: A one-sample `Timing` must never render as though it were measured --
        /// that is the exact failure this file exists to prevent.
        #[test]
        fn a_single_sample_says_so_in_both_renderings() {
            // Protects: a rounds=1 Timing's Display and its ratio() both say
            // "not a measurement" -- a single sample must never render as
            // though it were measured (root MISTAKES.md's median-of-five rule).
            let one = Timing { median: Duration::from_millis(10), min: Duration::from_millis(10), max: Duration::from_millis(10), rounds: 1 };
            let five = Timing { median: Duration::from_millis(10), min: Duration::from_millis(8), max: Duration::from_millis(20), rounds: 5 };
            assert!(one.to_string().contains("not a measurement"), "got {one}");
            assert!(ratio(five, one).contains("not a measurement"), "a ratio is only as sampled as its worst operand");
            assert!(!five.to_string().contains("not a measurement"), "got {five}");
        }

        /// Protects: `ratio()`'s low/high bracket is the numerator's low
        /// over the denominator's high (and vice versa), a literal
        /// recomputed by hand, not merely `assert_eq!` against the
        /// function's own formula.
        #[test]
        fn a_ratio_carries_the_bracket_its_two_ranges_permit() {
            let num = Timing { median: Duration::from_millis(100), min: Duration::from_millis(90), max: Duration::from_millis(110), rounds: 5 };
            let den = Timing { median: Duration::from_millis(50), min: Duration::from_millis(40), max: Duration::from_millis(60), rounds: 5 };
            // 100/50 = 2.00; low = 90/60 = 1.50; high = 110/40 = 2.75.
            assert_eq!(ratio(num, den), "2.00x (1.50..2.75x)");
        }

        /// Protects: `spread()` is max/min (a literal, mutation-proof
        /// against the function collapsing to a constant), `ms()`
        /// converts the median to milliseconds, and `ns_per_cell` divides
        /// by the cell count correctly.
        #[test]
        fn spread_is_max_over_min() {
            let t = Timing { median: Duration::from_millis(10), min: Duration::from_millis(8), max: Duration::from_millis(20), rounds: 5 };
            assert!((t.spread() - 2.5).abs() < 1e-9, "got {}", t.spread());
            assert!((t.ms() - 10.0).abs() < 1e-9);
            // 10 ms is 1e7 ns; over 1e6 cells that is 10 ns/cell.
            assert!((t.ns_per_cell(1_000_000) - 10.0).abs() < 1e-9, "got {}", t.ns_per_cell(1_000_000));
        }

        /// Builds a fake `std::env::args()`-shaped iterator from string
        /// literals for [`serialised_from`]'s tests, so they can exercise
        /// every libtest argv shape without spawning a real process.
        fn argv(parts: &[&str]) -> std::vec::IntoIter<String> {
            parts.iter().map(|s| (*s).to_string()).collect::<Vec<_>>().into_iter()
        }

        /// Protects: all three shapes libtest accepts, plus the ones that must NOT count as
        /// serialised. A detector that answers `true` too readily is worse than
        /// none: it re-opens the door this harness closes.
        #[test]
        fn every_way_of_asking_for_one_thread_is_recognised() {
            // Protects: every real libtest single-thread argv shape is
            // recognised, and every shape that is NOT a single-thread
            // request (including a bare trailing `--test-threads` with no
            // value) is correctly rejected -- a detector that answers `true`
            // too readily re-opens the door this harness closes.
            assert!(serialised_from(argv(&["bin", "--test-threads=1"]), None));
            assert!(serialised_from(argv(&["bin", "--test-threads", "1"]), None));
            assert!(serialised_from(argv(&["bin", "--nocapture"]), Some("1")));

            assert!(!serialised_from(argv(&["bin", "--nocapture"]), None));
            assert!(!serialised_from(argv(&["bin", "--test-threads=8"]), None));
            assert!(!serialised_from(argv(&["bin", "--test-threads", "8"]), None));
            assert!(!serialised_from(argv(&["bin"]), Some("8")));
            // A bare trailing `--test-threads` with no value is not a request for one.
            assert!(!serialised_from(argv(&["bin", "--test-threads"]), None));
            // The flag wins over the variable, in both directions.
            assert!(!serialised_from(argv(&["bin", "--test-threads=8"]), Some("1")));
            assert!(serialised_from(argv(&["bin", "--test-threads=1"]), Some("8")));
            // A filter that merely contains the text is not the flag.
            assert!(!serialised_from(argv(&["bin", "my_test_threads_1"]), None));
        }
    }

    /// One tiny dispatch, so the first *measured* one is not also paying the
    /// driver's first-use costs. Shared by the three `gpu_height` timing
    /// tests below so all of their numbers are comparable to each other.
    fn warm_up_height(ctx: &GpuContext) {
        let (base, stress, flex, hetero, age) = synthetic_height_inputs(64);
        let zero = vec![0.0f32; 64];
        let _ = dispatch_gpu_height(
            ctx, 8, 8, 1, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero, &age, &zero,
            &zero, &zero,
        );
    }

    /// Protects: measures, does not gate: dispatch plus readback time for `gpu_height` at four field
    /// sizes against its single-threaded f32 CPU twin (see `dispatch_gpu_height`'s own doc for
    /// why that is the wrong baseline to compare against `generate_terrain`'s multi-threaded
    /// f64 `compute_height`). Timing is never asserted. The only assertions are the output lengths and GPU/CPU
    /// agreement within `HEIGHT_TOLERANCE`; figures print only
    /// when `timings_quotable` allows.
    #[test]
    fn measured_gpu_height_vs_cpu_timing() {
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        warm_up_height(&ctx);
        let quote = timings_quotable("measured_gpu_height_vs_cpu_timing");
        if quote {
            eprintln!(
                "gpu_height vs its single-threaded f32 twin {}",
                device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type)
            );
        }

        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let n = (w * h) as usize;
            let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
            let warp_x = vec![0.0f32; n];
            let warp_y = vec![0.0f32; n];
            let oro = vec![0.0f32; n];

            let (gpu_t, gpu) = timed_for(quote, || {
                dispatch_gpu_height(
                    &ctx, w, h, 24601, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero,
                    &age, &warp_x, &warp_y, &oro,
                )
            });

            let (cpu_t, cpu) = timed_for(quote, || {
                gpu_height_grid_cpu(
                    w, h, 24601, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero, &age,
                    &warp_x, &warp_y, &oro,
                )
            });

            assert_eq!(gpu.len(), n, "GPU field is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu.len(), n, "CPU field is the wrong length -- the call that was timed produced nothing usable");
            // The timed output must also be right: parity with the CPU twin on the same input.
            assert_matches_cpu(&gpu, &cpu, HEIGHT_TOLERANCE, &format!("gpu_height {w}x{h}"));

            if quote {
                eprintln!(
                    "gpu_height {w}x{h} ({n} cells): GPU dispatch+readback = {gpu_t}, CPU (single-thread) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.6, *"investigate the `gpu_height` throughput
    /// drop from 1024² (8.13×) to 2048² (4.84×)"*. The cause on record --
    /// **memory-bandwidth-bound at 9 buffers** -- was stated and untested.
    /// **Tested 2026-09-03, and it holds.** This test is the whole
    /// experiment, self-contained so its three kernels are timed in one run
    /// on one device rather than assembled out of numbers from three others.
    ///
    /// It measures two things at 1024² and 2048²:
    ///
    /// 1. *The cross-kernel control.* `gpu_warp` (2 storage buffers, 8 B/cell
    ///    moved), `gpu_heterogeneity` (4 buffers, 16 B/cell) and `gpu_height`
    ///    (9 buffers, 36 B/cell) all dispatch and read back through the same
    ///    code path. If the drop were about grid size, it would show in all
    ///    three; if it is about bytes moved, only the widest bind group turns
    ///    around. Re-measured alone 2026-09-05, ns/cell medians: the two narrow
    ///    kernels get **cheaper** per cell as the grid grows (`gpu_warp` 1.84
    ///    -> 1.66, `gpu_heterogeneity` 2.23 -> 1.85 -- fixed dispatch overhead
    ///    amortising over 4× the cells) while the nine-buffer one gets
    ///    **2.19× dearer** (3.92 -> 8.58). The direction is what the argument
    ///    rests on and it is not close; the factor is one box's.
    ///
    /// 2. *The direct half.* The eight host→device input uploads timed on
    ///    their own against the full dispatch. They are the majority of it at
    ///    both sizes -- **82% at 1024², 63% at 2048²** of the dispatch median,
    ///    re-measured alone 2026-09-05, at 9.22 and 5.51 GiB/s.
    ///    `create_buffer_init` maps at creation and unmaps, so a buffer's cost
    ///    can partly defer to the next submit -- the flush below makes this a
    ///    **floor** on the upload cost, not an estimate of all of it, which
    ///    only strengthens the conclusion.
    ///
    /// Every figure is a **median of [`TIMING_ROUNDS`] printed with the range
    /// its samples spanned**, because a single GPU dispatch on this hardware
    /// varied 38-78 ms at 2048² across runs while this row was being answered
    /// -- `OUTSTANDING_WORK.md` §2.6's own *"single-run variance is
    /// indistinguishable from a result"*, in miniature. Three timing tests
    /// sharing one GPU is itself a source of spread, so [`timings_quotable`]
    /// prints nothing at all unless the binary was started with
    /// `--test-threads=1`.
    ///
    /// The consequence worth carrying forward: this kernel's cost is set by
    /// its **bind group**, not its formula. That is why `gpu_height` cannot be
    /// pointed at a bigger grid and expected to keep its 1024² win against the
    /// f32 twin, and it is one of the two reasons the height stage stays
    /// unwired -- see [`dispatch_gpu_height`] for the decision and the other
    /// reason.
    #[test]
    fn measured_gpu_height_is_bandwidth_bound_at_nine_buffers() {
        // Protects: OUTSTANDING_WORK.md §2.6's throughput-drop cause --
        // gpu_height's 9-buffer bind group, not grid size -- against both a
        // cross-kernel control (narrow kernels get cheaper per cell as the
        // grid grows; gpu_height gets dearer) and a direct measurement of the
        // input-upload share of the dispatch cost.
        let (Some(hctx), Some(wctx), Some(xctx)) = (try_gpu_height(), try_gpu_warp(), try_gpu_heterogeneity()) else {
            eprintln!("no GPU available -- skipping bandwidth measurement");
            return;
        };
        warm_up_height(&hctx);
        let quote = timings_quotable("measured_gpu_height_is_bandwidth_bound_at_nine_buffers");
        if quote {
            eprintln!(
                "bind-group width vs per-cell cost {}",
                device_note(&hctx.adapter_name, hctx.adapter_backend, hctx.device_type)
            );
        }
        for &(w, h) in &[(1024u32, 1024u32), (2048, 2048)] {
            let n = (w * h) as usize;
            let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
            let zero = vec![0.0f32; n];

            let (warp_t, _) = timed_for(quote, || dispatch_gpu_warp(&wctx, w, h, 24601, 2.5 / w as f32, 40.0, false));
            let (hetero_t, _) = timed_for(quote, || {
                dispatch_gpu_heterogeneity(&xctx, w, h, 24601 ^ 0x44bb, 18.0 / w as f32, false, 0, &age, &zero, &zero)
            });
            let (height_t, out) = timed_for(quote, || {
                dispatch_gpu_height(
                    &hctx, w, h, 24601, 5.0, 0.5, 0.3, 0.5, 0.15, 0.1, false, false, &base, &stress, &flex, &hetero,
                    &age, &zero, &zero, &zero,
                )
            });

            // The eight input uploads that dispatch performed, created exactly
            // as `dispatch_gpu_height` creates them (same usage, same path).
            let inputs: [&[f32]; 8] = [&base, &stress, &flex, &hetero, &age, &zero, &zero, &zero];
            let (upload_t, uploaded_bytes) = timed_for(quote, || {
                let bufs: Vec<wgpu::Buffer> = inputs
                    .iter()
                    .map(|data| {
                        hctx.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("height upload probe (storage)"),
                            contents: bytemuck::cast_slice(data),
                            usage: wgpu::BufferUsages::STORAGE,
                        })
                    })
                    .collect();
                hctx.queue.submit(std::iter::empty());
                let _ = hctx.device.poll(wgpu::PollType::wait_indefinitely());
                bufs.iter().map(|b| b.size()).sum::<u64>()
            });

            if quote {
                // Per-cell figures are medians; the bracket beside each is the
                // same statistic taken from that timing's own min and max, so
                // a reader can see whether two kernels' costs actually
                // separate or merely have separated medians.
                let per_cell = |t: Timing| {
                    format!(
                        "{:.2} ({:.2}..{:.2}, {:.2}x spread)",
                        t.ns_per_cell(n),
                        t.min.as_secs_f64() * 1e9 / n as f64,
                        t.max.as_secs_f64() * 1e9 / n as f64,
                        t.spread()
                    )
                };
                eprintln!(
                    "{w}x{h} ns/cell (median of {TIMING_ROUNDS}, range in brackets): gpu_warp[2 buf, 8 B/cell] = {}, \
                     gpu_heterogeneity[4 buf, 16 B/cell] = {}, gpu_height[9 buf, 36 B/cell] = {} \
                     -- of which {:.1} MiB of input upload = {upload_t} ({:.0}% of the dispatch median, {:.2} GiB/s at the median)",
                    per_cell(warp_t),
                    per_cell(hetero_t),
                    per_cell(height_t),
                    uploaded_bytes as f64 / (1024.0 * 1024.0),
                    100.0 * upload_t.secs() / height_t.secs().max(1e-9),
                    uploaded_bytes as f64 / (1024.0 * 1024.0 * 1024.0) / upload_t.secs().max(1e-9),
                );
            }

            // Non-vacuity, per root `CLAUDE.md`'s "watch for silently-empty
            // golden output": the probe must have moved the bytes it claims
            // (8 buffers x 4 B x n) and the dispatch must have produced a
            // full, finite field rather than nothing at all.
            assert_eq!(uploaded_bytes, 8 * 4 * n as u64, "upload probe did not bind this kernel's real input footprint");
            assert_eq!(out.len(), n);
            assert!(out.iter().all(|v| v.is_finite()), "no NaN/Inf in the GPU height field");
        }
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.6, *"decide `gpu_compute_height`'s status --
    /// built, verified, and never called"*. **Decided 2026-09-03: an
    /// undocumented consequence of milestone 8's shared device, plus a speed
    /// case that does not survive contact with the real CPU function. It is
    /// not a forgotten gap, and it should stay unwired.** The full reasoning
    /// is on [`dispatch_gpu_height`]; this test is the second half's
    /// evidence, and re-running it is how a later pass would overturn the
    /// decision.
    ///
    /// Every published `gpu_height` speedup -- 5.17× at 512², 8.13× at 1024²,
    /// 4.84× at 2048² (`GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3) -- is
    /// measured against [`gpu_height_grid_cpu`], which is a **single-threaded
    /// `f32` twin written to match the shader**. The function
    /// `generate_terrain` actually calls is `cartalith_terrain::compute_height`,
    /// which is `f64` throughout and already `par_chunks_mut` across every
    /// core (`CPU_MULTITHREADING_SCOPE.md`). Those are not the same baseline,
    /// and the ratio against the one that ships is the only one that decides
    /// whether wiring the stage would make a generation faster.
    #[test]
    fn measured_gpu_height_vs_the_real_compute_height() {
        // Protects: OUTSTANDING_WORK.md §2.6 -- gpu_height timed against the
        // function `generate_terrain` actually calls (f64, rayon-parallel
        // `compute_height`), not the f32 single-threaded twin the milestone's
        // published speedups used, this being the ratio that decides whether
        // wiring the stage would make a real generation faster.
        let Some(ctx) = try_gpu_height() else {
            eprintln!("no GPU available -- skipping production-baseline measurement");
            return;
        };
        warm_up_height(&ctx);
        let quote = timings_quotable("measured_gpu_height_vs_the_real_compute_height");
        if quote {
            eprintln!(
                "gpu_height vs the shipped f64 rayon compute_height {}",
                device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type)
            );
        }
        for &(w, h) in &[(1024u32, 1024u32), (2048, 2048)] {
            let n = (w * h) as usize;
            let (base, stress, flex, hetero, age) = synthetic_height_inputs(n);
            let zero = vec![0.0f32; n];
            let (nf, a, b, age_inf, fwt, hwt) = (5.0f32, 0.5f32, 0.3f32, 0.5f32, 0.15f32, 0.1f32);

            let (gpu_time, gpu) = timed_for(quote, || {
                dispatch_gpu_height(
                    &ctx, w, h, 24601, nf, a, b, age_inf, fwt, hwt, false, false, &base, &stress, &flex, &hetero, &age,
                    &zero, &zero, &zero,
                )
            });

            let (real_time, real) = timed_for(quote, || {
                cartalith_terrain::compute_height(
                    w as usize,
                    h as usize,
                    &base,
                    &stress,
                    &flex,
                    &hetero,
                    &age,
                    None,
                    None,
                    None,
                    &cartalith_terrain::HeightParams {
                        nf: nf as f64,
                        seed: 24601,
                        a: a as f64,
                        b: b as f64,
                        age_inf: age_inf as f64,
                        fwt: fwt as f64,
                        hwt: hwt as f64,
                        world: false,
                        seam: false,
                        ridged: false,
                    },
                )
            });

            // Not a tolerance check: `compute_height` evaluates `fbm` in f64
            // and the shader evaluates `gpu_fbm` in f32, which is a different
            // noise regime by design (`DECISIONS.md` §7c) -- the divergence is
            // reported so the size of what `use_gpu` would change is on the
            // record next to the speed it would buy, not asserted on.
            let max_abs_diff = gpu
                .iter()
                .zip(real.iter())
                .map(|(g, r)| ((*g as f64) - (*r as f64)).abs())
                .fold(0.0f64, f64::max);

            if quote {
                eprintln!(
                    "gpu_height {w}x{h}: GPU = {gpu_time}, \
                     REAL cartalith_terrain::compute_height (f64, rayon) = {real_time}, ratio (CPU/GPU) = {}, \
                     max_abs_diff vs the shipped field = {max_abs_diff:.4}",
                    ratio(real_time, gpu_time),
                );
            }

            assert_eq!(gpu.len(), n);
            assert_eq!(real.len(), n);
            assert!(max_abs_diff > 0.0, "GPU and f64 CPU height came back identical -- one of the two never ran");
        }
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.6, the two rows that both turn on one number:
    /// *"per-pipeline caching across repeated `generate_terrain` calls"* and
    /// *"hardware capability cache (§30) -- re-measure the handshake before
    /// building anything"*. This is that measurement -- what a second
    /// `generate_terrain` call in a fresh process pays before it computes
    /// anything, i.e. the cost [`multi::init_gpu_device_set`]'s cache now
    /// removes (Ruling Y, `LARGE_ITEM_RULINGS.md`, 2026-09-21).
    ///
    /// **Before Ruling Y**, `generate_terrain` opened its device set once
    /// *per call* (`cartalith-engine/src/lib.rs`, `init_gpu_device_set`) and
    /// dropped it at the end, so call two rebuilt all of it: one
    /// adapter/device handshake, plus one pipeline per stage, since every
    /// `*_grid_gpu_with` entry point calls its own `init_gpu_*_with` inside
    /// the dispatch rather than taking a built context. **After it**, a
    /// second call in the same process reuses the cached
    /// [`multi::GpuDeviceSet`] (a cheap `Clone` of `Arc`-backed handles, no
    /// new handshake at all) and pays only the pipeline side -- this test's
    /// own figures below are exactly that remaining cost. (`gpu_flow` is the
    /// one *pipeline* still hoisted out of the per-call rebuild -- milestone
    /// 9 hoisted it because it is called four times within a single call --
    /// pipeline caching across separate `generate_terrain` calls is what
    /// stays unbuilt, correctly, per this test's own conclusion below: ~3 ms
    /// is not worth chasing next to what the handshake alone used to cost.)
    ///
    /// `#[ignore]`d: it opens fresh adapters in a loop, which is slow and is
    /// exactly the cost being measured. Run it with
    /// `cargo test --release -p cartalith-gpu measured_device_handshake -- --ignored --test-threads=1 --nocapture`.
    ///
    /// **This one panics rather than suppressing.** The other `measured_*`
    /// tests run inside the default suite, so [`timings_quotable`] lets them
    /// fall back to assertions and print nothing; this one runs only when
    /// somebody typed `--ignored`, so the only reason to be here is the
    /// figure, and producing a contended one is worse than failing.
    ///
    /// The **first** handshake of the process is separated out, because there
    /// is only ever one of it: it cannot be given a spread, it measures dearer
    /// than the ones after it, and it is the one a fresh `generate_terrain` in
    /// a fresh process actually pays. Pooling it with its successors is how
    /// "416 ms" was published and then re-measured at 730 ms.
    #[test]
    #[ignore = "opens fresh adapters in a loop (that is the cost being measured), and refuses to run without --test-threads=1"]
    fn measured_device_handshake_and_per_stage_pipeline_build() {
        // Protects: OUTSTANDING_WORK.md §2.6 -- the cold (first-of-process)
        // handshake is measured separately from the warm ones (it cannot be
        // pooled with them; that pooling is how a 416 ms figure was
        // published and re-measured at 730 ms), and every per-stage
        // pipeline build is timed individually.
        assert!(
            timing_is_serialised(),
            "measured_device_handshake_and_per_stage_pipeline_build refuses to run under a parallel test binary -- \
             a handshake timed against other tests' GPU work is a figure about contention, which is how a 416 ms \
             handshake was published and re-measured at 730 ms. Re-run with: cargo test --release -p cartalith-gpu \
             measured_device_handshake -- --ignored --test-threads=1 --nocapture"
        );

        // The cold one, on its own: it is not a sample of the same population
        // as the warm ones and must not be pooled with them.
        let t0 = Instant::now();
        let first = init_gpu_shared_device();
        let cold = t0.elapsed();
        if first.is_err() {
            eprintln!("no GPU available -- skipping handshake measurement");
            return;
        }
        drop(first);

        let (warm, dev) = timed(TIMING_ROUNDS, init_gpu_shared_device);
        let Ok(gpu) = dev else {
            eprintln!("no GPU available -- skipping handshake measurement");
            return;
        };
        eprintln!("handshake {}", device_note(&gpu.adapter_name, gpu.adapter_backend, gpu.device_type));
        eprintln!(
            "init_gpu_shared_device: first-of-process = {cold:?} [1 sample by definition -- there is only one cold \
             handshake per process], then warm = {warm}"
        );

        let mut pipeline_total = std::time::Duration::ZERO;
        let mut pipeline_min = std::time::Duration::MAX;
        let mut pipeline_max = std::time::Duration::ZERO;
        for (label, build) in [
            ("warp", &(|g: &GpuDevice| { init_gpu_warp_with(g); }) as &dyn Fn(&GpuDevice)),
            ("heterogeneity", &|g: &GpuDevice| { init_gpu_heterogeneity_with(g); }),
            ("jfa_plates", &|g: &GpuDevice| { init_gpu_jfa_plates_with(g); }),
            ("gauss_blur", &|g: &GpuDevice| { init_gpu_gauss_blur_with(g); }),
            ("flow", &|g: &GpuDevice| { init_gpu_flow_with(g); }),
            ("weather", &|g: &GpuDevice| { init_gpu_weather_with(g); }),
        ] {
            let (t, ()) = timed(TIMING_ROUNDS, || build(&gpu));
            pipeline_total += t.median;
            pipeline_min = pipeline_min.min(t.median);
            pipeline_max = pipeline_max.max(t.median);
            eprintln!("  init_gpu_{label}_with (shader compile + pipeline) = {t}");
        }
        eprintln!(
            "before Ruling Y, a second generate_terrain call in the same process rebuilt: 1 warm handshake ({warm}) \
             + every pipeline (medians sum to {pipeline_total:?} for all six; dearest {pipeline_max:?}, cheapest \
             {pipeline_min:?}). After it, init_gpu_device_set()'s cache removes the {warm} handshake entirely for \
             every call after the process's first, leaving only the {pipeline_total:?} of pipeline builds."
        );

        assert!(cold > std::time::Duration::ZERO, "the cold handshake took no measurable time -- nothing ran");
        assert!(warm.rounds > 1 && warm.min <= warm.max, "the warm handshake did not draw a sample set with a range");
        assert!(pipeline_total > std::time::Duration::ZERO, "pipeline builds took no measurable time -- nothing ran");
    }

    // ===================== GPU_LAYER_INTEGRATION_SCOPE.md milestone 4 =====================
    // gauss_blur + compute_resistance. Neither touches noise -- the
    // headline question each test below answers is whether that reaches
    // genuine three-way JS/CPU/GPU parity (comparing directly against the
    // real, untouched cartalith_terrain functions) or needs its own
    // GPU-vs-CPU-twin carve-out like milestones 1-3.

    /// Shared setup for the resistance kernel's (`gpu_resistance.wgsl`)
    /// tests -- same skip-on-`None` convention as [`try_gpu`].
    fn try_gpu_resistance() -> Option<GpuContext> {
        init_gpu_resistance().ok()
    }

    /// Shared setup for the gauss-blur kernel's (`gpu_gauss_blur.wgsl`)
    /// tests -- its own `GpuBlurContext` (two pipelines, box_h/box_v), not
    /// the single-pipeline `GpuContext` the other milestones share.
    fn try_gpu_blur() -> Option<GpuBlurContext> {
        init_gpu_gauss_blur().ok()
    }

    /// Deterministic pseudo-random-looking f32 field in [0,1] -- not real
    /// noise (no dependency on `cartalith-noise` needed here), just enough
    /// spatial variation that a mis-wired buffer or a swapped x/y index
    /// would show up as a real mismatch rather than passing by coincidence
    /// on a flat/uniform field.
    fn synthetic_field(n: usize, salt: u32) -> Vec<f32> {
        (0..n)
            .map(|i| {
                let x = (i as u32).wrapping_mul(2654435761).wrapping_add(salt);
                ((x >> 8) & 0xFFFF) as f32 / 65535.0
            })
            .collect()
    }

    /// Protects: milestone 4's true three-way parity bar -- GPU output
    /// matches the REAL, JS-matching cartalith_terrain::gauss_blur
    /// directly (not a GPU-shaped CPU twin), across wrapped/unwrapped and
    /// two radii.
    #[test]
    fn gpu_gauss_blur_matches_real_cpu_gauss_blur() {
        let Some(ctx) = try_gpu_blur() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let n = (w * h) as usize;
        let src = synthetic_field(n, 7);

        for &(radius, wrap) in &[(12.0f64, false), (12.0, true), (48.0, false)] {
            let gpu = dispatch_gpu_gauss_blur(&ctx, &src, radius, w, h, wrap);
            // The REAL comparison: the untouched, JS-matching CPU function,
            // not a GPU-shaped twin.
            let real_cpu = cartalith_terrain::gauss_blur(&src, radius, w as usize, h as usize, wrap);

            let mut max_abs_diff = 0.0f64;
            let mut mismatches = 0usize;
            for (g, c) in gpu.iter().zip(real_cpu.iter()) {
                let d = ((*g as f64) - (*c as f64)).abs();
                if d > BLUR_TOLERANCE {
                    mismatches += 1;
                }
                if d > max_abs_diff {
                    max_abs_diff = d;
                }
            }
            eprintln!(
                "gpu_gauss_blur vs REAL cartalith_terrain::gauss_blur, radius={radius} wrap={wrap}, {w}x{h}: {mismatches}/{n} cells exceed tol={BLUR_TOLERANCE}, max_abs_diff={max_abs_diff}"
            );
            assert_eq!(
                mismatches, 0,
                "gpu_gauss_blur diverged from the REAL CPU gauss_blur beyond {BLUR_TOLERANCE} at radius={radius} wrap={wrap} -- see max_abs_diff above"
            );
        }
    }

    /// Protects: the GPU kernel's own internal correctness against a
    /// same-shape CPU reimplementation.
    /// Independent of the three-way question above: confirms the GPU
    /// kernel itself is internally correct against a same-shape CPU
    /// reimplementation, so a three-way regression (if the real CPU
    /// gauss_blur's own behaviour ever legitimately changes) doesn't
    /// silently take this kernel's own correctness signal down with it.
    #[test]
    fn gpu_gauss_blur_matches_gpu_shaped_cpu_twin() {
        let Some(ctx) = try_gpu_blur() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (256u32, 256u32);
        let n = (w * h) as usize;
        let src = synthetic_field(n, 11);
        let gpu = dispatch_gpu_gauss_blur(&ctx, &src, 10.0, w, h, false);
        let twin = gpu_gauss_blur_grid_cpu(&src, 10.0, w, h, false);
        for (g, t) in gpu.iter().zip(twin.iter()) {
            assert!((g - t).abs() < 1e-4, "gpu vs same-shape CPU twin diverged: {g} vs {t}");
        }
    }

    /// Protects: Ruling EZ item 3's cross-device blur. With the box
    /// normaliser uploaded from the CPU ([`blur_norm`]) the kernel is plain
    /// f32 adds and one multiply per pass, so it must equal its f32 CPU twin
    /// **bit for bit** at every box radius, on both edge modes. Before the
    /// change the in-shader division made the flexure blur's radius differ
    /// between the RX 7800 XT and the Adreno 630 (`PERFORMANCE_BENCHMARKS.md`
    /// §12.8). Run it on a handset (`cargo ndk ... test`) to check a device.
    #[test]
    fn gpu_gauss_blur_is_bit_identical_to_its_twin_at_every_box_radius() {
        let Some(ctx) = try_gpu_blur() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (97u32, 61u32);
        let src = synthetic_field((w * h) as usize, 17);
        // Box radii 1..=19 (`pr = round(radius / 1.6)`), the range the
        // generator's base and flexure blurs reach at the shipped sizes.
        for pr in 1..=19 {
            let radius = pr as f64 * 1.6;
            for wrap in [false, true] {
                let gpu = dispatch_gpu_gauss_blur(&ctx, &src, radius, w, h, wrap);
                let twin = gpu_gauss_blur_grid_cpu(&src, radius, w, h, wrap);
                assert!(gpu == twin, "box radius {pr}, wrap {wrap}: the GPU blur is not its f32 twin's bits");
            }
        }
    }

    /// Protects: [`blur_norm`] is the correctly rounded f32 reciprocal of
    /// `2 pr + 1`, as literal bit patterns (computed independently, 1/3, 1/19
    /// and 1/39 rounded to nearest f32).
    #[test]
    fn blur_norm_is_the_correctly_rounded_reciprocal() {
        assert_eq!(blur_norm(1).to_bits(), 0x3eaa_aaab);
        assert_eq!(blur_norm(9).to_bits(), 0x3d57_9436);
        assert_eq!(blur_norm(19).to_bits(), 0x3cd2_0d21);
    }

    /// Protects: `dispatch_gpu_gauss_blur`'s `radius<1.0` early return
    /// mirrors `gauss_blur`'s own early-exit copy exactly.
    #[test]
    fn gpu_gauss_blur_r_below_one_is_unmodified_copy() {
        let Some(ctx) = try_gpu_blur() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let src = synthetic_field(64, 3);
        let out = dispatch_gpu_gauss_blur(&ctx, &src, 0.5, 8, 8, false);
        assert_eq!(out, src, "radius<1 must be an unmodified copy, matching cartalith_terrain::gauss_blur's own early exit");
    }

    /// Protects: same input dispatched twice produces byte-identical
    /// blurred output.
    #[test]
    fn gpu_gauss_blur_deterministic_across_runs() {
        let Some(ctx) = try_gpu_blur() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let src = synthetic_field(64 * 64, 5);
        let a = dispatch_gpu_gauss_blur(&ctx, &src, 12.0, 64, 64, false);
        let b = dispatch_gpu_gauss_blur(&ctx, &src, 12.0, 64, 64, false);
        assert_eq!(a, b, "same input must produce identical GPU output across runs");
    }

    /// Protects: milestone 4's true three-way parity bar for resistance --
    /// GPU output matches the REAL cartalith_terrain::compute_resistance
    /// directly, including plates with negative `base` (oceanic crust)
    /// that exercise the `.max(0.0)` clamp.
    #[test]
    fn gpu_compute_resistance_matches_real_cpu_compute_resistance() {
        let Some(ctx) = try_gpu_resistance() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (512u32, 512u32);
        let n = (w * h) as usize;
        let num_plates = 9usize;
        let plate_id_u16: Vec<u16> = (0..n).map(|i| (i % num_plates) as u16).collect();
        let plate_id_u32: Vec<u32> = plate_id_u16.iter().map(|&p| u32::from(p)).collect();
        let age = synthetic_field(n, 13);
        // Real Plate structs, some with negative base (oceanic crust) --
        // compute_resistance's `.max(0.0)` clamp only matters if a real
        // test exercises a negative value, not just positive ones.
        let plates: Vec<cartalith_terrain::Plate> = (0..num_plates)
            .map(|k| cartalith_terrain::Plate {
                x: 0.0,
                y: 0.0,
                vx: 0.0,
                vy: 0.0,
                base: (k as f64 - 4.0) * 0.3, // spans negative and positive
            })
            .collect();
        let crustal_per_plate: Vec<f32> = plates.iter().map(|p| p.base.max(0.0) as f32).collect();

        let gpu = dispatch_gpu_resistance(&ctx, w, h, &plate_id_u32, &age, &crustal_per_plate);
        let real_cpu = cartalith_terrain::compute_resistance(w as usize, h as usize, &plate_id_u16, &plates, &age);

        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        for (g, c) in gpu.iter().zip(real_cpu.iter()) {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > RESISTANCE_TOLERANCE {
                mismatches += 1;
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_compute_resistance vs REAL cartalith_terrain::compute_resistance, {w}x{h}: {mismatches}/{n} cells exceed tol={RESISTANCE_TOLERANCE}, max_abs_diff={max_abs_diff}"
        );
        assert_eq!(mismatches, 0, "gpu_compute_resistance diverged from the REAL CPU function beyond {RESISTANCE_TOLERANCE}");
    }

    /// Shared setup for the JFA plate-assignment kernel's
    /// (`gpu_jfa_plates.wgsl`) tests -- same skip-on-`None` convention as
    /// [`try_gpu`].
    fn try_gpu_jfa_plates() -> Option<GpuContext> {
        init_gpu_jfa_plates().ok()
    }

    /// Deterministic scattered plate positions across a `w`x`h` grid --
    /// real spatial spread (not all-at-origin like the resistance test's
    /// simpler setup), needed for JFA's nearest-seed behaviour to actually
    /// be exercised.
    fn scattered_plates(np: usize, w: u32, h: u32, salt: u32) -> (Vec<f32>, Vec<f32>) {
        let mut px = Vec::with_capacity(np);
        let mut py = Vec::with_capacity(np);
        for p in 0..np {
            let hx = (p as u32).wrapping_mul(2654435761).wrapping_add(salt);
            let hy = (p as u32).wrapping_mul(40503).wrapping_add(salt).wrapping_mul(2246822519);
            px.push(((hx >> 8) & 0xFFFF) as f32 / 65535.0 * w as f32);
            py.push(((hy >> 8) & 0xFFFF) as f32 / 65535.0 * h as f32);
        }
        (px, py)
    }

    /// Protects: `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 5's actual headline
    /// question: `assign_plates` (CPU, in-place-mutation JFA) and
    /// [`dispatch_gpu_assign_plates`] (GPU, double-buffered JFA) are two
    /// DIFFERENT completions of the jump-flood algorithm -- three-way
    /// JS/CPU/GPU exact parity (milestone 4's result for `gauss_blur`/
    /// `compute_resistance`) is not expected here, and this test doesn't
    /// attempt it. Instead: measure each variant's real mismatch rate
    /// against brute-force exact-nearest-plate ground truth, and measure
    /// GPU-vs-CPU directly, all with real numbers rather than an assumed
    /// "GPU-vs-CPU-twin, ignore CPU" framing.
    #[test]
    fn gpu_jfa_plates_vs_cpu_jfa_vs_brute_force_ground_truth() {
        // Protects: milestone 5's headline question -- both JFA variants
        // (GPU double-buffered, CPU in-place) stay within JFA's known
        // approximation error against brute-force exact-nearest ground truth,
        // measured directly rather than assumed from a GPU-vs-CPU-twin frame.
        let Some(ctx) = try_gpu_jfa_plates() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        for (w, h, np, salt) in [(512u32, 512u32, 14usize, 71u32), (512, 512, 40, 137), (1024, 768, 22, 5)] {
            let n = (w * h) as usize;
            let (px, py) = scattered_plates(np, w, h, salt);

            let gpu = dispatch_gpu_assign_plates(&ctx, w, h, &px, &py, None, None, false);
            let truth = brute_force_nearest_plate(w, h, &px, &py, None, None, false);

            let plates: Vec<cartalith_terrain::Plate> =
                px.iter().zip(py.iter()).map(|(&x, &y)| cartalith_terrain::Plate {
                    x: x as f64,
                    y: y as f64,
                    vx: 0.0,
                    vy: 0.0,
                    base: 0.0,
                }).collect();
            let cpu = cartalith_terrain::assign_plates(w as usize, h as usize, false, &plates, None, None);

            let mut gpu_vs_truth = 0usize;
            let mut cpu_vs_truth = 0usize;
            let mut gpu_vs_cpu = 0usize;
            for i in 0..n {
                if gpu[i] != truth[i] {
                    gpu_vs_truth += 1;
                }
                if cpu[i] as i32 != truth[i] {
                    cpu_vs_truth += 1;
                }
                if gpu[i] != cpu[i] as i32 {
                    gpu_vs_cpu += 1;
                }
            }
            eprintln!(
                "gpu_jfa_plates {w}x{h} ({np} plates, salt={salt}): gpu_vs_brute_force={gpu_vs_truth}/{n} ({:.4}%), cpu_vs_brute_force={cpu_vs_truth}/{n} ({:.4}%), gpu_vs_cpu={gpu_vs_cpu}/{n} ({:.4}%)",
                100.0 * gpu_vs_truth as f64 / n as f64,
                100.0 * cpu_vs_truth as f64 / n as f64,
                100.0 * gpu_vs_cpu as f64 / n as f64,
            );
            // Both JFA variants are *approximations* of brute-force nearest
            // -- a small, real mismatch rate (boundary cells equidistant or
            // near-equidistant between two plates) is expected and correct
            // behaviour, not a bug. JFA's own literature puts this at a
            // fraction of a percent for reasonable seed counts/grid sizes;
            // assert a generous ceiling that would catch a genuinely broken
            // implementation (e.g. a mis-wired buffer producing near-random
            // output) without false-failing on JFA's known, real
            // approximation error.
            assert!(
                (gpu_vs_truth as f64 / n as f64) < 0.05,
                "GPU JFA mismatch rate against brute-force truth ({:.4}%) at {w}x{h}/{np} plates is far higher than JFA's known approximation error -- likely a real bug, not expected imprecision",
                100.0 * gpu_vs_truth as f64 / n as f64
            );
        }
    }

    /// Protects: same plate positions dispatched twice produce
    /// byte-identical GPU JFA assignment.
    #[test]
    fn gpu_jfa_plates_determinism() {
        let Some(ctx) = try_gpu_jfa_plates() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h) = (256u32, 256u32);
        let (px, py) = scattered_plates(9, w, h, 5);
        let a = dispatch_gpu_assign_plates(&ctx, w, h, &px, &py, None, None, false);
        let b = dispatch_gpu_assign_plates(&ctx, w, h, &px, &py, None, None, false);
        assert_eq!(a, b, "same input must produce identical GPU JFA output across runs");
    }

    /// Protects: world-wrap (`OUTSTANDING_WORK.md` §2.11, alignment audit A1). On a
    /// world map the x axis is a cylinder, so a cell just left of the seam can
    /// belong to a plate whose centre sits just right of it. The kernel used
    /// to ignore `world` entirely, which put every such cell on the nearest
    /// plate of a *flat* sheet instead.
    ///
    /// The cells this test is about are the ones the wrap actually decides:
    /// where brute-force nearest on the cylinder and on the flat sheet
    /// disagree. There the GPU must side with the cylinder. Everywhere else
    /// it is held to the same JFA approximation ceiling as the flat test
    /// above, and to the CPU `assign_plates(world=true)` it stands in for.
    /// Two cases: no warp, and a warp large enough to move cells across a
    /// plate boundary, since the engine hands the kernel both.
    #[test]
    fn gpu_jfa_plates_world_wrap_sides_with_the_cylinder() {
        // Protects: OUTSTANDING_WORK.md §2.11 (alignment audit A1) -- on the
        // cells the wrap actually decides, the GPU sides with the cylinder
        // (not a flat sheet), for both no-warp and warped cases; the fixture
        // itself is checked to have enough wrap-decided cells to be a real
        // test, not a vacuous one.
        let Some(ctx) = try_gpu_jfa_plates() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (w, h, np) = (256u32, 128u32, 14usize);
        let n = (w * h) as usize;
        let (px, py) = scattered_plates(np, w, h, 71);
        let wx: Vec<f32> = (0..n).map(|i| 6.0 * ((i / w as usize) as f32 * 0.11).sin()).collect();
        let wy: Vec<f32> = (0..n).map(|i| 6.0 * ((i % w as usize) as f32 * 0.07).cos()).collect();
        let plates: Vec<cartalith_terrain::Plate> = px
            .iter()
            .zip(py.iter())
            .map(|(&x, &y)| cartalith_terrain::Plate { x: x as f64, y: y as f64, vx: 0.0, vy: 0.0, base: 0.0 })
            .collect();

        for (label, warp_x, warp_y) in [("no warp", None, None), ("warped", Some(wx.as_slice()), Some(wy.as_slice()))] {
            let gpu = dispatch_gpu_assign_plates(&ctx, w, h, &px, &py, warp_x, warp_y, true);
            let cylinder = brute_force_nearest_plate(w, h, &px, &py, warp_x, warp_y, true);
            let flat = brute_force_nearest_plate(w, h, &px, &py, warp_x, warp_y, false);
            let cpu = cartalith_terrain::assign_plates(w as usize, h as usize, true, &plates, warp_x, warp_y);

            let decided: Vec<usize> = (0..n).filter(|&i| cylinder[i] != flat[i]).collect();
            let sided = decided.iter().filter(|&&i| gpu[i] == cylinder[i]).count();
            let off_truth = (0..n).filter(|&i| gpu[i] != cylinder[i]).count();
            let off_cpu = (0..n).filter(|&i| gpu[i] != cpu[i] as i32).count();
            eprintln!(
                "gpu_jfa_plates world {w}x{h} ({label}): wrap decides {} cells, GPU sides with the cylinder on {sided}; \
                 gpu_vs_cylinder_truth={off_truth}/{n}, gpu_vs_cpu_world={off_cpu}/{n}",
                decided.len()
            );
            // The fixture has to reach the code: with no cell the wrap
            // decides, a kernel that ignores `world` passes too.
            assert!(decided.len() > 100, "{label}: only {} cells depend on the wrap -- the fixture tests nothing", decided.len());
            assert!(
                sided * 100 >= decided.len() * 95,
                "{label}: the GPU sided with the cylinder on only {sided} of the {} cells the wrap decides -- \
                 world-wrap is not reaching the kernel",
                decided.len()
            );
            assert!((off_truth as f64 / n as f64) < 0.05, "{label}: GPU vs cylinder truth {off_truth}/{n}");
            assert!((off_cpu as f64 / n as f64) < 0.05, "{label}: GPU vs CPU assign_plates(world) {off_cpu}/{n}");
        }
    }

    /// Protects: real timing, same honest methodology every prior milestone used.
    /// JFA's pass count scales with `log2(max(w,h))`, not O(1) like the
    /// single-pass kernels milestones 1-4 measured -- report what's
    /// actually measured, don't assume the earlier ratios carry over.
    #[test]
    fn measured_gpu_jfa_plates_vs_cpu_timing() {
        // Protects: real dispatch/readback overhead for `gpu_jfa_plates`
        // across four field sizes, reporting the real per-size JFA pass
        // count rather than assuming the O(1) single-pass ratios from
        // milestones 1-4 carry over.
        let Some(ctx) = try_gpu_jfa_plates() else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        // Warm up: first dispatch pays one-time pipeline/driver JIT cost.
        let (wx, wy) = scattered_plates(8, 64, 64, 1);
        let _ = dispatch_gpu_assign_plates(&ctx, 64, 64, &wx, &wy, None, None, false);
        let quote = timings_quotable("measured_gpu_jfa_plates_vs_cpu_timing");
        if quote {
            eprintln!("gpu_jfa_plates {}", device_note(&ctx.adapter_name, ctx.adapter_backend, ctx.device_type));
        }

        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let np = 24usize;
            let (px, py) = scattered_plates(np, w, h, 999);
            let plates: Vec<cartalith_terrain::Plate> =
                px.iter().zip(py.iter()).map(|(&x, &y)| cartalith_terrain::Plate {
                    x: x as f64,
                    y: y as f64,
                    vx: 0.0,
                    vy: 0.0,
                    base: 0.0,
                }).collect();

            let n = (w * h) as usize;
            let (gpu_t, gpu) = timed_for(quote, || dispatch_gpu_assign_plates(&ctx, w, h, &px, &py, None, None, false));
            let (cpu_t, cpu) =
                timed_for(quote, || cartalith_terrain::assign_plates(w as usize, h as usize, false, &plates, None, None));

            assert_eq!(gpu.len(), n, "GPU plate map is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu.len(), n, "CPU plate map is the wrong length -- the call that was timed produced nothing usable");

            // The timed GPU plate map must also be right: JFA is an approximation, so (as in
            // `gpu_jfa_plates_vs_cpu_jfa_vs_brute_force_ground_truth`) it is held to the same
            // generous 5% ceiling against brute-force exact-nearest, which a mis-wired or
            // empty dispatch exceeds by far. The two JFA variants are not expected to agree
            // cell for cell, so GPU-vs-CPU exactness is not asserted.
            let truth = brute_force_nearest_plate(w, h, &px, &py, None, None, false);
            let wrong = gpu.iter().zip(&truth).filter(|(g, t)| g != t).count();
            assert!(
                (wrong as f64 / n as f64) < 0.05,
                "GPU JFA plate map at {w}x{h} disagrees with brute-force nearest on {wrong}/{n} cells"
            );

            let max_dim = w.max(h) as f64;
            let passes = max_dim.log2().ceil() as u32;
            if quote {
                eprintln!(
                    "{w}x{h} ({n} cells, {passes} JFA passes, {np} plates): GPU dispatch+readback = {gpu_t}, CPU (single-thread, in-place JFA) = {cpu_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_t, gpu_t)
                );
            }
        }
    }

    /// Protects: same plate_id/age/crustal_per_plate dispatched twice
    /// produce byte-identical GPU resistance output.
    #[test]
    fn gpu_compute_resistance_deterministic_across_runs() {
        let Some(ctx) = try_gpu_resistance() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let n = 64 * 64;
        let plate_id: Vec<u32> = (0..n).map(|i| (i % 5) as u32).collect();
        let age = synthetic_field(n, 17);
        let crustal_per_plate = vec![0.2f32, 0.5, 0.0, 0.9, 0.35];
        let a = dispatch_gpu_resistance(&ctx, 64, 64, &plate_id, &age, &crustal_per_plate);
        let b = dispatch_gpu_resistance(&ctx, 64, 64, &plate_id, &age, &crustal_per_plate);
        assert_eq!(a, b, "same input must produce identical GPU output across runs");
    }

    /// Protects: measures, does not gate: dispatch plus readback time for `gpu_gauss_blur` and
    /// `gpu_compute_resistance` against their real CPU counterparts at four field sizes. The
    /// only assertions are the four output lengths and GPU/CPU agreement (`BLUR_TOLERANCE`,
    /// `RESISTANCE_TOLERANCE`); timing is never asserted and figures print only when
    /// `timings_quotable` allows. The comment this replaces cited figures (0.38x, 0.24x, 0.13x) to root
    /// `CLAUDE.md`'s preflight table; no source found at this line (that file carries no such
    /// table or figures), so they are not repeated here.
    #[test]
    fn measured_gpu_blur_and_resistance_timing() {
        let (Some(blur_ctx), Some(res_ctx)) = (try_gpu_blur(), try_gpu_resistance()) else {
            eprintln!("no GPU available -- skipping timing measurement");
            return;
        };
        let quote = timings_quotable("measured_gpu_blur_and_resistance_timing");
        if quote {
            eprintln!(
                "gpu_gauss_blur + gpu_compute_resistance {}",
                device_note(&blur_ctx.adapter_name, blur_ctx.adapter_backend, blur_ctx.device_type)
            );
        }
        for &(w, h) in &[(128u32, 128u32), (512, 512), (1024, 1024), (2048, 2048)] {
            let n = (w * h) as usize;
            let src = synthetic_field(n, 23);

            let (gpu_blur_t, gpu_blur) =
                timed_for(quote, || dispatch_gpu_gauss_blur(&blur_ctx, &src, 12.0, w, h, false));
            let (cpu_blur_t, cpu_blur) =
                timed_for(quote, || cartalith_terrain::gauss_blur(&src, 12.0, w as usize, h as usize, false));
            assert_eq!(gpu_blur.len(), n, "GPU blur is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu_blur.len(), n, "CPU blur is the wrong length -- the call that was timed produced nothing usable");
            assert_matches_cpu(&gpu_blur, &cpu_blur, BLUR_TOLERANCE, &format!("gpu_gauss_blur {w}x{h}"));
            if quote {
                eprintln!(
                    "gpu_gauss_blur {w}x{h}: GPU = {gpu_blur_t}, CPU (real, running-sum) = {cpu_blur_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_blur_t, gpu_blur_t)
                );
            }

            let num_plates = 9usize;
            let plate_id_u32: Vec<u32> = (0..n).map(|i| (i % num_plates) as u32).collect();
            let plate_id_u16: Vec<u16> = plate_id_u32.iter().map(|&p| p as u16).collect();
            let age = synthetic_field(n, 29);
            let plates: Vec<cartalith_terrain::Plate> = (0..num_plates)
                .map(|k| cartalith_terrain::Plate { x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, base: (k as f64 - 4.0) * 0.3 })
                .collect();
            let crustal_per_plate: Vec<f32> = plates.iter().map(|p| p.base.max(0.0) as f32).collect();

            let (gpu_res_t, gpu_res) =
                timed_for(quote, || dispatch_gpu_resistance(&res_ctx, w, h, &plate_id_u32, &age, &crustal_per_plate));
            let (cpu_res_t, cpu_res) = timed_for(quote, || {
                cartalith_terrain::compute_resistance(w as usize, h as usize, &plate_id_u16, &plates, &age)
            });
            assert_eq!(gpu_res.len(), n, "GPU resistance is the wrong length -- the dispatch that was timed produced nothing usable");
            assert_eq!(cpu_res.len(), n, "CPU resistance is the wrong length -- the call that was timed produced nothing usable");
            assert_matches_cpu(&gpu_res, &cpu_res, RESISTANCE_TOLERANCE, &format!("gpu_compute_resistance {w}x{h}"));
            if quote {
                eprintln!(
                    "gpu_compute_resistance {w}x{h}: GPU = {gpu_res_t}, CPU (real, rayon) = {cpu_res_t}, ratio (CPU/GPU) = {}",
                    ratio(cpu_res_t, gpu_res_t)
                );
            }
        }
    }

    // GPU_LAYER_INTEGRATION_SCOPE.md milestone 7: simulate_weather's inner
    // loop. No noise dependency (grepped: cartalith-climate doesn't import
    // cartalith-noise), so verified directly against the REAL, untouched
    // cartalith_climate::simulate_weather -- same discipline milestone 4
    // used for gauss_blur/compute_resistance, not a GPU-vs-CPU-twin
    // carve-out.

    /// Shared correctness-test fixture for the weather-loop kernel: returns
    /// `(gw, gh, field, params)`.
    fn weather_test_field_and_params() -> (usize, usize, Vec<f32>, cartalith_climate::WeatherParams) {
        // Same field/params as cartalith-climate's own
        // golden_parity_weather.rs::simulate_weather_case_0 -- a real,
        // already-trusted input, not synthesized fresh for this test.
        let field: Vec<f32> = vec![
            0.30000001192092896, 0.41398876905441284, 0.5219740271568298, 0.618268609046936, 0.6978008151054382,
            0.7563819885253906, 0.7909267544746399, 0.7996158003807068, 0.7819914817810059, 0.7389820218086243,
            0.672852635383606, 0.5870860815048218, 0.4861995279788971, 0.37550634145736694, 0.33916351199150085,
            0.45177075266838074, 0.5563846826553345, 0.6474955081939697, 0.7203047275543213, 0.7709776163101196,
            0.7968454957008362, 0.7965459227561951, 0.770094633102417, 0.7188847661018372, 0.6456133723258972,
            0.5541395545005798, 0.44928085803985596, 0.3365600109100342, 0.3780863881111145, 0.48862019181251526,
            0.589219868183136, 0.6745871901512146, 0.7402260303497314, 0.7826793789863586, 0.7997113466262817,
            0.7904249429702759, 0.7553091645240784, 0.6962136030197144, 0.6162505149841309, 0.5196314454078674,
            0.4114449620246887, 0.30261099338531494, 0.41652944684028625, 0.5243106484413147, 0.620278000831604,
            0.699377179145813, 0.7574422955513, 0.7914152145385742, 0.799506664276123, 0.7812904715538025,
            0.737726092338562, 0.6711078882217407, 0.5849444270133972, 0.48377376794815063, 0.372924268245697,
            0.34176596999168396, 0.45425650477409363, 0.5586227774620056, 0.6493681073188782, 0.7217131853103638,
            0.7718478441238403, 0.7971315383911133, 0.7962327599525452, 0.7691987752914429, 0.7174533605575562,
            0.643721878528595, 0.5518875122070312, 0.44678691029548645, 0.33395546674728394, 0.38066428899765015,
            0.49103569984436035, 0.5913457870483398, 0.6763115525245667, 0.741457998752594, 0.7833540439605713,
            0.7997932434082031, 0.7899097204208374, 0.7542240023612976, 0.6946155428886414, 0.614223837852478,
        ];
        let p = cartalith_climate::WeatherParams {
            world: false,
            lat_n: 55.0,
            lat_s: 5.0,
            pole_temp: -25.0,
            equator_temp: 30.0,
            tilt_deg: 23.4,
            rotation_hours: 24.0,
            lapse_rate: 6.5,
            sea_level: 0.42,
            peak_m: 4000.0,
            wind_manual: false,
            wind_dir_deg: 0.0,
            press_k: 0.6,
            ocean_hum: 1.0,
            evap: 0.12,
            ocean: 1.0,
            rain_k: 1.0,
            rain_dep: 0.35,
            bulk_evap: true,
            terrain_wind_deflection: false,
            currents: false,
            current_k: 1.0,
            shelf: cartalith_climate::SHELF,
        };
        (10, 8, field, p)
    }

    /// Protects: milestone 7's true parity bar -- GPU weather-loop output
    /// matches the REAL, untouched cartalith_climate::simulate_weather
    /// directly at production iters=70 (not the golden test's iters=5),
    /// within a tolerance derived from an actually-measured max_abs_diff.
    #[test]
    fn gpu_weather_loop_matches_real_cpu_simulate_weather() {
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let (gw, gh, field, p) = weather_test_field_and_params();
        // Real production default (cartalith-engine's WorldParams::default,
        // `w_iters: 70`), not the golden test's own iters=5 -- exercises the
        // full compounding-over-iterations case this milestone cares about.
        let iters = 70;

        let grid = cartalith_climate::build_weather_grid(gw, gh, &field, 0.0, &p);
        let (_w, rain) = simulate_weather_loop_gpu_with(
            &gpu,
            &grid.eh,
            &grid.tc,
            &grid.sst_evap,
            &grid.wx,
            &grid.wy,
            &grid.w_init,
            grid.ww as u32,
            grid.wh as u32,
            iters,
            grid.sea as f32,
            grid.ocean_hum as f32,
            grid.evap as f32,
            grid.ocean as f32,
            grid.rain_k as f32,
            grid.dry as f32,
            grid.step as f32,
            grid.bulk_evap,
            grid.wrap_x,
        )
        .expect("the weather loop must complete on this device");
        let gpu_result =
            cartalith_climate::finish_weather_grid(&grid.eh, rain, grid.ww, grid.wh, grid.wrap_x, grid.sea, gw, gh);

        // The REAL comparison: the untouched CPU function, not a GPU-shaped
        // twin -- same discipline milestone 4 used.
        let cpu_result = cartalith_climate::simulate_weather(gw, gh, &field, iters, 0.0, &p);

        let mut max_abs_diff = 0.0f64;
        let mut mismatches = 0usize;
        // Measured, not guessed (same discipline as every tolerance in this
        // crate): real max_abs_diff observed here is ~1.8e-7 -- essentially
        // f32 machine epsilon, milestone 3's HEIGHT_TOLERANCE territory, not
        // milestone 2's WARP_TOLERANCE compounding-noise territory. Bounded,
        // non-chaotic arithmetic (gather/advect/deposit, no nested noise
        // evaluations) turns out not to compound meaningfully across 70
        // iterations, the same finding milestone 4 made for gauss_blur's
        // direct-sum-in-f32 vs running-sum-in-f64 gap. ~50x headroom over
        // the observed value.
        const WEATHER_TOLERANCE: f64 = 1e-5;
        for (i, (g, c)) in gpu_result.iter().zip(cpu_result.iter()).enumerate() {
            let d = ((*g as f64) - (*c as f64)).abs();
            if d > WEATHER_TOLERANCE {
                mismatches += 1;
                if mismatches <= 5 {
                    eprintln!("  mismatch at {i}: gpu={g} cpu={c} diff={d}");
                }
            }
            if d > max_abs_diff {
                max_abs_diff = d;
            }
        }
        eprintln!(
            "gpu_weather_loop vs REAL cartalith_climate::simulate_weather, {gw}x{gh} (coarse {}x{}), iters={iters}: {mismatches}/{} cells exceed tol={WEATHER_TOLERANCE}, max_abs_diff={max_abs_diff}",
            grid.ww, grid.wh, gpu_result.len()
        );
        assert_eq!(
            mismatches, 0,
            "gpu_weather_loop diverged from the REAL CPU simulate_weather beyond {WEATHER_TOLERANCE} -- see max_abs_diff above"
        );
    }

    /// Protects: real dispatch timing at a production 2048x2048 source
    /// map, at the loop's own working size (the coarse grid is capped at
    /// min(gw,240), so this single real measurement is the meaningful
    /// data point -- not four repeats of essentially the same number).
    #[test]
    fn gpu_weather_loop_real_timing() {
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        // A production-scale source map (2048x2048, this session's own
        // default resolution), NOT the tiny 10x8 correctness-test field --
        // `simulate_weather`'s coarse grid is capped at min(gw,240), so a
        // small source field would understate the real per-iteration
        // working-set size this kernel actually runs at in practice.
        let (gw, gh) = (2048usize, 2048usize);
        let field = synthetic_field(gw * gh, 41);
        let (_, _, _, p) = weather_test_field_and_params();
        let iters = 70;
        let grid = cartalith_climate::build_weather_grid(gw, gh, &field, 0.0, &p);

        let t0 = Instant::now();
        let _ = simulate_weather_loop_gpu_with(
            &gpu,
            &grid.eh,
            &grid.tc,
            &grid.sst_evap,
            &grid.wx,
            &grid.wy,
            &grid.w_init,
            grid.ww as u32,
            grid.wh as u32,
            iters,
            grid.sea as f32,
            grid.ocean_hum as f32,
            grid.evap as f32,
            grid.ocean as f32,
            grid.rain_k as f32,
            grid.dry as f32,
            grid.step as f32,
            grid.bulk_evap,
            grid.wrap_x,
        );
        let gpu_time = t0.elapsed();

        let t1 = Instant::now();
        let _ = cartalith_climate::simulate_weather(gw, gh, &field, iters, 0.0, &p);
        let cpu_time = t1.elapsed();

        // Real, honest finding: unlike every prior GPU milestone, this
        // kernel's own working grid (ww x wh) is capped at min(gw,240) --
        // for any square map at gw>=240 (every size this port's own
        // resolution presets offer, 512 through 8192), the coarse loop's
        // actual per-iteration work is CONSTANT regardless of map
        // resolution. Testing at 128/512/1024/2048 (this session's usual
        // sweep) would not show meaningfully different LOOP timing across
        // those sizes -- the coarse grid barely changes size once gw
        // exceeds 240 -- so this single real measurement at the actual
        // working size is the meaningful data point, not four repeats of
        // essentially the same number. `generate_terrain`'s own end-to-end
        // timing DOES still vary with gw/gh, via every other GPU-wired
        // stage plus finish_weather_grid's O(gw*gh) upsample, just not via
        // this kernel's own loop.
        eprintln!(
            "gpu_weather_loop coarse grid {}x{}, iters={iters} (source map {gw}x{gh}): GPU = {:?}, CPU (real) = {:?}, ratio (CPU/GPU) = {:.2}x",
            grid.ww,
            grid.wh,
            gpu_time,
            cpu_time,
            cpu_time.as_secs_f64() / gpu_time.as_secs_f64().max(1e-9)
        );
    }

    // ---- GPU_LAYER_INTEGRATION_SCOPE.md milestone 9: flow accumulation ----

    /// A smoothed height field with real drainage structure.
    /// [`synthetic_field`]'s raw per-cell hash is white noise: almost every
    /// cell is a local pit or one step from one, so flow paths are ~1 cell
    /// long and NEITHER the CPU function's descending walk NOR the GPU
    /// kernel's pointer doubling gets exercised at all. Blurring produces
    /// basins with flow paths hundreds of cells long -- the case that
    /// actually distinguishes the two algorithms.
    ///
    /// `fine_weight` sets how pitted the result is, and that turns out to
    /// be the variable that actually matters here: a rough field drains in
    /// short hops into thousands of local pits (short pointer chains, small
    /// accumulations), a smooth one drains across most of the grid into a
    /// handful of outlets (chains hundreds of cells long, accumulations
    /// four orders of magnitude larger, and correspondingly deeper `f32`
    /// summation chains on the CPU side). Both regimes are tested, because
    /// only the second one really stresses either algorithm.
    ///
    /// The result is min-max normalised to `[0, 1]` so every caller's
    /// height scale (and so every `drop` the kernels compare) is the same
    /// regardless of `fine_weight`. Deterministic in `(w, h, salt,
    /// fine_weight)` -- same inputs, same bytes, which the bit-reproducibility
    /// test relies on. Test-only: it is a fixture, never a stand-in for a
    /// generated terrain, and the blur used is the real CPU one so the
    /// fixture does not itself depend on any GPU path under test.
    fn drainage_test_field(w: usize, h: usize, salt: u32, fine_weight: f32) -> Vec<f32> {
        // Both blurs pass `wrap_x = false`, deliberately: the field is not
        // periodic in x, so the `world = true` cases in the tests below run
        // the kernels' wrap indexing over a field with a seam -- harmless,
        // because direction and accumulation are defined for any field.
        // sigma 64 cells (labelled judgement): large enough that the broad
        // layer forms a few basins spanning most of a 512x512 grid -- the
        // long-chain regime this fixture exists for.
        let broad = cartalith_terrain::gauss_blur(&synthetic_field(w * h, salt), 64.0, w, h, false);
        // sigma 5 cells (labelled judgement): small-scale relief that, scaled
        // by `fine_weight`, carves local pits into the broad basins. The
        // `salt ^ 0x9E37` (low 16 bits of the golden-ratio constant
        // 0x9E3779B9; a labelled judgement) only has to make this noise
        // field differ from `broad`'s -- any distinct salt would serve.
        let fine = cartalith_terrain::gauss_blur(&synthetic_field(w * h, salt ^ 0x9E37), 5.0, w, h, false);
        let mut f: Vec<f32> = broad.iter().zip(fine.iter()).map(|(&b, &s)| b + fine_weight * s).collect();
        let mn = f.iter().cloned().fold(f32::INFINITY, f32::min);
        let mx = f.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        // 1e-6 floor (labelled judgement): only guards the divide below
        // against a perfectly flat field (`mx == mn`); no field built here
        // comes near it, and a flat field would normalise to all zeros, not
        // to a fabricated slope.
        let range = (mx - mn).max(1e-6);
        for v in f.iter_mut() {
            *v = (*v - mn) / range;
        }
        f
    }

    /// `compute_flow`'s D8 receiver choice, extracted as a reference so the
    /// GPU direction kernel can be checked against it *directly* rather
    /// than only through the accumulation. Deliberately a literal transcript
    /// of the CPU function's inner double loop (same visiting order, same
    /// `f64` arithmetic, same strict `>` first-max-wins tie-break) -- if it
    /// ever drifts from the real one, `gpu_flow_matches_real_cpu_compute_flow`
    /// (which uses the real function, not this) is what catches it.
    ///
    /// Returns, per cell, the row-major index of the steepest strictly-lower
    /// neighbour, or `-1` for a pit/outlet (no neighbour strictly lower).
    /// `-1` is a real sentinel shared with `GpuFlowResult::recv` and
    /// `gpu_flow.wgsl`'s `dir_main`, so the comparison in the test is like
    /// for like; it must never be used as an index. `world` wraps x (the
    /// CPU function's own `world` argument); rows never wrap.
    fn cpu_receivers(gw: usize, gh: usize, field: &[f32], world: bool) -> Vec<i32> {
        // Step lengths indexed `(dy+1)*3 + (dx+1)`: 1 for a cardinal step,
        // sqrt(2) for a diagonal -- the Euclidean D8 distance the height
        // drop is divided by, as in `compute_flow`. The centre entry (0.0)
        // is never read (`dx == 0 && dy == 0` is skipped below).
        let mut d8 = [0f64; 9];
        for dy in -1i32..=1 {
            for dx in -1i32..=1 {
                d8[((dy + 1) * 3 + (dx + 1)) as usize] = (dx as f64).hypot(dy as f64);
            }
        }
        (0..gw * gh)
            .map(|i| {
                let x = (i % gw) as i64;
                let y = (i / gw) as i64;
                let h = field[i] as f64;
                // `best_drop` starts at 0.0 and the test is a strict `>`, so a
                // cell with no strictly lower neighbour keeps `best = -1`
                // (a pit), and the first of several equal drops wins.
                let mut best: i64 = -1;
                let mut best_drop = 0.0f64;
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let mut nx = x + dx;
                        let ny = y + dy;
                        if world {
                            nx = ((nx % gw as i64) + gw as i64) % gw as i64;
                        } else if nx < 0 || nx >= gw as i64 {
                            continue;
                        }
                        if ny < 0 || ny >= gh as i64 {
                            continue;
                        }
                        let j = ny * gw as i64 + nx;
                        let drop = (h - field[j as usize] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
                        if drop > best_drop {
                            best_drop = drop;
                            best = j;
                        }
                    }
                }
                best as i32
            })
            .collect()
    }

    /// The flow-direction half of the redesign: embarrassingly parallel and
    /// a faithful transcript of the CPU inner loop, so this is where the
    /// two algorithms *could* agree exactly. The only thing standing in the
    /// way is that the CPU computes `drop` in `f64` and WGSL has no `f64`
    /// -- so a receiver flips only when two candidate neighbours' drops are
    /// within `f32` rounding of each other. This test measures how often
    /// that really happens rather than assuming it away.
    ///
    /// Protects: `dir_main`'s per-cell D8 receiver against
    /// [`cpu_receivers`] -- zero differing receivers on a rough (`0.25`) and
    /// a smooth (`0.02`) fixture, wrapped and unwrapped. It would go red on
    /// a wrong neighbour order, a dropped wrap modulo or a non-strict
    /// tie-break; it does not cover accumulation (the next tests do).
    #[test]
    fn gpu_flow_directions_match_cpu_receivers() {
        // Protects: the GPU D8 receiver kernel against drift from
        // `cpu_receivers`'s literal-transcript reference, so a mismatch
        // is caught as a real f32-vs-f64 near-tie rather than assumed away.
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let ctx = init_gpu_flow_with(&gpu);
        // 512x512 (labelled judgement): large enough for the smooth fixture's
        // long chains, small enough for the per-cell compare to be quick.
        let (gw, gh) = (512usize, 512usize);

        // `fine` 0.25 = rough, many pits; 0.02 = smooth, few outlets (see
        // `drainage_test_field`). Seed 11 is arbitrary but shared with the
        // sibling flow tests so they all see the same terrain.
        for &(fine, world) in &[(0.25f32, false), (0.25, true), (0.02, false)] {
            let field = drainage_test_field(gw, gh, 11, fine);
            let out = dispatch_gpu_flow(&ctx, gw, gh, &field, None, false, world);
            let cpu = cpu_receivers(gw, gh, &field, world);
            let mismatches = out.recv.iter().zip(cpu.iter()).filter(|(a, b)| a != b).count();
            let pits = cpu.iter().filter(|&&r| r < 0).count();
            eprintln!(
                "gpu_flow directions {gw}x{gh} fine={fine} world={world}: {mismatches}/{} receivers differ from CPU ({pits} pits)",
                cpu.len()
            );
            assert_eq!(
                mismatches, 0,
                "flow direction is a pure per-cell function of the height field -- any mismatch is a real \
                 f32-vs-f64 near-tie, worth investigating rather than tolerating"
            );
        }
    }

    /// The headline correctness check: the GPU accumulation against the
    /// **real, untouched** `cartalith_hydrology::compute_flow`, not a
    /// GPU-shaped CPU twin (milestone 4's discipline). This is a
    /// different-algorithm comparison -- a global descending-height walk
    /// summing in `f32` versus `ceil(log2(n))` pointer-doubling rounds
    /// summing in `u32` fixed point -- so exact equality is not expected;
    /// what is expected, and asserted, is that the two agree to within the
    /// fixed-point quantization the Rust side deliberately chose.
    ///
    /// Protects: the tolerances themselves ([`FLOW_TOLERANCE`] on channel
    /// cells, [`FLOW_ANY_CELL_TOLERANCE`] everywhere) across rain on/off,
    /// wrapped/unwrapped and rough/smooth fixtures. It would go red on a
    /// wrong fixed-point scale or a lost doubling round; it must not be
    /// loosened to make a failure pass -- the constants' own docs say what
    /// each bound was measured against.
    #[test]
    fn gpu_flow_matches_real_cpu_compute_flow() {
        // Protects: the GPU accumulation against the real, untouched
        // `cartalith_hydrology::compute_flow` -- agreement within the
        // fixed-point quantization `FLOW_TOLERANCE`/`FLOW_ANY_CELL_TOLERANCE`
        // deliberately allow, not exact bit equality.
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let ctx = init_gpu_flow_with(&gpu);
        let (gw, gh) = (512usize, 512usize);
        // Seed 23 for rain: arbitrary, distinct from the terrain's seed 11.
        let rain = synthetic_field(gw * gh, 23);

        // Tuples are `(use_rain, world, fine_weight)`. The `fine = 0.02` rows
        // (the last two) are the long-chain regime: a nearly pit-free field
        // where a single outlet drains most of the grid, so the CPU's own
        // f32 accumulation chain is ~1e5 additions deep. That is where the
        // two algorithms' error behaviour actually differs.
        for &(use_rain, world, fine) in &[(false, false, 0.25f32), (true, false, 0.25), (true, true, 0.25), (false, false, 0.02), (true, false, 0.02)] {
            let field = drainage_test_field(gw, gh, 11, fine);
            let out =
                dispatch_gpu_flow(&ctx, gw, gh, &field, if use_rain { Some(&rain) } else { None }, use_rain, world);
            let cpu = cartalith_hydrology::compute_flow(
                gw,
                gh,
                &field,
                if use_rain { Some(&rain) } else { None },
                use_rain,
                world,
            );

            // The channel-initiation threshold splits the two error
            // regimes described on FLOW_TOLERANCE: at and above it, every
            // downstream consumer (channels, water access, route corridors,
            // flood) actually reads the value; below it, the accumulation is
            // a handful of individually-quantized seeds and nothing in the
            // pipeline distinguishes one from the next.
            // 1000.0 = the map width in km this test assumes (a labelled
            // judgement, the same value the downstream-network test uses);
            // `world_gw == gw` is the non-tiled case.
            let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, 1000.0);
            let mut max_abs = 0.0f64;
            let mut max_rel_any = 0.0f64;
            let mut max_rel_channel = 0.0f64;
            let mut over_tol = 0usize;
            let mut cpu_max = 0.0f64;
            for (g, c) in out.acc.iter().zip(cpu.iter()) {
                let (g, c) = (*g as f64, *c as f64);
                cpu_max = cpu_max.max(c);
                let abs = (g - c).abs();
                // Floored at 1.0 (one cell's worth of seed): below that a
                // "relative" error says more about the denominator than
                // about the algorithms.
                let rel = abs / c.abs().max(1.0);
                max_abs = max_abs.max(abs);
                max_rel_any = max_rel_any.max(rel);
                if c >= thresh {
                    max_rel_channel = max_rel_channel.max(rel);
                    if rel > FLOW_TOLERANCE {
                        over_tol += 1;
                    }
                }
            }
            eprintln!(
                "gpu_flow vs REAL compute_flow {gw}x{gh} use_rain={use_rain} world={world} fine={fine}: max_abs={max_abs:.6}, max_rel(all)={max_rel_any:.3e}, max_rel(>=thresh {thresh:.0})={max_rel_channel:.3e}, {over_tol} channel cells over tol={FLOW_TOLERANCE}, cpu_max_acc={cpu_max:.1}, fixed_point_step={:.3e}",
                1.0 / out.fixed_point_scale
            );
            assert_eq!(
                over_tol, 0,
                "GPU flow accumulation diverged from the real CPU compute_flow beyond tolerance where it matters"
            );
            assert!(
                max_rel_any <= FLOW_ANY_CELL_TOLERANCE,
                "even the sub-threshold cells moved more than quantization can explain: {max_rel_any:.3e}"
            );
        }
    }

    /// Fixed-point integer accumulation is exactly order-independent, so
    /// unlike a compare-exchange float-atomic emulation this kernel is
    /// bit-reproducible -- asserted, not assumed, because it is the whole
    /// reason the fixed-point choice was made.
    ///
    /// Protects: bit-exact run-to-run equality of both outputs. It would go
    /// red if the scatter were ever rewritten with a float atomic or any
    /// other order-dependent accumulation. Both dispatches share one
    /// context, so it does not cover equality across devices.
    #[test]
    fn gpu_flow_is_bit_reproducible() {
        // Protects: the fixed-point integer accumulation's promised
        // order-independence -- two identical dispatches must produce
        // bit-identical `acc` and `recv`, the whole reason fixed point
        // was chosen over a compare-exchange float-atomic emulation.
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let ctx = init_gpu_flow_with(&gpu);
        // 256x256, seeds 5/6 and fine 0.05 (labelled judgement): any field
        // with contended scatter targets would do. Rain is on so the seeds
        // are non-uniform and the fixed-point rounding path is exercised.
        let (gw, gh) = (256usize, 256usize);
        let field = drainage_test_field(gw, gh, 5, 0.05);
        let rain = synthetic_field(gw * gh, 6);
        let a = dispatch_gpu_flow(&ctx, gw, gh, &field, Some(&rain), true, false);
        let b = dispatch_gpu_flow(&ctx, gw, gh, &field, Some(&rain), true, false);
        assert_eq!(a.acc, b.acc, "GPU flow accumulation must be bit-identical run to run");
        assert_eq!(a.recv, b.recv, "GPU flow directions must be bit-identical run to run");
    }

    /// The measurement `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 9 exists
    /// to produce: flow accumulation is not a leaf computation, it feeds
    /// the river network, so "how close is the number" matters less than
    /// "does the river network come out the same". Both accumulations are
    /// run through the real `build_channels`/`strahler_from_receivers` and
    /// the resulting channel masks compared cell for cell.
    ///
    /// Protects: the river network's size (river-cell count within 2%) and
    /// its maximum Strahler order (exactly equal) under both fixtures. It
    /// would go red on a wrong fixed-point scale, a lost round or a changed
    /// tie-break. It does not demand cell-for-cell identity -- the
    /// differing-cell counts are only printed.
    #[test]
    fn gpu_flow_downstream_river_network_divergence() {
        // Protects: the downstream river network (channel mask and
        // Strahler order from `build_channels`/`strahler_from_receivers`)
        // against divergence from the GPU accumulation feeding it beyond
        // the hard ceiling asserted below -- flow accumulation is not a
        // leaf value, so agreeing "closely enough" matters less than the
        // river network coming out the same.
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let ctx = init_gpu_flow_with(&gpu);
        let (gw, gh) = (512usize, 512usize);
        let rain = synthetic_field(gw * gh, 23);
        // sea level 0.35 of the normalised height range, river density 1.0
        // (neutral) and a 1000 km map width (as above): labelled judgements,
        // not values taken from a generated world.
        let (sea, density, km) = (0.35f64, 1.0f64, 1000.0f64);
        for &fine in &[0.25f32, 0.02] {
        let field = drainage_test_field(gw, gh, 11, fine);

        let gpu_acc = dispatch_gpu_flow(&ctx, gw, gh, &field, Some(&rain), true, false).acc;
        let cpu_acc = cartalith_hydrology::compute_flow(gw, gh, &field, Some(&rain), true, false);

        let ch_gpu = cartalith_hydrology::build_channels(&field, &gpu_acc, gw, gh, sea, false, density, km);
        let ch_cpu = cartalith_hydrology::build_channels(&field, &cpu_acc, gw, gh, sea, false, density, km);
        let n_gpu = ch_gpu.chan.iter().filter(|&&c| c != 0).count();
        let n_cpu = ch_cpu.chan.iter().filter(|&&c| c != 0).count();
        let chan_diff = ch_gpu.chan.iter().zip(ch_cpu.chan.iter()).filter(|(a, b)| a != b).count();
        let recv_diff = ch_gpu.recv.iter().zip(ch_cpu.recv.iter()).filter(|(a, b)| a != b).count();

        let ord_gpu = cartalith_hydrology::strahler_from_receivers(&ch_gpu.recv, &gpu_acc, &ch_gpu.chan);
        let ord_cpu = cartalith_hydrology::strahler_from_receivers(&ch_cpu.recv, &cpu_acc, &ch_cpu.chan);
        let ord_diff = ord_gpu.iter().zip(ord_cpu.iter()).filter(|(a, b)| a != b).count();
        let max_gpu = ord_gpu.iter().copied().max().unwrap_or(0);
        let max_cpu = ord_cpu.iter().copied().max().unwrap_or(0);

        eprintln!(
            "gpu_flow downstream {gw}x{gh} fine={fine}: river cells GPU={n_gpu} CPU={n_cpu} (delta {}), \
             channel-mask cells differing={chan_diff}, channel receivers differing={recv_diff}, \
             Strahler order cells differing={ord_diff}, max order GPU={max_gpu} CPU={max_cpu}",
            n_gpu as i64 - n_cpu as i64
        );

        // A hard ceiling on how far the river network may move, so a future
        // regression (a wrong scale, a lost round, a broken tie-break) fails
        // here instead of quietly reshaping every map. The 2% ceiling is a
        // labelled judgement, set well above the real measured divergence --
        // see the milestone entry for the actual numbers.
        let rel = (n_gpu as f64 - n_cpu as f64).abs() / (n_cpu.max(1) as f64);
        assert!(rel < 0.02, "river-cell count moved by {:.3}% -- far beyond quantization", rel * 100.0);
        assert_eq!(max_gpu, max_cpu, "the river network's maximum Strahler order must not change");
        }
    }

    /// Not a correctness test -- the same discipline as
    /// `gpu_weather_loop_real_timing` above, applied to the flow kernel: a
    /// real wall-clock comparison against the real CPU `compute_flow`, at
    /// 128, 512, 1024 and 2048 (not every size the resolution presets offer:
    /// the 4096 and 8192 presets are not swept here), kept as a live NaN/Inf
    /// sanity check rather than a fixed pass/fail on the ratio. The printed
    /// timings are one run each, not a median -- indicative only, never to
    /// be quoted as a benchmark.
    ///
    /// Protects: only that the GPU accumulation stays finite across the
    /// sweep -- the timing ratio is deliberately not asserted.
    #[test]
    fn gpu_flow_real_timing() {
        // Protects: nothing about the ratio (a timing, not a threshold) --
        // only that the GPU accumulation stays finite across the sweep.
        let Some(gpu) = init_gpu_shared_device().ok() else {
            eprintln!("no GPU available -- skipping");
            return;
        };
        let ctx = init_gpu_flow_with(&gpu);
        // `fine = 0.02`: the smooth, long-chain fixture, the case the kernel's
        // doubling rounds are sized for.
        for &size in &[128usize, 512, 1024, 2048] {
            let field = drainage_test_field(size, size, 11, 0.02);
            let rain = synthetic_field(size * size, 23);

            let t0 = Instant::now();
            let out = dispatch_gpu_flow(&ctx, size, size, &field, Some(&rain), true, false);
            let gpu_time = t0.elapsed();

            let t1 = Instant::now();
            let _ = cartalith_hydrology::compute_flow(size, size, &field, Some(&rain), true, false);
            let cpu_time = t1.elapsed();

            eprintln!(
                "gpu_flow {size}x{size}: GPU = {:?} ({} doubling rounds), CPU (real) = {:?}, ratio (CPU/GPU) = {:.2}x",
                gpu_time,
                // Same bound `dispatch_gpu_flow` uses for its round count
                // (minus its `.max(1.0)` clamp, irrelevant at these sizes).
                ((size * size) as f64).log2().ceil() as u32,
                cpu_time,
                cpu_time.as_secs_f64() / gpu_time.as_secs_f64().max(1e-9)
            );
            assert!(out.acc.iter().all(|v| v.is_finite()), "no NaN/Inf in the GPU accumulation");
        }
    }

    // -- Result vetting (the 16k integrated-Radeon defect) ----------------------

    /// Exact nearest-plate ids on a flat grid with no warp: the fixture's
    /// ground truth, independent of the function under test.
    fn exact_ids(w: u32, h: u32, px: &[f32], py: &[f32]) -> Vec<i32> {
        (0..w * h)
            .map(|c| {
                let (x, y) = ((c % w) as f32, (c / w) as f32);
                (0..px.len())
                    .min_by(|&a, &b| {
                        let da = (x - px[a]).powi(2) + (y - py[a]).powi(2);
                        let db = (x - px[b]).powi(2) + (y - py[b]).powi(2);
                        da.total_cmp(&db)
                    })
                    .unwrap() as i32
            })
            .collect()
    }

    /// Protects: the plate-id vetting that stops the integrated Radeon's
    /// all-zero 16k readback (every cell plate 0, in range, no error) becoming
    /// a world. Literals, not the function's own constants: a correct grid
    /// passes; all-zero, a rotated id, an out-of-range id, a wrong-length grid
    /// and "home cells right, rest zero" each fail.
    #[test]
    fn plate_ids_plausible_accepts_the_truth_and_rejects_each_corruption() {
        let (w, h) = (96u32, 48u32);
        let (px, py) = ([10.0f32, 80.0, 45.0, 20.0], [10.0f32, 12.0, 35.0, 40.0]);
        let truth = exact_ids(w, h, &px, &py);
        let ok = |ids: &[i32]| plate_ids_plausible(ids, w, h, &px, &py, None, None, false);
        assert!(ok(&truth), "the exact assignment must pass");
        assert!(!ok(&vec![0; truth.len()]), "all-zero (the 16k iGPU readback) must fail");
        assert!(!ok(&truth.iter().map(|&i| (i + 1) % 4).collect::<Vec<_>>()), "rotated ids must fail");
        let mut oob = truth.clone();
        oob[5] = 4;
        assert!(!ok(&oob), "an id past the last plate must fail");
        assert!(!ok(&truth[..truth.len() - 1]), "a short readback must fail");
        // One home cell wrong in an otherwise exact grid: too few cells for the
        // sampled test to see, so only the home-cell test can reject it.
        let mut one_home = truth.clone();
        one_home[py[2] as usize * w as usize + px[2] as usize] = 3;
        assert!(!ok(&one_home), "a plate whose own home cell holds another plate must fail");
        // Homes right, everything else plate 0: only the sampled test can see it.
        let mut homes_only = vec![0; truth.len()];
        for p in 0..4 {
            homes_only[py[p] as usize * w as usize + px[p] as usize] = p as i32;
        }
        assert!(!ok(&homes_only), "correct home cells with a zeroed body must fail the sampled test");
    }

    /// Protects: `plate_ids_plausible`'s tolerance. A jump flood is
    /// approximate, so a handful of wrong cells (here 1% of the grid, every
    /// 100th reassigned to a neighbouring plate) must still pass -- a vetting
    /// that rejected the real kernel would switch the GPU off for nothing.
    #[test]
    fn plate_ids_plausible_tolerates_a_few_percent_of_misses() {
        let (w, h) = (96u32, 48u32);
        let (px, py) = ([10.0f32, 80.0, 45.0, 20.0], [10.0f32, 12.0, 35.0, 40.0]);
        let mut ids = exact_ids(w, h, &px, &py);
        for c in (7..ids.len()).step_by(100) {
            ids[c] = (ids[c] + 1) % 4;
        }
        assert!(plate_ids_plausible(&ids, w, h, &px, &py, None, None, false));
    }

    /// Protects: `blur_output_plausible` -- the real blur passes, the dropped
    /// dispatch's zeros, NaN, an out-of-range value and a flattened field fail,
    /// and a genuinely constant input may blur to a constant.
    #[test]
    fn blur_output_plausible_accepts_a_blur_and_rejects_corruption() {
        let src = synthetic_field(64 * 64, 5);
        let blurred = gpu_gauss_blur_grid_cpu(&src, 6.0, 64, 64, false);
        assert!(blur_output_plausible(&src, &blurred), "a real blur must pass");
        assert!(!blur_output_plausible(&src, &vec![0.0; src.len()]), "zeros must fail");
        let mut nan = blurred.clone();
        nan[3] = f32::NAN;
        assert!(!blur_output_plausible(&src, &nan));
        let mut big = blurred.clone();
        big[3] = 1.0e6;
        assert!(!blur_output_plausible(&src, &big), "a value outside the input's range must fail");
        assert!(!blur_output_plausible(&src, &blurred[1..]));
        assert!(blur_output_plausible(&[2.0; 16], &[2.0; 16]), "a constant input blurs to a constant");
    }

    /// Protects: the end-to-end rule on a real device -- with a zeroed
    /// readback injected for one grid size, both vetted dispatches return
    /// `None` (so the caller recomputes on the CPU), and at the same size
    /// without the injection they return `Some` (so the test is not simply
    /// refusing everything). Skips, saying so, when no GPU is present.
    #[test]
    fn injected_zeroed_readback_is_refused_and_a_clean_run_is_not() {
        let Ok(set) = multi::init_gpu_device_set() else {
            eprintln!("no GPU on this machine -- nothing to refuse");
            return;
        };
        let gpu = set.primary();
        let (w, h) = (97u32, 53u32);
        let (px, py) = ([10.0f32, 80.0, 45.0, 20.0], [10.0f32, 12.0, 35.0, 40.0]);
        let src = synthetic_field((w * h) as usize, 9);
        let plates = || assign_plates_grid_gpu_with(gpu, w, h, &px, &py, None, None, false);
        let blur = || gauss_blur_grid_gpu_with(gpu, &src, 4.0, w, h, false);
        assert!(plates().is_some() && blur().is_some(), "a clean run at {w}x{h} must be accepted");
        let guard = inject_zeroed_readback(w, h);
        assert!(plates().is_none(), "zeroed plate ids must be refused");
        assert!(blur().is_none(), "a zeroed blur must be refused");
        drop(guard);
        assert!(plates().is_some() && blur().is_some(), "dropping the guard must restore normal service");
    }
}
