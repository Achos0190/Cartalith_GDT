//! The C-10 check: my own reading of worlds of my own seeds, on the tree as it would go live. `V_WORLDS` picks worlds, `V_MODE` what is measured.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::cover::{Seen, SEEN};
use cartalith_terrain::geology::{m_to_norm, Rock, R_EXPOSE_M};
use Rock::*;
type W = (&'static str, i32, f64, bool, bool, Option<(f64, f64)>);
/// Name, seed, km, belts, planet, latitudes. A to D and the regions are mine; the last four are the builder's, for its own claims.
const WORLDS: [W; 34] = [
    ("A", 2718, 40_075.0, true, true, None),
    ("B", 1618, 40_075.0, true, true, None),
    ("C", 4669, 40_075.0, true, true, None),
    ("D", 1202, 40_075.0, false, true, None),
    ("150b", 1414, 150.0, true, false, None),
    ("150c", 1732, 150.0, false, false, None),
    ("400b", 2236, 400.0, true, false, Some((20.0, 10.0))),
    ("400c", 2645, 400.0, false, false, None),
    ("800b", 3317, 800.0, true, false, None),
    ("800c", 3606, 800.0, false, false, None),
    ("1600b", 4123, 1600.0, true, false, Some((5.0, -10.0))),
    ("1600c", 4359, 1600.0, false, false, None),
    ("3200b", 4796, 3200.0, true, false, None),
    ("3200b2", 5385, 3200.0, true, false, Some((70.0, 45.0))),
    ("6400b", 5477, 6400.0, true, false, None),
    ("800b2", 5568, 800.0, true, false, None),
    ("x71077345", 71_077_345, 800.0, true, false, None),
    ("x810621", 810_621, 800.0, true, false, Some((85.0, 65.0))),
    ("x11", 11, 150.0, true, false, Some((28.0, 26.0))),
    ("x8675", 8675, 40_075.0, true, true, None),
    // The recheck: candidates for two new maps with arches (`V_MODE=find`).
    ("n1", 6007, 800.0, true, false, None), ("n2", 6011, 800.0, true, false, None), ("n3", 6029, 1600.0, true, false, None), ("n4", 6037, 1600.0, true, false, None), ("n5", 6043, 3200.0, true, false, None),
    ("n6", 6047, 3200.0, true, false, None), ("n7", 6053, 800.0, true, false, None), ("n8", 6067, 1600.0, true, false, None), ("n9", 6073, 3200.0, true, false, None), ("n10", 6079, 800.0, true, false, None),
    ("n11", 6089, 1600.0, true, false, None), ("n12", 6091, 800.0, true, false, None), ("n13", 6101, 3200.0, true, false, None), ("n14", 6113, 1600.0, true, false, None),
];
fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}
fn params_of(w: &W, on: bool, gw: usize) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.1, w.2, gw, reference_grid_h(gw, w.4));
    (p.world, p.use_gpu) = (w.4, false);
    (p.geology_cover, p.rebound_lifts_beds, p.civ.rock_column) = (on, on, on);
    if w.3 {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    if let Some(l) = w.5 {
        (p.climate.lat_n, p.climate.lat_s) = l;
    }
    if let Some(b) = env("V_BLUR") {
        p.tect.blur_r *= b.parse::<f64>().unwrap();
    }
    if env("V_NOKARST").is_some() {
        p.geology_karst = false;
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn make(p: &WorldParams) -> (WorldState, Option<Seen>) {
    *SEEN.lock().unwrap() = None;
    let ws = generate_terrain(p);
    let s = SEEN.lock().unwrap().take();
    (ws, s)
}
fn pct(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q) as usize]
}
const ZN: [&str; 10] = ["none", "foreland", "fold", "arches", "core", "plateau", "retro", "forearc", "trench", "internal"];
struct M<'a> {
    p: &'a WorldParams,
    ws: &'a WorldState,
    rock: Vec<Rock>,
    mpu: f64,
}
impl<'a> M<'a> {
    fn new(p: &'a WorldParams, ws: &'a WorldState) -> Self {
        let col = ws.geology.column().unwrap();
        let r = m_to_norm(R_EXPOSE_M, ws.sea_level, p.peak_m) as f32;
        M { p, ws, rock: (0..p.gw * p.gh).map(|i| col.exposed(i, ws.field[i], r).unwrap()).collect(), mpu: p.peak_m / (1.0 - ws.sea_level) }
    }
    fn h(&self, i: usize) -> f64 {
        (f64::from(self.ws.field[i]) - self.ws.sea_level) * self.mpu
    }
    fn land(&self) -> Vec<usize> {
        (0..self.p.gw * self.p.gh).filter(|&i| self.h(i) >= 0.0).collect()
    }
    fn area(&self, i: usize) -> f64 {
        if self.p.world { (((i / self.p.gw) as f64 + 0.5) / self.p.gh as f64 * std::f64::consts::PI).sin() } else { 1.0 }
    }
    fn at(&self, x: i64, y: i64) -> Option<usize> {
        let (w, h) = (self.p.gw as i64, self.p.gh as i64);
        let x = if self.p.world { x.rem_euclid(w) } else { x };
        (x >= 0 && x < w && y >= 0 && y < h).then(|| (y * w + x) as usize)
    }
    fn n8(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = ((i % self.p.gw) as i64, (i / self.p.gw) as i64);
        (0..9).filter(|&k| k != 4).filter_map(move |k| self.at(x + k % 3 - 1, y + k / 3 - 1))
    }
    fn shares(&self, cells: &[usize]) -> String {
        let t: f64 = cells.iter().map(|&i| self.area(i)).sum();
        let s = |r: &[Rock]| 100.0 * cells.iter().filter(|&&i| r.contains(&self.rock[i])).map(|&i| self.area(i)).sum::<f64>() / t.max(1e-9);
        format!(
            "sediments {:.1} (lime {:.1} sand {:.1} shale {:.1}), crystalline {:.1} (granite {:.1} gneiss {:.1} schist {:.1}), volcanic {:.1}",
            s(&[Limestone, Sandstone, Shale, Unconsolidated]), s(&[Limestone]), s(&[Sandstone]), s(&[Shale]), s(&[Granite, Gneiss, Schist]), s(&[Granite]), s(&[Gneiss]), s(&[Schist]), s(&[PlateauBasalt, OceanicBasalt, Andesite, Tuff])
        )
    }
    /// Slope to the steepest of the four sides.
    fn slope(&self, i: usize) -> f64 {
        let (x, y) = ((i % self.p.gw) as i64, (i / self.p.gw) as i64);
        [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|d| self.at(x + d.0, y + d.1)).map(|j| (self.h(i) - self.h(j)).abs()).fold(0.0, f64::max) / (self.p.map_width_km * 1000.0 / self.p.gw as f64)
    }
    /// Relief, highest less lowest, in a square of about `km` a side.
    fn relief(&self, i: usize, km: f64) -> f64 {
        let r = ((km / 2.0 / (self.p.map_width_km / self.p.gw as f64)).round() as i64).clamp(1, 24);
        let (x, y) = ((i % self.p.gw) as i64, (i / self.p.gw) as i64);
        let (mut a, mut b) = (f64::MAX, f64::MIN);
        for dy in -r..=r {
            for dx in -r..=r {
                if let Some(j) = self.at(x + dx, y + dy) {
                    let v = self.h(j).max(0.0);
                    a = a.min(v);
                    b = b.max(v);
                }
            }
        }
        b - a
    }
}

