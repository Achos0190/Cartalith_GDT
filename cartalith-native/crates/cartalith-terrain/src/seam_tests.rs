//! **A planet has no first column** (LC-32, owner Ruling LC item 32; `WorldParams::seam_fit`): the passes that stopped at the map's edge
//! see across the date line when they are asked to, and only then. Where a pass reads fields, the same planet cut at another
//! column must give the same answer, moved along, bit for bit. Noise is laid out by the column, so it cannot be asked that;
//! there the step from the last to the first column is held against the other steps. Each test also runs the old behaviour, which must fail
//! it, or the fixture proves nothing.

use super::*;
use crate::volcano_kinds::{reprofile_calderas, stamp_supervolcano, SuperSite};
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

/// Protects: a crater, a volcano (its cone and its mark), a caldera's new shape and a supervolcano at the date line are whole: the stamp at column 2
/// is the stamp at column 50, moved along, bit for bit. The control: with `wrap` off each is cut off at the edge, and nothing lands on the far side.
/// MUTATION: `wrap` as `false` in any of the five `column` calls.
#[test]
fn a_disc_at_the_date_line_is_whole() {
    const K: usize = 48;
    type Stamp = Box<dyn Fn(f64, bool, &mut [f32], &mut [f32])>;
    let form = crater_age::CraterForm::by_size(9.0, 0.0, None);
    let site = |cx| SuperSite { cx, cy: 24.0, a: 8.0, b: 5.0, angle: 0.4, by_rule: true, parent: None };
    let stamps: Vec<(&str, Stamp)> = vec![
        ("crater", Box::new(move |cx, w, f, m| stamp_one_crater(GW, GH, f, m, cx, 24.0, 9.0, true, true, &form, true, w))),
        ("volcano", Box::new(|cx, w, f, m| stamp_one_volcano(GW, GH, f, m, 4000.0, cx, 24.0, 9.0, 3000.0, 0.1, None, None, VolcanicSetting::Arc, None, true, None, false, false, w))),
        ("supervolcano", Box::new(move |cx, w, f, m| { stamp_supervolcano(f, m, GW, GH, &site(cx), 9000.0, 2.0, false, None, w); })),
    ];
    // Rising ground, the same round both places: the supervolcano's floor is set by the ground at its rim, on both sides of the line.
    let ground: Vec<f32> = (0..GW * GH).map(|i| 0.4 + 0.002 * (i % GW) as f32).collect();
    for (name, stamp) in &stamps {
        let made = |cx: f64, w: bool| {
            let (mut f, mut m) = (if cx < K as f64 { cut(&ground, K) } else { ground.clone() }, vec![0f32; GW * GH]);
            stamp(cx, w, &mut f, &mut m);
            (f, m)
        };
        let (line, inland, old) = (made(2.0, true), made(2.0 + K as f64, true), made(2.0, false));
        assert!(line.0 == cut(&inland.0, K) && line.1 == cut(&inland.1, K), "{name}");
        assert!(line.0 != old.0 && (0..GW * GH).all(|i| i % GW < K || old.0[i] == ground[i - K]), "{name}: the control");
        assert!(made(50.0, false) == made(50.0, true), "{name}: away from the line nothing changes");
    }
    // The re-cut summit reads noise by the cone's own place, so it is asked only whether its far side is cut too.
    let far = |wrap| {
        let mut row = vec![PlacedEdifice { setting: VolcanicSetting::Arc, cx: 1.0, cy: 24.0, r: 11.0, h: 0.4, kind: Some(EdificeKind::Strato), age: 0.5, years: Some(5e6), crater: Some((0.05, 0.1)), rift_bearing: None }];
        let mut f = vec![0.5f32; GW * GH];
        assert_eq!(reprofile_calderas(GW, GH, &mut f, &mut row, 20.0, 2.0, false, wrap).calderas, 1);
        (0..GW * GH).any(|i| i % GW > K && f[i] != 0.5)
    };
    assert_eq!((far(false), far(true)), (false, true), "the caldera's far side");
}
