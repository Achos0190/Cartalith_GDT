//! **Orogen relief** -- a dissected mountain-range height term localised to
//! the orogenic belts (owner Ruling CU item 1, 2026-10-19;
//! `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1 at its §4 defaults, and
//! that document's §7.7 for the follow-up that replaced the first build's
//! ridged term).
//!
//! **Why it exists.** The investigation measured the reference height formula
//! (`compute_height`, `0.5 + a·(0.40·base + 0.50·t) + … + b·noise·(…)`) on
//! nine worlds and found that the boundary-stress / orogeny term `t` is a
//! smooth function of distance to the boundary, so every belt is one smooth
//! swell (71077345's: about 1.6 km over a 17 km half-height width, flanks
//! about 5°), and that the only rough term, `b·noise`, is uniform over the
//! map, so it does not concentrate crests in the belt: in the top decile of
//! land the median slope was 0.3-2.8° and crest cells were no denser than in
//! the lowlands. Nothing downstream (shading, detail synthesis, look) can show
//! a range that is not in the height field.
//!
//! **What it does.** Three steps, all inside the belt:
//! 1. **The belt.** `compute_height`'s own uplift term `t` (`stress` on
//!    classic worlds, the orogeny field plus the negative stress on
//!    world-structure worlds) is spread by a kilometre-sized blur
//!    ([`OrogenTuning::belt_km`]) -- the raw term is a 17 km-wide swell, far
//!    narrower than a range -- normalised by its own 99.5th percentile and
//!    passed through a smoothstep ([`belt_weight`]).
//! 2. **Relief** ([`apply_orogen_relief`]): a smooth lift of the belt
//!    ([`OrogenTuning::lift_m`]) plus **slope-aligned gullies**
//!    ([`gully_noise`]): ridges and valleys that run down the range's own
//!    regional slope, finer octaves running down the walls of coarser ones, so
//!    the range reads as a spine with branching spurs. The octaves are keyed
//!    to **kilometres** (a 3 000 km world gets the same-sized valleys as an
//!    800 km one, in fewer cells), the finest stops at two grid cells, and the
//!    amplitude is in **metres** through the world's `metersPerUnit`
//!    anchoring (`1 - sea` maps to `peak_m`).
//! 3. **Dissection** (`cartalith_engine`'s `orogen_dissect`, which needs
//!    `cartalith-erosion` and so lives there): stream power inside the belt
//!    with the routing refreshed, which deepens the valleys toward the belt's
//!    own forelands.
//!
//! The light stream-power pass, the channel carve and the glacial pass that
//! run later in `generate_terrain` then work on this relief, and the closed
//! hollows all of them leave inside the belt are drained at the very end by
//! [`breach_belt_pits`]. [`soft_ceiling`] is H2, the smooth top that replaces
//! the clip at 1.
//!
//! **What the first build did instead, and why it went** (2026-10-19, the
//! follow-up; measured in the investigation's §7.7): the relief term was a
//! ridged multifractal (Musgrave), whose crests follow the closed zero
//! contours of its noise. Its 20 km first octave drew ring-shaped crests --
//! meandering, worm-like at 3 000 km x16 -- and every ring enclosed a hollow,
//! which the late Priority-Flood fill turned into a dead-flat basin (flat
//! tan basins at x4-x16). Switching the ridged term off left 2-4x fewer flat
//! patches on its own; the gullies have no closed contour by construction.
//! The late fill became a breach for the same defect.
//!
//! **What it must never do.**
//! - Move a cell across the land/sea split **at this stage**: a land cell is
//!   never lowered below `sea + floor_m` and a sea cell is never touched. (The
//!   end-to-end land mask still moves slightly, because later stages read the
//!   new relief -- the archetype sea-level anchor is re-taken after volcanism,
//!   and the light pass, carve and coastal passes respond; measured in the
//!   investigation's §7.)
//! - Run on the parity path: it is reached only through
//!   `TectonicParams::orogen_relief`, `false` in `WorldParams::defaults` and
//!   every JS-captured golden (`DECISIONS.md` §7p; `MISTAKES.md` "Change
//!   generated output").
//! - Read anything but its inputs, or the host's `libm`: a pure function of
//!   the field, `t`, the seed and the scale, through the vendored `js_exp`,
//!   integer hashing and `+ - * /`, so a seeded world is the same on every
//!   platform.

use cartalith_jsmath::{js_exp, js_log, smoothstep};
use cartalith_noise::gpu_hash;
use rayon::prelude::*;

/// The narrowest the gully noise's first lattice cell may be, in grid cells. A stripe's
/// period is one lattice cell, so at 2 cells (a 20 km wavelength on 9.4 km cells) it sat
/// on the grid's Nyquist limit and drew alternate columns 150 m apart on a 256 x 192
/// world's high plateau: the vertical streaks on the map's snow. Ablated to this term
/// (`cartalith-godot/tests/params_it/ice_column_ripple.rs`, seed 4242 at 2 400 km: `orogen_relief`
/// off reads 0.64 grid-scale alternation along x, on 1.374). Measured at the first lattice
/// cell's minimum width 2 / 4 / 5 / 6 / 8 cells: 1.374 / 1.189 / 1.054 / 0.978 / 0.901
/// (along y 1.224 / 1.140 / 1.052 / 0.973 / 0.914), so 6 is the least that is isotropic
/// (x within 0.01 of y). A labelled judgement from that sweep. A no-op wherever the grid
/// already resolves the wavelength: every world with cells under about 3.3 km at 20 km,
/// which includes the 800 km worlds from 256 cells up.
pub const MIN_LATTICE_CELLS: f64 = 6.0;

/// The tuning of [`apply_orogen_relief`], of the engine's dissection pass
/// (`cartalith_engine`'s `orogen_dissect`) and of the late breach
/// ([`breach_belt_pits`]). None is from the reference, which has no such term.
/// Each is a labelled judgement chosen by measurement on the investigation's
/// worlds (`MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §7 and §7.7 record
/// the arms); the reason for each is beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrogenTuning {
    /// A smooth lift of the whole belt at full weight, in metres, so the range
    /// stands above its forelands rather than being hills on a plain. 400: at
    /// 900 m the belt crests (p99 up to 3 700 m) left no headroom under the
    /// 4 000 m ceiling for the volcanoes standing on them (§7).
    pub lift_m: f64,
    /// Half-width, in kilometres, of the box blur (three passes) that spreads
    /// the narrow uplift term into a belt. 30: the investigation measured
    /// 71077345's swell at 17 km half height, far narrower than a range, and
    /// an unspread weight put relief on the swell's crest only (§7, first arm).
    pub belt_km: f64,
    /// Belt weight: `smoothstep(lo, hi, spread_t / p995(spread_t))`.
    pub mask_lo: f64,
    pub mask_hi: f64,
    /// The first gully octave's lattice spacing, in kilometres: the spacing
    /// of the main valleys. 20: kept from the first build (§7), where 40 km
    /// read as too few, too wide valleys; real ranges' main valleys sit some
    /// 10-20 km apart.
    pub wavelength_km: f64,
    /// Peak-to-trough amplitude, in metres, of the gully term at full belt
    /// weight. 3 000: at 1 500 (the ridged term's amplitude) the gullies were
    /// faint beside the dissection's own texture; at 4 000 the deepest valley
    /// heads closed into more hollows (flat patches 0.0029 -> 0.0087 of land
    /// on 71077345 before the breach, §7.7).
    pub gully_amp_m: f64,
    /// The gully octaves' decay: octave `o` weighs `2^(-gully_h·o)`. 1.5: at
    /// 1.0 every octave added the same slope (each halves in height and
    /// doubles in frequency) and the fine ones drew a scribble over the spurs;
    /// at 1.5 the main valleys lead and the fine ones branch off them (§7.7).
    pub gully_h: f64,
    /// The slope -- as a fraction of the gully amplitude per first-octave
    /// lattice unit -- at which a gully octave reaches half its amplitude, so
    /// flat ground (no slope, no direction to run in) gets almost none. 0.2:
    /// at 0.5 the flanks away from the spine stayed nearly smooth.
    pub gully_slope_ref: f64,
    /// The blur of the regional slope the gullies follow, as a fraction of
    /// the first octave's lattice, so `compute_height`'s uniform `b·noise`
    /// roughness does not steer them. 0.25: a labelled judgement.
    pub gully_base_blur: f64,
    /// A dome of the belt's weight, in metres, added to the field for the
    /// gullies' **direction only** (never to the height): the belt's 400 m lift
    /// has a flat top, where the regional slope -- and so the gullies'
    /// direction -- was noise. 1 500: spurs run off the spine across the whole
    /// belt instead of only near the original swell (§7.7, arms g7-g8).
    pub gully_dir_lift_m: f64,
    /// Ramp, in metres above sea level, over which the term fades in from the
    /// coast, and the floor a lowered land cell keeps above sea level.
    pub coast_ramp_m: f64,
    pub floor_m: f64,
    /// The dissection pass: iterations, the stream-power `K`, how often the
    /// routing is rebuilt, and the belt weight below which a cell is pinned.
    /// 24 / 0.03 / 4 (six routings): sharper valleys than 16 iterations
    /// (four routings, arm E) for two more routings, each about half a second
    /// of a release generation at 2048 x 1311 (§7.6 measured the whole term at
    /// +3.4 s; owner Ruling CV accepted the 24 iterations), and cheaper than
    /// 30 iterations rebuilt every 3 (ten routings, arm A). 0.02: a cell with
    /// a belt weight under 2 % is foreland.
    pub dissect_iters: u32,
    pub dissect_k: f64,
    pub dissect_refresh: usize,
    pub dissect_pin_below: f32,
    /// [`breach_belt_pits`]' deepest notch, in metres below the sill. 50: with
    /// no cap a notch reached 850 m and drew a straight trench across a range
    /// at x64 (314159 earth, §7.7); at 50 m no trench reads, and only a
    /// hollow deeper than that keeps a filled (flat) floor, 50 m below its
    /// sill (flat-patch share 0.0001-0.0063 of land against 0.0004-0.0302
    /// with the fill).
    pub breach_max_depth_m: f64,
}

impl Default for OrogenTuning {
    /// The tuned values, each explained at its field above. Changing one changes the generated world, so it needs a re-baseline (`DECISIONS.md` §7p).
    fn default() -> Self {
        Self {
            lift_m: 400.0,
            belt_km: 30.0,
            mask_lo: 0.10,
            mask_hi: 0.55,
            wavelength_km: 20.0,
            gully_amp_m: 3000.0,
            gully_h: 1.5,
            gully_slope_ref: 0.2,
            gully_base_blur: 0.25,
            gully_dir_lift_m: 1500.0,
            coast_ramp_m: 300.0,
            floor_m: 10.0,
            dissect_iters: 24,
            dissect_k: 0.03,
            dissect_refresh: 4,
            dissect_pin_below: 0.02,
            breach_max_depth_m: 50.0,
        }
    }
}

