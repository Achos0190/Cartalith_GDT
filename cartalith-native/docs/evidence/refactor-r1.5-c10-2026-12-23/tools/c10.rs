//! C-10's measure: worlds with the continents' cover off (`today`) and on (`cover`). Prints `T|world|arm|name|value`; `bars.py` reads it.
//! Not part of the build: `wire.py` puts it into the library's tests, with `cover::KEPT`, what S14 saw, and `cover::knob`, the fitted constants by env.
//! C10_WORLDS=names, C10_GW=width, C10_LAND=1 the land's counters (both arms), C10_CIV=1 the towns, C10_SAME=1 the same ground drawn finer.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::cover::{self, KEPT};
use cartalith_terrain::geology::Rock;

/// Name, seed, km, World Structure, planet, latitudes.
type W = (&'static str, i32, f64, bool, bool, Option<(f64, f64)>);
const WORLDS: [W; 29] = [
    ("P1", 777, 40_075.0, true, true, None),
    ("P2", 24601, 40_075.0, true, true, None),
    ("P3", 5150, 40_075.0, true, true, None),
    ("P4", 31415, 40_075.0, true, true, None),
    ("P5", 8675, 40_075.0, true, true, None),
    ("P6", 90210, 40_075.0, true, true, None),
    ("R1", 4242, 150.0, false, false, None),
    ("R2", 606, 150.0, true, false, None),
    ("R3", 1999, 400.0, false, false, None),
    ("R4", 12345, 800.0, false, false, None),
    ("R5", 24601, 800.0, true, false, None),
    ("R6", 810_621, 800.0, true, false, Some((85.0, 65.0))),
    ("R7", 90210, 1600.0, false, false, None),
    ("R8", 31337, 1600.0, true, false, None),
    ("R9", 555, 3200.0, true, false, None),
    ("R10", 71_077_345, 3200.0, true, false, None),
    // More for the land's sweep.
    ("S1", 2, 800.0, true, false, None),
    ("S2", 3, 800.0, true, false, Some((25.0, 5.0))),
    ("S3", 4, 1600.0, true, false, Some((20.0, -10.0))),
    ("S4", 5, 3200.0, true, false, Some((10.0, -15.0))),
    ("S5", 6, 400.0, true, false, None),
    ("S6", 7, 800.0, false, false, Some((30.0, 20.0))),
    ("S7", 8, 6400.0, true, false, None),
    ("S8", 9, 40_075.0, true, true, None),
    ("S9", 10, 40_075.0, false, true, None),
    ("S10", 11, 150.0, true, false, Some((28.0, 26.0))),
    // The checker's maps with arches of note (its x810621 is R6).
    ("V1", 4123, 1600.0, true, false, Some((5.0, -10.0))),
    ("V2", 4796, 3200.0, true, false, None),
    ("V3", 5477, 6400.0, true, false, None),
];
fn env(k: &str) -> Option<String> { std::env::var(k).ok().filter(|v| !v.is_empty()) }

fn params_of(w: &W, on: bool) -> WorldParams {
    let gw = env("C10_GW").map_or(2048, |v| v.parse().unwrap());
    let mut p = with_call_args(params::defaults(), w.1, w.2, gw, reference_grid_h(gw, w.4));
    (p.world, p.use_gpu, p.geology_cover) = (w.4, false, on);
    if w.3 {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some(l) = w.5 { (p.climate.lat_n, p.climate.lat_s) = l; }
    p.seam_fit = env("C10_SEAM").is_some();
    // The land's own blur is a radius in cells; C10_BLUR=0.5 gives a map of 1 024 the blur one of 2 048 has in km (as `preview_params` does).
    if let Some(b) = env("C10_BLUR") { p.tect.blur_r *= b.parse::<f64>().unwrap(); }
    p.rebound_lifts_beds = env("C10_BEDS").is_some();
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn nb(i: usize, w: usize, h: usize, wrap: bool, diag: bool) -> impl Iterator<Item = usize> {
    let (x, y, w, h) = ((i % w) as i64, (i / w) as i64, w as i64, h as i64);
    (0..9).filter_map(move |k| {
        let (dx, dy) = (k % 3 - 1, k / 3 - 1);
        if (dx, dy) == (0, 0) || (!diag && dx != 0 && dy != 0) { return None; }
        let nx = if wrap { (x + dx).rem_euclid(w) } else { x + dx };
        (nx >= 0 && nx < w && y + dy >= 0 && y + dy < h).then(|| ((y + dy) * w + nx) as usize)
    })
}
fn comps(on: &[bool], w: usize, h: usize, wrap: bool) -> Vec<Vec<usize>> {
    let (mut seen, mut out) = (vec![false; w * h], vec![]);
    for s in 0..w * h {
        if !on[s] || seen[s] { continue; }
        seen[s] = true;
        let (mut c, mut k) = (vec![s], 0);
        while k < c.len() {
            for j in nb(c[k], w, h, wrap, false).collect::<Vec<_>>() { if on[j] && !seen[j] { seen[j] = true; c.push(j); } }
            k += 1;
        }
        out.push(c);
    }
    out
}
fn filled(ws: &WorldState, w: usize, h: usize, wrap: bool) -> Vec<f32> {
    let (f, mut out, mut heap) = (&ws.field, vec![f32::NAN; w * h], std::collections::BinaryHeap::new());
    let key = |v: f32| std::cmp::Reverse((f64::from(v) * 1e9) as i64);
    for i in 0..w * h {
        if f64::from(f[i]) <= ws.sea_level || i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1)) { out[i] = f[i]; heap.push((key(f[i]), i)); }
    }
    while let Some((_, i)) = heap.pop() { for j in nb(i, w, h, wrap, false) { if out[j].is_nan() { out[j] = f[j].max(out[i]); heap.push((key(out[j]), j)); } } }
    out
}
fn pct(v: &mut [f64], q: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * q) as usize] }

