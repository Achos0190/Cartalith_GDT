//! **The raised kinds**: Temple, Tomb, Monument and Pilgrimage site (`CULTURAL_LANDMARKS_DESIGN.md`,
//! approved by Ruling IW, 2026-12-05).
//!
//! Unlike `cultural_kinds`, which reads a faith *into* a physical feature, these four are things a
//! people **raises**: a faction's faith raises an extra-urban sanctuary for a patron city, a city's
//! heirs raise its founder's tomb beside a road leaving it, the side that held a battlefield raises a
//! monument on it, and a faith's towns make one sacred place the one they travel to. Every candidate's
//! causal chain starts with that cause and names the symbol-backed facts behind it.
//!
//! ## Binding rules
//!
//! * `LANDMARK_GENERATION_SCOPE.md` section 2's **Category A/B/C rule**: every weight and distance
//!   here is **Category C** (an engineering weighting, a labelled judgement), a named constant
//!   whose comment says so; the gravity form of the pilgrim term is research section 13's
//!   (Category B). The religion tables read are owner-approved content (Rulings CJ, CY).
//! * Research section 26: no kind here has a terrain detector of its own choosing a cultural
//!   meaning for geography; terrain only ranks cells a cause already put in the domain.
//! * `MISTAKES.md`, *never encode no value as a plausible value*: an absent input is `None`
//!   (`NoTerrain`), never a guessed placement; an unknown founding year is omitted, not zero.
//!
//! ## The section 7p switch
//!
//! None of the four runs unless [`LandmarkInputs::cultural_kinds`] is on (`WorldParams::
//! landmark_cultural_kinds`: on in the app's `params::defaults`, off in `WorldParams::defaults`
//! and off on load for a save without the key). With it off they are `NotBuildable`, which is
//! exactly what every world before Ruling IW reported.

// (CL-1 onward brings `use super::*;`)

/// The four kinds this module builds, gated together on [`LandmarkInputs::cultural_kinds`].
/// Must never hold a key of a kind that predates Ruling IW: that kind would vanish from every
/// world loaded with the switch off.
pub const CULTURAL_RAISED_KINDS: [&str; 4] = ["temple", "pilgrimage_site", "tomb", "monument"];

/// One settlement with the facts the raised kinds read (`CULTURAL_LANDMARKS_DESIGN.md` N1),
/// built by `cartalith_godot::landmark_bridge::civ_site` from `NamedSettlement` and the
/// place-extras table.
#[derive(Clone, Debug, PartialEq)]
pub struct CivSite {
    pub x: usize,
    pub y: usize,
    /// People, `NamedSettlement::pop`. The pilgrim and patron gravity terms read it.
    pub population: f64,
    /// The holding faction id (`SettlementPlacement::faction`), index into
    /// [`LandmarkInputs::faiths`].
    pub faction: i32,
    /// The tier (`SettlementPlacement::kind`): Temple's patrons are City and above, Tomb's
    /// founders City and above (Towns too under a faith that holds its dead sacred).
    pub kind: crate::SettlementKind,
    /// The stable id (`NamedSettlement::tid`). A Tomb's founder name is a pure function of it,
    /// so it survives a regenerate for any kept settlement.
    pub tid: u64,
    pub name: String,
    /// `PlaceExtras::founded` (Ruling FO item 1). `None` = not recorded (an old save, or
    /// `civ.founding_year` off), which a chain says in words and never replaces with a year.
    pub founded: Option<i64>,
}

/// What the dock says about a raised kind in a world whose switch is off (a save from before
/// Ruling IW). User-visible, so in the user's words (Ruling AQ).
pub const RAISED_KINDS_OFF_REASON: &str = "This world was made before temples, tombs, monuments and pilgrimage sites were generated, so they stay off here. A new world places them.";
