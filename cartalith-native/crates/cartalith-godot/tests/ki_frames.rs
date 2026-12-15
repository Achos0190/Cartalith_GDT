//! Ruling KI (owner, 2026-12-13, "Fix before refactor"): before/after frames of the frozen-land fix
//! (`WorldParams::hypsometry_ki`), an **ignored measurement** that asserts nothing: the frames of
//! `cartalith-native/docs/evidence/frozen-heights-ki-2026-12-13/`.
//!
//! Worlds: the app's parameters (`params::defaults()`, a Classic world: the New World dialog's default), CPU, the peak
//! resolved as `WorldGen::generate_sized` does, at the widths in `KI_FRAME_KM` (default 800, 1 200, 2 400 km),
//! `KI_FRAME_GW` cells wide (default 2048; the reference grid's height), on the seeds in `KI_FRAME_SEEDS` (default
//! 51203, 483920). `KI_FRAME_EARTH=1` makes them the New World dialog's Earth-like World Structure archetype instead.
//! Arms: `before` (`hypsometry_ki` off: the app before Ruling KI) and `after` (on). `KI_FRAME_KQ=1` switches
//! `hypsometry_kq` between the arms instead (Ruling KQ (d); KI on in both) and centres `lake` on the `after` arm's
//! largest lake, because `before` has lost its lakes there (`docs/evidence/belt-lakes-51203-2026-12-15/`).
//!
//! Per world and arm it writes frames through the shipped tile path (`pyramid_tile_padded`, then
//! `render_biome_tile_rgba_water`, Quality tier, Satellite look, the world's lakes drawn as the app classifies them, water balance included), with the river network
//! traced from the world's own stream order (`cartalith_hydrology::trace_river_polylines`, order 3 and up) drawn
//! over it in blue, because the app draws rivers as an overlay the tile path leaves out: `x1` (the whole map), and
//! `x4` and `x16` about two spots chosen on the pair and kept for both arms (moved inward where the frame would leave the
//! map), so each pair frames the same ground:
//! `cold`, the centre of the 32 x 32-cell block where the most land changes between frozen and not; `lake`, the middle
//! cell of the `before` arm's largest lake. Files `<km>_s<seed>_<arm>_<view>.png` under `KI_FRAME_OUT`. A `KIF` line
//! per arm prints the land share, frozen land share, lake cells and river polylines.
//!
//! Run: `KI_FRAME_OUT=<dir> cargo test --release -p cartalith-godot --test ki_frames -- --ignored --nocapture`.
//! Must never assert a number.

#[path = "../src/render.rs"]
#[allow(dead_code)]
mod render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_engine::{WorldParams, WorldState};
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

/// The app's tile edge in pixels (`lod_bridge::TILE_PX`, restated as `mrb_belts.rs` does).
const TILE_PX: usize = 256;
/// The deepest pyramid level drawn (`lod_bridge::BASE_MAX_LEVEL`, restated).
const MAX_LEVEL: i32 = 10;
/// Frame size in pixels (`mrb_belts.rs`'s, the map viewport at its window).
const SCREEN_W: usize = 950;
/// See [`SCREEN_W`].
const SCREEN_H: usize = 730;
/// The block, in cells, over which the `cold` spot counts land that changes between frozen and not. Judgement: about a
/// x4 frame's width at 2048 cells (950 px / (950 / 2048 x 4) = 512 cells), so a sixteenth of it.
const BLOCK: usize = 32;

