//! **LB-1: the foreland column, per segment of a margin, in planet kilometres** (owner Ruling KE LD1, 2026-12-13:
//! a seeded foreland column per margin segment, *"built as part of the existing rock system, not beside it"*;
//! `MOUNTAIN_BELT_REALISM_STUDY.md` section 10.5).
//!
//! **What.** The sedimentary column a mountain belt folds, as a function of a position on the planet in kilometres and
//! the seed ([`column_at`]): how thick the cover over the crystalline basement is ([`ForelandColumn::cover_km`]), what
//! it is detached on ([`Detachment`]: salt, shale, or the basement itself where the cover is thin) and how thick its
//! dominant competent member is ([`ForelandColumn::competent_km`]). The planet is cut into patches about
//! [`SEGMENT_KM`] across ([`segment_at`]); a margin crossing them is cut into segments of a few hundred kilometres,
//! thick-cover patches (an old rifted margin's embayments) alternating with thin-cover ones (its promontories).
//!
//! **Why.** The study found (section 10.1, cited there) that four attributes of the rock column shape a belt: the
//! detachment's strength sets the wedge's surface slope and vergence (the Zagros: 1 degree over the Hormuz salt, 2
//! without it, McQuarrie 2004), the cover's thickness sets how wide the belt runs, segment by segment along strike
//! (Thomas 2006: salients at the old margin's embayments), the competent member sets the fold wavelength (about 27
//! times it, Currie et al. 1962), and a thin cover gives basement-cored arches instead of folds (Yonkee and Weil
//! 2015). And (section 10.3) the port's rock model gave every collision margin the same band, so no belt could read
//! any of it. Real variety runs along a margin in segments with causes, not per plate (section 10.5), so the
//! randomness goes there.
//!
//! **Where it is read.** BR-2's belt (widths, slope, vergence, basement arches) and `geology::build_geology`'s
//! collision zones (LB-4) read the column of the margin point they are nearest to, so one column decides both the
//! belt's form and the rock the app shows, karst and the carve read (Ruling KE LD1). Nothing here reads a grid.
//!
//! **The bed stack** ([`beds_at`], CB-1 of the causal belt pipeline, owner Rulings KK and KM;
//! `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.1, stage 2): the column as a sequence of beds, top down, each with its
//! rock and thickness, over the detachment and the basement, so a later stage can cut it with the surface and expose
//! weak and competent beds by cause (stage 6) instead of painting rock from a fold's sign. Data only so far: nothing
//! reads it but its tests.
//!
//! **Must never.** Read a grid cell, a map's width or its resolution: every value is a pure function of the planet
//! position in km and the seed, so an 800 km window, a 3 200 km window and the planet world give the same column at the
//! same planet kilometre, and a zoomed tile could read it too (study bar LB-B6; Ruling K: zoom gains detail, nothing is
//! re-rolled). Model impacts (Ruling KE LD4) or add a rock type (LD3: salt is an attribute here, not a twelfth rock).

use cartalith_jsmath::js_exp;
use cartalith_noise::hash;

use crate::geology::Rock;
use crate::planet_window::PLANET_KM;

/// The planet's height in km, pole to pole on its equirectangular map: half its circumference (the app's planet is
/// 2 048 x 1 024, `planet_window::PLANET_GW` x `PLANET_GH` is 2:1 too). Row 0 is the north pole.
pub const PLANET_H_KM: f64 = PLANET_KM / 2.0;

/// The spacing of the patches a margin is cut into, km. A line crossing a jittered square lattice of spacing `L` cuts
/// it into chords of mean length about `pi / 4 * L` (a square cell's mean chord for random lines), so 460 km gives
/// segments of about 360 km on average, inside the study's 200-600 km (section 10.5: a judgement from Thomas 2006's
/// four promontories and four embayments along the Appalachian-Ouachita margin, about 3 000 km). Labelled judgement;
/// measured on the planet worlds' collision margins (`mrb_belts` harness, LB-B1).
pub const SEGMENT_KM: f64 = 460.0;

/// How far each patch's site may sit from its lattice cell's centre, as a share of the cell (each way: `+-0.5 *
/// SEGMENT_JITTER`), so the patches are not a visible square grid. Labelled judgement: at 0.8 the nearest site of any
/// point still lies in the 3 x 3 cells round it ([`segment_at`]'s search), and a margin rarely runs along one patch
/// edge for long.
pub const SEGMENT_JITTER: f64 = 0.8;

/// Cover thickness on a thick-cover segment (an old embayment), km: Thomas 2006 (GSA Today 16(2)) for a lower-plate
/// rifted margin, "more than 10 km of synrift sediment" in a zone over 200 km wide; the study's table (section 10.5)
/// 8-12 km. Drawn uniformly per segment.
pub const THICK_COVER_KM: (f64, f64) = (8.0, 12.0);

/// Cover thickness on a thin-cover segment (a promontory), km: the study's 2-5 km (section 10.5), widened down to 1 km
/// so that about a quarter of the promontories carry a craton's cover under [`BASEMENT_COVER_KM`] and the belt there is
/// basement-cored (Yonkee and Weil 2015's Laramide arches "in cratonic basement"). Labelled judgement on the lower
/// end: the study gives no share of cratonic segments.
pub const THIN_COVER_KM: (f64, f64) = (1.0, 5.0);

