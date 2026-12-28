//! The recheck of e8619066b. In one binary: the tree as it stands ("new") and the volcano rule and the drying step as they were before the mend ("old", `G_OLD`), which `h.rs` proves equal to the tree before.
include!("rows2.rs");
use cartalith_terrain::{edifice_pits::G_SEEN, volcano_attr::{crater_t, summit_zone_t, zones}, volcano_piles::{g_probe, G_OLD, G_SHUF, G_STAT}, EdificeKind, PlacedEdifice};
fn nb8(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = ((i % gw) as i64, (i / gw) as i64); let mut v = vec![];
    for dy in -1..=1i64 { for dx in -1..=1i64 { let yy = y + dy; if (dx, dy) == (0, 0) || yy < 0 || yy >= gh as i64 { continue; }
        let xx = if wrap { (x + dx).rem_euclid(gw as i64) } else if x + dx < 0 || x + dx >= gw as i64 { continue } else { x + dx }; v.push(yy as usize * gw + xx as usize); } }
    v
}
fn far(e: &PlacedEdifice, x: f64, y: f64, gw: usize, wrap: bool) -> f64 { let d = x - e.cx; let d = if wrap { d - gw as f64 * (d / gw as f64).round() } else { d }; (d * d + (y - e.cy).powi(2)).sqrt() }
/// A volcano that stands in the ground: a stratocone, a shield, or a scoria cone where the grid can hold one.
fn stands(e: &PlacedEdifice, km: f64) -> bool { matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) || (e.kind == Some(EdificeKind::Cinder) && !cartalith_terrain::cinder_floor_culled(km)) }
/// Living, by the row's own years: under 50 (Ruling CX item 2's threshold, written here and not read from the code).
fn alive(e: &PlacedEdifice) -> bool { e.years.is_some_and(|y| y < 50.0) }
fn young(e: &PlacedEdifice) -> bool { e.years.is_some_and(|y| y < 10_000.0) }
/// The height at a place between cells.
fn at(h: &[f64], gw: usize, gh: usize, wrap: bool, x: f64, y: f64) -> f64 {
    let c = |x: i64, y: i64| h[y.clamp(0, gh as i64 - 1) as usize * gw + if wrap { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) } as usize];
    let (x0, y0) = (x.floor(), y.floor()); let (u, v) = (x - x0, y - y0); let (x0, y0) = (x0 as i64, y0 as i64);
    (c(x0, y0) * (1.0 - u) + c(x0 + 1, y0) * u) * (1.0 - v) + (c(x0, y0 + 1) * (1.0 - u) + c(x0 + 1, y0 + 1) * u) * v
}
fn metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> { let u = p.peak_m / (1.0 - ws.sea_level); ws.field.iter().map(|&v| (f64::from(v) - ws.sea_level) * u).collect() }
fn water(ws: &WorldState, p: &WorldParams) -> Vec<u8> { render::water_bodies_floored(&ws.field, &ws.rainfall, p.gw, p.gh, ws.sea_level, p.world, None).classification }

