//! **BR-2 and LB-2: mountain belts built as zones in kilometres, generated from each margin's tectonics and its
//! foreland column** (owner Ruling KC D2, 2026-12-13: *"2, but generative on tectonics"*; Ruling KE LD1 and LD5;
//! `MOUNTAIN_BELT_REALISM_STUDY.md` sections 6, 7 and 10.5).
//!
//! **What.** For every converging margin with continental crust on its upper plate (a collision, or an ocean
//! subducting under a continent), a cross-section in kilometres and metres from the margin line, on the side the plates
//! decide ([`build_belt`]):
//! - a **collision** (continent on both sides): the lower plate carries the foreland basin and the frontal fold-and-
//!   thrust wedge, rising at its critical-taper slope to an inner front; the crest (the crystalline core) straddles the
//!   suture; the upper plate carries a plateau where convergence is fast, then a retro slope;
//! - an **ocean-continent margin**: a trench on the ocean side; on the continent a forearc rising to the volcanic arc
//!   (the crest), a plateau behind it where convergence is fast, then a retro-arc fold-and-thrust wedge facing the
//!   craton and its foreland basin.
//!
//! What a margin becomes is not picked from a list (Ruling KC D2): it emerges from the margin's convergence rate
//! (cm/yr, the peak law's own conversion) and obliquity, the crust on its sides, and its foreland column
//! ([`crate::foreland`], LB-1). Fast and head-on gives a wide core and a plateau (the Himalaya and Tibet; over an ocean,
//! the central Andes); slow gives a narrow core and no plateau (the Alps; the Cascades); salt under the cover gives a
//! wide, low wedge with folds of both vergences (the Zagros); a craton's thin cover gives basement-cored arches in the
//! foreland instead of a fold belt (the Laramide); thick cover a wider wedge than thin (Thomas 2006's salients).
//!
//! **Why.** The study measured the port's belts at 61-100 km wide and 52-144 m/km steep against real 92-218 km and
//! 8-52 m/km (cause C3), their sides set by the tracer's walk rather than the plates (cause C4), and the same on every
//! margin (section 10.3). Widths in grid cells (`tect.blur_r` multiples) made a belt 7 km a side at 800 km and 352 km
//! at the planet. Here every width is in km and every side comes from the plates.
//!
//! **How the side is decided** (C4). Each margin is a pair of plates. On an ocean-continent margin the continent's
//! plate is the upper one (the ocean subducts). On a collision the lower plate is the one pushing harder into the
//! margin (its velocity's component toward the other plate's centre), as India into Eurasia and Arabia into Iran; a
//! labelled judgement where the literature ties it to the older subduction's polarity, which the port does not model.
//! A cell on either plate takes its side from its own plate; a cell on a third plate (past a junction) from which side
//! of the margin it lies on, along the line between the two plates' centres.
//!
//! **How a cell reads its margin.** Each margin (plate pair) gets a chamfer distance with the nearest margin cell
//! ([`crate::geology::labelled_boundary_distance`]); the cell takes that margin cell's cross-section at its signed
//! distance. Pairs combine by the larger magnitude, as `build_orogeny_field` combines its stamps, so two belts meeting
//! at a junction overlap rather than cut. The column is read blended across patch edges ([`crate::foreland::factors_at`])
//! and the ocean-continent share is averaged along the margin over [`OC_SMOOTH_KM`], so no width steps at a line
//! across the belt; every section parameter is then spread over [`SECTION_BLUR_KM`] (`spread_field`), so a cell
//! whose nearest margin cell jumps (at a concave bend, 300 km off the margin) does not step either.
//!
//! **The coast.** A world's land share is fixed, so a belt that lifts its foreland would drown the lowlands elsewhere
//! and smooth the coast along a contour of the belt. [`keep_coast`] gives every cell under the sea without the belt its
//! belt-free height, so the sea level is solved where it was; only the core may rise out of the sea.
//!
//! **Units.** The cross-section is in metres, with the crest at `peak_m` times the margin's stress amplitude over the
//! map's strongest (`build_orogeny_field`'s per-polyline amplitude, the mean |stress| along the margin), so the peak law
//! still sets relief. It is returned in the orogeny field's units: [`T_PER_CREST`] times the map's strongest amplitude
//! at a crest of `peak_m`, the old collision stamp's peak, so `compute_height` weighs it as it weighed the stamp.
//!
//! **Must never.** Run without a planet frame (the column is in planet km), or on the parity path (the engine reaches
//! it only through `tect.belt_zones`, off in `WorldParams::defaults`). Read a width in grid cells. Visit a cell outside
//! a margin's reach box ([`reach_km`]): at the planet extent that box is a band of rows, at 800 km the map.

use std::collections::{BTreeMap, HashMap};

use cartalith_jsmath::{js_atan2, js_cos, js_exp, js_hypot, js_round, js_sin, smoothstep};
use cartalith_noise::vnoise;
use rayon::prelude::*;

use crate::foreland::{factors_at, ColumnFactors};
use crate::geology::labelled_boundary_distance;
use crate::planet_window::PlanetFrame;
use crate::{btype, stress_edge, Plate};

/// CB-6, stage 5 of the causal belt (study section 11.10, round 4): the sediment fill, the whaleback folds and their
/// syncline fill over stage 3's joined field. Its own file because it reads the belt's output and nothing in this one
/// reads it.
pub mod structure;

/// CB-8, stage 7 of the causal belt (study section 11.10, "CB-8's build specification, rock-free"): the erosion that
/// carves the rivers over stage 5's ground, on a fixed km network grid. Its own file for the same reason as `structure`.
pub mod dissect;

/// Zone codes of [`Belt::zone`]: what part of a belt a cell lies in. `NONE` is a cell no belt reaches.
pub mod zone {
    pub const NONE: u8 = 0; // no belt here
    pub const FORELAND_BASIN: u8 = 1; // the flexural basin beyond the wedge's front
    pub const FOLD_BELT: u8 = 2; // the thin-skinned fold-and-thrust wedge (folded cover)
    pub const BASEMENT_ARCHES: u8 = 3; // a craton's foreland: basement-cored arches and their basins
    pub const CORE: u8 = 4; // the crest: crystalline core of a collision, volcanic arc of a subduction margin
    pub const PLATEAU: u8 = 5; // the high plateau behind the crest
    pub const RETRO: u8 = 6; // the upper plate's back slope
    pub const FOREARC: u8 = 7; // between trench and arc
    pub const TRENCH: u8 = 8; // the ocean side of a subduction margin
    pub const INTERNAL: u8 = 9; // between the crest and the fold belt: the thrust sheets of the internal zone
}

/// The crest's width, km, from slow to fast convergence: the study's "core (40-110 km)" (section 7.1, BR-2), from its
/// measured real belts. Interpolated by [`CORE_CM`].
pub const CORE_KM: (f64, f64) = (40.0, 110.0);
/// The convergence, cm/yr, over which the crest widens from [`CORE_KM`]'s first to its second value (smoothstep).
/// The Alps converge at under 1 cm/yr, the Himalaya at 4-5 (the peak law's own anchors, `cartalith_engine`'s
/// `PEAK_*` constants, citing Molnar and Tapponnier 1975 and Somoza 1998). Labelled judgement on the ends.
pub const CORE_CM: (f64, f64) = (0.5, 5.0);

/// The convergence across the margin (its rate times the cosine of its obliquity), cm/yr, over which a plateau grows
/// behind the crest (smoothstep, 0 to 1 of [`PLATEAU_KM`]): none at the 2-3 cm/yr of most belts (the Alps, the
/// Zagros, the southern Andes), full at the Nazca-South America 6-8 cm/yr (the Altiplano) and about half at the
/// India-Eurasia 4-5 (Tibet, which took 50 Myr of it). Labelled judgement on the ends; the first build's (1.5, 4.0)
/// put a plateau behind every margin of an 800 km window (196-270 km wide at 3.4-3.9 cm/yr, land median 2.1-2.7 km).
pub const PLATEAU_CM: (f64, f64) = (3.0, 6.5);
/// The widest plateau, km. Tibet is about 1 000 km across and the Altiplano 300-400 km (common figures, not checked
/// against a source here); a judgement that an 800 km map should show a plateau as a band, not fill with it.
pub const PLATEAU_KM: f64 = 250.0;
/// A plateau's height as a share of the crest's: Tibet's mean of about 5 km behind a Himalayan crest line averaging
/// about 6 km (common figures). Labelled judgement.
pub const PLATEAU_SHARE: f64 = 0.8;

/// The fold-and-thrust belt's width, km, from a 2 km to a 12 km cover (linear in between; [`WEDGE_COVER_KM`]): the
/// outer part of the pro-wedge whose cover is folded (zone `FOLD_BELT`; inside it the internal zone). The study's
/// "frontal fold belt (40-150 km)" (section 7.1), wider over thicker cover (Thomas 2006: the belt "propagated to a
/// greater width and farther cratonward in salients", over the thicker cover of the old embayments).
pub const WEDGE_KM: (f64, f64) = (40.0, 150.0);
/// The cover thicknesses, km, that [`WEDGE_KM`] and [`COVER_REACH`] run between (`foreland::BASEMENT_COVER_KM` and the
/// top of `foreland::THICK_COVER_KM`).
pub const WEDGE_COVER_KM: (f64, f64) = (2.0, 12.0);
/// How far the pro-wedge reaches over a thin and over a thick cover, as a factor on its length at the critical taper
/// (`crest / slope`): the same shortening carried in a thicker cover reaches farther cratonward at the same height,
/// so the wedge's mean slope is lower (Thomas 2006's salients against promontories). Labelled judgement on the ends,
/// set so a thick-cover segment's belt is about 1.4 times a thin one's at half relief (bar LB-B3 asks at least 1.3).
pub const COVER_REACH: (f64, f64) = (0.75, 1.35);
/// How much wider the fold belt (zone) runs over salt: `1 + SALT_WIDEN` times. Davis and Engelder 1985: "a detachment
/// in salt permits a thrust belt to have an extremely narrow cross-sectional taper"; the Zagros' salt-detached Fars
/// and Lorestan are its widest domains (250-300 km in Fars against the Dezful embayment's narrower front; study
/// section 10.1). Labelled judgement on the factor.
pub const SALT_WIDEN: f64 = 0.5;
/// The pro-wedge's surface slope over a shale detachment, m/km: 2 degrees (`tan 2 deg = 0.0349`), the Zagros' Dezful
/// embayment, which lacks the Hormuz salt (McQuarrie 2004, J. Struct. Geol. 26:519, quoted in the study's
/// section 10.1). One taper from the crest to the toe (critical taper: Davis, Suppe and Dahlen 1983), before
/// [`COVER_REACH`].
pub const WEDGE_SLOPE_SHALE: f64 = 34.9;
/// The pro-wedge's surface slope over salt, m/km: 1 degree, the Zagros' Lorestan and Fars domains over the Hormuz salt
/// (the same source).
pub const WEDGE_SLOPE_SALT: f64 = 17.5;
/// The retro-wedge's slope as a multiple of the pro-wedge's over shale: a doubly vergent wedge's retro side is the
/// steeper (Willett, Beaumont and Fullsack 1993). Over salt the two sides mirror (both vergences, the study's
/// section 10.1), so the multiple falls to 1 with the salt share. Labelled judgement on 1.5.
pub const RETRO_K: f64 = 1.5;

/// The foreland basin's width as a share of the wedge's (flexural: a wider, heavier wedge loads a wider basin). The
/// Ganges basin is about 200-450 km wide in front of a 100-150 km Siwalik-Lesser Himalaya wedge (common figures);
/// labelled judgement at 0.5, to keep the basin on an 800 km map.
pub const BASIN_SHARE: f64 = 0.5;
/// The basin's depth below the craton beside it, metres: a foreland basin's surface lies a few hundred metres under
/// the forebulge and craton (the Indo-Gangetic plain at 100-300 m). Labelled judgement.
pub const BASIN_DEPTH_M: f64 = 300.0;

/// A craton's foreland (cover under 2 km, `Detachment::Basement`): its thick-skinned flank falls at this multiple of
/// the shale taper (basement faults steepen it: the Laramide ranges' flanks), and basement-cored arches stand in front
/// of it instead of a fold belt. Labelled judgement.
pub const BASEMENT_SLOPE_K: f64 = 2.0;
/// The spacing of basement-cored arches across strike, km: the Laramide uplifts (Bighorn, Wind River, Uinta) stand
/// some 100-150 km apart with basins between (common figures; Yonkee and Weil 2015 for the style). Labelled judgement.
pub const ARCH_SPACING_KM: f64 = 120.0;
/// How many arch spacings of foreland the arches fill. Labelled judgement.
pub const ARCH_ROWS: f64 = 2.5;
/// An arch's height as a share of the crest. The Wind River Range's crest stands about 2.5 km above its basins beside
/// a Sevier belt of similar height (common figures). Labelled judgement.
pub const ARCH_SHARE: f64 = 0.45;
/// The arches' size along strike, km: each arch is a dome where a value noise of this wavelength (in planet km) is
/// high; the Laramide uplifts run 100-200 km long. Labelled judgement.
pub const ARCH_STRIKE_KM: f64 = 140.0;

/// The volcanic arc's distance from the trench, km: arc-trench gaps run about 100-300 km (the Andes about 200-300,
/// the Cascades 150-250; common figures). Labelled judgement at 160, so the arc stands inside an 800 km map.
pub const ARC_TRENCH_KM: f64 = 160.0;
/// The forearc's height at the trench's landward edge, as a share of the crest (a coastal range). Labelled judgement.
pub const FOREARC_SHARE: f64 = 0.15;
/// The trench's half-width and its axis's distance seaward of the margin, km. Labelled judgement (trenches are 50-100
/// km wide).
pub const TRENCH_KM: (f64, f64) = (35.0, 40.0);

/// The obliquity's effect on every width: `(1 - OBLIQUE_NARROW) + OBLIQUE_NARROW * cos(obliquity)`. Under oblique
/// convergence part of the motion goes to strike-slip faults (strain partitioning), and transpressional belts are
/// narrow (New Zealand's Southern Alps). Labelled judgement.
pub const OBLIQUE_NARROW: f64 = 0.4;

/// The distance along the margin, km, over which the ocean-continent share is averaged, so a margin that passes from a
/// collision to a subduction margin (a coast crossing it) changes its cross-section over about twice this. Labelled
/// judgement.
pub const OC_SMOOTH_KM: f64 = 60.0;

/// How far a cross-section's parameters are spread over the map, km (`gauss_blur`'s radius, a normalised
/// convolution over the cells a margin reaches): a cell's section is the blend of its nearby margin points' sections,
/// not its single nearest one's, so the belt does not step where the nearest margin point jumps (the Voronoi edge off
/// a concave bend, where two points hundreds of km apart along the margin meet). Measured 2026-12-13 before it: a
/// 2-3 km cliff across 4242's 800 km window, 300 km off the margin, between a salt wedge reaching 400 km and a
/// craton's arches. About a segment's blend (`foreland::BLEND_KM2`); labelled judgement.
pub const SECTION_BLUR_KM: f64 = 80.0;

/// The orogeny field's units: a crest of `peak_m` on the map's strongest margin is `T_PER_CREST` times that margin's
/// amplitude, the peak of `build_orogeny_field`'s collision profile at its centre (`1 + fold_k` plus `0.15`, about
/// 1.2 at the Earth-like archetype's `fold_k`), so the belt enters `compute_height` at the weight the stamp had.
pub const T_PER_CREST: f64 = 1.2;

/// The light blur laid over the finished uplift, km (`gauss_blur`'s radius): it rounds the cross-section's corners
/// and the chamfer distance's facets (an octagonal metric, up to 8 % off along the diagonals between its axes). Below a
/// cell (a world map's 20 km cells) it does nothing. Labelled judgement: under the 5 km smoothing the study measures
/// belts after, doubled for the facets.
pub const SMOOTH_KM: f64 = 8.0;

/// Seed salt of the arches' along-strike noise. An arbitrary constant.
const ARCH_SALT: i32 = 0x3a7c;

// ---- CB-2: the envelope in metres (owner Rulings KK and KM; study sections 11.1 stage 3, 11.2 and 11.4) ----

/// **The crest's share of the summit**: a margin's envelope crest is this share of its summit (the peak law at its own
/// convergence and length, [`Causal::summit`]). The envelope is the range's mean crest, not its peaks; the peaks are
/// relief laid on it later (study section 11.1, stage 3: "Summits come from stage 7's relief"). Measured 2026-12-14 on
/// the study's six DEM windows (`docs/evidence/causal-belts-cb2-2026-12-14/tools/cb2_real.py`): the mean of the 5
/// km-smoothed crest line within 50 km of each hand-placed belt line, over the 99.9th percentile of the heights
/// within 50 km; median 0.567, range 0.504 (Valley and Ridge) to 0.707 (Himalaya). The study's starting value was
/// "about 0.6" (the BR-2 evidence README's section 4).
pub const SUMMIT_CREST_SHARE: f64 = 0.57;

/// The widest a section may be, km, toe to back foot with its plateau left out: the Zagros in Fars and the Himalaya
/// are both "250-300 km wide" (study section 1.2's sources table, the widest collisional belts it lists). That table is
/// secondary and the primary sources it names were not opened for this constant, so the number stands on the study's
/// design (section 11.2's size target, 150-300 km), as a judgement. Where a crest would need a wider section at its slopes, the crest is lowered to fit (study section 11.1,
/// stage 3: "Where a bound binds, the crest is lowered to slope x length"). A weak base cannot hold a high wedge at a
/// real width: the Fars arc holds 2 329 m of relief (section 5.1).
pub const SECTION_MAX_KM: f64 = 300.0;

/// The widest a section may be as a share of its margin's length on the planet (study section 11.1, stage 3: "bounded
/// ... by a third of `L_s`"), so a short margin cannot hold a belt wider than a third of its length. Labelled judgement
/// of the study's design.
pub const SECTION_LENGTH_SHARE: f64 = 1.0 / 3.0;

/// The along-strike culmination's lattice, km (the value noise's lattice spacing in planet km, rounded so a whole number
/// of lattice cells runs round the planet and the noise has no seam at the date line). Measured 2026-12-14 on the six
/// DEM windows (`cb2_real.py`): the crest line, smoothed over 50 km, first loses its autocorrelation at a median lag of
/// 145 km (80-190 km over 8 belt lines); value noise on a 150 km lattice, read the same way along straight lines,
/// loses it at 140 km. Replaces the study's starting value of 300 km (a labelled judgement).
pub const CULMINATION_KM: f64 = 150.0;

/// The culmination's depth: the crest is `1 + CULMINATION_DEPTH * (1/2 - n)` times its mean along strike, `n` the
/// culmination noise in `[0, 1]` (mean 1, so [`SUMMIT_CREST_SHARE`] stays the crest's mean). Measured 2026-12-14
/// (`cb2_real.py`): the 50 km-smoothed crest line's 10th percentile is 0.713 of its 90th (median over 8 belt lines,
/// 0.439-0.817); this depth gives the noise the same ratio. Replaces the study's starting depth of 0.35.
pub const CULMINATION_DEPTH: f64 = 0.69;

/// Seed salt of the culmination noise. An arbitrary constant.
const CULMINATION_SALT: i32 = 0x2c1b;

// ---- CB-4b: island arcs on small maps (owner Ruling KR; study section 11.3) ----

/// **Where along the arc an island stands is a value noise of this wavelength** (planet km), CB-4b. Volcanoes down the
/// Alaska Peninsula stand "about 50 km (30 miles) apart", relatively evenly (the Geophysical Institute's Alaska Science
/// Forum, "Volcano spacing", citing ten Brink 1991, *Geology* 19:397-400, whose abstract says arc spacing is "fairly
/// uniform"; the 50 km is the Forum's, not the abstract's). Islands are fewer than centres: where the noise is high
/// enough for the edifice to clear the sea ([`ARC_ISLE_BAND`]) an island stands about one wavelength long, with about one
/// wavelength of strait to the next, so about 50 km from one island's centre to the next, the Alaska Peninsula's spacing.
/// Labelled judgement at 24 km (45 km in the first build, 30 km in the first follow-up: the first build's islands were 130-155 km bars and
/// one world's land per km of arc ran 2-17 against the Aleutians' 10, README section 9; 30 km left a long arc one or two cones, the
/// verifier's finding 4, seed 7: 24 km makes a chain of five or six islets on it, README section 10). A finer noise averages over
/// more islands, so the worlds' land per km of arc is within 3.7-8.9 on the harness and held-out worlds (README section 10), checked on the sheets and in
/// `causal-belts-arc-cores-2026-12-15/` against the Aleutians (about 17 700 km^2 of land along some 1 800 km of arc, Wikipedia,
/// Britannica: 10 km^2 per km of arc; Unimak 4 070 km^2 and Unalaska 2 720 km^2, Wikipedia; Amchitka Pass 80 km wide, 76 to
/// 1 800 m deep, Wikipedia, citing Zimmermann & Prescott 2021, *Fish. Oceanogr.*).
pub const ARC_ISLE_KM: f64 = 24.0;
/// The value-noise band (smoothstep) over which an arc's volcanic edifice grows from [`ARC_ISLE_GAIN`]'s low end to its
/// high end, so a strait deepens and an island rises over a few km, not as a step. Labelled judgement, fitted on 800 km
/// seeds 1, 2 and 4 and 1 600 km 71077345 so the islands' area stays under the land share's budget (README): the first
/// build's (0.45, 0.75) left 0-5 islets, (0.35, 0.60) stood 25 000-58 000 cells over the coast, (0.45, 0.65) 8 000-45 000; the
/// first follow-up's (0.52, 0.72) at 30 km put the app's own world (800 km seed 2, 1 024 x 656 cells, the app's height flags)
/// +0.0064 over the switch-off land share, over bar B13a's 0.005 (the verifier's finding 5); (0.56, 0.76) with [`ARC_ISLE_KM`]
/// 24 km, [`ARC_ISLE_GAIN`] and [`ARC_CORE_BAND`] below reads +0.0030 there and +0.0032 at most on the harness worlds, with
/// 3.7-8.9 km^2 of land per km of arc (README section 10).
pub const ARC_ISLE_BAND: (f64, f64) = (0.56, 0.76);
/// The edifice's height over the fold-free envelope `E`, as a multiple of it, where the noise is low (a drowned ridge
/// between two islands) and where it is high. The envelope is the arc's mean crest (0.57 of the summit, 1 140 m at the
/// front tier), so the peaks stand above it. Labelled judgement: 2.0 puts the highest islands near 2.3 km (the sheets'
/// peaks read 0.8-2.8 km; Aleutian cones stand 1-2.9 km, recalled, not re-checked). Lowered from 2.2 in the follow-up with
/// the island area, a lower cone has a narrower footprint over the same shelf.
pub const ARC_ISLE_GAIN: (f64, f64) = (0.25, 2.0);
/// **How far in from the core's edge an island stands**: the arc's crest (zone `CORE`) mask is blurred with a Gaussian of
/// this sigma, km, and the island noise takes over from the drowned ridge where the blurred share runs over
/// [`ARC_CORE_BAND`]. A mask edge reads 0.5, so a 40 km core (the front tier's narrowest) carries islands over its inner
/// part only (the first build's band put them over 16-32 km of it, my arithmetic from the Gaussian; the follow-up's narrower
/// [`ARC_CORE_BAND`] and its edge noise ([`ARC_EDGE_JITTER`]) move that edge by about 10 km, measured on the sheets, README section 9) and a cone-like cross-section, not a slab with the zone's straight edges (the first two builds: a zone test
/// drew rectangles, an envelope test raised 38 000 forearc cells, which ramp up to the crest over 120+ km). Labelled
/// judgement, checked on the island census (README) against the Aleutians' 10 km^2 of land per km of arc.
pub const ARC_EDGE_KM: f64 = 10.0;
/// The blurred crest share over which the island noise takes over (smoothstep from the first value to the second); the
/// follow-up moved it from (0.65, 0.88) to narrow the islands (an island stands over the crest's inner part). Labelled
/// judgement, fitted with [`ARC_ISLE_BAND`] (README section 9).
pub const ARC_CORE_BAND: (f64, f64) = (0.72, 0.92);
/// The depth of the arc shelf's top under the sea, metres: arc crust is thickened (20-35 km against 7 km of ocean
/// crust, recalled), so a volcanic ridge stands on a shelf far above the abyssal plain, and the passes between islands
/// run 76-1 800 m deep at Amchitka Pass (Wikipedia, above). Labelled judgement at 650 m (600 in the first build), inside that range. It is measured from the sea, not from
/// the floor `under` reads: the port's abyssal floor under an arc is 6-13 km down in the field's metres (the cause, README).
pub const ARC_SHELF_M: f64 = 650.0;
/// The envelope height, metres, at which the shelf has risen to its full height under the arc (smoothstep from 0): the
/// shelf follows the arc's own cross-section and fades out with the crest at the arc's ends. Labelled judgement: the
/// front tier's mean crest (`SUMMIT_CREST_SHARE` of `PEAK_BASE_M`, 1 140 m).
pub const ARC_SHELF_REF_M: f64 = 1000.0;
/// The ocean-continent share above which a cell belongs to an arc (below it the margin is a collision or a blend of the
/// two, which grows no volcanic edifice). Labelled judgement.
pub const ARC_OC_MIN: f64 = 0.5;
/// Seed salt of the island noise. An arbitrary constant.
const ARC_ISLE_SALT: i32 = 0x51de;
/// **The wavelength of the noise that roughens an island's shore**, planet km (CB-4b follow-up): the first octave of
/// [`arc_edge_noise`], a second 2.6 times finer on top. The first build's shores were the Gaussian-blurred zone mask's
/// straight iso-lines, so seed 4's islands were even-width bars with rounded ends (the verifier, 2026-12-19). Real arc
/// islands have bays and capes a few to a few tens of km across (Unalaska, Unimak, the Kuril islands; recalled, not
/// measured). Labelled judgement fitted on the sheets (README section 9): 12 km gave hooks and lagoons **at jitter 0.5**
/// (it was not re-tried at the shipped 0.35), 28 km smooth ovals, 20 km bays and capes. Since the second follow-up this
/// is also the wavelength of the island warp and jitter ([`ARC_WARP_KM`], [`ARC_ISLE_JITTER`]), through [`arc_rough`].
pub const ARC_EDGE_NOISE_KM: f64 = 20.0;
/// **How far the edge noise moves the crest gate**, in the blurred crest share ([`ARC_CORE_BAND`]'s units; the share falls
/// from 1 to 0 over about 30 km across the crest's edge). It moves the shore by about 10 km either way where the noise is at
/// an extreme (the verifier measured about 10 km on `0f5bb3fb`; the first follow-up's "a few km" was wrong), and it **is a
/// second gate**: with the blurred share at 0.47 (a core 20 km wide) it lifts the gate to 0.82, over [`ARC_CORE_BAND`]'s
/// 0.72, so a crest that narrow may sprout an island where the noise is high (`only_the_arc_crest_grows_an_edifice`); the
/// front tier's narrowest core is 40 km ([`CORE_KM`]), and a 10 km one never does. Labelled judgement fitted on the sheets:
/// 0.15 changed nothing visible, 0.5 (at 12 km) tore the shore into hooks (README section 9).
pub const ARC_EDGE_JITTER: f64 = 0.35;
/// Seed salt of the edge noise. An arbitrary constant.
const ARC_EDGE_SALT: i32 = 0x2e7a;
/// **How far the island noise is read from where the cell stands**, planet km (CB-4b, second follow-up, the verifier's
/// finding 4 on `0f5bb3fb`): each cell reads [`arc_isle_noise`] at its own position moved by up to this much in x and y by
/// [`arc_rough`] (a domain warp, wavelength [`ARC_EDGE_NOISE_KM`]), so an island's *ends* are ragged and slanted. Without it the
/// ends were where the 30 km value noise crossed its narrow smoothstep band: on a strip about one lattice wide that is a
/// line along the lattice, so seed 4's west islet was a quadrilateral with grid-aligned ends. A lattice's isolines are not
/// curved by anything but a warp. Labelled judgement fitted on the sheets (README section 10): 12 km left straight ends, 25 km
/// gave teardrops, hooks and chains of unequal islets (seeds 4, 7, 2, 71077345), the warp's typical shift being about half of it.
pub const ARC_WARP_KM: f64 = 25.0;
/// **How far a fine noise moves the island noise's value** before the edifice factor reads it, in the noise's own units
/// ([`ARC_ISLE_BAND`] is 0.2 wide): the ends and the flanks of an island stand over a ragged iso-line and taper over a few
/// km instead of one smoothstep ramp. Labelled judgement fitted with [`ARC_WARP_KM`] (README section 10): 0.12 with a 20 km
/// warp broke seed 4's west bar into an archipelago of unequal islets; the 25 km warp alone left it one island.
pub const ARC_ISLE_JITTER: f64 = 0.10;
/// Seed salts of the island warp's two axes and of the island jitter. Arbitrary constants.
const ARC_WARP_SALT_X: i32 = 0x4a1;
const ARC_WARP_SALT_Y: i32 = 0x9c3;
const ARC_JITTER_SALT: i32 = 0x77;

