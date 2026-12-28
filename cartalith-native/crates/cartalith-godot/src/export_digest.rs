//! **GT-export: byte digests of every file the export paths write** (`REFACTOR_PLAN.md` §2 GT-export, §3.1 G0-g,
//! 2026-12-21). The refactor moves `render.rs`, `export_session.rs`, `export_stream.rs`, `export_options.rs`, the
//! band export and `river_stroke`'s geometry between crates (T3-0, T3-a, T3-d); this is the record that says the
//! files they write are the same bytes before and after.
//!
//! **What it covers**, one `EXPORT` line per artifact (name, length, FNV-1a 64 of the file's bytes):
//! - `export_banded` (the banded export under `export_stream::write_bands`) as PNG, BigTIFF, JPEG and Display P3
//!   PNG, under the antique look (which draws a plate frame: Ruling LA (a)), vector rivers on;
//! - the same PNG under the vibrant look (no frame), and the antique PNG with the vector river left out (the
//!   premise that the river reaches pixels: its digest must differ);
//! - the same PNG under the satellite look (the volcano colours, the only look that tints an acid crater lake); the
//!   antique PNG with the river stroked, as a grid past the painted field's budget exports; the vibrant PNG with a
//!   loaded save's river flag and no network;
//! - the monolithic path `export_raster_png` takes: `render::bake_and_finish`, the frame's `pad_image`, then
//!   `encode_picture_png`;
//! - `export_raster_core::write_tiles` (the tiled layout) on that raster, **wide enough for two tiles**, every tile PNG
//!   and `index.json`, the tile manifest;
//! - an `ExportSessionCore` overlay session (E4), fed a fixed non-transparent tile pattern, as PNG;
//! - `print_sheet::build` over the banded JPEG: the PDF.
//!
//! **What it is built from:** two generated worlds, [`gate_world`](crate::gate_world::gate_world) and, for the young
//! cones, their lava and a crater lake under the acid tint,
//! [`volcano_world`](crate::gate_world::volcano_world); each artifact above is recorded for both, under its own
//! digest-of-digests (the second world's lines are prefixed `young/`). A third,
//! [`planet_world`](crate::gate_world::planet_world), is the wrapped case (`planet/`): the banded PNG and the overlay
//! session only, the two that sample the world a pixel at a time.
//!
//! **Drawn as the app exports them** (`export_raster.rs::export_render_with`, `gate_world`'s set-up functions): the
//! session's NPR block (multi-sun on) in place of the look's own, the lakes of `water_bodies_at`, the smooth shore,
//! the valley-shaded height, the volcano colours and lava, the river inputs decided by `export_river_inputs` (painted
//! under every shipped look) with RIM-4's delta fans, and no save flag or river ink for a generated world.
//!
//! **Limits, stated.** The rivers are hand-built, not a traced network (`river_draws` is a `WorldGen` method), so the
//! network's own construction is not gated here. No asset pack, forced lake, cell or colour paint, and not the valley
//! re-cut (no shipped look runs it). The lines that compose the context are a copy of `export_render_with`'s, not a call. `index.json`
//! embeds `cartalith_engine::APP_VERSION`, so a version bump of the engine crate moves the manifest digest (and
//! nothing else): that is the manifest changing, not a regression.

use crate::export_raster_core::{ExportRiverSource, export_river_inputs};
use crate::export_stream::{StreamFormat, export_banded};
use crate::gate_world::{GateWorld, delta_fans_of, delta_run, drawn_water, fnv, gate_world, hand_river, lake_balance, non_uniform, paint_source, planet_world, session_look, valley_shade, volcano_world, young_cone};
use crate::lod_worker::{LithoSource, SnapshotInputs};
use crate::render::{self, BakeFields, ColorSpace, ExportBandPlan, ExportRivers, RenderCtx, TerrainAppearance};
use crate::river_stroke_core::RiverGeometry;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Export width in pixels: **a labelled judgement**, above `export_raster_core`'s 1 024-pixel tile so the tiled layout
/// makes two tiles across (a one-tile manifest would not read the column arithmetic), small enough that eight
/// renders finish in seconds in release.
const EXPORT_W: usize = 1200;

/// Output rows per band: a labelled judgement, chosen so the plan has several bands with a short last one
/// (770 rows at 97 per band is eight bands, the last 91 rows), which is what the band seams are checked on.
const BAND_ROWS: usize = 97;

