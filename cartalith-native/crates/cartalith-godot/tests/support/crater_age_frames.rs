//! **C-6b's measurements and frames** (`crater.own_age`; `REFACTOR_PLAN.md`), a child of `volcano_appearance.rs` for its frame
//! compositor (tiles, morph and base map as the shell draws them), so there is one copy of it. Both harnesses are ignored and
//! gate nothing; their output is `docs/evidence/refactor-r1.5-c6b-2026-12-22/`.

use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::crater_age::{fresh_depth_m, kept, WearRule};
use cartalith_terrain::PlacedCrater;
use std::io::Write;

/// A C-6b world: tag, seed, archetype (`None` is Classic), map width km, planet (2048 x 1024) or region (2048 x 1311).
type C6World = (&'static str, i32, Option<[f64; 5]>, f64, bool);

/// `lib.rs`'s Earth-like archetype row, quoted (private to the cdylib).
const EARTH: Option<[f64; 5]> = Some([0.30, 0.50, 0.60, 0.60, 0.20]);

/// The variants the owner compares (Ruling LC item 29), after the approved numbers. Each is the same rule; the README says where
/// every number stands in its range.
const RULES: [(&str, WearRule); 4] = [
    ("approved", WearRule::APPROVED),
    // Every lever at its visible end.
    ("A", WearRule { settled_share: 0.59, quiet_m_per_myr: 1.0, belt_m_per_myr: 180.0, belt_bite: 2.0, rim_fade_per_myr: 0.13 }),
    // Rims wear only with their ground; bowls as approved.
    ("B", WearRule { rim_fade_per_myr: 0.0, ..WearRule::APPROVED }),
    // A's quiet ground, B's rims; bowls settle and belts wear as approved.
    ("C", WearRule { quiet_m_per_myr: 1.0, rim_fade_per_myr: 0.0, ..WearRule::APPROVED }),
];

/// The first six are the calibration sheet's (its section 6); the rest bring the lake counts to the 20 worlds
/// `REFACTOR_PLAN.md` section 5 item 4 asks for: Earth-like and Classic, 800 km to a planet.
const C6_WORLDS: [C6World; 20] = [
    ("4242_earth_800", 4242, EARTH, 800.0, false),
    ("246371_earth_800", 246371, EARTH, 800.0, false),
    ("314159_earth_800", 314159, EARTH, 800.0, false),
    ("483920_classic_800", 483920, None, 800.0, false),
    ("12345_earth_3200", 12345, EARTH, 3200.0, false),
    ("4242_earth_planet", 4242, EARTH, 40_075.0, true),
    ("71077345_earth_800", 71077345, EARTH, 800.0, false),
    ("31337_earth_800", 31337, EARTH, 800.0, false),
    ("51203_earth_800", 51203, EARTH, 800.0, false),
    ("12345_classic_800", 12345, None, 800.0, false),
    ("314159_classic_800", 314159, None, 800.0, false),
    ("24601_archipelago_800", 24601, Some(ARCHIPELAGO), 800.0, false),
    ("4242_earth_1600", 4242, EARTH, 1600.0, false),
    ("31337_earth_1600", 31337, EARTH, 1600.0, false),
    ("71077345_classic_1600", 71077345, None, 1600.0, false),
    ("483920_earth_3200", 483920, EARTH, 3200.0, false),
    ("246371_classic_3200", 246371, None, 3200.0, false),
    ("810621_earth_planet", 810621, EARTH, 40_075.0, true),
    ("71077345_earth_planet", 71077345, EARTH, 40_075.0, true),
    ("314159_classic_planet", 314159, None, 40_075.0, true),
];

/// The app's parameters for a world, its peak resolved, `gw` cells across, with the switch `on` or off.
fn c6_params(w: &C6World, gw: usize, on: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.world, p.map_width_km, p.sea_level, p.use_gpu) = (gw, if w.4 { gw / 2 } else { gw * 1311 / 2048 }, w.4, w.3, 0.42, false);
    p.tect.seed = w.1;
    if let Some(k) = w.2 {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    p.crater.own_age = on;
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// The worlds whose tag starts with one of `C6_WORLDS`' comma-separated prefixes, or all.
fn c6_picked() -> Vec<C6World> {
    let only = std::env::var("C6_WORLDS").ok();
    C6_WORLDS.into_iter().filter(|w| only.as_ref().is_none_or(|o| o.split(',').any(|x| w.0.starts_with(x)))).collect()
}

/// The craters `p` draws, by the engine's own placement (stage S9's arguments).
fn c6_craters(p: &WorldParams) -> Vec<PlacedCrater> {
    let (seed, d_min) = (p.tect.seed as u32, cartalith_terrain::crater_min_diameter_km(p.map_width_km, p.gw));
    let area = p.map_width_km * (p.map_width_km * p.gh as f64 / p.gw as f64);
    let n = cartalith_terrain::auto_crater_count(seed, p.crater.count, area, d_min, p.crater.surface_age_myr);
    cartalith_terrain::place_craters(p.gw, p.gh, seed, p.map_width_km, p.planet.g, n, p.crater.physical_model, d_min)
}

/// The app's drawn water classification of a world (2 is a lake).
fn c6_water(p: &WorldParams, ws: &WorldState) -> Vec<u8> {
    render::water_bodies_floored_keep(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None, ws.volcanoes.as_ref().map(|v| &v[..])).classification
}

/// Lakes as 4-connected bodies, round a planet: how many, and each cell's lake number (0 none).
fn c6_lakes(class: &[u8], gw: usize, gh: usize, world: bool) -> (usize, Vec<u32>) {
    let (mut id, mut n) = (vec![0u32; class.len()], 0u32);
    for s in 0..class.len() {
        if class[s] != 2 || id[s] != 0 {
            continue;
        }
        n += 1;
        id[s] = n;
        let mut stack = vec![s];
        while let Some(i) = stack.pop() {
            let (x, y) = (i % gw, i / gw);
            let left = if x > 0 { Some(i - 1) } else { world.then(|| i + gw - 1) };
            let right = if x + 1 < gw { Some(i + 1) } else { world.then(|| i + 1 - gw) };
            for j in [left, right, (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)].into_iter().flatten() {
                if class[j] == 2 && id[j] == 0 {
                    id[j] = n;
                    stack.push(j);
                }
            }
        }
    }
    (n as usize, id)
}

/// Per world of [`C6_WORLDS`], with the switch off and on: one `C6W` line (time, sea level, land share, coast cells that changed
/// side, height quantiles, lakes) and one `C6C` line per crater: centre, width, age, belt weight, height of the bare ground, how far
/// its middle lies under that ground (the same world made with no crater), what the rule leaves, the depth of a new one, whether a
/// lake stands in it, and whether a carved river runs through its middle. `C6_GW` sets the grid (2048), `C6_AGE` the "Crater age" slider, `C6_MYR` the surface age.
///
/// Asserts bar 6 (no crater moved, came or went, and the sea level did not either beyond the solve's own reading of the heights). Run:
/// `cargo test --release -p cartalith-godot --test volcano_appearance c6b_crater_census -- --ignored --nocapture`.
#[test]
#[ignore = "generates 60 worlds; run explicitly with --release"]
fn c6b_crater_census() {
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    for w in c6_picked() {
        let make = |on: bool, craters: bool| {
            let mut p = c6_params(&w, env("C6_GW").unwrap_or(2048.0) as usize, on);
            p.crater.age = env("C6_AGE").unwrap_or(p.crater.age);
            p.crater.surface_age_myr = env("C6_MYR").unwrap_or(p.crater.surface_age_myr);
            // `C6_RULE`: which of `RULES` the switch-on arm wears by.
            if let Ok(r) = std::env::var("C6_RULE") {
                p.crater.wear = RULES.iter().find(|v| v.0 == r).expect("C6_RULE names a rule").1;
            }
            let list = c6_craters(&p);
            if !craters {
                p.crater.count = 0;
            }
            let t0 = std::time::Instant::now();
            let ws = generate_terrain(&p);
            (p, list, ws, t0.elapsed().as_secs_f64())
        };
        let (p, list, bare, _) = make(false, false);
        let belt = cartalith_engine::orogen_belt_weight(&p);
        let (gw, gh) = (p.gw, p.gh);
        let km = p.map_width_km / gw as f64;
        let mut first: Option<(Vec<bool>, Vec<bool>)> = None;
        for on in [false, true] {
            let (p, l2, ws, secs) = make(on, true);
            assert!(l2 == list && !list.is_empty(), "{}: the switch moved a crater", w.0);
            let mark: Vec<bool> = ws.impact_field.iter().map(|&v| v > 0.0).collect();
            let sea = ws.sea_level;
            let m = p.peak_m / (1.0 - sea);
            let dry: Vec<bool> = ws.field.iter().map(|&h| f64::from(h) > sea).collect();
            let mut land: Vec<f32> = ws.field.iter().copied().filter(|&h| f64::from(h) > sea).collect();
            land.sort_by(f32::total_cmp);
            let q = |f: f64| (f64::from(land[((land.len() - 1) as f64 * f) as usize]) - sea) * m;
            let class = c6_water(&p, &ws);
            let (n, id) = c6_lakes(&class, gw, gh, p.world);
            let flips = first.as_ref().map_or("-".into(), |(f, k)| {
                assert!(*k == mark, "{}: the shock mark covers other cells", w.0);
                f.iter().zip(&dry).filter(|(a, b)| a != b).count().to_string()
            });
            println!(
                "C6W\t{}\t{}\t{secs:.2}\t{sea:.6}\t{:.5}\t{flips}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{n}\t{}\t{}",
                w.0, if on { "on" } else { "off" }, land.len() as f64 / ws.field.len() as f64, q(0.1), q(0.5), q(0.9), q(0.99), q(1.0),
                class.iter().filter(|&&c| c == 2).count(), list.len()
            );
            for c in &list {
                let i = c.cy as usize * gw + c.cx as usize;
                let (d, t) = (2.0 * c.rad_cells * km, c.age_draw * p.crater.surface_age_myr);
                let b = f64::from(belt[i]);
                let k = kept(d, t, b, p.crater.age, p.passes.diffuse_d, &p.crater.wear);
                // A lake is the crater's when it stands on its middle half and is no wider than the crater (a crater in a great lake is not
                // a crater lake).
                let r = c.rad_cells.max(1.5);
                let near = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh;
                let span = (0.5 * r).ceil() as i64;
                let mut lake = 0u32;
                for dy in -span..=span {
                    for dx in -span..=span {
                        let (x, y) = (c.cx as i64 + dx, c.cy as i64 + dy);
                        if near(x, y) && (dx as f64).hypot(dy as f64) <= 0.5 * r {
                            lake = lake.max(id[y as usize * gw + x as usize]);
                        }
                    }
                }
                let own = lake > 0 && (id.iter().filter(|&&v| v == lake).count() as f64) <= std::f64::consts::PI * (1.3 * r).powi(2);
                println!(
                    "C6C\t{}\t{}\t{}\t{}\t{:.2}\t{d:.2}\t{t:.2}\t{b:.3}\t{:.0}\t{:.1}\t{:.3}\t{:.3}\t{:.0}\t{}\t{}\t{}",
                    w.0, if on { "on" } else { "off" }, c.cx, c.cy, c.rad_cells, (f64::from(bare.field[i]) - bare.sea_level) * p.peak_m / (1.0 - bare.sea_level),
                    f64::from(bare.field[i] - ws.field[i]) * m, k.bowl, k.rim, fresh_depth_m(d), u8::from(f64::from(bare.field[i]) > bare.sea_level), u8::from(own),
                    ws.river_mask.as_ref().map_or("-".into(), |r| r[i].to_string())
                );
            }
            if !on {
                first = Some((dry, mark));
            }
        }
    }
}

/// One spot looked at closely: `C6_AT=x,y` on the first world of `C6_WORLDS`. Prints, without craters, with today's and with the
/// rule's, the height over the sea in metres on a 21 x 21 patch (every second cell), and what stands there: carved river, lake,
/// discharge, temperature, edifices whose footprint reaches it, craters near it. The switch-on world is also made with one late process off at
/// a time (`C6P off:` lines), so the one that lowers the spot shows. Prints only.
#[test]
#[ignore = "a close look at one place; run explicitly"]
fn c6b_probe() {
    let at: Vec<usize> = std::env::var("C6_AT").expect("C6_AT=x,y").split(',').map(|v| v.trim().parse().unwrap()).collect();
    let w = c6_picked()[0];
    let base = c6_params(&w, 2048, true);
    let (gw, i) = (base.gw, at[1] * base.gw + at[0]);
    let height = |p: &WorldParams, ws: &WorldState, j: usize| (f64::from(ws.field[j]) - ws.sea_level) * p.peak_m / (1.0 - ws.sea_level);
    for c in c6_craters(&base) {
        let d = (c.cx - at[0] as f64).hypot(c.cy - at[1] as f64);
        if d < 3.0 * c.rad_cells + 12.0 {
            println!("C6P crater at ({},{}) radius {:.1} cells, {d:.1} cells away, draw {:.3}", c.cx, c.cy, c.rad_cells, c.age_draw);
        }
    }
    for (name, on, n) in [("no craters", true, 0), ("today", false, 100), ("rule", true, 100)] {
        let mut p = c6_params(&w, 2048, on);
        p.crater.count = n;
        let ws = generate_terrain(&p);
        let class = c6_water(&p, &ws);
        println!("C6P {name}: {:.0} m, {:.1} C, discharge {:.0}, volcanic {:.2}, shock {:.2}", height(&p, &ws, i), ws.temperature[i], ws.flow_discharge[i], ws.volcanic_field[i], ws.impact_field[i]);
        for y in (at[1] - 10..=at[1] + 10).step_by(2) {
            let row = |f: &dyn Fn(usize) -> String| (at[0] - 10..=at[0] + 10).step_by(2).map(|x| f(y * gw + x)).collect::<Vec<_>>().join(" ");
            println!("C6P   {} | {}", row(&|j| format!("{:5.0}", height(&p, &ws, j))), row(&|j| (if ws.river_mask.as_ref().is_some_and(|r| r[j] != 0) { "r" } else if class[j] == 2 { "L" } else if class[j] == 1 { "~" } else { "." }).into()));
        }
        for e in ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| (e.cx - at[0] as f64).hypot(e.cy - at[1] as f64) < 1.3 * e.r) {
            println!("C6P   edifice {:?} at ({:.0},{:.0}) radius {:.1}", e.kind, e.cx, e.cy, e.r);
        }
    }
    type Switch = (&'static str, fn(&mut WorldParams));
    let off: [Switch; 5] = [("ice", |p| p.passes.glacial = false), ("river carve", |p| p.carve_rivers = false), ("karst", |p| p.geology_karst = false), ("pit fill", |p| p.volc.fill_edifice_pits = false), ("volcanoes", |p| p.volc.count = 0)];
    for (name, f) in off {
        let depth = |n: i32| {
            let mut p = c6_params(&w, 2048, true);
            f(&mut p);
            p.crater.count = n;
            let ws = generate_terrain(&p);
            height(&p, &ws, i)
        };
        let (b, r) = (depth(0), depth(100));
        println!("C6P off: {name}: bare {b:.0} m, with craters {r:.0} m, crater {:.0} m deep", b - r);
    }
}

/// The rule's miss against the 16 dated craters of the calibration sheet (section 2a), per variant, by the engine's own [`kept`]:
/// name, width km, age Myr, share kept as observed, and whether it was held out of the fit; and the six rims of its section 4.
/// Prints only.
#[test]
#[ignore = "prints a table; run explicitly"]
fn c6b_variant_miss() {
    let bowls = [
        (1.85, 0.0493, 150.0 / 260.0, false), (1.2, 0.0611, 180.0 / 210.0, true), (0.892, 0.120, 50.0 / 178.0, false), (1.13, 0.220, 119.0 / 209.0, false),
        (1.88, 0.570, 150.0 / 237.5, false), (14.4, 0.87, 182.0 / 348.0, true), (10.5, 1.07, 358.0 / 598.0, false), (3.44, 1.4, 409.0 / 457.0, false),
        (1.9, 1.57, 110.0 / 360.0, false), (18.0, 3.58, 350.0 / 665.0, true), (2.5, 4.5, 130.0 / 470.0, false), (24.0, 14.8, 150.0 / 480.0, false),
        (100.0, 35.7, 334.0 / 740.0, false), (5.0, 50.0, 125.0 / 325.0, true), (13.0, 99.0, 320.0 / 610.0, false), (3.8, 396.0, 60.0 / 700.0, false),
    ];
    let rims = [(1.2, 0.0611, 45.0 / 48.0), (1.13, 0.22, 60.0 / 45.2), (1.88, 0.57, 0.5), (14.4, 0.87, 30.3 / 360.0), (10.5, 1.07, 190.0 / 263.0), (3.44, 1.4, 120.0 / 137.6)];
    let rms = |v: Vec<f64>| (v.iter().map(|x| x * x).sum::<f64>() / v.len() as f64).sqrt();
    for (name, r) in RULES {
        let e: Vec<(f64, bool)> = bowls.iter().map(|&(d, t, o, h)| (kept(d, t, 0.0, 0.5, 0.15, &r).bowl - o, h)).collect();
        let part = |h: bool| rms(e.iter().filter(|x| x.1 == h).map(|x| x.0).collect());
        let at = |d: f64, t: f64, b: f64| { let k = kept(d, t, b, 0.5, 0.15, &r); format!("{:.2}/{:.2}", k.bowl, k.rim) };
        println!(
            "C6V {name}: miss, 12 fitted {:.3}, 4 held out {:.3}, all 16 {:.3}; six rims {:.3}; mean error {:+.3} | bowl/rim left: 1.4 km 50 Myr quiet {}, 24 km 50 Myr quiet {}, 1.4 km 5 Myr half belt {}, 12 km 10 Myr belt {}",
            part(false), part(true), rms(e.iter().map(|x| x.0).collect()), rms(rims.iter().map(|&(d, t, o)| kept(d, t, 0.0, 0.5, 0.15, &r).rim - o).collect()),
            e.iter().map(|x| x.0).sum::<f64>() / 16.0, at(1.4, 50.0, 0.0), at(24.0, 50.0, 0.0), at(1.4, 5.0, 0.5), at(12.0, 10.0, 1.0)
        );
    }
}

/// The owner's frames (OG-10): per world, the widest old crater, the youngest one, one on quiet lowland and one in a belt, each before
/// and after at x1, x4, x16 and x64 as the app draws them (Satellite relief, Quality), and the whole map before and after. With
/// `C6_SLIDER` the three arms are the switch on with the slider at 0, 0.5 and 1 instead; with `C6_VARIANTS` five: today and each of [`RULES`]. Writes PNG crops and `frames.tsv`;
/// `tools/sheets.py` of the evidence folder lays them out. `write_png` refuses an empty frame.
///
/// Run: `C6_OUT=<dir> C6_WORLDS=<tags> cargo test --release -p cartalith-godot --test volcano_appearance c6b_crater_frames --
/// --ignored --nocapture`.
#[test]
#[ignore = "generates worlds and renders frames; run explicitly with --release"]
fn c6b_crater_frames() {
    const CROP: (usize, usize) = (480, 432);
    let out = std::env::var("C6_OUT").expect("C6_OUT: where the frames go");
    std::fs::create_dir_all(&out).unwrap();
    let mut tsv = std::fs::OpenOptions::new().create(true).append(true).open(format!("{out}/frames.tsv")).unwrap();
    let ok = WearRule::APPROVED;
    let arms: Vec<(&str, bool, f64, WearRule)> = if std::env::var("C6_SLIDER").is_ok() {
        vec![("left", true, 0.0, ok), ("middle", true, 0.5, ok), ("right", true, 1.0, ok)]
    } else if std::env::var("C6_VARIANTS").is_ok() {
        std::iter::once(("today", false, 0.5, ok)).chain(RULES.map(|(n, r)| (n, true, 0.5, r))).collect()
    } else {
        vec![("before", false, 0.5, ok), ("after", true, 0.5, ok)]
    };
    for w in c6_picked() {
        let mut picks: Vec<(&str, PlacedCrater, f64)> = Vec::new();
        let mut bare_land: Vec<u8> = Vec::new();
        for (arm, on, age, rule) in &arms {
            let mut p = c6_params(&w, 2048, *on);
            (p.crater.age, p.crater.wear) = (*age, *rule);
            // A young surface (bar 9): `C6_MYR` million years old, `C6_COUNT` on the count slider to have craters to show.
            let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
            p.crater.surface_age_myr = env("C6_MYR").unwrap_or(p.crater.surface_age_myr);
            p.crater.count = env("C6_COUNT").map_or(p.crater.count, |n| n as i32);
            let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64);
            let ws = generate_terrain(&p);
            let (sea, m) = (ws.sea_level, p.peak_m / (1.0 - ws.sea_level));
            // Which cells are land in the first arm, so that every arm shows the same places.
            if bare_land.is_empty() {
                bare_land = ws.field.iter().map(|&h| u8::from(f64::from(h) > sea)).collect();
            }
            if picks.is_empty() {
                let belt = cartalith_engine::orogen_belt_weight(&p);
                let at = |c: &PlacedCrater| c.cy as usize * gw + c.cx as usize;
                let h = |c: &PlacedCrater| (f64::from(ws.field[at(c)]) - sea) * m;
                let t = |c: &PlacedCrater| c.age_draw * p.crater.surface_age_myr;
                // On land and off the map's edge, so the frame shows it whole.
                let all: Vec<PlacedCrater> = c6_craters(&p).into_iter().filter(|c| h(c) > 5.0 && c.cx > 12.0 && c.cy > 12.0 && c.cx < gw as f64 - 12.0 && c.cy < gh as f64 - 12.0).collect();
                let mut add = |name, c: Option<&PlacedCrater>| {
                    if let Some(c) = c {
                        picks.push((name, *c, f64::from(belt[at(c)])));
                    }
                };
                let wide = |a: &&PlacedCrater, b: &&PlacedCrater| a.rad_cells.total_cmp(&b.rad_cells);
                // `C6_AT=x,y`: the crater nearest that cell besides, under the name "flank".
                if let Ok(v) = std::env::var("C6_AT") {
                    let v: Vec<f64> = v.split(',').map(|x| x.trim().parse().unwrap()).collect();
                    add("flank", all.iter().min_by(|a, b| (a.cx - v[0]).hypot(a.cy - v[1]).total_cmp(&(b.cx - v[0]).hypot(b.cy - v[1]))));
                }
                add("old", all.iter().filter(|c| t(c) > 50.0 && belt[at(c)] < 0.1).max_by(wide));
                add("young", all.iter().filter(|c| belt[at(c)] < 0.5).min_by(|a, b| t(a).total_cmp(&t(b))));
                add("lowland", all.iter().filter(|c| belt[at(c)] < 0.1 && h(c) < 500.0 && t(c) < 50.0).max_by(wide));
                add("belt", all.iter().filter(|c| belt[at(c)] >= 0.5).max_by(wide));
            }
            let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(LOOK_SATELLITE);
            a.npr.peak_m = p.peak_m;
            let lith = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
            let lakes = c6_water(&p, &ws);
            let pre = GridPrecompute::build(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, &a, Some(p.map_width_km));
            let vt: &[PlacedEdifice] = ws.volcanoes.as_ref().map_or(&[], |v| &v[..]);
            let idx = render::volcano_index_for(vt, &ws.field, gw, gh, sea, Some(p.map_width_km), &a);
            let c = RenderCtx::from_precomputed(&ws.field, &ws.temperature, &ws.rainfall, Some(&ws.flow_discharge), gw, gh, sea, p.world, p.climate.lat_n, p.climate.lat_s, a.clone(), &pre)
                .expect("context")
                .with_lithology(&lith)
                .with_lakes(&lakes)
                .with_volcanoes(&idx);
            let tf = TileFields::new(&c, None).with_maar_lakes(&c, Some(vt));
            let fit = SCREEN_W as f64 / gw as f64;
            let whole = format!("{}_region_{arm}.png", w.0);
            write_png(&format!("{out}/{whole}"), SCREEN_W, SCREEN_H, base_frame(&c, gw as f64 / 2.0, gh as f64 / 2.0, fit));
            writeln!(tsv, "{whole}\t{}\tregion\tx1\t{arm}\t\t\t\t\t", w.0).unwrap();
            // The part of the map with the most land craters, at x4 and full width: what a region looks like.
            let busy = c6_craters(&p).into_iter().filter(|c| f64::from(bare_land[c.cy as usize * gw + c.cx as usize]) > 0.0).collect::<Vec<_>>();
            if let Some(m) = busy.iter().max_by_key(|m| busy.iter().filter(|o| (o.cx - m.cx).abs() < 240.0 && (o.cy - m.cy).abs() < 215.0).count()) {
                let file = format!("{}_region_x4_{arm}.png", w.0);
                write_png(&format!("{out}/{file}"), SCREEN_W, SCREEN_H, frame(&c, &tf, m.cx, m.cy, 4.0 * fit, w.1));
                writeln!(tsv, "{file}\t{}\tregion\tx4\t{arm}\t\t\t\t\t", w.0).unwrap();
            }
            for (name, k, belt) in &picks {
                for (rung, ppc) in [("x1", fit), ("x4", 4.0 * fit), ("x16", 16.0 * fit), ("x64", 64.0 * fit)] {
                    // At x64 a wide crater's floor fills the frame, so that rung looks at its rim.
                    let gx = if rung == "x64" && k.rad_cells > 7.0 { k.cx + k.rad_cells } else { k.cx };
                    let f = if rung == "x1" { base_frame(&c, gx, k.cy, ppc) } else { frame(&c, &tf, gx, k.cy, ppc, w.1) };
                    let (x0, y0) = ((SCREEN_W - CROP.0) / 2, (SCREEN_H - CROP.1) / 2);
                    let crop: Vec<u8> = (y0..y0 + CROP.1).flat_map(|y| f[(y * SCREEN_W + x0) * 3..(y * SCREEN_W + x0 + CROP.0) * 3].to_vec()).collect();
                    let file = format!("{}_{name}_{rung}_{arm}.png", w.0);
                    // Mean luma step to the right neighbour: the detail a zoom shows.
                    let l = |i: usize| 0.2126 * f64::from(crop[i]) + 0.7152 * f64::from(crop[i + 1]) + 0.0722 * f64::from(crop[i + 2]);
                    let g = (0..CROP.0 * CROP.1 - 1).map(|k| (l(3 * k + 3) - l(3 * k)).abs()).sum::<f64>() / (CROP.0 * CROP.1) as f64;
                    write_png(&format!("{out}/{file}"), CROP.0, CROP.1, crop);
                    writeln!(tsv, "{file}\t{}\t{name}\t{rung}\t{arm}\t{:.2}\t{:.1}\t{belt:.2}\t{:.1}\t{g:.3}", w.0, k.age_draw * p.crater.surface_age_myr, 2.0 * k.rad_cells * km, k.rad_cells * ppc).unwrap();
                }
            }
            println!("C6F {} {arm}: {} picks", w.0, picks.len());
        }
    }
}
