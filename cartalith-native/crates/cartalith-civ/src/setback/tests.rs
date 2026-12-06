//! CS-1's tests of the hazard test (Ruling HS): [`super::land_bits`], [`super::cliff_top`], [`super::fine_grid`] and
//! [`super::exposure`] at their boundaries, and [`super::setback_ctx`] on a hand-built world with an exposed and a
//! sheltered shore. Every boundary is a literal, so a changed constant or a flipped comparison turns one red.

use super::*;

/// Test helper: a land cell far from the sea (500 m), 50 m up, exposed, with no cliff, flood, wetland or landform reason: every bit off, so a test turns exactly one on.
fn cell() -> LandCell {
    LandCell { sea_m: 500.0, ground_m: 50.0, exposed: true, h_surge_m: H_SURGE_M, sheltered_surge_m: None, cliff_m: f64::INFINITY, flood: 0.0, wetland: false, landform: 0 }
}

/// Protects: the surge bit is set only for ground below 4 m within 100 m of an exposed sea (3.99 m and 100 m in, 4.0 m
/// and 100.01 m out) and never on a sheltered shore (Ruling HS).
#[test]
fn surge_is_low_ground_within_a_hundred_metres_of_an_exposed_sea() {
    let low = LandCell { sea_m: 100.0, ground_m: 3.99, ..cell() };
    assert_eq!(land_bits(&low), SURGE);
    assert_eq!(land_bits(&LandCell { sea_m: 100.01, ..low }), 0, "past 100 m");
    assert_eq!(land_bits(&LandCell { ground_m: 4.0, ..low }), 0, "4 m is above the band");
    assert_eq!(land_bits(&LandCell { exposed: false, ..low }), 0, "a sheltered shore has no surge band (Ruling HS)");
}

/// Protects: Ruling IX point 2: with a sheltered band given, ground under it within 100 m of a sheltered sea has the
/// surge bit (1.99 m under a 2 m band in; 2.0 m out; 100.01 m out), and an exposed shore still reads the full height
/// (3.99 m in), never the sheltered one.
#[test]
fn a_sheltered_shore_reads_its_own_surge_band() {
    let sheltered = LandCell { sea_m: 100.0, ground_m: 1.99, exposed: false, sheltered_surge_m: Some(2.0), ..cell() };
    assert_eq!(land_bits(&sheltered), SURGE);
    assert_eq!(land_bits(&LandCell { ground_m: 2.0, ..sheltered }), 0, "2 m is above a 2 m band");
    assert_eq!(land_bits(&LandCell { sea_m: 100.01, ..sheltered }), 0, "past 100 m");
    assert_eq!(land_bits(&LandCell { exposed: true, ground_m: 3.99, ..sheltered }), SURGE, "exposed: the full 4 m");
}

/// Protects: the cliff, marsh, floodplain and wetland bits at their boundaries: a cliff within 50 m and not at 50.5 m, flood
/// over 0.55 and not at it, wetland and landform 6 each setting their bits, landform 1 alone setting none, and `cliff_top`'s
/// 15 m / 22 m thresholds.
#[test]
fn cliff_marsh_floodplain_and_wetland_bits() {
    assert_eq!(land_bits(&LandCell { cliff_m: 50.0, ..cell() }), CLIFF);
    assert_eq!(land_bits(&LandCell { cliff_m: 50.5, ..cell() }), 0);
    assert_eq!(land_bits(&LandCell { flood: 0.56, ..cell() }), MARSH | FLOODPLAIN, "flood over 0.55");
    assert_eq!(land_bits(&LandCell { flood: 0.55, ..cell() }), 0, "0.55 itself is the line, not over it");
    assert_eq!(land_bits(&LandCell { wetland: true, ..cell() }), MARSH | WETLAND);
    assert_eq!(land_bits(&LandCell { landform: 6, ..cell() }), FLOODPLAIN);
    assert_eq!(land_bits(&LandCell { landform: 1, ..cell() }), 0, "a cliff class alone is no reason away from the sea");
    assert!(cliff_top(22.0, 15.0, 0, 22.0) && cliff_top(22.0, 0.0, 1, 22.0));
    assert!(!cliff_top(22.0, 14.9, 0, 22.0) && !cliff_top(22.5, 15.0, 0, 22.0));
}

