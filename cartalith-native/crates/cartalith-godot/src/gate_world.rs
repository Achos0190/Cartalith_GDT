//! **The one generated world GT-export and GT-info read** (`REFACTOR_PLAN.md` §3.1 G0-g and G0-h, 2026-12-21).
//!
//! What it is: `generate_terrain` over `params::defaults()` (every ruled divergence on, CPU path, as the app
//! generates), at a fixed seed and a fixed small grid, so a digest taken of it is a digest of the world's pixels
//! and of nothing else. [`gate_world`] is built per test (a few hundred milliseconds in release) and never cached
//! across tests, so a mutant that edits one field cell in a test cannot leak into another test.
//!
//! Why it is not the plan's "G0-d world": G0-d (the populated project fixture) lands in another lane and holds
//! no generated terrain this size. A generated world is the brief's choice, and what the export and the info
//! tiles read is the terrain's own fields, which this has in full (height, temperature, rainfall, flow, the four
//! substrate grids and the river flag).
//!
//! **Must never:** read the clock, the environment or the machine (a digest over it would then differ between
//! runs), turn the GPU path on (its terrain digest is this PC's only, `REFACTOR_PLAN.md` GT-bench), or be used by
//! a test that asserts a pixel value (it gates *equality with the record*, not a look).
//!
//! Only built under `cfg(test)` (`lib.rs` declares it so).

use cartalith_engine::WorldState;

/// Grid width of the gate world. **Labelled judgement:** the smallest grid on which every one of the eight
/// info views and the three deep-zoom levels the gate samples (x1, x4, x16) exist and carry land, coast and
/// relief; generation at this size takes well under a second in release. Checked by the info digest's own
/// non-emptiness assertions, not by this constant.
pub(crate) const GATE_GW: usize = 384;

/// Grid height: the reference frame's `0.64` aspect (`reference_grid_h(GATE_GW, false)`), written as a literal so
/// a change to that helper cannot silently re-shape the gate world.
pub(crate) const GATE_GH: usize = 246;

/// The world's seed: the `jq_glacier_frames` / `lod_tile_bench` world seed (`tect.seed = 810621`), a world known
/// to carry both ranges and coasts. Any fixed value would do; reusing it keeps one seed's story across harnesses.
pub(crate) const GATE_SEED: u32 = 810_621;

/// Map width in km: the New World dialog's default region (800 km), so the km-keyed laws (river width, map
/// scale, zoom detail) run at the width the app's default world uses.
pub(crate) const GATE_KM: f64 = 800.0;

/// The generated world and the parameters it came from.
pub(crate) struct GateWorld {
    /// The parameters, after `resolve_peak` (the plate-derived peak the app's generate applies).
    pub p: cartalith_engine::WorldParams,
    /// The generated terrain state.
    pub ws: WorldState,
}

/// Generates the gate world: deterministic in the build (no clock, no thread count dependence: the generation
/// digests `REFACTOR_PLAN.md` GT-bench pins hold across thread counts).
pub(crate) fn gate_world() -> GateWorld {
    let mut p = crate::params::defaults();
    p.gw = GATE_GW;
    p.gh = GATE_GH;
    p.tect.seed = GATE_SEED as _;
    p.tect.plates = 14;
    p.map_width_km = GATE_KM;
    p.world = false;
    p.use_gpu = false;
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    GateWorld { p, ws }
}

/// FNV-1a 64 (the published offset basis and prime) over raw bytes. Digests here are for **equality between a
/// run and a record**, not security; 64 bits is ample for the few hundred artifacts one gate compares.
pub(crate) fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Whether `b` has at least two distinct byte values: the cheapest check that a digested artifact is a picture
/// and not a blank (`MISTAKES.md`: an empty or uniform fixture proves nothing).
pub(crate) fn non_uniform(b: &[u8]) -> bool {
    b.first().is_some_and(|&f| b.iter().any(|&x| x != f))
}
