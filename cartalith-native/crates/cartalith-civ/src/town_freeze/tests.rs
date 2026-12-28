//! Tests of the frozen-town pure half (`TOWN_LAYOUT_SAVE_SCOPE.md` TL-0, TL-1, TL-4): synthetic worlds only, so
//! another lane's world-generation change cannot move these literals; the 64-town census over real worlds is
//! `cartalith-godot`'s `town_layout_census` (`#[ignore]`d, a measurement).

use super::*;
use crate::urban_adapter::{UrbanWorld, run_layout, um_place_context_with};
use crate::{NamedSettlement, SettlementKind, SettlementPlacement};

/// A 64 x 64 synthetic world: land rising north, a sea from row 48 down, one river column at `x == 20` with a
/// traced polyline and Strahler order 3, so the six fixture sites span landlocked, river and coastal kinds.
/// Judgement: the same shape `urban_adapter`'s own tests use, plus the river polyline those tests omit.
struct World {
    field: Vec<f32>,
    flow: Vec<f32>,
    water_bodies: Vec<u8>,
    order: Vec<i16>,
    rivers: Vec<Vec<(f64, f64)>>,
}

/// The synthetic world's width in cells; the whole fixture is 64 x 64 so a generation-side change cannot move these literals.
const GW: usize = 64;
/// The synthetic world's height in cells (see [`GW`]).
const GH: usize = 64;

impl World {
    /// Builds the synthetic world: land rising north with a small ripple, sea from row 48 down, one traced river along column 20.
    fn new() -> Self {
        let mut field = vec![0.0f32; GW * GH];
        let mut flow = vec![0.0f32; GW * GH];
        let mut order = vec![0i16; GW * GH];
        for y in 0..GH {
            for x in 0..GW {
                let h = 0.75 - 0.10 * (y as f32 / (GH - 1) as f32) + 0.01 * ((x as f32) * 0.7).sin();
                field[y * GW + x] = if y >= 48 { 0.30 } else { h };
                if x == 20 && y < 48 {
                    flow[y * GW + x] = 5_000.0;
                    order[y * GW + x] = 3;
                }
            }
        }
        let rivers = vec![(0..49).map(|y| (20.5, y as f64 + 0.5)).collect()];
        Self { field, flow, water_bodies: vec![0u8; GW * GH], order, rivers }
    }

    /// The [`UrbanWorld`] view of this fixture: sea level 0.42, a 40 km map, world seed 7, and the map's own river test (`river_kind_from_map`).
    fn world(&self) -> UrbanWorld<'_> {
        UrbanWorld {
            field: &self.field,
            flow: &self.flow,
            water_bodies: &self.water_bodies,
            order: Some(&self.order),
            river_polys: &self.rivers,
            gw: GW,
            gh: GH,
            sea_level: 0.42,
            map_width_km: 40.0,
            flow_thresh: 1_000.0,
            world_seed: 7,
            river_kind_from_map: true,
            map_water: None,
        }
    }
}

/// A non-capital, inland town placement at cell `(x, y)` with `pop`, named "Fixture", for the layouts these tests freeze.
fn settlement(tid: u64, x: usize, y: usize, pop: u32) -> NamedSettlement {
    NamedSettlement {
        tid,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind: SettlementKind::Town, coastal: false },
        name: "Fixture".into(),
        pop,
    }
}

/// The app's switch values as literals (`cartalith_engine::params::defaults`, 2026-11-22), so a default flipping
/// there does not move these fixtures: everything on except burgage and parallel streets; no drawn river curve.
fn app_switches<'a>() -> PlaceOverrides<'a> {
    PlaceOverrides {
        wall_hug: true,
        riverbank: true,
        street_village: true,
        market_scale: true,
        harbour_front: true,
        market_road_bank: true,
        water_widen: true,
        town_bridge_search: true,
        ..Default::default()
    }
}

/// The fixture towns of scope §4.1: a hamlet, a walled landlocked town, a fortified city, a coastal town, a
/// river town and a stretched river town, and since rules v2 (Ruling HM) a river town laid round the drawn edge. Each as `(name, layout)`.
///
/// Laid out once per test run and shared: ten tests read the same nineteen towns. A test that changes a town takes its
/// own from [`lay_fixtures`].
fn fixtures() -> &'static [(&'static str, UrbanLayout)] {
    static LAID: std::sync::OnceLock<Vec<(&'static str, UrbanLayout)>> = std::sync::OnceLock::new();
    LAID.get_or_init(lay_fixtures)
}

/// Lays out [`fixtures`]' towns.
fn lay_fixtures() -> Vec<(&'static str, UrbanLayout)> {
    let w = World::new();
    let uw = w.world();
    let others = [(21.0, 38.0, 6_000.0), (50.0, 8.0, 200.0)];
    let base = app_switches();
    let walled = PlaceOverrides { walls_override: Some(true), ..base };
    let fort = PlaceOverrides { walls_override: Some(true), fortified_trait: true, ..base };
    let stretch = PlaceOverrides { river_stretch: Some(&others), ..base };
    // Ruling HM (rules v2): a river town on the river's own cell, given the map's drawn river half a cell
    // (312 m) wide and laid round its east edge plus 30 m (0.3 cells = 187.5 m from the centreline).
    let drawn = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] }];
    let bank = PlaceOverrides { river_smooth: Some(&drawn), origin: Some(crate::urban_adapter::BankOrigin { at: (20.3, 30.0), river_m: 187.5 }), ..base };
    // Ruling HN (rules v3): the coastal town again, with the host's test of the map's drawn water saying the
    // sea's edge is a straight shore 300 m south of its cell (0.48 cells of 625 m), not the fixture's own coast.
    let shore = |_x: f64, y: f64| y > 47.0 + 300.0 / 625.0;
    let uw_map = UrbanWorld { map_water: Some(&shore), ..w.world() };
    // Ruling HQ (rules v4): the bank river town again with the map's river drawn a whole cell (625 m) wide, laid round
    // its east edge plus 30 m (0.55 cells = 343.75 m from the centreline): wider than a town bridges.
    let wide = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![1.0; w.rivers[0].len()] }];
    let ferry = PlaceOverrides { river_smooth: Some(&wide), origin: Some(crate::urban_adapter::BankOrigin { at: (20.55, 30.0), river_m: 343.75 }), ..base };
    let cases: [(&str, NamedSettlement, PlaceOverrides); 8] = [
        ("hamlet", settlement(1, 50, 8, 200), base),
        ("walled town", settlement(2, 45, 12, 4_000), walled),
        ("fortified city", settlement(3, 40, 20, 15_000), fort),
        ("coastal town", settlement(4, 34, 47, 3_000), base),
        ("river town", settlement(5, 21, 30, 5_000), base),
        ("stretched river town", settlement(6, 21, 38, 6_000), stretch),
        ("bank river town", settlement(7, 20, 30, 5_000), bank),
        ("bank town on a river too wide to bridge", settlement(9, 20, 30, 5_000), ferry),
    ];
    let mut out: Vec<(&'static str, UrbanLayout)> = cases
        .into_iter()
        .map(|(n, s, o)| {
            let ctx = um_place_context_with(&uw, &s, &[], &o);
            (n, run_layout(&ctx, None).unwrap_or_else(|| panic!("{n} lays out")))
        })
        .collect();
    let ctx = um_place_context_with(&uw_map, &settlement(8, 34, 47, 3_000), &[], &base);
    out.push(("coastal town on the map's shore", run_layout(&ctx, None).expect("the map-shore town lays out")));
    // Ruling HS (rules v6): the coastal town again with both setback switches on, over hand-set fields: no flood,
    // no wetland, no landform class, 1 000 m a field unit (so the fixture's step from 0.65 to the 0.30 sea at row 48
    // is a cliff), no ocean classified (a sheltered shore: no surge band).
    let fields = setback_fields();
    let sb = PlaceOverrides { setback: Some(&fields), ..base };
    let ctx = um_place_context_with(&uw, &settlement(10, 34, 47, 3_000), &[], &sb);
    out.push(("coastal town with the setback", run_layout(&ctx, None).expect("the setback town lays out")));
    // PS-6 (rules v8): the bank river town again, walled, with `urban_parallel_streets` on: a town with a grain, so
    // its hash pins PS-2, fix E and PS-6's switch-on path (`the_parallel_fixture_has_a_grain`).
    let par = PlaceOverrides { parallel_streets: true, walls_override: Some(true), ..bank };
    let ctx = um_place_context_with(&uw, &settlement(11, 20, 30, 5_000), &[], &par);
    out.push(("walled bank town with parallel streets", run_layout(&ctx, None).expect("the parallel town lays out")));
    // Ruling IB (rules v10): the map-shore town again, walled, with the map's sea drawn [`SHORE_NEAR_M`] south of its
    // cell and the map's drawn river widths handed over too, as the app does with `civ.bank_sites` (so the layout
    // takes the bank rules): its wall along the drawn shore is set on that shore
    // (`cartalith_urban::wallhug::settle_on_shore`; `the_shore_fixture_walls_on_the_drawn_shore`).
    let near = |_x: f64, y: f64| y > 47.0 + SHORE_NEAR_M / 625.0;
    let uw_near = UrbanWorld { map_water: Some(&near), ..w.world() };
    let ctx = um_place_context_with(&uw_near, &settlement(12, 34, 47, 3_000), &[], &shore_walled(&drawn));
    out.push(("walled coastal town on the map's shore", run_layout(&ctx, None).expect("the walled map-shore town lays out")));
    // TL-5 (rules v12): the bank river town again with `urban_snap_inputs` on: its world-derived reals at the digest's
    // precision (`snap_world_inputs`), so its hash pins the switch-on path.
    let ctx = um_place_context_with(&uw, &settlement(13, 20, 30, 5_000), &[], &bank_with(&drawn, true));
    out.push(("bank river town with snapped inputs", run_layout(&ctx, None).expect("the snapped bank town lays out")));
    // CS-3 (rules v16): a coastal hamlet with no quay on the map-shore world, with `urban_landing` on: its hash pins
    // the hard (`a_quayless_coastal_hamlet_lands_on_a_hard_at_the_drawn_shore`).
    out.push(("coastal hamlet with a hard", hard_hamlet(true)));
    // Ruling IY item 2 (rules v18): a hamlet whose box holds a cove of sea under the badge's 2 %, within the cap of
    // its centre, with `urban_coast_any_sea` on: its hash pins the sliver path
    // (`a_hamlet_with_a_sliver_of_sea_in_reach_is_coastal_to_the_rule`).
    out.push(("hamlet with a sliver of sea in reach", sliver_hamlet(true).1));
    // Ruling IZ item 2 (rules v19): a hamlet whose box holds a cove past walking reach of its market, with
    // `urban_harbour_reach` on: its hash pins a town left without harbour works
    // (`a_hamlet_past_walking_reach_of_its_cove_lays_no_harbour_works`).
    out.push(("hamlet with a cove out of reach", far_cove_hamlet(true)));
    // The town census reds (rules v20): the walled bank town with a second river drawn through its box, with
    // `urban_water_cuts` on: its hash pins the switch-on path (`the_water_cuts_fixture_moves_with_the_switch`).
    out.push(("walled confluence bank town with water cuts", wide_cuts(true)));
    // Ruling JB (rules v21): a hamlet on an islet with `urban_water_edges` on: its hash pins the small plan laid there
    // (`a_hamlet_on_an_islet_lays_a_small_plan_there`).
    out.push(("hamlet on an islet", islet_hamlet(true, 0.44).1.expect("the islet hamlet lays out")));
    // FX-10c (rules v31): the one kind of town that is rotated, with a road, so its hash pins the rotation's maths
    // (`the_rotated_fixture_turns_on_a_last_bit`).
    let ctx = rotated_town();
    out.push(("rotated river town on an imported world", run_layout(&ctx, None).expect("the rotated town lays out")));
    out
}

