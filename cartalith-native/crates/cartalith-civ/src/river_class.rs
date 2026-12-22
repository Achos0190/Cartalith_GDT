//! River-channel classes, read by **both** the Route tool's mixed-domain router
//! and the Journey Planner (Ruling CD item 1, owner, 2026-10-11).
//!
//! What it is for. `PLANNER_AUDIT_2026-10-11.md` Q3 measured that River
//! Transport on a real river was costed as walking: a 57-cell traced river came
//! out as 14 land stages, every leg a portage, because `jp_derive_stages` (the
//! reference's `_jpDeriveStages`, `Cartalith Gen1 v2.11.html` line 18981) only
//! ever calls a **lake** cell near shore a river, and its "current" is the
//! lake-bed gradient (`_jpRiverCondition`, line 18911), not the flow. Ruling CD
//! item 1 orders real channels navigable for River Transport, with direction
//! from the flow and speed scaled by discharge and order. This module holds the
//! few numbers that decision needs, beside [`crate::way_class`], so the planner
//! and the router read one definition of "navigable" and "how strong".
//!
//! What it shares rather than invents. Every threshold here is either a
//! reference constant this crate already ports or a labelled judgement:
//!
//! - [`NAVIGABLE_ORDER`] is the reference's own `order>=3` gate in
//!   `_civNavigableRiverDiscount` (v2.11 line 21441, "barge/raft-navigable").
//!   The router's mixed-domain discount ([`crate::civ_navigable_river_discount`])
//!   reads this same constant, so a cell the router discounts as navigable is a
//!   cell the planner costs as river, and the two cannot drift.
//! - [`magnitude`] is the log-compressed "how far above the river threshold"
//!   measure the router's ford/bridge cost already uses
//!   ([`crate::civ_river_crossing_cost`], `_civEnhancedTravelCost`, v2.11 line
//!   21483), shared by
//!   both callers through one function.
//! - The delta test reuses the router's low-lying/high-flow marshland rule
//!   ([`crate::civ_swamp_penalty`], `_civEnhancedTravelCost`'s "near-sea land
//!   with high flow accumulation = marshland" comment, v2.11 line 21478).
//! - The rapids/moderate gradients are the reference's own river-gradient
//!   constants [`crate::JP_RIVER_GRAD_STRONG`] / [`crate::JP_RIVER_GRAD_MILD`]
//!   (35 / 8 m/km, `_jpRiverCondition`'s "genuinely fast reach" / "real, felt
//!   current").
//! - The current's five bands reuse the sea condition's band edges
//!   [`crate::JP_SEA_BAND_MILD`] / [`crate::JP_SEA_BAND_STRONG`] (0.25 / 0.60),
//!   so both water conditions band one normalised score the same way. That
//!   reuse is a **judgement** (the reference has no flow-based river score to
//!   calibrate against).
//!
//! What it must never do. It must never make a cell a river for lack of data:
//! no network, no discharge or a non-positive threshold answers `None`, never a
//! zero-strength river (MISTAKES.md "never encode no value as a plausible
//! value"). It must never change the router's bit-exact output: the two router
//! functions that now read it compute exactly the expressions they computed
//! before. And it must never touch lakes: a lake cell stays the reference's
//! `Calm River` with the reference's elevation condition.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_log, js_pow};
use crate::{JP_RIVER_GRAD_MILD, JP_RIVER_GRAD_STRONG, JP_SEA_BAND_MILD, JP_SEA_BAND_STRONG};

/// The Strahler order from which a traced channel is navigable by a river
/// hull: the reference's `_civNavigableRiverDiscount` gate (`order>=3`, v2.11
/// line 21441, "barge/raft-navigable"). One constant for the router's discount
/// and the planner's river classification.
pub const NAVIGABLE_ORDER: i16 = 3;

/// The marshland rule's "low-lying" margin, in normalised `field` units above
/// sea level (v2.11 line 21479, `_civEnhancedTravelCost`; ported as
/// `civ_swamp_penalty`). A channel cell this low **and** carrying more than
/// [`DELTA_FLOW_MULT`] times the river threshold is a delta reach.
pub const DELTA_LOWLAND_DH: f64 = 0.06;

/// The marshland rule's flow multiple of the river threshold (same source as
/// [`DELTA_LOWLAND_DH`]).
pub const DELTA_FLOW_MULT: f64 = 8.0;

