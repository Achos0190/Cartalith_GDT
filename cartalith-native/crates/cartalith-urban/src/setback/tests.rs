//! CS-1's tests (Ruling HS): the two point choosers of [`super`] on hand-built rasters. Every expected point and
//! distance is a literal worked out from the raster, never read back from a constant, so a changed
//! [`super::COAST_FRONT_M`], [`super::COAST_CAP_M`], [`super::RIVER_CAP_M`], [`super::H_FLOOD_M`] or a flipped
//! comparison turns one of them red. Since Ruling IX (2026-12-06): the coarse-grid walk, the coast's "no reading",
//! the landing's walk ([`super::tobler_kmh`], [`super::walk_minutes`]), the hard ([`super::lay_hard`]) and the
//! record of a market moved afterwards ([`super::moved_record`]).

use super::*;

/// The raster cell edge, metres: the host's 22 m water raster the setback reads (`SetbackCtx::cell_m`).
const C: f64 = 22.0;

/// A `mw` by `mh` raster of 22 m cells with sea in its first two rows (y < 44 m), flat ground 1 m above sea
/// elsewhere, each land cell's sea distance its centre's height above the sea edge, and the switches on.
fn coast(mw: usize, mh: usize) -> SetbackCtx {
    let mut sc = SetbackCtx { coast: true, river: true, fine: true, mw, mh, cell_m: C, ..Default::default() };
    for j in 0..mh {
        for _ in 0..mw {
            let sea = j < 2;
            sc.bits.push(if sea { SEA } else { 0 });
            sc.ground_m.push(if sea { -1.0 } else { 1.0 });
            sc.sea_m.push(if sea { 0.0 } else { ((j as f64 + 0.5) * C - 44.0) as f32 });
        }
    }
    sc
}

/// A `wet` test that finds no water anywhere, for the tests whose subject is not water.
fn dry(_: Vec2) -> bool {
    false
}

/// Protects: the coastal rule's plain case ([`coast_market`], [`COAST_FRONT_M`]): with no hazard reason the market comes to 70 m from the sea edge
/// (a literal worked from the raster, 44 m + 70 m) with no record, since a town that simply came to the water has nothing to report; and a market already
/// nearer than that stays where it is.
#[test]
fn a_coastal_market_with_no_reason_comes_to_seventy_metres_from_the_sea() {
    let sc = coast(20, 40);
    let (m, water, rec) = coast_market(&sc, Vec2::new(220.0, 440.0), &dry).expect("the rule acts");
    assert_eq!((m.x, m.y), (220.0, 114.0), "44 m sea edge + 70 m");
    assert_eq!((water.x, water.y), (220.0, 44.0));
    assert!(rec.is_none(), "no reason, no record");
    // A market already nearer than that stays where it is.
    let (m2, _, _) = coast_market(&sc, Vec2::new(220.0, 90.0), &dry).unwrap();
    assert_eq!((m2.x, m2.y), (220.0, 90.0));
}

/// Protects: the coastal hazard walk: a market whose 70 m point is under storm surge moves to the nearest reason-free cell, ties going to the higher
/// ground, and the record carries the reason, the new point and its distance from the sea; a cell that [`coast_market`]'s `wet` test calls water
/// is never chosen.
#[test]
fn a_surge_band_sets_the_market_back_to_the_nearest_free_cell_preferring_higher_ground() {
    let mut sc = coast(20, 40);
    // Surge over rows 2..=6 (y 44..154): the 70 m point (y 114, row 5) is in it.
    for j in 2..7 {
        for i in 0..20 {
            sc.bits[j * 20 + i] |= SURGE;
        }
    }
    // Row 7's centres stand at y 165; columns 9 and 10 (x 209, 231) are equally near x 220. Column 10 is higher.
    sc.ground_m[7 * 20 + 10] = 5.0;
    let (m, _, rec) = coast_market(&sc, Vec2::new(220.0, 440.0), &dry).unwrap();
    assert_eq!((m.x, m.y), (231.0, 165.0));
    let rec = rec.expect("a reason is recorded");
    assert_eq!(rec.water, SetbackWater::Coast);
    assert_eq!(rec.reasons, SURGE);
    assert_eq!(rec.to, Some((Vec2::new(231.0, 165.0), 121.0)), "165 - 44 m from the sea");
    assert_eq!(rec.describe(), "set back 121 m (storm surge)");
    // A wet cell is never chosen: with row 7 water to the site, row 8 (y 187) is.
    let wet = |p: Vec2| p.y > 154.0 && p.y < 176.0;
    let (m, _, _) = coast_market(&sc, Vec2::new(220.0, 440.0), &wet).unwrap();
    assert_eq!(m.y, 187.0);
}

