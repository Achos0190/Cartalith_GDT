//! The verifier's own measurement of C-2 (Ruling LC item 31). A throw-away test module of `cartalith-godot`, wired in by `wire.py`,
//! which also makes the tails keep the land after every stage (`cartalith_engine::SNAP`). Shares no code with the lane's
//! `causal_measure.rs`. Asserts nothing; prints `V|` lines. Env: `V_WORLDS` (tags), `V_GW`, `V_ROCK=1`, `V_WHAT` (r,l,i,t,m), `V_SNAP=1`.
use cartalith_engine::{WorldParams, WorldState, WorldStructureParams};
use std::collections::HashMap;

#[path = "edits.rs"]
mod edits;
#[path = "load.rs"]
mod load;

/// Tag, seed, km, belt world, latitudes.
type W = (&'static str, i32, f64, bool, Option<(f64, f64)>);
/// Own worlds first (none of the lane's seeds), then the lane's worlds where it reports a loss or a big change of the town count.
const WORLDS: &[W] = &[
    ("v800b", 24601, 800.0, true, None), ("v1600b", 9001, 1600.0, true, None), ("v3200b", 555, 3200.0, true, None),
    ("v40k", 2718, 40_075.0, true, None), ("v800c", 404, 800.0, false, None), ("v400c", 1999, 400.0, false, None),
    ("vice800", 24601, 800.0, true, Some((80.0, 60.0))), ("vice2400", 17, 2400.0, false, Some((74.0, 50.0))),
    ("vwarm800", 555, 800.0, true, Some((15.0, 0.0))),
    ("b800_71077345", 71_077_345, 800.0, true, None), ("c800_12345", 12345, 800.0, false, None), ("near150_4242", 4242, 150.0, false, None),
    ("b1600_810621", 810_621, 1600.0, true, None), ("b800_4242", 4242, 800.0, true, None), ("w40k_810621", 810_621, 40_075.0, true, None),
    ("w40k_31337", 31337, 40_075.0, true, None), ("b3200_4242", 4242, 3200.0, true, None), ("b800_810621", 810_621, 800.0, true, None),
    ("b3200_810621", 810_621, 3200.0, true, None), ("b3200_31337", 31337, 3200.0, true, None),
    ("near60_4242", 4242, 60.0, false, None),
];

fn env(k: &str) -> Option<String> { std::env::var(k).ok().filter(|v| !v.is_empty()) }

/// The app's own parameters for a world, the order set last.
fn params(w: &W, causal: bool) -> WorldParams {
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
    if env("V_ROCK").is_some() { p.geology_processes = true; }
    p.causal_tail = causal;
    cartalith_engine::resolve_peak(&mut p);
    p
}

type Snaps = Vec<(&'static str, Vec<f32>, Vec<f32>)>;
struct Arm { p: WorldParams, ws: WorldState, civ: crate::CivData, snaps: Snaps }

fn civ_of(ws: &WorldState, p: &WorldParams) -> crate::CivData {
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    crate::compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}
fn arm(w: &W, causal: bool) -> Arm {
    let p = params(w, causal);
    cartalith_engine::SNAP.lock().unwrap().clear();
    let ws = cartalith_engine::generate_terrain(&p);
    let snaps = std::mem::take(&mut *cartalith_engine::SNAP.lock().unwrap());
    let civ = civ_of(&ws, &p);
    Arm { p, ws, civ, snaps }
}

/// 4- (`diag` false) or 8-neighbours.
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
/// Own water map: 0 land, 1 open sea (a below-sea body that touches the map's border, or holds over 0.2 % of the map), 2 lake the
/// app draws, 3 below-sea hollow that is neither.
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
/// Chebyshev distance in cells to the nearest cell of `on`, up to `cap`.
fn dist(on: &[bool], w: usize, h: usize, wrap: bool, cap: u32) -> Vec<u32> {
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
fn mpu(a: &Arm) -> f64 { a.p.peak_m / (1.0 - a.ws.sea_level) }

/// Which mouth every channel cell drains to, and each mouth's size.
fn mouths(recv: &[i32], chan: &[u8]) -> (Vec<usize>, HashMap<usize, usize>) {
    let n = chan.len();
    let mut m = vec![usize::MAX; n];
    for s in (0..n).filter(|&i| chan[i] != 0) {
        let mut path = vec![];
        let mut i = s;
        let end = loop {
            if m[i] != usize::MAX { break m[i]; }
            path.push(i);
            let r = recv[i];
            if r < 0 || chan[r as usize] == 0 || path.len() > n { break i; }
            i = r as usize;
        };
        for i in path { m[i] = end; }
    }
    let mut size = HashMap::new();
    for i in (0..n).filter(|&i| chan[i] != 0) { *size.entry(m[i]).or_insert(0) += 1; }
    (m, size)
}

fn rivers(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let n = w * h;
    let wat = water(a);
    let ch = a.ws.channels.as_ref().unwrap();
    let (mask, floor, order) = (a.ws.river_mask.as_ref().unwrap(), a.ws.river_floor.as_ref().unwrap(), a.ws.stream_order.as_ref().unwrap());
    let f = &a.ws.field;
    let dw = dist(&wat.iter().map(|&c| c == 1 || c == 2).collect::<Vec<_>>(), w, h, wrap, 40);
    let border = |i: usize| i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1));
    let (mut sea, mut lake, mut sunk, mut edge, mut beside, mut dry) = (0, 0, 0, 0, 0, vec![]);
    for i in (0..n).filter(|&i| ch.chan[i] != 0) {
        let r = ch.recv[i];
        if r >= 0 && ch.chan[r as usize] != 0 { continue; }
        let e = if r >= 0 { r as usize } else { i };
        match wat[e] {
            1 => sea += 1,
            2 => lake += 1,
            3 => sunk += 1,
            _ if border(e) || border(i) => edge += 1,
            _ if r < 0 && nb(i, w, h, wrap, true).any(|j| wat[j] == 1 || wat[j] == 2) => beside += 1,
            _ => dry.push(dw[e]),
        }
    }
    dry.sort_unstable();
    let g = |lo: u32, hi: u32| dry.iter().filter(|&&d| d >= lo && d <= hi).count();
    let (_, size) = mouths(&ch.recv, &ch.chan);
    let tiny = size.values().filter(|&&s| s <= 3).count();
    // Uphill: the land rises along the river (a dome or a maar standing in a traced bed would show here).
    let up: Vec<f64> = (0..n)
        .filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && ch.chan[ch.recv[i] as usize] != 0 && wat[i] == 0 && wat[ch.recv[i] as usize] == 0)
        .map(|i| (f64::from(f[ch.recv[i] as usize]) - f64::from(f[i])) * mpu(a))
        .filter(|d| *d > 0.5)
        .collect();
    let bed_off = (0..n).filter(|&i| mask[i] != 0 && floor[i] != f[i]).count();
    let bed_off10 = (0..n).filter(|&i| mask[i] != 0 && (f64::from(floor[i]) - f64::from(f[i])).abs() * mpu(a) > 10.0).count();
    let lifted = (0..n).filter(|&i| mask[i] != 0 && f64::from(floor[i]) <= a.ws.sea_level && f64::from(f[i]) > a.ws.sea_level).count();
    // A river that runs into a lake and nothing runs out of it.
    let lakes = comps(&wat.iter().map(|&c| c == 2).collect::<Vec<_>>(), w, h, wrap);
    let (mut fed, mut shut) = (0, 0);
    for l in &lakes {
        let set: std::collections::HashSet<usize> = l.iter().copied().collect();
        let into = l.iter().any(|&i| nb(i, w, h, wrap, true).any(|j| ch.chan[j] != 0 && !set.contains(&j) && ch.recv[j] >= 0 && set.contains(&(ch.recv[j] as usize))));
        let out = l.iter().any(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && !set.contains(&(ch.recv[i] as usize)));
        fed += usize::from(into);
        shut += usize::from(into && !out);
    }
    let seam = (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0 && (i % w).abs_diff(ch.recv[i] as usize % w) > 1).count();
    let seam_dry = if wrap { (0..n).filter(|&i| ch.chan[i] != 0 && (i % w < 2 || i % w >= w - 2) && wat[i] == 0 && (ch.recv[i] < 0 || ch.chan[ch.recv[i] as usize] == 0) && dw[i] > 1).count() } else { 0 };
    let maxo = order.iter().max().unwrap();
    println!(
        "V|{tag}|{name}|rivers|channel_cells={}|carved={}|mouths={}|mouths_of_3_cells_or_less={tiny}|max_order={maxo}|end_sea={sea}|end_lake={lake}|end_sunken_hollow={sunk}|end_map_edge={edge}|end_beside_water={beside}|END_DRY={}|dry_gap_1={}|gap_2={}|gap_3_5={}|gap_6_40={}|gap_over_40={}|uphill_steps={}|uphill_max_m={:.0}|bed_not_land={bed_off}|bed_off_10m={bed_off10}|lifted_mouth_cells={lifted}|lakes_fed={fed}|lakes_fed_no_outlet={shut}|links_over_seam={seam}|dry_ends_at_seam={seam_dry}",
        ch.chan.iter().filter(|c| **c != 0).count(),
        mask.iter().filter(|c| **c != 0).count(),
        size.len(),
        dry.len(),
        g(1, 1),
        g(2, 2),
        g(3, 5),
        g(6, 40),
        dry.iter().filter(|d| **d > 40).count(),
        up.len(),
        up.iter().fold(0.0, |x: f64, y| x.max(*y))
    );
    // Straight short rivers, my own count: a whole river without a tributary, 4 cells or more, over 90 % of its steps one way; its mouth at the
    // water (within a cell), and within 6 cells.
    let mut inflow = vec![0u8; n];
    for i in (0..n).filter(|&i| ch.chan[i] != 0 && ch.recv[i] >= 0) { inflow[ch.recv[i] as usize] = inflow[ch.recv[i] as usize].saturating_add(1); }
    let mut st = [0usize; 2];
    let mut plain = [0usize; 2];
    for (&e, &s) in &size {
        if s < 4 { continue; }
        let mut run = vec![e];
        loop {
            let at = *run.last().unwrap();
            if inflow[at] != 1 { break; }
            match nb(at, w, h, wrap, true).find(|&j| ch.chan[j] != 0 && ch.recv[j] == at as i32) { Some(u) => run.push(u), None => break }
        }
        if run.len() != s { continue; }
        let step = |a: usize, b: usize| ((a % w) as i64 - (b % w) as i64, (a / w) as i64 - (b / w) as i64);
        let steps: Vec<_> = run.windows(2).map(|q| step(q[0], q[1])).collect();
        let best = steps.iter().map(|s| steps.iter().filter(|t| *t == s).count()).max().unwrap_or(0);
        plain[0] += usize::from(dw[e] <= 1);
        plain[1] += usize::from(dw[e] <= 6);
        if best * 10 >= steps.len() * 9 { st[0] += usize::from(dw[e] <= 1); st[1] += usize::from(dw[e] <= 6); }
    }
    println!("V|{tag}|{name}|straight|mouth_at_the_water={}|mouth_within_6_cells={}|of_all_plain_ones={}|within_6={}", st[0], st[1], plain[0], plain[1]);
}

