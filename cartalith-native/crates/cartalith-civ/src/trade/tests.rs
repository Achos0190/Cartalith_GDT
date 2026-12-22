//! `trade.rs`'s own tests.
//!
//! The ported pieces are checked against the reference's literals and its
//! branch order; the one new rule (the allocation) is checked as an
//! invariant rather than a golden value, because it has no reference to
//! match — `PARITY_TESTING.md`'s own distinction.

use super::*;
use crate::{SettlementKind, SettlementPlacement};

/// Test fixture: a nameless Town at (x, y) with population `pop`; see
/// [`place_kind`] for the other fields.
fn place(x: usize, y: usize, coastal: bool, pop: u32) -> NamedSettlement {
    place_kind(x, y, coastal, pop, SettlementKind::Town)
}

/// Test fixture: a nameless settlement of `kind` at (x, y), tid 0, faction 1,
/// suitability 0.5, not a capital. Not a model of generated output.
fn place_kind(x: usize, y: usize, coastal: bool, pop: u32, kind: SettlementKind) -> NamedSettlement {
    NamedSettlement {
        tid: 0,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind, coastal },
        name: String::new(),
        pop,
    }
}

/// Test fixture: a [`Navigability`] of `kind` with the placeholder basis
/// `"test"`, for tests that set water access by hand.
fn nav(kind: NavKind) -> Navigability {
    Navigability { kind, basis: "test" }
}

/// Test fixture: a [`TradeBalance`] with exactly these export and import keys.
fn balance(exports: &[&'static str], imports: &[&'static str]) -> TradeBalance {
    TradeBalance { exports: exports.to_vec(), imports: imports.to_vec() }
}

/// Test fixture: a road joining settlement indices `a` and `b`, `km` long, with a
/// two-point placeholder polyline and tid 0. Only the endpoints and length matter
/// to trade.
fn way(a: usize, b: usize, km: f64) -> Way {
    Way {
        tid: 0,
        pts: vec![(0.0, 0.0), (1.0, 1.0)],
        brks: vec![],
        km,
        name: String::new(),
        way_type: crate::WayType::Road,
        a_idx: a,
        b_idx: b,
        hidden: false,
    }
}

// ------------------------------------------------------------- ported rules

/// Protects: every one of the fifteen keys `TradeBalance` ranges over must land in
/// exactly one of the two reference tables. A key in neither would silently
/// take `_civGoodReach`'s middle branch — the "worked good" case — and read
/// as something the reference never classified it as.
#[test]
fn every_resource_key_is_classified_bulk_or_luxury() {
    // Protects: every resource key is in exactly one of the bulk and luxury tables, so
    // none silently takes `_civGoodReach`'s middle branch.
    for &k in CIV_RESOURCE_KEYS.iter() {
        let bulk = BULK_GOODS.contains(&k);
        let lux = LUXURY_GOODS.contains(&k);
        assert!(bulk ^ lux, "{k} is bulk={bulk} luxury={lux}; must be exactly one");
    }
    assert_eq!(BULK_GOODS.len() + LUXURY_GOODS.len(), CIV_RESOURCE_KEYS.len());
}

/// Protects: `civ_trade_bridge.rs` labels a good by indexing `RESOURCE_NAMES` with a
/// position found in `CIV_RESOURCE_KEYS`. The two vocabularies are
/// documented as *different* (`RESOURCE_KEYS`' own doc comment says so), and
/// they happen to coincide in this port — so the coincidence is asserted
/// here rather than assumed at the call site, where a future divergence
/// would silently relabel every row.
#[test]
fn the_two_resource_vocabularies_still_coincide() {
    // Protects: `RESOURCE_KEYS` and `CIV_RESOURCE_KEYS` stay identical, so labelling a
    // good by index cannot silently relabel rows.
    assert_eq!(crate::RESOURCE_KEYS, CIV_RESOURCE_KEYS);
    assert_eq!(crate::RESOURCE_NAMES.len(), CIV_RESOURCE_KEYS.len());
}

/// Protects: `_civGoodReach`'s four branches, in its own order.
#[test]
fn good_reach_matches_the_reference_branches() {
    // Protects: `good_reach` follows `_civGoodReach`: luxuries long everywhere, bulk
    // long/regional/local by sea/river/other water.
    // luxury: anywhere, whatever the water
    assert_eq!(good_reach("gold", nav(NavKind::None)), Reach::Long);
    assert_eq!(good_reach("gems", nav(NavKind::Sea)), Reach::Long);
    // bulk on the three kinds of water
    assert_eq!(good_reach("timber", nav(NavKind::Sea)), Reach::Long);
    assert_eq!(good_reach("timber", nav(NavKind::River)), Reach::Regional);
    assert_eq!(good_reach("timber", nav(NavKind::Stream)), Reach::Local);
    assert_eq!(good_reach("timber", nav(NavKind::None)), Reach::Local);
    // the same surplus is regional from a river port and local inland --
    // the reference's own sentence about why bulk sites cluster on water
    assert_ne!(good_reach("iron", nav(NavKind::River)), good_reach("iron", nav(NavKind::None)));
}

/// Protects: `_civFoodMode` — cheapest mode available to *both* ends. A sea port and
/// an inland town trade overland, which is the whole point of the function.
#[test]
fn trade_mode_is_the_cheaper_of_what_both_ends_have() {
    // Protects: `trade_mode` is the cheapest mode both ends share, so a port and an
    // inland town trade overland.
    assert_eq!(trade_mode(nav(NavKind::Sea), nav(NavKind::Sea)), TradeMode::Sea);
    assert_eq!(trade_mode(nav(NavKind::Sea), nav(NavKind::River)), TradeMode::River);
    assert_eq!(trade_mode(nav(NavKind::River), nav(NavKind::River)), TradeMode::River);
    assert_eq!(trade_mode(nav(NavKind::Sea), nav(NavKind::None)), TradeMode::Land);
    assert_eq!(trade_mode(nav(NavKind::Stream), nav(NavKind::Sea)), TradeMode::Land);
    assert_eq!(trade_mode(nav(NavKind::None), nav(NavKind::None)), TradeMode::Land);
}

/// Protects: `2^(-d/D)`, at the doubling distance and at the reach cliff. The three
/// constants are mutation-checked here: changing any one of the six literals
/// moves a value this test pins.
#[test]
fn deliverable_halves_at_the_doubling_distance_and_cliffs_at_the_reach() {
    // Protects: `deliverable` is 1 at 0 km, 0.5 at each mode's doubling distance, and 0
    // just past each mode's reach (mutation-checks the six literals).
    for (i, mode) in [TradeMode::Land, TradeMode::River, TradeMode::Sea].iter().enumerate() {
        assert_eq!(deliverable(0.0, *mode), 1.0);
        let half = deliverable(DOUBLE_KM[i], *mode);
        assert!((half - 0.5).abs() < 1e-12, "{mode:?} at D should be 0.5, got {half}");
        // just inside the cliff is a real (tiny) fraction; just past it is 0
        assert!(deliverable(MAX_REACH_KM[i], *mode) > 0.0);
        assert_eq!(deliverable(MAX_REACH_KM[i] + 1e-9, *mode), 0.0);
    }
    // the land cliff is well inside the river one -- the asymmetry that
    // makes a river port a different kind of place from an inland town
    assert_eq!(deliverable(500.0, TradeMode::Land), 0.0);
    assert!(deliverable(500.0, TradeMode::River) > 0.0);
}

/// Protects: the `!(distKm>=0)` guard, kept in its negated form for NaN.
#[test]
fn deliverable_absorbs_nan_the_way_js_does() {
    // Protects: a NaN or negative distance gives deliverable 0 (the negated
    // `!(distKm>=0)` guard).
    assert_eq!(deliverable(f64::NAN, TradeMode::Land), 0.0);
    assert_eq!(deliverable(-1.0, TradeMode::Sea), 0.0);
}

/// Protects: `_civFoodConnected`'s three lines, including the one that matters most:
/// inside the local radius no road is needed at all.
#[test]
fn connectivity_is_local_radius_then_water_then_road() {
    // Protects: `connected` follows `_civFoodConnected`: inside the local radius with no
    // road, shared water, or a road component past it.
    let ways = vec![way(0, 1, 40.0)];
    let mut rc = RoadComponents::build(3, &ways);
    // 0-1 share a way; 2 is isolated
    assert!(rc.connected(0, 1));
    assert!(!rc.connected(0, 2));
    // under the local radius: connected regardless
    assert!(connected(&mut rc, 0, 2, LOCAL_RADIUS_KM, TradeMode::Land));
    // past it, overland, with no road: not connected
    assert!(!connected(&mut rc, 0, 2, LOCAL_RADIUS_KM + 0.001, TradeMode::Land));
    // past it, but sharing water: connected -- water IS the connection
    assert!(connected(&mut rc, 0, 2, 900.0, TradeMode::Sea));
    assert!(connected(&mut rc, 0, 2, 900.0, TradeMode::River));
    // past it, overland, with a road: connected
    assert!(connected(&mut rc, 0, 1, 200.0, TradeMode::Land));
}

/// Protects: transitivity, which is the reason this is a union-find and not a lookup:
/// A-B and B-C means A can be supplied from C.
#[test]
fn road_components_are_transitive() {
    // Protects: road components are transitive: A-B and B-C connect A to C, and a
    // separate component stays separate.
    let ways = vec![way(0, 1, 10.0), way(1, 2, 10.0), way(3, 4, 10.0)];
    let mut rc = RoadComponents::build(5, &ways);
    assert!(rc.connected(0, 2));
    assert!(!rc.connected(0, 3));
    assert!(rc.connected(3, 4));
}

/// Protects: A way whose endpoints are the same settlement, or out of range, must not
/// merge anything or panic -- `civ_consolidate_and_smooth_ways` is not
/// required to guarantee either.
#[test]
fn road_components_ignore_degenerate_ways() {
    // Protects: a way with equal or out-of-range endpoints merges nothing and does not
    // panic.
    let ways = vec![way(1, 1, 5.0), way(0, 99, 5.0)];
    let mut rc = RoadComponents::build(3, &ways);
    assert!(!rc.connected(0, 1));
    assert!(!rc.connected(1, 2));
}

// ------------------------------------------------------- the allocation rule

/// Test fixture: the `(field, flow)` rasters of a 16 x 16 all-land world with no
/// rivers, so every settlement reads landlocked and only `coastal` sets water access.
fn tiny_world() -> (Vec<f32>, Vec<f32>) {
    // 16x16, all land, no rivers -- so every settlement reads `landlocked`
    // and navigability comes from `coastal` alone, which is what lets these
    // tests set water access by hand.
    (vec![1.0; 256], vec![0.0; 256])
}

/// Runs [`trade_flows`] on the [`tiny_world`] with no tariffs. Never mutates its
/// inputs; exists so a test states only the settlements, balances and ways.
fn run(
    settlements: &[NamedSettlement],
    balances: &[TradeBalance],
    ways: &[Way],
    map_width_km: f64,
) -> TradeNetwork {
    run_t(settlements, balances, ways, map_width_km, &[])
}

/// [`run`] with a tariff table: builds the 16 x 16 [`UrbanWorld`] (sea level
/// 0.42, flow threshold 1.0, world seed 1; all test-local choices, not reference
/// constants) and calls [`trade_flows`].
fn run_t(
    settlements: &[NamedSettlement],
    balances: &[TradeBalance],
    ways: &[Way],
    map_width_km: f64,
    tariffs: &[Tariff],
) -> TradeNetwork {
    let (field, flow) = tiny_world();
    let polys: Vec<Vec<(f64, f64)>> = Vec::new();
    let w = UrbanWorld {
        field: &field,
        flow: &flow,
        water_bodies: &[],
        order: None,
        river_polys: &polys,
        gw: 16,
        gh: 16,
        sea_level: 0.42,
        map_width_km,
        flow_thresh: 1.0,
        world_seed: 1,
        river_kind_from_map: false,
        map_water: None,
    };
    let input = TradeInput { settlements, balances, ways, map_width_km, gw: 16, tariffs };
    trade_flows(&input, &w)
}

