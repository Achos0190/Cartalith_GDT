//! **Step 5b's ground: the flanks as CB-R2's reader draws them, and the sheet ground on them** (rows S1-S3 of
//! `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust sheets on wide bare flanks: the build specification"; Ruling
//! LA (e), (o) and (p)).
//!
//! **What.** S1: every belt cell (`E` over [`FLANK_E_MIN_M`], on land) takes its nearest cell of a margin piece (the
//! 8-connected collision and ocean-continent cells, [`MARGIN_MIN_CELLS`] or more), that cell's arc length along the
//! piece and its offset from it across the piece's normal; per [`STATION_KM`] station the divide is the median offset
//! of the station's highest cells ([`DIVIDE_TOP`]), and the flank's half-width the [`HALF_PCT`]th percentile of the
//! distance from it over the flank's own ground (connected to its divide). S2: a flank is bare where under
//! [`BARE_SHARE`] of its own ground lies in the zones stage 5 raises ridges on. S3: the sheet ground is the outer part
//! ([`super::SHEET_INNER`]) of a bare flank at least [`super::SHEET_W0_KM`] wide, where `E` is over the toe, off the sea
//! and off every ridge zone.
//!
//! **Why.** The sheets must stand on the ground CB-R2's reader calls a wide bare flank, so this is the reader's own
//! geometry (`flank.geometry` and `hk.geometry` in `cartalith-native/docs/evidence/causal-belts-cb6-shapes-2026-12-15/`
//! and `../causal-belts-cb6-folded-2026-12-19/`), ported from the specification's text: no draw is random, so the
//! prototype's `sheets.ground` on the same stage-3 dump is its oracle (bar S1, at least 99 % of the union).
//!
//! **Must never:** read a river, a fold or anything stage 5 builds (only stage 3's raster, `E`, the zones and the
//! margins); draw a random number; mark a cell under the sea, at or under the toe, or in a ridge zone; or read the
//! map's neighbours across the east-west edge except on a world map (the nearest margin cell and the own ground wrap
//! there; the margin pieces, their arc length and their normals do not, as in the prototype).

use cartalith_jsmath::{js_atan2, js_cos, js_sin};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use rayon::prelude::*;

use super::{components, key, neighbours, StructureInputs, E_TOE_M, FOLDED, SHEETS, SHEET_INNER, SHEET_W0_KM};
use crate::btype;

/// S1: a cell belongs to a flank where `E` is over this, metres (`flank.geometry`'s `p1.E_MIN_M`, CB-5's first
/// prototype's belt edge, a judgement): the ground CB-R2's reader measures flanks on.
pub const FLANK_E_MIN_M: f64 = 1.0;
/// S1: a margin piece with fewer cells than this carries no flank (`cb5_proto.margins`, a judgement).
pub const MARGIN_MIN_CELLS: usize = 8;
/// S1: a margin cell's normal is fitted over its piece's cells within the larger of this many cells and [`NORMAL_KM`]
/// (`cb5_proto.margins`, a judgement).
pub const NORMAL_CELLS: f64 = 6.0;
/// S1: the normal fit's radius in km: half of `cb5_proto.STRIKE_KM`'s 150 km ("about three long whalebacks", a
/// judgement).
pub const NORMAL_KM: f64 = 75.0;
/// S1: a station along a margin piece, km (`flank.BIN_KM`; run 1's rule, `cb5_proto.trunks`).
pub const STATION_KM: f64 = 50.0;
/// S1: a station reads its divide, and each side its half-width, from this many cells or more (`flank.geometry`).
pub const STATION_MIN: usize = 5;
/// S1: the divide is the median offset of a station's cells whose `E` is at least this share of the station's highest
/// (the envelope's top tenth, `flank.geometry`).
pub const DIVIDE_TOP: f64 = 0.9;
/// S1: a flank's half-width in a station is this percentile of the distance from the divide over its own ground
/// (`flank.geometry`: the front as run 1 read it; numpy's linear percentile).
pub const HALF_PCT: f64 = 98.0;
/// S1: a station's half-width is kept only where it is over this many cells (`flank.geometry`'s `far > 2 c`).
pub const HALF_MIN_CELLS: f64 = 2.0;
/// S2: a flank is bare where less than this share of its own ground lies in the zones stage 5 raises ridges on
/// ([`FOLDED`] and [`SHEETS`]): the reader's rule (`cb8.shares`, `k6.main`).
pub const BARE_SHARE: f64 = 0.5;

