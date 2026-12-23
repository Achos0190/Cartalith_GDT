//! The LC-31 verifier's own counters. A throw-away test module of `cartalith-godot`, wired in by `wire_v.py` (which also puts three land probes
//! into the engine); shares no code with the lane's `lc31.rs` or the coordinator's `causal_measure.rs`. Asserts nothing; prints `LV|` lines.
//! Env: `V_WORLDS` (tags, `,`), `V_ARMS` (default `off,on`; also `order`, `crater`, `volc`), `V_GW` (default 2048), `V_WHAT` (letters, default all).
use cartalith_engine::{WorldParams, WorldState, WorldStructureParams};
use std::collections::BinaryHeap;

/// Tag, seed, km, belt world (World Structure on), latitudes.
type W = (&'static str, i32, f64, bool, Option<(f64, f64)>);
/// None of these seeds is the lane's or the C-2 verifier's.
const WORLDS: &[W] = &[
    ("z60", 161_803, 60.0, false, None), ("z150", 8_675_309, 150.0, false, None), ("z400", 271_828, 400.0, false, None),
    ("z800", 600_613, 800.0, true, None), ("z1600", 123_454_321, 1600.0, true, None), ("z3200", 90210, 3200.0, true, None),
    ("z40k", 161_803, 40_075.0, true, None), ("zice1200", 8_675_309, 1200.0, false, Some((78.0, 55.0))), ("z2400", 65_537, 2400.0, false, None),
    ("z800b", 1_000_003, 800.0, true, None), ("z400b", 35_711, 400.0, true, None),
];

fn env(k: &str) -> Option<String> { std::env::var(k).ok().filter(|v| !v.is_empty()) }

/// `arm`: `off` all three switches off (today's order), `on` the app's defaults (all three on), `order`, `crater`, `volc` one alone.
fn params(w: &W, arm: &str) -> WorldParams {
    let gw: usize = env("V_GW").map_or(2048, |v| v.parse().unwrap());
    let wrap = w.2 >= 40_075.0;
    let mut p = crate::with_call_args(crate::params::defaults(), w.1, w.2, gw, crate::reference_grid_h(gw, wrap));
    p.world = wrap;
    p.use_gpu = false;
    if w.3 {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some((n, s)) = w.4 { p.climate.lat_n = n; p.climate.lat_s = s; }
    let (c, k, v) = match arm { "off" => (false, false, false), "order" => (true, false, false), "crater" => (false, true, false), "volc" => (false, false, true), _ => (true, true, true) };
    p.causal_tail = c;
    p.crater.own_age = k;
    p.volc.age_weathering = v;
    cartalith_engine::resolve_peak(&mut p);
    p
}

struct Arm { name: &'static str, p: WorldParams, ws: WorldState, civ: crate::CivData, snaps: Vec<(&'static str, Vec<f32>)> }

fn arm(w: &W, name: &'static str) -> Arm {
    let p = params(w, name);
    // SAFETY: one test thread; no other thread reads the environment while a world is generated.
    unsafe { std::env::set_var("V_RULE", name) };
    cartalith_engine::LV_SNAP.lock().unwrap().clear();
    let ws = cartalith_engine::generate_terrain(&p);
    let snaps = std::mem::take(&mut *cartalith_engine::LV_SNAP.lock().unwrap());
    let (o, wi) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
    let civ = crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &wi), None, p.lake_balance, p.lake_inflow_fill);
    Arm { name, p, ws, civ, snaps }
}

#[path = "../../refactor-r1.5-c2-verify-2026-12-22/tools/edits.rs"]
mod edits;

fn civ_of(ws: &WorldState, p: &WorldParams) -> crate::CivData {
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    crate::compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

fn snap<'a>(a: &'a Arm, n: &str) -> &'a [f32] { &a.snaps.iter().find(|s| s.0 == n).unwrap_or_else(|| panic!("no probe {n}")).1 }
fn mpu(a: &Arm) -> f64 { a.p.peak_m / (1.0 - a.ws.sea_level) }

fn nb(i: usize, w: usize, h: usize, wrap: bool, diag: bool) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % w) as i64, (i / w) as i64);
    let (w, h) = (w as i64, h as i64);
    (0..9).filter_map(move |k| {
        let (dx, dy) = (k % 3 - 1, k / 3 - 1);
        if (dx, dy) == (0, 0) || (!diag && dx != 0 && dy != 0) { return None; }
        let nx = if wrap { (x + dx).rem_euclid(w) } else { x + dx };
        (nx >= 0 && nx < w && y + dy >= 0 && y + dy < h).then(|| ((y + dy) * w + nx) as usize)
    })
}
fn comps(on: &[bool], w: usize, h: usize, wrap: bool) -> Vec<Vec<usize>> {
    let mut seen = vec![false; w * h];
    let mut out = vec![];
    for s in 0..w * h {
        if !on[s] || seen[s] { continue; }
        seen[s] = true;
        let mut c = vec![s];
        let mut k = 0;
        while k < c.len() {
            for j in nb(c[k], w, h, wrap, false).collect::<Vec<_>>() { if on[j] && !seen[j] { seen[j] = true; c.push(j); } }
            k += 1;
        }
        out.push(c);
    }
    out
}
/// Own water map: 0 land, 1 open sea (a below-sea body touching the border or over 0.2 % of the map), 2 lake the app draws, 3 other hollow.
fn water(a: &Arm) -> Vec<u8> {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let low: Vec<bool> = a.ws.field.iter().map(|&v| f64::from(v) < a.ws.sea_level).collect();
    let mut out = vec![0u8; w * h];
    for c in comps(&low, w, h, wrap) {
        let open = c.len() * 500 > w * h || c.iter().any(|&i| i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1)));
        for i in c { out[i] = if open { 1 } else { 3 }; }
    }
    for i in 0..w * h { if out[i] != 1 && a.civ.water_bodies[i] == 2 { out[i] = 2; } }
    out
}
/// The level every cell fills to: flood from the sea and the border over four neighbours.
fn filled(f: &[f32], sea: f64, w: usize, h: usize, wrap: bool) -> Vec<f32> {
    let mut out = vec![f32::NAN; w * h];
    let mut heap = BinaryHeap::new();
    let key = |v: f32| std::cmp::Reverse((f64::from(v) * 1e9) as i64);
    for i in 0..w * h {
        if f64::from(f[i]) <= sea || i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1)) { out[i] = f[i]; heap.push((key(f[i]), i)); }
    }
    while let Some((_, i)) = heap.pop() {
        for j in nb(i, w, h, wrap, false) { if out[j].is_nan() { out[j] = f[j].max(out[i]); heap.push((key(out[j]), j)); } }
    }
    out
}
/// Steepest-descent sink of every cell over eight neighbours (the sea is one sink).
fn sinks(f: &[f32], sea: f64, w: usize, h: usize, wrap: bool) -> Vec<u32> {
    let n = w * h;
    let to: Vec<u32> = (0..n).map(|i| {
        if f64::from(f[i]) <= sea { return i as u32; }
        let mut best = i;
        for j in nb(i, w, h, wrap, true) { if f[j] < f[best] || (f[j] == f[best] && j < best && best != i) { best = j; } }
        best as u32
    }).collect();
    let mut id = vec![u32::MAX; n];
    for s in 0..n {
        let mut path = vec![];
        let mut i = s;
        let r = loop {
            if id[i] != u32::MAX { break id[i]; }
            if f64::from(f[i]) <= sea { break u32::MAX - 1; }
            if to[i] as usize == i { break i as u32; }
            path.push(i);
            i = to[i] as usize;
            if path.len() > n { break i as u32; }
        };
        for p in path { id[p] = r; }
        id[s] = if id[s] == u32::MAX { r } else { id[s] };
    }
    id
}
fn q(v: &mut Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p) as usize] }

