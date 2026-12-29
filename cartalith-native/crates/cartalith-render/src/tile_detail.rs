//! How much detail a picture holds per screen pixel: metric 4 of the zoom sweep (`LOD_DETAIL_SCOPE.md`, LOD-D0).
//!
//! In a file of its own since R2 T3-c, because two sides read it: `cartalith-godot`'s `lod_sweep.rs`, which holds the other
//! metrics, the `#[func]` over this one and its tests, and the test of the tiles in `lod_bridge.rs`.
//!
//! Must never: be used to draw. It measures a finished picture.

/// `_hf_energy`'s measurement box, as a fraction of the frame — the central
/// 30 %…70 % on both axes.
pub const DETAIL_BOX_LO: f64 = 0.3;
/// See [`DETAIL_BOX_LO`].
pub const DETAIL_BOX_HI: f64 = 0.7;

/// `_hf_energy`'s row stride.
pub const DETAIL_ROW_STRIDE: usize = 2;

/// `_mapsharp_probe.gd`'s `_lum` — Rec. 709 weights over **non-linear** sRGB in
/// 0…1, which is what `Color.r` hands a GDScript caller. Not a lightness and
/// not linear luminance; it is reproduced rather than improved so metric 4's
/// recorded baseline keeps meaning what it meant.
pub fn mapsharp_lum(r: u8, g: u8, b: u8) -> f64 {
    (0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64) / 255.0
}

/// Metric 4. `_mapsharp_probe.gd::_hf_energy`, statement for statement: mean
/// absolute adjacent-pixel luma step along rows, over the central
/// [`DETAIL_BOX_LO`]…[`DETAIL_BOX_HI`] box, rows strided by
/// [`DETAIL_ROW_STRIDE`] and columns not strided at all.
///
/// The asymmetric stride is not a bug being copied for its own sake: it is what
/// produced the `0.0220` and `0.0017` figures `LOD_DETAIL_SCOPE.md` states as
/// the defect this whole plan exists for, and a "tidier" symmetric version would
/// return a different number for the same picture, quietly orphaning the
/// baseline.
///
/// `None` when the box is degenerate.
pub fn detail_per_pixel(rgba: &[u8], w: usize, h: usize) -> Option<f64> {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return None;
    }
    let x0 = (w as f64 * DETAIL_BOX_LO) as usize;
    let x1 = (w as f64 * DETAIL_BOX_HI) as usize;
    let y0 = (h as f64 * DETAIL_BOX_LO) as usize;
    let y1 = (h as f64 * DETAIL_BOX_HI) as usize;
    if x1 <= x0 + 1 || y1 <= y0 {
        return None;
    }
    let lum_at = |x: usize, y: usize| {
        let o = (y * w + x) * 4;
        mapsharp_lum(rgba[o], rgba[o + 1], rgba[o + 2])
    };
    let mut acc = 0.0;
    let mut n = 0usize;
    let mut y = y0;
    while y < y1 {
        let mut prev = lum_at(x0, y);
        for x in (x0 + 1)..x1 {
            let l = lum_at(x, y);
            acc += (l - prev).abs();
            n += 1;
            prev = l;
        }
        y += DETAIL_ROW_STRIDE;
    }
    if n == 0 {
        return None;
    }
    Some(acc / n as f64)
}
