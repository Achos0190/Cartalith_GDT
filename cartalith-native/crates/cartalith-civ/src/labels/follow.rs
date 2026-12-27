//! The lines an AREA or SPINE name is laid along (the rest of Ruling IT item 2 and Ruling IU item 9, owner 2026-12-05):
//! a named lake's long axis and a named ridge's crest. Both feed [`super::line_label_layout`], the same per-glyph
//! layout the river names use (25 degree turn limit, spacing floor, upright), so this module only finds the line.
//!
//! Behind `WorldParams::labels_follow_lines` (`DECISIONS.md` section 7p) at its one caller,
//! `cartalith_godot::label_bridge::line` (`WorldGen::follow_label_lines`); nothing here reads a switch, and nothing
//! here moves a label's anchor, name or key: a name that cannot be laid along its line is drawn at its point as before.
//!
//! Must never read or write a world field beyond the slices handed in, and never answer a line off the feature it names
//! (a lake's line point on land, a crest that steps into the sea).

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_atan2, js_cos, js_sin};

/// A lake whose shape is closer to round than this (the square root of its cell cloud's two principal variances, long
/// over short) is named along the horizontal, not along its principal axis: a near-round lake's axis is decided by
/// a few shoreline cells and would tilt its name at random. 1.5 is a labelled judgement (a 3:2 ellipse reads as
/// oriented, a rounder one does not); the cartographic rule it follows, horizontal names for compact water bodies and
/// names along the length of elongated ones, is Imhof's, recalled and not re-read.
pub const LAKE_AXIS_MIN_ELONGATION: f64 = 1.5;

/// The share of a lake's widest cross-section a stretch must keep to carry its name: the line runs only over the
/// longest run of one-cell slices at least this wide, so a name is never laid into a lake's tapering ends or a
/// narrow neck where its glyphs would stand on the shore. A labelled judgement.
pub const LAKE_AXIS_WIDE_FRAC: f64 = 0.5;

/// How many one-cell slices either side a lake's centre line is averaged over, so a long lake's line follows its bends
/// and not its shoreline's cell steps. A labelled judgement (five cells).
pub const LAKE_AXIS_SMOOTH_BINS: usize = 2;

/// How far a ridge's crest is followed either side of its landmark, in grid steps. A labelled judgement: long enough
/// that a range's name fits it at the zooms where the range is drawn as relief, short enough that the walk stays on
/// the one range its landmark stands on.
pub const CREST_MAX_STEPS: usize = 32;

/// The crest walk stops where the ground falls below this share of the landmark's own height above sea: the name
/// stays on the high ground it names and does not run down a spur into a valley. A labelled judgement.
pub const CREST_KEEP_FRAC: f64 = 0.6;

/// A line a name may follow, in grid cells (a cell's centre is `x + 0.5`, as every label anchor), plus the narrowest
/// width of water across it for a lake (`None` for a crest, which has no width to fit inside).
#[derive(Debug, Clone, PartialEq)]
pub struct FollowLine {
    pub points: Vec<(f64, f64)>,
    pub width: Option<f64>,
}

/// The line a lake's name follows: the smoothed centre line of its widest stretch along its principal axis.
///
/// `cells` are the lake's cell indices on a `gw`-wide grid (one 4-connected component of the drawn water, as
/// [`super::lake_features`] finds them). The cells are cut into one-cell slices across the axis (the horizontal for a
/// lake rounder than [`LAKE_AXIS_MIN_ELONGATION`]); each slice's mean offset is averaged with
/// [`LAKE_AXIS_SMOOTH_BINS`] neighbours either side, and the line is the longest run of consecutive slices at least
/// [`LAKE_AXIS_WIDE_FRAC`] of the widest whose centre falls on the lake's own cells. `width` is the narrowest of those
/// slices' cell counts, i.e. the lake's width across the line in cells. A compact lake gives a straight line, a long
/// winding one a line through its middle that bends with it.
///
/// `None` when fewer than two slices qualify (a lake too small or too ragged to carry a line). Pure and deterministic.
pub fn lake_axis_line(cells: &[usize], gw: usize) -> Option<FollowLine> {
    axis_line(cells, gw, &|_| 1.0)
}

