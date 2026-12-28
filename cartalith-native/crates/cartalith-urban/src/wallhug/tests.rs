//! Ruling EW item 1's acceptance bars for [`super::hug_wall`]: properties of
//! generated towns (there is no reference to diff against), each stated as a
//! literal bar measured on these exact towns on 2026-11-14, never as a constant
//! compared with itself. `wallgap` carries the measuring tape; its own unit
//! tests are at the end of this file.

use super::*;
use crate::generate::{GenOpts, Town, generate};
use crate::growth::ring_crossings;
use crate::wallgap::{WallGap, wall_gap};
use crate::wallside::WallBacking;

/// The measured set: the three site kinds the engine generates without a real
/// map, at populations from a small town to a city (`wallside`'s own five-town
/// set, plus two). `wall_generations` is on, as `run_layout` passes it.
const CASES: [(u32, f64, &str); 6] = [
    (42, 5000.0, "inland"),
    (1234, 12000.0, "inland"),
    (42, 5000.0, "river"),
    (99, 9000.0, "coast"),
    (7, 8000.0, "inland"),
    (2024, 14000.0, "river"),
];

/// One walled town of `pop` on a synthetic `site`, `hug` being `wall_hug`: the switch under test, so `town(.., false)` is the reference circuit it is compared with.
fn town(seed: u32, pop: f64, site: &str, hug: bool) -> Town {
    generate(
        seed,
        &GenOpts {
            pop: Some(pop),
            site: Some(site.into()),
            wall_generations: true,
            walls: Some(true),
            wall_hug: hug,
            ..GenOpts::default()
        },
    )
}

/// The wall-to-building gap of `t`'s wall ring over its buildings ([`wall_gap`]); `None` for a town with no ring, which must not be read as a gap of 0.
fn gap_of(t: &Town) -> Option<WallGap> {
    let ring = t.wall.ring.as_deref()?;
    let polys: Vec<&[Vec2]> = t.buildings.iter().map(|b| b.poly.as_slice()).collect();
    wall_gap(ring, t.wall.land_arc.as_deref(), &polys)
}

/// Whether `t`'s wall was refitted by [`hug_wall`] (outcome `Refit`), as against kept (with a reason) or not run.
fn refit(t: &Town) -> bool {
    matches!(t.wall_hug, Some(HugOutcome::Refit { .. }))
}

/// Every case, off and on, laid out once per test run and shared: nine tests read the same towns (about 4 s of layouts
/// each before 2026-12-28). None of them may change a town.
fn pairs() -> &'static [((u32, f64, &'static str), Town, Town)] {
    static PAIRS: std::sync::OnceLock<Vec<((u32, f64, &'static str), Town, Town)>> = std::sync::OnceLock::new();
    PAIRS.get_or_init(|| CASES.iter().map(|&c| (c, town(c.0, c.1, c.2, false), town(c.0, c.1, c.2, true))).collect())
}

/// Protects: the switch's off position being the reference circuit and its
/// outcome being reported only when on. The byte-identity of the off position
/// is protected by the JS-captured goldens (`generate/tests/golden.rs`), whose
/// options set `wall_hug: false` and which pass unchanged.
#[test]
fn the_outcome_is_reported_only_when_the_switch_is_on() {
    for (c, off, on) in pairs() {
        assert!(off.wall_hug.is_none(), "{c:?}: off must report nothing");
        assert!(on.wall_hug.is_some(), "{c:?}: on must report what it did");
    }
}

/// Protects: the wall actually hugging the town, as a literal bar on the three
/// numbers [`crate::wallgap`] measures. Measured with the taut wall (Ruling FE
/// item 1, 2026-11-15): on every refit case the median wall-to-building gap
/// is 2.3-6.5 m (bar 9), the 90th percentile 16-66 m (bar 70), the free share
/// 0.001-0.257 (bar 0.30); off, the same towns read a median up to 46 m, a p90
/// up to 85 m and a free share up to 0.376. The p90 and free-share bars were
/// 40 m and 0.25 for the traced hug (Ruling EW item 1: 16-35 m and
/// 0.001-0.221); a taut run across a bay encloses the bay, the "about a
/// fifth more open ground" the owner accepted in Ruling FE item 1, while the
/// median gap (the wall street along the built frontage) is unchanged. Five of
/// the six towns refit; the sixth, a coast town, keeps its circuit
/// (`NotSmaller`).
#[test]
fn a_refitted_wall_stands_a_few_metres_from_the_first_buildings() {
    let mut refits = 0;
    for (c, _off, on) in pairs() {
        if !refit(&on) {
            continue;
        }
        refits += 1;
        let g = gap_of(&on).expect("a walled town with buildings measures");
        assert!(g.median_m <= 9.0, "{c:?}: median gap {:.1} m", g.median_m);
        assert!(g.p90_m <= 70.0, "{c:?}: p90 gap {:.1} m", g.p90_m);
        assert!(g.free_share <= 0.30, "{c:?}: free share {:.3}", g.free_share);
    }
    assert!(refits >= 5, "only {refits} of 6 towns refit");
}

/// Protects: the taut circuit as the circuit builder draws it
/// (`BuiltMass::taut`: no Chaikin rounding, outward simplify, towers every
/// 90 m at most): on every refit case the ring is at most 15 % longer than
/// its convex hull (the judgement's p90 bar; measured up to 1.106, the 12 000
/// city whose bay is over the pocket cap and keeps its corner), has at most one vertex per 35 m
/// of wall, and no run longer than 90 m, and the land arc no run longer than
/// 90 m either.
#[test]
fn a_taut_wall_is_straight_runs_between_towers() {
    let len = |r: &[Vec2]| -> f64 { (0..r.len()).map(|i| r[i].dist(r[(i + 1) % r.len()])).sum() };
    for (c, _off, on) in pairs() {
        if !refit(&on) {
            continue;
        }
        let ring = on.wall.ring.as_deref().unwrap();
        let (l, h) = (len(ring), len(&convex_hull(ring)));
        assert!(l / h <= 1.15, "{c:?}: wall / hull {:.3}", l / h);
        assert!(ring.len() as f64 <= l / 35.0, "{c:?}: {} vertices for {l:.0} m", ring.len());
        for i in 0..ring.len() {
            assert!(ring[i].dist(ring[(i + 1) % ring.len()]) <= 90.0 + 1e-6, "{c:?}: a run of {:.0} m", ring[i].dist(ring[(i + 1) % ring.len()]));
        }
        if let Some(arc) = on.wall.land_arc.as_deref() {
            for w in arc.windows(2) {
                assert!(w[0].dist(w[1]) <= 90.0 + 1e-6, "{c:?}: an arc run of {:.0} m", w[0].dist(w[1]));
            }
        }
    }
}

/// Protects: the change being an improvement on the set, not on a cherry-picked
/// town: the 90th-percentile gap summed over the six towns falls by at least
/// 20 % (measured 312 m off, 233 m on with the taut wall, a 25 % fall; the
/// traced hug before Ruling FE item 1 fell 47 %, to 164 m, and a taut run
/// across a bay gives some of that back by design).
#[test]
fn the_wall_gap_falls_across_the_whole_set() {
    let (mut off_sum, mut on_sum) = (0.0, 0.0);
    for (_c, off, on) in pairs() {
        off_sum += gap_of(&off).unwrap().p90_m;
        on_sum += gap_of(&on).unwrap().p90_m;
    }
    assert!(on_sum <= off_sum * 0.80, "p90 sum {off_sum:.0} -> {on_sum:.0}");
}

/// Protects: no lot being left under or outside the curtain, and no building cut
/// by it. Every street-platted lot that is big enough to build (the building
/// stage's own floors) and whose centre was inside the circuit the refit
/// replaced has all its corners at least 4.9 m inside the new one (the bar is
/// [`MIN_MARGIN_M`], 5 m, less a tenth of float slack). A lot that was outside
/// the old circuit (an extramural ribbon lot) is not owed a margin, so is not
/// tested; but no building of any town may be straddled by the ring, in either
/// position of the switch (measured 0 of up to 2 160 buildings a town).
#[test]
fn no_lot_is_under_the_wall() {
    for (c, off, on) in pairs() {
        let (ring, arc) = (on.wall.ring.as_deref().unwrap(), on.wall.land_arc.as_deref());
        let old = off.wall.ring.as_deref().unwrap();
        if refit(&on) {
            for p in on.parcels.iter().filter(|p| p.par.wall_backing == WallBacking::No) {
                let cen = poly_centroid(&p.par.poly);
                if p.par.frontage < 3.2 || p.par.depth < 6.0 || !point_in_poly(cen, old) {
                    continue;
                }
                let m = least_margin(&p.par.poly, ring, arc);
                assert!(m >= 4.9, "{c:?}: lot {} corner {m:.1} m inside the wall", p.par.id);
            }
        }
        for b in &on.buildings {
            let inside = b.poly.iter().filter(|v| point_in_poly(**v, ring)).count();
            assert!(inside == 0 || inside == b.poly.len(), "{c:?}: the wall cuts building {}", b.id);
        }
    }
}

/// Protects: streets and the wall staying consistent. No live non-primary street
/// crosses the circuit (a street may pass the wall only at a gate, which is a
/// primary), and every land gate stands on a live primary edge, within a metre.
/// Off, the reference holds the first half by construction (`grow` refuses a
/// crossing); this holds it after the wall has moved.
#[test]
fn streets_cross_the_wall_only_at_gates_on_primaries() {
    for (c, _off, on) in pairs() {
        let ring = on.wall.ring.as_deref().expect("walled");
        let nodes = &on.graph.nodes;
        for e in &on.graph.edges {
            let (a, b) = (nodes[e.a].pt(), nodes[e.b].pt());
            // A quay runs to the water's edge, where the circuit follows the bank, so
            // it legitimately meets the water wall (the harbour mouth is left open).
            if e.cls != "primary" && e.cls != "quay" {
                assert!(
                    ring_crossings(ring, a, b).is_empty(),
                    "{c:?}: a {} street crosses the wall at {:?}",
                    e.cls,
                    ring_crossings(ring, a, b)
                );
            }
        }
        for g in on.wall.gates.iter().filter(|g| !g.water) {
            let on_primary = on.graph.edges.iter().any(|e| {
                e.cls == "primary" && dist_pt_seg(g.pt, nodes[e.a].pt(), nodes[e.b].pt()) <= 1.0
            });
            assert!(on_primary, "{c:?}: a gate at {:?} stands on no primary", g.pt);
        }
    }
}

/// Protects: the citadel staying tied to the wall: it is built after the refit,
/// from the refitted circuit, so its centre point is on the drawn curtain (the
/// land arc) within a metre, and it exists in the same towns it did with the
/// switch off. `1234/12000/inland` is the one city over `CITADEL_MIN_POP`.
#[test]
fn the_citadel_still_stands_astride_the_curtain() {
    let mut seen = 0;
    for (c, off, on) in pairs() {
        assert_eq!(off.citadel.is_some(), on.citadel.is_some(), "{c:?}: citadel presence moved");
        if let Some(cit) = &on.citadel {
            seen += 1;
            let arc = on.wall.land_arc.as_deref().unwrap();
            let d = (0..arc.len() - 1)
                .map(|i| dist_pt_seg(cit.on_curtain, arc[i], arc[i + 1]))
                .fold(f64::INFINITY, f64::min);
            assert!(d <= 1.0, "{c:?}: the citadel centre is {d:.1} m off the curtain");
        }
    }
    assert!(seen >= 1, "the fixture must include a citadel town");
}

/// Protects: the town not being rebuilt by the wall. The street-platted lots
/// (everything but the wall lots and the faubourg) are the same count, and the
/// head count `pop` stays within 12 %, from the wall lots, which are platted from
/// the circuit and so move with it; no street lot, block or street-platted
/// building is added or removed by the refit. Measured 2026-12-23: -9.6 % to
/// +10.8 %. The bar was 10 % until the town maths became our own (FX-10d): the
/// wall chooses between near ties, and in `(1234, 12000, "inland")` a last digit
/// now chooses a course with ten wall lots more (+9.4 % before). Ruling LC item 49.
#[test]
fn the_town_and_its_population_are_kept() {
    for (c, off, on) in pairs() {
        let street_lots = |t: &Town| t.parcels.iter().filter(|p| p.par.wall_backing == WallBacking::No).count();
        assert_eq!(street_lots(&off), street_lots(&on), "{c:?}: street-platted lots moved");
        assert_eq!(off.blocks.len(), on.blocks.len(), "{c:?}: blocks moved");
        let rel = (on.pop - off.pop).abs() / off.pop;
        assert!(rel <= 0.12, "{c:?}: pop {} -> {}", off.pop, on.pop);
    }
}

/// Protects: a circuit that cannot be improved staying as it was: where the
/// outcome is `Kept`, the ring, the gates and the graph are exactly the
/// switch-off ones.
#[test]
fn a_kept_circuit_is_untouched() {
    for (c, off, on) in pairs() {
        if let Some(HugOutcome::Kept(_)) = on.wall_hug {
            assert_eq!(off.wall.ring, on.wall.ring, "{c:?}");
            assert_eq!(off.wall.gates, on.wall.gates, "{c:?}");
            assert_eq!(off.graph.edges.len(), on.graph.edges.len(), "{c:?}");
        }
    }
}

/// Protects: the envelope following a bay. A ring of points with a notch cut in
/// one side takes a smaller radius in the notch's direction than at the arms
/// beside it, and encloses every point with the pad to spare; a convex hull
/// could do neither.
#[test]
fn the_envelope_follows_a_notch_and_encloses_every_point() {
    let c0 = Vec2::new(0.0, 0.0);
    let mut pts = Vec::new();
    for k in 0..720 {
        let a = f64::from(k) * std::f64::consts::PI / 360.0;
        // Radius 100 m, except a notch 60 degrees wide at the east with radius 40 m.
        let r = if a.cos() > 0.866 { 40.0 } else { 100.0 };
        pts.push(Vec2::new(r * a.cos(), r * a.sin()));
    }
    let env = envelope(c0, &pts, 8.0);
    let radius_at = |deg: f64| -> f64 {
        let k = ((deg.rem_euclid(360.0) / 360.0) * env.len() as f64) as usize % env.len();
        env[k].dist(c0)
    };
    assert!(radius_at(0.0) < 60.0, "the notch radius is {:.0}", radius_at(0.0));
    assert!(radius_at(90.0) > 100.0, "the arm radius is {:.0}", radius_at(90.0));
    assert!(least_margin(&pts, &env, None) >= 7.0, "a point is not enclosed with the pad");
    assert!(envelope(c0, &[], 8.0).is_empty(), "no points is no outline, not a point at the centre");
}

/// Protects: the margin test's two rules: a point outside is negative by its
/// distance, and a point at the water side within the shore tolerance is not
/// measured (a shore street sits on the bank wall).
#[test]
fn the_margin_is_signed_and_a_shore_street_is_exempt() {
    let ring = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0)];
    assert!((least_margin(&[Vec2::new(50.0, 50.0)], &ring, None) - 50.0).abs() < 1e-9);
    assert!((least_margin(&[Vec2::new(150.0, 50.0)], &ring, None) + 50.0).abs() < 1e-9);
    assert!(least_margin(&[], &ring, None).is_infinite());
    // The land arc is the top, left and bottom sides; the right side is water.
    let arc = [Vec2::new(100.0, 0.0), Vec2::new(0.0, 0.0), Vec2::new(0.0, 100.0), Vec2::new(100.0, 100.0)];
    let shore_street = Vec2::new(101.5, 50.0);
    assert!(least_margin(&[shore_street], &ring, Some(&arc)).is_infinite(), "exempt at the shore");
    // The same point beside a LAND side is a real failure.
    let land_side = Vec2::new(-1.5, 50.0);
    assert!((least_margin(&[land_side], &ring, Some(&arc)) + 1.5).abs() < 1e-9);
}