/// What of the old rivers is not there any more, and the other way round.
fn vanished(tag: &str, a: &Arm, b: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    for (what, u, v) in [("old_not_in_new", a, b), ("new_not_in_old", b, a)] {
        let (cu, cv) = (u.ws.channels.as_ref().unwrap(), v.ws.channels.as_ref().unwrap());
        let near = dist(&cv.chan.iter().map(|c| *c != 0).collect::<Vec<_>>(), w, h, wrap, 3);
        let (m, size) = mouths(&cu.recv, &cu.chan);
        let mut kept: HashMap<usize, usize> = HashMap::new();
        for i in (0..w * h).filter(|&i| cu.chan[i] != 0) { if near[i] <= 3 { *kept.entry(m[i]).or_insert(0) += 1; } }
        let gone: Vec<(usize, usize)> = size.iter().filter(|&(e, s)| *s >= 10 && kept.get(e).copied().unwrap_or(0) * 2 < *s).map(|(e, s)| (*s, *e)).collect();
        let cells = (0..w * h).filter(|&i| cu.chan[i] != 0 && near[i] > 3).count();
        let mut big: Vec<(f32, usize)> = size.keys().map(|&e| (u.ws.flow_discharge[e], e)).collect();
        big.sort_by(|x, y| y.0.total_cmp(&x.0));
        // The largest twenty: is there a mouth of the other world within 12 cells carrying at least half as much?
        let mv = mouths(&cv.recv, &cv.chan).1;
        let gap = |e: usize, o: usize| { let dx = (e % w).abs_diff(o % w); let dx = if wrap { dx.min(w - dx) } else { dx }; dx.max((e / w).abs_diff(o / w)) };
        let far: Vec<String> = big.iter().take(20).filter(|(q, e)| !mv.keys().any(|&o| gap(*e, o) <= 12 && v.ws.flow_discharge[o] * 2.0 >= *q)).map(|(q, e)| format!("({},{}) q{q:.0}", e % w, e / w)).collect();
        println!("V|{tag}|{what}|cells_over_3_away={cells}|rivers_of_10_cells_or_more={}|of_them_mostly_gone={}|largest_gone={:?}|top20_mouths_moved={}|{}", size.values().filter(|s| **s >= 10).count(), gone.len(), gone.iter().max().map(|g| (g.0, g.1 % w, g.1 / w)), far.len(), far.join(" "));
    }
}