/// FX-10c's fixture (rules v31): a river town on a world with no river network, as an imported heightmap gives, whose
/// box holds no water: the only case where `um_terrain_orient` turns a town. The river is a run of high-flow cells two
/// to the west of the town, one column further east every two rows; one road leaves the town to the north-east.
/// `urban_snap_inputs` is off, so the road's rotated points reach the generator to the last bit.
fn rotated_town() -> UrbanContext {
    let mut w = World::new();
    w.flow = vec![0.0; GW * GH];
    for y in 10..30 {
        w.flow[y * GW + RIVER_X + y / 2] = 5_000.0;
    }
    let uw = UrbanWorld { order: None, river_polys: &[], ..w.world() };
    let road = crate::Way {
        tid: 0,
        pts: vec![(40.0, 20.0), (46.0, 17.0), (58.0, 9.0)],
        brks: vec![],
        km: 15.0,
        name: "Fixture Road".into(),
        way_type: crate::WayType::Road,
        a_idx: 0,
        b_idx: 1,
        hidden: false,
    };
    um_place_context_with(&uw, &settlement(19, 40, 20, 4_000), std::slice::from_ref(&road), &app_switches())
}

/// [`rotated_town`]'s river column at row 0. Chosen so that std `atan2` and `js_atan2` differ on its axis (measured on
/// Windows, 2026-12-22): on most rivers they agree, and the fixture would pin nothing.
const RIVER_X: usize = 28;

/// Protects: the nineteenth fixture's purpose (FX-10c): its town is really rotated, has a road, and has no water in its
/// box, and one last bit of its angle is another town, so its pinned hash holds the rotation to our own maths.
/// MUTATION: `um_terrain_orient`'s river return back to `vy.atan2(vx)` moves the pinned hash (red on Windows).
#[test]
fn the_rotated_fixture_turns_on_a_last_bit() {
    let ctx = rotated_town();
    assert!(ctx.water.is_none() && ctx.orient != 0.0 && ctx.primary_paths.is_some(), "not a rotated, dry town with a road");
    let turned = UrbanContext { orient: f64::from_bits(ctx.orient.to_bits() + 1), ..ctx.clone() };
    let lay = |c: &UrbanContext| layout_hash(&encode(&run_layout(c, None).expect("lays out")));
    assert_ne!(lay(&ctx), lay(&turned));
}

/// The town census reds' fixture (rules v20): the walled bank river town (the map's river drawn half a cell wide,
/// laid round its east edge plus 30 m) with a second river drawn through its box, 0.7 cells (437.5 m) south of its
/// cell and 0.15 cells (94 m) wide, as at a confluence; laid out with `urban_water_cuts` as given. Of the placements
/// tried (the second river 0.6 and 0.3 cells north, 0.2, 0.4 and 0.7 south, 0.15 and 0.3 cells wide) this one and
/// the 0.3-wide one at 0.7 south are the two the switch moves; the others lay the same town either way.
fn wide_cuts(on: bool) -> UrbanLayout {
    let w = World::new();
    let drawn = [
        crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] },
        crate::urban_adapter::DrawnRiver { pts: vec![(17.0, 30.7), (24.0, 30.7)], ranks: Vec::new(), widths: vec![0.15; 2] },
    ];
    let o = PlaceOverrides { river_smooth: Some(&drawn), origin: Some(crate::urban_adapter::BankOrigin { at: (20.3, 30.0), river_m: 187.5 }), walls_override: Some(true), water_cuts: on, ..app_switches() };
    let ctx = um_place_context_with(&w.world(), &settlement(14, 20, 30, 5_000), &[], &o);
    run_layout(&ctx, None).expect("the walled confluence bank town lays out")
}

/// Protects: the rules-v19 fixture pins something: the walled confluence bank town is laid out differently with
/// `urban_water_cuts` on than off (measured 2026-12-06: its streets keep a second primary through the wall, so two
/// gates against one, 393 street edges against 389, 6 375 people housed against 6 406), else its pinned hash would
/// only repeat the switch-off path. MUTATION: the generator's `opts.bank_sites && opts.water_cuts` branch and the wet
/// sweep's `cuts` read as `false` give the switch-off layout (red).
#[test]
fn the_water_cuts_fixture_moves_with_the_switch() {
    let (on, off) = (wide_cuts(true), wide_cuts(false));
    assert_eq!((off.wall.gates.len(), on.wall.gates.len()), (1, 2), "a second gate with the switch on");
    assert_ne!(layout_hash(&encode(&on)), layout_hash(&encode(&off)), "another layout");
}

/// Protects: the twelfth fixture's purpose (Ruling IB): its wall is laid parallel to the shore the City Viewer draws
/// (`drawn_town_shore` of its open-water raster) or to the map's drawn shore, two vertices or more at one distance
/// from it within the 30 m reach, so its pinned hash covers the shore settle.
#[test]
fn the_shore_fixture_walls_on_the_drawn_shore() {
    let w = World::new();
    let shore = |_x: f64, y: f64| y > 47.0 + SHORE_NEAR_M / 625.0;
    let uw = UrbanWorld { map_water: Some(&shore), ..w.world() };
    let drawn = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] }];
    let ctx = um_place_context_with(&uw, &settlement(12, 34, 47, 3_000), &[], &shore_walled(&drawn));
    let water = ctx.water.as_ref().expect("water");
    assert!(!water.shore.is_empty(), "the map's drawn shore reached the town");
    let c = &water.ctx;
    let mut segs = cartalith_urban::wallhug::drawn_town_shore(c.open_water.as_deref().expect("open water"), c.mw, c.mh, c.cell_m);
    segs.extend_from_slice(&water.shore);
    let l = run_layout(&ctx, None).expect("lays out");
    let ring = l.wall.ring.as_deref().expect("walled");
    // Laid along the shore: two or more vertices at one distance from it, within the 30 m reach (a metre where the
    // shore is free, further where a waterfront street stands between the wall and the water; 21.77 m here).
    let d: Vec<f64> = ring.iter().map(|&p| segs.iter().map(|&(a, b)| cartalith_urban::geom::dist_pt_seg(p, a, b)).fold(f64::INFINITY, f64::min)).collect();
    let on = d.iter().filter(|&&x| x <= 30.0 && d.iter().filter(|&&y| (x - y).abs() < 1e-6).count() >= 2).count();
    assert!(on >= 2, "{d:?}");
}

/// Ruling IB's twelfth fixture: how far south of its cell's centre the map draws the sea's straight shore, metres
/// (the map-shore fixture's is 300 m, beyond its wall's reach). Fixture judgement: near enough that the wall's south
/// side stands within the settle's 30 m reach of it.
const SHORE_NEAR_M: f64 = 25.0;

