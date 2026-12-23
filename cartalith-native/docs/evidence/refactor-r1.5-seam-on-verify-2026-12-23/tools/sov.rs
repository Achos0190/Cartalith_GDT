//! The switch-on's short check: my own module, wired into `cartalith-godot`'s tests by `wire.py` for scratch builds only.
#![allow(dead_code)]
use cartalith_engine::{WorldParams, WorldState};
fn world(n: usize, planet: bool) -> WorldParams {
    let gw = 1024;
    let mut p = crate::with_call_args(crate::params::defaults(), 920_011 + 5_009 * n as i32, if planet { 40_075.0 } else { [300.0, 800.0, 1600.0][n % 3] }, gw, if planet { gw / 2 } else { crate::reference_grid_h(gw, false) });
    (p.world, p.use_gpu) = (planet, false);
    let names: Vec<&str> = crate::ARCHETYPES.iter().map(|(n, _)| *n).collect();
    if n % 2 == 1 { p.world_structure = crate::archetype_knobs_str(names[n % names.len()]).expect("archetype"); cartalith_engine::apply_world_structure_derivation(&mut p); }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn bits(v: &[f32]) -> Vec<u32> { v.iter().map(|v| v.to_bits()).collect() }
fn same(a: &WorldState, b: &WorldState) -> String {
    let mut bad = Vec::new();
    for (n, x, y) in [("land", &a.field[..], &b.field[..]), ("age", &a.age_field, &b.age_field), ("resistance", &a.resistance_field, &b.resistance_field), ("crust", &a.crust_field, &b.crust_field), ("volcanic marks", &a.volcanic_field, &b.volcanic_field), ("rain", &a.rainfall, &b.rainfall), ("temperature", &a.temperature, &b.temperature), ("water", &a.flow_discharge, &b.flow_discharge)] {
        if bits(x) != bits(y) { bad.push(n) }
    }
    if a.volcanoes != b.volcanoes { bad.push("volcano table") }
    if bad.is_empty() { "the same".into() } else { format!("UNLIKE: {}", bad.join(", ")) }
}
/// **An old project opens as made and regenerates with the fixes**: a world made with both off, its settings saved as an app of before would (keys absent) or as one that says `false`.
#[test]
#[ignore = "a measurement"]
fn old_project() {
    for (n, planet) in [(0, true), (1, true), (2, true), (3, true), (4, false), (5, false), (7, false)] {
        let p = world(n, planet);
        let mut before = p.clone();
        (before.seam_fit, before.largest_sea_open) = (false, false);
        let made = cartalith_engine::generate_terrain(&before);
        let back = crate::project_bridge::save_and_reopen_for_tests(&before, &made, None);
        let ws = back.ws.expect("reopens");
        let q = back.params;
        let mut again = crate::with_call_args(q.clone(), p.tect.seed, p.map_width_km, p.gw, p.gh);
        (again.world, again.use_gpu) = (planet, false);
        let (fresh, regen) = (cartalith_engine::generate_terrain(&p), cartalith_engine::generate_terrain(&again));
        println!("OLD|{}|{n}|warnings {:?}|opened against made: {}|switches after opening {} {}|settings again {}|regenerated against a new world: {}|new against old land: {} cells", if planet { "planet" } else { "region" }, back.warnings, same(&made, &ws), q.seam_fit, q.largest_sea_open, if again == p { "equal a new world's" } else { "UNLIKE" }, same(&fresh, &regen), made.field.iter().zip(fresh.field.iter()).filter(|(a, b)| a != b).count());
    }
}