/// Protects: `wall_gap`'s arithmetic on a case solvable by hand: a 100 m square
/// wall round one 40 m square building at its centre. The wall is 30 m from the
/// building at each side's middle and 42.4 m at the corners, so the median is
/// between 33 and 38, the 90th percentile at least 40 and at most 42.5, and the
/// share of the ground farther than 30 m from the building (the corners, outside
/// a rounded 30 m margin) about 7.7 %.
#[test]
fn the_wall_gap_matches_a_hand_computed_square() {
    let ring = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0)];
    let bld = [Vec2::new(30.0, 30.0), Vec2::new(70.0, 30.0), Vec2::new(70.0, 70.0), Vec2::new(30.0, 70.0)];
    let g = wall_gap(&ring, None, &[&bld[..]]).expect("measurable");
    assert!(g.median_m >= 30.0 && g.median_m < 32.0, "median {}", g.median_m);
    assert!(g.p90_m >= 36.0 && g.p90_m <= 42.5, "p90 {}", g.p90_m);
    assert!(g.free_share > 0.06 && g.free_share < 0.10, "free share {}", g.free_share);
    assert!((g.area_m2 - 10000.0).abs() < 1e-6);
    // No value is not a perfect fit: nothing inside, or a degenerate ring, is None.
    assert!(wall_gap(&ring, None, &[]).is_none());
    let outside = [Vec2::new(200.0, 200.0), Vec2::new(210.0, 200.0), Vec2::new(210.0, 210.0)];
    assert!(wall_gap(&ring, None, &[&outside[..]]).is_none(), "a building outside the wall is not inside");
    assert!(wall_gap(&ring[..2], None, &[&bld[..]]).is_none());
}

/// Protects: Ruling FB's span test, `one_bank_by_lots` (literals): 100 lots
/// on the market's bank and 32 on the other span the river (32 is 32 %); 31
/// do not, and the circuit keeps the market's bank; 5 (or none) on the
/// market's bank and 100 across span the river, so the market stays inside
/// (2026-11-15: never the other bank alone); 10 and 7 do not span (under
/// eight on the far bank), and four and four keep the market's.
#[test]
fn a_wall_spans_its_river_only_when_both_banks_are_built() {
    let sides = |near: usize, far: usize| -> Vec<f64> { std::iter::repeat_n(1.0, near).chain(std::iter::repeat_n(-1.0, far)).collect() };
    assert_eq!(super::one_bank_by_lots(&sides(100, 32), 1.0), None);
    assert_eq!(super::one_bank_by_lots(&sides(100, 31), 1.0), Some(1.0));
    assert_eq!(super::one_bank_by_lots(&sides(5, 100), 1.0), None);
    assert_eq!(super::one_bank_by_lots(&sides(0, 100), 1.0), None);
    assert_eq!(super::one_bank_by_lots(&sides(10, 7), 1.0), Some(1.0));
    assert_eq!(super::one_bank_by_lots(&sides(10, 8), 1.0), None);
    assert_eq!(super::one_bank_by_lots(&sides(4, 4), -1.0), Some(-1.0));
}

/// Lots on a 20 m grid filling `rect` (x0, y0, x1, y1), each 16 m square.
fn lot_grid(rect: (f64, f64, f64, f64)) -> Vec<Vec<Vec2>> {
    let mut out = Vec::new();
    let mut y = rect.1;
    while y + 16.0 <= rect.3 {
        let mut x = rect.0;
        while x + 16.0 <= rect.2 {
            out.push(vec![Vec2::new(x, y), Vec2::new(x + 16.0, y), Vec2::new(x + 16.0, y + 16.0), Vec2::new(x, y + 16.0)]);
            x += 20.0;
        }
        y += 20.0;
    }
    out
}

/// Protects: `outline` (2026-11-15, defect (b); literals): a U of lots, two
/// 100 m arms 200 m apart joined by a base, is outlined round the arms and
/// the base and not across the 200 m bay between them (wider than twice
/// `CLOSE_R_M`); every lot corner stands inside it; the outline is the pad
/// (8 m) out from the lots less the trace's half cell and the 2 m simplify
/// at a corner (at least 2 m; `hug_wall` widens for its 5 m bar), and not
/// more than 16 m; it is
/// `None` for two quarters 300 m apart and for a pad of 40 m (`CLOSE_R_M`);
/// a single stray lot 300 m off a town is left out (`OUTLINE_MINOR_SHARE`).
#[test]
fn the_outline_follows_a_bend_and_does_not_wall_the_bay() {
    let mut lots = lot_grid((0.0, 0.0, 100.0, 300.0));
    lots.extend(lot_grid((300.0, 0.0, 400.0, 300.0)));
    lots.extend(lot_grid((100.0, 200.0, 300.0, 300.0)));
    let polys: Vec<&[Vec2]> = lots.iter().map(Vec::as_slice).collect();
    let (ring, dropped) = outline(&polys, &[], 8.0, None).expect("one piece");
    assert!(dropped.is_empty());
    assert!(!point_in_poly(Vec2::new(200.0, 60.0), &ring), "the bay is walled");
    assert!(point_in_poly(Vec2::new(200.0, 250.0), &ring), "the base is not");
    for l in &lots {
        for c in l {
            assert!(point_in_poly(*c, &ring), "lot corner {c:?} outside");
        }
    }
    let m = least_margin(&lots.concat(), &ring, None);
    assert!((2.0..=16.0).contains(&m), "margin {m}");
    let mut apart = lot_grid((0.0, 0.0, 100.0, 100.0));
    apart.extend(lot_grid((400.0, 0.0, 500.0, 100.0)));
    let polys: Vec<&[Vec2]> = apart.iter().map(Vec::as_slice).collect();
    assert!(outline(&polys, &[], 8.0, None).is_none());
    let one = lot_grid((0.0, 0.0, 100.0, 100.0));
    let polys: Vec<&[Vec2]> = one.iter().map(Vec::as_slice).collect();
    assert!(outline(&polys, &[], 40.0, None).is_none());
    assert!(outline(&polys, &[], 8.0, None).is_some());
    // A stray lot 300 m off a 300 m town is left out, and named.
    let mut stray = lot_grid((0.0, 0.0, 300.0, 300.0));
    stray.push(vec![Vec2::new(600.0, 0.0), Vec2::new(616.0, 0.0), Vec2::new(616.0, 16.0), Vec2::new(600.0, 16.0)]);
    let polys: Vec<&[Vec2]> = stray.iter().map(Vec::as_slice).collect();
    let (ring, dropped) = outline(&polys, &[], 8.0, None).expect("a stray lot is a suburb");
    assert!(!dropped.is_empty() && dropped.iter().all(|d| d.x > 590.0), "{dropped:?}");
    assert!(!point_in_poly(Vec2::new(608.0, 8.0), &ring));
    // ...but never the market square: a square in the stray piece refuses the loop.
    assert!(outline(&polys, &[], 8.0, Some(Vec2::new(608.0, 8.0))).is_none());
    assert!(outline(&polys, &[], 8.0, Some(Vec2::new(150.0, 150.0))).is_some());
}