/// A share table: what of the area of `cells` each group is. granite, gneiss, schist, basalt, andesite and tuff, limestone, sandstone, shale and loose.
fn shares(cells: &[usize], rock: &[u8], area: &dyn Fn(usize) -> f64) -> (f64, [f64; 8]) {
    let mut s = [0.0; 8];
    for &i in cells {
        let g = match Rock::from_u8(rock[i]).unwrap() {
            Rock::Granite => 0, Rock::Gneiss => 1, Rock::Schist => 2, Rock::PlateauBasalt | Rock::OceanicBasalt => 3, Rock::Andesite | Rock::Tuff => 4,
            Rock::Limestone => 5, Rock::Sandstone => 6, Rock::Shale | Rock::Unconsolidated => 7,
        };
        s[g] += area(i);
    }
    let t: f64 = s.iter().sum();
    (t, s.map(|v| 100.0 * v / t.max(1e-9)))
}

#[test]
#[ignore]
fn c10() {
    let only = env("C10_WORLDS");
    for w in &WORLDS {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|n| n == w.0)) { continue; }
        let arms: &[bool] = if env("C10_LAND").is_some() || env("C10_CIV").is_some() { &[false, true] } else if env("C10_OFF").is_some() { &[false] } else { &[true] };
        let mut slopes: Vec<(Vec<f32>, Vec<u8>)> = vec![];
        let mut before: Option<(std::sync::Arc<Vec<f32>>, f64)> = None;
        for &on in arms {
            let p = params_of(w, on);
            *KEPT.lock().unwrap() = None;
            let ws = generate_terrain(&p);
            let kept = KEPT.lock().unwrap().take();
            let (gw, gh, sea, arm) = (p.gw, p.gh, ws.sea_level, if on { "cover" } else { "today" });
            let say = |k: &str, v: String| println!("T|{}|{arm}|{k}|{v}", w.0);
            let mpu = p.peak_m / (1.0 - sea);
            let area = |i: usize| if p.world { cartalith_jsmath::js_cos((90.0 - (i / gw) as f64 / (gh - 1) as f64 * 180.0).to_radians()) } else { 1.0 };
            let h = |i: usize| (f64::from(ws.field[i]) - sea) * mpu;
            let land: Vec<usize> = (0..gw * gh).filter(|&i| h(i) >= 0.0).collect();
            let col = ws.geology.column().expect("a column");
            let r = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, p.peak_m) as f32;
            let rock: Vec<u8> = (0..gw * gh).map(|i| col.exposed(i, ws.field[i], r).unwrap() as u8).collect();
            let table = |k: &str, cells: &[usize]| { let (t, s) = shares(cells, &rock, &area); say(k, format!("{t:.0} {}", s.map(|v| format!("{v:.1}")).join(" "))); };
            table("all", &land);
            let of = |f: &dyn Fn(usize) -> bool| land.iter().copied().filter(|&i| f(i)).collect::<Vec<_>>();
            table("under200", &of(&|i| h(i) < 200.0));
            table("under500", &of(&|i| h(i) < 500.0));
            table("over1500", &of(&|i| h(i) > 1500.0));
            let odd = land.iter().filter(|&&i| nb(i, gw, gh, p.world, true).filter(|&j| h(j) >= 0.0 && rock[j] == rock[i]).count() < 3 && nb(i, gw, gh, p.world, true).filter(|&j| h(j) >= 0.0).count() >= 5).count();
            say("speckle", format!("{:.2}", 100.0 * odd as f64 / land.len() as f64));
            if let Some(k) = &kept {
                let z = |i: usize| k.zone.as_ref().map_or(zone::NONE, |z| z[i]);
                let cr = |i: usize| f64::from(ws.crust_field[i]) >= 0.0;
                table("core", &of(&|i| z(i) == zone::CORE));
                table("fold", &of(&|i| [zone::FOLD_BELT, zone::INTERNAL, zone::RETRO, zone::FORELAND_BASIN].contains(&z(i))));
                table("plateau", &of(&|i| z(i) == zone::PLATEAU));
                table("arches", &of(&|i| z(i) == zone::BASEMENT_ARCHES));
                table("forearc", &of(&|i| [zone::FOREARC, zone::TRENCH].contains(&z(i))));
                for (n, lo, hi) in [("old", 0.5, 2.0), ("young", -1.0, 0.5)] {
                    let a = |i: usize| z(i) == zone::NONE && k.covers[i] && cr(i) && f64::from(k.cover.old[i]) >= lo && f64::from(k.cover.old[i]) < hi;
                    table(&format!("{n}_all"), &of(&a));
                    table(&format!("{n}_under500"), &of(&|i| a(i) && h(i) < 500.0));
                    table(&format!("{n}_over1500"), &of(&|i| a(i) && h(i) > 1500.0));
                }
                // The full stack at the finished land against the two beds kept: only where the cover made the rock.
                let mut third = [0usize; 2];
                for &i in &land {
                    if !k.covers[i] { continue; }
                    third[0] += 1;
                    let deep = f64::from(k.depth[i]) + (f64::from(k.field[i]) - f64::from(ws.field[i])) * mpu;
                    third[1] += usize::from(k.cover.rock_at(i, deep.max(0.0)).0 as u8 != rock[i]);
                }
                say("third_bed", format!("{:.2} % of the land ({} of {} covered cells)", 100.0 * third[1] as f64 / land.len() as f64, third[1], third[0]));
                let mut t: Vec<f64> = land.iter().filter(|&&i| cr(i)).map(|&i| f64::from(k.cover.thick_m[i])).collect();
                say("thick_m", format!("p10 {:.0} p50 {:.0} p90 {:.0}; none {:.1} %", pct(&mut t, 0.1), pct(&mut t, 0.5), pct(&mut t, 0.9), 100.0 * t.iter().filter(|v| **v <= 0.0).count() as f64 / t.len() as f64));
                if env("C10_SAME").is_some() && p.world { same_ground(w.0, k, &p, sea); }
                if env("C10_HALF").is_some() { half_grid(w.0, k, &p, sea); }
            }
            if p.world {
                // The date line against every other pair of neighbouring columns.
                let pair = |x: usize| { let x2 = (x + 1) % gw; let (mut d, mut n, mut s) = (0, 0, 0.0); for y in 0..gh { let (a, b) = (y * gw + x, y * gw + x2); if h(a) >= 0.0 && h(b) >= 0.0 { n += 1; d += usize::from(rock[a] != rock[b]); s += (h(a) - h(b)).abs(); } } (100.0 * d as f64 / (n as f64).max(1.0), s / (n as f64).max(1.0), n) };
                let mut o: Vec<(f64, f64, usize)> = (0..gw - 1).map(pair).filter(|v| v.2 >= 20).collect();
                let line = pair(gw - 1);
                let (mut e, mut s): (Vec<f64>, Vec<f64>) = o.drain(..).map(|v| (v.0, v.1)).unzip();
                say("seam", format!("edges {:.1} % of {} rows, columns p50 {:.1} p99 {:.1} max {:.1}; step {:.1} m, columns p50 {:.1} p99 {:.1} max {:.1}", line.0, line.2, pct(&mut e, 0.5), pct(&mut e, 0.99), pct(&mut e, 1.0), line.1, pct(&mut s, 0.5), pct(&mut s, 0.99), pct(&mut s, 1.0)));
            }
            if env("C10_LAND").is_some() {
                let mut hs: Vec<f64> = land.iter().map(|&i| h(i)).collect();
                let cell_m = p.map_width_km * 1000.0 / gw as f64;
                let mut sl: Vec<f64> = land.iter().map(|&i| nb(i, gw, gh, p.world, false).map(|j| (h(i) - h(j)).abs() / cell_m).fold(0.0, f64::max)).collect();
                let wb = render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, sea, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification;
                let lakes = comps(&wb.iter().map(|&c| c == 2).collect::<Vec<_>>(), gw, gh, p.world);
                let fill = filled(&ws, gw, gh, p.world);
                let hollow = comps(&(0..gw * gh).map(|i| (f64::from(fill[i]) - f64::from(ws.field[i])) * mpu > 20.0).collect::<Vec<_>>(), gw, gh, p.world);
                let ch = ws.channels.as_ref().unwrap();
                let rivers: Vec<usize> = (0..gw * gh).filter(|&i| ch.chan[i] != 0).collect();
                let dry = rivers.iter().filter(|&&i| { let r = ch.recv[i]; (r < 0 || ch.chan[r as usize] == 0 && h(r as usize) >= 0.0 && wb[r as usize] == 0) && wb[i] == 0 && h(i) >= 0.0 && i / gw > 0 && i / gw < gh - 1 && (p.world || i % gw > 0 && i % gw < gw - 1) }).count();
                say("land", format!("{} {:016x} {:.1} {:.1} {:.5} {:.5} {} {} {} {} {} {} {}", land.len(), sea.to_bits(), pct(&mut hs, 0.5), pct(&mut hs, 0.9), pct(&mut sl, 0.5), pct(&mut sl, 0.95), lakes.len(), lakes.iter().map(Vec::len).sum::<usize>(), lakes.iter().filter(|c| c.len() <= 3).count(), hollow.len(), rivers.len(), rivers.iter().filter(|&&i| h(i) < 0.0).count(), dry));
                // Dry valleys and karst: river cells per 1 000 land cells on limestone and on the other sediments, limestone's share, hollows over 20 m on limestone.
                let on = |l: bool| { let c: Vec<usize> = land.iter().copied().filter(|&i| (rock[i] == Rock::Limestone as u8) == l && [Rock::Limestone, Rock::Sandstone, Rock::Shale].iter().any(|q| rock[i] == *q as u8)).collect(); 1000.0 * c.iter().filter(|&&i| ch.chan[i] != 0).count() as f64 / (c.len() as f64).max(1.0) };
                let karst = hollow.iter().filter(|c| c.iter().filter(|&&i| rock[i] == Rock::Limestone as u8).count() * 2 > c.len()).count();
                say("karst", format!("rivers per 1000 land cells: limestone {:.1}, other sediments {:.1}; hollows on limestone {karst}", on(true), on(false)));
                // The land's slope by part, for "which land loses it": the slope of every land cell, kept for the other arm.
                slopes.push(((0..gw * gh).map(|i| if h(i) >= 0.0 { nb(i, gw, gh, p.world, false).map(|j| (h(i) - h(j)).abs() / cell_m).fold(0.0, f64::max) as f32 } else { f32::NAN }).collect::<Vec<f32>>(), rock.clone()));
                match &before {
                    None => before = Some((ws.field.clone(), sea)),
                    Some(b) => {
                        let d = |i: usize| (f64::from(ws.field[i]) - f64::from(b.0[i])).abs() * mpu;
                        let z = kept.as_ref().and_then(|k| k.zone.clone()).unwrap_or_default();
                        let belt: Vec<usize> = (0..z.len()).filter(|&i| z[i] != zone::NONE && h(i) >= 0.0).collect();
                        // The arches' highest hundredth of today: how far the belt lifted it, its cover, how deep it was worn, the belt's cut, and the rock the erosion began on.
                        if let Some(k) = kept.as_ref().filter(|k| !k.lift.is_empty()) {
                            let was = |i: usize| (f64::from(b.0[i]) - b.1) * p.peak_m / (1.0 - b.1);
                            let mut a: Vec<usize> = (0..z.len()).filter(|&i| z[i] == zone::BASEMENT_ARCHES && was(i) > 0.0).collect();
                            a.sort_by(|&i, &j| was(j).total_cmp(&was(i)));
                            for (name, c) in [("top", &a[..a.len() / 100]), ("all", &a[..])] {
                                if c.is_empty() { continue; }
                                let q = |g: &dyn Fn(usize) -> f64| { let mut v: Vec<f64> = c.iter().map(|&i| g(i)).collect(); format!("{:.0} {:.0} {:.0}", pct(&mut v, 0.1), pct(&mut v, 0.5), pct(&mut v, 0.9)) };
                                let mut n = std::collections::BTreeMap::new();
                                for &i in c.iter() { *n.entry(format!("{:?}", k.cover.rock_at(i, k.cover.deep_m(i, 0.0)).0)).or_insert(0usize) += 1; }
                                say(&format!("arch_{name}"), format!("{} cells, {:.0} % on the belt's own beds; p10 p50 p90 of: ground under the belt {}, sheets {}, today {}, new {}, lift {}, cover {}, worn {}, cut {}; began on {n:?}; the highest at {},{}", c.len(), 100.0 * c.iter().filter(|&&i| !k.covers[i]).count() as f64 / c.len() as f64, q(&|i| f64::from(cover::BARE.lock().unwrap()[i])), q(&|i| f64::from(cover::SHEET.lock().unwrap()[i])), q(&was), q(&h), q(&|i| f64::from(k.lift[i])), q(&|i| f64::from(k.cover.thick_m[i])), q(&|i| f64::from(k.cover.depth_m[i])), q(&|i| f64::from(k.depth[i]) - k.cover.deep_m(i, 0.0)), a[0] % gw, a[0] / gw));
                            }
                        }
                        // Each zone of the belts, today > cover: height at the middle and the 90th percentile, relief in a 3 x 3 (all metres).
                        let old = |i: usize| (f64::from(b.0[i]) - b.1) * p.peak_m / (1.0 - b.1);
                        for (q, n) in ["none", "foreland", "fold", "arches", "core", "plateau", "retro", "forearc", "trench", "internal"].iter().enumerate().skip(1) {
                            let c: Vec<usize> = (0..z.len()).filter(|&i| usize::from(z[i]) == q && h(i) >= 0.0).collect();
                            if c.len() < 200 { continue; }
                            let at = |g: &dyn Fn(usize) -> f64, s: f64| pct(&mut c.iter().map(|&i| g(i)).collect::<Vec<_>>(), s);
                            let rel = |g: &dyn Fn(usize) -> f64, i: usize| { let v = nb(i, gw, gh, p.world, true).map(g).fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x), a.1.max(x))); v.1.max(g(i)) - v.0.min(g(i)) };
                            say(&format!("zone_{n}"), format!("{} {:.1} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0}", c.len(), 100.0 * c.iter().filter(|&&i| d(i) > 10.0).count() as f64 / c.len() as f64, at(&old, 0.5), at(&h, 0.5), at(&old, 0.9), at(&h, 0.9), at(&|i| rel(&old, i), 0.5), at(&|i| rel(&h, i), 0.5), at(&old, 0.99), at(&h, 0.99)));
                        }
                        // Median slope today and with the cover on the land both have, by part: the belts' zones, then the land outside them by the rock that
                        // lies open now, each with its share of the land and what the runoff and the valley width read (soft and thirsty beds against granite).
                        let k = kept.as_ref().unwrap();
                        let zn = |i: usize| k.zone.as_ref().map_or(zone::NONE, |z| z[i]);
                        let margin = |i: usize| !k.covers[i];
                        let kind = |i: usize| match Rock::from_u8(rock[i]).unwrap() { Rock::Limestone => 0, Rock::Sandstone => 1, Rock::Shale => 2, _ => 3 };
                        type Part<'a> = (&'a str, &'a dyn Fn(usize) -> bool);
                        let parts: [Part; 9] = [("all land", &|_| true), ("belts, all zones", &|i| zn(i) != zone::NONE),
                            ("  folds, cores, plateaus, basins", &|i| ![zone::NONE, zone::BASEMENT_ARCHES, zone::FOREARC, zone::TRENCH].contains(&zn(i))), ("  basement arches", &|i| zn(i) == zone::BASEMENT_ARCHES),
                            ("  forearc and trench", &|i| [zone::FOREARC, zone::TRENCH].contains(&zn(i))), ("inside, limestone", &|i| zn(i) == zone::NONE && !margin(i) && kind(i) == 0),
                            ("inside, sandstone", &|i| zn(i) == zone::NONE && !margin(i) && kind(i) == 1), ("inside, shale or basement", &|i| zn(i) == zone::NONE && !margin(i) && kind(i) >= 2), ("a margin's rock, volcanoes", &|i| zn(i) == zone::NONE && margin(i))];
                        for (n, on) in parts {
                            let c: Vec<usize> = (0..gw * gh).filter(|&i| slopes[0].0[i] >= 0.0 && slopes[1].0[i] >= 0.0 && on(i)).collect();
                            if c.is_empty() { continue; }
                            let at = |q: usize| pct(&mut c.iter().map(|&i| f64::from(slopes[q].0[i])).collect::<Vec<_>>(), 0.5);
                            say(&format!("slope_{n}"), format!("{} {:.6} {:.6}", c.len(), at(0), at(1)));
                        }
                        let moved = |cells: &[usize], m: f64| 100.0 * cells.iter().filter(|&&i| d(i) > m).count() as f64 / (cells.len() as f64).max(1.0);
                        say("moved", format!("land by over 1 m {:.2} %, 10 m {:.2} %, 50 m {:.2} %; belts by over 10 m {:.2} %, 50 m {:.2} % of {}; coast cells {}", moved(&land, 1.0), moved(&land, 10.0), moved(&land, 50.0), moved(&belt, 10.0), moved(&belt, 50.0), belt.len(), (0..gw * gh).filter(|&i| (f64::from(ws.field[i]) >= sea) != (f64::from(b.0[i]) >= b.1)).count()));
                    }
                }
            }
        }
    }
}

