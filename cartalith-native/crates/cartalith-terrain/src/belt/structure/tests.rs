//! Tests of CB-6's stage 5 ([`super`]) on synthetic stage-3 maps: a ramp of `E` rising from the coast (strike along x),
//! split or zoned where a test needs it. Every map lies at planet km (5 000, 3 000) of seed 12 345, so the foreland column
//! (the cover each spacing reads) is the planet's own there. Each test names what it protects; the named mutants are in
//! `docs/evidence/causal-belts-cb6-rust-2026-12-20/tools/mutants.py`.

use super::*;

/// The coast's level and the field's scale (`join_envelope`'s `per_m` at an 8 000 m peak).
const C0: f64 = 0.5;
const PER_M: f64 = (1.0 - C0) / 8000.0;
const SEED: i32 = 12_345;
/// A 3 200 km map's cell (2 048 cells across), km: the scale round 4 was tuned at.
const CELL: f64 = 3200.0 / 2048.0;

/// A synthetic stage-3 map, owning what [`StructureInputs`] borrows.
struct Map {
    gw: usize,
    gh: usize,
    frame: PlanetFrame,
    field: Vec<f32>,
    env: Vec<f32>,
    zone: Vec<u8>,
    normal: Vec<[f32; 2]>,
    /// Each cell's margin type (`crate::btype`): none unless a sheet test draws a margin.
    btype: Vec<u8>,
}

impl Map {
    /// `cell(x, y)` gives `S3` in metres over the coast (negative: sea), `E` in metres and the zone.
    fn new(gw: usize, gh: usize, cell_km: f64, cell: impl Fn(usize, usize) -> (f64, f32, u8)) -> Map {
        let mut m = Map {
            gw,
            gh,
            frame: PlanetFrame { x0_km: 5000.0, y0_km: 3000.0, cell_km },
            field: Vec::with_capacity(gw * gh),
            env: Vec::with_capacity(gw * gh),
            zone: Vec::with_capacity(gw * gh),
            normal: vec![[0.0, 1.0]; gw * gh],
            btype: vec![0; gw * gh],
        };
        for y in 0..gh {
            for x in 0..gw {
                let (s, e, z) = cell(x, y);
                m.field.push((C0 + s * PER_M) as f32);
                m.env.push(e);
                m.zone.push(z);
            }
        }
        m
    }

    /// A 300 x 200 km belt at `cell_km`: `E` rising from 15 m on the south edge (row 0) to 2 015 m on the north one,
    /// the ground 50 m under it, all in `zone`, so the fall of `E` is along y and the strike along x.
    fn ramp(cell_km: f64, zone: u8) -> Map {
        let (gw, gh) = ((300.0 / cell_km).round() as usize, (200.0 / cell_km).round() as usize);
        Map::new(gw, gh, cell_km, |_, y| {
            let e = 15.0 + 2000.0 * y as f64 / gh as f64;
            (50.0 + e, e as f32, zone)
        })
    }

    fn inputs(&self, folds: bool) -> StructureInputs<'_> {
        StructureInputs {
            gw: self.gw,
            gh: self.gh,
            world: false,
            frame: self.frame,
            seed: SEED,
            field: &self.field,
            c0: C0,
            per_m: PER_M,
            env_m: &self.env,
            zone: &self.zone,
            normal: &self.normal,
            boundary_type: &self.btype,
            folds,
            sheets: false,
            rock: false,
        }
    }

    /// A field value in metres over the coast.
    fn m(&self, v: f32) -> f64 {
        (f64::from(v) - C0) / PER_M
    }
}

/// The map cell of an axis point.
fn cell_of(m: &Map, a: &AxisPoint) -> (usize, usize) {
    let c = m.frame.cell_km;
    (((a.x_km - m.frame.x0_km) / c) as usize, ((a.y_km - m.frame.y0_km) / c) as usize)
}

/// Protects: round 4's text, "height times the nose `sin(pi t)^0.7` along the axis", over its prototype's numbering
/// (module note): a fold traced both ways from its middle along a straight strike has its points numbered from one tip
/// to the other, rising along the axis, its middle at the backward half's share. The prototype's numbering
/// (`T = (total - 0.5 - e) / total` in storage order) runs the forward half backwards: its middle reads near 1.
#[test]
fn a_folds_axis_is_numbered_from_one_tip_to_the_other() {
    let (gwp, ghp) = (200, 40);
    let lam = vec![12.0; gwp * ghp];
    let dir = vec![0f32; gwp * ghp];
    let cand = Candidate { x: 100.0, y: 20.0, want: 60.0, sp: 12.0, turn: 0.0, half: 4.0, high: 1.0, many: 1, knot: [60.0; MOST], low: [1.0; MOST] };
    let placed = place(std::slice::from_ref(&cand), &lam, &dir, gwp, ghp, 1.0, false, MIN_KM);
    assert_eq!(placed.len(), 1, "one fold");
    let pts = &placed[0].1;
    let n = pts.len();
    assert!(n >= 100, "traced 60 km at 0.5 km: {n} points");
    for w in pts.windows(2) {
        assert!(w[1].0 > w[0].0 && w[1].2 > w[0].2, "t rises along the axis (x): {:?} then {:?}", w[0], w[1]);
        assert!((w[1].0 - w[0].0 - STEP_KM).abs() < 1e-9, "one step apart: {:?} {:?}", w[0], w[1]);
    }
    assert!((pts[0].2 - 0.5 / n as f64).abs() < 1e-12 && (pts[n - 1].2 - (1.0 - 0.5 / n as f64)).abs() < 1e-12, "tip to tip");
    let mid = pts.iter().find(|p| (p.0 - 100.0).abs() < 1e-9).expect("the middle is a point");
    assert!((mid.2 - 0.5).abs() < 0.02, "a symmetric trace has its middle at t 0.5: {}", mid.2);
    // Row 5's shortest: a fold the map's edge cuts to about 33.5 km (3 km back, 30 forward) is kept at a 20 km spacing
    // (1.5 spacings is 30 km) and dropped at 24 km (36 km).
    let cut = |sp: f64| place(&[Candidate { x: 3.0, sp, ..cand.clone() }], &lam, &dir, gwp, ghp, 1.0, false, MIN_KM).len();
    assert_eq!((cut(20.0), cut(24.0)), (1, 0), "kept at 1.5 spacings, not under");
}

/// Protects: the draws are the prototype's: Acklam's quantile reads the standard normal's (independent values: the
/// 50th, 90th, 97.5th and 1st percentiles, to 1e-8), and `draw` is a key's own uniform in (0, 1) (mean and spread
/// of 20 000 keys, none equal to its neighbour).
#[test]
fn the_draws_are_the_normal_and_the_uniform() {
    for (p, z) in [(0.5, 0.0), (0.9, 1.281_551_565_544_600_5), (0.975, 1.959_963_984_540_054), (0.01, -2.326_347_874_040_840_8), (0.001, -3.090_232_306_167_813_5)] {
        assert!((ndtri(p) - z).abs() < 1e-8, "ndtri({p}) = {} not {z}", ndtri(p));
        assert!((ndtri(1.0 - p) + z).abs() < 1e-8, "symmetric at {p}");
    }
    let u: Vec<f64> = (0..20_000).map(|k| draw(SEED, CANDIDATE_SALT, k % 141, k / 141, 5)).collect();
    assert!(u.iter().all(|&v| v > 0.0 && v < 1.0));
    let mean = u.iter().sum::<f64>() / u.len() as f64;
    let var = u.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / u.len() as f64;
    assert!((mean - 0.5).abs() < 0.01 && (var - 1.0 / 12.0).abs() < 0.003, "uniform: mean {mean}, variance {var}");
    assert!(u.windows(2).all(|w| w[0] != w[1]));
    assert_ne!(draw(SEED, CANDIDATE_SALT, 3, 4, 5), draw(SEED + 1, CANDIDATE_SALT, 3, 4, 5), "the seed is read");
    assert_ne!(draw(SEED, CANDIDATE_SALT, 3, 4, 5), draw(SEED, CANDIDATE_SALT, 3, 4, 6), "the row is read");
}

/// Protects: the specification's switch-off arm (bar CB-C3): with the folds off, stage 5 is stage 3's filled surface, so
/// a map with no basin comes back bit for bit with no folds and no axes; with them on the same map carries folds.
#[test]
fn with_the_folds_off_stage_5_is_stage_3_filled() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let off = build_structure(&m.inputs(false));
    assert!(off.fold_m.is_empty() && off.axes.is_empty());
    assert!(off.field.iter().zip(&m.field).all(|(a, b)| a.to_bits() == b.to_bits()), "no basin, no change");
    let on = build_structure(&m.inputs(true));
    assert!(!on.axes.is_empty() && on.fold_m.iter().any(|&f| f > 100.0), "the folds stand with the switch on");
}