/// Lakes that went: size, and at the lake's deepest cell the bed and the spill level after every stage of each order.
fn lakes(tag: &str, a: &Arm, b: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    for (what, u, v) in [("lost", a, b), ("new", b, a)] {
        let on: Vec<bool> = u.civ.water_bodies.iter().map(|&c| c == 2).collect();
        let mut cs = comps(&on, w, h, wrap);
        println!("V|{tag}|lakes_{what}|bodies={}|cells={}", cs.len(), cs.iter().map(Vec::len).sum::<usize>());
        cs.sort_by_key(|c| std::cmp::Reverse(c.len()));
        for c in cs.iter().filter(|c| c.len() >= 40 && c.iter().filter(|&&i| v.civ.water_bodies[i] == 2).count() * 5 < c.len()).take(6) {
            let hm = |x: &Arm, f: &[f32], i: usize| (f64::from(f[i]) - x.ws.sea_level) * mpu(x);
            let low = *c.iter().min_by(|&&i, &&j| u.ws.field[i].total_cmp(&u.ws.field[j])).unwrap();
            println!("V|{tag}|lake_{what}|cells={}|deepest_at={},{}|bed_here_m={:.0}|bed_there_m={:.0}|spill_here_m={:.1}|spill_there_m={:.1}|volcanic={:.2}|q_here={:.0}|q_there={:.0}", c.len(), low % w, low / w, hm(u, &u.ws.field, low), hm(v, &v.ws.field, low), spill(u, &u.ws.field, low), spill(v, &v.ws.field, low), u.ws.volcanic_field[low], u.ws.flow_discharge[low], v.ws.flow_discharge[low]);
            for (nm, x) in [("before", a), ("after", b)] {
                let row: Vec<String> = x.snaps.iter().map(|(s, f, _)| format!("{s}:{:.0}/{:.0}", hm(x, f, low), spill(x, f, low))).collect();
                println!("V|{tag}|lake_{what}_history|{nm}|bed/spill {}", row.join(" "));
            }
        }
    }
}
/// The level (metres over the sea) at which water poured on `s` leaves the hollow it stands in: a flood from `s` that ends at the sea, the
/// border, or the first cell lower than `s` itself.
fn spill(a: &Arm, f: &[f32], s: usize) -> f64 {
    let (w, h, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    let mut seen = std::collections::HashSet::from([s]);
    let key = |v: f32| std::cmp::Reverse((f64::from(v) * 1e9) as i64);
    let mut heap = std::collections::BinaryHeap::from([(key(f[s]), s)]);
    let mut top = f64::from(f[s]);
    while let Some((_, i)) = heap.pop() {
        if f[i] < f[s] { break; }
        top = top.max(f64::from(f[i]));
        if f64::from(f[i]) <= sea || i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1)) { break; }
        for j in nb(i, w, h, wrap, false).collect::<Vec<_>>() { if seen.insert(j) { heap.push((key(f[j]), j)); } }
    }
    (top - sea) * mpu(a)
}

