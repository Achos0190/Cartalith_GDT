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
    /// Extent along the long axis, in km: this piece's, or, for the one piece of a range that is large enough only
    /// as a whole over the date line, the whole's.
    pub length_km: f64,
    /// On a wrapping world, a range over the date line with a piece on each side that is a range by itself: the index, in
    /// the returned list, of the piece that names them all (that piece holds its own index). `None` otherwise.
    pub joined: Option<usize>,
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
///
/// The high ground is filled without going over the east-west edges, so each piece keeps its own cells and line. `wrap`
/// (a wrapping world's) then treats the pieces that meet over the date line as one range, as the lakes are (OG-11d): the
/// pieces that are ranges by themselves stay as they are and are marked to share one name ([`RangeFeature::joined`]); if
/// none is, but the whole is, its largest piece stands for it, appended after all the others so that their order (which
/// their names' uniqueness follows) does not change. Without `wrap` each piece is judged alone. Pure and deterministic.
pub fn range_features(field: &[f32], gw: usize, gh: usize, sea: f64, peak_m: f64, map_width_km: f64, wrap: bool) -> Vec<RangeFeature> {
    let n = gw * gh;
    if n == 0 || field.len() < n || !(peak_m > 0.0) || !peak_m.is_finite() || !(map_width_km > 0.0) || !map_width_km.is_finite() {
        return Vec::new();
    }
    // `metersPerUnit()`'s anchoring (`sample_bridge::FieldRefs::elevation_m`): `1 - sea` maps to `peak_m`.
    let cut = sea + RANGE_MIN_M / peak_m * (1.0 - sea);
    let high = |i: usize| field[i] as f64 >= cut && field[i] as f64 > sea;
    let cell_km = map_width_km / gw as f64;
    let min_len = range_min_len_km(map_width_km);
    // The pieces: 8-connected, not over the edges. `of[i]` is the piece cell `i` is part of.
    let mut of = vec![usize::MAX; n];
    let mut pieces: Vec<Vec<usize>> = Vec::new();
    for start in 0..n {
        if of[start] != usize::MAX || !high(start) {
            continue;
        }
        let id = pieces.len();
        of[start] = id;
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
                    if of[j] == usize::MAX && high(j) {
                        of[j] = id;
                        cells.push(j);
                        stack.push(j);
                    }
                }
            }
        }
        cells.sort_unstable();
        pieces.push(cells);
    }
    // The length of a body of cells, when it is long and narrow enough to be a range.
    let measure = |cells: &[usize]| -> Option<f64> {
        let (mx, my, l1, l2, theta) = principal_axis(cells, gw)?;
        if l2 > 0.0 && (l1 / l2).sqrt() < RANGE_MIN_ELONGATION {
            return None;
        }
        let (ux, uy) = (js_cos(theta), js_sin(theta));
        let (mut smin, mut smax) = (f64::INFINITY, f64::NEG_INFINITY);
        for &i in cells {
            let s = ((i % gw) as f64 - mx) * ux + ((i / gw) as f64 - my) * uy;
            smin = smin.min(s);
            smax = smax.max(s);
        }
        let length_km = (smax - smin + 1.0) * cell_km;
        (length_km >= min_len).then_some(length_km)
    };
    // The spine: offsets weighted by height above the floor, plus one metre (in model units) so a cell standing exactly
    // on the floor still counts and no slice's weights sum to zero. `axis_line` falls back to the horizontal below the
    // lakes' elongation floor; every range that is one by itself is above it.
    let one_m = (1.0 - sea) / peak_m;
    let range = |piece: usize, length_km: f64| -> Option<(usize, RangeFeature)> {
        let cells = pieces[piece].clone();
        let line = axis_line(&cells, gw, &|i| (field[i] as f64 - cut).max(0.0) + one_m)?;
        Some((piece, RangeFeature { cells, line, length_km, joined: None }))
    };
    let mut found: Vec<(usize, RangeFeature)> = (0..pieces.len()).filter_map(|p| range(p, measure(&pieces[p])?)).collect();
    if wrap {
        // `whole[p]`: the lowest piece of the range piece `p` is part of over the date line.
        let mut whole: Vec<usize> = (0..pieces.len()).collect();
        for y in 0..gh {
            for ny in y.saturating_sub(1)..=(y + 1).min(gh - 1) {
                let (w, e) = (of[y * gw], of[ny * gw + gw - 1]);
                if w == usize::MAX || e == usize::MAX {
                    continue;
                }
                let (a, b) = (whole[w].min(whole[e]), whole[w].max(whole[e]));
                if a != b {
                    whole.iter_mut().filter(|l| **l == b).for_each(|l| *l = a);
                }
            }
        }
        let mut groups: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        whole.iter().enumerate().for_each(|(p, &w)| groups.entry(w).or_default().push(p));
        for (first, group) in groups.into_iter().filter(|g| g.1.len() > 1) {
            // Ties go to the earlier piece: `max_by_key` takes the last of equals, so the keys count down.
            let size = |p: usize| (pieces[p].len(), std::cmp::Reverse(p));
            let labelled: Vec<usize> = (0..found.len()).filter(|&f| whole[found[f].0] == first).collect();
            if labelled.len() >= 2 {
                if let Some(&name) = labelled.iter().max_by_key(|&&f| size(found[f].0)) {
                    labelled.iter().for_each(|&f| found[f].1.joined = Some(name));
                }
            } else if labelled.is_empty() {
                let cells: Vec<usize> = group.iter().flat_map(|&p| pieces[p].iter().copied()).collect();
                let shift = super::seam_shift(&cells, gw);
                let turned: Vec<usize> = cells.iter().map(|&i| i - i % gw + (i % gw + shift) % gw).collect();
                if let Some(extra) = measure(&turned).and_then(|km| range(group.iter().copied().max_by_key(|&p| size(p))?, km)) {
                    found.push(extra);
                }
            }
        }
    }
    found.into_iter().map(|(_, r)| r).collect()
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
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false);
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
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false);
        assert_eq!(r.len(), 1);
        let mean_y = r[0].line.points.iter().map(|p| p.1).sum::<f64>() / r[0].line.points.len() as f64;
        assert!(mean_y < 20.5, "line at y {mean_y}, crest at 18.5, middle at 22.5");
    }

    /// Protects: [`RANGE_MIN_M`]: ground just under 1 500 m is not a range, ground just over is. Peak 4 000 m, sea 0.0:
    /// 1 500 m is 0.375. MUTATION: `RANGE_MIN_M` 1500 -> 1000 names the lower chain.
    #[test]
    fn a_chain_under_the_height_floor_is_hill_country() {
        let low = field_with(100, 40, &bar(30, 18, 40, 4), 0.37);
        assert!(range_features(&low, 100, 40, 0.0, 4000.0, 1000.0, false).is_empty(), "1 480 m is not a range");
        let high = field_with(100, 40, &bar(30, 18, 40, 4), 0.38);
        assert_eq!(range_features(&high, 100, 40, 0.0, 4000.0, 1000.0, false).len(), 1, "1 520 m is");
    }

    /// Protects: [`RANGE_MIN_LEN_KM`]: a 14-cell chain at 10 km a cell (140 km) is not major, a 16-cell one (160 km) is.
    /// MUTATION: `RANGE_MIN_LEN_KM` 150 -> 100 names the shorter one.
    #[test]
    fn a_short_chain_is_not_a_major_range() {
        let short = field_with(100, 40, &bar(30, 18, 14, 2), 0.75);
        assert!(range_features(&short, 100, 40, 0.0, 4000.0, 1000.0, false).is_empty());
        let long = field_with(100, 40, &bar(30, 18, 16, 2), 0.75);
        assert_eq!(range_features(&long, 100, 40, 0.0, 4000.0, 1000.0, false).len(), 1);
    }

    /// Protects: [`RANGE_MIN_LEN_MAP_FRAC`]: on a 400 km map (4 km a cell) the floor is 60 km, so a 16-cell chain
    /// (64 km) is a range there and a 14-cell one (56 km) is not; a world map keeps the 150 km floor.
    /// MUTATION: `RANGE_MIN_LEN_MAP_FRAC` 0.15 -> 0.5 names nothing on the small map.
    #[test]
    fn on_a_regional_map_the_floor_is_a_share_of_its_width() {
        assert_eq!(range_min_len_km(40_075.0), 150.0);
        assert!((range_min_len_km(400.0) - 60.0).abs() < 1e-9);
        let f = field_with(100, 40, &bar(30, 18, 16, 2), 0.75);
        assert_eq!(range_features(&f, 100, 40, 0.0, 4000.0, 400.0, false).len(), 1, "64 km on a 400 km map");
        let f = field_with(100, 40, &bar(30, 18, 14, 2), 0.75);
        assert!(range_features(&f, 100, 40, 0.0, 4000.0, 400.0, false).is_empty(), "56 km is under 60");
    }

    /// Protects: [`RANGE_MIN_ELONGATION`]: a 20 x 12 block (about 1.7:1) is a massif, a 30 x 6 bar a range.
    /// MUTATION: `RANGE_MIN_ELONGATION` 2.0 -> 1.5 names the block.
    #[test]
    fn a_compact_massif_is_not_a_range() {
        let block = field_with(100, 40, &bar(30, 10, 20, 12), 0.75);
        assert!(range_features(&block, 100, 40, 0.0, 4000.0, 1000.0, false).is_empty());
        let chain = field_with(100, 40, &bar(30, 10, 30, 6), 0.75);
        assert_eq!(range_features(&chain, 100, 40, 0.0, 4000.0, 1000.0, false).len(), 1);
    }

    /// Protects: diagonal neighbours join one range (8-connected): a chain stepping one cell down every four along is one
    /// range, not five short ones under the length floor. MUTATION: 4-connected flood finds none.
    #[test]
    fn a_staircase_chain_is_one_range() {
        let raised: Vec<(usize, usize)> = (0..20).flat_map(|k| (0..4).map(move |j| (20 + 4 * k + j, 5 + k))).collect();
        let f = field_with(110, 40, &raised, 0.75);
        let r = range_features(&f, 110, 40, 0.0, 4000.0, 1100.0, false);
        assert_eq!(r.len(), 1, "{}", r.len());
        assert_eq!(r[0].cells.len(), 80);
    }

    /// Protects: a range over a wrapping world's date line is one range with a label on each side: each side keeps the
    /// cells and line it has on a region, and both name the larger side. On a region nothing is shared. MUTATION: dropping
    /// the `wrap` arm leaves `joined` empty; naming the smaller side flips the index.
    #[test]
    fn a_range_over_the_date_line_is_one_with_a_label_on_each_side() {
        let mut raised = bar(0, 18, 20, 3);
        raised.extend(bar(70, 18, 30, 3));
        let f = field_with(100, 40, &raised, 0.75);
        let region = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false);
        let planet = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true);
        assert_eq!(region.iter().map(|r| r.joined).collect::<Vec<_>>(), [None, None]);
        assert_eq!(planet.iter().map(|r| r.joined).collect::<Vec<_>>(), [Some(1), Some(1)], "30 columns outrank 20");
        for (a, b) in region.iter().zip(&planet) {
            assert_eq!((&a.cells, &a.line, a.length_km), (&b.cells, &b.line, b.length_km));
        }
    }

    /// Protects: of two equal sides the first in cell order names both. MUTATION: `Reverse` dropped from the tie takes the
    /// later.
    #[test]
    fn of_two_equal_sides_the_first_names_both() {
        let mut raised = bar(0, 18, 20, 3);
        raised.extend(bar(80, 18, 20, 3));
        let f = field_with(100, 40, &raised, 0.75);
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true);
        assert_eq!(r.iter().map(|r| r.joined).collect::<Vec<_>>(), [Some(0), Some(0)]);
    }

    /// Protects: sides that meet only by a diagonal step over the line are one range, as they are on land (8-connected).
    /// MUTATION: joining only cells of one row leaves them apart.
    #[test]
    fn sides_meeting_by_a_diagonal_over_the_line_are_one() {
        let mut raised = bar(0, 18, 20, 2);
        raised.extend(bar(80, 20, 20, 2));
        let f = field_with(100, 40, &raised, 0.75);
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true);
        assert_eq!(r.iter().map(|r| r.joined).collect::<Vec<_>>(), [Some(0), Some(0)]);
        let mut apart = bar(0, 18, 20, 2);
        apart.extend(bar(80, 21, 20, 2));
        let f = field_with(100, 40, &apart, 0.75);
        assert!(range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true).iter().all(|r| r.joined.is_none()));
    }

    /// Protects: sides that are one only through a third are all one: here the eastern piece meets the second western one
    /// first and the first western one rows further down. MUTATION: relabelling only the higher piece's own entry leaves
    /// the second western one apart.
    #[test]
    fn three_sides_joined_in_a_chain_share_one_name() {
        // A: a slant from column 59 at the top down to column 0 at row 31 (found first). B: up the east edge. C: a bar
        // at the west edge, rows 8 and 9.
        let mut raised: Vec<(usize, usize)> = (0..60).flat_map(|x| [(x, 31 - x / 2), (x, 32 - x / 2)]).collect();
        raised.extend(bar(98, 5, 2, 28));
        raised.extend(bar(0, 8, 20, 2));
        let f = field_with(100, 40, &raised, 0.75);
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true);
        assert_eq!(r.len(), 3);
        assert!(r[0].joined.is_some());
        assert_eq!(r.iter().map(|r| r.joined).collect::<Vec<_>>(), [r[0].joined; 3]);
    }

    /// Protects: a range too short on either side of the line but long enough whole is found, on its larger side, after
    /// every range that stood already, so their order (and names) stays. 10 and 9 cells at 10 km are 100 and 90 km, the
    /// whole 190. MUTATION: inserting it in scan order puts it first.
    #[test]
    fn a_range_long_enough_only_as_a_whole_is_found_and_comes_last() {
        let mut raised = bar(0, 5, 9, 2);
        raised.extend(bar(90, 5, 10, 2));
        raised.extend(bar(30, 20, 40, 3));
        let f = field_with(100, 40, &raised, 0.75);
        assert_eq!(range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false).len(), 1);
        let r = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].cells.len(), 120, "the old range keeps its place");
        assert_eq!(r[1].cells.len(), 20, "the larger side stands for the whole");
        assert!((r[1].length_km - 190.0).abs() < 1e-9, "{}", r[1].length_km);
        assert_eq!(r[1].joined, None);
    }

    /// Protects: the whole is measured in one piece: two high blocks at the two edges are one compact massif over the line,
    /// not a chain across the map. MUTATION: measuring the columns unturned names it.
    #[test]
    fn a_compact_massif_over_the_line_is_still_not_a_range() {
        let mut raised = bar(0, 10, 9, 14);
        raised.extend(bar(91, 10, 9, 14));
        let f = field_with(100, 40, &raised, 0.75);
        assert!(range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true).is_empty());
    }

    /// Protects: what does not cross the line is as on a region: a range at one edge with nothing facing it, a range with
    /// a stub facing it (one label, its own name), and a range all round the world (one piece).
    #[test]
    fn a_range_not_shared_over_the_line_is_as_it_was() {
        let one_side = bar(0, 5, 30, 3);
        let mut stub = bar(0, 5, 30, 3);
        stub.extend(bar(96, 5, 4, 3));
        let round = bar(0, 5, 100, 3);
        for raised in [one_side, stub, round] {
            let f = field_with(100, 40, &raised, 0.75);
            let region = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false);
            assert_eq!(region.len(), 1);
            assert_eq!(range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, true), region);
        }
    }

    /// Protects: determinism and order: the same field gives the same answer twice, two ranges come in the order of their
    /// first cell, and no range is found on a degenerate grid or with no peak.
    #[test]
    fn ranges_are_deterministic_and_ordered() {
        let mut raised = bar(10, 30, 40, 3);
        raised.extend(bar(50, 5, 40, 3));
        let f = field_with(100, 40, &raised, 0.75);
        let a = range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false);
        assert_eq!(a, range_features(&f, 100, 40, 0.0, 4000.0, 1000.0, false));
        assert_eq!(a.len(), 2);
        assert!(a[0].cells[0] < a[1].cells[0]);
        assert_eq!(a[0].cells[0], 5 * 100 + 50, "the northern chain's first cell comes first");
        assert!(range_features(&f, 0, 40, 0.0, 4000.0, 1000.0, false).is_empty());
        assert!(range_features(&f, 100, 40, 0.0, 0.0, 1000.0, false).is_empty());
        assert!(range_features(&f, 100, 40, 0.0, f64::NAN, 1000.0, false).is_empty());
    }
}
