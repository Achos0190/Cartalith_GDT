//! **Craters worn by their own age and setting** (R1.5 step C-6b, CO-4 and CO-10; owner Ruling LC items 8, 11, 13 and 20),
//! behind `CraterParams::own_age`.
//!
//! Every constant here was approved by the owner on
//! `docs/evidence/refactor-r1.5-c6a-2026-12-21/CRATER_CALIBRATION_SHEET.md` (section 4) unless its doc says "judgement".
//! Change one only with a new sheet.
//!
//! The rule, for a crater `D` km wide that formed `t` Myr ago on ground of belt weight `b`:
//!
//! ```text
//! speed = 4^(1-b) * 367^b                                      metres worn per Myr
//! bowl  = [ 0.52 + 0.48 exp(-t / 0.02) ] * exp(-speed t / H(D))   share of the rim-to-floor depth left
//! rim   = exp(-0.30 t)                   * exp(-speed t / H(D))   share of the rim's height left
//! ```
//!
//! with `H(D)` the depth of a brand-new crater in metres ([`fresh_depth_m`]). `speed` and the rim's 0.30 are multiplied by the
//! "Crater age" slider ([`slider_speed`]) and by the world's diffusivity over its reference value (`DECISIONS.md` §7l-ii).
//!
//! Must never draw a random number: the crater stream belongs to [`crate::stamp_craters`].

use crate::hypsometry::LINEAR_SHARE;
use crate::{CRATER_DEGRADATION_DIFFUSE_D_REF, CRATER_FEATURE_BOWL, CRATER_FEATURE_PEAK, CRATER_FEATURE_RIM, CRATER_FEATURE_RINGS, CRATER_FEATURE_SHOCK};
use cartalith_jsmath::{js_exp, js_log};

/// How fast craters settle and wear: the numbers of the module doc's rule that the owner chooses between
/// (`CraterParams::wear`; Ruling LC item 29 opened them again after the first frames). **Temporary**: once chosen, the chosen
/// numbers become plain constants here and the parameter goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WearRule {
    /// The share of its depth a crater keeps once its walls have slumped and its floor has filled. The data allow 0.45 to 0.59.
    pub settled_share: f64,
    /// How fast old quiet ground wears down, m/Myr. The sources allow 1 to 8 (Degeai and Peulvast 2006; Hergarten and Kenkmann 2015).
    pub quiet_m_per_myr: f64,
    /// How fast a mountain belt wears down, m/Myr. 180 to 600 is the sheet's judgement: Portenga and Bierman 2011 measured 182 on
    /// average in basins of quiet land and 367 in seismically active land.
    pub belt_m_per_myr: f64,
    /// The belt weight is raised to this power before it blends the two speeds: 1 as approved, more spares a belt's flanks.
    /// Nothing constrains it (a judgement). Must be positive.
    pub belt_bite: f64,
    /// How fast a rim fades besides its ground's wear, per Myr. Erosion per metre of relief is 0.13 in cold, 0.30 in arid and
    /// temperate and 0.62 in tropical land (Hergarten and Kenkmann 2019); reading it on a crater's own rim is the sheet's
    /// extrapolation. 0 is a rim that wears only with its ground.
    pub rim_fade_per_myr: f64,
}

impl WearRule {
    /// The calibration sheet's numbers, approved by the owner (Ruling LC item 20): 0.52 fitted to 12 dated craters, 4 chosen in its
    /// range, 367 the active land's mean, 0.30 the temperate value.
    pub const APPROVED: WearRule =
        WearRule { settled_share: 0.52, quiet_m_per_myr: 4.0, belt_m_per_myr: 367.0, belt_bite: 1.0, rim_fade_per_myr: 0.30 };
}

/// The e-folding time of that settling, Myr. Fitted, and weakly held: the youngest crater of the set is 0.049 Myr old.
pub const SETTLE_MYR: f64 = 0.02;
/// The shock mark in the rock fades this many times slower than the ground wears: the 4:1 of [`CRATER_FEATURE_SHOCK`]
/// (owner ruling 3, 2026-09-02).
const SHOCK_SLOWER: f64 = 4.0;
/// The rim's height as a share of a new crater's rim-to-floor depth. A judgement, not on the sheet: the proportion the stamp
/// has always drawn (a rim a quarter of the bowl under the ground, so a fifth of the whole).
const RIM_SHARE: f64 = 0.2;
/// How many times slower than measured the "Crater age" slider's left end wears, and how many times faster its right end. A
/// judgement (the owner set the middle, the direction and "never zero"): 4 puts the left end's quiet ground at 1 m/Myr, the
/// lowest speed the sheet's sources allow.
const SLIDER_REACH: f64 = 4.0;

