//! C-9's counts (a throw-away test module, wired in by `wire.py`; asserts nothing): on 20 worlds of the app, with `collapse_below_sea` off and on, and with the
//! ice let through the same hold (`C9_ICE`, read by the scratch patch). `C9|` lines.
use cartalith_engine::WorldParams;
use std::collections::HashSet;
/// Tag, seed, km, archetype (`isl` is the island world of the C-5 lane).
pub const WORLDS: &[(&str, i32, f64, &str)] = &[
    ("arch24601", 24601, 800.0, "archipelago"), ("isl8", 8, 800.0, "isl"), ("m150", 4242, 150.0, "classic"), ("m400", 1999, 400.0, "classic"), ("m800", 246_371, 800.0, "classic"),
    ("w3200", 555, 3200.0, "earth"), ("a400", 11_003, 400.0, "archipelago"), ("a1600", 82_166, 1600.0, "archipelago"), ("e800", 66_352, 800.0, "earth"), ("e1600", 71_077, 1600.0, "earth"),
    ("s800", 74_259, 800.0, "supercontinent"), ("r800", 90_073, 800.0, "rift"), ("v800", 97_980, 800.0, "volcanic"), ("v1600", 58_445, 1600.0, "volcanic"),
    ("p9001", 9001, 40_075.0, "earth"), ("p1", 18_910, 40_075.0, "archipelago"), ("p2", 26_817, 40_075.0, "volcanic"), ("p3", 34_724, 40_075.0, "classic"), ("p4", 42_631, 40_075.0, "rift"), ("p800", 50_538, 2400.0, "volcanic"),
    // For the ice alone, beside the 20: maps at 66 to 74 degrees, where the snowline lies low.
    ("cold1", 90_073, 800.0, "rift"), ("cold2", 11_003, 400.0, "archipelago"), ("cold3", 71_077, 1600.0, "earth"),
];
pub fn world(seed: i32, km: f64, arche: &str, gw: usize, planet: bool) -> WorldParams {
    let mut p: WorldParams = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, planet));
    (p.world, p.use_gpu) = (planet, false);
    if arche != "classic" {
        p.world_structure = if arche == "isl" { cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 0.85, tectonic_energy: 0.25, ocean_depth: 0.85, hotspot_density: 1.0 } } else { crate::archetype_knobs_str(arche).unwrap() };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn med(v: &mut [f64]) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[v.len() / 2] }