/// One margin piece (S1): its cells in row-major order, each one's arc length (km) and unit normal (grid x, y).
struct Piece {
    cells: Vec<usize>,
    s: Vec<f64>,
    normal: Vec<[f64; 2]>,
}

/// **S3's sheet ground** per cell (S1 and S2 on the way), and with CB-7's trench sediment `r` (G-R6, per cell, NaN
/// where the map has no subduction margin; `None` with CB-7 off) the prism ground. `sea` is stage 3's sea. Every cell
/// off a flank, or with no margin piece on the map, is `false`.
///
/// **G-R6** (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11; Ruling LA (v)): a forearc (zone 7) cell is kept, on the
/// sheet ground and as the prism, only on the outer `PRISM_SHARE x r` of its flank (`|rel| >= (1 - PRISM_SHARE r) wfd`,
/// and `r > 0`, so an erosive margin keeps a bare crystalline forearc); the prism is the forearc's part of S3's ground
/// with no width floor and no inner share (the prototype's `prism_ground_sed`: `sheets.ground` at W0 0 and inner 0).
/// The second vector is empty when `r` is `None`, and the first is then S3's ground bit for bit.
pub(super) fn sheet_ground(inp: &StructureInputs, sea: &[bool], r: Option<&[f64]>) -> (Vec<bool>, Vec<bool>) {
    let (gw, gh, c) = (inp.gw, inp.gh, inp.frame.cell_km);
    let n = gw * gh;
    let mut out = vec![false; n];
    let mut prism = if r.is_some() { vec![false; n] } else { Vec::new() };
    let pieces = pieces(inp);
    let belt: Vec<usize> = (0..n).filter(|&i| f64::from(inp.env_m[i]) > FLANK_E_MIN_M && !sea[i]).collect();
    if pieces.is_empty() || belt.is_empty() {
        return (out, prism);
    }
    // S1: each belt cell's nearest margin cell, its piece, arc length `s` and offset `d` across the normal (km).
    let flat: Vec<(u32, u32)> =
        pieces.iter().enumerate().flat_map(|(m, p)| (0..p.cells.len()).map(move |k| (m as u32, k as u32))).collect();
    let mut kd: Vec<(i64, i64, u32)> = flat
        .iter()
        .enumerate()
        .map(|(q, &(m, k))| {
            let i = pieces[m as usize].cells[k as usize];
            ((i % gw) as i64, (i / gw) as i64, q as u32)
        })
        .collect();
    kd_build(&mut kd, 0);
    let half = gw as f64 / 2.0;
    // A world map's x wraps: the margin cells' images one map width either side give the nearest by the least image.
    let gwi = gw as i64;
    let images = [-gwi, 0, gwi];
    let images = if inp.world { &images[..] } else { &images[1..2] };
    let at: Vec<(u32, f64, f64)> = belt
        .par_iter()
        .map(|&i| {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            let mut best = (i64::MAX, u32::MAX);
            for img in images {
                kd_nearest(&kd, 0, x + img, y, &mut best);
            }
            let (m, k) = flat[best.1 as usize];
            let p = &pieces[m as usize];
            let mc = p.cells[k as usize];
            let mut dx = x as f64 - (mc % gw) as f64;
            if inp.world {
                dx = (dx + half).rem_euclid(gw as f64) - half;
            }
            let dy = y as f64 - (mc / gw) as f64;
            let nn = p.normal[k as usize];
            (m, p.s[k as usize], (dx * nn[0] + dy * nn[1]) * c)
        })
        .collect();
    let mut by_piece: Vec<Vec<usize>> = vec![Vec::new(); pieces.len()];
    for (v, a) in at.iter().enumerate() {
        by_piece[a.0 as usize].push(v);
    }
    let e = |v: usize| f64::from(inp.env_m[belt[v]]);
    // S1's divide: `rel` per belt cell, 0 where the piece reads no divide (on neither side).
    let mut rel = vec![0f64; belt.len()];
    let rels: Vec<Option<Vec<f64>>> = by_piece.par_iter().map(|here| divide(here, &at, &e)).collect();
    for (here, r) in by_piece.iter().zip(rels) {
        if let Some(r) = r {
            for (&v, x) in here.iter().zip(r) {
                rel[v] = x;
            }
        }
    }
    // S1's own ground: connected (8 neighbours, x wrapping on a world) through the piece's own cells to a cell within
    // one cell of its divide.
    let mut owner = vec![u32::MAX; n];
    for (v, &i) in belt.iter().enumerate() {
        owner[i] = at[v].0;
    }
    let (label, count) = same_owner_components(&owner, gw, gh, inp.world);
    let mut seeded = vec![false; count];
    for (v, &i) in belt.iter().enumerate() {
        if rel[v].abs() < c {
            seeded[label[i] as usize] = true;
        }
    }
    let own: Vec<bool> = belt.iter().map(|&i| seeded[label[i] as usize]).collect();
    // S1's half-width per side on own ground, NaN where none.
    let mut wfd = vec![f64::NAN; belt.len()];
    let wfds: Vec<Vec<(usize, f64)>> = by_piece.par_iter().map(|here| half_widths(here, &at, &rel, &own, c)).collect();
    for (v, w) in wfds.into_iter().flatten() {
        wfd[v] = w;
    }
    // S2: each flank's (piece, side) share of its own ground in a ridge zone.
    let ridge = |z: u8| FOLDED.contains(&z) || SHEETS.contains(&z);
    let mut tally = vec![[(0usize, 0usize); 2]; pieces.len()];
    for v in 0..belt.len() {
        if wfd[v].is_nan() {
            continue;
        }
        let t = &mut tally[at[v].0 as usize][usize::from(rel[v] < 0.0)];
        t.0 += usize::from(ridge(inp.zone[belt[v]]));
        t.1 += 1;
    }
    // S3: the outer part of a wide bare flank, over the toe, off the sea and off every ridge zone.
    for (v, &i) in belt.iter().enumerate() {
        let w = wfd[v];
        if w.is_nan() {
            continue;
        }
        let (built, all) = tally[at[v].0 as usize][usize::from(rel[v] < 0.0)];
        let bare = (built as f64) < BARE_SHARE * all as f64;
        let base = bare && f64::from(inp.env_m[i]) > E_TOE_M && !sea[i] && !ridge(inp.zone[i]);
        out[i] = base && w >= SHEET_W0_KM && rel[v].abs() >= SHEET_INNER * w;
        if let Some(r) = r {
            if inp.zone[i] == crate::belt::zone::FOREARC {
                // G-R6: NaN (no subduction margin on the map) reads as no sediment, as the prototype's `nan_to_num`.
                let rr = if r[i].is_nan() { 0.0 } else { r[i] };
                let outer = rr > 0.0 && rel[v].abs() >= (1.0 - crate::geology::beds::PRISM_SHARE * rr) * w;
                out[i] &= outer;
                prism[i] = base && outer;
            }
        }
    }
    (out, prism)
}

