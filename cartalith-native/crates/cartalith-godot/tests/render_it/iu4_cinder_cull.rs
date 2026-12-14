//! Owner Ruling IU item 4, option E (2026-12-05): an **ignored measurement** of the scoria-cone cull
//! (`volc.cinder_floor_cull`, `cartalith_terrain::cinder_floor_culled`). Per world and arm it prints one `IU4` line:
//! `cull_off` is the switch forced off (the app as shipped before the ruling: every cone stamped), `cull_on` is
//! `params::defaults()` (the switch on). Worlds: 71077345 at 800 km and 3 000 km (2048 x 1311) and at 40 075 km
//! (2048 x 1024, a world). Per world it prints the table (kind counts, table identical between arms), the cones
//! recorded and how many have a stamped footprint (`volcanic_field > 0` at the cone's cell), the height-field
//! and `volcanic_field` cells that differ between arms, and whether the two fields are byte-identical. With
//! `IU4_OUT` set it writes frames at fit and x4 of fit about the largest scoria cone of the table
//! as `<world>_<arm>_<view>.png` through the shipped tile path (the shell's overlays and rivers are not drawn).
//!
//! Run: `IU4_OUT=<dir> cargo test --release -p cartalith-godot --test render_it iu4_cinder_cull:: -- --ignored --nocapture`.
//! The input of `docs/evidence/cinder-cull-iu4-2026-12-05/`. Must never assert a number.

// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;

use std::collections::HashMap;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use cartalith_terrain::EdificeKind;
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_VIBRANT};

/// The app's tile edge in pixels, `lod_bridge::TILE_PX` restated (a test target cannot share it; `zoom_detail_ladder.rs` does the same).
const TILE_PX: usize = 256;
/// The deepest pyramid level measured: `lod_bridge::BASE_MAX_LEVEL`'s restatement, as in `zoom_detail_ladder.rs`.
const MAX_LEVEL: i32 = 10;
/// The frame width in pixels: the render assessment's own capture width (`zoom_detail_ladder.rs`'s `SCREEN_W`, the map viewport at its window).
const SCREEN_W: usize = 950;
/// The frame height in pixels. A labelled judgement (this harness's own frame; `zoom_detail_ladder.rs` uses 858): not the assessment's height, so a figure from here is not comparable with the ladder's.
const SCREEN_H: usize = 730;
/// The `q` quantile of `v` (sorted in place, nearest rank) printed to three decimals, or `-` for an empty list: an empty measurement must read as absent, not as 0.
fn quant(v: &mut [f64], q: f64) -> String {
    if v.is_empty() {
        return "-".into();
    }
    v.sort_by(|a, b| a.total_cmp(b));
    format!("{:.3}", v[((v.len() - 1) as f64 * q).round() as usize])
}