/// Does the cover's rule count cells? The rule alone on this world's ground, on its own grid and on every second cell of it: the crystalline share of
/// the land, and how often the two name one rock.
fn half_grid(name: &str, k: &cover::Kept, p: &WorldParams, sea: f64) {
    let rocks = |f: usize| -> (Vec<Rock>, Vec<bool>) {
        let (w, h) = (p.gw / f, p.gh / f);
        let at = |i: usize| (i / w * f) * p.gw + i % w * f;
        let ground: Vec<f32> = (0..w * h).map(|i| k.ground[at(i)]).collect();
        let zone: Option<Vec<u8>> = k.zone.as_ref().map(|z| (0..w * h).map(|i| z[at(i)]).collect());
        // Cell `x` of the coarse grid is cell `x f` of the fine one: the frame's first centre stays where it was.
        let cell_km = k.frame.cell_km * f as f64;
        let shift = 0.5 * (k.frame.cell_km - cell_km);
        let frame = cartalith_terrain::planet_window::PlanetFrame { x0_km: k.frame.x0_km + shift, y0_km: k.frame.y0_km + shift, cell_km };
        let plates: Vec<cartalith_terrain::Plate> = k.plates.iter().map(|pl| cartalith_terrain::Plate { x: pl.x / f as f64, y: pl.y / f as f64, ..*pl }).collect();
        let lat: Vec<f64> = (0..h).map(|y| if p.world { 90.0 - (y * f) as f64 / (p.gh - 1) as f64 * 180.0 } else { p.climate.lat_n + (p.climate.lat_s - p.climate.lat_n) * (y * f) as f64 / (p.gh - 1) as f64 }).collect();
        let mut c = cover::lay(&cover::CoverInputs { gw: w, gh: h, world: p.world, seed: p.tect.seed, frame, row_lat_deg: &lat, plates: &plates });
        let lift: Vec<f32> = if k.lift.is_empty() { vec![] } else { (0..w * h).map(|i| k.lift[at(i)]).collect() };
        c.set_depth(&cover::Ground { field: &ground, sea, m_per_unit: k.mpu, zone: zone.as_deref(), lift_m: &lift });
        ((0..w * h).map(|i| c.rock_at(i, c.deep_m(i, 0.0)).0).collect(), ground.iter().map(|&g| f64::from(g) >= sea).collect())
    };
    let (fine, coarse) = (rocks(1), rocks(2));
    let share = |(r, l): &(Vec<Rock>, Vec<bool>)| { let n = l.iter().filter(|&&b| b).count(); 100.0 * r.iter().zip(l).filter(|(r, l)| **l && matches!(r, Rock::Granite | Rock::Gneiss | Rock::Schist)).count() as f64 / n as f64 };
    let w = p.gw / 2;
    let land: Vec<usize> = (0..coarse.1.len()).filter(|&i| coarse.1[i]).collect();
    let same = land.iter().filter(|&&i| coarse.0[i] == fine.0[i / w * 2 * p.gw + i % w * 2]).count();
    println!("T|{name}|cover|half_grid|crystalline {:.2} % on {} cells, {:.2} % on {}; the same rock on {:.2} % of the land", share(&fine), p.gw, share(&coarse), w, 100.0 * same as f64 / land.len() as f64);
}