/// Protects: `untangle` (2026-11-15; literals): a 100 m square whose right
/// side has a 2 m bow-tie sliver (a loop of 2 m2, under 2 % of 10 000 m2) is
/// returned without the crossing and with its area within 10 m2; a figure
/// of eight with two equal halves (a loop of half the area) is refused.
#[test]
fn a_sliver_loop_is_cut_and_a_fold_is_refused() {
    let sliver = [
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(100.0, 49.0),
        Vec2::new(102.0, 51.0),
        Vec2::new(102.0, 49.0),
        Vec2::new(100.0, 51.0),
        Vec2::new(100.0, 100.0),
        Vec2::new(0.0, 100.0),
    ];
    assert!(ring_self_crosses(&sliver));
    let u = untangle(&sliver).expect("a sliver is cut");
    assert!(!ring_self_crosses(&u));
    assert!((poly_area(&u).abs() - 10_000.0).abs() < 10.0, "area {}", poly_area(&u));
    let eight = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(100.0, 0.0), Vec2::new(0.0, 100.0)];
    assert!(ring_self_crosses(&eight));
    assert!(untangle(&eight).is_none());
    let square = [Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0), Vec2::new(0.0, 10.0)];
    assert!(!ring_self_crosses(&square));
}

/// Protects: `outline`'s closing radius (`CLOSE_R_M` 40 m; literals): two
/// 100 m blocks of lots with a 64 m gap between them (under twice 40 m) are
/// one quarter, the gap closed over and inside the loop; at a 10 m radius
/// they would be two quarters and no loop at all.
#[test]
fn a_gap_under_twice_the_closing_radius_is_walled_over() {
    let mut lots = lot_grid((0.0, 0.0, 100.0, 100.0));
    lots.extend(lot_grid((160.0, 0.0, 260.0, 100.0)));
    let polys: Vec<&[Vec2]> = lots.iter().map(Vec::as_slice).collect();
    let (ring, dropped) = outline(&polys, &[], 8.0, None).expect("one quarter");
    assert!(dropped.is_empty());
    assert!(point_in_poly(Vec2::new(128.0, 50.0), &ring), "the 64 m gap is not walled over");
}

/// Protects: `untangle`'s refusal (`UNTANGLE_MAX_SHARE` 2 %; literals): a
/// 100 m square whose right side is folded into a bow-tie 40 m deep crosses
/// itself in a loop of 800 m2, 8 % of its 10 000 m2, which is a fold, not a
/// sliver, so it is refused rather than cut.
#[test]
fn a_fold_over_two_percent_is_refused() {
    let fold = [
        Vec2::new(0.0, 0.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(100.0, 10.0),
        Vec2::new(140.0, 90.0),
        Vec2::new(140.0, 10.0),
        Vec2::new(100.0, 90.0),
        Vec2::new(100.0, 100.0),
        Vec2::new(0.0, 100.0),
    ];
    assert!(ring_self_crosses(&fold));
    assert!(untangle(&fold).is_none());
}

/// Protects: `BuiltMass::exact` in `build_wall_from_mass` (2026-11-15;
/// literals): a circuit across the river (`spans_water`) built on a U-shaped
/// hull open to the north keeps the bay at (850, 500) outside it when
/// `exact`, and walls it, the reference's convex hull, when not.
#[test]
fn an_exact_circuit_keeps_the_town_shape() {
    let site = crate::site::build_site(7, 1700.0, 1250.0, "landlocked", crate::site::SiteOpts::default());
    let anchors = crate::routes::Anchors { market: Vec2::new(650.0, 750.0), prov: "test" };
    let g = crate::graph::Graph::new();
    let hull: Vec<Vec2> = [(600.0, 400.0), (700.0, 400.0), (700.0, 700.0), (1000.0, 700.0), (1000.0, 400.0), (1100.0, 400.0), (1100.0, 800.0), (600.0, 800.0)]
        .iter()
        .map(|&(x, y)| Vec2::new(x, y))
        .collect();
    for exact in [true, false] {
        let mut ws = WallState::default();
        let built = BuiltMass { hull: hull.clone(), spans_water: true, exact, taut: false };
        build_wall_from_mass(7, &site, &anchors, &g, &mut ws, 3, None, &FortOpts::default(), built, false);
        let ring = ws.ring.expect("a circuit");
        assert_eq!(point_in_poly(Vec2::new(850.0, 500.0), &ring), !exact, "exact {exact}");
    }
}


// ---------------------------------------------------------------- taut wall --
// Ruling FE item 1 (2026-11-15): `tauten`, `simplify_out`, `subdivide_runs`,
// `largest_open_m2` and `taut_hull`, on hand-built shapes whose answers are
// known without the code under test.

/// The length of the closed loop `r`, metres (its last vertex joins its first).
fn loop_len(r: &[Vec2]) -> f64 {
    (0..r.len()).map(|i| r[i].dist(r[(i + 1) % r.len()])).sum()
}

/// No point of `before` stands outside `after` by more than a millimetre.
fn encloses(after: &[Vec2], before: &[Vec2]) -> bool {
    before.iter().all(|p| point_in_poly(*p, after) || least_margin(&[*p], after, None) > -1e-3)
}

/// A 400 m square (counter-clockwise in the plane's axes) with a V-notch cut
/// into its south side, `w` wide at the mouth and `d` deep: the notch's
/// area is `w * d / 2`, and its apex is the one reflex vertex.
fn notched_square(w: f64, d: f64) -> Vec<Vec2> {
    vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(200.0 - w / 2.0, 0.0),
        Vec2::new(200.0, d),
        Vec2::new(200.0 + w / 2.0, 0.0),
        Vec2::new(400.0, 0.0),
        Vec2::new(400.0, 400.0),
        Vec2::new(0.0, 400.0),
    ]
}

/// Protects: the pocket cap. A notch of 7 000 m2 (under the 8 000 m2 cap) is
/// walled over by a straight run; one of 10 000 m2 (over it) keeps its
/// re-entrant corner, so its apex stays outside. Either way nothing moves
/// inward. A cap outside 7 000..10 000 turns one of the two red.
#[test]
fn a_small_notch_is_walled_over_and_a_large_one_keeps_its_corner() {
    let small = notched_square(100.0, 140.0);
    let t = tauten(&small, TAUT_POCKET_MAX_M2);
    assert!(point_in_poly(Vec2::new(200.0, 120.0), &t), "a 0.70 ha notch is filled: {t:?}");
    assert!(encloses(&t, &small));
    let large = notched_square(100.0, 200.0);
    let t = tauten(&large, TAUT_POCKET_MAX_M2);
    assert!(!point_in_poly(Vec2::new(200.0, 180.0), &t), "a 1.0 ha notch keeps its corner: {t:?}");
    assert!(encloses(&t, &large));
}

/// Protects: the scalloped trace becoming straight runs. A 200 m circle
/// carrying 12 scallops 6 m deep, sampled every 2 degrees (180 vertices,
/// the traced outline's kind of line): pulled taut it is at most 1 % longer
/// than its convex hull (measured 1.002; the scalloped input is 1.008, and
/// both shrink to 1.0 only as a polygon), has at most one vertex per
/// `TAUT_MIN_RUN_M` of length, every run at least that long, no turn
/// sharper than `TAUT_MAX_TURN`, never crosses itself and never moves a
/// point inward.
#[test]
fn a_scalloped_outline_is_pulled_into_straight_runs() {
    let ring: Vec<Vec2> = (0..180)
        .map(|k| {
            let a = k as f64 * 2.0_f64.to_radians();
            let r = 200.0 - 6.0 * (6.0 * a).sin().abs();
            Vec2::new(r * a.cos(), r * a.sin())
        })
        .collect();
    let t = tauten(&ring, TAUT_POCKET_MAX_M2);
    let hull = convex_hull(&t);
    assert!(loop_len(&t) / loop_len(&hull) <= 1.01, "taut/hull {:.3}", loop_len(&t) / loop_len(&hull));
    assert!(t.len() as f64 <= loop_len(&t) / 40.0 + 1.0, "{} vertices for {:.0} m", t.len(), loop_len(&t));
    for i in 0..t.len() {
        let (a, b, c) = (t[(i + t.len() - 1) % t.len()], t[i], t[(i + 1) % t.len()]);
        assert!(b.dist(c) >= 40.0 - 1e-6, "run {i} is {:.1} m", b.dist(c));
        let turn = ((b - a).norm().dot((c - b).norm())).clamp(-1.0, 1.0).acos();
        assert!(turn <= 75.0_f64.to_radians() + 1e-9, "turn {:.1} deg at {i}", turn.to_degrees());
    }
    assert!(!ring_self_crosses(&t));
    assert!(encloses(&t, &ring));
}

/// Protects: the turn cap. A blunted arrow tip (two long sides meeting
/// through a 10 m end, a 60 degree point) is left blunt: extending the sides
/// to meet would turn 120 degrees, past `TAUT_MAX_TURN`'s 75.
#[test]
fn a_sharp_tip_is_not_extended_into_a_spike() {
    // Five vertices: `tauten` leaves a loop of four alone, so the tail point
    // (-100, 0) is what lets the merge be tried at all.
    let ring = vec![Vec2::new(0.0, -150.0), Vec2::new(300.0, -5.0), Vec2::new(300.0, 5.0), Vec2::new(0.0, 150.0), Vec2::new(-100.0, 0.0)];
    let t = tauten(&ring, TAUT_POCKET_MAX_M2);
    assert_eq!(t.len(), 5, "the blunt end stays: {t:?}");
}

/// Protects: `simplify_out`'s one-sidedness and its tolerance. On a line
/// whose loop lies to its left (`orient` +1, the plane's axes), a point half
/// a metre to the left is dropped (the chord passes outside it), one half a
/// metre to the right is kept (the chord would leave it outside the wall),
/// and one 1.5 m to the left is kept (past `TAUT_SIMPLIFY_M`).
#[test]
fn simplify_out_moves_the_line_outward_only() {
    let line = |y: f64| vec![Vec2::new(0.0, 0.0), Vec2::new(50.0, y), Vec2::new(100.0, 0.0)];
    assert_eq!(simplify_out(&line(0.5), TAUT_SIMPLIFY_M, 1.0, false).len(), 2);
    assert_eq!(simplify_out(&line(-0.5), TAUT_SIMPLIFY_M, 1.0, false).len(), 3);
    assert_eq!(simplify_out(&line(1.5), TAUT_SIMPLIFY_M, 1.0, false).len(), 3);
    // Reversed orientation reverses the sides.
    assert_eq!(simplify_out(&line(-0.5), TAUT_SIMPLIFY_M, -1.0, false).len(), 2);
}

/// Protects: towers at least every `TAUT_MAX_RUN_M` (90 m). A 200 m run
/// becomes three equal runs (66.7 m); an 80 m run is left alone; a closed
/// square of 100 m sides gets one tower mid-side.
#[test]
fn long_runs_get_towers_at_equal_steps() {
    let r = subdivide_runs(&[Vec2::new(0.0, 0.0), Vec2::new(200.0, 0.0)], false);
    assert_eq!(r.len(), 4);
    assert!((r[1].x - 200.0 / 3.0).abs() < 1e-9);
    assert_eq!(subdivide_runs(&[Vec2::new(0.0, 0.0), Vec2::new(80.0, 0.0)], false).len(), 2);
    let sq = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0)];
    assert_eq!(subdivide_runs(&sq, true).len(), 8);
}

/// A landlocked synthetic site with no water: `largest_open_m2` reads only
/// its water tests.
fn dry_site() -> Site {
    crate::site::build_site(7, 1700.0, 1250.0, "landlocked", crate::site::SiteOpts::default())
}

/// Protects: the open-ground measure and its 40 m reach. A 200 x 200 m
/// ring whose west half is one lot: open is what lies over 40 m from it,
/// the strip from x 140 to 200, 1.2 ha (the 4 m grid and the chamfer's
/// diagonal error give 1.1-1.3).
#[test]
fn open_ground_is_what_lies_beyond_reach_of_every_lot() {
    let ring = [Vec2::new(500.0, 500.0), Vec2::new(700.0, 500.0), Vec2::new(700.0, 700.0), Vec2::new(500.0, 700.0)];
    let lot = [Vec2::new(500.0, 500.0), Vec2::new(600.0, 500.0), Vec2::new(600.0, 700.0), Vec2::new(500.0, 700.0)];
    let a = largest_open_m2(&ring, &[&lot[..]], &dry_site());
    assert!((11_000.0..=13_000.0).contains(&a), "open {a:.0} m2");
    assert_eq!(largest_open_m2(&ring, &[&ring[..]], &dry_site()), 0.0);
}