/// The owner's condition. The land just before and just after the ice comes from the snapshots; the climate it should have read is worked
/// out here from that land; the drawn ice from the renderer, against the climate of the finished land.
fn ice(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap, sea) = (a.p.gw, a.p.gh, a.p.world, a.ws.sea_level);
    // The reference order's rock ice runs inside the carve block.
    let stage = if a.p.geology_processes && !a.p.causal_tail { "rock_glacial" } else { "glacial_pass" };
    let k = a.snaps.iter().position(|(s, _, _)| *s == stage).unwrap();
    let (pre, post, given) = (&a.snaps[k - 1].1, &a.snaps[k].1, &a.snaps[k - 1].2);
    let temp = |f: &[f32]| {
        let (mut t, mut r, mut q) = (vec![], vec![], vec![]);
        cartalith_engine::refresh_climate(&a.p, sea, f, &cartalith_engine::climate_params_for(&a.p, sea), &cartalith_engine::weather_params_for(&a.p, sea), &mut t, &mut r, &mut q);
        t
    };
    let lat = |y: usize| cartalith_climate::lat_at(y, h, wrap, a.p.climate.lat_n, a.p.climate.lat_s).abs();
    let may = |f: &[f32], t: &[f32]| -> Vec<bool> { (0..w * h).map(|i| t[i] < 0.0 && (f64::from(f[i]) - sea) * mpu(a) >= cartalith_engine::snap_ela(lat(i / w)) - 1.0).collect() };
    let t_pre = temp(pre);
    let own = may(pre, &t_pre);
    let d = dist(&own, w, h, wrap, 40);
    let cut: Vec<usize> = (0..w * h).filter(|&i| post[i] < pre[i]).collect();
    let given_off = (0..w * h).filter(|&i| (given[i] - t_pre[i]).abs() > 0.01).count();
    let given_max = (0..w * h).map(|i| (given[i] - t_pre[i]).abs()).fold(0f32, f32::max);
    println!(
        "V|{tag}|{name}|ice_cut|ice_ground={}|cut={}|cut_over_1_cell_from_ice_ground={}|furthest={}|warmest_cut_C={:.2}|temp_handed_differs={given_off}|by_up_to_C={given_max:.2}|ice_ground_not_cut={}",
        own.iter().filter(|o| **o).count(),
        cut.len(),
        cut.iter().filter(|&&i| d[i] > 1).count(),
        cut.iter().map(|&i| d[i]).max().unwrap_or(0),
        cut.iter().map(|&i| t_pre[i]).fold(-99f32, f32::max),
        (0..w * h).filter(|&i| own[i] && post[i] >= pre[i]).count()
    );
    let dm = |i: usize| (f64::from(pre[i]) - f64::from(post[i])) * mpu(a);
    println!("V|{tag}|{name}|ice_volume|cells_cut_over_1m={}|over_20m={}|over_100m={}|sum_km_of_cells={:.1}|raised_over_1m={}", cut.iter().filter(|&&i| dm(i) > 1.0).count(), cut.iter().filter(|&&i| dm(i) > 20.0).count(), cut.iter().filter(|&&i| dm(i) > 100.0).count(), cut.iter().map(|&i| dm(i)).sum::<f64>() / 1000.0, (0..w * h).filter(|&i| dm(i) < -1.0).count());
    let rows = cartalith_engine::glacial_ela_rows(h, wrap, sea, &a.p);
    let pot = crate::render::build_glacier_potential_rows(&a.ws.field, &a.ws.temperature, Some(&a.ws.flow_discharge), w, h, &rows, a.p.map_width_km / w as f64, wrap);
    let t_end = temp(&a.ws.field);
    let d = dist(&may(&a.ws.field, &t_end), w, h, wrap, 40);
    let drawn: Vec<usize> = (0..w * h).filter(|&i| pot[i] > 0.004).collect();
    let c = dist(&(0..w * h).map(|i| post[i] < pre[i]).collect::<Vec<_>>(), w, h, wrap, 3);
    println!(
        "V|{tag}|{name}|ice_drawn|cells={}|over_1_cell_from_ice_ground={}|furthest={}|stored_temp_off={}|drawn_where_the_ice_never_cut={}|cut_cells_warm_now={}",
        drawn.len(),
        drawn.iter().filter(|&&i| d[i] > 1).count(),
        drawn.iter().map(|&i| d[i]).max().unwrap_or(0),
        (0..w * h).filter(|&i| (a.ws.temperature[i] - t_end[i]).abs() > 0.01).count(),
        drawn.iter().filter(|&&i| c[i] > 1).count(),
        cut.iter().filter(|&&i| t_end[i] >= 0.0).count()
    );
}