/// Protects: the shape of the whole thing on the smallest world that has one: a
/// surplus, a deficit, and a road between them.
#[test]
fn a_surplus_and_a_deficit_on_one_road_is_a_flow() {
    // Protects: one exporter, one importer and a road give exactly one flow with the
    // expected mode, reach, distance and volume, and the road carries it.
    let s = vec![place(0, 0, false, 1000), place(4, 0, false, 500)];
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"])];
    let ways = vec![way(0, 1, 40.0)];
    let net = run(&s, &b, &ways, 160.0); // 10 km/cell -> 40 km apart

    assert_eq!(net.flows.len(), 1, "one exporter, one importer, one good");
    let f = &net.flows[0];
    assert_eq!((f.from, f.to, f.good), (0, 1, "iron"));
    assert_eq!(f.mode, TradeMode::Land);
    assert_eq!(f.reach, Reach::Local, "bulk with no navigable water");
    assert!((f.distance_km - 40.0).abs() < 1e-9);
    // one candidate, so the whole demand, capped by the supplier's share
    assert!((f.volume - 500.0).abs() < 1e-9, "volume {} should be the importer's pop", f.volume);
    assert!(net.unmet.is_empty());
    // the road carries it
    assert!((net.way_load[0] - f.volume).abs() < 1e-9);
    assert_eq!(net.transient_bytes > 0, true);
}

/// Protects: the supplier cap is real and it binds: a large consumer next to a small
/// producer does not get its whole demand.
#[test]
fn one_consumer_never_draws_a_suppliers_whole_surplus() {
    // Protects: the `SUPPLIER_SHARE` cap binds: a large consumer beside a small producer
    // does not get its whole demand.
    let s = vec![place(0, 0, false, 100), place(1, 0, false, 10_000)];
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"])];
    let net = run(&s, &b, &[], 160.0);
    assert_eq!(net.flows.len(), 1);
    assert!(
        (net.flows[0].volume - SUPPLIER_SHARE * 100.0).abs() < 1e-9,
        "capped at SUPPLIER_SHARE x supplier pop, got {}",
        net.flows[0].volume
    );
}

/// Protects: two reachable suppliers split one demand, and the nearer one gets more --
/// which is the decay curve doing the work, not a rank.
///
/// Both suppliers are inside `LOCAL_RADIUS_KM`, deliberately: `iron` is bulk
/// and neither end has navigable water, so `_civGoodReach` puts it at
/// `local` and anything further would be correctly refused rather than
/// merely decayed. That refusal is what the test below this one checks.
#[test]
fn demand_splits_across_suppliers_by_deliverability() {
    // Protects: two reachable suppliers split one demand in exactly the ratio of their
    // deliverable fractions, the nearer getting more, and uncapped flows cover the
    // whole demand.
    // 10 km/cell. Importer at x=8; suppliers at x=7 (10 km) and x=4 (40 km).
    let s = vec![
        place(7, 0, false, 100_000),
        place(4, 0, false, 100_000),
        place(8, 0, false, 1000),
    ];
    let b = vec![balance(&["iron"], &[]), balance(&["iron"], &[]), balance(&[], &["iron"])];
    let ways: Vec<Way> = Vec::new();
    let net = run(&s, &b, &ways, 160.0);

    assert_eq!(net.flows.len(), 2);
    let near = net.flows.iter().find(|f| f.from == 0).unwrap();
    let far = net.flows.iter().find(|f| f.from == 1).unwrap();
    assert!(near.volume > far.volume, "near {} far {}", near.volume, far.volume);
    // neither is capped here (suppliers are huge), so the two sum to demand
    let total: f64 = net.flows.iter().map(|f| f.volume).sum();
    assert!((total - 1000.0).abs() < 1e-6, "uncapped flows must cover the whole demand, got {total}");
    // and the split is exactly the deliverable ratio
    let ratio = near.volume / far.volume;
    let expect = deliverable(10.0, TradeMode::Land) / deliverable(40.0, TradeMode::Land);
    assert!((ratio - expect).abs() < 1e-9, "{ratio} vs {expect}");
    assert!(ratio > 1.13 && ratio < 1.15, "the curve must actually separate them, got {ratio}");
}

/// Protects: the reach gate refuses what the decay curve would merely have thinned: a
/// bulk good from a landlocked supplier stops at `LOCAL_RADIUS_KM`, even
/// though `deliverable` at 80 km is still a healthy 0.71. This is the rule
/// behind the reference's own sentence about why bulk-producing sites
/// cluster on water, and it would be invisible without a test that sits
/// either side of it.
#[test]
fn reach_refuses_a_bulk_good_the_decay_curve_would_still_have_carried() {
    // Protects: the reach gate refuses a landlocked bulk good beyond the local radius even
    // though the decay curve alone would carry it, and the same pair trades by sea.
    assert!(deliverable(80.0, TradeMode::Land) > 0.7, "the curve alone would allow it");
    let s = vec![place(0, 0, false, 100_000), place(8, 0, false, 1000)];
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"])];
    // a road exists, so connectivity is not what refuses this
    let ways = vec![way(0, 1, 80.0)];
    let net = run(&s, &b, &ways, 160.0);
    assert!(net.flows.is_empty());
    assert_eq!(net.unmet.len(), 1);

    // the identical pair, both on the sea: `long` reach, and it trades
    let s2 = vec![place(0, 0, true, 100_000), place(8, 0, true, 1000)];
    let net2 = run(&s2, &b, &ways, 160.0);
    assert_eq!(net2.flows.len(), 1);
    assert_eq!(net2.flows[0].reach, Reach::Long);
}

/// Protects: A need with an exporter that cannot reach it is an unmet need, not a
/// silent zero — the reference's own `foodUnsupported` distinction.
#[test]
fn an_unreachable_exporter_leaves_an_unmet_need() {
    // Protects: an exporter out of reach leaves an unmet need flagged
    // `exporter_exists`, not a silent zero.
    // 15 cells apart at 20 km/cell = 300 km: past the land cliff (220 km),
    // and with no road, so `_civFoodConnected` refuses it too.
    let s = vec![place(0, 0, false, 1000), place(15, 0, false, 1000)];
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"])];
    let net = run(&s, &b, &[], 320.0);
    assert!(net.flows.is_empty());
    assert_eq!(net.unmet.len(), 1);
    assert_eq!(net.unmet[0].settlement, 1);
    assert_eq!(net.unmet[0].good, "iron");
    assert!(net.unmet[0].exporter_exists, "somebody exports it; nobody in reach does");
}

/// Protects: the same pair, both on the sea, does trade — that is the whole reason the
/// mode exists, and it is the sharpest single check that the ported curve is
/// wired to the ported navigability.
#[test]
fn the_same_pair_trades_once_both_ends_are_ports() {
    // Protects: the same distant pair trades by sea once both ends are coastal, loading
    // no way.
    let s = vec![place(0, 0, true, 1000), place(15, 0, true, 1000)];
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"])];
    let net = run(&s, &b, &[], 320.0);
    assert_eq!(net.flows.len(), 1);
    assert_eq!(net.flows[0].mode, TradeMode::Sea);
    assert_eq!(net.flows[0].reach, Reach::Long);
    assert!(net.unmet.is_empty());
    // a sea flow lands on no way
    assert!(net.way_load.iter().all(|&v| v == 0.0));
}

/// Protects: nobody exports it at all: still unmet, and the flag says which kind of
/// nothing it is.
#[test]
fn a_good_nobody_exports_is_unmet_with_the_flag_down() {
    // Protects: a good nobody exports is unmet with `exporter_exists` false.
    let s = vec![place(0, 0, false, 1000), place(1, 0, false, 1000)];
    let b = vec![balance(&[], &["salt"]), balance(&[], &["salt"])];
    let net = run(&s, &b, &[], 160.0);
    assert_eq!(net.unmet.len(), 2);
    assert!(net.unmet.iter().all(|u| !u.exporter_exists));
}

/// Protects: A flow routes over the ways that join the two, not over a straight line:
/// a two-hop path loads both hops and leaves the unrelated way alone.
#[test]
fn a_flow_loads_every_way_on_its_shortest_path() {
    // Protects: a flow loads each way on its shortest path and leaves an unrelated way
    // at zero.
    let s = vec![
        place(0, 0, false, 1000),
        place(2, 0, false, 1000),
        place(4, 0, false, 1000),
        place(0, 8, false, 1000),
    ];
    let b = vec![
        balance(&["iron"], &[]),
        balance(&[], &[]),
        balance(&[], &["iron"]),
        balance(&[], &[]),
    ];
    let ways = vec![way(0, 1, 20.0), way(1, 2, 20.0), way(0, 3, 80.0)];
    let net = run(&s, &b, &ways, 160.0);
    assert_eq!(net.flows.len(), 1);
    let v = net.flows[0].volume;
    assert!((net.way_load[0] - v).abs() < 1e-9, "first hop");
    assert!((net.way_load[1] - v).abs() < 1e-9, "second hop");
    assert_eq!(net.way_load[2], 0.0, "an unrelated way carries nothing");
}

/// Protects: ruling AF's caravan, read as a derived view (Ruling AP): each way's goods
/// tally names what is routed over it and sums to its load (2026-09-24).
#[test]
fn way_goods_sum_to_way_load_and_name_what_moves() {
    // Protects: each way's per-good tally sums to its load and names the goods routed
    // over it (Ruling AF's caravan view, Ruling AP).
    let s = vec![
        place(0, 0, false, 1000),
        place(2, 0, false, 1000),
        place(4, 0, false, 1000),
        place(0, 8, false, 1000),
    ];
    let b = vec![
        balance(&["iron", "salt"], &[]),
        balance(&[], &[]),
        balance(&[], &["iron", "salt"]),
        balance(&[], &[]),
    ];
    let ways = vec![way(0, 1, 20.0), way(1, 2, 20.0), way(0, 3, 80.0)];
    let net = run(&s, &b, &ways, 160.0);
    assert!(net.flows.len() >= 2, "two goods must move, or a per-good tally proves nothing");
    assert_eq!(net.way_goods.len(), net.way_load.len());
    for (i, g) in net.way_goods.iter().enumerate() {
        let sum: f64 = g.iter().map(|x| x.1).sum();
        assert!((sum - net.way_load[i]).abs() < 1e-9, "way {i}: goods sum {sum} vs load {}", net.way_load[i]);
    }
    for hop in [0, 1] {
        let names: Vec<&str> = net.way_goods[hop].iter().map(|x| x.0).collect();
        assert!(names.contains(&"iron") && names.contains(&"salt"), "hop {hop}: {names:?}");
    }
    assert!(net.way_goods[2].is_empty(), "an unrelated way carries no goods");
}

/// Protects: the seven keys `CIV_CONSUMED_RESOURCES` excludes can never be imports, so
/// they can never be flows however much of them a settlement has. This
/// asserts `TradeBalance`'s asymmetry survives into the match rather than
/// being quietly worked around.
#[test]
fn a_good_that_can_never_be_an_import_produces_no_flow() {
    // Protects: a good that can never be an import (such as gold) produces no flow and no
    // unmet need.
    let s = vec![place(0, 0, false, 1000), place(1, 0, false, 1000)];
    // `gold` is exportable and never importable, so no importer list exists
    let b = vec![balance(&["gold"], &[]), balance(&["gold"], &[])];
    let net = run(&s, &b, &[], 160.0);
    assert!(net.flows.is_empty());
    assert!(net.unmet.is_empty());
}

