//! **The sea floor's depth in metres** (R1.5's C-13; the owner, 2026-12-27: "Yes, and fix the sea depth too").
//!
//! **Why it exists.** One unit of height is `peak_m / (1 - sea)` metres on both sides of the coast. An archetype's sea level is solved for its land share, so
//! a world with little land has a high one: at 0.84 a unit is 57 km, and the floor, which spans most of the field, lay 20 to 57 km deep (77 km on the highest sea found, 0.90). The land was put on
//! Earth's heights by [`crate::hypsometry`]; the sea never was.
//!
//! **What it does.** [`settle_sea_floor`] rewrites the cells under the sea, once, before the volcanoes are stamped, so that a volcano stands on the settled floor
//! and its height counts from there. Two steps, each only where Earth's own figure is passed ([`FloorCurve`]): every depth times one factor, so that the
//! sea's mean depth is Earth's; then the part of a depth past 6 000 m bent, so that the deepest cell lies at Earth's deepest. A map inside both, every map at the
//! ordinary sea level among them, keeps every bit.
//!
//! **Why the terrain and not the reading.** Some forty readers turn a height into metres with that one relation (the sea's colours, the profile, the volcanoes, the
//! rock, the harbours). Another relation under the sea would put a break into every slope across the coast, redraw every saved map, and leave the volcanoes
//! standing on the old floor.
//!
//! **What it must never do.** Touch a land cell, or lift a sea cell to the sea level: no coast moves. Change the order of two depths (up to the field's own
//! rounding): the trenches stay the deepest places. Deepen anything. Read the host's `libm`: multiplies and divides only, the same on every platform.

/// Earth's mean sea depth, metres: 3 682 (Charette & Smith 2010, "The Volume of Earth's Ocean", Oceanography 23(2), 112-114, from satellite altimetry).
pub const EARTH_MEAN_DEPTH_M: f64 = 3682.0;

/// Where the trenches begin, metres: the usual upper bound of the hadal zone, under which almost only trenches lie. No step stands there: the bend leaves it with slope 1.
pub const TRENCH_M: f64 = 6000.0;

/// Earth's deepest place, metres: the Challenger Deep, 10 935 m, 6 m either way (Greenaway et al. 2021, Deep-Sea Research Part I, vol. 178).
pub const EARTH_DEEPEST_M: f64 = 10_935.0;

/// The sea level of an ordinary map, `WorldParams::defaults`' (the reference's `state.seaLevel`): the one the readers below were tuned at, in units of height.
pub const ORDINARY_SEA: f64 = 0.42;

/// What [`settle_sea_floor`] did to a depth: `d` metres become [`FloorCurve::at`] metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloorCurve {
    /// The factor on every depth, at most 1.
    pub share: f64,
    /// The bend past [`TRENCH_M`], per metre: `x` metres past it become `x / (1 + bend x)`. 0 is straight.
    pub bend: f64,
}

impl FloorCurve {
    /// The curve for a sea whose mean depth is `mean_m` and whose deepest cell lies at `deepest_m`; `None` where the floor is inside Earth's already.
    fn fit(mean_m: f64, deepest_m: f64) -> Option<Self> {
        let share = (EARTH_MEAN_DEPTH_M / mean_m).min(1.0);
        let (past, room) = (share * deepest_m - TRENCH_M, EARTH_DEEPEST_M - TRENCH_M);
        // `x / (1 + bend x) = room` at `x = past`.
        let bend = if past > room { 1.0 / room - 1.0 / past } else { 0.0 };
        (share < 1.0 || bend > 0.0).then_some(Self { share, bend })
    }

    /// The settled depth of `d` metres: `0` at the coast, strictly deeper with `d`, never deeper than `d`.
    #[must_use]
    pub fn at(&self, d: f64) -> f64 {
        let d = self.share * d;
        let past = d - TRENCH_M;
        if past > 0.0 { TRENCH_M + past / (1.0 + self.bend * past) } else { d }
    }
}

