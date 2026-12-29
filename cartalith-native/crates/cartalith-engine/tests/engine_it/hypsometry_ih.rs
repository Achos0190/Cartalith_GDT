//! Ruling IH (owner, 2026-11-29): land heights toward Earth's hypsometric curve
//! (`WorldParams::hypsometry_earth`, `cartalith_terrain::hypsometry`).
//!
//! Protects, on one generated world (the app's orogen relief and higher ceiling on, so the belt protection and the
//! cones are exercised): the switch is off in `WorldParams::defaults` (the goldens' baseline); on, the land median falls
//! from about 2 700 m to about 882 m (not to Earth's 420.5 m: the kept lowlands and the bounded lift hold this world's
//! land higher); the coast is held end to end (land cells of the switch-off
//! world that are sea with it on are only those the switch-off world raised out of the sea after the remap); volcanic
//! edifices keep their height; and the highest point keeps its height within 1 %. The 32-world measurement is
//! `cartalith-godot`'s `peak_refit_harness::measure_height_distribution` (ignored).
use cartalith_engine::*;

/// The fixture world (seed 483920, 1 200 km, 192 x 128, 6 000 m peak, orogen relief and higher ceiling on) generated with Ruling IH's remap `on` or off, with its parameters.
fn world(on: bool) -> (WorldState, WorldParams) {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = on;
    (generate_terrain(&p), p)
}

/// The heights in metres of the land cells only (above the sea), sorted ascending, so `v[len / 2]` is the land median.
fn land_metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> {
    let mut m: Vec<f64> = ws.field.iter().filter(|&&h| h as f64 > ws.sea_level).map(|&h| (h as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).collect();
    m.sort_by(f64::total_cmp);
    m
}

/// MUTATION: set `hypsometry_earth: true` in `WorldParams::defaults`, raise `EARTH_MEDIAN_LAND_M` (500 reads 910 m, 600
/// reads 1 001 m, both red; 350 reads 882 m as built, so lowering it is not seen here; measured 2026-12-29), drop the
/// `stages::relief::remap_land` or the `stages::late::coast_hold` call from `generate_terrain_inner`, or drop the volcanic weight from the protection, and this
/// goes red (the others killed 2026-11-29).
/// Protects: Ruling IH: the switch is off in `WorldParams::defaults`; on, the land median falls from well above it to the recorded 882 m, the coast is held, volcanic edifices keep their height and the highest point keeps its height within 1 %.
#[test]
fn remap_lowers_the_median_and_keeps_the_coast_and_the_crest() {
    assert!(!WorldParams::defaults(64, 64, 1).hypsometry_earth, "the parity baseline keeps the linear land heights");
    let (off, p) = world(false);
    let (on, _) = world(true);
    assert_eq!(off.sea_level, on.sea_level, "the sea level is settled before the remap");
    let (m_off, m_on) = (land_metres(&off, &p), land_metres(&on, &p));
    let (med_off, med_on) = (m_off[m_off.len() / 2], m_on[m_on.len() / 2]);
    assert!(med_off > 1500.0, "premise: the switch-off world is a plateau world (median {med_off:.0} m)");
    eprintln!("land median off {med_off:.1} on {med_on:.1}");
    // A recorded value of this world, not Earth's: 882.1 m as built (2026-12-29). 15 m is under the 28 m that a target of 500 moves it.
    assert!((med_on - 882.0).abs() < 15.0, "land median {med_on:.0} m, 882 m recorded");
    let lost = (0..off.field.len()).filter(|&i| off.field[i] as f64 > off.sea_level && on.field[i] as f64 <= on.sea_level).count();
    // Measured 2026-11-29: 51 here, and every one was SEA when the remap ran (the switch-off world raises 130 cells
    // out of the sea after that point; the remap's land mask equals the switch-off world's there exactly). Without the
    // end-of-run coast guard, 164 (113 of them land at the remap). The bound sits between.
    assert!(lost <= 60, "{lost} land cells of the switch-off world are sea with the remap on (51 measured)");
    // The cones are protected too (their `volcanic_field` weight): the edifice cells keep their mean height.
    let cone: Vec<usize> = (0..off.field.len()).filter(|&i| off.volcanic_field[i] >= 0.5 && off.field[i] as f64 > off.sea_level).collect();
    assert!(cone.len() >= 10, "premise: the world has volcanic edifices on land ({} cells)", cone.len());
    let mean = |ws: &WorldState| cone.iter().map(|&i| ws.field[i] as f64 - ws.sea_level).sum::<f64>() / cone.len() as f64;
    let ratio = mean(&on) / mean(&off);
    assert!(ratio > 0.97, "edifice cells kept {ratio:.3} of their height");
    let (top_off, top_on) = (m_off[m_off.len() - 1], m_on[m_on.len() - 1]);
    assert!((top_on / top_off - 1.0).abs() < 0.01, "highest point {top_off:.0} -> {top_on:.0} m");
}