/// Bar 4: a window of the planet, its ground drawn eight times finer between the cells, against the planet's own cells.
fn same_ground(name: &str, k: &cover::Kept, p: &WorldParams, sea: f64) {
    let (gw, ww, hh, f) = (p.gw, 160usize, 100usize, 8usize);
    // The window with the most land, off the poles.
    let dry = |x0: usize, y0: usize| (0..hh * ww).step_by(7).filter(|c| f64::from(k.ground[(y0 + c / ww) * gw + x0 + c % ww]) >= sea).count();
    let (x0, y0) = (1..gw / 40 - 5).flat_map(|x| (4..p.gh / 40 - 6).map(move |y| (x * 40, y * 40))).filter(|&(x, y)| x + ww + 2 < gw && y + hh + 2 < p.gh).max_by_key(|&(x, y)| dry(x, y)).unwrap();
    let (fw, fh) = (ww * f, hh * f);
    let at = |fx: usize, fy: usize| (x0 as f64 + (fx as f64 + 0.5) / f as f64 - 0.5, y0 as f64 + (fy as f64 + 0.5) / f as f64 - 0.5);
    let near = |fx: usize, fy: usize| { let (x, y) = at(fx, fy); (y.round() as usize) * gw + x.round() as usize };
    let field: Vec<f32> = (0..fw * fh).map(|i| { let (x, y) = at(i % fw, i / fw); cartalith_terrain::bil_c(&k.ground, x, y, gw, p.gh, true) as f32 }).collect();
    let zone: Option<Vec<u8>> = k.zone.as_ref().map(|z| (0..fw * fh).map(|i| z[near(i % fw, i / fw)]).collect());
    let cell_km = k.frame.cell_km / f as f64;
    let frame = cartalith_terrain::planet_window::PlanetFrame { x0_km: k.frame.x0_km + x0 as f64 * k.frame.cell_km, y0_km: k.frame.y0_km + y0 as f64 * k.frame.cell_km, cell_km };
    let plates: Vec<cartalith_terrain::Plate> = k.plates.iter().map(|pl| {
        // The copy of the plate nearest the window, as a window's own plates are.
        let mut dx = pl.x - (x0 + ww / 2) as f64; dx -= (dx / gw as f64).round() * gw as f64;
        cartalith_terrain::Plate { x: (dx + (ww / 2) as f64 + 0.5) * f as f64 - 0.5, y: (pl.y - y0 as f64 + 0.5) * f as f64 - 0.5, ..*pl }
    }).collect();
    let row_lat: Vec<f64> = (0..fh).map(|y| 90.0 - at(0, y).1 / (p.gh - 1) as f64 * 180.0).collect();
    let mut c = cover::lay(&cover::CoverInputs { gw: fw, gh: fh, world: false, seed: p.tect.seed, frame, row_lat_deg: &row_lat, plates: &plates });
    c.set_depth(&cover::Ground { field: &field, sea, m_per_unit: k.mpu, zone: zone.as_deref(), lift_m: &[] });
    // All of it; that over 200 km from the window's edge (a region cannot smooth over ground it does not have); of that, away from any contact
    // of the planet's own cells (a coarse cell has one rock, where the fine map draws the line through it).
    let mut n = [[0usize; 2]; 3];
    let rock_at = |j: usize| k.cover.rock_at(j, k.cover.deep_m(j, 0.0)).0;
    let inner = 200.0 / cell_km;
    for i in 0..fw * fh {
        let j = near(i % fw, i / fw);
        if f64::from(field[i]) < sea || f64::from(k.ground[j]) < sea { continue; }
        let same = usize::from(c.rock_at(i, c.deep_m(i, 0.0)).0 == rock_at(j));
        let (fx, fy) = ((i % fw) as f64, (i / fw) as f64);
        let deep = fx.min(fy).min(fw as f64 - fx).min(fh as f64 - fy) > inner;
        let whole = nb(j, gw, p.gh, true, true).all(|q| rock_at(q) == rock_at(j));
        for (g, on) in [true, deep, deep && whole].into_iter().enumerate() { if on { n[g][0] += same; n[g][1] += 1; } }
    }
    let of = |g: usize| 100.0 * n[g][0] as f64 / n[g][1] as f64;
    println!("T|{name}|cover|same_ground|{:.1} % of {} land cells, {:.1} % over 200 km from the edge, {:.1} % there off a contact ({} cells); at {x0},{y0}", of(0), n[0][1], of(1), of(2), n[2][1]);
}