/// Protects: [`COAST_CAP_M`] (600 m) as an inclusive limit on the coast: safe ground at exactly 600 m is taken, at 600.5 m it is out of reach and the
/// market stays at the water with the record "no safe ground in reach". A flipped `<=` turns the first half red.
#[test]
fn the_coastal_cap_is_six_hundred_metres_inclusive() {
    let mut sc = coast(20, 40);
    // Every land cell has a reason, but one, whose sea distance is set by hand.
    for j in 2..40 {
        for i in 0..20 {
            sc.bits[j * 20 + i] |= MARSH;
        }
    }
    let k = 30 * 20 + 10;
    sc.bits[k] = 0;
    sc.sea_m[k] = 600.0;
    let (_, _, rec) = coast_market(&sc, Vec2::new(220.0, 440.0), &dry).unwrap();
    assert_eq!(rec.unwrap().to.map(|t| t.1), Some(600.0), "600 m is within the cap");
    sc.sea_m[k] = 600.5;
    let (m, _, rec) = coast_market(&sc, Vec2::new(220.0, 440.0), &dry).unwrap();
    let rec = rec.unwrap();
    assert_eq!(rec.to, None, "600.5 m is past it: no safe ground in reach");
    assert_eq!((m.x, m.y), (220.0, 114.0), "the market stays at the water");
    assert_eq!(rec.describe(), "no safe ground in reach (marsh or flood)");
}

/// Protects: the coastal rule's three refusals ([`coast_market`] returns `None`): the switch off, a coarse grid (no per-cell reading, Ruling HS), and a
/// raster with no sea cell. The layout before the ruling is `None` by control flow, never a market placed at a default point.
#[test]
fn the_coastal_rule_does_not_act_switched_off_on_a_coarse_grid_or_with_no_sea() {
    let mc = Vec2::new(220.0, 440.0);
    assert!(coast_market(&SetbackCtx { coast: false, ..coast(20, 40) }, mc, &dry).is_none());
    assert!(coast_market(&SetbackCtx { fine: false, ..coast(20, 40) }, mc, &dry).is_none());
    let mut no_sea = coast(20, 40);
    no_sea.bits.iter_mut().for_each(|b| *b = 0);
    assert!(coast_market(&no_sea, mc, &dry).is_none());
}

/// A raster for the river walk: a river along y = 100 m, floodplain everywhere, the ground 0 m above the channel
/// up to row 13 and `terrace` m from row 14 (y from 308 m) on.
fn river(terrace: f32) -> (SetbackCtx, Vec<Vec2>) {
    let (mw, mh) = (20, 50);
    let mut sc = SetbackCtx { coast: true, river: true, fine: true, mw, mh, cell_m: C, ..Default::default() };
    for j in 0..mh {
        for _ in 0..mw {
            sc.bits.push(FLOODPLAIN);
            sc.ground_m.push(if j >= 14 { terrace } else { 0.0 });
            sc.sea_m.push(f32::INFINITY);
        }
    }
    (sc, vec![Vec2::new(0.0, 100.0), Vec2::new(440.0, 100.0)])
}

/// Protects: the terrace walk ([`river_market`], [`H_FLOOD_M`]): a floodplain market walks straight away from its river in 11 m steps to the first
/// ground 2 m or more above the channel (literal y 315, 215 m from the centreline), and ground only 1.9 m up is still flood ground, so the market
/// stays and the record says "no terrace in reach".
#[test]
fn a_floodplain_market_walks_away_from_its_river_to_the_first_ground_two_metres_up() {
    let (sc, rv) = river(2.0);
    let (m, rec) = river_market(&sc, &rv, Vec2::new(220.0, 150.0), &dry).expect("on floodplain");
    // 150 + 11 m steps: the first in row 14 (y >= 308) is 315.
    assert_eq!((m.x, m.y), (220.0, 315.0));
    assert_eq!(rec.to, Some((Vec2::new(220.0, 315.0), 215.0)));
    assert_eq!(rec.reasons, FLOODPLAIN);
    // Under two metres is still flood ground: no terrace in reach.
    let (sc, rv) = river(1.9);
    let (m, rec) = river_market(&sc, &rv, Vec2::new(220.0, 150.0), &dry).unwrap();
    assert_eq!(((m.x, m.y), rec.to), ((220.0, 150.0), None));
    assert_eq!(rec.describe(), "no terrace in reach (floodplain)");
}

