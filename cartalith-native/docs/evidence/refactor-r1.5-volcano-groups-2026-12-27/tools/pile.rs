//! The measuring code of the volcano groups (owner, 2026-12-27: "Yes, limit groups too"): C-13's of the same day (`refactor-r1.5-sea-depth-2026-12-27/tools/sea.rs`) with one more line a volcano, P: what stands there, over whose foot, and how much of it is volcano.
//! C_SUM=1: the volcanoes added up as before this round (`wire.py` puts that switch into the measuring build only). C_DUMP=<folder>: the finished land and the land before and after the volcanoes, metres, as f32.
//! `wire.py` puts it into cartalith-godot's library tests with four looks into the stages, builds, and takes it all out again; never part of the build.
//! Every world is made by the app's own path (`params::defaults`, `with_call_args`, the archetype table, `resolve_peak`), and its flows by the app's one constructor (`render::volcano_index_for`).
//! C_SEEDS: which worlds (empty: all). C_GW, C_KM: another grid or width. C_OFF=1: `young_after_ice` off. C_NOTOWNS=1: no settlements. Switches of this lane, on with 1: C_HEIGHT (C-11), C_CRATER (C-12), C_SEA (C-13). C_NOVOLC=1: no volcano and no crater, for what the floor alone does. C_ONLYW=1: the world's own lines only.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};
use cartalith_terrain::lava_flows::{FlowEnd, FlowSource, LavaFlows, TraceInput};
use cartalith_terrain::{volcano_attr, EdificeKind, PlacedEdifice};
use std::collections::BTreeMap;

/// Seed, km, planet, archetype, latitudes, the strongest ice, cells across, volcanoes (0: the archetype's own).
type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, bool, usize, i32);
const COLD: Option<(f64, f64)> = Some((74.0, 61.0));
const COLD_B: Option<(f64, f64)> = Some((72.0, 60.0));
const HOT: Option<(f64, f64)> = Some((12.0, 2.0));
/// The 41 worlds of C-7's second check, unchanged, so its figures can be set beside these; then the app's own default world size at the app's own grid.
const W: &[Row] = &[
    (9601, 350.0, false, "volcanic", COLD, false, 1024, 0), (9602, 700.0, false, "rift", None, false, 1024, 0), (9603, 1000.0, false, "archipelago", HOT, false, 1024, 0),
    (9604, 1400.0, false, "volcanic", COLD, false, 1024, 0), (9605, 500.0, false, "earth", COLD, true, 1024, 0), (9606, 2000.0, false, "volcanic", None, false, 1024, 0),
    (9607, 600.0, false, "volcanic", None, false, 512, 0), (9608, 900.0, false, "archipelago", None, false, 256, 0), (9612, 450.0, false, "archipelago", COLD, true, 1024, 0),
    (9609, 40_075.0, true, "archipelago", None, false, 1024, 0), (9610, 12_000.0, true, "volcanic", None, false, 1024, 0), (9611, 3_000.0, true, "volcanic", None, false, 256, 120),
    (9101, 400.0, false, "earth", COLD, false, 1024, 0), (9102, 800.0, false, "rift", COLD, false, 1024, 0), (9103, 800.0, false, "volcanic", HOT, false, 1024, 0), (9105, 1200.0, false, "archipelago", None, false, 1024, 0),
    (9109, 500.0, false, "archipelago", COLD, false, 1024, 0), (9301, 800.0, false, "rift", COLD, true, 1024, 0), (7106, 800.0, false, "volcanic", Some((14.0, 4.0)), false, 1024, 0),
    (7108, 1600.0, false, "earth", Some((72.0, 60.0)), true, 1024, 0), (9414, 3_000.0, true, "volcanic", None, false, 256, 120), (9419, 3_000.0, true, "volcanic", None, false, 256, 120),
    (9104, 600.0, false, "volcanic", None, false, 1024, 0), (9106, 1000.0, false, "earth", HOT, false, 1024, 0), (9107, 1600.0, false, "supercontinent", COLD, false, 1024, 0), (9108, 2400.0, false, "volcanic", COLD, false, 1024, 0),
    (9110, 800.0, false, "rift", None, false, 2048, 0), (9302, 1000.0, false, "earth", COLD, true, 1024, 0),
    (9201, 40_075.0, true, "volcanic", None, false, 1024, 0), (9202, 9_000.0, true, "archipelago", None, false, 1024, 0), (9203, 4_000.0, true, "volcanic", None, false, 1024, 0),
    (7101, 300.0, false, "earth", COLD_B, false, 1024, 0), (7102, 500.0, false, "rift", COLD_B, false, 1024, 0), (7103, 800.0, false, "archipelago", COLD_B, false, 1024, 0), (7104, 800.0, false, "rift", Some((58.0, 48.0)), false, 1024, 0),
    (7105, 800.0, false, "earth", None, false, 1024, 0), (7107, 1200.0, false, "rift", COLD_B, false, 1024, 0), (7113, 800.0, false, "classic", COLD_B, false, 1024, 0),
    (7201, 40_075.0, true, "earth", None, false, 1024, 0), (7205, 20_000.0, true, "volcanic", None, false, 1024, 0), (7206, 12_000.0, true, "rift", None, false, 1024, 0),
    // Ordinary maps: no archetype (what a new world starts with), the app's 800 km and 2048 cells.
    (314159, 800.0, false, "classic", None, false, 2048, 0), (483920, 800.0, false, "classic", None, false, 2048, 0), (24601, 800.0, false, "classic", None, false, 1024, 0), (123456, 800.0, false, "classic", None, false, 1024, 0),
    (777, 3200.0, false, "classic", None, false, 1024, 0), (4242, 40_075.0, true, "classic", None, false, 1024, 0),
];

