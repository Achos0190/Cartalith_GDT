//! The multi-ridge belt port (owner 2026-12-13, "Pull in the multiridge belts"; `RC_ENGINE_CHANGES.md` §6b):
//! an **ignored measurement**, the input of `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/`.
//!
//! Worlds: Earth-like World Structure (the only path that builds the orogeny field; `new_world_dialog.gd`'s
//! "Earth-like", `cartalith-godot`'s `ARCHETYPES` row `earth`) on five seeds, at an 800 km region (2048 x 1311)
//! and a 40 075 km world (2048 x 1024, wrapped); `region3200` and `region12800` (2048 x 1311) only when named in
//! `MRB_WORLDS` (BR-1's plate count against map area). Arms (`MRB_ARMS`, `;`-separated):
//! - `base`: the app's parameters with the port's switches off (the world before this work);
//! - `b1`: `tect.boundary_crossing_number` on (source v2.35, §6b.1);
//! - `w1`: `b1` with `tect.planet_window` on (BR-1, owner Ruling KC D1: a region is a window onto a planet's plates;
//!   `base` and `b1` hold it off, so they stay the worlds they were);
//! - `k1`: `w1` with `tect.belt_zones` on (BR-2 and LB-2, owner Rulings KC D2 and KE: belts as zones in km from the
//!   margin's tectonics and foreland column; every other arm holds it off, so each stays the world it was);
//! - `f1`: `k1` with `tect.belt_folds` on (BR-3 and LB-3: the fold field over the belts; every other arm holds it
//!   off);
//! - `c0`: `f1` with `tect.belt_causal` on (the causal belt pipeline as far as it is built, owner Rulings KK and KM:
//!   CB-0's relief stage reading the belt zones; every other arm holds it off; `params::defaults` has had it on since CB-9, with the sheets and rock);
//! - any arm may carry the mountain-belt study's ablation suffixes (`MOUNTAIN_BELT_REALISM_STUDY.md`): `+nr` turns
//!   the orogen relief stage off, `+ns` sets `stream.iters` 0 (the light pass still runs its floor of 4 iterations, `geo_clock::STREAM_POWER_FLOOR`,
//!   and the river carve runs: not "no stream-power erosion"), `+nh` no hypsometry remap (`b1+nr+ns`); and
//!   CB-3b's: `+nil` turns Ruling IL's keep share off, `+ma` keeps the map's own unit anchor under the causal switch
//!   (`c0+ma+nil`; `causal-belts-cb3b-2026-12-15/README.md` section 2); CB-6's `+nf` turns `tect.belt_folds` off; and
//!   `+sh` turns the thrust sheets on wide bare flanks on (`tect.belt_sheets`, step 5b; read only under `c0` with the
//!   folds on: `c0+sh`); and CB-7's `+rk` turns the rock types on (`tect.belt_rock`, study section 11.11; read only
//!   under `c0` with the folds on: `c0+sh+rk`, whose rock-blind arm is `c0+sh`); and C-10's `+cv` turns the continents' sediments on
//!   (`geology_cover`); and C-4's `+rr` lets the country outside the belts wear by its rock (`relief_reads_rock`, held off without it).
//!
//! (A `b2` arm, the v2.36 thrust-sheet belt `tect.thrust_sheet_belt`, was measured here until the owner had MRB-2
//! removed, Ruling KC D3, 2026-12-13; its numbers stay in the two evidence folders.)
//!
//! Per world and arm it prints:
//! - **the tracer** on the world's own `boundary_mask`: skeleton cells, junction nodes, polylines, points per
//!   skeleton cell (a retrace shows here: v2.35's shipped defect read 2.86), collision margins and the longest in
//!   km, and the trace's time (median of five, min..max); and a `trace digest` (FNV-1a over the polylines' points
//!   and the nodes) that `tools/mrb_real_mask_check.js` prints for the reference's own tracers on the same mask
//!   (`MRB_DUMP` writes it), so the port is checked against the reference on whole worlds too;
//! - **the stamp**: `build_orogeny_field`'s time on that graph (median of three, min..max);
//! - **the belt** on the orogeny field rebuilt from the world's own stress, crust and shear exactly as
//!   `generate_terrain` builds it: per-station crest counts across every collision margin of 24+ points (stations
//!   every 8 points, the outer 10 % skipped; the smoothed field sampled along the local normal at half-cell steps;
//!   a crest is a local maximum above 0 whose prominence is at least 5 % of the station's highest value), as the
//!   share of stations with >= 2, >= 3 and >= 4 crests and the mean crest spacing in km. Per station, never a mean
//!   cross-section: §6b.2 records that a mean smears independently wandering crests back into one hump;
//! - **the terrain**: land share, land heights in metres at p10/p50/p90/p99/max (hypsometry must not be wrecked),
//!   the RMS change of land height against the first arm and the share of cells that moved, and
//!   `generate_terrain`'s wall time (one run; the trace timing above is the repeatable one);
//! - with `MRB_OUT` set, frames at fit, x4 and x16 of fit about the middle of the world's longest collision margin
//!   (with none, its longest subduction or island-arc margin), chosen on the first arm and kept for every arm so
//!   frames compare (a planet-window arm, whose plates are other plates, frames its own), through the shipped tile path
//!   (`pyramid_tile_padded` then `render_biome_tile_rgba_water`, Quality under Satellite), as
//!   `<world>_s<seed>_<arm>_<view>.png`. `MRB_FRAME_AT=<fx>,<fy>` (fractions of the map's width and height) puts the
//!   x4 and x16 frames there instead, on every arm (the BR-1 coast evidence frames a coast, not a margin).
//! - with `MRB_FIELDS` set, the finished height, the smoothed orogeny field, the flow and the river mask as raw
//!   rasters plus a JSON sidecar, the mountain-belt study's input (`docs/evidence/mountain-belt-study-2026-12-13/`);
//!   the sidecar carries the collision and ocean-continent margins' points and LB-1's column code under each
//!   collision point (`collision_col`). The dumped `oro` is the harness's rebuild of the stamps, not BR-2's belt.
//!
//! Run: `MRB_OUT=<dir> cargo test --release -p cartalith-godot --test mrb_belts -- --ignored --nocapture`.
//! Must never assert a number.

#[path = "../src/render.rs"]
#[allow(dead_code)]
mod render;
/// The product's parameter table, included by path so the harness generates the app's own default worlds.
#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use std::collections::HashMap;
use std::time::Instant;

use cartalith_engine::bake::pyramid_tile_padded;
use cartalith_engine::{WorldParams, WorldStructureParams};
use cartalith_spatial::pyramid::{pyramid_dims, pyramid_level_for_zoom, pyramid_tile_bounds, ChunkId};
use cartalith_spatial::{tile_dims, Region};
use cartalith_terrain::{
    btype, build_orogeny_field, smooth_orogeny, tag_boundary_types, thin_mask, trace_boundaries, OrogenyParams,
};
use render::{GridPrecompute, QualityTier, RenderCtx, TerrainAppearance, TileBounds, TileFields, LOOK_SATELLITE};

/// The app's tile edge in pixels (`lod_bridge::TILE_PX`, restated as `iq_snowline_gully.rs` does).
const TILE_PX: usize = 256;
/// The deepest pyramid level measured (`lod_bridge::BASE_MAX_LEVEL`, restated).
const MAX_LEVEL: i32 = 10;
/// Frame width in pixels (`iq_snowline_gully.rs`'s, the map viewport at its window).
const SCREEN_W: usize = 950;
/// Frame height in pixels (`iq_snowline_gully.rs`'s; a labelled judgement there).
const SCREEN_H: usize = 730;
/// The five seeds: 12345, 31337 and 4242 are the ones §6b.1 quotes margin lengths for; 810621 is the owner's
/// world-extent seed (`iq_snowline_gully.rs`); 71077345 is the mountain-relief investigation's.
const SEEDS: [i32; 5] = [12345, 31337, 4242, 810621, 71077345];