/// The twelfth fixture's overrides: the app's switches, walled, with `drawn` as the map's drawn rivers.
fn shore_walled<'a>(drawn: &'a [crate::urban_adapter::DrawnRiver]) -> PlaceOverrides<'a> {
    PlaceOverrides { walls_override: Some(true), river_smooth: Some(drawn), ..app_switches() }
}

/// Protects: the eleventh fixture's purpose: it is laid out with a grain (`UrbanLayout::parallel`'s field), so its
/// pinned hash covers the switch-on path, and it is walled. A fixture with no grain would pin a switch-off layout.
#[test]
fn the_parallel_fixture_has_a_grain() {
    let f = fixtures();
    let (_, l) = f.iter().find(|(n, _)| *n == "walled bank town with parallel streets").expect("the eleventh fixture");
    assert!(l.parallel.as_ref().is_some_and(|p| p.field.is_some()), "no grain");
    assert!(l.wall.ring.is_some(), "not walled");
}

/// The hand-set fields of the setback fixture (see `fixtures`).
fn setback_fields() -> crate::setback::SetbackFields {
    crate::setback::SetbackFields { coast: true, river: true, flood: vec![0.0; GW * GH], wetland: vec![0; GW * GH], landform: vec![0; GW * GH], metres_per_unit: 1_000.0, h_surge_m: crate::setback::H_SURGE_M, sheltered_surge: false, coarse_terrace: false, landing: false, any_sea: false, harbour_reach: false, sea_quay: false, port_near_market: false }
}

/// Protects: TL-0's bar: [`URBAN_RULES_VERSION`] and the twelve fixture towns' canonical hashes are committed literals
/// (six until rules v2, whose change, Ruling HM, moves no town that is not laid round a drawn edge: the first six
/// hashes are v1's, unchanged through v5; "bank river town" is the town v2 added, moved by v3 and by v4, not by v5;
/// the map-shore town is the one v3, Ruling HN, added: its sea edge is the map's drawn shore, unmoved by v4 and v5;
/// and the town on a river too wide to bridge is v4's, Ruling HQ: it crosses by ferry, moved by v5, Ruling HU, whose
/// ferried streets keep their dry parts). The tenth is v6's, Ruling HS: the coastal town with both setback switches
/// on, whose rule's layout the housing guard refuses, so its hash is the coastal town's own
/// (`the_setback_fixture_keeps_the_reference_where_the_rule_houses_too_few`); v6 moved none of the nine. v7 (Ruling HZ) moves none of the ten: a set-back town seeks its crossing only
/// where the guard refused it for fewer, which no fixture does. v8 (PS-6) moves none of the ten (each is laid out with
/// `urban_parallel_streets` off) and adds the eleventh, the walled bank town with a grain. v9 (Ruling IB) moves none of
/// the eleven: its bridge-road gates and its hug exemption act only where a wall stands between a grained town's market
/// and its crossing, which the eleventh's does not (`cartalith_urban::setback::tests` pins that path). v10 (Ruling IB,
/// the shore-wall staircase) moves the three laid round the drawn river's edge ("bank river town", the town on a river
/// too wide to bridge, the walled bank town with parallel streets: their walls along the river are laid along its
/// channel), none of the other eight, and adds the twelfth, the map-shore town walled with the sea drawn 25 m
/// south of its cell, whose wall it lays along the drawn shore. v11 (2(a)/(c)) moves none of the twelve: it acts only
/// with `urban_river_smooth` on, where a sea-carried river or a merged `parallel_of` run is met, which no fixture does.
/// v12 (TL-5, `urban_snap_inputs`) moves none of the twelve (each is laid out with the switch off) and adds the
/// thirteenth, the bank river town with its inputs snapped to the digest's precision.
/// v13 (2026-12-05, the sea reach's join) moves none of the thirteen: it acts only with `urban_river_smooth` on, where a
/// drawn curve runs past a sea-carried river's raw end, which no fixture does.
/// v14 (2026-12-06, Ruling IX point 2) moves none of the thirteen: it acts only with `urban_sheltered_surge` on, which
/// no fixture's fields carry (`setback_fields`).
/// v15 (2026-12-06, Ruling IX point 3) moves none of the thirteen: it acts only with `urban_coarse_terrace` on, on a
/// coarse grid, which no fixture's fields carry.
/// v16 (2026-12-06, CS-3) moves none of the thirteen: it acts only with `urban_landing` on, which none of their
/// fields carry, and adds the fourteenth, a coastal hamlet with no quay and the switch on, whose hash pins its hard.
/// v17 (2026-12-06, the coarse grid's housing guard) moves none of the fourteen: each is laid out on a fine grid.
/// v18 (2026-12-06, Ruling IY item 2) moves none of the fourteen: it acts only with `urban_coast_any_sea` on, which
/// none of their fields carry, and adds the fifteenth, a hamlet with a cove under 2 % of its box and the switch on.
/// v19 (2026-12-06, Ruling IZ item 2) moves none of the fifteen: it acts only with `urban_harbour_reach` on, which
/// none of their fields carry, and adds the sixteenth, a hamlet with a cove past walking reach and the switch on.
/// v20 (2026-12-06, the town census reds) moves none of the sixteen: it acts only with `urban_water_cuts` on, which
/// none of their overrides carry, and adds the seventeenth, the walled confluence bank town with the switch on.
/// v21 (2026-12-06, Ruling JB) moves none of the seventeen: it acts only with `urban_water_edges` on, which none of
/// their overrides carry, and adds the eighteenth, a hamlet on an islet with the switch on.
/// v22 (2026-12-06, Ruling JA) moves none of the eighteen: it acts only with `urban_sea_quay` or
/// `urban_port_near_market` on, which none of their fields carry (`setback_fields`); its two paths are pinned by
/// `cartalith_urban`'s `a_river_town_by_the_sea_also_gets_a_sea_quay` and
/// `a_hamlets_far_river_port_moves_to_the_markets_bank`, and the sea quay's row by
/// `a_sea_quay_survives_the_freeze`.
/// v23 (2026-12-06, Ruling JD item 2) moves none of the eighteen: it acts only with `urban_port_near_market` on,
/// which none of their fields carry; its path is pinned by `cartalith_urban`'s
/// `a_moved_river_port_stands_at_the_drawn_river_edge`.
/// v24 (2026-12-06, Ruling JE) moves none of the eighteen: it acts only with `urban_port_near_market` on, which none
/// of their fields carry; its paths are pinned by `cartalith_urban`'s
/// `a_river_port_stands_at_the_edge_of_a_river_drawn_narrower_than_its_line`,
/// `a_moved_ports_quay_points_across_a_drawn_river_from_the_market_are_dropped` and the `drawn_edge` tests.
/// v25 (2026-12-07, Ruling JH) moves none of the eighteen: it acts only with `urban_port_near_market` on, which none
/// of their fields carry; its path is pinned by `cartalith_urban`'s `a_drawn_edge_quay_that_loses_quay_streets_is_not_kept`.
/// v26 (2026-12-07, `urban_junction_nearest`) moves none of the eighteen: it acts only with `junction_nearest` on, which
/// none of them sets (`app_switches`); its path is pinned by `urban_adapter`'s
/// `at_a_junction_the_switch_binds_the_run_nearest_the_town`.
/// v27 (2026-12-20, the straight-shore wall) moves none of the eighteen: it acts only on a shore run that neither the
/// line on the shore nor the one offset behind its furthest street could lay, which none of them has; its path is
/// pinned by `cartalith_urban`'s `a_shore_wall_behind_a_waterfront_street_runs_straight`.
/// v28, v29 and v30 (2026-12-20, the straight-shore wall's follow-up, third and fourth rounds) move none of the
/// eighteen, for the same reason: each changes only that last candidate; its paths are pinned by the same test and its neighbours in
/// `wallhug/tests.rs`. The hashes below are the v25 values, unchanged.
/// v31 (2026-12-22, FX-10c) moves none of the eighteen, since none is rotated, and adds the nineteenth, a rotated
/// town with a road on a world without a river network (`the_rotated_fixture_turns_on_a_last_bit`).
/// v32 (2026-12-23, FX-10d, the generator on our own maths) moves 7 of the nineteen: the walled town, the walled coastal town, the rotated
/// river town and four hamlets. A last digit decides near ties.
/// A behavioural change to the generator or the adapter moves a hash and turns this red; mutating the version alone
/// turns it red too. The fix for a red here is to bump the version **and** re-pin the hashes in the same change
/// (scope §4.1, R5).
#[test]
fn the_rules_version_and_fixture_hashes_are_pinned() {
    let got: Vec<(&str, String)> = fixtures().iter().map(|(n, l)| (*n, layout_hash(&encode(l)))).collect();
    let want: (u32, [(&str, &str); 19]) = (
        32,
        [
            ("hamlet", "eb38849fa20c43db"),
            ("walled town", "213f0c745731b6bb"),
            ("fortified city", "901c5e055bdb2723"),
            ("coastal town", "dd5837456e1f0bca"),
            ("river town", "e4e55c3ac40ff4e6"),
            ("stretched river town", "cf58aeec8b057fde"),
            ("bank river town", "8b8eb6316404cb6f"),
            ("bank town on a river too wide to bridge", "efc128d7333b5584"),
            ("coastal town on the map's shore", "d58a334ae8e9cdb3"),
            ("coastal town with the setback", "dd5837456e1f0bca"),
            ("walled bank town with parallel streets", "0b334fcb4fc679f7"),
            ("walled coastal town on the map's shore", "945c4b9dda365d05"),
            ("bank river town with snapped inputs", "59b3cf824351f084"),
            ("coastal hamlet with a hard", "5049344983e3cad4"),
            ("hamlet with a sliver of sea in reach", "674012bed1e4ee85"),
            ("hamlet with a cove out of reach", "71217e5b51c096af"),
            ("walled confluence bank town with water cuts", "35d981584943e09b"),
            ("hamlet on an islet", "72054effdef80c97"),
            ("rotated river town on an imported world", "d26c7bebc535a6c9"),
        ],
    );
    assert_eq!((URBAN_RULES_VERSION, got.iter().map(|(n, h)| (*n, h.as_str())).collect::<Vec<_>>()), (want.0, want.1.to_vec()));
}