/// **What the causal envelope reads beyond BR-2's inputs** (CB-2, `tect.belt_causal`; owner Rulings KK and KM). With it,
/// each margin's crest is its own (no map-wide normalisation), lowered to fit [`SECTION_MAX_KM`] and a third of its
/// planet length, varied along strike ([`CULMINATION_KM`]), and plunged at its ends and where it runs out to sea.
#[derive(Clone, Copy)]
pub struct Causal<'a> {
    /// The peak law's body, metres, from a margin's convergence (cm/yr) and its length on the planet (km): the engine's
    /// `peak_from_energy_earth` or `peak_from_energy`, whichever fit the world reads (Ruling IE). The margin's own
    /// numbers stand in for the map's energy and the map's width (study section 11.1, stage 3).
    pub summit: fn(f64, f64) -> f64,
    /// Every plate pair's boundary on the planet ([`crate::planet_window::planet_margins`] for a window; a world map's
    /// own grid through [`crate::planet_window::pair_margins`]): the margin's length and its junctions, in planet km.
    pub pairs: &'a crate::planet_window::PlanetMargins,
    /// Per cell, whether it lies under the sea without the belt (`S0`, the coast [`join_envelope`] keeps): a collision
    /// crest plunges where its margin runs out to sea (study section 11.4).
    pub sea: &'a [bool],
    /// **CB-4's front tier** (study section 11.3; owner Ruling KM O1): the window fails Ruling KF's gate ([`belts_on`]), so
    /// each margin is drawn as the front of a fold belt and nothing more: its sections are read at no convergence
    /// (`v_cm` 0), which is the peak law's own value for a belt with no convergence left (`PEAK_BASE_M`, 2 000 m, whatever
    /// the margin really does) and, through [`section`], the narrowest core and no plateau. Everything else is the full
    /// tier's: the margin's own length bound, culmination, ends and coast plunge, in km. False on the planet and on every
    /// window the gate opens, where the margin is drawn whole. Must never read the window: only the choice of tier does.
    /// CB-4b (Ruling KR): the front tier also draws ocean-ocean margins ([`btype::ARC_OO`]) as arcs and gives every arc
    /// an island chain ([`Arcs`]); the full tier is unchanged.
    pub front: bool,
    /// **CB-7's zone warp** (Ruling LA (ai), extending G-R10 (b) of `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11 from
    /// zone 3's edge to every zone edge and to `E`): each cell draws its section, its distance from the margin and its side
    /// as they stand at its point moved by [`crate::foreland::warp_km`], so the belt's zones and envelope are today's
    /// read through that warp (`zone'(p) = zone(p + w(p))`) and no zone edge runs as a ruled line. Why: CB-8 carves where
    /// the belt rose, and its carved texture stopped along the zones' straight outline (CB-8 README section 13; warping
    /// CB-8's own reads did not move it). Off (CB-7's switch off), every cell reads at its own point, bit for bit.
    pub warp: bool,
}

/// **Ruling LA (ai)'s read point** (G-R10 (b) extended to every zone edge and to `E`): the four cells of a margin's
/// `bw` x `bh` box around the box position `(rx, ry)` moved by `(dx, dy)` cells, with their bilinear weights; y clamped
/// to the box, x wrapped on a world map (whose box is whole rows) and clamped otherwise. `None` where any of the four is
/// unreached by the margin's distance (`src` [`u32::MAX`]), and then the cell reads its own values. Must never move a
/// read across a world map's seam except by wrapping.
fn warp_corners(rx: usize, ry: usize, (dx, dy): (f64, f64), bw: usize, bh: usize, world: bool, src: &[u32]) -> Option<[(usize, f64); 4]> {
    let fy = (ry as f64 + dy).clamp(0.0, (bh - 1) as f64);
    let fx = rx as f64 + dx;
    let fx = if world { fx.rem_euclid(bw as f64) } else { fx.clamp(0.0, (bw - 1) as f64) };
    let (x0, y0) = ((fx.floor() as usize).min(bw - 1), fy.floor() as usize);
    let x1 = if world { (x0 + 1) % bw } else { (x0 + 1).min(bw - 1) };
    let y1 = (y0 + 1).min(bh - 1);
    let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
    let c4 = [(y0 * bw + x0, (1.0 - tx) * (1.0 - ty)), (y0 * bw + x1, tx * (1.0 - ty)), (y1 * bw + x0, (1.0 - tx) * ty), (y1 * bw + x1, tx * ty)];
    c4.iter().all(|&(q, _)| src[q] != u32::MAX).then_some(c4)
}

/// **One margin as CB-2 drew it**, for the harness (bar CB-C2 (a): convergence against crest) and the evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct MarginLine {
    /// The plate pair, lower id first.
    pub pair: (u16, u16),
    /// The upper plate.
    pub upper: u16,
    /// The pair's convergence, cm/yr.
    pub v_cm: f64,
    /// The pair's boundary length on the planet, km (`L_s`).
    pub length_km: f64,
    /// The peak law at `v_cm` and `length_km`, metres.
    pub summit_m: f64,
    /// [`SUMMIT_CREST_SHARE`] of the summit: the crest the margin aims at before its bounds, culminations and ends.
    pub crest_m: f64,
    /// The crest each margin cell got (bounds, culmination, ends and coast applied), its mean over the cells, metres.
    pub mean_crest_m: f64,
    /// The margin's cells in this map.
    pub cells: usize,
}

// ---- BR-3 and LB-3: the fold field (owner Rulings KB, KC, KE and KF; study sections 7.1 and 10.5) ----

/// The fold wavelength over the dominant competent member's thickness: Currie, Patnode and Trump 1962 (GSA Bull.
/// 73:655, abstract): the wavelength is "approximately equal to 27 times the thickness of the dominant member" (study
/// section 10.1). Over LB-1's 0.19-0.44 km member (`foreland::COMPETENT_KM`) that is 5.1-11.9 km, inside bar B5's
/// 5-12 km; bar LB-B4 reads the ratio back off the finished worlds.
pub const FOLD_PER_COMPETENT: f64 = 27.0;
/// How much farther apart folds stand over salt: a thick weak detachment grows detachment folds and box folds with
/// broad synclines between them, more widely spaced than fault-related folds over shale (Davis and Engelder 1985 for
/// salt's style; the Fars arc over the Hormuz salt folds at 15.8 +- 5.3 km, Mouthereau et al. 2007, study section
/// 1.2). Labelled judgement at 1.15, so a salt segment's spacing over its member (31) stays inside LB-B4's 20-35.
pub const SALT_SPACING_K: f64 = 1.15;
/// A fold's relief, anticline crest over syncline floor, metres per km of wavelength. Zagros anticlines stand about
/// 1-1.5 km over their synclines at 12-16 km spacing (up to about 107 m/km); the Valley and Ridge's ridges a few hundred
/// metres over their valleys at about 9 km (study section 5.1 measured it at 5.5 crests per 50 km and 558 m of belt
/// relief). Labelled judgement at the Zagros end: the first build's 70 m/km left the folds under the relief stage's
/// gullies at 3 200 km (the study's ruler read 2.0 crests per 50 km in the fold belt with and without them, spacing
/// 12.5 km against a 8.5 km design; measured 2026-12-14 on seed 12345).
pub const FOLD_RELIEF_PER_KM: f64 = 110.0;
/// The most a fold's relief may be, as a share of the belt's own height at the cell ([`profile`], metres), so the
/// folds die out toward the wedge's toe (the frontal folds are a belt's lowest) and never reach into the foreland
/// basin. Labelled judgement (the first build's 0.5 bound most of the fold belt, measured as above).
pub const FOLD_HEIGHT_SHARE: f64 = 0.8;
/// The forelimb's share of a wavelength over a shale detachment: folds over a frictional base verge toward the
/// foreland, with a short steep forelimb and a long gentle backlimb (fault-propagation folds, Suppe 1983; sandbox
/// wedges over a frictional base build "steeper forward-vergent imbricates", Cotton and Koyi 2000, study section
/// 10.1). Over salt the fold is a symmetric box fold (both vergences). Labelled judgement at 0.35.
pub const FORELIMB_SHARE: f64 = 0.35;
/// The pericline length scale, km: the lattice spacing, in planet km, of the value noise that raises each fold train
/// and lets it plunge out along strike (study section 7.1, BR-3: doubly plunging periclines, median length 20-30 km;
/// the real belts' ridge bodies run 39-61 km at the 90th percentile and end 6.9-11.1 times per 100 km of ridge, bars
/// B3 and B4). Each fold train reads its own noise, so neighbouring periclines end at different places. Labelled
/// judgement, chosen on the 3 200 km sheets and checked against B3, B4 and LB-B4 (2026-12-14, seeds 12345 and 4242):
/// - the first build's 40 km with a (0.35, 0.6) band left 39 % of the trains under a quarter height at any station,
///   and the crests the study's ruler found stood 1.37 times the wavelength apart (LB-B4 31-40 times the member);
/// - 30 km with (0.2, 0.45) brought LB-B4 in, but the trains ran unbroken for hundreds of km and read as contour lines;
/// - 18 km with (0.25, 0.5) breaks them into periclines a few tens of km long that step past each other, with LB-B4
///   between the two (the evidence README's section 2).
pub const PERICLINE_KM: f64 = 18.0;
/// The noise band (smoothstep) over which a fold rises from nothing, where it has plunged out, to its full height.
/// Over value noise 24.3 % of the trains stand under a quarter height at any station and the band's mean is 0.692
/// (`vnoise` sampled 400 000 times, 2026-12-14; 0.391 and 0.539 for (0.35, 0.6), 0.178 and 0.761 for (0.2, 0.45)).
/// Labelled judgement ([`PERICLINE_KM`]).
pub const PLUNGE: (f64, f64) = (0.25, 0.5);
/// The fold field's mean over a belt, in units of its amplitude, subtracted so the folds carve the belt's envelope as
/// much as they build on it and the belt's width and slope (B6, B7) stay BR-2's: the profile's mean (0.5, both its
/// asymmetric and its box form) times the plunge envelope's mean over value noise with [`PLUNGE`]'s band (0.692,
/// measured on 400 000 samples, 2026-12-14). The test `the_fold_field_has_no_mean` measures it back.
pub const FOLD_MEAN: f64 = 0.35;
/// The most a fold axis turns from the belt's strike, degrees. Under oblique convergence the axes turn toward the
/// direction of greatest stretching, at half the obliquity from the margin (the instantaneous stretching axis of a
/// transpression, `tan 2 phi = gamma / epsilon`: 45 degrees for a pure wrench, none for head-on shortening; Sanderson
/// and Marchini 1984, Tikoff and Teyssier 1994), so the folds cross the belt obliquely and step en echelon. Capped at
/// a labelled 30 degrees: finite strain turns folds back toward the zone, and the real belts' coherence (B1) is linear.
pub const EN_ECHELON_MAX_DEG: f64 = 30.0;
/// The wavelength in grid cells over which the fold field fades in (smoothstep): a fold under about three cells
/// aliases into the grid. So the planet (19.6 km cells at 2 048 wide) draws no folds (study section 7.1, BR-5: "folds
/// are sub-cell"), and a 3 200 km map's 1.56 km cells draw the longer ones. Labelled judgement.
pub const FOLD_MIN_CELLS: (f64, f64) = (2.5, 4.0);
/// The margin-piece length, km, over which the fold trains come in (smoothstep): a fold belt runs along a margin a few
/// pericline lengths long at least, and around a shorter piece (a ring of collision cells a few tens of km round, as on
/// 3 200 km seed 12345) the distance contours close, so trains drawn there are concentric rings, seen on the first
/// sheets (2026-12-14). Labelled judgement; a piece's length is its 8-connected cells times the cell
/// ([`margin_piece_km`]), which counts a two-cell-thick margin twice, so the bounds sit low.
pub const FOLD_PIECE_KM: (f64, f64) = (60.0, 200.0);
/// The wavelength in grid cells over which a salt fold squares off into a box fold (smoothstep); below it a salt fold
/// is drawn as its symmetric cosine. A box fold's limbs are about a fifth of a wavelength each, so under about ten
/// cells a limb is one or two cells and the flat crest and flat syncline draw as two hard lines per fold, a terraced
/// look (seen on the 3 200 km sheets, seed 4242, 1.56 km cells and a 10-11 km salt wavelength, 2026-12-14). Labelled
/// judgement: at 1 600 km the box folds come in, at 800 km they are full.
pub const BOX_MIN_CELLS: (f64, f64) = (8.0, 16.0);
/// Seed salt of the pericline noise. An arbitrary constant.
const FOLD_SALT: i32 = 0x5f0d;

/// **A fold's wavelength, km** (LB-3): [`FOLD_PER_COMPETENT`] times the competent member, [`SALT_SPACING_K`] times
/// farther apart over salt (`salt` the blended salt share).
#[must_use]
pub fn fold_wavelength_km(competent_km: f64, salt: f64) -> f64 {
    FOLD_PER_COMPETENT * competent_km * (1.0 + (SALT_SPACING_K - 1.0) * salt)
}

/// **One fold's cross-section**, 0 at the synclines (`phi` whole) to 1 at the crest, at phase `phi` (wavelengths,
/// increasing away from the margin). Over shale an asymmetric fold: a cosine rise over the backlimb
/// (`1 - FORELIMB_SHARE` of the wavelength) and a steeper fall over the forelimb, which faces away from the margin
/// (toward the foreland on the pro-wedge; toward the upper plate's foreland on a retro wedge). Over salt a box fold: a
/// symmetric fold squared off at the top and the bottom by `sharp` (1 where the grid resolves it, [`BOX_MIN_CELLS`];
/// at 0 the symmetric cosine it squares). Blended by `salt`. Continuous with a flat tangent at the crest and at each
/// syncline, so a train has no kink.
fn fold_profile(phi: f64, salt: f64, sharp: f64) -> f64 {
    let f = phi - phi.floor();
    let rise = |u: f64| 0.5 - 0.5 * js_cos(std::f64::consts::PI * u);
    let c = 1.0 - FORELIMB_SHARE;
    let asym = if f <= c { rise(f / c) } else { rise((1.0 - f) / FORELIMB_SHARE) };
    let sym = rise(2.0 * f.min(1.0 - f));
    let boxed = sharp * smoothstep(0.2, 0.8, sym) + (1.0 - sharp) * sym;
    (1.0 - salt) * asym + salt * boxed
}

/// What [`fold_relief`] reads at one cell: where it lies against its margin and what rock it folds.
#[derive(Clone, Copy, Debug)]
struct FoldAt {
    /// Distance from the margin line, km (either side).
    d_km: f64,
    /// The cell's planet km along the margin's shear direction (its `t_s`): the along-strike coordinate the axes turn by.
    s_km: f64,
    /// `+1` on the side the margin's normal points to (plate `b`'s), `-1` on the other.
    side: f64,
    /// The fold axes' turn from the strike, radians ([`EN_ECHELON_MAX_DEG`]).
    theta: f64,
    /// The cell's planet km, for the pericline noise.
    xk: f64,
    yk: f64,
    /// The column at the cell (LB-1, blended).
    competent_km: f64,
    salt: f64,
    /// The belt's height at the cell ([`profile`], metres), its section's crest half-width (km) and basement share.
    top_m: f64,
    core_half_km: f64,
    basement: f64,
    /// The length of the margin piece the cell's nearest margin point lies on, km, spread like the section
    /// ([`margin_piece_km`], [`FOLD_PIECE_KM`]).
    piece_km: f64,
}

/// **The fold field at one cell, metres** (BR-3 and LB-3; study sections 7.1 and 10.5): trains of folds parallel to
/// the margin (constant phase along a fixed distance from it) at [`fold_wavelength_km`], each train raised and plunged
/// out along strike by its own value noise ([`PERICLINE_KM`], [`PLUNGE`]) so it breaks into doubly plunging
/// periclines; under oblique convergence the axes turn by `theta` and the periclines step en echelon. The relief is
/// [`FOLD_RELIEF_PER_KM`] times the wavelength, capped at [`FOLD_HEIGHT_SHARE`] of the belt's height there, grown from
/// nothing at the suture to full halfway to the crest's edge (so the crest carries ranges, BR-2's smooth snowfield
/// broken, and the field is continuous across the margin, where `side` flips), withheld where the cover is a craton's (`basement`, which BR-2
/// draws as arches), withheld off a margin piece too short to carry fold trains ([`FOLD_PIECE_KM`]: around a short
/// piece the distance contours close into rings), faded out where the wavelength nears the grid ([`FOLD_MIN_CELLS`]), and centred by
/// [`FOLD_MEAN`]. A pure function of planet km, the seed and the section, so a finer grid (the tile path, BR-6) can
/// evaluate the same folds.
///
/// Must never: read a grid cell index (only `cell_km` for the fade), or be discontinuous where a fold train ends (each
/// train's envelope multiplies a profile that is 0 at its synclines).
fn fold_relief(a: &FoldAt, seed: i32, cell_km: f64) -> f64 {
    let lam = fold_wavelength_km(a.competent_km, a.salt);
    let fade = smoothstep(FOLD_MIN_CELLS.0, FOLD_MIN_CELLS.1, lam / cell_km);
    let w = fade
        * smoothstep(0.0, 0.5 * a.core_half_km.max(1.0), a.d_km)
        * (1.0 - a.basement).max(0.0)
        * smoothstep(FOLD_PIECE_KM.0, FOLD_PIECE_KM.1, a.piece_km);
    let amp = (FOLD_RELIEF_PER_KM * lam).min(FOLD_HEIGHT_SHARE * a.top_m.max(0.0)) * w;
    if amp <= 0.0 {
        return 0.0;
    }
    let phi = (a.d_km * js_cos(a.theta) - a.side * a.s_km * js_sin(a.theta)) / lam;
    let train = phi.floor() as i32;
    let e = smoothstep(
        PLUNGE.0,
        PLUNGE.1,
        vnoise(a.xk / PERICLINE_KM, a.yk / PERICLINE_KM, (seed ^ FOLD_SALT).wrapping_add(train.wrapping_mul(7919))),
    );
    let sharp = smoothstep(BOX_MIN_CELLS.0, BOX_MIN_CELLS.1, lam / cell_km);
    amp * (e * fold_profile(phi, a.salt, sharp) - FOLD_MEAN)
}

/// Everything [`build_belt`] reads. All of it exists after the stress stage and before the orogeny field.
pub struct BeltInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    /// Where the map lies on the planet (the column is read in planet km).
    pub frame: PlanetFrame,
    pub seed: i32,
    pub plate_id: &'a [u16],
    /// The map's plates in its own cells (a window's are the planet's, re-expressed; `planet_window::window_plates`).
    pub plates: &'a [Plate],
    /// The archetype's plate velocity scale (`world_structure_derived`'s), as `compute_stress` read it.
    pub vel: f64,
    /// cm/yr per unit of closing speed: the peak law's `PEAK_CM_PER_UNIT`, so the belt reads convergence on the scale
    /// the peak was set on.
    pub cm_per_unit: f64,
    /// Per-cell crust (`< 0` oceanic), as the margins were typed by.
    pub crust: &'a [f32],
    pub boundary_type: &'a [u8],
    /// `compute_stress`'s normalised stress field.
    pub stress: &'a [f32],
    /// The world's peak, metres (the crest of its strongest margin).
    pub peak_m: f64,
    /// `world_structure_orogeny_ks`' trench depth, the old stamp's trench weight.
    pub trench_k: f64,
    /// BR-3 and LB-3 (`tect.belt_folds`, hidden, §7p): lay the fold field ([`fold_relief`]) over the belt. Off, the
    /// belt is BR-2's bit for bit.
    pub folds: bool,
    /// CB-2 (`tect.belt_causal`, hidden, §7p): each margin's own crest in metres ([`Causal`]). `None`, the crest is
    /// BR-2's (`peak_m` times the margin's amplitude over the map's strongest), bit for bit.
    pub causal: Option<Causal<'a>>,
}

/// What [`build_belt`] returns: the belt's uplift in the orogeny field's units, and the zone of each cell (the zone of
/// the margin that won the cell).
pub struct Belt {
    pub uplift: Vec<f32>,
    pub zone: Vec<u8>,
    /// BR-3: the fold field each cell received, metres ([`fold_relief`]; negative in the synclines and where a train has
    /// plunged out, positive on the crests), read by the rock column (LB-3: crests on the competent member). Empty with
    /// the folds off.
    pub fold: Vec<f32>,
    /// Orogeny units per metre: `uplift / t_scale` is the belt in metres (the envelope `E`, folds included), which is
    /// how CB-2 ([`join_envelope`]) reads it. 0 where no margin carries stress (and then `uplift` is all zeros).
    pub t_scale: f64,
    /// CB-2: each margin as drawn ([`MarginLine`]); empty without [`BeltInputs::causal`].
    pub lines: Vec<MarginLine>,
    /// CB-4b: the island arcs' volcanic edifices ([`Arcs`]); empty unless [`Causal::front`]: the full tier and the
    /// switch-off belt carry none.
    pub arc: Arcs,
    /// CB-6 (`tect.belt_causal`): per cell, the unit vector from the margin cell that won it toward the cell, in grid
    /// cells (x right, y down): the margin's normal there, read by [`structure::build_structure`]'s strike where the
    /// envelope is flat (the core and the plateau, study section 11.10 row 4). `[0, 0]` on a margin cell itself and on
    /// every cell no belt reached: no direction is a plausible stand-in there, and the strike's double-angle average
    /// gives a zero vector no weight. Empty without [`BeltInputs::causal`], so the switch-off belt stores nothing.
    pub normal: Vec<[f32; 2]>,
}

/// **The island arcs of one belt** (CB-4b), per cell, both empty off the front tier. An arc cell is one whose margin
/// section is mostly ocean-continent ([`ARC_OC_MIN`]); on every other cell `top_m` is `NAN` (a sentinel for "not an arc":
/// no number is a plausible stand-in) and `weight` is 0. Only arc cells can grow an island in [`join_envelope`], so a
/// collision, or a continental margin whose section is a blend, sprouts none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arcs {
    /// The top of the volcanic edifice standing on the arc's shelf, metres above the sea: the fold-free envelope `E` times
    /// the island noise's edifice factor ([`arc_isle_factor`]), less the shelf's depth ([`ARC_SHELF_M`]); negative where the
    /// noise is low (a pass between two islands) and positive where an island stands.
    pub top_m: Vec<f32>,
    /// How far the sea floor has risen onto the arc's shelf here, 0 to 1: a smoothstep of the fold-free `E` from half of
    /// [`ARC_SHELF_REF_M`] to all of it, so the shelf is as wide as the arc's own flank and fades out with the crest at
    /// the arc's ends.
    pub weight: Vec<f32>,
}

/// One margin point's cross-section, everything in km and metres.
#[derive(Clone, Copy, Debug)]
struct Section {
    /// 0: a collision; 1: an ocean-continent margin; between, blended along strike.
    oc: f64,
    crest_m: f64,
    core_km: f64,
    plateau_km: f64,
    /// The fold belt's width (zone `FOLD_BELT`, the pro-wedge's outer part).
    fold_km: f64,
    /// The pro-wedge's mean surface slope, m/km (its taper over its detachment, reach over its cover).
    fore_slope: f64,
    /// The upper plate's back slope, m/km.
    retro_slope: f64,
    basement: f64,
    trench_m: f64,
}

/// **The cross-section a margin point gets from its tectonics and its column** (Ruling KC D2, LB-2): a crest of
/// `crest_m`; the convergence `v_cm` (cm/yr) widening the core and, across the margin (`v_cm * cos_obl`), raising a
/// plateau; the obliquity narrowing every width ([`OBLIQUE_NARROW`]); the column's detachment setting the taper (salt
/// halves it and mirrors the back side) and its cover thickness the reach and the fold belt's width; `oc` the
/// ocean-continent share; `trench_m` the trench's depth.
fn section(crest_m: f64, v_cm: f64, cos_obl: f64, oc: f64, f: ColumnFactors, trench_m: f64) -> Section {
    let narrow = (1.0 - OBLIQUE_NARROW) + OBLIQUE_NARROW * cos_obl;
    let cover_t = ((f.cover_km - WEDGE_COVER_KM.0) / (WEDGE_COVER_KM.1 - WEDGE_COVER_KM.0)).clamp(0.0, 1.0);
    // The taper over the detachment (LB-2: salt halves it), the reach over the cover (thick reaches farther at the
    // same height, so its mean slope is lower).
    let taper = WEDGE_SLOPE_SHALE + (WEDGE_SLOPE_SALT - WEDGE_SLOPE_SHALE) * f.salt;
    let reach = COVER_REACH.0 + (COVER_REACH.1 - COVER_REACH.0) * cover_t;
    Section {
        oc,
        crest_m,
        core_km: narrow * (CORE_KM.0 + (CORE_KM.1 - CORE_KM.0) * smoothstep(CORE_CM.0, CORE_CM.1, v_cm)),
        plateau_km: narrow * PLATEAU_KM * smoothstep(PLATEAU_CM.0, PLATEAU_CM.1, v_cm * cos_obl),
        fold_km: narrow * (WEDGE_KM.0 + (WEDGE_KM.1 - WEDGE_KM.0) * cover_t) * (1.0 + SALT_WIDEN * f.salt),
        fore_slope: taper / reach,
        // Over salt the back side mirrors the front (both vergences); over shale it is `RETRO_K` steeper.
        retro_slope: taper * (RETRO_K - (RETRO_K - 1.0) * f.salt),
        basement: f.basement,
        trench_m,
    }
}

/// How far a section reaches from its margin, km, either way: past it nothing is drawn, and a pair's distance
/// transform covers its margin's box grown by the largest reach.
fn reach_km(s: &Section) -> f64 {
    let hc = s.core_km / 2.0;
    let fore = s.crest_m / s.fore_slope.max(1.0) + BASIN_SHARE * s.fold_km + ARCH_SPACING_KM * ARCH_ROWS;
    let back = s.plateau_km + s.crest_m / s.retro_slope.max(1.0);
    hc + ARC_TRENCH_KM + fore.max(back)
}

