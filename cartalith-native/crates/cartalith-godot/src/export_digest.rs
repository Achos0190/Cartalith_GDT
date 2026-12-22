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
//! - the monolithic path `export_raster_png` takes: `render::bake_and_finish`, the frame's `pad_image`, then
//!   `encode_picture_png`;
//! - `export_raster::write_tiles` (the tiled layout) on that raster, **wide enough for two tiles**, every tile PNG
//!   and `index.json`, the tile manifest;
//! - an `ExportSessionCore` overlay session (E4), fed a fixed non-transparent tile pattern, as PNG;
//! - `print_sheet::build` over the banded JPEG: the PDF.
//!
//! **What it is built from:** [`gate_world`](crate::gate_world::gate_world), a generated world, with a
//! hand-built [`RiverGeometry`] (one drawn run across it) so the river path of `with_export_rivers` and
//! `river_stroke::rasterize_with_at` is read, which is the seam T3-0 cuts. The hand-built run is not a traced
//! network; it only has to be geometry the rasterizer draws, as `export_session`'s own tests build theirs.
//!
//! **Limits, stated:** no delta fans and no painted-river source (they come from `WorldGen`, which a `cargo test`
//! cannot build); no asset pack. `index.json` embeds `CARGO_PKG_VERSION`, so a version bump of this crate moves
//! the manifest digest (and nothing else): that is the manifest changing, not a regression.
//!
//! **Must never:** assert a number (the record is the gate's: G0-k keeps it), run under a parallel suite (it is
//! `#[ignore]`d and prints), or read the clock or the machine. Run alone, release:
//! `cargo test --release -p cartalith-godot --lib export_digest -- --ignored --nocapture --test-threads 1`.

use crate::export_stream::{StreamFormat, export_banded};
use crate::gate_world::{GATE_GH, GATE_GW, GATE_KM, GateWorld, fnv, gate_world, non_uniform};
use crate::lod_worker::{LithoSource, SnapshotInputs};
use crate::render::{self, BakeFields, ColorSpace, ExportBandPlan, ExportRivers, QualityTier, RenderCtx, TerrainAppearance};
use crate::river_stroke::{DrawnRun, RiverGeometry};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Export width in pixels: **a labelled judgement**, above `export_raster`'s 1 024-pixel tile so the tiled layout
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

/// Collects artifacts, printing each as it is added and refusing an empty or uniform one (an all-zero file would
/// be stable over two runs and prove nothing: `MISTAKES.md`).
#[derive(Default)]
struct Record(Vec<Art>);

impl Record {
    /// Adds `bytes` under `name`. Panics on an empty or single-valued file, since the digest of such a file is
    /// the same for every world.
    fn add(&mut self, name: &str, bytes: &[u8]) {
        assert!(!bytes.is_empty(), "{name}: the file is empty");
        assert!(non_uniform(bytes), "{name}: every byte is the same, so the digest would hold for any world");
        let a = Art { name: name.to_string(), len: bytes.len(), digest: fnv(bytes) };
        println!("EXPORT {:<28} {:>9} bytes {:016x}", a.name, a.len, a.digest);
        self.0.push(a);
    }

    /// The digest of the digests, one line a run can be compared by.
    fn total(&self) -> u64 {
        let mut s = String::new();
        for a in &self.0 {
            s.push_str(&format!("{} {} {:016x}\n", a.name, a.len, a.digest));
        }
        fnv(s.as_bytes())
    }

    /// The digest recorded under `name`.
    fn digest_of(&self, name: &str) -> u64 {
        self.0.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no artifact {name}")).digest
    }
}

/// The antique look `export_session`'s own tests render under: it draws the plate frame (Ruling LA (a)), so the
/// export's margin path is read; the grade, hachure and SDF-river settings are those fixture's (labelled
/// judgement there, copied so the same code paths are reached).
fn antique() -> TerrainAppearance {
    let mut a = TerrainAppearance::default().with_look(render::LOOK_ANTIQUE);
    a.grade_field_elevation = 0.5;
    a.grade_field_moisture = 0.3;
    a.npr.hachure = 0.6;
    a.sdf_rivers = 0.8;
    a
}

/// The session's boot look, as `lod_tile_bench` builds it (`Quality` tier, vibrant): no plate frame.
fn vibrant(w: &GateWorld) -> TerrainAppearance {
    let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(render::LOOK_VIBRANT);
    a.npr.peak_m = w.p.peak_m;
    a
}