/// Protects: the six fixtures are what they say (non-empty, the site kinds spread), so the pin above is not a hash
/// of six empty towns (`CLAUDE.md`'s silently-empty rule).
#[test]
fn the_fixtures_span_the_site_kinds_and_are_not_empty() {
    let f = fixtures();
    for (n, l) in f {
        assert!(!l.edges.is_empty() && !l.buildings.is_empty(), "{n} is empty");
    }
    let kinds: std::collections::BTreeSet<&str> = f.iter().map(|(_, l)| l.site_kind.as_str()).collect();
    assert!(kinds.len() >= 3, "fixture site kinds {kinds:?}");
    assert!(f.iter().any(|(_, l)| l.wall.ring.is_some()), "no walled fixture");
    // The stretched fixture's context carries a stretch plan, so `run_layout` judges it (Ruling FQ lays it out up to
    // three times); the verdict on this synthetic river keeps the plain box, which is still the stretched path.
    let w = World::new();
    let others = [(21.0, 38.0, 6_000.0), (50.0, 8.0, 200.0)];
    let o = PlaceOverrides { river_stretch: Some(&others), ..app_switches() };
    assert!(um_place_context_with(&w.world(), &settlement(6, 21, 38, 6_000), &[], &o).site_box.is_some(), "the stretched fixture has no plan");
}

/// Protects: TL-1's codec bar on the fixtures: decode(encode(l)) re-encodes to the identical value (so a load then a
/// save writes the same bytes), and every vertex the shell draws comes back within half a quantum (0.05 m).
#[test]
fn decode_of_encode_re_encodes_identically_and_within_half_a_quantum() {
    for (n, l) in fixtures() {
        let e = encode(&l);
        let d = decode(&e).unwrap_or_else(|err| panic!("{n}: {err}"));
        assert_eq!(canonical(&encode(&d)), canonical(&e), "{n}: re-encode differs");
        let mut worst = 0.0f64;
        let mut eat = |a: &[Vec2], b: &[Vec2]| {
            assert_eq!(a.len(), b.len(), "{n}: vertex count");
            for (p, q) in a.iter().zip(b) {
                worst = worst.max((p.x - q.x).abs()).max((p.y - q.y).abs());
            }
        };
        for (a, b) in l.buildings.iter().zip(&d.buildings) {
            eat(&a.poly, &b.poly);
            eat(&a.ridge, &b.ridge);
        }
        for (a, b) in l.parcels.iter().zip(&d.parcels) {
            eat(&a.poly, &b.poly);
        }
        for (a, b) in l.edges.iter().zip(&d.edges) {
            eat(&[a.a, a.b], &[b.a, b.b]);
            assert_eq!(a.cls, b.cls);
        }
        for (a, b) in l.blocks.iter().zip(&d.blocks) {
            eat(a, b);
        }
        eat(&l.water_poly, &d.water_poly);
        eat(&l.river, &d.river);
        eat(&[l.market, l.pin], &[d.market, d.pin]);
        if let (Some(a), Some(b)) = (&l.wall.ring, &d.wall.ring) {
            eat(a, b);
        }
        assert_eq!(l.wall.ring.is_some(), d.wall.ring.is_some());
        assert_eq!(l.edges.len(), d.edges.len());
        assert_eq!(l.buildings.len(), d.buildings.len());
        assert_eq!(l.details.len(), d.details.len());
        assert_eq!(l.faith_sites.len(), d.faith_sites.len());
        assert_eq!(l.orient.to_bits(), d.orient.to_bits(), "{n}: orient must be exact");
        // The fixtures' sites are not rotated (orient 0), so a turned copy proves the bits survive (it rotates the town).
        let mut turned = decode(&e).expect("decodes");
        turned.orient = 0.734_567_891_234_5;
        assert_eq!(decode(&encode(&turned)).expect("decodes").orient.to_bits(), 0.734_567_891_234_5f64.to_bits(), "{n}: a turned town keeps its angle");
        assert_eq!(l.street_len.to_bits(), d.street_len.to_bits());
        assert!(worst <= 0.05 + 1e-9, "{n}: worst vertex error {worst} m");
    }
}

/// Protects: the fingerprint: moving one building vertex by one quantum moves the hash; the hash is 16 hex digits.
#[test]
fn layout_hash_moves_on_one_vertex() {
    let (_, l) = &fixtures()[1];
    let h = layout_hash(&encode(&l));
    assert_eq!(h.len(), 16);
    let mut l2 = decode(&encode(&l)).expect("decodes");
    l2.buildings[0].poly[0].x += 0.1;
    assert_ne!(layout_hash(&encode(&l2)), h);
}

/// Protects: scope §4.2's rounding tier: equal forms pass; one vertex flipped by one step passes; a building moved
/// by a metre fails; a changed string fails.
#[test]
fn within_rounding_accepts_a_flip_and_refuses_a_move() {
    let (_, l) = &fixtures()[1];
    let a = encode(&l);
    assert!(within_rounding(&a, &a));
    let mut flip = decode(&a).expect("decodes");
    flip.buildings[3].poly[1].x += 0.1;
    assert!(within_rounding(&a, &encode(&flip)), "a one-step flip must read as the same town");
    let mut moved = decode(&a).expect("decodes");
    for p in &mut moved.buildings[3].poly {
        p.x += 1.0;
    }
    assert!(!within_rounding(&a, &encode(&moved)), "a 1 m move must read as changed");
    let mut renamed = decode(&a).expect("decodes");
    renamed.site_kind = "elsewhere".into();
    assert!(!within_rounding(&a, &encode(&renamed)));
}

/// Protects: TL-0's `site_hash` bar: it moves when a water-mask cell, a terrain cell, a route end or a primary-path
/// point moves (the four mutants of scope §8), and not when nothing moves.
#[test]
fn site_hash_moves_on_each_world_input() {
    let w = World::new();
    let uw = w.world();
    let s = settlement(5, 21, 30, 5_000);
    let ctx = um_place_context_with(&uw, &s, &[], &app_switches());
    let h = site_hash(&ctx);
    assert_eq!(h, site_hash(&um_place_context_with(&uw, &s, &[], &app_switches())), "deterministic");
    let mut c = um_place_context_with(&uw, &s, &[], &app_switches());
    let wc = &mut c.water.as_mut().expect("a river site has water").ctx;
    wc.mask[0] ^= 1;
    assert_ne!(site_hash(&c), h, "a water-mask cell");
    let mut c = um_place_context_with(&uw, &s, &[], &app_switches());
    c.terrain.as_mut().expect("terrain").grid[0] += 0.001;
    assert_ne!(site_hash(&c), h, "a terrain cell");
    let mut c = um_place_context_with(&uw, &s, &[], &app_switches());
    c.route_ends = Some(vec![Vec2 { x: 1.0, y: 2.0 }]);
    let h1 = site_hash(&c);
    assert_ne!(h1, h, "route ends present");
    c.route_ends = Some(vec![Vec2 { x: 1.0, y: 2.5 }]);
    assert_ne!(site_hash(&c), h1, "a route end moved");
    let mut c = um_place_context_with(&uw, &s, &[], &app_switches());
    c.primary_paths = Some(vec![vec![Vec2 { x: 3.0, y: 4.0 }, Vec2 { x: 30.0, y: 40.0 }]]);
    let h2 = site_hash(&c);
    assert_ne!(h2, h, "a primary path");
    c.primary_paths = Some(vec![vec![Vec2 { x: 3.0, y: 4.0 }, Vec2 { x: 30.0, y: 41.0 }]]);
    assert_ne!(site_hash(&c), h2, "a primary-path point");
}

