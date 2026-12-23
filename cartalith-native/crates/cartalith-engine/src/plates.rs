//! The New World dialog's plate-count rule in Rust: the **candidate** `REFACTOR_PLAN.md` step T6 (FU-03) switches the
//! shell to. Measured equal to the shell's `new_world_dialog.gd::plates_for_km` by FX-15a over every width the dialog
//! can hold (`cartalith-native/docs/evidence/refactor-r1.5-fx15-2026-12-21/`).
//!
//! **No production caller yet**: the shell still computes the count itself. Until T6 there are two copies of the rule
//! on purpose, and the test below holds them together.
//!
//! **Must never** be "improved": worlds were made with the GDScript's counts, so where the two ever differ the
//! GDScript wins and this function changes (Ruling LC item 7, Q-7).

/// The number of tectonic plates a Classic world `km` kilometres wide gets when the user has not set one by hand:
/// `clamp(round(6 + 30 ln(km/200) / ln(40075/200)), 4, 40)`.
///
/// The two anchors, (200 km, 6) and (40 075 km, 36), are the owner's; log-linear between them is a labelled judgement
/// of `NEW_WORLD_PREVIEW_PROPOSAL.md` §5. 4 and 40 are `tect.plates`' own engine range. `km` below 1 (and NaN) counts
/// as 1, as the GDScript's `maxf(km, 1.0)` makes it: the dialog's field starts at 1 km. The natural logarithm is our
/// own (Ruling LE), GDScript's `log` is the platform's; the test records how far every width stays from a rounding boundary.
pub fn plates_for_km(km: f64) -> usize {
    raw_plates(km).round().clamp(4.0, 40.0) as usize
}

/// [`plates_for_km`] before rounding and clamping. Separate only so the test can measure the distance to the nearest
/// rounding boundary on the same expression.
fn raw_plates(km: f64) -> f64 {
    let k = km.max(1.0);
    6.0 + 30.0 * cartalith_jsmath::js_log(k / 200.0) / cartalith_jsmath::js_log(40075.0f64 / 200.0)
}

/// Holds the Rust rule to the real GDScript's recorded output.
#[cfg(test)]
mod tests {
    use super::*;

    /// `first_km last_km plates` runs of the real `new_world_dialog.gd::plates_for_km` over every whole kilometre
    /// 1..=100 000, written by `godot-project/_fx15_probe.gd` leg A under Godot 4.8. Run-length form loses nothing:
    /// the runs must tile the range without a gap.
    const GDSCRIPT_RUNS: &str = include_str!("../tests/fixtures/plates_for_km_gdscript.tsv");

    /// Protects T6: switching the dialog to Rust may not change any world's plate count. Compares every width the
    /// dialog can hold (its `SpinBox` is 1..=100 000 step 1), one by one, against the GDScript's recorded value.
    #[test]
    fn equals_the_gdscript_at_every_dialog_width() {
        let (mut next, mut widths, mut runs) = (1u32, 0u32, 0u32);
        for line in GDSCRIPT_RUNS.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<u32> = line.split('\t').map(|v| v.parse().expect("a run is three integers")).collect();
            let [first, last, plates] = f[..] else { panic!("a run is three integers: {line:?}") };
            assert_eq!(first, next, "the runs must tile the range");
            for km in first..=last {
                assert_eq!(plates_for_km(f64::from(km)), plates as usize, "{km} km");
                widths += 1;
            }
            next = last + 1;
            runs += 1;
        }
        // 100 000 is the SpinBox maximum; 37 is one run per count from 4 to 40.
        assert_eq!((widths, runs), (100_000, 37), "the fixture must cover the whole dialog range and every count");
    }

    /// Protects the equality on other platforms: a different C library's `log` may differ in the last bit (~1e-15
    /// relative). No whole-kilometre width comes nearer to a rounding boundary than 1e-7 plates, so that cannot
    /// change a count.
    #[test]
    fn no_width_sits_on_a_rounding_boundary() {
        let (gap, km) = (1..=100_000u32)
            .map(|km| {
                let r = raw_plates(f64::from(km));
                (((r - r.floor()) - 0.5).abs(), km)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("the range is not empty");
        println!("nearest rounding boundary: {gap:e} plates at {km} km");
        assert!(gap > 1e-7, "{gap:e} at {km} km");
    }
}
