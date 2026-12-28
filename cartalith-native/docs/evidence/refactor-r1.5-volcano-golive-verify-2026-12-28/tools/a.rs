//! Point 4 once more, on the tree before the mend and on the tree after it: why some lake cells in a rim are not acid, and where the colour steps.
include!("rows2.rs");
use cartalith_terrain::{volcano_attr::zones, EdificeKind, PlacedEdifice};
fn far(e: &PlacedEdifice, x: f64, y: f64, gw: usize, wrap: bool) -> f64 { let d = x - e.cx; let d = if wrap { d - gw as f64 * (d / gw as f64).round() } else { d }; (d * d + (y - e.cy).powi(2)).sqrt() }
#[test]
#[ignore]
fn acid() {
    let (mut inn, mut acid, mut out, mut fade) = (0, 0, 0, 0); let mut why = std::collections::BTreeMap::<String, usize>::new(); let (mut same, mut cross, mut pairs) = ((0f64, 0), (0f64, 0), 0); let mut worlds = std::collections::BTreeSet::new(); let mut lake_worlds = std::collections::BTreeSet::new();
    for (_, w) in rows() { let p = world(&w, false); let ws = generate_terrain(&p); let (gw, gh, n, km) = (p.gw, p.gh, p.gw * p.gh, p.map_width_km / p.gw as f64); let wb = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification; let vt = ws.volcanoes.as_ref().map_or(vec![], |v| v.to_vec());
        let mut a = render::TerrainAppearance::for_tier(render::QualityTier::Quality).with_look(render::LOOK_SATELLITE); a.npr.peak_m = p.peak_m; a.npr.lava_course = p.volc.lava_course; a.npr.sea_floor = ws.sea_floor_settled;
        let idx = render::volcano_index_for(&vt, &ws.field, gw, gh, ws.sea_level, Some(p.map_width_km), &a, p.world.then_some(&ws.volcanic_field[..])); let base = render::lake_color_depth(&a, render::lake_depth_for(&a, None), 0.5, 0.5, 1.0);
        let col = |x: f64, y: f64| render::volcano_look::crater_lake(&idx, x, y, km, km, base, 1.0); let dist = |a: (f64, f64, f64), b: (f64, f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)).sqrt();
        let hot: Vec<_> = vt.iter().filter(|e| e.years.is_some_and(|y| y < 500_000.0) && zones(e).is_some() && matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield | EdificeKind::Cinder))).collect();
        for i in (0..n).filter(|&i| wb[i] == 2) { let (x, y) = ((i % gw) as f64, (i / gw) as f64); let q = hot.iter().map(|e| far(e, x, y, gw, p.world) / (zones(e).unwrap().1 * e.r).max(0.7072 / 1.25)).fold(f64::MAX, f64::min); let c = col(x, y); let t = dist(c, base);
            if q <= 1.0 { inn += 1; if t > 1.0 { acid += 1; lake_worlds.insert(w.0); } else { let s = idx.winner_at(x, y).map_or("no volcano owns the cell".into(), |h| { let e = h.edifice; format!("the cell belongs to another: {:?}, {}, {}", e.kind.unwrap(), if e.years.unwrap_or(1e9) < 500_000.0 { "living or dormant" } else { "extinct" }, if h.t <= zones(e).unwrap().1 { "in its crater" } else { "on its flank" }) }); *why.entry(s).or_default() += 1; } }
            else if t > 0.0 { if q <= 1.2501 { fade += 1; } else { out += 1; worlds.insert(w.0); } }
            // Between a lake cell and the lake cell east of it, twenty steps of the colour: the greatest one, apart for where one volcano owns both ends of the step and where the owner changes.
            if i % gw + 1 < gw && wb[i + 1] == 2 && (t > 1.0 || dist(col(x + 1.0, y), base) > 1.0) { pairs += 1; let mut l = (c, idx.winner_at(x, y).map(|h| h.index)); for k in 1..=20 { let q = x + k as f64 / 20.0; let m = (col(q, y), idx.winner_at(q, y).map(|h| h.index)); let d: f64 = dist(m.0, l.0); let s = if m.1 == l.1 { &mut same } else { &mut cross }; s.0 = s.0.max(d); s.1 += usize::from(d > 40.0); l = m; } } } }
    println!("\nA|lake cells in a rim {inn}, acid {acid} on {} worlds; in the quarter beyond, tinted {fade}; farther out, tinted {out} on {} worlds|not acid in a rim: {why:?}\nA|pairs of lake cells looked at {pairs}; greatest step in a twentieth of a cell where one volcano owns both ends {:.1} ({} over 40), where the owner changes {:.1} ({} over 40), of 441", lake_worlds.len(), worlds.len(), same.0, same.1, cross.0, cross.1);
}
