//! **CB-6: a causal belt's structure, stage 5 of the causal pipeline** (owner Rulings KK, KS (a) and (b), KX and KZ;
//! `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, round 4, the build specification; prototype
//! `cartalith-native/docs/evidence/causal-belts-cb6-folded-2026-12-19/`, `k6.py` arm `new+wide+wob=15+stiff=40` over
//! `../causal-belts-cb6-shapes-2026-12-15/folds.py` and `../causal-belts-cb6-flanks-2026-12-19/cb6f.py`).
//!
//! **What.** Over stage 3's joined field (`S3`, [`super::join_envelope`]), in the order the specification sets:
//! 1. (in the engine) the envelope `E` carries no BR-3 fold field under the causal switch;
//! 2. stage 3's own basins are filled with sediment ([`fill_own`] at [`FILL_GRADE_AXIAL`] to [`FILL_GRADE_FAN`]);
//! 3. the ground that carries folds ([`FOLDED`]) or thrust sheets of the basement ([`SHEETS`]) is chosen;
//! 4. each cell gets a spacing ([`WIDE_K`] times BR-3's wavelength) and a strike (across the fall of `E`, turned by a
//!    smooth random angle, [`WOBBLE_DEG`]);
//! 5. whalebacks are placed once, longest first, on a grid of their own ([`PLACE_KM`]) from candidates on a lattice in
//!    planet km ([`LATTICE_KM`]); each is traced along the strike and stops where it meets a neighbour;
//! 6. each is drawn as a lens (`cos^2` across, a nose along) with dips at its chain's links;
//!
//!    5b. with the sheets' switch on ([`StructureInputs::sheets`], `tect.belt_sheets`), thrust sheets on the outer half of
//!    every bare flank wider than [`SHEET_W0_KM`] (section 11.10, "Thrust sheets on wide bare flanks: the build
//!    specification", rows S1-S9; Ruling LA (e), (o) and (p)): the flanks as CB-R2's reader draws them
//!    ([`flank::sheet_ground`], S1-S3), then a second pass of the same placing at the sheets' spacing and length
//!    ([`SHEET_K`]), its own draws ([`SHEET_CANDIDATE_SALT`]), each sheet's forelimb steep ([`FRONT_KM`],
//!    [`super::FORELIMB_SHARE`]), clipped to its ground; with the folds, the higher wins;
//! 7. the synclines between them are filled with sediment ([`SYNCLINE_GRADE`]).
//! No river is placed or pinned (Ruling KS (b): the rivers form, and CB-8 carves them).
//!
//! **Why.** Ruling KS (a): folds first, with sediment-floored synclines, then the rivers that form; round 4 is the
//! design whose folded flanks pass CB-R2 by Hovius under Ruling KX (every one but a front across the strike, which
//! Ruling KZ takes out). BR-3's fold field drew trains parallel to the margin's distance contour, which read as contour
//! lines (Ruling KS (d)) and as a washboard on the front tier's forearcs; whalebacks along the fall-line strike, each
//! its own object, replace it under the switch.
//!
//! **The prototype's one fault, not ported** (found 2026-12-20, this lane's evidence README section 2): `folds._place`
//! and `k6._place2` number each fold's axis points `T = 1 - (e + 0.5) / n` in storage order (middle, forward half,
//! backward half), so the forward half runs from the middle at `T` near 1 to its tip at about one half. Drawn, every
//! fold has a dip just past its middle and a blunt full-height end where it should plunge. The specification's text
//! ("height times the nose `sin(pi t)^0.7` along the axis") is the design; [`place`] numbers the points from one tip to
//! the other.
//!
//! **Units.** Everything is in kilometres and metres: grades in m/km, spacings and lengths in km, the lattices in planet
//! km ([`PlanetFrame`]). Heights are read from and written to the field through `c0` (the coast's level in field units)
//! and `per_m` (field units per metre), [`super::join_envelope`]'s own scale.
//!
//! **Must never:** read a river; stand a fold where `E` is at most [`E_TOE_M`], on a forearc, a trench, a foreland basin
//! or a plateau, or under the sea; be placed again on a finer grid (the axes are lines in km, [`Structure::axes`]); lower
//! any cell (both fills and the folds only raise, so no syncline is dug below `S3`); move a cell across the coast (the
//! sea is never raised); change a cell outside fold ground and the basins its fills take (bar CB-C3); or run on the
//! parity path (the engine reaches it only under `tect.belt_causal`). A thrust sheet (step 5b) must never read a river,
//! stand on fold ground ([`FOLDED`], [`SHEETS`]), on a folded flank, where `E` is at most [`E_TOE_M`] or on the sea,
//! change a cell outside its ground and the basins step 7's fill takes, or be placed again on a finer grid (a finer tile
//! draws [`Structure::sheet_axes`] and [`Structure::sheet_ground`], and never re-runs S1-S3).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use cartalith_jsmath::{js_atan2, js_cos, js_exp, js_hypot, js_log, js_pow, js_sin, smoothstep};
use rayon::prelude::*;

use super::{zone, FOLD_HEIGHT_SHARE, FOLD_PER_COMPETENT, FOLD_RELIEF_PER_KM, FORELIMB_SHARE, SALT_SPACING_K};
use crate::foreland::{column_at, factors_at, Detachment};
use crate::planet_window::PlanetFrame;

// ---- Step 2 and 7: sediment fills (study section 11.10 rows 2 and 7; run 3's numbers, unchanged) ----

/// The belt's toe, metres of `E`: no fold stands where the envelope is this low or lower (round 4's `p1.E_TOE_M`, a
/// judgement of CB-5's first prototype; it also bounds the ground CB-R2 and the erosion stand-in read).
pub const E_TOE_M: f64 = 10.0;
/// Stage 3's fill grade along a basin's axis, m/km: the middle Po's bed is 0.11-0.28 m/km (study section 11.10 row 2,
/// run 3's `stage3_drain.AXIAL_M_KM`).
pub const FILL_GRADE_AXIAL: f64 = 0.2;
/// Stage 3's fill grade where `E` reaches [`FILL_FAN_E_M`], m/km: gravel fans fall 1-2 m/km over 10-40 km (Dingle et
/// al. 2020; run 3's `FAN_M_KM`).
pub const FILL_GRADE_FAN: f64 = 1.5;
/// The envelope height, metres, at which stage 3's fill grade reaches [`FILL_GRADE_FAN`] (a smoothstep from 0; run 3's
/// judgement).
pub const FILL_FAN_E_M: f64 = 200.0;
/// The fill grade outside every belt zone, m/km: a token fall, so a fill adds no hill of its own there (run 3's
/// `LOWLAND_M_KM`, a judgement).
pub const FILL_GRADE_LOWLAND: f64 = 0.02;
/// The grade's spread by the wander noise, as factors at the noise's 0 and 1, so a filled plain drains along wandering
/// lines and not straight down a ruled surface (run 3's `0.4 + 1.2 n`, a judgement).
pub const FILL_NOISE: (f64, f64) = (0.4, 1.6);
/// A basin is the belt's to fill when more than this share of its cells lie in a belt zone (any zone but none, the
/// foreland basin included); a belt can seal a whole continent's interior, and that keeps its own lakes (run 3's
/// `OWN_SHARE`, a judgement).
pub const OWN_SHARE: f64 = 0.5;
/// The syncline fill's grade inside the zones, m/km: the Kosi megafan runs 0.8 to 0.06 m/km (study section 11.10 row 7;
/// run 3's `trunks.SYNCLINE_M_KM`).
pub const SYNCLINE_GRADE: f64 = 0.5;
/// The smallest raise a fill counts as filling, metres (run 3's `1e-6`): under it a cell is the ground it was.
const FILL_EPS_M: f64 = 1e-6;
/// The wander noise's wavelength, km, before each wave's own factor ([`WANDER_SPREAD`]): about two whaleback lengths
/// (CB-5's first prototype, `cb5_proto.WANDER_KM`, a judgement).
pub const WANDER_KM: f64 = 25.0;
/// The spread of each wave's wavelength, as factors of [`WANDER_KM`] (`cb5_proto.wander_noise`, a judgement).
pub const WANDER_SPREAD: (f64, f64) = (0.8, 1.25);
/// The wander noise's salt (the prototype's `seed ^ 0x51`). An arbitrary constant.
const WANDER_SALT: u64 = 0x51;

// ---- Step 3: where ridges stand (row 3) ----

/// Zones whose cover folds (`belt::zone`): the fold belt, the internal zone and the retro wedge. A forearc, a trench, a
/// foreland basin and a plateau carry no fold train (structure; study section 11.10 row 3): no folds on the forearc is
/// what ends the front tier's washboard (Ruling KR (b)).
pub const FOLDED: [u8; 3] = [zone::FOLD_BELT, zone::INTERNAL, zone::RETRO];
/// Zones whose ridges are thrust sheets of the basement: the basement arches and the crystalline core (row 3, a
/// judgement: "helps 4242 only"), drawn [`SHEET_K`] times as far apart. Every [`FOLDED`] cell whose column has no cover
/// to slide on ([`Detachment::Basement`]) carries sheets too.
pub const SHEETS: [u8; 2] = [zone::BASEMENT_ARCHES, zone::CORE];

// ---- Step 4: spacing and strike (row 4) ----

