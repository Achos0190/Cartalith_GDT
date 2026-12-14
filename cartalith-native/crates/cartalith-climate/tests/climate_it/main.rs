//! One test binary for the run-by-default integration tests of `cartalith-climate` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/climate_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-climate --test climate_it <file>::<test>`.
//!
//! Left out on purpose: nothing (the hypsometry lane's files live in cartalith-engine and cartalith-terrain).
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

mod deflect_flow_regression;
mod golden_parity_deflect_flow;
mod golden_parity_geoid;
mod golden_parity_koppen;
mod golden_parity_moisture_correctors;
mod golden_parity_ocean_current;
mod golden_parity_temperature;
mod golden_parity_tides;
mod golden_parity_weather;
mod golden_parity_windthrow;
mod ocean_current_regression;
