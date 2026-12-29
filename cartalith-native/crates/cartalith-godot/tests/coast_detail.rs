//! **Coast detail in a planet window** (owner, 2026-12-13: *"Make sure image quality isn't any worse"*; BR-1's
//! coasts, `cartalith_terrain::planet_window`): an **ignored measurement**, the input of
//! `cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`.
//!
//! Worlds: the Earth-like World Structure archetype (`mrb_belts.rs`' `world_params`, the New World dialog's
//! "Earth-like") on five seeds, at an 800 km and a 3 200 km region (2048 x 1311), and the 40 075 km planet world
//! (2048 x 1024, wrapped) when `COAST_WORLDS` names `world40k`, and a 200 km region (512 x 328) under `region200`. Arms (`COAST_ARMS`, `;`-separated): `b1` (BR-1's
//! switch off: plates laid out in the map's own rectangle, the world before BR-1) and `w1` (the switch on).
//!
//! Per world and arm it prints the land share and an FNV-1a digest of the finished height field (identity checks:
//! the planet world and the off arm must not move), and with `COAST_FIELDS=<dir>` writes the height as little-endian
//! `f32` plus a JSON sidecar (grid, km, sea level, metres per unit) as `<world>_s<seed>_<arm>.{height.f32,json}`;
//! the coast metrics are measured from those dumps by the evidence folder's `tools/coast_metrics.py`, the same code
//! that measures the real DEM windows, so the port and the Earth are read by one ruler.
//!
//! `COAST_SUB=1` also dumps the New World preview's land field at the same grid (`preview_field`) as
//! `<world>_s<seed>_<arm>sub`, so the preview's coast is measured too.
//!
//! Run: `COAST_FIELDS=<dir> cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture`.
//! The measurement must never assert a number. The file's one check is `a_window_coast_is_rough_at_every_scale`, the
//! BR-1 coast fix's complexity bar, which runs in the ordinary suite.

use cartalith_engine::params;

use cartalith_engine::{WorldParams, WorldStructureParams};

/// `mrb_belts.rs`' five seeds (its doc says why each).
const SEEDS: [i32; 5] = [12345, 31337, 4242, 810621, 71077345];

/// `mrb_belts.rs`' `world_params`, restated: the app's `params::defaults()`, the Earth-like archetype, CPU only, the
/// peak resolved. `b1` holds `tect.planet_window` off (the world before BR-1), `w1` on; both hold `tect.belt_zones`
/// off (the worlds they were measured as), and `k1` is `w1` with it on (BR-2, Rulings KC D2 and KE); `f1` is `k1` with
/// `tect.belt_folds` on (BR-3 and LB-3), which every other arm holds off; `c0` is `f1` with `tect.belt_causal` on (the
/// causal belt pipeline, Rulings KK and KM; CB-8's rock-free arm), which every other arm holds off; `c9` is `c0` with
/// the thrust sheets and rock types on (`tect.belt_sheets`, `tect.belt_rock`): the world CB-9 ships. Since CB-9
/// (2026-12-21) `params::defaults` has all three on, so every arm sets all three, and `b1`/`w1`/`k1`/`f1` stay the
/// belts-off worlds bit for bit (the 18 switch-off digests of `cb9-switch-2026-12-21/harness/`).
///
/// Those six arms also hold off five later switches, so their record cannot see them. `app` is `c9` with all five on
/// (`relief_reads_rock`, `volc.young_after_ice`, `volc.height_limit`, `volc.lava_course`, `sea_floor_earth`), as the
/// app ships them, each set here and never left to `params::defaults`: GT-coast's only sight of them.
fn world_params(seed: i32, km: f64, gw: usize, gh: usize, wrap: bool, arm: &str) -> WorldParams {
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
    match arm {
        "b1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, false, false),
        "w1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, false),
        "k1" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, true),
        "f1" | "c0" | "c9" | "app" => (p.tect.boundary_crossing_number, p.tect.planet_window, p.tect.belt_zones) = (true, true, true),
        other => panic!("unknown arm {other:?}"),
    }
    let app = arm == "app";
    // BR-3 and LB-3's fold field: only `f1` (`k1` with `tect.belt_folds` on), `c0`, `c9` and `app` draw it.
    p.tect.belt_folds = app || matches!(arm, "f1" | "c0" | "c9");
    // The causal belt pipeline: only `c0`, `c9` and `app`; its sheets and rock only `c9` and `app` (CB-9's pin: all three
    // set per arm, never left to `params::defaults`).
    p.tect.belt_causal = app || matches!(arm, "c0" | "c9");
    (p.tect.belt_sheets, p.tect.belt_rock) = (app || arm == "c9", app || arm == "c9");
    // C-4 (`relief_reads_rock`, on in `params::defaults` since 2026-12-26) on in `app` alone: `c9` stays the world CB-9 shipped, and its recorded digests stand.
    p.relief_reads_rock = app;
    // And C-7 (`volc.young_after_ice`, on there since 2026-12-27), for the same reason.
    p.volc.young_after_ice = app;
    // And the volcanoes' height, the lava's course and the depth of the sea (R1.5 C-11 and C-13, on there since 2026-12-27), for the same reason.
    (p.volc.height_limit, p.volc.lava_course, p.sea_floor_earth) = (app, app, app);
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// FNV-1a over the field's bytes: equal digests are the identity check the planet world and the off arm need.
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

