//! One test binary for the run-by-default integration tests of `cartalith-terrain` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/terrain_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-terrain --test terrain_it <file>::<test>`.
//!
//! Left out on purpose: `golden_parity_orogeny`, `golden_parity_orogeny_v236` and `golden_parity_world_structure` (the mountain-belt lane edits them; they stay their own binaries until it lands).
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

mod golden_parity;
mod golden_parity_age;
mod golden_parity_amplify;
mod golden_parity_assign;
mod golden_parity_blur;
mod golden_parity_center;
mod golden_parity_fjord;
mod golden_parity_flex_hetero_resist;
mod golden_parity_height;
mod golden_parity_infer;
mod golden_parity_landform;
mod golden_parity_plate_circular_mean;
mod golden_parity_plates;
mod golden_parity_sculpt;
mod golden_parity_stress;
mod golden_parity_tile_render;
mod golden_parity_volc_craters;
mod golden_parity_volc_provinces;
mod golden_parity_zoom_detail;
mod volcano_edifice;
mod volcano_transform_boundaries;
