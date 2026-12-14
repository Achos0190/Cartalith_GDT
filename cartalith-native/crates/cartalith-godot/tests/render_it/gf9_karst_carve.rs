//! Owner Ruling IU item 1 (2026-12-05): `geology_karst` and `geology_carve` are on for new worlds
//! (`params::defaults()`, processes off). An **ignored measurement** of what that switch-on moves, on two app worlds:
//! the owner's 40 075 km world (seed 810621, 2048 x 1024, 36 plates, the Ruling IQ harness's) and an 800 km region
//! (seed 71077345, 2048 x 1311, 14 plates; GF-9's table's seed with the most karst depressions, 3 604).
//!
//! Arms: `app` (`params::defaults()`, both on), `karst` (carve off), `carve` (karst off) and `off` (both off: the app
//! before the ruling). Per arm it prints B8's readings (`GEOLOGY_FIRST_SCOPE.md` §5.2: ocean cells on river paths,
//! % of river path cells that are lake, count of 4-connected 1-3-cell lakes), the lake body and lake cell counts, the
//! river path cell count, and against `off` the cells whose field fell by more than 1 m and how many river path cells
//! moved. With `GF9_OUT` set it writes frames through the shipped tile path (`pyramid_tile_padded` then
//! `render_biome_tile_rgba_water`, Quality under Satellite) of `app` and `off` at x1 (fit), x4 and x16 of fit about
//! two centres: the 64-cell block with the most cells the karst alone lowered by more than 1 m away from its rivers
//! (`karst` against `off`), and the block with the most river cells the carve alone lowered (`carve` against `off`);
//! a switch that moved no cell gets no frame. The shell's composite (overlays, labels) is not drawn.
//!
//! Run: `GF9_OUT=<dir> cargo test --release -p cartalith-godot --test render_it gf9_karst_carve:: -- --ignored --nocapture`.
//! The input of `docs/evidence/gf9-karst-carve-on-2026-12-05/`. Must never assert a number.

// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use std::collections::{HashMap, HashSet};

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_engine::WorldState;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

/// The app's tile edge in pixels, `lod_bridge::TILE_PX` restated (a test target cannot share it; `zoom_detail_ladder.rs` does the same).
const TILE_PX: usize = 256;
/// The deepest pyramid level measured: `lod_bridge::BASE_MAX_LEVEL`'s restatement, as in `zoom_detail_ladder.rs`.
const MAX_LEVEL: i32 = 10;
/// The frame width in pixels: the render assessment's own capture width (`zoom_detail_ladder.rs`'s `SCREEN_W`, the map viewport at its window).
const SCREEN_W: usize = 950;
/// The frame height in pixels. A labelled judgement (this harness's own frame; `zoom_detail_ladder.rs` uses 858): not the assessment's height, so a figure from here is not comparable with the ladder's.
const SCREEN_H: usize = 730;

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn measure_gf9_karst_and_carve_on() {
    let out = std::env::var("GF9_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("GF9_OUT");
    }
    let worlds: [(&str, i32, f64, usize, usize, bool, usize); 2] =
        [("world40k", 810621, 40_075.0, 2048, 1024, true, 36), ("region800", 71077345, 800.0, 2048, 1311, false, 14)];
    for &(tag, seed, km, gw, gh, world, plates) in &worlds {
        let make = |karst: bool, carve: bool| {
            let mut p = params::defaults();
            assert!(p.geology_karst && p.geology_carve && !p.geology_processes, "premise: Ruling IU item 1's defaults");
            p.gw = gw;
            p.gh = gh;
            p.tect.seed = seed;
            p.map_width_km = km;
            p.world = world;
            p.use_gpu = false;
            p.tect.plates = plates as _;
            p.geology_karst = karst;
            p.geology_carve = carve;
            cartalith_engine::resolve_peak(&mut p);
            let ws = cartalith_engine::generate_terrain(&p);
            (p, ws)
        };
        let arms = [("app", make(true, true)), ("karst", make(true, false)), ("carve", make(false, true)), ("off", make(false, false))];
        let off = &arms[3].1 .1;
        let mpu = arms[0].1 .0.peak_m / (1.0 - off.sea_level);
        let off_paths = river_paths(off, gw, gh, km);
        for (arm, (p, ws)) in &arms {
            let sea = ws.sea_level;
            let class = cartalith_civ::build_water_bodies(&ws.field, gw, gh, sea, world, Some(&ws.rainfall)).classification;
            let paths = river_paths(ws, gw, gh, km);
            let (ocean, lake_on_path) = paths.iter().fold((0, 0), |(o, l), &i| (o + (class[i] == 1) as usize, l + (class[i] == 2) as usize));
            let (bodies, small) = lake_bodies(&class, gw, gh);
            let lake_cells = class.iter().filter(|&&c| c == 2).count();
            let lowered = (0..gw * gh).filter(|&i| (off.field[i] - ws.field[i]) as f64 * mpu > 1.0).count();
            let moved = paths.symmetric_difference(&off_paths).count();
            println!(
                "GF9 {tag} arm {arm:5}: peak_m {:.0} | B8 ocean on paths {ocean}; lake {:.3} % of {} path cells; 1-3-cell lakes {small} | lakes {bodies} bodies, {lake_cells} cells | vs off: {lowered} cells lowered > 1 m, {moved} river path cells moved",
                p.peak_m,
                100.0 * lake_on_path as f64 / paths.len().max(1) as f64,
                paths.len()
            );
        }
        let Some(o) = out.as_ref() else { continue };
        // Centres: the 64 x 64-cell block (at least 64 cells from the edge) holding the most land cells that switch
        // alone lowered by more than 1 m off its own river paths (and their 2-cell margin), so a karst frame shows
        // depressions rather than a channel whose runoff the karst thinned; the carve's is taken on the paths.
        let centre = |ws: &WorldState, on_paths: bool| {
            let paths = river_paths(ws, gw, gh, km);
            let mut near = vec![false; gw * gh];
            for &i in &paths {
                let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                for dy in -2..=2i64 {
                    for dx in -2..=2i64 {
                        let (xx, yy) = (x + dx, y + dy);
                        if xx >= 0 && yy >= 0 && (xx as usize) < gw && (yy as usize) < gh {
                            near[yy as usize * gw + xx as usize] = true;
                        }
                    }
                }
            }
            let mut best = (0usize, (gw as f64 / 2.0, gh as f64 / 2.0));
            for by in (64..gh.saturating_sub(128)).step_by(32) {
                for bx in (64..gw.saturating_sub(128)).step_by(32) {
                    let mut n = 0;
                    for y in by..by + 64 {
                        for x in bx..bx + 64 {
                            let i = y * gw + x;
                            n += (off.field[i] as f64 > off.sea_level && near[i] == on_paths && (off.field[i] - ws.field[i]) as f64 * mpu > 1.0) as usize;
                        }
                    }
                    if n > best.0 {
                        best = (n, ((bx + 32) as f64, (by + 32) as f64));
                    }
                }
            }
            best
        };
        let picks = [("karst", centre(&arms[1].1 .1, false)), ("carve", centre(&arms[2].1 .1, true))];
        println!("GF9 {tag} centres (changed cells in the block, centre): {picks:?}");
        // A switch that changed no cell has nothing to frame (the carve at 40 075 km: see the module doc).
        let centres: Vec<(&str, (f64, f64))> = picks.iter().filter(|(_, (n, _))| *n > 0).map(|&(c, (_, xy))| (c, xy)).collect();
        for (arm, (p, ws)) in [&arms[0], &arms[3]] {
            let sea = ws.sea_level;
            let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
            a.npr.peak_m = p.peak_m;
            let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
            let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, world, None, ws.volcanoes.as_deref().map(|v| v.as_slice())).classification;
            let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, &a, Some(km));
            let ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, 55.0, 5.0, a.clone(), &pre)
                .expect("context")
                .with_lithology(&lith)
                .with_lakes(&lakes);
            let tf = TileFields::new(&ctx, None);
            let fit = SCREEN_W as f64 / gw as f64;
            for &(cname, (cx, cy)) in &centres {
                for (view, k) in [("x1", 1.0), ("x4", 4.0), ("x16", 16.0)] {
                    let rgb = frame(&ctx, &tf, cx, cy, fit * k, p.tect.seed);
                    write_png(&o.join(format!("{tag}_{cname}_{arm}_{view}.png")), SCREEN_W, SCREEN_H, &rgb);
                }
            }
        }
    }
}

