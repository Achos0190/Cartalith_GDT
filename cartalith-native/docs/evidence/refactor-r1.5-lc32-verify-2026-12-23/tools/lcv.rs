//! LC-32's independent check: my own measuring module, wired into `cartalith-godot`'s tests by `wirev.py` for scratch builds only.
//! Env `LCV_N` planets, `LCV_GW` cells round.
#![allow(dead_code)]
use cartalith_engine::{WorldParams, WorldState};

const ARCH: [&str; 6] = ["classic", "earth-like", "supercontinent", "archipelago", "ancient rift", "volcanic"];
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

/// Planet `n` of my own list: the app's settings, a seed no earlier lane used, the six kinds of world in turn, 14 to 44 plates.
pub fn planet(n: usize, gw: usize) -> WorldParams {
    let mut p = crate::with_call_args(crate::params::defaults(), 700_001 + 7_919 * n as i32, 40_075.0, gw, gw / 2);
    (p.world, p.use_gpu, p.tect.plates) = (true, false, 14 + n * 7 % 31);
    let names: Vec<&str> = crate::ARCHETYPES.iter().map(|(n, _)| *n).collect();
    if n % 3 != 0 {
        p.world_structure = crate::archetype_knobs_str(names[n % names.len()]).expect("archetype");
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    p.civ.factions = 6;
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn made(p: &WorldParams, fit: bool) -> WorldState { let mut p = p.clone(); p.seam_fit = fit; cartalith_engine::generate_terrain(&p) }

/// (mean step at the date line, mean of the others, share of the other columns that step more)
fn line(v: &[f32], gw: usize) -> (f64, f64, f64) {
    let gh = v.len() / gw;
    let s: Vec<f64> = (0..gw).map(|x| (0..gh).map(|y| (f64::from(v[y * gw + x]) - f64::from(v[y * gw + (x + 1) % gw])).abs()).sum::<f64>() / gh as f64).collect();
    let l = s[gw - 1];
    (l, s[..gw - 1].iter().sum::<f64>() / (gw - 1) as f64, s[..gw - 1].iter().filter(|&&q| q > l).count() as f64 / (gw - 1) as f64)
}
fn coast(v: &[f32], sea: f64, gw: usize, x: usize) -> usize { (0..v.len() / gw).filter(|y| (f64::from(v[y * gw + x]) >= sea) != (f64::from(v[y * gw + (x + 1) % gw]) >= sea)).count() }

/// **Is the date line an ordinary column?** For every planet and arm: the share of the other columns that step more. Over many planets that share must
/// spread evenly over 0..1 (mean 0.5) if the line is ordinary. `RANK|n|arm|field|line|others|share`.
#[test]
#[ignore = "a measurement"]
fn rank() {
    let gw = env("LCV_GW", 1024);
    for n in env("LCV_FROM", 0)..env("LCV_N", 50) {
        let p = planet(n, gw);
        for (arm, fit, set) in [("off", false, ""), ("age", true, "LCV_NONOISE"), ("noise", true, "LCV_NOAGE"), ("both", true, "")] {
            // SAFETY: one test thread; nothing else reads the environment while it runs.
            if !set.is_empty() { unsafe { std::env::set_var(set, "1") } }
            let ws = made(&p, fit);
            if !set.is_empty() { unsafe { std::env::remove_var(set) } }
            let m = p.peak_m / (1.0 - ws.sea_level);
            for (name, f) in [("land", ws.field.as_slice()), ("age", ws.age_field.as_slice()), ("resistance", ws.resistance_field.as_slice()), ("temperature", ws.temperature.as_slice()), ("rain", ws.rainfall.as_slice())] {
                let (l, o, s) = line(f, gw);
                let k = if name == "land" { m } else { 1.0 };
                println!("RANK|{n}|{arm}|{name}|{:.6}|{:.6}|{s:.4}", l * k, o * k);
            }
            let c = coast(&ws.field, ws.sea_level, gw, gw - 1);
            let o: Vec<usize> = (0..gw - 1).map(|x| coast(&ws.field, ws.sea_level, gw, x)).collect();
            println!("RANK|{n}|{arm}|coast rows|{c}|{:.3}|{:.4}", o.iter().sum::<usize>() as f64 / o.len() as f64, o.iter().filter(|&&q| q > c).count() as f64 / o.len() as f64);
        }
    }
}

/// **The band**: 32 strips round the planet, the last four are the fade. Per strip and arm, summed over land cells whose neighbours are land:
/// steepness east-west and north-south in m a cell, the square of the difference at lags of 2, 8 and 32 cells both ways, land share; and the noise itself.
#[test]
#[ignore = "a measurement"]
fn band() {
    let gw = env("LCV_GW", 1024);
    for n in env("LCV_FROM", 0)..env("LCV_N", 50) {
        let p = planet(n, gw);
        let gh = p.gh;
        let warp = cartalith_terrain::compute_warp(gw, gh, p.tect.seed, p.tect.warp, true);
        let one = vec![1f32; gw * gh];
        for fit in [false, true] {
            let ws = made(&p, fit);
            let m = p.peak_m / (1.0 - ws.sea_level);
            let f = &ws.field;
            let h = cartalith_terrain::compute_heterogeneity(gw, gh, p.tect.seed, p.map_width_km, true, fit, &one, warp.as_ref().map(|w| w.0.as_slice()), warp.as_ref().map(|w| w.1.as_slice()));
            for s in 0..32 {
                let (mut a, mut c) = ([0f64; 8], [0usize; 8]);
                let (mut land, mut all, mut hs, mut hq, mut hx) = (0usize, 0usize, 0f64, 0f64, 0f64);
                for y in 0..gh {
                    for x in s * gw / 32..(s + 1) * gw / 32 {
                        let i = y * gw + x;
                        all += 1;
                        let v = f64::from(h[i]);
                        (hs, hq) = (hs + v, hq + v * v);
                        hx += (v - f64::from(h[y * gw + (x + 1) % gw])).abs();
                        if f64::from(f[i]) < ws.sea_level { continue }
                        land += 1;
                        for (k, (dx, dy)) in [(1, 0), (0, 1), (2, 0), (0, 2), (8, 0), (0, 8), (32, 0), (0, 32)].into_iter().enumerate() {
                            if y + dy >= gh { continue }
                            let j = (y + dy) * gw + (x + dx) % gw;
                            if f64::from(f[j]) < ws.sea_level { continue }
                            let d = (f64::from(f[j]) - f64::from(f[i])) * m;
                            a[k] += if k < 2 { d.abs() } else { d * d };
                            c[k] += 1;
                        }
                    }
                }
                println!("BAND|{n}|{}|{s}|{}|{land}|{all}|{:.6}|{:.6}|{:.6}", if fit { "on" } else { "off" }, a.iter().zip(&c).map(|(a, c)| format!("{a:.3}/{c}")).collect::<Vec<_>>().join(","), hs / all as f64, hq / all as f64, hx / all as f64);
            }
        }
    }
}

/// **Everything on together, the graphics card, tiny and narrow planets.** `LCV_ARM` = all | gpu | causal | plain.
#[test]
#[ignore = "a measurement"]
fn combos() {
    let gw = env("LCV_GW", 1024);
    for arm in std::env::var("LCV_ARM").unwrap_or("all".into()).split(',') {
        for n in env("LCV_FROM", 0)..env("LCV_N", 12) {
            let mut p = planet(n, gw);
            match arm {
                "all" => { (p.crater.own_age, p.volc.age_weathering, p.causal_tail) = (true, true, true); p.crater.count = 100; }
                "causal" => p.causal_tail = true,
                "gpu" => p.use_gpu = true,
                "allgpu" => { (p.crater.own_age, p.volc.age_weathering, p.causal_tail, p.use_gpu) = (true, true, true, true); }
                _ => {}
            }
            for fit in [false, true] {
                let ws = made(&p, fit);
                let gh = p.gh;
                let m = p.peak_m / (1.0 - ws.sea_level);
                let bad = ws.field.iter().chain(ws.temperature.iter()).chain(ws.rainfall.iter()).chain(ws.flow_discharge.iter()).filter(|v| !v.is_finite()).count();
                let (l, o, s) = line(&ws.field, gw);
                let ch = ws.channels.as_ref().unwrap();
                let river = |i: usize| ch.chan[i] != 0;
                let wet = (0..gw * gh).filter(|&i| river(i) && f64::from(ws.field[i]) < ws.sea_level).count();
                let up = (0..gw * gh).filter(|&i| river(i) && ch.recv[i] >= 0 && ws.field[ch.recv[i] as usize] > ws.field[i]).count();
                let rivers = (0..gw * gh).filter(|&i| river(i)).count();
                let over = (0..gw * gh).filter(|&i| river(i) && ch.recv[i] >= 0 && (ch.recv[i] as usize % gw).abs_diff(i % gw) == gw - 1).count();
                let edge = (0..gw * gh).filter(|&i| river(i) && [0, gw - 1].contains(&(i % gw))).count();
                let wb = cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, true, None);
                let lakes = wb.classification.iter().filter(|&&b| b == 2).count();
                let land = ws.field.iter().filter(|&&v| f64::from(v) >= ws.sea_level).count();
                println!("COMBO|{arm}|{n}|{}|step {:.1} m, others {:.1} m, share stepping more {s:.3}|coast rows {}|not finite {bad}|river cells {rivers}, in the sea {wet}, uphill {up}, in the edge columns {edge}, over the line {over}|lake cells {lakes}|land {land}|gpu {:?}",
                    if fit { "on" } else { "off" }, l * m, o * m, coast(&ws.field, ws.sea_level, gw, gw - 1), ws.gpu_stages_used);
            }
        }
    }
}

/// Planets of every awkward shape: none may panic, and the switch may add no cell that is not a number.
#[test]
#[ignore = "a measurement"]
fn shapes() {
    for (gw, gh, km) in [(64, 32, 40_075.0), (32, 16, 40_075.0), (16, 8, 40_075.0), (8, 4, 40_075.0), (64, 512, 40_075.0), (24, 512, 40_075.0), (512, 8, 40_075.0), (256, 128, 60.0), (256, 128, 100.0), (256, 128, 150.0), (128, 512, 100.0), (256, 128, 1000.0), (48, 512, 300.0)] {
        for seed in 0..4 {
            let mut p = crate::with_call_args(crate::params::defaults(), 9_100 + seed, km, gw, gh);
            (p.world, p.use_gpu, p.volc.count, p.crater.count) = (true, false, 20, 40);
            (p.volc.kinds_force_rare, p.volc.kind_supervolcano, p.crater.own_age, p.volc.age_weathering, p.causal_tail) = (true, true, true, true, true);
            cartalith_engine::resolve_peak(&mut p);
            for fit in [false, true] {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| made(&p, fit)));
                match r {
                    Ok(ws) => {
                        let (l, o, s) = line(&ws.field, gw);
                        println!("SHAPE|{gw}x{gh} {km} km|{seed}|{fit}|step {l:.4} others {o:.4} share {s:.3}|not finite {}|largest height {:.3}", ws.field.iter().filter(|v| !v.is_finite()).count(), ws.field.iter().cloned().fold(0f32, f32::max));
                    }
                    Err(e) => println!("SHAPE|{gw}x{gh} {km} km|{seed}|{fit}|PANIC {:?}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string()))),
                }
            }
        }
    }
}