#[test]
#[ignore]
fn c9() {
    let only = std::env::var("V_WORLDS").ok();
    let gw: usize = std::env::var("C9_GW").map_or(2048, |v| v.parse().unwrap());
    let ref_order = std::env::var("C9_REF").is_ok();
    for &(tag, seed, km, arche) in WORLDS {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|t| t == tag)) { continue; }
        let mut p = world(seed, km, arche, gw, tag.starts_with('p'));
        if tag.starts_with("cold") { (p.climate.lat_n, p.climate.lat_s) = (74.0, 66.0); }
        if ref_order { p.causal_tail = false; }
        let make = |on: bool, ice: bool| {
            let mut q = p.clone();
            q.collapse_below_sea = on;
            // SAFETY: one test on one thread.
            unsafe { if ice { std::env::set_var("C9_ICE", "1") } else { std::env::remove_var("C9_ICE") } }
            cartalith_engine::C9_SUNK.lock().unwrap().clear();
            cartalith_engine::C9_ICED.lock().unwrap().clear();
            let ws = cartalith_engine::generate_terrain(&q);
            let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, q.gw, q.gh, q.world, ws.sea_level, &q);
            let civ = crate::compute_civilisation(&ws, q.gw, q.gh, q.world, q.map_width_km, q.peak_m, q.river_density, &q.civ, &[], None, (&o, &w), None, q.lake_balance, q.lake_inflow_fill);
            let sunk = std::mem::take(&mut *cartalith_engine::C9_SUNK.lock().unwrap());
            let iced = std::mem::take(&mut *cartalith_engine::C9_ICED.lock().unwrap());
            (ws, civ, sunk, iced)
        };
        let (a, ca, sunk, iced) = make(false, false);
        let (w, h, sea) = (p.gw, p.gh, a.sea_level);
        let u = p.peak_m / (1.0 - sea);
        let m = |v: f32| (f64::from(v) - sea) * u;
        // The collapses: each sunk cell to the caldera it lies in.
        let vs = a.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        let of = |i: usize| vs.iter().enumerate().filter(|(_, e)| cartalith_terrain::volcano_kinds::is_caldera_cone(e) || e.kind == Some(cartalith_terrain::EdificeKind::Supervolcano)).map(|(k, e)| {
            let mut dx = ((i % w) as f64 - e.cx).abs(); if p.world { dx = dx.min(w as f64 - dx); }
            (dx.hypot((i / w) as f64 - e.cy) / e.r, k)
        }).min_by(|x, y| x.0.total_cmp(&y.0)).map(|x| x.1);
        let mut by: std::collections::BTreeMap<usize, Vec<(usize, f32, f32)>> = Default::default();
        for &(i, b, n) in &sunk { by.entry(of(i).unwrap_or(9999)).or_default().push((i, b, n)); }
        let mut dep: Vec<f64> = sunk.iter().map(|s| -m(s.2)).collect();
        let most = dep.iter().copied().fold(0.0, f64::max);
        let rim = sunk.iter().filter(|s| vs.iter().any(|e| { let mut dx = ((s.0 % w) as f64 - e.cx).abs(); if p.world { dx = dx.min(w as f64 - dx); } let t = dx.hypot((s.0 / w) as f64 - e.cy) / e.r; cartalith_terrain::volcano_kinds::is_caldera_cone(e) && t < 0.24 || e.kind == Some(cartalith_terrain::EdificeKind::Supervolcano) && t < 1.0 })).count();
        println!("C9|{tag}|calderas {}, below the sea {}|cells taken below {} (inside a rim {rim})|depth median {:.0} m, most {:.0}|with the ice: {} cells taken below, {:?}", vs.iter().filter(|e| cartalith_terrain::volcano_kinds::is_caldera_cone(e)).count(), by.len(), sunk.len(), med(&mut dep), most, iced.len(), { let mut d: Vec<f64> = iced.iter().map(|s| -m(s.2)).collect(); let x = d.iter().copied().fold(0.0, f64::max); (med(&mut d) as i64, x as i64) });
        for (on, ice) in [(true, false), (false, true)] {
            if (on && sunk.is_empty()) || (ice && iced.is_empty()) { continue; }
            let (b, cb, _, _) = make(on, ice);
            assert_eq!(a.sea_level, b.sea_level);
            let taken: HashSet<usize> = if ice { iced.iter().map(|s| s.0).collect() } else { sunk.iter().map(|s| s.0).collect() };
            let ch: Vec<usize> = (0..w * h).filter(|&i| a.field[i] != b.field[i]).collect();
            let out: Vec<usize> = ch.iter().copied().filter(|i| !taken.contains(i)).collect();
            let worst = out.iter().copied().max_by(|&i, &j| (a.field[i] - b.field[i]).abs().total_cmp(&(a.field[j] - b.field[j]).abs()));
            let class = |c: &crate::CivData, k: u8| taken.iter().filter(|&&i| c.water_bodies[i] == k).count();
            let land = |ws: &cartalith_engine::WorldState| ws.field.iter().filter(|&&v| f64::from(v) > sea).count();
            let lakes = |c: &crate::CivData| (cartalith_civ::labels::lake_features(&c.water_bodies, w, h, 1).len(), c.water_bodies.iter().filter(|&&k| k == 2).count());
            let ocean = |c: &crate::CivData| c.water_bodies.iter().filter(|&&k| k == 1).count();
            let towns = |c: &crate::CivData| c.settlements.iter().map(|s| (s.placement.x as i64, s.placement.y as i64)).collect::<HashSet<_>>();
            let wet = |c: &crate::CivData| c.settlements.iter().filter(|s| c.water_bodies[(s.placement.y as usize).min(h - 1) * w + (s.placement.x as usize).min(w - 1)] != 0).count();
            // Where rivers end: the last channel cell of each, whose receiver is no channel: into open sea, a lake, dry land below or above the sea.
            let ends = |ws: &cartalith_engine::WorldState, c: &crate::CivData| {
                let Some(cn) = ws.channels.as_ref() else { return [0; 4] };
                let mut e = [0usize; 4];
                for i in 0..w * h { if cn.chan[i] == 0 { continue; } let r = cn.recv[i]; if r >= 0 && cn.chan[r as usize] != 0 { continue; } let j = if r >= 0 { r as usize } else { i }; let edge = j % w == 0 || j % w == w - 1 || j / w == 0 || j / w == h - 1; e[match c.water_bodies[j] { 1 => 0, 2 => 1, _ if edge => 2, _ => 3 }] += 1; }
                e
            };
            let (ta, tb) = (towns(&ca), towns(&cb));
            let hgt = |ws: &cartalith_engine::WorldState| { let mut v: Vec<f64> = ws.field.iter().filter(|&&v| f64::from(v) > sea).map(|&v| m(v)).collect(); med(&mut v) };
            println!("C9|{tag}|{}|changed cells {}, of them taken {}; outside {}, over 1 m {}, most {:.0} m at {:?}|taken cells sea/lake/dry before {}/{}/{} after {}/{}/{}|land {} > {}|ocean {} > {}|lakes, cells {:?} > {:?}|median land {:.1} > {:.1} m|towns {} > {}, moved {} ({} of them from the old floor), in water {} > {}|ports {} > {}|rivers end in sea, lake, edge, land {:?} > {:?}",
                if ice { "ICE" } else { "ON" }, ch.len(), ch.len() - out.len(), out.len(), out.iter().filter(|&&i| ((a.field[i] - b.field[i]).abs() as f64) * u > 1.0).count(), worst.map_or(0.0, |i| f64::from((a.field[i] - b.field[i]).abs()) * u), worst.map(|i| (i % w, i / w)),
                class(&ca, 1), class(&ca, 2), class(&ca, 0), class(&cb, 1), class(&cb, 2), class(&cb, 0), land(&a), land(&b), ocean(&ca), ocean(&cb), lakes(&ca), lakes(&cb), hgt(&a), hgt(&b),
                ta.len(), tb.len(), ta.difference(&tb).count(), ta.difference(&tb).filter(|t| taken.contains(&(t.1 as usize * w + t.0 as usize))).count(), wet(&ca), wet(&cb), ca.settlements.iter().filter(|s| s.placement.coastal).count(), cb.settlements.iter().filter(|s| s.placement.coastal).count(), ends(&a, &ca), ends(&b, &cb));
            if on { for (k, c) in &by {
                let Some(e) = vs.get(*k) else { println!("C9|{tag}|no caldera for {} cells", c.len()); continue };
                let n = |k: u8| c.iter().filter(|s| cb.water_bodies[s.0] == k).count();
                let mut d: Vec<f64> = c.iter().map(|s| -m(b.field[s.0])).collect();
                let mut g: Vec<f64> = c.iter().map(|s| m(s.1)).collect();
                println!("C9|{tag}|CALDERA|{:.0},{:.0}|r {:.1} cells {:.0} km, {:.0} years|cells {}|ground before {:.0} m, floor {:.0} m under the sea|sea {} lake {} dry {}", e.cx, e.cy, e.r, e.r * p.map_width_km / w as f64, e.years.unwrap_or(-1.0), c.len(), med(&mut g), med(&mut d), n(1), n(2), n(0));
            } }
        }
    }
}
