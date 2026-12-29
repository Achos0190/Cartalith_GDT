//! The map's picture, without Godot (`REFACTOR_PLAN.md` T3-a): from a world's rasters to coloured pixels, and from
//! pixels to a file on disk.
//!
//! Why a crate of its own: `cartalith-godot` can only be tested through a running Godot or by compiling its files again
//! into each test program. This crate links like any other, and a change to a `#[func]` does not compile it again.
//!
//! In these files' comments `lib.rs`, `export_raster.rs`, `river_stroke`, `lod_bridge`, `sample_bridge` and
//! `tests/render_it/` are `cartalith-godot`'s, where the pictures are asked for and where the renderer's test files stand.
//!
//! Must never: depend on `godot` (`cartalith-engine/tests/layering.rs` holds that), or decide anything about the world.
//! Heights, waters and towns come from the crates below; what is worked out here is drawn and then forgotten.

/// What an export may be asked for: format, colour space, look, content; named looks in files; the band budget.
pub mod export_options;
/// The band-by-band PNG, BigTIFF and JPEG writers, and the Display P3 profile.
pub mod export_stream;
/// Asset packs: decoding (`colour_import` converts tagged pictures), ground textures, icons and badges on the raster.
pub mod pack;
/// ET-E3's print (CMYK) gamut check behind `color_print_gamut`.
pub mod print_gamut;
/// The print sheet PDF (Ruling JV): page layout around the export's JPEG.
pub mod print_sheet;
/// The renderer: the look, the per-pixel pass, the tiles, the export bands. Holds `adjust` and `volcano_look`.
pub mod render;
