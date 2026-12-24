//! The check's own reader for C-4 (put into cartalith-godot's lib tests by wire.py, never part of the build).
//! `c4v_same`: a digest a world with the switch off. `c4v`: off and on, one block a world. V_GW: cells across.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::{m_to_norm, Rock, R_EXPOSE_M};

/// Seed, km, World Structure, latitudes. A width of 40 075 is a planet.
const W: [(i32, f64, bool, Option<(f64, f64)>); 18] = [
    (1201, 150.0, true, None), (1202, 300.0, true, None), (1203, 500.0, true, Some((40.0, 35.0))), (1204, 800.0, true, None), (1205, 800.0, true, Some((12.0, 4.0))),
    (1206, 1200.0, true, None), (1207, 1600.0, true, None), (1208, 1600.0, true, Some((62.0, 48.0))), (1209, 2400.0, true, None), (1210, 3200.0, true, None),
    (1211, 3200.0, true, Some((15.0, -12.0))), (1212, 40_075.0, true, None), (1213, 40_075.0, true, None), (1214, 40_075.0, true, None), (1215, 40_075.0, true, None),
    (1216, 400.0, false, None), (1217, 1600.0, false, None), (1218, 40_075.0, false, None),
];

fn world(w: &(i32, f64, bool, Option<(f64, f64)>)) -> WorldParams {
    let gw: usize = std::env::var("V_GW").map_or(1024, |v| v.parse().unwrap());
    let planet = w.1 > 40_000.0;
    let mut p = with_call_args(params::defaults(), w.0, w.1, gw, reference_grid_h(gw, planet));
    (p.world, p.use_gpu) = (planet, false);
    if w.2 {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some(l) = w.3 { (p.climate.lat_n, p.climate.lat_s) = l; }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn picked() -> Vec<(i32, f64, bool, Option<(f64, f64)>)> {
    let o = std::env::var("V_SEEDS").unwrap_or_default();
    W.iter().copied().filter(|w| o.is_empty() || o.split(',').any(|s| s == w.0.to_string())).collect()
}
fn fnv(h: u64, b: &[u8]) -> u64 { b.iter().fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)) }

#[test]
#[ignore]
fn c4v_same() {
    for w in picked() {
        let ws = generate_terrain(&world(&w));
        let mut h = 0xcbf2_9ce4_8422_2325;
        for v in [&ws.field, &ws.rainfall, &ws.temperature, &ws.flow_discharge, &ws.volcanic_field] { for x in v.iter() { h = fnv(h, &x.to_bits().to_le_bytes()); } }
        if let Some(c) = ws.geology.column() { h = fnv(fnv(h, &c.rock_top), &c.rock_sub); for x in &c.contact { h = fnv(h, &x.to_bits().to_le_bytes()); } }
        if let Some(c) = &ws.channels { h = fnv(h, &c.chan); }
        println!("S|{}|{}|{h:016x}|{:016x}", w.0, w.1, ws.sea_level.to_bits());
    }
}