/// `base^e` through the engine's own `exp` and `log`, so one seed wears alike on every device (Ruling LE item 2). `base` must be
/// positive.
fn pow(base: f64, e: f64) -> f64 {
    js_exp(e * js_log(base))
}

/// The widest crater that is still a plain bowl in every rock, km, and the narrowest that is complex (shallow, with a central
/// peak) in every rock. Grieve 1987 (Annu. Rev. Earth Planet. Sci. 15:245) puts the change near 2 km in sedimentary rock and near 4
/// in crystalline; Osinski et al. 2022 (Earth-Sci. Rev. 232:104112) find the two rocks less far apart, near 3 km; Collins et al.
/// 2005 take 3.2. The first two were read as search extracts, not at the primary source. The rock is not known yet when the
/// craters are struck, so every crater gets the whole range.
const SIMPLE_UP_TO_KM: f64 = 2.0;
const COMPLEX_FROM_KM: f64 = 4.0;

/// The rim-to-floor depth of a brand-new crater `diam_km` wide, metres: `H(D)`, the measured size law. Up to
/// [`SIMPLE_UP_TO_KM`] Pike 1980 as given in Grieve 1987; from [`COMPLEX_FROM_KM`] the sheet's line through Garvin and Schnetzler
/// 1992's two model depths.
///
/// Between them the depth runs straight (on logarithmic axes) from the one law's last value, 284 m, to the other's first, 259 m
/// (owner, Ruling LC item 29: no jump at 3.2 km). **It still falls by 9 % over that range**: the complex law starts lower than the
/// simple one ends, so no join can do better, and mixing the two laws by weight would first rise to about 330 m and then fall
/// by a fifth. Must stay continuous.
pub fn fresh_depth_m(diam_km: f64) -> f64 {
    let simple = |d: f64| 140.0 * pow(d, 1.02);
    let complex = |d: f64| 149.0 * pow(d, 0.40);
    if diam_km <= SIMPLE_UP_TO_KM {
        simple(diam_km)
    } else if diam_km >= COMPLEX_FROM_KM {
        complex(diam_km)
    } else {
        let f = js_log(diam_km / SIMPLE_UP_TO_KM) / js_log(COMPLEX_FROM_KM / SIMPLE_UP_TO_KM);
        pow(simple(SIMPLE_UP_TO_KM), 1.0 - f) * pow(complex(COMPLEX_FROM_KM), f)
    }
}

/// How fast ground of belt weight `belt` (0 quiet to 1 mountain belt) wears, m/Myr: a geometric blend, so half-way between is
/// about 38 and not 186 as approved (a judgement of the sheet; no source constrains it).
pub fn wear_speed_m_per_myr(belt: f64, rule: &WearRule) -> f64 {
    let b = pow(belt.clamp(0.0, 1.0), rule.belt_bite);
    pow(rule.quiet_m_per_myr, 1.0 - b) * pow(rule.belt_m_per_myr, b)
}

/// The "Crater age" slider (`CraterParams::age`, 0 to 1) as a factor on the wear speed: 1 at the middle, a quarter at 0, four
/// times at 1. Never zero, so a 0 stored in an old save means the slowest wear and not none (owner, Ruling LC item 20).
pub fn slider_speed(crater_age: f64) -> f64 {
    pow(SLIDER_REACH, 2.0 * crater_age.clamp(0.0, 1.0) - 1.0)
}

/// What is left of a crater, each as a share of new (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    /// Of the rim-to-floor depth.
    pub bowl: f64,
    /// Of the rim's height; the central peak and the basin rings share it (a judgement of the sheet: no data found).
    pub rim: f64,
    /// Of the shock mark in the rock (`impact_field`).
    pub shock: f64,
}

