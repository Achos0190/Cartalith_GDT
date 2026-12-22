//! C-6b (`crater.own_age`, CO-4 and CO-10) through whole worlds: that the engine hands the craters the ground they strike, the
//! metres they are deep in and the levelling they must survive. The rule itself is tested where it lives,
//! `cartalith_terrain::crater_age`.

use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::crater_age::fresh_depth_m;
use cartalith_terrain::PlacedCrater;

/// A 800 km Classic world of the app's land rules, small, with nothing after the levelling that moves land (no carve, no ice,
/// no volcano), so the finished map is the levelled one. No causal belt: the levelling runs at S12, after the craters.
fn settled(own_age: bool) -> WorldParams {
    let mut p = WorldParams::defaults(512, 328, 483920);
    (p.map_width_km, p.sea_level, p.peak_m, p.carve_rivers) = (800.0, 0.42, 6000.0, false);
    (p.hypsometry_earth, p.hypsometry_ii, p.hypsometry_il, p.hypsometry_ki) = (true, true, true, true);
    (p.tect.orogen_relief, p.tect.high_ceiling, p.volc.count) = (true, true, 0);
    (p.crater.physical_model, p.crater.own_age) = (true, own_age);
    p
}

/// The same world with no crater: the ground the craters are read against.
fn bare(p: &WorldParams) -> WorldState {
    let mut b = p.clone();
    b.crater.count = 0;
    generate_terrain(&b)
}

/// The craters `p` draws, by the engine's own placement (S9's arguments).
fn craters(p: &WorldParams) -> Vec<PlacedCrater> {
    let (seed, d_min) = (p.tect.seed as u32, cartalith_terrain::crater_min_diameter_km(p.map_width_km, p.gw));
    let area = p.map_width_km * p.map_width_km * p.gh as f64 / p.gw as f64;
    let n = cartalith_terrain::auto_crater_count(seed, p.crater.count, area, d_min, p.crater.surface_age_myr);
    cartalith_terrain::place_craters(p.gw, p.gh, seed, p.map_width_km, p.planet.g, n, true, d_min)
}

/// Protects: the switch ships off (OG-10), and D-2's test for it: with the physical crater model off, the parity path's
/// setting, it changes nothing at all.
#[test]
fn the_switch_is_off_and_inert_without_the_physical_model() {
    assert!(!WorldParams::defaults(64, 64, 1).crater.own_age);
    let mut p = settled(false);
    p.crater.physical_model = false;
    let off = generate_terrain(&p);
    p.crater.own_age = true;
    let on = generate_terrain(&p);
    assert!(off.field == on.field && off.impact_field == on.impact_field);
}

/// Protects, on a finished world: bar 5 (no crater is deeper than a brand-new one of its size), CO-10 (each crater standing
/// alone on land keeps the depth its age and setting leave it, within a tenth, although the ground under it was levelled), and that
/// a crater reads the belt it struck: where the belt weighs over a half its bowl is all but gone. The depths expected are computed
/// from the rule and the placement, not read back from the stamp. Three kinds of world, each with its own way to go wrong.
/// MUTATIONS, in `stages::relief`: the crater stage's `sea_for_scale` as `p.sea_level` (World Structure); the relief stage's belt weight kept
/// only with `hypsometry_earth` (not levelled); red.
#[test]
fn craters_keep_the_depth_the_rule_leaves_them_in_the_finished_map() {
    let levelled = settled(true);
    // No land levelling: the belt must still reach the craters.
    let mut plain = settled(true);
    (plain.hypsometry_earth, plain.hypsometry_ii, plain.hypsometry_il, plain.hypsometry_ki) = (false, false, false, false);
    // World Structure solves its own sea level, so the parameter's says nothing about how many metres the land is high: 0.05 here,
    // where the solve gives over 0.3.
    let mut structured = settled(true);
    // The Earth-like archetype of `stage_reference.rs`.
    structured.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
    structured.sea_level = 0.05;
    // The World Structure world is mostly sea: fewer craters stand on its land, none of them alone in a belt.
    for (what, p, least) in [("levelled", levelled, (8, 2)), ("not levelled", plain, (8, 2)), ("World Structure", structured, (5, 0))] {
        keep_their_depth(what, p, least);
    }
}

/// The checks of [`craters_keep_the_depth_the_rule_leaves_them_in_the_finished_map`] on the world `p`, which must have at least `least` craters
/// to check on quiet ground and in a belt.
fn keep_their_depth(what: &str, mut p: WorldParams, least: (usize, usize)) {
    // Young enough that the old craters still have a bowl to measure, and many of them.
    (p.crater.surface_age_myr, p.crater.count) = (20.0, 1500);
    let (on, bare) = (generate_terrain(&p), bare(&p));
    let belt = cartalith_engine::orogen_belt_weight(&p);
    let (m, cell_km) = (p.peak_m / (1.0 - on.sea_level), p.map_width_km / p.gw as f64);
    let all = craters(&p);
    let (mut quiet, mut mountain, mut lowered) = (0, 0, 0);
    for c in &all {
        let i = c.cy as usize * p.gw + c.cx as usize;
        // Alone: no other crater's rim reaches this one's floor.
        let alone = all.iter().filter(|o| (o.cx - c.cx).hypot(o.cy - c.cy) < 1.3 * o.rad_cells.max(1.5) + 1.0).count() == 1;
        let g = (f64::from(bare.field[i]) - bare.sea_level) * m;
        let d = 2.0 * c.rad_cells * cell_km;
        let deep = f64::from(bare.field[i] - on.field[i]) * m;
        assert!(!alone || deep <= fresh_depth_m(d), "{what}: {d:.1} km: {deep:.0} m, deeper than new");
        if !alone || g < 600.0 {
            continue; // at sea, or so low that the coast rule floors the bowl
        }
        let k = cartalith_terrain::crater_age::kept(d, c.age_draw * 20.0, f64::from(belt[i]), 0.5, 0.15);
        let want = fresh_depth_m(d) * (k.bowl - 0.2 * k.rim);
        assert!((deep - want).abs() <= 0.1 * want + 8.0, "{what}: {d:.1} km, belt {:.2}: {deep:.0} m deep, the rule leaves {want:.0}", belt[i]);
        if belt[i] > 0.5 { mountain += 1 } else { quiet += 1 }
        lowered += usize::from(want > 40.0);
    }
    assert!(quiet >= least.0 && mountain >= least.1 && lowered >= least.0, "{what}: too few craters to say anything: {quiet} quiet, {mountain} belt, {lowered} deep");
}
