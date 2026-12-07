//! Ruling IM (owner, 2026-11-29; built at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults by
//! Ruling IN item 2): a river stage's current is a speed from discharge and slope,
//! added to or taken from the hull's speed through the water (upstream always costs,
//! a tracking floor), and a river leg is measured along the drawn river. All behind
//! the journey's own `JpPlan::river_current_im`.
//!
//! The fixture is `ruling_eu_river_legs.rs`'s: a 40 x 16 all-land world of 12 km
//! cells with one straight east-flowing channel along row 8 (x = 2..=37), order 4,
//! discharge 30 against a threshold of 10, a bed falling 0.002 of the field a cell
//! (13.79 m per 12 km cell at peak 4 000 m and sea 0.42: 1.149 m/km). Its current,
//! computed independently (a Python one-liner, 2026-11-30): `Q = 30 x 144 km2 x 0.01
//! = 43.2 m3/s`, `d = 0.27 Q^0.4 = 1.2177 m`, `v = d^(2/3) S^(1/2) / 0.035 = 1.1046
//! m/s = 3.9766 km/h`. Each `Protects:` line names the behaviour guarded.

use std::collections::HashMap;

use cartalith_civ::river_stretch::{JpDrawnRivers, JpRiverLeg, jp_apply_river_legs_with, jp_builtin_hulls};
use cartalith_civ::{JpLegCalc, JpPlan, JpRiverNet, JpRoadCell, JpStage, JpWorld, jp_calc_water_ex, jp_plan};

// Grid width of the fixture world (the module doc).
const W: usize = 40;
// Grid height.
const H: usize = 16;
// The row of the river channel.
const ROW: usize = 8;
// The fixture's current along the channel, km/h (the module doc's independent figure).
const V_KMH: f64 = 3.9766;

/// The fixture's owned rasters (the module doc).
struct Rv {
    field: Vec<f32>,
    biome: Vec<u8>,
    terrain: Vec<u8>,
    temp: Vec<f32>,
    rain: Vec<f32>,
    flow: Vec<f32>,
    wb: Vec<u8>,
    order: Vec<i16>,
    recv: Vec<i32>,
}

/// The river fixture (`ruling_eu_river_legs.rs`'s, order 4).
fn river() -> Rv {
    let n = W * H;
    let mut r = Rv {
        field: (0..n).map(|i| 0.60 - 0.002 * (i % W) as f32).collect(),
        biome: vec![5; n],
        terrain: vec![0; n],
        temp: vec![15.0; n],
        rain: vec![0.5; n],
        flow: vec![0.0; n],
        wb: vec![0; n],
        order: vec![0; n],
        recv: vec![-1; n],
    };
    for x in 2..=37 {
        let i = ROW * W + x;
        r.order[i] = 4;
        r.flow[i] = 30.0;
        if x < 37 {
            r.recv[i] = (i + 1) as i32;
        }
    }
    r
}

impl Rv {
    /// The planner's view of the fixture, with an optional drawn network.
    fn world<'a>(&'a self, road: &'a HashMap<(i64, i64), JpRoadCell>, drawn: Option<&'a JpDrawnRivers>) -> JpWorld<'a> {
        JpWorld {
            gw: W,
            gh: H,
            world: false,
            map_width_km: W as f64 * 12.0,
            sea_level: 0.42,
            peak_m: 4000.0,
            field: &self.field,
            cart_biome: &self.biome,
            cart_terrain: &self.terrain,
            temp: &self.temp,
            rain: &self.rain,
            flow_field: Some(&self.flow),
            flow_thresh: 10.0,
            water_bodies: Some(&self.wb),
            territory: None,
            places: &[],
            road_cells: road,
            ocean_field: None,
            wind_field: None,
            river_net: Some(JpRiverNet { order: &self.order, recv: &self.recv }),
            measure_slope: false,
            dominant_stage_biome: false,
            drawn_rivers: drawn,
            carve_mask: None,
            drawn_net: None,
        }
    }
}

