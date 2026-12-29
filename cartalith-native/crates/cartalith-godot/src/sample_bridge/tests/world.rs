//! The small world of the sampling tests: its rasters ([`Owned`]) and the view of them the sampling code takes.
//!
//! Compiled twice, by the tests of the sampling module and by `cartalith-godot`'s `sample_journey_tests.rs`, so both
//! plan over the same ground. Test code only.

use super::FieldRefs;

/// `state.climate` for the fixture worlds below — the Köppen view is
/// the only consumer, and it needs a whole `WeatherParams`. Values are
/// this port's own defaults (`cartalith_engine`'s), including
/// `terrain_wind_deflection`/`currents` at `false`, whose reasons are
/// documented on the fields themselves.
pub(super) static TEST_CLIMATE: cartalith_engine::ClimateInputParams =
    cartalith_engine::ClimateInputParams {
        lat_n: 40.0,
        lat_s: -10.0,
        equator_temp: 28.0,
        pole_temp: -20.0,
        lapse_rate: 6.5,
        albedo_k: 0.0,
        zonal_k: 1.0,
        wind_manual: false,
        wind_dir_deg: 0.0,
        press_k: 1.0,
        ocean_hum: 1.0,
        evap: 0.12,
        ocean: 1.0,
        rain_k: 1.0,
        rain_dep: 0.35,
        bulk_evap: true,
        // Two iterations, not the app's 70: these fixtures are 10x8, and
        // the Köppen view runs the weather model twice.
        w_iters: 2,
        terrain_wind_deflection: false,
        currents: false,
        current_k: 1.0,
        rain_bspline: false,
    };

/// A tiny, deterministic world: a diagonal ramp with a low corner, so
/// slope and aspect are non-degenerate and both land and water exist.
/// **Every substrate raster varies independently** -- an earlier version
/// shared one flat `0.5` buffer between stress/age/crust/resistance and
/// the Stress debug view came out a single flat colour, which is exactly
/// the "silently-empty golden output" failure this project's own working
/// rules warn about. The fixture is shaped to reach the code, not merely
/// to be non-empty.
pub(super) struct Owned {
    pub(super) field: Vec<f32>,
    pub(super) temp: Vec<f32>,
    pub(super) rain: Vec<f32>,
    pub(super) flow: Vec<f32>,
    pub(super) stress: Vec<f32>,
    pub(super) age: Vec<f32>,
    pub(super) crust: Vec<f32>,
    pub(super) resist: Vec<f32>,
    pub(super) volc: Vec<f32>,
    pub(super) shear: Vec<f32>,
    pub(super) plate: Vec<u16>,
    pub(super) mask: Vec<u8>,
    pub(super) btype: Vec<u8>,
    pub(super) wb: Vec<u8>,
    pub(super) terr: Vec<i32>,
    pub(super) order: Vec<i16>,
    /// Two capitals of two different factions, for the Contested-borders
    /// view — the only row that reads settlements rather than a raster.
    /// Placed at the first and last land cell in scan order (see
    /// `owned`), which on this fixture's diagonal ramp are the two ends
    /// of the one connected landmass, so the cost-distance sweep really
    /// does meet somewhere in the middle rather than leaving one of them
    /// unreachable.
    pub(super) caps: Vec<cartalith_civ::NamedSettlement>,
    pub(super) gw: usize,
    pub(super) gh: usize,
}