/// The router's log-compressed river magnitude, exactly as
/// `civ_river_crossing_cost` has always computed it: `min(1, ln(flow/thresh +
/// 1) / 5)` (v2.11 line 21483). Kept as one expression so the router's bit-exact output cannot
/// move; [`magnitude`] is the guarded planner entry point.
pub(crate) fn magnitude_raw(flow: f64, thresh: f64) -> f64 {
    (js_log((flow / thresh) + 1.0) / 5.0).min(1.0)
}

/// How strong a river's current is, on `[0, 1]`: [`magnitude_raw`] of the
/// cell's discharge against the river threshold. Discharge `0` gives `0`
/// (a still channel, which bands as `Neutral`); the log saturates at `1` once
/// the discharge reaches about `e^5 - 1 ≈ 147` times the threshold.
///
/// `None` -- never a plausible strength -- when the threshold is not a
/// positive finite number or the discharge is not finite: there is then no
/// measurement to scale by. Negative discharge (not produced by any flow
/// accumulator in this workspace) is clamped to `0`.
pub fn magnitude(flow: f64, thresh: f64) -> Option<f64> {
    if !(thresh.is_finite() && thresh > 0.0) || !flow.is_finite() {
        return None;
    }
    Some(magnitude_raw(flow.max(0.0), thresh))
}

/// The `JP_TERRAIN.river` row (reference v2.11 line 17940: Calm 1.00, Moderate
/// 0.90, Shallows 0.75, Delta 0.65, Rapids 0.50) for one navigable channel cell.
///
/// `order` is the cell's Strahler order (callers only ask for cells at or above
/// [`NAVIGABLE_ORDER`]); `grad_m_per_km` the bed drop from the cell to its
/// receiver, `None` when the cell has no receiver (then no gradient rule
/// applies -- an unknown gradient is not a flat one); `delta` the marshland
/// test ([`DELTA_LOWLAND_DH`], [`DELTA_FLOW_MULT`]).
///
/// The order, first match wins (a **judgement** mapping the reference's row
/// names onto quantities this engine measures; the reference itself never
/// derives these rows, `PLANNER_AUDIT_2026-10-11.md` Q2 finding 4):
///
/// 1. `River with Rapids` where the bed falls at least
///    [`JP_RIVER_GRAD_STRONG`] (35 m/km). The rows' own vessel rules make this
///    load-bearing: River Barge and River Galley list it as `invalidWater`.
/// 2. `River Delta` where the marshland rule holds.
/// 3. `River with Shallows` at the navigability floor itself
///    ([`NAVIGABLE_ORDER`]): the reference's navigable discount is weakest
///    there (`1 - 0.35 * (order - 2) / 4`, full only from order 6).
/// 4. `Moderate River` one order up, or wherever the bed falls at least
///    [`JP_RIVER_GRAD_MILD`] (8 m/km).
/// 5. `Calm River` otherwise: a big, gentle river.
pub fn channel_terrain(order: i16, grad_m_per_km: Option<f64>, delta: bool) -> &'static str {
    if grad_m_per_km.is_some_and(|g| g >= JP_RIVER_GRAD_STRONG) {
        "River with Rapids"
    } else if delta {
        "River Delta"
    } else if order <= NAVIGABLE_ORDER {
        "River with Shallows"
    } else if order == NAVIGABLE_ORDER + 1 || grad_m_per_km.is_some_and(|g| g >= JP_RIVER_GRAD_MILD) {
        "Moderate River"
    } else {
        "Calm River"
    }
}

/// The `JP_ROUTE.river` condition (reference v2.11 line 17956: Strong
/// Downstream 1.40, Mild Downstream 1.30, Neutral 1.00, Mild Upstream 0.80,
/// Strong Upstream 0.55) for a channel stage's flow score.
///
/// `score` is the length-weighted mean, over the stage's channel points, of
/// `cos(travel, flow) x magnitude` -- `+1` straight down a saturated river,
/// `-1` straight up it, `0` across it or on still water. Banded at the sea
/// condition's edges (see the module doc: a judgement). A NaN score (which no
/// caller produces) falls through every comparison to `Neutral`.
pub fn condition_from_score(score: f64) -> &'static str {
    if score >= JP_SEA_BAND_STRONG {
        "Strong Downstream"
    } else if score >= JP_SEA_BAND_MILD {
        "Mild Downstream"
    } else if score <= -JP_SEA_BAND_STRONG {
        "Strong Upstream"
    } else if score <= -JP_SEA_BAND_MILD {
        "Mild Upstream"
    } else {
        "Neutral"
    }
}