/// Points 2 and 4: rocks, the pattern, the date line, the bed met against the bed shown, what moved the ground unseen by the beds.
fn pattern(name: &str, m: &M, s: &Seen) {
    let (gw, gh) = (m.p.gw, m.p.gh);
    let land = m.land();
    let z = |i: usize| s.zone.as_ref().map_or(zone::NONE, |z| z[i]) as usize;
    println!("V|{name}|rocks|{}", m.shares(&land));
    let band = |f: &dyn Fn(usize) -> bool| m.shares(&land.iter().copied().filter(|&i| f(i)).collect::<Vec<_>>());
    println!("V|{name}|under 200 m|{}", band(&|i| m.h(i) < 200.0));
    println!("V|{name}|over 1500 m, outside belts|{}", band(&|i| m.h(i) > 1500.0 && z(i) == 0));
    for k in 1..10 {
        let c: Vec<usize> = land.iter().copied().filter(|&i| z(i) == k).collect();
        if c.len() > 500 {
            println!("V|{name}|zone {}|{:.1} % of the land; {}", ZN[k], 100.0 * c.len() as f64 / land.len() as f64, m.shares(&c));
        }
    }
    // Patches of one rock on land.
    let mut seen = vec![false; gw * gh];
    let (mut patches, mut tiny, mut largest, mut round) = (0usize, 0usize, 0usize, 0usize);
    for &q in &land {
        if seen[q] {
            continue;
        }
        seen[q] = true;
        let (mut c, mut k) = (vec![q], 0);
        while k < c.len() {
            for j in m.n8(c[k]).collect::<Vec<_>>() {
                if !seen[j] && m.h(j) >= 0.0 && m.rock[j] == m.rock[q] {
                    seen[j] = true;
                    c.push(j);
                }
            }
            k += 1;
        }
        patches += 1;
        if c.len() < 9 {
            tiny += c.len();
        }
        largest = largest.max(c.len());
        // Patches of 200 cells and more with under 6 % of their cells outside a disc of their own area.
        if c.len() >= 200 {
            let r = (c.len() as f64 / std::f64::consts::PI).sqrt();
            let (cx, cy) = (c.iter().map(|i| (i % gw) as f64).sum::<f64>() / c.len() as f64, c.iter().map(|i| (i / gw) as f64).sum::<f64>() / c.len() as f64);
            let out = c.iter().filter(|&&i| ((i % gw) as f64 - cx).hypot((i / gw) as f64 - cy) > r + 0.7).count();
            if (out as f64) < 0.06 * c.len() as f64 {
                round += 1;
            }
        }
    }
    println!("V|{name}|patches|{patches}, {:.2} % of the land in patches under 9 cells, the largest {:.1} %, near-discs of 200 cells and more {round}", 100.0 * tiny as f64 / land.len() as f64, 100.0 * largest as f64 / land.len() as f64);
    // Straight contacts: the longest run of one contact along a row or a column, beside the coast's own longest run.
    let differs = |a: usize, b: usize, coast: bool| {
        if coast { (m.h(a) >= 0.0) != (m.h(b) >= 0.0) } else { m.h(a) >= 0.0 && m.h(b) >= 0.0 && m.rock[a] != m.rock[b] && z(a) == 0 && z(b) == 0 }
    };
    if env("V_SAMPLES").is_some() {
        // The four longest straight contacts down a column, and what lies on either side.
        let mut runs: Vec<(usize, usize, usize)> = vec![];
        for x in 0..gw - 1 {
            let mut run = 0;
            for y in 0..=gh {
                if y < gh && differs(y * gw + x, y * gw + x + 1, false) { run += 1; } else { if run > 14 { runs.push((run, x, y - run)); } run = 0; }
            }
        }
        runs.sort_by(|a, b| b.cmp(a));
        let (margin_d, near) = cartalith_terrain::geology::labelled_boundary_distance(gw, gh, m.p.world, &m.ws.boundary_mask);
        let c = s.cover.as_ref().unwrap();
        for &(n, x, y) in runs.iter().take(6) {
            let i = (y + n / 2) * gw + x;
            println!("V|{name}|straight run|{n} cells down at {x},{y}: {:?} beside {:?}; margin kind {} at {:.0} km; beds {:06b} and {:06b}, thick {:.0} and {:.0} m, depth {:.0} and {:.0}, crust {:.2} and {:.2}, height {:.0} and {:.0} m", m.rock[i], m.rock[i + 1], m.ws.boundary_type[near[i] as usize], f64::from(margin_d[i]) * m.p.map_width_km / gw as f64, c.beds[i], c.beds[i + 1], c.thick_m[i], c.thick_m[i + 1], c.depth_m[i], c.depth_m[i + 1], m.ws.crust_field[i], m.ws.crust_field[i + 1], m.h(i), m.h(i + 1));
        }
    }
    for coast in [false, true] {
        let (mut v, mut h, mut nv, mut nh) = (0, 0, 0usize, 0usize);
        for x in 0..gw - 1 {
            let mut run = 0;
            for y in 0..gh {
                if differs(y * gw + x, y * gw + x + 1, coast) { run += 1; nv += 1; v = v.max(run); } else { run = 0; }
            }
        }
        for y in 0..gh - 1 {
            let mut run = 0;
            for x in 0..gw {
                if differs(y * gw + x, y * gw + gw + x, coast) { run += 1; nh += 1; h = h.max(run); } else { run = 0; }
            }
        }
        println!("V|{name}|straight, {}|longest run down {v}, across {h} cells; contacts down {nv}, across {nh}", if coast { "coast" } else { "rock outside belts" });
    }
    if let Some(f) = s.frame {
        // Contacts per tenth of a lattice cell: a grid mark is a tenth that stands out.
        for lat in [300.0, 700.0, 2200.0] {
            if m.p.map_width_km < lat * 4.0 {
                continue;
            }
            let (mut hx, mut hy) = ([0usize; 10], [0usize; 10]);
            let l = cartalith_terrain::planet_window::PLANET_KM / (cartalith_terrain::planet_window::PLANET_KM / lat).round();
            for &i in &land {
                if i % gw + 1 >= gw || i / gw + 1 >= gh {
                    continue;
                }
                let (xk, yk) = f.km(i % gw, i / gw);
                if differs(i, i + 1, false) { hx[((xk / l).rem_euclid(1.0) * 10.0) as usize % 10] += 1; }
                if differs(i, i + gw, false) { hy[((yk / l).rem_euclid(1.0) * 10.0) as usize % 10] += 1; }
            }
            let e = |h: [usize; 10]| {
                let t = h.iter().sum::<usize>().max(1) as f64 / 10.0;
                h.map(|v| format!("{:.1}", v as f64 / t)).join(" ")
            };
            println!("V|{name}|contacts over a {lat:.0} km lattice cell|x {} / y {}", e(hx), e(hy));
        }
    }
    if m.p.world {
        let col = |x: usize| {
            let (mut n, mut d, mut st) = (0usize, 0usize, 0.0);
            for y in 0..gh {
                let (a, b) = (y * gw + x, y * gw + (x + 1) % gw);
                if m.h(a) >= 0.0 && m.h(b) >= 0.0 {
                    n += 1;
                    d += usize::from(m.rock[a] != m.rock[b]);
                    st += (m.h(a) - m.h(b)).abs();
                }
            }
            (n, 100.0 * d as f64 / n.max(1) as f64, st / n.max(1) as f64)
        };
        let l = col(gw - 1);
        let (mut e, mut t): (Vec<f64>, Vec<f64>) = (0..gw - 1).map(col).filter(|c| c.0 >= 20).map(|c| (c.1, c.2)).unzip();
        println!("V|{name}|date line|rock changes on {:.1} % of {} rows, other columns {:.1} median {:.1} most; step {:.0} m, others {:.0} median {:.0} most", l.1, l.0, pct(&mut e, 0.5), pct(&mut e, 1.0), l.2, pct(&mut t, 0.5), pct(&mut t, 1.0));
    }
    // The bed the belt's erosion met last against the bed on the map when it was done.
    let c = s.cover.as_ref().unwrap();
    let col = m.ws.geology.column().unwrap();
    if let Some(met) = &s.met {
        let (margin_d, near_margin) = cartalith_terrain::geology::labelled_boundary_distance(gw, gh, m.p.world, &m.ws.boundary_mask);
        let mut kinds = [0usize; 6];
        let (mut n, mut bad, mut through) = ([0usize; 10], [0usize; 10], 0usize);
        for i in 0..gw * gh {
            if f64::from(s.ground[i]) < m.ws.sea_level || col.volcanic_setting[i] != 0 {
                continue;
            }
            n[z(i)] += 1;
            if met[i] != col.rock_top[i] {
                bad[z(i)] += 1;
                // Which margin is nearest where the two differ, and a few such cells in full.
                let near = m.ws.boundary_type[near_margin[i] as usize] as usize;
                kinds[near.min(5)] += 1;
                if env("V_SAMPLES").is_some() && kinds.iter().sum::<usize>() % 40_000 == 1 {
                    let d = |i: usize| (f64::from(s.ground[i]) - f64::from(col.contact[i])) * s.mpu;
                    println!("V|{name}|sample|zone {} margin kind {near} at {:.1} km; cover {:.0} m thick, depth {:.0} m, cut {:.0} m; met {:?}, shown {:?} with {:?} {:.0} m under it; beds {:?}; crust {:.2}", ZN[z(i)], f64::from(margin_d[i]) * m.p.map_width_km / gw as f64, c.thick_m[i], c.depth_m[i], s.cut[i], Rock::from_u8(met[i]), col.top(i), Rock::from_u8(col.rock_sub[i]), d(i), c.rock_at(i, c.deep_m(i, 0.0)), m.ws.crust_field[i]);
                }
                if let Some((r, k)) = c.rock_at(i, c.deep_m(i, 0.0)).1 {
                    through += usize::from(f64::from(s.cut.get(i).copied().unwrap_or(0.0)) > k && r as u8 == met[i]);
                }
            }
        }
        let t = (0..10).filter(|&k| n[k] > 0).map(|k| format!("{} {:.2} % of {}", ZN[k], 100.0 * bad[k] as f64 / n[k] as f64, n[k])).collect::<Vec<_>>().join(", ");
        println!("V|{name}|bed met is not the bed shown|{t}; {through} of {} cells were cut through two beds; nearest margin there none/collision/subduction/island arc/rift/transform {kinds:?}", bad.iter().sum::<usize>());
    }
    // What moved the ground between the moment the depths were set and S14, beside the belt's cut: neither worn nor cut in the beds.
    if !s.first.is_empty() {
        for (k, zn) in ZN.iter().enumerate() {
            let mut d: Vec<f64> = (0..gw * gh)
                .filter(|&i| z(i) == k && f64::from(s.ground[i]) >= m.ws.sea_level && col.volcanic_setting[i] == 0)
                .map(|i| ((f64::from(s.first[i]) - s.first_sea) * s.first_mpu - f64::from(s.cut.get(i).copied().unwrap_or(0.0))) - (f64::from(s.ground[i]) - m.ws.sea_level) * s.mpu)
                .collect();
            if d.len() > 500 {
                println!("V|{name}|ground lost unseen by the beds, {zn}|p5 {:.0} p25 {:.0} p50 {:.0} p75 {:.0} p95 {:.0} m (minus is gained)", pct(&mut d, 0.05), pct(&mut d, 0.25), pct(&mut d, 0.5), pct(&mut d, 0.75), pct(&mut d, 0.95));
            }
        }
    }
}

