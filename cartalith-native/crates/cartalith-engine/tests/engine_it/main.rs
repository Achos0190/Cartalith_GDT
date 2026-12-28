//! One test binary for the run-by-default integration tests of `cartalith-engine` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/engine_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-engine --test engine_it <file>::<test>`.
//!
//! The hypsometry, geology and orogeny files came in on 2026-12-28, with [`shared_world`]. Left out on purpose: the gates `layering`, `stage_graph` and `stage_reference` (called by their own name) and the two `thread_pool_setter_*` files, which each need a process of their own (they set or read the global rayon pool, and the first one must run before anything has used it).
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

/// `pre_rv1_world.rs`, compiled once here and shared by the modules below (they `use crate::pre_rv1_world;`).
#[path = "../fixtures/pre_rv1_world.rs"]
#[allow(dead_code)]
mod pre_rv1_world;

mod bake_real_world;
mod caldera_sea;
mod crater_own_age;
mod ef3_tile_erosion;
mod geology_gf11;
mod geology_gf1;
mod geology_gf2;
mod geology_gf4;
mod geology_gf5;
mod geology_gf6;
mod geology_gf7;
mod gf8_rock_paint;
mod golden_parity_bake;
mod golden_parity_carve;
mod golden_parity_geojson;
mod golden_parity_pipeline;
mod golden_parity_region_export;
mod golden_parity_sculpt_water;
mod hypsometry_climate;
mod hypsometry_ih;
mod hypsometry_ii;
mod hypsometry_il;
mod hypsometry_ki;
mod non_square_pipeline;
mod peak_f29;
mod platform_cover;
mod sea_floor_depth;
mod seam_fit;
mod vector_features_real_world;
mod volcano_ages;
mod volcano_limits;
mod volcano_record;
mod world_structure_orogeny;
mod young_cones;

use cartalith_engine::{WorldParams, WorldState};
use std::sync::{Mutex, OnceLock};

/// The world of `p`, generated once per test run and shared: the reference worlds of these files (no processes, or one
/// switch off) were generated again by up to eight tests each, 124 s of 342 s of generation (measured 2026-12-28).
///
/// Only for a world a test READS, beside one it generates itself. Never for either side of a determinism test, nor for a
/// world the test changes: those call `generate_terrain`. Kept until the process ends, so a world only one test asks for
/// should be generated, not shared.
fn shared_world(p: &WorldParams) -> &'static WorldState {
    type Slot = (WorldParams, &'static OnceLock<WorldState>);
    static WORLDS: Mutex<Vec<Slot>> = Mutex::new(Vec::new());
    let slot = {
        let mut all = WORLDS.lock().unwrap();
        match all.iter().find(|(q, _)| q == p) {
            Some((_, slot)) => *slot,
            None => {
                let slot: &'static OnceLock<WorldState> = Box::leak(Box::default());
                all.push((p.clone(), slot));
                slot
            }
        }
    };
    // Generated outside the lock, so tests that want different worlds do not wait for each other.
    slot.get_or_init(|| cartalith_engine::generate_terrain(p))
}