/// Points 1 and 2. The living crater three ways, none by `crater_t` or `winner_at`: (a) within the rim the table gives, at least the vent's own cell; (b) within the rim as the finished ground has it, walked out
/// from the vent on 32 bearings until the ground has fallen 5 m below its highest, at most 2.5 table rims or 2 cells; (c) the vent's own cell.
#[test]
#[ignore]
fn craters() {
    for (set, w) in rows() { let mut keep: Option<(Vec<f64>, f64, f64)> = None;
        for arm in ["old", "new"] { let p = world(&w, false); G_OLD.store(arm == "old", SeqCst); *G_SEEN.lock().unwrap() = None; *G_STAT.lock().unwrap() = [f64::MIN, 0.0, f64::MIN];
            let ws = generate_terrain(&p); G_OLD.store(false, SeqCst); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - ws.sea_level);
            let (h, wb) = (metres(&ws, &p), water(&ws, &p)); let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec()); let live: Vec<_> = vt.iter().filter(|e| stands(e, km) && alive(e)).collect();
            let over_line = live.iter().filter(|e| p.world && (e.cx - e.r < 0.0 || e.cx + e.r >= gw as f64)).count();
            let in_old = vt.iter().filter(|e| stands(e, km) && young(e) && vt.iter().any(|o| stands(o, km) && !young(o) && zones(o).is_some_and(|z| far(o, e.cx, e.cy, gw, p.world) < z.1 * o.r))).count();
            let (mut a, mut b, mut c, mut sea, mut rims) = (0, 0, 0, 0, vec![]);
            for e in &live { let rim = zones(e).unwrap().1 * e.r; let table = rim.max(0.7072); let most = (2.5 * rim).max(2.0);
                let walk: Vec<f64> = (0..32).map(|k| { let t = k as f64 * std::f64::consts::TAU / 32.0; let (mut top, mut r) = (f64::MIN, 0.0); let mut s = 0.0; while s <= most { let v = at(&h, gw, gh, p.world, e.cx + s * t.cos(), e.cy + s * t.sin()); if v > top { (top, r) = (v, s); } if v < top - 5.0 { break; } s += 0.125; } r }).collect();
                let k = most.ceil() as i64 + 1; let mut wet = [0; 2];
                for y in (e.cy as i64 - k).max(0)..=(e.cy as i64 + k).min(gh as i64 - 1) { for x in e.cx as i64 - k..=e.cx as i64 + k { let xx = if p.world { x.rem_euclid(gw as i64) } else if x < 0 || x >= gw as i64 { continue } else { x }; let i = y as usize * gw + xx as usize; if wb[i] != 2 { continue; }
                    let d = far(e, xx as f64, y as f64, gw, p.world); let t = (y as f64 - e.cy).atan2(x as f64 - e.cx).rem_euclid(std::f64::consts::TAU); let r = walk[(t / std::f64::consts::TAU * 32.0).round() as usize % 32];
                    wet[0] += usize::from(d <= table); wet[1] += usize::from(d < r); } }
                a += wet[0]; b += wet[1]; let vent = wb[(e.cy.round() as usize).min(gh - 1) * gw + (e.cx.round() as usize) % gw]; c += usize::from(vent == 2); sea += usize::from(vent == 1);
                if wet[1] > 0 || wet[0] > 0 { rims.push(format!("{:?} {:.0},{:.0} {:.0} years, rim {rim:.1} cells, wet {wet:?}", e.kind.unwrap(), e.cx, e.cy, e.years.unwrap())); } }
            // Round every young volcano that stands: from its crater to two cells past its summit zone. Steps over 300 m; and in the whole disc needles and pits of 200 m (a cell over or under all eight round it), and the steepest step.
            let (mut steps, mut needle, mut pit, mut steep) = (0, 0, 0, 0f64); let mut seen = vec![0u8; n];
            for e in vt.iter().filter(|e| stands(e, km)) { let k = e.r.ceil() as i64; let ring = (crater_t(e).unwrap() * e.r, summit_zone_t(e).unwrap() * e.r + 2.0);
                for y in (e.cy as i64 - k).max(0)..=(e.cy as i64 + k).min(gh as i64 - 1) { for x in e.cx as i64 - k..=e.cx as i64 + k { let xx = if p.world { x.rem_euclid(gw as i64) } else if x < 0 || x >= gw as i64 { continue } else { x }; let i = y as usize * gw + xx as usize; let d = far(e, xx as f64, y as f64, gw, p.world); if d > e.r { continue; }
                    let ns = nb8(i, gw, gh, p.world);
                    if seen[i] & 1 == 0 { seen[i] |= 1; needle += usize::from(ns.iter().all(|&j| h[i] > h[j] + 200.0)); pit += usize::from(h[i] > 0.0 && ns.iter().all(|&j| h[j] > h[i] + 200.0)); for &j in &ns { steep = steep.max(h[i] - h[j]); } }
                    if seen[i] & 2 == 0 && d >= ring.0 && d <= ring.1 { seen[i] |= 2; steps += ns.iter().filter(|&&j| h[i] - h[j] > 300.0).count(); } } } }
            let (mut raised, mut lift, mut walls, mut big) = (0, 0f64, 0, 0);
            if let Some((g, f)) = G_SEEN.lock().unwrap().take() { let m = |f: &[f32], i: usize| f64::from(f[i]) * u; for i in (0..n).filter(|&i| f[i] != g[i]) { raised += 1; let d = m(&f, i) - m(&g, i); lift = lift.max(d); big += usize::from(d > 100.0); for j in nb8(i, gw, gh, p.world) { walls += usize::from(m(&f, i) - m(&f, j) > 100.0 && m(&g, i) - m(&g, j) <= 100.0); } } }
            let land = h.iter().filter(|&&v| v >= 0.0).count(); let top = h.iter().cloned().fold(f64::MIN, f64::max); let stat = *G_STAT.lock().unwrap();
            println!("\nV|{set}|{}|{}|{} km|{arm}|print {:016x}|living {} date line {over_line} young in an old caldera {in_old}|wet table {a} ground {b} vent {c} (vent under the sea {sea})|steps {steps} needles {needle} pits {pit} steepest {steep:.0}|raised {raised} over100 {big} most {lift:.0} walls {walls}|over the limit {:.1} m|land {land} top {top:.0}|{}", w.0, w.3, w.1, print_of(&ws), live.len(), stat[0], rims.join("; "));
            if arm == "old" { keep = Some((h, land as f64, top)); } else { let (o, l0, _) = keep.take().unwrap(); let (mut new, mut lost, mut hole, mut cone) = (0, 0, 0, 0);
                for i in 0..n { if h[i] >= 0.0 && o[i] < 0.0 { new += 1; let (x, y) = ((i % gw) as f64, (i / gw) as f64); let under = |old: bool, s: f64| vt.iter().any(|e| stands(e, km) && young(e) != old && { let q = if old { zones(e).map_or(0.0, |z| z.1) } else { s }; far(e, x, y, gw, p.world) < q * e.r }); hole += usize::from(under(true, 0.0)); cone += usize::from(under(false, 1.0)); } if h[i] < 0.0 && o[i] >= 0.0 { lost += 1; } }
                println!("\nL|{set}|{}|land {l0:.0} by {:+.2} %|new land {new}: {hole} in an old caldera, {cone} on a young volcano|land lost {lost}|most ground up {:.0} m, down {:.0} m", w.0, 100.0 * (land as f64 - l0) / l0, (0..n).map(|i| h[i] - o[i]).fold(f64::MIN, f64::max), (0..n).map(|i| o[i] - h[i]).fold(f64::MIN, f64::max)); }
        } }
}

