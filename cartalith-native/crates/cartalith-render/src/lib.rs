//! The map's picture, without Godot (`REFACTOR_PLAN.md` T3-a): from a world's rasters to coloured pixels, and from
//! pixels to a file on disk.
//!
//! Why a crate of its own: `cartalith-godot` is a `cdylib`: outside its own unit tests it is reached through a running
//! Godot, or by compiling its files again into a test program. This crate links like any other, and a change to a `#[func]` does not compile it again.
//!
//! In these files' comments `WorldGen`, `lib.rs`, `export_raster.rs`, `river_stroke`, `town_water.rs`, `bank_site`,
//! `project_bridge.rs` and `ef9_bridge` are `cartalith-godot`'s, where the pictures are asked for.
//!
//! Must never: depend on `godot` (`cartalith-engine/tests/layering.rs` holds that), or decide anything about the world.
//! Heights, waters and towns come from the crates below; what is worked out here is drawn and then forgotten.

/// What an export may be asked for: format, colour space, look, content; named looks in files; the band budget.
pub mod export_options;
/// The band-by-band PNG, BigTIFF and JPEG writers, and the Display P3 profile.
pub mod export_stream;
/// The information layers' tiles, close up: one layer's colours at a tile's own resolution.
pub mod info_tile;
/// The map's tiles close up: which level fits a zoom, one tile's heights, colours and water, and a stored pyramid's bytes.
pub mod lod_bridge;
/// Who draws the tiles and when: the snapshot of a world they are drawn from, the pool, its queues and what ends them.
pub mod lod_worker;
/// Asset packs: decoding (`colour_import` converts tagged pictures), ground textures, icons and badges on the raster.
pub mod pack;
/// ET-E3's print (CMYK) gamut check behind `color_print_gamut`.
pub mod print_gamut;
/// The print sheet PDF (Ruling JV): page layout around the export's JPEG.
pub mod print_sheet;
/// The renderer: the look, the per-pixel pass, the tiles, the export bands. Holds `adjust` and `volcano_look`.
pub mod render;
/// The river deltas: the extra runs a mouth splits into.
pub mod river_delta;
/// The painted river: the distance field the screen's shader, the tiles and an export all contour.
pub mod river_field;
/// The small wander a drawn river gets at close zoom.
pub mod river_meander;
/// The laws of a drawn river's width, tone, turbidity, heads and white water.
pub mod river_realism;
/// How straight and how comb-like drawn rivers are: measurement only, nothing draws from it.
pub mod river_straight;
/// The river stroke: its geometry, which rivers show at a zoom and how wide, and the rasters of it.
pub mod river_stroke_core;
/// One cell's readings for the Sample panel, and the data maps of the Layers list with their colours and legends.
pub mod sample;
/// How much detail a finished picture holds per screen pixel: measurement only, nothing draws from it.
pub mod tile_detail;
/// Where the map draws lake and sea, as a point test for the towns; the setback's switches.
pub mod town_water_core;
/// The ground the light falls on along a drawn river; the world keeps its own heights.
pub mod valley_shade;
/// The drawn curve of a road and of a river, sampled finely enough that no chord shows.
pub mod way_render;

/// The generated worlds the gates read, and what they are drawn with. `cartalith-godot`'s `export_digest.rs` compiles the same file until T3-d.
/// `planet_world` is read there only, hence the `allow`.
#[cfg(test)]
#[allow(dead_code)]
mod gate_world;
/// GT-info: the digests of the information layers' tiles; an ignored record.
#[cfg(test)]
mod info_tile_digest;
/// GT-lod: the digests and the times of the map's tiles; an ignored record.
#[cfg(test)]
mod lod_tile_bench;
/// The test volcano over the date line; `cartalith-godot`'s unit tests compile the same file.
#[cfg(test)]
#[path = "../tests/support/date_line_cone.rs"]
mod date_line_cone;