/// Round 3's widening of the spacing, kept by round 4: BR-3's wavelength (27 times the competent member, Currie et al.
/// 1962) times this brought the prototype's 7.8-10.9 km into the real 10.9-14.1 km (round 3's README). The amplitude's
/// cap does not grow with it ([`build_structure`] reads the wavelength before it).
pub const WIDE_K: f64 = 1.3;
/// Thrust sheets of the basement stand this many times farther apart than folds of the cover: a judgement bounded by
/// the crystalline belts' measured spacing, 75th percentile 14-17 km (study section 11.10 row 4).
pub const SHEET_K: f64 = 2.0;
/// The spread of a whaleback's own spacing about its cell's, a standard deviation as a share: 14 +- 3 km in Fars
/// (search summary, study section 11.10 row 4; the prototype's `o8.SPACING_SD`, 3/14).
pub const SPACING_SD: f64 = 3.0 / 14.0;
/// A whaleback's spacing factor is clipped to this range (row 4; a judgement).
pub const SPACING_CLIP: (f64, f64) = (0.5, 1.6);
/// The sampling rule, cells: no fold stands where its spacing is under this many of the map's cells (study section
/// 11.2), so the planet, at 19.6 km cells, draws none.
pub const MIN_CELLS: f64 = 2.0;
/// The smoothing of `E` before its fall is read for the strike, km (a Gaussian standard deviation; row 4, a judgement).
pub const STRIKE_E_KM: f64 = 8.0;
/// The distance over which the strike is averaged as a direction (double angle), km, a Gaussian standard deviation
/// (row 4, a judgement: 15 and 80 km read like 40, 150 km does not; without it 31337's west had 23-24 outlets, not
/// 12-15).
pub const STRIKE_KM: f64 = 40.0;
/// Where `E` is flat (the core and the plateau) the margin's normal counts as this slope, m/km, so both weigh alike
/// in the average: a wedge's surface slope (row 4, a judgement).
pub const WEDGE_M_KM: f64 = 20.0;
/// The strike's smooth random turn, degrees per standard deviation of its noise ([`WOBBLE_SD`]): round 4's round B
/// (15 degrees kept; 25 read as wormy). A judgement.
pub const WOBBLE_DEG: f64 = 15.0;
/// The turn's noise lattice, km in planet km: about two and a half fold spacings, so a few neighbouring folds turn
/// together (round 4's `k6.WOB_KM`, a judgement; a 120 km strike ran straight across bulges).
pub const WOBBLE_KM: f64 = 30.0;
/// The standard deviation of the turn's noise: unit normal values on a lattice, eased by `s = t^2 (3 - 2t)` between
/// them, keep `E[(1 - s)^2 + s^2] = 1 - 2 E[s] + 2 E[s^2] = 26/35` of their variance in each axis' blend (`E[s] = 1/2`,
/// `E[s^2] = 13/35`), so `(26/35)^2` in two and a standard deviation of 26/35 (0.743). The prototype divided by each map's
/// own (0.727-0.743); the constant draws the same strike on every window (row 4).
pub const WOBBLE_SD: f64 = 26.0 / 35.0;
/// The turn's noise is clipped at this many standard deviations, so the turn is at most 30 degrees and stays inside
/// CB-F2's 35 (row 4).
pub const WOBBLE_CLIP: f64 = 2.0;
/// The turn noise's salt (round 4's `k6.WOB_SALT`). An arbitrary constant.
const WOBBLE_SALT: u64 = 93;

// ---- Step 5: candidates and placing (row 5) ----

/// One candidate whaleback in each square this wide of a lattice in planet km (a judgement: about 45 candidates to the
/// place one median fold takes).
pub const LATTICE_KM: f64 = 2.0;
/// Ridge bodies' median length, km: the study's own DEM measurement of the Zagros (section 5.1, `o8.LEN_MED_KM`).
pub const LEN_MED_KM: f64 = 20.2;
/// Ridge bodies' 90th percentile length, km (the same window, `o8.LEN_P90_KM`).
pub const LEN_P90_KM: f64 = 61.0;
/// The standard normal's 90th percentile, for the lognormal spread that gives [`LEN_P90_KM`].
const Z90: f64 = 1.281_551_565_544_600_5;
/// A whaleback's length is clipped to this, km: one fold wide; Kabir Kuh, about 200 km (search summary; `o8.LEN_KM`).
pub const LEN_KM: (f64, f64) = (6.0, 200.0);
/// The chance that a whaleback is linked by a saddle to the next along strike (row 5, a judgement: 0.5 and 0.85 read
/// like 0.7).
pub const LINK: f64 = 0.7;
/// The most whalebacks in one chain (row 5, a judgement: 0.7^11, 2 %, would go on).
pub const MOST: usize = 12;
/// The longest chain, km: Kabir Kuh (row 5, search summary).
pub const CHAIN_KM: f64 = 200.0;
/// The grid whalebacks are placed on, km (row 5, a judgement: two cells of a 3 200 km map). Placing is greedy, so it
/// runs once per world on this grid and never again on a finer one (placed again from a grid twice as coarse, 17-19 %
/// of the fold cells agreed at 3 200 km). The grid is every `round(PLACE_KM / cell)`-th cell of the map.
pub const PLACE_KM: f64 = 3.125;
/// The step along a fold's axis while it is traced, km (a third of a 3 200 km map's cell).
pub const STEP_KM: f64 = 0.5;
/// Each whaleback turns off the strike by its own normal angle with this standard deviation, degrees (row 5, a
/// judgement).
pub const TURN_DEG: f64 = 6.0;
/// The axis turns toward the local strike over this distance, km, by `STEP_KM / RELAX_KM` of the angle at each step,
/// so a fold is a gently curved whaleback that does not bend in step with its neighbours (round 4's row 5, a
/// judgement from rounds A and B).
pub const RELAX_KM: f64 = 40.0;
/// Closest approach across the strike, as a share of the two spacings' mean: folds placed no closer stand about one
/// spacing apart (0.71-1.26 measured, row 5). Jobard and Lefer 1997 place lines one at a time at a set distance.
pub const PACK: f64 = 0.85;
/// Two folds in line stand this many spacings apart, tip to tip (row 5: the middle of `o8.RELAY`, 0.2-0.8).
pub const TIP_GAP: f64 = 0.45;
/// The shortest whaleback kept, km: one fold wide (row 5).
pub const MIN_KM: f64 = 6.0;
/// And at least this many of its spacings long, after a neighbour cut it short (row 5, a judgement).
pub const ASPECT_MIN: f64 = 1.5;

// ---- Step 6: drawing (row 6, round 4's) ----

/// An anticline's half-width as a share of its spacing, drawn uniformly between these (round 3's, kept by round 4:
/// ridges 4.4-6.1 km wide at the median against real 2.9-7.5 km).
pub const HALF_WIDTH: (f64, f64) = (0.30, 0.45);
/// The nose's exponent along the axis: the height is `sin(pi t)^NOSE` and the width its square root (runs 3 and 4).
pub const NOSE: f64 = 0.7;
/// A chain's saddle at a link, as a share of the crest (row 6, a judgement).
pub const SADDLE: (f64, f64) = (0.35, 0.65);
/// A saddle's Gaussian half-width along the axis, km (row 6, a judgement: about half a fold's width).
pub const SADDLE_KM: f64 = 3.0;
/// A whaleback's height as a share of its amplitude cap: Zagros relief "typically reaches 1000 m" (Mouthereau and
/// Yamato 2011) and runs down to about 500 m (search summary; `o8.HEIGHT`).
pub const HEIGHT: (f64, f64) = (0.5, 1.0);
/// A whaleback shorter than this many spacings is lower in proportion (`o8.FULL_ASPECT`; the study's median aspect is
/// 2.8).
pub const FULL_ASPECT: f64 = 2.5;

/// The candidates' draws' salt (the prototype's 66). An arbitrary constant.
const CANDIDATE_SALT: u64 = 66;
/// Draw rows of one candidate (the prototype's `draws` order): x, y, (an unused draw kept so the rows below keep their
/// place), width, links, spacing, turn, height, then [`MOST`] lengths and [`MOST`] saddles.
/// Row 0: where the candidate lies along x inside its lattice square (a share of [`LATTICE_KM`]).
const DRAW_X: u64 = 0;
/// Row 1: where it lies along y inside its lattice square (a share of [`LATTICE_KM`]).
const DRAW_Y: u64 = 1;
/// Row 3 (row 2 is the unused draw): its half-width, a share of [`HALF_WIDTH`]'s span, times its spacing.
const DRAW_WIDTH: u64 = 3;
/// Row 4: how many whalebacks its chain holds, a geometric count with chance [`LINK`] of each further one.
const DRAW_LINKS: u64 = 4;
/// Row 5: its spacing's draw, read as a standard normal ([`ndtri`]) of [`SPACING_SD`] about the cover's wavelength.
const DRAW_SPACING: u64 = 5;
/// Row 6: its own turn off the strike, read as a standard normal of [`TURN_DEG`] degrees.
const DRAW_TURN: u64 = 6;
/// Row 7: its height, a share of [`HEIGHT`]'s span, as a share of the amplitude cap.
const DRAW_HEIGHT: u64 = 7;
/// Rows 8 to 8 + [`MOST`] - 1: the chain's links' lengths, log-normal about [`LEN_MED_KM`] ([`ndtri`] of the draw).
const DRAW_LENGTHS: u64 = 8;
/// The next [`MOST`] rows: each link's saddle, a share of [`SADDLE`]'s span.
const DRAW_SADDLES: u64 = 8 + MOST as u64;