/// Protects: the walk's three stops: a wetland terrace is skipped, water on the way ends the walk with no terrace, and [`RIVER_CAP_M`] (500 m from
/// the market) bounds it, a terrace in the last row inside it found and the same terrace one row further not.
#[test]
fn the_walk_skips_wetland_stops_at_water_and_at_five_hundred_metres() {
    let (mut sc, rv) = river(2.0);
    for i in 0..20 {
        sc.bits[14 * 20 + i] |= WETLAND;
    }
    let (m, _) = river_market(&sc, &rv, Vec2::new(220.0, 150.0), &dry).unwrap();
    assert_eq!(m.y, 337.0, "row 14 is wetland; row 15 starts at 330");
    let wet = |p: Vec2| p.y > 200.0 && p.y < 210.0;
    assert_eq!(river_market(&sc, &rv, Vec2::new(220.0, 150.0), &wet).unwrap().1.to, None, "water first");
    // The cap: from y 150, 500 m reaches y 650 (row 29). A terrace from row 30 (660) is out of reach, from row 29
    // (y 638..660, first step 645) in it.
    let mut far = river(0.0);
    for j in 29..50 {
        for i in 0..20 {
            far.0.ground_m[j * 20 + i] = 3.0;
        }
    }
    assert_eq!(river_market(&far.0, &far.1, Vec2::new(220.0, 150.0), &dry).unwrap().0.y, 645.0);
    for i in 0..20 {
        far.0.ground_m[29 * 20 + i] = 0.0;
    }
    assert_eq!(river_market(&far.0, &far.1, Vec2::new(220.0, 150.0), &dry).unwrap().1.to, None, "row 30 is past 500 m");
}

/// Protects: the river rule's guards ([`river_market`]): the switch, a floodplain flag on the market's own cell, and the market being under
/// [`H_FLOOD_M`] above the channel; and that a coarse grid without `coarse_walk` records "no terrace in reach" without moving the market.
#[test]
fn the_river_rule_needs_floodplain_low_ground_and_the_switch_and_never_walks_on_a_coarse_grid() {
    let mc = Vec2::new(220.0, 150.0);
    let (sc, rv) = river(2.0);
    assert!(river_market(&SetbackCtx { river: false, ..sc.clone() }, &rv, mc, &dry).is_none());
    let mut unflagged = sc.clone();
    unflagged.bits.iter_mut().for_each(|b| *b = 0);
    assert!(river_market(&unflagged, &rv, mc, &dry).is_none(), "not floodplain");
    let mut high = sc.clone();
    high.ground_m.iter_mut().for_each(|h| *h = 2.0);
    // The channel at y 100 is row 4, also 2 m: the market is 0 m above it. Raise the market's own cell only.
    high.ground_m.iter_mut().for_each(|h| *h = 0.0);
    high.ground_m[6 * 20 + 10] = 2.0;
    assert!(river_market(&high, &rv, mc, &dry).is_none(), "2 m above the channel is above flood level");
    let (m, rec) = river_market(&SetbackCtx { fine: false, ..sc }, &rv, mc, &dry).unwrap();
    assert_eq!(((m.x, m.y), rec.to), ((220.0, 150.0), None), "a coarse grid reports no terrace in reach");
}

