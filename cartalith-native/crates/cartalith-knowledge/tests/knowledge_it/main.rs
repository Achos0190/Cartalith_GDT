//! One test binary for the run-by-default integration tests of `cartalith-knowledge` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/knowledge_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-knowledge --test knowledge_it <file>::<test>`.
//!
//! Left out on purpose: nothing.
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

mod knowledge_embed;
mod knowledge_eval;
mod knowledge_graph;
mod knowledge_scale;
mod no_network;
