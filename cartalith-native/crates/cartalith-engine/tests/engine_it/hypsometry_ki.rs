//! Ruling KI (owner, 2026-12-13, "Fix before refactor"): Ruling IL's lift bounded in metres
//! (`cartalith_terrain::hypsometry::remap_land_heights`' `lift_cap_m`, `KI_LIFT_CAP_M`).
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher ceiling on,
//! as `hypsometry_il.rs`): the uplands between the lowland and the belts stand lower, and less of the land is frozen, than the
//! same world had with the lift unbounded (literals, measured with the bound taken out), and the belt's plateaus keep their
//! height. The 15-world measurement is `docs/evidence/frozen-heights-ki-2026-12-13/`.
use cartalith_engine::*;

/// The fixture world's parameters (as `hypsometry_il.rs`): `earth` is the land remap.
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

/// The share of land cells (above 0 m) below 0 C, in per cent.
fn frozen_land(ws: &WorldState, m: &[f64]) -> f64 {
    let land: Vec<usize> = (0..m.len()).filter(|&i| m[i] > 0.0).collect();
    100.0 * land.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / land.len() as f64
}

/// Protects: Ruling KI's bound reaches generation: the median and the frozen share lie under the unbounded lift's, and the belt's plateaus keep their
/// height. MUTATION: pass `None` as `level_land`'s `lift_cap_m`, and this goes red.
#[test]
fn bounded_lift_lowers_the_uplands() {
    let (po, pki) = (params(false), params(true));
    let (off, ki) = (crate::shared_world(&po), crate::shared_world(&pki));
    let (m_off, m_ki) = (metres(&off, &po), metres(&ki, &pki));
    let (med, frozen) = (median_land(&m_ki), frozen_land(&ki, &m_ki));
    // Measured 2026-12-29: 882 m and 12.22 % as built; 1 096 m and 13.29 % with the bound taken out.
    eprintln!("ki median land {med:.1} m, frozen {frozen:.3} %");
    assert!(med < 990.0 && frozen < 12.75, "median land {med:.1} m, frozen {frozen:.3} %");

    // The belt's plateaus (switch-off land at and above 3 000 m inside the belt) keep their height.
    let belt = orogen_belt_weight(&po);
    let plat: Vec<usize> = (0..m_off.len()).filter(|&i| belt[i] >= 0.5 && m_off[i] >= 3000.0).collect();
    assert!(plat.len() > 100, "premise: the world has belt plateaus ({} cells)", plat.len());
    let ratio = plat.iter().map(|&i| m_ki[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>();
    assert!(ratio > 0.98, "belt plateaus lost height: ratio {ratio:.3}");
}
