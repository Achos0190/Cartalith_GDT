//! LC-31's own counters, a child of the C-2 verifier's `c2v.rs` (wired by `wire.py`). Asserts nothing; prints `V|` lines.
//! Env: `V_WORLDS`, `V_ARMS` (today, c2, new, cap2 ...), `V_SNAP=1` (needed), `V_WHAT` (r rivers, p pits, f flats, c cuts, l lakes, w the worst cut, b breach fills, h hollows against C-2, l lakes C-2 has and this has not, t towns against C-2 (`towns` of `c2v.rs`), s the spots for the pictures, v the ground of the picture at `V_AT`).
use super::*;

fn one(w: &W, name: &str) -> (Arm, Option<cartalith_engine::CarveIn>) {
    // SAFETY: the harness runs with one test thread, and no other thread reads the environment while a world is not being generated.
    unsafe {
        std::env::set_var("V_RULE", name);
        // An arm `cap4` is the new rule with S22's notch four times as deep.
        std::env::set_var("V_CAP", name.strip_prefix("cap").unwrap_or("1"));
    }
    let a = arm(w, name != "today");
    (a, cartalith_engine::CARVE_IN.lock().unwrap().take())
}

/// How deep the river carve cuts, against the land it found, on the river's own line and beside it.
fn cuts(tag: &str, name: &str, a: &Arm, c: &cartalith_engine::CarveIn) {
    let (w, h) = (a.p.gw, a.p.gh);
    let k = a.snaps.iter().position(|(s, _, _)| *s == "river_carve").unwrap();
    let cut = &a.snaps[k].1;
    let m = |i: usize| (f64::from(c.field[i]) - f64::from(cut[i])) * mpu(a);
    let mut line = vec![false; w * h];
    for p in c.polys.iter().flatten() { line[p.1 as usize * w + p.0 as usize] = true; }
    let n = |on: bool, d: f64| (0..w * h).filter(|&i| line[i] == on && m(i) > d).count();
    let t = |on: bool| [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0].map(|d| n(on, d));
    let hw = c.half_ws.iter().copied().fold(0.0, f64::max);
    println!("V|{tag}|{name}|cuts|over 50,100,200,500,1000,2000 m|on_the_line={:?}|beside={:?}|line_cells={}|widest_half_w={hw:.2}|cell_m={:.0}|unit_m={:.0}", t(true), t(false), line.iter().filter(|x| **x).count(), a.p.map_width_km * 1000.0 / w as f64, mpu(a));
}