/// Maars and domes after the carve: is the ring cut, does a river cell stand on it, is a maar still a hollow?
fn vents(tag: &str, name: &str, a: &Arm) {
    use cartalith_terrain::EdificeKind::{Dome, Maar};
    let (w, h) = (a.p.gw, a.p.gh);
    let carve = a.snaps.iter().position(|(s, _, _)| *s == "river_carve").unwrap();
    let ch = &a.ws.channels.as_ref().unwrap().chan;
    let (mut n, mut chan_in, mut rim, mut worst, mut open) = (0, 0, 0, 0.0f64, 0);
    for e in a.ws.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice()).iter().filter(|e| matches!(e.kind, Some(Maar | Dome))) {
        n += 1;
        let maar = e.kind == Some(Maar);
        let r = if maar { e.r / cartalith_terrain::volcano_kinds::MAAR_OUTER } else { e.r };
        let to = |i: usize| ((i % w) as f64 - e.cx.trunc()).hypot((i / w) as f64 - e.cy.trunc());
        let cells: Vec<usize> = (0..w * h).filter(|&i| to(i) <= e.r.max(1.0)).collect();
        chan_in += usize::from(cells.iter().any(|&i| to(i) <= r && ch[i] != 0));
        let before = &a.snaps[carve - 1].1;
        let cut = cells.iter().map(|&i| (f64::from(before[i]) - f64::from(a.ws.field[i])) * mpu(a)).fold(0.0, f64::max);
        rim += usize::from(cut > 5.0);
        worst = worst.max(cut);
        if maar {
            let c = e.cy as usize * w + e.cx as usize;
            open += usize::from(spill(a, &a.ws.field, c) - (f64::from(a.ws.field[c]) - a.ws.sea_level) * mpu(a) < 5.0);
        }
    }
    println!("V|{tag}|{name}|vents|domes_and_maars={n}|river_cell_inside={chan_in}|ring_cut_over_5m={rim}|deepest_ring_cut_m={worst:.0}|maars_no_longer_a_hollow={open}");
}

