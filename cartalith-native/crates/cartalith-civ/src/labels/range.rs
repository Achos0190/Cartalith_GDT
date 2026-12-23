//! Ruling JI (owner, 2026-12-07): the world's **major mountain ranges**, found from the height field so each can carry a
//! generated name laid along its spine, as the rivers' names are (Ruling IT item 2).
//!
//! **What a range is here, and why that and not an orogen belt.** A range is one 8-connected component of land at least
//! [`RANGE_MIN_M`] above sea, long enough ([`range_min_len_km`]) and elongated enough ([`RANGE_MIN_ELONGATION`]) to read
//! as a chain rather than a massif. The tectonic belt fields (`boundary_type`, `stress_field`) were the other candidate
//! and were not taken: they mark where uplift was *applied*, before erosion, glaciation and the hypsometry remap moved
//! the relief, so a belt can lie under lowland and a named "range" would sit on ground the map draws flat. The height
//! the map draws is what a reader sees as a range, so the name follows it. A component is a range or not as a whole, so
//! the answer does not depend on scan order, and it is a pure function of the field: deterministic per seed.
//!
//! The name's line is the range's spine: the slice-and-smooth line a lake's name follows ([`super::lake_axis_line`]),
//! over the range's cells along its long axis, with each cell's offset weighted by its height above the range floor, so
//! in each slice the line sits toward the crest rather than at the middle of the high ground (the first build used the
//! plain centre line, and on a New World's broad highland it ran down the middle of the plateau, visibly away from the
//! snowy crest along its edge, in the x4 frame of 2026-12-07). Naming a chain along its length is the cartographic convention (Imhof, recalled and not
//! re-read, as for the lakes).
//!
//! Called only behind `labels_follow_lines` (`cartalith_godot::name_style_bridge`'s `range_names`); nothing here reads
//! a switch. Must never read outside the slices handed in, and never answer a line point off the range's own cells.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_cos, js_sin};
use super::follow::{axis_line, principal_axis, FollowLine};

/// The height a cell must stand above sea to belong to a range, in metres. 1 500 m is the lower bound of the
/// "mountain" classes that need no slope test in Kapos et al. (2000, UNEP-WCMC, *Developing a map of the world's
/// mountain forests*: 1 500 to 2 500 m with slope, 2 500 m and over without) -- recalled and not re-read; the slope
/// condition is dropped here because a range is a whole component and its flanks are steep by being one. Below it a
/// height is hill country, which a map names by region, not by range. A world whose peak is under this has no ranges.
pub const RANGE_MIN_M: f64 = 1500.0;

/// The length a range must reach along its long axis on a world-scale map, in km. Real named chains run from about a
/// hundred kilometres (the Harz, 110 km) to thousands (the Andes); 150 km keeps the "major" ones the ruling asks for
/// and drops a lone massif's spur. A labelled judgement.
pub const RANGE_MIN_LEN_KM: f64 = 150.0;

/// On a map narrower than a world, the length a range must reach as a share of the map's width, when that is shorter
/// than [`RANGE_MIN_LEN_KM`]: on an 800 km regional map a 120 km chain is a major feature of what the map shows. A
/// labelled judgement.
pub const RANGE_MIN_LEN_MAP_FRAC: f64 = 0.15;

/// How elongated a component must be (the square root of its cell cloud's principal variances, long over short) to be
/// a range: a 2:1 shape reads as a chain, a rounder one as a massif or a plateau, which a range name along a line would
/// misdescribe. A labelled judgement (the lakes' 1.5 is the line at which a shape reads as oriented at all).
pub const RANGE_MIN_ELONGATION: f64 = 2.0;

/// [`RANGE_MIN_LEN_KM`], or [`RANGE_MIN_LEN_MAP_FRAC`] of a narrower map's width. Pure.
pub fn range_min_len_km(map_width_km: f64) -> f64 {
    RANGE_MIN_LEN_KM.min(RANGE_MIN_LEN_MAP_FRAC * map_width_km)
}

