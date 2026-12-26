//! The second check's reader of C-4 (`relief_reads_rock`), written apart from the builder's and the first check's. `wire.py` puts it into cartalith-godot's
//! library tests and takes it out; never part of the build. Off and on, one block a world. V_GW: cells across; V_SEEDS: which.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::Rock;
use std::collections::VecDeque;

/// Seed, km, planet, archetype (`ARCHETYPES`), latitudes. No seed here is one of the builder's or the first check's.
const W: [(i32, f64, bool, &str, Option<(f64, f64)>); 25] = [
    // The builder's own, for the contacts alone: the edge sheet's, and two of its 800 km maps.
    (1204, 800.0, false, "earth", None), (3, 800.0, false, "earth", None), (31337, 800.0, false, "earth", None),
    (2101, 300.0, false, "earth", None), (2102, 400.0, false, "earth", None), (2103, 600.0, false, "earth", Some((50.0, 45.0))), (2104, 800.0, false, "earth", None),
    (2105, 800.0, false, "supercontinent", None), (2106, 1000.0, false, "rift", None), (2107, 1200.0, false, "earth", Some((25.0, 14.0))), (2108, 1600.0, false, "archipelago", None),
    (2109, 1600.0, false, "earth", None), (2110, 2000.0, false, "supercontinent", None), (2111, 2400.0, false, "earth", Some((70.0, 48.0))), (2112, 3200.0, false, "earth", None),
    (2113, 3200.0, false, "volcanic", None), (2114, 6400.0, false, "earth", None), (2115, 12_800.0, false, "supercontinent", None),
    (2116, 40_075.0, true, "earth", None), (2117, 40_075.0, true, "earth", None), (2118, 40_075.0, true, "supercontinent", None), (2119, 40_075.0, true, "archipelago", None),
    (2120, 40_075.0, true, "rift", None), (2121, 20_000.0, true, "earth", None), (2122, 40_075.0, true, "volcanic", None),
];

fn q(mut v: Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len().max(1) as f64 }

/// The grid with its wrap: the cell `(dx, dy)` off `i`.
#[derive(Clone, Copy)]
struct G { w: usize, h: usize, wrap: bool }
impl G {
    fn at(self, i: usize, dx: i64, dy: i64) -> Option<usize> {
        let (mut x, y) = ((i % self.w) as i64 + dx, (i / self.w) as i64 + dy);
        if self.wrap { x = x.rem_euclid(self.w as i64); }
        (x >= 0 && x < self.w as i64 && y >= 0 && y < self.h as i64).then(|| y as usize * self.w + x as usize)
    }
    fn four(self, i: usize) -> impl Iterator<Item = usize> { [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter_map(move |(a, b)| self.at(i, a, b)) }
    /// Steps along the grid from the cells of `from`, through all cells; `u16::MAX` where none.
    fn steps(self, from: &dyn Fn(usize) -> bool) -> Vec<u16> {
        let mut d = vec![u16::MAX; self.w * self.h];
        let mut line: VecDeque<usize> = (0..d.len()).filter(|&i| from(i)).collect();
        line.iter().for_each(|&i| d[i] = 0);
        while let Some(i) = line.pop_front() { for j in self.four(i) { if d[j] == u16::MAX { d[j] = d[i] + 1; line.push_back(j); } } }
        d
    }
}

/// How the height changes along lines straight across an edge: `f` at the cells 1..=k out from the edge, with the change over the edge itself, metres. `out(i)`: the side read.
fn profile(g: G, f: &[f64], ring: &[u16], ok: &dyn Fn(usize) -> bool, k: u16) -> Vec<f64> {
    (1..=k).map(|r| mean(&(0..f.len()).filter(|&i| ring[i] == r && ok(i)).map(|i| f[i]).collect::<Vec<_>>())).collect()
}

fn lakes(p: &WorldParams, ws: &WorldState) -> Vec<u8> {
    render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification.to_vec()
}

/// The world of one row of [`W`], the switch as the app has it.
fn world(w: &(i32, f64, bool, &str, Option<(f64, f64)>), gw: usize) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.0, w.1, gw, reference_grid_h(gw, w.2));
    (p.world, p.use_gpu) = (w.2, false);
    let k = ARCHETYPES.iter().find(|a| a.0 == w.3).unwrap().1;
    p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// What each explained mutant does to the step's ground on whole worlds: how far its result stands from the right one, metres.
