//! **The land fits at the date line** (`WorldParams::seam_fit`, LC-32; owner Ruling LC item 32) through whole worlds: that the engine asks
//! every pass that used to stop at the map's edge to see across it on a planet, and never on a regional map. The rules are tested where they
//! live, `cartalith_terrain::seam_tests`. The worlds are the reference's (`WorldParams::defaults`) with the port's stages the switch reaches
//! switched on, small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams, WorldState};

const GW: usize = 256;
const GH: usize = 128;

/// A world `km` round (or wide) with nothing after the stamps that moves land: no rivers, no ice.
fn world(seed: i32, km: f64, planet: bool, fit: bool) -> WorldParams {
    let mut p = WorldParams::defaults(GW, GH, seed);
    (p.map_width_km, p.world, p.seam_fit, p.carve_rivers) = (km, planet, fit, false);
    (p.volc.count, p.crater.count) = (0, 0);
    p
}

/// Column `x` against the next one round the planet, for every column: the mean step of `f`. The last is the date line.
fn steps(f: &[f32]) -> Vec<f64> {
    (0..GW).map(|x| (0..GH).map(|y| f64::from((f[y * GW + x] - f[y * GW + (x + 1) % GW]).abs())).sum::<f64>() / GH as f64).collect()
}

/// How many columns step more than the date line does.
fn steeper(f: &[f32]) -> usize {
    let s = steps(f);
    s[..GW - 1].iter().filter(|&&q| q > s[GW - 1]).count()
}

/// Protects: the switch ships off here (D-2: JS goldens run these passes on wrapped worlds), and a regional map never reads it: with
/// volcanoes, craters and the old kinds on, every field is the same bit for bit.
/// MUTATION: `world && p.seam_fit` as `p.seam_fit` in `volcanism`, `craters`, `old_volcano_kinds` or `age`.
#[test]
fn a_regional_map_does_not_change() {
    assert!(!WorldParams::defaults(64, 64, 1).seam_fit);
    let made = |seed, fit| {
        let mut p = world(seed, 300.0, false, fit);
        (p.volc.count, p.crater.count, p.geology_model) = (40, 200, true);
        (p.volc.edifice_model, p.volc.morphometry, p.volc.kind_caldera, p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (true, true, true, true, true);
        generate_terrain(&p)
    };
    for seed in 1..5 {
        let (a, b): (WorldState, WorldState) = (made(seed, false), made(seed, true));
        assert!(a.field == b.field && a.age_field == b.age_field && a.resistance_field == b.resistance_field);
        assert!(a.volcanic_field == b.volcanic_field && a.impact_field == b.impact_field);
        assert!(a.volcanic_field.iter().any(|&v| v > 0.0) && a.impact_field.iter().any(|&v| v > 0.0), "premise: something was stamped");
    }
}

/// Protects: on six planets the land and the crust's age step no more at the date line than elsewhere: at least 30 of the 255 other
/// columns step more (34 to 246 did when this was written). Without the switch no other column of the age does, and at most 19 of the
/// land (the control): the misfit the owner saw.
/// MUTATIONS: `false` for the switch in `substrate::age` or `substrate::heterogeneity`.
#[test]
fn the_land_fits_at_the_date_line() {
    for seed in [12345, 810_621, 2718, 60606, 5150, 777] {
        let made = |fit| {
            let w = generate_terrain(&world(seed, 40_075.0, true, fit));
            (steeper(&w.field), steeper(&w.age_field))
        };
        let (old, new) = (made(false), made(true));
        assert!(new.0 >= 30 && new.1 >= 30, "seed {seed}: {new:?} columns step more");
        assert!(old.0 < 20 && old.1 == 0, "seed {seed}: the control, {old:?}");
    }
}

/// Protects: the roughness of the land on a map marked as a whole world but only 60 km round, where its noise makes 8.3 turns of a
/// five-turn pattern. The crust's own noise is off, so nothing else can show. MUTATION: `seam: false` in `substrate::height_params`.
#[test]
fn a_tiny_planet_fits_too() {
    let made = |fit| {
        let mut p = world(4242, 60.0, true, fit);
        p.tect.hetero = 0.0;
        steeper(&generate_terrain(&p).field)
    };
    let (old, new) = (made(false), made(true));
    assert!(new >= 30 && old < 20, "{old} and {new} columns step more");
}

/// Protects: a volcano, a crater and a supervolcano at the date line of a real world are stamped on both sides. Over 48 small
/// planets the switch adds marked cells beside the line and takes none away; the supervolcano's own marks are those a world with
/// it has and the same world without it has not. MUTATIONS: `false` for the wrap in `volcanism`, `craters` or `old_volcano_kinds`.
#[test]
fn volcanoes_and_craters_at_the_date_line_are_whole() {
    let mut added = [0usize; 2];
    let mut both_sides = 0;
    for seed in 0..48 {
        let made = |fit: bool, rare: bool| {
            let mut p = world(seed, 800.0, true, fit);
            (p.volc.count, p.crater.count, p.geology_model) = (20, 60, true);
            (p.volc.edifice_model, p.volc.morphometry, p.volc.kind_supervolcano, p.volc.kinds_force_rare) = (true, true, rare, rare);
            generate_terrain(&p)
        };
        let (off, on, rare) = (made(false, false), made(true, false), made(true, true));
        for (n, (a, b)) in added.iter_mut().zip([(off.volcanic_field.as_slice(), on.volcanic_field.as_slice()), (off.impact_field.as_slice(), on.impact_field.as_slice())]) {
            assert!(a.iter().zip(b).all(|(a, b)| b >= a), "seed {seed}: a mark was lost");
            *n += a.iter().zip(b).filter(|(a, b)| **a == 0.0 && **b > 0.0).count();
        }
        let more = |x: std::ops::Range<usize>| (0..GW * GH).any(|i| x.contains(&(i % GW)) && rare.volcanic_field[i] > on.volcanic_field[i]);
        both_sides += usize::from(more(0..4) && more(GW - 4..GW));
    }
    assert!(added.iter().all(|&n| n > 0), "volcano and crater cells across the line: {added:?}");
    assert!(both_sides > 0, "no supervolcano crossed the line: the fixture proves nothing");
}