/// Protects: two runs on the same input agree exactly. Nothing is cached across calls
/// and nothing is order-dependent past the settlement order itself.
#[test]
fn the_match_is_deterministic() {
    // Protects: two runs on the same input give identical flows, unmet needs and way
    // loads, and the fixture is non-empty so the check reaches the code.
    let s = vec![
        place(0, 0, false, 1200),
        place(3, 2, false, 900),
        place(9, 5, true, 400),
        place(12, 1, true, 2100),
    ];
    let b = vec![
        balance(&["iron", "timber"], &["salt"]),
        balance(&["salt"], &["iron"]),
        balance(&["salt"], &["timber"]),
        balance(&[], &["iron", "salt", "timber"]),
    ];
    let ways = vec![way(0, 1, 35.0), way(1, 3, 90.0)];
    let a = run(&s, &b, &ways, 200.0);
    let c = run(&s, &b, &ways, 200.0);
    assert_eq!(a.flows, c.flows);
    assert_eq!(a.unmet, c.unmet);
    assert_eq!(a.way_load, c.way_load);
    assert!(!a.flows.is_empty(), "the fixture must actually reach the code");
}

/// Protects: empty and mismatched inputs return an empty network rather than panicking
/// — this runs behind a user-pressed button on whatever state the app is in.
#[test]
fn degenerate_inputs_are_empty_not_a_panic() {
    // Protects: empty or mismatched inputs return the default network, never a panic.
    assert_eq!(run(&[], &[], &[], 800.0), TradeNetwork::default());
    let s = vec![place(0, 0, false, 100)];
    assert_eq!(run(&s, &[], &[], 800.0), TradeNetwork::default());
}

// ----------------------------------------------------------- civ_food_shed
//
// `ECONOMY_SCOPE.md` milestone 2's own function -- see `civ_food_shed`'s doc
// comment for the reference lines and what this pass found already ported
// versus what it built. No golden fixture: pure, branch-complete, no
// RNG/state, every branch traceable to the reference with no iteration
// order to get subtly wrong -- the same justification `civ_resource_trade_balance`'s
// own tests (this crate's `lib.rs`) already used for real unit tests in
// place of a Node-harness extraction, and it applies here for the same
// reasons.

/// Test fixture: a no-water [`Navigability`] (`NavKind::None`), so trade mode
/// and reach are decided by roads alone.
fn landlocked_nav() -> Navigability {
    Navigability { kind: NavKind::None, basis: "test" }
}

/// Every field this fixture family holds constant: `soil_ref` matches the
/// uniform `0.5` soil every test below uses (so `foodSurplusRatio` is being
/// exercised at its own calibration point, not off to one side of it), and
/// `sea`/`world_wrap` match every `place()`d settlement's own assumptions.
#[allow(clippy::too_many_arguments)]
fn shed_input<'a>(
    settlements: &'a [NamedSettlement],
    navigability: &'a [Navigability],
    farmers_per_urbanite: &'a [f64],
    dens: &'a [f32],
    soil: &'a [f32],
    field: &'a [f32],
    gw: usize,
    gh: usize,
    map_width_km: f64,
) -> FoodShedInput<'a> {
    FoodShedInput {
        settlements,
        navigability,
        farmers_per_urbanite,
        dens,
        soil,
        soil_ref: 0.5,
        field,
        gw,
        gh,
        sea: 0.42,
        world_wrap: false,
        map_width_km,
    }
}

/// `(settlements, farmers_per_urbanite, dens, soil, field)` -- everything
/// [`whole_grid_is_one_catchment`] builds, named once so its signature
/// reads rather than a five-tuple of collections.
type CatchmentFixture = (Vec<NamedSettlement>, [f64; 1], Vec<f32>, Vec<f32>, Vec<f32>);

/// A 5x5 world small enough that a `Metropolis`' own catchment radius (its
/// own doc comment on `catchment_radius_raw` explains the raw-vs-cells
/// distinction) covers every cell, including the far corner: `catR ≈ 5.64`
/// cells against a farthest corner-to-centre distance of `hypot(2,2) ≈
/// 2.83`. Every cell therefore fails `civ_food_shed`'s own
/// `dist_cells<=cat_r` hinterland-exclusion test, so `hinterland_capacity`
/// is `0.0` by construction and `local_capacity` alone is checkable in
/// closed form.
fn whole_grid_is_one_catchment(pop: u32, fpu: f64) -> CatchmentFixture {
    let gw = 5;
    let field = vec![0.6f32; gw * gw];
    let dens = vec![10.0f32; gw * gw]; // uniform -> the catchment mean is exactly 10.0
    let soil = vec![0.5f32; gw * gw]; // == soil_ref, so foodSurplusRatio sits at its own baseline
    let settlements = vec![place_kind(2, 2, false, pop, SettlementKind::Metropolis)];
    (settlements, [fpu], dens, soil, field)
}

/// Protects: `local_capacity` in closed form: `civ_catchment_pop` over a uniform
/// density field is just `density * catchment_km2` (the mean of a constant
/// is the constant), and at `soil == soil_ref` with the default
/// `FARMERS_PER_URBANITE`, `foodSurplusRatio` collapses to exactly
/// `FOOD_BASE_SURPLUS_RATIO = 1/9` (`food_surplus_ratio`'s own doc comment
/// on `is_default`) -- `civ_catchment_km2(Metropolis) == 2500.0`, so
/// `local_capacity == 25000/9`. `hinterland_capacity`/`import_capacity` are
/// both `0.0` (the fixture's own doc comment; `import` because there is
/// only one settlement), so `supported == local_capacity` exactly, and the
/// two `pop` values sit either side of `supported` -- the `sustainable`
/// flag and `over_by`'s rounding both get a real, closed-form assertion
/// rather than a sign check.
#[test]
fn food_shed_local_capacity_closed_form_when_hinterland_and_import_are_both_zero() {
    // Protects: local capacity equals 25 000/9 in closed form with zero hinterland and
    // import, and `sustainable` and `over_by` follow on either side of it.
    let nav = [landlocked_nav()];
    let expect_local = 25_000.0 / 9.0;

    let (s, fpu, dens, soil, field) = whole_grid_is_one_catchment(1000, FARMERS_PER_URBANITE);
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, 5, 5, 25.0);
    let mut rc = RoadComponents::build(1, &[]);
    let out = civ_food_shed(&input, &mut rc, 0);
    assert_eq!(out.hinterland_capacity, 0.0, "every cell is inside the settlement's own catchment");
    assert_eq!(out.import_capacity, 0.0, "one settlement has no possible supplier");
    assert!(
        (out.local_capacity - expect_local).abs() < 1e-6,
        "got {} want {expect_local}",
        out.local_capacity
    );
    assert!((out.supported - out.local_capacity).abs() < 1e-12);
    assert_eq!(out.limited_by, "local");
    assert!(out.sustainable, "pop 1000 is well under supported {expect_local}");
    assert_eq!(out.over_by, 0.0);

    // Same world, pop pushed past `supported` -- deficit, and `overBy` is
    // `Math.round(pop-supported)` on a genuinely positive value.
    let (s2, fpu2, dens2, soil2, field2) = whole_grid_is_one_catchment(3000, FARMERS_PER_URBANITE);
    let input2 = shed_input(&s2, &nav, &fpu2, &dens2, &soil2, &field2, 5, 5, 25.0);
    let mut rc2 = RoadComponents::build(1, &[]);
    let out2 = civ_food_shed(&input2, &mut rc2, 0);
    assert!(!out2.sustainable, "pop 3000 exceeds supported {expect_local}");
    let expect_over = js_round(3000.0 - expect_local);
    assert!((out2.over_by - expect_over).abs() < 1e-6, "got {} want {expect_over}", out2.over_by);
}

/// Protects: the money test: the SAME grid, the same population, two different
/// `farmers_per_urbanite` values -- and `local_capacity` genuinely differs.
/// This is `AG_TECH_LEVELS`' route to influencing the trade/economy layer;
/// `roster.rs`'s own module doc used to say no such route was ported.
#[test]
fn food_shed_ag_tech_genuinely_changes_local_capacity() {
    // Protects: a lower farmers-per-urbanite (improved agriculture) raises local capacity
    // more than fourfold on the same grid, so ag-tech reaches the trade layer.
    let nav = [landlocked_nav()];

    let (s9, fpu9, dens9, soil9, field9) = whole_grid_is_one_catchment(1000, FARMERS_PER_URBANITE);
    let input9 = shed_input(&s9, &nav, &fpu9, &dens9, &soil9, &field9, 5, 5, 25.0);
    let mut rc9 = RoadComponents::build(1, &[]);
    let traditional = civ_food_shed(&input9, &mut rc9, 0).local_capacity;

    // farmers_per_urbanite = 1.0 ("Improved Agrarian" in AG_TECH_LEVELS) --
    // far fewer farmers needed per urbanite, so far more of the catchment's
    // ceiling is exportable surplus.
    let (s1, fpu1, dens1, soil1, field1) = whole_grid_is_one_catchment(1000, 1.0);
    let input1 = shed_input(&s1, &nav, &fpu1, &dens1, &soil1, &field1, 5, 5, 25.0);
    let mut rc1 = RoadComponents::build(1, &[]);
    let improved = civ_food_shed(&input1, &mut rc1, 0).local_capacity;

    assert!((traditional - 25_000.0 / 9.0).abs() < 1e-6);
    assert!((improved - 12_500.0).abs() < 1e-6, "0.5 * 25000 exactly, both operands exact in f64");
    assert!(
        improved > traditional * 4.0,
        "advanced ag-tech must lift the ceiling by more than a rounding error: {improved} vs {traditional}"
    );
}

/// Protects: A world where `cell_km` is chosen so `MAX_REACH_KM[Land]/cell_km == 1`
/// exactly, so the hinterland sweep only ever visits the immediate 3x3
/// block. Of its 8 non-centre cells, the 4 orthogonal ones sit at distance
/// `1.0` (inside the reach) and the 4 diagonal ones at `sqrt(2)` (just
/// outside it) -- a discrete geometric fact, not a re-derivation of the
/// `deliverable` decay curve (which has its own dedicated tests above and
/// is only ever called here, not recomputed).
#[test]
fn food_shed_hinterland_counts_exactly_the_four_orthogonal_neighbours_at_the_reach_cliff() {
    // Protects: the hinterland sweep counts exactly the four orthogonal neighbours at the
    // reach cliff and never visits cells outside the 3 x 3 block.
    let gw = 5;
    let cell_km = 220.0; // == MAX_REACH_KM[Land]
    let map_width_km = cell_km * gw as f64;
    let field = vec![0.6f32; gw * gw];
    let dens = vec![10.0f32; gw * gw];
    let soil = vec![0.5f32; gw * gw];
    let s = vec![place_kind(2, 2, false, 1, SettlementKind::Hamlet)];
    let fpu = [FARMERS_PER_URBANITE];
    let nav = [landlocked_nav()];
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, gw, gw, map_width_km);
    let mut rc = RoadComponents::build(1, &[]);
    let out = civ_food_shed(&input, &mut rc, 0);

    let frac = deliverable(1.0 * cell_km, TradeMode::Land);
    let sr = food_surplus_ratio(0.5, 0.5, FARMERS_PER_URBANITE);
    let expect = 4.0 * 10.0 * cell_km * cell_km * frac * sr;
    assert!(
        (out.hinterland_capacity - expect).abs() < 1e-6,
        "got {} want {expect} (4 orthogonal cells, not 8)",
        out.hinterland_capacity
    );

    // The same world with every cell OUTSIDE the scanned 3x3 block zeroed
    // out must read identically -- proving those cells are never visited,
    // not merely zero-weighted.
    let mut dens_clipped = vec![0.0f32; gw * gw];
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            let (x, y) = (2 + dx, 2 + dy);
            dens_clipped[y as usize * gw + x as usize] = 10.0;
        }
    }
    let input2 = shed_input(&s, &nav, &fpu, &dens_clipped, &soil, &field, gw, gw, map_width_km);
    let mut rc2 = RoadComponents::build(1, &[]);
    let out2 = civ_food_shed(&input2, &mut rc2, 0);
    assert_eq!(out.hinterland_capacity, out2.hinterland_capacity, "cells past the reach cliff must not matter");
}

