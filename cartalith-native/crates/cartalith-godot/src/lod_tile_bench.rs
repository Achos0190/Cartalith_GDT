//! **Deep-zoom tile synthesis cost and identity harness** (`OUTSTANDING_WORK.md`
//! "Zoom fill speed on glass", 2026-12-19).
//!
//! What it does: generates two worlds the way the app does
//! (`generate_terrain` over `params::defaults()`, CPU path), builds an
//! `LodSnapshot` from them, and synthesises a fixed set of deep-zoom tiles
//! through [`LodSnapshot::render_tile_conformed`] -- the call the worker
//! makes -- at the pyramid levels of x4, x16 and x64 on the desktop fit.
//! It prints each tile's FNV-1a digest (so a speed change can be shown to
//! move no byte) and the per-tile wall time as a median with min..max over
//! `TILE_REPS` repetitions, plus a split of where one tile's time goes.
//!
//! Why: the fill is synthesis-bound (STATUS "The phone's fill speed is
//! synthesis-bound"), so the number that matters is one tile's synthesis
//! time on one thread; the pool only multiplies it.
//!
//! **Drawn as the app's tiles are** (`lib.rs::lod_snapshot_inputs`, through
//! `gate_world`'s set-up functions, since P-2): the session's NPR block
//! (multi-sun on), the valley-shaded height and the painted river, so GT-lod
//! sees all three. A time from before that change does not compare: the river
//! is in the tiles now.
//!
//! Limits, stated: the river is one hand-built run through the view's centre
//! (the traced network and its delta fans come from `WorldGen`, which a
//! `cargo test` cannot build); no asset pack, forced lake, cell or colour paint.
//!
//! Its digest is GT-lod (`REFACTOR_PLAN.md` §2); its **times** gate nothing,
//! they depend on the machine. `#[ignore]`d. Run alone, release:
//! `cargo test --release -p cartalith-godot --lib lod_tile_bench -- --ignored --nocapture --test-threads 1`.
//! Environment: `TILE_REPS` (default 5), `TILE_DIGESTS` (a path to write the
//! digest list to), `TILE_LOOK` (default `vibrant`, the session's boot look),
//! `TILE_PNG` (a folder to write one plain tile per world and zoom to).

use crate::gate_world::{drawn_water, hand_river, paint_source, session_look, valley_shade};
use crate::lod_bridge;
use crate::lod_worker::{LithoSource, LodSnapshot, SnapshotInputs};
use crate::params;
use crate::render::{self, ColorSpace};
use std::sync::Arc;
use std::time::Instant;

/// FNV-1a 64 over bytes (the published offset basis and prime).
fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3))
}