/// Towns: how many stand where one stood, and which of the world's inputs moves them. Worlds are mixed from the two arms, one input at a
/// time, and the shipped civilisation is run on each. The controls: the same world twice, and one whose discharge is one ulp up everywhere.
fn towns(tag: &str, a: &mut Arm, b: &mut Arm) {
    type P = Vec<(usize, usize)>;
    let at = |c: &crate::CivData| -> P { c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect() };
    let gap = |p: &(usize, usize), o: &(usize, usize)| (p.0 as f64 - o.0 as f64).hypot(p.1 as f64 - o.1 as f64);
    let far = |p: &(usize, usize), q: &P| q.iter().map(|o| (gap(p, o) * 10.0).round() as i64).min().unwrap_or(9999);
    let same = |x: &P, y: &P| y.iter().filter(|p| far(p, x) <= 30).count();
    let (ta, tb) = (at(&a.civ), at(&b.civ));
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    println!("V|{tag}|towns|before={}|after={}|within_3_cells={}|run_twice_equal={}", ta.len(), tb.len(), same(&ta, &tb), at(&civ_of(&a.ws, &a.p)) == ta);
    let ulp: Vec<f32> = a.ws.flow_discharge.iter().map(|q| f32::from_bits(q.to_bits() + 1)).collect();
    let keep = std::mem::replace(&mut a.ws.flow_discharge, std::sync::Arc::new(ulp));
    let t = at(&civ_of(&a.ws, &a.p));
    a.ws.flow_discharge = keep;
    println!("V|{tag}|towns_control|discharge one ulp up: {} towns, {} within 3 cells", t.len(), same(&ta, &t));
    for what in ["field", "discharge", "climate", "channels", "field+channels", "field+channels+discharge", "all"] {
        let sw = |a: &mut Arm, b: &mut Arm| {
            let all = what == "all";
            if all || what.contains("field") { std::mem::swap(&mut a.ws.field, &mut b.ws.field); }
            if all || what.contains("discharge") { std::mem::swap(&mut a.ws.flow_discharge, &mut b.ws.flow_discharge); }
            if all || what == "climate" {
                std::mem::swap(&mut a.ws.temperature, &mut b.ws.temperature);
                std::mem::swap(&mut a.ws.rainfall, &mut b.ws.rainfall);
            }
            if all || what.contains("channels") {
                std::mem::swap(&mut a.ws.channels, &mut b.ws.channels);
                std::mem::swap(&mut a.ws.stream_order, &mut b.ws.stream_order);
                std::mem::swap(&mut a.ws.river_mask, &mut b.ws.river_mask);
                std::mem::swap(&mut a.ws.river_floor, &mut b.ws.river_floor);
            }
            if all {
                std::mem::swap(&mut a.ws.volcanoes, &mut b.ws.volcanoes);
                std::mem::swap(&mut a.ws.resistance_field, &mut b.ws.resistance_field);
            }
        };
        sw(a, b);
        let t = at(&civ_of(&a.ws, &a.p));
        sw(a, b);
        println!("V|{tag}|towns_mixed|old world with the new {what}: {} towns, {} at an old site, {} at a new site", t.len(), same(&ta, &t), same(&tb, &t));
    }
    // The ones that moved furthest: what the ground around the old site was, before and after.
    let mut gone: Vec<(i64, usize)> = ta.iter().enumerate().map(|(k, p)| (far(p, &tb), k)).collect();
    gone.sort_unstable_by(|x, y| y.cmp(x));
    let r = 12i64;
    for (d, k) in gone.into_iter().take(10) {
        let (x, y) = ta[k];
        let s = &a.civ.settlements[k].placement;
        let mut cells = vec![];
        for dy in -r..=r {
            for dx in -r..=r {
                let nx = if wrap { (x as i64 + dx).rem_euclid(w as i64) } else { x as i64 + dx };
                let ny = y as i64 + dy;
                if nx >= 0 && nx < w as i64 && ny >= 0 && ny < h as i64 { cells.push(ny as usize * w + nx as usize); }
            }
        }
        let dz = |i: usize| (f64::from(b.ws.field[i]) - f64::from(a.ws.field[i])) * mpu(a);
        let dh = cells.iter().map(|&i| dz(i).abs()).fold(0.0, f64::max);
        let moved = cells.iter().filter(|&&i| dz(i).abs() > 1.0).count();
        let c = |z: &Arm| cells.iter().filter(|&&i| z.ws.channels.as_ref().unwrap().chan[i] != 0).count();
        let l = |z: &Arm| cells.iter().filter(|&&i| z.civ.water_bodies[i] == 2).count();
        let q = |z: &Arm| cells.iter().map(|&i| z.ws.flow_discharge[i]).fold(0f32, f32::max);
        let rain = |z: &Arm| cells.iter().map(|&i| f64::from(z.ws.rainfall[i])).sum::<f64>() / cells.len() as f64;
        let here = |z: &Arm| z.ws.flow_discharge[y * w + x];
        let near_new = tb.iter().filter(|p| gap(p, &(x, y)) < 40.0).count();
        println!("V|{tag}|moved_town|at={x},{y}|rank={k}|kind={:?}|suit={:.3}|nearest_new_cells={:.0}|dh_here_m={:.1}|dh_max_12_cells_m={dh:.0}|cells_moved={moved}/{}|river_cells={}->{}|lake_cells={}->{}|discharge_here={:.0}->{:.0}|max_near={:.0}->{:.0}|rain={:.3}->{:.3}|new_towns_within_40={near_new}", s.kind, s.suit, d as f64 / 10.0, dz(y * w + x), cells.len(), c(a), c(b), l(a), l(b), here(a), here(b), q(a), q(b), rain(a), rain(b));
    }
}