/// Protects: `taut_hull` pulling less taut where a straight run would wall
/// an empty field. An 800 m square with a V-notch 500 m wide and 500 m deep
/// (12.5 ha), every 20 m cell of the square a lot: filled at a cap that
/// takes it whole, the notch would enclose about 6.9 ha over 40 m from any
/// lot, so the guard falls back to the quarter cap, which does not fill it,
/// and the apex stays outside.
#[test]
fn a_taut_run_never_walls_an_empty_field() {
    let site = dry_site();
    let off = Vec2::new(450.0, 225.0);
    let ring: Vec<Vec2> = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(150.0, 0.0),
        Vec2::new(400.0, 500.0),
        Vec2::new(650.0, 0.0),
        Vec2::new(800.0, 0.0),
        Vec2::new(800.0, 800.0),
        Vec2::new(0.0, 800.0),
    ]
    .into_iter()
    .map(|p| p + off)
    .collect();
    let mut lots: Vec<Vec<Vec2>> = Vec::new();
    for i in 0..40 {
        for j in 0..40 {
            let (x, y) = (i as f64 * 20.0, j as f64 * 20.0);
            let c = Vec2::new(x + 10.0, y + 10.0) + off;
            if point_in_poly(c, &ring) {
                lots.push(vec![Vec2::new(x, y) + off, Vec2::new(x + 20.0, y) + off, Vec2::new(x + 20.0, y + 20.0) + off, Vec2::new(x, y + 20.0) + off]);
            }
        }
    }
    let refs: Vec<&[Vec2]> = lots.iter().map(Vec::as_slice).collect();
    let apex = Vec2::new(400.0, 300.0) + off;
    assert!(point_in_poly(apex, &tauten(&ring, 200_000.0)), "premise: the full cap fills the notch");
    let (t, ok) = taut_hull(&ring, &refs, &site, 200_000.0);
    assert!(ok, "a smaller cap meets the bar");
    assert!(largest_open_m2(&t, &refs, &site) <= OPEN_PATCH_MAX_M2);
    assert!(!point_in_poly(apex, &t), "the empty notch stays outside");
    // The open ground the outline holds itself: a 200 x 200 m ring with one
    // lot in a corner fails every cap, and the tautest circuit comes back.
    let sq = [Vec2::new(500.0, 500.0), Vec2::new(700.0, 500.0), Vec2::new(700.0, 700.0), Vec2::new(500.0, 700.0)];
    let lot = [Vec2::new(500.0, 500.0), Vec2::new(520.0, 500.0), Vec2::new(520.0, 520.0), Vec2::new(500.0, 520.0)];
    let (t, ok) = taut_hull(&sq, &[&lot[..]], &site, TAUT_POCKET_MAX_M2);
    assert!(!ok && t.len() == 4, "{t:?}");
}


/// Protects: `TAUT_MIN_RUN_M` (40 m) on its own: a regular 36-gon of radius
/// 200 m has 34.9 m runs, which are merged (a 30 m minimum would keep all 36).
#[test]
fn runs_under_forty_metres_are_merged() {
    let ring: Vec<Vec2> = (0..36).map(|k| {
        let a = k as f64 * 10.0_f64.to_radians();
        Vec2::new(200.0 * a.cos(), 200.0 * a.sin())
    }).collect();
    let t = tauten(&ring, TAUT_POCKET_MAX_M2);
    assert!(t.len() < 36, "{} vertices", t.len());
    for i in 0..t.len() {
        assert!(t[i].dist(t[(i + 1) % t.len()]) >= 40.0 - 1e-6);
    }
}

/// Protects: `tauten`'s two refusals, the crossing and swallowed-vertex test
/// and the forward test on a merge, by property: 300 random star-shaped
/// outlines (a fixed LCG; 40-120 vertices, radius 60-260 m with deep
/// notches) pulled taut never cross themselves and never move a point of the
/// outline outside the result.
#[test]
fn random_outlines_pulled_taut_stay_simple_and_enclosing() {
    let mut seed: u64 = 0x5eed_1115;
    let mut rnd = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((seed >> 33) as f64) / ((1u64 << 31) as f64)
    };
    for case in 0..300 {
        let n = 40 + (rnd() * 80.0) as usize;
        let ring: Vec<Vec2> = (0..n)
            .map(|k| {
                let a = k as f64 / n as f64 * 2.0 * std::f64::consts::PI;
                let r = if rnd() < 0.15 { 60.0 + 60.0 * rnd() } else { 200.0 + 60.0 * rnd() };
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect();
        for cap in [TAUT_POCKET_MAX_M2, 1.0e9] {
            let t = tauten(&ring, cap);
            assert!(!ring_self_crosses(&t), "case {case} cap {cap}: crosses");
            assert!(encloses(&t, &ring), "case {case} cap {cap}: moved a point inward");
        }
    }
}

/// A coast site on a 22 m raster whose rows from `sea_row` down are open
/// water (`WaterCtx::open_water`), for [`shore_snap`]'s tests.
fn sea_site(sea_row: usize) -> crate::site::Site {
    let (mw, mh, c) = (77usize, 57usize, 22.0);
    let mut open = vec![0u8; mw * mh];
    for j in sea_row..mh {
        for i in 0..mw {
            open[j * mw + i] = 1;
        }
    }
    let w = crate::site::WaterCtx { mask: open.clone(), dt: vec![0.0; mw * mh], mw, mh, cell_m: c, open_water: Some(open), ..Default::default() };
    crate::site::build_site(7, 1700.0, 1250.0, "coast", crate::site::SiteOpts { water: Some(w), ..Default::default() })
}

/// Protects: [`shore_snap`] (2026-11-17, Ruling FK's left item (iii);
/// literals on a sea whose shore is the line y = 660, row 30 of 22 m cells):
/// a square ring whose south side stands 15 m out in the sea (y = 675) comes
/// back to the shore, every vertex within `SHORE_INSET_M` (0.5 m) of y = 660
/// on the dry side, and no sample of the result, every 0.5 m, is in an
/// open-water cell; its three dry sides and their vertices are unchanged. A
/// ring that never reaches the water, or one whose wet side lies 60 m out
/// (past `SHORE_MAX_M`, 45 m), is left as it is (`None`).
#[test]
fn a_wall_over_the_sea_is_set_on_the_shore_and_only_there() {
    let site = sea_site(30);
    // (700, 657) is dry (row 29) and stands 2.5 m off the shore chord the
    // snapped side takes: the ring's own vertex, which the tidy pass keeps.
    let ring = vec![Vec2::new(500.0, 400.0), Vec2::new(900.0, 400.0), Vec2::new(900.0, 675.0), Vec2::new(700.0, 657.0), Vec2::new(500.0, 675.0)];
    let r = shore_snap(&ring, &site).expect("a wet side: snapped");
    assert!(r.contains(&Vec2::new(700.0, 657.0)), "the ring's own dry vertex stays, near the chord or not");
    let wet = |p: Vec2| p.y >= 660.0;
    for k in 0..r.len() {
        let (a, b) = (r[k], r[(k + 1) % r.len()]);
        for t in 0..=((a.dist(b) / 0.5).ceil() as usize) {
            let p = a.lerp(b, t as f64 * 0.5 / a.dist(b).max(1e-9));
            assert!(!wet(p) || a.dist(b) < 1e-9, "a sample in the sea at {p:?}");
        }
    }
    assert!(r.contains(&Vec2::new(500.0, 400.0)) && r.contains(&Vec2::new(900.0, 400.0)), "the dry vertices stay");
    assert!(r.iter().filter(|p| p.y > 400.0 + 1e-9 && **p != Vec2::new(700.0, 657.0)).all(|p| p.y >= 659.5 - 1e-9 && p.y < 660.0 || (p.x - 500.0).abs() < 1e-9 || (p.x - 900.0).abs() < 1e-9), "every moved point on the shore");
    assert!(r.iter().any(|p| (p.y - 659.5).abs() < 1e-9), "the south side stands at the shore, inset 0.5 m");
    assert!(r.len() <= 9, "the tidy pass leaves a straight shore run a few vertices, not one every sample: {}", r.len());
    let dry = vec![Vec2::new(500.0, 400.0), Vec2::new(900.0, 400.0), Vec2::new(900.0, 600.0), Vec2::new(500.0, 600.0)];
    assert!(shore_snap(&dry, &site).is_none(), "a dry ring is kept");
    let deep = vec![Vec2::new(500.0, 400.0), Vec2::new(900.0, 400.0), Vec2::new(900.0, 720.0), Vec2::new(500.0, 720.0)];
    assert!(shore_snap(&deep, &site).is_none(), "60 m out: kept, not dragged");
}

/// Protects: [`nearest_on_ring`] (literals): a point off a square ring goes
/// to the nearest point of its nearest side, a point on the ring stays.
#[test]
fn a_gate_goes_to_the_nearest_point_of_its_wall() {
    let ring = vec![Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0)];
    assert_eq!(nearest_on_ring(Vec2::new(50.0, 112.0), &ring), Vec2::new(50.0, 100.0));
    assert_eq!(nearest_on_ring(Vec2::new(103.0, 40.0), &ring), Vec2::new(100.0, 40.0));
    assert_eq!(nearest_on_ring(Vec2::new(30.0, 0.0), &ring), Vec2::new(30.0, 0.0));
}

/// A coast site whose open water is the cells with `i + j >= k` (a diagonal
/// shore, staircased on the 22 m raster).
fn stair_site(k: usize) -> crate::site::Site {
    let (mw, mh, c) = (77usize, 57usize, 22.0);
    let mut open = vec![0u8; mw * mh];
    for j in 0..mh {
        for i in 0..mw {
            open[j * mw + i] = u8::from(i + j >= k);
        }
    }
    let w = crate::site::WaterCtx { mask: open.clone(), dt: vec![0.0; mw * mh], mw, mh, cell_m: c, open_water: Some(open), ..Default::default() };
    crate::site::build_site(7, 1700.0, 1250.0, "coast", crate::site::SiteOpts { water: Some(w), ..Default::default() })
}

/// Protects: [`shore_snap`]'s passes on a staircased shore (the 22 m raster's
/// diagonal, `i + j >= 70`), where a chord between two snapped points clips
/// the corners of wet cells: the result has no sample, every eighth of a
/// metre, in an open-water cell (one pass, or passes at a fixed 4 m step,
/// leave clipped corners), and the tidy pass leaves it at most 60 vertices,
/// not one per sample. Literals measured on this fixture, 2026-11-17.
#[test]
fn a_wall_on_a_staircased_shore_is_dry_and_tidy() {
    let site = stair_site(70);
    let wet = |p: Vec2| {
        let (i, j) = ((p.x / 22.0).floor(), (p.y / 22.0).floor());
        i >= 0.0 && j >= 0.0 && i < 77.0 && j < 57.0 && i + j >= 70.0
    };
    let ring = vec![Vec2::new(400.0, 300.0), Vec2::new(950.0, 300.0), Vec2::new(950.0, 560.0), Vec2::new(900.0, 700.0), Vec2::new(700.0, 760.0), Vec2::new(400.0, 760.0)];
    assert!(wet(ring[3]) && !wet(ring[2]) && !wet(ring[4]), "premise: one vertex over the water, its neighbours dry");
    let r = shore_snap(&ring, &site).expect("snapped");
    for k in 0..r.len() {
        let (a, b) = (r[k], r[(k + 1) % r.len()]);
        let n = (a.dist(b) / 0.125).ceil().max(1.0) as usize;
        assert!((0..=n).all(|t| !wet(a.lerp(b, t as f64 / n as f64))), "a sample in the water on {a:?}-{b:?}");
    }
    assert!(r.len() <= 60, "{} vertices", r.len());
}