/// A hand-built drawn river across the gate world (grid coordinates): 61 points on a gentle S, 2.5 cells wide,
/// one blue, ranked as the third order. **Not a traced network** (see the module doc); the numbers are fixture
/// shape, a labelled judgement, chosen so the stroke crosses land and reaches pixels at the export's width.
fn river() -> RiverGeometry {
    let n = 61;
    let pts: Vec<(f32, f32)> = (0..n)
        .map(|k| {
            let t = k as f32 / (n - 1) as f32;
            (20.0 + 340.0 * t, 120.0 + 40.0 * (t * 6.0).sin() + 20.0 * t)
        })
        .collect();
    RiverGeometry {
        runs: vec![DrawnRun {
            pts,
            widths: vec![2.5; n],
            colors: vec![[0.2, 0.4, 0.9, 1.0]; n],
            orders: vec![3; n],
            discharge: vec![10.0; n],
            pieces: vec![(0, n)],
            reach: Vec::new(),
            ranks: Vec::new(),
            own_order: 3,
            turbidity: Vec::new(),
            detail: Vec::new(),
        }],
    }
}

/// `WorldGen::export_render_with`'s context for `w` under `appearance`, handed to `run` with the bake prologue and
/// the rivers (`geom`, rasterized through `export_raster::with_export_rivers` as every export does). The call
/// order is `export_session`'s test `direct_fans`, which transcribes the live one.
fn with_ctx<T>(w: &GateWorld, appearance: TerrainAppearance, geom: Option<&RiverGeometry>, run: impl FnOnce(&RenderCtx<'_>, &BakeFields, ExportRivers<'_>) -> T) -> T {
    let ws = &w.ws;
    let sea = ws.sea_level;
    let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
    let mut ctx = RenderCtx::with_appearance(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), GATE_GW, GATE_GH, sea, false, w.p.climate.lat_n, w.p.climate.lat_s, appearance);
    ctx = ctx.with_lithology(&lith);
    let wb = cartalith_civ::build_water_bodies(&ws.field, GATE_GW, GATE_GH, sea, false, Some(&ws.rainfall));
    let lakes = wb.classification.clone();
    ctx = ctx.with_lakes(&lakes).with_water_detail(&wb.fill_level, &wb.playa);
    ctx = ctx.with_map_scale(GATE_KM);
    let shore = render::shore_field_forced(&ws.field, &lakes, &wb.fill_level, &ws.rainfall, None, GATE_GW, GATE_GH, sea, false);
    let bf = BakeFields::new(&ctx).with_shore_field(&ctx, shore);
    crate::export_raster::with_export_rivers(geom, None, None, ws.river_mask.as_deref(), |r| run(&ctx, &bf, r))
}