/// One digested artifact: its label, its length and the FNV-1a 64 of its bytes.
struct Art {
    name: String,
    len: usize,
    digest: u64,
}

/// Collects one world's artifacts, printing each (under `prefix`) as it is added and refusing an empty or uniform one
/// (an all-zero file would be stable over two runs and prove nothing: `MISTAKES.md`).
#[derive(Default)]
struct Record {
    prefix: &'static str,
    arts: Vec<Art>,
}

impl Record {
    /// Adds `bytes` under `name`. Panics on an empty or single-valued file, since the digest of such a file is
    /// the same for every world.
    fn add(&mut self, name: &str, bytes: &[u8]) {
        assert!(!bytes.is_empty(), "{name}: the file is empty");
        assert!(non_uniform(bytes), "{name}: every byte is the same, so the digest would hold for any world");
        let a = Art { name: name.to_string(), len: bytes.len(), digest: fnv(bytes) };
        println!("EXPORT {}{:<28} {:>9} bytes {:016x}", self.prefix, a.name, a.len, a.digest);
        self.arts.push(a);
    }

    /// The digest of the digests, one line a run can be compared by.
    fn total(&self) -> u64 {
        let mut s = String::new();
        for a in &self.arts {
            s.push_str(&format!("{} {} {:016x}\n", a.name, a.len, a.digest));
        }
        fnv(s.as_bytes())
    }

    /// The digest recorded under `name`.
    fn digest_of(&self, name: &str) -> u64 {
        self.arts.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no artifact {name}")).digest
    }
}

/// The antique look as a session exports it, plus four user edits (the grade by field, hachure, SDF rivers) that
/// `export_session`'s own tests render under: it draws the plate frame (Ruling LA (a)), so the margin path is read.
/// The edits' values are that fixture's (a labelled judgement there, copied so the same code paths are reached).
fn antique(w: &GateWorld) -> TerrainAppearance {
    let mut a = session_look(&w.p, &w.ws, render::LOOK_ANTIQUE);
    a.grade_field_elevation = 0.5;
    a.grade_field_moisture = 0.3;
    a.npr.hachure = 0.6;
    a.sdf_rivers = 0.8;
    a
}

/// The session's boot look: no plate frame.
fn vibrant(w: &GateWorld) -> TerrainAppearance {
    session_look(&w.p, &w.ws, render::LOOK_VIBRANT)
}

/// The satellite look: the one with the volcano colours on, so the one that tints an acid crater lake.
fn satellite(w: &GateWorld) -> TerrainAppearance {
    session_look(&w.p, &w.ws, render::LOOK_SATELLITE)
}

/// The rivers every artifact draws: a gentle S across the gate grid, so that it crosses land and reaches pixels at the
/// export's width (fixture shape, a labelled judgement), and a straight run into the sea that grows a delta
/// ([`delta_run`]).
fn river(w: &GateWorld) -> RiverGeometry {
    let mut geom = hand_river(|t| (20.0 + 340.0 * t, (120.0 + 40.0 * (t * 6.0).sin() + 20.0 * t) * w.p.gh as f32 / 246.0));
    geom.runs.push(delta_run(&drawn_water(&w.p, &w.ws).classification, &w.p));
    geom
}

/// How one artifact's rivers are drawn.
#[derive(Clone, Copy, PartialEq)]
enum Rivers {
    /// The export of a generated world: the network, painted by the screen's law under a look that paints.
    Painted,
    /// The network stroked, as a grid past the painted field's budget exports (`river_field::painted`).
    Stroked,
    /// A loaded save: its river flag tinted, no network.
    SavedFlag,
    /// The export's `rivers` option off.
    Off,
}

/// The gate's stand-in for `WorldGen` as an export's river source: the hand-built network, its delta fans under the
/// look asked for, and the painted source of that look.
struct GateRivers<'a>(Arc<RiverGeometry>, &'a GateWorld);

impl ExportRiverSource for GateRivers<'_> {
    /// The hand-built network.
    fn network(&self) -> Option<Arc<RiverGeometry>> {
        Some(Arc::clone(&self.0))
    }
    /// [`delta_fans_of`] under `a`.
    fn fans_under(&self, a: &TerrainAppearance) -> Option<Arc<RiverGeometry>> {
        delta_fans_of(&self.0, &drawn_water(&self.1.p, &self.1.ws).classification, &self.1.p, a)
    }
    /// [`paint_source`] under `a`, over the network and its fans.
    fn paint_under(&self, a: &TerrainAppearance) -> Option<Arc<crate::river_field::PaintSource>> {
        paint_source(&self.0, self.fans_under(a).as_deref(), a, self.1.p.gw, self.1.p.gh)
    }
}

