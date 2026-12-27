//! The checker's third round (branch r1.5-volcano-groups): the joining rule, what the rivers of the long past do at the sea bed, the new land at the shore and the climbing rivers. `wire.py` puts it in beside v14.rs.
use super::*;
use super::v14::{civ_of, dist, k_of, metres, nb, q, rows, stamped, world, Row};
use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::{volcano_piles::{v_pile, Room}, EdificeKind, EdificeModel, PlacedEdifice, V_BED, V_SEEN, V_SUM};
use std::sync::atomic::Ordering::SeqCst;

struct Made { p: WorldParams, ws: WorldState, h: Vec<f64>, seen: Vec<(&'static str, Vec<f32>)> }
impl Made { fn at(&self, k: &str) -> &[f32] { &self.seen.iter().rev().find(|s| s.0 == k).unwrap_or_else(|| panic!("{k}")).1 }
    fn m(&self, k: &str) -> Vec<f64> { let u = k_of(&self.p, &self.ws); self.at(k).iter().map(|&v| (f64::from(v) - self.ws.sea_level) * u).collect() } }
fn make_p(p: WorldParams, sum: bool, bed: usize) -> Made { V_SEEN.lock().unwrap().clear(); V_SUM.store(sum, SeqCst); V_BED.store(bed, SeqCst); let ws = generate_terrain(&p); let h = metres(&ws, &p); V_SUM.store(false, SeqCst); V_BED.store(0, SeqCst); let seen = V_SEEN.lock().unwrap().clone(); Made { p, ws, h, seen } }
fn make(w: &Row, arm: &str, sum: bool, bed: usize) -> Made { make_p(world(w, arm), sum, bed) }

/// The joining rule at S8 on real worlds, against the same world with the heights added up; the split of every summit that stands over the bar.
#[test]
#[ignore]
fn groups() {
    for w in rows() {
        let (j, a) = (make(w, "hf", false, 0), make(w, "hf", true, 0)); let (p, ws) = (&j.p, &j.ws); let (gw, gh, n, km, u) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64, k_of(p, ws));
        assert!(j.at("s8 in") == a.at("s8 in"), "one ground before the volcanoes");
        let cs: Vec<PlacedEdifice> = ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| stamped(e, km)).cloned().collect();
        let room = Room::of(EdificeModel::Morphometric { m_per_unit: u, cinder_grid_law: true, gully_by_kind: false, cinder_floor_cull: false, age_weathering: true, height_limit: true }).unwrap();
        let (rise, info) = v_pile(gw, gh, p.world, room, &cs);
        let r = |m: &Made| -> Vec<f64> { m.at("s8 out").iter().zip(m.at("s8 in")).map(|(o, i)| (f64::from(*o) - f64::from(*i)) * u).collect() };
        let (rj, ra) = (r(&j), r(&a));
        let alone = (0..n).filter(|&i| info[i][0] <= 1.0); let moved = alone.clone().filter(|&i| j.at("s8 out")[i].to_bits() != a.at("s8 out")[i].to_bits()).count();
        let lone = cs.iter().filter(|e| (0..n).all(|i| info[i][0] == 1.0 || dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) > e.r)).count();
        let over: Vec<usize> = (0..n).filter(|&i| info[i][0] > 1.0).collect();
        let more = over.iter().filter(|&&i| rj[i] > ra[i] + 1.0).count(); let neg = (0..n).filter(|&i| rj[i] < -1.0).count(); let low = over.iter().filter(|&&i| rise[i] < info[i][2] - info[i][3] - 1e-9).count();
        // No crater there: is the joined land lower than the higher of the two alone?
        let sunk = over.iter().filter(|&&i| info[i][3] == 0.0 && rise[i] < info[i][2] - 1e-9).count();
        let step = |f: &[f64], i: usize| nb(i, gw, gh, p.world).iter().map(|&k| (f[k] - f[i]).abs()).fold(0.0, f64::max);
        let worse: Vec<f64> = over.iter().map(|&i| step(&rj, i) - step(&ra, i)).filter(|d| *d > 1.0).collect(); let top = |f: &[f64]| over.iter().map(|&i| step(f, i)).fold(0.0, f64::max);
        let pit = |f: &[f64]| over.iter().filter(|&&i| info[i][3] == 0.0 && nb(i, gw, gh, p.world).iter().all(|&k| f[k] > f[i] + 1.0)).count();
        let mut x = cs.clone(); x.reverse(); let back = v_pile(gw, gh, p.world, room, &x).0; let mut s = 7u64; for i in (1..x.len()).rev() { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); x.swap(i, (s >> 33) as usize % (i + 1)); } let mixed = v_pile(gw, gh, p.world, room, &x).0;
        let far = |b: &[f64]| rise.iter().zip(b).map(|(a, b)| (a - b).abs() * u).fold(0.0, f64::max);
        // Craters: the centre against the lowest and the middle of its own rim, on the joined pile and with the heights added.
        let open = |f: &[f64]| { let (mut n, mut shut) = (0, 0); for e in cs.iter() { let Some((_, rim)) = e.crater else { continue }; if rim * e.r < 1.5 { continue; } n += 1; let mut v = vec![]; for k in 0..48 { let t = f64::from(k) / 48.0 * std::f64::consts::TAU; let (x, y) = ((e.cx + rim * e.r * t.cos()).round() as i64, (e.cy + rim * e.r * t.sin()).round() as i64); if y < 0 || y >= gh as i64 { continue; } let x = if p.world { x.rem_euclid(gw as i64) } else if x < 0 || x >= gw as i64 { continue } else { x }; v.push(f[y as usize * gw + x as usize]); }
            let c = f[(e.cy.round() as usize).min(gh - 1) * gw + (e.cx.round() as usize).min(gw - 1)]; shut += usize::from(c >= q(v, 0.5)); } format!("{shut} of {n}") };
        println!("\nJ|{}|{}|cones {} ({} stand alone)|cells under one cone at most: {} of {} differ|under several {}|higher than the sum {more}|lower than the ground {neg}|lower than the highest alone less all hollows {low}|lower than the highest alone, no crater {sunk}|steepest step {:.0} m, summed {:.0}; cells steeper than summed {} by at most {:.0} m|pits off craters {} summed {}|order reversed {:.1e} m, shuffled {:.1e} m|craters shut {} summed {}",
            w.0, w.3, cs.len(), lone, moved, alone.count(), over.len(), top(&rj), top(&ra), worse.len(), worse.iter().copied().fold(0.0, f64::max), pit(&rj), pit(&ra), far(&back), far(&mixed), open(&rj), open(&ra));
        // How much: under the ground in both, under the highest alone, and the steeper cells by whether a crater is on the cell or beside it.
        let under = |f: &[f64], only: bool| { let v: Vec<f64> = (0..n).filter(|&i| (!only || info[i][0] > 1.0) && f[i] < -1.0).map(|i| -f[i]).collect(); format!("{} p95 {:.0} max {:.0} m", v.len(), q(v.clone(), 0.95), q(v, 1.0)) };
        let lo: Vec<f64> = over.iter().filter(|&&i| info[i][3] == 0.0 && rise[i] < info[i][2] - 1e-9).map(|&i| (info[i][2] - rise[i]) * u).collect(); let lo_sum: Vec<f64> = over.iter().filter(|&&i| info[i][3] == 0.0 && info[i][1] < info[i][2] - 1e-9).map(|&i| (info[i][2] - info[i][1]) * u).collect();
        let by_crater = |i: usize| info[i][3] > 0.0 || nb(i, gw, gh, p.world).iter().any(|&k| info[k][3] > 0.0);
        let st: Vec<(f64, f64, f64, usize)> = over.iter().filter(|&&i| !by_crater(i)).map(|&i| (step(&rj, i) - step(&ra, i), step(&rj, i), step(&ra, i), i)).filter(|d| d.0 > 1.0).collect(); let worst = st.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0));
        let hi: Vec<f64> = over.iter().filter(|&&i| rj[i] > ra[i] + 1.0).map(|&i| rj[i] - ra[i]).collect(); let grew = |v: f64| (over.iter().filter(|&&i| step(&rj, i) > v).count(), over.iter().filter(|&&i| step(&ra, i) > v).count());
        println!("\nJ2|{}|{:.2} km a cell|under the ground {} summed {}; where several stand {} summed {}|under the highest alone, no crater: {} p95 {:.1} max {:.0} m; summed {} p95 {:.1} max {:.0} m|over the sum p95 {:.0} max {:.0} m|steeper than summed off craters {} p95 {:.0} m, worst {:?}|steps over 300 m {:?} over 600 m {:?} (joined, summed)", w.0, km, under(&rj, false), under(&ra, false), under(&rj, true), under(&ra, true), lo.len(), q(lo.clone(), 0.95), q(lo.clone(), 1.0), lo_sum.len(), q(lo_sum.clone(), 0.95), q(lo_sum.clone(), 1.0), q(hi.clone(), 0.95), q(hi, 1.0), st.len(), q(st.iter().map(|s| s.0).collect(), 0.95), worst, grew(300.0), grew(600.0));
        let (old, new) = (j.m("s8 in"), j.m("s8 out"));
        for e in &cs { let lim = match e.kind.unwrap() { EdificeKind::Cinder => continue, EdificeKind::Strato => 4900.0, _ => 10200.0 }; let (mut at, mut ring) = (0, vec![]);
            for i in 0..n { let d = dist(e, (i % gw) as f64, (i / gw) as f64, gw, p.world) / e.r; if d <= 0.4 && (at == 0 || j.h[i] > j.h[at]) { at = i; } if d > 1.0 && d <= 1.3 { ring.push(i); } }
            let mid = |f: &[f64]| q(ring.iter().map(|&i| f[i]).collect(), 0.5); let stands = j.h[at] - mid(&j.h); if stands <= lim * 1.005 { continue; }
            let (added, high) = (new[at] - old[at], old[at] - mid(&old)); println!("\nB|{}|{}|{:?}|stands {stands:.0}|added at the summit {added:.0}|old ground there over its old ring {high:.0}|summit since {:.0}|ring's middle: before {:.0}, with the cones {:.0}, finished {:.0}|without the old height {:.0}", w.0, w.3, e.kind.unwrap(), j.h[at] - new[at], mid(&old), mid(&new), mid(&j.h), stands - high); }
    }
}

