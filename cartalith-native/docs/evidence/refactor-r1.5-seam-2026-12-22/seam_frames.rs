//! The seam ruler (R1.5 RX-07, RX-08, FU-01): generates whole-planet worlds and writes, for a before/after comparison by
//! `seam_compare.py`, the civilisation layer as text, the claim grids as raw `i32`, and the debug layers as PNG.
//!
//! Not part of the crate: the layering ratchet counts test lines in `cartalith-godot/src`. To run it, copy it to
//! `crates/cartalith-godot/src/seam_frames.rs`, add `#[cfg(test)] mod seam_frames;` to `lib.rs`, and
//! `SEAM_OUT=<dir> SEAM_SEEDS=12345,810621 cargo test --release -p cartalith-godot --lib seam_frames -- --ignored --nocapture`.
//! It calls only functions whose signatures the three fixes leave alone, so the same file builds before and after.
//! The world recipe is `lod_tile_bench`'s `world40k` (40 075 km, 2048 x 1024, wrapped, 36 plates, CPU).

use crate::{coarse_ocean_wind_fields, compute_civilisation, sample_bridge};
use std::fmt::Write as _;

/// The layers drawn from a field one of the fixes touches, and `cterrain` as the ground under the roads.
const LAYERS: &[&str] = &["cterrain", "tides", "water", "travel_cost", "fjord", "rsrc", "carry", "settle", "control", "contested", "wind", "ocean"];

/// Writes one 8-bit RGBA image.
fn png(path: &str, w: usize, h: usize, rgba: &[u8]) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w as u32, h as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(rgba).unwrap();
}

/// FNV-1a 64 over the exact bits, to show that the terrain itself is the same in both runs.
fn dig(v: &[f32]) -> u64 {
    v.iter().flat_map(|x| x.to_bits().to_le_bytes()).fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// The ruler itself. Asserts only that each world has settlements; the comparison is the script's.
#[test]
#[ignore = "R1.5 seam ruler: writes files for a before/after comparison"]
fn seam_frames() {
    let out = std::env::var("SEAM_OUT").expect("SEAM_OUT");
    for seed in std::env::var("SEAM_SEEDS").unwrap_or("12345,810621".into()).split(',') {
        let mut p = crate::params::defaults();
        (p.gw, p.gh, p.map_width_km, p.world, p.use_gpu) = (2048, 1024, 40_075.0, true, false);
        p.tect.seed = seed.parse().unwrap();
        p.tect.plates = 36;
        cartalith_engine::resolve_peak(&mut p);
        let (gw, gh) = (p.gw, p.gh);
        let ws = cartalith_engine::generate_terrain(&p);
        println!("SEAM {seed} field={:016x} temp={:016x} rain={:016x} flow={:016x}", dig(&ws.field), dig(&ws.temperature), dig(&ws.rainfall), dig(&ws.flow_discharge));
        let (o, w) = coarse_ocean_wind_fields(&ws.field, gw, gh, true, ws.sea_level, &p);
        let civ = compute_civilisation(&ws, gw, gh, true, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
        assert!(!civ.settlements.is_empty());
        let mut t = String::new();
        for s in &civ.settlements {
            let q = &s.placement;
            writeln!(t, "S|{}|{}|{}|{:?}|{}|{}|{}|{}", s.tid, q.x, q.y, q.kind, s.pop, q.faction, q.coastal, s.name).unwrap();
        }
        let line = |pts: &[(f64, f64)]| pts.iter().map(|q| format!("{:.3},{:.3}", q.0, q.1)).collect::<Vec<_>>().join(" ");
        for y in &civ.ways {
            writeln!(t, "W|{:?}|{}|{}|{:.3}|{}", y.way_type, y.a_idx, y.b_idx, y.km, line(&y.pts)).unwrap();
        }
        for y in &civ.sea_routes {
            writeln!(t, "L|{}|{:.3}|{}", y.name, y.km, line(&y.pts)).unwrap();
        }
        std::fs::write(format!("{out}/{seed}_civ.txt"), t).unwrap();
        for (n, g) in [("territory", &civ.territory), ("provinces", &civ.provinces)] {
            std::fs::write(format!("{out}/{seed}_{n}.i32"), g.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
        let base = cartalith_engine::sea_level_base_temps(&p);
        let f = sample_bridge::FieldRefs {
            gw, gh, world: true, sea_level: ws.sea_level, peak_m: p.peak_m, map_width_km: p.map_width_km,
            field: &ws.field, temperature: &ws.temperature, rainfall: &ws.rainfall, flow_discharge: &ws.flow_discharge,
            stream_order: ws.stream_order.as_deref(), channel_recv: ws.channels.as_ref().map(|c| c.recv.as_slice()),
            plate_id: &ws.plate_id, boundary_mask: &ws.boundary_mask, boundary_type: &ws.boundary_type, stress_field: &ws.stress_field,
            age_field: &ws.age_field, crust_field: &ws.crust_field, resistance_field: &ws.resistance_field,
            volcanic_field: &ws.volcanic_field, shear_field: &ws.shear_field, water_bodies: Some(&civ.water_bodies),
            territory: Some(&civ.territory), settlements: Some(&civ.settlements),
            faction_colors: (0..civ.faction_roster.0.len() as i32).map(|i| civ.faction_rgb(i)).collect(),
            lat_n: p.climate.lat_n, lat_s: p.climate.lat_s, equator_temp: base.0, pole_temp: base.1,
            tilt_deg: p.planet.axial_tilt_deg, rotation_hours: p.planet.rotation_hours, lapse_rate: p.climate.lapse_rate,
            wind_manual: p.climate.wind_manual, wind_dir_deg: p.climate.wind_dir_deg, press_k: p.climate.press_k,
            current_k: p.climate.current_k, climate: &p.climate, g: p.planet.g, seed: p.tect.seed,
            geology: ws.geology.column().ok_or("no rock column"),
        };
        for id in LAYERS {
            match sample_bridge::debug_raster(&f, id) {
                Some(px) => png(&format!("{out}/{seed}_{id}.png"), gw, gh, &px),
                None => println!("SEAM {seed} {id}: no raster"),
            }
        }
    }
}
