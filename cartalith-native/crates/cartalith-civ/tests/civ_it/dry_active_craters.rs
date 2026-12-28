//! Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry crater;
//! a dormant or extinct one may hold a lake. The generation step
//! (`cartalith_terrain::edifice_pits::dry_active_craters`) is checked here
//! against the water-body classifier it has to satisfy
//! (`cartalith_civ::build_water_bodies`), which this crate owns.

use cartalith_terrain::edifice_pits::{dry_active_craters, CLASSIFIER_LAKE_DEPTH};
use cartalith_terrain::{EdificeKind, PlacedEdifice, VolcanicSetting};

/// Protects: the dry step's threshold is the classifier's own lake depth --
/// two crates, one number (the terrain crate cannot depend on this one).
/// Two independent definitions compared, not a constant against itself.
#[test]
fn the_dry_crater_threshold_is_the_classifiers_lake_depth() {
    assert_eq!(CLASSIFIER_LAKE_DEPTH, cartalith_civ::LAKE_DEPTH);
}

// Grid width of the fixture plain: 64 cells.
const GW: usize = 64;
// Grid height: 48 cells.
const GH: usize = 48;
// Sea level of the fixture, below the 0.5 plain, so the whole plain is land and only the pit depth decides lake or dry.
const SEA: f64 = 0.3;

/// A flat plain at 0.5 with two identical cones, each with a closed summit
/// pit 0.06 deep, and the edifice records that own them: `active` years for
/// the west cone, `other` years for the east one.
fn world(other_years: f64) -> (Vec<f32>, Vec<PlacedEdifice>) {
    let mut f = vec![0.5f32; GW * GH];
    let cones = [(18.0, 24.0), (46.0, 24.0)];
    for &(cx, cy) in &cones {
        for y in 0..GH {
            for x in 0..GW {
                let d = (x as f64 - cx).hypot(y as f64 - cy);
                let i = y * GW + x;
                if d < 10.0 {
                    // A cone 0.2 high with a pit inside 2.5 cells.
                    let h = 0.2 * (1.0 - d / 10.0);
                    let pit = if d < 2.5 { 0.06 * (1.0 - d / 2.5) + 0.03 } else { 0.0 };
                    f[i] = (0.5 + h - pit) as f32;
                }
            }
        }
    }
    let ed = |cx: f64, years: f64| PlacedEdifice {
        rift_bearing: None,
        setting: VolcanicSetting::Arc,
        cx,
        cy: 24.0,
        r: 10.0,
        h: 0.2,
        kind: Some(EdificeKind::Cinder),
        age: 0.0,
        years: Some(years),
        crater: None,
    };
    (f, vec![ed(18.0, 10.0), ed(46.0, other_years)])
}

/// Protects both sides of owner Ruling LC item 35's exception to Ruling DJ item 3: on ground that falls 120 m across the
/// caldera, a supervolcano at its youngest age (631 000 years) holds the lake the age-blind stamp gives it, and one of
/// 3.05 million years (seed 246371's), filled in with age, holds none by the classifier's own rule. The middle age keeps the
/// change gradual. MUTATION: `left` in `stamp_supervolcano` as 1.0 (the old one keeps its lake). That the young one is not
/// filled twice is `a_supervolcanos_rim_is_worn_and_its_filled_depth_is_not_counted_twice`'s, in the terrain crate.
#[test]
fn an_old_supervolcano_may_lose_its_lake_and_a_younger_one_keeps_it() {
    use cartalith_terrain::volcano_kinds::{stamp_supervolcano, SuperSite};
    const N: usize = 200;
    // Metres per unit at sea 0.42 and a 4 000 m peak, as the app's 800 km worlds.
    const MPU: f64 = 4000.0 / 0.58;
    let lake = |years: Option<f64>| {
        let s = SuperSite { cx: 100.0, cy: 100.0, a: 40.0, b: 21.2, angle: 0.0, by_rule: true, parent: None };
        let mut f: Vec<f32> = (0..N * N).map(|i| (0.6 + 1.5 * (i % N) as f64 / MPU) as f32).collect();
        let mut v = vec![0f32; N * N];
        stamp_supervolcano(&mut f, &mut v, N, N, &s, MPU, 2.0, false, years, false);
        let class = cartalith_civ::build_water_bodies(&f, N, N, 0.42, false, None).classification;
        class.iter().filter(|&&c| c == 2).count()
    };
    let (blind, young, middle, old) = (lake(None), lake(Some(631_000.0)), lake(Some(1.2e6)), lake(Some(3_050_406.0)));
    assert!(blind > 500, "the age-blind caldera holds no lake: {blind}");
    assert!(young as f64 > 0.8 * blind as f64, "at 631 000 years {young} of {blind}");
    assert!(middle < young && middle > 0, "at 1.2 million {middle}, against {young}");
    assert_eq!(old, 0, "at 3.05 million years");
}