/// The cells of every river path `get_rivers(1)` draws from (`river_entities`, min order 1), each run's last point
/// (the trunk's or the sea cell) left out, as `gf0_geology_harness.rs`'s `b8` walks them.
fn river_paths(ws: &WorldState, gw: usize, gh: usize, km: f64) -> HashSet<usize> {
    let (Some(order), Some(ch)) = (ws.stream_order.as_ref(), ws.channels.as_ref()) else {
        return HashSet::new();
    };
    let rivers = cartalith_hydrology::river_entities(
        order,
        &ch.recv,
        &ws.flow_discharge,
        &ws.field,
        gw,
        gh,
        1,
        cartalith_hydrology::river_flow_thresh(gw, gh, gw, km),
        cartalith_hydrology::river_width_scale_k(km),
        false,
    );
    rivers
        .iter()
        .flat_map(|r| r.pts.iter().take(r.pts.len().saturating_sub(1)).map(|&(x, y)| (y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1)))
        .collect()
}

/// `(lake bodies, of which 1-3 cells)`: 4-connected bodies of class 2, as `_lake_totals` counts them.
fn lake_bodies(class: &[u8], gw: usize, gh: usize) -> (usize, usize) {
    let mut seen = vec![false; gw * gh];
    let (mut bodies, mut small) = (0, 0);
    let mut stack = Vec::new();
    for s0 in 0..gw * gh {
        if class[s0] != 2 || seen[s0] {
            continue;
        }
        seen[s0] = true;
        stack.push(s0);
        let mut k = 0usize;
        while let Some(i) = stack.pop() {
            k += 1;
            let (x, y) = (i % gw, i / gw);
            for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < gw, i + 1), (y > 0, i.wrapping_sub(gw)), (y + 1 < gh, i + gw)] {
                if ok && class[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        bodies += 1;
        small += (k <= 3) as usize;
    }
    (bodies, small)
}

/// Writes an RGB PNG with the `png` crate (already a dependency).
fn write_png(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().expect("png header").write_image_data(rgb).expect("png data");
}

/// One tile through the shipped path; `iq_snowline_gully.rs`'s, unchanged.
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

/// The view at `ppc` screen pixels per cell around `(gx, gy)`, child level morphed over its parent as the shell does;
/// `iq_snowline_gully.rs`'s, unchanged.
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

/// A `SCREEN_W` x `SCREEN_H` RGB frame at pyramid level `z`, bilinear from the level's tiles, wrapped in x on a world;
/// `iq_snowline_gully.rs`'s, unchanged.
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