/// Point 5: heights, slope and relief per zone, `a` off and `b` on, over the land both have.
fn mountains(name: &str, a: &M, b: &M, z: &[u8]) {
    let both: Vec<usize> = (0..z.len()).filter(|&i| a.h(i) >= 0.0 && b.h(i) >= 0.0).collect();
    let part = |label: &str, c: &[usize]| {
        if c.len() < 400 {
            return;
        }
        let q = |m: &M, f: &dyn Fn(&M, usize) -> f64, p: f64| pct(&mut c.iter().step_by((c.len() / 40_000).max(1)).map(|&i| f(m, i)).collect::<Vec<_>>(), p);
        let h = |m: &M, i: usize| m.h(i);
        let sl = |m: &M, i: usize| m.slope(i) * 1000.0;
        let r = |m: &M, i: usize| m.relief(i, if m.p.world { 80.0 } else { 10.0 });
        println!(
            "V|{name}|mountain {label}|{:.1} % of the land; height p50 {:.0} > {:.0}, p90 {:.0} > {:.0}, p99 {:.0} > {:.0} m; slope p50 {:.1} > {:.1}, p95 {:.0} > {:.0} m a km; relief p50 {:.0} > {:.0}, p90 {:.0} > {:.0} m",
            100.0 * c.len() as f64 / both.len() as f64, q(a, &h, 0.5), q(b, &h, 0.5), q(a, &h, 0.9), q(b, &h, 0.9), q(a, &h, 0.99), q(b, &h, 0.99), q(a, &sl, 0.5), q(b, &sl, 0.5), q(a, &sl, 0.95), q(b, &sl, 0.95), q(a, &r, 0.5), q(b, &r, 0.5), q(a, &r, 0.9), q(b, &r, 0.9)
        );
    };
    part("all land", &both);
    for (k, zn) in ZN.iter().enumerate() {
        part(zn, &both.iter().copied().filter(|&i| usize::from(z[i]) == k).collect::<Vec<_>>());
    }
    let top = |m: &M| (0..z.len()).map(|i| m.h(i)).fold(0.0, f64::max);
    println!("V|{name}|summit|{:.0} > {:.0} m", top(a), top(b));
}

