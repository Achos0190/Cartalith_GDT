//! C-4's measure: how far relief outside the drawn belts follows the rock. Prints `T|world|arm|name|value`. Not part of the build: `wire.py` puts it into
//! the library's tests beside C-10's reader, whose worlds and helpers it uses. C4_ARMS=off,on; C10_WORLDS, C10_GW as there.
use super::c10::*;
use super::*;
use cartalith_engine::generate_terrain;
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::cover::KEPT;
use cartalith_terrain::geology::Rock;

/// 0 crystalline (granite, gneiss, schist), 1 sandstone, 2 shale, 3 limestone (counted apart: hard in dry land, soluble in wet), 4 anything else.
fn class(r: u8) -> usize {
    match Rock::from_u8(r).unwrap() { Rock::Granite | Rock::Gneiss | Rock::Schist => 0, Rock::Sandstone => 1, Rock::Shale => 2, Rock::Limestone => 3, _ => 4 }
}

#[test]
#[ignore]
fn c4() {
    let only = env("C10_WORLDS");
    let arms = env("C4_ARMS").unwrap_or("off".into());
    for w in &WORLDS {
        if only.as_deref().is_some_and(|o| !o.split(',').any(|n| n == w.0)) { continue; }
        let mut before: Option<(Vec<f64>, Vec<u8>)> = None;
        for arm in arms.split(',') {
            let mut p = params_of(w, true);
            (p.rebound_lifts_beds, p.seam_fit) = (true, true);
            p.relief_reads_rock = arm != "off";
            let t0 = std::time::Instant::now();
            let ws = generate_terrain(&p);
            let secs = t0.elapsed().as_secs_f64();
            let kept = KEPT.lock().unwrap().take().expect("a cover");
            let (gw, gh, sea, wrap) = (p.gw, p.gh, ws.sea_level, p.world);
            let say = |k: &str, v: String| println!("T|{}|{arm}|{k}|{v}", w.0);
            let mpu = p.peak_m / (1.0 - sea);
            let ht: Vec<f64> = ws.field.iter().map(|&v| (f64::from(v) - sea) * mpu).collect();
            let col = ws.geology.column().unwrap();
            let r = cartalith_terrain::geology::m_to_norm(cartalith_terrain::geology::R_EXPOSE_M, sea, p.peak_m) as f32;
            let rock: Vec<u8> = (0..gw * gh).map(|i| col.exposed(i, ws.field[i], r).unwrap() as u8).collect();
            let zn = |i: usize| kept.zone.as_ref().map_or(zone::NONE, |z| z[i]);
            let cell_m = p.map_width_km * 1000.0 / gw as f64;
            let at = |x: i64, y: i64| -> Option<usize> {
                let x = if wrap { x.rem_euclid(gw as i64) } else { x };
                (x >= 0 && y >= 0 && x < gw as i64 && y < gh as i64).then(|| y as usize * gw + x as usize)
            };
            // The interior: land outside the zones on continental crust, no volcano, a window of 9 x 9 all land.
            let win = |i: usize| (-4i64..=4).flat_map(move |dy| (-4i64..=4).map(move |dx| (dx, dy))).map(move |(dx, dy)| ((i % gw) as i64 + dx, (i / gw) as i64 + dy));
            let inner: Vec<usize> = (0..gw * gh).filter(|&i| ht[i] >= 0.0 && zn(i) == zone::NONE && ws.crust_field[i] >= 0.0 && ws.volcanic_field[i] <= 0.0 && class(rock[i]) < 4 && win(i).all(|(x, y)| at(x, y).is_some_and(|j| ht[j] >= 0.0))).collect();
            let land = ht.iter().filter(|&&h| h >= 0.0).count();
            say("who", format!("land {land}, inner {} ({:.0} %), zones drawn {}, secs {secs:.1}", inner.len(), 100.0 * inner.len() as f64 / land as f64, kept.zone.is_some()));
            let relief = |i: usize| { let v = win(i).filter_map(|(x, y)| at(x, y)).map(|j| ht[j]).fold((f64::MAX, f64::MIN), |a, h| (a.0.min(h), a.1.max(h))); v.1 - v.0 };
            let grad = |i: usize| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); let g = |a: Option<usize>, b: Option<usize>| (ht[a.unwrap()] - ht[b.unwrap()]) / (2.0 * cell_m); (g(at(x + 1, y), at(x - 1, y)), g(at(x, y + 1), at(x, y - 1))) };
            // Crystalline ground over 200 km from any other rock: the middle of a shield, which is flat on the Earth too and is read apart.
            let far = (200_000.0 / cell_m).ceil() as i64;
            let mut near: Vec<i64> = (0..gw * gh).map(|i| if ht[i] < 0.0 || class(rock[i]) != 0 { 0 } else { i64::MAX }).collect();
            let mut front: Vec<usize> = (0..gw * gh).filter(|&i| near[i] == 0).collect();
            for d in 1..=far { let mut next = vec![]; for &i in &front { for j in nb(i, gw, gh, wrap, true) { if near[j] == i64::MAX { near[j] = d; next.push(j); } } } front = next; }
            let mut cells: Vec<(f64, usize, f64, f64)> = inner.iter().filter(|&&i| near[i] != i64::MAX).map(|&i| { let (a, b) = grad(i); (f64::from(ws.age_field[i]), class(rock[i]), relief(i), a.hypot(b)) }).collect();
            cells.sort_by(|a, b| a.0.total_cmp(&b.0));
            let med = |c: &[(f64, usize, f64, f64)], k: &dyn Fn(usize) -> bool, slope: bool| { let mut v: Vec<f64> = c.iter().filter(|q| k(q.1)).map(|q| if slope { q.3 } else { q.2 }).collect(); if v.len() < 100 { f64::NAN } else { pct(&mut v, 0.5) } };
            for (n, slope) in [("slope", true), ("relief", false)] {
                say(&format!("{n}_all"), format!("hard {:.5} sand {:.5} shale {:.5} lime {:.5}", med(&cells, &|k| k == 0, slope), med(&cells, &|k| k == 1, slope), med(&cells, &|k| k == 2, slope), med(&cells, &|k| k == 3, slope)));
                // At matched distance from a plate margin (ten equal bands of the crust's age): hard over siliciclastic, hard over shale.
                let mut q = [vec![], vec![]];
                for b in cells.chunks((cells.len() / 10).max(1)) {
                    let h = med(b, &|k| k == 0, slope);
                    for (o, k) in q.iter_mut().zip([1, 2]) { let s = med(b, &|c| c == 2 || c == k, slope); if (h / s).is_finite() { o.push(h / s); } }
                }
                say(&format!("{n}_ratio"), format!("hard/siliciclastic {:.3} in {} bands, hard/shale {:.3} in {}", pct(&mut q[0], 0.5), q[0].len(), pct(&mut q[1], 0.5), q[1].len()));
            }
            // How much of the relief the rock explains: of its variance in the logarithm inside the bands, the share between the rocks.
            let (mut between, mut total) = (0.0, 0.0);
            for b in cells.chunks((cells.len() / 10).max(1)) {
                let l = |q: &(f64, usize, f64, f64)| cartalith_jsmath::js_log(q.2.max(0.1));
                let m = b.iter().map(l).sum::<f64>() / b.len() as f64;
                total += b.iter().map(|q| (l(q) - m).powi(2)).sum::<f64>();
                for k in 0..4 { let c: Vec<f64> = b.iter().filter(|q| q.1 == k).map(l).collect(); if !c.is_empty() { let mk = c.iter().sum::<f64>() / c.len() as f64; between += c.len() as f64 * (mk - m).powi(2); } }
            }
            say("explained", format!("{:.2} %", 100.0 * between / total.max(1e-9)));
            // The same with its sign: the correlation, inside the bands, of the logarithms of relief and of the rock's hardness (1 over its erodibility).
            let hard = [-cartalith_jsmath::js_log(0.4), -cartalith_jsmath::js_log(0.8), -cartalith_jsmath::js_log(2.5), -cartalith_jsmath::js_log(0.6)];
            let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
            for b in cells.chunks((cells.len() / 10).max(1)) {
                let l = |q: &(f64, usize, f64, f64)| cartalith_jsmath::js_log(q.2.max(0.1));
                let (mx, my) = (b.iter().map(|q| hard[q.1]).sum::<f64>() / b.len() as f64, b.iter().map(l).sum::<f64>() / b.len() as f64);
                for q in b { let (x, y) = (hard[q.1] - mx, l(q) - my); xy += x * y; xx += x * x; yy += y * y; }
            }
            say("follows", format!("{:.3}", xy / (xx * yy).sqrt().max(1e-12)));
            // The inside of old shields: beyond that and far from a margin (C-10's `old` over a half: 750 km). It must not get steeper.
            let shield: Vec<usize> = inner.iter().copied().filter(|&i| near[i] == i64::MAX && kept.cover.old[i] >= 0.5).collect();
            let of = |c: &[usize], q: f64, slope: bool| if c.len() < 100 { f64::NAN } else { pct(&mut c.iter().map(|&i| if slope { let (a, b) = grad(i); a.hypot(b) } else { relief(i) }).collect::<Vec<_>>(), q) };
            say("shield", format!("{} slope {:.5} relief {:.1} height {:.0}", shield.len(), of(&shield, 0.5, true), of(&shield, 0.5, false), if shield.is_empty() { f64::NAN } else { pct(&mut shield.iter().map(|&i| ht[i]).collect::<Vec<_>>(), 0.5) }));
            // Soft plains: sandstone and shale under 500 m; their slope from cell to cell and the relief in 9 x 9 cells, middle and 90th percentile.
            let plain: Vec<usize> = inner.iter().copied().filter(|&i| [1, 2].contains(&class(rock[i])) && ht[i] < 500.0).collect();
            say("plains", format!("{} slope {:.5} {:.5} relief {:.1} {:.1}", plain.len(), of(&plain, 0.5, true), of(&plain, 0.9, true), of(&plain, 0.5, false), of(&plain, 0.9, false)));
            // Contacts of crystalline rock and shale: how often the hard side is the higher, and by how much, two cells off the contact on either side.
            // Read on the ground as the first arm shows it, so that both arms look at the same pairs.
            let first = before.as_ref().map_or(&rock, |b| &b.1);
            let mut step: Vec<f64> = vec![];
            for &i in inner.iter().filter(|&&i| class(first[i]) == 0) {
                let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
                    if class(first[at(x + dx, y + dy).unwrap()]) == 2 { let (a, b) = (at(x - 2 * dx, y - 2 * dy).unwrap(), at(x + 3 * dx, y + 3 * dy).unwrap()); if zn(at(x + dx, y + dy).unwrap()) == zone::NONE && zn(b) == zone::NONE && class(first[a]) == 0 && class(first[b]) == 2 { step.push(ht[a] - ht[b]); } }
                }
            }
            let up = step.iter().filter(|v| **v > 0.0).count();
            say("contacts", format!("{} pairs, hard higher {:.0} %, by p25 {:.0} p50 {:.0} p75 {:.0} m", step.len(), 100.0 * up as f64 / step.len().max(1) as f64, pct(&mut step, 0.25), pct(&mut step, 0.5), pct(&mut step, 0.75)));
            // Grid marks: lone peaks and pits; the roughness along x over that along y; slopes that face one of the eight grid directions (4 of 45 degrees: 18 %).
            let lone = inner.iter().filter(|&&i| { let n: Vec<f64> = nb(i, gw, gh, wrap, true).map(|j| ht[j]).collect(); n.iter().all(|&v| v < ht[i]) || n.iter().all(|&v| v > ht[i]) }).count();
            let (mut rx, mut ry, mut faced) = (0.0, 0.0, 0usize);
            for &i in &inner {
                let h = |d: i64, e: i64| ht[at((i % gw) as i64 + d, (i / gw) as i64 + e).unwrap()];
                rx += (h(1, 0) + h(-1, 0) - 2.0 * h(0, 0)).abs(); ry += (h(0, 1) + h(0, -1) - 2.0 * h(0, 0)).abs();
                let (a, b) = grad(i); let t = cartalith_jsmath::js_atan2(b, a).to_degrees().rem_euclid(45.0); faced += usize::from(t < 4.0 || t > 41.0);
            }
            let n = inner.len().max(1) as f64;
            say("grid", format!("lone cells {:.2} %, x over y {:.3}, facing the grid {:.1} %, roughness {:.2} m", 100.0 * lone as f64 / n, rx / ry, 100.0 * faced as f64 / n, (rx + ry) / 2.0 / n));
            if wrap {
                let pair = |x: usize| { let v: Vec<f64> = (0..gh).map(|y| (ht[y * gw + x], ht[y * gw + (x + 1) % gw])).filter(|q| q.0 >= 0.0 && q.1 >= 0.0).map(|q| (q.0 - q.1).abs()).collect(); (v.len(), v.iter().sum::<f64>() / v.len().max(1) as f64) };
                let mut o: Vec<f64> = (0..gw - 1).map(pair).filter(|v| v.0 >= 20).map(|v| v.1).collect();
                say("seam", format!("step {:.1} m, columns p50 {:.1} p99 {:.1}", pair(gw - 1).1, pct(&mut o, 0.5), pct(&mut o, 0.99)));
            }
            let mut hs: Vec<f64> = ht.iter().copied().filter(|&h| h >= 0.0).collect();
            say("curve", format!("sea {:.3} m of the field; p10 {:.1} p25 {:.1} p50 {:.1} p75 {:.1} p90 {:.1} p99 {:.1}", sea * p.peak_m / (1.0 - sea), pct(&mut hs, 0.1), pct(&mut hs, 0.25), pct(&mut hs, 0.5), pct(&mut hs, 0.75), pct(&mut hs, 0.9), pct(&mut hs, 0.99)));
            let wb = render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, sea, p.world, None, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature)).classification;
            let lakes = comps(&wb.iter().map(|&c| c == 2).collect::<Vec<_>>(), gw, gh, wrap);
            let fill = filled(&ws, gw, gh, wrap);
            let hollow = comps(&(0..gw * gh).map(|i| (f64::from(fill[i]) - f64::from(ws.field[i])) * mpu > 20.0).collect::<Vec<_>>(), gw, gh, wrap);
            let ch = ws.channels.as_ref().unwrap();
            let edge = |i: usize| i / gw == 0 || i / gw == gh - 1 || (!wrap && (i % gw == 0 || i % gw == gw - 1));
            let (mut river, mut wet, mut dry) = (0, 0, 0);
            for i in (0..gw * gh).filter(|&i| ch.chan[i] != 0) {
                let q = ch.recv[i];
                river += 1; wet += usize::from(ht[i] < 0.0);
                dry += usize::from(!edge(i) && ht[i] >= 0.0 && wb[i] == 0 && (q < 0 || ch.chan[q as usize] == 0 && ht[q as usize] >= 0.0 && wb[q as usize] == 0));
            }
            let lake_in = lakes.iter().filter(|c| zn(c[0]) == zone::NONE).count();
            say("water", format!("land {land} sea {:016x} lakes {} cells {} small {} outside belts {lake_in} hollows {} river {river} insea {wet} dry {dry}", sea.to_bits(), lakes.len(), lakes.iter().map(Vec::len).sum::<usize>(), lakes.iter().filter(|c| c.len() <= 3).count(), hollow.len()));
            for (q, n) in ["none", "foreland", "fold", "arches", "core", "plateau", "retro", "forearc", "trench", "internal"].iter().enumerate() {
                let c: Vec<usize> = (0..gw * gh).filter(|&i| usize::from(zn(i)) == q && ht[i] >= 0.0).collect();
                if c.len() < 200 { continue; }
                let mut v: Vec<f64> = c.iter().map(|&i| ht[i]).collect();
                let moved = before.as_ref().map_or(0.0, |b| 100.0 * c.iter().filter(|&&i| (b.0[i] - ht[i]).abs() > 10.0).count() as f64 / c.len() as f64);
                say(&format!("zone_{n}"), format!("{} p50 {:.0} p90 {:.0} moved10 {moved:.1} %", c.len(), pct(&mut v, 0.5), pct(&mut v, 0.9)));
            }
            if before.is_none() { before = Some((ht.clone(), rock.clone())); }
        }
    }
}