/// Descending from a height `top` (metres) into the foreland, `u` km past the point the descent starts: the pro-wedge
/// at its one taper (`fore_slope`) down to its toe, its inner part the internal zone and its outer `fold_km` the fold
/// belt, then the foreland basin; on a craton's cover (`basement`) a thick-skinned flank at [`BASEMENT_SLOPE_K`] times
/// the shale taper and basement-cored arches instead (blended by `basement`). `arch` is the along-strike arch noise at
/// the cell (0..1).
fn foreland(u: f64, top: f64, s: &Section, arch: f64) -> (f64, u8) {
    let thin = {
        let toe = top / s.fore_slope;
        let basin = BASIN_SHARE * s.fold_km;
        if u <= toe {
            (top - s.fore_slope * u, if u >= toe - s.fold_km { zone::FOLD_BELT } else { zone::INTERNAL })
        } else if u <= toe + basin {
            (-BASIN_DEPTH_M * js_sin(std::f64::consts::PI * (u - toe) / basin), zone::FORELAND_BASIN)
        } else {
            (0.0, zone::NONE)
        }
    };
    if s.basement <= 0.0 {
        return thin;
    }
    let thick = {
        let slope = BASEMENT_SLOPE_K * WEDGE_SLOPE_SHALE;
        let toe = top / slope;
        if u <= toe {
            (top - slope * u, zone::BASEMENT_ARCHES)
        } else if u <= toe + ARCH_SPACING_KM * ARCH_ROWS {
            // Rows of arches across strike, each a cos^4 bump half a spacing wide, broken into domes along strike.
            let v = (u - toe) / ARCH_SPACING_KM;
            let bump = js_cos(std::f64::consts::PI * (v - 0.5)).max(0.0).powi(4);
            (ARCH_SHARE * top * bump * arch, zone::BASEMENT_ARCHES)
        } else {
            (0.0, zone::NONE)
        }
    };
    let b = s.basement;
    let z = if b >= 0.5 { thick.1 } else { thin.1 };
    ((1.0 - b) * thin.0 + b * thick.0, z)
}

/// The upper plate's side, `u` km past the crest's edge, from a crest of `top` metres: down at the back slope to the
/// plateau (if any), the plateau, then the back slope again.
fn hinterland(u: f64, top: f64, s: &Section) -> (f64, u8) {
    let plat = if s.plateau_km > 0.0 { PLATEAU_SHARE * top } else { top };
    let step = (top - plat) / s.retro_slope;
    if u <= step {
        (top - s.retro_slope * u, zone::RETRO)
    } else if u <= step + s.plateau_km {
        (plat, zone::PLATEAU)
    } else {
        let h = plat - s.retro_slope * (u - step - s.plateau_km);
        if h > 0.0 { (h, zone::RETRO) } else { (0.0, zone::NONE) }
    }
}

/// A collision's cross-section at signed distance `x` km (positive toward the upper plate).
fn collision(x: f64, s: &Section, arch: f64) -> (f64, u8) {
    let hc = s.core_km / 2.0;
    if x.abs() <= hc {
        (s.crest_m, zone::CORE)
    } else if x < 0.0 {
        foreland(-x - hc, s.crest_m, s, arch)
    } else {
        hinterland(x - hc, s.crest_m, s)
    }
}

/// An ocean-continent margin's cross-section at signed distance `x` km (positive into the continent).
fn subduction(x: f64, s: &Section, arch: f64) -> (f64, u8) {
    let hc = s.core_km / 2.0;
    let (tw, toff) = TRENCH_KM;
    if x < 0.0 {
        let t = (x + toff) / tw;
        return (-s.trench_m * js_exp(-t * t), if -x <= toff + 2.0 * tw { zone::TRENCH } else { zone::NONE });
    }
    let arc0 = (ARC_TRENCH_KM - hc).max(1.0);
    if x <= arc0 {
        let fa = FOREARC_SHARE * s.crest_m;
        return (fa + (s.crest_m - fa) * x / arc0, zone::FOREARC);
    }
    if x <= ARC_TRENCH_KM + hc {
        return (s.crest_m, zone::CORE);
    }
    // Behind the arc: the plateau (if any), then the retro-arc wedge facing the craton.
    let u = x - ARC_TRENCH_KM - hc;
    if s.plateau_km > 0.0 {
        let plat = PLATEAU_SHARE * s.crest_m;
        let step = (s.crest_m - plat) / s.fore_slope;
        if u <= step {
            return (s.crest_m - s.fore_slope * u, zone::INTERNAL);
        }
        if u <= step + s.plateau_km {
            return (plat, zone::PLATEAU);
        }
        return foreland(u - step - s.plateau_km, plat, s, arch);
    }
    foreland(u, s.crest_m, s, arch)
}

/// The cross-section's height (metres) and zone at signed distance `x` km: the collision and ocean-continent forms
/// blended by `s.oc` (the zone of the larger share).
fn profile(x: f64, s: &Section, arch: f64) -> (f64, u8) {
    if s.oc <= 0.0 {
        return collision(x, s, arch);
    }
    if s.oc >= 1.0 {
        return subduction(x, s, arch);
    }
    let (a, za) = collision(x, s, arch);
    let (b, zb) = subduction(x, s, arch);
    ((1.0 - s.oc) * a + s.oc * b, if s.oc >= 0.5 { zb } else { za })
}

/// The other plate across a margin cell: its right, down, left and up neighbours in that order (x wrapped on a world
/// map), the first on another plate.
fn other_plate(i: usize, inp: &BeltInputs) -> Option<u16> {
    let (gw, gh) = (inp.gw, inp.gh);
    let (x, y) = (i % gw, i / gw);
    let a = inp.plate_id[i];
    let right = if x + 1 < gw { Some(i + 1) } else if inp.world { Some(y * gw) } else { None };
    let down = (y + 1 < gh).then(|| i + gw);
    let left = if x > 0 { Some(i - 1) } else if inp.world { Some(y * gw + gw - 1) } else { None };
    let up = (y > 0).then(|| i - gw);
    [right, down, left, up].into_iter().flatten().map(|j| inp.plate_id[j]).find(|&b| b != a)
}

/// Plate `b` re-expressed at its copy nearest plate `a` across a world map's seam (as `window_centre` does on the
/// planet), so the pair's normal is the one it has on the sphere.
fn near_copy(a: &Plate, b: &Plate, inp: &BeltInputs) -> Plate {
    let mut b = *b;
    if inp.world {
        let w = inp.gw as f64;
        b.x = a.x + ((b.x - a.x) - js_round((b.x - a.x) / w) * w);
    }
    b
}

/// The ocean-continent share of each margin cell, averaged over the pair's margin cells within [`OC_SMOOTH_KM`]
/// (bucketed by that distance), x wrapped on a world map.
fn smooth_along_margin(cells: &[usize], raw: &[f64], inp: &BeltInputs) -> Vec<f64> {
    let r = (OC_SMOOTH_KM / inp.frame.cell_km).max(1.0);
    mean_within(cells, &vec![r; cells.len()], cells, raw, inp)
}

/// **The mean of `vals` over the `pool` cells within `r[k]` cells of each target cell** `targets[k]` (bucketed by the
/// largest radius, x wrapped on a world map): [`smooth_along_margin`]'s average, with a radius per target (CB-2 reads
/// shares within each margin point's own section width). Each target must be one of the pool's cells, so at least one
/// cell is always counted (the `n.max(1.0)` is never reached with a well-formed call).
///
/// Must never: change [`smooth_along_margin`]'s arithmetic (the switch-off belt is bit-identical through it: one bucket
/// size, the same visiting order and the same sums when every radius is the same).
fn mean_within(targets: &[usize], r: &[f64], pool: &[usize], vals: &[f64], inp: &BeltInputs) -> Vec<f64> {
    let rb = r.iter().copied().fold(1.0f64, f64::max);
    let gw = inp.gw as f64;
    let key = |i: usize| (((i % inp.gw) as f64 / rb).floor() as i64, ((i / inp.gw) as f64 / rb).floor() as i64);
    let nbx = (gw / rb).ceil() as i64;
    let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (k, &i) in pool.iter().enumerate() {
        buckets.entry(key(i)).or_default().push(k);
    }
    targets
        .par_iter()
        .zip(r)
        .map(|(&i, &r)| {
            let (bx, by) = key(i);
            let (x, y) = ((i % inp.gw) as f64, (i / inp.gw) as f64);
            let (mut s, mut n) = (0.0f64, 0.0f64);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let mut kx = bx + dx;
                    if inp.world {
                        kx = kx.rem_euclid(nbx);
                    }
                    for &k in buckets.get(&(kx, by + dy)).map(Vec::as_slice).unwrap_or(&[]) {
                        let j = pool[k];
                        let mut ddx = (j % inp.gw) as f64 - x;
                        if inp.world {
                            ddx -= js_round(ddx / gw) * gw;
                        }
                        if js_hypot(ddx, (j / inp.gw) as f64 - y) <= r {
                            s += vals[k];
                            n += 1.0;
                        }
                    }
                }
            }
            s / n.max(1.0)
        })
        .collect()
}

/// **CB-2's along-strike culmination factor** at planet km `(xk, yk)`: `1 + CULMINATION_DEPTH * (1/2 - n)`, `n`
/// bilinear value noise (`cartalith_noise::vnoise`'s lattice hash and smoothstep) on a lattice of about
/// [`CULMINATION_KM`], wrapped round the planet in x so a world map has no seam at its date line. Mean 1 over the
/// planet; read in planet km, so every window gets the same factor at the same place.
fn culmination(xk: f64, yk: f64, seed: i32) -> f64 {
    let around = (crate::planet_window::PLANET_KM / CULMINATION_KM).round();
    let lattice = crate::planet_window::PLANET_KM / around;
    let (x, y) = (xk / lattice, yk / lattice);
    let (xf, yf) = (x.floor(), y.floor());
    let (u, v) = (x - xf, y - yf);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let (w, s) = (around as i64, seed ^ CULMINATION_SALT);
    let h = |i: f64, j: f64| cartalith_noise::hash((i as i64).rem_euclid(w) as i32, j as i32, s);
    let n = h(xf, yf) * (1.0 - u) * (1.0 - v) + h(xf + 1.0, yf) * u * (1.0 - v) + h(xf, yf + 1.0) * (1.0 - u) * v + h(xf + 1.0, yf + 1.0) * u * v;
    1.0 + CULMINATION_DEPTH * (0.5 - n)
}

/// **A section's width, km, toe to back foot with its plateau and its forearc left out**: the width CB-2 bounds
/// ([`SECTION_MAX_KM`]) and the length a crest plunges over at an end (study section 11.4: "The plunge length is the
/// section's own width there"). A collision: core, pro-wedge (a craton's thick-skinned flank by `basement`) and retro
/// slope; an ocean-continent margin: half the arc and the retro-arc wedge behind it (the forearc lies mostly under the
/// sea, between the trench and the arc); blended by the ocean-continent share. Linear in `s.crest_m`.
fn section_width_km(s: &Section) -> f64 {
    let fore = (1.0 - s.basement) * s.crest_m / s.fore_slope.max(1.0) + s.basement * s.crest_m / (BASEMENT_SLOPE_K * WEDGE_SLOPE_SHALE);
    let collision = s.core_km + fore + s.crest_m / s.retro_slope.max(1.0);
    let subduction = s.core_km / 2.0 + fore;
    (1.0 - s.oc) * collision + s.oc * subduction
}

/// **CB-2's sections of one margin** (owner Rulings KK and KM; study sections 11.1 stage 3 and 11.4): per margin cell,
/// the crest is the margin's own ([`SUMMIT_CREST_SHARE`] of the peak law at the pair's convergence `v_cm` and its
/// length on the planet `on.length_km`), times its culmination ([`culmination`]); lowered where the section would be
/// wider than [`SECTION_MAX_KM`] or a third of the margin's length ([`SECTION_LENGTH_SHARE`]); then plunged to zero over
/// the section's own width ([`section_width_km`]) toward each end: a junction with a third plate (`on.junctions_km`, read
/// on the planet, so an end outside the window still tapers the belt inside it), and the pair's boundary turning to a
/// type that is no margin (the upper plate's crust turning oceanic, or a transform), read as the share of the pair's
/// boundary cells within that width that are collision or ocean-continent cells (`pool`); and, on a collision cell
/// under the sea in `S0`, plunged from the coast crossing out to sea (the share of the margin's cells within that width
/// on land; an ocean-continent margin parallel to its coast does not plunge, by its share `oc`).
///
/// Returns the sections and the margin's [`MarginLine`].
///
/// Must never: read the map's strongest margin or the map's size (study section 11.2, rows 1 and 2), or a width in
/// cells except through the map's cell size.
#[allow(clippy::too_many_arguments)]
fn causal_sections(
    cz: &Causal,
    on: &crate::planet_window::PairOnPlanet,
    ids: &[usize],
    oc: &[f64],
    pool: &[(usize, bool)],
    v_cm: f64,
    cos_obl: f64,
    inp: &BeltInputs,
) -> (Vec<Section>, f64, f64) {
    let gw = inp.gw;
    // CB-4: the front tier reads the margin at no convergence (see [`Causal::front`]); `v_cm` only enters the summit and
    // the section's core and plateau, and a belt with no convergence left has `PEAK_BASE_M`, the narrowest core, no plateau.
    let v_cm = if cz.front { 0.0 } else { v_cm };
    let summit = (cz.summit)(v_cm, on.length_km);
    let target = SUMMIT_CREST_SHARE * summit;
    let bound = SECTION_MAX_KM.min(SECTION_LENGTH_SHARE * on.length_km);
    let period = crate::planet_window::PLANET_KM;
    // The crest after its culmination and its bound, and the section's width at it (the plunge length).
    let bounded: Vec<(f64, f64, ColumnFactors)> = ids
        .par_iter()
        .zip(oc)
        .map(|(&i, &oc)| {
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let f = factors_at(xk, yk, inp.seed);
            let crest = target * culmination(xk, yk, inp.seed);
            let w0 = section_width_km(&section(0.0, v_cm, cos_obl, oc, f, 0.0));
            let w = section_width_km(&section(crest, v_cm, cos_obl, oc, f, 0.0));
            // Linear in the crest: where the section is too wide, the crest that makes it exactly `bound` wide.
            let crest = if w > bound && w > w0 { (crest * (bound - w0) / (w - w0)).max(0.0) } else { crest };
            (crest, section_width_km(&section(crest, v_cm, cos_obl, oc, f, 0.0)), f)
        })
        .collect();
    let r: Vec<f64> = bounded.iter().map(|b| b.1 / inp.frame.cell_km).collect();
    let pool_ids: Vec<usize> = pool.iter().map(|p| p.0).collect();
    let typed = mean_within(ids, &r, &pool_ids, &pool.iter().map(|p| f64::from(u8::from(p.1))).collect::<Vec<_>>(), inp);
    let on_land = mean_within(ids, &r, ids, &ids.iter().map(|&i| f64::from(u8::from(!cz.sea[i]))).collect::<Vec<_>>(), inp);
    let sections: Vec<Section> = ids
        .par_iter()
        .enumerate()
        .map(|(k, &i)| {
            let (crest, width, f) = bounded[k];
            let (xk, yk) = inp.frame.km(i % gw, i / gw);
            let to_junction = on
                .junctions_km
                .iter()
                .map(|&(jx, jy)| {
                    let dx = xk - jx;
                    js_hypot(dx - period * (dx / period).round(), yk - jy)
                })
                .fold(f64::INFINITY, f64::min);
            // A straight boundary that stops being a margin `d` km away holds `(width + d) / (2 width)` margin cells
            // within `width`: this smoothstep is then `smoothstep(0, width, d)`, the plunge the study asks for.
            let end = smoothstep(0.0, width, to_junction).min(smoothstep(0.5, 1.0, typed[k]));
            let coast = if cz.sea[i] { oc[k] + (1.0 - oc[k]) * smoothstep(0.0, 0.5, on_land[k]) } else { 1.0 };
            let crest = crest * end * coast;
            section(crest, v_cm, cos_obl, oc[k], f, 0.75 * inp.trench_k * crest)
        })
        .collect();
    let mean = sections.iter().map(|s| s.crest_m).sum::<f64>() / sections.len().max(1) as f64;
    (sections, summit, mean)
}

/// One margin as [`build_belt`] draws it: a converging plate pair, which of the two is the upper plate, the unit
/// normal from `a`'s centre toward `b`'s (on a world map, `b`'s copy nearest `a`), and the cross-section of each of its
/// margin cells (`ids`, index order).
struct Margin {
    b: u16,
    upper: u16,
    lower: u16,
    nx: f64,
    ny: f64,
    ids: Vec<usize>,
    sections: Vec<Section>,
    /// BR-3: the unit direction plate `b`'s side moves along the strike relative to `a`'s (the shear's sense), and the
    /// fold axes' turn from the strike, radians: half the obliquity ([`EN_ECHELON_MAX_DEG`]).
    shear_dir: (f64, f64),
    theta: f64,
    /// CB-2: the margin as drawn; `None` without [`BeltInputs::causal`].
    line: Option<MarginLine>,
}

/// **The margins a belt is drawn on, and the scale its metres enter the orogeny field at** (the first half of
/// [`build_belt`], shared with [`window_reading`] so the KF gate reads the very sections the belt would draw): every
/// plate pair meeting at collision or ocean-continent cells and converging, with its upper plate and the section of each
/// of its margin cells. The second value is `T_PER_CREST * amp_max / peak` (orogeny units per metre); no margins when
/// no margin carries stress. With [`BeltInputs::causal`] (CB-2) each margin's sections come from [`causal_sections`]
/// instead (its own crest in metres; the map's strongest margin then sets only the orogeny units the relief stage
/// reads), and a pair the planet's grid does not see meet ([`crate::planet_window::PlanetMargins`]) draws no belt: its
/// boundary is shorter than a planet cell, so its length, and the bound of a third of it, are nothing.
///
/// Must never: depend on anything but `inp` (the gate and the belt must see one set of margins).
fn margins(inp: &BeltInputs) -> (Vec<Margin>, f64) {
    let (gw, n) = (inp.gw, inp.gw * inp.gh);
    // CB-4b: the front tier draws an island arc (ocean-ocean convergence, `btype::ARC_OO`) as the arc it is, and a
    // continental arc that runs on into one does not end there ([`Causal::front`]).
    let island_arcs = inp.causal.is_some_and(|c| c.front);
    // Margin cells by plate pair, in index order (a BTreeMap, so the pairs run in one order on every run).
    let mut pairs: BTreeMap<(u16, u16), Vec<(usize, u16)>> = BTreeMap::new();
    for i in 0..n {
        let t = inp.boundary_type[i];
        if t != btype::COLLISION && t != btype::SUBDUCTION_OC && !(island_arcs && t == btype::ARC_OO) {
            continue;
        }
        if let Some(b) = other_plate(i, inp) {
            let a = inp.plate_id[i];
            pairs.entry((a.min(b), a.max(b))).or_default().push((i, b));
        }
    }
    let amp_of = |cells: &[(usize, u16)]| cells.iter().map(|&(i, _)| (inp.stress[i] as f64).abs()).sum::<f64>() / cells.len().max(1) as f64;
    let amp_max = pairs.values().map(|c| amp_of(c)).fold(0.0f64, f64::max);
    if amp_max <= 0.0 {
        return (Vec::new(), 0.0);
    }
    let peak = inp.peak_m.max(1.0);
    let t_scale = T_PER_CREST * amp_max / peak;
    // CB-2: every boundary cell of each pair, flagged when it is a margin (collision or ocean-continent), for the
    // share that ends a margin where its boundary turns to another type.
    let mut pools: BTreeMap<(u16, u16), Vec<(usize, bool)>> = BTreeMap::new();
    if inp.causal.is_some() {
        for i in 0..n {
            let t = inp.boundary_type[i];
            if t == btype::NONE {
                continue;
            }
            if let Some(b) = other_plate(i, inp) {
                let a = inp.plate_id[i];
                let margin = t == btype::COLLISION || t == btype::SUBDUCTION_OC || (island_arcs && t == btype::ARC_OO);
                pools.entry((a.min(b), a.max(b))).or_default().push((i, margin));
            }
        }
    }

    let mut out = Vec::new();
    for (&(a, b), cells) in &pairs {
        let (pa, pb) = (inp.plates[a as usize], near_copy(&inp.plates[a as usize], &inp.plates[b as usize], inp));
        let (c, sh, _, _) = stress_edge(&pa, &pb, inp.vel);
        if c <= 0.0 {
            continue;
        }
        let v_cm = c * inp.cm_per_unit;
        let cos_obl = c / js_hypot(c, sh);
        let crest_m = peak * amp_of(cells) / amp_max;
        let (nx, ny) = {
            let (dx, dy) = (pb.x - pa.x, pb.y - pa.y);
            let l = js_hypot(dx, dy).max(1e-9);
            (dx / l, dy / l)
        };
        // The upper plate: on ocean-continent cells the continent's (majority vote); on a collision the plate
        // pushing less hard into the margin.
        let (mut vote_a, mut vote_b) = (0usize, 0usize);
        for &(i, other) in cells {
            if inp.boundary_type[i] == btype::SUBDUCTION_OC {
                let cont = if inp.crust[i] >= 0.0 { inp.plate_id[i] } else { other };
                if cont == a { vote_a += 1 } else { vote_b += 1 }
            }
        }
        let upper = if vote_a + vote_b > 0 {
            if vote_a >= vote_b { a } else { b }
        } else {
            let push_a = pa.vx * nx + pa.vy * ny;
            let push_b = -(pb.vx * nx + pb.vy * ny);
            if push_a > push_b { b } else { a }
        };
        let lower = if upper == a { b } else { a };
        let ids: Vec<usize> = cells.iter().map(|&(i, _)| i).collect();
        let oc_raw: Vec<f64> = cells
            .iter()
            .map(|&(i, other)| {
                let cont = if inp.crust[i] >= 0.0 { inp.plate_id[i] } else { other };
                let arc = match inp.boundary_type[i] {
                    btype::SUBDUCTION_OC => cont == upper,
                    // An island arc is all arc: no continent, so no collision share to blend with.
                    btype::ARC_OO => island_arcs,
                    _ => false,
                };
                f64::from(u8::from(arc))
            })
            .collect();
        let oc = smooth_along_margin(&ids, &oc_raw, inp);
        let (sections, line) = if let Some(cz) = &inp.causal {
            let Some(on) = cz.pairs.get(&(a, b)) else { continue };
            let (sections, summit_m, mean_crest_m) = causal_sections(cz, on, &ids, &oc, &pools[&(a, b)], v_cm, cos_obl, inp);
            let line = MarginLine {
                pair: (a, b),
                upper,
                v_cm,
                length_km: on.length_km,
                summit_m,
                crest_m: SUMMIT_CREST_SHARE * summit_m,
                mean_crest_m,
                cells: ids.len(),
            };
            (sections, Some(line))
        } else {
            let sections: Vec<Section> = ids
                .par_iter()
                .zip(&oc)
                .map(|(&i, &oc)| {
                    let (xk, yk) = inp.frame.km(i % gw, i / gw);
                    section(crest_m, v_cm, cos_obl, oc, factors_at(xk, yk, inp.seed), 0.75 * inp.trench_k * crest_m)
                })
                .collect();
            (sections, None)
        };
        // BR-3: `stress_edge`'s shear is `(va - vb)` along `t = (-ny, nx)`, so `b`'s side moves along `-sign(sh) t`;
        // the axes turn toward the stretching direction by half the obliquity `atan2(|sh|, c)`.
        let shear_dir = if sh > 0.0 { (ny, -nx) } else { (-ny, nx) };
        let theta = (0.5 * js_atan2(sh.abs(), c)).min(EN_ECHELON_MAX_DEG.to_radians());
        out.push(Margin { b, upper, lower, nx, ny, ids, sections, shear_dir, theta, line });
    }
    (out, t_scale)
}