/// Protects: Ruling IX point 3 (`urban_coarse_terrace`, [`SetbackCtx::coarse_walk`]): on a coarse grid the walk runs
/// and moves the market to the same terrace a fine grid finds (y 315, 215 m from the centreline at y 100); where the
/// ground never rises 2 m it still stays and records "no terrace in reach"; and the flag is read only on a coarse
/// grid's river rule (the coastal rule stays off there, and reports "no reading").
#[test]
fn a_coarse_grid_walks_to_a_terrace_only_with_its_switch() {
    let mc = Vec2::new(220.0, 150.0);
    let (sc, rv) = river(2.0);
    let coarse = SetbackCtx { fine: false, coarse_walk: true, ..sc };
    let (m, rec) = river_market(&coarse, &rv, mc, &dry).expect("on floodplain");
    assert_eq!(((m.x, m.y), rec.to), ((220.0, 315.0), Some((Vec2::new(220.0, 315.0), 215.0))));
    let (flat, rv) = river(1.9);
    let (m, rec) = river_market(&SetbackCtx { fine: false, coarse_walk: true, ..flat }, &rv, mc, &dry).unwrap();
    assert_eq!(((m.x, m.y), rec.to, rec.describe().as_str()), ((220.0, 150.0), None, "no terrace in reach (floodplain)"));
    // The coast: a coarse grid has no reading with or without the walk, and a fine one has a reading.
    let shore = coast(20, 40);
    let coarse_shore = SetbackCtx { fine: false, coarse_walk: true, ..shore.clone() };
    assert!(coast_market(&coarse_shore, Vec2::new(220.0, 440.0), &dry).is_none(), "no coastal market moves on a coarse grid");
    assert!(coast_no_reading(&coarse_shore) && !coast_no_reading(&shore), "coarse coast: no reading; fine coast: read");
    assert!(!coast_no_reading(&SetbackCtx { coast: false, ..coarse_shore }), "not coastal (or the switch off): nothing to say");
}

/// The Ruling HZ fixture site: a 150 m channel (y 550 to 700, centreline y = 625) through a 1 700 x 1 250 m box on a
/// real mask, as `cleanup`'s own real-map fixture lays it.
fn river_site() -> crate::site::Site {
    use crate::site::{SiteOpts, WaterCtx, build_site};
    let (mw, mh, cell_m) = (34usize, 25usize, 50.0f64);
    let mut mask = vec![0u8; mw * mh];
    let mut dt = vec![0.0f64; mw * mh];
    for j in 0..mh {
        for i in 0..mw {
            let yj = j as f64 * cell_m;
            mask[j * mw + i] = u8::from((550.0..700.0).contains(&yj));
            dt[j * mw + i] = (yj - 625.0).abs() / cell_m;
        }
    }
    let w = WaterCtx { mask, dt, mw, mh, cell_m, river_path: Some(vec![Vec2::new(0.0, 625.0), Vec2::new(1700.0, 625.0)]), river_width_m: Some(150.0), river_order: 4.0, sea_lake_cells: 0.0, open_water: None };
    let site = build_site(88, 1700.0, 1250.0, "river", SiteOpts { water: Some(w), ..Default::default() });
    assert!(site.real_river && site.uses_real_water);
    site
}

/// Protects: Ruling HZ's wall rule: a street that crosses the river and meets the wall with no gate within
/// [`GATE_NEAR_M`] gets one; one with a gate 5 m away gets none, one 15 m away gets one (the bar is the 12 m).
#[test]
fn a_bridge_road_at_the_wall_gets_a_gate_unless_one_is_near() {
    let site = river_site();
    let mut g = crate::graph::Graph::new();
    g.add_street(300.0, 500.0, 300.0, 730.0, "primary", 6.0, 0, "t");
    let ring = vec![Vec2::new(100.0, 100.0), Vec2::new(1500.0, 100.0), Vec2::new(1500.0, 545.0), Vec2::new(100.0, 545.0)];
    let mut wall = crate::growth::WallState { ring: Some(ring), land_arc: Some(vec![Vec2::new(100.0, 545.0), Vec2::new(1500.0, 545.0)]), ..Default::default() };
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 1);
    assert!((wall.gates[0].pt.y - 545.0).abs() < 1e-6 && (wall.gates[0].pt.x - 300.0).abs() < 1e-6);
    wall.gates = vec![crate::growth::Gate { pt: Vec2::new(305.0, 545.0), water: false, prov: String::new() }];
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 0);
    wall.gates = vec![crate::growth::Gate { pt: Vec2::new(315.0, 545.0), water: false, prov: String::new() }];
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 1);
}

