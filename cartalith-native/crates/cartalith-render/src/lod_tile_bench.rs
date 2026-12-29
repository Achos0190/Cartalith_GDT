//! **Deep-zoom tile synthesis cost and identity harness** (`OUTSTANDING_WORK.md`
//! "Zoom fill speed on glass", 2026-12-19).
//!
//! What it does: generates three worlds the way the app does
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
//! **Drawn as the app's tiles are** (`cartalith-godot`'s `lib.rs::lod_snapshot_inputs`, through
//! `gate_world`'s set-up functions, since P-2): the session's NPR block
//! (multi-sun on), the valley-shaded height, the painted river and its delta
//! fans, and the finished grid raster the local-contrast band is measured
//! from. The third world is GT-export's young-volcano world under the
//! satellite look, seen twice: on an acid-tinted crater lake (`young-lake`)
//! and on a delta mouth (`young-delta`). A time from before that change does
//! not compare.
//!
//! **The planet's seam** (`planet-seam`, 2026-12-28): the tiles of `world40k`'s
//! last and first column, so that both sides of the date line are read. Without
//! them the digest stayed equal when `TileFields::new` forgot the wrap (found
//! by the check of R2 step X1).
//!
//! Limits, stated: the rivers are hand-built runs (the traced network comes
//! from `WorldGen`, which a `cargo test` cannot build); no asset pack, forced
//! lake, cell or colour paint.
//!
//! Its digest is GT-lod (`REFACTOR_PLAN.md` §2); its **times** gate nothing,
//! they depend on the machine. `#[ignore]`d. Run alone, release:
//! `cargo test --release -p cartalith-render --lib lod_tile_bench -- --ignored --nocapture --test-threads 1`.
//! Environment: `TILE_REPS` (default 5), `TILE_DIGESTS` (a path to write the
//! digest list to), `TILE_LOOK` (default `vibrant`, the session's boot look),
//! `TILE_PNG` (a folder to write one plain tile per world and zoom to).