// ---- Ruling IM: the current as a speed (`RIVER_LEG_CURRENT_SCOPE.md` §3) ----
//
// What this is for. The banded factor above multiplies a hull's own speed, so a
// current is never a speed and upstream on a saturated river costs every hull the
// same share (IM-0: 81-93 % of navigable km read Strong, slope plays no part). Under
// Ruling IM (hidden switch `civ.jp_river_current_im`, read per journey from
// `JpPlan::river_current_im`) the planner reads a current speed in m/s from
// discharge and slope instead, and adds it to or takes it from the hull's speed
// through the water. These functions are pure; they must never be read with the
// switch off, and they never touch the router.

/// Manning's roughness `n` for the planner's navigable channels: `0.035`, the
/// "normal" value of Chow (1959, *Open-Channel Hydraulics*, Table 5-6) for natural
/// main channels "clean, straight, full stage ... more stones and weeds" (minimum
/// 0.030, maximum 0.040), checked 2026-11-30 against two reproductions of the table
/// (UN-SPIDER's appendix and SDSU's open-channel hydraulics notes). Cited.
pub const MANNING_N: f64 = 0.035;

/// The downstream hydraulic-geometry depth exponent `f` in `d = c Q^f`: `0.4`, the
/// average Leopold and Maddock (1953, USGS Professional Paper 252) report for
/// discharge increasing downstream (`b = 0.5`, `f = 0.4`, `m = 0.1`), as quoted by
/// Wohl (2004) and Dodov and Foufoula-Georgiou (2004); checked 2026-11-30. Cited.
pub const DEPTH_EXPONENT_F: f64 = 0.4;

/// The depth coefficient `c` in `d = c Q^f` (m, with `Q` in m3/s): `0.27`, so a
/// 2 200 m3/s river (the Rhine's mean at the Dutch border, a recalled figure) gets
/// about 5.9 m of depth. A labelled judgement: Leopold and Maddock's coefficients
/// vary by river system and the scope picks one in their range.
pub const DEPTH_COEFF_C: f64 = 0.27;

/// Runoff per km2 of effective catchment, m3/s: `0.01` (10 L/s/km2, about 315 mm a
/// year). Turns the engine's unit-free `flow_discharge` (a rainfall-weighted cell
/// count) times the cell area into m3/s. A labelled judgement (scope §3.1, Q2).
pub const RUNOFF_M3S_PER_KM2: f64 = 0.01;

/// The reach the slope is read over, km: the drop from a channel cell to the first
/// cell this far down its receiver chain (or the chain's end), over the distance
/// walked. A labelled judgement (scope §3.4, Q2): long enough to span the level
/// steps a single cell reads, short enough to stay inside one river's character.
pub const REACH_KM: f64 = 20.0;

/// The slope floor, m/m: `1e-5` (0.01 m/km, about the lower Amazon's gradient, a
/// recalled figure). A flowing river never reads still; the trace says "floor slope"
/// whenever it binds, so the floor is never shown as a measured slope (scope §3.4).
pub const SLOPE_MIN: f64 = 1e-5;

/// **Ruling KI** (owner 2026-12-13, "Better reading"): how far, km, the planner looks beside a
/// carve-levelled channel for the uncarved valley floor it reads the slope on
/// (`JpWorld::channel_slope`'s bank rung, the nearest ring of cells holding uncarved land). `2.0`,
/// a labelled judgement from a measurement: on 2048 x 1311 worlds of 800 km (0.39 km cells) the
/// nearest uncarved land is 1-2 cells (0.39-0.78 km) from the navigable channel at p10-p90, and
/// the floor share and current were the same for 2, 5 and 10 km
/// (`river_leg_current_census::measure_carved_reading_ki`, 2026-12-13); 2 km keeps the look inside
/// the river's own valley. At 384 on 800 km (2.08 km cells) it is one ring, Ruling IO's 3 x 3 reading.
/// Read only under `JpPlan::river_reading_ki`.
pub const BANK_RING_KM: f64 = 2.0;