fn from_sea(h: &[f64], gw: usize, gh: usize, wrap: bool) -> Vec<u32> { let mut d = vec![u32::MAX; h.len()]; let mut r: Vec<usize> = (0..h.len()).filter(|&i| h[i] <= 0.0).collect(); for &i in &r { d[i] = 0; } let mut k = 0; while !r.is_empty() { k += 1; let mut x = vec![]; for i in r { for j in nb(i, gw, gh, wrap) { if d[j] == u32::MAX { d[j] = k; x.push(j); } } } r = x; } d }

/// Is it the rivers wearing down to the sea bed that moves the land by the coast? The ground as made today; with the floor settled; with today's floor but the rivers of the long past seeing the settled bed; and seeing no bed below the sea.
#[test]
#[ignore]
fn bed() {
    for w in rows() {
        let a = make(w, "-", false, 0); let (gw, gh, n, km) = (a.p.gw, a.p.gh, a.p.gw * a.p.gh, a.p.map_width_km / a.p.gw as f64); let d = from_sea(&a.h, gw, gh, a.p.world);
        let cs: Vec<_> = a.ws.volcanoes.iter().flat_map(|v| v.iter()).filter(|e| stamped(e, km)).cloned().collect(); let off: Vec<bool> = (0..n).map(|i| cs.iter().all(|e| dist(e, (i % gw) as f64, (i / gw) as f64, gw, a.p.world) > e.r + 1.0)).collect();
        let arms = [("today", None), ("floor settled", Some(make(w, "f", false, 0))), ("all on", Some(make(w, "lhcf", false, 0))), ("today's floor, rivers see the settled bed", Some(make(w, "-", false, 1))), ("today's floor, rivers see no bed", Some(make(w, "-", false, 2)))];
        for (name, b) in &arms { let b = b.as_ref().unwrap_or(&a); let at = |lo: u32, hi: u32| -> Vec<usize> { (0..n).filter(|&i| off[i] && a.h[i] > 0.0 && b.h[i] > 0.0 && d[i] >= lo && d[i] < hi).collect() };
            let say = |lo, hi| { let v = at(lo, hi); let c = |k: f64| q(v.iter().map(|&i| b.h[i] - a.h[i]).collect(), k); let h = |k: f64| q(v.iter().map(|&i| b.h[i]).collect(), k); format!("{} cells, height p50 {:.0} p95 {:.0} max {:.0}, against today p5 {:.0} p50 {:.0} p95 {:.0}", v.len(), h(0.5), h(0.95), h(1.0), c(0.05), c(0.5), c(0.95)) };
            let near = at(1, 4); let (si, so) = (b.m("sp in"), b.m("sp out")); let cut = q(near.iter().map(|&i| si[i] - so[i]).collect(), 0.95); let t: Vec<f64> = at(1, 1 << 30).iter().map(|&i| f64::from((b.ws.temperature[i] - a.ws.temperature[i]).abs())).collect();
            println!("\nK|{}|{}|{name}|1 to 3 cells from the sea: {}|farther: {}|by the shore before the rivers p50 {:.0} p95 {:.0} m, they cut at p95 {cut:.0} m|temperature p95 {:.2}", w.0, w.3, say(1, 4), say(4, 1 << 30), q(near.iter().map(|&i| si[i]).collect(), 0.5), q(near.iter().map(|&i| si[i]).collect(), 0.95), q(t, 0.95)); }
    }
}