/// An imported whole-world heightmap: a made planet's own heights read back, and the same turned half way round.
#[test]
#[ignore = "a measurement"]
fn import() {
    let gw = env("LCV_GW", 1024);
    for n in 0..env("LCV_N", 8) {
        let mut p = planet(n, gw);
        let src = made(&p, true);
        p.hypsometry_climate = false;
        p.sea_level = src.sea_level;
        for (what, f) in [("as made", src.field.to_vec()), ("turned", (0..src.field.len()).map(|i| src.field[i / gw * gw + (i % gw + gw / 2) % gw]).collect())] {
            for fit in [false, true] {
                p.seam_fit = fit;
                let ws = cartalith_engine::import::infer_tectonics(f.clone(), &p);
                let q = |v: &[f32]| { let (l, o, s) = line(v, gw); format!("{:.2} x, share {s:.3}", l / o) };
                println!("IMPORT|{n}|{what}|{}|heights untouched {}|age {}|resistance {}|volcanic {}|crust {}|rain {}", if fit { "on" } else { "off" }, *ws.field == f, q(&ws.age_field), q(&ws.resistance_field), q(&ws.volcanic_field), q(&ws.crust_field), q(&ws.rainfall));
            }
        }
    }
}

/// **Discs at the line**, on real worlds only 800 km round, where a disc is many cells: each cell within reach of a centre the short way round is marked, no
/// other is; and what a disc raises on the far side is what it raises on the near side at the same distance (half or double would show).
#[test]
#[ignore = "a measurement"]
fn discs() {
    let (gw, gh, km) = (512usize, 256usize, 800.0);
    let near = |a: f64, b: f64| { let d = (a - b).abs() % gw as f64; d.min(gw as f64 - d) };
    let mut tot = std::collections::BTreeMap::<String, [f64; 8]>::new();
    for seed in 0..env("LCV_N", 50) as i32 {
        let base = |fit: bool, v: i32, c: i32, sup: bool, own: bool| {
            let mut p = crate::with_call_args(crate::params::defaults(), 31_000 + seed * 13, km, gw, gh);
            (p.world, p.use_gpu, p.seam_fit, p.carve_rivers, p.volc.count, p.crater.count) = (true, false, fit, false, v, c);
            (p.volc.kind_dome, p.volc.kind_maar, p.volc.kind_supervolcano, p.volc.kinds_force_rare, p.volc.dry_active_craters, p.volc.lava_bench, p.volc.fill_edifice_pits) = (false, false, sup, sup, false, false, false);
            (p.crater.own_age, p.volc.age_weathering) = (own, own);
            (p.hypsometry_earth, p.passes.glacial, p.geology_processes, p.relief_model, p.peak_auto) = (false, false, false, false, false);
            cartalith_engine::resolve_peak(&mut p);
            (cartalith_engine::generate_terrain(&p), p)
        };
        for own in [false, true] {
            let (bare, _) = base(true, 0, 0, false, own);
            // craters
            for fit in [false, true] {
                let (ws, p) = base(fit, 0, 150, false, own);
                let dmin = cartalith_terrain::crater_min_diameter_km(km, gw);
                let phys = p.crater.physical_model;
                let cnt = if phys { cartalith_terrain::auto_crater_count(p.tect.seed as u32, 150, km * km * gh as f64 / gw as f64, dmin, p.crater.surface_age_myr) } else { 150 };
                let all = cartalith_terrain::place_craters(gw, gh, p.tect.seed as u32, km, p.planet.g, cnt, phys, dmin);
                let (mut miss, mut extra) = (0, 0);
                for i in 0..gw * gh {
                    let t = all.iter().map(|c| near((i % gw) as f64, c.cx).hypot((i / gw) as f64 - c.cy) / c.rad_cells.max(1.5)).fold(f64::MAX, f64::min);
                    let mark = ws.impact_field[i] > 0.0;
                    miss += usize::from(t < 0.95 && !mark);
                    extra += usize::from(t > 1.31 && mark);
                }
                let e = tot.entry(format!("crater own age {own} fit {fit}")).or_default();
                (e[0], e[1], e[2]) = (e[0] + miss as f64, e[1] + extra as f64, e[2] + all.iter().filter(|c| c.cx - c.rad_cells < 0.0 || c.cx + c.rad_cells > gw as f64 - 1.0).count() as f64);
                // what lone craters over the line do to the land on the near and the far side
                for (k, c) in all.iter().enumerate().filter(|(_, c)| c.cx - 0.5 * c.rad_cells < 0.0 || c.cx + 0.5 * c.rad_cells > gw as f64 - 1.0) {
                    if all.iter().enumerate().any(|(j, o)| j != k && near(o.cx, c.cx).hypot(o.cy - c.cy) < 1.4 * (o.rad_cells + c.rad_cells)) || c.cy - c.rad_cells * 1.3 < 0.0 || c.cy + c.rad_cells * 1.3 > gh as f64 - 1.0 { continue }
                    let mut side = [[0f64; 2]; 2];
                    for y in 0..gh { for x in 0..gw {
                        let t = near(x as f64, c.cx).hypot(y as f64 - c.cy) / c.rad_cells;
                        if !(0.55..0.95).contains(&t) { continue }
                        let far = usize::from((x < gw / 2) != ((c.cx as usize) < gw / 2));
                        side[far][0] += f64::from(ws.field[y * gw + x]) - f64::from(bare.field[y * gw + x]);
                        side[far][1] += 1.0;
                    } }
                    if side[1][1] < 8.0 { continue }
                    let (a, b) = (side[0][0] / side[0][1], side[1][0] / side[1][1]);
                    (e[3], e[4], e[5]) = (e[3] + 1.0, e[4] + a, e[5] + b);
                }
            }
            // volcanoes, calderas, the supervolcano: the marks
            for (what, sup) in [("volcanoes", false), ("with the supervolcano", true)] {
                for fit in [false, true] {
                    let (ws, _) = base(fit, 60, 0, sup, own);
                    let Some(v) = ws.volcanoes.as_ref() else { continue };
                    let (mut miss, mut extra) = (0, 0);
                    for i in 0..gw * gh {
                        let t = v.iter().filter(|e| e.r > 2.5 && !matches!(e.kind, Some(cartalith_terrain::EdificeKind::FloodBasalt | cartalith_terrain::EdificeKind::Dome | cartalith_terrain::EdificeKind::Maar | cartalith_terrain::EdificeKind::Cinder))).map(|e| near((i % gw) as f64, e.cx).hypot((i / gw) as f64 - e.cy) / e.r).fold(f64::MAX, f64::min);
                        let mark = ws.volcanic_field[i] > 0.0;
                        miss += usize::from(t < 0.95 && !mark);
                        extra += usize::from(t > 1.05 && mark && !sup);
                    }
                    let e = tot.entry(format!("{what} own age {own} fit {fit}")).or_default();
                    (e[0], e[1], e[2]) = (e[0] + miss as f64, e[1] + extra as f64, e[2] + v.iter().filter(|e| e.cx - e.r < 0.0 || e.cx + e.r > gw as f64 - 1.0).count() as f64);
                    for (k, q) in v.iter().enumerate().filter(|(_, q)| q.r > 4.0 && (q.cx - 0.6 * q.r < 0.0 || q.cx + 0.6 * q.r > gw as f64 - 1.0)) {
                        if v.iter().enumerate().any(|(j, o)| j != k && near(o.cx, q.cx).hypot(o.cy - q.cy) < o.r + q.r) || q.cy - q.r < 0.0 || q.cy + q.r > gh as f64 - 1.0 { continue }
                        let mut side = [[0f64; 2]; 2];
                        for y in 0..gh { for x in 0..gw {
                            let t = near(x as f64, q.cx).hypot(y as f64 - q.cy) / q.r;
                            if !(0.6..0.9).contains(&t) { continue }
                            let far = usize::from((x < gw / 2) != ((q.cx as usize) < gw / 2));
                            side[far][0] += f64::from(ws.field[y * gw + x]) - f64::from(bare.field[y * gw + x]);
                            side[far][1] += 1.0;
                        } }
                        if side[1][1] < 8.0 { continue }
                        (e[3], e[4], e[5]) = (e[3] + 1.0, e[4] + side[0][0] / side[0][1], e[5] + side[1][0] / side[1][1]);
                    }
                }
            }
        }
    }
    for (k, e) in tot { println!("DISC|{k}|unmarked cells inside a disc {}|marked outside {}|discs over the line {}|lone ones {}: mean change near side {:.4}, far side {:.4}", e[0], e[1], e[2], e[3], e[4] / e[3].max(1.0), e[5] / e[3].max(1.0)); }
}