// ---- Step 5b: thrust sheets on wide bare flanks (study section 11.10, "Thrust sheets on wide bare flanks: the build
// specification", rows S1-S9; Ruling LA (e), (o) and (p)). S1-S3's constants are in [`flank`]. ----

/// S3: W0, the half-width at and over which a bare flank takes sheets, km. A judgement just above the real bare flanks
/// that read (97-107 km), between them and the failing flanks (117 km and more); 31337 `0+` reads 1.16-1.66 at 90-130
/// km; the threshold is post hoc (Fable, study section 11.10).
pub const SHEET_W0_KM: f64 = 110.0;
/// S3: the sheets stand from this share of the half-width off the divide out to the front: the outer half, where a
/// wedge grows at its front (Davis, Suppe and Dahlen 1983). A judgement (the prototype's `in=0.5`).
pub const SHEET_INNER: f64 = 0.5;
/// S6: the sheet candidates' draw salt, apart from the folds' [`CANDIDATE_SALT`] (the prototype's `folds.draws` salt
/// 66 + 20 at draw 0). An arbitrary constant.
const SHEET_CANDIDATE_SALT: u64 = 86;
/// S8: the envelope is smoothed over this before its fall gives each sheet its front side, km, a Gaussian standard
/// deviation (the prototype's `sheets.FRONT_KM`, a judgement: about a sheet's half-width, so a single cell's step does
/// not flip a sheet's vergence).
pub const FRONT_KM: f64 = 10.0;
/// S8: where the smoothed envelope falls by no more than this per cell, metres, a sheet is drawn symmetric (the
/// prototype's `front_dir`: `1e-9`, no fall to read).
const FRONT_FLAT_M: f64 = 1e-9;

/// Everything [`build_structure`] reads. All of it exists once stage 3 has joined.
pub struct StructureInputs<'a> {
    /// The map's width in cells; every per-cell input is `gw * gh` long, row-major ([`build_structure`] panics if not).
    pub gw: usize,
    /// The map's height in cells.
    pub gh: usize,
    /// The map wraps east-west (a world map).
    pub world: bool,
    /// Where the map lies on the planet: every lattice is in planet km, so one place draws the same in every window.
    pub frame: PlanetFrame,
    /// The world's seed: it keys the wander noise, the candidates' draws and the foreland column, each hashed from
    /// planet km so one place reads the same in every window. Never a map-local number.
    pub seed: i32,
    /// Stage 3's field (`S3`), in the field's units ([`super::join_envelope`]'s output).
    pub field: &'a [f32],
    /// The coast's level in the field's units (`belt::ground_field`'s sea): under it a cell is sea.
    pub c0: f64,
    /// Field units per metre: `(1 - c0) / peak_m`, [`super::join_envelope`]'s scale.
    pub per_m: f64,
    /// The envelope `E`, metres per cell, with no fold field in it.
    pub env_m: &'a [f32],
    /// The belt's zones ([`super::Belt::zone`]).
    pub zone: &'a [u8],
    /// The margin's normal per cell ([`super::Belt::normal`]).
    pub normal: &'a [[f32; 2]],
    /// Each cell's margin type (`crate::btype`; the stress stage's `boundary_type`): step 5b's flanks are read against
    /// its collision and ocean-continent cells (S1; an island arc's carries no flank and no sheets). Read only with
    /// [`Self::sheets`] on.
    pub boundary_type: &'a [u8],
    /// Steps 3-7 (`tect.belt_folds` under the causal switch). Off, stage 5 is stage 3's filled surface bit for bit.
    pub folds: bool,
    /// Step 5b, the thrust sheets on wide bare flanks (`tect.belt_sheets`, hidden, §7p, off at the JS parity boundary,
    /// on in the app since CB-9, 2026-12-21). Read only with [`Self::folds`] on; off, stage 5 is CB-6's bit for bit.
    pub sheets: bool,
    /// **CB-7** (`tect.belt_rock`, hidden, §7p, off at the JS parity boundary, on in the app since CB-9 (2026-12-21); study section 11.11, Ruling
    /// LA (r)): the rock drives the structure. Read only with [`Self::folds`] on: the competent member 1.3 times its draw
    /// with the spacing and the cap coupled (G-R9, `foreland::MEMBER_K`), the folds' vergence by their column's detachment
    /// (G-R1), the forearc's sheets only where its trench carries sediment (G-R6), and the exports stage 6 reads (G-R2:
    /// [`Structure::lens_share`], [`Structure::fill_m`], [`Structure::prism`]). Off, stage 5 is the sheets' bit for bit.
    pub rock: bool,
}

/// One point of a whaleback's axis, as placed (step 5). The axes are the folds' record in km: a finer raster draws
/// these lines, never places them again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisPoint {
    /// Planet km, east.
    pub x_km: f64,
    /// Planet km down from the north pole (the map's row axis, rising with the row: [`PlanetFrame::km`]'s y).
    pub y_km: f64,
    /// Share of the whaleback's traced length from one tip, 0..1, rising along the axis.
    pub t: f64,
    /// The whaleback's index in placing order.
    pub fold: u32,
    /// The strike before the turn ([`WOBBLE_DEG`]) at the point's map cell, radians: what bar CB-F2 reads the axis
    /// against.
    pub strike: f32,
}

/// What [`build_structure`] returns.
#[derive(Clone, Debug, Default)]
pub struct Structure {
    /// Stage 5's field in the field's units: stage 3's with its own basins filled, the whalebacks on top and their
    /// synclines filled. A cell none of these raised keeps its `S3` value bit for bit.
    pub field: Vec<f32>,
    /// The whalebacks, metres per cell (never negative; 0 off them). Empty with the folds off.
    pub fold_m: Vec<f32>,
    /// Every whaleback's axis points, in placing order and tip to tip. Empty with the folds off.
    pub axes: Vec<AxisPoint>,
    /// Step 5b's thrust sheets, metres per cell, clipped to [`Self::sheet_ground`] (S9; never negative, 0 off them).
    /// [`Self::fold_m`] stays the folds' alone. Empty with the sheets off.
    pub sheet_m: Vec<f32>,
    /// Every thrust sheet's axis points, in placing order and tip to tip ([`AxisPoint::fold`] numbers the sheets, apart
    /// from the folds'). Empty with the sheets off.
    pub sheet_axes: Vec<AxisPoint>,
    /// S3's sheet ground per cell: a finer tile draws [`Self::sheet_axes`] on this mask (nearest) and never re-runs
    /// S1-S3 (the specification's "Determinism"). Empty with the sheets off.
    pub sheet_ground: Vec<bool>,
    /// CB-7's G-R2: per cell, the ridge (the higher of [`Self::fold_m`] and [`Self::sheet_m`]) as a share of the winning
    /// lens's own peak, 0..1: the lens's drawn value at the cell over the highest it reaches anywhere along its axis, both
    /// in the lens's own shape before each cell's amplitude cap, so a plunging nose reads low and a crest 1. 0 off every
    /// lens (no ridge there). Exported, not re-estimated: the prototype's 25/50 km maximum filter changed with the window
    /// and put half the crests in the fill after float32 rounding. Empty with [`StructureInputs::rock`] off.
    pub lens_share: Vec<f32>,
    /// CB-7's G-R2: step 7's syncline fill, metres per cell (stage 5 over the folded ground, never negative; 0 where the
    /// fill took nothing). Empty with [`StructureInputs::rock`] off.
    pub fill_m: Vec<f32>,
    /// CB-7's G-R6 prism ground: the outer `PRISM_SHARE x r` of a bare forearc flank (zone 7), `r` from its trench's
    /// sediment (`geology::beds::trench_km`). The forearc's sheets stand only here. Empty with [`StructureInputs::rock`]
    /// off.
    pub prism: Vec<bool>,
}

