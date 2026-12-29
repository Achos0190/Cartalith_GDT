//! The drawn curve of a way and of a river: the traced or smoothed points of a run, sampled finely enough that no chord shows.
//!
//! One place for both, because the map, its pick test, the bank sites and the censuses must all mean the same line. The
//! `Packed*` wrapper for the shell is `lib.rs`'s `way_render_geometry`.
//!
//! **Must never** be read by anything that decides about the world: it is the picture of a road, not the road.

/// Grid cells between successive points of the road polyline `get_roads()`
/// hands the renderer — see that function's doc comment for why the way's
/// own 3-cell sampling is too coarse here.
///
/// 0.25 cells, not "as fine as possible": at `ViewportHost.ZOOM_MAX` on a
/// 384-cell grid one cell is ~29 screen px, so this is a ~7 px chord at the
/// deepest zoom the camera reaches and sub-pixel at every zoom below it —
/// the point at which a finer step buys nothing visible. It costs ~11x the
/// points (a measured 51-way, 384x288 world goes from ~1.0k to ~11k across
/// the whole network), which `map_overlay.gd` walks once per *redraw*, not
/// per frame: `ViewportHost.refresh()` pushes `get_roads()` into
/// `set_civ_data` and the overlay caches it.
const WAY_RENDER_STEP_CELLS: f64 = 0.25;

/// One way's drawable geometry: its Catmull-Rom curve re-sampled at
/// [`WAY_RENDER_STEP_CELLS`], with `brks` remapped onto the new indices.
///
/// Each run between breaks is re-sampled on its own, exactly as
/// `_civSmoothPath` built it — splining across a break would draw a phantom
/// curve through the seam the break exists to lift the pen at. A run of
/// fewer than two points is passed through untouched (there is no curve to
/// refine, and `civ_catmull_rom_sample` returns such input unchanged
/// anyway).
///
/// This is the pure core, so the index arithmetic is testable without a
/// Godot runtime (the same reason `civ_timeline_tests` keeps `CivData` free
/// of `godot` types); `lib.rs`'s `way_render_geometry` is the thin `Packed*` wrapper
/// over it.
pub fn way_render_polyline(pts: &[(f64, f64)], brks: &[usize]) -> (Vec<(f64, f64)>, Vec<usize>) {
    let mut points: Vec<(f64, f64)> = Vec::new();
    let mut out_brks: Vec<usize> = Vec::new();
    let mut start = 0usize;
    for &cut in brks.iter().chain(std::iter::once(&pts.len())) {
        // Defensive on the engine's own indices: a `brks` entry outside the
        // point list, or out of order, must not panic across the gdext
        // boundary (`cartalith-rust-conventions`).
        let cut = cut.min(pts.len());
        if cut <= start {
            continue;
        }
        if !points.is_empty() {
            out_brks.push(points.len());
        }
        let run = &pts[start..cut];
        // `_civSmoothPath` rounds each spline sample to a whole cell, so
        // the list handed to us can repeat a point where the engine's own
        // input (`civ_rdp_simplify`'s output) never does. That used to come
        // back NaN; `civ_catmull_rom_sample` now collapses repeats itself,
        // which fixes it for roads, sea lanes and committed routes at once
        // -- see its doc comment for why that is parity-neutral.
        let curve = cartalith_civ::civ_catmull_rom_sample(run, WAY_RENDER_STEP_CELLS);
        // `civ_catmull_rom_sample` can still return fewer points than it was
        // given (an all-identical run collapses to nothing); keep the
        // original in that case rather than losing a stroke.
        let first = points.len();
        if curve.len() >= run.len() {
            points.extend_from_slice(&curve);
        } else {
            points.extend_from_slice(run);
        }
        // Re-assert the run's own endpoints. The spline passes through its
        // control points analytically, but evaluating it at `t == t1`/`t2`
        // lands ~1e-16 off, and `_civSmoothPath`'s v0.92 fix exists
        // precisely so a way's endpoint is the settlement's exact
        // coordinate. Below f32 resolution either way -- written so the
        // invariant is stated, not inferred.
        let last = points.len() - 1;
        points[first] = run[0];
        points[last] = run[run.len() - 1];
        start = cut;
    }
    (points, out_brks)
}