/// The app's parameters for one world and arm: `params::defaults()`, the Earth-like archetype applied through
/// `apply_world_structure_derivation` as the New World dialog does, CPU only, the peak resolved.
fn world_params(seed: i32, km: f64, gw: usize, gh: usize, wrap: bool, arm: &str) -> WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = seed;
    p.map_width_km = km;
    p.world = wrap;
    p.use_gpu = false;
    // `ARCHETYPES`' `earth` row (cartalith-godot/src/lib.rs), the reference's own preset.
    p.world_structure =
        WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    // An arm is `base` or `b1`, optionally followed by ablation suffixes (the mountain-belt study,
    // `MOUNTAIN_BELT_REALISM_STUDY.md`): `+nr` turns the orogen relief stage off (`tect.orogen_relief`, Ruling CU:
    // the gully lattice and the dissection), `+ns` sets `stream.iters` 0 (the light pass keeps `STREAM_POWER_FLOOR`'s 4 iterations), `+nh` no hypsometry remap (`hypsometry_earth`, Ruling IH;
    // BR-2's diagnosis of where a belt's measured slope comes from).
    let mut parts = arm.split('+');
    match parts.next().unwrap_or("") {
        "base" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (false, false, false),
        "b1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, false, false),
        "w1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, false),
        "k1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, true),
        "f1" | "c0" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, true),
        other => panic!("unknown arm {other:?}"),
    }
    // BR-3 and LB-3's fold field (`tect.belt_folds`, on in `params::defaults`): only `f1` and `c0` draw it, so every
    // other arm stays the world it was measured as.
    p.tect.belt_folds = matches!(arm.split('+').next(), Some("f1" | "c0"));
    // The causal belt pipeline (`tect.belt_causal`, on in `params::defaults` since CB-9): only `c0` runs it, as far as
    // it is built (CB-0's relief by zone, CB-2's envelope in metres, CB-3's levelling before it and the planet unit anchor,
    // CB-3b's ground read at the stamped field's scale).
    p.tect.belt_causal = arm.split('+').next() == Some("c0");
    // CB-9 pin (2026-12-21): `params::defaults` now has the thrust sheets and the rock types on, so without this line
    // `c0` would silently carry both and `+sh`/`+rk` would set what is already set. Off here, so `c0` stays CB-8's
    // rock-free arm and `c0+sh+rk` is what ships (the CB-9 world).
    (p.tect.belt_sheets, p.tect.belt_rock) = (false, false);
    // C-4's pin (2026-12-26), for the same reason: `params::defaults` has the country's wear by its rock on, and only `+rr` may carry it.
    p.relief_reads_rock = false;
    // C-7's (2026-12-27): no arm lays the young volcanoes after the ice, so the belts are measured on the land they were measured on.
    p.volc.young_after_ice = false;
    // Nor do they limit a volcano's height, lead its lava or deepen the sea (C-11 and C-13, on in the app since 2026-12-27).
    (p.volc.height_limit, p.volc.lava_course, p.sea_floor_earth) = (false, false, false);
    // CB-3b's ablation (`causal-belts-cb3b-2026-12-15/README.md` section 2): `+nil` turns Ruling IL's keep share off
    // (`hypsometry_il`, and with it Ruling KI's bound, which bounds that share's lift); `+ma` keeps the map's own unit
    // anchor under the causal switch (the peak resolved as with `tect.belt_causal` off), so the planet anchor's share of
    // a difference can be read apart from the ground's normalisation.
    let mut map_anchor = false;
    for suffix in parts {
        match suffix {
            "nr" => p.tect.orogen_relief = false,
            "ns" => p.stream.iters = 0,
            "nh" => p.hypsometry_earth = false,
            "nil" => p.hypsometry_il = false,
            "ma" => map_anchor = true,
            // CB-6 (study section 11.10): `tect.belt_folds` off. Under the causal switch that leaves CB-6's whalebacks out
            // (stage 5 is stage 3's filled surface, the switch-off-identity arm of the specification); on any other arm
            // it is BR-3's fold field off. Was an uncommitted line in rounds 1-4 of the Python prototype.
            "nf" => p.tect.belt_folds = false,
            // CB-6's step 5b (study section 11.10, "Thrust sheets on wide bare flanks"; Ruling LA (e)): the thrust sheets
            // on wide bare flanks (`tect.belt_sheets`, off in `WorldParams::defaults`, held off here per arm). The engine reads it only under `c0`'s
            // causal switch with the folds on.
            "sh" => p.tect.belt_sheets = true,
            // CB-7 (study section 11.11): the rock types (`tect.belt_rock`, off in `WorldParams::defaults`, held off here per arm); read only under `c0`
            // with the folds on.
            "rk" => p.tect.belt_rock = true,
            // C-10: the continents' sediments (`WorldParams::geology_cover`), which the belt's own erosion reads off its folded beds: `c0+sh+rk+cv`
            // against `c0+sh+rk`, the world that ships.
            "cv" => p.geology_cover = true,
            // C-4: the country outside the belts wears by its rock (`WorldParams::relief_reads_rock`).
            "rr" => p.relief_reads_rock = true,
            other => panic!("unknown arm suffix {other:?}"),
        }
    }
    if map_anchor {
        let mut q = p.clone();
        q.tect.belt_causal = false;
        cartalith_engine::resolve_peak(&mut q);
        p.peak_m = q.peak_m;
    } else {
        cartalith_engine::resolve_peak(&mut p);
    }
    p
}

/// Median, min and max of a sample, for timings (`MISTAKES.md`: never a point estimate).
fn med(mut v: Vec<f64>) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[v.len() / 2], v[0], v[v.len() - 1])
}

/// Bilinear sample of a row-major field, x wrapped on a world and clamped otherwise, y clamped.
fn sample(f: &[f32], gw: usize, gh: usize, wrap: bool, x: f64, y: f64) -> f64 {
    let y = y.clamp(0.0, (gh - 1) as f64);
    let x = if wrap { x.rem_euclid(gw as f64) } else { x.clamp(0.0, (gw - 1) as f64) };
    let (x0, y0) = (x.floor() as usize % gw, y.floor() as usize);
    let x1 = if wrap { (x0 + 1) % gw } else { (x0 + 1).min(gw - 1) };
    let y1 = (y0 + 1).min(gh - 1);
    let (tx, ty) = (x - x.floor(), y - y.floor());
    let v = |xx: usize, yy: usize| f[yy * gw + xx] as f64;
    (v(x0, y0) * (1.0 - tx) + v(x1, y0) * tx) * (1.0 - ty) + (v(x0, y1) * (1.0 - tx) + v(x1, y1) * tx) * ty
}

/// The crests of one profile: local maxima above 0 whose topographic prominence (height above the higher of the
/// two lowest points between it and the next higher sample on each side, or the profile's end) is at least
/// `rel` of the profile's maximum. Returns their indices.
fn crests(prof: &[f64], rel: f64) -> Vec<usize> {
    let top = prof.iter().copied().fold(f64::MIN, f64::max);
    if top <= 0.0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 1..prof.len() - 1 {
        let v = prof[i];
        if !(v > 0.0 && v >= prof[i - 1] && v > prof[i + 1]) {
            continue;
        }
        let side = |dir: i64| {
            let mut lo = v;
            let mut j = i as i64 + dir;
            while j >= 0 && (j as usize) < prof.len() && prof[j as usize] <= v {
                lo = lo.min(prof[j as usize]);
                j += dir;
            }
            lo
        };
        if v - side(-1).max(side(1)) >= rel * top {
            out.push(i);
        }
    }
    out
}

/// Per-station crest statistics across every collision margin: (stations, share >= 2, >= 3, >= 4 crests, mean
/// adjacent spacing in cells).
fn belt_stations(polys: &[cartalith_terrain::BoundaryPolyline], f: &[f32], gw: usize, gh: usize, wrap: bool, reach: f64) -> (usize, f64, f64, f64, f64) {
    let (mut n, mut c2, mut c3, mut c4) = (0usize, 0usize, 0usize, 0usize);
    let mut gaps: Vec<f64> = Vec::new();
    for pl in polys.iter().filter(|p| p.kind == btype::COLLISION && p.pts.len() >= 24) {
        let m = pl.pts.len();
        let lo = m / 10;
        let mut k = lo.max(2);
        while k + 2 < m - lo {
            let (ax, ay) = (pl.pts[k - 2].0 as f64, pl.pts[k - 2].1 as f64);
            let (bx, by) = (pl.pts[k + 2].0 as f64, pl.pts[k + 2].1 as f64);
            let (tx, ty) = (bx - ax, by - ay);
            let tl = tx.hypot(ty).max(1e-9);
            let (nx, ny) = (-ty / tl, tx / tl);
            let (cx, cy) = (pl.pts[k].0 as f64, pl.pts[k].1 as f64);
            let steps = (reach * 2.0) as i64;
            let prof: Vec<f64> = (-steps..=steps).map(|s| sample(f, gw, gh, wrap, cx + nx * s as f64 * 0.5, cy + ny * s as f64 * 0.5)).collect();
            let c = crests(&prof, 0.05);
            n += 1;
            c2 += usize::from(c.len() >= 2);
            c3 += usize::from(c.len() >= 3);
            c4 += usize::from(c.len() >= 4);
            gaps.extend(c.windows(2).map(|w| (w[1] - w[0]) as f64 * 0.5));
            k += 8;
        }
    }
    let share = |c: usize| c as f64 / n.max(1) as f64;
    let gap = if gaps.is_empty() { f64::NAN } else { gaps.iter().sum::<f64>() / gaps.len() as f64 };
    (n, share(c2), share(c3), share(c4), gap)
}

/// Protects: nothing (an `#[ignore]`d measurement). BR-1's own cost: `planet_window::window_plates` (the planet's
/// plates, the window's placement and every cell's plate; median of five, min..max) at 800, 3 200, 12 800 and
/// 39 000 km on 2048 x 1311 and 8192 x 5244, with the Earth-like archetype's 16 plates. The widest window is the
/// worst case, since its warp lattice is sized in km (`MISTAKES.md`: time a loop whose size is in km at the planet's
/// width). Then the whole `generate_terrain` at 800 km with the window off (`b1`) and on (`w1`), five each, interleaved.
/// Run: `cargo test --release -p cartalith-godot --test mrb_belts time_planet_window -- --ignored --nocapture`.
#[test]
#[ignore]
fn time_planet_window() {
    let p = world_params(12345, 800.0, 2048, 1311, false, "w1");
    // The Earth-like archetype's plate count, `round(4 + 24 * 0.5)` (`world_structure_derived`).
    let n = 16usize;
    for (gw, gh) in [(2048usize, 1311usize), (8192, 5244)] {
        for km in [800.0, 3200.0, 12_800.0, 39_000.0] {
            let mut t = Vec::new();
            for _ in 0..5 {
                let t0 = Instant::now();
                let r = cartalith_terrain::planet_window::window_plates(gw, gh, km, p.tect.seed, n, p.tect.lloyd, p.tect.warp);
                t.push(t0.elapsed().as_secs_f64() * 1e3);
                std::hint::black_box(r);
            }
            let (m, lo, hi) = med(t);
            println!("BR1 window_plates {gw}x{gh} {km} km: {m:.0} ms ({lo:.0}..{hi:.0})");
        }
    }
    // The whole `generate_terrain` at 800 km with and without the window, the arms interleaved so drift in the
    // machine's load falls on both.
    let arms = ["b1", "w1"];
    let mut ts = [Vec::new(), Vec::new()];
    for _ in 0..5 {
        for (k, arm) in arms.iter().enumerate() {
            let q = world_params(12345, 800.0, 2048, 1311, false, arm);
            let t0 = Instant::now();
            std::hint::black_box(cartalith_engine::generate_terrain(&q));
            ts[k].push(t0.elapsed().as_secs_f64() * 1e3);
        }
    }
    for (k, arm) in arms.iter().enumerate() {
        let (m, lo, hi) = med(ts[k].clone());
        println!("BR1 generate_terrain 2048x1311 800 km {arm}: {m:.0} ms ({lo:.0}..{hi:.0})");
    }
}

