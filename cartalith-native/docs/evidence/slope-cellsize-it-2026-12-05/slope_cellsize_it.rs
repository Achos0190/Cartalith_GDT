//! Ruling IT item 1 (owner, 2026-12-05): an **ignored measurement** of latitude-aware ground cell size for the
//! display slope and hillshade, on the owner's world (seed 810621, 2048 x 1024, 40 075 km, 36 plates) and an 800 km
//! region (2048 x 1311, 14 plates). `RUSTGIS_STUDY.md` section 4 inferred from the code that on the 2:1 equirect world
//! the east-west gradient is understated by `1/cos(lat)`. This harness measures, per |latitude| band on land:
//! - the raw grid gradient anisotropy `mean|dz/dx| / mean|dz/dy|` (height units per cell, central differences);
//! - the macro hillshade (`exag` and sun of the Quality Satellite look) as mean, sd and p5/p50/p95, with the
//!   east-west step as is (`flat`) and multiplied by `1/max(cos lat, 0.01)` (`latkx`);
//! - with `IT_OUT` set, frames through the shipped tile path at fit, x4 and x16 of fit about the highest land cell
//!   near 0, 45 and 60 degrees north, both arms, as `<world>_<arm>_<view>.png`.
//! The `latkx` arm was a temporary patch to `render.rs` (`TMP_LAT_KX`) applied only for the measurement and never
//! committed; see `docs/evidence/slope-cellsize-it-2026-12-05/README.md`. Must never assert a number.

#[path = "../src/render.rs"]
#[allow(dead_code)]
mod render;
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

const TILE_PX: usize = 256;
const MAX_LEVEL: i32 = 10;
const SCREEN_W: usize = 950;
const SCREEN_H: usize = 730;

fn pct(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * q).round() as usize]
}

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn measure_it_slope_cellsize() {
    let out = std::env::var("IT_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("IT_OUT");
    }
    let worlds: Vec<(&str, f64, usize, usize, bool, usize)> = vec![("world40k", 40_075.0, 2048, 1024, true, 36), ("region800", 800.0, 2048, 1311, false, 14)];
    for &(tag, km, gw, gh, world, plates) in &worlds {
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
        let f = &ws.field;
        let lat = |y: usize| cartalith_climate::lat_at(y, gh, world, p.climate.lat_n, p.climate.lat_s);
        println!("IT {tag}: km/cell {:.3}, rows lat {:.2}..{:.2}, climate lat_n {} lat_s {}", km / gw as f64, lat(0), lat(gh - 1), p.climate.lat_n, p.climate.lat_s);
        let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
        a.npr.peak_m = p.peak_m;
        let az = a.sun_az_deg.to_radians();
        let alt = a.sun_alt_deg.to_radians();
        let (lx, ly, lz) = (alt.cos() * az.sin(), -alt.cos() * az.cos(), alt.sin());
        println!("IT {tag}: exag {} sun az {} alt {} relief_lights {} multi_sun {}", a.exag, a.sun_az_deg, a.sun_alt_deg, a.relief_lights, a.npr.multi_sun);
        let hat = |x: i64, y: usize| -> f64 {
            let x = if world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) };
            f[y * gw + x as usize] as f64
        };
        for &(lo, hi) in &[(0.0, 10.0), (20.0, 30.0), (40.0, 50.0), (55.0, 65.0), (70.0, 80.0)] {
            let (mut sx, mut sy, mut n) = (0.0, 0.0, 0usize);
            let mut flat: Vec<f64> = Vec::new();
            let mut corr: Vec<f64> = Vec::new();
            let mut cosm = 0.0;
            for y in 1..gh - 1 {
                let la = lat(y);
                if !(la.abs() >= lo && la.abs() < hi) {
                    continue;
                }
                let kx = if world { 1.0 / la.to_radians().cos().max(0.01) } else { 1.0 };
                for x in 0..gw as i64 {
                    if hat(x, y) <= sea {
                        continue;
                    }
                    let dx = (hat(x + 1, y) - hat(x - 1, y)) * 0.5;
                    let dy = (f[(y + 1) * gw + x as usize] as f64 - f[(y - 1) * gw + x as usize] as f64) * 0.5;
                    sx += dx.abs();
                    sy += dy.abs();
                    n += 1;
                    cosm += la.to_radians().cos();
                    for (k, v) in [(1.0, &mut flat), (kx, &mut corr)] {
                        let (nx, ny, nz) = (-dx * 2.0 * a.exag * k, -dy * 2.0 * a.exag, 1.0f64);
                        let il = 1.0 / nx.hypot(ny).hypot(nz);
                        v.push(((nx * lx + ny * ly + nz * lz) * il).max(0.0));
                    }
                }
            }
            if n == 0 {
                println!("IT {tag} |lat| {lo}-{hi}: no land");
                continue;
            }
            let stat = |v: &mut Vec<f64>| {
                let m = v.iter().sum::<f64>() / v.len() as f64;
                let sd = (v.iter().map(|s| (s - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
                format!("mean {m:.3} sd {sd:.3} p5 {:.3} p50 {:.3} p95 {:.3}", pct(v, 0.05), pct(v, 0.5), pct(v, 0.95))
            };
            println!("IT {tag} |lat| {lo}-{hi}: land {n} mean cos {:.3} | raw mean|dx|/mean|dy| {:.3} | after 1/cos {:.3} | shade flat: {} | shade latkx: {}", cosm / n as f64, sx / sy, sx / sy / (cosm / n as f64), stat(&mut flat), stat(&mut corr));
        }
        let Some(o) = out.as_ref() else { continue };
        let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
        let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, world, None, ws.volcanoes.as_deref().map(|v| v.as_slice())).classification;
        let fit = SCREEN_W as f64 / gw as f64;
        // Centres: the highest land cell within 3 degrees of each latitude (world only).
        let mut views: Vec<(String, f64, (f64, f64))> = vec![("fit".into(), 1.0, (gw as f64 / 2.0, gh as f64 / 2.0))];
        if world {
            for &la0 in &[0.0f64, 45.0, 60.0] {
                let i = (0..gw * gh).filter(|&i| (lat(i / gw) - la0).abs() < 3.0 && (f[i] as f64) > sea).max_by(|&a, &b| f[a].total_cmp(&f[b]));
                let Some(i) = i else { continue };
                println!("IT {tag}: centre near {la0} deg: cell ({}, {}) lat {:.2}", i % gw, i / gw, lat(i / gw));
                for k in [4.0, 16.0] {
                    views.push((format!("lat{la0:.0}_x{k:.0}"), k, ((i % gw) as f64, (i / gw) as f64)));
                }
            }
        } else {
            views.push(("x4".into(), 4.0, (gw as f64 / 2.0, gh as f64 / 2.0)));
        }
        for arm in ["flat", "latkx"] {
            render::TMP_LAT_KX.store(arm == "latkx", std::sync::atomic::Ordering::Relaxed);
            let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, &a, Some(km));
            let ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, world, p.climate.lat_n, p.climate.lat_s, a.clone(), &pre)
                .expect("context")
                .with_lithology(&lith)
                .with_lakes(&lakes);
            let tf = TileFields::new(&ctx, None);
            for (view, k, (cx, cy)) in &views {
                let rgb = frame(&ctx, &tf, *cx, *cy, fit * k, p.tect.seed);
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