/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn measure_iu4_cinder_cull() {
    let out = std::env::var("IU4_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("IU4_OUT");
    }
    // (tag, seed, km, gw, gh, world)
    let worlds: Vec<(&str, i32, f64, usize, usize, bool)> = vec![
        ("s71077345_800", 71_077_345, 800.0, 2048, 1311, false),
        ("s71077345_3000", 71_077_345, 3000.0, 2048, 1311, false),
        ("s71077345_40075", 71_077_345, 40_075.0, 2048, 1024, true),
    ];
    let only = std::env::var("IU4_WORLDS").ok();
    for &(tag, seed, km, gw, gh, world) in &worlds {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| tag.starts_with(w))) {
            continue;
        }
        let mut runs = Vec::new();
        for arm in ["cull_off", "cull_on"] {
            let mut p = params::defaults();
            p.gw = gw;
            p.gh = gh;
            p.tect.seed = seed;
            p.map_width_km = km;
            p.world = world;
            p.use_gpu = false;
            p.sea_level = 0.42;
            p.volc.cinder_floor_cull = arm == "cull_on";
            cartalith_engine::resolve_peak(&mut p);
            let ws = cartalith_engine::generate_terrain(&p);
            runs.push((arm, p, ws));
        }
        let cell_km = km / gw as f64;
        println!("IU4 {tag}: cell {cell_km:.3} km, floor {:.2} km ({} 5 km)", 2.5 * cell_km, if cartalith_terrain::cinder_floor_culled(cell_km) { "over" } else { "under" });
        let (_, _, off) = &runs[0];
        let (_, _, on) = &runs[1];
        let eds_off = off.volcanoes.as_deref().map(|v| v.as_slice()).unwrap_or(&[]);
        let eds_on = on.volcanoes.as_deref().map(|v| v.as_slice()).unwrap_or(&[]);
        assert!(!eds_off.is_empty(), "{tag}: no volcano table");
        let fcount = |a: &[f32], b: &[f32]| a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count();
        println!(
            "IU4 {tag}: table identical {} | field cells differing {} | volcanic_field cells differing {} | fields byte-identical {}",
            eds_off == eds_on,
            fcount(&off.field, &on.field),
            fcount(&off.volcanic_field, &on.volcanic_field),
            fcount(&off.field, &on.field) == 0
        );
        // Row by row: which rows differ between the arms, by kind. The cull must leave every row alone; a row
        // that differs was moved by something downstream of the stamp (the late kinds read the field).
        {
            let mut by_kind: std::collections::BTreeMap<String, (usize, usize)> = std::collections::BTreeMap::new();
            for (a, b) in eds_off.iter().zip(eds_on.iter()) {
                let e = by_kind.entry(format!("{:?}", a.kind)).or_default();
                e.0 += 1;
                e.1 += usize::from(a != b);
            }
            for (a, b) in eds_off.iter().zip(eds_on.iter()).filter(|(a, b)| a != b) {
                println!("IU4 {tag}: differing row off {a:?}
    on {b:?}");
            }
            // `volcanic_field` is written by the stamps only: every cell that differs must lie inside a scoria row's
            // disc (the cull's own), so the strato and shield stamps are identical raster for raster.
            let outside = (0..gw * gh)
                .filter(|&i| off.volcanic_field[i].to_bits() != on.volcanic_field[i].to_bits())
                .filter(|&i| {
                    let (x, y) = ((i % gw) as f64, (i / gw) as f64);
                    !eds_off.iter().any(|e| e.kind == Some(EdificeKind::Cinder) && (x - e.cx).hypot(y - e.cy) <= e.r)
                })
                .count();
            println!("IU4 {tag}: volcanic_field cells differing outside every scoria disc {outside}");
            // Strato and shield discs: cells moved by more than a metre (below that is erosion's float noise).
            for kind in [EdificeKind::Strato, EdificeKind::Shield] {
                let (mut n, mut d) = (0usize, 0usize);
                for e in eds_off.iter().filter(|e| e.kind == Some(kind)) {
                    let r = e.r.ceil() as i64;
                    for dy in -r..=r {
                        for dx in -r..=r {
                            let (x, y) = (e.cx as i64 + dx, e.cy as i64 + dy);
                            if x < 0 || y < 0 || x >= gw as i64 || y >= gh as i64 || (x as f64 - e.cx).hypot(y as f64 - e.cy) >= e.r {
                                continue;
                            }
                            let i = y as usize * gw + x as usize;
                            n += 1;
                            let dm = (off.field[i] as f64 * runs[0].1.peak_m / (1.0 - off.sea_level) - on.field[i] as f64 * runs[1].1.peak_m / (1.0 - on.sea_level)).abs();
                            d += usize::from(dm > 1.0);
                        }
                    }
                }
                println!("IU4 {tag} {kind:?} disc cells {n}, moved by more than 1 m {d}");
            }
            println!("IU4 {tag}: rows {} vs {}; differing by kind (rows, differing) {:?}", eds_off.len(), eds_on.len(), by_kind);
            let mpu = |p: &cartalith_engine::WorldParams, sea: f64| p.peak_m / (1.0 - sea);
            let (mut dm, mut mx) = (Vec::new(), 0f64);
            for i in 0..off.field.len() {
                let d = (off.field[i] as f64 * mpu(&runs[0].1, off.sea_level) - on.field[i] as f64 * mpu(&runs[1].1, on.sea_level)).abs();
                dm.push(d);
                mx = mx.max(d);
            }
            println!("IU4 {tag}: sea level off {:.4} on {:.4}; peak_m off {:.0} on {:.0}; |height difference| m p50 {} p90 {} max {:.0}", off.sea_level, on.sea_level, runs[0].1.peak_m, runs[1].1.peak_m, quant(&mut dm.clone(), 0.5), quant(&mut dm, 0.9), mx);
        }
        for (arm, p, ws) in &runs {
            let eds = ws.volcanoes.as_deref().map(|v| v.as_slice()).unwrap_or(&[]);
            for kind in [EdificeKind::Cinder, EdificeKind::Strato, EdificeKind::Shield] {
                let k: Vec<_> = eds.iter().filter(|e| e.kind == Some(kind)).collect();
                let stamped = k.iter().filter(|e| ws.volcanic_field[(e.cy.round() as usize).min(gh - 1) * gw + (e.cx.round() as usize).min(gw - 1)] > 0.0).count();
                let mut hm: Vec<f64> = k.iter().map(|e| e.h * p.peak_m / (1.0 - ws.sea_level)).collect();
                println!("IU4 {tag} {arm} {kind:?}: {} rows, {stamped} with a stamped footprint at the vent, summit m p50 {}", k.len(), quant(&mut hm, 0.5));
            }
        }
        // Strato and shield: the share of their disc cells whose height differs between the arms.
        for kind in [EdificeKind::Strato, EdificeKind::Shield] {
            let (mut n, mut d) = (0usize, 0usize);
            for e in eds_off.iter().filter(|e| e.kind == Some(kind)) {
                let r = e.r.ceil() as i64;
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (x, y) = (e.cx as i64 + dx, e.cy as i64 + dy);
                        if x < 0 || y < 0 || x >= gw as i64 || y >= gh as i64 || (x as f64 - e.cx).hypot(y as f64 - e.cy) >= e.r {
                            continue;
                        }
                        let i = y as usize * gw + x as usize;
                        n += 1;
                        d += usize::from(off.field[i].to_bits() != on.field[i].to_bits());
                    }
                }
            }
            println!("IU4 {tag} {kind:?} disc cells {n}, differing between arms {d}");
        }
        let Some(o) = out.as_ref() else { continue };
        let c = eds_off
            .iter()
            .filter(|e| e.kind == Some(EdificeKind::Cinder))
            .max_by(|a, b| (a.r * a.h).total_cmp(&(b.r * b.h)))
            .map(|e| (e.cx, e.cy))
            .unwrap_or((gw as f64 / 2.0, gh as f64 / 2.0));
        println!("IU4 {tag} frames centred on the largest scoria row ({:.0}, {:.0})", c.0, c.1);
        for (arm, p, ws) in &runs {
            let sea = ws.sea_level;
            let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_VIBRANT);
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
            for (view, k) in [("fit", 1.0), ("x4", 4.0)] {
                let ctr = if k == 1.0 { (gw as f64 / 2.0, gh as f64 / 2.0) } else { c };
                let rgb = frame(&ctx, &tf, ctr.0, ctr.1, fit * k, p.tect.seed);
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