/// [`lake_axis_line`] with each cell's offset across the axis weighted by `weight(cell)` (finite, positive) in its
/// slice's mean, so the line keeps to the heavy cells of each slice: Ruling JI's range spine weights a cell by its height
/// above the range floor, which draws the line toward the crest. Weight 1 everywhere is [`lake_axis_line`] exactly
/// (`t * 1.0` is `t`, and a sum of ones is the count). The slice widths (the wide-stretch rule, `width`) stay cell counts.
pub(super) fn axis_line(cells: &[usize], gw: usize, weight: &dyn Fn(usize) -> f64) -> Option<FollowLine> {
    let (mx, my, l1, l2, axis) = principal_axis(cells, gw)?;
    let pt = |i: usize| ((i % gw) as f64, (i / gw) as f64);
    let elongated = l2 <= 0.0 || (l1 / l2).sqrt() >= LAKE_AXIS_MIN_ELONGATION;
    let theta = if elongated { axis } else { 0.0 };
    let (u, v) = ((js_cos(theta), js_sin(theta)), (-js_sin(theta), js_cos(theta)));
    let st: Vec<(f64, f64, f64)> = cells
        .iter()
        .map(|&i| {
            let (x, y) = pt(i);
            ((x - mx) * u.0 + (y - my) * u.1, (x - mx) * v.0 + (y - my) * v.1, weight(i))
        })
        .collect();
    let smin = st.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let smax = st.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let nb = (smax - smin).floor() as usize + 1;
    let mut count = vec![0usize; nb];
    let mut tsum = vec![0.0f64; nb];
    let mut wsum = vec![0.0f64; nb];
    for &(s, t, w) in &st {
        let b = ((s - smin).floor() as usize).min(nb - 1);
        count[b] += 1;
        tsum[b] += t * w;
        wsum[b] += w;
    }
    let smooth: Vec<Option<f64>> = (0..nb)
        .map(|b| {
            if count[b] == 0 {
                return None;
            }
            let (lo, hi) = (b.saturating_sub(LAKE_AXIS_SMOOTH_BINS), (b + LAKE_AXIS_SMOOTH_BINS).min(nb - 1));
            let (mut acc, mut k) = (0.0, 0.0);
            for j in lo..=hi {
                if count[j] > 0 {
                    acc += tsum[j] / wsum[j];
                    k += 1.0;
                }
            }
            Some(acc / k)
        })
        .collect();
    let wmax = *count.iter().max()? as f64;
    let mut on: Vec<bool> = vec![false; cells.iter().max().map_or(0, |&m| m + 1)];
    for &i in cells {
        on[i] = true;
    }
    let point = |b: usize, t: f64| {
        let s = smin + b as f64 + 0.5;
        (mx + s * u.0 + t * v.0, my + s * u.1 + t * v.1)
    };
    let on_lake = |p: (f64, f64)| {
        let (x, y) = (p.0.round(), p.1.round());
        x >= 0.0 && y >= 0.0 && (x as usize) < gw && on.get(y as usize * gw + x as usize).copied().unwrap_or(false)
    };
    // The longest run of consecutive qualifying slices; the first such run on a tie, so the answer is total.
    let (mut best, mut cur): ((usize, usize), Option<usize>) = ((0, 0), None);
    for b in 0..=nb {
        let ok = b < nb && smooth[b].is_some_and(|t| count[b] as f64 >= LAKE_AXIS_WIDE_FRAC * wmax && on_lake(point(b, t)));
        match (ok, cur) {
            (true, None) => cur = Some(b),
            (false, Some(a)) => {
                if b - a > best.1 - best.0 {
                    best = (a, b);
                }
                cur = None;
            }
            _ => {}
        }
    }
    if best.1 - best.0 < 2 {
        return None;
    }
    let points = (best.0..best.1).map(|b| {
        let (x, y) = point(b, smooth[b].unwrap_or(0.0));
        (x + super::CELL_CENTRE, y + super::CELL_CENTRE)
    });
    let width = (best.0..best.1).map(|b| count[b] as f64).fold(f64::INFINITY, f64::min);
    Some(FollowLine { points: points.collect(), width: Some(width) })
}

