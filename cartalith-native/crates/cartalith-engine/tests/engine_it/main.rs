//! One test binary for the run-by-default integration tests of `cartalith-engine` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/engine_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-engine --test engine_it <file>::<test>`.
//!
//! Left out on purpose: the hypsometry, geology and orogeny files (the climate and mountain-belt lanes edit them) and the two `thread_pool_setter_*` files, which each need a process of their own (they set or read the global rayon pool, and the first one must run before anything has used it).
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

/// `pre_rv1_world.rs`, compiled once here and shared by the modules below (they `use crate::pre_rv1_world;`).
#[path = "../fixtures/pre_rv1_world.rs"]
#[allow(dead_code)]
mod pre_rv1_world;

mod bake_real_world;
mod crater_own_age;
mod ef3_tile_erosion;
mod golden_parity_bake;
mod golden_parity_carve;
mod golden_parity_geojson;
mod golden_parity_pipeline;
mod golden_parity_region_export;
mod golden_parity_sculpt_water;
mod non_square_pipeline;
mod peak_f29;
mod platform_cover;
mod seam_fit;
mod sea_floor_depth;
mod vector_features_real_world;
mod caldera_sea;
mod volcano_ages;
mod volcano_limits;
mod volcano_record;
mod young_cones;