/// **The belt field** (module doc): for each converging margin with continental crust on its upper plate, the
/// cross-section of [`profile`] at each cell's signed distance from it, combined over margins by the larger
/// magnitude. Returns the uplift in the orogeny field's units and each cell's zone. Collision and ocean-continent
/// margins only; island arcs, rifts and transforms are left to `build_orogeny_field`.
#[must_use]
pub fn build_belt(inp: &BeltInputs) -> Belt {
    let (gw, gh) = (inp.gw, inp.gh);
    let n = gw * gh;
    let mut uplift = vec![0f32; n];
    let mut zones = vec![zone::NONE; n];
    // BR-3: the fold field (metres) of the margin that won each cell, laid over the uplift after its smoothing blur
    // (which would erase a 5-12 km fold); empty with the folds off.
    let mut folds = if inp.folds { vec![0f32; n] } else { Vec::new() };
    // CB-4b: the ocean-continent share of the margin section that won each cell (front tier only), for the arc.
    let arcs = inp.causal.is_some_and(|c| c.front);
    let mut oc_at = if arcs { vec![0f32; n] } else { Vec::new() };
    // CB-6: the margin normal at each cell (`Belt::normal`), under the causal switch only.
    let causal = inp.causal.is_some();
    let warp = inp.causal.is_some_and(|c| c.warp);
    let mut normal = if causal { vec![[0f32; 2]; n] } else { Vec::new() };
    let (margins, t_scale) = margins(inp);
    let mut lines = Vec::new();
    for Margin { b, upper, lower, nx, ny, ids, sections, shear_dir, theta, line } in margins {
        lines.extend(line);
        let slot: HashMap<usize, usize> = ids.iter().enumerate().map(|(k, &i)| (i, k)).collect();
        let reach = sections.iter().map(reach_km).fold(0.0f64, f64::max);
        let rc = (reach / inp.frame.cell_km).ceil() as usize + 1;

        // The pair's box, grown by its reach (a world map's box is whole rows: x wraps).
        let (mut x0, mut x1, mut y0, mut y1) = (gw, 0usize, gh, 0usize);
        for &i in &ids {
            let (x, y) = (i % gw, i / gw);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        let (bx0, bx1) = if inp.world { (0, gw - 1) } else { (x0.saturating_sub(rc), (x1 + rc).min(gw - 1)) };
        let (by0, by1) = (y0.saturating_sub(rc), (y1 + rc).min(gh - 1));
        let (bw, bh) = (bx1 - bx0 + 1, by1 - by0 + 1);
        let mut mask = vec![0u8; bw * bh];
        for &i in &ids {
            mask[(i / gw - by0) * bw + (i % gw - bx0)] = 1;
        }
        let (dist, src) = labelled_boundary_distance(bw, bh, inp.world, &mask);
        let to_map = |k: usize| (k / bw + by0) * gw + (k % bw + bx0);

        // The section's parameters as smooth fields over the box (`SECTION_BLUR_KM`): each cell's nearest margin
        // point's value, blurred where a margin point reaches and divided by the blurred reach (a normalised
        // convolution, so the field does not sag toward zero at the reach's edge).
        let r = SECTION_BLUR_KM / inp.frame.cell_km;
        let weight = crate::gauss_blur(&src.iter().map(|&m| f32::from(u8::from(m != u32::MAX))).collect::<Vec<_>>(), r, bw, bh, inp.world);
        let spread = |f: fn(&Section) -> f64| -> Vec<f32> {
            let v: Vec<f32> =
                src.iter().map(|&m| if m == u32::MAX { 0.0 } else { f(&sections[slot[&to_map(m as usize)]]) as f32 }).collect();
            spread_field(&v, &weight, r, bw, bh, inp.world)
        };
        let p_oc = spread(|s| s.oc);
        let p_core = spread(|s| s.core_km);
        let p_plateau = spread(|s| s.plateau_km);
        let p_fold = spread(|s| s.fold_km);
        let p_fore = spread(|s| s.fore_slope);
        let p_retro = spread(|s| s.retro_slope);
        let p_basement = spread(|s| s.basement);
        // CB-2: the crest varies along the margin (culminations, ends, the coast), so it is spread like the rest; BR-2's
        // crest is one per margin and is read from the nearest margin point, as before.
        let p_crest = inp.causal.is_some().then(|| spread(|s| s.crest_m));
        // BR-3: the length of the margin piece each cell's nearest margin point lies on, spread like the section so
        // the fold weight it gates has no seam where the nearest point jumps between pieces (only with folds on).
        let p_piece = if inp.folds {
            let piece = margin_piece_km(&mask, bw, bh, inp.world, inp.frame.cell_km);
            let v: Vec<f32> = src.iter().map(|&m| if m == u32::MAX { 0.0 } else { piece[m as usize] }).collect();
            spread_field(&v, &weight, r, bw, bh, inp.world)
        } else {
            Vec::new()
        };

        let rows: Vec<(usize, Vec<(usize, f32, u8, f32, f32, [f32; 2])>)> = (0..bh)
            .into_par_iter()
            .map(|ry| {
                let mut out = Vec::new();
                for rx in 0..bw {
                    let k = ry * bw + rx;
                    if src[k] == u32::MAX {
                        continue;
                    }
                    let i = to_map(k);
                    // Ruling LA (ai): where the cell reads its section (`Causal::warp`). Bilinear at the box position
                    // moved by the warp (y clamped to the box, x wrapped on a world map, whose box is whole rows, and
                    // clamped otherwise); the cell's own reads where any of the four cells there is unreached. `kk` is
                    // the heaviest of the four, whose margin cell and plate the moved point takes.
                    let mut kk = k;
                    let mut corners: Option<[(usize, f64); 4]> = None;
                    let mut at_km = None;
                    if warp {
                        let (xk, yk) = inp.frame.km(i % gw, i / gw);
                        let (wx, wy) = crate::foreland::warp_km(xk, yk, inp.seed);
                        if let Some(c4) = warp_corners(rx, ry, (wx / inp.frame.cell_km, wy / inp.frame.cell_km), bw, bh, inp.world, &src) {
                            kk = c4.iter().fold(c4[0], |b, &c| if c.1 > b.1 { c } else { b }).0;
                            corners = Some(c4);
                            at_km = Some((xk + wx, yk + wy));
                        }
                    }
                    let rd = |f: &[f32]| -> f64 { corners.map_or(f64::from(f[k]), |c4| c4.iter().map(|&(q, w)| w * f64::from(f[q])).sum()) };
                    let m = to_map(src[kk] as usize);
                    let mut s = Section {
                        oc: rd(&p_oc),
                        core_km: rd(&p_core),
                        plateau_km: rd(&p_plateau),
                        fold_km: rd(&p_fold),
                        fore_slope: rd(&p_fore),
                        retro_slope: rd(&p_retro),
                        basement: rd(&p_basement),
                        ..sections[slot[&m]]
                    };
                    if let Some(pc) = &p_crest {
                        s.crest_m = rd(pc);
                        s.trench_m = 0.75 * inp.trench_k * s.crest_m;
                    }
                    let s = &s;
                    let d_km = (rd(&dist) + 0.5) * inp.frame.cell_km;
                    if d_km > reach_km(s) {
                        continue;
                    }
                    // The cell whose plate and place the side, the arch noise and the normal read: its own, or under
                    // the warp the moved point's heaviest cell.
                    let j = to_map(kk);
                    let pid = inp.plate_id[j];
                    let up = if pid == upper {
                        true
                    } else if pid == lower {
                        false
                    } else {
                        // A third plate: the side of the margin it lies on, along the pair's centre line.
                        let mut dx = (j % gw) as f64 - (m % gw) as f64;
                        if inp.world {
                            dx -= js_round(dx / gw as f64) * gw as f64;
                        }
                        let along = dx * nx + ((j / gw) as f64 - (m / gw) as f64) * ny;
                        (along > 0.0) == (upper == b)
                    };
                    let x = if up { d_km } else { -d_km };
                    let arch = if s.basement > 0.0 {
                        let (xk, yk) = at_km.unwrap_or_else(|| inp.frame.km(i % gw, i / gw));
                        smoothstep(0.45, 0.65, vnoise(xk / ARCH_STRIKE_KM, yk / ARCH_STRIKE_KM, inp.seed ^ ARCH_SALT))
                    } else {
                        0.0
                    };
                    let (h, z) = profile(x, s, arch);
                    let fold = if inp.folds {
                        // The fold phase reads the Euclidean distance to the margin cell the transform found (the
                        // chamfer metric is up to 8 % long on its diagonals, a wavelength at 100 km), and the column
                        // at the cell itself, as LB-4's rock does.
                        let mut ddx = (i % gw) as f64 - (m % gw) as f64;
                        if inp.world {
                            ddx -= js_round(ddx / gw as f64) * gw as f64;
                        }
                        let ddy = (i / gw) as f64 - (m / gw) as f64;
                        let (xk, yk) = inp.frame.km(i % gw, i / gw);
                        let col = factors_at(xk, yk, inp.seed);
                        let at = FoldAt {
                            d_km: (ddx * ddx + ddy * ddy).sqrt() * inp.frame.cell_km,
                            s_km: xk * shear_dir.0 + yk * shear_dir.1,
                            side: if up == (upper == b) { 1.0 } else { -1.0 },
                            theta,
                            xk,
                            yk,
                            competent_km: col.competent_km,
                            salt: col.salt,
                            top_m: h,
                            core_half_km: s.core_km / 2.0,
                            basement: s.basement,
                            piece_km: f64::from(p_piece[k]),
                        };
                        fold_relief(&at, inp.seed, inp.frame.cell_km)
                    } else {
                        0.0
                    };
                    // CB-6: the unit vector from the margin cell to this one (`Belt::normal`), `[0, 0]` on the margin.
                    let nrm = if causal {
                        let mut ddx = (j % gw) as f64 - (m % gw) as f64;
                        if inp.world {
                            ddx -= js_round(ddx / gw as f64) * gw as f64;
                        }
                        let ddy = (j / gw) as f64 - (m / gw) as f64;
                        let d = js_hypot(ddx, ddy);
                        if d > 0.0 { [(ddx / d) as f32, (ddy / d) as f32] } else { [0.0; 2] }
                    } else {
                        [0.0; 2]
                    };
                    out.push((i, (h * t_scale) as f32, z, fold as f32, s.oc as f32, nrm));
                }
                (ry, out)
            })
            .collect();
        for (_, out) in rows {
            for (i, v, z, f, oc, nrm) in out {
                if (v as f64).abs() > (uplift[i] as f64).abs() {
                    uplift[i] = v;
                    zones[i] = z;
                    if causal {
                        normal[i] = nrm;
                    }
                    if inp.folds {
                        folds[i] = f;
                    }
                    if arcs {
                        oc_at[i] = oc;
                    }
                }
            }
        }
    }
    let mut uplift = crate::gauss_blur(&uplift, SMOOTH_KM / inp.frame.cell_km, gw, gh, inp.world);
    // BR-3: the folds (metres) join after the blur, in the orogeny field's units; a cell with no fold keeps its value
    // bit for bit.
    for (u, &f) in uplift.iter_mut().zip(&folds) {
        if f != 0.0 {
            *u += (f64::from(f) * t_scale) as f32;
        }
    }
    let arc = if arcs { arc_field(&zones, &oc_at, &uplift, &folds, t_scale, inp) } else { Arcs::default() };
    Belt { uplift, zone: zones, fold: folds, t_scale, lines, arc, normal }
}

/// **The island noise at planet km `(xk, yk)`** (CB-4b), in `[0, 1]`: bilinear value noise of wavelength
/// [`ARC_ISLE_KM`], read in planet km so one place has one value in every window (bar CB-C4). Two lattices beat
/// (`n(L)` and `n(2.7 L)`, 2:1) so neither the islands' lengths nor their gaps are one number.
fn arc_isle_noise(xk: f64, yk: f64, seed: i32) -> f64 {
    let s = seed ^ ARC_ISLE_SALT;
    (2.0 * vnoise(xk / ARC_ISLE_KM, yk / ARC_ISLE_KM, s) + vnoise(xk / (2.7 * ARC_ISLE_KM), yk / (2.7 * ARC_ISLE_KM), s ^ 0x1f)) / 3.0
}

/// **The edifice factor of an arc cell** (CB-4b): [`ARC_ISLE_GAIN`]'s two ends over [`ARC_ISLE_BAND`] of the island noise.
/// Where it is low the arc is a drowned ridge on its shelf (a pass); where high a volcano stands over the sea. Must never
/// leave `ARC_ISLE_GAIN`'s range.
fn arc_isle_factor(noise: f64) -> f64 {
    ARC_ISLE_GAIN.0 + (ARC_ISLE_GAIN.1 - ARC_ISLE_GAIN.0) * smoothstep(ARC_ISLE_BAND.0, ARC_ISLE_BAND.1, noise)
}

/// **The crest gate's edge noise at planet km `(xk, yk)`** (CB-4b follow-up), in `[0, 1]`: bilinear value noise of
/// wavelength [`ARC_EDGE_NOISE_KM`] beaten with one 2.6 times finer, read in planet km so one place has one value in every
/// window (bar CB-C4). It moves the gate's edge ([`ARC_EDGE_JITTER`]) so an island's shore is not the blurred zone mask's
/// straight line. Must never read outside `[0, 1]` (the jitter is bounded by it).
fn arc_edge_noise(xk: f64, yk: f64, seed: i32) -> f64 {
    arc_rough(xk, yk, seed ^ ARC_EDGE_SALT)
}

/// **The roughness noise** the arcs' three raggedness terms read (the crest gate's edge, [`arc_edge_noise`]; the island
/// noise's warp and jitter, [`arc_island_factor`]) at planet km `(xk, yk)` and salted seed `s`, in `[0, 1]`: value noise of
/// wavelength [`ARC_EDGE_NOISE_KM`] beaten with one 2.6 times finer. Pure in planet km and `s`. Must never read outside `[0, 1]`.
fn arc_rough(xk: f64, yk: f64, s: i32) -> f64 {
    let fine = ARC_EDGE_NOISE_KM / 2.6;
    (2.0 * vnoise(xk / ARC_EDGE_NOISE_KM, yk / ARC_EDGE_NOISE_KM, s) + vnoise(xk / fine, yk / fine, s ^ 0x2b)) / 3.0
}

/// **The edifice factor at planet km `(xk, yk)`** (CB-4b second follow-up): [`arc_isle_factor`] of the island noise read at the
/// cell's position warped by [`ARC_WARP_KM`] and moved by [`ARC_ISLE_JITTER`], both from [`arc_rough`] and so ragged at a few
/// km. This is what ends an island along the arc and what tapers it, so it must not be a function of the lattice alone (a
/// straight-ended slab). Pure in planet km and the seed (bar CB-C4); stays inside [`ARC_ISLE_GAIN`]'s range.
fn arc_island_factor(xk: f64, yk: f64, seed: i32) -> f64 {
    let (wx, wy) = arc_warped(xk, yk, seed);
    arc_isle_factor(arc_isle_noise(wx, wy, seed) + arc_isle_jitter(xk, yk, seed))
}

/// **Where the island noise is read for the cell at planet km `(xk, yk)`** ([`ARC_WARP_KM`]): the position moved by up to that
/// much on each axis, by two independent [`arc_rough`] fields. Pure in planet km and the seed; never moves a cell farther
/// than [`ARC_WARP_KM`] on an axis.
fn arc_warped(xk: f64, yk: f64, seed: i32) -> (f64, f64) {
    let shift = |salt: i32| ARC_WARP_KM * (2.0 * arc_rough(xk, yk, seed ^ salt) - 1.0);
    (xk + shift(ARC_WARP_SALT_X), yk + shift(ARC_WARP_SALT_Y))
}

/// **What is added to the island noise's value at planet km `(xk, yk)`** ([`ARC_ISLE_JITTER`]): a signed [`arc_rough`] field,
/// within `+-ARC_ISLE_JITTER`. Pure in planet km and the seed.
fn arc_isle_jitter(xk: f64, yk: f64, seed: i32) -> f64 {
    ARC_ISLE_JITTER * (2.0 * arc_rough(xk, yk, seed ^ ARC_JITTER_SALT) - 1.0)
}

/// **[`Belt::arc`]**: for each cell the belt drew whose margin section is mostly ocean-continent ([`ARC_OC_MIN`]), the
/// edifice's top and the shelf weight ([`Arcs`]), from the envelope **without its folds** (`uplift` over `t_scale` less
/// `folds`, metres): a fold train is a thrust belt's, and on a volcanic arc it ran washboard stripes across the sea and
/// the islands (the first build, seeds 1 and 2 at 800 km). Read in planet km. Must never mark a cell no belt reaches.
fn arc_field(zones: &[u8], oc_at: &[f32], uplift: &[f32], folds: &[f32], t_scale: f64, inp: &BeltInputs) -> Arcs {
    let core: Vec<f32> = zones.iter().map(|&z| if z == zone::CORE { 1.0 } else { 0.0 }).collect();
    let crest = crate::gauss_blur(&core, 1.6 * ARC_EDGE_KM / inp.frame.cell_km, inp.gw, inp.gh, inp.world);
    let cell = |i: usize| -> (f32, f32) {
        if zones[i] == zone::NONE || f64::from(oc_at[i]) <= ARC_OC_MIN || t_scale <= 0.0 {
            return (f32::NAN, 0.0);
        }
        let e = f64::from(uplift[i]) / t_scale - folds.get(i).map_or(0.0, |&f| f64::from(f));
        let (xk, yk) = inp.frame.km(i % inp.gw, i / inp.gw);
        // Only the arc's crest grows an edifice (`ARC_EDGE_KM` says how far in): the forearc and the back slope stay a
        // shelf, so no forearc rises out of the sea (the first build raised 17 500 of them at 800 km, and the sea level).
        let n = arc_island_factor(xk, yk, inp.seed);
        // The gate's edge is jittered by a finer noise (`ARC_EDGE_JITTER`): ragged shores, unequal widths, pinched straits.
        let g = f64::from(crest[i]) + ARC_EDGE_JITTER * (2.0 * arc_edge_noise(xk, yk, inp.seed) - 1.0);
        let a = ARC_ISLE_GAIN.0 + (n - ARC_ISLE_GAIN.0) * smoothstep(ARC_CORE_BAND.0, ARC_CORE_BAND.1, g);
        ((e * a - ARC_SHELF_M) as f32, smoothstep(0.5 * ARC_SHELF_REF_M, ARC_SHELF_REF_M, e) as f32)
    };
    let (top_m, weight) = (0..zones.len()).into_par_iter().map(cell).unzip();
    Arcs { top_m, weight }
}

/// The window width, km, from which a map always draws its belts (owner Ruling KF, 2026-12-13: *"3200 km + planet
/// only"*, then amended for narrower windows; [`belts_on`]). The ruling's number, not a judgement.
pub const KF_ALWAYS_KM: f64 = 3200.0;
/// Below [`KF_ALWAYS_KM`], the least collision margin, km along the traced margin line, a window must show for its
/// belts to be drawn (Ruling KF's second amendment: *"new belts only where the map shows a wide enough stretch of
/// collision margin"*). The coordinator's starting value, about one LB-1 segment (`foreland::SEGMENT_KM`, 460 km);
/// a labelled judgement, calibrated on sheets (`docs/evidence/mountain-belt-kf-2026-12-13/README.md`).
pub const KF_MARGIN_KM: f64 = 400.0;
/// Below [`KF_ALWAYS_KM`], the widest belt, as a share of the window's width, that is drawn: a belt wider than this
/// fills the window instead of crossing it (the BR-2 evidence's 800 km windows, section 4: 300-500 km belts turned
/// most of the land to high ground). The coordinator's starting value; a labelled judgement, calibrated as
/// [`KF_MARGIN_KM`].
pub const KF_WIDTH_SHARE: f64 = 1.0 / 3.0;

/// **A section's full width across strike, km**: the high ground from the pro-wedge's toe through the crest to the
/// foot of the back slope (a collision: core, wedge, plateau, retro slope), or from the coast through the forearc
/// and the arc to the retro-arc wedge's toe (an ocean-continent margin), blended by the section's ocean-continent
/// share; a craton's foreland measured to its thick-skinned flank's toe. The foreland basin (a low) and the
/// basement arches in front of the flank (separate bumps) are not counted: they do not make the band that reads as
/// the belt. What [`belts_on`] compares with the window.
fn full_width_km(s: &Section) -> f64 {
    let fore = (1.0 - s.basement) * s.crest_m / s.fore_slope.max(1.0) + s.basement * s.crest_m / (BASEMENT_SLOPE_K * WEDGE_SLOPE_SHALE);
    let collision = s.core_km + fore + s.plateau_km + s.crest_m / s.retro_slope.max(1.0);
    let subduction = ARC_TRENCH_KM + s.core_km / 2.0 + s.plateau_km + fore;
    (1.0 - s.oc) * collision + s.oc * subduction
}

/// What a map shows of its collision margins, for Ruling KF's gate ([`belts_on`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowReading {
    /// The window's width, km: the full map's, whatever grid samples it (the New World preview's is coarser).
    pub window_km: f64,
    /// Collision margin inside the map, km: the traced margin lines' steps whose end lies on a collision cell, so a
    /// margin that is part collision and part arc counts its collision part only (the tracer's per-line tag would
    /// count all or none of it).
    pub collision_km: f64,
    /// The median of [`full_width_km`] over the collision cells' sections, km; `None` when no collision cell
    /// belongs to a converging margin (no belt width exists to compare).
    pub width_km: Option<f64>,
}

/// **Ruling KF's reading of a map**: how much collision margin it shows and how wide a belt it would draw there
/// (see [`WindowReading`]). `polylines` is the map's traced margin graph (`trace_boundaries`, tagged or not);
/// `window_km` the map's real width; the sections are the ones [`build_belt`] would draw ([`margins`]).
#[must_use]
pub fn window_reading(inp: &BeltInputs, polylines: &[crate::BoundaryPolyline], window_km: f64) -> WindowReading {
    let gw = inp.gw;
    let collision = |(x, y): (usize, usize)| inp.boundary_type[y * gw + x] == btype::COLLISION;
    let cells: f64 = polylines
        .iter()
        .flat_map(|pl| pl.pts.windows(2))
        .filter(|w| collision(w[1]))
        // `sqrt` of the squared step, not `hypot`: `sqrt` is correctly rounded on every platform, so the same seed
        // gives the same reading (and the same gate) on the desktop and on Android.
        .map(|w| ((w[1].0 as f64 - w[0].0 as f64).powi(2) + (w[1].1 as f64 - w[0].1 as f64).powi(2)).sqrt())
        .sum();
    let mut widths: Vec<f64> = margins(inp)
        .0
        .iter()
        .flat_map(|m| m.ids.iter().zip(&m.sections))
        .filter(|&(&i, _)| inp.boundary_type[i] == btype::COLLISION)
        .map(|(_, s)| full_width_km(s))
        .collect();
    let width_km = (!widths.is_empty()).then(|| {
        let k = widths.len() / 2;
        *widths.select_nth_unstable_by(k, f64::total_cmp).1
    });
    // `+ 0.0`: an empty sum is -0.0 in Rust, which would print as "-0 km".
    WindowReading { window_km, collision_km: cells * inp.frame.cell_km + 0.0, width_km }
}

/// **Ruling KF: whether a map with a planet frame draws BR-2's belts** (owner, 2026-12-13, with both amendments).
/// Always on the planet (a world map) and on windows of [`KF_ALWAYS_KM`] and wider. Below that, on only where the
/// window shows at least [`KF_MARGIN_KM`] of collision margin and the belt drawn there is no wider than
/// [`KF_WIDTH_SHARE`] of the window ([`window_reading`]); otherwise the map keeps `build_orogeny_field`'s stamps
/// (until BR-3, when the owner is asked again). A pure function of the map's own geometry: no random draw, so one seed
/// is always one world (the owner chose a rule over a seeded chance). `window_km` is the map's real width (the
/// engine's, never `cell_km * gw` recomputed: on a coarse grid that product can land a hair under 3 200).
///
/// Must never: read anything but its arguments, or compute the reading where the size alone decides.
#[must_use]
pub fn belts_on(inp: &BeltInputs, polylines: &[crate::BoundaryPolyline], window_km: f64) -> bool {
    if inp.world || window_km >= KF_ALWAYS_KM {
        return true;
    }
    let r = window_reading(inp, polylines, window_km);
    r.collision_km >= KF_MARGIN_KM && r.width_km.is_some_and(|w| w <= KF_WIDTH_SHARE * r.window_km)
}

/// **The length of the margin piece each margin cell lies on, km** (BR-3, [`FOLD_PIECE_KM`]): `mask`'s 8-connected
/// components (wrapping in x on a world map) and their cell counts times `cell_km`, per cell of the box (0 off the
/// margin). Must never: be read for anything but the fold field's weight (it over-counts a thick margin).
fn margin_piece_km(mask: &[u8], w: usize, h: usize, wrap: bool, cell_km: f64) -> Vec<f32> {
    let mut label = vec![u32::MAX; w * h];
    let mut out = vec![0.0f32; w * h];
    let mut stack = Vec::new();
    let mut members = Vec::new();
    for start in 0..w * h {
        if mask[start] == 0 || label[start] != u32::MAX {
            continue;
        }
        label[start] = start as u32;
        stack.push(start);
        members.clear();
        while let Some(k) = stack.pop() {
            members.push(k);
            let (x, y) = ((k % w) as i64, (k / w) as i64);
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (mut nx, ny) = (x + dx, y + dy);
                    if ny < 0 || ny >= h as i64 {
                        continue;
                    }
                    if wrap {
                        nx = nx.rem_euclid(w as i64);
                    } else if nx < 0 || nx >= w as i64 {
                        continue;
                    }
                    let n = ny as usize * w + nx as usize;
                    if mask[n] != 0 && label[n] == u32::MAX {
                        label[n] = start as u32;
                        stack.push(n);
                    }
                }
            }
        }
        let km = (members.len() as f64 * cell_km) as f32;
        for &k in &members {
            out[k] = km;
        }
    }
    out
}

/// A normalised convolution: `values` (zero where nothing reaches) blurred by `gauss_blur` at radius `r` cells and
/// divided by `weight`, the same blur of the reached mask, so a field spreads smoothly without sagging toward zero at
/// the edge of what reaches it. Zero where nothing reaches within the blur.
fn spread_field(values: &[f32], weight: &[f32], r: f64, w: usize, h: usize, wrap: bool) -> Vec<f32> {
    let b = crate::gauss_blur(values, r, w, h, wrap);
    b.iter().zip(weight).map(|(&x, &wt)| if wt > 1e-6 { x / wt } else { 0.0 }).collect()
}

/// The share of a land cell's height above the coast that a belt's depression (a foreland basin, a trench reaching
/// onto land) may not take away in [`keep_coast`]: it may lower the cell to a quarter of its old height above the
/// coast's level, never under it. Labelled judgement (a gradient, not a flat at the coast).
pub const COAST_FLOOR_SHARE: f32 = 0.25;

/// **The belt shapes the land; it does not move the coast** (BR-2, owner: "image quality must not get worse").
/// Stands in for `normalize_field` when a belt is drawn: `raw` is `compute_height`'s field with the belt, `raw0` the
/// same field without it, `sea_share` the share of cells the sea-level solve will put under the sea
/// (`1 - continentality`), `zone` the belt's zones ([`Belt::zone`]). The cells under the sea without the belt get
/// exactly the values `normalize_field(raw0)` gives them, but for the belt's core, which rises out of the sea where
/// the belt lifts it (a suture is the belt's highest ground, not a strait; an arc offshore is an island arc); every
/// other cell takes its height with the belt (floored at [`COAST_FLOOR_SHARE`] of its old height
/// above the coast's level), stretched so the coast's level keeps its value and the highest land reaches 1. The
/// World Structure solve bins its histogram over the field's min..max (`apply_world_structure_sea_level`), so with
/// the sea's numbers unchanged it puts the sea level and the coast where it would without the belt, and BR-1's coast
/// (its warp and fractal relief) survives.
///
/// Why: a world's land share is fixed, so a belt that raised 300-500 km of foreland and forearc out of the sea took
/// that land from the lowlands, whose coast then ran along a smooth contour of the belt (measured 2026-12-13 before
/// this rule: coast box-counting dimension 0.99-1.01 on three of five 800 km windows, against 1.05-1.18 without the
/// belt and Earth's 1.01-1.27; islands 55 -> 9 on 4242). Keeping the split in raw heights alone was not enough: the
/// belt's higher crest squeezed the lowlands in the min-max stretch, so the solve's bins were coarser at the coast
/// and land share drifted (0.302 -> 0.313 on 4242).
///
/// Must never: move a cell outside the core across the coast's level, or give a sea cell outside the core any value
/// but its belt-free one (the properties the test pins).
///
/// # Panics
/// If the fields differ in length or are empty.
pub fn keep_coast(raw: &[f32], raw0: &[f32], zone: &[u8], sea_share: f64) -> Vec<f32> {
    assert!(
        raw.len() == raw0.len() && zone.len() == raw0.len() && !raw0.is_empty(),
        "keep_coast: fields of {}, {} and {} cells",
        raw.len(),
        raw0.len(),
        zone.len()
    );
    let (coast, c0) = coast_level(raw0, sea_share);
    let lift = |h: f32, h0: f32| f64::from(h).max(coast + f64::from(COAST_FLOOR_SHARE) * (f64::from(h0) - coast));
    let shaped = |h0: f32, z: u8| f64::from(h0) >= coast || z == zone::CORE;
    let top = (0..raw.len()).filter(|&i| shaped(raw0[i], zone[i])).map(|i| lift(raw[i], raw0[i])).fold(coast, f64::max);
    let span = if top > coast { top - coast } else { 1.0 };
    let mut field = crate::normalize_field(raw0);
    field.par_iter_mut().zip(raw).zip(raw0).zip(zone).for_each(|(((f, &h), &h0), &z)| {
        if shaped(h0, z) {
            *f = (c0 + (1.0 - c0) * (lift(h, h0) - coast) / span) as f32;
        }
    });
    field
}

/// The coast's level in `raw0`'s units (its `sea_share` order statistic) and the same level as `normalize_field(raw0)`
/// puts it: what [`keep_coast`] and [`join_envelope`] hold fixed, so the World Structure solve puts the sea where it
/// would without the belt.
fn coast_level(raw0: &[f32], sea_share: f64) -> (f64, f64) {
    let n = raw0.len();
    let k = ((sea_share * n as f64).floor().max(0.0) as usize).min(n - 1);
    let mut order = raw0.to_vec();
    let coast = f64::from(*order.select_nth_unstable_by(k, f32::total_cmp).1);
    // The coast's value as `normalize_field(raw0)` puts it.
    let (mn, mx) = raw0.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(f64::from(v)), b.max(f64::from(v))));
    let range = if mx - mn == 0.0 { 1.0 } else { mx - mn };
    (coast, (coast - mn) / range)
}

/// `S0`'s sea per cell: whether `raw0` lies under the coast's level ([`coast_level`]), the cells [`join_envelope`]
/// keeps and a collision crest plunges over ([`Causal::sea`]).
///
/// # Panics
/// If `raw0` is empty.
#[must_use]
pub fn sea_of(raw0: &[f32], sea_share: f64) -> Vec<bool> {
    assert!(!raw0.is_empty(), "sea_of: an empty field");
    let (coast, _) = coast_level(raw0, sea_share);
    raw0.iter().map(|&h| f64::from(h) < coast).collect()
}