/// Lake cells (class 2) within 4 cells of `(cx, 24)`.
fn lake_cells(class: &[u8], cx: f64) -> usize {
    (0..GW * GH).filter(|&i| class[i] == 2 && ((i % GW) as f64 - cx).hypot((i / GW) as f64 - 24.0) <= 4.0).count()
}

/// Protects: the rule on a world where both craters pool: before the step
/// each holds a lake; after it the ACTIVE crater holds no water cell while a
/// DORMANT (1 000 yr) or EXTINCT (1 Myr) twin keeps its lake. No cell is
/// lowered, nothing outside the active summit zone moves, and the raised
/// floor stays below the pool level (a shallow closed depression, never a
/// new spill).
#[test]
fn an_active_crater_is_dry_and_a_dormant_or_extinct_one_keeps_its_lake() {
    let rain = vec![1.0f32; GW * GH];
    for other in [1_000.0, 1_000_000.0] {
        let (mut f, eds) = world(other);
        let before = cartalith_civ::build_water_bodies(&f, GW, GH, SEA, false, Some(&rain));
        assert!(lake_cells(&before.classification, 18.0) > 0 && lake_cells(&before.classification, 46.0) > 0, "premise: both craters pool");
        let f0 = f.clone();
        let r = dry_active_craters(GW, GH, false, false, &mut f, SEA, None, false, &eds);
        assert_eq!(r.craters, 1, "one active crater dried");
        assert!(r.cells > 0);
        let after = cartalith_civ::build_water_bodies(&f, GW, GH, SEA, false, Some(&rain));
        assert_eq!(lake_cells(&after.classification, 18.0), 0, "the active crater holds water");
        assert_eq!(lake_cells(&after.classification, 46.0), lake_cells(&before.classification, 46.0), "the {other}-year crater lost its lake");
        let zone = cartalith_terrain::volcano_attr::summit_zone_t(&eds[0]).unwrap() * eds[0].r;
        for i in 0..GW * GH {
            assert!(f[i] >= f0[i], "cell {i} was lowered");
            if f[i] != f0[i] {
                let d = ((i % GW) as f64 - 18.0).hypot((i / GW) as f64 - 24.0);
                assert!(d < zone, "cell {i} outside the active summit zone moved");
                // A recess stays: the floor sits at least 0.4 x the
                // classifier's lake depth (0.004, a literal) under the pool
                // level, the lava-lake level below the spill point.
                assert!(after.fill_level[i] as f64 - f[i] as f64 >= 0.4 * 0.004, "cell {i} raised to its pool level ({} vs {})", f[i], after.fill_level[i]);
            }
        }
    }
}

/// Protects: the owner rule: a summit-zone cell that another edifice owns by
/// the stamp's rule (`volcano_attr::VolcanoIndex::winner_at`) is not raised
/// for the active one -- a dormant record centred 3 cells east of the active
/// crater wins the crater's eastern cells, and they keep their height.
#[test]
fn a_cell_another_edifice_owns_is_not_raised() {
    let (mut f, mut eds) = world(1_000.0);
    let mut other = eds[1];
    other.cx = 21.0;
    eds.push(other);
    let f0 = f.clone();
    dry_active_craters(GW, GH, false, false, &mut f, SEA, None, false, &eds);
    let idx = cartalith_terrain::volcano_attr::VolcanoIndex::new(&eds, GW, GH);
    let (mut kept, mut raised) = (0, 0);
    for i in 0..GW * GH {
        let (x, y) = ((i % GW) as f64, (i / GW) as f64);
        if (x - 18.0).hypot(y - 24.0) >= 2.5 {
            continue;
        }
        match idx.winner_at(x, y).map(|h| h.index) {
            Some(0) => raised += usize::from(f[i] > f0[i]),
            Some(_) => {
                assert_eq!(f[i], f0[i], "cell {i}, owned by another edifice, moved");
                kept += 1;
            }
            None => {}
        }
    }
    assert!(kept > 0 && raised > 0, "premise: the pit is split between two owners ({kept} kept, {raised} raised)");
}