/// **Stage 5** (study section 11.10, round 4, and the thrust sheets' specification). Steps 2-7 and 5b of the module
/// note; see it for the what, why and must-never. With `inp.folds` off only step 2 runs, so the field is stage 3's
/// filled surface; with `inp.sheets` off step 5b does not run, so the field is CB-6's.
///
/// # Panics
/// If a per-cell input's length is not `gw * gh`.
#[must_use]
pub fn build_structure(inp: &StructureInputs) -> Structure {
    let (gw, gh) = (inp.gw, inp.gh);
    let n = gw * gh;
    assert!(
        inp.field.len() == n && inp.env_m.len() == n && inp.zone.len() == n && inp.normal.len() == n && inp.boundary_type.len() == n,
        "build_structure: {} x {} map with fields of {}, {}, {}, {} and {} cells",
        gw,
        gh,
        inp.field.len(),
        inp.env_m.len(),
        inp.zone.len(),
        inp.normal.len(),
        inp.boundary_type.len()
    );
    let c = inp.frame.cell_km;
    let per_m = inp.per_m.max(f64::MIN_POSITIVE);
    // `S3` in metres over the coast; a cell under it is sea, and no step here raises one.
    let s3: Vec<f64> = inp.field.iter().map(|&f| (f64::from(f) - inp.c0) / per_m).collect();
    let sea: Vec<bool> = inp.field.iter().map(|&f| f64::from(f) < inp.c0).collect();
    let e = |i: usize| f64::from(inp.env_m[i]);
    let noise = wander_noise(inp);
    let factor = |i: usize| FILL_NOISE.0 + (FILL_NOISE.1 - FILL_NOISE.0) * noise[i];
    // Step 2: stage 3's own basins, at the axial grade rising to the fan's where `E` is high.
    let grade3: Vec<f64> = (0..n)
        .map(|i| {
            let g = if inp.zone[i] == zone::NONE {
                FILL_GRADE_LOWLAND
            } else {
                FILL_GRADE_AXIAL + (FILL_GRADE_FAN - FILL_GRADE_AXIAL) * smoothstep(0.0, FILL_FAN_E_M, e(i).max(0.0))
            };
            g * factor(i)
        })
        .collect();
    let s3f = fill_own(&s3, &sea, inp.zone, &grade3, gw, gh, inp.world, c);
    if !inp.folds {
        return Structure { field: write_back(inp, &s3, &s3f), ..Structure::default() };
    }
    // Step 3's ground, then step 5b's (S1-S3, only with the sheets' switch on); one strike field for both (S6). CB-7's
    // G-R6: the forearc's trench sediment cuts the sheets' forearc ground and gives the prism its ground (both from S1's
    // flank geometry).
    let ground = fold_ground(inp, &sea);
    let r = inp.rock.then(|| prism_r(inp));
    let (sheet_ground, prism) = if inp.sheets || inp.rock { flank::sheet_ground(inp, &sea, r.as_deref()) } else { (Vec::new(), Vec::new()) };
    let sheet_ground = if inp.sheets { sheet_ground } else { Vec::new() };
    let sheet_lam = sheet_spacing(inp, &sheet_ground);
    let some = |g: &[(f64, f64)]| g.iter().any(|v| !v.1.is_nan());
    let strike = (some(&ground) || some(&sheet_lam)).then(|| strike_field(inp));
    // S8's front side: the sheets', and with CB-7 the folds' too (G-R1).
    let front = (some(&sheet_lam) || (inp.rock && some(&ground))).then(|| front_field(inp));
    // Steps 3-6: the whalebacks. CB-7's G-R1: each fold verges by its column's detachment.
    let fold_pass = if inp.rock { Pass { front: front.as_deref(), verge: true, ..FOLD_PASS } } else { FOLD_PASS };
    let (fold_m, axes, fold_rel) = whalebacks(inp, &sea, &ground, strike.as_ref(), &fold_pass);
    // Step 5b (S4-S9): the thrust sheets, a pass of their own (the folds are not obstacles), clipped to their ground.
    let (sheet_m, sheet_axes, sheet_rel) = if inp.sheets {
        let pass = Pass { salt: SHEET_CANDIDATE_SALT, len_k: SHEET_K, front: front.as_deref().filter(|_| some(&sheet_lam)), verge: false };
        let (mut m, a, rel) = whalebacks(inp, &sea, &sheet_lam, strike.as_ref(), &pass);
        for (v, &on) in m.iter_mut().zip(&sheet_ground) {
            if !on {
                *v = 0.0;
            }
        }
        (m, a, rel)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    // Step 7: the synclines between them, filled; with the sheets (S9) the higher of the two stands first.
    let ridge = |i: usize| if sheet_m.is_empty() { fold_m[i] } else { fold_m[i].max(sheet_m[i]) };
    let folded: Vec<f64> = (0..n).map(|i| s3f[i] + f64::from(ridge(i))).collect();
    let grade7: Vec<f64> =
        (0..n).map(|i| if inp.zone[i] == zone::NONE { FILL_GRADE_LOWLAND } else { SYNCLINE_GRADE } * factor(i)).collect();
    let s5 = fill_own(&folded, &sea, inp.zone, &grade7, gw, gh, inp.world, c);
    // CB-7's G-R2 exports: the winning lens's share of its own peak (the sheet's where it stands higher than the fold, as
    // `ridge` chooses), and step 7's fill.
    let (lens_share, fill_m) = if inp.rock {
        let lens = (0..n).map(|i| if !sheet_m.is_empty() && sheet_m[i] > fold_m[i] { sheet_rel[i] } else { fold_rel[i] }).collect();
        (lens, (0..n).map(|i| (s5[i] - folded[i]).max(0.0) as f32).collect())
    } else {
        (Vec::new(), Vec::new())
    };
    let prism = if inp.rock { prism } else { Vec::new() };
    Structure { field: write_back(inp, &s3, &s5), fold_m, axes, sheet_m, sheet_axes, sheet_ground, lens_share, fill_m, prism }
}

/// The field with every cell `after` raised over `before` (metres) written back in field units; every other cell keeps
/// `inp.field`'s value bit for bit (bar CB-C3). The `a > b` test is what keeps it so: `a >= b` would rewrite unraised
/// cells through f32, f64 metres and f32 again, which gives the same bits for a value equivalent at or above about
/// 1e-8 and at 0 but not for 1e-12 or 1e-30 (the `write_back_all` mutant; a stage-3 field sits at `c0` plus a height,
/// so none lies there).
fn write_back(inp: &StructureInputs, before: &[f64], after: &[f64]) -> Vec<f32> {
    let per_m = inp.per_m.max(f64::MIN_POSITIVE);
    inp.field
        .iter()
        .zip(before.iter().zip(after))
        .map(|(&f, (&b, &a))| if a > b { (inp.c0 + a * per_m) as f32 } else { f })
        .collect()
}

/// **The wander noise per cell, 0..1** (the fills' grade spread, [`FILL_NOISE`]): three plane waves of wavelength
/// [`WANDER_KM`] times a factor in [`WANDER_SPREAD`], in seeded directions and phases, read in planet km, summed and
/// mapped from their bounds (-3..3) to 0..1, so the same planet km reads the same value in every window. The prototype
/// stretched each map's own minimum and maximum to 0..1 (`cb5_proto.wander_noise`), which a window cannot share.
fn wander_noise(inp: &StructureInputs) -> Vec<f64> {
    let waves: Vec<(f64, f64, f64)> = (0..3u64)
        .map(|k| {
            let d = |r: u64| draw(inp.seed, WANDER_SALT, 0, 0, 3 * k + r);
            let a = std::f64::consts::PI * d(0);
            let ph = std::f64::consts::TAU * d(1);
            let kk = std::f64::consts::TAU / (WANDER_KM * (WANDER_SPREAD.0 + (WANDER_SPREAD.1 - WANDER_SPREAD.0) * d(2)));
            (js_cos(a) * kk, js_sin(a) * kk, ph)
        })
        .collect();
    (0..inp.gw * inp.gh)
        .into_par_iter()
        .map(|i| {
            let (xk, yk) = inp.frame.km(i % inp.gw, i / inp.gw);
            let s: f64 = waves.iter().map(|&(kx, ky, ph)| js_cos(kx * xk + ky * yk + ph)).sum();
            (s + 3.0) / 6.0
        })
        .collect()
}

/// **A graded fill of the basins a belt owns** (steps 2 and 7): a priority flood from the sea and the map's edge in
/// which every cell stands at least `grade` (m/km, per cell) times the step above the cell it is flooded from, so plain
/// D8 finds no pit and no flat (`stage3_drain.graded_fill`); then each connected (8-neighbour) patch of raised cells is
/// kept only where more than [`OWN_SHARE`] of it lies in a belt zone, and the rest keeps its own ground (lakes). `s` in
/// metres over the coast, `sea` the cells never raised.
///
/// Must never: lower a cell, raise a sea cell, or raise a patch the belt does not own.
#[allow(clippy::too_many_arguments)] // the grid's four numbers beside the three fields the fill reads
fn fill_own(s: &[f64], sea: &[bool], zones: &[u8], grade: &[f64], gw: usize, gh: usize, wrap: bool, c: f64) -> Vec<f64> {
    let filled = graded_fill(s, sea, grade, gw, gh, wrap, c);
    let raised: Vec<bool> = filled.iter().zip(s).map(|(&f, &v)| f > v + FILL_EPS_M).collect();
    let (label, sizes) = components(&raised, gw, gh, wrap);
    let mut inside = vec![0usize; sizes.len()];
    for (i, &l) in label.iter().enumerate() {
        if l != u32::MAX && zones[i] != zone::NONE {
            inside[l as usize] += 1;
        }
    }
    let keep: Vec<bool> = inside.iter().zip(&sizes).map(|(&k, &n)| k as f64 > OWN_SHARE * n as f64).collect();
    (0..s.len()).map(|i| if label[i] != u32::MAX && keep[label[i] as usize] { filled[i] } else { s[i] }).collect()
}

/// The 8 neighbours of cell `i`, x wrapping on a world map.
fn neighbours(i: usize, gw: usize, gh: usize, wrap: bool) -> impl Iterator<Item = (usize, f64)> {
    let (x, y) = ((i % gw) as i64, (i / gw) as i64);
    (-1i64..=1).flat_map(move |dy| (-1i64..=1).map(move |dx| (dx, dy))).filter_map(move |(dx, dy)| {
        if dx == 0 && dy == 0 {
            return None;
        }
        let yy = y + dy;
        if yy < 0 || yy >= gh as i64 {
            return None;
        }
        let mut xx = x + dx;
        if wrap {
            xx = xx.rem_euclid(gw as i64);
        } else if xx < 0 || xx >= gw as i64 {
            return None;
        }
        Some((yy as usize * gw + xx as usize, ((dx * dx + dy * dy) as f64).sqrt()))
    })
}

/// A total order on `f64` as `u64`, for the flood's heap (no NaN reaches it: every height is finite).
fn key(v: f64) -> u64 {
    let b = v.to_bits();
    if b >> 63 == 1 {
        !b
    } else {
        b | (1 << 63)
    }
}

/// The graded priority flood ([`fill_own`]'s first half): seeds are the land cells beside the sea (8-neighbour) and on
/// the map's edge; each popped cell raises every unvisited neighbour to at least its own level plus the neighbour's
/// grade times the step in km. Ties pop by cell index, so the result does not depend on the heap's internals.
fn graded_fill(s: &[f64], sea: &[bool], grade: &[f64], gw: usize, gh: usize, wrap: bool, c: f64) -> Vec<f64> {
    let mut out = s.to_vec();
    let mut done: Vec<bool> = sea.to_vec();
    let mut heap = BinaryHeap::new();
    for i in 0..s.len() {
        if sea[i] {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let edge = y == 0 || y + 1 == gh || (!wrap && (x == 0 || x + 1 == gw));
        if edge || neighbours(i, gw, gh, wrap).any(|(j, _)| sea[j]) {
            done[i] = true;
            heap.push(Reverse((key(out[i]), i)));
        }
    }
    while let Some(Reverse((_, i))) = heap.pop() {
        let f = out[i];
        for (j, step) in neighbours(i, gw, gh, wrap) {
            if done[j] {
                continue;
            }
            done[j] = true;
            out[j] = out[j].max(f + grade[j] * c * step);
            heap.push(Reverse((key(out[j]), j)));
        }
    }
    out
}

/// 8-connected components of `on` (x wrapping on a world map): each cell's label (`u32::MAX` off `on`) and each
/// component's size.
fn components(on: &[bool], gw: usize, gh: usize, wrap: bool) -> (Vec<u32>, Vec<usize>) {
    let mut label = vec![u32::MAX; on.len()];
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for start in 0..on.len() {
        if !on[start] || label[start] != u32::MAX {
            continue;
        }
        let l = sizes.len() as u32;
        let mut size = 0usize;
        label[start] = l;
        stack.push(start);
        while let Some(i) = stack.pop() {
            size += 1;
            for (j, _) in neighbours(i, gw, gh, wrap) {
                if on[j] && label[j] == u32::MAX {
                    label[j] = l;
                    stack.push(j);
                }
            }
        }
        sizes.push(size);
    }
    (label, sizes)
}

// ---- Steps 3-6 ----

/// The cover's fold wavelength at a place, km, before [`WIDE_K`]: BR-3's 27 times the competent member, 1.15 times
/// over salt (`belt::fold_wavelength_km` on LB-1's column, the salt read as the patch's detachment, as the prototype's
/// `col // 2 == 1`), and whether its column has no cover to slide on. `member_k` scales the member (CB-7's G-R9: 1.3
/// under its switch, so the folds, the sheets and the amplitude cap read from this widen together; 1 otherwise, bit for
/// bit). Read at the cell's own point: the structure's points are never warped (G-R10).
fn cover_at(xk: f64, yk: f64, seed: i32, member_k: f64) -> (f64, bool) {
    let col = column_at(xk, yk, seed);
    let salt = if col.detachment == Detachment::Salt { SALT_SPACING_K } else { 1.0 };
    (FOLD_PER_COMPETENT * (factors_at(xk, yk, seed).competent_km * member_k) * salt, col.detachment == Detachment::Basement)
}

/// The member factor [`cover_at`] reads: `foreland::MEMBER_K` with CB-7 on, else 1.
fn member_k(inp: &StructureInputs) -> f64 {
    if inp.rock { crate::foreland::MEMBER_K } else { 1.0 }
}

/// **CB-7's G-R6: each cell's trench-sediment share `r`**, 0..1, from the nearest subduction-margin cell
/// (`btype::SUBDUCTION_OC`, Euclidean): `clamp((T - 1) / (T_FULL_KM - 1), 0, 1)`, `T` its trench fill in km
/// (`geology::beds::trench_km` at the margin cell's planet km); NaN where the map has no such cell (no value is a
/// plausible stand-in). Must never read a cell's own trench: the forearc takes its margin's.
fn prism_r(inp: &StructureInputs) -> Vec<f64> {
    let margin: Vec<bool> = inp.boundary_type.iter().map(|&b| b == crate::btype::SUBDUCTION_OC).collect();
    let near = super::dissect::nearest_free(&margin, inp.gw, inp.gh);
    let t: std::collections::HashMap<u32, f64> = near
        .iter()
        .filter(|&&j| j != u32::MAX)
        .copied()
        .collect::<std::collections::BTreeSet<u32>>()
        .into_iter()
        .map(|j| {
            let (xk, yk) = inp.frame.km(j as usize % inp.gw, j as usize / inp.gw);
            (j, crate::geology::beds::prism_share_of(crate::geology::beds::trench_km(xk, yk, inp.seed)))
        })
        .collect();
    near.iter().map(|j| t.get(j).copied().unwrap_or(f64::NAN)).collect()
}

/// **Step 3 and 4's spacing**: the cover's wavelength (before [`WIDE_K`]) and the spacing on every cell that may carry
/// a ridge, NaN where none may (no spacing is a plausible stand-in). `sea` is `S3`'s sea.
fn fold_ground(inp: &StructureInputs, sea: &[bool]) -> Vec<(f64, f64)> {
    let (gw, c) = (inp.gw, inp.frame.cell_km);
    (0..gw * inp.gh)
        .into_par_iter()
        .map(|i| {
            let z = inp.zone[i];
            let on = f64::from(inp.env_m[i]) > E_TOE_M && !sea[i] && (FOLDED.contains(&z) || SHEETS.contains(&z));
            if !on {
                return (f64::NAN, f64::NAN);
            }
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let (cover, base) = cover_at(xk, yk, inp.seed, member_k(inp));
            let sheet = base || SHEETS.contains(&z);
            let lam = WIDE_K * cover * if sheet { SHEET_K } else { 1.0 };
            // Section 11.2's sampling rule.
            if lam >= MIN_CELLS * c {
                (cover, lam)
            } else {
                (f64::NAN, f64::NAN)
            }
        })
        .collect()
}

/// **S4's spacing on the sheet ground**: per cell of `ground` (S3's mask; empty with the sheets off, which returns
/// empty), the cover's wavelength and the basement sheets' spacing, [`SHEET_K`] x [`WIDE_K`] x BR-3's wavelength, the
/// rule round 4's row 4 gives the sheets, unchanged; NaN off the ground and under section 11.2's sampling rule.
fn sheet_spacing(inp: &StructureInputs, ground: &[bool]) -> Vec<(f64, f64)> {
    let (gw, c) = (inp.gw, inp.frame.cell_km);
    ground
        .par_iter()
        .enumerate()
        .map(|(i, &on)| {
            if !on {
                return (f64::NAN, f64::NAN);
            }
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let cover = cover_at(xk, yk, inp.seed, member_k(inp)).0;
            let lam = SHEET_K * WIDE_K * cover;
            if lam >= MIN_CELLS * c {
                (cover, lam)
            } else {
                (f64::NAN, f64::NAN)
            }
        })
        .collect()
}

/// One placing pass (steps 5 and 6): the folds' (round 4) or the thrust sheets' (S5, S6 and S8). Its ground is
/// [`whalebacks`]' own argument; its packing set starts empty, so one pass is never an obstacle to the other.
struct Pass<'a> {
    /// The candidates' draw salt ([`CANDIDATE_SALT`] or [`SHEET_CANDIDATE_SALT`]).
    salt: u64,
    /// S5: the lengths' scale. Every length constant ([`LEN_MED_KM`], [`LEN_P90_KM`], [`LEN_KM`], [`CHAIN_KM`],
    /// [`MIN_KM`]) is multiplied by it: 1 for folds, [`SHEET_K`] for sheets, so a sheet is a fold scaled in plan and keeps
    /// its aspect ([`ASPECT_MIN`] and [`FULL_ASPECT`] are in spacings, unchanged).
    len_k: f64,
    /// S8: the unit fall of the smoothed envelope per cell ([`front_field`]), each axis point's front side; `None` draws
    /// round 4's symmetric lens, bit for bit.
    front: Option<&'a [[f64; 2]]>,
    /// CB-7's G-R1: each whaleback's forelimb share by its column's detachment at its axis middle ([`forelimb_share`]);
    /// false: [`super::FORELIMB_SHARE`] for every one (the sheets, S8).
    verge: bool,
}

/// Round 4's fold pass.
const FOLD_PASS: Pass<'static> = Pass { salt: CANDIDATE_SALT, len_k: 1.0, front: None, verge: false };

/// **CB-7's G-R1: a fold's forelimb share by what its cover is detached on** (Dahlen 1990 p. 95: a belt on shale or
/// basement verges toward its foreland, one on salt "generally lack[s] a dominant sense of vergence"): 0.5, a symmetric
/// lens, on a salt column; [`super::FORELIMB_SHARE`] (0.35, the engine's labelled judgement) on shale and basement.
fn forelimb_share(d: Detachment) -> f64 {
    if d == Detachment::Salt { 0.5 } else { FORELIMB_SHARE }
}

/// **S8's front side per cell**: the unit vector down the envelope `E` (clamped at 0) smoothed by a Gaussian of
/// [`FRONT_KM`] (`crate::gauss_blur` at 1.6 times the standard deviation, as the strike uses), by central differences
/// in cells (one-sided at an edge that does not wrap, as `np.gradient` and [`strike_field`] read them); `[0, 0]` where
/// the fall is at most [`FRONT_FLAT_M`] a cell, which draws that sheet symmetric. Toward the flank's own front on
/// either side of a divide.
fn front_field(inp: &StructureInputs) -> Vec<[f64; 2]> {
    let (gw, gh) = (inp.gw, inp.gh);
    let e: Vec<f32> = inp.env_m.iter().map(|&v| v.max(0.0)).collect();
    let es = crate::gauss_blur(&e, 1.6 * FRONT_KM / inp.frame.cell_km, gw, gh, inp.world);
    let at = |x: i64, y: usize| -> f64 {
        let x = if inp.world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) } as usize;
        f64::from(es[y * gw + x])
    };
    (0..gw * gh)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            let span_x = if inp.world || (x > 0 && x + 1 < gw) { 2.0 } else { 1.0 };
            let gx = (at(x as i64 + 1, y) - at(x as i64 - 1, y)) / span_x;
            let (yl, yr) = (y.saturating_sub(1), (y + 1).min(gh - 1));
            let gy = (at(x as i64, yr) - at(x as i64, yl)) / (yr - yl).max(1) as f64;
            let g = js_hypot(gx, gy);
            if g > FRONT_FLAT_M {
                [-gx / g, -gy / g]
            } else {
                [0.0, 0.0]
            }
        })
        .collect()
}

