//! Owner Ruling JQ item 4 (2026-12-08): an **ignored measurement** of the drawn glacier layer at the share-of-the-peak
//! snowline (`before`, `WorldParams::glacier_ela_draw` off) and at the snowline in metres (`after`, on), through the
//! shipped tile path: `render::build_glacier_potential` against `build_glacier_potential_rows` over
//! `cartalith_engine::glacial_ela_rows`, attached with `TileFields::with_cryo` as `LodSnapshot::build` does. Worlds: the
//! owner's 40 075 km world (seed 810621, 2048 x 1024, 36 plates) and an 800 km region (2048 x 1311, 14 plates), both
//! `params::defaults()` on the CPU path (so the glacial pass already carves at the metres line in both arms: only the
//! drawing differs). Per world and arm it prints the cells carrying potential above 0.05 (all, and the share of land),
//! and with `JQ_OUT` set writes `<world>_<arm>_<view>.png` at a desktop 1600 x 900 viewport, at 1x, 4x and 16x of fit
//! about the highest glacier-potential cell of either arm. The shell's composite (overlays, labels) is not drawn.
//!
//! Run: `JQ_OUT=<dir> cargo test --release -p cartalith-godot --test render_it jq_glacier_frames:: -- --ignored --nocapture`.
//! Must never assert a number.

// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileCryo, TileFields, LOOK_SATELLITE};

/// The app's tile edge in pixels, `lod_bridge::TILE_PX` restated (a test target cannot share it).
const TILE_PX: usize = 256;
/// The deepest pyramid level measured: `lod_bridge::BASE_MAX_LEVEL`'s restatement.
const MAX_LEVEL: i32 = 10;
/// The frame width: the desktop viewport the brief names (1600 x 900), the map filling the whole frame.
const SCREEN_W: usize = 1600;
/// The frame height, see [`SCREEN_W`].
const SCREEN_H: usize = 900;

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn measure_jq_glacier_frames() {
    let out = std::env::var("JQ_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("JQ_OUT");
    }
    let worlds: Vec<(&str, f64, usize, usize, bool, usize)> = vec![("world40k", 40_075.0, 2048, 1024, true, 36), ("region800", 800.0, 2048, 1311, false, 14)];
    let only = std::env::var("JQ_WORLDS").ok();
    for &(tag, km, gw, gh, world, plates) in &worlds {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| w == tag)) {
            continue;
        }
        let mut p = params::defaults();
        p.gw = gw;
        p.gh = gh;
        p.tect.seed = 810621;
        p.map_width_km = km;
        p.world = world;
        p.use_gpu = false;
        p.tect.plates = plates as _;
        cartalith_engine::resolve_peak(&mut p);
        let ws = cartalith_engine::generate_terrain(&p);
        let sea = ws.sea_level;
        let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a.npr.peak_m = p.peak_m;
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
        let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, world, None, ws.volcanoes.as_deref().map(|v| v.as_slice())).classification;
        let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, &a, Some(km));
        let ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, p.climate.lat_n, p.climate.lat_s, a.clone(), &pre)
            .expect("context")
            .with_lithology(&lith)
            .with_lakes(&lakes);
        let km_per_cell = km / gw as f64;
        let before = render::build_glacier_potential(&ws.field, &ws.temperature, Some(&ws.flow_discharge), gw, gh, sea, p.passes.glacial_snowline, km_per_cell, world);
        let rows = cartalith_engine::glacial_ela_rows_at(gh, world, sea, p.climate.lat_n, p.climate.lat_s, p.peak_m);
        let after = render::build_glacier_potential_rows(&ws.field, &ws.temperature, Some(&ws.flow_discharge), gw, gh, &rows, km_per_cell, world);
        let land = ws.field.iter().filter(|&&v| v as f64 > sea).count().max(1);
        let live = |g: &[f32]| g.iter().filter(|&&v| v > 0.05).count();
        println!(
            "JQ {tag}: peak_m {:.0} sea {sea:.3} share line {:.0} m | potential>0.05 before {} ({:.2}% of land) after {} ({:.2}% of land)",
            p.peak_m,
            p.passes.glacial_snowline * p.peak_m,
            live(&before),
            100.0 * live(&before) as f64 / land as f64,
            live(&after),
            100.0 * live(&after) as f64 / land as f64
        );
        let Some(o) = out.as_ref() else { continue };
        // Centre: among the cells between 15 and 65 degrees (and, on a bounded map, 150 cells in from its edge) whose potential the switch moved most, the highest one,
        // kept for both arms so they frame the same ground (a pole's flat edge, where every cell ties at 1.0, would
        // frame the harness's smear of the top and bottom rows).
        let lat_ok = |c: usize| {
            let a = cartalith_climate::lat_at(c / gw, gh, world, p.climate.lat_n, p.climate.lat_s).abs();
            // Clear of a bounded map's own edge too, where the harness smears the clamped row and column.
            let (x, y) = (c % gw, c / gw);
            (15.0..=65.0).contains(&a) && (world || (x >= 150 && x + 150 < gw && y >= 150 && y + 150 < gh))
        };
        let i = (0..gw * gh)
            .filter(|&c| lat_ok(c))
            .max_by(|&x, &y| {
                let moved = |c: usize| (after[c] - before[c]).abs();
                moved(x).total_cmp(&moved(y)).then(ws.field[x].total_cmp(&ws.field[y]))
            })
            .unwrap_or(gw * gh / 2);
        let c = ((i % gw) as f64, (i / gw) as f64);
        let cryo = TileCryo { lapse_rate: p.climate.lapse_rate, g: p.planet.g, meters_per_unit: p.peak_m / (1.0 - sea) };
        let fit = SCREEN_W as f64 / gw as f64;
        for (arm, g) in [("before", before), ("after", after)] {
            let tf = TileFields::new(&ctx, None).with_cryo(g, cryo);
            for (view, k, (cx, cy)) in [("x1", 1.0, (gw as f64 / 2.0, gh as f64 / 2.0)), ("x4", 4.0, c), ("x16", 16.0, c)] {
                let rgb = frame(&ctx, &tf, cx, cy, fit * k, p.tect.seed);
                write_png(&o.join(format!("{tag}_{arm}_{view}.png")), SCREEN_W, SCREEN_H, &rgb);
            }
        }
    }
}

