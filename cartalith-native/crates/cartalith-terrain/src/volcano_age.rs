//! **Volcanoes age** (`REFACTOR_PLAN.md` C-5; owner Ruling LC items 8 and 11: CO-1, CO-3, CO-5): how much of a volcano's
//! fresh shape is left after its own recorded years.
//!
//! # What this is
//!
//! One law for every kind: a share of the fresh shape falls as `exp(-(years - 10 000) / tau)`, with a `tau` per kind and
//! per quantity. [`weathering`] answers three numbers and the stamps apply them ([`crate::Edifice`],
//! `volcano_kinds::{reprofile_calderas, stamp_supervolcano, late_kinds}`); the deep-zoom furrows read the same gully
//! number (`edifice_pits::EdificeFrame::with_ages`), so x16 and x64 agree with x1.
//!
//! # Why
//!
//! Before it, a 50-year-old cone and a 3-million-year-old one had the same crater and the same gullies, so an old volcano
//! looked placed yesterday (Ruling LC item 8: "wont look like an afterthought").
//!
//! # Where the numbers come from
//!
//! `docs/evidence/refactor-r1.5-c5-2026-12-22/VOLCANO_AGE_CALIBRATION_SHEET.md`: 20 dated real volcanoes or groups, some
//! held out, with the misses. Real volcanoes of one age differ far more than this law does, by climate and by ice, which
//! the stamp cannot know (it runs before the climate). Each `tau` is therefore a middle value with its range beside it.
//!
//! # What it must never do
//!
//! - Weather anything under [`FRESH_YEARS`]: every share is exactly its fresh value there.
//! - Invent an age: [`weathering_of`] answers `None` for a row without a kind or without recorded years.
//! - Draw a random number, or read the terrain or the climate.

use crate::{EdificeKind, PlacedEdifice};
use cartalith_jsmath::js_exp;

/// Under this age, in years, a volcano is fresh. The owner's own rule (Ruling LC item 11, CO-1: "under 10 000 years:
/// fresh"), which is also about when the last ice left (`CAUSAL_ORDER_DESIGN.md` §3.7).
pub const FRESH_YEARS: f64 = 10_000.0;

/// The gully depth of a very old volcano over the depth the age-blind stamp cuts. Set so that a stratovolcano of the
/// default world's median age (a draw of 0.2: about 57 000 years) keeps the age-blind depth, `1 / (1 - exp(-47.4 / 50))`:
/// a labelled judgement (`CAUSAL_ORDER_DESIGN.md` §3.2), so Ruling CO's flank lakes stay comparable.
pub const GULLY_OLDEST: f64 = 1.64;

/// What is left of a volcano's fresh shape, and what age has cut into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weathering {
    /// The share of the fresh summit height still standing, `0..=1`.
    pub height: f64,
    /// The share of the summit depression's fresh depth still open, `0..=1`. A dome has none: the share of its steep
    /// margin not yet buried in talus. A maar: the share of its crater's depth and of its tuff ring.
    pub crater: f64,
    /// The flank gullies' depth over the age-blind stamp's: 0 fresh, [`GULLY_OLDEST`] at most.
    pub gully: f64,
}

impl Weathering {
    /// The shape as built: full height, open crater, no gullies.
    pub const FRESH: Weathering = Weathering { height: 1.0, crater: 1.0, gully: 0.0 };
}