/// S1's margin pieces: the 8-connected pieces (no wrap) of collision and ocean-continent cells with at least
/// [`MARGIN_MIN_CELLS`] cells, in the order of their first cell (row-major), each with its arc length and normals.
fn pieces(inp: &StructureInputs) -> Vec<Piece> {
    let (gw, gh, c) = (inp.gw, inp.gh, inp.frame.cell_km);
    let on: Vec<bool> = inp.boundary_type.iter().map(|&b| b == btype::COLLISION || b == btype::SUBDUCTION_OC).collect();
    let (label, sizes) = components(&on, gw, gh, false);
    let mut cells: Vec<Vec<usize>> = sizes.iter().map(|&k| Vec::with_capacity(k)).collect();
    for (i, &l) in label.iter().enumerate() {
        if l != u32::MAX {
            cells[l as usize].push(i);
        }
    }
    cells.into_par_iter().filter(|v| v.len() >= MARGIN_MIN_CELLS).map(|cells| piece(cells, gw, gh, c)).collect()
}

/// One piece's arc length and normals (S1). Arc length: the geodesic distance through the piece's cells (8
/// neighbours, a diagonal step `sqrt 2` cells) from the cell farthest from its first cell (the first such in
/// row-major order). Normal: the principal axis of the piece's cells within the larger of [`NORMAL_CELLS`] and
/// [`NORMAL_KM`], turned a quarter turn and oriented so the tangent follows increasing arc length; `(0, 1)` with fewer
/// than three cells there.
fn piece(cells: Vec<usize>, gw: usize, gh: usize, c: f64) -> Piece {
    let d0 = geodesic(&cells, 0, gw, gh, c);
    let mut end = 0;
    for k in 1..d0.len() {
        if d0[k] > d0[end] {
            end = k;
        }
    }
    let s = geodesic(&cells, end, gw, gh, c);
    let r2 = NORMAL_CELLS.max(NORMAL_KM / c).powi(2);
    let xy: Vec<(f64, f64)> = cells.iter().map(|&i| ((i % gw) as f64, (i / gw) as f64)).collect();
    let normal = (0..cells.len())
        .into_par_iter()
        .map(|k| {
            let (x0, y0) = xy[k];
            let nb: Vec<usize> = (0..xy.len()).filter(|&j| (xy[j].0 - x0).powi(2) + (xy[j].1 - y0).powi(2) <= r2).collect();
            if nb.len() < 3 {
                return [0.0, 1.0];
            }
            let m = nb.len() as f64;
            let (mx, my) = (nb.iter().map(|&j| xy[j].0).sum::<f64>() / m, nb.iter().map(|&j| xy[j].1).sum::<f64>() / m);
            let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
            for &j in &nb {
                let (qx, qy) = (xy[j].0 - mx, xy[j].1 - my);
                sxx += qx * qx;
                sxy += qx * qy;
                syy += qy * qy;
            }
            // The principal axis of the 2 x 2 scatter (the SVD's first right singular vector).
            let th = 0.5 * js_atan2(2.0 * sxy, sxx - syy);
            let (mut tx, mut ty) = (js_cos(th), js_sin(th));
            let along: f64 = nb.iter().map(|&j| (s[j] - s[k]) * ((xy[j].0 - mx) * tx + (xy[j].1 - my) * ty)).sum();
            if along < 0.0 {
                (tx, ty) = (-tx, -ty);
            }
            [-ty, tx]
        })
        .collect();
    Piece { cells, s, normal }
}