/// Below this cover thickness, km, the belt has no detachment in the cover: the thrusts cut into the basement and the
/// belt is basement-cored arches, not a fold belt ([`Detachment::Basement`]). The study's threshold (section 10.5:
/// "under 2 km, a craton's thin cover ... no fold belt").
pub const BASEMENT_COVER_KM: f64 = 2.0;

/// The dominant competent member's thickness, km, drawn uniformly per segment: 27 times it (Currie, Patnode and Trump
/// 1962) is a fold wavelength of 5.1-11.9 km, inside the study's measured real crest spacing (5.5-10.2 km) and its bar
/// B5 (5-12 km). The range is that bar divided by 27 (section 10.5), so a labelled judgement anchored on a measurement.
pub const COMPETENT_KM: (f64, f64) = (0.19, 0.44);

/// The latitude band, degrees either side of the equator, in which a segment is more likely to sit on salt: a stand-in
/// for arid palaeolatitudes, where restricted basins dried to evaporites (Warren 2010, Earth-Sci. Rev. 98:217; study
/// section 10.2). Owner Ruling KE LD2 ("weighted to latitudes 10-35 deg"). The latitude is the planet's at the patch's
/// site, so it is the same in every window (it stands in for a palaeolatitude, as GF-1's `CARBONATE_LAT_DEG` rule
/// stands present latitude in for one).
pub const SALT_LAT_DEG: (f64, f64) = (10.0, 35.0);

/// The chance a segment inside [`SALT_LAT_DEG`] is detached on salt (a segment with a craton's cover never is). With
/// [`SALT_P_OUTSIDE`] outside the band, and the band holding 50 of 180 degrees of the map's rows, the expected salt
/// share of an evenly spread margin is `(0.278 * 0.63 + 0.722 * 0.23) * 0.875 = 0.30` (0.875: the share of segments
/// with a cover of 2 km or more, [`THIN_COVER_KM`]), owner Ruling KE LD2's 0.3. The 2.7 : 1 weighting is a labelled
/// judgement ("weighted to latitudes 10-35"). Pinned against 0.3 by `salt_covers_about_three_tenths_of_the_planet`.
pub const SALT_P_IN_BAND: f64 = 0.63;
/// The chance a segment outside [`SALT_LAT_DEG`] is detached on salt; see [`SALT_P_IN_BAND`].
pub const SALT_P_OUTSIDE: f64 = 0.23;

/// The column's own hash salt, so its draws share nothing with any other seeded stream. An arbitrary constant.
const SALT: i32 = 0x0f0e_1a2b;

/// What a fold-and-thrust belt is detached on: the weakest layer the thrusts run along (study section 10.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Detachment {
    /// An evaporite layer: the weakest base, so the lowest surface slope (about half of shale's: the Zagros' 1 degree
    /// against 2, McQuarrie 2004), a wider belt for its height, and folds of both vergences (Davis and Engelder 1985).
    Salt,
    /// A shale layer: a frictional base, so a steeper, forward-verging wedge.
    Shale,
    /// No detachment in the cover: it is under [`BASEMENT_COVER_KM`] thick, so the thrusts cut into the basement and
    /// the belt is basement-cored arches (Yonkee and Weil 2015), not a fold belt.
    Basement,
}

/// The foreland column at one place: the sedimentary column a belt there folds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForelandColumn {
    /// The patch this place lies in ([`segment_at`]): equal along a run of margin, and the run's identity.
    pub segment: u32,
    /// Whether the patch is a thick-cover one (an old embayment; else a promontory). Patches alternate.
    pub thick: bool,
    /// Sedimentary cover over the crystalline basement, km.
    pub cover_km: f64,
    /// What the belt is detached on.
    pub detachment: Detachment,
    /// The dominant competent member's thickness, km (BR-3 reads it for the fold wavelength, 27 times it).
    pub competent_km: f64,
    /// Whether the competent member is carbonate (limestone) rather than sandstone: the patch's site lies within
    /// GF-1's `geology::CARBONATE_LAT_DEG` of the equator (study section 10.1's "carbonate where the latitude band
    /// allows", read per patch as the salt band is, so a facies contact runs along patch edges, never along one
    /// latitude). No draw: adding it moved no other attribute. LB-4's rock column reads it.
    pub carbonate: bool,
}

/// The lattice's columns and rows: whole numbers of cells round and down the planet, the column count even so the
/// thick/thin alternation ([`column_at`]) does not break at the date line.
fn lattice() -> (i32, i32, f64, f64) {
    let nx = (2.0 * (PLANET_KM / SEGMENT_KM / 2.0).round()).max(2.0);
    let ny = (PLANET_H_KM / SEGMENT_KM).round().max(1.0);
    (nx as i32, ny as i32, PLANET_KM / nx, PLANET_H_KM / ny)
}

/// The site of lattice cell `(i, j)` (`i` already wrapped), in planet km: the cell's centre moved by up to
/// `0.5 * SEGMENT_JITTER` of the cell each way, from the seed.
fn site(i: i32, j: i32, seed: i32, cw: f64, ch: f64) -> (f64, f64) {
    let s = seed ^ SALT;
    let jx = (hash(i, j, s) - 0.5) * SEGMENT_JITTER;
    let jy = (hash(i, j, s.wrapping_add(1)) - 0.5) * SEGMENT_JITTER;
    ((i as f64 + 0.5 + jx) * cw, (j as f64 + 0.5 + jy) * ch)
}