/// Protects: steps 2 and 7's fill (study section 11.10 rows 2 and 7): a basin the belt owns is filled to a graded plain
/// that drains: every filled cell has a neighbour lower by at least the least grade times a cell, and stands no higher
/// than the rim plus the steepest grade times three diagonal steps. The grades are the specification's, stated here from
/// their sources: 0.2 m/km where `E` is 0 (the middle Po's bed), 1.5 m/km where it is 200 m or more (gravel fans),
/// spread 0.4-1.6 by the wander noise. The same basin outside the zones keeps its lake bit for bit (`OWN_SHARE`); the sea
/// is never raised and nothing is lowered.
#[test]
fn the_fill_takes_the_belts_own_basins_and_leaves_lakes_outside() {
    // A 48 x 40 slope rising 6 m a cell from a sea row (steeper than the steepest fill, 1.6 x 1.5 m/km over a diagonal
    // step, 5.3 m), with three 3 x 3 pits 30 m deep: in the fold belt where `E` is 0 and where it is 400 m, and outside
    // every zone (x >= 30).
    let pit = |x: usize, y: usize| (19..=21).contains(&y) && [6, 18, 38].iter().any(|&c| (c - 1..=c + 1).contains(&x));
    let m = Map::new(48, 40, CELL, |x, y| {
        let s = if y == 0 { -100.0 } else { 10.0 + 6.0 * y as f64 - if pit(x, y) { 30.0 } else { 0.0 } };
        (s, if (12..30).contains(&x) { 400.0 } else { 0.0 }, if x < 30 { zone::FOLD_BELT } else { zone::NONE })
    });
    let out = build_structure(&m.inputs(false));
    let rim = 10.0 + 6.0 * 18.0;
    for y in 0..40 {
        for x in 0..48 {
            let i = y * 48 + x;
            let (a, b) = (m.m(out.field[i]), m.m(m.field[i]));
            assert!(a >= b - 1e-3, "nothing lowered at ({x}, {y}): {b} to {a}");
            if y == 0 || x >= 30 {
                assert_eq!(out.field[i].to_bits(), m.field[i].to_bits(), "sea and lakes outside the zones unchanged at ({x}, {y})");
            } else if pit(x, y) {
                let grade = if x < 12 { 0.2 } else { 1.5 };
                let top = rim + 1.6 * grade * CELL * 2f64.sqrt() * 3.0;
                assert!(a > rim && a <= top, "the belt's pit filled above its rim {rim} and under {top}: {a} at ({x}, {y})");
                let low = neighbours(i, 48, 40, false).map(|(j, _)| m.m(out.field[j])).fold(f64::INFINITY, f64::min);
                assert!(a - low >= 0.4 * grade * CELL * 0.999, "a filled cell drains at the least grade: {a} over {low} at ({x}, {y})");
            } else {
                assert_eq!(out.field[i].to_bits(), m.field[i].to_bits(), "the slope drains already at ({x}, {y})");
            }
        }
    }
}

/// Protects: [`FILL_GRADE_LOWLAND`], the token fill grade outside every belt zone (step 2's grade on zone-NONE cells,
/// and step 7's): a plain beside the sea that falls to the sea at 0.5 m/km (a judgement, the order of a real lowland's
/// fall: the middle Po's bed is 0.11-0.28 m/km, study section 11.10 row 2) already drains, so a fill that adds only 0.008-0.032 m/km there (0.02 x [`FILL_NOISE`]'s 0.4-1.6) leaves it bit for bit. The
/// plain lies between the sea and a 30 m zone pit that is larger than it, so the plain is in the pit's raised patch and
/// is kept whenever the fill raises it: a lowland grade above the plain's 0.5 m/km (the mutant's 2.0 m/km, 0.8 at the
/// noise's least) raises the whole plain with the pit, so the plain no longer comes back unchanged. The pit itself is
/// filled over its rim, so the patch is the belt's.
#[test]
fn a_plain_that_drains_already_is_not_raised_by_the_lowland_grade() {
    let step = 0.5 * CELL; // 0.5 m/km over one cell, metres
    let plain_end = 50.0 + step * 9.0;
    // Row 0 sea; rows 1-9 the zone-NONE plain; rows 10-38 a zone pit 30 m under the plain's end (still over the coast,
    // since under it a cell is sea), ringed (x = 0 and 47, row 39) by ground 100 m over that end, so the pit cannot
    // drain across the map's edge.
    let m = Map::new(48, 40, CELL, |x, y| {
        let s = match y {
            0 => -100.0,
            1..=9 => 50.0 + step * y as f64,
            _ if x == 0 || x == 47 || y == 39 => plain_end + 100.0,
            _ => plain_end - 30.0,
        };
        (s, 0.0, if y <= 9 { zone::NONE } else { zone::FOLD_BELT })
    });
    let out = build_structure(&m.inputs(false));
    for y in 0..=9 {
        for x in 0..48 {
            let i = y * 48 + x;
            assert_eq!(out.field[i].to_bits(), m.field[i].to_bits(), "the plain that drains already is unchanged at ({x}, {y})");
        }
    }
    let pit = 20 * 48 + 24;
    assert!(m.m(out.field[pit]) > plain_end, "the belt's pit is filled over its rim {plain_end}: {}", m.m(out.field[pit]));
}

/// Protects: the fills' wander noise ([`FILL_NOISE`]'s spread): over a 200 x 200 km map it spans at least 0.4 of its
/// range, so the grade wanders, and changes by at most 0.3 from one 1.56 km cell to the next, so it is smooth at the
/// fill's scale (waves of 20-31 km); it is read in planet km (two windows agree where they overlap).
#[test]
fn the_wander_noise_is_smooth_and_varied() {
    let m = Map::new(128, 128, CELL, |_, _| (100.0, 0.0, zone::FOLD_BELT));
    let v = wander_noise(&m.inputs(false));
    let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
    assert!(hi - lo >= 0.4 && lo >= 0.0 && hi <= 1.0, "range {lo}..{hi}");
    for y in 0..128 {
        for x in 1..128 {
            assert!((v[y * 128 + x] - v[y * 128 + x - 1]).abs() <= 0.3, "a step at ({x}, {y})");
        }
    }
    let mut shifted = Map::new(128, 128, CELL, |_, _| (100.0, 0.0, zone::FOLD_BELT));
    shifted.frame.x0_km += 10.0 * CELL;
    let w = wander_noise(&shifted.inputs(false));
    assert!((v[5 * 128 + 50] - w[5 * 128 + 40]).abs() < 1e-12, "planet km");
}

/// Protects: step 3's ground (row 3; Ruling KR (b), the washboard): no axis stands on a forearc and no fold reaches past
/// a lens's half-width (at most 0.45 of 1.6 sheet spacings, about 25 km here) into it; the fold belt beside it carries
/// folds; ground whose `E` is at round 4's toe, 10 m, carries none and ground at 12 m does. The forearc starts at
/// column 109 (170.3 km), inside a cell of a 25 km placing grid whose centre is on the fold belt, so axes placed on
/// that grid would reach 4.7 km into the forearc; on [`PLACE_KM`]'s 3.125 km grid none does.
#[test]
fn folds_stand_only_on_ground_that_folds() {
    const EDGE: usize = 109;
    let gw = (300.0 / CELL).round() as usize;
    let mut m = Map::ramp(CELL, zone::FOLD_BELT);
    for (i, z) in m.zone.iter_mut().enumerate() {
        *z = if i % gw < EDGE { zone::FOLD_BELT } else { zone::FOREARC };
    }
    let out = build_structure(&m.inputs(true));
    assert!(out.axes.len() > 1000, "the fold belt carries folds: {} axis points", out.axes.len());
    for a in &out.axes {
        let (x, _) = cell_of(&m, a);
        assert!(x < EDGE, "an axis point on the forearc at {a:?}");
    }
    let reach = (30.0 / CELL) as usize;
    for (i, &f) in out.fold_m.iter().enumerate() {
        assert!(f == 0.0 || i % gw < EDGE + reach, "a fold {f} m deep in the forearc at column {}", i % gw);
    }
    // The toe as round 4 states it, not read from the constant.
    let low = |e: f32| build_structure(&Map::new(m.gw, m.gh, CELL, |_, _| (60.0, e, zone::FOLD_BELT)).inputs(true)).axes.len();
    assert_eq!(low(10.0), 0, "no fold where E is at the toe");
    assert!(low(12.0) > 0, "folds where E is just over it");
}

/// Protects: row 4's thrust sheets: on the crystalline core the ridges stand [`SHEET_K`] times as far apart as on the
/// fold belt, so the same ground carries about half the axis length (0.3-0.75 of it, the fold belt's own basement
/// patches being sheets too); and the core's strike is its margin's, read off the normal where `E` is flat. The ratio
/// reads 0.52 here; it needs a place whose column has cover (seed 31 337 at the same place sits on basement, where both
/// maps carry sheets and it reads 0.96); at four other seeds and places it reads 0.57-0.63 (measured 2026-12-20).
#[test]
fn thrust_sheets_stand_twice_as_far_apart() {
    let fold = build_structure(&Map::ramp(CELL, zone::FOLD_BELT).inputs(true)).axes.len() as f64;
    let core = build_structure(&Map::ramp(CELL, zone::CORE).inputs(true)).axes.len() as f64;
    let r = core / fold;
    assert!((0.3..0.75).contains(&r), "core / fold belt axis length {r} ({core} / {fold})");
}