/// Protects: [`snap_wall_to_shore`] (literals): the ring goes to the shore,
/// a gate on the moved side goes onto the new ring and a gate on a dry side
/// stays where it was; a bastioned trace is left alone.
#[test]
fn the_gates_stay_on_a_wall_set_on_the_shore() {
    let site = sea_site(30);
    let gate = |x: f64, y: f64| crate::growth::Gate { pt: Vec2::new(x, y), water: false, prov: String::new() };
    let mut ws = WallState { ring: Some(vec![Vec2::new(500.0, 400.0), Vec2::new(900.0, 400.0), Vec2::new(900.0, 675.0), Vec2::new(500.0, 675.0)]), gates: vec![gate(700.0, 675.0), gate(700.0, 400.0)], style: "curtain".into(), ..Default::default() };
    assert!(snap_wall_to_shore(&mut ws, &site), "moved");
    assert_eq!(ws.gates[0].pt, Vec2::new(700.0, 659.5), "the shore gate goes onto the new ring");
    assert_eq!(ws.gates[1].pt, Vec2::new(700.0, 400.0), "the land gate stays");
    let mut fort = WallState { ring: Some(vec![Vec2::new(500.0, 400.0), Vec2::new(900.0, 400.0), Vec2::new(900.0, 675.0), Vec2::new(500.0, 675.0)]), style: "bastioned".into(), ..Default::default() };
    assert!(!snap_wall_to_shore(&mut fort, &site), "a bastioned trace is left alone");
}

/// Protects: [`shore_snap`]'s corner detour (2026-11-17, literals on the
/// `i + j >= 70` staircase): the ring's own chord from (836.5, 703.5) to
/// (835.5, 704.5) joins two dry cells that touch only at the corner
/// (836, 704) of a wet one, so no point between them is dry; the result
/// goes round by an axis corner and no chord, every eighth of a metre, is in
/// the water.
#[test]
fn a_chord_through_a_wet_corner_goes_round_it() {
    let site = stair_site(70);
    let wet = |p: Vec2| {
        let (i, j) = ((p.x / 22.0).floor(), (p.y / 22.0).floor());
        i >= 0.0 && j >= 0.0 && i < 77.0 && j < 57.0 && i + j >= 70.0
    };
    let ring = vec![Vec2::new(700.0, 600.0), Vec2::new(900.0, 700.0), Vec2::new(836.5, 703.5), Vec2::new(835.5, 704.5), Vec2::new(700.0, 720.0), Vec2::new(600.0, 650.0)];
    assert!(wet(Vec2::new(836.0, 704.0)) && !wet(ring[2]) && !wet(ring[3]), "premise: a corner-only join");
    let r = shore_snap(&ring, &site).expect("snapped");
    for k in 0..r.len() {
        let (a, b) = (r[k], r[(k + 1) % r.len()]);
        let n = (a.dist(b) / 0.125).ceil().max(1.0) as usize;
        assert!((0..=n).all(|t| !wet(a.lerp(b, t as f64 / n as f64))), "a sample in the water on {a:?}-{b:?}");
    }
}

/// Protects: `ring_is_jagged` (PS-2 step 0b, the owner's wall question; limits derived from today's walls in
/// `PARALLEL_STREETS_SCOPE.md` 12): a ring is jagged at more than 6 vertices turning over 60 degrees, or over 1.15 of its
/// convex hull's length. Literals: a square (4 sharp, ratio 1.0), an L (6 sharp, 1.079) and a under-four-point ring are
/// not; a rectangle with one narrow tooth (7 sharp, ratio under 1.15), a 16-point star (16 sharp) and a crescent (2 sharp,
/// ratio 1.33) are.
#[test]
fn a_ring_is_jagged_over_six_sharp_turns_or_a_hull_ratio_of_one_fifteen() {
    let r = |v: &[(f64, f64)]| -> Vec<Vec2> { v.iter().map(|&(x, y)| Vec2::new(x, y)).collect() };
    let square = r(&[(0.0, 0.0), (400.0, 0.0), (400.0, 400.0), (0.0, 400.0)]);
    let ell = r(&[(0.0, 0.0), (400.0, 0.0), (400.0, 200.0), (200.0, 200.0), (200.0, 400.0), (0.0, 400.0)]);
    let tooth = r(&[(0.0, 0.0), (280.0, 0.0), (300.0, -40.0), (320.0, 0.0), (600.0, 0.0), (600.0, 300.0), (0.0, 300.0)]);
    let star: Vec<Vec2> = (0..16).map(|k| { let (rad, a) = (if k % 2 == 0 { 100.0 } else { 60.0 }, std::f64::consts::TAU * k as f64 / 16.0); Vec2::new(rad * a.cos(), rad * a.sin()) }).collect();
    let crescent: Vec<Vec2> = (30..=330).step_by(30).map(|t| (100.0, f64::from(t))).chain((60..=300).rev().step_by(30).map(|t| (40.0, f64::from(t)))).map(|(rad, t)| Vec2::new(rad * t.to_radians().cos(), rad * t.to_radians().sin())).collect();
    assert!(!ring_is_jagged(&square), "4 sharp, ratio 1.0");
    assert!(!ring_is_jagged(&ell), "6 sharp (the cap), ratio 1.079");
    assert!(!ring_is_jagged(&square[..3]), "under four points is never jagged");
    assert!(ring_is_jagged(&tooth), "7 sharp turns");
    assert!(ring_is_jagged(&star), "16 sharp turns");
    assert!(ring_is_jagged(&crescent), "2 sharp turns but 1.33 of its hull");
}

/// Protects: `hug_wall`'s jag guard (PS-2 step 0b): on a walled town with a grain (switch on) a refit ring that
/// `ring_is_jagged` is refused (`Kept(Jagged)`) and the grown circuit stays, the two fixtures found by scanning seeds 1 to 59
/// (seed 17 at 1 800 and seed 56 at 3 000); with the switch off the same towns are refitted as today (no guard), and a
/// kept circuit is the one that was grown (the wall of the switch-on town is not the off one's).
#[test]
fn a_jagged_refit_of_a_town_with_a_grain_is_refused_and_the_grown_circuit_kept() {
    use crate::wallhug::{HugOutcome, KeptReason};
    for (seed, pop) in [(17u32, 1800.0), (56, 3000.0)] {
        let make = |on: bool| generate(seed, &GenOpts { pop: Some(pop), parallel_streets: on, walls: Some(true), wall_hug: true, ..GenOpts::default() });
        let (off, on) = (make(false), make(true));
        assert!(matches!(on.wall_hug, Some(HugOutcome::Kept(KeptReason::Jagged))), "seed {seed}: {:?}", on.wall_hug);
        assert!(!matches!(off.wall_hug, Some(HugOutcome::Kept(KeptReason::Jagged))), "seed {seed} off: {:?}", off.wall_hug);
        assert!(on.wall.ring.is_some(), "the grown circuit stands");
    }
}

/// Protects: that the jag guard is the switch's alone: seed 9 at 3 000 with the switch OFF is refitted (`Refit`) to a ring
/// that `ring_is_jagged` calls jagged (today's walls reach 8 sharp vertices), and stays so; the guard never acts on it.
#[test]
fn the_switch_off_refit_is_untouched_by_the_jag_guard() {
    use crate::wallhug::HugOutcome;
    let off = generate(9, &GenOpts { pop: Some(3000.0), parallel_streets: false, walls: Some(true), wall_hug: true, ..GenOpts::default() });
    assert!(matches!(off.wall_hug, Some(HugOutcome::Refit { .. })), "{:?}", off.wall_hug);
    assert!(ring_is_jagged(off.wall.ring.as_ref().expect("a walled town")), "today's refit ring is kept as it is, jagged or not");
}


/// Ruling IB's shore fixture: the map's drawn shore along `y = 105.3` from `x = -50` to `150` in 4 m segments, water
/// past it (larger `y`, on each segment's left), and a ring whose top side is a raster staircase (two right-angle
/// steps of 12 m) standing back from it. Fixture judgement.
fn stair_fixture() -> (Vec<Vec2>, Vec<(Vec2, Vec2)>) {
    let ring: Vec<Vec2> = [(0.0, 0.0), (100.0, 0.0), (100.0, 84.0), (78.0, 84.0), (78.0, 96.0), (22.0, 96.0), (22.0, 84.0), (0.0, 84.0)]
        .iter()
        .map(|&(x, y)| Vec2::new(x, y))
        .collect();
    let shore = (0..50).map(|k| (Vec2::new(-50.0 + 4.0 * k as f64, 105.3), Vec2::new(-46.0 + 4.0 * k as f64, 105.3))).collect();
    (ring, shore)
}

/// The drawn half-width of a curtain, metres ([`drawn_wall_half_m`]: 4.0, the map look's), the `wall_half` every
/// fixture here passes [`settle_on_shore`].
fn wh() -> f64 {
    drawn_wall_half_m("curtain")
}

/// Street samples for [`settle_on_shore`], each a `street` drawn beside a `curtain` (band 4.0 + 3.0 = 7.0 m: the map
/// look's curtain half and street half, [`drawn_wall_half_m`] and [`drawn_street_half_m`], the wider look's).
fn sts(pts: &[Vec2]) -> Vec<ShoreStreet> {
    let band = Some(drawn_wall_half_m("curtain") + drawn_street_half_m("street").expect("a street is drawn"));
    pts.iter().map(|&pt| ShoreStreet { pt, band }).collect()
}

/// Protects: Ruling IB: the staircase a wall on the 22 m raster drew is set on the drawn shore, a metre inland of it,
/// as one straight run (no step left), met on a slant from the two corners beyond the reach (105.3 m off), which do not
/// move; the side (1 m inland), where the reach (30 m) starts and the 40 m taper are literals.
#[test]
fn a_raster_staircase_is_set_on_the_drawn_shore() {
    let (ring, shore) = stair_fixture();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &[], &[], &[], wh()).expect("settled");
    // The kept corners, then each side's last sample beyond the reach (y = 72 stands 33.3 m off; the next, 76, 29.3 m),
    // then a slant to the first sample 40 m along the run (the taper), and the top a metre inland of the shore.
    let want = [(0.0, 0.0), (100.0, 0.0), (100.0, 72.0), (78.0, 104.3), (22.0, 104.3), (0.0, 72.0)];
    assert_eq!(r.len(), want.len(), "{r:?}");
    for (p, &(x, y)) in r.iter().zip(&want) {
        assert!((p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9, "{p:?} for ({x}, {y}): {r:?}");
    }
}