fn report(tag: &str, a: &Arm, what: &str) {
    let (w, h, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    let n = w * h;
    let u = mpu(a);
    let cell_km = a.p.map_width_km / w as f64;
    let f = &*a.ws.field;
    let wat = water(a);
    let ch = a.ws.channels.as_ref().expect("channels");
    let (pre_b, post_b, pre_c, post_c) = (snap(a, "pre_breach"), snap(a, "post_breach"), snap(a, "pre_carve"), snap(a, "post_carve"));
    let tf = a.snaps.iter().find(|s| s.0 == "trace_flow").map(|s| s.1.as_slice());
    let mut lacey = vec![];
    let mut zs = [0usize; 5];
    let mut dumps = 0;
    let mut qs = vec![];
    let mut flow_ratio = vec![];
    let land = (0..n).filter(|&i| f64::from(f[i]) > sea).count();
    let chan_cells = (0..n).filter(|&i| ch.chan[i] != 0).count();
    let lakes = comps(&(0..n).map(|i| a.civ.water_bodies[i] == 2).collect::<Vec<_>>(), w, h, wrap);
    println!("LV|{tag}|{}|base|land={land}|chan={chan_cells}|towns={}|lakes={}|lake_cells={}|cell_km={cell_km:.3}|unit_m={u:.0}", a.name, a.civ.settlements.len(), lakes.len(), lakes.iter().map(Vec::len).sum::<usize>());
    if what.contains('r') {
        // Rivers: every channel run's end, steps up, cells in the sea, the bed against the land.
        let (mut dry, mut shut, mut open_m, mut in_sea, mut up05, mut up5, mut ends) = (0, 0, 0, 0, 0, 0, 0);
        let mut fall_level = vec![];
        let mut fall_all = vec![];
        for i in (0..n).filter(|&i| ch.chan[i] != 0) {
            if wat[i] == 1 { in_sea += 1; }
            let r = ch.recv[i];
            if r >= 0 && ch.chan[r as usize] != 0 {
                let r = r as usize;
                let (dx, dy) = ((i % w).abs_diff(r % w), (i / w).abs_diff(r / w));
                let dx = if wrap { dx.min(w - dx) } else { dx };
                let km = cell_km * if dx + dy == 2 { std::f64::consts::SQRT_2 } else { 1.0 };
                let up = (f64::from(f[r]) - f64::from(f[i])) * u;
                if up > 0.5 { up05 += 1; }
                if up > 5.0 { up5 += 1; }
                let bed = (f64::from(f[i]) - f64::from(f[r])) * u / km;
                let gnd = (f64::from(pre_c[i]) - f64::from(pre_c[r])) * u / km;
                if gnd <= 0.3 && wat[i] == 0 && wat[r] == 0 {
                    fall_level.push(bed);
                    if bed.abs() < 1e-9 {
                        zs[0] += 1;
                        if gnd.abs() < 1e-9 { zs[1] += 1; }
                        if nb(i, w, h, wrap, true).chain(nb(r, w, h, wrap, true)).any(|j| wat[j] == 2) { zs[2] += 1; }
                        if post_c[i] == pre_c[i] && post_c[r] == pre_c[r] { zs[3] += 1; }
                        if post_c[i] == post_c[r] && pre_c[i] != post_c[i] { zs[4] += 1; }
                        if zs[0] % 40 == 1 && dumps < 8 {
                            dumps += 1;
                            let so = a.ws.stream_order.as_ref().map_or(0, |o| o[i]);
                            let t = |k: usize| format!("{:.2}", (f64::from(pre_c[k]) - sea) * u);
                            let p2 = |k: usize| format!("{:.2}", (f64::from(post_c[k]) - sea) * u);
                            println!("LV|{tag}|{}|zero_step|cell ({},{}) -> ({},{}) order {so} trace flow {} | before the carve i {} r {} | after i {} r {} | steps below r: {}", a.name, i % w, i / w, r % w, r / w, tf.map_or(0.0, |t| t[i]), t(i), t(r), p2(i), p2(r),
                                { let mut s = String::new(); let mut c = r; for _ in 0..4 { let nx = ch.recv[c]; if nx < 0 { break; } s += &format!("{} ", p2(nx as usize)); c = nx as usize; } s });
                        }
                    }
                    if let Some(tf) = tf {
                        // Lacey's slope for the discharge at the step's lower cell, m a km, as the carve's rule reads it.
                        let qd = f64::from(tf[r].max(1.0)) * cell_km * cell_km * 0.01;
                        lacey.push(bed / (1000.0 / (3340.0 * qd.powf(1.0 / 6.0))));
                        qs.push(qd);
                    }
                }
                if let Some(tf) = tf { if tf[i] >= 20.0 { flow_ratio.push(f64::from(a.ws.flow_discharge[i]) / f64::from(tf[i])); } }
                if wat[i] == 0 && wat[r] == 0 { fall_all.push(bed); }
            } else {
                ends += 1;
                let sea8 = nb(i, w, h, wrap, true).any(|j| wat[j] == 1);
                let sea4 = nb(i, w, h, wrap, false).any(|j| wat[j] == 1);
                let lake8 = nb(i, w, h, wrap, true).any(|j| wat[j] == 2) || wat[i] == 2;
                let edge = i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1));
                if sea8 || wat[i] == 1 {
                    open_m += 1;
                    if !sea4 && wat[i] != 1 {
                        // Only corners touch the sea: open when one of the two cells beside some such step is no higher than the bed here.
                        let (x, y) = (i % w, i / w);
                        let open = nb(i, w, h, wrap, true).filter(|&s| wat[s] == 1).any(|s| {
                            let (sx, sy) = (s % w, s / w);
                            let (c1, c2) = (y * w + sx, sy * w + x);
                            [c1, c2].iter().any(|&c| wat[c] != 0 || (f64::from(f[c]) - f64::from(f[i])) * u <= 0.5)
                        });
                        if !open {
                            shut += 1;
                            let seam = x < 3 || x + 3 >= w;
                            let hh = |c: usize| format!("{:.1}", (f64::from(f[c]) - sea) * u);
                            let sides: Vec<String> = nb(i, w, h, wrap, true).filter(|&s| wat[s] == 1).map(|s| { let (sx, sy) = (s % w, s / w); format!("sea ({sx},{sy}): sides {} {}", hh(y * w + sx), hh(sy * w + x)) }).collect();
                            println!("LV|{tag}|{}|shut_mouth|cell ({x},{y}) bed {} m above the sea, within 3 columns of the seam: {seam}; {}", a.name, hh(i), sides.join("; "));
                            // The land round it, metres above the sea: before the carve, after the carve, finished; `*` a channel cell, `~` water.
                            for (nm, g) in [("pre ", &pre_c[..]), ("post", &post_c[..]), ("end ", &f[..])] {
                                for dy in -3i64..=3 {
                                    let row: Vec<String> = (-3i64..=3).map(|dx| {
                                        let xx = (x as i64 + dx).rem_euclid(w as i64) as usize; let yy = (y as i64 + dy).clamp(0, h as i64 - 1) as usize; let c = yy * w + xx;
                                        format!("{:>6.1}{}", (f64::from(g[c]) - sea) * u, if ch.chan[c] != 0 { '*' } else if wat[c] == 1 { '~' } else { ' ' })
                                    }).collect();
                                    println!("LV|{tag}|{}|shut_mouth_map|{nm} y{:+} {}", a.name, dy, row.join(""));
                                }
                            }
                        }
                    }
                } else if !lake8 && !edge { dry += 1; }
            }
        }
        // The planner's discharge: does the closing drainage leave the channel? A channel cell whose neighbour (any of eight) lies lower than the
        // river's own next cell sends its water there. `ratio` is the final discharge over the trace's, where the trace had 20 cells or more.
        {
            let (mut ndiv, mut npre, mut nside_cut, mut tot) = (0usize, 0usize, 0usize, 0usize);
            let (mut r_div, mut r_ok, mut r_all) = (vec![], vec![], vec![]);
            for i in (0..n).filter(|&i| ch.chan[i] != 0 && wat[i] == 0) {
                let r = ch.recv[i];
                if r < 0 || ch.chan[r as usize] == 0 || wat[r as usize] != 0 { continue; }
                let r = r as usize;
                tot += 1;
                let side: Option<usize> = nb(i, w, h, wrap, true).filter(|&j| j != r && f[j] < f[r]).min_by(|&p, &q| f[p].total_cmp(&f[q]));
                let ratio = tf.filter(|tf| tf[i] >= 20.0).map(|tf| f64::from(a.ws.flow_discharge[i]) / f64::from(tf[i]));
                if let Some(rt) = ratio { r_all.push(rt); }
                if let Some(j) = side {
                    ndiv += 1;
                    if pre_c[j] < pre_c[r] { npre += 1; }
                    if post_c[j] < pre_c[j] { nside_cut += 1; }
                    if let Some(rt) = ratio { r_div.push(rt); }
                } else if let Some(rt) = ratio { r_ok.push(rt); }
            }
            println!("LV|{tag}|{}|diversion|channel steps {tot}: a neighbour lower than the next river cell {ndiv} ({:.1} %), of them already lower before the carve {npre}, cut by the carve {nside_cut}|discharge / trace flow, p10/50/90: all {:.3}/{:.3}/{:.3}; steps with a lower neighbour (n {}) {:.3}/{:.3}/{:.3}; without (n {}) {:.3}/{:.3}/{:.3}", a.name,
                100.0 * ndiv as f64 / tot.max(1) as f64, q(&mut r_all, 0.1), q(&mut r_all, 0.5), q(&mut r_all, 0.9), r_div.len(), q(&mut r_div, 0.1), q(&mut r_div, 0.5), q(&mut r_div, 0.9), r_ok.len(), q(&mut r_ok, 0.1), q(&mut r_ok, 0.5), q(&mut r_ok, 0.9));
        }
        // Where the planner's discharge is lost: the same drainage computed on the land before the carve, right after it, and the finished land, over
        // the same channel steps. If the carve diverted the water, the first is near 1 and the others are not.
        if let Some(tf) = tf {
            let (cp, wp) = (cartalith_engine::climate_params_for(&a.p, a.ws.sea_level), cartalith_engine::weather_params_for(&a.p, a.ws.sea_level));
            for (nm, g) in [("land before the carve", &pre_c[..]), ("land right after the carve", &post_c[..]), ("finished land", &f[..])] {
                let (mut t, mut r, mut fl) = (vec![], vec![], vec![]);
                cartalith_engine::refresh_climate(&a.p, a.ws.sea_level, g, &cp, &wp, &mut t, &mut r, &mut fl);
                let mut rs: Vec<f64> = (0..n).filter(|&i| ch.chan[i] != 0 && wat[i] == 0 && tf[i] >= 20.0).map(|i| f64::from(fl[i]) / f64::from(tf[i])).collect();
                let low = rs.iter().filter(|&&x| x < 0.1).count();
                println!("LV|{tag}|{}|drain_ratio|{nm}: channel cells with trace flow over 20: {}, discharge / trace flow p10/50/90 {:.3}/{:.3}/{:.3}, under 0.1 in {:.1} %", a.name, rs.len(), q(&mut rs, 0.1), q(&mut rs, 0.5), q(&mut rs, 0.9), 100.0 * low as f64 / rs.len().max(1) as f64);
            }
        }
        let rm = a.ws.river_mask.as_ref().unwrap();
        let rf = a.ws.river_floor.as_ref().unwrap();
        let not_land = (0..n).filter(|&i| rm[i] != 0 && rf[i].to_bits() != f[i].to_bits()).count();
        let (n_lv, n_all) = (fall_level.len(), fall_all.len());
        println!("LV|{tag}|{}|zero_fall_level_steps|{} of {n_lv}: ground flat too={} next to a lake={} neither cell carved={} both cells cut to one level={}", a.name, zs[0], zs[1], zs[2], zs[3], zs[4]);
        println!("LV|{tag}|{}|lacey|level steps bed fall / Lacey's p10/50/90={:.2}/{:.2}/{:.2}|Q m3/s p10/50/90/max={:.3}/{:.3}/{:.1}/{:.0}|final flow / trace flow p10/50/90={:.3}/{:.3}/{:.3}", a.name,
            q(&mut lacey, 0.1), q(&mut lacey, 0.5), q(&mut lacey, 0.9), q(&mut qs, 0.1), q(&mut qs, 0.5), q(&mut qs, 0.9), q(&mut qs, 1.0), q(&mut flow_ratio, 0.1), q(&mut flow_ratio, 0.5), q(&mut flow_ratio, 0.9));
        println!("LV|{tag}|{}|rivers|ends={ends}|dry_ends={dry}|sea_mouths={open_m}|shut_mouths={shut}|cells_in_sea={in_sea}|bed_not_land={not_land}|steps_up_0.5m={up05}|steps_up_5m={up5}|level_steps={n_lv}|fall_m_per_km_level p10/50/90={:.3}/{:.3}/{:.3}|all_steps={n_all} p10/50/90={:.3}/{:.3}/{:.3}",
            a.name, q(&mut fall_level, 0.1), q(&mut fall_level, 0.5), q(&mut fall_level, 0.9), q(&mut fall_all, 0.1), q(&mut fall_all, 0.5), q(&mut fall_all, 0.9));
    }
    if what.contains('c') {
        let cut = |i: usize| (f64::from(pre_c[i]) - f64::from(post_c[i])) * u;
        let t = |on: bool| [50.0, 100.0, 200.0, 500.0, 1000.0].map(|d| (0..n).filter(|&i| (ch.chan[i] != 0) == on && cut(i) > d).count());
        let mx = (0..n).map(|i| cut(i)).fold(0.0, f64::max);
        println!("LV|{tag}|{}|carve|over 50,100,200,500,1000 m: on_river={:?}|beside={:?}|max_cut_m={mx:.0}", a.name, t(true), t(false));
    }
    if what.contains('b') {
        let low = |i: usize| (f64::from(pre_b[i]) - f64::from(post_b[i])) * u;
        let hi = |i: usize| (f64::from(post_b[i]) - f64::from(pre_b[i])) * u;
        let lowered: Vec<usize> = (0..n).filter(|&i| low(i) > 0.5).collect();
        let th = [50.0, 100.0, 300.0, 1000.0];
        let lo: Vec<usize> = th.iter().map(|&d| lowered.iter().filter(|&&i| low(i) > d).count()).collect();
        let ra: Vec<usize> = [50.0, 200.0].iter().map(|&d| (0..n).filter(|&i| hi(i) > d).count()).collect();
        // Cuts over 100 m: do the two cells either side of the wall lie in different sinks (a ridge between two valleys)?
        let id = sinks(pre_b, sea, w, h, wrap);
        let (mut cross, mut same, mut seam, mut none) = (0, 0, 0, 0);
        let mut cross_d = vec![];
        for &i in lowered.iter().filter(|&&i| low(i) > 100.0) {
            let (x, y) = (i % w, i / w);
            let hz = [(x + w - 1) % w, (x + 1) % w].map(|xx| y * w + xx);
            let vt: Vec<usize> = [y.wrapping_sub(1), y + 1].into_iter().filter(|&yy| yy < h).map(|yy| yy * w + x).collect();
            // The lowest pair (one cell beside the wall along the row, one along the column) that the cut level reaches.
            let mut best: Option<(f32, usize, usize)> = None;
            for &c in &hz { for &j in &vt { let m = pre_b[c].max(pre_b[j]); if m <= post_b[i] * (1.0 + 1e-5) + 1e-7 && best.is_none_or(|b| m < b.0) { best = Some((m, c, j)); } } }
            let found = best.is_some();
            if let Some((_, c, j)) = best { if id[c] != id[j] { cross += 1; cross_d.push(low(i)); } else { same += 1; } }
            if !found { none += 1; }
            if wrap && (x < 3 || x + 3 >= w) { seam += 1; }
        }
        println!("LV|{tag}|{}|breach|lowered={} over 50,100,300,1000 m: {lo:?}|raised over 50,200 m: {ra:?}|cuts over 100 m: between_two_sinks={cross} same_sink={same} no_corner_pair={none} near_seam={seam}|cross_cut_depth p50/p90/max={:.0}/{:.0}/{:.0}",
            a.name, lowered.len(), q(&mut cross_d, 0.5), q(&mut cross_d, 0.9), q(&mut cross_d, 1.0));
    }
    if what.contains('h') {
        let fin = filled(f, sea, w, h, wrap);
        let d = |i: usize| (f64::from(fin[i]) - f64::from(f[i])) * u;
        let (mut dry, mut wet, mut d100, mut on_chan, mut cells, mut seam) = (0, 0, 0, 0, 0, 0);
        for c in comps(&(0..n).map(|i| d(i) > 20.0).collect::<Vec<_>>(), w, h, wrap) {
            let mx = c.iter().map(|&i| d(i)).fold(0.0, f64::max);
            if c.iter().any(|&i| a.civ.water_bodies[i] == 2) { wet += 1 } else { dry += 1; if mx > 100.0 { d100 += 1; } }
            if c.iter().any(|&i| ch.chan[i] != 0) { on_chan += 1; }
            cells += c.len();
            if wrap { seam += c.iter().filter(|&&i| (i % w) < 3 || (i % w) + 3 >= w).count(); }
        }
        // Flat shelves: land that is not lake, every neighbour within half a metre.
        let flat: Vec<usize> = (0..n).filter(|&i| f64::from(f[i]) > sea && wat[i] == 0 && nb(i, w, h, wrap, true).all(|j| ((f64::from(f[i]) - f64::from(f[j])) * u).abs() <= 0.5)).collect();
        let near_river = dist_to(&(0..n).map(|i| ch.chan[i] != 0).collect::<Vec<_>>(), w, h, wrap, 3);
        let (mut by_breach, mut by_river, mut other) = (0, 0, 0);
        for &i in &flat { if (f64::from(post_b[i]) - f64::from(pre_b[i])) * u > 1.0 { by_breach += 1 } else if near_river[i] <= 3 { by_river += 1 } else { other += 1 } }
        println!("LV|{tag}|{}|hollows|over 20 m: dry={dry} lake={wet} dry_over_100={d100} touching_a_channel={on_chan} cells={cells} cells_within_3_of_seam={seam} (share {:.4}, even would be {:.4})|flat_shelf={} of them breach_filled={by_breach} near_river={by_river} other={other}",
            a.name, seam as f64 / cells.max(1) as f64, 6.0 / w as f64, flat.len());
    }
    if what.contains('b') {
        // True basins: the 4-hollows of the land the breach was given, over 20 m deep and 100 cells; which of them the breach drained.
        let fp = filled(pre_b, sea, w, h, wrap);
        let fq = filled(post_b, sea, w, h, wrap);
        let dp = |i: usize| (f64::from(fp[i]) - f64::from(pre_b[i])) * u;
        let dq = |i: usize| (f64::from(fq[i]) - f64::from(post_b[i])) * u;
        let (mut tot, mut drained, mut part, mut kept) = (0, 0, 0, 0);
        let mut big = vec![];
        for c in comps(&(0..n).map(|i| dp(i) > 20.0).collect::<Vec<_>>(), w, h, wrap) {
            if c.len() < 100 { continue; }
            tot += 1;
            let (d0, d1) = (c.iter().map(|&i| dp(i)).fold(0.0, f64::max), c.iter().map(|&i| dq(i)).fold(0.0, f64::max));
            if d1 <= 5.0 { drained += 1; } else if d1 < d0 - 5.0 { part += 1; } else { kept += 1; }
            if d1 <= 5.0 { big.push((c.len(), d0)); }
        }
        big.sort_by(|a, b| b.0.cmp(&a.0));
        println!("LV|{tag}|{}|basins|4-hollows over 20 m and 100 cells in the land the breach got: {tot} drained_to_5m={drained} partly={part} kept={kept}|largest drained (cells, depth m)={:?}", a.name, &big[..big.len().min(4)]);
    }
    if what.contains('t') {
        let bad = a.civ.settlements.iter().filter(|s| wat[s.placement.y * w + s.placement.x] != 0).count();
        let on_hollow = { let fin = filled(f, sea, w, h, wrap); a.civ.settlements.iter().filter(|s| { let i = s.placement.y * w + s.placement.x; (f64::from(fin[i]) - f64::from(f[i])) * u > 20.0 }).count() };
        println!("LV|{tag}|{}|towns|n={}|on_water={bad}|in_closed_hollow_over_20m={on_hollow}", a.name, a.civ.settlements.len());
    }
}
/// Is the stored climate that of the stored land? The climate is made again from `ws.field` with the engine's own refresh and compared with what the world
/// stored: temperature over land and over the picture's window (`V_WIN=x,y`, 127 x 97 cells as `win.gd`), rainfall over land. Equal, but for the engine's
/// own noise-free rule, where the climate was read from the finished land; apart, by the lapse of the ground that moved after it, where it was not.
fn climate_check(tag: &str, a: &Arm) {
    let (w, h, sea) = (a.p.gw, a.p.gh, a.ws.sea_level);
    let n = w * h;
    let (mut t, mut r, mut f) = (vec![], vec![], vec![]);
    cartalith_engine::refresh_climate(&a.p, sea, &a.ws.field, &cartalith_engine::climate_params_for(&a.p, sea), &cartalith_engine::weather_params_for(&a.p, sea), &mut t, &mut r, &mut f);
    let win: Option<(usize, usize)> = env("V_WIN").and_then(|v| { let (x, y) = v.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) });
    let in_win = |i: usize| win.is_some_and(|(cx, cy)| (i % w).abs_diff(cx) <= 63 && (i / w).abs_diff(cy) <= 48);
    let land: Vec<usize> = (0..n).filter(|&i| f64::from(a.ws.field[i]) > sea).collect();
    let mut stat = |name: &str, cells: Vec<usize>| {
        if cells.is_empty() { return; }
        let m = |v: &[f32]| cells.iter().map(|&i| f64::from(v[i])).sum::<f64>() / cells.len() as f64;
        let mut d: Vec<f64> = cells.iter().map(|&i| f64::from(a.ws.temperature[i]) - f64::from(t[i])).collect();
        let big = d.iter().filter(|x| x.abs() > 0.5).count();
        let mut dr: Vec<f64> = cells.iter().map(|&i| f64::from(a.ws.rainfall[i]) - f64::from(r[i])).collect();
        println!("LV|{tag}|{}|climate_check|{name} ({} cells): mean temperature stored {:.2} recomputed {:.2}|stored minus recomputed p10/50/90 {:.2}/{:.2}/{:.2}, over 0.5 degrees in {:.1} %|rainfall stored minus recomputed p10/50/90 {:.3}/{:.3}/{:.3}", a.name, cells.len(), m(&a.ws.temperature), m(&t),
            q(&mut d, 0.1), q(&mut d, 0.5), q(&mut d, 0.9), 100.0 * big as f64 / cells.len() as f64, q(&mut dr, 0.1), q(&mut dr, 0.5), q(&mut dr, 0.9));
    };
    stat("land", land.clone());
    stat("window", land.iter().copied().filter(|&i| in_win(i)).collect());
}

