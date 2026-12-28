//! Region selection geometry — `UNIFIED_TOOL_PLAN.md` milestone E,
//! the Region select/export tool's *selection* half.
//!
//! Two pure functions the reference itself already isolated and documented as
//! headless-testable:
//!
//! - `normRegion` (reference line 11569, its own comment: *"two drag corners
//!   (any order, any overshoot) → a clamped integer grid rect with a minimum
//!   size. Pure → headless-tested."*) — the whole drag-rectangle interaction's
//!   engine half. The interaction itself (`regionDrag`/`regionSel`, reference
//!   9583) is pointer routing and belongs to the shell.
//! - `tileDims` (reference line 11536) — aspect-preserving per-tile pixel dims
//!   for a tiled export, so a non-square selection never comes back squished.
//!
//! They live here rather than in an export crate because a clamped integer
//! rectangle over a grid is exactly the generic spatial machinery this crate
//! exists for: neither function knows what a heightmap is. The *export* built
//! on top of them (`cartalith_terrain::amplify`, `cartalith_io::tiles`,
//! `cartalith_engine::region_export`) is split out per milestone A's placement
//! rule — generic machinery here, subsystem math in the owning crate,
//! composition in the orchestrator.

use crate::Region;
use serde::{Deserialize, Serialize};

/// The reference's `regionSel` in continuous coordinates.
///
/// `refineTile` splits a [`Region`] into `cols`×`rows` sub-bounds by dividing
/// its width by the column count, which is **not** generally an integer — the
/// sub-bounds are fractional coarse-cell coordinates by construction, and
/// rounding them would break the exact seam agreement between adjacent tiles
/// that the whole tiling model rests on. So the amplification path takes this
/// type, not [`Region`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloatRegion {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Region {
    /// Widen to continuous coordinates.
    pub fn to_float(self) -> FloatRegion {
        FloatRegion { x: self.x as f64, y: self.y as f64, w: self.w as f64, h: self.h as f64 }
    }
}

/// `Math.round` — round half **up** (toward `+inf`), not Rust's
/// round-half-away-from-zero. The two disagree at exactly `-0.5`-style inputs,
/// which [`crate::region`]'s own callers cannot reach but the icon brush's
/// `Math.round(cx + cos(ang)*rad)` very much can.
///
/// Re-exported rather than defined: this crate's copy was one of the six
/// `(x + 0.5).floor()` forms `JS_SEMANTICS_AUDIT.md` §3.1 measured against V8,
/// and the single implementation in `cartalith-jsmath` is the fractional-part
/// form that also gets `0.49999999999999994` right.
pub use cartalith_jsmath::js_round;

/// `normRegion(x0,y0,x1,y1,W,H,minW,minH)` (reference line 11569).
///
/// Corners may arrive in any order and may overshoot the grid in either
/// direction. `min_w`/`min_h` default to 8; the reference spells that
/// `minW = minW || 8`, so an explicit **zero** also becomes 8 (`0` is falsy in
/// JS) — reproduced here rather than tidied, since a caller passing 0 today
/// gets 8 and would silently start getting a zero-width region if this were
/// "fixed".
///
/// The clamp order is load-bearing and is not the obvious one: the minimum
/// size is applied **before** the far-edge clamp, so a selection that would be
/// pushed past the edge is *slid back* rather than shrunk — and only if it
/// still does not fit is the width finally reduced. A port that clamped first
/// would return a rectangle smaller than the requested minimum.
/// The reference's own eight-argument signature, kept argument for argument.
#[allow(clippy::too_many_arguments)]
pub fn norm_region(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    grid_w: usize,
    grid_h: usize,
    min_w: Option<usize>,
    min_h: Option<usize>,
) -> Region {
    let min_w = match min_w {
        Some(v) if v != 0 => v as i64,
        _ => 8,
    };
    let min_h = match min_h {
        Some(v) if v != 0 => v as i64,
        _ => 8,
    };
    let (gw, gh) = (grid_w as i64, grid_h as i64);

    let mut x = f64::min(x0, x1).floor() as i64;
    let mut y = f64::min(y0, y1).floor() as i64;
    let mut w = (x1 - x0).abs().ceil() as i64;
    let mut h = (y1 - y0).abs().ceil() as i64;
    if x < 0 {
        x = 0;
    }
    if y < 0 {
        y = 0;
    }
    if w < min_w {
        w = min_w;
    }
    if h < min_h {
        h = min_h;
    }
    if x + w > gw {
        x = i64::max(0, gw - w);
        w = i64::min(w, gw - x);
    }
    if y + h > gh {
        y = i64::max(0, gh - h);
        h = i64::min(h, gh - y);
    }
    Region {
        x: x.max(0) as usize,
        y: y.max(0) as usize,
        w: w.max(0) as usize,
        h: h.max(0) as usize,
    }
}