/// Geodesic distance, km, from the piece's cell `src` to each of its cells (`cells` sorted, row-major), through the
/// piece's own cells (8 neighbours, no wrap; a diagonal step `sqrt 2` cells). Dijkstra.
fn geodesic(cells: &[usize], src: usize, gw: usize, gh: usize, c: f64) -> Vec<f64> {
    let mut dist = vec![f64::INFINITY; cells.len()];
    dist[src] = 0.0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((key(0.0), src)));
    while let Some(Reverse((kd, k))) = heap.pop() {
        let dd = dist[k];
        if kd != key(dd) {
            continue;
        }
        let (x, y) = ((cells[k] % gw) as i64, (cells[k] / gw) as i64);
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (xx, yy) = (x + dx, y + dy);
                if (dx == 0 && dy == 0) || xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 {
                    continue;
                }
                let Ok(j) = cells.binary_search(&(yy as usize * gw + xx as usize)) else { continue };
                let nd = dd + (if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 }) * c;
                if nd < dist[j] {
                    dist[j] = nd;
                    heap.push(Reverse((key(nd), j)));
                }
            }
        }
    }
    dist
}

/// A 2-d tree over the margin cells (`(x, y, index)`), built in place: each slice's middle element splits it on x at
/// even depths and on y at odd ones. The prototype's `cKDTree`.
fn kd_build(pts: &mut [(i64, i64, u32)], depth: usize) {
    if pts.len() <= 1 {
        return;
    }
    if depth.is_multiple_of(2) {
        pts.sort_unstable_by_key(|p| (p.0, p.1, p.2));
    } else {
        pts.sort_unstable_by_key(|p| (p.1, p.0, p.2));
    }
    let mid = pts.len() / 2;
    let (lo, hi) = pts.split_at_mut(mid);
    kd_build(lo, depth + 1);
    kd_build(&mut hi[1..], depth + 1);
}