/// **Steps 3-6** (and S4-S8 for a sheet pass): the whalebacks in metres per cell and their axes, placed on `ground`
/// ([`fold_ground`] or [`sheet_spacing`]) along the strike ([`strike_field`]'s, before and after the turn; `None` only
/// when no pass has ground). `sea` is `S3`'s sea, which no fill moves. With CB-7 ([`StructureInputs::rock`]) also each
/// cell's share of its winning lens's own peak (G-R2, [`Structure::lens_share`]); empty otherwise.
fn whalebacks(
    inp: &StructureInputs,
    sea: &[bool],
    ground: &[(f64, f64)],
    strike: Option<&(Vec<f32>, Vec<f32>)>,
    pass: &Pass,
) -> (Vec<f32>, Vec<AxisPoint>, Vec<f32>) {
    let (gw, gh) = (inp.gw, inp.gh);
    let n = gw * gh;
    let c = inp.frame.cell_km;
    let mut fold_m = vec![0f32; n];
    let rel0 = || if inp.rock { vec![0f32; n] } else { Vec::new() };
    let Some((strike0, strike)) = strike.filter(|_| ground.iter().any(|g| !g.1.is_nan())) else {
        return (fold_m, Vec::new(), rel0());
    };
    // Step 5: the placing grid, every k-th cell of the map from k/2, so its cell `i` covers `[i, i + 1) * cp` km.
    let k = (PLACE_KM / c).round().max(1.0) as usize;
    let cp = k as f64 * c;
    let (gwp, ghp) = ((gw - k / 2).div_ceil(k), (gh - k / 2).div_ceil(k));
    let pick = |ip: usize, jp: usize| (k / 2 + jp * k) * gw + k / 2 + ip * k;
    let lam_p: Vec<f64> = (0..gwp * ghp).map(|q| ground[pick(q % gwp, q / gwp)].1).collect();
    let dir_p: Vec<f32> = (0..gwp * ghp).map(|q| strike[pick(q % gwp, q / gwp)]).collect();
    let cands = candidates(inp, &lam_p, gwp, ghp, cp, pass);
    let placed = place(&cands, &lam_p, &dir_p, gwp, ghp, cp, inp.world, MIN_KM * pass.len_k);
    // Step 6: each whaleback as a lens, the highest wins where two overlap. S8: a sheet's lens runs `2 FORELIMB_SHARE`
    // of its half-width on its front side and `2 (1 - FORELIMB_SHARE)` behind, so the crest stays on the axis, the
    // width is unchanged and the forelimb is the steeper (Suppe 1983; Ruling LA (c)); it reaches the larger of the two.
    // CB-7's G-R1: a fold's share by its column's detachment at its axis middle (planet km, not warped: a structure read).
    let mut share = vec![0f64; n];
    // G-R2: the lens that won each cell, and each lens's own peak (its value on its axis, the highest along it).
    let mut win = if inp.rock { vec![u32::MAX; n] } else { Vec::new() };
    let mut peak = vec![0f64; placed.len()];
    let mut axes = Vec::new();
    for (f, (cand, pts)) in placed.iter().enumerate() {
        let fl = if pass.verge {
            let (mx, my, _) = pts[pts.len() / 2];
            forelimb_share(column_at(mx + inp.frame.x0_km, my + inp.frame.y0_km, inp.seed).detachment)
        } else {
            FORELIMB_SHARE
        };
        let (kf, kb) = (2.0 * fl, 2.0 * (1.0 - fl));
        let reach = if pass.front.is_some() { kf.max(kb) } else { 1.0 };
        let got = pts.len() as f64 * STEP_KM;
        let high = crest_share(cand, got);
        for &(x, y, t) in pts {
            let nose = nose(cand, t, got);
            let lens = cand.half * nose.sqrt();
            // Under a cell the ridge is drawn a cell wide and lower in proportion: `cos^2` at a half-width of one cell
            // sums to 1 across any grid, so a crest does not break into beads (row 6).
            let hw = lens.max(c);
            peak[f] = peak[f].max(high * nose * lens / hw);
            let r = (hw * reach / c) as i64 + 1;
            let (i0, j0) = ((x / c).floor() as i64, (y / c).floor() as i64);
            // S8: the fall at the axis point's own cell (clamped to the map; x wraps on a world).
            let (fx, fy) = pass.front.map_or((0.0, 0.0), |fr| {
                let ia = if inp.world { i0.rem_euclid(gw as i64) } else { i0.clamp(0, gw as i64 - 1) } as usize;
                let v = fr[j0.clamp(0, gh as i64 - 1) as usize * gw + ia];
                (v[0], v[1])
            });
            for j in (j0 - r).max(0)..=(j0 + r).min(gh as i64 - 1) {
                for i in i0 - r..=i0 + r {
                    let ii = if inp.world { i.rem_euclid(gw as i64) } else { i };
                    if ii < 0 || ii >= gw as i64 {
                        continue;
                    }
                    let (dx, dy) = ((i as f64 + 0.5) * c - x, (j as f64 + 0.5) * c - y);
                    let d = if pass.front.is_some() {
                        // S8: `s` along the fall, its part of the distance stretched by `1 / k` on its own side.
                        let s = dx * fx + dy * fy;
                        let k = if s > 0.0 { kf } else { kb };
                        ((dx * dx + dy * dy - s * s).max(0.0) + (s / k).powi(2)).sqrt()
                    } else {
                        js_hypot(dx, dy)
                    };
                    if d < hw {
                        let v = high * nose * lens / hw * js_cos(std::f64::consts::PI * d / (2.0 * hw)).powi(2);
                        let q = j as usize * gw + ii as usize;
                        if v > share[q] {
                            share[q] = v;
                            if let Some(w) = win.get_mut(q) {
                                *w = f as u32;
                            }
                        }
                    }
                }
            }
            let cell = ((y / c) as usize).min(gh - 1) * gw + ((x / c) as usize).min(gw - 1);
            let (xk, yk) = (x + inp.frame.x0_km, y + inp.frame.y0_km);
            axes.push(AxisPoint { x_km: xk, y_km: yk, t, fold: f as u32, strike: strike0[cell] });
        }
    }
    // The amplitude: BR-3's two constants on the cover's wavelength before the widening (the cap does not grow with
    // it), at most 0.8 of `E`, and only on land.
    fold_m.par_iter_mut().enumerate().for_each(|(i, out)| {
        if share[i] <= 0.0 || sea[i] {
            return;
        }
        let cover = if ground[i].0.is_nan() {
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            cover_at(xk, yk, inp.seed, member_k(inp)).0
        } else {
            ground[i].0
        };
        let cap = (FOLD_RELIEF_PER_KM * cover).min(FOLD_HEIGHT_SHARE * f64::from(inp.env_m[i]).max(0.0));
        *out = (share[i] * cap) as f32;
    });
    // G-R2: the share of the winning lens's own peak, on the cells the amplitude kept (0 elsewhere, as `fold_m`).
    let rel = if inp.rock {
        (0..n).map(|i| if fold_m[i] > 0.0 && win[i] != u32::MAX { (share[i] / peak[win[i] as usize]).min(1.0) as f32 } else { 0.0 }).collect()
    } else {
        Vec::new()
    };
    (fold_m, axes, rel)
}