/// **Ruling IO item 1**: the most a channel's current reads, m/s: `4.0`. A labelled
/// judgement at the owner's "about 4 m/s" (Ruling IO, 2026-11-30): IM-6 read 4-8 m/s at
/// p90 on steep reaches, where a real river's water is broken by rapids and pools rather
/// than running that fast along a whole reach. Recalled, not re-checked in this pass:
/// large rivers' mean channel velocities seldom pass 3-4 m/s even in flood (the lower
/// Amazon and Mississippi run about 1.5-3 m/s), and Grant (1997, "Critical flow
/// constrains flow hydraulics in mobile-bed streams", *Water Resources Research*
/// 33(2)) finds steep mobile-bed channels self-limit near Froude 1, which for the 1-2 m
/// depths of [`depth_m`]'s mid-size channels is about 3-4.5 m/s. Rapids stay a hazard
/// (`River with Rapids`, a portage), never a speed. Must never raise a current: it only
/// clamps [`current_ms`]'s answer from above.
pub const CURRENT_CAP_MS: f64 = 4.0;

/// The depth `d = c Q^f`, m, of a channel carrying `q_m3s` (clamped at 0).
pub fn depth_m(q_m3s: f64) -> f64 {
    DEPTH_COEFF_C * js_pow(q_m3s.max(0.0), DEPTH_EXPONENT_F)
}

/// The current, m/s, of a wide channel carrying `q_m3s` on an energy slope `slope`
/// (m/m): Manning's `v = R^(2/3) S^(1/2) / n` with the hydraulic radius taken as the
/// depth ([`depth_m`]) and `S` floored at [`SLOPE_MIN`]. So `v ∝ Q^0.27 S^0.5`, capped at
/// [`CURRENT_CAP_MS`] (Ruling IO item 1; read only under `civ.jp_river_current_im`, as
/// every caller of this function is).
/// `None` when either input is not finite (no measurement, never a still river).
pub fn current_ms(q_m3s: f64, slope: f64) -> Option<f64> {
    if !q_m3s.is_finite() || !slope.is_finite() {
        return None;
    }
    Some((js_pow(depth_m(q_m3s), 2.0 / 3.0) * slope.max(SLOPE_MIN).sqrt() / MANNING_N).min(CURRENT_CAP_MS))
}

/// The speed a crew still makes upstream by hauling from the bank (tracking, the
/// cordelle), km/h, when the current beats the hull: `1.5`. With [`TRACKING_HOURS`]
/// that is 18 km a day, inside the Lewis and Clark keelboat's 1804 Missouri ascent
/// (about 15 miles = 24 km a day on average, bad days 4-5 miles, good 14-20; NPS,
/// "Corps of Discovery"; Reclamation's Lewis and Clark pages give 5-20 miles). A
/// labelled judgement from that cited range (scope §3.3, Q3).
pub const TRACKING_KMH: f64 = 1.5;

/// The hauling crew's working day, h: `12` (scope §3.3, a labelled judgement).
pub const TRACKING_HOURS: f64 = 12.0;