/// The belt weight in `[0, 1]` per cell from the uplift term `t`
/// (`compute_height`'s own `t`): its positive part spread by three box-blur
/// passes of radius `r` cells (`r = 0`: no spread; `wrap` wraps east-west),
/// then `smoothstep(lo, hi, spread / p995)`, where `p995` is the 99.5th
/// percentile of the spread field's positive cells (a percentile, not the
/// maximum, so one spike does not dim every belt). All zeros when `t` has no
/// positive cell -- a world with no compressive boundary gets no ranges.
pub fn belt_weight(t: &[f32], gw: usize, gh: usize, r: i64, wrap: bool, tuning: &OrogenTuning) -> Vec<f32> {
    let mut b: Vec<f32> = t.iter().map(|&v| v.max(0.0)).collect();
    if r > 0 {
        let mut tmp = vec![0f32; b.len()];
        for _ in 0..3 {
            crate::box_h(&b, &mut tmp, gw, gh, r, wrap);
            crate::box_v(&tmp, &mut b, gw, gh, r);
        }
    }
    let mut pos: Vec<f32> = b.iter().copied().filter(|&v| v > 0.0).collect();
    if pos.is_empty() {
        return vec![0.0; b.len()];
    }
    let k = ((pos.len() - 1) as f64 * 0.995).round() as usize;
    let (_, p, _) = pos.select_nth_unstable_by(k, |a, b| a.total_cmp(b));
    let s = (*p as f64).max(1e-9);
    b.par_iter().map(|&v| smoothstep(tuning.mask_lo, tuning.mask_hi, (v.max(0.0) as f64) / s) as f32).collect()
}

/// `(cos 2πx, sin 2πx)` from `+ - * /` and two `round`s only, so a seeded
/// world is the same on every platform (the host's `f64::cos` is not
/// guaranteed identical across platforms; the vendored `js_cos` is, but costs
/// more than this term can afford at 25 kernel points per cell and octave).
/// The argument is reduced to `[-1/2, 1/2]` turns, then about the nearest
/// quarter turn to `[-1/8, 1/8]` turns, where the degree-10 / 11 Taylor
/// polynomials below are accurate to about `1e-10` -- far below what an `f32`
/// height can hold.
fn cos_sin_turns(x: f64) -> (f64, f64) {
    let r = x - x.round();
    let q = (r * 4.0).round();
    let a = (r - q * 0.25) * std::f64::consts::TAU;
    let a2 = a * a;
    let c = 1.0 - a2 / 2.0 * (1.0 - a2 / 12.0 * (1.0 - a2 / 30.0 * (1.0 - a2 / 56.0 * (1.0 - a2 / 90.0))));
    let s = a * (1.0 - a2 / 6.0 * (1.0 - a2 / 20.0 * (1.0 - a2 / 42.0 * (1.0 - a2 / 72.0 * (1.0 - a2 / 110.0)))));
    // Rotate back by the quarter turns taken out (`q` is -2..=2; ±2 are the
    // same half turn).
    match q as i64 {
        0 => (c, s),
        1 => (-s, c),
        -1 => (s, -c),
        _ => (-c, -s),
    }
}

/// The squared radius, in lattice units, of [`gully_noise`]'s kernel across
/// the slope (1.25²). A labelled judgement: wide enough that two or three
/// stripes overlap at every point (so the blend reads as branching gullies,
/// not one stripe per cell), with the reach along the slope set by
/// [`GULLY_STRETCH`].
const GULLY_R2: f64 = 1.5625;

/// How much farther [`gully_noise`]'s kernel reaches along the slope than
/// across it, so one point's stripe draws a gully about that much longer than
/// it is wide. 1.6: a labelled judgement; with it the kernel's reach
/// (1.25 · 1.6 = 2 lattice units) is covered exactly by the 5 x 5 block of
/// jittered points [`gully_noise`] visits (a point two cells out is at least
/// 2.25 units away). Raising it past 1.6 needs a wider block.
const GULLY_STRETCH: f64 = 1.6;

/// The largest turn, in turns either way, by which a point's stripe is set off
/// the local slope, and the spread of the points' strengths (`1 - VARY..1`).
/// Without them a uniform regional slope drew a comb of equally spaced,
/// parallel, equal gullies (314159's belt at x4, §7.7). 0.06 turns (22°) and
/// 0.5: labelled judgements, read in the frames.
const GULLY_TURN: f64 = 0.06;
// The spread of the points' strengths, 1 - 0.5 .. 1; a labelled judgement read in the frames (see above).
const GULLY_VARY: f64 = 0.5;

/// Ruling IQ item 2 (owner, 2026-12-01): the gully lattice's per-point
/// variation where [`MIN_LATTICE_CELLS`] clamps the first lattice and
/// [`OrogenInputs::irregular`] is on, as `(jitter span, turn, strength spread,
/// spacing spread)`. Today's `(0.5, GULLY_TURN, GULLY_VARY, 0)` drew a regular
/// 117 km comb on a 40 075 km world (`docs/evidence/planet-look-2026-11-30/`
/// C2). Irregular: each point is jittered over its whole lattice cell (1.0, so
/// neighbouring points sit 0-2 units apart instead of 0.5-1.5), turned up to
/// 0.15 turns (54°) off the slope, given a strength of `1 - 0.8 .. 1`, and its
/// stripe's spacing scaled by `1 ± 0.4`. All four are labelled judgements read
/// on the owner's world (seed 810621) in `docs/evidence/gully-snowline-iq-2026-12-01/`;
/// the spacing CV they give is measured there. The 5 x 5 block still covers
/// the kernel: a point three cells out is more than 2 units away, and the
/// kernel's reach is exactly 2 (`GULLY_STRETCH`).
const GULLY_IRREGULAR: (f64, f64, f64, f64) = (1.0, 0.15, 0.8, 0.4);

/// Ruling IQ item 2's coarser variation: every block of `GULLY_PATCH.0` x
/// `GULLY_PATCH.0` lattice cells (3 x 3: about 350 km on a 40 075 km world, a
/// belt's width) scales its points' stripe spacing by one more factor of
/// `1 ± GULLY_PATCH.1`, so neighbouring stretches of a range carry visibly
/// different rib spacings, not one jittered comb. The per-point spread alone
/// is averaged away by the kernel's overlap (measured: CV 0.463 → 0.484 on
/// 810621). Labelled judgements read in the frames of
/// `docs/evidence/gully-snowline-iq-2026-12-01/`.
const GULLY_PATCH: (i64, f64) = (3, 0.45);

/// One octave of **gully noise** at lattice coordinate `(x, y)`: ridges and
/// valleys whose crest lines run along the unit direction `along` (the local
/// downslope direction), spaced about one lattice unit apart across it.
/// Returns the value in `[-1, 1]` and its gradient in lattice units.
///
/// The construction is the "erosion noise" of the procedural-terrain
/// literature (Íñigo Quílez's slope-aligned gullies, popularised as Clay
/// John's *Eroded Terrain Noise*, Shadertoy, 2020; Rune Skovbo Johansen's
/// *Advanced Terrain Erosion Filter*, 2025 -- cited from memory, not opened in
/// this pass): each jittered lattice point carries a cosine stripe across
/// `along`, and the stripes of the nearby points are blended with a compact
/// smooth weight, elongated along the slope. A stripe aligned with the slope
/// has no closed contour, so the term cannot enclose a hollow the way the
/// ridged term it replaced did (see the module doc).
///
/// `px` is the lattice's x period under world wrap.
///
/// `irregular` (Ruling IQ item 2) takes [`GULLY_IRREGULAR`]'s per-point
/// variation instead of today's; off, every statement is today's.
fn gully_noise(x: f64, y: f64, along: (f64, f64), seed: i32, px: Option<i32>, irregular: bool) -> (f64, f64, f64) {
    let (span, max_turn, vary, spread) = if irregular { GULLY_IRREGULAR } else { (0.5, GULLY_TURN, GULLY_VARY, 0.0) };
    let lo = 0.5 - span / 2.0;
    let (xi, yi) = (x.floor() as i64, y.floor() as i64);
    let (mut v, mut gx, mut gy, mut wt) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for dy in -2..=2i64 {
        for dx in -2..=2i64 {
            let (cx, cy) = (xi + dx, yi + dy);
            let hx = match px {
                Some(p) => cx.rem_euclid(p as i64),
                None => cx,
            };
            // The feature point of lattice cell (cx, cy), jittered within the
            // cell's middle half, `[0.25, 0.75)` on each axis (two streams of
            // one hash), so the own cell's point is never more than 1.07
            // units away and the weight sum is never zero.
            let jx = lo + span * (gpu_hash(hx as i32, cy as i32, seed) as f64 / 4_294_967_296.0);
            let jy = lo + span * (gpu_hash(hx as i32, cy as i32, seed.wrapping_add(101)) as f64 / 4_294_967_296.0);
            let (ddx, ddy) = (x - (cx as f64 + jx), y - (cy as f64 + jy));
            // The point's own turn off the slope and its own strength (see
            // `GULLY_TURN`), from a third stream of the hash.
            let hr = gpu_hash(hx as i32, cy as i32, seed.wrapping_add(211));
            let turn = max_turn * (2.0 * ((hr & 0xffff) as f64 / 65_536.0) - 1.0);
            let strength = 1.0 - vary * ((hr >> 16) as f64 / 65_536.0);
            // Ruling IQ item 2: the stripe's own spacing, from a fourth stream
            // (exactly 1 when `spread` is 0, so today's arithmetic is kept).
            let k = if spread > 0.0 {
                let u = |a: i64, b: i64, s: i32| 2.0 * (gpu_hash(a as i32, b as i32, seed.wrapping_add(s)) as f64 / 4_294_967_296.0) - 1.0;
                let (pc, pk) = GULLY_PATCH;
                (1.0 + spread * u(hx, cy, 307)) * (1.0 + pk * u(hx.div_euclid(pc), cy.div_euclid(pc), 401))
            } else {
                1.0
            };
            let (ct, st) = cos_sin_turns(turn);
            let al = (along.0 * ct - along.1 * st, along.0 * st + along.1 * ct);
            let across = (-al.1, al.0);
            let ua = ddx * al.0 + ddy * al.1;
            let ux = ddx * across.0 + ddy * across.1;
            let d2 = ux * ux + ua * ua / (GULLY_STRETCH * GULLY_STRETCH);
            // A compact Gaussian stand-in, `(1 - d²/R²)³` for `d < R`: smooth,
            // zero outside, and only `+ *` (no `exp`).
            if d2 >= GULLY_R2 {
                continue;
            }
            let kw = 1.0 - d2 / GULLY_R2;
            let w = kw * kw * kw;
            let (c, s) = if spread > 0.0 { cos_sin_turns(ux * k) } else { cos_sin_turns(ux) };
            v += w * strength * c;
            // d/dp cos(2π·ux) = -2π·sin(2π·ux)·across (the weight's own
            // derivative left out, as the literature does: it only rounds the
            // stripes' ends).
            gx -= w * strength * s * std::f64::consts::TAU * k * across.0;
            gy -= w * strength * s * std::f64::consts::TAU * k * across.1;
            wt += w;
        }
    }
    if wt <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    (v / wt, gx / wt, gy / wt)
}