fn q(v: &mut [f64], p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn near(i: usize, w: usize, h: usize, wrap: bool) -> impl Iterator<Item = usize> {
    let (x, y) = ((i % w) as i64, (i / w) as i64);
    (0..9).filter(|k| *k != 4).filter_map(move |k| {
        let (mut nx, ny) = (x + k % 3 - 1, y + k / 3 - 1);
        if wrap { nx = nx.rem_euclid(w as i64); }
        (nx >= 0 && nx < w as i64 && ny >= 0 && ny < h as i64).then(|| ny as usize * w + nx as usize)
    })
}
fn water(p: &WorldParams, ws: &WorldState) -> Vec<u8> {
    render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification.to_vec()
}
/// Number, cells and largest of the connected patches of `on`.
fn patches(on: &[bool], w: usize, h: usize, wrap: bool) -> (usize, usize, usize) {
    let (mut seen, mut r) = (vec![false; on.len()], (0, 0, 0));
    for s in 0..on.len() {
        if !on[s] || seen[s] { continue; }
        seen[s] = true;
        let (mut c, mut k) = (vec![s], 0);
        while k < c.len() { for j in near(c[k], w, h, wrap) { if on[j] && !seen[j] { seen[j] = true; c.push(j); } } k += 1; }
        r = (r.0 + 1, r.1 + c.len(), r.2.max(c.len()));
    }
    r
}

#[test]
#[ignore]
fn c4v() {
    for w in picked() {
        let mut first: Option<Vec<f64>> = None;
        for on in [false, true] {
            let mut p = world(&w);
            p.relief_reads_rock = on;
            cartalith_terrain::country::SEEN.lock().unwrap().take();
            let ws = generate_terrain(&p);
            let seen = cartalith_terrain::country::SEEN.lock().unwrap().take();
            let (gw, gh, sea, wrap, n) = (p.gw, p.gh, ws.sea_level, p.world, p.gw * p.gh);
            let arm = if on { "on " } else { "off" };
            let say = |k: &str, v: String| println!("V|{}|{}|{arm}|{k}|{v}", w.0, w.1);
            let mpu = p.peak_m / (1.0 - sea);
            let ht: Vec<f64> = ws.field.iter().map(|&v| (f64::from(v) - sea) * mpu).collect();
            let mut land: Vec<f64> = ht.iter().copied().filter(|&h| h >= 0.0).collect();
            say("land", format!("sea {:.6} share {:.4} p50 {:.1} p90 {:.1} max {:.0}", sea, land.len() as f64 / n as f64, q(&mut land, 0.5), q(&mut land, 0.9), q(&mut land, 1.0)));
            let wb = water(&p, &ws);
            // Rivers followed down their receivers: where each ends.
            let ch = ws.channels.as_ref().unwrap();
            let (mut river, mut ends) = (0, [0usize; 5]); // sea, lake, map edge, dry, a ring
            let mut up = 0.0f64;
            for s in (0..n).filter(|&i| ch.chan[i] != 0) {
                river += 1;
                let (mut i, mut k) = (s, 0);
                let e = loop {
                    if ht[i] < 0.0 || wb[i] == 1 { break 0; }
                    if wb[i] != 0 { break 1; }
                    let r = ch.recv[i];
                    if r < 0 { let (x, y) = (i % gw, i / gw); break if y == 0 || y == gh - 1 || (!wrap && (x == 0 || x == gw - 1)) { 2 } else { 3 }; }
                    i = r as usize; k += 1;
                    if k > n { break 4; }
                };
                ends[e] += 1;
                let r = ch.recv[s]; if r >= 0 { up = up.max(ht[r as usize] - ht[s]); }
            }
            say("rivers", format!("{river} cells end in sea {} lake {} edge {} dry {} ring {}; largest climb to the next cell {up:.2} m", ends[0], ends[1], ends[2], ends[3], ends[4]));
            // Water and hollows: our own flood from the sea and the map's edge.
            let mut fill = vec![f32::NAN; n];
            let mut heap = std::collections::BinaryHeap::new();
            let key = |v: f32| std::cmp::Reverse((f64::from(v) * 1e9) as i64);
            for i in 0..n { let (x, y) = (i % gw, i / gw); if ht[i] <= 0.0 || y == 0 || y == gh - 1 || (!wrap && (x == 0 || x == gw - 1)) { fill[i] = ws.field[i]; heap.push((key(fill[i]), i)); } }
            while let Some((_, i)) = heap.pop() { for j in near(i, gw, gh, wrap) { if fill[j].is_nan() { fill[j] = ws.field[j].max(fill[i]); heap.push((key(fill[j]), j)); } } }
            let deep: Vec<f64> = (0..n).map(|i| (f64::from(fill[i]) - f64::from(ws.field[i])) * mpu).collect();
            let holes = |m: f64| patches(&deep.iter().map(|&d| d > m).collect::<Vec<_>>(), gw, gh, wrap);
            let dryhole = patches(&(0..n).map(|i| deep[i] > 20.0 && wb[i] == 0).collect::<Vec<_>>(), gw, gh, wrap);
            let mut dv: Vec<f64> = deep.iter().copied().filter(|&d| d > 20.0).collect();
            say("water", format!("lakes {:?} hollows>20m {:?} >100m {:?}, >20 m and no lake {:?}, depth p50 {:.0} max {:.0}", patches(&wb.iter().map(|&c| c == 2).collect::<Vec<_>>(), gw, gh, wrap), holes(20.0), holes(100.0), dryhole, q(&mut dv, 0.5), q(&mut dv, 1.0)));
            // Towns.
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, sea, &p);
            let civ = compute_civilisation(&ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            let at: Vec<usize> = civ.settlements.iter().map(|s| s.placement.y as usize * gw + s.placement.x as usize).collect();
            say("towns", format!("{} in the sea {} in a lake {}", at.len(), at.iter().filter(|&&i| ht[i] < 0.0 || wb[i] == 1).count(), at.iter().filter(|&&i| wb[i] == 2).count()));
            // Slope by rock and height at contacts, from the finished map alone: rock at the surface, central differences.
            let Some(col) = ws.geology.column() else { continue };
            let rexp = m_to_norm(R_EXPOSE_M, sea, p.peak_m) as f32;
            let rock: Vec<u8> = (0..n).map(|i| col.exposed(i, ws.field[i], rexp).unwrap() as u8).collect();
            let hard = |r: u8| [Rock::Granite, Rock::Gneiss, Rock::Schist].iter().any(|&q| q as u8 == r);
            let soft = |r: u8| r == Rock::Shale as u8 || r == Rock::Sandstone as u8;
            if let Some(s) = seen.as_ref() {
                let zn = &s.zone;
                let cell = p.map_width_km * 1000.0 / gw as f64;
                let inner = |i: usize| ht[i] >= 0.0 && zn[i] == zone::NONE && (i % gw) > 0 && (i % gw) < gw - 1 && i / gw > 0 && i / gw < gh - 1;
                let slope = |f: &dyn Fn(usize) -> f64, i: usize| ((f(i + 1) - f(i - 1)) / (2.0 * cell)).hypot((f(i + gw) - f(i - gw)) / (2.0 * cell));
                let m = |v: f32| (f64::from(v) - s.sea) * s.mpu;
                // The step itself, before and after, on the ground it stood on, by the rock it read last.
                for (k, f) in [("before", &s.before), ("after", &s.after)] {
                    let g = |i: usize| m(f[i]);
                    let mut a: Vec<f64> = (0..n).filter(|&i| inner(i) && hard(s.rock[i])).map(|i| slope(&g, i)).collect();
                    let mut b: Vec<f64> = (0..n).filter(|&i| inner(i) && soft(s.rock[i])).map(|i| slope(&g, i)).collect();
                    let (mut over, mut dh) = (0, vec![]);
                    for i in (0..n).filter(|&i| inner(i) && hard(s.rock[i])) { for j in near(i, gw, gh, wrap) { if inner(j) && s.rock[j] == Rock::Shale as u8 { dh.push(g(i) - g(j)); over += usize::from(g(i) > g(j)); } } }
                    // Between columns and rows: a belt's edge, and the date line against the other columns.
                    let edge: Vec<(usize, usize)> = (0..n).filter(|&i| zn[i] == zone::NONE && g(i) > 0.0).flat_map(|i| near(i, gw, gh, wrap).map(move |j| (i, j))).filter(|&(_, j)| zn[j] != zone::NONE && g(j) > 0.0).collect();
                    let mut es: Vec<f64> = edge.iter().map(|&(i, j)| (g(i) - g(j)).abs()).collect();
                    let mut free: Vec<f64> = (0..n - 1).filter(|&i| i % gw != gw - 1 && zn[i] == zone::NONE && zn[i + 1] == zone::NONE && g(i) > 0.0 && g(i + 1) > 0.0).map(|i| (g(i) - g(i + 1)).abs()).collect();
                    let mut sg: Vec<f64> = edge.iter().map(|&(i, j)| g(i) - g(j)).collect();
                    let pits = (0..n).filter(|&i| inner(i) && near(i, gw, gh, wrap).all(|j| g(j) > g(i))).count();
                    say(k, format!("hard {} soft {} slope ratio {:.3}; contacts {} hard higher {:.3} by {:.1} m; pits {pits}; belt edge pairs {} step p50 {:.1} p99 {:.1} max {:.0}, signed p50 {:.1}; free p50 {:.1} p99 {:.1} max {:.0}", a.len(), b.len(), q(&mut a, 0.5) / q(&mut b, 0.5), dh.len(), over as f64 / dh.len().max(1) as f64, q(&mut dh, 0.5), es.len(), q(&mut es, 0.5), q(&mut es, 0.99), q(&mut es, 1.0), q(&mut sg, 0.5), q(&mut free, 0.5), q(&mut free, 0.99), q(&mut free, 1.0)));
                }
                // The same edge on the finished map, both arms: the step over it against the steps one cell further on either side, on the same line.
                for (k, f) in [("off", first.as_ref().unwrap()), ("on", &ht)] {
                    let (mut st, mut by, mut sg, mut wall) = (vec![], vec![], vec![], 0usize);
                    for i in (0..n).filter(|&i| zn[i] == zone::NONE) {
                        let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                            let c = |t: i64| { let (a, b) = (x + t * dx, y + t * dy); let a = if wrap { a.rem_euclid(gw as i64) } else { a }; (a >= 0 && b >= 0 && a < gw as i64 && b < gh as i64).then(|| b as usize * gw + a as usize) };
                            let (Some(o), Some(b), Some(b2)) = (c(-1), c(1), c(2)) else { continue };
                            if zn[b] == zone::NONE || zn[b2] == zone::NONE || zn[o] != zone::NONE || [o, i, b, b2].iter().any(|&j| f[j] <= 0.0 || wb[j] != 0) { continue; }
                            let (e, g) = ((f[b] - f[i]).abs(), ((f[i] - f[o]).abs() + (f[b2] - f[b]).abs()) / 2.0);
                            st.push(e); by.push(g); sg.push(f[b] - f[i]); wall += usize::from(e > 30.0 && e > 3.0 * g);
                        }
                    }
                    say("edge", format!("finished map, switch {k}: {} crossings, belt over country p50 {:.1} m; step p50 {:.1} p90 {:.1}, the steps beside it p50 {:.1} p90 {:.1}; walls (over 30 m and 3 times its neighbours) {:.1} %", st.len(), q(&mut sg, 0.5), q(&mut st, 0.5), q(&mut st, 0.9), q(&mut by, 0.5), q(&mut by, 0.9), 100.0 * wall as f64 / st.len().max(1) as f64));
                }
                if let Ok(d) = std::env::var("V_DUMP") { for (k, f) in [("off", first.as_ref().unwrap()), ("on", &ht)] { std::fs::write(format!("{d}/{}_{k}_{gw}.f32", w.0), f.iter().flat_map(|&h| (h as f32).to_le_bytes()).collect::<Vec<_>>()).unwrap(); } std::fs::write(format!("{d}/{}_zone_{gw}.u8", w.0), zn).unwrap(); }
                // Mass and height: where the land stands over what stood there.
                let d: Vec<f64> = (0..n).map(|i| (f64::from(s.after[i]) - f64::from(s.before[i])) * s.mpu).collect();
                let open: Vec<usize> = (0..n).filter(|&i| zn[i] == zone::NONE && f64::from(s.before[i]) >= s.sea).collect();
                let k = open.len().max(1) as f64;
                let top = open.iter().copied().max_by(|&a, &b| d[a].total_cmp(&d[b])).unwrap_or(0);
                let mut r: Vec<f64> = open.iter().map(|&i| d[i]).collect();
                let mut b4: Vec<f64> = open.iter().map(|&i| m(s.before[i])).collect(); let mut af: Vec<f64> = open.iter().map(|&i| m(s.after[i])).collect();
                say("rise", format!("country {} of land {}; mean height {:.2} > {:.2} m; higher than before {:.3} of it; change p1 {:.0} p50 {:.1} p99 {:.0} max {:.1} m at ({},{}) {} stood {:.0} m; highest {:.0} > {:.0}; other cells moved {}", open.len(), land.len(), b4.iter().sum::<f64>() / k, af.iter().sum::<f64>() / k, open.iter().filter(|&&i| d[i] > 0.5).count() as f64 / k, q(&mut r, 0.01), q(&mut r, 0.5), q(&mut r, 0.99), d[top], top % gw, top / gw, Rock::from_u8(s.rock[top]).map_or("?".into(), |r| format!("{r:?}")), m(s.before[top]), q(&mut b4, 1.0), q(&mut af, 1.0), (0..n).filter(|&i| d[i] != 0.0 && !(zn[i] == zone::NONE && f64::from(s.before[i]) >= s.sea)).count()));
                // Jumps of the change itself between neighbours: map edge rows, date line, belt edge against the rest.
                let jump = |a: usize, b: usize| (d[a] - d[b]).abs();
                let is = |i: usize| zn[i] == zone::NONE && f64::from(s.before[i]) >= s.sea;
                let colm = |x: usize| { let v: Vec<f64> = (0..gh).map(|y| (y * gw + x, y * gw + (x + 1) % gw)).filter(|&(a, b)| is(a) && is(b)).map(|(a, b)| jump(a, b)).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64 };
                let mut cs: Vec<f64> = (0..gw - 1).map(colm).collect();
                let side = |c: &dyn Fn(usize) -> bool| { let v: Vec<f64> = open.iter().filter(|&&i| c(i)).map(|&i| d[i]).collect(); v.iter().sum::<f64>() / v.len().max(1) as f64 };
                let rim = |i: usize| i % gw < 4 || i % gw >= gw - 4 || i / gw < 4 || i / gw >= gh - 4;
                let ring = |i: usize| !rim(i) && (i % gw < 12 || i % gw >= gw - 12 || i / gw < 12 || i / gw >= gh - 12);
                say("seams", format!("change between columns p50 {:.2} p99 {:.2}, over the date line {:.2} (planet {wrap}); mean change in the 4 cells at the map's edge {:.1}, the 8 inside them {:.1}", q(&mut cs, 0.5), q(&mut cs, 0.99), if wrap { colm(gw - 1) } else { f64::NAN }, side(&rim), side(&ring)));
                // The rock it read at the end against the bed on the finished map (volcanoes and loose sediment apart).
                let cmp: Vec<usize> = open.iter().copied().filter(|&i| ht[i] >= 0.0 && ws.volcanic_field[i] <= 0.0).collect();
                let same = cmp.iter().filter(|&&i| s.rock[i] == col.rock_top[i]).count();
                let shown = cmp.iter().filter(|&&i| s.rock[i] == rock[i]).count();
                let mut pairs = std::collections::BTreeMap::new();
                for &i in cmp.iter().filter(|&&i| s.rock[i] != col.rock_top[i]) { *pairs.entry((s.rock[i], col.rock_top[i])).or_insert(0usize) += 1; }
                let mut pairs: Vec<_> = pairs.into_iter().collect(); pairs.sort_by_key(|p| std::cmp::Reverse(p.1));
                say("rock", format!("cells {}: top bed as read {:.4}, exposed as read {:.4}; {}", cmp.len(), same as f64 / cmp.len().max(1) as f64, shown as f64 / cmp.len().max(1) as f64, pairs.iter().take(4).map(|((a, b), c)| format!("{:?}>{:?} {c}", Rock::from_u8(*a).unwrap(), Rock::from_u8(*b).unwrap())).collect::<Vec<_>>().join(", ")));
                // Old flat hard ground, and grain on low soft ground (second difference, metres).
                let mut sh: Vec<usize> = (0..n).filter(|&i| inner(i) && hard(s.rock[i])).collect();
                let bs: Vec<f64> = (0..n).map(|i| if inner(i) { slope(&|j| m(s.before[j]), i) } else { 0.0 }).collect();
                sh.sort_by(|&a, &b| bs[a].total_cmp(&bs[b])); sh.truncate(sh.len() / 4);
                let mut s1: Vec<f64> = sh.iter().map(|&i| bs[i]).collect(); let mut s2: Vec<f64> = sh.iter().map(|&i| slope(&|j| m(s.after[j]), i)).collect();
                let pl: Vec<usize> = (0..n).filter(|&i| inner(i) && soft(s.rock[i]) && m(s.before[i]) < 500.0).collect();
                let gr = |f: &[f32]| { let mut v: Vec<f64> = pl.iter().map(|&i| (4.0 * m(f[i]) - m(f[i - 1]) - m(f[i + 1]) - m(f[i - gw]) - m(f[i + gw])).abs() / 4.0).collect(); (q(&mut v, 0.5), q(&mut v, 0.99)) };
                say("flat", format!("flattest quarter of hard ground {} cells slope {:.5} > {:.5}; plains {} grain p50,p99 {:.2?} > {:.2?} m", sh.len(), q(&mut s1, 0.5), q(&mut s2, 0.5), pl.len(), gr(&s.before), gr(&s.after)));
            } else if on { say("same", format!("no belt: field as with it off {}", first.as_ref() == Some(&ht))); }
            first = Some(ht);
        }
    }
}