/// One major range: its cells (ascending indices on the grid) and the line its name follows (grid cells, a cell's centre
/// at `x + 0.5`, as every label anchor).
#[derive(Debug, Clone, PartialEq)]
pub struct RangeFeature {
    pub cells: Vec<usize>,
    pub line: FollowLine,
    /// Extent along the long axis, in km.
    pub length_km: f64,
}

impl RangeFeature {
    /// Where the range's label is anchored: the middle point of its line (on the range, since every line point is).
    pub fn anchor(&self) -> (f64, f64) {
        self.line.points[self.line.points.len() / 2]
    }

    /// Whether cell `i` is part of this range (`cells` is ascending).
    pub fn holds(&self, i: usize) -> bool {
        self.cells.binary_search(&i).is_ok()
    }
}

/// Every major range of a `gw` x `gh` height field (`field` in model units, `sea` the sea level, `peak_m` the metres
/// `1.0` stands for above sea, `map_width_km` the map's width), in the order of each range's first cell. Empty for a
/// degenerate grid, a non-positive or non-finite `peak_m` or width, or a world with no ground [`RANGE_MIN_M`] high.
/// No wrap at the east-west seam (as the crests; a lake is joined since OG-11d): a range crossing it is two components, and each is judged
/// on its own length. Pure and deterministic.
pub fn range_features(field: &[f32], gw: usize, gh: usize, sea: f64, peak_m: f64, map_width_km: f64) -> Vec<RangeFeature> {
    let n = gw * gh;
    if n == 0 || field.len() < n || !(peak_m > 0.0) || !peak_m.is_finite() || !(map_width_km > 0.0) || !map_width_km.is_finite() {
        return Vec::new();
    }
    // `metersPerUnit()`'s anchoring (`sample_bridge::FieldRefs::elevation_m`): `1 - sea` maps to `peak_m`.
    let cut = sea + RANGE_MIN_M / peak_m * (1.0 - sea);
    let high = |i: usize| field[i] as f64 >= cut && field[i] as f64 > sea;
    let cell_km = map_width_km / gw as f64;
    let min_len = range_min_len_km(map_width_km);
    let mut seen = vec![false; n];
    let mut out = Vec::new();
    for start in 0..n {
        if seen[start] || !high(start) {
            continue;
        }
        seen[start] = true;
        let mut cells = vec![start];
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            let (x, y) = ((i % gw) as i64, (i / gw) as i64);
            for dy in -1..=1i64 {
                for dx in -1..=1i64 {
                    let (nx, ny) = (x + dx, y + dy);
                    if (dx, dy) == (0, 0) || nx < 0 || ny < 0 || nx >= gw as i64 || ny >= gh as i64 {
                        continue;
                    }
                    let j = ny as usize * gw + nx as usize;
                    if !seen[j] && high(j) {
                        seen[j] = true;
                        cells.push(j);
                        stack.push(j);
                    }
                }
            }
        }
        cells.sort_unstable();
        let Some((mx, my, l1, l2, theta)) = principal_axis(&cells, gw) else { continue };
        if l2 > 0.0 && (l1 / l2).sqrt() < RANGE_MIN_ELONGATION {
            continue;
        }
        let (ux, uy) = (js_cos(theta), js_sin(theta));
        let (mut smin, mut smax) = (f64::INFINITY, f64::NEG_INFINITY);
        for &i in &cells {
            let s = ((i % gw) as f64 - mx) * ux + ((i / gw) as f64 - my) * uy;
            smin = smin.min(s);
            smax = smax.max(s);
        }
        let length_km = (smax - smin + 1.0) * cell_km;
        if length_km < min_len {
            continue;
        }
        // The spine: offsets weighted by height above the floor, plus one metre (in model units) so a cell standing exactly
        // on the floor still counts and no slice's weights sum to zero. `axis_line` falls back to the horizontal below the
        // lakes' elongation floor; every range is above it.
        let one_m = (1.0 - sea) / peak_m;
        let Some(line) = axis_line(&cells, gw, &|i| (field[i] as f64 - cut).max(0.0) + one_m) else { continue };
        out.push(RangeFeature { cells, line, length_km });
    }
    out
}