/// The patch a planet position lies in, and its lattice cell `(i, j)`: the nearest site of the 3 x 3 lattice cells
/// round it, x wrapped round the planet (the planet world wraps; a window's x may run past the date line, unwrapped),
/// y clamped to the planet's rows. Ties go to the first in the scan, so the answer is a pure function of the inputs.
#[must_use]
pub fn segment_at(x_km: f64, y_km: f64, seed: i32) -> (u32, i32, i32) {
    let (nx, ny, cw, ch) = lattice();
    let x = x_km.rem_euclid(PLANET_KM);
    let y = y_km.clamp(0.0, PLANET_H_KM);
    let (ci, cj) = ((x / cw).floor() as i32, ((y / ch).floor() as i32).min(ny - 1));
    let mut best = (f64::INFINITY, 0, 0);
    for dj in -1..=1 {
        let j = cj + dj;
        if !(0..ny).contains(&j) {
            continue;
        }
        for di in -1..=1 {
            let iu = ci + di;
            let i = iu.rem_euclid(nx);
            let (sx, sy) = site(i, j, seed, cw, ch);
            // The site's copy nearest x: cell `iu` may lie past the seam, and its site is drawn at `i`'s place.
            let sx = sx + (iu - i) as f64 * cw;
            let d = (sx - x).powi(2) + (sy - y).powi(2);
            if d < best.0 {
                best = (d, i, j);
            }
        }
    }
    let (_, i, j) = best;
    ((j * nx + i) as u32, i, j)
}

/// The planet's latitude at a planet y in km, degrees (north positive; row 0 is the north pole).
#[must_use]
pub fn planet_lat_deg(y_km: f64) -> f64 {
    90.0 - y_km.clamp(0.0, PLANET_H_KM) / PLANET_H_KM * 180.0
}

/// **The foreland column at a planet position in km** (x round the planet from the date line, y down from the north
/// pole), for `seed`. Every attribute is drawn from the patch's own hash ([`segment_at`]), so a whole patch shares one
/// column:
/// - thick or thin cover alternate across the lattice (`(i + j)` odd or even, the phase from the seed), so a margin
///   crossing patches mostly alternates embayment and promontory;
/// - the cover's thickness, uniform in [`THICK_COVER_KM`] or [`THIN_COVER_KM`];
/// - the detachment: [`Detachment::Basement`] under [`BASEMENT_COVER_KM`], else salt with [`SALT_P_IN_BAND`] or
///   [`SALT_P_OUTSIDE`] by the latitude of the patch's site, else shale;
/// - the competent member's thickness, uniform in [`COMPETENT_KM`], and its facies: carbonate when the patch's site is
///   within `geology::CARBONATE_LAT_DEG` of the equator.
#[must_use]
pub fn column_at(x_km: f64, y_km: f64, seed: i32) -> ForelandColumn {
    let (segment, i, j) = segment_at(x_km, y_km, seed);
    let s = seed ^ SALT;
    let draw = |k: i32| hash(i, j, s.wrapping_add(k));
    let phase = i32::from(hash(0, 0, s.wrapping_add(9)) < 0.5);
    let thick = (i + j + phase).rem_euclid(2) == 0;
    let (lo, hi) = if thick { THICK_COVER_KM } else { THIN_COVER_KM };
    let cover_km = lo + (hi - lo) * draw(2);
    let (_, _, cw, ch) = lattice();
    let lat = planet_lat_deg(site(i, j, seed, cw, ch).1).abs();
    let p_salt = if (SALT_LAT_DEG.0..=SALT_LAT_DEG.1).contains(&lat) { SALT_P_IN_BAND } else { SALT_P_OUTSIDE };
    let detachment = if cover_km < BASEMENT_COVER_KM {
        Detachment::Basement
    } else if draw(3) < p_salt {
        Detachment::Salt
    } else {
        Detachment::Shale
    };
    let competent_km = COMPETENT_KM.0 + (COMPETENT_KM.1 - COMPETENT_KM.0) * draw(4);
    let carbonate = lat < crate::geology::CARBONATE_LAT_DEG;
    ForelandColumn { segment, thick, cover_km, detachment, competent_km, carbonate }
}

/// How sharply [`factors_at`] passes from one patch's column to the next, km^2: a site's weight is
/// `exp(-(d^2 - d_nearest^2) / BLEND_KM2)`, which across the bisector of two sites [`SEGMENT_KM`] apart falls to
/// `e^-3` about `3 * BLEND_KM2 / (2 * SEGMENT_KM)` = 39 km from it. Labelled judgement: a belt's width changes from
/// one segment's to the next over some 80 km of strike, not at a line (Thomas 2006's salients bend over tens of km).
pub const BLEND_KM2: f64 = 12_000.0;

/// The column's attributes as numbers a belt can read smoothly ([`factors_at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColumnFactors {
    /// Cover thickness, km.
    pub cover_km: f64,
    /// How much of the place is detached on salt, 0..1 (1 inside a salt patch, blended at its edges).
    pub salt: f64,
    /// How much of the place has a craton's cover (no detachment in the cover), 0..1.
    pub basement: f64,
    /// The dominant competent member's thickness, km, blended as the others are (BR-3 and LB-3 read it for the fold
    /// wavelength, `belt::FOLD_PER_COMPETENT` times it, so a fold train's spacing changes over a patch edge's 80 km,
    /// not at a line). Added 2026-12-14 with no new draw: no other attribute moved.
    pub competent_km: f64,
}