#[test]
#[ignore = "the verifier's measurement; run by hand"]
fn c2v_measure() {
    let what = env("V_WHAT").unwrap_or_else(|| "rlim".into());
    let only = env("V_WORLDS").expect("V_WORLDS");
    for w in WORLDS.iter().filter(|w| only.split(',').any(|t| t == w.0)) {
        let mut a = arm(w, false);
        let mut b = arm(w, true);
        println!("V|{}|world|sea_same={}|towns={}->{}", w.0, a.ws.sea_level == b.ws.sea_level, a.civ.settlements.len(), b.civ.settlements.len());
        for (n, x) in [("before", &a), ("after", &b)] {
            if what.contains('r') { rivers(w.0, n, x); }
            if what.contains('i') { ice(w.0, n, x); }
            if what.contains('m') { vents(w.0, n, x); }
            if what.contains('p') { pits(w.0, n, x); }
            if what.contains('f') { flats(w.0, n, x); }
        }
        if what.contains('r') { vanished(w.0, &a, &b); }
        if what.contains('l') { lakes(w.0, &a, &b); }
        if what.contains('t') {
            a.snaps.clear();
            b.snaps.clear();
            towns(w.0, &mut a, &mut b);
        }
    }
}

/// Own flood from the sea and the border (4-connected): the level every cell would fill to.
fn filled(a: &Arm, f: &[f32]) -> Vec<f32> {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let mut out = vec![f32::NAN; w * h];
    let mut heap = std::collections::BinaryHeap::new();
    let key = |v: f32| std::cmp::Reverse((f64::from(v) * 1e9) as i64);
    for i in 0..w * h {
        if f64::from(f[i]) <= a.ws.sea_level || i / w == 0 || i / w == h - 1 || (!wrap && (i % w == 0 || i % w == w - 1)) { out[i] = f[i]; heap.push((key(f[i]), i)); }
    }
    while let Some((_, i)) = heap.pop() {
        for j in nb(i, w, h, wrap, false) { if out[j].is_nan() { out[j] = f[j].max(out[i]); heap.push((key(out[j]), j)); } }
    }
    out
}

/// Closed hollows of the finished land deeper than 20 m, and which of them the carve made: hollows whose lowest cell the carve cut and which were
/// not there just before it. Then the carve's own depth, and how much of it goes through ground the belt breach had just filled.
fn pits(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let k = a.snaps.iter().position(|(s, _, _)| *s == "river_carve").unwrap();
    let (pre, cut) = (&a.snaps[k - 1].1, &a.snaps[k].1);
    let b = a.snaps.iter().position(|(s, _, _)| *s == "late_belt_breach").unwrap();
    let (bb, ba) = (&a.snaps[b - 1].1, &a.snaps[b].1);
    let f = &a.ws.field;
    let mask = a.ws.river_mask.as_ref().unwrap();
    let m = |x: f32, y: f32| (f64::from(x) - f64::from(y)) * mpu(a);
    let (fin, was) = (filled(a, f), filled(a, pre));
    let hollows = comps(&(0..w * h).map(|i| m(fin[i], f[i]) > 20.0).collect::<Vec<_>>(), w, h, wrap);
    let mut made = vec![];
    for c in &hollows {
        let low = *c.iter().min_by(|&&i, &&j| f[i].total_cmp(&f[j])).unwrap();
        if mask[low] != 0 && m(was[low], pre[low]) < 5.0 { made.push((m(fin[low], f[low]).round() as i64, c.len(), low % w, low / w, c.iter().filter(|&&i| a.civ.water_bodies[i] == 2).count())); }
    }
    made.sort_unstable_by(|x, y| y.cmp(x));
    let over = |d: f64| made.iter().filter(|p| p.0 as f64 > d).count();
    println!("V|{tag}|{name}|hollows_over_20m|all={}|cells={}|on_a_carved_bed_and_new_with_the_carve={}|deeper_100m={}|deeper_300m={}|cells_of_those={}|drawn_as_lake_cells={}|worst(depth,cells,x,y,lake)={:?}", hollows.len(), hollows.iter().map(Vec::len).sum::<usize>(), made.len(), over(100.0), over(300.0), made.iter().map(|p| p.1).sum::<usize>(), made.iter().map(|p| p.4).sum::<usize>(), &made[..made.len().min(4)]);
    let depth: Vec<f64> = (0..w * h).filter(|&i| cut[i] < pre[i]).map(|i| m(pre[i], cut[i])).collect();
    let n = |d: f64| depth.iter().filter(|x| **x > d).count();
    // Metres of relief the river stands under in the finished land, within three cells.
    let slot = (0..w * h).filter(|&i| mask[i] != 0 && nb(i, w, h, wrap, true).all(|j| m(f[j], f[i]) > 300.0 || mask[j] != 0) && nb(i, w, h, wrap, true).any(|j| m(f[j], f[i]) > 300.0)).count();
    let refilled = (0..w * h).filter(|&i| m(ba[i], bb[i]) > 50.0).count();
    let through = (0..w * h).filter(|&i| m(ba[i], bb[i]) > 50.0 && m(pre[i], cut[i]) > 200.0).count();
    println!("V|{tag}|{name}|carve_depth|cells={}|over_200m={}|over_500m={}|over_1000m={}|over_2000m={}|max={:.0}|walls_over_300m={slot}|breach_raised_over_50m={refilled}|of_those_then_cut_over_200m={through}", depth.len(), n(200.0), n(500.0), n(1000.0), n(2000.0), depth.iter().fold(0.0, |x: f64, y| x.max(*y)));
    // The river through the worst one: 30 cells down and up from it.
    if let Some(p) = made.first() {
        let ch = a.ws.channels.as_ref().unwrap();
        let start = (0..w * h).filter(|&i| ch.chan[i] != 0).min_by_key(|&i| (i % w).abs_diff(p.2).pow(2) + (i / w).abs_diff(p.3).pow(2)).unwrap();
        let mut up = vec![start];
        while up.len() < 25 { match (0..w * h).filter(|&j| ch.chan[j] != 0 && ch.recv[j] == *up.last().unwrap() as i32).max_by(|&i, &j| a.ws.flow_discharge[i].total_cmp(&a.ws.flow_discharge[j])) { Some(j) => up.push(j), None => break } }
        up.reverse();
        let mut i = start;
        while up.len() < 60 && ch.recv[i] >= 0 { i = ch.recv[i] as usize; up.push(i); }
        let s: Vec<String> = up.iter().map(|&i| format!("{},{}:{:.0}/{:.0}>{:.0}", i % w, i / w, m(pre[i], a.ws.sea_level as f32), m(was[i], a.ws.sea_level as f32), m(f[i], a.ws.sea_level as f32))).collect();
        println!("V|{tag}|{name}|river_through_the_worst|x,y:land/water level before the cut>bed now|{}", s.join(" "));
        // On downstream until the water ends: every place where the bed rises by over 5 m, and what stands there.
        let mut out = vec![];
        let mut i = start;
        for k in 0..3000 {
            let r = ch.recv[i];
            if r < 0 { out.push(format!("step {k} {},{} no receiver, bed {:.0}, water map {}", i % w, i / w, m(f[i], a.ws.sea_level as f32), a.civ.water_bodies[i])); break; }
            let r = r as usize;
            if m(f[r], f[i]) > 5.0 || ch.chan[r] == 0 { out.push(format!("step {k} {},{}>{},{} bed {:.0}>{:.0} land before {:.0}>{:.0} filled {:.0}>{:.0} carved {}>{} channel {}", i % w, i / w, r % w, r / w, m(f[i], a.ws.sea_level as f32), m(f[r], a.ws.sea_level as f32), m(pre[i], a.ws.sea_level as f32), m(pre[r], a.ws.sea_level as f32), m(was[i], a.ws.sea_level as f32), m(was[r], a.ws.sea_level as f32), mask[i], mask[r], ch.chan[r])); }
            if ch.chan[r] == 0 || out.len() > 30 { break; }
            i = r;
        }
        println!("V|{tag}|{name}|downstream_of_the_worst|{}", out.join(" ; "));
    }
}