/// Settles the floor of `field` under the level `sea` (see the module doc) and returns the curve it used, `None` where nothing moved. `m_per_unit`: metres in one unit of height.
///
/// Heights under 0 count as 0, which is where the ceiling stage (S10) clamps them. The mean is over cells: on a planet the rows near the poles count for more than their ground.
pub fn settle_sea_floor(field: &mut [f32], sea: f64, m_per_unit: f64) -> Option<FloorCurve> {
    let depth = |h: f32| (sea - f64::from(h.max(0.0))) * m_per_unit;
    let (mut n, mut sum, mut deepest) = (0usize, 0.0f64, 0.0f64);
    for d in field.iter().map(|&h| depth(h)).filter(|d| *d > 0.0) {
        (n, sum, deepest) = (n + 1, sum + d, deepest.max(d));
    }
    if n == 0 {
        return None;
    }
    let curve = FloorCurve::fit(sum / n as f64, deepest)?;
    // The highest height that is still sea: rounding may not lift a cell of the shore onto the land.
    let shore = Some(sea as f32).filter(|s| f64::from(*s) < sea).unwrap_or((sea as f32).next_down());
    for h in field.iter_mut().filter(|h| f64::from(**h) < sea) {
        *h = ((sea - curve.at(depth(*h)) / m_per_unit) as f32).min(shore);
    }
    Some(curve)
}

/// One of the readers' depths in units of height, `at_ordinary` on a map at [`ORDINARY_SEA`], as the same metres on a map with the level `sea`. For what reads a depth
/// in units and not in metres, on a world whose floor is settled: over an unsettled floor the reference's own figure stands. The same number at and under the ordinary level.
#[must_use]
pub fn ordinary_depth(at_ordinary: f64, sea: f64) -> f64 {
    at_ordinary * ((1.0 - sea) / (1.0 - ORDINARY_SEA)).min(1.0)
}

/// The depth, in units of height, at which a view or a look that colours the sea by its share of the whole draws it at its darkest. The reference's rule is
/// `sea` itself, all the height there is under the sea, and it stands unless the floor is `settled` ([`settle_sea_floor`]): there most of that height is
/// empty (at 0.84 the deepest place lies at 0.19), the whole sea would be drawn as shallows, and the depth an ordinary map's darkest stands for is taken.
#[must_use]
pub fn darkest_depth(sea: f64, settled: bool) -> f64 {
    if settled { ordinary_depth(ORDINARY_SEA, sea).min(sea) } else { sea }
}

/// Guards of the settled floor: what it must reach, and what it must leave alone.
#[cfg(test)]
mod tests {
    use super::*;

    /// A slope from `sea + 0.01` down to 0, with a trench of a few cells at the end, at the high sea level this is for.
    const SEA: f64 = 0.84;
    const M: f64 = 57_000.0;
    fn floor() -> Vec<f32> {
        let mut f: Vec<f32> = (0..=2000).map(|i| (0.85 - 0.5 * f64::from(i) / 2000.0) as f32).collect();
        f.extend([0.2, 0.1, 0.0, -0.05]);
        f
    }
    fn depth(h: f32) -> f64 {
        (SEA - f64::from(h)) * M
    }

    /// Protects the two figures: the mean of a straight curve is Earth's, the deepest place lies at Earth's deepest, and neither is passed; the ocean above the trenches is not bent. Red without the factor, without the bend, or with the wrong constant in either.
    #[test]
    fn a_floor_too_deep_comes_to_earths_mean_and_deepest() {
        let old = floor();
        let mut f = old.clone();
        let c = settle_sea_floor(&mut f, SEA, M).expect("57 km a unit is too deep");
        let sea: Vec<f64> = old.iter().map(|&h| depth(h.max(0.0))).filter(|d| *d > 0.0).collect();
        let mean = sea.iter().sum::<f64>() / sea.len() as f64;
        assert!((c.share * mean - 3682.0).abs() < 1e-6, "the mean: {} of {mean}", c.share);
        // Only the trenches are bent: at 5 999 m the curve is still straight, at 6 100 m it is not.
        assert!((c.at(5999.0 / c.share) - 5999.0).abs() < 1e-6 && c.at(6100.0 / c.share) < 6099.9, "bent from {}", c.at(6100.0 / c.share));
        let deepest = f.iter().map(|&h| depth(h)).fold(0.0, f64::max);
        assert!((deepest - 10_935.0).abs() < 1.0, "the deepest: {deepest}");
        assert!(c.share * sea.iter().copied().fold(0.0, f64::max) > 10_935.0, "premise: the factor alone leaves it too deep");
    }