/// Protects: Ruling HZ's street rule: with none of the market's streets across the river, one is laid from the street
/// end nearest it to the first dry ground past the centreline; with one already across, none; with the street end
/// off the market's own streets (a different component), the market's end is the one used.
#[test]
fn a_town_without_a_crossing_lays_one_from_its_street_end() {
    let site = river_site();
    let mut g = crate::graph::Graph::new();
    g.add_street(300.0, 400.0, 300.0, 520.0, "street", 4.0, 0, "t");
    let before = g.edges.len();
    assert!(reseek_crossing(&site, &mut g, Vec2::new(300.0, 400.0), 2.0));
    assert_eq!(g.edges.len(), before + 1);
    let e = g.edges.last().unwrap();
    let (a, b) = (g.nodes[e.a].pt(), g.nodes[e.b].pt());
    assert!((a.y - 520.0).abs() < 1e-6, "from the street end {a:?}");
    assert!((b.x - 300.0).abs() < 1e-6 && (700.0..=704.0).contains(&b.y), "to the far bank {b:?}");
    assert!(!reseek_crossing(&site, &mut g, Vec2::new(300.0, 400.0), 2.0), "already across");
    // A street end on the far bank's component only (not the market's): not used.
    let mut h = crate::graph::Graph::new();
    h.add_street(300.0, 400.0, 300.0, 440.0, "street", 4.0, 0, "t");
    h.add_street(900.0, 720.0, 900.0, 760.0, "street", 4.0, 0, "t");
    assert!(reseek_crossing(&site, &mut h, Vec2::new(300.0, 400.0), 2.0));
    let e = h.edges.last().unwrap();
    assert!((h.nodes[e.a].pt().y - 440.0).abs() < 1e-6);
}

/// Protects: Ruling HZ's wall rule for a road that stands outside the ring within the clear distance (a graze, no true
/// crossing): the gate goes at its midpoint when the land arc is 10 m away, not when it is 40 m away.
#[test]
fn a_bridge_road_grazing_the_wall_gets_a_gate_at_its_midpoint() {
    let site = river_site();
    let mut g = crate::graph::Graph::new();
    g.add_street(300.0, 530.0, 300.0, 730.0, "primary", 6.0, 0, "t");
    let ring = vec![Vec2::new(100.0, 100.0), Vec2::new(1500.0, 100.0), Vec2::new(1500.0, 500.0), Vec2::new(100.0, 500.0)];
    let mut wall = crate::growth::WallState { ring: Some(ring.clone()), land_arc: Some(vec![Vec2::new(310.0, 600.0), Vec2::new(310.0, 660.0)]), ..Default::default() };
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 1);
    assert!((wall.gates[0].pt.y - 630.0).abs() < 1e-6);
    wall.gates.clear();
    wall.land_arc = Some(vec![Vec2::new(340.0, 600.0), Vec2::new(340.0, 660.0)]);
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 0);
}


/// Protects: Ruling IB's bridge road (PS-7): the streets joining a crossing to the market are the shortest way from the
/// market to the bridge's nearer end, a branch off it is not, and a quay is walked but never returned.
#[test]
fn the_bridge_road_is_the_way_from_the_market_to_the_crossing() {
    let site = river_site();
    let mut g = crate::graph::Graph::new();
    g.add_street(300.0, 300.0, 300.0, 520.0, "street", 4.0, 0, "approach");
    g.add_street(300.0, 520.0, 300.0, 730.0, "primary", 6.0, 0, "bridge");
    g.add_street(300.0, 300.0, 100.0, 300.0, "street", 4.0, 0, "branch");
    let roads = bridge_roads(&site, &g, Vec2::new(300.0, 300.0));
    assert_eq!(roads, std::collections::HashSet::from([0]), "the approach only (the bridge is the crossing itself)");
    // Joined to the market only along a quay: the quay is walked, not returned.
    let mut h = crate::graph::Graph::new();
    h.add_street(300.0, 300.0, 400.0, 520.0, "quay", 4.0, 0, "quay");
    h.add_street(400.0, 520.0, 400.0, 730.0, "primary", 6.0, 0, "bridge");
    assert!(bridge_roads(&site, &h, Vec2::new(300.0, 300.0)).is_empty());
    assert!(bridge_roads(&site, &g, Vec2::new(1600.0, 100.0)).is_empty(), "no street within 200 m of the market");
}

