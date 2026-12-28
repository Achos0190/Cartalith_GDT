//! ET-D4 commit cost (2026-11-29): the router's two shortcuts move no result.
//!
//! `civ_dijkstra_path_guided` now builds the unguided grid once and routes each
//! leg with a search that stops at the target, a guided leg in its corridor's
//! window only (`tools::civ_route_leg`). Both are claimed exact. This census
//! routes every leg twice, through the new path and through
//! `civ_dijkstra_path_guided_whole_map` (the old body, kept as the oracle), and
//! asserts the two `DijkstraPath`s equal **to the bit** (points, breaks, km,
//! reachable), guided and unguided, on terrain built to reach the edge cases:
//! quantised heights (exact cost ties, so a heap pop-order change would show),
//! lakes the direct line crosses (paths that bulge out of the guide's own box),
//! a lake too wide for the corridor (legs that must relax), legs on all four map
//! edges and across the wrap seam, a routing grid at scale 1 and at 0.5 (a map
//! wider than `RW_CAP`), and full-width guides (the only windows that wrap).
//!
//! Every class of leg the census is for is counted and asserted non-empty, so a
//! fixture change that stops reaching one fails here instead of passing vacuously.
//! Mutants it catches (exact-literal runs, 2026-11-29, each turned it red): the
//! window built without the corridor half-width, and with half of it; the
//! full-width window searched without wrap; the trace dropping the window's
//! origin; the kernel stopping at the source, and stopping once the target is
//! first reached instead of popped. One survives and is equivalent: a narrow
//! window searched *with* wrap, because a narrow window's two outer columns are
//! the guide box's one-cell pad (impassable) or the grid edge, so a wrap step
//! inside it never joins two passable cells.

use cartalith_civ::tools::{self, DijkstraPath, RouteContext, RouteGuide, RouteMode, WayRef};
use cartalith_civ::way_class::WayClass;

/// A deterministic hash of `(x, y, seed)` in `[0, 1)`: the fixture's noise.
fn hash01(x: usize, y: usize, seed: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ seed;
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// One fixture world: field, water bodies and its size.
struct World {
    field: Vec<f32>,
    wb: Vec<u8>,
    gw: usize,
    gh: usize,
}

/// Land at height 0.5..0.9 from coarse value noise **quantised to 8 levels**
/// (so whole plateaus cost the same and exact ties are everywhere), with
/// circular lakes at `lakes` (cx, cy, r). Sea level is 0.42; lake cells sit below it.
fn world(gw: usize, gh: usize, seed: u64, lakes: &[(f64, f64, f64)]) -> World {
    let mut field = vec![0f32; gw * gh];
    let mut wb = vec![0u8; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let v = hash01(x / 6, y / 6, seed) * 0.7 + hash01(x, y, seed ^ 7) * 0.3;
            field[y * gw + x] = (0.5 + ((v * 8.0).floor() / 8.0) * 0.4) as f32;
            for &(cx, cy, r) in lakes {
                if (x as f64 - cx).hypot(y as f64 - cy) <= r {
                    field[y * gw + x] = 0.3;
                    wb[y * gw + x] = 1;
                }
            }
        }
    }
    World { field, wb, gw, gh }
}

/// The route-tool context over a generated world, with the given ways and x-wrap switch and nothing else set.
fn ctx<'a>(w: &'a World, ways: &'a [WayRef<'a>], world: bool) -> RouteContext<'a> {
    RouteContext {
        field: &w.field,
        water_bodies: &w.wb,
        biome: None,
        river_order: None,
        places: &[],
        ways,
        gw: w.gw,
        gh: w.gh,
        sea: 0.42,
        world, wrap_slope: world,
        map_width_km: w.gw as f64 * 4.0,
        corridors: None,
        flow: None,
        flow_thresh: 0.0,
    }
}

/// Bit-level equality of two router results (`f64 ==` would call `-0.0` and
/// `0.0` equal and every NaN different).
fn same(a: &DijkstraPath, b: &DijkstraPath) -> bool {
    let bits = |p: &DijkstraPath| p.pts.iter().map(|q| (q.0.to_bits(), q.1.to_bits())).collect::<Vec<_>>();
    bits(a) == bits(b) && a.brks == b.brks && a.km.to_bits() == b.km.to_bits() && a.reachable == b.reachable
}

/// Counts of each class of leg the census reached (all, guided and reachable, guided and blocked, bulging out of the guide box, on a map edge, full-width wrapped, half-scale grid, unguided), so a fixture that stops reaching a class fails instead of passing vacuously.
#[derive(Default, Debug)]
struct Tally {
    legs: usize,
    guided_ok: usize,
    guided_blocked: usize,
    bulged: usize,
    edge: usize,
    wrapped_full: usize,
    sc_half: usize,
    unguided: usize,
}