/// Tests of the river classes at literals. Test code only.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the navigability gate stays the reference's `order>=3`
    /// (`_civNavigableRiverDiscount`, v2.11 line 21441), pinned as a literal.
    #[test]
    fn navigable_order_is_the_reference_gate() {
        assert_eq!(NAVIGABLE_ORDER, 3);
        assert_eq!((DELTA_LOWLAND_DH, DELTA_FLOW_MULT), (0.06, 8.0));
    }

    /// Protects: the strength scale. Zero discharge is a still river (0, not a
    /// missing one); the log saturates at 1; no threshold or a NaN discharge is
    /// no measurement (`None`), never a plausible strength. Literals computed
    /// by hand: `ln(2)/5`, `ln(4)/5`.
    #[test]
    fn magnitude_scales_with_discharge_and_refuses_missing_data() {
        assert_eq!(magnitude(0.0, 10.0), Some(0.0));
        assert_eq!(magnitude(10.0, 10.0), Some(0.138_629_436_111_989_06));
        assert_eq!(magnitude(30.0, 10.0), Some(0.277_258_872_223_978_1));
        assert_eq!(magnitude(1.0e9, 10.0), Some(1.0));
        assert_eq!(magnitude(-5.0, 10.0), Some(0.0));
        assert_eq!(magnitude(10.0, 0.0), None);
        assert_eq!(magnitude(10.0, f64::INFINITY), None);
        assert_eq!(magnitude(f64::NAN, 10.0), None);
    }

    /// Protects: the terrain mapping, one literal row per rule and the
    /// first-match order (rapids beat delta beat order).
    #[test]
    fn channel_terrain_maps_order_gradient_and_delta() {
        assert_eq!(channel_terrain(3, Some(1.0), false), "River with Shallows");
        assert_eq!(channel_terrain(4, Some(1.0), false), "Moderate River");
        assert_eq!(channel_terrain(5, Some(1.0), false), "Calm River");
        assert_eq!(channel_terrain(7, None, false), "Calm River");
        assert_eq!(channel_terrain(6, Some(8.0), false), "Moderate River");
        assert_eq!(channel_terrain(6, Some(7.99), false), "Calm River");
        assert_eq!(channel_terrain(6, Some(35.0), false), "River with Rapids");
        assert_eq!(channel_terrain(6, Some(34.99), false), "Moderate River");
        assert_eq!(channel_terrain(6, Some(1.0), true), "River Delta");
        assert_eq!(channel_terrain(3, Some(1.0), true), "River Delta");
        assert_eq!(channel_terrain(6, Some(40.0), true), "River with Rapids");
    }

    /// Protects: Ruling IM's current model (`current_ms`). Literals computed independently (a
    /// Python one-liner, 2026-11-30) from Manning with `d = 0.27 Q^0.4`, `n = 0.035`: the lower Rhine (Q 2 200 m3/s,
    /// S 1e-4) 0.929 m/s against an observed ~1-1.5 (recalled); the lower Mississippi
    /// (Q 17 000, S 5e-5) 1.134 m/s against ~1-2; a 10 m3/s mountain stream at S 0.02
    /// 3.12 m/s. The floor: a level reach reads `S = 1e-5`. MUTATION: change any of
    /// `MANNING_N`, `DEPTH_EXPONENT_F`, `DEPTH_COEFF_C` or `SLOPE_MIN` and a row goes red.
    #[test]
    fn current_reads_discharge_and_slope_at_literals() {
        let near = |a: Option<f64>, b: f64| (a.expect("finite inputs") - b).abs() < 5e-4;
        assert!(near(current_ms(2200.0, 1e-4), 0.9292), "Rhine {:?}", current_ms(2200.0, 1e-4));
        assert!(near(current_ms(17000.0, 5e-5), 1.1336), "Mississippi {:?}", current_ms(17000.0, 5e-5));
        assert!(near(current_ms(10.0, 0.02), 3.1191), "mountain stream {:?}", current_ms(10.0, 0.02));
        // Level and falling-uphill reaches read the floor slope, not zero.
        assert!(near(current_ms(2200.0, 0.0), 0.2938), "floor {:?}", current_ms(2200.0, 0.0));
        assert_eq!(current_ms(2200.0, -1.0), current_ms(2200.0, 0.0));
        assert_eq!(current_ms(f64::NAN, 1e-4), None);
        assert_eq!(current_ms(10.0, f64::INFINITY), None);
        assert!((depth_m(2200.0) - 5.865).abs() < 2e-3, "depth {}", depth_m(2200.0));
        // Ruling IO item 1: a steep big river (Q 2 200, S 0.01: 9.29 m/s uncapped) and a
        // 10 m3/s stream at S 0.05 (4.93 uncapped) read the 4 m/s cap; a stream just under
        // it (S 0.032: 3.9453 uncapped) is untouched. MUTATION: the cap 4.0 -> 5.0 or
        // dropping `.min` turns the first two red.
        assert_eq!(current_ms(2200.0, 0.01), Some(4.0));
        assert_eq!(current_ms(10.0, 0.05), Some(4.0));
        assert!(near(current_ms(10.0, 0.032), 3.9453), "under the cap {:?}", current_ms(10.0, 0.032));
        assert_eq!((TRACKING_KMH, TRACKING_HOURS, REACH_KM, RUNOFF_M3S_PER_KM2), (1.5, 12.0, 20.0, 0.01));
    }

    /// Protects: the five-step band, both edges of each step as literals, and
    /// the symmetry that makes "upstream" the mirror of "downstream".
    #[test]
    fn condition_bands_the_score_in_five_steps() {
        assert_eq!(condition_from_score(1.0), "Strong Downstream");
        assert_eq!(condition_from_score(0.60), "Strong Downstream");
        assert_eq!(condition_from_score(0.59), "Mild Downstream");
        assert_eq!(condition_from_score(0.25), "Mild Downstream");
        assert_eq!(condition_from_score(0.24), "Neutral");
        assert_eq!(condition_from_score(0.0), "Neutral");
        assert_eq!(condition_from_score(-0.24), "Neutral");
        assert_eq!(condition_from_score(-0.25), "Mild Upstream");
        assert_eq!(condition_from_score(-0.59), "Mild Upstream");
        assert_eq!(condition_from_score(-0.60), "Strong Upstream");
        assert_eq!(condition_from_score(f64::NAN), "Neutral");
    }
}