/// Land that was sea when the coast was fixed, and land held up at one metre, in both arms.
#[test]
#[ignore]
fn shore() {
    let (mut born, mut held) = ([0usize; 2], [0usize; 2]);
    for w in rows() { for (k, arm) in ["-", "lhcf"].into_iter().enumerate() {
        let a = make(w, arm, false, 0); let (gw, gh, n) = (a.p.gw, a.p.gh, a.p.gw * a.p.gh); if !a.seen.iter().any(|s| s.0 == "land at remap") { continue; }
        let was = a.at("land at remap").to_vec(); let land = a.h.iter().filter(|v| **v > 0.0).count(); let new: Vec<usize> = (0..n).filter(|&i| was[i] == 0.0 && a.h[i] > 0.0).collect(); let (rin, rout) = (a.m("sp out"), a.m("rebound out"));
        let hi: Vec<f64> = new.iter().map(|&i| a.h[i]).collect(); let by_rise = new.iter().filter(|&&i| rin[i] <= 0.0 && rout[i] > 0.0).count(); let touch = new.iter().filter(|&&i| nb(i, gw, gh, a.p.world).iter().any(|&j| was[j] != 0.0)).count(); let single = new.iter().filter(|&&i| nb(i, gw, gh, a.p.world).iter().all(|&j| a.h[j] <= 0.0)).count();
        let (hin, hout) = (a.m("hold in"), a.m("hold out")); let h1 = (0..n).filter(|&i| hin[i] <= 0.0 && hout[i] > 0.0).count(); let gone = (0..n).filter(|&i| was[i] != 0.0 && a.h[i] <= 0.0).count(); born[k] += new.len(); held[k] += h1;
        println!("\nN|{arm}|{}|{}|land {land}|was sea {} ({:.2} %), of them lifted by the rebound {by_rise}, touching old land {touch}, single cells {single}, height p50 {:.1} p95 {:.1} max {:.0} m|held up at a metre {h1}|old land under water {gone}", w.0, w.3, new.len(), 100.0 * new.len() as f64 / land.max(1) as f64, q(hi.clone(), 0.5), q(hi.clone(), 0.95), q(hi, 1.0));
    } }
    println!("\nNN|born {born:?} held {held:?}");
}