/// **The cells an island arc raised out of `S0`'s sea** (CB-4b, owner Ruling KR), for the engine's sea-level solve: a
/// cell under the coast in `S0` ([`sea_of`] at `sea_share`) that lies on an arc with weight ([`Arcs`]) and stands above
/// `c0` (the coast's level in the field's units, as [`ground_field`] returns it) in `field`, the joined field
/// ([`join_envelope`]).
///
/// Why: the arc's islands stand on an island arc's crust, not on the continent; a sea level solved with them counted as
/// land lifts the coast of every plain on the map (+0.1 on the sea level of 800 km seed 4, +45 000 cells over the coast
/// on seed 1) and the plains' metres fall against the belt-free world (bar B13b -32 to -45 %). The engine leaves these
/// cells out of the pool the exact solve reads, so the plains' sea level is the one the map would have without the
/// arc's islands.
///
/// Must never mark a cell that is on land in `S0`, or one that is off an arc (a collision core that emerged by CB-4's
/// rule keeps counting as land), or answer anything but all-false when `arc` is empty.
///
/// # Panics
/// If `raw0` is empty or `field` and `raw0` differ in length.
#[must_use]
pub fn arc_islands(raw0: &[f32], field: &[f32], arc: &Arcs, c0: f64, sea_share: f64) -> Vec<bool> {
    assert_eq!(field.len(), raw0.len(), "arc_islands: fields of {} and {} cells", field.len(), raw0.len());
    let sea = sea_of(raw0, sea_share);
    (0..raw0.len())
        .map(|i| sea[i] && arc.top_m.get(i).is_some_and(|t| t.is_finite()) && arc.weight[i] > 0.0 && f64::from(field[i]) > c0)
        .collect()
}

/// **The ground a causal belt's envelope stands on** (CB-2, under `tect.belt_causal`): the orogeny field `oro` that
/// `compute_height` reads, with the stamps taken off where the belt draws its zones, the zone mask blurred over
/// [`SMOOTH_KM`] so no step stands at a zone's edge. The belt replaces the stamps where it draws (BR-2's rule;
/// `compute_height`'s field took each cell from the larger of the two), but a margin the tracer tagged as another kind
/// keeps its stamp in `S0`, and the envelope added on top of it ran that stamp's trench down the crest (3 200 km 12345:
/// the height 1.7 km below the envelope along the suture, measured 2026-12-14). `zones` are [`Belt::zone`]'s codes.
///
/// Must never: change a cell farther than the blur's reach from every drawn zone, or raise a stamp.
pub fn ground_under(oro: &[f32], zones: &[u8], gw: usize, gh: usize, world: bool, cell_km: f64) -> Vec<f32> {
    let drawn: Vec<f32> = zones.iter().map(|&z| f32::from(u8::from(z != zone::NONE))).collect();
    let drawn = crate::gauss_blur(&drawn, SMOOTH_KM / cell_km, gw, gh, world);
    oro.iter().zip(&drawn).map(|(&s, &w)| s * (1.0 - w.clamp(0.0, 1.0))).collect()
}

/// `normalize_field(raw0)`'s linear map, `(min, range)`: a value `v` goes to `(v - min) / range` (a flat field's range
/// is 1, as there), so `under` and `S0` share one scale where [`join_envelope`] lifts a core cell out of `S0`'s sea.
/// (Land is read at the stamped field's scale since CB-3b, [`ground_field`].)
fn norm_map(raw0: &[f32]) -> (f64, f64) {
    let (mn, mx) = raw0.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(f64::from(v)), b.max(f64::from(v))));
    (mn, if mx - mn == 0.0 { 1.0 } else { mx - mn })
}

/// **Whether [`ground_field`] and [`join_envelope`] read a cell as ground** (the wall fix, owner Ruling KR's related
/// finding): a cell on land in `S0` (`h0` at or over the coast), or the belt's core under `S0`'s sea whose ground with the
/// stamps taken off (`under`) stands at or over the coast. The second kind is a cell `S0` sank under the sea only by a
/// stamp (a rift's or a trench's) that the belt replaces; the old coast ran through the core there. It is read as the
/// land it is, at the stamped field's scale and levelled with the rest ([`ground_field`], the engine's `level_land`),
/// so no step stands in the core where the coast ran: the 3 200 km 12345 core held a wall a median 736 m high between
/// these cells (read unlevelled, `S0`'s scale) and their levelled neighbours (measured 2026-12-15, README section 7).
/// Must never read a cell outside the core as ground, or one whose `under` is under the coast (an arc offshore).
fn on_ground(h0: f32, under: f32, z: u8, coast: f64) -> bool {
    f64::from(h0) >= coast || (z == zone::CORE && f64::from(under) >= coast)
}

/// **The ground under a causal belt, before the envelope joins it, and the sea level it is levelled against** (CB-3 and
/// CB-3b, under `tect.belt_causal`; owner Rulings KK item 2, KM O6 and KP (b); `MOUNTAIN_BELT_REALISM_STUDY.md` section
/// 11.1, stage 3, steps 1 and 2). `raw0` is `compute_height`'s field without the belt (`S0`), `under` the same with the
/// stamps taken off the cells the belt draws ([`ground_under`]; equal to `raw0` away from the belt), `sea_share` as
/// [`keep_coast`]'s, and `top` the highest value of the **stamped field** in the same units: `compute_height` over the
/// orogeny with every margin's old stamp, the collision and ocean-continent stamps the belt replaces included, the field
/// the map had with its old mountains (the belt-free world bar B13b compares with).
///
/// Returns the ground in `normalize_field(raw0)`'s units and the sea level in the same units. The sea level is the
/// coast's level ([`coast_level`]), the `sea_share` order statistic of `S0` (the study's "the sea level is solved once,
/// on `S0`"); a cell under the sea in `S0` keeps `normalize_field(raw0)`'s value. **Each cell on land in `S0` is read
/// at the stamped field's scale** (CB-3b, Ruling KP (b): "scale on the old field"): its height above the coast over
/// the stamped field's height above the coast, `c0 + (1 - c0) (u - coast) / (top - coast)` with `c0` the coast's level,
/// so a metre of plain is the metre it is in the stamped world (the finished world reads `(v - sea) / (1 - sea)` of its
/// peak), never under [`COAST_FLOOR_SHARE`] of its `S0` height above the coast at the same scale (a stamp taken off does
/// not sink land into the sea). A `top` under `S0`'s own highest value counts as that value, so the ground is never
/// stretched past `S0`'s own range; at `S0`'s own top the map is `normalize_field(raw0)`'s, CB-3's scale.
///
/// Why the stamped field's scale (CB-3b): CB-3 read the ground on `S0`'s own range, and `S0` has no collision crest, so
/// its top was the highest land with no belt (3 200 km 31337: the north edge, 4.1 km), every plain stood higher in the
/// field's units than in the stamped world, and the levelling carried that into metres: land with no belt stood 6-71 %
/// above the belt-free world's at 3 200 km (bar B13b). CB-3b's ablation on CB-3's worlds (its evidence README, section
/// 2) put the stretch before the levelling: with no levelling the same plains stood 26-231 % above, the levelling
/// (Rulings IH and II) took most of it back, and Ruling IL's keep share, a quarter of each cell's own height, carried
/// the rest into metres (-13 to +23 % with that share off). The engine
/// levels this ground (`hypsometry::remap_land_heights`, Rulings IH, II, IL and KI, fitted per map as Ruling KM O6 keeps
/// it) and only then adds the envelope ([`join_envelope`]), so no belt height passes through the levelling (study
/// section 11.2, row 3).
///
/// Must never: move a cell across the coast's level, give a cell under the sea in `S0` any value but its
/// `normalize_field(raw0)` one, or stand land higher than `S0`'s own range puts it.
///
/// # Panics
/// If the fields differ in length or are empty.
#[must_use]
pub fn ground_field(raw0: &[f32], under: &[f32], zone: &[u8], sea_share: f64, top: f32) -> (Vec<f32>, f64) {
    assert!(under.len() == raw0.len() && zone.len() == raw0.len() && !raw0.is_empty(), "ground_field: fields of {}, {} and {} cells", raw0.len(), under.len(), zone.len());
    let (coast, c0) = coast_level(raw0, sea_share);
    // The stamped field's height above the coast, never less than `S0`'s own (the ground is never stretched past it).
    let own_top = raw0.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let span = f64::from(top.max(own_top)) - coast;
    let span = if span > 0.0 { span } else { 1.0 };
    let at_scale = |v: f32| c0 + (1.0 - c0) * (f64::from(v) - coast) / span;
    let mut ground = crate::normalize_field(raw0);
    ground.par_iter_mut().zip(raw0).zip(under).zip(zone).for_each(|(((g, &h0), &u), &z)| {
        if on_ground(h0, u, z, coast) {
            *g = at_scale(u).max(c0 + f64::from(COAST_FLOOR_SHARE) * (at_scale(h0) - c0)) as f32;
        }
    });
    (ground, c0)
}