/// The principal axis of a cell cloud on a `gw`-wide grid: `(mean x, mean y, long variance sum, short variance sum,
/// long axis angle in radians)`, cell coordinates at the cell index (no half-cell offset). Shared by
/// The turn that puts a body which reaches over a wrapping world's date line in one piece: add it to each column, modulo
/// `gw`. It brings the first column the body does not stand on to the east edge. `0` when it stands on every column (it
/// goes all round the world, and no turn helps). `cells` are cell indices on a grid `gw` wide.
pub(crate) fn seam_shift(cells: &[usize], gw: usize) -> usize {
    let mut on = vec![false; gw];
    cells.iter().for_each(|&i| on[i % gw] = true);
    on.iter().position(|&taken| !taken).map_or(0, |free| gw - 1 - free)
}

/// [`lake_axis_line`] and Ruling JI's `range_features` (which judges a range's elongation by it). `None` for fewer
/// than two cells or `gw == 0`. Pure.
pub(super) fn principal_axis(cells: &[usize], gw: usize) -> Option<(f64, f64, f64, f64, f64)> {
    if cells.len() < 2 || gw == 0 {
        return None;
    }
    let n = cells.len() as f64;
    let pt = |i: usize| ((i % gw) as f64, (i / gw) as f64);
    let (mut mx, mut my) = (0.0, 0.0);
    for &i in cells {
        let (x, y) = pt(i);
        mx += x;
        my += y;
    }
    mx /= n;
    my /= n;
    let (mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0);
    for &i in cells {
        let (x, y) = pt(i);
        sxx += (x - mx) * (x - mx);
        syy += (y - my) * (y - my);
        sxy += (x - mx) * (y - my);
    }
    // Principal variances of a symmetric 2x2: half the trace plus and minus the discriminant.
    let half_tr = (sxx + syy) / 2.0;
    let disc = (((sxx - syy) / 2.0).powi(2) + sxy * sxy).sqrt();
    Some((mx, my, half_tr + disc, half_tr - disc, 0.5 * js_atan2(2.0 * sxy, sxx - syy)))
}

/// The eight grid steps, counter-clockwise on a y-down grid from east: index `k` and `k + 4` are opposite.
const STEPS: [(i64, i64); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];

/// The line a ridge's name follows: its crest, walked both ways from the ridge's own cell `(x, y)`.
///
/// The walk starts along the axis whose two neighbours are the higher (the lower of the pair, highest over the four
/// axes; the crest is the direction the ground stays up), and each step takes the highest of the three cells ahead
/// (straight on, or one eighth-turn either side; straight on wins a tie), never a cell already taken. It stops at the
/// grid's edge (no wrap: a wrapped world's crest ends at the seam), at the sea, below [`CREST_KEEP_FRAC`] of the
/// start's height above `sea`, or after [`CREST_MAX_STEPS`] steps. The answer runs from one end to the other through
/// the start, at cell centres.
///
/// `None` when the start is not above `sea`, is off the grid, or neither direction takes a step. Pure and
/// deterministic.
pub fn crest_line(field: &[f32], gw: usize, gh: usize, sea: f64, x: usize, y: usize) -> Option<FollowLine> {
    if x >= gw || y >= gh || field.len() < gw * gh {
        return None;
    }
    let h = |x: i64, y: i64| -> Option<f64> {
        (x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh).then(|| field[y as usize * gw + x as usize] as f64)
    };
    let h0 = field[y * gw + x] as f64;
    if !(h0 > sea) {
        return None;
    }
    let floor = sea + CREST_KEEP_FRAC * (h0 - sea);
    let (x0, y0) = (x as i64, y as i64);
    let mut k0 = 0;
    let mut best = f64::NEG_INFINITY;
    for k in 0..4 {
        let (dx, dy) = STEPS[k];
        let lo = match (h(x0 + dx, y0 + dy), h(x0 - dx, y0 - dy)) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) | (None, Some(a)) => a,
            _ => continue,
        };
        if lo > best {
            best = lo;
            k0 = k;
        }
    }
    let mut taken: std::collections::BTreeSet<(i64, i64)> = std::collections::BTreeSet::new();
    taken.insert((x0, y0));
    let walk = |mut k: usize, taken: &mut std::collections::BTreeSet<(i64, i64)>| {
        let (mut cx, mut cy) = (x0, y0);
        let mut out: Vec<(i64, i64)> = Vec::new();
        for _ in 0..CREST_MAX_STEPS {
            let mut pick: Option<(usize, f64)> = None;
            for kk in [k, (k + 7) % 8, (k + 1) % 8] {
                let (nx, ny) = (cx + STEPS[kk].0, cy + STEPS[kk].1);
                let Some(hn) = h(nx, ny) else { continue };
                if hn <= sea || hn < floor || taken.contains(&(nx, ny)) {
                    continue;
                }
                if pick.is_none_or(|(_, hp)| hn > hp) {
                    pick = Some((kk, hn));
                }
            }
            let Some((kk, _)) = pick else { break };
            k = kk;
            cx += STEPS[kk].0;
            cy += STEPS[kk].1;
            taken.insert((cx, cy));
            out.push((cx, cy));
        }
        out
    };
    let fwd = walk(k0, &mut taken);
    let back = walk(k0 + 4, &mut taken);
    if fwd.is_empty() && back.is_empty() {
        return None;
    }
    let c = |p: (i64, i64)| (p.0 as f64 + super::CELL_CENTRE, p.1 as f64 + super::CELL_CENTRE);
    let points: Vec<(f64, f64)> = back.iter().rev().copied().chain(std::iter::once((x0, y0))).chain(fwd).map(c).collect();
    Some(FollowLine { points, width: None })
}

