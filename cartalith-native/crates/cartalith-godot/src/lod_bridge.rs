//! Interactive per-tile deep-zoom synthesis — `LOD_TILING_INTEGRATION_SCOPE.md`
//! milestone M1: "a minimal interactive Z2... tile the deep-zoom case only,
//! not the whole map."
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `sculpt_bridge.rs`'s own module doc argues for: `lib.rs` owns the thin
//! `Variant`<->Rust conversion and the `#[func]` surface (`lod_level_for_zoom`/
//! `lod_tiles_per_axis`/`lod_synthesize_tile`); this module owns the actual
//! synthesis — which tile, at what bounds, coloured how — with its own
//! `#[cfg(test)]` suite, exercised by plain `cargo test -p cartalith-godot`
//! with no Godot runtime.
//!
//! # Why this exists at all — and why it stops here
//!
//! §1 of the scope document computed real texture/memory/render-cost numbers
//! across this port's whole 512-8192 resolution range and found **no**
//! trigger for streaming/tiling the base raster itself (its "Z3"): the
//! single-raster approach stays cheap enough at every size this port
//! targets, and `viewport_host.gd`'s Z1 zoom/pan (already shipped, see its
//! own `_camera` doc comment) needs nothing from `cartalith-spatial` at all.
//!
//! What §2 found instead is a real, already-reported gap: the reference's
//! own owner complaint — *"There is still a certain pixilated quality to the
//! map when we zoom. The graphics should be finer than that"*
//! (`docs/HANDOFF.md`) — on exactly the failure mode `viewport_host.gd`'s
//! `_raster()` is set up to reproduce (`CanvasItem.TEXTURE_FILTER_NEAREST`,
//! no deep-zoom handling). §3 found the fix's actual math was already
//! ported and golden-tested — `cartalith_terrain::amplify`'s
//! `amplify_region` (bilinear upsample of the coarse height field plus
//! world-space fBm/ridged detail, tapered by relief and faded out
//! underwater) and `cartalith_terrain::tile_render::render_height_tile_rgba`
//! (the same hypsometric-tint × hillshade the Z4 export path already uses,
//! `region_export_tiles`'s own `visual: true` branch) — just never reachable
//! from an interactive, camera-driven caller. This module is that caller.
//! Since: the atlas cache (Z5, milestone M3) has since been built
//! (`cartalith-io::atlas`, `cartalith-engine::bake`) — write-only today,
//! nothing reads it back (`OUTSTANDING_WORK.md` §2.11 Part 2 C5) — auto/
//! manual toggle (auto-on-zoom-threshold is what `viewport_host.gd` ships),
//! and a chunk debug overlay now exists (`viewport_host.gd`'s
//! `_lod_dbg_colors`/`_lod_dbg_grid`/`_lod_dbg_labels`, `_loddbg_probe.gd`).
//!
//! # Why not `TiledField`/`QuadTree`, despite the scope doc naming them as
//! "exactly the shape a Z2 compositor would want"
//!
//! Both were checked against this port's own real numbers, the same
//! discipline §1 applies to the base-raster question. Neither ever found
//! another caller either, and both were retired from `cartalith-spatial` on
//! 2026-09-22 (git history holds them); the reasoning is kept because it is
//! why:
//!
//! - `TiledField`'s constructor takes ownership of a
//!   `width * height` `Vec<T>`. Wrapping the *live* height field (up to
//!   8192² = 192 MiB — §1's own table, one-third of it for the height field
//!   alone at `f32`) would mean cloning that on every tile request just to
//!   reach `tile_bounds`, a method that reads only `width`/`height`/
//!   `tile_size` and never touches the data at all. [`tile_bounds`] below
//!   answers the same question from borrowed `gw`/`gh` via
//!   `cartalith_spatial::pyramid`, at the actual cost the query has — O(1),
//!   not O(field size).
//! - `QuadTree`'s whole value is rejecting subtrees by
//!   their aggregate *value* range (min/max over cells) without visiting
//!   every cell — real for a predicate like "which regions contain water".
//!   "Which fixed-size tiles intersect this rect" has no such predicate to
//!   reject on; it is pure index arithmetic, and *building* a tree just to
//!   answer it would cost a real O(field size) scan (`QuadTree::build`'s own
//!   `region_min_max` per node) for a query whose real cost, done directly,
//!   is O(tiles on screen) — a handful, at any zoom level this milestone
//!   targets. Using it here would be strictly worse than not using it,
//!   which is the same "checked against real numbers, not asserted" standard
//!   §1 already applies to whether Z3 is needed at all.
//!
//! `cartalith_spatial::Region`/`FloatRegion` — the actually-generic pieces,
//! not the two data structures built for a different access pattern — are
//! used directly below.
//!
//! # Where "which tiles are visible" is decided
//!
//! In GDScript (`viewport_host.gd`'s deep-zoom compositor), not here. The
//! camera-visible rect in grid-cell coordinates is exactly the kind of
//! screen<->local transform arithmetic `_zoom_at` already does in that file
//! (geometry, not a value the JS engine ever computed, so there is no
//! parity obligation on it); converting that rect into a small integer
//! range of `(col, row)` at the level [`level_for_zoom`] picks is the same
//! shape of computation. This module supplies [`tile_bounds`] and
//! [`tile_size_px`] so the *authoritative* footprint and pixel size for any
//! given `(z, col, row)` are computed once, in Rust, from the real `gw`/`gh` —
//! GDScript never has to duplicate the pyramid's own fractional-step rule to
//! stay in agreement with what a tile request actually returns.
//!
//! # What a tile actually contains, and why it is not a picture
//!
//! **This changed on 2026-08-23, fixing the owner's "a zoom action exposes the
//! underlying heightmap".** Until then [`synthesize_tile_rgba`] returned
//! `render_height_tile_rgba`'s hypsometric-tint × hillshade pixels and
//! `viewport_host.gd` laid them over the base raster opaquely — so crossing the
//! zoom threshold swapped the map's full cartographic plate (biome colour,
//! river network, AO, paper frame — `render.rs`'s `cell_color` pipeline behind
//! `build_color_texture`) for a bare green/gold/grey elevation ramp. Confirmed
//! live, not inferred: the same world, same camera, screenshotted with the LOD
//! layer shown and hidden.
//!
//! The reference never did that. `_lodBuildTileRGBA` (reference 11148) picks
//! the tile coloriser off the **view mode** —
//! `biome ? renderBiomeTileRGBA : renderHeightTileRGBA` — and `'biome'` is the
//! app's own default (`state.mode`, reference 2260). `renderHeightTileRGBA` is
//! what *Relief* mode shows; a tile under the default view is coloured by the
//! same `landColorCore` material the main map is. This port has only the
//! height-ramp half of that pair, and its map view is always the biome look, so
//! wiring the LOD compositor straight to `render_height_tile_rgba` guaranteed
//! the two rendering paths disagreed at every pixel.
//!
//! Porting `renderBiomeTileRGBA` itself is a milestone, not a bug fix: it needs
//! temperature, rainfall, lithology, flow and the whole `TerrainAppearance`
//! bag at sub-cell resolution, none of which reaches this module. What it does
//! *not* need to reinvent is the colour, because the base raster already has
//! it, and because `renderBiomeTileRGBA` samples its own colour inputs (T, M,
//! lithology, biome) bilinearly off the same coarse grid — only the
//! height-derived terms (slope, curvature, shade) run at tile resolution.
//!
//! **That paragraph described this module from 2026-08-23 to 2026-09-21, and
//! LOD-D2 ended it.** `renderBiomeTileRGBA` is ported (LOD-D1,
//! `render::render_biome_tile_rgba`, golden-verified byte-identical against
//! the frozen reference), so the milestone that was "not a bug fix" is built
//! and a tile is a **picture** again — this time the same coloriser the map
//! itself runs, not the Relief ramp that disagreed with it at every pixel.
//!
//! What a tile carries now: RGBA8, alpha `255`, the full biome look evaluated
//! at *tile* resolution. The height-derived terms (slope, macro and meso
//! shade, relative height, TWI, the crest field, the coast SDF) are computed
//! from the tile's own amplified heightmap, and the colour inputs (T, M, flow,
//! AO, lithology, the local-contrast band) are sampled bilinearly off the same
//! coarse grid the map reads — so a deeper level genuinely shows more, which
//! the shade ratio structurally could not (a scalar multiplier cannot add a
//! material boundary, a river band or a crest stroke that the base raster does
//! not already have).
//!
//! **The two inputs a tile cannot derive** are therefore `&RenderCtx` and
//! `&TileFields`, and [`synthesize_tile_rgba`] takes them rather than the
//! loose `(field, gw, gh, seed, sea)` it used to: those five were enough to
//! shade a tile and are nowhere near enough to colour one. Building them costs
//! **201.5 ms + 278.2 ms** at 2048x1311 (release, this machine, medians over
//! five — `the_tile_context_costs_an_order_of_magnitude_more_than_the_tile_it_serves`
//! below prints them), against 5.98 ms for a tile on all cores, so they
//! are built once per world-and-appearance and cached by the caller;
//! `lib.rs`'s `WorldGen::lod_ctx` is the only such caller today and owns the
//! cache key.
//!
//! # Why a *pyramid* tile, since 2026-08-24 — the owner's "LOD zooming doesn't
//! seem to go that deep either"
//!
//! Until then this module addressed tiles on a fixed [`TILE_CELLS`]`= 64`
//! coarse-cell grid and grew the *output* resolution (256/512/1024 px) with a
//! `detail_level`, and it called `amplify_region` alone. Both halves of that
//! capped the reachable depth, and the second one is a failure mode the
//! reference names in `addZoomDetail`'s own header: *"amplifyRegion adds detail
//! at a FIXED coarse-space frequency, so the fbm runs out of octaves at high
//! zoom and the surface goes smooth ('details don't get more intricate')."*
//! Measured live at `ZOOM_MAX = 8` on a 512×384 world: 13.9 screen px per cell,
//! a 1024 px tile over 64 cells, and a picture with no sub-cell relief in it at
//! all — the base raster smoothly magnified, plus a shade ratio whose finest
//! octave is one cycle per *coarse cell* and therefore invisible.
//!
//! The reference's answer is the tile pyramid it already builds for the bake
//! (`cartalith_engine::bake::pyramid_tile`, `cartalith_spatial::pyramid`):
//! level `z` divides the map into `2^z × 2^z` tiles of one fixed pixel size, so
//! the *coarse-cell footprint* shrinks as you zoom while the pixel cost per
//! tile — and, because the tile count on screen stays roughly constant, per
//! *view* — does not. `add_zoom_detail` then adds `z − zBase` further octaves,
//! each 2× finer, which is where the extra intricacy actually comes from.
//!
//! So this module now synthesizes exactly `pyramid_tile`'s content, at exactly
//! the reference's own chunk addressing. Two consequences worth stating:
//!
//! - It is the same content a *baked* chunk holds, by construction rather than
//!   by coincidence — which is the precondition any future atlas read at draw
//!   time needs, and the reason the `cartalith-engine` import this module's own
//!   header once argued against is now the right dependency to have. (The atlas
//!   read itself is still not wired, and deliberately: see the note below.)
//! - The `cartalith-engine` half is already golden-tested against the reference
//!   (`bake.rs`, sixteen goldens including six FNV-1a-64 hashes of
//!   `addZoomDetail` output), so this file adds no new numerical logic of its
//!   own — only the shade-ratio reduction it already owned.
//!
//! ## Why the baked atlas is *not* read here
//!
//! Checked rather than assumed, and it is not the depth fix it looks like:
//! a baked chunk's PNG is `region_export::tile_png_bytes`, the **Relief**
//! coloriser — the very hypsometric ramp the 2026-08-23 fix above removed from
//! this path because it disagrees with the biome map at every pixel. Drawing it
//! would reintroduce the owner's "a zoom action exposes the underlying
//! heightmap" verbatim. The reusable half is the chunk's *height* (`rg16`,
//! `cartalith_io::decode_chunk`), which has no `#[func]` yet. And the depths
//! that matter are past baking anyway: a depth-7 pyramid is 21 845 tiles, so
//! the atlas can only ever serve the shallow levels, where live synthesis is
//! already a few milliseconds. Recorded as its own milestone, not folded in.

use cartalith_engine::bake::pyramid_tile_padded_rough;
use cartalith_spatial::pyramid::{
    pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId,
};
use cartalith_spatial::{tile_dims, FloatRegion, Region};
use cartalith_terrain::amplify::AmplifyOpts;
use crate::render::{self, RenderCtx, TileBounds, TileFields};

/// Output resolution (pixels) for one interactive pyramid tile — the
/// reference's `_lodTile`, at a quarter of its 1024 px default.
///
/// The reference composites its whole LOD view into one canvas on a frame
/// budget; this port draws one `TextureRect` per tile and synthesises them
/// synchronously across a per-call budget and a per-frame backlog, so the unit
/// of stall is one tile. Measured on a 512×384 world: 251 ms for a 1024 px
/// tile, 16.5 ms for a 256 px one — the same cost per output pixel either way,
/// but a sixteenth of the hitch, and a view's worth of tiles is the same ~1 Mpx
/// at any depth. [`z_base`] compensates the octave schedule for the difference
/// so a tile here and a baked 1024 px chunk over the same ground get the same
/// detail, not two more octaves of it.
pub const TILE_PX: usize = 256;

/// The reference's own `_lodTile` default (reference line 10656) — not the size
/// used here, only the size its `zBase = 2` and `lodMaxLevel = 8` are quoted
/// against. See [`TILE_PX`], [`z_base`] and [`MAX_LEVEL`].
pub const REFERENCE_TILE_PX: usize = 1024;

/// The deepest pyramid level [`level_for_zoom`] returns, and every map's depth
/// under the reference schedule (`zoom_detail_km == 0`).
///
/// The reference's `state.lodMaxLevel` is `8` (line 2271) at `_lodTile = 1024`;
/// four-times-smaller tiles need two more levels to reach the same ground
/// resolution, so `8 + log2(1024/256) = 10` — which is also exactly where its
/// own `lodLevels` selector tops out (line 1245). Past this the reference's
/// `add_zoom_detail` has nothing left to add either: its octave count is
/// `min(6, z − zBase)`, so the finest octave is fixed from level `zBase + 6` on.
///
/// Until Ruling FG (2026-11-15) this was the pyramid's only ceiling, counted
/// in **base cells** (256 px per cell at level 10), so on a coarse-celled map
/// detail stopped arriving at a ground scale set by the grid: 6 m on a 200 km
/// / 1 024 map, 1.2 km on a 40 075 km world (`WORLD_EMBOSS_FINDINGS_2026-11-15.md`
/// §2.3). Under the kilometre law a map may now go deeper, to
/// [`max_level_for_map`].
pub const BASE_MAX_LEVEL: i32 = 10;

/// The deepest level any map's pyramid can address (Ruling FG, F2): the
/// ceiling [`max_level_for_map`] is clamped to, and the range every level
/// check in this module and `ef9_bridge` accepts.
///
/// **`16`, and why not more** -- a stated budget, measured in
/// `DECISIONS.md` §7p's Ruling FG entry:
///
/// - **Position precision.** At level 16 the map is `2^16 · 256 = 2^24` tile
///   pixels across, the last power of two at which every pixel position is an
///   exact `f32` integer; Godot's `Vector2` and `Control.position` are `f32`,
///   so a deeper level would place tiles with sub-pixel rounding error and
///   open seams.
/// - **Memory.** Residency does not grow with depth: the shell holds the
///   tier's fixed tile cache (`lod_worker::LodBudget::cache_tiles`, 32-35
///   tiles of 256² RGBA, about 8-9 MiB) whatever the level.
/// - **Time.** A tile's cost grows only with its octave count, which
///   `cartalith_terrain::amplify::ZOOM_DETAIL_KM_MAX_OCTAVES` bounds.
///
/// A 40 075 km world on 2 048 cells reaches its ground floor at exactly 16; on
/// 1 024 cells it would want 17 and stops at 16 (a 30 m floor instead of 15 m).
pub const MAX_LEVEL: i32 = 16;

/// The ground floor of the zoom-detail law, in km: the wavelength of the
/// finest full-weight octave at a map's deepest level (Ruling FG, F2). **15 m,
/// a labelled judgement** inside the findings' "about 10-20 m": the scale of a
/// single house plot or a stream bank, below which a terrain map has nothing
/// to invent -- the canopy texture's own floor (`render::CANOPY_MIN_KM`, 8 m)
/// is finer because it draws crowns, not landforms.
pub const DETAIL_FLOOR_KM: f64 = 0.015;

/// **Ruling FG, F2: the deepest pyramid level for one map**, counted in ground
/// units instead of base cells: the first level whose finest full-weight
/// kilometre-law octave, `L · 2^(z_base − z) · 2^margin` (`L` = `km_per_cell`,
/// `cartalith_terrain::amplify::KmZoomDetail`'s bottom cut-off), is at or
/// below [`DETAIL_FLOOR_KM`]:
///
/// ```text
/// max_level = clamp(ceil(z_base + margin + log2(L / DETAIL_FLOOR_KM)), BASE_MAX_LEVEL, MAX_LEVEL)
/// ```
///
/// `km_per_cell` is `Some` only when the kilometre law is on
/// (`render::zoom_detail_km_law`); `None` -- the reference schedule, or no
/// map width -- is [`BASE_MAX_LEVEL`], which is what every map was before.
/// The floor at [`BASE_MAX_LEVEL`] means no map loses depth: a 200 km map
/// would need only level 9.
pub fn max_level_for_map(km_per_cell: Option<f64>) -> i32 {
    match km_per_cell {
        Some(l) if l.is_finite() && l > 0.0 => {
            let margin = cartalith_terrain::amplify::ZOOM_DETAIL_KM_NYQUIST_MARGIN;
            let z = f64::from(z_base()) + margin + (l / DETAIL_FLOOR_KM).log2();
            (z.ceil() as i32).clamp(BASE_MAX_LEVEL, MAX_LEVEL)
        }
        _ => BASE_MAX_LEVEL,
    }
}

// `SUN_AZ_DEG`, `EXAG`, `SHADE_RATIO_MID` and `SHADE_RATIO_GAIN` lived here
// until LOD-D2 (2026-09-21) and are **gone, not deprecated**: they were the
// shade-ratio encoding's own constants, and a tile is a picture now. The sun
// and the exaggeration come from `TerrainAppearance` (the same values the map
// shades under, which is stronger than the `TileVisual::default()` mirror they
// were), and there is no fixed point to keep in step with
// `lod_tile.gdshader`, which no longer decodes one. `tile_producer_id`'s `v2`
// is what stops last week's shade-ratio tiles being read back as colour.

/// `opts.zBase` for a [`TILE_PX`]-sized tile.
///
/// The reference's `zBase = 2` (`AmplifyOpts::default`) is quoted against its
/// own `_lodTile = 1024`: at level `z` a 1024 px tile resolves
/// `1024·2^z/(gw−1)` px per coarse cell, and `min(6, z − 2)` extra octaves is
/// as many as that can carry without aliasing. A [`TILE_PX`] tile reaches the
/// same ground resolution two levels deeper, so using `2` here would add two
/// octaves *past* what the tile can resolve — visible as noise, not as detail.
/// Shifting `zBase` by the same `log2` keeps the schedule identical at equal
/// ground resolution, which is also what makes a tile from here and a baked
/// 1024 px chunk agree.
pub fn z_base() -> i32 {
    AmplifyOpts::default().z_base + (REFERENCE_TILE_PX / TILE_PX).ilog2() as i32
}

/// `pyramidLevelForZoom` (reference line 10600, already ported) in this
/// caller's own terms: the pyramid level whose tile pixels best match the
/// screen at `px_per_cell` screen pixels per coarse cell.
///
/// The reference asks the same question against its render canvas —
/// `pyramidLevelForZoom(span, _lodRenderW(), _lodTile, state.lodMaxLevel||8)`
/// (line 11009), where `_lodRenderW() · span` is the map's total width in
/// render pixels at that zoom. This port draws straight to the screen, so the
/// same quantity is `gw · px_per_cell`, which is what `base_w · scale` is
/// below.
pub fn level_for_zoom(px_per_cell: f64, gw: usize) -> i32 {
    level_for_zoom_to(px_per_cell, gw, BASE_MAX_LEVEL)
}

/// A quality tier's ceiling (`lod_worker::LodBudget::max_level`, written
/// against [`BASE_MAX_LEVEL`]) carried onto a map whose own deepest level is
/// `map_max` ([`max_level_for_map`], Ruling FG): the same number of levels
/// short of it, so Performance stays one level shallower than the map allows
/// on a deep map too. On a base-depth map it is `tier_max` itself.
pub fn tier_max_for_map(tier_max: i32, map_max: i32) -> i32 {
    tier_max + (map_max - BASE_MAX_LEVEL)
}

/// [`level_for_zoom`] with the map's own ceiling `max_level`
/// ([`max_level_for_map`], Ruling FG), itself clamped to `0..=`[`MAX_LEVEL`].
pub fn level_for_zoom_to(px_per_cell: f64, gw: usize, max_level: i32) -> i32 {
    pyramid_level_for_zoom(px_per_cell, gw as f64, TILE_PX as f64, Some(max_level.clamp(0, MAX_LEVEL)))
}

/// **LOD-D3's morph parameter**: how far level `z` has faded in at
/// `px_per_cell` screen pixels per coarse cell. `0.0` means "draw this tile's
/// parent", `1.0` means "draw this tile", and `lod_tile.gdshader` mixes the
/// two — `LOD_DETAIL_SCOPE.md` LOD-D3, *"the shader takes `t = smoothstep(0,
/// 1, log2(screen_px_per_cell / level_px_per_cell(z)) + 0.5)` and outputs
/// `mix(parent_sample, tile_sample, t)`, so a level fades in across its own
/// half-level band instead of switching at the `js_round` boundary."*
///
/// # Why this lives here and not in GDScript
///
/// It is the **same expression** [`level_for_zoom`] rounds, minus the
/// rounding: `level_px_per_cell(z)` is `TILE_PX · 2^z / gw`, so
/// `log2(px_per_cell / level_px_per_cell(z))` is `log2(gw · px_per_cell /
/// TILE_PX) − z`, which is `pyramid_level_for_zoom`'s own `log2(want) − z`.
/// Written out again on the shell side it would be two expressions that have
/// to agree, and the one thing this milestone cannot afford is for the fade
/// and the level switch to disagree about *where* the boundary is — that
/// disagreement is visible as exactly the pop the fade exists to remove. The
/// guards are shared for the same reason: `max(0.01, px_per_cell)` and
/// `max(1.0, …)` are `pyramid_level_for_zoom`'s, reproduced so that the two
/// functions are evaluating one quantity.
///
/// # The invariant, which `the_morph_hands_over_exactly_at_the_level_boundary`
/// asserts rather than this comment claiming it
///
/// At the zoom where [`level_for_zoom`] switches from `z` to `z + 1` —
/// `want = 2^(z+0.5)`, where JS's round-half-up takes the level up — this
/// returns **`1.0` for `z`** and **`0.0` for `z + 1`**. So the frame before
/// the switch draws level `z`'s tile at full strength, and the frame after
/// draws level `z + 1`'s parent, which *is* level `z`'s tile. The picture is
/// the same on both sides of the switch; nothing pops. Drop the `+ 0.5` and
/// the frame before the switch is a 50/50 blend instead, which is the pop
/// back.
///
/// `1.0` (not `0.0`) for a degenerate world, so a caller that asks before
/// `generate()` draws its tile rather than dissolving it into nothing.
pub fn morph_for_zoom(px_per_cell: f64, gw: usize, z: i32) -> f64 {
    if gw < 2 {
        return 1.0;
    }
    smoothstep01(continuous_level(px_per_cell, gw) - z as f64 + 0.5)
}

/// The zoom's **continuous** pyramid level, `log2(max(1, gw · px_per_cell /
/// TILE_PX))`: the quantity [`level_for_zoom`] rounds and [`morph_for_zoom`]
/// fades over, factored out (2026-10-18) so EF-9.4's continuous effective level
/// (`cartalith_engine::continuous_lod`, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md`
/// §8.5) adds its boost to exactly the number the morph and the level switch
/// already agree on. The same `f64` operations in the same order as the
/// expression it replaced in [`morph_for_zoom`], so that function's results are
/// unchanged bit for bit. `0.0` for a degenerate world (`gw < 2`).
pub fn continuous_level(px_per_cell: f64, gw: usize) -> f64 {
    if gw < 2 {
        return 0.0;
    }
    let want = f64::max(1.0, (gw as f64 * f64::max(0.01, px_per_cell)) / TILE_PX as f64);
    want.log2()
}

/// GLSL `smoothstep(0.0, 1.0, x)` — clamp, then `x²(3 − 2x)`.
///
/// Spelled out here rather than left to the shader because [`morph_for_zoom`]
/// hands the shell a finished number: one implementation, one set of tests,
/// and no second copy of the curve to keep in step.
fn smoothstep01(x: f64) -> f64 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Tiles per axis at pyramid level `z` — `2^z`, [`pyramid_dims`] re-exported
/// so the GDScript compositor reads the count rather than recomputing it.
pub fn tiles_per_axis(z: i32) -> u32 {
    pyramid_dims(z.clamp(0, MAX_LEVEL)).cols
}

