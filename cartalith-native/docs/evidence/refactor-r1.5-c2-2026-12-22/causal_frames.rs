//! The frames of C-2 (OG-10): the same ground before and after, through the shipped tile path. Wired in by `measure.py` beside
//! `causal_measure.rs`, never committed into the crate. The drawing functions below [`frames`] are `tests/ki_frames.rs`', word for
//! word (a test target's code cannot be used from here); [`frames`] adds the drawn ice, the maar lakes and the volcano look the app's
//! tiles have. Rivers are drawn over it as there, because the app draws them as an overlay.
//!
//! Spots, chosen on the pair and kept for both arms: `moved`, the 32-cell block of land whose height changed most in sum; `calm`, the
//! block with rivers where it changed least; `ice`, the block with the most drawn ice (none on a warm world); `lake`, the after
//! arm's largest lake; `mouth`, the biggest river mouth the coast hold lifted before; `volcano`, the block with most volcanic ground among those that changed. Prints one `CTF|` line a spot.

use crate::render::{self, GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileCryo, TileFields, LOOK_SATELLITE};
use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_engine::{WorldParams, WorldState};
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use std::collections::HashMap;

/// `lod_bridge::TILE_PX`, `lod_bridge::BASE_MAX_LEVEL` and the frame's size, as `ki_frames.rs` restates them.
const TILE_PX: usize = 256;
const MAX_LEVEL: i32 = 10;
const SCREEN_W: usize = 950;
const SCREEN_H: usize = 730;
/// The block a spot is chosen over, in cells (`ki_frames.rs`').
const BLOCK: usize = 32;