/// River cells that climb over 50 m, on many small worlds: sixteen coarse planets, sixteen of a finer grid and sixteen ordinary regions.
#[test]
#[ignore]
fn climbs() {
    for (name, spec) in [("coarse planet", (3_000.0, true, "volcanic", 256, 120)), ("planet", (6_000.0, true, "volcanic", 512, 0)), ("region", (800.0, false, "volcanic", 512, 0)), ("ordinary region", (800.0, false, "earth", 512, 0))] {
        let mut t = [[0usize; 3]; 3]; let mut most = [0.0f64; 3]; let mut each = vec![];
        for s in 0..16 { let w: Row = (31_000 + s, spec.0, spec.1, spec.2, None, spec.3, spec.4); let mut one = [0; 3];
            for (k, arm) in ["-", "h", "lhcf"].into_iter().enumerate() { let a = make(&w, arm, false, 0); let c = civ_of(&a.ws, &a.p); let Some(ch) = a.ws.channels.as_ref() else { continue };
                for i in 0..a.h.len() { if ch.chan[i] == 0 || ch.recv[i] < 0 { continue; } let r = ch.recv[i] as usize; if c.water_bodies[i] == 2 || c.water_bodies[r] == 2 { continue; } let up = a.h[r] - a.h[i]; t[k][0] += 1; if up > 50.0 { t[k][1] += 1; one[k] += 1; } if up > 500.0 { t[k][2] += 1; } most[k] = most[k].max(up); } }
            each.push(one); }
        println!("\nQ|{name}|river cells, over 50 m, over 500 m: today {:?}, limit {:?}, all {:?}|most {:.0} {:.0} {:.0} m|by world {each:?}", t[0], t[1], t[2], most[0], most[1], most[2]);
    }
}

