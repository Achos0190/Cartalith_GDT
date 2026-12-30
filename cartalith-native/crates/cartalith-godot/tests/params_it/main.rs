//! One test binary for every `cartalith-godot` test file that reads `cartalith_engine::params` (or compiles the knowledge,
//! catalogue, world-summary, substrate or geology modules of `src/`), run-by-default or `#[ignore]`d measurement harness (Ruling KH
//! item 4, extended by the owner 2026-12-14; `render_it/main.rs` says why).
//!
//! Those modules stand in a `cdylib`, so this program compiles them itself, and their own unit tests (5 of
//! `knowledge_service`, 1 of `substrate`) run here a second time as well as in the library's test program. That ends when
//! the modules move to crates and the includes go (`REFACTOR_PLAN.md` section 4.4: T4, T5-e).
//!
//! Each test file is a module (`tests/params_it/<file>.rs`) beginning `use crate::params;` (or the module it
//! included); the test code is unchanged. A test is addressed as `params_it <file>::<test>`; a harness once run as
//! `--test <file> -- --ignored` is now `--test params_it <file>:: -- --ignored`. The two files whose
//! name equals a `src` module they include (`param_catalogue`, `world_summary`) are declared here as `<name>_tests`,
//! because a crate cannot hold two modules called `param_catalogue`; their tests are `param_catalogue_tests::...`.
//! Left separate: `params_mapping.rs` (a guard of the HTML path: `REFACTOR_PLAN.md` RR-4 decides it) and `coast_detail.rs` (a gate
//! called by its own name).

// The modules below say `use crate::params;`, `use crate::river_realism;` and `use crate::river_straight;`.
use cartalith_engine::params;
use cartalith_render::{river_realism, river_straight};

/// `param_catalogue.rs`, compiled once here and shared by the modules below (they `use crate::param_catalogue;`).
#[path = "../../src/param_catalogue.rs"]
#[allow(dead_code)]
mod param_catalogue;

/// `knowledge_service.rs`, compiled once here and shared by the modules below (they `use crate::knowledge_service;`).
#[path = "../../src/knowledge_service.rs"]
#[allow(dead_code)]
mod knowledge_service;

/// `world_summary.rs`, compiled once here and shared by the modules below (they `use crate::world_summary;`).
#[path = "../../src/world_summary.rs"]
#[allow(dead_code)]
mod world_summary;

/// `substrate.rs`, compiled once here and shared by the modules below (they `use crate::substrate;`).
#[path = "../../src/substrate.rs"]
#[allow(dead_code)]
mod substrate;

/// `geology_save.rs`, compiled once here and shared by the modules below (they `use crate::geology_save;`).
#[path = "../../src/geology_save.rs"]
#[allow(dead_code)]
mod geology_save;

mod ac2_actions;
mod ac2_live;
mod ac4_live;
mod gf0_geology_harness;
mod gf4_glacial_coastal;
mod gf5_karst;
mod ice_column_ripple;
mod lake_balance_harness;
mod lake_candidates_harness;
mod lake_floor_measurement;
mod lake_removed_share_measurement;
mod lake_runoff_measurement;
mod llm7_corpus;
mod llm9_corpus;
mod nwprev_cost;
#[path = "param_catalogue.rs"]
mod param_catalogue_tests;
mod project_document_channel;
mod project_round_trip;
mod river_basin_routing_measurement;
mod river_comb_harness;
mod river_gap_harness;
mod river_gate_measurement;
mod river_realism_measurement;
mod river_routing_measurement;
mod river_zoom_measurement;
mod rk7_knowledge_hardening;
mod save_compression_measure;
mod save_round_trip;
#[path = "world_summary.rs"]
mod world_summary_tests;

// Files of their own until 2026-12-28 (the test consolidation; other lanes were editing them when the rest moved in).
mod mountain_relief;