fn dist_to(on: &[bool], w: usize, h: usize, wrap: bool, cap: u32) -> Vec<u32> {
    let mut d = vec![u32::MAX; w * h];
    let mut cur: Vec<usize> = (0..w * h).filter(|&i| on[i]).collect();
    for &i in &cur { d[i] = 0; }
    for k in 1..=cap {
        let mut next = vec![];
        for &i in &cur { for j in nb(i, w, h, wrap, true) { if d[j] == u32::MAX { d[j] = k; next.push(j); } } }
        cur = next;
    }
    d
}

/// Towns of the new arm against the C-2 arm: the nearest C-2 town in cells, and whether the ground there moved.
fn town_pairs(tag: &str, a: &Arm, b: &Arm) {
    let (w, wrap) = (a.p.gw, a.p.world);
    let u = mpu(a);
    let mut dists = vec![];
    let (mut far_same_ground, mut far) = (0, 0);
    for s in &a.civ.settlements {
        let (x, y) = (s.placement.x as i64, s.placement.y as i64);
        let d = b.civ.settlements.iter().map(|t| {
            let mut dx = (t.placement.x as i64 - x).abs();
            if wrap { dx = dx.min(w as i64 - dx); }
            ((dx * dx + (t.placement.y as i64 - y).pow(2)) as f64).sqrt()
        }).fold(f64::MAX, f64::min);
        dists.push(d);
        if d > 12.0 {
            far += 1;
            // Ground within 12 cells of it that changed by over 50 m between the two orders.
            let mut moved = false;
            for dy in -12i64..=12 { for dx in -12i64..=12 {
                let (xx, yy) = (x + dx, y + dy);
                if xx < 0 || yy < 0 || xx >= w as i64 || yy >= a.p.gh as i64 { continue; }
                let i = yy as usize * w + xx as usize;
                if ((f64::from(a.ws.field[i]) - f64::from(b.ws.field[i])) * u).abs() > 50.0 || (a.civ.water_bodies[i] != b.civ.water_bodies[i]) { moved = true; }
            } }
            if !moved { far_same_ground += 1; }
        }
    }
    println!("LV|{tag}|towns_new_vs_c2|n_new={} n_c2={}|nearest c2 town p50/p90/max cells={:.1}/{:.1}/{:.1}|within 3 cells={}|over 12 cells={far} of them with no ground or water change within 12 cells={far_same_ground}",
        a.civ.settlements.len(), b.civ.settlements.len(), q(&mut dists, 0.5), q(&mut dists, 0.9), q(&mut dists, 1.0), dists.iter().filter(|d| **d <= 3.0).count());
}