/// Point 6: the land whose water, run down the steepest side of the finished surface, ends in a hollow and not in the sea or off the map.
fn stuck(name: &str, m: &M) {
    let (gw, gh) = (m.p.gw, m.p.gh);
    let n = gw * gh;
    let grade = |i: usize, j: usize| (m.h(i) - m.h(j)) / if i % gw != j % gw && i / gw != j / gw { std::f64::consts::SQRT_2 } else { 1.0 };
    let down: Vec<usize> = (0..n).map(|i| m.n8(i).filter(|&j| m.ws.field[j] < m.ws.field[i]).max_by(|&a, &b| grade(i, a).total_cmp(&grade(i, b))).unwrap_or(i)).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| m.ws.field[b].total_cmp(&m.ws.field[a]));
    let mut acc: Vec<f64> = (0..n).map(|i| f64::from(u8::from(m.h(i) >= 0.0))).collect();
    for &i in &order {
        if down[i] != i && m.h(i) >= 0.0 {
            let v = acc[i];
            acc[down[i]] += v;
        }
    }
    let land = m.land().len() as f64;
    let edge = |i: usize| !m.p.world && (i % gw == 0 || i % gw == gw - 1) || i / gw == 0 || i / gw == gh - 1;
    let mut pits: Vec<usize> = (0..n).filter(|&i| m.h(i) >= 0.0 && down[i] == i && !edge(i)).collect();
    pits.sort_by(|&a, &b| acc[b].total_cmp(&acc[a]));
    let all: f64 = pits.iter().map(|&i| acc[i]).sum();
    let on = |r: Rock| format!("{} with {:.1} %", pits.iter().filter(|&&i| m.rock[i] == r).count(), 100.0 * pits.iter().filter(|&&i| m.rock[i] == r).map(|&i| acc[i]).sum::<f64>() / land);
    let river = |i: usize| m.ws.river_mask.as_ref().is_some_and(|r| r[i] != 0);
    println!(
        "V|{name}|stuck|{:.1} % of the land drains into {} hollows: on limestone {}, sandstone {}, shale {}, granite {}; hollows on a carved river take {:.1} %; the ten largest {}",
        100.0 * all / land, pits.len(), on(Limestone), on(Sandstone), on(Shale), on(Granite), 100.0 * pits.iter().filter(|&&i| river(i)).map(|&i| acc[i]).sum::<f64>() / land,
        pits.iter().take(10).map(|&i| format!("{:.1} % at {},{} {:?} {:.0} m, lowest side {:.2} m up", 100.0 * acc[i] / land, i % gw, i / gw, m.rock[i], m.h(i), m.n8(i).map(|j| m.h(j)).fold(f64::MAX, f64::min) - m.h(i))).collect::<Vec<_>>().join("; ")
    );
}