pub fn world(w: &Row) -> WorldParams {
    let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f64>().ok());
    let (km, gw) = (e("C_KM").unwrap_or(w.1), e("C_GW").map_or(w.6, |v| v as usize));
    let mut p = with_call_args(params::defaults(), w.0, km, gw, reference_grid_h(gw, w.2));
    p.world = w.2;
    p.use_gpu = false;
    if let Some((_, k, ..)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { p.world_structure.enabled = false; }
    if w.7 > 0 { p.volc.count = w.7; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    if w.5 { (p.passes.glacial_kg, p.passes.glacial_passes) = (1.0, 30); }
    if std::env::var_os("C_OFF").is_some() { p.volc.young_after_ice = false; }
    if std::env::var_os("C_HEIGHT").is_some() { p.volc.height_limit = true; }
    if std::env::var_os("C_COURSE").is_some() { p.volc.lava_course = true; }
    if std::env::var_os("C_CRATER").is_some() { p.civ.crater_keep_out = true; }
    if std::env::var_os("C_SEA").is_some() { p.sea_floor_earth = true; }
    cartalith_terrain::V_SUM.store(std::env::var_os("C_SUM").is_some(), std::sync::atomic::Ordering::SeqCst);
    if std::env::var_os("C_NOVOLC").is_some() { p.volc.count = 0; p.crater.count = 0; }
    cartalith_engine::resolve_peak(&mut p);
    p
}

fn q(v: &mut Vec<f64>, p: f64) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p).round() as usize] }