/// Writes an RGB PNG with the `png` crate (already a dependency).
fn write_png(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().expect("png header").write_image_data(rgb).expect("png data");
}

/// One tile through the shipped path (`pyramid_tile_padded` then the water-aware colouriser); `volcano_appearance.rs`'s.
fn tile(ctx: &RenderCtx, tf: &TileFields, z: i32, col: u32, row: u32, seed: i32) -> (Vec<u8>, usize, usize, TileBounds) {
    let (gw, gh) = (ctx.gw, ctx.gh);
    let b = pyramid_tile_bounds(gw, gh, z, col, row);
    let n = pyramid_dims(z).cols as usize;
    let d = tile_dims(&Region { x: 0, y: 0, w: gw - 1, h: gh - 1 }, n, n, TILE_PX);
    let tb = TileBounds { x: b.x, y: b.y, w: b.w, h: b.h };
    let pad = render::tile_halo_px(ctx, d.w, d.h, tb);
    let opts = render::tile_amplify_opts(ctx, seed, cartalith_terrain::amplify::z_base_for_tile_size(TILE_PX));
    let (w, h, data) = pyramid_tile_padded(ctx.field, gw, gh, ChunkId::new(z as u32, col, row), TILE_PX, pad, &opts);
    let rgba = render::render_biome_tile_rgba_water(ctx, &data, None, w, h, pad, tb, tf, None);
    assert_eq!(rgba.len(), w * h * 4, "the colouriser refused the tile");
    (rgba, w, h, tb)
}

/// The view at `ppc` screen pixels per cell around `(gx, gy)`, child level morphed over its parent as the shell does.
fn frame(ctx: &RenderCtx, tf: &TileFields, gx: f64, gy: f64, ppc: f64, seed: i32) -> Vec<u8> {
    let z = pyramid_level_for_zoom(ppc, ctx.gw as f64, TILE_PX as f64, Some(MAX_LEVEL));
    let want = f64::max(1.0, ctx.gw as f64 * ppc / TILE_PX as f64);
    let t = (want.log2() - z as f64 + 0.5).clamp(0.0, 1.0);
    let morph = t * t * (3.0 - 2.0 * t);
    let child = level_frame(ctx, tf, gx, gy, ppc, seed, z);
    if z == 0 || morph >= 1.0 {
        return child;
    }
    let parent = level_frame(ctx, tf, gx, gy, ppc, seed, z - 1);
    child.iter().zip(&parent).map(|(&c, &p)| (p as f64 + (c as f64 - p as f64) * morph).round() as u8).collect()
}

/// A `SCREEN_W` x `SCREEN_H` RGB frame at pyramid level `z`, bilinear from the level's tiles; `volcano_appearance.rs`'s, wrapped in x on a world.
fn level_frame(ctx: &RenderCtx, tf: &TileFields, gx: f64, gy: f64, ppc: f64, seed: i32, z: i32) -> Vec<u8> {
    let (gw, gh) = (ctx.gw, ctx.gh);
    let n = pyramid_dims(z).cols;
    let step_x = (gw - 1) as f64 / n as f64;
    let step_y = (gh - 1) as f64 / n as f64;
    let mut cache: HashMap<(u32, u32), (Vec<u8>, usize, usize, TileBounds)> = HashMap::new();
    let mut out = vec![0u8; SCREEN_W * SCREEN_H * 3];
    for sy in 0..SCREEN_H {
        let cy = (gy + (sy as f64 + 0.5 - SCREEN_H as f64 / 2.0) / ppc).clamp(0.0, (gh - 1) as f64);
        let row = ((cy / step_y) as u32).min(n - 1);
        for sx in 0..SCREEN_W {
            let mut cx = gx + (sx as f64 + 0.5 - SCREEN_W as f64 / 2.0) / ppc;
            cx = if ctx.world { cx.rem_euclid((gw - 1) as f64) } else { cx.clamp(0.0, (gw - 1) as f64) };
            let col = ((cx / step_x) as u32).min(n - 1);
            let t = cache.entry((col, row)).or_insert_with(|| tile(ctx, tf, z, col, row, seed));
            let (rgba, w, h, tb) = (&t.0, t.1, t.2, t.3);
            let fx = ((cx - tb.x) / tb.w * (w - 1) as f64).clamp(0.0, (w - 1) as f64);
            let fy = ((cy - tb.y) / tb.h * (h - 1) as f64).clamp(0.0, (h - 1) as f64);
            let (x0, y0) = (fx as usize, fy as usize);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
            for c in 0..3 {
                let p = |x: usize, y: usize| rgba[(y * w + x) * 4 + c] as f64;
                let v = (p(x0, y0) * (1.0 - tx) + p(x1, y0) * tx) * (1.0 - ty) + (p(x0, y1) * (1.0 - tx) + p(x1, y1) * tx) * ty;
                out[(sy * SCREEN_W + sx) * 3 + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}