/// The builder's figure for point 6: the share of the belt's cells whose steepest way down ends in a hollow inside the belt, on the ground right
/// after the belt's own erosion (S14's), and the hollows that hold most of them.
fn belt_stuck(name: &str, m: &M, ground: &[f32], z: &[u8]) {
    let (gw, gh) = (m.p.gw, m.p.gh);
    let sea = m.ws.sea_level as f32;
    let grade = |i: usize, j: usize| (f64::from(ground[i]) - f64::from(ground[j])) / if i % gw != j % gw && i / gw != j / gw { std::f64::consts::SQRT_2 } else { 1.0 };
    let mut to: Vec<usize> = (0..gw * gh).map(|i| if ground[i] < sea { i } else { m.n8(i).filter(|&j| ground[j] < ground[i]).max_by(|&a, &b| grade(i, a).total_cmp(&grade(i, b))).unwrap_or(i) }).collect();
    for _ in 0..24 {
        to = (0..to.len()).map(|i| to[to[i]]).collect();
    }
    let edge = |i: usize| i % gw == 0 || i % gw == gw - 1 || i / gw == 0 || i / gw == gh - 1;
    let belt: Vec<usize> = (0..gw * gh).filter(|&i| z[i] != zone::NONE && ground[i] >= sea).collect();
    let mut held = std::collections::BTreeMap::<usize, usize>::new();
    for &i in &belt {
        let e = to[i];
        if ground[e] >= sea && z[e] != zone::NONE && !edge(e) {
            *held.entry(e).or_default() += 1;
        }
    }
    let mut v: Vec<(usize, usize)> = held.iter().map(|(&e, &n)| (n, e)).collect();
    v.sort_by(|a, b| b.cmp(a));
    let n = belt.len() as f64;
    println!(
        "V|{name}|belt water stuck at S14|{:.3} of the belt in {} hollows; the eight largest {}",
        v.iter().map(|x| x.0).sum::<usize>() as f64 / n, v.len(),
        v.iter().take(8).map(|&(c, e)| format!("{:.3} at {},{} {} {:.0} m, sill {:.2} m", c as f64 / n, e % gw, e / gw, ZN[z[e] as usize], (f64::from(ground[e]) - m.ws.sea_level) * m.mpu, m.n8(e).map(|j| f64::from(ground[j]) - f64::from(ground[e])).fold(f64::MAX, f64::min) * m.mpu)).collect::<Vec<_>>().join("; ")
    );
}