/// The median distance across the strike from an axis point to the nearest point of another fold within 1 km along
/// it, km, over every 15th point.
fn across_spacing(axes: &[AxisPoint]) -> f64 {
    let mut d = Vec::new();
    for k in (1..axes.len().saturating_sub(1)).step_by(15) {
        let (p, a, b) = (&axes[k], &axes[k - 1], &axes[k + 1]);
        if a.fold != p.fold || b.fold != p.fold {
            continue;
        }
        let (tx, ty) = (b.x_km - a.x_km, b.y_km - a.y_km);
        let n = tx.hypot(ty);
        let (tx, ty) = (tx / n, ty / n);
        let best = axes
            .iter()
            .filter(|q| q.fold != p.fold)
            .filter_map(|q| {
                let (dx, dy) = (q.x_km - p.x_km, q.y_km - p.y_km);
                ((dx * tx + dy * ty).abs() < 1.0).then(|| (dx * ty - dy * tx).abs())
            })
            .fold(f64::INFINITY, f64::min);
        if best.is_finite() {
            d.push(best);
        }
    }
    d.sort_by(f64::total_cmp);
    d[d.len() / 2]
}

/// Protects: row 4 and 5's spacing on the fold belt: the median distance across the strike to the next fold lies in
/// the real belts' 10.9-14.1 km (round 3, study section 11.10) widened by a fifth each way (one map, one draw: 10.2 km
/// here; 11.6-16.1 km at four other seeds and places, the 16.1 on a basement column's sheets, measured 2026-12-20). It
/// reads [`WIDE_K`]'s widening and [`PACK`]'s packing together, as the prototype's spacing bar did.
#[test]
fn crests_stand_a_real_spacing_apart() {
    let out = build_structure(&Map::ramp(CELL, zone::FOLD_BELT).inputs(true));
    let s = across_spacing(&out.axes);
    assert!((0.8 * 10.9..=1.2 * 14.1).contains(&s), "median spacing across the strike {s} km");
}

/// Protects: row 6's amplitude: a fold is at most BR-3's cap (110 m per km of the cover's wavelength) and 0.8 of `E`,
/// which binds near the toe; it reaches at least half its cap somewhere (the cap is not the only height); no fold
/// stands on the sea, though lenses reach it from the coast.
#[test]
fn the_amplitude_stays_under_its_cap_and_off_the_sea() {
    let gh = (200.0 / CELL).round() as usize;
    let sea_rows = 12;
    let m = Map::new((300.0 / CELL).round() as usize, gh, CELL, |_, y| {
        let e = 15.0 + 2000.0 * (y.saturating_sub(sea_rows)) as f64 / gh as f64;
        (if y < sea_rows { -50.0 } else { 50.0 + e }, e as f32, zone::FOLD_BELT)
    });
    let out = build_structure(&m.inputs(true));
    let mut half_cap = false;
    let mut toe_bound = false;
    for (i, &f) in out.fold_m.iter().enumerate() {
        let (x, y) = (i % m.gw, i / m.gw);
        if y < sea_rows {
            assert_eq!(f, 0.0, "a fold on the sea at ({x}, {y})");
            continue;
        }
        let (xk, yk) = m.frame.km(x, y);
        let cap = (FOLD_RELIEF_PER_KM * cover_at(xk, yk, SEED, 1.0).0).min(FOLD_HEIGHT_SHARE * f64::from(m.env[i]));
        assert!(f64::from(f) <= cap + 1e-3, "fold {f} over its cap {cap} at ({x}, {y})");
        half_cap |= f64::from(f) >= 0.5 * cap && f > 100.0;
        toe_bound |= f > 0.0 && f64::from(m.env[i]) < 50.0;
    }
    assert!(half_cap && toe_bound, "some fold reaches half its cap ({half_cap}); some stands near the toe ({toe_bound})");
}

/// Protects: section 11.2's sampling rule: no fold stands where its spacing is under two cells, so a 20 km map (the
/// planet's scale) draws none, where the 1.56 km map draws many (the tests above).
#[test]
fn no_fold_under_two_cells_a_spacing() {
    let out = build_structure(&Map::ramp(20.0, zone::FOLD_BELT).inputs(true));
    assert!(out.axes.is_empty() && out.fold_m.iter().all(|&f| f == 0.0));
}

/// Protects: row 4's strike, before the turn: across the fall of `E` (along x on a ramp in y, along y on a ramp in x),
/// within 5 degrees on 99 % of the cells 10 cells from the edge; and on the core, where `E` is flat, across the margin's
/// normal (here along y, so the strike is along x).
#[test]
fn the_strike_lies_across_the_fall_of_e() {
    let share = |m: &Map, along_x: bool| {
        let (s0, _) = strike_field(&m.inputs(true));
        let mut ok = 0;
        let mut all = 0;
        for y in 10..m.gh - 10 {
            for x in 10..m.gw - 10 {
                let a = f64::from(s0[y * m.gw + x]);
                all += 1;
                ok += usize::from(if along_x { a.sin().abs() } else { a.cos().abs() } < 5f64.to_radians().sin());
            }
        }
        ok as f64 / all as f64
    };
    assert!(share(&Map::ramp(CELL, zone::FOLD_BELT), true) > 0.99, "a ramp in y: strike along x");
    let xr = Map::new(128, 192, CELL, |x, _| {
        let e = 15.0 + 2000.0 * x as f64 / 128.0;
        (50.0 + e, e as f32, zone::FOLD_BELT)
    });
    assert!(share(&xr, false) > 0.99, "a ramp in x: strike along y");
    let core = Map::new(128, 128, CELL, |_, _| (1050.0, 1000.0, zone::CORE));
    assert!(share(&core, true) > 0.99, "a flat core: strike across its margin's normal");
}

/// Protects: row 4's turn: [`WOBBLE_SD`] is the noise's own spread (measured over 3 600 x 3 600 km, within 6 %), and on
/// a 300 x 200 km map the strike turns off its fall-line direction by at most 30 degrees (clipped at 2 standard
/// deviations of 15) and by more than 20 somewhere.
#[test]
fn the_turn_is_bounded_and_real() {
    let v: Vec<f64> = (0..600).flat_map(|j| (0..600).map(move |i| turn_noise(6.0 * i as f64, 6.0 * j as f64, SEED))).collect();
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let sd = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
    assert!((sd / WOBBLE_SD - 1.0).abs() < 0.06, "turn noise sd {sd} against {WOBBLE_SD}");
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let (s0, s) = strike_field(&m.inputs(true));
    let turn = s0.iter().zip(&s).map(|(a, b)| f64::from(b - a).abs().to_degrees()).fold(0.0, f64::max);
    assert!(turn <= 30.0 + 1e-3 && turn > 20.0, "largest turn {turn} degrees");
}

/// Protects: row 6's chain: a link dips the crest to its saddle share right at the link and leaves it within 2 % three
/// saddle widths away; the chain's last knot is its end, not a link, so its tip is not dipped.
#[test]
fn a_chain_dips_only_at_its_links() {
    let mut knot = [0.0; MOST];
    knot[0] = 20.0;
    knot[1] = 40.0;
    let cand = Candidate { x: 0.0, y: 0.0, want: 40.0, sp: 12.0, turn: 0.0, half: 4.0, high: 1.0, many: 2, knot, low: [0.4; MOST] };
    let plain = |t: f64| (std::f64::consts::PI * t).sin().powf(NOSE);
    assert!((nose(&cand, 0.5, 40.0) - 0.4 * plain(0.5)).abs() < 1e-9, "the saddle at the link");
    for t in [0.5 - 9.0 / 40.0, 0.5 + 9.0 / 40.0] {
        assert!((nose(&cand, t, 40.0) / plain(t) - 1.0).abs() < 0.02, "no dip 9 km from the link at t {t}");
    }
    assert!((nose(&cand, 0.97, 40.0) - plain(0.97)).abs() < 1e-12, "the chain's end is not a link");
}

/// Protects: row 6's short folds: a whaleback of the study's median aspect (2.8 spacings, section 5.1) stands at full
/// height; one cut to the shortest kept (1.5 spacings) is lower.
#[test]
fn a_short_whaleback_is_lower() {
    let cand = Candidate { x: 0.0, y: 0.0, want: 60.0, sp: 12.0, turn: 0.0, half: 4.0, high: 0.8, many: 1, knot: [60.0; MOST], low: [1.0; MOST] };
    assert_eq!(crest_share(&cand, 2.8 * 12.0), 0.8);
    assert!(crest_share(&cand, ASPECT_MIN * 12.0) < 0.75);
}

