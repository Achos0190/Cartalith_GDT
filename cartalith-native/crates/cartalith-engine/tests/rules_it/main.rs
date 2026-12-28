//! One test binary for the geology, hypsometry and orogeny files of `cartalith-engine` (14 programs until 2026-12-28).
//!
//! Why: as `engine_it/main.rs` says, a file of its own is one more link step for every edit of the library. These files were
//! left out of `engine_it` while other lanes edited them; they have a binary of their own because `engine_it/main.rs` was
//! being changed on another branch on the day they moved. Joining the two saves one more link step.
//!
//! The test code is unchanged; a test is addressed as `cargo test -p cartalith-engine --test rules_it <file>::<test>`.
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the
//! modules share this process and run on parallel threads. None does (checked for `set_var`, `set_current_dir`, `build_global`).

mod geology_gf1;
mod geology_gf11;
mod geology_gf2;
mod geology_gf4;
mod geology_gf5;
mod geology_gf6;
mod geology_gf7;
mod gf8_rock_paint;
mod hypsometry_climate;
mod hypsometry_ih;
mod hypsometry_ii;
mod hypsometry_il;
mod hypsometry_ki;
mod world_structure_orogeny;