/// Builds the `owned(gw, gh)` fixture world described on [`Owned`]: a diagonal ramp with water
/// below `0.42`, every substrate raster varying independently, and two capitals of different
/// factions (needs a land cell, so `gw`/`gh` must be large enough to have at least one).
pub(super) fn owned(gw: usize, gh: usize) -> Owned {
    let n = gw * gh;
    let field: Vec<f32> = (0..n).map(|i| (((i % gw) + (i / gw)) as f32) / ((gw + gh) as f32)).collect();
    let wb: Vec<u8> = (0..n).map(|i| u8::from(field[i] < 0.42)).collect();
    let land: Vec<usize> = (0..n).filter(|&i| field[i] >= 0.42).collect();
    let cap = |i: usize, faction: i32, pop: u32| cartalith_civ::NamedSettlement {
        tid: 0,
        placement: cartalith_civ::SettlementPlacement {
            x: i % gw,
            y: i / gw,
            suit: 0.5,
            faction,
            capital: true,
            kind: cartalith_civ::SettlementKind::Capital,
            coastal: false,
        },
        name: format!("Cap{faction}"),
        pop,
    };
    // Unequal populations, so the frontier is not the symmetric
    // midpoint a bug in the weighting would also produce.
    let caps = vec![cap(land[0], 1, 15_000), cap(land[land.len() - 1], 2, 30_000)];
    Owned {
        caps,
        temp: (0..n).map(|i| 30.0 - (i / gw) as f32 * 2.0).collect(),
        rain: (0..n).map(|i| ((i % gw) as f32 / gw as f32).clamp(0.0, 1.0)).collect(),
        flow: (0..n).map(|i| (i % 13) as f32 * 4.0).collect(),
        // Signed, so `divColor`'s two arms both get drawn.
        stress: (0..n).map(|i| (i % 9) as f32 / 4.0 - 1.0).collect(),
        age: (0..n).map(|i| (i % 17) as f32 / 16.0).collect(),
        // Signed, so `build_lithology`'s oceanic-crust branch is reached.
        crust: (0..n).map(|i| (i % 5) as f32 / 2.0 - 1.0).collect(),
        // Straddles `res_hard` (0.55), so the hard-basement branch is
        // reached as well as the elevation/rain ones below it.
        resist: (0..n).map(|i| (i % 7) as f32 / 6.0).collect(),
        // Straddles `volc_th` (0.35).
        volc: (0..n).map(|i| (i % 11) as f32 / 10.0).collect(),
        // Shear, for `build_resource_potentials`' gold/silver veins --
        // straddles the same order of magnitude the reference's own
        // shear thresholds sit at.
        shear: (0..n).map(|i| (i % 8) as f32 / 7.0).collect(),
        plate: (0..n).map(|i| (i % 3) as u16).collect(),
        mask: (0..n).map(|i| u8::from(i % 11 == 0)).collect(),
        btype: (0..n).map(|i| (i % 6) as u8).collect(),
        terr: (0..n).map(|i| ((i % 7) as i32).min(6)).collect(),
        order: (0..n).map(|i| (i % 5) as i16).collect(),
        field,
        wb,
        gw,
        gh,
    }
}

/// Borrows an [`Owned`] fixture as the [`FieldRefs`] the code under test takes. `civ = false`
/// drops water bodies, territory and settlements, so civ-gated views report unavailable.
pub(super) fn view(o: &Owned, civ: bool) -> FieldRefs<'_> {
    FieldRefs {
        gw: o.gw,
        gh: o.gh,
        world: false,
        sea_level: 0.42,
        sea_floor: false,
        peak_m: 4000.0,
        map_width_km: 800.0,
        field: &o.field,
        temperature: &o.temp,
        rainfall: &o.rain,
        flow_discharge: &o.flow,
        stream_order: Some(&o.order),
        channel_recv: None,
        plate_id: &o.plate,
        boundary_mask: &o.mask,
        boundary_type: &o.btype,
        stress_field: &o.stress,
        age_field: &o.age,
        crust_field: &o.crust,
        resistance_field: &o.resist,
        volcanic_field: &o.volc,
        shear_field: &o.shear,
        water_bodies: if civ { Some(&o.wb) } else { None },
        territory: if civ { Some(&o.terr) } else { None },
        settlements: if civ { Some(&o.caps) } else { None },
        // Index 0 = Unclaimed, then the six `FACTION_RGB` defaults --
        // what `CivData::faction_rgb` produces for a roster with no
        // identity colours set, which is every roster at rest.
        faction_colors: if civ {
            let mut v = vec![(60u8, 60u8, 60u8)];
            v.extend_from_slice(&cartalith_civ::pipeline::FACTION_RGB);
            v
        } else {
            Vec::new()
        },
        lat_n: 40.0,
        lat_s: -10.0,
        equator_temp: 28.0,
        pole_temp: -20.0,
        tilt_deg: 23.4,
        rotation_hours: 24.0,
        lapse_rate: 6.5,
        wind_manual: false,
        wind_dir_deg: 0.0,
        press_k: 1.0,
        current_k: 1.0,
        climate: &TEST_CLIMATE,
        g: 1.0,
        seed: 24601,
        geology: Err("test fixture: no rock column"),
        civ_rock_column: false,
    }
}
