//! One test binary for the run-by-default integration tests of `cartalith-assets` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/assets_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-assets --test assets_it <file>::<test>`.
//!
//! Left out on purpose: nothing.
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

mod golden_parity_library;
mod golden_parity_manual_icons;
mod golden_parity_pack_manifest;
mod golden_parity_pack_zip;
mod golden_parity_placement;
mod golden_parity_raster;
mod golden_parity_scatter_rules;
mod golden_parity_slicer;
mod golden_parity_zip_store;
mod hardening_asset_db;
mod hardening_v1_27;
mod lineart_ap10;