/// Lakes in living craters (owner Ruling CX item 6: none). First the world of `an_active_crater_holds_no_lake_and_glows_on_an_app_world`, which fails with the switches on; then every world of the list.
#[test]
#[ignore]
fn crater_lakes() {
    use cartalith_terrain::volcano_attr::{activity, summit_zone_t, years, Activity, VolcanoIndex};
    let look = |tag: &str, a: &Made| -> usize {
        let (gw, gh, p) = (a.p.gw, a.p.gh, &a.p); let vt = a.ws.volcanoes.as_ref().unwrap(); let idx = VolcanoIndex::new(vt, gw, gh);
        let lakes = |f: &[f32]| render::water_bodies_floored(f, &a.ws.rainfall, gw, gh, a.ws.sea_level, p.world, None).classification;
        let in_zone = |c: &[u8]| -> Vec<usize> { (0..gw * gh).filter(|&i| c[i] == 2).filter(|&i| idx.winner_at((i % gw) as f64, (i / gw) as f64).is_some_and(|h| summit_zone_t(h.edifice).is_some_and(|z| h.t < z) && activity(h.edifice) == Activity::Active)).collect() };
        let (before, end) = (in_zone(&lakes(a.at("hold out"))), in_zone(&lakes(&a.ws.field))); let active = vt.iter().filter(|e| e.kind.is_some() && activity(e) == Activity::Active).count();
        println!("\nV|{tag}|active {active}|lake cells in living craters before the last rivers {}, at the end {}", before.len(), end.len());
        for &i in end.iter().take(6) { let h = idx.winner_at((i % gw) as f64, (i / gw) as f64).unwrap(); let e = h.edifice; let chan = a.ws.channels.as_ref().map(|c| (c.chan[i], c.recv[i])); let ho = a.m("hold out");
            println!("\nV2|{tag}|cell {},{} {:.1} m (before the rivers {:.1})|{:?} of {:.0} years, {:.1} cells wide, at {:.3} of its radius, zone {:.3}|river {:?}|round it {:?}, before the rivers {:?}|cones on it {}", i % gw, i / gw, a.h[i], ho[i], e.kind, years(e), e.r, h.t, summit_zone_t(e).unwrap(), chan, nb(i, gw, gh, p.world).iter().map(|&k| a.h[k].round()).collect::<Vec<_>>(), nb(i, gw, gh, p.world).iter().map(|&k| ho[k].round()).collect::<Vec<_>>(), vt.iter().filter(|o| o.kind.is_some() && dist(o, (i % gw) as f64, (i / gw) as f64, gw, p.world) <= o.r).count()); }
        for i in (if tag.starts_with("24601 of") { vec![1222 * gw + 1731] } else { vec![] }) { let c = lakes(&a.ws.field); let (x, y) = (i % gw, i / gw); for yy in y.saturating_sub(12)..(y + 13).min(gh) { let r: Vec<String> = (x.saturating_sub(16)..(x + 9).min(gw)).map(|xx| { let k = yy * gw + xx; let z = idx.winner_at(xx as f64, yy as f64).is_some_and(|h| summit_zone_t(h.edifice).is_some_and(|z| h.t < z) && activity(h.edifice) == Activity::Active); format!("{:>5.0}{}{}", a.h[k], ["", "~", "L"][c[k] as usize % 3], if z { "'" } else { " " }) }).collect(); println!("\nVP|{yy}|{}", r.join(" ")); } }
        end.len() };
    for arm in ["-", "h", "f", "hf", "lhcf", "summed"] {
        let mut p = params::defaults(); (p.gw, p.gh, p.tect.seed, p.map_width_km, p.sea_level) = (2048, 1311, 24601, 800.0, 0.42);
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: ARCH[0], fragmentation: ARCH[1], tectonic_energy: ARCH[2], ocean_depth: ARCH[3], hotspot_density: ARCH[4] }; cartalith_engine::apply_world_structure_derivation(&mut p);
        p.tect.planet_window = false; let on = if arm == "summed" { "hf" } else { arm }; (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (on.contains('l'), on.contains('h'), on.contains('c'), on.contains('f'));
        look(&format!("24601 of the test {arm}"), &make_p(p, arm == "summed", 0));
    }
    let mut t = [0; 2]; let mut worlds = [0; 2];
    for w in rows() { for (k, arm) in ["-", "lhcf"].into_iter().enumerate() { let n = look(&format!("{} {arm}", w.0), &make(w, arm, false, 0)); t[k] += n; worlds[k] += usize::from(n > 0); } }
    println!("\nVV|lake cells in living craters off, on {t:?}, on worlds {worlds:?}");
}
const ARCH: [f64; 5] = [0.15, 0.90, 0.80, 0.30, 0.50];