fn civ(ws: &WorldState, p: &WorldParams) -> crate::CivData {
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, p);
    crate::compute_civilisation(ws, p.gw, p.gh, true, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// **How much of the planet is laid out anew**, with the switch and, for a proposal only, with the three planet-wide scales held at their old values
/// (`LCV_KEEP`, a scratch patch): the land far from the line, and the places.
#[test]
#[ignore = "a measurement"]
fn keep() {
    let gw = env("LCV_GW", 1024);
    for n in env("LCV_FROM", 0)..env("LCV_N", 12) {
        let p = planet(n, gw);
        let gh = p.gh;
        // SAFETY: as in `rank`.
        let set = |v: &str| unsafe { std::env::set_var("LCV_KEEP", v) };
        set("store");
        let a = made(&p, false);
        set("");
        let b = made(&p, true);
        set("use");
        let c = made(&p, true);
        set("");
        let ca = civ(&a, &p);
        // The control: the old world with one land cell raised by a millimetre's worth, half way round. Does placement itself hold still?
        let mut near = made(&p, false);
        let at = (0..gw * gh).filter(|i| i % gw == gw / 2 && f64::from(a.field[*i]) > a.sea_level + 0.05).next().unwrap_or(gw * gh / 2 + gw / 2);
        std::sync::Arc::make_mut(&mut near.field)[at] += 1e-6;
        for (what, ws) in [("switch on", &b), ("switch on, scales held", &c), ("one cell a hair higher", &near)] {
            let cb = civ(ws, &p);
            let m = p.peak_m / (1.0 - a.sea_level);
            let far = |x: usize| x.min(gw - 1 - x) as f64 / gw as f64;
            let (mut k, mut same, mut sum, mut flip) = (0usize, 0usize, 0f64, 0usize);
            for i in (0..gw * gh).filter(|i| far(i % gw) >= 0.25) {
                let (u, v) = (f64::from(a.field[i]), f64::from(ws.field[i]));
                k += 1;
                same += usize::from(u == v);
                sum += ((u - a.sea_level) - (v - ws.sea_level)).abs() * m;
                flip += usize::from((u >= a.sea_level) != (v >= ws.sea_level));
            }
            let key = |s: &cartalith_civ::NamedSettlement| (s.placement.x, s.placement.y);
            let kept: Vec<_> = ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| key(q) == key(s))).collect();
            let names = ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| key(q) == key(s) && q.name == s.name)).count();
            let close = ca.settlements.iter().filter(|s| cb.settlements.iter().any(|q| s.placement.x.abs_diff(q.placement.x).max(s.placement.y.abs_diff(q.placement.y)) <= 5)).count();
            let far_a = ca.settlements.iter().filter(|s| far(s.placement.x) >= 0.25).count();
            let far_kept = kept.iter().filter(|s| far(s.placement.x) >= 0.25).count();
            let roads: std::collections::HashSet<String> = ca.ways.iter().filter(|w| w.km > 0.0).map(|w| format!("{:?}", w.pts)).collect();
            println!("KEEP|{n}|{what}|far half: same height {:.1} %, mean change {:.2} m, land against sea {:.3} %|places {} > {}, same cell {}, within 5 cells {close}, same name too {names}|far half places {far_a}, same cell {far_kept}|roads {} same course {}|sea {:.5} > {:.5}",
                100.0 * same as f64 / k as f64, sum / k as f64, 100.0 * flip as f64 / k as f64, ca.settlements.len(), cb.settlements.len(), kept.len(), roads.len(), cb.ways.iter().filter(|w| roads.contains(&format!("{:?}", w.pts))).count(), a.sea_level, ws.sea_level);
        }
    }
}