#[test]
#[ignore = "a measurement; run with --ignored --nocapture"]
fn lv_measure() {
    let only = env("V_WORLDS").expect("V_WORLDS");
    let arms: Vec<&'static str> = env("V_ARMS").unwrap_or("off,on".into()).split(',').map(|s| &*Box::leak(s.to_string().into_boxed_str())).collect();
    let what = env("V_WHAT").unwrap_or("rcbht".into());
    for tag in only.split(',') {
        // A tag `x<seed>_<km>` or `x<seed>_<km>w` (World Structure on) is a world made on the spot.
        let dynamic: Option<W> = tag.strip_prefix('x').and_then(|t| {
            let (seed, km) = t.split_once('_')?;
            let ws = km.ends_with('w');
            Some((&*Box::leak(tag.to_string().into_boxed_str()), seed.parse().ok()?, km.trim_end_matches('w').parse().ok()?, ws, None))
        });
        let w = dynamic.as_ref().or_else(|| WORLDS.iter().find(|w| w.0 == tag)).unwrap_or_else(|| panic!("no world {tag}"));
        let mut done: Vec<Arm> = vec![];
        for &name in &arms {
            let t = std::time::Instant::now();
            let a = arm(w, name);
            report(tag, &a, &what);
            if what.contains('m') { climate_check(tag, &a); }
            eprintln!("LV|{tag}|{name}|seconds={:.0}", t.elapsed().as_secs_f64());
            done.push(a);
        }
        if let (Some(n), Some(c)) = (done.iter().find(|a| a.name == "on"), done.iter().find(|a| a.name == "off")) { for mid in done.iter().filter(|a| a.name == "order") { lake_diff(tag, mid, c); lake_cause(tag, mid, c); } lake_cause(tag, n, c); town_pairs(tag, n, c); lake_diff(tag, n, c); lake_diff(tag, c, n); hollow_diff(tag, n, c); hollow_diff(tag, c, n); }
    }
}