/// The recheck: a belt's arches by how far the belt lifted them: rock on the finished land, cover, the belt's cut; and how much of what is bare lies on low lift.
fn arches(name: &str, m: &M, s: &Seen) {
    let (Some(z), Some(c)) = (s.zone.as_deref(), s.cover.as_ref()) else { return };
    let here: Vec<usize> = m.land().into_iter().filter(|&i| z[i] == zone::BASEMENT_ARCHES).collect();
    if here.len() < 300 || s.lift.is_empty() {
        println!("V|{name}|arches|none");
        return;
    }
    let bare = |i: usize| matches!(m.rock[i], Granite | Gneiss | Schist);
    println!("V|{name}|arches|{:.1} % of the land; bare basement on {:.0} %; {}", 100.0 * here.len() as f64 / m.land().len() as f64, 100.0 * here.iter().filter(|&&i| bare(i)).count() as f64 / here.len() as f64, m.shares(&here));
    for (lo, hi) in [(-1.0, 50.0), (50.0, 200.0), (200.0, 400.0), (400.0, 800.0), (800.0, 1500.0), (1500.0, 3000.0), (3000.0, 1e9)] {
        let b: Vec<usize> = here.iter().copied().filter(|&i| f64::from(s.lift[i]) > lo && f64::from(s.lift[i]) <= hi).collect();
        if b.len() < 50 { continue; }
        let q = |f: &dyn Fn(usize) -> f64, p: f64| pct(&mut b.iter().map(|&i| f(i)).collect::<Vec<_>>(), p);
        println!(
            "V|{name}|arches lifted {lo:.0} to {hi:.0} m|{:.0} % of them; bare {:.0} %; cover laid p10 {:.0} p50 {:.0} p90 {:.0} m; worn p50 {:.0}; cut by the belt p50 {:.0} p90 {:.0}; height now p50 {:.0} p90 {:.0} m",
            100.0 * b.len() as f64 / here.len() as f64, 100.0 * b.iter().filter(|&&i| bare(i)).count() as f64 / b.len() as f64, q(&|i| f64::from(c.thick_m[i]), 0.1), q(&|i| f64::from(c.thick_m[i]), 0.5), q(&|i| f64::from(c.thick_m[i]), 0.9),
            q(&|i| f64::from(c.depth_m[i]), 0.5), q(&|i| f64::from(s.cut.get(i).copied().unwrap_or(0.0)), 0.5), q(&|i| f64::from(s.cut.get(i).copied().unwrap_or(0.0)), 0.9), q(&|i| m.h(i), 0.5), q(&|i| m.h(i), 0.9)
        );
    }
    // Speckle inside the zone: a cell whose rock fewer than 3 of its 8 neighbours share.
    let odd = here.iter().filter(|&&i| m.n8(i).filter(|&j| m.rock[j] == m.rock[i]).count() < 3).count();
    println!("V|{name}|arches, speckle|{:.1} %", 100.0 * odd as f64 / here.len() as f64);
}

