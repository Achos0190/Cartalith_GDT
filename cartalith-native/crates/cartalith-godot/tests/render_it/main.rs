//! One test binary for every run-by-default `cartalith-godot` test file that compiles `src/render.rs` (Ruling KH item 4).
//!
//! Why: the crate is a `cdylib`, so a test cannot link it and each file used to re-include `render.rs` (16 000+ lines)
//! with `#[path]`, once per binary: one edit to `render.rs` rebuilt every one of them. Declared once here, it compiles once.
//! Each test file is now a module (`tests/render_it/<file>.rs`) that starts with `use crate::render;` where it used
//! to declare the module; the test code is unchanged, and a test is addressed as `render_it <file>::<test>`.
//!
//! What stays out, on purpose: every file with an `#[ignore]`d measurement harness keeps its own binary, because
//! scope documents and evidence READMEs cite those as `--test <file> -- --ignored`; `params_mapping.rs`
//! (the belt lane edits it) and the files that include nothing.
//!
//! Must never: set a process-wide value (environment variable, working directory) in one module; the modules share
//! this process and run on parallel threads. None does today (checked with grep for `set_var` and `set_current_dir`).

/// `src/render.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/render.rs"]
#[allow(dead_code)]
mod render;

/// `src/pack.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/pack.rs"]
#[allow(dead_code)]
mod pack;

/// `src/export_stream.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/export_stream.rs"]
#[allow(dead_code)]
mod export_stream;

/// `src/export_options.rs`, compiled straight from the source (the crate is a cdylib and tests cannot link it).
#[path = "../../src/export_options.rs"]
#[allow(dead_code)]
mod export_options;


mod bake_raster;
mod balanced_lake_shore;
mod base_lake_stamp;
mod canopy_and_mottle;
mod cel_toon;
mod color_space;
mod colour_paint;
mod edifice_furrow_tiles;
mod export_bands;
#[path = "export_options.rs"]
mod export_options_tests;
mod feature_icon_overlay;
mod geology_micro_and_sky_fields;
mod gf6_rock_detail;
mod golden_parity_npr;
mod golden_parity_render;
mod litho_blend;
mod lod_d5_scale_aware;
mod pack_compositing;
mod pack_marker_art;
mod pack_trait_badges;
mod paint_blend;
mod playa_and_lake_depth;
mod river_solid_tile;
mod ruling_bi_style_presets;
mod satellite_relief;
mod sdf_river_and_biome;
mod slope_rock_and_wetness;
mod sprite_filter;
mod tanaka_contours;
mod tile_shade_exag;
mod village_bands;
