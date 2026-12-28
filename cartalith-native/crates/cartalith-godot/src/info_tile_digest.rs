//! **GT-info: byte digests of the deep-zoom info tiles** (`REFACTOR_PLAN.md` §2 GT-info, §3.1 G0-h, 2026-12-21).
//! `info_tile` (with `lod_bridge`'s pyramid and `sample_bridge`'s colour ramps) moves to `cartalith-render` at
//! T3-b; this is the record that the tiles it synthesises are the same bytes before and after.
//!
//! **What it covers:** all eight tiled views (`info_tile::TILED_VIEWS`: elevation, temperature, rain, flow,
//! slope, aspect, crust age, rock resistance) at the three zoom levels the plan names, **x1, x4 and x16 on the
//! desktop fit** (the level `lod_bridge::level_for_zoom_to` gives for `1600 / gw` times the zoom, the way
//! `lod_tile_bench` picks its levels), over a 2 x 2 block of tiles centred on the world's highest land cell (so
//! the tiles carry relief, coast and water). One `INFO` line per tile: view, zoom, level, column, row, size and
//! the FNV-1a 64 of its RGBA bytes, then a digest-of-digests.
//!
//! **What it is built from:** [`gate_world`](crate::gate_world::gate_world), with the flow, crust-age and
//! resistance rasters attached so every view is available (a view the source cannot serve returns `None`, and
//! this test treats that as a failure, never as a skip), and the vibrant look's own zoom-detail law.
//!
//! **Must never:** skip a view or a level silently, assert a digest (the record is the gate's: G0-k keeps it),
//! or run under a parallel suite. Run alone, release:
//! `cargo test --release -p cartalith-godot --lib info_tile_digest -- --ignored --nocapture --test-threads 1`.

use crate::gate_world::{GATE_GH, GATE_GW, GATE_KM, fnv, gate_world, non_uniform};
use crate::info_tile::{InfoSource, TILED_VIEWS, synthesize_info_tile};
use crate::lod_bridge;
use crate::render::{self, QualityTier, TerrainAppearance};

/// The three zoom factors of the gate: x1, x4 and x16 on the desktop fit (`REFACTOR_PLAN.md` G0-h).
const ZOOMS: [f64; 3] = [1.0, 4.0, 16.0];

/// Protects: GT-info, the record the info tiles are compared to. Prints one `INFO` line per tile and a
/// digest-of-digests; asserts only that the three zoom levels are distinct real levels, that every view
/// returns a tile of the size its level gives, and that the tile is not one flat colour.
#[test]
#[ignore = "GT-info record: prints digests for comparison; run alone, release, see the module doc"]
fn info_tile_digest() {
    let w = gate_world();
    let ws = &w.ws;
    let (gw, gh) = (GATE_GW, GATE_GH);
    let a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(render::LOOK_VIBRANT);
    let src = InfoSource {
        gw,
        gh,
        sea: ws.sea_level,
        sea_floor: w.ws.sea_floor_settled,
        seed: w.p.tect.seed as i32,
        peak_m: w.p.peak_m,
        map_width_km: GATE_KM,
        field: &ws.field,
        temperature: &ws.temperature,
        rainfall: &ws.rainfall,
        flow: Some(&ws.flow_discharge),
        age: Some(&ws.age_field),
        resistance: Some(&ws.resistance_field),
        flow_log_max: crate::sample_bridge::flow_log_max(&ws.flow_discharge),
        zoom_detail_km: a.zoom_detail_km,
        zoom_detail_hold: a.zoom_detail_hold,
    };
    // The block's centre: the highest land cell clear of the edge (a labelled judgement, as `lod_tile_bench`'s).
    let f = &ws.field;
    let margin = 20usize;
    let c = (0..gw * gh)
        .filter(|&i| (i % gw) > margin && (i % gw) + margin < gw && (i / gw) > margin && (i / gw) + margin < gh)
        .max_by(|&x, &y| f[x].total_cmp(&f[y]))
        .expect("a cell");
    let (cx, cy) = ((c % gw) as f64 / gw as f64, (c / gw) as f64 / gh as f64);
    let fit = 1600.0 / gw as f64;
    let map_max = lod_bridge::max_level_for_map(Some(GATE_KM / gw as f64));

    let mut lines = String::new();
    let mut levels = Vec::new();
    for &k in &ZOOMS {
        let z = lod_bridge::level_for_zoom_to(fit * k, gw, map_max);
        let n = lod_bridge::tiles_per_axis(z) as i32;
        assert!(z >= 0 && n >= 1, "x{k}: no tile level (z {z}, {n} tiles a side): the gate has nothing to digest at this zoom");
        levels.push(z);
        let (c0, r0) = (((cx * n as f64) as i32 - 1).clamp(0, (n - 2).max(0)), ((cy * n as f64) as i32 - 1).clamp(0, (n - 2).max(0)));
        let (want_w, want_h) = lod_bridge::tile_size_px(gw, gh, z);
        for view in TILED_VIEWS {
            for col in c0..(c0 + 2).min(n) {
                for row in r0..(r0 + 2).min(n) {
                    let (rgba, tw, th) = synthesize_info_tile(&src, view, z, col, row).unwrap_or_else(|| panic!("{} x{k} z{z} c{col} r{row}: the tile is not available", view.id()));
                    assert_eq!((tw, th), (want_w, want_h), "{} x{k}: the tile's size is not its level's", view.id());
                    assert_eq!(rgba.len(), tw * th * 4);
                    assert!(non_uniform(&rgba), "{} x{k} z{z} c{col} r{row}: one flat colour, so its digest would hold for any world", view.id());
                    let line = format!("INFO {:<10} x{k:<2} z{z} c{col} r{row} {tw}x{th} {:016x}", view.id(), fnv(&rgba));
                    println!("{line}");
                    lines.push_str(&line);
                    lines.push('\n');
                }
            }
        }
    }
    assert!(levels[0] < levels[1] && levels[1] < levels[2], "the three zooms must be three different levels, got {levels:?}");
    println!("INFO digest-of-digests {:016x} over {} tiles (levels {levels:?})", fnv(lines.as_bytes()), lines.lines().count());
}