/// Protects: `fine_grid` accepts 625 m cells (and a 2 048-cell 800 km world's 390.6 m) and refuses 625.5 m and the 384-cell
/// world's 2 083 m, the boundary the hazard test needs to read a town box.
#[test]
fn a_grid_of_625_metre_cells_is_fine_and_coarser_is_not() {
    assert!(fine_grid(625.0) && fine_grid(800_000.0 / 2048.0));
    assert!(!fine_grid(625.5) && !fine_grid(800_000.0 / 384.0));
}

/// Protects: `exposure` is the wet share of the half-disc facing the given direction (1 facing all water, 0 facing land) and
/// `None` when the half-disc holds under one cell, never a plausible 0.
#[test]
fn exposure_is_the_wet_share_of_the_half_disc_in_front() {
    // Water everywhere east of x = 10: the half-disc facing east from (10, 10) is all water, facing west none.
    let wet = |i: i64, _: i64| i >= 10;
    assert_eq!(exposure((10.0, 10.0), (1.0, 0.0), 3.0, &wet), Some(1.0));
    assert_eq!(exposure((10.0, 10.0), (-1.0, 0.0), 3.0, &wet), Some(0.0));
    assert_eq!(exposure((10.0, 10.0), (1.0, 0.0), 0.5, &wet), None, "no cell in a half-disc under one cell");
}

/// A 64 x 64 world of 625 m cells (40 km), sea from row 39 down (0.30 under a 0.42 sea), land flat 0.5 m above it
/// at 1 000 m a unit; the ocean classified (exposed) or not (no ocean to face: sheltered).
fn world(ocean: bool) -> (Vec<f32>, Vec<u8>) {
    let (mut field, mut wb) = (vec![0.4205f32; 64 * 64], vec![0u8; 64 * 64]);
    for y in 39..64 {
        for x in 0..64 {
            field[y * 64 + x] = 0.30;
            wb[y * 64 + x] = u8::from(ocean);
        }
    }
    (field, wb)
}

/// Test helper: the setback context for the `world` fixture over a 77 by 57 town raster of 22 m cells with sea from row 40, exposed or sheltered by `ocean`.
fn ctx(ocean: bool) -> SetbackCtx {
    ctx_with(ocean, false, 0.4205)
}

/// [`ctx`] with `urban_sheltered_surge` as given and the land at field height `land` (0.4205: 0.5 m above the sea).
fn ctx_with(ocean: bool, sheltered_surge: bool, land: f32) -> SetbackCtx {
    // The town's own raster: 77 x 57 cells of 22 m, sea from row 40 (as the host's water context would say).
    let mut open = vec![0u8; 77 * 57];
    open[40 * 77..].iter_mut().for_each(|v| *v = 1);
    ctx_of(ocean, sheltered_surge, land, false, open, true)
}

/// [`ctx_with`] over any town raster `open` (1 = open water), with `urban_coast_any_sea` as given and `coast_box`
/// as the host's 2 % test would answer for it.
fn ctx_of(ocean: bool, sheltered_surge: bool, land: f32, any_sea: bool, open: Vec<u8>, coast_box: bool) -> SetbackCtx {
    let (mut field, wb) = world(ocean);
    field.iter_mut().filter(|v| **v > 0.42).for_each(|v| *v = land);
    let w = UrbanWorld {
        field: &field,
        flow: &[],
        water_bodies: &wb,
        order: None,
        river_polys: &[],
        gw: 64,
        gh: 64,
        sea_level: 0.42,
        map_width_km: 40.0,
        flow_thresh: 1.0,
        world_seed: 1,
        river_kind_from_map: false,
        map_water: None,
    };
    let f = SetbackFields { coast: true, river: true, flood: vec![0.0; 64 * 64], wetland: vec![0; 64 * 64], landform: vec![0; 64 * 64], metres_per_unit: 1000.0, h_surge_m: H_SURGE_M, sheltered_surge, coarse_terrace: false, landing: false, any_sea, harbour_reach: false, sea_quay: false, port_near_market: false };
    let water = WaterCtx { mw: 77, mh: 57, cell_m: 22.0, open_water: Some(open), ..Default::default() };
    setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, coast_box, true)
}