/// How far, in grid cells, [`river_render_polyline`] lets a river's drawn
/// curve leave its traced cell centres. A D8 trace is a staircase: splined
/// through every cell it stays a 0/45/90-degree zigzag at deep zoom (the
/// owner's 2026-09-22 "a bit more catmull rom smoothing"). Roads get the same
/// cure from `civ_smooth_path`'s `civ_rdp_simplify(.., 1.5)`; a river keeps
/// closer to its channel than a road to its route, so it takes less. Was
/// `0.75` until the owner's 2026-09-23 ruling that rivers should hew closer
/// to the traced channel and cut fewer corners on tight bends.
///
/// **`0.3` was tried first and rejected, by measurement, not preference.**
/// Cell centres are lattice points, so a cell's offset from a chord is an
/// integer over the chord's length: over every non-straight E/NE staircase up
/// to 16 steps the smallest possible worst offset is `1/sqrt(13)` = 0.277 (the
/// NE,E,NE family), the next 0.312, and the next, the 1:2 staircase, is
/// `1/sqrt(5)` = 0.447. At `0.3` almost nothing above the first family
/// flattens — measured turning angle went UP, 7.00°/cell (at 0.75) to
/// 14.63°/cell — a river reads as MORE wiggly, not smoother, on this port's
/// lattice, which the owner's own demo's grid/scale never surfaced. `0.5`
/// sits safely above every family up to and including the 1:2 staircase, so
/// it keeps real simplification while landing closer to the channel than
/// `0.75` — the middle ground the owner asked for once shown the tradeoff.
const RIVER_RDP_EPS_CELLS: f64 = 0.5;

/// A river run's drawn curve: [`way_render_polyline`] over the run after
/// `civ_rdp_simplify` drops the staircase's corners.
///
/// **Junctions are never simplified away.** A tributary's stroke ends exactly
/// on a cell of its trunk (or on a `river_draw_plan` bridge target), and the
/// trunk's spline passes exactly through that cell only while the cell is one
/// of the trunk's control points. So the run is cut at every point `pinned`
/// accepts, each piece is simplified on its own (RDP always keeps a piece's
/// two ends), and the pieces are joined -- the trunk keeps every cell another
/// drawn stroke ends on, and the confluence gap stays zero.
pub fn river_render_polyline(pts: &[(f64, f64)], pinned: impl Fn((f64, f64)) -> bool) -> Vec<(f64, f64)> {
    if pts.len() < 3 {
        return way_render_polyline(pts, &[]).0;
    }
    let mut ctrl = vec![pts[0]];
    let mut start = 0;
    for k in 1..pts.len() {
        if k == pts.len() - 1 || pinned(pts[k]) {
            ctrl.extend_from_slice(&cartalith_civ::civ_rdp_simplify(&pts[start..=k], RIVER_RDP_EPS_CELLS)[1..]);
            start = k;
        }
    }
    way_render_polyline(&ctrl, &[]).0
}

/// Tests for [`way_render_polyline`]: the densified, rounded polyline a way is drawn with,
/// including breaks, degenerate runs and the NaN case.
#[cfg(test)]
mod way_render_tests {
    use super::{WAY_RENDER_STEP_CELLS, way_render_polyline};

    /// Protects: a way is drawn denser than its control points (chords under twice
    /// `WAY_RENDER_STEP_CELLS`) while its endpoints stay exactly the way's own, so a road still
    /// meets its settlement pin.
    ///
    /// The point of the whole change: a way's drawn polyline is denser than
    /// its control points, and its chords are `WAY_RENDER_STEP_CELLS`-scale
    /// rather than the 3 cells `_civSmoothPath` sampled at.
    #[test]
    fn resamples_a_way_to_render_density() {
        // 4 control points, 3 cells apart, with a real corner in them.
        let pts = vec![(0.0, 0.0), (3.0, 0.0), (6.0, 1.0), (9.0, 4.0)];
        let (out, brks) = way_render_polyline(&pts, &[]);
        assert!(brks.is_empty(), "no breaks in, none out");
        assert!(out.len() > 4 * pts.len(), "expected render density, got {} points", out.len());
        for w in out.windows(2) {
            let d = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            assert!(d < WAY_RENDER_STEP_CELLS * 2.0, "chord {d} too long");
        }
        // Endpoints are the way's own, unmoved -- a road must still meet its
        // settlement pin exactly (`_civSmoothPath`'s own v0.92 fix).
        assert_eq!(out[0], pts[0]);
        let last = out[out.len() - 1];
        assert!((last.0 - 9.0).abs() < 1e-9 && (last.1 - 4.0).abs() < 1e-9, "{last:?}");
    }