/// Protects: the switch record: twenty-four names (Ruling HM added `civ_bank_origin`, Ruling HS the two setback switches,
/// TL-5 `urban_snap_inputs`, Ruling IX `urban_sheltered_surge`, `urban_coarse_terrace` and `urban_landing`, Ruling IY `urban_coast_any_sea`, Ruling IZ `urban_harbour_reach`, the town census reds `urban_water_cuts`, Ruling JB `urban_water_edges`), read from the overrides as in effect, and a switch absent from an
/// older recipe reads as off (scope §4.1, §7 MUST).
#[test]
fn switch_record_and_absent_as_off() {
    let o = app_switches();
    let r = switch_record(&o, true);
    assert_eq!(r.len(), 27);
    // 2026-12-07: `urban_junction_nearest`, recorded as the overrides hold it.
    assert_eq!((r.get("urban_junction_nearest"), switch_record(&PlaceOverrides { junction_nearest: true, ..o }, true).get("urban_junction_nearest")), (Some(&false), Some(&true)));
    // Ruling JB: `urban_water_edges`, recorded as the overrides hold it.
    assert_eq!((r.get("urban_water_edges"), switch_record(&PlaceOverrides { water_edges: true, ..o }, true).get("urban_water_edges")), (Some(&false), Some(&true)));
    // The town census reds: `urban_water_cuts`, recorded as the overrides hold it.
    assert_eq!((r.get("urban_water_cuts"), switch_record(&PlaceOverrides { water_cuts: true, ..o }, true).get("urban_water_cuts")), (Some(&false), Some(&true)));
    assert_eq!(r.get("urban_snap_inputs"), Some(&false), "TL-5: off unless the overrides say so");
    assert_eq!(switch_record(&PlaceOverrides { snap_inputs: true, ..o }, true).get("urban_snap_inputs"), Some(&true));
    assert_eq!(r.get("civ_bank_origin"), Some(&false), "Ruling HM: no origin, not laid round the drawn edge");
    assert_eq!((r.get("urban_coastal_setback"), r.get("urban_floodplain_setback")), (Some(&false), Some(&false)), "Ruling HS: no fields, not in effect");
    let fields = crate::setback::SetbackFields { coast: true, river: false, ..Default::default() };
    let sb = switch_record(&PlaceOverrides { setback: Some(&fields), ..o }, true);
    assert_eq!((sb.get("urban_coastal_setback"), sb.get("urban_floodplain_setback")), (Some(&true), Some(&false)));
    // Ruling IX point 2: off with no fields and with fields that do not carry it; on only where the fields do.
    assert_eq!((r.get("urban_sheltered_surge"), sb.get("urban_sheltered_surge")), (Some(&false), Some(&false)));
    let half = crate::setback::SetbackFields { sheltered_surge: true, ..fields.clone() };
    assert_eq!(switch_record(&PlaceOverrides { setback: Some(&half), ..o }, true).get("urban_sheltered_surge"), Some(&true));
    // Ruling IX point 3: likewise, and each of the two reads its own field.
    assert_eq!((r.get("urban_coarse_terrace"), sb.get("urban_coarse_terrace")), (Some(&false), Some(&false)));
    let walk = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { coarse_terrace: true, ..fields.clone() }), ..o }, true);
    assert_eq!((walk.get("urban_coarse_terrace"), walk.get("urban_sheltered_surge")), (Some(&true), Some(&false)));
    // CS-3: `urban_landing` likewise.
    assert_eq!((r.get("urban_landing"), walk.get("urban_landing")), (Some(&false), Some(&false)));
    let hard = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { landing: true, ..fields.clone() }), ..o }, true);
    assert_eq!((hard.get("urban_landing"), hard.get("urban_coarse_terrace")), (Some(&true), Some(&false)));
    // Ruling IY item 2: `urban_coast_any_sea` likewise.
    assert_eq!((r.get("urban_coast_any_sea"), hard.get("urban_coast_any_sea")), (Some(&false), Some(&false)));
    let any = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { any_sea: true, ..fields.clone() }), ..o }, true);
    assert_eq!((any.get("urban_coast_any_sea"), any.get("urban_landing")), (Some(&true), Some(&false)));
    // Ruling IZ item 2: `urban_harbour_reach` likewise.
    assert_eq!((r.get("urban_harbour_reach"), any.get("urban_harbour_reach")), (Some(&false), Some(&false)));
    let reach = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { harbour_reach: true, ..fields.clone() }), ..o }, true);
    assert_eq!((reach.get("urban_harbour_reach"), reach.get("urban_coast_any_sea")), (Some(&true), Some(&false)));
    // Ruling JA: `urban_sea_quay` and `urban_port_near_market` likewise, each its own field.
    assert_eq!((r.get("urban_sea_quay"), r.get("urban_port_near_market"), reach.get("urban_sea_quay")), (Some(&false), Some(&false), Some(&false)));
    let sq = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { sea_quay: true, ..fields.clone() }), ..o }, true);
    assert_eq!((sq.get("urban_sea_quay"), sq.get("urban_port_near_market"), sq.get("urban_harbour_reach")), (Some(&true), Some(&false), Some(&false)));
    let pm = switch_record(&PlaceOverrides { setback: Some(&crate::setback::SetbackFields { port_near_market: true, ..fields.clone() }), ..o }, true);
    assert_eq!((pm.get("urban_sea_quay"), pm.get("urban_port_near_market")), (Some(&false), Some(&true)));
    let moved = PlaceOverrides { origin: Some(crate::urban_adapter::BankOrigin { at: (1.0, 1.0), river_m: 90.0 }), ..o };
    assert_eq!(switch_record(&moved, true).get("civ_bank_origin"), Some(&true));
    assert_eq!(r.get("urban_wall_hug"), Some(&true));
    assert_eq!(r.get("urban_parallel_streets"), Some(&false));
    assert_eq!(r.get("urban_river_stretch"), Some(&false));
    assert_eq!(r.get("urban_river_kind_map"), Some(&true));
    let mut older = r.clone();
    older.remove("urban_parallel_streets");
    assert!(switch_diff(&older, &r).is_empty(), "an absent off switch is not a difference");
    let mut now = r.clone();
    now.insert("urban_parallel_streets".into(), true);
    assert_eq!(switch_diff(&older, &now), vec!["urban_parallel_streets".to_string()]);
}

/// Protects: scope §7's damage rows at the codec: a missing member, a string index out of range and a node index
/// out of range each decode to an error, never a panic or a partial town.
#[test]
fn damaged_geometry_is_an_error_not_a_town() {
    let (_, l) = &fixtures()[0];
    let e = encode(&l);
    let mut a = e.clone();
    a.as_object_mut().expect("object").remove("buildings");
    assert!(decode(&a).is_err());
    let mut b = e.clone();
    b["strs"] = json!([]);
    assert!(decode(&b).is_err());
    let mut c = e.clone();
    c["edges"][0] = json!(1_000_000);
    assert!(decode(&c).is_err());
    assert!(decode(&json!("not an object")).is_err());
}

/// Protects: TL-4's anchor arithmetic: a pin chosen inside a building binds to it and [`anchor_point`] puts it back
/// within half a quantum; re-attaching to the identical layout keeps the same feature; a ground pin never
/// re-attaches; a pin on a street keeps its position along the street.
#[test]
fn anchors_round_trip_and_reattach_to_the_same_town() {
    let (_, l) = &fixtures()[1];
    let b = &l.buildings[7];
    let p = Vec2 { x: centroid(&b.poly).x + 0.3, y: centroid(&b.poly).y - 0.2 };
    let a = choose_anchor(&l, p);
    assert_eq!(a.kind, FeatKind::Building);
    let back = anchor_point(&l, &a).expect("in range");
    assert!(len(sub(back, p)) <= 0.08, "anchor point off by {}", len(sub(back, p)));
    assert_eq!(reattach(&l, &a, &l).map(|x| x.fid), Some(a.fid));
    let far = Vec2 { x: -500.0, y: -500.0 };
    let g = choose_anchor(&l, far);
    assert_eq!(g.kind, FeatKind::Ground);
    assert_eq!(reattach(&l, &g, &l), None);
    let e = &l.edges[0];
    let mid = Vec2 { x: (e.a.x + e.b.x) / 2.0, y: (e.a.y + e.b.y) / 2.0 };
    let s = choose_anchor(&l, mid);
    if s.kind == FeatKind::Street {
        assert!(s.u.is_some());
        assert!(len(sub(anchor_point(&l, &s).expect("in range"), mid)) <= 0.08);
    }
}

/// Protects: the gate rule of scope §4.4: a gate re-attaches by bearing from the market within 15 degrees, and a
/// gate rotated 40 degrees about the market does not.
#[test]
fn gates_reattach_by_bearing() {
    let l = fixtures().iter().find(|(_, l)| l.wall.gates.len() >= 2).map(|(_, l)| l).expect("a walled fixture with gates");
    let g = l.wall.gates[0].pt;
    let a = choose_anchor(&l, g);
    assert_eq!(a.kind, FeatKind::Gate);
    let mut turned = decode(&encode(&l)).expect("decodes");
    let spin = |deg: f64, t: &mut UrbanLayout| {
        let mk = t.market;
        for gt in &mut t.wall.gates {
            let d = rot(sub(gt.pt, mk), deg.to_radians());
            gt.pt = add(mk, Vec2 { x: d.x * 1.5, y: d.y * 1.5 });
        }
    };
    spin(10.0, &mut turned);
    assert_eq!(reattach(&l, &a, &turned).map(|x| x.fid), Some(Some(0)), "10 degrees and 1.5x out: same gate");
    // One gate only, so no other gate can stand in: 14 degrees round re-attaches, 20 degrees does not.
    let one = |deg: f64| {
        let mut t = decode(&encode(&l)).expect("decodes");
        t.wall.gates.truncate(1);
        spin(deg, &mut t);
        reattach(&l, &a, &t).map(|x| x.fid)
    };
    assert_eq!(one(14.0), Some(Some(0)), "14 degrees: within the 15 degree bar");
    assert_eq!(one(20.0), None, "20 degrees: outside the bar, detached");
}