/// Protects: nothing (an `#[ignore]`d measurement, see the module doc).
#[test]
#[ignore]
fn measure_multi_ridge_belts() {
    let out = std::env::var("MRB_OUT").ok().map(std::path::PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).expect("MRB_OUT");
    }
    let worlds: Vec<(&str, f64, usize, usize, bool)> = vec![
        ("region800", 800.0, 2048, 1311, false),
        ("world40k", 40_075.0, 2048, 1024, true),
        ("region1600", 1600.0, 2048, 1311, false),
        ("region3200", 3200.0, 2048, 1311, false),
        // CB-2's bar CB-C4 (a): the same 3 200 km window on half the grid (kilometres only), run only when named.
        ("region3200h", 3200.0, 1024, 656, false),
        ("region12800", 12_800.0, 2048, 1311, false),
    ];
    let only = std::env::var("MRB_WORLDS").ok();
    let seeds: Vec<i32> = std::env::var("MRB_SEEDS").map(|s| s.split(',').map(|x| x.parse().expect("seed")).collect()).unwrap_or_else(|_| SEEDS.to_vec());
    let arms: Vec<String> = std::env::var("MRB_ARMS").unwrap_or_else(|_| "base;b1".into()).split(';').map(str::to_string).collect();
    let frames: Vec<i32> = std::env::var("MRB_FRAME_SEEDS").map(|s| s.split(',').map(|x| x.parse().expect("seed")).collect()).unwrap_or_else(|_| vec![SEEDS[0]]);
    for &(tag, km, gw, gh, wrap) in &worlds {
        // The wide regions (BR-1's plate-count scaling) and CB-2's half-grid window run only when named.
        let named = only.as_deref().is_some_and(|o| o.split(',').any(|w| w == tag));
        if (only.is_some() && !named) || (only.is_none() && tag.starts_with("region") && tag != "region800") {
            continue;
        }
        let cell_km = km / gw as f64;
        for &seed in &seeds {
            let mut first: Option<(Vec<f32>, f64)> = None;
            let mut centre: Option<(f64, f64)> = None;
            for arm in &arms {
                let p = world_params(seed, km, gw, gh, wrap, arm);
                let t0 = Instant::now();
                let ws = cartalith_engine::generate_terrain(&p);
                let gen_ms = t0.elapsed().as_secs_f64() * 1e3;
                let crossing = p.tect.boundary_crossing_number;
                // `MRB_DUMP=<dir>`: the world's boundary mask as raw bytes, so the reference's own tracer can be run
                // on the same real mask (`tools/mrb_real_mask_check.js`, which prints the reference's
                // `trace digest` for the same mask).
                if let Ok(d) = std::env::var("MRB_DUMP") {
                    std::fs::write(std::path::Path::new(&d).join(format!("{tag}_s{seed}_{gw}x{gh}.mask")), &ws.boundary_mask).expect("dump");
                }
                // The tracer, as `generate_terrain` calls it.
                let skel = thin_mask(&ws.boundary_mask, gw, gh).iter().filter(|&&v| v != 0).count();
                let mut times = Vec::new();
                let mut graph = trace_boundaries(&ws.boundary_mask, gw, gh, crossing);
                for _ in 0..5 {
                    let t = Instant::now();
                    graph = trace_boundaries(&ws.boundary_mask, gw, gh, crossing);
                    times.push(t.elapsed().as_secs_f64() * 1e3);
                }
                // FNV-1a over (point count, then x and y of each point) per polyline, then the nodes, each value as
                // four little-endian bytes: the same digest `tools/mrb_real_mask_check.js` prints for the reference's own
                // tracer on the dumped mask, so the two can be compared on a real world.
                let mut fnv: u64 = 0xcbf2_9ce4_8422_2325;
                let mut mix = |v: u32| {
                    for b in v.to_le_bytes() {
                        fnv ^= b as u64;
                        fnv = fnv.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                };
                for pl in &graph.polylines {
                    mix(pl.pts.len() as u32);
                    for &(x, y) in &pl.pts {
                        mix(x as u32);
                        mix(y as u32);
                    }
                }
                for &(x, y) in &graph.nodes {
                    mix(x as u32);
                    mix(y as u32);
                }
                println!("MRB {tag} s{seed} {arm}: trace digest {fnv:#018x}");
                // Ruling KF's reading (`belt::window_reading`) of this world, and the gate's decision on it: printed on
                // every arm (the substrate is the same with `tect.belt_zones` off or on), so `w1` and `k1` read alike;
                // `k1`'s field differing from `w1`'s must agree with the decision.
                if let Some((r, on)) = kf_reading(&p, &ws) {
                    println!(
                        "KF {tag} s{seed} {arm}: collision {:.0} km, belt width {} km ({} of the window), gate {}",
                        r.collision_km,
                        r.width_km.map_or("-".into(), |w| format!("{w:.0}")),
                        r.width_km.map_or("-".into(), |w| format!("{:.2}", w / r.window_km)),
                        if on { "on" } else { "off" }
                    );
                }
                // BR-1's plate graph: plates present on the map, margins (plate pairs that touch), and the share of
                // margin cells by type (collision, ocean-continent subduction, island arc, rift, transform).
                {
                    let mut present = std::collections::BTreeSet::new();
                    let mut pairs = std::collections::BTreeSet::new();
                    for y in 0..gh {
                        for x in 0..gw {
                            let a = ws.plate_id[y * gw + x];
                            present.insert(a);
                            let mut nb = vec![];
                            if x + 1 < gw {
                                nb.push(y * gw + x + 1);
                            } else if wrap {
                                nb.push(y * gw);
                            }
                            if y + 1 < gh {
                                nb.push((y + 1) * gw + x);
                            }
                            for j in nb {
                                let b = ws.plate_id[j];
                                if b != a {
                                    pairs.insert((a.min(b), a.max(b)));
                                }
                            }
                        }
                    }
                    let mut by_type = [0usize; 6];
                    for &t in &ws.boundary_type {
                        by_type[(t as usize).min(5)] += 1;
                    }
                    let edge_cells: usize = by_type[1..].iter().sum();
                    let sh = |k: usize| by_type[k] as f64 / edge_cells.max(1) as f64;
                    let area_m = km * km * gh as f64 / gw as f64 / 1e6;
                    println!(
                        "MRB {tag} s{seed} {arm}: plates {} present, {} margins ({:.2} per million km^2) | margin cells: collision {:.3}, subduction {:.3}, arc {:.3}, rift {:.3}, transform {:.3}",
                        present.len(),
                        pairs.len(),
                        pairs.len() as f64 / area_m,
                        sh(1),
                        sh(2),
                        sh(3),
                        sh(4),
                        sh(5)
                    );
                }
                tag_boundary_types(&mut graph, &ws.boundary_type, gw);
                let pts: usize = graph.polylines.iter().map(|p| p.pts.len()).sum();
                let cols: Vec<&cartalith_terrain::BoundaryPolyline> = graph.polylines.iter().filter(|p| p.kind == btype::COLLISION).collect();
                let longest = cols.iter().max_by(|a, b| a.length.total_cmp(&b.length));
                // Where the zoom frames look: the longest collision margin, or on a world with none the longest
                // subduction or island-arc margin (a BR-1 window's one margin is often an Andean one), so x4 and x16
                // sit on the world's mountains rather than on the map's middle.
                let framed = longest.copied().or_else(|| {
                    graph
                        .polylines
                        .iter()
                        .filter(|p| p.kind == btype::SUBDUCTION_OC || p.kind == btype::ARC_OO)
                        .max_by(|a, b| a.length.total_cmp(&b.length))
                });
                let (tm, tlo, thi) = med(times);
                println!(
                    "MRB {tag} s{seed} {arm}: trace skeleton {skel} cells, {} junctions, {} polylines, {:.2} points/cell, {} collision margins, longest {:.1} km | trace {tm:.1} ms ({tlo:.1}..{thi:.1})",
                    graph.nodes.len(),
                    graph.polylines.len(),
                    pts as f64 / skel.max(1) as f64,
                    cols.len(),
                    longest.map_or(0.0, |l| l.length * cell_km)
                );
                // The orogeny field, rebuilt from the world's own inputs exactly as `generate_terrain` builds it.
                let (fold_k, trench_k, fault_block_k) = cartalith_engine::world_structure_orogeny_ks(&p.world_structure);
                let op = OrogenyParams {
                    blur_r: p.tect.blur_r,
                    seed: p.tect.seed,
                    shear: Some(&ws.shear_field),
                    fold_k,
                    trench_k,
                    fault_block_k,
                };
                // The stamp's time, median of three (`build_orogeny_field` alone, as `generate_terrain` calls it).
                let mut st = Vec::new();
                let mut raw = Vec::new();
                for _ in 0..3 {
                    let t = Instant::now();
                    raw = build_orogeny_field(&graph.polylines, &ws.stress_field, &ws.crust_field, gw, gh, &op);
                    st.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (sm, slo, shi) = med(st);
                println!("MRB {tag} s{seed} {arm}: stamp {sm:.0} ms ({slo:.0}..{shi:.0})");
                // FNV-1a over the raw field's f32 bits (little-endian): compares one world's orogeny stamp across code
                // versions (the MRB-2 removal, Ruling KC D3, was checked against the digests the MRB-2-era harness
                // printed for the `b1` arm, `multi-ridge-belts-2026-12-13/mrb2_harness.txt`).
                let mut rf: u64 = 0xcbf2_9ce4_8422_2325;
                for v in &raw {
                    for b in v.to_le_bytes() {
                        rf ^= b as u64;
                        rf = rf.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                }
                println!("MRB {tag} s{seed} {arm}: raw orogeny digest {rf:#018x}");
                let oro = smooth_orogeny(&raw, gw, gh, p.tect.blur_r, wrap);
                // `MRB_FIELDS=<dir>` (the mountain-belt study): the finished height field, the smoothed orogeny field and
                // the flow discharge as little-endian f32 rasters (`<world>_s<seed>_<arm>.{height,oro,flow}.f32`), the
                // river mask as bytes when the world has one, the rock map and LB-1's column map as bytes (`.rock.u8`,
                // `.col.u8`, for BR-2's rock-map sheet), and a JSON sidecar with the grid, the sea level, the
                // metres per height unit and the collision margins' points, so profiles can be measured outside Rust.
                if let Ok(d) = std::env::var("MRB_FIELDS") {
                    let dir = std::path::Path::new(&d);
                    let stem = format!("{tag}_s{seed}_{arm}");
                    let f32s = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
                    std::fs::write(dir.join(format!("{stem}.height.f32")), f32s(&ws.field)).expect("dump height");
                    std::fs::write(dir.join(format!("{stem}.oro.f32")), f32s(&oro)).expect("dump oro");
                    std::fs::write(dir.join(format!("{stem}.flow.f32")), f32s(&ws.flow_discharge)).expect("dump flow");
                    if let Some(m) = &ws.river_mask {
                        std::fs::write(dir.join(format!("{stem}.river.u8")), m).expect("dump rivers");
                    }
                    // BR-2's rock-map sheet: the app's rock map (`rock_top`, a `geology::Rock` index; 255 no layer) when
                    // the world has a geology column, and LB-1's foreland column under every cell (the code below).
                    if let Some(c) = ws.geology.column() {
                        std::fs::write(dir.join(format!("{stem}.rock.u8")), &c.rock_top).expect("dump rock");
                        // LB-4's bars: the rock exposed at the finished surface (`GeologyColumn::exposed` at
                        // `R_EXPOSE_M`, what karst, the carve and the rock layer read; 255 where no rock answers).
                        let r_expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, ws.sea_level, p.peak_m) as f32;
                        let exposed: Vec<u8> = (0..gw * gh).map(|i| c.exposed(i, ws.field[i], r_expose).map_or(255, |r| r as u8)).collect();
                        std::fs::write(dir.join(format!("{stem}.exposed.u8")), exposed).expect("dump exposed rock");
                    }
                    // LB-4's bars: BR-2's zone per cell as the engine drew it (`cartalith_engine::belt_zone_map`;
                    // absent where the stamps ran), and each margin cell's type, so a core cell's nearest margin can
                    // be told apart (an ocean-continent margin's core is its arc, not LB-B5's collision core).
                    if let Some(z) = cartalith_engine::belt_zone_map(&p) {
                        std::fs::write(dir.join(format!("{stem}.zone.u8")), z).expect("dump zones");
                        std::fs::write(dir.join(format!("{stem}.btype.u8")), &ws.boundary_type).expect("dump margin types");
                    }
                    // CB-2's bars: the envelope `E` in metres as the engine joined it (`cartalith_engine::belt_envelope`;
                    // absent without the causal switch or where no belt was drawn), and each margin as drawn (bar CB-C2
                    // (a): convergence against crest; bar CB-C4 (b): the summit and `L_s` per pair).
                    if let Some(cartalith_engine::BeltEnvelope { env_m: env, lines, raw0, under, ground, sea: env_sea, front, arc, structure, rise, beds, .. }) = cartalith_engine::belt_envelope(&p) {
                        std::fs::write(dir.join(format!("{stem}.env.f32")), f32s(&env)).expect("dump envelope");
                        // CB-5's second prototype (study section 11.8, "Harness dump"): the levelled ground `L`
                        // (`BeltEnvelope::ground`) as `<stem>.ground.f32`, and stage 3's surface `S3` exactly as the
                        // engine joins it (`belt::join_envelope` over the same inputs, with `belt_zone_map`'s zones)
                        // as `<stem>.s3.f32`, both in metres above the sea through the sidecar's `sea` and `mpu`, the
                        // conversion `.height.f32` is read with, so Python no longer low-passes CB-4's finished world.
                        // The margin lines go to `<stem>.lines.json`: `MarginLine` carries no points or strike, so
                        // what it holds is written, with the sea `L` was levelled against (`env_sea`, field units).
                        // Measurement only: nothing here feeds generation.
                        let mpu = p.peak_m / (1.0 - ws.sea_level);
                        let to_m = |v: &[f32]| v.iter().map(|&g| ((f64::from(g) - ws.sea_level) * mpu) as f32).collect::<Vec<f32>>();
                        std::fs::write(dir.join(format!("{stem}.ground.f32")), f32s(&to_m(&ground))).expect("dump ground");
                        // CB-4b (arc cores): `S0` (`raw0`) and the ground with the stamps taken off (`under`), both in the
                        // engine's raw units, so Python can say how deep the sea floor under a core lay. Measurement only.
                        std::fs::write(dir.join(format!("{stem}.raw0.f32")), f32s(&raw0)).expect("dump S0");
                        std::fs::write(dir.join(format!("{stem}.under.f32")), f32s(&under)).expect("dump under");
                        if let Some(z) = cartalith_engine::belt_zone_map(&p) {
                            let s3 = cartalith_terrain::belt::join_envelope(&raw0, &under, &ground, &env, &z, &arc, 1.0 - p.world_structure.continentality, p.peak_m);
                            std::fs::write(dir.join(format!("{stem}.s3.f32")), f32s(&to_m(&s3))).expect("dump S3");
                            // `MRB_STAGES` (CB-6, study section 11.10's "What the Rust must meet"): stage 5's surface
                            // (`<stem>.s5.f32`, metres as `.s3.f32`), the whalebacks (`<stem>.fold.f32`, metres; not
                            // written with the folds off) and bars CB-F1, CB-F2 and CB-C2 (b) read on the axes and the
                            // fold field. Measurement only.
                            if std::env::var("MRB_STAGES").is_ok() {
                                std::fs::write(dir.join(format!("{stem}.s5.f32")), f32s(&to_m(&structure.field))).expect("dump S5");
                                if !structure.fold_m.is_empty() {
                                    std::fs::write(dir.join(format!("{stem}.fold.f32")), f32s(&structure.fold_m)).expect("dump folds");
                                }
                                use cartalith_terrain::belt::structure::{crest_loops, strike_share, E_TOE_M};
                                let f = &structure.fold_m;
                                let on_low = (0..f.len()).filter(|&i| f[i] > 0.0 && env[i] <= 0.0).count();
                                let over = (0..f.len()).filter(|&i| f64::from(f[i]) > 0.8 * f64::from(env[i].max(0.0)) + 1e-3).count();
                                let sf = frame_of(&p);
                                let off_toe = structure
                                    .axes
                                    .iter()
                                    .filter(|a| {
                                        let (x, y) = (((a.x_km - sf.x0_km) / sf.cell_km) as usize, ((a.y_km - sf.y0_km) / sf.cell_km) as usize);
                                        f64::from(env[y.min(gh - 1) * gw + x.min(gw - 1)]) <= E_TOE_M
                                    })
                                    .count();
                                let folds = structure.axes.last().map_or(0, |a| a.fold + 1);
                                println!(
                                    "MRB {tag} s{seed} {arm}: stage 5 whalebacks {folds}, axis points {}, CB-F2 within 35 deg {:.3}, loops {}, CB-F1 fold cells where E <= 0 {on_low}, axis points at E <= toe {off_toe}, CB-C2(b) cells over 0.8 E {over}",
                                    structure.axes.len(),
                                    strike_share(&structure.axes, 35.0),
                                    crest_loops(&structure.axes)
                                );
                                // Stage 5 in the field's own units (`<stem>.s5u.f32`, before the world's sea-level solve,
                                // which moves the metre dumps' reference between arms), so two arms compare bit for bit.
                                std::fs::write(dir.join(format!("{stem}.s5u.f32")), f32s(&structure.field)).expect("dump S5 units");
                                // Step 5b (`+sh`; study section 11.10, "Thrust sheets on wide bare flanks", "What the Rust
                                // must meet"): the sheets in metres (`<stem>.sheet.f32`), their ground (`<stem>.sheetground.u8`,
                                // 1 on S3's mask), each sheet's traced length in km (`<stem>.sheetlen.json`), and the bars
                                // read on them here: CB-F2 on the sheet crests, CB-F1, CB-C2 (b), and no sheet on fold ground.
                                if !structure.sheet_m.is_empty() {
                                    let sm = &structure.sheet_m;
                                    std::fs::write(dir.join(format!("{stem}.sheet.f32")), f32s(sm)).expect("dump sheets");
                                    let sg: Vec<u8> = structure.sheet_ground.iter().map(|&b| u8::from(b)).collect();
                                    std::fs::write(dir.join(format!("{stem}.sheetground.u8")), &sg).expect("dump sheet ground");
                                    let sheets = structure.sheet_axes.last().map_or(0, |a| a.fold as usize + 1);
                                    let mut len = vec![0usize; sheets];
                                    for a in &structure.sheet_axes {
                                        len[a.fold as usize] += 1;
                                    }
                                    let km: Vec<String> = len.iter().map(|&k| format!("{}", k as f64 * cartalith_terrain::belt::structure::STEP_KM)).collect();
                                    std::fs::write(dir.join(format!("{stem}.sheetlen.json")), format!("[{}]", km.join(","))).expect("dump sheet lengths");
                                    let zones = cartalith_engine::belt_zone_map(&p).unwrap_or_default();
                                    let ridge = |i: usize| zones.get(i).is_some_and(|z| cartalith_terrain::belt::structure::FOLDED.contains(z) || cartalith_terrain::belt::structure::SHEETS.contains(z));
                                    let on_fold = (0..sm.len()).filter(|&i| sm[i] > 0.0 && (ridge(i) || f64::from(env[i]) <= E_TOE_M)).count();
                                    let off_ground = (0..sm.len()).filter(|&i| sm[i] > 0.0 && !structure.sheet_ground[i]).count();
                                    let low = (0..sm.len()).filter(|&i| (sm[i] > 0.0 || f[i] > 0.0) && env[i] <= 0.0).count();
                                    let over8 = (0..sm.len()).filter(|&i| f64::from(sm[i]) > 0.8 * f64::from(env[i].max(0.0)) + 1e-3).count();
                                    println!(
                                        "MRB {tag} s{seed} {arm}: sheets {sheets}, axis points {}, sheet ground cells {}, sheet cells {}, CB-F2 within 35 deg {}, loops {}, sheet cells on fold ground or E <= toe {on_fold}, off their ground {off_ground}, CB-F1 sheet or fold cells where E <= 0 {low}, CB-C2(b) sheet cells over 0.8 E {over8}",
                                        structure.sheet_axes.len(),
                                        sg.iter().filter(|&&b| b == 1).count(),
                                        sm.iter().filter(|&&v| v > 0.0).count(),
                                        // No sheet, no share: `strike_share` reads 1 on no axis point, which is not a reading.
                                        if structure.sheet_axes.is_empty() { "none".to_string() } else { format!("{:.3}", strike_share(&structure.sheet_axes, 35.0)) },
                                        crest_loops(&structure.sheet_axes)
                                    );
                                }
                                // CB-8 (study section 11.10, "CB-8's build specification, rock-free"): stage 5 eroded by
                                // `belt::dissect` alone, as generation calls it but on stage 5 itself (no relief term, no
                                // stand-in), the surface the Python erodes: `<stem>.s7.f32`, metres as `.s5.f32`. With
                                // `MRB_TWOX`, the depth bar: the same run on cells half as wide (stage 5, `E` and the rise
                                // upsampled bilinearly), its cut averaged back onto the map's cells (`cellsize.py twox`),
                                // the median ratio printed and the averaged cut taken off stage 5 as `<stem>.s7h.f32`.
                                if !rise.is_empty() {
                                    let sea0 = cartalith_terrain::apply_world_structure_sea_level(&structure.field, p.world_structure.continentality);
                                    // CB-7 (`+rk`): CB-8 reads the rock as the relief stage does (its sea's metres per unit), and
                                    // not at all where `ROCK_C` is 0 (the relief stage's rule); the rock is dumped either way.
                                    let mpu0 = p.peak_m / (1.0 - sea0);
                                    let rock_read = beds.as_ref().and_then(|b| b.erosion(&z, mpu0));
                                    let ero = rock_read.as_ref().filter(|_| cartalith_terrain::geology::beds::ROCK_C != 0.0);
                                    let (s7, ms, cut) = cb8_run(&p, sea0, &structure.field, &env, &rise, &z, sf.cell_km, gw, gh, ero);
                                    if let (Some(b), Some(e)) = (beds.as_ref(), rock_read.as_ref()) {
                                        cb7_dumps(dir, &stem, b, e, &structure, &cut, &z, &env, gw, gh, &format!("{tag} s{seed} {arm}"));
                                    }
                                    std::fs::write(dir.join(format!("{stem}.s7.f32")), f32s(&to_m(&s7))).expect("dump S7");
                                    // The rise in the dumps' metres (`<stem>.rise.f32`), and the relief stage's own sea
                                    // and metres per unit (`<stem>.cb8.json`: `sea0`, `mpu0`), so the Python erodes the same
                                    // surface with the same ground (`S5 >= sea0`) and floor (10 m over `sea0`).
                                    std::fs::write(dir.join(format!("{stem}.rise.f32")), f32s(&rise.iter().map(|&r| (f64::from(r) * mpu) as f32).collect::<Vec<f32>>()))
                                        .expect("dump rise");
                                    let moved = (0..s7.len()).filter(|&i| s7[i] != structure.field[i]).count();
                                    std::fs::write(dir.join(format!("{stem}.cb8.json")), format!("{{\"sea0\":{sea0},\"mpu0\":{},\"ms\":{ms},\"moved\":{moved}}}", p.peak_m / (1.0 - sea0)))
                                        .expect("dump CB-8 sidecar");
                                    println!("MRB {tag} s{seed} {arm}: CB-8 erosion {ms:.0} ms, {moved} cells moved");
                                    if std::env::var("MRB_TWOX").is_ok() {
                                        let up = |a: &[f32]| upsample2(a, gw, gh);
                                        // The zones on the finer cells: each fine cell takes its map cell's zone (nearest).
                                        let z2: Vec<u8> = (0..4 * gw * gh).map(|j| z[(j / (2 * gw) / 2) * gw + (j % (2 * gw)) / 2]).collect();
                                        // With CB-7, the rock on the finer cells (`beds_up2`): each fine cell its map cell's stack and
                                        // column, its depth bilinear over the ground.
                                        let fine_beds = beds.as_ref().map(|b| beds_up2(b, gw, gh));
                                        let fine_z = z2.clone();
                                        let fine_ero = fine_beds.as_ref().filter(|_| ero.is_some()).and_then(|b| b.erosion(&fine_z, mpu0));
                                        let (fine, _, _) = cb8_run(&p, sea0, &up(&structure.field), &up(&env), &up(&rise), &z2, sf.cell_km / 2.0, 2 * gw, 2 * gh, fine_ero.as_ref());
                                        let fine_in = up(&structure.field);
                                        let mut half = structure.field.clone();
                                        let (mut own, mut halved) = (Vec::new(), Vec::new());
                                        for i in 0..gw * gh {
                                            let (x, y) = (i % gw, i / gw);
                                            let at = [(2 * y) * 2 * gw + 2 * x, (2 * y) * 2 * gw + 2 * x + 1, (2 * y + 1) * 2 * gw + 2 * x, (2 * y + 1) * 2 * gw + 2 * x + 1];
                                            let cut = at.iter().map(|&j| f64::from(fine_in[j]) - f64::from(fine[j])).sum::<f64>() / 4.0;
                                            let moved_all = at.iter().all(|&j| fine[j] != fine_in[j]);
                                            if s7[i] != structure.field[i] && moved_all {
                                                own.push(f64::from(structure.field[i]) - f64::from(s7[i]));
                                                halved.push(cut);
                                            }
                                            if s7[i] != structure.field[i] {
                                                half[i] = (f64::from(structure.field[i]) - cut) as f32;
                                            }
                                        }
                                        let med = |v: &mut Vec<f64>| {
                                            v.sort_by(f64::total_cmp);
                                            v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
                                        };
                                        let (a, b) = (med(&mut own) * mpu, med(&mut halved) * mpu);
                                        println!("MRB {tag} s{seed} {arm}: CB-8 depth at half the cell: median cut {a:.1} m own, {b:.1} m half, ratio {:.3} ({} cells)", b / a, own.len());
                                        std::fs::write(dir.join(format!("{stem}.s7h.f32")), f32s(&to_m(&half))).expect("dump S7 half");
                                    }
                                }
                            }
                        }
                        let ls: Vec<String> = lines
                            .iter()
                            .map(|l| {
                                format!(
                                    "{{\"pair\":[{},{}],\"upper\":{},\"v_cm\":{},\"length_km\":{},\"summit_m\":{},\"crest_m\":{},\"mean_crest_m\":{},\"cells\":{}}}",
                                    l.pair.0, l.pair.1, l.upper, l.v_cm, l.length_km, l.summit_m, l.crest_m, l.mean_crest_m, l.cells
                                )
                            })
                            .collect();
                        let lj = format!("{{\"env_sea\":{env_sea},\"sea\":{},\"mpu\":{mpu},\"front\":{front},\"lines\":[{}]}}", ws.sea_level, ls.join(","));
                        std::fs::write(dir.join(format!("{stem}.lines.json")), lj).expect("dump margin lines");
                        for l in &lines {
                            println!(
                                "MRB {tag} s{seed} {arm}: margin {}-{} upper {}: v {:.3} cm/yr, L_s {:.1} km, summit {:.1} m, crest {:.1} m, mean crest {:.1} m, {} cells",
                                l.pair.0, l.pair.1, l.upper, l.v_cm, l.length_km, l.summit_m, l.crest_m, l.mean_crest_m, l.cells
                            );
                        }
                    }
                    // CB-0's closed-basin and lake counts (the parked BR-4 branch's `br4_measure.py`): the water
                    // classification the lakes are read from (`cartalith_civ::build_water_bodies`: 0 land, 1 sea, 2 lake).
                    let wb = cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, p.world, Some(&ws.rainfall));
                    std::fs::write(dir.join(format!("{stem}.water.u8")), &wb.classification).expect("dump water");
                    let frame = frame_of(&p);
                    let column_code = |xk: f64, yk: f64| -> u8 {
                        let c = cartalith_terrain::foreland::column_at(xk, yk, p.tect.seed);
                        let det = match c.detachment {
                            cartalith_terrain::foreland::Detachment::Shale => 0,
                            cartalith_terrain::foreland::Detachment::Salt => 1,
                            cartalith_terrain::foreland::Detachment::Basement => 2,
                        };
                        2 * det + u8::from(c.thick)
                    };
                    let col_map: Vec<u8> = (0..gw * gh)
                        .map(|i| {
                            let (xk, yk) = frame.km(i % gw, i / gw);
                            column_code(xk, yk)
                        })
                        .collect();
                    std::fs::write(dir.join(format!("{stem}.col.u8")), col_map).expect("dump column");
                    // BR-3 and LB-3 (bar LB-B4): the competent member each cell folds (`foreland::factors_at`, the
                    // blend the fold field reads, km, f32) and its patch (`column_at`'s segment, u32), so crest spacing
                    // is read against the member per segment.
                    let (tc, seg): (Vec<f32>, Vec<u32>) = (0..gw * gh)
                        .map(|i| {
                            let (xk, yk) = frame.km(i % gw, i / gw);
                            (
                                cartalith_terrain::foreland::factors_at(xk, yk, p.tect.seed).competent_km as f32,
                                cartalith_terrain::foreland::column_at(xk, yk, p.tect.seed).segment,
                            )
                        })
                        .unzip();
                    std::fs::write(dir.join(format!("{stem}.tc.f32")), f32s(&tc)).expect("dump competent member");
                    std::fs::write(dir.join(format!("{stem}.seg.u32")), seg.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>())
                        .expect("dump segment");
                    let of_kind = |kind: u8| -> Vec<String> {
                        graph
                            .polylines
                            .iter()
                            .filter(|pl| pl.kind == kind)
                            .map(|pl| format!("[{}]", pl.pts.iter().map(|&(x, y)| format!("[{x},{y}]")).collect::<Vec<_>>().join(",")))
                            .collect()
                    };
                    // LB-1's column under each collision point (BR-2 and LB-2's per-class measures): 2 x detachment
                    // (0 shale, 1 salt, 2 a craton's cover) + 1 where the cover is thick.
                    let cols: Vec<String> = graph
                        .polylines
                        .iter()
                        .filter(|pl| pl.kind == btype::COLLISION)
                        .map(|pl| {
                            let codes = pl.pts.iter().map(|&(x, y)| {
                                let (xk, yk) = frame.km(x, y);
                                column_code(xk, yk).to_string()
                            });
                            format!("[{}]", codes.collect::<Vec<_>>().join(","))
                        })
                        .collect();
                    let mpu = p.peak_m / (1.0 - ws.sea_level);
                    let json = format!(
                        "{{\"gw\":{gw},\"gh\":{gh},\"km\":{km},\"wrap\":{wrap},\"sea\":{},\"mpu\":{mpu},\"frame\":[{},{},{}],\"collision\":[{}],\"subduction\":[{}],\"collision_col\":[{}]}}",
                        ws.sea_level,
                        frame.x0_km,
                        frame.y0_km,
                        frame.cell_km,
                        of_kind(btype::COLLISION).join(","),
                        of_kind(btype::SUBDUCTION_OC).join(","),
                        cols.join(",")
                    );
                    std::fs::write(dir.join(format!("{stem}.json")), json).expect("dump json");
                }
                // Each station reaches as far as the collision stamp does: `blur_r * 3.3` (`build_orogeny_field`'s
                // own radius, `blur_r` floored at 4 as there).
                let blur = (if p.tect.blur_r == 0.0 { 18.0 } else { p.tect.blur_r }).max(4.0);
                let reach = blur * 3.3;
                let (n, s2, s3, s4, gap) = belt_stations(&graph.polylines, &oro, gw, gh, wrap, reach);
                println!(
                    "MRB {tag} s{seed} {arm}: belt {n} stations, >=2 crests {:.2}, >=3 {:.2}, >=4 {:.2}, mean crest spacing {:.1} cells ({:.0} km)",
                    s2, s3, s4, gap, gap * cell_km
                );
                // The terrain.
                let sea = ws.sea_level;
                let mpu = p.peak_m / (1.0 - sea);
                let f = &ws.field;
                let mut land: Vec<f64> = f.iter().filter(|&&v| v as f64 > sea).map(|&v| (v as f64 - sea) * mpu).collect();
                land.sort_by(f64::total_cmp);
                let q = |t: f64| land.get(((land.len() as f64 - 1.0) * t) as usize).copied().unwrap_or(f64::NAN);
                let (rms, moved) = match &first {
                    Some((f0, mpu0)) => {
                        let (mut s, mut nl, mut mv) = (0.0, 0usize, 0usize);
                        for i in 0..f.len() {
                            mv += usize::from(f[i] != f0[i]);
                            if f[i] as f64 > sea || f0[i] as f64 > sea {
                                let d = (f[i] as f64 - f0[i] as f64) * mpu0;
                                s += d * d;
                                nl += 1;
                            }
                        }
                        ((s / nl.max(1) as f64).sqrt(), mv as f64 / f.len() as f64)
                    }
                    None => (0.0, 0.0),
                };
                println!(
                    "MRB {tag} s{seed} {arm}: terrain land {:.3}, land m p10 {:.0} p50 {:.0} p90 {:.0} p99 {:.0} max {:.0} | vs first arm RMS {rms:.1} m, {:.3} of cells moved | generate {gen_ms:.0} ms",
                    land.len() as f64 / f.len() as f64,
                    q(0.10),
                    q(0.50),
                    q(0.90),
                    q(0.99),
                    land.last().copied().unwrap_or(f64::NAN),
                    moved
                );
                if first.is_none() {
                    first = Some((f.to_vec(), mpu));
                }
                let Some(o) = out.as_ref() else { continue };
                if !frames.contains(&seed) {
                    continue;
                }
                let pick = || {
                    framed.map_or((gw as f64 / 2.0, gh as f64 / 2.0), |l| {
                        let m = l.pts[l.pts.len() / 2];
                        (m.0 as f64, m.1 as f64)
                    })
                };
                // Arms on the same plates share the first arm's spot, so before and after frame the same ground; a
                // planet-window arm has other plates altogether (BR-1), so it frames its own margin.
                let at = std::env::var("MRB_FRAME_AT").ok().and_then(|v| {
                    let (fx, fy) = v.split_once(',')?;
                    Some((fx.trim().parse::<f64>().ok()? * gw as f64, fy.trim().parse::<f64>().ok()? * gh as f64))
                });
                let c = match at {
                    Some(c) => c,
                    None if p.tect.planet_window => pick(),
                    None => *centre.get_or_insert_with(pick),
                };
                let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
                a.npr.peak_m = p.peak_m;
                let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
                let lakes = render::water_bodies_floored_keep(&ws.field, &ws.rainfall, gw, gh, sea, wrap, None, ws.volcanoes.as_deref().map(|v| v.as_slice())).classification;
                let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, wrap, &a, Some(km));
                let ctx = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, wrap, 55.0, 5.0, a.clone(), &pre)
                    .expect("context")
                    .with_lithology(&lith)
                    .with_lakes(&lakes);
                let tf = TileFields::new(&ctx, None);
                let fit = SCREEN_W as f64 / gw as f64;
                for (view, k, (cx, cy)) in [("x1", 1.0, (gw as f64 / 2.0, gh as f64 / 2.0)), ("x4", 4.0, c), ("x16", 16.0, c)] {
                    let rgb = frame(&ctx, &tf, cx, cy, fit * k, p.tect.seed);
                    write_png(&o.join(format!("{tag}_s{seed}_{arm}_{view}.png")), SCREEN_W, SCREEN_H, &rgb);
                }
            }
        }
    }
}