/// What is left of a crater `diam_km` wide, `age_myr` old, on ground of belt weight `belt` (the module doc's rule). `crater_age`
/// is the slider, `diffuse_d` the erosion passes' diffusivity read raw. A pure function: never 0 by "off", only by wear.
pub fn kept(diam_km: f64, age_myr: f64, belt: f64, crater_age: f64, diffuse_d: f64, rule: &WearRule) -> Kept {
    let wear = slider_speed(crater_age) * (diffuse_d.max(0.0) / CRATER_DEGRADATION_DIFFUSE_D_REF);
    // Lifetimes of relief already gone: metres worn off over metres there were.
    let worn = wear_speed_m_per_myr(belt, rule) * wear * age_myr / fresh_depth_m(diam_km);
    Kept {
        bowl: (rule.settled_share + (1.0 - rule.settled_share) * js_exp(-age_myr / SETTLE_MYR)) * js_exp(-worn),
        rim: js_exp(-rule.rim_fade_per_myr * wear * age_myr) * js_exp(-worn),
        shock: js_exp(-worn / SHOCK_SLOWER),
    }
}

/// The ground the craters of an own-age world are struck in: what [`crate::stamp_craters_on`] needs besides the reference's inputs.
#[derive(Clone, Copy)]
pub struct CraterGround<'a> {
    /// Metres per unit of the height field, so a depth in metres is the same at every grid size.
    pub m_per_unit: f64,
    /// The orogen belt's weight per cell (`orogen::belt_weight`, 0 to 1), read at each crater's centre. `None` means the relief
    /// stage did not run, so no belt is known, and every crater then wears at the quiet speed.
    pub belt: Option<&'a [f32]>,
    /// The speeds ([`WearRule`]).
    pub rule: WearRule,
}

/// One crater's shape as [`crate::stamp_one_crater`] draws it, in units of the height field: the two rules (by size, by own age)
/// meet here, so there is one stamp.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CraterForm {
    /// The bowl's depth under the old ground before `bowl_keep`; the peak and the rings scale with it.
    pub(crate) depth: f64,
    /// The rim's height above the old ground.
    pub(crate) rim: f64,
    /// Shares left of the bowl, the central peak, the basin rings and the shock mark.
    pub(crate) bowl_keep: f64,
    pub(crate) peak_keep: f64,
    pub(crate) rings_keep: f64,
    pub(crate) shock_keep: f64,
}

impl CraterForm {
    /// **The rule before C-6b**: a depth read off the radius in cells, shallowed by `age` (the draw times the slider), and each
    /// feature relaxed by `tau` over its own width ([`crate::crater_degradation_tau`]). `tau` is `None` on the reference path,
    /// where every share is exactly 1 and the stamp is the reference's bit for bit: keep the order of every product.
    pub(crate) fn by_size(rad_cells: f64, age: f64, tau: Option<f64>) -> CraterForm {
        let keep = |frac: f64| tau.map_or(1.0, |t| (-t / (frac * frac)).exp());
        let depth = (0.02 + rad_cells * 0.004).min(0.4) * (1.0 - age * 0.8);
        CraterForm {
            depth,
            rim: depth * 0.25 * keep(CRATER_FEATURE_RIM),
            bowl_keep: keep(CRATER_FEATURE_BOWL),
            peak_keep: keep(CRATER_FEATURE_PEAK),
            rings_keep: keep(CRATER_FEATURE_RINGS),
            shock_keep: keep(CRATER_FEATURE_SHOCK),
        }
    }

    /// **C-6b's rule**: a crater `diam_km` wide with `k` of it left, on ground of `m_per_unit`. Rim crest to floor is exactly
    /// `k.bowl * H(D)`, the quantity the sheet measured, so the floor lies that far under the crest and not under the old ground.
    /// The floor never rises over the old ground: `k.bowl` is at least the settled share (0.45 or more) of the common wear and the rim at most 0.2 of it.
    pub(crate) fn by_own_age(diam_km: f64, k: Kept, m_per_unit: f64) -> CraterForm {
        let new = fresh_depth_m(diam_km) / m_per_unit.max(1e-9);
        let rim = new * RIM_SHARE * k.rim;
        // The peak and rings scale with the bowl as it now is, not as it was: a floor that rose by filling buries its peak.
        CraterForm { depth: new * k.bowl - rim, rim, bowl_keep: 1.0, peak_keep: k.rim, rings_keep: k.rim, shock_keep: k.shock }
    }
}