/// Protects: Ruling IB's gates (PS-7, 483920 #19 and #30 at 2 048): with the market given, the wall is gated where the
/// bridge road passes it (here the approach, which crosses the ring; HZ alone gates only the crossing street, so
/// none), and a crossing whose end alone grazes the wall is gated at its midpoint, as the rampart sweep judges it.
#[test]
fn a_grained_town_gates_its_bridge_road_where_the_sweep_would_cut_it() {
    let site = river_site();
    let ring = vec![Vec2::new(100.0, 100.0), Vec2::new(1500.0, 100.0), Vec2::new(1500.0, 450.0), Vec2::new(100.0, 450.0)];
    let land = Some(vec![Vec2::new(100.0, 450.0), Vec2::new(1500.0, 450.0)]);
    let mut g = crate::graph::Graph::new();
    g.add_street(300.0, 300.0, 300.0, 520.0, "street", 4.0, 0, "approach");
    g.add_street(300.0, 520.0, 300.0, 730.0, "primary", 6.0, 0, "bridge");
    let mut wall = crate::growth::WallState { ring: Some(ring.clone()), land_arc: land.clone(), ..Default::default() };
    assert_eq!(gate_bridges(&site, &g, &mut wall, None), 0, "HZ: the crossing street stands clear of the wall");
    assert_eq!(gate_bridges(&site, &g, &mut wall, Some(Vec2::new(300.0, 300.0))), 1);
    assert!((wall.gates[0].pt.y - 450.0).abs() < 1e-6 && (wall.gates[0].pt.x - 300.0).abs() < 1e-6);
    // The crossing's near end 5 m outside the land arc, its midpoint 85 m off: HZ reads the midpoint only.
    let mut h = crate::graph::Graph::new();
    h.add_street(300.0, 540.0, 300.0, 720.0, "primary", 6.0, 0, "bridge");
    let arc = Some(vec![Vec2::new(250.0, 535.0), Vec2::new(350.0, 535.0)]);
    let mut wall = crate::growth::WallState { ring: Some(ring), land_arc: arc, ..Default::default() };
    assert_eq!(gate_bridges(&site, &h, &mut wall, None), 0);
    assert_eq!(gate_bridges(&site, &h, &mut wall, Some(Vec2::new(300.0, 540.0))), 1);
    assert!((wall.gates[0].pt.y - 630.0).abs() < 1e-6);
    // A gate 20 m from that midpoint already keeps a primary (the sweep's keep radius, 15 + 16 m), so none is added.
    wall.gates = vec![crate::growth::Gate { pt: Vec2::new(300.0, 610.0), water: false, prov: String::new() }];
    assert_eq!(gate_bridges(&site, &h, &mut wall, Some(Vec2::new(300.0, 540.0))), 0);
}


/// Protects: [`tobler_kmh`] is Tobler's function at three literals worked by hand: 6 km/h on a 5 % descent (the
/// exponent 0), 6 * e^-0.175 = 5.0367 on the flat, 6 * e^-1.05 = 2.0996 on a 25 % climb. A changed 6, 3.5 or 0.05
/// moves one of them.
#[test]
fn toblers_function_at_three_slopes() {
    assert_eq!(tobler_kmh(-0.05), 6.0);
    assert!((tobler_kmh(0.0) - 5.0367).abs() < 1e-4, "{}", tobler_kmh(0.0));
    assert!((tobler_kmh(0.25) - 2.0996).abs() < 1e-4, "{}", tobler_kmh(0.25));
}

/// Protects: [`walk_minutes`] over flat ground is distance over 5.0367 km/h (1 000 m: 11.913 min; 420 m: 5.003 min),
/// a steady 25 % climb takes 6 / 2.0996 = 2.858 times a 5 % descent's time (1 000 m at 6 km/h is 10 min), and a
/// height that is not a number is walked as flat, never as a wall.
#[test]
fn the_walk_is_toblers_speed_over_the_sampled_heights() {
    let (a, b) = (Vec2::new(0.0, 0.0), Vec2::new(1000.0, 0.0));
    let flat = walk_minutes(&|_| 3.0, a, b);
    assert!((flat - 11.913).abs() < 1e-3, "{flat}");
    assert!((walk_minutes(&|_| 3.0, a, Vec2::new(420.0, 0.0)) - 5.003).abs() < 1e-3);
    assert!((walk_minutes(&|p| -0.05 * p.x, a, b) - 10.0).abs() < 1e-9, "a 5 % descent at 6 km/h");
    assert!((walk_minutes(&|p| 0.25 * p.x, a, b) - 28.577).abs() < 1e-3, "a 25 % climb");
    assert_eq!(walk_minutes(&|_| f64::NAN, a, b), flat, "no heights: flat ground");
    assert_eq!(walk_minutes(&|_| 0.0, a, a), 0.0, "no distance, no time");
    // The 11 m sampling: 22 m whose second half climbs 5 m is walked as a flat step and a steep one (0.131 + 0.643
    // minutes, worked by hand), not as one 23 % ramp (0.581 minutes).
    let step = walk_minutes(&|p| if p.x > 11.0 { (p.x - 11.0) * 5.0 / 11.0 } else { 0.0 }, a, Vec2::new(22.0, 0.0));
    assert!((step - 0.7742).abs() < 2e-3, "{step}");
}