/// Ruling KF's reading of a generated world (`cartalith_terrain::belt::window_reading`) and `belt::belts_on`'s decision,
/// rebuilt from the world's own substrate outputs (plate map, stress, crust, margin types; the plates from
/// `window_plates`, as the engine lays them out) exactly as `tectonic_substrate` builds the gate's inputs, the peak
/// included (`cartalith_engine::gate_peak_m`: the map's own anchor under CB-3's planet anchor). `None` off a planet frame
/// (no window and no world map) or without World Structure.
fn kf_reading(p: &WorldParams, ws: &cartalith_engine::WorldState) -> Option<(cartalith_terrain::belt::WindowReading, bool)> {
    if !p.world_structure.enabled || !(p.world || p.tect.planet_window) {
        return None;
    }
    let (gw, gh) = (p.gw, p.gh);
    let (plates, frame) = if p.world {
        return None; // the planet always draws its belts (Ruling KF); its plates are `build_plates`' and not rebuilt here
    } else {
        let (pl, _, fr) = cartalith_terrain::planet_window::window_plates(gw, gh, p.map_width_km, p.tect.seed, p.tect.plates, p.tect.lloyd, p.tect.warp);
        (pl, fr)
    };
    let mut graph = trace_boundaries(&ws.boundary_mask, gw, gh, p.tect.boundary_crossing_number);
    tag_boundary_types(&mut graph, &ws.boundary_type, gw);
    let (_, trench_k, _) = cartalith_engine::world_structure_orogeny_ks(&p.world_structure);
    let inp = cartalith_terrain::belt::BeltInputs {
        gw,
        gh,
        world: p.world,
        frame,
        seed: p.tect.seed,
        plate_id: &ws.plate_id,
        plates: &plates,
        vel: p.tect.vel,
        cm_per_unit: cartalith_engine::PEAK_CM_PER_UNIT,
        crust: &ws.crust_field,
        boundary_type: &ws.boundary_type,
        stress: &ws.stress_field,
        peak_m: cartalith_engine::gate_peak_m(p),
        trench_k,
        folds: p.tect.belt_folds,
        causal: None,
    };
    Some((cartalith_terrain::belt::window_reading(&inp, &graph.polylines, p.map_width_km), cartalith_terrain::belt::belts_on(&inp, &graph.polylines, p.map_width_km)))
}

