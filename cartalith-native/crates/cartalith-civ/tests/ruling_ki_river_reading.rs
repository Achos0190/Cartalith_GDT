//! Ruling KI (owner, 2026-12-13, "Better reading, RR-7 after"): a journey with
//! `JpPlan::river_reading_ki` reads a carve-levelled channel's slope on the valley beside
//! it, out to `river_class::BANK_RING_KM`, and then from that valley to the river's mouth,
//! before it falls to the floor slope. No generation changes; with the flag off the
//! reading is Ruling IO's, bit for bit.
//!
//! The fixtures are small worlds of 0.4 km cells (the 2048-wide, 800 km class the ruling
//! is about) with one east-flowing channel along row 8 whose bed the "carve" holds level
//! at `sea + 1e-4` inside a masked band five rows wide (rows 6-10), so the 3 x 3 bank
//! Ruling IO reads sees only carved cells. Every expected figure was computed
//! independently (numpy, f32 field values, 2026-12-13); none is read from the code.
//! Each `Protects:` line names the behaviour guarded.

use cartalith_civ::{JpRiverNet, JpWorld};

// Grid width: wide enough that the bank ring round the chain's last cell stays inside it.
const W: usize = 60;
// Grid height.
const H: usize = 16;
// The channel's row.
const ROW: usize = 8;
// The cell size, km (map width `W * CELL_KM`).
const CELL_KM: f64 = 0.4;
// The sea level both fixtures use.
const SEA: f32 = 0.42;
// The carved bed's level, `sea + CARVE_LAND_MARGIN` as the generation carve holds it.
const BED: f32 = 0.42 + 1e-4;

/// The fixture's owned rasters.
struct Fx {
    field: Vec<f32>,
    biome: Vec<u8>,
    terrain: Vec<u8>,
    temp: Vec<f32>,
    rain: Vec<f32>,
    flow: Vec<f32>,
    order: Vec<i16>,
    recv: Vec<i32>,
    mask: Vec<u8>,
    peak_m: f64,
    road: std::collections::HashMap<(i64, i64), cartalith_civ::JpRoadCell>,
}

impl Fx {
    /// A channel along `ROW` from x = 2 to `last` (each cell draining east), discharge 3000
    /// (4.8 m3/s at 0.4 km cells), its band rows 6-10 carved and level at [`BED`] across the map;
    /// `valley(x)` is the uncarved land's field value in column `x`.
    fn new(last: usize, peak_m: f64, valley: impl Fn(usize) -> f32) -> Fx {
        let n = W * H;
        let mut f = Fx {
            field: (0..n).map(|i| valley(i % W)).collect(),
            biome: vec![5; n],
            terrain: vec![0; n],
            temp: vec![15.0; n],
            rain: vec![0.5; n],
            flow: vec![0.0; n],
            order: vec![0; n],
            recv: vec![-1; n],
            mask: vec![0; n],
            peak_m,
            road: Default::default(),
        };
        for y in 6..=10 {
            for x in 0..W {
                f.mask[y * W + x] = 1;
                f.field[y * W + x] = BED;
            }
        }
        for x in 2..=last {
            let i = ROW * W + x;
            f.order[i] = 4;
            f.flow[i] = 3000.0;
            f.recv[i] = (i + 1) as i32;
        }
        f
    }

    /// The planner's view of the fixture.
    fn world(&self) -> JpWorld<'_> {
        JpWorld {
            gw: W,
            gh: H,
            world: false,
            map_width_km: W as f64 * CELL_KM,
            sea_level: SEA as f64,
            peak_m: self.peak_m,
            field: &self.field,
            cart_biome: &self.biome,
            cart_terrain: &self.terrain,
            temp: &self.temp,
            rain: &self.rain,
            flow_field: Some(&self.flow),
            flow_thresh: 10.0,
            water_bodies: None,
            territory: None,
            places: &[],
            road_cells: &self.road,
            ocean_field: None,
            wind_field: None,
            river_net: Some(JpRiverNet { order: &self.order, recv: &self.recv }),
            measure_slope: false,
            dominant_stage_biome: false,
            drawn_rivers: None,
            carve_mask: Some(&self.mask),
            drawn_net: None,
        }
    }
}

