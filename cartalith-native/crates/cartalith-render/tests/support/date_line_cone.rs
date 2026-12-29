//! A test volcano that stands over a planet's date line. Compiled into the unit tests of `cartalith-render` and of
//! `cartalith-godot`, whose tests read one and the same cone. Test code only.

/// A cone of radius 9 at column 2 of a planet `gw` by `gh` cells, as its table's row, and its marks: on both sides of the date line, or `cut` off at the edge.
pub(crate) fn cone_over_the_line(gw: usize, gh: usize, cut: bool) -> (cartalith_terrain::PlacedEdifice, Vec<f32>) {
    let e = cartalith_terrain::PlacedEdifice {
        setting: cartalith_terrain::VolcanicSetting::Arc, cx: 2.0, cy: (gh / 2) as f64, r: 9.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Strato), age: 0.0, years: Some(5.0e3), crater: Some((0.05, 0.1)), rift_bearing: None,
    };
    let mark = |i: usize| {
        let x = (i % gw) as f64;
        let x = if x > gw as f64 / 2.0 && !cut { x - gw as f64 } else { x };
        (1.0 - (x - e.cx).hypot((i / gw) as f64 - e.cy) / e.r).max(0.0) as f32
    };
    (e, (0..gw * gh).map(mark).collect())
}