/// Protects: a lake at the foot of a living volcano is no lake in its crater. The west cone is a stratocone here, rim at a tenth of its radius, and a lake 0.05 deep
/// laps on its slope at three tenths, inside the summit zone (0.4) and far from the rim. With `crater_only` the crater is dried and the lake and the slope under it keep
/// every bit; without it (a world made before the height limit) the slope is lifted into a terrace. And a crater smaller than a cell still is one: its vent's cell.
/// MUTATIONS: `if crater_only { crater_t(e)` as `if crater_only { summit_zone_t(e)`; in `crater_t`, `.max(...)` dropped.
#[test]
fn a_lake_at_the_foot_of_a_living_volcano_is_left_alone() {
    let (mut f, mut eds) = world(10.0);
    eds.truncate(1);
    eds[0] = PlacedEdifice { kind: Some(EdificeKind::Strato), crater: Some((0.05, 0.1)), ..eds[0].clone() };
    let at = |x: usize, y: usize| y * GW + x;
    // Only the vent's cell is a crater; the rest of the fixture's pit is filled up to the slope round it.
    for (x, y) in (15..22).flat_map(|x| (21..28).map(move |y| (x, y))) {
        f[at(x, y)] = (0.7 - 0.02 * (x as f64 - 18.0).hypot(y as f64 - 24.0)) as f32;
    }
    f[at(18, 24)] = 0.6;
    // The lake: a pool with a flat bed, against the slope on the east side and closed in by higher ground.
    for (x, y) in (20..32).flat_map(|x| (20..29).map(move |y| (x, y))) {
        let shore = x == 31 || y == 20 || y == 28;
        if shore { f[at(x, y)] = f[at(x, y)].max(0.62) } else if x >= 21 { f[at(x, y)] = 0.57 }
    }
    let rain = vec![1.0f32; GW * GH];
    let lakes = |f: &[f32]| cartalith_civ::build_water_bodies(f, GW, GH, SEA, false, Some(&rain)).classification;
    let was = lakes(&f);
    assert!(was[at(18, 24)] == 2 && was[at(21, 24)] == 2, "premise: the crater and the foot hold water");
    let mut old = f.clone();
    let mut new = f.clone();
    dry_active_craters(GW, GH, false, false, &mut old, SEA, None, false, &eds);
    dry_active_craters(GW, GH, false, false, &mut new, SEA, None, true, &eds);
    assert!(old[at(21, 24)] > f[at(21, 24)] + 0.04, "premise: the wide zone lifts the slope under the lake");
    let moved: Vec<usize> = (0..GW * GH).filter(|&i| new[i] != f[i]).collect();
    assert_eq!(moved, [at(18, 24)], "only the crater moves");
    let now = lakes(&new);
    assert!(now[at(18, 24)] == 0 && now[at(21, 24)] == 2, "the crater is dry and the lake is where it was");
    // Between four cells the vent is 0.7 cells from the nearest, the rim 0.3: the crater is those cells still.
    eds[0].r = 3.0;
    (eds[0].cx, eds[0].cy) = (17.51, 23.51);
    let mut small = f.clone();
    assert_eq!(dry_active_craters(GW, GH, false, false, &mut small, SEA, None, true, &eds).craters, 1);
    assert_eq!(lakes(&small)[at(18, 24)], 0, "a crater smaller than a cell");
}