#[test]
#[ignore]
fn c4w_mutants() {
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    for w in W.iter().filter(|w| only.split(',').any(|s| s == w.0.to_string())) {
        let mut p = world(w, 1024);
        p.relief_reads_rock = true;
        let mut run = |k: &str| { if !k.is_empty() { unsafe { std::env::set_var(k, "1") }; } generate_terrain(&p); if !k.is_empty() { unsafe { std::env::remove_var(k) }; } cartalith_terrain::country::SEEN.lock().unwrap().take().unwrap() };
        let good = run("");
        for k in ["M_BELT", "M_SEA", "M_RIM", "M_WALL", "M_FADE", "M_NEAR", "M_100", "M_CUT"] {
            let bad = run(k);
            let v: Vec<f64> = (0..good.after.len()).filter(|&i| good.zone[i] == zone::NONE && f64::from(good.before[i]) >= good.sea).map(|i| (f64::from(bad.after[i]) - f64::from(good.after[i])) * good.mpu).collect();
            let off = (0..good.after.len()).filter(|&i| !(good.zone[i] == zone::NONE && f64::from(good.before[i]) >= good.sea) && bad.after[i] != good.after[i]).count();
            println!("W|{}|{}|{}|mutant {k}|country off by p1 {:.2} p50 {:.2} p99 {:.2} m, worst {:.2}; belt or sea cells moved {off}", w.0, w.1, w.3, q(v.clone(), 0.01), q(v.clone(), 0.5), q(v.clone(), 0.99), v.iter().fold(0.0, |a: f64, b| a.max(b.abs())));
        }
    }
}