/// Routes one leg guided (by `guide_pts`, corridor `hw`, pull `pull`) and
/// unguided through both paths, panics on the first difference, and counts it.
#[allow(clippy::too_many_arguments)]
fn check(c: &RouteContext, mode: RouteMode, s: (f64, f64), e: (f64, f64), guide_pts: &[(f64, f64)], hw: f64, pull: f64, t: &mut Tally) {
    let g = RouteGuide { pts: guide_pts, half_width: hw, pull };
    let new = tools::civ_dijkstra_path_guided(c, s.0, s.1, e.0, e.1, mode, Some(&g));
    let old = tools::civ_dijkstra_path_guided_whole_map(c, s.0, s.1, e.0, e.1, mode, Some(&g));
    assert!(same(&new, &old), "guided leg {s:?}->{e:?} guide {guide_pts:?} hw {hw} world {} differs:\nnew {new:?}\nold {old:?}", c.world);
    let nu = tools::civ_dijkstra_path_guided(c, s.0, s.1, e.0, e.1, mode, None);
    let ou = tools::civ_dijkstra_path_guided_whole_map(c, s.0, s.1, e.0, e.1, mode, None);
    assert!(same(&nu, &ou), "unguided leg {s:?}->{e:?} world {} differs:\nnew {nu:?}\nold {ou:?}", c.world);
    t.legs += 1;
    t.unguided += 1;
    if old.reachable {
        t.guided_ok += 1;
        // A path point outside the guide's own box (no corridor): a window
        // built without the half-width would have cut this path.
        let (lx, hx) = guide_pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (ly, hy) = guide_pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        if old.pts.iter().any(|p| p.0 < lx - 1.5 || p.0 > hx + 1.5 || p.1 < ly - 1.5 || p.1 > hy + 1.5) {
            t.bulged += 1;
        }
    } else {
        t.guided_blocked += 1;
    }
    let (gw, gh) = (c.gw as f64, c.gh as f64);
    if [s, e].iter().any(|p| p.0 < 2.0 || p.1 < 2.0 || p.0 > gw - 3.0 || p.1 > gh - 3.0) {
        t.edge += 1;
    }
}

/// A drag of `n` waypoints from `a` to `b` with a sideways wobble, as the shell
/// feeds the router: each leg's guide is its own two-point section.
fn drag(a: (f64, f64), b: (f64, f64), n: usize, wob: f64, gw: usize, gh: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let t = k as f64 / (n - 1) as f64;
            let x = a.0 + (b.0 - a.0) * t;
            let y = a.1 + (b.1 - a.1) * t + wob * (t * 9.0).sin();
            (x.clamp(0.0, gw as f64 - 1.0), y.clamp(0.0, gh as f64 - 1.0))
        })
        .collect()
}

