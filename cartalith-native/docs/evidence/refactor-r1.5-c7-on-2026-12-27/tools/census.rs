//! C-7 on: why a gate moves or stands still. For every world a gate reads: the volcanoes under 10 000 years that K7 lifts off (scoria cone, stratocone, shield), and the
//! land with the switch on beside the land with it off, in this same build. Scratch: `census.py` wires it into `cartalith-godot` for one run and takes it out again.
use cartalith_terrain::EdificeKind;
/// Prints one line a world; asserts that a world without such a volcano is the same to the bit, and one with it is not.
#[test]
#[ignore = "scratch"]
fn census() {
    let app = |seed: i32, km: f64, gw: usize| { let world = km > 40_000.0; let mut p = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, world)); p.world = world; p };
    let tile = |km: f64, gh: usize, plates: i32| { let mut p = crate::params::defaults(); (p.gw, p.gh, p.map_width_km, p.world) = (2048, gh, km, km > 40_000.0); p.tect.seed = 810_621; p.tect.plates = plates as _; cartalith_engine::resolve_peak(&mut p); p };
    let mut worlds = vec![("GT-bench, GT-world 12345 800".to_string(), app(12345, 800.0, 2048)), ("GT-bench planet 12345".into(), app(12345, 40_075.0, 2048)), ("GT-lod planet 810621".into(), tile(40_075.0, 1024, 36)),
        ("GT-lod region 810621".into(), tile(800.0, 1311, 14)), ("GT-export, GT-info 810621 at 384".into(), crate::gate_world::gate_world().p)];
    for seed in [12345, 314159, 404, 707, 24601] { for km in [800.0, 40_075.0] { let mut p = app(seed, km, crate::fh_r2_baseline::GW); cartalith_engine::resolve_peak(&mut p); worlds.push((format!("GT-base {seed} {km}"), p)); } }
    for (name, mut p) in worlds {
        p.use_gpu = false;
        assert!(p.volc.young_after_ice && p.causal_tail && p.tect.orogen_relief, "{name}: the switch acts");
        let on = cartalith_engine::generate_terrain(&p);
        p.volc.young_after_ice = false;
        let off = cartalith_engine::generate_terrain(&p);
        let culled = cartalith_terrain::cinder_floor_culled(p.map_width_km / p.gw as f64);
        let rows = off.volcanoes.as_ref().expect("a table");
        let young = rows.iter().filter(|e| e.years.is_some_and(|y| y < 10_000.0) && (matches!(e.kind, Some(EdificeKind::Strato | EdificeKind::Shield)) || e.kind == Some(EdificeKind::Cinder) && !culled)).count();
        let moved = on.field.iter().zip(off.field.iter()).filter(|(a, b)| a != b).count();
        println!("CENSUS {name}: {} volcanoes, {young} of them young; {moved} of {} cells have another height", rows.len(), on.field.len());
        assert_eq!(young > 0, moved > 0, "{name}");
    }
}