/// Per-tile pixel dimensions from [`tile_dims`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileDims {
    pub w: usize,
    pub h: usize,
}

/// `tileDims(sel, cols, rows, ts)` (reference line 11536).
///
/// The reference's own comment: *"a tile spanning stepX×stepY coarse cells
/// gets its LONGER coarse edge = ts px, the shorter scaled to match — so the
/// assembled cols·tileW × rows·tileH image always keeps the selection's true
/// shape regardless of how many tiles you choose (no squish on non-square
/// selections). All tiles in a uniform region share the same dims."*
///
/// The `max(2, …)` floor on the short edge is why no shipped caller ever
/// reaches [`crate::region`]'s companion division-by-zero in
/// `amplifyRegion` — see that function's own note on the `outW == 1` case.
pub fn tile_dims(sel: &Region, cols: usize, rows: usize, ts: usize) -> TileDims {
    let aspect = (sel.w as f64 / cols as f64) / (sel.h as f64 / rows as f64);
    if aspect >= 1.0 {
        TileDims { w: ts, h: f64::max(2.0, js_round(ts as f64 / aspect)) as usize }
    } else {
        TileDims { w: f64::max(2.0, js_round(ts as f64 * aspect)) as usize, h: ts }
    }
}

/// Tests for the two region-selection geometry functions the reference
/// itself already isolated as headless-testable (see the module doc
/// comment above).
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: every rule of `norm_region()`, one named row each, on a 64 x 48 grid. The rows give the whole rectangle, worked
    /// out by hand from the rule. The clamp order is the row to watch: the minimum size comes before the far-edge clamp, so a
    /// drag at the edge slides back and keeps its size. `Some(0)` means 8, as `minW || 8` does in the reference.
    #[test]
    fn a_drag_becomes_a_rectangle_inside_the_grid() {
        let cases = [
            // (rule, x0, y0, x1, y1, minimum, x, y, w, h)
            ("ordered corners pass through", 3.0, 4.0, 20.0, 18.0, None, 3, 4, 17, 14),
            ("the corner order does not matter", 20.0, 18.0, 3.0, 4.0, None, 3, 4, 17, 14),
            ("a negative overshoot clamps to the origin", -9.0, -4.0, 12.0, 9.0, None, 0, 0, 21, 13),
            ("a tap still yields the minimum size", 5.0, 5.0, 5.0, 5.0, None, 5, 5, 8, 8),
            ("an explicit zero minimum means eight", 5.0, 5.0, 5.0, 5.0, Some(0), 5, 5, 8, 8),
            ("a selection wider than the grid is clipped", 0.0, 0.0, 200.0, 200.0, None, 0, 0, 64, 48),
            ("the minimum slides the rectangle back", 63.0, 47.0, 64.0, 48.0, Some(16), 48, 32, 16, 16),
            // ceil(9.4 - 1.7) = 8; ceil(8.9 - 2.2) = 7, raised to the minimum of 8.
            ("fractions floor the origin and ceil the extent", 1.7, 2.2, 9.4, 8.9, None, 1, 2, 8, 8),
        ];
        for (rule, x0, y0, x1, y1, min, x, y, w, h) in cases {
            assert_eq!(norm_region(x0, y0, x1, y1, 64, 48, min, min), Region { x, y, w, h }, "{rule}");
        }
    }

    /// Protects: `tile_dims()` puts the tile size on the longer coarse edge, whichever axis that is, scales the other to match,
    /// and never lets that one fall under 2 pixels (the amplify pass divides by it). A square takes the `aspect >= 1.0` branch.
    #[test]
    fn a_tile_keeps_the_shape_of_its_part_of_the_selection() {
        let cases = [
            // (rule, selection w, h, columns, rows, tile size, tile w, h); short edge = size x (short / long), rounded
            ("wide: 50 x 20 cells a tile", 100, 20, 2, 1, 1024, 1024, 410),
            ("tall: 20 x 50 cells a tile", 20, 100, 1, 2, 1024, 410, 1024),
            ("a very wide one keeps two pixels", 1000, 3, 1, 1, 8, 8, 2),
            ("a very tall one keeps two pixels", 3, 1000, 1, 1, 8, 2, 8),
            ("a square stays square", 33, 33, 3, 3, 256, 256, 256),
        ];
        for (rule, sw, sh, cols, rows, size, w, h) in cases {
            assert_eq!(tile_dims(&Region { x: 0, y: 0, w: sw, h: sh }, cols, rows, size), TileDims { w, h }, "{rule}");
        }
    }

    /// Protects: Region::to_float() widening each field to f64 without
    /// changing any value.
    #[test]
    fn to_float_widens_without_moving_the_rect() {
        let r = Region { x: 4, y: 6, w: 20, h: 14 };
        let f = r.to_float();
        assert_eq!((f.x, f.y, f.w, f.h), (4.0, 6.0, 20.0, 14.0));
    }
}