/// **The column's attributes blended across patch edges**, for a belt whose widths must not step at a patch's edge:
/// the columns of the 3 x 3 patches round the point, each weighted by `exp(-(d^2 - d_min^2) / BLEND_KM2)` (`d` its
/// site's distance), so deep inside a patch this is that patch's column and at an edge the two meet over about 80 km.
/// Still a pure function of planet km and the seed (bar LB-B6). The discrete column is [`column_at`].
#[must_use]
pub fn factors_at(x_km: f64, y_km: f64, seed: i32) -> ColumnFactors {
    let (nx, ny, cw, ch) = lattice();
    let x = x_km.rem_euclid(PLANET_KM);
    let y = y_km.clamp(0.0, PLANET_H_KM);
    let (ci, cj) = ((x / cw).floor() as i32, ((y / ch).floor() as i32).min(ny - 1));
    let mut sites: Vec<(f64, f64, f64)> = Vec::with_capacity(9);
    for dj in -1..=1 {
        let j = cj + dj;
        if !(0..ny).contains(&j) {
            continue;
        }
        for di in -1..=1 {
            let iu = ci + di;
            let i = iu.rem_euclid(nx);
            let (sx, sy) = site(i, j, seed, cw, ch);
            let sx = sx + (iu - i) as f64 * cw;
            sites.push(((sx - x).powi(2) + (sy - y).powi(2), sx, sy));
        }
    }
    let dmin = sites.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let (mut wsum, mut cover, mut salt, mut base, mut comp) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for &(d, sx, sy) in &sites {
        let w = js_exp(-(d - dmin) / BLEND_KM2);
        let c = column_at(sx, sy, seed);
        wsum += w;
        cover += w * c.cover_km;
        salt += w * f64::from(u8::from(c.detachment == Detachment::Salt));
        base += w * f64::from(u8::from(c.detachment == Detachment::Basement));
        comp += w * c.competent_km;
    }
    ColumnFactors { cover_km: cover / wsum, salt: salt / wsum, basement: base / wsum, competent_km: comp / wsum }
}

/// CB-1: the detachment layer's share of the cover ([`BedStack::detachment_km`]), so 0.2-1.2 km over the 2-12 km
/// covers that have one. A labelled judgement: the design names the detachment's place in the stack (section 11.1,
/// after O'Brien 1957's division of the Zagros column, *recalled*, not opened) but no thickness, and nothing reads it
/// yet; a stage that does (CB-6's unroofing, CB-7's intersection) re-judges it with its source.
pub const DETACHMENT_SHARE: f64 = 0.1;

/// CB-1: how many times thicker one weak bed of a stack may be than another (each weak bed's share of the weak
/// thickness is weighted by `1 + (WEAK_RATIO_MAX - 1) * draw`, one draw per bed per patch). A labelled judgement: the
/// design leaves the weak beds' shares to this milestone (section 11.1, "thickness shares of the weak beds are
/// labelled judgements"), and 2 keeps each weak bed a real bed, never a sliver beside a thick one.
pub const WEAK_RATIO_MAX: f64 = 2.0;

/// CB-1: the crystalline basement under every stack: gneiss, LB-4's rock for a collision core's axis
/// (`geology::GNEISS_HALF_KM`), so the bed under the cover and the core the unroofing exposes (stage 5) are one rock.
pub const BASEMENT_ROCK: Rock = Rock::Gneiss;

/// CB-1: one bed of a foreland patch's sedimentary stack ([`beds_at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    /// The bed's rock: shale for a weak bed, the column's competent facies (limestone where
    /// [`ForelandColumn::carbonate`], else sandstone) for a competent member. Never a new rock type (Ruling KE LD3).
    pub rock: Rock,
    /// Its thickness, km.
    pub thickness_km: f64,
}

impl Bed {
    /// The bed's erodibility: its rock's `kappa` in `geology::ROCK_PROPS` (section 11.1: "a bed's erodibility is its
    /// rock's `kappa`"), the factor the rock-aware stream power already reads. Read from the table, never stored, so a
    /// bed cannot disagree with its rock.
    #[must_use]
    pub fn kappa(&self) -> f32 {
        self.rock.props().kappa
    }
}

/// CB-1: a foreland patch's sedimentary column as beds ([`beds_at`]).
#[derive(Clone, Debug, PartialEq)]
pub struct BedStack {
    /// Top down. A thin cover (2 km to under 8): weak, competent, weak. A thick cover (8-12 km): weak, competent, weak,
    /// a second competent member, weak. Empty on a craton's cover ([`Detachment::Basement`]): the design gives it no
    /// stack, only BR-2's basement arches (section 11.1's table).
    pub beds: Vec<Bed>,
    /// What the stack is detached on: the column's own ([`ForelandColumn::detachment`]). Salt stays an attribute
    /// here, never a rock (Ruling KE LD3).
    pub detachment: Detachment,
    /// The detachment layer's thickness under the beds, km ([`DETACHMENT_SHARE`] of the cover). Zero exactly where the
    /// detachment is the basement itself: there is no layer, so the beds and it still sum to the stack's thickness.
    pub detachment_km: f64,
    /// The crystalline basement under it all ([`BASEMENT_ROCK`]).
    pub basement: Rock,
}