/// Dead-flat shelves (the defect `breach_belt_pits`' doc calls (a)): dry land whose eight neighbours all stand within half a metre, in bodies of
/// 100 cells or more; and how much of the ground the belt breach raised by over 50 m is such a shelf in the finished land.
fn flats(tag: &str, name: &str, a: &Arm) {
    let (w, h, wrap) = (a.p.gw, a.p.gh, a.p.world);
    let f = &a.ws.field;
    let b = a.snaps.iter().position(|(s, _, _)| *s == "late_belt_breach").unwrap();
    let up = |i: usize| (f64::from(a.snaps[b].1[i]) - f64::from(a.snaps[b - 1].1[i])) * mpu(a);
    let flat: Vec<bool> = (0..w * h).map(|i| f64::from(f[i]) > a.ws.sea_level + 20.0 / mpu(a) && a.civ.water_bodies[i] == 0 && nb(i, w, h, wrap, true).all(|j| (f64::from(f[j]) - f64::from(f[i])).abs() * mpu(a) < 0.5)).collect();
    let mut c: Vec<Vec<usize>> = comps(&flat, w, h, wrap).into_iter().filter(|c| c.len() >= 100).collect();
    c.sort_by_key(|c| std::cmp::Reverse(c.len()));
    let raised: Vec<usize> = (0..w * h).filter(|&i| up(i) > 50.0).collect();
    let km2 = (a.p.map_width_km / w as f64).powi(2);
    let inside: usize = c.iter().map(|c| c.iter().filter(|&&i| up(i) > 5.0).count()).sum();
    println!("V|{tag}|{name}|flats|flat_cells={}|shelves_of_100_cells={}|cells_in_them={}|km2={:.0}|largest={}|at={:?}|cells_in_them_the_breach_raised={inside}|breach_raised_over_50m={}|sum_raised_km={:.0}", flat.iter().filter(|x| **x).count(), c.len(), c.iter().map(Vec::len).sum::<usize>(), c.iter().map(Vec::len).sum::<usize>() as f64 * km2, c.first().map_or(0, Vec::len), c.first().map(|c| (c[c.len() / 2] % w, c[c.len() / 2] / w)), raised.len(), (0..w * h).map(|i| up(i).max(0.0)).sum::<f64>() / 1000.0);
}
