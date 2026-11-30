//! RV-2 -- the drawn river stroke's geometry (`OUTSTANDING_WORK.md`, "RV-2,
//! RV-4, RV-5: smooth rivers and lakes at every zoom"). Owner, 2026-09-29:
//! rivers must always be smooth, never *"the pixilated depressions that are
//! either yes or no connected all the way to nonsensical partial lines."*
//!
//! `_riverzoom_probe.gd` measured three causes in the one drawn river, the
//! vector stroke drawn from `get_rivers(1)` (then by `map_overlay.gd` over the
//! finished map; since 2026-09-27 tiles rasterize it
//! ([`rasterize`]) and the base view textures it ([`rasterize_colour_field`],
//! `WorldGen::river_view_mesh`) -- so the
//! style preset reaches it -- owner: *"they're drawn on top of the style"*):
//!
//! 1. **A per-point lake mask cut strokes into pieces.** Every render point
//!    was tested against the lake raster on its own, so a spline that grazed a
//!    lake cell's corner, or a run through a bead of 1-3 cell lakes, fell apart
//!    into 3 or more pieces on 65-101 rivers per world (one into 29), and a
//!    piece of one point was dropped outright. [`stroke_pieces`] replaces it:
//!    a stroke is cut only where the **traced** run itself crosses water, once
//!    per crossing, and ends exactly on the shoreline.
//! 2. **Width was one number per run, read at the mouth.**
//!    `cartalith_hydrology::river_half_width_profile` now gives one per traced
//!    point; [`render_params`] carries it onto the curve and [`stroke_mesh`]
//!    draws it, tapering, as one triangle strip.
//! 3. **Headwaters were sub-pixel at fit zoom.** [`stroke_mesh`] never draws a
//!    stroke narrower than [`MIN_STROKE_PX`].
//!
//! Everything here is presentation: nothing reads or writes the height field,
//! the channel rasters or the traced runs, so no generation golden can move.
//! The raster half ([`rasterize`]) is reached only by the screen texture and
//! the deep-zoom tiles; `js_reference()`, every JS golden and every export
//! attach no river layer.

use godot::prelude::*;

use crate::render;
use crate::WorldGen;

/// The narrowest a river stroke is ever drawn, in **raster** pixels (the
/// screen texture's one pixel per cell, or a deep-zoom tile's own pixel; a
/// screen pixel when the overlay drew it). The
/// owner's bar for RV-2 ("headwaters never draw thinner than 1 px") restated,
/// not a tuning choice: below one pixel an antialiased stroke is drawn as a
/// fraction of a pixel's coverage, which a light headwater colour over land
/// turns into the dotted, on-off line the probe counted.
pub const MIN_STROKE_PX: f32 = 1.0;

/// The antialiasing fringe outside each edge of a stroke, in raster pixels:
/// the stroke is solid to its geometric edge and its alpha falls to zero over
/// this distance beyond it. One pixel is the width of the thing being
/// antialiased.
///
/// **Outside the edge, not centred on it -- chosen by looking, and the first
/// build was the other way.** A fringe centred on the edge keeps the drawn
/// coverage exactly equal to the stroke's width, which sounds right and read
/// wrong: a 1 px stroke became a 2 px tent peaking at full alpha only on its
/// centreline, so wherever the line fell between two pixel centres both got
/// half alpha, and at the opening view a dark-blue trunk read as a pale,
/// washed band (`_riverzoom_probe`, seed 483920, x1, before/after PNGs). A
/// solid core keeps every stroke at its colour; this is also how Godot's own
/// antialiased `draw_polyline`, which drew these rivers before, feathers.
pub const EDGE_FRINGE_PX: f32 = 1.0;

