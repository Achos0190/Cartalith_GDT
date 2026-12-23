//! **The land fits at the date line** (`WorldParams::seam_fit`, LC-32; owner Ruling LC item 32) through whole worlds: that the engine asks
//! every pass that used to stop at the map's edge to see across it on a planet, and never on a regional map. The rules are tested where they
//! live, `cartalith_terrain::seam_tests`. The worlds are the reference's (`WorldParams::defaults`) with the port's stages the switch reaches
//! switched on, small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams};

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