/// Protects: A supplier one kilometre away, well inside `LOCAL_RADIUS_KM`, needs no
/// road at all (`_civFoodConnected`'s own first branch) -- so a zero-pop
/// neighbour with real catchment capacity shows up as real import capacity.
#[test]
fn food_shed_import_draws_from_a_nearby_zero_pop_neighbour_with_no_road_needed() {
    // Protects: a neighbour within the local radius supplies import capacity with no road
    // needed.
    let gw = 3;
    let field = vec![0.6f32; gw * gw];
    let dens = vec![10.0f32; gw * gw];
    let soil = vec![0.5f32; gw * gw];
    // 1 km apart: cell_km = map_width_km / gw = 3/3 = 1.0.
    let s = vec![place(0, 0, false, 500), place(1, 0, false, 0)];
    let fpu = [FARMERS_PER_URBANITE, FARMERS_PER_URBANITE];
    let nav = [landlocked_nav(), landlocked_nav()];
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, gw, gw, 3.0);
    let mut rc = RoadComponents::build(2, &[]);
    let out = civ_food_shed(&input, &mut rc, 0);
    assert_eq!(out.suppliers, 1);
    assert!(out.import_capacity > 0.0);
    assert_eq!(out.best_mode, TradeMode::Land);
}

/// Protects: the same neighbour, moved past `LOCAL_RADIUS_KM` with no road between
/// them: `_civFoodConnected` refuses it, so the same spare capacity
/// contributes nothing, mirroring `connectivity_is_local_radius_then_water_then_road`
/// above but through `civ_food_shed` rather than `connected` directly.
#[test]
fn food_shed_import_is_refused_without_connectivity_even_with_real_spare_capacity() {
    // Protects: a neighbour past the local radius with no road contributes nothing, through
    // `civ_food_shed` rather than `connected` directly.
    let gw = 15;
    let field = vec![0.6f32; gw * gw];
    let dens = vec![10.0f32; gw * gw];
    let soil = vec![0.5f32; gw * gw];
    // 10 cells apart at cell_km = 150/15 = 10 -> 100 km: past LOCAL_RADIUS_KM
    // (50) and past neither end has water, so no road means no connection.
    let s = vec![place(0, 0, false, 500), place(10, 0, false, 0)];
    let fpu = [FARMERS_PER_URBANITE, FARMERS_PER_URBANITE];
    let nav = [landlocked_nav(), landlocked_nav()];
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, gw, gw, 150.0);
    let mut rc = RoadComponents::build(2, &[]); // no ways
    let out = civ_food_shed(&input, &mut rc, 0);
    assert_eq!(out.suppliers, 0);
    assert_eq!(out.import_capacity, 0.0);
}

/// Protects: the reference's negated `!(spare>0)` form matters when
/// `farmers_per_urbanite` itself is `NaN` (a defensive case, not a real
/// roster value): `js_max`/division propagate the `NaN` into `food_surplus_ratio`'s
/// own `y_sub`, and that function's OWN negated guard collapses it to a
/// clean `0.0` ratio rather than a `NaN` surplus -- proved end to end here,
/// not just at `food_surplus_ratio` in isolation.
#[test]
fn food_shed_nan_farmers_per_urbanite_yields_zero_local_capacity_not_nan() {
    // Protects: a NaN farmers-per-urbanite gives zero local capacity and a finite
    // `supported`, not a NaN surplus.
    let nav = [landlocked_nav()];
    let (s, _, dens, soil, field) = whole_grid_is_one_catchment(1000, 0.0);
    let fpu = [f64::NAN];
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, 5, 5, 25.0);
    let mut rc = RoadComponents::build(1, &[]);
    let out = civ_food_shed(&input, &mut rc, 0);
    assert_eq!(out.local_capacity, 0.0, "must collapse to zero, not propagate NaN");
    assert!(out.supported.is_finite());
}

/// Protects: `soilAt?soilAt[li]:0.5` -- an empty/mis-sized soil slice reads as
/// uniform `0.5` everywhere, matching a world with real `0.5` soil exactly.
#[test]
fn food_shed_missing_soil_defaults_to_one_half_everywhere() {
    // Protects: an empty soil slice reads as uniform 0.5 soil, identical to a world with
    // real 0.5 soil.
    let nav = [landlocked_nav()];
    let (s, fpu, dens, soil, field) = whole_grid_is_one_catchment(1000, FARMERS_PER_URBANITE);
    let with_soil = {
        let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, 5, 5, 25.0);
        let mut rc = RoadComponents::build(1, &[]);
        civ_food_shed(&input, &mut rc, 0)
    };
    let without_soil: Vec<f32> = Vec::new();
    let missing = {
        let input = shed_input(&s, &nav, &fpu, &dens, &without_soil, &field, 5, 5, 25.0);
        let mut rc = RoadComponents::build(1, &[]);
        civ_food_shed(&input, &mut rc, 0)
    };
    assert_eq!(with_soil, missing);
}

/// Protects: A `p_idx` past the settlement slice returns the reference's own baseline
/// object untouched, matching the reference's `if(!p||...) return out;`
/// guard rather than panicking.
#[test]
fn food_shed_out_of_range_index_returns_the_default() {
    // Protects: a settlement index past the slice returns `FoodShed::default()`, not a
    // panic.
    let nav = [landlocked_nav()];
    let (s, fpu, dens, soil, field) = whole_grid_is_one_catchment(1000, FARMERS_PER_URBANITE);
    let input = shed_input(&s, &nav, &fpu, &dens, &soil, &field, 5, 5, 25.0);
    let mut rc = RoadComponents::build(1, &[]);
    assert_eq!(civ_food_shed(&input, &mut rc, 1), FoodShed::default());
    assert_eq!(civ_food_shed(&input, &mut rc, 99), FoodShed::default());
}

/// Protects: `pop<=supported*1.0001` -- the reference's own 0.01% slack, checked on
/// both sides against the SAME multiplication `civ_food_shed` performs
/// (not an assumed decimal), since `1.0001` is not exactly representable.
#[test]
fn food_shed_sustainable_flag_honours_the_reference_slack() {
    // Protects: `sustainable` allows the reference's 0.01 percent slack (`supported*1.0001`)
    // and fails just past it.
    let nav = [landlocked_nav()];
    let supported = 12_500.0; // whole_grid_is_one_catchment @ fpu=1.0, from the closed-form test above
    let boundary = supported * 1.0001;

    let (s_in, fpu, dens, soil, field) = whole_grid_is_one_catchment((boundary - 0.01) as u32, 1.0);
    let input_in = shed_input(&s_in, &nav, &fpu, &dens, &soil, &field, 5, 5, 25.0);
    let mut rc_in = RoadComponents::build(1, &[]);
    assert!(civ_food_shed(&input_in, &mut rc_in, 0).sustainable, "just inside the slack");

    let (s_out, fpu2, dens2, soil2, field2) = whole_grid_is_one_catchment((boundary + 1.0) as u32, 1.0);
    let input_out = shed_input(&s_out, &nav, &fpu2, &dens2, &soil2, &field2, 5, 5, 25.0);
    let mut rc_out = RoadComponents::build(1, &[]);
    assert!(!civ_food_shed(&input_out, &mut rc_out, 0).sustainable, "past the slack");
}

// ------------------------------------- smelting and salt (`ECONOMY_SCOPE.md`)
//
// `golden_parity_smelting_salt.rs` compares both functions against the
// reference over three worlds. These tests exist because a mutation sweep
// over the new constants and branches found six the golden fixtures could
// not reach -- every test below was written to kill a named survivor, and
// says which.

/// Test fixture: [`ResourcePotentials`] over `n` cells with all fifteen resource
/// fields zero, for a test to raise only the one it is about.
fn zero_pots(n: usize) -> ResourcePotentials {
    let z = || vec![0.0f32; n];
    ResourcePotentials {
        copper: z(),
        tin: z(),
        iron: z(),
        gold: z(),
        salt: z(),
        timber: z(),
        lead: z(),
        silver: z(),
        clay: z(),
        buildstone: z(),
        flint: z(),
        obsidian: z(),
        gems: z(),
        sulfur: z(),
        alum: z(),
    }
}

/// A 3x3 all-land world at the default 800 km map width, where every tier's
/// catchment radius is the `max(1, ...)` floor, so the disc around the
/// centre is exactly the five orthogonally-connected cells.
fn uniform_smelt(iron: f32, timber: f32, sea: f64, height: f32) -> Smelting {
    let n = 9;
    let field = vec![height; n];
    let mut res = zero_pots(n);
    res.iron = vec![iron; n];
    res.timber = vec![timber; n];
    let w = PlaceWorld {
        playa: &[],
        res: &res,
        field: &field,
        biome: &[],
        rain: &[],
        gw: 3,
        gh: 3,
        sea,
        map_width_km: 800.0,
    };
    civ_place_smelting(&w, 1, 1, SettlementKind::Village)
}

/// Protects: kills `ocean < sea -> <= sea`. The reference excludes a cell only when
/// `field[i] < sea`, so a cell sitting *exactly* at sea level is land and
/// counts -- a boundary no generated fixture lands on.
#[test]
fn smelting_counts_a_cell_exactly_at_sea_level() {
    // Protects: a cell exactly at sea level counts as land for smelting (kills
    // `ocean < sea -> <= sea`), and one just below does not.
    let at = uniform_smelt(1.0, 0.0, 0.5, 0.5);
    assert!(at.ore_kg_yr > 0.0, "a cell at exactly sea level must count as land");
    let below = uniform_smelt(1.0, 0.0, 0.5, 0.499);
    assert_eq!(below.ore_kg_yr, 0.0, "a cell below sea level must not");
    // Five cells (the r=1 disc), each 800/3 km square, 100 ha per km^2.
    let cell_ha = (800.0f64 / 3.0) * (800.0 / 3.0) * 100.0;
    assert!((at.ore_kg_yr - 5.0 * cell_ha * ORE_KG_PER_HA_YR).abs() < 1e-6);
}

/// Protects: kills `fuel_poor 0.5 -> 0.6` and `ore_rich 2.0 -> 1.9`. Both flags are
/// bracketed from each side, at fuel/ore ratios no generated world produced:
/// `iron_from_fuel/iron_from_ore` is `(1000/6.7)/(900*0.33) = 0.50254` times
/// `timber/iron`, so the four pairs below sit at 0.283, 0.565, 1.950 and
/// 2.010 -- two of them inside the `[0.5,0.6)` and `(1.9,2.0]` windows the
/// mutants would have moved the thresholds into.
#[test]
fn fuel_poor_and_ore_rich_brackets_are_the_reference_multiples() {
    // Protects: the fuel-poor (0.5) and ore-rich (2.0) thresholds, bracketed from each
    // side (kills 0.5 -> 0.6 and 2.0 -> 1.9).
    let ratio = |iron: f32, timber: f32| {
        let s = uniform_smelt(iron, timber, 0.42, 1.0);
        let from_fuel = s.charcoal_kg_yr / CHARCOAL_PER_IRON_KG;
        let from_ore = s.ore_kg_yr * ORE_TO_BLOOM_RECOVERY;
        (s, from_fuel / from_ore)
    };

    let (poor, r) = ratio(0.8, 0.45);
    assert!(r < 0.5, "ratio {r} should be under the fuel-poor threshold");
    assert!(poor.fuel_poor && poor.limited_by == "fuel");

    let (just_ok, r) = ratio(0.8, 0.9);
    assert!((0.5..0.6).contains(&r), "ratio {r} must sit between 0.5 and 0.6");
    assert!(!just_ok.fuel_poor, "0.5 is the threshold, not 0.6");
    assert_eq!(just_ok.limited_by, "fuel", "fuel still binds below 1.0");

    let (just_under, r) = ratio(0.25, 0.97);
    assert!((1.9..2.0).contains(&r), "ratio {r} must sit between 1.9 and 2.0");
    assert!(!just_under.ore_rich, "2.0 is the threshold, not 1.9");

    let (over, r) = ratio(0.25, 1.0);
    assert!(r > 2.0, "ratio {r} should clear the ore-rich threshold");
    assert!(over.ore_rich && over.limited_by == "ore");
}

