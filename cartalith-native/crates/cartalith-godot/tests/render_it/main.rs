//! One test binary for every `cartalith-godot` test file that compiles `src/render.rs`, run-by-default or `#[ignore]`d
//! measurement harness (Ruling KH item 4; extended by the owner 2026-12-14: "follow the same trimming regime").
//!
//! Why: the crate is a `cdylib`, so a test cannot link it and each file used to re-include `render.rs` (16 000+ lines)
//! with `#[path]`, once per binary: one edit to `render.rs` rebuilt every one of them. Declared once here, it compiles once.
//! Each test file is now a module (`tests/render_it/<file>.rs`) that starts with `use crate::render;` where it used
//! to declare the module; the test code is unchanged, and a test is addressed as `render_it <file>::<test>`. A harness
//! that was run as `--test <file> -- --ignored` is now `--test render_it <file>:: -- --ignored` (without the module filter
//! `--ignored` would run every harness in this binary).
//!
//! What stays out, on purpose: `params_mapping.rs` (a guard of the HTML path: `REFACTOR_PLAN.md` RR-4 decides it),
//! the gates that are called by their own name (`coast_detail`, `resave_gate`, `switch_dump`, `regen_keep_gate`),
//! `planner_audit_*`, and the files that include nothing (`godot_it`) or no render (`params_it`).
//!
//! Must never: set a process-wide value (environment variable, working directory) in one module; the modules share
//! this process and run on parallel threads. None does today (checked with grep for `set_var` and `set_current_dir`).

/// `render.rs`, compiled once here and shared by the modules below (they `use crate::render;`).
#[path = "../../src/render.rs"]
#[allow(dead_code)]
mod render;

/// `pack.rs`, compiled once here and shared by the modules below (they `use crate::pack;`).
#[path = "../../src/pack.rs"]
#[allow(dead_code)]
mod pack;

/// `export_stream.rs`, compiled once here and shared by the modules below (they `use crate::export_stream;`).
#[path = "../../src/export_stream.rs"]
#[allow(dead_code)]
mod export_stream;

/// `export_options.rs`, compiled once here and shared by the modules below (they `use crate::export_options;`).
#[path = "../../src/export_options.rs"]
#[allow(dead_code)]
mod export_options;

// The modules below say `use crate::params;`.
use cartalith_engine::params;

/// `tile_biome_fixture.rs`, compiled once here and shared by the modules below (they `use crate::fx;`).
#[path = "../fixtures/tile_biome_fixture.rs"]
#[allow(dead_code)]
mod fx;

/// The PNG chunk walker and the Display P3 profile check, which the crate's own unit tests compile too (`crate::png_chunks`).
#[path = "../support/png_chunks.rs"]
mod png_chunks;

/// `paint_bridge.rs`, compiled once here and shared by the modules below (they `use crate::paint_bridge;`).
#[path = "../../src/paint_bridge.rs"]
#[allow(dead_code)]
mod paint_bridge;

mod appearance_ab_dump;
mod appearance_tiers;
mod bake_raster;
mod balanced_lake_shore;
mod base_lake_stamp;
mod canopy_and_mottle;
mod cel_toon;
mod co2_volcano_gullies;
mod color_space;
mod colour_paint;
mod colour_paint_frames;
mod edifice_furrow_tiles;
mod export_bands;
#[path = "export_options.rs"]
mod export_options_tests;
#[path = "export_stream.rs"]
mod export_stream_tests;
mod feature_icon_overlay;
mod fx15_overlay_adjust;
mod geology_micro_and_sky_fields;
mod gf6_rock_detail;
mod gf6_rock_ladder;
mod gf9_karst_carve;
mod golden_parity_npr;
mod golden_parity_render;
mod golden_parity_tile_biome;
mod hatch_shade_diag;
mod iq_snowline_gully;
mod iu4_cinder_cull;
mod jq_glacier_frames;
mod lake_balance_generation;
mod lattice_diag;
mod lava_flows;
mod layer_stack;
mod litho_blend;
mod lod_d4_ice_and_snow;
mod lod_d5_scale_aware;
mod natural_vibrant_sea;
mod nonsquare;
mod pack_compositing;
mod pack_marker_art;
mod pack_trait_badges;
mod paint_blend;
mod paint_preview_cost;
mod playa_and_lake_depth;
mod river_lake_followup_measurement;
mod river_solid_tile;
mod ruling_bi_style_presets;
mod satellite_relief;
mod sculpt_live_l0_bench;
mod sdf_river_and_biome;
mod slope_rock_and_wetness;
mod sprite_filter;
mod tanaka_contours;
mod terrain_streak_spike;
mod tile_shade_exag;
mod village_bands;
mod zoom_detail_ladder;
mod zr0_refine;

// Files of their own until 2026-12-28 (the test consolidation; other lanes were editing them when the rest moved in).
mod ki_frames;
mod mrb_belts;
mod volcano_appearance;