/// The nearest point of a [`kd_build`] tree to `(x, y)`, folded into `best` as (squared distance, index): the least
/// pair, so a tie goes to the lower index. A far branch is searched when it may hold an equal distance too.
fn kd_nearest(pts: &[(i64, i64, u32)], depth: usize, x: i64, y: i64, best: &mut (i64, u32)) {
    if pts.is_empty() {
        return;
    }
    let mid = pts.len() / 2;
    let p = pts[mid];
    let d2 = (p.0 - x).pow(2) + (p.1 - y).pow(2);
    if (d2, p.2) < *best {
        *best = (d2, p.2);
    }
    let diff = if depth.is_multiple_of(2) { x - p.0 } else { y - p.1 };
    let (near, far) = if diff < 0 { (&pts[..mid], &pts[mid + 1..]) } else { (&pts[mid + 1..], &pts[..mid]) };
    kd_nearest(near, depth + 1, x, y, best);
    if diff * diff <= best.0 {
        kd_nearest(far, depth + 1, x, y, best);
    }
}

/// S1's divide for one piece's belt cells `here` (indices into `at`, `(piece, s, d)` per belt cell): per station
/// `floor(s / STATION_KM)` with [`STATION_MIN`] cells or more, the median `d` of its cells whose `E` is at least
/// [`DIVIDE_TOP`] of the station's highest; other stations interpolated by station index (constant past the ends).
/// Returns `rel = d - divide` per cell of `here`, or `None` where no station reads a divide.
fn divide(here: &[usize], at: &[(u32, f64, f64)], e: &impl Fn(usize) -> f64) -> Option<Vec<f64>> {
    let st: Vec<usize> = here.iter().map(|&v| (at[v].1 / STATION_KM).floor() as usize).collect();
    let mut members = vec![Vec::new(); st.iter().max()? + 1];
    for (p, &b) in st.iter().enumerate() {
        members[b].push(here[p]);
    }
    let (mut xp, mut fp) = (Vec::new(), Vec::new());
    for (b, mem) in members.iter().enumerate() {
        if mem.len() < STATION_MIN {
            continue;
        }
        let top = mem.iter().map(|&v| e(v)).fold(f64::NEG_INFINITY, f64::max);
        let mut d: Vec<f64> = mem.iter().filter(|&&v| e(v) >= DIVIDE_TOP * top).map(|&v| at[v].2).collect();
        xp.push(b as f64);
        fp.push(median(&mut d));
    }
    if xp.is_empty() {
        return None;
    }
    Some(here.iter().zip(&st).map(|(&v, &b)| at[v].2 - interp(b as f64, &xp, &fp)).collect())
}

/// S1's half-width for one piece's belt cells `here`, each side of the divide apart: per station, the [`HALF_PCT`]th
/// percentile of `|rel|` over the side's own ground ([`STATION_MIN`] cells or more), stations over [`HALF_MIN_CELLS`]
/// cells kept, read at `s / STATION_KM - 0.5` (linear, constant past the ends). Returns `(belt cell, half-width km)` for
/// each own cell on a side with a kept station; a cell with `rel == 0` is on neither side.
fn half_widths(here: &[usize], at: &[(u32, f64, f64)], rel: &[f64], own: &[bool], c: f64) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    let Some(n) = here.iter().map(|&v| (at[v].1 / STATION_KM).floor() as usize).max() else { return out };
    for side in [1.0f64, -1.0] {
        let on = |v: usize| side * rel[v] > 0.0 && own[v];
        let mut members = vec![Vec::new(); n + 1];
        for &v in here.iter().filter(|&&v| on(v)) {
            members[(at[v].1 / STATION_KM).floor() as usize].push(side * rel[v]);
        }
        let (mut xp, mut fp) = (Vec::new(), Vec::new());
        for (b, mem) in members.iter_mut().enumerate() {
            if mem.len() >= STATION_MIN {
                let far = percentile(mem, HALF_PCT);
                if far > HALF_MIN_CELLS * c {
                    xp.push(b as f64);
                    fp.push(far);
                }
            }
        }
        if xp.is_empty() {
            continue;
        }
        out.extend(here.iter().filter(|&&v| on(v)).map(|&v| (v, interp(at[v].1 / STATION_KM - 0.5, &xp, &fp))));
    }
    out
}