/// The civilisation of a world, as a new world gets it (`keep` none) or a Recompute (`keep`).
fn civ(p: &WorldParams, ws: &WorldState, keep: Option<KeptCiv>) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], keep, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// Point 7: the towns, their food and trade, off against on, and whether every reader names one rock.
fn towns(name: &str, arms: [&M; 2]) {
    let mut was: Vec<(usize, usize, f64)> = vec![];
    let mut fed = 0.0;
    for (k, m) in arms.into_iter().enumerate() {
        let p = m.p;
        let c = civ(p, m.ws, None);
        let lith = c.lithology(m.ws, m.ws.sea_level, p.peak_m);
        let land = m.land();
        let km2 = (p.map_width_km / p.gw as f64).powi(2);
        let people: f64 = land.iter().map(|&i| f64::from(c.dens[i]) * km2 * m.area(i)).sum();
        let here: Vec<(usize, usize, f64)> = c.settlements.iter().map(|s| (s.placement.x, s.placement.y, s.pop as f64)).collect();
        let biome = cartalith_civ::build_biome_raster(&c.water_bodies, &m.ws.temperature, &m.ws.rainfall);
        let r = cartalith_civ::build_resource_potentials(
            &lith, Some(&m.ws.boundary_type), Some(&m.ws.shear_field), Some(&m.ws.flow_discharge), Some(&biome), &m.ws.field, &m.ws.rainfall, &m.ws.age_field, p.gw, p.gh, m.ws.sea_level, Some(&m.ws.volcanic_field), true, false, p.world,
        );
        let whole: f64 = land.iter().map(|&i| m.area(i)).sum();
        let has = |v: &[f32]| 100.0 * land.iter().filter(|&&i| v[i] > 0.0).map(|&i| m.area(i)).sum::<f64>() / whole;
        let res = landmark_resource_pairs(&r).iter().map(|(g, v)| format!("{g} {:.0} % / {}", has(v), c.trade_balances.iter().filter(|b| b.exports.contains(g)).count())).collect::<Vec<_>>().join(", ");
        println!("V|{name}|towns {}|{} places, {:.0} people in them, {:.0} on the land{}; land with each good / places that sell it: {res}", if k == 0 { "off" } else { "on" }, here.len(), here.iter().map(|h| h.2).sum::<f64>(), people, if k == 1 { format!(" ({:.2} times)", people / fed) } else { String::new() });
        if k == 0 {
            was = here;
            fed = people;
            continue;
        }
        println!("V|{name}|towns that stay|{} of {} on their cell", was.iter().filter(|a| here.iter().any(|b| (a.0, a.1) == (b.0, b.1))).count(), was.len());
        let drawn = cartalith_civ::build_lithology(&m.ws.field, &m.ws.age_field, &m.ws.volcanic_field, &m.ws.crust_field, &m.ws.resistance_field, &m.ws.rainfall, m.ws.sea_level);
        let off = |i: usize| m.rock[i].props().legacy_class != lith[i];
        println!("V|{name}|one rock|towns' rock against the panel's: {} land cells differ, {} under a town; the drawn map's own label differs from it on {:.0} % of the land", land.iter().filter(|&&i| off(i)).count(), c.settlements.iter().filter(|s| off(s.placement.y * p.gw + s.placement.x)).count(), 100.0 * land.iter().filter(|&&i| drawn[i] != lith[i]).count() as f64 / land.len() as f64);
    }
}

#[test]
#[ignore]
fn v_c10() {
    let mode = env("V_MODE").unwrap_or_default();
    let gw: usize = env("V_GW").map_or(2048, |v| v.parse().unwrap());
    for w in &WORLDS {
        if env("V_WORLDS").is_some_and(|o| !o.split(',').any(|n| n == w.0)) {
            continue;
        }
        let (off, on) = (params_of(w, false, gw), params_of(w, true, gw));
        let (b, s) = make(&on);
        let mb = M::new(&on, &b);
        let s = s.expect("the cover was laid");
        if mode == "find" {
            let l = mb.land();
            println!("V|{}|arches at {gw}|{:.1} % of the land", w.0, 100.0 * l.iter().filter(|&&i| s.zone.as_ref().is_some_and(|z| z[i] == zone::BASEMENT_ARCHES)).count() as f64 / l.len() as f64);
            continue;
        }
        if mode.contains("arches") {
            arches(w.0, &mb, &s);
        }
        if mode == "beds" {
            pattern(w.0, &mb, &s);
            continue;
        }
        if mode == "rock" {
            println!("V|{}|rocks at {gw}|{}", w.0, mb.shares(&mb.land()));
            continue;
        }
        let ground_on = cartalith_terrain::geology::cover::GROUND.lock().unwrap().clone();
        let (a, _) = make(&off);
        let ground_off = cartalith_terrain::geology::cover::GROUND.lock().unwrap().clone();
        let ma = M::new(&off, &a);
        if mode.contains("all") {
            println!("V|{}|rocks off|{}", w.0, ma.shares(&ma.land()));
            pattern(w.0, &mb, &s);
            println!("V|{}|sea and land|sea level {:?} > {:?}; land cells {} > {}", w.0, a.sea_level, b.sea_level, ma.land().len(), mb.land().len());
            mountains(w.0, &ma, &mb, s.zone.as_deref().unwrap_or(&vec![0; on.gw * on.gh]));
        }
        if let (true, Some(z)) = (mode.contains("stuck"), s.zone.as_deref()) {
            belt_stuck(&format!("{} off", w.0), &ma, &ground_off, z);
            belt_stuck(&format!("{} on", w.0), &mb, &ground_on, z);
        }
        if mode.contains("stuck") {
            stuck(&format!("{} off", w.0), &ma);
            stuck(&format!("{} on", w.0), &mb);
        }
        if mode.contains("towns") {
            towns(w.0, [&ma, &mb]);
        }
    }
}