/// Protects Ruling CX item 6 on a cone that hardly stands over the sea: its crater, whose floor lies under the sea while its rim keeps the sea out, is dried with `crater_only`, to a floor
/// over the sea and under the rim's lowest point, also where that point is less than the usual depth over the sea. A crater with a gap in its rim (the east cone) is the sea's and stays, and so
/// does a sunk floor without `crater_only`, in a world made before the height limit.
/// MUTATIONS, in `dry_active_craters`: `(crater_only || (field[i] as f64) >= sea_level)` without `crater_only ||`; `floor.max(over_sea.min(filled[i]))` as `floor`, and as `floor.max(over_sea)`; red.
#[test]
fn a_living_crater_closed_off_under_the_sea_is_dried_and_an_open_one_is_not() {
    let (mut f, eds) = world(10.0);
    let at = |x: usize, y: usize| y * GW + x;
    // The gap: from the east crater to the map's edge, as low as its floor.
    for x in 46..GW { f[at(x, 24)] = f[at(x, 24)].min(0.6) }
    let dry = |sea, only| {
        let mut g = f.clone();
        dry_active_craters(GW, GH, false, false, &mut g, sea, None, only, &eds);
        g
    };
    let rain = vec![1.0f32; GW * GH];
    let lakes = |f: &[f32], sea| cartalith_civ::build_water_bodies(f, GW, GH, sea, false, Some(&rain)).classification;
    // Under a sea that is lower than its floor the crater is dried to 0.002 under the lowest point of its rim, half the classifier's depth.
    let sill = f64::from(dry(0.55, true)[at(18, 24)]) + 0.002;
    for sea in [sill - 0.01, sill - 0.001] {
        let was = lakes(&f, sea);
        assert!(f64::from(f[at(18, 24)]) < sea - 0.01 && was[at(18, 24)] == 2, "premise: a closed crater under the sea");
        assert!(f64::from(f[at(46, 24)]) < sea - 0.01 && was[at(46, 24)] != 2, "premise: one the sea stands in");
        assert_eq!(dry(sea, false)[at(18, 24)], f[at(18, 24)], "without the height limit");
        let new = dry(sea, true);
        let now = lakes(&new, sea);
        for i in 0..GW * GH {
            if i % GW < 32 {
                assert!(now[i] != 2, "sea {sea}: water at {i}");
                assert!(new[i] == f[i] || f64::from(new[i]) > sea && f64::from(new[i]) < sill, "sea {sea}, cell {i}: {} under a rim of {sill}", new[i]);
            } else {
                assert_eq!(new[i], f[i], "sea {sea}, cell {i}: the open crater");
            }
        }
    }
}

/// Protects: the gate: with no active edifice the step changes nothing (and
/// costs no flood), and an edifice with no morphology is never treated as
/// active.
#[test]
fn no_active_edifice_means_no_change() {
    let (mut f, mut eds) = world(1_000.0);
    eds[0].years = Some(500.0);
    let f0 = f.clone();
    assert_eq!(dry_active_craters(GW, GH, false, false, &mut f, SEA, None, false, &eds).cells, 0);
    assert_eq!(f, f0);
    eds[0].years = Some(10.0);
    eds[0].kind = None;
    assert_eq!(dry_active_craters(GW, GH, false, false, &mut f, SEA, None, false, &eds).cells, 0);
    assert_eq!(f, f0);
}

/// Protects Ruling CX item 6 on three app worlds that broke it, volcanic maps 400 km wide: 62041 and 62328 (the check of 2026-12-28, 14 and 2 lake cells), where living cones stand in the
/// calderas of old stratocones that lie in one another, and 71183 (7 cells), where a crater's floor lies under the sea and its rim over it. No cell of a living crater is a lake, by the
/// classification the map draws. MUTATION, in `dry_active_craters`: `(crater_only || (field[i] as f64) >= sea_level)` without `crater_only ||`; red.
#[test]
fn living_craters_are_dry_on_app_worlds() {
    use cartalith_terrain::volcano_attr::{activity, crater_t, Activity, VolcanoIndex};
    for seed in [62041, 62328, 71183] {
        let mut p = crate::params::defaults();
        (p.gw, p.gh, p.tect.seed, p.map_width_km) = (1024, 655, seed, 400.0);
        // The New World card "volcanic" (`cartalith-godot`'s `ARCHETYPES`).
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 1.0, tectonic_energy: 0.9, ocean_depth: 0.8, hotspot_density: 1.0 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
        cartalith_engine::resolve_peak(&mut p);
        let ws = cartalith_engine::generate_terrain(&p);
        let lakes = cartalith_civ::build_water_bodies(&ws.field, p.gw, p.gh, ws.sea_level, false, Some(&ws.rainfall)).classification;
        let idx = VolcanoIndex::new(ws.volcanoes.as_deref().expect("the app records its volcanoes"), p.gw, p.gh);
        let crater: Vec<usize> = (0..p.gw * p.gh)
            .filter(|&i| idx.winner_at((i % p.gw) as f64, (i / p.gw) as f64).is_some_and(|h| activity(h.edifice) == Activity::Active && crater_t(h.edifice).is_some_and(|z| h.t < z)))
            .collect();
        assert!(crater.len() > 20, "premise: seed {seed} has living craters");
        assert_eq!(crater.iter().filter(|&&i| lakes[i] == 2).count(), 0, "seed {seed}: lake cells in living craters");
    }
}