/// numpy's linear percentile (`np.percentile`): sorts `v` (no NaN reaches it: every offset is
/// finite) and interpolates between the two order statistics about `q / 100 (n - 1)`, from the nearer end as numpy's
/// `_lerp` does. `v` must not be empty.
fn percentile(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let at = q / 100.0 * (v.len() - 1) as f64;
    let lo = at.floor() as usize;
    let hi = (lo + 1).min(v.len() - 1);
    let t = at - lo as f64;
    let (a, b) = (v[lo], v[hi]);
    if t >= 0.5 {
        b - (b - a) * (1.0 - t)
    } else {
        a + (b - a) * t
    }
}

/// numpy's `np.median`: the middle of `v` sorted, or the mean of its two middle values. `v` must not be empty.
fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let h = v.len() / 2;
    if v.len() % 2 == 1 {
        v[h]
    } else {
        (v[h - 1] + v[h]) / 2.0
    }
}

/// numpy's `np.interp`: `fp` at `x` over increasing `xp`, linear, `fp`'s first or last value past the ends, and
/// exactly `fp[j]` at `x == xp[j]`. `xp` must not be empty.
fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    if x <= xp[0] {
        return fp[0];
    }
    if x >= xp[n - 1] {
        return fp[n - 1];
    }
    let j = xp.partition_point(|&v| v <= x) - 1;
    (fp[j + 1] - fp[j]) / (xp[j + 1] - xp[j]) * (x - xp[j]) + fp[j]
}