/// River Transport along the channel itself, `x0` to `x1` (east is downstream).
fn on_river(x0: i64, x1: i64) -> Vec<(f64, f64)> {
    let s = if x1 > x0 { 1 } else { -1 };
    let mut v = Vec::new();
    let mut x = x0;
    loop {
        v.push((x as f64, ROW as f64));
        if x == x1 {
            break;
        }
        x += s;
    }
    v
}

/// A River Transport plan on `vessel`, with Ruling IM `im`.
fn boat(vessel: &str, im: bool) -> JpPlan {
    JpPlan { transport: "River Transport".into(), vessel: vessel.into(), river_current_im: im, ..JpPlan::default() }
}

/// The one water calc of a single-stage plan.
fn water(j: &cartalith_civ::JpJourneyPlan) -> &cartalith_civ::JpWaterCalc {
    match &j.results[0].calc {
        Ok(JpLegCalc::Water(w)) => w,
        other => panic!("not a water stage: {other:?}"),
    }
}

/// Protects: the current as a speed. With the switch on, a stage down the fixture
/// channel carries `+3.9766 km/h` and one up it `-3.9766` (the module doc's
/// independent figure, cos = +-1), no step on the floor slope; with it off no stage
/// carries a current (the reference's banded factor, by control flow). MUTATION:
/// drop the `x 3.6` in `channel_current`, or read `flow` without the cell area, and
/// the first row goes red.
#[test]
fn a_channel_stage_carries_its_current_in_km_per_hour() {
    let r = river();
    let road = HashMap::new();
    let w = r.world(&road, None);
    let down = jp_plan(&w, &on_river(4, 35), &boat("Longship", true), &HashMap::new(), &|_, _| 1.0).expect("plans");
    let up = jp_plan(&w, &on_river(35, 4), &boat("Longship", true), &HashMap::new(), &|_, _| 1.0).expect("plans");
    let off = jp_plan(&w, &on_river(4, 35), &boat("Longship", false), &HashMap::new(), &|_, _| 1.0).expect("plans");
    assert_eq!(down.stages.len(), 1, "{:?}", down.stages);
    let cd = down.stages[0].current.expect("a measured current");
    let cu = up.stages[0].current.expect("a measured current");
    assert!((cd.kmh - V_KMH).abs() < 1e-3, "downstream {cd:?}");
    assert!((cu.kmh + V_KMH).abs() < 1e-3, "upstream {cu:?}");
    assert_eq!((cd.floor_share, cu.floor_share), (0.0, 0.0));
    assert!(off.stages.iter().all(|s| s.current.is_none()), "switch off: no current");
    // Off, the reference's factor: discharge 30 over 10 is a Mild Downstream (1.30).
    assert_eq!(off.stages[0].route_cond, "Mild Downstream");
}

/// Protects: B1, upstream on a flowing river always costs, for every built-in hull,
/// and downstream always helps: up < still < down in km a day on the same stage, or
/// the hull cannot make the stage upstream at all (a River Barge, 1.8 km/h through
/// the water against 3.98: blocked, never hauled faster than it sails still water).
/// The reference's factor could not do this per hull (0.55 of every hull's speed).
/// MUTATION: make `v_g = v_w - vc` (the sign) and the up/down order flips; drop the
/// "hauled day under the still day" guard and the Barge row goes red.
#[test]
fn upstream_always_costs_every_hull() {
    let r = river();
    let road = HashMap::new();
    let w = r.world(&road, None);
    let plan = |x0, x1| jp_plan(&w, &on_river(x0, x1), &boat("Keelboat", true), &HashMap::new(), &|_, _| 1.0).expect("plans");
    let (down, up) = (plan(4, 35), plan(35, 4));
    let mut costed = 0;
    for hull in jp_builtin_hulls() {
        // The stage costed for this hull itself (a plan would auto-substitute a
        // hull that cannot make it, which is not what is measured here).
        let p = boat(&hull, true);
        let Ok(dw) = jp_calc_water_ex(&down.stages[0].to_stage(1.0), &p, None) else {
            continue; // a hull this river does not take (a sea rig) is not on the river at all
        };
        let still = JpStage { current_kmh: Some(0.0), ..down.stages[0].to_stage(1.0) };
        let sw = jp_calc_water_ex(&still, &p, None).expect("still water");
        match jp_calc_water_ex(&up.stages[0].to_stage(1.0), &p, None) {
            Ok(uw) => assert!(uw.daily_km < sw.daily_km && sw.daily_km < dw.daily_km, "{hull}: up {} still {} down {}", uw.daily_km, sw.daily_km, dw.daily_km),
            Err(b) => {
                assert_eq!(hull, "River Barge", "only the slowest hull cannot stem this current: {b:?}");
                assert!(b.reason.contains("stronger than it can make headway"), "{b:?}");
            }
        }
        costed += 1;
    }
    assert!(costed >= 4, "the river hulls were costed: {costed}");
}