#[test]
fn windowed_early_stopping_legs_equal_the_whole_map_search() {
    // Protects: every guided and unguided leg the windowed, early-stopping router
    //   returns is the whole-map search's result to the bit, on every leg class
    //   listed in the module doc (each counted and required).
    let mut t = Tally::default();
    // (gw, gh, seed, lakes): two scale-1 worlds and one wider than RW_CAP.
    let specs: [(usize, usize, u64, Vec<(f64, f64, f64)>); 3] = [
        (96, 64, 11, vec![(40.0, 30.0, 5.0), (70.0, 12.0, 3.0), (20.0, 50.0, 14.0)]),
        (128, 48, 23, vec![(64.0, 24.0, 4.0), (5.0, 10.0, 3.5), (120.0, 40.0, 3.0)]),
        (2080, 40, 37, vec![(1040.0, 20.0, 6.0), (10.0, 20.0, 5.0)]),
    ];
    let road_pts: Vec<(f64, f64)> = (0..40).map(|k| (10.0 + k as f64 * 2.0, 20.0)).collect();
    let ways = [WayRef { pts: &road_pts, brks: &[], sea: false, hidden: false, class: WayClass::Road }];
    for (gw, gh, seed, lakes) in &specs {
        let w = world(*gw, *gh, *seed, lakes);
        let (gwf, ghf) = (*gw as f64, *gh as f64);
        for world_wrap in [false, true] {
            let c = ctx(&w, &ways, world_wrap);
            for mode in [RouteMode::Land, RouteMode::Mixed, RouteMode::Water] {
                let drags = [
                    // Across the middle, through the lakes.
                    drag((2.0, ghf * 0.45), (gwf - 3.0, ghf * 0.5), 24, 3.0, *gw, *gh),
                    // Along each edge.
                    drag((0.0, 0.0), (gwf - 1.0, 0.0), 16, 0.0, *gw, *gh),
                    drag((0.0, ghf - 1.0), (gwf - 1.0, ghf - 1.0), 16, 0.0, *gw, *gh),
                    drag((0.0, 0.0), (0.0, ghf - 1.0), 8, 0.0, *gw, *gh),
                    drag((gwf - 1.0, 0.0), (gwf - 1.0, ghf - 1.0), 8, 0.0, *gw, *gh),
                    // Short legs hugging the seam on both sides.
                    vec![(gwf - 4.0, ghf * 0.3), (gwf - 1.0, ghf * 0.35), (0.0, ghf * 0.4), (3.0, ghf * 0.45)],
                ];
                for d in &drags {
                    for k in 0..d.len() - 1 {
                        for &(hw, pull) in &[(3.0, 2.0), (1.0, 0.0), (8.0, 5.0)] {
                            check(&c, mode, d[k], d[k + 1], &d[k..k + 2], hw, pull, &mut t);
                            if *gw > 1024 {
                                t.sc_half += 1;
                            }
                        }
                    }
                }
                // Full-width guides: the window spans the map, and on a wrapped
                // world the best path between the two ends crosses the seam.
                let y = (ghf * 0.2).round();
                let full = [(1.0, y), (gwf - 2.0, y)];
                check(&c, mode, (1.0, y), (gwf - 2.0, y), &full, 3.0, 2.0, &mut t);
                check(&c, mode, (gwf - 2.0, y + 1.0), (1.0, y + 1.0), &[(gwf - 2.0, y + 1.0), (1.0, y + 1.0)], 2.0, 1.0, &mut t);
                if world_wrap && mode == RouteMode::Land {
                    let p = tools::civ_dijkstra_path_guided_whole_map(&c, 1.0, y, gwf - 2.0, y, mode, Some(&RouteGuide { pts: &full, half_width: 3.0, pull: 2.0 }));
                    if p.reachable && !p.brks.is_empty() {
                        t.wrapped_full += 1;
                    }
                }
            }
        }
    }
    eprintln!("route_leg_window census: {t:?}");
    assert!(t.legs > 1000, "{t:?}");
    assert!(t.guided_ok > 500, "{t:?}");
    assert!(t.guided_blocked > 20, "legs that must relax: {t:?}");
    assert!(t.bulged > 20, "paths leaving the guide's own box: {t:?}");
    assert!(t.edge > 200, "{t:?}");
    assert!(t.wrapped_full >= 2, "full-width guided paths that take the seam: {t:?}");
    assert!(t.sc_half > 200, "{t:?}");
}

#[test]
fn a_whole_drag_commits_the_same_way_as_leg_by_leg_whole_map_routing() {
    // Protects: the join's once-per-commit grid: a guided multi-leg commit equals
    //   the join rebuilt from whole-map legs (guided, relaxed to unguided when the
    //   corridor is blocked), points, breaks, km and both counts.
    let w = world(96, 64, 11, &[(40.0, 30.0, 5.0), (20.0, 50.0, 14.0)]);
    let c = ctx(&w, &[], false);
    let wps = drag((2.0, 30.0), (93.0, 34.0), 30, 6.0, 96, 64);
    let guides: Vec<RouteGuide> = wps.windows(2).map(|p| RouteGuide { pts: p, half_width: 2.0, pull: 2.0 }).collect();
    let (j, relaxed) = tools::civ_join_dijkstra_segs_guided(&c, &wps, RouteMode::Land, Some(&guides));
    // The join's own rules, over whole-map legs.
    let (mut pts, mut brks, mut km, mut unr, mut rel) = (Vec::<(f64, f64)>::new(), Vec::<usize>::new(), 0.0, 0usize, 0usize);
    for k in 0..wps.len() - 1 {
        let (s, e) = (wps[k], wps[k + 1]);
        let mut sm = tools::civ_dijkstra_path_guided_whole_map(&c, s.0, s.1, e.0, e.1, RouteMode::Land, Some(&guides[k]));
        if !sm.reachable {
            rel += 1;
            sm = tools::civ_dijkstra_path_guided_whole_map(&c, s.0, s.1, e.0, e.1, RouteMode::Land, None);
        }
        if !sm.reachable {
            unr += 1;
        }
        let mut seg = sm.pts.clone();
        let mut dropped = 0;
        if !pts.is_empty() && *pts.last().unwrap() == seg[0] {
            seg.remove(0);
            dropped = 1;
        } else if !pts.is_empty() {
            brks.push(pts.len());
        }
        let off = pts.len();
        for b in &sm.brks {
            let bb = off + b - dropped;
            if bb > 0 && bb < off + seg.len() {
                brks.push(bb);
            }
        }
        pts.extend_from_slice(&seg);
        km += sm.km;
    }
    assert!(rel > 0, "the fixture must relax at least one leg");
    assert_eq!(relaxed, rel);
    assert_eq!(j.unreachable_legs, unr);
    assert_eq!(j.brks, brks);
    assert_eq!(j.km.to_bits(), f64::to_bits(km));
    assert_eq!(j.pts, pts);
}