/// **The rain at the line**: its step there against ordinary steps of one cell and of one coarse cell; and the same for every other field that is enlarged from the coarse grid.
#[test]
#[ignore = "a measurement"]
fn rain() {
    let gw = env("LCV_GW", 1024);
    for n in 0..env("LCV_N", 16) {
        let p = planet(n, gw);
        let ws = made(&p, true);
        let gh = p.gh;
        let far = |v: &[f32], lag: usize| -> f64 { let c: Vec<f64> = (0..gw - lag).map(|x| (0..gh).map(|y| f64::from((v[y * gw + x] - v[y * gw + x + lag]).abs())).sum::<f64>() / gh as f64).collect(); c.iter().sum::<f64>() / c.len() as f64 };
        let coarse = ((gw - 1) as f64 / (gw.min(240) - 1) as f64).round() as usize;
        let tp = cartalith_engine::climate_params_for(&p, ws.sea_level);
        let t0 = cartalith_climate::compute_temperature(gw, gh, &ws.field, None, &tp);
        let cur: Vec<f32> = ws.temperature.iter().zip(&t0).map(|(a, b)| a - b).collect();
        let r0 = cartalith_climate::simulate_weather_with(gw, gh, &ws.field, p.climate.w_iters, 0.0, &cartalith_engine::weather_params_for(&p, ws.sea_level), p.climate.rain_upsample());
        for (name, v) in [("rain, finished", ws.rainfall.as_slice()), ("rain before the correctors", &r0), ("temperature, finished", ws.temperature.as_slice()), ("temperature before the currents", &t0), ("what the currents add to temperature", &cur)] {
            let (l, o, s) = line(v, gw);
            println!("RAIN|{n}|{name}|line {l:.5}|one cell {o:.5} ({:.1} x)|one coarse cell of {coarse} {:.5} ({:.2} x)|share stepping more {s:.3}", l / o.max(1e-12), far(v, coarse), l / far(v, coarse).max(1e-12));
        }
    }
}