/// Tests of the lake-axis and crest lines on filled ellipses (lakes) and a ridge field, whose long axis is known by construction.
#[cfg(test)]
mod tests {
    use super::*;

    /// Cells of a filled ellipse on a `gw`-wide grid, centred at `(cx, cy)` with half-axes `a`, `b`, turned by `rot`.
    fn ellipse(gw: usize, gh: usize, cx: f64, cy: f64, a: f64, b: f64, rot: f64) -> Vec<usize> {
        let (c, s) = (rot.cos(), rot.sin());
        (0..gw * gh)
            .filter(|&i| {
                let (dx, dy) = ((i % gw) as f64 - cx, (i / gw) as f64 - cy);
                let (u, v) = (dx * c + dy * s, -dx * s + dy * c);
                (u / a).powi(2) + (v / b).powi(2) <= 1.0
            })
            .collect()
    }

    /// The direction of the line from its first point to its last, radians (`atan2`): what the tests compare with the ellipse's known axis.
    fn angle(l: &FollowLine) -> f64 {
        let (a, b) = (l.points[0], *l.points.last().unwrap());
        (b.1 - a.1).atan2(b.0 - a.0)
    }

    /// Protects: an elongated lake's line runs along its long axis (a 30 degree ellipse, 3:1), lies inside it, spans most
    /// of its length, and its width is the lake's across the line, not along it.
    #[test]
    fn an_elongated_lake_is_named_along_its_long_axis() {
        let cells = ellipse(80, 60, 40.0, 30.0, 24.0, 8.0, 30f64.to_radians());
        let l = lake_axis_line(&cells, 80).expect("a 3:1 lake carries a line");
        let a = angle(&l).to_degrees();
        let a = if a < -90.0 { a + 180.0 } else if a > 90.0 { a - 180.0 } else { a };
        assert!((a - 30.0).abs() < 4.0, "line at {a} degrees, lake at 30");
        let span = ((l.points[0].0 - l.points.last().unwrap().0).powi(2) + (l.points[0].1 - l.points.last().unwrap().1).powi(2)).sqrt();
        assert!(span > 30.0 && span < 48.0, "span {span} of a 48-cell lake");
        let w = l.width.unwrap();
        assert!((8.0..=17.0).contains(&w), "narrowest wide slice {w} cells of a 16-cell-wide lake");
        for &(x, y) in &l.points {
            let i = (y - 0.5).round() as usize * 80 + (x - 0.5).round() as usize;
            assert!(cells.contains(&i), "line point ({x}, {y}) off the lake");
        }
    }

