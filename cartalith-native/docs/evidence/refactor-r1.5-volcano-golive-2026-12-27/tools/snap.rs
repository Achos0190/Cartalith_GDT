//! Where the ground of a living volcano's crater goes, stage by stage (seeds 62041 and 62328 of the check). `snap_wire.py` puts it into cartalith-godot's library tests.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldStructureParams};
use cartalith_terrain::{edifice_pits::V_SNAP, volcano_attr::{activity, crater_t, summit_zone_t, zones, Activity, VolcanoIndex}, EdificeKind, PlacedEdifice};
fn world(seed: i32, km: f64, arch: &str, today: bool) -> WorldParams {
    let mut p = with_call_args(params::defaults(), seed, km, 1024, reference_grid_h(1024, false));
    (p.world, p.use_gpu) = (false, false);
    let (_, k) = ARCHETYPES.iter().find(|a| a.0 == arch).unwrap();
    p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
    cartalith_engine::apply_world_structure_derivation(&mut p);
    if today { (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (false, false, false, false); }
    cartalith_engine::resolve_peak(&mut p); p
}
#[test]
#[ignore]
fn snap() {
    for (seed, km, vs) in [(62041, 400.0, vec![7usize]), (62328, 400.0, vec![20, 27])] { for today in [true, false] {
        let p = world(seed, km, "volcanic", today); *V_SNAP.lock().unwrap() = Some(vec![]);
        let ws = generate_terrain(&p); let snaps = V_SNAP.lock().unwrap().take().unwrap(); let (gw, gh) = (p.gw, p.gh); let u = p.peak_m / (1.0 - ws.sea_level); let m = |v: f32| (f64::from(v) - ws.sea_level) * u;
        let vt = ws.volcanoes.as_ref().unwrap(); println!("\n== {seed} today {today} peak {:.0} sea {:.3} volcanoes {}", p.peak_m, ws.sea_level, vt.len());
        for &v in &vs { let e = &vt[v]; let (rim, fl) = (zones(e).unwrap().1, zones(e).unwrap());
            println!("volcano {v} {:?} {:.0} years r {:.2} h {:.0} m age {:.3} crater {:?} zones {:?} crater_t {:.4} summit_t {:.4} at {:.1},{:.1}", e.kind, e.years.unwrap_or(-1.0), e.r, e.h * u, e.age, e.crater, fl, crater_t(e).unwrap(), summit_zone_t(e).unwrap(), e.cx, e.cy); let _ = rim;
            for (k, o) in vt.iter().enumerate() { let d = (o.cx - e.cx).hypot(o.cy - e.cy); if k != v && d < o.r + e.r * 0.3 { println!("   overlaps {k} {:?} {:.0} years r {:.2} h {:.0} m crater {:?} at distance {:.1} ({:.2} of its radius)", o.kind, o.years.unwrap_or(-1.0), o.r, o.h * u, o.crater, d, d / o.r); } }
            let ct = crater_t(e).unwrap() * e.r;
            for (name, f) in &snaps {
                let g = |lo: f64, hi: f64| { let mut s = (f64::MAX, f64::MIN); for y in 0..gh { for x in 0..gw { let d = (x as f64 - e.cx).hypot(y as f64 - e.cy); if d >= lo && d < hi { let h = m(f[y * gw + x]); s = (s.0.min(h), s.1.max(h)); } } } format!("{:>6.0} {:>6.0}", s.0, s.1) };
                println!("   {name:<16} vent {:>6.0}  crater {}  to 2 cells beyond {}  0.4r {}  foot 0.9-1.1r {}", m(f[e.cy.round() as usize * gw + e.cx.round() as usize]), g(0.0, ct), g(ct, ct + 2.0), g(ct + 2.0, (0.4 * e.r).max(ct + 3.0)), g(0.9 * e.r, 1.1 * e.r + 1.0));
            }
            // The finished ground round the vent, and its lakes.
            let c = render::water_bodies_floored(&ws.field, &ws.rainfall, gw, gh, ws.sea_level, p.world, None).classification; let (cx, cy) = (e.cx.round() as usize, e.cy.round() as usize);
            for y in cy.saturating_sub(7)..(cy + 8).min(gh) { println!("   {}", (cx.saturating_sub(9)..(cx + 10).min(gw)).map(|x| { let i = y * gw + x; let d = (x as f64 - e.cx).hypot(y as f64 - e.cy); format!("{:>5.0}{}{}", m(ws.field[i]), ["", "s", "L", "r"][c[i].min(3) as usize], if d < ct { "*" } else { " " }) }).collect::<Vec<_>>().join(" ")); }
        }
    } }
}