/// Protects: that rules v4's ninth fixture reaches Ruling HQ's ferry rule (so its pinned hash covers the path): the
/// bank town on a river drawn 625 m wide has one `ferry` detail, and still has it after a freeze (encode, decode).
/// MUTATION: no ferry detail emitted (`generate.rs`) turns it red.
#[test]
fn the_fixture_on_a_river_too_wide_to_bridge_crosses_by_ferry() {
    let f = fixtures();
    let (_, l) = f.iter().find(|(n, _)| *n == "bank town on a river too wide to bridge").expect("the fixture");
    let ferries = l.details.iter().filter(|d| d.kind == "ferry").count();
    assert_eq!(ferries, 1, "one ferry");
    // A frozen ferry town keeps its ferry: the codec interns the detail kind it reads back.
    let back = decode(&encode(l)).expect("decodes");
    assert_eq!(back.details.iter().filter(|d| d.kind == "ferry").count(), 1, "the ferry survives a freeze");
}

/// Protects: Ruling HS's housing guard (`cartalith_urban::generate`): on the fixture's coast (a step from 0.65 to the
/// 0.30 sea, too steep to build down to) the market brought to the water housed 172 against 3 474 at the box centre
/// (measured 2026-11-23), so the layout without the rule is kept and marked refused, with no setback record. The
/// raster is the positive control: the coastal rule could act (switch on, a fine grid, sea in the box).
#[test]
fn the_setback_fixture_keeps_the_reference_where_the_rule_houses_too_few() {
    let w = World::new();
    let uw = w.world();
    let fields = setback_fields();
    let sb = PlaceOverrides { setback: Some(&fields), ..app_switches() };
    let ctx = um_place_context_with(&uw, &settlement(10, 34, 47, 3_000), &[], &sb);
    let sc = ctx.setback.as_ref().expect("a hazard raster");
    assert!(sc.coast && sc.fine && sc.bits.iter().any(|&b| b & cartalith_urban::setback::SEA != 0), "the rule could act");
    let l = run_layout(&ctx, None).expect("lays out");
    assert!(l.setback_refused && l.setback.is_none());
    assert_eq!((l.market.x, l.market.y), (850.0, 625.0), "the box centre, the layout without the rule");
}

/// Protects: Ruling IX point 3 through the adapter (`urban_coarse_terrace`): the plain river town on a coarse grid whose
/// cells are floodplain, on ground rising 20 m a cell (625 m) from the cell east of it, so 2 m above the channel
/// stands 143 m east of its market. Without the walk the town records "no terrace in reach" and its market stays; with it the
/// market stands on the terrace, recorded with its distance, and [`um_market_offsets`] offers the host both markets
/// (the layout's and the one the housing guard would fall back to), where without the walk it offers the one.
#[test]
fn a_coarse_grid_river_town_walks_to_its_terrace_only_with_the_switch() {
    let mut w = World::new();
    for y in 0..GH {
        for x in 22..GW {
            if y < 48 {
                w.field[y * GW + x] += 0.02 * (x - 21) as f32;
            }
        }
    }
    let uw = w.world();
    let fields = crate::setback::SetbackFields { coast: false, landform: vec![crate::setback::LF_FLOODPLAIN; GW * GH], ..setback_fields() };
    let sb = PlaceOverrides { setback: Some(&fields), ..app_switches() };
    let lay = |coarse_walk: bool| {
        let mut ctx = um_place_context_with(&uw, &settlement(5, 21, 30, 5_000), &[], &sb);
        let sc = ctx.setback.as_mut().expect("a hazard raster");
        // The fixture's cells are 625 m, a fine grid: say it is coarse, as a 384-cell world is.
        sc.fine = false;
        sc.coarse_walk = coarse_walk;
        (run_layout(&ctx, None).expect("lays out"), crate::urban_adapter::um_market_offsets(&ctx, None).len())
    };
    let (stay, n_stay) = lay(false);
    let (walk, n_walk) = lay(true);
    use cartalith_urban::setback::{FLOODPLAIN, Setback, SetbackWater};
    assert_eq!(((stay.market.x, stay.market.y), stay.setback), ((850.0, 625.0), Some(Setback { water: SetbackWater::River, reasons: FLOODPLAIN, to: None })), "no walk: it stays and says so");
    assert_eq!(stay.setback.unwrap().describe(), "no terrace in reach (floodplain)");
    // Thirteen 11 m steps east of the box centre (measured 2026-12-06), 768 m from the centreline the adapter hands over.
    let on = Vec2::new(993.0, 625.0);
    assert_eq!(((walk.market.x, walk.market.y), walk.setback), ((993.0, 625.0), Some(Setback { water: SetbackWater::River, reasons: FLOODPLAIN, to: Some((on, 768.0)) })));
    assert!(!stay.setback_refused && !walk.setback_refused, "the guard kept both");
    assert_eq!((n_stay, n_walk), (1, 2), "the host is offered the walked market and the one without the rule");
}

/// The fourteenth fixture's town (rules v16, CS-3): a hamlet of 200 on the map-shore world (the sea drawn 300 m south
/// of its cell), laid out with the coastal setback and, as given, `urban_landing`.
fn hard_hamlet(landing: bool) -> UrbanLayout {
    let w = World::new();
    let shore = |_x: f64, y: f64| y > 47.0 + 300.0 / 625.0;
    let uw = UrbanWorld { map_water: Some(&shore), ..w.world() };
    let fields = crate::setback::SetbackFields { landing, ..setback_fields() };
    let sb = PlaceOverrides { setback: Some(&fields), ..app_switches() };
    let ctx = um_place_context_with(&uw, &settlement(14, 34, 47, 200), &[], &sb);
    run_layout(&ctx, None).expect("the hamlet lays out")
}

/// Protects: CS-3 through the adapter (`urban_landing`, `cartalith_urban::setback::lay_hard`): the fixture hamlet has no
/// quay, and its market stands 70 m from its raster's sea (y 854 of a box whose raster sea starts at y 924). With the
/// switch on it has a landing whose water end is on the map's drawn shore (y 925: the box centre at 625 plus the 300 m
/// the fixture draws the sea south of the cell; within the shore line's own third of a millimetre), 71 m from the market, a hard,
/// with one `landing` and one `boathouse` detail; with it off it has neither, and the same market, streets and
/// houses (the hard is details only). A frozen row keeps the two details and carries no landing report.
#[test]
fn a_quayless_coastal_hamlet_lands_on_a_hard_at_the_drawn_shore() {
    let (off, on) = (hard_hamlet(false), hard_hamlet(true));
    let hard = |l: &UrbanLayout| (l.details.iter().filter(|d| d.kind == "landing").count(), l.details.iter().filter(|d| d.kind == "boathouse").count());
    assert!(on.harbour.is_none() && on.setback.is_none() && !on.setback_refused, "no quay, no reason, kept");
    assert_eq!((on.market.x, on.market.y), (850.0, 854.0));
    let ld = on.landing.expect("a landing");
    assert!(ld.hard && ld.at.x == 850.0 && (ld.at.y - 925.0).abs() < 1e-3, "on the drawn shore: {:?}", ld.at);
    assert!((ld.walk_m - 71.0).abs() < 1e-3 && ld.walk_min > 0.8 && ld.walk_min < 0.9, "71 m at about 5 km/h: {} m, {} min", ld.walk_m, ld.walk_min);
    assert_eq!(hard(&on), (1, 1), "one hard, one shed for 200 people");
    assert_eq!((off.landing, hard(&off)), (None, (0, 0)), "switch off: no landing and no hard");
    assert_eq!((off.market, off.buildings.len(), off.edges.len()), (on.market, on.buildings.len(), on.edges.len()), "the hard moves no street or house");
    assert!(off.buildings.iter().zip(&on.buildings).all(|(a, b)| a.poly == b.poly));
    let back = decode(&encode(&on)).expect("decodes");
    assert_eq!((hard(&back), back.landing), ((1, 1), None), "frozen: the hard is drawn, the report is not carried");
}

/// Ruling IY item 2's fixture: the fixture world with its sea filled in (0.60 from row 48 down) except column 50, a
/// cove one cell wide at 0.33 under the 0.42 sea, and a 200-person hamlet at cell (50, 47) laid out over the
/// setback fixture's fields with `urban_coast_any_sea` as given. The bilinear field crosses sea level about 460 m
/// south of the hamlet's cell and the cove is under 2 % of its box. Returns the context's coastal flag
/// (`SetbackCtx::coast`) and sea share with the layout.
fn sliver_hamlet(any_sea: bool) -> ((bool, f64), UrbanLayout) {
    let mut w = World::new();
    for y in 48..GH {
        for x in 0..GW {
            w.field[y * GW + x] = if x == 50 { 0.33 } else { 0.60 };
        }
    }
    let fields = crate::setback::SetbackFields { any_sea, ..setback_fields() };
    let sb = PlaceOverrides { setback: Some(&fields), ..app_switches() };
    let ctx = um_place_context_with(&w.world(), &settlement(15, 50, 47, 200), &[], &sb);
    let premise = (ctx.setback.as_ref().is_some_and(|s| s.coast), ctx.water.as_ref().map_or(f64::NAN, |u| u.sea_frac));
    (premise, run_layout(&ctx, None).expect("the sliver hamlet lays out"))
}