/// Protects: the ground speed's arithmetic and the tracking floor at literals. A
/// Keelboat (4 km/h) on a Moderate River (terrain 0.90, every other term 1) is
/// 3.6 km/h through the water: with a +2 km/h current it makes 5.6 km/h, against a
/// -1 km/h current 2.6 km/h, and against -3 km/h (0.6 km/h, under the 1.5 km/h
/// tracking speed) it is hauled from the bank: 1.5 x 12 = 18 km a day, `tracking`
/// set and named in the trace. MUTATION: drop `TRACKING_HOURS` (use the sailing
/// window) or the `vc < 0` guard and a row goes red.
#[test]
fn ground_speed_adds_the_current_and_tracking_floors_it() {
    let base = JpStage {
        km: 100.0,
        cat: "river".into(),
        terrain: "Moderate River".into(),
        route_cond: "Neutral".into(),
        infra: "Stable Settlements".into(),
        biome: "Temperate Forest".into(),
        ..JpStage::default()
    };
    let plan = JpPlan { vessel: "Keelboat".into(), pace: "Standard Pace".into(), weather_override: Some("Clear".into()), ..JpPlan::default() };
    let calc = |vc: f64| jp_calc_water_ex(&JpStage { current_kmh: Some(vc), ..base.clone() }, &plan, None).expect("sails");
    let still = calc(0.0);
    let hours = still.sailing_window_h;
    let route = |w: &cartalith_civ::JpWaterCalc| w.trace.iter().find(|t| t.key == "route").expect("a route term").factor;
    // The factor is the ground speed over the speed through the water.
    assert!((route(&calc(2.0)) - 5.6 / 3.6).abs() < 1e-9, "{}", route(&calc(2.0)));
    assert!((route(&calc(-1.0)) - 2.6 / 3.6).abs() < 1e-9);
    let t = calc(-3.0);
    assert!(t.tracking, "the current beats the hull");
    assert!((route(&t) - 18.0 / (3.6 * hours)).abs() < 1e-9, "{}", route(&t));
    assert!(t.trace.iter().any(|x| x.key == "route" && x.detail.contains("tracked from the bank")), "{:?}", t.trace);
    assert!(!calc(-1.0).tracking && !still.tracking);
    // Downstream a slow hull is never "tracked".
    assert!(!calc(0.5).tracking);
}

/// Protects: a condition set by hand is costed by hand (the banded factor), never
/// overridden by a measured current; and the label is banded per hull (scope Q6):
/// the same 3.98 km/h current is "Strong" against a 4 km/h Keelboat (ratio 0.99)
/// and only "Mild" against an 11 km/h Longship (0.36, inside 0.25-0.60). MUTATION:
/// drop `s.current = None` in `jp_plan_full`'s override pass and the per-stage row
/// goes red.
#[test]
fn a_hand_set_condition_wins_and_labels_follow_the_hull() {
    let r = river();
    let road = HashMap::new();
    let w = r.world(&road, None);
    let manual = JpPlan { route_cond: Some("Strong Upstream".into()), ..boat("Longship", true) };
    let j = jp_plan(&w, &on_river(4, 35), &manual, &HashMap::new(), &|_, _| 1.0).expect("plans");
    assert!(j.stages[0].current.is_none(), "a hand-set condition carries no measured current");
    assert_eq!(j.stages[0].route_cond, "Strong Upstream");
    // The same through a per-stage override (`jp_plan_full`'s override pass): the
    // stage is costed on the table's factor (Strong Upstream 0.55), not the current.
    let mut per_stage = boat("Longship", true);
    per_stage.stage_overrides.insert(0, cartalith_civ::JpStageOverride { route_cond: Some("Strong Upstream".into()), ..Default::default() });
    let j2 = jp_plan(&w, &on_river(4, 35), &per_stage, &HashMap::new(), &|_, _| 1.0).expect("plans");
    assert!(j2.stages[0].current.is_none(), "a per-stage hand-set condition carries no measured current");
    let route = water(&j2).trace.iter().find(|t| t.key == "route").expect("a route term").factor;
    assert_eq!(route, 0.55);
    let keel = jp_plan(&w, &on_river(4, 35), &boat("Keelboat", true), &HashMap::new(), &|_, _| 1.0).expect("plans");
    let long = jp_plan(&w, &on_river(4, 35), &boat("Longship", true), &HashMap::new(), &|_, _| 1.0).expect("plans");
    assert_eq!(keel.stages[0].route_cond, "Strong Downstream");
    assert_eq!(long.stages[0].route_cond, "Mild Downstream");
    assert!(water(&keel).trace.iter().any(|t| t.detail.contains("current +4.0 km/h")), "{:?}", water(&keel).trace);
}