/// Everything [`apply_orogen_relief`] reads besides the field.
pub struct OrogenInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub seed: i32,
    pub map_width_km: f64,
    pub peak_m: f64,
    /// The sea level the land/sea split is judged at (the archetype's
    /// re-anchored level on world-structure worlds).
    pub sea: f64,
    /// `compute_height`'s uplift term `t`, per cell.
    pub t: &'a [f32],
    /// Ruling IQ item 2 (`WorldParams::tect.orogen_gully_irregular`): vary each
    /// gully point's spacing, turn and strength ([`GULLY_IRREGULAR`]) where
    /// [`MIN_LATTICE_CELLS`] clamps the first lattice. Inert where it does not.
    pub irregular: bool,
    /// CB-0 of the causal belt pipeline (`WorldParams::tect.belt_causal`, owner Rulings KK and KM;
    /// `MOUNTAIN_BELT_REALISM_STUDY.md` sections 11.1, stage 7, and 11.7): the zones the belt drew, per cell
    /// ([`crate::belt::Belt::zone`]), or `None` for the relief as it was before. With them the gully term is held off
    /// every zone [`gully_zone`] rejects and the lift off every drawn zone, each ramped in over [`ZONE_RAMP_KM`], so
    /// BR-3's folds are no longer buried under gullies that read no zone, fold or rock (Ruling KK's audit). A map with
    /// no zone drawn (`zone::NONE` everywhere) gets exactly the relief it got before.
    pub zone: Option<&'a [u8]>,
}

/// CB-0: whether a belt zone keeps the gully term ([`OrogenInputs::zone`]). Not in the fold-and-thrust belt, the
/// internal zone, the retro wedge, the foreland basin or the basement arches (`MOUNTAIN_BELT_REALISM_STUDY.md`
/// section 11.7, CB-0's row): those are folded or flat cover, whose ridges are the folds' (BR-3) and whose valleys
/// the dissection cuts. Kept in the core, the plateau, the forearc and the trench (under the sea, so inert), and where
/// no belt is drawn (`NONE`: island arcs, rifts and transforms keep their stamps and their gullies). Stage 7 of the
/// design narrows it to a collision's crystalline core, or removes it, on CB-8's sheets (decision O5). Must never
/// read anything but the zone code.
#[must_use]
pub fn gully_zone(z: u8) -> bool {
    use crate::belt::zone::{BASEMENT_ARCHES, FOLD_BELT, FORELAND_BASIN, INTERNAL, RETRO};
    !matches!(z, FOLD_BELT | INTERNAL | RETRO | FORELAND_BASIN | BASEMENT_ARCHES)
}

/// CB-0: the half-width, km, of the box blur (three passes) that ramps the gully term and the lift in and out at a
/// zone edge ([`OrogenInputs::zone`]), so neither steps at a line: at full belt weight the gully term stands some
/// 1 500 m either side of the swell ([`OrogenTuning::gully_amp_m`] peak to trough), and a step that size across one
/// 1.6 km cell (a 3 200 km map at 2 048 cells) would draw a scarp along every core edge. 10: half the first gully
/// octave's spacing ([`OrogenTuning::wavelength_km`]), so the ramp spans about one main valley. A labelled judgement,
/// not a measurement.
pub const ZONE_RAMP_KM: f64 = 10.0;

/// Adds the belt-localised gully relief to `field` (see the module doc).
/// Returns the belt weight it used (all zeros when the world has no belt),
/// so the caller's dissection pass works on exactly the same belt.
///
/// With [`OrogenInputs::zone`] (CB-0, `tect.belt_causal`), the lift is held off
/// every drawn belt zone and the gullies off the zones [`gully_zone`] rejects;
/// the belt weight returned is unchanged, so the dissection still runs over the
/// whole belt.
///
/// # Panics
/// If `t` or `field` is not `gw * gh` long.
pub fn apply_orogen_relief(field: &mut [f32], inp: &OrogenInputs, tn: &OrogenTuning) -> Vec<f32> {
    let (gw, gh) = (inp.gw, inp.gh);
    let n = gw * gh;
    assert!(field.len() == n && inp.t.len() == n, "orogen relief: field or t is not {gw}x{gh}");
    let cell_km = inp.map_width_km / gw as f64;
    let r = (tn.belt_km / cell_km).round().max(0.0) as i64;
    let m = belt_weight(inp.t, gw, gh, r, inp.world, tn);
    if m.iter().all(|&v| v == 0.0) {
        return m;
    }
    // Metres to field units (`metersPerUnit`'s anchoring).
    let unit = |metres: f64| crate::geology::m_to_norm(metres, inp.sea, inp.peak_m);
    let lift = unit(tn.lift_m);
    let ramp = unit(tn.coast_ramp_m).max(1e-9);
    let floor = inp.sea + unit(tn.floor_m);
    // Kilometre-keyed lattice: `f0` first-octave lattice cells across the map
    // width (a whole number, so the world-wrap period is exact), and as many
    // octaves as keep a lattice cell at least two grid cells wide. `f0` is also
    // capped so the first lattice cell is at least [`MIN_LATTICE_CELLS`] grid
    // cells wide: its stripe has a period of one lattice cell, and at two grid
    // cells that is the grid's own Nyquist limit (alternate columns, the
    // vertical streaks on a coarse world's snow; 2026-11-22). A no-op wherever
    // the grid already resolves the wavelength (cells under 5 km at 20 km).
    let f0_km = (inp.map_width_km / tn.wavelength_km).round().max(1.0);
    let f0 = f0_km.min((gw as f64 / MIN_LATTICE_CELLS).floor().max(1.0));
    // Ruling IQ item 2: only where the clamp binds.
    let irregular = inp.irregular && f0 < f0_km;
    let cells_per_lattice = gw as f64 / f0;
    // Counted, not `log2`'d, for the cross-platform reason in the module doc.
    let mut octaves = 1u32;
    while octaves < 8 && cells_per_lattice / f64::from(1u32 << octaves) >= 2.0 {
        octaves += 1;
    }
    let px = inp.world.then_some(f0 as i32);
    let seed = inp.seed.wrapping_add(0x6f72); // "or": this term's own stream
    // Octave `o` weighs `2^(-gully_h·o)` (through the vendored `js_exp`, not
    // `powf`), normalised so the octaves' peak-to-trough sum is `gully_amp_m`.
    let g_amp = unit(tn.gully_amp_m);
    let g_w: Vec<f64> = (0..octaves).map(|o| js_exp(-tn.gully_h * o as f64 * std::f64::consts::LN_2)).collect();
    let g_norm: f64 = 2.0 * g_w.iter().sum::<f64>();
    let g_w: Vec<f64> = g_w.iter().map(|w| g_amp * w / g_norm).collect();
    let slope_ref = (g_amp * tn.gully_slope_ref).max(1e-12);
    // The regional slope the gullies follow: the field plus a dome of the belt
    // weight (direction only, see `gully_dir_lift_m`), blurred so the uniform
    // `b·noise` roughness does not steer them, differenced per cell and
    // expressed per first-octave lattice unit (the unit the octave loop
    // accumulates in).
    let (bgx, bgy) = {
        let dl = unit(tn.gully_dir_lift_m);
        let mut b: Vec<f32> = (0..n).map(|i| (field[i] as f64 + m[i] as f64 * dl) as f32).collect();
        let rb = (cells_per_lattice * tn.gully_base_blur).round().max(1.0) as i64;
        let mut tmp = vec![0f32; n];
        for _ in 0..3 {
            crate::box_h(&b, &mut tmp, gw, gh, rb, inp.world);
            crate::box_v(&tmp, &mut b, gw, gh, rb);
        }
        let k = cells_per_lattice / 2.0;
        let at = |x: i64, y: i64| -> f64 {
            let x = if inp.world { x.rem_euclid(gw as i64) } else { x.clamp(0, gw as i64 - 1) };
            b[y.clamp(0, gh as i64 - 1) as usize * gw + x as usize] as f64
        };
        let gx: Vec<f32> = (0..n)
            .into_par_iter()
            .map(|i| {
                let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                ((at(x + 1, y) - at(x - 1, y)) * k) as f32
            })
            .collect();
        let gy: Vec<f32> = (0..n)
            .into_par_iter()
            .map(|i| {
                let (x, y) = ((i % gw) as i64, (i / gw) as i64);
                ((at(x, y + 1) - at(x, y - 1)) * k) as f32
            })
            .collect();
        (gx, gy)
    };
    let sample = |x: usize, y: usize| -> f64 {
        let lx = x as f64 / gw as f64 * f0;
        let ly = y as f64 / gw as f64 * f0;
        let i = y * gw + x;
        let (mut gx, mut gy) = (bgx[i] as f64, bgy[i] as f64);
        let mut total = 0.0;
        let mut f = 1.0f64;
        let mut pf = px;
        for (o, &w) in g_w.iter().enumerate() {
            // Each octave follows the slope so far -- the regional slope plus
            // every coarser octave's own -- so a fine octave runs down the
            // walls of the coarse gullies: branching, not parallel combs.
            // Flat ground (`s` far under `slope_ref`) gets almost none.
            let s = (gx * gx + gy * gy).sqrt();
            let along = if s > 0.0 { (gx / s, gy / s) } else { (1.0, 0.0) };
            let (v, dvx, dvy) = gully_noise(lx * f, ly * f, along, seed.wrapping_add(1000 + o as i32 * 7919), pf, irregular);
            let a = w * s / (s + slope_ref);
            total += a * v;
            gx += a * dvx * f;
            gy += a * dvy * f;
            f *= 2.0;
            pf = pf.map(|p| p * 2);
        }
        total
    };
    // The term's own mean over the belt (weighted by the belt), so the term
    // raises crests and lowers valleys about the swell rather than lifting
    // the whole belt.
    let r: Vec<f32> = (0..n).into_par_iter().map(|i| if m[i] > 0.0 { sample(i % gw, i / gw) as f32 } else { 0.0 }).collect();
    let (mut sw, mut swr) = (0.0f64, 0.0f64);
    for i in 0..n {
        let w = m[i] as f64;
        sw += w;
        swr += w * r[i] as f64;
    }
    let mean = if sw > 0.0 { swr / sw } else { 0.0 };
    // CB-0 (`zone`): per cell, the weight of the lift (1 where no zone is drawn) and of the gully term (1 in a zone
    // `gully_zone` keeps), each a 0/1 mask spread by [`ZONE_RAMP_KM`]'s blur. Without zones both are 1, and since a
    // product with 1.0 is exact, the update below is the one before CB-0 bit for bit.
    let zone_w = inp.zone.map(|z| {
        assert!(z.len() == n, "orogen relief: zone is not {gw}x{gh}");
        let rz = (ZONE_RAMP_KM / cell_km).round().max(0.0) as i64;
        let ramp = |keep: fn(u8) -> bool| -> Vec<f32> {
            let mut b: Vec<f32> = z.iter().map(|&v| f32::from(u8::from(keep(v)))).collect();
            if rz > 0 {
                let mut tmp = vec![0f32; n];
                for _ in 0..3 {
                    crate::box_h(&b, &mut tmp, gw, gh, rz, inp.world);
                    crate::box_v(&tmp, &mut b, gw, gh, rz);
                }
            }
            b
        };
        (ramp(|v| v == crate::belt::zone::NONE), ramp(gully_zone))
    });
    // Per cell: sea untouched (the `h0 < sea` early-out is also what the coast
    // ramp gives, `g = 0` below sea -- a mutation check found the two
    // equivalent, so the early-out is a statement of intent, not a second
    // guard); on land the term fades in over the coast ramp,
    // and a lowered cell keeps `floor` (or its own height, if it was already
    // below the floor), so no land cell becomes sea.
    field.par_iter_mut().enumerate().for_each(|(i, h)| {
        let h0 = *h as f64;
        if m[i] == 0.0 || h0 < inp.sea {
            return;
        }
        let g = smoothstep(0.0, 1.0, (h0 - inp.sea) / ramp);
        let (wl, wg) = zone_w.as_ref().map_or((1.0, 1.0), |(l, gz)| (l[i] as f64, gz[i] as f64));
        let d = m[i] as f64 * g * (lift * wl + (r[i] as f64 - mean) * wg);
        *h = (h0 + d).max(floor.min(h0)) as f32;
    });
    m
}