use crate::gate_world::{GATE_GH, GATE_GW, GATE_KM, GATE_VOLCANO_SEED, GateWorld, delta_fans_of, delta_run, drawn_water, hand_river, paint_source, screen_grid, session_look, tinted_lake_cell, valley_shade};
use crate::lod_bridge;
use crate::lod_worker::{LithoSource, LodSnapshot, SnapshotInputs};
use cartalith_engine::params;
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
    // (tag, map width km, gw, gh, wrap, plates, seed): the two worlds of
    // `jq_glacier_frames` -- a wrapped planet and an 800 km region -- and
    // GT-export's young-volcano world (`gate_world::volcano_world`'s recipe).
    for &(tag, km, gw, gh, world, plates, seed) in &[("world40k", 40_075.0, 2048usize, 1024usize, true, 36u32, 810621u32), ("region800", 800.0, 2048, 1311, false, 14, 810621), ("young", GATE_KM, GATE_GW, GATE_GH, false, 14, GATE_VOLCANO_SEED)] {
        let mut p = params::defaults();
        p.gw = gw;
        p.gh = gh;
        p.tect.seed = seed as _;
        p.map_width_km = km;
        p.world = world;
        p.use_gpu = false;
        p.tect.plates = plates as _;
        cartalith_engine::resolve_peak(&mut p);
        let t0 = Instant::now();
        let ws = cartalith_engine::generate_terrain(&p);
        println!("BENCH {tag}: generated in {:.1} s", t0.elapsed().as_secs_f64());
        // The young world is seen under the satellite look, the one that tints an acid crater lake.
        let young = tag == "young";
        let w = GateWorld { p, ws };
        let (p, ws) = (&w.p, &w.ws);
        let a = session_look(p, ws, if young { render::LOOK_SATELLITE } else { &look });
        // The view: centred on the highest land cell clear of the edge, so
        // the tiles carry relief, coast and the km law's octaves; and a river
        // through that cell (300 cells long, 10 of swing: fixture shape, a
        // labelled judgement), so every zoom's block has water to paint. A
        // second river runs into the sea and grows the delta.
        let f = &ws.field;
        let edge = if young { 20 } else { 200 };
        let c = (0..gw * gh).filter(|&i| (i % gw) > edge && (i % gw) + edge < gw && (i / gw) > edge && (i / gw) + edge < gh).max_by(|&x, &y| f[x].total_cmp(&f[y])).unwrap();
        let (vx, vy) = ((c % gw) as f32, (c / gw) as f32);
        let water = drawn_water(p, ws).classification;
        let mut geom = hand_river(|t| (vx + 300.0 * (t - 0.5), vy + 10.0 * ((t - 0.5) * 12.0).sin()));
        let delta = delta_run(&water, p);
        // The run's point 40 is its mouth (`delta_run`).
        let mouth = delta.pts[40];
        geom.runs.push(delta);
        let geom = Arc::new(geom);
        let fans = delta_fans_of(&geom, &water, p, &a);
        assert!(fans.is_some(), "{tag}: no delta fan grows, so the fans are unread");
        let shade = valley_shade(p, ws, &water, &geom, &a).map(Arc::new);
        assert!(shade.is_some(), "{tag}: no valley-shaded height under this look, so it is unread");
        let river_paint = paint_source(&geom, fans.as_deref(), &a, gw, gh);
        assert!(river_paint.is_some(), "{tag}: this look or grid strokes, so the painted river is unread");
        assert!(a.local_contrast > 0.0, "{tag}: the look has no local contrast, so the grid raster is unread");
        let grid_rgb = Some(screen_grid(&w, &a, shade.as_deref().map(|v| v.as_slice())));
        let mut views: Vec<(String, f64, f64)> = if young {
            let (x, y) = tinted_lake_cell(&w, &a).expect("no lake takes the acid tint");
            vec![
                ("young-lake".into(), x as f64 / gw as f64, y as f64 / gh as f64),
                ("young-delta".into(), mouth.0 as f64 / gw as f64, mouth.1 as f64 / gh as f64),
            ]
        } else {
            vec![(tag.into(), (c % gw) as f64 / gw as f64, (c / gw) as f64 / gh as f64)]
        };
        if world {
            // The highest land cell of the map's first column, clear of the poles: relief on the seam itself.
            let y = (edge..gh - edge).max_by(|&x, &y| f[x * gw].total_cmp(&f[y * gw])).unwrap();
            assert!(f[y * gw] as f64 > ws.sea_level, "{tag}: the seam is all sea, so its tiles would read little");
            views.push(("planet-seam".into(), 0.0, y as f64 / gh as f64));
        }
        let inputs = SnapshotInputs {
            key: tag.to_string(),
            gw,
            gh,
            sea_level: ws.sea_level,
            world,
            lat_n: p.climate.lat_n,
            lat_s: p.climate.lat_s,
            map_width_km: km,
            seed: p.tect.seed,
            field: ws.field.clone(),
            shade,
            temperature: ws.temperature.clone(),
            rainfall: ws.rainfall.clone(),
            flow: Some(ws.flow_discharge.clone()),
            litho: Some(LithoSource::of(ws)),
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
            grid_rgb,
            glacial_snowline: p.passes.glacial_snowline,
            glacial_ela: p.glacier_ela_draw,
            peak_m: p.peak_m,
            lapse_rate: p.climate.lapse_rate,
            gravity: p.planet.g,
            rivers: Some(geom),
            river_fans: fans,
            river_paint,
            forced_lakes: None,
            rock_detail: None,
            colour_paint: None,
        };
        let snap = Arc::new(LodSnapshot::build(inputs).expect("snapshot"));
        let fit = 1600.0 / gw as f64;
        let map_max = lod_bridge::max_level_for_map(Some(km / gw as f64));
        for (tag, cx, cy) in &views {
            let (cx, cy) = (*cx, *cy);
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
                // At the seam the two columns that meet there, not four beside each other.
                let cols: Vec<i32> = if tag == "planet-seam" { vec![n - 1, 0] } else { (c0..(c0 + 4).min(n)).collect() };
                for conform in [0u8, 0xFF] {
                    let mut times = Vec::new();
                    for &col in &cols {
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
    }
    if let Ok(path) = std::env::var("TILE_DIGESTS") {
        std::fs::write(path, &digests).expect("digests");
    }
    println!("BENCH digest-of-digests {:016x}", fnv(digests.as_bytes()));
}