/// Protects: CS-3's hard ([`lay_hard`]) on the HZ fixture's site (water from y 550, land north of it), for a harbour
/// street from a market at (300, 300) to an end at (300, 540):
/// - the `landing` detail runs from the end to the drawn shore's nearest point (a shore along y 560: 20 m on), to
///   the raster's edge 5 m on with no drawn shore, and likewise when the drawn shore is 45 m off (past the 40 m reach);
/// - one shed under 1 500 people, two from 1 500, three from 3 000 and never more, each 5 x 8 m, the first centred
///   6 m back and 8.5 m to the side (291.5, 534), the second on the other side, the third 17 m out;
/// - a shed that would meet a building, or stand in the water, is left out and the hard stays.
#[test]
fn a_hard_reaches_the_drawn_shore_and_keeps_its_sheds_dry_and_clear() {
    let site = river_site();
    let (m, end) = (Vec2::new(300.0, 300.0), Vec2::new(300.0, 540.0));
    let shore = [(Vec2::new(0.0, 560.0), Vec2::new(1700.0, 560.0))];
    let seg = |d: &crate::hinterland::Detail| match d.geom {
        crate::hinterland::DetailGeom::Seg(a, b) => ((a.x, a.y), (b.x, b.y)),
        _ => panic!("the hard is a segment"),
    };
    let (d, at) = lay_hard(&site, m, end, 5.0, &shore, 400.0, &[]);
    assert_eq!((d[0].kind, seg(&d[0]), (at.x, at.y)), ("landing", ((300.0, 540.0), (300.0, 560.0)), (300.0, 560.0)));
    assert_eq!(d.iter().filter(|x| x.kind == "boathouse").count(), 1, "400 people: one shed");
    let crate::hinterland::DetailGeom::Poly(p) = &d[1].geom else { panic!("a shed is a polygon") };
    let (xs, ys): (Vec<f64>, Vec<f64>) = p.iter().map(|v| (v.x, v.y)).unzip();
    let span = |v: &[f64]| (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    assert_eq!((span(&xs), span(&ys)), ((289.0, 294.0), (530.0, 538.0)), "5 m across, 8 m deep, centred (291.5, 534)");
    // No drawn shore, and a drawn shore out of reach: the raster's edge, 5 m on.
    assert_eq!(lay_hard(&site, m, end, 5.0, &[], 400.0, &[]).1, Vec2::new(300.0, 545.0));
    let far = [(Vec2::new(0.0, 585.0), Vec2::new(1700.0, 585.0))];
    assert_eq!(lay_hard(&site, m, end, 5.0, &far, 400.0, &[]).1, Vec2::new(300.0, 545.0), "45 m is past the 40 m reach");
    let just = [(Vec2::new(0.0, 580.0), Vec2::new(1700.0, 580.0))];
    assert_eq!(lay_hard(&site, m, end, 5.0, &just, 400.0, &[]).1, Vec2::new(300.0, 580.0), "40 m is in reach");
    // Sheds by population.
    let sheds = |pop: f64, b: &[&[Vec2]], end: Vec2| lay_hard(&site, m, end, 5.0, &shore, pop, b).0.iter().filter(|x| x.kind == "boathouse").count();
    assert_eq!((sheds(1499.0, &[], end), sheds(1500.0, &[], end), sheds(2999.0, &[], end), sheds(3000.0, &[], end), sheds(20000.0, &[], end)), (1, 2, 2, 3, 3));
    let (d3, _) = lay_hard(&site, m, end, 5.0, &shore, 3000.0, &[]);
    let cx = |d: &crate::hinterland::Detail| match &d.geom {
        crate::hinterland::DetailGeom::Poly(p) => p.iter().map(|v| v.x).sum::<f64>() / 4.0,
        _ => f64::NAN,
    };
    assert_eq!((cx(&d3[1]), cx(&d3[2]), cx(&d3[3])), (291.5, 308.5, 283.0), "alternating sides, the third twice as far out");
    // A house on the first shed's ground: that shed is left out, the other stays.
    let house = [Vec2::new(288.0, 528.0), Vec2::new(296.0, 528.0), Vec2::new(296.0, 540.0), Vec2::new(288.0, 540.0)];
    assert_eq!(sheds(1500.0, &[&house], end), 1);
    // And a hut wholly inside the first shed's ground (no shed corner or centre in it): the shed is still left out.
    let hut = [Vec2::new(290.0, 531.0), Vec2::new(291.0, 531.0), Vec2::new(291.0, 532.0), Vec2::new(290.0, 532.0)];
    assert_eq!(sheds(1500.0, &[&hut], end), 1);
    // A street end past the water's edge: every shed would stand in the water; none is laid, the hard still is.
    let wet_end = Vec2::new(300.0, 556.0);
    assert!(site.is_water(Vec2::new(291.5, 553.0)), "control: the fixture's water starts at y 550");
    assert_eq!(sheds(3000.0, &[], wet_end), 0);
    assert_eq!(lay_hard(&site, m, wet_end, 5.0, &shore, 3000.0, &[]).0.len(), 1);
}

/// Protects: CS-5's [`moved_record`]: a coastal market a later rule moved is recorded where it stands. On the coast
/// fixture (sea edge at y 44) a market moved to (220, 407) reads 363 m from the sea whatever the coastal rule
/// recorded: a surge record set back 121 m becomes "set back 363 m (storm surge, its roads' bank)", and a town with
/// no record gets one naming the roads' bank alone. Off the raster, or with no sea in it, the record is unchanged.
#[test]
fn a_market_moved_after_the_coastal_rule_is_recorded_where_it_stands() {
    let sc = coast(20, 40);
    let mc = Vec2::new(220.0, 407.0);
    let surge = Setback { water: SetbackWater::Coast, reasons: SURGE, to: Some((Vec2::new(231.0, 165.0), 121.0)) };
    let moved = moved_record(&sc, Some(surge), mc).expect("a record");
    assert_eq!((moved.reasons, moved.to), (SURGE | ROADS_BANK, Some((mc, 363.0))), "row 18's centre is 407 - 44 m from the sea");
    assert_eq!(moved.describe(), "set back 363 m (storm surge, its roads' bank)");
    let plain = moved_record(&sc, None, mc).expect("a town with no reason is now set back for one");
    assert_eq!((plain.reasons, plain.describe().as_str()), (ROADS_BANK, "set back 363 m (its roads' bank)"));
    assert_eq!(moved_record(&sc, Some(surge), Vec2::new(-5.0, 10.0)), Some(surge), "off the raster: unchanged");
    let mut dry_box = sc.clone();
    dry_box.sea_m.iter_mut().for_each(|d| *d = f32::INFINITY);
    assert_eq!(moved_record(&dry_box, None, mc), None, "no sea in the raster: no distance is invented");
}

/// Protects: the housing guard's share ([`housing_keep`]): a fine grid keeps a set-back layout that houses 0.9 of the
/// layout without the rule, a coarse grid only one that houses all of it (1.0), whatever the walk's switch says.
#[test]
fn a_coarse_grid_keeps_a_set_back_layout_only_at_full_housing() {
    let fine = coast(4, 4);
    assert_eq!(housing_keep(&fine), 0.9);
    assert_eq!(housing_keep(&SetbackCtx { fine: false, coarse_walk: true, ..fine.clone() }), 1.0);
    assert_eq!(housing_keep(&SetbackCtx { fine: false, coarse_walk: false, ..fine }), 1.0);
}

/// Protects: Ruling IZ item 2's reach test and its constant: [`HARBOUR_WALK_M`] is the owner's 600 m (a literal
/// here, not the constant read back, and not [`COAST_CAP_M`] by construction), the reach itself is in reach, and a
/// point past it is not. A flipped or strict comparison, or a swapped argument, turns a line red.
#[test]
fn a_harbour_is_in_reach_up_to_six_hundred_metres_from_the_market() {
    assert_eq!(HARBOUR_WALK_M, 600.0);
    let m = Vec2::new(850.0, 625.0);
    assert!(harbour_in_reach(m, Vec2::new(850.0, 25.0), 600.0), "600 m: the reach itself is in");
    assert!(harbour_in_reach(m, Vec2::new(1210.0, 1105.0), 600.0), "a 3-4-5 triangle of 600 m");
    assert!(!harbour_in_reach(m, Vec2::new(850.0, 24.5), 600.0), "600.5 m: out");
    assert!(harbour_in_reach(m, Vec2::new(850.0, 24.5), 601.0) && !harbour_in_reach(m, m + Vec2::new(0.0, 10.0), 9.0), "the reach is the third argument");
}