/// The lakes one arm has and the other has not: what the ground there is in each, and what the old trench had done to it.
fn lake_diff(tag: &str, gone_in: &Arm, was_in: &Arm) {
    let (w, h, wrap, sea) = (was_in.p.gw, was_in.p.gh, was_in.p.world, was_in.ws.sea_level);
    let n = w * h;
    let u = mpu(was_in);
    let lost: Vec<bool> = (0..n).map(|i| was_in.civ.water_bodies[i] == 2 && gone_in.civ.water_bodies[i] != 2).collect();
    let cs = comps(&lost, w, h, wrap);
    let mut big: Vec<&Vec<usize>> = cs.iter().filter(|c| c.len() >= 30).collect();
    big.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let cells: usize = cs.iter().map(Vec::len).sum();
    let above = |a: &Arm, i: usize| (f64::from(a.ws.field[i]) - sea) * u;
    let pre = |a: &Arm, i: usize| (f64::from(snap(a, "pre_breach")[i]) - sea) * u;
    println!("LV|{tag}|lakes_{}_not_{}|cells={cells} bodies={} bodies_over_30={}", was_in.name, gone_in.name, cs.len(), big.len());
    for c in big.iter().take(4) {
        let mut a = |f: &dyn Fn(usize) -> f64, p: f64| { let mut v: Vec<f64> = c.iter().map(|&i| f(i)).collect(); q(&mut v, p) };
        let still_water = c.iter().filter(|&&i| gone_in.civ.water_bodies[i] != 0).count();
        println!("LV|{tag}|lost_lake|cells={}|height above sea m, {}: p10/50/90={:.0}/{:.0}/{:.0}|{}: {:.0}/{:.0}/{:.0}|{} before the breach: {:.0}/{:.0}/{:.0}|{} before the breach: {:.0}/{:.0}/{:.0}|still other water in {}",
            c.len(), was_in.name, a(&|i| above(was_in, i), 0.1), a(&|i| above(was_in, i), 0.5), a(&|i| above(was_in, i), 0.9),
            gone_in.name, a(&|i| above(gone_in, i), 0.1), a(&|i| above(gone_in, i), 0.5), a(&|i| above(gone_in, i), 0.9),
            was_in.name, a(&|i| pre(was_in, i), 0.1), a(&|i| pre(was_in, i), 0.5), a(&|i| pre(was_in, i), 0.9),
            gone_in.name, a(&|i| pre(gone_in, i), 0.1), a(&|i| pre(gone_in, i), 0.5), a(&|i| pre(gone_in, i), 0.9), still_water);
    }
}