/// **The envelope joins the field in metres, after the normalisation and on the levelled ground** (CB-2 and CB-3, owner
/// Rulings KK and KM; study section 11.1, stage 3, step 3: "`S3 = L + E`. Nothing levels it afterwards"). Stands in for
/// [`keep_coast`] under `tect.belt_causal`: `raw0`, `under` and `sea_share` as [`ground_field`]'s, `ground` that
/// function's ground after the engine has levelled it (`L`), `env_m` the belt in metres ([`Belt::uplift`] over
/// [`Belt::t_scale`]), `zone` its zones, `peak_m` the world's metres at the top of the land range.
///
/// The field is `normalize_field(raw0)`, and each cell on land in `S0` takes `ground` with `env_m` on top in the field's
/// metres (`(1 - c0) / peak_m` field units a metre, `c0` the coast's level: the scale the finished world reads its
/// heights at, `(v - sea) / (1 - sea) * peak_m`; "on land" is [`on_ground`]'s), floored at [`COAST_FLOOR_SHARE`] of the ground's height above the
/// coast, so a foreland basin (a negative `env_m`) cannot take land into the sea. A cell under the sea in `S0` keeps
/// its value, unless it is the belt's core and the crest, on `under`, carries it above the coast (study section 11.1:
/// "a cell under the sea in `S0` keeps its height unless the crest itself stands above the sea there"); section 11.4's
/// islands where a plunging crest still stands above the sea.
///
/// **CB-4b (owner Ruling KR), the island arc**: at the front tier a sea cell on a drawn ocean-ocean or ocean-continent
/// arc ([`Arcs`], from [`build_belt`]) also rises, from its floor toward the arc's edifice top on the arc's shelf, by the
/// arc's weight: the stretches where the island noise ([`arc_isle_noise`]) is high stand above the coast as islands, the
/// rest stays a drowned shelf. `arc` is empty (the default) at every other tier, so nothing else moves.
///
/// Why: in `compute_height` the belt's metres are orogeny units, and `normalize_field` divides them by the map's own
/// range; added after it, a metre of the envelope is a metre on the map, whatever the map's size (Ruling KK). Added on
/// the levelled ground, the belt's heights never pass through the per-map levelling (CB-3).
///
/// Must never: move a cell other than the core or an arc's across the coast's level, or give a sea cell other than an
/// emerging core or an arc any value but its belt-free one.
///
/// # Panics
/// If the fields differ in length or are empty.
#[must_use]
pub fn join_envelope(raw0: &[f32], under: &[f32], ground: &[f32], env_m: &[f32], zone: &[u8], arc: &Arcs, sea_share: f64, peak_m: f64) -> Vec<f32> {
    assert!(
        env_m.len() == raw0.len() && under.len() == raw0.len() && ground.len() == raw0.len() && zone.len() == raw0.len() && !raw0.is_empty(),
        "join_envelope: fields of {}, {}, {}, {} and {} cells",
        raw0.len(),
        under.len(),
        ground.len(),
        env_m.len(),
        zone.len()
    );
    let (coast, c0) = coast_level(raw0, sea_share);
    let per_m = (1.0 - c0) / peak_m.max(1.0);
    let (mn, range) = norm_map(raw0);
    let mut field = crate::normalize_field(raw0);
    field.par_iter_mut().enumerate().zip(raw0).zip(under).zip(ground).zip(env_m).zip(zone).for_each(|((((((i, f), &h0), &u), &g), &e_m), &z)| {
        let e = f64::from(e_m) * per_m;
        if on_ground(h0, u, z, coast) {
            let g = f64::from(g);
            *f = (g + e).max(c0 + f64::from(COAST_FLOOR_SHARE) * (g - c0)) as f32;
        } else {
            let v = (f64::from(u) - mn) / range + e;
            // CB-4's rule: the core emerges where its crest carries it over the coast. Not on an island arc, whose
            // islands are the arc's own (below): on the arc this drew straight-edged slabs of fold stripes.
            let on_arc = arc.top_m.get(i).is_some_and(|a| a.is_finite());
            if z == zone::CORE && v > c0 && !on_arc {
                *f = v as f32;
            }
            // CB-4b: an arc's volcanic edifice stands on its shelf (not on the abyssal floor `under` reads), so the
            // islands rise where the island noise is high and a pass stays drowned where it is low.
            if let Some(&top_m) = arc.top_m.get(i).filter(|a| a.is_finite()) {
                // The sea floor rises onto the arc's shelf by `weight` of the way to the edifice's top; a cell off the
                // arc keeps its floor.
                let (cur, t) = (f64::from(*f), f64::from(arc.weight[i]));
                let top = c0 + f64::from(top_m) * per_m;
                if t > 0.0 && top > cur {
                    *f = (cur + t * (top - cur)) as f32;
                }
            }
        }
    });
    field
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: Ruling LA (ai)'s read point (bar G8 (c), extended to every section field and `E`): a cell reads its
    /// margin's box bilinearly at its position moved by the warp, y clamped to the box, x wrapped on a world map and
    /// clamped on a region, and its own values where any of the four cells there is unreached. MUTATIONS: the warp's
    /// amplitude to 0 (`(wx / cell_km, wy / cell_km)` as `(0.0, 0.0)` at the call site: every cell reads its own box
    /// cell, the study's `ZAMP`); the unreached fallback dropped (`.then_some(c4)` as `Some(c4)`); x not wrapped on a
    /// world map.
    #[test]
    fn a_cell_reads_its_section_at_its_warped_point() {
        let (bw, bh) = (6usize, 4usize);
        let mut src = vec![0u32; bw * bh];
        // A bilinear read at (2.25, 1.5): weights 0.375, 0.125, 0.375, 0.125 on (2,1), (3,1), (2,2), (3,2).
        let c4 = warp_corners(1, 1, (1.25, 0.5), bw, bh, false, &src).expect("all reached");
        let field: Vec<f64> = (0..bw * bh).map(|q| q as f64).collect();
        let v: f64 = c4.iter().map(|&(q, w)| w * field[q]).sum();
        assert!((v - (1.5 * bw as f64 + 2.25)).abs() < 1e-12, "a linear field read at the moved point: {v}");
        // y clamps to the box; x clamps on a region and wraps on a world map.
        let c = warp_corners(0, 3, (-3.0, 5.0), bw, bh, false, &src).expect("reached");
        assert!(c.iter().all(|&(q, w)| w == 0.0 || q == 3 * bw), "clamped to the corner cell: {c:?}");
        let c = warp_corners(0, 0, (-0.5, 0.0), bw, bh, true, &src).expect("reached");
        assert!(c.iter().any(|&(q, w)| q == bw - 1 && w == 0.5) && c.iter().any(|&(q, w)| q == 0 && w == 0.5), "wrapped: {c:?}");
        // One unreached corner: the cell keeps its own reads.
        src[2 * bw + 3] = u32::MAX;
        assert!(warp_corners(1, 1, (1.25, 0.5), bw, bh, false, &src).is_none(), "an unreached corner");
        // The warp moves a cell's read by up to 50 km: on 2 km cells, up to 25 cells.
        let (wx, wy) = crate::foreland::warp_km(5_000.0, 3_000.0, 4242);
        assert!(wx != 0.0 && wy != 0.0 && wx.abs() <= 50.0 && wy.abs() <= 50.0);
    }

    /// A section for the profile tests: a collision with a 6 km crest, a 60 km core, no plateau, a 100 km fold belt,
    /// the shale taper (34.9 m/km) and a retro side 1.5 times as steep (52.35 m/km).
    fn sec() -> Section {
        Section {
            oc: 0.0,
            crest_m: 6000.0,
            core_km: 60.0,
            plateau_km: 0.0,
            fold_km: 100.0,
            fore_slope: 34.9,
            retro_slope: 52.35,
            basement: 0.0,
            trench_m: 0.0,
        }
    }

    /// Protects: the collision's cross-section has its zones in order from the foreland to the hinterland, the
    /// pro-wedge falls at its taper (a literal: 2 degrees, 34.9 m/km) inside the fold belt, and the profile is
    /// continuous across every zone edge (no cliff between zones): sampled every 0.5 km, no step over the section's
    /// steepest slope (the retro side's 52.35 m/km) times 0.5 km. MUTATION: the pro-wedge's
    /// `top - s.fore_slope * u` as `top` leaves a cliff at the toe.
    #[test]
    fn the_collision_section_runs_basin_wedge_core_retro() {
        let s = sec();
        let order: Vec<u8> = (-400..=200)
            .map(|k| profile(k as f64, &s, 0.0).1)
            .fold(Vec::new(), |mut v, z| {
                if v.last() != Some(&z) {
                    v.push(z);
                }
                v
            });
        assert_eq!(
            order,
            vec![zone::NONE, zone::FORELAND_BASIN, zone::FOLD_BELT, zone::INTERNAL, zone::CORE, zone::RETRO, zone::NONE]
        );
        // Inside the fold belt (its toe is 30 + 6000 / 34.9 = 201.9 km out): 34.9 m per km.
        assert_eq!(profile(-150.0, &s, 0.0).1, zone::FOLD_BELT);
        let slope = profile(-150.0, &s, 0.0).0 - profile(-151.0, &s, 0.0).0;
        assert!((slope - 34.9).abs() < 1e-6, "{slope}");
        let mut prev = profile(-500.0, &s, 0.0).0;
        for k in -999..=600 {
            let h = profile(k as f64 * 0.5, &s, 0.0).0;
            assert!((h - prev).abs() <= 52.35 * 0.5 + 1e-6, "step at {} km: {prev} -> {h}", k as f64 * 0.5);
            prev = h;
        }
    }

    /// Protects: a craton's cover replaces the fold belt by basement-cored arches (zone and relief), and a section's
    /// back side falls at its own retro slope (over salt the pro-wedge's 17.5 m/km). MUTATION: the arches' bump
    /// `ARCH_SHARE * top * bump * arch` as `0.0` leaves the craton's foreland flat.
    #[test]
    fn salt_and_basement_change_the_section() {
        let mut s = sec();
        s.fore_slope = WEDGE_SLOPE_SALT;
        s.retro_slope = WEDGE_SLOPE_SALT;
        let back = profile(31.0, &s, 0.0).0 - profile(32.0, &s, 0.0).0;
        assert!((back - 17.5).abs() < 1e-6, "back slope over salt {back}");
        let mut b = sec();
        b.basement = 1.0;
        let zs: Vec<u8> = (-500..-30).map(|k| profile(k as f64, &b, 1.0).1).collect();
        assert!(zs.contains(&zone::BASEMENT_ARCHES) && !zs.contains(&zone::FOLD_BELT), "{zs:?}");
        // Past the thick-skinned flank's toe (30 km of half core plus 6000 / 69.8 = 86 km): the arches alone.
        let arches = (-400..-130).map(|k| profile(k as f64, &b, 1.0).0).fold(0.0f64, f64::max);
        assert!(arches > 0.3 * 6000.0, "an arch stands {arches} m");
    }

    /// Protects: LB-2, the column read into the section, as literals: over shale the pro-wedge's taper is 34.9 m/km
    /// and the back side 1.5 times it; over salt both are 17.5 (McQuarrie 2004's 1 degree, both vergences); a thick
    /// cover (12 km) reaches 1.35 / 0.75 = 1.8 times as far as a thin one (2 km) at the same height and runs a
    /// 150 km fold belt against 40; a fast head-on margin (6.5 cm/yr) gets a 250 km plateau and a slow one (2 cm/yr)
    /// none. MUTATION: `taper / reach` as `taper` makes the thick and thin covers' slopes equal.
    #[test]
    fn the_column_and_the_convergence_shape_the_section() {
        let col = |cover_km: f64, salt: f64| ColumnFactors { cover_km, salt, basement: 0.0, competent_km: 0.3 };
        let shale = section(6000.0, 2.0, 1.0, 0.0, col(12.0, 0.0), 0.0);
        let salt = section(6000.0, 2.0, 1.0, 0.0, col(12.0, 1.0), 0.0);
        assert!((shale.fore_slope - 34.9 / 1.35).abs() < 1e-9 && (shale.retro_slope - 52.35).abs() < 1e-9, "{shale:?}");
        assert!((salt.fore_slope - 17.5 / 1.35).abs() < 1e-9 && (salt.retro_slope - 17.5).abs() < 1e-9, "{salt:?}");
        let thin = section(6000.0, 2.0, 1.0, 0.0, col(2.0, 0.0), 0.0);
        assert!((thin.fore_slope / shale.fore_slope - 1.8).abs() < 1e-9, "{thin:?}");
        assert_eq!((thin.fold_km, shale.fold_km), (40.0, 150.0));
        assert_eq!(shale.plateau_km, 0.0);
        assert!((section(6000.0, 6.5, 1.0, 0.0, col(12.0, 0.0), 0.0).plateau_km - 250.0).abs() < 1e-9);
    }

    /// Protects: the ocean-continent cross-section: a trench seaward (negative), the arc crest `ARC_TRENCH_KM` inland,
    /// and the forearc between rising from the coast. MUTATION: `ARC_TRENCH_KM` 0.0 puts the crest on the coast.
    #[test]
    fn the_subduction_section_has_trench_forearc_arc() {
        let mut s = sec();
        s.oc = 1.0;
        s.trench_m = 4000.0;
        assert!(profile(-40.0, &s, 0.0).0 < -3000.0, "the trench");
        assert_eq!(profile(-40.0, &s, 0.0).1, zone::TRENCH);
        assert_eq!(profile(60.0, &s, 0.0).1, zone::FOREARC);
        assert_eq!(profile(160.0, &s, 0.0), (6000.0, zone::CORE));
        assert!(profile(5.0, &s, 0.0).0 < profile(100.0, &s, 0.0).0, "the forearc rises inland");
    }

    /// Two plates meeting at x = 40 on an 80 x 40 map of 10 km cells, both continental, closing head-on; plate 0 on
    /// the left moves right (it pushes harder, so it is the lower plate and the foreland is on the left).
    fn two_plates() -> (Vec<u16>, [Plate; 2], Vec<u8>) {
        let (gw, gh) = (80usize, 40usize);
        let plates = [
            Plate { x: 20.0, y: 20.0, vx: 1.0, vy: 0.0, base: 0.8 },
            Plate { x: 60.0, y: 20.0, vx: -0.2, vy: 0.0, base: 0.8 },
        ];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 40)).collect();
        let bt: Vec<u8> = (0..gw * gh).map(|i| if i % gw == 39 || i % gw == 40 { btype::COLLISION } else { btype::NONE }).collect();
        (id, plates, bt)
    }

    /// Protects: the side comes from the plates (cause C4), not from any walk direction: the plateau and the back
    /// slope sit on the upper plate (the one pushing less), the fold belt on the lower; swapping the plates' speeds
    /// swaps the sides. MUTATION: `if push_a > push_b { b } else { a }` with its arms swapped puts the plateau on the
    /// lower plate.
    #[test]
    fn the_upper_plate_carries_the_hinterland() {
        let (gw, gh) = (80usize, 40usize);
        let (id, plates, bt) = two_plates();
        let crust = vec![0.8f32; gw * gh];
        let stress = vec![0.5f32; gw * gh];
        let inp = |plates: &[Plate]| -> Belt {
            build_belt(&BeltInputs {
                gw,
                gh,
                world: false,
                frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
                seed: 12345,
                plate_id: &id,
                plates,
                vel: 2.0,
                cm_per_unit: 2.0,
                crust: &crust,
                boundary_type: &bt,
                stress: &stress,
                peak_m: 6000.0,
                trench_k: 1.0,
                folds: false,
                causal: None,
            })
        };
        let belt = inp(&plates);
        let row = 20 * gw;
        let zs: Vec<u8> = (0..gw).map(|x| belt.zone[row + x]).collect();
        assert!(zs[..35].contains(&zone::FOLD_BELT) || zs[..35].contains(&zone::BASEMENT_ARCHES), "{zs:?}");
        assert!(zs[45..].contains(&zone::PLATEAU) || zs[45..].contains(&zone::RETRO), "{zs:?}");
        assert!(!zs[45..].contains(&zone::FOLD_BELT), "{zs:?}");
        // The other plate pushes harder: the sides swap.
        let swapped = [Plate { vx: 0.2, ..plates[0] }, Plate { vx: -1.0, ..plates[1] }];
        let belt = inp(&swapped);
        let zs: Vec<u8> = (0..gw).map(|x| belt.zone[row + x]).collect();
        assert!(!zs[..35].contains(&zone::FOLD_BELT), "{zs:?}");
        assert!(zs[45..].contains(&zone::FOLD_BELT) || zs[45..].contains(&zone::BASEMENT_ARCHES), "{zs:?}");
    }

    /// Protects: [`keep_coast`] keeps the land/sea split and the sea's numbers: the cells under the coast's level
    /// get exactly their belt-free normalised values, the land is stretched from the coast's value to 1, and a basin
    /// cannot sink a land cell under the coast (it stops at a quarter of its height above it); only the core may rise
    /// out of the sea. MUTATION: `f64::from(h0) >= coast || z == zone::CORE` as `true` lets the belt reshape the sea.
    #[test]
    fn the_belt_does_not_move_the_coast() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32).collect();
        let mut raw: Vec<f32> = raw0.iter().map(|&h| h + 5.0).collect();
        raw[7] = -3.0;
        let mut zones = vec![zone::FOLD_BELT; 10];
        zones[3] = zone::CORE;
        let f = keep_coast(&raw, &raw0, &zones, 0.6);
        let f0 = crate::normalize_field(&raw0);
        assert_eq!((&f[..3], &f[4..6]), (&f0[..3], &f0[4..6]), "the sea keeps its numbers");
        assert!(f[3] > f[5] && (f64::from(f[3]) - (6.0 / 9.0 + (3.0 / 9.0) * 2.0 / 8.0)).abs() < 1e-6, "the core rises: {f:?}");
        let c0 = 6.0 / 9.0;
        // The land with the belt runs from the coast (6) to 14: a span of 8.
        assert!((f64::from(f[9]) - 1.0).abs() < 1e-6, "{f:?}");
        assert!((f64::from(f[6]) - (c0 + (1.0 - c0) * 5.0 / 8.0)).abs() < 1e-6, "{f:?}");
        assert!((f64::from(f[7]) - (c0 + (1.0 - c0) * 0.25 / 8.0)).abs() < 1e-6, "a basin stops above the coast: {f:?}");
        assert!(f[6..].iter().all(|&v| v > f[5]), "{f:?}");
    }

    /// Protects: [`spread_field`] turns a step in a section parameter (two margin points' values meeting at a Voronoi
    /// edge) into a ramp, keeps a constant field constant, and does not sag at the edge of the reach. MUTATION:
    /// `crate::gauss_blur(values, r, w, h, wrap)` as `values.to_vec()` leaves the step.
    #[test]
    fn a_section_parameter_spreads_without_a_step() {
        let (w, h) = (60usize, 10usize);
        let reached: Vec<f32> = (0..w * h).map(|i| f32::from(u8::from(i % w < 50))).collect();
        let weight = crate::gauss_blur(&reached, 8.0, w, h, false);
        let step: Vec<f32> = (0..w * h).map(|i| if i % w >= 50 { 0.0 } else if i % w < 25 { 1.0 } else { 3.0 }).collect();
        let f = spread_field(&step, &weight, 8.0, w, h, false);
        let row = &f[5 * w..6 * w];
        let jump = row[..50].windows(2).map(|p| (p[1] - p[0]).abs()).fold(0.0f32, f32::max);
        assert!(jump < 0.4, "the step of 2 is spread: largest jump {jump}");
        assert!((row[2] - 1.0).abs() < 1e-3 && (row[48] - 3.0).abs() < 1e-3, "no sag at either end: {row:?}");
    }

    /// Protects: a section's full width across strike ([`full_width_km`], what Ruling KF's gate compares with the
    /// window), as literals on the profile fixture: a collision is its 60 km core, the pro-wedge to its toe
    /// (6000 / 34.9 = 171.92 km) and the back slope to its foot (6000 / 52.35 = 114.61 km), 346.53 km; a 100 km plateau
    /// adds 100; an ocean-continent margin is the forearc and half the arc (160 + 30) plus the retro-arc wedge
    /// (171.92), 361.92 km. MUTATION: dropping `s.crest_m / s.retro_slope.max(1.0)` takes 114.61 km off the collision.
    #[test]
    fn a_sections_full_width_runs_toe_to_foot() {
        let s = sec();
        assert!((full_width_km(&s) - 346.53).abs() < 0.01, "{}", full_width_km(&s));
        let plateau = Section { plateau_km: 100.0, ..s };
        assert!((full_width_km(&plateau) - 446.53).abs() < 0.01, "{}", full_width_km(&plateau));
        let oc = Section { oc: 1.0, ..s };
        assert!((full_width_km(&oc) - 361.92).abs() < 0.01, "{}", full_width_km(&oc));
    }

    /// Protects: Ruling KF's gate ([`belts_on`]): the planet and windows of 3 200 km and wider always draw the belts;
    /// a narrower window only with at least 400 km of collision margin on its traced lines AND a belt no wider than a
    /// third of it; and the reading counts collision steps only. On the two-plate fixture (10 km cells, an 800 km
    /// window, a 590 km collision line, closing slowly enough for no plateau), a 6 km crest's belt is wider than
    /// 800 / 3 km, so off; a 2 km crest's is narrower, so on; with a 300 km line, off; the same 6 km belt at 3 200 km or on the planet, on. MUTATIONS:
    /// `KF_MARGIN_KM` 400 as 0 turns the 300 km case on; `KF_WIDTH_SHARE` as 1.0 the wide case; `KF_ALWAYS_KM` 3 200
    /// as 1e9 turns the 3 200 km case off.
    #[test]
    fn the_kf_gate_reads_margin_length_and_belt_width() {
        let (gw, gh) = (80usize, 60usize);
        let plates = [
            Plate { x: 20.0, y: 30.0, vx: 1.0, vy: 0.0, base: 0.8 },
            Plate { x: 60.0, y: 30.0, vx: -0.2, vy: 0.0, base: 0.8 },
        ];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 40)).collect();
        let bt: Vec<u8> = (0..gw * gh).map(|i| if i % gw == 39 || i % gw == 40 { btype::COLLISION } else { btype::NONE }).collect();
        let crust = vec![0.8f32; gw * gh];
        let stress = vec![0.5f32; gw * gh];
        let line = |rows: usize| crate::BoundaryPolyline {
            pts: (0..rows).map(|y| (39usize, y)).collect(),
            length: (rows - 1) as f64,
            closed: false,
            curvature: 0.0,
            kind: btype::COLLISION,
        };
        let gate = |peak_m: f64, world: bool, rows: usize, window_km: f64| -> (bool, WindowReading) {
            let inp = BeltInputs {
                gw,
                gh,
                world,
                frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
                seed: 12345,
                plate_id: &id,
                plates: &plates,
                vel: 0.5,
                cm_per_unit: 2.0,
                crust: &crust,
                boundary_type: &bt,
                stress: &stress,
                peak_m,
                trench_k: 1.0,
                folds: false,
                causal: None,
            };
            let pl = [line(rows)];
            (belts_on(&inp, &pl, window_km), window_reading(&inp, &pl, window_km))
        };
        let (on, r) = gate(6000.0, false, 60, 800.0);
        assert!((r.collision_km - 590.0).abs() < 1e-9, "{r:?}");
        assert!(!on && r.width_km.is_some_and(|w| w > 800.0 / 3.0), "a 6 km crest's belt fills an 800 km window: {r:?}");
        let (on, r) = gate(2000.0, false, 60, 800.0);
        assert!(on && r.width_km.is_some_and(|w| w <= 800.0 / 3.0), "a 2 km crest's belt crosses it: {r:?}");
        let (on, r) = gate(2000.0, false, 31, 800.0);
        assert!(!on && (r.collision_km - 300.0).abs() < 1e-9, "300 km of margin is too little: {r:?}");
        assert!(gate(6000.0, false, 31, 3200.0).0, "3 200 km windows always draw their belts");
        assert!(gate(6000.0, true, 31, 800.0).0, "the planet always draws its belts");
        // A line with no collision cell under it: no margin, and the width is absent, not zero.
        let none = [crate::BoundaryPolyline { pts: vec![(10, 0), (10, 1)], length: 1.0, closed: false, curvature: 0.0, kind: btype::NONE }];
        let inp = BeltInputs {
            gw,
            gh,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
            seed: 12345,
            plate_id: &id,
            plates: &plates,
            vel: 2.0,
            cm_per_unit: 2.0,
            crust: &crust,
            boundary_type: &vec![btype::NONE; gw * gh],
            stress: &stress,
            peak_m: 6000.0,
            trench_k: 1.0,
            folds: false,
            causal: None,
        };
        assert_eq!(window_reading(&inp, &none, 800.0), WindowReading { window_km: 800.0, collision_km: 0.0, width_km: None });
    }

    /// Protects: on an ocean-continent margin the continent is the upper plate by its crust, whichever plate pushes
    /// harder: the trench lies on the ocean, the forearc and the arc on the continent, and swapping which side is the
    /// ocean swaps them. MUTATION: `if vote_a >= vote_b { a } else { b }` with its arms swapped puts the arc on the
    /// ocean.
    #[test]
    fn the_continent_overrides_an_ocean() {
        let (gw, gh) = (80usize, 40usize);
        let (id, plates, _) = two_plates();
        let bt: Vec<u8> =
            (0..gw * gh).map(|i| if i % gw == 39 || i % gw == 40 { btype::SUBDUCTION_OC } else { btype::NONE }).collect();
        let stress = vec![0.5f32; gw * gh];
        let zones = |ocean_left: bool| -> Vec<u8> {
            let crust: Vec<f32> = (0..gw * gh).map(|i| if (i % gw < 40) == ocean_left { -0.5 } else { 0.8 }).collect();
            let belt = build_belt(&BeltInputs {
                gw,
                gh,
                world: false,
                frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
                seed: 12345,
                plate_id: &id,
                plates: &plates,
                vel: 2.0,
                cm_per_unit: 2.0,
                crust: &crust,
                boundary_type: &bt,
                stress: &stress,
                peak_m: 6000.0,
                trench_k: 1.0,
                folds: false,
                causal: None,
            });
            (0..gw).map(|x| belt.zone[20 * gw + x]).collect()
        };
        let zs = zones(true);
        assert!(zs[..40].contains(&zone::TRENCH) && zs[40..].contains(&zone::FOREARC), "{zs:?}");
        let zs = zones(false);
        assert!(zs[40..].contains(&zone::TRENCH) && zs[..40].contains(&zone::FOREARC), "{zs:?}");
    }

    /// Protects: LB-3's wavelength law as literals: 27 times the competent member (Currie et al. 1962), so a 0.3 km
    /// member folds at 8.1 km, and over salt 1.15 times that, 9.315 km. MUTATION: `FOLD_PER_COMPETENT` 27 as 20 gives
    /// 6.0 km.
    #[test]
    fn the_fold_wavelength_is_27_times_the_member() {
        assert!((fold_wavelength_km(0.3, 0.0) - 8.1).abs() < 1e-9, "{}", fold_wavelength_km(0.3, 0.0));
        assert!((fold_wavelength_km(0.3, 1.0) - 9.315).abs() < 1e-9, "{}", fold_wavelength_km(0.3, 1.0));
    }

    /// Protects: the fold's two styles. Over shale the crest sits at 0.65 of the wavelength from the syncline nearer
    /// the margin, so the limb facing away from the margin (the forelimb) is the steeper: the profile is 1 at 0.65, and
    /// half height lies 0.325 behind the crest's syncline but only 0.175 before the next. Over salt a box fold: within
    /// 0.15 of a wavelength of its crest it stays above 0.99, where the shale fold is already under 0.6; where the grid
    /// cannot resolve the box (`sharp` 0) the salt fold is the symmetric cosine (0.5 at a quarter wavelength), and
    /// [`fold_relief`] squares it only at [`BOX_MIN_CELLS`]. MUTATIONS: `FORELIMB_SHARE` 0.35 as 0.5 makes the shale
    /// fold symmetric (half height at 0.25 and 0.75); the box's `smoothstep` dropped leaves the salt fold round;
    /// `BOX_MIN_CELLS` as (0.0, 0.1) squares the folds on a 3 200 km map's grid.
    #[test]
    fn a_shale_fold_verges_and_a_salt_fold_is_a_box() {
        assert!((fold_profile(0.65, 0.0, 1.0) - 1.0).abs() < 1e-12);
        assert!((fold_profile(0.325, 0.0, 1.0) - 0.5).abs() < 1e-12 && (fold_profile(0.825, 0.0, 1.0) - 0.5).abs() < 1e-12);
        assert!(fold_profile(0.0, 0.0, 1.0).abs() < 1e-12 && fold_profile(3.0, 1.0, 1.0).abs() < 1e-12, "synclines at whole phases");
        assert!(fold_profile(0.35, 1.0, 1.0) > 0.99 && fold_profile(0.65, 1.0, 1.0) > 0.99, "a box fold's flat top");
        assert!(fold_profile(0.35, 0.0, 1.0) < 0.6, "the shale fold rounds where the box is flat");
        assert!((fold_profile(0.25, 1.0, 0.0) - 0.5).abs() < 1e-12 && fold_profile(0.35, 1.0, 0.0) < 0.8, "unresolved, a salt fold is the symmetric cosine");
        // A salt fold of 10 km on 1.56 km cells (a 3 200 km map) is drawn round: 0.35 of a wavelength stands at the
        // cosine's 0.794, where the box is already flat (the field is amp * (e * profile - mean), so the profile reads
        // back from the field's range within one train; a quarter wavelength would not tell them apart, both 0.5).
        let at = |phi: f64, cell_km: f64| {
            let lam = fold_wavelength_km(0.32, 1.0);
            let a = FoldAt { d_km: (20.0 + phi) * lam, s_km: 0.0, side: 1.0, theta: 0.0, xk: 0.0, yk: 0.0, competent_km: 0.32,
                             salt: 1.0, top_m: 1.0e6, core_half_km: 50.0, basement: 0.0, piece_km: 1.0e4 };
            fold_relief(&a, 12345, cell_km)
        };
        let (lo, hi, q) = (at(0.0, 1.56), at(0.5, 1.56), at(0.35, 1.56));
        let round = 0.5 - 0.5 * (0.7 * std::f64::consts::PI).cos();
        assert!(hi - lo > 100.0 && ((q - lo) / (hi - lo) - round).abs() < 0.02, "round on a coarse grid: {lo} {q} {hi}");
        let (lo, hi, q) = (at(0.0, 0.39), at(0.5, 0.39), at(0.35, 0.39));
        assert!(hi - lo > 100.0 && (q - lo) / (hi - lo) > 0.98, "squared on a fine grid: {lo} {q} {hi}");
    }

    /// A [`FoldAt`] deep in a wide fold belt (the amplitude is the wavelength's, not the height cap's), head-on.
    fn fold_cell(d_km: f64, xk: f64, yk: f64) -> FoldAt {
        FoldAt {
            d_km,
            s_km: yk,
            side: -1.0,
            theta: 0.0,
            xk,
            yk,
            competent_km: 0.3,
            salt: 0.0,
            top_m: 4000.0,
            core_half_km: 30.0,
            basement: 0.0,
            piece_km: 1.0e4,
        }
    }

    /// Protects: the fold field carves the belt's envelope as much as it builds on it ([`FOLD_MEAN`]: so BR-2's width
    /// and slope, bars B6 and B7, are not moved by it), measured over 200 000 cells of a fold belt 8.1 km in wavelength
    /// and 891 m in amplitude: the mean is within 3 % of the amplitude of zero, while the field spans most of it. And
    /// it fades out where the wavelength nears the grid ([`FOLD_MIN_CELLS`]): nothing on the planet's 19.6 km cells.
    /// No folds off a 40 km margin piece ([`FOLD_PIECE_KM`]). MUTATIONS: `FOLD_PIECE_KM` as (0.0, 1.0) draws them there;
    /// `FOLD_MEAN` 0.35 as 0.0 leaves a mean of +35 % of the amplitude; `FOLD_MIN_CELLS` as (0.0, 0.1) draws
    /// folds on the planet.
    #[test]
    fn the_fold_field_has_no_mean_and_fades_below_the_grid() {
        let amp = FOLD_RELIEF_PER_KM * 8.1;
        let (mut sum, mut lo, mut hi, mut n) = (0.0f64, f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
        for i in 0..400 {
            for j in 0..500 {
                let v = fold_relief(&fold_cell(40.0 + 0.37 * i as f64, 10_000.0 + 0.53 * i as f64, 5_000.0 + 1.9 * j as f64), 12345, 0.5);
                sum += v;
                lo = lo.min(v);
                hi = hi.max(v);
                n += 1.0;
            }
        }
        assert!((sum / n).abs() < 0.03 * amp, "mean {} of amplitude {amp}", sum / n);
        assert!(hi - lo > 0.9 * amp, "the field spans its amplitude: {lo}..{hi}");
        assert_eq!(fold_relief(&fold_cell(100.0, 10_000.0, 5_000.0), 12345, 19.6), 0.0, "sub-cell folds are not drawn");
        let short = FoldAt { piece_km: 40.0, ..fold_cell(100.0, 10_000.0, 5_000.0) };
        assert_eq!(fold_relief(&short, 12345, 0.5), 0.0, "no trains off a margin piece too short to carry them");
    }

    /// Protects: [`margin_piece_km`] measures each margin piece by its own 8-connected cells (a diagonal step joins, a
    /// gap of one cell parts), and on a world map a piece runs on across the seam. MUTATION: the `rem_euclid` wrap as
    /// a skip parts the seam's piece.
    #[test]
    fn a_margin_piece_is_measured_by_its_own_cells() {
        let (w, h) = (20usize, 6usize);
        let mut mask = vec![0u8; w * h];
        for x in 2..9 {
            mask[(1 + x % 2) * w + x] = 1; // seven cells stepping diagonally
        }
        for x in 11..14 {
            mask[4 * w + x] = 1; // three cells, one gap from nothing else
        }
        mask[w * 5] = 1;
        mask[w * 5 + w - 1] = 1; // two cells either side of the seam
        let p = margin_piece_km(&mask, w, h, false, 2.0);
        assert_eq!((p[w + 2], p[2 * w + 3], p[4 * w + 12], p[0]), (14.0, 14.0, 6.0, 0.0));
        assert_eq!(p[w * 5], 2.0, "a region map does not wrap");
        assert_eq!(margin_piece_km(&mask, w, h, true, 2.0)[w * 5], 4.0, "a world map wraps");
    }

    /// The two-plate fixture at 1 km cells for the fold field: a straight collision at x = 350 on a 700 x 240 map,
    /// plate 0 (left) pushing harder, so the fold belt lies on the left; `vy0` gives plate 0 a motion along the
    /// margin (oblique convergence). Returns the belt with the folds off and on, and the metres per orogeny unit.
    fn fold_fixture(vy0: f64) -> (Belt, Belt, usize, usize) {
        let (gw, gh) = (700usize, 240usize);
        let plates = [
            Plate { x: 175.0, y: 120.0, vx: 1.0, vy: vy0, base: 0.8 },
            Plate { x: 525.0, y: 120.0, vx: -0.2, vy: 0.0, base: 0.8 },
        ];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 350)).collect();
        let bt: Vec<u8> = (0..gw * gh).map(|i| if i % gw == 349 || i % gw == 350 { btype::COLLISION } else { btype::NONE }).collect();
        let crust = vec![0.8f32; gw * gh];
        let stress = vec![0.5f32; gw * gh];
        let run = |folds: bool| {
            build_belt(&BeltInputs {
                gw,
                gh,
                world: false,
                frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 1.0 },
                seed: 12345,
                plate_id: &id,
                plates: &plates,
                vel: 2.0,
                cm_per_unit: 2.0,
                crust: &crust,
                boundary_type: &bt,
                stress: &stress,
                peak_m: 6000.0,
                trench_k: 1.0,
                folds,
                causal: None,
            })
        };
        (run(false), run(true), gw, gh)
    }

    /// The fold field in metres on row `y` of the fixture (folds on minus off; `T_PER_CREST * 0.5 / 6000` orogeny
    /// units per metre, the fixture's one margin carrying the map's strongest stress).
    fn fold_row(off: &Belt, on: &Belt, gw: usize, y: usize) -> Vec<f64> {
        let per_m = T_PER_CREST * 0.5 / 6000.0;
        (0..gw).map(|x| f64::from(on.uplift[y * gw + x] - off.uplift[y * gw + x]) / per_m).collect()
    }

    /// The crests of a fold row inside columns `x0..x1`: local maxima standing at least 5 m over the lowest cell within
    /// three columns (half the shortest wavelength at these 1 km cells), so a low train still counts and a plunged-out
    /// one (flat) does not.
    fn crests_of(row: &[f64], x0: usize, x1: usize) -> Vec<usize> {
        (x0.max(3)..x1.min(row.len() - 3))
            .filter(|&x| {
                let lo = row[x - 3..=x + 3].iter().copied().fold(f64::INFINITY, f64::min);
                row[x] >= row[x - 1] && row[x] > row[x + 1] && row[x] - lo > 5.0
            })
            .collect()
    }

    /// Protects: BR-3 on a head-on collision. The folds lie only on the lower plate's side outside the crest's centre
    /// and the foreland basin; on every row the crests stand in the same columns (trains parallel to the margin's
    /// strike); their median spacing is the column's wavelength there (27 times the member, LB-3) within 20 %; and
    //// each train plunges out along strike: along a crest column the fold falls under 0 m (the field's mean) somewhere and
    /// rises over 150 m elsewhere. With the folds off the belt is the folds-on belt's envelope bit for bit, the zones identical.
    /// MUTATIONS: `FOLD_PER_COMPETENT` as 40 moves the spacing off the wavelength; `PLUNGE` as (-1.0, -0.5) keeps every
    /// train at full height; reading the chamfer `d_km` instead of the Euclidean distance is caught by nothing here
    /// (the fixture's margin is straight, the two agree); dropping `if inp.folds` from the merge keeps the folds' zero.
    #[test]
    fn a_head_on_belt_draws_parallel_plunging_folds_at_the_columns_wavelength() {
        let (off, on, gw, gh) = fold_fixture(0.0);
        assert_eq!(off.zone, on.zone, "the folds do not move a zone");
        let rows: Vec<Vec<f64>> = (0..gh).map(|y| fold_row(&off, &on, gw, y)).collect();
        let mut spacing: Vec<f64> = Vec::new();
        for r in &rows {
            let c = crests_of(r, 0, 330);
            spacing.extend(c.windows(2).map(|w| (w[1] - w[0]) as f64));
        }
        spacing.sort_by(f64::total_cmp);
        let med = spacing[spacing.len() / 2];
        let col = crate::foreland::factors_at(10_000.0 + 200.0, 5_000.0 + 120.0, 12345);
        let lam = fold_wavelength_km(col.competent_km, col.salt);
        assert!((med - lam).abs() < 0.2 * lam, "median crest spacing {med} km against the wavelength {lam} km");
        // Parallel: a crest column on one row is a crest (within a cell) on every row where that train stands.
        let c40 = crests_of(&rows[40], 0, 330);
        let mut checked = 0;
        for &x in &c40 {
            for r in rows.iter().step_by(20) {
                if r[x] > 100.0 {
                    let best = (x - 3..=x + 3).max_by(|&a, &b| r[a].total_cmp(&r[b])).unwrap();
                    assert!(best.abs_diff(x) <= 1, "a crest at {x} on row 40 stands at {best} elsewhere");
                    checked += 1;
                }
            }
        }
        assert!(checked >= 20, "too few crest samples ({checked})");
        // Plunge: along some crest column the train falls to nothing and stands high elsewhere.
        let plunges = c40.iter().any(|&x| {
            let col: Vec<f64> = rows.iter().map(|r| r[x]).collect();
            col.iter().any(|&v| v < 0.0) && col.iter().any(|&v| v > 150.0)
        });
        assert!(plunges, "no train plunges out along strike");
    }

    /// Protects: en-echelon folds under oblique convergence. With plate 0 also moving along the margin (closing 2.4,
    /// shearing 1.2: obliquity 26.57 degrees), the axes turn by half of it, 13.28 degrees (the transpression's
    /// stretching axis, `EN_ECHELON_MAX_DEG`'s doc): a crest moves -0.236 columns per row (`-tan 13.28`), measured by
    /// following each crest row by row (the nearest crest within two columns) over at least 20 rows; head-on it does
    /// not move. MUTATIONS: `shear_dir` with its arms swapped turns the axes the other way (+0.236);
    /// `0.5 * sh.abs().atan2(c)` as `sh.abs().atan2(c)` doubles the turn (-0.5).
    #[test]
    fn oblique_convergence_turns_the_fold_axes_en_echelon() {
        let slope_of = |vy0: f64| -> f64 {
            let (off, on, gw, gh) = fold_fixture(vy0);
            let rows: Vec<Vec<f64>> = (0..gh).map(|y| fold_row(&off, &on, gw, y)).collect();
            let mut slopes: Vec<f64> = Vec::new();
            for &x0 in crests_of(&rows[60], 40, 290).iter().filter(|&&x| rows[60][x] > 100.0) {
                let (mut x, mut y) = (x0, 60usize);
                while y + 1 < gh {
                    let next = crests_of(&rows[y + 1], x - 2, x + 3);
                    match next.iter().min_by_key(|&&c| c.abs_diff(x)) {
                        Some(&c) => {
                            x = c;
                            y += 1;
                        }
                        None => break,
                    }
                }
                if y - 60 >= 20 {
                    slopes.push((x as f64 - x0 as f64) / (y - 60) as f64);
                }
            }
            slopes.sort_by(f64::total_cmp);
            assert!(slopes.len() >= 5, "too few crests followed ({})", slopes.len());
            slopes[slopes.len() / 2]
        };
        let head_on = slope_of(0.0);
        assert!(head_on.abs() < 0.03, "head-on crests do not move: {head_on}");
        let oblique = slope_of(0.6);
        assert!((oblique + 0.236).abs() < 0.05, "oblique crests move {oblique} columns per row, -0.236 expected");
    }

    // ---- CB-2: the envelope in metres ----

    /// A long collision margin for CB-2's tests: 80 x 120 cells of 10 km (800 x 1 200 km), plate 0 west of column 40
    /// and plate 1 east of it, converging head-on; the margin cells are columns 39 and 40, every row (`kind` below row
    /// `type_end`, an island arc from there on). `crust` per cell. Returns the plate map, plates and margin types.
    fn long_margin(kind: u8, type_end: usize) -> (Vec<u16>, [Plate; 2], Vec<u8>) {
        let (gw, gh) = (80usize, 120usize);
        let plates = [Plate { x: 20.0, y: 60.0, vx: 1.0, vy: 0.0, base: 0.8 }, Plate { x: 60.0, y: 60.0, vx: -0.2, vy: 0.0, base: 0.8 }];
        let id: Vec<u16> = (0..gw * gh).map(|i| u16::from(i % gw >= 40)).collect();
        let bt: Vec<u8> = (0..gw * gh)
            .map(|i| match (i % gw, i / gw) {
                (39 | 40, y) if y < type_end => kind,
                (39 | 40, _) => btype::ARC_OO,
                _ => btype::NONE,
            })
            .collect();
        (id, plates, bt)
    }

    /// The crest of every margin cell in row order (column 39's), metres, from [`margins`] with the causal inputs (the
    /// full tier: [`causal_crests_at`] with `front` false).
    #[allow(clippy::too_many_arguments)]
    fn causal_crests(
        bt: &[u8],
        id: &[u16],
        plates: &[Plate],
        crust: &[f32],
        summit: fn(f64, f64) -> f64,
        on: crate::planet_window::PairOnPlanet,
        sea: &[bool],
        peak_m: f64,
    ) -> (Vec<f64>, Vec<Section>, MarginLine) {
        causal_crests_at(bt, id, plates, crust, summit, on, sea, peak_m, false)
    }

    /// [`causal_crests`] at a tier: `front` is [`Causal::front`] (CB-4's front tier).
    #[allow(clippy::too_many_arguments)]
    fn causal_crests_at(
        bt: &[u8],
        id: &[u16],
        plates: &[Plate],
        crust: &[f32],
        summit: fn(f64, f64) -> f64,
        on: crate::planet_window::PairOnPlanet,
        sea: &[bool],
        peak_m: f64,
        front: bool,
    ) -> (Vec<f64>, Vec<Section>, MarginLine) {
        let (gw, gh) = (80usize, 120usize);
        let stress = vec![0.5f32; gw * gh];
        let pairs: crate::planet_window::PlanetMargins = [((0u16, 1u16), on)].into_iter().collect();
        let inp = BeltInputs {
            gw,
            gh,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
            seed: 12345,
            plate_id: id,
            plates,
            vel: 2.0,
            cm_per_unit: 2.0,
            crust,
            boundary_type: bt,
            stress: &stress,
            peak_m,
            trench_k: 1.0,
            folds: false,
            causal: Some(Causal { summit, pairs: &pairs, sea, front, warp: false }),
        };
        let (ms, _) = margins(&inp);
        assert_eq!(ms.len(), 1, "one margin");
        let m = &ms[0];
        let crests = m.ids.iter().zip(&m.sections).filter(|(i, _)| **i % gw == 39).map(|(_, s)| s.crest_m).collect();
        (crests, m.sections.clone(), m.line.clone().expect("a causal margin has its line"))
    }

    /// The fixture's planet km of column 39's centre on row `y`.
    fn km39(y: usize) -> (f64, f64) {
        PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 }.km(39, y)
    }

    /// Protects: CB-2's crest is the margin's own (study section 11.2, rows 1 and 2): the peak law at the pair's own
    /// convergence and its length on the planet, times the crest share (0.57 of a 3 000 m summit is 1 710 m), times
    /// the culmination; never the map's peak or its strongest margin (the same crest at `peak_m` 6 000 and 9 000).
    /// MUTATIONS: `let target = SUMMIT_CREST_SHARE * summit;` as `let target = summit;` gives 3 000 m; reading
    /// `on.length_km` as `0.0` in `(cz.summit)(v_cm, on.length_km)` makes the law see no length.
    #[test]
    fn a_margin_reads_its_own_summit_not_the_maps() {
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let crust = vec![0.8f32; 80 * 120];
        let sea = vec![false; 80 * 120];
        let on = || crate::planet_window::PairOnPlanet { length_km: 3000.0, junctions_km: Vec::new() };
        let (a, _, line) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, on(), &sea, 6000.0);
        let (b, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, on(), &sea, 9000.0);
        assert_eq!(a, b, "the map's peak does not reach the crest");
        for y in [10usize, 60, 110] {
            let (xk, yk) = km39(y);
            let mean = a[y] / culmination(xk, yk, 12345);
            assert!((mean - 1710.0).abs() < 1e-6, "row {y}: crest {} over its culmination is {mean}, 1 710 expected", a[y]);
        }
        // The law reads the pair's own convergence and length (a law that writes both into its answer).
        let (_, _, l) = causal_crests(&bt, &id, &plates, &crust, |v, len| 1000.0 * v + len, on(), &sea, 6000.0);
        assert_eq!(l.length_km, 3000.0);
        assert!((l.summit_m - (1000.0 * l.v_cm + 3000.0)).abs() < 1e-9, "{l:?}");
        assert!(l.v_cm > 0.0 && line.cells == 240, "{line:?}");
    }

    /// Protects: CB-4's front tier (study section 11.3; owner Ruling KM O1): with `Causal::front` the law is read at no
    /// convergence, whatever the pair really converges at, so the summit is the law's own base (here a stand-in law
    /// `2 000 + 1 000 v`, which reads 2 000 m at `v` 0, where the full tier's reads its real convergence), and the section
    /// is the narrowest core (`CORE_KM.0` 40 km narrowed by the fixture's obliquity) with no plateau, where the full tier's
    /// faster convergence widens the core and raises one. Everything else is the full tier's: the same margin, its own
    /// length bound and its junction taper. MUTATIONS: `let v_cm = if cz.front { 0.0 } else { v_cm };` as `let v_cm = v_cm;`
    /// (the front tier reads the real convergence: summit and plateau).
    #[test]
    fn the_front_tier_reads_no_convergence_and_draws_no_plateau() {
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let crust = vec![0.8f32; 80 * 120];
        let sea = vec![false; 80 * 120];
        let on = || crate::planet_window::PairOnPlanet { length_km: 9000.0, junctions_km: Vec::new() };
        let law = |v: f64, _len: f64| 2000.0 + 1000.0 * v;
        let (_, full, lf) = causal_crests_at(&bt, &id, &plates, &crust, law, on(), &sea, 6000.0, false);
        let (_, front, lt) = causal_crests_at(&bt, &id, &plates, &crust, law, on(), &sea, 6000.0, true);
        assert!(lf.v_cm > 1.0 && lf.summit_m > 3000.0, "the fixture converges: {lf:?}");
        assert_eq!(lt.summit_m, 2000.0, "the front tier's summit is the law's base: {lt:?}");
        assert_eq!(lt.v_cm, lf.v_cm, "the line still reports the pair's real convergence");
        let mid = |secs: &[Section]| secs[secs.len() / 2];
        let (f, t) = (mid(&full), mid(&front));
        assert!(f.plateau_km > 10.0 && f.core_km > t.core_km, "the full tier widens the core and raises a plateau: {f:?}");
        assert_eq!(t.plateau_km, 0.0, "no plateau on the front tier: {t:?}");
        assert!(t.core_km > 0.0 && t.core_km <= CORE_KM.0, "the narrowest core, 40 km at most: {t:?}");
        assert!(t.crest_m > 0.0 && t.crest_m < f.crest_m, "a lower crest, still a crest: {t:?} against {f:?}");
    }

    /// Protects: CB-2's bounds (study section 11.1, stage 3): a crest that would need a section wider than 300 km, or
    /// wider than a third of its margin's 450 km, is lowered until the section fits (toe to back foot, plateau apart).
    /// MUTATIONS: `SECTION_MAX_KM` 300 as 400, and `SECTION_LENGTH_SHARE` 1/3 as 1/2, each let a section past its bound.
    #[test]
    fn a_section_is_no_wider_than_300_km_or_a_third_of_its_margin() {
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let crust = vec![0.8f32; 80 * 120];
        let sea = vec![false; 80 * 120];
        for (len, widest) in [(9000.0, 300.0), (450.0, 150.0)] {
            let on = crate::planet_window::PairOnPlanet { length_km: len, junctions_km: Vec::new() };
            let (_, secs, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 9000.0, on, &sea, 6000.0);
            let w = secs.iter().map(section_width_km).fold(0.0f64, f64::max);
            assert!(w <= widest + 1e-6 && w >= widest - 1.0, "a {len} km margin's widest section is {w:.1} km, {widest} expected");
        }
    }

    /// Protects: the ends (study section 11.4). A junction at the margin's north end plunges the crest to nothing
    /// there and leaves it whole a section's width away; a margin whose boundary turns to an island arc at row 60
    /// plunges toward row 60 and not toward the map's edge, which is no end. MUTATIONS:
    /// `smoothstep(0.0, width, to_junction).min(` as `1.0f64.min(` leaves the junction's end whole; `.min(smoothstep(0.5,
    /// 1.0, typed[k]))` dropped leaves the type end whole.
    #[test]
    fn a_crest_plunges_at_a_junction_and_where_the_margin_ends() {
        let crust = vec![0.8f32; 80 * 120];
        let sea = vec![false; 80 * 120];
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let whole = || crate::planet_window::PairOnPlanet { length_km: 9000.0, junctions_km: Vec::new() };
        let (free, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &sea, 6000.0);
        let junction = crate::planet_window::PairOnPlanet { length_km: 9000.0, junctions_km: vec![(10_400.0, 5_000.0)] };
        let (j, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, junction, &sea, 6000.0);
        assert!(j[0] < 0.01 * free[0], "at the junction: {} of {}", j[0], free[0]);
        assert!((j[100] - free[100]).abs() < 1e-9, "1 000 km from it: {} against {}", j[100], free[100]);
        let (id, plates, bt) = long_margin(btype::COLLISION, 60);
        let (t, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &sea, 6000.0);
        assert!(t[59] < 0.05 * free[59], "where the margin turns to an arc: {} of {}", t[59], free[59]);
        assert!((t[2] - free[2]).abs() < 1e-9, "at the map's edge: {} against {}", t[2], free[2]);
    }

    /// Protects: the coast (study section 11.4). A collision running out to sea at row 60 keeps its crest on land and
    /// at the coast crossing, and plunges to nothing a section's width out; an ocean-continent margin under the same
    /// sea does not plunge (an arc parallel to its coast is not an end). MUTATION: `if cz.sea[i] {` as `if false {` keeps
    /// the collision whole out at sea.
    #[test]
    fn a_collision_plunges_out_to_sea_and_an_arc_does_not() {
        let sea: Vec<bool> = (0..80 * 120).map(|i| i / 80 >= 60).collect();
        let dry = vec![false; 80 * 120];
        let whole = || crate::planet_window::PairOnPlanet { length_km: 9000.0, junctions_km: Vec::new() };
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let crust = vec![0.8f32; 80 * 120];
        let (land, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &dry, 6000.0);
        let (c, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &sea, 6000.0);
        assert!((c[40] - land[40]).abs() < 1e-9, "on land: {} against {}", c[40], land[40]);
        assert!(c[60] > 0.95 * land[60], "at the coast crossing: {} of {}", c[60], land[60]);
        assert!(c[110] < 1e-9, "500 km out at sea: {}", c[110]);
        // The continent on plate 1, the ocean on plate 0: an ocean-continent margin with the continent above.
        let (id, plates, bt) = long_margin(btype::SUBDUCTION_OC, 120);
        let crust: Vec<f32> = (0..80 * 120).map(|i| if i % 80 >= 40 { 0.8 } else { -0.5 }).collect();
        let (oc_land, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &dry, 6000.0);
        let (oc_sea, _, _) = causal_crests(&bt, &id, &plates, &crust, |_, _| 3000.0, whole(), &sea, 6000.0);
        assert!((oc_sea[110] - oc_land[110]).abs() < 1e-9 && oc_land[110] > 0.0, "{} against {}", oc_sea[110], oc_land[110]);
    }

    /// Protects: the culmination (study section 11.1, stage 3): its mean over the planet is 1 (the crest share stays the
    /// crest's mean), it spans `1 +- 0.345` (the measured depth 0.69), and it has no seam round the planet. MUTATIONS:
    /// `(0.5 - n)` as `(1.0 - n)` moves the mean; `.rem_euclid(w)` dropped puts a seam at the date line.
    #[test]
    fn the_culmination_has_mean_one_and_no_seam() {
        let (mut sum, mut lo, mut hi, mut n) = (0.0f64, f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
        for i in 0..400 {
            for j in 0..100 {
                let c = culmination(f64::from(i) * 100.3, 1000.0 + f64::from(j) * 97.1, 4242);
                sum += c;
                lo = lo.min(c);
                hi = hi.max(c);
                n += 1.0;
            }
        }
        assert!((sum / n - 1.0).abs() < 0.02, "mean {}", sum / n);
        assert!(lo >= 0.655 - 1e-9 && hi <= 1.345 + 1e-9 && hi - lo > 0.5, "range {lo}..{hi}");
        for y in [500.0, 7000.0] {
            let (a, b) = (culmination(40_075.0 - 1e-6, y, 4242), culmination(0.0, y, 4242));
            assert!((a - b).abs() < 1e-6, "seam at the date line: {a} against {b}");
        }
    }


    // ---- CB-4b: island arcs on small maps (owner Ruling KR) ----

    /// [`build_belt`] over [`long_margin`]'s fixture at a tier, for CB-4b's tests: `crust` per cell, `folds` the BR-3
    /// switch.
    fn arc_belt(bt: &[u8], crust: &[f32], front: bool, folds: bool) -> Belt {
        let (id, plates, _) = long_margin(btype::COLLISION, 120);
        let (gw, gh) = (80usize, 120usize);
        let stress = vec![0.5f32; gw * gh];
        let sea = vec![false; gw * gh];
        let on = crate::planet_window::PairOnPlanet { length_km: 6000.0, junctions_km: Vec::new() };
        let pairs: crate::planet_window::PlanetMargins = [((0u16, 1u16), on)].into_iter().collect();
        build_belt(&BeltInputs {
            gw,
            gh,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
            seed: 12345,
            plate_id: &id,
            plates: &plates,
            vel: 2.0,
            cm_per_unit: 2.0,
            crust,
            boundary_type: bt,
            stress: &stress,
            peak_m: 6000.0,
            trench_k: 1.0,
            folds,
            causal: Some(Causal { summit: |_, _| 3000.0, pairs: &pairs, sea: &sea, front, warp: false }),
        })
    }

    /// Protects: CB-4b's arcs belong to the front tier and to margins that are arcs. An ocean-ocean margin (the fixture's
    /// rows 0-119 as `ARC_OO`) at the front tier carries arc cells (a finite `top_m`, a weight between 0 and 1, the
    /// weight 1 where the envelope reaches the shelf's reference height); the same margin at the full tier carries
    /// none (empty `Arcs`); a collision at the front tier carries none (every `top_m` `NAN`, every weight 0).
    /// MUTATIONS: `let arcs = inp.causal.is_some_and(|c| c.front);` as `let arcs = inp.causal.is_some();` (the full tier
    /// grows arcs); `f64::from(oc_at[i]) <= ARC_OC_MIN` as `false` (a collision grows them).
    #[test]
    fn only_an_arc_at_the_front_tier_carries_an_island_arc() {
        let crust: Vec<f32> = (0..80 * 120).map(|i| if i % 80 >= 40 { 0.8 } else { -0.5 }).collect();
        let (_, _, oo) = long_margin(btype::ARC_OO, 120);
        let front = arc_belt(&oo, &crust, true, false);
        let finite: Vec<usize> = (0..front.arc.top_m.len()).filter(|&i| front.arc.top_m[i].is_finite()).collect();
        assert!(finite.len() > 1000, "an island arc draws arc cells: {}", finite.len());
        assert!(front.arc.weight.iter().all(|w| (0.0..=1.0).contains(w)));
        assert!(finite.iter().any(|&i| front.arc.weight[i] > 0.999), "the shelf reaches its full height under the crest");
        assert!(front.arc.top_m.iter().zip(&front.arc.weight).all(|(t, &w)| t.is_finite() || w == 0.0), "NaN cells weigh nothing");
        assert_eq!(arc_belt(&oo, &crust, false, false).arc, Arcs::default(), "the full tier draws no island arc");
        let (_, _, col) = long_margin(btype::COLLISION, 120);
        let crust0 = vec![0.8f32; 80 * 120];
        let coll = arc_belt(&col, &crust0, true, false);
        assert!(coll.arc.top_m.iter().all(|t| t.is_nan()) && coll.arc.weight.iter().all(|&w| w == 0.0), "a collision sprouts none");
    }

    /// Protects: CB-6's margin normal ([`Belt::normal`], which stage 5's strike reads where `E` is flat: the core and the
    /// plateau). On [`long_margin`]'s collision (the margin on columns 39-40), every cell off the margin's columns on rows
    /// 20-99 that the belt reached carries a unit vector pointing away from the margin, along x within 25 degrees (`nx`
    /// over 0.9 east of it, under -0.9 west); every cell it did not reach carries `[0, 0]`; without the causal inputs the
    /// belt stores none. MUTATIONS: `normal[i] = nrm;` dropped from the winner loop (no normal reaches the belt);
    /// `(i % gw) as f64 - (m % gw) as f64` as `(m % gw) as f64 - (i % gw) as f64` (the normal points at the margin).
    #[test]
    fn a_causal_belt_records_its_margins_normal() {
        let crust = vec![0.8f32; 80 * 120];
        let (id, plates, bt) = long_margin(btype::COLLISION, 120);
        let b = arc_belt(&bt, &crust, false, false);
        assert_eq!(b.normal.len(), 80 * 120);
        let mut seen = 0;
        for y in 20..100 {
            for x in (0..80).filter(|x| !(38..=41).contains(x)) {
                let i = y * 80 + x;
                let [nx, ny] = b.normal[i];
                if b.uplift[i] == 0.0 {
                    assert_eq!(b.normal[i], [0.0; 2], "no belt, no normal at ({x}, {y})");
                    continue;
                }
                seen += 1;
                assert!((nx.hypot(ny) - 1.0).abs() < 1e-5, "a unit vector at ({x}, {y}): {nx}, {ny}");
                assert!(if x > 40 { nx > 0.9 } else { nx < -0.9 }, "away from the margin at ({x}, {y}): {nx}, {ny}");
            }
        }
        assert!(seen > 1000, "the belt reaches the fixture: {seen} cells");
        let stress = vec![0.5f32; 80 * 120];
        let off = build_belt(&BeltInputs {
            gw: 80,
            gh: 120,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
            seed: 12345,
            plate_id: &id,
            plates: &plates,
            vel: 2.0,
            cm_per_unit: 2.0,
            crust: &crust,
            boundary_type: &bt,
            stress: &stress,
            peak_m: 6000.0,
            trench_k: 1.0,
            folds: false,
            causal: None,
        });
        assert!(off.normal.is_empty() && off.uplift.iter().any(|&v| v != 0.0), "the switch-off belt stores no normal");
    }

    /// Protects: an island arc is read from the envelope without its folds. A fold train is a thrust belt's: laid on a
    /// volcanic arc it ran washboard stripes across the sea and the islands (800 km seeds 1 and 2, the first build).
    /// [`arc_field`] on a 10 x 10 window with `E` 1 100 m under the folds, folds of +-400 m on alternate cells and the
    /// uplift carrying both: every cell's `top_m` is the same as with no folds, and the shelf weight too. MUTATION: `-
    /// folds.get(i).map_or(0.0, |&f| f64::from(f))` dropped from `arc_field`.
    #[test]
    fn an_island_arc_does_not_read_the_fold_field() {
        let (gw, gh, t_scale) = (10usize, 10usize, 0.01f64);
        let (zones, oc) = (vec![zone::CORE; gw * gh], vec![1.0f32; gw * gh]);
        let folds: Vec<f32> = (0..gw * gh).map(|i| if i % 2 == 0 { 400.0 } else { -400.0 }).collect();
        let with_folds: Vec<f32> = folds.iter().map(|&f| ((1100.0 + f64::from(f)) * t_scale) as f32).collect();
        let bare: Vec<f32> = vec![(1100.0 * t_scale) as f32; gw * gh];
        let inp = BeltInputs {
            gw,
            gh,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
            seed: 12345,
            plate_id: &[],
            plates: &[],
            vel: 2.0,
            cm_per_unit: 2.0,
            crust: &[],
            boundary_type: &[],
            stress: &[],
            peak_m: 6000.0,
            trench_k: 1.0,
            folds: true,
            causal: None,
        };
        let (a, b) = (arc_field(&zones, &oc, &with_folds, &folds, t_scale, &inp), arc_field(&zones, &oc, &bare, &[], t_scale, &inp));
        let worst = a.top_m.iter().zip(&b.top_m).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        assert!(worst < 0.5, "the folds reach the arc: {worst} m");
        assert_eq!(a.weight, b.weight);
        assert!(a.top_m.iter().any(|&t| t != a.top_m[0]), "the island noise varies the edifice over the window");
    }

    /// Protects: the front tier draws an island arc as an arc and does not end a continental arc where it runs into
    /// one (the Alaska Peninsula runs on into the Aleutians). The fixture's ocean-continent margin turns to an island arc
    /// at row 60: at the full tier only rows 0-59 are margin cells and the crest plunges toward row 60 (the existing
    /// test); at the front tier all 120 rows are, and a row on each side of the change, away from the map's ends, stands
    /// at the same crest over its culmination. MUTATIONS: `|| (island_arcs && t == btype::ARC_OO)` dropped from the
    /// `pools` flag (the crest plunges toward row 60); `&& !(island_arcs && t == btype::ARC_OO)` dropped from the
    /// `pairs` filter (only 60 rows); `btype::ARC_OO => island_arcs,` in `oc_raw` as `=> false` (an island arc blended
    /// toward a collision: `oc` 0).
    #[test]
    fn a_continental_arc_runs_on_into_an_island_arc_at_the_front_tier() {
        let (id, plates, bt) = long_margin(btype::SUBDUCTION_OC, 60);
        let crust: Vec<f32> = (0..80 * 120).map(|i| if i % 80 >= 40 { 0.8 } else { -0.5 }).collect();
        let sea = vec![false; 80 * 120];
        let on = || crate::planet_window::PairOnPlanet { length_km: 9000.0, junctions_km: Vec::new() };
        let (full, _, _) = causal_crests_at(&bt, &id, &plates, &crust, |_, _| 3000.0, on(), &sea, 6000.0, false);
        let (front, secs, _) = causal_crests_at(&bt, &id, &plates, &crust, |_, _| 3000.0, on(), &sea, 6000.0, true);
        assert_eq!((full.len(), front.len()), (60, 120), "the island-arc rows are margin cells at the front tier only");
        // The margin's cells are columns 39 and 40 of every row, in index order: an island arc is all arc (`oc` 1).
        assert!(secs[2 * 100].oc > 0.99 && secs[2 * 100 + 1].oc > 0.99, "row 100 is an island arc: oc {}", secs[2 * 100].oc);
        let share = |y: usize| {
            let (xk, yk) = km39(y);
            front[y] / culmination(xk, yk, 12345)
        };
        for y in [20usize, 55, 59, 64, 100] {
            assert!((share(y) - share(30)).abs() < 1e-6 * share(30), "row {y}: {} against {}", share(y), share(30));
        }
    }

    /// Protects: [`join_envelope`]'s arcs. Ten cells, the lowest five sea (`raw0` as the join test above, the coast 0.5,
    /// `c0` 5/9, a metre `(4/9) / 4 000` field units): an arc cell's floor rises by its `weight` of the way to the edifice's
    /// top, measured from the sea and not from the floor (cell 0, a floor far under the shelf: top 400 m, weight 1, stands
    /// at `c0` + 400 m; cell 1, a pass: top -300 m, weight 1, stands at `c0` - 300 m, still a sea; cell 2, weight 0.5,
    /// halfway between its floor and its top); a cell with no arc (`NAN`, cell 3) keeps its floor; and the arc never sinks a
    /// floor that stands higher than its shelf (cell 4, a floor just under the coast, top 3 000 m down). MUTATIONS: `top >
    /// cur` as `true` sinks cell 4; `cur + t * (top - cur)` as `top` drops the weight (cell 2); `c0 + f64::from(top_m) * per_m` as
    /// `f64::from(top_m) * per_m` reads the top from the floor's zero (cells 0 and 1).
    #[test]
    fn an_arc_rises_from_its_shelf_not_from_the_abyssal_floor() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let z = [zone::NONE; 10];
        let env = [0.0f32; 10];
        let mut arc = Arcs { top_m: vec![f32::NAN; 10], weight: vec![0.0; 10] };
        for (i, top, w) in [(0, 400.0, 1.0), (1, -300.0, 1.0), (2, 400.0, 0.5), (4, -3000.0, 1.0)] {
            arc.top_m[i] = top;
            arc.weight[i] = w;
        }
        let plain = join_envelope(&raw0, &raw0, &ground_field(&raw0, &raw0, &z, 0.5, raw0[9]).0, &env, &z, &Arcs::default(), 0.5, 4000.0);
        let f = join_envelope(&raw0, &raw0, &ground_field(&raw0, &raw0, &z, 0.5, raw0[9]).0, &env, &z, &arc, 0.5, 4000.0);
        let mx = f64::from(raw0[9]);
        let (c0, per_m) = (f64::from(raw0[5]) / mx, (1.0 - f64::from(raw0[5]) / mx) / 4000.0);
        let close = |i: usize, want: f64| assert!((f64::from(f[i]) - want).abs() < 1e-6, "cell {i}: {} against {want}", f[i]);
        close(0, c0 + 400.0 * per_m);
        close(1, c0 - 300.0 * per_m);
        close(2, f64::from(plain[2]) + 0.5 * (c0 + 400.0 * per_m - f64::from(plain[2])));
        assert_eq!(f[3], plain[3], "a cell with no arc keeps its floor");
        assert_eq!(f[4], plain[4], "a floor above its shelf is not sunk");
        assert!(f64::from(f[0]) > c0 && f64::from(f[1]) < c0, "an island stands over the sea and a pass stays under it");
        for i in 5..10 {
            assert_eq!(f[i], plain[i], "cell {i}: land is as without arcs");
        }
    }

    /// Protects: only the arc's crest grows an edifice. A forearc (which ramps up to the crest over 120+ km), a back slope
    /// and the edge of the core stay a drowned shelf whatever the envelope and the island noise say (800 km 2026-12-18:
    /// 17 500 forearc cells rose over the coast and took the sea level with them; an envelope test raised 38 000). [`arc_field`]
    /// on a 60 x 60 window (10 km cells) at `E` 3 000 m: all `CORE`, the islands stand (some `top_m` over 2 000 m: the noise
    /// varies the edifice up to 2.0 times `E`); all `FOREARC`, every `top_m` is `E` times the gain's low end less the shelf,
    /// 3 000 x 0.25 - 650 = 100 m; and in a `CORE` strip **one** cell wide (10 km) the same 100 m, on every one of 40 seeds.
    /// **Why one cell and many seeds** (the verifier's finding 3 on `0f5bb3fb`): the strip was two cells (20 km) and the test
    /// passed on its one seed only, failing on 14 of 59 (one edifice 708 m). The test was wrong, not the code: a 20 km strip
    /// blurs (Gaussian, sigma 1.6 cells) to a share of 0.47 at its middle, and the edge noise ([`ARC_EDGE_JITTER`] 0.35) can lift
    /// that to 0.82, over [`ARC_CORE_BAND`]'s 0.72, so a narrow crest may sprout where the noise is high. By design: the
    /// jitter is a second gate on the crest. The front tier's narrowest core is 40 km ([`CORE_KM`]), so no real core is as narrow
    /// as 20 km; a 10 km strip peaks at 0.25 + 0.35 = 0.60 under the band's 0.72 whatever the noise, so it never sprouts, on any seed.
    /// MUTATION: `smoothstep(ARC_CORE_BAND.0, ARC_CORE_BAND.1, g)` as `1.0` in `arc_field` (red on the strip, and on the
    /// forearc, at once).
    #[test]
    fn only_the_arc_crest_grows_an_edifice() {
        let (gw, gh, t_scale) = (60usize, 60usize, 0.01f64);
        let oc = vec![1.0f32; gw * gh];
        let up = vec![(3000.0 * t_scale) as f32; gw * gh];
        let shelf_only = |t: &[f32], what: &str, seed: i32| assert!(t.iter().all(|&v| (v - 100.0).abs() < 0.5), "{what}, seed {seed}: {:?}", t.iter().copied().fold(f32::MIN, f32::max));
        for seed in 1..=40 {
            let inp = BeltInputs {
                gw,
                gh,
                world: false,
                frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 10.0 },
                seed,
                plate_id: &[],
                plates: &[],
                vel: 2.0,
                cm_per_unit: 2.0,
                crust: &[],
                boundary_type: &[],
                stress: &[],
                peak_m: 6000.0,
                trench_k: 1.0,
                folds: true,
                causal: None,
            };
            let top = |z: &[u8]| arc_field(z, &oc, &up, &[], t_scale, &inp).top_m;
            let high = top(&vec![zone::CORE; gw * gh]);
            assert!(high.iter().any(|&t| t > 2000.0), "the crest's islands stand high, seed {seed}: {:?}", high.iter().copied().fold(f32::MIN, f32::max));
            shelf_only(&top(&vec![zone::FOREARC; gw * gh]), "a forearc", seed);
            let strip: Vec<u8> = (0..gw * gh).map(|i| if i % gw == 30 { zone::CORE } else { zone::FOREARC }).collect();
            shelf_only(&top(&strip), "a strip one cell wide", seed);
        }
    }

    /// Protects: the crest gate's edge is rough (CB-4b follow-up; the first build's islands were even-width bars with rounded
    /// ends). [`arc_field`] on a straight `CORE` strip eight cells wide and 800 long (5 km cells), `E` 1 140 m everywhere, so the
    /// gate's share along the strip is the same on every row and only the island noise and the edge noise vary: on the rows
    /// where the island noise is above its band ([`ARC_ISLE_BAND`]), the edifice stands in full, so the width of the cells
    /// over the sea (`top_m` over 0) is the gate's alone. At least 30 such rows, and their widths take at least four
    /// different values (with no jitter they are one value, the strip's). MUTATION: `ARC_EDGE_JITTER * (2.0 *
    /// arc_edge_noise(xk, yk, inp.seed) - 1.0)` as `0.0` in `arc_field`.
    #[test]
    fn the_crest_gates_edge_is_rough_where_the_island_stands() {
        let (gw, gh, t_scale) = (40usize, 800usize, 0.01f64);
        let oc = vec![1.0f32; gw * gh];
        let up = vec![(1140.0 * t_scale) as f32; gw * gh];
        let inp = BeltInputs {
            gw,
            gh,
            world: false,
            frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 5.0 },
            seed: 12345,
            plate_id: &[],
            plates: &[],
            vel: 2.0,
            cm_per_unit: 2.0,
            crust: &[],
            boundary_type: &[],
            stress: &[],
            peak_m: 6000.0,
            trench_k: 1.0,
            folds: true,
            causal: None,
        };
        let zones: Vec<u8> = (0..gw * gh).map(|i| if (16..24).contains(&(i % gw)) { zone::CORE } else { zone::FOREARC }).collect();
        let top = arc_field(&zones, &oc, &up, &[], t_scale, &inp).top_m;
        let mut widths = std::collections::BTreeSet::new();
        let mut rows = 0;
        for y in 0..gh {
            let (xk, yk) = inp.frame.km(20, y);
            if arc_island_factor(xk, yk, inp.seed) >= ARC_ISLE_GAIN.1 - 1e-9 {
                rows += 1;
                widths.insert((0..gw).filter(|&x| top[y * gw + x] > 0.0).count());
            }
        }
        assert!(rows >= 30, "rows with an island standing: {rows}");
        assert!(widths.len() >= 4, "the shore is as straight as the strip: widths {widths:?} over {rows} rows");
    }

    /// Protects: an island's ends along the arc are ragged, not straight cuts (the verifier's finding 4 on `0f5bb3fb`: seed 4's
    /// west islet was a quadrilateral whose ends ran along the noise lattice). [`arc_field`] on a straight `CORE` strip 16 cells
    /// (40 km) wide and 1 600 long (2.5 km cells), `E` 2 200 m everywhere, eight seeds: the strip is the same on every row, so
    /// an end is where the island factor drops under the shelf. A *cliff* is a row where the number of cells over the sea
    /// changes by 8 or more against the row before (half the strip standing or falling at once, a straight end); as built, 6
    /// of 1 100 ends are cliffs (0.5 %), with the warp off 26 of 843 (3.1 %), with the warp and the jitter off 46 of 821
    /// (5.6 %), measured 2026-12-20. Asserts at least 500 ends (a vacuous strip has none) and under 1.5 % cliffs.
    /// MUTATION: `ARC_WARP_KM` 25 as 0 (3.1 %: red). The jitter alone is guarded by
    /// [`the_island_warp_and_jitter_are_bounded_pure_and_read`].
    #[test]
    fn an_islands_ends_are_ragged_not_cliffs() {
        let (gw, gh, t_scale) = (40usize, 1600usize, 0.01f64);
        let oc = vec![1.0f32; gw * gh];
        let up = vec![(2200.0 * t_scale) as f32; gw * gh];
        let zones: Vec<u8> = (0..gw * gh).map(|i| if (12..28).contains(&(i % gw)) { zone::CORE } else { zone::FOREARC }).collect();
        let (mut ends, mut cliffs) = (0usize, 0usize);
        for seed in [12345, 7, 99, 4, 31337, 2024, 5, 6] {
            let inp = BeltInputs { gw, gh, world: false, frame: PlanetFrame { x0_km: 10_000.0, y0_km: 5_000.0, cell_km: 2.5 }, seed, plate_id: &[], plates: &[], vel: 2.0, cm_per_unit: 2.0, crust: &[], boundary_type: &[], stress: &[], peak_m: 6000.0, trench_k: 1.0, folds: true, causal: None };
            let top = arc_field(&zones, &oc, &up, &[], t_scale, &inp).top_m;
            let width = |y: usize| (0..gw).filter(|&x| top[y * gw + x] > 0.0).count() as i32;
            for y in 1..gh {
                let (a, b) = (width(y - 1), width(y));
                ends += usize::from((a == 0) != (b == 0));
                cliffs += usize::from((a - b).abs() >= 8);
            }
        }
        assert!(ends >= 500, "ends of islands along the strip: {ends}");
        assert!(cliffs * 200 < ends * 3, "{cliffs} of {ends} ends are straight cliffs");
    }

    /// Protects: the island noise's warp and jitter ([`arc_warped`], [`arc_isle_jitter`]): both are pure in planet km and the
    /// seed (one place, one value in every window, bar CB-C4), bounded by their constants, actually move things (over a 60 x 60
    /// grid at 7 km the warp reaches over half of [`ARC_WARP_KM`] on both axes, the jitter over half of [`ARC_ISLE_JITTER`] in
    /// both signs), the two warp axes are not one field (their correlation is under 0.5 in size), and the edifice factor
    /// reads both: it equals [`arc_isle_factor`] of the island noise at the warped position plus the jitter, and differs from
    /// the unwarped, unjittered factor on over a fifth of the grid. MUTATIONS: the y warp read with the x salt; `arc_warped`
    /// returning `(xk, yk)`; `arc_isle_jitter` returning 0; `arc_island_factor` reading `xk, yk` for the noise; `ARC_WARP_KM *`
    /// as `2.0 * ARC_WARP_KM *` (the bound).
    #[test]
    fn the_island_warp_and_jitter_are_bounded_pure_and_read() {
        let pts: Vec<(f64, f64)> = (0..60).flat_map(|i| (0..60).map(move |j| (9_000.0 + f64::from(i) * 7.0, 3_000.0 + f64::from(j) * 7.0))).collect();
        let (mut max_dx, mut max_dy, mut max_j, mut min_j) = (0.0f64, 0.0f64, f64::MIN, f64::MAX);
        let (mut sx, mut sy, mut sxy, mut differs) = (0.0, 0.0, 0.0, 0usize);
        for &(x, y) in &pts {
            let (wx, wy) = arc_warped(x, y, 99);
            assert_eq!((wx, wy), arc_warped(x, y, 99), "pure");
            let (dx, dy) = (wx - x, wy - y);
            assert!(dx.abs() <= ARC_WARP_KM && dy.abs() <= ARC_WARP_KM, "the warp is bounded: {dx} {dy}");
            let j = arc_isle_jitter(x, y, 99);
            assert!(j.abs() <= ARC_ISLE_JITTER, "the jitter is bounded: {j}");
            (max_dx, max_dy, max_j, min_j) = (max_dx.max(dx.abs()), max_dy.max(dy.abs()), max_j.max(j), min_j.min(j));
            (sx, sy, sxy) = (sx + dx * dx, sy + dy * dy, sxy + dx * dy);
            let f = arc_island_factor(x, y, 99);
            assert!((ARC_ISLE_GAIN.0 - 1e-9..=ARC_ISLE_GAIN.1 + 1e-9).contains(&f), "the factor stays in the gain's range: {f}");
            assert_eq!(f, arc_isle_factor(arc_isle_noise(wx, wy, 99) + j), "the factor reads the warped noise and the jitter");
            differs += usize::from((f - arc_isle_factor(arc_isle_noise(x, y, 99))).abs() > 0.05);
        }
        assert!(max_dx > 0.5 * ARC_WARP_KM && max_dy > 0.5 * ARC_WARP_KM, "the warp moves cells: {max_dx} {max_dy}");
        assert!(max_j > 0.5 * ARC_ISLE_JITTER && min_j < -0.5 * ARC_ISLE_JITTER, "the jitter has both signs: {min_j}..{max_j}");
        assert!((sxy / (sx * sy).sqrt()).abs() < 0.5, "the warp's axes are one field: correlation {}", sxy / (sx * sy).sqrt());
        assert!(differs * 5 > pts.len(), "warp and jitter change the factor on {differs} of {} cells", pts.len());
    }

    /// Protects: the edge noise is a pure function of planet km and the seed (one place, one value in every window, bar
    /// CB-C4), stays in `[0, 1]`, varies (over a 3 000 km strip it spans under 0.3 and over 0.7), and is not its first
    /// lattice alone (a third of the samples differ from it by over 0.02). MUTATIONS: the second lattice read as the first
    /// (the finer octave sampled at the first's wavelength and salt); the noise
    /// replaced by a constant (the first octave's weight on a fixed 0.5); `ARC_EDGE_NOISE_KM` 20 km as 0.5 km (the stretches
    /// above the median run about 1 km).
    #[test]
    fn the_edge_noise_is_in_planet_km_and_varies() {
        let n: Vec<f64> = (0..6_000).map(|i| arc_edge_noise(7_000.0 + f64::from(i) * 0.5, 3_000.0, 99)).collect();
        assert_eq!(n[17], arc_edge_noise(7_000.0 + 17.0 * 0.5, 3_000.0, 99));
        assert!(n.iter().all(|v| (0.0..=1.0).contains(v)));
        let first = |i: usize| vnoise((7_000.0 + i as f64 * 0.5) / ARC_EDGE_NOISE_KM, 3_000.0 / ARC_EDGE_NOISE_KM, 99 ^ ARC_EDGE_SALT);
        assert!((0..n.len()).filter(|&i| (n[i] - first(i)).abs() > 0.02).count() > n.len() / 3, "the finer lattice does nothing");
        let (lo, hi) = (n.iter().copied().fold(1.0, f64::min), n.iter().copied().fold(0.0, f64::max));
        assert!(lo < 0.3 && hi > 0.7, "range {lo}..{hi}");
        // The shore's bays and capes are a few to a few tens of km (`ARC_EDGE_NOISE_KM`): the stretches above the median run
        // 8-60 km on average (30.6 km measured, 2026-12-19), not the sub-km speckle of a tiny wavelength or the smooth ovals of a long one.
        let mut sorted = n.clone();
        sorted.sort_by(f64::total_cmp);
        let med = sorted[sorted.len() / 2];
        let starts = n.windows(2).filter(|w| w[0] <= med && w[1] > med).count().max(1);
        let mean_run_km = n.iter().filter(|&&v| v > med).count() as f64 * 0.5 / starts as f64;
        assert!((8.0..60.0).contains(&mean_run_km), "stretches above the median run {mean_run_km} km on average");
    }

    /// Protects: CB-4's rule that a core under `S0`'s sea emerges where its crest carries it over the coast does not run
    /// on an island arc, whose islands are the arc's own (it drew straight-edged slabs of fold stripes on the arc). Ten
    /// cells as the join tests (the lowest five sea, `c0` 5/9, a metre `(4/9) / 4 000`): cells 0 and 1 are `CORE` with a
    /// 4 000 m envelope on a floor `under` at the coast's level, so the old rule lifts both over `c0`; cell 1 is an arc
    /// cell with weight 0 (its top under the sea) and stays at its floor, cell 0 is no arc and emerges. MUTATION: `&&
    /// !on_arc` dropped from `join_envelope`.
    #[test]
    fn the_core_rule_does_not_run_on_an_arc() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let mut z = [zone::NONE; 10];
        z[0] = zone::CORE;
        z[1] = zone::CORE;
        let mut env = [0.0f32; 10];
        env[0] = 4000.0;
        env[1] = 4000.0;
        let mut arc = Arcs { top_m: vec![f32::NAN; 10], weight: vec![0.0; 10] };
        arc.top_m[1] = -300.0;
        let mut under = raw0.clone();
        under[0] = 0.49;
        under[1] = 0.49;
        let g = ground_field(&raw0, &raw0, &z, 0.5, raw0[9]).0;
        let f = join_envelope(&raw0, &under, &g, &env, &z, &arc, 0.5, 4000.0);
        let c0 = f64::from(raw0[5]) / f64::from(raw0[9]);
        assert!(f64::from(f[0]) > c0, "a core with no arc emerges: {}", f[0]);
        assert_eq!(f[1], crate::normalize_field(&raw0)[1], "a core on an arc stays at its floor: {}", f[1]);
    }

    /// Protects: the cells the engine leaves out of the sea-level solve ([`arc_islands`]) are exactly the arc's sea cells
    /// that stand over `c0`. Ten cells, the lowest five sea (`raw0` as the join tests, coast 0.5, `c0` 5/9): cell 0 an arc
    /// cell above `c0` (an island: true), cell 1 an arc cell under it (a pass: false), cell 2 above `c0` with no arc
    /// (CB-4's own emerging core: false), cell 3 an arc cell above `c0` with weight 0 (false), cell 7 an arc cell on land
    /// (false). MUTATIONS: `sea[i] &&` dropped (cell 7 true); `arc.weight[i] > 0.0` dropped (cell 3 true); `f64::from(field[i])
    /// > c0` dropped (cell 1 true); `.is_some_and(|t| t.is_finite())` as `true` (cell 2 true).
    #[test]
    fn the_islands_are_the_arc_cells_raised_over_the_coast() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let c0 = f64::from(raw0[5]) / f64::from(raw0[9]);
        let mut arc = Arcs { top_m: vec![f32::NAN; 10], weight: vec![0.0; 10] };
        for (i, w) in [(0, 1.0), (1, 1.0), (3, 0.0), (7, 1.0)] {
            arc.top_m[i] = 100.0;
            arc.weight[i] = w;
        }
        let mut field = vec![0.0f32; 10];
        for i in [0, 2, 3, 7] {
            field[i] = (c0 + 0.05) as f32;
        }
        field[1] = (c0 - 0.05) as f32;
        let m = arc_islands(&raw0, &field, &arc, c0, 0.5);
        assert_eq!(m, [true, false, false, false, false, false, false, false, false, false]);
        assert!(arc_islands(&raw0, &field, &Arcs { top_m: vec![f32::NAN; 10], weight: vec![0.0; 10] }, c0, 0.5).iter().all(|&k| !k));
    }

    /// Protects: the island noise is a pure function of planet km and the seed (one place, one value in every window,
    /// bar CB-C4), stays in `[0, 1]`, and varies: over a 6 000 km strip it spans at least 0.3 to 0.7, and the stretches
    /// above its 60th percentile (the islands' share) run 20-150 km, at least 25 of them, and are not one length (the
    /// standard deviation of the run lengths is at least a third of their mean).
    /// It is also not its first lattice alone (a third of the samples differ from it by over 0.02: the second lattice
    /// counts). MUTATIONS: the second lattice read as the first (`vnoise(xk / (2.7 * ARC_ISLE_KM), yk / (2.7 *
    /// ARC_ISLE_KM), s ^ 0x1f)` as `vnoise(xk / ARC_ISLE_KM, yk / ARC_ISLE_KM, s)`: one lattice twice); the noise
    /// replaced by a constant.
    #[test]
    fn the_island_noise_is_in_planet_km_and_not_evenly_spaced() {
        let n: Vec<f64> = (0..12_000).map(|i| arc_isle_noise(7_000.0 + f64::from(i) * 0.5, 3_000.0, 99)).collect();
        assert_eq!(n[17], arc_isle_noise(7_000.0 + 17.0 * 0.5, 3_000.0, 99));
        assert!(n.iter().all(|v| (0.0..=1.0).contains(v)));
        let first = |i: usize| vnoise((7_000.0 + i as f64 * 0.5) / ARC_ISLE_KM, 3_000.0 / ARC_ISLE_KM, 99 ^ ARC_ISLE_SALT);
        assert!((0..n.len()).filter(|&i| (n[i] - first(i)).abs() > 0.02).count() > n.len() / 3, "the second lattice does nothing");
        let (lo, hi) = (n.iter().copied().fold(1.0, f64::min), n.iter().copied().fold(0.0, f64::max));
        assert!(lo < 0.3 && hi > 0.7, "range {lo}..{hi}");
        let mut sorted = n.clone();
        sorted.sort_by(f64::total_cmp);
        let cut = sorted[sorted.len() * 6 / 10];
        let mut runs = Vec::new();
        let mut len = 0usize;
        for &v in &n {
            if v > cut {
                len += 1;
            } else if len > 0 {
                runs.push(len as f64 * 0.5);
                len = 0;
            }
        }
        let mean = runs.iter().sum::<f64>() / runs.len() as f64;
        let sd = (runs.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / runs.len() as f64).sqrt();
        assert!(runs.len() >= 25 && (20.0..150.0).contains(&mean) && sd > mean / 3.0, "{} runs, mean {mean} km, sd {sd}", runs.len());
    }

    /// Protects: [`ground_under`] takes the stamps off under a drawn belt and nowhere else. A 40 x 10 field of 10 km
    /// cells, stamps of 1.0 and -0.5 everywhere, zones drawn on columns 10 to 19: inside the zones nothing is left of
    /// the stamp; ten columns past their edge the stamps are whole; between, the ground ramps and never exceeds the
    /// stamp's magnitude. MUTATION: `s * (1.0 - w.clamp(0.0, 1.0))` as `s`.
    #[test]
    fn the_ground_under_a_belt_loses_its_stamps_and_nothing_else() {
        let (gw, gh) = (40, 10);
        let zones: Vec<u8> = (0..gw * gh).map(|i| if (10..20).contains(&(i % gw)) { zone::CORE } else { zone::NONE }).collect();
        for stamp in [1.0f32, -0.5] {
            let g = ground_under(&vec![stamp; gw * gh], &zones, gw, gh, false, 10.0);
            for y in 0..gh {
                let at = |x: usize| g[y * gw + x];
                assert!(at(15).abs() < 1e-6 && at(12).abs() < 1e-6, "{stamp}: {} {}", at(15), at(12));
                assert_eq!(at(30), stamp, "ten columns past the zone");
                assert!((0..gw).all(|x| at(x).abs() <= stamp.abs() && at(x) * stamp >= 0.0), "{stamp}");
            }
        }
    }

    /// Protects: CB-2's join (study section 11.1, stage 3): on land the envelope adds its metres at `(1 - c0) / peak_m`
    /// field units a metre (the finished world's scale), a basin cannot take land under a quarter of its height above the
    /// coast, a sea cell keeps its belt-free value, and the core rises out of the sea only where the crest carries it
    /// above the coast; the envelope stands on `under` (the stamps it replaces taken off), not on `raw0`. Here `raw0` runs
    /// 0.0 to 0.9 over ten cells; half are sea, so the coast is 0.5 (`c0` = 5/9) and a metre is `(4/9) / 4 000` field
    /// units. The ground is [`ground_field`]'s, unlevelled (CB-3's levelling is the next test's), at `S0`'s own top, so
    /// its scale is `normalize_field(raw0)`'s (CB-3b's stamped scale is [`the_ground_reads_at_the_stamped_scale`]'s).
    /// MUTATIONS: `let per_m = (1.0 - c0) / peak_m.max(1.0);` as `let per_m = 1.0 / peak_m.max(1.0);`; `zone::CORE && v >
    /// c0` as `zone::CORE`; `*g = at_scale(u).max(` as `*g = at_scale(h0).max(` in [`ground_field`].
    #[test]
    fn the_envelope_joins_in_metres_and_keeps_the_sea() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let env = [0.0f32, 1000.0, 1000.0, 0.0, 2000.0, 0.0, 0.0, 1000.0, -5000.0, 0.0];
        let z = [zone::NONE, zone::CORE, zone::FOLD_BELT, zone::NONE, zone::CORE, zone::NONE, zone::NONE, zone::INTERNAL, zone::FORELAND_BASIN, zone::NONE];
        let join = |under: &[f32]| join_envelope(&raw0, under, &ground_field(&raw0, under, &z, 0.5, raw0[9]).0, &env, &z, &Arcs::default(), 0.5, 4000.0);
        let f = join(&raw0);
        // `normalize_field`'s range is the f32 0.9 (`raw0`'s top), not the f64 0.9.
        let mx = f64::from(raw0[9]);
        let n0 = |i: usize| f64::from(raw0[i]) / mx;
        let (c0, per_m) = (f64::from(raw0[5]) / mx, (1.0 - f64::from(raw0[5]) / mx) / 4000.0);
        let close = |i: usize, want: f64| assert!((f64::from(f[i]) - want).abs() < 1e-6, "cell {i}: {} against {want}", f[i]);
        close(7, n0(7) + 1000.0 * per_m);
        close(8, c0 + 0.25 * (n0(8) - c0));
        close(9, 1.0);
        for i in [0, 1, 2, 3] {
            assert_eq!(f[i], n0(i) as f32, "sea cell {i} keeps its value");
        }
        close(4, n0(4) + 2000.0 * per_m);
        assert!(f64::from(f[4]) > c0, "a core crest carried above the coast rises out of the sea");
        // A stamp taken off cell 7 (0.7 -> 0.6 under the belt): the envelope stands on what is left.
        let mut under = raw0.clone();
        under[7] = 0.6;
        let g = join(&under);
        assert!((f64::from(g[7]) - (0.6f32 as f64 / mx + 1000.0 * per_m)).abs() < 1e-6, "{}", g[7]);
    }

    /// Protects: the wall fix (owner Ruling KR's related finding, `on_ground`). A core cell `S0` put under the sea only by a
    /// stamp (its `under`, the stamps taken off, stands over the coast) is ground like its neighbours: [`ground_field`]
    /// reads it at the stamped scale (cell 4: `under` 0.8, `S0` 0.4), and [`join_envelope`] stands the envelope on the
    /// levelled ground the engine gives it (here 0.6, as if levelled down), not on the unlevelled `under`; so it matches the
    /// land cell beside it (cell 5, the same levelled ground and envelope) to the digit. A cell outside the core with the
    /// same `under` (cell 3) and a core cell whose `under` stays under the coast (cell 2, an arc offshore) keep their
    /// sea values. MUTATIONS: `z == zone::CORE && ` dropped from `on_ground` (cell 3 becomes ground); `&& f64::from(under)
    /// >= coast` as `&& true` (cell 2 becomes ground); `if on_ground(h0, u, z, coast) {` as `if f64::from(h0) >= coast {`
    /// in [`join_envelope`] (cell 4 stands on the unlevelled `under`).
    #[test]
    fn a_core_cell_the_stamp_sank_is_ground_like_the_land_beside_it() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let mut z = [zone::NONE; 10];
        (z[2], z[3], z[4], z[5]) = (zone::CORE, zone::NONE, zone::CORE, zone::CORE);
        let mut under = raw0.clone();
        (under[3], under[4]) = (0.8, 0.8);
        let (mut ground, sea) = ground_field(&raw0, &under, &z, 0.5, raw0[9]);
        let mx = f64::from(raw0[9]);
        let n0 = |i: usize| f64::from(raw0[i]) / mx;
        let at_scale = |v: f64| sea + (1.0 - sea) * (v - 0.5) / (mx - 0.5);
        assert!((f64::from(ground[4]) - at_scale(0.8)).abs() < 1e-6, "read at the stamped scale: {}", ground[4]);
        assert_eq!((ground[2], ground[3]), (n0(2) as f32, n0(3) as f32), "cells 2 and 3 are still sea floor");
        ground[4] = 0.6;
        ground[5] = 0.6;
        let env = [0.0f32, 0.0, 0.0, 0.0, 1000.0, 1000.0, 0.0, 0.0, 0.0, 0.0];
        let f = join_envelope(&raw0, &under, &ground, &env, &z, &Arcs::default(), 0.5, 4000.0);
        let per_m = (1.0 - sea) / 4000.0;
        assert!((f64::from(f[4]) - (0.6 + 1000.0 * per_m)).abs() < 1e-6, "levelled ground plus the envelope: {}", f[4]);
        assert_eq!(f[4], f[5], "no wall where the coast ran");
        assert_eq!((f[2], f[3]), (n0(2) as f32, n0(3) as f32), "the sea keeps its value");
    }

    /// Protects: CB-3's order (owner Ruling KK item 2; study section 11.1, stage 3: "`remap_land_heights` runs on `S0`'s
    /// land ... This is `L`. ... `S3 = L + E`. Nothing levels it afterwards"). [`ground_field`] gives the sea level as the
    /// coast's level in `normalize_field(raw0)`'s units (5/9 here, `raw0` as the test above) and never sinks a land cell
    /// whose stamp was taken off under a quarter of its height above the coast; [`join_envelope`] then adds the envelope
    /// on the ground the engine levelled, not on the unlevelled one: a land cell with no envelope is exactly its levelled
    /// ground, one with 1 000 m is that plus 1 000 m, a foreland basin is floored at a quarter of its levelled height above
    /// the coast, and a levelling that wrongly touched a sea cell does not reach the field. The stand-in levelling halves
    /// every land cell's height above the coast (the real one, `hypsometry::remap_land_heights`, is the engine's).
    /// The ground is read at `S0`'s own top here (CB-3's scale). MUTATIONS: `let g = f64::from(g);` as `let g =
    /// f64::from(*f);` (the envelope on the unlevelled field); `(g - c0)) as f32` as `(f64::from(*f) - c0)) as f32` (the
    /// floor read off the unlevelled field); the floor in [`ground_field`] dropped (`.max(c0 +
    /// f64::from(COAST_FLOOR_SHARE) * (at_scale(h0) - c0))` removed).
    #[test]
    fn the_envelope_stands_on_the_levelled_ground() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let mx = f64::from(raw0[9]);
        let n0 = |i: usize| f64::from(raw0[i]) / mx;
        let mut under = raw0.clone();
        under[6] = -1.0;
        let (mut ground, sea) = ground_field(&raw0, &under, &[zone::NONE; 10], 0.5, raw0[9]);
        assert_eq!(sea, f64::from(raw0[5]) / mx, "the sea level is the coast's, in the normalised field");
        assert!((f64::from(ground[6]) - (sea + 0.25 * (n0(6) - sea))).abs() < 1e-6, "a stamp taken off keeps land above the coast: {}", ground[6]);
        for i in 0..5 {
            assert_eq!(ground[i], n0(i) as f32, "sea cell {i} keeps S0's value");
        }
        // The stand-in levelling, and a stray write to a sea cell the join must not pass on.
        for g in ground.iter_mut().filter(|g| f64::from(**g) > sea) {
            *g = (sea + 0.5 * (f64::from(*g) - sea)) as f32;
        }
        ground[2] = 0.99;
        let env = [0.0f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1000.0, -5000.0, 0.0];
        let z = [zone::NONE, zone::NONE, zone::NONE, zone::NONE, zone::NONE, zone::NONE, zone::NONE, zone::FOLD_BELT, zone::FORELAND_BASIN, zone::NONE];
        let f = join_envelope(&raw0, &under, &ground, &env, &z, &Arcs::default(), 0.5, 4000.0);
        let per_m = (1.0 - sea) / 4000.0;
        let close = |i: usize, want: f64| assert!((f64::from(f[i]) - want).abs() < 1e-6, "cell {i}: {} against {want}", f[i]);
        assert_eq!(f[9], ground[9], "no envelope: the levelled ground itself");
        close(7, f64::from(ground[7]) + 1000.0 * per_m);
        close(8, sea + 0.25 * (f64::from(ground[8]) - sea));
        assert_eq!(f[2], n0(2) as f32, "a sea cell keeps its belt-free value whatever the ground says");
    }

    /// Protects: CB-3b (owner Ruling KP (b), "scale on the old field"): [`ground_field`] reads land at the stamped
    /// field's scale, a cell's height above the coast over the stamped field's height above the coast, so the plains
    /// keep the metres they had with the old mountains; the coast's level, the sea and the floor keep their rules at that
    /// scale, and a stamped top under `S0`'s own counts as `S0`'s own. `raw0` runs 0.0 to 0.9 over ten cells, half under
    /// the sea (coast 0.5, `c0` = 5/9); the stamped field's top is 1.3, so land spans 0.8 above the coast where `S0`'s
    /// own range gave 0.4: `S0`'s top cell (0.9) stands at 5/9 + 4/9 x 0.4 / 0.8 = 7/9 (1 at `S0`'s own scale), 0.7 at
    /// 2/3, the coast at 5/9, and a cell whose stamp took it under the sea (0.6 -> -1.0) at the floor, 5/9 + 1/4 x 4/9 x
    /// 0.1 / 0.8 = 41/72. Literals, worked by hand. MUTATIONS: `let span = f64::from(top.max(own_top)) - coast;` as `let
    /// span = f64::from(own_top) - coast;` (CB-3's own range); as `let span = f64::from(top) - coast;` (the clamp gone,
    /// a stamped top of 0.7 stretches the ground past `S0`'s range); `(at_scale(h0) - c0)` as `(f64::from(*g) - c0)`
    /// (the floor read at `S0`'s own scale).
    #[test]
    fn the_ground_reads_at_the_stamped_scale() {
        let raw0: Vec<f32> = (0..10).map(|i| i as f32 / 10.0).collect();
        let mut under = raw0.clone();
        under[6] = -1.0;
        let close = |g: &[f32], i: usize, want: f64| assert!((f64::from(g[i]) - want).abs() < 1e-6, "cell {i}: {} against {want}", g[i]);
        let (g, sea) = ground_field(&raw0, &under, &[zone::NONE; 10], 0.5, 1.3);
        assert!((sea - 5.0 / 9.0).abs() < 1e-6, "the coast's level does not move: {sea}");
        close(&g, 9, 7.0 / 9.0);
        close(&g, 7, 2.0 / 3.0);
        close(&g, 5, 5.0 / 9.0);
        close(&g, 6, 41.0 / 72.0);
        for i in 0..5 {
            assert_eq!(g[i], (f64::from(raw0[i]) / f64::from(raw0[9])) as f32, "sea cell {i} keeps S0's value");
        }
        // A stamped top under S0's own (0.7 < 0.9): S0's own range, never a stretch past it.
        let (g, _) = ground_field(&raw0, &raw0, &[zone::NONE; 10], 0.5, 0.7);
        close(&g, 9, 1.0);
        close(&g, 7, 7.0 / 9.0);
    }
}