/// `(height, crater, gully)` time scales of a kind, in years; `collapse` picks the caldera's over the summit crater's.
///
/// Each is a fit or a labelled judgement with its range (the sheet's section 3 has the volcanoes):
/// - **Scoria cone, height 1.35 Myr** (1.2-1.7): fitted to Wood 1980's San Francisco field, height over width 0.179 fresh,
///   0.125 at 0.2-0.7 Myr and 0.038-0.058 at 0.8-3 Myr. Crater 0.2 Myr (0.1-0.4): Capulin (55 000 years) open, Lathrop
///   Wells (77 000) partly filled, few measurable in Wood's oldest group. Gullies 0.2 Myr: only rills at Lathrop Wells,
///   none on Wood's 50 000-year cones, common by 0.2-0.7 Myr; under 100 years in a wet tropical climate.
/// - **Stratovolcano, height 8 Myr** (1.5-50): the middle of a very wide scatter, ice-cut Goat Rocks against the dry
///   Andes (Karátson et al. 2012, 10-20 m per Myr). Crater 0.06 Myr (0.03-0.15): degraded at stage 2, gone at stage 3 of
///   Davidson & De Silva 2000; none on Broken Top (0.15 Myr) or Thielsen. Gullies 0.05 Myr (0.02-0.15), the same stages.
/// - **Shield**: the stratovolcano's height scale; gullies 0.3 Myr (0.1-1): Kohala's uplands keep their surface beside
///   valleys 200-400 m deep.
/// - **Collapse caldera, 1.1 Myr** (0.7-2): Aso's 300-700 m walls at 90 000 years, Long Valley's 2-3 km of subsidence down
///   to about 1 km at 0.76 Myr, Valles still a basin at 1.24 Myr.
/// - **Dome, height 3 Myr, margin 0.2 Myr**: Cerro Pizarro little changed at 0.22 Myr. Judgements; ice cut Lassen faster.
/// - **Maar, 0.04 Myr** (0.02-0.06): of the 68 Eifel maars seven are still lakes deeper than 20 m; Jungferweiher
///   (0.132 Myr) holds 150 m of mud and no ring (the ELSA drilling project, Quaternary 2024, 7, 21).
fn scales(kind: EdificeKind, collapse: bool) -> Option<(f64, f64, f64)> {
    const CALDERA: f64 = 1.1e6;
    Some(match kind {
        EdificeKind::Cinder => (1.35e6, 2.0e5, 2.0e5),
        EdificeKind::Strato => (8.0e6, if collapse { CALDERA } else { 6.0e4 }, 5.0e4),
        EdificeKind::Shield => (8.0e6, CALDERA, 3.0e5),
        EdificeKind::Dome => (3.0e6, 2.0e5, f64::INFINITY),
        EdificeKind::Maar => (4.0e4, 4.0e4, f64::INFINITY),
        // Its ash apron gullies like a stratovolcano's flank (a judgement: loose ignimbrite cuts at least as fast).
        EdificeKind::Supervolcano => (8.0e6, CALDERA, 5.0e4),
        // Render-only (Ruling DJ item 4): nothing is stamped, so nothing weathers.
        EdificeKind::FloodBasalt => return None,
    })
}

/// What is left of a volcano of `kind` after `years`. `collapse`: its summit depression is a collapse caldera and not an
/// eruption crater (read for a stratovolcano only; a shield's always is one). Exactly [`Weathering::FRESH`] under
/// [`FRESH_YEARS`], monotone after it, and [`Weathering::FRESH`] for a kind that is never stamped.
pub fn weathering(kind: EdificeKind, collapse: bool, years: f64) -> Weathering {
    let Some((height, crater, gully)) = scales(kind, collapse) else { return Weathering::FRESH };
    let old = (years - FRESH_YEARS).max(0.0);
    // `js_exp`, not `f64::exp`: our own code, so a PC and a phone agree to the last bit.
    let left = |tau: f64| js_exp(-old / tau);
    Weathering { height: left(height), crater: left(crater), gully: GULLY_OLDEST * (1.0 - left(gully)) }
}

/// [`weathering`] of a table row, `None` when its kind or its years are not recorded (never a stand-in age: the caller
/// then keeps the age-blind shape).
pub fn weathering_of(e: &PlacedEdifice) -> Option<Weathering> {
    Some(weathering(e.kind?, e.crater.is_none(), e.years?))
}

/// The smaller of `a` and `b` with the corner between them rounded over a height `k` (the polynomial smooth minimum):
/// `k / 4` lower where they meet, exactly the minimum where they differ by `k` or more, and for `k` = 0.
/// Must never answer more than the minimum.
pub(crate) fn soft_min(a: f64, b: f64, k: f64) -> f64 {
    let m = a.min(b);
    if k > 0.0 { m - (k - (a - b).abs()).max(0.0).powi(2) / (4.0 * k) } else { m }
}