/// Which worlds the step reaches: 50 seeds at each of six widths, 256 cells across, as the app makes them. Prints per width how many draw a causal belt, the share of
/// the land outside it there, and the 150 km maps with the most of it.
#[test]
#[ignore]
fn c4_scan() {
    for (km, planet) in [(150.0, false), (400.0, false), (800.0, false), (1600.0, false), (3200.0, false), (40_075.0, true)] {
        let mut got: Vec<(f64, i32)> = vec![];
        for seed in 1..=50 {
            let w: W = ("", seed, km, true, planet, None);
            let mut p = with_call_args(params_of(&w, true), seed, km, 256, reference_grid_h(256, planet));
            p.relief_reads_rock = true;
            cartalith_engine::resolve_peak(&mut p);
            *KEPT.lock().unwrap() = None;
            let ws = generate_terrain(&p);
            let Some(k) = KEPT.lock().unwrap().take() else { continue };
            let Some(z) = k.zone else { continue };
            let land: Vec<usize> = (0..z.len()).filter(|&i| f64::from(ws.field[i]) >= ws.sea_level).collect();
            got.push((100.0 * land.iter().filter(|&&i| z[i] == zone::NONE).count() as f64 / land.len().max(1) as f64, seed));
        }
        got.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("T|scan|on|{km}|a belt drawn on {} of 50; country a middle share of {:.0} % of the land there, {} maps with none; most: {:?}", got.len(), got.get(got.len() / 2).map_or(0.0, |g| g.0), got.iter().filter(|g| g.0 < 1.0).count(), &got[..got.len().min(4)]);
    }
}