/// Protects: the axes are the folds' record in planet km (row 5: a finer raster draws these lines), each fold's points
/// in order along it: inside the map's planet km, one step apart, `t` rising; the CB-F2 share within 35 degrees of the
/// strike (before the turn, which is at most 30) is near 1 and no crest closes on itself.
#[test]
fn axes_are_ordered_lines_in_planet_km() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let out = build_structure(&m.inputs(true));
    let (x1, y1) = (m.frame.x0_km + m.gw as f64 * CELL, m.frame.y0_km + m.gh as f64 * CELL);
    for a in &out.axes {
        assert!((m.frame.x0_km..x1).contains(&a.x_km) && (m.frame.y0_km..y1).contains(&a.y_km), "{a:?} off the map");
    }
    for w in out.axes.windows(2).filter(|w| w[0].fold == w[1].fold) {
        let d = (w[1].x_km - w[0].x_km).hypot(w[1].y_km - w[0].y_km);
        assert!(d <= STEP_KM * 1.0001 && w[1].t > w[0].t, "{:?} then {:?}", w[0], w[1]);
    }
    let share = strike_share(&out.axes, 35.0);
    assert!(share > 0.97, "CB-F2: {share}");
    assert_eq!(crest_loops(&out.axes), 0);
}

/// Protects: the bar readers the harness prints: a straight axis along the strike is all within 35 degrees and closes
/// no loop; a full circle closes one and is a quarter within.
#[test]
fn the_bar_readers_read_lines_and_loops() {
    let line: Vec<AxisPoint> = (0..50).map(|k| AxisPoint { x_km: k as f64 * 0.5, y_km: 0.0, t: k as f64 / 50.0, fold: 0, strike: 0.0 }).collect();
    assert_eq!(strike_share(&line, 35.0), 1.0);
    assert_eq!(crest_loops(&line), 0);
    let ring: Vec<AxisPoint> = (0..=400)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 400.0;
            AxisPoint { x_km: 30.0 * a.cos(), y_km: 30.0 * a.sin(), t: k as f64 / 400.0, fold: 1, strike: 0.0 }
        })
        .collect();
    assert_eq!(crest_loops(&ring), 1);
    assert!((strike_share(&ring, 35.0) - 2.0 * 70.0 / 360.0).abs() < 0.02);
}

/// Protects: row 5's shortest whaleback, [`MIN_KM`] (6 km, one fold wide), where 1.5 spacings is shorter (a 2 km
/// spacing, 3 km): a fold the map's edge cuts to 10.5 km (3 km back to the edge, 7 forward: 21 points of 0.5 km) is
/// kept; one cut to 5.5 km (1 back, 4 forward: 11 points) is dropped.
#[test]
fn a_whaleback_shorter_than_six_km_is_dropped() {
    let (gwp, ghp) = (200, 40);
    let lam = vec![2.0; gwp * ghp];
    let dir = vec![0f32; gwp * ghp];
    let kept = |x: f64, want: f64| {
        let cand = Candidate { x, y: 20.0, want, sp: 2.0, turn: 0.0, half: 0.8, high: 1.0, many: 1, knot: [want; MOST], low: [1.0; MOST] };
        place(&[cand], &lam, &dir, gwp, ghp, 1.0, false, MIN_KM).len()
    };
    assert_eq!((kept(3.0, 14.0), kept(1.0, 8.0)), (1, 0), "kept at 10.5 km, dropped at 5.5 km");
}

/// Protects: row 5's stiff axis ([`RELAX_KM`], 40 km): where the strike turns 45 degrees at once, a whaleback traced
/// across the bend turns toward it by `STEP_KM / RELAX_KM` of the way at each step, so it has turned about a tenth of
/// the way 5 km past the bend and about half 30 km past (0.119 and 0.517 for a unit vector moved that share of the way
/// each step, computed apart; `1 - exp(-d / 40)` reads 0.118 and 0.528), never in step with the strike (1.0) and not
/// at half or twice the distance (0.76 and 0.31 at 30 km).
#[test]
fn an_axis_turns_into_a_bend_over_forty_km() {
    let (gwp, ghp) = (200, 200);
    let lam = vec![12.0; gwp * ghp];
    let bend = std::f64::consts::FRAC_PI_4;
    let dir: Vec<f32> = (0..gwp * ghp).map(|q| if q % gwp >= 60 { bend as f32 } else { 0.0 }).collect();
    let cand = Candidate { x: 50.0, y: 50.0, want: 100.0, sp: 12.0, turn: 0.0, half: 4.0, high: 1.0, many: 1, knot: [100.0; MOST], low: [1.0; MOST] };
    let placed = place(std::slice::from_ref(&cand), &lam, &dir, gwp, ghp, 1.0, false, MIN_KM);
    let pts = &placed[0].1;
    // Points run tip to tip along +x (the forward half), so a step's direction is the axis's at its first point.
    let first = pts.iter().position(|p| p.0 >= 60.0).expect("the axis crosses the bend");
    let turned = |d: f64| {
        let k = first + (d / STEP_KM) as usize;
        (pts[k + 1].1 - pts[k].1).atan2(pts[k + 1].0 - pts[k].0) / bend
    };
    let (near, far) = (turned(5.0), turned(30.0));
    assert!((0.08..0.18).contains(&near) && (0.40..0.62).contains(&far), "turned {near:.3} of the way at 5 km, {far:.3} at 30 km");
}

/// Protects: step 7's fill (row 7): the synclines the whalebacks close on a ramp are filled to a plain graded at
/// [`SYNCLINE_GRADE`] (0.5 m/km, spread 0.4-1.6 by the wander noise), so every cell step 7 raised has a neighbour lower
/// by at least 0.5 x 0.4 m/km over a cell: none is left flat.
#[test]
fn the_synclines_fill_to_a_graded_floor() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let out = build_structure(&m.inputs(true));
    let (gw, gh) = (m.gw as i64, m.gh as i64);
    let at = |x: i64, y: i64| m.m(out.field[(y * gw + x) as usize]);
    let least = 0.5 * 0.4 * CELL - 0.01;
    let mut raised = 0;
    for y in 0..gh {
        for x in 0..gw {
            let i = (y * gw + x) as usize;
            if at(x, y) <= m.m(m.field[i]) + f64::from(out.fold_m[i]) + 0.01 {
                continue;
            }
            raised += 1;
            let lower = (-1..=1i64)
                .flat_map(|dy| (-1..=1i64).map(move |dx| (x + dx, y + dy)))
                .filter(|&(a, b)| (a, b) != (x, y) && (0..gw).contains(&a) && (0..gh).contains(&b))
                .any(|(a, b)| at(x, y) - at(a, b) >= least);
            assert!(lower, "a flat filled cell at ({x}, {y})");
        }
    }
    assert!(raised > 100, "the synclines are filled: {raised} cells");
}

/// Protects: step 4's spacing reads the cover's salt: over a salt detachment the cover's wavelength is BR-3's 1.15
/// times 27 times the competent member, elsewhere 27 times it (the first salt patch and the first other one on a
/// 97 x 89 km lattice of seed 12 345).
#[test]
fn the_spacing_reads_the_salt() {
    let find = |salt: bool| {
        (0..40_000)
            .map(|k| (97.0 * (k % 200) as f64, 89.0 * (k / 200) as f64))
            .find(|&(x, y)| (column_at(x, y, SEED).detachment == Detachment::Salt) == salt)
            .expect("a patch")
    };
    for (salt, k) in [(true, 1.15), (false, 1.0)] {
        let (x, y) = find(salt);
        let r = cover_at(x, y, SEED, 1.0).0 / (27.0 * factors_at(x, y, SEED).competent_km);
        assert!((r - k).abs() < 1e-9, "salt {salt} at ({x}, {y}) km: {r}");
    }
}

/// Protects: row 4's strike scales. [`WEDGE_M_KM`] (20 m/km) weighs the fall of `E` against the core's margin normal (a
/// unit vector): on a ramp of 10 m/km the fall weighs a quarter as much, so 10 km into the core the margin's strike holds
/// (within 20 degrees). [`STRIKE_KM`] (40 km) averages the two: 10 km into the fold belt the strike is turned more than
/// halfway to the core's; 130 km in it is the fold belt's own (within 10 degrees). [`STRIKE_E_KM`] (8 km) smooths `E`
/// first: a ripple of 30 m and four cells (6.25 km) across the ramp, steeper than the ramp, leaves the strike along it on
/// 99 % of the cells 10 cells from the edge.
#[test]
fn the_strike_weighs_the_wedge_and_averages_over_forty_km() {
    let mut m = Map::ramp(CELL, zone::FOLD_BELT);
    let (gw, gh) = (m.gw, m.gh);
    for i in 0..gw * gh {
        if i % gw >= gw / 2 {
            m.zone[i] = zone::CORE;
            m.normal[i] = [1.0, 0.0];
        }
    }
    let (s0, _) = strike_field(&m.inputs(true));
    // |sin| of the strike: 0 along x (the fold belt's, across the ramp in y), 1 along y (the core's). The boundary is
    // at 150 km.
    let along_y = |x_km: f64| f64::from(s0[gh / 2 * gw + (x_km / CELL) as usize]).sin().abs();
    let deg = |d: f64| d.to_radians().sin();
    assert!(along_y(20.0) < deg(10.0), "130 km into the fold belt: its own ({})", along_y(20.0));
    assert!(along_y(140.0) > deg(45.0), "10 km into the fold belt: turned past halfway ({})", along_y(140.0));
    assert!(along_y(160.0) > deg(70.0), "10 km into the core: the margin's ({})", along_y(160.0));
    let ripple = Map::new(gw, gh, CELL, |x, y| {
        let e = 15.0 + 2000.0 * y as f64 / gh as f64 + 30.0 * (std::f64::consts::TAU * x as f64 / 4.0).sin();
        (50.0 + e, e as f32, zone::FOLD_BELT)
    });
    let (r0, _) = strike_field(&ripple.inputs(true));
    let (mut bad, mut all) = (0, 0);
    for y in 10..gh - 10 {
        for x in 10..gw - 10 {
            all += 1;
            bad += usize::from(f64::from(r0[y * gw + x]).sin().abs() > deg(10.0));
        }
    }
    assert!(bad * 100 < all, "the ripple turns {bad} of {all} cells");
}