/// Drains every closed hollow of the belt by **breaching** -- lowering the
/// cells on the hollow's outlet path until it descends to fixed ground --
/// instead of raising the hollow to its spill level (the 2026-10-19
/// follow-up to Ruling CU item 1, defect (a): a filled hollow is a dead-flat
/// surface, and drew as a flat tan basin at x4-x16).
///
/// The method is Lindsay's hybrid breaching over Priority-Flood (Lindsay,
/// *Efficient hybrid breaching-filling sink removal methods for flow path
/// enforcement in digital elevation models*, Hydrological Processes 30, 2016;
/// Barnes, Lehman & Mulla, *Priority-flood*, Computers & Geosciences 62, 2014
/// -- both cited from memory, not opened in this pass). The flood is seeded
/// from the fixed ground around the region, as
/// [`crate::edifice_pits::fill_edifice_flank_pits`] seeds it, and each cell
/// remembers the cell it was reached from (so its path runs through the
/// lowest sill, by the flood's order). A cell reached at or below that cell's
/// height is a hollow floor: the path back from it is lowered one `f32` step
/// per cell below it until it meets ground already lower. The hollow keeps
/// its own floor and walls; a one-cell notch is cut through the sill.
///
/// Three cases are **filled** instead, each for a measured reason:
/// - a floor more than `max_depth` (field units) below the highest ground on
///   its path is first raised to `sill - max_depth`, so no notch is deeper
///   than that (uncapped, notches reached 850 m and drew straight trenches
///   across a range at x64);
/// - a floor at or just above the sea (one step per path cell) is raised one
///   step above the cell it was reached from, the fill this replaces: a notch
///   from it would dip under the sea and open the hollow to it as an inlet;
/// - a floor below the fixed ground its path ends on is raised to one step per
///   path cell above that ground, so the notch never has to dig the fixed
///   ground.
///
/// **Never** touches a cell whose `mask` is not
/// [`crate::edifice_pits::FLANK_FLANK`] (so the sea, the ground outside the
/// belt and every summit caldera keep their bytes), and never lowers a cell
/// below the sea. `mask` is the late belt mask the engine builds.
/// Connectivity is the water-body classifier's (4-connected), as in the fill.
/// Returns `(cells lowered, cells raised)`.
pub fn breach_belt_pits(gw: usize, gh: usize, wrap: bool, field: &mut [f32], mask: &[u8], sea: f64, max_depth: f64) -> (usize, usize) {
    breach(gw, gh, wrap, field, mask, sea, max_depth, false)
}

/// **The causal order's breach** (Ruling LC item 38): [`breach_belt_pits`], and water also passes over a corner.
///
/// The erosion before it cuts its valleys along eight directions, and the rivers after it are routed along eight; the flood
/// here, like the water map, knows four. A valley that takes one diagonal step is therefore closed to it by the two cells beside
/// that step, however deep the valley, and it filled whole canyons to 50 m under their rims: 67 m above the sea became 867 m. In
/// the reference's order the rivers have opened those steps before it runs. Here it opens them itself: where two cells touch at a
/// corner and both cells beside it stand higher, the lower of these is cut down to the higher of the two, the level at which
/// the water passes. A hollow that has no way out over a corner either is notched and filled as there.
///
/// It may open a gully that also had a way round over four neighbours no higher than its own bed (3 to 7 % of the cells it cuts, on
/// three worlds); telling them apart takes a second flood. It must never cut a wall outside the mask, nor any cell down to the sea.
pub fn breach_belt_valleys(gw: usize, gh: usize, wrap: bool, field: &mut [f32], mask: &[u8], sea: f64, max_depth: f64) -> (usize, usize) {
    breach(gw, gh, wrap, field, mask, sea, max_depth, true)
}

/// The four neighbours of cell `i`: west, east, north, south. `None` past an edge of the map; with `wrap`, a whole planet, the first and the
/// last column are neighbours and only the poles are edges.
pub(crate) fn beside4(i: usize, gw: usize, gh: usize, wrap: bool) -> [Option<usize>; 4] {
    let (x, y) = (i % gw, i / gw);
    [
        if x > 0 { Some(i - 1) } else { wrap.then(|| i + gw - 1) },
        if x + 1 < gw { Some(i + 1) } else { wrap.then(|| i + 1 - gw) },
        (y > 0).then(|| i - gw),
        (y + 1 < gh).then(|| i + gw),
    ]
}

/// The one body of [`breach_belt_pits`] and [`breach_belt_valleys`] (which passes `corners`).
///
/// `wrap` (OG-11c, `WorldParams::seam_fit`; a whole planet): water passes over the date line, which is then no way off the map.
#[allow(clippy::too_many_arguments)] // the map, its mask and the breach's limits
fn breach(gw: usize, gh: usize, wrap: bool, field: &mut [f32], mask: &[u8], sea: f64, max_depth: f64, corners: bool) -> (usize, usize) {
    use crate::edifice_pits::FLANK_FLANK;
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = gw * gh;
    assert!(field.len() >= n && mask.len() >= n, "breach_belt_pits: short field");
    // "No parent yet" in the breach search's parent array: an index no cell can reach.
    const NONE: u32 = u32::MAX;
    let mut closed = vec![false; n];
    let mut parent = vec![NONE; n];
    // The fixed ground each cell's path ends on (its height's bits), the
    // path's length to it, and the highest ground (original heights) on the
    // path: the sill a hollow reached through it is notched through.
    let mut root_bits = vec![0u32; n];
    let mut depth = vec![0u32; n];
    let mut pass = vec![0f32; n];
    let mut heap: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
    let nb = |i: usize| beside4(i, gw, gh, wrap);
    // Heights are non-negative after generation's clamp, so `max(0)`'s bit
    // pattern orders them as `f32` does (one step is one bit).
    let bits = |v: f32| v.max(0.0).to_bits();
    let sea_bits = bits(sea as f32);
    for i in 0..n {
        let ns = nb(i);
        let seed = if mask[i] == FLANK_FLANK { ns.iter().any(|j| j.is_none()) } else { ns.iter().flatten().any(|&j| mask[j] == FLANK_FLANK) };
        if seed {
            closed[i] = true;
            root_bits[i] = bits(field[i]);
            pass[i] = field[i];
            heap.push(Reverse((bits(field[i]), i)));
        }
    }
    let (mut lowered, mut raised) = (0usize, 0usize);
    while let Some(Reverse((_, c))) = heap.pop() {
        for j in nb(c).into_iter().flatten() {
            if closed[j] || mask[j] != FLANK_FLANK {
                continue;
            }
            closed[j] = true;
            parent[j] = c as u32;
            root_bits[j] = root_bits[c];
            depth[j] = depth[c] + 1;
            pass[j] = pass[c].max(field[j]);
            // The depth cap: a floor more than `max_depth` under the sill is
            // raised to `sill - max_depth` (land only; a below-sea floor is
            // the sea case below).
            let floor_min = (pass[c] as f64 - max_depth) as f32;
            if field[j] < floor_min && field[j] as f64 >= sea {
                field[j] = floor_min;
                raised += 1;
            }
            let (bj, bc) = (bits(field[j]), bits(field[c]));
            if bj <= bc && bj < sea_bits.saturating_add(depth[j]).saturating_add(1) {
                // The sea case: filled one step above the cell it was reached
                // from -- the Priority-Flood+ε fill this replaces.
                field[j] = f32::from_bits(bc + 1);
                raised += 1;
            } else if bj <= bc {
                // A hollow floor. The notch descends one step per cell from
                // `j`, so `j` must sit at least `depth[j]` steps above the
                // path's fixed ground: raise it there if it does not.
                let need = root_bits[j].saturating_add(depth[j]);
                let mut t = bj;
                if t < need {
                    t = need;
                    field[j] = f32::from_bits(t);
                    raised += 1;
                }
                // Lower the path below `j`, one step per cell, until a cell
                // is already lower or the fixed ground is reached (which
                // `need` makes lower). `<=`, not `<`: a cell already AT `t`
                // needs nothing, and its parent is lower still (every popped
                // cell's path descends), so `<` would only take one more,
                // empty step -- a mutation check (2026-10-19) found the two
                // equivalent; `<=` states the intent.
                let mut m = c;
                loop {
                    t -= 1;
                    if mask[m] != FLANK_FLANK || bits(field[m]) <= t {
                        break;
                    }
                    field[m] = f32::from_bits(t);
                    lowered += 1;
                    let p = parent[m];
                    if p == NONE {
                        break;
                    }
                    m = p as usize;
                }
            }
            heap.push(Reverse((bits(field[j]), j)));
        }
        if !corners {
            continue;
        }
        // Water passes on over each corner of `c`. The wall beside it is still in the queue at its old height (every neighbour of
        // `c` is, by now, and it stands above `c`): cut, it is queued again at its new one, and what lies behind it is reached from
        // there. The old entry then finds nothing left to reach.
        let (x, y) = (c % gw, c / gw);
        // Past the last column with `wrap` is the first, and the other way round.
        let (west, east) = if wrap { ((x + gw - 1) % gw, (x + 1) % gw) } else { (x.wrapping_sub(1), x + 1) };
        for (nx, ny) in [(west, y.wrapping_sub(1)), (east, y.wrapping_sub(1)), (west, y + 1), (east, y + 1)] {
            if nx >= gw || ny >= gh {
                continue;
            }
            let j = ny * gw + nx;
            if closed[j] || mask[j] != FLANK_FLANK {
                continue;
            }
            // The two cells that share an edge with both `c` and `j`: a wall where even the lower one stands above both.
            let (a, b) = (y * gw + nx, ny * gw + x);
            let wall = if field[b] < field[a] { b } else { a };
            // One step above the sea at least: a cell at it could read as water.
            let level = field[c].max(field[j]).max(f32::from_bits(sea_bits + 1));
            if mask[wall] == FLANK_FLANK && field[wall] > level {
                field[wall] = level;
                lowered += 1;
                parent[wall] = c as u32;
                root_bits[wall] = root_bits[c];
                depth[wall] = depth[c] + 1;
                pass[wall] = pass[c].max(level);
                heap.push(Reverse((bits(level), wall)));
            }
        }
    }
    (lowered, raised)
}