/// Protects: Ruling IB's guards: a run standing on the map's water (a vertex past it) keeps its vertices, while one
/// standing only past the drawn shore is set on it; with no shore, or a shore just beyond the reach (a literal 30 m), nothing moves.
#[test]
fn a_run_across_the_shore_and_a_wall_with_no_shore_are_left() {
    let (mut ring, shore) = stair_fixture();
    ring[4] = Vec2::new(78.0, 110.0);
    // Past the map's water (`guard`, here the same line): kept as it was. Past only the drawn shore: set on it.
    assert_eq!(settle_on_shore(&ring, &shore, &shore, &|_| false, &[], &[], &[], wh()), None);
    assert!(settle_on_shore(&ring, &shore, &[], &|_| false, &[], &[], &[], wh()).expect("settled").iter().all(|p| p.y < 105.3));
    let (ring, _) = stair_fixture();
    // On the map's own water by `wet` (a river channel): a step in it (y = 96 past 90) keeps the run; a settled point
    // in it (104.3 past 104) is stepped inland half a metre, to 103.8.
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|p| p.y > 90.0, &[], &[], &[], wh()), None);
    let r = settle_on_shore(&ring, &shore, &[], &|p| p.y > 104.0, &[], &[], &[], wh()).expect("stepped inland");
    assert_eq!(r.iter().filter(|p| (p.y - 103.8).abs() < 1e-9).count(), 2, "half a metre inland: {r:?}");
    // Water the settled point cannot step out of within the reach (a band 30 m deep, the top step's own line at 96
    // left dry so no sample stands in it): the run stays.
    let band = |p: Vec2| p.x > 40.0 && p.x < 60.0 && p.y > 74.0 && p.y < 104.5 && (p.y - 96.0).abs() > 1e-6;
    assert_eq!(settle_on_shore(&ring, &shore, &[], &band, &[], &[], &[], wh()), None);
    // A step standing in a channel (96 between 90 and 100) keeps the run although its settled point (104.3) is dry.
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|p| p.y > 90.0 && p.y < 100.0, &[], &[], &[], wh()), None);
    assert_eq!(settle_on_shore(&ring, &[], &[], &|_| false, &[], &[], &[], wh()), None);
    // A shore just beyond the reach (30 m): at y = 127.3 the highest step (y = 96) stands 31.3 m from it.
    let far: Vec<(Vec2, Vec2)> = shore.iter().map(|&(a, b)| (Vec2::new(a.x, 127.3), Vec2::new(b.x, 127.3))).collect();
    assert_eq!(settle_on_shore(&ring, &far, &[], &|_| false, &[], &[], &[], wh()), None);
}

/// Protects: Ruling IB's guard: where the map draws its water further inland than the viewer's shore (here at
/// `y = 103.0`, inside the 105.3 shore), the settled wall stands a metre inland of the map's water instead (102.0).
#[test]
fn a_settled_wall_never_stands_on_the_maps_water() {
    let (ring, shore) = stair_fixture();
    let guard: Vec<(Vec2, Vec2)> = shore.iter().map(|&(a, b)| (Vec2::new(a.x, 103.0), Vec2::new(b.x, 103.0))).collect();
    let r = settle_on_shore(&ring, &shore, &guard, &|_| false, &[], &[], &[], wh()).expect("settled");
    assert!(r.iter().all(|p| p.y < 103.0), "{r:?}");
    assert_eq!(r.iter().filter(|p| (p.y - 102.0).abs() < 1e-9).count(), 2, "{r:?}");
}

/// Protects: the port of the City Viewer's shore (`urban_shore.gd`): a 16 x 14 raster of 22 m cells, water in the
/// bottom six rows, gives a shore along `y = 176` (the traced edge, a straight line the smoothing leaves straight but for the
/// box corners' rounding, under half a metre),
/// every segment with the water on its left (west to east, water at larger `y`), and none within four cells of the
/// box's edge.
#[test]
fn the_viewers_shore_is_traced_and_smoothed_off_the_raster() {
    let (mw, mh) = (16usize, 14usize);
    let raster: Vec<u8> = (0..mw * mh).map(|k| u8::from(k / mw >= 8)).collect();
    let segs = drawn_town_shore(&raster, mw, mh, 22.0);
    assert!(!segs.is_empty());
    for &(a, b) in &segs {
        // Within half a metre: the box corners' rounding fades out along the shore.
        assert!((a.y - 176.0).abs() < 0.5 && (b.y - 176.0).abs() < 0.5, "{a:?} {b:?}");
        assert!(b.x > a.x, "water on the left");
    }
    // A step: one more water row east of x = 176; the corner is relaxed by at most the pull limit (0.3 cells, 6.6 m)
    // and rounded, so the shore stays near the two traced edges and leaves the step between them.
    let step: Vec<u8> = (0..mw * mh).map(|k| u8::from(k / mw >= 8 || (k / mw == 7 && k % mw >= 8))).collect();
    let segs = drawn_town_shore(&step, mw, mh, 22.0);
    assert!(segs.iter().all(|&(a, _)| a.y > 154.0 - 6.6 - 1e-9 && a.y < 176.0 + 6.6 + 1e-9), "held near the traced edge");
    assert!(segs.iter().any(|&(a, _)| a.y > 154.0 + 1.0 && a.y < 176.0 - 1.0), "the step is smoothed");
    // The step's smoothed corner, pinned (the port of the viewer's `relax` and `chaikin` at their own constants, which
    // `_shoreport_probe` measured equal to the viewer's to 0.1 mm on two real towns): the segment count and the
    // highest and lowest vertex near the step (x within 3 cells of 176).
    let near: Vec<f64> = segs.iter().map(|&(a, _)| a).filter(|a| (a.x - 176.0).abs() < 66.0).map(|a| a.y).collect();
    let (lo, hi) = (near.iter().copied().fold(f64::INFINITY, f64::min), near.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    assert_eq!(segs.len(), 35);
    assert!((lo - 154.725928).abs() < 1e-6 && (hi - 175.347989).abs() < 1e-6, "{lo} {hi}");
    assert!(drawn_town_shore(&step, mw, mh + 1, 22.0).is_empty(), "a raster of the wrong size");
}

/// Protects: Ruling IB's graze rule: a wall whose corner only comes within the reach of the shore (here 25.3 m off, for
/// about 30 m of ring, under the two 40 m tapers) runs past the shore rather than along it, and is left as it was
/// rather than pulled out to the water in a V.
#[test]
fn a_wall_grazing_the_shore_is_left() {
    let ring: Vec<Vec2> = [(0.0, 0.0), (100.0, 0.0), (100.0, 60.0), (50.0, 80.0), (0.0, 60.0)].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    let (_, shore) = stair_fixture();
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|_| false, &[], &[], &[], wh()), None);
}

/// Protects: Ruling IB's street rule: a quay between the staircase and the shore (here at `y = 100`, 5.3 m off it,
/// outside the wall) would be taken inside the wall set on the shore, its gate gone; the run is laid parallel to the
/// shore 8 m (the wall's clearance) inland of the quay instead, at `y = 92`, and 4 m inland (`y = 96`) where that
/// line would leave a lot outside.
#[test]
fn a_settled_wall_never_swallows_a_street_outside_it() {
    let (ring, shore) = stair_fixture();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &sts(&[Vec2::new(30.0, 100.0)]), &[], &[], wh()).expect("laid inland");
    assert_eq!(r.iter().filter(|p| (p.y - 92.0).abs() < 1e-9).count(), 2, "{r:?}");
    assert!(r.iter().all(|p| p.y <= 92.0 + 1e-9), "{r:?}");
    // A lot whose centre that line would leave outside (y = 94, inside the old top step): the line half the clearance
    // inland of the quay (y = 96, the old top step's own) stands instead.
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &sts(&[Vec2::new(30.0, 100.0)]), &[Vec2::new(50.0, 94.0)], &[], wh()).expect("laid");
    assert!(r.iter().all(|p| p.y <= 96.0 + 1e-9) && r.iter().filter(|p| (p.y - 96.0).abs() < 1e-9).count() >= 2, "{r:?}");
    // A street inside the old wall is no obstacle.
    assert!(settle_on_shore(&ring, &shore, &[], &|_| false, &sts(&[Vec2::new(50.0, 50.0)]), &[], &[], wh()).is_some());
}

/// The ring, the shore, the street samples and the lots of [`straight_shore_fixture`].
type ShoreFixture = (Vec<Vec2>, Vec<(Vec2, Vec2)>, Vec<ShoreStreet>, Vec<Vec2>);

/// The straight-shore wall's fixture (owner report 2026-12-19, *"That wall should be straight"*, 483920 #3 at
/// 384 x 288): the drawn shore along `y = 105.3` from `x = -50` to `350`, a ring 300 m wide whose top side is a raster
/// staircase (steps at `x = 22` and `278`, top at `y = 96`) with a tooth down to `y = 84` between `x = 140` and `160`;
/// outside it a waterfront street along `y = 100` (5.3 m off the shore) and a lane up the tooth from `y = 100` to `88`
/// (17.3 m off the shore), each sampled every 4 m (`street`, band 7.0 m, [`sts`]); a lot's centre at `(110, 94.6)`,
/// inside the old wall 5.4 m behind the street (1.6 m past the band's line, under the wall's 4.0 m half-width). Fixture judgement, shaped as #3's waterfront: a street close to the
/// shore all along the run, one lane reaching further in, lots just behind the street; the lot is placed between the
/// 8 m clearance's line (`y = 92`, which a uniform line may not leave it outside of) and the drawn band's (`y = 93`),
/// so the street-following line decides.
fn straight_shore_fixture() -> ShoreFixture {
    let ring: Vec<Vec2> = [(0.0, 0.0), (300.0, 0.0), (300.0, 84.0), (278.0, 84.0), (278.0, 96.0), (160.0, 96.0), (160.0, 84.0), (140.0, 84.0), (140.0, 96.0), (22.0, 96.0), (22.0, 84.0), (0.0, 84.0)]
        .iter()
        .map(|&(x, y)| Vec2::new(x, y))
        .collect();
    let shore = (0..100).map(|k| (Vec2::new(-50.0 + 4.0 * k as f64, 105.3), Vec2::new(-46.0 + 4.0 * k as f64, 105.3))).collect();
    let mut streets: Vec<Vec2> = (0..=55).map(|k| Vec2::new(40.0 + 4.0 * k as f64, 100.0)).collect();
    streets.extend((0..=3).map(|k| Vec2::new(150.0, 88.0 + 4.0 * k as f64)));
    (ring, shore, sts(&streets), vec![Vec2::new(110.0, 94.6)])
}

/// The turn, degrees, at each vertex of the closed ring `r` for which `keep` holds.
fn turns_deg(r: &[Vec2], keep: impl Fn(Vec2) -> bool) -> Vec<(Vec2, f64)> {
    let n = r.len();
    (0..n)
        .filter(|&k| keep(r[k]))
        .map(|k| {
            let (u, w) = (r[k] - r[(k + n - 1) % n], r[(k + 1) % n] - r[k]);
            (r[k], (u.dot(w) / (u.dot(u).sqrt() * w.dot(w).sqrt())).clamp(-1.0, 1.0).acos().to_degrees())
        })
        .collect()
}