/// Protects: the candidates' draws are round 4's row 5, stated here as its numbers: one per 2 km lattice square (300 x
/// 200 km: 15 000, within 3 %); a whaleback's length lognormal with median 20.2 km and 90th percentile 61 km (within
/// 8 %); a chain grows by one more with chance 0.7; the half-width 0.30-0.45 of the spacing, the height 0.5-1.0 and the
/// saddles 0.35-0.65, each spanning its range.
#[test]
fn the_candidates_draw_round_4s_numbers() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let (gwp, ghp, cp) = (m.gw / 2, m.gh / 2, 2.0 * CELL);
    let cands = candidates(&m.inputs(true), &vec![12.0; gwp * ghp], gwp, ghp, cp, &FOLD_PASS);
    let n = cands.len() as f64;
    assert!((n / 15_000.0 - 1.0).abs() < 0.03, "{n} candidates");
    let mut first: Vec<f64> = cands.iter().map(|c| c.knot[0]).collect();
    first.sort_by(f64::total_cmp);
    let q = |p: f64| first[(p * (first.len() - 1) as f64) as usize];
    assert!((q(0.5) / 20.2 - 1.0).abs() < 0.08 && (q(0.9) / 61.0 - 1.0).abs() < 0.08, "lengths {} / {}", q(0.5), q(0.9));
    let linked = cands.iter().filter(|c| c.many >= 2).count() as f64 / n;
    assert!((linked - 0.7).abs() < 0.02, "chains grow: {linked}");
    let spans = |v: Vec<f64>, lo: f64, hi: f64| {
        let (a, b) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
        let tol = 0.05 * (hi - lo);
        a >= lo - 1e-12 && b <= hi + 1e-12 && a < lo + tol && b > hi - tol
    };
    assert!(spans(cands.iter().map(|c| c.half / c.sp).collect(), 0.30, 0.45), "half-widths");
    assert!(spans(cands.iter().map(|c| c.high).collect(), 0.5, 1.0), "heights");
    assert!(spans(cands.iter().flat_map(|c| c.low).collect(), 0.35, 0.65), "saddles");
}

/// Protects: row 6's nose, `sin(pi t)^0.7` along the axis: a single whaleback stands full at its middle, 0.4395 of it a
/// tenth of the way from a tip (0.89 at a power of 0.1, 0.31 at 1) and 0 at the tips.
#[test]
fn the_nose_is_the_sine_to_the_seven_tenths() {
    let cand = Candidate { x: 0.0, y: 0.0, want: 60.0, sp: 12.0, turn: 0.0, half: 4.0, high: 1.0, many: 1, knot: [60.0; MOST], low: [1.0; MOST] };
    assert!((nose(&cand, 0.5, 60.0) - 1.0).abs() < 1e-12);
    assert!((nose(&cand, 0.1, 60.0) - 0.439_529_1).abs() < 1e-6, "{}", nose(&cand, 0.1, 60.0));
    assert!(nose(&cand, 0.0, 60.0).abs() < 1e-6 && nose(&cand, 1.0, 60.0).abs() < 1e-6);
}
// ---- Step 5b: thrust sheets on wide bare flanks (S1-S9) ----

/// Step 5b's synthetic flank, worked by hand in [`the_sheet_ground_is_the_outer_half_of_a_wide_bare_flank`]: a 300 x
/// 218.75 km map (192 x 140 cells of a 3 200 km map's), a collision margin along row 3, `E` rising from 0 there to
/// 2 000 m at row 16 and falling to 0 over `far_rows` rows beyond it, with a toe band at 5 m on the next four rows; the
/// ground 50 m under it, all land, each cell in `zone_at(x, y)`.
fn flank_map(far_rows: f64, zone_at: impl Fn(usize, usize) -> u8) -> Map {
    let (gw, gh) = (192, 140);
    let mut m = Map::new(gw, gh, CELL, |x, y| {
        let yf = y as f64;
        let e = if y <= 3 {
            0.0
        } else if y <= 16 {
            2000.0 * (yf - 3.0) / 13.0
        } else {
            (2000.0 * (1.0 - (yf - 16.0) / far_rows)).max(0.0)
        };
        let e = if e <= 0.0 && y > 16 && yf < 16.0 + far_rows + 4.0 { 5.0 } else { e };
        (50.0 + e, e as f32, zone_at(x, y))
    });
    for x in 0..gw {
        m.btype[3 * gw + x] = crate::btype::COLLISION;
    }
    m
}

/// The rows of column 0 that are sheet ground (stage 3's sea: none).
fn ground_rows(m: &Map, inp: &StructureInputs) -> Vec<usize> {
    let sea = vec![false; m.gw * m.gh];
    let g = flank::sheet_ground(inp, &sea, None).0;
    (0..m.gh).filter(|&y| g[y * m.gw]).collect()
}

/// Protects: S1-S3, the sheet ground, on a flank worked by hand from the specification's text (not from the code):
/// - S1: the margin is row 3; its normal points to -y (the tangent follows the arc length, which grows toward x = 0);
///   the stations are 50 km (32 columns, all alike); the top cells (`E` >= 1 800 m) are rows 15-25, whose median is row
///   20, the divide; the far side's own ground is rows 21-115 (`E` > 1 m, the toe band included), 95 rows; its 98th
///   percentile (numpy's, over 3 040 offsets) is 94 rows, a half-width of 146.875 km;
/// - S3: from 0.5 of it (73.4 km, 47 rows: row 67) out to the last row over the toe (row 111, `E` 20.8 m; rows
///   112-115 stand at 5 m): rows 67-111 of every column, nothing on the near side (16 rows, 25 km).
///
/// A flank 100 km long reads 99.2 km (divide at 18.5 rows, the 98th percentile 63.5 rows) and carries none at
/// W0 110 km (the "Sheet ground" bar's mutant, W0 90, gives it ground). S2: with 48 of the far side's 95 rows in the
/// fold belt the flank is folded (0.505) and carries none; with 46 (0.484) it is bare and keeps rows 67-111, and a
/// core patch on them is left out. MUTATIONS: the divide over all of a station's cells (`DIVIDE_TOP` 0.9 to 0.0: the
/// divide moves to row 48 and the far side reads 67 rows, under W0); W0 110 to 90; `BARE_SHARE` 0.5 to 0.51 or 0.48;
/// the ridge-zone exclusion dropped; `E_TOE_M` 10 to 0 (rows 112-115 join).
#[test]
fn the_sheet_ground_is_the_outer_half_of_a_wide_bare_flank() {
    let rows: Vec<usize> = (67..=111).collect();
    let wide = flank_map(96.0, |_, _| zone::FOREARC);
    assert_eq!(ground_rows(&wide, &wide.inputs(true)), rows, "the outer half of the 146.875 km flank");
    let sea = vec![false; wide.gw * wide.gh];
    let g = flank::sheet_ground(&wide.inputs(true), &sea, None).0;
    assert_eq!(g.iter().filter(|&&b| b).count(), rows.len() * wide.gw, "every column alike");
    let narrow = flank_map(64.0, |_, _| zone::FOREARC);
    assert!(ground_rows(&narrow, &narrow.inputs(true)).is_empty(), "a 99 km flank is under W0");
    let folded = flank_map(96.0, |_, y| if (21..=68).contains(&y) { zone::FOLD_BELT } else { zone::FOREARC });
    assert!(flank::sheet_ground(&folded.inputs(true), &sea, None).0.iter().all(|&b| !b), "a folded flank carries none");
    let patch = |x: usize, y: usize| (50..=60).contains(&x) && (90..=95).contains(&y);
    let bare = flank_map(96.0, |x, y| {
        if (21..=66).contains(&y) {
            zone::FOLD_BELT
        } else if patch(x, y) {
            zone::CORE
        } else {
            zone::FOREARC
        }
    });
    let g = flank::sheet_ground(&bare.inputs(true), &sea, None).0;
    for y in 0..bare.gh {
        for x in 0..bare.gw {
            let want = (67..=111).contains(&y) && !patch(x, y);
            assert_eq!(g[y * bare.gw + x], want, "bare flank at ({x}, {y})");
        }
    }
}

/// A flank map with a fold belt on its near side (rows 4-19, a folded flank of its own) and the sheets' switch set.
fn sheet_inputs(m: &Map, sheets: bool) -> StructureInputs<'_> {
    StructureInputs { sheets, ..m.inputs(true) }
}