/// Tests of the range finder on small hand-built height fields: bars of raised cells on lowland.
#[cfg(test)]
mod tests {
    use super::*;

    /// A `gw` x `gh` field at sea level 0.0 (all land at 0.05) with the given cells raised to `h`.
    fn field_with(gw: usize, gh: usize, raised: &[(usize, usize)], h: f32) -> Vec<f32> {
        let mut f = vec![0.05f32; gw * gh];
        for &(x, y) in raised {
            f[y * gw + x] = h;
        }
        f
    }

    /// Cells of a `len` x `wid` bar starting at `(x0, y0)`, horizontal.
    fn bar(x0: usize, y0: usize, len: usize, wid: usize) -> Vec<(usize, usize)> {
        (x0..x0 + len).flat_map(|x| (y0..y0 + wid).map(move |y| (x, y))).collect()
    }

    /// Protects: a long, narrow chain of high ground is one range, its line runs along it on its own cells, and its
    /// length is measured in km from the map's width. 100 x 40 cells on a 1 000 km map (10 km a cell); a 40 x 4 bar at
    /// 3 000 m (peak 4 000 m) is 400 km long.
    #[test]
    fn a_long_high_chain_is_one_range_named_along_its_length() {
        let f = field_with(100, 40, &bar(30, 18, 40, 4), 0.75);
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].cells.len(), 160);
        assert!((r[0].length_km - 400.0).abs() < 1e-9, "{}", r[0].length_km);
        let (a, b) = (r[0].line.points[0], *r[0].line.points.last().unwrap());
        assert!((b.1 - a.1).abs() < 0.5 && (b.0 - a.0).abs() > 30.0, "line {a:?} -> {b:?} runs along the bar");
        for &(x, y) in &r[0].line.points {
            assert!(r[0].holds((y - 0.5).round() as usize * 100 + (x - 0.5).round() as usize), "({x}, {y}) off the range");
        }
        let (ax, ay) = r[0].anchor();
        assert!(r[0].holds((ay - 0.5).round() as usize * 100 + (ax - 0.5).round() as usize));
    }

    /// Protects: the spine keeps to the crest: a 40 x 9 highland whose top row (y 18) stands 2 000 m above the rest gets a
    /// line along that row, not along the highland's middle (y 22). MUTATION: weighting every cell 1 (the lakes' centre
    /// line) puts the line at y 22.5.
    #[test]
    fn the_spine_follows_the_crest_not_the_middle_of_the_high_ground() {
        let mut f = field_with(100, 40, &bar(30, 18, 40, 9), 0.40);
        for x in 30..70 {
            f[18 * 100 + x] = 0.90;
        }
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0);
        assert_eq!(r.len(), 1);
        let mean_y = r[0].line.points.iter().map(|p| p.1).sum::<f64>() / r[0].line.points.len() as f64;
        assert!(mean_y < 20.5, "line at y {mean_y}, crest at 18.5, middle at 22.5");
    }

    /// Protects: [`RANGE_MIN_M`]: ground just under 1 500 m is not a range, ground just over is. Peak 4 000 m, sea 0.0:
    /// 1 500 m is 0.375. MUTATION: `RANGE_MIN_M` 1500 -> 1000 names the lower chain.
    #[test]
    fn a_chain_under_the_height_floor_is_hill_country() {
        let low = field_with(100, 40, &bar(30, 18, 40, 4), 0.37);
        assert!(range_features(&low, 100, 40, 0.0, 4000.0, 1000.0).is_empty(), "1 480 m is not a range");
        let high = field_with(100, 40, &bar(30, 18, 40, 4), 0.38);
        assert_eq!(range_features(&high, 100, 40, 0.0, 4000.0, 1000.0).len(), 1, "1 520 m is");
    }

    /// Protects: [`RANGE_MIN_LEN_KM`]: a 14-cell chain at 10 km a cell (140 km) is not major, a 16-cell one (160 km) is.
    /// MUTATION: `RANGE_MIN_LEN_KM` 150 -> 100 names the shorter one.
    #[test]
    fn a_short_chain_is_not_a_major_range() {
        let short = field_with(100, 40, &bar(30, 18, 14, 2), 0.75);
        assert!(range_features(&short, 100, 40, 0.0, 4000.0, 1000.0).is_empty());
        let long = field_with(100, 40, &bar(30, 18, 16, 2), 0.75);
        assert_eq!(range_features(&long, 100, 40, 0.0, 4000.0, 1000.0).len(), 1);
    }

    /// Protects: [`RANGE_MIN_LEN_MAP_FRAC`]: on a 400 km map (4 km a cell) the floor is 60 km, so a 16-cell chain
    /// (64 km) is a range there and a 14-cell one (56 km) is not; a world map keeps the 150 km floor.
    /// MUTATION: `RANGE_MIN_LEN_MAP_FRAC` 0.15 -> 0.5 names nothing on the small map.
    #[test]
    fn on_a_regional_map_the_floor_is_a_share_of_its_width() {
        assert_eq!(range_min_len_km(40_075.0), 150.0);
        assert!((range_min_len_km(400.0) - 60.0).abs() < 1e-9);
        let f = field_with(100, 40, &bar(30, 18, 16, 2), 0.75);
        assert_eq!(range_features(&f, 100, 40, 0.0, 4000.0, 400.0).len(), 1, "64 km on a 400 km map");
        let f = field_with(100, 40, &bar(30, 18, 14, 2), 0.75);
        assert!(range_features(&f, 100, 40, 0.0, 4000.0, 400.0).is_empty(), "56 km is under 60");
    }

    /// Protects: [`RANGE_MIN_ELONGATION`]: a 20 x 12 block (about 1.7:1) is a massif, a 30 x 6 bar a range.
    /// MUTATION: `RANGE_MIN_ELONGATION` 2.0 -> 1.5 names the block.
    #[test]
    fn a_compact_massif_is_not_a_range() {
        let block = field_with(100, 40, &bar(30, 10, 20, 12), 0.75);
        assert!(range_features(&block, 100, 40, 0.0, 4000.0, 1000.0).is_empty());
        let chain = field_with(100, 40, &bar(30, 10, 30, 6), 0.75);
        assert_eq!(range_features(&chain, 100, 40, 0.0, 4000.0, 1000.0).len(), 1);
    }

    /// Protects: diagonal neighbours join one range (8-connected): a chain stepping one cell down every four along is one
    /// range, not five short ones under the length floor. MUTATION: 4-connected flood finds none.
    #[test]
    fn a_staircase_chain_is_one_range() {
        let raised: Vec<(usize, usize)> = (0..20).flat_map(|k| (0..4).map(move |j| (20 + 4 * k + j, 5 + k))).collect();
        let f = field_with(110, 40, &raised, 0.75);
        let r = range_features(&f, 110, 40, 0.0, 4000.0, 1100.0);
        assert_eq!(r.len(), 1, "{}", r.len());
        assert_eq!(r[0].cells.len(), 80);
    }

    /// Protects: determinism and order: the same field gives the same answer twice, two ranges come in the order of their
    /// first cell, and no range is found on a degenerate grid or with no peak.
    #[test]
    fn ranges_are_deterministic_and_ordered() {
        let mut raised = bar(10, 30, 40, 3);
        raised.extend(bar(50, 5, 40, 3));
        let f = field_with(100, 40, &raised, 0.75);
        let a = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0);
        assert_eq!(a, range_features(&f, 100, 40, 0.0, 4000.0, 1000.0));
        assert_eq!(a.len(), 2);
        assert!(a[0].cells[0] < a[1].cells[0]);
        assert_eq!(a[0].cells[0], 5 * 100 + 50, "the northern chain's first cell comes first");
        assert!(range_features(&f, 0, 40, 0.0, 4000.0, 1000.0).is_empty());
        assert!(range_features(&f, 100, 40, 0.0, 0.0, 1000.0).is_empty());
        assert!(range_features(&f, 100, 40, 0.0, f64::NAN, 1000.0).is_empty());
    }
}