/// Protects: Ruling IY item 2 through the adapter (`urban_coast_any_sea`, `cartalith_civ::setback::sliver_coastal`):
/// the fixture's box holds sea, under the badge's 2 % (so it is no harbour and `coast` is its box's own answer, not
/// the 2 % test's); with the switch off it is not coastal to the rule and its market stays inland; with it on it is,
/// the layout is kept by the housing guard, and its market stands 70 m from the cove (383 m south of the box centre). So the
/// fifteenth fixture's pinned hash covers the switch-on path. The 2 % and the share are literals.
#[test]
fn a_hamlet_with_a_sliver_of_sea_in_reach_is_coastal_to_the_rule() {
    let (((coast_off, frac_off), off), ((coast_on, frac_on), on)) = (sliver_hamlet(false), sliver_hamlet(true));
    assert!(frac_on > 0.0 && frac_on <= 0.02 && frac_on == frac_off, "a sliver: {frac_on}");
    assert!(!coast_off && coast_on, "coastal to the rule only with the switch");
    assert!(!on.setback_refused && on.setback.is_none(), "kept by the guard; no reason at the water, so no record");
    // The cove is straight south of the box centre (850, 625), its raster's sea from y 1 078: the rule brings the
    // market to 70 m from it. The site kind stays the box's own (`box_water_kind`'s 2 % test is not this switch's).
    assert_eq!(((off.market.x, off.market.y), (on.market.x, on.market.y)), ((850.0, 625.0), (850.0, 1008.0)));
    assert_eq!((off.site_kind.as_str(), on.site_kind.as_str()), ("landlocked", "landlocked"));
    assert_ne!(layout_hash(&encode(&off)), layout_hash(&encode(&on)), "the switch moves this town");
}

/// Ruling IZ item 2's fixture: the fixture world with its sea filled in (0.50 from row 48 down) but for a cove in
/// column 50 (0.36 under the 0.42 sea: a gentler shore than [`sliver_hamlet`]'s, which the layout refuses a quay
/// as a cliff), with the 200-person hamlet one cell west of it, at (49, 47), so the cove lies in its box's
/// south-east corner, and `urban_harbour_reach` as given (`urban_coast_any_sea` on, as the app has it: the cove is
/// past the cap, so the hamlet is not coastal to the rule either way).
fn far_cove_hamlet(harbour_reach: bool) -> UrbanLayout {
    let mut w = World::new();
    for y in 48..GH {
        for x in 0..GW {
            w.field[y * GW + x] = if x == 50 { 0.36 } else { 0.50 };
        }
    }
    let fields = crate::setback::SetbackFields { any_sea: true, harbour_reach, ..setback_fields() };
    let sb = PlaceOverrides { setback: Some(&fields), ..app_switches() };
    let ctx = um_place_context_with(&w.world(), &settlement(16, 49, 47, 200), &[], &sb);
    assert!(ctx.setback.as_ref().is_some_and(|s| !s.coast && s.harbour_reach == harbour_reach), "premise: not coastal to the rule; the switch as given");
    run_layout(&ctx, None).expect("the far-cove hamlet lays out")
}

/// Protects: Ruling IZ item 2 through the adapter (`urban_harbour_reach`): with the switch off the hamlet lays a
/// quay at its cove, over 600 m from its market at the box centre (the premise, measured here, and the defect the
/// owner named on seed 483920's #136 and #149); with it on it lays no harbour works and no quay street, its market
/// stays, and it still houses its people. So the sixteenth fixture's pinned hash is a town the rule acted on.
#[test]
fn a_hamlet_past_walking_reach_of_its_cove_lays_no_harbour_works() {
    let (off, on) = (far_cove_hamlet(false), far_cove_hamlet(true));
    let quays = |l: &UrbanLayout| l.edges.iter().filter(|e| e.cls == "quay").count();
    let h = off.harbour.as_ref().expect("premise: switch off, a quay at the cove");
    let d = h.pt.dist(off.market);
    assert!((d - 702.0).abs() < 1.0 && quays(&off) > 0, "premise: the works stand {d} m from the market, past 600");
    assert_eq!((off.market.x, off.market.y, off.site_kind.as_str()), (850.0, 625.0, "landlocked"));
    assert!(on.harbour.is_none() && on.harbour_pt.is_none() && quays(&on) == 0, "switch on: no works");
    assert_eq!((on.market.x, on.market.y), (850.0, 625.0), "no market moves");
    assert_eq!(on.pop, off.pop, "the hamlet houses the same people without its far quay");
    assert_ne!(layout_hash(&encode(&off)), layout_hash(&encode(&on)), "the switch moves this town");
}

// ------------------------------------------------------------------------- TL-5: inputs at stored precision ---

/// The bank river town's overrides (the seventh fixture) with `drawn` as the map's drawn river, `snap` as
/// `PlaceOverrides::snap_inputs`: the fixture that reads the most world-derived reals (drawn river path and widths,
/// strokes, terrain, a bank-grown box).
fn bank_with<'a>(drawn: &'a [crate::urban_adapter::DrawnRiver], snap: bool) -> PlaceOverrides<'a> {
    PlaceOverrides { river_smooth: Some(drawn), origin: Some(crate::urban_adapter::BankOrigin { at: (20.3, 30.0), river_m: 187.5 }), snap_inputs: snap, ..app_switches() }
}

/// `v` moved by `k` ulps (zero and non-finite values kept: they have no neighbour a libm could round to).
fn ulps(v: f64, k: i64) -> f64 {
    if v == 0.0 || !v.is_finite() { v } else { f64::from_bits((v.to_bits() as i64 + k) as u64) }
}

/// Every real [`snap_world_inputs`] rounds, as bits, in a fixed order: the comparison the TL-5 tests make. Written
/// out member by member (not through `snap_world_inputs`), so a member that function stops rounding shows here.
fn snapped_reals(c: &UrbanContext) -> Vec<u64> {
    let mut out = Vec::new();
    let mut put = |v: f64| out.push(v.to_bits());
    if let Some((w, h)) = c.site_box { put(w); put(h); }
    if let Some(p) = c.river_stretch { put(p.ahead_m); put(p.behind_m); put(p.across_m); }
    if let Some(w) = c.water.as_ref() {
        for x in std::iter::once(&w.ctx).chain(w.to_sea.as_ref()) {
            put(x.cell_m);
            x.river_path.iter().flatten().for_each(|p| { put(p.x); put(p.y); });
            put(x.river_width_m.unwrap_or(-1.0));
            put(x.river_order);
            put(x.sea_lake_cells);
        }
        put(w.sea_frac);
        w.strokes.iter().for_each(|(a, b, wd)| { put(a.x); put(a.y); put(b.x); put(b.y); put(*wd); });
        w.shore.iter().for_each(|(a, b)| { put(a.x); put(a.y); put(b.x); put(b.y); });
    }
    if let Some(t) = c.terrain.as_ref() { put(t.cell_m); t.grid.iter().for_each(|&v| put(v)); put(t.h_min); put(t.h_max); }
    c.route_ends.iter().flatten().for_each(|p| { put(p.x); put(p.y); });
    c.primary_paths.iter().flatten().flatten().for_each(|p| { put(p.x); put(p.y); });
    if let Some(s) = c.setback.as_ref() { put(s.cell_m); s.ground_m.iter().chain(&s.sea_m).for_each(|&v| put(f64::from(v))); }
    out
}

/// `c` with every real [`snapped_reals`] lists moved by `k` ulps: a stand-in for another machine's `libm` rounding
/// the drawn river (and so everything read round it) one ulp the other way.
fn nudged(c: &UrbanContext, k: i64) -> UrbanContext {
    let mut c = c.clone();
    let pts = |v: &mut [Vec2]| v.iter_mut().for_each(|p| { p.x = ulps(p.x, k); p.y = ulps(p.y, k); });
    c.site_box = c.site_box.map(|(w, h)| (ulps(w, k), ulps(h, k)));
    if let Some(w) = c.water.as_mut() {
        for x in std::iter::once(&mut w.ctx).chain(w.to_sea.as_mut()) {
            x.cell_m = ulps(x.cell_m, k);
            x.river_path.iter_mut().for_each(|p| pts(p));
            x.river_width_m = x.river_width_m.map(|v| ulps(v, k));
            x.river_order = ulps(x.river_order, k);
            x.sea_lake_cells = ulps(x.sea_lake_cells, k);
        }
        w.sea_frac = ulps(w.sea_frac, k);
        w.strokes.iter_mut().for_each(|(a, b, wd)| { pts(std::slice::from_mut(a)); pts(std::slice::from_mut(b)); *wd = ulps(*wd, k); });
    }
    if let Some(t) = c.terrain.as_mut() { t.grid.iter_mut().for_each(|v| *v = ulps(*v, k)); t.h_min = ulps(t.h_min, k); t.h_max = ulps(t.h_max, k); }
    c.route_ends.iter_mut().for_each(|r| pts(r));
    c.primary_paths.iter_mut().flatten().for_each(|p| pts(p));
    c
}