/// Where a world's cells lie on the planet (LB-1): a window's frame from `window_plates` (the planet layout it is cut
/// from), a world map's the planet itself.
/// CB-8's erosion (`belt::dissect`) on `field` as generation calls it (`sea` the relief stage's, the archetype's solve on
/// stage 5, and `OrogenTuning::floor_m` over it; `zone` the drawn zones D12's fade reads), returning the eroded field and
/// its wall time in ms. Measurement only.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)] // measurement only: the relief stage's own inputs, named
fn cb8_run(
    p: &WorldParams,
    sea: f64,
    field: &[f32],
    env: &[f32],
    rise: &[f32],
    zone: &[u8],
    cell_km: f64,
    gw: usize,
    gh: usize,
    rock: Option<&cartalith_terrain::geology::beds::Erosion>,
) -> (Vec<f32>, f64, Vec<f32>) {
    let floor = sea + cartalith_terrain::geology::m_to_norm(cartalith_terrain::orogen::OrogenTuning::default().floor_m, sea, p.peak_m);
    let mut out = field.to_vec();
    let t = Instant::now();
    let cut = cartalith_terrain::belt::dissect::dissect(
        &mut out,
        &cartalith_terrain::belt::dissect::DissectInputs { gw, gh, world: p.world, cell_km, env_m: env, zone, rise, sea, floor, rock },
    );
    (out, t.elapsed().as_secs_f64() * 1e3, cut)
}

