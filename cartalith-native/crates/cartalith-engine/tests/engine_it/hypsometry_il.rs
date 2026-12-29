//! Ruling IL (owner, 2026-11-29): a gentler lowland remap (`cartalith_terrain::hypsometry::remap_land_heights`' `keep`,
//! `IL_KEEP_SHARE`), against the same world without the remap.
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher
//! ceiling on, as `hypsometry_ii.rs`): the land keeps more of its height than Earth's curve alone leaves it (the median sits
//! between the curve's target and the remap-off world's), the belt's plateaus keep their height, and the lowland is warmer than
//! without the remap by less than the curve alone would warm it (no climate term). The 20-world
//! measurement is `docs/evidence/lowland-remap-il-2026-11-29/`.
use cartalith_engine::*;

/// The fixture world's parameters (as `hypsometry_ii.rs`): `earth` is the land remap.
fn params(earth: bool) -> WorldParams {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = earth;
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

/// MUTATION: pass `0.0` instead of `IL_KEEP_SHARE` in `level_land`'s remap call, or set `IL_KEEP_SHARE` to 0, and this goes red.
/// Protects: Ruling IL: the land median sits between Earth's and the substrate's, the belt's plateaus keep their height and the lowland is not warmed as far as Earth's heights alone would warm it.
#[test]
fn gentler_remap_keeps_more_height_and_the_coast() {
    let (po, pil) = (params(false), params(true));
    let (off, il) = (crate::shared_world(&po), crate::shared_world(&pil));
    let (m_off, m_il) = (metres(&off, &po), metres(&il, &pil));
    let (med_off, med_il) = (median_land(&m_off), median_land(&m_il));
    eprintln!("median land m: off {med_off:.0} il {med_il:.0}");
    let earth = cartalith_terrain::hypsometry::EARTH_MEDIAN_LAND_M;
    // A quarter of the substrate's height comes back on the median, give or take erosion: at least a tenth.
    assert!(med_il < med_off && med_il - earth > 0.1 * (med_off - earth), "too little height kept: {med_il:.0} (Earth's {earth:.0}, off {med_off:.0})");

    // The belt's plateaus (switch-off land at and above 3 000 m inside the belt) keep their height.
    let belt = orogen_belt_weight(&po);
    let plat: Vec<usize> = (0..m_off.len()).filter(|&i| belt[i] >= 0.5 && m_off[i] >= 3000.0).collect();
    assert!(plat.len() > 100, "premise: the world has belt plateaus ({} cells)", plat.len());
    let ratio = plat.iter().map(|&i| m_il[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>();
    assert!(ratio > 0.98, "belt plateaus lost height: ratio {ratio:.3}");

    // The lowland (below 1 200 m under the remap, an input): warmer than on the substrate's heights, by the lapse on what it lost.
    let low: Vec<usize> = (0..m_off.len()).filter(|&i| m_off[i] > 0.0 && m_il[i] > 0.0 && m_il[i] < 1200.0).collect();
    assert!(low.len() > 5000, "premise: the world has a lowland ({} cells)", low.len());
    let mean = |ws: &WorldState| low.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / low.len() as f64;
    let (t_off, t_il) = (mean(&off), mean(&il));
    eprintln!("lowland mean T: off {t_off:.2} il {t_il:.2} over {}", low.len());
    assert!(t_off < t_il && t_il < t_off + 12.0, "lowland {t_il:.2} C, {t_off:.2} without the remap");
    assert_eq!(climate_base_shift_c(&pil), 0.0, "Ruling IL carries no base shift of its own");
}