/// Protects: step 5b's join (S6, S9) and its switch: with the sheets on, the folds' field and axes are the ones the
/// sheets-off build draws (the sheet pass is its own, the folds are not obstacles), the sheets stand only on their
/// ground (S9's clip), under 0.8 of their envelope (CB-C2 (b)), and some stand there (at least 5 sheets, the tallest
/// over half the cap); stage 5 changes only sheet
/// ground and the cells step 7's fill raises, and never lowers one. With the switch off nothing of step 5b is built
/// and the margins are not read: stage 5 is the same, bit for bit, as on the same map with no margin at all.
/// MUTATIONS: the sheets' switch ignored (`if inp.sheets` always true); S9's clip dropped; the sheets drawn on the fold
/// ground (the sheet pass handed the folds' ground).
#[test]
fn the_sheets_stand_on_their_ground_beside_the_folds() {
    let m = flank_map(96.0, |_, y| if (4..=19).contains(&y) { zone::FOLD_BELT } else { zone::FOREARC });
    let sea = vec![false; m.gw * m.gh];
    let ground = flank::sheet_ground(&m.inputs(true), &sea, None).0;
    let off = build_structure(&sheet_inputs(&m, false));
    assert!(off.sheet_m.is_empty() && off.sheet_axes.is_empty() && off.sheet_ground.is_empty(), "nothing of step 5b off");
    let mut bare = flank_map(96.0, |_, y| if (4..=19).contains(&y) { zone::FOLD_BELT } else { zone::FOREARC });
    bare.btype.iter_mut().for_each(|b| *b = 0);
    let nomargin = build_structure(&sheet_inputs(&bare, true));
    assert!(nomargin.sheet_axes.is_empty() && nomargin.sheet_m.iter().all(|&v| v == 0.0), "no margin, no sheet");
    assert!(off.field.iter().zip(&nomargin.field).all(|(a, b)| a.to_bits() == b.to_bits()), "off reads no margin");
    let on = build_structure(&sheet_inputs(&m, true));
    assert_eq!(on.sheet_ground, ground);
    assert!(on.fold_m.iter().zip(&off.fold_m).all(|(a, b)| a.to_bits() == b.to_bits()) && on.axes == off.axes, "the folds are their own");
    assert!(!off.axes.is_empty(), "the near side's fold belt carries folds");
    let sheets = on.sheet_axes.last().map_or(0, |a| a.fold + 1);
    assert!(sheets >= 5, "{sheets} sheets");
    assert!(on.sheet_m.iter().zip(&ground).all(|(&v, &g)| v == 0.0 || g), "S9: only on their ground");
    // CB-C2 (b): no sheet over 0.8 of its envelope; the ground's highest envelope is 937.5 m (row 67), so the cap there
    // is 750 m, and the tallest crest stands over half of it.
    assert!(on.sheet_m.iter().zip(&m.env).all(|(&v, &e)| v <= 0.8 * e.max(0.0) + 1e-3), "CB-C2 (b)");
    assert!(on.sheet_m.iter().any(|&v| v > 375.0), "crests: {:?}", on.sheet_m.iter().fold(0f32, |a, &b| a.max(b)));
    for i in 0..m.gw * m.gh {
        let (a, b) = (m.m(on.field[i]), m.m(off.field[i]));
        assert!(a >= m.m(m.field[i]) - 1e-3, "nothing lowered at {i}");
        if !ground[i] && on.field[i].to_bits() != off.field[i].to_bits() {
            // Off the sheet ground only step 7's fill may move a cell: it stands over its ridge with the sheets on.
            let ridge = f64::from(on.fold_m[i].max(on.sheet_m[i]));
            assert!(a > m.m(m.field[i]) + ridge, "cell {i} moved off the sheet ground without a fill: {b} to {a}");
        }
    }
}

/// Protects: S8, the forelimb: on the sheet field, over cells over 1 m, the mean fall down the envelope's slope where
/// the sheet falls that way (the forelimb) is at least 1.25 times the mean rise where it rises (the backlimb), the
/// specification's bar (prototype 1.41-1.55, the symmetric lens 0.91-0.97). Here `E` falls along +y on the far side, so
/// the fall direction is +y. MUTATIONS: `FORELIMB_SHARE` 0.35 to 0.5; the front side read from the smoothed envelope's
/// rise instead of its fall.
#[test]
fn a_sheets_forelimb_is_the_steeper() {
    let m = flank_map(96.0, |_, _| zone::FOREARC);
    let on = build_structure(&sheet_inputs(&m, true));
    let (gw, gh) = (m.gw, m.gh);
    let (mut fall, mut rise, mut nf, mut nr) = (0.0, 0.0, 0usize, 0usize);
    for y in 1..gh - 1 {
        for x in 0..gw {
            let i = y * gw + x;
            if on.sheet_m[i] <= 1.0 {
                continue;
            }
            let d = 0.5 * (f64::from(on.sheet_m[i + gw]) - f64::from(on.sheet_m[i - gw]));
            if d < 0.0 {
                fall -= d;
                nf += 1;
            } else if d > 0.0 {
                rise += d;
                nr += 1;
            }
        }
    }
    let ratio = (fall / nf as f64) / (rise / nr as f64);
    assert!((1.25..2.5).contains(&ratio), "forelimb over backlimb {ratio} ({nf} and {nr} cells)");
}

/// Protects: S5, the sheets' lengths: a sheet is a fold scaled [`SHEET_K`] times in plan. Drawn by the sheet pass's
/// scale, a lattice square's chain lengths are exactly twice the fold pass's (salt held equal), and the first link's
/// length reads the specification's numbers, stated here: median 40.4 km, 90th percentile 122 km (within 8 %), never
/// under 12 or over 400 km. MUTATIONS: the length scaling dropped (`len_k` read as 1); `LEN_P90_KM` left unscaled.
#[test]
fn a_sheet_is_a_fold_scaled_twice_in_plan() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let (gwp, ghp, cp) = (m.gw / 2, m.gh / 2, 2.0 * CELL);
    let inp = m.inputs(true);
    let lam = vec![12.0; gwp * ghp];
    let folds = candidates(&inp, &lam, gwp, ghp, cp, &FOLD_PASS);
    let sheets = candidates(&inp, &lam, gwp, ghp, cp, &Pass { salt: CANDIDATE_SALT, len_k: SHEET_K, front: None, verge: false });
    assert_eq!(folds.len(), sheets.len());
    let at = |v: &[Candidate]| {
        let mut v: Vec<(u64, u64, [f64; MOST], f64)> = v.iter().map(|c| (c.x.to_bits(), c.y.to_bits(), c.knot, c.want)).collect();
        v.sort_by_key(|a| (a.0, a.1));
        v
    };
    for (f, s) in at(&folds).iter().zip(at(&sheets)) {
        assert_eq!((f.0, f.1), (s.0, s.1));
        for q in 0..MOST {
            let (a, b) = (f.2[q] - if q > 0 { f.2[q - 1] } else { 0.0 }, s.2[q] - if q > 0 { s.2[q - 1] } else { 0.0 });
            assert!((b / (2.0 * a) - 1.0).abs() < 1e-9, "link {q}: {a} and {b}");
        }
        assert!((s.3 - (2.0 * f.3).min(400.0)).abs() < 1e-9, "the chain: {} and {}", f.3, s.3);
    }
    let own = candidates(&inp, &lam, gwp, ghp, cp, &Pass { salt: SHEET_CANDIDATE_SALT, len_k: SHEET_K, front: None, verge: false });
    let mut first: Vec<f64> = own.iter().map(|c| c.knot[0]).collect();
    first.sort_by(f64::total_cmp);
    let q = |p: f64| first[(p * (first.len() - 1) as f64) as usize];
    assert!((q(0.5) / 40.4 - 1.0).abs() < 0.08 && (q(0.9) / 122.0 - 1.0).abs() < 0.08, "lengths {} / {}", q(0.5), q(0.9));
    assert!(first[0] >= 12.0 - 1e-9 && first[first.len() - 1] <= 400.0 + 1e-9);
    assert!(own.iter().zip(&sheets).any(|(a, b)| a.x != b.x), "the sheets draw with their own salt");
}

/// [`flank_map`]'s far side on cells `k` times narrower (an 800 km map's at `k` 4), 150 km along the margin: the margin
/// on row `3 k`, `E` rising to 2 000 m at row `16 k` and falling to 0 over `96 k` rows, the toe band at 5 m over `4 k`
/// more; all forearc and land. Sheets there are many cells wide, as on the 800 and 1 600 km maps.
fn fine_flank(k: usize) -> Map {
    let (gw, gh) = (96 * k, 140 * k);
    let kf = k as f64;
    let mut m = Map::new(gw, gh, CELL / kf, |_, y| {
        let yf = y as f64 / kf;
        let e = if yf <= 3.0 {
            0.0
        } else if yf <= 16.0 {
            2000.0 * (yf - 3.0) / 13.0
        } else {
            (2000.0 * (1.0 - (yf - 16.0) / 96.0)).max(0.0)
        };
        let e = if e <= 0.0 && yf > 16.0 && yf < 16.0 + 96.0 + 4.0 { 5.0 } else { e };
        (50.0 + e, e as f32, zone::FOREARC)
    });
    for x in 0..gw {
        m.btype[3 * k * gw + x] = crate::btype::COLLISION;
    }
    m
}