/// **CB-7's dumps and the bars read in Rust** (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11), for a `+rk` arm under
/// `MRB_STAGES`: the rock at stage 6 and after the harness's stage 7 (`<stem>.rk6.u8`, `.rk7.u8`, `geology::Rock`
/// indexes), the intersect ground (`.ig.u8`), the schist band (`.band.u8`), the prism ground (`.prism.u8`), the lens
/// share (`.lens.f32`), step 7's fill (`.fillm.f32`, m), stage 6's depth (`.dep.f32`, km, NaN off the ground) and CB-8's
/// cut (`.cut.f32`, field units). Printed: G4 (crests on the member, syncline floors weak, at level 0 outside the band),
/// G12 (syncline floors weak with the level), G5 (zone-2 land cover and gneiss at stages 6 and 7) and the prism's and
/// band's cells. Measurement only.
#[allow(clippy::too_many_arguments)]
fn cb7_dumps(
    dir: &std::path::Path,
    stem: &str,
    b: &cartalith_terrain::geology::beds::BeltBeds,
    e: &cartalith_terrain::geology::beds::Erosion,
    st: &cartalith_terrain::belt::structure::Structure,
    cut: &[f32],
    z: &[u8],
    env: &[f32],
    gw: usize,
    gh: usize,
    label: &str,
) {
    use cartalith_terrain::geology::Rock;
    let n = gw * gh;
    let f32s = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let cutf: Vec<f64> = cut.iter().map(|&c| f64::from(c)).collect();
    let rk6 = e.rock(&vec![0.0; n], &[]);
    let rk7 = e.rock(&cutf, &[]);
    std::fs::write(dir.join(format!("{stem}.rk6.u8")), &rk6).expect("dump rock 6");
    std::fs::write(dir.join(format!("{stem}.rk7.u8")), &rk7).expect("dump rock 7");
    let bytes = |v: &dyn Fn(usize) -> bool| (0..n).map(|i| u8::from(v(i))).collect::<Vec<u8>>();
    std::fs::write(dir.join(format!("{stem}.ig.u8")), bytes(&|i| b.on(i))).expect("dump ground");
    std::fs::write(dir.join(format!("{stem}.band.u8")), bytes(&|i| b.band[i])).expect("dump band");
    std::fs::write(dir.join(format!("{stem}.prism.u8")), bytes(&|i| st.prism[i])).expect("dump prism");
    std::fs::write(dir.join(format!("{stem}.lens.f32")), f32s(&st.lens_share)).expect("dump lens");
    std::fs::write(dir.join(format!("{stem}.fillm.f32")), f32s(&st.fill_m)).expect("dump fill");
    std::fs::write(dir.join(format!("{stem}.dep.f32")), f32s(&b.depth_km.iter().map(|&d| d as f32).collect::<Vec<f32>>())).expect("dump depth");
    std::fs::write(dir.join(format!("{stem}.cut.f32")), f32s(cut)).expect("dump cut");
    let member = |r: Rock| matches!(r, Rock::Limestone | Rock::Sandstone);
    let rock = |v: u8| Rock::from_u8(v).expect("a rock");
    // G4: at level 0 (`d` less `t0 x level`) and outside the band.
    let d0: Vec<f64> = (0..n).map(|i| b.depth_km[i] - f64::from(b.level_km[i])).collect();
    let (mut crest, mut crest_m, mut floor, mut floor_w, mut floor_l, mut floor_lw) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    for i in (0..n).filter(|&i| b.on(i) && !b.band[i]) {
        if st.lens_share[i] >= 0.5 && st.fill_m[i] <= 1.0 {
            crest += 1;
            crest_m += usize::from(member(b.pair_at(i, &d0).0));
        }
        if st.fill_m[i] > 1.0 {
            floor += 1;
            floor_w += usize::from(b.pair_at(i, &d0).0 == Rock::Shale);
            floor_l += 1;
            floor_lw += usize::from(rock(rk6[i]) == Rock::Shale);
        }
    }
    let sh = |a: usize, b: usize| if b == 0 { "none".to_string() } else { format!("{:.3}", a as f64 / b as f64) };
    // G5: zone-2 land (over the toe; the intersect ground's land) cover and gneiss, at stages 6 and 7.
    let z2: Vec<usize> = (0..n).filter(|&i| z[i] == cartalith_terrain::belt::zone::FOLD_BELT && f64::from(env[i]) > cartalith_terrain::belt::structure::E_TOE_M && b.on(i)).collect();
    let cover = |r: &[u8]| z2.iter().filter(|&&i| matches!(rock(r[i]), Rock::Limestone | Rock::Sandstone | Rock::Shale) || (b.band[i] && rock(r[i]) == Rock::Schist)).count();
    let gneiss = |r: &[u8]| z2.iter().filter(|&&i| rock(r[i]) == Rock::Gneiss).count();
    println!(
        "MRB {label}: CB-7 ground {} cells (prism {}, band {}), stacks {}; G4 crests on the member {} ({crest}), syncline floors weak {} ({floor}); G12 floors weak with the level {}; G5 zone-2 land {}: cover {} / {}, gneiss {} / {} (stage 6 / 7)",
        (0..n).filter(|&i| b.on(i)).count(),
        st.prism.iter().filter(|&&p| p).count(),
        b.band.iter().filter(|&&p| p).count(),
        b.stacks.len(),
        sh(crest_m, crest),
        sh(floor_w, floor),
        sh(floor_lw, floor_l),
        z2.len(),
        sh(cover(&rk6), z2.len()),
        sh(cover(&rk7), z2.len()),
        sh(gneiss(&rk6), z2.len()),
        sh(gneiss(&rk7), z2.len()),
    );
}