/// Protects: the BR-1 coast fix (`cartalith_terrain::planet_window::window_crust`'s coast relief): an 800 km World
/// Structure region, the app's parameters on a 1 024-cell grid (half the app's, so the suite stays quick), has a coast
/// whose box-counting dimension is at least 1.08 on seeds 12345 and 4242 (measured 1.100 and 1.120). The bar is above
/// every dimension this grid reads before BR-1 (0.990-1.067 on the evidence's five seeds) and with BR-1 alone
/// (1.016-1.072), and inside the 1.01-1.27 the same ruler reads on eight real coasts (the coast-detail evidence,
/// `docs/evidence/br1-coast-detail-2026-12-13/`). MUTATION: `COAST_DETAIL_K` 0.0 (no coast relief; 1.056 and 1.055)
/// turns this red, as does BR-1's coast (no relief and no warp; 1.040 and 1.036). The warp alone is
/// `planet_window`'s `the_crust_outline_bends_with_the_margins`.
#[test]
fn a_window_coast_is_rough_at_every_scale() {
    for seed in [12345, 4242] {
        let p = world_params(seed, 800.0, 1024, 656, false, "w1");
        let ws = cartalith_engine::generate_terrain(&p);
        let land: Vec<bool> = ws.field.iter().map(|&h| h as f64 > ws.sea_level).collect();
        let d = coast_dimension(&land, p.gw, p.gh);
        println!("seed {seed}: coast dimension {d:.3}");
        assert!(d >= 1.08, "seed {seed}: the coast's box-counting dimension is {d:.3}, under 1.08");
    }
}

/// Protects: nothing, by design; it is the measurement the module doc describes and must never assert a number.
/// For each world named in `COAST_WORLDS` (default `region800,region3200`), each seed in `COAST_SEEDS` (default
/// [`SEEDS`]) and each arm in `COAST_ARMS` (default `b1;w1`) it generates the terrain and prints the land share, the
/// height digest and the generation time; with `COAST_FIELDS` it writes the dumps the evidence folder's
/// `coast_metrics.py` reads.
#[test]
#[ignore = "a measurement (coast detail in a planet window), not a check; run with --ignored"]
fn measure_coast_detail() {
    // `region200` is GT-coast's lava world (arm `app` alone): a bench is built only on a fine grid, and no flow of the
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
    let arms: Vec<String> = std::env::var("COAST_ARMS").unwrap_or_else(|_| "b1;w1".into()).split(';').map(str::to_string).collect();
    let dir = std::env::var("COAST_FIELDS").ok().map(std::path::PathBuf::from);
    for &(tag, km, gw, gh, wrap) in &worlds {
        if !only.split(',').any(|w| w == tag) {
            continue;
        }
        for &seed in &seeds {
            for arm in &arms {
                let p = world_params(seed, km, gw, gh, wrap, arm);
                let t = std::time::Instant::now();
                let ws = cartalith_engine::generate_terrain(&p);
                let ms = t.elapsed().as_secs_f64() * 1e3;
                let sea = ws.sea_level;
                let land = ws.field.iter().filter(|&&v| v as f64 > sea).count() as f64 / ws.field.len() as f64;
                println!("COAST {tag} s{seed} {arm}: land {land:.4}, height digest {:#018x} | generate {ms:.0} ms", digest(&ws.field));
                if let Some(d) = &dir {
                    let stem = format!("{tag}_s{seed}_{arm}");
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
}
