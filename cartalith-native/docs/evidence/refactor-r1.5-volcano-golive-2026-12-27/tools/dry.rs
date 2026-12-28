//! What the drying of living craters (`edifice_pits::dry_active_craters`) raises, cell by cell, on 51 worlds, and what each candidate zone would.
//! `dry_wire.py` puts this into cartalith-godot's library tests and lets the step hand over its ground, its pool levels and its table (`V_POOL`).
//! Every candidate is applied to the ground the step itself saw, so a candidate that gives the same cells gives the same world.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};
use cartalith_terrain::{edifice_pits::{CLASSIFIER_LAKE_DEPTH, DRY_FLOOR_SHARE, V_POOL}, volcano_attr::{activity, summit_zone_t, zones, Activity, VolcanoIndex}, EdificeKind, PlacedEdifice};

type Row = (i32, f64, bool, &'static str, Option<(f64, f64)>, usize, i32);
const COLD: Option<(f64, f64)> = Some((73.0, 60.0));
const HOT: Option<(f64, f64)> = Some((14.0, 2.0));
/// The last check's 42 worlds (`v14.rs`), then eight of the builder's (`pile.rs`).
const W: &[Row] = &[
    (5501, 400.0, false, "volcanic", None, 1024, 0), (5502, 800.0, false, "volcanic", COLD, 1024, 0), (5503, 1200.0, false, "volcanic", HOT, 1024, 0), (5504, 2000.0, false, "volcanic", None, 1024, 0),
    (5505, 600.0, false, "archipelago", None, 1024, 0), (5506, 1000.0, false, "archipelago", HOT, 1024, 0), (5507, 500.0, false, "rift", None, 1024, 0), (5508, 900.0, false, "rift", None, 1024, 0),
    (5509, 1500.0, false, "rift", COLD, 1024, 0), (5510, 350.0, false, "earth", None, 1024, 0), (5511, 800.0, false, "earth", COLD, 1024, 0), (5512, 1600.0, false, "earth", None, 1024, 0),
    (5513, 1200.0, false, "supercontinent", None, 1024, 0), (5514, 800.0, false, "classic", None, 1024, 0), (5515, 800.0, false, "classic", None, 1024, 0), (5516, 800.0, false, "classic", None, 1024, 0),
    (5517, 400.0, false, "classic", None, 1024, 0), (5518, 1600.0, false, "classic", None, 1024, 0), (5519, 800.0, false, "classic", None, 1024, 0),
    (5520, 40_075.0, true, "volcanic", None, 1024, 0), (5521, 20_000.0, true, "archipelago", None, 1024, 0), (5522, 40_075.0, true, "earth", None, 1024, 0), (5523, 6_000.0, true, "volcanic", None, 1024, 0),
    (5524, 12_000.0, true, "rift", None, 1024, 0), (5525, 10_000.0, true, "volcanic", None, 1024, 0),
    (9601, 350.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0), (9604, 1400.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0), (9606, 2000.0, false, "volcanic", None, 1024, 0), (9607, 600.0, false, "volcanic", None, 512, 0),
    (9610, 12_000.0, true, "volcanic", None, 1024, 0), (9611, 3_000.0, true, "volcanic", None, 256, 120), (9103, 800.0, false, "volcanic", Some((12.0, 2.0)), 1024, 0), (7106, 800.0, false, "volcanic", Some((14.0, 4.0)), 1024, 0),
    (9414, 3_000.0, true, "volcanic", None, 256, 120), (9419, 3_000.0, true, "volcanic", None, 256, 120), (9104, 600.0, false, "volcanic", None, 1024, 0), (9108, 2400.0, false, "volcanic", Some((74.0, 61.0)), 1024, 0),
    (9201, 40_075.0, true, "volcanic", None, 1024, 0), (9203, 4_000.0, true, "volcanic", None, 1024, 0), (7205, 20_000.0, true, "volcanic", None, 1024, 0),
    (24601, 800.0, false, "classic", None, 1024, 0), (123456, 800.0, false, "classic", None, 1024, 0),
    (7101, 300.0, false, "earth", Some((74.0, 61.0)), 1024, 0), (7102, 500.0, false, "rift", Some((74.0, 61.0)), 1024, 0), (9110, 800.0, false, "rift", None, 2048, 0), (9301, 800.0, false, "rift", COLD, 1024, 0),
    (9602, 700.0, false, "rift", None, 1024, 0), (9608, 900.0, false, "archipelago", None, 256, 0), (9612, 450.0, false, "archipelago", COLD, 1024, 0), (483920, 800.0, false, "classic", None, 2048, 0),
];

/// `on`: the four switches of the volcanoes and the sea floor; off is today.
fn world(w: &Row, on: bool) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.0, w.1, w.5, reference_grid_h(w.5, w.2));
    (p.world, p.use_gpu) = (w.2, false);
    if let Some((_, k, ..)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { assert_eq!(w.3, "classic"); p.world_structure.enabled = false; }
    if w.6 > 0 { p.volc.count = w.6; }
    if let Some(l) = w.4 { (p.climate.lat_n, p.climate.lat_s) = l; }
    arm(&mut p, on);
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn arm(p: &mut WorldParams, on: bool) { (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (on, on, on, on); }
/// The world of `volcano_appearance::an_active_crater_holds_no_lake_and_glows_on_an_app_world`.
fn test_world(on: bool) -> WorldParams {
    let mut p = params::defaults(); (p.gw, p.gh, p.tect.seed, p.map_width_km, p.sea_level) = (2048, 1311, 24601, 800.0, 0.42);
    let k = [0.15, 0.90, 0.80, 0.30, 0.50];
    p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] }; cartalith_engine::apply_world_structure_derivation(&mut p);
    p.tect.planet_window = false; arm(&mut p, on); p
}
fn nb(i: usize, gw: usize, gh: usize, wrap: bool) -> Vec<usize> {
    let (x, y) = (i % gw, i / gw); let mut v = vec![];
    if x > 0 { v.push(i - 1) } else if wrap { v.push(i + gw - 1) } if x + 1 < gw { v.push(i + 1) } else if wrap { v.push(i + 1 - gw) } if y > 0 { v.push(i - gw) } if y + 1 < gh { v.push(i + gw) } v
}
fn living(e: &PlacedEdifice) -> bool { e.kind.is_some_and(|k| !matches!(k, EdificeKind::Dome | EdificeKind::Maar | EdificeKind::Supervolcano | EdificeKind::FloodBasalt)) && activity(e) == Activity::Active }