/// Why the lakes `was_in` has and `gone_in` has not are gone: over each of the largest, the floor and the pour level (the level the fill
/// reaches) in both arms, metres above the sea. Pour level down with the floor where it was: the outlet was cut. Floor up: filled.
fn lake_cause(tag: &str, gone_in: &Arm, was_in: &Arm) {
    let (w, h, wrap, sea) = (was_in.p.gw, was_in.p.gh, was_in.p.world, was_in.ws.sea_level);
    let n = w * h;
    let u = mpu(was_in);
    let lost: Vec<bool> = (0..n).map(|i| was_in.civ.water_bodies[i] == 2 && gone_in.civ.water_bodies[i] != 2).collect();
    let mut cs: Vec<Vec<usize>> = comps(&lost, w, h, wrap).into_iter().filter(|c| c.len() >= 30).collect();
    cs.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let (fo, fg) = (filled(&was_in.ws.field, sea, w, h, wrap), filled(&gone_in.ws.field, sea, w, h, wrap));
    let m = |v: f32| (f64::from(v) - sea) * u;
    let total: usize = comps(&lost, w, h, wrap).iter().map(Vec::len).sum();
    let mut by = [0usize; 4];
    for c in &cs {
        let (fl_o, pour_o) = (c.iter().map(|&i| m(was_in.ws.field[i])).fold(f64::MAX, f64::min), c.iter().map(|&i| m(fo[i])).fold(f64::MIN, f64::max));
        let (fl_g, pour_g) = (c.iter().map(|&i| m(gone_in.ws.field[i])).fold(f64::MAX, f64::min), c.iter().map(|&i| m(fg[i])).fold(f64::MIN, f64::max));
        let (pre_pour, pre_floor) = {
            let pb = snap(gone_in, "pre_carve");
            let fp = filled(pb, sea, w, h, wrap);
            (c.iter().map(|&i| m(fp[i])).fold(f64::MIN, f64::max), c.iter().map(|&i| m(pb[i])).fold(f64::MAX, f64::min))
        };
        let hollow_left = c.iter().filter(|&&i| m(fg[i]) - m(gone_in.ws.field[i]) > 1.0).count();
        // The class: outlet cut (pour down by over 5 m, floor within 5 m), floor raised (floor up by over 5 m), both, or neither.
        let k = match (pour_o - pour_g > 5.0, fl_g - fl_o > 5.0) { (true, false) => 0, (false, true) => 1, (true, true) => 2, _ => 3 };
        by[k] += c.len();
        println!("LV|{tag}|lake_cause|{} cells|{}: floor {fl_o:.0} pour {pour_o:.0}|{}: floor {fl_g:.0} pour {pour_g:.0}; {} before its own carve: floor {pre_floor:.0} pour {pre_pour:.0}|cells still in a hollow of over 1 m {hollow_left}|class {}", c.len(), was_in.name, gone_in.name, gone_in.name,
            ["outlet cut", "floor raised", "both", "neither"][k]);
    }
    println!("LV|{tag}|lake_cause_total|lost lake cells {total}, of them in the largest bodies: outlet cut {} floor raised {} both {} neither {}", by[0], by[1], by[2], by[3]);
}