/// **CB-1: the bed stack at a planet position in km**, for `seed` (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.1,
/// stage 2; owner Ruling KK: "weak, competent, weak, detachment, basement"). Built on the patch's own column
/// ([`column_at`]): its cover thickness, detachment, competent member and facies, unmoved. The beds and the
/// detachment layer sum to the column's cover. The first competent member is the column's (BR-3 folds it, 27 times
/// its thickness); a thick cover's second member and the weak beds' shares are new draws from the patch's hash
/// (`11..`), so no attribute `column_at` draws moves. A whole patch shares one stack.
///
/// Must never read a grid, a margin or a height (a pure function of planet km and the seed, as `column_at`, so every
/// window and a zoomed tile read the same stack: bar LB-B6), and must never move a value `column_at` returns.
///
/// `member_k` scales both competent members (1 everywhere but CB-7's switch, which reads [`MEMBER_K`]: Ruling LA (z)),
/// so the weak beds give up what the members gain and the stack still sums to the cover. At 1 the stack is CB-1's bit for
/// bit (`x * 1.0` is `x`).
#[must_use]
pub fn beds_at(x_km: f64, y_km: f64, seed: i32, member_k: f64) -> BedStack {
    let c = column_at(x_km, y_km, seed);
    if c.detachment == Detachment::Basement {
        return BedStack { beds: Vec::new(), detachment: c.detachment, detachment_km: 0.0, basement: BASEMENT_ROCK };
    }
    // The patch's lattice cell, from its segment number (`segment_at`: `j * nx + i`).
    let nx = lattice().0 as u32;
    let (i, j) = ((c.segment % nx) as i32, (c.segment / nx) as i32);
    let draw = |k: i32| hash(i, j, (seed ^ SALT).wrapping_add(k));
    let member = if c.carbonate { Rock::Limestone } else { Rock::Sandstone };
    let detachment_km = DETACHMENT_SHARE * c.cover_km;
    let mut members = vec![c.competent_km * member_k];
    if c.thick {
        members.push((COMPETENT_KM.0 + (COMPETENT_KM.1 - COMPETENT_KM.0) * draw(11)) * member_k);
    }
    // One weak bed above each member and one below the last; their shares of what the members and the detachment
    // leave of the cover.
    let weights: Vec<f64> = (0..=members.len()).map(|k| 1.0 + (WEAK_RATIO_MAX - 1.0) * draw(12 + k as i32)).collect();
    let weak_km = c.cover_km - detachment_km - members.iter().sum::<f64>();
    let wsum: f64 = weights.iter().sum();
    let mut beds = Vec::with_capacity(2 * members.len() + 1);
    for (k, w) in weights.iter().enumerate() {
        beds.push(Bed { rock: Rock::Shale, thickness_km: weak_km * w / wsum });
        if let Some(&t) = members.get(k) {
            beds.push(Bed { rock: member, thickness_km: t });
        }
    }
    BedStack { beds, detachment: c.detachment, detachment_km, basement: BASEMENT_ROCK }
}

/// **CB-7 (G-R9; owner Ruling LA (z) and (aa)): the competent member's thickness under CB-7's switch, as a factor on its
/// draw** ([`COMPETENT_KM`], so 0.25-0.57 km). The owner's pick on the frames at today, 1.3, 1.5, 2 and 3 times
/// (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11, G-R9). Every reader takes it together and none is re-scaled on its
/// own: the fold spacing and the amplitude cap (`belt::structure`'s cover read), the sheets' spacing, LB-4's cap depth
/// (`geology::build_geology`) and the bed stack ([`beds_at`]'s `member_k`). With the switch off every reader multiplies
/// by 1.
pub const MEMBER_K: f64 = 1.3;

/// **CB-7 (G-R10): how far, km, the point every rock lookup reads may be moved**, per octave a share of it
/// ([`WARP_OCTAVES`]): judgement (study section 11.11, G-R10: a lattice edge runs straight for 100 km and more, a real
/// facies boundary does not; 40 km kept over 80 on the frames `zwarp_*`). Ruling LA (ai) reads the same warp where the
/// belt draws its zones and `E` (`belt::build_belt`).
pub const WARP_KM: f64 = 40.0;
/// G-R10's two octaves: (lattice km, share of [`WARP_KM`], salt for x; y takes the salt plus 1), the study's numbers.
pub const WARP_OCTAVES: [(f64, f64, i32); 2] = [(120.0, 1.0, 0x5A3C_0001), (30.0, 0.25, 0x5A3C_0003)];

/// **Value noise in planet km, 0..1, periodic round the planet** (CB-7's noises): `cartalith_noise::pvnoise` on a
/// lattice of whole cells round the planet, the nearest to `lattice_km` (120 km reads 119.985 km), so a world map's read
/// meets itself at the date line and every window reads the same value at the same planet km (bar LB-B6). Its salt is
/// xored into the seed. Must never read a grid.
#[must_use]
pub fn planet_noise(x_km: f64, y_km: f64, lattice_km: f64, salt: i32, seed: i32) -> f64 {
    let p = (PLANET_KM / lattice_km).round().max(1.0);
    let lat = PLANET_KM / p;
    cartalith_noise::pvnoise(x_km / lat, y_km / lat, seed ^ salt, p as i32)
}