    /// Protects the coast and the order: no cell changes sides, the land keeps every bit, nothing gets deeper, no two depths change places, and no step stands at the coast or where the bend begins.
    #[test]
    fn the_coast_the_land_and_the_order_stand() {
        let old = floor();
        let mut f = old.clone();
        settle_sea_floor(&mut f, SEA, M).expect("too deep");
        for (k, (a, b)) in old.iter().zip(&f).enumerate() {
            assert_eq!(f64::from(*a) < SEA, f64::from(*b) < SEA, "cell {k} changed sides");
            assert!(f64::from(*a) < SEA || a.to_bits() == b.to_bits(), "land cell {k}");
            assert!(b >= a, "cell {k} got deeper");
        }
        assert!(f.windows(2).all(|w| w[0] >= w[1]), "the order");
        // The slope is even, 14.25 m a cell, so the settled one never falls faster than that: a step would.
        let steps: Vec<f64> = f[..=2000].windows(2).map(|w| depth(w[1]) - depth(w[0])).collect();
        assert!(steps.iter().all(|s| *s < 14.4), "a step of {:?} m", steps.iter().copied().fold(0.0, f64::max));
        // The shore: the last height that is still sea stays sea, also at a level that a height can meet to the bit (0.75), where a fifth of the last depth rounds to none.
        for sea in [SEA, 0.75] {
            let mut shore = vec![(sea as f32).next_down(), (sea as f32).next_down().next_down(), 0.0];
            settle_sea_floor(&mut shore, sea, M).expect("too deep");
            assert!(shore.iter().all(|&h| f64::from(h) < sea), "{shore:?}");
        }
    }

    /// Protects the maps that are right already: at the ordinary sea level the deepest floor there can be is 6.4 km under a 8.9 km peak, and an ocean of an ordinary shape keeps every bit.
    /// Nor is a shallow sea ever deepened to the mean.
    #[test]
    fn a_floor_inside_earths_keeps_every_bit() {
        let old: Vec<f32> = (0..1000).map(|i| i as f32 / 1000.0).collect();
        let mut f = old.clone();
        assert_eq!(settle_sea_floor(&mut f, 0.42, 8900.0 / 0.58), None);
        assert_eq!(f, old);
        assert_eq!(settle_sea_floor(&mut [0.9, 1.0], 0.42, 1e9), None, "no sea at all");
        // A shallow sea with a trench deeper than Earth's: the trench alone comes up, nothing goes deeper.
        let c = FloorCurve::fit(1500.0, 12_000.0).expect("the trench is too deep");
        assert!(c.share == 1.0 && c.at(1500.0) == 1500.0 && (c.at(12_000.0) - 10_935.0).abs() < 1e-6, "{c:?}");
    }

    /// Protects the readers in units: the ordinary figure to the bit at and under the ordinary sea level, the same metres above it.
    #[test]
    fn a_depth_in_units_keeps_its_metres() {
        for sea in [0.3, 0.42] {
            assert_eq!(ordinary_depth(0.12, sea).to_bits(), 0.12f64.to_bits(), "{sea}");
        }
        let metres = |units: f64, sea: f64| units * 8900.0 / (1.0 - sea);
        assert!((metres(ordinary_depth(0.12, 0.84), 0.84) - metres(0.12, 0.42)).abs() < 1e-6);
        for sea in [0.0, 0.3, 0.42] {
            assert_eq!((darkest_depth(sea, false).to_bits(), darkest_depth(sea, true).to_bits()), (sea.to_bits(), sea.to_bits()), "an ordinary map keeps its colours: {sea}");
        }
        assert_eq!(darkest_depth(0.84, false), 0.84);
        assert!((metres(darkest_depth(0.84, true), 0.84) - metres(0.42, 0.42)).abs() < 1e-6);
    }
}