/// The knee of [`soft_ceiling`], in field units: heights at or below it are
/// untouched. 0.9 is a labelled judgement: at sea level 0.42 and `peak_m`
/// 4 000 m it is about 3 300 m, so only the highest ground is compressed (the
/// investigation's nine worlds had their 99th land percentile at 1 909-3 828 m),
/// while a summit that reached 1 keeps about a quarter of the knee band's
/// height range above the knee (`soft_ceiling(1.0)` is 0.976).
pub const SOFT_CEILING_KNEE: f64 = 0.9;

/// H2 (`MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` §3, §4 Q5): a smooth
/// saturation toward 1 in place of the hard clip at 1, so the highest ground
/// keeps its shape instead of being cut flat (314159's highest box was a
/// volcano summit clipped flat at 4 000 m, slope 0.0°).
///
/// `v <= k` is returned unchanged; above it, `k + (1 - k)·tanh((v - k)/(1 - k))`,
/// which is continuous with slope 1 at the knee, non-decreasing, and never
/// above 1 -- so a field that went above 1 (stacked volcano stamps, high
/// crests) keeps its relief order up there instead of a flat cut, until the
/// difference falls below `f32` resolution far above the knee. Must never be
/// applied on the parity path, whose reference clips hard.
pub fn soft_ceiling(v: f64) -> f64 {
    soft_ceiling_to(v, 1.0)
}

/// The headroom of the **higher world ceiling** (owner Ruling DB item 3,
/// 2026-10-25; `TectonicParams::high_ceiling`), as a multiple of the world's
/// land range above the sea: the top is [`high_ceiling_top`], `1 + (1 -
/// sea)·HEADROOM` in field units, so in metres (`(h - sea)/(1 - sea)·peak_m`)
/// it is `(1 + HEADROOM)·peak_m` on every world whatever its sea level.
///
/// With it on, [`soft_ceiling_to`] saturates toward that top instead of 1,
/// so a tall cone stamped on ground already near 1 (71077345's stratocone
/// #15: about 0.78 units on a plateau at about 1) keeps its shape instead of
/// being squeezed into the last thousandths below 1, where `f32` rounds it
/// to a flat cap edged by a contour of the ground beneath.
///
/// 1.0 (a top at twice `peak_m`: 8 000 m at the default 4 000 m, against
/// Everest's 8 849 m) is a labelled judgement, not a measurement. A fixed
/// top in field units was tried first, 2.0 (2026-10-25,
/// `summit_ceiling_census`): on the Hawaii-like seed 8, whose World
/// Structure sea level is 0.858, the same 0.85-unit shield stamps then
/// reached 1.80, about 26 600 m, because one field unit there is 28 000 m;
/// relative to the sea the top stays a mountain-sized number everywhere.
/// Only heights above the knee (0.9) change; the knee itself is unchanged.
/// Under Ruling IE (`WorldParams::peak_earth`) the engine uses [`EARTH_CONE_HEADROOM`] instead.
pub const HIGH_CEILING_HEADROOM: f64 = 1.0;

/// The higher world ceiling's top, in field units, for a world whose sea
/// level is `sea`: `1 + (1 - sea)·`[`HIGH_CEILING_HEADROOM`]. Never below 1
/// (a sea at or above 1 leaves the old top), so never at or below the knee.
pub fn high_ceiling_top(sea: f64) -> f64 {
    high_ceiling_top_with(sea, HIGH_CEILING_HEADROOM)
}

/// **Ruling IE's cone cap** (owner, 2026-11-29: "about 1.3x the peak height"; `WorldParams::peak_earth`): the
/// higher ceiling's headroom when the peaks stand at Earth-summit heights, so the tallest cone tops out near
/// 1.3x `peak_m` (about 10 km under a 7.8 km planet crest) instead of twice it (15.6 km, where the planet's
/// highest point had reached 13.7 km). The owner's figure; measured in `docs/evidence/peak-climate-ie-2026-11-29/`.
pub const EARTH_CONE_HEADROOM: f64 = 0.3;

/// [`high_ceiling_top`] at any headroom: `1 + (1 - sea)·headroom`, never below 1. The engine passes
/// [`HIGH_CEILING_HEADROOM`] or [`EARTH_CONE_HEADROOM`], both above the knee's 0.9 for every sea below 1.
pub fn high_ceiling_top_with(sea: f64, headroom: f64) -> f64 {
    1.0 + (1.0 - sea).max(0.0) * headroom
}

/// The top a kernel or the tile synthesis clamps the height field to: 1 for every field that is at
/// or under 1 on entry (every field the reference produces, which clips at 1,
/// and every app field without Ruling DB's higher ceiling), else the field's
/// own maximum on entry.
///
/// Why: the reference's kernels clamp to `0..1` because the field never
/// went above 1. Under the higher world ceiling (owner Ruling DB item 3,
/// `TectonicParams::high_ceiling`, `orogen::high_ceiling_top`) summits sit
/// above 1, and a clamp at 1 would cut each one back to the flat cap the
/// ruling removes. Clamping at the entry maximum instead lets no pass push
/// the world higher than it found it, and cuts no summit it did not erode.
///
/// Must never return less than 1: with the field at or under 1 the result is
/// exactly 1.0, so every reference-path clamp keeps its bits by control flow.
pub fn field_top(fld: &[f32]) -> f32 {
    fld.iter().fold(1.0f32, |m, &v| if v > m { v } else { m })
}

/// [`soft_ceiling`] saturating toward `top` instead of 1:
/// `v <= k` unchanged, above it `k + (top - k)·tanh((v - k)/(top - k))`,
/// continuous with slope 1 at the knee, non-decreasing, never above `top`.
/// `top` 1.0 is [`soft_ceiling`] exactly (the same expression, so the same
/// bits); [`high_ceiling_top`] is Ruling DB's higher ceiling. Must never be
/// called with `top <= SOFT_CEILING_KNEE` (the band would be empty or
/// inverted); the engine passes only 1.0 or [`high_ceiling_top`].
pub fn soft_ceiling_to(v: f64, top: f64) -> f64 {
    let k = SOFT_CEILING_KNEE;
    if v <= k {
        v
    } else {
        // `tanh(x) = 1 - 2 / (e^{2x} + 1)` through the vendored `js_exp`
        // (the host's `tanh` is not guaranteed identical across platforms).
        let x = (v - k) / (top - k);
        k + (top - k) * (1.0 - 2.0 / (js_exp(2.0 * x) + 1.0))
    }
}

/// The height that [`soft_ceiling_to`] squeezed to `v`: its inverse, for lifting a stamp off again (`young_cones`). At `top` itself, which every
/// very high summit is squeezed to, the answer is the lowest height that reaches it to the last bit of an `f32`, never an infinity.
/// Must never be called with a `top` that function may not have.
pub fn soft_ceiling_undone(v: f64, top: f64) -> f64 {
    let k = SOFT_CEILING_KNEE;
    if v <= k {
        return v;
    }
    let squeezed = ((v - k) / (top - k)).min(1.0 - f64::from(f32::EPSILON));
    // `atanh(x) = ln((1 + x) / (1 - x)) / 2`, through the engine's own `ln` for the same reason as the `tanh` above.
    k + (top - k) * 0.5 * js_log((1.0 + squeezed) / (1.0 - squeezed))
}