/// For each render point, its position along the traced run as a fractional
/// index into `pts` (`2.25` = a quarter of the way from `pts[2]` to `pts[3]`).
///
/// The render curve is a spline through an RDP-simplified subset of `pts`
/// (`river_render_polyline`), so there is no index correspondence to read
/// off. Each render point is projected onto the traced segments either side of
/// its nearest traced point, walking forward only -- both lists run head to
/// mouth -- and the result is clamped to never go backwards, so anything
/// interpolated along it (the width) keeps the traced run's ordering.
pub fn render_params(rp: &[(f64, f64)], pts: &[(f64, f64)]) -> Vec<f64> {
    let n = pts.len();
    if n == 0 {
        return vec![0.0; rp.len()];
    }
    let d2 = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2);
    // Projection of `p` onto segment `k..k+1`, as `(squared distance, u)`.
    let proj = |p: (f64, f64), k: usize| -> (f64, f64) {
        let (a, b) = (pts[k], pts[k + 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
        (d2(p, (a.0 + dx * t, a.1 + dy * t)), k as f64 + t)
    };
    let mut near = 0usize;
    let mut last = 0.0f64;
    rp.iter()
        .map(|&p| {
            while near + 1 < n && d2(pts[near + 1], p) <= d2(pts[near], p) {
                near += 1;
            }
            let mut best = (d2(p, pts[near]), near as f64);
            if near + 1 < n {
                let c = proj(p, near);
                if c.0 < best.0 {
                    best = c;
                }
            }
            if near > 0 {
                let c = proj(p, near - 1);
                if c.0 < best.0 {
                    best = c;
                }
            }
            last = last.max(best.1);
            last
        })
        .collect()
}

/// Linear interpolation of a per-traced-point value at fractional index `u`.
pub fn sample_at(v: &[f64], u: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let u = u.clamp(0.0, (v.len() - 1) as f64);
    let k = u.floor() as usize;
    if k + 1 >= v.len() {
        return v[v.len() - 1];
    }
    let t = u - k as f64;
    v[k] + (v[k + 1] - v[k]) * t
}

/// The point on `a -> b` where `wet` changes from false (at `a`) to true (at
/// `b`), by bisection -- exact to far below a pixel at any zoom this map has,
/// since `wet` is a per-cell test and so a step function along the segment.
/// Returns the fraction along `a -> b`. `wet(a)` must be false and `wet(b)`
/// true; if not, the caller has no crossing here and gets `1.0`.
pub fn crossing(a: (f64, f64), b: (f64, f64), wet: &impl Fn((f64, f64)) -> bool) -> f64 {
    if wet(a) || !wet(b) {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    // 40 halvings of a segment a quarter-cell long is 2e-13 cells.
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        if wet((a.0 + (b.0 - a.0) * m, a.1 + (b.1 - a.1) * m)) {
            hi = m;
        } else {
            lo = m;
        }
    }
    lo
}

/// Where a run that ends on dry land meets the water beside it.
///
/// A traced run stops at its last channel cell, whose centre is up to half a
/// cell inland of the shore, so its stroke stopped short of the sea or lake it
/// drains into -- a gap that grows with zoom. This is the point on the way
/// from that cell's centre to the water cell it drains into where the shore
/// is:
///
/// - the water cell is `recv` of the mouth when that is a water neighbour,
///   otherwise the water neighbour most nearly straight on from the run's last
///   step, strictly ahead (none behind or beside it: a river does not turn
///   back to reach the sea) -- `cartalith_hydrology::mouth_water_cell`, shared
///   with `river_draw_plan` so the plan walks on exactly the ends this refuses;
/// - on the **sea**, where the field crosses `sea_level` between the two cell
///   centres, linearly -- the coast the interpolated deep-zoom terrain draws;
/// - on a **lake**, the lake cell's edge, since a lake is drawn as whole cells
///   (RV-4 will give it a contour, and this will want to follow it).
///
/// `water` is the drawn classification (0 land, 1 ocean, 2 lake). `None` when
/// the mouth is itself water (the caller's shoreline cut handles it), when no
/// water touches it (an inland end), or when the arrays are short.
#[allow(clippy::too_many_arguments)]
pub fn coast_end(
    pts: &[(f64, f64)],
    water: &[u8],
    fld: &[f32],
    sea_level: f64,
    recv: Option<&[i32]>,
    w: usize,
    h: usize,
) -> Option<(f64, f64)> {
    let n = w * h;
    if n == 0 || water.len() < n || fld.len() < n {
        return None;
    }
    let last = *pts.last()?;
    let (mx, my) = ((last.0.floor().max(0.0) as usize).min(w - 1), (last.1.floor().max(0.0) as usize).min(h - 1));
    let m = my * w + mx;
    let centre = |c: usize| ((c % w) as f64 + 0.5, (c / w) as f64 + 0.5);
    // Which water cell: `cartalith_hydrology::mouth_water_cell`, the rule
    // `river_draw_plan` also reads to decide which ends it leaves to this
    // function (2026-10-12), so an end the plan does not walk on is always
    // one this carries to water. `None` there covers `m` itself being water.
    let nb = cartalith_hydrology::mouth_water_cell(pts, |c| water[c] != 0, recv, w, h)?;
    let (a, b) = (centre(m), centre(nb));
    let (fm, fb) = (fld[m] as f64, fld[nb] as f64);
    let t = if water[nb] == 1 && fb < sea_level && sea_level < fm {
        (fm - sea_level) / (fm - fb)
    } else {
        let wet = |p: (f64, f64)| {
            let c = (p.1.floor().max(0.0) as usize).min(h - 1) * w + (p.0.floor().max(0.0) as usize).min(w - 1);
            water[c] != 0
        };
        crossing(a, b, &wet)
    };
    Some((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t))
}

/// Settles each run's width profile against the run its stroke ends on:
/// `joins[i] = Some((j, k))` means run `i`'s stroke ends on point `k` of run
/// `j`. Two different things end that way, and they are treated differently:
///
/// - **`k > 0`, a confluence.** The tributary is capped at its trunk's width
///   there, so its end sits inside the trunk's stroke -- no tab of the
///   narrower river's colour spilling past the wider one's banks, which is
///   what two equal-width bands meeting looked like before
///   (`River::half_width_cells`' own history).
/// - **`k == 0`, a continuation.** The run ends on the *first* point of `j` --
///   a `river_draw_plan` bridge -- from a land pit, or from the end of a
///   downhill `extension` -- that lands on the head of the next run. (An
///   extension usually lands mid-run, `k > 0`, and is then a confluence.)
///   That is one river carrying on, not a tributary: capping would shrink a
///   trunk to a headwater's width. Instead `j` is raised to at least the
///   incoming run's end width, so the width keeps growing downstream across
///   the join.
///
/// Both keep a monotone profile monotone (a cap or a floor by a constant).
/// Raises settle first, to a fixed point along chains of continuations; then
/// caps, to a fixed point along every join -- a continuation included, so that
/// when the run carried on *into* is itself capped by the trunk it joins, the
/// incoming run is capped to match rather than stepping down at the bridge
/// (measured before this: 22 / 19 / 9 continuations per world narrowed there,
/// `_riverzoom_probe`). Doing both in one loop could oscillate on a run that is
/// both continued into and capped.
pub fn settle_join_widths(profiles: &mut [Option<Vec<f64>>], joins: &[Option<(usize, usize)>]) {
    let n = profiles.len().min(joins.len());
    let at = |profiles: &[Option<Vec<f64>>], j: usize, k: usize| -> Option<f64> {
        profiles.get(j)?.as_ref().and_then(|p| p.get(k.min(p.len().saturating_sub(1))).copied())
    };
    for raise in [true, false] {
        for _ in 0..n {
            let mut changed = false;
            for i in 0..n {
                let Some((j, k)) = joins[i] else { continue };
                // Raises run along continuations only; caps along every
                // edge, so a run bridged onto a head that its own trunk then
                // capped is capped with it, and the two still meet at one
                // width.
                if (raise && k != 0) || j == i {
                    continue;
                }
                if raise {
                    let Some(floor) = profiles[i].as_ref().and_then(|p| p.last().copied()) else { continue };
                    if let Some(p) = profiles[j].as_mut() {
                        for v in p.iter_mut().filter(|v| **v < floor) {
                            *v = floor;
                            changed = true;
                        }
                    }
                } else {
                    let Some(cap) = at(profiles, j, k) else { continue };
                    if let Some(p) = profiles[i].as_mut() {
                        for v in p.iter_mut().filter(|v| **v > cap) {
                            *v = cap;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }
}

/// The drawn stroke of one run, cut where the run crosses open water.
pub struct StrokePieces {
    /// Every drawn point, pieces concatenated in order.
    pub pts: Vec<(f64, f64)>,
    /// Each point's [`render_params`] value (for its width and colour).
    pub u: Vec<f64>,
    /// `[start, end)` into `pts`, one per piece, each at least two points.
    pub pieces: Vec<(usize, usize)>,
    /// One per piece: `(starts on a shore, ends on a shore)` -- whether the
    /// piece opens at a lake outlet's shoreline crossing and whether it closes
    /// at an inlet's (or a mouth's) shoreline crossing. [`extend_shore_ends`]
    /// carries exactly these ends on into the water; nothing else reads them.
    /// A caller that moves an end onto a shore itself ([`coast_end`]) sets the
    /// flag for it. Must never be set for an end that meets another river or
    /// stops inland: those must not be extended.
    pub shore: Vec<(bool, bool)>,
}

/// Cut the render curve `rp` (with its [`render_params`] `u`) only where the
/// traced run crosses water, and end each piece exactly on the shoreline.
///
/// `traced_wet[k]` says whether traced point `k` lies on water (a lake or the
/// sea, as the map draws them); `wet(p)` is the same test at any point.
///
/// **Why the traced run, not every render point.** A stroke that tests each
/// render point on its own cuts wherever its spline grazes a water cell's
/// corner, and then drops any piece of one point -- the fragmentation
/// `_riverzoom_probe` counted. Here a gap exists only for a *span* of
/// consecutive wet traced points, i.e. where the river actually runs through
/// a lake. Within the render points belonging to that span (`u` within one
/// traced step of it), the gap runs from the first to the last point that is
/// really on water, widened outwards while the curve is still on water, and
/// its two ends are the exact shoreline crossings ([`crossing`]). A span whose
/// curve never touches water (the spline cut the corner around a one-cell
/// lake) makes no gap: the stroke is continuous there, as it looks.
///
/// So a river entering a lake stops at the inlet and resumes at the outlet;
/// one ending in a lake or the sea stops at its shore; and nothing else cuts
/// it.
pub fn stroke_pieces(rp: &[(f64, f64)], u: &[f64], traced_wet: &[bool], wet: impl Fn((f64, f64)) -> bool) -> StrokePieces {
    let n = rp.len().min(u.len());
    // Gaps as inclusive render-index ranges of points NOT drawn.
    let mut gaps: Vec<(usize, usize)> = Vec::new();
    let mut k = 0usize;
    while k < traced_wet.len() {
        if !traced_wet[k] {
            k += 1;
            continue;
        }
        let k0 = k;
        while k < traced_wet.len() && traced_wet[k] {
            k += 1;
        }
        let k1 = k - 1;
        let (lo, hi) = (k0 as f64 - 1.0, k1 as f64 + 1.0);
        let window: Vec<usize> = (0..n).filter(|&j| u[j] > lo && u[j] < hi).collect();
        let first = window.iter().copied().find(|&j| wet(rp[j]));
        let last = window.iter().rev().copied().find(|&j| wet(rp[j]));
        if let (Some(mut a), Some(mut b)) = (first, last) {
            while a > 0 && wet(rp[a - 1]) {
                a -= 1;
            }
            while b + 1 < n && wet(rp[b + 1]) {
                b += 1;
            }
            gaps.push((a, b));
        }
    }
    gaps.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for g in gaps {
        match merged.last_mut() {
            Some(m) if g.0 <= m.1 + 1 => m.1 = m.1.max(g.1),
            _ => merged.push(g),
        }
    }

    let mut out = StrokePieces { pts: Vec::new(), u: Vec::new(), pieces: Vec::new(), shore: Vec::new() };
    let lerp = |a: (f64, f64), b: (f64, f64), t: f64| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    // Dry intervals between gaps, as inclusive ranges, with the shoreline
    // point (if any) that opens and closes each.
    let mut start = 0usize;
    let mut open: Option<((f64, f64), f64)> = None;
    let mut emit = |from: usize, to: Option<usize>, open: Option<((f64, f64), f64)>, close: Option<((f64, f64), f64)>| {
        let s = out.pts.len();
        if let Some((p, uu)) = open {
            out.pts.push(p);
            out.u.push(uu);
        }
        if let Some(to) = to {
            for j in from..=to {
                out.pts.push(rp[j]);
                out.u.push(u[j]);
            }
        }
        if let Some((p, uu)) = close {
            out.pts.push(p);
            out.u.push(uu);
        }
        if out.pts.len() - s >= 2 {
            out.pieces.push((s, out.pts.len()));
            // A shoreline crossing opened / closed this piece exactly when
            // one was handed in: `open` is an outlet, `close` an inlet.
            out.shore.push((open.is_some(), close.is_some()));
        } else {
            out.pts.truncate(s);
            out.u.truncate(s);
        }
    };
    for &(a, b) in &merged {
        // Dry points start..a-1, then the inlet crossing between a-1 and a.
        let close = (a > 0).then(|| {
            let t = crossing(rp[a - 1], rp[a], &wet);
            (lerp(rp[a - 1], rp[a], t), u[a - 1] + (u[a] - u[a - 1]) * t)
        });
        if a > start || open.is_some() {
            emit(start, (a > start).then(|| a - 1), open, close);
        }
        // The outlet crossing between b and b+1 opens the next piece.
        open = (b + 1 < n).then(|| {
            // `crossing` wants dry -> wet, so walk it from the dry side.
            let t = crossing(rp[b + 1], rp[b], &wet);
            (lerp(rp[b + 1], rp[b], t), u[b + 1] + (u[b] - u[b + 1]) * t)
        });
        start = b + 1;
    }
    if start < n {
        emit(start, Some(n - 1), open, None);
    }
    out
}

// ---------------------------------------------------------------------------
// River mouths: the stroke carried on into the water it meets
//
// Owner, 2026-09-27: *"When rivers end into the ocean or lake they should be
// drawn a bit longer to make sure they actually end in the ocean/lake. And the
// ocean texture should be drawn above the river graphic."* Before this, a
// stroke ended ON the shoreline (a lake inlet, [`stroke_pieces`]) or at the
// field's sea-level crossing ([`coast_end`]), and `_riverzoom_probe` measured
// 76-100 free ends per world stopping short of the water beside them (median
// 0.31-0.37 cells): with a flat end cap, any end that meets the shore at an
// angle, or a shore drawn a little further out than the cut, leaves a sliver
// of land between the river and the sea.
//
// The fix has two halves. Here, every end that meets water is carried on
// into it, far enough that the stroke's WHOLE end -- its width and its
// antialiasing fringe -- lies on water on every drawing path. And every path
// draws water above the river, so the part carried into the water is never
// seen: the deep-zoom tiles colour a water pixel as water whatever the river
// layer holds (`render::render_biome_tile_rgba_rivers`), and the base view
// discards the stroke on water pixels (`map_overlay.gd::_draw_rivers`, with
// [`WorldGen::river_water_mask`]).
//
// **Where "on water on every path" is.** The paths draw the shoreline at
// different sub-cell positions: the base view draws the zero line of RV-4's
// shore field (`render::shore_field`, bilinear between cell centres, positive
// on every water cell -- `map_shore.gdshader`; or, for a look without it, whole
// nearest-filtered cells, `drawn_water_classification != 0`); a tile draws the
// sea where its field is below sea level (the amplifier never moves a sample
// across it -- `cartalith_terrain::amplify`'s `clamp_toward_sea`), and a lake
// where all four surrounding cell centres are lake, or by the same shore
// field in the band between (the reference look: a marching-squares rule,
// `render::is_lake_pixel`). Every one of them draws water wherever **all four
// cell centres around a point are water**: a convex combination of four
// positive shore-field values, or of four below-sea values, is positive or
// below sea; four lake centres is the tile's "lake outright" case; and the
// point's own cell is one of the four. So that region -- [`REGION_OPEN`] -- is
// where an end is safe on every path, and the one-cell band between it and
// the drawn cells is exactly the sub-cell uncertainty of the shoreline. A
// small lake that has no such region falls back to its cells
// ([`REGION_DRAWN`]) -- which the smooth shoreline draws a little smaller than
// the cells (a one-cell lake as a rounded blob), so there a stroke end can
// stop a fraction of a cell past the water's edge: known, not yet handled
// (RV-4, 2026-09-27).

/// The grid offset of the squares [`REGION_DRAWN`] is made of: whole cells,
/// `[i, i+1)` in river space.
const REGION_DRAWN: f64 = 0.0;
/// The grid offset of the squares [`REGION_OPEN`] is made of: the squares
/// BETWEEN cell centres, `[i + 0.5, i + 1.5)`, each member when all four of
/// its corner cells are water.
const REGION_OPEN: f64 = 0.5;

/// How far along a ray from `p` (river space, unit direction `d`) the ray
/// stays inside a region made of unit squares on the grid offset by `origin`
/// (`square(i, j)`: whether square `[i+origin, i+1+origin) x [j+origin,
/// j+1+origin)` is a member), up to `limit`. `None` when `p` itself is not
/// inside. Exact: membership can change only where the ray crosses a grid
/// line, and it walks exactly those crossings (a grid DDA). A ray through a
/// square's corner steps into the diagonal square too, which can only end the
/// run earlier -- the conservative side.
fn inside_run(p: (f64, f64), d: (f64, f64), limit: f64, origin: f64, square: &impl Fn(i64, i64) -> bool) -> Option<f64> {
    let (x, y) = (p.0 - origin, p.1 - origin);
    let (mut i, mut j) = (x.floor() as i64, y.floor() as i64);
    if !square(i, j) {
        return None;
    }
    // Per axis: which way the ray steps, the ray length per whole square, and
    // the ray length to the first line it crosses. An axis the ray does not
    // move along never crosses a line (`INFINITY`).
    let axis = |pos: f64, cell: i64, dir: f64| -> (i64, f64, f64) {
        if dir > 0.0 {
            (1, 1.0 / dir, ((cell + 1) as f64 - pos) / dir)
        } else if dir < 0.0 {
            (-1, -1.0 / dir, (pos - cell as f64) / -dir)
        } else {
            (0, f64::INFINITY, f64::INFINITY)
        }
    };
    let (si, di, mut ti) = axis(x, i, d.0);
    let (sj, dj, mut tj) = axis(y, j, d.1);
    loop {
        let t = ti.min(tj);
        if t >= limit {
            return Some(limit);
        }
        if ti < tj {
            i += si;
            ti += di;
        } else {
            j += sj;
            tj += dj;
        }
        if !square(i, j) {
            return Some(t);
        }
    }
}

/// The half-length of the widest cap, centred on `p` across the unit normal
/// `n`, that lies wholly inside the region (see [`inside_run`]), up to
/// `limit`; `None` when `p` is not inside. The narrower of the two sides.
fn cap_fit(p: (f64, f64), n: (f64, f64), limit: f64, origin: f64, square: &impl Fn(i64, i64) -> bool) -> Option<f64> {
    let a = inside_run(p, n, limit, origin, square)?;
    let b = inside_run(p, (-n.0, -n.1), limit, origin, square)?;
    Some(a.min(b))
}

/// The march step along an end's direction, in cells. **Labelled judgement**:
/// a sixteenth of the one-cell band the shoreline's sub-cell position varies
/// in. It sets only how finely the least overshoot is found; a coarser step
/// can only carry an end further into water, which every path hides. At the
/// deepest zoom tested (~25 px per cell at z16) one step is ~1.6 px of that
/// hidden overshoot.
pub const REACH_STEP_CELLS: f64 = 1.0 / 16.0;

/// How far one river end must be carried past where it stops to put a cap of
/// a given half-extent wholly on water. Built once per end by [`shore_reach`]
/// (grid space, independent of zoom and preset); read per raster by
/// [`ShoreReach::extra`] with the cap that raster draws. Must never be
/// attached to an end that does not meet water ([`StrokePieces::shore`]).
#[derive(Clone, Debug, Default)]
pub struct ShoreReach {
    /// Unit direction the end is carried in, river space: the stroke's own
    /// last segment, continued.
    pub dir: (f64, f64),
    /// `(distance, widest cap that fits)` pairs, both in cells: the first
    /// distance past the drawn end at which a cap of that half-extent lies
    /// wholly in [`REGION_OPEN`] (water on every path). The fit only ever
    /// rises down the list -- each entry is where the running best improved.
    pub open: Vec<(f32, f32)>,
    /// The same against [`REGION_DRAWN`] (the base view's whole cells): the
    /// fallback for a lake too small to hold any open region.
    pub drawn: Vec<(f32, f32)>,
}

impl ShoreReach {
    /// The distance, in cells, to carry this end past the drawn one so that
    /// a cap of half-extent `h` cells (the raster's half-width plus fringe,
    /// in cells) lies wholly on water: the first distance at which it fits in
    /// the open region; failing that, in the drawn cells; failing both --
    /// a lake too small, or a shore met at a grazing angle within the march
    /// ([`shore_reach`]) -- the distance of the widest fit found, the best
    /// this water allows (a floor the probe counts rather than hides).
    /// `0.0` for an end with no table. Never negative.
    pub fn extra(&self, h: f32) -> f32 {
        let first = |t: &[(f32, f32)]| t.iter().find(|e| e.1 >= h).map(|e| e.0);
        let best = || {
            // The widest fit of either table; the drawn cells' on a tie,
            // since the open region is a subset of them.
            let o = self.open.last().copied();
            let d = self.drawn.last().copied();
            match (o, d) {
                (Some(o), Some(d)) => Some(if o.1 > d.1 { o.0 } else { d.0 }),
                (a, b) => a.or(b).map(|e| e.0),
            }
        };
        first(&self.open).or_else(|| first(&self.drawn)).or_else(best).unwrap_or(0.0).max(0.0)
    }
}

/// Builds the [`ShoreReach`] of one end: marches from `end` along the unit
/// `dir` in [`REACH_STEP_CELLS`], recording at each step the widest cap
/// (across `dir`) that fits in each region, and keeps each step where the
/// running best improves.
///
/// - `limit_h`: the widest cap half-extent any raster will ask about at this
///   end, in cells; the march stops once the open region holds it.
/// - `wet(i, j)`: whether grid cell `(i, j)` is drawn water; out of the grid
///   is not (a stroke is never carried off the map).
///
/// **Where the march stops, and why** (every bound derived, one labelled):
/// - before the centreline has reached a drawn water cell, after `sqrt(2)`
///   cells -- the farthest any point of a cell lies from a neighbouring cell,
///   so an end that has not met water by then was not beside any;
/// - once it has, the moment the centreline leaves drawn water again: past
///   that is the far shore of a lake, and a stroke carried there would draw on
///   land;
/// - after `2 * (limit_h + 1)` cells in all. **Labelled judgement**: a cap of
///   half-extent `H` crossing a straight shore at an incidence `phi` clears
///   it `H * tan(phi)` past the centreline's crossing, plus the one-cell band
///   the shoreline's sub-cell position varies in; the bound admits every
///   incidence up to `tan(phi) = 2` (63 deg). A river meeting the shore more
///   obliquely than that runs along the coast rather than into it, and its
///   end takes the widest fit found ([`ShoreReach::extra`]).
pub fn shore_reach(end: (f64, f64), dir: (f64, f64), limit_h: f64, wet: impl Fn(i64, i64) -> bool) -> ShoreReach {
    let mut r = ShoreReach { dir, ..ShoreReach::default() };
    let n = (-dir.1, dir.0);
    let open_sq = |i: i64, j: i64| wet(i, j) && wet(i + 1, j) && wet(i, j + 1) && wet(i + 1, j + 1);
    let limit_h = limit_h.max(0.0);
    let s_max = 2.0 * (limit_h + 1.0);
    let (mut best_o, mut best_d) = (-1.0f64, -1.0f64);
    let mut entered = false;
    let mut k = 0usize;
    loop {
        let s = k as f64 * REACH_STEP_CELLS;
        if s > s_max {
            break;
        }
        let p = (end.0 + dir.0 * s, end.1 + dir.1 * s);
        let on_water = wet(p.0.floor() as i64, p.1.floor() as i64);
        if on_water {
            entered = true;
        } else if entered || s > std::f64::consts::SQRT_2 {
            break;
        }
        if let Some(h) = cap_fit(p, n, limit_h, REGION_DRAWN, &wet) {
            if h > best_d {
                best_d = h;
                r.drawn.push((s as f32, h as f32));
            }
        }
        if let Some(h) = cap_fit(p, n, limit_h, REGION_OPEN, &open_sq) {
            if h > best_o {
                best_o = h;
                r.open.push((s as f32, h as f32));
            }
            if h >= limit_h {
                break;
            }
        }
        k += 1;
    }
    r
}

/// Carries every shore end of `s` ([`StrokePieces::shore`]) on to where its
/// centreline first stands on water on every path -- the zero-width cap's
/// [`ShoreReach::extra`] -- as one more drawn point, and returns, per piece,
/// `(head, tail)` reaches measured from those new ends, for a raster to carry
/// its own cap the rest of the way ([`for_each_span`]).
///
/// The new point takes the `u` of the end it extends, so it is drawn at the
/// river's width and colour there. A head is carried backwards (a lake
/// outlet's stroke starts inside the lake); a tail forwards (an inlet or a
/// mouth ends inside the water).
///
/// `limit_h(u)`: the widest cap half-extent, in cells, any raster draws at
/// the point with that `u` ([`reach_limit_cells`]). `wet` as in
/// [`shore_reach`]. Pieces keep their count and order; only ends that meet
/// water move, so a confluence and an inland end are untouched. Must never
/// run on pieces whose `shore` flags were not set from real shoreline
/// crossings.
pub fn extend_shore_ends(
    s: &StrokePieces,
    limit_h: impl Fn(f64) -> f64,
    wet: impl Fn(i64, i64) -> bool,
) -> (StrokePieces, Vec<(Option<ShoreReach>, Option<ShoreReach>)>) {
    let mut out = StrokePieces { pts: Vec::new(), u: Vec::new(), pieces: Vec::new(), shore: s.shore.clone() };
    let mut reach = Vec::with_capacity(s.pieces.len());
    let unit = |a: (f64, f64), b: (f64, f64)| -> Option<(f64, f64)> {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dx * dx + dy * dy).sqrt();
        (l > 0.0).then(|| (dx / l, dy / l))
    };
    // One end: its reach table, re-based at the zero-width fit, and the point
    // that fit is at (`None` when the end does not move).
    let end_reach = |p: (f64, f64), dir: (f64, f64), uu: f64| -> (ShoreReach, Option<(f64, f64)>) {
        let mut r = shore_reach(p, dir, limit_h(uu), &wet);
        let s0 = r.extra(0.0) as f64;
        for e in r.open.iter_mut().chain(r.drawn.iter_mut()) {
            e.0 = (e.0 - s0 as f32).max(0.0);
        }
        (r, (s0 > 0.0).then(|| (p.0 + dir.0 * s0, p.1 + dir.1 * s0)))
    };
    // The direction a piece's end points in: from the nearest point before it
    // that is not the same point. A shoreline crossing at `t == 0` lands on
    // the dry point it started from, so a piece can end on a repeated point;
    // its last step then has no direction, and the one before it does.
    // Measured: 5 ends on one world stayed short for exactly this reason.
    let end_dir = |range: &mut dyn Iterator<Item = usize>, end: (f64, f64)| {
        for j in range {
            if let Some(d) = unit(s.pts[j], end) {
                return Some(d);
            }
        }
        None
    };
    for (k, &(a, b)) in s.pieces.iter().enumerate() {
        let (head, tail) = s.shore.get(k).copied().unwrap_or((false, false));
        let start = out.pts.len();
        let mut hr = None;
        // A head on a shore: carried backwards, against the piece's first step.
        if head && b >= a + 2 {
            if let Some(dir) = end_dir(&mut (a + 1..b), s.pts[a]) {
                let (r, q) = end_reach(s.pts[a], dir, s.u[a]);
                if let Some(q) = q {
                    out.pts.push(q);
                    out.u.push(s.u[a]);
                }
                hr = Some(r);
            }
        }
        out.pts.extend_from_slice(&s.pts[a..b]);
        out.u.extend_from_slice(&s.u[a..b]);
        let mut tr = None;
        if tail && b >= a + 2 {
            if let Some(dir) = end_dir(&mut (a..b - 1).rev(), s.pts[b - 1]) {
                let (r, q) = end_reach(s.pts[b - 1], dir, s.u[b - 1]);
                if let Some(q) = q {
                    out.pts.push(q);
                    out.u.push(s.u[b - 1]);
                }
                tr = Some(r);
            }
        }
        out.pieces.push((start, out.pts.len()));
        reach.push((hr, tr));
    }
    (out, reach)
}

/// The widest cap half-extent, in cells, that any raster draws at a river
/// point of full width `width_cells`, on a `gw`-cell-wide map -- the bound
/// [`shore_reach`] marches to. The widest raster is the base view's colour
/// field ([`rasterize_colour_field`]): one pixel per cell, the stroke widened
/// by [`colour_field_pad_cells`] each side, plus the fringe; its width is the
/// seam's largest ([`RIVER_WIDTH_GUARD`] times the width, floored at
/// [`MIN_STROKE_PX`]). Every other raster draws at a higher density, so a
/// narrower cap in cells -- down to the lowest screen density the pad is
/// derived for ([`FIELD_VIEW_PX`]); below that, an end takes the widest fit
/// its table holds.
pub fn reach_limit_cells(width_cells: f64, gw: usize) -> f64 {
    let full = (width_cells * RIVER_WIDTH_GUARD as f64).max(MIN_STROKE_PX as f64);
    0.5 * full + colour_field_pad_cells(gw) as f64 + EDGE_FRINGE_PX as f64
}

/// The triangle-list mesh [`stroke_mesh`] builds; its layout, normals and
/// culling are documented there. Must never be indexed past `pts.len()`: every
/// index refers to a vertex emitted in the same mesh.
pub struct StripMesh {
    /// Vertex positions in raster pixels, four per drawn point.
    pub pts: Vec<(f32, f32)>,
    /// Straight RGBA per vertex; the outer fringe vertices carry alpha 0.
    pub colors: Vec<[f32; 4]>,
    /// Triangle-list indices into `pts`, three per triangle (`i32`, as Godot's
    /// index arrays are).
    pub indices: Vec<i32>,
}

/// A tapered, antialiased stroke as one indexed triangle list, which
/// [`rasterize`] fills into a `render::RiverLayer` (it was handed to
/// `RenderingServer.canvas_item_add_triangle_array` until 2026-09-27).
///
/// `pts` are raster pixels, `half_w` the stroke's half-width at each point in
/// raster pixels, `colors` its colour. Godot's `draw_polyline` takes **one**
/// width per call, which is why the old stroke could only be one width per
/// run; this builds the strip itself.
///
/// Four vertices per point across the stroke -- outer fringe (alpha 0), inner
/// edge, inner edge, outer fringe -- offset along the point's normal (the
/// perpendicular of the chord to its neighbours, so a join has no gap and no
/// overlap wedge on the outside of a bend). The offset is not miter-scaled:
/// the render curve is a spline sampled every quarter cell
/// (`WAY_RENDER_STEP_CELLS`), so the turn between neighbours is small and the
/// width lost on a bend is `1 - cos(half the turn)`.
///
/// `view` culls: a segment whose box, grown by its width, misses `view` is
/// not emitted, and the strip restarts on the far side. The index array is
/// what is culled; vertices are emitted only for points a kept segment uses.
pub fn stroke_mesh(
    pts: &[(f32, f32)],
    half_w: &[f32],
    colors: &[[f32; 4]],
    view: Option<(f32, f32, f32, f32)>,
) -> StripMesh {
    let n = pts.len().min(half_w.len()).min(colors.len());
    let mut m = StripMesh { pts: Vec::new(), colors: Vec::new(), indices: Vec::new() };
    if n < 2 {
        return m;
    }
    let f = EDGE_FRINGE_PX;
    let visible = |i: usize| -> bool {
        let Some((vx, vy, vw, vh)) = view else { return true };
        let pad = half_w[i].max(half_w[i + 1]) + f;
        let (a, b) = (pts[i], pts[i + 1]);
        let (x0, x1) = (a.0.min(b.0) - pad, a.0.max(b.0) + pad);
        let (y0, y1) = (a.1.min(b.1) - pad, a.1.max(b.1) + pad);
        x1 >= vx && x0 <= vx + vw && y1 >= vy && y0 <= vy + vh
    };
    // Unit normal at point i: perpendicular of the chord between the nearest
    // distinct neighbours either side.
    let normal = |i: usize| -> (f32, f32) {
        let mut a = i;
        let mut b = i;
        let same = |p: (f32, f32), q: (f32, f32)| p.0 == q.0 && p.1 == q.1;
        while a > 0 && same(pts[a], pts[i]) {
            a -= 1;
        }
        while b + 1 < n && same(pts[b], pts[i]) {
            b += 1;
        }
        let (dx, dy) = (pts[b].0 - pts[a].0, pts[b].1 - pts[a].1);
        let l = (dx * dx + dy * dy).sqrt();
        if l > 0.0 { (-dy / l, dx / l) } else { (0.0, 0.0) }
    };
    let mut base: Vec<i32> = vec![-1; n];
    let mut vert = |i: usize, m: &mut StripMesh| -> i32 {
        if base[i] >= 0 {
            return base[i];
        }
        let (nx, ny) = normal(i);
        let p = pts[i];
        let hw = half_w[i];
        let inner = hw;
        let outer = hw + f;
        let c = colors[i];
        let clear = [c[0], c[1], c[2], 0.0];
        let at = |d: f32| (p.0 + nx * d, p.1 + ny * d);
        let b = m.pts.len() as i32;
        m.pts.extend_from_slice(&[at(outer), at(inner), at(-inner), at(-outer)]);
        m.colors.extend_from_slice(&[clear, c, c, clear]);
        base[i] = b;
        b
    };
    for i in 0..n - 1 {
        if !visible(i) {
            continue;
        }
        let a = vert(i, &mut m);
        let b = vert(i + 1, &mut m);
        for s in 0..3 {
            let (a0, a1, b0, b1) = (a + s, a + s + 1, b + s, b + s + 1);
            m.indices.extend_from_slice(&[a0, a1, b0, a1, b1, b0]);
        }
    }
    m
}

/// Each run's place in the draw order (`get_rivers()`' `draw_rank`): every
/// tributary before the run it joins, from the same `joins` that
/// [`settle_join_widths`] reads (`Some((j, k))` with `k > 0`: run `i` ends on
/// point `k` of run `j`).
///
/// A tributary's stroke ends on its trunk's centreline, so whichever of the
/// two is drawn second paints the join. Drawn second, the trunk covers the
/// tributary's end with its own bank; drawn first, the tributary's lighter
/// colour lies across the trunk as a tab -- half the trunk's width, which is
/// 100+ px at deep zoom. The list's own order drew about 94% of confluences
/// the wrong way round (`_riverzoom_probe`, three worlds, before RV-2).
///
/// **Topological, not by Strahler order -- the first build sorted by
/// `own_order` and the probe refuted it:** on seed 71077345 an order-3 run
/// ends on an order-1 one, because `trace_river_polylines` follows
/// `build_channels`' receiver tree while `stream_order` was computed on
/// another, so a trace's order says nothing reliable about which run is the
/// trunk. The join itself does.
///
/// Kahn's algorithm with edges tributary -> trunk; among runs ready together,
/// the later-traced first. A continuation (`k == 0`) is no edge: its runs
/// meet end to head, and neither covers the other. Anything left in a cycle
/// (bridges can in principle close one) follows in the same later-first order.
pub fn draw_ranks(joins: &[Option<(usize, usize)>]) -> Vec<usize> {
    let n = joins.len();
    let trunk = |i: usize| joins[i].filter(|&(j, k)| k > 0 && j != i && j < n).map(|(j, _)| j);
    let mut waiting = vec![0usize; n];
    for i in 0..n {
        if let Some(j) = trunk(i) {
            waiting[j] += 1;
        }
    }
    let mut ready: std::collections::BinaryHeap<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
    let mut rank = vec![usize::MAX; n];
    let mut next = 0usize;
    while let Some(i) = ready.pop() {
        rank[i] = next;
        next += 1;
        if let Some(j) = trunk(i) {
            waiting[j] -= 1;
            if waiting[j] == 0 {
                ready.push(j);
            }
        }
    }
    for i in (0..n).rev() {
        if rank[i] == usize::MAX {
            rank[i] = next;
            next += 1;
        }
    }
    rank
}


/// One drawn river run, owned -- `get_rivers()`' `render_points`, `widths`,
/// `colors` and `pieces`, before marshalling (`WorldGen::river_geometry`).
/// Exists so the rasterizers read the SAME geometry `get_rivers()` reports
/// without a round trip through Godot types. Must never hold a run
/// `get_rivers()` documents as not drawn (`parallel_of`, no `widths`): the
/// builder filters those, and nothing here re-checks.
pub struct DrawnRun {
    /// Render points in grid-cell space (a cell's centre is `x + 0.5`).
    pub pts: Vec<(f32, f32)>,
    /// Full drawn width in grid cells at each point.
    pub widths: Vec<f32>,
    /// Straight RGBA in `0..=1` at each point: the river palette read at a
    /// position blended along the course ([`blended_orders`], [`palette_at`]);
    /// since RR-2 (Ruling ES) that position is `river_realism::tone_order` of
    /// the discharge rank, not the Strahler order.
    pub colors: Vec<[f32; 4]>,
    /// Strahler order of the traced cell nearest each point.
    pub orders: Vec<i16>,
    /// `WorldState::flow_discharge` of the traced cell nearest each point
    /// (NaN where the field had no reading -- never a plausible zero).
    pub discharge: Vec<f32>,
    /// RZ-2 (Ruling EN): the length-weighted discharge rank `u` at each point
    /// ([`visibility_ranks`]; `0` the largest river, `1` the least, non-increasing
    /// downstream) -- the key of [`river_visibility`]. **Empty means "unranked"
    /// and is drawn at every zoom** (a hand-built run in a test, or a run the
    /// rank was never computed for): hiding a river for lack of data is the worse
    /// failure (research section 3.1). Shorter than `pts` reads `0` past its end.
    pub ranks: Vec<f32>,
    /// `[start, end)` into `pts`, one per drawn piece.
    pub pieces: Vec<(usize, usize)>,
    /// Per piece, `(head, tail)`: how much further each end meeting water is
    /// carried into it at a given raster's cap ([`ShoreReach`], built by
    /// [`extend_shore_ends`]); `None` for an end that meets no water. Shorter
    /// than `pieces` (a test's hand-built run) reads as no reach at all.
    pub reach: Vec<(Option<ShoreReach>, Option<ShoreReach>)>,
    /// The run's highest order excluding the junction cell it ends on, raised
    /// to its continuation group's highest ([`carry_orders`]) --
    /// `get_rivers()`' `own_order`; `1` is a headwater trickle.
    pub own_order: i16,
    /// **RR-2 (Ruling ES item 2): each point's turbidity**, `0..=1`
    /// (`river_realism::turbidity`: flat and dry country turbid, steep and wet
    /// clear), applied by [`for_each_span_core`] at the look's
    /// `river_turbidity`. **Empty, or NaN at a point, means "no reading" and is
    /// drawn untinted** -- a hand-built run in a test, a delta fan without a
    /// parent reading; never a guessed turbidity.
    pub turbidity: Vec<f32>,
    /// **RR-3/RR-4: each point's detail values** `[white, lip, head]`
    /// (`river_realism`: white water `0..=1`, a fall's lip mark `0..=1`, the
    /// head ramp `0..=1` with `1` full weight). Zoom-gated where drawn (heads
    /// from x4, white water and falls from x16). **Empty reads
    /// [`crate::river_realism::DETAIL_NONE`] at every point**: calm, no fall,
    /// full weight -- what every run drew before RR-3/RR-4.
    pub detail: Vec<[f32; 3]>,
}

impl DrawnRun {
    /// The point's turbidity, `0` (untinted) where the run carries none.
    pub fn turbidity_at(&self, i: usize) -> f32 {
        self.turbidity.get(i).copied().filter(|t| t.is_finite()).unwrap_or(0.0)
    }

    /// The point's detail values, [`crate::river_realism::DETAIL_NONE`] where
    /// the run carries none.
    pub fn detail_at(&self, i: usize) -> [f32; 3] {
        self.detail.get(i).copied().unwrap_or(crate::river_realism::DETAIL_NONE)
    }
}

/// One point of a river as [`river_px_width`] sees it. `order` and
/// `discharge` are carried for the zoom rule that will replace the seam's body
/// (coordinator, 2026-09-27: width and visibility must be a function of scale,
/// order and discharge) and are not read by today's. Must never be built with
/// a made-up discharge: NaN means "no reading" (`DrawnRun::discharge`).
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct RiverPoint {
    /// The full drawn width in grid cells (RR-1's discharge law,
    /// `river_realism::hydraulic_full_width`, settled at confluences).
    pub width_cells: f32,
    /// Strahler order of the traced cell nearest the point.
    pub order: i16,
    /// The run's own order ([`DrawnRun::own_order`]).
    pub own_order: i16,
    /// Flow discharge at the traced cell nearest the point (NaN: none).
    pub discharge: f32,
    /// The point's discharge rank `u` ([`DrawnRun::ranks`]), the key of
    /// [`river_visibility`]; `0` where the run is unranked.
    pub rank: f32,
    /// RR-3: the point's head ramp (`DrawnRun::detail`'s third value), `1` --
    /// full weight -- where the run carries none or the walk is unranked (the
    /// colour field, which must hold every river at full coverage).
    pub head: f32,
}

/// **The one seam that decides how wide, how opaque and whether a river
/// point is drawn in a raster**: `Some((full width in raster pixels, alpha
/// multiplier))`, or `None` for "not drawn at this scale".
///
/// It takes everything a zoom-sensitive rule would key on -- the raster's
/// density (`px_per_cell`), the point's discharge rank, its RV-2 width, and
/// the preset (`a`). Since RZ-2 (Ruling EN) the body is the zoom rule: the
/// width on the ground times the preset's `river_width`, narrowed toward the
/// headwater look by [`headwater_weight`] of the rank ([`headwater_deemphasis`]),
/// floored at [`MIN_STROKE_PX`]; the alpha multiplier is [`river_visibility`]
/// of the rank at this density, and a point whose visibility is `0` returns
/// `None` ("not drawn at this scale"). `order` and `discharge` are carried and
/// not read: the key is the rank, which already folds the discharge in
/// ([`visibility_ranks`]).
///
/// Must never return a width below [`MIN_STROKE_PX`] for a drawn point (the
/// owner's RV-2 floor) and must stay a pure function of its arguments: the
/// tiles and the base view call it at different densities and must agree at
/// equal ones.
pub fn river_px_width(p: RiverPoint, px_per_cell: f32, a: &render::TerrainAppearance) -> Option<(f32, f32)> {
    let am = river_visibility(p.rank, px_per_cell);
    if am <= 0.0 {
        return None;
    }
    // RR-2/RR-3 (Ruling ES) once made small water translucent (`volume_alpha`) and faded a true head in from x4
    // (`head_alpha`); owner finding F23 (2026-11-21) retired both, so both return 1 and rivers are solid at every
    // zoom. They still multiply the alpha only, so a point's visibility -- and whether it can be picked -- is the
    // law's alone.
    let am = am * crate::river_realism::volume_alpha(p.rank, a.river_translucency as f32) * crate::river_realism::head_alpha(p.head, crate::river_realism::zoom_of(px_per_cell, scale().0));
    let wm = 1.0 + (headwater_deemphasis(px_per_cell) - 1.0) * headwater_weight(p.rank);
    let k = px_per_cell * wm * river_width_factor(a);
    Some(((p.width_cells * k).max(MIN_STROKE_PX), am))
}

/// The preset's river width multiplier as [`river_px_width`] applies it,
/// clamped to `0..=`[`RIVER_WIDTH_GUARD`]. One function so the painted river
/// (`river_field::build`, `map_shore.gdshader`'s `river_width`) and the stroke
/// scale by exactly the same number; a second `clamp` written elsewhere is how
/// they would drift.
pub fn river_width_factor(a: &render::TerrainAppearance) -> f32 {
    a.river_width.clamp(0.0, RIVER_WIDTH_GUARD as f64) as f32
}

/// The largest preset width multiplier [`river_px_width`] honours: a guard
/// against a hand-edited look file, far above the `river_width` tunable's own
/// 3.0 ceiling (`render.rs`'s `tunables!`) -- labelled judgement, unchanged
/// since RV-2 (it was the literal `16.0` there). Named since 2026-09-27
/// because [`reach_limit_cells`] must bound the same widest stroke the seam
/// can return; one constant keeps the two from disagreeing.
pub const RIVER_WIDTH_GUARD: f32 = 16.0;

/// The whole drawn network, **in draw order** (`draw_ranks`: every
/// tributary before the run it joins), so a rasterizer compositing in order
/// paints each trunk over its tributaries' ends as the GPU overlay did. Must
/// never be reordered by a consumer.
pub struct RiverGeometry {
    /// The runs, draw order.
    pub runs: Vec<DrawnRun>,
}

/// `drawRiverWays`' anti-barcode rule (reference 9512, v0.96 + v1.41), which
/// the first vector overlay shipped without: the network carries hundreds of
/// headwater trickles, and on a smooth slope they run downhill side by side --
/// the reference owner's "green barcode" and this port's owner's "a lot of
/// parallel lines ... chaotic" (2026-09-23). At the opening view a headwater
/// (see [`headwater_weight`]) draws at this width multiplier; the
/// de-emphasis fades out by [`HEADWATER_FADE_ZOOM`], where a headwater stream
/// IS the subject. Since RZ-2 (Ruling EN) the reference's ALPHA half (0.4 at
/// the opening view) is retired -- [`river_visibility`] fades a headwater out by
/// rank instead -- and only this width half is kept (Ruling EN item 4).
///
/// **Source: the reference's own numbers**, v2.11 lines 9577-9578:
/// `deEmph = 1 - (zk-1)/7` (gone by `zk = 8`), `o1Width = 0.55 + 0.45*(1-deEmph)`
/// -- carried unchanged through `map_overlay.gd` (13062e5) into here.
pub const HEADWATER_WIDTH_OPENING: f32 = 0.55;
/// Zoom (relative to one raster pixel per cell) at which the headwater width
/// de-emphasis has faded out completely -- the reference's `zk = 8`, "the LOD
/// cap" (v2.11 line 9577).
pub const HEADWATER_FADE_ZOOM: f32 = 8.0;

/// The headwater width multiplier at `zk`, the raster's pixels per cell (`1`
/// at the screen texture's one pixel per cell, the opening view's
/// counterpart): `0.55` at and below one pixel per cell, `1` from
/// [`HEADWATER_FADE_ZOOM`], linear between. A raster knows its own density
/// rather than the camera zoom, which for a deep-zoom tile is its level's. Must
/// never go below the opening view's factor: `zk` under 1 is clamped to 1. Scaled
/// by [`headwater_weight`] of the rank where it is applied.
pub fn headwater_deemphasis(zk: f32) -> f32 {
    let de = (1.0 - (zk.max(1.0) - 1.0) / (HEADWATER_FADE_ZOOM - 1.0)).clamp(0.0, 1.0);
    HEADWATER_WIDTH_OPENING + (1.0 - HEADWATER_WIDTH_OPENING) * (1.0 - de)
}

/// The visibility alpha at or above which a river counts as "drawn" for
/// picking (RZ-6, Ruling EN item 4: "a hidden river cannot be picked").
/// **Labelled judgement** from the research (section 3.8): half opacity is where
/// a fading stroke starts to read as absent, so a click agrees with the eye.
pub const PICK_MIN_VISIBILITY: f32 = 0.5;

/// **RZ-6: is a river drawn at `ppc` within `radius_cells` of `(gx, gy)`?**
/// True when any point of any run of `geom` within the radius (plus the
/// three-quarter cell a render point may sit off its traced cell) has
/// [`river_visibility`] of its rank at least [`PICK_MIN_VISIBILITY`]. An
/// unranked run (empty `ranks`) counts as drawn, as it is drawn: the pick must
/// never hide a river the map shows. Reads only; never changes a pick's result
/// beyond refusing one the map does not draw.
pub fn visible_near(geom: &RiverGeometry, gx: f64, gy: f64, radius_cells: f64, ppc: f32) -> bool {
    let reach = (radius_cells.max(0.0) + 0.75) as f32;
    let r2 = reach * reach;
    let (gx, gy) = (gx as f32, gy as f32);
    geom.runs.iter().any(|run| {
        run.pts.iter().enumerate().any(|(k, p)| {
            let (dx, dy) = (p.0 - gx, p.1 - gy);
            dx * dx + dy * dy <= r2 && river_visibility(run.ranks.get(k).copied().unwrap_or(0.0), ppc) >= PICK_MIN_VISIBILITY
        })
    })
}

/// One run's input to [`visibility_ranks`].
pub struct RankInput<'a> {
    /// `flow_discharge` at each of the run's points (NaN = no reading; empty =
    /// the run is not drawn and gets no ranks).
    pub q: &'a [f32],
    /// Each point's distance from the previous one in grid cells (`0` for the
    /// first): the length weight the rank is cumulated over.
    pub step: &'a [f32],
    /// Where the run ends on another drawn run: `(that run, the point index it
    /// meets it at)`, `river_draws`' `joins`.
    pub join: Option<(usize, usize)>,
}

/// **RZ-2: the length-weighted discharge rank `u` of every point of every drawn
/// run** (Ruling EN item 1; `RIVER_ZOOM_VISIBILITY_RESEARCH.md` section 3.1),
/// `runs[i]`'s result at the same indices as its `q`, computed once per network.
///
/// 1. Discharge is made **non-decreasing downstream**: a running maximum from
///    each run's head. A point with no reading takes the previous reading, a
///    leading one the run's first reading (never a plausible zero), and a run with
///    no reading at all gets `0`, "always drawn" -- hiding a river for lack of data
///    is the worse failure.
/// 2. **Through junctions** (RZ-0 measured this to leave fewer fragments than the
///    per-run form): a run's final value is pushed into the trunk it joins, from
///    the join point on, so a trunk is never ranked below a tributary that meets it
///    (discharge is accumulated on another tree than the traced one, so the raw
///    readings do not guarantee it). `order` lists the runs tributaries first (the
///    draw order), so a trunk has received all its tributaries before it is
///    pushed into its own.
/// 3. Every point is sorted by that value, largest first, and `u` is the
///    cumulative `step` length of points with a value at least this one's (ties
///    share one rank) over the total, in `(0, 1]`: `0`-ish the biggest river, `1`
///    the least. Non-increasing downstream by construction.
///
/// Reads only discharge and geometry; it must never touch the generated
/// network, and a run's ranks are a property of the drawn network alone.
pub fn visibility_ranks(runs: &[RankInput], order: &[usize]) -> Vec<Vec<f32>> {
    let qs = effective_discharge(runs, order);
    ranks_of(runs, &qs)
}

/// **The discharge a drawn point is keyed and sized on**: each run's running
/// maximum of its readings from the head (a head with no reading back-filled
/// from the first), then every run's end value pushed into its trunk from the
/// junction on, tributaries first (`order`, draw order), so a trunk is never
/// below a river that joins it. NaN only where a run has no reading at all.
/// The first half of [`visibility_ranks`], public since RR-1 (Ruling ES) so the
/// width law ([`crate::river_realism::hydraulic_half_width_profile`]) reads the
/// same discharge the visibility rank does -- one key for "how big is this
/// river", not two. Reads only discharge and geometry.
pub fn effective_discharge(runs: &[RankInput], order: &[usize]) -> Vec<Vec<f32>> {
    let mut qs: Vec<Vec<f32>> = runs
        .iter()
        .map(|r| {
            let mut run_max = f32::NAN;
            let mut v: Vec<f32> = r
                .q
                .iter()
                .map(|&q| {
                    if q.is_finite() && !(run_max >= q) {
                        run_max = q;
                    }
                    run_max
                })
                .collect();
            // Back-fill a head with no reading from the run's first reading.
            if let Some(first) = v.iter().copied().find(|x| x.is_finite()) {
                for x in v.iter_mut().take_while(|x| !x.is_finite()) {
                    *x = first;
                }
            }
            v
        })
        .collect();
    for &i in order {
        let Some((j, k)) = runs.get(i).and_then(|r| r.join) else { continue };
        let Some(v) = qs.get(i).and_then(|q| q.last().copied()).filter(|v| v.is_finite()) else { continue };
        if j == i || qs.get(j).is_none_or(|t| t.is_empty()) {
            continue;
        }
        let trunk = &mut qs[j];
        for x in trunk.iter_mut().skip(k) {
            if !x.is_finite() || *x < v {
                *x = v;
            }
        }
    }
    qs
}

/// The second half of [`visibility_ranks`]: the length-weighted rank of every
/// point of `qs` ([`effective_discharge`]), ties sharing one rank.
fn ranks_of(runs: &[RankInput], qs: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let mut ix: Vec<(usize, usize)> = Vec::new();
    let mut total = 0.0f64;
    for (i, q) in qs.iter().enumerate() {
        for (k, x) in q.iter().enumerate() {
            if x.is_finite() {
                ix.push((i, k));
                total += runs[i].step.get(k).copied().unwrap_or(0.0) as f64;
            }
        }
    }
    let mut out: Vec<Vec<f32>> = qs.iter().map(|q| vec![0.0f32; q.len()]).collect();
    if total <= 0.0 {
        return out;
    }
    ix.sort_by(|&(ai, ak), &(bi, bk)| qs[bi][bk].total_cmp(&qs[ai][ak]));
    let mut cum = 0.0f64;
    let mut g = 0;
    while g < ix.len() {
        let key = qs[ix[g].0][ix[g].1];
        let mut e = g;
        while e < ix.len() && qs[ix[e].0][ix[e].1] == key {
            cum += runs[ix[e].0].step.get(ix[e].1).copied().unwrap_or(0.0) as f64;
            e += 1;
        }
        let u = (cum / total).clamp(0.0, 1.0) as f32;
        for &(i, k) in &ix[g..e] {
            out[i][k] = u;
        }
        g = e;
    }
    out
}

// ---------------------------------------------------------------------------
// RZ-1 (Ruling EN, `RIVER_ZOOM_VISIBILITY_RESEARCH.md` section 3): which part of
// the drawn network a zoom shows. One pure function for the screen shader, the
// deep-zoom tiles and the export; `map_shore.gdshader` carries a GLSL copy held
// equal by `river_field`'s mirror test.
// ---------------------------------------------------------------------------

/// Zoom, relative to the opening fit view, at and above which the whole network is drawn. **Labelled judgement
/// from the owner's remark** of 2026-11-11 on the RZ-2 frame pairs ("The difference should be more extreme" and
/// the whole network "only around x64, not at about x2"), replacing the absolute `P_FULL_PPC` of 1.84 pixels per
/// cell: the threshold is relative to the world's own fit density, so a small grid, which fits at many pixels per
/// cell, shows the same progression as the owner's.
pub const Z_FULL: f32 = 64.0;

/// Width of the rank band over which a stroke fades, **as a fraction of the share `f` at that zoom** (the band is
/// `FADE_BAND_REL * f` wide, starting at `f`). **Labelled judgement.** A fixed 0.15 (RZ-1) is twice the whole
/// share at a 5.5 % opening view; a band that scales with `f` keeps the fade proportionate. The alpha's
/// length-weighted sum is `f * (1 + FADE_BAND_REL / 2)`, so the share a viewer sees at the opening view is
/// [`OPEN_SHARE_GLOBAL`] when `f` is that over `1.25`. Continuity: the alpha's slope per unit of ln(zoom) is at most
/// `1.5 * dln(f)/dlnz / FADE_BAND_REL`, about 2.0 for a world, so a 1 % zoom step moves an alpha by about 0.02
/// (RZ-1's bar is 0.05); the test `the_visibility_rule_is_continuous_and_monotone` holds it. At `f = 1` the band
/// lies above every rank, so a full network is exactly opaque.
pub const FADE_BAND_REL: f32 = 0.5;

/// The share of the drawn network length a viewer SEES at the opening fit view of a whole-world map
/// ([`GLOBAL_WIDTH_KM`] across). **The owner's, 2026-11-11:** "On opening view, global/world I'd like to see maybe
/// 5~10%", taken at 7.5 %, the middle; then, the same day, "I'd actually like to push down to 5.5%" (second
/// addendum to Ruling EN). The biggest rivers only: the rank is by discharge. Replaces Ruling EN item 2's "about
/// half".
pub const OPEN_SHARE_GLOBAL: f32 = 0.055;

/// A whole-world map's width in km, the reference of [`OPEN_SHARE_GLOBAL`] (the owner: "about 40 000 km"; the
/// equator, 40 075, is what the shell's whole-world preset uses, so that preset opens at exactly 5.5 %).
pub const GLOBAL_WIDTH_KM: f32 = 40_075.0;

/// **How much a map shows at its opening view, by its extent** (the owner, same day: "that should scale to map
/// size as well"; the coordinator's form): `OPEN_SHARE_GLOBAL * sqrt(GLOBAL_WIDTH_KM / width_km)`, capped at 1.
/// Toepfer and Pillewizer's radical law (1966): the share of a network that fits a map falls as the square root
/// of the scale denominator, and at the fit view the scale denominator is the map's width over the screen's, so a
/// map `k` times narrower shows `sqrt(k)` times more. A 2 000 km continent opens at 0.25 and a 500 km province
/// at 0.49; a 40 075 km world at 0.055; 121 km and below the whole network. A non-positive width reads as a whole world (never a plausible guess).
pub fn open_share(width_km: f32) -> f32 {
    if width_km.is_nan() || width_km <= 0.0 {
        return OPEN_SHARE_GLOBAL;
    }
    (OPEN_SHARE_GLOBAL * (GLOBAL_WIDTH_KM / width_km).sqrt()).min(1.0)
}

/// **Ruling EQ item 3 (owner, 2026-11-11): "A visible piece of river shorter than about 3 cells on screen is not
/// drawn until zoom makes it longer."** The on-screen length is read at the opening fit view's cell size: a visible
/// piece must be at least this many cells long at zoom 1 over the fit, and `STUB_OPEN_CELLS / z` at zoom `z` (it
/// is the same few screen cells' worth of pixels). **Labelled interpretation** of "about 3 cells on screen"; the
/// stubs measured in `STATUS.md`'s RZ entry are 3-cell pieces.
pub const STUB_OPEN_CELLS: f32 = 3.0;

/// **Hides short visible stubs (Ruling EQ item 3)** by raising ranks, so the one visibility law
/// ([`river_visibility`]) holds them back on every path. `ranks[i]` and `steps[i]` are run `i`'s per-point rank and
/// step length in cells ([`visibility_ranks`]' input order); `start` is the map's [`start_share`].
///
/// A run's rank never rises downstream, so what the law shows of a run at share `f` is the downstream stretch of
/// points with `u <= f`, ending where the run ends (a mouth or its trunk). With `S_j` the length from point `j` to
/// the run's end and `z(u)` the zoom at which share `u` is reached, the stretch headed at `j` is long enough from
/// zoom `max(z(u_j), STUB_OPEN_CELLS / S_j)`; the run first shows at the least of those over its points, and every
/// rank of the run is raised to the share `f` at that zoom (never lowered). A run long enough at the opening view
/// is unchanged. Pure, a function of its arguments; never touches the network. Lake breaks inside a run are not
/// split out (the run is measured whole): a known simplification.
pub fn hide_short_stubs(ranks: &mut [Vec<f32>], steps: &[Vec<f32>], start: f32) {
    // f at zoom z (fit taken as 1, so ppc is z).
    let f_at = |z: f32| visible_share_at(z, 1.0, start);
    for (u, st) in ranks.iter_mut().zip(steps) {
        let n = u.len().min(st.len());
        if n == 0 {
            continue;
        }
        // Suffix length from point j to the end: the steps after j.
        let mut g = f32::INFINITY;
        let mut suffix = 0.0f32;
        for j in (0..n).rev() {
            let need = if suffix > 0.0 { f_at(STUB_OPEN_CELLS / suffix) } else { f32::INFINITY };
            g = g.min(u[j].max(need));
            suffix += st[j];
        }
        if g.is_finite() {
            for v in u.iter_mut() {
                *v = v.max(g.min(1.0));
            }
        }
    }
}

/// The share `f` the fade STARTS at, at the opening view of a map `width_km` across: [`open_share`] divided by
/// the fade's `1 + FADE_BAND_REL / 2` (the share seen is `f` plus half the band), capped at 1.
pub fn start_share(width_km: f32) -> f32 {
    (open_share(width_km) / (1.0 + FADE_BAND_REL * 0.5)).min(1.0)
}

/// The window the fit density is taken in **until the shell reports its own** (`WorldGen::set_river_view_size`):
/// the owner's, where RIM-5 measured the 2048x1311 world's contain fit as 0.46 pixels per cell (942 / 2048). Since
/// Ruling EQ item 4 (owner, 2026-11-11: "the river opening share follows the live window") the live map view's size
/// replaces it as soon as the shell has one, so the opening view always shows the target share; this default only
/// serves a world painted before the first report, and the unit tests.
pub const REF_VIEW_PX: (f32, f32) = (942.0, 603.0);

/// The contain-fit density, pixels per cell, of a `gw` x `gh` grid in a `view` (width, height) pixel window. Never
/// `0`: a degenerate grid or window reads as the owner world's 0.46, never a divide by zero.
pub fn fit_ppc_in(view: (f32, f32), gw: usize, gh: usize) -> f32 {
    if gw == 0 || gh == 0 || !(view.0 > 0.0 && view.1 > 0.0) {
        return 0.46;
    }
    (view.0 / gw as f32).min(view.1 / gh as f32)
}

/// [`fit_ppc_in`] of [`REF_VIEW_PX`].
pub fn ref_fit_ppc(gw: usize, gh: usize) -> f32 {
    fit_ppc_in(REF_VIEW_PX, gw, gh)
}

/// The scale the law reads, as bits of two `f32`s: the fit density and the start share. Set from the world by
/// `WorldGen`'s repaint ([`set_scale`]) before any raster is built; the owner world's (0.46, the whole-world start
/// share 0.044 = 0.055 / 1.25) until then. A process-wide value because the law is also called from tile worker threads and the
/// export, which hold no world. Tests of the law pass the scale explicitly (the `_at` functions) and never set this.
static FIT_PPC_BITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3EEB851F); // 0.46f32
static START_BITS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3D343958); // 0.044f32

/// Set the scale: `fit` is [`ref_fit_ppc`] of the world's grid, `start` is [`start_share`] of its width in km.
pub fn set_scale(fit: f32, start: f32) {
    if fit.is_finite() && fit > 0.0 && start.is_finite() && start > 0.0 {
        FIT_PPC_BITS.store(fit.to_bits(), std::sync::atomic::Ordering::Relaxed);
        START_BITS.store(start.min(1.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}

thread_local! {
    /// Ruling EQ item 4: a scale held for one raster on this thread ([`ScaleGuard`]), read by [`scale`] before the
    /// process-wide one -- an export's own window, while the screen and the tiles keep the live window's.
    static SCALE_OVERRIDE: std::cell::Cell<Option<(f32, f32)>> = const { std::cell::Cell::new(None) };
}

/// Holds a scale for this thread until dropped (then restores the one before it), so an export can paint by its
/// own window ([`ScaleGuard::hold`]). `None` holds nothing. Must be created on the thread that rasterizes:
/// a rayon worker sets its own (`river_field::PaintSource::raster_at_law`).
pub struct ScaleGuard(Option<(f32, f32)>);

impl ScaleGuard {
    /// Holds `law` (`(fit_ppc, start_share)`) on this thread.
    pub fn hold(law: Option<(f32, f32)>) -> ScaleGuard {
        ScaleGuard(SCALE_OVERRIDE.with(|c| {
            let prev = c.get();
            if law.is_some() {
                c.set(law);
            }
            prev
        }))
    }
}

impl Drop for ScaleGuard {
    /// Restores the scale override this guard replaced, so a nested hold unwinds in order and a panicking test cannot leak its law into the next.
    fn drop(&mut self) {
        SCALE_OVERRIDE.with(|c| c.set(self.0));
    }
}

/// The scale in force: `(fit_ppc, start_share)` -- this thread's [`ScaleGuard`] if one is held, else the
/// process-wide one.
pub fn scale() -> (f32, f32) {
    if let Some(v) = SCALE_OVERRIDE.with(|c| c.get()) {
        return v;
    }
    (
        f32::from_bits(FIT_PPC_BITS.load(std::sync::atomic::Ordering::Relaxed)),
        f32::from_bits(START_BITS.load(std::sync::atomic::Ordering::Relaxed)),
    )
}

/// The share `f` of the drawn network length at which the fade starts, at `ppc` pixels per cell, when the
/// opening fit view is `fit` pixels per cell and the map's start share is `start` ([`start_share`]):
/// `f = start ^ (1 - ln z / ln Z_FULL)` with `z = ppc / fit`, so `f(1) = start`, `f(Z_FULL) = 1` and the growth
/// between is geometric (a constant ratio per octave of zoom: `Z_FULL = 64` is six octaves, so `f` is multiplied
/// by `start ^ (-1/6)` each, 1.6 for a world and 1.2 for a small map). `1` from `Z_FULL` up or when `start >= 1`;
/// `0` for a non-positive `ppc`. Strictly rising while it is below 1.
pub fn visible_share_at(ppc: f32, fit: f32, start: f32) -> f32 {
    if ppc <= 0.0 || fit <= 0.0 {
        return 0.0;
    }
    let z = ppc / fit;
    if z >= Z_FULL || start >= 1.0 {
        return 1.0;
    }
    start.max(1e-6).powf(1.0 - z.ln() / Z_FULL.ln()).min(1.0)
}

/// [`visible_share_at`] at the scale in force ([`scale`]).
pub fn visible_share(ppc: f32) -> f32 {
    let (fit, start) = scale();
    visible_share_at(ppc, fit, start)
}

/// **The visibility rule: the alpha multiplier `0..=1` of a river point whose
/// length-weighted discharge rank is `u`** (`0` the largest river, `1` the
/// least; non-increasing downstream, so a river can lose its head and never its
/// middle) at `ppc` pixels per cell: `1 - smoothstep(f, f + FADE_BAND_REL * f, u)`
/// with `f = ` [`visible_share`]. One function for the screen shader (a GLSL copy
/// held equal by a test), the deep-zoom tiles and the export. Continuous in both
/// arguments with zero slope at both ends (no popping), `1` for every `u` once `f`
/// is `1`, and `1` at `u = 0` at every density above `0`. It fades alpha only: a
/// visible stroke keeps the [`MIN_STROKE_PX`] floor. A NaN `u` is "no rank" and
/// draws (`1`), never a guessed hidden river.
pub fn river_visibility(u: f32, ppc: f32) -> f32 {
    let (fit, start) = scale();
    river_visibility_at(u, ppc, fit, start)
}

/// [`river_visibility`] with the scale given (what the tests and the measurement call).
pub fn river_visibility_at(u: f32, ppc: f32, fit: f32, start: f32) -> f32 {
    if u.is_nan() {
        return 1.0;
    }
    let f = visible_share_at(ppc, fit, start);
    if f <= 0.0 {
        return if u <= 0.0 { 1.0 } else { 0.0 };
    }
    let t = ((u - f) / (FADE_BAND_REL * f)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Where in rank the headwater look begins (the width de-emphasis and the
/// floodplain's absence, [`headwater_weight`]). **Labelled judgement**
/// (research section 3.4): the lower half of the network by length keeps full
/// width and tint, the upper end is the headwater class.
pub const HEADWATER_U_LO: f32 = 0.5;
/// Where the headwater look is complete; see [`HEADWATER_U_LO`].
pub const HEADWATER_U_HI: f32 = 1.0;

/// `0..=1`: how much of a headwater `u` is (`0` at or below
/// [`HEADWATER_U_LO`], `1` at [`HEADWATER_U_HI`]), a smoothstep. It replaces the
/// order-1 weight the field's B channel used to carry: it scales the width
/// de-emphasis ([`headwater_deemphasis`]) and removes the floodplain tint.
pub fn headwater_weight(u: f32) -> f32 {
    if u.is_nan() {
        return 0.0;
    }
    let t = ((u - HEADWATER_U_LO) / (HEADWATER_U_HI - HEADWATER_U_LO)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// Colour along one course (OUTSTANDING_WORK.md, "Rivers change colour
// abruptly mid-course", found 2026-09-27 on RV-2's before/after sheets).
//
// Two defects, both in how a river's order became its drawn colour and alpha:
// 1. The per-point palette (`lib.rs::RIVER_ORDER_RGB`) was read at the order
//    of the nearest traced cell, so where a tributary raised the order the
//    colour jumped a whole palette step (26-46 levels a channel) between two
//    render points, inside one cell. `_rivcolour_probe.gd`: 343-438 such
//    jumps per 1024x656 world.
// 2. A run carried on past a land pit onto the head of the next run (a
//    `river_draw_plan` continuation; [`settle_join_widths`]' `k == 0`) is one
//    river, but the next run restarts the D8 order at its head: it began at
//    the headwater colour and, when its own order stayed 1, at the order-1
//    de-emphasis alpha (the reference's order-1 alpha, retired by RZ-2), so one visible course read as two
//    differently coloured pieces. 100/105/79 continuations per world stepped
//    colour, 132/144/105 stepped alpha.
// The fix blends the colour along the course and carries the order across a
// continuation. The hierarchy stays: colour still only darkens downstream, and
// a tributary still meets its trunk in its own colour.
// ---------------------------------------------------------------------------

/// Cells over which a river's colour blends from one Strahler order to the
/// next, downstream of the cell where its order rises, on a `gw`-cell-wide
/// grid: `gw / 128`, at least [`COLOUR_RAMP_MIN_CELLS`].
///
/// **Labelled judgement.** At the fit view a map `gw` cells wide fills roughly
/// the screen's width, so `gw / 128` is about 1/128 of the view -- 12 px on a
/// 1600 px view, 8 cells at 1024 wide: long enough that the change reads as a
/// blend at fit (one cell, the old step, is ~1.5 px), short beside a river's
/// own length (the median drawn trunk runs hundreds of cells), so each reach
/// still reads in its own order's colour. Scaled with `gw` rather than fixed
/// in cells so the blend looks the same at fit on every grid size.
pub fn colour_ramp_cells(gw: usize) -> f64 {
    (gw as f64 / 128.0).max(COLOUR_RAMP_MIN_CELLS)
}

/// The shortest blend [`colour_ramp_cells`] returns -- labelled judgement: on
/// a small grid (384 wide gives 3 cells) the ramp would again sit inside a
/// couple of screen pixels at fit; 4 cells keeps it visible.
pub const COLOUR_RAMP_MIN_CELLS: f64 = 4.0;

/// Each render point's **blended order**: the mean of the traced per-cell
/// palette position `po` over the stretch of course `[u - ramp, u]` upstream of the
/// point, where `u` is the point's traced parameter ([`render_params`]:
/// traced point `k` owns `[k - 0.5, k + 0.5)`). A step from order `a` to `b`
/// therefore becomes a straight ramp from `a` to `b` over `ramp` cells
/// downstream of the step. The window is clipped to the run's own points, so
/// the head reads its own order.
///
/// Why trailing, not centred: water upstream of a confluence does not yet
/// carry the tributary, so the blend starts where the order rises and never
/// darkens a reach above it. Why a mean of the step function: it stays within
/// `[min, max]` of the orders it covers and is monotone wherever `po` is (a
/// traced run's Strahler order never falls downstream), so the order hierarchy
/// is kept -- nothing is drawn darker than its own order's colour, and a
/// fully-ramped reach is exactly its order's colour.
///
/// `incoming` is the blended order the course arrives with at this run's
/// head when the run is a continuation ([`carry_orders`]): the part of the
/// window upstream of the head reads that constant instead of being clipped,
/// so the blend runs on across the bridge from the colour the incoming run
/// was drawn in at its end, instead of restarting at this run's own head
/// order. `None` (a true head, or a run nothing is carried onto) clips.
///
/// **Since RR-2 (Ruling ES, 2026-11-12) `po` is a fractional palette
/// position**, `river_realism::tone_order` of the discharge rank, not a
/// Strahler order: the tone rises along a course where its discharge does,
/// most at a confluence, and this blend still turns that rise into a ramp
/// (defect 1 above). The rank is non-increasing downstream, so the tone is
/// non-decreasing and the "monotone" argument above holds unchanged; a
/// continuation's tone is already carried by the rank, which runs through
/// junctions (`visibility_ranks`), and `incoming` keeps it from restarting.
///
/// Must never extrapolate: an empty `po` returns an empty vector (no colour is
/// invented), and `ramp <= 0` returns each point's nearest order unchanged
/// (the pre-2026-09-28 step, kept reachable for a test).
pub fn blended_orders(po: &[f64], u: &[f64], ramp: f64, incoming: Option<f64>) -> Vec<f64> {
    let n = po.len();
    if n == 0 {
        return Vec::new();
    }
    let nearest = |t: f64| po[(t.round().max(0.0) as usize).min(n - 1)];
    // cum[m] = sum of po[..m]: the integral of the step function over
    // [-0.5, m - 0.5).
    let mut cum = vec![0.0f64; n + 1];
    for k in 0..n {
        cum[k + 1] = cum[k] + po[k];
    }
    let (lo, hi) = (-0.5f64, n as f64 - 0.5);
    let integral = |t: f64| -> f64 {
        let t = t.clamp(lo, hi);
        let m = ((t + 0.5).floor() as usize).min(n - 1);
        cum[m] + po[m] * (t + 0.5 - m as f64)
    };
    u.iter()
        .map(|&t| {
            // No blend. `ramp == 0` would also reach `nearest` through the
            // empty window below (so `<=` vs `<` is an equivalent mutant);
            // the branch exists for a negative ramp, where `clamp(0.0, ramp)`
            // would panic.
            if ramp <= 0.0 {
                return nearest(t);
            }
            let (a, b) = ((t - ramp).clamp(lo, hi), t.clamp(lo, hi));
            // The stretch of the window upstream of the head, read at the
            // incoming course's order (continuations only).
            let before = incoming.map_or(0.0, |_| (lo - (t - ramp)).clamp(0.0, ramp));
            let (sum, len) = (integral(b) - integral(a) + incoming.unwrap_or(0.0) * before, (b - a) + before);
            if len <= 1e-9 {
                nearest(t)
            } else {
                sum / len
            }
        })
        .collect()
}

/// Per run, the blended order the course arrives with at its head
/// ([`blended_orders`]' `incoming`): for a run that others are carried onto
/// (`joins[i] = Some((j, 0))`, a continuation), the largest blended order any
/// of them is drawn with at its own last point (`(len - 1)`, the bridge
/// cell); `None` for every other run. Settled along chains of continuations,
/// so a three-run river blends through both bridges. `orders[i]` are run
/// `i`'s traced palette positions (RR-2: `river_realism::tone_order` of the
/// rank, see [`blended_orders`]).
///
/// Must never be read for a confluence (`k > 0`): a tributary's colour does
/// not flow into its trunk's. Must never invent a history: a run nothing is
/// carried onto stays `None`.
pub fn incoming_orders(orders: &[Vec<f64>], joins: &[Option<(usize, usize)>], ramp: f64) -> Vec<Option<f64>> {
    let n = orders.len().min(joins.len());
    let mut inc: Vec<Option<f64>> = vec![None; n];
    // Each pass settles one more link of every chain; `n` passes bound any
    // chain, and a pass that changes nothing ends early.
    for _ in 0..n.max(1) {
        let mut changed = false;
        for i in 0..n {
            let Some((j, 0)) = joins[i] else { continue };
            if j == i || j >= n || orders[i].is_empty() {
                continue;
            }
            let end = (orders[i].len() - 1) as f64;
            let Some(&v) = blended_orders(&orders[i], &[end], ramp, inc[i]).first() else { continue };
            if inc[j].is_none_or(|w| v > w + 1e-12) {
                inc[j] = Some(v);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    inc
}

/// A palette read at a fractional order: order `o` between `k` and `k + 1`
/// is the straight RGB mix of `palette[k - 1]` and `palette[k]`, each channel
/// rounded. Below 1 is order 1; at or past the last entry is the last entry --
/// `lib.rs::river_order_rgb`'s own clamps, so an integral order reads exactly
/// what it did before. Must never index past the palette; an empty palette is
/// a caller bug and panics in debug only through the `debug_assert`, returning
/// black in release rather than a plausible blue.
pub fn palette_at(palette: &[(u8, u8, u8)], o: f64) -> (u8, u8, u8) {
    debug_assert!(!palette.is_empty());
    let Some(&last) = palette.last() else { return (0, 0, 0) };
    let x = (o - 1.0).max(0.0);
    let i = x.floor() as usize;
    if i + 1 >= palette.len() {
        return last;
    }
    let f = x - i as f64;
    let (a, b) = (palette[i], palette[i + 1]);
    let mix = |p: u8, q: u8| (p as f64 + (q as f64 - p as f64) * f).round().clamp(0.0, 255.0) as u8;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// Carries Strahler order across every continuation: `joins[i] = Some((j, 0))`
/// means run `i` is carried onto the head of run `j` ([`settle_join_widths`]'
/// `k == 0`), which is one river continuing, not a tributary. Returns, per
/// run, `(floor, drawn_own_order)`:
///
/// - `floor`: the order run `j`'s points are raised to at least -- the
///   highest end order of any run carried onto it, itself raised by *its*
///   floor, settled along chains of continuations. So `j` begins in the colour
///   the incoming river ended in, instead of restarting at the headwater's.
///   `end_order[i]` is run `i`'s last traced order (the junction-free one
///   `lib.rs::river_draws` colours its end with); `None` for a run with no
///   points, which carries nothing.
/// - `drawn_own_order`: the highest `own_order` over the
///   whole group of runs linked by continuations. [`river_px_width`] keys the
///   order-1 de-emphasis on it, so a continuation group is de-emphasised all
///   together or not at all -- as a single traced main stem is (its own
///   order-1 headwater arm draws at full alpha because the run's `own_order`
///   is its maximum). Without it an order-1 run carried onto an order-2 one
///   stepped from 0.4 to full alpha at the bridge.
///
/// Confluences (`k > 0`) are not touched: a tributary keeps its own colour and
/// alpha where it meets its trunk -- that step IS the hierarchy. Must never
/// lower an order, and must never change a run's traced orders themselves
/// (`get_rivers()`' `orders` stays the traced cell's).
pub fn carry_orders(end_order: &[Option<i16>], own_order: &[i16], joins: &[Option<(usize, usize)>]) -> Vec<(i16, i16)> {
    let n = end_order.len().min(own_order.len()).min(joins.len());
    let cont = |i: usize| joins[i].filter(|&(j, k)| k == 0 && j != i && j < n).map(|(j, _)| j);
    let mut floor = vec![0i16; n];
    // Settles along chains; `n` passes bound any chain (a cycle cannot raise
    // past the largest end order, so it settles too).
    for _ in 0..n.max(1) {
        let mut changed = false;
        for i in 0..n {
            let (Some(j), Some(e)) = (cont(i), end_order[i]) else { continue };
            let carried = e.max(floor[i]);
            if carried > floor[j] {
                floor[j] = carried;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Union-find over continuation edges: each group takes its largest
    // (floor-raised) own order.
    let mut parent: Vec<usize> = (0..n).collect();
    /// Union-find root of `x` in `p`, with path halving; used to group
    /// continuation runs and must never be given an index outside `p`.
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for i in 0..n {
        if let Some(j) = cont(i) {
            let (a, b) = (root(&mut parent, i), root(&mut parent, j));
            parent[a] = b;
        }
    }
    let mut best = vec![i16::MIN; n];
    for i in 0..n {
        let r = root(&mut parent, i);
        // `own_order[i]` alone: a floor never exceeds its group's largest
        // own order, since every carried end order is some member's last
        // traced order and a run's own order is the max over its points.
        best[r] = best[r].max(own_order[i]);
    }
    (0..n).map(|i| (floor[i], best[root(&mut parent, i)])).collect()
}

/// How a raster sees grid-cell space: `raster = offset + point * scale`, with
/// raster pixel `(x, y)` sampled at exactly `(x, y)`. One type for the two
/// sampling conventions this crate has (the grid texture's cell centres at
/// `x + 0.5`, the tile's sample coordinates at integers), so neither can be
/// half a pixel off the other. Must never be built by hand: use
/// [`Self::grid`] or [`Self::tile`], which `a_tile_places_a_stroke_at_its_sample_coordinate`
/// pins.
#[derive(Clone, Copy, Debug)]
pub struct RasterMap {
    /// Raster pixels per grid cell, per axis.
    pub scale: (f32, f32),
    /// Raster position of river-space `(0, 0)`.
    pub offset: (f32, f32),
}

impl RasterMap {
    /// The screen texture: one pixel per cell, pixel `x` on cell `x`'s centre
    /// (`x + 0.5` in river space).
    pub fn grid() -> Self {
        RasterMap { scale: (1.0, 1.0), offset: (-0.5, -0.5) }
    }

    /// A deep-zoom tile whose pixel `x` sits at sample coordinate
    /// `bx + x * cx` (`render::TileBounds`' convention: a cell's centre is
    /// its integer index there, `x + 0.5` in river space).
    pub fn tile(bx: f64, by: f64, cx: f64, cy: f64) -> Self {
        RasterMap {
            scale: ((1.0 / cx) as f32, (1.0 / cy) as f32),
            offset: (((-0.5 - bx) / cx) as f32, ((-0.5 - by) / cy) as f32),
        }
    }

    /// Raster pixels per grid cell of width: the geometric mean of the two
    /// axes, so an aspect-matched tile reads one number.
    pub fn px_per_cell(&self) -> f32 {
        (self.scale.0 * self.scale.1).abs().sqrt()
    }
}

/// Every drawn span of every run, through the one seam ([`river_px_width`]) at
/// `ppc` raster pixels per cell, as a [`stroke_mesh`] handed to `sink` in draw
/// order. `to_raster` maps a river-space point (a cell's centre is `x + 0.5`)
/// into the target's pixels; `style(palette colour, seam alpha)` is the
/// vertex colour; `widen` adds to every point's full width, in pixels, after
/// the seam. A point the seam declines (`None`) splits the piece there, so a
/// stroke is only ever drawn between points drawn at this scale. A piece end
/// that meets water ([`DrawnRun::reach`]) gets one more point, carried on
/// until this raster's own cap lies on water (river mouths, 2026-09-27) --
/// the point where this raster's density is known.
///
/// Exists so the three consumers (tile raster, base-view colour field, base
/// view screen mesh) cannot walk the network three different ways. Must never
/// reorder runs, and must never bypass the seam.
#[allow(clippy::too_many_arguments)]
fn for_each_span(
    geom: &RiverGeometry,
    a: &render::TerrainAppearance,
    ppc: f32,
    widen: f32,
    to_raster: impl Fn((f32, f32)) -> (f32, f32),
    style: impl Fn([f32; 4], f32) -> [f32; 4],
    view: Option<(f32, f32, f32, f32)>,
    sink: impl FnMut(StripMesh),
) {
    for_each_span_in(geom, 0..geom.runs.len(), a, ppc, widen, to_raster, style, view, sink);
}

/// [`for_each_span`] over the runs `runs` only (a sub-range of
/// `geom.runs`, clamped to it), still in draw order. Added for the base
/// view's chunked stroke (`map_overlay.gd`'s layer cache, 2026-09-28): the
/// overlay rebuilds the stroke a few run ranges a frame after a zoom, and
/// consecutive ranges covering `0..len` walk exactly the spans one whole call
/// walks, in the same order -- a run's spans depend on that run alone. Must
/// never reorder runs within the range.
#[allow(clippy::too_many_arguments)]
fn for_each_span_in(
    geom: &RiverGeometry,
    runs: std::ops::Range<usize>,
    a: &render::TerrainAppearance,
    ppc: f32,
    widen: f32,
    to_raster: impl Fn((f32, f32)) -> (f32, f32),
    style: impl Fn([f32; 4], f32) -> [f32; 4],
    view: Option<(f32, f32, f32, f32)>,
    sink: impl FnMut(StripMesh),
) {
    for_each_span_core(geom, runs, Walk::Stroke, a, ppc, widen, to_raster, style, view, sink);
}

/// Which walk [`for_each_span_core`] is: what a point's rank and colour mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Walk {
    /// The stroke the user sees: ranked (the visibility law, RR-2/RR-3's
    /// alpha), the styled colour with RR-4's zoom-gated tint.
    Stroke,
    /// The colour field: unranked (every river at full coverage), the styled
    /// calm colour with RR-2's turbidity.
    Colour,
    /// RR-3/RR-4's detail field: unranked, each point's `[white, lip, head]`
    /// as the colour, unstyled.
    Detail,
}

/// The one body of [`for_each_span_in`]. `ranked` false reads every point at
/// rank `0`, i.e. drawn at full visibility and width: the **colour field's**
/// walk, which is a lookup of what colour a river is and must contain every
/// river at every zoom (RZ-2: the visibility law multiplies coverage where the
/// water is drawn, "it is not baked into the colour", research section 3.8). A
/// colour field built ranked would hide a headwater's colour at the opening
/// view and the painted river would then have none to sample once zoomed in.
#[allow(clippy::too_many_arguments)]
fn for_each_span_core(
    geom: &RiverGeometry,
    runs: std::ops::Range<usize>,
    walk: Walk,
    a: &render::TerrainAppearance,
    ppc: f32,
    widen: f32,
    to_raster: impl Fn((f32, f32)) -> (f32, f32),
    style: impl Fn([f32; 4], f32) -> [f32; 4],
    view: Option<(f32, f32, f32, f32)>,
    mut sink: impl FnMut(StripMesh),
) {
    let ranked = walk == Walk::Stroke;
    let len = geom.runs.len();
    let (lo, hi) = (runs.start.min(len), runs.end.min(len));
    for run in geom.runs.get(lo..hi.max(lo)).unwrap_or(&[]) {
        let n = run.pts.len();
        if run.widths.len() != n || run.colors.len() != n || run.orders.len() != n || run.discharge.len() != n {
            continue;
        }
        let seam: Vec<Option<(f32, f32)>> = (0..n)
            .map(|i| {
                let p = RiverPoint {
                    width_cells: run.widths[i],
                    order: run.orders[i],
                    own_order: run.own_order,
                    discharge: run.discharge[i],
                    rank: if ranked { run.ranks.get(i).copied().unwrap_or(0.0) } else { 0.0 },
                    head: if ranked { run.detail_at(i)[2] } else { 1.0 },
                };
                river_px_width(p, ppc, a)
            })
            .collect();
        for (pk, &(s0, e0)) in run.pieces.iter().enumerate() {
            let e0 = e0.min(n);
            let (head, tail) = run.reach.get(pk).map_or((None, None), |r| (r.0.as_ref(), r.1.as_ref()));
            let mut s = s0;
            while s < e0 {
                while s < e0 && seam[s].is_none() {
                    s += 1;
                }
                let mut e = s;
                while e < e0 && seam[e].is_some() {
                    e += 1;
                }
                if e >= s + 2 {
                    let mut sp: Vec<(f32, f32)> = run.pts[s..e].iter().map(|&q| to_raster(q)).collect();
                    // Every entry in `s..e` is `Some` by construction of the
                    // span, so the `flatten` drops nothing.
                    let drawn: Vec<(f32, f32)> = seam[s..e].iter().flatten().copied().collect();
                    let mut hw: Vec<f32> = drawn.iter().map(|&(wpx, _)| (wpx + widen) * 0.5).collect();
                    // RR-2: the turbidity tint goes in before the style (it is the
                    // water's own colour, which the preset's ink then pulls); RR-4's
                    // white water and falls after it, on a ranked walk only (the
                    // stroke the user sees -- the colour field holds the calm
                    // colour and the painted path tints from the detail field),
                    // gated by this raster's zoom (`detail_tint`: nothing below x8).
                    let z = crate::river_realism::zoom_of(ppc, scale().0);
                    let tb = a.river_turbidity as f32;
                    let mut cc: Vec<[f32; 4]> = (s..e)
                        .zip(&drawn)
                        .map(|(i, &(_, am))| {
                            if walk == Walk::Detail {
                                // RR-3/RR-4's detail field: the values, unstyled, opaque.
                                let d = run.detail_at(i);
                                return [d[0], d[1], d[2], 1.0];
                            }
                            let c = style(crate::river_realism::turbid_rgba(run.colors[i], run.turbidity_at(i), tb), am);
                            if !ranked {
                                return c;
                            }
                            let d = run.detail_at(i);
                            let t = crate::river_realism::detail_tint([c[0], c[1], c[2]], d[0], d[1], z);
                            [t[0], t[1], t[2], c[3]]
                        })
                        .collect();
                    // **River mouths.** An end that meets water is carried on
                    // until THIS raster's cap -- its half-width plus the fringe,
                    // in cells at this density -- lies wholly on water
                    // ([`ShoreReach::extra`]). Only at the piece's own ends: a
                    // span the seam split mid-piece meets no shore there.
                    let cells = |h_px: f32| if ppc > 0.0 { (h_px + EDGE_FRINGE_PX) / ppc } else { 0.0 };
                    let carried = |from: (f32, f32), r: &ShoreReach, h_px: f32| -> Option<(f32, f32)> {
                        let x = r.extra(cells(h_px));
                        (x > 0.0).then(|| to_raster((from.0 + r.dir.0 as f32 * x, from.1 + r.dir.1 as f32 * x)))
                    };
                    if let Some(q) = head.filter(|_| s == s0).and_then(|r| carried(run.pts[s], r, hw[0])) {
                        sp.insert(0, q);
                        hw.insert(0, hw[0]);
                        cc.insert(0, cc[0]);
                    }
                    let last = hw.len() - 1;
                    if let Some(q) = tail.filter(|_| e == e0).and_then(|r| carried(run.pts[e - 1], r, hw[last])) {
                        sp.push(q);
                        hw.push(hw[last]);
                        cc.push(cc[last]);
                    }
                    sink(stroke_mesh(&sp, &hw, &cc, view));
                }
                s = e.max(s + 1);
            }
        }
    }
}

/// **The rivers into a raster** (owner, 2026-09-27: *"can we put the rivers
/// into the map again with the same vector approach?"*). RV-2's own strokes --
/// [`stroke_mesh`] over every piece of every run, in draw order, widths from
/// [`river_px_width`] with its 1 px floor -- filled into a
/// [`render::RiverLayer`] of `w x h`. `render::land_color` composites the
/// layer before the Painter styles, the paper and the grade, so a preset
/// reaches the rivers like any other map content. **The deep-zoom tiles** draw
/// their rivers this way, each at its own resolution
/// (`lod_bridge::synthesize_tile_rgba_rivers`), and so does every export
/// (`export_raster::with_export_rivers`) -- through [`rasterize_with`] -- for
/// a look that strokes its rivers. A look that paints them
/// (`river_field::painted`, the shipped default) paints them on the tiles
/// and in the export too, since RIM-7's second pass (2026-10-05), by
/// `river_field::PaintSource::raster`, not by this.
///
/// The preset's own river treatment is applied here: its width multiplier
/// (`river_width`, inside [`river_px_width`]) before the floor, its colour and
/// opacity (`render::river_style_color`) on every vertex. The order-1
/// de-emphasis is [`headwater_deemphasis`] at this raster's density, also inside
/// [`river_px_width`] -- the one seam a zoom rule replaces.
///
/// Culled against the raster's own rectangle; `stroke_mesh` grows each
/// segment's box by its width and fringe first, so a stroke whose centreline
/// runs just outside a tile still paints the pixels it reaches -- the tile
/// halo's job for strokes, and why two tiles either side of a boundary fill
/// their shared edge sample identically (the same segments, the same world
/// position).
///
/// Must never be attached to a render the JS goldens use: those have no river
/// layer by design (`js_reference()`). The exports DO use it since RV-5, per
/// export rectangle (`render::paint_vector_rivers`); a golden fixture passes
/// `render::ExportRivers::default()` and never reaches it. (This sentence
/// said "or the exports" until RIM-7 found it stale, `render::RiverLayer`'s
/// own doc having recorded the RV-5 change.)
#[cfg_attr(not(test), allow(dead_code))] // RIM-7: the tiles and the export call the `_with` form; this is the fans-off identity the tests compare it to.
pub fn rasterize(geom: &RiverGeometry, a: &render::TerrainAppearance, w: usize, h: usize, map: RasterMap) -> render::RiverLayer {
    rasterize_with(geom, None, a, w, h, map)
}

/// **RIM-7: [`rasterize`] with RIM-4's delta fans** (`fans`,
/// `river_delta::delta_fans`) -- the raster the deep-zoom tiles
/// (`lod_bridge::synthesize_tile_rgba_rivers`) and every export
/// (`export_raster::with_export_rivers`) composite, so a delta drawn on the
/// painted screen path is not lost past the deep-zoom switch or in a file.
///
/// The fans' spans are filled **first**, the network's after them, by the
/// same seam ([`river_px_width`]), style and mesh ([`stroke_mesh`]): each
/// triangle composites over what came before, so wherever the network is
/// opaque its pixel is exactly [`rasterize`]'s, and a fan shows only where
/// the network does not reach -- the stroke's form of the painted path's
/// rules (`river_field::build_with` gives a tie to the network's segment;
/// [`rasterize_colour_field_with`] draws the network's own cells last), and
/// the network's own convention for what joins a trunk ([`draw_ranks`]: the
/// tributary before the run it joins; a fan's apex lies inside its trunk).
///
/// The fans are a second geometry rather than runs copied in front of the
/// network so that nothing copies the network: measured on the owner's world
/// (seed 246371, 2048x1311) before this form, the copy was 34.5 MB of point
/// arrays and 16.8 ms on the main thread (`_riverzoom_probe.gd --rim7`,
/// 2026-10-05). `fans = None` is [`rasterize`] exactly: the same spans in the
/// same order. Must never be handed fans the screen does not paint (the gate
/// is `river_delta::fans_drawn`; callers take them from
/// `WorldGen::delta_fans_for`).
pub fn rasterize_with(geom: &RiverGeometry, fans: Option<&RiverGeometry>, a: &render::TerrainAppearance, w: usize, h: usize, map: RasterMap) -> render::RiverLayer {
    rasterize_with_at(geom, fans, a, w, h, map, (0, 0))
}

/// [`rasterize_with`] for the `w x h` window at pixel `origin` of a whole
/// image placed by `map` -- an export band or a snapshot crop
/// (`export_raster::with_export_rivers`). `origin = (0, 0)` is
/// [`rasterize_with`] exactly (subtracting `0.0` is exact).
///
/// **Why an origin rather than a window-relative `map`** (2026-10-18,
/// `_exportoptions_probe.gd` check 4): every mesh vertex is placed in the
/// WHOLE image's pixels first, by the arithmetic the whole-image render uses
/// (centreline, normal and offset alike -- moving the centreline before the
/// offsets were added was measured still 4 pixels off in
/// `export_raster::band_identity_tests`), and only then moved into the window
/// by the integer `origin`. A window-relative offset (`RasterMap::tile` at
/// the band's own origin, as before) rounds each vertex differently from the
/// whole image, so a band's antialiased edge pixels came out a level off the
/// monolithic export.
///
/// The move is exact (Sterbenz-style: `v - n` with `n` an integer below 2^24
/// is representable whenever `n <= 2v`), so a window fills exactly the
/// pixels, weights and order the whole image fills there
/// (`render::RiverLayer::fill_triangles` works on coordinate differences in
/// `f64`), with one disclosed limit: a vertex at a whole-image coordinate
/// below half the origin's (or above the image's top or left edge) is
/// rounded by the move, and it matters only if its segment reaches the
/// window. That needs an origin smaller than about twice a stroke's reach
/// (half-width, fringe and one render step: tens of pixels), which no
/// shipped band plan produces -- a band starts at a multiple of its rows
/// minus the apron, hundreds of rows at 16K and 32K
/// (`render::ExportBandPlan::for_budget`), and every band spans the full
/// width (origin `x = 0`).
#[allow(clippy::too_many_arguments)]
pub fn rasterize_with_at(geom: &RiverGeometry, fans: Option<&RiverGeometry>, a: &render::TerrainAppearance, w: usize, h: usize, map: RasterMap, origin: (usize, usize)) -> render::RiverLayer {
    let mut layer = render::RiverLayer::new(w, h);
    if w == 0 || h == 0 {
        return layer;
    }
    let style = |k: [f32; 4], am: f32| {
        let c = render::river_style_color(a, k);
        [c[0], c[1], c[2], c[3] * am]
    };
    // The mesh -- centreline, normals and every offset vertex -- is built and
    // culled in WHOLE-image pixels (the window is the view), and only the
    // finished vertices are moved into the window: moving the centreline
    // first would round each `p + n * d` at the window's magnitude instead of
    // the image's.
    let (ox, oy) = (origin.0 as f32, origin.1 as f32);
    let view = Some((ox, oy, (w - 1) as f32, (h - 1) as f32));
    let to = |q: (f32, f32)| (map.offset.0 + q.0 * map.scale.0, map.offset.1 + q.1 * map.scale.1);
    let mut fill = |mut m: StripMesh| {
        if origin != (0, 0) {
            for p in m.pts.iter_mut() {
                *p = (p.0 - ox, p.1 - oy);
            }
        }
        layer.fill_triangles(&m.pts, &m.colors, &m.indices);
    };
    if let Some(f) = fans {
        for_each_span(f, a, map.px_per_cell(), 0.0, to, style, view, &mut fill);
    }
    for_each_span(geom, a, map.px_per_cell(), 0.0, to, style, view, &mut fill);
    layer
}

/// The screen width a base-view river stroke can reach, as a width in cells
/// the colour field must cover around it: [`MIN_STROKE_PX`] plus the fringe
/// either side at the lowest screen density the base view is shown at. A
/// fit view puts a `gw`-cell map in ~[`FIELD_VIEW_PX`] screen pixels or
/// more, so a screen pixel is at most `gw / FIELD_VIEW_PX` cells; below 3
/// cells the pad is 3 regardless.
///
/// **Labelled judgement**: 800 px is a lower bound on the map area's width in
/// the shipped shell at 1366 wide (the narrowest desktop density) with both
/// docks open; a narrower view makes strokes at fit zoom reach past the band,
/// where they sample the terrain colour and read thinner, never wrong-coloured.
pub const FIELD_VIEW_PX: f32 = 800.0;

/// The colour field's pad, in cells, each side of a river -- see
/// [`FIELD_VIEW_PX`]. The `3.0` floor is a labelled judgement: it covers a
/// 1 px stroke plus fringes (3 px) at one screen pixel per cell. Pinned by
/// `the_colour_field_pad_covers_the_widest_base_view_stroke`.
pub fn colour_field_pad_cells(gw: usize) -> f32 {
    ((MIN_STROKE_PX + 2.0 * EDGE_FRINGE_PX) * gw as f32 / FIELD_VIEW_PX).max(3.0)
}

/// **The river colour field** for the base map (`WorldGen::river_color_texture`):
/// every river's styled colour and opacity at full coverage, over a band
/// [`colour_field_pad_cells`] wider than the river on each side, at one pixel
/// per cell. `build_color_texture` composites it through the whole style
/// (`render::land_color` and every stage after) into a second texture, and
/// the base view draws RV-2's vector stroke in screen pixels sampling THAT
/// texture: the stroke's shape and antialiasing are the vector's, at the
/// screen's own resolution, and its colour is the style's
/// (`WorldGen::river_view_mesh`). The band is wider than any stroke the base
/// view draws, so the stroke never samples past the river's own colour.
///
/// Opacity only -- no order-1 de-emphasis, which is a question of how the
/// stroke is drawn at a zoom, not of what colour the river is.
///
/// Must never be drawn on screen as it is: it is a colour lookup, far wider
/// than any river, and only the vector stroke decides where river shows.
#[cfg_attr(not(test), allow(dead_code))] // RIM-4: the shell calls the `_with` form; this is the fans-off identity the tests compare it to.
pub fn rasterize_colour_field(geom: &RiverGeometry, a: &render::TerrainAppearance, w: usize, h: usize) -> render::RiverLayer {
    rasterize_colour_field_with(geom, None, a, w, h)
}

/// [`rasterize_colour_field`] with RIM-4's delta fans (`fans`,
/// [`crate::river_delta::delta_fans`]) painted into the same colour field, so
/// a painted fan's pixels sample a river colour instead of the terrain (the
/// field's band is only as wide as the geometry it was drawn from). The fans'
/// band goes first and their own cells next, **then the network's own cells
/// last**: wherever the network itself draws, its colour is exactly what
/// [`rasterize_colour_field`] alone puts there, and a fan can only recolour
/// the band beside it. `fans = None` is [`rasterize_colour_field`] exactly
/// (`river_delta::tests::the_colour_field_gets_the_fans_and_keeps_the_network_as_it_was`). Must never be called
/// with fans unless the painted path is the one drawing them.
pub fn rasterize_colour_field_with(geom: &RiverGeometry, fans: Option<&RiverGeometry>, a: &render::TerrainAppearance, w: usize, h: usize) -> render::RiverLayer {
    let mut layer = render::RiverLayer::new(w, h);
    if w == 0 || h == 0 {
        return layer;
    }
    let view = Some((0.0f32, 0.0f32, (w - 1) as f32, (h - 1) as f32));
    let map = RasterMap::grid();
    let pad = 2.0 * colour_field_pad_cells(w);
    // Opaque in both passes (the preset's ink, full alpha), and the preset's
    // opacity applied once to the finished layer below -- drawn with it, the
    // second pass would compound it over the first on every river's own
    // cells.
    let opacity = render::river_style_color(a, [0.0, 0.0, 0.0, 1.0])[3];
    let style = |k: [f32; 4], _am: f32| {
        let c = render::river_style_color(a, k);
        [c[0], c[1], c[2], 1.0]
    };
    let to = |q: (f32, f32)| (map.offset.0 + q.0 * map.scale.0, map.offset.1 + q.1 * map.scale.1);
    // One pixel per cell, as the raster is, and UNRANKED (`for_each_span_core`'s
    // `ranked` false): every river at full visibility and width, because this is a
    // colour lookup that the painted river samples at every zoom. (Before RZ-2 an
    // order-1 run drew here at the opening view's de-emphasised 0.55x width.)
    //
    // **Two passes.** The padded bands first, then every river again at its
    // own width on top. With one pass a band drawn later in the order -- a
    // headwater running a few cells beside a trunk -- painted over the
    // trunk's own cells, and the base view's trunk took the headwater's
    // colour there: measured 21 levels/channel off the deep-zoom tile's
    // trunk at the same point, which is 1-2 levels when the trunk's own cells
    // are the trunk's (`_rivstyle_probe.gd`, z16).
    for_each_span_core(geom, 0..geom.runs.len(), Walk::Colour, a, 1.0, pad, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    if let Some(f) = fans {
        for_each_span_core(f, 0..f.runs.len(), Walk::Colour, a, 1.0, pad, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
        for_each_span_core(f, 0..f.runs.len(), Walk::Colour, a, 1.0, 0.0, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    }
    for_each_span_core(geom, 0..geom.runs.len(), Walk::Colour, a, 1.0, 0.0, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    if opacity < 1.0 {
        layer.scale(opacity);
    }
    layer
}

/// **RR-3/RR-4's detail field** (Ruling ES): the drawn network's per-point
/// `[white, lip, head]` ([`DrawnRun::detail`]) rasterized at one pixel per cell
/// exactly as [`rasterize_colour_field_with`] lays the colour -- the same two
/// passes (padded band first, then each river at its own width), fans included,
/// so a texel the colour field gives a river's colour holds that river's
/// detail. Premultiplied like every [`render::RiverLayer`]: a reader divides by
/// alpha and reads [`crate::river_realism::DETAIL_NONE`] where the alpha is 0.
/// The screen reads it as `WorldGen::river_detail_texture`; the tiles and the
/// export through `river_field::PaintSource`. `None` when no run carries any
/// detail (nothing to draw, so no texture is built at all).
pub fn rasterize_detail_field(geom: &RiverGeometry, fans: Option<&RiverGeometry>, a: &render::TerrainAppearance, w: usize, h: usize) -> Option<render::RiverLayer> {
    if w == 0 || h == 0 || !geom.runs.iter().any(|r| !r.detail.is_empty()) {
        return None;
    }
    let mut layer = render::RiverLayer::new(w, h);
    let view = Some((0.0f32, 0.0f32, (w - 1) as f32, (h - 1) as f32));
    let map = RasterMap::grid();
    let pad = 2.0 * colour_field_pad_cells(w);
    let style = |k: [f32; 4], _am: f32| k;
    let to = |q: (f32, f32)| (map.offset.0 + q.0 * map.scale.0, map.offset.1 + q.1 * map.scale.1);
    for_each_span_core(geom, 0..geom.runs.len(), Walk::Detail, a, 1.0, pad, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    if let Some(f) = fans {
        for_each_span_core(f, 0..f.runs.len(), Walk::Detail, a, 1.0, pad, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
        for_each_span_core(f, 0..f.runs.len(), Walk::Detail, a, 1.0, 0.0, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    }
    for_each_span_core(geom, 0..geom.runs.len(), Walk::Detail, a, 1.0, 0.0, to, style, view, |m| layer.fill_triangles(&m.pts, &m.colors, &m.indices));
    Some(layer)
}

/// The detail values at pixel `(x, y)` of a detail field
/// ([`rasterize_detail_field`]), un-premultiplied; [`crate::river_realism::DETAIL_NONE`]
/// where the field holds no river. The one reader the screen texture's bytes
/// and the tiles' bilinear read share.
pub fn detail_px(layer: &render::RiverLayer, x: usize, y: usize) -> [f32; 3] {
    match layer.at(x, y) {
        // The layer holds premultiplied colour on `land_color`'s 0..=255 scale
        // and alpha in 0..=1 (`RiverLayer::fill_triangles`).
        // Quantised to the screen texture's eight bits (`build_color_texture`
        // stores RGBA8), so a tile reads the very value the GPU does and a
        // full-weight head is exactly 1, not 1 - 1e-7.
        Some(c) if c[3] > 1e-6 => {
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
            [q(c[0] / (255.0 * c[3])), q(c[1] / (255.0 * c[3])), q(c[2] / (255.0 * c[3]))]
        }
        _ => crate::river_realism::DETAIL_NONE,
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The Layers panel's Rivers switch: whether the base view draws its
    /// river stroke ([`Self::river_view_mesh`]) and the deep-zoom tiles draw
    /// theirs (painted or stroked, RIM-7). The tile cache key carries it (`lod_cache_key`); the
    /// caller redraws the overlay and invalidates the tiles
    /// (`viewport_host.gd::set_layer_visible`). The base texture itself
    /// never holds a river, so it is not re-rendered. Must never change any
    /// generated data: it is a view switch.
    #[func]
    fn set_rivers_in_map(&mut self, shown: bool) {
        self.rivers_in_map = shown;
    }

    /// Read-back for [`Self::set_rivers_in_map`], for the Layers checkbox
    /// (`viewport_host.gd::layer_visible`). Reads only.
    #[func]
    fn rivers_in_map(&self) -> bool {
        self.rivers_in_map
    }

    /// **The base view's rivers** (below the deep-zoom switch): RV-2's
    /// stroke in SCREEN pixels, one triangle list, each vertex carrying the
    /// UV of its own ground position in the map texture, for
    /// `map_overlay.gd::_draw_rivers` to draw textured with
    /// [`Self::river_color_texture`]. So the shape, the width, the 1 px floor
    /// and the antialiasing are the vector's at the screen's resolution --
    /// smooth at fit zoom on any grid, which the one-texel-per-cell raster
    /// was not (coordinator, 2026-09-27) -- and the colour is the style's.
    ///
    /// - `scale`, `offset`: grid to screen, `screen = offset + point * scale`
    ///   (`map_overlay.gd`'s own `_point_to_screen` times its crisp `k`).
    /// - `view`: the visible screen rectangle; segments missing it are culled.
    ///
    /// Width and visibility go through [`river_px_width`] at the screen's own
    /// pixels per cell, exactly as a tile's go through it at the tile's.
    /// Vertex colour is white at the seam's alpha (the order-1 de-emphasis);
    /// the preset's opacity is already in the colour texture. Empty (all
    /// three arrays) with the Rivers layer off, before any world, and for a
    /// loaded save. Must never be called mid-generation (the bridge's
    /// wrapper refuses, for the `Gd<T>::bind()` reason `get_rivers()` has).
    #[func]
    fn river_view_mesh(&self, scale: Vector2, offset: Vector2, view: Rect2) -> VarDictionary {
        self.river_view_mesh_range(scale, offset, view, 0..usize::MAX)
    }

    /// [`Self::river_view_mesh`] for the runs `first .. first + count` of the
    /// network only (clamped to it; negative arguments read as 0), in draw
    /// order -- one CHUNK of the base view's stroke. `map_overlay.gd`'s layer
    /// cache (2026-09-28, Ruling BP's 16.7 ms bar) rebuilds the stroke after a
    /// zoom a few chunks a frame, each chunk its own canvas item drawn in
    /// chunk order, instead of the whole ~24 ms mesh inside one frame.
    /// Consecutive ranges covering [`Self::river_run_count`] give exactly the
    /// triangles of one whole call, in the same order (each chunk's indices
    /// are its own, from 0). Same refusals and empties as the whole call.
    #[func]
    fn river_view_mesh_runs(&self, scale: Vector2, offset: Vector2, view: Rect2, first: i64, count: i64) -> VarDictionary {
        let lo = first.max(0) as usize;
        let hi = lo.saturating_add(count.max(0) as usize);
        self.river_view_mesh_range(scale, offset, view, lo..hi)
    }

    /// How many runs the base view's stroke has ([`RiverGeometry::runs`]),
    /// the range [`Self::river_view_mesh_runs`] chunks over. 0 with no
    /// network (before any world, a loaded save). Reads only.
    #[func]
    fn river_run_count(&self) -> i64 {
        self.river_geometry().map_or(0, |g| g.runs.len() as i64)
    }

    /// **RZ-6 (Ruling EN item 4): is a river DRAWN within `radius_cells` of
    /// `(gx, gy)` at `ppc` screen pixels per grid cell?** The pick calls this
    /// beside `river_at` and refuses a river the zoom rule hides, so a click
    /// never selects what the map does not show. `true` when there is no
    /// network to ask (never hides a river for lack of data) and regardless of
    /// the Rivers layer switch, which is not what hides a pick. Reads only.
    #[func]
    fn river_visible_near(&self, gx: f64, gy: f64, radius_cells: f64, ppc: f64) -> bool {
        self.river_geometry_any().is_none_or(|g| visible_near(&g, gx, gy, radius_cells, ppc as f32))
    }

    /// **RZ-7 measurement: the rank sort's cost.** Rebuilds the traced network `repeats` times (`river_draws(1)`, which
    /// ranks every run) and returns the milliseconds the `visibility_ranks` call alone took in each, then the whole
    /// `river_draws` build in each, as `{rank_ms: [..], draws_ms: [..]}`. Wall-clock on whatever machine runs it.
    /// Read-only; for `_riverzoom_probe.gd`.
    #[func]
    fn river_rank_cost(&self, repeats: i64) -> VarDictionary {
        let (mut rank, mut whole) = (PackedFloat32Array::new(), PackedFloat32Array::new());
        for _ in 0..repeats.clamp(1, 20) {
            let t = std::time::Instant::now();
            let _ = self.river_draws(1);
            whole.push((t.elapsed().as_secs_f64() * 1e3) as f32);
            rank.push((crate::LAST_RANK_NS.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e6) as f32);
        }
        let mut d = VarDictionary::new();
        d.set("rank_ms", &rank);
        d.set("draws_ms", &whole);
        d
    }

    /// **RZ-3 measurement** ([`visibility_stats`]): `{total, visible, full, gone_vs_prev, fragments}` in grid cells for the
    /// drawn network at `ppc`, `gone_vs_prev` against `ppc_prev` (0 or less: not asked). Empty when there is no network.
    /// Read-only; for `_riverzoom_probe.gd`, nothing in the shell calls it.
    #[func]
    fn river_visibility_stats(&self, ppc: f64, ppc_prev: f64) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(g) = self.river_geometry_any() {
            let (fit, start) = scale();
            let (t, v, f, gone, fr) = visibility_stats(&g, ppc as f32, ppc_prev as f32, fit, start);
            d.set("fit_ppc", fit as f64);
            d.set("start_share", start as f64);
            d.set("total", t); d.set("visible", v); d.set("full", f); d.set("gone_vs_prev", gone); d.set("fragments", fr as i64);
        }
        d
    }
}

/// **RZ-3 measurement (Ruling EN): what the visibility rule draws at `ppc`**, read from the drawn network
/// itself, in grid cells. A segment (two neighbouring points of one piece) counts as *visible* when
/// [`river_visibility`] of its midpoint rank is at least [`PICK_MIN_VISIBILITY`], the same half-opacity
/// line the pick uses. Returns `(total_len, visible_len, full_len, gone_vs_prev, fragments)`:
/// drawn length of every piece; length visible at `ppc`; length at full alpha (>= 0.99); the length
/// visible at `ppc_prev` but NOT at `ppc` (the "no previously visible river is gone" count, 0 when
/// `ppc_prev <= 0`); and the number of pieces whose visible
/// part is a nonzero stretch under 3 cells while the piece is longer (the research's "isolated fragment
/// of fewer than 3 cells" bar). Labelled proxies, measuring the law over the real geometry, never a
/// replacement for the pixels. Reads only; an unranked run counts as fully visible, as it is drawn.
pub fn visibility_stats(geom: &RiverGeometry, ppc: f32, ppc_prev: f32, fit: f32, start: f32) -> (f64, f64, f64, f64, usize) {
    let (mut total, mut vis, mut full, mut gone, mut frags) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0usize);
    for run in &geom.runs {
        let pieces: Vec<(usize, usize)> = if run.pieces.is_empty() { vec![(0, run.pts.len())] } else { run.pieces.clone() };
        for (a, b) in pieces {
            let (mut plen, mut pvis) = (0.0f64, 0.0f64);
            for k in a..b.saturating_sub(1) {
                let (p, q) = (run.pts[k], run.pts[k + 1]);
                let len = (((q.0 - p.0) as f64).powi(2) + ((q.1 - p.1) as f64).powi(2)).sqrt();
                let u = if run.ranks.is_empty() { f32::NAN } else { 0.5 * (run.ranks.get(k).copied().unwrap_or(0.0) + run.ranks.get(k + 1).copied().unwrap_or(0.0)) };
                let al = river_visibility_at(u, ppc, fit, start);
                plen += len;
                if al >= PICK_MIN_VISIBILITY {
                    pvis += len;
                }
                if al >= 0.99 {
                    full += len;
                }
                if ppc_prev > 0.0 && river_visibility_at(u, ppc_prev, fit, start) >= PICK_MIN_VISIBILITY && al < PICK_MIN_VISIBILITY {
                    gone += len;
                }
            }
            total += plen;
            vis += pvis;
            if pvis > 0.0 && pvis < 3.0 && plen > pvis + 1e-6 {
                frags += 1;
            }
        }
    }
    (total, vis, full, gone, frags)
}

/// The base view's stroke over the runs `runs` as flat arrays -- the whole of
/// `WorldGen::river_view_mesh`'s work, kept free of Godot types so a unit test
/// can compare a chunked build with a whole one. `points` in screen pixels,
/// `colors` white at the seam's alpha, `uvs` into the `gw x gh` colour
/// texture, `indices` from 0 into this call's own `points`.
pub struct ViewMesh {
    pub points: Vec<(f32, f32)>,
    pub colors: Vec<[f32; 4]>,
    pub uvs: Vec<(f32, f32)>,
    pub indices: Vec<i32>,
}

/// See [`ViewMesh`]. `scale`/`offset`/`view` are `WorldGen::river_view_mesh`'s
/// own arguments, as tuples.
#[allow(clippy::too_many_arguments)]
pub fn view_mesh(
    geom: &RiverGeometry,
    a: &render::TerrainAppearance,
    gw: usize,
    gh: usize,
    scale: (f32, f32),
    offset: (f32, f32),
    view: (f32, f32, f32, f32),
    runs: std::ops::Range<usize>,
) -> ViewMesh {
    let mut out = ViewMesh { points: Vec::new(), colors: Vec::new(), uvs: Vec::new(), indices: Vec::new() };
    let (gw, gh) = (gw.max(1) as f32, gh.max(1) as f32);
    let ppc = (scale.0 * scale.1).abs().sqrt();
    let to = |q: (f32, f32)| (offset.0 + q.0 * scale.0, offset.1 + q.1 * scale.1);
    let (sx, sy) = (if scale.0 != 0.0 { scale.0 } else { 1.0 }, if scale.1 != 0.0 { scale.1 } else { 1.0 });
    for_each_span_in(geom, runs, a, ppc, 0.0, to, |_, am| [1.0, 1.0, 1.0, am], Some(view), |m| {
        let b = out.points.len() as i32;
        for q in &m.pts {
            out.points.push(*q);
            // Back to river space, then to the texture's UV: texel
            // `x` spans `[x, x+1]` of river space.
            out.uvs.push(((q.0 - offset.0) / sx / gw, (q.1 - offset.1) / sy / gh));
        }
        out.colors.extend(m.colors.iter().copied());
        out.indices.extend(m.indices.iter().map(|&i| b + i));
    });
    out
}

impl WorldGen {
    /// The shared body of [`Self::river_view_mesh`] and
    /// [`Self::river_view_mesh_runs`]: [`view_mesh`] into Godot arrays.
    fn river_view_mesh_range(&self, scale: Vector2, offset: Vector2, view: Rect2, runs: std::ops::Range<usize>) -> VarDictionary {
        let m = match self.river_geometry() {
            Some(g) => view_mesh(&g, &self.appearance(), self.gw as usize, self.gh as usize, (scale.x, scale.y), (offset.x, offset.y),
                (view.position.x, view.position.y, view.size.x, view.size.y), runs),
            None => ViewMesh { points: Vec::new(), colors: Vec::new(), uvs: Vec::new(), indices: Vec::new() },
        };
        let p: Vec<Vector2> = m.points.iter().map(|q| Vector2::new(q.0, q.1)).collect();
        let uv: Vec<Vector2> = m.uvs.iter().map(|q| Vector2::new(q.0, q.1)).collect();
        let c: Vec<Color> = m.colors.iter().map(|k| Color::from_rgba(k[0], k[1], k[2], k[3])).collect();
        vdict! {
            "points" => &PackedVector2Array::from(p.as_slice()),
            "colors" => &PackedColorArray::from(c.as_slice()),
            "uvs" => &PackedVector2Array::from(uv.as_slice()),
            "indices" => &PackedInt32Array::from(m.indices.as_slice()),
        }
    }
}

#[godot_api(secondary)]
impl WorldGen {

    /// The last river colour field's size: `covered` pixels and the
    /// `allocated_bytes` its sparse blocks hold (`render::RiverLayer`). A
    /// probe's memory reading; nothing in the shell reads it.
    #[func]
    fn river_field_stats(&self) -> VarDictionary {
        let (c, b) = self.river_field_stats.get();
        vdict! { "covered" => c as i64, "allocated_bytes" => b as i64 }
    }

    /// The base map with every river drawn at full coverage in its styled
    /// colour ([`rasterize_colour_field`] through `render::land_color` and
    /// every stage after), built by the last `build_color_texture`. The base
    /// view's river stroke is textured with it ([`Self::river_view_mesh`]).
    /// `null` for a loaded save and before any world. Must never be shown
    /// on its own: every pixel near a river carries river colour.
    #[func]
    fn river_color_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_color_tex.borrow().clone()
    }

    /// **Water above rivers, in the base view** (owner, 2026-09-27: *"the
    /// ocean texture should be drawn above the river graphic"*): a `gw x gh`
    /// `L8` texture, 255 on every cell the map texture draws as water
    /// (`drawn_water_classification() != 0` -- the classification
    /// `render::cell_color` draws its ocean and lakes from), 0 on land. Built
    /// by the last `build_color_texture` beside [`Self::river_color_texture`].
    ///
    /// `map_overlay.gd::_draw_rivers` hands it to the stroke's shader, which
    /// samples it NEAREST at the stroke's own UV -- the same texel the base
    /// map's nearest-filtered `TextureRect` shows at that screen pixel -- and
    /// discards the stroke there. So the river is hidden exactly on the pixels
    /// drawn as water, and the end carried into the water
    /// ([`extend_shore_ends`]) never shows. `null` whenever the river colour
    /// texture is (a loaded save, before any world). Must never be drawn
    /// itself.
    ///
    /// **Since RV-4 (2026-09-27) the stroke's shader uses this only as the
    /// fallback**: when the map draws its smooth shoreline
    /// ([`Self::shore_field_texture`]) the shader hides the stroke under that
    /// water instead, and this mask stays the classification the probes read
    /// open water from (`_rivstyle_probe.gd` section M, `_shorestep_probe.gd`).
    #[func]
    fn river_water_mask(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_water_mask_tex.borrow().clone()
    }

    /// **RV-4: the base map's smooth shoreline** -- a `gw x gh` half-float
    /// (`RH`) texture of `render::shore_field`: per cell, the water surface
    /// minus the ground, positive on every cell the map draws as water and
    /// negative on every land cell, so its bilinear interpolation crosses zero
    /// on a sub-cell shoreline (the height field's own coastline at sea level,
    /// a lake's pooled surface on a lake shore). Built by the last
    /// `build_color_texture`, beside the map texture it describes.
    ///
    /// `viewport_host.gd::_apply_shore_field` gives it to the base map's
    /// `map_shore.gdshader`, which redraws only the pixels between a water and
    /// a land cell centre along that contour, antialiased; the river stroke's
    /// shader (`river_under_water.gdshader`) reads the same field so the water
    /// still sits above the river. `null` for a look drawing the reference's
    /// cell coast (`TerrainAppearance::smooth_shores` false) and before any
    /// world. Must never be drawn itself, nor read as a classification.
    #[func]
    fn shore_field_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.shore_field_tex.borrow().clone()
    }

    /// **RIM-1: the river as water in the base map's own pixels** -- a
    /// half-float RGBA texture (`river_field::build`), `gw * scale` by
    /// `gh * scale` texels, `scale` 2 or 1 (see `river_field`'s module doc for
    /// the channels): per texel the distance in cells to the nearest drawn
    /// river centreline, that river's half-width, and its order-1 weight.
    /// Built by the last `build_color_texture` beside the shore field it
    /// merges into. `map_shore.gdshader` paints the river from it with the
    /// shore's own antialiased edge (`river_color_texture` supplies the
    /// colour), `viewport_host.gd::_apply_river_paint` hands it over.
    ///
    /// `null` when the look keeps the stroke (`rivers_as_water` or
    /// `smooth_shores` off), for a loaded save, before any world, and for a
    /// grid over `river_field::MAX_TEXELS` -- in every such case the vector
    /// stroke is drawn, as before ([`Self::rivers_painted`]). Must never be
    /// drawn itself.
    #[func]
    fn river_field_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_field_tex.borrow().clone()
    }

    /// **RR-3/RR-4 (Ruling ES): the painted river's detail texture** -- `gw x
    /// gh` RGBA8, R a point's white water, G a fall's lip mark, B its head ramp
    /// (255 = full weight), the drawn network's [`DrawnRun::detail`] rasterized
    /// as the colour field is ([`rasterize_detail_field`]). `map_shore.gdshader`
    /// reads it with `river_detail_on`; `null` when the river is not painted or
    /// no run carries detail (the shader then draws no fade, white water or
    /// fall). Built by the last `build_color_texture`. Must never be drawn itself.
    #[func]
    fn river_detail_texture(&self) -> Option<Gd<godot::classes::ImageTexture>> {
        self.river_detail_tex.borrow().clone()
    }

    /// Whether the base map paints the rivers itself (a river field and the
    /// shore field both built), which is the one condition under which
    /// `map_overlay.gd` stops drawing the vector stroke (RIM-6). Hit-testing
    /// (`get_rivers`, `river_catchment`, the picks) never reads this: it is
    /// geometry, not drawing. The Rivers layer switch is not an input -- off,
    /// the shader paints nothing and the stroke is empty either way.
    #[func]
    fn rivers_painted(&self) -> bool {
        self.river_field_tex.borrow().is_some() && self.shore_field_tex.borrow().is_some()
    }

    /// The shader's river uniforms in one read: `{width, bank, bank_color}`.
    /// `width` is the preset's river width multiplier the field was built for
    /// (`river_width_factor`); `{}` when no field. The shader takes the SAME
    /// number the build used, so a width slider rebuilds the field with the
    /// colour texture rather than leaving the two to disagree.
    ///
    /// **RIM-2**: `bank` is the live preset's bank-outline opacity
    /// ([`render::TerrainAppearance::river_bank`], clamped to 0..1; `0.0` = off,
    /// the default) and `bank_color` its ink, `river_ink_r/g/b` as a 0..1
    /// `Vector3`. Both are read from the current appearance each call, not
    /// from the field's cache key: the outline is a shader-only treatment, so
    /// changing it must not rebuild the field. The ink is a real colour even
    /// when `bank` is 0 (the shader never reads it then) -- never a sentinel
    /// standing in for "no outline".
    #[func]
    fn river_paint_params(&self) -> VarDictionary {
        if self.river_field_tex.borrow().is_none() {
            return VarDictionary::new();
        }
        let a = self.appearance();
        let ink = |v: f64| (v / 255.0).clamp(0.0, 1.0) as f32;
        vdict! {
            "width" => self.river_field_width.get() as f64,
            "bank" => a.river_bank.clamp(0.0, 1.0),
            "bank_color" => Vector3::new(ink(a.river_ink_r), ink(a.river_ink_g), ink(a.river_ink_b)),
            "fit_ppc" => scale().0 as f64,
            "open_start" => scale().1 as f64,
            // RR-2 (Ruling ES): the look's translucency and arid-floodplain strengths,
            // shader-only like `bank` (read live, never part of the field's key).
            "translucency" => a.river_translucency.clamp(0.0, 1.0),
            "floodplain_arid" => a.river_floodplain_arid.clamp(0.0, 1.0),
            // Ruling ES RR-2 part 3: the wet bank's strength, shader-only like `bank`.
            "wet_bank" => a.river_wet_bank.clamp(0.0, 1.0),
        }
    }

    /// **Ruling EQ item 4: the live window the river opening share is taken in** (owner, 2026-11-11: "The river
    /// opening share follows the live window, not a fixed reference window"). `w` x `h` is the map view's size in
    /// pixels. Sets the visibility law's fit at once (`set_scale`), so the next shader parameters
    /// (`river_paint_params`) and every tile built after it read it; the deep-zoom key carries it (`vf`), so the
    /// shell must drop its live tiles (`invalidate_lod_tiles`) for a change to show there. Returns whether the fit
    /// moved (a resize that keeps the fit, or a non-positive size, changes nothing and returns false). Never saved.
    #[func]
    fn set_river_view_size(&self, w: f64, h: f64) -> bool {
        let v = (w as f32, h as f32);
        if !(v.0 > 0.0 && v.1 > 0.0) {
            return false;
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let before = fit_ppc_in(self.river_view_px.get(), gw, gh);
        self.river_view_px.set(v);
        let after = fit_ppc_in(v, gw, gh);
        if after == before {
            return false;
        }
        set_scale(after, start_share(self.map_width_km as f32));
        true
    }

    /// **RIM-4's single off switch**: whether the painted river draws delta
    /// fans (`river_delta`) -- a few short distributaries at the mouth of each
    /// large river -- on the screen's painted path. `true` is the default
    /// render path. `false` is exactly the painted river before RIM-4: the
    /// field and the colour field are built from the network alone, bit for
    /// bit (`river_delta::tests::the_off_switch_is_the_plain_field`). The next
    /// repaint (`generate`, a look change) applies it; this does not repaint by
    /// itself. A view setting: never saved, never a world field.
    ///
    /// RIM-7: the same switch governs the deep-zoom tiles and the export,
    /// which stroke the fans before the network ([`rasterize_with`]) --
    /// `false` hands both no fans, exactly their pre-RIM-7 input. The tiles'
    /// cache key carries it (`lod_cache_key`'s `dl`), so the
    /// next tile request after a repaint draws the new state; the shell must
    /// still repaint and drop its live tiles (`invalidate_lod_tiles`) for the
    /// change to show.
    #[func]
    fn set_river_deltas(&self, on: bool) {
        self.river_delta_off.set(!on);
    }

    /// **Ruling ER part B's probe switch**: `on = false` draws the rivers
    /// without the display meander (`river_meander`), for a before/after
    /// frame. The next repaint rebuilds every river raster (the switch is in
    /// the network's cache key). Diagnostic; nothing in the shell calls it,
    /// and it must never be wired to the UI or saved.
    #[func]
    fn set_river_meander(&self, on: bool) {
        self.river_meander_off.set(!on);
    }

    /// **RR-1's probe knob** (Ruling ES item 1, *"Show me 1 and 2 cella"*): the
    /// full width in cells of the world's largest drawn river
    /// (`river_realism::W_MAX_CELLS` 1.0 by default), for the owner's
    /// comparison frames. A value that is not a positive finite number is
    /// refused (returns `false`, nothing changes) rather than drawn. The next
    /// repaint rebuilds every river raster (the value is in the network's
    /// cache key); the shell must still repaint and drop live tiles. A probe
    /// switch: nothing in the shell calls it, and it is never saved.
    #[func]
    fn set_river_width_max_cells(&self, w: f64) -> bool {
        if !(w.is_finite() && w > 0.0) {
            return false;
        }
        self.river_width_max_cells.set(w);
        true
    }

    /// **RR-3/RR-4's probe switch**: `on = false` draws the rivers with no head
    /// fade, white water or fall (`DrawnRun::detail` empty), the "before" of
    /// their frames. In the network's cache key. Never wired to the UI or saved.
    #[func]
    fn set_river_realism_marks(&self, on: bool) {
        self.river_marks_off.set(!on);
    }

    /// **The drawn water's playa count** (diagnostic, for `_riverzoom_probe.gd --fu-frames`):
    /// `playa_cells` (the mask's set cells; the key is omitted when the mask is absent, i.e. the balance is off
    /// or the world is a loaded save -- never a plausible 0), `lake_cells` (class 2) and `fill_len`
    /// (`WaterBodies::fill_level`'s length). Empty with no world.
    #[func]
    fn playa_stats(&self) -> VarDictionary {
        let Some(b) = self.drawn_water_bodies() else { return VarDictionary::new() };
        let mut d = vdict! {
            "lake_cells" => b.classification.iter().filter(|&&c| c == 2).count() as i64,
            "fill_len" => b.fill_level.len() as i64,
        };
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if !b.playa.is_empty() {
            d.set("playa_cells", b.playa.iter().filter(|&&c| c != 0).count() as i64);
            // The densest 16 x 16 block of the mask, and its playa cell nearest the block's centre: where a probe frames the salt flat.
            if gw > 0 && b.playa.len() == gw * gh {
                let bw = gw.div_ceil(16);
                let mut count = vec![0u32; bw * gh.div_ceil(16)];
                for (i, &p) in b.playa.iter().enumerate() {
                    if p != 0 {
                        count[(i / gw / 16) * bw + (i % gw) / 16] += 1;
                    }
                }
                if let Some((bi, &n)) = count.iter().enumerate().max_by_key(|&(_, &n)| n).filter(|&(_, &n)| n > 0) {
                    let (cx, cy) = (((bi % bw) * 16 + 8) as f64, ((bi / bw) * 16 + 8) as f64);
                    let best = (0..b.playa.len()).filter(|&i| b.playa[i] != 0).min_by(|&a, &c| ((a % gw) as f64 - cx).hypot((a / gw) as f64 - cy).total_cmp(&((c % gw) as f64 - cx).hypot((c / gw) as f64 - cy)));
                    if let Some(i) = best {
                        d.set("playa_target", Vector2::new((i % gw) as f32 + 0.5, (i / gw) as f32 + 0.5));
                        d.set("playa_block_cells", n as i64);
                    }
                }
            }
        }
        // The deepest above-sea lake cell (`fill_level - field`), where RR-5's tone is strongest.
        if let Some(crate::WorldSource::Generated(ws)) = self.source.as_ref() {
            if gw > 0 && b.fill_level.len() == gw * gh && ws.field.len() == gw * gh {
                let deepest = (0..gw * gh).filter(|&i| b.classification[i] == 2 && f64::from(ws.field[i]) > self.sea_level).max_by(|&a, &c| (b.fill_level[a] - ws.field[a]).total_cmp(&(b.fill_level[c] - ws.field[c])));
                if let Some(i) = deepest {
                    d.set("lake_target", Vector2::new((i % gw) as f32 + 0.5, (i / gw) as f32 + 0.5));
                    d.set("lake_depth_units", f64::from(b.fill_level[i] - ws.field[i]) / cartalith_civ::LAKE_DEPTH);
                }
            }
        }
        d
    }

    /// **RR-4's counts from the last network build** (diagnostic, for
    /// `_riverzoom_probe.gd --rr`): `white_points` (traced points marked as
    /// white water), `falls`, `falls_knick`, `falls_hanging`, `rock` (whether
    /// the world had a rock column to read knickpoints from), and `w_max_cells`
    /// (RR-1's scale in force). Builds the network if it is not cached.
    #[func]
    fn river_realism_stats(&self) -> VarDictionary {
        // Building the geometry runs `river_draws`, which records the counts.
        let _ = self.river_geometry_any();
        let (w, f, k, h, rock) = self.river_rr_counts.get();
        vdict! {
            "white_points" => w as i64,
            "falls" => f as i64,
            "falls_knick" => k as i64,
            "falls_hanging" => h as i64,
            "rock" => rock,
            "w_max_cells" => self.river_width_max_cells.get(),
        }
    }

    /// Whether the painted river draws delta fans ([`Self::set_river_deltas`]);
    /// `true` by default. This is the switch, not whether the current world
    /// has any fan -- `river_delta_stats` answers that.
    #[func]
    fn river_deltas(&self) -> bool {
        !self.river_delta_off.get()
    }

    /// **Straight river runs, measured by cause** (owner, 2026-11-11: *"Investigate why sometimes we still get
    /// straight lines for rivers"*; `DELTA_GEOMETRY_RESEARCH.md` section 11), for a probe:
    /// `river_straight::straight_stats` over each stage of the drawn river, so an ablation shows which stage makes a
    /// run straight. Keys `<stage>_total`, `_straight`, `_count`, `_axis`, `_longest` (cells) for: `traced` (the
    /// D8 cell path, `rivers_now(1)`), `traced_const` (its runs of one repeated step, the pure D8 signature, measured
    /// with tolerance 0), `spline` (a Catmull-Rom through every traced cell, no simplification), `rdp` (the shipped
    /// curve: `river_render_polyline`, simplification then spline, no pins), `drawn` (the drawn pieces as the
    /// rasters stroke them) and `drawn_open` (their points visible at the opening fit view by Ruling EN's law), and
    /// `fans` (the delta fans, when built). `min_len_cells` and `tol_cells` are the metric's (a stretch at least
    /// that long whose points all lie within that distance of its chord). Diagnostic; nothing in the shell reads it.
    #[func]
    fn river_straightness(&self, min_len_cells: f64, tol_cells: f64) -> VarDictionary {
        use crate::river_straight::{straight_stats, StraightStats};
        let mut d = VarDictionary::new();
        let mut put = |k: &str, s: StraightStats| {
            d.set(format!("{k}_total").as_str(), s.total);
            d.set(format!("{k}_straight").as_str(), s.straight);
            d.set(format!("{k}_count").as_str(), s.count as i64);
            d.set(format!("{k}_axis").as_str(), s.axis);
            d.set(format!("{k}_longest").as_str(), s.longest);
        };
        let rivers = self.rivers_now(1);
        let traced: Vec<&[(f64, f64)]> = rivers.iter().map(|r| r.pts.as_slice()).collect();
        put("traced", straight_stats(traced.iter().copied(), min_len_cells, tol_cells));
        put("traced_const", straight_stats(traced.iter().copied(), min_len_cells, 1e-9));
        let spline: Vec<Vec<(f64, f64)>> = rivers.iter().map(|r| crate::way_render_polyline(&r.pts, &[]).0).collect();
        put("spline", straight_stats(spline.iter().map(|v| v.as_slice()), min_len_cells, tol_cells));
        let rdp: Vec<Vec<(f64, f64)>> = rivers.iter().map(|r| crate::river_render_polyline(&r.pts, |_| false)).collect();
        put("rdp", straight_stats(rdp.iter().map(|v| v.as_slice()), min_len_cells, tol_cells));
        if let Some(g) = self.river_geometry_any() {
            let (fit, _) = scale();
            let mut drawn: Vec<Vec<(f64, f64)>> = Vec::new();
            let mut open: Vec<Vec<(f64, f64)>> = Vec::new();
            for r in &g.runs {
                for &(a, b) in &r.pieces {
                    let b = b.min(r.pts.len());
                    drawn.push(r.pts[a..b].iter().map(|p| (p.0 as f64, p.1 as f64)).collect());
                    let mut cur: Vec<(f64, f64)> = Vec::new();
                    for k in a..b {
                        let u = r.ranks.get(k).copied().unwrap_or(0.0);
                        if river_visibility(u, fit) > 0.0 {
                            cur.push((r.pts[k].0 as f64, r.pts[k].1 as f64));
                        } else if !cur.is_empty() {
                            open.push(std::mem::take(&mut cur));
                        }
                    }
                    if !cur.is_empty() {
                        open.push(cur);
                    }
                }
            }
            put("drawn", straight_stats(drawn.iter().map(|v| v.as_slice()), min_len_cells, tol_cells));
            put("drawn_open", straight_stats(open.iter().map(|v| v.as_slice()), min_len_cells, tol_cells));
        }
        if let Some(f) = self.river_delta_cache.borrow().as_ref().map(|c| c.1.clone()) {
            let fans: Vec<Vec<(f64, f64)>> = f.runs.iter().map(|r| r.pts.iter().map(|p| (p.0 as f64, p.1 as f64)).collect()).collect();
            put("fans", straight_stats(fans.iter().map(|v| v.as_slice()), min_len_cells, tol_cells));
        }
        d
    }

    /// **Parallel river combs, measured on the drawn map** (owner, 2026-11-13: *"Still see some heavy combing"*;
    /// `DELTA_GEOMETRY_RESEARCH.md` section 14), for a probe. `river_straight::comb_stats` and `straight_stats`
    /// (stretches of at least 8 cells within 0.5 cells of their chord: the display meander moves a ruler line by
    /// 0.3 cells, so 0.25 would hide it) over `traced` (every traced river, `rivers_now(1)`) and over `z<zoom>`,
    /// for each camera zoom of `zooms` (a multiple of the opening fit view, as the readout's `zoom NN%` / the
    /// fit's): the drawn pieces' points that Ruling EN's law draws at that zoom at half strength or more
    /// (`river_visibility >= 0.5`). `window` (`x0, y0, x1, y1` in cells; empty for the whole map) keeps only
    /// the points inside it, splitting a line where it leaves. Lines are split where they cross a wrapped
    /// world's seam. `traced_lake` is the traced network where it lies on a cell the map draws as lake, so a drawn
    /// total that falls between two arms can be told apart as rivers a new lake covers or rivers the law ranks out
    /// (verifier finding, 2026-11-13). Keys per stage: `_total`, `_comb`, `_comb_runs`, `_comb_longest`, `_straight`,
    /// `_straight_longest` (cells). A stage with nothing drawn has `_total` 0 and no other key. `{}` with no
    /// rivers. Diagnostic; nothing in the shell reads it.
    #[func]
    fn river_comb(&self, zooms: PackedFloat32Array, window: PackedFloat32Array) -> VarDictionary {
        use crate::river_straight::{comb_stats, straight_stats};
        let mut d = VarDictionary::new();
        let win = window.as_slice();
        let inside = |p: (f64, f64)| win.len() != 4 || (p.0 >= win[0] as f64 && p.1 >= win[1] as f64 && p.0 <= win[2] as f64 && p.1 <= win[3] as f64);
        // Cut every line at the window's edge and at a wrapped seam (a step of more than 2.5 cells).
        let cut = |lines: Vec<Vec<(f64, f64)>>| -> Vec<Vec<(f64, f64)>> {
            let mut out = Vec::new();
            for l in lines {
                let mut cur: Vec<(f64, f64)> = Vec::new();
                for p in l {
                    let jump = cur.last().is_some_and(|q: &(f64, f64)| (p.0 - q.0).abs() > 2.5);
                    if !inside(p) || jump {
                        if cur.len() > 1 {
                            out.push(std::mem::take(&mut cur));
                        } else {
                            cur.clear();
                        }
                    }
                    if inside(p) {
                        cur.push(p);
                    }
                }
                if cur.len() > 1 {
                    out.push(cur);
                }
            }
            out
        };
        let mut put = |k: &str, lines: &[Vec<(f64, f64)>]| {
            let c = comb_stats(lines.iter().map(|v| v.as_slice()));
            d.set(format!("{k}_total").as_str(), c.total);
            if c.total <= 0.0 {
                return;
            }
            let s = straight_stats(lines.iter().map(|v| v.as_slice()), 8.0, 0.5);
            d.set(format!("{k}_comb").as_str(), c.comb);
            d.set(format!("{k}_comb_runs").as_str(), c.runs as i64);
            d.set(format!("{k}_comb_longest").as_str(), c.longest);
            d.set(format!("{k}_straight").as_str(), s.straight);
            d.set(format!("{k}_straight_longest").as_str(), s.longest);
        };
        let rivers = self.rivers_now(1);
        if rivers.is_empty() {
            return VarDictionary::new();
        }
        let traced: Vec<Vec<(f64, f64)>> = rivers.iter().map(|r| r.pts.clone()).collect();
        // `traced_lake`: the traced network where it lies on a cell the map draws as lake (verifier finding,
        // 2026-11-13: a drawn total that falls between two arms can be a network the law ranks out or one a new lake
        // covers, and only this tells them apart). Lines cut where they leave a lake cell. Absent with no drawn
        // classification (never a plausible zero).
        if let Some(class) = self.drawn_water_classification() {
            let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
            let on_lake = |p: (f64, f64)| -> bool {
                let (x, y) = (p.0.floor() as i64, p.1.floor() as i64);
                if gw == 0 || y < 0 || y >= gh as i64 {
                    return false;
                }
                class.get(y as usize * gw + x.rem_euclid(gw as i64) as usize).is_some_and(|&c| c == 2)
            };
            let mut lake: Vec<Vec<(f64, f64)>> = Vec::new();
            for l in &traced {
                let mut cur: Vec<(f64, f64)> = Vec::new();
                for &p in l {
                    if on_lake(p) {
                        cur.push(p);
                    } else if cur.len() > 1 {
                        lake.push(std::mem::take(&mut cur));
                    } else {
                        cur.clear();
                    }
                }
                if cur.len() > 1 {
                    lake.push(cur);
                }
            }
            put("traced_lake", &cut(lake));
        }
        put("traced", &cut(traced));
        if let Some(g) = self.river_geometry_any() {
            let (fit, _) = scale();
            for &z in zooms.as_slice() {
                let mut seen: Vec<Vec<(f64, f64)>> = Vec::new();
                for r in &g.runs {
                    for &(a, b) in &r.pieces {
                        let mut cur: Vec<(f64, f64)> = Vec::new();
                        for k in a..b.min(r.pts.len()) {
                            let u = r.ranks.get(k).copied().unwrap_or(0.0);
                            if river_visibility(u, fit * z) >= 0.5 {
                                cur.push((r.pts[k].0 as f64, r.pts[k].1 as f64));
                            } else if !cur.is_empty() {
                                seen.push(std::mem::take(&mut cur));
                            }
                        }
                        if !cur.is_empty() {
                            seen.push(cur);
                        }
                    }
                }
                put(&format!("z{z}"), &cut(seen));
            }
        }
        d
    }

    /// The last [`Self::river_delta_fans`] build, for a probe: `{built, mouths,
    /// eligible, no_discharge, fans, branches, dropped_dry, collided, splits,
    /// kind_river, kind_lobate, kind_wave, skipped, min_order,
    /// min_discharge_frac, ms}` (`ms` is the derivation time, which
    /// `river_paint_stats`' own `ms` excludes), plus the fans' measured shape
    /// (`river_delta::shape_of`: `shape_channels`, `sinuosity_p10/p50/p90`,
    /// `parallel_frac`, `shape_splits`, `split_angle_mean/sd`,
    /// `minor_share_mean`; a NaN statistic -- no channel or no split to
    /// measure -- is omitted, never written as a number); `{}` before one.
    /// Diagnostic; nothing in the shell reads it.
    #[func]
    fn river_delta_stats(&self) -> VarDictionary {
        let Some((st, ms, fans)) = self.river_delta_cache.borrow().as_ref().map(|c| (c.2.clone(), c.3, c.1.clone())) else {
            return VarDictionary::new();
        };
        let mut d = vdict! {
            "built" => true, "mouths" => st.mouths as i64, "eligible" => st.eligible as i64, "no_discharge" => st.no_discharge as i64,
            "fans" => st.fans as i64, "branches" => st.branches as i64, "dropped_dry" => st.dropped_dry as i64, "skipped" => st.skipped as i64,
            "collided" => st.collided as i64, "splits" => st.splits as i64, "rejoined" => st.rejoined as i64,
            "kind_river" => st.kinds[0] as i64, "kind_lobate" => st.kinds[1] as i64, "kind_wave" => st.kinds[2] as i64,
            "min_order" => crate::river_delta::MIN_ORDER as i64, "min_discharge_frac" => crate::river_delta::MIN_DISCHARGE_FRAC as f64,
            "ms" => ms,
        };
        // Section 12 (owner, 2026-11-11: "the deltas seem to have gone"): what of the fans the one visibility law
        // draws at x1, x4, x16 and x64 over the opening fit view, at the scale in force and the default river width
        // (1.0; the probe's presets keep it). `seen_zNN_<key>`; a NaN width (nothing drawn) is omitted.
        let (fit, start) = scale();
        for z in [1u32, 4, 16, 64] {
            let s = crate::river_delta::fan_seen(&fans, &st, fit * z as f32, fit, start, 1.0);
            let k = |name: &str| format!("seen_z{z:02}_{name}");
            d.set(k("mouths").as_str(), s.mouths as i64);
            d.set(k("river_shown").as_str(), s.river_shown as i64);
            d.set(k("generated").as_str(), s.generated as i64);
            d.set(k("drawn").as_str(), s.drawn as i64);
            d.set(k("shown_with_channel").as_str(), s.shown_with_channel as i64);
            for (name, v) in [("width_px_p50", s.width_px_p50), ("width_px_p10", s.width_px_p10), ("rank_p50", s.rank_p50), ("apex_rank_p50", s.apex_rank_p50)] {
                if v.is_finite() {
                    d.set(k(name).as_str(), v as f64);
                }
            }
        }
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if let Some(water) = self.drawn_water_classification().filter(|w| w.len() >= gw * gh) {
            let wet = |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && water[y as usize * gw + x as usize] != 0;
            let sh = crate::river_delta::shape_of(&fans, &wet);
            d.set("shape_channels", sh.channels as i64);
            d.set("shape_splits", sh.splits as i64);
            for (k, v) in [
                ("sinuosity_p10", sh.sinuosity[0]),
                ("sinuosity_p50", sh.sinuosity[1]),
                ("sinuosity_p90", sh.sinuosity[2]),
                ("parallel_frac", sh.parallel_frac),
                ("split_angle_mean", sh.split_angle_mean),
                ("split_angle_sd", sh.split_angle_sd),
                ("minor_share_mean", sh.minor_share_mean),
            ] {
                if v.is_finite() {
                    d.set(k, v as f64);
                }
            }
        }
        d
    }

    /// **Diagnostic, probe-only**: `on = false` forces `rivers_as_water` off in
    /// every appearance this object builds, so the stroke path renders the
    /// same world and a probe can compare the two (coverage, seams, cost). The
    /// next repaint (`generate`, a width or look change) rebuilds the map; this
    /// does not repaint by itself. Nothing in the shell calls it.
    #[func]
    fn debug_set_river_paint(&self, on: bool) {
        self.river_paint_off.set(!on);
    }

    /// The last uncached river-field build, for a probe: `{built, ms, w, h,
    /// scale, segments, bytes}`. `ms` includes fetching the drawn network when
    /// its cache was cold. Diagnostic; nothing in the shell reads it.
    ///
    /// RIM-7: plus, once the tiles or an export have asked for one, the last
    /// paint source (`WorldGen::river_paint_source`): `source_segments` (the
    /// network and fans it indexed) and `source_ms` (its build, the colour
    /// field included when that was not already cached). Absent -- never a
    /// plausible 0 -- before any was built.
    #[func]
    fn river_paint_stats(&self) -> VarDictionary {
        let (ms, w, h, scale, segs) = self.river_field_build.get();
        let mut d = vdict! { "built" => self.river_field_tex.borrow().is_some(), "ms" => ms, "w" => w as i64, "h" => h as i64,
            "scale" => scale as i64, "segments" => segs as i64, "bytes" => (w * h * crate::river_field::CHANNELS * 2) as i64 };
        if let Some((_, src, sms)) = self.river_paint_cache.borrow().as_ref() {
            d.set("source_segments", src.segment_count() as i64);
            d.set("source_ms", *sms);
        }
        d
    }
}

/// Unit tests for the river stroke geometry: pure Rust, no Godot runtime, so
/// they run under plain `cargo test -p cartalith-godot`.
#[cfg(test)]
mod tests {
    /// Protects: RR-T2 (Ruling HE): the town calls a watercourse a stream by the map's own headwater rank, so the
    /// adapter's copy of the constant must equal `HEADWATER_U_LO`, and the town's stream is narrower than its
    /// narrowest river. MUTATION: change either constant and this fails.
    #[test]
    fn the_towns_stream_rank_is_the_maps_headwater_rank() {
        assert_eq!(cartalith_civ::urban_adapter::STREAM_RANK_U, HEADWATER_U_LO);
        assert!(cartalith_civ::urban_adapter::STREAM_WIDTH_M < cartalith_civ::urban_adapter::RIVER_MIN_W_M);
    }

    use super::*;

    /// Test fixture: a traced run of `n` points along row 0.5 at x = 0.5, 1.5,
    /// ..., one cell apart (cell centres, river space).
    fn line(n: usize) -> Vec<(f64, f64)> {
        (0..n).map(|x| (x as f64 + 0.5, 0.5)).collect()
    }

    /// Protects: `render_params` mapping a render curve onto fractional traced-
    /// run indices (a quarter-cell step is a quarter index, ends at 0 and n-1,
    /// never decreasing) and `sample_at`'s linear interpolation and clamp.
    #[test]
    fn render_params_follow_the_traced_run_and_never_go_back() {
        let pts = line(5);
        let rp: Vec<(f64, f64)> = (0..17).map(|j| (0.5 + j as f64 * 0.25, 0.5 + 0.1 * (j as f64).sin())).collect();
        let u = render_params(&rp, &pts);
        assert_eq!(u[0], 0.0);
        assert!((u[16] - 4.0).abs() < 1e-12, "{u:?}");
        assert!((u[6] - 1.5).abs() < 1e-12, "a quarter-cell step is a quarter index: {u:?}");
        assert!(u.windows(2).all(|v| v[1] >= v[0]));
        assert_eq!(sample_at(&[1.0, 3.0, 5.0], 1.25), 3.5);
        assert_eq!(sample_at(&[1.0, 3.0, 5.0], 9.0), 5.0);
    }

    /// Protects: `stroke_pieces` cutting only where the TRACED run is wet: lake
    /// cells touching the curve under a dry trace leave one whole piece.
    ///
    /// The fragmentation the probe counted: a curve that grazes a lake cell it
    /// does not run through must not be cut at all.
    #[test]
    fn a_curve_grazing_a_lake_it_does_not_cross_stays_whole() {
        let pts = line(9);
        let rp: Vec<(f64, f64)> = (0..33).map(|j| (0.5 + j as f64 * 0.25, 0.5)).collect();
        let u = render_params(&rp, &pts);
        // Lake cells scattered on the curve's own row, but the TRACE is dry.
        let wet = |p: (f64, f64)| matches!(p.0.floor() as i64, 2 | 5);
        let s = stroke_pieces(&rp, &u, &vec![false; pts.len()], wet);
        assert_eq!(s.pieces, vec![(0, rp.len())], "one piece, no cut");
    }

    /// Protects: a wet traced cell the render curve never touches producing no
    /// gap in `stroke_pieces`.
    ///
    /// A traced cell classed as lake that the drawn curve never actually
    /// crosses (the spline cut the corner round a one-cell lake) makes no gap:
    /// the stroke is continuous where it looks continuous.
    #[test]
    fn a_traced_lake_cell_the_curve_misses_makes_no_gap() {
        let pts = line(5);
        let rp: Vec<(f64, f64)> = (0..17).map(|j| (0.5 + j as f64 * 0.25, 0.5)).collect();
        let u = render_params(&rp, &pts);
        let tw = [false, false, true, false, false];
        let s = stroke_pieces(&rp, &u, &tw, |_| false);
        assert_eq!(s.pieces, vec![(0, rp.len())]);
    }

    /// Protects: `render_params` holding its position (not stepping back) when
    /// the spline overshoots, so the width interpolated along it never narrows.
    ///
    /// A render curve that steps back along the run for a moment (a spline
    /// overshoot at a tight bend) still gets a position that never decreases,
    /// so the width interpolated along it never narrows.
    #[test]
    fn render_params_never_decrease_through_an_overshoot() {
        let pts = line(4);
        let rp = [(0.5, 0.5), (1.2, 0.5), (1.6, 0.5), (1.4, 0.6), (2.0, 0.5), (3.5, 0.5)];
        let u = render_params(&rp, &pts);
        assert!(u.windows(2).all(|v| v[1] >= v[0]), "{u:?}");
        assert!((u[2] - 1.1).abs() < 1e-12 && (u[3] - 1.1).abs() < 1e-12, "held, not stepped back: {u:?}");
    }

    /// Protects: a run through a lake becoming two pieces whose ends sit on the
    /// lake's edges (x = 4 and 7), with nothing drawn on the water and the
    /// interpolated `u` at the shoreline points.
    ///
    /// A river through a lake stops at the inlet shore and resumes at the
    /// outlet shore -- exactly on the lake cells' edges -- in two pieces.
    #[test]
    fn a_river_through_a_lake_stops_at_the_inlet_and_resumes_at_the_outlet() {
        let pts = line(12);
        let rp: Vec<(f64, f64)> = (0..45).map(|j| (0.5 + j as f64 * 0.25, 0.5)).collect();
        let u = render_params(&rp, &pts);
        // Lake: cells x = 4..=6.
        let wet = |p: (f64, f64)| (4.0..7.0).contains(&p.0);
        let tw: Vec<bool> = pts.iter().map(|&p| wet(p)).collect();
        let s = stroke_pieces(&rp, &u, &tw, wet);
        assert_eq!(s.pieces.len(), 2, "{:?}", s.pieces);
        let (a0, a1) = s.pieces[0];
        let (b0, b1) = s.pieces[1];
        assert_eq!(s.pts[a0], rp[0]);
        assert!((s.pts[a1 - 1].0 - 4.0).abs() < 1e-9, "ends on the inlet shore: {:?}", s.pts[a1 - 1]);
        assert!((s.pts[b0].0 - 7.0).abs() < 1e-9, "resumes on the outlet shore: {:?}", s.pts[b0]);
        assert_eq!(s.pts[b1 - 1], rp[rp.len() - 1]);
        assert!(s.pts.iter().all(|&p| !(p.0 > 4.0 + 1e-9 && p.0 < 7.0 - 1e-9)), "nothing drawn on the water");
        // The shoreline points carry the interpolated position along the run.
        assert!((s.u[a1 - 1] - 3.5).abs() < 1e-9 && (s.u[b0] - 6.5).abs() < 1e-9);
    }

    /// Protects: A river whose last traced cells are water ends on the shore; one that
    /// starts in water (a lake outlet) starts on it.
    #[test]
    fn a_stroke_ends_and_starts_on_the_shore() {
        let pts = line(8);
        let rp: Vec<(f64, f64)> = (0..29).map(|j| (0.5 + j as f64 * 0.25, 0.5)).collect();
        let u = render_params(&rp, &pts);
        let sea = |p: (f64, f64)| p.0 >= 6.0;
        let tw: Vec<bool> = pts.iter().map(|&p| sea(p)).collect();
        let s = stroke_pieces(&rp, &u, &tw, sea);
        assert_eq!(s.pieces.len(), 1);
        assert!((s.pts[s.pts.len() - 1].0 - 6.0).abs() < 1e-9);
        // Protects: the shore flags `extend_shore_ends` reads -- a mouth's
        // end, and (below) an outlet's start, are marked; nothing else is.
        assert_eq!(s.shore, vec![(false, true)]);
        let lake = |p: (f64, f64)| p.0 < 2.0;
        let tw: Vec<bool> = pts.iter().map(|&p| lake(p)).collect();
        let s = stroke_pieces(&rp, &u, &tw, lake);
        assert_eq!(s.pieces.len(), 1);
        assert!((s.pts[0].0 - 2.0).abs() < 1e-9, "{:?}", s.pts[0]);
        assert_eq!(s.shore, vec![(true, false)]);
    }

    /// Protects: `stroke_mesh`'s geometry: four vertices per point, solid to
    /// the half-width with the alpha-0 fringe one pixel outside it, six
    /// triangles per segment, and view culling emitting only the visible
    /// segment.
    #[test]
    fn the_mesh_tapers_with_the_width_and_fringes_to_clear() {
        let pts: Vec<(f32, f32)> = (0..4).map(|i| (i as f32 * 10.0, 0.0)).collect();
        let hw = [0.5f32, 1.0, 2.0, 4.0];
        let c = [[0.1f32, 0.2, 0.3, 1.0]; 4];
        let m = stroke_mesh(&pts, &hw, &c, None);
        assert_eq!(m.pts.len(), 16);
        assert_eq!(m.indices.len(), 3 * 6 * 3, "six triangles per segment");
        for (i, &h) in hw.iter().enumerate() {
            let v = &m.pts[i * 4..i * 4 + 4];
            // Horizontal line: the normal is vertical; solid to the edge at h,
            // fringe out to h + 1 px.
            assert_eq!(v[0].1.abs(), h + 1.0, "outer fringe at point {i}");
            assert_eq!(v[1].1.abs(), h, "solid to the edge at point {i}");
            assert_eq!(m.colors[i * 4][3], 0.0);
            assert_eq!(m.colors[i * 4 + 1][3], 1.0);
        }
        // Culling: a view that sees only the last segment emits only it.
        let m = stroke_mesh(&pts, &hw, &c, Some((25.0, -5.0, 10.0, 10.0)));
        assert_eq!(m.indices.len(), 18);
        assert_eq!(m.pts.len(), 8);
    }

    /// Protects: `coast_end` placing a mouth at the linear sea-level crossing
    /// toward a sea cell and at the cell edge toward a lake, ignoring water
    /// only behind the run, preferring `recv` over straight-on, and returning
    /// `None` with no water beside the mouth.
    ///
    /// A mouth on land ends on the shore: at the field's sea-level crossing
    /// toward the sea cell it drains into, at the cell edge toward a lake.
    #[test]
    fn a_coastal_mouth_is_carried_to_the_shore() {
        let (w, h) = (6usize, 3usize);
        let mut water = vec![0u8; w * h];
        let mut fld = vec![0.6f32; w * h];
        // Sea at x >= 4 on row 1; the mouth is (3,1) at 0.5, the sea at 0.2.
        for x in 4..w {
            water[w + x] = 1;
            fld[w + x] = 0.2;
        }
        fld[w + 3] = 0.5;
        let pts = [(1.5, 1.5), (2.5, 1.5), (3.5, 1.5)];
        let p = coast_end(&pts, &water, &fld, 0.4, None, w, h).unwrap();
        // (0.5 - 0.4) / (0.5 - 0.2) = 1/3 of the way from 3.5 to 4.5.
        assert!((p.0 - (3.5 + 1.0 / 3.0)).abs() < 1e-6 && (p.1 - 1.5).abs() < 1e-12, "{p:?}");
        // The same shore as a lake: its cell edge, x = 4.
        for x in 4..w {
            water[w + x] = 2;
        }
        let p = coast_end(&pts, &water, &fld, 0.4, None, w, h).unwrap();
        assert!((p.0 - 4.0).abs() < 1e-9, "{p:?}");
        // Water only BEHIND the run is not a shore it reaches.
        // The run flows +x into (3,1); the only water is up-left of it.
        let mut behind = vec![0u8; w * h];
        behind[2] = 2;
        assert_eq!(coast_end(&pts, &behind, &fld, 0.4, None, w, h), None);
        // Positive control for that: the same water straight on is reached.
        behind[4] = 2;
        assert!(coast_end(&pts, &behind, &fld, 0.4, None, w, h).is_some());
        // recv wins over the straight-on neighbour: drain diagonally.
        let mut diag = vec![0u8; w * h];
        diag[2 * w + 4] = 1;
        diag[w + 4] = 1;
        fld[2 * w + 4] = 0.2;
        let mut recv = vec![-1i32; w * h];
        recv[w + 3] = (2 * w + 4) as i32;
        let p = coast_end(&pts, &diag, &fld, 0.4, Some(&recv), w, h).unwrap();
        assert!(p.1 > 1.5 && p.0 > 3.5, "follows recv to the diagonal: {p:?}");
        // No water beside the mouth: no extension.
        assert_eq!(coast_end(&pts, &vec![0u8; w * h], &fld, 0.4, None, w, h), None);
    }

    /// Protects: `settle_join_widths` capping a tributary at its trunk's width
    /// down a chain (to a fixed point, whatever the list order), leaving the
    /// trunk, a `None` profile and a narrower tributary untouched.
    ///
    /// A tributary is capped at its trunk's width where it joins, and the cap
    /// runs down a chain: C joins B joins A, and A is the narrowest there.
    #[test]
    fn a_tributary_is_never_wider_than_its_trunk_where_it_joins() {
        // C is listed BEFORE the B it joins, so one pass caps C by B's
        // uncapped 1.4 and only the fixed-point repeat brings it to 0.8.
        let mut p = vec![
            Some(vec![0.5, 0.8, 1.0, 1.2]), // A: the trunk
            Some(vec![0.6, 0.9, 1.3]),      // C: joins B at B's point 2
            Some(vec![0.7, 1.1, 1.4]),      // B: joins A at A's point 1 (0.8)
            None,                           // D: no width at all
            Some(vec![0.2, 0.3]),           // E: joins A at point 3 and is narrower
        ];
        let joins = [None, Some((2, 2)), Some((0, 1)), Some((0, 2)), Some((0, 3))];
        settle_join_widths(&mut p, &joins);
        assert_eq!(p[0], Some(vec![0.5, 0.8, 1.0, 1.2]), "the trunk is untouched");
        assert_eq!(p[2], Some(vec![0.7, 0.8, 0.8]));
        assert_eq!(p[1], Some(vec![0.6, 0.8, 0.8]), "capped down the chain");
        assert_eq!(p[3], None, "no width stays no width");
        assert_eq!(p[4], Some(vec![0.2, 0.3]), "a narrower tributary keeps its own width");
    }

    /// Protects: `settle_join_widths` raising the run a continuation (`k == 0`)
    /// feeds, through a chain, and then capping a raised run by the trunk it
    /// joins so both meet at one width.
    ///
    /// A run bridged onto the HEAD of another is one river carrying on: the
    /// next run is widened to it, never the other way round -- and a chain of
    /// two continuations carries the width through both.
    #[test]
    fn a_continuation_widens_the_run_it_carries_on_as() {
        // Y is listed before the X that feeds it, so one pass raises Z from
        // Y's un-raised end and only the fixed-point repeat carries X's width
        // through to Z.
        let mut p = vec![
            Some(vec![0.5, 0.6, 0.7]), // Y: bridged from X at its head
            Some(vec![1.0, 1.5, 2.0]), // X: a trunk ending on a land pit
            Some(vec![0.5, 0.5]),      // Z: bridged from Y at its head
        ];
        let joins = [Some((2, 0)), Some((0, 0)), None];
        settle_join_widths(&mut p, &joins);
        assert_eq!(p[1], Some(vec![1.0, 1.5, 2.0]), "the incoming run keeps its width");
        assert_eq!(p[0], Some(vec![2.0, 2.0, 2.0]), "raised to X's end");
        assert_eq!(p[2], Some(vec![2.0, 2.0]), "and on through Y to Z");

        // Now Y itself joins a trunk T that is narrower where Y meets it: Y is
        // capped, and X -- carried on as Y -- is capped with it, so the two
        // still meet at one width instead of stepping down at the bridge.
        let mut p = vec![
            Some(vec![0.5, 0.6, 0.7]), // Y
            Some(vec![1.0, 1.5, 2.0]), // X, bridged onto Y's head
            Some(vec![0.9, 1.2, 1.4]), // T: Y joins it at point 1 (1.2)
        ];
        let joins = [Some((2, 1)), Some((0, 0)), None];
        settle_join_widths(&mut p, &joins);
        assert_eq!(p[0], Some(vec![1.2, 1.2, 1.2]), "raised to 2.0, then capped at T's 1.2");
        assert_eq!(p[1], Some(vec![1.0, 1.2, 1.2]), "X capped at Y's head");
    }

    /// Protects: `draw_ranks` ordering every tributary before its trunk, ready
    /// runs later-traced first, a continuation imposing no order, and a cycle
    /// still giving every run a distinct rank.
    ///
    /// Every tributary is drawn before the run it joins, whatever the
    /// indices; a continuation imposes no order; ready runs go later-first.
    #[test]
    fn trunks_are_drawn_after_the_tributaries_that_join_them() {
        // 0 <- 1 <- 3 (a chain: 3 joins 1, 1 joins 0); 4 joins 0; 2 is alone;
        // 5 continues onto 2's head (k == 0: no edge). Index order would draw
        // 0 first, under everything that joins it.
        let joins = [None, Some((0, 4)), None, Some((1, 2)), Some((0, 7)), Some((2, 0))];
        let r = draw_ranks(&joins);
        assert!(r[3] < r[1] && r[1] < r[0] && r[4] < r[0], "{r:?}");
        // Ready at the start: 2, 3, 4, 5 -- later-traced first.
        assert_eq!((r[5], r[4], r[3], r[2]), (0, 1, 2, 3), "{r:?}");
        assert_eq!((r[1], r[0]), (4, 5), "{r:?}");
        // A cycle cannot strand a run without a rank.
        let r = draw_ranks(&[Some((1, 1)), Some((0, 1))]);
        let mut s = r.clone();
        s.sort();
        assert_eq!(s, vec![0, 1]);
    }

    /// Test fixture: a single-run [`RiverGeometry`] with one width, one colour
    /// and one Strahler order (1 when `o1`, else 3) at every point, no
    /// discharge reading (NaN) and no shore reach.
    fn one_run(pts: Vec<(f32, f32)>, width: f32, rgb: [f32; 3], o1: bool) -> RiverGeometry {
        let n = pts.len();
        let order = if o1 { 1 } else { 3 };
        RiverGeometry {
            runs: vec![DrawnRun {
                pts,
                widths: vec![width; n],
                colors: vec![[rgb[0], rgb[1], rgb[2], 1.0]; n],
                orders: vec![order; n],
                discharge: vec![f32::NAN; n],
                pieces: vec![(0, n)],
                reach: Vec::new(),
                ranks: Vec::new(),
                own_order: order,
                turbidity: Vec::new(),
                detail: Vec::new(),
            }],
        }
    }

    /// Five runs of different widths, orders and colours, for the chunked
    /// view mesh: enough runs that a chunking splits them several ways.
    fn five_runs() -> RiverGeometry {
        let mut g = RiverGeometry { runs: Vec::new() };
        for r in 0..5 {
            let y = 4.0 + 6.0 * r as f32;
            let pts: Vec<(f32, f32)> = (0..12).map(|i| (2.0 + i as f32 * 1.5, y + (i as f32 * 0.7).sin())).collect();
            let mut one = one_run(pts, 0.6 + 0.4 * r as f32, [0.1 * r as f32, 0.4, 0.8], r % 2 == 0);
            g.runs.append(&mut one.runs);
        }
        g
    }

    /// Glues chunk meshes back into one: points/colours/uvs appended, each
    /// chunk's indices shifted by the points before it -- what drawing the
    /// chunks as consecutive canvas items amounts to.
    fn glue(parts: &[ViewMesh]) -> ViewMesh {
        let mut out = ViewMesh { points: Vec::new(), colors: Vec::new(), uvs: Vec::new(), indices: Vec::new() };
        for m in parts {
            let b = out.points.len() as i32;
            out.points.extend_from_slice(&m.points);
            out.colors.extend_from_slice(&m.colors);
            out.uvs.extend_from_slice(&m.uvs);
            out.indices.extend(m.indices.iter().map(|&i| b + i));
        }
        out
    }

    /// Protects: the overlay's chunked river rebuild (`map_overlay.gd` layer
    /// cache) drawing the SAME stroke as the whole call -- every chunking of the
    /// runs, glued in order, is bit-identical to `0..len`, including a range
    /// running past the end and an empty one.
    #[test]
    fn chunked_view_mesh_is_the_whole_mesh_in_order() {
        let g = five_runs();
        let a = render::TerrainAppearance::default();
        let (scale, offset, view) = ((12.0, 12.0), (3.0, -2.0), (-50.0, -50.0, 1000.0, 1000.0));
        let whole = view_mesh(&g, &a, 64, 48, scale, offset, view, 0..g.runs.len());
        assert!(!whole.indices.is_empty(), "the fixture must draw something");
        for cuts in [vec![0, 5], vec![0, 1, 5], vec![0, 2, 3, 5], vec![0, 1, 2, 3, 4, 5], vec![0, 0, 3, 3, 99]] {
            let parts: Vec<ViewMesh> = cuts.windows(2).map(|w| view_mesh(&g, &a, 64, 48, scale, offset, view, w[0]..w[1])).collect();
            let glued = glue(&parts);
            assert_eq!(glued.points, whole.points, "cuts {cuts:?}");
            assert_eq!(glued.colors, whole.colors, "cuts {cuts:?}");
            assert_eq!(glued.uvs, whole.uvs, "cuts {cuts:?}");
            assert_eq!(glued.indices, whole.indices, "cuts {cuts:?}");
        }
    }

    /// Protects: a chunk draws only its own runs -- a middle chunk is not the
    /// whole network, and a range wholly past the end draws nothing (the
    /// overlay asks for `n*idx/count ..` ranges, which can be empty).
    #[test]
    fn a_chunk_draws_only_its_own_runs() {
        let g = five_runs();
        let a = render::TerrainAppearance::default();
        let (scale, offset, view) = ((12.0, 12.0), (0.0, 0.0), (-50.0, -50.0, 1000.0, 1000.0));
        let whole = view_mesh(&g, &a, 64, 48, scale, offset, view, 0..5);
        let mid = view_mesh(&g, &a, 64, 48, scale, offset, view, 2..3);
        assert!(!mid.points.is_empty() && mid.points.len() < whole.points.len());
        let past = view_mesh(&g, &a, 64, 48, scale, offset, view, 7..9);
        assert!(past.points.is_empty() && past.indices.is_empty());
        assert!(mid.indices.iter().all(|&i| (i as usize) < mid.points.len()), "a chunk's indices are its own, from 0");
    }

    /// Protects: `colour_field_pad_cells` literal values: the 3-cell floor at
    /// 512 and 800 cells wide, then 6 at 1600 and 30 at 8000.
    ///
    /// The colour-field pad: three cells, or the width a 1 px stroke and
    /// its two fringes reach at an 800-px fit of the grid, whichever is wider.
    #[test]
    fn the_colour_field_pad_covers_the_widest_base_view_stroke() {
        assert_eq!(colour_field_pad_cells(512), 3.0);
        assert_eq!(colour_field_pad_cells(800), 3.0);
        assert_eq!(colour_field_pad_cells(1600), 6.0);
        assert_eq!(colour_field_pad_cells(8000), 30.0);
    }

    /// Protects: `rasterize_colour_field` painting the styled colour at the
    /// preset's opacity over a band `pad` cells wider each side, ignoring the
    /// order-1 de-emphasis, giving each river's own cells priority over a later
    /// run's band, and being wider than the drawn stroke.
    ///
    /// The colour field is the river's styled colour at the preset's opacity
    /// over a band `pad` cells wider each side than the river, and it ignores
    /// the order-1 de-emphasis (a zoom question, not a colour one).
    #[test]
    fn the_colour_field_is_the_styled_river_over_a_padded_band() {
        let g = one_run((0..=100).map(|i| (2.5 + i as f32 * 0.25, 12.5)).collect(), 1.0, [0.2, 0.4, 0.8], true);
        let a = render::TerrainAppearance { river_opacity: 0.5, river_ink: 1.0, river_ink_r: 255.0, river_ink_g: 0.0, river_ink_b: 0.0, ..render::TerrainAppearance::default() };
        let l = rasterize_colour_field(&g, &a, 32, 32);
        // pad 3 cells: an order-1 run of width 1 cell at one px per cell is
        // floored at 1 px (0.55 below it), so the band is 1 + 2*3 = 7 cells:
        // rows 9..=15 solid (centre row 12), alpha = the opacity.
        for y in 9..=15 {
            let p = l.at(12, y).expect("inside the band");
            assert!((p[3] - 0.5).abs() < 1e-6, "row {y}: opacity, no order-1 fade: {p:?}");
            assert!((p[0] - 127.5).abs() < 1e-3 && p[1].abs() < 1e-3, "row {y}: the ink, premultiplied: {p:?}");
        }
        assert!(l.at(12, 17).is_none() && l.at(12, 7).is_none(), "nothing beyond band + fringe");
        // A second, lower-order run drawn LATER beside the first: its band
        // covers the first river's cells, but the first river's own cells
        // keep the first river's colour (the second pass).
        let mut g2 = one_run((0..=100).map(|i| (2.5 + i as f32 * 0.25, 12.5)).collect(), 1.0, [0.2, 0.4, 0.8], false);
        g2.runs.push(one_run((0..=100).map(|i| (2.5 + i as f32 * 0.25, 15.5)).collect(), 1.0, [0.9, 0.9, 0.1], false).runs.remove(0));
        let a2 = render::TerrainAppearance::default();
        let l2 = rasterize_colour_field(&g2, &a2, 32, 32);
        let own = l2.at(12, 12).unwrap();
        assert!((own[2] - 0.8 * 255.0).abs() < 1e-3 && (own[0] - 0.2 * 255.0).abs() < 1e-3, "the first river's own cell is its own colour: {own:?}");
        // Row 14 is 2 cells from the first river (past its 0.5 + 1 px
        // reach) and inside the second's band.
        let between = l2.at(12, 14).unwrap();
        assert!((between[0] - 0.9 * 255.0).abs() < 1e-3, "the band between them is the later run's: {between:?}");
        // The drawn stroke is far narrower: the raster at one px per cell
        // does not reach row 9.
        let r = rasterize(&g, &a, 32, 32, RasterMap::grid());
        assert!(r.at(12, 9).is_none());
    }

    /// Protects: `river_px_width`'s present rule: ground width times density
    /// times the preset multiplier, the 1 px floor, and the headwater de-emphasis
    /// by rank (literal expected values).
    ///
    /// The seam: RV-2's width on the ground, the preset's multiplier, the
    /// 1 px floor, and the headwater de-emphasis by rank (RZ-2).
    #[test]
    fn the_width_seam_is_rv2s_rule() {
        let a = render::TerrainAppearance::default();
        let p = RiverPoint { width_cells: 2.0, order: 3, own_order: 3, discharge: f32::NAN, rank: 0.0, head: 1.0 };
        assert_eq!(river_px_width(p, 4.0, &a), Some((8.0, 1.0)));
        assert_eq!(river_px_width(RiverPoint { width_cells: 0.1, ..p }, 1.0, &a), Some((1.0, 1.0)), "floored at one pixel");
        let a2 = render::TerrainAppearance { river_width: 1.5, ..a.clone() };
        assert_eq!(river_px_width(p, 4.0, &a2), Some((12.0, 1.0)));
        // A rank-0.75 point is a headwater: hidden at one pixel per cell now (the share at the opening view is 0.1
        // there), and from Z_FULL up (ppc 30 at the default fit 0.46) drawn in full width, since the width
        // de-emphasis has faded out by 8 pixels per cell, long before such a stream is visible. (The de-emphasis is
        // therefore inert at world scale; see the research build notes, 2026-11-11.)
        assert!(river_px_width(RiverPoint { rank: 0.75, ..p }, 1.0, &a).is_none());
        let head = river_px_width(RiverPoint { rank: 0.75, ..p }, 30.0, &a).expect("drawn");
        assert!((head.0 - 2.0 * 30.0).abs() < 1e-3, "{head:?}");
    }

    /// Protects: `RiverLayer::fill_triangles` filling every pixel of two
    /// triangles sharing a diagonal exactly once (alpha 0.5, never 0.75; 64
    /// pixels by the top-left rule) and leaving untouched pixels `None`.
    ///
    /// Two triangles sharing a diagonal fill a half-alpha square: every pixel
    /// is filled exactly once -- 0.5, never the 0.75 a double fill gives.
    #[test]
    fn a_shared_edge_is_filled_once() {
        let mut l = render::RiverLayer::new(12, 12);
        let pts = [(1.0f32, 1.0f32), (9.0, 1.0), (9.0, 9.0), (1.0, 9.0)];
        l.fill_triangles(&pts, &[[1.0, 0.0, 0.0, 0.5]; 4], &[0, 1, 2, 0, 2, 3]);
        let mut n = 0;
        for y in 0..12 {
            for x in 0..12 {
                if let Some(p) = l.at(x, y) {
                    assert_eq!(p[3], 0.5, "({x},{y}) filled twice or partly: {p:?}");
                    assert_eq!(p[0], 127.5, "premultiplied red at ({x},{y})");
                    n += 1;
                }
            }
        }
        // A closed 8x8 square of sample points holds 9x9 minus the two
        // edges the top-left rule gives away: 8x8 = 64.
        assert_eq!(n, 64, "square coverage");
        assert_eq!(l.covered(), 64);
        // Untouched pixels are None, not a transparent colour.
        assert!(l.at(0, 0).is_none() && l.at(10, 10).is_none());
    }

    /// Protects: `rasterize` with `RasterMap::grid()`: a 3-cell stroke solid on
    /// three rows in the palette colour, a half-alpha fringe one pixel beyond,
    /// nothing farther out or before the stroke starts.
    ///
    /// The screen texture's own mapping: a trunk-coloured 3-cell stroke along
    /// cell row 10's centre is solid on rows 9..=11, half-alpha fringe one
    /// pixel beyond, and nothing past that.
    #[test]
    fn the_grid_raster_draws_the_stroke_at_its_width_and_colour() {
        let g = one_run((0..=72).map(|i| (2.5 + i as f32 * 0.25, 10.5)).collect(), 3.0, [22.0 / 255.0, 36.0 / 255.0, 80.0 / 255.0], false);
        let l = rasterize(&g, &render::TerrainAppearance::default(), 32, 24, RasterMap::grid());
        for y in [9, 10, 11] {
            let p = l.at(10, y).expect("solid row");
            assert_eq!(p[3], 1.0, "row {y}");
            assert!((p[0] - 22.0).abs() < 1e-3 && (p[1] - 36.0).abs() < 1e-3 && (p[2] - 80.0).abs() < 1e-3, "row {y}: {p:?}");
        }
        for y in [8, 12] {
            let a = l.at(10, y).expect("fringe row")[3];
            assert!((a - 0.5).abs() < 1e-4, "fringe alpha at row {y}: {a}");
        }
        assert!(l.at(10, 7).is_none() && l.at(10, 13).is_none(), "nothing beyond the fringe");
        assert!(l.at(1, 10).is_none(), "nothing before the stroke starts");
    }

    /// Protects: each river style key (width, ink, ink strength, opacity)
    /// changing the rasterized output as a literal expectation says, and the
    /// default style leaving the palette colour untouched.
    ///
    /// Every river style key reaches the raster: width grows the covered
    /// area, ink and opacity change the colour and alpha -- each against a
    /// literal expectation, not against the constant itself.
    #[test]
    fn every_river_style_key_moves_the_raster() {
        let g = one_run((0..=72).map(|i| (2.5 + i as f32 * 0.25, 10.5)).collect(), 3.0, [22.0 / 255.0, 36.0 / 255.0, 80.0 / 255.0], false);
        let a = render::TerrainAppearance::default();
        let base = rasterize(&g, &a, 32, 24, RasterMap::grid());
        let wide = rasterize(&g, &render::TerrainAppearance { river_width: 2.0, ..a.clone() }, 32, 24, RasterMap::grid());
        // 3 cells -> 6 cells: solid rows 8..=12 instead of 9..=11.
        assert_eq!(wide.at(10, 8).unwrap()[3], 1.0);
        assert!(base.at(10, 8).unwrap()[3] < 1.0);
        assert!(wide.covered() > base.covered());
        let white = render::TerrainAppearance { river_ink: 1.0, river_ink_r: 255.0, river_ink_g: 255.0, river_ink_b: 255.0, ..a.clone() };
        let p = rasterize(&g, &white, 32, 24, RasterMap::grid()).at(10, 10).unwrap();
        assert!(p.iter().take(3).all(|&c| (c - 255.0).abs() < 1e-3), "full ink is the ink: {p:?}");
        let half = render::TerrainAppearance { river_ink: 0.5, river_ink_r: 222.0, river_ink_g: 236.0, river_ink_b: 80.0, ..a.clone() };
        let p = rasterize(&g, &half, 32, 24, RasterMap::grid()).at(10, 10).unwrap();
        assert!((p[0] - 122.0).abs() < 1e-3 && (p[1] - 136.0).abs() < 1e-3 && (p[2] - 80.0).abs() < 1e-3, "half-way to the ink: {p:?}");
        let faint = render::TerrainAppearance { river_opacity: 0.25, ..a.clone() };
        let p = rasterize(&g, &faint, 32, 24, RasterMap::grid()).at(10, 10).unwrap();
        assert!((p[3] - 0.25).abs() < 1e-6 && (p[2] - 20.0).abs() < 1e-3, "quarter alpha, premultiplied: {p:?}");
        // The default styling is the palette colour untouched.
        let c = [0.1f32, 0.2, 0.3, 1.0];
        assert_eq!(render::river_style_color(&a, c), c);
    }

    /// Protects: the headwater width de-emphasis (0.55 at the opening view,
    /// full by 8 pixels per cell, linear between; the reference's width half,
    /// kept by Ruling EN item 4 while its alpha half is retired) and the
    /// seam applying it, scaled by the rank's headwater weight, with the
    /// visibility alpha beside it.
    #[test]
    fn the_headwater_width_deemphasis_survives_and_the_alpha_half_is_gone() {
        assert_eq!(headwater_deemphasis(1.0), 0.55);
        assert_eq!(headwater_deemphasis(0.5), 0.55, "below one pixel per cell is the opening view");
        assert_eq!(headwater_deemphasis(8.0), 1.0);
        assert!((headwater_deemphasis(4.5) - 0.775).abs() < 1e-6);
        let a = render::TerrainAppearance::default();
        let k = river_width_factor(&a);
        let pt = |rank: f32| RiverPoint { width_cells: 4.0, order: 1, own_order: 1, discharge: 1.0, rank, head: 1.0 };
        // Rank 0 (the largest river): full width, full alpha, at any density.
        let (w0, a0) = river_px_width(pt(0.0), 1.0, &a).expect("drawn");
        assert!((w0 - 4.0 * k).abs() < 1e-5 && a0 == 1.0, "{w0} {a0}");
        // Rank 0.75 (headwater weight 0.5): hidden at one pixel per cell (the share there is 0.1), and at ppc 30
        // (past Z_FULL) fully visible at full width, the de-emphasis having faded out by 8 pixels per cell.
        assert!(river_px_width(pt(0.75), 1.0, &a).is_none());
        let (w1, a1) = river_px_width(pt(0.75), 30.0, &a).expect("drawn");
        assert!((w1 - 4.0 * k * 30.0).abs() < 1e-2, "{w1}");
        // F23 (owner, 2026-11-21): rivers are solid, so the default look draws rank 0.75 at alpha 1 (it was 0.7375
        // under RR-2's translucency); the visibility law alone gives 1 there.
        assert_eq!(a1, 1.0, "a river must not be see-through at x30 (0.7375 was RR-2's)");
        // The least river at a zoomed-out density is not drawn at all.
        assert!(river_px_width(pt(1.0), 0.3, &a).is_none());
        // And no order-1 alpha any more: an order-1 point of rank 0 stays opaque.
        assert_eq!(river_px_width(pt(0.0), 0.3, &a).map(|(_, al)| al), Some(1.0));
    }

    /// Protects: the vector stroke follows the same rule as the painted river
    /// (Ruling EN item 4): a rank-0 run draws at every density and the same
    /// run with rank 1 draws nothing at 0.3 pixels per cell, and everything
    /// from `Z_FULL` (zoom 64 over the fit) up.
    #[test]
    fn the_stroke_hides_a_low_rank_run_when_zoomed_out() {
        let mut g = one_run((0..=72).map(|i| (2.5 + i as f32 * 0.25, 10.5)).collect(), 3.0, [0.5, 0.5, 0.5], false);
        let a = render::TerrainAppearance::default();
        let n = g.runs[0].pts.len();
        g.runs[0].ranks = vec![1.0; n];
        let faint = |g: &RiverGeometry, ppc: f32| {
            let m = RasterMap { scale: (ppc, ppc), offset: (0.0, 0.0) };
            let (w, h) = ((32.0 * ppc) as usize, (24.0 * ppc) as usize);
            let layer = rasterize(g, &a, w, h, m);
            (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter_map(|(x, y)| layer.at(x, y)).filter(|p| p[3] > 0.0).count()
        };
        assert_eq!(faint(&g, 0.3), 0, "the least river is not drawn zoomed out");
        assert!(faint(&g, 30.0) > 0, "it is drawn from Z_FULL up (ppc 30 is zoom 65 at the default fit 0.46)");
        g.runs[0].ranks = vec![0.0; n];
        assert!(faint(&g, 0.3) > 0, "the largest river is drawn at every density");
    }

    /// Protects: RZ-6's pick rule -- a click near a stroke the zoom rule hides
    /// finds nothing, a click near a drawn one finds it, an unranked run is
    /// always found, and the click's radius decides what is near.
    #[test]
    fn a_hidden_river_cannot_be_picked() {
        let pts: Vec<(f32, f32)> = (0..=20).map(|i| (5.0 + i as f32, 10.0)).collect();
        let mut g = one_run(pts, 1.0, [0.5, 0.5, 0.5], false);
        let n = g.runs[0].pts.len();
        g.runs[0].ranks = vec![1.0; n];
        assert!(!visible_near(&g, 10.0, 10.0, 1.0, 0.3), "the least river is hidden zoomed out, so it is not pickable");
        assert!(visible_near(&g, 10.0, 10.0, 1.0, 30.0), "and pickable from Z_FULL up");
        assert!(!visible_near(&g, 10.0, 20.0, 1.0, 30.0), "nothing within the radius of a far click");
        assert!(visible_near(&g, 10.0, 12.5, 2.0, 30.0), "a wider radius reaches it");
        g.runs[0].ranks = vec![0.0; n];
        assert!(visible_near(&g, 10.0, 10.0, 1.0, 0.1), "the largest river is always pickable");
        g.runs[0].ranks = Vec::new();
        assert!(visible_near(&g, 10.0, 10.0, 1.0, 0.1), "an unranked run is drawn, so it is pickable");
    }

    /// Protects: `visibility_stats` (RZ-3's measurement) over a hand-built run of 20 one-cell segments whose rank falls
    /// linearly from 1 (head) to 0 (mouth), at the owner world's scale (fit 0.46, start 0.06) given as LITERALS so a
    /// changed law moves a number. A segment is visible while its midpoint rank is at most 1.25 f (the band's half
    /// opacity). At ppc 10 (f = 0.4818, threshold 0.602) 12 cells are visible; at ppc 30 (zoom 65, past Z_FULL) all 20,
    /// at full alpha; going from ppc 30 out to 10 loses exactly the 8 head cells and going in loses none; at ppc 0.3
    /// (f = 0.0449, threshold 0.056) only the last cell stays, one fragment under 3 cells.
    #[test]
    fn visibility_stats_counts_what_the_law_draws() {
        let mut g = one_run((0..=20).map(|i| (5.0 + i as f32, 10.0)).collect(), 1.0, [0.5, 0.5, 0.5], false);
        g.runs[0].ranks = (0..=20).map(|k| 1.0 - k as f32 / 20.0).collect();
        let (fit, start) = (0.46, 0.06);
        let (t, v, _f, gone, fr) = visibility_stats(&g, 10.0, 0.0, fit, start);
        assert!((t - 20.0).abs() < 1e-4 && (v - 12.0).abs() < 1e-4 && gone == 0.0 && fr == 0, "{t} {v} {gone} {fr}");
        let (_, v, f, _, _) = visibility_stats(&g, 30.0, 0.0, fit, start);
        assert!((v - 20.0).abs() < 1e-4 && (f - 20.0).abs() < 1e-4, "all drawn, at full alpha, from Z_FULL: {v} {f}");
        let (_, _, _, gone, _) = visibility_stats(&g, 10.0, 30.0, fit, start);
        assert!((gone - 8.0).abs() < 1e-4, "zooming out loses the 8 head cells: {gone}");
        let (_, _, _, gone, _) = visibility_stats(&g, 30.0, 10.0, fit, start);
        assert_eq!(gone, 0.0, "zooming in loses none");
        let (_, v, _, _, fr) = visibility_stats(&g, 0.3, 0.0, fit, start);
        assert!((v - 1.0).abs() < 1e-4 && fr == 1, "a 1-cell stub of a 20-cell river is one fragment: {v} {fr}");
    }

    /// Protects: `visibility_ranks` -- length-weighted, ties sharing a rank,
    /// non-increasing downstream along a run, a tributary's value pushed into
    /// its trunk from the join point on (a trunk is never ranked below a
    /// tributary that meets it), a head without a reading back-filled from its
    /// run's first reading, a run with no reading at all ranked `0` (always
    /// drawn), and an undrawn run (empty input) given nothing.
    #[test]
    fn the_ranks_are_length_weighted_and_run_through_junctions() {
        // Run 0: a trunk of 4 points (one cell apart), raw discharge 5, 3, 9, 9. Run 1: a tributary of 3 points
        // with discharge 20, 30, 40 that ends on run 0's point 1. Run 2: no reading anywhere. Run 3: not drawn.
        let q0 = [5.0f32, 3.0, 9.0, 9.0];
        let q1 = [20.0f32, 30.0, 40.0];
        let q2 = [f32::NAN, f32::NAN];
        let st4 = [0.0f32, 1.0, 1.0, 1.0];
        let st3 = [0.0f32, 1.0, 1.0];
        let st2 = [0.0f32, 1.0];
        let runs = [
            RankInput { q: &q0, step: &st4, join: None },
            RankInput { q: &q1, step: &st3, join: Some((0, 1)) },
            RankInput { q: &q2, step: &st2, join: None },
            RankInput { q: &[], step: &[], join: None },
        ];
        let r = visibility_ranks(&runs, &[1, 0, 2, 3]);
        assert_eq!(r[3].len(), 0, "an undrawn run gets no ranks");
        assert_eq!(r[2], vec![0.0, 0.0], "a run with no reading is always drawn");
        // The trunk's running max is 5, 5, 9, 9; the tributary's final value 40 is pushed into it from point 1 on.
        // So the trunk's keys are 5, 40, 40, 40, the tributary's 20, 30, 40. Total length: 3 + 2 + (run 2: no reading,
        // not counted) = 5. Sorted by key, ties sharing: 40 x4 (trunk 1..3 weigh 3, tributary's last weighs 1: 4/5),
        // 30 (1 -> 5/5 = 1.0 is wrong: the cumulative share over 5 is 4/5 + 1/5 ...). Computed below from the fixture.
        let total = 3.0 + 2.0;
        let share_ge = |k: f32| -> f32 {
            let keys: [(f32, f32); 7] = [(5.0, 0.0), (40.0, 1.0), (40.0, 1.0), (40.0, 1.0), (20.0, 0.0), (30.0, 1.0), (40.0, 1.0)];
            keys.iter().filter(|(q, _)| *q >= k).map(|(_, w)| *w).sum::<f32>() / total
        };
        assert!((r[0][1] - share_ge(40.0)).abs() < 1e-6, "{:?}", r[0]);
        assert!((r[0][3] - share_ge(40.0)).abs() < 1e-6, "{:?}", r[0]);
        assert!((r[1][2] - share_ge(40.0)).abs() < 1e-6 && (r[1][1] - share_ge(30.0)).abs() < 1e-6, "{:?}", r[1]);
        assert!((r[0][0] - share_ge(5.0)).abs() < 1e-6, "the trunk's head is the least: {:?}", r[0]);
        // The trunk is never ranked below the tributary that joins it (smaller u is larger discharge).
        assert!(r[0][1] <= r[1][2] + 1e-6);
        // Non-increasing downstream on every run.
        for run in &r {
            assert!(run.windows(2).all(|w| w[1] <= w[0] + 1e-7), "{run:?}");
        }
        // A head with no reading takes its run's first reading.
        let qn = [f32::NAN, 7.0, 7.0];
        let st = [0.0f32, 1.0, 1.0];
        let only = [RankInput { q: &qn, step: &st, join: None }];
        let r = visibility_ranks(&only, &[0]);
        assert!(r[0].iter().all(|&u| u == 1.0), "one tie of equal discharge covers all the length: {:?}", r[0]);
    }

    /// Protects: the visibility law at LITERAL values (a test that read the constants back would pass for any value),
    /// at the owner world's scale (fit 0.46 px per cell, start share 0.06): the share is 0.06 at the fit view, 0.245
    /// at zoom 8 (halfway in octaves: 0.06^0.5), 1 from zoom 64; the map-size rule (second addendum to Ruling EN, 5.5 %) gives a 40 075 km
    /// world 0.055, a 2 000 km map 0.246 and a 500 km map 0.492 SEEN at the opening, 1 at 121 km and below; the fade is a
    /// smoothstep over half of f; and mutating the start, Z_FULL, the band or the size rule moves one number here.
    #[test]
    fn the_visibility_rule_has_the_ruled_values() {
        let (fit, st) = (0.46f32, 0.06f32);
        assert!((visible_share_at(0.46, fit, st) - 0.06).abs() < 1e-6, "{}", visible_share_at(0.46, fit, st));
        assert!((visible_share_at(0.46 * 8.0, fit, st) - 0.244949).abs() < 1e-5);
        assert!((visible_share_at(0.46 / 64.0, fit, st) - 0.0036).abs() < 1e-6);
        assert_eq!(visible_share_at(29.44, fit, st), 1.0);
        assert_eq!(visible_share_at(40.0, fit, st), 1.0);
        assert_eq!(visible_share_at(0.0, fit, st), 0.0);
        assert_eq!(visible_share_at(-1.0, fit, st), 0.0);
        assert_eq!(visible_share_at(0.01, fit, 1.0), 1.0, "a start of 1 draws everything at any zoom");
        assert!((open_share(40_075.0) - 0.055).abs() < 1e-6);
        assert!((open_share(2000.0) - 0.24620).abs() < 1e-4, "{}", open_share(2000.0));
        assert!((open_share(500.0) - 0.49240).abs() < 1e-4, "{}", open_share(500.0));
        assert!(open_share(125.0) < 1.0 && open_share(120.0) == 1.0, "capped at the whole network from 121 km");
        assert_eq!(open_share(50.0), 1.0, "capped at the whole network");
        assert_eq!(open_share(0.0), 0.055, "no width reads as a whole world");
        assert!((start_share(40_075.0) - 0.044).abs() < 1e-6);
        // At the fit view f = 0.06, so u = 0.06 is the band start (fully drawn), 0.075 its midpoint
        // (half) and 0.09 its end (gone): the viewer SEES 0.075 of the length.
        assert_eq!(river_visibility_at(0.06, 0.46, fit, st), 1.0);
        assert!((river_visibility_at(0.075, 0.46, fit, st) - 0.5).abs() < 1e-5);
        assert_eq!(river_visibility_at(0.09, 0.46, fit, st), 0.0);
        assert_eq!(river_visibility_at(0.0, 0.01, fit, st), 1.0, "the largest river is drawn at every density");
        assert_eq!(river_visibility_at(1.0, 30.0, fit, st), 1.0, "everything from Z_FULL");
        assert_eq!(river_visibility_at(f32::NAN, 0.1, fit, st), 1.0, "no rank is drawn, never hidden");
        assert_eq!(headwater_weight(0.5), 0.0);
        assert_eq!(headwater_weight(1.0), 1.0);
        assert!((headwater_weight(0.75) - 0.5).abs() < 1e-6);
        assert_eq!(headwater_weight(f32::NAN), 0.0);
    }

    /// Protects: Ruling EQ item 3 at LITERAL values (start 0.044, the whole-world share): a 2-cell stub of rank
    /// 0.01 (visible by rank at the opening view) is held back to the zoom where 2 cells reach 3 opening cells
    /// (z 1.5, f 0.0597); a 30-cell run of the same rank is unchanged (it is 3 opening cells long even zoomed out to z 0.1); a run whose last 3 cells have rank 0.02
    /// shows from the opening view (z 1, f 0.044) and no earlier, so those ranks rise to 0.044 and its head keeps
    /// 0.9 and 0.5; a run with no points is left alone; and no rank is ever lowered.
    #[test]
    fn short_stubs_wait_for_the_zoom_that_makes_them_three_cells() {
        let start = 0.044f32;
        let mut r = vec![vec![0.01f32, 0.01, 0.01], vec![0.01; 31], vec![0.9, 0.5, 0.02, 0.02, 0.02, 0.02], vec![]];
        let st = vec![vec![0.0f32, 1.0, 1.0], vec![1.0; 31], vec![0.0, 1.0, 1.0, 1.0, 1.0, 1.0], vec![]];
        hide_short_stubs(&mut r, &st, start);
        let want = visible_share_at(1.5, 1.0, start);
        assert!((want - 0.05966).abs() < 1e-4, "{want}");
        assert!(r[0].iter().all(|&u| (u - want).abs() < 1e-6), "{:?}", r[0]);
        assert!(r[1].iter().all(|&u| u == 0.01), "a long run is unchanged");
        // Run 2: the 0.02 stretch is 3 cells long, enough from z 1 (f = start = 0.044) only.
        assert_eq!(r[2], vec![0.9, 0.5, 0.044, 0.044, 0.044, 0.044]);
        assert!(r[3].is_empty());
        assert_eq!(STUB_OPEN_CELLS, 3.0);
    }

    /// Protects: Ruling EQ item 4's two pieces of plumbing, at LITERAL values. `fit_ppc_in` is the contain fit of
    /// the grid in a window (the owner's 942x603 over 2048x1311 is 0.46; a 1920x1080 window 0.8238; a degenerate
    /// grid or window 0.46, never a divide by zero), and a `ScaleGuard` holds a scale on its own thread only, nests,
    /// and restores the one before it on drop -- so an export's own window never leaks into the screen's.
    #[test]
    fn the_window_fit_and_the_held_scale() {
        assert!((fit_ppc_in((942.0, 603.0), 2048, 1311) - 0.459961).abs() < 1e-5);
        assert!((fit_ppc_in((1920.0, 1080.0), 2048, 1311) - 0.823799).abs() < 1e-5);
        assert_eq!(fit_ppc_in((0.0, 600.0), 2048, 1311), 0.46);
        assert_eq!(fit_ppc_in((942.0, 603.0), 0, 1311), 0.46);
        let outside = scale();
        {
            let _a = ScaleGuard::hold(Some((2.0, 0.5)));
            assert_eq!(scale(), (2.0, 0.5));
            {
                let _b = ScaleGuard::hold(Some((3.0, 0.25)));
                assert_eq!(scale(), (3.0, 0.25));
                let _none = ScaleGuard::hold(None);
                assert_eq!(scale(), (3.0, 0.25), "None holds nothing");
            }
            assert_eq!(scale(), (2.0, 0.5));
            let other = std::thread::spawn(scale).join().unwrap();
            assert_eq!(other, outside, "another thread never sees this thread's held scale");
        }
        assert_eq!(scale(), outside);
    }

    /// Protects: "no popping" and "zoom gains detail at every level" as properties of the law, for a whole world
    /// (start 0.06) and a small map (start 0.425): the alpha of any stroke is continuous in `ppc` (under 0.05 per 1 %
    /// step over 0.1 to 40 pixels per cell, the research's RZ-1 bar), non-decreasing in `ppc` and non-increasing in
    /// `u`, and `f` is strictly increasing below Z_FULL.
    #[test]
    fn the_visibility_rule_is_continuous_and_monotone() {
        for start in [0.06f32, 0.425] {
            let fit = 0.46f32;
            let mut ppc = 0.1f32;
            let mut prev_f = visible_share_at(ppc, fit, start);
            let mut worst = 0.0f32;
            while ppc < 40.0 {
                let next = ppc * 1.01;
                for k in 0..=200 {
                    let u = k as f32 / 200.0;
                    let (a0, a1) = (river_visibility_at(u, ppc, fit, start), river_visibility_at(u, next, fit, start));
                    assert!(a1 >= a0 - 1e-6, "alpha fell as the map zoomed in: u {u} ppc {ppc} start {start}");
                    worst = worst.max((a1 - a0).abs());
                    if k > 0 {
                        assert!(a0 <= river_visibility_at((k - 1) as f32 / 200.0, ppc, fit, start) + 1e-6, "alpha rose with rank at ppc {ppc}");
                    }
                }
                let f = visible_share_at(next, fit, start);
                if next < 29.0 {
                    assert!(f > prev_f, "f must strictly rise below Z_FULL at {next} (start {start})");
                }
                prev_f = f;
                ppc = next;
            }
            assert!(worst < 0.05, "a 1 % zoom step moved a stroke's alpha by {worst} (start {start})");
        }
    }

    /// Protects: `RasterMap::tile` placing a stroke at the tile's SAMPLE
    /// coordinate (cell centre = integer index) symmetrically on both axes, and
    /// `px_per_cell` as the geometric mean of the two axes.
    ///
    /// A tile pixel sits at SAMPLE coordinate `bx + x * cx`, where a cell's
    /// centre is its integer index -- river space puts it at `x + 0.5`. A
    /// vertical stroke on the centre of cell 6 must therefore be centred on
    /// the tile column whose sample is 6.0, symmetric about it.
    #[test]
    fn a_tile_places_a_stroke_at_its_sample_coordinate() {
        let g = one_run((0..=80).map(|i| (6.5, 1.0 + i as f32 * 0.25)).collect(), 0.5, [0.2, 0.4, 0.8], false);
        let (bx, by, cx, cy) = (4.0, 2.0, 0.25, 0.25);
        let l = rasterize(&g, &render::TerrainAppearance::default(), 33, 33, RasterMap::tile(bx, by, cx, cy));
        let col = ((6.0 - bx) / cx) as usize; // 8
        let a = |x: usize| l.at(x, 16).map_or(0.0, |p| p[3]);
        assert_eq!(a(col), 1.0, "the centre column is solid");
        assert!((a(col - 1) - a(col + 1)).abs() < 1e-6, "symmetric about sample 6.0: {} vs {}", a(col - 1), a(col + 1));
        assert!(a(col - 3) == 0.0 && a(col + 3) == 0.0, "half a cell is 2 px here: nothing 3 px out");
        // The row mapping, the same way: a horizontal stroke on the centre of
        // cell row 5 sits on tile row (5 - by) / cy = 12.
        let g = one_run((0..=80).map(|i| (3.0 + i as f32 * 0.25, 5.5)).collect(), 0.5, [0.2, 0.4, 0.8], false);
        let l = rasterize(&g, &render::TerrainAppearance::default(), 33, 33, RasterMap::tile(bx, by, cx, cy));
        let row = ((5.0 - by) / cy) as usize;
        let b = |y: usize| l.at(16, y).map_or(0.0, |p| p[3]);
        assert_eq!(b(row), 1.0);
        assert!((b(row - 1) - b(row + 1)).abs() < 1e-6, "{} vs {}", b(row - 1), b(row + 1));
        // Width density on a non-square tile is the geometric mean of the
        // two axes' pixels per cell: 4 across and 1 down read as 2.
        assert_eq!(RasterMap::tile(0.0, 0.0, 0.25, 1.0).px_per_cell(), 2.0);
        assert_eq!(RasterMap::grid().px_per_cell(), 1.0);
    }

    /// Protects: two neighbouring deep-zoom tiles filling their shared boundary
    /// column identically (same coverage and channels), so no seam shows
    /// between tiles.
    ///
    /// Two deep-zoom tiles either side of a boundary sample the same world
    /// column there (`TileBounds`: pixel 0 of the right tile IS pixel `w-1`
    /// of the left), so a stroke crossing it must fill that column the same
    /// way in both -- including where the stroke's centreline is in the
    /// neighbour and only its width reaches in.
    #[test]
    fn adjacent_tiles_fill_their_shared_column_identically() {
        let g = one_run((0..=80).map(|i| (2.0 + i as f32 * 0.2, 5.0 + i as f32 * 0.1)).collect(), 1.2, [0.2, 0.4, 0.8], false);
        let a = render::TerrainAppearance::default();
        let (w, h) = (33usize, 41usize);
        // Left tile spans x 4..12, right 12..20, both y 2..12, at 0.25 cells per pixel.
        let (cx, cy) = (8.0 / (w - 1) as f64, 10.0 / (h - 1) as f64);
        let left = rasterize(&g, &a, w, h, RasterMap::tile(4.0, 2.0, cx, cy));
        let right = rasterize(&g, &a, w, h, RasterMap::tile(12.0, 2.0, cx, cy));
        let mut drawn = 0;
        for y in 0..h {
            let (p, q) = (left.at(w - 1, y), right.at(0, y));
            assert_eq!(p.is_some(), q.is_some(), "row {y}: {p:?} vs {q:?}");
            if let (Some(p), Some(q)) = (p, q) {
                drawn += 1;
                for k in 0..4 {
                    assert!((p[k] - q[k]).abs() < 1e-3, "row {y} channel {k}: {p:?} vs {q:?}");
                }
            }
        }
        assert!(drawn >= 3, "the stroke must actually cross the shared column ({drawn} rows)");
    }

    /// Protects: the owner's RV-2 floor: `river_px_width` never returns under
    /// `MIN_STROKE_PX`, wide strokes are untouched, and a floored stroke is
    /// solid to 0.5 px with its fringe outside it.
    ///
    /// The owner's floor: a stroke narrower than a pixel is drawn at one.
    #[test]
    fn a_sub_pixel_stroke_is_drawn_one_pixel_wide() {
        // 0.3 cells at 0.9 px/cell is 0.27 px on screen; 4 cells is 3.6 px.
        let a = render::TerrainAppearance::default();
        let pt = |w: f32| RiverPoint { width_cells: w, order: 3, own_order: 3, discharge: f32::NAN, rank: 0.0, head: 1.0 };
        let hw: Vec<f32> = [0.3f32, 4.0].iter().map(|&w| river_px_width(pt(w), 0.9, &a).unwrap().0 * 0.5).collect();
        assert_eq!(hw[0], 0.5, "floored at one pixel");
        assert!((hw[1] - 1.8).abs() < 1e-6, "a wide stroke is not touched: {hw:?}");
        // And the floored stroke is a solid pixel with its fringe outside it.
        let m = stroke_mesh(&[(0.0, 0.0), (10.0, 0.0)], &hw[..1].repeat(2), &[[0.0, 0.0, 0.0, 1.0]; 2], None);
        assert_eq!((m.pts[0].1.abs(), m.pts[1].1.abs()), (1.5, 0.5));
    }

    // ---- river mouths (2026-09-27) ----------------------------------------

    /// Cell predicate for the mouth tests: water where `f(x, y)`, inside a
    /// 40 x 20 grid; off the grid is dry (as `river_draws`' own is).
    fn cells(f: impl Fn(i64, i64) -> bool) -> impl Fn(i64, i64) -> bool {
        move |x, y| (0..40).contains(&x) && (0..20).contains(&y) && f(x, y)
    }

    /// The region walk is exact: it stops on the grid line where membership
    /// changes, on either grid (cells, or the squares between centres).
    ///
    /// Protects: `inside_run`'s DDA (step, first-line distance, the
    /// open-region offset).
    #[test]
    fn the_region_walk_stops_on_the_changing_grid_line() {
        let wet = cells(|x, _| x >= 10);
        // From x = 12.25 walking -x, the drawn cells end at x = 10.
        assert_eq!(inside_run((12.25, 5.5), (-1.0, 0.0), 50.0, REGION_DRAWN, &wet), Some(2.25));
        // The open region (all four centres wet) ends half a cell further in.
        let open = |i: i64, j: i64| wet(i, j) && wet(i + 1, j) && wet(i, j + 1) && wet(i + 1, j + 1);
        assert_eq!(inside_run((12.25, 5.5), (-1.0, 0.0), 50.0, REGION_OPEN, &open), Some(1.75));
        // Capped at the limit, and `None` from outside.
        assert_eq!(inside_run((12.25, 5.5), (1.0, 0.0), 3.0, REGION_DRAWN, &wet), Some(3.0));
        // The limit is where the walk stops looking, even with dry ground
        // just past it: water x in [10, 15), limit 2 from x = 12.25.
        let strip = cells(|x, _| (10..15).contains(&x));
        assert_eq!(inside_run((12.25, 5.5), (1.0, 0.0), 2.0, REGION_DRAWN, &strip), Some(2.0));
        assert_eq!(inside_run((9.5, 5.5), (1.0, 0.0), 3.0, REGION_DRAWN, &wet), None);
        // Along y, to the grid's own edge (row 20 is off it).
        assert_eq!(inside_run((12.5, 18.5), (0.0, 1.0), 50.0, REGION_DRAWN, &wet), Some(1.5));
    }

    /// Straight into a straight coast: the centreline stands on water on every
    /// path half a cell past the drawn shore (the open region), and a cap
    /// needs no more there. Met at 45 degrees, a cap of half-extent `H` needs
    /// `H * tan(45 deg) = H` more -- plus that half cell over `cos(45 deg)` --
    /// found to within one march step.
    ///
    /// Protects: the march, the cap fit, and the geometry the margin is
    /// derived from (half-width + fringe, and the shoreline band).
    #[test]
    fn a_mouth_is_carried_until_its_whole_cap_is_on_water() {
        let wet = cells(|x, _| x >= 10);
        let r = shore_reach((10.0, 5.5), (1.0, 0.0), 3.0, &wet);
        assert_eq!(r.extra(0.0), 0.5, "centreline on open water half a cell past the shore");
        assert_eq!(r.extra(2.0), 0.5, "a straight-on cap fits as soon as the centreline does");
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let r = shore_reach((10.0, 5.5), (d, d), 3.0, &wet);
        // Corner at P - H n, n = (-d, d): x = 10 + s d - H d >= 10.5.
        let want = |h: f64| 0.5 / d + h;
        for h in [0.0f32, 1.0, 2.0] {
            let got = r.extra(h) as f64;
            let lo = want(h as f64);
            assert!(got >= lo - 1e-6 && got <= lo + REACH_STEP_CELLS + 1e-6, "H {h}: {got} vs {lo}");
        }
    }

    /// A bay: the open region is narrower than the drawn cells, so a wide cap
    /// falls back to the drawn cells, and one wider than both takes the widest
    /// fit found -- the floor, never a guess.
    ///
    /// Protects: `ShoreReach::extra`'s three answers, in order.
    #[test]
    fn a_cap_too_wide_for_open_water_falls_back_to_the_drawn_cells() {
        // Water: x >= 10, rows 3..=7 (y in [3, 8)); centre y = 5.5.
        let wet = cells(|x, y| x >= 10 && (3..8).contains(&y));
        let r = shore_reach((10.0, 5.5), (1.0, 0.0), 4.0, &wet);
        // Open rows: y in [3.5, 7.5) -> a cap of 2.0 fits.
        assert_eq!(r.extra(2.0), 0.5);
        // Drawn rows: y in [3, 8) -> 2.5 fits at once, on the shore.
        assert_eq!(r.extra(2.5), 0.0);
        // Nothing holds 3.0: the widest fit found (drawn, 2.5) is where it goes.
        assert_eq!(r.extra(3.0), 0.0);
        assert_eq!(r.open.last().map(|e| e.1), Some(2.0));
        assert_eq!(r.drawn.last().map(|e| e.1), Some(2.5));
        // Off-centre, near the bay's top row (rows 3..=8, centre y = 7.5): the
        // open region ends at y = 8.5 (its squares need the row BELOW them
        // too), half a cell short of the drawn cells' 9.
        let bay = cells(|x, y| x >= 10 && (3..9).contains(&y));
        let r = shore_reach((10.0, 7.5), (1.0, 0.0), 4.0, &bay);
        assert_eq!(r.open.last().map(|e| e.1), Some(1.0));
        assert_eq!(r.drawn.last().map(|e| e.1), Some(1.5));
    }

    /// A lake two cells across: the march stops where the centreline would
    /// reach its far shore, so no stroke is ever carried onto the land beyond.
    ///
    /// Protects: the march's stop on leaving water after entering it.
    #[test]
    fn a_stroke_is_never_carried_across_a_lake_to_the_far_shore() {
        let wet = cells(|x, _| (10..12).contains(&x));
        let r = shore_reach((10.0, 5.5), (1.0, 0.0), 40.0, &wet);
        let far = r.open.iter().chain(&r.drawn).map(|e| e.0).fold(0.0f32, f32::max);
        assert!(far < 2.0, "never past x = 12: {r:?}");
        assert!(r.extra(30.0) < 2.0, "the floor stays in the lake too");
        // A lake a tenth of a cell deep along the walk, then one dry cell, then
        // a wide water body: the march stops on leaving the first, even though
        // the second is closer than the sqrt(2) allowed for FINDING water.
        let two = cells(|x, y| (x == 10 && (9..12).contains(&y)) || x >= 12);
        let r = shore_reach((10.9, 10.5), (1.0, 0.0), 6.0, &two);
        assert!(r.drawn.iter().chain(&r.open).all(|e| e.0 < 0.2), "{r:?}");
        // An end with no water ahead is not moved at all.
        let r = shore_reach((5.0, 5.5), (-1.0, 0.0), 3.0, &wet);
        assert!(r.open.is_empty() && r.drawn.is_empty() && r.extra(0.0) == 0.0, "{r:?}");
    }

    /// Only ends flagged as shore ends move; each moves along its own last
    /// step (a head backwards), keeps its `u`, and a piece that ends on a
    /// repeated point takes the step before it -- which is what left five
    /// ends on one world short before it was handled.
    ///
    /// Protects: `extend_shore_ends`' flags, directions and `u`.
    #[test]
    fn only_shore_ends_are_carried_and_each_along_its_own_step() {
        let wet = cells(|x, _| x >= 10 || x < 2);
        let s = StrokePieces {
            // Piece 0: 2 -> 10 (a mouth at x = 10, last point repeated).
            // Piece 1: 5 -> 8 (an inland stretch, no shore flags).
            pts: vec![(2.0, 5.5), (6.0, 5.5), (10.0, 5.5), (10.0, 5.5), (5.0, 9.5), (8.0, 9.5)],
            u: vec![0.0, 1.0, 2.0, 2.0, 5.0, 6.0],
            pieces: vec![(0, 4), (4, 6)],
            shore: vec![(true, true), (false, false)],
        };
        let (out, reach) = extend_shore_ends(&s, |_| 3.0, &wet);
        assert_eq!(out.pieces, vec![(0, 6), (6, 8)], "one point each end of piece 0, none on piece 1");
        // Open water behind the head is x < 1.5 (x = 1.5 itself belongs to the
        // square [1.5, 2.5), whose right-hand cell is dry): the first march
        // step past it, 1/16 cell further.
        assert_eq!(out.pts[0], (1.4375, 5.5), "the head goes back into the water behind it");
        assert_eq!(out.pts[5], (10.5, 5.5), "the tail on, past the repeated point");
        assert_eq!((out.u[0], out.u[5]), (0.0, 2.0), "each new point keeps its end's u");
        assert!(reach[0].0.is_some() && reach[0].1.is_some() && reach[1].0.is_none() && reach[1].1.is_none());
        // The tables are measured from the NEW ends: a zero-width cap needs
        // nothing more there.
        assert_eq!(reach[0].1.as_ref().map(|r| r.extra(0.0)), Some(0.0));
        assert_eq!(reach[0].0.as_ref().map(|r| r.extra(0.0)), Some(0.0));
        assert_eq!(&out.pts[6..], &s.pts[4..], "the inland piece is untouched");
    }

    /// The widest cap any raster asks about: the colour field's, at one pixel
    /// per cell -- the widest seam width, the pad either side, the fringe.
    ///
    /// Protects: `reach_limit_cells`' terms.
    #[test]
    fn the_reach_limit_is_the_colour_fields_cap() {
        // 1 cell x 16 = 16 wide; pad 3 (800 cells); fringe 1.
        assert_eq!(reach_limit_cells(1.0, 800), 8.0 + 3.0 + 1.0);
        // A trickle is floored at one pixel: 0.5 + 6 (1600 cells) + 1.
        assert_eq!(reach_limit_cells(0.01, 1600), 0.5 + 6.0 + 1.0);
    }

    /// A raster carries a shore end on by its OWN cap: the grid raster (one
    /// pixel per cell) draws past the end exactly as far as the table says for
    /// a cap of half-width plus fringe, and not at all without a table.
    ///
    /// Protects: `for_each_span`'s use of the reach, at the piece's end.
    #[test]
    fn a_raster_carries_the_end_by_its_own_cap() {
        let a = render::TerrainAppearance::default();
        // Ends at x = 10.0.
        let pts: Vec<(f32, f32)> = (0..=30).map(|i| (2.5 + i as f32 * 0.25, 12.5)).collect();
        let mut g = one_run(pts, 1.0, [0.2, 0.4, 0.8], false);
        let bare = rasterize(&g, &a, 32, 32, RasterMap::grid());
        // Pixel 10 samples river x = 10.5: past the bare end, not drawn.
        assert!(bare.at(10, 12).is_none(), "{:?}", bare.at(10, 12));
        // 1 px wide at 1 px/cell: cap = 0.5 + 1 fringe = 1.5 cells.
        // The table fits 0.75 at 2 cells on and 1.5 at 3: the fringe is what
        // makes the cap 1.5, so the end goes 3 cells on, to x = 13.
        let reach = ShoreReach { dir: (1.0, 0.0), open: vec![(0.0, 0.25), (2.0, 0.75), (3.0, 1.5), (6.0, 4.0)], drawn: Vec::new() };
        g.runs[0].reach = vec![(None, Some(reach))];
        let carried = rasterize(&g, &a, 32, 32, RasterMap::grid());
        let p = carried.at(12, 12).expect("carried three cells on");
        assert!((p[3] - 1.0).abs() < 1e-6, "solid there: {p:?}");
        assert!(carried.at(14, 12).is_none(), "and no further than the cap needs");
    }

    /// A step in traced order becomes a straight ramp of exactly `ramp`
    /// cells, starting at the step and running downstream; upstream of the
    /// step nothing moves, and past the ramp the new order holds exactly.
    ///
    /// Protects: `blended_orders`' trailing window (a centred one would
    /// darken the reach above the confluence), its clip at the head, and its
    /// length.
    #[test]
    fn an_order_step_becomes_a_ramp_downstream_of_it() {
        // Traced orders 1 x 10 then 3 x 20; point k owns [k-0.5, k+0.5), so
        // the step is at t = 9.5.
        let po: Vec<f64> = [vec![1.0; 10], vec![3.0; 20]].concat();
        let u: Vec<f64> = vec![0.0, 5.0, 9.5, 11.5, 13.5, 17.5, 25.0];
        let o = blended_orders(&po, &u, 8.0, None);
        assert_eq!(o[0], 1.0, "the head reads its own order");
        assert_eq!(o[1], 1.0, "upstream of the step is untouched");
        assert_eq!(o[2], 1.0, "the ramp starts AT the step, not before it");
        assert!((o[3] - 1.5).abs() < 1e-12, "2 of 8 cells past: 1 + 2 x 2/8, got {}", o[3]);
        assert!((o[4] - 2.0).abs() < 1e-12, "half way: {}", o[4]);
        assert_eq!(o[5], 3.0, "8 cells past the step the new order holds exactly");
        assert_eq!(o[6], 3.0);
        // Monotone wherever the traced order is.
        let fine: Vec<f64> = (0..300).map(|i| i as f64 * 0.1).collect();
        let b = blended_orders(&po, &fine, 8.0, None);
        assert!(b.windows(2).all(|w| w[1] >= w[0] - 1e-12), "the hierarchy: never lightens downstream");
        // No blend asked for: each point's nearest traced order, the old step.
        assert_eq!(blended_orders(&po, &[9.4, 9.6], 0.0, None), vec![1.0, 3.0]);
        assert!(blended_orders(&[], &[1.0], 8.0, Some(2.0)).is_empty(), "no order, no colour invented");
        // A negative ramp is no blend, not a panic.
        assert_eq!(blended_orders(&po, &[9.4, 9.6], -1.0, Some(2.0)), vec![1.0, 3.0]);
    }

    /// A continuation's blend runs on from the colour the incoming run ended
    /// in: at its head the window reads that incoming order, and it ramps to
    /// the run's own order over `ramp` cells -- no step at the bridge.
    ///
    /// Protects: `blended_orders`' `incoming` history (without it the head
    /// restarts at its own order, the step the probe counted at 19-39
    /// continuations per world).
    #[test]
    fn a_continuation_blends_on_from_the_incoming_colour() {
        let po = vec![3.0f64; 20];
        // The head, window [-8, 0]: 7.5 cells upstream of the head at 1.5,
        // 0.5 cell of the run's own 3.
        let o = blended_orders(&po, &[0.0, 3.5, 7.5, 12.0], 8.0, Some(1.5));
        assert!((o[0] - (7.5 * 1.5 + 0.5 * 3.0) / 8.0).abs() < 1e-12, "{}", o[0]);
        assert!((o[1] - (4.0 * 1.5 + 4.0 * 3.0) / 8.0).abs() < 1e-12, "{}", o[1]);
        assert_eq!(o[2], 3.0, "a whole ramp past the head, the run's own order");
        assert_eq!(o[3], 3.0);
        // The same run as a true head: clipped, its own order from the start.
        assert_eq!(blended_orders(&po, &[0.0], 8.0, None), vec![3.0]);
    }

    /// The history a continuation arrives with is the blended order the run
    /// carried onto it ends with, settled along a chain; confluences and true
    /// heads get none.
    ///
    /// Protects: `incoming_orders`' `k == 0` test, its end point, and its
    /// settling along a chain.
    #[test]
    fn the_incoming_history_is_the_carried_runs_blended_end() {
        // 0: orders 1 x 4 then 2 x 2 (the rise 2 cells before its end), carried
        // onto 1's head; 1 carried onto 2's head; 3 joins 2 at point 5.
        let orders = vec![vec![1.0f64, 1.0, 1.0, 1.0, 2.0, 2.0], vec![2.0; 3], vec![2.0; 10], vec![1.0; 4]];
        let joins = [Some((1, 0)), Some((2, 0)), None, Some((2, 5))];
        let inc = incoming_orders(&orders, &joins, 4.0);
        // Run 0's end u = 5, window [1, 5]: cells [1, 3.5) at order 1 and
        // [3.5, 5] at order 2, so (2.5 x 1 + 1.5 x 2) / 4.
        let e0 = (2.5 * 1.0 + 1.5 * 2.0) / 4.0;
        assert_eq!(inc[0], None, "a true head has no history");
        assert!((inc[1].unwrap() - e0).abs() < 1e-12, "{:?}", inc[1]);
        // Run 1's end u = 2, window [-2, 2]: 1.5 cells of history at e0 and
        // 2.5 cells of its own 2 -- the chain's second link.
        let e1 = (1.5 * e0 + 2.5 * 2.0) / 4.0;
        assert!((inc[2].unwrap() - e1).abs() < 1e-12, "{:?}", inc[2]);
        assert_eq!(inc[3], None, "a tributary's colour never flows into its trunk's");
        // Two runs carried onto one head: the darker arrival wins, whichever
        // comes first.
        let orders = vec![vec![1.0f64; 5], vec![3.0; 5], vec![3.0; 5]];
        assert_eq!(incoming_orders(&orders, &[Some((2, 0)), Some((2, 0)), None], 4.0)[2], Some(3.0));
        // A darker tributary joining mid-run (k = 2) gives the trunk's head
        // no history.
        let trib = vec![vec![4.0f64; 5], vec![1.0; 5]];
        assert_eq!(incoming_orders(&trib, &[Some((1, 2)), None], 4.0), vec![None, None]);
        let rev = vec![vec![3.0f64; 5], vec![1.0; 5], vec![3.0; 5]];
        assert_eq!(incoming_orders(&rev, &[Some((2, 0)), Some((2, 0)), None], 4.0)[2], Some(3.0));
    }

    /// The palette at integral orders is each entry exactly (the old
    /// per-order colour), at a fractional order the rounded mix of its two
    /// neighbours, and it clamps both ends as `river_order_rgb` did.
    ///
    /// Protects: `palette_at`'s index, mix and clamps.
    #[test]
    fn the_palette_mixes_between_orders_and_clamps_its_ends() {
        let pal = [(100u8, 200u8, 0u8), (0, 100, 200), (10, 20, 30)];
        assert_eq!(palette_at(&pal, 1.0), (100, 200, 0));
        assert_eq!(palette_at(&pal, 2.0), (0, 100, 200));
        assert_eq!(palette_at(&pal, 1.5), (50, 150, 100));
        assert_eq!(palette_at(&pal, 1.25), (75, 175, 50));
        assert_eq!(palette_at(&pal, 0.0), (100, 200, 0), "below order 1 is order 1");
        assert_eq!(palette_at(&pal, 3.0), (10, 20, 30));
        assert_eq!(palette_at(&pal, 9.0), (10, 20, 30), "past the last entry is the last entry");
        // Rounded, not truncated: 0.6 of the way from 0 to 1 is 1.
        assert_eq!(palette_at(&[(0, 0, 0), (1, 1, 1)], 1.6), (1, 1, 1));
        assert_eq!(palette_at(&[(0, 0, 0), (1, 1, 1)], 1.4), (0, 0, 0));
    }

    /// A chain of continuations carries the order it ended in, and every run
    /// linked by continuations shares one de-emphasis order; a confluence
    /// (`k > 0`) carries nothing.
    ///
    /// Protects: `carry_orders`' floor (settled along a chain, never lowered),
    /// its group maximum, and its `k == 0` test.
    #[test]
    fn a_continuation_carries_its_order_and_a_confluence_does_not() {
        // 0 (ends at order 3) -> head of 1 (own 1) -> head of 2 (own 2);
        // 3 (own 1, ends 1) joins 2 at point 4: a tributary.
        // 4 (own 1) -> head of 5 (own 1): an order-1 pair stays order 1.
        let end = [Some(3i16), Some(1), Some(2), Some(1), Some(1), Some(1)];
        let own = [3i16, 1, 2, 1, 1, 1];
        let joins = [Some((1, 0)), Some((2, 0)), None, Some((2, 4)), Some((5, 0)), None];
        let c = carry_orders(&end, &own, &joins);
        assert_eq!(c[0], (0, 3), "nothing carried onto the first run");
        assert_eq!(c[1], (3, 3), "run 1 starts in run 0's end order");
        assert_eq!(c[2], (3, 3), "and passes it on through run 1 (a chain), never lowered to run 1's own 1");
        assert_eq!(c[3], (0, 1), "a tributary keeps its own order and its de-emphasis");
        assert_eq!(c[4], (0, 1));
        assert_eq!(c[5], (1, 1), "an order-1 river carried on stays order 1");
        // A run carried onto itself, or past the slice, is ignored.
        assert_eq!(carry_orders(&[Some(2)], &[2], &[Some((0, 0))]), vec![(0, 2)]);
        assert_eq!(carry_orders(&[Some(2)], &[2], &[Some((7, 0))]), vec![(0, 2)]);
        // A run with no points carries nothing (no invented order).
        assert_eq!(carry_orders(&[None, Some(1)], &[1, 1], &[Some((1, 0)), None]), vec![(0, 1), (0, 1)]);
    }

    /// The blend's length follows the grid (1/128 of its width) with a floor.
    ///
    /// Protects: `colour_ramp_cells`' scale and `COLOUR_RAMP_MIN_CELLS`.
    #[test]
    fn the_colour_ramp_scales_with_the_grid_above_a_floor() {
        assert_eq!(colour_ramp_cells(1024), 8.0);
        assert_eq!(colour_ramp_cells(2048), 16.0);
        assert_eq!(colour_ramp_cells(384), 4.0, "3 cells would be under the floor");
        assert_eq!(colour_ramp_cells(0), 4.0);
    }
}
