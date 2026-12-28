// Shared by h.rs and r.rs: the checker's worlds for the recheck of e8619066b. C: the 50 of the first check. K: 50 that neither the first check nor the builder drew, weighted to where a
// living crater can be wet: small volcanic maps, arcs with twice the volcanoes, planets (some volcanoes stand over the date line), two of 2048 cells.
use super::*;
use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use std::sync::atomic::Ordering::SeqCst;
type Row = (i32, f64, bool, &'static str, usize, i32);
fn rows() -> Vec<(char, Row)> {
    let mut v = vec![];
    for i in 0..14 { v.push(('C', (61_000 + 37 * i, [300.0, 500.0, 800.0, 800.0, 1200.0, 2000.0, 3000.0][i as usize % 7], false, "classic", 1024, 0))); }
    for i in 0..14 { v.push(('C', (62_000 + 41 * i, [250.0, 400.0, 600.0, 800.0, 1000.0, 1500.0, 2500.0][i as usize % 7], false, "volcanic", 1024, 0))); }
    for i in 0..10 { v.push(('C', (63_000 + 43 * i, [500.0, 800.0, 1400.0][i as usize % 3], false, ["archipelago", "rift", "earth", "supercontinent"][i as usize % 4], 1024, 0))); }
    for i in 0..8 { v.push(('C', (64_000 + 47 * i, [40_075.0, 20_000.0, 10_000.0, 5_000.0][i as usize % 4], true, ["volcanic", "earth", "classic", "archipelago"][(i / 2) as usize % 4], 1024, 0))); }
    for i in 0..4 { v.push(('C', (65_000 + 53 * i, 800.0, false, ["volcanic", "archipelago"][i as usize % 2], 2048, 0))); }
    for i in 0..24 { v.push(('K', (81_000 + 59 * i, [400.0, 450.0, 500.0, 600.0, 700.0, 800.0][i as usize % 6], false, "volcanic", 1024, 0))); }
    for i in 0..8 { v.push(('K', (83_000 + 61 * i, [400.0, 500.0, 600.0, 800.0][i as usize % 4], false, "volcanic", 1024, 100))); }
    for i in 0..6 { v.push(('K', (84_000 + 67 * i, [400.0, 600.0, 800.0][i as usize % 3], false, "archipelago", 1024, 0))); }
    for i in 0..2 { v.push(('K', (85_000 + 71 * i, 500.0, false, "rift", 1024, 60))); }
    for i in 0..8 { v.push(('K', (86_000 + 73 * i, [3_000.0, 5_000.0, 10_000.0, 40_075.0][i as usize % 4], true, ["volcanic", "archipelago"][i as usize / 4], 1024, 100))); }
    for i in 0..2 { v.push(('K', (87_000 + 79 * i, [450.0, 700.0][i as usize], false, "volcanic", 2048, 0))); }
    // D: small planets of 512 cells, many volcanoes, so that living ones do stand over the date line.
    for i in 0..48 { v.push(('D', (88_000 + 83 * i, [1_200.0, 1_500.0, 2_000.0][i as usize % 3], true, ["volcanic", "archipelago"][i as usize % 2], 512, 100))); }
    // The builder's map whose land grew by 4 %.
    v.push(('B', (71_549, 300.0, false, "volcanic", 1024, 0)));
    let (only, set) = (std::env::var("V_SEEDS").unwrap_or_default(), std::env::var("V_SET").unwrap_or("CK".into()));
    v.retain(|w| if only.is_empty() { set.contains(w.0) } else { only.split(',').any(|s| s == w.1.0.to_string()) });
    let part: Vec<usize> = std::env::var("V_PART").unwrap_or("0,1".into()).split(',').map(|s| s.parse().unwrap()).collect();
    v.into_iter().enumerate().filter(|(i, _)| i % part[1] == part[0]).map(|(_, w)| w).collect()
}
fn world(w: &Row, today: bool) -> WorldParams {
    let mut p = with_call_args(params::defaults(), w.0, w.1, w.4, reference_grid_h(w.4, w.2));
    (p.world, p.use_gpu) = (w.2, false);
    if let Some((_, k)) = ARCHETYPES.iter().find(|a| a.0 == w.3) {
        p.world_structure = WorldStructureParams { enabled: true, continentality: k[0], fragmentation: k[1], tectonic_energy: k[2], ocean_depth: k[3], hotspot_density: k[4] };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    } else { assert_eq!(w.3, "classic"); p.world_structure.enabled = false; }
    if w.5 > 0 { p.volc.count = w.5; }
    if today { (p.volc.lava_course, p.volc.height_limit, p.civ.crater_keep_out, p.sea_floor_earth) = (false, false, false, false); }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn fold<'a>(it: impl Iterator<Item = u64> + 'a) -> u64 { it.fold(0xcbf2_9ce4_8422_2325, |h, v| (h ^ v).wrapping_mul(0x0000_0100_0000_01b3)) }
/// One number for what a world is: the land, rain, warmth, discharge, volcano mark, stream order, receivers, and the volcano rows.
fn print_of(ws: &WorldState) -> u64 {
    let f = |v: &[f32]| fold(v.iter().map(|x| u64::from(x.to_bits())));
    let mut parts = vec![f(&ws.field), f(&ws.rainfall), f(&ws.temperature), f(&ws.flow_discharge), f(&ws.volcanic_field), ws.sea_level.to_bits()];
    if let Some(c) = &ws.channels { parts.push(fold(c.chan.iter().map(|&x| u64::from(x)))); parts.push(fold(c.recv.iter().map(|&x| x as u64))); }
    parts.extend(ws.volcanoes.iter().flat_map(|v| v.iter()).flat_map(|e| [e.cx.to_bits(), e.cy.to_bits(), e.r.to_bits(), e.h.to_bits(), e.years.unwrap_or(-1.0).to_bits()]));
    fold(parts.into_iter())
}