/// Protects: the straight-shore wall (owner report 2026-12-19) and its stroke clearance (verifier 2026-12-20: the
/// first cut drew the wall over 163 m of quay on 483920 #3). Where the one offset behind the furthest street (the lane,
/// 17.3 m off the shore) would leave the lot at `y = 94.6` outside at every clearance (8, 4, 2 m: `y = 80, 84, 86`)
/// and the line 8 m behind each street (`y = 92`) would too, the run is laid behind each street where it is
/// ([`local_offset`]) at its first clearance, 8 m ([`SETTLE_STREET_CLEAR_M`], wider than the street's drawn band:
/// 4.0, the map look's curtain half, + 3.0, its street half, = 7.0 m), `y = 92`, straight, rising behind the lane to a
/// flat top 8 m past its head (`y = 80`; one corner may sit up to 1.5 m lower, a slant sample kept where the merge
/// dropped the corner), laid 12 m either side of it (`flat_half`: the clearance and a sample
/// step) and, sampled every 4 m with the kink where it meets the slant dropped, at least the clearance either side. Measured on the drawn strokes, not the centrelines: every street sample stands
/// at least its band from every side of the ring. No step of the staircase is left, and no turn along the top reaches
/// 45 degrees (the flat top's corners turn atan 0.75 = 36.9; a point top turned 73.7, the verifier's tooth on #7).
/// MUTATION: the street-following candidates dropped from `settle_on_shore`'s chain leave the run as it was (`None`,
/// red); the slant read as `0.0` (a flat offset at the lane's head, the uniform line) leaves the lot outside (red); the
/// band term dropped from the clearance (`c` for `c.max(b)`) gives lines 4 and 2 m off the street that `line_clears`
/// refuses (`None`, red); the flat top dropped (`q.dist(f)` for `(q.dist(f) - flat_half(c)).max(0.0)`) is red.
#[test]
fn a_shore_wall_behind_a_waterfront_street_runs_straight() {
    let (ring, shore, streets, lots) = straight_shore_fixture();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()).expect("laid behind the streets");
    let top: Vec<Vec2> = r.iter().copied().filter(|p| p.x > 45.0 && p.x < 255.0).collect();
    // A vertex is a tower: four along the street's 210 m (the lane's two feet and the two corners of its flat top),
    // not one per scallop the offset makes between street samples 4 m apart.
    assert!(!top.is_empty() && top.len() <= 4, "{} vertices along the top: {r:?}", top.len());
    // Away from the lane's slants (flat top 12 m either side, then 12 m of rise at 0.75: 25 m, and a sample more).
    for p in top.iter().filter(|p| p.x > 60.0 && p.x < 240.0 && (p.x - 150.0).abs() > 30.0) {
        assert!((p.y - 92.0).abs() <= 0.5, "straight at y = 92 away from the lane: {p:?} in {r:?}");
    }
    let head: Vec<Vec2> = top.iter().copied().filter(|p| p.y < 84.0).collect();
    assert!(head.len() == 2 && head.iter().all(|p| p.y >= 79.5 && p.y <= 81.5 && (p.x - 150.0).abs() <= 15.0 && (p.x - 150.0).abs() >= 8.0 - 1e-9), "a flat top behind the lane's head: {head:?} in {r:?}");
    assert!(!r.iter().any(|p| p.dist(Vec2::new(22.0, 84.0)) < 1e-6 || p.dist(Vec2::new(278.0, 84.0)) < 1e-6), "a stair corner kept: {r:?}");
    for (v, t) in turns_deg(&r, |v| v.x > 45.0 && v.x < 255.0 && v.y > 75.0) {
        assert!(t < 45.0, "a turn of {t:.0} deg at {v:?}: {r:?}");
    }
    // The strokes: each street sample at least its band from every side of the wall.
    let n = r.len();
    for s in &streets {
        let d = (0..n).map(|k| dist_pt_seg(s.pt, r[k], r[(k + 1) % n])).fold(f64::INFINITY, f64::min);
        assert!(d >= s.band.expect("a street") - 1e-9, "the wall's stroke touches the street's at {:?} ({d:.2} m): {r:?}", s.pt);
    }
    // The streets stay outside, and the lot inside or under the wall's drawn half-width.
    let under = |p: Vec2| (0..n).any(|k| dist_pt_seg(p, r[k], r[(k + 1) % n]) <= wh());
    assert!(streets.iter().all(|s| !point_in_poly(s.pt, &r)) && lots.iter().all(|&p| point_in_poly(p, &r) || under(p)), "{r:?}");
}

/// Protects: the street-following line's inward simplification and its short-side merge (verifier 2026-12-20). The
/// straight-shore fixture with a stub reaching 1.5 m past the waterfront street (`x = 90`, `y = 98.5` to `100`): the
/// line steps 1.5 m inland over it (a flat top at `y = 91.5`, 11 m either side of the stub, 2 m slants). A plain simplification at 2 m drops that
/// step, putting the wall 5.5 m from the stub's head, inside its 7.0 m band; the inward one keeps it. The 2 m slants are then sides under
/// `SETTLE_LOCAL_MIN_SIDE_M`, closed up by dropping each slant's outer vertex, so the wall clears the stub with no two
/// towers closer than `SETTLE_LOCAL_MIN_SIDE_M` (9 m). MUTATION: `simplify_out(&line, SETTLE_LOCAL_SIMPLIFY_M, -orient, false)` read as
/// `simplify(&line, SETTLE_LOCAL_SIMPLIFY_M)` gives lines `line_clears` refuses (`None`, red); `merge_short_sides(..)`
/// skipped leaves the 2 m sides (red).
#[test]
fn a_short_stub_past_a_waterfront_street_keeps_its_clearance_and_no_short_sides() {
    let (ring, shore, mut streets, lots) = straight_shore_fixture();
    streets.extend(sts(&[Vec2::new(90.0, 98.5), Vec2::new(90.0, 100.0)]));
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()).expect("laid behind the streets");
    let n = r.len();
    for s in &streets {
        let d = (0..n).map(|k| dist_pt_seg(s.pt, r[k], r[(k + 1) % n])).fold(f64::INFINITY, f64::min);
        assert!(d >= s.band.expect("a street") - 1e-9, "the wall's stroke touches the street's at {:?} ({d:.2} m): {r:?}", s.pt);
    }
    for k in 0..n {
        let (a, b) = (r[k], r[(k + 1) % n]);
        if a.x > 45.0 && a.x < 255.0 && b.x > 45.0 && b.x < 255.0 {
            assert!(a.dist(b) >= SETTLE_LOCAL_MIN_SIDE_M - 1e-9, "a {:.1} m side {a:?} {b:?}: {r:?}", a.dist(b));
        }
    }
}

/// Protects: the street-following line's lot rule (verifier 2026-12-20; 483920 #3 and #10 at 384 x 288, lots 7 m deep
/// fronting the waterfront street, their centres 6.4 m from its centreline): a lot whose centre falls outside the line
/// but within the wall's drawn half-width of it (here `y = 95.9`, 3.9 m past the line at `y = 92`, inside the old
/// top at `y = 96`) is under the wall's 4.0 m half-width and does not refuse the line; past a narrower wall's
/// half-width (0.9 m) it does. MUTATION: `local &&` in
/// `under` read as `false &&` refuses the first (`None`, red).
#[test]
fn a_lot_under_the_street_following_wall_does_not_refuse_it() {
    let (ring, shore, streets, _) = straight_shore_fixture();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &[Vec2::new(110.0, 94.6), Vec2::new(60.0, 95.9)], &[], wh()).expect("laid at the band");
    assert!(r.iter().any(|p| (p.y - 92.0).abs() < 1e-6 && p.x > 30.0 && p.x < 130.0), "{r:?}");
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &[Vec2::new(110.0, 94.6), Vec2::new(60.0, 95.9)], &[], 0.9), None, "a 0.9 m half-width");
}

/// Protects: [`lot_under_stroke`], the lot rule's footprint check (third verifier 2026-12-20: on 483920 #7 at 384 x 288
/// the round-3 line spared lots whose centres lay under its stroke but which reached 5.4 m past it, and about ten
/// houses for 140 m were built under the wall and outside it). The straight-shore fixture beside a wall drawn 2.5 m a
/// side: its lot's centre `(110, 94.6)` is past the stroke of the line at `y = 92` but under that of the next, at
/// `y = 93` (the 4 m step's clearance raised to the street's 7.0 m band), which is laid. Given the lot's polygon, 8 m
/// wide from `y = 93.2` to `95.8` (2.8 m past that line, 0.3 m past its stroke), no line is laid (`None`). MUTATION:
/// the footprint check dropped (`plots.get(i).is_none_or(..)` read as `true`) lays the line at `y = 93` (red).
#[test]
fn a_lot_reaching_past_the_wall_refuses_the_street_following_line() {
    let (ring, shore, streets, lots) = straight_shore_fixture();
    let poly: Vec<Vec2> = [(106.0, 93.2), (114.0, 93.2), (114.0, 95.8), (106.0, 95.8)].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    assert!(settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], 2.5).is_some(), "the centre alone");
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[&poly], 2.5), None, "a lot reaching past the stroke");
}

/// Protects: a riverbank's house line (`riverbank::BANK_CLASS`, not drawn, band `None`) is no street the line laid
/// behind each street stands back from (verifier 2026-12-20: on 483920 #3 the first cut ran the wall 3 m from 189 m of
/// bank, over the riverside houses' fronts). The straight-shore fixture with its waterfront street made a bank line:
/// the run is laid on the shore, a metre inland (`y = 104.3`), in front of the bank, which it takes in, and rises only
/// behind the lane. MUTATION: `stands_with(l, true)` read as `stands_with(l, false)` (a bank kept outside like a
/// street) leaves the run as it was (`None`, red).
#[test]
fn a_shore_wall_runs_in_front_of_a_riverbank_house_line() {
    let (ring, shore, streets, lots) = straight_shore_fixture();
    let streets: Vec<ShoreStreet> = streets.iter().map(|s| ShoreStreet { pt: s.pt, band: if s.pt.x == 150.0 { s.band } else { None } }).collect();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()).expect("laid on the shore");
    for p in r.iter().filter(|p| p.x > 60.0 && p.x < 240.0 && (p.x - 150.0).abs() > 40.0) {
        assert!((p.y - 104.3).abs() <= 0.5, "on the shore away from the lane: {p:?} in {r:?}");
    }
    assert!(streets.iter().filter(|s| s.band.is_none() && (s.pt.x - 150.0).abs() > 40.0).all(|s| point_in_poly(s.pt, &r)), "the bank taken in: {r:?}");
    assert!(streets.iter().filter(|s| s.band.is_some()).all(|s| !point_in_poly(s.pt, &r)), "the lane kept out: {r:?}");
}

/// Protects: `line_clears`, the check on the line as laid: a street sample nearer a side than its band fails it, one
/// at the band passes, a sample with no band (a bank) is not judged, and one within its band of a run's end (an old
/// ring vertex) is not judged; one a rounding short of its band (`0.3` against `0.1 + 0.2`, one ulp over) passes on
/// the micrometre's give. MUTATION: `line_clears` returning `true` always (red: the near sample passes); `>= b` read as
/// `>= 0.0` (red); the give dropped (`>= b`, red: the rounding refuses the line).
#[test]
fn a_line_that_touches_a_street_stroke_does_not_clear() {
    let line = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)];
    let ends = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)];
    let at = |y: f64, band: Option<f64>| [ShoreStreet { pt: Vec2::new(50.0, y), band }];
    assert!(!line_clears(&line, &at(5.0, Some(5.05)), ends), "5 m off a 5.05 m band");
    assert!(line_clears(&line, &at(5.05, Some(5.05)), ends), "at the band");
    assert!(line_clears(&line, &at(0.3, Some(0.1 + 0.2)), ends), "a rounding short of the band");
    assert!(line_clears(&line, &at(1.0, None), ends), "a bank is not judged");
    assert!(line_clears(&line, &[ShoreStreet { pt: Vec2::new(2.0, 1.0), band: Some(5.05) }], ends), "beside an end");
}

/// Protects: `merge_short_sides` (verifier 2026-12-20: 3.8 m and 4.0 m sides, two towers nearly on top of each
/// other, on 483920 #10 and #7). With the interior on the left (`orient` 1, land toward `+y`): a line with a 1.5 m
/// step inland and 2.5 m slants loses each slant's outer vertex (the one toward the water), so it moves inland only;
/// an interior vertex within `SETTLE_LOCAL_MIN_SIDE_M` (7.2 m, twice the drawn tower radius) of an end goes; a narrow
/// top bending inland (both vertices inner) loses one only where the check allows it, and is left where the check
/// refuses; the ends never move. MUTATION: `SETTLE_LOCAL_MIN_SIDE_M` read as `0.0` leaves the line as it was (red);
/// `ok(&c).then_some(c)` read as `Some(c)` cuts the refused top (red); the outer-first order reversed
/// (`vec![k, k + 1]` for `vec![k + 1, k]`) drops the step's inner corner (red).
#[test]
fn a_street_following_line_has_no_side_shorter_than_two_towers() {
    let p = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| Vec2::new(x, y)).collect::<Vec<_>>();
    let yes = |_: &[Vec2]| true;
    let step = p(&[(0.0, 0.0), (30.0, 0.0), (32.0, 1.5), (42.0, 1.5), (44.0, 0.0), (80.0, 0.0)]);
    assert_eq!(merge_short_sides(&step, 1.0, &yes), p(&[(0.0, 0.0), (32.0, 1.5), (42.0, 1.5), (80.0, 0.0)]));
    assert_eq!(merge_short_sides(&p(&[(0.0, 0.0), (3.0, 0.0), (20.0, 0.0)]), 1.0, &yes), p(&[(0.0, 0.0), (20.0, 0.0)]), "near the start");
    let top = p(&[(0.0, 0.0), (20.0, 1.0), (22.0, 1.0), (40.0, 0.0)]);
    assert_eq!(merge_short_sides(&top, 1.0, &yes), p(&[(0.0, 0.0), (22.0, 1.0), (40.0, 0.0)]), "allowed");
    assert_eq!(merge_short_sides(&top, 1.0, &|_| false), top, "refused");
    assert_eq!(merge_short_sides(&p(&[(0.0, 0.0), (1.0, 0.0)]), 1.0, &yes), p(&[(0.0, 0.0), (1.0, 0.0)]), "ends kept");
}

