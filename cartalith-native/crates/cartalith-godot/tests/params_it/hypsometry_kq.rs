//! Ruling KQ (d) (owner, 2026-12-15): a world its km belts mostly protect keeps its lakes
//! (`WorldParams::hypsometry_kq`, `cartalith_terrain::hypsometry::remap_land_heights`' `refit_free`).
//!
//! Protects, on worlds generated from the app's own `params::defaults()` at the census's grid: seed 51203's Earth-like
//! 2 400 km world (belts over half its land) keeps the deep hollows the saturated fit lost, with the same land share; a
//! belt world whose median is reachable, and a shut gate and a Classic world whose medians are out of
//! reach, are bit-identical either way. Here and not in `cartalith-engine`, because the hollows depend on the app's whole
//! switch set (with only the relief and belt switches on, 51203 keeps 81 deep cells, not 1 200). The census is
//! `peak_refit_harness::measure_frozen_ki` (ignored).
use crate::params;
use cartalith_engine::{apply_world_structure_derivation, belt_zone_map, generate_terrain, resolve_peak, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::hypsometry::{spill_and_basin_weight, BasinGrid};

/// The app's world on the CPU at 384 x 246, `earth` as the New World dialog's Earth-like archetype (`ARCHETYPES`' `earth`
/// row) or Classic, with Ruling KQ's switch as `kq` says.
fn world(seed: i32, km: f64, earth: bool, kq: bool) -> WorldParams {
    let mut p = params::defaults();
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (384, 246, seed, km, false);
    if earth {
        p.world_structure = WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        apply_world_structure_derivation(&mut p);
    }
    p.hypsometry_kq = kq;
    // CB-9 pin (2026-12-21): these tests are about the belts-off remap (Ruling LA (an): `hypsometry_kq` does not run
    // under `belt_causal`), and `params::defaults` has the causal belts on since CB-9; held off so the literals below
    // (measured 2026-12-15, belts off) keep their meaning.
    (p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock) = (false, false, false);
    resolve_peak(&mut p);
    p
}

/// Land cells deeper under their fill level than the lake classifier's depth.
fn deep_pooled(ws: &WorldState, p: &WorldParams) -> usize {
    let (fill, _) = spill_and_basin_weight(&ws.field, ws.sea_level, &[], BasinGrid { gw: p.gw, gh: p.gh, wrap: p.world });
    (0..ws.field.len()).filter(|&i| ws.field[i] as f64 > ws.sea_level && (fill[i] - ws.field[i]) as f64 > cartalith_civ::LAKE_DEPTH).count()
}

/// Protects: the fix reaches generation. Measured 2026-12-15: 1 deep cell off, 1 203 on.
/// MUTATION: `false` for `p.hypsometry_kq && belt_rock.is_some()` at `level_land`'s call in `generate_terrain_inner`.
#[test]
fn a_mostly_protected_belt_world_keeps_its_deep_hollows() {
    let (pa, pb) = (world(51203, 2400.0, true, false), world(51203, 2400.0, true, true));
    let (a, b) = (generate_terrain(&pa), generate_terrain(&pb));
    let (da, db) = (deep_pooled(&a, &pa), deep_pooled(&b, &pb));
    eprintln!("deep pooled cells: off {da} on {db}");
    assert!(da < 50, "premise: the saturated fit loses them ({da})");
    assert!(db > 800, "the hollows are kept: {db} deep cells against {da}");
    let land = |ws: &WorldState| ws.field.iter().filter(|&&h| h as f64 > ws.sea_level).count() as f64 / ws.field.len() as f64;
    assert!((land(&a) - land(&b)).abs() < 0.005, "the land share holds: {} against {}", land(&a), land(&b));
}

/// Protects: the switch's reach. MUTATIONS: `belt_rock.is_some()` dropped at the call (seed 1's shut gate and
/// Classic 707 at 800 km, whose stamped belts put their medians out of reach, move), or the `GAMMA_MAX` test dropped in `remap_land_heights` (707 at
/// 2 400 km, gamma 1.64, moves), and this goes red.
#[test]
fn reachable_medians_shut_belts_and_classic_worlds_do_not_move() {
    let same = |off: &WorldParams, on: &WorldParams| generate_terrain(off).field == generate_terrain(on).field;
    assert!(belt_zone_map(&world(707, 2400.0, true, true)).is_some(), "premise: 707 draws its belts");
    assert!(same(&world(707, 2400.0, true, false), &world(707, 2400.0, true, true)), "a reachable median is fitted as before");
    // Out of reach, but Ruling KF's gate kept the stamps (1 at 800 km), or no World Structure at all (707 at 800 km).
    assert!(belt_zone_map(&world(1, 800.0, true, true)).is_none(), "premise: seed 1's 800 km window draws no km belts");
    assert!(same(&world(1, 800.0, true, false), &world(1, 800.0, true, true)), "no km belts, no refit");
    assert!(same(&world(707, 800.0, false, false), &world(707, 800.0, false, true)), "a Classic world never reads the switch");
}