/// Protects: S8's reach (study section 11.10, S8: "reach 1.3 half-widths"): a sheet's lens runs `2 (1 - FORELIMB_SHARE)`
/// = 1.3 of its half-width behind its axis, so the stamping window must reach that far or the backlimb ends in a step.
/// A cos² lens falls to nothing at its own edge, so on the sheet ground (S9's clip not read) no backlimb cell beside a
/// cell no lens reaches stands over 3 % of the tallest sheet (a judgement: the last cell inside a lens of 10 cells'
/// half-width stands at most sin²(π/2 · 1/13) = 1.5 % of its crest). Read at an 800 km map's cells, where a sheet's
/// half-width is many cells: at a 3 200 km map's the window's one spare cell covers the 0.3 half-width beyond it (a lens
/// of under 3.3 cells), so the reach cannot be seen there. The fall is along +y, so a backlimb rises toward +y.
/// MUTATIONS: the reach as 1 (`let reach = if pass.front.is_some() { kf.max(kb) } else { 1.0 };` as `let reach =
/// 1.0;`).
#[test]
fn a_sheets_lens_is_drawn_out_to_its_edge() {
    let m = fine_flank(4);
    let on = build_structure(&sheet_inputs(&m, true));
    let (gw, gh) = (m.gw, m.gh);
    let g = &on.sheet_ground;
    let top = on.sheet_m.iter().fold(0f32, |a, &b| a.max(b));
    let mut step = 0f32;
    for y in 1..gh - 1 {
        for x in 0..gw {
            let i = y * gw + x;
            let v = on.sheet_m[i];
            if g[i] && g[i - gw] && v > 0.0 && on.sheet_m[i - gw] == 0.0 && on.sheet_m[i + gw] >= v {
                step = step.max(v);
            }
        }
    }
    println!("S8: the tallest sheet {top:.1} m; the highest backlimb cell beside a cell no lens reaches {step:.2} m");
    assert!(top > 100.0, "sheets stand: {top} m");
    assert!(step < 0.03 * top, "a backlimb is cut off at {step:.2} m (the tallest sheet {top:.1} m)");
}

/// Protects: S9's join (study section 11.10, S9; step 7: "the higher of the two stands first"): where a fold and a sheet
/// overlap, stage 5 stands the higher of the two over stage 3's filled surface, not their sum. On the bare flank of
/// [`the_sheet_ground_is_the_outer_half_of_a_wide_bare_flank`] (a fold belt on the far side's rows 21-66, sheet ground
/// from row 67), the folds' lenses reach over the sheets' first rows: over that overlap at least one cell stands exactly
/// the higher ridge over the folds-off surface (step 7's fill may raise others; measured 2026-12-20: 19 of 19 exact),
/// and none under it. MUTATIONS: the sum
/// (`fold_m[i].max(sheet_m[i])` as `fold_m[i] + sheet_m[i]`).
#[test]
fn where_a_fold_and_a_sheet_overlap_the_higher_stands() {
    let m = flank_map(96.0, |_, y| if (21..=66).contains(&y) { zone::FOLD_BELT } else { zone::FOREARC });
    let off = build_structure(&m.inputs(false));
    let on = build_structure(&sheet_inputs(&m, true));
    let both: Vec<usize> = (0..m.gw * m.gh).filter(|&i| on.fold_m[i] > 1.0 && on.sheet_m[i] > 1.0).collect();
    let rise = |i: usize| m.m(on.field[i]) - m.m(off.field[i]);
    let high = |i: usize| f64::from(on.fold_m[i].max(on.sheet_m[i]));
    let exact = both.iter().filter(|&&i| (rise(i) - high(i)).abs() < 0.01).count();
    let under = both.iter().filter(|&&i| rise(i) < high(i) - 0.01).count();
    println!("S9: {} cells under both a fold and a sheet, {exact} of them stand exactly the higher, {under} under it", both.len());
    assert!(!both.is_empty(), "the folds reach over the sheets' ground");
    assert!(exact > 0, "no overlap cell stands the higher of the two ({} cells)", both.len());
    assert_eq!(under, 0, "a ridge stands under the higher of the two");
}

/// A world map (`world` true, 192 x 96 cells of a 3 200 km map) whose collision margin runs slanted, from column
/// `shift + 4` on row 0 to `shift + 51` on the last row (half a column a row), never across the seam, with
/// [`flank_map`]'s profile laid along +x from it: `E` rising over 13 columns to 2 000 m, falling to 0 over 96 and a toe
/// band at 5 m over 4 more, wrapping across the seam where `shift` puts it there; all forearc and land.
fn world_flank(shift: usize) -> Map {
    let (gw, gh) = (192usize, 96usize);
    let margin = |y: usize| shift + 4 + y / 2;
    let mut m = Map::new(gw, gh, CELL, |x, y| {
        let u = ((x + gw - margin(y)) % gw) as f64;
        let e = if u <= 13.0 { 2000.0 * u / 13.0 } else { (2000.0 * (1.0 - (u - 13.0) / 96.0)).max(0.0) };
        let e = if e <= 0.0 && u > 13.0 && u < 13.0 + 96.0 + 4.0 { 5.0 } else { e };
        (50.0 + e, e as f32, zone::FOREARC)
    });
    for y in 0..gh {
        m.btype[y * gw + margin(y)] = crate::btype::COLLISION;
    }
    m
}

/// Protects: S1's world wrap (study section 11.10, S1: "KD tree in cells, east-west wrap on a world"): on a world map a
/// belt cell takes its nearest margin cell across the seam where that is nearer. [`world_flank`]'s flank placed clear of
/// the seam (`shift` 0) and moved 120 columns east, so the far side runs across the seam: the sheet ground moves with it,
/// cell for cell, and lies across the seam (measured 2026-12-20: 1 859 cells, all of them). With no wrap a cell across
/// the seam reads a different, farther margin cell (the margin is slanted, so no straight-ahead cell stands in for it),
/// and the moved ground differs. MUTATIONS: the margin's images across the seam dropped (`let images = if inp.world { &images[..] } else { &images[1..2] };` as
/// `let images = &images[1..2];`).
#[test]
fn a_world_maps_flank_reads_its_margin_across_the_seam() {
    let gw = 192usize;
    let ground = |shift: usize| {
        let m = world_flank(shift);
        let sea = vec![false; m.gw * m.gh];
        flank::sheet_ground(&StructureInputs { world: true, ..m.inputs(true) }, &sea, None).0
    };
    let (home, moved) = (ground(0), ground(120));
    let count = home.iter().filter(|&&b| b).count();
    let across = (0..moved.len()).filter(|&i| moved[i] && i % gw < 100).count();
    println!("S1 on a world map: {count} cells of sheet ground, {across} of them across the seam once moved");
    assert!(count > 1000 && across > 0, "sheet ground {count} cells, {across} across the seam");
    let rolled: Vec<bool> = (0..moved.len()).map(|i| home[(i / gw) * gw + (i % gw + gw - 120) % gw]).collect();
    let differ = (0..moved.len()).filter(|&i| moved[i] != rolled[i]).count();
    assert_eq!(differ, 0, "the moved flank's ground is not the home flank's moved: {differ} cells differ");
}

/// The same ramp as [`Map::ramp`] on an 800 km map's cells (0.39 km, where bar G3 reads: at 1.56 km a fold is two or
/// three cells wide and its limbs are not resolved) at another place on the planet (`x0_km`, `y0_km`).
fn ramp_at(x0_km: f64, y0_km: f64) -> Map {
    let c = 800.0 / 2048.0;
    let mut m = Map::ramp(c, zone::FOLD_BELT);
    m.frame = PlanetFrame { x0_km, y0_km, cell_km: c };
    m
}

/// The forelimb ratio of a fold field on the ramp (whose `E` falls toward -y, row 0): the mean fall toward the foreland
/// where the field falls that way over the mean where it rises, on cells over 1 m whose column `keep` takes.
fn ramp_forelimb(m: &Map, f: &[f32], keep: impl Fn(usize) -> bool) -> (f64, usize) {
    let (gw, gh) = (m.gw, m.gh);
    let (mut fall, mut rise, mut nf, mut nr) = (0.0, 0.0, 0usize, 0usize);
    for y in 1..gh - 1 {
        for x in 0..gw {
            let i = y * gw + x;
            if f[i] <= 1.0 || !keep(i) {
                continue;
            }
            // Toward -y: positive where the field is lower on the foreland side.
            let d = 0.5 * (f64::from(f[i + gw]) - f64::from(f[i - gw]));
            if d > 0.0 {
                fall += d;
                nf += 1;
            } else if d < 0.0 {
                rise -= d;
                nr += 1;
            }
        }
    }
    ((fall / nf.max(1) as f64) / (rise / nr.max(1) as f64), nf + nr)
}