    /// Protects: a river's D8 staircase corners are cut by the render curve, while a pinned cell (a
    /// tributary's stroke end) stays exactly on the curve, so the confluence gap is zero and the
    /// run endpoints are kept.
    ///
    /// A river's D8 staircase leaves its corner cells, but a pinned cell -- one
    /// a tributary's stroke ends on -- stays ON the curve, so the confluence
    /// gap is zero.
    #[test]
    fn river_curve_leaves_the_staircase_but_keeps_its_pins() {
        use super::river_render_polyline;
        // A 2:3 staircase, 22 cells: NE, E, NE, NE, E, NE, ... Every corner
        // cell sits 1/sqrt(13) = 0.277 cells off the chord -- the closest a
        // non-straight D8 staircase gets (`RIVER_RDP_EPS_CELLS`' doc), so the
        // one shape `0.3` still flattens. A 1:2 staircase (0.447) no longer is.
        let mut pts = vec![(0.5, 0.5)];
        for k in 0..21 {
            let (x, y) = pts[k];
            pts.push(if k % 3 == 1 { (x + 1.0, y) } else { (x + 1.0, y + 1.0) });
        }
        let near = |out: &[(f64, f64)], p: (f64, f64)| {
            out.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(f64::INFINITY, f64::min)
        };
        let free = river_render_polyline(&pts, |_| false);
        // Unpinned, the corner cells are cut: some traced cell is well off the
        // curve (splined through every cell, every one would be on it).
        assert!(pts.iter().any(|&p| near(&free, p) > 0.2), "still a staircase");
        let pin = pts[7]; // a corner cell the free curve cuts
        assert!(near(&free, pin) > 0.2, "fixture: pts[7] must be a cut corner");
        let pinned = river_render_polyline(&pts, |p| p == pin);
        assert!(near(&pinned, pin) < 1e-9, "pinned cell left the curve by {}", near(&pinned, pin));
        assert_eq!(pinned[0], pts[0]);
        assert_eq!(pinned[pinned.len() - 1], pts[pts.len() - 1]);
    }

    /// Protects: a break in a way survives the resample as exactly one break, each run keeps its
    /// own endpoints, and nothing is splined across the seam.
    ///
    /// A break must still separate the two runs it separated before, and the
    /// runs must not be splined across it.
    #[test]
    fn remaps_breaks_onto_the_resampled_list() {
        let pts = vec![
            (0.0, 0.0), (3.0, 0.0), (6.0, 0.0), // run A
            (60.0, 40.0), (63.0, 40.0), (66.0, 41.0), // run B, far away
        ];
        let (out, brks) = way_render_polyline(&pts, &[3]);
        assert_eq!(brks.len(), 1, "one break in, one out");
        let cut = brks[0];
        assert_eq!(out[0], (0.0, 0.0), "run A still starts at A's first point");
        assert_eq!(out[cut], (60.0, 40.0), "run B still starts at B's first point");
        // Nothing was drawn across the seam: the last point of run A is A's
        // own end, not an interpolation towards B.
        let a_end = out[cut - 1];
        assert!((a_end.0 - 6.0).abs() < 1e-9 && a_end.1.abs() < 1e-9, "{a_end:?}");
    }

    /// Protects: empty, one-point and out-of-range or out-of-order break inputs pass through
    /// without a panic, which would otherwise cross the gdext boundary.
    ///
    /// Degenerate inputs the engine can legitimately produce must pass
    /// through rather than panic across the gdext boundary.
    #[test]
    fn degenerate_inputs_survive() {
        assert_eq!(way_render_polyline(&[], &[]), (vec![], vec![]));
        assert_eq!(way_render_polyline(&[(1.0, 2.0)], &[]), (vec![(1.0, 2.0)], vec![]));
        // Out-of-range and out-of-order break indices.
        let pts = vec![(0.0, 0.0), (3.0, 0.0), (6.0, 0.0)];
        let (out, _) = way_render_polyline(&pts, &[99]);
        assert!(out.len() > 3);
        let (out2, _) = way_render_polyline(&pts, &[2, 1]);
        assert!(!out2.is_empty());
    }