/// **The river's valley at the line**: the step between neighbouring columns in rows where a river runs within two cells of the pair, at the line and
/// everywhere else; for planets from 40 075 km down (`LCV_KMS`), with the carve as it is and with its disc going on across the line (`LCV_VALLEY`, a scratch patch).
#[test]
#[ignore = "a measurement"]
fn valley() {
    let gw = env("LCV_GW", 512);
    for km in std::env::var("LCV_KMS").unwrap_or("40075,10000,5000,2500,1200,600,300,150,60".into()).split(',').map(|k| k.parse::<f64>().unwrap()) {
        for causal in [false, true] { for cure in [false, true] {
            // SAFETY: as in `rank`.
            unsafe { if cure { std::env::set_var("LCV_VALLEY", "1") } else { std::env::remove_var("LCV_VALLEY") } }
            let (mut l, mut o, mut rl, mut ro, mut share, mut k) = ((0f64, 0usize), (0f64, 0usize), 0f64, 0f64, 0f64, 0usize);
            for n in 0..env("LCV_N", 12) {
                let mut p = planet(3 * n, gw);
                p.map_width_km = km;
                p.causal_tail = causal;
                cartalith_engine::resolve_peak(&mut p);
                let ws = made(&p, true);
                let m = p.peak_m / (1.0 - ws.sea_level);
                let ch = &ws.channels.as_ref().unwrap().chan;
                for y in 0..p.gh { for x in 0..gw {
                    if !(0..4).any(|d| ch[y * gw + (x + gw + d - 1) % gw] != 0) { continue }
                    let d = f64::from((ws.field[y * gw + x] - ws.field[y * gw + (x + 1) % gw]).abs()) * m;
                    let c = if x == gw - 1 { &mut l } else { &mut o };
                    (c.0, c.1) = (c.0 + d, c.1 + 1);
                } }
                let (a, b, c) = line(&ws.field, gw);
                (rl, ro, share, k) = (rl + a, ro + b, share + c, k + 1);
            }
            println!("VALLEY|{km} km, {:.2} km a cell|causal {causal}|{}|beside rivers: line {:.1} m ({} rows), others {:.1} m, {:.2} x|all rows {:.2} x, mean share stepping more {:.3}", km / gw as f64, if cure { "disc goes on" } else { "as it is" },
                l.0 / l.1.max(1) as f64, l.1, o.0 / o.1 as f64, (l.0 / l.1.max(1) as f64) / (o.0 / o.1 as f64), rl / ro, share / k as f64);
        } }
    }
}

