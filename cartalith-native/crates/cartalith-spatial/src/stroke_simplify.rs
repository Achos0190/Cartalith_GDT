//! Polyline simplification for a painted stroke, by index: the **candidate** `REFACTOR_PLAN.md` step T6 switches the
//! colour-paint tool to. Measured against the shell's `colour_paint_tool.gd::_simplify_keep` by FX-15d
//! (`cartalith-native/docs/evidence/refactor-r1.5-fx15-2026-12-21/`).
//!
//! **No production caller yet.** The kept points are what a project stores for a mark, so any difference from the
//! GDScript would change what a stroke saves (owner gate OG-9).
//!
//! **Precision is part of the contract.** GDScript numbers are 64-bit, but the points are `Vector2`s, which hold
//! 32-bit components, and `Geometry2D.get_closest_point_to_segment` and `Vector2.distance_to` compute in 32 bits.
//! So the geometry here is `f32` and only the comparisons with the tolerance are `f64`. Widening it would be more
//! accurate and would keep different points.

/// The indices, ascending, that Ramer-Douglas-Peucker keeps of `pts` (map kilometres) at tolerance `tol`.
///
/// The first and last point always stay; between two kept points the farthest one (the first of equals) is kept when
/// it is **more** than `tol` from the segment, and both halves are searched again. Fewer than three points are all
/// kept. Returns indices, not points, so a caller can carry per-point data (pen pressure) along. Never reorders or
/// drops an end, and a point that is not a number never compares farther, so it is only ever kept as an end.
pub fn simplify_keep(pts: &[[f32; 2]], tol: f64) -> Vec<usize> {
    let n = pts.len();
    if n < 3 {
        return (0..n).collect();
    }
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut stack = vec![(0, n - 1)];
    while let Some((a, b)) = stack.pop() {
        // -1 is below every distance, so the first point between the ends is always a candidate (the GDScript's own
        // sentinel); it is never returned.
        let (mut best, mut at) = (-1.0f64, None);
        for (i, &p) in pts.iter().enumerate().take(b).skip(a + 1) {
            let d = f64::from(segment_distance(p, pts[a], pts[b]));
            if d > best {
                best = d;
                at = Some(i);
            }
        }
        if let Some(i) = at.filter(|_| best > tol) {
            keep[i] = true;
            stack.push((a, i));
            stack.push((i, b));
        }
    }
    (0..n).filter(|&i| keep[i]).collect()
}

/// The distance from `p` to the segment `a`-`b`, in 32-bit arithmetic in Godot's own order: the closest point as
/// `Geometry2D::get_closest_point_to_segment` finds it, then `Vector2::distance_to`. The operation order is the
/// contract (see the module doc), so it must not be rearranged or fused.
fn segment_distance(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (px, py) = (p[0] - a[0], p[1] - a[1]);
    let (nx, ny) = (b[0] - a[0], b[1] - a[1]);
    let l2 = nx * nx + ny * ny;
    // 1e-20: Godot's own "both ends are the same point" bound (`core/math/geometry_2d.h`).
    let c = if l2 < 1e-20 {
        a
    } else {
        let d = (nx * px + ny * py) / l2;
        if d <= 0.0 {
            a
        } else if d >= 1.0 {
            b
        } else {
            [a[0] + nx * d, a[1] + ny * d]
        }
    };
    let (dx, dy) = (c[0] - p[0], c[1] - p[1]);
    (dx * dx + dy * dy).sqrt()
}

/// Holds the Rust simplifier to the real GDScript's recorded output.
#[cfg(test)]
mod tests {
    use super::*;

    /// Strokes and kept indices written by `godot-project/_fx15_probe.gd` leg D, one per line:
    /// `kind TAB tolerance (f64 bits, hex) TAB x,y pairs (f32 bits, hex, space separated) TAB kept indices`.
    /// Bits, not decimals, so nothing is rounded on the way.
    const GDSCRIPT_STROKES: &str = include_str!("../tests/fixtures/simplify_keep_gdscript.tsv");
    /// Points, segment ends and distances of the real `Geometry2D`/`Vector2` calls, seven f32 bit patterns a line.
    const GDSCRIPT_DISTANCES: &str = include_str!("../tests/fixtures/segment_distance_gdscript.tsv");

    /// An `f32` from its bits in hex, as the probe writes it.
    fn bits32(s: &str) -> f32 {
        f32::from_bits(u32::from_str_radix(s, 16).expect("f32 bits in hex"))
    }

    /// The recorded text to check: the committed fixture, or the larger file named by `var` (the probe's full run).
    fn recorded(var: &str, fixture: &str) -> String {
        std::env::var(var).map_or_else(|_| fixture.to_owned(), |p| std::fs::read_to_string(p).expect("the file named by the variable"))
    }

    /// Protects saved paint marks (OG-9): the Rust simplifier keeps exactly the indices the GDScript kept, on strokes
    /// taken through the tool's own capture and on generated edge cases. Set `FX15_STROKES` to check a larger dump.
    #[test]
    fn keeps_the_same_indices_as_the_gdscript() {
        let text = recorded("FX15_STROKES", GDSCRIPT_STROKES);
        let mut seen = std::collections::BTreeMap::<String, (usize, usize, usize)>::new();
        let mut differing = Vec::new();
        for (row, line) in text.lines().filter(|l| !l.starts_with('#')).enumerate() {
            let f: Vec<&str> = line.split('\t').collect();
            let [kind, tol, pts, kept] = f[..] else { panic!("row {row}: four fields") };
            let tol = f64::from_bits(u64::from_str_radix(tol, 16).expect("f64 bits in hex"));
            let v: Vec<f32> = pts.split_whitespace().map(bits32).collect();
            let (pts, []) = v.as_chunks::<2>() else { panic!("row {row}: points are pairs") };
            let kept: Vec<usize> = kept.split_whitespace().map(|s| s.parse().expect("an index")).collect();
            let e = seen.entry(kind.to_owned()).or_default();
            e.0 += 1;
            e.1 += pts.len();
            e.2 += kept.len();
            if simplify_keep(pts, tol) != kept {
                differing.push((row, kind.to_owned()));
            }
        }
        println!("strokes, points, kept by kind: {seen:?}");
        assert!(seen.len() >= 10, "every kind of stroke must be present: {seen:?}");
        let (points, kept) = seen.values().fold((0, 0), |a, v| (a.0 + v.1, a.1 + v.2));
        assert!(kept > 0 && kept < points, "the strokes must be ones the simplifier shortens");
        assert!(differing.is_empty(), "{} strokes differ, first {:?}", differing.len(), &differing[..differing.len().min(5)]);
    }

    /// Protects the reason the indices agree: the distance itself is Godot's to the last bit, so agreement does not
    /// rest on the recorded strokes happening to avoid close calls. Set `FX15_DISTANCES` to check a larger dump.
    #[test]
    fn segment_distance_is_godots_to_the_bit() {
        let text = recorded("FX15_DISTANCES", GDSCRIPT_DISTANCES);
        let (mut n, mut bad) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<f32> = line.split_whitespace().map(bits32).collect();
            let [px, py, ax, ay, bx, by, want] = v[..] else { panic!("seven values: {line:?}") };
            let got = segment_distance([px, py], [ax, ay], [bx, by]);
            n += 1;
            bad += usize::from(got.to_bits() != want.to_bits() && !(got.is_nan() && want.is_nan()));
        }
        println!("distances compared: {n}");
        assert!(n >= 1000, "the dump must not be empty: {n}");
        assert_eq!(bad, 0, "of {n} distances");
    }
}