/// **CB-7's stage 6 on cells half as wide** (`MRB_TWOX`, the depth bar with the rock): each fine cell takes its map
/// cell's stack, band and off-ground column (nearest), and its depth bilinear over the map cells on the ground around it
/// (the weights of those off it dropped), so a limb's depth does not step at the map's cells. Measurement only.
fn beds_up2(b: &cartalith_terrain::geology::beds::BeltBeds, gw: usize, gh: usize) -> cartalith_terrain::geology::beds::BeltBeds {
    let (fw, fh) = (2 * gw, 2 * gh);
    let near = |j: usize| (j / fw / 2) * gw + (j % fw) / 2;
    let at = |v: usize, n: usize| {
        let u = ((v as f64 + 0.5) / 2.0 - 0.5).clamp(0.0, (n - 1) as f64);
        let lo = u.floor() as usize;
        (lo, (lo + 1).min(n - 1), u - lo as f64)
    };
    let mut out = cartalith_terrain::geology::beds::BeltBeds::default();
    (out.gw, out.gh, out.world, out.stacks) = (fw, fh, b.world, b.stacks.clone());
    out.stack = (0..fw * fh).map(|j| b.stack[near(j)]).collect();
    out.band = (0..fw * fh).map(|j| b.band[near(j)]).collect();
    out.level_km = (0..fw * fh).map(|j| b.level_km[near(j)]).collect();
    out.depth_km = (0..fw * fh)
        .map(|j| {
            if !b.on(near(j)) {
                return f64::NAN;
            }
            let ((y0, y1, wy), (x0, x1, wx)) = (at(j / fw, gh), at(j % fw, gw));
            let (mut s, mut w) = (0.0, 0.0);
            for (q, k) in [(y0 * gw + x0, (1.0 - wx) * (1.0 - wy)), (y0 * gw + x1, wx * (1.0 - wy)), (y1 * gw + x0, (1.0 - wx) * wy), (y1 * gw + x1, wx * wy)] {
                if b.on(q) {
                    s += k * b.depth_km[q];
                    w += k;
                }
            }
            s / w
        })
        .collect();
    let (top, sub, d0) = b.stage6_off().expect("stage 6 set");
    let col = cartalith_terrain::geology::GeologyColumn {
        rock_top: (0..fw * fh).map(|j| top[near(j)]).collect(),
        rock_sub: (0..fw * fh).map(|j| sub[near(j)]).collect(),
        // `set_stage6` reads the contact as a depth under the field: on a zero field at 1 000 m a unit, `-d0` units.
        contact: (0..fw * fh).map(|j| -d0[near(j)]).collect(),
        regolith: vec![0.0; fw * fh],
        volcanic_setting: vec![0; fw * fh],
        construction: cartalith_terrain::geology::Construction::Off,
        painted: None,
    };
    out.set_stage6(&col, &vec![0.0; fw * fh], 1000.0);
    out
}

