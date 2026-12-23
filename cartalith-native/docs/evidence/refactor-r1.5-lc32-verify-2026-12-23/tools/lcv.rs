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
        for causal in [false, true] { for cure in [false] {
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
            println!("VALLEY|{km} km, {:.2} km a cell|causal {causal}|{}|beside rivers: line {:.1} m ({} rows), others {:.1} m, {:.2} x|all rows {:.2} x, mean share stepping more {:.3}", km / gw as f64, "head",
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
        let idx = index(v, &ws.volcanic_field, gw, gh);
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

use cartalith_terrain::volcano_attr::{self as va, VolcanoIndex};
use cartalith_terrain::{EdificeKind as K, PlacedEdifice};
/// The index every reader of a finished planet builds.
fn index(v: &[PlacedEdifice], marks: &[f32], gw: usize, gh: usize) -> VolcanoIndex { VolcanoIndex::round(v, gw, gh, |e| va::stands_over_the_line(e, marks, gw)) }
fn over(e: &PlacedEdifice, gw: usize) -> bool { e.cx - e.r < 0.0 || e.cx + e.r > gw as f64 - 1.0 }

/// **Special rivers**: each is carved at the line and again with everything moved 24 columns inland; equal bit for bit means that no cell was cut twice, left out or cut by the
/// wrong distance. Ground, lakes and river come from my own numbers. `RIVER|case|rule|..`.
#[test]
#[ignore = "a measurement"]
fn rivers() {
    use cartalith_hydrology::{carve_channel_network, carve_graded_network, RiverGrade};
    let (w, h) = (48usize, 40usize);
    let hash = |x: usize, y: usize| ((x * 7919 + y * 104_729 + 13) * 2_654_435_761 >> 7) % 1000;
    type Run = Vec<(i64, i64)>;
    let zig: Run = (2..36).map(|y| (47 + (y / 2) % 2, y)).collect();                        // along the line, changing side
    let straight: Run = (2..36).map(|y| (47, y)).collect();                                  // along it in the last column
    let twice: Run = (42..=53).map(|x| (x, 6)).chain((7..=20).map(|y| (53, y))).chain((42..=52).rev().map(|x| (x, 20))).chain((21..36).map(|y| (42, y))).collect(); // over it and back
    let diag: Run = (0..30).map(|k| (34 + k, 3 + k)).collect();                              // over it by corners only
    let joins: Run = (38..=47).map(|x| (x, 15)).collect();                                   // a tributary that ends on the trunk in the last column
    let joins2: Run = (47..=58).rev().map(|x| (x, 25)).collect();                            // and one from the other side
    let mouth: Run = (4..=30).map(|y| (47, y)).collect();                                    // ends in the sea, on the line
    let cases: Vec<(&str, Vec<Run>, bool, bool)> = vec![("along, changing side", vec![zig], false, false), ("along, one column", vec![straight.clone()], false, false), ("over and back", vec![twice.clone()], false, false),
        ("over by corners", vec![diag.clone()], false, false), ("two joining from both sides", vec![straight, joins, joins2], false, false), ("mouth on the line", vec![mouth.clone()], true, false),
        ("mouth on the line, corner step", vec![mouth], true, true), ("a lake on the line", vec![twice], false, false)];
    for (name, runs, sea_south, corner) in &cases {
        for graded in [false, true] { for half in [0.5, 1.0, 1.5, 2.9, 5.0, 9.0] {
            let go = |shift: i64, wraps: bool| {
                let col = |x: i64| (x + shift).rem_euclid(w as i64) as usize;
                let mut f = vec![0f32; w * h];
                let lake = name.contains("lake");
                let mut surface = vec![0f32; w * h];
                for y in 0..h { for x in 0..w {
                    let mut v = 0.9 - 0.009 * y as f32 + 0.00002 * hash(x, y) as f32;
                    if *sea_south && y > 30 { v = 0.35 }
                    surface[y * w + col(x as i64)] = v;
                    // a basin six columns wide with the line through it
                    if lake && (5..=8).contains(&y) && (x >= 45 || x <= 2) { v -= 0.03 }
                    f[y * w + col(x as i64)] = v;
                } }
                let polys: Vec<Vec<(f64, f64)>> = runs.iter().map(|r| r.iter().map(|&(x, y)| (col(x) as f64 + 0.5, y as f64 + 0.5)).collect()).collect();
                let mut recv = vec![-1i32; w * h];
                for r in runs { for k in r.windows(2) { recv[k[0].1 as usize * w + col(k[0].0)] = (k[1].1 as usize * w + col(k[1].0)) as i32; } let l = r[r.len() - 1]; if l.1 + 1 < h as i64 && recv[l.1 as usize * w + col(l.0)] < 0 { recv[l.1 as usize * w + col(l.0)] = ((l.1 + 1) as usize * w + col(l.0 + i64::from(*corner))) as i32; } }
                let halves = vec![half; polys.len()];
                let s = lake.then_some(surface.as_slice());
                let was = f.clone();
                let cut = if graded {
                    let (order, flow) = (vec![5i16; w * h], vec![5e4f32; w * h]);
                    carve_graded_network(&mut f, w, h, true, wraps, &polys, &halves, &recv, s, 0.42, &RiverGrade { order: &order, flow: &flow, cell_km: 1.0, unit_m: 9000.0 })
                } else { carve_channel_network(&mut f, w, h, true, wraps, &polys, &halves, &recv, s, 0.42, 0.004) };
                let back = |v: &[f32]| -> Vec<u32> { (0..w * h).map(|i| v[i / w * w + col((i % w) as i64)].to_bits()).collect() };
                let mut times = vec![0f32; w * h];
                for &i in &cut { times[i] += 1.0 }
                let up = (0..w * h).filter(|&i| f[i] > was[i]).count();
                (back(&f), back(&times), cut.len(), up)
            };
            let (a, b, old) = (go(0, true), go(24, true), go(0, false));
            let diff = |p: &[u32], q: &[u32]| p.iter().zip(q).filter(|(p, q)| p != q).count();
            println!("RIVER|{name}|{}|half width {half}|cut {} times, inland {}|cells unlike inland {}|cells cut another number of times {}|raised {}|control, cut off at the line: unlike {}", if graded { "by discharge" } else { "fixed fall" }, a.2, b.2, diff(&a.0, &b.0), diff(&a.1, &b.1), a.3, diff(&old.0, &b.0));
        } }
    }
    // A planet narrower than the valley: how low the ground goes against the same river on a wide map, and whether anything goes below the bed.
    for w in [4usize, 6, 8, 12, 16, 24] { for half in [3.0f64, 5.0, 9.0] {
        let run = |w: usize| {
            let mut f: Vec<f32> = (0..w * h).map(|i| 0.9 - 0.005 * (i / w) as f32).collect();
            let polys = [(2..38).map(|y| (w as f64 / 2.0 + 0.5, y as f64 + 0.5)).collect::<Vec<_>>()];
            let recv: Vec<i32> = (0..w * h).map(|i| if i % w == w / 2 && i / w < 37 { (i + w) as i32 } else { -1 }).collect();
            carve_channel_network(&mut f, w, h, true, true, &polys, &[half], &recv, None, 0.42, 0.004);
            f
        };
        let (n, wide) = (run(w), run(96));
        let (mut worst, mut below) = (0f32, 0);
        for y in 5..35 { let bed = n[y * w + w / 2]; for x in 0..w { worst = worst.max(wide[y * 96 + 48 + x - w / 2] - n[y * w + x]); below += usize::from(n[y * w + x] < bed); } }
        println!("NARROW|{w} columns round|half width {half}|more than once in one disc {}|deepest extra cut {worst:.4} of a bed about 0.08 below the ground|cells below the bed {below}", 2 * half as usize >= w);
    } }
}

/// **Turned planets** (the owner's question): the app's own planets made with the switch `LCV_FIT` (0 off, 1 on), turned by "Center landmasses"; every cell asked for its volcano
/// by the rule of before and by the new one. `TURN|n|..`; `LCV_AGED=1` with volcano ageing.
#[test]
#[ignore = "a measurement"]
fn turned() {
    let gw = env("LCV_GW", 1024);
    let (fit, aged) = (env("LCV_FIT", 0) == 1, env("LCV_AGED", 0) == 1);
    let mut t = [0usize; 24];
    for n in env("LCV_FROM", 0)..env("LCV_N", 50) {
        let mut p = planet(n, gw);
        p.volc.age_weathering = aged;
        if let Some(c) = std::env::var("LCV_COUNT").ok() { p.volc.count = c.parse().unwrap() }
        if let Some(k) = std::env::var("LCV_KM").ok() { p.map_width_km = k.parse().unwrap(); cartalith_engine::resolve_peak(&mut p) }
        let gh = p.gh;
        let mut ws = made(&p, fit);
        let Some(v0) = ws.volcanoes.clone() else { println!("TURN|{n}|no volcanoes"); continue };
        let count = |v: &[PlacedEdifice], marks: &[f32], field: &[f32], sea: f64| {
            let (old, new) = (VolcanoIndex::new(v, gw, gh), index(v, marks, gw, gh));
            let (mut other, mut land) = (0, 0);
            for i in 0..gw * gh {
                let q = ((i % gw) as f64, (i / gw) as f64);
                if old.winner_at(q.0, q.1).map(|h| h.index) != new.winner_at(q.0, q.1).map(|h| h.index) { other += 1; land += usize::from(f64::from(field[i]) >= sea) }
            }
            (v.iter().filter(|e| over(e, gw)).count(), v.iter().filter(|e| over(e, gw) && va::stands_over_the_line(e, marks, gw)).count(), other, land)
        };
        let made_ = count(&v0, &ws.volcanic_field, &ws.field, ws.sea_level);
        let kept0 = v0.iter().filter(|e| !over(e, gw)).count();
        let small: Vec<String> = v0.iter().filter(|e| over(e, gw)).map(|e| format!("{:?} r {:.1} {}", e.kind, e.r, va::stands_over_the_line(e, &ws.volcanic_field, gw))).collect();
        let r = cartalith_engine::center::center_landmasses(&mut ws, gw, gh, true).unwrap();
        let v1 = ws.volcanoes.clone();
        let v1 = v1.as_ref().map_or(&[][..], |v| v.as_slice());
        let after = count(v1, &ws.volcanic_field, &ws.field, ws.sea_level);
        let kinds: Vec<String> = v1.iter().filter(|e| over(e, gw)).map(|e| format!("{:?} r {:.1} centre {} {}", e.kind, e.r, if f64::from(ws.field[e.cy as usize * gw + (e.cx as usize).min(gw - 1)]) >= ws.sea_level { "on land" } else { "under water" }, va::stands_over_the_line(e, &ws.volcanic_field, gw))).collect();
        println!("TURN|{n}|turned by {}|volcanoes {}|as made: over the line {}, whole {}, cells with another volcano {} ({} on land) {small:?}|kept by the turn {} (before: {kept0})|turned: over the line {}, whole {}, cells with another volcano {} ({} on land) {kinds:?}", r.offset, v0.len(), made_.0, made_.1, made_.2, made_.3, v1.len(), after.0, after.1, after.2, after.3);
        for (k, q) in [1, usize::from(r.offset != 0), v0.len(), made_.0, made_.1, made_.2, made_.3, v1.len(), kept0, usize::from(after.1 > 0), after.0, after.1, after.2, after.3, usize::from(after.3 > 0)].into_iter().enumerate() { t[k] += q }
        // Reopened: the same answers from the file.
        if n % 10 == 0 {
            let back = crate::project_bridge::save_and_reopen_for_tests(&p, &ws, None).ws.expect("reopens");
            let b = count(back.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()), &back.volcanic_field, &back.field, back.sea_level);
            assert_eq!(b, after, "planet {n} reopened");
            t[20] += 1;
        }
    }
    println!("TURNSUM|gw {gw} fit {fit} aged {aged}|planets {} turned {}|volcanoes {}|as made: over the line {}, whole {}, cells with another volcano {} ({} on land)|kept {} (before {})|turned: planets with a whole one {}, over the line {}, whole {}, cells with another volcano {} ({} on land), planets with such a cell on land {}|reopened alike {}", t[0], t[1], t[2], t[3], t[4], t[5], t[6], t[7], t[8], t[9], t[10], t[11], t[12], t[13], t[14], t[20]);
}

/// **A planet narrower than a valley**, through the whole engine: switch off, on, and on with each column visited once a disc (`LCV_ONCE`, a scratch patch).
#[test]
#[ignore = "a measurement"]
fn tiny() {
    for km in [300.0, 100.0, 60.0, 20.0, 5.0] { for causal in [false, true] { for n in 0..3 {
        let mut p = planet(3 * n, env("LCV_GW", 512));
        (p.map_width_km, p.causal_tail) = (km, causal);
        cartalith_engine::resolve_peak(&mut p);
        let t = std::time::Instant::now();
        let off = made(&p, false);
        let (t_off, t) = (t.elapsed().as_secs_f64(), std::time::Instant::now());
        let on = made(&p, true);
        let t_on = t.elapsed().as_secs_f64();
        // SAFETY: as in `rank`.
        unsafe { std::env::set_var("LCV_ONCE", "1") }
        let once = made(&p, true);
        unsafe { std::env::remove_var("LCV_ONCE") }
        let m = p.peak_m / (1.0 - on.sea_level);
        let d = |a: &WorldState, b: &WorldState| { let v: Vec<f64> = a.field.iter().zip(b.field.iter()).map(|(x, y)| f64::from(x - y).abs() * m).collect(); (v.iter().cloned().fold(0f64, f64::max), v.iter().filter(|&&v| v > 1.0).count()) };
        let (x, y) = (d(&on, &once), d(&on, &off));
        println!("TINY|{km} km|causal {causal}|{n}|whole generation {t_off:.1} s off, {t_on:.1} s on|on against once a disc: at most {:.1} m, {} cells over 1 m|on against off: at most {:.1} m, {} cells over 1 m|not finite {}", x.0, x.1, y.0, y.1, on.field.iter().filter(|v| !v.is_finite()).count());
    } } }
}

/// Switch on: the volcanoes at the edge that are not taken for whole ones. How many cells beyond the edge would they have, and which of them carry no mark?
#[test]
#[ignore = "a measurement"]
fn touching() {
    let gw = 512usize;
    for aged in [false, true] {
        let mut t = std::collections::BTreeMap::<String, [usize; 4]>::new();
        for n in 0..env("LCV_N", 50) {
            let mut p = planet(n, gw);
            (p.volc.age_weathering, p.volc.count, p.map_width_km) = (aged, 60, 800.0);
            cartalith_engine::resolve_peak(&mut p);
            let ws = made(&p, true);
            for e in ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| over(e, gw)) {
                let (mut far, mut bare) = (0, 0);
                for y in 0..p.gh { for x in 0..gw {
                    let at = if e.cx > 256.0 { x as f64 + 512.0 } else { x as f64 - 512.0 };
                    let d = (at - e.cx).hypot(y as f64 - e.cy) / e.r;
                    if va::owner_value(e, d) > 0.0 && d <= 1.0 { far += 1; bare += usize::from(f64::from(ws.volcanic_field[y * gw + x]) < va::owner_value(e, d) - 1e-6) }
                } }
                let q = t.entry(format!("{:?} whole {}", e.kind, va::stands_over_the_line(e, &ws.volcanic_field, gw))).or_default();
                (q[0], q[1], q[2], q[3]) = (q[0] + 1, q[1] + usize::from(far > 0), q[2] + far, q[3] + bare);
            }
        }
        for (k, q) in t { println!("TOUCH|aged {aged}|{k}|{} volcanoes, {} with cells beyond the edge, {} such cells, {} of them below its mark", q[0], q[1], q[2], q[3]); }
    }
}