#[test]
#[ignore]
fn pile() {
    let only = std::env::var("C_SEEDS").unwrap_or_default();
    for w in W.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())) {
        let p = world(w);
        let (gw, gh) = (p.gw, p.gh);
        let n = gw * gh;
        let km = p.map_width_km / gw as f64;
        cartalith_terrain::C_SEEN.lock().unwrap().clear();
        cartalith_terrain::T_SEEN.lock().unwrap().clear(); cartalith_terrain::T_ON.store(std::env::var_os("C_STAGES").is_some() || std::env::var_os("C_MOUTHS").is_some(), std::sync::atomic::Ordering::SeqCst);
        let ws = generate_terrain(&p);
        let seen: BTreeMap<&str, Vec<f32>> = std::mem::take(&mut *cartalith_terrain::C_SEEN.lock().unwrap()).into_iter().collect();
        let sea = ws.sea_level;
        let mpu = p.peak_m / (1.0 - sea);
        let m = |f: &[f32]| f.iter().map(|&v| (f64::from(v) - sea) * mpu).collect::<Vec<f64>>();
        let h = m(&ws.field);
        let land = h.iter().filter(|v| **v > 0.0).count();
        let top = h.iter().copied().fold(f64::MIN, f64::max);
        let mut l: Vec<f64> = h.iter().copied().filter(|v| *v > 0.0).collect();
        let (l50, l95) = (q(&mut l, 0.5), q(&mut l, 0.95));
        // Islands: connected land of at least four cells; what a lowered volcano may take away.
        let mut done = vec![false; n];
        let mut isl = vec![];
        for s in 0..n { if done[s] || h[s] <= 0.0 { continue; } let (mut st, mut c) = (vec![s], 0usize); done[s] = true; while let Some(i) = st.pop() { c += 1; let (x, y) = ((i % gw) as i64, (i / gw) as i64); for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (xx, yy) = (if p.world { (x + dx).rem_euclid(gw as i64) } else { x + dx }, y + dy); if xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 { continue; } let j = yy as usize * gw + xx as usize; if !done[j] && h[j] > 0.0 { done[j] = true; st.push(j); } } } if c >= 4 { isl.push(c); } }
        println!("W|{}|{}|{:.0} km|{gw}x{gh}|{km:.3} km a cell|sea {sea:.4}|peak {:.0}|{mpu:.0} m a unit|land {:.4}|top {top:.0}|p50 {l50:.0} p95 {l95:.0}|islands {}|digest {:016x}", w.0, w.3, p.map_width_km, p.peak_m, land as f64 / n as f64, isl.len(), { let mut d = 0xcbf29ce484222325u64; for v in ws.field.iter() { d = (d ^ u64::from(v.to_bits())).wrapping_mul(0x100000001b3); } d });
        // The sea: its mean and median depth, the deepest cell, and its shares by Earth's own bands.
        let mut d: Vec<f64> = h.iter().filter(|v| **v < 0.0).map(|v| -v).collect();
        let (nd, mean) = (d.len() as f64, d.iter().sum::<f64>() / d.len() as f64);
        let band = |a: f64, b: f64| d.iter().filter(|v| **v > a && **v <= b).count() as f64 / nd * 100.0;
        let (b0, b1, b2, b3) = (band(0.0, 200.0), band(200.0, 3000.0), band(3000.0, 6000.0), band(6000.0, 1e9));
        let at_floor = ws.field.iter().filter(|v| **v <= 0.0).count();
        println!("D|{}|{}|sea {sea:.4}|mean {mean:.0}|median {:.0}|p99 {:.0}|deepest {:.0}|0-200 {b0:.1} %|200-3000 {b1:.1} %|3000-6000 {b2:.1} %|over 6000 {b3:.1} %|cells at height 0 {at_floor}", w.0, w.3, q(&mut d, 0.5), q(&mut d, 0.99), q(&mut d, 1.0));
        if std::env::var_os("C_ONLYW").is_some() { continue; }
        let Some(t) = ws.volcanoes.as_ref() else { continue };
        let wrapx = |d: f64| if p.world { d - gw as f64 * (d / gw as f64).round() } else { d };
        let far = |e: &PlacedEdifice, x: f64, y: f64| wrapx(x - e.cx).hypot(y - e.cy);
        let culled = cartalith_terrain::cinder_floor_culled(km);
        // Per edifice: what the row says and what stands.
        let mut foot_of = vec![f64::NAN; t.len()];
        let mut top_of = vec![f64::NAN; t.len()];
        for (k, e) in t.iter().enumerate() {
            let Some(kind) = e.kind else { continue };
            if matches!(kind, EdificeKind::FloodBasalt) { continue; }
            let r = (1.5 * e.r + 2.0) as i64;
            let (mut inner, mut ring) = (vec![], vec![]);
            for y in (e.cy as i64 - r).max(0)..=(e.cy as i64 + r).min(gh as i64 - 1) { for at in e.cx as i64 - r..=e.cx as i64 + r {
                let x = if p.world { at.rem_euclid(gw as i64) } else if at >= 0 && at < gw as i64 { at } else { continue };
                let d = far(e, x as f64, y as f64) / e.r; let v = h[y as usize * gw + x as usize];
                if d <= 0.35 { inner.push(v); } else if d > 1.0 && d <= 1.3 { ring.push(v); }
            } }
            top_of[k] = inner.iter().copied().fold(f64::NAN, f64::max);
            foot_of[k] = q(&mut ring, 0.5);
            let (cx, cy) = ((e.cx.round() as usize).min(gw - 1), (e.cy.round() as usize).min(gh - 1));
            let before = seen.get("k8 in").map_or(f64::NAN, |f| (f64::from(f[cy * gw + cx]) - sea) * mpu);
            println!("E|{}|{k}|{kind:?}|{:?}|{:.0} yr|{:?}|({:.0},{:.0})|r {:.2} km = {:.2} cells|h {:.0} m|crater {:?}|stamped {}|top {:.0}|foot {:.0}|stands {:.0}|ground before {before:.0}|digits {:.6}", w.0, e.setting, volcano_attr::years(e), volcano_attr::activity(e), e.cx, e.cy, e.r * km, e.r, e.h * mpu, e.crater, !(kind == EdificeKind::Cinder && culled), top_of[k], foot_of[k], top_of[k] - foot_of[k], e.h);
        }
        // Groups. A cone's summit is the highest cell within 0.4 of its radius and its foot the middle of the ring from 1.0 to 1.3 (the independent check's measure of 2026-12-27). Its group: the stratocones and shields that cover the summit;
        // the group's foot: the middle of the cells outside all their discs and within 1.3 radii of one. The pile: what S8 raised the summit's cell by; the ground: what lay there before.
        {
            let look = |k: &str| seen.get(k).map(|f| m(f)).expect("S8 looked at");
            let (bare, laid, level) = (look("s8 in"), look("s8 out"), look("s12 out"));
            if let Ok(dir) = std::env::var("C_DUMP") {
                for (k, v) in [("land", &h), ("before", &bare), ("after", &laid)] { std::fs::write(format!("{dir}/{}_{k}.f32", w.0), v.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
            }
            let ring_of = |of: &[&PlacedEdifice]| -> Vec<usize> {
                let mut v = vec![];
                for o in of { let r = (1.35 * o.r + 2.0) as i64; for y in (o.cy as i64 - r).max(0)..=(o.cy as i64 + r).min(gh as i64 - 1) { for at in o.cx as i64 - r..=o.cx as i64 + r {
                    let x = if p.world { at.rem_euclid(gw as i64) } else if at >= 0 && at < gw as i64 { at } else { continue };
                    let d = far(o, x as f64, y as f64) / o.r;
                    if d > 1.0 && d <= 1.3 && of.iter().all(|q| far(q, x as f64, y as f64) > q.r) { v.push(y as usize * gw + x as usize); }
                } } }
                v.sort_unstable(); v.dedup(); v
            };
            for (k, e) in t.iter().enumerate() {
                let Some(kind @ (EdificeKind::Cinder | EdificeKind::Strato | EdificeKind::Shield)) = e.kind else { continue };
                if kind == EdificeKind::Cinder && culled { continue; }
                let r = (0.4 * e.r + 2.0) as i64;
                let (mut at, mut top) = (usize::MAX, f64::MIN);
                for y in (e.cy as i64 - r).max(0)..=(e.cy as i64 + r).min(gh as i64 - 1) { for ax in e.cx as i64 - r..=e.cx as i64 + r {
                    let x = if p.world { ax.rem_euclid(gw as i64) } else if ax >= 0 && ax < gw as i64 { ax } else { continue };
                    let j = y as usize * gw + x as usize;
                    if far(e, x as f64, y as f64) <= 0.4 * e.r && h[j] > top { (at, top) = (j, h[j]); }
                } }
                if at == usize::MAX { continue; }
                let mid = |v: &[f64], ring: &[usize]| q(&mut ring.iter().map(|&i| v[i]).collect(), 0.5);
                let own = ring_of(&[e]);
                let group: Vec<(usize, &PlacedEdifice)> = t.iter().enumerate().filter(|(_, o)| matches!(o.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) && far(o, (at % gw) as f64, (at / gw) as f64) < o.r).collect();
                let foot = ring_of(&group.iter().map(|g| g.1).collect::<Vec<_>>());
                println!("P|{}|{k}|{kind:?}|own {:.0}|{:.0} yr|summit {top:.0}|at ({},{})|ring {:.0}|pile {:.0}|ground {:.0}|ring's ground {:.0}|group {} shields {}|group's ring {:.0} n {}|its ground {:.0}|heights {:?}|levelled: summit {:.0} ring {:.0}", w.0, e.h * mpu, volcano_attr::years(e), at % gw, at / gw, mid(&h, &own), laid[at] - bare[at], bare[at], mid(&bare, &own),
                    group.len(), group.iter().filter(|g| g.1.kind == Some(EdificeKind::Shield)).count(), mid(&h, &foot), foot.len(), mid(&bare, &foot), group.iter().map(|g| (g.1.h * mpu).round() as i64).collect::<Vec<_>>(), level[at], mid(&level, &foot));
            }
        }
        // The rock: where a volcano is the top rock and stands 100 m and more, how far the column's base of it lies from the ground S8 found, metres (over it: +), and its share of the pile.
        if let Some(col) = ws.geology.column() {
            let look = |k: &str| seen.get(k).map(|f| m(f)).expect("S8 looked at");
            let (bare, laid) = (look("s8 in"), look("s8 out"));
            let (mut off, mut under, mut cells) = (vec![], 0usize, 0usize);
            for i in 0..n {
                let pile = laid[i] - bare[i];
                if pile < 100.0 || ws.volcanic_field[i] <= 0.0 || !col.contact[i].is_finite() { continue; }
                let base = (f64::from(col.contact[i]) - sea) * mpu;
                cells += 1; under += usize::from(base < bare[i]); off.push((base - bare[i]) / pile);
            }
            println!("K|{}|cells {cells}|base under the old ground {:.3}|base over it, share of the pile p10 {:.3} p50 {:.3} p90 {:.3}", w.0, under as f64 / cells.max(1) as f64, q(&mut off, 0.1), q(&mut off, 0.5), q(&mut off, 0.9));
        }
        // C_MOUTHS=1: per stage of the tail, the cells it turned from sea into land and from land into sea, and how many of the first lie by a channel (three cells) or by a volcano.
        if std::env::var_os("C_MOUTHS").is_some() {
            cartalith_terrain::T_ON.store(false, std::sync::atomic::Ordering::SeqCst);
            let v = std::mem::take(&mut *cartalith_terrain::T_SEEN.lock().unwrap());
            let v: Vec<_> = v.into_iter().filter(|(_, f, _)| f.len() == n).collect();
            let chan = ws.channels.as_ref().map(|c| c.chan.clone()).unwrap_or_default();
            let by = |i: usize, on: &dyn Fn(usize) -> bool, r: i64| { let (x, y) = ((i % gw) as i64, (i / gw) as i64); (-r..=r).any(|dy| (-r..=r).any(|dx| { let (mut a, b) = (x + dx, y + dy); if p.world { a = a.rem_euclid(gw as i64); } a >= 0 && a < gw as i64 && b >= 0 && b < gh as i64 && on(b as usize * gw + a as usize) })) };
            for w2 in v.windows(2) {
                let (a, b) = (&w2[0].1, &w2[1].1);
                let (mut up, mut down, mut near, mut volc, mut shore) = (vec![], 0usize, 0usize, 0usize, 0usize);
                for i in 0..n { let (x, y) = (f64::from(a[i]) >= sea, f64::from(b[i]) >= sea);
                    if !x && y { up.push(i); near += usize::from(!chan.is_empty() && by(i, &|j| chan[j] != 0, 3)); shore += usize::from(by(i, &|j| f64::from(a[j]) >= sea, 1)); volc += usize::from(ws.volcanic_field[i] > 0.0); }
                    if x && !y { down += 1; } }
                if up.is_empty() && down == 0 { continue; }
                let mut d: Vec<f64> = up.iter().map(|&i| (sea - f64::from(a[i])) * mpu).collect(); let mut h: Vec<f64> = up.iter().map(|&i| (f64::from(b[i]) - sea) * mpu).collect();
                println!("Q|{}|{}|sea to land {}|land to sea {down}|by a channel {near}|touching the shore {shore}|volcanic {volc}|was deep m p50 {:.2} p95 {:.1}|is high m p50 {:.2} p95 {:.1}", w.0, w2[0].0, up.len(), q(&mut d, 0.5), q(&mut d, 0.95), q(&mut h, 0.5), q(&mut h, 0.95));
            }
        }
        // C_STAGES=x,y;x,y: the height of these cells before each stage of the tail, metres.
        if let Ok(at) = std::env::var("C_STAGES") {
            cartalith_terrain::T_ON.store(false, std::sync::atomic::Ordering::SeqCst);
            let v = std::mem::take(&mut *cartalith_terrain::T_SEEN.lock().unwrap());
            for c in at.split(';') { let c: Vec<usize> = c.split(',').map(|c| c.parse().unwrap()).collect(); let i = c[1] * gw + c[0];
                let l = |k: &str| seen.get(k).map_or(f64::NAN, |f| (f64::from(f[i]) - sea) * mpu);
                println!("V|{}|{c:?}|s8 in {:.0}|s8 out {:.0}|s12 {:.0}|{}|end {:.0}", w.0, l("s8 in"), l("s8 out"), l("s12 out"), v.iter().map(|(k, f, _)| format!("{k} {:.0}", (f64::from(f[i]) - sea) * mpu)).collect::<Vec<_>>().join(", "), h[i]); }
        }
        // The flows the screen draws in Satellite relief.
        let ap = { let mut a = render::TerrainAppearance::default(); a.lava_flows = 1.0; a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a };
        let idx = render::volcano_index_for(t, &ws.field, gw, gh, sea, Some(p.map_width_km), &ap, p.world.then_some(&ws.volcanic_field[..]));
        let none = LavaFlows::default();
        let fl = idx.lava_flows().unwrap_or(&none);
        let bil = |f: &[f64], x: f64, y: f64| { let (x, y) = (x.clamp(0.0, (gw - 1) as f64), y.clamp(0.0, (gh - 1) as f64)); let (x0, y0) = (x as usize, y as usize); let (x1, y1) = ((x0 + 1).min(gw - 1), (y0 + 1).min(gh - 1)); let (tx, ty) = (x - x0 as f64, y - y0 as f64); (f[y0 * gw + x0] * (1.0 - tx) + f[y0 * gw + x1] * tx) * (1.0 - ty) + (f[y1 * gw + x0] * (1.0 - tx) + f[y1 * gw + x1] * tx) * ty };
        let old = seen.get("k8 in").map(|f| m(f));
        // The most a path rises over the lowest ground it has passed, metres; and the sum of its rises and falls.
        let rise = |f: &[f64], pts: &[(f64, f64)]| { let (mut lo, mut up, mut sum_up, mut sum_dn, mut last) = (f64::MAX, 0.0f64, 0.0, 0.0, f64::NAN); for &(x, y) in pts { let v = bil(f, x, y); if last.is_finite() { if v > last { sum_up += v - last } else { sum_dn += last - v } } lo = lo.min(v); up = up.max(v - lo); last = v; } (up, sum_up, sum_dn) };
        for (f, l) in fl.flows().iter().enumerate() {
            let e = &t[l.edifice as usize];
            let pts: Vec<(f64, f64)> = l.pts.iter().map(|p| (f64::from(p.x), f64::from(p.y))).collect();
            let (a, b) = (pts[0], pts[pts.len() - 1]);
            let (up, su, sd) = rise(&h, &pts);
            let before = old.as_ref().map_or(f64::NAN, |o| rise(o, &pts).0);
            let area: f64 = l.pts.windows(2).map(|s| f64::from(s[1].s_km - s[0].s_km) * f64::from(s[0].hw_km + s[1].hw_km)).sum();
            let wmean = area / l.pts.windows(2).map(|s| f64::from(s[1].s_km - s[0].s_km)).sum::<f64>().max(1e-9);
            let out = pts.iter().position(|q| far(e, q.0, q.1) > e.r).map_or(f64::NAN, |i| f64::from(l.pts[i].s_km));
            // What the look makes of the flow on its own middle line: the share of bare lava and the light it gives, a third and two thirds along.
            let mut alpha = vec![]; let mut glow = 0.0f64; let mut lum = vec![];
            for i in [pts.len() / 3, pts.len() * 2 / 3] { let (x, y) = pts[i]; let i0 = (y.round() as usize).min(gh - 1) * gw + (x.round() as usize).min(gw - 1);
                let px = render::volcano_look::flow_px(fl, x, y, km, km);
                if let Some(s) = px.layers.iter().flatten().find(|s| s.flow == f) { let (c, al, em) = render::volcano_look::flow_ground(&ap, s, f64::from(ws.rainfall[i0]), 0.5); alpha.push(al); lum.push(0.3 * c.0 + 0.59 * c.1 + 0.11 * c.2); glow = glow.max(em[0]); } }
            let side = if l.end == FlowEnd::Edge { let last = pts[pts.len() - 1]; if last.0 < 1.0 || last.0 > gw as f64 - 2.0 { "line" } else { "edge" } } else { "-" };
            println!("F|{}|{}|{:?}|{:?}|edifice {:.0} yr|flow {:.0} yr|active {}|basalt {}|{:?}|r {:.2}|len {:.2}|width {:.3}|area {:.2}|hw0 {:.3}|vent t {:.2}|vent {:.0} m|top {:.0}|foot {:.0}|end {:.0} m|rise {up:.0}|up {su:.0}|down {sd:.0}|rise on the ground before {before:.0}|leaves the cone at {out:.2} km|{:?} {side}|alpha {:.2}|glow {glow:.0}|lum {:.0}|s0 {:.2}|vent before {:.0}", w.0, l.edifice, e.kind.unwrap(), e.setting, volcano_attr::years(e), l.years, l.active, l.basaltic, l.source, e.r * km, l.len_km, wmean, area, l.pts[0].hw_km,
                far(e, a.0, a.1) / e.r, bil(&h, a.0, a.1), top_of[l.edifice as usize], foot_of[l.edifice as usize], bil(&h, b.0, b.1), l.end, alpha.iter().sum::<f64>() / alpha.len().max(1) as f64, lum.iter().sum::<f64>() / lum.len().max(1) as f64, l.pts[0].s_km, old.as_ref().map_or(f64::NAN, |o| bil(o, a.0, a.1)));
        }
        // The benches: laid by generation from flows traced before the rivers cut; does the flow drawn today still meet each one?
        if let (Some(b0), Some(b1)) = (seen.get("bench in"), seen.get("bench out")) {
            let made: Vec<usize> = (0..n).filter(|&i| f64::from(b0[i]) < sea && f64::from(b1[i]) >= sea).collect();
            let near = made.iter().filter(|&&i| { let (x, y) = ((i % gw) as f64, (i / gw) as f64); fl.hits_at(x, y).iter().any(|hit| fl.flows()[hit.flow].years < 1000.0) }).count();
            let kept = made.iter().filter(|&&i| h[i] > 0.0).count();
            println!("B|{}|bench cells {} = {:.2} km2|under a drawn young flow {near}|still land {kept}", w.0, made.len(), made.len() as f64 * km * km);
        }
        // The same table's flows on the ground as it was before the young cones were laid: how the picture would be wrong if the trace read that.
        if let Some(o) = seen.get("k8 in") {
            let f0 = LavaFlows::trace(t, TraceInput { field: o, gw, gh, sea_level: sea, km_per_cell: km, m_per_unit: mpu, course: p.volc.lava_course });
            let bad = |f: &LavaFlows| f.flows().iter().filter(|l| l.source != FlowSource::Fissure && volcano_attr::years(&t[l.edifice as usize]) < 10_000.0).fold((0, 0), |a, l| { let pts: Vec<(f64, f64)> = l.pts.iter().map(|p| (f64::from(p.x), f64::from(p.y))).collect(); (a.0 + 1, a.1 + usize::from(rise(&h, &pts).0 > 50.0)) });
            let (x, y) = (bad(fl), bad(&f0));
            println!("G|{}|flows of cones under 10,000 years: drawn {}, climbing over 50 m on the finished land {}; traced on the ground before the cones {}, climbing {}", w.0, x.0, x.1, y.0, y.1);
        }
        if std::env::var_os("C_NOTOWNS").is_some() { continue; }
        let (o, wd) = coarse_ocean_wind_fields(&ws.field, gw, gh, p.world, sea, ws.sea_floor_settled, &p);
        let civ = compute_civilisation(&ws, gw, gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
        let soil = soil_of(&ws, &p);
        println!("R|{}|the middle land's soil {:.4}", w.0, cartalith_civ::timeline::civ_soil_reference(&soil, &ws.field, sea));
        let mut people = 0u64;
        for s in &civ.settlements {
            people += u64::from(s.pop);
            let (x, y) = (s.placement.x as f64, s.placement.y as f64);
            for (k, e) in t.iter().enumerate() {
                let Some(kind) = e.kind else { continue };
                if kind == EdificeKind::FloodBasalt || (kind == EdificeKind::Cinder && culled) { continue; }
                let d = far(e, x, y);
                if d > e.r && d * km > 5.0 { continue; }
                let rim = volcano_attr::zones(e).map_or(0.0, |z| z.1) * e.r;
                println!("T|{}|({:.0},{:.0}) {:?} people {} village {}|{k}|{kind:?}|{:.0} yr|{:?}|vent {:.2} km|rim {:.2} km|over the rim {:.2} km|r {:.2} km|height {:.0} m|soil {:.3}", w.0, x, y, s.placement.kind, s.pop, civ.village_tids.contains(&s.tid), volcano_attr::years(e), volcano_attr::activity(e), d * km, rim * km, (d - rim) * km, e.r * km, h[s.placement.y * gw + s.placement.x], soil[s.placement.y * gw + s.placement.x]);
            }
        }
        let zone = |s: &cartalith_civ::NamedSettlement| t.iter().any(|e| e.kind.is_some_and(|k| k != EdificeKind::FloodBasalt && !(k == EdificeKind::Cinder && culled)) && volcano_attr::years(e) < 10_000.0 && far(e, s.placement.x as f64, s.placement.y as f64) <= e.r);
        println!("C|{}|settlements {}|villages {}|people {people}|on cones under 10,000 years {}|places {:016x}", w.0, civ.settlements.len(), civ.village_tids.len(), civ.settlements.iter().filter(|s| zone(s)).count(), { let mut d = 0xcbf29ce484222325u64; for s in &civ.settlements { for v in [s.placement.x as u64, s.placement.y as u64, u64::from(s.pop)] { d = (d ^ v).wrapping_mul(0x100000001b3); } } d });
    }
}

/// The soil fertility the world's settlements were placed on, by the civilisation pass's own calls.
fn soil_of(ws: &cartalith_engine::WorldState, p: &WorldParams) -> Vec<f32> {
    let slope = cartalith_civ::build_slope_field(&ws.field, p.gw, p.gh, p.world);
    let lith = cartalith_civ::civ_lithology(ws, ws.sea_level, p.peak_m, p.civ.rock_column && ws.geology.column().is_some());
    cartalith_civ::build_soil_fertility(&lith, &ws.temperature, &ws.rainfall, &slope, &ws.age_field)
}

/// Off beside on in one process, for one switch of this lane: how much of the finished map moved, where, and what became of the towns and rivers.
/// C_AB=height|crater|course|sea, C_SEEDS as above.
#[test]
#[ignore]
fn pile_ab() {
    let only = std::env::var("C_SEEDS").unwrap_or_default();
    let which = std::env::var("C_AB").expect("C_AB");
    for w in W.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())) {
        let make = |on: bool| {
            let mut p = world(w);
            match which.as_str() { "height" => p.volc.height_limit = on, "crater" => p.civ.crater_keep_out = on, "course" => p.volc.lava_course = on, "sea" => p.sea_floor_earth = on, _ => panic!("C_AB") }
            let ws = generate_terrain(&p);
            let (o, wd) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
            let civ = compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wd), None, p.lake_balance, p.lake_inflow_fill);
            (p, ws, civ)
        };
        let ((p, a, ca), (_, b, cb)) = (make(false), make(true));
        let (gw, n) = (p.gw, p.gw * p.gh);
        let m = |ws: &cartalith_engine::WorldState| { let k = p.peak_m / (1.0 - ws.sea_level); ws.field.iter().map(|&v| (f64::from(v) - ws.sea_level) * k).collect::<Vec<f64>>() };
        let (ha, hb) = (m(&a), m(&b));
        let t = a.volcanoes.as_ref().map_or(&[][..], |v| v.as_slice());
        let on_cone = |i: usize| t.iter().any(|e| { let dx = (i % gw) as f64 - e.cx; let dx = if p.world { dx - gw as f64 * (dx / gw as f64).round() } else { dx }; dx.hypot((i / gw) as f64 - e.cy) <= e.r });
        let land: Vec<usize> = (0..n).filter(|&i| ha[i] > 0.0 || hb[i] > 0.0).collect();
        let over = |v: f64| land.iter().filter(|&&i| (ha[i] - hb[i]).abs() > v).count() as f64 / land.len() as f64 * 100.0;
        let big: Vec<usize> = land.iter().copied().filter(|&i| (ha[i] - hb[i]).abs() > 50.0).collect();
        let off_cone = big.iter().filter(|&&i| !on_cone(i)).count();
        let swapped = (0..n).filter(|&i| (ha[i] > 0.0) != (hb[i] > 0.0)).count();
        // The climate over ground both have, off the volcanoes: what a changed sea does to the land's weather.
        let still: Vec<usize> = land.iter().copied().filter(|&i| ha[i] > 0.0 && hb[i] > 0.0 && (ha[i] - hb[i]).abs() < 20.0 && !on_cone(i)).collect();
        let mut dt: Vec<f64> = still.iter().map(|&i| (f64::from(a.temperature[i]) - f64::from(b.temperature[i])).abs()).collect();
        let mut dr: Vec<f64> = still.iter().map(|&i| (f64::from(a.rainfall[i]) - f64::from(b.rainfall[i])).abs()).collect();
        println!("CL|{}|{}|land both have {}|temperature moved p50 {:.2} p95 {:.2} C|rain moved p50 {:.3} p95 {:.3} of 1|digests {}", w.0, w.3, still.len(), q(&mut dt, 0.5), q(&mut dt, 0.95), q(&mut dr, 0.5), q(&mut dr, 0.95), if a.field == b.field { "same" } else { "differ" });
        let riv = |ws: &cartalith_engine::WorldState| ws.stream_order.iter().flatten().map(|&o| o > 0).collect::<Vec<bool>>();
        let (ra, rb) = (riv(&a), riv(&b));
        let same_r = (0..n).filter(|&i| ra[i] && rb[i]).count() as f64 / ra.iter().filter(|r| **r).count().max(1) as f64 * 100.0;
        let at = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
        let (sa, sb) = (at(&ca), at(&cb));
        let kept = sa.iter().filter(|s| sb.contains(s)).count();
        let near = |s: &(usize, usize), o: &[(usize, usize)]| o.iter().map(|q| (q.0 as f64 - s.0 as f64).hypot(q.1 as f64 - s.1 as f64)).fold(f64::MAX, f64::min) * p.map_width_km / gw as f64;
        let far = sa.iter().filter(|s| near(s, &sb) > 10.0).count();
        let ppl = |c: &CivData| c.settlements.iter().map(|s| u64::from(s.pop)).sum::<u64>();
        println!("AB|{}|{}|{which}|land moved over 1 m {:.3} %, 10 m {:.3} %, 50 m {:.3} %, 200 m {:.3} %|over 50 m and on no volcano {off_cone} of {} cells|land for sea or back {swapped} cells = {:.3} % of the land|river cells kept {same_r:.2} %|towns {}>{}, on the same cell {kept}, none within 10 km {far}|people {}>{}", w.0, w.3, over(1.0), over(10.0), over(50.0), over(200.0), big.len(), swapped as f64 / land.len() as f64 * 100.0, sa.len(), sb.len(), ppl(&ca), ppl(&cb));
    }
}