/// Point 3 and point 2's jump. Order: every call of the pile rule is made again with its volcanoes in 3 other orders; the most any cell differs. Jump: every volcano that shares its disc with another is
/// made 9 999 and 10 001 years old, all else as it is: the most the pile's height moves, and the steepest step in its disc at each age.
#[test]
#[ignore]
fn order() {
    for (set, w) in rows() { let p = world(&w, false); *G_STAT.lock().unwrap() = [f64::MIN, 0.0, f64::MIN]; G_SHUF.store(3, SeqCst); let ws = generate_terrain(&p); G_SHUF.store(0, SeqCst); let s = *G_STAT.lock().unwrap(); let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - ws.sea_level);
        let vt: Vec<_> = ws.volcanoes.as_ref().map_or(vec![], |v| v.iter().filter(|e| stands(e, km)).cloned().collect()); let mut line = String::new();
        for old in [true, false] { G_OLD.store(old, SeqCst); let mut worst = (0f64, String::new(), 0f64, 0f64); let mut asked = 0; let mut moves = vec![];
            for k in 0..vt.len() { if vt[k].kind == Some(EdificeKind::Shield) || !vt.iter().enumerate().any(|(j, o)| j != k && far(o, vt[k].cx, vt[k].cy, gw, p.world) < o.r) { continue; } asked += 1;
                let g = |years: f64| { let mut v = vt.clone(); v[k].years = Some(years); g_probe(&v, k, gw, gh, p.world && p.seam_fit, u) };
                let ((a, wide), (b, _)) = (g(9_999.0), g(10_001.0)); let d = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max); moves.push(d);
                let steep = |f: &[f64]| (0..f.len()).filter(|i| i % wide != 0).map(|i| (f[i] - f[i - 1]).abs()).chain((wide..f.len()).map(|i| (f[i] - f[i - wide]).abs())).fold(0.0, f64::max);
                if d > worst.0 { worst = (d, format!("{:?} {:.0},{:.0}", vt[k].kind.unwrap(), vt[k].cx, vt[k].cy), steep(&a), steep(&b)); } }
            moves.sort_by(f64::total_cmp); line += &format!("|{}: {asked} asked, the pile moves {:.0} m most ({}; steepest step there {:.0} at 9 999, {:.0} at 10 001 years), half move under {:.0} m", if old { "old rule" } else { "new rule" }, worst.0, worst.1, worst.2, worst.3, moves.get(moves.len() / 2).copied().unwrap_or(0.0)); }
        G_OLD.store(false, SeqCst); println!("\nO|{set}|{}|order moves a cell by {:.2e} m at most|over the limit {:.2} m{line}", w.0, s[1], s[0]); }
}