/// **CO-10: levels the land and leaves the craters' own relief as it was** (`level` is the levelling, `relief` what the crater
/// stamp added to each cell). The ground is levelled as if no crater had struck it, then each crater is put back at its own
/// depth and rim.
///
/// Why not a protection weight, as the volcanoes get: a protected cell keeps its height above the **sea** while the ground round
/// it comes down, which is right for a cone and turns a crater floor on a plateau into a hill (the test
/// `a_protection_weight_would_turn_a_crater_into_a_hill`).
///
/// A cell the crater put under the sea keeps its height, and a land cell stays land: a bowl deeper than its levelled ground
/// stands above the sea is floored at [`LINEAR_SHARE`] of that height, as the levelling floors its own basins. Must never move
/// the coast.
pub fn level_under_craters(field: &mut [f32], relief: &[f32], sea: f64, level: impl FnOnce(&mut [f32])) {
    assert_eq!(field.len(), relief.len(), "craters: relief is not the field's size");
    let mut ground: Vec<f32> = field.iter().zip(relief).map(|(&h, &r)| h - r).collect();
    level(&mut ground);
    for (h, (&g, &r)) in field.iter_mut().zip(ground.iter().zip(relief)) {
        if r == 0.0 {
            *h = g;
        } else if f64::from(*h) > sea && f64::from(g) > sea {
            let g = f64::from(g);
            let v = (g + f64::from(r)).max(sea + LINEAR_SHARE * (g - sea)) as f32;
            // f32 rounding must never put a land cell on or under the sea.
            if f64::from(v) > sea {
                *h = v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hypsometry::{remap_land_heights, BasinGrid, IL_KEEP_SHARE, KI_LIFT_CAP_M};

    /// The reference diffusivity, as a literal: `kept`'s factor is then 1.
    const D: f64 = 0.15;

    /// The rule with the approved numbers, which every test but the variants' is about.
    fn kept(diam_km: f64, age_myr: f64, belt: f64, crater_age: f64, diffuse_d: f64) -> Kept {
        super::kept(diam_km, age_myr, belt, crater_age, diffuse_d, &WearRule::APPROVED)
    }

    /// The calibration sheet's 16 dated craters: name, width km, age Myr, share kept as observed, share the approved rule
    /// gives (its section 4 table, two decimals).
    const SHEET: [(&str, f64, f64, f64, f64); 16] = [
        ("Yilan", 1.85, 0.0493, 0.58, 0.56),
        ("Meteor Crater", 1.2, 0.0611, 0.86, 0.54),
        ("Wolfe Creek", 0.892, 0.120, 0.28, 0.52),
        ("Tswaing", 1.13, 0.220, 0.57, 0.52),
        ("Lonar", 1.88, 0.570, 0.63, 0.52),
        ("Zhamanshin", 14.4, 0.87, 0.52, 0.52),
        ("Bosumtwi", 10.5, 1.07, 0.60, 0.51),
        ("Pingualuit", 3.44, 1.4, 0.89, 0.51),
        ("Tenoumer", 1.9, 1.57, 0.31, 0.51),
        ("El'gygytgyn", 18.0, 3.58, 0.53, 0.50),
        ("Roter Kamm", 2.5, 4.5, 0.28, 0.49),
        ("Ries", 24.0, 14.8, 0.31, 0.47),
        ("Popigai", 100.0, 35.7, 0.45, 0.45),
        ("Goat Paddock", 5.0, 50.0, 0.38, 0.26),
        ("Deep Bay", 13.0, 99.0, 0.52, 0.20),
        ("Brent", 3.8, 396.0, 0.09, 0.00),
    ];

    /// Protects: bar 1 of the sheet (its section 6): the built rule is the approved one, on every dated crater within 0.01 (plus
    /// the table's own rounding), and misses the observed shares by at most 0.21 as a root mean square, where the rule before
    /// missed by 0.47. The expected column is `fit.py`'s, not this file's arithmetic.
    #[test]
    fn the_rule_is_the_sheets_on_its_sixteen_craters() {
        let mut sq = 0.0;
        for (name, d, t, seen, want) in SHEET {
            let k = kept(d, t, 0.0, 0.5, D).bowl;
            assert!((k - want).abs() <= 0.01 + 0.005, "{name}: {k} against the sheet's {want}");
            sq += (k - seen).powi(2);
        }
        let rms = (sq / 16.0).sqrt();
        assert!(rms <= 0.21, "root mean square miss {rms}");
        assert!(rms > 0.15, "a miss this small means the rows were changed, not the rule: {rms}");
    }

    /// Protects: the rim law and the belt speed, on the sheet's own printed values: six rims (section 4) and the belt column of
    /// its first screen. The quiet rows above cannot see either constant.
    #[test]
    fn rims_and_belts_are_the_sheets() {
        for (name, d, t, want) in [("Meteor Crater", 1.2, 0.0611, 0.98), ("Tswaing", 1.13, 0.22, 0.93), ("Lonar", 1.88, 0.57, 0.84), ("Zhamanshin", 14.4, 0.87, 0.76), ("Bosumtwi", 10.5, 1.07, 0.72), ("Pingualuit", 3.44, 1.4, 0.64)] {
            let k = kept(d, t, 0.0, 0.5, D).rim;
            assert!((k - want).abs() <= 0.006, "{name}: rim {k} against {want}");
        }
        for (d, t, want) in [(1.2, 0.06, 0.48), (10.0, 1.0, 0.20), (24.0, 15.0, 0.0)] {
            let k = kept(d, t, 1.0, 0.5, D).bowl;
            assert!((k - want).abs() <= 0.006, "{d} km in a belt: {k} against {want}");
        }
        // Half-way between the two is their geometric mean, 38.3 m/Myr, not 185.5.
        assert!((wear_speed_m_per_myr(0.5, &WearRule::APPROVED) - 38.31).abs() < 0.01);
        // The shock mark: a quarter of the ground's wear and no settling. 100 Myr at 4 m/Myr on 1 000 m of depth law: 24 km,
        // 531 m deep, worn 0.753 of a lifetime.
        assert!((kept(24.0, 100.0, 0.0, 0.5, D).shock - (-0.753f64 / 4.0).exp()).abs() < 1e-3);
    }

    /// Protects: bar 3 of the sheet: the share kept never rises with age or with wear speed, never passes 1, and at equal age
    /// rises with size, but for the change of crater shape: from 2 to 4 km a new crater gets 9 % shallower (284 to 259 m), so the
    /// share kept may fall there, by at most 0.02. No jump anywhere (owner, Ruling LC item 29: it was 459 to 237 m at 3.2 km).
    #[test]
    fn the_share_kept_falls_with_age_and_speed_and_rises_with_size() {
        let ages = [0.0, 0.01, 0.06, 0.5, 3.0, 20.0, 100.0, 1000.0];
        for d in [1.0, 3.0, 3.3, 24.0, 300.0] {
            for w in ages.windows(2) {
                let (a, b) = (kept(d, w[0], 0.2, 0.5, D), kept(d, w[1], 0.2, 0.5, D));
                assert!(b.bowl < a.bowl && b.rim < a.rim && b.shock < a.shock, "{d} km, {w:?}: {a:?} {b:?}");
                assert!(a.bowl <= 1.0 && a.rim <= 1.0 && a.shock <= 1.0);
            }
            for b in [0.0, 0.3, 0.9] {
                assert!(kept(d, 3.0, b + 0.1, 0.5, D).bowl < kept(d, 3.0, b, 0.5, D).bowl, "{d} km: a belt wears faster");
            }
        }
        for age in [1.0, 20.0, 100.0] {
            let share = |d: f64| kept(d, age, 0.0, 0.5, D).bowl;
            for law in [[1.0, 1.3, 1.6, 2.0], [4.0, 10.0, 60.0, 400.0]] {
                for w in law.windows(2) {
                    assert!(share(w[1]) > share(w[0]), "{w:?} km at {age} Myr");
                }
            }
            assert!((0.0..=0.02).contains(&(share(2.0) - share(4.0))), "2 to 4 km at {age} Myr: {} to {}", share(2.0), share(4.0));
        }
        assert!((fresh_depth_m(2.0) - 283.9).abs() < 0.1 && (fresh_depth_m(4.0) - 259.4).abs() < 0.1);
        // 1 % wider never changes the depth by more than 1.1 %: Pike's own slope, so nothing jumps.
        let mut d = 1.0;
        while d < 400.0 {
            let r = fresh_depth_m(d * 1.01) / fresh_depth_m(d);
            assert!((r - 1.0).abs() < 0.011, "a jump at {d} km: {r}");
            d *= 1.01;
        }
    }

    /// Protects: bar 4 of the sheet: a surface 10 000 years old keeps its craters sharp.
    #[test]
    fn a_young_crater_stays_sharp() {
        let k = kept(1.2, 0.01, 0.0, 0.5, D);
        assert!(k.bowl >= 0.80 && k.rim >= 0.99, "{k:?}");
    }

    /// Protects: the owner's words on the "Crater age" slider (Ruling LC item 20): the middle is as measured, left slower, right
    /// faster, and a 0 stored in an old save is the slowest wear, never none. The measured diffusivity still scales the wear
    /// (`DECISIONS.md` §7l-ii), and at 0 leaves only the settling.
    #[test]
    fn the_slider_sets_the_speed_and_never_stops_it() {
        assert_eq!(slider_speed(0.5), 1.0);
        assert!((slider_speed(0.0) - 0.25).abs() < 1e-12 && (slider_speed(1.0) - 4.0).abs() < 1e-12);
        let at = |s| kept(5.0, 30.0, 0.0, s, D);
        assert!(at(0.0).bowl > at(0.5).bowl && at(0.5).bowl > at(1.0).bowl);
        assert!(at(0.0).bowl < 0.50 && at(0.0).rim < 0.12, "the left end still wears: {:?}", at(0.0));
        assert_eq!(kept(5.0, 30.0, 0.0, 0.5, 4.0 * D), at(1.0), "four times the diffusivity is four times the speed");
        assert!((kept(5.0, 30.0, 0.0, 0.5, 0.0).bowl - 0.52).abs() < 1e-12);
        // Rims fade by the slider too: at the left end 0.30 per Myr is 0.075, so 10 Myr leave exp(-0.75) of a rim whose bowl
        // (940 m new) the ground has barely worn; at the middle speed exp(-3) would be left.
        assert!((kept(100.0, 10.0, 0.0, 0.0, D).rim - 0.467).abs() < 0.002);
    }

    /// Craters on flat ground at 0.5 through the real stamp: the field, the shock mark. `ground` as [`crate::stamp_craters_on`].
    fn stamp(gw: usize, age: f64, ground: Option<&CraterGround>) -> (Vec<f32>, Vec<f32>) {
        let (mut f, mut i) = (vec![0.5f32; gw * gw], vec![0f32; gw * gw]);
        crate::stamp_craters_on(gw, gw, 4242, 100.0, 1.0, 12, 0.5, true, 1.0, age, D, true, ground, &mut f, &mut i);
        (f, i)
    }

    /// Protects: bar 5 of the sheet at the stamp: a crater has the same depth in metres at three grid sizes (the rule before
    /// grew with the grid, 653 to 1 113 m for one 1.2 km crater), and no floor lies deeper than a brand-new crater of the
    /// widest crater's size. Bar 6 beside it: with the switch on or off the same cells carry a shock mark, so no crater moved,
    /// came or went.
    #[test]
    fn depth_is_in_metres_at_every_grid_and_no_crater_moves() {
        const M: f64 = 20_000.0;
        let deepest = |gw: usize, on: bool| {
            let g = CraterGround { m_per_unit: M, belt: None, rule: WearRule::APPROVED };
            let (f, i) = stamp(gw, 1.0, on.then_some(&g));
            assert!(i.iter().filter(|&&v| v > 0.0).count() > 20, "no craters at {gw}");
            (0.5 - f64::from(f.iter().copied().fold(1.0, f32::min))) * M
        };
        let on: Vec<f64> = [256, 512, 1024].map(|gw| deepest(gw, true)).to_vec();
        assert!(on.iter().all(|d| (d / on[0] - 1.0).abs() < 0.10), "metres by grid: {on:?}");
        assert!(on[0] > 60.0 && on[0] < fresh_depth_m(100.0), "{on:?}");
        assert!(deepest(1024, false) > 1.5 * deepest(256, false), "the old depth grows with the grid, or this shows nothing");
        let g = CraterGround { m_per_unit: M, belt: None, rule: WearRule::APPROVED };
        let marks = |v: Vec<f32>| v.iter().map(|&x| x > 0.0).collect::<Vec<_>>();
        assert!(marks(stamp(256, 100.0, Some(&g)).1) == marks(stamp(256, 100.0, None).1), "the switch moved a crater");
    }

    /// Protects: each crater wears by its **own** age, its draw times the surface's (CO-4), not by the surface's: every crater
    /// standing alone on flat ground is as deep as the rule leaves one of its size and age.
    #[test]
    fn each_crater_has_its_own_age() {
        const M: f64 = 20_000.0;
        let f = stamp(1024, 100.0, Some(&CraterGround { m_per_unit: M, belt: None, rule: WearRule::APPROVED })).0;
        let all = crate::place_craters(1024, 1024, 4242, 100.0, 1.0, 12, true, 1.0);
        let (mut seen, mut ages) = (0, (1.0f64, 0.0f64));
        for c in &all {
            let reach = |o: &crate::PlacedCrater| 1.3 * (o.rad_cells.max(1.5) + c.rad_cells.max(1.5));
            if all.iter().filter(|o| (o.cx - c.cx).hypot(o.cy - c.cy) < reach(o)).count() > 1 {
                continue;
            }
            let d = 2.0 * c.rad_cells * 100.0 / 1024.0;
            let k = kept(d, 100.0 * c.age_draw, 0.0, 0.5, D);
            let want = fresh_depth_m(d) * (k.bowl - 0.2 * k.rim);
            let got = (0.5 - f64::from(f[c.cy as usize * 1024 + c.cx as usize])) * M;
            assert!((got - want).abs() < 0.01, "{d:.1} km, draw {:.2}: {got:.2} m against {want:.2}", c.age_draw);
            seen += 1;
            ages = (ages.0.min(c.age_draw), ages.1.max(c.age_draw));
        }
        assert!(seen >= 5 && ages.1 - ages.0 > 0.4, "{seen} craters alone, draws {ages:?}: nothing to tell apart");
    }

    /// Protects: rim crest to floor is the share kept times the depth of a new crater (the quantity the sheet measured), and a
    /// crater in a belt is worn by the weight at its own centre: the same craters on belt ground stand lower.
    #[test]
    fn a_crater_is_as_deep_as_the_rule_says_and_reads_its_own_ground() {
        let k = kept(20.0, 5.0, 0.0, 0.5, D);
        let form = CraterForm::by_own_age(20.0, k, 1.0);
        assert!((form.depth + form.rim - k.bowl * fresh_depth_m(20.0)).abs() < 1e-9);
        for age in [0.0, 0.1, 5.0, 100.0] {
            assert!(CraterForm::by_own_age(20.0, kept(20.0, age, 0.0, 0.5, D), 1.0).depth > 0.0, "the floor rose over the ground");
        }
        let depth = |belt: &[f32]| 0.5 - f64::from(stamp(256, 20.0, Some(&CraterGround { m_per_unit: 2e4, belt: Some(belt), rule: WearRule::APPROVED })).0.iter().copied().fold(1.0, f32::min));
        let (quiet, belt) = (depth(&vec![0.0; 256 * 256]), depth(&vec![1.0; 256 * 256]));
        assert!(belt < 0.5 * quiet && quiet > 0.0, "belt {belt}, quiet {quiet}");
        // The belt on the left half only: every crater left of the middle is worn, the rest exactly as on quiet ground.
        let half: Vec<f32> = (0..256 * 256).map(|i| if i % 256 < 100 { 1.0 } else { 0.0 }).collect();
        let on = |b: &[f32]| stamp(256, 20.0, Some(&CraterGround { m_per_unit: 2e4, belt: Some(b), rule: WearRule::APPROVED })).0;
        let (h, q) = (on(&half), on(&vec![0.0; 256 * 256]));
        let low = |f: &[f32], left: bool| (0..256 * 256).filter(|i| (i % 256 < 60) == left && (i % 256 < 60 || i % 256 > 140)).map(|i| f[i]).fold(1.0, f32::min);
        assert!(low(&h, true) > low(&q, true) && low(&h, false) == low(&q, false), "the belt was not read at the crater");
    }

    /// A 96 x 96 mountainside about 2 800 m high at its middle, `slope` per cell, with one 200 m deep bowl on it: the bare
    /// ground, the field, what the crater added, and a protection weight as the volcanoes have (1 at the centre, 0 at the rim).
    fn hillside(slope: f32) -> [Vec<f32>; 4] {
        let n = 96;
        let t = |i: usize| ((i % n) as f32 - 48.0).hypot((i / n) as f32 - 48.0) / 10.0;
        // Sea at 0.4, 0.6 of height above it for the 8 000 m peak; a strip of sea and one of peak anchor the curve.
        let bare: Vec<f32> = (0..n * n).map(|i| match i % n { 0..=3 => 0.0, 95 => 1.0, x => 0.4 + 0.6 * (0.35 + slope * (x as f32 - 48.0)) }).collect();
        let relief: Vec<f32> = (0..n * n).map(|i| if t(i) < 1.0 { -0.015 * (1.0 - t(i) * t(i)) } else { 0.0 }).collect();
        let field = bare.iter().zip(&relief).map(|(b, r)| b + r).collect();
        [bare, field, relief, (0..n * n).map(|i| (1.0 - t(i)).max(0.0)).collect()]
    }

    /// Protects: CO-10: the land comes down round a crater and the crater keeps its 200 m, on flat ground and on a slope. And the
    /// reason it is built this way: on a slope, where the bowl does not close, the volcanoes' protection weight would hold the
    /// floor up while the mountainside sinks, and leave a hill where a crater was. (A closed bowl is a basin, whose depth Ruling
    /// II's rule keeps with or without a weight; the flat rows show that.)
    #[test]
    fn a_protection_weight_would_turn_a_crater_into_a_hill() {
        // The levelling the app runs (Rulings IH, II, IL, KI).
        let app_level = |f: &mut [f32], w: Option<&[f32]>| {
            remap_land_heights(f, 0.4, 8000.0, w, Some(BasinGrid { gw: 96, gh: 96, wrap: false }), 300.0, IL_KEEP_SHARE, Some(KI_LIFT_CAP_M), false);
        };
        let centre = 48 * 96 + 48;
        // Metres the crater's middle lies under the levelled ground of the same mountainside without it: spared, weighted, neither.
        let run = |slope: f32| {
            let [bare, field, relief, weight] = hillside(slope);
            let mut arms = [bare.clone(), field.clone(), field.clone(), field];
            app_level(&mut arms[0], None);
            level_under_craters(&mut arms[1], &relief, 0.4, |f| app_level(f, None));
            app_level(&mut arms[2], Some(&weight));
            app_level(&mut arms[3], None);
            assert!(bare[centre] - arms[0][centre] > 0.05, "the land did not come down, so nothing was tested");
            [1, 2, 3].map(|k| f64::from(arms[0][centre] - arms[k][centre]) * 8000.0 / 0.6)
        };
        let (flat, steep) = (run(0.0001), run(0.006));
        println!("metres under the levelled ground, [spared, weighted, neither]: flat {flat:?}, slope {steep:?}");
        assert!((flat[0] - 200.0).abs() < 2.0 && (steep[0] - 200.0).abs() < 2.0, "{flat:?} {steep:?}");
        assert!(flat[2] > 150.0, "Ruling II no longer keeps a closed bowl: {flat:?}");
        assert!(steep[1] < 0.0, "a weight would do after all: {steep:?}");
    }

    /// Protects: the coast. A crater whose floor is under the sea keeps it, one whose bowl would be levelled under the sea is
    /// floored just above it, and a cell no crater touched gets exactly the levelling's value.
    #[test]
    fn the_levelling_under_a_crater_never_moves_the_coast() {
        // sea at 0.4; cells: untouched land, land with a deep bowl, a bowl already under the sea, a rim raised out of the sea.
        let mut f = [0.8f32, 0.6, 0.35, 0.42];
        let r = [0.0f32, -0.2, -0.3, 0.05];
        let halve = |g: &mut [f32]| g.iter_mut().filter(|h| **h > 0.4).for_each(|h| *h = 0.4 + (*h - 0.4) / 4.0);
        level_under_craters(&mut f, &r, 0.4, halve);
        assert_eq!(f[0], 0.4 + 0.4f32 / 4.0);
        assert!(f[1] > 0.4 && f[1] < 0.41, "{}", f[1]);
        assert_eq!((f[2], f[3]), (0.35, 0.42));
    }
}