/// Protects: CB-7's G-R1, vergence by detachment (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11; Dahlen 1990 p. 95):
/// with the rock switch, a fold over a shale or basement column verges toward the foreland (its forelimb at least 1.2
/// times its backlimb's slope) and one over salt stands symmetric (0.85-1.15); off, every fold is round 4's symmetric
/// lens. Read on the ramp on an 800 km map's cells at a place where the planet's columns hold both (found by a fixed
/// scan of seed 12 345's planet), cells grouped by their own column. MUTATION: the salt share 0.5 to 0.35 in `forelimb_share` (bar G3's
/// mutant: salt verges too).
#[test]
fn a_fold_verges_by_what_it_is_detached_on() {
    let salt_at = |m: &Map, i: usize| {
        let (xk, yk) = m.frame.km(i % m.gw, i / m.gw);
        column_at(xk, yk, SEED).detachment == Detachment::Salt
    };
    let m = (0..400)
        .map(|k| ramp_at(1_000.0 + 97.0 * k as f64, 2_000.0 + 53.0 * (k % 37) as f64))
        .find(|m| {
            let s = (0..m.gw * m.gh).filter(|&i| salt_at(m, i)).count() as f64 / (m.gw * m.gh) as f64;
            (0.35..0.65).contains(&s)
        })
        .expect("a place with salt and shale columns");
    let on = build_structure(&StructureInputs { rock: true, ..m.inputs(true) });
    let off = build_structure(&m.inputs(true));
    let (salt_on, n1) = ramp_forelimb(&m, &on.fold_m, |i| salt_at(&m, i));
    let (rest_on, n2) = ramp_forelimb(&m, &on.fold_m, |i| !salt_at(&m, i));
    let (all_off, _) = ramp_forelimb(&m, &off.fold_m, |_| true);
    println!("CB-7 G-R1: forelimb ratio salt {salt_on:.3} ({n1} cells), shale or basement {rest_on:.3} ({n2}), switch off {all_off:.3}");
    assert!(n1 > 300 && n2 > 300, "both groups read: {n1}, {n2}");
    assert!(rest_on >= 1.2, "a shale or basement fold verges: {rest_on}");
    assert!((0.85..=1.15).contains(&salt_on), "a salt fold is symmetric: {salt_on}");
    assert!((0.85..=1.15).contains(&all_off), "off, round 4's symmetric lens: {all_off}");
}

/// Protects: CB-7's G-R2 exports and G-R9's member. With the rock switch, `lens_share` is each fold cell's share of its
/// own lens's peak (in 0..1, 1 near every crest, 0 off every fold), `fill_m` step 7's fill (never negative, and over 1
/// m somewhere on the ramp's synclines), and the folds stand `MEMBER_K` times as far apart (1.15-1.45 times the
/// switch-off spacing, one map's draw); off, all three exports are empty. MUTATIONS: the member not scaled in the folds'
/// cover (`member_k(inp)` read as 1 in `fold_ground`); the share read off the cell's own lens instead of the winning
/// one (`peak[win[i]]` as `peak[0]`).
#[test]
fn the_structure_exports_its_lens_share_and_fill_and_widens_with_the_member() {
    let m = Map::ramp(CELL, zone::FOLD_BELT);
    let off = build_structure(&m.inputs(true));
    assert!(off.lens_share.is_empty() && off.fill_m.is_empty() && off.prism.is_empty(), "nothing exported off");
    let on = build_structure(&StructureInputs { rock: true, ..m.inputs(true) });
    let n = m.gw * m.gh;
    assert_eq!((on.lens_share.len(), on.fill_m.len()), (n, n));
    assert!(on.lens_share.iter().all(|&s| (0.0..=1.0).contains(&s)), "a share");
    assert!((0..n).all(|i| (on.fold_m[i] > 0.0) == (on.lens_share[i] > 0.0)), "a share exactly where a fold stands");
    // Each fold's crest reads near 1: the highest share under each axis's cells.
    let folds = on.axes.last().map_or(0, |a| a.fold as usize + 1);
    let mut best = vec![0f32; folds];
    for a in &on.axes {
        let (x, y) = cell_of(&m, a);
        let i = y.min(m.gh - 1) * m.gw + x.min(m.gw - 1);
        best[a.fold as usize] = best[a.fold as usize].max(on.lens_share[i]);
    }
    let near = best.iter().filter(|&&b| b > 0.9).count();
    assert!(near as f64 >= 0.8 * folds as f64, "{near} of {folds} crests read over 0.9 of their own peak");
    assert!(on.fill_m.iter().all(|&f| f >= 0.0) && on.fill_m.iter().any(|&f| f > 1.0), "step 7's fill");
    let ratio = across_spacing(&on.axes) / across_spacing(&off.axes);
    assert!((1.15..=1.45).contains(&ratio), "the folds widen with the member: {ratio}");
}

/// Protects: CB-7's G-R6, the prism and the forearc's sheets by trench sediment, on step 5b's hand-worked flank (divide
/// at row 20, half-width 146.875 km, the outer half from row 67 to the toe at row 111): at full sediment (`r` 1) the
/// prism is that outer half and the sheet ground is S3's; at `r` 0.5 both start at 0.75 of the half-width (110.2 km,
/// row 91); at `r` 0, or with no subduction margin (`r` NaN), the forearc carries neither. A 99 km flank, under the
/// sheets' W0, still takes a prism. MUTATIONS: `PRISM_SHARE` 0.5 to 1.0; the forearc's sheet ground not cut
/// (`out[i] &= outer` dropped); NaN read as full sediment.
#[test]
fn a_forearc_takes_its_prism_by_its_trench_sediment() {
    let rows = |g: &[bool], m: &Map| -> Vec<usize> { (0..m.gh).filter(|&y| g[y * m.gw]).collect() };
    let wide = flank_map(96.0, |_, _| zone::FOREARC);
    let sea = vec![false; wide.gw * wide.gh];
    let inp = wide.inputs(true);
    let at = |r: f64| flank::sheet_ground(&inp, &sea, Some(&vec![r; wide.gw * wide.gh]));
    // The far side (past the divide, row 20); the near side, facing the margin, takes its own outer share too.
    let far = |g: &[bool]| rows(g, &wide).into_iter().filter(|&y| y > 20).collect::<Vec<_>>();
    let (g1, p1) = at(1.0);
    assert_eq!(far(&p1), (67..=111).collect::<Vec<_>>(), "full sediment: the outer half");
    assert_eq!(rows(&g1, &wide), (67..=111).collect::<Vec<_>>(), "and the sheets' ground is S3's");
    assert!(rows(&p1, &wide).iter().any(|&y| y < 20), "the near side's outer half is prism too (no W0 for the prism)");
    let (g5, p5) = at(0.5);
    assert_eq!(far(&p5), (91..=111).collect::<Vec<_>>(), "half the sediment: the outer quarter");
    assert_eq!(rows(&g5, &wide), (91..=111).collect::<Vec<_>>(), "the sheets cut to it");
    for r in [0.0, f64::NAN] {
        let (g, p) = at(r);
        assert!(g.iter().chain(&p).all(|&b| !b), "no sediment ({r}): neither");
    }
    let narrow = flank_map(64.0, |_, _| zone::FOREARC);
    let (g, p) = flank::sheet_ground(&narrow.inputs(true), &sea, Some(&vec![1.0; narrow.gw * narrow.gh]));
    assert!(g.iter().all(|&b| !b) && p.iter().any(|&b| b), "a narrow forearc: a prism, no sheets");
    // Off the forearc the sediment changes nothing.
    let fold = flank_map(96.0, |_, _| zone::FOLD_BELT);
    let fi = fold.inputs(true);
    assert_eq!(flank::sheet_ground(&fi, &sea, Some(&vec![0.0; fold.gw * fold.gh])).0, flank::sheet_ground(&fi, &sea, None).0);
}

/// Protects: G-R6's `r` is its nearest subduction margin's: every cell reads `prism_share_of(trench_km)` at the
/// nearest `SUBDUCTION_OC` cell's planet km, and NaN where the map has none (no value is not a plausible one).
/// MUTATION: the cell's own trench read (`inp.frame.km(j % gw, ..)` with the cell's own index).
#[test]
fn a_cells_sediment_is_its_nearest_margins() {
    let mut m = flank_map(96.0, |_, _| zone::FOREARC);
    assert!(prism_r(&m.inputs(true)).iter().all(|r| r.is_nan()), "no subduction margin: no value");
    let gw = m.gw;
    for x in 0..gw {
        m.btype[3 * gw + x] = crate::btype::SUBDUCTION_OC;
    }
    let r = prism_r(&m.inputs(true));
    for i in [10 * gw + 5, 80 * gw + 100, 130 * gw + 191] {
        let (xk, yk) = m.frame.km(i % gw, 3);
        let want = crate::geology::beds::prism_share_of(crate::geology::beds::trench_km(xk, yk, SEED));
        assert_eq!(r[i], want, "cell {i} reads the margin cell straight across");
    }
}