/// Tests of the soft ceiling, belt weight, relief, gullies and belt breach on small synthetic belts.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::edifice_pits::{FLANK_FLANK, FLANK_NONE};

    /// Protects: H2's saturation curve -- identity at and below the knee,
    /// `0.9 + 0.1·tanh(1)` at 1 (a literal, not the formula re-derived), never
    /// above 1, and non-decreasing across the knee band and far above it.
    #[test]
    fn soft_ceiling_is_identity_below_the_knee_and_saturates_above() {
        assert_eq!(soft_ceiling(0.5), 0.5);
        assert_eq!(soft_ceiling(0.9), 0.9);
        assert!((soft_ceiling(1.0) - 0.976_159_415_595_576_5).abs() < 1e-12, "{}", soft_ceiling(1.0));
        let mut prev = 0.0;
        for k in 0..4000 {
            let v = 0.85 + k as f64 * 0.0005;
            let s = soft_ceiling(v);
            assert!(s >= prev && s <= 1.0, "v {v}: {s} after {prev}");
            prev = s;
        }
        assert!(soft_ceiling(50.0) <= 1.0);
    }

    /// Protects: Ruling DB item 3's higher ceiling -- the headroom is the
    /// literal 1.0 and the top `1 + (1 - sea)` (literals at two sea levels,
    /// not the formula re-derived), heights at or below the knee are
    /// untouched, `top` 1.0 is `soft_ceiling` bit for bit, and under the
    /// higher top the curve is non-decreasing, never above the top, and keeps
    /// a cone's relief: a summit stamped at 1.73 stands well above ground at
    /// 1.0 instead of both rounding to the old cap.
    #[test]
    fn the_higher_ceiling_keeps_summits_apart_and_leaves_the_knee() {
        assert_eq!(HIGH_CEILING_HEADROOM, 1.0);
        assert!((high_ceiling_top(0.42) - 1.58).abs() < 1e-12);
        assert!((high_ceiling_top(0.858) - 1.142).abs() < 1e-12);
        assert_eq!(high_ceiling_top(1.2), 1.0);
        // Ruling IE's cone cap: the literal 0.3, so a top at 1.3x the land range.
        assert_eq!(EARTH_CONE_HEADROOM, 0.3);
        assert!((high_ceiling_top_with(0.42, EARTH_CONE_HEADROOM) - 1.174).abs() < 1e-12);
        let top = high_ceiling_top(0.42);
        assert_eq!(soft_ceiling_to(0.9, top), 0.9);
        assert_eq!(soft_ceiling_to(0.42, top), 0.42);
        for k in 0..400 {
            let v = 0.85 + k as f64 * 0.01;
            assert_eq!(soft_ceiling_to(v, 1.0).to_bits(), soft_ceiling(v).to_bits(), "v {v}");
        }
        let mut prev = 0.0;
        for k in 0..4000 {
            let v = 0.85 + k as f64 * 0.001;
            let s = soft_ceiling_to(v, top);
            assert!(s >= prev && s <= top, "v {v}: {s} after {prev}");
            prev = s;
        }
        let (ground, summit) = (soft_ceiling_to(1.0, top), soft_ceiling_to(1.73, top));
        assert!(summit - ground > 0.3, "ground {ground}, summit {summit}");
        // Under the old top both sit within 0.025 of 1.
        assert!(soft_ceiling(1.73) - soft_ceiling(1.0) < 0.025);
    }

    /// Protects: the libm-free cosine and sine agree with the host's to
    /// `1e-9` over several turns either side of zero, including the quarter
    /// turns the reduction pivots on (an error in a polynomial coefficient or
    /// in the quadrant table fails here).
    #[test]
    fn cos_sin_turns_matches_the_trig_functions() {
        let mut worst = 0.0f64;
        for k in -4000..=4000 {
            let x = k as f64 * 0.000_731_3 * 7.0;
            let (c, s) = cos_sin_turns(x);
            let a = x * std::f64::consts::TAU;
            worst = worst.max((c - a.cos()).abs()).max((s - a.sin()).abs());
        }
        for &x in &[0.0, 0.125, 0.25, 0.375, 0.5, -0.25, 0.75, 1.0, 2.5] {
            let (c, s) = cos_sin_turns(x);
            let a = x * std::f64::consts::TAU;
            worst = worst.max((c - a.cos()).abs()).max((s - a.sin()).abs());
        }
        assert!(worst < 1e-9, "worst error {worst}");
    }

    /// Protects: the gully noise tiles on a cylinder when a period is given
    /// (world wrap) and stays within its stated range, and its stripes run
    /// along `along`: stepping along the slope changes the value far less
    /// than stepping across it (the property that makes valleys run
    /// downhill).
    #[test]
    fn gully_noise_wraps_and_runs_along_the_slope() {
        for &(x, y) in &[(0.3, 0.7), (5.25, 2.5), (11.9, 0.01), (-3.4, 8.8)] {
            let a = gully_noise(x, y, (0.6, 0.8), 17, Some(7), false);
            let b = gully_noise(x + 7.0, y, (0.6, 0.8), 17, Some(7), false);
            assert!((a.0 - b.0).abs() < 1e-9, "({x}, {y}): {} vs {}", a.0, b.0);
            assert!(a.0.abs() <= 1.0, "{}", a.0);
        }
        // Mean squared change over a short step along vs across the slope,
        // over many points: the ratio is far below 1.
        let along = (1.0, 0.0);
        let (mut d_along, mut d_across) = (0.0, 0.0);
        for k in 0..2000 {
            let (x, y) = (k as f64 * 0.137, (k * 7 % 101) as f64 * 0.093);
            let v = gully_noise(x, y, along, 5, None, false).0;
            d_along += (gully_noise(x + 0.05, y, along, 5, None, false).0 - v).powi(2);
            d_across += (gully_noise(x, y + 0.05, along, 5, None, false).0 - v).powi(2);
        }
        // The ratio's band, measured 2026-10-19 (0.041): a round kernel
        // (no `GULLY_STRETCH`) reads 0.063 -- shorter gullies -- and stripes
        // never turned off the slope (`GULLY_TURN` 0) read 0.008 -- the comb
        // of parallel gullies the turn exists to break.
        let ratio = d_along / d_across;
        assert!((0.02..0.052).contains(&ratio), "along/across {ratio}");
        // Few samples near the stripes' full height: the points' own
        // strengths (`GULLY_VARY`) and the blend keep most of the field off
        // its extremes. Measured: 41 of 4 000 above |0.7|; equal strengths
        // read 502, a round kernel 238, unturned stripes 117.
        let mut hi = 0;
        for k in 0..4000 {
            let (x, y) = (k as f64 * 0.0937, (k * 13 % 211) as f64 * 0.0711);
            if gully_noise(x, y, along, 5, None, false).0.abs() > 0.7 {
                hi += 1;
            }
        }
        assert!(hi < 80, "{hi} of 4 000 samples near full height");
    }

    /// A `gw x gh` fixture: sea (0.3) in the left quarter, low land (0.45,
    /// about 207 m, so a lowered valley would reach the sea floor without the
    /// guard) elsewhere, sea level 0.42, and an uplift line `t = 1` down
    /// column 40.
    fn fixture(gw: usize, gh: usize) -> (Vec<f32>, Vec<f32>) {
        let field: Vec<f32> = (0..gw * gh).map(|i| if i % gw < gw / 4 { 0.3 } else { 0.45 }).collect();
        let t: Vec<f32> = (0..gw * gh).map(|i| if i % gw == 40 { 1.0 } else { 0.0 }).collect();
        (field, t)
    }

    /// Orogen inputs for a non-wrapping world of 720 km (seed 5, peak 4 000 m, sea 0.42) with the uplift field `t`; see the comment inside for the cell size.
    fn inputs(gw: usize, gh: usize, t: &[f32]) -> OrogenInputs<'_> {
        // 720 km over 96 cells: 7.5 km cells, so the 30 km belt blur is a
        // radius of 4 cells and the belt ends well inside the land.
        OrogenInputs { gw, gh, world: false, seed: 5, map_width_km: 720.0, peak_m: 4000.0, sea: 0.42, t, irregular: false, zone: None }
    }

    /// Protects: the belt is where `t` is, spread by the blur radius and no
    /// further, and a world with no positive `t` gets no belt at all.
    #[test]
    fn belt_weight_follows_the_uplift_line_and_its_spread() {
        let (gw, gh) = (96usize, 32usize);
        let (_, t) = fixture(gw, gh);
        let tn = OrogenTuning::default();
        let narrow = belt_weight(&t, gw, gh, 0, false, &tn);
        assert_eq!(narrow[16 * gw + 40], 1.0);
        assert_eq!(narrow[16 * gw + 43], 0.0);
        let wide = belt_weight(&t, gw, gh, 4, false, &tn);
        assert!(wide[16 * gw + 43] > 0.0, "the spread reaches 3 cells");
        assert_eq!(wide[16 * gw + 70], 0.0, "and not 30");
        let none = belt_weight(&vec![-1.0; gw * gh], gw, gh, 4, false, &tn);
        assert!(none.iter().all(|&v| v == 0.0));
    }

    /// Protects: the relief term's "must never" list -- sea cells untouched
    /// bit for bit, no land cell lowered below sea level, ground outside the
    /// belt untouched, the belt itself changed, the same output twice, and a
    /// world without a belt returned unchanged.
    #[test]
    fn relief_moves_only_belt_land_and_never_floods_it() {
        let (gw, gh) = (96usize, 32usize);
        let (field0, t) = fixture(gw, gh);
        let tn = OrogenTuning::default();
        let mut f = field0.clone();
        let m = apply_orogen_relief(&mut f, &inputs(gw, gh, &t), &tn);
        let mut g = field0.clone();
        apply_orogen_relief(&mut g, &inputs(gw, gh, &t), &tn);
        assert_eq!(f, g, "deterministic");
        let mut moved = 0;
        for i in 0..gw * gh {
            if field0[i] < 0.42 || m[i] == 0.0 {
                assert_eq!(f[i].to_bits(), field0[i].to_bits(), "cell {i} outside belt land moved");
            } else {
                assert!(f[i] as f64 >= 0.42, "cell {i} flooded: {}", f[i]);
                moved += (f[i] != field0[i]) as usize;
            }
        }
        assert!(moved > 100, "the belt barely moved: {moved}");
        let outside = (0..gw * gh).filter(|&i| field0[i] >= 0.42 && m[i] == 0.0).count();
        assert!(outside > 100, "the fixture must have land outside the belt: {outside}");
        let mut h = field0.clone();
        let flat = vec![0f32; gw * gh];
        let m0 = apply_orogen_relief(&mut h, &inputs(gw, gh, &flat), &tn);
        assert!(m0.iter().all(|&v| v == 0.0));
        assert_eq!(h, field0);
    }

    /// Protects: the gullies follow the regional slope -- on a belt along a
    /// horizontal uplift line (regional slope north-south), the gully term
    /// varies far more along a row (across north-south gullies) than down a
    /// column (along them). A term that ignored the slope direction (or took
    /// the gradient's perpendicular) fails it.
    #[test]
    fn gullies_run_down_the_belt_flanks() {
        let (gw, gh) = (96usize, 96usize);
        let field0 = vec![0.45f32; gw * gh];
        // A horizontal uplift line: the regional slope runs north-south.
        let t: Vec<f32> = (0..gw * gh).map(|i| if i / gw == 48 { 1.0 } else { 0.0 }).collect();
        // The first octave alone (`gully_h` 8 makes the finer ones vanish):
        // the finer octaves run down the walls of the coarser gullies by
        // design, across the regional slope, so only the first is aligned
        // with it.
        let tn = OrogenTuning { gully_h: 8.0, ..OrogenTuning::default() };
        let inp = OrogenInputs { gw, gh, world: false, seed: 9, map_width_km: 192.0, peak_m: 4000.0, sea: 0.42, t: &t, irregular: false, zone: None };
        let mut on = field0.clone();
        apply_orogen_relief(&mut on, &inp, &tn);
        // The control: the same belt and lift, no gullies; the difference is
        // the gully term alone (and its mean offset, which differencing drops).
        let mut off = field0.clone();
        apply_orogen_relief(&mut off, &inp, &OrogenTuning { gully_amp_m: 0.0, ..tn });
        let f: Vec<f64> = on.iter().zip(&off).map(|(&a, &b)| a as f64 - b as f64).collect();
        // On the flank rows (12-28 cells off the line, where the belt weight
        // and so the regional slope ramps; measured, the rows nearer the line
        // are the belt's flat-topped plateau, where there is no slope to
        // follow), squared steps of the gully term along x (across
        // north-south gullies) against along y.
        let (mut dx, mut dy) = (0.0f64, 0.0f64);
        for y in (20..31).chain(64..77) {
            for x in 10..86 {
                let i = y * gw + x;
                dx += (f[i + 1] - f[i]).powi(2);
                dy += (f[i + gw] - f[i]).powi(2);
            }
        }
        assert!(dx > 0.0, "the flanks carry no relief");
        assert!(dy < 0.3 * dx, "stripes must run down the slope: along {dy} across {dx}");
        // And flat ground gets almost none: the belt's flat-topped plateau
        // (rows 40-56 around the line) has no regional slope to run down.
        let mut plateau = 0.0f64;
        for y in 40..56 {
            for x in 10..86 {
                let i = y * gw + x;
                plateau += (f[i + 1] - f[i]).powi(2);
            }
        }
        // Per row, against the flank rows' (24 of them) across-slope steps.
        assert!(plateau / 16.0 < 0.05 * dx / 24.0, "the plateau carries gullies: {plateau} vs flanks {dx}");
    }

    /// Protects: CB-0's zones (`OrogenInputs::zone`, `tect.belt_causal`, owner Rulings KK and KM), on the flank
    /// fixture of `gullies_run_down_the_belt_flanks` (192 km over 96 cells, 2 km cells, a horizontal uplift line):
    /// (a) a zone map that draws no zone gives the relief without zones bit for bit (the switch moves no map whose belt
    /// is not drawn in zones); (b) with the west half fold belt and the east half core, the fold belt beyond the ramp's
    /// reach is untouched (no gully, no lift) and the core beyond it is the relief with the lift at 0 (gullies kept,
    /// lift dropped), bit for bit; (c) next to the zone edge the ramp has begun: the fold side carries some gully term
    /// and the core side not yet all of it. The ramp is 10 km / 2 km = 5 cells a pass, three passes, so columns under 33
    /// and from 63 are beyond it. MUTATIONS: `FOLD_BELT` dropped from `gully_zone`'s list turns (b)'s fold side red;
    /// `lift * wl` as `lift` turns (b)'s core side red; `ZONE_RAMP_KM` 0.0 (a step at the edge) turns (c) red.
    #[test]
    fn zones_hold_the_gullies_and_the_lift_off_the_fold_belt() {
        use crate::belt::zone::{CORE, FOLD_BELT, NONE};
        let (gw, gh) = (96usize, 96usize);
        let field0 = vec![0.45f32; gw * gh];
        let t: Vec<f32> = (0..gw * gh).map(|i| if i / gw == 48 { 1.0 } else { 0.0 }).collect();
        let tn = OrogenTuning::default();
        let run = |zone: Option<&[u8]>, tn: &OrogenTuning| {
            let mut f = field0.clone();
            let inp = OrogenInputs { gw, gh, world: false, seed: 9, map_width_km: 192.0, peak_m: 4000.0, sea: 0.42, t: &t, irregular: false, zone };
            apply_orogen_relief(&mut f, &inp, tn);
            f
        };
        let before = run(None, &tn);
        assert!(before != field0, "the fixture carries relief");
        assert!(run(Some(&vec![NONE; gw * gh]), &tn) == before, "(a) no zone drawn: the relief before CB-0");
        let zone: Vec<u8> = (0..gw * gh).map(|i| if i % gw < 48 { FOLD_BELT } else { CORE }).collect();
        let on = run(Some(&zone), &tn);
        let no_lift = run(None, &OrogenTuning { lift_m: 0.0, ..tn });
        // The bits of columns `xs` of a field, every row.
        let cols = |f: &[f32], xs: std::ops::Range<usize>| -> Vec<u32> {
            (0..gh).flat_map(|y| xs.clone().map(move |x| y * gw + x)).map(|i| f[i].to_bits()).collect()
        };
        assert!(cols(&on, 0..30) == cols(&field0, 0..30), "(b) the fold belt keeps no gully and no lift");
        assert!(cols(&on, 66..96) == cols(&no_lift, 66..96), "(b) the core keeps its gullies without the lift");
        assert!(cols(&on, 47..48) != cols(&field0, 47..48), "(c) the ramp brings some gully term into the fold belt's edge");
        assert!(cols(&on, 48..49) != cols(&no_lift, 48..49), "(c) the core's edge has not yet all of it");
    }

    /// The gully term's grid-scale alternation: sum |second difference| / sum |first difference| along x, over the
    /// belt cells of a horizontal uplift line on a `gw x gw` grid of `km` kilometres (the gully term alone: the field
    /// with gullies minus the same with `gully_amp_m` 0). Alternate columns read near 2, a resolved stripe well under 1.
    fn gully_alternation(gw: usize, km: f64) -> f64 {
        let field0 = vec![0.45f32; gw * gw];
        let t: Vec<f32> = (0..gw * gw).map(|i| if i / gw == gw / 2 { 1.0 } else { 0.0 }).collect();
        let inp = OrogenInputs { gw, gh: gw, world: false, seed: 9, map_width_km: km, peak_m: 4000.0, sea: 0.42, t: &t, irregular: false, zone: None };
        let tn = OrogenTuning { gully_h: 8.0, ..OrogenTuning::default() };
        let (mut on, mut off) = (field0.clone(), field0);
        let m = apply_orogen_relief(&mut on, &inp, &tn);
        apply_orogen_relief(&mut off, &inp, &OrogenTuning { gully_amp_m: 0.0, ..tn });
        let f: Vec<f64> = on.iter().zip(&off).map(|(&a, &b)| a as f64 - b as f64).collect();
        let (mut d2, mut d1) = (0.0f64, 0.0f64);
        for y in 0..gw {
            for x in 1..gw - 1 {
                let i = y * gw + x;
                if m[i] > 0.3 && m[i - 1] > 0.3 && m[i + 1] > 0.3 {
                    d2 += (f[i - 1] - 2.0 * f[i] + f[i + 1]).abs();
                    d1 += (f[i + 1] - f[i]).abs();
                }
            }
        }
        assert!(d1 > 0.0, "the belt carries no gullies");
        d2 / d1
    }

    /// Protects: the first gully lattice cell is never narrower than [`MIN_LATTICE_CELLS`] grid cells (the ice-area
    /// vertical streaks, 2026-11-22). A 9.4 km-cell world (256 cells over 2 400 km) once put its 20 km stripes two
    /// cells apart, alternate columns on the plateau; the literal bars are measured here: the coarse grid reads
    /// 1.03 now (the Nyquist alternation, 1.94, with the cap off), and a grid that resolves the
    /// wavelength (2 km cells) is unchanged by the cap. Mutating the constant to 2.0 or 1.0 turns the first red (1.944).
    #[test]
    fn a_coarse_grid_gets_no_nyquist_gullies_and_a_fine_one_is_unchanged() {
        let coarse = gully_alternation(128, 1200.0);
        assert!(coarse < 1.2, "coarse-grid gullies alternate at the grid scale: {coarse}");
        // Measured 1.029; the grid-scale alternation with the cap off reads 1.944, a sinusoid of period 6 reads
        // 2 sin(pi / 6) = 1.0 and of period 2 reads 2.0.
        assert!(coarse > 0.9, "a resolved stripe reads about 1.0, not smoother than a sinusoid: {coarse}");
        // 96 cells over 192 km: 2 km cells, a 9.6-cell lattice, already above the floor: the cap changes nothing,
        // so this literal (measured 0.649) must hold under any floor up to 9.6.
        let fine = gully_alternation(96, 192.0);
        assert!((fine - 0.649).abs() < 0.01, "{fine}");
    }

    /// The crest spacing of the gully term along x on the belt rows of a horizontal uplift line, `(mean in cells,
    /// coefficient of variation)`, for a `gw x gw` grid of `km` kilometres with Ruling IQ item 2's `irregular` as
    /// given, all octaves on (the shipped `gully_h`). A crest is a cell above both x neighbours. Also returns the
    /// gully term itself, so a caller can compare two arms byte for byte.
    fn gully_spacing(gw: usize, km: f64, irregular: bool) -> (f64, f64, Vec<f32>) {
        let field0 = vec![0.45f32; gw * gw];
        let t: Vec<f32> = (0..gw * gw).map(|i| if i / gw == gw / 2 { 1.0 } else { 0.0 }).collect();
        let inp = OrogenInputs { gw, gh: gw, world: false, seed: 9, map_width_km: km, peak_m: 4000.0, sea: 0.42, t: &t, irregular, zone: None };
        let tn = OrogenTuning::default();
        let mut on = field0;
        let m = apply_orogen_relief(&mut on, &inp, &tn);
        let mut gaps: Vec<f64> = Vec::new();
        for y in 0..gw {
            let mut last: Option<usize> = None;
            for x in 1..gw - 1 {
                let i = y * gw + x;
                if m[i] < 0.3 {
                    last = None;
                    continue;
                }
                if on[i] > on[i - 1] && on[i] > on[i + 1] {
                    if let Some(l) = last {
                        gaps.push((x - l) as f64);
                    }
                    last = Some(x);
                }
            }
        }
        assert!(gaps.len() > 50, "too few crests to measure: {}", gaps.len());
        let n = gaps.len() as f64;
        let mean = gaps.iter().sum::<f64>() / n;
        let sd = (gaps.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / n).sqrt();
        (mean, sd / mean, on)
    }

    /// Protects: Ruling IQ item 2. Where [`MIN_LATTICE_CELLS`] clamps the first lattice (128 cells over 1 200 km:
    /// the 20 km wavelength would be 2 cells, clamped to 6), `irregular` makes the crest spacing less regular (its
    /// CV rises above the regular lattice's by the measured margin below); where the clamp does not bind (96 cells
    /// over 192 km, a 9.6-cell lattice) `irregular` changes no byte. MUTATION: set `GULLY_IRREGULAR` to today's
    /// `(0.5, GULLY_TURN, GULLY_VARY, 0.0)` and the first assertion goes red; drop the `f0 < f0_km` guard and the
    /// second does.
    #[test]
    fn irregular_gullies_break_the_comb_only_where_the_lattice_is_clamped() {
        let (m_reg, cv_reg, _) = gully_spacing(128, 1200.0, false);
        let (m_irr, cv_irr, _) = gully_spacing(128, 1200.0, true);
        // Measured 2026-12-01: regular CV 0.313 (mean 5.14 cells), irregular 0.411 (mean 4.37); the per-point spread
        // alone (no `GULLY_PATCH`) read 0.371, so a margin of 0.07 also turns red if the patch factor is dropped.
        const CV_MARGIN: f64 = 0.07;
        assert!(cv_irr > cv_reg + CV_MARGIN, "irregular CV {cv_irr:.3} (mean {m_irr:.2}) vs regular {cv_reg:.3} (mean {m_reg:.2})");
        let (_, _, fine_reg) = gully_spacing(96, 192.0, false);
        let (_, _, fine_irr) = gully_spacing(96, 192.0, true);
        assert_eq!(fine_reg, fine_irr, "the switch moved a grid the clamp does not bind");
    }

    /// A 3-row strip around a profile: high fixed walls (0.95, `FLANK_NONE`)
    /// above and below, the profile in the middle row with fixed ground at
    /// both of its ends and a breachable region between. Returns
    /// `(field, mask, width)`; the profile's cells are `field[w + x]`. (One
    /// row alone would not do: every cell of it is on the map edge, which the
    /// flood seeds as an outlet.)
    fn strip(profile: &[f32]) -> (Vec<f32>, Vec<u8>, usize) {
        let w = profile.len();
        let mut f = vec![0.95f32; 3 * w];
        let mut m = vec![FLANK_NONE; 3 * w];
        for (x, &v) in profile.iter().enumerate() {
            f[w + x] = v;
            if x > 0 && x + 1 < w {
                m[w + x] = FLANK_FLANK;
            }
        }
        (f, m, w)
    }

    /// Protects: a hollow is drained by a notch, not filled -- its floor keeps
    /// its height, the sill cells between it and the outlet are lowered below
    /// it, every cell then has a strictly lower 4-neighbour on a path to the
    /// fixed ground (no closed hollow is left), and the fixed ground keeps its
    /// bytes.
    #[test]
    fn breach_notches_a_hollow_instead_of_filling_it() {
        // Outlet 0.50 | 0.60 sill 0.62 | floor 0.55 | 0.60 | wall 0.70.
        let (mut ff, m, w) = strip(&[0.50, 0.60, 0.62, 0.55, 0.60, 0.70]);
        let before = ff.clone();
        let (lowered, raised) = breach_belt_pits(w, 3, false, &mut ff, &m, 0.42, 1.0);
        let f = &ff[w..2 * w];
        assert_eq!(f[3], before[w + 3], "the floor keeps its height");
        assert_eq!((f[0], f[5]), (before[w], before[w + 5]), "fixed ground untouched");
        assert_eq!(ff[..w], before[..w], "the walls untouched");
        assert!(f[2] < f[3] && f[1] < f[2] && f[0] < f[1], "the notch descends to the outlet: {f:?}");
        assert!(lowered >= 2 && raised == 0, "lowered {lowered} raised {raised}");
        assert!(f[4] > f[3], "the far wall drains into the notched floor");
    }

    /// A square of `n` cells with a canyon from its north-west corner to its south-east one, all of its steps diagonal: the bed of
    /// cell `(k, k)` is `bed(k)`, everything else stands at 0.80. All of it may be breached; the map's edge lets the water out.
    fn canyon(n: usize, bed: impl Fn(usize) -> f32) -> (Vec<f32>, Vec<u8>) {
        let mut f = vec![0.80f32; n * n];
        for k in 0..n {
            f[k * n + k] = bed(k);
        }
        (f, vec![FLANK_FLANK; n * n])
    }

    /// Protects (Ruling LC item 38): a canyon whose steps are diagonal keeps its bed, and only cells beside a step are cut, each to
    /// the bed and no lower. The breach of the reference's order (the control) fills the same canyon to under its rim.
    /// MUTATION: `field[c].max(field[j])` to `field[c].min(field[j])`, which cuts under the bed, or `corners` never read; red.
    #[test]
    fn a_canyon_that_steps_over_corners_keeps_its_bed() {
        let n = 12;
        let bed = |k: usize| 0.60 - 0.01 * k as f32;
        let (base, m) = canyon(n, bed);
        let mut old = base.clone();
        breach_belt_pits(n, n, false, &mut old, &m, 0.42, 0.05);
        assert!(old[5 * n + 5] > 0.74, "control: the four-neighbour breach fills the canyon, {}", old[5 * n + 5]);
        let mut new = base.clone();
        breach_belt_valleys(n, n, false, &mut new, &m, 0.42, 0.05);
        for k in 0..n {
            assert!((new[k * n + k] - bed(k)).abs() < 1e-5, "bed {k}: {} for {}", new[k * n + k], bed(k));
        }
        // (The level plateau is drained too, by single `f32` steps.)
        for i in (0..n * n).filter(|&i| base[i] - new[i] > 1e-3) {
            let (x, y) = (i % n, i / n);
            assert_eq!(x.abs_diff(y), 1, "({x},{y}) is beside no step");
            assert!(new[i] > bed(x.max(y)) - 1e-5, "({x},{y}) is cut below the canyon: {}", new[i]);
        }
        // The water passes from bed to bed over four neighbours, falling all the way.
        for k in 1..n - 2 {
            let step = new[k * n + k + 1].min(new[(k + 1) * n + k]);
            assert!(step <= new[k * n + k] && step >= new[(k + 1) * n + k + 1], "step {k} is shut or a pit: {step}");
        }
    }

    /// Protects: the same canyon running from the north-east to the south-west keeps its bed too, and its water passes on over
    /// four neighbours at every step. MUTATION: `corners` looking only along the other diagonal, which fills it; red.
    #[test]
    fn a_canyon_from_north_east_to_south_west_keeps_its_bed() {
        let n = 12;
        let bed = |k: usize| 0.60 - 0.01 * k as f32;
        let mut f = vec![0.80f32; n * n];
        let at = |k: usize| k * n + (n - 1 - k);
        (0..n).for_each(|k| f[at(k)] = bed(k));
        breach_belt_valleys(n, n, false, &mut f, &vec![FLANK_FLANK; n * n], 0.42, 0.05);
        for k in 0..n {
            assert!((f[at(k)] - bed(k)).abs() < 1e-5, "bed {k}: {} for {}", f[at(k)], bed(k));
        }
        for k in 1..n - 2 {
            // The cells west of bed `k` and south of it, which are the two beside the step to bed `k + 1`.
            let step = f[at(k) - 1].min(f[at(k) + n]);
            assert!(step <= f[at(k)] && step >= f[at(k + 1)], "step {k} is shut or a pit: {step}");
        }
    }

    /// Protects: a hollow without a way out over a corner is treated as in the reference's order, and no wall is cut down to the
    /// sea, so an inlet never opens over a corner. MUTATION: `sea_bits + 1` to `0`; red.
    #[test]
    fn the_causal_breach_fills_a_true_hollow_and_opens_no_inlet() {
        let (f, m, w) = strip(&[0.50, 0.70, 0.55, 0.70, 0.80]);
        let (mut old, mut new) = (f.clone(), f);
        breach_belt_pits(w, 3, false, &mut old, &m, 0.42, 0.05);
        breach_belt_valleys(w, 3, false, &mut new, &m, 0.42, 0.05);
        assert_eq!(old, new, "a straight sill");
        // The canyon runs out under the sea: its steps are opened down to the shore and no further.
        let n = 12;
        let (mut wet, m) = canyon(n, |k| 0.46 - 0.01 * k as f32);
        let base = wet.clone();
        breach_belt_valleys(n, n, false, &mut wet, &m, 0.42, 0.05);
        assert!(wet.iter().zip(&base).any(|(a, b)| a < b), "some step was opened");
        assert!(wet.iter().zip(&base).all(|(a, b)| a >= b || f64::from(*a) > 0.42), "land was cut down to the sea");
    }

    /// Protects: the depth cap -- a floor deeper than `max_depth` below its
    /// sill is raised to `sill - max_depth` and the notch is no deeper than
    /// that; and the sea case -- a floor below the sea is filled above the
    /// cell it was reached from rather than notched through to the sea.
    #[test]
    fn breach_caps_the_notch_and_fills_below_the_sea() {
        let (mut ff, m, w) = strip(&[0.50, 0.70, 0.55, 0.70, 0.80]);
        breach_belt_pits(w, 3, false, &mut ff, &m, 0.42, 0.05);
        let f = &ff[w..2 * w];
        // Sill 0.70: the floor is raised to 0.65 and the sill notched just below it.
        assert!((f[2] - 0.65).abs() < 1e-6, "floor raised to the cap: {}", f[2]);
        assert!(f[1] < f[2] && f[1] > 0.64, "notch at most the cap deep: {}", f[1]);
        let (mut ss, m, w) = strip(&[0.50, 0.60, 0.40, 0.60, 0.70]);
        breach_belt_pits(w, 3, false, &mut ss, &m, 0.42, 1.0);
        let s = &ss[w..2 * w];
        // The cap reads the HIGHEST ground on the path, not the last cell:
        // outlet 0.50 | sill 0.80 | 0.70 | floor 0.55 | wall 0.90 -- the floor
        // is raised to 0.80 - 0.05, not 0.70 - 0.05.
        let (mut gg, m, w) = strip(&[0.50, 0.80, 0.70, 0.55, 0.90]);
        breach_belt_pits(w, 3, false, &mut gg, &m, 0.42, 0.05);
        assert!((gg[w + 3] - 0.75).abs() < 1e-6, "cap from the path's sill: {}", gg[w + 3]);
        // A hollow deeper than its outlet: outlet (fixed) 0.60 | sill 0.70 |
        // floor 0.55 | wall 0.80. The notch cannot go under the outlet, so the
        // floor is raised to just above it and the path still descends to it.
        let (mut hh, m, w) = strip(&[0.60, 0.70, 0.55, 0.80]);
        breach_belt_pits(w, 3, false, &mut hh, &m, 0.42, 1.0);
        let r = &hh[w..2 * w];
        assert!(r[2] > r[1] && r[1] > r[0] && r[0] == 0.60, "descends to the outlet: {r:?}");
        // Filled to its spill (0.60, give or take the few `f32` steps the
        // drain then takes off the now-level floor), not notched to the sea.
        assert!((s[2] - 0.60).abs() < 1e-6, "a below-sea floor is filled to its spill: {}", s[2]);
        assert!((s[1] - 0.60).abs() < 1e-6, "and its sill is not notched: {}", s[1]);
    }
}
