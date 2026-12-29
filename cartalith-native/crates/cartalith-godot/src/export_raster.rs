//! The export raster and the channel atlas — `PARITY_AUDIT.md` §5 item 14's
//! `bakeRes` / `bakeTiles` / `chanAtlasChk`, and `exportZip`'s `map.png`.
//!
//! # Two capabilities, one file, deliberately
//!
//! `bakeRes`/`bakeTiles` write a **picture** of the world at 2K/4K/8K/16K/32K
//! — and,
//! since ruling 15 un-shelved the high-resolution export, at 16K/32K as well
//! (`render::bake_rect`, the whole material path at fractional grid
//! positions). `chanAtlasChk` writes **data** — the affordance fields packed
//! three to an RGB8 PNG (`cartalith_engine::channel_atlas`). They share only
//! the export destination and this binding.
//!
//! # Not the LOD pyramid, which is `bake_bridge`
//!
//! The reference has two unrelated systems that both say "bake", and commit
//! `f11111f` is the pass that separated them. `bake_bridge`/`bake_all_tiles`
//! is the deep-zoom tile pyramid: many small tiles at increasing zoom, kept
//! in a persistent atlas store and read back by the viewport. This is a
//! single flat image the user takes away. The `bakeTiles` option here is a
//! *file layout* for that one image, not a pyramid level.
//!
//! # Every file is written in the **export's** colour space, and says so
//!
//! **Since ET-E1 (2026-10-11, `LARGE_ITEM_RULINGS.md` Ruling CB item 1) every
//! exported picture PNG is colour-tagged.** By default it is written in sRGB
//! and carries one `sRGB` chunk (rendering intent perceptual, a labelled
//! judgement); its pixels are byte-identical to the untagged files this module
//! wrote before, only the file gains the chunk. **Display P3 is an explicit
//! export option** -- `color_space` in `export_image`'s / `export_session_begin`'s
//! options dictionary, and the optional fourth argument of
//! `export_raster_png` -- which re-encodes the pixels with the screen's own
//! [`render::SRGB_TO_P3`] stage (inside the same single [`render::finish_rgb`]
//! pass the screen runs) and embeds a Display P3 ICC profile (`iCCP`,
//! `export_stream::display_p3_icc`) instead of the `sRGB` chunk. Never both.
//!
//! **The export colour space is not the monitor setting**, and the reason for
//! keeping them apart from 2026-09-06 still holds: `WorldGen::color_space`'s
//! own doc says that setting *"describes the **monitor in front of this
//! session**"*, so it is excluded from a saved look and from the project's
//! `AppearanceDoc` (`GUI_GAP_REGISTER.md`: *"display = app, working space =
//! document"*). An exported PNG is a document, so nothing here reads the
//! monitor setting; the user picks the document's encoding as an export
//! option. Before ET-E1 the files were untagged, and P3 numbers in an untagged
//! file would have been misread as sRGB by every colour-managing consumer,
//! which is why no P3 export existed. With the profile embedded a managed
//! consumer converts correctly, and an unmanaged P3 panel shows the file as
//! the screen shows the map in P3 mode.
//!
//! **What stays untagged, deliberately:** the 16-bit heightmap PNG
//! (`export_heightmap_png`, data, Ruling CB item 1) and the channel atlas
//! (`export_channel_atlas`, packed fields: `cartalith_engine::channel_atlas`,
//! `PngColour::Data`). Region snapshots (`export_snapshot_png`) and the layer
//! previews (`export_layer_previews`) are pictures in sRGB and carry the `sRGB`
//! chunk; they take no colour-space option.
//!
//! **Known limits of a P3 export, stated rather than discovered.** Two things
//! are drawn after the finishing pass and so stay in sRGB numbers inside a
//! P3-labelled file: the session's Godot-drawn overlay tiles
//! (`export_session::composite_premul_over`), which the screen likewise does
//! not transform (`render::apply_color_space`'s doc: the transform reaches the
//! terrain raster only); and the painted river's floodplain tint and bank line
//! (`render::RiverPost::apply`, after `finish_rgb` in `bake_and_finish` and
//! `bake_export_band`). Whether the screen's own river shader matches that was
//! not checked by ET-E1. A managed viewer shows those inks slightly
//! oversaturated.
//!
//! # What stands here, and what in `export_raster_core.rs`
//!
//! Since R2 T3-0 (2026-12-28, `REFACTOR_PLAN.md`): here the `#[func]`s, what they read from the session, the refusals, and the
//! channel atlas with [`AtlasFields`]; there, Godot-free, the widths and budgets, the rivers of an export, the crop, the PNG
//! encoder and the tile writer. T3-d moves that file to `cartalith-render`; `AtlasFields` still has to follow it.
//!
//! # Why a new module rather than another `lib.rs` block
//!
//! `lib.rs` is 10 000 lines and under concurrent edit for most of this
//! project's life; a self-contained capability that needs one `mod` line
//! there and nothing else is cheaper to add and far cheaper to review.
//! `geojson_bridge.rs` set the precedent — its own doc comment calls itself
//! *"one `#[func]` plus assembling a world"*, which is this file too.

use std::path::{Path, PathBuf};

use godot::prelude::*;

use cartalith_engine::channel_atlas::{self, Channel, ChannelGroup, ChannelSrc};

use crate::export_options::{self, ExportContent, ExportOptions, ExportStyle, SettlementTier};
use crate::export_raster_core::{
    BAKE_WIDTHS, ExportRiverInputs, ExportRiverSource, HEIGHTMAP_PEAK_BYTES_PER_PIXEL, PEAK_BYTES_PER_PIXEL, TILE_SIZE, UNGATED_MAX_WIDTH, bake_crop,
    encode_picture_png, estimate_file_bytes, estimate_jpeg_file_bytes, export_river_inputs, human_bytes, jpeg_estimate_is_extrapolated, with_export_rivers,
    write_file, write_tiles,
};
use crate::export_stream::{self, StreamFormat};
use crate::render::{self, BakeFields, ExportBandPlan, ExportRivers, RenderCtx, SplatTextures, TerrainAppearance};
use crate::{WorldGen, WorldSource, export_session, paint_bridge, river_stroke, sample_bridge};

/// What the platform says is available to allocate right now, or `None` when
/// it will not say.
///
/// Godot fills `OS.get_memory_info()` with `-1` for every entry the platform
/// does not report, and `menus.gd::_refresh_working_set_row` already carries
/// that caveat for `physical` — so **absence is returned as absence** rather
/// than as a zero budget that would refuse every export, or a huge one that
/// would refuse none.
///
/// `available` and not `physical`: the question is whether this allocation can
/// be served now, not how much RAM the machine was sold with. On the Windows
/// box these constants were measured on the two differ by 7 GB in one
/// direction (`available` 40.4 GB against `physical` 33.5 GB, because
/// `available` counts pagefile headroom) and would differ in the other on a
/// loaded machine.
fn memory_available() -> Option<u64> {
    let info = godot::classes::Os::singleton().get_memory_info();
    let n: i64 = info.get("available")?.try_to().ok()?;
    (n > 0).then_some(n as u64)
}

/// Refuse an export the device cannot hold, **before** it is attempted.
///
/// Sizes are formatted with [`crate::export_raster_core::human_bytes`] rather than a
/// local helper. A second one was written here and removed the same day: it did
/// binary arithmetic (`1 << 30`) under decimal labels (`GB`), so the refusal and
/// the bake status line disagreed about the same byte count — 15.4 GB against
/// 15.4 GiB. One crate, one convention.
///
/// Ruling 26: *"The export should refuse a size the device cannot hold rather
/// than die mid-run."* That is not a style preference — a failed `Vec`
/// allocation aborts the process, and this one is inside a GDExtension, so the
/// user loses the editor and any unsaved world with it.
///
/// Two branches, and the second is the one worth reading:
///
/// - **The platform reports a budget:** refuse when the peak exceeds it —
///   **at every width, including the 2K/4K/8K that shipped unconditionally
///   before ruling 15.** No invented safety multiplier: `available` already
///   excludes what this process holds and counts reclaimable cache, and a fudge
///   factor would be a constant nobody measured. [`UNGATED_MAX_WIDTH`]'s doc
///   carries why gating the shipped widths is the right trade and what it
///   costs.
/// - **The platform reports nothing:** allow anything up to
///   [`UNGATED_MAX_WIDTH`], which has shipped this way for months, and refuse
///   above it. A 4 GB allocation against an unknown budget is exactly the
///   gamble this function exists to stop.
fn refuse_unaffordable(width: i64, peak: u64) -> Option<VarDictionary> {
    match memory_available() {
        Some(avail) if peak > avail => Some(fail(format!(
            "a {width} px export needs about {} of memory and this device reports {} available -- \
             pick a smaller width, or close other applications and try again",
            human_bytes(peak),
            human_bytes(avail)
        ))),
        Some(_) => None,
        None if width > UNGATED_MAX_WIDTH => Some(fail(format!(
            "a {width} px export needs about {} of memory and this platform does not report how much is available, \
             so it is refused rather than risked -- {UNGATED_MAX_WIDTH} px and below are unaffected",
            human_bytes(peak)
        ))),
        None => None,
    }
}

impl WorldGen {
    /// **A loaded save's river flag** -- its `strahler_order` raster, read by
    /// `render::save_flag_at` -- or `None` for a generated world and before
    /// any world. The screen (`build_color_texture`), the LOD tiles and every
    /// export here tint it, so all three agree for a save, which has no traced
    /// network (`SAVEFILE_COMPAT.md` stores no channel topology) and therefore
    /// no vector rivers to draw.
    ///
    /// **RV-5 (2026-09-28) retired what this replaced**: `river_ink()`, which
    /// handed every export a generated world's `stamp_river_intensity` disc
    /// raster (or its one-cell `chan` flag) while the screen drew RV-2's
    /// vector strokes, and `screen_river_ink()`, the screen's copy of the same
    /// choice. A generated world's exports now draw the vector network
    /// ([`Self::export_river_geometry`]), per Ruling AZ. Must never return a
    /// generated world's mask: that world draws vectors, and a flag under
    /// them would be a second, stepped river beneath the smooth one.
    pub(crate) fn save_river_flag(&self) -> Option<&[u8]> {
        match self.source.as_ref()? {
            WorldSource::Generated(_) => None,
            WorldSource::Loaded(save) => Some(save.fields.strahler_order.as_slice()),
        }
    }

    /// **The vector rivers an export draws** (RV-5, Ruling AZ): the network
    /// the screen strokes and the tiles rasterize (`river_geometry`,
    /// cached on the same key). An export's rivers are its own `content.rivers`
    /// option. `None` for a loaded save (its flag is
    /// [`Self::save_river_flag`]) and before any world.
    pub(crate) fn export_river_geometry(&self) -> Option<std::sync::Arc<river_stroke::RiverGeometry>> {
        match self.source.as_ref()? {
            WorldSource::Generated(_) => self.river_geometry(),
            WorldSource::Loaded(_) => None,
        }
    }

    /// **RIM-7: the delta fans an export under look `a` strokes** before the
    /// network ([`with_export_rivers`], `river_stroke::rasterize_with`), so a
    /// file shows the delta the screen paints. `a` is the appearance the
    /// export renders with -- its style override, not the session's --
    /// because the fans' gate and river width are a function of the look
    /// (`river_delta::fans_drawn`, `WorldGen::delta_fans_for`). `None` -- never
    /// an empty geometry -- for a loaded save, with the switch off, for a
    /// look that draws no fan and for a world with none: exactly the
    /// pre-RIM-7 export. The caller asks only when it draws the network.
    pub(crate) fn export_river_fans(&self, a: &TerrainAppearance) -> Option<std::sync::Arc<river_stroke::RiverGeometry>> {
        match self.source.as_ref()? {
            WorldSource::Generated(_) => self.delta_fans_for(a).filter(|f| !f.runs.is_empty()),
            WorldSource::Loaded(_) => None,
        }
    }

