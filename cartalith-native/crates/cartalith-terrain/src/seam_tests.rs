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
