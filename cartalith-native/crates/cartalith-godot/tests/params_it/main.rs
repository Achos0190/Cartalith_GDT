//! One test binary for every run-by-default `cartalith-godot` test file that compiles `src/params.rs` (or the
//! knowledge/catalogue modules that read it) and not `render.rs` (Ruling KH item 4; `render_it/main.rs` says why).
//!
//! Each test file is a module (`tests/params_it/<file>.rs`) beginning `use crate::params;` (or the module it
//! included); the test code is unchanged. A test is addressed as `params_it <file>::<test>`. The two files whose
//! name equals a `src` module they include (`param_catalogue`, `world_summary`) are declared here as `<name>_tests`,
//! because a crate cannot hold two modules called `param_catalogue`; their tests are `param_catalogue_tests::...`.

/// `src/params.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/params.rs"]
#[allow(dead_code)]
mod params;

/// `src/param_catalogue.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/param_catalogue.rs"]
#[allow(dead_code)]
mod param_catalogue;

/// `src/knowledge_service.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/knowledge_service.rs"]
#[allow(dead_code)]
mod knowledge_service;

/// `src/world_summary.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/world_summary.rs"]
#[allow(dead_code)]
mod world_summary;


mod ac2_actions;
mod llm7_corpus;
mod llm9_corpus;
#[path = "param_catalogue.rs"]
mod param_catalogue_tests;
mod project_document_channel;
mod rk7_knowledge_hardening;
mod save_round_trip;
#[path = "world_summary.rs"]
mod world_summary_tests;