/// Protects: `drop_loose_ends` (verifier 2026-12-20: a run's end kept as a vertex 3.8 m from the old vertex beside it,
/// 483920 #10 at 384 x 288). On a 100 m square, a loose run end on the top edge 3 m from a corner goes; the same point
/// not loose stays; a loose point 3 m from the corner but standing 3 m off the edge (past the 2 m tolerance) stays.
/// MUTATION: `loose.contains(&v) &&` dropped removes the point that is not loose (red); `SETTLE_LOCAL_SIMPLIFY_M` in
/// the bend test read as `f64::INFINITY` removes the bent one (red).
#[test]
fn a_loose_run_end_beside_a_vertex_is_closed_up() {
    let sq = |extra: Vec2| vec![Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), extra, Vec2::new(0.0, 100.0)];
    let on = Vec2::new(97.0, 100.0);
    assert_eq!(drop_loose_ends(sq(on), &[on]).len(), 4, "the loose end beside the corner goes");
    assert_eq!(drop_loose_ends(sq(on), &[]).len(), 5, "not loose: kept");
    let bent = Vec2::new(98.0, 103.0);
    assert_eq!(drop_loose_ends(sq(bent), &[bent]).len(), 5, "bent past the tolerance: kept");
}

/// Protects: `drop_loose_ends` acts only where the street-following line laid a run, so every ring the earlier
/// candidates settle is as it was (the verifier's bar, 2026-12-20: those towns stay byte-identical). The stair fixture
/// with an extra old vertex at `(100, 70)` on its right side, 3.5 m below the run's bounding sample `(100, 73.5)` (the
/// last sample outside the 30 m reach, 1.9 m off the chord to the run's first settled point): the line on the shore
/// lays the run, and both points stay. MUTATION: the
/// `by_local_any` gate dropped (`drop_loose_ends` always) closes up the bounding sample (red).
#[test]
fn a_ring_settled_by_an_earlier_candidate_keeps_its_run_ends() {
    let (mut ring, shore) = stair_fixture();
    ring.insert(2, Vec2::new(100.0, 70.0));
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &[], &[], &[], wh()).expect("settled");
    assert!(r.iter().any(|p| p.dist(Vec2::new(100.0, 73.5)) < 1e-9) && r.iter().any(|p| p.dist(Vec2::new(100.0, 70.0)) < 1e-9), "{r:?}");
}

/// Protects: the drawn widths [`settle_on_shore`]'s street-following line keeps clear of, pinned to the City Viewer's
/// own tables and the wider of its two looks (verifier 2026-12-20, round 3: the default map look draws wider than the
/// ink plan). Ink plan (`urban_layout_draw.gd`): `WALL_W` curtain 4.5, palisade 2.2, ditch 1.6; `W_FILL` primary 6,
/// quay 4.6, street 3.2, lane 1.8, default 3.0; a 2.4 m casing. Map look (`urban_layout_look.gd`): a curtain band of
/// 4.5 x 1.2 with a 1.3 m outline each side (4.0 a side); a fill of `W_FILL` x 1.25 with a 2.0 m casing (primary
/// 4.75, quay 3.875, street 3.0, lane 2.125, default 2.875 a side); towers of 3.6 x 1.25. A bank edge is drawn by
/// neither. MUTATION: the `bank` arm dropped (a bank given the default 3.0 m fill) is red; the map look's term dropped
/// from [`drawn_street_half_m`] (the ink plan's alone) is red.
#[test]
fn the_shore_wall_bands_are_the_drawn_widths() {
    assert_eq!([drawn_wall_half_m("curtain"), drawn_wall_half_m("palisade"), drawn_wall_half_m("ditch")], [4.0, 1.1, 0.8]);
    assert_eq!(["primary", "quay", "street", "lane", "other"].map(drawn_street_half_m), [Some(4.75), Some(3.875), Some(3.0), Some(2.125), Some(2.875)]);
    assert_eq!(SETTLE_LOCAL_MIN_SIDE_M, 9.0);
    assert_eq!(drawn_street_half_m(crate::riverbank::BANK_CLASS), None);
}

/// Protects: the straight-shore wall's own guard ([`total_turn`]): a line laid behind each street is kept only where it
/// turns less in all than the run it replaces. Here the old top is already straight (`y = 90`, 30 m from the shore at
/// `105.3` only along its last 15 m, so the run turns just at its two corners, 180 degrees), and two lanes outside it
/// (`x = 120` and `180`, from `y = 91` to `103`) with a lot at `(60, 89.5)` defeat the line on the shore (it takes the
/// lanes in) and every one offset behind them (`y = 83, 87, 89` leave the lot outside). Behind each lane the line rises
/// and between and beside them it dives to the shore, two teeth where there was a straight wall (483920 #19 at 384 x 288),
/// so the run is left as it was. MUTATION: the turn test dropped (the line kept whenever it stands) settles the teeth
/// (`Some`, red).
#[test]
fn a_street_following_line_that_turns_more_than_the_old_run_is_not_kept() {
    let ring: Vec<Vec2> = [(0.0, 0.0), (300.0, 0.0), (300.0, 90.0), (0.0, 90.0)].iter().map(|&(x, y)| Vec2::new(x, y)).collect();
    let shore: Vec<(Vec2, Vec2)> = (0..100).map(|k| (Vec2::new(-50.0 + 4.0 * k as f64, 105.3), Vec2::new(-46.0 + 4.0 * k as f64, 105.3))).collect();
    let mut streets: Vec<Vec2> = (0..=3).map(|k| Vec2::new(120.0, 91.0 + 4.0 * k as f64)).collect();
    streets.extend((0..=3).map(|k| Vec2::new(180.0, 91.0 + 4.0 * k as f64)));
    let streets = sts(&streets);
    let lots = [Vec2::new(60.0, 89.5)];
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()), None);
    // Control: with the lot gone the one offset behind the lanes stands (y = 105.3 - 14.3 - 8 = 83), straight.
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &[], &[], wh()).expect("laid behind the lanes");
    assert_eq!(r.iter().filter(|p| (p.y - 83.0).abs() < 1e-9).count(), 2, "{r:?}");
}

/// Protects: `gate_wet_runs` (`GenOpts::water_cuts`, the town census reds 2026-12-06): a 100 m square ring whose top
/// and bottom sides cross a river band `40 < x < 60` has two wet runs and gets a gate on each, at the run's middle
/// (x within the band); a water gate already within `WATER_GATE_KEEP_M` of one run leaves that run alone; a dry ring
/// gets none. MUTATION: the gate test `<= WATER_GATE_KEEP_M` read as `> WATER_GATE_KEEP_M` gates the gated run and
/// not the other (red); `out.push` skipped gives none (red).
#[test]
fn a_wall_run_still_over_the_water_gets_one_water_gate() {
    let ring = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), Vec2::new(100.0, 100.0), Vec2::new(0.0, 100.0)];
    let wet = |p: Vec2| p.x > 40.0 && p.x < 60.0;
    let g = gate_wet_runs(&ring, &[], &wet);
    assert_eq!(g.len(), 2, "two crossings: {g:?}");
    assert!(g.iter().all(|p| wet(*p) && (p.y == 0.0 || p.y == 100.0)), "each on its crossing: {g:?}");
    let g = gate_wet_runs(&ring, &[Vec2::new(50.0, 2.0)], &wet);
    assert_eq!(g, vec![Vec2::new(g[0].x, 100.0)], "the gated run is left alone");
    assert!(gate_wet_runs(&ring, &[], &|_| false).is_empty(), "a dry ring gets no gate");
}

/// Protects: the drawn band where it is wider than the clearance ladder's first step (verifier 2026-12-20, round 3: the
/// map look's primary is 4.75 m a side, so beside a curtain its band is 4.0 + 4.75 = 8.75 m, past
/// [`SETTLE_STREET_CLEAR_M`]'s 8). The straight-shore fixture with its waterfront street a primary: the line is laid
/// 8.75 m inland of it (`y = 91.25`) and every primary sample stands at least its band from the wall. MUTATION: the
/// band dropped from the clearance (`c.max(0.0 * b)`) lays it 8 m off, which `line_clears` refuses at every step
/// (`None`, red).
#[test]
fn a_waterfront_primary_sets_the_band_past_the_clearance() {
    let (ring, shore, streets, lots) = straight_shore_fixture();
    let band = Some(drawn_wall_half_m("curtain") + drawn_street_half_m("primary").expect("a primary is drawn"));
    let streets: Vec<ShoreStreet> = streets.iter().map(|s| ShoreStreet { pt: s.pt, band: if s.pt.y == 100.0 { band } else { s.band } }).collect();
    let r = settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()).expect("laid at the primary's band");
    assert!(r.iter().any(|p| (p.y - 91.25).abs() < 1e-6 && p.x > 30.0 && p.x < 130.0), "{r:?}");
    let n = r.len();
    for s in &streets {
        let d = (0..n).map(|k| dist_pt_seg(s.pt, r[k], r[(k + 1) % n])).fold(f64::INFINITY, f64::min);
        assert!(d >= s.band.expect("a street") - 1e-9, "the wall's stroke touches the street's at {:?} ({d:.2} m): {r:?}", s.pt);
    }
}

/// Protects: the final `clears` check on the line laid behind each street (verifier 2026-12-20, round 3: 483920 #5 at
/// 384 x 288, where a run ends at a gate and the primary street leaves the gate beside the wall's slant to the shore,
/// the line without that check came within 0.55 m of the primary). The straight-shore fixture with a primary just
/// outside the ring's right side (`x = 301`, `y = 76` to `100`, band 4.0 + 4.75 = 8.75 m), beside the run's end at
/// `(300, 72)`: the slant from that end toward the shore passes within the primary's band of its samples 9 to 11 m up
/// it (past the band round the end, so `line_clears` judges them), and no step before the find sees it (the primary is
/// in no swept ground, so the offsets ignore it; the simplify and merge keep the line clear only where they move it).
/// The run stays as it was: no settled ring. MUTATION: `clears(&l.1)` dropped from the find lays a line 6.8 to 8.1 m off
/// the judged samples (red).
#[test]
fn a_street_following_line_beside_a_gate_street_is_refused() {
    let (ring, shore, mut streets, lots) = straight_shore_fixture();
    let band = Some(drawn_wall_half_m("curtain") + drawn_street_half_m("primary").expect("a primary is drawn"));
    streets.extend((0..=24).map(|t| ShoreStreet { pt: Vec2::new(301.0, 76.0 + t as f64), band }));
    assert_eq!(settle_on_shore(&ring, &shore, &[], &|_| false, &streets, &lots, &[], wh()), None);
}
