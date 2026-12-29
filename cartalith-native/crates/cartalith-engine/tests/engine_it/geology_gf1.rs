//! GF-1 of `GEOLOGY_FIRST_SCOPE.md`: the lithology model and column.
//!
//! - **Not circular.** The column is built from pre-erosion causes only, so
//!   changing erosion or climate must not move a single byte of it -- the
//!   property the legacy `build_lithology` label lacks (§1.2).
//! - **Alive and consistent** on real worlds (B10's shape, at test size).

use cartalith_engine::{generate_terrain, WorldParams, WorldState};
use cartalith_terrain::geology::{Formation, GeologyColumn, Rock, NO_LAYER};

/// This suite's fixed grid width -- large enough for B10's "alive and
/// consistent" checks to have real land to judge.
const GW: usize = 256;
/// This suite's fixed grid height, paired with [`GW`].
const GH: usize = 164;

/// A `WorldParams` fixture at a fixed grid, optionally with the shipped
/// shell's own divergences from this crate's own defaults (`app_like`),
/// which this crate cannot import directly from `cartalith-godot`.
fn params(seed: i32, app_like: bool) -> WorldParams {
    let mut p = WorldParams::defaults(GW, GH, seed);
    if app_like {
        // The app boundary's divergences (the app's
        // `params::defaults`), which this crate cannot import.
        p.crater.physical_model = true;
        p.volc.exclude_transform = true;
        p.volc.edifice_model = true;
        p.integrate_drainage = true;
        p.tect.narrow_plate_base_blur = true;
        p.passes.glacial = true;
    }
    p
}

/// Raw bits of a float slice, for comparisons that must not launder NaN or
/// signed-zero through `==`.
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// The world's geology column, or a panic -- every caller in this file
/// reads a generated world.
fn column(ws: &WorldState) -> &GeologyColumn {
    ws.geology.column().expect("a generated world stores a column")
}

/// Every field of a [`GeologyColumn`], compared bit for bit (or exactly,
/// for the integer arrays).
fn assert_same_column(a: &GeologyColumn, b: &GeologyColumn, label: &str) {
    assert_eq!(a.rock_top, b.rock_top, "{label}: rock_top");
    assert_eq!(a.rock_sub, b.rock_sub, "{label}: rock_sub");
    assert_eq!(bits(&a.contact), bits(&b.contact), "{label}: contact");
    assert_eq!(bits(&a.regolith), bits(&b.regolith), "{label}: regolith");
    assert_eq!(a.volcanic_setting, b.volcanic_setting, "{label}: volcanic_setting");
}

/// Protects: the simple (unprovinced) stamper's placements are marked unclassified (code 4) rather than given a setting
/// they were never derived for.
#[test]
fn simple_volcanism_path_marks_unclassified() {
    let mut p = params(2026, true);
    p.volc.provinces = false;
    let ws = generate_terrain(&p);
    let c = column(&ws);
    let codes: std::collections::BTreeSet<u8> = c.volcanic_setting.iter().copied().collect();
    assert!(codes.contains(&4), "simple stamper placements are unclassified: {codes:?}");
    assert!(codes.iter().all(|&k| k == 0 || k == 4), "the simple stamper rolls no setting: {codes:?}");
}

/// The fix for `build_lithology`'s circularity: the column is a function of
/// pre-erosion causes only. Erosion off, every pass on, the stream-power
/// constants and the whole climate moved -- the column must not change.
///
/// The stored column also carries what a rebound did to it (contacts lifted with
/// the land, and with GF-2's processes on regolith), so what is compared is the
/// **derivation**: which rock is where (`rock_top`, `rock_sub`,
/// `volcanic_setting`), where a second layer is, and that no boundary went down.
#[test]
fn the_column_does_not_depend_on_erosion_or_climate() {
    // Protects: the fix for build_lithology's circularity -- the column's
    // derivation (rock_top/rock_sub/volcanic_setting) is a function of
    // pre-erosion causes only, whether or not the variant actually changed
    // the finished terrain or climate (checked directly, not assumed).
    let mut base = params(483920, true);
    let ref_ws = crate::shared_world(&base);
    let ref_live = crate::shared_world(&WorldParams { geology_processes: true, ..base.clone() });
    let reference = column(&ref_ws);

    let mut no_erosion = base.clone();
    no_erosion.carve_rivers = false;
    no_erosion.passes = cartalith_engine::ErosionPassParams::off();
    let mut more_erosion = base.clone();
    more_erosion.passes.coastal = true;
    more_erosion.passes.hillslope = true;
    more_erosion.stream.k *= 3.0;
    more_erosion.tect.dynamic_lithology = true;
    let mut other_climate = base.clone();
    other_climate.climate.equator_temp += 12.0;
    other_climate.climate.wind_manual = true;
    other_climate.climate.wind_dir_deg = 200.0;

    let mut uneroded: Option<Vec<f32>> = None;
    for (label, p) in [("no erosion", no_erosion), ("more erosion", more_erosion), ("other climate", other_climate)] {
        let live = generate_terrain(&WorldParams { geology_processes: true, ..p.clone() });
        let (a, b) = (column(&ref_live), column(&live));
        assert_eq!(a.rock_top, b.rock_top, "{label}: rock_top moved with the processes on");
        assert_eq!(a.rock_sub, b.rock_sub, "{label}: rock_sub moved with the processes on");
        assert_eq!(a.volcanic_setting, b.volcanic_setting, "{label}: volcanic_setting moved with the processes on");
        let ws = generate_terrain(&p);
        // The variant really did change the finished terrain or climate --
        // otherwise this test could not fail.
        assert!(
            bits(&ws.field) != bits(&ref_ws.field) || bits(&ws.rainfall) != bits(&ref_ws.rainfall),
            "{label}: the variant changed nothing downstream, so it proves nothing"
        );
        let c = column(&ws);
        assert_eq!(reference.rock_top, c.rock_top, "{label}: rock_top");
        assert_eq!(reference.rock_sub, c.rock_sub, "{label}: rock_sub");
        assert_eq!(reference.volcanic_setting, c.volcanic_setting, "{label}: volcanic_setting");
        assert_eq!(bits(&reference.regolith), bits(&c.regolith), "{label}: regolith");
        // The first variant erodes nothing, so its boundaries are as derived.
        let derived = uneroded.get_or_insert_with(|| c.contact.to_vec());
        let down = (0..c.len()).filter(|&i| derived[i].is_nan() != c.contact[i].is_nan() || c.contact[i] < derived[i]).count();
        assert_eq!(down, 0, "{label}: a boundary may only be lifted by a rebound");
    }
}