    /// Everything `render::bake_rect` needs, assembled the same way
    /// `build_color_texture` assembles it.
    ///
    /// **`GUI_GAP_REGISTER.md` CA-03/CA-04's layer stack arrives here for free,
    /// and that is a property worth stating rather than rediscovering.** The
    /// stack lives on `render::TerrainAppearance` (not on `WorldGen`), so it
    /// travels in the `appearance` this function already fetches, and every
    /// pixel of every export below runs through `render::land_color` — the same
    /// function `build_color_texture` calls. Nothing in this file needed a line
    /// for it. `tests/render_it/layer_stack.rs`'s
    /// `every_stack_control_moves_both_consumer_paths` measures that rather
    /// than assuming it, because the last capability this file was supposed to
    /// inherit (`with_ground_tiles`) did **not**, and moved no pixel at the
    /// default, so the whole suite stayed green while every exported PNG
    /// diverged from the map.
    ///
    /// The one export that deliberately does *not* take the stack is
    /// `layers/hillshade.png` — see `render::hillshade_raster`'s own doc.
    ///
    /// **The duplication is deliberate and bounded.** `build_color_texture`
    /// returns a Godot `ImageTexture` and holds its `RenderCtx` only inside
    /// its own body; a `RenderCtx` borrows five slices plus a lithology
    /// `Vec` this function has to own, so handing one back across a function
    /// boundary means either a self-referential struct or an owned-parts
    /// struct that every caller then re-borrows. The parts are named
    /// identically here and the four builder calls are in the same order, so
    /// a change to one is visible as a diff against the other.
    ///
    /// **RV-5: the bake and the rivers come with the context.** `run` is
    /// handed the [`BakeFields`] with the screen's smooth-shore field attached
    /// (`BakeFields::with_shore_field`, from the same drawn classification,
    /// fill level and forced-lake mask `build_color_texture` contours) and the
    /// [`ExportRivers`] the screen draws: a generated world's vector network
    /// ([`Self::export_river_geometry`], rasterized per rectangle at the
    /// export's resolution by `river_stroke::rasterize`) or a loaded save's
    /// flag. Built here, once, so no export can attach one and forget the
    /// other -- the failure this file's own `with_ground_tiles` note records.
    fn export_render<T>(&self, run: impl FnOnce(&RenderCtx<'_>, &BakeFields, ExportRivers<'_>) -> T) -> Option<T> {
        self.export_render_with(self.appearance(), true, true, run)
    }

    /// [`Self::export_render`] under a given appearance rather than the
    /// session's — the export's style override (`export_options.rs`), which
    /// arrives here already composed and never touches `appearance()`'s inputs.
    /// `rivers` false hands `run` no rivers at all (the export's
    /// `content.rivers` option).
    fn export_render_with<T>(&self, appearance: render::TerrainAppearance, rivers: bool, colour_paint: bool, run: impl FnOnce(&RenderCtx<'_>, &BakeFields, ExportRivers<'_>) -> T) -> Option<T> {
        let (field, temperature, rainfall, flow) = match self.source.as_ref()? {
            WorldSource::Generated(ws) => (ws.field.as_slice(), ws.temperature.as_slice(), ws.rainfall.as_slice(), Some(ws.flow_discharge.as_slice())),
            WorldSource::Loaded(save) => (save.fields.heightmap.as_slice(), save.fields.temperature.as_slice(), save.fields.rainfall.as_slice(), None),
        };
        let (gw, gh) = (self.gw as usize, self.gh as usize);
        if gw == 0 || gh == 0 {
            return None;
        }
        // RV-3 (Ruling BD): the export shades the height the screen and the
        // tiles shade (`WorldGen::valley_shade_field`) -- the valley along the
        // drawn line, not the carve -- under the export's own look, so a style
        // that shades the carve (`smooth_valleys` false) gets the world's
        // field. The shore field below keeps `field`: it is where the water
        // is, which the valley never changes.
        let shade = self.valley_shade_field(&appearance);
        let render_field: &[f32] = shade.as_deref().map_or(field, |v| v.as_slice());
        // `None` for a loaded save, whose format stores none of the tectonic
        // substrate (`SAVEFILE_COMPAT.md`) — the same condition under which
        // `flow` above is `None`. From the shaded field, as the screen builds
        // its own (`build_color_texture`), so rock contacts match it.
        let lithology = match self.source.as_ref()? {
            WorldSource::Generated(ws) => Some(cartalith_civ::build_lithology(
                render_field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, self.sea_level,
            )),
            WorldSource::Loaded(_) => None,
        };
        // v0.103's above-sea lakes: the same classification `build_color_texture`
        // attaches, so an exported PNG shows the lakes the screen shows (this
        // path had none until 2026-09-24, `OUTSTANDING_WORK.md` §2.5).
        // `drawn_water_bodies` is the screen's own call (build + Ruling BO's
        // forced lakes), so its fill level can feed the shore field below.
        let bodies = self.drawn_water_bodies()?;
        let lakes = bodies.classification.clone();
        // RV-5: the smooth shoreline, the numbers `build_color_texture` hands
        // the shell (`render::shore_field_forced`). Only for a look that draws
        // it; `with_shore_field` refuses it otherwise anyway.
        let shore = if appearance.smooth_shores {
            // The lake rule `drawn_water_bodies` classified by, as the screen's.
            render::shore_field_forced_with(field, &lakes, &bodies.fill_level, rainfall, self.drawn_lakes_rain_gated(), self.forced_lake_mask(), gw, gh, self.sea_level, self.world)
        } else {
            Vec::new()
        };
        // RIM-7: the network, the fans this look draws and the painted river
        // (`river_field::PaintSource`; `None` strokes, exactly as before),
        // all asked of the world under the export's OWN look -- the
        // `appearance` parameter -- by the one decision every export shares
        // ([`export_river_inputs`], pinned by `own_look_tests`).
        let ExportRiverInputs { geom, fans, paint } = export_river_inputs(self, &appearance, rivers);
        let save_flag = if rivers { self.save_river_flag() } else { None };
        // RV-3: water and the sea's colour from the world's own height, as
        // on screen (a no-op when no valley field was built).
        let mut ctx = RenderCtx::with_appearance(render_field, temperature, rainfall, flow, gw, gh, self.sea_level, self.world, self.lat_n, self.lat_s, appearance).with_water_height(field);
        if let Some(lith) = lithology.as_ref() {
            ctx = ctx.with_lithology(lith);
        }
        // Ruling CW: the volcano colours, as the screen attaches them, under
        // the export's own look.
        let volcano_index = self.volcano_index(ctx.appearance(), ctx.water_height());
        if let Some(vi) = volcano_index.as_ref() {
            ctx = ctx.with_volcanoes(vi);
        }
        ctx = ctx.with_lakes(&lakes).with_water_detail(&bodies.fill_level, &bodies.playa);
        // **The same map scale the on-screen path attaches**
        // (`lib.rs::build_color_texture`), and for the same reason the ground
        // tiles below record: the B3/B4 SDF legs are built from it, and a
        // capability wired to one consumer path and not the other is this
        // file's own documented failure. Inert unless `sdf_rivers` or
        // `sdf_biomes` is up, so no export moves at the default. The forced
        // lakes (Ruling BO) and the kept maar lakes (L-07) too, as on screen.
        ctx = ctx.with_map_scale_forced(self.map_width_km, self.forced_lake_mask(), self.volcano_table());
        if let Some(loaded) = self.asset_pack.as_ref() {
            ctx = ctx.with_splat(SplatTextures {
                grass: loaded.splat.get("grass"),
                rock: loaded.splat.get("rock"),
                sand: loaded.splat.get("sand"),
                snow: loaded.splat.get("snow"),
                wetland: loaded.splat.get("wetland"),
                canopy: loaded.splat.get("canopy"),
            });
            // **The same ground tiles the on-screen path attaches**
            // (`lib.rs::build_color_texture`). Added 2026-09-03: pack biome and
            // terrain decoding landed with `with_ground_tiles` wired into the
            // screen builder only, so with a pack applied and cells painted the
            // map blended the pack tile while every exported PNG blended the
            // flat swatch -- a divergence that did not exist before, because
            // both paths previously used the swatch and agreed.
            //
            // The reference has no such split: `landColorCore` is called with
            // real `px,py` at 8168 (render), 11730 (tile) and 11969 (bake), and
            // `_paintedTex` reads the same `assetPack` global in all three.
            //
            // Attaching them moves no pixel on its own -- a tile is reachable
            // only through a cell the paint brush has painted -- which is why
            // no golden moves and why the omission was invisible to the suite.
            ctx = ctx.with_ground_tiles(render::GroundTiles {
                biomes: &loaded.biomes,
                terrains: &loaded.terrains,
            });
        }
        if let Some(p) = self.paint.as_ref() {
            ctx = ctx.with_paint(
                p.layer_cells(paint_bridge::PaintTarget::Biome),
                p.layer_cells(paint_bridge::PaintTarget::Terrain),
                p.layer_cells(paint_bridge::PaintTarget::Splat),
            );
        }
        // Ruling CN's colour paint (CP-2): the screen's layer, so an export
        // shows the paint the screen shows (`COLOUR_PAINT_SCOPE.md` §7's
        // default, "with paint"); inert layers are not attached.
        // CP-6: the export's own `content.colour_paint` switch; off attaches nothing.
        ctx = ctx.with_colour_paint(if colour_paint { self.colour_paint_layer() } else { None });
        let bf = BakeFields::new(&ctx).with_shore_field(&ctx, shore);
        Some(with_export_rivers(geom.as_deref(), fans.as_deref(), paint.as_deref(), save_flag, |r| run(&ctx, &bf, r)))
    }

    /// The appearance an export with `style` renders under: a new base from
    /// [`WorldGen::appearance_rebased`], then the style's own edits. Both
    /// halves work on copies; nothing the session reads is written.
    fn export_appearance(&self, style: &ExportStyle) -> TerrainAppearance {
        style.apply_edits(self.appearance_rebased(style.look, style.preset.as_ref()))
    }

    /// The band plan a `w × h` export under `a` runs, and the ungated
    /// ceiling in pixels it was budgeted against (see
    /// [`export_options::band_budget_px`]). The apron comes from `a`, so a
    /// style that moves the local-contrast radius moves the band count.
    fn export_band_plan(&self, a: &TerrainAppearance, w: usize, h: usize, avail: Option<u64>) -> (ExportBandPlan, u64) {
        let (uw, uh) = render::bake_dims(UNGATED_MAX_WIDTH as usize, self.gw.max(0) as usize, self.gh.max(0) as usize);
        let ungated_px = uw as u64 * uh as u64;
        let budget = export_options::band_budget_px(ungated_px, avail, PEAK_BYTES_PER_PIXEL);
        (ExportBandPlan::for_budget(a, w, h, budget), ungated_px)
    }

    /// `export_raster_estimate`'s dictionary for `width` under `a`. Empty
    /// before any world exists.
    fn export_estimate(&self, width: i64, a: &TerrainAppearance, format: StreamFormat) -> VarDictionary {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 || self.source.is_none() {
            return VarDictionary::new();
        }
        let (w, h) = render::bake_dims(width.max(0) as usize, gw, gh);
        // Ruling LA (a), Plate frame follow-ups item 5 (2026-12-20): the written file is the map plus the plate frame's
        // margin on every side (`render::PlateFrame`, the same call `export_image` makes; the margin does not depend on
        // the colour space). `width`/`height` stay the map's, as in `export_image`'s result, and `margin_px` is new;
        // `pixels`, `peak_bytes` and `file_bytes` price the framed file, since `export_raster_png` pads the whole picture
        // and the streamed writer writes every padded row. `0` is a real answer here: the look draws no frame.
        let margin = render::PlateFrame::for_export(a, gw, gh, w, h, render::ColorSpace::Srgb).map_or(0, |f| f.margin());
        let (fw, fh) = (w + 2 * margin, h + 2 * margin);
        let px = (fw as u64) * (fh as u64);
        let peak = px * PEAK_BYTES_PER_PIXEL;
        let avail = memory_available();
        let (plan, _) = self.export_band_plan(a, w, h, avail);
        let band_peak = export_options::band_peak_px(&plan) * PEAK_BYTES_PER_PIXEL;
        let mut out = dict! {
            "width" => w as i64,
            "height" => h as i64,
            "margin_px" => margin as i64,
            "pixels" => px as i64,
            "peak_bytes" => peak as i64,
            // The heightmap export carries no frame: the map's own pixels.
            "heightmap_peak_bytes" => ((w as u64) * (h as u64) * HEIGHTMAP_PEAK_BYTES_PER_PIXEL) as i64,
            "tiles" => (w.div_ceil(TILE_SIZE) * h.div_ceil(TILE_SIZE)) as i64,
            "tile_size" => TILE_SIZE as i64,
            "bands" => plan.band_count() as i64,
            "band_rows" => plan.rows_per_band as i64,
            "apron_rows" => plan.apron as i64,
            "band_peak_bytes" => band_peak as i64,
        };
        // A size from a fitted model of measured files: PNG's, and since E5
        // JPEG's (with `file_bytes_extrapolated: true` outside the measured
        // upsamples -- absent, never `false`, inside them). A BigTIFF size is
        // omitted rather than guessed (no BigTIFF export has been measured).
        match format {
            StreamFormat::Png => {
                out.set("file_bytes", estimate_file_bytes(fw, fh, gw) as i64);
            }
            StreamFormat::Jpeg { quality } => {
                out.set("file_bytes", estimate_jpeg_file_bytes(fw, fh, gw, quality) as i64);
                if jpeg_estimate_is_extrapolated(w) {
                    out.set("file_bytes_extrapolated", true);
                }
            }
            StreamFormat::BigTiff => {}
        }
        if let Some(avail) = avail {
            out.set("memory_available", avail as i64);
            out.set("affordable", peak <= avail);
            out.set("band_affordable", band_peak <= avail);
        }
        out
    }
}