/// A drawn river for the fixture: the channel's line moved 0.3 cells south, with a
/// vertex every half cell and a gentle wave (amplitude 0.2 cells), from x = 2 to 37.
fn drawn() -> JpDrawnRivers {
    let line: Vec<(f64, f64)> =
        (0..=70).map(|k| 2.0 + k as f64 * 0.5).map(|x| (x, ROW as f64 + 0.3 + 0.2 * (x * 1.3).sin())).collect();
    JpDrawnRivers::new(vec![line], W, H)
}

/// Polyline length in cells.
fn poly_len(p: &[(f64, f64)]) -> f64 {
    p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Protects: B6, a leg on the drawn line. With the switch on every point of an
/// accepted leg is a vertex of the drawn line, in travel order, and the leg's
/// river stages measure exactly its drawn arc (the polyline's length x 12 km,
/// computed here independently); with it off the leg is its traced cells' centres
/// (`on_drawn` false). With no drawn network (a loaded save) the leg keeps its
/// cells and says so. MUTATION: skip the in-between vertices in `leg_line` and the
/// arc row goes red.
#[test]
fn a_leg_is_measured_along_the_drawn_river() {
    let r = river();
    let road = HashMap::new();
    let d = drawn();
    let w = r.world(&road, Some(&d));
    let route: Vec<(f64, f64)> = (4..=35).map(|x| (x as f64, 5.0)).collect();
    let leg = JpRiverLeg { cells: (8..=30).map(|x| ROW * W + x).collect(), entry: route[4], exit: route[26], vessel: Some("Keelboat".into()) };
    let on = jp_apply_river_legs_with(&w, &route, std::slice::from_ref(&leg), true);
    assert_eq!(on.on_drawn, vec![true]);
    let pts = &on.leg_pts[0];
    assert!(pts.iter().all(|p| d.lines[0].iter().any(|q| q == p)), "every leg point is a drawn vertex");
    assert!(pts.windows(2).all(|w| w[1].0 > w[0].0), "in travel order, east");
    assert_eq!(on.leg_chan[0].len(), pts.len());
    let off = jp_apply_river_legs_with(&w, &route, std::slice::from_ref(&leg), false);
    assert_eq!(off.on_drawn, vec![false]);
    assert_eq!(off.leg_pts[0], leg.cells.iter().map(|&c| ((c % W) as f64, (c / W) as f64)).collect::<Vec<_>>());
    let none = r.world(&road, None);
    assert_eq!(jp_apply_river_legs_with(&none, &route, std::slice::from_ref(&leg), true).on_drawn, vec![false]);
    // The planned leg's km are the drawn arc.
    let walk = JpPlan { transport: "Walking".into(), river_legs: vec![leg.clone()], river_current_im: true, ..JpPlan::default() };
    let j = jp_plan(&w, &route, &walk, &HashMap::new(), &|_, _| 1.0).expect("plans");
    let leg_km: f64 = j.stages.iter().filter(|s| s.river_leg == Some(0)).map(|s| s.km).sum();
    assert!((leg_km - poly_len(pts) * 12.0).abs() < 1e-9, "leg {leg_km} arc {}", poly_len(pts) * 12.0);
    assert!(leg_km > 22.0 * 12.0, "the wave makes the drawn arc longer than the 22 grid steps: {leg_km}");
    assert!(j.stages.iter().filter(|s| s.river_leg == Some(0)).all(|s| s.current.is_some_and(|c| c.kmh > 0.0)), "downstream current on the leg");
}

/// Protects: `leg_line`'s noise rule. A drawn vertex that maps behind the last one
/// taken (the mapping zig-zagging back up the line) adds no point, so the leg never
/// walks the curve back and forth; and a cell with no drawn vertex within a cell
/// adds no point.
#[test]
fn a_leg_line_never_walks_back_along_the_curve() {
    let line: Vec<(f64, f64)> = (0..=10).map(|x| (x as f64 + 10.0, 8.0)).collect();
    let d = JpDrawnRivers::new(vec![line], W, H);
    // Cells 10, 11, 13, 12 (noise), 14 and one far off the line (row 1).
    let cells = [8 * W + 10, 8 * W + 11, 8 * W + 13, 8 * W + 12, W + 30, 8 * W + 14];
    let (pts, chan) = d.leg_line(&cells, W, H, false).expect("a line");
    let xs: Vec<f64> = pts.iter().map(|p| p.0).collect();
    assert_eq!(xs, vec![10.0, 11.0, 12.0, 13.0, 14.0]);
    assert_eq!(chan, vec![8 * W + 10, 8 * W + 11, 8 * W + 11, 8 * W + 13, 8 * W + 14]);
}

/// Protects: Ruling IO item 4, one river network. The fixture gains a second channel
/// on row 11, three rows from the rebuilt network's (out of `channel_at`'s one-cell
/// reach), given only as the map's network (`JpWorld::drawn_net`). A River Transport
/// journey along row 11 with Ruling IM's switch rides it: one stage carrying the
/// module doc's `+3.9766 km/h` (same discharge and fall as row 8). With the switch
/// off, or with no map network, row 11 is no channel (no current), and the switch-off
/// plan is the same plan whether a map network is supplied or not. MUTATION: make
/// `JpWorld::for_journey` ignore `im` (always swap) and the last assertion goes red;
/// make it never swap and the first goes red.
#[test]
fn a_journey_with_the_switch_rides_the_map_network() {
    let mut r = river();
    /// The second channel's row: three rows from the fixture network's own row ([`ROW`]), so it is out of `channel_at`'s one-cell reach and only the map's network can supply it.
    const ROW2: usize = 11;
    let (mut order2, mut recv2) = (vec![0i16; W * H], vec![-1i32; W * H]);
    for x in 2..=37 {
        let i = ROW2 * W + x;
        order2[i] = 4;
        r.flow[i] = 30.0;
        if x < 37 {
            recv2[i] = (i + 1) as i32;
        }
    }
    let road = HashMap::new();
    let pts: Vec<(f64, f64)> = (4..=35).map(|x| (x as f64, ROW2 as f64)).collect();
    let plan = |w: &JpWorld, im: bool| jp_plan(w, &pts, &boat("Longship", im), &HashMap::new(), &|_, _| 1.0).expect("plans");
    let with_map = JpWorld { drawn_net: Some(JpRiverNet { order: &order2, recv: &recv2 }), ..r.world(&road, None) };
    let without = r.world(&road, None);
    let on = plan(&with_map, true);
    assert_eq!(on.stages.len(), 1, "{:?}", on.stages);
    let c = on.stages[0].current.expect("the map's channel carries a current");
    assert!((c.kmh - V_KMH).abs() < 1e-3, "{c:?}");
    assert!(plan(&without, true).stages.iter().all(|s| s.current.is_none()), "no map network: the rebuilt one, no channel on row 11");
    let off = plan(&with_map, false);
    assert!(off.stages.iter().all(|s| s.current.is_none()), "switch off: no current");
    assert_eq!(format!("{off:?}"), format!("{:?}", plan(&without, false)), "switch off: the map network is never read");
}
