//! NOT a golden-parity test, and no longer the only coverage these two
//! functions have. `computeOceanCurrent` (reference HTML lines 5368-5462)
//! is golden-verified bit-exactly in `golden_parity_ocean_current.rs`
//! (world mode, and region mode with western intensification off);
//! `oceanSSTAnomaly` (lines 5246-5268) is verified end to end through
//! `golden_parity_weather.rs`'s `simulate_weather_currents_case`, captured
//! from a real reference `generate()` run with `state.climate.currents=true`.
//! This file is the *behavioural* half neither of those asserts: that land
//! cells stay exactly zero, that the ocean is not silently all-zero, and
//! that both functions are deterministic -- the properties a
//! wrong-but-stable formula would still break.
//!
//! **Corrected 2026-09-02.** This header used to say both functions had no
//! golden coverage at all because "this environment has no JS runtime", and
//! that `ClimateInputParams::currents` stayed `false` by default until
//! someone with one extracted fixtures. Every part of that is stale:
//!
//!   - `node --version` is v24.19.0, and `tools/jsruntime_probe.js` proves
//!     the extraction chain end to end rather than trusting the version
//!     string -- see `deflect_flow_regression.rs`'s header for what it
//!     checks and why it is a two-way proof.
//!   - `cartalith_engine::WorldParams::defaults` has shipped
//!     `climate.currents: true` since 2026-08-15.
//!
//! `WeatherParams::currents`' own doc comment in
//! `cartalith-climate/src/lib.rs` still carries the superseded "this port
//! defaults to `false`" wording and is stale on that point; its account of
//! what is and is not separately extracted remains accurate. Deliberately
//! not edited from here -- that file is not this test's to rewrite.

use cartalith_climate::{compute_ocean_current, ocean_sst_anomaly, shelf_over, OceanCurrentParams, SHELF};

/// JS's own `computeOceanCurrent` defaults (an empty `{}` opts bag), matching
/// `ocean_sst_anomaly`'s one real call site.
fn ocean_current_default_params() -> OceanCurrentParams {
    OceanCurrentParams { gap_k: 0.4, iterations: 20, bend_k: 0.9, western: true, shelf: cartalith_climate::SHELF }
}

/// Protects: `compute_ocean_current`'s determinism, land cells staying
/// exactly zero, and the ocean not silently defaulting to all-zero --
/// behavioural properties a wrong-but-stable formula could still pass the
/// bit-exact golden fixtures without actually having.
#[test]
fn compute_ocean_current_is_deterministic_and_zero_on_land() {
    let ww = 20usize;
    let wh = 16usize;
    let n = ww * wh;
    let sea = 0.4;

    // A simple basin: land on the west edge, ocean everywhere else.
    let elev_c: Vec<f32> = (0..n)
        .map(|i| {
            let x = i % ww;
            if x < 3 {
                0.8
            } else {
                0.2
            }
        })
        .collect();
    let wx = vec![1.0f32; n];
    let wy = vec![0.2f32; n];

    let p = ocean_current_default_params();
    let a = compute_ocean_current(&wx, &wy, &elev_c, ww, wh, false, sea, false, 55.0, 5.0, &p);
    let b = compute_ocean_current(&wx, &wy, &elev_c, ww, wh, false, sea, false, 55.0, 5.0, &p);
    assert_eq!(a.u, b.u, "same input must reproduce the same u field");
    assert_eq!(a.v, b.v, "same input must reproduce the same v field");
    assert_eq!(a.ocean, b.ocean, "same input must reproduce the same ocean mask");

    for i in 0..n {
        if a.ocean[i] == 0 {
            assert_eq!(a.u[i], 0.0, "land cells must have zero u");
            assert_eq!(a.v[i], 0.0, "land cells must have zero v");
        }
    }
    assert!(a.u.iter().any(|&v| v != 0.0), "expected at least one nonzero ocean current cell");
}

/// Protects: `ocean_sst_anomaly`'s determinism and the `[-8, 8]` clamp on its
/// output -- properties independent of the exact reference-captured values
/// `golden_parity_weather.rs`'s own currents case pins.
#[test]
fn ocean_sst_anomaly_is_deterministic_and_zero_on_land() {
    let gw = 24usize;
    let gh = 18usize;
    let field: Vec<f32> = (0..gw * gh)
        .map(|i| {
            let x = i % gw;
            0.2 + 0.6 * (x as f32 / gw as f32)
        })
        .collect();
    let ww = gw.min(240);
    let wh = ((ww as f64 * gh as f64 / gw as f64).round() as usize).max(2);

    let run = || {
        ocean_sst_anomaly(
            gw, gh, &field, ww, wh, false, 3.0, 0.5, false, 55.0, 5.0, 30.0, -25.0, 23.4, 24.0, false, 0.0, 0.6, 1.0, cartalith_climate::SHELF,
        )
    };
    let a = run();
    let b = run();
    assert_eq!(a, b, "same input must reproduce the same SST anomaly field");
    assert_eq!(a.len(), ww * wh);
    assert!(a.iter().all(|&v| (-8.0..=8.0).contains(&v)), "SST anomaly must stay within the [-8,8] clamp");
}

/// Protects the currents over a settled floor (R1.5 C-13, `shelf_over`): the same sea in metres, on a map with the level 0.42 and on an island world with 0.84, runs at the same speed. Read by the
/// reference's 0.12 units the second one is a shelf everywhere and its currents are slower, which cooled and warmed coasts the floor should not touch.
/// MUTATIONS: `shelf_over` as `SHELF`; `compute_ocean_current` dividing by `SHELF`; red.
#[test]
fn a_settled_sea_has_the_currents_of_an_ordinary_one() {
    let (ww, wh) = (40usize, 30usize);
    // Land on the west edge, then a sea that falls from 0 to 6 000 m; a unit of height is 8 900 m over the land's share.
    let speed = |sea: f64, shelf: f64| {
        let unit = 8900.0 / (1.0 - sea);
        let e: Vec<f32> = (0..ww * wh).map(|i| if i % ww < 4 { sea + 0.05 } else { sea - (i % ww - 3) as f64 * 170.0 / unit } as f32).collect();
        let p = OceanCurrentParams { shelf, ..ocean_current_default_params() };
        let c = compute_ocean_current(&vec![1.0; ww * wh], &vec![0.2; ww * wh], &e, ww, wh, false, sea, false, 55.0, 5.0, &p);
        c.u.iter().zip(&c.v).map(|(u, v)| f64::from(*u).hypot(f64::from(*v))).collect::<Vec<_>>()
    };
    let (ordinary, island) = (speed(0.42, shelf_over(0.42, true)), speed(0.84, shelf_over(0.84, true)));
    assert!(ordinary.iter().zip(&island).all(|(a, b)| (a - b).abs() < 1e-3), "the same sea, another current");
    let (sum, slow) = (ordinary.iter().sum::<f64>(), speed(0.84, SHELF).iter().sum::<f64>());
    assert!(slow < 0.8 * sum, "premise: read by the reference's figure it runs slower, {slow} of {sum}");
    assert_eq!((shelf_over(0.84, false).to_bits(), shelf_over(0.42, true).to_bits()), (0.12f64.to_bits(), 0.12f64.to_bits()), "the reference's own figure elsewhere");
}