/// The app's parameters for one world: `params::defaults()` (or the Earth-like archetype), CPU, the switch under test
/// (`kq`: Ruling KQ (d)'s, else Ruling KI's) as the arm says (`on`), the peak resolved.
fn world_params(seed: i32, km: f64, gw: usize, gh: usize, earth: bool, kq: bool, on: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (gw, gh, seed, km, false);
    if earth {
        // `ARCHETYPES`' `earth` row (cartalith-godot/src/lib.rs), derived as the New World dialog does.
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if kq {
        p.hypsometry_kq = on;
    } else {
        p.hypsometry_ki = on;
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn ki_frames() {
    let out = std::path::PathBuf::from(std::env::var("KI_FRAME_OUT").expect("KI_FRAME_OUT: where the frames go"));
    std::fs::create_dir_all(&out).expect("KI_FRAME_OUT");
    let list = |key: &str, dflt: &str| -> Vec<f64> { std::env::var(key).unwrap_or_else(|_| dflt.into()).split(',').filter_map(|s| s.trim().parse().ok()).collect() };
    let seeds = list("KI_FRAME_SEEDS", "51203,483920");
    let kms = list("KI_FRAME_KM", "800,1200,2400");
    let gw = list("KI_FRAME_GW", "2048").first().map_or(2048, |&g| g as usize);
    let earth = std::env::var("KI_FRAME_EARTH").is_ok_and(|v| v == "1");
    let kq = std::env::var("KI_FRAME_KQ").is_ok_and(|v| v == "1");
    // The reference grid's height for a region (`reference_grid_h`: 2048 x 1311), restated.
    let gh = (gw as f64 * 1311.0 / 2048.0).round() as usize;
    for &seed in &seeds {
        for &km in &kms {
            let arms: Vec<(&str, WorldParams, WorldState)> = [("before", false), ("after", true)]
                .into_iter()
                .map(|(name, on)| {
                    let p = world_params(seed as i32, km, gw, gh, earth, kq, on);
                    let ws = cartalith_engine::generate_terrain(&p);
                    (name, p, ws)
                })
                .collect();
            let lakes: Vec<Vec<u8>> = arms
                .iter()
                .map(|(_, p, ws)| {
                    // The app's lake classification: the flood with the world's water balance (Ruling ET, JN).
                    let bal = render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature);
                    render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), bal).classification
                })
                .collect();
            let land_frozen = |k: usize, i: usize| -> Option<bool> {
                let ws = &arms[k].2;
                (ws.field[i] as f64 > ws.sea_level && lakes[k][i] == 0).then(|| ws.temperature[i] < 0.0)
            };
            // `cold`: the block where the most land changes between frozen and not.
            let (bw, bh) = (gw.div_ceil(BLOCK), gh.div_ceil(BLOCK));
            let mut count = vec![0usize; bw * bh];
            for i in 0..gw * gh {
                if let (Some(a), Some(b)) = (land_frozen(0, i), land_frozen(1, i))
                    && a != b
                {
                    count[(i / gw / BLOCK) * bw + (i % gw) / BLOCK] += 1;
                }
            }
            let best = (0..count.len()).max_by_key(|&b| count[b]).unwrap_or(0);
            let cold = (((best % bw) * BLOCK + BLOCK / 2) as f64, ((best / bw) * BLOCK + BLOCK / 2) as f64);
            // `lake`: the middle cell of the before arm's (Ruling KQ: the after arm's) largest lake (4-connected).
            let lake = largest_lake_middle(&lakes[usize::from(kq)], gw, gh).unwrap_or((gw as f64 / 2.0, gh as f64 / 2.0));
            for (k, (name, p, ws)) in arms.iter().enumerate() {
                let sea = ws.sea_level;
                let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
                a.npr.peak_m = p.peak_m;
                // As the app does: which rule classified the lakes. Without it the tile path reads the rain gate and
                // leaves a balanced lake in dry country undrawn (the Ruling KI sheets were made without it).
                (a.lake_balance, a.lake_inflow_fill) = (p.lake_balance, p.lake_inflow_fill);
                let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
                let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, &a, Some(km));
                let ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, 55.0, 5.0, a.clone(), &pre)
                    .expect("context")
                    .with_lithology(&lith)
                    .with_lakes(&lakes[k]);
                let tf = TileFields::new(&ctx, None);
                let rivers = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                    (Some(o), Some(ch)) => cartalith_hydrology::trace_river_polylines(o, &ch.recv, gw, gh, 3),
                    _ => Vec::new(),
                };
                let land = (0..gw * gh).filter(|&i| land_frozen(k, i).is_some()).count();
                let frozen = (0..gw * gh).filter(|&i| land_frozen(k, i) == Some(true)).count();
                println!(
                    "KIF {km} km s{seed} {name}: land {:.2}% frozen_land {:.2}% lake_cells {} rivers {} | cold at {:.0},{:.0} ({} cells change) lake at {:.0},{:.0}",
                    100.0 * land as f64 / (gw * gh) as f64,
                    100.0 * frozen as f64 / land.max(1) as f64,
                    lakes[k].iter().filter(|&&v| v == 2).count(),
                    rivers.len(),
                    cold.0,
                    cold.1,
                    count[best],
                    lake.0,
                    lake.1,
                );
                let fit = SCREEN_W as f64 / gw as f64;
                let views = [("x1", 1.0, (gw as f64 / 2.0, gh as f64 / 2.0)), ("cold_x4", 4.0, cold), ("cold_x16", 16.0, cold), ("lake_x4", 4.0, lake), ("lake_x16", 16.0, lake)];
                // A spot near the map's edge is moved inward until the frame lies on the map (the edge rows are clamped
                // stripes, not terrain); a frame larger than the map stays centred on it.
                let keep_in = |c: f64, half: f64, len: usize| if 2.0 * half >= len as f64 { len as f64 / 2.0 } else { c.clamp(half, len as f64 - half) };
                for (view, z, (cx, cy)) in views {
                    let ppc = fit * z;
                    let (cx, cy) = (keep_in(cx, SCREEN_W as f64 / 2.0 / ppc, gw), keep_in(cy, SCREEN_H as f64 / 2.0 / ppc, gh));
                    let mut rgb = frame(&ctx, &tf, cx, cy, ppc, seed as i32);
                    draw_rivers(&mut rgb, &rivers, |x, y| lakes[k][(y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1)] != 0, cx, cy, ppc, z);
                    write_png(&out.join(format!("{km}_s{seed}_{name}_{view}.png")), SCREEN_W, SCREEN_H, &rgb);
                }
            }
        }
    }
}