/// The overlay session's snapshot inputs for `w` under `appearance`, the fields `lod_tile_bench` attaches plus the
/// river flag, so the session draws what `export_banded` draws.
fn snapshot_inputs(w: &GateWorld, appearance: TerrainAppearance) -> SnapshotInputs {
    let ws = &w.ws;
    SnapshotInputs {
        key: "gate".into(),
        gw: GATE_GW,
        gh: GATE_GH,
        sea_level: ws.sea_level,
        world: false,
        lat_n: w.p.climate.lat_n,
        lat_s: w.p.climate.lat_s,
        map_width_km: GATE_KM,
        seed: w.p.tect.seed as i32,
        field: ws.field.clone(),
        shade: None,
        temperature: ws.temperature.clone(),
        rainfall: ws.rainfall.clone(),
        flow: Some(ws.flow_discharge.clone()),
        litho: Some(LithoSource { age: ws.age_field.clone(), volcanic: ws.volcanic_field.clone(), crust: ws.crust_field.clone(), resistance: ws.resistance_field.clone(), volcanoes: ws.volcanoes.clone(), volcano_ages: w.p.volc.age_weathering }),
        appearance,
        color_space: ColorSpace::Srgb,
        ink: ws.river_mask.clone(),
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
        river_paint: None,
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
fn banded(w: &GateWorld, appearance: TerrainAppearance, geom: Option<&RiverGeometry>, format: StreamFormat, space: ColorSpace, path: &Path) -> Vec<u8> {
    let (pw, ph) = render::bake_dims(EXPORT_W, GATE_GW, GATE_GH);
    let plan = ExportBandPlan::with_rows(&appearance, pw, ph, BAND_ROWS);
    with_ctx(w, appearance, geom, |ctx, bf, rivers| export_banded(ctx, bf, rivers, &plan, format, space, path)).expect("export_banded");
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

/// Protects: GT-export, the record every file the export paths write is compared to (see the module doc for
/// what is covered). Prints one `EXPORT` line per artifact and a digest-of-digests; asserts only that every
/// artifact is a real picture or document, that the river reaches pixels, and that the tiled layout made at
/// least two tiles: never a digest.
#[test]
#[ignore = "GT-export record: prints digests for comparison; run alone, release, see the module doc"]
fn export_digest() {
    let w = gate_world();
    let dir = scratch();
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch folder");
    let mut rec = Record::default();
    let geom = river();

    // The banded export, antique look (frame), vector river on, in every format and in Display P3.
    let png = banded(&w, antique(), Some(&geom), StreamFormat::Png, ColorSpace::Srgb, &dir.join("a.png"));
    rec.add("banded_png_antique", &png);
    rec.add("banded_tiff_antique", &banded(&w, antique(), Some(&geom), StreamFormat::BigTiff, ColorSpace::Srgb, &dir.join("a.tif")));
    let jpeg = banded(&w, antique(), Some(&geom), StreamFormat::JPEG, ColorSpace::Srgb, &dir.join("a.jpg"));
    rec.add("banded_jpeg_antique", &jpeg);
    rec.add("banded_png_antique_p3", &banded(&w, antique(), Some(&geom), StreamFormat::Png, ColorSpace::DisplayP3, &dir.join("p3.png")));
    // A look with no frame, and the antique look with no vector river: the second is the premise that the
    // river is read at all (a digest that did not move when the river went could not gate `with_export_rivers`).
    rec.add("banded_png_vibrant", &banded(&w, vibrant(&w), Some(&geom), StreamFormat::Png, ColorSpace::Srgb, &dir.join("v.png")));
    rec.add("banded_png_antique_noriver", &banded(&w, antique(), None, StreamFormat::Png, ColorSpace::Srgb, &dir.join("n.png")));
    assert_ne!(rec.digest_of("banded_png_antique"), rec.digest_of("banded_png_antique_noriver"), "the hand-built river reaches no pixel, so the river seam is unread");

    // The monolithic path: `export_raster_png`'s bake, frame pad and PNG encode.
    let a = antique();
    let (pw, ph) = render::bake_dims(EXPORT_W, GATE_GW, GATE_GH);
    let raster = with_ctx(&w, a.clone(), Some(&geom), |ctx, bf, rivers| {
        let inf = render::build_grade_influence(ctx, pw, ph);
        render::bake_and_finish(ctx, bf, rivers, pw, ph, &inf, ColorSpace::Srgb)
    });
    assert_eq!(raster.len(), pw * ph * 3);
    let frame = render::PlateFrame::for_export(&a, GATE_GW, GATE_GH, pw, ph, ColorSpace::Srgb).expect("the antique look draws a plate frame");
    let margin = frame.margin();
    let (iw, ih) = frame.size();
    let mut padded = frame.pad_image(&raster);
    assert!(iw > 1024, "the picture is {iw} px wide, so the tiled layout would make one column: no manifest arithmetic is read");
    rec.add("mono_png_antique", &crate::export_raster::encode_picture_png(iw, ih, padded.clone(), ColorSpace::Srgb).expect("png"));

    // The tiled layout and its manifest (`export_raster_png`'s `tiled` branch).
    let tiles = dir.join("tiles");
    std::fs::create_dir_all(&tiles).expect("tile folder");
    crate::export_raster::write_tiles(&tiles, &mut padded, iw, ih, w.p.tect.seed as i32, false, ColorSpace::Srgb).expect("write_tiles");
    let files = dir_files(&tiles);
    let pngs = files.iter().filter(|(n, _)| n.ends_with(".png")).count();
    assert!(pngs >= 2, "the tiled export made {pngs} tile(s); the layout needs at least two to be read");
    assert!(files.iter().any(|(n, _)| n == "index.json"), "no tile manifest was written");
    for (name, bytes) in &files {
        rec.add(&format!("tiles/{name}"), bytes);
    }

    // The overlay session (E4): the snapshot's bands under a fixed non-transparent tile pattern.
    let snap = Arc::new(crate::export_session::ExportSnapshot::build(snapshot_inputs(&w, antique()), Some(Arc::new(river())), None).expect("snapshot"));
    let plan = ExportBandPlan::with_rows(&antique(), pw, ph, BAND_ROWS);
    let session_path = dir.join("session.png");
    let mut core = crate::export_session::ExportSessionCore::default();
    core.begin(Arc::clone(&snap), plan, StreamFormat::Png, ColorSpace::Srgb, &session_path).expect("begin");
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
    rec.add("session_png_overlay", &std::fs::read(&session_path).expect("read the session file"));

    // The print sheet: a PDF around the banded JPEG (the export's own file, embedded unchanged).
    let legend: Vec<(u8, u8, u8, String)> = vec![(20, 90, 160, "Water".into()), (60, 140, 60, "Forest".into()), (200, 190, 120, "Steppe".into())];
    let sheet = crate::print_sheet::Sheet {
        page_mm: crate::print_sheet::page_mm("A4", true).expect("A4"),
        title: "Gate world",
        subtitle: "seed 810621",
        map_width_km: GATE_KM,
        frame_px: margin as u32,
        world: false,
        legend_title: "Biomes",
        legend: &legend,
    };
    let out = crate::print_sheet::build(&jpeg, &sheet).expect("print sheet");
    rec.add("print_sheet_pdf", &out.pdf);

    println!("EXPORT digest-of-digests {:016x} over {} artifacts", rec.total(), rec.0.len());
    let _ = std::fs::remove_dir_all(&dir);
}