impl ExportRiverSource for WorldGen {
    /// The live world's export network: one delegation to
    /// [`WorldGen::export_river_geometry`], deciding nothing.
    fn network(&self) -> Option<std::sync::Arc<river_stroke::RiverGeometry>> {
        self.export_river_geometry()
    }
    /// The live world's delta fans under look `a`: delegates to
    /// [`WorldGen::export_river_fans`], deciding nothing.
    fn fans_under(&self, a: &TerrainAppearance) -> Option<std::sync::Arc<river_stroke::RiverGeometry>> {
        self.export_river_fans(a)
    }
    /// The live world's painted-river source under look `a`: delegates to
    /// [`WorldGen::river_paint_source`], deciding nothing.
    fn paint_under(&self, a: &TerrainAppearance) -> Option<std::sync::Arc<crate::river_field::PaintSource>> {
        self.river_paint_source(a)
    }
}

/// One failed step, as the message the caller shows.
fn fail(msg: impl Into<String>) -> VarDictionary {
    let msg: String = msg.into();
    godot_print!("cartalith-godot: export raster failed -- {msg}");
    dict! { "ok" => false, "error" => msg.as_str() }
}

/// Adds `quality` to a result dictionary when `format` is a JPEG (E5), and
/// nothing otherwise: a lossless file has no quality, and a number there would
/// read as a setting (callers use `has()`).
fn with_quality(mut d: VarDictionary, format: StreamFormat) -> VarDictionary {
    if let Some(q) = export_options::format_quality(format) {
        d.set("quality", q as i64);
    }
    d
}

/// `export_session_finish` / `export_session_close`'s success dictionary.
fn session_done_dict(d: &export_session::SessionDone) -> VarDictionary {
    with_quality(dict! {
        "ok" => true,
        "path" => d.path.display().to_string().as_str(),
        "width" => d.width as i64,
        "height" => d.height as i64,
        "margin_px" => d.margin as i64,
        "format" => export_options::format_name(d.format),
        "color_space" => d.color_space.name(),
        "bytes" => d.bytes as i64,
        "bands" => d.bands as i64,
        "ms" => d.ms,
    }, d.format)
}

// ---------------------------------------------------------------------------
// The options dictionary (`EXPORT_SCOPE.md` §7 E3). The types and every rule
// that needs no Godot are in `export_options.rs`; this is only the walk.
// ---------------------------------------------------------------------------

/// Refuse any key not in `allowed`. `to_string()` rather than `try_to::<GString>`
/// so a `StringName` key (`{width = 8192}` in GDScript) reads the same.
fn check_keys(d: &VarDictionary, allowed: &[&str], what: &str) -> Result<(), String> {
    for k in d.keys_array().iter_shared() {
        let k = k.to_string();
        if !allowed.contains(&k.as_str()) {
            return Err(format!("unknown {what} key {k:?} -- expected one of {allowed:?}"));
        }
    }
    Ok(())
}

/// Reads `key` as a `T`: `Ok(None)` when the key is absent, `Ok(Some)` when it
/// converts, and an `Err` naming the key and the expected type `ty` when it is
/// present but of the wrong type -- a wrong type is refused, never defaulted.
fn opt_of<T: FromGodot>(d: &VarDictionary, key: &str, ty: &str) -> Result<Option<T>, String> {
    match d.get(key) {
        None => Ok(None),
        Some(v) => v.try_to::<T>().map(Some).map_err(|_| format!("{key} must be {ty}, got {v}")),
    }
}

/// [`opt_of`] for a string option.
fn opt_string(d: &VarDictionary, key: &str) -> Result<Option<String>, String> {
    Ok(opt_of::<GString>(d, key, "a string")?.map(|s| s.to_string()))
}

/// A number from either a GDScript `float` or `int`.
fn number(v: &Variant) -> Option<f64> {
    v.try_to::<f64>().ok().or_else(|| v.try_to::<i64>().ok().map(|i| i as f64))
}

/// Read [`ExportOptions`] from its dictionary. Every rule is an `Err` with a
/// message the dialog can show; nothing here panics on bad input.
fn export_options_from(opts: &VarDictionary) -> Result<ExportOptions, String> {
    check_keys(opts, &ExportOptions::KEYS, "export option")?;
    let width = opt_of::<i64>(opts, "width", "an integer")?.ok_or("width is required -- see export_raster_widths()")?;
    let format = match opt_string(opts, "format")? {
        None => StreamFormat::Png,
        Some(f) => export_options::format_from_name(&f).ok_or_else(|| format!("unknown format {f:?} -- \"png\", \"bigtiff\" or \"jpeg\""))?,
    };
    // E5: a JPEG's quality; refused on a lossless format and outside 1..=100.
    let format = export_options::format_with_quality(format, opt_of::<i64>(opts, "quality", "an integer")?)?;
    // ET-E1: the export's colour space, refused when unknown like `format`.
    let color_space = match opt_string(opts, "color_space")? {
        None => render::ColorSpace::Srgb,
        Some(c) => export_options::color_space_from_name(&c).ok_or_else(|| format!("unknown color_space {c:?} -- one of {:?}", render::COLOR_SPACES))?,
    };
    export_stream::check_format_space(format, color_space)?;

    let mut style = ExportStyle::default();
    if let Some(s) = opt_of::<VarDictionary>(opts, "style", "a dictionary")? {
        check_keys(&s, &ExportOptions::STYLE_KEYS, "style")?;
        if let Some(l) = opt_string(&s, "look")? {
            style.look = Some(export_options::look_from_name(&l).ok_or_else(|| format!("unknown look {l:?} -- see list_looks()"))?);
        }
        if let Some(p) = opt_string(&s, "preset")? {
            style.preset = Some(export_options::read_appearance_preset(Path::new(&p)).map_err(|e| format!("style preset {p}: {e}"))?);
        }
        if style.look.is_some() && style.preset.is_some() {
            return Err("style names both a look and a preset -- a preset replaces the look, so give one".into());
        }
        if let Some(r) = opt_string(&s, "ramp")? {
            style.ramp = Some(export_options::ramp_from_name(&r).ok_or_else(|| format!("unknown ramp {r:?} -- see list_ramp_presets()"))?);
        }
        if let Some(t) = opt_of::<VarDictionary>(&s, "tunables", "a dictionary")? {
            for (k, v) in t.iter_shared() {
                let k = k.to_string();
                let v = number(&v).ok_or_else(|| format!("style tunable {k} must be a number, got {v}"))?;
                style.tunables.push(export_options::tunable_from(&k, v)?);
            }
        }
    }

    let mut content = ExportContent::default();
    if let Some(c) = opt_of::<VarDictionary>(opts, "content", "a dictionary")? {
        check_keys(&c, &ExportOptions::CONTENT_KEYS, "content")?;
        if let Some(r) = opt_of::<bool>(&c, "rivers", "a bool")? {
            content.rivers = r;
        }
        if let Some(on) = opt_of::<bool>(&c, "colour_paint", "a bool")? {
            content.colour_paint = on;
        }
        let tier = match opt_string(&c, "settlement_tier")? {
            None => None,
            Some(t) => Some(SettlementTier::from_name(&t).ok_or_else(|| format!("unknown settlement_tier {t:?}"))?),
        };
        // Towns unless stated (Ruling AZ); a tier with settlements off is refused.
        content.settlements = export_options::settlements_from(opt_of::<bool>(&c, "settlements", "a bool")?, tier)?;
        for key in ExportContent::OVERLAY_KEYS {
            if let Some(on) = opt_of::<bool>(&c, key, "a bool")? {
                content.set_overlay(key, on);
            }
        }
    }
    Ok(ExportOptions { width, format, color_space, style, content })
}

/// An export that passed every check [`WorldGen::export_image`] makes before
/// rendering: parsed options, destination, dimensions, composed appearance
/// and an affordable band plan.
struct PreparedExport {
    o: ExportOptions,
    path: PathBuf,
    w: usize,
    h: usize,
    a: TerrainAppearance,
    plan: ExportBandPlan,
}