/// `WorldGen::export_render_with`'s context for `w` under `appearance`, handed to `run` with the bake prologue and
/// the rivers. The composition is a copy of that method's, in its order.
fn with_ctx<T>(w: &GateWorld, appearance: TerrainAppearance, rivers: Rivers, run: impl FnOnce(&RenderCtx<'_>, &BakeFields, ExportRivers<'_>) -> T) -> T {
    let ws = &w.ws;
    let (gw, gh, sea, km) = (w.p.gw, w.p.gh, ws.sea_level, w.p.map_width_km);
    let geom = Arc::new(river(w));
    let wb = drawn_water(&w.p, ws);
    let lakes = &wb.classification;
    let shade = valley_shade(&w.p, ws, lakes, &geom, &appearance);
    let render_field: &[f32] = shade.as_deref().unwrap_or(&ws.field);
    let lith = cartalith_civ::build_lithology(render_field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
    let shore = if appearance.smooth_shores {
        render::shore_field_forced_with(&ws.field, lakes, &wb.fill_level, &ws.rainfall, render::lakes_rain_gated(lake_balance(&w.p, ws)), None, gw, gh, sea, w.p.world)
    } else {
        Vec::new()
    };
    let inputs = export_river_inputs(&GateRivers(Arc::clone(&geom), w), &appearance, matches!(rivers, Rivers::Painted | Rivers::Stroked));
    let paint = if rivers == Rivers::Stroked { None } else { inputs.paint };
    let flag = if rivers == Rivers::SavedFlag { ws.river_mask.as_deref() } else { None };
    let volcanoes = ws.volcanoes.as_deref().map(|v| v.as_slice());
    let volcano_index = volcanoes.filter(|_| appearance.reads_volcanoes()).map(|v| render::volcano_index_for(v, &ws.field, gw, gh, sea, Some(km), &appearance, w.p.world.then_some(ws.volcanic_field.as_slice())));
    let mut ctx = RenderCtx::with_appearance(render_field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, w.p.world, w.p.climate.lat_n, w.p.climate.lat_s, appearance).with_water_height(&ws.field);
    ctx = ctx.with_lithology(&lith);
    if let Some(vi) = volcano_index.as_ref() {
        ctx = ctx.with_volcanoes(vi);
    }
    ctx = ctx.with_lakes(lakes).with_water_detail(&wb.fill_level, &wb.playa);
    ctx = ctx.with_map_scale_forced(km, None, volcanoes);
    let bf = BakeFields::new(&ctx).with_shore_field(&ctx, shore);
    crate::export_raster_core::with_export_rivers(inputs.geom.as_deref(), inputs.fans.as_deref(), paint.as_deref(), flag, |r| run(&ctx, &bf, r))
}

/// The overlay session's snapshot inputs for `w` under `appearance`, as `export_snapshot_inputs` leaves them for a
/// generated world: the shaded height under this look, no river ink, and the painted source under this look.
fn snapshot_inputs(w: &GateWorld, appearance: TerrainAppearance) -> SnapshotInputs {
    let ws = &w.ws;
    let geom = Arc::new(river(w));
    let shade = valley_shade(&w.p, ws, &drawn_water(&w.p, ws).classification, &geom, &appearance).map(Arc::new);
    let river_paint = export_river_inputs(&GateRivers(geom, w), &appearance, true).paint;
    SnapshotInputs {
        key: "gate".into(),
        gw: w.p.gw,
        gh: w.p.gh,
        sea_level: ws.sea_level,
        world: w.p.world,
        lat_n: w.p.climate.lat_n,
        lat_s: w.p.climate.lat_s,
        map_width_km: w.p.map_width_km,
        seed: w.p.tect.seed,
        field: ws.field.clone(),
        shade,
        temperature: ws.temperature.clone(),
        rainfall: ws.rainfall.clone(),
        flow: Some(ws.flow_discharge.clone()),
        litho: Some(LithoSource::of(ws)),
        appearance,
        color_space: ColorSpace::Srgb,
        ink: None,
        splat: None,
        ground_biomes: Vec::new(),
        ground_terrains: Vec::new(),
        paint_present: false,
        paint_biome: None,
        paint_terrain: None,
        paint_splat: None,
        grid_rgb: None,
        glacial_snowline: w.p.passes.glacial_snowline,
        glacial_ela: w.p.glacier_ela_draw,
        peak_m: w.p.peak_m,
        lapse_rate: w.p.climate.lapse_rate,
        gravity: w.p.planet.g,
        rivers: None,
        river_fans: None,
        river_paint,
        forced_lakes: None,
        rock_detail: None,
        colour_paint: None,
    }
}

/// A per-process scratch folder for one run's files (the pid keeps two runs from colliding); removed by the test.
fn scratch() -> PathBuf {
    std::env::temp_dir().join(format!("cartalith_gate_export_{}", std::process::id()))
}

/// Writes one banded export of `w` as `format` in `space` under `appearance`, and returns the file's bytes.
fn banded(w: &GateWorld, appearance: TerrainAppearance, rivers: Rivers, format: StreamFormat, space: ColorSpace, path: &Path) -> Vec<u8> {
    let (pw, ph) = render::bake_dims(EXPORT_W, w.p.gw, w.p.gh);
    let plan = ExportBandPlan::with_rows(&appearance, pw, ph, BAND_ROWS);
    with_ctx(w, appearance, rivers, |ctx, bf, rivers| export_banded(ctx, bf, rivers, &plan, format, space, path)).expect("export_banded");
    std::fs::read(path).expect("read the export")
}

/// Every file a tiled export wrote, sorted by name, as `(name, bytes)` (names are relative: the absolute paths
/// `write_tiles` returns carry the pid, which no digest may).
fn dir_files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
        .expect("read the tile folder")
        .map(|e| {
            let e = e.expect("entry");
            (e.file_name().to_string_lossy().into_owned(), std::fs::read(e.path()).expect("read tile"))
        })
        .collect();
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// The monolithic export's pixels (`export_raster_png`'s bake) of `w` under `appearance`, `EXPORT_W` wide.
fn picture(w: &GateWorld, appearance: TerrainAppearance, rivers: Rivers) -> Vec<u8> {
    let (pw, ph) = render::bake_dims(EXPORT_W, w.p.gw, w.p.gh);
    let raster = with_ctx(w, appearance, rivers, |ctx, bf, rivers| {
        let inf = render::build_grade_influence(ctx, pw, ph);
        render::bake_and_finish(ctx, bf, rivers, pw, ph, &inf, ColorSpace::Srgb)
    });
    assert_eq!(raster.len(), pw * ph * 3);
    raster
}

/// Protects: that the second world still holds what it is in the gate for. A young stratovolcano or shield, a crater
/// lake that takes the acid tint, and lava that reaches the picture: without any one of them its digest would gate
/// nothing the first world does not.
fn volcano_premises(w: &GateWorld) {
    assert!(young_cone(w).is_some(), "no young stratovolcano or shield: the world no longer covers the young cones");
    let lakes = drawn_water(&w.p, &w.ws).classification;
    let tinted = with_ctx(w, satellite(w), Rivers::Off, |ctx, _, _| {
        // A third of a cell a pixel: about the export's own density (`EXPORT_W` over the grid width).
        let base = (100.0, 130.0, 160.0);
        (0..w.p.gw * w.p.gh).any(|i| lakes[i] == 2 && ctx.crater_lake_tint(base, (i % w.p.gw) as f64, (i / w.p.gw) as f64, 1.0 / 3.0) != base)
    });
    assert!(tinted, "no lake takes the acid crater tint");
    let mut dry = vibrant(w);
    dry.lava_style = 0.0;
    assert_ne!(picture(w, vibrant(w), Rivers::Off), picture(w, dry, Rivers::Off), "no lava reaches a pixel");
}

/// The overlay session (E4) under `appearance`, fed a fixed non-transparent tile pattern, written to `path` as PNG and
/// read back.
fn session_overlay(w: &GateWorld, appearance: TerrainAppearance, path: &Path) -> Vec<u8> {
    let (pw, ph) = render::bake_dims(EXPORT_W, w.p.gw, w.p.gh);
    let geom = Arc::new(river(w));
    let fans = export_river_inputs(&GateRivers(Arc::clone(&geom), w), &appearance, true).fans;
    let plan = ExportBandPlan::with_rows(&appearance, pw, ph, BAND_ROWS);
    let snap = Arc::new(crate::export_session::ExportSnapshot::build(snapshot_inputs(w, appearance), Some(geom), fans).expect("snapshot"));
    let mut core = crate::export_session::ExportSessionCore::default();
    core.begin(Arc::clone(&snap), plan, StreamFormat::Png, ColorSpace::Srgb, path).expect("begin");
    let paint = |x: usize, y: usize| -> [u8; 4] {
        match (x + 2 * y) % 5 {
            0 => [0, 0, 0, 0],
            1 => [128, 128, 128, 128],
            2 => [255, 0, 0, 255],
            3 => [20, 40, 10, 64],
            _ => [0, 0, 0, 255],
        }
    };
    for (bi, b) in plan.bands().enumerate() {
        let (tw, th) = (50usize, 7usize);
        let mut y = b.y0;
        while y < b.y0 + b.rows {
            let hh = th.min(b.y0 + b.rows - y);
            let mut x = 0;
            while x < plan.w {
                let ww = tw.min(plan.w - x);
                let mut rgba = Vec::with_capacity(ww * hh * 4);
                for yy in y..y + hh {
                    for xx in x..x + ww {
                        rgba.extend_from_slice(&paint(xx, yy));
                    }
                }
                core.submit_tile(bi as i64, x as i64, y as i64, ww as i64, hh as i64, &rgba).expect("submit_tile");
                x += ww;
            }
            y += hh;
        }
    }
    core.finish().expect("finish");
    std::fs::read(path).expect("read the session file")
}

/// Writes every artifact of the module doc for `w` into `dir` and returns their record. Asserts only that each is a
/// real picture or document, that the river reaches pixels, and that the tiled layout made at least two tiles: never a
/// digest.
fn record(w: &GateWorld, prefix: &'static str, dir: &Path) -> Record {
    std::fs::create_dir_all(dir).expect("scratch folder");
    let mut rec = Record { prefix, ..Record::default() };
    // Valley shading is on in what follows: the shaded height exists and is not the world's own.
    let shaded = valley_shade(&w.p, &w.ws, &drawn_water(&w.p, &w.ws).classification, &river(w), &vibrant(w));
    assert!(shaded.is_some_and(|v| v != *w.ws.field), "the valley shading changes nothing, so it is unread");

    let water = drawn_water(&w.p, &w.ws).classification;
    assert!(delta_fans_of(&river(w), &water, &w.p, &vibrant(w)).is_some(), "no delta fan grows, so the fans are unread");

    // The banded export, antique look (frame), river painted, in every format and in Display P3.
    let png = banded(w, antique(w), Rivers::Painted, StreamFormat::Png, ColorSpace::Srgb, &dir.join("a.png"));
    rec.add("banded_png_antique", &png);
    rec.add("banded_tiff_antique", &banded(w, antique(w), Rivers::Painted, StreamFormat::BigTiff, ColorSpace::Srgb, &dir.join("a.tif")));
    let jpeg = banded(w, antique(w), Rivers::Painted, StreamFormat::JPEG, ColorSpace::Srgb, &dir.join("a.jpg"));
    rec.add("banded_jpeg_antique", &jpeg);
    rec.add("banded_png_antique_p3", &banded(w, antique(w), Rivers::Painted, StreamFormat::Png, ColorSpace::DisplayP3, &dir.join("p3.png")));
    // A look with no frame; the satellite look; and three other river states: none (the premise that the river is
    // read at all), stroked, and a loaded save's flag.
    rec.add("banded_png_vibrant", &banded(w, vibrant(w), Rivers::Painted, StreamFormat::Png, ColorSpace::Srgb, &dir.join("v.png")));
    rec.add("banded_png_satellite", &banded(w, satellite(w), Rivers::Painted, StreamFormat::Png, ColorSpace::Srgb, &dir.join("s.png")));
    rec.add("banded_png_antique_noriver", &banded(w, antique(w), Rivers::Off, StreamFormat::Png, ColorSpace::Srgb, &dir.join("n.png")));
    rec.add("banded_png_antique_stroke", &banded(w, antique(w), Rivers::Stroked, StreamFormat::Png, ColorSpace::Srgb, &dir.join("k.png")));
    rec.add("banded_png_vibrant_savedflag", &banded(w, vibrant(w), Rivers::SavedFlag, StreamFormat::Png, ColorSpace::Srgb, &dir.join("f.png")));
    assert_ne!(rec.digest_of("banded_png_antique"), rec.digest_of("banded_png_antique_noriver"), "the hand-built river reaches no pixel, so the river seam is unread");
    assert_ne!(rec.digest_of("banded_png_antique"), rec.digest_of("banded_png_antique_stroke"), "the painted and the stroked river are one picture, so the painted one is unread");
    assert_ne!(picture(w, vibrant(w), Rivers::SavedFlag), picture(w, vibrant(w), Rivers::Off), "a loaded save's river flag reaches no pixel");

    // The monolithic path: `export_raster_png`'s bake, frame pad and PNG encode.
    let a = antique(w);
    let (pw, ph) = render::bake_dims(EXPORT_W, w.p.gw, w.p.gh);
    let raster = picture(w, a.clone(), Rivers::Painted);
    let frame = render::PlateFrame::for_export(&a, w.p.gw, w.p.gh, pw, ph, ColorSpace::Srgb).expect("the antique look draws a plate frame");
    let margin = frame.margin();
    let (iw, ih) = frame.size();
    let mut padded = frame.pad_image(&raster);
    assert!(iw > 1024, "the picture is {iw} px wide, so the tiled layout would make one column: no manifest arithmetic is read");
    rec.add("mono_png_antique", &crate::export_raster_core::encode_picture_png(iw, ih, padded.clone(), ColorSpace::Srgb).expect("png"));

    // The tiled layout and its manifest (`export_raster_png`'s `tiled` branch).
    let tiles = dir.join("tiles");
    std::fs::create_dir_all(&tiles).expect("tile folder");
    crate::export_raster_core::write_tiles(&tiles, &mut padded, iw, ih, w.p.tect.seed, false, ColorSpace::Srgb).expect("write_tiles");
    let files = dir_files(&tiles);
    let pngs = files.iter().filter(|(n, _)| n.ends_with(".png")).count();
    assert!(pngs >= 2, "the tiled export made {pngs} tile(s); the layout needs at least two to be read");
    assert!(files.iter().any(|(n, _)| n == "index.json"), "no tile manifest was written");
    for (name, bytes) in &files {
        rec.add(&format!("tiles/{name}"), bytes);
    }

    // The overlay session (E4): the snapshot's bands under a fixed non-transparent tile pattern.
    rec.add("session_png_overlay", &session_overlay(w, antique(w), &dir.join("session.png")));

    // The print sheet: a PDF around the banded JPEG (the export's own file, embedded unchanged).
    let legend: Vec<(u8, u8, u8, String)> = vec![(20, 90, 160, "Water".into()), (60, 140, 60, "Forest".into()), (200, 190, 120, "Steppe".into())];
    let sheet = crate::print_sheet::Sheet {
        page_mm: crate::print_sheet::page_mm("A4", true).expect("A4"),
        title: "Gate world",
        subtitle: &format!("seed {}", w.p.tect.seed),
        map_width_km: w.p.map_width_km,
        frame_px: margin as u32,
        world: w.p.world,
        legend_title: "Biomes",
        legend: &legend,
    };
    let out = crate::print_sheet::build(&jpeg, &sheet).expect("print sheet");
    rec.add("print_sheet_pdf", &out.pdf);

    rec
}

/// Protects: GT-export, the record every file the export paths write is compared to (see the module doc for
/// what is covered), for the three gate worlds: one `EXPORT` line per artifact and one digest-of-digests a world.
#[test]
#[ignore = "GT-export record: prints digests for comparison; run alone, release, see the module doc"]
fn export_digest() {
    let dir = scratch();
    let _ = std::fs::remove_dir_all(&dir);
    let rec = record(&gate_world(), "", &dir.join("base"));
    println!("EXPORT digest-of-digests {:016x} over {} artifacts", rec.total(), rec.arts.len());
    let young = volcano_world();
    volcano_premises(&young);
    let rec = record(&young, "young/", &dir.join("young"));
    println!("EXPORT digest-of-digests {:016x} over {} artifacts (young volcano world)", rec.total(), rec.arts.len());
    // The wrapped case: two pictures of a whole planet, the banded export and the overlay session.
    let planet = planet_world();
    let sub = dir.join("planet");
    std::fs::create_dir_all(&sub).expect("scratch folder");
    let mut rec = Record { prefix: "planet/", ..Record::default() };
    rec.add("banded_png_antique", &banded(&planet, antique(&planet), Rivers::Painted, StreamFormat::Png, ColorSpace::Srgb, &sub.join("a.png")));
    rec.add("session_png_overlay", &session_overlay(&planet, vibrant(&planet), &sub.join("session.png")));
    println!("EXPORT digest-of-digests {:016x} over {} artifacts (planet world)", rec.total(), rec.arts.len());
    let _ = std::fs::remove_dir_all(&dir);
}