/// A whaleback's crest as a share of its amplitude cap: its drawn height, lower in proportion when it was traced shorter
/// than [`FULL_ASPECT`] spacings (`got` km).
fn crest_share(cand: &Candidate, got: f64) -> f64 {
    cand.high * (got / (FULL_ASPECT * cand.sp)).min(1.0)
}

/// The height along a whaleback's axis at `t` (0..1 from one tip) as a share of its crest: the nose `sin(pi t)^NOSE`,
/// dipped to the chain's saddle share over [`SADDLE_KM`] at each link inside the chain (`knot[q]` km from its start; the
/// last knot is the chain's end, not a link). `got` is the length traced, km.
fn nose(cand: &Candidate, t: f64, got: f64) -> f64 {
    let mut v = js_pow(js_sin(std::f64::consts::PI * t).max(0.0), NOSE);
    for q in 0..cand.many.saturating_sub(1) {
        v *= 1.0 - (1.0 - cand.low[q]) * js_exp(-((t * got - cand.knot[q]) / SADDLE_KM).powi(2));
    }
    v
}

/// **The strike, radians per cell, before and after the turn** (step 4): the direction across the fall of `E`
/// (smoothed at [`STRIKE_E_KM`]), weighted as a slope over [`WEDGE_M_KM`], or the margin's normal where `E` is flat (the
/// core and the plateau), averaged as a direction (the double angle's tensor) over [`STRIKE_KM`]; the strike is
/// perpendicular to it. Then turned by [`WOBBLE_DEG`] times smooth unit normal noise on a [`WOBBLE_KM`] lattice in
/// planet km over [`WOBBLE_SD`], clipped at [`WOBBLE_CLIP`] of it. "A wedge moves down its own slope" (row 4): the
/// folds lie across that fall, not along the margin's distance contour.
fn strike_field(inp: &StructureInputs) -> (Vec<f32>, Vec<f32>) {
    let (gw, gh) = (inp.gw, inp.gh);
    let c = inp.frame.cell_km;
    // `crate::gauss_blur`'s radius is 1.6 times its standard deviation in cells (three box passes of half-width
    // `round(r / 1.6)`).
    let blur = |v: &[f32], sd_km: f64| crate::gauss_blur(v, 1.6 * sd_km / c, gw, gh, inp.world);
    let e: Vec<f32> = inp.env_m.iter().map(|&v| v.max(0.0)).collect();
    let es = blur(&e, STRIKE_E_KM);
    let at = |x: i64, y: usize| -> f64 {
        let x = if inp.world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) } as usize;
        f64::from(es[y * gw + x].max(0.0))
    };
    let (mut xx, mut yy, mut xy) = (vec![0f32; gw * gh], vec![0f32; gw * gh], vec![0f32; gw * gh]);
    for i in 0..gw * gh {
        let (x, y) = (i % gw, i / gw);
        let z = inp.zone[i];
        let (ax, ay) = if z == zone::CORE || z == zone::PLATEAU {
            (f64::from(inp.normal[i][0]), f64::from(inp.normal[i][1]))
        } else {
            // Central differences, one-sided at an edge that does not wrap (`np.gradient`), m/km.
            let (xl, xr) = (x as i64 - 1, x as i64 + 1);
            let span_x = if inp.world || (x > 0 && x + 1 < gw) { 2.0 } else { 1.0 };
            let gx = (at(xr, y) - at(xl, y)) / (span_x * c);
            let (yl, yr) = (y.saturating_sub(1), (y + 1).min(gh - 1));
            let gy = (at(x as i64, yr) - at(x as i64, yl)) / ((yr - yl).max(1) as f64 * c);
            (gx / WEDGE_M_KM, gy / WEDGE_M_KM)
        };
        xx[i] = (ax * ax) as f32;
        yy[i] = (ay * ay) as f32;
        xy[i] = (ax * ay) as f32;
    }
    let (xx, yy, xy) = (blur(&xx, STRIKE_KM), blur(&yy, STRIKE_KM), blur(&xy, STRIKE_KM));
    let wob = WOBBLE_DEG.to_radians();
    (0..gw * gh)
        .into_par_iter()
        .map(|i| {
            // The fall's direction, then the strike a quarter turn from it.
            let th = 0.5 * js_atan2(f64::from(2.0 * xy[i]), f64::from(xx[i] - yy[i]));
            let s0 = th + std::f64::consts::FRAC_PI_2;
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let n = turn_noise(xk, yk, inp.seed);
            let a = wob * (n / WOBBLE_SD).clamp(-WOBBLE_CLIP, WOBBLE_CLIP);
            (s0 as f32, (s0 + a) as f32)
        })
        .unzip()
}