/// The `(z, col, row)` chunk's footprint in coarse **sample** coordinates —
/// `pyramidTileBounds` exactly, i.e. `[0, gw−1] × [0, gh−1]` split `2^z` ways
/// per axis, so adjacent tiles *share* their edge sample and agree on it
/// bit-for-bit.
///
/// `None` before any world (`gw < 2 || gh < 2`, which would make the step
/// zero or negative) or for an index outside the level's own `2^z × 2^z` grid.
pub fn tile_bounds(gw: usize, gh: usize, z: i32, col: i32, row: i32) -> Option<FloatRegion> {
    if gw < 2 || gh < 2 || !(0..=MAX_LEVEL).contains(&z) || col < 0 || row < 0 {
        return None;
    }
    let n = pyramid_dims(z).cols;
    if col as u32 >= n || row as u32 >= n {
        return None;
    }
    Some(pyramid_tile_bounds(gw, gh, z, col as u32, row as u32))
}

/// The tile's output size in pixels — `tile_dims` over the level's own grid,
/// the same call [`pyramid_tile`] makes internally. Square for a square map,
/// aspect-matched otherwise.
pub fn tile_size_px(gw: usize, gh: usize, z: i32) -> (usize, usize) {
    let n = pyramid_dims(z.clamp(0, MAX_LEVEL)).cols as usize;
    let sel = Region { x: 0, y: 0, w: gw.saturating_sub(1), h: gh.saturating_sub(1) };
    let d = tile_dims(&sel, n, n, TILE_PX);
    (d.w, d.h)
}

/// Synthesizes one deep-zoom tile as **the map's own biome colour**, at tile
/// resolution — `renderBiomeTileRGBA` over `pyramid_tile`'s amplified height.
///
/// This is `LOD_DETAIL_SCOPE.md` LOD-D2's whole scope line: *"`lod_bridge::
/// synthesize_tile_rgba` returns `render_biome_tile_rgba(pyramid_tile(...))`"*.
///
/// # The two halves, and why each is where it is
///
/// **The height** is [`pyramid_tile`] verbatim — `refine_tile`'s bilinear
/// upsample plus its fixed coarse-frequency detail, then `add_zoom_detail`'s
/// `min(6, z - `[`z_base`]`)` progressively finer octaves — so a tile drawn
/// here and a chunk baked into the atlas over the same ground are the same
/// numbers. Unchanged by this milestone.
///
/// **The colour** is [`render::render_biome_tile_rgba`], which is the
/// reference's own function (LOD-D1: golden, worst delta `0`). Everything it
/// needs beyond the tile's own height comes from `ctx` and `tf`, which the
/// caller owns and caches — see this module's header for the measurement that
/// forces that split, and `render::GridPrecompute` for the mechanism.
///
/// `bounds` is [`tile_bounds`] unchanged, and the two conventions line up
/// exactly rather than approximately: `pyramid_tile_bounds` returns the tile's
/// span in **sample** coordinates (`x = col * step`, `w = step`, `step =
/// (gw-1)/2^z`), and `amplify_region` maps output pixel `ox` to `rx + ox/(W-1)
/// * step` — so pixel `0` sits at `bounds.x` and pixel `W-1` at `bounds.x +
/// bounds.w`, which is `TileBounds`' documented "first pixel centre to last
/// pixel centre" to the letter. `adjacent_tiles_share_their_edge_column`
/// asserts it rather than leaving it to this comment.
///
/// `seed` is the caller's own world seed (`WorldGen::seed`), the same
/// convention `region_export_tiles` uses — "an export must match the world it
/// was drawn over, not a caller-guessed one" applies just as much to an
/// interactive tile. The **sea level and the height field come from `ctx`**,
/// not from separate arguments: they used to be passed in beside a field the
/// caller also passed in, which made it possible to amplify one world and
/// colour another. One source now.
///
/// Returns `(rgba_bytes, out_w, out_h)` — `rgba_bytes.len() == out_w * out_h *
/// 4`, ready to hand `Image::create_from_data` directly. `None` for anything
/// [`tile_bounds`] itself rejects, for a `ctx` whose field is shorter than
/// `gw * gh`, and for a `tf` built for a different grid (which
/// `render_biome_tile_rgba` reports as an empty `Vec`, checked here so a
/// caller error surfaces as "no tile" rather than as a mis-sized `Image`) —
/// `cartalith-rust-conventions`: no panic crosses the gdext boundary.
/// The interactive path draws rivers (`synthesize_tile_rgba_rivers`); this
/// river-less form is what the tests and the stored-pyramid helpers call.
#[allow(dead_code)]
pub fn synthesize_tile_rgba(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
) -> Option<(Vec<u8>, usize, usize)> {
    synthesize_tile_rgba_with_z_base(ctx, tf, z, col, row, seed, z_base(), None, None, None, 0, None)
}

/// [`synthesize_tile_rgba`] with the rivers drawn into the tile: `rivers` is
/// the network [`crate::river_stroke::rasterize`] fills into a layer at THIS
/// tile's own resolution -- never the screen texture's rivers upsampled --
/// which `render::render_biome_tile_rgba_rivers` then composites before the
/// Painter styles, the paper and the grade, exactly as the screen texture
/// does. `None` is [`synthesize_tile_rgba`].
///
/// **RIM-7**: `fans` are RIM-4's delta fans (`lod_worker::SnapshotInputs::river_fans`),
/// stroked before the network by `river_stroke::rasterize_with`, so the delta
/// the painted screen path draws below the deep-zoom switch is in the tile
/// above it. `None` -- and fans with `rivers` `None`, which have no network
/// to sit on and are never drawn -- is the tile exactly as before RIM-7.
///
/// **RIM-7, the painted river** (2026-10-05): with `paint`
/// (`lod_worker::SnapshotInputs::river_paint`, a look that paints its rivers)
/// and the network drawn, the tile PAINTS the river instead of stroking it --
/// `river_field::PaintSource::raster` at this tile's own pixels, the screen's
/// own per-pixel law (width, taper, colour, headwater fade, floodplain, bank
/// line), fans included -- so a river looks the same either side of the
/// deep-zoom switch. `paint` `None` is the stroke, byte for byte as before.
#[allow(clippy::too_many_arguments)]
pub fn synthesize_tile_rgba_rivers(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
) -> Option<(Vec<u8>, usize, usize)> {
    synthesize_tile_rgba_rivers_conformed(ctx, tf, z, col, row, seed, rivers, fans, paint, 0)
}

/// **EF-9.4** -- [`synthesize_tile_rgba_rivers`] for a tile drawn beside ground
/// one level coarser: `conform` is the tile's 8-neighbour mask
/// (`cartalith_engine::subdivision::NEIGHBOUR_OFFSETS`), and every set bit's
/// neighbour rect pulls this tile's heights toward the level-`(z - 1)` field
/// within `cartalith_engine::elevation::CONFORM_BAND_TEXELS` -- EF-9.3's rule,
/// run by `cartalith_engine::elevation::conform_tile_in_place` over the padded
/// shading tile and the water tile alike, so the halo the shading stencils read
/// is conformed at its own ground position too.
///
/// **`conform == 0` is [`synthesize_tile_rgba_rivers`] byte for byte**: the
/// conform step is skipped by control flow, not by a zero weight, which is what
/// keeps EF-9.4's toggle-off display identical to today's. A conformed tile is
/// therefore a *different tile* from the plain one at the same `(z, col, row)`,
/// and every cache that holds one keys on the mask as well
/// (`lod_worker::LodWorker::request_conformed`, `viewport_host.gd`'s
/// `_lod_key`). Colour is conformed in two steps: it is recomputed from the
/// conformed heights by the same colouriser, and then -- because the
/// colouriser shades at each level's own texel spacing, so equal heights do not
/// give equal colour -- cross-faded inside the same band, with the same weight,
/// toward the plain level-`(z - 1)` tile under this one
/// (`cartalith_engine::elevation::conform_colour_in_place`, 2026-10-18). That
/// second step synthesises the parent tile as well, so a conformed tile costs
/// about two plain syntheses.
#[allow(clippy::too_many_arguments)]
pub fn synthesize_tile_rgba_rivers_conformed(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
    conform: u8,
) -> Option<(Vec<u8>, usize, usize)> {
    synthesize_tile_rgba_with_z_base(ctx, tf, z, col, row, seed, z_base(), rivers, fans, paint, conform, None)
}

/// [`synthesize_tile_rgba_rivers_conformed`] with the colour half's parent tile
/// supplied: `parent` must be exactly what this function returns for
/// `(z - 1, col / 2, row / 2)` with `conform == 0` and the same inputs -- the
/// plain tile the colour is cross-faded toward. `lod_worker::LodSnapshot` keeps
/// recent plain tiles and passes one here, so a region's four children and the
/// plain tile the shell shows meanwhile share one synthesis of it. `None`
/// synthesises it, which is [`synthesize_tile_rgba_rivers_conformed`]. Ignored
/// when `conform == 0`.
#[allow(clippy::too_many_arguments)]
pub fn synthesize_tile_rgba_rivers_conformed_with_parent(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
    conform: u8,
    parent: Option<(&[u8], usize, usize)>,
) -> Option<(Vec<u8>, usize, usize)> {
    synthesize_tile_rgba_with_z_base(ctx, tf, z, col, row, seed, z_base(), rivers, fans, paint, conform, parent)
}

/// [`synthesize_tile_rgba`] with `opts.zBase` supplied rather than taken from
/// [`z_base`] — the seam through which the tests can switch `add_zoom_detail`
/// off (`z_base == z` makes it a documented no-op) and measure what the
/// progressive octaves are actually worth at each depth. Not part of the
/// `#[func]` surface: the shell has no business choosing this.
#[allow(clippy::too_many_arguments)]
fn synthesize_tile_rgba_with_z_base(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
    zb: i32,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
    conform: u8,
    parent: Option<(&[u8], usize, usize)>,
) -> Option<(Vec<u8>, usize, usize)> {
    let t = tile_heights(ctx, tf, z, col, row, seed, zb, conform, 1.0)?;
    let mut rgba = colour_tile_heights(ctx, tf, &t, rivers, fans, paint)?;
    // EF-9.4, the colour half of the geomorph (2026-10-18): conformed heights
    // alone left two thirds of the mixed-level colour jump, because the
    // colouriser shades at each level's own texel spacing
    // (`cartalith_engine::elevation::conform_colour_in_place`'s doc has the
    // measurement). Inside the same band, with the same weight, the colour is
    // cross-faded toward the plain level-`(z - 1)` tile under this one -- the
    // tile the coarser neighbour across the edge agrees with -- so the edge
    // draws the coarser level's own pixels. Skipped by control flow for
    // `conform == 0`, like the height half, so a plain tile is untouched.
    if conform != 0 && z >= 1 {
        let owned;
        let (parent, pw, ph) = match parent {
            Some(p) => p,
            None => {
                owned = synthesize_tile_rgba_with_z_base(ctx, tf, z - 1, col >> 1, row >> 1, seed, zb, rivers, fans, paint, 0, None)?;
                (owned.0.as_slice(), owned.1, owned.2)
            }
        };
        let id = ChunkId::new(z as u32, col as u32, row as u32);
        let near = cartalith_engine::subdivision::neighbour_rects(ctx.gw, ctx.gh, id, conform);
        let band = cartalith_engine::elevation::CONFORM_BAND_TEXELS;
        cartalith_engine::elevation::conform_colour_in_place(ctx.gw, ctx.gh, id, t.w, t.h, &mut rgba, parent, pw, ph, &near, band);
    }
    Some((rgba, t.w, t.h))
}

/// **Colours one built tile** -- the plain colour half every tile path shares:
/// the rivers rastered at the tile's own pixels, then
/// `render::render_biome_tile_rgba_water` over the shading and water tiles.
///
/// Split out of [`synthesize_tile_rgba_with_z_base`] (3D-2, 2026-11-12) so the
/// 3D view's [`synthesize_tile_rgba_and_relief`] colours its tile with this
/// very code instead of a restated copy, which is how 3D-0's worktree-only
/// accessor fell behind the 2D path (it predates Ruling CW's volcano colours).
/// Moving the body changed no call, argument or order, so a 2D tile is the
/// same bytes by control flow; `lod_worker`'s
/// `relief_tile_colour_is_the_2d_tile_byte_for_byte` exercises it.
///
/// Must never return a short buffer: a `tf` built for another grid makes the
/// colouriser return an empty `Vec`, surfaced here as `None` ("no tile", see
/// `synthesize_tile_rgba`'s contract).
fn colour_tile_heights(
    ctx: &RenderCtx,
    tf: &TileFields,
    t: &TileHeights,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
) -> Option<Vec<u8>> {
    // The rivers at this tile's own pixels: pixel `x` sits at sample
    // coordinate `tb.x + x * cx`, the renderer's own mapping (`cx` from the
    // core size, as `render_biome_tile_rgba_padded` computes it). Painted for
    // a look that paints them (RIM-7), stroked otherwise.
    let layer = rivers.map(|g| {
        let cx = t.tb.w / (t.w.max(2) - 1) as f64;
        let cy = t.tb.h / (t.h.max(2) - 1) as f64;
        let map = crate::river_stroke::RasterMap::tile(t.tb.x, t.tb.y, cx, cy);
        match paint {
            Some(p) => p.raster(map, t.w, t.h),
            None => crate::river_stroke::rasterize_with(g, fans, ctx.appearance(), t.w, t.h, map),
        }
    });
    let rgba = render::render_biome_tile_rgba_water(ctx, &t.tile, t.water.as_deref(), t.w, t.h, t.pad, t.tb, tf, layer.as_ref());
    (rgba.len() == t.w * t.h * 4).then_some(rgba)
}

/// The pyramid level up to which the 3D view keeps the zoom-detail octaves whole (a labelled judgement from the
/// 2026-11-21 frames: x4 at levels 3..5 read well, x16 at 5..7 was lumpy).
pub const VIEW3D_DETAIL_FULL_Z: f64 = 4.0;
/// The level from which the 3D view's relief tiles carry their least zoom detail ([`VIEW3D_DETAIL_LEAST`]).
pub const VIEW3D_DETAIL_LEAST_Z: f64 = 7.0;
/// **The share of 2D's added relief a deep 3D tile keeps** (2026-12-27; `0` before, nothing left from level 7). Under the
/// softer relief (Ruling LC item 65) the light alone no longer carries a summit whose added relief is all faded out: at 64
/// times zoom the 3D view had 0.31 of detail against 2D's 1.58 (`_view3d_quadtree_probe.gd`, B6, bar 0.4 of 2D's). Measured
/// there: 0.25 gives 0.45, 0.4 gives 0.61, 0.5 gives 0.75, and the bar is 0.63. The bumps are 2D's own at half the height, so
/// as round as the owner's choice D makes them; the ground gets 19 % rougher than with none, and 64 % with all of them
/// (`docs/evidence/refactor-r1.5-soft-relief-3d-snow-2026-12-27/`).
pub const VIEW3D_DETAIL_LEAST: f64 = 0.5;

/// **F20 (owner, 2026-11-21): "turn off the embossing effect at deeper zooms" in the 3D view.** The share of the
/// kilometre zoom-detail law's added height that a 3D relief tile at pyramid level `z` carries: `1` up to
/// [`VIEW3D_DETAIL_FULL_Z`], smoothly down to [`VIEW3D_DETAIL_LEAST`] at [`VIEW3D_DETAIL_LEAST_Z`]. Why: the deep tiles'
/// octaves were tuned to be shaded in 2D; displaced as geometry at full height and shaded into the drape they read as
/// embossed, spiky lumps (F20's x16 and x64 frames, `4b90dad85`). Only the 3D relief tile uses it, so no 2D pixel moves.
/// Must never leave `[0, 1]` and must never rise with `z` (a level cannot carry more detail than a coarser one).
pub fn view3d_detail_scale(z: i32) -> f64 {
    let t = ((z as f64 - VIEW3D_DETAIL_FULL_Z) / (VIEW3D_DETAIL_LEAST_Z - VIEW3D_DETAIL_FULL_Z)).clamp(0.0, 1.0);
    1.0 - (1.0 - VIEW3D_DETAIL_LEAST) * t * t * (3.0 - 2.0 * t)
}

/// The volcano furrows' share for a tile that carries `detail` of the added relief ([`view3d_detail_scale`]): F20's own
/// curve, `1` at `1` down to none at [`VIEW3D_DETAIL_LEAST`] and below. The furrows still go out in full with depth, because
/// in 3D they are the "combed, spiky streaks" of that finding; what [`VIEW3D_DETAIL_LEAST`] brings back is round bumps only.
fn furrow_scale(detail: f64) -> f64 {
    ((detail - VIEW3D_DETAIL_LEAST) / (1.0 - VIEW3D_DETAIL_LEAST)).clamp(0.0, 1.0)
}

/// **One plain tile's colour and the relief it was coloured from, from one
/// synthesis** -- `3D_VIEWPORT_SCOPE.md` §3.1, for the 3D view (3D-2).
///
/// **F20 (owner, 2026-11-21): from level [`VIEW3D_DETAIL_FULL_Z`] the heights, and so the colour shaded from them,
/// carry progressively less of the added zoom detail ([`view3d_detail_scale`]), half of it from [`VIEW3D_DETAIL_LEAST_Z`], so
/// the "plain 2D tile" below is exact only up to that level.**
///
/// What it returns: [`TileRelief`], whose `rgba` is the plain 2D tile at
/// `(z, col, row)` (the same [`tile_heights`] and [`colour_tile_heights`] calls
/// [`synthesize_tile_rgba_rivers_conformed`] makes with `conform == 0`), and
/// whose `height` is that tile's own shading heights over its core, with every
/// pixel the 2D water test calls **sea** set to `sea_level`. Why: §3.1's first
/// guarantee, "2D and 3D agree on height by construction", and §3.6's "the
/// shoreline is decided by the same height test as the 2D tile's water"
/// (`render::tile_water_mask`, which reads the water tile where there is one).
/// Lakes keep their heights; their colour is in the drape. `water` is that
/// same test's answer per pixel (3D-4: the relight must not shade water, and a
/// lake's relief is its bed, so the height alone cannot say where a lake is).
///
/// Never a second synthesis and never a different tile: the 2D picture does
/// not call this, so nothing 2D draws can move because of it. `None` exactly
/// where the colour path refuses (no world, an index outside the level, a
/// malformed context).
#[allow(clippy::too_many_arguments)]
pub fn synthesize_tile_rgba_and_relief(
    ctx: &RenderCtx,
    tf: &TileFields,
    z: i32,
    col: i32,
    row: i32,
    seed: i32,
    rivers: Option<&crate::river_stroke::RiverGeometry>,
    fans: Option<&crate::river_stroke::RiverGeometry>,
    paint: Option<&crate::river_field::PaintSource>,
) -> Option<TileRelief> {
    let t = tile_heights(ctx, tf, z, col, row, seed, z_base(), 0, view3d_detail_scale(z))?;
    let rgba = colour_tile_heights(ctx, tf, &t, rivers, fans, paint)?;
    let mask = render::tile_water_mask(ctx, &t.tile, t.water.as_deref(), t.w, t.h, t.pad, t.tb, tf);
    if mask.len() != t.w * t.h {
        return None;
    }
    let pw = t.w + 2 * t.pad;
    let sea = ctx.sea_level as f32;
    let mut height = Vec::with_capacity(t.w * t.h);
    for y in 0..t.h {
        for x in 0..t.w {
            let v = t.tile[(y + t.pad) * pw + x + t.pad];
            height.push(if mask[y * t.w + x] == render::TILE_SEA { sea } else { v });
        }
    }
    // 3D-4: the heights the colour tile's light was shaded from, over the core plus `sp` pixels of the halo on every
    // side (B7, 2026-12-15). The 2D tile shades its edge pixels from this padded buffer; cropping it to the core left
    // the 3D relight's meso stencil one-sided at each tile edge, so the two tiles of a seam read two different slopes
    // (`docs/evidence/probe-health-2026-12-15/README.md` §1). `sp` is the meso reach `view3d_quadtree.gdshader` reads,
    // `max(2, trunc(min(w, h) / MESO_STEP_DIV))`; `tile_halo_px` makes `t.pad` at least that, and `min` keeps the read
    // inside the buffer if it ever were not (the shader then falls back to its edge rescale).
    let sp = ((t.w.min(t.h) as f64 / render::MESO_STEP_DIV).trunc() as usize).max(2).min(t.pad);
    let (sw, sh) = (t.w + 2 * sp, t.h + 2 * sp);
    let o = t.pad - sp;
    let src: &[f32] = &t.tile;
    let styled = render::shading_tile(ctx, &t.tile, t.w, t.h, t.pad, t.tb);
    let s = styled.as_deref().unwrap_or(src);
    let shade = (0..sh).flat_map(|y| (0..sw).map(move |x| (y, x))).map(|(y, x)| s[(y + o) * pw + x + o]).collect();
    Some(TileRelief { rgba, w: t.w, h: t.h, tb: t.tb, height, water: mask, shade, shade_pad: sp })
}

/// What [`synthesize_tile_rgba_and_relief`] returns: one plain tile's colour
/// and its relief, laid out alike (row-major, `w × h`, pixel `(0, 0)` at
/// sample `(tb.x, tb.y)` and pixel `(w-1, h-1)` at `(tb.x + tb.w, tb.y + tb.h)`,
/// so adjacent tiles share their edge pixel as [`tile_bounds`] says).
pub struct TileRelief {
    /// RGBA8, `w * h * 4` bytes: the 2D tile exactly.
    pub rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    /// The coarse-sample rectangle the tile covers.
    pub tb: TileBounds,
    /// Normalised heights `[0, 1]`, `w * h`: the shading tile, with sea pixels
    /// at exactly `sea_level` (see the function's doc).
    pub height: Vec<f32>,
    /// `w * h` water classes from [`render::tile_water_mask`], the 2D tile's own
    /// water test: `0` land, `1` sea, `2` lake. 3D-4's relight shades land
    /// only (`view3d_quadtree.gdshader`).
    pub water: Vec<u8>,
    /// `(w + 2 shade_pad) * (h + 2 shade_pad)` heights the colour tile's light was shaded from
    /// ([`render::shading_tile`]: the rock-styled tile under the kilometre
    /// law, else the tile itself), unflattened: the core plus `shade_pad`
    /// pixels of the neighbouring ground on every side. 3D-4's relight takes its
    /// normals from these, never `height`, whose sea is flattened and whose
    /// rock is not styled (a styled summit would keep the map's shading).
    /// Core pixel `(x, y)` is at `(y + shade_pad) * (w + 2 shade_pad) + x + shade_pad`.
    pub shade: Vec<f32>,
    /// The border `shade` carries on each side (B7, 2026-12-15): the relight's
    /// meso reach, so a normal at a tile edge reads both sides of it as the 2D
    /// tile's light did. Never larger than the tile's own halo.
    pub shade_pad: usize,
}

/// **3D-3: a relief tile low-passed onto a `g × g` vertex grid**
/// (`3D_VIEWPORT_SCOPE.md` §3.2, §8.3's candidate (a)).
///
/// What it does: vertex `(i, j)` sits at tile pixel `(i·(w−1)/(g−1),
/// j·(h−1)/(g−1))`, the layout [`TileRelief`] and [`tile_bounds`] share (pixel
/// 0 on the footprint's first sample, pixel `w−1` on its last), and takes the
/// mean of the pixels within half a vertex step of it on each axis (a box
/// low-pass). Why: §8.3 measured the deep-zoom heights displaced texel for
/// texel as needles; the geometry carries the silhouette and the drape the
/// detail (§3.2), so a vertex must stand for the ground around it, not one
/// texel of it.
///
/// **The edges are what make neighbours meet.** A vertex on the tile's edge
/// is shared with the neighbouring tile, which has its own pixels on the other
/// side. So an edge vertex averages **along the edge only** (the edge row or
/// column, which both tiles hold as the same samples, [`tile_bounds`]), and a
/// corner vertex is the corner pixel itself. A box clamped into the core would
/// average a different set of pixels on each side and open a crack.
///
/// Must never: read outside `height` (`None` when `height.len() != w·h`, `w`
/// or `h` under 2, or `g` under 2), or return a grid whose length is not
/// `g·g`.
pub fn geometry_grid(height: &[f32], w: usize, h: usize, g: usize) -> Option<Vec<f32>> {
    if w < 2 || h < 2 || g < 2 || height.len() != w * h {
        return None;
    }
    let sx = (w - 1) as f64 / (g - 1) as f64;
    let sy = (h - 1) as f64 / (g - 1) as f64;
    // The pixels within half a step of `p` on an axis of `n` pixels, as an
    // inclusive range; at least the nearest pixel.
    let span = |p: f64, step: f64, n: usize| -> (usize, usize) {
        let lo = (p - step * 0.5).ceil().max(0.0) as usize;
        let hi = ((p + step * 0.5).floor() as usize).min(n - 1);
        if lo > hi {
            let c = (p.round() as usize).min(n - 1);
            (c, c)
        } else {
            (lo, hi)
        }
    };
    let mut out = Vec::with_capacity(g * g);
    for j in 0..g {
        let py = j as f64 * sy;
        let (y0, y1) = if j == 0 { (0, 0) } else if j == g - 1 { (h - 1, h - 1) } else { span(py, sy, h) };
        for i in 0..g {
            let px = i as f64 * sx;
            let (x0, x1) = if i == 0 { (0, 0) } else if i == g - 1 { (w - 1, w - 1) } else { span(px, sx, w) };
            let mut sum = 0.0f64;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    sum += f64::from(height[y * w + x]);
                }
            }
            out.push((sum / ((y1 - y0 + 1) * (x1 - x0 + 1)) as f64) as f32);
        }
    }
    Some(out)
}

