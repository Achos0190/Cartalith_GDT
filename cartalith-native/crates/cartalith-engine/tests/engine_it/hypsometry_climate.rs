//! Ruling IJ (owner, 2026-11-29): the climate's sea-level base re-anchored to the remapped land
//! (`WorldParams::hypsometry_climate`, `cartalith_engine::climate_base_shift_c`).
//!
//! Protects, on one generated world (seed 483920 at 1 200 km, 192 x 128, the app's orogen relief and higher
//! ceiling on, as `hypsometry_ii.rs`): the switch is off in `WorldParams::defaults` and moves nothing with
//! `hypsometry_earth` off; on, the land the remap puts below 1 000 m gets back the mean temperature it had before
//! the remap, the sea and the high ground are colder by the same base shift (one model, no per-cell term), and the
//! lapse is unchanged. The 15-world measurement is `cartalith-godot`'s
//! `peak_refit_harness::measure_lowland_climate` (ignored).
use cartalith_engine::*;

/// The fixture world's parameters (seed 483920, 1 200 km, 192 x 128, 6 000 m peak, orogen relief and higher ceiling on): `earth` is the Ruling IH/II remap, `climate` Ruling IJ's re-anchored climate base.
fn params(earth: bool, climate: bool) -> WorldParams {
    let mut p = WorldParams::defaults(192, 128, 483920);
    p.map_width_km = 1200.0;
    p.peak_m = 6000.0;
    p.tect.orogen_relief = true;
    p.tect.high_ceiling = true;
    p.hypsometry_earth = earth;
    p.hypsometry_ii = earth;
    p.hypsometry_climate = climate;
    p
}

/// Every cell's height in metres above the sea (negative under it): `(h - sea) / (1 - sea) * peak_m`, the engine's own linear scale.
fn metres(ws: &WorldState, p: &WorldParams) -> Vec<f64> {
    ws.field.iter().map(|&h| (h as f64 - ws.sea_level) / (1.0 - ws.sea_level) * p.peak_m).collect()
}

/// MUTATION: set `hypsometry_climate: true` in `WorldParams::defaults`, drop `sea_level_base_temps` from
/// `climate_params_for`, or move `LOWLAND_SUBSTRATE_SHARE` (0.342 -> 0.30) or `LOWLAND_EARTH_MEAN_M` (302 -> 0)
/// and this goes red.
/// Protects: Ruling IJ: the switch is off in `WorldParams::defaults` and moves nothing without the remap; on, the land the remap puts below 1 000 m has the mean temperature it had before the remap, and height still cools (the lapse is unchanged).
#[test]
fn lowlands_keep_their_warmth_and_height_still_cools() {
    assert!(!WorldParams::defaults(64, 64, 1).hypsometry_climate, "the parity baseline has the parameters' own climate base");
    let (po, pii, pij) = (params(false, false), params(true, false), params(true, true));
    assert_eq!(climate_base_shift_c(&params(false, true)), 0.0, "no shift without the remap");
    assert_eq!(climate_base_shift_c(&pii), 0.0, "no shift with the switch off");
    let off = crate::shared_world(&po);
    assert_eq!(off.temperature, generate_terrain(&params(false, true)).temperature, "hypsometry_climate moved a world without the remap");
    let ii = crate::shared_world(&pii);
    let ij = generate_terrain(&pij);
    let shift = climate_base_shift_c(&pij);
    let (m_off, m_ii, m_ij) = (metres(&off, &po), metres(&ii, &pii), metres(&ij, &pij));
    let n = m_off.len();

    // The lowland, chosen on an input (the remapped heights), never on the temperature under test.
    let low: Vec<usize> = (0..n).filter(|&i| m_off[i] > 0.0 && m_ii[i] > 0.0 && m_ii[i] < 1000.0).collect();
    assert!(low.len() > 5000, "premise: the world has a lowland ({} cells)", low.len());
    let mean = |ws: &WorldState| low.iter().map(|&i| ws.temperature[i] as f64).sum::<f64>() / low.len() as f64;
    let (t_off, t_ii, t_ij) = (mean(&off), mean(&ii), mean(&ij));
    eprintln!("lowland ({} cells) mean T: off {t_off:.2} ii {t_ii:.2} ij {t_ij:.2}; shift {shift:.3} C", low.len());
    assert!(t_ii > t_off + 5.0, "premise: the remap warmed the lowland ({t_off:.2} -> {t_ii:.2})");
    // Measured 2026-11-29 on this world: off 7.41, ii 21.01, ij 9.64 C (shift 11.375 C). This small fixture's
    // substrate lowland sits lower than the 15-world fit's (`LOWLAND_SUBSTRATE_SHARE`), so it keeps a 2.2 C residue;
    // the app's worlds hold their seed means within 0.3 C (`peak_refit_harness::measure_lowland_climate`). Pinned as
    // a change detector: either constant's mutant moves the gap by 1.6-2.0 C.
    assert!((t_ij - t_off - 2.23).abs() < 0.5, "lowland mean {t_ij:.2} C against the remap-off world's {t_off:.2} (gap measured 2.23)");
    assert!(t_ii - t_ij > 0.9 * shift, "the lowland cooled by the base shift: {t_ii:.2} -> {t_ij:.2}, shift {shift:.2}");

    // One model everywhere: an open-sea cell far from land is colder by exactly the shift (the sea reads no
    // height), and the land at and above 2 000 m is colder than the same band without the switch.
    let sea: Vec<usize> = (0..n).filter(|&i| m_ii[i] <= 0.0 && m_ij[i] <= 0.0).collect();
    assert!(sea.len() > 1000, "premise: the world has sea");
    let mut dev: Vec<f64> = sea.iter().map(|&i| ((ii.temperature[i] - ij.temperature[i]) as f64 - shift).abs()).collect();
    dev.sort_by(f64::total_cmp);
    let (median, worst) = (dev[dev.len() / 2], dev[dev.len() - 1]);
    eprintln!("sea ({} cells): |(ii - ij) - shift| median {median:.6} worst {worst:.5} C", sea.len());
    // Measured 2026-11-29: median 0.00012, worst 0.0064 C. The residue is below a hundredth of a degree and comes
    // from a stage after the base is read (not traced further); a second, per-cell term would show as degrees.
    assert!(median < 1e-3 && worst < 0.05, "the sea moved by the base shift and nothing else (median {median}, worst {worst})");
    let frozen_hi = |ws: &WorldState, m: &[f64]| {
        let c: Vec<usize> = (0..n).filter(|&i| m[i] >= 2000.0).collect();
        c.iter().filter(|&&i| ws.temperature[i] < 0.0).count() as f64 / c.len().max(1) as f64
    };
    let (f_off, f_ij) = (frozen_hi(&off, &m_off), frozen_hi(&ij, &m_ij));
    eprintln!("frozen share at and above 2 000 m: off {f_off:.3} ij {f_ij:.3}");
    assert!(f_ij > f_off, "high ground colder than before: {f_ij:.3} against {f_off:.3}");
}