    /// Protects: a near-round lake is named on the horizontal ([`LAKE_AXIS_MIN_ELONGATION`]), not at whatever tilt its
    /// shoreline cells give the principal axis. MUTATION: `LAKE_AXIS_MIN_ELONGATION` 1.5 -> 1.0 tilts this to about 45.
    #[test]
    fn a_round_lake_is_named_on_the_horizontal() {
        let cells = ellipse(60, 60, 30.0, 30.0, 12.0, 10.0, 45f64.to_radians());
        let l = lake_axis_line(&cells, 60).unwrap();
        // Across horizontal slices the line is the shape's conjugate diameter (about 10 degrees for a 6:5 lake at 45):
        // measured against the 45 degrees its own principal axis gives.
        assert!(angle(&l).to_degrees().abs() < 15.0, "a 6:5 lake's line tilts {}", angle(&l).to_degrees());
    }

    /// Protects: the line keeps to the lake's wide stretch ([`LAKE_AXIS_WIDE_FRAC`]): a 24-cell lake with a 2-cell-wide,
    /// 20-cell tail is named along the body, and its width is the body's. MUTATION: `LAKE_AXIS_WIDE_FRAC` 0.5 -> 0.0
    /// runs the line down the tail.
    #[test]
    fn a_narrow_tail_does_not_carry_the_name() {
        let gw = 80;
        let mut cells: Vec<usize> = Vec::new();
        for y in 10..22 {
            for x in 10..34 {
                cells.push(y * gw + x);
            }
        }
        for y in 15..17 {
            for x in 34..54 {
                cells.push(y * gw + x);
            }
        }
        let l = lake_axis_line(&cells, gw).unwrap();
        let xmax = l.points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        assert!(xmax < 35.0, "the line runs into the tail to x {xmax}");
        assert!(l.width.unwrap() >= 12.0, "width {:?}", l.width);
    }

    /// Protects: a long curving lake's line follows its curve through its middle ([`LAKE_AXIS_SMOOTH_BINS`] averaging,
    /// points on the lake) rather than its chord: a 6-cell-wide arc of radius 60 over 60 degrees, whose chord's middle
    /// lies 8 cells off the water. A lake bending much more than that is cut by the slices twice; its line is then the
    /// longest run of slices whose centre is on the water (`lake_axis_line`'s doc).
    #[test]
    fn a_curving_lake_keeps_its_line_on_the_water() {
        let (gw, gh) = (100usize, 60usize);
        let cells: Vec<usize> = (0..gw * gh)
            .filter(|&i| {
                let (dx, dy) = ((i % gw) as f64 - 50.0, (i / gw) as f64 - 70.0);
                let (r, a) = (dx.hypot(dy), dy.atan2(dx).to_degrees());
                (57.0..63.0).contains(&r) && (-120.0..=-60.0).contains(&a)
            })
            .collect();
        let l = lake_axis_line(&cells, gw).unwrap();
        assert!(l.points.len() >= 40, "{} points", l.points.len());
        for &(x, y) in &l.points {
            let i = (y - 0.5).round() as usize * gw + (x - 0.5).round() as usize;
            assert!(cells.contains(&i), "line point ({x}, {y}) off the lake");
        }
        let mid = l.points[l.points.len() / 2];
        assert!(mid.1 < 13.5, "the middle of the line at y {} follows the arc's top (y about 10), not its chord", mid.1);
    }

    /// Protects: a slice whose centre falls on land is not part of the line: a U-shaped lake's arms, cut together by
    /// each slice, have their mean in the dry middle, so the line keeps to the bar that joins them. MUTATION: dropping
    /// the `on_lake` test lays the line across the land between the arms.
    #[test]
    fn a_slice_centred_on_land_is_left_out() {
        let gw = 60;
        let mut cells: Vec<usize> = Vec::new();
        for y in 0..40 {
            for x in 10..40 {
                let arm = x < 16 || x >= 34;
                if arm || y >= 34 {
                    cells.push(y * gw + x);
                }
            }
        }
        let l = lake_axis_line(&cells, gw).expect("the bar carries a line");
        for &(x, y) in &l.points {
            let i = (y - 0.5).round() as usize * gw + (x - 0.5).round() as usize;
            assert!(cells.contains(&i), "line point ({x}, {y}) on the land inside the U");
        }
    }