/// The turn's noise at planet km `(xk, yk)`: unit normal values on a [`WOBBLE_KM`] lattice, hashed from the seed, eased
/// by `t^2 (3 - 2t)` between them (`cb6f.value_noise`, in planet km).
fn turn_noise(xk: f64, yk: f64, seed: i32) -> f64 {
    let (x, y) = (xk / WOBBLE_KM, yk / WOBBLE_KM);
    let (ix, iy) = (x.floor(), y.floor());
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (ease(x - ix), ease(y - iy));
    let l = |dx: i64, dy: i64| ndtri(draw(seed, WOBBLE_SALT, ix as i64 + dx, iy as i64 + dy, 0));
    let top = l(0, 0) * (1.0 - tx) + l(1, 0) * tx;
    let bot = l(0, 1) * (1.0 - tx) + l(1, 1) * tx;
    top * (1.0 - ty) + bot * ty
}

/// One candidate whaleback (step 5): where it starts, in the map's km, and its own draws.
#[derive(Clone, Debug)]
struct Candidate {
    x: f64,
    y: f64,
    /// The length it is traced to, km: its chain's, at most [`CHAIN_KM`].
    want: f64,
    /// Its spacing, km.
    sp: f64,
    /// Its own turn off the strike, radians.
    turn: f64,
    /// Its half-width, km.
    half: f64,
    /// Its height as a share of the amplitude cap, before the short-fold rule.
    high: f64,
    /// How many whalebacks its chain holds, where each link lies along it (km from its start) and each saddle's share.
    many: usize,
    knot: [f64; MOST],
    low: [f64; MOST],
}

/// **The candidates** (step 5): one per [`LATTICE_KM`] square of a lattice in planet km, its draws hashed from (seed,
/// the pass's salt, lattice square), so one place draws the same whatever the window or the grid; kept where it lands
/// on the pass's ground; longest chain first (ties keep the lattice's row-major order). Lengths are the pass's (S5).
fn candidates(inp: &StructureInputs, lam_p: &[f64], gwp: usize, ghp: usize, cp: f64, pass: &Pass) -> Vec<Candidate> {
    let c = inp.frame.cell_km;
    let (w_km, h_km) = (inp.gw as f64 * c, inp.gh as f64 * c);
    let (x0, y0) = (inp.frame.x0_km, inp.frame.y0_km);
    let (i0, i1) = ((x0 / LATTICE_KM).floor() as i64, ((x0 + w_km) / LATTICE_KM).floor() as i64);
    let (j0, j1) = ((y0 / LATTICE_KM).floor() as i64, ((y0 + h_km) / LATTICE_KM).floor() as i64);
    let (k, salt) = (pass.len_k, pass.salt);
    let (len_med, len_clip, chain) = (LEN_MED_KM * k, (LEN_KM.0 * k, LEN_KM.1 * k), CHAIN_KM * k);
    let sigma = js_log(LEN_P90_KM * k / len_med) / Z90;
    let mut out: Vec<Candidate> = (j0..=j1)
        .into_par_iter()
        .flat_map_iter(|j| {
            (i0..=i1).filter_map(move |i| {
                let u = |r: u64| draw(inp.seed, salt, i, j, r);
                let (x, y) = ((i as f64 + u(DRAW_X)) * LATTICE_KM - x0, (j as f64 + u(DRAW_Y)) * LATTICE_KM - y0);
                if x < 0.0 || y < 0.0 || x >= w_km || y >= h_km {
                    return None;
                }
                let (ip, jp) = ((x / cp) as usize, (y / cp) as usize);
                if ip >= gwp || jp >= ghp || lam_p[jp * gwp + ip].is_nan() {
                    return None;
                }
                let lam = lam_p[jp * gwp + ip];
                // The chain: one whaleback, then each further one with chance `LINK`, at most `MOST`.
                let many = ((1.0 + (js_log(u(DRAW_LINKS)) / js_log(LINK)).floor()) as usize).clamp(1, MOST);
                let mut knot = [0f64; MOST];
                let mut low = [0f64; MOST];
                let mut sum = 0.0;
                for q in 0..MOST {
                    sum += (len_med * js_exp(sigma * ndtri(u(DRAW_LENGTHS + q as u64)))).clamp(len_clip.0, len_clip.1);
                    knot[q] = sum;
                    low[q] = SADDLE.0 + (SADDLE.1 - SADDLE.0) * u(DRAW_SADDLES + q as u64);
                }
                let sp = lam * (1.0 + SPACING_SD * ndtri(u(DRAW_SPACING))).clamp(SPACING_CLIP.0, SPACING_CLIP.1);
                Some(Candidate {
                    x,
                    y,
                    want: knot[many - 1].min(chain),
                    sp,
                    turn: TURN_DEG.to_radians() * ndtri(u(DRAW_TURN)),
                    half: (HALF_WIDTH.0 + (HALF_WIDTH.1 - HALF_WIDTH.0) * u(DRAW_WIDTH)) * sp,
                    high: HEIGHT.0 + (HEIGHT.1 - HEIGHT.0) * u(DRAW_HEIGHT),
                    many,
                    knot,
                    low,
                })
            })
        })
        .collect();
    out.sort_by(|a, b| b.want.total_cmp(&a.want));
    out
}

/// One accepted axis point while placing: where it is (map km), its unit direction and its fold's spacing.
#[derive(Clone, Copy)]
struct Placed {
    x: f64,
    y: f64,
    tx: f64,
    ty: f64,
    sp: f64,
}