/// Protects: on the fixture, the town raster marks sea cells, sets the surge bit from the shore out to about 100 m (row 35 in, row 34
/// out), reads the ground height above the sea, and sets no surge bit anywhere when no ocean faces the town.
#[test]
fn the_raster_reads_the_surge_band_on_an_exposed_shore_and_none_on_a_sheltered_one() {
    let sc = ctx(true);
    assert!(sc.fine && sc.coast);
    let at = |j: usize| sc.bits[j * 77 + 38];
    assert_eq!(at(40) & SEA, SEA);
    // Row 39 is 11 m from the sea's edge, row 35 99 m, row 34 121 m.
    assert_eq!(sc.sea_m[39 * 77 + 38], 11.0);
    assert_eq!(at(35), SURGE);
    assert_eq!(at(34), 0);
    assert!((sc.ground_m[30 * 77 + 38] - 0.5).abs() < 1e-3, "flat land 0.5 m up: {}", sc.ground_m[30 * 77 + 38]);
    let sheltered = ctx(false);
    assert!(sheltered.bits.iter().all(|&b| b & SURGE == 0), "no ocean in front: no surge band");
}

/// Protects: Ruling IX point 2 through `setback_ctx` (`urban_sheltered_surge`): on a sheltered shore land 1.9 m up
/// (under half of 4 m) has the surge band out to 100 m with the switch on and none with it off; land 2.1 m up has
/// none either way there, though an exposed shore still bands it (under the full 4 m); and the switch moves nothing
/// on an exposed shore. The 2 m line between 1.9 and 2.1 is the literal half of the literal 4.
#[test]
fn a_sheltered_shore_takes_half_the_surge_height_with_its_switch() {
    let at = |sc: &SetbackCtx, j: usize| sc.bits[j * 77 + 38];
    let low = ctx_with(false, true, 0.4219);
    assert_eq!((at(&low, 35), at(&low, 34)), (SURGE, 0), "1.9 m up, sheltered, switch on: banded to 100 m");
    assert!(ctx_with(false, false, 0.4219).bits.iter().all(|&b| b & SURGE == 0), "switch off: Ruling HS, no band");
    assert!(ctx_with(false, true, 0.4221).bits.iter().all(|&b| b & SURGE == 0), "2.1 m up is above half of 4 m");
    assert_eq!(at(&ctx_with(true, true, 0.4221), 35), SURGE, "exposed: 2.1 m is under the full 4 m");
    assert_eq!(ctx_with(true, true, 0.4205).bits, ctx(true).bits, "the switch moves nothing on an exposed shore");
}

/// Test helper: a town raster whose only sea is columns 30 to 46 from row `row` down, 34 cells or fewer of 4 389
/// (under the badge's 2 %), straight below the box centre's cell (38, 28).
fn sliver(row: usize) -> Vec<u8> {
    let mut open = vec![0u8; 77 * 57];
    for j in row..57 {
        open[j * 77 + 30..j * 77 + 47].iter_mut().for_each(|v| *v = 1);
    }
    open
}

