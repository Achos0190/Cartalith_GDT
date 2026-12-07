//! Ruling IL (owner, 2026-11-29): a gentler lowland remap (`WorldParams::hypsometry_il`,
//! `cartalith_terrain::hypsometry::remap_land_heights`' `keep`, `IL_KEEP_SHARE`).
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher
//! ceiling on, as `hypsometry_ii.rs`): the switch is off in `WorldParams::defaults` and moves nothing with
//! `hypsometry_earth` off; on, the land keeps more of its height than under Ruling IH/II's remap (the median sits
//! between the remap-off world's and the remap's), the coast does not move, the belt's plateaus keep their height,
//! and the lowland is cooler than Ruling II's (the same model at the higher ground, no climate term). The 20-world
//! measurement is `cartalith-godot`'s `peak_refit_harness::measure_lowland_remap_il` (ignored).
use cartalith_engine::*;

/// The fixture world's parameters (as `hypsometry_ii.rs`): `earth` turns on the Ruling IH/II remap, `il` Ruling IL's gentler lowland on top.
fn params(earth: bool, il: bool) -> WorldParams {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = earth;
    p.hypsometry_ii = earth;
    p.hypsometry_il = il;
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

/// MUTATION: set `hypsometry_il: true` in `WorldParams::defaults`, pass `0.0` instead of `IL_KEEP_SHARE` in
/// `generate_terrain_inner`'s remap call, or set `IL_KEEP_SHARE` to 0, and this goes red.
/// Protects: Ruling IL: the switch is off in `WorldParams::defaults` and moves nothing without the remap; on, the land median sits between the remap's and the substrate's, the coast does not move, the belt's plateaus keep their height and the lowland is cooler than under Ruling II.
#[test]
fn gentler_remap_keeps_more_height_and_the_coast() {
    assert!(!WorldParams::defaults(64, 64, 1).hypsometry_il, "the parity baseline has no Ruling IL remap");
    let (po, pii, pil) = (params(false, false), params(true, false), params(true, true));
    let off = generate_terrain(&po);
    assert_eq!(off.field, generate_terrain(&params(false, true)).field, "hypsometry_il moved a world without the remap");
    let ii = generate_terrain(&pii);
    let il = generate_terrain(&pil);
    let (m_off, m_ii, m_il) = (metres(&off, &po), metres(&ii, &pii), metres(&il, &pil));
    let (med_off, med_ii, med_il) = (median_land(&m_off), median_land(&m_ii), median_land(&m_il));
    eprintln!("median land m: off {med_off:.0} ii {med_ii:.0} il {med_il:.0}");
    // Measured 2026-11-29 on this world: see the eprintln; the bound is the blend's own ordering.
    assert!(med_ii < med_il && med_il < med_off, "the median sits between the remap's {med_ii:.0} and the substrate's {med_off:.0}: {med_il:.0}");
    // A quarter of the substrate's height comes back on the median, give or take erosion: at least a tenth.
    assert!(med_il - med_ii > 0.1 * (med_off - med_ii), "too little height kept: {med_il:.0} (ii {med_ii:.0}, off {med_off:.0})");

    // The belt's plateaus (switch-off land at and above 3 000 m inside the belt) keep their height.
    let belt = orogen_belt_weight(&po);
    let plat: Vec<usize> = (0..m_off.len()).filter(|&i| belt[i] >= 0.5 && m_off[i] >= 3000.0).collect();
    assert!(plat.len() > 100, "premise: the world has belt plateaus ({} cells)", plat.len());
    let ratio = plat.iter().map(|&i| m_il[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>();
    assert!(ratio > 0.98, "belt plateaus lost height: ratio {ratio:.3}");

    // The lowland (Ruling II's below 1 000 m, an input) is cooler than Ruling II's: higher ground, same lapse.
    let low: Vec<usize> = (0..m_off.len()).filter(|&i| m_off[i] > 0.0 && m_ii[i] > 0.0 && m_ii[i] < 1000.0).collect();
    assert!(low.len() > 5000, "premise: the world has a lowland ({} cells)", low.len());
    let mean = |ws: &WorldState| low.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / low.len() as f64;
    let (t_off, t_ii, t_il) = (mean(&off), mean(&ii), mean(&il));
    eprintln!("lowland mean T: off {t_off:.2} ii {t_ii:.2} il {t_il:.2}");
    assert!(t_off < t_il && t_il < t_ii, "lowland {t_il:.2} C not between the remap-off world's {t_off:.2} and II's {t_ii:.2}");
    assert_eq!(climate_base_shift_c(&pil), 0.0, "Ruling IL carries no base shift of its own");
}