/// Protects: TL-5's fix (`snap_world_inputs`, `WorldParams::urban_snap_inputs`): with every world-derived real of the
/// bank river town moved one ulp either way (what another machine's `libm` does to the drawn river it recomputes on
/// open), the snapped context holds the same bits, and lays out the same town, as the unmoved one. The premise is
/// checked too: the nudge really moves the unsnapped reals. Mutant: drop the river path's line from
/// `snap_water` (or any other member's) and the bit comparison goes red.
#[test]
fn one_ulp_either_way_lays_out_the_same_town_once_snapped() {
    let w = World::new();
    let drawn = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] }];
    let raw = um_place_context_with(&w.world(), &settlement(7, 20, 30, 5_000), &[], &bank_with(&drawn, false));
    assert!(raw.water.as_ref().is_some_and(|u| u.ctx.river_path.as_ref().is_some_and(|p| p.len() >= 2) && !u.strokes.is_empty()), "premise: the town reads a drawn river");
    let mut base = raw.clone();
    snap_world_inputs(&mut base);
    let base_town = encode(&run_layout(&base, None).expect("lays out"));
    for k in [1, -1] {
        let moved = nudged(&raw, k);
        assert_ne!(snapped_reals(&moved), snapped_reals(&raw), "premise: the nudge by {k} moves the reals");
        let mut m = moved;
        snap_world_inputs(&mut m);
        assert_eq!(snapped_reals(&m), snapped_reals(&base), "one ulp ({k}) survives the snap");
        assert_eq!(encode(&run_layout(&m, None).expect("lays out")), base_town, "one ulp ({k}) moved the town");
    }
}

/// Protects: snapping never changes what the digest answers (`snap_world_inputs`' "must never"): over every fixture
/// context kind (landlocked, coastal, river, stretched with its `plain`, bank, setback), `site_hash` of the snapped
/// context equals the raw one's, and a second snap changes no bit. A frozen town made before TL-5 keeps its digest.
#[test]
fn snapping_keeps_the_site_hash_and_is_idempotent() {
    let w = World::new();
    let uw = w.world();
    let drawn = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] }];
    let others = [(21.0, 38.0, 6_000.0), (50.0, 8.0, 200.0)];
    let fields = setback_fields();
    let cases: [(NamedSettlement, PlaceOverrides); 6] = [
        (settlement(2, 45, 12, 4_000), app_switches()),
        (settlement(4, 34, 47, 3_000), app_switches()),
        (settlement(5, 21, 30, 5_000), app_switches()),
        (settlement(6, 21, 38, 6_000), PlaceOverrides { river_stretch: Some(&others), ..app_switches() }),
        (settlement(7, 20, 30, 5_000), bank_with(&drawn, false)),
        (settlement(10, 34, 47, 3_000), PlaceOverrides { setback: Some(&fields), ..app_switches() }),
    ];
    for (s, o) in cases {
        let raw = um_place_context_with(&uw, &s, &[], &o);
        let mut once = raw.clone();
        snap_world_inputs(&mut once);
        assert_eq!(site_hash(&once), site_hash(&raw), "town {}: the digest moved", s.tid);
        let mut twice = once.clone();
        snap_world_inputs(&mut twice);
        assert_eq!(snapped_reals(&twice), snapped_reals(&once), "town {}: not idempotent", s.tid);
        // The switch is the same snap, applied where the context is built.
        let on = um_place_context_with(&uw, &s, &[], &PlaceOverrides { snap_inputs: true, ..o });
        assert_eq!(snapped_reals(&on), snapped_reals(&once), "town {}: the switch is not snap_world_inputs", s.tid);
    }
}


/// Ruling JB Q3's fixture (rules v21): a hamlet whose cell is a small islet in the sea (the field's one cell at `peak`
/// among sea cells, the rest of the world's south half sea), with the map's drawn river handed over (so it is laid
/// round the drawn water, `UrbanContext::origin_m`), laid out with `urban_water_edges` as given. Returns whether the
/// context reads the islet (its disc mostly water, its own point land) and the layout, if any.
fn islet_hamlet(on: bool, peak: f32) -> ((bool, bool), Option<UrbanLayout>) {
    let mut w = World::new();
    for y in 36..GH {
        for x in 0..GW {
            w.field[y * GW + x] = 0.30;
        }
    }
    w.field[42 * GW + 40] = peak;
    let drawn = [crate::urban_adapter::DrawnRiver { pts: w.rivers[0].clone(), ranks: Vec::new(), widths: vec![0.5; w.rivers[0].len()] }];
    let o = PlaceOverrides { river_smooth: Some(&drawn), water_edges: on, ..app_switches() };
    let ctx = um_place_context_with(&w.world(), &settlement(18, 40, 42, 200), &[], &o);
    let premise = ctx.water.as_ref().map_or((false, false), |u| (u.mostly_water, u.centre_dry));
    (premise, run_layout(&ctx, None))
}

/// Protects: Ruling JB Q3 through the adapter (`urban_water_edges`, `urban_adapter::water_refuses`): the fixture hamlet
/// stands on an islet (field 0.44 at its cell against the sea level's 0.42, sea all round: its ~260 m disc is over 90 %
/// water, its own point land). With the switch off it gets no layout (the reference's v1.00/v1.03 refusal); with it on
/// it lays a small plan with its market at its box centre, on the islet (measured 2026-12-06: 14 buildings housing
/// 99 of a target of 200). A hamlet whose own point is in the sea (field 0.30 there too) is refused either way. So
/// the eighteenth fixture's pinned hash is a town the rule laid. MUTATION: `centre_dry` read as `true` lays the
/// sea-point hamlet; `water_edges` ignored in `islet_town` lays the switch-off one.
#[test]
fn a_hamlet_on_an_islet_lays_a_small_plan_there() {
    let ((mostly, dry), on) = islet_hamlet(true, 0.44);
    assert!(mostly && dry, "premise: the disc mostly water, the hamlet's own point land");
    let on = on.expect("laid with the switch on");
    assert_eq!((on.market.x, on.market.y), (850.0, 625.0), "the market at the box centre, on the islet");
    assert_eq!((on.buildings.len(), on.pop), (14, 99.0), "a few houses");
    assert!(islet_hamlet(false, 0.44).1.is_none(), "refused with the switch off");
    let ((_, dry_sea), sea) = islet_hamlet(true, 0.30);
    assert!(!dry_sea && sea.is_none(), "a hamlet whose own point is in the sea is refused");
}

/// Protects: Ruling JA item 1's sea quay is frozen with the town (`encode`'s `"sea_harbour"` key, `decode`'s reader
/// of it): a layout carrying one (the river town fixture, given its own harbour again as a sea quay with every pier
/// moved 100 m east, so the two cannot be confused) decodes with the sea quay's piers and point within half a
/// quantum, and its river harbour unchanged; a layout without one has no `"sea_harbour"` key, so every row frozen
/// before Ruling JA reads back as it was. A dropped key in either direction turns this red.
#[test]
fn a_sea_quay_survives_the_freeze() {
    let (_, mut l) = lay_fixtures().into_iter().find(|(n, _)| *n == "river town").expect("the river town fixture");
    let mut s = l.harbour.clone().expect("premise: the river town has a harbour");
    for p in &mut s.piers {
        p.a.x += 100.0;
        p.b.x += 100.0;
    }
    s.pt.x += 100.0;
    assert!(!encode(&l).to_string().contains("sea_harbour"), "no sea quay, no key");
    l.sea_harbour = Some(s.clone());
    let back = decode(&encode(&l)).expect("decodes");
    let got = back.sea_harbour.as_ref().expect("the sea quay is read back");
    assert_eq!(got.piers.len(), s.piers.len());
    for (g, w) in got.piers.iter().zip(&s.piers) {
        assert!(g.a.dist(w.a) <= 0.05 && g.b.dist(w.b) <= 0.05, "{g:?} vs {w:?}");
    }
    assert!(got.pt.dist(s.pt) <= 0.05);
    assert_eq!(back.harbour.as_ref().map(|h| h.piers.len()), l.harbour.as_ref().map(|h| h.piers.len()), "the river harbour is unchanged");
}


/// Protects: Ruling JH item 2's drawn river in the freeze (`encode`'s `"drawn_river"` and `"drawn_river_w"` keys,
/// `decode`'s reader of them): a frozen town keeps the map's drawn strokes its City Viewer draws the river at, so a
/// frozen quay at the drawn edge is not drawn inside the town's own band again. Two strokes given to the river town
/// fixture (140 and 96.4 m wide, the owner's 532187 #5 draws about 140 m) read back within half a quantum, ends and
/// widths; a layout with none has neither key, so every row frozen before Ruling JH reads back as it was; a row with
/// only one of the two keys is damaged. A dropped key, a width read from the wrong place, or a reader that accepts a
/// half-written row turns this red.
#[test]
fn a_drawn_river_survives_the_freeze() {
    let (_, mut l) = lay_fixtures().into_iter().find(|(n, _)| *n == "river town").expect("the river town fixture");
    assert!(l.drawn_river.is_empty(), "premise: the fixture's switches leave no drawn river");
    assert!(!encode(&l).to_string().contains("drawn_river"), "no drawn river, no key");
    let want = vec![(Vec2::new(10.0, 20.0), Vec2::new(500.0, 620.0), 140.0), (Vec2::new(500.0, 620.0), Vec2::new(900.0, 700.0), 96.4)];
    l.drawn_river = want.clone();
    let enc = encode(&l);
    let back = decode(&enc).expect("decodes");
    assert_eq!(back.drawn_river.len(), 2);
    for (g, w) in back.drawn_river.iter().zip(&want) {
        assert!(g.0.dist(w.0) <= 0.05 && g.1.dist(w.1) <= 0.05 && (g.2 - w.2).abs() <= 0.05, "{g:?} vs {w:?}");
    }
    let mut half = enc.clone();
    half.as_object_mut().expect("an object").remove("drawn_river_w");
    assert!(half.to_string() != enc.to_string(), "premise: the key was removed");
    assert!(decode(&half).is_err(), "ends without widths is damaged");
}