/// One tile's heights, before colour: the shading tile, the water tile when
/// it needs one, and the geometry both are laid out on. Built by
/// [`tile_heights`].
struct TileHeights {
    /// The tile's own size in pixels (`tile_size_px`), without the halo.
    w: usize,
    h: usize,
    /// The halo on every side (`render::tile_halo_px`); both height tiles
    /// are `(w + 2·pad) × (h + 2·pad)`.
    pad: usize,
    /// The coarse-grid rectangle the tile's core covers (`tile_bounds`).
    tb: TileBounds,
    /// Amplified from `ctx.field` -- RV-3's shaded valley field on a world
    /// that has one. Shades.
    tile: Vec<f32>,
    /// Amplified from `ctx.water_height()`, the world's own height, when the
    /// valley field changed a cell beside water inside this tile
    /// (`render::tile_water_differs`); `None` means `tile` decides water too,
    /// which it then does identically.
    water: Option<Vec<f32>>,
}

/// The heights [`synthesize_tile_rgba_rivers`] colours and
/// [`synthesize_tile_water_mask`] measures -- one builder, so the mask a test
/// reads is laid out and decided exactly as the tile is drawn.
///
/// **The water tile** (the repaint row, 2026-09-28): water is decided from the
/// world's height, never RV-3's shaded valley field. Where the valley changed
/// a cell beside water inside this tile, the same pixels are amplified a
/// second time from the world's height and every water test reads those; the
/// amplifier never moves a pixel across sea level, so this puts the shore
/// where the reference's tile does. Every other tile -- away from the river
/// mouths, and every tile of a world without a valley field -- is amplified
/// once, as before.
#[allow(clippy::too_many_arguments)]
fn tile_heights(ctx: &RenderCtx, tf: &TileFields, z: i32, col: i32, row: i32, seed: i32, zb: i32, conform: u8, detail_scale: f64) -> Option<TileHeights> {
    let (gw, gh) = (ctx.gw, ctx.gh);
    if ctx.field.len() < gw.checked_mul(gh)? {
        return None;
    }
    let bounds = tile_bounds(gw, gh, z, col, row)?;
    // `render::tile_amplify_opts`: the reference's opts, plus Ruling CI's
    // kilometre zoom detail when the look asks for it and the context knows
    // its map width (the info tiles and the zoom-ladder harness ask the same
    // function, so they cannot disagree with this tile).
    let mut opts = render::tile_amplify_opts(ctx, seed, zb);
    // F20 (owner, 2026-11-21): the 3D view's relief tiles fade the kilometre law's octaves at depth
    // (`view3d_detail_scale`); every 2D caller passes 1.0, which leaves `opts` untouched by control flow. Strength and limit
    // together, so the added height is 2D's times the scale, exactly: every step of the law is a `soft_cap`, which scales with
    // its cap. The strength alone (until 2026-12-27) hardly fades the steepest ground, which asks for many limits.
    if detail_scale < 1.0 {
        if let Some(km) = opts.km.as_mut() {
            km.strength *= detail_scale;
            km.cap *= detail_scale;
        }
    }
    // `pyramid_tile` sizes itself with the same `tile_dims` call; taking the
    // dimensions from `tile_size_px` and checking rather than reading them
    // off the result is what lets a caller (`viewport_host.gd`'s tile rect,
    // and the tests) ask for the size *without* synthesising a tile first,
    // with no second formula that could drift.
    let (out_w, out_h) = tile_size_px(gw, gh, z);
    let tb = TileBounds { x: bounds.x, y: bounds.y, w: bounds.w, h: bounds.h };
    // **The halo.** The colouriser's shading stencils (macro normal, meso
    // step, crest) read up to `pad` texels past the tile edge; given the
    // neighbouring ground there they shade a shared edge sample the same way
    // from both sides, and given nothing they clamp and the two tiles
    // disagree along every boundary -- `OUTSTANDING_WORK.md`'s LOD-tile
    // "sawtooth" row. The core of the padded height is `pyramid_tile`'s own
    // data bit for bit, so the atlas and this tile still agree on height.
    let pad = render::tile_halo_px(ctx, out_w, out_h, tb);
    let id = ChunkId::new(z as u32, col as u32, row as u32);
    // Ruling FG: the kilometre law's biome and rock roughness, from the
    // context's own climate rasters (`render::detail_roughness_at`); read only
    // when `opts.km` is set, so the reference schedule is untouched.
    let rho = |cx: f64, cy: f64| render::detail_roughness_at(ctx.temperature, ctx.rainfall, gw, gh, cx, cy);
    let rough: Option<cartalith_terrain::amplify::Roughness> =
        (ctx.temperature.len() >= gw * gh && ctx.rainfall.len() >= gw * gh).then_some(&rho);
    let (tw, th, mut tile) = pyramid_tile_padded_rough(ctx.field, gw, gh, id, TILE_PX, pad, &opts, rough);
    if (tw, th) != (out_w, out_h) {
        return None;
    }
    // Ruling CO item 3: the volcano flank furrows, after the amplifier and
    // before any conform pass, on the shaded tile and on the water tile alike
    // so the two stay the same function of their own fields. A no-op by
    // control flow unless the look's `edifice_furrows` is above zero and the
    // context carries the world's edifice frame (`render::add_tile_furrows`).
    render::add_tile_furrows_scaled(ctx, &mut tile, out_w, out_h, pad, tb, furrow_scale(detail_scale));
    let mut water = if render::tile_water_differs(ctx, tf, tb, out_w, out_h, pad) {
        let (ww, wh, mut wt) = pyramid_tile_padded_rough(ctx.water_height(), gw, gh, id, TILE_PX, pad, &opts, rough);
        render::add_tile_furrows_scaled(ctx, &mut wt, out_w, out_h, pad, tb, furrow_scale(detail_scale));
        ((ww, wh) == (out_w, out_h)).then_some(wt)
    } else {
        None
    };
    // EF-9.4: skipped outright for `conform == 0` (every tile of today's
    // display), so a plain tile is the pre-EF-9.4 tile by control flow. Each
    // height tile is pulled over the field it was amplified from, so the shaded
    // tile and the water tile stay the same function of their own fields.
    if conform != 0 {
        let near = cartalith_engine::subdivision::neighbour_rects(gw, gh, id, conform);
        let band = cartalith_engine::elevation::CONFORM_BAND_TEXELS;
        cartalith_engine::elevation::conform_tile_in_place(ctx.field, gw, gh, id, out_w, out_h, pad, &mut tile, &near, &opts, band);
        if let Some(wt) = water.as_mut() {
            cartalith_engine::elevation::conform_tile_in_place(ctx.water_height(), gw, gh, id, out_w, out_h, pad, wt, &near, &opts, band);
        }
    }
    Some(TileHeights { w: out_w, h: out_h, pad, tb, tile, water })
}

/// The water classes tile `(z, col, row)` draws (`render::tile_water_mask`:
/// `0` land, `1` sea, `2` lake, row-major over the tile's core), from the same
/// heights [`synthesize_tile_rgba_rivers`] colours. For tests that must show
/// the drawn shoreline did not move; `None` exactly where synthesis refuses.
#[allow(dead_code)]
pub fn synthesize_tile_water_mask(ctx: &RenderCtx, tf: &TileFields, z: i32, col: i32, row: i32, seed: i32) -> Option<Vec<u8>> {
    let t = tile_heights(ctx, tf, z, col, row, seed, z_base(), 0, 1.0)?;
    Some(render::tile_water_mask(ctx, &t.tile, t.water.as_deref(), t.w, t.h, t.pad, t.tb, tf))
}

// ---------------------------------------------------------------------------
// Storing a pyramid in the project archive — owner rulings 28/29
//
// **Wired 2026-09-22.** The five functions below were `pub` with no caller
// outside this file's own tests from 2026-09-06 until now; `project_bridge.rs`
// `WorldGen::project_save_with_documents`'s `include_lod_tiles` argument is
// the consumer, via `LodSnapshot::render_pyramid_masks`
// (`lod_worker.rs`) rather than [`synthesize_pyramid_masks`] directly — that
// method loops over the caller's own live `render_tile`, so a stored pyramid
// draws through exactly the attachments (lithology, splat, paint, ink, colour
// space) an interactive tile does, instead of a second, hand-built
// `RenderCtx`/`TileFields` pair that could silently disagree with them.
// `WorldGen::lod_save_pyramid_estimate_bytes` (`lib.rs`) is [`pyramid_mask_bytes`]'s
// `#[func]` — ruling 28's *"the size shown at save time"*. Both are still kept
// here rather than duplicated into a `#[cfg]`-free call site, which is what
// this note used to warn a sweep away from removing.
// ---------------------------------------------------------------------------

/// The pyramid depth `WorldGen::project_save_with_documents` stores when its
/// `include_lod_tiles` flag is set — rulings 28/29's *"the depth is the
/// writer's choice"* (`SAVEFILE_COMPAT.md` §16.1), made once here rather than
/// exposed as a second save-dialog control the rulings do not ask for.
///
/// **`4`, not [`MAX_LEVEL`], and not `5` or `6` either — measured, not
/// guessed, on the real target grid, 2026-09-22** (`CARTALITH_LOD_GW=2048
/// CARTALITH_LOD_GH=1311 CARTALITH_LOD_SEED=24601 cargo test -p
/// cartalith-godot --release --lib -- --ignored --nocapture
/// measure_a_stored_pyramid`, one world, one sample per depth — see
/// [`pyramid_mask_bytes`]'s own doc for the fuller table): `0..=4` deflates to
/// **18.10 MiB** in 1.45 s of synthesis, `0..=5` to **49.60 MiB** in 6.29 s,
/// `0..=6` to **131.02 MiB** in 32.91 s. Against the ~24.9 MiB whole archive
/// this grid was previously measured at (`LodTiles`'s own doc, §18.1), `4` is
/// the deepest level that does not roughly double the file on its own — `5`
/// already does, and `6` is 5x the archive by itself. A save dialog's opt-in
/// control should not multiply the file it is attached to by default; a
/// depth past `4` is exactly the kind of choice ruling 28 left the writer,
/// and this is that choice, named so a future pass can revisit it rather
/// than rediscover why `4` and not `5` or `10`.
pub const SAVE_PYRAMID_MAX_LEVEL: i32 = 4;

/// One tile's storable form: **RGB**, three bytes per pixel, without the
/// constant alpha [`synthesize_tile_rgba`] pads it out to.
///
/// **This dropped from four bytes to one and back to three, and the middle
/// number is why the producer id has to change.** Until 2026-09-21 a tile was
/// a shade-ratio mask -- one byte written three times, so `tile_mask` took the
/// R channel and `mask_to_rgba` fanned it back out, losslessly, at a quarter
/// of the bytes. A tile is a picture now (LOD-D2), R/G/B differ, and taking
/// one channel would store a greyscale map of a colour one. So the ratio the
/// archive pays moves with it: the *raw* cost is **3x** the old mask
/// ([`pyramid_mask_bytes`] is multiplied by exactly that), and the deflated
/// cost is **not** predictable from the old measurement, because what
/// compressed so well before was the three-identical-channels redundancy that
/// no longer exists. The old figures (levels 0..=6 over three real 2048x1311
/// worlds: masks 21.9 / 23.6 / 27.8 MiB against RGB PNGs at 65.2 / 69.9 /
/// 81.1 MiB) are kept here as the **prior** they are, not carried forward as a
/// claim about what RGB tiles will deflate to. (Since wired and re-measured:
/// see `pyramid_mask_bytes`.) Whoever wired ruling 28's save
/// path re-measured it; `measure_a_stored_pyramid` in this file's tests is the
/// harness that produced them and is still the way to.
///
/// Alpha is dropped rather than stored because
/// [`render::render_biome_tile_rgba`] documents it as *"alpha always `255`"*
/// -- and the round trip below asserts that on real synthesized tiles instead
/// of trusting the sentence.
pub fn tile_mask(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks_exact(4).flat_map(|px| [px[0], px[1], px[2]]).collect()
}

