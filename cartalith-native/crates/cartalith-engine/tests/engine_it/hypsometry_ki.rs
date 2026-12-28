//! Ruling KI (owner, 2026-12-13, "Fix before refactor"): Ruling IL's lift bounded in metres
//! (`WorldParams::hypsometry_ki`, `cartalith_terrain::hypsometry::remap_land_heights`' `lift_cap_m`, `KI_LIFT_CAP_M`).
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher ceiling on,
//! as `hypsometry_il.rs`): the switch is off in `WorldParams::defaults` and moves nothing without the remap or without
//! Ruling IL's share; on, the land sits between Ruling II's and Ruling IL's (lower than IL's, never under II's
//! median), less of it is frozen than under Ruling IL and no less than under Ruling II (the same climate model at lower
//! ground), and the belt's plateaus keep their height. The 15-world measurement is `cartalith-godot`'s
//! `peak_refit_harness::measure_frozen_ki` (ignored).
use cartalith_engine::*;

/// The fixture world's parameters (as `hypsometry_il.rs`): `earth` turns on the Ruling IH/II remap, `il` Ruling IL's
/// share on top, `ki` this ruling's bound on that share's lift.
fn params(earth: bool, il: bool, ki: bool) -> WorldParams {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = earth;
    p.hypsometry_ii = earth;
    p.hypsometry_il = il;
    p.hypsometry_ki = ki;
    p
}

/// Every cell's height in metres above the sea (negative under it).
fn metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> {
    ws.field.iter().map(|&h| (h as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).collect()
}

/// The median of the land cells of `m` (those above 0 m); `m` must have some land.
fn median_land(m: &[f64]) -> f64 {
    let mut v: Vec<f64> = m.iter().copied().filter(|&x| x > 0.0).collect();
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The share of land cells (above 0 m) below 0 C, in per cent.
fn frozen_land(ws: &WorldState, m: &[f64]) -> f64 {
    let land: Vec<usize> = (0..m.len()).filter(|&i| m[i] > 0.0).collect();
    100.0 * land.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / land.len() as f64
}

/// Protects: Ruling KI's switch: off in `WorldParams::defaults` (a literal) and inert without the remap or without
/// Ruling IL's share (identity by control flow: the engine passes `None` unless both are on); on, the median sits
/// between Ruling II's and Ruling IL's, frozen land falls from IL's toward II's, and the belt's plateaus keep their
/// height. MUTATION: set `hypsometry_ki: true` in `WorldParams::defaults`, or pass `None` as `level_land`'s
/// `lift_cap_m`, and this goes red. (Dropping `p.hypsometry_il &&` there does not: without Ruling IL's share there is no lift to bound.)
#[test]
fn bounded_lift_lowers_the_uplands_between_ii_and_il() {
    assert!(!WorldParams::defaults(64, 64, 1).hypsometry_ki, "the parity baseline has no Ruling KI bound");
    let off = crate::shared_world(&params(false, false, false));
    assert_eq!(off.field, generate_terrain(&params(false, false, true)).field, "hypsometry_ki moved a world without the remap");
    let ii = crate::shared_world(&params(true, false, false));
    assert_eq!(ii.field, generate_terrain(&params(true, false, true)).field, "hypsometry_ki moved a world without Ruling IL's share");
    let (pil, pki) = (params(true, true, false), params(true, true, true));
    let (il, ki) = (generate_terrain(&pil), generate_terrain(&pki));
    assert_ne!(il.field, ki.field, "premise: the bound reaches this world");
    let pii = params(true, false, false);
    let (m_ii, m_il, m_ki) = (metres(&ii, &pii), metres(&il, &pil), metres(&ki, &pki));
    let (med_ii, med_il, med_ki) = (median_land(&m_ii), median_land(&m_il), median_land(&m_ki));
    eprintln!("median land m: ii {med_ii:.0} il {med_il:.0} ki {med_ki:.0}");
    assert!(med_ii < med_ki && med_ki < med_il, "the median sits between Ruling II's {med_ii:.0} and Ruling IL's {med_il:.0}: {med_ki:.0}");

    // Less frozen land than Ruling IL's, no less than Ruling II's: the same model at lower ground.
    let (f_ii, f_il, f_ki) = (frozen_land(&ii, &m_ii), frozen_land(&il, &m_il), frozen_land(&ki, &m_ki));
    eprintln!("frozen land %: ii {f_ii:.2} il {f_il:.2} ki {f_ki:.2}");
    assert!(f_ki < f_il && f_ki >= f_ii, "frozen land {f_ki:.2} % not between Ruling II's {f_ii:.2} and Ruling IL's {f_il:.2}");

    // The belt's plateaus (switch-off land at and above 3 000 m inside the belt) keep their height.
    let po = params(false, false, false);
    let m_off = metres(&off, &po);
    let belt = orogen_belt_weight(&po);
    let plat: Vec<usize> = (0..m_off.len()).filter(|&i| belt[i] >= 0.5 && m_off[i] >= 3000.0).collect();
    assert!(plat.len() > 100, "premise: the world has belt plateaus ({} cells)", plat.len());
    let ratio = plat.iter().map(|&i| m_ki[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>();
    assert!(ratio > 0.98, "belt plateaus lost height: ratio {ratio:.3}");
}