/// The closed hollows (over 20 m) one arm has and the other has no cell of: how large, how deep, and how near a river.
fn hollow_diff(tag: &str, a: &Arm, b: &Arm) {
    let (w, h, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    let n = w * h;
    let u = mpu(a);
    let depth = |x: &Arm| { let fin = filled(&x.ws.field, sea, w, h, wrap); (0..n).map(|i| (f64::from(fin[i]) - f64::from(x.ws.field[i])) * u).collect::<Vec<f64>>() };
    let (da, db) = (depth(a), depth(b));
    let near = dist_to(&a.ws.channels.as_ref().unwrap().chan.iter().map(|&c| c != 0).collect::<Vec<_>>(), w, h, wrap, 3);
    let raised = |i: usize| (f64::from(snap(a, "post_breach")[i]) - f64::from(snap(a, "pre_breach")[i])) * u > 20.0;
    let cs = comps(&da.iter().map(|&d| d > 20.0).collect::<Vec<_>>(), w, h, wrap);
    let (mut size, mut dep, mut nr, mut total, mut by_breach, mut lake) = (vec![], vec![], 0, 0, 0, 0);
    for c in &cs {
        if c.iter().any(|&i| db[i] > 20.0) { continue; }
        total += 1;
        size.push(c.len() as f64);
        dep.push(c.iter().map(|&i| da[i]).fold(0.0, f64::max));
        if c.iter().any(|&i| near[i] <= 3) { nr += 1; }
        if c.iter().any(|&i| raised(i)) { by_breach += 1; }
        if c.iter().any(|&i| a.civ.water_bodies[i] == 2) { lake += 1; }
    }
    println!("LV|{tag}|hollows_of_{}_with_no_cell_in_a_hollow_of_{}|of {} hollows: {total}|cells p50/p90/max={:.0}/{:.0}/{:.0}|depth m p50/p90/max={:.0}/{:.0}/{:.0}|within 3 cells of a channel={nr}|touching ground the breach raised over 20 m={by_breach}|a lake the app draws={lake}",
        a.name, b.name, cs.len(), q(&mut size, 0.5), q(&mut size, 0.9), q(&mut size, 1.0), q(&mut dep, 0.5), q(&mut dep, 0.9), q(&mut dep, 1.0));
}

/// Which planet seeds put land on the world seam: the share of land and of channel cells within three columns of it, one cheap world each.
#[test]
#[ignore = "a measurement; run with --ignored --nocapture"]
fn lv_seamscan() {
    let gw: usize = env("V_GW").map_or(512, |v| v.parse().unwrap());
    let (from, to): (i32, i32) = (env("V_FROM").map_or(1, |v| v.parse().unwrap()), env("V_TO").map_or(40, |v| v.parse().unwrap()));
    for seed in from..=to {
        let w: W = ("s", seed, 40_075.0, true, None);
        let mut p = params(&w, "on");
        p.gw = gw;
        p.gh = crate::reference_grid_h(gw, true);
        let ws = cartalith_engine::generate_terrain(&p);
        let (gw, gh) = (p.gw, p.gh);
        let near = |i: usize| (i % gw) < 3 || (i % gw) + 3 >= gw;
        let land = (0..gw * gh).filter(|&i| f64::from(ws.field[i]) > ws.sea_level).count();
        let seam = (0..gw * gh).filter(|&i| near(i) && f64::from(ws.field[i]) > ws.sea_level).count();
        let ch = ws.channels.as_ref().unwrap();
        let rs = (0..gw * gh).filter(|&i| near(i) && ch.chan[i] != 0).count();
        println!("LV|seamscan|seed {seed}|land {land}|land within 3 columns of the seam {seam} ({:.1} % of what an even spread gives)|channel cells there {rs}", 100.0 * seam as f64 / (land.max(1) as f64 * 6.0 / gw as f64));
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------
// The load rule (`params::R15_FIXES`, `WorldState::volcanoes_aged`): an old project opened, saved, reopened, regenerated; one from today's code; odd fields.
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::lod_worker::{LithoSource, LodSnapshot, SnapshotInputs};
use crate::render::{self, ColorSpace, QualityTier, TerrainAppearance};
use std::sync::Arc;

fn fnv(b: &[u8]) -> u64 { b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3)) }

/// A small world on the app's parameters, the three switches `fixes`. 150 km on 256 x 192: wide enough for volcanoes of years.
fn small(seed: i32, fixes: bool) -> (WorldParams, WorldState) {
    let mut p = crate::params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (256, 192, seed, 150.0, false);
    (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (fixes, fixes, fixes);
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    (p, ws)
}

/// What the tiles show round the largest volcano at 16 times: the hash of 3 x 3 tiles, drawn from `ws` as `LithoSource::of` reads it
/// (`force`: the record forced to this, as a control).
fn tile_hash(ws: &WorldState, p: &WorldParams, force: Option<bool>) -> u64 {
    let (gw, gh) = (p.gw, p.gh);
    let mut a = TerrainAppearance::for_tier(QualityTier::Quality).with_look(render::LOOK_VIBRANT);
    a.npr.peak_m = p.peak_m;
    // The furrows of the volcano's slopes are drawn only above zero (`LodSnapshot::build`); at the look's own value the tiles would not read the years.
    a.edifice_furrows = 1.0;
    let mut litho = LithoSource::of(ws);
    if let Some(f) = force { litho.volcano_ages = f; }
    let v = ws.volcanoes.as_ref().expect("a volcano table").iter().filter(|e| e.years.is_some()).max_by(|x, y| x.r.total_cmp(&y.r)).expect("a volcano with years");
    // What the snapshot hands the tile's furrows, rebuilt here from the same rows and the same flag: the value the years change.
    let furrows = {
        let fr = cartalith_terrain::edifice_pits::EdificeFrame::from_volcanic_field(&litho.volcanic, gw, gh);
        let fr = match litho.volcanoes.as_deref().filter(|_| litho.volcano_ages) { Some(rows) => fr.with_ages(rows), None => fr };
        fr.owner_near(v.cx, v.cy).map_or(-1.0, |e| e.furrows)
    };
    if env("V_VERBOSE").is_some() { println!("LD|furrows|ages {} furrows {furrows:.4}", litho.volcano_ages); }
    let inputs = SnapshotInputs {
        key: "sv".to_string(), gw, gh, sea_level: ws.sea_level, world: p.world, lat_n: p.climate.lat_n, lat_s: p.climate.lat_s, map_width_km: p.map_width_km, seed: p.tect.seed as i32,
        field: ws.field.clone(), shade: None, temperature: ws.temperature.clone(), rainfall: ws.rainfall.clone(), flow: Some(ws.flow_discharge.clone()), litho: Some(litho),
        appearance: a, color_space: ColorSpace::Srgb, ink: None, splat: None, ground_biomes: Vec::new(), ground_terrains: Vec::new(), paint_present: false, paint_biome: None,
        paint_terrain: None, paint_splat: None, grid_rgb: None, glacial_snowline: p.passes.glacial_snowline, glacial_ela: p.glacier_ela_draw, peak_m: p.peak_m,
        lapse_rate: p.climate.lapse_rate, gravity: p.planet.g, rivers: None, river_fans: None, river_paint: None, forced_lakes: None, rock_detail: None, colour_paint: None,
    };
    let snap = Arc::new(LodSnapshot::build(inputs).expect("snapshot"));
    let (cx, cy) = (v.cx / gw as f64, v.cy / gh as f64);
    let map_max = crate::lod_bridge::max_level_for_map(Some(p.map_width_km / gw as f64));
    let mut h = furrows.to_bits();
    for k in [16.0, 64.0] {
        let z = crate::lod_bridge::level_for_zoom_to(1600.0 / gw as f64 * k, gw, map_max);
        let n = crate::lod_bridge::tiles_per_axis(z) as i32;
        let (c0, r0) = ((cx * n as f64) as i32, (cy * n as f64) as i32);
        for dc in -1..=1 { for dr in -1..=1 {
            let (c, r) = ((c0 + dc).clamp(0, n - 1), (r0 + dr).clamp(0, n - 1));
            let (rgba, ..) = snap.render_tile_conformed(z, c, r, 0).expect("tile");
            h = h.rotate_left(7) ^ fnv(&rgba);
        } }
        if env("V_VERBOSE").is_some() { println!("LD|tiles|x{k} level {z} of {map_max}, {n} per axis, volcano at tile ({c0},{r0}), running hash {h:016x}"); }
    }
    h
}

fn save_params(p: &WorldParams, ws: &WorldState) -> cartalith_io::SaveParams {
    cartalith_io::SaveParams { gw: p.gw, gh: p.gh, seed: p.tect.seed, map_width_km: p.map_width_km, sea_level: ws.sea_level, world: p.world, origin: Some("gen".into()), name: None }
}

/// The archive the app writes for `ws` under the parameters `state` (what `params::save_state` wrote, edited by the caller).
fn archive(p: &WorldParams, ws: &WorldState, state: &serde_json::Value) -> Vec<u8> {
    let n = p.gw * p.gh;
    let params = save_params(p, ws);
    let fields = cartalith_io::SaveFields {
        heightmap: ws.field.clone(), temperature: ws.temperature.clone(), rainfall: ws.rainfall.clone(), volcanic_field: ws.volcanic_field.as_ref().clone(), impact_field: ws.impact_field.clone(),
        strahler_order: match ws.stream_order.as_ref() { Some(o) => o.iter().map(|&v| v.clamp(0, 255) as u8).collect(), None => vec![0u8; n] },
    };
    let mut write = cartalith_io::ProjectWrite::new(&params, &fields);
    write.cartalith_params = state.get(crate::params::NATIVE_PARAMS_KEY).cloned().unwrap_or(serde_json::Value::Null);
    crate::substrate::write_substrate(ws, n, &mut write).expect("substrate");
    crate::geology_save::write_geology(ws, p.gw, p.gh, p.geo_age, &mut write).expect("geology");
    let mut buf = Vec::new();
    cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write).expect("write");
    buf
}

/// `project_open`'s order: the substrate rebuilds the world, the column goes on it; the live table is stale (a fix off) and the save's state is applied.
fn reopen(bytes: &[u8], patch: &dyn Fn(&mut cartalith_io::ProjectData)) -> (WorldState, &'static str, Option<String>, cartalith_io::ProjectData, WorldParams) {
    let mut data = cartalith_io::project::read_project(std::io::Cursor::new(bytes)).expect("read");
    patch(&mut data);
    let save = data.save.clone();
    let mut ws = crate::substrate::world_from_project(&mut data, &save).expect("substrate honoured").expect("substrate present");
    let (g, w) = crate::geology_save::restore_into(&mut ws, &mut data, save.params.gw, save.params.gh);
    let mut live = crate::params::defaults();
    (live.causal_tail, live.crater.own_age, live.volc.age_weathering) = (false, false, false);
    crate::params::apply_saved_state(&mut live, &data.save.state);
    // The size and the seed are the project's own, as the loader sets them; the tile code reads them from the live table.
    (live.gw, live.gh, live.tect.seed, live.map_width_km, live.world, live.use_gpu) = (save.params.gw, save.params.gh, save.params.seed, save.params.map_width_km, save.params.world, false);
    (ws, g, w, data, live)
}

fn bits(v: &[f32]) -> Vec<u32> { v.iter().map(|x| x.to_bits()).collect() }

#[test]
#[ignore = "a measurement; run with --ignored --nocapture"]
fn sv_load() {
    let ok = |name: &str, c: bool, detail: String| println!("LD|{}|{name}|{detail}", if c { "PASS" } else { "FAIL" });
    let none: &dyn Fn(&mut cartalith_io::ProjectData) = &|_| {};
    let nat = crate::params::NATIVE_PARAMS_KEY;
    let fixes = ["gen.causal_tail", "crater.own_age", "volc.age_weathering"];
    for seed in [24601, 9137] {
        // ---- an old project: made with the three off, whose save says false (a build in between) or has no such key (every older build) ----
        let (p_old, ws_old) = small(seed, false);
        let h_old = tile_hash(&ws_old, &p_old, None);
        let h_forced = tile_hash(&ws_old, &p_old, Some(true));
        let fixp = |l: &WorldParams| { let mut l = l.clone(); l.peak_m = p_old.peak_m; l };
        ok("control: the tiles read the record", h_old != h_forced, format!("seed {seed}: tile hash age-blind {h_old:016x}, with ages {h_forced:016x}"));
        for (what, edit) in [("save says false", 0), ("save lacks the keys", 1)] {
            let mut state = crate::params::save_state(&p_old);
            if edit == 1 { for k in fixes { state[nat].as_object_mut().unwrap().remove(k); } }
            let bytes = archive(&p_old, &ws_old, &state);
            let (ws2, status, warn, data, live) = reopen(&bytes, none);
            ok(&format!("old project, {what}: opens complete"), status == "complete" && warn.is_none(), format!("seed {seed}: {status} {warn:?}"));
            ok(&format!("old project, {what}: the three are on after opening"), fixes.iter().all(|k| crate::params::get(&live, k) == Some(crate::params::Value::Bool(true))), format!("causal {} crater {} volc {}", live.causal_tail, live.crater.own_age, live.volc.age_weathering));
            ok(&format!("old project, {what}: the land is as made"), bits(&ws2.field) == bits(&ws_old.field), format!("seed {seed}"));
            ok(&format!("old project, {what}: the record says unstamped"), !ws2.volcanoes_aged && data.geology.get("volcanoes_aged").is_none(), format!("volcanoes_aged {}", ws2.volcanoes_aged));
            let h2 = tile_hash(&ws2, &fixp(&live), None);
            ok(&format!("old project, {what}: the tiles look as made, under the live switches on"), h2 == h_old, format!("{h2:016x} against {h_old:016x}"));
            // saved again under the settled parameters, reopened again
            let again = archive(&live, &ws2, &crate::params::save_state(&live));
            let (ws3, _, _, data3, live3) = reopen(&again, none);
            ok(&format!("old project, {what}: saved and reopened, still unstamped, same land, same tiles"), !ws3.volcanoes_aged && data3.geology.get("volcanoes_aged").is_none() && bits(&ws3.field) == bits(&ws_old.field) && tile_hash(&ws3, &fixp(&live3), None) == h_old, format!("seed {seed}"));
            ok(&format!("old project, {what}: the second save writes the fixes true"), data3.save.state[nat].get("gen.causal_tail") == Some(&serde_json::json!(true)), format!("{:?}", data3.save.state[nat].get("gen.causal_tail")));
            // regenerated with the live table: the fixes' land
            let mut q = live3.clone();
            (q.gw, q.gh, q.tect.seed, q.map_width_km, q.use_gpu) = (256, 192, seed, 150.0, false);
            cartalith_engine::resolve_peak(&mut q);
            let ws4 = cartalith_engine::generate_terrain(&q);
            let (_, ws_new) = small(seed, true);
            ok(&format!("old project, {what}: regenerated, it is the new world of its seed, not its old land"), bits(&ws4.field) == bits(&ws_new.field) && bits(&ws4.field) != bits(&ws_old.field) && ws4.volcanoes_aged, format!("moved cells {}", ws4.field.iter().zip(ws_old.field.iter()).filter(|(a, b)| a != b).count()));
            // exported: the export route's own litho inputs
            ok(&format!("old project, {what}: the export's rock inputs say unstamped"), !LithoSource::of(&ws3).volcano_ages && LithoSource::of(&ws4).volcano_ages, String::new());
            // a project from today's code: the regenerated world saved and reopened
            let today = archive(&q, &ws4, &crate::params::save_state(&q));
            let (ws5, status5, warn5, data5, live5) = reopen(&today, none);
            ok(&format!("old project, {what}, regenerated, saved: reopens stamped"), ws5.volcanoes_aged && data5.geology.get("volcanoes_aged") == Some(&serde_json::json!(true)) && status5 == "complete" && warn5.is_none() && bits(&ws5.field) == bits(&ws4.field) && live5.causal_tail, format!("status {status5} {warn5:?}"));
            ok(&format!("old project, {what}, regenerated, saved: its tiles are as the regenerated world's"), tile_hash(&ws5, &fixp(&live5), None) == tile_hash(&ws4, &q, None), String::new());
        }
        // ---- a project from today's code with the fixes: the same checks started from the new world ----
        let (p_new, ws_new) = small(seed, true);
        let bytes = archive(&p_new, &ws_new, &crate::params::save_state(&p_new));
        let (ws6, ..) = reopen(&bytes, none);
        ok("today's project: reopens stamped and bit for bit", ws6.volcanoes_aged && bits(&ws6.field) == bits(&ws_new.field) && ws6.volcanoes.as_ref().map(|v| v.len()) == ws_new.volcanoes.as_ref().map(|v| v.len()), format!("seed {seed}"));
        // ---- odd fields in the geology member and in params.json ----
        for (name, val) in [("string yes", serde_json::json!("yes")), ("number 1", serde_json::json!(1)), ("null", serde_json::Value::Null), ("string true", serde_json::json!("true")), ("array", serde_json::json!([true])), ("false", serde_json::json!(false))] {
            let (ws7, status, warn, ..) = reopen(&bytes, &|d| { d.geology["volcanoes_aged"] = val.clone(); });
            println!("LD|ODD|volcanoes_aged = {name}|status {status}|warning {}|record {}|has a column {}|has a volcano table {}", warn.is_some(), ws7.volcanoes_aged, ws7.geology.column().is_some(), ws7.volcanoes.is_some());
        }
        let (ws8, status, warn, ..) = reopen(&bytes, &|d| { if let Some(o) = d.geology.as_object_mut() { o.remove("volcanoes_aged"); } });
        println!("LD|ODD|volcanoes_aged absent from a stamped project|status {status}|warning {}|record {}|has a column {}", warn.is_some(), ws8.volcanoes_aged, ws8.geology.column().is_some());
        let (ws9, status, warn, ..) = reopen(&bytes, &|d| { if let Some(o) = d.geology.as_object_mut() { o.remove("volcanoes"); } });
        println!("LD|ODD|volcanoes table absent but the flag true|status {status}|warning {}|record {}|volcano table {}", warn.is_some(), ws9.volcanoes_aged, ws9.volcanoes.is_some());
    }
    // params.json oddities: whatever the save says of a fix, it is on after opening
    let odd = [serde_json::json!(false), serde_json::json!(0), serde_json::json!(0.0), serde_json::json!("false"), serde_json::Value::Null, serde_json::json!([]), serde_json::json!({}), serde_json::json!(-1), serde_json::json!(1e9)];
    for k in fixes {
        for v in &odd {
            let mut live = crate::params::defaults();
            let mut state = crate::params::save_state(&live);
            state[nat][k] = v.clone();
            (live.causal_tail, live.crater.own_age, live.volc.age_weathering) = (false, false, false);
            crate::params::apply_saved_state(&mut live, &state);
            ok(&format!("params.json {k} = {v}"), fixes.iter().all(|k| crate::params::get(&live, k) == Some(crate::params::Value::Bool(true))), String::new());
        }
    }
    for (what, state) in [("no native block", serde_json::json!({})), ("native block a string", serde_json::json!({ "cartalith": "x" })), ("state null", serde_json::Value::Null), ("native block an array", serde_json::json!({ "cartalith": [] }))] {
        let mut live = crate::params::defaults();
        (live.causal_tail, live.crater.own_age, live.volc.age_weathering) = (false, false, false);
        crate::params::apply_saved_state(&mut live, &state);
        ok(&format!("params.json: {what}"), live.causal_tail && live.crater.own_age && live.volc.age_weathering, String::new());
    }
}