/// The middle cell (the member nearest the mean) of the largest 4-connected lake in a `water_bodies` grid (`2` =
/// lake); `None` when there is no lake.
fn largest_lake_middle(wb: &[u8], gw: usize, gh: usize) -> Option<(f64, f64)> {
    let mut seen = vec![false; wb.len()];
    let mut best: Vec<usize> = Vec::new();
    for s in 0..wb.len() {
        if wb[s] != 2 || seen[s] {
            continue;
        }
        let (mut cells, mut stack) = (Vec::new(), vec![s]);
        seen[s] = true;
        while let Some(i) = stack.pop() {
            cells.push(i);
            let (x, y) = (i % gw, i / gw);
            for j in [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                if wb[j] == 2 && !seen[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if cells.len() > best.len() {
            best = cells;
        }
    }
    if best.is_empty() {
        return None;
    }
    let n = best.len() as f64;
    let (mx, my) = (best.iter().map(|&i| (i % gw) as f64).sum::<f64>() / n, best.iter().map(|&i| (i / gw) as f64).sum::<f64>() / n);
    best.iter().map(|&i| ((i % gw) as f64, (i / gw) as f64)).min_by(|a, b| ((a.0 - mx).powi(2) + (a.1 - my).powi(2)).total_cmp(&((b.0 - mx).powi(2) + (b.1 - my).powi(2))))
}

/// Draws river polylines (cell coordinates) into an RGB frame centred on `(gx, gy)` at `ppc` pixels per cell, in a
/// river blue, with a square brush of radius `floor(zoom / 8)` pixels (one pixel at x1 and x4, five at x16), so before
/// and after frames show their networks in the same ink. `wet` says whether a point (cell coordinates) lies on a lake or
/// the sea: nothing is drawn there, because a lake is one sheet of water. The traced chain itself runs on across a lake to
/// its outflow; the app cuts its strokes at the shore the same way (`river_stroke::stroke_pieces`).
fn draw_rivers(rgb: &mut [u8], rivers: &[Vec<(f64, f64)>], wet: impl Fn(f64, f64) -> bool, gx: f64, gy: f64, ppc: f64, zoom: f64) {
    let r = (zoom / 8.0).floor() as i64;
    let to_px = |(x, y): (f64, f64)| ((x - gx) * ppc + SCREEN_W as f64 / 2.0, (y - gy) * ppc + SCREEN_H as f64 / 2.0);
    for line in rivers {
        for seg in line.windows(2) {
            let (a, b) = (to_px(seg[0]), to_px(seg[1]));
            let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as usize).max(1);
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                if wet(seg[0].0 + (seg[1].0 - seg[0].0) * t, seg[0].1 + (seg[1].1 - seg[0].1) * t) {
                    continue;
                }
                let (px, py) = ((a.0 + (b.0 - a.0) * t).round() as i64, (a.1 + (b.1 - a.1) * t).round() as i64);
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (x, y) = (px + dx, py + dy);
                        if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
                            let o = (y as usize * SCREEN_W + x as usize) * 3;
                            rgb[o..o + 3].copy_from_slice(&[40, 90, 200]);
                        }
                    }
                }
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

/// One tile through the shipped path (`pyramid_tile_padded` then the water-aware colouriser); `mrb_belts.rs`'s.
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

/// The view at `ppc` screen pixels per cell around `(gx, gy)`, child level morphed over its parent as the shell does
/// (`mrb_belts.rs`'s).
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

/// A `SCREEN_W` x `SCREEN_H` RGB frame at pyramid level `z`, bilinear from the level's tiles (`mrb_belts.rs`'s).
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
