//! Owner Ruling CO item 2 (built 2026-12-01): an **ignored measurement** of volcano flank gullies per edifice kind,
//! today's 4-cell law (`gully_off`: `volc.gully_by_kind` off, the app as shipped) against the by-kind law in
//! kilometres capped by the cone (`by_kind`: the switch forced on), on four seeds at 800 km (2048 x 1311) and 71077345 at 3 000 km and 40 075 km (2048 x 1024, a
//! world). Per world and arm it prints one `CO2` line per dissected kind (scoria cone, stratocone, shield) over
//! the edifices the engine's volcano table records (`WorldState::volcanoes`) with a radius of at least
//! `MIN_RING_CELLS`:
//! - the radius on the ground (median km);
//! - the gully spacing measured on the final field: a ring at `t = RING_T` of the radius sampled four times a
//!   cell, a gully counted at each local minimum at least `MIN_PROMINENCE_M` below both neighbouring maxima, and
//!   the ring's length over the count (median km over edifices; an edifice with no counted gully is listed as
//!   `smooth`, never as a spacing);
//! - the gully depth: those minima's prominence in metres (median and p90 over all gullies of the kind);
//! - closed hollows: land cells strictly below their four neighbours inside the edifice (`t < 1`), all kinds, split
//!   by the final pit fill's own mask (no recovered edifice, flank, or the summit zone the fill never touches).
//! With `CO2_OUT` set it writes frames at fit, x4 and x16 of fit about the largest dissected edifice through the
//! shipped tile path (`pyramid_tile_padded` then `render_biome_tile_rgba_water`, Quality under Natural Vibrant,
//! the world's `peak_m`) as `<world>_<arm>_<view>.png`; the shell's overlays and rivers are not drawn.
//!
//! Run: `CO2_OUT=<dir> cargo test --release -p cartalith-godot --test render_it co2_volcano_gullies:: -- --ignored --nocapture`.
//! The input of `docs/evidence/volcano-gullies-co2-2026-12-01/` and `docs/evidence/volcano-gullies-co2-2026-12-06/`. Must never assert a number.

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
/// The ring's normalised radius: the lower mid-flank of every kind (past a stratocone's 0.24 rim). A choice of
/// where to measure, not a constant of the law.
const RING_T: f64 = 0.6;
/// Edifices smaller than this many cells in radius are skipped: their ring is under 23 cells long.
const MIN_RING_CELLS: f64 = 6.0;
/// A minimum counts as a gully when it sits this many metres below both neighbouring maxima (a judgement:
/// below the shipped law's shallowest gullies on a small cone, above float noise).
const MIN_PROMINENCE_M: f64 = 2.0;
/// The Archipelago archetype's five sliders, quoted from the shell's table (as `terrain_streak_spike.rs`).
const ARCHIPELAGO: [f64; 5] = [0.15, 0.90, 0.80, 0.30, 0.50];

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
fn measure_co2_volcano_gullies() {
    let out = std::env::var("CO2_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("CO2_OUT");
    }
    // (tag, seed, archetype, km, gw, gh, world)
    let worlds: Vec<(&str, i32, Option<[f64; 5]>, f64, usize, usize, bool)> = vec![
        ("s71077345_800", 71_077_345, None, 800.0, 2048, 1311, false),
        ("s314159_800", 314_159, None, 800.0, 2048, 1311, false),
        ("s24601_arch_800", 24_601, Some(ARCHIPELAGO), 800.0, 2048, 1311, false),
        ("s483920_800", 483_920, None, 800.0, 2048, 1311, false),
        ("s71077345_3000", 71_077_345, None, 3000.0, 2048, 1311, false),
        ("s71077345_40075", 71_077_345, None, 40_075.0, 2048, 1024, true),
    ];
    let only = std::env::var("CO2_WORLDS").ok();
    let arms: Vec<String> = std::env::var("CO2_ARMS").unwrap_or_else(|_| "gully_off;by_kind".into()).split(';').map(str::to_string).collect();
    for &(tag, seed, arche, km, gw, gh, world) in &worlds {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| tag.starts_with(w))) {
            continue;
        }
        let mut centre: Option<(f64, f64, f64)> = None;
        for arm in &arms {
            let mut p = params::defaults();
            p.gw = gw;
            p.gh = gh;
            p.tect.seed = seed;
            p.map_width_km = km;
            p.world = world;
            p.use_gpu = false;
            p.sea_level = 0.42;
            if let Some(k) = arche {
                p.world_structure = cartalith_engine::WorldStructureParams {
                    enabled: true,
                    continentality: k[0],
                    fragmentation: k[1],
                    tectonic_energy: k[2],
                    ocean_depth: k[3],
                    hotspot_density: k[4],
                };
                cartalith_engine::apply_world_structure_derivation(&mut p);
            }
            match arm.as_str() {
                "gully_off" => p.volc.gully_by_kind = false,
                "by_kind" => p.volc.gully_by_kind = true,
                other => panic!("unknown arm {other:?}"),
            }
            cartalith_engine::resolve_peak(&mut p);
            let ws = cartalith_engine::generate_terrain(&p);
            let sea = ws.sea_level;
            let f = &ws.field;
            let mpu = p.peak_m / (1.0 - sea);
            let cell_km = km / gw as f64;
            let eds = ws.volcanoes.as_deref().map(|v| v.as_slice()).unwrap_or(&[]);
            assert!(!eds.is_empty(), "{tag}: no volcano table (geology_model off?)");
            let at = |x: f64, y: f64| -> f64 {
                let x = if world { x.rem_euclid((gw - 1) as f64) } else { x.clamp(0.0, (gw - 1) as f64) };
                let y = y.clamp(0.0, (gh - 1) as f64);
                let (x0, y0) = (x as usize, y as usize);
                let (x1, y1) = ((x0 + 1).min(gw - 1), (y0 + 1).min(gh - 1));
                let (tx, ty) = (x - x0 as f64, y - y0 as f64);
                let v = |x: usize, y: usize| f[y * gw + x] as f64;
                (v(x0, y0) * (1.0 - tx) + v(x1, y0) * tx) * (1.0 - ty) + (v(x0, y1) * (1.0 - tx) + v(x1, y1) * tx) * ty
            };
            // Closed hollows inside any edifice footprint, on land.
            let mut hollows = 0usize;
            // Where each hollow sits: the final fill's own mask (`flank_mask_from_volcanic_field`: summit zone, flank, or
            // no recovered edifice), so a hollow the fill cannot reach is told apart from one it should have drained.
            let mask = cartalith_terrain::edifice_pits::flank_mask_from_volcanic_field(&ws.volcanic_field, gw, gh, false);
            let mut by_mask = [0usize; 3];
            for e in eds {
                let r = e.r.ceil() as i64;
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (x, y) = (e.cx as i64 + dx, e.cy as i64 + dy);
                        if x < 1 || y < 1 || x >= gw as i64 - 1 || y >= gh as i64 - 1 || ((x as f64 - e.cx).hypot(y as f64 - e.cy)) >= e.r {
                            continue;
                        }
                        let i = y as usize * gw + x as usize;
                        if (f[i] as f64) <= sea {
                            continue;
                        }
                        if [f[i - 1], f[i + 1], f[i - gw], f[i + gw]].iter().all(|&o| o > f[i]) {
                            hollows += 1;
                            by_mask[mask[i].min(2) as usize] += 1;
                        }
                    }
                }
            }
            println!("CO2 {tag} {arm}: cell {cell_km:.3} km, peak {:.0} m, {} edifices, hollows on edifices {hollows} (no recovered edifice {}, flank {}, summit zone {})", p.peak_m, eds.len(), by_mask[0], by_mask[1], by_mask[2]);
            // Ruling CO item 4 (measure only): the radius floor. Per kind, how many edifices stand at exactly the
            // stamp's 2-cell floor (`stamp_one_volcano`'s `rad_cells.max(2.0)`) or the cinder law's 2.5-cell floor
            // (`CINDER_MIN_RADIUS_CELLS`), the stamped radius and summit in ground units, and H/W (summit over basal
            // width); plus the share of land inside any edifice footprint (`volcanic_field > 0`).
            let land = f.iter().filter(|&&v| (v as f64) > sea).count().max(1);
            let foot = (0..gw * gh).filter(|&i| (f[i] as f64) > sea && ws.volcanic_field[i] > 0.0).count();
            println!("FLOOR {tag} {arm}: edifice footprint {:.2}% of land", 100.0 * foot as f64 / land as f64);
            for kind in [EdificeKind::Cinder, EdificeKind::Strato, EdificeKind::Shield] {
                let k: Vec<_> = eds.iter().filter(|e| e.kind == Some(kind)).collect();
                let at2 = k.iter().filter(|e| e.r == 2.0).count();
                let at25 = k.iter().filter(|e| e.r == 2.5).count();
                let mut rk: Vec<f64> = k.iter().map(|e| e.r * cell_km).collect();
                let mut hm: Vec<f64> = k.iter().map(|e| e.h * mpu).collect();
                let mut hw: Vec<f64> = k.iter().map(|e| e.h * mpu / (2.0 * e.r * cell_km * 1000.0)).collect();
                println!(
                    "FLOOR {tag} {arm} {kind:?}: {} stamped, {at2} at the 2-cell floor, {at25} at 2.5 cells | radius km p10 {} p50 {} p90 {} | summit m p50 {} | H/W p50 {}",
                    k.len(),
                    quant(&mut rk.clone(), 0.1),
                    quant(&mut rk.clone(), 0.5),
                    quant(&mut rk, 0.9),
                    quant(&mut hm, 0.5),
                    quant(&mut hw, 0.5),
                );
            }
            let mut best: Option<(f64, f64, f64, f64)> = None;
            for kind in [EdificeKind::Cinder, EdificeKind::Strato, EdificeKind::Shield] {
                let (mut n_all, mut smooth) = (0usize, 0usize);
                let (mut rad, mut sp, mut dep, mut ng) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                for e in eds.iter().filter(|e| e.kind == Some(kind)) {
                    n_all += 1;
                    if e.r < MIN_RING_CELLS {
                        continue;
                    }
                    if (f[(e.cy as usize) * gw + e.cx as usize] as f64) <= sea {
                        continue; // a seamount: its flank ring is mostly under water
                    }
                    rad.push(e.r * cell_km);
                    if best.is_none_or(|b| e.r * e.h > b.3) {
                        best = Some((e.cx, e.cy, e.r, e.r * e.h));
                    }
                    let rho = RING_T * e.r;
                    let m = (std::f64::consts::TAU * rho * 4.0).ceil() as usize;
                    let ring: Vec<f64> = (0..m)
                        .map(|k| {
                            let a = std::f64::consts::TAU * k as f64 / m as f64;
                            at(e.cx + rho * a.cos(), e.cy + rho * a.sin()) * mpu
                        })
                        .collect();
                    // Extrema on the circular ring (plateaus folded into their first sample).
                    let mut ext: Vec<(bool, f64)> = Vec::new();
                    for k in 0..m {
                        let (a, b, c) = (ring[(k + m - 1) % m], ring[k], ring[(k + 1) % m]);
                        if b < a && b <= c {
                            ext.push((false, b));
                        } else if b > a && b >= c {
                            ext.push((true, b));
                        }
                    }
                    let mut count = 0usize;
                    let ne = ext.len();
                    for k in 0..ne {
                        if ext[k].0 {
                            continue;
                        }
                        let left = (1..ne).map(|d| ext[(k + ne - d) % ne]).find(|x| x.0).map(|x| x.1);
                        let right = (1..ne).map(|d| ext[(k + d) % ne]).find(|x| x.0).map(|x| x.1);
                        if let (Some(l), Some(r)) = (left, right) {
                            let prom = l.min(r) - ext[k].1;
                            if prom >= MIN_PROMINENCE_M {
                                count += 1;
                                dep.push(prom);
                            }
                        }
                    }
                    if count == 0 {
                        smooth += 1;
                    } else {
                        ng.push(count as f64);
                        sp.push(std::f64::consts::TAU * rho * cell_km / count as f64);
                    }
                }
                println!(
                    "CO2 {tag} {arm} {kind:?}: {n_all} stamped, {} measured (r >= {MIN_RING_CELLS} cells, summit on land), radius km p50 {} | gullies on the ring p50 {} | spacing km p10 {} p50 {} p90 {} | smooth {smooth} | depth m p50 {} p90 {} (n {})",
                    rad.len(),
                    quant(&mut rad, 0.5),
                    quant(&mut ng, 0.5),
                    quant(&mut sp.clone(), 0.1),
                    quant(&mut sp.clone(), 0.5),
                    quant(&mut sp, 0.9),
                    quant(&mut dep.clone(), 0.5),
                    quant(&mut dep.clone(), 0.9),
                    dep.len(),
                );
            }
            let Some(o) = out.as_ref() else { continue };
            let c = *centre.get_or_insert_with(|| best.map(|b| (b.0, b.1, b.2)).unwrap_or((gw as f64 / 2.0, gh as f64 / 2.0, 10.0)));
            println!("CO2 {tag} frames centred on cell ({:.0}, {:.0}), radius {:.1} cells", c.0, c.1, c.2);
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
            for (view, k) in [("fit", 1.0), ("x4", 4.0), ("x16", 16.0)] {
                let ctr = if k == 1.0 { (gw as f64 / 2.0, gh as f64 / 2.0) } else { (c.0, c.1) };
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