/// The frames of one world: `<dir>/<tag>_<spot>_x<zoom>_<arm>.png` at x1 (whole map), x4, x16 and x64.
pub(super) fn frames(dir: &str, tag: &str, seed: i32, arms: &[(&str, &WorldParams, &WorldState, &Vec<u8>); 2]) {
    let (gw, gh) = (arms[0].1.gw, arms[0].1.gh);
    let (bw, bh) = (gw / BLOCK, gh / BLOCK);
    let (a, b) = (arms[0].2, arms[1].2);
    let mpu = arms[0].1.peak_m / (1.0 - a.sea_level);
    let ice: Vec<Vec<f32>> = arms.iter().map(|(_, p, ws, _)| {
        let rows = cartalith_engine::glacial_ela_rows(gh, p.world, ws.sea_level, p);
        render::build_glacier_potential_rows(&ws.field, &ws.temperature, Some(&ws.flow_discharge), gw, gh, &rows, p.map_width_km / gw as f64, p.world)
    }).collect();
    // Per block: land cells, summed height change in metres, river cells, drawn ice cells, volcanic cells.
    let mut sums = vec![[0f64; 5]; bw * bh];
    for i in 0..gw * gh {
        let (x, y) = (i % gw / BLOCK, i / gw / BLOCK);
        if x >= bw || y >= bh || f64::from(b.field[i]) <= b.sea_level {
            continue;
        }
        let s = &mut sums[y * bw + x];
        s[0] += 1.0;
        s[1] += (f64::from(b.field[i]) - f64::from(a.field[i])).abs() * mpu;
        s[2] += f64::from(b.stream_order.as_ref().is_some_and(|o| o[i] >= 2) as u8);
        s[3] += f64::from((ice[1][i] > 0.5) as u8);
        s[4] += f64::from((b.volcanic_field[i] > 0.0) as u8);
    }
    // The best block by `score` (`None`: not a candidate); blocks off the map's rim only, so a x4 frame is mostly land and map.
    let pick = |score: &dyn Fn(&[f64; 5]) -> Option<f64>| -> Option<(f64, f64)> {
        let mut best: Option<(f64, usize)> = None;
        for k in 0..sums.len() {
            let (x, y) = (k % bw, k / bw);
            if x < 2 || y < 2 || x + 2 >= bw || y + 2 >= bh {
                continue;
            }
            if let Some(v) = score(&sums[k]) && best.is_none_or(|b| v > b.0) {
                best = Some((v, k));
            }
        }
        best.map(|(_, k)| (((k % bw) * BLOCK + BLOCK / 2) as f64, ((k / bw) * BLOCK + BLOCK / 2) as f64))
    };
    // The biggest river whose mouth the coast hold lifted in the before arm (C-3): carved to the sea or under it, then one metre above it.
    let metre = (a.sea_level + cartalith_terrain::geology::m_to_norm(1.0, a.sea_level, arms[0].1.peak_m)) as f32;
    let (mask, floor, order) = (a.river_mask.as_ref().unwrap(), a.river_floor.as_ref().unwrap(), a.stream_order.as_ref().unwrap());
    let mouth = (0..gw * gh).filter(|&i| mask[i] != 0 && f64::from(floor[i]) <= a.sea_level && a.field[i] == metre).max_by_key(|&i| order[i]).map(|i| ((i % gw) as f64, (i / gw) as f64));
    let full = (BLOCK * BLOCK) as f64;
    let spots: Vec<(&str, (f64, f64))> = [
        ("moved", pick(&|s| (s[0] > 0.8 * full).then_some(s[1]))),
        ("calm", pick(&|s| (s[0] > 0.95 * full && s[2] > 8.0).then_some(-s[1]))),
        ("ice", pick(&|s| (s[3] > 40.0).then_some(s[3]))),
        ("volcano", pick(&|s| (s[4] > 0.3 * full).then_some(s[1]))),
        ("lake", largest_lake_middle(arms[1].3, gw, gh)),
        ("mouth", mouth),
    ].into_iter().filter_map(|(n, s)| s.map(|s| (n, s))).collect();
    for (n, (x, y)) in &spots {
        println!("CTF|{tag}|{n}|x={x:.0}|y={y:.0}");
    }
    for (k, (arm, p, ws, wb)) in arms.iter().enumerate() {
        let (sea, km) = (ws.sea_level, p.map_width_km);
        let mut look = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        look.npr.peak_m = p.peak_m;
        (look.lake_balance, look.lake_inflow_fill) = (p.lake_balance, p.lake_inflow_fill);
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
        let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, &look, Some(km));
        let table = ws.volcanoes.as_ref();
        let index = table.map(|v| render::volcano_index_for(v, &ws.field, gw, gh, sea, Some(km), &look));
        let mut ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, p.climate.lat_n, p.climate.lat_s, look.clone(), &pre)
            .expect("context").with_lithology(&lith).with_lakes(wb);
        if let Some(v) = index.as_ref() {
            ctx = ctx.with_volcanoes(v);
        }
        let cryo = TileCryo { lapse_rate: p.climate.lapse_rate, g: p.planet.g, meters_per_unit: p.peak_m / (1.0 - sea) };
        let tf = TileFields::new(&ctx, None).with_cryo(ice[k].clone(), cryo).with_maar_lakes(&ctx, table.map(|v| v.as_slice()));
        let rivers = cartalith_hydrology::trace_river_polylines(ws.stream_order.as_ref().unwrap(), &ws.channels.as_ref().unwrap().recv, gw, gh, 1);
        let big = cartalith_hydrology::trace_river_polylines(ws.stream_order.as_ref().unwrap(), &ws.channels.as_ref().unwrap().recv, gw, gh, 3);
        let fit = SCREEN_W as f64 / gw as f64;
        let keep_in = |c: f64, half: f64, len: usize| if 2.0 * half >= len as f64 { len as f64 / 2.0 } else { c.clamp(half, len as f64 - half) };
        let whole = [("whole", (gw as f64 / 2.0, gh as f64 / 2.0), 1.0)];
        for (n, (cx, cy), z) in whole.into_iter().chain(spots.iter().flat_map(|(n, s)| [4.0, 16.0, 64.0].map(|z| (*n, *s, z)))) {
            let ppc = fit * z;
            let (cx, cy) = (keep_in(cx, SCREEN_W as f64 / 2.0 / ppc, gw), keep_in(cy, SCREEN_H as f64 / 2.0 / ppc, gh));
            let mut rgb = frame(&ctx, &tf, cx, cy, ppc, seed);
            draw_rivers(&mut rgb, if z < 16.0 { &big } else { &rivers }, |x, y| wb[(y as usize).min(gh - 1) * gw + (x as usize).min(gw - 1)] != 0, cx, cy, ppc, z.min(24.0));
            write_png(&std::path::Path::new(dir).join(format!("{tag}_{n}_x{z}_{arm}.png")), SCREEN_W, SCREEN_H, &rgb);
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