/// Who still loses the far half of a volcano at the line: the lookup by place that the colour, the dry crater and the knowledge texts use, and the rock.
#[test]
#[ignore = "a measurement"]
fn far_half() {
    let (gw, gh, km) = (512usize, 256usize, 800.0);
    let (mut cells, mut none, mut rock) = ([0usize; 2], [0usize; 2], [[0usize; 2]; 2]);
    for seed in 0..env("LCV_N", 50) as i32 {
        let mut p = crate::with_call_args(crate::params::defaults(), 31_000 + seed * 13, km, gw, gh);
        (p.world, p.use_gpu, p.seam_fit, p.volc.count) = (true, false, true, 60);
        cartalith_engine::resolve_peak(&mut p);
        let ws = cartalith_engine::generate_terrain(&p);
        let Some(v) = ws.volcanoes.as_ref() else { continue };
        let idx = cartalith_terrain::volcano_attr::VolcanoIndex::new(v, gw, gh);
        for q in v.iter().filter(|q| q.r > 4.0 && matches!(q.kind, Some(cartalith_terrain::EdificeKind::Strato | cartalith_terrain::EdificeKind::Shield)) && (q.cx - q.r < 0.0 || q.cx + q.r > gw as f64 - 1.0)) {
            for i in 0..gw * gh {
                let d = (i % gw) as f64 - q.cx;
                let far = usize::from(d.abs() > gw as f64 / 2.0);
                let t = (d.abs().min(gw as f64 - d.abs())).hypot((i / gw) as f64 - q.cy) / q.r;
                if t > 0.9 || ws.volcanic_field[i] <= 0.0 { continue }
                cells[far] += 1;
                none[far] += usize::from(idx.winner_at((i % gw) as f64, (i / gw) as f64).is_none());
                if q.setting == cartalith_terrain::VolcanicSetting::Arc && t < 0.3 && let Some(g) = ws.geology.column() {
                    rock[far][0] += 1;
                    rock[far][1] += usize::from(g.rock_top[i] == cartalith_terrain::geology::Rock::Andesite as u8);
                }
            }
        }
    }
    println!("FAR|cells of volcanoes over the line: near side {} (no owner found {}), far side {} (no owner found {})|arc cores: near side {} andesite of {}, far side {} of {}", cells[0], none[0], cells[1], none[1], rock[0][1], rock[0][0], rock[1][1], rock[1][0]);
}
