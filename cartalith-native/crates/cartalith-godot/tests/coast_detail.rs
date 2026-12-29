//! **Coast detail in a planet window** (owner, 2026-12-13: *"Make sure image quality isn't any worse"*; BR-1's
//! coasts, `cartalith_terrain::planet_window`): an **ignored measurement**, the input of
//! `cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`.
//!
//! Worlds: the Earth-like World Structure archetype (`mrb_belts.rs`' `world_params`, the New World dialog's
//! "Earth-like") on five seeds, at an 800 km and a 3 200 km region (2048 x 1311), and the 40 075 km planet world
//! (2048 x 1024, wrapped) when `COAST_WORLDS` names `world40k`, and a 200 km region (512 x 328) under `region200`.
//! Every world is at the app's own settings; the arms with older switches off went with them (RR-5a, 2026-12-29).
//!
//! Per world it prints the land share and an FNV-1a digest of the finished height field (GT-coast compares them), and with `COAST_FIELDS=<dir>` writes the height as little-endian
//! `f32` plus a JSON sidecar (grid, km, sea level, metres per unit) as `<world>_s<seed>_app.{height.f32,json}`;
//! the coast metrics are measured from those dumps by the evidence folder's `tools/coast_metrics.py`, the same code
//! that measures the real DEM windows, so the port and the Earth are read by one ruler.
//!
//! `COAST_SUB=1` also dumps the New World preview's land field at the same grid (`preview_field`) as
//! `<world>_s<seed>_appsub`, so the preview's coast is measured too.
//!
//! Run: `COAST_FIELDS=<dir> cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture`.
//! The measurement must never assert a number. The file's one check is `a_window_coast_is_rough_at_every_scale`, the
//! BR-1 coast fix's complexity bar, which runs in the ordinary suite.

use cartalith_engine::params;

use cartalith_engine::{WorldParams, WorldStructureParams};

/// `mrb_belts.rs`' five seeds (its doc says why each).
const SEEDS: [i32; 5] = [12345, 31337, 4242, 810621, 71077345];

