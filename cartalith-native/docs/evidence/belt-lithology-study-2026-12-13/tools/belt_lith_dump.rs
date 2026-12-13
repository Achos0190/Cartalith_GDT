//! The belt lithology study (owner 2026-12-13, on the mountain-belt work; `MOUNTAIN_BELT_REALISM_STUDY.md` section
//! 10): an **ignored measurement harness** that dumps, for the app's own Earth-like World Structure worlds, the rock
//! column next to the plates, the margins and the finished height, so `belt_lith.py` can ask how varied the rock is
//! per plate and along a margin, and whether rock reaches the belt's shape.
//!
//! **It is kept here, not in the workspace**, so it compiles against nothing it could break (the mountain-belt lane
//! edits the tectonics while this study runs). To run it, copy it into `crates/cartalith-godot/tests/` of a build of
//! the commit named in the evidence README, then, in `cartalith-native`:
//! `BLD_OUT=<dir> cargo test --release -p cartalith-godot --test belt_lith_dump -- --ignored --nocapture`.
//! `BLD_SEEDS` (comma list), `BLD_ARMS` (`;` list) and `BLD_WORLDS` (`region800`, `world40k`) narrow it.
//!
//! Worlds: as `mrb_belts.rs` builds them (the app's `params::defaults()`, the `earth` archetype applied through
//! `apply_world_structure_derivation`, CPU, the peak resolved, `tect.boundary_crossing_number` on as the app ships),
//! at an 800 km region (2048 x 1311) and a 40 075 km world (2048 x 1024, wrapped). Arms:
//! - `app`: exactly that;
//! - `geo0`: `geology_model` off, so no column is built and karst and the rock-dependent carve (which act whenever a
//!   column exists) do not run: the world as it would be with no rock at all;
//! - `proc`: `geology_processes` on (rock-aware stream power, rebound, threshold hillslope, the clock at 1): the most
//!   the built rock model can do to the relief today.
//!
//! Per world and arm it writes `<world>_s<seed>_<arm>.` plus: `height.f32` (finished field), `oro.f32` (the smoothed
//! orogeny field rebuilt from the world's own inputs exactly as `generate_terrain` builds it, as `mrb_belts.rs` does),
//! `resist.f32` (`resistance_field`), `crust.f32`, `rock.u8` (the rock exposed at the finished surface, §2.5's rule,
//! 255 where the world has no column), `top.u8`, `sub.u8` (the column's two units; `sub` 255 is a single layer),
//! `plate.u16`, `btype.u8` (the boundary type raster), and a JSON sidecar in the mountain-belt study's format (grid,
//! km, sea, metres per unit, the collision margins' points) plus `blur_r` and the plate count, so that study's
//! `measure.py` reads these dumps unchanged.
//!
//! Must never assert a number: it is a measurement, not a test.

#[path = "../src/params.rs"]
#[allow(dead_code)]
mod params;

use cartalith_engine::{WorldParams, WorldStructureParams};
use cartalith_terrain::{btype, build_orogeny_field, smooth_orogeny, tag_boundary_types, trace_boundaries, OrogenyParams};

/// The mountain-belt study's five seeds (`mrb_belts.rs` `SEEDS`, where each is sourced).
const SEEDS: [i32; 5] = [12345, 31337, 4242, 810621, 71077345];