/// Point 2: does a young cone in an old caldera look like one? For each: the mean ground on rings round the young vent, before and after, from the vent to the caldera's rim and past it.
#[test]
#[ignore]
fn look() {
    for (_, w) in rows() { let mut g = vec![]; let p = world(&w, false); for old in [true, false] { G_OLD.store(old, SeqCst); let ws = generate_terrain(&p); g.push((metres(&ws, &p), water(&ws, &p), ws)); } G_OLD.store(false, SeqCst);
        let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let vt = g[1].2.volcanoes.as_ref().unwrap().to_vec();
        for e in vt.iter().filter(|e| stands(e, km) && young(e) && e.kind != Some(EdificeKind::Cinder)) { for o in vt.iter().filter(|o| stands(o, km) && !young(o)) { let rim = zones(o).unwrap().1 * o.r; let d = far(o, e.cx, e.cy, gw, p.world); if d >= rim { continue; }
            println!("\nP|{}|young {:?} {:.0} years at {:.0},{:.0} radius {:.1} crater rim {:.1}|old {:?} {:.0} years, {d:.1} cells away, radius {:.1}, caldera rim {rim:.1}", w.0, e.kind.unwrap(), e.years.unwrap(), e.cx, e.cy, e.r, zones(e).unwrap().1 * e.r, o.kind.unwrap(), o.years.unwrap(), o.r);
            for (k, (h, wb, _)) in g.iter().enumerate() { let ring = |r: f64| { let v: Vec<f64> = (0..48).map(|j| { let t = j as f64 * std::f64::consts::TAU / 48.0; at(h, gw, gh, p.world, e.cx + r * t.cos(), e.cy + r * t.sin()) }).collect(); v.iter().sum::<f64>() / 48.0 };
                let rs: Vec<f64> = [0.0, 0.5, 1.0, 1.5, 2.0].iter().map(|f| f * zones(e).unwrap().1 * e.r).chain([0.15, 0.25, 0.4, 0.6, 0.8, 1.0, 1.25, 1.6].iter().map(|f| f * rim.max(4.0))).collect();
                println!("\nP|{}|   {}: {}", w.0, ["before", "after "][k], rs.iter().map(|&r| format!("{r:.1}:{:.0}", ring(r))).collect::<Vec<_>>().join(" ")); let _ = wb; } } } }
}