/// The candidates: how far from its centre, in radii, the step holds a living volcano's ground to be crater.
const ZONES: [(&str, fn(&PlacedEdifice, f64) -> f64); 4] = [
    ("summit zone (before the mend)", |e, _| summit_zone_t(e).unwrap_or(0.0)),
    ("rim x 1.25", |e, _| zones(e).map_or(0.0, |z| z.1 * 1.25)),
    ("rim x 1.25 or the cell of the vent (the mend, with the height limit)", |e, _| zones(e).map_or(0.0, |z| (z.1 * 1.25).max(std::f64::consts::FRAC_1_SQRT_2 / e.r))),
    ("rim", |e, _| zones(e).map_or(0.0, |z| z.1)),
];
/// FNV-1a 64 over the bits of a grid.
fn fnv(h: u64, v: &[f32]) -> u64 { v.iter().fold(h, |h, x| (h ^ u64::from(x.to_bits())).wrapping_mul(0x0100_0000_01b3)) }

#[test]
#[ignore]
fn dry() {
    let only = std::env::var("V_SEEDS").unwrap_or_default();
    let mut all: Vec<(String, WorldParams)> = vec![];
    for on in [false, true] {
        let a = if on { "on" } else { "off" };
        if only.is_empty() || only.contains("test") { all.push((format!("test-24601 {a}"), test_world(on))); }
        for w in W.iter().filter(|w| only.is_empty() || only.split(',').any(|s| s == w.0.to_string())) { all.push((format!("{} {a}", w.0), world(w, on))); }
    }
    let mended = std::env::var_os("V_BEFORE").is_none();
    // V_NOSTEP: what the finished map shows without the step, rivers and all: which worlds can tell that the step works.
    if std::env::var_os("V_NOSTEP").is_some() {
        for (tag, p) in all.iter().filter(|a| a.0.ends_with(" on")) { for peak in [true, false] {
            let mut q = p.clone(); (q.volc.dry_active_craters, q.peak_earth) = (false, peak);
            let ws = generate_terrain(&q); let vt = ws.volcanoes.as_ref().map_or(&[][..], |v| &v[..]); let idx = VolcanoIndex::new(vt, q.gw, q.gh);
            let c = render::water_bodies_floored(&ws.field, &ws.rainfall, q.gw, q.gh, ws.sea_level, q.world, None).classification;
            let n = (0..c.len()).filter(|&i| c[i] == 2 && idx.winner_at((i % q.gw) as f64, (i / q.gw) as f64).is_some_and(|h| living(h.edifice) && h.t < cartalith_terrain::volcano_attr::crater_t(h.edifice).unwrap_or(0.0))).count();
            println!("\nN|{tag}|peak_earth {peak}|living {}|{n} lake cells in living craters", vt.iter().filter(|e| living(e)).count());
        } }
        return;
    }
    for (tag, p) in all {
        *V_POOL.lock().unwrap() = None;
        let ws = generate_terrain(&p); let (gw, gh, n) = (p.gw, p.gh, p.gw * p.gh); let u = p.peak_m / (1.0 - ws.sea_level);
        // The finished world, for the comparison of two builds.
        println!("\nH|{tag}|{:016x}", [&ws.field[..], &ws.rainfall, &ws.temperature, &ws.flow_discharge, &ws.volcanic_field, &ws.resistance_field].iter().fold(fnv(0xcbf2_9ce4_8422_2325, &[ws.sea_level as f32]), |h, v| fnv(h, v)));
        if std::env::var_os("V_HASH").is_some() { continue; }
        let seen = V_POOL.lock().unwrap().take();
        let Some((before, filled, wet_sea, wrap, eds, after)) = seen else { println!("\nW|{tag}|no living volcano"); continue };
        let idx = VolcanoIndex::round(&eds, gw, gh, |_| wrap); let margin = (DRY_FLOOR_SHARE * CLASSIFIER_LAKE_DEPTH) as f32; let sea = ws.sea_level;
        // A pool: joined cells with water of one level standing on them; how many of its cells lie outside the summit zone of a living volcano.
        let own = |i: usize| idx.winner_at((i % gw) as f64, (i / gw) as f64).filter(|h| living(h.edifice));
        let apply = |zone: fn(&PlacedEdifice, f64) -> f64| -> Vec<f32> { let mut f = before.clone(); for i in 0..n { let Some(h) = own(i) else { continue }; if h.t < zone(h.edifice, 0.0) { let fl = filled[i] - margin; if f[i] < fl && f64::from(f[i]) >= sea { f[i] = fl; } } } f };
        let lakes = |f: &[f32]| render::water_bodies_floored(f, &ws.rainfall, gw, gh, sea, p.world, None).classification;
        let raw = lakes(&before);
        let mut line = format!("\nW|{tag}|living {}", eds.iter().filter(|e| living(e)).count());
        for (k, (name, zone)) in ZONES.iter().enumerate() {
            let f = apply(*zone); if k == (if mended && p.volc.height_limit { 2 } else { 0 }) { assert!(f == after, "{tag}: the step does not do what this zone does"); }
            let c = lakes(&f); let mut t = [0usize; 6]; let mut most = 0f64;
            for i in 0..n { let up = f64::from(f[i] - before[i]) * u; let h = own(i);
                if up > 0.0 { t[0] += 1; let h = h.as_ref().unwrap(); let rim = zones(h.edifice).unwrap().1; t[1] += usize::from(h.t > rim * 1.25); most = most.max(up);
                    // A terrace: a raised cell that stands over 100 m above a cell of a lake beside it.
                    t[2] += usize::from(nb(i, gw, gh, p.world).iter().any(|&j| c[j] == 2 && f64::from(f[i] - f[j]) * u > 100.0)); }
                if c[i] == 2 && let Some(h) = &h { let rim = zones(h.edifice).unwrap().1; t[3] += usize::from(h.t < rim); t[4] += usize::from(h.t < rim * 1.25); t[5] += usize::from(h.t < summit_zone_t(h.edifice).unwrap()); } }
            line += &format!("|{name}: raised {} ({} beyond rim x 1.25), most {most:.0} m, terraces {}, lake cells in rim {} rim x 1.25 {} summit zone {}, differs from the step {}", t[0], t[1], t[2], t[3], t[4], t[5], f.iter().zip(&after).filter(|(a, b)| a.to_bits() != b.to_bits()).count());
        }
        // How much water the step keeps out: lake cells in living craters without it.
        let no = (0..n).filter(|&i| raw[i] == 2 && own(i).is_some_and(|h| h.t < ZONES[2].1(h.edifice, 0.0))).count();
        println!("{line}|without the step {no} lake cells in living craters");
        // Each cell raised as built, or a lake in a summit zone: whose, where, and the pool it belongs to.
        let mut told = vec![false; n];
        for i in 0..n { let Some(h) = own(i) else { continue }; let (e, z) = (h.edifice, zones(h.edifice).unwrap()); if h.t >= summit_zone_t(e).unwrap() || (after[i] == before[i] && raw[i] != 2) || told[i] { continue; }
            // The pool: from here over joined cells whose pool level stands over their ground.
            let mut q = vec![i]; let mut pool = vec![]; let mut in_pool = std::collections::HashSet::from([i]);
            while let Some(j) = q.pop() { pool.push(j); for k in nb(j, gw, gh, p.world) { if !in_pool.contains(&k) && !wet_sea[k] && filled[k] > before[k] && (filled[k] - filled[i]).abs() < 1e-6 { in_pool.insert(k); q.push(k); } } }
            let (mut tin, mut raised, mut under) = ([0usize; 4], 0, 0); let mut tmax = 0f64;
            for &j in &pool { told[j] = true; under += usize::from(f64::from(before[j]) < sea); raised += usize::from(after[j] != before[j]); let at = own(j).filter(|g| g.index == h.index).map(|g| g.t); if let Some(t) = at { tmax = tmax.max(t); } tin[match at { Some(t) if t < z.1 => 0, Some(t) if t < z.1 * 1.25 => 1, Some(t) if t < summit_zone_t(e).unwrap() => 2, _ => 3 }] += 1; }
            println!("\nP|{tag}|volcano {} {:?} radius {:.1} cells, rim {:.3} ({:.2} cells)|pool of {} cells at {:.0} m, deepest {:.0} m, {} under the sea level|in the rim {}, to rim x 1.25 {}, to the summit zone {}, outside {}|raised {raised}|ground at its centre {:.0} m", h.index, e.kind.unwrap(), e.r, z.1, z.1 * e.r, pool.len(), (f64::from(filled[i]) - sea) * u, pool.iter().map(|&j| (f64::from(before[j]) - sea) * u).fold(f64::MAX, f64::min), under, tin[0], tin[1], tin[2], tin[3], (f64::from(before[(e.cy.round() as usize).min(gh - 1) * gw + (e.cx.round().max(0.0) as usize).min(gw - 1)]) - sea) * u); }
    }
}