impl WorldGen {
    /// The checks `export_image` and `export_session_begin` share, in
    /// `export_image`'s order and with its messages. `overlays_allowed` is the
    /// one difference: the terrain-only export refuses an overlay in the
    /// content set, while the overlay session exists to draw one.
    fn prepare_export(&self, path: &GString, opts: &VarDictionary, overlays_allowed: bool) -> Result<PreparedExport, String> {
        let o = export_options_from(opts)?;
        if !BAKE_WIDTHS.contains(&o.width) {
            return Err(format!("unsupported export width {} -- offered: {BAKE_WIDTHS:?}", o.width));
        }
        let pending = o.content.overlays();
        if !overlays_allowed && !pending.is_empty() {
            return Err(format!(
                "export_image cannot draw {} -- overlays go through the overlay session (export_session_begin, EXPORT_SCOPE.md §7 E4), which the shell's ExportOverlay drives",
                pending.join(", ")
            ));
        }
        let path = PathBuf::from(path.to_string());
        if path.as_os_str().is_empty() {
            return Err("no destination path".into());
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 || self.source.is_none() {
            return Err("no world to export -- generate or load one first".into());
        }
        let (w, h) = render::bake_dims(o.width as usize, gw, gh);
        if w == 0 || h == 0 {
            return Err(format!("degenerate export dimensions {w}x{h}"));
        }
        let a = self.export_appearance(&o.style);
        let avail = memory_available();
        let (plan, ungated_px) = self.export_band_plan(&a, w, h, avail);
        // Ruling 26's refusal, on the band's peak rather than the whole
        // raster's. With no reported budget the ceiling is what an ungated
        // export has always been allowed to hold; the band budget is derived
        // from that same figure, so this refuses only a plan whose one-row
        // floor overran it.
        let peak = export_options::band_peak_px(&plan) * PEAK_BYTES_PER_PIXEL;
        let limit = match avail {
            Some(av) => av,
            None => ungated_px * PEAK_BYTES_PER_PIXEL,
        };
        if peak > limit {
            return Err(format!(
                "a {} px export needs about {} of memory per band and {} is available -- pick a smaller width",
                o.width,
                human_bytes(peak),
                human_bytes(limit)
            ));
        }
        Ok(PreparedExport { o, path, w, h, a, plan })
    }

    /// What the overlay session's terrain snapshot (`ExportSnapshot::build`)
    /// is built from: `lod_snapshot_inputs`' own assembly of this world, with
    /// the export's appearance in place of the tiles'. RV-5: its rivers are the
    /// export's -- the vector network ([`Self::export_river_geometry`]) for a
    /// generated world, the save's flag (already `i.ink`,
    /// [`Self::save_river_flag`]) for a loaded one -- and none at all with
    /// `rivers` false. Owned or `Arc`-shared, so it can cross to a thread: the
    /// build itself is the expensive half, and `export_session_begin` runs it
    /// on the session's feed thread (E4 batch D; until then this was one
    /// `export_snapshot` that built it here, on the main thread). `None`
    /// before a world exists.
    fn export_snapshot_inputs(&self, a: TerrainAppearance, rivers: bool, colour_paint: bool) -> Option<(crate::lod_worker::SnapshotInputs, Option<std::sync::Arc<river_stroke::RiverGeometry>>, Option<std::sync::Arc<river_stroke::RiverGeometry>>)> {
        let mut i = self.lod_snapshot_inputs("")?;
        // RV-3: the shaded height under THIS look, which may differ from the
        // tiles' (`lod_snapshot_inputs` shades under the session's): a style
        // with `smooth_valleys` false shades the world's own field.
        i.shade = self.valley_shade_field(&a);
        i.appearance = a;
        if !rivers {
            i.ink = None;
        }
        // CP-6: the export's own `content.colour_paint` switch. The snapshot is the screen's, which
        // carries the paint, so an export that turns it off drops it here.
        if !colour_paint {
            i.colour_paint = None;
        }
        // RIM-7: the network, the fans and the painted river under THIS
        // export's look (`i.appearance`, set from `a` above), by the decision
        // `export_render_with` uses -- never the tiles' look, which
        // `lod_snapshot_inputs` filled `river_paint` in for.
        let ExportRiverInputs { geom, fans, paint } = export_river_inputs(self, &i.appearance, rivers);
        i.river_paint = paint;
        Some((i, geom, fans))
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The widths `bakeRes` offers, for a UI that would otherwise hardcode
    /// them a second time.
    #[func]
    fn export_raster_widths(&self) -> PackedInt32Array {
        BAKE_WIDTHS.iter().map(|&w| w as i32).collect()
    }

    /// The print sheet's plan (Ruling JV, `print_sheet.rs`): for `page` (`"a4"`,
    /// `"a3"`, `"a2"`, `"letter"`) and `landscape`, the ladder `width` the map
    /// picture is exported at (300 dpi across the page's map width, rounded up
    /// to `BAKE_WIDTHS`) and `page_mm` `[w, h]`. `{ok: false, error}` for an
    /// unknown page, never a default page. Needs no world: the dialog asks it
    /// before pricing.
    ///
    /// With a world it also answers `symbol_gain` (`print_sheet::symbol_gain`): the overlay magnification that prints
    /// the map's pins, strokes and fixed labels at their on-screen physical size, from the layout `export_print_sheet`
    /// will use (the export's `bake_dims` at `width`, the legend's row count). Absent without a world, never a
    /// stand-in: the dialog then keeps the image export's own gain.
    #[func]
    fn print_sheet_plan(&self, page: GString, landscape: bool) -> VarDictionary {
        let Some((w, h)) = crate::print_sheet::page_mm(&page.to_string(), landscape) else {
            return vdict! { "ok" => false, "error" => format!("unknown page size {page}") };
        };
        let width = crate::print_sheet::ladder_width(w, &BAKE_WIDTHS).unwrap_or(BAKE_WIDTHS[0]);
        let mut d = vdict! { "ok" => true, "width" => width, "page_mm" => &varray![w, h] };
        if let Some(legend) = self.print_sheet_legend() {
            let (iw, ih) = render::bake_dims(width as usize, self.gw.max(0) as usize, self.gh.max(0) as usize);
            if let Ok(l) = crate::print_sheet::layout((w, h), (iw as u32, ih as u32), legend.len()) {
                d.set("symbol_gain", crate::print_sheet::symbol_gain(iw as u32, l.mw));
                d.set("map_mm", &varray![l.mw, l.mh]);
            }
        }
        d
    }

    /// Writes the print sheet PDF at `pdf_path` around `jpeg_path` (the JPEG the
    /// dialog just exported through `ExportOverlay.run`, embedded unchanged).
    /// `opts`: `page`, `landscape`, `date` (the shell's local date; this crate
    /// has no clock), `margin_px` (the export's plate-frame margin, Ruling LA
    /// (a), so the scale is measured across the map alone; absent is none). The title is the world's generated name, else its seed;
    /// the scale comes from `map_width_km`; the legend is the Biomes view's rows
    /// (`sample_bridge::legend_with("bclass", ...)`, the user's biome colours)
    /// **filtered to the classes this world has**, so it names no colour the
    /// map cannot contain. Returns `{ok, path, bytes, page_mm, image_px,
    /// map_mm, scale_denominator, bar_km, dpi}` or `{ok: false, error}`, a
    /// wrong-typed `page`, `landscape` or `date` included. Never
    /// deletes `jpeg_path`: the caller owns its temporary file.
    #[func]
    fn export_print_sheet(&self, jpeg_path: GString, pdf_path: GString, opts: VarDictionary) -> VarDictionary {
        let fail = |e: String| vdict! { "ok" => false, "error" => e };
        // FX-06: `Variant::to` panicked here on a wrong-typed option. Refused by name and logged (the module's own `fail`,
        // not the closure above); an absent option still reads as before.
        let wrong = |e: String| self::fail(format!("export_print_sheet: {e}"));
        let page = match opt_string(&opts, "page") {
            Ok(p) => p.unwrap_or_default(),
            Err(e) => return wrong(e),
        };
        let landscape = match opt_of::<bool>(&opts, "landscape", "a bool") {
            Ok(l) => l.unwrap_or(false),
            Err(e) => return wrong(e),
        };
        let Some(page_mm) = crate::print_sheet::page_mm(&page, landscape) else {
            return fail(format!("unknown page size {page:?}"));
        };
        let Some(legend) = self.print_sheet_legend() else { return fail("no world yet".into()) };
        let name = self.world_name.clone().unwrap_or_default();
        let title = if name.is_empty() { format!("World {}", self.seed) } else { name };
        let date = match opt_string(&opts, "date") {
            Ok(d) => d.unwrap_or_default(),
            Err(e) => return wrong(e),
        };
        let subtitle = if date.is_empty() { format!("seed {}", self.seed) } else { format!("{date} · seed {}", self.seed) };
        let jpeg = match std::fs::read(jpeg_path.to_string()) {
            Ok(b) => b,
            Err(e) => return fail(format!("cannot read the map picture {jpeg_path}: {e}")),
        };
        let sheet = crate::print_sheet::Sheet {
            page_mm,
            title: &title,
            subtitle: &subtitle,
            map_width_km: self.map_width_km,
            // Ruling LA (a): the export's own frame margin, which the shell passes
            // from the export's result; absent (a caller from before the frame
            // moved outside) is no frame.
            frame_px: opts.get("margin_px").map_or(0, |v| v.try_to::<i64>().unwrap_or(0).clamp(0, u32::MAX as i64) as u32),
            world: self.world,
            legend_title: "Biomes",
            legend: &legend,
        };
        let out = match crate::print_sheet::build(&jpeg, &sheet) {
            Ok(o) => o,
            Err(e) => return fail(e),
        };
        if let Err(e) = cartalith_io::write_atomic(std::path::Path::new(&pdf_path.to_string()), &out.pdf) {
            return fail(format!("cannot write {pdf_path}: {e}"));
        }
        vdict! {
            "ok" => true,
            "path" => &pdf_path,
            "bytes" => out.pdf.len() as i64,
            "page_mm" => &varray![page_mm.0, page_mm.1],
            "image_px" => &varray![out.image_px.0 as i64, out.image_px.1 as i64],
            "map_mm" => &varray![out.map_mm.0, out.map_mm.1],
            "scale_denominator" => out.scale_denominator,
            "bar_km" => out.bar_km,
            "dpi" => out.dpi,
        }
    }

    /// What an export at `width` would produce, without producing it —
    /// `bakeDims`, the peak memory the run would hold, and the size of the
    /// file it would leave. Lets the UI show "8192 x 5244 · 943 MB peak ·
    /// ~28 MB file" before the user commits to it, which at 8K is a number
    /// worth seeing first and at 32K is the difference between a considered
    /// decision and a lost afternoon.
    ///
    /// # The file size is ruling 26's instruction, not a nicety
    ///
    /// *"We should just inform the user of the expected file size."* It comes
    /// from [`estimate_file_bytes`], whose doc carries the measured exports it
    /// was fitted to (three grids, widths 2048 to 16384, one 32K check).
    /// **`peak_bytes` and `file_bytes` are the same order of magnitude at 8K and
    /// more than an order apart at 32K** (943 MB against ~40 MB; 15 GB against
    /// ~530 MB), so the user needs both and neither stands in for the other.
    ///
    /// # The plate frame (Ruling LA (a))
    ///
    /// `width`/`height` are the **map's**, as in [`Self::export_image`]'s
    /// result; `margin_px` is the plate frame's margin on each side (`0` when
    /// the look draws none), and `pixels`, `peak_bytes` and `file_bytes` price
    /// the framed file, `(width + 2 margin_px) x (height + 2 margin_px)`.
    ///
    /// `heightmap_peak_bytes` prices the *other* button at the same width —
    /// [`WorldGen::export_heightmap_png`], which shares this ladder and costs
    /// about a sixth as much. There is deliberately **no** `heightmap_file_
    /// bytes`: a 16-bit height field compresses nothing like a colour raster
    /// (0.166 B/px at 8K falling to 0.021 at 32K, against 0.654 and 0.311),
    /// two points are not a model, and an invented one would be a fake value
    /// in the one field a user would read as a promise.
    ///
    /// # Two keys are omitted rather than faked
    ///
    /// `memory_available` and `affordable` are present only when the platform
    /// actually reports a budget — see [`memory_available`]. A `0` there would
    /// read as "no memory" and a `-1` as a size, and callers use `has()`.
    ///
    /// This does **not** consult `BAKE_WIDTHS`: it answers for any width, so a
    /// UI can price a size before offering it.
    ///
    /// Empty `Dictionary` before any `generate()`/`load_save()`.
    ///
    /// # The banded export's figures (`EXPORT_SCOPE.md` §7 E3)
    ///
    /// `bands`, `band_rows`, `apron_rows` and `band_peak_bytes` describe
    /// [`Self::export_image`], which renders through E1's band plan: the
    /// number of bands, output rows per band (the last may be shorter), the
    /// context rows rendered each side, and the peak of the tallest band.
    /// `peak_bytes`/`affordable` still describe `export_raster_png`, which is
    /// monolithic and unchanged; `band_affordable` is the banded twin. Under
    /// the session's appearance — [`Self::export_image_estimate`] prices a
    /// style override, whose local-contrast radius can move the apron.
    #[func]
    fn export_raster_estimate(&self, width: i64) -> VarDictionary {
        self.export_estimate(width, &self.appearance(), StreamFormat::Png)
    }

    /// [`Self::export_raster_estimate`] for a whole options dictionary (see
    /// `export_options::ExportOptions`): the same keys, computed under the
    /// options' style, plus `ok`, `format`, `color_space` (ET-E1), and `overlays_pending` — the
    /// requested content only E4's overlay session could draw, present only
    /// when non-empty, since [`Self::export_image`] refuses those. No
    /// `file_bytes` for `bigtiff`: there is no measured model for it. For
    /// `jpeg` (E5): `quality`, and `file_bytes` from
    /// [`estimate_jpeg_file_bytes`], plus `file_bytes_extrapolated: true` when
    /// the width is outside the sizes that model was measured at.
    ///
    /// `{ok: false, error}` for options `export_image` would refuse to parse.
    /// Answers for any width, as the width-only estimate does.
    #[func]
    fn export_image_estimate(&self, opts: VarDictionary) -> VarDictionary {
        let o = match export_options_from(&opts) {
            Ok(o) => o,
            Err(e) => return fail(e),
        };
        let mut out = self.export_estimate(o.width, &self.export_appearance(&o.style), o.format);
        if out.is_empty() {
            return fail("no world to export -- generate or load one first");
        }
        out.set("ok", true);
        out.set("format", export_options::format_name(o.format));
        out = with_quality(out, o.format);
        out.set("color_space", o.color_space.name());
        let pending = o.content.overlays();
        if !pending.is_empty() {
            let names: PackedStringArray = pending.iter().map(|s| GString::from(*s)).collect();
            out.set("overlays_pending", &names);
        }
        out
    }

    /// Render the world to one image file through the banded renderer (E1)
    /// and the streaming writer (E2), as `opts` describes
    /// (`export_options::ExportOptions`). `path` is a real OS path, as for
    /// `export_raster_png`.
    ///
    /// **Same pixels as `export_raster_png` under the same appearance**, at
    /// every width: E1 proved banded equals monolithic byte for byte, and a
    /// width at or below `UNGATED_MAX_WIDTH` is one band with no apron. The
    /// style override renders under a composed copy of the appearance and
    /// leaves the session's untouched (`&self`).
    ///
    /// Refuses — before rendering — an overlay in the content set (those go
    /// through [`Self::export_session_begin`]), a width off the ladder, and a band peak the device cannot hold.
    /// Synchronous and long, like `export_raster_png`: call it from a thread.
    ///
    /// `color_space` (ET-E1, default `"sRGB"`): `"Display P3"` re-encodes the
    /// pixels with the screen's own P3 stage and embeds a Display P3 profile;
    /// PNG or JPEG (E5: as APP2 segments), never BigTIFF.
    ///
    /// `format: "jpeg"` (E5) writes a baseline 4:4:4 JPEG at `quality`
    /// (1..=100, default 90; refused on PNG/BigTIFF), and the result then
    /// carries `quality` too.
    ///
    /// Returns `{ok, path, width, height, margin_px, format, color_space, bytes,
    /// bands, ms}` (plus `quality` for a JPEG), or `{ok: false, error}`.
    /// `width`/`height` are the **map's**; under a look with a plate frame the
    /// file is `margin_px` wider on each side (Ruling LA (a),
    /// `render::PlateFrame`), map pixels unchanged.
    #[func]
    fn export_image(&self, path: GString, opts: VarDictionary) -> VarDictionary {
        let started = std::time::Instant::now();
        let PreparedExport { o, path, w, h, a, plan } = match self.prepare_export(&path, &opts, false) {
            Ok(p) => p,
            Err(e) => return fail(e),
        };
        let margin = render::PlateFrame::for_export(&a, self.gw.max(0) as usize, self.gh.max(0) as usize, w, h, o.color_space).map_or(0, |f| f.margin());
        let Some(result) = self.export_render_with(a, o.content.rivers, o.content.colour_paint, |ctx, bf, rivers| export_stream::export_banded(ctx, bf, rivers, &plan, o.format, o.color_space, &path)) else {
            return fail("could not assemble the render context");
        };
        match result {
            Ok(bytes) => with_quality(dict! {
                "ok" => true,
                "path" => path.display().to_string().as_str(),
                "width" => w as i64,
                "height" => h as i64,
                "margin_px" => margin as i64,
                "format" => export_options::format_name(o.format),
                "color_space" => o.color_space.name(),
                "bytes" => bytes as i64,
                "bands" => plan.band_count() as i64,
                "ms" => started.elapsed().as_secs_f64() * 1000.0,
            }, o.format),
            Err(e) => fail(e),
        }
    }

    /// Open an **export overlay session** (`EXPORT_SCOPE.md` §7 E4): the
    /// same options and the same refusals as [`Self::export_image`], except
    /// that overlays in the content set are accepted — drawing them is what
    /// the session is for.
    ///
    /// Takes a snapshot of the world (an `ExportSnapshot`) and opens the file.
    /// The caller then renders the overlay tile by tile and hands each one to
    /// [`Self::export_session_submit_tile`], band by band in order; every band
    /// must be covered exactly once. Edits to the world after this call do not
    /// reach the export.
    ///
    /// Returns `{ok, path, width, height, margin_px, format, color_space, bands,
    /// band_rows, apron_rows}` (`width`/`height` the map's, which the tiles are
    /// placed in; the frame's `margin_px` is written around it, Ruling LA (a)) — band `i` is output rows `i·band_rows ..
    /// min((i+1)·band_rows, height)` — or `{ok: false, error}`, including
    /// when a session is already open.
    #[func]
    fn export_session_begin(&mut self, path: GString, opts: VarDictionary) -> VarDictionary {
        if self.export_session.is_open() {
            return fail("an export session is already open -- finish or abort it first");
        }
        let p = match self.prepare_export(&path, &opts, true) {
            Ok(p) => p,
            Err(e) => return fail(e),
        };
        // Ruling LA (a): the plate frame around the map, under the export's own look.
        let frame = render::PlateFrame::for_export(&p.a, self.gw.max(0) as usize, self.gh.max(0) as usize, p.w, p.h, p.o.color_space);
        let margin = frame.as_ref().map_or(0, |f| f.margin());
        let Some((inputs, geom, fans)) = self.export_snapshot_inputs(p.a, p.o.content.rivers, p.o.content.colour_paint) else {
            return fail("could not snapshot the world for export");
        };
        // The build runs on the session's feed thread (E4 batch D, Ruling AZ:
        // it was 695 ms of main-thread time here on a 2048 x 1311 world); a
        // build that fails surfaces as band 0's error at the first poll.
        let build: export_session::SnapshotBuild = Box::new(move || export_session::ExportSnapshot::build(inputs, geom, fans).map(std::sync::Arc::new));
        if let Err(e) = self.export_session.begin_framed(build, p.plan, p.o.format, p.o.color_space, &p.path, frame) {
            return fail(e);
        }
        with_quality(dict! {
            "ok" => true,
            "path" => p.path.display().to_string().as_str(),
            "width" => p.w as i64,
            "height" => p.h as i64,
            "margin_px" => margin as i64,
            "format" => export_options::format_name(p.o.format),
            "color_space" => p.o.color_space.name(),
            "bands" => p.plan.band_count() as i64,
            "band_rows" => p.plan.rows_per_band as i64,
            "apron_rows" => p.plan.apron as i64,
        }, p.o.format)
    }

    /// One overlay tile for the open session: `rgba` is `w·h·4` bytes of
    /// **premultiplied** RGBA8 (a `transparent_bg` `SubViewport`'s readback),
    /// placed at image pixel `(x, y)` inside band `band`. Composited over the
    /// terrain as `o + t·(255 − a)/255`.
    ///
    /// Refused — and the session aborted, its partial file removed — for a
    /// band out of order, a tile outside its band, a wrong byte count or an
    /// overlap. Returns `{ok, band_complete, next_band}`.
    ///
    /// A band's first tile takes its terrain from the session's terrain thread;
    /// submitted before [`Self::export_session_poll`] reported `band_ready`, it
    /// waits on the main thread for that band's render (correct, but a freeze).
    #[func]
    fn export_session_submit_tile(&mut self, band: i64, x: i64, y: i64, w: i64, h: i64, rgba: PackedByteArray) -> VarDictionary {
        match self.export_session.submit_tile(band, x, y, w, h, rgba.as_slice()) {
            Ok(t) => dict! { "ok" => true, "band_complete" => t.band_complete, "next_band" => t.next_band as i64 },
            Err(e) => fail(e),
        }
    }

    /// Close the open session's file, **waiting** for the writer. Refused
    /// (session aborted, file removed) if any band is not fully covered.
    /// Returns `{ok, path, width, height, margin_px, format, color_space, bytes,
    /// bands, ms}`, as `export_image` does. The wait is the encoder's last band --
    /// ~270 ms at 4096 px on the dev desktop (`_exportoverlay_probe.gd` §8) --
    /// so the shell's driver uses [`Self::export_session_close`] instead.
    #[func]
    fn export_session_finish(&mut self) -> VarDictionary {
        match self.export_session.finish() {
            Ok(d) => session_done_dict(&d),
            Err(e) => fail(e),
        }
    }

    /// Close the session's file **without waiting** (E4 batch D, Ruling AZ):
    /// the first call hands the file to a closer thread, and every call answers
    /// `{ok: true, pending: true}` until the file is complete, then once with
    /// [`Self::export_session_finish`]'s dictionary. `{ok: false, error}` --
    /// the file removed -- when a band is missing or the write failed; with no
    /// session open or closing, `{ok: false, error}` and no side effect. Call
    /// it once a frame until `pending` is gone.
    #[func]
    fn export_session_close(&mut self) -> VarDictionary {
        match self.export_session.close() {
            Ok(Some(d)) => session_done_dict(&d),
            Ok(None) => dict! { "ok" => true, "pending" => true },
            Err(e) => fail(e),
        }
    }

    /// Abandon the open session and remove its partial file. `{ok: true}`, or
    /// `{ok: false, error}` when no session is open.
    #[func]
    fn export_session_abort(&mut self) -> VarDictionary {
        match self.export_session.abort() {
            Ok(()) => dict! { "ok" => true },
            Err(e) => fail(e),
        }
    }

    /// `"idle"`, `"open"`, `"finished"` or `"aborted"`.
    #[func]
    fn export_session_state(&self) -> GString {
        GString::from(self.export_session.state_name())
    }

    /// The open session's progress, without blocking (E4 batch D, Ruling AZ:
    /// no UI freeze): `{ok, next_band, bands, band_ready}`. The terrain of
    /// every band is rendered ahead on its own thread from `begin`
    /// (`export_session::BandFeed`); `band_ready` says band `next_band`'s has
    /// arrived, so its tiles can be submitted without the submit waiting on a
    /// render. Call it once a frame and submit a band's tiles only when it is
    /// true. `{ok: false, error}` with no session open, or -- the session then
    /// aborted and its file removed -- when the terrain thread failed.
    #[func]
    fn export_session_poll(&mut self) -> VarDictionary {
        match self.export_session.poll() {
            Ok(p) => dict! {
                "ok" => true,
                "next_band" => p.next_band as i64,
                "bands" => p.bands as i64,
                "band_ready" => p.band_ready,
            },
            Err(e) => fail(e),
        }
    }

    /// `bakeSingle(W)` / `bakeTiled(W)` (reference lines 11975 / 11982) —
    /// render the world at `width` px across and write it to disk.
    ///
    /// `path` is a **real OS path**, not a Godot `res://`/`user://` one; call
    /// `ProjectSettings.globalize_path()` first if in doubt. With
    /// `tiled == false` it names the `.png` to write. With `tiled == true` it
    /// names a **directory**, which receives `tile_{row}_{col}.png` for each
    /// 1024 px tile plus `index.json`, the same manifest
    /// `cartalith_io::build_tile_manifest` writes for the region export
    /// (which is what the reference's own `bakeTiled` calls too).
    ///
    /// # Tiled and single are the same pixels
    ///
    /// The raster is rendered **once** either way and only the file layout
    /// differs, so ticking `bakeTiles` cannot change what the map looks like.
    /// That is a deliberate departure from the reference, which re-renders
    /// per tile because a browser canvas has a hard area cap (~16.7 MP on
    /// iOS Safari, which its own `canvasWorks` probe exists to detect) — a
    /// constraint no native build has. Rendering once is also strictly less
    /// work and removes any chance of a seam.
    ///
    /// # Progress and blocking
    ///
    /// Synchronous, and long: **3.9 s at 8K, 15.7 s at 16K, 69.2 s at 32K**,
    /// measured on a `2048 x 1311` world under `[profile.dev]`'s `opt-level =
    /// 1`. Call it from a GDScript `Thread`, or accept a frozen frame for over
    /// a minute. The reference's own
    /// `onP` callback and `await microtask()` yields are browser event-loop
    /// concerns with no equivalent here (the same note
    /// `cartalith_engine::region_export` makes about `exportRegionTiles`).
    ///
    /// Returns `{ok, path, width, height, files, bytes, ms}`, or
    /// `{ok: false, error}`.
    /// Write the height field as a **16-bit grayscale PNG** — the one format
    /// this app could read and could not write.
    ///
    /// `cartalith_engine::import::decode_heightmap` has accepted a heightmap
    /// PNG since Phase 1, and nothing anywhere produced one: the only
    /// elevation this port emitted was RG16 *inside* a region tile
    /// (`region_export_tiles`), and the channel atlas has no elevation
    /// channel at all. An app that reads a format it cannot write is a
    /// one-way door, and this was never declined — `EXPORT_SCOPE.md` does not
    /// contain the word "heightmap". Found by comparing against Nortantis
    /// 3.18, whose File ▸ Export Heightmap ships the same thing for the same
    /// stated reason ("for use in other applications such as creating a
    /// videogame world").
    ///
    /// **16-bit, not 8.** A height field is continuous, and 8 bits quantises
    /// a world's whole elevation range into 256 steps — terracing the moment
    /// anything downstream takes a gradient.
    ///
    /// **What this does not reflect, stated rather than discovered.** It
    /// writes `WorldState::field`, which is the committed height. An open
    /// Sculpt draft is uncommitted state held by `SculptEditor` and is *not*
    /// in it, so a user mid-stroke exports the world as it was before the
    /// draft. Nortantis ships the same caveat on its own row; the shell
    /// repeats it where the user can see it.
    ///
    /// Sampling is the box filter `render::bake_dims` already implies —
    /// nearest at magnification, area-average at minification — so the export
    /// is the same geometry as the colour raster at the same width, and
    /// re-importing at the grid's own width round-trips.
    ///
    /// Returns `{ok, path, width, height, bytes, ms}` or `{ok: false, error}`.
    #[func]
    fn export_heightmap_png(&self, path: GString, width: i64) -> VarDictionary {
        let started = std::time::Instant::now();
        if !BAKE_WIDTHS.contains(&width) {
            return fail(format!("unsupported export width {width} -- offered: {BAKE_WIDTHS:?}"));
        }
        let path = PathBuf::from(path.to_string());
        if path.as_os_str().is_empty() {
            return fail("no destination path");
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 {
            return fail("no world to export -- generate or load one first");
        }
        let field: &[f32] = match self.source.as_ref() {
            Some(WorldSource::Generated(ws)) => &ws.field,
            Some(WorldSource::Loaded(save)) => &save.fields.heightmap,
            None => return fail("no world to export -- generate or load one first"),
        };
        if field.len() < gw * gh {
            return fail(format!("height field is {} cells, expected {}", field.len(), gw * gh));
        }
        let (w, h) = render::bake_dims(width as usize, gw, gh);
        if w == 0 || h == 0 {
            return fail(format!("degenerate export dimensions {w}x{h}"));
        }
        // Ruling 26's refusal, with this path's own much smaller budget --
        // `HEIGHTMAP_PEAK_BYTES_PER_PIXEL` is 4 against the colour raster's
        // 23, so a heightmap survives a width the picture would be refused at.
        // It shares `BAKE_WIDTHS` with `export_raster_png` and therefore
        // inherited ruling 15's two new sizes; it does not share their cost.
        if let Some(refusal) = refuse_unaffordable(width, (w as u64) * (h as u64) * HEIGHTMAP_PEAK_BYTES_PER_PIXEL) {
            return refusal;
        }

        // Box-filter the grid into the export raster. Same span arithmetic as
        // `cartalith_terrain::infer::heightmap_to_field`, which is what
        // *reads* this format -- so a round trip at the grid's own width is
        // the identity rather than two different resamplers disagreeing.
        let mut gray = vec![0u16; w * h];
        for ty in 0..h {
            let sy0 = ty * gh / h;
            let sy1 = (((ty + 1) * gh).div_ceil(h)).max(sy0 + 1).min(gh);
            for tx in 0..w {
                let sx0 = tx * gw / w;
                let sx1 = (((tx + 1) * gw).div_ceil(w)).max(sx0 + 1).min(gw);
                let (mut acc, mut cnt) = (0f64, 0f64);
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        acc += field[sy * gw + sx] as f64;
                        cnt += 1.0;
                    }
                }
                let v = if cnt > 0.0 { acc / cnt } else { 0.0 };
                gray[ty * w + tx] = (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
            }
        }

        let bytes = match cartalith_assets::raster::encode_png_luma16(w as u32, h as u32, gray) {
            Ok(b) => b,
            Err(e) => return fail(format!("could not encode the heightmap: {e}")),
        };
        if let Some(dir) = path.parent()
            && !dir.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            return fail(format!("could not create {}: {e}", dir.display()));
        }
        if let Err(e) = cartalith_io::write_atomic(&path, &bytes) {
            return fail(format!("could not write {}: {e}", path.display()));
        }

        let mut out = VarDictionary::new();
        out.set("ok", true);
        out.set("path", path.display().to_string());
        out.set("width", w as i64);
        out.set("height", h as i64);
        out.set("bytes", bytes.len() as i64);
        out.set("ms", started.elapsed().as_secs_f64() * 1000.0);
        out
    }

    /// The coloured map as a PNG at one of the ladder widths (`BAKE_WIDTHS`), either
    /// as one file at `path` or, with `tiled`, as a directory of `TILE_SIZE` tiles.
    /// Refuses an unsupported width, an empty path, a missing world and (Ruling 26)
    /// an export whose estimated peak memory is unaffordable, all **before** the
    /// raster is allocated, since an unservable `Vec` aborts the process. Renders
    /// through the same context as the screen (rivers included, local contrast and
    /// grade at the export's own resolution). Returns `{ok, path, width, height,
    /// margin_px, color_space, files, bytes, ms}` or `{ok: false, error}`.
    /// **Ruling LA (a)**: under a look with a plate frame the file is the map
    /// plus `margin_px` of frame on each side (`render::PlateFrame`), map pixels
    /// unchanged; `width` and `height` stay the **map's**.
    ///
    /// `color_space` (ET-E1, optional, default `"sRGB"`; one of
    /// `list_color_spaces()`, case-insensitive) is the **export's** colour
    /// space, the same option `export_image` reads from its dictionary -- not
    /// the monitor setting `set_color_space` holds. `"sRGB"` writes the pixels
    /// this function always wrote, labelled with one `sRGB` chunk; `"Display
    /// P3"` re-encodes them with the screen's own [`render::SRGB_TO_P3`] stage
    /// and embeds a Display P3 profile (`iCCP`) in every file, tiles included.
    /// Optional so the three-argument calls the shell already makes keep
    /// working unchanged; an unknown name is refused before anything renders.
    #[func]
    fn export_raster_png(&self, path: GString, width: i64, tiled: bool, #[opt(default = "sRGB")] color_space: GString) -> VarDictionary {
        let started = std::time::Instant::now();
        let Some(space) = export_options::color_space_from_name(&color_space.to_string()) else {
            return fail(format!("unknown color_space {:?} -- one of {:?}", color_space.to_string(), render::COLOR_SPACES));
        };
        // The label is built before anything renders, so a profile that
        // cannot be built refuses in microseconds rather than after a render.
        if let Err(e) = export_stream::png_colour(space) {
            return fail(e);
        }
        if !BAKE_WIDTHS.contains(&width) {
            return fail(format!("unsupported export width {width} -- offered: {BAKE_WIDTHS:?}"));
        }
        let path = PathBuf::from(path.to_string());
        if path.as_os_str().is_empty() {
            return fail("no destination path");
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 || self.source.is_none() {
            return fail("no world to export -- generate or load one first");
        }
        let (w, h) = render::bake_dims(width as usize, gw, gh);
        if w == 0 || h == 0 {
            return fail(format!("degenerate export dimensions {w}x{h}"));
        }
        // Ruling 26's refusal. Before `export_render`, because the first thing
        // past this point is `bake_rect`'s `vec![0u8; w * h * 3]` and a `Vec`
        // that cannot be served aborts the process -- taking the editor and any
        // unsaved world with it. Applies to the tiled layout too: `write_tiles`
        // slices a raster that was already rendered whole, so it costs the same
        // peak and gets the same answer.
        if let Some(refusal) = refuse_unaffordable(width, (w as u64) * (h as u64) * PEAK_BYTES_PER_PIXEL) {
            return refusal;
        }

        let world = self.world;
        // The rivers come with the context (`export_render`, RV-5): the
        // vector network the screen strokes, or a loaded save's flag. Without
        // them the export is a map of a world with no rivers in it.
        let Some(mut bytes) = self.export_render(|ctx, bf, rivers| {
            // Milestone 5's local-contrast pass, at the *export's* own
            // resolution rather than the grid's. Its radius is a fraction of
            // the raster width, so passing `w`/`h` here keeps the boosted
            // band at the same **world** scale it has on screen — the whole
            // point of that stage being keyed to a fraction and not to a
            // pixel count. It is on at `default()` (0.55), so skipping it
            // would ship a visibly flatter export than the map it came from.
            //
            // And the grade, in the same slot it occupies on screen: after
            // local contrast, over the finished terrain image. Without it an
            // export of a graded look would ship the ungraded picture.
            // The grade's four field-influence weights, sampled from the grid
            // into the export's own raster -- without this the on-screen and
            // exported pictures would disagree wherever a weight is set.
            //
            // Both as the screen's own single pass (Ruling AN), in the
            // export's colour space -- `color_space`, never the monitor's
            // (module doc). All of it in `render::bake_and_finish`, which also
            // measures the local contrast before the rivers go in, as the
            // screen does.
            let inf = render::build_grade_influence(ctx, w, h);
            render::bake_and_finish(ctx, bf, rivers, w, h, &inf, space)
        }) else {
            return fail("could not assemble the render context");
        };

        // Ruling LA (a): the picture is the map plus the plate frame's margin
        // on each side, map pixels unchanged. Padded after the finishing pass,
        // whose blur buffers are gone by now, so the copy (6 B/px at its peak)
        // stays under the `PEAK_BYTES_PER_PIXEL` the gate above budgeted.
        let frame = render::PlateFrame::for_export(&self.appearance(), gw, gh, w, h, space);
        let margin = frame.as_ref().map_or(0, |f| f.margin());
        let (iw, ih) = frame.as_ref().map_or((w, h), |f| f.size());
        if let Some(f) = frame {
            bytes = f.pad_image(&bytes);
        }
        let seed = self.seed as i32;
        let result = if tiled {
            write_tiles(&path, &mut bytes, iw, ih, seed, world, space)
        } else {
            encode_picture_png(iw, ih, std::mem::take(&mut bytes), space).and_then(|png| write_file(&path, &png).map(|()| (vec![path.display().to_string()], png.len() as u64)))
        };

        match result {
            Ok((files, written)) => {
                let names: PackedStringArray = files.iter().map(GString::from).collect();
                dict! {
                    "ok" => true,
                    "path" => path.display().to_string().as_str(),
                    "width" => w as i64,
                    "height" => h as i64,
                    "margin_px" => margin as i64,
                    "color_space" => space.name(),
                    "files" => &names,
                    "bytes" => written as i64,
                    "ms" => started.elapsed().as_secs_f64() * 1000.0,
                }
            }
            Err(e) => fail(e),
        }
    }

    /// One square crop of the live renderer around a grid cell —
    /// `MARKDOWN_VAULT_INTEGRATION.md` §21's map snapshot
    /// (`MARKDOWN_VAULT_SCOPE.md` milestone 2).
    ///
    /// §21's requirement is *"V1 shall reuse Cartalith's current renderer …
    /// there is no separate export renderer in V1"*, and this obeys it
    /// literally: the same [`render::bake_rect`] over the same
    /// [`BakeFields`], with the same river-channel mask
    /// `export_raster_png` picks, differing only in the window asked for.
    ///
    /// # How a radius becomes a crop
    ///
    /// [`render::bake_rect`] already takes one — `(x0, y0, w, h)` inside a
    /// virtual `out_w × out_h` image — and samples the grid at
    /// `pixel * (gw - 1) / (out_w - 1)`. So a zoom is a *choice of `out_w`*
    /// and nothing else: to put `2·radius + 1` cells across `size` pixels,
    /// the virtual image is `(gw - 1) · size / span + 1` wide, and only the
    /// `size × size` window around the entity is ever rasterised. Nothing at
    /// the full virtual size is allocated — which is the whole reason this is
    /// a crop and not a render-then-crop, since an immediate view of a 1024²
    /// world implies a virtual image around 8 000 px on a side.
    ///
    /// The window is **clamped into the world**, not centred at any cost: a
    /// coastal town half a radius from the edge gets a full-size picture that
    /// is off-centre rather than a black margin. The centre actually used
    /// comes back in `center_x`/`center_y` so a caller can say so.
    ///
    /// # Two post passes, and why only one of them runs
    ///
    /// The **colour grade** runs, sampled over this crop's own window (see
    /// below) — it is a global look, and an ungraded snapshot beside a graded
    /// map is visibly a different picture of the same place.
    ///
    /// [`render::apply_local_contrast`] deliberately does **not**.  Its
    /// radius is `local_contrast_radius_frac` of the raster's *width*, which
    /// on screen is the whole world. A crop has no honest width to key that
    /// to: keyed to the crop's own `size` the boosted band lands at a few
    /// cells instead of a few dozen, and keyed to the virtual `out_w` it
    /// exceeds the crop and is capped back to a flat global pass by that
    /// function's own `gh / 4` limit. Both answers are wrong in a different
    /// direction, so the snapshot ships the material render with the grade
    /// over it and this comment instead of a plausible-looking third answer.
    ///
    /// Returns `{ok, error, path, width, height, bytes, ms, center_x,
    /// center_y, cells_across}`.
    #[func]
    pub(crate) fn export_snapshot_png(&self, path: GString, cx: i64, cy: i64, radius: i64, size: i64) -> VarDictionary {
        let started = std::time::Instant::now();
        let path = PathBuf::from(path.to_string());
        if path.as_os_str().is_empty() {
            return fail("no destination path");
        }
        // Bounded rather than rounded, the same call `export_raster_widths`
        // makes: a caller asking for a 5 px snapshot has a bug, and handing
        // them 64 would hide it.
        if !(64..=2048).contains(&size) {
            return fail(format!("snapshot size {size} is outside 64..2048 px"));
        }
        if radius < 1 {
            return fail(format!("snapshot radius {radius} is not a number of cells"));
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        // `bake_rect`'s own sampler divides by `gw - 1`, so a one-cell axis
        // is not a world it can crop.
        if gw < 2 || gh < 2 || self.source.is_none() {
            return fail("no world to snapshot -- generate or load one first");
        }
        if cx < 0 || cy < 0 || cx as usize >= gw || cy as usize >= gh {
            return fail(format!("({cx}, {cy}) is outside this {gw}x{gh} world"));
        }

        let size = size as usize;
        let span = (2 * radius + 1) as f64;
        // The virtual image this crop is a window into. `+ 1` because
        // `bake_rect` maps the *last* pixel to the last cell, so `out_w`
        // pixels span `out_w - 1` steps.
        let virt = |g: usize| ((g - 1) as f64 * size as f64 / span).round().max(2.0) as usize + 1;
        let (out_w, out_h) = (virt(gw), virt(gh));
        // The window, clamped so it never leaves the virtual image. `w`/`h`
        // fall below `size` only when the whole world is narrower than the
        // requested view, which is a legitimate outcome for a regional
        // snapshot of a small map.
        let (w, h) = (size.min(out_w), size.min(out_h));
        let place = |c: i64, g: usize, out: usize, win: usize| -> usize {
            let px = c as f64 * (out.max(2) - 1) as f64 / (g - 1) as f64;
            (px - win as f64 / 2.0).round().clamp(0.0, (out - win) as f64) as usize
        };
        let (x0, y0) = (place(cx, gw, out_w, w), place(cy, gh, out_h, h));

        let appearance = self.appearance();
        // The same rivers `export_raster_png` draws, from the same assembly
        // (`export_render`): without them the snapshot is a picture of a place
        // with no rivers in it. No local contrast here (see above), so the
        // vector rivers go straight onto the terrain.
        let Some(bytes) = self.export_render(|ctx, bf, rivers| bake_crop(ctx, bf, rivers, &appearance, (out_w, out_h), (x0, y0), (w, h))) else {
            return fail("could not assemble the render context");
        };

        // ET-E1: an sRGB-labelled PNG (Ruling CB item 1); the crop is in sRGB.
        let png = match encode_picture_png(w, h, bytes, render::ColorSpace::Srgb) {
            Ok(p) => p,
            Err(e) => return fail(e),
        };
        if let Err(e) = write_file(&path, &png) {
            return fail(e);
        }
        dict! {
            "ok" => true,
            "error" => "",
            "path" => path.display().to_string().as_str(),
            "width" => w as i64,
            "height" => h as i64,
            "bytes" => png.len() as i64,
            "ms" => started.elapsed().as_secs_f64() * 1000.0,
            // What was actually drawn, which is not what was asked for
            // whenever the window had to be clamped into the world.
            "center_x" => (x0 + w / 2) as f64 * (gw - 1) as f64 / (out_w.max(2) - 1) as f64,
            "center_y" => (y0 + h / 2) as f64 * (gh - 1) as f64 / (out_h.max(2) - 1) as f64,
            "cells_across" => w as f64 * (gw - 1) as f64 / (out_w.max(2) - 1) as f64,
        }
    }

    /// `layersPreviewChk` (reference line 555, read by `exportZip` at 12452) —
    /// the four human-viewable PNG previews of the `.f32` data layers, written
    /// into `dir/layers/`.
    ///
    /// # The reference's own four, and how each is produced here
    ///
    /// `exportZip` writes them with `layerBytes(mode, debug)` (12301), which
    /// sets `state.mode`/`state.debug`, re-runs `renderNow` and grabs the
    /// canvas at `GW × GH`. This port has no global mode/debug state to swap,
    /// so each is built directly from the pass the reference's own branch
    /// would have taken:
    ///
    /// | file | `layerBytes` call | built here from |
    /// |---|---|---|
    /// | `layers/biome.png` | `('biome', 'off')` | [`render::bake_rect`] at `(gw, gh)` — the whole material path, at exactly the grid's own sample positions |
    /// | `layers/hillshade.png` | `('shade', 'off')` | [`render::hillshade_raster`] — `renderNow`'s `mode === 'shade'` branch |
    /// | `layers/temperature.png` | `('biome', 'temp')` | `sample_bridge::debug_raster("temp")` — `tempColor(tempField[i])`, the reference's own `dbg === 'temp'` branch |
    /// | `layers/rainfall.png` | `('biome', 'rain')` | `sample_bridge::debug_raster("rain")` — `rainColor` over land, `[18, 34, 64]` over water |
    ///
    /// The last two are **whole-image replacements, not overlays**: the
    /// reference blends the debug layer over the base map only when
    /// `state.debugOpacity < 1`, and its default is `1` (line 2260). So the
    /// preview a user gets from the reference at its own defaults is the bare
    /// palette raster, which is what these two are.
    ///
    /// # Written at grid resolution, deliberately
    ///
    /// The reference's are `GW × GH` and these are too. They are a *reference
    /// view of the data layers* — the README line calls them "reference only",
    /// and the `.f32` blobs beside them are the master copies at exactly this
    /// size. Baking them at the map raster's 2K..32K would be four more
    /// full-size renders of data that has one cell per value.
    ///
    /// **Generated worlds only**, the same rule and the same reason as
    /// `export_channel_atlas`: the temperature and rainfall views read
    /// `sample_refs()`, which a loaded save has none of
    /// (`SAVEFILE_COMPAT.md`).
    ///
    /// Returns `{ok, dir, files, bytes, ms, width, height}`.
    #[func]
    fn export_layer_previews(&self, dir: GString) -> VarDictionary {
        let started = std::time::Instant::now();
        let dir = PathBuf::from(dir.to_string());
        if dir.as_os_str().is_empty() {
            return fail("no destination directory");
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 {
            return fail("no world to export -- generate or load one first");
        }
        let Some(refs) = self.sample_refs() else {
            return fail("layer previews need a generated world -- a loaded save carries none of the fields they draw");
        };
        // `debug_raster` answers RGBA8 because that is what a Godot overlay
        // texture wants; a PNG on disk beside three opaque siblings does not
        // need the alpha byte, and the reference's own canvas grab is opaque.
        let drop_alpha = |rgba: Vec<u8>| -> Vec<u8> { rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect() };
        let Some(temperature) = sample_bridge::debug_raster(&refs, "temp").map(drop_alpha) else {
            return fail("the temperature view produced nothing");
        };
        let Some(rainfall) = sample_bridge::debug_raster(&refs, "rain").map(drop_alpha) else {
            return fail("the rainfall view produced nothing");
        };
        // The biome layer is the *rendered map* at grid resolution, so it runs
        // the same three stages `export_raster_png` does and carries the river
        // tint the same way — `layerBytes('biome', 'off')` reaches it through
        // the whole of `renderNow` too.
        // Generated worlds only reach here (`sample_refs()` above), so the
        // rivers are the vector network -- through the same assembly as every
        // other export (`export_render`), because the last time this file held
        // its own copy of that decision it was the copy that went stale.
        let Some((biome, hillshade)) = self.export_render(|ctx, bf, rivers| {
            let inf = render::build_grade_influence(ctx, gw, gh);
            let px = render::bake_and_finish(ctx, bf, rivers, gw, gh, &inf, render::ColorSpace::Srgb);
            (px, render::hillshade_raster(ctx))
        }) else {
            return fail("could not assemble the render context");
        };

        let mut files: Vec<String> = Vec::new();
        let mut bytes = 0u64;
        for (name, raster) in [("biome", biome), ("hillshade", hillshade), ("temperature", temperature), ("rainfall", rainfall)] {
            // ET-E1: sRGB-labelled. All four are pictures in sRGB (the
            // rendered map, the grey relief and two palette views), so the
            // label is true of each; the data itself ships as `.f32`.
            let png = match encode_picture_png(gw, gh, raster, render::ColorSpace::Srgb) {
                Ok(p) => p,
                Err(e) => return fail(format!("layers/{name}.png: {e}")),
            };
            let path = dir.join("layers").join(format!("{name}.png"));
            if let Err(e) = write_file(&path, &png) {
                return fail(e);
            }
            bytes += png.len() as u64;
            files.push(path.display().to_string());
        }

        let names: PackedStringArray = files.iter().map(GString::from).collect();
        dict! {
            "ok" => true,
            "dir" => dir.display().to_string().as_str(),
            "files" => &names,
            "bytes" => bytes as i64,
            "width" => gw as i64,
            "height" => gh as i64,
            "ms" => started.elapsed().as_secs_f64() * 1000.0,
        }
    }

    /// `channelAtlasEntries()` (reference line 12408) — the world's
    /// affordance fields as RGB8 PNGs plus `index.json`, written into `dir`
    /// (a real OS path; the `atlas/` prefix in each entry name becomes a
    /// subdirectory).
    ///
    /// **Generated worlds only.** Every input is a civilisation-layer field
    /// derived from the tectonic substrate, and a loaded save carries none of
    /// it (`SAVEFILE_COMPAT.md`) — the same condition that makes `CivData`
    /// `None` for one. Returns `{ok: false, error}` rather than an atlas of
    /// zeros, on the same rule `channel_atlas::entries` applies to an empty
    /// group: an absent file beats a file of zeros labelled "soil fertility".
    ///
    /// Returns `{ok, dir, files, bytes, ms, width, height}`.
    #[func]
    fn export_channel_atlas(&self, dir: GString) -> VarDictionary {
        let started = std::time::Instant::now();
        let dir = PathBuf::from(dir.to_string());
        if dir.as_os_str().is_empty() {
            return fail("no destination directory");
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 {
            return fail("no world to export -- generate one first");
        }
        let Some(WorldSource::Generated(ws)) = self.source.as_ref() else {
            return fail(&format!("the channel atlas needs the full world: {}", self.full_world_refusal()));
        };

        let grid = (self.gw as usize, self.gh as usize);
        let f = AtlasFields::build(ws, &self.params, grid, (self.world, self.sea_level, self.map_width_km), self.forced_lake_mask(), self.civ.as_ref().is_some_and(|c| c.rock_column));
        let mut groups = vec![ChannelGroup {
            file: "atlas/habitat.png".into(),
            channels: vec![
                Channel { ch: "r", key: "soil_fertility".into(), name: "Soil fertility".into(), src: Some(ChannelSrc::Unit(&f.soil)), manifest: None },
                Channel { ch: "g", key: "water_access".into(), name: "Water access".into(), src: Some(ChannelSrc::Unit(&f.water)), manifest: None },
                Channel { ch: "b", key: "carrying_capacity".into(), name: "Carrying capacity".into(), src: Some(ChannelSrc::Unit(&f.carry)), manifest: None },
            ],
        }];
        groups.push(ChannelGroup {
            file: "atlas/settlement.png".into(),
            channels: vec![Channel { ch: "r", key: "settlement_suitability".into(), name: "Settlement suitability".into(), src: Some(ChannelSrc::Unit(&f.suit)), manifest: None }],
        });
        groups.extend(channel_atlas::resource_groups(&cartalith_civ::RESOURCE_KEYS, &cartalith_civ::RESOURCE_NAMES, |k| f.resources.get(k).map(|v| v.as_slice())));
        groups.push(ChannelGroup {
            file: "atlas/classes.png".into(),
            channels: vec![
                Channel { ch: "r", key: "biome".into(), name: "Biome index".into(), src: Some(ChannelSrc::Index(&f.biome)), manifest: Some("biome_index.json") },
                Channel { ch: "g", key: "lithology".into(), name: "Lithology index".into(), src: Some(ChannelSrc::Index(&f.lithology)), manifest: Some("lithology_index.json") },
                // The reference's own `koppen` channel is `null` unless
                // `state.climate.seasons` built a `koppenField`. This port
                // has no retained Köppen raster at all (the Layers view
                // computes one on demand), so the channel is documented and
                // left at zero exactly as the reference leaves it when the
                // field is absent -- rather than being dropped, which would
                // shift `classes.png`'s meaning silently.
                Channel { ch: "b", key: "koppen".into(), name: "K\u{f6}ppen index".into(), src: None, manifest: Some("koppen_index.json") },
            ],
        });

        let entries = match channel_atlas::entries(&groups, gw, gh, cartalith_engine::APP_VERSION) {
            Ok(e) => e,
            Err(e) => return fail(format!("channel atlas encode failed: {e}")),
        };
        if entries.is_empty() {
            return fail("no channel had any data");
        }
        let mut written = 0u64;
        let mut names = Vec::with_capacity(entries.len());
        for e in &entries {
            let p = dir.join(&e.name);
            if let Err(err) = write_file(&p, &e.data) {
                return fail(err);
            }
            written += e.data.len() as u64;
            names.push(p.display().to_string());
        }
        let files: PackedStringArray = names.iter().map(GString::from).collect();
        dict! {
            "ok" => true,
            "dir" => dir.display().to_string().as_str(),
            "files" => &files,
            "bytes" => written as i64,
            "width" => gw as i64,
            "height" => gh as i64,
            "ms" => started.elapsed().as_secs_f64() * 1000.0,
        }
    }
}

/// The channel atlas' inputs, built the way `compute_civilisation` builds
/// them.
///
/// **Rebuilt rather than retained.** `CivData` keeps the *results* of the
/// civilisation pass (settlements, ways, territory) and deliberately not its
/// intermediate rasters — `MEMORY_OPTIMIZATION_SCOPE.md` measured the
/// fifteen resource fields alone at ~96 MB at 2048², and holding them for
/// the lifetime of a world to serve an export the user runs once would be
/// exactly the trade that document rejected. So this recomputes, on the same
/// reasoning `sample_bridge`'s own debug views recompute theirs.
///
/// The call order and arguments mirror `compute_civilisation`'s so the
/// exported data is the data the civ layer actually scored against — with
/// one stated exception: `SuitabilityCtx`'s `corridor`/`landmass` are
/// supplied here too, unlike the `settle` debug view, which passes `None`
/// for both and says so.
pub struct AtlasFields {
    pub soil: Vec<f32>,
    pub water: Vec<f32>,
    pub carry: Vec<f32>,
    pub suit: Vec<f32>,
    pub biome: Vec<u8>,
    pub lithology: Vec<u8>,
    pub resources: std::collections::HashMap<String, Vec<f32>>,
}

impl AtlasFields {
    /// Recomputes every field the atlas needs from `ws` and the open world's parameters, grid, `(whole world, sea level, width)`
    /// and forced-lake mask (the struct doc says why they are not stored), in `compute_civilisation`'s call order. Its water is that function's too,
    /// forced lakes included (Ruling BO; left out, so exported as land, until 2026-12-22: L-05, Ruling LC item 18). `rock_column` is
    /// [`cartalith_civ::pipeline::CivData::rock_column`]: the rock, soil and resources exported are the ones the towns were placed by.
    pub fn build(
        ws: &cartalith_engine::WorldState,
        p: &cartalith_engine::WorldParams,
        (gw, gh): (usize, usize),
        (world, sea, map_width_km): (bool, f64, f64),
        forced: Option<&[u8]>,
        rock_column: bool,
    ) -> Self {
        let biome_k = p.civ.biome_k;

        // Ruling CC's floor and Ruling BO's forced lakes, as
        // `compute_civilisation` applies them (`render::water_bodies_floored`).
        // Owner Ruling DJ item 2: the maar lakes kept, as the civ layer keeps them.
        // Ruling ET: and the water balance, as the civ layer applies it.
        let wb = render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, sea, world, forced, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature));
        let biome = cartalith_civ::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);
        let soil_slope = cartalith_civ::build_slope_field(&ws.field, gw, gh, world);
        let lithology = cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column);
        let soil = cartalith_civ::build_soil_fertility(&lithology, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);
        let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
        let water = cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea, flow_thresh, world);
        let wetland = if biome_k {
            Some(cartalith_civ::build_wetland_mask(&wb.classification, &ws.field, &ws.rainfall, &soil_slope, sea))
        } else {
            None
        };
        let carry = cartalith_civ::build_carrying_capacity(
            &soil, &water, Some(&biome), &ws.temperature, &ws.field, sea,
            if biome_k { 1.0 } else { 0.0 }, wetland.as_deref(),
        );
        let resources = cartalith_civ::build_resource_potentials(
            &lithology, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome),
            &ws.field, &ws.rainfall, &ws.age_field, gw, gh, sea, Some(&ws.volcanic_field), true, false, world,
        );
        let raw_slope = cartalith_civ::build_raw_slope_field(&ws.field, gw, gh, world);
        let corridors = cartalith_civ::build_route_corridors(&ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea, world, flow_thresh);
        let landmass = cartalith_civ::build_landmass_quality(&ws.field, Some(&carry), gw, gh, sea, world);
        // Ruling N's coastal half: proximity to a real traced OCEAN coastline,
        // not `build_coast_sdf`'s distance to the nearest water of any kind.
        let coast_reach = cartalith_civ::build_coast_reach(
            &cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea),
            &wb.classification,
            gw,
            gh,
        );
        let flood = cartalith_civ::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea);
        // The networks exactly as `compute_civilisation` chooses them: Ruling
        // FF item 5's `civ.map_rivers` for Ruling N's river term, and the map's
        // network for Ruling EX's frontage term (each falling back to the
        // rebuild on a world without one).
        let civ = &p.civ;
        let map_net = if civ.river_front || civ.map_rivers || civ.site_map_terms { cartalith_civ::pipeline::map_river_network(ws, gw, gh) } else { None };
        let (river_order, river_polys) =
            cartalith_civ::pipeline::civ_river_network(ws, gw, gh, sea, world, p.river_density, map_width_km, civ.map_rivers, map_net.as_ref());
        let river_reach = cartalith_civ::build_river_reach(&river_polys, &river_order, gw, gh);
        // Ruling EX's river frontage term, exactly as `compute_civilisation` builds it.
        let river_front = civ.river_front.then(|| {
            let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
                Some((p, o)) => (p, o),
                None => (&river_polys, &river_order),
            };
            cartalith_civ::build_river_front(polys, order, gw, gh, map_width_km * 1000.0 / gw as f64)
        });
        // Finding F36's confluence term, exactly as `compute_civilisation` builds it.
        let confluence = civ.site_map_terms.then(|| {
            let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
                Some((p, o)) => (p, o),
                None => (&river_polys, &river_order),
            };
            cartalith_civ::build_river_confluence(polys, order, gw, gh)
        });
        let ctx = cartalith_civ::SuitabilityCtx {
            water_bodies: Some(&wb.classification),
            corridor: Some(&corridors),
            landmass: Some(&landmass.quality),
            flow: Some(&ws.flow_discharge),
            river_reach: Some(&river_reach),
            coast_reach: Some(&coast_reach),
            river_front: river_front.as_deref(),
            confluence: confluence.as_deref(),
            resources: Some(&resources),
            rain: Some(&ws.rainfall),
            flood: Some(&flood),
            slope_raw: Some(&raw_slope),
            flow_thresh,
        };
        let suit = cartalith_civ::build_settlement_suitability(&soil, &water, &carry, &ws.field, &soil_slope, gw, gh, sea, Some(&ctx));

        // `cartalith_civ`'s own `resource_field_all` is private, and its
        // doc comment says why it stays that way -- so the mapping from
        // `RESOURCE_KEYS` to `ResourcePotentials`' fields is spelled out
        // here, in the key order the atlas' file grouping depends on. The
        // `_` arm is unreachable for the const array above and returns an
        // empty field rather than panicking: this runs behind a `#[func]`,
        // where a panic takes the whole Godot process down
        // (`cartalith-rust-conventions`).
        let r = resources;
        let mut map = std::collections::HashMap::with_capacity(cartalith_civ::RESOURCE_KEYS.len());
        for k in cartalith_civ::RESOURCE_KEYS {
            let v = match k {
                "copper" => &r.copper,
                "tin" => &r.tin,
                "iron" => &r.iron,
                "gold" => &r.gold,
                "salt" => &r.salt,
                "timber" => &r.timber,
                "lead" => &r.lead,
                "silver" => &r.silver,
                "clay" => &r.clay,
                "buildstone" => &r.buildstone,
                "flint" => &r.flint,
                "obsidian" => &r.obsidian,
                "gems" => &r.gems,
                "sulfur" => &r.sulfur,
                "alum" => &r.alum,
                _ => continue,
            };
            map.insert(k.to_string(), v.clone());
        }
        AtlasFields { soil, water, carry, suit, biome, lithology, resources: map }
    }
}