/// Point 4: the acid colour on the lakes as the ground has them. Rim and quarter are the checker's own sum from the row (`zones(e).1 * r * 1.25`, at least the vent's cell).
#[test]
#[ignore]
fn acid() {
    let (mut inn, mut inn_acid, mut fade, mut fade_acid, mut out_acid, mut living) = (0, 0, 0, 0, 0, 0); let mut hard = 0f64;
    for (_, w) in rows() { let p = world(&w, false); let ws = generate_terrain(&p); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let wb = water(&ws, &p); let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        let mut a = render::TerrainAppearance::for_tier(render::QualityTier::Quality).with_look(render::LOOK_SATELLITE); a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a.npr.sea_floor = ws.sea_floor_settled;
        let idx = render::volcano_index_for(&vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, p.world.then_some(&ws.volcanic_field[..])); let base = render::lake_color_depth(&a, render::lake_depth_for(&a, None), 0.5, 0.5, 1.0);
        let tint = |x: f64, y: f64, px: f64| { let t = render::volcano_look::crater_lake(&idx, x, y, km, px, base, 1.0); ((t.0 - base.0).powi(2) + (t.1 - base.1).powi(2) + (t.2 - base.2).powi(2)).sqrt() };
        let hot: Vec<_> = vt.iter().filter(|e| e.years.is_some_and(|y| y < 500_000.0) && zones(e).is_some() && matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield | EdificeKind::Cinder))).collect();
        for i in (0..n).filter(|&i| wb[i] == 2) { let (x, y) = ((i % gw) as f64, (i / gw) as f64); let q = hot.iter().map(|e| far(e, x, y, gw, p.world) / (zones(e).unwrap().1 * e.r).max(0.7072 / 1.25)).fold(f64::MAX, f64::min); let t = tint(x, y, km);
            if q <= 1.0 { inn += 1; inn_acid += usize::from(t > 10.0); living += usize::from(hot.iter().any(|e| alive(e) && far(e, x, y, gw, p.world) <= zones(e).unwrap().1 * e.r)); } else if q <= 1.25 { fade += 1; fade_acid += usize::from(t > 0.0); } else { out_acid += usize::from(t > 0.0 && !vt.iter().any(|e| matches!(e.kind, Some(EdificeKind::Maar | EdificeKind::Dome | EdificeKind::Supervolcano)) && far(e, x, y, gw, p.world) < e.r)); } }
        // The edge: along a line out of each crater, in steps of a hundredth of the rim, the greatest change of the colour from step to step.
        for e in &hot { let rim = zones(e).unwrap().1 * e.r; if rim < 0.6 || rim > 60.0 { continue; } for b in 0..4 { let (s, c) = (b as f64 * 1.7).sin_cos(); let mut last = None; for k in 100..150 { let r = rim * k as f64 / 100.0; let (x, y) = (e.cx + r * c, e.cy + r * s); if x < 0.0 || y < 0.0 || x > gw as f64 - 1.0 || y > gh as f64 - 1.0 { break; } let t = tint(x, y, km); if let Some(l) = last { let d: f64 = t - l; if idx.winner_at(x, y).is_some_and(|z| (z.edifice.cx, z.edifice.cy) == (e.cx, e.cy)) { hard = hard.max(d.abs()); } } last = Some(t); } } } }
    println!("\nA|lake cells in a rim of a living or dormant volcano {inn}, acid {inn_acid} (in a living one {living})|between the rim and a quarter beyond {fade}, tinted {fade_acid}|farther out and acid {out_acid}|hardest step of the colour in a hundredth of the rim {hard:.1} of 441");
}

