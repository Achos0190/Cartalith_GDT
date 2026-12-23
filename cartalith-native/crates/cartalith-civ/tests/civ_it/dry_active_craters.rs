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
        let r = dry_active_craters(GW, GH, false, false, &mut f, SEA, None, &eds);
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
    dry_active_craters(GW, GH, false, false, &mut f, SEA, None, &eds);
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

/// Protects: the gate: with no active edifice the step changes nothing (and
/// costs no flood), and an edifice with no morphology is never treated as
/// active.
#[test]
fn no_active_edifice_means_no_change() {
    let (mut f, mut eds) = world(1_000.0);
    eds[0].years = Some(500.0);
    let f0 = f.clone();
    assert_eq!(dry_active_craters(GW, GH, false, false, &mut f, SEA, None, &eds).cells, 0);
    assert_eq!(f, f0);
    eds[0].years = Some(10.0);
    eds[0].kind = None;
    assert_eq!(dry_active_craters(GW, GH, false, false, &mut f, SEA, None, &eds).cells, 0);
    assert_eq!(f, f0);
}