/// What the drying of living craters raises (owner Ruling CX item 6), by the same world with the step off: inside the rim it makes a dry crater floor; outside it, a terrace on the cone's foot where a lake laps on it.
#[test]
#[ignore]
fn drying() {
    use cartalith_terrain::volcano_attr::{activity, summit_zone_t, Activity, VolcanoIndex};
    let mut tot = [[0usize; 4]; 2]; let mut most = [0f64; 2];
    let mut one = |tag: &str, k: usize, p: cartalith_engine::WorldParams| {
        let a = make_p(p.clone(), false, 0); let mut q = p; q.volc.dry_active_craters = false; let b = make_p(q, false, 0); let (gw, gh) = (a.p.gw, a.p.gh); let idx = VolcanoIndex::new(a.ws.volcanoes.as_ref().unwrap(), gw, gh);
        let mut n = [0usize; 4]; let mut top = 0f64; let mut who = std::collections::BTreeSet::new();
        for i in 0..gw * gh { let up = a.h[i] - b.h[i]; if up <= 10.0 { continue; } let Some(h) = idx.winner_at((i % gw) as f64, (i / gw) as f64) else { continue }; let Some(z) = summit_zone_t(h.edifice) else { continue }; if activity(h.edifice) != Activity::Active || h.t >= z { continue; }
            // The zone is 1.25 times the rim, or the summit's share when that is wider: the outer fifth and more is the slope.
            let slope = h.t > z / 1.25; n[0] += 1; n[1] += usize::from(slope); n[2] += usize::from(up > 100.0); n[3] += usize::from(slope && up > 100.0); if up > top { top = up; } if up > 100.0 { who.insert(h.index); } }
        println!("\nD|{tag}|raised over 10 m {} (on the slope {}), over 100 m {} (on the slope {}), most {top:.0} m, cones with over 100 m {}", n[0], n[1], n[2], n[3], who.len());
        for j in 0..4 { tot[k][j] += n[j]; } most[k] = most[k].max(top);
    };
    for w in rows() { for (k, on) in [false, true].into_iter().enumerate() { let mut p = make(w, "-", false, 0).p; (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (on, on, on, on); one(&format!("{} {}", w.0, if on { "on" } else { "off" }), k, p); } }
    println!("\nDD|raised over 10 m, of it slope, over 100 m, of it slope: off {:?} on {:?}|most {most:.0?}", tot[0], tot[1]);
}