/// Where the mend takes most ground away: the three deepest falls that are 12 cells apart, the pile's own height there before and after, and the volcanoes whose disc holds the cell.
#[test]
#[ignore]
fn falls() {
    for (_, w) in rows() { let mut g = vec![]; let p = world(&w, false); for old in [true, false] { G_OLD.store(old, SeqCst); let ws = generate_terrain(&p); g.push((metres(&ws, &p), water(&ws, &p), ws)); } G_OLD.store(false, SeqCst);
        let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - g[1].2.sea_level); let vt: Vec<_> = g[1].2.volcanoes.as_ref().unwrap().iter().filter(|e| stands(e, km)).cloned().collect();
        let mut o: Vec<usize> = (0..gw * gh).collect(); o.sort_by(|&a, &b| (g[1].0[a] - g[0].0[a]).total_cmp(&(g[1].0[b] - g[0].0[b]))); let mut got: Vec<usize> = vec![];
        for i in o { if got.len() == 3 { break; } let (x, y) = ((i % gw) as f64, (i / gw) as f64); if got.iter().any(|&j| (x - (j % gw) as f64).hypot(y - (j / gw) as f64) < 12.0) { continue; } got.push(i);
            let on: Vec<usize> = (0..vt.len()).filter(|&k| far(&vt[k], x, y, gw, p.world) < vt[k].r).collect(); let near = nb8(i, gw, gh, p.world); let mean = |h: &[f64]| near.iter().map(|&j| h[j]).sum::<f64>() / near.len() as f64;
            let pile = |old: bool| { let Some(&k) = on.first() else { return 0.0 }; G_OLD.store(old, SeqCst); let (f, wide) = g_probe(&vt, k, gw, gh, false, u); G_OLD.store(false, SeqCst); let (x0, y0) = ((vt[k].cx - vt[k].r).max(0.0) as usize, (vt[k].cy - vt[k].r).max(0.0) as usize); f[(y as usize - y0) * wide + x as usize - x0] };
            println!("\nF|{}|{x:.0},{y:.0}: ground {:.0} -> {:.0} m (its eight neighbours {:.0} -> {:.0}), the pile's own height {:.0} -> {:.0}, discharge {:.0} -> {:.0}|{}", w.0, g[0].0[i], g[1].0[i], mean(&g[0].0), mean(&g[1].0), pile(true), pile(false), g[0].2.flow_discharge[i], g[1].2.flow_discharge[i],
                on.iter().map(|&k| { let e = &vt[k]; format!("{:?} {:.0} years at {:.2} of its radius (crater rim {:.2})", e.kind.unwrap(), e.years.unwrap(), far(e, x, y, gw, p.world) / e.r, zones(e).unwrap().1) }).collect::<Vec<_>>().join("; ")); } }
}

/// Point 2, as asked: one stratocone of 9 999 years with its summit crater, its neighbour of 10 001 years with its caldera, at seven distances. The rows are a world's own (the youngest and an old one), set side by side.
/// Printed: the steepest step from cell to cell in each disc, under the rule before and after; beside it the same pair with both young and both old, and each alone.
#[test]
#[ignore]
fn pair() {
    let w: Row = (81_000, 400.0, false, "volcanic", 1024, 0); let p = world(&w, false); let ws = generate_terrain(&p); let u = p.peak_m / (1.0 - ws.sea_level); let (gw, gh) = (p.gw, p.gh);
    let vt: Vec<_> = ws.volcanoes.as_ref().unwrap().iter().filter(|e| e.kind == Some(EdificeKind::Strato)).cloned().collect(); let y0 = vt.iter().filter(|e| young(e)).max_by(|a, b| a.r.total_cmp(&b.r)).unwrap().clone(); let o0 = vt.iter().filter(|e| !young(e) && zones(e).unwrap().1 > 0.2).max_by(|a, b| a.r.total_cmp(&b.r)).unwrap().clone();
    println!("\nJ|young row: radius {:.1} crater rim {:.3}; old row: radius {:.1} caldera rim {:.3}", y0.r, zones(&y0).unwrap().1, o0.r, zones(&o0).unwrap().1);
    let put = |e: &PlacedEdifice, x: f64, years: f64| { let mut e = e.clone(); (e.cx, e.cy, e.years) = (x, 320.0, Some(years)); e };
    let steep = |v: &[PlacedEdifice]| (0..v.len()).map(|k| { let (f, wide) = g_probe(v, k, gw, gh, false, u); (0..f.len()).filter(|i| i % wide != 0).map(|i| (f[i] - f[i - 1]).abs()).chain((wide..f.len()).map(|i| (f[i] - f[i - wide]).abs())).fold(0.0, f64::max) }).fold(0.0, f64::max);
    println!("\nJ|alone: young {:.0} m, old {:.0} m", steep(&[put(&y0, 400.0, 9_999.0)]), steep(&[put(&o0, 400.0, 10_001.0)]));
    for d in [0.0, 0.1, 0.2, 0.3, 0.5, 0.8, 1.2] { let x = 400.0 + d * o0.r; let row = |old: bool| { G_OLD.store(old, SeqCst); let s = (steep(&[put(&y0, x, 9_999.0), put(&o0, 400.0, 10_001.0)]), steep(&[put(&y0, x, 9_998.0), put(&y0, 400.0, 9_999.0)]), steep(&[put(&o0, x, 10_002.0), put(&o0, 400.0, 10_001.0)])); G_OLD.store(false, SeqCst); s }; let (a, b) = (row(true), row(false));
        // The mixed pair along the line through both, every eighth cell, metres.
        let line = |old: bool| { G_OLD.store(old, SeqCst); let v = [put(&o0, 400.0, 10_001.0), put(&y0, x, 9_999.0)]; let (f, wide) = g_probe(&v, 0, gw, gh, false, u); G_OLD.store(false, SeqCst); let mid = (320.0 - (320.0 - o0.r).max(0.0).floor()) as usize; (0..wide).step_by(8).map(|i| format!("{:.0}", f[mid * wide + i])).collect::<Vec<_>>().join(" ") };
        println!("\nJ|{d:.1} radii apart: steepest step of the mixed pair {:.0} before, {:.0} after; both young {:.0}, {:.0}; both old {:.0}, {:.0}\nJ|   before {}\nJ|   after  {}", a.0, b.0, a.1, b.1, a.2, b.2, line(true), line(false)); }
}

