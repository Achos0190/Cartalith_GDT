//! Ruling II (owner, 2026-11-29): the hypsometry remap's follow-ups (`WorldParams::hypsometry_ii`,
//! `cartalith_terrain::hypsometry::remap_land_heights`' `basins` and `soften_belt_skirt`).
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher ceiling
//! on, as `hypsometry_ih.rs`): the switch is off in `WorldParams::defaults` and does nothing with `hypsometry_earth`
//! off; on, the finished world keeps more of its closed basins deeper than the lake classifier's depth than Ruling
//! IH's remap alone; the band where a belt's protection fades (belt weight 0.02-0.5) is less steep; and the belt's
//! broad plateaus keep their height. The 15-world measurement is `cartalith-godot`'s
//! `peak_refit_harness::measure_lowland_lakes` (ignored).
use cartalith_engine::*;
use cartalith_terrain::hypsometry::{spill_and_basin_weight, BasinGrid};

/// The fixture world's parameters (as `hypsometry_ih.rs`): `earth` is Ruling IH's remap, `ii` the Ruling II follow-ups on top of it.
fn params(earth: bool, ii: bool) -> WorldParams {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = earth;
    p.hypsometry_ii = ii;
    p
}

/// Land cells deeper under their fill level than the lake classifier's `LAKE_DEPTH` (0.004, the reference's
/// `lakeDepth`; a literal here because `cartalith-civ` is not this crate's dependency).
fn deep_pooled(ws: &WorldState, p: &WorldParams) -> usize {
    let (fill, _) = spill_and_basin_weight(&ws.field, ws.sea_level, &[], BasinGrid { gw: p.gw, gh: p.gh, wrap: p.world });
    (0..ws.field.len()).filter(|&i| ws.field[i] as f64 > ws.sea_level && (fill[i] - ws.field[i]) as f64 > 0.004).count()
}

/// Every cell's height in metres above the sea, floored at 0 (sea cells read 0, not negative).
fn metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> {
    ws.field.iter().map(|&h| ((h as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).max(0.0)).collect()
}

/// MUTATION: set `hypsometry_ii: true` in `WorldParams::defaults`, drop the `basins` argument in `level_land` or the skirt in
/// `stages::relief::remap_land`, set `SKIRT_KM` to 0, or give each basin cell its own weight in
/// `spill_and_basin_weight`, and this goes red.
/// Protects: Ruling II: the switch is off in `WorldParams::defaults` and does nothing without the remap; on, the world keeps far more closed basins deeper than the lake classifier's depth than the remap alone, the belt's fade band is less steep and its broad plateaus keep their height.
#[test]
fn basins_kept_skirt_softened_plateaus_held() {
    assert!(!WorldParams::defaults(64, 64, 1).hypsometry_ii, "the parity baseline has no Ruling II remap");
    let (po, pi, pii) = (params(false, false), params(true, false), params(true, true));
    let off = crate::shared_world(&po);
    // With the remap itself off the follow-up has nothing to act on.
    assert_eq!(off.field, generate_terrain(&params(false, true)).field, "hypsometry_ii moved a world without the remap");
    let ih = crate::shared_world(&pi);
    let ii = crate::shared_world(&pii);
    let (d_off, d_ih, d_ii) = (deep_pooled(&off, &po), deep_pooled(&ih, &pi), deep_pooled(&ii, &pii));
    eprintln!("deep pooled cells: off {d_off} ih {d_ih} ii {d_ii}");
    // Measured 2026-11-29: off 627, Ruling IH 54, Ruling II 610.
    assert!(d_ii as f64 >= 5.0 * d_ih as f64, "basins kept: {d_ii} deep pooled cells against Ruling IH's {d_ih} (off {d_off})");

    let belt = orogen_belt_weight(&po);
    let (m_off, m_ih, m_ii) = (metres(&off, &po), metres(&ih, &pi), metres(&ii, &pii));
    let (gw, gh) = (po.gw, po.gh);
    let cell_km = po.map_width_km / gw as f64;
    let band: Vec<usize> = (0..gw * gh).filter(|&i| m_off[i] > 0.0 && belt[i] > 0.02 && belt[i] < 0.5).collect();
    let slope_p50 = |m: &[f64]| {
        let mut v: Vec<f64> = band
            .iter()
            .map(|&i| {
                let (x, y) = (i % gw, i / gw);
                let nb = [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)];
                nb.iter().flatten().map(|&j| (m[j] - m[i]).abs()).fold(0.0, f64::max) / cell_km
            })
            .collect();
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let (s_off, s_ih, s_ii) = (slope_p50(&m_off), slope_p50(&m_ih), slope_p50(&m_ii));
    eprintln!("skirt band ({} cells) median slope m/km: off {s_off:.1} ih {s_ih:.1} ii {s_ii:.1}", band.len());
    assert!(band.len() > 500, "premise: the world has a belt skirt ({} cells)", band.len());
    // Measured 2026-11-29: off 23.9, Ruling IH 30.8, Ruling II 29.1 m/km; with `SKIRT_KM` at 0 (the basin rule
    // alone) 31.9, at 90 km 26.0. The bound sits between the shipped 45 km and no skirt.
    assert!(s_ii < 0.97 * s_ih, "skirt softened: {s_ii:.1} m/km against Ruling IH's {s_ih:.1}");

    // The plateau bar (Ruling IH): switch-off land at or above 3 000 m inside the belt keeps its height.
    let plat: Vec<usize> = (0..gw * gh).filter(|&i| belt[i] >= 0.5 && m_off[i] >= 3000.0).collect();
    assert!(plat.len() > 100, "premise: the world has belt plateaus ({} cells)", plat.len());
    let ratio = plat.iter().map(|&i| m_ii[i]).sum::<f64>() / plat.iter().map(|&i| m_off[i]).sum::<f64>();
    let still = plat.iter().filter(|&&i| m_ii[i] >= 3000.0).count() as f64 / plat.len() as f64;
    eprintln!("plateau: {} cells ratio {ratio:.4} still at 3 km {still:.4}", plat.len());
    assert!(ratio > 0.99 && still > 0.98, "belt plateaus kept {ratio:.4} of their height, {still:.4} still at 3 km");
}