/// `a` on cells half as wide, cell centred and bilinear, the outer half cell held (`cellsize.up`: `ndi.zoom`, order 1,
/// `grid_mode`, `nearest`), for `MRB_TWOX`. Measurement only.
fn upsample2(a: &[f32], gw: usize, gh: usize) -> Vec<f32> {
    let at = |v: usize, n: usize| {
        let u = ((v as f64 + 0.5) / 2.0 - 0.5).clamp(0.0, (n - 1) as f64);
        let lo = u.floor() as usize;
        (lo, (lo + 1).min(n - 1), u - lo as f64)
    };
    let mut out = vec![0f32; 4 * gw * gh];
    for y in 0..2 * gh {
        for x in 0..2 * gw {
            let ((y0, y1, wy), (x0, x1, wx)) = (at(y, gh), at(x, gw));
            let row = |r: usize| f64::from(a[r * gw + x0]) * (1.0 - wx) + f64::from(a[r * gw + x1]) * wx;
            out[y * 2 * gw + x] = (row(y0) * (1.0 - wy) + row(y1) * wy) as f32;
        }
    }
    out
}

fn frame_of(p: &WorldParams) -> cartalith_terrain::planet_window::PlanetFrame {
    if p.world {
        cartalith_terrain::planet_window::PlanetFrame::world(p.map_width_km, p.gw)
    } else {
        cartalith_terrain::planet_window::window_plates(p.gw, p.gh, p.map_width_km, p.tect.seed, p.tect.plates, p.tect.lloyd, p.tect.warp).2
    }
}

/// Protects: nothing (an `#[ignore]`d measurement): **LB-1's foreland column** (`cartalith_terrain::foreland`, owner
/// Ruling KE) on the app's worlds, the input of `docs/evidence/belt-column-lb1-2026-12-13/`. Arm `w1` (BR-1 on).
///
/// - **LB-B1** (`MOUNTAIN_BELT_REALISM_STUDY.md` section 10.5), on the 40 075 km world: along every collision margin
///   of the traced graph, the runs of one segment (cut by the polyline's ends excluded), their length in km (median,
///   p25-p75, and the share in 200-600 km), the changes of cover class or detachment per 1 000 km, and the share of
///   collision-margin length on salt (Ruling KE LD2: about 0.3), on a craton's cover (basement), and thick cover.
/// - **LB-B6**, an 800 km and a 3 200 km window of one seed: each margin cell of the 800 km window is matched to the
///   3 200 km window's margin cell nearest it in planet km; prints the share matched within 3 km and, of those, the
///   share whose column (read at each window's own cell) is the same segment. Both windows are cut from one planet,
///   so a margin they share must read one column.
///
/// Run: `cargo test --release -p cartalith-godot --test mrb_belts measure_foreland_column -- --ignored --nocapture`.
#[test]
#[ignore]
fn measure_foreland_column() {
    use cartalith_terrain::foreland::{column_at, Detachment};
    let seeds: Vec<i32> = std::env::var("MRB_SEEDS").map(|s| s.split(',').map(|x| x.parse().expect("seed")).collect()).unwrap_or_else(|_| SEEDS.to_vec());
    for &seed in &seeds {
        // LB-B1 on the planet world.
        let p = world_params(seed, 40_075.0, 2048, 1024, true, "w1");
        let ws = cartalith_engine::generate_terrain(&p);
        let fr = frame_of(&p);
        let mut graph = trace_boundaries(&ws.boundary_mask, p.gw, p.gh, true);
        tag_boundary_types(&mut graph, &ws.boundary_type, p.gw);
        let (mut total, mut salt, mut base, mut thick, mut changes) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0usize);
        let mut runs: Vec<f64> = Vec::new();
        for pl in graph.polylines.iter().filter(|q| q.kind == btype::COLLISION && q.pts.len() >= 2) {
            let col = |k: usize| {
                let (x, y) = fr.km(pl.pts[k].0, pl.pts[k].1);
                column_at(x, y, seed)
            };
            let mut prev = col(0);
            let (mut run, mut first) = (0.0f64, true);
            for k in 1..pl.pts.len() {
                let (a, b) = (pl.pts[k - 1], pl.pts[k]);
                let step = ((a.0 as f64 - b.0 as f64).hypot(a.1 as f64 - b.1 as f64)).min(1.5) * fr.cell_km;
                let c = col(k);
                total += step;
                salt += if c.detachment == Detachment::Salt { step } else { 0.0 };
                base += if c.detachment == Detachment::Basement { step } else { 0.0 };
                thick += if c.thick { step } else { 0.0 };
                run += step;
                if c.segment != prev.segment {
                    if !first {
                        runs.push(run);
                    }
                    first = false;
                    run = 0.0;
                    changes += usize::from(c.thick != prev.thick || c.detachment != prev.detachment);
                }
                prev = c;
            }
        }
        runs.sort_by(f64::total_cmp);
        let q = |t: f64| runs.get(((runs.len() as f64 - 1.0) * t) as usize).copied().unwrap_or(f64::NAN);
        let inside = runs.iter().filter(|&&r| (200.0..=600.0).contains(&r)).count() as f64 / runs.len().max(1) as f64;
        println!(
            "LB1 world40k s{seed}: collision margin {total:.0} km, {} whole segments, length median {:.0} km (p25 {:.0}, p75 {:.0}), {inside:.2} in 200-600 km | {:.2} class or detachment changes per 1 000 km | salt {:.3}, basement {:.3}, thick {:.3} of the length",
            runs.len(),
            q(0.5),
            q(0.25),
            q(0.75),
            1000.0 * changes as f64 / total.max(1e-9),
            salt / total.max(1e-9),
            base / total.max(1e-9),
            thick / total.max(1e-9)
        );
        // LB-B6: an 800 km and a 3 200 km window of the same seed.
        let margin_cells = |p: &WorldParams| {
            let ws = cartalith_engine::generate_terrain(p);
            let fr = frame_of(p);
            let cells: Vec<(f64, f64)> =
                (0..p.gw * p.gh).filter(|&i| ws.boundary_mask[i] != 0).map(|i| fr.km(i % p.gw, i / p.gw)).collect();
            cells
        };
        let a = margin_cells(&world_params(seed, 800.0, 2048, 1311, false, "w1"));
        let b = margin_cells(&world_params(seed, 3200.0, 2048, 1311, false, "w1"));
        // A coarse bucket grid over the 3 200 km window's cells, 10 km buckets.
        let mut grid: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
        for &(x, y) in &b {
            grid.entry(((x / 10.0).floor() as i64, (y / 10.0).floor() as i64)).or_default().push((x, y));
        }
        let (mut matched, mut same) = (0usize, 0usize);
        for &(x, y) in &a {
            let (gx, gy) = ((x / 10.0).floor() as i64, (y / 10.0).floor() as i64);
            let mut best = (f64::INFINITY, (0.0, 0.0));
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for &(bx, by) in grid.get(&(gx + dx, gy + dy)).map(Vec::as_slice).unwrap_or(&[]) {
                        let d = (bx - x).hypot(by - y);
                        if d < best.0 {
                            best = (d, (bx, by));
                        }
                    }
                }
            }
            if best.0 <= 3.0 {
                matched += 1;
                same += usize::from(column_at(x, y, seed).segment == column_at(best.1 .0, best.1 .1, seed).segment);
            }
        }
        println!(
            "LB1 window s{seed}: 800 km margin cells {}, matched within 3 km in the 3 200 km window {:.3}, same segment {:.4} of those",
            a.len(),
            matched as f64 / a.len().max(1) as f64,
            same as f64 / matched.max(1) as f64
        );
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

/// One tile through the shipped path (`pyramid_tile_padded` then the water-aware colouriser); `iq_snowline_gully.rs`'s.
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

/// A `SCREEN_W` x `SCREEN_H` RGB frame at pyramid level `z`, bilinear from the level's tiles, wrapped in x on a world.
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