/// The young cones that still stand lower than the old rim: every volcano whose disc holds the vent, with its thickness there alone, and the pile before and after.
#[test]
#[ignore]
fn low() {
    let want = std::env::var("V_AT").unwrap(); for (_, w) in rows() { let p = world(&w, false); let ws = generate_terrain(&p); let (gw, gh, km) = (p.gw, p.gh, p.map_width_km / p.gw as f64); let u = p.peak_m / (1.0 - ws.sea_level); let vt: Vec<_> = ws.volcanoes.as_ref().unwrap().iter().filter(|e| stands(e, km)).cloned().collect();
        for e in &vt { if !want.split(';').any(|s| s == format!("{:.0},{:.0}", e.cx, e.cy)) { continue; } let on: Vec<_> = vt.iter().filter(|o| far(o, e.cx, e.cy, gw, p.world) < o.r).cloned().collect(); let k = on.iter().position(|o| o.cx == e.cx && o.cy == e.cy).unwrap();
            // The pile on rings round the vent, as the mean of 48 points.
            let ring = |v: &[PlacedEdifice], k: usize, old: bool| { G_OLD.store(old, SeqCst); let (f, wide) = g_probe(v, k, gw, gh, false, u); G_OLD.store(false, SeqCst); let (x0, y0) = ((e.cx - e.r).max(0.0).floor(), (e.cy - e.r).max(0.0).floor()); let high = f.len() / wide; [0.0, 2.0, 4.0, 6.0, 9.0, 12.0, 16.0, 22.0].iter().map(|&r| format!("{:.0}", (0..48).map(|j| { let t = j as f64 * std::f64::consts::TAU / 48.0; let (x, y) = ((e.cx + r * t.cos() - x0).round().clamp(0.0, wide as f64 - 1.0) as usize, (e.cy + r * t.sin() - y0).round().clamp(0.0, high as f64 - 1.0) as usize); f[y * wide + x] }).sum::<f64>() / 48.0)).collect::<Vec<_>>().join(" ") };
            println!("\nW|{}|{:.0},{:.0}: {:.0} years; the pile at 0 2 4 6 9 12 16 22 cells: before {} | after {} | it alone {}", w.0, e.cx, e.cy, e.years.unwrap(), ring(&on, k, true), ring(&on, k, false), ring(&[e.clone()], 0, false));
            for o in &on { println!("\nW|{}|    {:?} {:.0} years, h {:.0} m, {:.1} of {:.1} cells away, rim {:.1}", w.0, o.kind.unwrap(), o.years.unwrap(), o.h * u, far(o, e.cx, e.cy, gw, p.world), o.r, zones(o).unwrap().1 * o.r); } } }
}