/// Protects: rung 2 at the ring. A level carved bed in a valley falling 0.00002 of the
/// field a column (3.448e-4 m/m at peak 4 000 m) reads that valley with the flag on: the
/// bank is the lowest uncarved land in the nearest ring that holds any (ring 3 here, rows 5
/// and 11), at cell (10, 8) column 13 and at the chain's end (37, 8) column 40, over the 10.8
/// km walked: slope 3.448391e-4, current 1.212317 km/h (independent figures). With the flag
/// off the 3 x 3 bank is all carved and the reading is the floor, as Ruling IO shipped it.
/// MUTATION: `BANK_RING_KM` 2.0 -> 0.4 (one ring) turns the on rows red; reading `rings` as
/// the ring cap whatever `ki` is turns the off row red.
#[test]
fn a_carved_bed_reads_the_valley_beside_it() {
    let f = Fx::new(37, 4000.0, |x| 0.60 - 0.00002 * x as f32);
    // The chain's last cell drains nowhere (a sink), so the walk ends there.
    let mut f = f;
    f.recv[ROW * W + 37] = -1;
    let w = f.world();
    let c = ROW * W + 10;
    let (kmh, slope, floor) = w.cell_current(c, true).expect("a current");
    assert!(!floor, "the valley gives a slope");
    assert!((slope - 3.448391e-4).abs() < 1e-9, "slope {slope}");
    assert!((kmh - 1.212317).abs() < 1e-5, "current {kmh}");
    let (_, slope_off, floor_off) = w.cell_current(c, false).expect("a current");
    assert_eq!((slope_off, floor_off), (cartalith_civ::river_class::SLOPE_MIN, true), "Ruling IO's reading: the floor");
}

/// Protects: rung 4, the bank to the mouth. A level valley (field 0.422, 1.379 m at peak
/// 400 m) beside a level bed (0.069 m) that drains into the sea at x = 38: the reach, the
/// bank reach (valley level at both ends) and the bed to the mouth (6.16e-6, under the floor)
/// all fail, and the valley's 1.379 m over the 11.2 km to the sea gives 1.231522e-4 m/m and
/// 0.724484 km/h (independent figures). With the flag off: the floor. MUTATION: dropping the
/// rung (`ki &&` -> `false &&`) turns the on rows red.
#[test]
fn a_level_valley_reads_its_fall_to_the_mouth() {
    let mut f = Fx::new(37, 400.0, |_| 0.422);
    for y in 0..H {
        for x in 38..W {
            f.field[y * W + x] = 0.40;
            f.biome[y * W + x] = 0;
        }
    }
    let w = f.world();
    let c = ROW * W + 10;
    let (kmh, slope, floor) = w.cell_current(c, true).expect("a current");
    assert!(!floor, "the valley falls to the sea");
    assert!((slope - 1.231522e-4).abs() < 1e-9, "slope {slope}");
    assert!((kmh - 0.724484).abs() < 1e-5, "current {kmh}");
    let (_, slope_off, floor_off) = w.cell_current(c, false).expect("a current");
    assert_eq!((slope_off, floor_off), (cartalith_civ::river_class::SLOPE_MIN, true), "Ruling IO's reading: the floor");
}

/// Protects: the constant's value against its measurement (`measure_carved_reading_ki`,
/// 2026-12-13: the nearest uncarved land 1-2 cells of 0.39 km from the channel at p10-p90,
/// so 2 km is 2.5 times the p90 reach of the carve). A literal, not the constant against itself.
#[test]
fn the_bank_ring_reaches_two_kilometres() {
    assert_eq!(cartalith_civ::river_class::BANK_RING_KM, 2.0);
}