/// `mrb_belts.rs`'s `world_params` for its `b1` arm (the app's own world), then this study's arm on top.
fn world_params(seed: i32, km: f64, gw: usize, gh: usize, wrap: bool, arm: &str) -> WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = seed;
    p.map_width_km = km;
    p.world = wrap;
    p.use_gpu = false;
    // `ARCHETYPES`' `earth` row (cartalith-godot/src/lib.rs), as `mrb_belts.rs` sets it.
    p.world_structure =
        WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    p.tect.boundary_crossing_number = true;
    match arm {
        "app" => {}
        "geo0" => p.geology_model = false,
        "proc" => p.geology_processes = true,
        other => panic!("unknown arm {other:?}"),
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// Writes the dumps for every world, seed and arm asked for; prints one line per world so a run can be followed.
#[test]
#[ignore = "measurement harness for the belt lithology study; writes raw rasters"]
fn dump_belt_lithology() {
    let out = std::path::PathBuf::from(std::env::var("BLD_OUT").expect("BLD_OUT names the dump folder"));
    std::fs::create_dir_all(&out).expect("BLD_OUT");
    let seeds: Vec<i32> = std::env::var("BLD_SEEDS").map(|s| s.split(',').map(|x| x.parse().expect("seed")).collect()).unwrap_or_else(|_| SEEDS.to_vec());
    let arms: Vec<String> = std::env::var("BLD_ARMS").unwrap_or_else(|_| "app".into()).split(';').map(str::to_string).collect();
    let only = std::env::var("BLD_WORLDS").ok();
    let worlds: Vec<(&str, f64, usize, usize, bool)> = vec![("region800", 800.0, 2048, 1311, false), ("world40k", 40_075.0, 2048, 1024, true)];
    let f32s = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    for &(tag, km, gw, gh, wrap) in &worlds {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|w| w == tag)) {
            continue;
        }
        for &seed in &seeds {
            for arm in &arms {
                let p = world_params(seed, km, gw, gh, wrap, arm);
                let t0 = std::time::Instant::now();
                let ws = cartalith_engine::generate_terrain(&p);
                let gen_s = t0.elapsed().as_secs_f64();
                let stem = format!("{tag}_s{seed}_{arm}");
                let w = |ext: &str, b: &[u8]| std::fs::write(out.join(format!("{stem}.{ext}")), b).expect("dump");
                w("height.f32", &f32s(&ws.field));
                w("resist.f32", &f32s(&ws.resistance_field));
                w("crust.f32", &f32s(&ws.crust_field));
                w("plate.u16", &ws.plate_id.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>());
                w("btype.u8", &ws.boundary_type);
                // The column: 255 marks "no column" in `rock`/`top` (the world has none, arm `geo0`), never a rock.
                let r_expose = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, ws.sea_level, p.peak_m) as f32;
                let (rock, top, sub) = match ws.geology.column() {
                    Some(c) => (
                        (0..gw * gh).map(|i| c.exposed(i, ws.field[i], r_expose).map_or(255, |r| r as u8)).collect::<Vec<u8>>(),
                        c.rock_top.clone(),
                        c.rock_sub.clone(),
                    ),
                    None => (vec![255; gw * gh], vec![255; gw * gh], vec![255; gw * gh]),
                };
                w("rock.u8", &rock);
                w("top.u8", &top);
                w("sub.u8", &sub);
                // The orogeny field, rebuilt as `mrb_belts.rs` rebuilds it (the tracer and the stamp `generate_terrain`
                // runs, on the world's own mask, stress, crust and shear).
                let mut graph = trace_boundaries(&ws.boundary_mask, gw, gh, p.tect.boundary_crossing_number);
                tag_boundary_types(&mut graph, &ws.boundary_type, gw);
                let (fold_k, trench_k, fault_block_k) = cartalith_engine::world_structure_orogeny_ks(&p.world_structure);
                let op = OrogenyParams { blur_r: p.tect.blur_r, seed: p.tect.seed, shear: Some(&ws.shear_field), fold_k, trench_k, fault_block_k };
                let raw = build_orogeny_field(&graph.polylines, &ws.stress_field, &ws.crust_field, gw, gh, &op);
                w("oro.f32", &f32s(&smooth_orogeny(&raw, gw, gh, p.tect.blur_r, wrap)));
                let margins: Vec<String> = graph
                    .polylines
                    .iter()
                    .filter(|pl| pl.kind == btype::COLLISION)
                    .map(|pl| format!("[{}]", pl.pts.iter().map(|&(x, y)| format!("[{x},{y}]")).collect::<Vec<_>>().join(",")))
                    .collect();
                let mpu = p.peak_m / (1.0 - ws.sea_level);
                let json = format!(
                    "{{\"gw\":{gw},\"gh\":{gh},\"km\":{km},\"wrap\":{wrap},\"sea\":{},\"mpu\":{mpu},\"blur_r\":{},\"plates\":{},\"collision\":[{}]}}",
                    ws.sea_level,
                    p.tect.blur_r,
                    p.tect.plates,
                    margins.join(",")
                );
                w("json", json.as_bytes());
                println!("BLD {stem}: generated in {gen_s:.1} s, {} collision margins, column {}", margins.len(), ws.geology.column().is_some());
            }
        }
    }
}