/// **Placing** (step 5; `k6._place2` with `relax` [`RELAX_KM`] and no stop on a turn): each candidate in order is
/// traced both ways from its middle in [`STEP_KM`] steps, its axis turning toward the local strike (turned by its own
/// angle) by `STEP_KM / RELAX_KM` of the angle between them, until it has half its length each way, leaves the ground
/// or comes within [`PACK`] of the mean of the two spacings across the strike ([`TIP_GAP`] along it) of a point already
/// placed. One shorter than `min_km` (the pass's [`MIN_KM`], S5) or [`ASPECT_MIN`] spacings is dropped. Returns each
/// accepted candidate with its points `(x, y, t)` in map km, `t` rising from one tip to the other.
#[allow(clippy::too_many_arguments)] // the placing grid's five numbers beside the candidates and the pass's shortest
fn place<'a>(
    cands: &'a [Candidate],
    lam_p: &[f64],
    dir_p: &[f32],
    gwp: usize,
    ghp: usize,
    cp: f64,
    wrap: bool,
    min_km: f64,
) -> Vec<(&'a Candidate, Vec<(f64, f64, f64)>)> {
    let big = 1.01 * cands.iter().map(|c| c.sp).fold(0.0f64, f64::max).max(cp);
    let (w_km, h_km) = (gwp as f64 * cp, ghp as f64 * cp);
    let (nbx, nby) = ((w_km / big) as usize + 3, (h_km / big) as usize + 3);
    let mut head = vec![u32::MAX; nbx * nby];
    let mut next: Vec<u32> = Vec::new();
    let mut pts: Vec<Placed> = Vec::new();
    let bucket = |x: f64, y: f64| ((y / big) as usize + 1) * nbx + (x / big) as usize + 1;
    let k_relax = (STEP_KM / RELAX_KM).min(1.0);
    let mut out = Vec::new();
    let mut trace: Vec<(f64, f64, f64, f64)> = Vec::new();
    for cand in cands {
        let (ct, st) = (js_cos(cand.turn), js_sin(cand.turn));
        trace.clear();
        let mut left = 0usize;
        for way in [1.0f64, -1.0] {
            let (mut x, mut y) = (cand.x, cand.y);
            let (mut ux, mut uy) = (0.0f64, 0.0f64);
            for it in 0..=((0.5 * cand.want / STEP_KM) as usize) {
                if wrap {
                    x = x.rem_euclid(w_km);
                }
                if x < 0.0 || y < 0.0 || x >= w_km || y >= h_km {
                    break;
                }
                let q = (y / cp) as usize * gwp + (x / cp) as usize;
                if lam_p[q].is_nan() {
                    break;
                }
                let a = f64::from(dir_p[q]);
                let (sx, sy) = (js_cos(a), js_sin(a));
                let (mut ax, mut ay) = (sx * ct - sy * st, sx * st + sy * ct);
                if it == 0 {
                    ax *= way;
                    ay *= way;
                } else {
                    if ax * ux + ay * uy < 0.0 {
                        ax = -ax;
                        ay = -ay;
                    }
                    ax = ux + k_relax * (ax - ux);
                    ay = uy + k_relax * (ay - uy);
                    let nn = js_hypot(ax, ay);
                    ax /= nn;
                    ay /= nn;
                }
                // The packing test against every point already placed in the 3 x 3 buckets about this one.
                let (qx, qy) = ((x / big) as usize + 1, (y / big) as usize + 1);
                let mut free = true;
                'scan: for b in qy - 1..=(qy + 1).min(nby - 1) {
                    for a2 in qx - 1..=(qx + 1).min(nbx - 1) {
                        let mut e = head[b * nbx + a2];
                        while e != u32::MAX {
                            let p = &pts[e as usize];
                            let (dx, dy) = (x - p.x, y - p.y);
                            let half = 0.5 * (cand.sp + p.sp);
                            let al = (dx * p.tx + dy * p.ty) / (TIP_GAP * half);
                            let ac = (dx * p.ty - dy * p.tx) / (PACK * half);
                            if al * al + ac * ac < 1.0 {
                                free = false;
                                break 'scan;
                            }
                            e = next[e as usize];
                        }
                    }
                }
                if !free {
                    break;
                }
                // The middle is stored once, on the way out.
                if !(way < 0.0 && it == 0) {
                    trace.push((x, y, ax, ay));
                    if way > 0.0 {
                        left += 1;
                    }
                }
                ux = ax;
                uy = ay;
                x += ax * STEP_KM;
                y += ay * STEP_KM;
            }
            if trace.is_empty() {
                break;
            }
        }
        let total = trace.len();
        if (total as f64) * STEP_KM < min_km.max(ASPECT_MIN * cand.sp) {
            continue;
        }
        // `trace` holds the middle and the forward half outward (`e < left`), then the backward half outward. From the
        // backward tip, a forward point `e` stands at `total - left + e` and a backward one at `total - 1 - e`.
        let mut mine = Vec::with_capacity(total);
        for (e, &(x, y, tx, ty)) in trace.iter().enumerate() {
            let pos = if e < left { total - left + e } else { total - 1 - e };
            mine.push((x, y, (pos as f64 + 0.5) / total as f64));
            let q = bucket(x, y);
            next.push(head[q]);
            head[q] = pts.len() as u32;
            pts.push(Placed { x, y, tx, ty, sp: cand.sp });
        }
        mine.sort_by(|a, b| a.2.total_cmp(&b.2));
        out.push((cand, mine));
    }
    out
}

/// **A uniform draw in (0, 1)** hashed from `(seed, salt, i, j, r)`: SplitMix64's finaliser (Steele, Lea and Flood
/// 2014) chained over the key, its top 53 bits centred in their step so neither 0 nor 1 is reached (`ln` and [`ndtri`]
/// read it). Must never read the map's grid: `i` and `j` are lattice squares in planet km.
fn draw(seed: i32, salt: u64, i: i64, j: i64, r: u64) -> f64 {
    let mix = |mut z: u64| {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };
    let mut h = mix(u64::from(seed as u32) ^ salt.rotate_left(32));
    h = mix(h ^ i as u64);
    h = mix(h ^ j as u64);
    h = mix(h ^ r);
    ((h >> 11) as f64 + 0.5) / (1u64 << 53) as f64
}

/// **The standard normal's quantile** at `p` in (0, 1): Acklam's rational approximation (P. J. Acklam, "An algorithm
/// for computing the inverse normal cumulative distribution function", 2003; relative error under 1.15e-9), so each
/// lognormal length and normal spread is drawn from one uniform as the prototype's `scipy.special.ndtri` draws it.
fn ndtri(p: f64) -> f64 {
    const A: [f64; 6] = [-3.969_683_028_665_376e1, 2.209_460_984_245_205e2, -2.759_285_104_469_687e2, 1.383_577_518_672_69e2, -3.066_479_806_614_716e1, 2.506_628_277_459_239];
    const B: [f64; 5] = [-5.447_609_879_822_406e1, 1.615_858_368_580_409e2, -1.556_989_798_598_866e2, 6.680_131_188_771_972e1, -1.328_068_155_288_572e1];
    const C: [f64; 6] = [-7.784_894_002_430_293e-3, -3.223_964_580_411_365e-1, -2.400_758_277_161_838, -2.549_732_539_343_734, 4.374_664_141_464_968, 2.938_163_982_698_783];
    const D: [f64; 4] = [7.784_695_709_041_462e-3, 3.224_671_290_700_398e-1, 2.445_134_137_142_996, 3.754_408_661_907_416];
    const LOW: f64 = 0.024_25;
    let tail = |q: f64| (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5]) / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0);
    if p < LOW {
        tail((-2.0 * js_log(p)).sqrt())
    } else if p > 1.0 - LOW {
        -tail((-2.0 * js_log(1.0 - p)).sqrt())
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    }
}

/// **Bar CB-F2's share** (study section 11.10): of every step between two neighbouring axis points of one whaleback, the
/// share whose direction lies within `deg` degrees of the strike before the turn ([`AxisPoint::strike`]). For the
/// harness and the tests.
#[must_use]
pub fn strike_share(axes: &[AxisPoint], deg: f64) -> f64 {
    let lim = js_cos(deg.to_radians());
    let (mut ok, mut all) = (0usize, 0usize);
    for w in axes.windows(2) {
        if w[0].fold != w[1].fold {
            continue;
        }
        let (dx, dy) = (w[1].x_km - w[0].x_km, w[1].y_km - w[0].y_km);
        let d = js_hypot(dx, dy);
        if d <= 0.0 {
            continue;
        }
        let s = f64::from(w[1].strike);
        all += 1;
        ok += usize::from((dx * js_cos(s) + dy * js_sin(s)).abs() / d >= lim);
    }
    if all == 0 {
        1.0
    } else {
        ok as f64 / all as f64
    }
}

/// **Bar CB-F2's closed crest loops** (`folds.rings`): whalebacks whose axis turns through more than 270 degrees from
/// tip to tip.
#[must_use]
pub fn crest_loops(axes: &[AxisPoint]) -> usize {
    let mut loops = 0;
    let mut start = 0;
    while start < axes.len() {
        let mut end = start;
        while end < axes.len() && axes[end].fold == axes[start].fold {
            end += 1;
        }
        let f = &axes[start..end];
        let mut turn = 0.0f64;
        for k in 2..f.len() {
            let a0 = js_atan2(f[k - 1].y_km - f[k - 2].y_km, f[k - 1].x_km - f[k - 2].x_km);
            let a1 = js_atan2(f[k].y_km - f[k - 1].y_km, f[k].x_km - f[k - 1].x_km);
            let mut d = a1 - a0;
            d -= (d / std::f64::consts::TAU).round() * std::f64::consts::TAU;
            turn += d;
        }
        loops += usize::from(turn.abs() > 270f64.to_radians());
        start = end;
    }
    loops
}

mod flank;

#[cfg(test)]
mod tests;