/// Protects: `Math.min` propagates `NaN`; `f64::min` absorbs it. A single unusable
/// resource cell must leave `iron_kg_yr` unusable rather than silently
/// reporting the other budget as the answer.
#[test]
fn smelting_propagates_nan_the_way_math_min_does() {
    // Protects: a NaN ore cell leaves `iron_kg_yr` NaN as `Math.min` would, rather than
    // reporting the fuel budget as the answer.
    let mut res = zero_pots(9);
    res.iron = vec![f32::NAN; 9];
    res.timber = vec![1.0; 9];
    let field = vec![1.0f32; 9];
    let w = PlaceWorld {
        playa: &[],
        res: &res,
        field: &field,
        biome: &[],
        rain: &[],
        gw: 3,
        gh: 3,
        sea: 0.42,
        map_width_km: 800.0,
    };
    let s = civ_place_smelting(&w, 1, 1, SettlementKind::Village);
    assert!(s.iron_kg_yr.is_nan(), "f64::min would have returned the fuel budget here");
    assert!(s.charcoal_kg_yr > 0.0, "the fuel side is still real");
    assert_eq!(s.limited_by, "ore", "`NaN < x` is false in JS and in Rust");
}

/// Protects: the reference's two early-outs (`!field`, `!pots.iron`) and its
/// `if(pots.timber)` guard, which is the only one that still produces a
/// number: no woodland at all is maximally fuel-poor, not an error.
#[test]
fn smelting_absent_fields_match_the_reference_guards() {
    // Protects: the reference's early-outs for missing field or iron, and its
    // `if(pots.timber)` guard, which makes no woodland maximally fuel-poor.
    let res = zero_pots(9);
    let field = vec![1.0f32; 9];
    let world = |res: &ResourcePotentials, field: &[f32]| civ_place_smelting(
        &PlaceWorld {
            playa: &[],
            res,
            field,
            biome: &[],
            rain: &[],
            gw: 3,
            gh: 3,
            sea: 0.42,
            map_width_km: 800.0,
        },
        1,
        1,
        SettlementKind::Village,
    );
    // `!field`
    assert_eq!(world(&res, &[]), Smelting::default());
    // `!pots.iron`
    let mut no_iron = zero_pots(9);
    no_iron.iron = vec![];
    assert_eq!(world(&no_iron, &field), Smelting::default());
    // `if(pots.timber)` -- ore with no woodland field at all.
    let mut no_timber = zero_pots(9);
    no_timber.iron = vec![1.0; 9];
    no_timber.timber = vec![];
    let s = world(&no_timber, &field);
    assert_eq!(s.woodland_ha, 0.0);
    assert!(s.ore_kg_yr > 0.0 && s.iron_kg_yr == 0.0 && s.fuel_poor && s.limited_by == "fuel");
}

/// Protects: A world whose only variable is the salt mean, so the 0.25 threshold can
/// be approached from both sides. Kills `SALT_DEPOSIT_MEAN .25 -> .20`
/// (0.22 must stay `none`) and pins the reference's strict `>` (an exact
/// 0.25 is not a deposit).
#[test]
fn salt_deposit_threshold_is_strictly_above_one_quarter() {
    // Protects: a salt deposit needs a mean strictly above 0.25 (0.25 itself is not one;
    // kills `.25 -> .20`).
    let verdict = |salt: f32| {
        let n = 81;
        let mut res = zero_pots(n);
        res.salt = vec![salt; n];
        let field = vec![1.0f32; n];
        let w = PlaceWorld {
            playa: &[],
            res: &res,
            field: &field,
            biome: &[],
            rain: &[],
            gw: 9,
            gh: 9,
            sea: 0.42,
            map_width_km: 800.0,
        };
        civ_salt_access(&w, 4, 4, NavKind::None)
    };
    assert_eq!(verdict(0.22).source, "none", "0.22 is not a deposit");
    assert_eq!(verdict(0.25).source, "none", "the reference's test is `>0.25`, not `>=`");
    assert_eq!(verdict(0.26), SaltAccess { has: true, source: "salt deposit" });
}

/// Protects: kills `salt radius /128 -> /8`. `_civSaltAccess` calls
/// `_civPlaceResourceContext(p)` with **no** radius, so the window is that
/// function's own default `max(3, round(GW/128))` -- not the settlement's
/// catchment radius and not any other derivation of `GW`. A nine-cell salt
/// blob on a 32-wide grid means 9/29 = 0.310 at radius 3 (a deposit) and
/// 9/49 = 0.184 at radius 4 (not one), so the verdict names the radius.
#[test]
fn salt_deposit_window_is_the_resource_contexts_own_default_radius() {
    // Protects: the salt window is `_civPlaceResourceContext`'s own default radius (3 on
    // this grid), not the catchment radius (kills `/128 -> /8`).
    let (gw, gh) = (32usize, 32usize);
    let n = gw * gh;
    let mut res = zero_pots(n);
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            res.salt[(16 + dy) as usize * gw + (16 + dx) as usize] = 1.0;
        }
    }
    let field = vec![1.0f32; n];
    let w = PlaceWorld {
        playa: &[],
        res: &res,
        field: &field,
        biome: &[],
        rain: &[],
        gw,
        gh,
        sea: 0.42,
        map_width_km: 800.0,
    };
    // The default radius really is 3 here, and it is not the catchment one.
    assert_eq!(js_max(3.0, js_round(gw as f64 / 128.0)) as usize, 3);
    let mean3 = crate::civ_place_resource_context(&res, &field, gw, gh, 0.42, 16, 16, 3, false);
    let mean4 = crate::civ_place_resource_context(&res, &field, gw, gh, 0.42, 16, 16, 4, false);
    assert!(mean3["salt"] > SALT_DEPOSIT_MEAN && mean4["salt"] < SALT_DEPOSIT_MEAN);
    assert_eq!(civ_salt_access(&w, 16, 16, NavKind::None).source, "salt deposit");
}

/// Protects: kills `salt-lake cell clamp removed`. Branch 3 comes from
/// `_umSiteProfile`, which clamps its cell into the grid before indexing;
/// branch 2 comes from `_civPlaceResourceContext`, which does not clamp and
/// bounds-tests each disc cell instead. Both are reproduced, so an
/// out-of-range position reads the corner cell for the lake test while its
/// resource window comes back empty -- an asymmetry no in-range fixture can
/// show.
#[test]
fn salt_lake_cell_is_clamped_while_the_deposit_window_is_not() {
    // Protects: an out-of-range position clamps to the corner cell for the salt-lake test
    // while its deposit window stays empty (kills the removed clamp).
    let (gw, gh) = (8usize, 8usize);
    let n = gw * gh;
    let mut res = zero_pots(n);
    res.salt = vec![1.0f32; n]; // a deposit everywhere, if the window reached
    let field = vec![1.0f32; n];
    let mut biome = vec![crate::BIOME_GRASS; n];
    biome[n - 1] = BIOME_LAKE;
    let mut rain = vec![0.9f32; n];
    rain[n - 1] = 0.1;
    let w = PlaceWorld {
        playa: &[],
        res: &res,
        field: &field,
        biome: &biome,
        rain: &rain,
        gw,
        gh,
        sea: 0.42,
        map_width_km: 800.0,
    };
    // Far enough out that the whole radius-3 disc misses the grid.
    let out = civ_salt_access(&w, gw + 10, gh + 10, NavKind::None);
    assert_eq!(out, SaltAccess { has: true, source: "salt lake" }, "clamped to (gw-1, gh-1)");
    // In range on the same corner, the deposit branch fires first.
    assert_eq!(civ_salt_access(&w, gw - 1, gh - 1, NavKind::None).source, "salt deposit");
}

/// Protects: the reference tries sea, then deposit, then lake, and the first that
/// fires wins. A coastal settlement standing on an arid salt lake with a
/// deposit under it still reports `sea salt`.
#[test]
fn salt_branch_order_is_sea_then_deposit_then_lake() {
    // Protects: salt branches fire in the order sea, deposit, lake, the first match
    // winning.
    let n = 81;
    let mut res = zero_pots(n);
    res.salt = vec![1.0f32; n];
    let field = vec![1.0f32; n];
    let biome = vec![BIOME_LAKE; n];
    let rain = vec![0.1f32; n];
    let w = |r: &ResourcePotentials, nav: NavKind| {
        civ_salt_access(
            &PlaceWorld {
                playa: &[],
                res: r,
                field: &field,
                biome: &biome,
                rain: &rain,
                gw: 9,
                gh: 9,
                sea: 0.42,
                map_width_km: 800.0,
            },
            4,
            4,
            nav,
        )
    };
    assert_eq!(w(&res, NavKind::Sea).source, "sea salt");
    assert_eq!(w(&res, NavKind::River).source, "salt deposit");
    // Without the deposit, the same place falls through to the lake.
    let dry = zero_pots(n);
    assert_eq!(w(&dry, NavKind::River).source, "salt lake");
    assert_eq!(w(&dry, NavKind::Stream).source, "salt lake");
}

/// Protects: ruling ET follow-up: a basin the lake balance dried (a playa) is a salt-lake
/// source, under the same dry-place gate (rain under 0.30) as a lake biome. It is
/// land under the climate biome, so without the mask the place has no salt.
#[test]
fn a_playa_is_a_salt_lake_source_in_a_dry_place() {
    // Protects: the playa branch of `civ_salt_access` -- fires on a playa cell in dry country,
    // not on a wet one, not without the mask, and never ahead of sea or deposit salt.
    let (gw, gh) = (9usize, 9usize);
    let n = gw * gh;
    let res = zero_pots(n);
    let field = vec![1.0f32; n];
    let biome = vec![crate::BIOME_GRASS; n];
    let mut playa = vec![0u8; n];
    playa[4 * gw + 4] = 1;
    let mk = |playa: &[u8], rain: f32| {
        let rain = vec![rain; n];
        civ_salt_access(
            &PlaceWorld { playa, res: &res, field: &field, biome: &biome, rain: &rain, gw, gh, sea: 0.42, map_width_km: 800.0 },
            4,
            4,
            NavKind::River,
        )
    };
    assert_eq!(mk(&playa, 0.1), SaltAccess { has: true, source: "salt lake" });
    assert_eq!(mk(&playa, 0.5), SaltAccess::default(), "a wet place is no evaporite flat");
    assert_eq!(mk(&[], 0.1), SaltAccess::default(), "no mask, no playa");
    assert_eq!(mk(&vec![0u8; n], 0.1), SaltAccess::default(), "a mask with no playa under the place");
}

// ===================== `civ_place_archetype` / `civ_place_pastoral_balance` / `civ_place_trade` =====

use std::collections::HashMap;