/// Protects: Ruling IY item 2 through `setback_ctx` (`urban_coast_any_sea`). A box under 2 % sea
/// (`coast_box` false) is coastal to the rule with the switch on where its sea is within 600 m of the box centre
/// (sea from row 55: the centre cell's 27 cells of 22 m less half a cell, 583 m) and not where it is past it (row
/// 56: 605 m); with the switch off, the coastal switch off, or no sea by the box's own count, never; and a box
/// over 2 % is coastal either way.
/// The distances are literals worked from the raster, not read back from the cap.
#[test]
fn a_box_with_any_sea_within_the_cap_is_coastal_with_its_switch() {
    let coast = |any_sea: bool, row: usize, coast_box: bool| ctx_of(true, false, 0.4205, any_sea, sliver(row), coast_box);
    let near = coast(true, 55, false);
    assert_eq!(near.sea_m[28 * 77 + 38], 583.0, "the fixture's centre-to-sea distance");
    assert!(near.coast, "583 m: inside the cap, coastal with the switch on");
    assert!(!coast(false, 55, false).coast, "the switch off: Ruling HS, the 2 % test alone");
    let far = coast(true, 56, false);
    assert_eq!(far.sea_m[28 * 77 + 38], 605.0);
    assert!(!far.coast, "605 m: past the cap, not coastal");
    assert!(coast(false, 56, true).coast && coast(true, 56, true).coast, "a box over 2 % is coastal whatever the switch");
    // No sea at all: never coastal, and the distance is no number.
    let dry = ctx_of(true, false, 0.4205, true, vec![0u8; 77 * 57], false);
    assert!(!dry.coast && dry.sea_m.iter().all(|d| d.is_infinite()));
    // The line itself, as literals (the cap is `cartalith_urban::setback::COAST_CAP_M`, the owner's 600 m).
    assert!(sliver_coastal(600.0) && !sliver_coastal(600.5));
    // The coastal switch off: the rider alone makes no town coastal.
    let (field, wb) = world(true);
    let w = UrbanWorld { field: &field, flow: &[], water_bodies: &wb, order: None, river_polys: &[], gw: 64, gh: 64, sea_level: 0.42, map_width_km: 40.0, flow_thresh: 1.0, world_seed: 1, river_kind_from_map: false, map_water: None };
    let water = WaterCtx { mw: 77, mh: 57, cell_m: 22.0, open_water: Some(sliver(55)), ..Default::default() };
    assert!(!setback_ctx(&w, &SetbackFields { any_sea: true, metres_per_unit: 1000.0, ..Default::default() }, &water, 32.0, 37.0, 1700.0, 1250.0, false, true).coast);
    // A box whose own count holds no sea (`sea_box` false: its raster's open water is not the sea the badge counts)
    // is not coastal, however near that water is.
    let f = SetbackFields { coast: true, any_sea: true, metres_per_unit: 1000.0, ..Default::default() };
    assert!(setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, false, true).coast, "the control: the same call with sea in the box");
    assert!(!setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, false, false).coast);
}

/// Protects: Ruling IZ item 2's switch reaches the layout (`SetbackFields::harbour_reach` to
/// `SetbackCtx::harbour_reach`, where `cartalith_urban::generate` reads it): on only with the field on, whatever
/// the other riders say. A dropped or cross-wired line in [`setback_ctx`] turns this red.
#[test]
fn the_harbour_reach_switch_reaches_the_towns_context() {
    let (field, wb) = world(true);
    let w = UrbanWorld { field: &field, flow: &[], water_bodies: &wb, order: None, river_polys: &[], gw: 64, gh: 64, sea_level: 0.42, map_width_km: 40.0, flow_thresh: 1.0, world_seed: 1, river_kind_from_map: false, map_water: None };
    let water = WaterCtx { mw: 77, mh: 57, cell_m: 22.0, open_water: Some(sliver(56)), ..Default::default() };
    let ctx = |f: SetbackFields| setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, false, true);
    assert!(ctx(SetbackFields { harbour_reach: true, metres_per_unit: 1000.0, ..Default::default() }).harbour_reach);
    assert!(!ctx(SetbackFields { coast: true, river: true, landing: true, any_sea: true, coarse_terrace: true, sheltered_surge: true, metres_per_unit: 1000.0, ..Default::default() }).harbour_reach);
}

/// Protects: Ruling JA's two switches reach the layout (`SetbackFields::sea_quay` and `::port_near_market` to the
/// `SetbackCtx` fields of the same names, where `cartalith_urban::generate` reads them): each on only with its own
/// field on. A dropped or cross-wired line in [`setback_ctx`] turns this red.
#[test]
fn the_ruling_ja_switches_reach_the_towns_context() {
    let (field, wb) = world(true);
    let w = UrbanWorld { field: &field, flow: &[], water_bodies: &wb, order: None, river_polys: &[], gw: 64, gh: 64, sea_level: 0.42, map_width_km: 40.0, flow_thresh: 1.0, world_seed: 1, river_kind_from_map: false, map_water: None };
    let water = WaterCtx { mw: 77, mh: 57, cell_m: 22.0, open_water: Some(sliver(56)), ..Default::default() };
    let ctx = |f: SetbackFields| setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, false, true);
    let pair = |c: cartalith_urban::setback::SetbackCtx| (c.sea_quay, c.port_near_market);
    assert_eq!(pair(ctx(SetbackFields { sea_quay: true, metres_per_unit: 1000.0, ..Default::default() })), (true, false));
    assert_eq!(pair(ctx(SetbackFields { port_near_market: true, metres_per_unit: 1000.0, ..Default::default() })), (false, true));
    assert_eq!(pair(ctx(SetbackFields { coast: true, river: true, landing: true, any_sea: true, harbour_reach: true, metres_per_unit: 1000.0, ..Default::default() })), (false, false));
}

