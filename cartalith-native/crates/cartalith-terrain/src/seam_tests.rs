//! **A planet has no first column** (LC-32, owner Ruling LC item 32; `WorldParams::seam_fit`): the passes that stopped at the map's edge
//! see across the date line when they are asked to, and only then. Where a pass reads fields, the same planet cut at another
//! column must give the same answer, moved along, bit for bit. Noise is laid out by the column, so it cannot be asked that;
//! there the step from the last to the first column is held against the other steps. Each test also runs the old behaviour, which must fail
//! it, or the fixture proves nothing.

use super::*;
use cartalith_rng::Mulberry32;

const GW: usize = 96;
const GH: usize = 48;

/// `v` cut at column `k`: column 0 of the result is column `k` of `v`.
fn cut<T: Copy>(v: &[T], k: usize) -> Vec<T> {
    (0..v.len()).map(|i| v[i / GW * GW + (i % GW + k) % GW]).collect()
}

/// The mean step from column `x` to the next one round the planet.
fn step(f: &[f32], x: usize) -> f64 {
    (0..GH).map(|y| (f64::from(f[y * GW + x]) - f64::from(f[y * GW + (x + 1) % GW])).abs()).sum::<f64>() / GH as f64
}

/// Protects: the crust's age on a planet does not depend on where the map is cut; 48 random sets of plate boundaries, few enough
/// that the nearest one often lies across the line. Its first control: without the wrap it does depend.
/// MUTATION: `wrap` as `false` in `build_age_field`'s call of `chamfer`.
#[test]
fn the_age_is_the_same_wherever_the_planet_is_cut() {
    let mut old = 0;
    for seed in 0..48 {
        let mut rng = Mulberry32::new(seed);
        let mut mask = vec![0u8; GW * GH];
        for _ in 0..6 {
            mask[(rng.next_f64() * (GW * GH) as f64) as usize] = 1;
        }
        let k = 1 + (rng.next_f64() * (GW - 1) as f64) as usize;
        let age = |m: &[u8], wrap| build_age_field(GW, GH, m, wrap);
        assert!(cut(&age(&mask, true), k) == age(&cut(&mask, k), true), "seed {seed}, cut at {k}");
        old += usize::from(cut(&age(&mask, false), k) != age(&cut(&mask, k), false));
    }
    assert_eq!(old, 48, "without the wrap the age depends on the cut");
}

/// Protects: noise whose cycle does not fit the map meets itself at the date line, for the crust's heterogeneity and for the
/// roughness of the land; seven eighths of the way round nothing changes; and noise that fits already is left alone, bit for bit.
/// The step at the line may be no larger than the largest of the others; without `seam` it is at least three times that.
/// MUTATIONS: `noise(x - gw)` as `noise(x)`; `joins` as `false` in either pass; `SEAM_BAND` as 0.25 (the untouched share).
#[test]
fn noise_meets_itself_at_the_date_line() {
    let flat = vec![0f32; GW * GH];
    let age = vec![1f32; GW * GH];
    // 40 075 km round: 1.5 cycles of a pattern that repeats every 2.
    let hetero = |seed: i32, seam| compute_heterogeneity(GW, GH, seed, 40_075.0, true, seam, &age, None, None);
    let land = |seed: i32, seam, nf| {
        let p = HeightParams { nf, seed, a: 0.0, b: 1.0, age_inf: 0.0, fwt: 0.0, hwt: 0.0, world: true, seam, ridged: true };
        compute_height(GW, GH, &flat, &flat, &flat, &flat, &flat, None, None, None, &p)
    };
    for (name, field) in [("heterogeneity", &hetero as &dyn Fn(i32, bool) -> Vec<f32>), ("roughness", &|s, w| land(s, w, 6.7))] {
        let mut ratio = [0f64; 2];
        for seed in 0..24 {
            for seam in [false, true] {
                let f = field(seed, seam);
                let most = (0..GW - 1).map(|x| step(&f, x)).fold(0.0, f64::max);
                ratio[usize::from(seam)] += step(&f, GW - 1) / most / 24.0;
                assert!(!seam || step(&f, GW - 1) <= most, "{name}, seed {seed}: the line steps more than any other column");
            }
        }
        assert!(ratio[0] > 3.0 * ratio[1], "{name}: {ratio:?}");
    }
    for seed in 0..24 {
        let (off, on) = (land(seed, false, 6.7), land(seed, true, 6.7));
        for i in 0..GW * GH {
            // 84 of 96 columns are seven eighths.
            assert!(i % GW > 84 || off[i] == on[i], "column {} moved", i % GW);
        }
        assert!(off != on && land(seed, false, 5.0) == land(seed, true, 5.0) && land(seed, false, 10.0) == land(seed, true, 10.0));
    }
}

/// Protects: noise read at a warped place past either edge continues what is on the other side ([`on_the_circle`]).
/// MUTATION: `x.rem_euclid(gw)` as `x.clamp(0.0, gw)`.
#[test]
fn a_place_warped_over_the_edge_is_the_place_on_the_other_side() {
    let noise = |x: f64| pfbm(x * 1.5 / 96.0, 0.3, 7, 2);
    let at = |x: f64| on_the_circle(x, 96, noise);
    for x in [0.0, 5.25, 40.0, 90.5] {
        assert!((at(x) - at(x + 96.0)).abs() < 1e-12 && (at(x) - at(x - 96.0)).abs() < 1e-12, "{x}");
    }
    assert!((at(96.0 - 1e-9) - at(0.0)).abs() < 1e-6, "no step at the line");
    assert_eq!(at(40.0), noise(40.0));
}