/// Protects the ageing law: fresh is fresh, old is lower, filled and gullied, and the cited volcanoes it was fitted to.
#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [EdificeKind; 6] =
        [EdificeKind::Cinder, EdificeKind::Strato, EdificeKind::Shield, EdificeKind::Dome, EdificeKind::Maar, EdificeKind::Supervolcano];

    /// Protects the owner's rule: nothing under 10 000 years is weathered, and the law is monotone after it.
    /// MUTATION: `FRESH_YEARS` at 0.0 weathers a 9 999-year volcano.
    #[test]
    fn young_is_fresh_and_age_only_wears() {
        for k in KINDS {
            for y in [10.0, 49.0, 9_999.0, 10_000.0] {
                assert_eq!(weathering(k, false, y), Weathering::FRESH, "{k:?} at {y}");
            }
            let mut prev = Weathering::FRESH;
            for y in [1.0e4 + 1.0, 3.0e4, 1.0e5, 5.0e5, 3.16e6] {
                let w = weathering(k, false, y);
                assert!(w.height <= prev.height && w.crater <= prev.crater && w.gully >= prev.gully, "{k:?} at {y}: {w:?} after {prev:?}");
                assert!(w.height > 0.0 && w.crater >= 0.0 && w.gully <= 1.64);
                prev = w;
            }
            assert!(prev.height < 1.0, "{k:?} never lowers");
        }
        assert_eq!(weathering(EdificeKind::FloodBasalt, true, 3.0e6), Weathering::FRESH);
    }

    /// Protects the scoria-cone fit against Wood 1980's published ratios (0.179 fresh, 0.125 at 0.2-0.7 Myr, 0.038-0.058 at
    /// 0.8-3 Myr), and the cones held out of it. MUTATION: the cone's height scale at 8e6 keeps 0.95 at 0.45 Myr.
    #[test]
    fn scoria_cones_follow_woods_ages() {
        let hw = |y: f64| 0.179 * weathering(EdificeKind::Cinder, false, y).height;
        assert!((hw(4.5e5) - 0.125).abs() < 0.012, "Tappan age {}", hw(4.5e5));
        assert!((0.036..0.060).contains(&hw(1.9e6)), "Woodhouse age {}", hw(1.9e6));
        // Held out: Capulin, 55 000 years, 396 m over a 2.04 km base (NPS); still a steep cone with a 125 m crater.
        assert!(hw(5.5e4) > 0.165);
        assert!(weathering(EdificeKind::Cinder, false, 5.5e4).crater > 0.75);
        // Gone by about half a million years (`CAUSAL_ORDER_DESIGN.md` section 3.2).
        assert!(weathering(EdificeKind::Cinder, false, 5.0e5).crater < 0.1);
    }

    /// Protects the stratovolcano's stages (Davidson & De Silva 2000) and the caldera's much longer life. MUTATION: the
    /// `collapse` arm's two values swapped.
    #[test]
    fn craters_go_before_calderas() {
        let s = |c: bool, y: f64| weathering(EdificeKind::Strato, c, y);
        assert!(s(false, 2.9e5).crater < 0.02, "Thielsen has no crater");
        assert!(s(false, 3.0e4).crater > 0.6, "stage 2 is a degraded crater, not none");
        assert!(s(true, 9.0e4).crater > 0.9, "Aso's walls stand");
        let long_valley = s(true, 7.6e5).crater;
        assert!((0.3..0.6).contains(&long_valley), "Long Valley {long_valley}");
        // The median volcano of a default world keeps the age-blind gully depth (`GULLY_OLDEST`).
        let median = crate::volcano_attr::respread_age_years(0.2);
        assert!((s(false, median).gully - 1.0).abs() < 0.01, "median gully {}", s(false, median).gully);
        assert!((0.9..1.0).contains(&s(false, 5.0e5).height));
    }

    /// Protects the maars' fill against the Eifel's: Ulmen (10 650 years) as built, Jungferweiher (132 000 years) full.
    /// MUTATION: the maar's scale at 4e5 leaves Jungferweiher three quarters open.
    #[test]
    fn maars_silt_up() {
        let c = |y: f64| weathering(EdificeKind::Maar, false, y).crater;
        assert!(c(10_650.0) > 0.97);
        assert!(c(1.32e5) < 0.06);
    }

    /// Protects "an unknown age stays unknown": a row without years or kind has no weathering at all.
    /// MUTATION: `e.years?` as `e.years.unwrap_or(1e6)`.
    #[test]
    fn an_unknown_age_is_not_guessed() {
        let e = PlacedEdifice {
            setting: crate::VolcanicSetting::Arc, cx: 0.0, cy: 0.0, r: 9.0, h: 0.3, kind: Some(EdificeKind::Strato), age: 0.9,
            years: None, crater: None, rift_bearing: None,
        };
        assert_eq!(weathering_of(&e), None);
        assert_eq!(weathering_of(&PlacedEdifice { kind: None, years: Some(1.0e6), ..e }), None);
        assert_eq!(weathering_of(&PlacedEdifice { years: Some(1.0e6), ..e }), Some(weathering(EdificeKind::Strato, true, 1.0e6)));
    }

    /// Protects the rounded corner: never above the minimum, `k / 4` under it where the two meet, exact away from it and
    /// for `k` = 0. MUTATION: the divisor `4.0 * k` as `2.0 * k`.
    #[test]
    fn the_soft_minimum_only_lowers() {
        assert_eq!(soft_min(0.3, 0.5, 0.0), 0.3);
        assert_eq!(soft_min(0.3, 0.5, 0.2), 0.3);
        assert!((soft_min(0.4, 0.4, 0.2) - 0.35).abs() < 1e-12);
        for i in 0..20 {
            let a = i as f64 * 0.05;
            assert!(soft_min(a, 0.5, 0.3) <= a.min(0.5));
        }
    }
}