/// **G-R10's displacement at planet km `(x_km, y_km)`, km** (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11): per axis
/// the sum over [`WARP_OCTAVES`] of `WARP_KM x share x (2 n - 1)`, `n` [`planet_noise`] (y with the salt plus 1), so
/// at most 50 km on an axis. What every CB-7 rock lookup and (Ruling LA (ai)) the belt's zones and `E` read at
/// `(x + wx, y + wy)`. Must never read anything but planet km and the seed.
#[must_use]
pub fn warp_km(x_km: f64, y_km: f64, seed: i32) -> (f64, f64) {
    let (mut wx, mut wy) = (0.0, 0.0);
    for &(lat, share, salt) in &WARP_OCTAVES {
        wx += WARP_KM * share * (2.0 * planet_noise(x_km, y_km, lat, salt, seed) - 1.0);
        wy += WARP_KM * share * (2.0 * planet_noise(x_km, y_km, lat, salt + 1, seed) - 1.0);
    }
    (wx, wy)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the column is a function of planet km and the seed alone (study bar LB-B6): the same planet point
    /// gives the same column however it is reached, including past the date line on a window that runs over it, and
    /// another seed gives another planet; and the patch is the nearest site round the planet (a brute-force search of
    /// every site, x distance wrapped) on both sides of the date line, so no patch is cut by it. MUTATION: dropping the
    /// seam shift `sx + (iu - i) as f64 * cw` in `segment_at` measures a site across the date line from the wrong copy
    /// and turns the brute-force check red.
    #[test]
    fn the_column_is_a_function_of_planet_km() {
        for &(x, y) in &[(1_000.0, 5_000.0), (20_000.0, 9_000.0), (39_900.0, 12_000.0)] {
            let a = column_at(x, y, 12345);
            assert_eq!(a, column_at(x + PLANET_KM, y, 12345), "one planet round to the east");
            assert_eq!(a, column_at(x - PLANET_KM, y, 12345), "one planet round to the west");
        }
        let (nx, ny, cw, ch) = lattice();
        for yk in 0..40 {
            let y = (yk as f64 + 0.5) / 40.0 * PLANET_H_KM;
            for xk in -10..=10 {
                let x = xk as f64 * 37.0;
                let mut best = (f64::INFINITY, 0, 0);
                for j in 0..ny {
                    for i in 0..nx {
                        let (sx, sy) = site(i, j, 12345, cw, ch);
                        let dx = (sx - x).rem_euclid(PLANET_KM);
                        let d = dx.min(PLANET_KM - dx).powi(2) + (sy - y).powi(2);
                        if d < best.0 {
                            best = (d, i, j);
                        }
                    }
                }
                let (_, i, j) = segment_at(x, y, 12345);
                assert_eq!((i, j), (best.1, best.2), "the nearest site at ({x}, {y})");
            }
        }
        let differ = (0..200).filter(|k| column_at(*k as f64 * 197.0, 7_000.0, 1) != column_at(*k as f64 * 197.0, 7_000.0, 2)).count();
        assert!(differ > 100, "another seed is another planet: {differ} of 200 differ");
    }

    /// Protects: the attributes stay in their cited ranges, the basement rule holds exactly at its threshold, and
    /// thick and thin alternate between edge-neighbour patches (Thomas 2006's promontories and embayments). A grid of
    /// points over the planet; every lattice cell's column checked against its east and south neighbours'.
    /// MUTATION: `THICK_COVER_KM` (2.0, 12.0) breaks the thick range; the parity `(i + j + phase)` as `(i + phase)`
    /// stops the north-south alternation.
    #[test]
    fn the_attributes_stay_in_range_and_cover_alternates() {
        let (nx, ny, cw, ch) = lattice();
        for j in 0..ny {
            for i in 0..nx {
                let (sx, sy) = site(i, j, 777, cw, ch);
                let c = column_at(sx, sy, 777);
                let (lo, hi) = if c.thick { (8.0, 12.0) } else { (1.0, 5.0) };
                assert!((lo..=hi).contains(&c.cover_km), "{c:?}");
                assert!((0.19..=0.44).contains(&c.competent_km), "{c:?}");
                assert_eq!(c.detachment == Detachment::Basement, c.cover_km < 2.0, "{c:?}");
                // At its own site a point lies in its own patch; the east and south neighbours are the other class.
                assert_eq!(c.segment, (j * nx + i) as u32);
                let (ex, ey) = site((i + 1).rem_euclid(nx), j, 777, cw, ch);
                let ex = if i + 1 == nx { ex + PLANET_KM } else { ex };
                assert_ne!(column_at(ex, ey, 777).thick, c.thick, "east of cell ({i}, {j})");
                if j + 1 < ny {
                    let (sx2, sy2) = site(i, j + 1, 777, cw, ch);
                    assert_ne!(column_at(sx2, sy2, 777).thick, c.thick, "south of cell ({i}, {j})");
                }
            }
        }
    }

    /// Protects: the salt share is owner Ruling KE LD2's 0.3 over the planet (map rows evenly, as an equirectangular
    /// map spreads its margins) and higher inside the 10-35 degree band than outside it. Sampled on a 0.5-degree-ish
    /// grid of five seeds. MUTATION: `SALT_P_IN_BAND` 0.23 removes the latitude weighting and turns the band test red;
    /// `SALT_P_OUTSIDE` 0.43 puts the share near 0.44.
    #[test]
    fn salt_covers_about_three_tenths_of_the_planet() {
        let (mut all, mut salt, mut band, mut band_salt) = (0usize, 0usize, 0usize, 0usize);
        for seed in [12345, 31337, 4242, 810621, 71077345] {
            for yk in 0..200 {
                let y = (yk as f64 + 0.5) / 200.0 * PLANET_H_KM;
                for xk in 0..400 {
                    let x = (xk as f64 + 0.5) / 400.0 * PLANET_KM;
                    let c = column_at(x, y, seed);
                    let s = usize::from(c.detachment == Detachment::Salt);
                    all += 1;
                    salt += s;
                    let lat = planet_lat_deg(y).abs();
                    if (12.0..=33.0).contains(&lat) {
                        band += 1;
                        band_salt += s;
                    }
                }
            }
        }
        let share = salt as f64 / all as f64;
        assert!((0.25..=0.35).contains(&share), "salt share {share:.3}");
        let in_band = band_salt as f64 / band as f64;
        assert!(in_band > 1.6 * share, "salt in the 10-35 degree band {in_band:.3} against {share:.3} overall");
    }

    /// Protects: LB-4's cover facies is the patch's, read at its site's latitude, never the point's: along 30 degrees,
    /// round the planet, both facies occur (patches whose sites lie either side), so a contact follows patch edges and
    /// never one latitude line; at 15 degrees every patch is carbonate and at 45 none (a patch spans some 4 degrees of
    /// latitude, its jittered site within it); and a whole patch shares one facies. Five seeds. MUTATIONS: reading the
    /// point's latitude (`planet_lat_deg(y_km)`) instead of the site's makes 30 degrees all sandstone (the straight
    /// contact LB-4's first rock sheets showed); the comparison flipped (`>`) turns 15 and 45 red.
    #[test]
    fn the_cover_facies_is_the_patchs_and_follows_its_edges() {
        for seed in [12345, 31337, 4242, 810621, 71077345] {
            let y_at = |lat: f64| (90.0 - lat) / 180.0 * PLANET_H_KM;
            let along = |lat: f64| (0..2_000).map(|k| column_at(k as f64 * 20.0, y_at(lat), seed)).collect::<Vec<_>>();
            let at30 = along(30.0);
            let lime = at30.iter().filter(|c| c.carbonate).count();
            assert!(lime > 100 && lime < 1_900, "seed {seed}: {lime} of 2000 carbonate along 30 degrees");
            assert!(along(15.0).iter().all(|c| c.carbonate), "seed {seed}: 15 degrees");
            assert!(along(45.0).iter().all(|c| !c.carbonate), "seed {seed}: 45 degrees");
            assert!(along(-15.0).iter().all(|c| c.carbonate), "seed {seed}: -15 degrees");
            for w in at30.windows(2) {
                if w[0].segment == w[1].segment {
                    assert_eq!(w[0].carbonate, w[1].carbonate, "seed {seed}: one patch, one facies");
                }
            }
        }
    }

    /// Protects: the blended view ([`factors_at`]) is within 0.3 km of the patch's own cover at its site (a tenth of
    /// the smallest thick-to-thin difference; a jittered neighbour can stand within 200 km and weigh a few per cent), and
    /// passes to the next across a patch edge without a step: along lines across the planet, 1 km apart, the cover
    /// never jumps by 1 km or more (a thick-to-thin edge is a 3-11 km difference). MUTATION: `BLEND_KM2` 1.0 turns
    /// each edge into a step and this red.
    #[test]
    fn factors_blend_across_patch_edges() {
        let (nx, ny, cw, ch) = lattice();
        for (i, j) in [(3, 5), (20, 11), (nx - 1, ny / 2)] {
            let (sx, sy) = site(i, j, 4242, cw, ch);
            let (c, f) = (column_at(sx, sy, 4242), factors_at(sx, sy, 4242));
            assert!((c.cover_km - f.cover_km).abs() < 0.3, "{c:?} {f:?}");
        }
        let mut worst = 0.0f64;
        for k in 0..12 {
            let y = 3_000.0 + 1_100.0 * k as f64;
            let mut prev = factors_at(0.0, y, 4242);
            for xk in 1..6_000 {
                let f = factors_at(xk as f64, y, 4242);
                worst = worst.max((f.cover_km - prev.cover_km).abs());
                prev = f;
            }
        }
        assert!(worst < 1.0, "largest cover change in 1 km: {worst:.3} km");
    }

    /// Protects: a margin is cut into segments of a few hundred km (study section 10.5, bar LB-B1's 200-600 km): along
    /// straight lines across the planet at many angles, the runs of one patch have a median in 200-600 km.
    /// MUTATION: `SEGMENT_KM` 1500.0 puts the median far over 600.
    #[test]
    fn a_line_is_cut_into_segments_of_a_few_hundred_km() {
        let mut runs = Vec::new();
        for k in 0..36 {
            let a = k as f64 * 5.0_f64.to_radians() + 0.05;
            let (dx, dy) = (a.cos(), a.sin() * 0.5);
            let (mut x, mut y) = (1_234.0 + 1_000.0 * k as f64, 4_000.0);
            let mut last = column_at(x, y, 31337).segment;
            let mut run = 0.0;
            for _ in 0..12_000 {
                x += dx;
                y += dy;
                if !(2_000.0..18_000.0).contains(&y) {
                    break;
                }
                let s = column_at(x, y, 31337).segment;
                run += dx.hypot(dy);
                if s != last {
                    runs.push(run);
                    run = 0.0;
                    last = s;
                }
            }
        }
        runs.sort_by(f64::total_cmp);
        let med = runs[runs.len() / 2];
        assert!((200.0..=600.0).contains(&med), "median run {med:.0} km over {} runs", runs.len());
    }

    /// Protects: CB-1's bed stack (`beds_at`; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.1, stage 2) has the design's
    /// shape on every patch of five planets: a craton's cover no stack and no detachment layer; a thin cover weak,
    /// competent, weak; a thick cover weak, competent, weak, competent, weak; the weak beds shale and the members the
    /// column's facies (limestone where carbonate, else sandstone); the first member the column's own (the one BR-3
    /// folds); the beds and the detachment layer summing to the column's cover; the detachment layer 0.2-1.2 km; no
    /// weak bed more than twice another; every weak bed more erodible than every member (`kappa`, the rock-aware
    /// kernel's factor); and a thick cover's second member a draw of its own, not a copy of the first. MUTATIONS:
    /// `DETACHMENT_SHARE` 0.5 breaks the 0.2-1.2 km band; `WEAK_RATIO_MAX` 4.0 the ratio; `draw(11)` as `draw(4)` (the
    /// column's own member draw) copies the first member; `Rock::Shale` for the weak beds as `Rock::Sandstone` breaks
    /// the order and the erodibility.
    #[test]
    fn the_bed_stack_has_the_designs_shape() {
        let (nx, ny, cw, ch) = lattice();
        let (mut thin, mut thick, mut craton, mut copies) = (0usize, 0usize, 0usize, 0usize);
        for seed in [12345, 31337, 4242, 810621, 71077345] {
            for j in 0..ny {
                for i in 0..nx {
                    let (sx, sy) = site(i, j, seed, cw, ch);
                    let (c, s) = (column_at(sx, sy, seed), beds_at(sx, sy, seed, 1.0));
                    assert_eq!((s.detachment, s.basement), (c.detachment, Rock::Gneiss), "{c:?}");
                    if c.detachment == Detachment::Basement {
                        assert!(s.beds.is_empty() && s.detachment_km == 0.0, "a craton's cover has no stack: {s:?}");
                        craton += 1;
                        continue;
                    }
                    let m = if c.carbonate { Rock::Limestone } else { Rock::Sandstone };
                    let want: &[Rock] = if c.thick { &[Rock::Shale, m, Rock::Shale, m, Rock::Shale] } else { &[Rock::Shale, m, Rock::Shale] };
                    assert_eq!(s.beds.iter().map(|b| b.rock).collect::<Vec<_>>(), want, "{c:?}");
                    assert_eq!(s.beds[1].thickness_km, c.competent_km, "the first member is the one BR-3 folds");
                    let total = s.beds.iter().map(|b| b.thickness_km).sum::<f64>() + s.detachment_km;
                    assert!((total - c.cover_km).abs() < 1e-9, "the stack sums to the cover: {total} against {}", c.cover_km);
                    assert!((0.2..=1.2).contains(&s.detachment_km), "detachment layer {} km", s.detachment_km);
                    let weak: Vec<f64> = s.beds.iter().step_by(2).map(|b| b.thickness_km).collect();
                    let (lo, hi) = weak.iter().fold((f64::INFINITY, 0.0f64), |(lo, hi), &t| (lo.min(t), hi.max(t)));
                    assert!(lo > 0.0 && hi <= 2.0 * lo, "weak beds {weak:?}");
                    let (soft, hard) = (s.beds[0].kappa(), s.beds[1].kappa());
                    assert!(s.beds.iter().step_by(2).all(|b| b.kappa() == soft) && soft > hard, "weak {soft} against member {hard}");
                    if c.thick {
                        assert!((0.19..=0.44).contains(&s.beds[3].thickness_km), "{s:?}");
                        copies += usize::from(s.beds[3].thickness_km == s.beds[1].thickness_km);
                        thick += 1;
                    } else {
                        thin += 1;
                    }
                }
            }
        }
        assert!(thin > 100 && thick > 100 && craton > 10, "every class occurs: {thin} thin, {thick} thick, {craton} craton");
        assert_eq!(copies, 0, "the second member is drawn, not copied");
    }

    /// Protects: CB-1's stack is a function of planet km and the seed alone (bar LB-B6, extended to the bed stack in
    /// section 11.5), one per patch: the same one round the planet either way, at every point of a patch (twenty
    /// points between a site and its neighbours'), and another planet for another seed. MUTATION: `c.segment % nx` as
    /// `(x_km / 500.0) as u32 % nx` (a lattice column read from the point, not from its patch) gives points of one
    /// patch, and one point round the planet, different stacks.
    #[test]
    fn the_bed_stack_is_one_per_patch_and_a_function_of_planet_km() {
        for &(x, y) in &[(1_000.0, 5_000.0), (20_000.0, 9_000.0), (39_900.0, 12_000.0)] {
            let a = beds_at(x, y, 12345, 1.0);
            assert_eq!(a, beds_at(x + PLANET_KM, y, 12345, 1.0), "one planet round to the east");
            assert_eq!(a, beds_at(x - PLANET_KM, y, 12345, 1.0), "one planet round to the west");
        }
        let (_, _, cw, ch) = lattice();
        let mut pairs = 0;
        for k in 0..20 {
            let (x, y) = (k as f64 * 1_931.0 + 37.0, 2_000.0 + k as f64 * 811.0);
            let here = column_at(x, y, 31337).segment;
            for (dx, dy) in [(0.3 * cw, 0.0), (0.0, 0.3 * ch), (-0.3 * cw, 0.2 * ch)] {
                if column_at(x + dx, y + dy, 31337).segment == here {
                    assert_eq!(beds_at(x, y, 31337, 1.0), beds_at(x + dx, y + dy, 31337, 1.0), "one patch, one stack");
                    pairs += 1;
                }
            }
        }
        assert!(pairs >= 10, "the sample holds points of one patch: {pairs}");
        let differ = (0..200).filter(|k| beds_at(*k as f64 * 197.0, 7_000.0, 1, 1.0) != beds_at(*k as f64 * 197.0, 7_000.0, 2, 1.0)).count();
        assert!(differ > 100, "another seed is another planet: {differ} of 200 differ");
    }
}