/// The channel atlas' inputs, on a small generated world.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: OG-11a's L-05. A lake the user forced is a lake in the exported atlas, in the channels that read the water,
    /// and forcing it moves no other cell's biome.
    #[test]
    fn a_forced_lake_is_water_in_the_channel_atlas() {
        let p = cartalith_engine::WorldParams::defaults(96, 64, 24601);
        let ws = cartalith_engine::generate_terrain(&p);
        let atlas = |forced: Option<&[u8]>| AtlasFields::build(&ws, &p, (p.gw, p.gh), (p.world, ws.sea_level, p.map_width_km), forced, false);
        let plain = atlas(None);
        // A block of dry land: the first 4 x 4 one the generated map has.
        let lake = cartalith_civ::build_biome_raster(&[2], &[10.0], &[0.5])[0];
        let at = |x: usize, y: usize| (0..16).map(move |k| (y + k / 4) * 96 + x + k % 4);
        let dry = |i: usize| f64::from(ws.field[i]) >= ws.sea_level && plain.biome[i] != lake;
        let (x, y) = (0..60).flat_map(|y| (0..92).map(move |x| (x, y))).find(|&(x, y)| at(x, y).all(dry)).expect("dry land");
        let mut mask = vec![0u8; 96 * 64];
        at(x, y).for_each(|i| mask[i] = 1);
        let forced = atlas(Some(&mask));
        assert!(at(x, y).all(|i| forced.biome[i] == lake), "every forced cell is lake");
        assert!((0..mask.len()).filter(|&i| mask[i] == 0).all(|i| forced.biome[i] == plain.biome[i]), "and no other cell moved");
        assert!(at(x, y).any(|i| plain.suit[i] > 0.0) && at(x, y).all(|i| forced.suit[i] == 0.0), "nobody settles in it");
    }
}