    /// Protects: a two-point straight leg (the unreachable-leg fallback of `civ_dijkstra_path`)
    /// stays dead straight after densifying, every point on the chord within 1e-9.
    ///
    /// `civ_dijkstra_path`'s unreachable-leg fallback is a two-point
    /// straight line, and committed routes (`route_get`'s `render_points`)
    /// can carry one. Densifying it must leave it dead straight -- a
    /// two-point run's Catmull-Rom phantom endpoints are its own
    /// reflections, so the curve through them is the chord.
    #[test]
    fn a_two_point_straight_leg_stays_straight() {
        let pts = vec![(4.0, 4.0), (40.0, 31.0)];
        let (out, _) = way_render_polyline(&pts, &[]);
        assert!(out.len() > 100, "expected render density, got {}", out.len());
        assert_eq!(out[0], pts[0]);
        assert_eq!(out[out.len() - 1], pts[1]);
        // Cross product of (end - start) with (p - start): zero for every
        // point on the chord.
        let (dx, dy) = (pts[1].0 - pts[0].0, pts[1].1 - pts[0].1);
        for &(x, y) in &out {
            let cross = dx * (y - pts[0].1) - dy * (x - pts[0].0);
            assert!(cross.abs() < 1e-9, "point ({x}, {y}) is off the chord by {cross}");
        }
    }

    /// Protects: coincident control points in a rounded way (a stalled sample) never produce a NaN
    /// or infinite coordinate, including across a break seam, and the way's own endpoints survive.
    ///
    /// The bug the real sea lanes reported as `chord mean -nan`.
    /// `_civSmoothPath` rounds every spline sample to a whole cell, so a
    /// slow-moving stretch of a way emits the same cell twice -- and a
    /// coincident control-point pair used to make `civ_catmull_rom_sample`
    /// divide by a zero knot interval. Guarded in that function now, so
    /// roads, sea lanes and committed routes are all covered; this pins the
    /// boundary, since it is this boundary that produces such input.
    ///
    /// Checked across a `brks` seam too: a NaN anywhere in the flat point
    /// list is enough to ruin the whole `PackedVector2Array`.
    #[test]
    fn a_repeated_cell_in_a_rounded_way_does_not_produce_nan() {
        // Two runs, each with a stalled sample: at the head of the first,
        // in the middle of the second.
        let pts = vec![
            (4.0, 4.0),
            (4.0, 4.0),
            (12.0, 9.0),
            (20.0, 7.0),
            (40.0, 30.0),
            (48.0, 35.0),
            (48.0, 35.0),
            (56.0, 33.0),
            (64.0, 41.0),
        ];
        let (out, brks) = way_render_polyline(&pts, &[4]);
        assert_eq!(brks.len(), 1, "the seam must survive the re-sample");
        assert!(out.len() > 150, "expected render density, got {}", out.len());
        assert!(
            out.iter().all(|&(x, y)| x.is_finite() && y.is_finite()),
            "non-finite coordinate in the drawn polyline"
        );
        // Endpoints of both runs are still the way's own.
        assert_eq!(out[0], pts[0]);
        assert_eq!(out[brks[0] - 1], pts[3]);
        assert_eq!(out[brks[0]], pts[4]);
        assert_eq!(out[out.len() - 1], pts[8]);
    }

    /// Protects: a run that is one repeated cell keeps its points rather than being dropped or
    /// indexed past the end.
    ///
    /// A run that is nothing but one repeated cell has no curve to draw.
    /// `civ_catmull_rom_sample` returns nothing for it (as the reference
    /// already did), and the fallback must keep the stroke rather than
    /// silently dropping it or indexing past the end.
    #[test]
    fn a_fully_degenerate_run_keeps_its_points() {
        let pts = vec![(7.0, 7.0), (7.0, 7.0), (7.0, 7.0)];
        let (out, _) = way_render_polyline(&pts, &[]);
        assert_eq!(out, pts);
    }
}