/// [`tile_mask`]'s inverse -- a stored tile back in the `RGBA8` shape
/// `Image::create_from_data` takes.
pub fn mask_to_rgba(mask: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(mask.len() / 3 * 4);
    for px in mask.chunks_exact(3) {
        out.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    out
}

/// What this build's tile synthesizer calls itself, for
/// `cartalith_io::project::LodTiles::producer`.
///
/// The archive's own key covers the *world* -- the heightmap, the grid, the
/// seed and the sea level. It cannot cover the producer's **constants** or the
/// **look**, which is what this is for: a build that moves `TILE_PX` or the
/// octave schedule, or a user who changes the appearance, would otherwise
/// decode last week's tiles over this week's map.
///
/// # `v2`, and why a stored `v1` must be refused rather than decoded
///
/// `LOD_DETAIL_SCOPE.md` LOD-D2: *"`tile_producer_id` becomes
/// `cartalith-lod/v2`. Stored v1 masks are refused by producer id, never
/// decoded under the new shader."* A v1 tile is a **shade-ratio mask** -- one
/// byte per pixel, `128` meaning "the detail changes nothing here" -- and
/// `lod_tile.gdshader` no longer multiplies anything, so a v1 pyramid read as
/// RGB would draw a flat mid-grey sheet over the map and read as a rendering
/// bug rather than as a stale cache. The leading version is **not** derived
/// and has to be bumped by hand when the arithmetic moves; this is that bump.
///
/// # The appearance is part of the id now, and that is new
///
/// A shade ratio was a property of the *height* alone, so a look change could
/// not invalidate a v1 tile. A coloured tile is `land_color`'s output, so
/// every ramp, strength, light and NPR flag on `TerrainAppearance` is an input
/// (`MISTAKES.md`: *"derive the list from the definition -- every argument of
/// the function you are guarding"*). `fp` below is an FNV-1a-64 of the
/// appearance's own **serde serialization**, which is derived from the struct
/// definition rather than from a hand-list -- so a field added to
/// `TerrainAppearance` is covered the day it is added, with nothing to
/// remember here. `the_producer_id_moves_with_every_appearance_field`
/// exercises that rather than asserting it.
///
/// **What it does not cover, stated rather than implied:** the river ink, the
/// lake mask, the colour space, the flow and lithology, the finished grid
/// raster and the paint/pack overrides also reach a tile, through `TileFields`
/// and the `RenderCtx` builders -- and the archive key covers none of them
/// either. That gap was open while nothing read a stored pyramid back; it was
/// closed on 2026-09-24 when the read path was wired, not here but one level
/// up: a stored pyramid's producer is
/// [`crate::lod_worker::LodSnapshot::producer_id`], which is this id plus
/// `;in=` and a digest of every one of those inputs
/// ([`crate::lod_worker::SnapshotInputs::fingerprint`]). This function stays
/// the constants-and-look half, and a pyramid stored under it alone (every
/// project saved before that date) is never seeded.
///
/// The interpolation of the `const`s is not test-covered and cannot be: no
/// test can vary a `const`, so `px={TILE_PX}` and the literal `px=256` are the
/// same string to any assertion. The test beside this one covers *membership*
/// -- a constant dropped from the id -- and says so.
///
/// `AmplifyOpts::default()`'s `seed` and `sea` are deliberately absent:
/// [`synthesize_tile_rgba`] overrides both from the live world, so the
/// defaults are never used and the live values are the archive key's job.
pub fn tile_producer_id(appearance: &render::TerrainAppearance) -> String {
    let o = AmplifyOpts::default();
    format!(
        "cartalith-lod/v2;px={TILE_PX};zb={};fp={:016x};freq={};amp={};ridged={};k={}",
        z_base(),
        appearance_fingerprint(appearance),
        o.detail_freq,
        o.detail_amp,
        o.ridged,
        o.zoom_detail_k,
    )
}

/// FNV-1a-64 of `serde_json` of the appearance -- the whole struct, field by
/// field, without this file naming any of them.
///
/// Serialization rather than `Debug` deliberately: `TerrainAppearance` carries
/// `#[serde(default)]` and is already the format a saved look is written in
/// (`WorldGen::set_appearance_preset`), so this fingerprint changes exactly
/// when a saved look would, and it cannot be moved by someone tidying a
/// `Debug` impl. A serialization failure returns `0` -- a fingerprint that
/// matches nothing rather than a panic across the gdext boundary.
pub(crate) fn appearance_fingerprint(a: &render::TerrainAppearance) -> u64 {
    let json = match serde_json::to_string(a) {
        Ok(j) => j,
        Err(_) => return 0,
    };
    // FNV-1a 64-bit offset basis and prime (Fowler-Noll-Vo, the standard
    // published constants); non-cryptographic, a change detector only.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in json.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    // Ruling ET: `lake_balance` is `#[serde(skip)]` (a generation switch, not a
    // look), so the JSON above cannot see it, yet it changes the water every
    // tile classifies. Mixed in only when ON, so every fingerprint with it
    // OFF -- every saved look, every test -- is the byte-identical value it
    // was before the field existed. `0xB1` is an arbitrary tag byte.
    if a.lake_balance {
        h ^= 0xB1;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    // Ruling JN: `lake_inflow_fill` is skipped from the JSON for the same reason and changes the same water, so the
    // same rule with its own arbitrary tag byte (`0xB2`): a world made by the other lake rule never reads these tiles.
    if a.lake_inflow_fill {
        h ^= 0xB2;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The **raw** bytes a stored pyramid of levels `0..=z_max` occupies, before
/// the archive's deflate — `sum(4^z) * tile_w * tile_h * 3`.
///
/// **The `* 3` is LOD-D2's** (*"`pyramid_mask_bytes` is recomputed for RGB
/// tiles, since the size Rulings 28/29 show at save grows about 3x raw"*): a
/// stored tile was one byte per pixel while it was a shade ratio and is three
/// now that it is a picture. See [`tile_mask`] for why the *deflated* figure
/// does not simply scale with it.
///
/// Exact and instant: it synthesizes nothing, so a save dialog can show the
/// cost before the user commits to paying it (ruling 28: *"off, with the
/// size shown at save time"*). `None` for a `z_max` [`tile_bounds`] itself
/// would reject.
///
/// **The stored figure is smaller and is content-dependent, so it is not
/// returned from here.** Re-measured 2026-09-22 on the real target grid
/// (`CARTALITH_LOD_GW=2048 CARTALITH_LOD_GH=1311 CARTALITH_LOD_SEED=24601
/// cargo test -p cartalith-godot --release --lib -- --ignored --nocapture
/// measure_a_stored_pyramid`, one world, one sample per depth — the
/// **previous** paragraph here (8.1-9.4% / 10.0-12.7%) was the pre-LOD-D2
/// one-channel figure, silently carried into a doc comment that already
/// said `* 3` above it, and was wrong in *direction* as well as magnitude:
/// levels `0..=4` deflate to **44.2%** of raw (18.10 of 40.96 MiB), `0..=5`
/// to **30.3%** (49.60 of 163.96 MiB), `0..=6` to **20.0%** (131.02 of
/// 655.96 MiB) — the ratio *falls* with depth (a colour tile compresses
/// better than the old three-identical-channels mask did, not worse), and
/// the absolute deflated bytes are 5-6x the pre-LOD-D2 numbers at the same
/// `z_max`. A single ratio baked in here would still be a model presented
/// as a measurement; re-run the command above rather than trust either
/// paragraph past its own date.
pub fn pyramid_mask_bytes(gw: usize, gh: usize, z_max: i32) -> Option<u64> {
    if gw < 2 || gh < 2 || !(0..=MAX_LEVEL).contains(&z_max) {
        return None;
    }
    let (w, h) = tile_size_px(gw, gh, 0);
    Some(cartalith_spatial::pyramid::pyramid_tile_count(z_max) * (w * h * 3) as u64)
}

/// Synthesizes every tile of levels `0..=z_max` as storable masks — the
/// **producer** ruling 28 found this port did not have, because
/// [`synthesize_tile_rgba`] makes tiles on demand and the atlas cache was
/// not yet built (`LOD_TILING_INTEGRATION_SCOPE.md` M3), so nothing held a tile
/// set to write.
///
/// **Not what `project_bridge.rs`'s save path calls, since 2026-09-22, and
/// that is deliberate.** `WorldGen::project_save_with_documents`'s
/// `include_lod_tiles` flag calls
/// [`crate::lod_worker::LodSnapshot::render_pyramid_masks`] instead, which
/// loops over [`crate::lod_worker::LodSnapshot::render_tile`] — the one
/// function this module's caller (`lib.rs`'s `lod_synthesize_tile`) also
/// calls for a live interactive tile — rather than a `ctx`/`tf` pair this
/// function's own caller has to build and keep in sync with that path's
/// attachments (lithology, splat, paint, ink, colour space) by hand. This
/// function stays live through `measure_a_stored_pyramid` below, which is
/// still the right harness for re-measuring the deflate ratio, and through
/// its own tests; the `#[warn(dead_code)]` on it outside `#[cfg(test)]` is
/// the accurate report that nothing in the shipped save path calls it any
/// more, not a sign it should be deleted.
///
/// Returns `(tile_w, tile_h, tiles)` in exactly the shape
/// `cartalith_io::project::LodTiles` takes. `None` on the same preconditions
/// [`synthesize_tile_rgba`] rejects, plus a `z_max` outside `0..=`[`MAX_LEVEL`].
///
/// One size covers the whole pyramid because [`tile_size_px`] is
/// level-independent: a level changes a tile's *footprint*, not its pixel
/// count. This loop does **not** re-check that per tile — a guard here proved
/// unreachable under a mutation run, and the format layer already enforces it
/// where it matters: `write_project` refuses any tile that is not exactly
/// `tile_w * tile_h * 3` (RGB) bytes, naming the tile
/// (`a_tile_of_the_wrong_size_is_refused_at_write_time`).
///
/// # This is O(4^z_max) and the caller has to mean it
///
/// Levels `0..=6` over a real 2048×1311 world took **14.3 s** — one sample,
/// release, this machine, `measure_a_stored_pyramid`'s own print. It is an
/// order of magnitude, not a benchmark: each level is 4× the tiles of the one
/// before, so the shape (seconds at 6, minutes past 7) is the useful part and
/// no depth makes it cheap. That is the other half of why the slot is off by
/// default.
///
/// No progress callback and no cancellation: this is deliberately the plain
/// loop, and the caller that wires it to a save dialog is the right place for
/// both — the same split `bake_all_tiles` already draws.
///
/// # Invalidation is two problems, and only one of them lives in the archive
///
/// **Across a save**, the archive owns it: `cartalith_io::project` computes a
/// `source_key` from the heightmap it writes, recomputes it from the heightmap
/// it reads, and drops the tiles on a mismatch. `StageGraph` structurally
/// cannot do that half — every stage in a fresh `StageGraph::new` starts at
/// version 0, so two different worlds' graphs are indistinguishable and none
/// of it survives a process.
///
/// **Within a session**, `cartalith_spatial::StageGraph` is the mechanism and
/// no second one should be invented: `WorldGen.stages` already marks
/// `PipelineStage::Height` on every path that moves terrain — `sculpt_commit`,
/// `carve_fjords`, `erode`, `undo`, `redo` — so a stored or in-memory tile set
/// is stale exactly when `any_stale`/the height stage's version says it is.
/// Whatever wires this into the save should drop the set on that signal rather
/// than on a heuristic. **A note for that lane, from reading the shell rather
/// than from this crate:** `viewport_host.gd` clears its live tiles in
/// `refresh()` (a new `generate()`/`load_save()`) and on `_set_lod_active(false)`,
/// and the sculpt-commit path deliberately does not call `refresh()` — it
/// assigns `map_view.texture` directly (`world_workspace.gd`, and its own
/// comment says why) — so a commit at a fixed zoom is a case worth checking
/// before assuming the in-session half is already covered.
pub fn synthesize_pyramid_masks(
    ctx: &RenderCtx,
    tf: &TileFields,
    z_max: i32,
    seed: i32,
) -> Option<(usize, usize, std::collections::BTreeMap<ChunkId, Vec<u8>>)> {
    if !(0..=MAX_LEVEL).contains(&z_max) {
        return None;
    }
    let (gw, gh) = (ctx.gw, ctx.gh);
    if gw < 2 || gh < 2 {
        return None;
    }
    let (tile_w, tile_h) = tile_size_px(gw, gh, 0);
    let mut tiles = std::collections::BTreeMap::new();
    for z in 0..=z_max {
        let n = tiles_per_axis(z) as i32;
        for col in 0..n {
            for row in 0..n {
                let (rgba, _, _) = synthesize_tile_rgba(ctx, tf, z, col, row, seed)?;
                tiles.insert(ChunkId::new(z as u32, col as u32, row as u32), tile_mask(&rgba));
            }
        }
    }
    Some((tile_w, tile_h, tiles))
}

/// Tests for the pure-Rust LOD tile surface: addressing, the morph curve, tile
/// synthesis, the stored-pyramid form and the producer id. They build a
/// synthetic `TestWorld` and need no Godot runtime; the two `#[ignore]`d
/// measurements are run by hand, alone, in release.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_engine::bake::pyramid_tile;

    /// Protects: Ruling ET's tile-cache rule: `lake_balance` is `#[serde(skip)]`, so the
    /// fingerprint must still move when it is on (or a toggled world would keep serving tiles
    /// drawn with the other water), and must not move when it is off (every pre-existing key);
    /// and Ruling JN's `lake_inflow_fill` the same way (mutant: its block dropped).
    #[test]
    fn the_appearance_fingerprint_sees_the_lake_balance_only_when_on() {
        let off = render::TerrainAppearance::default();
        assert!(!off.lake_balance);
        let on = render::TerrainAppearance { lake_balance: true, ..render::TerrainAppearance::default() };
        assert_ne!(appearance_fingerprint(&off), appearance_fingerprint(&on), "the switch must reach the tile cache key");
        let json_only = {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for b in serde_json::to_string(&off).unwrap().as_bytes() {
                h ^= *b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            h
        };
        assert_eq!(appearance_fingerprint(&off), json_only, "with it off the fingerprint is the unchanged FNV of the JSON");
        // Ruling JN's switch, skipped from the JSON too: it must move the key on its own (beside the balance).
        let fill = render::TerrainAppearance { lake_balance: true, lake_inflow_fill: true, ..render::TerrainAppearance::default() };
        assert_ne!(appearance_fingerprint(&on), appearance_fingerprint(&fill), "Ruling JN's lake rule must reach the tile cache key");
    }

    /// Same shape amplify.rs's own `synthetic_field` test helper uses (pure
    /// arithmetic, a quantised term so distinct tiles are actually distinct)
    /// — not reused directly since that helper is private to `amplify.rs`'s
    /// own test module.
    fn synthetic_field(gw: usize, gh: usize) -> Vec<f32> {
        let mut f = vec![0.0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let q = ((x * 7 + y * 13) % 11) as f64 / 10.0;
                let v = 0.25 + 0.5 * (x as f64 / gw as f64) + 0.08 * (q - 0.5);
                f[y * gw + x] = v.clamp(0.0, 1.0) as f32;
            }
        }
        f
    }

    // -- 3D-3: the geometry grid ----------------------------------------------

    /// Protects: `geometry_grid`'s three rules with hand-computed literals on a
    /// 9 × 9 tile of `x² + 10·y` (a curved field, so a box mean differs from a
    /// point sample and a wrong box width shows): an interior vertex is its 5 × 5
    /// box's mean (58, where the point is 56), an edge vertex averages along its
    /// edge only (18 on the top edge, 40 on the left), and a corner is its pixel.
    #[test]
    fn the_geometry_grid_boxes_interior_vertices_and_keeps_edges_on_the_edge() {
        let (w, h) = (9usize, 9usize);
        let height: Vec<f32> = (0..w * h).map(|p| ((p % w) * (p % w) + 10 * (p / w)) as f32).collect();
        let g = geometry_grid(&height, w, h, 3).expect("grid");
        assert_eq!(g.len(), 9);
        assert_eq!(g[4], 58.0, "interior vertex (1,1): mean of x^2 over 2..6 is 18, of 10y is 40");
        assert_eq!(g[1], 18.0, "top-edge vertex (1,0): along the edge only");
        assert_eq!(g[3], 40.0, "left-edge vertex (0,1): along the edge only");
        assert_eq!(g[0], 0.0, "corner (0,0) is its pixel");
        assert_eq!(g[8], 144.0, "corner (2,2) is its pixel, 64 + 80");
        assert!(geometry_grid(&height, w, h, 1).is_none(), "one vertex a side is no grid");
        assert!(geometry_grid(&height[1..], w, h, 3).is_none(), "a short buffer is refused, not read past");
    }

    /// Protects: the crack rule: two tiles that share their edge column (as
    /// `tile_bounds` neighbours do) but differ everywhere else give the SAME
    /// heights on that edge, so their meshes meet. A clamped 2D box would
    /// average different interiors on each side and fail this.
    #[test]
    fn neighbouring_tiles_agree_on_their_shared_edge_vertices() {
        let (w, h, g) = (17usize, 13usize, 5usize);
        let a: Vec<f32> = (0..w * h).map(|p| ((p * 37) % 101) as f32 * 0.01).collect();
        let mut b: Vec<f32> = (0..w * h).map(|p| ((p * 53) % 97) as f32 * 0.02).collect();
        for y in 0..h {
            b[y * w] = a[y * w + w - 1];
        }
        let ga = geometry_grid(&a, w, h, g).unwrap();
        let gb = geometry_grid(&b, w, h, g).unwrap();
        let mut interior_differs = false;
        for j in 0..g {
            assert_eq!(ga[j * g + g - 1], gb[j * g], "row {j}: the shared edge vertex differs");
            interior_differs |= ga[j * g + 1] != gb[j * g + 1];
        }
        assert!(interior_differs, "the fixture must differ off the edge, or the test pins nothing");
    }

    // -- addressing -------------------------------------------------------

    /// Protects: `tile_bounds` returns `None` for a world that has not generated
    /// (grids under 2x2), the guard that stops a zero or negative sample step.
    #[test]
    fn tile_bounds_none_before_any_world() {
        assert_eq!(tile_bounds(0, 0, 0, 0, 0), None);
        assert_eq!(tile_bounds(1, 1, 0, 0, 0), None);
    }

    /// Protects: `tile_bounds` rejects an index past the level's own `2^z` grid and
    /// a level outside `0..=MAX_LEVEL`, rather than clipping the way the retired
    /// fixed-cell grid did.
    #[test]
    fn tile_bounds_none_outside_the_level_grid() {
        // Level 2 is a 4x4 grid, so index 4 does not exist at all -- unlike
        // the old fixed-cell grid, whose last tile was merely clipped.
        assert_eq!(tile_bounds(256, 256, 2, 4, 0), None);
        assert_eq!(tile_bounds(256, 256, 2, 0, 4), None);
        assert_eq!(tile_bounds(256, 256, -1, 0, 0), None);
        assert_eq!(tile_bounds(256, 256, MAX_LEVEL + 1, 0, 0), None);
    }

    /// Protects: the pyramid addressing convention -- `[0, gw-1]` split `2^z` ways,
    /// adjacent tiles sharing their edge sample, the last tile ending at `gw-1`.
    #[test]
    fn tile_bounds_tile_the_whole_sample_range_and_share_their_edges() {
        // The pyramid convention `pyramid_tile_bounds` states: `[0, gw-1]`
        // split `2^z` ways, adjacent tiles sharing the edge sample. Both
        // halves matter downstream -- the shared sample is what makes the
        // seam exact, and the `gw-1` (not `gw`) is what the sample-span rect
        // in `viewport_host.gd`'s `_lod_tile_rect` is written against.
        let a = tile_bounds(257, 257, 2, 0, 0).unwrap();
        let b = tile_bounds(257, 257, 2, 1, 0).unwrap();
        let last = tile_bounds(257, 257, 2, 3, 3).unwrap();
        assert_eq!((a.x, a.w), (0.0, 64.0));
        assert_eq!(b.x, a.x + a.w, "tile 1 must start on tile 0's last sample");
        assert_eq!(last.x + last.w, 256.0, "the last tile must end at gw-1");
    }

    /// Protects: `tiles_per_axis` is `2^z` and clamps a level outside
    /// `0..=MAX_LEVEL` instead of overflowing the shift.
    #[test]
    fn tiles_per_axis_doubles_per_level_and_clamps() {
        assert_eq!(tiles_per_axis(0), 1);
        assert_eq!(tiles_per_axis(3), 8);
        assert_eq!(tiles_per_axis(MAX_LEVEL), 1 << MAX_LEVEL);
        assert_eq!(tiles_per_axis(MAX_LEVEL + 5), 1 << MAX_LEVEL);
        assert_eq!(tiles_per_axis(-3), 1);
    }

    /// Protects: one more pyramid level per doubling of screen px per cell, the
    /// `MAX_LEVEL` cap, and a zero or negative zoom flooring at level 0.
    #[test]
    fn level_for_zoom_tracks_the_screen_and_stops_at_max() {
        // The property the depth fix rests on: one more level per doubling of
        // screen px per cell, so the tile's own px/cell keeps up with the
        // camera instead of saturating at a fixed tier.
        let gw = 512;
        let l1 = level_for_zoom(4.0, gw);
        let l2 = level_for_zoom(8.0, gw);
        let l3 = level_for_zoom(16.0, gw);
        assert_eq!(l2, l1 + 1);
        assert_eq!(l3, l2 + 1);
        // A cell filling the screen still resolves to a real level, capped.
        assert_eq!(level_for_zoom(1.0e6, gw), BASE_MAX_LEVEL);
        // ...and a degenerate zoom does not fall off the bottom.
        assert_eq!(level_for_zoom(0.0, gw), 0);
        assert_eq!(level_for_zoom(-4.0, gw), 0);
    }

    /// Protects: Ruling FG's F2 -- the pyramid's depth counted in ground units.
    /// Literals for the findings' maps (`z_base` 4, margin 1, floor 15 m): a
    /// 40 075 km world on 2 048 cells reaches level 16, on 1 024 cells it would
    /// want 17 and stops at the ceiling 16; a 5 000 km / 1 024 map 14; a
    /// 1 200 km / 512 region 13; the 800 km / 2 048 anchor and a 200 km /
    /// 1 024 map keep the base 10 (no map loses depth); the reference schedule
    /// (`None`) and a nonsense width stay at 10. And `level_for_zoom_to` honours
    /// a deeper map's ceiling where `level_for_zoom` stops at the base.
    #[test]
    fn the_depth_is_counted_in_ground_units() {
        let l = |w: f64, gw: f64| Some(w / gw);
        assert_eq!(max_level_for_map(l(40075.0, 2048.0)), 16);
        assert_eq!(max_level_for_map(l(40075.0, 1024.0)), 16);
        assert_eq!(max_level_for_map(l(5000.0, 1024.0)), 14);
        assert_eq!(max_level_for_map(l(1200.0, 512.0)), 13);
        assert_eq!(max_level_for_map(l(800.0, 2048.0)), 10);
        assert_eq!(max_level_for_map(l(200.0, 1024.0)), 10);
        assert_eq!(max_level_for_map(None), 10);
        assert_eq!(max_level_for_map(Some(f64::NAN)), 10);
        assert_eq!(max_level_for_map(Some(-3.0)), 10);
        assert_eq!((BASE_MAX_LEVEL, MAX_LEVEL, DETAIL_FLOOR_KM), (10, 16, 0.015));
        assert_eq!(level_for_zoom_to(1.0e6, 1024, 14), 14);
        assert_eq!(level_for_zoom_to(1.0e6, 1024, 99), MAX_LEVEL);
        assert_eq!(level_for_zoom_to(4.0, 512, 14), level_for_zoom(4.0, 512));
        // A tier keeps its distance from the map's own depth.
        assert_eq!(tier_max_for_map(9, 10), 9);
        assert_eq!(tier_max_for_map(9, 16), 15);
        assert_eq!(tier_max_for_map(10, 14), 14);
    }

    /// The zoom at which [`level_for_zoom`] hands `z` over to `z + 1`:
    /// `want = 2^(z + 0.5)`, where JS round-half-up takes the level up.
    fn handover_px(gw: usize, z: i32) -> f64 {
        TILE_PX as f64 * (2.0f64).powf(z as f64 + 0.5) / gw as f64
    }

    /// **LOD-D3's whole no-pop argument, as arithmetic.** At the zoom where
    /// the level switches, the outgoing level is fully drawn and the incoming
    /// level is fully its parent — and the incoming level's parent *is* the
    /// outgoing level. So the two frames either side of the switch draw the
    /// same picture.
    ///
    /// Checked at every real level on two grid widths, because `gw` is the
    /// only other term in the expression and a formula that held at one width
    /// and not the other would be a seam nobody would find until a world of
    /// that size was opened.
    ///
    /// Protects: at the exact zoom where `level_for_zoom` flips `z` to `z + 1` the
    /// morph is 1.0 for `z` and 0.0 for `z + 1` (and the level does not flip early),
    /// at every level on two grid widths -- the no-pop handover.
    #[test]
    fn the_morph_hands_over_exactly_at_the_level_boundary() {
        for gw in [512usize, 2048] {
            for z in 0..MAX_LEVEL {
                let px = handover_px(gw, z);
                // The switch really is here, not near here.
                // Ruling FG: checked up to the addressable ceiling, through
                // the per-map entry a deep map uses.
                assert_eq!(level_for_zoom_to(px, gw, MAX_LEVEL), z + 1, "gw {gw}, z {z}: the level does not flip at {px}");
                assert_eq!(
                    level_for_zoom_to(px * (1.0 - 1e-12), gw, MAX_LEVEL),
                    z,
                    "gw {gw}, z {z}: the level flips early"
                );
                // ...and the fade hands over across it with nothing left in
                // between. 0 and 1 EXACTLY: `smoothstep` is flat at both ends,
                // so an approximate boundary would still read as exact here --
                // which is why the two `level_for_zoom` assertions above come
                // first and pin where the boundary is.
                let out = morph_for_zoom(px, gw, z);
                let inc = morph_for_zoom(px, gw, z + 1);
                assert!((out - 1.0).abs() < 1e-9, "gw {gw}, z {z}: outgoing level at {out}, not fully drawn");
                assert!(inc.abs() < 1e-9, "gw {gw}, z {z}: incoming level at {inc}, not fully its parent");
            }
        }
    }

    /// Protects: EF-9.4's continuous level is the number the level switch
    /// rounds -- `level_for_zoom` equals `js_round(continuous_level)` (clamped to
    /// `0..=BASE_MAX_LEVEL`, and `level_for_zoom_to` to `0..=MAX_LEVEL`) over a dense sweep, so the boost the shader adds lands on
    /// the same boundary the shell switches at -- and its literal values:
    /// `512 · 2 / 256 = 4` gives level 2.0 exactly, below one tile per screen
    /// (`want < 1`) gives 0, and no world gives 0.
    #[test]
    fn the_continuous_level_is_what_the_level_switch_rounds() {
        for gw in [512usize, 2048] {
            for i in 0..4000 {
                let px = 0.05 * 1.003f64.powi(i);
                let lam = continuous_level(px, gw);
                let want = cartalith_jsmath::js_round(lam).clamp(0.0, f64::from(BASE_MAX_LEVEL)) as i32;
                assert_eq!(level_for_zoom(px, gw), want, "gw {gw}, px {px}");
                // Ruling FG: a deep map's entry rounds the same quantity.
                let deep = cartalith_jsmath::js_round(lam).clamp(0.0, f64::from(MAX_LEVEL)) as i32;
                assert_eq!(level_for_zoom_to(px, gw, MAX_LEVEL), deep, "gw {gw}, px {px}");
            }
        }
        assert_eq!(continuous_level(2.0, 512), 2.0);
        assert_eq!(continuous_level(0.1, 512), 0.0);
        assert_eq!(continuous_level(4.0, 1), 0.0);
    }

    /// The curve is `smoothstep`, not a ramp. Both agree at the ends and at
    /// the midpoint, so the quarter point is the only place a linear
    /// substitution shows — asserted as a literal (`0.25² · (3 − 0.5)`), not
    /// against a second call to the function under test.
    ///
    /// Protects: the morph is smoothstep (0.15625 at a quarter of the band, 0.5 at
    /// the midpoint), not a linear ramp.
    #[test]
    fn the_morph_curve_is_smoothstep_and_not_a_ramp() {
        let gw = 2048usize;
        let z = 4;
        // A quarter of the way up level 4's band: `log2(want) - z + 0.5 = 0.25`.
        let px = TILE_PX as f64 * (2.0f64).powf(z as f64 - 0.25) / gw as f64;
        let t = morph_for_zoom(px, gw, z);
        assert!((t - 0.15625).abs() < 1e-9, "quarter of the band reads {t}, not smoothstep's 0.15625");
        // The midpoint, where a ramp and a smoothstep agree, is 0.5 -- stated
        // so the test's own coverage is legible rather than implied.
        let mid = morph_for_zoom(TILE_PX as f64 * (2.0f64).powi(z) / gw as f64, gw, z);
        assert!((mid - 0.5).abs() < 1e-9, "the band midpoint reads {mid}, not 0.5");
    }

    /// Monotone in zoom, clamped at both ends, and safe on the inputs a shell
    /// can actually hand it: a world that has not generated yet, and a zoom of
    /// zero while a viewport is still sizing itself.
    ///
    /// Protects: the morph never decreases with zoom, stays in `[0, 1]`, hits 0.0 and
    /// 1.0 far outside the band, and returns 1.0 for a world with `gw < 2`.
    #[test]
    fn the_morph_is_monotone_clamped_and_degenerate_safe() {
        let gw = 1024usize;
        let z = 5;
        let mut prev = -1.0;
        for i in 0..400 {
            let px = 0.01 * (1.03f64).powi(i);
            let t = morph_for_zoom(px, gw, z);
            assert!((0.0..=1.0).contains(&t), "morph {t} outside [0,1] at {px}");
            assert!(t >= prev - 1e-12, "morph fell from {prev} to {t} at {px}");
            prev = t;
        }
        // Far below the level's own band: nothing of this tile, all parent.
        assert_eq!(morph_for_zoom(1e-6, gw, MAX_LEVEL), 0.0);
        // Far above it: the tile, whole.
        assert_eq!(morph_for_zoom(1e6, gw, 0), 1.0);
        // No world yet -- draw the tile rather than dissolve it.
        assert_eq!(morph_for_zoom(4.0, 0, 3), 1.0);
        assert_eq!(morph_for_zoom(4.0, 1, 3), 1.0);
    }

    /// Protects: the depth fix -- level `MAX_LEVEL` resolves more than 128 screen px
    /// per coarse cell (16 px/cell, the retired fixed-tile model's ceiling, times
    /// the old `ZOOM_MAX = 8`).
    #[test]
    fn the_deepest_level_out_resolves_the_old_fixed_tier_ceiling() {
        // The measured cap this change exists to lift: the old model's best
        // was a 1024 px tile over 64 coarse cells, i.e. 16 screen px per cell,
        // and `viewport_host.gd`'s old `ZOOM_MAX = 8` was set to match it.
        // State the new ceiling as a number rather than a claim.
        let (gw, gh) = (512usize, 512usize);
        let (w, _) = tile_size_px(gw, gh, MAX_LEVEL);
        let cells = tile_bounds(gw, gh, MAX_LEVEL, 0, 0).unwrap().w;
        let px_per_cell = w as f64 / cells;
        assert!(px_per_cell > 16.0 * 8.0, "only {px_per_cell} px per cell at the deepest level");
    }

    /// Protects: `z_base()` shifts the reference's `zBase = 2` by exactly
    /// `log2(REFERENCE_TILE_PX / TILE_PX)`, so a `TILE_PX` tile gets the same octave
    /// count as the reference's 1024 px tile over the same ground.
    #[test]
    fn z_base_matches_the_reference_schedule_at_equal_ground_resolution() {
        // A `TILE_PX` tile at level z resolves the same ground as a 1024 px
        // tile at level z - log2(1024/TILE_PX), so its octave count must be
        // the same: `z - z_base()` here == `z2 - 2` there.
        let shift = (REFERENCE_TILE_PX / TILE_PX).ilog2() as i32;
        assert_eq!(z_base(), AmplifyOpts::default().z_base + shift);
        for z_ref in 2..=8 {
            assert_eq!(z_ref + shift - z_base(), z_ref - AmplifyOpts::default().z_base);
        }
    }

    // -- synthesis --------------------------------------------------------

    /// One world's worth of the inputs a coloured tile needs, owned together
    /// so a `RenderCtx` can borrow them all.
    ///
    /// Since LOD-D2 a tile is `render_biome_tile_rgba`'s output, so every test
    /// below needs a temperature and a moisture field as well as a height one
    /// — the height alone could shade a tile and cannot colour it. They are
    /// synthesised here rather than captured: what these tests assert is this
    /// module's own contract (sizes, addressing, determinism, the storage
    /// round trip, detail against depth), and the *colour* is
    /// `tests/render_it/golden_parity_tile_biome.rs`'s job, against the real reference.
    ///
    /// The climate is a north-south temperature ramp crossed with an
    /// east-west moisture one, so a tile of any size spans several biomes —
    /// a single-biome fixture would make `land_color`'s material path
    /// constant and several assertions below vacuous.
    struct TestWorld {
        field: Vec<f32>,
        temp: Vec<f32>,
        rain: Vec<f32>,
        gw: usize,
        gh: usize,
        pre: render::GridPrecompute,
    }

    // Judgement: the fixture sea level. `synthetic_field` ramps 0.25 -> 0.75
    // west to east, so 0.42 floods roughly the western third (the tests below
    // rely on that: western tiles are flat water, eastern ones are land).
    const TEST_SEA: f64 = 0.42;

    impl TestWorld {
        /// Builds the fixture climate for `field` and the `GridPrecompute` every
        /// context borrows: a north-south temperature ramp (24 down to -14 degrees C) and
        /// an east-west moisture wave (0.28..0.88). Both are judgement values chosen so
        /// a tile spans several biomes; the `800.0` km map width is likewise a fixture
        /// judgement.
        fn new(field: Vec<f32>, gw: usize, gh: usize) -> Self {
            let mut temp = vec![0f32; gw * gh];
            let mut rain = vec![0f32; gw * gh];
            for y in 0..gh {
                for x in 0..gw {
                    let (u, v) = (x as f64 / gw as f64, y as f64 / gh as f64);
                    temp[y * gw + x] = (24.0 - 38.0 * v) as f32;
                    rain[y * gw + x] = (0.28 + 0.60 * (u * 3.0 + 0.7).sin().abs()) as f32;
                }
            }
            let a = Self::appearance();
            let pre = render::GridPrecompute::build(&field, &temp, &rain, Some(&field), gw, gh, TEST_SEA, false, &a, Some(800.0));
            TestWorld { field, temp, rain, gw, gh, pre }
        }

        /// The look `WorldGen` opens on, not `default()` — the tiles these
        /// tests measure should be the tiles the app draws.
        fn appearance() -> render::TerrainAppearance {
            render::TerrainAppearance::default().with_look(render::LOOK_VIBRANT)
        }

        /// [`Self::appearance`] with the relief it had before Ruling LC item 65 (2026-12-27), for the tests that measure one
        /// tile stage by how much it moves: the softer relief is a stage of its own that lowers what they measure.
        fn earlier_relief() -> render::TerrainAppearance {
            render::TerrainAppearance { zoom_detail_hold: 0.0, tile_meso_match: 0.0, exag: 3.4, ..Self::appearance() }
        }

        /// A `RenderCtx` over this world's own arrays and precompute. `55.0` / `5.0` are
        /// the north and south latitude bounds in degrees and `false` means not a
        /// global map (fixture judgement, not reference-derived).
        fn ctx(&self) -> RenderCtx<'_> {
            render::RenderCtx::from_precomputed(
                &self.field, &self.temp, &self.rain, Some(&self.field), self.gw, self.gh, TEST_SEA, false, 55.0, 5.0, Self::appearance(), &self.pre,
            )
            .expect("the precompute is for this grid")
        }

        /// [`Self::ctx`] with the forest canopy texture off (2026-10-24), for
        /// a test whose claim is about the HEIGHT octaves alone: Natural
        /// Vibrant's canopy draws its own sub-kilometre crowns at depth
        /// whether `add_zoom_detail` runs or not, so it dilutes an
        /// octaves-on/off ratio without saying anything about the octaves.
        fn ctx_without_canopy(&self) -> RenderCtx<'_> {
            let a = render::TerrainAppearance { canopy_texture: 0.0, ..Self::appearance() };
            render::RenderCtx::from_precomputed(&self.field, &self.temp, &self.rain, Some(&self.field), self.gw, self.gh, TEST_SEA, false, 55.0, 5.0, a, &self.pre)
                .expect("the precompute is for this grid")
        }

        /// No grid raster, so the local-contrast band is off — `TileFields`'
        /// own documented `None` case. Deliberate: rendering a full grid
        /// raster per test would dominate their runtime, and no assertion
        /// below is about local contrast.
        fn fields(&self, ctx: &RenderCtx) -> TileFields<'static> {
            TileFields::new(ctx, None)
        }
    }

    /// Rec.709 luma of one pixel, for the tests that measure *structure*
    /// rather than colour.
    fn luma(px: &[u8]) -> f64 {
        0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64
    }

    /// Protects: 3D-2's relief tile (`synthesize_tile_rgba_and_relief`,
    /// `3D_VIEWPORT_SCOPE.md` §3.1 and §3.6). Over a tile that straddles the
    /// fixture's coast: (1) its colour is the plain 2D tile byte for byte, so
    /// the 3D drape is the 2D picture; (2) every pixel the 2D water mask calls
    /// sea sits at exactly the sea level, and every other pixel carries the
    /// tile's own shading height -- read from an independent `tile_heights`
    /// call, not from the function under test; (3) the tile holds both sea and
    /// land, so neither half of (2) is vacuous; (4) two calls are identical.
    #[test]
    fn the_relief_tile_is_the_2d_tile_with_the_2d_shore() {
        let (gw, gh) = (128usize, 96usize);
        let w = TestWorld::new(synthetic_field(gw, gh), gw, gh);
        let c = w.ctx();
        let tf = w.fields(&c);
        // Level 2, column 1: x from about 32 to 64 cells, across the fixture's
        // west-third sea and its eastern land (`TEST_SEA`'s comment).
        let (z, col, row) = (2, 1, 1);
        let r = synthesize_tile_rgba_and_relief(&c, &tf, z, col, row, 7, None, None, None).expect("relief tile");
        let plain = synthesize_tile_rgba(&c, &tf, z, col, row, 7).expect("2D tile");
        assert_eq!((r.w, r.h), (plain.1, plain.2));
        assert_eq!(r.rgba, plain.0, "the relief tile's colour must be the 2D tile");
        assert_eq!(r.height.len(), r.w * r.h);
        let t = tile_heights(&c, &tf, z, col, row, 7, z_base(), 0, view3d_detail_scale(z)).expect("heights");
        let mask = synthesize_tile_water_mask(&c, &tf, z, col, row, 7).expect("mask");
        let pw = t.w + 2 * t.pad;
        let (mut sea, mut land) = (0usize, 0usize);
        for y in 0..r.h {
            for x in 0..r.w {
                let got = r.height[y * r.w + x];
                if mask[y * r.w + x] == 1 {
                    sea += 1;
                    assert_eq!(got, 0.42f32, "sea pixel ({x}, {y}) is not at the sea level");
                } else {
                    land += 1;
                    assert_eq!(got, t.tile[(y + t.pad) * pw + x + t.pad], "pixel ({x}, {y}) is not the tile's own height");
                }
            }
        }
        assert!(sea > 0 && land > 0, "the tile must hold both sea ({sea}) and land ({land}) or a half of this test is vacuous");
        let again = synthesize_tile_rgba_and_relief(&c, &tf, z, col, row, 7, None, None, None).expect("relief tile");
        assert_eq!(again.height, r.height);
        assert_eq!(again.rgba, r.rgba);
    }

    /// Protects: owner finding F20 as changed on 2026-12-27: the 3D relief tile's detail fades with depth to half, never to
    /// nothing. Literal pins on the curve (1 to level 4, 0.5 from level 7, never rising) and on the volcano furrows' (none
    /// left from level 7), and over a world whose map width is known (so the kilometre law is
    /// on) a level-7 tile built with the 3D scale is strictly smoother -- less summed neighbour step -- than the
    /// same tile at scale 1, while a level-2 tile is identical (the scale is 1 there). Mutating either end level or
    /// the multiplication in `tile_heights` turns it red. Measured on the earlier relief: the hold the look takes since
    /// 2026-12-27 (Ruling LC item 65) has already lowered this fixture's full tile, by most of what the fade takes; with it
    /// the faded tile is still the smoother one, which is asked too.
    #[test]
    fn the_3d_relief_tile_loses_its_zoom_detail_with_depth() {
        assert_eq!(view3d_detail_scale(0), 1.0);
        assert_eq!(view3d_detail_scale(4), 1.0);
        assert_eq!(view3d_detail_scale(7), 0.5);
        assert_eq!(view3d_detail_scale(12), 0.5);
        assert!((view3d_detail_scale(5) + view3d_detail_scale(6) - 1.5).abs() < 1e-12, "symmetric smoothstep about level 5.5");
        assert_eq!([1.0, 0.75, 0.5, 0.0].map(furrow_scale), [1.0, 0.5, 0.0, 0.0]);
        assert!((0..=12).all(|z| view3d_detail_scale(z + 1) <= view3d_detail_scale(z)), "never rises with depth");
        let (gw, gh) = (128usize, 96usize);
        let w = TestWorld::new(synthetic_field(gw, gh), gw, gh);
        let a = TestWorld::appearance();
        let pre = render::GridPrecompute::build(&w.field, &w.temp, &w.rain, Some(&w.field), gw, gh, TEST_SEA, false, &a, Some(1200.0));
        let ctx = |a: render::TerrainAppearance| {
            render::RenderCtx::from_precomputed(&w.field, &w.temp, &w.rain, Some(&w.field), gw, gh, TEST_SEA, false, 55.0, 5.0, a, &pre).expect("ctx")
        };
        let c = ctx(TestWorld::earlier_relief());
        let tf = TileFields::new(&c, None);
        let roughness = |t: &TileHeights| -> f64 {
            let pw = t.w + 2 * t.pad;
            let mut sum = 0.0;
            for y in 0..t.h {
                for x in 0..t.w - 1 {
                    sum += (t.tile[(y + t.pad) * pw + x + t.pad + 1] - t.tile[(y + t.pad) * pw + x + t.pad]).abs() as f64;
                }
            }
            sum
        };
        let (z, col, row) = (7, 80, 50);
        let full = tile_heights(&c, &tf, z, col, row, 7, z_base(), 0, 1.0).expect("full");
        let fade = tile_heights(&c, &tf, z, col, row, 7, z_base(), 0, view3d_detail_scale(z)).expect("faded");
        assert!(roughness(&full) > 0.0 && roughness(&fade) < roughness(&full) * 0.8, "level 7 must be smoother: {} vs {}", roughness(&fade), roughness(&full));
        let (now, shipped) = (ctx(TestWorld::appearance()), |c: &RenderCtx, k| roughness(&tile_heights(c, &TileFields::new(c, None), z, col, row, 7, z_base(), 0, k).expect("shipped")));
        assert!(shipped(&now, view3d_detail_scale(z)) < shipped(&now, 1.0) && shipped(&now, 1.0) < roughness(&full), "the shipped look: held, and faded on top of it");
        let shallow_a = tile_heights(&c, &tf, 2, 1, 1, 7, z_base(), 0, 1.0).expect("z2");
        let shallow_b = tile_heights(&c, &tf, 2, 1, 1, 7, z_base(), 0, view3d_detail_scale(2)).expect("z2");
        assert_eq!(shallow_a.tile, shallow_b.tile, "level 2 is untouched");
    }

    /// Protects: the deep 3D tile's bumps are the 2D tile's own at half the height, on steep ground too -- so they are as round
    /// as the 2D look makes them (`zoom_detail_hold`) and none is cut flat that 2D does not cut. Read as heights: tile at
    /// scale 0.5 minus tile at 0 is half of tile at 1 minus tile at 0, for every pixel of a level-7 land tile, in the shipped
    /// look and in the earlier one (no hold, the ground that asks for many limits). The premise asks that the fixture's bumps
    /// are cut by the limit in the earlier look, or a fade of the strength alone would pass too.
    /// MUTATION: without `km.cap *= detail_scale` it turns red.
    #[test]
    fn a_deep_3d_tile_carries_the_2d_bumps_at_half_height() {
        let (gw, gh) = (128usize, 96usize);
        // Four times the fixture's slopes about the sea level, so the ground asks for more than the limit.
        let steep: Vec<f32> = synthetic_field(gw, gh).iter().map(|h| 0.42 + (h - 0.42) * 4.0).collect();
        let w = TestWorld::new(steep, gw, gh);
        for a in [TestWorld::appearance(), TestWorld::earlier_relief()] {
            let held = a.zoom_detail_hold > 0.0;
            let pre = render::GridPrecompute::build(&w.field, &w.temp, &w.rain, Some(&w.field), gw, gh, TEST_SEA, false, &a, Some(1200.0));
            let c = render::RenderCtx::from_precomputed(&w.field, &w.temp, &w.rain, Some(&w.field), gw, gh, TEST_SEA, false, 55.0, 5.0, a, &pre).expect("ctx");
            let tf = TileFields::new(&c, None);
            let at = |k: f64| tile_heights(&c, &tf, 7, 80, 50, 7, z_base(), 0, k).expect("tile").tile;
            let (none, half, full) = (at(0.0), at(0.5), at(1.0));
            let mut most = 0.0f32;
            for i in 0..full.len() {
                let (h, f) = (half[i] - none[i], full[i] - none[i]);
                assert!((h - 0.5 * f).abs() < 1e-6, "pixel {i}: {h} is not half of {f}");
                most = most.max(f.abs());
            }
            let cap = 0.058f32; // a tenth of the land range above the 0.42 sea (`render::zoom_detail_km_law`)
            assert!(most > (if held { 0.2 } else { 0.6 }) * cap, "premise: bumps near the limit: {most} of {cap}");
        }
    }

    /// Protects: Ruling CO item 3's wiring -- `tile_heights` runs the volcano
    /// furrows (`render::add_tile_furrows`). A deep tile over a cone's flank
    /// differs with the world's edifice frame attached, and is byte-identical
    /// to the frame-less tile when the look's `edifice_furrows` is 0.
    #[test]
    fn tile_heights_draws_the_volcano_furrows() {
        let (gw, gh) = (128usize, 128usize);
        let mut field = vec![0.5f32; gw * gh];
        let mut volc = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let d = (x as f64 - 64.0).hypot(y as f64 - 64.0);
                if d <= 40.0 {
                    field[y * gw + x] = (0.5 + 0.3 * (1.0 - d / 40.0)) as f32;
                    volc[y * gw + x] = (1.0 - d / 40.0) as f32;
                }
            }
        }
        let frame = cartalith_terrain::edifice_pits::EdificeFrame::from_volcanic_field(&volc, gw, gh, false);
        let w = TestWorld::new(field, gw, gh);
        // Level 5: 32 x 32 tiles, about 4 cells each; (22, 16) covers the
        // cone's east flank at t ~ 0.6.
        let (z, col, row) = (5, 22, 16);
        let plain = {
            let c = w.ctx();
            synthesize_tile_rgba(&c, &w.fields(&c), z, col, row, 7).expect("tile")
        };
        let with = {
            let c = w.ctx().with_edifice_frame(&frame, 4000.0);
            synthesize_tile_rgba(&c, &w.fields(&c), z, col, row, 7).expect("tile")
        };
        assert_ne!(with.0, plain.0, "the furrows did not reach the tile");
        let zero = {
            let mut a = TestWorld::appearance();
            a.edifice_furrows = 0.0;
            let c = render::RenderCtx::from_precomputed(&w.field, &w.temp, &w.rain, Some(&w.field), w.gw, w.gh, TEST_SEA, false, 55.0, 5.0, a, &w.pre).expect("ctx").with_edifice_frame(&frame, 4000.0);
            synthesize_tile_rgba(&c, &w.fields(&c), z, col, row, 7).expect("tile")
        };
        let plain0 = {
            let mut a = TestWorld::appearance();
            a.edifice_furrows = 0.0;
            let c = render::RenderCtx::from_precomputed(&w.field, &w.temp, &w.rain, Some(&w.field), w.gw, w.gh, TEST_SEA, false, 55.0, 5.0, a, &w.pre).expect("ctx");
            synthesize_tile_rgba(&c, &w.fields(&c), z, col, row, 7).expect("tile")
        };
        assert_eq!(zero.0, plain0.0, "strength 0 must be the frame-less tile");
        // F20 (2026-11-21): the 3D relief tile's scale takes the furrows out -- 0.5, its least, is the frame-less height,
        // scale 1 the furrowed one, and they differ (positive control).
        let c_f = w.ctx().with_edifice_frame(&frame, 4000.0);
        let c_p = w.ctx();
        let hs = |c: &RenderCtx, s: f64| tile_heights(c, &w.fields(c), z, col, row, 7, z_base(), 0, s).expect("heights").tile;
        assert_ne!(hs(&c_f, 1.0), hs(&c_f, 0.0), "scale 1 must carry the furrows");
        assert_eq!(hs(&c_f, 0.5), hs(&c_p, 0.5), "the deep 3D tile must carry none");
    }

    /// Protects: a context whose field is shorter than `gw * gh` yields `None`, not
    /// a panic from `refine_tile`'s precondition crossing the gdext boundary.
    #[test]
    fn synthesize_tile_rgba_none_for_a_too_short_field() {
        // Guards `refine_tile`'s own panic precondition rather than letting it
        // panic across what would be the gdext boundary. Built by pointing a
        // valid context at a short field, which is the shape the real failure
        // takes: `WorldGen` hands `synthesize_tile_rgba` whatever its live
        // `WorldSource` carries, and a truncated one must not be indexed.
        let w = TestWorld::new(synthetic_field(64, 64), 64, 64);
        let short = vec![0.5f32; 10];
        let ctx = render::RenderCtx::from_precomputed(&short, &w.temp, &w.rain, None, 64, 64, TEST_SEA, false, 55.0, 5.0, TestWorld::appearance(), &w.pre).unwrap();
        let tf = w.fields(&w.ctx());
        assert_eq!(synthesize_tile_rgba(&ctx, &tf, 0, 0, 0, 1234), None);
    }

    /// Protects: a `(z, col, row)` outside the level's grid yields `None`.
    #[test]
    fn synthesize_tile_rgba_none_for_an_out_of_range_tile() {
        let w = TestWorld::new(synthetic_field(128, 128), 128, 128);
        let (ctx, tf) = (w.ctx(), w.fields(&w.ctx()));
        assert_eq!(synthesize_tile_rgba(&ctx, &tf, 2, 10, 10, 1234), None);
    }

    /// Protects: a `TileFields` built for a different grid is turned into `None`
    /// (the colouriser's empty `Vec`), so a mis-sized buffer never reaches
    /// `Image::create_from_data`.
    #[test]
    fn a_tile_fields_built_for_another_grid_is_refused_rather_than_indexed() {
        // `render_biome_tile_rgba` returns an empty `Vec` for a mismatched
        // `TileFields`; this module turns that into `None` rather than letting
        // a mis-sized buffer reach `Image::create_from_data`. Reached from the
        // LOD bridge on every zoom notch, so it is the gdext-boundary rule.
        let w = TestWorld::new(synthetic_field(128, 128), 128, 128);
        let other = TestWorld::new(synthetic_field(64, 64), 64, 64);
        let other_ctx = other.ctx();
        assert_eq!(synthesize_tile_rgba(&w.ctx(), &other.fields(&other_ctx), 1, 0, 0, 1234), None);
    }

    /// Protects: a tile's size equals `tile_size_px`, square for a square map, its
    /// buffer is `w * h * 4` bytes, and every alpha is `255` (the premise of the
    /// 3-byte stored form).
    #[test]
    fn synthesize_tile_rgba_produces_the_right_number_of_opaque_pixels() {
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        let (rgba, w, h) = synthesize_tile_rgba(&ctx, &tw.fields(&ctx), 2, 0, 0, 1234).unwrap();
        assert_eq!((w, h), tile_size_px(256, 256, 2));
        assert_eq!((w, h), (TILE_PX, TILE_PX), "a square map gives a square tile");
        assert_eq!(rgba.len(), w * h * 4);
        assert!(rgba.chunks(4).all(|p| p[3] == 255), "every pixel must be opaque");
    }

    /// A tile drawn with rivers carries the river IN its pixels and its
    /// coverage in its alpha (`lod_tile.gdshader` draws river pixels from the
    /// tile alone): alpha below 255 exactly where a stroke reached, 255 on
    /// every other pixel, and the same tile without rivers is all 255.
    ///
    /// Protects: a river stroke lands in the tile's alpha (below 255 only where it
    /// reached, a band and not the whole tile), its centreline is the river's colour,
    /// and every unreached pixel equals the river-less tile byte for byte.
    #[test]
    fn a_river_tile_carries_its_coverage_in_the_alpha() {
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        // One wide stroke straight across tile (2, 1, 1)'s ground.
        let bounds = tile_bounds(256, 256, 2, 1, 1).unwrap();
        let y = (bounds.y + bounds.h * 0.5 + 0.5) as f32;
        let (x0, x1) = (bounds.x as f32 - 4.0, (bounds.x + bounds.w) as f32 + 4.0);
        let n = 200usize;
        let pts: Vec<(f32, f32)> = (0..n).map(|i| (x0 + (x1 - x0) * i as f32 / (n - 1) as f32, y)).collect();
        let g = crate::river_stroke::RiverGeometry {
            runs: vec![crate::river_stroke::DrawnRun {
                pts,
                widths: vec![3.0; n],
                colors: vec![[0.1, 0.2, 0.6, 1.0]; n],
                orders: vec![4; n],
                discharge: vec![f32::NAN; n],
                pieces: vec![(0, n)],
                reach: Vec::new(),
                ranks: Vec::new(),
                own_order: 4,
                turbidity: Vec::new(),
                detail: Vec::new(),
            }],
        };
        let tf = tw.fields(&ctx);
        let (with, w, h) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 1, 1, 1234, Some(&g), None, None).unwrap();
        let (without, _, _) = synthesize_tile_rgba(&ctx, &tf, 2, 1, 1, 1234).unwrap();
        assert!(without.chunks(4).all(|p| p[3] == 255), "no rivers: opaque everywhere");
        let covered = with.chunks(4).filter(|p| p[3] < 255).count();
        assert!(covered > w, "the stroke crosses the tile: {covered} covered pixels of {}", w * h);
        assert!(covered < w * h / 4, "and covers a band, not the tile: {covered}");
        // Centre row: fully covered (alpha 0) and the river's colour.
        let c = &with[((h / 2) * w + w / 2) * 4..][..4];
        assert_eq!(c[3], 0, "full coverage on the centreline: {c:?}");
        assert!(c[2] > c[0] + 40, "the centreline pixel is the river's blue: {c:?}");
        // Pixels no stroke reached are the river-less tile byte for byte.
        for (p, q) in with.chunks(4).zip(without.chunks(4)) {
            if p[3] == 255 {
                assert_eq!(p, q);
            }
        }
    }

    /// Water above rivers on the tiles (river mouths, 2026-09-27): a stroke
    /// lying on open water leaves the tile exactly the river-less tile, alpha
    /// included. The RGB was always the water's; the alpha is what this pins
    /// -- marked as river, a water pixel under a mouth's overshoot drew from
    /// this tile alone mid-morph while the water beside it blended with the
    /// parent, a river-shaped seam in the water.
    ///
    /// Protects: `render_biome_tile_rgba_rivers`' land-only alpha pass.
    #[test]
    fn a_stroke_on_open_water_leaves_the_tile_untouched() {
        // Every sample below sea level: the whole tile is ocean.
        let tw = TestWorld::new(vec![0.2f32; 256 * 256], 256, 256);
        let ctx = tw.ctx();
        let bounds = tile_bounds(256, 256, 2, 1, 1).unwrap();
        let y = (bounds.y + bounds.h * 0.5 + 0.5) as f32;
        let (x0, x1) = (bounds.x as f32 - 4.0, (bounds.x + bounds.w) as f32 + 4.0);
        let n = 200usize;
        let pts: Vec<(f32, f32)> = (0..n).map(|i| (x0 + (x1 - x0) * i as f32 / (n - 1) as f32, y)).collect();
        let g = crate::river_stroke::RiverGeometry {
            runs: vec![crate::river_stroke::DrawnRun {
                pts,
                widths: vec![3.0; n],
                colors: vec![[0.1, 0.2, 0.6, 1.0]; n],
                orders: vec![4; n],
                discharge: vec![f32::NAN; n],
                pieces: vec![(0, n)],
                reach: Vec::new(),
                ranks: Vec::new(),
                own_order: 4,
                turbidity: Vec::new(),
                detail: Vec::new(),
            }],
        };
        let tf = tw.fields(&ctx);
        let (with, _, _) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 1, 1, 1234, Some(&g), None, None).unwrap();
        let (without, _, _) = synthesize_tile_rgba(&ctx, &tf, 2, 1, 1, 1234).unwrap();
        assert_eq!(with, without, "a river on open water changes no byte of the tile");
    }

    /// Protects: **RIM-7 on the deep-zoom tiles** -- a tile handed the network
    /// and its delta fans (`SnapshotInputs::river_fans`, what
    /// `WorldGen::lod_snapshot_inputs` passes) strokes the fans: more river
    /// pixels than the network's own tile, a branch's own ground on land
    /// covered, and every pixel that changed is a river pixel (alpha below
    /// 255) inside the fans' own box -- no tile-wide change, no fan on the
    /// water (the land-only river pass hides the tips). Before RIM-7 the
    /// tiles drew the network alone and a delta vanished past the switch
    /// (measured 0 px ON-vs-OFF at z3); a tile path that drops the fans fails
    /// the count. An empty fan geometry draws the network's tile byte for
    /// byte, and fans with no network draw nothing.
    #[test]
    fn a_tile_strokes_the_delta_fans_of_a_river_mouth() {
        // Land west of x = 160, sea east of it; one order-4 river due east
        // along y = 150.5 into the sea, three cells wide, large discharge.
        let (gw, gh) = (256usize, 256usize);
        let mut field = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                field[y * gw + x] = if x < 160 { 0.5 + 0.0005 * (160 - x) as f32 } else { 0.3 };
            }
        }
        let tw = TestWorld::new(field.clone(), gw, gh);
        let ctx = tw.ctx();
        let n = 126usize;
        let pts: Vec<(f32, f32)> = (0..n).map(|i| (40.5 + i as f32, 150.5)).collect();
        let g = crate::river_stroke::RiverGeometry {
            runs: vec![crate::river_stroke::DrawnRun {
                pts,
                widths: vec![3.0; n],
                colors: vec![[0.1, 0.2, 0.6, 1.0]; n],
                orders: vec![4; n],
                discharge: vec![5000.0; n],
                pieces: vec![(0, n)],
                reach: vec![(None, Some(crate::river_stroke::ShoreReach::default()))],
                ranks: Vec::new(),
                own_order: 4,
                turbidity: Vec::new(),
                detail: Vec::new(),
            }],
        };
        let wet = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && (field[y as usize * gw + x as usize] as f64) < TEST_SEA;
        let (fans, st) = crate::river_delta::delta_fans(&g, gw, gh, 1.0, crate::river_stroke::start_share(40_075.0), &wet);
        assert!(st.branches >= 1, "positive control: the mouth fans: {st:?}");
        let tf = tw.fields(&ctx);
        // Tile (2, 2, 2) spans cells 127.5..191.25 on both axes: the apex
        // (x 135.5), the fan and the shore.
        let (net, w, h) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 2, 2, 1234, Some(&g), None, None).unwrap();
        let (with, _, _) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 2, 2, 1234, Some(&g), Some(&fans), None).unwrap();
        let (none, _, _) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 2, 2, 1234, Some(&g), Some(&crate::river_stroke::RiverGeometry { runs: Vec::new() }), None).unwrap();
        assert_eq!(none, net, "an empty fan geometry: the network's own tile, byte for byte");
        // Fans with no network to sit on are never drawn (no network).
        let (bare, _, _) = synthesize_tile_rgba_rivers(&ctx, &tf, 2, 2, 2, 1234, None, Some(&fans), None).unwrap();
        let (plain, _, _) = synthesize_tile_rgba(&ctx, &tf, 2, 2, 2, 1234).unwrap();
        assert_eq!(bare, plain, "fans without the network draw nothing");
        let covered = |t: &[u8]| t.chunks(4).filter(|p| p[3] < 255).count();
        let (cn, cw) = (covered(&net), covered(&with));
        assert!(cw > cn + w, "the fans add river pixels: {cn} -> {cw} of {}", w * h);
        // Where a pixel sits in cells (`RasterMap::tile`: pixel x is sample x = bx + x * cx, river space + 0.5).
        let b = tile_bounds(gw, gh, 2, 2, 2).unwrap();
        let (cx, cy) = (b.w / (w - 1) as f64, b.h / (h - 1) as f64);
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for p in fans.runs.iter().flat_map(|r| r.pts.iter()) {
            lo = (lo.0.min(p.0), lo.1.min(p.1));
            hi = (hi.0.max(p.0), hi.1.max(p.1));
        }
        let mut changed = 0usize;
        for (i, (p, q)) in with.chunks(4).zip(net.chunks(4)).enumerate() {
            if p == q {
                continue;
            }
            changed += 1;
            let (gx, gy) = ((b.x + (i % w) as f64 * cx) as f32 + 0.5, (b.y + (i / w) as f64 * cy) as f32 + 0.5);
            // A river pixel, or an opaque one moved by at most 2 levels a channel: the
            // shading beside a fan's antialiased edge (measured 2026-11-11 on the
            // redesigned fan: one level, 0.7 cells off its centreline).
            let small = p.iter().zip(q.iter()).all(|(a, b)| a.abs_diff(*b) <= 2);
            assert!(p[3] < 255 || small, "a changed pixel is a river pixel, at cell ({gx}, {gy}): with {p:?}, without {q:?}");
            assert!(gx >= lo.0 - 2.0 && gx <= hi.0 + 2.0 && gy >= lo.1 - 2.0 && gy <= hi.1 + 2.0, "a change outside the fans' box at cell ({gx}, {gy})");
            assert!(gx < 161.0, "no fan pixel on the sea, at cell ({gx}, {gy})");
        }
        assert!(changed > w, "the fan changed only {changed} pixels");
        // The outer branch's own ground halfway out, on land: river in the fan tile, terrain in the network's.
        let r = fans.runs.iter().max_by(|p, q| p.pts.last().unwrap().1.partial_cmp(&q.pts.last().unwrap().1).unwrap()).unwrap();
        let mid = r.pts[r.pts.len() / 3];
        assert!(mid.0 < 159.0 && (mid.1 - 150.5).abs() > 3.0, "precondition: off the trunk, on land: {mid:?}");
        let (px, py) = (((mid.0 - 0.5) as f64 - b.x) / cx, ((mid.1 - 0.5) as f64 - b.y) / cy);
        let k = (py.round() as usize * w + px.round() as usize) * 4;
        assert!(with[k + 3] < 128 && net[k + 3] == 255, "the branch at {mid:?}: alpha {} with the fans, {} without", with[k + 3], net[k + 3]);
    }

    /// Protects: a 2:1 map gives 2:1 tiles (`tile_dims` keeps the aspect), the reason
    /// `lod_tile.gdshader` reads the texel size off the real texture.
    #[test]
    fn a_non_square_map_gives_an_aspect_matched_tile() {
        // `tile_dims` keeps the tile's aspect, so a 2:1 map gives 2:1 tiles --
        // which is why `lod_tile.gdshader`'s half-texel UV pull-in reads the
        // texel size off the real texture rather than assuming square.
        let tw = TestWorld::new(synthetic_field(257, 129), 257, 129);
        let ctx = tw.ctx();
        let (rgba, w, h) = synthesize_tile_rgba(&ctx, &tw.fields(&ctx), 2, 1, 1, 1234).unwrap();
        assert_eq!((w, h), (TILE_PX, TILE_PX / 2));
        assert_eq!(rgba.len(), w * h * 4);
    }

    /// Protects: against a silently constant tile -- more than 16 distinct colours,
    /// some pixel with `r != b` (a tile is colour, not the retired grey shade-ratio
    /// mask), and every alpha `255`.
    #[test]
    fn synthesize_tile_rgba_is_not_a_flat_picture() {
        // A silently-constant tile passes every structural check above, so say
        // it explicitly -- the same reasoning `tile_render.rs`'s own
        // `render_is_not_flat` states, and the same bar LOD-D1's capture
        // script refuses a fixture under (*"fewer than 16 distinct colours"*).
        //
        // Two claims, not one, because a shade ratio could satisfy the first
        // and never the second: the tile VARIES, and it is in COLOUR. Before
        // LOD-D2 every pixel here was grey by construction (one byte written
        // into R, G and B), so `r != b` somewhere is the assertion that goes
        // red if this module ever regresses to a mask.
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        // The eastern half: `synthetic_field` ramps west-to-east from 0.25, so
        // the western tiles are entirely below sea level and correctly come
        // back as flat water. Asserting variety there would pin the wrong
        // thing.
        let (rgba, _, _) = synthesize_tile_rgba(&ctx, &tw.fields(&ctx), 2, 3, 2, 1234).unwrap();
        let distinct: std::collections::HashSet<[u8; 3]> = rgba.chunks(4).map(|p| [p[0], p[1], p[2]]).collect();
        assert!(distinct.len() > 16, "only {} distinct colours", distinct.len());
        assert!(rgba.chunks(4).any(|p| p[0] != p[2]), "every pixel is grey -- this is a mask, not a picture");
        assert!(rgba.chunks(4).all(|p| p[3] == 255), "every pixel must be opaque");
    }

    /// **The LOD-tile "sawtooth"** (`OUTSTANDING_WORK.md`): two neighbouring
    /// tiles share their edge sample, so they must COLOUR it the same. Before
    /// the halo they did not — the meso normal, the macro normal and the crest
    /// all clamped at the tile edge, each from its own side — and the
    /// difference was a line down every tile boundary on screen.
    ///
    /// Measured against the unpadded render of the very same heights, so the
    /// test also shows the defect it guards against is real on this fixture
    /// (a halo that silently did nothing would pass an absolute bar alone).
    ///
    /// Protects: the halo -- the shared edge sample of two neighbouring tiles is
    /// coloured within a quarter of the clamped-edge seam, and that seam is itself
    /// shown to exceed 1 level on this fixture so the comparison is not vacuous.
    #[test]
    fn neighbouring_tiles_colour_their_shared_edge_sample_alike() {
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let (z, row) = (4, 7);
        let zb = z_base();
        let edge_delta = |col_l: i32| -> (f64, f64) {
            let (l, w, h) = synthesize_tile_rgba(&ctx, &tf, z, col_l, row, 1234).unwrap();
            let (r, _, _) = synthesize_tile_rgba(&ctx, &tf, z, col_l + 1, row, 1234).unwrap();
            let opts = AmplifyOpts { seed: 1234, sea: ctx.sea_level, z_base: zb, ..AmplifyOpts::default() };
            let plain = |c: i32| {
                let t = pyramid_tile(ctx.field, 256, 256, ChunkId::new(z as u32, c as u32, row as u32), TILE_PX, &opts);
                let b = tile_bounds(256, 256, z, c, row).unwrap();
                render::render_biome_tile_rgba(&ctx, &t.data, w, h, TileBounds { x: b.x, y: b.y, w: b.w, h: b.h }, &tf)
            };
            let (pl, pr) = (plain(col_l), plain(col_l + 1));
            let seam = |a: &[u8], b: &[u8]| -> f64 {
                let mut acc = 0.0;
                for y in 0..h {
                    let (o, p) = ((y * w + w - 1) * 4, y * w * 4);
                    acc += (0..3).map(|k| (a[o + k] as f64 - b[p + k] as f64).abs()).fold(0.0, f64::max);
                }
                acc / h as f64
            };
            (seam(&l, &r), seam(&pl, &pr))
        };
        // Land with relief, east of the synthetic field's coast.
        let (halo, clamped) = edge_delta(11);
        eprintln!("shared-edge colour delta, mean of per-row max channel: halo {halo:.4}, clamped {clamped:.4} levels");
        assert!(clamped > 1.0, "the fixture must show the clamped seam to be a test of anything: {clamped:.3}");
        assert!(halo < 0.25 * clamped, "halo seam {halo:.3} vs clamped {clamped:.3} levels");
    }

    /// **EF-9.4, in colour.** A level-`z+1` tile conformed to its coarser west
    /// neighbour meets that neighbour's drawn edge far more closely than the
    /// plain tile does, measured on the colour the screen shows at the
    /// coincident texels (child row `2k` against coarse row `k`: the child's
    /// left edge spans the top half of the coarse tile's right edge).
    ///
    /// Protects: the conform step reaching the drawn pixels -- the mask
    /// resolved to rects (`neighbour_rects`), the pull applied to the padded
    /// shading tile, the colouriser recomputed from it, and the colour half
    /// (`conform_colour_in_place` against the plain parent tile). The edge
    /// must equal the SAME-level seam to the coarse tile exactly, so a colour
    /// half that read the wrong parent, the wrong axis or never reached weight
    /// 1 fails; the `plain > 1` bar shows the two levels really disagree here,
    /// so the comparison is not vacuous. Also
    /// asserts `conform == 0` is the plain tile byte for byte (identity by
    /// control flow) and that pixels well inside the tile, past the band and
    /// the shading halo, are untouched.
    #[test]
    fn a_conformed_tile_meets_its_coarser_neighbour_in_colour() {
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        // The reference zoom schedule (`zoom_detail_km = 0`), on which the
        // numbers below were measured: there level 5 carries one octave more
        // than level 4, which is the mixed-level step conforming exists to
        // close. Under Ruling CI's kilometre law (the shipped look, 2026-10-17)
        // neither level carries an octave on this 256-cell fixture (both sit
        // above the law's one-octave margin), the two tiles' heights agree at
        // the shared edge before any conform, and the plain seam measured
        // 3.09 levels against 4.63 here -- so this test pins the conform
        // wiring on the schedule where it has something to do.
        let a = render::TerrainAppearance { zoom_detail_km: 0.0, ..TestWorld::appearance() };
        let ctx = render::RenderCtx::from_precomputed(&tw.field, &tw.temp, &tw.rain, Some(&tw.field), tw.gw, tw.gh, TEST_SEA, false, 55.0, 5.0, a, &tw.pre)
            .expect("the precompute is for this grid");
        let tf = tw.fields(&ctx);
        let (zc, cc, rc) = (4, 11, 7);
        let (zf, cf, rf) = (zc + 1, 2 * (cc + 1), 2 * rc); // NW child of (12, 7): W and SW lie in (11, 7)
        let mask = (1u8 << 3) | (1u8 << 5);
        let (coarse, w, h) = synthesize_tile_rgba(&ctx, &tf, zc, cc, rc, 1234).unwrap();
        let (plain, fw, fh) = synthesize_tile_rgba(&ctx, &tf, zf, cf, rf, 1234).unwrap();
        let (conf, _, _) = synthesize_tile_rgba_rivers_conformed(&ctx, &tf, zf, cf, rf, 1234, None, None, None, mask).unwrap();
        let (zero, _, _) = synthesize_tile_rgba_rivers_conformed(&ctx, &tf, zf, cf, rf, 1234, None, None, None, 0).unwrap();
        assert_eq!(zero, plain, "conform 0 is the plain tile");
        assert_eq!((fw, fh), (w, h));
        let seam = |fine: &[u8]| -> f64 {
            let mut acc = 0.0;
            let mut n = 0usize;
            for k in 0..h.div_ceil(2) {
                let (o, p) = ((k * w + w - 1) * 4, (2 * k * fw) * 4);
                acc += (0..3).map(|c| (coarse[o + c] as f64 - fine[p + c] as f64).abs()).fold(0.0, f64::max);
                n += 1;
            }
            acc / n as f64
        };
        let (s_conf, s_plain) = (seam(&conf), seam(&plain));
        // The natural step: the same measure between the coarse tile's last
        // two columns, and between the fine tile's first two.
        let nat = |t: &[u8], tw: usize, th: usize, a: usize, b: usize| -> f64 {
            (0..th).map(|y| (0..3).map(|c| (t[(y * tw + a) * 4 + c] as f64 - t[(y * tw + b) * 4 + c] as f64).abs()).fold(0.0, f64::max)).sum::<f64>() / th as f64
        };
        // The independent reference the colour half aims at: the SAME-level
        // seam between the coarse tile and the plain level-4 tile east of it,
        // (12, 7) -- the conformed child's quadtree parent -- over the same
        // rows. Child row `2k` sits exactly on that parent's row `k`, so with
        // the edge weight at 1 the conformed child's edge texel IS the parent's
        // edge texel and the two seams must be equal, not merely close.
        let (east, _, _) = synthesize_tile_rgba(&ctx, &tf, zc, cc + 1, rc, 1234).unwrap();
        let same_level = {
            let mut acc = 0.0;
            for k in 0..h.div_ceil(2) {
                let (o, p) = ((k * w + w - 1) * 4, (k * w) * 4);
                acc += (0..3).map(|c| (coarse[o + c] as f64 - east[p + c] as f64).abs()).fold(0.0, f64::max);
            }
            acc / h.div_ceil(2) as f64
        };
        eprintln!("natural steps: coarse {:.4}, fine plain {:.4}, fine conformed {:.4}", nat(&coarse, w, h, w - 2, w - 1), nat(&plain, fw, fh, 0, 1), nat(&conf, fw, fh, 0, 1));
        eprintln!("mixed-level edge colour delta, mean of per-texel max channel: conformed {s_conf:.4}, plain {s_plain:.4}, same-level {same_level:.4} levels");
        // History (2026-10-17): with the HEIGHT half alone this measured
        // conformed 3.21 vs plain 4.63 levels -- a third of the jump, because
        // the two levels shade at different texel spacings. The colour half
        // (2026-10-18, `conform_colour_in_place`) makes the conformed edge the
        // same-level edge exactly; `s_plain > 1` keeps the fixture honest (the
        // two levels really disagree here, so equality is not vacuous). The
        // on-screen bar is I4's seam ratio (`_lodsweep_probe.gd --ef9 on`).
        assert!(s_plain > 1.0, "the fixture must show a mixed-level seam to be a test of anything: {s_plain:.3}");
        assert_eq!(s_conf, same_level, "the conformed edge is the same-level edge (plain {s_plain:.3})");
        assert!(s_conf < 0.5 * s_plain, "conformed seam {s_conf:.3} vs plain {s_plain:.3} levels");
        // Far from the W/SW edge -- the east half, beyond the 16-texel band plus
        // any shading halo -- the conformed tile is the plain one.
        for y in 0..fh {
            for x in fw / 2..fw {
                let i = (y * fw + x) * 4;
                assert_eq!(&conf[i..i + 4], &plain[i..i + 4], "pixel ({x},{y}) moved far from the conformed edge");
            }
        }
    }

    /// Protects: on wholly underwater ground (`amplify_region`'s taper is zero) a tile
    /// with the zoom octaves and one with `z_base == z` are byte-identical.
    #[test]
    fn where_the_amplifier_adds_nothing_the_octaves_change_nothing() {
        // The property the compositor rested on when a tile was a ratio was
        // "a detail-free tile encodes exactly the identity byte". There is no
        // identity colour to compare against now, so the same claim is made
        // the way it survives the change: deep water is where
        // `amplify_region`'s `taper` is zero and `add_zoom_detail` skips
        // outright, so the tile with the octaves and the tile without them
        // must be **byte-identical** -- not close.
        //
        // The positive control is the test below: the same comparison on land
        // must differ, or this one would pass on a build where the octaves
        // were removed entirely.
        let tw = TestWorld::new(vec![0.10f32; 128 * 128], 128, 128);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let z = z_base() + 3;
        let (with, _, _) = synthesize_tile_rgba(&ctx, &tf, z, 1, 1, 1234).unwrap();
        let (without, _, _) = synthesize_tile_rgba_with_z_base(&ctx, &tf, z, 1, 1, 1234, z, None, None, None, 0, None).unwrap();
        assert_eq!(with, without, "a wholly underwater tile must not move when the zoom octaves are switched off");
    }

    /// Protects: the positive control for the test above -- on relief land more than
    /// a tenth of the pixels change when the octaves are on, so that test cannot
    /// pass on a build with the octaves removed.
    #[test]
    fn a_detailed_land_tile_actually_moves_under_the_octaves() {
        // The other half, and the positive control for the test above.
        let tw = TestWorld::new(relief_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let z = z_base() + 3;
        let n = 1 << z;
        let (col, row) = (5 * n / 16, 7 * n / 16);
        let (with, w, h) = synthesize_tile_rgba(&ctx, &tf, z, col, row, 1234).unwrap();
        let (without, _, _) = synthesize_tile_rgba_with_z_base(&ctx, &tf, z, col, row, 1234, z, None, None, None, 0, None).unwrap();
        let moved = with.chunks(4).zip(without.chunks(4)).filter(|(a, b)| a[..3] != b[..3]).count();
        assert!(moved > w * h / 10, "only {moved} of {} pixels moved when the octaves were switched on", w * h);
    }
    /// near-linear west-to-east ramp -- the same dome-plus-ridge shape
    /// `amplify.rs`'s own golden fixture uses, and for the same reason the
    /// depth test below needs it: `add_zoom_detail` multiplies every octave by
    /// `min(1, hypot(coarse gradient) * 8)`, which on a 0.5-over-1024-cells
    /// ramp is about `0.004` -- the octaves are there but attenuated 250x, so
    /// a ramp would measure the taper rather than the detail.
    fn relief_field(gw: usize, gh: usize) -> Vec<f32> {
        let mut f = vec![0.0f32; gw * gh];
        let (cx, cy) = (gw as f64 * 0.42, gh as f64 * 0.55);
        let r2 = (gw as f64 * 0.3) * (gh as f64 * 0.3);
        for y in 0..gh {
            for x in 0..gw {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                let mut v = 0.30 + 0.62 * f64::max(0.0, 1.0 - (dx * dx + dy * dy) / r2);
                let q = ((x * 7 + y * 13) % 11) as f64 / 10.0;
                v += 0.05 * (q - 0.5);
                v += 0.10
                    * f64::max(0.0, 1.0 - (y as f64 - gh as f64 * 0.25).abs() / (gh as f64 * 0.12));
                f[y * gw + x] = v.clamp(0.0, 1.0) as f32;
            }
        }
        f
    }

    /// The mask's **fine** structure: mean absolute difference between
    /// horizontally adjacent pixels, in encoded byte units.
    ///
    /// Deliberately not `max - min`, which the depth test below was first
    /// written against and which measured the wrong thing: a mask's extremes
    /// are set by a handful of outlier pixels and barely move with depth
    /// (83 -> 78 across four levels, octaves or not), while what "the detail
    /// gets more intricate" means is precisely that neighbouring pixels stop
    /// agreeing. That is this.
    fn fine_detail(rgba: &[u8], w: usize, h: usize) -> f64 {
        // Luma of the pixel rather than its red byte: a tile is a colour
        // picture since LOD-D2, and red alone would measure one channel of a
        // material change as if it were relief.
        let px = |x: usize, y: usize| luma(&rgba[(y * w + x) * 4..]);
        let mut sum = 0.0;
        for y in 0..h {
            for x in 1..w {
                sum += (px(x, y) - px(x - 1, y)).abs();
            }
        }
        sum / ((w - 1) * h) as f64
    }

    /// Protects: the depth fix (owner: "LOD zooming doesn't seem to go that deep") --
    /// per-unit-ground detail rises strictly across four levels from `z_base()`,
    /// the octaves are a byte-for-byte no-op at `z_base`, and the octave-on/off
    /// ratio rises with depth and exceeds 1.05 at the deepest; all three go red if
    /// `add_zoom_detail` is removed.
    #[test]
    fn deeper_levels_carry_strictly_finer_detail() {
        // THE regression test for the owner report this subsystem answers:
        // "LOD zooming does not seem to go that deep either". Before
        // 2026-08-24 this module called `amplify_region` alone, whose detail
        // sits at a fixed coarse-space frequency -- so zooming past the first
        // tier resolved the *same* relief more smoothly and nothing new ever
        // appeared. With `add_zoom_detail` in the path, each level past
        // `z_base()` adds an octave.
        //
        // # Rewritten for LOD-D2, and the statistic had to change with it
        //
        // `LOD_DETAIL_SCOPE.md` LOD-D2: *"`deeper_levels_carry_strictly_finer_detail`
        // is rewritten against colour tiles and stays red if `add_zoom_detail`
        // is removed."* The old test measured mean |difference| between
        // horizontally adjacent bytes of a shade-ratio mask and asserted it
        // rose with depth. That assertion is **geometrically wrong for a
        // picture** and would have been kept only by accident: a deeper tile
        // covers less ground per pixel, so two adjacent pixels are physically
        // closer together and *must* differ less. Measured on this very
        // fixture, per adjacent pixel pair: 7.29, 4.63, 3.55, 3.46 L-units
        // across four levels. The old path hid that behind a scale-normalised
        // exaggeration of its own invention (`EXAG * px_per_cell`). A tile
        // shades under the map's own sun and `exag` -- scaled since
        // 2026-09-24 by the DCC line's v2.25 `tileShadeExag` (`render::
        // tile_shade_exag`, `RC_ENGINE_CHANGES.md` §4), which is the same
        // per-coarse-cell normalisation the map's `exag / s` applies, not a
        // constant of this module's choosing.
        //
        // So the same question is asked over the same GROUND instead:
        // adjacent-pixel difference times pixels per coarse cell, i.e. how
        // much the picture varies across one cell of terrain. That is what
        // "a deeper level shows more" means, and it is what the owner sees.
        //
        // Three claims, because they come from three separate halves and any
        // one could regress alone:
        //
        // 1. **Per unit ground, a deeper level carries strictly more.**
        //    Measured 64.1 -> 77.2 -> 108.6 -> 197.9 at the four levels below.
        //    **They moved again on 2026-09-24 and the claim did not**: they
        //    were 54.0 -> 62.0 -> 87.5 -> 156.6 until `tileShadeExag`
        //    (Ruling AP, `RC_ENGINE_CHANGES.md` §4) scaled a tile's hillshade
        //    by its pixels per coarse cell, so a deeper tile's relief is no
        //    longer flattened. (Those are re-measured with the change reverted
        //    on the same tree; the 57.3 -> 65.0 -> 86.3 -> 146.8 this note
        //    carried until then no longer matched this tree even with the
        //    change reverted; the test asserts the ladder's shape, not its
        //    values, so the drift was silent, and its cause was not traced.)
        //    Before that they moved on 2026-09-21: they were 58.3 -> 74.1 -> 113.5 -> 221.4 until LOD-D5 gave
        //    `build_crest` a ground-unit stencil (`render.rs`'s LOD-D5
        //    section): `TestWorld::appearance()` is `default().with_look(
        //    LOOK_VIBRANT)`, which carries `crest_strength: 0.12` and
        //    `detail_scale_strength: 1.0`, so the crest these tiles draw is no
        //    longer a one-pixel stroke at every depth. The ladder still rises
        //    strictly, which is what this test asserts; the numbers are
        //    recorded here so the next person to read them is reading this
        //    build's.
        // 2. **At `z_base` the octaves are a no-op**, byte for byte -- the
        //    property `add_zoom_detail` documents, restated at this caller's
        //    own `z_base()` so a `TILE_PX` change that forgets to move it
        //    fails here.
        // 3. **The octaves are what carry it at depth**, stated against a
        //    no-octave baseline synthesised the same way and as a ratio, since
        //    the baseline moves too. Measured 1.000, 1.048, 1.282, 1.788 --
        //    and every one of them is exactly 1.000 if `add_zoom_detail` is
        //    removed, which is the red this test owes the scope. (1.048,
        //    1.296, 1.834 with `tileShadeExag` reverted on 2026-09-24, where
        //    this note had carried a stale 1.044, 1.306, 1.961; 1.048,
        //    1.258, 1.787 before LOD-D5, for the reason recorded above: the
        //    ratio's own baseline is drawn with the same crest.)
        //
        // **2026-10-24: claims 2 and 3 run with the canopy texture off; claim
        // 1 keeps the shipped look.** Natural Vibrant gained the forest
        // canopy from 1 km down (`render.rs`'s `canopy_coarse_km`), which
        // draws the same sub-kilometre crowns into the octave and no-octave
        // tiles alike, so it lifted both sides of claim 3's ratio: on the
        // shipped look the ratios read 1.000, 1.000, 1.051, 1.037 (claim 3
        // red), where the canopy-off arm reads the octaves alone. Claim 1 --
        // the owner-facing one, "a deeper level shows more" -- still holds on
        // the shipped look (69.2 -> 132.5 -> 263.2 -> 471.9 per unit ground,
        // measured on this tree), and is asserted on both.
        let (gw, gh) = (512usize, 512usize);
        let world = TestWorld::new(relief_field(gw, gh), gw, gh);
        let shipped = world.ctx();
        let tf_shipped = world.fields(&shipped);
        let mut shipped_fine = Vec::new();
        let ctx = world.ctx_without_canopy();
        let tf = world.fields(&ctx);
        let mut seen = Vec::new();
        for z in [z_base(), z_base() + 1, z_base() + 2, z_base() + 3] {
            // The same ground at every level: the tile whose north-west corner
            // sits at (5/16, 7/16) of the map, on the dome's own flank. Not
            // the map's own quarter point, which this fixture puts on flat
            // near-sea ground where there is correctly no detail to find and
            // the test would pin the taper instead.
            let n = 1 << z;
            let (col, row) = (5 * n / 16, 7 * n / 16);
            let (with, tw, th) = synthesize_tile_rgba(&ctx, &tf, z, col, row, 1234).unwrap();
            // `zb == z` makes `add_zoom_detail`'s `extra` non-positive, i.e.
            // exactly the pre-2026-08-24 `amplify_region`-only content.
            let (without, _, _) = synthesize_tile_rgba_with_z_base(&ctx, &tf, z, col, row, 1234, z, None, None, None, 0, None).unwrap();
            // Pixels per coarse cell, from the tile's own bounds rather than
            // from `2^z` -- the two agree, and reading it off the addressing
            // is what makes this survive a `TILE_PX` change.
            let per_cell = tw as f64 / tile_bounds(gw, gh, z, col, row).unwrap().w;
            seen.push((z, fine_detail(&with, tw, th) * per_cell, fine_detail(&without, tw, th) * per_cell));
            let (shipped_px, sw, sh) = synthesize_tile_rgba(&shipped, &tf_shipped, z, col, row, 1234).unwrap();
            shipped_fine.push(fine_detail(&shipped_px, sw, sh) * per_cell);
        }
        println!("per-ground detail, shipped look (canopy on): {shipped_fine:?}");
        assert!(
            shipped_fine.windows(2).all(|p| p[1] > p[0]),
            "on the shipped look a deeper level stopped carrying more detail per unit ground: {shipped_fine:?}"
        );

        let fine: Vec<f64> = seen.iter().map(|&(_, w, _)| w).collect();
        assert!(
            fine.windows(2).all(|p| p[1] > p[0]),
            "a deeper level stopped carrying more detail per unit ground: {seen:?}"
        );

        let (z0, w0, o0) = seen[0];
        assert_eq!(w0, o0, "at z_base ({z0}) the octaves must be a no-op: {seen:?}");
        let ratios: Vec<f64> = seen.iter().map(|&(_, w, o)| w / f64::max(1e-9, o)).collect();
        println!("per-ground detail {seen:?}; octave ratios {ratios:?}");
        assert!(
            ratios[1..].windows(2).all(|p| p[1] > p[0]),
            "the octaves stopped paying off with depth: {seen:?} ratios {ratios:?}"
        );
        // One octave over `amplify_region`'s own detail is nearly a wash
        // (measured 1.044 at `z_base + 1`); by three it is not, and that is
        // the depth the camera now reaches.
        assert!(
            *ratios.last().unwrap() > 1.05,
            "the deepest level barely differs from no octaves at all: {ratios:?}"
        );
    }

    /// Protects: at this caller's `z_base()` the pyramid tile equals plain
    /// `refine_tile` output, so a `TILE_PX` change that forgets to move `z_base()`
    /// fails here instead of over- or under-detailing every tile.
    #[test]
    fn at_z_base_the_zoom_octaves_are_a_no_op() {
        // `add_zoom_detail`'s own documented property, restated at this
        // caller's `z_base()` so a future change to `TILE_PX` that forgets to
        // move `z_base()` with it fails here rather than silently over- or
        // under-detailing every tile.
        let field = synthetic_field(512, 512);
        let z = z_base();
        let opts = AmplifyOpts { seed: 1234, sea: 0.42, z_base: z, ..AmplifyOpts::default() };
        let n = pyramid_dims(z).cols as usize;
        let region = Region { x: 0, y: 0, w: 511, h: 511 }.to_float();
        let (w, h) = tile_size_px(512, 512, z);
        let plain = cartalith_terrain::amplify::refine_tile(&field, 512, 512, &region, n, n, 0, 0, w, h, &opts);
        let via_pyramid =
            pyramid_tile(&field, 512, 512, ChunkId::new(z as u32, 0, 0), TILE_PX, &opts).data;
        assert_eq!(plain, via_pyramid, "at z == z_base the extra octaves must change nothing");
    }

    /// Protects: distinct `(col, row)` addresses are not aliased to one tile.
    #[test]
    fn different_tiles_of_the_same_world_synthesize_different_content() {
        let tw = TestWorld::new(synthetic_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let (a, _, _) = synthesize_tile_rgba(&ctx, &tf, 2, 2, 2, 1234).unwrap();
        let (b, _, _) = synthesize_tile_rgba(&ctx, &tf, 2, 3, 2, 1234).unwrap();
        assert_ne!(a, b);
    }

    /// Protects: no hidden randomness -- the same inputs give byte-identical tiles.
    #[test]
    fn deterministic_for_the_same_inputs() {
        // Same standard `PARITY_TESTING.md`-adjacent expectation every
        // synthesis path in this crate holds to: no hidden randomness.
        let tw = TestWorld::new(synthetic_field(200, 200), 200, 200);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let (a, _, _) = synthesize_tile_rgba(&ctx, &tf, 3, 1, 1, 42).unwrap();
        let (b, _, _) = synthesize_tile_rgba(&ctx, &tf, 3, 1, 1, 42).unwrap();
        assert_eq!(a, b);
    }

    // -- storing a pyramid: the round trip, the id, and the real cost -----

    /// Protects: `tile_mask` / `mask_to_rgba` is lossless over real tiles (three
    /// bytes per pixel, alpha restored as `255`), with more than 16 distinct colours
    /// so a constant tile cannot pass vacuously.
    #[test]
    fn a_stored_tile_is_the_synthesized_tile_exactly() {
        // The claim that makes a 3-byte-per-pixel slot legitimate: the fourth
        // byte `synthesize_tile_rgba` writes is always `255`. Asserted over
        // real tiles, not a hand-built buffer -- and over several, since a
        // uniformly flat tile would pass on a constant buffer.
        let tw = TestWorld::new(relief_field(256, 256), 256, 256);
        let ctx = tw.ctx();
        let tf = tw.fields(&ctx);
        let mut distinct = std::collections::BTreeSet::new();
        for (z, col, row) in [(0, 0, 0), (2, 1, 2), (4, 5, 9)] {
            let (rgba, w, h) = synthesize_tile_rgba(&ctx, &tf, z, col, row, 7).unwrap();
            let stored = tile_mask(&rgba);
            assert_eq!(stored.len(), w * h * 3, "a stored tile is three bytes per pixel since LOD-D2");
            assert_eq!(
                mask_to_rgba(&stored),
                rgba,
                "the stored form must be lossless at ({z},{col},{row})"
            );
            distinct.extend(stored.chunks_exact(3).map(|p| [p[0], p[1], p[2]]));
        }
        assert!(
            distinct.len() > 16,
            "the fixture's tiles carry only {} distinct colours -- a constant tile would pass this vacuously",
            distinct.len()
        );
    }

    /// **What this establishes and what it cannot.** It establishes that
    /// every constant a stored tile depends on is *named* in the id, which is
    /// the failure that actually happens — a constant added and left out. It
    /// does **not** establish that each is interpolated rather than
    /// transcribed: replacing `px={TILE_PX}` with the literal `px=256`
    /// produces a byte-identical string and survives this test (measured
    /// under a mutation run, 2026-09-06), because no test can vary a `const`.
    /// That half is verified by reading the one format string in
    /// [`tile_producer_id`], not by an assertion, and is stated here rather
    /// than claimed as coverage it does not have.
    ///
    /// The appearance half is different and **is** covered, by
    /// `the_producer_id_moves_with_every_appearance_field` below: a
    /// serialization fingerprint is derived from the struct, so a test can
    /// vary it.
    ///
    /// Protects: every constant a stored tile depends on is named in the id, `seed`
    /// and `sea` are absent, and the hand-bumped `cartalith-lod/v2` prefix is
    /// present with no `v1`.
    #[test]
    fn the_producer_id_names_every_constant_a_stored_tile_depends_on() {
        let a = TestWorld::appearance();
        let id = tile_producer_id(&a);
        let o = AmplifyOpts::default();
        for (what, needle) in [
            ("tile size", format!("px={TILE_PX}")),
            ("z_base", format!("zb={}", z_base())),
            ("appearance fingerprint", format!("fp={:016x}", appearance_fingerprint(&a))),
            ("detail frequency", format!("freq={}", o.detail_freq)),
            ("detail amplitude", format!("amp={}", o.detail_amp)),
            ("zoom detail k", format!("k={}", o.zoom_detail_k)),
        ] {
            assert!(id.contains(&needle), "{what} is not in the producer id: {id}");
        }
        // And the two that must NOT be: `synthesize_tile_rgba` takes both from
        // the live world, so the defaults are never used -- keying the cache
        // on them would invalidate on a value nothing reads.
        assert!(!id.contains(&format!("seed={}", o.seed)), "{id}");
        assert!(!id.contains(&format!("sea={}", o.sea)), "{id}");
        // The hand-bumped half, asserted so a reader knows it is not derived.
        // `v2` is LOD-D2's: a v1 tile is a shade-ratio mask and must be
        // refused by this id rather than decoded as colour.
        assert!(id.starts_with("cartalith-lod/v2;"), "{id}");
        assert!(!id.contains("cartalith-lod/v1"), "{id}");
    }

    /// The appearance reaches a stored tile through `land_color`, so a look
    /// change has to move the producer id — and the id must cover the whole
    /// struct, not the fields someone remembered.
    ///
    /// **Exercised field by field rather than asserted**, on the rule that a
    /// capability's coverage is derived from the definition: every tunable
    /// `TerrainAppearance` exposes is nudged in turn and each must move the
    /// id. A hand-list would only ever test the fields whose omission
    /// somebody already thought of.
    ///
    /// Protects: the producer id moves for every tunable, the light count, the named
    /// look and the NPR flags -- a field added to `TerrainAppearance` is covered or
    /// this goes red.
    #[test]
    fn the_producer_id_moves_with_every_appearance_field() {
        let base = TestWorld::appearance();
        let id = tile_producer_id(&base);
        let mut checked = 0usize;
        for (name, lo, hi, _label) in render::TerrainAppearance::TUNABLE {
            let mut a = base.clone();
            // Away from wherever it currently sits, and inside its own range.
            let now = a.tunable(name).unwrap_or(*lo);
            let next = if (now - hi).abs() > 1e-9 { (now + (hi - lo) * 0.37).min(*hi) } else { *lo };
            if (next - now).abs() < 1e-12 {
                continue;
            }
            a.set_tunable(name, next);
            assert_ne!(tile_producer_id(&a), id, "moving `{name}` from {now} to {next} did not move the producer id");
            checked += 1;
        }
        assert!(checked > 20, "only {checked} tunables were actually varied -- this test is not covering what it claims");
        // The three that are not tunables: the light count, the named look's
        // whole ramp set, and the NPR flags.
        let mut a = base.clone();
        a.relief_lights += 1;
        assert_ne!(tile_producer_id(&a), id, "the light count is not in the producer id");
        let other = render::TerrainAppearance::default().with_look(render::LOOK_ANTIQUE);
        assert_ne!(tile_producer_id(&other), id, "a different named look is not in the producer id");
        let mut a = base.clone();
        a.npr.waves = !a.npr.waves;
        assert_ne!(tile_producer_id(&a), id, "the NPR flags are not in the producer id");
    }
    /// Protects: `synthesize_pyramid_masks` holds every address of levels `0..=z_max`
    /// (1 + 4 + 16 at `z_max` 2), each the exact on-demand tile, at a literal
    /// 256 x 191 size.
    #[test]
    fn a_synthesized_pyramid_holds_every_tile_of_every_level() {
        let world = TestWorld::new(relief_field(128, 96), 128, 96);
        let ctx = world.ctx();
        let tf = world.fields(&ctx);
        let (tw, th, tiles) = synthesize_pyramid_masks(&ctx, &tf, 2, 7).unwrap();
        assert_eq!((tw, th), (256, 191), "one tile is 256 x round(256*95/127) px");
        assert_eq!(tiles.len(), 1 + 4 + 16);
        // Every tile is the one `synthesize_tile_rgba` would have produced on
        // demand -- the property the whole cache rests on.
        for z in 0..=2 {
            let n = tiles_per_axis(z);
            for col in 0..n {
                for row in 0..n {
                    let id = ChunkId::new(z as u32, col, row);
                    let mask = tiles.get(&id).expect("every address of every level");
                    assert_eq!(mask.len(), tw * th * 3);
                    let (rgba, _, _) = synthesize_tile_rgba(&ctx, &tf, z, col as i32, row as i32, 7).unwrap();
                    assert_eq!(*mask, tile_mask(&rgba), "tile {id:?} disagrees with on-demand synthesis");
                }
            }
        }
    }

    /// Protects: `synthesize_pyramid_masks` and `pyramid_mask_bytes` return `None`
    /// for a level outside `0..=MAX_LEVEL`, a grid too small to tile and a short
    /// field.
    #[test]
    fn a_pyramid_is_refused_wherever_a_single_tile_would_be() {
        let world = TestWorld::new(relief_field(64, 64), 64, 64);
        let ctx = world.ctx();
        let tf = world.fields(&ctx);
        assert!(synthesize_pyramid_masks(&ctx, &tf, -1, 7).is_none());
        assert!(synthesize_pyramid_masks(&ctx, &tf, MAX_LEVEL + 1, 7).is_none());
        // A grid too small to tile at all, and a field shorter than its own
        // grid -- the two `synthesize_tile_rgba` itself refuses, reached here
        // through the same contexts it would be in production.
        let tiny = TestWorld::new(vec![0.5f32; 1], 1, 1);
        let tiny_ctx = tiny.ctx();
        assert!(synthesize_pyramid_masks(&tiny_ctx, &tiny.fields(&tiny_ctx), 0, 7).is_none());
        let short = vec![0.5f32; 10];
        let short_ctx = render::RenderCtx::from_precomputed(&short, &world.temp, &world.rain, None, 64, 64, TEST_SEA, false, 55.0, 5.0, TestWorld::appearance(), &world.pre).unwrap();
        assert!(synthesize_pyramid_masks(&short_ctx, &tf, 0, 7).is_none());
        assert!(pyramid_mask_bytes(1, 1, 0).is_none());
        assert!(pyramid_mask_bytes(64, 64, MAX_LEVEL + 1).is_none());
        assert!(pyramid_mask_bytes(64, 64, -1).is_none());
    }

    /// Protects: `pyramid_mask_bytes` equals the real byte count of a synthesized
    /// pyramid, and a hand-computed literal (`5 * 256 * 191 * 3`) so the formula is
    /// not asserted against itself.
    #[test]
    fn the_size_estimate_is_what_the_producer_actually_makes() {
        // A "size shown at save time" that disagrees with the save is worse
        // than none, so the estimate is checked against real bytes rather
        // than against its own formula.
        let world = TestWorld::new(relief_field(128, 96), 128, 96);
        let ctx = world.ctx();
        let tf = world.fields(&ctx);
        for z_max in 0..=2 {
            let (_, _, tiles) = synthesize_pyramid_masks(&ctx, &tf, z_max, 7).unwrap();
            let real: u64 = tiles.values().map(|t| t.len() as u64).sum();
            assert_eq!(pyramid_mask_bytes(128, 96, z_max), Some(real), "at z_max {z_max}");
        }
        // A literal rather than the formula restated. A 128x96 world's tile
        // aspect is (128-1)/(96-1) = 127/95, so `tile_dims` gives 256 x
        // round(256*95/127) = 256x191 px at every level, and levels 0..=1 are
        // five of them. Hand-computing 192 here is what this assertion caught.
        assert_eq!(pyramid_mask_bytes(128, 96, 1), Some(5 * 256 * 191 * 3));
    }

    /// **The measurement the cache exists for**, kept runnable rather than
    /// reported once — every figure quoted in [`render::GridPrecompute`]'s doc
    /// comment, in `WorldGen::lod_synthesize_tile`'s and in this module's
    /// header comes from here.
    ///
    /// `#[ignore]` because a timing taken under a parallel test suite is not a
    /// timing (`MISTAKES.md`: *"Run the harness alone, never under a parallel
    /// suite"*), and because it allocates a real 2048x1311 world's worth of
    /// rasters. Run it on its own, in release:
    ///
    /// ```text
    /// cargo test -p cartalith-godot --release --lib -- --ignored --nocapture --test-threads=1 the_tile_context_costs
    /// ```
    ///
    /// Median with min..max over five, never a point estimate. What it
    /// establishes is the **ratio**, which is what the design decision rested
    /// on: the context costs an order of magnitude more than the tile it
    /// serves, and `viewport_host.gd` asks for up to
    /// `MAX_LOD_TILES_PER_UPDATE` = 48 tiles per zoom notch.
    ///
    /// It asserts a regression ceiling rather than a budget. The budget for a
    /// once-per-world build is not this file's to set, and asserting the
    /// measured value as if it were one would turn an overrun into a green
    /// test — the same reasoning `golden_parity_tile_biome.rs`'s own timing
    /// test states for the per-tile figure.
    ///
    /// Protects: the design decision to cache the tile context -- a regression
    /// ceiling (context build over 3x a tile, and under 900 / 1400 ms for the two
    /// builds), not a budget. `#[ignore]`d: it needs a real 2048x1311 context, so run
    /// it alone, in release.
    #[test]
    #[ignore = "a real 2048x1311 context; run alone, in release"]
    fn the_tile_context_costs_an_order_of_magnitude_more_than_the_tile_it_serves() {
        let (gw, gh) = (2048usize, 1311usize);
        let mut field = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let (u, v) = (x as f64 / gw as f64, y as f64 / gh as f64);
                field[y * gw + x] = (0.46 + 0.30 * (u * 6.0).sin() * (v * 5.0).cos() + 0.02 * (u * 61.0).sin()) as f32;
            }
        }
        let world = TestWorld::new(field, gw, gh);
        let med = |mut v: Vec<f64>| {
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            (v[v.len() / 2], v[0], v[v.len() - 1])
        };
        let a = TestWorld::appearance();
        let pre_ms: Vec<f64> = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let p = render::GridPrecompute::build(&world.field, &world.temp, &world.rain, Some(&world.field), gw, gh, TEST_SEA, false, &a, Some(800.0));
                let e = t.elapsed().as_secs_f64() * 1000.0;
                assert!(p.bytes() > 0, "the precompute came back empty -- the timing below would be meaningless");
                e
            })
            .collect();
        let ctx = world.ctx();
        // **Both `TileFields` cases, because they are different functions.**
        // With a grid raster it also builds the local-contrast band (a luma
        // pass and two blurs); without one that stage is off, which is the
        // state a tile is in when no raster snapshot matches the cache key.
        // The band's cost is a function of the buffer's SIZE, not of its
        // content, so a cheap fill is a legitimate stand-in for a real raster
        // here and nothing but the timing reads it.
        let fake_rgb = vec![96u8; gw * gh * 3];
        let tf_ms: Vec<f64> = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let f = TileFields::new(&ctx, None);
                let e = t.elapsed().as_secs_f64() * 1000.0;
                assert!(f.bytes() > 0, "TileFields came back empty");
                e
            })
            .collect();
        let tfb_ms: Vec<f64> = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let f = TileFields::new(&ctx, Some(&fake_rgb));
                let e = t.elapsed().as_secs_f64() * 1000.0;
                assert!(f.bytes() > 0, "TileFields came back empty");
                e
            })
            .collect();
        let tf = world.fields(&ctx);
        // One tile of the same world, for the ratio. Warmed once, untimed.
        let _ = synthesize_tile_rgba(&ctx, &tf, 6, 20, 20, 1234).unwrap();
        let tile_ms: Vec<f64> = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let (px, tw, th) = synthesize_tile_rgba(&ctx, &tf, 6, 20, 20, 1234).unwrap();
                let e = t.elapsed().as_secs_f64() * 1000.0;
                // A 2048x1311 world is not square, so its tiles are not
                // `TILE_PX` on both axes -- `tile_size_px` is the one formula.
                assert_eq!((tw, th), tile_size_px(gw, gh, 6));
                assert_eq!(px.len(), tw * th * 4, "the timed tile came back the wrong size");
                e
            })
            .collect();
        let (p50, plo, phi) = med(pre_ms);
        let (f50, flo, fhi) = med(tf_ms);
        let (b50, blo, bhi) = med(tfb_ms);
        let (t50, tlo, thi) = med(tile_ms);
        println!("{gw}x{gh}: GridPrecompute {p50:.1} ms ({plo:.1}..{phi:.1}) | TileFields no band {f50:.1} ms ({flo:.1}..{fhi:.1}) | TileFields with band {b50:.1} ms ({blo:.1}..{bhi:.1}) | one tile {t50:.2} ms ({tlo:.2}..{thi:.2}), all cores");
        println!("context/tile ratio: {:.1}x with the band, {:.1}x without", (p50 + b50) / t50.max(1e-9), (p50 + f50) / t50.max(1e-9));
        assert!(p50 + b50 > t50 * 3.0, "the context is no longer worth caching against the tile it serves: {p50:.1} + {b50:.1} vs {t50:.2} ms");
        assert!(p50 < 900.0 && b50 < 1400.0, "a context build regressed past its measured cost by 4x: {p50:.1} / {b50:.1} ms");
    }

    /// **Deep-zoom tile time and peak memory per pyramid level** -- the phone
    /// pass Ruling FG's F2 left open (it deepened the pyramid to
    /// [`MAX_LEVEL`] = 16), kept runnable for `PERFORMANCE_BENCHMARKS.md`
    /// section 12.7. For each map width in `TILE_BENCH_KM` (kilometres,
    /// comma-separated; default `1200,40075`) it builds a 2048x1311 context
    /// under the shipped Vibrant look (the kilometre law on) and times
    /// `TILE_BENCH_RUNS` (default 5) tiles at every level in `TILE_BENCH_LEVELS`
    /// (default `6,10,13,16`), printing the median with min..max, the map's own
    /// deepest level ([`max_level_for_map`]), and the process's peak resident
    /// set so far (`VmHWM` on Linux and Android; PowerShell's
    /// `PeakWorkingSet64` elsewhere).
    ///
    /// **Not a real world**: the field is the fixture's smooth ramp, so the
    /// kilometre law sizes its octaves from a gentle relief. A tile's cost is
    /// the same per octave whatever the relief, so the per-level *shape* is
    /// the real one; the level's absolute figure on a mountain is the same
    /// order. The tile is read at fixed fractions of the level's grid, away
    /// from the fixture's western sea.
    ///
    /// ```text
    /// cargo test -p cartalith-godot --release --lib -- --ignored --nocapture --test-threads=1 deep_tile_cost_by_level
    /// ```
    ///
    /// Protects: nothing by assertion (it is a measurement, never a budget);
    /// it asserts only that each tile came back the size `tile_size_px` says,
    /// so a timed empty tile cannot pass.
    #[test]
    #[ignore = "a measurement for PERFORMANCE_BENCHMARKS.md 12.7; run alone, in release"]
    fn deep_tile_cost_by_level() {
        /// The process's peak resident set as `<n> MB`: `VmHWM` from `/proc/self/status` where it exists, else Windows' peak
        /// working set through PowerShell, else `n/a` (a label in a printed measurement, never a number).
        fn peak_rss_mb() -> String {
            if let Ok(s) = std::fs::read_to_string("/proc/self/status") {
                if let Some(l) = s.lines().find(|l| l.starts_with("VmHWM:")) {
                    let kb: f64 = l.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                    return format!("{:.0} MB", kb / 1024.0);
                }
            }
            let out = std::process::Command::new("powershell")
                .args(["-NoProfile", "-Command", &format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id())])
                .output();
            match out.ok().and_then(|o| String::from_utf8(o.stdout).ok()).and_then(|t| t.trim().parse::<f64>().ok()) {
                Some(b) => format!("{:.0} MB", b / 1_048_576.0),
                None => "n/a".to_string(),
            }
        }
        let list = |key: &str, default: &str| -> Vec<f64> {
            std::env::var(key).unwrap_or_else(|_| default.to_string()).split(',').filter_map(|v| v.trim().parse().ok()).collect()
        };
        let widths = list("TILE_BENCH_KM", "1200,40075");
        let levels = list("TILE_BENCH_LEVELS", "6,10,13,16");
        let runs = env_usize("TILE_BENCH_RUNS", 5);
        let (gw, gh) = (2048usize, 1311usize);
        let mut field = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let (u, v) = (x as f64 / gw as f64, y as f64 / gh as f64);
                field[y * gw + x] = (0.60 + 0.12 * (u * 6.0).sin() * (v * 5.0).cos() + 0.02 * (u * 61.0).sin()) as f32;
            }
        }
        let mut temp = vec![0f32; gw * gh];
        let mut rain = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let (u, v) = (x as f64 / gw as f64, y as f64 / gh as f64);
                temp[y * gw + x] = (24.0 - 38.0 * v) as f32;
                rain[y * gw + x] = (0.28 + 0.60 * (u * 3.0 + 0.7).sin().abs()) as f32;
            }
        }
        println!("start: peak {}", peak_rss_mb());
        for km in widths {
            let a = TestWorld::appearance();
            let pre = render::GridPrecompute::build(&field, &temp, &rain, Some(&field), gw, gh, TEST_SEA, false, &a, Some(km));
            let t0 = std::time::Instant::now();
            let ctx = render::RenderCtx::from_precomputed(&field, &temp, &rain, Some(&field), gw, gh, TEST_SEA, false, 55.0, 5.0, TestWorld::appearance(), &pre).expect("the precompute is for this grid");
            let tf = TileFields::new(&ctx, None);
            let ctx_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let map_max = max_level_for_map(render::zoom_detail_km_law(Some(km), gw, TestWorld::appearance().zoom_detail_km, 0.0, 0.0).map(|k| k.km_per_cell));
            println!("map {km} km: km/cell {:.3}, map max level {map_max}, context+fields {ctx_ms:.0} ms, peak {}", km / gw as f64, peak_rss_mb());
            for &lz in &levels {
                let z = lz as i32;
                let n = 1i64 << z;
                // Tiles at fixed map fractions (land side of the fixture), one per run.
                let spots = [(0.62, 0.40), (0.70, 0.50), (0.78, 0.35), (0.66, 0.60), (0.85, 0.45)];
                let tile = |k: usize| {
                    let (fx, fy) = spots[k % spots.len()];
                    ((fx * n as f64) as i32, (fy * n as f64 * gh as f64 / gw as f64) as i32)
                };
                let (c0, r0) = tile(0);
                let _ = synthesize_tile_rgba(&ctx, &tf, z, c0, r0, 1234).expect("warm tile");
                let mut ms: Vec<f64> = (0..runs)
                    .map(|k| {
                        let (c, r) = tile(k);
                        let t = std::time::Instant::now();
                        let (px, tw, th) = synthesize_tile_rgba(&ctx, &tf, z, c, r, 1234).expect("tile");
                        let e = t.elapsed().as_secs_f64() * 1000.0;
                        assert_eq!((tw, th), tile_size_px(gw, gh, z));
                        assert_eq!(px.len(), tw * th * 4);
                        e
                    })
                    .collect();
                ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!("  level {z:2}: {:.2} ms ({:.2}..{:.2}) over {runs} tiles, peak {}", ms[ms.len() / 2], ms[0], ms[ms.len() - 1], peak_rss_mb());
            }
        }
    }

    // -- what a stored pyramid actually costs ------------------------------

    /// Reads an environment variable as `usize`, falling back to `default` when it
    /// is unset or unparsable -- how `measure_a_stored_pyramid` takes its grid size,
    /// depth and seed.
    fn env_usize(key: &str, default: usize) -> usize {
        std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
    }

    /// Owner ruling 28 asks for measured bytes before any default is written
    /// into the UI. This is that measurement, kept runnable rather than
    /// reported once: it generates a real world, runs the **shipping**
    /// producer ([`synthesize_pyramid_masks`]) over it, and reports the bytes
    /// **as the archive would hold them** -- every tile written into a real
    /// deflate zip and read back for its compressed size, not a codec
    /// measured in isolation.
    ///
    /// It measures the RGB-PNG alternative in the same pass, which is what
    /// settled the encoding: a PNG's own deflate never sees the redundancy
    /// the container's does, so the same pyramid costs ~2.9x more.
    ///
    /// ```text
    /// cargo test -p cartalith-godot --release --lib -- --ignored --nocapture measure_a_stored_pyramid
    /// CARTALITH_LOD_GW=2048 CARTALITH_LOD_GH=1311 CARTALITH_LOD_ZMAX=6 CARTALITH_LOD_SEED=24601 ...
    /// ```
    ///
    /// What it printed, 2026-09-06, release, three real 2048x1311 worlds
    /// (seeds 1337 / 987654 / 24601), deflated **inside the archive**:
    ///
    /// | levels | stored | against the 24.9 MiB whole archive at this grid |
    /// |---|---|---|
    /// | 0..=5 | 4.40 .. 5.12 MiB | ~19% |
    /// | 0..=6 | 21.87 .. 27.75 MiB | **88% .. 111%** |
    ///
    /// Protects: nothing by itself -- it is the runnable measurement behind ruling
    /// 28's size figure. It asserts only that the generated world is not flat and
    /// that `pyramid_mask_bytes` equals the real raw byte count. `#[ignore]`d.
    ///
    /// Stale-table note: the table above is the pre-LOD-D2 (one-channel mask) run of
    /// 2026-09-06; the current RGB figures are in `pyramid_mask_bytes`'s doc.
    #[test]
    #[ignore = "generates a real world and synthesizes a whole pyramid; run explicitly"]
    fn measure_a_stored_pyramid() {
        use std::io::Write as _;
        let gw = env_usize("CARTALITH_LOD_GW", 512);
        let gh = env_usize("CARTALITH_LOD_GH", 384);
        let zmax = env_usize("CARTALITH_LOD_ZMAX", 3) as i32;
        let seed = env_usize("CARTALITH_LOD_SEED", 24601) as i32;

        let mut p = cartalith_engine::WorldParams::defaults(gw, gh, seed);
        p.map_width_km = 800.0;
        let t = std::time::Instant::now();
        let ws = cartalith_engine::generate_terrain(&p);
        println!("generate_terrain {gw}x{gh} seed {seed}: {:.2}s", t.elapsed().as_secs_f64());
        let lo = ws.field.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = ws.field.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        assert!(hi - lo > 0.2, "the generated world is nearly flat: [{lo}, {hi}]");

        let a = TestWorld::appearance();
        let pre = render::GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level as f64, p.world, &a, Some(p.map_width_km));
        let ctx = render::RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, ws.sea_level as f64, p.world, 55.0, 5.0, a, &pre).expect("a real world builds a context");
        let tf = TileFields::new(&ctx, None);
        let t_all = std::time::Instant::now();
        let (tw, th, tiles) = synthesize_pyramid_masks(&ctx, &tf, zmax, seed).expect("the pyramid synthesizes");
        println!(
            "{} tiles of {tw}x{th}px, synth {:.2}s",
            tiles.len(),
            t_all.elapsed().as_secs_f64()
        );
        let raw_total = pyramid_mask_bytes(gw, gh, zmax).expect("a real world has an estimate");
        assert_eq!(
            raw_total,
            tiles.values().map(|t| t.len() as u64).sum::<u64>(),
            "the save-time estimate must be the real byte count"
        );

        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let mut buf = Vec::new();
        {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut buf));
            for (id, mask) in &tiles {
                w.start_file(format!("mask/{}/{}/{}.u8", id.z, id.col, id.row), opts).unwrap();
                w.write_all(mask).unwrap();
                // `Data` (ET-E1): a mask tile is data, so it stays untagged and
                // this size measurement is the pre-ET-E1 one byte for byte.
                let png = cartalith_assets::raster::encode_png_rgb8(tw as u32, th as u32, mask.clone(), cartalith_assets::raster::PngColour::Data).expect("the tile encodes");
                w.start_file(format!("png/{}/{}/{}.png", id.z, id.col, id.row), stored).unwrap();
                w.write_all(&png).unwrap();
            }
            w.finish().unwrap();
        }

        let mut r = zip::ZipArchive::new(std::io::Cursor::new(&buf)).unwrap();
        let mut mask_z = vec![0u64; zmax as usize + 1];
        let mut png_z = vec![0u64; zmax as usize + 1];
        for i in 0..r.len() {
            let e = r.by_index_raw(i).unwrap();
            let name = e.name().unwrap().into_owned();
            let z: usize = name.split('/').nth(1).unwrap().parse().unwrap();
            if name.starts_with("mask/") {
                mask_z[z] += e.compressed_size();
            } else {
                png_z[z] += e.compressed_size();
            }
        }
        let mib = |b: u64| b as f64 / (1024.0 * 1024.0);
        println!("level | tiles | raw mask | deflated in-zip | RGB PNG stored");
        for z in 0..=zmax as usize {
            let n = 1u64 << z;
            println!(
                "  z{z} | {:>7} | {:>8.2} MiB | {:>8.2} MiB | {:>8.2} MiB",
                n * n,
                mib(n * n * (tw * th) as u64),
                mib(mask_z[z]),
                mib(png_z[z])
            );
        }
        let deflated: u64 = mask_z.iter().sum();
        println!(
            "TOTAL 0..={zmax}: raw {:.2} MiB, deflated {:.2} MiB ({:.1}% of raw), RGB PNG {:.2} MiB",
            mib(raw_total),
            mib(deflated),
            100.0 * deflated as f64 / raw_total as f64,
            mib(png_z.iter().sum::<u64>())
        );
    }

    // -- LOD-D5 -----------------------------------------------------------

    /// **`LOD_DETAIL_SCOPE.md` LOD-D5, acceptance bar 2**: *"Detail per screen
    /// pixel is non-decreasing from zoom 4 to 40."*
    ///
    /// # The bar is NOT met, it was not met before this milestone either, and
    /// this test says so rather than asserting something weaker and calling it
    /// the bar
    ///
    /// Measured on this fixture, `detail_per_pixel` at the level
    /// `level_for_zoom` picks for each rung of `_mapsharp_probe.gd`'s own R3
    /// ladder:
    ///
    /// | zoom | level | LOD-D5 off | LOD-D5 on |
    /// |---|---|---|---|
    /// | 4  | 3 | 0.029634 | 0.030507 |
    /// | 8  | 4 | 0.023733 | 0.023076 |
    /// | 16 | 5 | 0.011305 | 0.009412 |
    /// | 24 | 6 | 0.010940 | 0.007292 |
    /// | 40 | 6 | 0.010940 | 0.007292 |
    ///
    /// **2026-10-17, Ruling CI:** the table above is the reference zoom
    /// schedule. The fixture's look now ships `zoom_detail_km = 2.0` (the
    /// kilometre law) and the same run reads, on / off: zoom 4 0.030967 /
    /// 0.030656, 8 0.020189 / 0.020803, 16 0.012774 / 0.014616, 24 and 40
    /// 0.022809 / 0.023688 -- level 6 up about 2x, and the statistic still
    /// dips at level 5 on this 512-cell synthetic dome, whose relief is one
    /// smooth bump. The bar is judged on real worlds by the windowed zoom
    /// ladder (`_zoomdetail_probe.gd`, `DECISIONS.md` §7p), not here; finding 1
    /// below describes the reference schedule, which `js_reference()` keeps.
    ///
    /// It **falls** on both sides. Two findings, and they are separate:
    ///
    /// 1. **The fall is structural and predates LOD-D5.** `add_zoom_detail`
    ///    adds each octave at `0.6` of the last one's amplitude and twice its
    ///    frequency, while a level down halves the ground one pixel covers.
    ///    The height difference between two adjacent pixels from the newest
    ///    octave therefore goes as `0.6 * 2 / 2 = 0.6` per level, and from
    ///    every older octave as `0.5`. A picture whose relief per pixel falls
    ///    by 40% a level cannot have a non-decreasing detail statistic. Making
    ///    it non-decreasing means an amplitude decay of `0.5` or slower, which
    ///    is a change to the octave schedule — this milestone's own stated
    ///    non-goal (*"the golden schedule does not change here"*) and a golden
    ///    re-baseline that needs an owner ruling.
    /// 2. **LOD-D5 deepens it, and the whole of that is the crest stencil.**
    ///    Isolated by pinning `crest_step` at `1` and re-running: on and off
    ///    then agree to within 0.5% at every rung (0.029633/0.029634,
    ///    0.023731/0.023733, 0.011312/0.011305, 0.010991/0.010940) — so the
    ///    band re-weighting, the micro band and the river threshold together
    ///    cost **nothing**, and are a slight net gain at depth (ratios 1.0001,
    ///    0.9996, 1.0006, 1.0015 with the crest off both sides). The
    ///    ground-unit crest is the entire 34% at level 6 — and measured
    ///    against a crest-off baseline it is not detail being destroyed but
    ///    the crest ceasing to ADD it: crest off measures 0.007084 at level 6,
    ///    a one-pixel crest 0.010940 (+54%) and a ground-unit crest 0.007292
    ///    (+3%). What the statistic was reading was a stroke one pixel wide at
    ///    every zoom. That is the deliberate trade
    ///    `build_crest`'s own doc comment records: a one-pixel stroke at every
    ///    zoom carries more high-frequency energy and is exactly the
    ///    fixed-in-pixels feature LOD-D3's no-popping criterion is written
    ///    against. Capping the stencil lower does not escape it, only scales
    ///    it — measured at flat caps 2/4/8/32 at level 6: 0.009211, 0.008015,
    ///    0.007292, 0.007171. The shipped cap is a thirty-second of the tile,
    ///    which on the 256 px tiles this ladder synthesises is the 8 row.
    ///
    /// # What this test therefore asserts
    ///
    /// Not the bar, which would be red. The finding, so that it cannot
    /// silently change: **with the crest out of both arms, LOD-D5 does not
    /// cost detail at any rung**. That is the claim a future edit could break
    /// with nothing else noticing, and it is the one that justifies leaving
    /// the other three stages on. Both halves of "it falls" are asserted too,
    /// so a change that fixed the bar turns this red and forces the comment to
    /// be rewritten instead of quietly outliving the finding.
    ///
    /// Protects: the LOD-D5 finding (not the bar, which is unmet) -- detail per screen
    /// pixel still falls with the milestone on and off, and with the crest out of
    /// both arms the other three stages cost under 0.5% at every rung.
    #[test]
    fn lod_d5_detail_per_screen_pixel_and_the_bar_it_does_not_meet() {
        let (gw, gh) = (512usize, 512usize);
        // The rungs of `_mapsharp_probe.gd`'s R3 ladder; 4 and 40 are the ends of
        // the scope's "zoom 4 to 40" bar (LOD_DETAIL_SCOPE.md LOD-D5, bar 2).
        const ZOOMS: [f64; 5] = [4.0, 8.0, 16.0, 24.0, 40.0];
        let measure = |k: f64, crest: f64| -> Vec<(f64, i32, f64)> {
            // `lake_depth_tone` 0: this test measures LOD-D5's detail per pixel, and the lake tone by depth (RR-5, 2026-11-12) is a
            // separate render-only term that moves lake pixels differently at different rungs; held off so the 0.5 % bar reads the stages it names.
            // The earlier relief for the same reason (Ruling LC item 65): with the softer one the ratio at zoom 8 reads 0.9947.
            let a = render::TerrainAppearance { detail_scale_strength: k, crest_strength: crest, lake_depth_tone: 0.0, ..TestWorld::earlier_relief() };
            let field = relief_field(gw, gh);
            let mut temp = vec![0f32; gw * gh];
            let mut rain = vec![0f32; gw * gh];
            for y in 0..gh {
                for x in 0..gw {
                    let (u, v) = (x as f64 / gw as f64, y as f64 / gh as f64);
                    temp[y * gw + x] = (24.0 - 38.0 * v) as f32;
                    rain[y * gw + x] = (0.28 + 0.60 * (u * 3.0 + 0.7).sin().abs()) as f32;
                }
            }
            let pre = render::GridPrecompute::build(&field, &temp, &rain, Some(&field), gw, gh, TEST_SEA, false, &a, Some(800.0));
            let ctx = render::RenderCtx::from_precomputed(&field, &temp, &rain, Some(&field), gw, gh, TEST_SEA, false, 55.0, 5.0, a, &pre).expect("the precompute is for this grid");
            let tf = TileFields::new(&ctx, None);
            ZOOMS
                .iter()
                .map(|&zoom| {
                    let z = level_for_zoom(zoom, gw);
                    // The tile holding the same ground at every level:
                    // `relief_field` puts its dome at (0.42, 0.55) of the grid.
                    let n = tiles_per_axis(z) as i32;
                    let (col, row) = (((n as f64 * 0.42) as i32).min(n - 1), ((n as f64 * 0.55) as i32).min(n - 1));
                    let (rgba, w, h) = synthesize_tile_rgba(&ctx, &tf, z, col, row, 24601).expect("a tile at every level of the ladder");
                    // `crate::lod_sweep::detail_per_pixel` and not a local
                    // copy: this is the LOD-D0 harness's own statistic, the
                    // one `LodSweepMetrics::detail` wraps and the one
                    // `_mapsharp_probe.gd::_hf_energy` was ported from, so the
                    // numbers above are in the units the scope's bar is
                    // written in.
                    let d = crate::lod_sweep::detail_per_pixel(&rgba, w, h).expect("a non-degenerate measurement box");
                    (zoom, z, d)
                })
                .collect()
        };

        let crest_on = TestWorld::appearance().crest_strength;
        assert!(crest_on > 0.0, "the fixture's look has no crest, so the attribution below is between two offs");
        let on = measure(1.0, crest_on);
        let off = measure(0.0, crest_on);
        println!("-- the bar, as shipped (crest at {crest_on}) --");
        for ((zoom, z, d_on), (_, _, d_off)) in on.iter().zip(off.iter()) {
            println!("zoom {zoom:>5} -> level {z}: detail/px {d_on:.6} (LOD-D5 on), {d_off:.6} (off)");
        }
        let falls = on.windows(2).filter(|w| w[1].2 < w[0].2 - 1e-12).count();
        let off_falls = off.windows(2).filter(|w| w[1].2 < w[0].2 - 1e-12).count();
        assert!(falls > 0, "detail per screen pixel no longer falls with LOD-D5 on -- the bar may now be MET; re-read this test's doc comment and rewrite it");
        assert!(off_falls > 0, "detail per screen pixel no longer falls with the milestone OFF -- finding 1 (the octave schedule) has changed");

        // The finding this test exists to pin: with the crest out of both
        // arms, the other three stages cost nothing.
        let on_nc = measure(1.0, 0.0);
        let off_nc = measure(0.0, 0.0);
        println!("-- the other three stages, crest off both sides --");
        for ((zoom, z, a), (_, _, b)) in on_nc.iter().zip(off_nc.iter()) {
            println!("zoom {zoom:>5} -> level {z}: detail/px {a:.6} (on), {b:.6} (off), ratio {:.4}", a / b);
            assert!(*a > 0.0 && *b > 0.0, "a zero detail reading at zoom {zoom}");
            assert!(*a >= b * 0.995, "at zoom {zoom} the band re-weighting, micro band and river threshold together cost detail: {a:.6} against {b:.6}");
        }
    }

    // ---- The repaint row, second half (2026-09-28): water never reads the
    // shaded field, so RV-3's valley may reshape the land beside water. ----

    /// A plain at 0.6 with the sea west of `x = 12` at 0.30 and a channel on
    /// row 24 carved to 0.45 from the coast inland -- the shape of a river
    /// mouth. Returns `(true, shaded, gw, gh)`: `shaded` is `true` with every
    /// land cell in the two columns beside the sea lifted by 0.1 and the
    /// channel filled to 0.6, which is what an unfrozen valley field may do
    /// there (land stays land; the sub-cell sea-level contour moves).
    fn mouth_world() -> (Vec<f32>, Vec<f32>, usize, usize) {
        let (gw, gh) = (64usize, 48usize);
        let mut f = vec![0.6f32; gw * gh];
        for y in 0..gh {
            for x in 0..12 {
                f[y * gw + x] = 0.30;
            }
        }
        for x in 12..40 {
            f[24 * gw + x] = 0.45;
        }
        let mut s = f.clone();
        for y in 0..gh {
            for x in 12..14 {
                s[y * gw + x] = (f[y * gw + x] + 0.1).min(0.7);
            }
        }
        for x in 12..40 {
            s[24 * gw + x] = 0.6;
        }
        (f, s, gw, gh)
    }

    /// The fixture climate `TestWorld` builds, for a grid of this size.
    fn mouth_climate(gw: usize, gh: usize) -> (Vec<f32>, Vec<f32>) {
        let w = TestWorld::new(vec![0.6; gw * gh], gw, gh);
        (w.temp, w.rain)
    }

    /// Every water decision of the tiles and the export for one `(shade,
    /// water)` pair: each deep-zoom tile of levels 0-3
    /// (`synthesize_tile_water_mask`) with the rendered tile's RGBA on every
    /// pixel that mask calls water (a water pixel's colour does not depend on
    /// the shading, so the renderer's own water branch is checked, not only
    /// the mask helper), and the export's water cover at 3 pixels a cell with
    /// and without the smooth shore field, plus the export's colour on its
    /// fully-water pixels in both bakes, where the sea-or-lake kind shows.
    #[allow(clippy::type_complexity)]
    fn water_decisions(shade: &[f32], water: &[f32], temp: &[f32], rain: &[f32], gw: usize, gh: usize) -> (Vec<Vec<u8>>, Vec<u64>, Vec<u64>, Vec<(f64, f64, f64)>) {
        let a = TestWorld::appearance();
        let pre = render::GridPrecompute::build_split(shade, water, temp, rain, Some(water), gw, gh, TEST_SEA, false, &a, Some(800.0), None, None);
        let ctx = render::RenderCtx::from_precomputed(shade, temp, rain, Some(water), gw, gh, TEST_SEA, false, 55.0, 5.0, a, &pre).unwrap().with_precomputed_water_height(water);
        let tf = TileFields::new(&ctx, None);
        let mut tiles = Vec::new();
        for z in 0..=3 {
            let n = tiles_per_axis(z) as i32;
            for col in 0..n {
                for row in 0..n {
                    let mask = synthesize_tile_water_mask(&ctx, &tf, z, col, row, 1234).expect("tile");
                    let (rgba, _, _) = synthesize_tile_rgba(&ctx, &tf, z, col, row, 1234).expect("tile");
                    let water_px: Vec<u8> = mask.iter().enumerate().filter(|(_, c)| **c != 0).flat_map(|(i, _)| rgba[i * 4..i * 4 + 4].to_vec()).collect();
                    tiles.push(mask);
                    tiles.push(water_px);
                }
            }
        }
        let wb = cartalith_civ::build_water_bodies(water, gw, gh, TEST_SEA, false, Some(rain));
        let shore = render::shore_field(water, &wb.classification, &wb.fill_level, rain, gw, gh, TEST_SEA, false);
        let plain = render::BakeFields::new(&ctx);
        let smooth = render::BakeFields::new(&ctx).with_shore_field(&ctx, shore);
        assert!(smooth.has_shore_field(), "premise: the smooth shore reached the bake");
        let (mut cell, mut cover, mut colours) = (Vec::new(), Vec::new(), Vec::new());
        let step = 1.0 / 3.0;
        for py in 0..(gh - 1) * 3 {
            for px in 0..(gw - 1) * 3 {
                let (gx, gy) = (px as f64 * step, py as f64 * step);
                let pc = plain.water_cover(&ctx, gx, gy, (step, step));
                cell.push(pc.to_bits());
                if pc >= 1.0 {
                    colours.push(plain.pixel_at(&ctx, gx, gy, (step, step), None));
                }
                let c = smooth.water_cover(&ctx, gx, gy, (step, step));
                cover.push(c.to_bits());
                if c >= 1.0 {
                    colours.push(smooth.pixel_at(&ctx, gx, gy, (step, step), None));
                }
            }
        }
        (tiles, cell, cover, colours)
    }

    // Protects: the drawn shoreline does not read RV-3's shaded field in the
    // tiles, the export's cell rule, the export's smooth shore or its
    // sea-or-lake kind -- so the valley may reshape the land beside water
    // (the unfrozen ring) and not one water pixel moves. The shaded field here
    // lifts the two columns of land beside the sea by 0.1 and fills the mouth
    // channel, and the positive control checks that deciding water from it
    // instead DOES change the tiles' and the cell rule's water pixels (it
    // asserts they differ, not that every coastal cell's contour moved).
    #[test]
    fn the_water_mask_is_the_same_whatever_the_shaded_field_holds() {
        let (f, s, gw, gh) = mouth_world();
        let (temp, rain) = mouth_climate(gw, gh);
        let truth = water_decisions(&f, &f, &temp, &rain, gw, gh);
        let split = water_decisions(&s, &f, &temp, &rain, gw, gh);
        assert!(truth.0 == split.0, "a deep-zoom tile moved its water");
        assert!(truth.1 == split.1, "the export's cell-rule water moved");
        assert!(truth.2 == split.2, "the export's smooth-shore water moved");
        assert!(truth.3 == split.3, "the export's water colour (the sea-or-lake kind) moved");
        // Positive control: decided from the shaded field itself, the same
        // pixels DO move -- the fixture reaches the contour, so the equalities
        // above are about the routing, not about a shaded field too timid to
        // matter.
        let shaded = water_decisions(&s, &s, &temp, &rain, gw, gh);
        assert!(truth.0 != shaded.0, "control: tiles decided from the shaded field move their shore");
        assert!(truth.1 != shaded.1, "control: the export's cell rule decided from the shaded field moves");
        assert!(truth.0.iter().flatten().any(|&c| c == 1) && truth.0.iter().flatten().any(|&c| c == 0), "premise: the tiles hold sea and land");
    }

    // Protects: a tile whose changed cells are all inland is amplified once
    // (no water tile, so it is decided from its own heights exactly as before
    // the water tile existed), and the tile over a changed mouth asks for the
    // world's heights.
    #[test]
    fn only_a_tile_whose_coast_the_valley_changed_gets_a_water_tile() {
        let (f, s, gw, gh) = mouth_world();
        let (temp, rain) = mouth_climate(gw, gh);
        let a = TestWorld::appearance();
        let mut inland = f.clone();
        for x in 30..40 {
            inland[24 * gw + x] = 0.6;
        }
        let differs = |shade: &[f32], z: i32| -> Vec<bool> {
            let pre = render::GridPrecompute::build_split(shade, &f, &temp, &rain, Some(&f), gw, gh, TEST_SEA, false, &a, Some(800.0), None, None);
            let ctx = render::RenderCtx::from_precomputed(shade, &temp, &rain, Some(&f), gw, gh, TEST_SEA, false, 55.0, 5.0, a.clone(), &pre).unwrap().with_precomputed_water_height(&f);
            let tf = TileFields::new(&ctx, None);
            let n = tiles_per_axis(z) as i32;
            let (w, h) = tile_size_px(gw, gh, z);
            let mut out = Vec::new();
            for col in 0..n {
                for row in 0..n {
                    let b = tile_bounds(gw, gh, z, col, row).unwrap();
                    let tb = TileBounds { x: b.x, y: b.y, w: b.w, h: b.h };
                    out.push(render::tile_water_differs(&ctx, &tf, tb, w, h, render::tile_halo_px(&ctx, w, h, tb)));
                }
            }
            out
        };
        assert!(differs(&inland, 3).iter().all(|&d| !d), "no changed cell touches water, so no tile needs a water tile");
        assert!(differs(&f, 0).iter().all(|&d| !d), "no change at all, no water tile");
        assert!(differs(&s, 0)[0], "the tile over the changed mouth needs the world's heights for its water");
        let z3 = differs(&s, 3);
        assert!(z3.iter().any(|&d| d) && z3.iter().any(|&d| !d), "at level 3 only the coastal tiles need one");
    }

    // Protects: on a real generated world, RV-3's valley field -- with the
    // ring of land beside water no longer frozen -- moves no water pixel in
    // any tile of levels 0-3 or in the export's cell-rule cover, smooth-shore
    // cover or fully-water colours. The premise asserts only that the valley
    // field changes at least one land cell beside water bit-for-bit; it does
    // not assert that the step at the mouths is gone. A small grid, so it
    // runs with the suite.
    #[test]
    fn a_generated_world_draws_the_same_water_with_the_valley_field() {
        let (gw, gh) = (160usize, 112usize);
        let mut p = cartalith_engine::WorldParams::defaults(gw, gh, 24601);
        p.map_width_km = 800.0;
        let ws = cartalith_engine::generate_terrain(&p);
        let f: Vec<f32> = ws.field.to_vec();
        let (Some(order), Some(ch), Some(carved)) = (ws.stream_order.as_ref(), ws.channels.as_ref(), ws.river_mask.as_ref()) else {
            panic!("premise: the generated world has a stream order, a channel tree and a carve");
        };
        let rivers = cartalith_hydrology::river_entities(
            order, &ch.recv, &ws.flow_discharge, &f, gw, gh, 1,
            cartalith_hydrology::river_flow_thresh(gw, gh, gw, 800.0),
            cartalith_hydrology::river_width_scale_k(800.0),
            false,
        );
        // Drawn runs straight through the traced cells' centres: enough to
        // drive the re-cut; the fill needs no run at all.
        let runs: Vec<crate::river_stroke::DrawnRun> = rivers
            .iter()
            .filter(|r| r.pts.len() >= 2)
            .map(|r| {
                let n = r.pts.len();
                crate::river_stroke::DrawnRun {
                    pts: r.pts.iter().map(|&(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect(),
                    widths: vec![1.0; n],
                    colors: vec![[0.0, 0.0, 1.0, 1.0]; n],
                    orders: vec![1; n],
                    discharge: vec![f32::NAN; n],
                    pieces: vec![(0, n)],
                    reach: Vec::new(),
                    ranks: Vec::new(),
                    own_order: 1,
                    turbidity: Vec::new(),
                    detail: Vec::new(),
                }
            })
            .collect();
        let wb = cartalith_civ::build_water_bodies(&f, gw, gh, TEST_SEA, false, Some(&ws.rainfall));
        let s = crate::valley_shade::valley_shade_field(&f, &wb.classification, carved, ws.river_floor.as_deref(), &runs, gw, gh, TEST_SEA, false, true).expect("valley field");
        // Premise: the unfrozen valley changed land beside water somewhere.
        let wet = |j: usize| wb.classification[j] != 0 || (f[j] as f64) < TEST_SEA;
        let beside_water = |i: usize| {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            (-1i64..=1).any(|dy| {
                (-1i64..=1).any(|dx| {
                    let (xx, yy) = (x + dx, y + dy);
                    xx >= 0 && yy >= 0 && (xx as usize) < gw && (yy as usize) < gh && wet(yy as usize * gw + xx as usize)
                })
            })
        };
        let changed = (0..gw * gh).filter(|&i| !wet(i) && beside_water(i) && s[i].to_bits() != f[i].to_bits()).count();
        assert!(changed > 0, "premise: the valley field changes land beside water on this world");
        let truth = water_decisions(&f, &f, &ws.temperature, &ws.rainfall, gw, gh);
        let split = water_decisions(&s, &f, &ws.temperature, &ws.rainfall, gw, gh);
        assert!(truth.0 == split.0, "a deep-zoom tile moved its water");
        assert!(truth.1 == split.1, "the export's cell-rule water moved");
        assert!(truth.2 == split.2, "the export's smooth-shore water moved");
        assert!(truth.3 == split.3, "the export's water colour moved");
    }
}