/// The same seed and params produce the same column, twice.
#[test]
fn the_column_is_deterministic() {
    // Protects: determinism of the whole GF-1 derivation, not just of
    // generate_terrain's other fields.
    let mut p = params(71077345, true);
    let a = generate_terrain(&p);
    let b = generate_terrain(&p);
    assert_same_column(column(&a), column(&b), "same seed twice");
}

/// B10's shape at test size, and the column's own invariants, over real
/// worlds.
#[test]
fn real_worlds_have_a_live_consistent_column() {
    // Protects: B10's shape and the column's own invariants (formation
    // order, oceanic crust topped by oceanic rock, a volcanic setting only
    // where volcanism actually reached the cell, GF-1 writes no regolith)
    // over several real, generated worlds at test size.
    for seed in [483920, 24601, 71077345, 12345, 314159] {
        let mut p = params(seed, true);
        // The column with the processes off (regolith = 0 everywhere). GF-2's evolved column is checked in `geology_gf2.rs`.
        let ws = crate::shared_world(&p);
        let c = column(&ws);
        let n = GW * GH;
        let sea = ws.sea_level as f32;
        let land: Vec<usize> = (0..n).filter(|&i| ws.field[i] > sea).collect();
        assert!(land.len() > 1000, "seed {seed}: too little land to judge");

        let mut present = [0usize; 11];
        let mut two_layer = 0usize;
        for i in 0..n {
            let top = Rock::from_u8(c.rock_top[i]).unwrap_or_else(|| panic!("seed {seed}: rock_top {} at {i}", c.rock_top[i]));
            assert_ne!(top, Rock::Unconsolidated, "GF-1 writes no regolith rock as bedrock");
            assert_eq!(c.regolith[i], 0.0, "GF-1 writes regolith 0 (bare rock) everywhere");
            match c.substrate(i) {
                None => {
                    assert_eq!(c.rock_sub[i], NO_LAYER, "seed {seed}: sub code without a contact at {i}");
                    assert!(c.contact[i].is_nan(), "seed {seed}: a single-layer cell stores a plausible contact at {i}");
                }
                Some((sub, _)) => {
                    // Formation order: the upper unit is never older.
                    assert!(top.props().formation >= sub.props().formation, "seed {seed}: {top:?} over {sub:?}");
                    assert!(sub.props().formation < Formation::Regolith);
                }
            }
            // The ocean's floor is oceanic basalt, or volcanics built on it. (Ocean crust that stood over the sea when the
            // rock was laid wears a cover as the continents do, C-10; 0.05 is 200 m and more, past what erosion cut.)
            if ws.crust_field[i] < 0.0 && f64::from(ws.field[i]) < ws.sea_level - 0.05 {
                assert!(
                    matches!(top, Rock::OceanicBasalt | Rock::Andesite | Rock::Tuff),
                    "seed {seed}: the ocean floor topped by {top:?}"
                );
            }
            // A volcanic setting only where volcanism reached the cell.
            if c.volcanic_setting[i] != 0 {
                assert!(ws.volcanic_field[i] > 0.0, "seed {seed}: a setting with no volcano at {i}");
            }
        }
        for &i in &land {
            present[c.rock_top[i] as usize] += 1;
            if c.substrate(i).is_some() {
                two_layer += 1;
            }
        }
        let kinds = present.iter().filter(|&&k| k > 0).count();
        let share = two_layer as f64 / land.len() as f64;
        println!("seed {seed}: {kinds} rock types on land, two-layer share {share:.4}, counts {present:?}");
        assert!(kinds >= 4, "seed {seed}: only {kinds} rock types on land");
        assert!(two_layer > 0, "seed {seed}: no two-layer cell on land");
    }
}