/// Test fixture: a world- or place-mean map built from `(resource key, mean)`
/// pairs.
fn wm(pairs: &[(&'static str, f64)]) -> HashMap<&'static str, f64> {
    pairs.iter().copied().collect()
}

/// Protects: an empty place mean returns `None` before even the specialisation check.
#[test]
fn archetype_empty_mean_returns_none_before_any_branch_runs() {
    // The reference's `if(!rc||!rc.mean) return null;` fires before even the
    // specialisation check -- an empty `mean` must short-circuit past a
    // `specialisation` that would otherwise have matched.
    let mean = HashMap::new();
    let world_mean = HashMap::new();
    assert_eq!(civ_place_archetype(&mean, &world_mean, 0.9, 0.9, Some("pastoral")), None);
}

/// Protects: bog iron needs both iron richness (1.8 times the world mean) and wet
/// conditions.
#[test]
fn archetype_bog_iron_needs_both_iron_richness_and_wet() {
    let mean = wm(&[("iron", 0.19)]);
    let world_mean = wm(&[("iron", 0.10)]); // threshold = 0.10*1.8 = 0.18
    assert_eq!(
        civ_place_archetype(&mean, &world_mean, 0.56, 0.9, None),
        Some("bog_iron"),
        "rich and wet must match"
    );
    assert_eq!(
        civ_place_archetype(&mean, &world_mean, 0.54, 0.9, None),
        None,
        "rich but not wet must fall through every branch"
    );
}

/// Protects: when two archetypes both match, the earlier one in the reference's order
/// wins.
#[test]
fn archetype_priority_order_is_most_specific_first() {
    // bog_iron and bronze_hub are both satisfiable at once; bog_iron is
    // listed first and must win.
    let mean = wm(&[("iron", 1.0), ("tin", 1.0), ("copper", 1.0)]);
    let world_mean = wm(&[("iron", 0.1), ("tin", 0.1), ("copper", 0.1)]);
    assert_eq!(civ_place_archetype(&mean, &world_mean, 0.9, 0.9, None), Some("bog_iron"));
}

/// Protects: with no world mean the richness threshold falls back to the absolute 0.25
/// floor.
#[test]
fn archetype_without_a_world_mean_falls_back_to_the_absolute_quarter() {
    let world_mean = HashMap::new();
    assert_eq!(
        civ_place_archetype(&wm(&[("obsidian", 0.30)]), &world_mean, 0.0, 0.9, None),
        Some("obsidian"),
        "0.30 clears the reference's absolute 0.25 floor"
    );
    assert_eq!(
        civ_place_archetype(&wm(&[("obsidian", 0.20)]), &world_mean, 0.0, 0.9, None),
        None,
        "0.20 does not"
    );
}

/// Protects: a pastoral specialisation yields the pastoral archetype only after the
/// earlier branches miss, and the specialisation `none` is not one.
#[test]
fn archetype_pastoral_specialisation_only_fires_with_no_richer_match_ahead_of_it() {
    // Non-empty but irrelevant to every earlier branch, so only the
    // specialisation check can fire.
    let mean = wm(&[("dummy", 0.0)]);
    let world_mean = HashMap::new();
    assert_eq!(
        civ_place_archetype(&mean, &world_mean, 0.0, 0.9, Some("pastoral")),
        Some("pastoral")
    );
    assert_eq!(
        civ_place_archetype(&mean, &world_mean, 0.0, 0.9, Some("none")),
        None,
        "'none' is not a real specialisation, matching the reference's own filter"
    );
}

/// Protects: arid salt needs both salt richness (1.6 times the world mean) and
/// aridity.
#[test]
fn archetype_arid_salt_needs_both_salt_richness_and_aridity() {
    let mean = wm(&[("salt", 1.0)]);
    let world_mean = wm(&[("salt", 0.1)]); // threshold = 0.1*1.6 = 0.16
    assert_eq!(civ_place_archetype(&mean, &world_mean, 0.0, 0.20, None), Some("arid_salt"));
    assert_eq!(
        civ_place_archetype(&mean, &world_mean, 0.0, 0.50, None),
        None,
        "rich in salt but not arid must not match"
    );
}

/// A 3x3 all-land world at the default 800 km map width, Village tier --
/// radius 1, so the disc is exactly the five orthogonally-connected cells
/// (matching `uniform_smelt`'s own established fixture shape above).
struct PastoralFixture {
    k: Vec<f32>,
    water: Vec<f32>,
    biome: Vec<u8>,
    rain: Vec<f32>,
    field: Vec<f32>,
}

impl PastoralFixture {
    /// All-land 3 x 3 defaults: k 0, water 0.9, rain 0.9, field 1.0, and biome 7
    /// (grass, open and non-forested).
    fn new() -> Self {
        PastoralFixture {
            k: vec![0.0; 9],
            water: vec![0.9; 9],
            biome: vec![7u8; 9], // grass -- open, non-forested
            rain: vec![0.9; 9],
            field: vec![1.0; 9],
        }
    }
    /// Runs [`civ_place_pastoral_balance`] for a Village at (1, 1) on this 3 x 3
    /// world (sea level 0.42, map width 800 km).
    fn run(&self) -> PastoralBalance {
        civ_place_pastoral_balance(
            &self.k, &self.water, &self.biome, &self.rain, &self.field, 1, 1,
            SettlementKind::Village, 3, 3, 0.42, 800.0,
        )
    }
}

/// Protects: mode-1 cells under forest do not count as pasture, while the same cells
/// on open land do.
#[test]
fn pastoral_balance_forested_open_land_is_not_pasture() {
    let mut fx = PastoralFixture::new();
    // k=0.15 is mode 1 (pastoral-eligible) everywhere in the disc: below the
    // 0.28 crop floor, at or above the 0.10 pasture floor.
    fx.k = vec![0.15; 9];
    fx.biome = vec![5u8; 9]; // BIOME_TEMP_FOREST
    let forested = fx.run();
    assert_eq!(forested.pasture_share, 0.0, "mode-1 forest must not count as pasture");
    assert_eq!(forested.crop_share, 0.0);

    fx.biome = vec![7u8; 9]; // grass -- the same mode, open land
    let open = fx.run();
    assert_eq!(open.pasture_share, 1.0, "the same mode-1 cells on open land are pasture");
    assert_eq!(open.mode, "pastoral");
}

/// Protects: the manure uplift and crop-competition values match the formula, pinned to
/// the reference's literals (0.35 and 0.45) rather than to the constants.
#[test]
fn pastoral_balance_manure_uplift_and_competition_match_the_formula() {
    let mut fx = PastoralFixture::new();
    // The 3x3 "+"-disc around (1,1) is indices {1,3,4,5,7}. Two crop cells
    // (mode 3), two pasture cells (mode 1, open), one neither (desert,
    // forced to mode 0 regardless of k/water/rain).
    fx.k = vec![0.9, 0.9, 0.9, 0.9, 0.15, 0.15, 0.9, 0.0, 0.9];
    fx.biome[7] = 9; // BIOME_DESERT
    let out = fx.run();
    assert!((out.pasture_share - 0.4).abs() < 1e-9);
    assert!((out.crop_share - 0.4).abs() < 1e-9);
    // Pinned against the reference's own literals (0.35 max uplift, 0.45
    // ideal share) rather than recomputed from `MANURE_MAX_UPLIFT`/
    // `PASTURE_IDEAL_SHARE` -- otherwise a mutation to either constant would
    // pass this test by construction, since both sides would move together.
    // d = |0.4-0.45|/0.45 = 0.11111...; uplift = 0.35 * (1-d) * min(1,1.2).
    let expected_uplift = 0.35 * (1.0 - (0.4f64 - 0.45).abs() / 0.45) * (0.4f64 * 3.0).min(1.0);
    assert!((expected_uplift - 0.311_111_111_111).abs() < 1e-9, "hand check of the pin itself");
    assert!(
        (out.manure_uplift - expected_uplift).abs() < 1e-9,
        "got {} expected {expected_uplift}",
        out.manure_uplift
    );
    assert!((out.competition - 0.64).abs() < 1e-9);
    assert_eq!(out.mode, "mixed", "neither share exceeds twice the other");
}

/// Protects: a mismatched `k` length or an all-ocean disc returns
/// `PastoralBalance::default()`, not a panic.
#[test]
fn pastoral_balance_degenerate_inputs_return_the_default_not_a_panic() {
    let fx = PastoralFixture::new();
    // Mismatched `k` length -- the reference's own `if(!K) return out;`.
    let short_k = civ_place_pastoral_balance(
        &[], &fx.water, &fx.biome, &fx.rain, &fx.field, 1, 1, SettlementKind::Village, 3, 3, 0.42,
        800.0,
    );
    assert_eq!(short_k, PastoralBalance::default());

    // Every cell below sea level -- the disc has land but zero of it here.
    let all_ocean = vec![0.0f32; 9];
    let ocean = civ_place_pastoral_balance(
        &fx.k, &fx.water, &fx.biome, &fx.rain, &all_ocean, 1, 1, SettlementKind::Village, 3, 3,
        0.42, 800.0,
    );
    assert_eq!(ocean, PastoralBalance::default());
}

/// A 9x9 all-land world, Village tier, settlement at the centre -- both the
/// hinterland window (`max(3,round(9/128))=3`) and the catchment disc
/// (`radius 1`) fit inside it without clipping.
struct TradeFixture {
    res: ResourcePotentials,
    field: Vec<f32>,
    biome: Vec<u8>,
    rain: Vec<f32>,
    k: Vec<f32>,
    water: Vec<f32>,
    flood: Vec<f32>,
}

impl TradeFixture {
    /// A 9 x 9 all-land world: zero resources, field 1.0, grass biome, rain 0.5,
    /// k 0, water 0.5, no flood. Test-local defaults, not reference values.
    fn new() -> Self {
        let n = 81;
        TradeFixture {
            res: zero_pots(n),
            field: vec![1.0; n],
            biome: vec![7u8; n],
            rain: vec![0.5; n],
            k: vec![0.0; n],
            water: vec![0.5; n],
            flood: vec![0.0; n],
        }
    }
    /// Borrows this fixture as the 9 x 9 [`PlaceWorld`] (sea level 0.42, map width
    /// 800 km) the place-trade functions take.
    fn world(&self) -> PlaceWorld<'_> {
        PlaceWorld {
            playa: &[],
            res: &self.res,
            field: &self.field,
            biome: &self.biome,
            rain: &self.rain,
            gw: 9,
            gh: 9,
            sea: 0.42,
            map_width_km: 800.0,
        }
    }
}

/// Runs [`civ_place_trade`] for a Village at (4, 4) of the [`TradeFixture`] with
/// the given specialisation, world mean, food, smelting and salt verdicts and
/// navigability. Exists so each test names only what it varies.
#[allow(clippy::too_many_arguments)]
fn run_trade(
    fx: &TradeFixture,
    specialisation: Option<&str>,
    world_mean: &HashMap<&str, f64>,
    food: FoodSurplus,
    food_shed: FoodShed,
    smelt: Smelting,
    salt: SaltAccess,
    nav_kind: NavKind,
) -> PlaceTrade {
    civ_place_trade(
        &fx.world(), &fx.k, &fx.water, &fx.flood, 4, 4, SettlementKind::Village, specialisation,
        world_mean, food, food_shed, smelt, salt, nav(nav_kind),
    )
}

/// Test fixture: an all-zero [`FoodSurplus`] that still reads as a surplus, so
/// food neither adds an import nor blocks a specialisation's implied one.
fn no_food() -> FoodSurplus {
    FoodSurplus { ceiling: 0.0, sustainable: 0.0, actual: 0.0, net: 0.0, surplus: true }
}

/// Protects: a specialisation exports its good and implies a food import, and the
/// hinterland basis does not fire without a world mean.
#[test]
fn place_trade_specialisation_exports_its_good_and_implies_a_food_import() {
    let fx = TradeFixture::new();
    let out = run_trade(
        &fx, Some("mining"), &HashMap::new(), no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    assert_eq!(out.exports, vec!["ore"]);
    assert_eq!(out.imports, vec!["food"]);
    assert_eq!(out.basis, vec!["specialisation"], "hinterland must not fire with no world mean");
    assert_eq!(out.checklist.len(), 7);
}

/// Protects: a genuine food surplus clears the specialisation's inferred food import
/// and exports food.
#[test]
fn place_trade_food_surplus_overrides_the_specialisation_food_need() {
    let fx = TradeFixture::new();
    let food = FoodSurplus { ceiling: 100.0, sustainable: 80.0, actual: 30.0, net: 50.0, surplus: true };
    let out = run_trade(
        &fx, Some("mining"), &HashMap::new(), food, FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    assert!(!out.imports.contains(&"food"), "a genuine surplus must clear the inferred need");
    assert!(out.exports.contains(&"food"));
    assert_eq!(out.basis, vec!["specialisation", "food surplus"]);
}

/// Protects: a food deficit with no viable supply actively removes the inferred food
/// import and sets `food_unsupported`.
#[test]
fn place_trade_food_deficit_with_no_reachable_supply_is_unsupported_not_an_import() {
    let fx = TradeFixture::new();
    let food = FoodSurplus { ceiling: 50.0, sustainable: 40.0, actual: 140.0, net: -100.0, surplus: false };
    let shed = FoodShed { import_capacity: 6.0, hinterland_capacity: 4.0, ..FoodShed::default() };
    let out = run_trade(
        &fx, Some("mining"), &HashMap::new(), food, shed, Smelting::default(), SaltAccess::default(),
        NavKind::None,
    );
    assert!(
        !out.imports.contains(&"food"),
        "the specialisation-implied need must be actively removed, not just never added"
    );
    assert!(out.food_unsupported);
    assert!(out.basis.iter().any(|b| b.contains("no viable supply")));
}

/// Protects: a food deficit within reach is a real food import, not unsupported.
#[test]
fn place_trade_food_deficit_within_reach_is_a_real_import() {
    let fx = TradeFixture::new();
    let food = FoodSurplus { ceiling: 50.0, sustainable: 40.0, actual: 50.0, net: -10.0, surplus: false };
    let shed = FoodShed { import_capacity: 6.0, hinterland_capacity: 6.0, ..FoodShed::default() };
    let out = run_trade(
        &fx, None, &HashMap::new(), food, shed, Smelting::default(), SaltAccess::default(),
        NavKind::None,
    );
    assert!(out.imports.contains(&"food"));
    assert!(!out.food_unsupported);
    assert!(out.basis.contains(&"food deficit (importable)"));
}

/// Protects: fuel-poor smelting removes iron from exports and adds a charcoal import.
#[test]
fn place_trade_fuel_poor_smelting_pulls_iron_back_out_of_exports() {
    let mut fx = TradeFixture::new();
    fx.res.iron = vec![0.5; 81]; // uniform -> the windowed mean is ~0.5 too
    let world_mean = wm(&[("iron", 0.1)]); // ratio 5 > 1.35 -> hinterland export
    let smelt = Smelting { fuel_poor: true, ..Smelting::default() };
    let out = run_trade(
        &fx, None, &world_mean, no_food(), FoodShed::default(), smelt, SaltAccess::default(),
        NavKind::None,
    );
    assert!(!out.exports.contains(&"iron"), "ore in the ground, not iron you can make");
    assert!(out.imports.contains(&"charcoal"));
    assert!(out.basis.contains(&"fuel-limited smelting"));
}

/// Protects: a settlement with salt access never imports salt and records the source.
#[test]
fn place_trade_salt_access_clears_the_inferred_import_and_records_its_source() {
    let mut fx = TradeFixture::new();
    fx.res.salt = vec![0.01; 81]; // scarce here
    let world_mean = wm(&[("salt", 0.5)]); // ratio 0.02 < 0.65 -> hinterland import
    let salt = SaltAccess { has: true, source: "sea salt" };
    let out = run_trade(
        &fx, None, &world_mean, no_food(), FoodShed::default(), Smelting::default(), salt,
        NavKind::None,
    );
    assert!(!out.imports.contains(&"salt"), "never import salt this settlement can make itself");
    assert_eq!(out.salt_source, Some("sea salt"));
}

/// Protects: the husbandry checklist item reads specialisation and timber scarcity,
/// not its own (empty) resource list.
#[test]
fn place_trade_checklist_husbandry_reads_specialisation_and_timber_not_its_own_empty_list() {
    let mut fx = TradeFixture::new();
    fx.res.timber = vec![0.9; 81]; // plenty of timber -- would read "met" on a naive test
    let out = run_trade(
        &fx, None, &HashMap::new(), no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    let husbandry = out.checklist.iter().find(|c| c.key == "husbandry").unwrap();
    assert!(!husbandry.met, "high timber with no pastoral specialisation is not husbandry access");

    fx.res.timber = vec![0.1; 81]; // scarce timber -> open grazing land, per the reference's own rule
    let out = run_trade(
        &fx, None, &HashMap::new(), no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    let husbandry = out.checklist.iter().find(|c| c.key == "husbandry").unwrap();
    assert!(husbandry.met);
}

/// Protects: the fibre checklist item follows pasture share, not the alum resource
/// field.
#[test]
fn place_trade_checklist_fibre_reads_pastoral_shares_not_alum() {
    let mut fx = TradeFixture::new();
    // Zero alum everywhere -- a resources-only test would call this unmet.
    // k=0.15 in the pastoral catchment disc is mode 1 on open (grass) land,
    // so the pastoral pass reports real pasture share.
    fx.k = vec![0.15; 81];
    let out = run_trade(
        &fx, None, &HashMap::new(), no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    let fibre = out.checklist.iter().find(|c| c.key == "fibre").unwrap();
    assert!(out.pastoral.pasture_share > 0.05);
    assert!(fibre.met, "fibre access follows land use, not the alum resource field");
}

/// Protects: `trade_isolated` follows reach: a bulk export with no navigable water is
/// isolated, and the same export from a sea port is not.
#[test]
fn place_trade_isolated_flag_follows_reach_not_export_count() {
    let mut fx = TradeFixture::new();
    fx.res.timber = vec![0.9; 81];
    let world_mean = wm(&[("timber", 0.1)]); // ratio 9 > 1.35 -> hinterland export
    let landlocked = run_trade(
        &fx, None, &world_mean, no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::None,
    );
    assert_eq!(landlocked.exports, vec!["timber"]);
    assert!(landlocked.trade_isolated, "a bulk good with no navigable water is a local economy");

    let coastal = run_trade(
        &fx, None, &world_mean, no_food(), FoodShed::default(), Smelting::default(),
        SaltAccess::default(), NavKind::Sea,
    );
    assert!(!coastal.trade_isolated, "the same bulk export reaches long range from a sea port");
}

// ------------------------------------------- IN-13 parity: factions, no tariff

/// A seeded, deliberately busy fixture: 60 settlements on the 16x16 test
/// world at 50 km/cell, so pairs fall on every side of `LOCAL_RADIUS_KM`
/// and of the land/river/sea reach cliffs; ~30% coastal; every key
/// exported by ~20% and imported by ~20%; 50 random ways. `factions` picks
/// each settlement's faction: `1` for all of them, or `1..=5` drawn.
fn parity_fixture(mixed_factions: bool) -> (Vec<NamedSettlement>, Vec<TradeBalance>, Vec<Way>) {
    let mut st: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        st = st.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (st >> 33) as u32
    };
    let n = 60;
    let mut s = Vec::with_capacity(n);
    let mut b = Vec::with_capacity(n);
    for _ in 0..n {
        let (x, y) = ((next() % 16) as usize, (next() % 16) as usize);
        let coastal = next() % 10 < 3;
        let pop = 50 + next() % 20_000;
        let mut p = place(x, y, coastal, pop);
        let f = 1 + (next() % 5) as i32;
        if mixed_factions {
            p.placement.faction = f;
        }
        s.push(p);
        let mut bal = TradeBalance::default();
        for &k in CIV_RESOURCE_KEYS.iter() {
            match next() % 5 {
                0 => bal.exports.push(k),
                1 => bal.imports.push(k),
                _ => {}
            }
        }
        b.push(bal);
    }
    let ways = (0..50)
        .map(|_| way((next() % n as u32) as usize, (next() % n as u32) as usize, 100.0))
        .collect();
    (s, b, ways)
}

/// FNV-1a over every pre-IN-13-pricing field of the answer, bit-exact:
/// each flow's endpoints, good, mode, reach, distance, deliverable and
/// volume; every unmet need; every way's load.
fn parity_digest(net: &TradeNetwork) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for &x in bytes {
            h ^= x as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for f in &net.flows {
        eat(&(f.from as u64).to_le_bytes());
        eat(&(f.to as u64).to_le_bytes());
        eat(f.good.as_bytes());
        eat(&[f.mode as u8, f.reach as u8]);
        eat(&f.distance_km.to_bits().to_le_bytes());
        eat(&f.deliverable.to_bits().to_le_bytes());
        eat(&f.volume.to_bits().to_le_bytes());
    }
    for u in &net.unmet {
        eat(&(u.settlement as u64).to_le_bytes());
        eat(u.good.as_bytes());
        eat(&[u.exporter_exists as u8]);
    }
    for v in &net.way_load {
        eat(&v.to_bits().to_le_bytes());
    }
    h
}

/// Recorded by running this exact fixture through `trade_flows` at `842faf5`,
/// before factions, price or tariff existed (567 flows, 45 unmet needs).
/// A literal, not a recomputation: asserting the new code against itself
/// would hold for any output.
///
/// Re-recorded 2026-12-22 (FX-10c, Ruling LE), from `0x1556_7c7d_f335_b4f9`: `deliverable`'s halving with distance
/// takes `js_pow` instead of the platform's `pow`, which moves last bits of flow sizes. The change is that one call:
/// the commit before it still gave the old value, and the 567 flows and 45 unmet needs stand.
const PRE_PRICING_DIGEST: u64 = 0xe172_b064_06e6_5996;

/// Protects: ruling AE's own open question 3: the faction-aware match must not move
/// the single-faction, no-tariff answer.
#[test]
fn parity_one_faction_no_tariff_is_bit_identical_to_the_pre_pricing_match() {
    // Protects: Ruling AE open question 3: with one faction and no tariff the match is
    // bit-identical to the recorded pre-pricing digest (a literal, not a recomputation).
    let (s, b, w) = parity_fixture(false);
    let net = run(&s, &b, &w, 800.0);
    assert_eq!((net.flows.len(), net.unmet.len()), (567, 45), "fixture must stay busy");
    assert_eq!(parity_digest(&net), PRE_PRICING_DIGEST);
    assert!(net.flows.iter().all(|f| f.from_faction == 1 && f.to_faction == 1 && f.tariff == 0.0));
}

/// Protects: stronger than the ruling asked: five factions, still no tariff rows —
/// faction membership alone must change nothing.
#[test]
fn parity_many_factions_no_tariff_is_bit_identical_too() {
    // Protects: five factions with no tariff rows still give the pre-pricing digest, and
    // the fixture really crosses factions.
    let (s, b, w) = parity_fixture(true);
    let net = run(&s, &b, &w, 800.0);
    assert_eq!(parity_digest(&net), PRE_PRICING_DIGEST);
    let cross = net.flows.iter().filter(|f| f.from_faction != f.to_faction).count();
    assert!(cross > 100, "the fixture must really cross factions, got {cross}");
}

/// Protects: A zero-rate row is the same as no row — the natural default of Ruling AE.
#[test]
fn a_zero_rate_tariff_row_changes_nothing() {
    // Protects: a zero-rate tariff row is the same as no row.
    let (s, b, w) = parity_fixture(true);
    let t = [Tariff { importer: 2, exporter: 3, rate: 0.0 }];
    assert_eq!(parity_digest(&run_t(&s, &b, &w, 800.0, &t)), PRE_PRICING_DIGEST);
}

// ----------------------------------------------------------- price and tariff

/// Protects: `scarcity_price` literals: 1 when balanced, 1.5 and 0.5 at 3:1, 0 (not NaN)
/// with no market, and approaching 2 from below at extreme scarcity.
#[test]
fn scarcity_price_literals() {
    assert_eq!(scarcity_price(100.0, 100.0), 1.0, "balanced market is 1");
    assert_eq!(scarcity_price(300.0, 100.0), 1.5);
    assert_eq!(scarcity_price(100.0, 300.0), 0.5);
    assert_eq!(scarcity_price(0.0, 0.0), 0.0, "no market is 0, not NaN");
    // bounded without a clamp: extreme scarcity approaches 2 from below
    assert!(scarcity_price(1e12, 1.0) < 2.0 && scarcity_price(1e12, 1.0) > 1.99);
}

/// Protects: price is per good, from TradeBalance's verdicts weighted by the same
/// population scale the allocation uses: one importer of 1000 against one
/// exporter of 1000 is D = 1000, S = 0.6 · 1000 = 600, price = 2000/1600.
#[test]
fn flows_carry_the_goods_scarcity_price() {
    // Protects: each flow carries its good's scarcity price, computed from population-weighted
    // demand and supply.
    let s = vec![place(0, 0, false, 1000), place(1, 0, false, 1000), place(2, 0, false, 1000)];
    // iron: one exporter, two importers (scarce); salt: two exporters, one importer
    let b = vec![
        balance(&["iron", "salt"], &[]),
        balance(&["salt"], &["iron"]),
        balance(&[], &["iron", "salt"]),
    ];
    let net = run(&s, &b, &[], 160.0);
    let p = |g: &str| net.flows.iter().find(|f| f.good == g).unwrap().price;
    assert_eq!(p("iron"), 2.0 * 2000.0 / (2000.0 + 600.0));
    assert_eq!(p("salt"), 2.0 * 1000.0 / (1000.0 + 1200.0));
    assert!(p("iron") > 1.0 && p("salt") < 1.0, "scarce above par, glutted below");
}

/// Test fixture: iron exporter 0 (faction 2), importer 1 (faction 3, 40 km by
/// road) and importer 2 (faction 2, 30 km by road), so one flow crosses factions
/// and one does not.
fn two_faction_pair() -> (Vec<NamedSettlement>, Vec<TradeBalance>, Vec<Way>) {
    let mut s = vec![place(0, 0, false, 1000), place(4, 0, false, 500), place(3, 0, false, 800)];
    s[0].placement.faction = 2; // exporter, faction 2
    s[1].placement.faction = 3; // importer, faction 3
    s[2].placement.faction = 2; // second importer, same faction as the exporter
    let b = vec![balance(&["iron"], &[]), balance(&[], &["iron"]), balance(&[], &["iron"])];
    (s, b, vec![way(0, 1, 40.0), way(0, 2, 30.0)])
}

/// Protects: direction of effect: a nonzero tariff strictly lowers the taxed flow's
/// volume and value (volume · price), lowers what its way carries, and
/// leaves the same-faction flow and its way untouched.
#[test]
fn a_tariff_strictly_reduces_only_the_flow_it_taxes() {
    // Protects: a nonzero tariff lowers only the taxed flow's volume, value and way load,
    // leaving the same-faction flow and its way bit-identical.
    let (s, b, w) = two_faction_pair();
    let free = run(&s, &b, &w, 160.0);
    let t = [Tariff { importer: 3, exporter: 2, rate: 0.25 }];
    let taxed = run_t(&s, &b, &w, 160.0, &t);
    assert_eq!(free.flows.len(), 2);
    assert_eq!(taxed.flows.len(), 2);
    let (f0, t0) = (&free.flows[0], &taxed.flows[0]);
    assert_eq!((t0.from, t0.to, t0.from_faction, t0.to_faction), (0, 1, 2, 3));
    assert_eq!(t0.tariff, 0.25);
    assert!(t0.volume < f0.volume);
    assert_eq!(t0.volume, f0.volume * 0.75);
    assert!(t0.volume * t0.price < f0.volume * f0.price, "value falls");
    assert!(taxed.way_load[0] < free.way_load[0], "the way carries the landed volume");
    // the same-faction flow is bit-identical
    assert_eq!(taxed.flows[1], free.flows[1]);
    assert_eq!(taxed.way_load[1].to_bits(), free.way_load[1].to_bits());
}

/// Protects: A tariff is the importer's policy: the reverse row taxes nothing here.
#[test]
fn a_tariff_is_directional() {
    // Protects: a tariff is the importer's policy: the reverse row taxes nothing.
    let (s, b, w) = two_faction_pair();
    let reverse = [Tariff { importer: 2, exporter: 3, rate: 0.5 }];
    assert_eq!(run_t(&s, &b, &w, 160.0, &reverse), run(&s, &b, &w, 160.0));
}

/// Protects: rate 1 is an embargo: the taxed flow is dropped, not kept at zero, and
/// the demand is not silently moved onto another supplier.
#[test]
fn a_full_tariff_is_an_embargo() {
    // Protects: a rate-1 tariff drops the taxed flow and does not move its demand onto
    // another supplier.
    let (s, b, w) = two_faction_pair();
    let t = [Tariff { importer: 3, exporter: 2, rate: 1.0 }];
    let net = run_t(&s, &b, &w, 160.0, &t);
    assert_eq!(net.flows.len(), 1);
    assert_eq!(net.flows[0].to, 2);
    assert_eq!(net.way_load[0], 0.0);
}

/// Protects: `tariff_rate` clamps to [0, 1], treats NaN and negative as 0, ignores a
/// faction taxing itself and returns 0 where no row exists.
#[test]
fn tariff_rate_clamps_and_ignores_bad_rows() {
    let t = [
        Tariff { importer: 1, exporter: 2, rate: 3.0 },
        Tariff { importer: 2, exporter: 1, rate: f64::NAN },
        Tariff { importer: 3, exporter: 1, rate: -0.5 },
        Tariff { importer: 4, exporter: 4, rate: 0.5 },
    ];
    assert_eq!(tariff_rate(&t, 1, 2), 1.0);
    assert_eq!(tariff_rate(&t, 2, 1), 0.0, "NaN never leaks into a volume");
    assert_eq!(tariff_rate(&t, 3, 1), 0.0);
    assert_eq!(tariff_rate(&t, 4, 4), 0.0, "a faction cannot tax itself");
    assert_eq!(tariff_rate(&t, 9, 9), 0.0);
    assert_eq!(tariff_rate(&t, 5, 6), 0.0, "no row, no levy");
}

// ------------------------------------------------------------ sea caravans

/// Test fixture: a hand-built flow of `volume` units of `good` from `from` to
/// `to` by `mode`. Only the four fields [`sea_caravans`] reads are meaningful;
/// the rest are placeholders, not a model of a matched flow.
fn flow(from: usize, to: usize, good: &'static str, mode: TradeMode, volume: f64) -> TradeFlow {
    TradeFlow {
        from,
        to,
        good,
        mode,
        reach: Reach::Long,
        distance_km: 1.0,
        deliverable: 1.0,
        volume,
        from_faction: 1,
        to_faction: 1,
        price: 1.0,
        tariff: 0.0,
    }
}

/// Protects: ruling AQ's sea caravan, read as one row per unordered port pair: both
/// directions of a pair are one lane, a good moving both ways is one entry,
/// land and river flows make no sea caravan, and the rows come heaviest first.
#[test]
fn sea_caravans_are_one_per_port_pair_combining_both_directions() {
    // Protects: `sea_caravans` keys lanes by the unordered pair (a flow 3->1 and 1->3
    // share a lane), merges a good across directions, ignores non-sea flows, sums goods
    // to the load, and sorts by load descending with the pair as tie-break.
    let net = TradeNetwork {
        flows: vec![
            flow(3, 1, "iron", TradeMode::Sea, 10.0),
            flow(1, 3, "salt", TradeMode::Sea, 4.0),
            flow(1, 3, "iron", TradeMode::Sea, 1.0),
            flow(0, 2, "grain", TradeMode::Land, 99.0),
            flow(0, 2, "wool", TradeMode::River, 98.0),
            flow(2, 0, "wine", TradeMode::Sea, 20.0),
            flow(5, 4, "silk", TradeMode::Sea, 7.0),
            flow(6, 7, "gold", TradeMode::Sea, 7.0),
        ],
        ..Default::default()
    };
    let lanes = sea_caravans(&net);
    let pairs: Vec<(usize, usize)> = lanes.iter().map(|l| (l.a, l.b)).collect();
    // 20 (0,2) > 15 (1,3) > 7 (4,5) = 7 (6,7), the tie broken by the pair.
    assert_eq!(pairs, vec![(0, 2), (1, 3), (4, 5), (6, 7)]);
    assert_eq!(lanes[0].load, 20.0, "the land and river flows on (0,2) are not sea trade");
    assert_eq!(lanes[0].goods, vec![("wine", 20.0)]);
    assert_eq!(lanes[1].load, 15.0);
    assert_eq!(lanes[1].flows, 3);
    assert_eq!(lanes[1].goods, vec![("iron", 11.0), ("salt", 4.0)], "iron both ways is one entry");
    for l in &lanes {
        assert!(l.a < l.b);
        let sum: f64 = l.goods.iter().map(|g| g.1).sum();
        assert_eq!(sum, l.load);
    }
    assert!(sea_caravans(&TradeNetwork::default()).is_empty(), "no flows, no caravans");
}

/// Protects: end to end on the tiny world: three ports matched by [`trade_flows`] give
/// exactly one caravan per pair that trades by sea, and together the lanes
/// carry exactly the sea flows' volume -- no more (nothing invented) and no
/// less (nothing dropped).
#[test]
fn sea_caravans_carry_exactly_the_matched_sea_volume() {
    // Protects: on a real match, the lanes' total equals the sum of sea-mode flow
    // volumes, every lane's pair actually trades by sea, and every sea-trading pair
    // has a lane.
    let s = vec![place(0, 0, true, 1000), place(15, 0, true, 1000), place(15, 15, true, 500)];
    let b = vec![balance(&["iron"], &["salt"]), balance(&["salt"], &["iron"]), balance(&[], &["iron"])];
    let net = run(&s, &b, &[], 320.0);
    let sea: Vec<&TradeFlow> = net.flows.iter().filter(|f| f.mode == TradeMode::Sea).collect();
    assert!(sea.len() >= 3, "fixture must match iron both ways and salt back: {:?}", net.flows);
    let lanes = sea_caravans(&net);
    let mut want: Vec<(usize, usize)> = sea.iter().map(|f| (f.from.min(f.to), f.from.max(f.to))).collect();
    want.sort();
    want.dedup();
    let mut got: Vec<(usize, usize)> = lanes.iter().map(|l| (l.a, l.b)).collect();
    got.sort();
    assert_eq!(got, want);
    assert_eq!(got, vec![(0, 1), (0, 2)], "the fixture's two lanes");
    let lane_total: f64 = lanes.iter().map(|l| l.load).sum();
    let flow_total: f64 = sea.iter().map(|f| f.volume).sum();
    assert!((lane_total - flow_total).abs() < 1e-9, "{lane_total} vs {flow_total}");
    let first = lanes.iter().find(|l| (l.a, l.b) == (0, 1)).unwrap();
    let names: Vec<&str> = first.goods.iter().map(|g| g.0).collect();
    assert!(names.contains(&"iron") && names.contains(&"salt"), "{names:?}");
}