#[test]
#[ignore]
fn c4w() {
    let gw: usize = std::env::var("V_GW").map_or(1024, |v| v.parse().unwrap());
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    for w in W.iter().filter(|w| only.is_empty() && w.0 > 2100 && w.0 < 2200 || only.split(',').any(|s| s == w.0.to_string())) {
        let mut p = world(w, gw);
        let say = |a: &str, k: &str, v: String| println!("W|{}|{}|{}|{gw}|{a}|{k}|{v}", w.0, w.1, w.3);
        let (g, n, cell_km) = (G { w: p.gw, h: p.gh, wrap: p.world }, p.gw * p.gh, p.map_width_km / p.gw as f64);
        let made: Vec<WorldState> = [false, true].iter().map(|&on| { p.relief_reads_rock = on; cartalith_terrain::country::SEEN.lock().unwrap().take(); generate_terrain(&p) }).collect();
        let seen = cartalith_terrain::country::SEEN.lock().unwrap().take();
        let hm: Vec<Vec<f64>> = made.iter().map(|s| s.field.iter().map(|&v| (f64::from(v) - s.sea_level) * p.peak_m / (1.0 - s.sea_level)).collect()).collect();
        // The whole of both finished maps, belt or none.
        for (a, (ws, h)) in ["off", "on "].iter().zip(made.iter().zip(&hm)) {
            let land: Vec<f64> = h.iter().copied().filter(|&v| v >= 0.0).collect();
            let wb = lakes(&p, ws);
            let ch = ws.channels.as_ref().unwrap();
            let dry = (0..n).filter(|&s| ch.chan[s] != 0).filter(|&s| { let (mut i, mut k) = (s, 0); loop { if h[i] < 0.0 || wb[i] != 0 { break false; } let r = ch.recv[i]; if r < 0 { let (x, y) = (i % p.gw, i / p.gw); break !(y == 0 || y == p.gh - 1 || (!p.world && (x == 0 || x == p.gw - 1))); } i = r as usize; k += 1; if k > n { break true; } } }).count();
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, &p);
            let civ = compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            let wet = civ.settlements.iter().filter(|s| { let i = s.placement.y as usize * p.gw + s.placement.x as usize; h[i] < 0.0 || wb[i] != 0 }).count();
            // Terraces: the share of land in the metre bins that hold over three times what the ten beside them do.
            let mut bins = vec![0f64; 9000]; land.iter().for_each(|&v| bins[(v as usize).min(8999)] += 1.0);
            let heap: f64 = (10..8980).filter(|&b| { let by = (b - 5..b).chain(b + 1..b + 6).map(|c| bins[c]).sum::<f64>() / 10.0; bins[b] > 3.0 * by.max(20.0) }).map(|b| bins[b]).sum();
            say(a, "map", format!("sea {:.6} land {:.4} p10 {:.1} p50 {:.1} p90 {:.1} max {:.0}; terraces {:.5}; rivers {} dry {dry}; lake cells {}; towns {} wet {wet} people {}", ws.sea_level, land.len() as f64 / n as f64, q(land.clone(), 0.1), q(land.clone(), 0.5), q(land.clone(), 0.9), q(land.clone(), 1.0), heap / land.len() as f64, ch.chan.iter().filter(|&&c| c != 0).count(), wb.iter().filter(|&&c| c == 2).count(), civ.settlements.len(), civ.settlements.iter().map(|s| u64::from(s.pop)).sum::<u64>()));
        }
        let Some(s) = seen else { say("on ", "same", format!("no wear; fields equal {}", made[0].field == made[1].field)); continue };
        let wbs = [lakes(&p, &made[0]), lakes(&p, &made[1])];
        let step: Vec<Vec<f64>> = [&s.before, &s.after].iter().map(|f| f.iter().map(|&v| (f64::from(v) - s.sea) * s.mpu).collect()).collect();
        let open = |i: usize| s.zone[i] == zone::NONE && step[0][i] >= 0.0;
        let ops: Vec<usize> = (0..n).filter(|&i| open(i)).collect();
        let d: Vec<f64> = (0..n).map(|i| step[1][i] - step[0][i]).collect();
        let dv = |f: &dyn Fn(usize) -> bool| ops.iter().copied().filter(|&i| f(i)).map(|i| d[i]).collect::<Vec<f64>>();
        let all = dv(&|_| true);
        let top = ops.iter().copied().max_by(|&a, &b| d[a].total_cmp(&d[b])).unwrap();
        say("on ", "rise", format!("country {:.3} of land; balance factor {:.2}; change p1 {:.0} p50 {:.1} p99 {:.1} max {:.1} at ({},{}) on {} m, mean {:.2}; higher {:.2}; sea or belt moved {}", ops.len() as f64 / step[0].iter().filter(|&&v| v >= 0.0).count() as f64, s.factor, q(all.clone(), 0.01), q(all.clone(), 0.5), q(all.clone(), 0.99), d[top], top % p.gw, top / p.gw, step[0][top] as i64, mean(&all), all.iter().filter(|&&v| v > 0.5).count() as f64 / all.len() as f64, (0..n).filter(|&i| !open(i) && d[i] != 0.0).count()));
        // 1. The belt's edge, on both the step's own ground and the finished map: the median jump over the edge against the middle of the four jumps further out on either side.
        for (what, pair) in [("step", &step), ("finished", &hm)] {
            let mut o = vec![];
            for (a, f) in pair.iter().enumerate() {
                let (mut e, mut by, mut wall, mut sg) = (vec![], vec![], 0, vec![]);
                for i in (0..n).filter(|&i| open(i)) { for (x, y) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    let l: Option<Vec<usize>> = (-2..=3).map(|t| g.at(i, t * x, t * y)).collect(); // two further out, itself, the zone's three
                    let Some(l) = l else { continue };
                    if !(l[..3].iter().all(|&j| s.zone[j] == zone::NONE) && l[3..].iter().all(|&j| s.zone[j] != zone::NONE)) || l.iter().any(|&j| f[j] <= 0.0 || (what == "finished" && wbs[a][j] != 0)) { continue; }
                    let j = |k: usize| (f[l[k + 1]] - f[l[k]]).abs();
                    let b = (j(0) + j(1) + j(3) + j(4)) / 4.0;
                    e.push(j(2)); sg.push(f[l[3]] - f[l[2]]); by.push(b); wall += usize::from(j(2) > 30.0 && j(2) > 3.0 * b);
                } }
                o.push((e.len(), q(e.clone(), 0.5), q(e.clone(), 0.9), q(e, 0.99), q(by, 0.5), wall, q(sg, 0.5)));
            }
            say("on ", "edge", format!("{what}: crossings {} > {}; jump p50 {:.2} > {:.2} ({:.3}), p90 {:.1} > {:.1}, p99 {:.1} > {:.1}; beside {:.2} > {:.2}; walls {} > {}; belt over country {:.1} > {:.1}", o[0].0, o[1].0, o[0].1, o[1].1, o[1].1 / o[0].1, o[0].2, o[1].2, o[0].3, o[1].3, o[0].4, o[1].4, o[0].5, o[1].5, o[0].6, o[1].6));
        }
        // 2. The change by distance from a belt and from the sea: a moat, a ring or a shelf shows as a kink. Mean change at 1, 2, 3 ... cells.
        for (what, from) in [("belt", (0..n).map(|i| s.zone[i] != zone::NONE).collect::<Vec<_>>()), ("coast", step[0].iter().map(|&v| v < 0.0).collect())] {
            let ring = g.steps(&|i| from[i]);
            let far = |i: usize| open(i);
            let pr = profile(g, &d, &ring, &far, 12);
            let at = |f: &[f64], r: u16| q((0..n).filter(|&i| ring[i] == r && open(i)).map(|i| f[i]).collect(), 0.5);
            say("on ", "rings", format!("{what}: mean change by cell out {:.1?}; at 16, 24, 40, 80 cells {:.1?}; finished height, middle, 1st, 2nd, 4th, 8th cell {:.1?} > {:.1?}", pr, [16u16, 24, 40, 80].map(|r| mean(&(0..n).filter(|&i| ring[i] == r && open(i)).map(|i| d[i]).collect::<Vec<_>>())), [1u16, 2, 4, 8].map(|r| at(&hm[0], r)), [1u16, 2, 4, 8].map(|r| at(&hm[1], r))));
        }
        // 3. Grain (a cell against its four neighbours) of soft low ground and of all country; 4. slope, hard over soft; finished maps and the step's own.
        let hard = |i: usize| matches!(Rock::from_u8(s.rock[i]), Some(Rock::Granite | Rock::Gneiss | Rock::Schist));
        let soft = |i: usize| matches!(Rock::from_u8(s.rock[i]), Some(Rock::Shale | Rock::Sandstone));
        let shale = |i: usize| matches!(Rock::from_u8(s.rock[i]), Some(Rock::Shale));
        let inner: Vec<usize> = ops.iter().copied().filter(|&i| g.four(i).filter(|&j| open(j)).count() == 4).collect();
        for (what, pair) in [("step", &step), ("finished", &hm)] {
            let r: Vec<_> = pair.iter().map(|f| {
                let gr = |i: usize| (4.0 * f[i] - g.four(i).map(|j| f[j]).sum::<f64>()).abs() / 4.0;
                let sl = |i: usize| { let c = |x, y| f[g.at(i, x, y).unwrap()]; ((c(1, 0) - c(-1, 0)).hypot(c(0, 1) - c(0, -1))) / (2000.0 * cell_km) };
                let low: Vec<f64> = inner.iter().copied().filter(|&i| soft(i) && step[0][i] < 500.0).map(gr).collect();
                let any: Vec<f64> = inner.iter().copied().map(gr).collect();
                let (a, b): (Vec<f64>, Vec<f64>) = (inner.iter().copied().filter(|&i| hard(i)).map(sl).collect(), inner.iter().copied().filter(|&i| soft(i)).map(sl).collect());
                let ct: Vec<f64> = inner.iter().copied().filter(|&i| hard(i)).flat_map(|i| g.four(i).filter(|&j| shale(j)).map(move |j| (i, j))).map(|(i, j)| f[i] - f[j]).collect();
                (low.len(), q(low.clone(), 0.5), q(low, 0.99), q(any.clone(), 0.5), q(any, 0.99), a.len(), b.len(), q(a, 0.5) / q(b, 0.5), ct.len(), ct.iter().filter(|&&v| v > 0.0).count() as f64 / ct.len().max(1) as f64)
            }).collect();
            let (a, b) = (r[0], r[1]);
            say("on ", "grain", format!("{what}: soft low {} p50 {:.2} > {:.2}, p99 {:.1} > {:.1} ({:.3}); country p50 {:.2} > {:.2}, p99 {:.1} > {:.1} ({:.3})", a.0, a.1, b.1, a.2, b.2, b.2 / a.2, a.3, b.3, a.4, b.4, b.4 / a.4));
            say("on ", "slope", format!("{what}: hard {} soft {} ratio {:.3} > {:.3}; contacts {} hard higher {:.3} > {:.3}", a.5, a.6, a.7, b.7, a.8, a.9, b.9));
            // 5. Grid marks: the share of the change's own gradients that point within 3 degrees of a row, a column (13.3 % of the circle on ground without a grain), or a diagonal.
            let dir = |f: &dyn Fn(usize) -> f64| { let (mut c, mut dg, mut k) = (0, 0, 0); for &i in &inner { let v = |x, y| f(g.at(i, x, y).unwrap()); let (x, y) = (v(1, 0) - v(-1, 0), v(0, 1) - v(0, -1)); if x.hypot(y) < 0.2 { continue; } let a = y.atan2(x).to_degrees().rem_euclid(90.0); k += 1; c += usize::from(a < 3.0 || a > 87.0); dg += usize::from((a - 45.0).abs() < 3.0); } (c as f64 / k.max(1) as f64, dg as f64 / k.max(1) as f64, k) };
            say("on ", "grid", format!("{what}: ground along {:.4} > {:.4}, diagonal {:.4} > {:.4}; the change itself {:.4?}", dir(&|i| pair[0][i]).0, dir(&|i| pair[1][i]).0, dir(&|i| pair[0][i]).1, dir(&|i| pair[1][i]).1, dir(&|i| pair[1][i] - pair[0][i])));
            // 6. The date line and the rows and columns of the map's own edge: the change's jump there against that between all other columns.
            let jump = |x: usize, f: &dyn Fn(usize) -> f64| mean(&(0..p.gh).map(|y| (y * p.gw + x, y * p.gw + (x + 1) % p.gw)).filter(|&(a, b)| open(a) && open(b)).map(|(a, b)| (f(a) - f(b)).abs()).collect::<Vec<_>>());
            let c = |i: usize| pair[1][i] - pair[0][i];
            let cols: Vec<f64> = (0..p.gw - 1).map(|x| jump(x, &c)).filter(|v| *v > 0.0).collect();
            say("on ", "seam", format!("{what}: change's jump between columns p50 {:.2} p95 {:.2} max {:.2}; over the date line {:.2}; first and last inner column {:.2} {:.2}", q(cols.clone(), 0.5), q(cols.clone(), 0.95), q(cols, 1.0), if p.world { jump(p.gw - 1, &c) } else { f64::NAN }, jump(0, &c), jump(p.gw - 2, &c)));
        }
        // 8. A wall where two rocks meet inside the country: the jump over a contact against its neighbours, as at the belt's edge; and soft low ground's grain with no other rock beside it.
        for (what, pair) in [("step", &step), ("finished", &hm)] {
            let mut o = vec![];
            for f in pair.iter() {
                let (mut e, mut by, mut wall) = (vec![], vec![], 0);
                for i in (0..n).filter(|&i| open(i)) { for (x, y) in [(1i64, 0i64), (0, 1)] {
                    let l: Option<Vec<usize>> = (-1..=2).map(|t| g.at(i, t * x, t * y)).collect();
                    let Some(l) = l else { continue };
                    if l.iter().any(|&j| !open(j) || f[j] <= 0.0) || s.rock[l[1]] == s.rock[l[2]] { continue; }
                    let j = |k: usize| (f[l[k + 1]] - f[l[k]]).abs();
                    let b = (j(0) + j(2)) / 2.0;
                    e.push(j(1)); by.push(b); wall += usize::from(j(1) > 30.0 && j(1) > 3.0 * b);
                } }
                let calm: Vec<f64> = inner.iter().copied().filter(|&i| soft(i) && step[0][i] < 500.0 && g.four(i).all(|j| s.rock[j] == s.rock[i])).map(|i| (4.0 * f[i] - g.four(i).map(|j| f[j]).sum::<f64>()).abs() / 4.0).collect();
                o.push((e.len(), q(e.clone(), 0.5), q(e.clone(), 0.99), q(by.clone(), 0.5), q(by, 0.99), wall, q(calm.clone(), 0.5), q(calm, 0.99)));
            }
            let (a, b) = (o[0], o[1]);
            say("on ", "contact", format!("{what}: {} jump p50 {:.2} > {:.2}, p99 {:.1} > {:.1}; beside p50 {:.2} > {:.2}, p99 {:.1} > {:.1}; walls {} > {} ({:.2} > {:.2} %); soft low ground, one rock: grain p50 {:.2} > {:.2}, p99 {:.1} > {:.1} ({:.3})", a.0, a.1, b.1, a.2, b.2, a.3, b.3, a.4, b.4, a.5, b.5, 100.0 * a.5 as f64 / a.0.max(1) as f64, 100.0 * b.5 as f64 / b.0.max(1) as f64, a.6, b.6, a.7, b.7, b.7 / a.7));
        }
        // 9. The same contacts by pair of rocks: harder side over softer (the table's own order), the lean of the step in degrees, and how far out the step reaches (cells 1 to 4 on each side).
        let kap = |i: usize| match Rock::from_u8(s.rock[i]) { Some(Rock::Granite | Rock::Gneiss | Rock::Schist) => 0, Some(Rock::Shale) => 2, _ => 1 };
        for (hi, lo, name) in [(0u8, 1u8, "crystalline over middle"), (0, 2, "crystalline over shale"), (1, 2, "middle over shale")] {
            let mut lines = vec![];
            for i in (0..n).filter(|&i| open(i)) { for (x, y) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                let l: Option<Vec<usize>> = (-3..=4).map(|t| g.at(i, t * x, t * y)).collect();
                let Some(l) = l else { continue };
                if l.iter().all(|&j| open(j) && hm[0][j] > 0.0 && hm[1][j] > 0.0) && l[..4].iter().all(|&j| kap(j) == hi) && l[4..].iter().all(|&j| kap(j) == lo) { lines.push(l); }
            } }
            let pr = |f: &[f64]| (0..7).map(|k| q(lines.iter().map(|l| f[l[k]] - f[l[k + 1]]).collect(), 0.5)).collect::<Vec<f64>>();
            let lean = |f: &[f64], p: f64| q(lines.iter().map(|l| ((f[l[3]] - f[l[4]]) / (1000.0 * cell_km)).atan().to_degrees()).collect(), p);
            say("on ", "pair", format!("{name}: {} lines; drop from cell to cell across, middle: step {:.1?} > {:.1?}, finished {:.1?} > {:.1?}; lean of the finished step p50 {:.1} > {:.1}, p90 {:.1} > {:.1} degrees", lines.len(), pr(&step[0]), pr(&step[1]), pr(&hm[0]), pr(&hm[1]), lean(&hm[0], 0.5), lean(&hm[1], 0.5), lean(&hm[0], 0.9), lean(&hm[1], 0.9)));
        }
        if let Ok(dir) = std::env::var("V_DUMP") { for (k, f) in [("off", &hm[0]), ("on", &hm[1])] { std::fs::write(format!("{dir}/{}_{k}.f32", w.0), f.iter().flat_map(|&h| (h as f32).to_le_bytes()).collect::<Vec<_>>()).unwrap(); } std::fs::write(format!("{dir}/{}_rock.u8", w.0), &s.rock).unwrap(); std::fs::write(format!("{dir}/{}_zone.u8", w.0), &s.zone).unwrap(); }
        // 7. Whole maps, belt and country apart: heights.
        for (what, z) in [("country", false), ("belt", true)] {
            let v = |a: usize, r: f64| q((0..n).filter(|&i| (s.zone[i] != zone::NONE) == z && hm[a][i] >= 0.0).map(|i| hm[a][i]).collect(), r);
            say("on ", "heights", format!("{what}: p10 {:.1} > {:.1}, p50 {:.1} > {:.1} ({:.4}), p90 {:.1} > {:.1} ({:.4})", v(0, 0.1), v(1, 0.1), v(0, 0.5), v(1, 0.5), v(1, 0.5) / v(0, 0.5), v(0, 0.9), v(1, 0.9), v(1, 0.9) / v(0, 0.9)));
        }
        // Land gained or lost on the finished map, and the coast's own step (land cell over 0 beside a sea cell).
        let coast = |f: &[f64]| (0..n).filter(|&i| f[i] >= 0.0).flat_map(|i| g.four(i).map(move |j| (i, j))).filter(|&(_, j)| f[j] < 0.0).map(|(i, _)| f[i]).collect::<Vec<f64>>();
        let (a, b) = (coast(&hm[0]), coast(&hm[1]));
        say("on ", "coast", format!("land to sea {} sea to land {}; height of the shore cell p50 {:.2} > {:.2}, p90 {:.1} > {:.1}, p99 {:.1} > {:.1}; shore cells {} > {}", (0..n).filter(|&i| hm[0][i] >= 0.0 && hm[1][i] < 0.0).count(), (0..n).filter(|&i| hm[0][i] < 0.0 && hm[1][i] >= 0.0).count(), q(a.clone(), 0.5), q(b.clone(), 0.5), q(a.clone(), 0.9), q(b.clone(), 0.9), q(a.clone(), 0.99), q(b.clone(), 0.99), a.len(), b.len()));
    }
}