/// What S22 and the carve together took off each cell (in today's order they are not neighbours, so each against the land it found); the
/// closed hollows by depth, those the app draws a lake in apart; the mouths a river cannot leave by over four neighbours; and how much the
/// bed falls where the ground does not.
fn more(tag: &str, name: &str, a: &Arm, c: &cartalith_engine::CarveIn) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let at = |s: &str| a.snaps.iter().position(|(n, _, _)| *n == s).unwrap();
    let (b, k) = (at("late_belt_breach"), at("river_carve"));
    let off = |s: usize, i: usize| ((f64::from(a.snaps[s - 1].1[i]) - f64::from(a.snaps[s].1[i])) * mpu(a)).max(0.0);
    let both = [200.0, 500.0, 1000.0, 2000.0].map(|d| (0..w * h).filter(|&i| off(b, i) + off(k, i) > d).count());
    let f = &a.ws.field;
    let fin = filled(a, f);
    let deep = |i: usize| (f64::from(fin[i]) - f64::from(f[i])) * mpu(a);
    let (mut dry, mut wet) = ([0; 4], [0; 4]);
    for c in comps(&(0..w * h).map(|i| deep(i) > 5.0).collect::<Vec<_>>(), w, h, wrap) {
        let d = c.iter().map(|&i| deep(i)).fold(0.0, f64::max);
        let to = if c.iter().any(|&i| a.civ.water_bodies[i] == 2) { &mut wet } else { &mut dry };
        for (n, t) in to.iter_mut().zip([5.0, 20.0, 50.0, 100.0]) { *n += usize::from(d > t); }
    }
    let ch = a.ws.channels.as_ref().unwrap();
    let wat = water(a);
    let ends: Vec<usize> = (0..w * h).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && wat[i] == 0 && wat[ch.recv[i] as usize] == 1).collect();
    let shut: Vec<f64> = ends.iter().map(|&i| deep(i)).filter(|d| *d > 0.5).collect();
    // A channel of a single cell is no run (`trace_river_polylines` drops it), so no carve reaches it.
    let run: std::collections::HashSet<usize> = c.polys.iter().flatten().map(|p| p.1 as usize * w + p.0 as usize).collect();
    let no_run = ends.iter().filter(|&&i| deep(i) > 0.5 && !run.contains(&i)).count();
    // River cells that are the open sea in the finished world.
    let in_sea = (0..w * h).filter(|&i| ch.chan[i] != 0 && wat[i] == 1).count();
    let pre = &a.snaps[k - 1].1;
    let cell_km = a.p.map_width_km / w as f64;
    let mut falls: Vec<f64> = (0..w * h).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && ch.chan[ch.recv[i] as usize] != 0 && wat[i] == 0).filter_map(|i| {
        let r = ch.recv[i] as usize;
        let km = cell_km * if i % w != r % w && i / w != r / w { 2f64.sqrt() } else { 1.0 };
        let fall = |f: &[f32]| (f64::from(f[i]) - f64::from(f[r])) * mpu(a) / km;
        (fall(pre).abs() < 0.2).then(|| fall(&a.snaps[k].1))
    }).collect();
    falls.sort_by(f64::total_cmp);
    let q = |p: f64| falls.get(((falls.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(f64::NAN);
    println!("V|{tag}|{name}|more|breach_and_carve_over_200,500,1000,2000={both:?}|dry_hollows_over_5,20,50,100={dry:?}|with_a_lake={wet:?}|sea_mouths={}|shut={}|worst_shut_m={:.0}|shut_and_no_run={no_run}|river_cells_in_the_sea={in_sea}|bed_fall_on_level_ground_m_per_km n={} p5={:.2} p50={:.2} p95={:.2}", ends.len(), shut.len(), shut.iter().fold(0.0, |x: f64, y| x.max(*y)), falls.len(), q(0.05), q(0.5), q(0.95));
}

/// Land, lakes and closed hollows in one line, by the app's water map.
fn totals(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let lakes = comps(&a.civ.water_bodies.iter().map(|&c| c == 2).collect::<Vec<_>>(), w, h, wrap);
    let land = a.ws.field.iter().filter(|&&v| f64::from(v) >= a.ws.sea_level).count();
    let mean = a.ws.field.iter().filter(|&&v| f64::from(v) >= a.ws.sea_level).map(|&v| (f64::from(v) - a.ws.sea_level) * mpu(a)).sum::<f64>() / land as f64;
    let km2 = (a.p.map_width_km / w as f64).powi(2);
    println!("V|{tag}|{name}|totals|land={land}|land_share={:.4}|mean_land_m={mean:.1}|lakes={}|lake_cells={}|lake_km2={:.0}|one_cell={}|towns={}", land as f64 / (w * h) as f64, lakes.len(), lakes.iter().map(Vec::len).sum::<usize>(), lakes.iter().map(Vec::len).sum::<usize>() as f64 * km2, lakes.iter().filter(|l| l.len() == 1).count(), a.civ.settlements.len());
}

/// The run through the deepest cut on a river's line: land before, routing surface, bed, all in metres over the sea, and the land before the breach.
fn worst(tag: &str, name: &str, a: &Arm, c: &cartalith_engine::CarveIn) {
    let w = a.p.gw;
    let k = a.snaps.iter().position(|(s, _, _)| *s == "river_carve").unwrap();
    let b = a.snaps.iter().position(|(s, _, _)| *s == "late_belt_breach").unwrap();
    let (cut, bb) = (&a.snaps[k].1, &a.snaps[b - 1].1);
    let hm = |f: &[f32], i: usize| (f64::from(f[i]) - a.ws.sea_level) * mpu(a);
    let at = |p: &(f64, f64)| p.1 as usize * w + p.0 as usize;
    let dig = |i: usize| hm(&c.field, i) - hm(cut, i);
    let mut runs: Vec<(f64, usize)> = c.polys.iter().enumerate().map(|(r, p)| (p.iter().map(|q| dig(at(q))).fold(0.0, f64::max), r)).collect();
    runs.sort_by(|x, y| y.0.total_cmp(&x.0));
    for &(d, r) in runs.iter().take(3) {
        let p = &c.polys[r];
        let step = (p.len() / 45).max(1);
        let s: Vec<String> = p.iter().enumerate().filter(|(j, q)| j % step == 0 || dig(at(q)) == d).map(|(j, q)| { let i = at(q); format!("{j}@{},{}:{:.0}/{:.0}/{:.0}>{:.0} q{:.0}", i % w, i / w, hm(bb, i), hm(&c.field, i), c.lake_surface.as_ref().map_or(f64::NAN, |l| hm(l, i)), hm(cut, i), c.flow[i]) }).collect();
        println!("V|{tag}|{name}|deepest_run|deepest_m={d:.0}|points={}|half_w={:.2}|step@x,y:before the breach/before the carve/routing level>bed|{}", p.len(), c.half_ws[r], s.join(" "));
    }
}

/// What the dead-flat shelves of `flats` are made of: carved river bed, ground the breach raised, ground that was as flat before the breach.
fn shelves(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let at = |s: &str| a.snaps.iter().position(|(n, _, _)| *n == s).unwrap();
    let (b, c) = (at("late_belt_breach"), at("river_carve"));
    let flat_in = |f: &[f32]| -> Vec<bool> { (0..w * h).map(|i| f64::from(f[i]) > a.ws.sea_level + 20.0 / mpu(a) && a.civ.water_bodies[i] == 0 && nb(i, w, h, wrap, true).all(|j| (f64::from(f[j]) - f64::from(f[i])).abs() * mpu(a) < 0.5)).collect() };
    let (now, before, pre) = (flat_in(&a.ws.field), flat_in(&a.snaps[b - 1].1), flat_in(&a.snaps[c - 1].1));
    let mask = a.ws.river_mask.as_ref().unwrap();
    let up = |i: usize| (f64::from(a.snaps[b].1[i]) - f64::from(a.snaps[b - 1].1[i])) * mpu(a);
    let (mut raised, mut old, mut bed, mut rest) = (0, 0, 0, 0);
    for i in (0..w * h).filter(|&i| now[i]) { if up(i) > 5.0 { raised += 1 } else if before[i] { old += 1 } else if mask[i] != 0 { bed += 1 } else { rest += 1 } }
    let n = |v: &[bool]| v.iter().filter(|x| **x).count();
    println!("V|{tag}|{name}|shelves|flat_now={}|raised_by_the_breach={raised}|flat_before_the_breach_too={old}|carved_bed={bed}|else={rest}|flat_before_the_breach={}|flat_before_the_carve={}", n(&now), n(&before), n(&pre));
}

/// The hollows over 20 m deep of a finished land: lowest cell, depth, cells.
fn hollows(a: &Arm) -> Vec<(usize, f64, Vec<usize>)> {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let f = &a.ws.field;
    let fin = filled(a, f);
    let m = |i: usize| (f64::from(fin[i]) - f64::from(f[i])) * mpu(a);
    comps(&(0..w * h).map(|i| m(i) > 20.0).collect::<Vec<_>>(), w, h, wrap)
        .into_iter()
        .map(|c| { let low = *c.iter().min_by(|&&i, &&j| f[i].total_cmp(&f[j])).unwrap(); (low, m(low), c) })
        .collect()
}

/// Hollows `b` has and `a` has not (no hollow cell of `a` in them), and what stands there.
fn new_hollows(tag: &str, na: &str, nb_: &str, a: &Arm, b: &Arm) {
    let w = a.p.gw;
    let old: std::collections::HashSet<usize> = hollows(a).into_iter().flat_map(|h| h.2).collect();
    let ch = &b.ws.channels.as_ref().unwrap().chan;
    let at = |s: &str| b.snaps.iter().position(|(n, _, _)| *n == s).unwrap();
    let (pre, bb) = (&b.snaps[at("river_carve") - 1].1, &b.snaps[at("late_belt_breach") - 1].1);
    let was = filled(b, pre);
    let mut n = 0;
    let mut rows = vec![];
    for (low, d, c) in hollows(b) {
        if c.iter().any(|i| old.contains(i)) { continue; }
        n += 1;
        rows.push((c.len(), format!("[{},{} {d:.0} m {} cells chan {} carved {} lake {} volc {:.2} crater {:.2} depth_before_carve {:.0} land_before_breach {:.0} now {:.0} there {:.0}]", low % w, low / w, c.len(), c.iter().filter(|&&i| ch[i] != 0).count(), b.ws.river_mask.as_ref().unwrap()[low], c.iter().filter(|&&i| b.civ.water_bodies[i] == 2).count(), b.ws.volcanic_field[low], b.ws.impact_field[low], (f64::from(was[low]) - f64::from(pre[low])) * mpu(b), (f64::from(bb[low]) - b.ws.sea_level) * mpu(b), (f64::from(b.ws.field[low]) - b.ws.sea_level) * mpu(b), (f64::from(a.ws.field[low]) - b.ws.sea_level) * mpu(b))));
    }
    rows.sort_by_key(|r| std::cmp::Reverse(r.0));
    println!("V|{tag}|hollows_in_{nb_}_not_in_{na}|{n}|{}", rows.iter().take(16).map(|r| r.1.clone()).collect::<Vec<_>>().join(" "));
}

/// The bodies of ground the breach raised by over 50 m: size, how much, the greatest discharge that crosses them, and the way out of each
/// over the land before the breach (8-connected, from its lowest cell to the first cell lower than that).
fn fills(tag: &str, name: &str, a: &Arm, c: &cartalith_engine::CarveIn) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let b = a.snaps.iter().position(|(n, _, _)| *n == "late_belt_breach").unwrap();
    let (bb, ba) = (&a.snaps[b - 1].1, &a.snaps[b].1);
    let up = |i: usize| (f64::from(ba[i]) - f64::from(bb[i])) * mpu(a);
    let hm = |i: usize| (f64::from(bb[i]) - a.ws.sea_level) * mpu(a);
    let mut cs = comps(&(0..w * h).map(|i| up(i) > 50.0).collect::<Vec<_>>(), w, h, wrap);
    cs.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let bins = |d: f64| cs.iter().filter(|c| c.len() as f64 > d).count();
    println!("V|{tag}|{name}|fills|bodies={}|over_10_cells={}|over_100={}|over_1000={}", cs.len(), bins(10.0), bins(100.0), bins(1000.0));
    for body in cs.iter().take(8) {
        let low = *body.iter().min_by(|&&i, &&j| bb[i].total_cmp(&bb[j])).unwrap();
        let q = body.iter().map(|&i| c.flow[i]).fold(0f32, f32::max);
        let mut from = HashMap::from([(low, low)]);
        let key = |i: usize| std::cmp::Reverse((f64::from(bb[i]) * 1e9) as i64);
        let mut heap = std::collections::BinaryHeap::from([(key(low), low)]);
        let mut end = low;
        while let Some((_, i)) = heap.pop() {
            end = i;
            if bb[i] < bb[low] || i / w == 0 || i / w == h - 1 || i % w == 0 || i % w == w - 1 { break; }
            for j in nb(i, w, h, wrap, true).collect::<Vec<_>>() { from.entry(j).or_insert_with(|| { heap.push((key(j), j)); i }); }
        }
        let mut path = vec![end];
        while from[path.last().unwrap()] != *path.last().unwrap() { path.push(from[path.last().unwrap()]); }
        path.reverse();
        let top = path.iter().map(|&i| hm(i)).fold(f64::MIN, f64::max);
        let over = |d: f64| path.iter().filter(|&&i| hm(i) > hm(low) + d).count();
        println!("V|{tag}|{name}|fill|cells={}|lowest={},{}|land_m={:.0}|raised_max_m={:.0}|q_cells={q:.0}|way_out: sill_m={top:.0} length={} cells_over_the_floor_by_10m={} 50m={} 100m={}|heights {}", body.len(), low % w, low / w, hm(low), body.iter().map(|&i| up(i)).fold(0.0, f64::max), path.len(), over(10.0), over(50.0), over(100.0), path.iter().step_by((path.len() / 40).max(1)).map(|&i| format!("{:.0}", hm(i))).collect::<Vec<_>>().join(" "));
    }
}

/// The lakes of `a` that `b` does not draw, 100 cells and more: over a lake's own cells, both worlds' median land before the breach, before
/// the carve and at the end, how deep the hollow is, and the greatest discharge in it, which is what the water balance feeds it with.
fn lost(tag: &str, a: &Arm, b: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let on: Vec<bool> = a.civ.water_bodies.iter().map(|&c| c == 2).collect();
    let mut cs = comps(&on, w, h, wrap);
    cs.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let (fa, fb) = (filled(a, &a.ws.field), filled(b, &b.ws.field));
    let mid = |c: &[usize], f: &[f32], z: &Arm| { let mut v: Vec<f64> = c.iter().map(|&i| (f64::from(f[i]) - z.ws.sea_level) * mpu(z)).collect(); v.sort_by(f64::total_cmp); v[v.len() / 2] };
    for c in cs.iter().filter(|c| c.len() >= 100 && c.iter().filter(|&&i| b.civ.water_bodies[i] == 2).count() * 10 < c.len() * 7).take(8) {
        let row = |z: &Arm, fin: &[f32]| {
            let at = |s: &str| z.snaps.iter().position(|(n, _, _)| *n == s).unwrap();
            let q = c.iter().map(|&i| z.ws.flow_discharge[i]).fold(0f32, f32::max);
            let class = [0u8, 1, 2].map(|k| c.iter().filter(|&&i| z.civ.water_bodies[i] == k).count());
            let lake_depth = c.iter().filter(|&&i| f64::from(fin[i] - z.ws.field[i]) > 0.004).count();
            format!("land before the breach {:.0}, before the carve {:.0}, at the end {:.0}, water level {:.0} m; cells deep enough {lake_depth}; under the sea {}; greatest discharge {q:.0}; dry/sea/lake {class:?}", mid(c, &z.snaps[at("late_belt_breach") - 1].1, z), mid(c, &z.snaps[at("river_carve") - 1].1, z), mid(c, &z.ws.field, z), mid(c, fin, z), c.iter().filter(|&&i| f64::from(z.ws.field[i]) < z.ws.sea_level).count())
        };
        println!("V|{tag}|lost_lake|cells={}|about {},{}|C-2: {}|new: {}", c.len(), c[0] % w, c[0] / w, row(a, &fa), row(b, &fb));
    }
}

/// The ground in the window of a 16-times picture around `V_AT=x,y`: how steep it is, how much of it the carve touched, and one row through
/// its middle: land before the breach / before the carve / at the end, m.
fn window(tag: &str, name: &str, a: &Arm) {
    let w = a.p.gw;
    let at = env("V_AT").unwrap();
    let (x, y) = at.split_once(',').unwrap();
    let (cx, cy) = (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap());
    let snap = |s: &str, back: usize| &a.snaps[a.snaps.iter().position(|(n, _, _)| *n == s).unwrap() - back].1;
    let (bb, pre) = (snap("late_belt_breach", 1), snap("river_carve", 1));
    let m = |f: &[f32], i: usize| (f64::from(f[i]) - a.ws.sea_level) * mpu(a);
    let cell = a.p.map_width_km * 1000.0 / w as f64;
    let cells: Vec<usize> = (cy - 49..cy + 49).flat_map(|y| (cx - 64..cx + 64).map(move |x| y * w + x)).collect();
    let steep = |f: &[f32]| { let mut s: Vec<f64> = cells.iter().map(|&i| ((m(f, i + 1) - m(f, i - 1)).hypot(m(f, i + w) - m(f, i - w)) / 2.0 / cell).atan().to_degrees()).collect(); s.sort_by(f64::total_cmp); format!("{:.0}/{:.0} over 45 deg {:.0} %", s[s.len() / 2], s[s.len() * 9 / 10], 100.0 * s.iter().filter(|v| **v > 45.0).count() as f64 / s.len() as f64) };
    let mask = a.ws.river_mask.as_ref().unwrap();
    println!("V|{tag}|{name}|window|slope median/p90: before the breach {}, before the carve {}, at the end {}|carved {:.0} %|median height {:.0}|row {}", steep(bb), steep(pre), steep(&a.ws.field), 100.0 * cells.iter().filter(|&&i| mask[i] != 0).count() as f64 / cells.len() as f64,
        { let mut v: Vec<f64> = cells.iter().map(|&i| m(&a.ws.field, i)).collect(); v.sort_by(f64::total_cmp); v[v.len() / 2] },
        (cx - 64..cx + 64).step_by(4).map(|x| { let i = cy * w + x; format!("{:.0}/{:.0}/{:.0}", m(bb, i), m(pre, i), m(&a.ws.field, i)) }).collect::<Vec<_>>().join(" "));
}

/// The places for the pictures, as cells: `slot`, the 32-cell block the earlier sheets showed (`causal_frames.rs`: where C-2 cut its rivers
/// deepest under today's land, in sum); `lowland`, among blocks that are all land, hold 20 river cells and lie within 60 m before the carve,
/// the one C-2 cuts most.
fn spots(tag: &str, today: &Arm, c2: &Arm) {
    let (w, h) = (today.p.gw, today.p.gh);
    let k = c2.snaps.iter().position(|(s, _, _)| *s == "river_carve").unwrap();
    let pre = &c2.snaps[k - 1].1;
    let (mask, sea, ch) = (c2.ws.river_mask.as_ref().unwrap(), c2.ws.sea_level, &c2.ws.channels.as_ref().unwrap().chan);
    let (mut slot, mut low) = ((0.0, 0, 0), (0.0, 0, 0));
    for by in 2..h / 32 - 2 {
        for bx in 2..w / 32 - 2 {
            let cells: Vec<usize> = (0..1024).map(|j| (by * 32 + j / 32) * w + bx * 32 + j % 32).collect();
            let dig = |f: &[f32]| cells.iter().filter(|&&i| f64::from(c2.ws.field[i]) > sea && mask[i] != 0).map(|&i| ((f64::from(f[i]) - f64::from(c2.ws.field[i])) * mpu(c2)).max(0.0)).sum::<f64>();
            let s = dig(&today.ws.field);
            if s > slot.0 { slot = (s, bx * 32 + 16, by * 32 + 16); }
            let (lo, hi) = cells.iter().fold((f64::MAX, f64::MIN), |(a, b), &i| (a.min(f64::from(pre[i])), b.max(f64::from(pre[i]))));
            if lo > sea && (hi - lo) * mpu(c2) < 60.0 && cells.iter().filter(|&&i| ch[i] != 0).count() >= 20 {
                let s = dig(pre);
                if s > low.0 { low = (s, bx * 32 + 16, by * 32 + 16); }
            }
        }
    }
    println!("V|{tag}|both|spots|slot={},{}|lowland={},{} (dug {:.0} km of cells)", slot.1, slot.2, low.1, low.2, low.0 / 1000.0);
}

#[test]
#[ignore = "a measurement; run by hand"]
fn lc31_measure() {
    let what = env("V_WHAT").unwrap_or_else(|| "rpfcl".into());
    let arms = env("V_ARMS").unwrap_or_else(|| "today,c2,new".into());
    let only = env("V_WORLDS").expect("V_WORLDS");
    for w in WORLDS.iter().filter(|w| only.split(',').any(|t| t == w.0)) {
        if what.contains('s') { spots(w.0, &one(w, "today").0, &one(w, "c2").0); }
        let mut c2: Option<Arm> = None;
        for name in arms.split(',').filter(|a| !a.is_empty() && *a != "none") {
            let (mut a, c) = one(w, name);
            let c = c.expect("V_SNAP=1");
            totals(w.0, name, &a);
            more(w.0, name, &a, &c);
            if what.contains('c') { cuts(w.0, name, &a, &c); }
            if what.contains('r') { rivers(w.0, name, &a); }
            if what.contains('p') { pits(w.0, name, &a); }
            if what.contains('f') { flats(w.0, name, &a); shelves(w.0, name, &a); }
            if what.contains('w') { worst(w.0, name, &a, &c); }
            if what.contains('v') { window(w.0, name, &a); }
            if what.contains('b') { fills(w.0, name, &a, &c); }
            if what.contains('l') && let Some(o) = &c2 { lost(w.0, o, &a); }
            if what.contains('t') && name == "new" && let Some(mut o) = c2.take() {
                (o.snaps, a.snaps) = (vec![], vec![]);
                towns(w.0, &mut o, &mut a);
            }
            if what.contains('h') || what.contains('l') || what.contains('t') {
                if what.contains('h') && let Some(o) = &c2 { new_hollows(w.0, "c2", name, o, &a); new_hollows(w.0, name, "c2", &a, o); }
                if name == "c2" { c2 = Some(a); }
            }
        }
    }
}