/// Writes an RGBA PNG (the `png` crate, already a dependency).
fn write_png(path: &std::path::Path, w: usize, h: usize, rgba: &[u8]) {
    let f = std::io::BufWriter::new(std::fs::File::create(path).expect("create png"));
    let mut enc = png::Encoder::new(f, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().expect("png header").write_image_data(rgba).expect("png data");
}

/// Median, min and max of `v` in milliseconds.
fn stats(v: &mut [f64]) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn lod_tile_bench() {
    let reps: usize = std::env::var("TILE_REPS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let look = std::env::var("TILE_LOOK").unwrap_or_else(|_| render::LOOK_VIBRANT.to_string());
    let mut digests = String::new();
    // (tag, map width km, gw, gh, wrap, plates): the two worlds of
    // `jq_glacier_frames` -- a wrapped planet and an 800 km region.
    for &(tag, km, gw, gh, world, plates) in &[("world40k", 40_075.0, 2048usize, 1024usize, true, 36u32), ("region800", 800.0, 2048, 1311, false, 14)] {
        let mut p = params::defaults();
        p.gw = gw;
        p.gh = gh;
        p.tect.seed = 810621;
        p.map_width_km = km;
        p.world = world;
        p.use_gpu = false;
        p.tect.plates = plates as _;
        cartalith_engine::resolve_peak(&mut p);
        let t0 = Instant::now();
        let ws = cartalith_engine::generate_terrain(&p);
        println!("BENCH {tag}: generated in {:.1} s", t0.elapsed().as_secs_f64());
        let a = session_look(&p, &ws, &look);
        // The view: centred on the highest land cell clear of the edge, so
        // the tiles carry relief, coast and the km law's octaves; and a river
        // through that cell (300 cells long, 10 of swing: fixture shape, a
        // labelled judgement), so every zoom's block has water to paint.
        let f = &ws.field;
        let c = (0..gw * gh).filter(|&i| (i % gw) > 200 && (i % gw) + 200 < gw && (i / gw) > 200 && (i / gw) + 200 < gh).max_by(|&x, &y| f[x].total_cmp(&f[y])).unwrap();
        let (vx, vy) = ((c % gw) as f32, (c / gw) as f32);
        let geom = Arc::new(hand_river(|t| (vx + 300.0 * (t - 0.5), vy + 10.0 * ((t - 0.5) * 12.0).sin())));
        let shade = valley_shade(&p, &ws, &drawn_water(&p, &ws).classification, &geom, &a).map(Arc::new);
        assert!(shade.is_some(), "{tag}: no valley-shaded height under this look, so it is unread");
        let river_paint = paint_source(&geom, &a, gw, gh);
        assert!(river_paint.is_some(), "{tag}: this look or grid strokes, so the painted river is unread");
        let inputs = SnapshotInputs {
            key: tag.to_string(),
            gw,
            gh,
            sea_level: ws.sea_level,
            world,
            lat_n: p.climate.lat_n,
            lat_s: p.climate.lat_s,
            map_width_km: km,
            seed: p.tect.seed as i32,
            field: ws.field.clone(),
            shade,
            temperature: ws.temperature.clone(),
            rainfall: ws.rainfall.clone(),
            flow: Some(ws.flow_discharge.clone()),
            litho: Some(LithoSource::of(&ws)),
            appearance: a,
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
            glacial_snowline: p.passes.glacial_snowline,
            glacial_ela: p.glacier_ela_draw,
            peak_m: p.peak_m,
            lapse_rate: p.climate.lapse_rate,
            gravity: p.planet.g,
            rivers: Some(geom),
            river_fans: None,
            river_paint,
            forced_lakes: None,
            rock_detail: None,
            colour_paint: None,
        };
        let snap = Arc::new(LodSnapshot::build(inputs).expect("snapshot"));
        let (cx, cy) = ((c % gw) as f64 / gw as f64, (c / gw) as f64 / gh as f64);
        let fit = 1600.0 / gw as f64;
        let map_max = lod_bridge::max_level_for_map(Some(km / gw as f64));
        for k in [4.0, 16.0, 64.0] {
            let z = lod_bridge::level_for_zoom_to(fit * k, gw, map_max);
            let n = lod_bridge::tiles_per_axis(z) as i32;
            if z < 0 || n < 1 {
                println!("BENCH {tag} x{k}: no tile level (z {z})");
                continue;
            }
            // A 4x3 block of tiles around the view centre (12 tiles), plain,
            // plus the same block conformed on all eight sides (0xFF): the two
            // kinds of request the worker serves.
            let (c0, r0) = (((cx * n as f64) as i32 - 2).clamp(0, (n - 4).max(0)), ((cy * n as f64) as i32 - 1).clamp(0, (n - 3).max(0)));
            for conform in [0u8, 0xFF] {
                let mut times = Vec::new();
                for col in c0..(c0 + 4).min(n) {
                    for row in r0..(r0 + 3).min(n) {
                        let mut t = Vec::with_capacity(reps);
                        let mut d = 0;
                        for _ in 0..reps {
                            let s = Instant::now();
                            let (rgba, w, h) = snap.render_tile_conformed(z, col, row, conform).expect("tile");
                            t.push(s.elapsed().as_secs_f64() * 1000.0);
                            assert_eq!(rgba.len(), w * h * 4);
                            assert!(rgba.iter().any(|&b| b != 0), "empty tile");
                            d = fnv(&rgba);
                            // One plain tile per level written out, so the frames can be opened.
                            if let (Ok(dir), 0, true, true) = (std::env::var("TILE_PNG"), conform, col == c0 + 1, row == r0 + 1) {
                                write_png(&std::path::Path::new(&dir).join(format!("{tag}_x{k}_z{z}.png")), w, h, &rgba);
                            }
                        }
                        digests.push_str(&format!("{tag} x{k} z{z} c{col} r{row} conform{conform:02x} {d:016x}\n"));
                        let (m, _, _) = stats(&mut t);
                        times.push(m);
                    }
                }
                let (m, lo, hi) = stats(&mut times);
                println!("BENCH {tag} x{k} z{z} conform{conform:02x}: per-tile median {m:.1} ms (tile medians {lo:.1}..{hi:.1}, {} tiles, {reps} reps)", times.len());
            }
        }
    }
    if let Ok(path) = std::env::var("TILE_DIGESTS") {
        std::fs::write(path, &digests).expect("digests");
    }
    println!("BENCH digest-of-digests {:016x}", fnv(digests.as_bytes()));
}