/// Protects: [`SetbackFields::build`] hands each of [`SetbackSwitches`]' switches to its own field: with exactly one
/// switch on, exactly that field is on (a swapped or dropped switch turns one row red), on an 8 x 8 land grid.
#[test]
fn build_carries_each_switch_to_its_own_field() {
    let n = 64;
    let (field, zero, wb) = (vec![0.6f32; n], vec![0.0f32; n], vec![0u8; n]);
    let flags = |sw: SetbackSwitches| {
        let f = SetbackFields::build(&field, &zero, &zero, &zero, &wb, 8, 8, 0.42, false, 40.0, 5_000.0, sw);
        (f.coast, f.river, f.sheltered_surge, f.coarse_terrace, f.landing, f.any_sea, f.harbour_reach)
    };
    let s = SetbackSwitches::default();
    assert_eq!(flags(s), (false, false, false, false, false, false, false));
    // Ruling JA: the two switches past the seven-field tuple, each to its own field.
    let ja = |sw: SetbackSwitches| {
        let f = SetbackFields::build(&field, &zero, &zero, &zero, &wb, 8, 8, 0.42, false, 40.0, 5_000.0, sw);
        (f.sea_quay, f.port_near_market, f.harbour_reach)
    };
    assert_eq!(ja(SetbackSwitches { sea_quay: true, ..s }), (true, false, false));
    assert_eq!(ja(SetbackSwitches { port_near_market: true, ..s }), (false, true, false));
    assert_eq!(flags(SetbackSwitches { coast: true, ..s }), (true, false, false, false, false, false, false));
    assert_eq!(flags(SetbackSwitches { river: true, ..s }), (false, true, false, false, false, false, false));
    assert_eq!(flags(SetbackSwitches { sheltered_surge: true, ..s }), (false, false, true, false, false, false, false));
    assert_eq!(flags(SetbackSwitches { coarse_terrace: true, ..s }), (false, false, false, true, false, false, false));
    assert_eq!(flags(SetbackSwitches { landing: true, ..s }), (false, false, false, false, true, false, false));
    assert_eq!(flags(SetbackSwitches { any_sea: true, ..s }), (false, false, false, false, false, true, false));
    assert_eq!(flags(SetbackSwitches { harbour_reach: true, ..s }), (false, false, false, false, false, false, true));
}

/// Protects: Ruling IX point 3's switch reaches the town's raster: `SetbackFields::coarse_terrace` is
/// `SetbackCtx::coarse_walk`, off by default (a fixture with it off must not walk on a coarse grid).
#[test]
fn the_coarse_terrace_switch_reaches_the_raster() {
    assert!(!ctx(true).coarse_walk, "off unless the fields carry it");
    let (field, wb) = world(true);
    let w = UrbanWorld { field: &field, flow: &[], water_bodies: &wb, order: None, river_polys: &[], gw: 64, gh: 64, sea_level: 0.42, map_width_km: 40.0, flow_thresh: 1.0, world_seed: 1, river_kind_from_map: false, map_water: None };
    let f = SetbackFields { river: true, coarse_terrace: true, ..Default::default() };
    let water = WaterCtx { mw: 77, mh: 57, cell_m: 22.0, ..Default::default() };
    let sc = setback_ctx(&w, &f, &water, 32.0, 37.0, 1700.0, 1250.0, false, false);
    assert!(sc.coarse_walk && !sc.landing, "each switch reaches its own flag");
    // CS-3's switch likewise (`SetbackFields::landing` is `SetbackCtx::landing`), and not the walk's.
    let sc = setback_ctx(&w, &SetbackFields { river: true, landing: true, ..Default::default() }, &water, 32.0, 37.0, 1700.0, 1250.0, false, false);
    assert!(sc.landing && !sc.coarse_walk);
}