/// `mrb_belts.rs`' `world_params`, restated: the app's `params::defaults()`, the Earth-like archetype, CPU only, the
/// peak resolved.
fn world_params(seed: i32, km: f64, gw: usize, gh: usize, wrap: bool) -> WorldParams {
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = seed;
    p.map_width_km = km;
    p.world = wrap;
    p.use_gpu = false;
    p.world_structure =
        WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// FNV-1a over the field's bytes: equal digests are the identity check GT-coast needs.
fn digest(f: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in f.iter().flat_map(|x| x.to_le_bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The box-counting dimension of a land mask's coast (`tools/coast_metrics.py`'s `D`, restated): coast cells are land
/// cells with a sea cell among their four neighbours inside the map; `N(s)` counts the `s`-cell boxes holding one, for
/// `s` = 2 to 64 cells; the dimension is minus the least-squares slope of `ln N` on `ln s`.
fn coast_dimension(land: &[bool], gw: usize, gh: usize) -> f64 {
    let coast: Vec<(usize, usize)> = (0..gw * gh)
        .filter(|&i| {
            let (x, y) = (i % gw, i / gw);
            land[i]
                && ((x > 0 && !land[i - 1]) || (x + 1 < gw && !land[i + 1]) || (y > 0 && !land[i - gw]) || (y + 1 < gh && !land[i + gw]))
        })
        .map(|i| (i % gw, i / gw))
        .collect();
    let pts: Vec<(f64, f64)> = [2usize, 4, 8, 16, 32, 64]
        .iter()
        .map(|&s| {
            let boxes: std::collections::HashSet<(usize, usize)> = coast.iter().map(|&(x, y)| (x / s, y / s)).collect();
            ((s as f64).ln(), (boxes.len().max(1) as f64).ln())
        })
        .collect();
    let n = pts.len() as f64;
    let (mx, my) = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
    let num: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let den: f64 = pts.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
    -num / den
}

/// Protects: the BR-1 coast fix (`cartalith_terrain::planet_window::window_crust`'s coast relief) through a whole world: an
/// 800 km World Structure region at the app's settings on a 1 024-cell grid (half the app's, so the suite stays quick) has a
/// coast whose box-counting dimension is at least 1.08 on seeds 4242 and 810621 (measured 1.095 and 1.154; without the relief
/// 0.976 and 1.002). MUTATION: `COAST_DETAIL_K` 0.0 turns this red.
///
/// The bar is BR-1's; the seeds are not. It was set on the world before the belts (seeds 12345 and 4242, 1.100 and 1.120), which
/// went with its switches (RR-5a, 2026-12-29). At the app's settings the other three seeds read under it with the relief on: 12345 1.058
/// (1.027 without), 31337 1.075 (1.052), 71077345 1.014 (1.018), so this says nothing about them.
#[test]
fn a_window_coast_is_rough_at_every_scale() {
    for seed in [4242, 810621] {
        let p = world_params(seed, 800.0, 1024, 656, false);
        let ws = cartalith_engine::generate_terrain(&p);
        let land: Vec<bool> = ws.field.iter().map(|&h| h as f64 > ws.sea_level).collect();
        let d = coast_dimension(&land, p.gw, p.gh);
        println!("seed {seed}: coast dimension {d:.3}");
        assert!(d >= 1.08, "seed {seed}: the coast's box-counting dimension is {d:.3}, under 1.08");
    }
}

/// Protects: nothing, by design; it is the measurement the module doc describes and must never assert a number.
/// For each world named in `COAST_WORLDS` (default `region800,region3200`), each seed in `COAST_SEEDS` (default
/// [`SEEDS`]) it generates the terrain and prints the land share, the
/// height digest and the generation time; with `COAST_FIELDS` it writes the dumps the evidence folder's
/// `coast_metrics.py` reads.
#[test]
#[ignore = "a measurement (coast detail in a planet window), not a check; run with --ignored"]
fn measure_coast_detail() {
    // `region200` is GT-coast's lava world: a bench is built only on a fine grid, and no flow of the
    // other three moves one by `volc.lava_course`.
    let worlds: [(&str, f64, usize, usize, bool); 4] = [
        ("region800", 800.0, 2048, 1311, false),
        ("region3200", 3200.0, 2048, 1311, false),
        ("world40k", 40_075.0, 2048, 1024, true),
        ("region200", 200.0, 512, 328, false),
    ];
    let only = std::env::var("COAST_WORLDS").unwrap_or_else(|_| "region800,region3200".into());
    let seeds: Vec<i32> =
        std::env::var("COAST_SEEDS").map(|s| s.split(',').map(|x| x.parse().expect("seed")).collect()).unwrap_or_else(|_| SEEDS.to_vec());
    let dir = std::env::var("COAST_FIELDS").ok().map(std::path::PathBuf::from);
    for &(tag, km, gw, gh, wrap) in &worlds {
        if !only.split(',').any(|w| w == tag) {
            continue;
        }
        for &seed in &seeds {
            let p = world_params(seed, km, gw, gh, wrap);
            let t = std::time::Instant::now();
            let ws = cartalith_engine::generate_terrain(&p);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            let sea = ws.sea_level;
            let land = ws.field.iter().filter(|&&v| v as f64 > sea).count() as f64 / ws.field.len() as f64;
            println!("COAST {tag} s{seed} app: land {land:.4}, height digest {:#018x} | generate {ms:.0} ms", digest(&ws.field));
            if let Some(d) = &dir {
                let stem = format!("{tag}_s{seed}_app");
                let bytes: Vec<u8> = ws.field.iter().flat_map(|x| x.to_le_bytes()).collect();
                std::fs::write(d.join(format!("{stem}.height.f32")), bytes).expect("dump height");
                let mpu = p.peak_m / (1.0 - sea);
                let json = format!("{{\"gw\":{gw},\"gh\":{gh},\"km\":{km},\"wrap\":{wrap},\"sea\":{sea},\"mpu\":{mpu}}}");
                std::fs::write(d.join(format!("{stem}.json")), json).expect("dump json");
                // `COAST_SUB=1`: the tectonic substrate's own field and sea level (the New World preview's
                // `preview_field` at the full grid), before erosion and every later stage, as `<stem>sub`.
                if std::env::var("COAST_SUB").is_ok() {
                    let (sf, ss) = cartalith_engine::preview::preview_field(&p, gw).expect("substrate");
                    let bytes: Vec<u8> = sf.iter().flat_map(|x| x.to_le_bytes()).collect();
                    std::fs::write(d.join(format!("{stem}sub.height.f32")), bytes).expect("dump substrate");
                    let json = format!("{{\"gw\":{gw},\"gh\":{gh},\"km\":{km},\"wrap\":{wrap},\"sea\":{ss},\"mpu\":{mpu}}}");
                    std::fs::write(d.join(format!("{stem}sub.json")), json).expect("dump substrate json");
                }
            }
        }
    }
}
