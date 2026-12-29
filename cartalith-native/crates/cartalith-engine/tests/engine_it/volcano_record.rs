//! VA-1 of `VOLCANO_APPEARANCE_RESEARCH.md` (owner Ruling CW, 2026-10-24):
//! the per-volcano record `generate_terrain` now keeps
//! (`WorldState::volcanoes`).
//!
//! What these tests protect:
//! - **The record is the stamp's.** Re-evaluating the stamp's own owner rule
//!   from the table alone (`volcano_attr::owner_of`: the largest
//!   `(1 - t)(1 - age)`) reproduces `volcanic_field` exactly at every cell, so
//!   every recorded centre, radius and age is the one the stamp drew.
//! - **Present when it should be**: a table with a kind on every edifice under
//!   the morphological model.

use cartalith_engine::{generate_terrain, WorldParams};
use cartalith_terrain::volcano_attr;

/// The test world's width in cells: a labelled judgement; source not recorded.
const GW: usize = 256;
/// The test world's height in cells: a judgement, as [`GW`]; source not recorded.
const GH: usize = 164;

/// The app boundary's volcano-relevant divergences (the app's
/// `params::defaults`, which this crate cannot import), which every world here runs with.
fn params(seed: i32) -> WorldParams {
    let mut p = WorldParams::defaults(GW, GH, seed);
    p.volc.exclude_transform = true;
    p.volc.edifice_model = true;
    p.crater.physical_model = true;
    p
}

/// The raw bit patterns of `v`: compares two fields byte for byte, where `==` on `f32` would call two NaNs different and `-0.0` and `0.0` equal.
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Protects: that the table is the stamp's own: the owner rule evaluated from
/// the recorded centres, radii and ages alone reproduces `volcanic_field` at
/// every cell (rounded to `f32` as the stamp stores it), and every edifice
/// carries a kind and an age inside the draw's range.
#[test]
fn the_table_reproduces_volcanic_field_exactly() {
    for seed in [24601, 314159] {
        let ws = generate_terrain(&params(seed));
        let v = ws.volcanoes.as_ref().expect("a table");
        assert!(!v.is_empty());
        for e in v.iter() {
            assert!(e.kind.is_some(), "seed {seed}: the morphological model records a kind");
            assert!((0.0..=1.0).contains(&e.age), "seed {seed}: age {}", e.age);
            assert!(e.r >= 2.0, "seed {seed}: radius {} under the stamp's 2-cell floor", e.r);
        }
        let mut reached = 0usize;
        for y in 0..GH {
            for x in 0..GW {
                let want = ws.volcanic_field[y * GW + x];
                let got = volcano_attr::owner_of(v, x as f64, y as f64, None).map_or(0.0, |h| ((1.0 - h.t) * (1.0 - h.edifice.age)) as f32);
                assert_eq!(got.to_bits(), want.to_bits(), "seed {seed}: cell ({x}, {y}) {got} vs {want}");
                reached += usize::from(want > 0.0);
            }
        }
        assert!(reached > 200, "seed {seed}: only {reached} volcanic cells; the test reaches too little");
    }
}

/// Protects: owner Ruling CX item 2 on real worlds: every recorded edifice
/// carries its years under the re-spread map (`years == respread(age)`, so the
/// draw itself, which shapes the stamp, is what it always was: arc and rift
/// draws stay `rng * 0.40` at the default slider), and the arc and rift
/// volcanoes of three worlds together hold all three states -- the mix the
/// ruling asked for, where Ruling CW's map left none extinct. Printed per
/// seed; the mix is asserted over the three together, a property of the
/// draw's spread rather than of one seed.
#[test]
fn the_respread_ages_give_arc_and_rift_volcanoes_every_state() {
    let mut arc_rift = [0usize; 3];
    for seed in [24601, 314159, 71077345] {
        let ws = generate_terrain(&params(seed));
        let v = ws.volcanoes.as_ref().expect("a table");
        let mut counts = std::collections::BTreeMap::new();
        for e in v.iter() {
            assert_eq!(e.years, Some(volcano_attr::respread_age_years(e.age)), "seed {seed}: a row without its re-spread years");
            let a = volcano_attr::activity(e);
            *counts.entry((volcano_attr::setting_key(e.setting), a.key())).or_insert(0) += 1;
            if matches!(e.setting, cartalith_terrain::VolcanicSetting::Arc | cartalith_terrain::VolcanicSetting::Rift) {
                assert!(e.age < 0.40, "seed {seed}: an arc/rift age {} above the slider", e.age);
                arc_rift[a as usize] += 1;
            }
        }
        println!("seed {seed}: {counts:?}");
    }
    println!("arc/rift active/dormant/extinct: {arc_rift:?}");
    assert!(arc_rift.iter().all(|&n| n > 0), "arc/rift states over three worlds: {arc_rift:?}");
}