/// Point 3: the same ground on a region that is a window of its planet and on the planet itself (same seed, belts on).
#[test]
#[ignore]
fn v_window() {
    for (seed, km) in [(2718, 3200.0), (1618, 1600.0), (4669, 6400.0), (4796, 800.0)] {
        let get = |world: bool, lat: Option<(f64, f64)>| {
            let p = params_of(&("w", seed, if world { 40_075.0 } else { km }, true, world, lat), true, 2048);
            let (_, s) = make(&p);
            (p, s.unwrap())
        };
        // The region at the latitudes its place on the planet has; a new region keeps 55 to 5 degrees wherever it lies.
        let (p0, s0) = get(false, None);
        let lat = |y: usize| 90.0 - s0.frame.unwrap().km(0, y).1 / (cartalith_terrain::planet_window::PLANET_KM / 2.0) * 180.0;
        let ((pp, ps), (rp, rs)) = (get(true, None), get(false, Some((lat(0), lat(p0.gh - 1)))));
        let (pf, rf) = (ps.frame.unwrap(), rs.frame.unwrap());
        let (pc, rc) = (ps.cover.unwrap(), rs.cover.unwrap());
        let mut n = [0usize; 5];
        let (mut thick, mut old) = (vec![], vec![]);
        for i in (0..rp.gw * rp.gh).step_by(37) {
            let (x, y) = rf.km(i % rp.gw, i / rp.gw);
            // The planet cell whose centre is nearest, by the frame's own centres.
            let (c0, r0) = pf.km(0, 0);
            let (px, py) = (((x - c0) / pf.cell_km).round().rem_euclid(pp.gw as f64), ((y - r0) / pf.cell_km).round());
            if py < 0.0 || py >= pp.gh as f64 {
                continue;
            }
            let j = py as usize * pp.gw + px as usize;
            // Between trench and arc each map lays its own zones' sand: outside the belts only.
            if rs.zone.as_ref().is_some_and(|z| z[i] != 0) || ps.zone.as_ref().is_some_and(|z| z[j] != 0) {
                continue;
            }
            let (a, b) = (rc.beds[i], pc.beds[j]);
            for (k, same) in [true, a == b, a & 3 == b & 3, a >> 2 & 3 == b >> 2 & 3, a >> 4 == b >> 4].into_iter().enumerate() {
                n[k] += usize::from(same);
            }
            thick.push((f64::from(rc.thick_m[i]) - f64::from(pc.thick_m[j])).abs());
            old.push((f64::from(rc.old[i]) - f64::from(pc.old[j])).abs());
        }
        let f = |k: usize| 100.0 * n[k] as f64 / n[0] as f64;
        println!(
            "V|window {seed} {km} km|region at planet km {:.0},{:.0}, its rows {:?}|{} points: same beds {:.1} % (basement {:.1}, middle {:.1}, upper {:.1}); thickness differs p50 {:.0} p95 {:.0} m; age p50 {:.2} p95 {:.2}",
            rf.x0_km, rf.y0_km, (rp.climate.lat_n, rp.climate.lat_s), n[0], f(1), f(2), f(3), f(4), pct(&mut thick, 0.5), pct(&mut thick, 0.95), pct(&mut old, 0.5), pct(&mut old, 0.95)
        );
    }
}

/// Point 7: a project from before: made and settled with the three off, saved, opened by a program with them on.
#[test]
#[ignore]
fn v_old() {
    for (seed, km, b) in [(3606, 800.0, false), (4123, 1600.0, true)] {
        let p = params_of(&("o", seed, km, b, false, None), false, 512);
        let ws = generate_terrain(&p);
        let c = civ(&p, &ws, None);
        // The state as an older program wrote it: without the three keys.
        let mut st = params::save_state(&p);
        let own = st.get_mut(params::NATIVE_PARAMS_KEY).and_then(|v| v.as_object_mut()).unwrap();
        let gone: Vec<bool> = ["gen.geology_cover", "gen.rebound_lifts_beds", "civ.rock_column"].iter().map(|k| own.remove(*k).is_some()).collect();
        let mut live = params::defaults();
        params::apply_saved_state(&mut live, &st);
        let o = project_bridge::save_and_reopen_for_tests(&p, &ws, Some(&c));
        let (w2, c2) = (o.ws.unwrap(), o.civ.unwrap());
        let fig = |c: &CivData, ws: &WorldState| {
            let e = faction_economy(ws, c, p.gw, p.gh, ws.sea_level, (p.map_width_km, p.peak_m), p.world);
            let mut v: Vec<String> = format!("{e:?}").split([',', '{', '}', '[', ']', '(', ')']).map(|s| s.trim().to_string()).collect();
            v.sort();
            format!("{:?}{}", c.trade_balances, v.join(" "))
        };
        println!(
            "V|old {seed}|opened|rows there and taken out {gone:?}; land the same {}, rock column the same {}, on the older label {}, figures the same {}; the switches then: cover {} beds {} towns' rock {}",
            w2.field == ws.field, w2.geology.column().unwrap().rock_top == ws.geology.column().unwrap().rock_top, !c2.rock_column, fig(&c, &ws) == fig(&c2, &w2), live.geology_cover, live.rebound_lifts_beds, live.civ.rock_column
        );
        (live.gw, live.gh, live.world, live.map_width_km, live.tect.seed, live.use_gpu) = (p.gw, p.gh, p.world, p.map_width_km, p.tect.seed, false);
        let kept = KeptCiv { rock_column: c2.rock_column, seed_villages: false, settlements: c2.settlements.clone(), next_tid: c2.next_tid, village_tids: c2.village_tids.clone(), way_tids: regen_keep::road_ids(&c2) };
        let again = civ(&live, &w2, Some(kept));
        println!("V|old {seed}|Recompute|on the older label {}, trade the same {}", !again.rock_column, format!("{:?}", again.trade_balances) == format!("{:?}", c.trade_balances));
        cartalith_engine::resolve_peak(&mut live);
        let n = generate_terrain(&live);
        let c3 = civ(&live, &n, None);
        let mn = M::new(&live, &n);
        println!("V|old {seed}|regenerated|towns on the rock {}; {}", c3.rock_column, mn.shares(&mn.land()));
    }
}