/// 8-connected components of cells sharing one owner (`u32::MAX`: no owner), x wrapping on a world map: each cell's
/// label (`u32::MAX` off every owner) and how many there are. S1's own ground: a piece's cells joined only through the
/// piece's own cells.
fn same_owner_components(owner: &[u32], gw: usize, gh: usize, wrap: bool) -> (Vec<u32>, usize) {
    let mut label = vec![u32::MAX; owner.len()];
    let mut next = 0u32;
    let mut stack = Vec::new();
    for start in 0..owner.len() {
        if owner[start] == u32::MAX || label[start] != u32::MAX {
            continue;
        }
        label[start] = next;
        stack.push(start);
        while let Some(i) = stack.pop() {
            for (j, _) in neighbours(i, gw, gh, wrap) {
                if owner[j] == owner[start] && label[j] == u32::MAX {
                    label[j] = next;
                    stack.push(j);
                }
            }
        }
        next += 1;
    }
    (label, next as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: numpy's readers as S1 uses them, against numpy's own values (computed apart, numpy 2.4.6):
    /// `np.percentile(range(1, 11), 98)` is 9.82, and to the bit `np.percentile([0.3, 1e9], 98)` is 980000000.006 and
    /// `np.percentile([0.1, 0.7], 70)` 0.5199999999999999 (numpy's `_lerp` counts back from the upper value where
    /// `t >= 0.5`; the plain `a + (b - a) t` gives 980000000.0059999 and 0.52); `np.median([4, 1, 3, 2])` is 2.5 and of
    /// `[3, 1, 2]` 2; `np.interp` on `([0, 2, 4], [0, 10, 30])` reads 15 at 2.5, exactly 10 at 2, and 0 and 30 past the
    /// ends. MUTATIONS: the `_lerp` branch dropped; the median's upper middle on an even count.
    #[test]
    fn the_readers_are_numpys() {
        let mut v: Vec<f64> = (1..=10).map(f64::from).collect();
        assert!((percentile(&mut v, 98.0) - 9.82).abs() < 1e-12);
        assert_eq!(percentile(&mut [0.3, 1e9], 98.0).to_bits(), 980_000_000.006_f64.to_bits());
        assert_eq!(percentile(&mut [0.1, 0.7], 70.0).to_bits(), 0.519_999_999_999_999_9_f64.to_bits());
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), 2.5);
        assert_eq!(median(&mut [3.0, 1.0, 2.0]), 2.0);
        let (xp, fp) = ([0.0, 2.0, 4.0], [0.0, 10.0, 30.0]);
        assert_eq!(interp(2.5, &xp, &fp), 15.0);
        assert_eq!(interp(2.0, &xp, &fp), 10.0);
        assert_eq!((interp(-1.0, &xp, &fp), interp(9.0, &xp, &fp)), (0.0, 30.0));
    }

    /// Protects: S1's nearest margin cell: the 2-d tree finds, for every query, the least (squared distance, index) a
    /// brute-force scan finds, ties to the lower index, over 500 points on a 40 x 40 grid (many ties) and 2 000 queries.
    #[test]
    fn the_tree_finds_the_nearest_margin_cell() {
        let mut h = 0x2545_f491_4f6c_dd1du64;
        let mut next = |m: i64| {
            h ^= h << 13;
            h ^= h >> 7;
            h ^= h << 17;
            (h % m as u64) as i64
        };
        let pts: Vec<(i64, i64, u32)> = (0..500).map(|q| (next(40), next(40), q)).collect();
        let mut kd = pts.clone();
        kd_build(&mut kd, 0);
        for _ in 0..2000 {
            let (x, y) = (next(60) - 10, next(60) - 10);
            let mut best = (i64::MAX, u32::MAX);
            kd_nearest(&kd, 0, x, y, &mut best);
            let want = pts.iter().map(|p| ((p.0 - x).pow(2) + (p.1 - y).pow(2), p.2)).min().unwrap();
            assert_eq!(best, want, "query ({x}, {y})");
        }
    }

    /// Protects: S1's margin piece on a diagonal of 41 cells at 1.5625 km: its arc length runs from the cell farthest
    /// from the first (row-major) cell, so it is `(40 - k) sqrt 2` cells at cell `(k, k)`; its normal is the diagonal's
    /// tangent turned a quarter turn, the tangent following the arc length: `(1, -1) / sqrt 2` everywhere. A piece of
    /// seven cells carries no flank. MUTATIONS: the normal not oriented by the arc length; `MARGIN_MIN_CELLS` 8 to 7.
    #[test]
    fn a_margin_piece_reads_its_arc_and_normal() {
        let (gw, gh, c) = (50usize, 50usize, 1.5625);
        let cells: Vec<usize> = (0..41).map(|k| k * gw + k).collect();
        let p = piece(cells, gw, gh, c);
        let r = std::f64::consts::FRAC_1_SQRT_2;
        for k in 0..41 {
            assert!((p.s[k] - (40 - k) as f64 * std::f64::consts::SQRT_2 * c).abs() < 1e-9, "arc at {k}: {}", p.s[k]);
            assert!((p.normal[k][0] - r).abs() < 1e-9 && (p.normal[k][1] + r).abs() < 1e-9, "normal at {k}: {:?}", p.normal[k]);
        }
        let mut seven = vec![0u8; gw * gh];
        for k in 0..7 {
            seven[k * gw + 20] = btype::SUBDUCTION_OC;
        }
        let mut eight = seven.clone();
        eight[7 * gw + 20] = btype::COLLISION;
        let z = vec![0u8; gw * gh];
        let f = vec![0f32; gw * gh];
        let nrm = vec![[0f32, 1.0]; gw * gh];
        let inp = |bt| StructureInputs {
            gw,
            gh,
            world: false,
            frame: crate::planet_window::PlanetFrame { x0_km: 0.0, y0_km: 0.0, cell_km: c },
            seed: 1,
            field: &f,
            c0: 0.0,
            per_m: 1.0,
            env_m: &f,
            zone: &z,
            normal: &nrm,
            boundary_type: bt,
            folds: true,
            sheets: true,
            rock: false,
        };
        assert!(pieces(&inp(&seven)).is_empty(), "seven cells carry no flank");
        assert_eq!(pieces(&inp(&eight)).len(), 1, "eight do");
    }
}