/// **An export never reads the session's look**, read off this file's own source: the methods below are `WorldGen`'s, which
/// no unit test can build. The tests of the decision itself (`export_river_inputs`, on a fake world) stand beside it in
/// `export_raster_core::own_look_tests`.
#[cfg(test)]
mod own_look_tests {
    /// The text between `from` and the first `to` after it in this file's own
    /// source. Panics if either marker is missing, so a renamed function turns
    /// the guard below red instead of letting it pass over nothing.
    fn region(from: &str, to: &str) -> &'static str {
        const SRC: &str = include_str!("export_raster.rs");
        let a = SRC.find(from).unwrap_or_else(|| panic!("marker {from:?} not found: update this guard"));
        let b = a + SRC[a..].find(to).unwrap_or_else(|| panic!("marker {to:?} not found after {from:?}: update this guard"));
        &SRC[a..b]
    }

    /// Protects: **a structural guard, not a behavioural test.** The two
    /// methods that take an export's own look as a parameter
    /// (`export_render_with`, `export_snapshot_inputs`) and the `WorldGen`
    /// delegation impl of `ExportRiverSource` (which must forward the look it
    /// is handed) must never re-read the
    /// session's look inside their bodies: the fake-world tests
    /// (`export_raster_core::own_look_tests`) cannot see a call site that hands the decision the wrong look, because the
    /// wrong look is the session's, which a unit test cannot construct. It
    /// reads this file's source, so it fails on the call the swap would need,
    /// and on a renamed method (the markers must be found). The end-to-end
    /// leg is `_riverzoom_probe.gd --vx` (since deleted).
    ///
    /// Also: `fans_under` handing on `export_river_fans(a)`. Text is the only
    /// sight of it: a look that draws fans also paints, and a painted export
    /// takes its fans from `river_paint_source`, so no file shows this answer.
    #[test]
    fn the_export_methods_never_reread_the_sessions_look() {
        let needle = ["self", ".appearance", "()"].concat();
        for (name, body) in [
            ("export_render_with", region("fn export_render_with<T>(", "fn export_appearance(")),
            ("export_snapshot_inputs", region("fn export_snapshot_inputs(&self", "#[godot_api(secondary)]")),
            ("the WorldGen ExportRiverSource impl", region("impl ExportRiverSource for WorldGen {", "fn fail(")),
        ] {
            assert!(body.len() > 150, "{name}: the region is suspiciously short ({} bytes)", body.len());
            assert!(!body.contains(&needle), "{name} reads the session's look; it must use the look it was given");
        }
        let delegation = region("impl ExportRiverSource for WorldGen {", "fn fail(");
        assert!(delegation.lines().any(|l| l.trim() == "self.export_river_fans(a)"), "fans_under no longer hands on the live delta fans");
    }
}

impl WorldGen {
    /// The print sheet's legend: the Biomes view's rows (`sample_bridge::legend_with("bclass", ...)`, the user's biome
    /// colours) **filtered to the classes this world has** (`build_cart_biome`, by `sample_bridge`'s own `bclass`
    /// mapping, 0 -> the last row), so it names no colour the map cannot contain. `None` before a world exists.
    fn print_sheet_legend(&self) -> Option<Vec<(u8, u8, u8, String)>> {
        let f = self.sample_refs()?;
        let mut present = [false; 15];
        if let Some(wb) = f.water_bodies {
            let cb = cartalith_civ::build_cart_biome(f.field, wb, f.temperature, f.rainfall, f.gw, f.gh, f.world, f.sea_level);
            for &b in &cb {
                present[(if b == 0 { 15 } else { b as usize } - 1).min(14)] = true;
            }
        }
        Some(
            sample_bridge::legend_with("bclass", &self.appearance().biome_cols)
                .into_iter()
                .enumerate()
                .filter(|(k, _)| present[*k])
                .map(|(_, row)| row)
                .collect(),
        )
    }
}
