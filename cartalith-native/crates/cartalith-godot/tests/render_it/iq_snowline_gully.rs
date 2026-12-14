//! Owner Ruling IQ items 1 and 2 (2026-12-01): an **ignored measurement** of the glacial snowline in metres
//! (`passes.glacial_ela`) and the irregular gully lattice (`tect.orogen_gully_irregular`), on the owner's world
//! (seed 810621, 2048 x 1024, 40 075 km, 36 plates as New World's Classic count writes) and an 800 km region
//! (2048 x 1311, 14 plates). Arms: `app` (`params::defaults()`, both on), `ela_off`, `gully_off`, `both_off` (today
//! before the ruling). Per arm it prints:
//! - the glacial kernel's gate (`h >= snowline` and `T < 0`, `glacial_core`) on belt cells (`orogen_belt_weight` at
//!   0.5) by |latitude| band, with the arm's own snowline (`glacial_ela_rows` or the share), on the final field;
//! - the gully regularity: crest spacing along rows and columns inside the belt on the field less a 6-cell box blur
//!   (a crest is a cell above both neighbours), as mean (km) and coefficient of variation;
//! - with `IQ_OUT` set, frames at fit, x3.3 and x7.4 of fit about the highest belt cell, through the shipped tile path
//!   (`pyramid_tile_padded` then `render_biome_tile_rgba_water`, Quality under Satellite, the world's `peak_m`), as
//!   `<world>_<arm>_<view>.png`. The shell's composite (overlays, labels) is not drawn.
//!
//! Run: `IQ_OUT=<dir> cargo test --release -p cartalith-godot --test render_it iq_snowline_gully:: -- --ignored --nocapture`.
//! The input of `docs/evidence/gully-snowline-iq-2026-12-01/`. Must never assert a number.

// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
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
fn measure_iq_snowline_and_gullies() {
    let out = std::env::var("IQ_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("IQ_OUT");
    }
    let worlds: Vec<(&str, f64, usize, usize, bool, usize)> = vec![("world40k", 40_075.0, 2048, 1024, true, 36), ("region800", 800.0, 2048, 1311, false, 14)];
    let only = std::env::var("IQ_WORLDS").ok();
    let arms: Vec<String> = std::env::var("IQ_ARMS").unwrap_or_else(|_| "app;ela_off;gully_off;both_off".into()).split(';').map(str::to_string).collect();
    for &(tag, km, gw, gh, world, plates) in &worlds {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| w == tag)) {
            continue;
        }
        let mut centre: Option<(f64, f64)> = None;
        for arm in &arms {
            let mut p = params::defaults();
            p.gw = gw;
            p.gh = gh;
            p.tect.seed = 810621;
            p.map_width_km = km;
            p.world = world;
            p.use_gpu = false;
            p.tect.plates = plates as _;
            match arm.as_str() {
                "app" => {}
                "ela_off" => p.passes.glacial_ela = false,
                "gully_off" => p.tect.orogen_gully_irregular = false,
                "both_off" => {
                    p.passes.glacial_ela = false;
                    p.tect.orogen_gully_irregular = false;
                }
                other => panic!("unknown arm {other:?}"),
            }
            cartalith_engine::resolve_peak(&mut p);
            let ws = cartalith_engine::generate_terrain(&p);
            let belt = cartalith_engine::orogen_belt_weight(&p);
            let sea = ws.sea_level;
            let f = &ws.field;
            // The arm's own snowline per row.
            let rows: Vec<f64> = if p.passes.glacial_ela {
                cartalith_engine::glacial_ela_rows(gh, world, sea, &p)
            } else {
                vec![sea + (1.0 - sea) * p.passes.glacial_snowline; gh]
            };
            let lat = |y: usize| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s);
            let bands = [(0.0, 20.0), (20.0, 45.0), (45.0, 90.1)];
            let mut bc = [(0usize, 0usize); 3];
            let mut land = (0usize, 0usize);
            // The same share weighted by cos(latitude), the ground each row of an equirectangular grid stands for.
            let mut land_area = (0f64, 0f64);
            for y in 0..gh {
                let a = lat(y).abs();
                for x in 0..gw {
                    let i = y * gw + x;
                    if (f[i] as f64) <= sea {
                        continue;
                    }
                    let gate = (f[i] as f64) >= rows[y] && ws.temperature[i] < 0.0;
                    land.0 += 1;
                    land.1 += gate as usize;
                    let wa = lat(y).to_radians().cos().max(0.0);
                    land_area.0 += wa;
                    land_area.1 += wa * gate as u8 as f64;
                    if belt.len() == gw * gh && belt[i] >= 0.5 {
                        let k = bands.iter().position(|&(lo, hi)| a >= lo && a < hi).unwrap_or(2);
                        bc[k].0 += 1;
                        bc[k].1 += gate as usize;
                    }
                }
            }
            let mpu = p.peak_m / (1.0 - sea);
            let ela_eq = (rows[gh / 2] - sea) * mpu;
            print!("IQ {tag} arm {arm}: peak_m {:.0} sea {sea:.3} snowline@mid-row {ela_eq:.0} m | land glacial-gate {:.2}% of cells, {:.2}% of area |", p.peak_m, 100.0 * land.1 as f64 / land.0.max(1) as f64, 100.0 * land_area.1 / land_area.0.max(1e-12));
            for (k, &(lo, hi)) in bands.iter().enumerate() {
                print!(" belt |lat| {lo:.0}-{hi:.0}: {} cells {:.1}% |", bc[k].0, 100.0 * bc[k].1 as f64 / bc[k].0.max(1) as f64);
            }
            // Gully regularity: crests of a band-pass of the field (a 2-cell box mean less an 8-cell one, so the
            // first gully lattice's 6-cell ribs pass and the finer octaves and the swell do not), inside the belt.
            let (r_lo, r) = (2i64, 8i64);
            let at = |x: i64, y: i64| -> f64 {
                let x = if world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) };
                f[y.clamp(0, gh as i64 - 1) as usize * gw + x as usize] as f64
            };
            let mut hp = vec![0f64; gw * gh];
            for y in 0..gh as i64 {
                for x in 0..gw as i64 {
                    let mean = |r: i64| {
                        let mut s = 0.0;
                        for d in -r..=r {
                            s += at(x + d, y) + at(x, y + d);
                        }
                        s / (2 * (2 * r + 1)) as f64
                    };
                    hp[y as usize * gw + x as usize] = mean(r_lo) - mean(r);
                }
            }
            let inb = |i: usize| belt.len() == gw * gh && belt[i] >= 0.5 && (f[i] as f64) > sea;
            let mut gaps: Vec<f64> = Vec::new();
            for dx in [1usize, 0] {
                let (outer, inner) = if dx == 1 { (gh, gw) } else { (gw, gh) };
                for o in 0..outer {
                    let mut last: Option<usize> = None;
                    for k in 1..inner - 1 {
                        let idx = |k: usize| if dx == 1 { o * gw + k } else { k * gw + o };
                        let i = idx(k);
                        if !inb(i) {
                            last = None;
                            continue;
                        }
                        if hp[i] > hp[idx(k - 1)] && hp[i] > hp[idx(k + 1)] {
                            if let Some(l) = last {
                                gaps.push((k - l) as f64);
                            }
                            last = Some(k);
                        }
                    }
                }
            }
            let n = gaps.len().max(1) as f64;
            let mean = gaps.iter().sum::<f64>() / n;
            let sd = (gaps.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / n).sqrt();
            println!(" gully crests {} spacing mean {:.2} cells ({:.1} km) CV {:.3}", gaps.len(), mean, mean * km / gw as f64, sd / mean.max(1e-12));
            let Some(o) = out.as_ref() else { continue };
            // Centre: the highest belt cell of the first arm, kept for every arm so the frames compare.
            let c = *centre.get_or_insert_with(|| {
                let i = (0..gw * gh).filter(|&i| inb(i)).max_by(|&a, &b| f[a].total_cmp(&f[b])).unwrap_or(gw * gh / 2);
                ((i % gw) as f64, (i / gw) as f64)
            });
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
            for (view, k, (cx, cy)) in [("fit", 1.0, (gw as f64 / 2.0, gh as f64 / 2.0)), ("x3p3", 3.3, c), ("x7p4", 7.4, c)] {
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