    /// Protects: the centre line is smoothed over [`LAKE_AXIS_SMOOTH_BINS`] slices either side, so a shore notched one
    /// cell in every other column does not zigzag the line (and the name laid on it). MUTATION: `LAKE_AXIS_SMOOTH_BINS`
    /// 2 -> 0 gives a step of about half a cell between neighbouring points.
    #[test]
    fn a_notched_shore_does_not_zigzag_the_line() {
        let gw = 80;
        let mut cells: Vec<usize> = Vec::new();
        for x in 10..70 {
            for y in 10..18 {
                cells.push(y * gw + x);
            }
            if x % 2 == 0 {
                cells.push(18 * gw + x);
            }
        }
        let l = lake_axis_line(&cells, gw).unwrap();
        let worst = l.points.windows(2).map(|w| (w[1].1 - w[0].1).abs()).fold(0.0, f64::max);
        assert!(worst < 0.2, "neighbouring points step {worst} cells across the line");
    }

    /// Protects: a lake too small or ragged for two wide slices has no line, never a one-point line.
    #[test]
    fn a_tiny_lake_has_no_line() {
        assert_eq!(lake_axis_line(&[5], 10), None);
        assert_eq!(lake_axis_line(&[], 10), None);
    }

    /// A field with a straight NE-running crest (height falls off with distance from the line `y = x`) on a 40 x 40
    /// grid, sea 0.
    fn ridge_field() -> Vec<f32> {
        (0..1600)
            .map(|i| {
                let (x, y) = ((i % 40) as f32, (i / 40) as f32);
                (1.0 - ((x - y).abs() / 6.0)).max(-0.2)
            })
            .collect()
    }

    /// Protects: the crest walk follows the crest both ways from the landmark (here the diagonal), and stops at
    /// [`CREST_MAX_STEPS`] each way. MUTATION: starting along the lower axis (`lo > best` -> `lo < best`) walks off the
    /// crest and fails the on-crest check.
    #[test]
    fn a_crest_is_walked_both_ways_along_the_ridge() {
        let f = ridge_field();
        let l = crest_line(&f, 40, 40, 0.0, 20, 20).unwrap();
        assert_eq!(l.width, None);
        assert!(l.points.len() >= 30, "{} points", l.points.len());
        assert!(l.points.len() <= 2 * CREST_MAX_STEPS + 1);
        for &(x, y) in &l.points {
            assert!((x - y).abs() < 1e-9, "({x}, {y}) off the crest");
        }
        assert!(l.points.contains(&(20.5, 20.5)), "the line passes through the landmark's cell");
    }

    /// Protects: the walk stops where the ground falls below [`CREST_KEEP_FRAC`] of the start's height: a crest that
    /// slopes down eastward from x 20 ends before x 30. MUTATION: `CREST_KEEP_FRAC` 0.6 -> 0.0 runs to the sea.
    #[test]
    fn a_crest_stops_where_it_falls_off_the_high_ground() {
        let gw = 60;
        let f: Vec<f32> = (0..gw * 20)
            .map(|i| {
                let (x, y) = ((i % gw) as f32, (i / gw) as f32);
                let crest = if x <= 20.0 { 1.0 } else { (1.0 - (x - 20.0) / 25.0).max(0.01) };
                crest - (y - 10.0).abs() * 0.1
            })
            .collect();
        let l = crest_line(&f, gw, 20, 0.0, 20, 10).unwrap();
        let xmax = l.points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
        assert!(xmax < 31.0, "crest ran to x {xmax}");
        assert!(xmax > 25.0, "crest stopped at x {xmax}");
    }

    /// Protects: no crest for a start at or under the sea, off the grid, or on a lone summit with nowhere to go.
    #[test]
    fn no_crest_without_high_ground() {
        let f = ridge_field();
        assert_eq!(crest_line(&f, 40, 40, 2.0, 20, 20), None, "start under the sea");
        assert_eq!(crest_line(&f, 40, 40, 0.0, 40, 0), None, "off the grid");
        let mut spike = vec![0.0f32; 100];
        spike[55] = 1.0;
        assert_eq!(crest_line(&spike, 10, 10, 0.0, 5, 5), None, "a lone spike");
    }
}
