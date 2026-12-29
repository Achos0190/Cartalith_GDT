//! **Landmark generation** — the record, the cap table and one pass.
//!
//! `LANDMARK_GENERATION_RESEARCH.md` is the owner-supplied specification this
//! file implements; `LANDMARK_GENERATION_SCOPE.md` is the inventory of what
//! already existed for it; `design/landmark-generation/LANDMARK_UI_DESIGN.md`
//! §9 is the wiring table the shell reads against. That design's own §9.4
//! states what this file is for:
//!
//! > Every value the panel reads or writes is owed, because the landmark record
//! > does not exist. That is one gap, not twelve … Build the record, the cap
//! > table and one pass, and all twelve resolve at once.
//!
//! ## What this is, in one paragraph
//!
//! [`kinds`] declares all 49 landmark types of research §29 — which family
//! (§29), which class (§23), a default cap, whether the type's scorer reads
//! the viewshed field (`Derived::vis`; seven do since Peak gained its
//! land-in-view term under Ruling AV, see
//! [`LandmarkKindSpec::needs_viewshed`]), and whether the type is **actually
//! generated**.
//! **Twenty-six are, as of the border-marker fix (2026-09-21):** fifteen off
//! the terrain and hydrology rasters, plus the five M8 closed by threading
//! the **routed way graph** in as [`LandmarkInputs::ways`] — Road junction,
//! Bridge site, Market site, Caravan station and Trade depot, each of which
//! named exactly that missing input in the `not_built` reason it used to
//! carry — plus the five viewshed-reading kinds M7 unblocked (Fort, Watchtower,
//! Fortified pass, Fortified crossing, Volcanic feature) and Border marker,
//! the sixth and last kind that reads the viewshed, closed the same day by
//! threading [`LandmarkInputs::territory`] in alongside the viewshed.
//! **Twenty-seven since M9's conflict wiring (2026-09-23):** Battlefield reads
//! the drawn battles of `STORY_PLANNING_SCOPE.md` SP-4 through
//! [`LandmarkInputs::battles`].
//! **Thirty since 2026-10-17:** Portage reads the channel network's
//! receiver tree and Strahler order, labelling drainage basins itself
//! (`drainage_basins`), the map its old reason said the generator lacked;
//! Abandoned settlement and Ancient road read what the Timeline remembers
//! that the live world has lost, through [`LandmarkInputs::history`].
//! **Forty-three since 2026-11-12:** twelve more, none from an input the engine lacks. The
//! physical four (`natural_kinds`: Delta, Ancient forest, Salt works, Glacial feature), the
//! historical four (`temporal_kinds`: Historic battlefield, Ruin, Destroyed fortress, Historic
//! crossing, read from the recorded past) and the cultural four (`cultural_kinds`: Sacred mountain,
//! Sacred grove, Shrine, Ceremonial site, each a faction's faith reading a physical kind's feature
//! as sacred, §26). **Forty-five since 2026-11-30:** Saddle (`pool_saddle`) and River crossing
//! (`pool_river_crossing`), each partitioned from the kind it was once refused as a duplicate of.
//! The four still refused (Temple, Pilgrimage site, Tomb, Monument) need owner designs and say why
//! in `not_built`. See
//! [`EXTRACTION_RESOURCES`] for why Resource extraction site
//! is not the duplicate its name suggests, and `pool_trade_road` for why the
//! last two of the way-graph five are one function.
//! One of those inputs is not terrain at all: [`LandmarkInputs::manual_icons`]
//! carries the **hand-placed** icons, so §30's spacing step can refuse a cell
//! a person has already marked. That is owner ruling 14's own justification
//! for putting generated and hand-placed icons in one collection, and
//! [`MANUAL_ICON_EXCLUSION_KM`] is how much weaker an annotation is than a
//! place.
//!
//! [`generate`] runs research §30's twelve steps over whichever inputs the
//! caller really has, and returns both the landmarks and — the part the UI
//! actually needs — a [`LandmarkFunnel`] per kind saying how many candidates
//! there were, where each one was lost, and **which of the limits actually
//! bound this kind**. That last field is the owner's whole question:
//! *"a maximum number does not mean that the maximum number should be placed."*
//!
//! ## §31 categories, stated in source as §31 requires
//!
//! Research §31 asks that Category A (established geographic computation),
//! Category B (empirically-inspired modelling) and Category C (Cartalith
//! synthesis) stay explicit "in both documentation and source code".
//!
//! - **Category A** — every analytical field this file reads is computed by
//!   [`cartalith_terrain::analysis`], which carries its own Category A notice:
//!   slope, curvature, TPI, local relief, normalisation. The channel-initiation
//!   threshold comes from [`cartalith_hydrology::river_flow_thresh`], the
//!   engine's one canonical copy. The spatial-competition filter is bucketed
//!   minimum-separation rejection, deliberately **not** Bridson — the private
//!   `Buckets` type carries the argument and the measurement behind it.
//! - **Category B** — the settlement-influence term is research §13's gravity
//!   form, with its one simplification stated at `Ctx::influence`.
//! - **Category C** — **every weight and every threshold below**. Each one is
//!   a named constant with a comment saying so. None of them is science; they
//!   are engineering choices, tunable, and the reason they are constants rather
//!   than literals is so a later calibration pass can find them all at once.
//!
//! ## Honest degradation is a hard rule here
//!
//! Every optional input is an `Option<&[…]>` and is additionally length-checked
//! against `gw * gh`. A kind whose input is absent reports
//! [`LandmarkLimit::NoTerrain`] with `candidates: 0` and places nothing. It
//! never invents a placement, and it never panics — this pass is called across
//! the gdext boundary, where a panic takes the Godot process down with it.

// Every `!(a > b)` / `!(a >= b)` in this file is deliberate NaN-hardening, not
// a clumsy `<`. `a < b` accepts a NaN `a` and `!(a >= b)` rejects it, and this
// pass reads f32 rasters and a settings blob that can both carry one — the
// same "JS propagates NaN where Rust absorbs it" hazard `CLAUDE.md` names, and
// the same failure reference v1.27 hardened `ScatterRule::spacing` against. The
// lint is right in general and wrong here, so it is turned off once with the
// reason rather than argued with eleven times.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_hypot, js_pow};
use cartalith_terrain::analysis;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Ruling AT's manual "refine viewshed for the current view" action: the same
/// line-of-sight pass as the coarse whole-map viewshed, re-run at higher
/// fidelity over the cells in view only. Lives in its own file for its error and
/// status types; must never alter the coarse viewshed `Derived::build` makes.
pub mod refined_view;
pub use refined_view::{
    RefineError, RefineStatus, RefinedViewshed, ViewRect, REFINE_MAX_CELLS,
};

/// GF-6 (`GEOLOGY_FIRST_SCOPE.md` §4.11): GF-5's dissolution and spring line,
/// derived from a generated world for *cave* and *spring*. Must never produce
/// a view for a world the karst model did not run on.
pub mod karst_view;
pub use karst_view::{KarstAbsent, KarstView};

/// GF-6 (`GEOLOGY_FIRST_SCOPE.md` §4.7, §4.11): the exposed rock's strength
/// and the knickpoints, derived from a generated world for *rock formation*
/// and *waterfall*. Must never produce a view for a world without a column.
pub mod rock_view;
pub use rock_view::{RockAbsent, RockView};

/// M8 residual (2026-11-12): Delta, Ancient forest, Salt works and Glacial feature, each read from the
/// nearest physical fact the engine holds rather than from an input it lacks. Must never place for
/// want of data (`NoTerrain` instead).
pub mod natural_kinds;

/// M9 temporal half (2026-11-12): Historic battlefield, Ruin, Destroyed fortress, Historic crossing
/// and the per-landmark phase of research §25. Reads only the recorded past; never invents a cause.
pub mod temporal_kinds;

/// M9 cultural half (2026-11-12): Sacred mountain, Sacred grove, Shrine and Ceremonial site, each a
/// faction's faith reading a physical kind's feature as sacred (research §26). Never decides what is
/// sacred itself: it reads the owner-approved religion tables.
pub mod cultural_kinds;
pub use cultural_kinds::FactionFaith;

/// `CULTURAL_LANDMARKS_DESIGN.md` (Ruling IW, 2026-12-05): Temple, Tomb, Monument and Pilgrimage site,
/// the four kinds a people *raises* rather than reads into a feature. Each names the faction, the
/// patron, the founder or the battle that caused it; none places for want of data, and none runs
/// unless [`LandmarkInputs::cultural_kinds`] (the hidden section 7p switch) is on.
pub mod raised_kinds;
pub use raised_kinds::{CivSite, CULTURAL_RAISED_KINDS};
pub use temporal_kinds::{era_alias_key, landmark_phase, LandmarkPhase, PhaseInputs, PHASE_USE_KM};

/// Ruling EI: the generated name a placed landmark is linked by (type plus nearest named place).
/// Pure and golden-free; changes no generated output.
pub mod place_name;
pub use place_name::{landmark_names, LandmarkName, NameSource, NamedPlace, NEAR_FRACTION};

// ===========================================================================
// §23 — hierarchical landmark classes
// ===========================================================================

/// Research §23's four classes. The index order is load-bearing: it is the
/// order of [`LandmarkSettings::class_radius_km`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LandmarkClass {
    /// "Extremely rare: highest mountains, enormous lakes, exceptional
    /// deserts, major geological formations."
    Continental,
    /// "Moderately rare: major waterfalls, mountain passes, large caves, major
    /// forests, important ruins, large fortifications."
    Regional,
    /// "Common: springs, minor waterfalls, isolated rocks, small ruins,
    /// unusual trees, shrines."
    Local,
    /// "Dependent on civilization: temples, tombs, monuments, battlefields,
    /// pilgrimage sites, royal roads, border markers."
    Cultural,
}

impl LandmarkClass {
    /// `0..=3`, matching [`LandmarkSettings::class_radius_km`]'s order.
    ///
    /// The one place a class becomes an array index (Continental 0, Regional 1, Local 2, Cultural
    /// 3). Reordering the variants without this, or [`DEFAULT_CLASS_RADIUS_KM`], would silently swap
    /// two classes' exclusion radii, so the three must be changed together.
    pub fn index(self) -> usize {
        match self {
            LandmarkClass::Continental => 0,
            LandmarkClass::Regional => 1,
            LandmarkClass::Local => 2,
            LandmarkClass::Cultural => 3,
        }
    }

    /// The three-letter badge for a row's left gutter
    /// (`LANDMARK_UI_DESIGN.md` §3.1).
    ///
    /// **The dock does not call this.** `civilization_workspace.gd`'s
    /// `_lm_badge` derives the same four strings from the engine's own class
    /// key, deliberately, so a fifth class gets a badge instead of a blank
    /// gutter; `UNWIRED_FUNCTIONS.md` registers the pair and that reason.
    /// Kept as the engine-side spelling of §3.1 -- corrected 2026-09-01,
    /// where this claimed a caller it does not have.
    pub fn badge(self) -> &'static str {
        match self {
            LandmarkClass::Continental => "CON",
            LandmarkClass::Regional => "REG",
            LandmarkClass::Local => "LOC",
            LandmarkClass::Cultural => "CUL",
        }
    }

    /// The lowercase wire key for this class. The shell reverse-looks-up this exact
    /// string in `landmark_set_class_radius`, and `class_tokens_are_the_wire_format_too`
    /// pins it, so renaming one is a protocol change, not a cosmetic edit.
    pub fn as_str(self) -> &'static str {
        match self {
            LandmarkClass::Continental => "continental",
            LandmarkClass::Regional => "regional",
            LandmarkClass::Local => "local",
            LandmarkClass::Cultural => "cultural",
        }
    }

    /// Every class in declaration order, which is also the order of `index()` and
    /// therefore of `class_radius_km: [f64; 4]`. Never reorder it without reordering
    /// that array's defaults.
    pub fn all() -> [LandmarkClass; 4] {
        [
            LandmarkClass::Continental,
            LandmarkClass::Regional,
            LandmarkClass::Local,
            LandmarkClass::Cultural,
        ]
    }
}

// ===========================================================================
// §29 — families
// ===========================================================================

/// Research §29's six groupings. `LANDMARK_UI_DESIGN.md` §3.1 makes these the
/// L4 groups of the dock, one open at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LandmarkFamily {
    Physical,
    Transport,
    Economic,
    Military,
    Cultural,
    Historical,
}

impl LandmarkFamily {
    /// The machine key for this family (the display text is `label`). Part of the
    /// bridge's vocabulary; do not change it for wording reasons.
    pub fn as_str(self) -> &'static str {
        match self {
            LandmarkFamily::Physical => "physical",
            LandmarkFamily::Transport => "transport",
            LandmarkFamily::Economic => "economic",
            LandmarkFamily::Military => "military",
            LandmarkFamily::Cultural => "cultural",
            LandmarkFamily::Historical => "historical",
        }
    }

    /// The group header the dock draws (`LANDMARK_UI_DESIGN.md` §3.2).
    ///
    /// Display text only (`Cultural` reads "Religious · cultural", as the design names the group);
    /// the stable machine token is the key string above, which must be used for saves and lookups,
    /// never this label.
    pub fn label(self) -> &'static str {
        match self {
            LandmarkFamily::Physical => "Physical",
            LandmarkFamily::Transport => "Transportation",
            LandmarkFamily::Economic => "Economic",
            LandmarkFamily::Military => "Military",
            LandmarkFamily::Cultural => "Religious · cultural",
            LandmarkFamily::Historical => "Historical",
        }
    }

    /// The six families in declaration order, for loops that must visit each once
    /// (`family_summary`, the shell's grouped list).
    pub fn all() -> [LandmarkFamily; 6] {
        [
            LandmarkFamily::Physical,
            LandmarkFamily::Transport,
            LandmarkFamily::Economic,
            LandmarkFamily::Military,
            LandmarkFamily::Cultural,
            LandmarkFamily::Historical,
        ]
    }
}

// ===========================================================================
// The kind table
// ===========================================================================

/// One row of the type table — research §29's list, graded by §23 and tagged
/// with what this port can and cannot honestly produce.
#[derive(Clone, Copy, Debug)]
pub struct LandmarkKindSpec {
    /// Stable key. Used in [`LandmarkSettings`]' maps, in [`Landmark::kind`]
    /// and in [`LandmarkFunnel::kind`]; never shown to a user.
    pub key: &'static str,
    /// The row label the dock draws.
    pub label: &'static str,
    pub family: LandmarkFamily,
    pub class: LandmarkClass,
    /// The cap [`LandmarkSettings::default`] starts this kind at. Where the
    /// design's own artboards name a number for a type (`Dock.dc.html`: Peak
    /// 24, Cliff 30, Gorge 8, Waterfall 40), that number is used here, so the
    /// shipped panel and the drawn one agree.
    pub default_cap: u32,
    /// Whether this kind's scorer reads the viewshed, [`Derived::vis`]:
    /// exactly the kinds whose pool function reads it — Fort, Watchtower,
    /// Fortified pass, Fortified crossing (all four through `pool_military`),
    /// Volcanic feature (`pool_volcanic`), Border marker
    /// (`pool_border_marker`) and, since Ruling AV (2026-09-24), Peak
    /// (`pool_peak`'s land-in-view term). **A description of the scorer, not a
    /// design tag**: `LANDMARK_UI_DESIGN.md` §9.3 named a different six (Peak
    /// and Sacred mountain instead of the two fortified kinds); Sacred
    /// mountain is not built, so it has no scorer to read anything.
    /// `Needs::of` builds the field for the same seven; a test pins the two
    /// together. The shell draws its viewshed tag from this flag.
    pub needs_viewshed: bool,
    /// `false` = the type is **declared and honestly not generated**. The UI
    /// lists it, shows [`not_built`](Self::not_built) as the reason (the
    /// desktop row's tooltip and the phone row's caption, via
    /// `landmark_kinds()`) and never pretends a run could place one.
    pub buildable: bool,
    /// Why a `buildable: false` kind is not generated. Empty for buildable
    /// kinds. **User-visible**, so written in the user's words: provenance
    /// (research section numbers, symbols) goes in a `//` comment beside the
    /// row, never in the string (Ruling AQ).
    ///
    /// **Not in the agreed contract** — added because "declared and honestly
    /// NOT generated" is only honest if the panel can say *why*, and the
    /// alternative was three dozen-odd reasons living in GDScript where they
    /// would drift from the engine that owns them (36 at the time this field
    /// was added; 34 after the M8 residual pass built Resource extraction
    /// site; 29 once the way graph closed the five that named it; 24 once
    /// M7's viewshed closed five more; 23 once border marker threaded
    /// territory in behind it, 2026-09-21; 22 once Battlefield read the
    /// battles the user draws; 19 once Portage labelled drainage basins and
    /// the Timeline's history gave Abandoned settlement and Ancient road their
    /// input, 2026-10-17). A dated count, not maintained here: the kind
    /// table's own test pins the buildable list (30 of 49). Purely additive.
    pub not_built: &'static str,
}

/// Research §29's full list — 15 Physical, 8 Transportation, 6 Economic,
/// 6 Military, 8 Religious/Cultural, 6 Historical = **49**, the same count
/// `LANDMARK_UI_DESIGN.md` §3 works from.
///
/// **One divergence from §29, disclosed rather than smoothed over.** §29 lists
/// *Battlefield* twice — once under Military, once under Historical — and a
/// key must be unique, so the Historical entry is keyed `battlefield_historic`
/// and labelled "Historic battlefield". The alternative was 48 rows and a
/// Historical family of five, which would silently contradict the design's own
/// per-family counts.
///
/// The class column is a **Category C** judgement: §23 gives examples, not a
/// mapping, and every assignment here is a Cartalith engineering choice.
#[rustfmt::skip]
pub fn kinds() -> &'static [LandmarkKindSpec] {
    use LandmarkClass as C;
    use LandmarkFamily as F;
    &[
        // ---------------- Physical (15) ----------------
        LandmarkKindSpec { key: "peak", label: "Peak", family: F::Physical, class: C::Regional, default_cap: 24, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "ridge", label: "Ridge", family: F::Physical, class: C::Regional, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-11-30 by `pool_saddle`: a col between two summits, from the corridor
        // field's pinch points, minus every cell Mountain pass accepts (the partition that
        // answers the 2026-11-12 refusal, "two landmarks on one spot").
        LandmarkKindSpec { key: "saddle", label: "Saddle", family: F::Physical, class: C::Local, default_cap: 16, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "cliff", label: "Cliff", family: F::Physical, class: C::Local, default_cap: 30, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "gorge", label: "Gorge", family: F::Physical, class: C::Regional, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        // GF-6 (`GEOLOGY_FIRST_SCOPE.md` §4.11): built on the soluble rock
        // GF-5's karst model dissolves (`pool_cave`). Its old `not_built`
        // reason ("nothing in it carves hollows, so a cave could only be
        // placed at random on limestone") is removed in the same change, as
        // §4.11 says; on a world without the karst model the detector reads
        // no `LandmarkInputs::karst` and reports `NoTerrain`, placing nothing.
        LandmarkKindSpec { key: "cave", label: "Cave", family: F::Physical, class: C::Local, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "waterfall", label: "Waterfall", family: F::Physical, class: C::Regional, default_cap: 40, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "spring", label: "Spring", family: F::Physical, class: C::Local, default_cap: 30, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "lake", label: "Lake", family: F::Physical, class: C::Regional, default_cap: 16, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "delta", label: "Delta", family: F::Physical, class: C::Regional, default_cap: 6, needs_viewshed: false, buildable: true,
            // Built 2026-11-12 by `natural_kinds::pool_delta`. The old reason (no per-cell
            // deposition map: `route_sediment` returns only a total) still holds, so this is a
            // delta SITE, not a sediment budget: a large river's mouth over a low coastal plain.
            not_built: "" },
        LandmarkKindSpec { key: "river_confluence", label: "River confluence", family: F::Physical, class: C::Local, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "volcanic_feature", label: "Volcanic feature", family: F::Physical, class: C::Regional, default_cap: 10, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "rock_formation", label: "Rock formation", family: F::Physical, class: C::Local, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "glacial_feature", label: "Glacial feature", family: F::Physical, class: C::Regional, default_cap: 10, needs_viewshed: false, buildable: true,
            // Built 2026-11-12 by `natural_kinds::pool_glacial`, reading the glacial pass's own
            // activation test instead of the Landform class refused below. The measurement stands:
            // (LANDMARK_GENERATION_SCOPE.md M8 residual, 2026-10-17):
            // `build_landform_field`'s cirque class with
            // `passes.glacial` off vs on, same seed, finds 1303/1303, 641/640,
            // 289/289 cells at 256x192 and 5283/5288, 2425/2431, 182/183 at
            // 512x384 (seeds 24601, 483920, 71077345), over 99 % the same
            // cells. The class is a cold-concave-hollow shape test the glacial
            // kernel barely moves, so reading it would place a glacial
            // landmark where no ice ever worked. `glacial_kernel` keeps no
            // per-cell record of where it carved; that record is the missing
            // input. The fjord module is coastal only.
            not_built: "" },
        // Class is Regional since 2026-11-12 (was Continental in research §23's table): a 200 km
        // exclusion against every other landmark would let this kind place only where nothing
        // else is. Built as "intact forest" (Potapov 2008), never as forest age.
        LandmarkKindSpec { key: "ancient_forest", label: "Ancient forest", family: F::Physical, class: C::Regional, default_cap: 8, needs_viewshed: false, buildable: true,
            not_built: "" },
        // ---------------- Transportation (8) ----------------
        LandmarkKindSpec { key: "mountain_pass", label: "Mountain pass", family: F::Transport, class: C::Regional, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-11-30 by `pool_river_crossing`: the lowest crossing of each navigable
        // river system (one per system). Declared before Ford and Bridge site so, under
        // cross-type competition, those two cannot also place on its spot.
        LandmarkKindSpec { key: "river_crossing", label: "River crossing", family: F::Transport, class: C::Local, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "ford", label: "Ford", family: F::Transport, class: C::Local, default_cap: 24, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "bridge_site", label: "Bridge site", family: F::Transport, class: C::Local, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "road_junction", label: "Road junction", family: F::Transport, class: C::Local, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "caravan_station", label: "Caravan station", family: F::Transport, class: C::Local, default_cap: 10, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-10-17 by `pool_portage` over `drainage_basins`, the
        // basin labelling the old reason ("no map of which basin each river
        // belongs to") named as missing.
        LandmarkKindSpec { key: "portage", label: "Portage", family: F::Transport, class: C::Local, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "harbour", label: "Harbour", family: F::Transport, class: C::Regional, default_cap: 16, needs_viewshed: false, buildable: true, not_built: "" },
        // ---------------- Economic (6) ----------------
        LandmarkKindSpec { key: "mine", label: "Mine", family: F::Economic, class: C::Local, default_cap: 24, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "quarry", label: "Quarry", family: F::Economic, class: C::Local, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "salt_works", label: "Salt works", family: F::Economic, class: C::Local, default_cap: 8, needs_viewshed: false, buildable: true,
            // Built 2026-11-12 by `natural_kinds::pool_salt_works` from climate and shore shape:
            // `build_resource_potentials` still has no coastal salt term (inland evaporite
            // basins only), which is why this reads a dry biome, a flat shore and sheltered water.
            not_built: "" },
        // Built from EXTRACTION_RESOURCES (timber, sulfur, alum) — the three
        // potentials Mine and Quarry do not read — via the same pool_resource
        // test those two use. See EXTRACTION_RESOURCES's own doc for why this
        // is not the duplicate the name suggests.
        LandmarkKindSpec { key: "resource_extraction_site", label: "Resource extraction site", family: F::Economic, class: C::Local, default_cap: 16, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "market_site", label: "Market site", family: F::Economic, class: C::Local, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "trade_depot", label: "Trade depot", family: F::Economic, class: C::Local, default_cap: 10, needs_viewshed: false, buildable: true, not_built: "" },
        // ---------------- Military (6) ----------------
        LandmarkKindSpec { key: "fort", label: "Fort", family: F::Military, class: C::Regional, default_cap: 16, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "watchtower", label: "Watchtower", family: F::Military, class: C::Local, default_cap: 20, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "fortified_pass", label: "Fortified pass", family: F::Military, class: C::Regional, default_cap: 8, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "fortified_crossing", label: "Fortified crossing", family: F::Military, class: C::Local, default_cap: 8, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "battlefield", label: "Battlefield", family: F::Military, class: C::Cultural, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "border_marker", label: "Border marker", family: F::Military, class: C::Cultural, default_cap: 16, needs_viewshed: true, buildable: true, not_built: "" },
        // ---------------- Religious / cultural (8) ----------------
        // Shrine, Sacred grove, Sacred mountain and Ceremonial site were built 2026-11-12 as a
        // faction's faith reading a physical kind's feature as sacred (research §26):
        // `cultural_kinds::pool_interpreted`. Each needs `LandmarkInputs::faiths` and the territory
        // raster, and reports `NoTerrain` without them.
        LandmarkKindSpec { key: "shrine", label: "Shrine", family: F::Cultural, class: C::Local, default_cap: 30, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-12-06 (Ruling IW CL-1, `raised_kinds::pool_temple`): the extra-urban sanctuary a
        // monument-building faith raises for a patron city, clear of every town (the in-town building
        // stays the City Viewer's, Ruling CY item 1). Labelled Temple, Abbey or Monastery by siting
        // mode (Q11, `Landmark::label`). Runs only with `LandmarkInputs::cultural_kinds`.
        LandmarkKindSpec { key: "temple", label: "Temple", family: F::Cultural, class: C::Cultural, default_cap: 16, needs_viewshed: true, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "sacred_grove", label: "Sacred grove", family: F::Cultural, class: C::Cultural, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "sacred_mountain", label: "Sacred mountain", family: F::Cultural, class: C::Cultural, default_cap: 6, needs_viewshed: true, buildable: true, not_built: "" },
        // Built 2026-12-06 (Ruling IW CL-2, `raised_kinds::pool_tomb`): the founder of a city, the name
        // generated from the city's `tid` in its faction's culture and flagged as generated (Q2).
        LandmarkKindSpec { key: "tomb", label: "Tomb", family: F::Cultural, class: C::Cultural, default_cap: 12, needs_viewshed: true, buildable: true, not_built: "" },
        // Built 2026-12-06 (Ruling IW CL-3, `raised_kinds::pool_monument`): on a past drawn battle's cell,
        // raised by the side that held the field in the territory recorded at its end (Q4, Q5). The
        // outcome stays free text (SP-4 section 5) and is never read.
        LandmarkKindSpec { key: "monument", label: "Monument", family: F::Cultural, class: C::Cultural, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "ceremonial_site", label: "Ceremonial site", family: F::Cultural, class: C::Cultural, default_cap: 10, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-12-06 (Ruling IW CL-4, `raised_kinds::pool_pilgrimage`): each faith promotes one
        // sacred place already placed this run to the one its towns travel to. **Declared after
        // Ceremonial site on purpose** (design N4): every sacred kind it may promote is placed before it.
        LandmarkKindSpec { key: "pilgrimage_site", label: "Pilgrimage site", family: F::Cultural, class: C::Cultural, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        // ---------------- Historical (6) ----------------
        // Built 2026-11-12 by `temporal_kinds::pool_ruin`, reading the collapse flags
        // `project_bridge` now persists (`TimelineYearDto::collapse_flags`), which was the missing
        // piece. Walled ruins are Destroyed fortress; the two partition `LandmarkHistory::ruins`.
        LandmarkKindSpec { key: "ruin", label: "Ruin", family: F::Historical, class: C::Regional, default_cap: 20, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-10-17: both read `LandmarkInputs::history`
        // (`LandmarkHistory::from_timeline`), the Timeline read their old
        // reasons said the generator lacked.
        LandmarkKindSpec { key: "abandoned_settlement", label: "Abandoned settlement", family: F::Historical, class: C::Local, default_cap: 12, needs_viewshed: false, buildable: true, not_built: "" },
        LandmarkKindSpec { key: "ancient_road", label: "Ancient road", family: F::Historical, class: C::Regional, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        // Research §29 lists Battlefield under both Military and Historical; keyed apart so the
        // table has 49 unique rows. Built 2026-11-12: a drawn battle that ended before the
        // present year (`LandmarkHistory::now_year`); Battlefield keeps the rest.
        LandmarkKindSpec { key: "battlefield_historic", label: "Historic battlefield", family: F::Historical, class: C::Cultural, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-11-12 from the walled half of the persisted collapse flags, not from outcome
        // text (which stays free text, SP-4 §5): a settlement recorded fortified and in ruins.
        LandmarkKindSpec { key: "destroyed_fortress", label: "Destroyed fortress", family: F::Historical, class: C::Regional, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
        // Built 2026-11-12 on a stated, overrulable definition (`temporal_kinds::pool_historic_crossing`):
        // a river a recorded way crossed and no live way crosses.
        LandmarkKindSpec { key: "historic_crossing", label: "Historic crossing", family: F::Historical, class: C::Local, default_cap: 8, needs_viewshed: false, buildable: true, not_built: "" },
    ]
}

/// The spec for one key, or `None` if the key is not in [`kinds`].
///
/// A linear scan of a small table (it is not on a hot path). `None` is the honest answer for a key
/// written by a build with a different table; callers must treat it as "unknown kind", never as a
/// default spec (compare [`LandmarkSettings::cap`], which falls back to `0` for this reason).
pub fn kind_spec(key: &str) -> Option<&'static LandmarkKindSpec> {
    kinds().iter().find(|k| k.key == key)
}

// ===========================================================================
// §22 — the landmark record
// ===========================================================================

/// Research §22's object model, restricted to the fields this pass can fill
/// honestly. The bases it does **not** carry (`geological_basis`,
/// `ecological_basis`, `visibility_score`, `political_associations`,
/// `historical_state`) are absent rather than zeroed, because a zero in a
/// suitability model is a claim and "we did not measure this" is not.
#[derive(Clone, Debug, PartialEq)]
pub struct Landmark {
    /// Sequential within one [`generate`] call, from 1. Deterministic, because
    /// the emission order is — and **that is all it is**: a position in
    /// [`LandmarkResult::landmarks`]. It moves when a cap moves, when a kind
    /// is disarmed, and when a filter changes the list, so nothing outside
    /// one run's own list may store it. Store [`key`](Self::key) instead.
    pub id: u64,
    /// A [`LandmarkKindSpec::key`].
    pub kind: String,
    pub class: LandmarkClass,
    pub x: usize,
    pub y: usize,
    /// **Metres above sea level**, using the same `metersPerUnit` anchoring as
    /// the Sample and Measure panels: `(field - sea) / (1 - sea) * peak_m`.
    pub elevation: f64,
    /// `0..1` suitability — §17's weighted sum of normalised terms, divided by
    /// the weight of the terms that were actually measurable.
    pub score: f64,
    /// `0..1` emergent importance — §24. Never a random rarity roll.
    pub importance: f64,
    /// §22's `causal_chain`, ordered cause → consequence → landmark, with the
    /// real measured values in it. The last element is the type's own label.
    pub causal: Vec<String>,
    /// §27's `seed_L = Hash(worldSeed, featureID, landmarkClass,
    /// generationVersion)`. Stable for a given world and cell across runs and
    /// across cap changes; it is what a later cultural or naming pass should
    /// derive from, never the [`id`](Self::id).
    pub seed: u64,
    /// The label this one placement is shown under when it is not its kind's
    /// [`LandmarkKindSpec::label`]: a Temple's siting mode, `Abbey` or
    /// `Monastery` (Ruling IW, Q11: separate labels by siting mode). `None` for
    /// every other kind and for a Precinct temple, which is the kind's own label.
    /// Never a stand-in: absent means "the kind's label", nothing else.
    pub label: Option<String>,
    /// The proper name this landmark commemorates, when it commemorates one: a
    /// Tomb's **generated** founder (Ruling IW, Q2; the chain says it was
    /// generated) or a Monument's battle. `None` for every other kind, and for a
    /// Monument whose battle is unnamed (the name then falls back to Ruling EI's
    /// type-and-place rule rather than inventing one).
    pub figure: Option<String>,
}

impl Landmark {
    /// **The stable identity.** `"<kind>@<x>,<y>"` — e.g. `"waterfall@120,64"`.
    ///
    /// Composed from three members this record already carries, so no field
    /// was added for it and there is exactly one home for the value. What it
    /// survives, and why:
    ///
    /// * **A regenerate of the same world at the same seed.** Every detector
    ///   reads the field and emits a candidate *per cell*; the walk is sorted
    ///   by score with the cell index as the total tie-break. Same field, same
    ///   settings, same cells — `two_runs_of_the_same_world_are_identical`
    ///   already asserts the whole list, so it holds a fortiori for the key.
    /// * **A cap change.** The kind and the cell do not move when the cap
    ///   does; only how many of them there are. That is the same property
    ///   [`landmark_seed`] is built for and
    ///   `a_landmark_seed_survives_a_cap_change` measures — and note that
    ///   that test **already identifies a landmark across two runs by
    ///   `(kind, x, y)`**, which is this key. This method names what the code
    ///   was doing anyway.
    /// * **A kind being disarmed.** A disarmed kind's rows leave the list;
    ///   the survivors keep their kind and their cell. (With
    ///   [`LandmarkSettings::cross_type_competition`] on, a disarm frees the
    ///   shared spacing field and *other* kinds may then place where they
    ///   could not before — that changes which landmarks exist, not the key
    ///   of one that still does.)
    ///
    /// It is unique within a run, which is asserted rather than argued:
    /// `the_stable_key_is_unique_within_a_run` measures it on a real world,
    /// including with every class radius at zero — the one setting that
    /// disables the spacing field that would otherwise enforce it.
    ///
    /// **Not [`seed`](Self::seed), which is not an identity.**
    /// [`landmark_seed`] takes no `kind`, so two same-class kinds placed at
    /// one cell hash to the same number. It is a stable *stream seed* for a
    /// naming or cultural pass, which is what its own doc claims and all it
    /// claims. Widening it would change generated output and needs an owner
    /// ruling; the key above needs neither, which is why it is the one built.
    pub fn key(&self) -> String {
        format!("{}@{},{}", self.kind, self.x, self.y)
    }
}

// ===========================================================================
// The funnel — §5 of the UI design
// ===========================================================================

/// Which of the limits actually bound a kind. The one field the owner's brief
/// is entirely about.
///
/// Why it exists: a kind that places fewer than its cap leaves the owner asking which control to
/// move. Each value names the one that will or will not help (cap slider, Crowding, or nothing,
/// because the world cannot hold more). It is derived from the funnel's counters; it must never be guessed when the counters are
/// unknown (that is [`LandmarkLimit::Unrecorded`]'s job).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandmarkLimit {
    /// The cap was the binding constraint — `placed == cap`. Dragging the
    /// slider right will produce more.
    AtCap,
    /// The exclusion radius rejected the rest. Dragging right will not help;
    /// lowering Crowding will.
    Spacing,
    /// Every candidate failed this type's own physical requirements or scored
    /// below the floor — or the input the type needs is not present at all.
    NoTerrain,
    /// The candidate pool was exhausted before either the cap or spacing bound
    /// it. The world is too small or too coarse for more of this type.
    Candidates,
    /// The type is armed off, or its cap is zero. Nothing was attempted.
    Disarmed,
    /// The type is declared but not generated by this engine — see
    /// [`LandmarkKindSpec::not_built`].
    NotBuildable,
    /// **The counters are not known**, and this says so instead of picking a
    /// reason that looks like one.
    ///
    /// [`generate`] never produces it — every path there ends on one of the
    /// six above, which is why adding this variant changes no generated
    /// output. It exists for a [`LandmarkResult`] rebuilt from a project
    /// archive (`cartalith-godot`'s `project_bridge.rs`,
    /// `entities/landmarks.json`) for a kind that archive carries no funnel
    /// for — a document written by a build whose [`kinds`] table differed.
    /// The placements for that kind are equally absent, so `candidates`,
    /// `placed` and every reject bucket are `0` and the funnel's own identity
    /// still closes; the one thing that would have to be invented is *why*,
    /// and this is that answer written out.
    ///
    /// The alternative was [`NoTerrain`](Self::NoTerrain), which reads as
    /// "every candidate failed" — a measurement nobody took.
    Unrecorded,
}

impl LandmarkLimit {
    /// The one-word token the dock draws after the placed count
    /// (`LANDMARK_UI_DESIGN.md` §2.2). All wording beyond this is the
    /// caller's, the same division `explain_settlement` already draws.
    pub fn as_str(self) -> &'static str {
        match self {
            // **Machine keys, not display words**, and the distinction cost a
            // real defect before it was fixed.
            //
            // These first shipped as `"at cap"`, `"no terrain"`, `"off"` and
            // `"not generated"` -- the words a user reads. The shell compares
            // this token against `"at_cap"` to decide whether to draw a row's
            // second line in accent, per the panel's own §2.2 rule that "a
            // panel where nothing is at cap has no accent on any second line".
            //
            // The mismatch failed in the worst available way: the printed word
            // still read correctly, because the shell falls back to echoing an
            // unrecognised token, so the row LOOKED right while the accent and
            // its whole tooltip were silently dead -- measured at 0 of 11
            // at-cap rows accented. Caught by `_landmark_probe.gd`, which
            // asserts the styling rather than the text.
            //
            // Wording belongs to the shell, which owns `LM_LIMIT_WORD` and
            // would own localisation; the wire format belongs here and is
            // stable. `as_str()` was doing both jobs and could only do one.
            LandmarkLimit::AtCap => "at_cap",
            LandmarkLimit::Spacing => "spacing",
            LandmarkLimit::NoTerrain => "no_terrain",
            LandmarkLimit::Candidates => "candidates",
            LandmarkLimit::Disarmed => "disarmed",
            LandmarkLimit::NotBuildable => "not_buildable",
            LandmarkLimit::Unrecorded => "unrecorded",
        }
    }

    /// Every variant, the way [`LandmarkClass::all`] already does it —
    /// **seven**. It is a hand-written list, so it can fall behind the enum;
    /// `every_limit_token_round_trips` is the guard, and what it actually
    /// catches is worth stating exactly rather than generally. Adding an
    /// eighth variant **stops that test compiling** (its `match` over this
    /// array's item type is exhaustive), and adding it here as well then
    /// fails the test's literal length assertion until that is moved too. So
    /// a new variant cannot land without a reader standing in this function.
    /// What it does not catch on its own is a variant given a token and never
    /// added to this array: the arithmetic still agrees with itself. That is
    /// why the list is three lines above the assertion rather than elsewhere.
    pub fn all() -> [LandmarkLimit; 7] {
        [
            LandmarkLimit::AtCap,
            LandmarkLimit::Spacing,
            LandmarkLimit::NoTerrain,
            LandmarkLimit::Candidates,
            LandmarkLimit::Disarmed,
            LandmarkLimit::NotBuildable,
            LandmarkLimit::Unrecorded,
        ]
    }

    /// The inverse of [`as_str`](Self::as_str) — the wire format read back,
    /// for `project_bridge.rs`'s `entities/landmarks.json`.
    ///
    /// `None` for a token this build does not know, which the archive reader
    /// turns into [`Unrecorded`](Self::Unrecorded) rather than a guess.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().into_iter().find(|l| l.as_str() == key)
    }
}

/// The "why fewer than I asked for" arithmetic, per kind, from the last run —
/// `LANDMARK_UI_DESIGN.md` §5's popover.
///
/// **The counters are the product, not a debug aid.** The identity
///
/// ```text
/// candidates == rejected_constraint + rejected_score + rejected_spacing
///             + rejected_cap + placed
/// ```
///
/// holds for every funnel this module emits, and is asserted in
/// `funnel_arithmetic_closes_on_every_kind`.
///
/// ## Why there is a fifth bucket
///
/// There were four. When the **cap** bound, the walk over the score-sorted
/// survivors stopped and every candidate it never reached was counted in
/// `rejected_score`. That was arguable — the list is score-sorted, so an
/// unreached candidate is by construction at or below the last placed one's
/// score, and the cap does raise the effective floor to exactly that value.
///
/// It was also wrong for this popover's one job. §5 exists to answer *"why
/// fewer than I asked for"*, and when the cap binds the honest answer is **you
/// got exactly what you asked for** — nothing was rejected for being unsuitable.
/// Folding those into `rejected_score` made the popover report a quality
/// judgement the generator never made: a row reading `rejected by score: 3`
/// when the truth is `3 more would have fit, you capped at 24`. Two different
/// sentences, and the owner's whole question is which one is true.
///
/// So `rejected_score` now carries exactly one meaning — **scored below the
/// floor** — and `rejected_cap` carries **passed everything and the cap ran
/// out**. The distinction is visible in the popover and in `limit`.
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkFunnel {
    pub kind: String,
    /// How many cells entered the funnel for this kind.
    pub candidates: usize,
    /// Failed a hard physical requirement (§2.1) — the constraint block
    /// §7 writes out longhand for a waterfall.
    pub rejected_constraint: usize,
    /// Scored below the floor, and nothing else. See the note above.
    pub rejected_score: usize,
    /// Lost to an exclusion radius (§16).
    pub rejected_spacing: usize,
    /// Passed every constraint and every spacing test, and would have been
    /// placed — the cap ran out first. **This is the bucket that means the
    /// user got what they asked for**, not that anything was found wanting.
    pub rejected_cap: usize,
    /// The cap in force for this kind on this run.
    pub cap: usize,
    pub placed: usize,
    /// Which of the limits actually bound this kind.
    pub limit: LandmarkLimit,
}

impl LandmarkFunnel {
    /// A funnel for a kind that was never run — disarmed, not buildable, or
    /// missing its input.
    fn empty(kind: &str, cap: usize, limit: LandmarkLimit) -> Self {
        LandmarkFunnel {
            kind: kind.to_string(),
            candidates: 0,
            rejected_constraint: 0,
            rejected_score: 0,
            rejected_spacing: 0,
            rejected_cap: 0,
            cap,
            placed: 0,
            limit,
        }
    }

    /// The identity this module guarantees. Public so a caller can assert it
    /// too rather than trusting this file.
    ///
    /// `candidates` equals the four rejection buckets plus `placed`: every candidate that entered the
    /// funnel ended in exactly one place. A `false` means a candidate was counted twice or lost, which
    /// is a bug in the pass, never a world that happens to be unusual. It does not check `cap`/`limit`.
    pub fn closes(&self) -> bool {
        self.candidates
            == self.rejected_constraint
                + self.rejected_score
                + self.rejected_spacing
                + self.rejected_cap
                + self.placed
    }
}

// ===========================================================================
// Rejected candidates — the funnel's coordinates
// ===========================================================================

/// Why a candidate that reached the ranked walk did not become a placement.
///
/// **Three, not four.** [`LandmarkFunnel::rejected_constraint`] has no member
/// here and deliberately never will: that bucket is counted per *scanned cell*
/// inside each detector, so its "reason" is "this cell is not a waterfall" and
/// its population is the land raster. Measured at the shell's default
/// 2048×1311 it runs to millions — see [`LandmarkReject`]'s own note. The
/// three below are the ones the ranked walk sees, and they are exactly the
/// ones where the answer is actionable: raise the cap, change the spacing, or
/// lower the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandmarkRejectReason {
    /// Scored below [`SCORE_FLOOR`]. With the shipped floor of `0.0` this is
    /// unreachable by construction — kept because the floor is the one knob a
    /// calibration pass would turn, and a reason that appears the day it moves
    /// is better than one added then.
    Score,
    /// Fell inside a placed landmark's exclusion radius (§16). The one reason
    /// that carries [`LandmarkReject::needs_crowding`].
    Spacing,
    /// Passed every constraint and every spacing test, and the cap ran out
    /// first — [`LandmarkFunnel::rejected_cap`]'s own meaning. **These are the
    /// rows that say "you got what you asked for"**, not that anything was
    /// found wanting.
    Cap,
}

impl LandmarkRejectReason {
    /// The machine key, on the same wire-format-not-wording rule
    /// [`LandmarkLimit::as_str`] states at length: the shell owns the words.
    pub fn as_str(self) -> &'static str {
        match self {
            LandmarkRejectReason::Score => "score",
            LandmarkRejectReason::Spacing => "spacing",
            LandmarkRejectReason::Cap => "cap",
        }
    }
}

/// One candidate the pass offered and did not place: **where it is, and why it
/// lost**.
///
/// `LARGE_ITEM_RULINGS.md`'s Landmark-funnel row asks for "a rejected-candidate
/// coordinate list". A coordinate alone would be a worse diagnostic than the
/// scalar it supplements — a dot that cannot say why it is a dot — so every row
/// carries its [`reason`](Self::reason), and a spacing rejection additionally
/// carries the number that would undo it.
///
/// ## Why the list is capped, and why that is not a compromise
///
/// [`REJECT_LIST_MAX_PER_KIND`] bounds the rows retained per kind. Two reasons,
/// and the first is a measured hazard rather than a tidiness argument:
///
/// 1. **This list crosses the gdext boundary.** Without `experimental-threads`
///    every `Dictionary`/`Array`/`GString` operation routes through
///    `ensure_main_thread()`, and a per-candidate payload marshalled from a
///    worker is precisely the shape that froze this app once already (the POI
///    pass, 4.14 s → 0.39 s once the payload was made primitive). `rejected_cap`
///    is unbounded by construction — set a cap of 1 on a kind with 40 000
///    candidates and 39 999 of them are "rejected by the cap" — so an unbounded
///    list is a freeze waiting for one slider drag.
/// 2. **The walk is score-sorted**, so retaining the *first* N per kind retains
///    the N best-scoring near-misses. Those are the ones the question is about;
///    the ten-thousandth-ranked cliff is not a fact anybody wants drawn.
///
/// Nothing is hidden by the cap: [`LandmarkFunnel`]'s counters are unchanged and
/// still carry the true totals, so a caller can always say "showing 256 of
/// 39 999" from data it already has. That is why no `truncated` field was added
/// here — it would be a third copy of a number the funnel already owns.
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkReject {
    /// [`LandmarkKindSpec::key`]. A `&'static str` rather than the `String`
    /// [`Landmark::kind`] and [`LandmarkFunnel::kind`] use, on purpose: those
    /// are one row per *placement* and one per *kind*, this is one row per
    /// *rejected candidate*, and a heap allocation per row is a cost the other
    /// two do not pay. The keys are `'static` in [`kinds`] already.
    pub kind: &'static str,
    /// Grid cell, the same space [`Landmark::x`]/[`Landmark::y`] use — the
    /// overlay must draw these with `_cell_to_screen`, not `_point_to_screen`.
    pub x: usize,
    pub y: usize,
    /// The §17 suitability this candidate scored, `0..1`. Comparable with
    /// [`Landmark::score`] within a kind, which is what makes "it was nearly
    /// good enough" a statement rather than a feeling.
    pub score: f64,
    pub reason: LandmarkRejectReason,
    /// **The smallest [`LandmarkSettings::crowding`] at which this candidate
    /// would have cleared the ring that blocked it.** `None` for every reason
    /// but [`LandmarkRejectReason::Spacing`], and `None` when the blocking
    /// landmark sits on this very cell, where no finite crowding helps.
    ///
    /// Higher crowding packs *tighter* (the radius is divided by it), so this
    /// is always greater than the crowding in force. It may exceed
    /// `crowding`'s own `3.0` ceiling, and is deliberately **not** clamped to
    /// it: a value of `7.4` is the honest answer "not at any setting", and
    /// clamping would turn that into the false answer "set it to 3".
    pub needs_crowding: Option<f64>,
}

/// How many rejected candidates are retained per kind, best-scoring first.
///
/// **Category C** — an engineering bound, not a modelling one. Sized so that
/// all 20 buildable kinds together stay in the low thousands of rows: enough
/// that a map at fit zoom shows the shape of the competition, few enough that
/// the boundary crossing stays in the sub-millisecond band the measurement in
/// [`LandmarkReject`]'s note is about. See that note for why a bound exists at
/// all.
pub const REJECT_LIST_MAX_PER_KIND: usize = 256;

// ===========================================================================
// Settings — the cap table
// ===========================================================================

/// Default exclusion radius per class, in km, at `crowding == 1.0`.
///
/// **Category C.** §16 asks for `r = f(class, importance, terrain, region)`
/// and gives a four-step ladder in words, not numbers. The Regional figure is
/// the one the design's own artboards draw (`Dock.dc.html`, `TypeRow.dc.html`,
/// `Phone.dc.html`, `WhyFewer.dc.html` all read "a regional landmark keeps
/// 34 km clear"), so the shipped default and the drawn one agree; the other
/// three are a ladder around it.
pub const DEFAULT_CLASS_RADIUS_KM: [f64; 4] = [200.0, 34.0, 10.0, 6.0];

/// **Category C.** The suitability a candidate must reach to be placed at all,
/// on §17's `0..1` scale.
///
/// **Zero, and that is a decision rather than an oversight.** Two independent
/// reasons:
///
/// 1. §30 has no suitability-rejection step. Step 6 rejects on physical
///    constraints, step 8 on spacing; step 7 only *ranks*. A score floor is
///    this port's own addition, not the research's.
/// 2. The terms are normalised over the candidate pool with
///    [`analysis::normalise`], so the pool's weakest candidate scores exactly
///    `0.0` on every term **by construction**. Any positive floor therefore
///    rejects it as a matter of arithmetic, not of quality — and on a pool of
///    two strong candidates it would reject one of them outright.
///
/// It is kept as a named constant rather than deleted because it is the one
/// place a later calibration pass would add a quality gate, and because
/// [`LandmarkFunnel::rejected_score`] still carries the candidates that lost
/// the ranked competition once the cap ran out.
pub const SCORE_FLOOR: f64 = 0.0;

/// The generator version that goes into §27's seed hash. **Bump this when a
/// change to this file should legitimately move existing landmarks** — that is
/// what §27's "permitting versioned generator changes" is for.
pub const GENERATOR_VERSION: u64 = 1;

/// Everything the panel writes. One [`LandmarkStore`] holds one of these.
///
/// The user's choices only, none of them derived from the world: per-kind caps and armed flags,
/// Crowding, per-class radii and the cross-type switch. Why it is a plain value: it is saved with the
/// project and compared in tests. Its lookups tolerate a missing key (a blob saved before a kind
/// existed) and never panic; it must never hold anything a run computes.
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkSettings {
    /// Per-kind maximum. Keyed by [`LandmarkKindSpec::key`].
    pub caps: BTreeMap<String, u32>,
    /// Per-kind armed flag. Kept **separate from the cap** although the drawn
    /// control is one slider whose zero stop reads `off`
    /// (`LANDMARK_UI_DESIGN.md` §2.1): a user who switches a type off briefly
    /// gets their tuned number back. `ScatterRule` keeps `enabled` and
    /// `density` apart for the identical reason.
    pub armed: BTreeMap<String, bool>,
    /// `0..3`, `1.0` default. **Higher packs tighter** — the same sense
    /// `ScatterRule::density` already uses ("Above 1 packs tighter"). The
    /// class radius is *divided* by it.
    pub crowding: f64,
    /// Indexed by [`LandmarkClass::index`].
    pub class_radius_km: [f64; 4],
    /// `true`: one exclusion field over every type, so a dense Physical family
    /// genuinely crowds out the Religious one — §16's own intent. `false`:
    /// per-type fields, and the families stop interacting.
    pub cross_type_competition: bool,
}

impl Default for LandmarkSettings {
    /// Every kind at its [`LandmarkKindSpec::default_cap`]; **armed exactly
    /// when the kind is buildable**, since arming a type this engine does not
    /// generate would promise a run that cannot happen.
    fn default() -> Self {
        let mut caps = BTreeMap::new();
        let mut armed = BTreeMap::new();
        for k in kinds() {
            caps.insert(k.key.to_string(), k.default_cap);
            armed.insert(k.key.to_string(), k.buildable);
        }
        LandmarkSettings {
            caps,
            armed,
            crowding: 1.0,
            class_radius_km: DEFAULT_CLASS_RADIUS_KM,
            cross_type_competition: true,
        }
    }
}

impl LandmarkSettings {
    /// The cap in force for a key, falling back to the spec default when the
    /// map has no row (a settings blob saved before the key existed).
    pub fn cap(&self, key: &str) -> u32 {
        if let Some(v) = self.caps.get(key) {
            return *v;
        }
        kind_spec(key).map(|k| k.default_cap).unwrap_or(0)
    }

    /// Whether a key is armed, falling back to "armed iff buildable".
    ///
    /// The fallback mirrors [`LandmarkSettings::default`], so a project saved before a kind existed
    /// gets the same arming a fresh one would; an unknown key reads `false`, never armed.
    pub fn is_armed(&self, key: &str) -> bool {
        if let Some(v) = self.armed.get(key) {
            return *v;
        }
        kind_spec(key).map(|k| k.buildable).unwrap_or(false)
    }

    /// Stores `cap` for `key` without validating either. An unknown key is stored
    /// and ignored, and a cap of 0 reads as `Disarmed` through `skipped_limit`
    /// (the slider's own off stop).
    pub fn set_cap(&mut self, key: &str, cap: u32) {
        self.caps.insert(key.to_string(), cap);
    }

    /// Arms or disarms `key`. Arming a kind this engine does not build has no
    /// effect on the output: `generate` still reports it `NotBuildable`.
    pub fn set_armed(&mut self, key: &str, armed: bool) {
        self.armed.insert(key.to_string(), armed);
    }

    /// [`crowding`](Self::crowding) exactly as [`radius_km`](Self::radius_km)
    /// applies it: clamped to `[0.05, 3.0]`, and `1.0` for a non-finite value.
    ///
    /// A literal zero would send the radius to infinity and take the whole map
    /// with it, and `NaN` from a mis-parsed settings blob would collapse the
    /// spacing bucket grid — the exact hazard reference v1.27 hardened
    /// `ScatterRule::spacing` against.
    ///
    /// Public, and one copy, because [`LandmarkReject::needs_crowding`] has to
    /// answer "what would this have to be" against the value that was actually
    /// in force. A second clamp there could disagree with this one, and a
    /// diagnostic that disagrees with the pass it is diagnosing is worse than
    /// none.
    pub fn crowding_in_force(&self) -> f64 {
        if self.crowding.is_finite() { self.crowding.clamp(0.05, 3.0) } else { 1.0 }
    }

    /// The exclusion radius in km for one class, after Crowding.
    ///
    /// `class_radius_km / crowding_in_force()`, so higher Crowding packs tighter. A non-finite or
    /// non-positive base radius reads `0.0` (no exclusion), never a negative or NaN radius that would
    /// poison the spacing grid. The shipped bases are [`DEFAULT_CLASS_RADIUS_KM`].
    pub fn radius_km(&self, class: LandmarkClass) -> f64 {
        let base = self.class_radius_km[class.index()];
        let base = if base.is_finite() && base > 0.0 { base } else { 0.0 };
        base / self.crowding_in_force()
    }
}

// ===========================================================================
// The result, and the store
// ===========================================================================

/// One run's output.
///
/// What the panel reads after a run: the placements, the per-kind funnel that explains them, the
/// reject list that explains the funnel, and how long it took. `seconds` is wall-clock, so two runs
/// of the same inputs differ in it; it must never be compared or hashed when checking determinism.
#[derive(Clone, Debug, PartialEq)]
pub struct LandmarkResult {
    pub landmarks: Vec<Landmark>,
    /// One entry per row of [`kinds`], **in table order**, so the panel can
    /// walk its rows and this list together. Kinds that were never run carry
    /// zeros and the reason.
    pub funnels: Vec<LandmarkFunnel>,
    /// The candidates this run offered and did not place, in the order the
    /// ranked walk met them — so within a kind, best-scoring first. Capped per
    /// kind at [`REJECT_LIST_MAX_PER_KIND`]; [`funnels`](Self::funnels) keeps
    /// the true totals. See [`LandmarkReject`] for why both exist.
    ///
    /// **Empty is "this result carries no reject rows", never "nothing was
    /// rejected"** — `funnels` answers the second question and is always
    /// populated. Two results are legitimately empty here: one from
    /// `all_skipped`, whose own comment says why, and one restored from a
    /// project archive, which does not carry the list at all (see
    /// `project_bridge.rs`'s `LandmarkRunDto`).
    pub rejects: Vec<LandmarkReject>,
    /// Wall-clock seconds, for the `LAST RUN` note.
    pub seconds: f64,
}

impl LandmarkResult {
    /// The funnel row for `key`, or `None` for a key outside the kind table. Every
    /// table kind has a row, even in an all-skipped result.
    pub fn funnel(&self, key: &str) -> Option<&LandmarkFunnel> {
        self.funnels.iter().find(|f| f.kind == key)
    }

    /// How many landmarks of `key` were placed; 0 for an unknown key. Reads the
    /// funnel, so it agrees with `funnel(key).placed` by construction.
    pub fn placed(&self, key: &str) -> usize {
        self.funnel(key).map(|f| f.placed).unwrap_or(0)
    }

    /// `(armed_count, placed_count)` for one family — the collapsed group
    /// header of `LANDMARK_UI_DESIGN.md` §3.2.
    ///
    /// A kind counts as armed only when it is armed, has a non-zero cap *and* is buildable, so the
    /// header never claims a kind the engine cannot generate. `placed` counts every kind of the
    /// family, from the funnel. It reads the result and settings given, never the store's own.
    pub fn family_summary(&self, family: LandmarkFamily, settings: &LandmarkSettings) -> (usize, usize) {
        let mut armed = 0usize;
        let mut placed = 0usize;
        for k in kinds().iter().filter(|k| k.family == family) {
            if settings.is_armed(k.key) && settings.cap(k.key) > 0 && k.buildable {
                armed += 1;
            }
            placed += self.placed(k.key);
        }
        (armed, placed)
    }
}

/// The store the shell holds: the settings the panel writes, and the last
/// run's result the panel reads.
///
/// It lives here rather than in `cartalith-godot` for the reason
/// `ARCHITECTURE.md` gives generally and `LANDMARK_UI_DESIGN.md` §9.2 gives
/// specifically: the panel must not own the vocabulary, or the 49 keys, ranges
/// and labels get hardcoded a second time on the GDScript side and drift.
#[derive(Clone, Debug, Default)]
pub struct LandmarkStore {
    pub settings: LandmarkSettings,
    /// `None` until the first run. The panel's second line reads `—` then, not
    /// `0 placed`: never having run and having placed nothing are different
    /// claims.
    ///
    /// **A second writer since owner ruling 10 (2026-09-06):** opening a
    /// project restores it from `entities/landmarks.json`
    /// (`cartalith-godot`'s `project_bridge.rs`, `LandmarksDoc`), so `Some`
    /// no longer implies that [`run`](LandmarkStore::run) was called in this
    /// session. What it implies is unchanged and is the thing readers depend
    /// on — these placements belong to the world currently loaded.
    pub last: Option<LandmarkResult>,
    /// `OUTSTANDING_WORK.md`'s *"Nothing tells the user a landmark result
    /// predates their icons"* row: since owner ruling 14 (2026-09-06) a
    /// hand-placed icon can move where a landmark would be sited, but
    /// `invalidate()` is deliberately NOT called for an icon edit (see that
    /// method's own doc comment) — so `last` can go stale relative to the
    /// icons on the map with nothing recording it. This is that record.
    ///
    /// Set by [`mark_icon_committed`](LandmarkStore::mark_icon_committed),
    /// which a caller reaches only for a **committed** placement (one real
    /// icon actually added), never for a mid-drag sample that placed nothing
    /// — the brush can sample up to `ICON_BRUSH_MAX_DARTS` times per stroke,
    /// and this flag is cheap enough that setting it redundantly costs
    /// nothing, but it is only ever set from an add that happened. Cleared by
    /// [`run`](LandmarkStore::run) (a fresh result cannot predate anything)
    /// and by [`invalidate`](LandmarkStore::invalidate) (once `last` is
    /// `None` there is no standing result left to call stale).
    pub icon_placed_since_run: bool,
    /// **Ruling AT's refined viewshed**: the last result of the manual
    /// "refine viewshed for the current view" action, or `None` for never
    /// refined. Persisted in `entities/landmarks.json`
    /// (`SAVEFILE_COMPAT.md` Â§9.8) as an optional member.
    ///
    /// **Deliberately NOT cleared by [`invalidate`](LandmarkStore::invalidate).**
    /// The ruling says a regenerate or a sculpt marks the result *stale and
    /// falls back to the coarse one*, not that it is deleted: it must still be
    /// there to be reported "stale" and saved. What makes it stale is not an
    /// event but a **content key** over the inputs it was computed from
    /// ([`RefinedViewshed::status`]), so a stale result can never be consumed
    /// whichever path changed the world, and no call site has to remember to
    /// flag it. The shell clears it only when a different project is loaded
    /// (`load_save`), where the old one has nothing to be stale *of*.
    pub refined_view: Option<RefinedViewshed>,
}

impl LandmarkStore {
    /// An empty store with no last result; the same as `Default`.
    ///
    /// Default settings (every buildable kind armed at its default cap), no run and no refined
    /// viewshed. Exists so callers read as intent; it must never gain an initial state that differs
    /// from `Default`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the pass and retain the result.
    ///
    /// The store's own [`refined_view`](Self::refined_view) is lent to the
    /// pass when it is `Some`, and [`Derived::build`] applies it only if it is
    /// fresh against `inputs`; otherwise whatever `inputs.refined_view` already
    /// held (normally `None`) is used.
    pub fn run(&mut self, inputs: &LandmarkInputs<'_>, world_seed: u64) -> &LandmarkResult {
        let mut lent: LandmarkInputs<'_> = inputs.clone();
        if let Some(rv) = self.refined_view.as_ref() {
            lent.refined_view = Some(rv);
        }
        let r = generate(&lent, &self.settings, world_seed);
        self.last = Some(r);
        self.icon_placed_since_run = false;
        self.last.as_ref().expect("just assigned")
    }

    /// Clears the retained run. Call when the world changes underneath it, so
    /// the panel shows `—` rather than counts from a world that no longer
    /// exists.
    pub fn invalidate(&mut self) {
        self.last = None;
        self.icon_placed_since_run = false;
    }

    /// Record a **committed** hand-placed icon (see
    /// [`icon_placed_since_run`](Self::icon_placed_since_run)'s own doc
    /// comment for what "committed" excludes). Idempotent and cheap to call
    /// from every placement path.
    pub fn mark_icon_committed(&mut self) {
        self.icon_placed_since_run = true;
    }

    /// `caps total`, the first third of §4.4's headroom line.
    ///
    /// The sum of the caps of every **armed** kind: the most landmarks this panel could ask for,
    /// before spacing or the world's candidates cut it. It is a ceiling, never a prediction, and does
    /// not check buildability, so an armed kind the engine cannot generate still counts.
    pub fn caps_total(&self) -> u64 {
        kinds()
            .iter()
            .filter(|k| self.settings.is_armed(k.key))
            .map(|k| self.settings.cap(k.key) as u64)
            .sum()
    }
}

// ===========================================================================
// Inputs
// ===========================================================================

/// One settlement, as much of it as this pass reads. Deliberately not the
/// engine's own settlement type: this module needs three numbers, and taking
/// the whole record would put a dependency on the settlement layer's shape
/// into the landmark layer for no gain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandmarkSite {
    pub x: usize,
    pub y: usize,
    /// Used as `P_i` in §13's gravity term. Zero is legal and means "known to
    /// be there, weight nothing".
    pub population: f64,
}

/// One hand-placed icon, as much of it as this pass reads — owner ruling 14's
/// last consequence: *"M6's spacing sees hand-placed icons and generation
/// cannot put a landmark on top of one."*
///
/// Whole-grid cell coordinates, `f64` because that is what a click-placed icon
/// carries (`cartalith_assets::manual::place_manual_icon` stores the raw click
/// position; only the brush rounds). Same discipline as [`LandmarkSite`]: two
/// numbers, not the whole `ManualIcon` record — which would put
/// `cartalith-assets`' family/slot/set vocabulary on this crate's dependency
/// graph for no gain.
///
/// **Only `IconOrigin::Manual` icons belong in this slice**, and the filter is
/// the caller's job (`cartalith_godot::landmark_bridge::icon_to_mark`). A
/// *generated* icon is a landmark's own glyph, so feeding one back in would
/// make the pass avoid itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManualIconMark {
    pub x: f64,
    pub y: f64,
}

/// One drawn battle, as much of it as this pass reads — Battlefield's whole
/// domain (`LANDMARK_GENERATION_SCOPE.md` M9's conflict wiring). Being drawn
/// by the owner, a battle is exempt from §30 step 8's spacing rings
/// (`Pool::authored`, Ruling CF item 7).
///
/// Whole-grid cell coordinates **already resolved against the conflict's
/// anchor** (`Conflict::resolved_points` under the anchor's position now), so
/// a battle attached to a settlement that has since moved is placed where it
/// is drawn, not where it was first attached. Resolving is the caller's job,
/// because only the caller has the settlement list that `tid` indexes.
#[derive(Clone, Debug, PartialEq)]
pub struct BattleMark {
    pub x: f64,
    pub y: f64,
    /// The conflict's own name, for the causal chain. Empty = unnamed.
    pub name: String,
    pub start_year: i64,
    /// `None` = still going, as [`crate::conflict::Conflict::end_year`].
    pub end_year: Option<i64>,
    /// The conflict's sides, faction ids (`Conflict::sides`), for Monument's chain
    /// (`CULTURAL_LANDMARKS_DESIGN.md` N3). Empty = none recorded.
    pub sides: Vec<i32>,
    /// **Who held the field** (N3, Ruling IW Q4): the side owning the battle's cell
    /// in the territory recorded in force at `end_year`, read as
    /// `campaign::SiegeRing::defender` reads a siege's ([`BattleMark::with_holder`]).
    /// `None` when the battle has not ended, no territory was recorded that early,
    /// the cell is off the grid, or its owner is not one of the sides. Never a
    /// winner: `Conflict::outcome` stays free text and is never read.
    pub held_by: Option<i32>,
}

impl BattleMark {
    /// This battle with [`held_by`](Self::held_by) read from `timeline` on a `gw x gh`
    /// grid: the territory in force at `end_year` (`campaign::year_in_force`, then
    /// `timeline::civ_territory_at`), the owner of the cell under the battle's point,
    /// kept only when that owner is one of [`sides`](Self::sides). Derived on every
    /// run and never stored, so it cannot drift from the recorded territory.
    pub fn with_holder(mut self, timeline: &[crate::timeline::TimelineSnapshot], gw: usize, gh: usize) -> BattleMark {
        self.held_by = self.end_year.and_then(|end| {
            let year = crate::campaign::year_in_force(timeline, end)?;
            let t = crate::timeline::civ_territory_at(timeline, year).filter(|t| t.len() == gw * gh && gw > 0)?;
            let (x, y) = (self.x.floor(), self.y.floor());
            // `!(a >= 0)` also rejects NaN.
            if !(x >= 0.0 && y >= 0.0 && (x as usize) < gw && (y as usize) < gh) {
                return None;
            }
            Some(t[y as usize * gw + x as usize]).filter(|o| self.sides.contains(o))
        });
        self
    }

    /// `Some` only for a [`ConflictKind::Battle`](crate::conflict::ConflictKind::Battle):
    /// a front or an arrow is a line through country, not a place a battle was
    /// fought, and a siege is the settlement's own story (Ruin, Destroyed
    /// fortress), not a field. `anchor_now` is the anchor's position now, or
    /// `None` when there is no anchor or it no longer resolves — exactly
    /// [`resolved_points`](crate::conflict::Conflict::resolved_points)' own
    /// argument.
    pub fn from_conflict(
        c: &crate::conflict::Conflict,
        anchor_now: Option<(f64, f64)>,
    ) -> Option<BattleMark> {
        if c.kind != crate::conflict::ConflictKind::Battle {
            return None;
        }
        let &(x, y) = c.resolved_points(anchor_now).first()?;
        Some(BattleMark {
            x,
            y,
            name: c.name.clone(),
            start_year: c.start_year,
            end_year: c.end_year,
            sides: c.sides.clone(),
            held_by: None,
        })
    }
}

/// A settlement the Timeline recorded in an earlier year that the live world
/// no longer has — Abandoned settlement's domain, as
/// [`LandmarkHistory::from_timeline`] reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct FormerSettlement {
    /// The settlement's stable id (`NamedSettlement::tid`), never `0`.
    pub tid: u64,
    /// Whole-grid cell, as the latest recording before the live year held it.
    pub x: usize,
    pub y: usize,
    pub name: String,
    /// The latest recorded year, before the live one, that still had it.
    pub last_year: i64,
    /// Its population at that recording.
    pub population: f64,
}

/// A way the Timeline recorded in an earlier year that the live network no
/// longer carries — Ancient road's domain. The whole recorded [`crate::Way`],
/// as the latest recording before the live year held it.
#[derive(Clone, Debug, PartialEq)]
pub struct FormerWay {
    pub way: crate::Way,
    /// The latest recorded year, before the live one, that still had it.
    pub last_year: i64,
}

/// **What the Timeline remembers that the live world has lost** — the input
/// the Historical kinds' old reasons named ("the landmark generator does not
/// read the Timeline yet"). Built once per run by [`Self::from_timeline`]
/// from the recorded years and the live state; the pass itself reads only
/// these two lists and never the Timeline.
///
/// **"Earlier" means before the live year, and nothing else.** A year
/// recorded after the cursor (the owner scrubbed back) is not history at the
/// cursor and is ignored, so a run at year 100 never calls a settlement
/// abandoned because a year-200 recording lacks it. The result describes the
/// world at the year the run was made, like every other landmark: moving the
/// cursor does not re-run the pass.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandmarkHistory {
    /// The live year the lists were read against (`CivData::year`).
    pub now_year: i64,
    /// Former settlements that are **not** in ruins (absent from the live list, and the latest
    /// collapse record, if any, did not flag them ruined). Abandoned settlement's domain.
    pub settlements: Vec<FormerSettlement>,
    pub ways: Vec<FormerWay>,
    /// Settlements whose latest collapse record at or before `now_year` flags them in ruins
    /// ([`CollapseFlags::ruins`]): Ruin's and Destroyed fortress's domain. A settlement not
    /// recorded by a collapse run is in neither this list nor an assumed "intact" state.
    pub ruins: Vec<RuinedSite>,
}

/// One settlement a recorded collapse year left in ruins — **research §20's ruination**, the
/// stage a mere absence ([`FormerSettlement`]) cannot show. Read from the recorded
/// [`CollapseFlags`], which `project_bridge` persists since 2026-11-12 (before that a reload
/// dropped them, which is why Ruin used to be refused).
#[derive(Clone, Debug, PartialEq)]
pub struct RuinedSite {
    /// Position, name, year and population as that recording held them.
    pub site: FormerSettlement,
    /// The same record's [`CollapseFlags::fortified`]: a walled place. Ruin and Destroyed
    /// fortress partition this list on it.
    pub fortified: bool,
    /// `true` when a settlement with this `tid` is still in the live list (it stands, in ruins);
    /// `false` when it is gone from the live world altogether.
    pub still_live: bool,
}

impl LandmarkHistory {
    /// Reads `timeline` against the live year and the live settlements and
    /// ways, by stable id — the same `tid` identity the Timeline's own year
    /// diff (`timeline::civ_year_diff`) and its *Ghost removed* overlay use,
    /// so a renamed or moved settlement is still the same settlement.
    ///
    /// A settlement or way is **former** when some recorded year before
    /// `now_year` holds its `tid` and the live list does not; the latest such
    /// recording supplies its position and year. `tid` `0` (unassigned, see
    /// `NamedSettlement::tid`) is skipped, since it cannot tell one
    /// settlement from another. A recorded way that was `hidden` (folded into
    /// a busier neighbour by consolidation, never drawn) is skipped, the rule
    /// `timeline_bridge::civ_year_diff_removed_ways` states; a live way
    /// counts as present whether hidden or not, since its `tid` is still in
    /// the network. Output is in `tid` order, so a run is deterministic
    /// whatever order the years were recorded in.
    pub fn from_timeline(
        timeline: &[crate::timeline::TimelineSnapshot],
        now_year: i64,
        live_settlements: &[crate::NamedSettlement],
        live_ways: &[crate::Way],
    ) -> LandmarkHistory {
        let live_s: std::collections::HashSet<u64> =
            live_settlements.iter().map(|s| s.tid).collect();
        let live_w: std::collections::HashSet<u64> = live_ways.iter().map(|w| w.tid).collect();
        let mut s_best: BTreeMap<u64, FormerSettlement> = BTreeMap::new();
        let mut w_best: BTreeMap<u64, FormerWay> = BTreeMap::new();
        for snap in timeline.iter().filter(|t| t.year < now_year) {
            for s in &snap.settlements {
                if s.tid == 0 || live_s.contains(&s.tid) {
                    continue;
                }
                if s_best.get(&s.tid).is_some_and(|b| b.last_year >= snap.year) {
                    continue;
                }
                s_best.insert(
                    s.tid,
                    FormerSettlement {
                        tid: s.tid,
                        x: s.placement.x,
                        y: s.placement.y,
                        name: s.name.clone(),
                        last_year: snap.year,
                        population: s.pop as f64,
                    },
                );
            }
            for w in &snap.ways {
                if w.tid == 0 || w.hidden || live_w.contains(&w.tid) {
                    continue;
                }
                if w_best.get(&w.tid).is_some_and(|b| b.last_year >= snap.year) {
                    continue;
                }
                w_best.insert(w.tid, FormerWay { way: w.clone(), last_year: snap.year });
            }
        }
        // Ruination (research §20): the LATEST collapse record at or before the live year that
        // holds an entry for the settlement decides, so a place flagged ruined in year 100 and
        // recovered (an unflagged entry) in year 150 is not a ruin at year 200. A year with no
        // entry for a `tid` is "not recorded", which neither raises nor clears the flag.
        // `<=` (not `<` as the former lists use): a ruin at the live year is still a ruin, where
        // an absence at the live year is simply the live world.
        let mut r_best: BTreeMap<u64, (i64, CollapseFlagsRead)> = BTreeMap::new();
        for snap in timeline.iter().filter(|t| t.year <= now_year) {
            for s in &snap.settlements {
                if s.tid == 0 {
                    continue;
                }
                let Some(f) = snap.collapse_flags.get(&s.tid) else { continue };
                if r_best.get(&s.tid).is_some_and(|(y, _)| *y >= snap.year) {
                    continue;
                }
                r_best.insert(
                    s.tid,
                    (
                        snap.year,
                        CollapseFlagsRead {
                            ruins: f.ruins,
                            fortified: f.fortified,
                            site: FormerSettlement {
                                tid: s.tid,
                                x: s.placement.x,
                                y: s.placement.y,
                                name: s.name.clone(),
                                last_year: snap.year,
                                population: s.pop as f64,
                            },
                        },
                    ),
                );
            }
        }
        let ruins: Vec<RuinedSite> = r_best
            .into_iter()
            .filter(|(_, (_, f))| f.ruins)
            .map(|(tid, (_, f))| RuinedSite {
                site: f.site,
                fortified: f.fortified,
                still_live: live_s.contains(&tid),
            })
            .collect();
        // A ruined settlement is a Ruin (or a Destroyed fortress), not merely an abandoned one:
        // it leaves the abandoned list so one place is not two landmarks.
        s_best.retain(|tid, _| !ruins.iter().any(|r| r.site.tid == *tid));
        LandmarkHistory {
            now_year,
            settlements: s_best.into_values().collect(),
            ways: w_best.into_values().collect(),
            ruins,
        }
    }
}

/// [`LandmarkHistory::from_timeline`]'s scratch row: one recorded collapse entry with the site
/// it described.
struct CollapseFlagsRead {
    ruins: bool,
    fortified: bool,
    site: FormerSettlement,
}

/// **Category C**, and the reason it is a separate number rather than a class
/// radius is the whole of [`LandmarkInputs::manual_icons`]' design.
///
/// A hand-placed icon is an **annotation, not a place**, and it is a strictly
/// weaker obstacle than the weakest landmark class: 3 km against
/// [`DEFAULT_CLASS_RADIUS_KM`]'s smallest entry of 6 km (Cultural). Stated in
/// km, like every other separation in this module, so it means the same thing
/// at 512 and at 8192 (§28); divided by
/// [`LandmarkSettings::crowding_in_force`] exactly as
/// [`LandmarkSettings::radius_km`] divides the class radii, so the Crowding
/// dial governs the whole pass and [`LandmarkReject::needs_crowding`] stays
/// answerable for a candidate an icon turned away.
///
/// **The alternative — seeding icons into the ordinary spacing field, so each
/// one exerts the candidate's own class radius — was implemented first and
/// measured against this rule on the same world**, `real_world(256, 192,
/// 24601)` at `LandmarkSettings::default()`, 800 km across (3.125 km per
/// cell), which places 250 landmarks with no icons at all:
///
/// | hand-placed icons | this rule | class-radius rule |
/// |---|---|---|
/// | 1 | 250 | 249 |
/// | 12 | 250 | 249 |
/// | 200 | 248 | **203** (Regional 84 → 38) |
///
/// So a person decorating a region costs 2 landmarks under this rule and 47
/// under the other, 46 of them from one class. Two hundred icons is a modest
/// stroke, not an extreme: `cartalith_assets::manual::ICON_BRUSH_MAX_DARTS`
/// allows **1 500 per stamp**, and a stamp fires on every pointer-move. The
/// shape of that collapse is the one this module's own `Buckets` doc measured
/// and rejected for the `max(r_a, r_b)` rule, reached through a different
/// door — and `an_icon_ring_is_weaker_than_a_class_ring` is what pins the
/// difference in the suite.
///
/// (Continental placed **none** on that world with or without icons, so the
/// table says nothing about that class either way.)
pub const MANUAL_ICON_EXCLUSION_KM: f64 = 3.0;

/// Everything [`generate`] reads.
///
/// **Every field after the first six is optional and length-checked.** A slice
/// whose length is not `gw * gh` is treated as absent — it is a caller bug, and
/// the honest response to a caller bug at the gdext boundary is to degrade,
/// not to index past the end of it.
///
/// Build one with [`LandmarkInputs::new`] and then assign the fields you have:
///
/// ```ignore
/// let mut inp = LandmarkInputs::new(&field, gw, gh, sea, world, width_km);
/// inp.flow = Some(&flow);
/// inp.channel = Some(&ch.chan);
/// inp.recv = Some(&ch.recv);
/// ```
#[derive(Clone, Debug)]
pub struct LandmarkInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    /// X wraps when true, matching every other field in this workspace.
    pub world: bool,
    /// The heightfield. Required; everything else degrades.
    pub field: &'a [f32],
    pub sea_level: f64,
    /// Real km across the map. `width_km / gw` is this workspace's only
    /// km-per-cell quotient, applied isotropically.
    pub width_km: f64,
    /// Metres at `field == 1.0`. `WorldParams::defaults` uses 4000.
    pub peak_m: f64,
    /// `compute_flow`'s accumulation.
    pub flow: Option<&'a [f32]>,
    /// `ChannelResult::chan` — non-zero where a channel runs.
    pub channel: Option<&'a [u8]>,
    /// `ChannelResult::recv` — the single-receiver tree. `-1` for no receiver.
    pub recv: Option<&'a [i32]>,
    /// `strahler_from_receivers`' order.
    pub order: Option<&'a [i16]>,
    /// `WaterBodies::classification` — `0` land, `1` ocean, `2` lake.
    pub water: Option<&'a [u8]>,
    /// `build_route_corridors` — the golden-verified pass/pinch-point field
    /// `DECISIONS.md` §7i measured. Mountain passes read this and nothing else
    /// can substitute for it.
    pub corridors: Option<&'a [f32]>,
    /// `WorldState::volcanic_field`, raw — not the `> 0.35` cut
    /// `build_lithology` reduces it to. Volcanic feature (built) scores on it
    /// together with the viewshed, [`Derived::vis`].
    pub volcanism: Option<&'a [f32]>,
    /// **The rock at the surface** ([`RockView`], GF-6): §2.3's strength `s`
    /// of the exposed rock, and §4.7's knickpoints when the world's processes
    /// read rock. Rock formation's whole domain is differential erosion,
    /// strong rock standing proud of weak rock, and `s` is the "strong" half
    /// of that test (`GEOLOGY_FIRST_SCOPE.md` §4.11: it reads `s` instead of
    /// `resistance_field`, which it read until GF-6). Waterfall's knickpoint
    /// term reads the knickpoints. `None` (a world with no column, the parity
    /// path) leaves rock formation `NoTerrain` and waterfall its rock-blind
    /// self, by control flow. A view whose grid is not `gw * gh` reads as
    /// `None`, like every raster here.
    pub rock: Option<&'a RockView>,
    /// `assign_territory`'s per-cell faction-id output (`cartalith-civ/src/
    /// lib.rs`) — `> 0` a faction id, `0` unowned (water, or unreachable from
    /// any capital; `assign_territory`'s own tests pin this, e.g.
    /// `assign_territory_unreachable_cells_stay_unowned`). The field Border
    /// marker's `kinds()` row named as the whole remaining blocker: nothing
    /// here read a faction/ownership raster at all until this was added.
    pub territory: Option<&'a [i32]>,
    /// Named resource-potential fields, `0..1`, keyed by `RESOURCE_KEYS`.
    /// Empty is legal and disarms Mine and Quarry.
    pub resources: &'a [(&'a str, &'a [f32])],
    /// Settlements, for §13's gravity term. Empty is legal: the term is then
    /// simply not part of the weighted sum, rather than contributing zero.
    ///
    /// **An attractor, not an obstacle.** Nothing here seeds the spacing
    /// field with a settlement — Market site and Caravan station *want* to be
    /// near one — so "an obstacle like a settlement" is not a thing this pass
    /// has. See [`manual_icons`](Self::manual_icons), which is the pass's
    /// first and only obstacle input.
    pub settlements: &'a [LandmarkSite],
    /// **Hand-placed icons, which generation must not land on top of** —
    /// owner ruling 14. Empty is legal, and it is the state every test in
    /// this file predating this input is in, so an empty slice must leave
    /// placement bit-identical (`an_empty_icon_slice_changes_nothing`).
    ///
    /// Manual-origin only; see [`ManualIconMark`]. Each mark excludes a disc
    /// of `min(`[`MANUAL_ICON_EXCLUSION_KM`]`, the candidate's own class
    /// radius)` — the `min` is what keeps "a class radius of zero disables
    /// spacing for that class" true, which it would not be if an icon ring
    /// survived a zeroed dial.
    ///
    /// A non-finite coordinate is skipped rather than seeded, and **not**
    /// because it would panic or block — it can do neither. See the seeding
    /// loop in [`generate`] for the real reason, which is that such a point
    /// poisons the [`LandmarkReject::needs_crowding`] diagnostic.
    pub manual_icons: &'a [ManualIconMark],
    /// **The routed way network** — the same `Vec<Way>` the map draws: on the
    /// reference's network `civ_consolidate_and_smooth_ways`' output; with
    /// `civ.merge_ways` on (the app's default for new worlds, Ruling EU item 1)
    /// `civ_consolidate_merged_ways`' output after
    /// `way_merge::civ_snap_junction_ends` and `civ_join_tracks_to_network`,
    /// whose junction and track ends are fractional points on another way's
    /// drawn curve. Empty is legal and disarms every kind that reads it.
    ///
    /// This is the graph §12 asks for, not a rasterised road mask, and the
    /// distinction is the whole reason five kinds were unbuildable until it
    /// was threaded in: a way carries its own classification
    /// ([`crate::WayType`], which `civ_classify_way` derives from **peak
    /// corridor usage** — §13's "transportation demand", already measured by
    /// the network pass) and its own endpoints, and a cell's junction-ness is
    /// how many distinct polylines pass through it rather than how many
    /// stroke pixels overlap.
    ///
    /// `Way::hidden` entries are skipped, matching every other consumer:
    /// a hidden way is not on the map and cannot put a landmark anywhere.
    /// `pts` are in whole-grid cell coordinates — see
    /// `civ_consolidate_and_smooth_ways`, which anchors a run's ends on
    /// `placement.x`/`.y` directly (a merged network's junction ends are
    /// fractional, see above).
    pub ways: &'a [crate::Way],
    /// **The drawn battles** — every `ConflictKind::Battle` in the world's
    /// `ConflictStore`, anchor-resolved ([`BattleMark::from_conflict`]).
    /// Battlefield's whole domain and nothing else reads it. Empty is legal and
    /// is every test predating this input: Battlefield then reports
    /// `NoTerrain` and nothing else moves.
    ///
    /// **Not filtered by year.** A battle drawn in any year is a recorded
    /// battle; which ones are *past* at the Timeline cursor is what would
    /// separate Historic battlefield from this, and that kind's own
    /// `not_built` reason says why it is not drawn.
    pub battles: &'a [BattleMark],
    /// **What the Timeline remembers that the live world has lost**
    /// ([`LandmarkHistory`]) — Abandoned settlement's and Ancient road's
    /// whole domain. `None` is every caller and test predating it, and a
    /// world with no earlier recorded year gives empty lists; either way
    /// those two kinds report `NoTerrain` and nothing else moves.
    pub history: Option<&'a LandmarkHistory>,
    /// **Ruling AT's refined viewshed** (2026-09-24), `None` unless the owner ran
    /// the manual "refine viewshed for the current view" action and the store
    /// still holds the result. [`Derived::build`] overlays it on the coarse
    /// field for the cells it covers **only when it is fresh**
    /// ([`RefinedViewshed::status`] against these very inputs); a stale one is
    /// ignored and the coarse field stands. `None` is every test and every
    /// caller predating the ruling, and then nothing moves: the coarse pass is
    /// byte-identical.
    pub refined_view: Option<&'a RefinedViewshed>,
    /// **GF-5's karst facts** ([`KarstView`], GF-6), `Some` only for a world
    /// generated with the karst model on ([`KarstView::for_world`] refuses
    /// otherwise, with the reason). *Cave*'s whole domain, and *spring*'s
    /// second one (the spring line). `None` is every caller and test
    /// predating GF-6 and every world generated with `geology_karst` off (saves before Ruling IU item 1, 2026-12-05):
    /// cave then reports `NoTerrain` and spring is exactly its hydrology-only
    /// self, by control flow. A view whose grid is not `gw * gh` reads as
    /// `None`, like every raster here.
    pub karst: Option<&'a KarstView>,
    /// The world's volcano table (`WorldState::volcanoes`, VA-1 of
    /// `VOLCANO_APPEARANCE_RESEARCH.md`, owner Ruling CW): each edifice's
    /// setting, centre, radius, morphology and age draw. Read only by
    /// [`pool_volcanic`] to name a volcanic feature's sub-kind (VA-7); `None`
    /// -- a world with no table -- dashes the sub-kind with its reason.
    pub volcanoes: Option<&'a [cartalith_terrain::PlacedEdifice]>,
    /// `cartalith_civ::build_biome_raster` over the world's water classification, temperature and
    /// rainfall (`BIOME_*` values; ocean 0, lake 13). Ancient forest's and Salt works' domain, and
    /// nothing else reads it. `None` leaves both `NoTerrain`; a wrongly sized raster reads as
    /// `None`, like every raster here.
    pub biome: Option<&'a [u8]>,
    /// `WorldState::temperature`, degrees C. Glacial feature's cold test; read with
    /// [`glacial_snow_el`](Self::glacial_snow_el) and nothing else.
    pub temperature: Option<&'a [f32]>,
    /// The glacial pass's snowline height `sea + (1 - sea) * snowline` in field units, **`Some`
    /// only for a world generated with `passes.glacial` on** (the app's default). `None` -- a
    /// world whose ice never carved, or a save from before the pass -- leaves Glacial feature
    /// `NoTerrain`: with the pass off, "inside the glacial domain" says nothing about ice.
    pub glacial_snow_el: Option<f64>,
    /// **Ruling JQ item 4** (`WorldParams::glacier_ela_draw`): the snowline height of each grid row, absolute
    /// normalised heights (`cartalith_engine::glacial_ela_rows_at`), the line a world generated with
    /// `passes.glacial_ela` carved at. `Some` **replaces** [`glacial_snow_el`](Self::glacial_snow_el)'s one height for
    /// the height test and the "above the snowline" figure; `glacial_snow_el` stays the "the pass ran" gate, so a
    /// world whose pass did not run still reports `NoTerrain`. `None` (the switch off, or a save without the key)
    /// keeps the one height. Fewer than `gh` rows reads as `None`, never as a guessed row.
    pub glacial_snow_rows: Option<&'a [f64]>,
    /// **Each faction's faith, indexed by faction id** (the roster's numbering, `0` unclaimed):
    /// the cultural half of M9, read with [`territory`](Self::territory) by Sacred mountain,
    /// Sacred grove, Shrine and Ceremonial site and nothing else. Empty leaves all four
    /// `NoTerrain`: with no faith there is no interpretation, and a physical feature must not be
    /// relabelled sacred for want of data.
    pub faiths: &'a [FactionFaith],
    /// **The settlements with who holds them and what they are**
    /// (`CULTURAL_LANDMARKS_DESIGN.md` N1): faction, tier, stable `tid`, name and
    /// founding year. Read by Temple (patron cities), Tomb (founder cities) and
    /// Pilgrimage site (adherent towns) and by nothing else. A slice of its own
    /// rather than five more fields on [`LandmarkSite`], so no existing kind's
    /// input changes shape (the design's N1 named `LandmarkSite`; this keeps its
    /// three numbers and thirty-odd literals untouched). Empty leaves the three
    /// kinds `NoTerrain`.
    pub civ_sites: &'a [CivSite],
    /// **The hidden section 7p switch for the raised kinds** (`WorldParams::
    /// landmark_cultural_kinds`, Ruling IW): `true` lets Temple, Tomb, Monument and
    /// Pilgrimage site run; `false` reports them `NotBuildable`, exactly as every
    /// world before Ruling IW had them. `false` here, like every input predating it.
    pub cultural_kinds: bool,
    /// **The hidden section 7p switch for Ruling IW Q7** (`WorldParams::landmark_pilgrim_belief`):
    /// `true` makes Pilgrimage site count a town as an adherent by the faith most of its people
    /// hold ([`CivSite::belief_faith`]) where a belief layer exists; `false` counts it by its
    /// faction's faith, as CL-4 shipped. Moves nothing where no town carries a belief reading.
    /// `false` here, like every input predating it.
    pub pilgrim_belief: bool,
}

/// `RESOURCE_KEYS` entries a Mine is generated from — the metallic and
/// gemstone potentials. **Category C**: which ores make a mine rather than a
/// quarry is a vocabulary decision, not a geological law.
pub const MINE_RESOURCES: [&str; 8] =
    ["copper", "tin", "iron", "gold", "silver", "lead", "gems", "salt"];

/// `RESOURCE_KEYS` entries a Quarry is generated from — the worked-stone and
/// earth potentials. **Category C**, same note as [`MINE_RESOURCES`].
pub const QUARRY_RESOURCES: [&str; 4] = ["buildstone", "clay", "flint", "obsidian"];

/// `RESOURCE_KEYS` entries Resource extraction site is generated from —
/// **the three potentials [`MINE_RESOURCES`] and [`QUARRY_RESOURCES`] do not
/// read at all**: `timber` (forestry), `sulfur` and `alum` (both computed by
/// `build_resource_potentials`, `cartalith-civ/src/lib.rs`, and already
/// carried this whole way — `RESOURCE_KEYS`' own doc calls the list "frozen/
/// append-only", and `landmark_resource_pairs` in
/// `pipeline.rs` zips all fifteen into `LandmarkInputs::resources` unconditionally,
/// not just the twelve Mine and Quarry claim).
///
/// **Why this kind is buildable and not a duplicate.** §29's own list gives
/// "Resource Extraction Site" no formula and no distinguishing test — unlike
/// Waterfall (§7) or Castle (§18), it is a bare name with no elaboration
/// anywhere in `LANDMARK_GENERATION_RESEARCH.md`. Read as "the same resources
/// Mine and Quarry already claim," it is indeed a pure duplicate and was
/// correctly left unbuilt for that reason. Read instead as **the residual
/// extraction economy neither of those two covers**, it claims zero cells
/// they do, using the identical, already-validated [`pool_resource`] test —
/// a local maximum of potential, above a floor, scored by potential/ground/
/// settlement access. That is a Category C naming decision, not a relaxed
/// rule: the underlying detector is the one Mine and Quarry already use.
pub const EXTRACTION_RESOURCES: [&str; 3] = ["timber", "sulfur", "alum"];

impl<'a> LandmarkInputs<'a> {
    /// The required half. Everything else defaults to absent.
    ///
    /// Takes only the heightfield and its frame; every optional input (flow, rock, ways, history and
    /// so on) starts absent, so a caller states exactly which inputs it has and each pool degrades
    /// to `NoTerrain` instead of reading a made-up raster. `peak_m` starts at `4000.0`,
    /// `WorldParams::defaults`' value (see the field's own doc); `cultural_kinds` and `pilgrim_belief`
    /// start off.
    pub fn new(
        field: &'a [f32],
        gw: usize,
        gh: usize,
        sea_level: f64,
        world: bool,
        width_km: f64,
    ) -> Self {
        LandmarkInputs {
            gw,
            gh,
            world,
            field,
            sea_level,
            width_km,
            peak_m: 4000.0,
            flow: None,
            channel: None,
            recv: None,
            order: None,
            water: None,
            corridors: None,
            volcanism: None,
            rock: None,
            territory: None,
            resources: &[],
            settlements: &[],
            manual_icons: &[],
            ways: &[],
            battles: &[],
            history: None,
            refined_view: None,
            karst: None,
            volcanoes: None,
            biome: None,
            temperature: None,
            glacial_snow_el: None,
            glacial_snow_rows: None,
            faiths: &[],
            civ_sites: &[],
            cultural_kinds: false,
            pilgrim_belief: false,
        }
    }

    /// Cell count `gw * gh` (saturating): the length every raster is checked
    /// against. `generate` returns an all-skipped result when it is 0.
    fn n(&self) -> usize {
        self.gw.saturating_mul(self.gh)
    }

    /// `Some` only if the slice is really `gw * gh` long. See the struct doc
    /// for why a wrong length degrades instead of panicking.
    fn grid<T>(&self, s: Option<&'a [T]>) -> Option<&'a [T]> {
        match s {
            Some(v) if v.len() == self.n() && self.n() > 0 => Some(v),
            _ => None,
        }
    }

    /// The potential raster for `key`, only if it is exactly `n` cells long and
    /// `n > 0`; otherwise `None`, so a wrongly sized raster degrades to `NoTerrain`
    /// rather than indexing out of range.
    fn resource(&self, key: &str) -> Option<&'a [f32]> {
        self.resources
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
            .filter(|v| v.len() == self.n() && self.n() > 0)
    }

    /// Real km per grid cell.
    fn cell_km(&self) -> f64 {
        if self.gw == 0 || !(self.width_km > 0.0) {
            0.0
        } else {
            self.width_km / self.gw as f64
        }
    }

    /// `metersPerUnit()` — the same anchoring `FieldRefs::elevation_m` uses,
    /// so a drop reported here and a drop reported by the Measure tool are the
    /// same number.
    fn mpu(&self) -> f64 {
        let d = 1.0 - self.sea_level;
        self.peak_m / if d == 0.0 { 1e-6 } else { d }
    }

    /// Metres above sea level at cell `i`: `(field[i] - sea_level) * mpu()`. Indexes
    /// `field` directly, so callers must have passed the `field.len() == n` guard in
    /// `generate` first.
    fn elevation_m(&self, i: usize) -> f64 {
        (self.field[i] as f64 - self.sea_level) * self.mpu()
    }

    /// A field-unit height difference in metres.
    fn dh_m(&self, dh_field: f64) -> f64 {
        dh_field * self.mpu()
    }

    /// [`analysis::slope`]'s resolution-scaled output as a real gradient
    /// (metres of rise per metre of run), which is what a threshold on
    /// steepness has to be stated in if it is to mean the same thing at 512
    /// and at 8192.
    ///
    /// One body with the free [`landmark_gradient`] (RR-4 reads it from the
    /// shell), so the two can never disagree.
    fn gradient(&self, slope_scaled: f32) -> f64 {
        landmark_gradient(slope_scaled, self.sea_level, self.peak_m, self.width_km)
    }
}

// ===========================================================================
// §30 step 1 — the derived analytical fields
// ===========================================================================

/// **Category C.** The two analysis scales, in km rather than in cells, so a
/// threshold expressed against them means the same thing at 512 and at 8192.
/// §28 asks for exactly this ("the exact scales should depend on world
/// resolution").
const SCALE_FINE_KM: f64 = 3.0;
/// **Category C.** See [`SCALE_FINE_KM`].
const SCALE_BROAD_KM: f64 = 25.0;
/// **Category C, and a compute budget rather than a geographic claim.** Every
/// field below is separable and therefore `O(n · r)`; at the 8192² ceiling
/// `MEMORY_OPTIMIZATION_SCOPE.md` documents, an unclamped broad radius would be
/// 256 cells and the blur alone would dominate the pass. The consequence is
/// stated rather than hidden: above roughly 2 000 cells across, the broad scale
/// saturates and starts to mean a smaller real distance than
/// [`SCALE_BROAD_KM`] says.
const SCALE_MAX_CELLS: i64 = 40;
/// **Category C.** Below two cells a box window is the field itself and the
/// derived signal is per-cell noise — `analysis::tpi_multiscale` floors its own
/// fine radius at 2 for the same reason.
const SCALE_MIN_CELLS: i64 = 2;

/// Which derived fields the active kind set actually needs. Six `f32` rasters
/// is 1.5 GB at the documented 8192² ceiling, so the ones nobody asked for are
/// not built.
#[derive(Clone, Copy, Default)]
struct Needs {
    slope: bool,
    curv: bool,
    tpi: bool,
    extrema: bool,
    /// The [`WayGrid`], which is one pass over the polylines rather than over
    /// the grid — cheap, but still not built when nothing reads it.
    ways: bool,
    /// §9's visibility field — [`Derived::vis`]. Bounded twice over (a capped
    /// observer set, a capped radius) and still the most expensive optional
    /// field here, so nothing builds it that does not read it.
    viewshed: bool,
    /// [`Derived::tpi_hi`], the local maximum of the broad TPI — the shared
    /// domain of the four military kinds and nothing else.
    commanding: bool,
}

impl Needs {
    /// Which derived rasters the kind `key` reads: one arm per buildable kind, and
    /// the wildcard covers unbuilt or unknown keys (which read nothing). The viewshed
    /// flag is set for the seven viewshed-reading kinds and `commanding` for the four
    /// military kinds. Must be kept in step with the detector arms in `generate`;
    /// `the_kind_table_matches_the_research_and_the_design` checks the viewshed set.
    fn of(key: &str) -> Needs {
        let (slope, curv, tpi, extrema, ways) = match key {
            "peak" => (false, false, true, true, false),
            "ridge" => (true, false, true, true, false),
            "cliff" => (true, true, false, true, false),
            "gorge" => (true, false, true, true, false),
            "rock_formation" => (false, false, true, true, false),
            "waterfall" => (true, false, false, true, false),
            "spring" => (false, false, false, true, false),
            // Cave (GF-6): the steepest cell of a dissolving face, so slope;
            // local relief, so extrema. Its rock fact is `LandmarkInputs::karst`.
            "cave" => (true, false, false, true, false),
            "river_confluence" => (false, false, false, true, false),
            "lake" => (false, false, false, true, false),
            "mountain_pass" => (true, false, false, true, false),
            // Saddle reads the corridor field and Mountain pass's relief test
            // (extrema, for `relief_m`); its rise and drop walk the height
            // field itself.
            "saddle" => (false, false, false, true, false),
            // River crossing reads channel, flow, receivers, order and the way grid.
            "river_crossing" => (false, false, false, false, true),
            // §18's model is visibility + commanding ground + route +
            // settlement + slope + water, so a fort reads every field a peak
            // does and the way graph besides. The other three military kinds
            // share its domain exactly — see `pool_military`.
            "fort" | "watchtower" | "fortified_pass" | "fortified_crossing" => {
                (true, false, true, true, true)
            }
            "volcanic_feature" => (false, false, true, true, false),
            // Border marker's domain is `LandmarkInputs::territory` alone —
            // no slope/curvature/TPI/extrema/way-graph term. Its own arm
            // rather than the wildcard below, for the same reason every
            // other buildable key gets one: an audit that reads this match
            // should not have to trust a catch-all to mean "and this kind
            // too".
            "border_marker" => (false, false, false, false, false),
            // Battlefield reads `LandmarkInputs::battles` and the settlement
            // list — no raster at all.
            "battlefield" => (false, false, false, false, false),
            // Portage reads channel, receiver and Strahler order directly —
            // its basin labelling is its own (`drainage_basins`), not a
            // derived raster.
            "portage" => (false, false, false, false, false),
            // Abandoned settlement reads `LandmarkInputs::history` and the
            // live settlement list — no raster.
            "abandoned_settlement" => (false, false, false, false, false),
            // Ancient road reads `history` and the LIVE way graph, to keep
            // its mark off any road still travelled.
            "ancient_road" => (false, false, false, false, true),
            // Delta reads channel, receiver, flow and elevation only.
            "delta" => (false, false, false, false, false),
            // Ancient forest reads the biome and the settlements, and the way grid for
            // road-free ground.
            "ancient_forest" => (false, false, false, false, true),
            // Salt works reads the shore's gradient.
            "salt_works" => (true, false, false, false, false),
            // Glacial feature: the hollow (broad TPI), its relief, and nothing else.
            "glacial_feature" => (false, false, true, true, false),
            // The four cultural readings need exactly what the physical kind they reinterpret needs:
            // Peak (TPI, extrema, viewshed), Ancient forest (the way grid), Spring (extrema), Rock
            // formation (TPI, extrema).
            "sacred_mountain" => (false, false, true, true, false),
            // Temple (Ruling IW): broad and fine TPI, the gradient, the way grid; and (below) the
            // viewshed for Precinct and the commanding shoulder for Monastery.
            "temple" => (true, false, true, false, true),
            // Tomb (Ruling IW): fine TPI, the way grid, the viewshed (below).
            "tomb" => (false, false, true, false, true),
            // Monument reads the battles, the history and the settlements: no raster.
            "monument" => (false, false, false, false, false),
            // Pilgrimage site reads the placed landmarks, the settlements and the way grid.
            "pilgrimage_site" => (false, false, false, false, true),
            "sacred_grove" => (false, false, false, false, true),
            "shrine" => (false, false, false, true, false),
            "ceremonial_site" => (false, false, true, true, false),
            // Historic battlefield reads the battles only; Ruin and Destroyed fortress read the
            // history only; Historic crossing reads the history and the LIVE way graph.
            "battlefield_historic" | "ruin" | "destroyed_fortress" => (false, false, false, false, false),
            "historic_crossing" => (false, false, false, false, true),
            "ford" => (true, false, false, false, false),
            "harbour" => (true, false, false, false, false),
            "mine" | "quarry" | "resource_extraction_site" => (true, false, false, false, false),
            // Road junction reads the graph and nothing else — not even the
            // slope the other four want for their "workable ground" term.
            "road_junction" => (false, false, false, false, true),
            "bridge_site" | "market_site" | "caravan_station" | "trade_depot" => {
                (true, false, false, false, true)
            }
            _ => (false, false, false, false, false),
        };
        // A list rather than two more tuple columns: seven keys set these
        // and every arm above would otherwise grow two
        // `false`s to say nothing.
        let viewshed = matches!(
            key,
            "fort"
                | "watchtower"
                | "fortified_pass"
                | "fortified_crossing"
                | "volcanic_feature"
                | "border_marker"
                | "peak"
                | "sacred_mountain"
                | "temple"
                | "tomb"
        );
        let commanding =
            matches!(key, "fort" | "watchtower" | "fortified_pass" | "fortified_crossing" | "temple");
        Needs { slope, curv, tpi, extrema, ways, viewshed, commanding }
    }

    /// Field-wise OR, so `generate` builds each derived raster once for the union of
    /// the kinds that will actually run, not once per kind.
    fn merge(self, o: Needs) -> Needs {
        Needs {
            slope: self.slope || o.slope,
            curv: self.curv || o.curv,
            tpi: self.tpi || o.tpi,
            extrema: self.extrema || o.extrema,
            ways: self.ways || o.ways,
            viewshed: self.viewshed || o.viewshed,
            commanding: self.commanding || o.commanding,
        }
    }
}

/// The reusable analytical layers §3.1 asks for — "calculated once and reused"
/// (§34) rather than recomputed inside every detector.
///
/// **Category A throughout**: every value here comes from
/// [`cartalith_terrain::analysis`], whose own module header carries the
/// citation and the Category A notice. The one computation done locally is the
/// separable min/max pair, and it is done locally for a stated reason — see
/// [`sep_min_max`].
struct Derived {
    slope: Vec<f32>,
    curv: Vec<f32>,
    tpi_fine: Vec<f32>,
    tpi_broad: Vec<f32>,
    hmin: Vec<f32>,
    hmax: Vec<f32>,
    /// §9's `V(x)`, raw accumulated observer weight — see [`view_observers`]
    /// for the observer set and [`VIEW_RADIUS_KM`] for the horizon. Empty when
    /// nothing armed reads it, **and also when the world has no observers at
    /// all**, which is the honest `NoTerrain` every viewshed kind degrades to.
    vis: Vec<f32>,
    /// The maximum of [`tpi_broad`](Self::tpi_broad) over an `r_fine` window —
    /// "is this the most commanding ground within a few km". One separable
    /// pass, shared by all four military kinds.
    tpi_hi: Vec<f32>,
    r_fine: i64,
    r_broad: i64,
    /// The viewshed horizon actually in force, in cells — [`VIEW_RADIUS_KM`]
    /// after both clamps. Stored rather than recomputed, so the number a
    /// causal chain quotes is the number the field was built at.
    r_view: i64,
    /// Ruling AT: the rectangle and horizon (cells) of a **fresh** refined
    /// viewshed that was overlaid on [`vis`](Self::vis), or `None` when the
    /// coarse field stands everywhere. Cells inside the rectangle read the
    /// refined horizon, everything else [`r_view`](Self::r_view) — see
    /// [`view_reach_label`](Self::view_reach_label).
    refined: Option<(refined_view::ViewRect, i64)>,
}

impl Derived {
    /// Builds only the rasters `need` asks for. Kilometre scales are converted to
    /// cells and clamped to `SCALE_MIN_CELLS`/`SCALE_MAX_CELLS`; with no usable cell
    /// size they collapse to the minimum, and the broad window is never narrower than
    /// the fine one. `tpi_hi` is built only for `commanding` kinds and only if the
    /// broad TPI exists. `r_view` is clamped to `VIEW_MIN_CELLS`/`VIEW_MAX_CELLS`.
    /// `vis` is left **empty**, not zeros, when there is no observer: that is the
    /// `NoTerrain` contract, and zeros would read as "seen from nowhere".
    fn build(inp: &LandmarkInputs<'_>, need: Needs) -> Derived {
        let (gw, gh) = (inp.gw, inp.gh);
        let cell_km = inp.cell_km();
        let to_cells = |km: f64| -> i64 {
            if !(cell_km > 0.0) {
                return SCALE_MIN_CELLS;
            }
            ((km / cell_km).round() as i64).clamp(SCALE_MIN_CELLS, SCALE_MAX_CELLS)
        };
        let r_fine = to_cells(SCALE_FINE_KM);
        let r_broad = to_cells(SCALE_BROAD_KM).max(r_fine);
        let (hmin, hmax) = if need.extrema {
            sep_min_max(inp.field, gw, gh, r_broad, inp.world)
        } else {
            (Vec::new(), Vec::new())
        };
        // §5: curvature is evaluated after a blur, never on the raw field —
        // see the `curv` line below. TPI is lifted out of the struct literal
        // only because `tpi_hi` is a second pass over `tpi_broad`.
        let tpi_fine =
            if need.tpi { analysis::tpi(inp.field, gw, gh, r_fine, inp.world) } else { Vec::new() };
        let tpi_broad = if need.tpi {
            analysis::tpi(inp.field, gw, gh, r_broad, inp.world)
        } else {
            Vec::new()
        };
        let tpi_hi = if need.commanding && !tpi_broad.is_empty() {
            sep_min_max(&tpi_broad, gw, gh, r_fine, inp.world).1
        } else {
            Vec::new()
        };
        let r_view = if cell_km > 0.0 {
            ((VIEW_RADIUS_KM / cell_km).round() as i64).clamp(VIEW_MIN_CELLS, VIEW_MAX_CELLS)
        } else {
            VIEW_MIN_CELLS
        };
        let obs = if need.viewshed && cell_km > 0.0 {
            view_observers(inp)
        } else {
            Vec::new()
        };
        // No observers, no field — **not** a field of zeros. The difference is
        // the whole `NoTerrain` contract: a zero-filled `vis` is a field that
        // exists and answers "nobody", and every viewshed detector would take
        // it and run.
        let vis = if !obs.is_empty() {
            analysis::visibility(
                inp.field,
                gw,
                gh,
                inp.world,
                &obs,
                &analysis::ViewParams {
                    radius_cells: r_view,
                    cell_m: cell_km * 1000.0,
                    m_per_unit: inp.mpu(),
                    eye_m: VIEW_EYE_M,
                    target_m: VIEW_TARGET_M,
                    earth_radius_m: VIEW_EARTH_RADIUS_M,
                },
            )
        } else {
            Vec::new()
        };
        // Ruling AT: lay a **fresh** refined viewshed over the coarse field for
        // the cells it covers. Three gates, each one a way to get this wrong:
        //  * `vis` non-empty — with no observers the field is deliberately
        //    absent (`NoTerrain`), and a refined result must not conjure one;
        //  * `need.viewshed` — `vis` is only ever built for it;
        //  * `status == Fresh` against these very inputs — checked here, at the
        //    one place the overlay is applied, so no caller can feed a stale
        //    result by forgetting to check. Stale falls back to coarse.
        let mut vis = vis;
        let mut refined = None;
        if let Some(rv) = inp.refined_view {
            if need.viewshed
                && !vis.is_empty()
                && rv.status(inp) == refined_view::RefineStatus::Fresh
            {
                rv.overlay_onto(&mut vis, gw);
                refined = Some((rv.rect, rv.radius_cells));
            }
        }
        Derived {
            slope: if need.slope { analysis::slope(inp.field, gw, gh) } else { Vec::new() },
            // §5: curvature is evaluated after a blur, never on the raw field,
            // "so Cartalith does not interpret individual high-frequency DEM
            // noise as geological structure".
            curv: if need.curv {
                analysis::curvature_at(inp.field, gw, gh, r_fine, inp.world)
            } else {
                Vec::new()
            },
            tpi_fine,
            tpi_broad,
            hmin,
            hmax,
            vis,
            tpi_hi,
            r_fine,
            r_broad,
            r_view,
            refined,
        }
    }

    /// The viewshed horizon a causal chain should quote for cell `i`, as the
    /// text it prints: `"40 km"` from the coarse field, and `"40 km (refined)"`
    /// where a fresh refined viewshed (Ruling AT) supplied this cell's value.
    /// The coarse branch is exactly the old
    /// `fmt_km(r_view as f64 * cell_km)`, so a world never refined prints what
    /// it always did.
    fn view_reach_label(&self, i: usize, gw: usize, cell_km: f64) -> String {
        if let Some((rect, r)) = self.refined {
            if gw > 0 && rect.contains(i % gw, i / gw) {
                return format!("{} (refined)", fmt_km(r as f64 * cell_km));
            }
        }
        fmt_km(self.r_view as f64 * cell_km)
    }

    /// Slope at cell `i`; 0.0 where the raster was not built or `i` is out of range.
    /// Unlike `vis`, 0.0 here means "absent", not a measurement.
    fn slope(&self, i: usize) -> f32 {
        self.slope.get(i).copied().unwrap_or(0.0)
    }
    /// Curvature at cell `i`; 0.0 where not built or out of range (absent, not a
    /// measurement).
    fn curv(&self, i: usize) -> f32 {
        self.curv.get(i).copied().unwrap_or(0.0)
    }
    /// Fine-window topographic position at cell `i`; 0.0 where not built or out of
    /// range (absent, not a measurement).
    fn tpi_fine(&self, i: usize) -> f32 {
        self.tpi_fine.get(i).copied().unwrap_or(0.0)
    }
    /// Broad-window topographic position at cell `i`; 0.0 where not built or out of
    /// range (absent, not a measurement).
    fn tpi_broad(&self, i: usize) -> f32 {
        self.tpi_broad.get(i).copied().unwrap_or(0.0)
    }
    /// §9's `V(x)` at one cell, `0.0` where the field was not built. A zero is
    /// a real answer — "no observer in the set can see this cell" — and the
    /// detectors that read it treat it as one.
    fn vis(&self, i: usize) -> f64 {
        self.vis.get(i).copied().unwrap_or(0.0) as f64
    }
    /// `max − min` over the broad window — **identical to
    /// [`analysis::local_relief`] at the same radius**, and
    /// `relief_agrees_with_the_analysis_module` pins that.
    fn relief(&self, i: usize) -> f32 {
        match (self.hmax.get(i), self.hmin.get(i)) {
            (Some(hi), Some(lo)) if hi.is_finite() && lo.is_finite() => hi - lo,
            _ => 0.0,
        }
    }
}

/// **§9's observer set** — the bounded list of important places a landmark is
/// judged to be visible *from*, and the reason this pass is affordable.
///
/// §9 names settlements, roads, crossings, passes and ports; this takes the
/// first two, which are the two this pass already has as entities rather than
/// as rasters. A pass or a port is a *cell*, and a cell is already inside some
/// settlement's or some road's horizon far more often than not — adding them
/// would multiply the cost by their count and move the field very little.
///
/// Route sampling is §10 verbatim: walk each visible polyline and drop an
/// observer every [`VIEW_WAY_SAMPLE_KM`], carrying the remainder across
/// segment joins so a wiggly road is not over-sampled relative to a straight
/// one.
///
/// **Settlements first.** Over [`VIEW_OBSERVER_CAP`] the list is strided, not
/// truncated, so the sample stays spread over the map; and the road samples
/// are strided to whatever the settlements leave, so a crowded world loses
/// road detail before it loses towns.
fn view_observers(inp: &LandmarkInputs<'_>) -> Vec<analysis::ViewObserver> {
    view_observers_with(inp, VIEW_WAY_SAMPLE_KM, VIEW_WAY_WEIGHT, VIEW_OBSERVER_CAP, None)
}

/// [`view_observers`] with its three tunables and an optional reach filter
/// exposed: the one body both the coarse pass and Ruling AT's refined pass
/// ([`refined_view`]) build their observer sets from, so the refined set is
/// the coarse set's rules at a finer sample and not a second implementation
/// that could drift.
///
/// `way_sample_km`, `way_weight` and `cap` are [`VIEW_WAY_SAMPLE_KM`],
/// [`VIEW_WAY_WEIGHT`] and [`VIEW_OBSERVER_CAP`] for the coarse pass. `reach`,
/// when `Some`, keeps only observers within that Chebyshev distance (cells) of
/// the given rectangle, the observers that can possibly light one of its
/// cells, **before** the stride, so the cap is spent on observers that matter
/// to the view rather than on the whole map. `None` is the coarse pass and
/// changes nothing; `view_observers` delegating here is what keeps the default
/// byte-identical.
fn view_observers_with(
    inp: &LandmarkInputs<'_>,
    way_sample_km: f64,
    way_weight: f32,
    cap: usize,
    reach: Option<(&refined_view::ViewRect, i64)>,
) -> Vec<analysis::ViewObserver> {
    let (gw, gh) = (inp.gw, inp.gh);
    let cell_km = inp.cell_km();
    let in_reach = |x: usize, y: usize| match reach {
        None => true,
        Some((rect, r)) => rect.within_reach(x, y, r, gw, gh, inp.world),
    };
    let towns: Vec<analysis::ViewObserver> = inp
        .settlements
        .iter()
        .filter(|s| s.x < gw && s.y < gh && in_reach(s.x, s.y))
        .map(|s| analysis::ViewObserver { x: s.x, y: s.y, weight: 1.0 })
        .collect();
    let mut road: Vec<analysis::ViewObserver> = Vec::new();
    let step = if cell_km > 0.0 { (way_sample_km / cell_km).max(1.0) } else { 1.0 };
    for w in inp.ways {
        if w.hidden || w.pts.len() < 2 {
            continue;
        }
        // `step`, so the first point of every way is sampled.
        let mut carry = step;
        for pair in w.pts.windows(2) {
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            if !ax.is_finite() || !ay.is_finite() || !bx.is_finite() || !by.is_finite() {
                continue;
            }
            let mut dx = bx - ax;
            let dy = by - ay;
            // The seam rule `WayGrid::build` and `Ctx::influence` both use.
            if inp.world {
                let gwf = gw as f64;
                if dx > gwf * 0.5 {
                    dx -= gwf;
                } else if dx < -gwf * 0.5 {
                    dx += gwf;
                }
            }
            let len = (dx * dx + dy * dy).sqrt();
            if !(len > 0.0) {
                continue;
            }
            let mut t = 0f64;
            loop {
                let want = step - carry;
                if t + want > len {
                    carry += len - t;
                    break;
                }
                t += want;
                carry = 0.0;
                let f = t / len;
                let y = ay + dy * f;
                if !(y >= 0.0) || y >= gh as f64 {
                    continue;
                }
                let mut x = (ax + dx * f).floor() as i64;
                if inp.world {
                    x = x.rem_euclid(gw as i64);
                } else if x < 0 || x >= gw as i64 {
                    continue;
                }
                if !in_reach(x as usize, y.floor() as usize) {
                    continue;
                }
                road.push(analysis::ViewObserver {
                    x: x as usize,
                    y: y.floor() as usize,
                    weight: way_weight,
                });
            }
        }
    }
    let mut out = stride_to(towns, cap);
    let room = cap.saturating_sub(out.len());
    out.append(&mut stride_to(road, room));
    out
}

/// At most `cap` of `v`, evenly spread through it rather than taken from the
/// front — a truncated observer list would put every observer in one corner of
/// the map, which is a different field, not a cheaper one.
fn stride_to(
    v: Vec<analysis::ViewObserver>,
    cap: usize,
) -> Vec<analysis::ViewObserver> {
    if cap == 0 {
        return Vec::new();
    }
    if v.len() <= cap {
        return v;
    }
    let step = (v.len() as f64 / cap as f64).ceil().max(1.0) as usize;
    let mut out: Vec<analysis::ViewObserver> = v.into_iter().step_by(step).collect();
    out.truncate(cap);
    out
}

/// The separable min and max of `field` over a `rad`-cell window — the two
/// halves [`analysis::local_relief`] subtracts.
///
/// Written here rather than called from there because this pass needs the two
/// **separately**: the maximum answers "is this cell a local summit" (the peak
/// detector's domain test) and the minimum answers "how far does it fall away"
/// (its prominence proxy). Calling `local_relief` as well would run the same
/// `O(n · r)` separable pass a second time for a difference this already has.
/// The window rule matches it exactly — X wraps when `world`, Y always clamps.
///
/// Both passes are parallel over output rows, added 2026-09-01 for
/// [`cartalith_terrain::analysis`]'s `box_h` reason and with its guarantee:
/// this is called five times per landmark run (once at `r_broad` from
/// `Derived::build`, then again at `r_fine` from `pool_ridge` and from each of
/// `pool_resource`'s three invocations) and was the single largest line in the
/// pass. Each output cell still takes its own min and max over its own window
/// in the same order; only whole rows go to different cores, so the output is
/// bit-identical and `relief_agrees_with_the_analysis_module` still pins it.
fn sep_min_max(field: &[f32], gw: usize, gh: usize, rad: i64, world: bool) -> (Vec<f32>, Vec<f32>) {
    let n = gw * gh;
    let mut hmin = vec![0f32; n];
    let mut hmax = vec![0f32; n];
    if n == 0 || field.len() != n {
        return (hmin, hmax);
    }
    let rad = rad.max(0);
    let (w, h) = (gw as i64, gh as i64);
    let mut rmin = vec![0f32; n];
    let mut rmax = vec![0f32; n];
    rmin.par_chunks_mut(gw).zip(rmax.par_chunks_mut(gw)).enumerate().for_each(
        |(y, (lo_row, hi_row))| {
            let row = y * gw;
            for x in 0..gw {
                let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
                for d in -rad..=rad {
                    let mut xx = x as i64 + d;
                    if world {
                        xx = xx.rem_euclid(w);
                    } else if xx < 0 || xx >= w {
                        continue;
                    }
                    let v = field[row + xx as usize];
                    if v < lo {
                        lo = v;
                    }
                    if v > hi {
                        hi = v;
                    }
                }
                lo_row[x] = lo;
                hi_row[x] = hi;
            }
        },
    );
    hmin.par_chunks_mut(gw).zip(hmax.par_chunks_mut(gw)).enumerate().for_each(
        |(y, (lo_row, hi_row))| {
            for x in 0..gw {
                let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
                for d in -rad..=rad {
                    let yy = y as i64 + d;
                    if yy < 0 || yy >= h {
                        continue;
                    }
                    let j = yy as usize * gw + x;
                    if rmin[j] < lo {
                        lo = rmin[j];
                    }
                    if rmax[j] > hi {
                        hi = rmax[j];
                    }
                }
                lo_row[x] = lo;
                hi_row[x] = hi;
            }
        },
    );
    (hmin, hmax)
}

// ===========================================================================
// §12 — the way network, as a graph rather than a mask
// ===========================================================================

/// A way's class as a `0..=3` load rank. **Not Category C**: `civ_classify_way`
/// already draws these four lines at peak corridor usage 8 / 5 / 3, and that
/// usage count is §13's "transportation demand" as the network pass itself
/// measured it. This function only orders what that one decided.
///
/// Keyed on [`crate::way_class::WayClass`], the one class set the planner and
/// router read (found-bug sweep 2026-10-11, R4): an exhaustive `match`, so a new
/// class is a compile error here, and a test walks `WayClass::ALL`. It is a load
/// rank, not a speed, so it is deliberately not derived from the planner row.
/// `None` for a sea lane, which is never a generated way and has no load rank --
/// not a rank-0 stand-in.
fn way_rank(c: crate::way_class::WayClass) -> Option<u8> {
    use crate::way_class::WayClass as C;
    match c {
        // A village's dirt track (`_civConnectVillageAddons`) carries no
        // corridor-usage count at all, so it ranks with the least-used class.
        C::Track | C::Ancient => Some(0),
        C::Road => Some(1),
        C::Regional => Some(2),
        C::Highway => Some(3),
        C::SeaLane => None,
    }
}

/// [`way_rank`]'s inverse, for a causal chain. The four words are
/// `civ_classify_way`'s own class names, so a chain that says "a regional road"
/// names the class the network pass actually assigned rather than a second
/// vocabulary invented here.
fn rank_label(r: u8) -> &'static str {
    match r {
        3 => "highway",
        2 => "regional road",
        1 => "road",
        _ => "track",
    }
}

/// Per-cell facts read off [`LandmarkInputs::ways`], built once.
///
/// **Two arrays, and the first one is the point.** `ways_here` counts
/// *distinct polylines*, not stroke pixels — which is exactly what
/// `road_junction`'s own `not_built` reason demanded when it refused "a
/// junction at every crossing pixel". A way that doubles back through a cell
/// still counts once; two ways sharing a cell count twice.
struct WayGrid {
    /// Distinct ways through this cell. `0` means no way runs here, and is the
    /// presence test every way-reading detector uses for its domain.
    ways_here: Vec<u8>,
    /// [`way_rank`] of the busiest way on this cell. Meaningless where
    /// `ways_here` is `0`.
    rank: Vec<u8>,
}

impl WayGrid {
    /// Walks each polyline and stamps the cells it crosses.
    ///
    /// The polylines are **sparse** — `civ_smooth_path` emits a Catmull-Rom
    /// control set, and the road-consolidation golden's own case-1 ways are
    /// three points spanning a whole map — so a segment is stepped at
    /// [`WAY_STEP_CELLS`] rather than taken as two endpoints. The step is a
    /// sampling rate, not a threshold: any value below one cell visits every
    /// cell the segment crosses.
    fn build(ways: &[crate::Way], gw: usize, gh: usize, world: bool) -> WayGrid {
        let n = gw.saturating_mul(gh);
        let mut g = WayGrid { ways_here: vec![0u8; n], rank: vec![0u8; n] };
        if n == 0 {
            return g;
        }
        // One stamp per cell, so a way that revisits a cell is counted once.
        let mut stamp = vec![u32::MAX; n];
        for (wi, w) in ways.iter().enumerate() {
            if w.hidden || w.pts.len() < 2 {
                continue;
            }
            // A generated way is never a sea lane, so `None` cannot occur; if
            // it ever did, that way would have no load rank and is skipped.
            let Some(rank) = way_rank(crate::way_class::WayClass::from(w.way_type)) else { continue };
            let mut mark = |x: f64, y: f64| {
                if !x.is_finite() || !y.is_finite() {
                    return;
                }
                let yy = y.floor();
                if !(yy >= 0.0) || yy >= gh as f64 {
                    return;
                }
                let mut xx = x.floor() as i64;
                if world {
                    xx = xx.rem_euclid(gw as i64);
                } else if xx < 0 || xx >= gw as i64 {
                    return;
                }
                let i = yy as usize * gw + xx as usize;
                if stamp[i] != wi as u32 {
                    stamp[i] = wi as u32;
                    g.ways_here[i] = g.ways_here[i].saturating_add(1);
                }
                if rank > g.rank[i] {
                    g.rank[i] = rank;
                }
            };
            for pair in w.pts.windows(2) {
                let (ax, ay) = pair[0];
                let (bx, by) = pair[1];
                let mut dx = bx - ax;
                let dy = by - ay;
                // The same seam rule `Ctx::influence` uses: on a wrapping
                // world the short way round the cylinder is the real segment.
                if world {
                    let gwf = gw as f64;
                    if dx > gwf * 0.5 {
                        dx -= gwf;
                    } else if dx < -gwf * 0.5 {
                        dx += gwf;
                    }
                }
                let len = (dx * dx + dy * dy).sqrt();
                if !len.is_finite() {
                    continue;
                }
                let steps = ((len / WAY_STEP_CELLS).ceil() as i64).clamp(1, WAY_MAX_STEPS);
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    mark(ax + dx * t, ay + dy * t);
                }
            }
        }
        g
    }
}

/// **Category C, and a sampling rate rather than a claim.** Half a cell, so no
/// cell a segment passes through is skipped.
const WAY_STEP_CELLS: f64 = 0.5;
/// **A compute budget, not a geography.** A single corrupt or absurd control
/// point cannot turn one segment into an unbounded loop.
const WAY_MAX_STEPS: i64 = 100_000;

// ===========================================================================
// §30 step 8 — spatial competition
// ===========================================================================

/// Bucketed minimum-separation rejection over a suitability-sorted candidate
/// list.
///
/// **This is deliberately not Bridson (2007), and the reason is not
/// expedience.** `LANDMARK_UI_DESIGN.md` §9.3 makes the argument and this file
/// agrees with it: Bridson generates points *where none exist*, by dart-
/// throwing into empty space. Landmarks have a **fixed** candidate set — §30
/// generates candidates at step 5, scores them at step 7 and spaces them at
/// step 8 — so the correct algorithm is rejection over a sorted list, and
/// dart-throwing would be answering a different question.
///
/// The bucketing follows `cartalith-assets/src/placement.rs`'s shipped
/// `relief_fits`/`relief_take` pair, deliberately and in shape rather than by
/// dependency (this crate does not and should not depend on `cartalith-assets`
/// for a spacing test). Three things are carried across on purpose:
///
/// - the bucket edge is the **largest** separation any placed point can exert,
///   so a 3×3 bucket neighbourhood is sufficient to find every possible
///   conflict;
/// - the test is on squared distance, never a square root;
/// - the edge is hardened against a non-finite or zero separation, which is
///   what reference v1.27 fixed in `ScatterRule::spacing` after a NaN collapsed
///   the bucket grid to one cell.
///
/// One thing `placement.rs` does not need is a rule for what happens when two
/// candidates want *different* radii, which §16's `r = f(class, …)` forces.
///
/// **The rule is the candidate's own radius, and the alternative was tried and
/// measured before being rejected.** The obvious reading of §16 — "a major
/// landmark should also exert a competition/exclusion radius" — is
/// `sep = max(r_candidate, r_placed)`, so that a continental landmark keeps a
/// local one away and not merely the other way round. That was implemented
/// first. It makes every minor class vestigial, and not by a little:
///
/// > A set of landmarks packed at their own separation `r` sits at roughly
/// > `0.866·r²` of area per point, while each one's exclusion disc is `π·r²` —
/// > about 3.6× larger. So the moment a class is placed at anything near its
/// > own packing density, the **union of its discs covers the map**, and under
/// > a `max` rule every smaller-radius class after it is excluded everywhere.
///
/// Measured on this file's own fixture: with `max`, six Regional kinds filling
/// their caps left Cliff, Mine and Waterfall at **zero placed** with every
/// surviving candidate rejected on spacing. That is not §16's "prevents
/// procedural landmark saturation"; it is a class hierarchy that deletes three
/// of its four tiers.
///
/// So `r` is read as **how much room a landmark of this class needs**, which is
/// what §16's own ladder actually says ("Minor landmark → small exclusion
/// radius … World landmark → very large exclusion radius"). Majors are placed
/// first (see [`generate`]), so they still get their space; minors then fill in
/// between them at their own, smaller separation. The invariant this leaves is
/// `d(a, b) >= min(r_a, r_b)` for every placed pair, and
/// `a_placed_landmark_is_never_inside_its_own_exclusion_radius` asserts it.
///
/// **A second, weaker field of the same type holds the hand-placed icons**
/// (owner ruling 14) — a separate [`Buckets`] rather than a seeding of these,
/// because an icon exerts [`MANUAL_ICON_EXCLUSION_KM`] and not the
/// candidate's class radius, and `fits` reads one radius per query. That
/// constant's own doc carries the measurement that decided it, and it is the
/// same collapse this `max`-versus-own argument is about.
///
/// One disclosure: `design/landmark-generation/Dock.dc.html`'s viewport legend
/// reads "rejected candidate — inside a placed one's ring", which is the `max`
/// reading. The artboard draws one highlighted type at a time, where the two
/// rules are identical; they differ only across classes, and there the measured
/// consequence above decides it.
struct Buckets {
    cell: f64,
    bw: usize,
    bh: usize,
    gw: f64,
    world: bool,
    b: Vec<Vec<(f64, f64)>>,
}

impl Buckets {
    /// An empty bucket grid whose bucket side is `max_radius` (floored at 1.0 if it
    /// is non-finite or <= 1). `fits` searches a 3x3 neighbourhood, which is complete
    /// only because the side is at least the largest radius ever asked about.
    fn new(gw: usize, gh: usize, world: bool, max_radius: f64) -> Buckets {
        let cell = if max_radius.is_finite() && max_radius > 1.0 { max_radius } else { 1.0 };
        let bw = ((gw as f64 / cell).ceil() as usize).max(1);
        let bh = ((gh as f64 / cell).ceil() as usize).max(1);
        Buckets { cell, bw, bh, gw: gw as f64, world, b: vec![Vec::new(); bw * bh] }
    }

    /// Horizontal distance between `a` and `b`; the short way round the seam only
    /// when the map wraps (`world`). Only x wraps; y never does.
    fn dx(&self, a: f64, b: f64) -> f64 {
        let mut d = a - b;
        if self.world && self.gw > 0.0 {
            if d > self.gw * 0.5 {
                d -= self.gw;
            } else if d < -self.gw * 0.5 {
                d += self.gw;
            }
        }
        d
    }

    /// True if a point of exclusion radius `r` at (x, y) is clear of every placed
    /// point. Searches the 3x3 buckets around it, so it is complete only for `r` up
    /// to the bucket side. A non-finite or non-positive `r` is treated as 0 and always
    /// fits, and a NaN placed point never blocks (every comparison against NaN is
    /// false).
    fn fits(&self, x: f64, y: f64, r: f64) -> bool {
        let r = if r.is_finite() && r > 0.0 { r } else { 0.0 };
        let bx = (x / self.cell) as i64;
        let by = (y / self.cell) as i64;
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let ny = by + dy;
                if ny < 0 || ny as usize >= self.bh {
                    continue;
                }
                let mut nx = bx + dx;
                if self.world {
                    nx = nx.rem_euclid(self.bw as i64);
                } else if nx < 0 || nx as usize >= self.bw {
                    continue;
                }
                for &(qx, qy) in &self.b[ny as usize * self.bw + nx as usize] {
                    let ddx = self.dx(qx, x);
                    let ddy = qy - y;
                    if r > 0.0 && ddx * ddx + ddy * ddy < r * r {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// The squared distance, in cells, to the **nearest** placed point inside
    /// `r` — `None` when nothing is, which is the same answer [`fits`](Self::
    /// fits) gives as `true`.
    ///
    /// Called only for a candidate [`fits`](Self::fits) has already turned
    /// away, so it is off the hot path by construction: it exists to answer
    /// *how close* the blocker was, which is the whole of
    /// [`LandmarkReject::needs_crowding`]. `fits` keeps its early return
    /// precisely because this one cannot have it — "is there a conflict" can
    /// stop at the first, "which conflict is nearest" cannot.
    fn nearest_conflict_sq(&self, x: f64, y: f64, r: f64) -> Option<f64> {
        let r = if r.is_finite() && r > 0.0 { r } else { 0.0 };
        if r == 0.0 {
            return None;
        }
        let bx = (x / self.cell) as i64;
        let by = (y / self.cell) as i64;
        let mut best: Option<f64> = None;
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let ny = by + dy;
                if ny < 0 || ny as usize >= self.bh {
                    continue;
                }
                let mut nx = bx + dx;
                if self.world {
                    nx = nx.rem_euclid(self.bw as i64);
                } else if nx < 0 || nx as usize >= self.bw {
                    continue;
                }
                for &(qx, qy) in &self.b[ny as usize * self.bw + nx as usize] {
                    let ddx = self.dx(qx, x);
                    let ddy = qy - y;
                    let d2 = ddx * ddx + ddy * ddy;
                    // `!(d2 >= r * r)` rather than `d2 < r * r`: a NaN
                    // coordinate must be rejected here the way it is in
                    // `fits`, not silently accepted as "far away".
                    if !(d2 >= r * r) && !best.is_some_and(|b| b <= d2) {
                        best = Some(d2);
                    }
                }
            }
        }
        best
    }

    /// Records a placed point in its bucket. The bucket index is clamped, so a NaN
    /// or negative coordinate lands in bucket 0 instead of indexing out of range.
    fn take(&mut self, x: f64, y: f64) {
        let bx = ((x / self.cell) as usize).min(self.bw - 1);
        let by = ((y / self.cell) as usize).min(self.bh - 1);
        self.b[by * self.bw + bx].push((x, y));
    }
}

// ===========================================================================
// Candidates and the suitability sum (§30 steps 5-7, §17)
// ===========================================================================

/// One surviving candidate: where it is, and the real measured facts that put
/// it there.
struct Cand {
    i: usize,
    x: usize,
    y: usize,
    /// §22's `causal_chain`, cause first. The type label is appended at
    /// placement, so this is the part derived from the fields.
    facts: Vec<String>,
}

/// A kind's candidate pool: the survivors, how many were lost to a hard
/// constraint before scoring, and the terms of its §17 sum.
struct Pool {
    cands: Vec<Cand>,
    rejected_constraint: usize,
    /// `(label, weight, raw value per candidate)`. **Every weight is
    /// Category C** — see the constants each detector uses.
    terms: Vec<(&'static str, f64, Vec<f32>)>,
    /// **Every candidate is authored**: the owner put it there, so §30 step
    /// 8's spacing rings — the class ring and the hand-placed-icon ring — do
    /// not apply to it (Ruling CF item 7, 2026-10-12: *"a battle the owner
    /// draws is exempt"*). Only [`pool_battlefield`] sets it, because a
    /// Battlefield's whole domain is drawn battles. A placed authored
    /// landmark still TAKES its place in the spacing field, so every
    /// generated landmark placed after it still keeps its distance. Must
    /// never be set by a detector that chooses its own cells.
    authored: bool,
    /// **Every candidate reinterprets another kind's feature** (research §26), so it may sit on
    /// the cell of the physical landmark it reads and is held apart only from its own kind: its
    /// placements are neither blocked by nor entered into the shared spacing field. Set only by
    /// `cultural_kinds::pool_interpreted`; must never be set by a detector that chooses its own
    /// cells, which would let two unrelated kinds share a spot.
    overlay: bool,
    /// **Scores the pool already computed**, one per candidate, used instead of
    /// [`weighted_sum`] over `terms`. Set only by a raised kind (`raised_kinds`) that
    /// scores its whole domain, then keeps the best few per group and builds facts for
    /// those alone, so the score of a kept candidate is the one it had among all of
    /// them. `None` is every other kind: `generate` sums `terms` as it always has.
    scores: Option<Vec<f64>>,
    /// **One placement per group** (Ruling IW: a patron raises one temple, a city one
    /// tomb, a faith one pilgrimage site): when non-empty, `group[k]` is candidate
    /// `k`'s group and the walk places at most one candidate per group, counting the
    /// rest as constraint rejects. Empty is every other kind, which the walk treats
    /// exactly as before.
    group: Vec<u64>,
    /// Per-candidate [`Landmark::label`] (Q11's siting-mode label), empty or one per
    /// candidate; `None` = the kind's own label.
    label: Vec<Option<&'static str>>,
    /// Per-candidate [`Landmark::figure`], empty or one per candidate.
    figure: Vec<Option<String>>,
}

impl Pool {
    /// An empty candidate pool, generated (not authored).
    fn new() -> Pool {
        Pool {
            cands: Vec::new(),
            rejected_constraint: 0,
            terms: Vec::new(),
            authored: false,
            overlay: false,
            scores: None,
            group: Vec::new(),
            label: Vec::new(),
            figure: Vec::new(),
        }
    }
    /// How many cells entered the funnel.
    fn candidates(&self) -> usize {
        self.cands.len() + self.rejected_constraint
    }
}

/// [`analysis::normalise`] over a compact per-candidate vector, with one
/// substitution.
///
/// `normalise` answers "no variation here" with all zeros, which is the right
/// answer for a raster and the wrong one for a suitability term: a pool of one
/// candidate has no variation and is not therefore a pool of zero quality, and
/// a term nobody differs on discriminates nobody. A degenerate term is
/// substituted with the neutral `0.5` so it neither promotes nor demotes.
fn norm_term(raw: &[f32]) -> Vec<f32> {
    if raw.is_empty() {
        return Vec::new();
    }
    let out = analysis::normalise(raw, |_| true);
    if out.iter().all(|v| *v == 0.0) {
        return vec![0.5f32; raw.len()];
    }
    out
}

// ===========================================================================
// Formatting for the causal chain
// ===========================================================================

/// The thousands separator on screen: a narrow no-break space (U+202F), as the shell's own `_thousands` writes, so a number
/// never breaks over two lines (Ruling LC item 7, Q-4).
const THIN: char = '\u{202f}';

/// `text` with every [`THIN`] as an ordinary space, for whatever leaves the screen: a note, an export, the assistant's
/// knowledge. Such text is searched, compared and typed again, where a character nobody sees only gets in the way.
pub fn plain_numbers(text: &str) -> String {
    text.replace(THIN, " ")
}

/// `12400` → `12 400`, with [`THIN`]. The design's own worked example writes flow that way.
fn thousands(v: f64) -> String {
    let neg = v < 0.0;
    let s = format!("{}", v.abs().round() as i64);
    let mut out = String::new();
    let b = s.as_bytes();
    for (k, ch) in b.iter().enumerate() {
        if k > 0 && (b.len() - k) % 3 == 0 {
            out.push(THIN);
        }
        out.push(*ch as char);
    }
    if neg {
        format!("-{}", out)
    } else {
        out
    }
}

/// Whole metres with a thousands separator and unit, as the causal chains print
/// them: `"1 240 m"`.
fn fmt_m(v: f64) -> String {
    format!("{} m", thousands(v))
}

/// A 0..1 fraction as a rounded whole-number percent with a space before the
/// sign, as the causal chains print it: `"46 %"`.
fn fmt_pct(v: f64) -> String {
    format!("{:.0} %", v * 100.0)
}

/// A dissolution depth in metres to one decimal, `"4.1 m"`: GF-5's depths
/// are a few metres (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-5 measured": means of
/// 3 to 11 m), so [`fmt_m`]'s whole metres would print most as 3 or 4.
fn fmt_dm(v: f64) -> String {
    format!("{:.1} m", v)
}

/// Only ever asked of a distance to a settlement that exists — every caller
/// is behind a non-empty-settlements test — so there is no infinity to handle.
fn fmt_km(v: f64) -> String {
    format!("{} km", thousands(v))
}

// ===========================================================================
// §27 — determinism
// ===========================================================================

/// §27's `seed_L = Hash(worldSeed, featureID, landmarkClass,
/// generationVersion)`.
///
/// A plain 64-bit mixer, not `cartalith_rng::Mulberry32` and not
/// `cartalith_noise::hash`: this pass draws no random numbers at all, so what
/// is wanted here is a stable *starting point* for a later stream, not a
/// stream. Deriving it from the cell index rather than from the placement
/// order is what makes it survive a cap change — move Waterfall from 40 to 41
/// and the forty that were already there keep their seeds.
///
/// **It is not the landmark's identity, and the line above used to call it
/// one.** The four arguments carry no `kind`, so two kinds of the same class
/// placed on one cell hash to the same number — reachable, because
/// `cross_type_competition == false` gives each kind its own exclusion field.
/// [`Landmark::key`] is the identity; this is the seed, and widening it would
/// move every existing landmark's value for no gain this port can yet spend.
///
/// Its loop looks like the FNV-1a folds elsewhere and is not one (REFACTOR_PLAN.md D-9): it takes whole words and mixes
/// after each. Another fold would give every landmark another seed.
fn landmark_seed(world_seed: u64, feature: u64, class: LandmarkClass, version: u64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in [world_seed, feature, class.index() as u64, version] {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
    }
    h
}

/// [`Landmark::seed`] recomputed from what a project archive carries, for
/// `cartalith-godot`'s `project_bridge.rs`.
///
/// **`entities/landmarks.json` does not store the seed, and cannot.**
/// `SAVEFILE_COMPAT.md` §14.1 puts every integer in the format inside
/// ±(2^53 − 1), because a JavaScript reader would silently corrupt anything
/// larger, and its last paragraph closes the other door too: *"There are no
/// string-encoded integers anywhere in this format and none should be
/// added."* A 64-bit hash fits neither rule. So the archive carries the three
/// things this is a function of — the world seed in `project.json`, the grid
/// width, and the row's own `kind`/`x`/`y` — and the value is rebuilt here,
/// beside the definition it must agree with rather than in the reader.
///
/// `None` when `kind` is not in [`kinds`], which is also the condition under
/// which the archive reader drops the row: there is no class for it, so there
/// is no seed either.
///
/// `seed_for_matches_every_seed_a_real_run_produced` asserts the agreement
/// over every landmark of a real world — including the `feature == y * gw + x`
/// step, which is otherwise an assumption about eighteen detectors.
///
/// The one thing it does **not** survive is a [`GENERATOR_VERSION`] bump: this
/// recomputes at the version the reading build carries, not the writing one.
/// That is §27's versioned-generator rule doing exactly what it says — a
/// version bump is a declaration that landmarks may move — but it is a real
/// difference from a stored value and is stated rather than left to be found.
pub fn seed_for(world_seed: u64, gw: usize, kind: &str, x: usize, y: usize) -> Option<u64> {
    let spec = kind_spec(kind)?;
    Some(landmark_seed(world_seed, (y * gw + x) as u64, spec.class, GENERATOR_VERSION))
}

// ===========================================================================
// Category C — every threshold and every weight, in one block
// ===========================================================================
//
// Research §31 is explicit that "S_castle, S_sacred, Importance = f(...)" are
// **Cartalith synthesis**, not established science, and that the distinction
// must stay visible in source. Everything in this block is Category C. Nothing
// in it is measured, cited or derived; all of it is an engineering choice made
// so the pass produces a defensible landmark set on a real world, and all of it
// is meant to be recalibrated. The two exceptions that are NOT Category C are
// named where they are used: the channel-initiation threshold comes from
// `cartalith_hydrology::river_flow_thresh` (the engine's one canonical copy),
// and PEAK_MIN_PROMINENCE_M is deliberately the value the shipped Measure tool
// already calls prominent.

/// A waterfall's minimum drop from the cell to its downstream receiver.
const WATERFALL_MIN_DROP_M: f64 = 40.0;
/// A waterfall's minimum gradient, as rise over run. Grid-scale, not
/// waterfall-scale: a real fall is sub-cell, and what this asks is that the
/// *reach* be steep.
const WATERFALL_MIN_GRADIENT: f64 = 0.06;
/// A waterfall needs a river, not a rill: this many times the canonical
/// channel-initiation threshold.
const WATERFALL_MIN_FLOW_MULT: f64 = 2.0;
/// **§7's waterfall constraint block as one predicate** -- `drop_m` the drop
/// from the cell to its receiver in metres, `gradient` the cell's gradient as
/// rise over run ([`LandmarkInputs::gradient`]'s, see [`landmark_gradient`]),
/// `flow` its accumulated discharge and `flow_thresh` the canonical
/// channel-initiation threshold (`cartalith_hydrology::river_flow_thresh`).
///
/// Why public (RR-4, `RIVER_REALISM_SCOPE.md`, Ruling ES item 3): the drawn
/// river marks a fall where the landmark pass would consider one, and the two
/// must read **one** definition, so a retune of [`WATERFALL_MIN_DROP_M`],
/// [`WATERFALL_MIN_GRADIENT`] or [`WATERFALL_MIN_FLOW_MULT`] moves both, and
/// every placed waterfall lies on a drawn fall by construction. Must never be
/// given a made-up reading: a NaN `flow` fails the test (`!(q >= min)`), as
/// `pool_waterfall`'s own inline test always did.
pub fn waterfall_constraints_hold(drop_m: f64, gradient: f64, flow: f64, flow_thresh: f64) -> bool {
    !(drop_m < WATERFALL_MIN_DROP_M || gradient < WATERFALL_MIN_GRADIENT || !(flow >= flow_thresh * WATERFALL_MIN_FLOW_MULT))
}

/// The landmark pass's waterfall drop floor in metres ([`WATERFALL_MIN_DROP_M`]),
/// for a caller outside this crate that must state the same floor (RR-4's
/// rock-led falls). Never a second copy of the number.
pub fn waterfall_min_drop_m() -> f64 {
    WATERFALL_MIN_DROP_M
}

/// [`analysis::slope`]'s resolution-scaled output at one cell as a real
/// gradient (rise over run), for a map `width_km` wide whose field maps
/// `sea_level..1` onto `0..peak_m` -- [`LandmarkInputs::gradient`]'s own
/// arithmetic, exposed so the drawn river (RR-4) reads the gradient the
/// waterfall detector reads. `0.0` for a map with no width (the detector's
/// own answer there), never a plausible slope.
pub fn landmark_gradient(slope_scaled: f32, sea_level: f64, peak_m: f64, width_km: f64) -> f64 {
    let run_m = width_km * 1000.0;
    if !(run_m > 0.0) {
        return 0.0;
    }
    let d = 1.0 - sea_level;
    let mpu = peak_m / if d == 0.0 { 1e-6 } else { d };
    slope_scaled as f64 * mpu / run_m
}

/// §7's four terms. `S = w_g·G + w_q·Q + w_c·C + w_r·R`, with two
/// substitutions stated rather than hidden: §7's `C` (channel confinement) is
/// read as local relief around the channel, and §7's `R` (geological
/// resistance / lithological contrast) is **dropped**, because a per-cell
/// contrast field does not exist in this engine and inventing one would be the
/// fabrication this module refuses everywhere else.
const WATERFALL_TERMS: [(&str, f64); 4] = [
    ("river gradient", 0.35),
    ("vertical drop", 0.30),
    ("flow magnitude", 0.20),
    ("channel confinement", 0.15),
];
/// GF-6 (`GEOLOGY_FIRST_SCOPE.md` §4.7, §4.11, "Waterfall: reads the
/// knickpoints"): waterfall scoring with §4.7's knickpoints present
/// ([`RockView::knickpoints`]). §7's dropped `R` (lithological contrast)
/// returns as the knickpoint, where a river leaves a stronger cap for its
/// weaker substrate (1 on a knickpoint, 0 off it), at 0.30, and the four
/// [`WATERFALL_TERMS`] are scaled to 0.70, as [`SPRING_TERMS_KARST`] does for
/// the spring line. Weights sum to 1.0. Category C: a judgement, source not
/// recorded. That a resistant cap over weak rock holds a falls is the
/// textbook form (Niagara); no source was verified here for the weight.
const WATERFALL_TERMS_ROCK: [(&str, f64); 5] = [
    ("river gradient", 0.245),
    ("vertical drop", 0.21),
    ("flow magnitude", 0.14),
    ("channel confinement", 0.105),
    ("resistant cap over weaker rock", 0.30),
];

/// A spring is a headwater, and a headwater on flat ground is a puddle.
const SPRING_MIN_RELIEF_M: f64 = 60.0;
/// Spring scoring weights: local relief 0.40, emergence slope 0.30, headwater flow 0.30.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const SPRING_TERMS: [(&str, f64); 3] =
    [("local relief", 0.40), ("emergence slope", 0.30), ("headwater flow", 0.30)];
/// GF-6: spring scoring with GF-5's spring line present
/// ([`LandmarkInputs::karst`]): the three [`SPRING_TERMS`] scaled to 0.70 and
/// a fourth, the permeable-over-impermeable contact (1 on a spring-line cell,
/// 0 off it), at 0.30, so a channel head that is also a contact spring ranks
/// above one that is not. Weights sum to 1.0. Category C: a judgement, source
/// not recorded. That water emerges where a permeable unit sits on an
/// impermeable one is the textbook contact spring; no source was verified
/// here for the weight.
const SPRING_TERMS_KARST: [(&str, f64); 4] = [
    ("local relief", 0.28),
    ("emergence slope", 0.21),
    ("headwater flow", 0.21),
    ("permeable-over-impermeable contact", 0.30),
];

/// GF-6, **Category C**: a cave opens in a face, and a face needs relief to
/// be one. Below [`SPRING_MIN_RELIEF_M`] because a cave mouth in a limestone
/// valley side is a smaller feature than a headwater's catchment relief; a
/// judgement, source not recorded.
const CAVE_MIN_RELIEF_M: f64 = 40.0;
/// GF-6: cave scoring weights: dissolution 0.45 (GF-5's rate is proportional
/// to runoff, the control on carbonate solution Ford & Williams 2007 is cited
/// for in `cartalith_erosion::karst::KARST_DEPTH_M`, not verified at the
/// source here), face slope 0.30, local relief 0.25. Weights sum to 1.0.
/// Category C: a judgement, source not recorded.
const CAVE_TERMS: [(&str, f64); 3] =
    [("dissolution", 0.45), ("face slope", 0.30), ("local relief", 0.25)];

/// The **second** largest tributary must itself be a real channel, or this is a
/// rill joining a river rather than two rivers meeting.
const CONFLUENCE_MIN_MINOR_FLOW_MULT: f64 = 1.0;
/// Confluence scoring weights: combined flow 0.45, stream order 0.35, valley relief 0.20.
/// The stream-order term is included only when the order raster is present, and
/// the rest renormalise over the terms that remain (see `weighted_sum`).
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const CONFLUENCE_TERMS: [(&str, f64); 3] =
    [("combined flow", 0.45), ("stream order", 0.35), ("valley relief", 0.20)];

/// Below this a lake is a pond. Stated in km² so it means the same thing at
/// every resolution.
const LAKE_MIN_AREA_KM2: f64 = 25.0;
/// Lake scoring weights: surface area 0.55, shore relief 0.30, elevation 0.15.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const LAKE_TERMS: [(&str, f64); 3] =
    [("surface area", 0.55), ("shore relief", 0.30), ("elevation", 0.15)];

/// `build_route_corridors` returns roughly `0..1`, and `DECISIONS.md` §7i
/// measured only 1.02 % of land above half strength on a real world. This
/// floor sits below that half-strength line on purpose: a pass is rare enough
/// already without asking for the rarest 1 %.
const PASS_MIN_CORRIDOR: f64 = 0.35;
/// §8: a pass needs "surrounding high terrain". Without a real barrier either
/// side this is a gap in a hill.
const PASS_MIN_FLANK_RELIEF_M: f64 = 200.0;
/// §8's `S_pass = w1·P + w2·C + w3·R + w4·A`. `P` is the corridor field, `C`
/// the flanking relief that makes it a connection rather than open ground, `R`
/// route accessibility (gentler is better), `A` accumulated transport demand —
/// the last read as settlement gravity, and simply absent from the sum when
/// there are no settlements.
const PASS_TERMS: [(&str, f64); 4] = [
    ("corridor strength", 0.40),
    ("flanking relief", 0.25),
    ("crossing ease", 0.20),
    ("settlement demand", 0.15),
];

/// **Saddle (M8, 2026-11-30): the summits on either side of a col must each
/// stand this far above it, and the valleys either way must fall this far
/// below it.** Not a new number: it is [`PEAK_MIN_PROMINENCE_M`], the Measure
/// tool's own "prominent summit" (100 m), so "a col between two summits" means
/// between two summits the Peak detector and the Measure tool would both call
/// prominent. The valley drop reuses the same 100 m as a labelled judgement:
/// a dip with less than that either way is a notch in a ridge, not a col.
const SADDLE_MIN_RELIEF_M: f64 = PEAK_MIN_PROMINENCE_M;
/// Saddle scoring weights: summit rise 0.40, valley drop 0.40, corridor
/// strength 0.20. Category C (see the block header above): a judgement. Rise
/// and drop are the two halves of the saddle-point test and weigh equally; the
/// corridor term, read from the golden-verified field, ranks a col that is
/// also easy to stand in above one that is a knife-edge.
const SADDLE_TERMS: [(&str, f64); 3] =
    [("summit rise", 0.40), ("valley drop", 0.40), ("corridor strength", 0.20)];

/// River crossing scoring weights: river size 0.45, way class 0.35, settlement
/// demand 0.20 (absent from the sum without settlements). Category C: a
/// judgement. The lowest crossing of a larger river carries more of the
/// world's traffic, which is the whole reason the "lowest bridging point" is a
/// landmark at all (see [`pool_river_crossing`]).
const RIVER_CROSSING_TERMS: [(&str, f64); 3] =
    [("river size", 0.45), ("way class", 0.35), ("settlement demand", 0.20)];

/// **Not Category C.** `RIDGE_PROMINENCE_M` in
/// `cartalith-godot/src/measure_bridge.rs` is 100.0, and that is what this
/// project's shipped Measure tool already calls a prominent summit along a
/// drawn section. `LANDMARK_GENERATION_SCOPE.md` M4 asks the 2D generalisation
/// to agree with the 1D tool rather than silently invent a second meaning of
/// "prominent"; using the same number is how.
const PEAK_MIN_PROMINENCE_M: f64 = 100.0;
/// Ruling AV (2026-09-24): a peak also scores the land it overlooks, read from
/// the coarse viewshed [`Derived::vis`] — the settlement and road observer
/// weight within [`VIEW_RADIUS_KM`] that can see the summit, which by the
/// symmetry of a sight line is the inhabited land the summit looks out over.
///
/// **Category C, and the weight is §19's own number.** Research §19 gives its
/// summit-shaped model, Sacred mountain, `0.20 F_visibility`; [`FORT_TERMS`]
/// carries the same `0.20` from §18. A peak is a physical landmark first, so
/// its view is given no more than that, and the three terrain terms keep
/// exactly the `40 : 30 : 30` ratios they had before, scaled by `0.8`. Where
/// no field exists — no settlement and no road to observe from — the term is
/// **omitted** rather than scored zero, [`weighted_sum`] renormalises, and
/// the weights are exactly the old three again.
const PEAK_TERMS: [(&str, f64); 4] = [
    ("prominence", 0.32),
    ("elevation", 0.24),
    ("topographic position", 0.24),
    ("land in view", 0.20),
];

/// A ridge crest must stand above its own surroundings, or it is a slope.
const RIDGE_MIN_TPI_M: f64 = 40.0;
/// Hard constraint: a ridge candidate needs at least this much local relief
/// (100 m) as well as `RIDGE_MIN_TPI_M`. Category C (see the block header above): a judgement, source not recorded.
const RIDGE_MIN_RELIEF_M: f64 = 100.0;
/// Ridge scoring weights: topographic position 0.40, crest relief 0.35, flank slope 0.25.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const RIDGE_TERMS: [(&str, f64); 3] =
    [("topographic position", 0.40), ("crest relief", 0.35), ("flank slope", 0.25)];

/// **Category C.** The value is kept from before GF-6, when it read
/// `resistance_field` and echoed `build_lithology`'s inline `res_hard` cut
/// (`cartalith-civ/src/lib.rs`); since GF-6 it reads §2.3's strength `s`
/// (`GEOLOGY_FIRST_SCOPE.md` §4.11 names this constant and keeps it). On
/// `s` it admits §2.3's strong and moderate rocks (sandstone and schist at
/// 0.60 and above) and refuses tuff (0.35), shale (0.30) and unconsolidated
/// material (0.10).
const ROCK_FORMATION_MIN_RESISTANCE: f64 = 0.55;
/// **Category C.** The neighbour-contrast this kind's own `not_built` reason
/// named as the missing half — uniformly hard ground is not a formation, a
/// hard patch inside soft ground is. Kept from before GF-6; on `s` it is a
/// step of at least one §2.3 Selby class (moderate 0.60 over weak 0.35, or
/// strong 0.85 over moderate 0.60).
const ROCK_FORMATION_MIN_CONTRAST: f64 = 0.20;
/// How much more one unit of `s` weighs than one metre of TPI in the key
/// rock formation's domain maximises (see [`pool_rock_formation`]). Not a
/// tuning value: it only has to make the smallest `s` step in §2.3's table
/// (0.05) outweigh the whole clamped TPI range ([`ROCK_FORMATION_KEY_TPI_M`]
/// either side), so the key is strength first and TPI only among equal
/// strength. 0.05 x 1e6 = 50 000 > 2 x 9 999.
const ROCK_FORMATION_KEY_S_PER_UNIT: f64 = 1.0e6;
/// The TPI clamp inside the domain key, metres. Arithmetic, not a judgement:
/// any TPI on a 4 000 m world lies inside it, and the clamp only guards the
/// strength-first ordering above.
const ROCK_FORMATION_KEY_TPI_M: f64 = 9_999.0;
/// **Category C**, smaller than [`RIDGE_MIN_TPI_M`]: an outcrop is a point
/// feature, not a crest line, and reads as "standing proud" at a smaller
/// rise than a whole ridge needs.
const ROCK_FORMATION_MIN_TPI_M: f64 = 30.0;
const ROCK_FORMATION_TERMS: [(&str, f64); 3] = [
    ("strength contrast", 0.45),
    ("stands above its surroundings", 0.30),
    ("local relief", 0.25),
];

/// A face, not a hillside — and stated for the grid this engine actually runs
/// on rather than for a rock climber.
///
/// A cell here spans kilometres, so no cell-scale gradient is ever literally
/// vertical: a true cliff is a sub-cell feature and this port cannot resolve
/// one. `0.18` is a fall of nearly a kilometre in five, which is the steepest
/// thing a kilometre-scale DEM can represent, and what it detects is the
/// escarpment that contains the cliff rather than the cliff itself. Said out
/// loud because the alternative is a threshold that reads as physical and
/// silently never fires.
const CLIFF_MIN_GRADIENT: f64 = 0.18;
/// Hard constraint: a cliff candidate needs at least this much relief (120 m)
/// across the face as well as `CLIFF_MIN_GRADIENT`. Category C (see the block header above): a judgement, source not recorded.
const CLIFF_MIN_RELIEF_M: f64 = 120.0;
/// Cliff scoring weights: face gradient 0.45, relief across the face 0.35, convex break 0.20.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const CLIFF_TERMS: [(&str, f64); 3] =
    [("face gradient", 0.45), ("relief across the face", 0.35), ("convex break", 0.20)];

/// A gorge sits *below* its surroundings — negative TPI is the whole test.
const GORGE_MAX_TPI_M: f64 = -50.0;
/// Hard constraint: a gorge candidate needs at least this much wall relief
/// (200 m) as well as `GORGE_MAX_TPI_M`. Category C (see the block header above): a judgement, source not recorded.
const GORGE_MIN_RELIEF_M: f64 = 200.0;
const GORGE_TERMS: [(&str, f64); 4] = [
    ("incision below the surroundings", 0.40),
    ("wall relief", 0.30),
    ("wall slope", 0.20),
    ("flow magnitude", 0.10),
];

/// Resource potentials are `0..1` after `build_resource_potentials`' scarcity
/// cut. This is the potential at which §14's "a valuable resource should
/// increase the probability of exploitation" becomes worth a landmark.
const MINE_MIN_POTENTIAL: f64 = 0.55;
/// Stone-potential floor (0.55) passed to `pool_resource` for Quarry; the same
/// value as `MINE_MIN_POTENTIAL` and for the same reason. Category C (see the block header above): a judgement, source not recorded.
const QUARRY_MIN_POTENTIAL: f64 = 0.55;
/// Same floor as [`MINE_MIN_POTENTIAL`]/[`QUARRY_MIN_POTENTIAL`], for the
/// same reason: no basis exists to call the residual resources rarer or
/// commoner than the ones the other two kinds already claim.
const EXTRACTION_MIN_POTENTIAL: f64 = 0.55;
/// §14's `P(L | R, S, C, T)`: `R` the resource value, `S`+`C` the settlement
/// structure and its connectivity (read as gravity, absent when there are no
/// settlements), `T` folded into `S`. "Workable ground" is the one term §14
/// does not name and this engine can measure: nobody sinks a shaft into a
/// cliff face.
const MINE_TERMS: [(&str, f64); 3] =
    [("ore potential", 0.55), ("workable ground", 0.20), ("settlement access", 0.25)];
/// Quarry scoring weights: stone potential 0.55, exposed face 0.20, settlement access 0.25.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const QUARRY_TERMS: [(&str, f64); 3] =
    [("stone potential", 0.55), ("exposed face", 0.20), ("settlement access", 0.25)];
/// [`EXTRACTION_RESOURCES`]' own §14 chain. `prefer_flat: true` at the call
/// site, same sense as Mine: a logging camp or a sulfur/alum pit wants ground
/// it can work, not a cliff.
const EXTRACTION_TERMS: [(&str, f64); 3] =
    [("extraction potential", 0.55), ("workable ground", 0.20), ("settlement access", 0.25)];

/// A shore you can build on.
const HARBOUR_MAX_GRADIENT: f64 = 0.06;
/// The fraction of the approach that must be land for the water to be
/// sheltered rather than open coast.
const HARBOUR_MIN_SHELTER: f64 = 0.45;
/// How far out "the approach" reaches, in km, capped in cells for the same
/// compute reason [`SCALE_MAX_CELLS`] exists.
const HARBOUR_SHELTER_KM: f64 = 8.0;
/// Compute cap on the shelter window: `HARBOUR_SHELTER_KM` is converted to cells
/// and clamped to `2..=` this (12), for the same reason `SCALE_MAX_CELLS` exists.
/// Where the cap binds, the window is shorter than 8 km. Category C (see the block header above): a judgement, source not recorded.
const HARBOUR_SHELTER_MAX_CELLS: i64 = 12;
const HARBOUR_TERMS: [(&str, f64); 4] = [
    ("shelter", 0.40),
    ("approach depth", 0.25),
    ("level shore", 0.15),
    ("settlement access", 0.20),
];

/// A ford is a river small enough to wade: at least a channel, at most this
/// many times the channel threshold.
const FORD_MIN_FLOW_MULT: f64 = 1.0;
/// Upper flow bound for a ford (8x the channel-initiation threshold). Bridge
/// site starts above it, so the two kinds partition one channel by this number.
/// Category C (see the block header above): a judgement, source not recorded.
const FORD_MAX_FLOW_MULT: f64 = 8.0;
/// A ford candidate whose river gradient exceeds this (0.08) is rejected: banks
/// too steep to wade. Category C (see the block header above): a judgement, source not recorded.
const FORD_MAX_GRADIENT: f64 = 0.08;
const FORD_TERMS: [(&str, f64); 4] = [
    ("shallow crossing", 0.35),
    ("gentle banks", 0.30),
    ("corridor value", 0.20),
    ("route demand", 0.15),
];

/// Two or more distinct **visible** way polylines on one cell.
///
/// **Category C in the number only**: that a junction is a graph property
/// rather than a raster crossing is [`WayGrid`]'s design. The number is `2`,
/// and it was `3` first — the argument for `3` was that "two is a corridor two
/// strokes happen to share", and that argument is wrong for the output this
/// pass actually reads, which is worth stating rather than quietly fixing.
///
/// `civ_consolidate_and_smooth_ways` claims cells **busiest-corridor-first**
/// and emits only each edge's unclaimed sub-runs, plus one already-claimed
/// connector cell at each cut. An edge whose whole path a busier one already
/// claimed emits a two-point way flagged `hidden`, which [`WayGrid`] skips
/// like every other consumer. So two *visible* strokes never merely share a
/// corridor: they touch only at a cut, and a cut is a branch leaving or
/// rejoining the trunk — a junction. Measured, on a world
/// `cartalith_engine::generate_terrain` really made (15 settlements, 31 ways
/// of which 15 hidden): 447 cells carry a way, **13** carry two and **2**
/// carry three. At `3` this kind placed two landmarks against a cap of twenty,
/// which is the "flag flipped, nothing generated" failure the funnel exists to
/// expose.
///
/// **That argument held for the claim, not for the drawing** (measured
/// 2026-11-13, `cartalith-godot`'s `way_census::measure_landmarks_on_merged_ways`):
/// on the reference's network the extend-back pass and corridors a cell or two
/// apart put two strokes side by side over long stretches, so 2 195 cells of
/// the owner's world carried two or more ways; with the merged network (Ruling
/// EU item 1, which draws a shared trunk once and joins a branch's end onto
/// the trunk's line) 293 do, 1 807 -> 319 and 1 556 -> 259 on the two 1024-wide
/// census worlds. Road junction still fills its cap of 20 on all three. The
/// number stays `2`.
const JUNCTION_MIN_WAYS: usize = 2;
/// Junction scoring weights: roads meeting 0.45, busiest road 0.30, settlement access 0.25.
/// The settlement term is included only when settlements exist; the rest
/// renormalise.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const JUNCTION_TERMS: [(&str, f64); 3] =
    [("roads meeting", 0.45), ("busiest road", 0.30), ("settlement access", 0.25)];

/// **Category C.** [`way_rank`] a way must reach before a market or a caravan
/// station is worth siting on it: `1` is `WayType::Road`, `civ_classify_way`'s
/// own peak-usage-3 line. A track carries no trade.
const TRADE_MIN_WAY_RANK: u8 = 1;

/// **Category C.** A market serves a catchment it sits inside: this is how far
/// from the nearest settlement a cell on a trade road can be and still be that
/// settlement's market rather than open road.
const MARKET_MAX_SETTLEMENT_KM: f64 = 40.0;
/// Market scoring weights: settlement access 0.45, road class 0.30, workable ground 0.25.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const MARKET_TERMS: [(&str, f64); 3] =
    [("settlement access", 0.45), ("road class", 0.30), ("workable ground", 0.25)];

/// **Category C, and deliberately more than [`MARKET_MAX_SETTLEMENT_KM`].**
/// §14's chain is `trade route → caravan station → market town`, so the two
/// are the same measurement with opposite senses: a market is inside a
/// settlement's reach, a station is in the gap between them. The 20 km band
/// between the two is neither, and is left empty on purpose — road that needs
/// no waystation and serves no market.
const CARAVAN_MIN_SETTLEMENT_KM: f64 = 60.0;
/// Caravan-station scoring weights: distance from any settlement 0.40, road class 0.35,
/// workable ground 0.25.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const CARAVAN_TERMS: [(&str, f64); 3] =
    [("distance from any settlement", 0.40), ("road class", 0.35), ("workable ground", 0.25)];

/// **Category C.** How many times the canonical channel-initiation threshold a
/// river must carry before a boat can work it, and therefore before a road
/// reaching it is a transhipment point rather than a bank. Well above
/// [`FORD_MAX_FLOW_MULT`]: water you can wade is not water you can ship on.
const DEPOT_NAVIGABLE_FLOW_MULT: f64 = 20.0;
/// Trade-depot scoring weights: road class 0.40, settlement access 0.35, workable ground 0.25.
/// The settlement term is included only when settlements exist; the rest
/// renormalise.
/// Weights sum to 1.0. Category C (see the block header above): a judgement, source not recorded.
const DEPOT_TERMS: [(&str, f64); 3] =
    [("road class", 0.40), ("settlement access", 0.35), ("workable ground", 0.25)];

/// **Category C.** The longest overland carry a Portage may bridge, in km.
/// A judgement, not a measured law: for scale, the Grand Portage trail
/// (Minnesota, the fur trade's best-known long carry) is about 13.7 km
/// (8.5 miles), and 20 km leaves room above it without admitting a carry
/// nobody would shoulder a boat over. Converted to cells with
/// [`Ctx::cells`] and capped at [`PORTAGE_MAX_CELLS`].
const PORTAGE_MAX_CARRY_KM: f64 = 20.0;
/// The search window's cap in cells, for the same compute reason as
/// [`SCALE_MAX_CELLS`] (the same number): every head of navigation scans a
/// `(2r+1)²` window, and on a coarse-celled map an uncapped 20 km would not
/// grow the honest answer, only the cost.
const PORTAGE_MAX_CELLS: i64 = 40;
/// **Category B.** How many times its own length the water way round must be
/// before a carry is worth making: the ratio of overland to river transport
/// cost, so the carry pays when `round × river cost > carry × land cost`.
/// Source: Duncan-Jones's reading of Diocletian's Price Edict (AD 301), sea :
/// river : land ≈ 1 : 4.9 : 28–56 per unit of goods and distance (R. Duncan-
/// Jones, *The Economy of the Roman Empire*, 1974) — the ratio here is the
/// cheap-land end, 28 / 4.9 ≈ 5.7. An ancient-world figure applied to a
/// fictional one, which is what makes it B rather than A.
///
/// The water way round is measured from below — each landing's path down its
/// own river to that river's outlet, summed, with the leg between the two
/// outlets left out — so a candidate that passes passes on an underestimate.
/// It is what refuses the near-coast case, two river mouths a few km apart,
/// where nobody carries a boat because sailing round is shorter.
///
/// *Disclosed: this replaced an unsourced 10.0 the same day, after the
/// measurement in `portages_place_on_a_world_generate_terrain_really_made`
/// (three 256 × 192 worlds, 87 heads of navigation) found the best carries
/// saving 3–8 × their length and 10.0 placing none. The sourced ratio is the
/// reason for the number, not the count it produces.*
const PORTAGE_MIN_DETOUR_RATIO: f64 = 28.0 / 4.9;
/// Portage scoring weights: water route saved 0.45, short carry 0.30, low
/// climb 0.25. Weights sum to 1.0. Category C (see the block header above): a
/// judgement, source not recorded. "Saved" leads because saving distance is
/// what a portage is for; the carry's length and its climb are what it costs.
const PORTAGE_TERMS: [(&str, f64); 3] =
    [("water route saved", 0.45), ("short carry", 0.30), ("low climb", 0.25)];

/// **Category C.** A former site with a live settlement this close has been
/// reoccupied or absorbed, not abandoned: its ground is still lived on. A
/// judgement, source not recorded. In km, like every separation here, so it
/// means the same at 512 and at 8192 (§28).
const ABANDONED_CLEAR_KM: f64 = 5.0;
/// Abandoned-settlement scoring: the place's population at its last record,
/// weight 1.0 — a larger place leaves the larger mark. One term, so the
/// weight only says the term is in the sum. Category C (see the block header
/// above): a judgement, source not recorded.
const ABANDONED_TERMS: [(&str, f64); 1] = [("former size", 1.0)];
/// Ancient-road scoring weights: former class 0.50, length 0.50 — a highway
/// fallen out of use outranks a track, a long road a short one. Weights sum to
/// 1.0. Category C (see the block header above): a judgement, source not
/// recorded.
const ANCIENT_ROAD_TERMS: [(&str, f64); 2] = [("former class", 0.50), ("length", 0.50)];

/// §12's own worked example: "a bridge located at a major river bottleneck can
/// score highly because it reduces travel cost between otherwise separated
/// regions". The bottleneck test needs no new constant — the boundary is
/// [`FORD_MAX_FLOW_MULT`], read from the other side. Below it the road wades
/// across and the landmark is a Ford; above it the road needs a bridge, and
/// the two kinds partition the same channel by the one number that separates
/// them rather than double-counting the cells.
const BRIDGE_TERMS: [(&str, f64); 4] = [
    ("flow to be spanned", 0.35),
    ("road class", 0.30),
    ("abutment ground", 0.20),
    ("settlement access", 0.15),
];

/// **The viewshed sizing decision, made here and stated out loud.**
///
/// `LANDMARK_GENERATION_SCOPE.md` M7 records this as "blocked on an owner
/// decision on the accuracy/cost tradeoff" and deliberately chooses no number.
/// These six constants are that number, taken as a **conservative default
/// subject to owner revision** rather than left blocking — the same posture
/// `LOD_DETAIL_SCOPE.md`'s six owner questions already ship with. What was
/// decided, and why:
///
/// 1. **A bounded horizon, not the map.** A naive all-pairs viewshed is
///    `O(n²)` — 4.5 × 10¹⁵ cell pairs at the 8 192² ceiling, which is not a
///    budget, it is a refusal. 40 km is roughly where a real landmark stops
///    being a feature of *this* place: the geometric horizon from 100 m of
///    elevation is 36 km, and haze takes most of what is past it.
/// 2. **A bounded observer set, not every cell.** §9's own framing — `V(x) =
///    Σ w_i · visibility(i, x)` over *important* places, not over the grid.
///    [`view_observers`] builds it from the settlements and §10's route
///    samples, capped at [`VIEW_OBSERVER_CAP`]. That makes the whole pass
///    `O(k · r²)` in the observer count and the radius, and **independent of
///    the grid size**.
/// 3. **Curvature is kept, because it was measured and it is not small.** At
///    this radius the refracted drop `d² / 2R_eff` is **109 m** at 40 km and
///    27 m at 20 km, against a default `peak_m` of 4 000 m. Dropping it would
///    make a 2 m observer on a plain see 40 km of flat ground, which is wrong
///    by an order of magnitude — the real two-horizon distance for a 2 m eye
///    and a 10 m target is 17.5 km, and
///    `the_curvature_term_ends_a_flat_plains_visibility_at_the_horizon` pins
///    exactly that. It costs one multiply per cell visited.
///
/// ## What it costs, measured
///
/// `cargo test -p cartalith-civ --lib -- --test-threads=1`, this machine,
/// 2026-09-21, on worlds `cartalith_engine::generate_terrain` really made at
/// 800 km across (seed 24601). Median of 7 for the field, of 5 for the pass,
/// the harness run alone:
///
/// | grid | cell | observers | radius | **`analysis::visibility`** | whole landmark pass, these five disarmed → armed |
/// |---|---|---|---|---|---|
/// | 256 × 192 | 3.12 km | 210 | 13 cells (41 km) | **2.75 ms** (2.72..2.87) | 21.9 → 26.6 ms |
/// | 512 × 384 | 1.56 km | 234 | 26 cells (41 km) | **10.37 ms** (10.34..10.49) | 100.9 → 116.2 ms |
/// | 1024 × 768 | 0.78 km | 209 | 51 cells (40 km) | **30.50 ms** (30.25..30.76) | 434.7 → 488.7 ms |
/// | 2048 × 1536 | 0.39 km | 185 | 102 cells (40 km) | **137.96 ms** (97.10..142.52) | — |
///
/// Four times the cells for four times the cost is `r²`, not `n` — the grid
/// grew 64-fold across those rows and the radius is what moved the number. The
/// whole field is a tenth of the pass it sits inside at every size measured.
///
/// **The consequence of the cell clamps, stated rather than hidden** (the same
/// disclosure [`SCALE_MAX_CELLS`] carries): the radius is clamped in *cells*
/// at both ends, so on a very coarse world it means more than 40 km and on a
/// very fine one less. At 800 km it is honest up to 2048 (see
/// [`VIEW_MAX_CELLS`]); at 4096 the cap means 20 km and at 8192 it means 10
/// km, and on a 40 000 km world at 512 the *floor* of two cells means 156 km.
const VIEW_RADIUS_KM: f64 = 40.0;
/// The compute bound on [`VIEW_RADIUS_KM`], in cells, and **the number the
/// cost is actually decided by** — the pass is `O(r²)` per observer.
///
/// `104`, and not a round number, because `800 km / 2048` is a 0.39 km cell
/// and [`VIEW_RADIUS_KM`] is 102 cells there: this is the smallest cap that
/// leaves the stated 40 km *true* at the resolution this project actually
/// ships (`analysis::box_h`'s own doc comment names 2048 as the shipping
/// default). It was 48 first, which cost 36.5 ms instead of 138 ms at that
/// size and quietly meant 19 km — a constant whose name is twice its effect is
/// the kind of thing that gets quoted later as if it were the radius.
const VIEW_MAX_CELLS: i64 = 104;
/// Below two cells a viewshed is the cell's own neighbourhood and says
/// nothing — [`SCALE_MIN_CELLS`]' reasoning, for the same reason.
const VIEW_MIN_CELLS: i64 = 2;
/// **Category C, and a cost ceiling rather than a claim about importance.**
/// The pass is linear in this. 256 observers at a 48-cell radius is about
/// 4.8 million cell visits, which is the budget this row was blocked on.
/// Settlements are taken first and route samples fill what is left, so a world
/// with more than 256 towns loses road samples before it loses towns.
const VIEW_OBSERVER_CAP: usize = 256;
/// **§10's "sample observation points"**, in km of way per observer. Ten km is
/// about a quarter of the horizon, so consecutive samples see overlapping
/// ground and a road contributes a band rather than a string of discs.
const VIEW_WAY_SAMPLE_KM: f64 = 10.0;
/// **Category C — §9's `w_i`, "observer importance".** A settlement is `1.0`;
/// a point on a road is half that, because a town watches its own horizon all
/// day and a traveller passes once. The two numbers are the whole of the
/// weighting model, and a consumer reads only their sum.
const VIEW_WAY_WEIGHT: f32 = 0.5;
/// Eye height above the observer's own ground, in metres. A person.
/// Category C (see the block header above): a rounded standing-eye height, a judgement, source not
/// recorded; the observer-side half of the line-of-sight test with [`VIEW_TARGET_M`].
const VIEW_EYE_M: f64 = 2.0;
/// The height of what is being looked at, above its own ground, in metres —
/// a tower, a monument, a fortification, not the bare cell.
const VIEW_TARGET_M: f64 = 10.0;
/// **The standard refracted Earth radius**: `6 371 km × 1.149`, the usual
/// `k = 0.13` atmospheric-refraction correction folded into the radius so the
/// drop is a plain `d² / 2R`. **Not Category C** — this is surveying practice,
/// and it is the same planet the rest of this engine's km-and-metres already
/// assume.
const VIEW_EARTH_RADIUS_M: f64 = 7_320_000.0;

/// **Category C.** How far a fortification can be from the thing it guards and
/// still be guarding it — one day's march, and just above the 34 km Regional
/// exclusion radius the design's own artboards draw, so a fort and the town it
/// watches are never forced onto the same ring.
///
/// **Read from both sides, exactly as [`FORD_MAX_FLOW_MULT`] is.** A hilltop
/// inside this distance of a settlement is a Fort; one outside it is a
/// Watchtower. One number, two kinds, no cell claimed twice — and
/// `the_four_military_kinds_partition_one_set_of_hilltops` pins it.
const FORT_SETTLEMENT_REACH_KM: f64 = 35.0;
/// **Category C.** How far the fortification sits from the pass or the
/// crossing it overlooks. A fortified pass is not *in* the gap — it is on the
/// shoulder above it, which is both what a real one is and what keeps this
/// kind off `mountain_pass`'s own cell.
const GARRISON_REACH_KM: f64 = 10.0;
/// [`SCALE_MAX_CELLS`]' bound, applied to [`GARRISON_REACH_KM`]: this one is a
/// per-candidate square scan rather than a separable pass, so its square is
/// paid once per hilltop.
const GARRISON_REACH_MAX_CELLS: i64 = 12;
/// **Category C**, between [`RIDGE_MIN_TPI_M`] (40) and [`PEAK_MIN_PROMINENCE_M`]
/// (100): commanding ground is more than a swell and less than a summit.
const GARRISON_MIN_TPI_M: f64 = 60.0;
/// **Category C.** You can build a keep on a steep hill and not on a face —
/// well below [`CLIFF_MIN_GRADIENT`], well above [`HARBOUR_MAX_GRADIENT`].
const GARRISON_MAX_GRADIENT: f64 = 0.12;

/// §18's `S_castle`, **with one term dropped and said so**:
/// `0.20·F_visibility + 0.20·F_strategic + 0.15·F_route + 0.15·F_settlement +
/// 0.10·F_slope + 0.10·F_water + 0.10·F_political`. `F_political` is not here.
/// A faction/territory field does now reach this pass
/// ([`LandmarkInputs::territory`]) — [`pool_border_marker`] is its consumer —
/// but Fort, Watchtower and the two fortified kinds stay as they were:
/// folding `F_political` into a hilltop model these four already place well
/// without it is a separate decision, not a leftover gap, and inventing the
/// term before that decision would be the fabrication this module refuses
/// everywhere else — the same treatment [`WATERFALL_TERMS`] gives §7's `R`.
/// The remaining six renormalise (see [`weighted_sum`]), so the ratios §18
/// states are preserved exactly.
///
/// The four military kinds share one set of six measurements and differ only
/// in these weights and in their domain test. A weight of `0.0` means the
/// term is not part of that kind's model at all.
const FORT_TERMS: [(&str, f64); 6] = [
    ("visibility", 0.20),
    ("commanding ground", 0.20),
    ("route access", 0.15),
    ("settlement demand", 0.15),
    ("buildable slope", 0.10),
    ("water at hand", 0.10),
];
/// `kinds()`' own reason for this type reads "a watchtower is visibility and
/// nothing else", and these weights are that sentence: half the model is the
/// viewshed, and what is left is the ground it stands on and the road it
/// watches. Water and buildable slope carry `0.0` — a tower is not a garrison
/// and does not need a well or a bailey.
const WATCHTOWER_TERMS: [(&str, f64); 6] = [
    ("visibility", 0.50),
    ("commanding ground", 0.25),
    ("route access", 0.15),
    ("settlement demand", 0.10),
    ("buildable slope", 0.00),
    ("water at hand", 0.00),
];
/// [`FORT_TERMS`] with the route weight raised at the settlement term's
/// expense: what a fortified pass exists for is the corridor, and §8's own
/// `S_pass` already ranks the gap itself.
const FORTIFIED_PASS_TERMS: [(&str, f64); 6] = [
    ("visibility", 0.20),
    ("commanding ground", 0.25),
    ("route access", 0.25),
    ("settlement demand", 0.10),
    ("buildable slope", 0.10),
    ("water at hand", 0.10),
];
/// [`FORTIFIED_PASS_TERMS`]' shape over water instead of over a gap: the
/// water term is the crossing, so it carries what the pass model gives the
/// corridor.
const FORTIFIED_CROSSING_TERMS: [(&str, f64); 6] = [
    ("visibility", 0.20),
    ("commanding ground", 0.20),
    ("route access", 0.20),
    ("settlement demand", 0.10),
    ("buildable slope", 0.10),
    ("water at hand", 0.20),
];

/// **Category C**, and the same line `build_lithology` already draws: its own
/// `volc_th` is `0.35` (`cartalith-civ/src/lib.rs`), so a cell this pass calls
/// volcanic is a cell the geology map already calls volcanic. Inventing a
/// second threshold would be two engines disagreeing about one rock.
const VOLCANIC_MIN_ACTIVITY: f64 = 0.35;
/// A cone is seen before it is reached. §9.3 files this among the six
/// viewshed-dominant types, so visibility carries nearly as much as the
/// volcanism that defines the kind.
const VOLCANIC_TERMS: [(&str, f64); 3] = [
    ("volcanic activity", 0.45),
    ("visibility", 0.30),
    ("stands above its surroundings", 0.25),
];

/// §13's distance-decay exponent `β`.
const GRAVITY_BETA: f64 = 1.5;

/// §24's importance model. "A feature becomes important because something
/// makes it important" — so the terms are the physical case the pass already
/// made for it, the class it was graded into, and how much human activity is
/// within reach of it. **The viewshed term §18 and §19 both weight most
/// heavily is missing**, and every importance below is therefore computed on a
/// model short of its largest human-significance term; the panel discloses
/// that per row rather than in a footnote.
const IMPORTANCE_TERMS: [(&str, f64); 3] =
    [("suitability", 0.45), ("class", 0.25), ("settlement reach", 0.30)];

/// The raw `class` term of [`IMPORTANCE_TERMS`], before normalisation.
fn class_weight(c: LandmarkClass) -> f32 {
    match c {
        LandmarkClass::Continental => 1.00,
        LandmarkClass::Regional => 0.70,
        LandmarkClass::Cultural => 0.50,
        LandmarkClass::Local => 0.40,
    }
}

// ===========================================================================
// The working context
// ===========================================================================

/// Per-cell upstream structure read off the receiver tree — the confluence
/// entity `LANDMARK_GENERATION_SCOPE.md` M2 calls "the one real new piece",
/// since the reference leaves confluences implicit in `recv`.
struct Upstream {
    count: Vec<u16>,
    /// Largest and second-largest upstream channel flow entering this cell.
    max1: Vec<f32>,
    max2: Vec<f32>,
}

/// Everything a detector reads, in one place: borrowed, length-checked views of
/// every optional raster, the derived layers, the upstream tree, the way grid and
/// the channel threshold. Built once per pass by `Ctx::build` and read-only for
/// detectors (no method takes `&mut self`); a detector must never index an
/// optional raster without going through these checked views.
struct Ctx<'a> {
    inp: &'a LandmarkInputs<'a>,
    d: Derived,
    flow: Option<&'a [f32]>,
    chan: Option<&'a [u8]>,
    recv: Option<&'a [i32]>,
    order: Option<&'a [i16]>,
    water: Option<&'a [u8]>,
    corridors: Option<&'a [f32]>,
    /// [`LandmarkInputs::rock`], `None` unless it fits the grid.
    rock: Option<&'a RockView>,
    territory: Option<&'a [i32]>,
    /// [`LandmarkInputs::karst`], `None` unless it fits the grid.
    karst: Option<&'a KarstView>,
    /// [`LandmarkInputs::biome`], `None` unless it fits the grid.
    biome: Option<&'a [u8]>,
    /// [`LandmarkInputs::temperature`], `None` unless it fits the grid.
    temp: Option<&'a [f32]>,
    up: Option<Upstream>,
    /// `None` when nothing armed reads the way network, or when the caller
    /// passed no ways at all — the same "absent input, honest `NoTerrain`"
    /// contract every optional raster here has.
    ways: Option<WayGrid>,
    flow_thresh: f64,
    cell_km: f64,
    n: usize,
}

impl<'a> Ctx<'a> {
    /// Builds the context. The upstream tree `up` exists only when channel, receiver
    /// and flow are all present. `flow_thresh` comes from
    /// `cartalith_hydrology::river_flow_thresh`; if the map width or grid is invalid it
    /// falls back to `n * 0.0004`, and a non-finite or non-positive result becomes 1.0
    /// so no detector divides by zero or compares against NaN. The way grid is built
    /// only when some kind needs it and the way list is non-empty.
    fn build(inp: &'a LandmarkInputs<'a>, need: Needs) -> Ctx<'a> {
        let n = inp.n();
        let flow = inp.grid(inp.flow);
        let chan = inp.grid(inp.channel);
        let recv = inp.grid(inp.recv);
        let up = match (chan, recv, flow) {
            (Some(ch), Some(rv), Some(fl)) => {
                let mut u = Upstream {
                    count: vec![0u16; n],
                    max1: vec![0f32; n],
                    max2: vec![0f32; n],
                };
                for i in 0..n {
                    if ch[i] == 0 {
                        continue;
                    }
                    let r = rv[i];
                    if r < 0 || r as usize >= n {
                        continue;
                    }
                    let j = r as usize;
                    u.count[j] = u.count[j].saturating_add(1);
                    let f = fl[i];
                    if f > u.max1[j] {
                        u.max2[j] = u.max1[j];
                        u.max1[j] = f;
                    } else if f > u.max2[j] {
                        u.max2[j] = f;
                    }
                }
                Some(u)
            }
            _ => None,
        };
        // The canonical channel-initiation threshold, not a local invention.
        // `world_gw` is `gw` here: this pass runs on the world's own grid, not
        // on an LOD tile.
        let flow_thresh = if inp.width_km > 0.0 && inp.gw > 0 && inp.gh > 0 {
            cartalith_hydrology::river_flow_thresh(inp.gw, inp.gh, inp.gw, inp.width_km)
        } else {
            (inp.gw * inp.gh) as f64 * 0.0004
        };
        Ctx {
            inp,
            d: Derived::build(inp, need),
            flow,
            chan,
            recv,
            order: inp.grid(inp.order),
            water: inp.grid(inp.water),
            corridors: inp.grid(inp.corridors),
            rock: inp.rock.filter(|r| r.fits(n)),
            territory: inp.grid(inp.territory),
            karst: inp.karst.filter(|k| k.fits(n)),
            biome: inp.grid(inp.biome),
            temp: inp.grid(inp.temperature),
            up,
            ways: if need.ways && !inp.ways.is_empty() {
                Some(WayGrid::build(inp.ways, inp.gw, inp.gh, inp.world))
            } else {
                None
            },
            flow_thresh: if flow_thresh.is_finite() && flow_thresh > 0.0 { flow_thresh } else { 1.0 },
            cell_km: inp.cell_km(),
            n,
        }
    }

    /// The water mask decides when it is present, because it knows about
    /// above-sea lakes the bare height test cannot see.
    fn is_land(&self, i: usize) -> bool {
        match self.water {
            Some(w) => w[i] == 0,
            None => self.inp.field[i] as f64 >= self.inp.sea_level,
        }
    }

    /// True for ocean. With a water mask, only mask value 1 is ocean (0 is land and
    /// 2 is a lake, which is neither land nor ocean); without a mask it is
    /// `field < sea`, the complement of `is_land`.
    fn is_ocean(&self, i: usize) -> bool {
        match self.water {
            Some(w) => w[i] == 1,
            None => (self.inp.field[i] as f64) < self.inp.sea_level,
        }
    }

    /// Index of the neighbour at offset (dx, dy), wrapping x on a world map and `None`
    /// off the grid; y never wraps.
    fn nb(&self, x: usize, y: usize, dx: i64, dy: i64) -> Option<usize> {
        let (gw, gh) = (self.inp.gw as i64, self.inp.gh as i64);
        let yy = y as i64 + dy;
        if yy < 0 || yy >= gh {
            return None;
        }
        let mut xx = x as i64 + dx;
        if self.inp.world {
            xx = xx.rem_euclid(gw);
        } else if xx < 0 || xx >= gw {
            return None;
        }
        Some(yy as usize * self.inp.gw + xx as usize)
    }

    /// §13's `I(x) = Σ P_i / d_c(x, i)^β` — **Category B**, and with one
    /// simplification stated rather than glossed: `d_c` is straight-line
    /// distance in km, not least-cost distance. §12 is right that 10 km across
    /// a range is not 10 km along a valley, and the least-cost machinery does
    /// exist in this crate (`civ_dijkstra_path`, `WayRouter`) — but running a
    /// Dijkstra per candidate is not affordable inside a button-driven pass,
    /// and the honest description of what this returns is "how much settled
    /// weight is nearby", not "how reachable this is".
    fn influence(&self, x: usize, y: usize) -> f64 {
        if self.inp.settlements.is_empty() {
            return 0.0;
        }
        let cell = if self.cell_km > 0.0 { self.cell_km } else { 1.0 };
        let mut acc = 0f64;
        for s in self.inp.settlements {
            let mut dx = s.x as f64 - x as f64;
            if self.inp.world {
                let gw = self.inp.gw as f64;
                if dx > gw * 0.5 {
                    dx -= gw;
                } else if dx < -gw * 0.5 {
                    dx += gw;
                }
            }
            let dy = s.y as f64 - y as f64;
            let d_km = ((dx * dx + dy * dy).sqrt() * cell).max(cell);
            let p = if s.population.is_finite() && s.population > 0.0 { s.population } else { 0.0 };
            acc += p / js_pow(d_km, GRAVITY_BETA);
        }
        acc
    }

    /// Straight-line km to the nearest settlement, `f64::INFINITY` when there
    /// are none.
    ///
    /// **Deliberately straight-line, and only ever asked of a cell that is
    /// already on a way.** The objection `market_site`'s own `not_built`
    /// reason raised — that straight-line proximity "would put markets on the
    /// wrong side of mountains" — is answered by the domain, not by the
    /// metric: a cell on a routed way is by construction on a least-cost path
    /// the network pass already laid down, so there is no mountain between it
    /// and the network. Running a Dijkstra per candidate to refine the last
    /// few km is the cost `Ctx::influence` already declines for the same
    /// reason.
    fn nearest_settlement_km(&self, x: usize, y: usize) -> f64 {
        let cell = if self.cell_km > 0.0 { self.cell_km } else { 1.0 };
        let mut best = f64::INFINITY;
        for s in self.inp.settlements {
            let mut dx = s.x as f64 - x as f64;
            if self.inp.world {
                let gw = self.inp.gw as f64;
                if dx > gw * 0.5 {
                    dx -= gw;
                } else if dx < -gw * 0.5 {
                    dx += gw;
                }
            }
            let dy = s.y as f64 - y as f64;
            let d = (dx * dx + dy * dy).sqrt() * cell;
            if d < best {
                best = d;
            }
        }
        best
    }

    /// A distance in km as a cell radius, floored at one cell and capped at
    /// `max` for [`SCALE_MAX_CELLS`]' compute reason.
    fn cells(&self, km: f64, max: i64) -> i64 {
        if !(self.cell_km > 0.0) {
            return 1;
        }
        ((km / self.cell_km).round() as i64).clamp(1, max)
    }

    /// The maximum of `f` over a `rad`-cell square window around `(x, y)`.
    ///
    /// **Per candidate, deliberately, and not a [`sep_min_max`] pass.** That
    /// one answers the same question for every cell on the map and its own doc
    /// comment records it as the largest line in this pass; the military
    /// detectors ask it of a few thousand hilltops, where `(2r+1)²` per
    /// candidate is far the cheaper of the two.
    fn window_max(&self, x: usize, y: usize, rad: i64, f: impl Fn(usize) -> f64) -> f64 {
        let mut best = f64::NEG_INFINITY;
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                if let Some(j) = self.nb(x, y, dx, dy) {
                    let v = f(j);
                    if v > best {
                        best = v;
                    }
                }
            }
        }
        best
    }

    /// Metres above sea level at cell `i`; delegates to `LandmarkInputs::elevation_m`.
    fn elev_m(&self, i: usize) -> f64 {
        self.inp.elevation_m(i)
    }

    /// Local relief at cell `i` converted to metres by `LandmarkInputs::dh_m`; the
    /// underlying `Derived::relief` is 0.0 where the extrema rasters were not built
    /// (absent, not flat).
    fn relief_m(&self, i: usize) -> f64 {
        self.inp.dh_m(self.d.relief(i) as f64)
    }

    /// Gradient at cell `i`: the derived slope converted by `LandmarkInputs::gradient`,
    /// so detectors share one definition of gradient. 0.0 where slope was not built.
    fn gradient(&self, i: usize) -> f64 {
        self.inp.gradient(self.d.slope(i))
    }
}

// ===========================================================================
// §30 steps 5-6 — candidates and their hard constraints, one detector per kind
// ===========================================================================
//
// Every detector below returns `None` when an input it genuinely needs is
// absent. `None` becomes `LandmarkLimit::NoTerrain` with `candidates: 0`, and
// never a fabricated placement. Every detector's *domain* is deliberately a
// sparse, principled subset of the grid rather than "every land cell": a funnel
// that reports six million candidates has told the user nothing, and a sort
// over six million has cost the pass its interactivity.

/// §7's constraint block, verbatim: `river = true AND gradient > threshold AND
/// vertical drop > threshold AND flow accumulation > minimum`.
///
/// **GF-6** (`GEOLOGY_FIRST_SCOPE.md` §4.11, "Waterfall: reads the
/// knickpoints"): with [`RockView::knickpoints`] present (a world whose
/// processes read rock), a fifth term scores a candidate on a knickpoint
/// ([`WATERFALL_TERMS_ROCK`]) and its facts name the two rocks. The domain
/// and the constraints are unchanged: a knickpoint with no drop is not a
/// waterfall. **Without knickpoints nothing here differs from before GF-6**
/// by control flow: the facts and the terms are the old ones.
fn pool_waterfall(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    let flow = c.flow?;
    let recv = c.recv?;
    let knick = c.rock.and_then(|r| r.knickpoints.as_deref().map(|k| (r, k)));
    let mut p = Pool::new();
    let (mut t_g, mut t_d, mut t_q, mut t_c, mut t_k) = (vec![], vec![], vec![], vec![], vec![]);
    for i in 0..c.n {
        if chan[i] == 0 || !c.is_land(i) {
            continue;
        }
        let r = recv[i];
        let drop_m = if r >= 0 && (r as usize) < c.n {
            c.inp.dh_m(c.inp.field[i] as f64 - c.inp.field[r as usize] as f64)
        } else {
            0.0
        };
        let grad = c.gradient(i);
        let q = flow[i] as f64;
        if !waterfall_constraints_hold(drop_m, grad, q, c.flow_thresh) {
            p.rejected_constraint += 1;
            continue;
        }
        let relief = c.relief_m(i);
        let (x, y) = (i % c.inp.gw, i / c.inp.gw);
        let mut facts = Vec::with_capacity(5);
        let on_knick = knick.is_some_and(|(_, k)| k[i]);
        if on_knick {
            // A knickpoint has a land receiver (`knickpoints`' own rule).
            let (rv, _) = knick.expect("on_knick implies the view");
            facts.push(format!(
                "where the river leaves {} for weaker {}",
                rv.exposed_name(i),
                rv.exposed_name(r as usize)
            ));
        }
        facts.push(format!("high local relief {}", fmt_m(relief)));
        facts.push(format!("steep river gradient {}", fmt_pct(grad)));
        facts.push(format!("vertical drop {}", fmt_m(drop_m)));
        facts.push(format!("flow {} cells", thousands(q)));
        p.cands.push(Cand { i, x, y, facts });
        t_g.push(grad as f32);
        t_d.push(drop_m as f32);
        t_q.push(q as f32);
        t_c.push(relief as f32);
        t_k.push(if on_knick { 1.0 } else { 0.0 });
    }
    p.terms = if knick.is_some() {
        vec![
            (WATERFALL_TERMS_ROCK[0].0, WATERFALL_TERMS_ROCK[0].1, t_g),
            (WATERFALL_TERMS_ROCK[1].0, WATERFALL_TERMS_ROCK[1].1, t_d),
            (WATERFALL_TERMS_ROCK[2].0, WATERFALL_TERMS_ROCK[2].1, t_q),
            (WATERFALL_TERMS_ROCK[3].0, WATERFALL_TERMS_ROCK[3].1, t_c),
            (WATERFALL_TERMS_ROCK[4].0, WATERFALL_TERMS_ROCK[4].1, t_k),
        ]
    } else {
        vec![
            (WATERFALL_TERMS[0].0, WATERFALL_TERMS[0].1, t_g),
            (WATERFALL_TERMS[1].0, WATERFALL_TERMS[1].1, t_d),
            (WATERFALL_TERMS[2].0, WATERFALL_TERMS[2].1, t_q),
            (WATERFALL_TERMS[3].0, WATERFALL_TERMS[3].1, t_c),
        ]
    };
    Some(p)
}

/// A spring is where a channel *starts*: a channel cell nothing upstream feeds.
///
/// **GF-6** (`GEOLOGY_FIRST_SCOPE.md` §4.11, "Spring: reads the spring
/// line"): with [`LandmarkInputs::karst`] present, GF-5's spring line is a
/// second domain. A spring-line cell is where a permeable cap over an
/// impermeable substrate has its contact at the surface, so water moving
/// down through the cap comes out there. It is a candidate unless a channel
/// with something upstream runs through it (that is the river crossing the
/// contact, not a spring), and a fourth term ([`SPRING_TERMS_KARST`]) scores
/// the contact. The relief minimum applies to both domains. **Without the
/// view, nothing here differs from before GF-6** by control flow: the domain
/// test is the old one, the facts are the old facts, and the terms are
/// [`SPRING_TERMS`].
fn pool_spring(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    let flow = c.flow?;
    let up = c.up.as_ref()?;
    let mut p = Pool::new();
    let (mut t_r, mut t_s, mut t_q, mut t_k) = (vec![], vec![], vec![], vec![]);
    for i in 0..c.n {
        let head = chan[i] != 0 && up.count[i] == 0;
        let contact = c.karst.is_some_and(|k| k.spring_line[i]);
        if !c.is_land(i) || !(head || contact) {
            continue;
        }
        if !head && chan[i] != 0 {
            // A spring-line cell a fed channel runs through: the river
            // crossing the contact. Not a candidate, so not counted.
            continue;
        }
        let relief = c.relief_m(i);
        if relief < SPRING_MIN_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % c.inp.gw, i / c.inp.gw);
        let q = flow[i] as f64;
        let mut facts = Vec::with_capacity(4);
        if head {
            facts.push("the head of a channel, with nothing upstream of it".to_string());
        }
        if contact {
            // `contact` implies the view is present.
            let k = c.karst.expect("a spring-line cell implies the karst view");
            facts.push(match k.substrate_name(i) {
                Some(sub) => format!("where permeable {} meets impermeable {} at the surface", k.exposed_name(i), sub),
                None => format!("where permeable {} meets an impermeable layer at the surface", k.exposed_name(i)),
            });
        }
        facts.push(format!("local relief {}", fmt_m(relief)));
        facts.push(format!("emerges at {}", fmt_m(c.elev_m(i))));
        p.cands.push(Cand { i, x, y, facts });
        t_r.push(relief as f32);
        t_s.push(c.gradient(i) as f32);
        t_q.push(q as f32);
        t_k.push(if contact { 1.0 } else { 0.0 });
    }
    p.terms = if c.karst.is_some() {
        vec![
            (SPRING_TERMS_KARST[0].0, SPRING_TERMS_KARST[0].1, t_r),
            (SPRING_TERMS_KARST[1].0, SPRING_TERMS_KARST[1].1, t_s),
            (SPRING_TERMS_KARST[2].0, SPRING_TERMS_KARST[2].1, t_q),
            (SPRING_TERMS_KARST[3].0, SPRING_TERMS_KARST[3].1, t_k),
        ]
    } else {
        vec![
            (SPRING_TERMS[0].0, SPRING_TERMS[0].1, t_r),
            (SPRING_TERMS[1].0, SPRING_TERMS[1].1, t_s),
            (SPRING_TERMS[2].0, SPRING_TERMS[2].1, t_q),
        ]
    };
    Some(p)
}

/// **GF-6's cave** (`GEOLOGY_FIRST_SCOPE.md` §4.11: "buildable on soluble
/// rock that karst has lowered"). Domain: a land cell GF-5's dissolution
/// acts on ([`KarstView::dissolution_m`] above zero, so soluble rock the
/// karst model dissolves) that is the steepest cell of its face within the
/// fine window, the way [`pool_cliff`] picks one cell per face. A cave mouth
/// opens where a valley side or scarp cuts the dissolving rock. Constraint:
/// local relief of at least [`CAVE_MIN_RELIEF_M`]. Scored on the dissolution
/// depth, the face's slope and the relief ([`CAVE_TERMS`]).
///
/// `None` (`NoTerrain`, nothing placed) without [`LandmarkInputs::karst`]:
/// with no karst model there is no dissolution to read, and placing caves on
/// limestone anyway is the "at random" placement the kind's old `not_built`
/// reason refused. Must never place a cave where the pass does not dissolve.
fn pool_cave(c: &Ctx<'_>) -> Option<Pool> {
    let k = c.karst?;
    if c.d.slope.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let (_, smax) = sep_min_max(&c.d.slope, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_d, mut t_g, mut t_r) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        let dissolved = k.dissolution_m[i] as f64;
        if !(dissolved > 0.0) || !c.is_land(i) || c.d.slope[i] < smax[i] {
            continue;
        }
        let relief = c.relief_m(i);
        if relief < CAVE_MIN_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let grad = c.gradient(i);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                format!("{} the karst model dissolves, {} at this cell", k.exposed_name(i), fmt_dm(dissolved)),
                format!("face slope {}", fmt_pct(grad)),
                format!("local relief {}", fmt_m(relief)),
            ],
        });
        t_d.push(dissolved as f32);
        t_g.push(grad as f32);
        t_r.push(relief as f32);
    }
    p.terms = vec![
        (CAVE_TERMS[0].0, CAVE_TERMS[0].1, t_d),
        (CAVE_TERMS[1].0, CAVE_TERMS[1].1, t_g),
        (CAVE_TERMS[2].0, CAVE_TERMS[2].1, t_r),
    ];
    Some(p)
}

/// Two channels meeting — extracted as a first-class list from the receiver
/// tree, which is where the reference leaves it implicit.
fn pool_confluence(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    let flow = c.flow?;
    let up = c.up.as_ref()?;
    let mut p = Pool::new();
    let (mut t_q, mut t_o, mut t_r) = (vec![], vec![], vec![]);
    let min_minor = c.flow_thresh * CONFLUENCE_MIN_MINOR_FLOW_MULT;
    for i in 0..c.n {
        if chan[i] == 0 || !c.is_land(i) || up.count[i] < 2 {
            continue;
        }
        let minor = up.max2[i] as f64;
        if !(minor >= min_minor) {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % c.inp.gw, i / c.inp.gw);
        let q = flow[i] as f64;
        let ord = c.order.map(|o| o[i] as f64).unwrap_or(0.0);
        let relief = c.relief_m(i);
        let mut facts = vec![
            format!("{} channels meet here", up.count[i]),
            format!("minor branch carries {} cells", thousands(minor)),
            format!("combined flow {} cells", thousands(q)),
        ];
        if c.order.is_some() {
            facts.push(format!("stream order {}", ord as i64));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_q.push(q as f32);
        t_o.push(ord as f32);
        t_r.push(relief as f32);
    }
    p.terms = vec![
        (CONFLUENCE_TERMS[0].0, CONFLUENCE_TERMS[0].1, t_q),
        (CONFLUENCE_TERMS[2].0, CONFLUENCE_TERMS[2].1, t_r),
    ];
    // The order term joins the sum only when the caller supplied a Strahler
    // field — an absent input renormalises the weights, it does not contribute
    // zero.
    if c.order.is_some() {
        p.terms.insert(1, (CONFLUENCE_TERMS[1].0, CONFLUENCE_TERMS[1].1, t_o));
    }
    Some(p)
}

/// One candidate per connected lake body, at its deepest cell — not one per
/// water cell, which would make a single lake into four hundred landmarks.
/// Its bodies are those of the civ layer's own classification (`Inputs::water`), not of the drawn one
/// (REFACTOR_PLAN.md D-9): landmarks belong to the world the civilisation was built on.
fn pool_lake(c: &Ctx<'_>) -> Option<Pool> {
    let water = c.water?;
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_a, mut t_r, mut t_e) = (vec![], vec![], vec![]);
    let cell_area = c.cell_km * c.cell_km;
    let mut seen = vec![false; c.n];
    let mut stack: Vec<usize> = Vec::new();
    for s in 0..c.n {
        if seen[s] || water[s] != 2 {
            continue;
        }
        seen[s] = true;
        stack.clear();
        stack.push(s);
        let mut area = 0usize;
        let mut low = s;
        while let Some(i) = stack.pop() {
            area += 1;
            if c.inp.field[i] < c.inp.field[low] {
                low = i;
            }
            let (x, y) = (i % gw, i / gw);
            for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                if let Some(j) = c.nb(x, y, dx, dy).filter(|j| !seen[*j] && water[*j] == 2) {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        let area_km2 = area as f64 * cell_area;
        if area_km2 < LAKE_MIN_AREA_KM2 {
            p.rejected_constraint += 1;
            continue;
        }
        let relief = c.relief_m(low);
        let (x, y) = (low % gw, low / gw);
        p.cands.push(Cand {
            i: low,
            x,
            y,
            facts: vec![
                "a closed basin holding standing water".to_string(),
                format!("surface {} km2", thousands(area_km2)),
                format!("shore relief {}", fmt_m(relief)),
            ],
        });
        t_a.push(area_km2 as f32);
        t_r.push(relief as f32);
        t_e.push(c.elev_m(low) as f32);
    }
    p.terms = vec![
        (LAKE_TERMS[0].0, LAKE_TERMS[0].1, t_a),
        (LAKE_TERMS[1].0, LAKE_TERMS[1].1, t_r),
        (LAKE_TERMS[2].0, LAKE_TERMS[2].1, t_e),
    ];
    Some(p)
}

/// §8, reusing the field `DECISIONS.md` §7i already measured on a real world
/// rather than reimplementing a saddle test that was measured and found
/// wanting.
fn pool_pass(c: &Ctx<'_>) -> Option<Pool> {
    let cor = c.corridors?;
    let gw = c.inp.gw;
    let (_, cmax) = sep_min_max(cor, gw, c.inp.gh, c.d.r_broad, c.inp.world);
    let mut p = Pool::new();
    let (mut t_c, mut t_f, mut t_e, mut t_s) = (vec![], vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    for i in 0..c.n {
        let v = cor[i] as f64;
        // Domain: a local maximum of the corridor field. One pinch point, one
        // candidate.
        if !(v > 0.0) || !c.is_land(i) || cor[i] < cmax[i] {
            continue;
        }
        let relief = c.relief_m(i);
        if v < PASS_MIN_CORRIDOR || relief < PASS_MIN_FLANK_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let grad = c.gradient(i);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                "a barrier on both sides of the axis, and a way through".to_string(),
                format!("corridor strength {:.2}", v),
                format!("flanking relief {}", fmt_m(relief)),
                format!("crossed at {}", fmt_m(c.elev_m(i))),
            ],
        });
        t_c.push(v as f32);
        t_f.push(relief as f32);
        t_e.push(-grad as f32);
        t_s.push(c.influence(x, y) as f32);
    }
    p.terms = vec![
        (PASS_TERMS[0].0, PASS_TERMS[0].1, t_c),
        (PASS_TERMS[1].0, PASS_TERMS[1].1, t_f),
        (PASS_TERMS[2].0, PASS_TERMS[2].1, t_e),
    ];
    if has_settle {
        p.terms.push((PASS_TERMS[3].0, PASS_TERMS[3].1, t_s));
    }
    Some(p)
}

/// **Saddle** (M8, built 2026-11-30): a col between two summits.
///
/// **Category A, the saddle-point test.** A col is the textbook saddle point
/// of a surface: the lowest ground along the summit-to-summit line through it
/// and the highest along the valley-to-valley line. **Domain:** Peucker &
/// Douglas's (1975) "pass" cell, at the eight neighbours: along one of the four
/// axes both neighbours are higher, along the perpendicular axis both are
/// lower. That alone fires on every ripple of a noisy grid
/// (`_civEnhancedTravelCost`'s one-cell test fired on 0 of 4 real long
/// crossings, `DECISIONS.md` §7i), so **the constraint is made again at the
/// broad analysis scale** ([`SCALE_BROAD_KM`], 25 km, in km so it means the
/// same at every grid width): along the same axis the highest ground each way
/// must stand [`SADDLE_MIN_RELIEF_M`] above the cell (two summits), and along
/// the perpendicular the lowest ground each way must lie as far below it (two
/// valleys).
///
/// **Why not the corridor field's pinch points as the domain**, which the
/// brief first proposed: measured 2026-11-30 on `real_world(256, 192, 24601)`,
/// none of its 91 pinch points passed the broad test (most read a rise and a
/// drop within ±50 m of zero): `build_route_corridors` finds low-COST ground
/// between steep flanks, a valley floor as often as a col, so it cannot be the
/// definition of a col. It is still read, for the partition below and as a
/// scoring term.
///
/// **The partition with Mountain pass:** a cell Mountain pass's own test
/// accepts (corridor at least [`PASS_MIN_CORRIDOR`] and flanking relief at
/// least [`PASS_MIN_FLANK_RELIEF_M`]) is a way through a range and belongs to
/// that kind; it is counted here as a constraint reject. So the two kinds
/// never claim one cell, which was the reason Saddle was declined on
/// 2026-11-12.
///
/// Needs the corridor field (for that partition); without it returns `None`
/// (`NoTerrain`). Must never place on a cell Mountain pass would accept.
fn pool_saddle(c: &Ctx<'_>) -> Option<Pool> {
    let cor = c.corridors?;
    let (gw, gh) = (c.inp.gw, c.inp.gh);
    let f = c.inp.field;
    let reach = c.d.r_broad.max(1);
    // The cell `r` steps along `(dx, dy)`, wrapping X on a world map; `None`
    // off a non-wrapping edge.
    let at = |x: usize, y: usize, dx: i64, dy: i64, r: i64| -> Option<usize> {
        let mut xx = x as i64 + dx * r;
        let yy = y as i64 + dy * r;
        if yy < 0 || yy >= gh as i64 {
            return None;
        }
        if c.inp.world {
            xx = xx.rem_euclid(gw as i64);
        } else if xx < 0 || xx >= gw as i64 {
            return None;
        }
        Some(yy as usize * gw + xx as usize)
    };
    // The highest and lowest height along one direction, within `reach`.
    // `None` when the direction leaves the map at once: a side with no ground
    // is not a summit or a valley.
    let side = |x: usize, y: usize, dx: i64, dy: i64| -> Option<(f32, f32)> {
        let (mut hi, mut lo, mut any) = (f32::NEG_INFINITY, f32::INFINITY, false);
        for r in 1..=reach {
            let Some(j) = at(x, y, dx, dy, r) else { break };
            any = true;
            hi = hi.max(f[j]);
            lo = lo.min(f[j]);
        }
        any.then_some((hi, lo))
    };
    // (summit axis, valley axis): the two perpendicular pairs of the four
    // axes, each taken both ways round.
    const PAIRS: [((i64, i64), (i64, i64)); 4] =
        [((1, 0), (0, 1)), ((0, 1), (1, 0)), ((1, 1), (1, -1)), ((1, -1), (1, 1))];
    let mut p = Pool::new();
    let (mut t_r, mut t_d, mut t_c) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        if !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let h = f[i];
        let nb = |dx: i64, dy: i64, r: i64| at(x, y, dx, dy, r).map(|j| f[j]);
        // Peucker-Douglas at the eight neighbours, for each pair.
        let local: Vec<_> = PAIRS
            .iter()
            .filter(|((ax, ay), (px, py))| {
                matches!((nb(*ax, *ay, 1), nb(-*ax, -*ay, 1), nb(*px, *py, 1), nb(-*px, -*py, 1)),
                    (Some(a), Some(b), Some(pa), Some(pb)) if a > h && b > h && pa < h && pb < h)
            })
            .collect();
        if local.is_empty() {
            continue;
        }
        let v = cor[i] as f64;
        // Mountain pass's own acceptance test, read from the other side.
        if v >= PASS_MIN_CORRIDOR && c.relief_m(i) >= PASS_MIN_FLANK_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        // Best (rise, drop) over the locally-saddle pairs, by the weaker half.
        let mut best: Option<(f64, f64)> = None;
        for ((ax, ay), (px, py)) in local {
            let (Some(a), Some(b), Some(pa), Some(pb)) =
                (side(x, y, *ax, *ay), side(x, y, -*ax, -*ay), side(x, y, *px, *py), side(x, y, -*px, -*py))
            else {
                continue;
            };
            let rise = c.inp.dh_m((a.0.min(b.0) - h) as f64);
            let drop = c.inp.dh_m((h - pa.1.max(pb.1)) as f64);
            if best.is_none_or(|(r0, d0)| rise.min(drop) > r0.min(d0)) {
                best = Some((rise, drop));
            }
        }
        let Some((rise, drop)) = best else {
            p.rejected_constraint += 1;
            continue;
        };
        if !(rise >= SADDLE_MIN_RELIEF_M) || !(drop >= SADDLE_MIN_RELIEF_M) {
            p.rejected_constraint += 1;
            continue;
        }
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                "a col: lower than the summits on either side, higher than the valleys either way".to_string(),
                format!("summits rise {} above it", fmt_m(rise)),
                format!("valleys fall {} below it", fmt_m(drop)),
                format!("at {}", fmt_m(c.elev_m(i))),
            ],
        });
        t_r.push(rise as f32);
        t_d.push(drop as f32);
        t_c.push(v as f32);
    }
    p.terms = vec![
        (SADDLE_TERMS[0].0, SADDLE_TERMS[0].1, t_r),
        (SADDLE_TERMS[1].0, SADDLE_TERMS[1].1, t_d),
        (SADDLE_TERMS[2].0, SADDLE_TERMS[2].1, t_c),
    ];
    Some(p)
}

/// Local maxima with a radius-bounded prominence, the 2D generalisation of the
/// Measure tool's own 1D prominence walk.
///
/// The fourth term is the land in view ([`PEAK_TERMS`], Ruling AV). Unlike
/// [`pool_military`] this is **not** a gate: a summit nobody lives within
/// sight of is still a summit, and a world with no observers at all
/// (`Derived::vis` empty) still places peaks on terrain alone, with the term
/// left out rather than filled with zeros.
fn pool_peak(c: &Ctx<'_>) -> Option<Pool> {
    if c.d.hmax.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let has_view = !c.d.vis.is_empty();
    let mut p = Pool::new();
    let (mut t_p, mut t_e, mut t_t, mut t_v) = (vec![], vec![], vec![], vec![]);
    for i in 0..c.n {
        if !c.is_land(i) || c.inp.field[i] < c.d.hmax[i] {
            continue;
        }
        // The drop from this summit to the lowest ground within the broad
        // window. A radius-bounded proxy for true prominence, which would need
        // a global key-saddle walk; the bound is the same shape of bound
        // `measure_bridge.rs` already accepts by walking only along one drawn
        // section.
        let prom = c.inp.dh_m((c.inp.field[i] - c.d.hmin[i]) as f64);
        if prom < PEAK_MIN_PROMINENCE_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let elev = c.elev_m(i);
        let tpi = c.inp.dh_m(c.d.tpi_broad(i) as f64);
        let mut facts = vec![
            "a local summit — no ground within reach is higher".to_string(),
            format!("prominence {}", fmt_m(prom)),
            format!("stands {} above its surroundings", fmt_m(tpi)),
            format!("{} above sea level", fmt_m(elev)),
        ];
        if has_view {
            let vis = c.d.vis(i);
            facts.push(format!(
                "overlooks settlements and roads within {}, at observer weight {:.1}",
                c.d.view_reach_label(i, gw, c.cell_km),
                vis
            ));
            t_v.push(vis as f32);
        }
        p.cands.push(Cand { i, x, y, facts });
        t_p.push(prom as f32);
        t_e.push(elev as f32);
        t_t.push(tpi as f32);
    }
    p.terms = vec![
        (PEAK_TERMS[0].0, PEAK_TERMS[0].1, t_p),
        (PEAK_TERMS[1].0, PEAK_TERMS[1].1, t_e),
        (PEAK_TERMS[2].0, PEAK_TERMS[2].1, t_t),
    ];
    if has_view {
        p.terms.push((PEAK_TERMS[3].0, PEAK_TERMS[3].1, t_v));
    }
    Some(p)
}

/// A crest, not a summit: high along one axis and not the other.
fn pool_ridge(c: &Ctx<'_>) -> Option<Pool> {
    if c.d.tpi_fine.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let (_, tmax) = sep_min_max(&c.d.tpi_fine, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_t, mut t_r, mut t_s) = (vec![], vec![], vec![]);
    for (i, &tm) in tmax.iter().enumerate() {
        if !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let h = c.inp.field[i];
        let ax = match (c.nb(x, y, -1, 0), c.nb(x, y, 1, 0)) {
            (Some(l), Some(r)) => h >= c.inp.field[l] && h >= c.inp.field[r],
            _ => false,
        };
        let ay = match (c.nb(x, y, 0, -1), c.nb(x, y, 0, 1)) {
            (Some(u), Some(d)) => h >= c.inp.field[u] && h >= c.inp.field[d],
            _ => false,
        };
        // Exactly one axis: both is a summit (Peak's domain), neither is a
        // slope. The XOR is what makes this a line rather than a point.
        if ax == ay || c.d.tpi_fine[i] < tm {
            continue;
        }
        let tpi = c.inp.dh_m(c.d.tpi_fine(i) as f64);
        let relief = c.relief_m(i);
        if tpi < RIDGE_MIN_TPI_M || relief < RIDGE_MIN_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                "a crest along one axis and a slope across the other".to_string(),
                format!("stands {} above its surroundings", fmt_m(tpi)),
                format!("local relief {}", fmt_m(relief)),
            ],
        });
        t_t.push(tpi as f32);
        t_r.push(relief as f32);
        t_s.push(c.gradient(i) as f32);
    }
    p.terms = vec![
        (RIDGE_TERMS[0].0, RIDGE_TERMS[0].1, t_t),
        (RIDGE_TERMS[1].0, RIDGE_TERMS[1].1, t_r),
        (RIDGE_TERMS[2].0, RIDGE_TERMS[2].1, t_s),
    ];
    Some(p)
}

/// **Category C** — §29 gives Rock formation a name and no formula, the same
/// position `resource_extraction_site` was in (see that kind's own doc
/// comment). The domain is the phrase this kind's own `not_built` reason used
/// before it was built: **resistant rock standing proud of soft rock**. Both
/// halves are load-bearing constraints, not one scoring the other:
///
/// - **strong**: since GF-6 (`GEOLOGY_FIRST_SCOPE.md` §4.11) this reads
///   §2.3's strength `s` of the exposed rock ([`RockView::strength`]) in
///   place of `resistance_field`. The cell's `s` must be the strongest in its
///   window *and* meaningfully above that window's weakest: uniformly hard
///   ground the whole way across a window is not a formation.
/// - **standing proud**: positive TPI at the fine scale, the same signal
///   [`pool_ridge`]/[`pool_peak`] read — differential erosion means the
///   weaker rock around it eroded away, so the strong patch reads as
///   topography, not just as a geology-map anomaly with no expression.
///
/// `s` is categorical (one value per rock), so a whole outcrop ties for its
/// window's maximum. The domain is therefore the maximum of a key that is
/// strength first and fine TPI second ([`ROCK_FORMATION_KEY_S_PER_UNIT`]):
/// the highest cell of the strongest rock in the window represents the
/// outcrop, as the steepest cell represents a face for cliff.
///
/// `None` (`NoTerrain`, nothing placed) without [`LandmarkInputs::rock`]: a
/// world with no column records no rock to stand proud, and this detector
/// does not fall back to `resistance_field`, the input §4.11 replaces.
fn pool_rock_formation(c: &Ctx<'_>) -> Option<Pool> {
    let rock = c.rock?;
    if c.d.tpi_fine.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let s = &rock.strength;
    let (smin, _) = sep_min_max(s, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let tpi_m = |i: usize| c.inp.dh_m(c.d.tpi_fine(i) as f64);
    let key: Vec<f32> = (0..c.n)
        .map(|i| {
            (s[i] as f64 * ROCK_FORMATION_KEY_S_PER_UNIT
                + tpi_m(i).clamp(-ROCK_FORMATION_KEY_TPI_M, ROCK_FORMATION_KEY_TPI_M)) as f32
        })
        .collect();
    let (_, kmax) = sep_min_max(&key, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_c, mut t_t, mut t_r) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        // Domain: the key's local maximum represents the outcrop — without
        // it every strong-rock cell on its flank is its own candidate, the
        // same reasoning `pool_resource`'s own comment gives for a deposit.
        if !c.is_land(i) || key[i] < kmax[i] {
            continue;
        }
        let contrast = s[i] as f64 - smin[i] as f64;
        let tpi = tpi_m(i);
        let relief = c.relief_m(i);
        if (s[i] as f64) < ROCK_FORMATION_MIN_RESISTANCE
            || contrast < ROCK_FORMATION_MIN_CONTRAST
            || tpi < ROCK_FORMATION_MIN_TPI_M
        {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                format!("{}, standing proud of weaker rock around it", rock.exposed_name(i)),
                format!("rock strength {:.2} against {:.2} nearby", s[i], smin[i]),
                format!("stands {} above its surroundings", fmt_m(tpi)),
            ],
        });
        t_c.push(contrast as f32);
        t_t.push(tpi as f32);
        t_r.push(relief as f32);
    }
    p.terms = vec![
        (ROCK_FORMATION_TERMS[0].0, ROCK_FORMATION_TERMS[0].1, t_c),
        (ROCK_FORMATION_TERMS[1].0, ROCK_FORMATION_TERMS[1].1, t_t),
        (ROCK_FORMATION_TERMS[2].0, ROCK_FORMATION_TERMS[2].1, t_r),
    ];
    Some(p)
}

/// §5: curvature "can contribute to candidate detection for cliffs" — but the
/// load-bearing test is gradient over a real height difference, with curvature
/// only deciding whether the face is a convex break or a smooth bowl.
fn pool_cliff(c: &Ctx<'_>) -> Option<Pool> {
    if c.d.slope.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let (_, smax) = sep_min_max(&c.d.slope, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_g, mut t_r, mut t_c) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        // Domain: the steepest cell of a face represents that face. Without
        // this every cell on a mountainside is a cliff candidate.
        if !c.is_land(i) || c.d.slope[i] < smax[i] {
            continue;
        }
        if c.chan.is_some_and(|ch| ch[i] != 0) {
            continue;
        }
        let grad = c.gradient(i);
        let relief = c.relief_m(i);
        if grad < CLIFF_MIN_GRADIENT || relief < CLIFF_MIN_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        // Negative Laplacian is convex — a nose or a lip, which is what breaks
        // into a face. See `analysis::curvature`'s own sign note.
        let convex = -(c.d.curv(i) as f64);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                "a break in the slope, not a hillside".to_string(),
                format!("face gradient {}", fmt_pct(grad)),
                format!("relief across the face {}", fmt_m(relief)),
            ],
        });
        t_g.push(grad as f32);
        t_r.push(relief as f32);
        t_c.push(convex as f32);
    }
    p.terms = vec![
        (CLIFF_TERMS[0].0, CLIFF_TERMS[0].1, t_g),
        (CLIFF_TERMS[1].0, CLIFF_TERMS[1].1, t_r),
        (CLIFF_TERMS[2].0, CLIFF_TERMS[2].1, t_c),
    ];
    Some(p)
}

/// A river that has cut *down* into its surroundings.
fn pool_gorge(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    if c.d.tpi_fine.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_i, mut t_r, mut t_s, mut t_q) = (vec![], vec![], vec![], vec![]);
    for i in 0..c.n {
        if chan[i] == 0 || !c.is_land(i) {
            continue;
        }
        let tpi = c.inp.dh_m(c.d.tpi_fine(i) as f64);
        let relief = c.relief_m(i);
        if tpi > GORGE_MAX_TPI_M || relief < GORGE_MIN_RELIEF_M {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let q = c.flow.map(|f| f[i] as f64).unwrap_or(0.0);
        let mut facts = vec![
            "a channel running below the ground either side of it".to_string(),
            format!("incised {} below its surroundings", fmt_m(-tpi)),
            format!("wall relief {}", fmt_m(relief)),
        ];
        if c.flow.is_some() {
            facts.push(format!("flow {} cells", thousands(q)));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_i.push(-tpi as f32);
        t_r.push(relief as f32);
        t_s.push(c.gradient(i) as f32);
        t_q.push(q as f32);
    }
    p.terms = vec![
        (GORGE_TERMS[0].0, GORGE_TERMS[0].1, t_i),
        (GORGE_TERMS[1].0, GORGE_TERMS[1].1, t_r),
        (GORGE_TERMS[2].0, GORGE_TERMS[2].1, t_s),
    ];
    if c.flow.is_some() {
        p.terms.push((GORGE_TERMS[3].0, GORGE_TERMS[3].1, t_q));
    }
    Some(p)
}

/// §14's resource chain, shared by Mine and Quarry — the two differ only in
/// which of `RESOURCE_KEYS` they read and in what the second term measures.
fn pool_resource(
    c: &Ctx<'_>,
    keys: &[&str],
    min_potential: f64,
    terms: &[(&'static str, f64); 3],
    prefer_flat: bool,
) -> Option<Pool> {
    let fields: Vec<(&str, &[f32])> =
        keys.iter().filter_map(|k| c.inp.resource(k).map(|v| (*k, v))).collect();
    if fields.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    // The best potential at each cell, and which resource it belongs to.
    let mut best = vec![0f32; c.n];
    let mut which = vec![0u8; c.n];
    for (k, (_, f)) in fields.iter().enumerate() {
        for i in 0..c.n {
            if f[i] > best[i] {
                best[i] = f[i];
                which[i] = k as u8;
            }
        }
    }
    let (_, bmax) = sep_min_max(&best, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_p, mut t_g, mut t_s) = (vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    for i in 0..c.n {
        // Domain: a deposit, meaning a local maximum of the potential — §14's
        // chain starts "Ore deposit -> Mine", not "ore-bearing region -> mine
        // in every cell of it".
        if !c.is_land(i) || !(best[i] > 0.0) || best[i] < bmax[i] {
            continue;
        }
        let pot = best[i] as f64;
        if pot < min_potential {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let grad = c.gradient(i);
        let name = fields[which[i] as usize].0;
        let inf = c.influence(x, y);
        let mut facts = vec![
            format!("{} potential {:.2}", name, pot),
            if prefer_flat {
                format!("workable ground at {}", fmt_pct(grad))
            } else {
                format!("stone exposed at {}", fmt_pct(grad))
            },
        ];
        // Said "{N} settlements within reach" with N = the map's total
        // settlement count, which is not a within-reach figure at all.
        if has_settle {
            facts.push(format!(
                "nearest settlement {}",
                fmt_km(c.nearest_settlement_km(x, y))
            ));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_p.push(pot as f32);
        // A mine wants ground it can dig; a quarry wants rock it can see.
        t_g.push(if prefer_flat { -grad as f32 } else { grad as f32 });
        t_s.push(inf as f32);
    }
    p.terms = vec![(terms[0].0, terms[0].1, t_p), (terms[1].0, terms[1].1, t_g)];
    if has_settle {
        p.terms.push((terms[2].0, terms[2].1, t_s));
    }
    Some(p)
}

/// A sheltered landing: land against ocean, level enough to build on, with
/// enough land around the approach that the water is a bay rather than open
/// coast.
fn pool_harbour(c: &Ctx<'_>) -> Option<Pool> {
    let _water = c.water?;
    let gw = c.inp.gw;
    let r = if c.cell_km > 0.0 {
        ((HARBOUR_SHELTER_KM / c.cell_km).round() as i64).clamp(2, HARBOUR_SHELTER_MAX_CELLS)
    } else {
        2
    };
    let mut p = Pool::new();
    let (mut t_sh, mut t_dp, mut t_lv, mut t_st) = (vec![], vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    for i in 0..c.n {
        if !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        // Domain: the coastline, meaning land with ocean against it.
        let coastal = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
            .iter()
            .any(|(dx, dy)| c.nb(x, y, *dx, *dy).map(|j| c.is_ocean(j)).unwrap_or(false));
        if !coastal {
            continue;
        }
        // One body with Salt works' shelter test (`natural_kinds::approach`).
        let (shelter, depth) = natural_kinds::approach(c, x, y, r);
        let grad = c.gradient(i);
        if shelter < HARBOUR_MIN_SHELTER || grad > HARBOUR_MAX_GRADIENT {
            p.rejected_constraint += 1;
            continue;
        }
        let inf = c.influence(x, y);
        let mut facts = vec![
            "land against open water, with the water enclosed".to_string(),
            format!("{} of the approach is land", fmt_pct(shelter)),
            format!("approach averages {} deep", fmt_m(depth)),
            format!("shore falls at {}", fmt_pct(grad)),
        ];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_sh.push(shelter as f32);
        t_dp.push(depth as f32);
        t_lv.push(-grad as f32);
        t_st.push(inf as f32);
    }
    p.terms = vec![
        (HARBOUR_TERMS[0].0, HARBOUR_TERMS[0].1, t_sh),
        (HARBOUR_TERMS[1].0, HARBOUR_TERMS[1].1, t_dp),
        (HARBOUR_TERMS[2].0, HARBOUR_TERMS[2].1, t_lv),
    ];
    if has_settle {
        p.terms.push((HARBOUR_TERMS[3].0, HARBOUR_TERMS[3].1, t_st));
    }
    Some(p)
}

/// A river small enough to wade, with banks shallow enough to walk down.
fn pool_ford(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    let flow = c.flow?;
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_q, mut t_b, mut t_c, mut t_s) = (vec![], vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    let has_cor = c.corridors.is_some();
    let lo = c.flow_thresh * FORD_MIN_FLOW_MULT;
    let hi = c.flow_thresh * FORD_MAX_FLOW_MULT;
    for i in 0..c.n {
        if chan[i] == 0 || !c.is_land(i) {
            continue;
        }
        let q = flow[i] as f64;
        let grad = c.gradient(i);
        if !(q >= lo) || q > hi || grad > FORD_MAX_GRADIENT {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let cor = c.corridors.map(|v| v[i] as f64).unwrap_or(0.0);
        let inf = c.influence(x, y);
        let mut facts = vec![
            "a channel small enough to cross on foot".to_string(),
            format!("flow {} cells", thousands(q)),
            format!("banks at {}", fmt_pct(grad)),
        ];
        if has_cor {
            facts.push(format!("corridor value {:.2}", cor));
        }
        p.cands.push(Cand { i, x, y, facts });
        // Less water is a better ford, so the term is negated before it is
        // normalised.
        t_q.push(-q as f32);
        t_b.push(-grad as f32);
        t_c.push(cor as f32);
        t_s.push(inf as f32);
    }
    p.terms =
        vec![(FORD_TERMS[0].0, FORD_TERMS[0].1, t_q), (FORD_TERMS[1].0, FORD_TERMS[1].1, t_b)];
    if has_cor {
        p.terms.push((FORD_TERMS[2].0, FORD_TERMS[2].1, t_c));
    }
    if has_settle {
        p.terms.push((FORD_TERMS[3].0, FORD_TERMS[3].1, t_s));
    }
    Some(p)
}

// ---------------------------------------------------------------------------
// The five way-graph kinds
// ---------------------------------------------------------------------------
//
// All five read [`Ctx::ways`] and nothing else can substitute for it: each one
// was unbuildable until `LandmarkInputs::ways` carried the **routed graph**
// here, and each one's own `not_built` reason said exactly that. `c.ways`
// is `None` when the caller passed no ways, so all five degrade to
// `NoTerrain` with `candidates: 0` on a world whose network has not been
// built — the same contract every optional raster above has.
//
// **They partition the way network rather than sharing it.** A cell is a
// Bridge site only if a channel runs through it, a Trade depot only if one
// does *not* and a navigable one runs beside it, and Market site and Caravan
// station split the remaining trade road by the one measurement that
// distinguishes them (`MARKET_MAX_SETTLEMENT_KM` vs
// `CARAVAN_MIN_SETTLEMENT_KM`, with a deliberate empty band between). Only
// Road junction is free to coincide with another, and only where three ways
// meet.

/// Three or more distinct ways on one cell.
///
/// The domain is the way network itself, so `rejected_constraint` counts road
/// cells that are road and not junction — which is the honest funnel: "there
/// are this many cells of road, and this few of them are junctions".
fn pool_junction(c: &Ctx<'_>) -> Option<Pool> {
    let ways = c.ways.as_ref()?;
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_j, mut t_r, mut t_s) = (vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    for i in 0..c.n {
        if ways.ways_here[i] == 0 || !c.is_land(i) {
            continue;
        }
        let meeting = ways.ways_here[i] as usize;
        if meeting < JUNCTION_MIN_WAYS {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let rank = ways.rank[i];
        let inf = c.influence(x, y);
        let mut facts = vec![
            format!("{} separate ways meet on one cell", meeting),
            format!("the busiest of them is a {}", rank_label(rank)),
        ];
        if has_settle {
            facts.push(format!(
                "nearest settlement {}",
                fmt_km(c.nearest_settlement_km(x, y))
            ));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_j.push(meeting as f32);
        t_r.push(rank as f32);
        t_s.push(inf as f32);
    }
    p.terms = vec![
        (JUNCTION_TERMS[0].0, JUNCTION_TERMS[0].1, t_j),
        (JUNCTION_TERMS[1].0, JUNCTION_TERMS[1].1, t_r),
    ];
    if has_settle {
        p.terms.push((JUNCTION_TERMS[2].0, JUNCTION_TERMS[2].1, t_s));
    }
    Some(p)
}

/// §12's bottleneck: a routed way meeting water too big to wade.
///
/// The constraint is [`FORD_MAX_FLOW_MULT`] read from the other side, so the
/// same channel cells become Fords below it and Bridge sites above it and
/// neither kind double-counts the other's.
fn pool_bridge(c: &Ctx<'_>) -> Option<Pool> {
    let ways = c.ways.as_ref()?;
    let chan = c.chan?;
    let flow = c.flow?;
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_q, mut t_r, mut t_g, mut t_s) = (vec![], vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    let min_flow = c.flow_thresh * FORD_MAX_FLOW_MULT;
    for i in 0..c.n {
        // Domain: where the routed network crosses a channel.
        if ways.ways_here[i] == 0 || chan[i] == 0 || !c.is_land(i) {
            continue;
        }
        let q = flow[i] as f64;
        if !(q > min_flow) {
            // Wadeable. This is a Ford, and Ford generates it.
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let rank = ways.rank[i];
        let grad = c.gradient(i);
        let inf = c.influence(x, y);
        let mut facts = vec![
            format!("a {} meets a channel too big to wade", rank_label(rank)),
            format!("flow {} cells", thousands(q)),
            format!("abutments at {}", fmt_pct(grad)),
        ];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_q.push(q as f32);
        t_r.push(rank as f32);
        t_g.push(-grad as f32);
        t_s.push(inf as f32);
    }
    p.terms = vec![
        (BRIDGE_TERMS[0].0, BRIDGE_TERMS[0].1, t_q),
        (BRIDGE_TERMS[1].0, BRIDGE_TERMS[1].1, t_r),
        (BRIDGE_TERMS[2].0, BRIDGE_TERMS[2].1, t_g),
    ];
    if has_settle {
        p.terms.push((BRIDGE_TERMS[3].0, BRIDGE_TERMS[3].1, t_s));
    }
    Some(p)
}

/// Market site and Caravan station, which are one measurement with opposite
/// senses — see [`CARAVAN_MIN_SETTLEMENT_KM`].
///
/// `near` selects which: `true` keeps the trade road inside a settlement's
/// catchment (Market), `false` keeps only the road in the gap between
/// settlements (Caravan station). The `bound` is the km line each is stated
/// against, and the first suitability term is the settlement distance itself,
/// signed so that "better" is always larger.
///
/// **Both return `None` without settlements**, rather than degrading: with no
/// settlement anywhere `nearest_settlement_km` is infinite, which would reject
/// every cell for a market and accept every cell for a caravan station. The
/// second is the fabrication this module refuses everywhere else — a waystation
/// between two towns that do not exist.
fn pool_trade_road(
    c: &Ctx<'_>,
    near: bool,
    bound: f64,
    terms: &[(&'static str, f64); 3],
) -> Option<Pool> {
    let ways = c.ways.as_ref()?;
    if c.inp.settlements.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_d, mut t_r, mut t_g) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        if ways.ways_here[i] == 0 || !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let rank = ways.rank[i];
        let d = c.nearest_settlement_km(x, y);
        let in_band = if near { d <= bound } else { d >= bound };
        if rank < TRADE_MIN_WAY_RANK || !in_band {
            p.rejected_constraint += 1;
            continue;
        }
        let grad = c.gradient(i);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                format!("on a {}", rank_label(rank)),
                format!("nearest settlement {}", fmt_km(d)),
                format!("workable ground at {}", fmt_pct(grad)),
            ],
        });
        // A market wants to be close, a station wants to be far.
        t_d.push(if near { -d as f32 } else { d as f32 });
        t_r.push(rank as f32);
        t_g.push(-grad as f32);
    }
    p.terms = vec![
        (terms[0].0, terms[0].1, t_d),
        (terms[1].0, terms[1].1, t_r),
        (terms[2].0, terms[2].1, t_g),
    ];
    Some(p)
}

/// A transhipment point: a trade road on the **bank** of water a boat can work.
///
/// Deliberately not on the channel cell itself — that cell is where the road
/// crosses, which is a Ford or a Bridge site. Goods come off the road and onto
/// the water beside it, so the depot is the land cell and the navigability test
/// is asked of its channel neighbour.
fn pool_depot(c: &Ctx<'_>) -> Option<Pool> {
    let ways = c.ways.as_ref()?;
    let chan = c.chan?;
    let flow = c.flow?;
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_r, mut t_s, mut t_g) = (vec![], vec![], vec![]);
    let has_settle = !c.inp.settlements.is_empty();
    let navigable = c.flow_thresh * DEPOT_NAVIGABLE_FLOW_MULT;
    for i in 0..c.n {
        if ways.ways_here[i] == 0 || chan[i] != 0 || !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        // The busiest channel touching this cell.
        let mut beside = 0f64;
        for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
        {
            if let Some(j) = c.nb(x, y, dx, dy)
                && chan[j] != 0
                && (flow[j] as f64) > beside
            {
                beside = flow[j] as f64;
            }
        }
        let rank = ways.rank[i];
        if rank < TRADE_MIN_WAY_RANK || !(beside >= navigable) {
            p.rejected_constraint += 1;
            continue;
        }
        let grad = c.gradient(i);
        let inf = c.influence(x, y);
        let mut facts = vec![
            format!("a {} on the bank of navigable water", rank_label(rank)),
            format!("the channel beside it carries {} cells", thousands(beside)),
            format!("workable ground at {}", fmt_pct(grad)),
        ];
        if has_settle {
            facts.push(format!(
                "nearest settlement {}",
                fmt_km(c.nearest_settlement_km(x, y))
            ));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_r.push(rank as f32);
        t_s.push(inf as f32);
        t_g.push(-grad as f32);
    }
    p.terms = vec![(DEPOT_TERMS[0].0, DEPOT_TERMS[0].1, t_r)];
    if has_settle {
        p.terms.push((DEPOT_TERMS[1].0, DEPOT_TERMS[1].1, t_s));
    }
    p.terms.push((DEPOT_TERMS[2].0, DEPOT_TERMS[2].1, t_g));
    Some(p)
}

/// One cell's drainage basin, as [`drainage_basins`] labels it.
#[derive(Clone, Copy, Debug)]
struct BasinCell {
    /// The basin's outlet: the last cell on the receiver path before the sea,
    /// or the cell the path ends at (a sink, the map edge, a broken link).
    /// Two cells are in one basin exactly when their outlets are one cell.
    outlet: usize,
    /// Km along the receiver path from this cell to `outlet`, diagonal steps
    /// counted at √2 cells and the X seam wrapped on a world map.
    down_km: f64,
}

/// **Category A — drainage-basin labelling over the D8 receiver tree.** Every
/// cell drains along `recv` to exactly one outlet, and the cells sharing an
/// outlet are one basin: the textbook definition of a catchment on a
/// single-flow-direction grid (O'Callaghan & Mark 1984 introduced the D8
/// direction tree this walks; labelling by outlet is the standard watershed
/// delineation on it). The portage row's old reason named exactly this as the
/// missing piece: "the generator has no map of which basin each river belongs
/// to".
///
/// **Only the cells walked from `starts` are labelled**, in a map rather than
/// a `gw * gh` raster, because Portage asks this of navigable channel cells
/// alone and a receiver path from one stays on the channel network to the
/// sea, so the walked set is about the size of the navigable network. Each
/// cell is walked once (a path stops at the first cell already labelled).
///
/// **The walk stops at the coast**: a path ends on the last cell before an
/// ocean cell, so the sea's own receivers (if the tree carries any) cannot
/// merge every river on a coast into one basin. Lakes do not stop it — a river
/// through a lake stays one basin. A receiver of `-1`, out of range, or one
/// that closes a cycle ends the path there: the tree is supposed to be
/// acyclic, and a broken link is an outlet rather than a panic or a hang.
fn drainage_basins(
    c: &Ctx<'_>,
    recv: &[i32],
    starts: impl Iterator<Item = usize>,
) -> std::collections::HashMap<usize, BasinCell> {
    let gw = c.inp.gw;
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let step_km = |a: usize, b: usize| -> f64 {
        let mut dx = (b % gw) as f64 - (a % gw) as f64;
        if c.inp.world && dx.abs() > gw as f64 * 0.5 {
            dx = gw as f64 - dx.abs();
        }
        let dy = (b / gw) as f64 - (a / gw) as f64;
        (dx * dx + dy * dy).sqrt() * cell
    };
    let mut out: std::collections::HashMap<usize, BasinCell> = std::collections::HashMap::new();
    let mut path: Vec<usize> = Vec::new();
    let mut on_path: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for s in starts {
        if out.contains_key(&s) {
            continue;
        }
        path.clear();
        on_path.clear();
        let mut cur = s;
        // What the last cell on `path` hands down: its own outlet (a terminal)
        // or the labelled cell it drains into.
        let last: BasinCell = loop {
            path.push(cur);
            on_path.insert(cur);
            let r = recv[cur];
            if r < 0 || r as usize >= c.n {
                break BasinCell { outlet: cur, down_km: 0.0 };
            }
            let r = r as usize;
            if c.is_ocean(r) || on_path.contains(&r) {
                break BasinCell { outlet: cur, down_km: 0.0 };
            }
            if let Some(b) = out.get(&r) {
                break BasinCell { outlet: b.outlet, down_km: b.down_km + step_km(cur, r) };
            }
            cur = r;
        };
        let mut below = last;
        out.insert(*path.last().expect("path holds at least the start"), below);
        for k in (0..path.len() - 1).rev() {
            below = BasinCell {
                outlet: below.outlet,
                down_km: below.down_km + step_km(path[k], path[k + 1]),
            };
            out.insert(path[k], below);
        }
    }
    out
}

/// §29's **Portage** (Transportation family, Local class) — the overland
/// carry between two navigable waters in different river basins. §29 names
/// the type and gives no formula; research "Implementation Priority" Phase 4
/// lists portages beside fords, bridges and harbours. The test below is this
/// port's, and each of its parts is labelled.
///
/// **Domain: heads of navigation.** A cell is navigable when a channel runs
/// there at Strahler order [`crate::river_class::NAVIGABLE_ORDER`] or above:
/// the reference's own "barge/raft-navigable" gate, the one the Route tool
/// and the Journey planner read (Ruling CD item 1), so a portage joins waters
/// the planner itself would call river. A head of navigation is a navigable
/// cell no navigable channel feeds — where boats must stop going upstream,
/// which is where a carry starts. (Trade depot's `DEPOT_NAVIGABLE_FLOW_MULT`
/// is a different, stricter test of a different question — water a road
/// trans-ships onto — and is not reused here.) Lakes are not treated as
/// navigable water in their own right; a river running through one is.
///
/// **Hard constraints**, each counted as a constraint reject in the funnel:
/// navigable water of **another** basin ([`drainage_basins`]) within
/// [`PORTAGE_MAX_CARRY_KM`], the nearest such cell taken; the straight carry
/// crossing no ocean cell; the water way round at least
/// [`PORTAGE_MIN_DETOUR_RATIO`] times the carry; and land at the carry's
/// midpoint, which is where the landmark is placed — the carry itself, not
/// either landing, which Bridge site and Ford may already mark.
///
/// Needs `channel`, `recv` and `order`; without any of them it returns `None`
/// (`NoTerrain`) rather than guessing navigability from flow alone.
fn pool_portage(c: &Ctx<'_>) -> Option<Pool> {
    let chan = c.chan?;
    let recv = c.recv?;
    let order = c.order?;
    let gw = c.inp.gw;
    let nav: Vec<bool> = (0..c.n)
        .map(|i| chan[i] != 0 && order[i] >= crate::river_class::NAVIGABLE_ORDER && c.is_land(i))
        .collect();
    // A navigable cell fed by a navigable cell is not a head.
    let mut fed = vec![false; c.n];
    for j in 0..c.n {
        if nav[j] {
            let r = recv[j];
            if r >= 0 && (r as usize) < c.n {
                fed[r as usize] = true;
            }
        }
    }
    let basins = drainage_basins(c, recv, (0..c.n).filter(|&i| nav[i]));
    let rad = c.cells(PORTAGE_MAX_CARRY_KM, PORTAGE_MAX_CELLS);
    let cell = if c.cell_km > 0.0 { c.cell_km } else { 1.0 };
    let mut p = Pool::new();
    let (mut t_saved, mut t_carry, mut t_climb) = (vec![], vec![], vec![]);
    for a in 0..c.n {
        if !nav[a] || fed[a] {
            continue;
        }
        // Every navigable cell was a start, so this is always present; `get`
        // rather than an index all the same, since a panic here crosses gdext.
        let Some(&ba) = basins.get(&a) else { continue };
        let (ax, ay) = (a % gw, a / gw);
        // The straight carry from `a` along (dx, dy): every cell it crosses,
        // landing excluded, or `None` if one of them is ocean.
        let carry_cells = |dx: i64, dy: i64| -> Option<Vec<usize>> {
            let steps = dx.abs().max(dy.abs());
            let mut v = Vec::with_capacity(steps as usize);
            for k in 1..steps {
                let ox = (dx as f64 * k as f64 / steps as f64).round() as i64;
                let oy = (dy as f64 * k as f64 / steps as f64).round() as i64;
                let j = c.nb(ax, ay, ox, oy)?;
                if c.is_ocean(j) {
                    return None;
                }
                v.push(j);
            }
            Some(v)
        };
        // The nearest other-basin navigable cell with an ocean-free carry;
        // ties go to the first in scan order, which is deterministic.
        let mut best: Option<(i64, i64, i64, usize, Vec<usize>)> = None;
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                let d2 = dx * dx + dy * dy;
                if d2 == 0 || d2 > rad * rad {
                    continue;
                }
                if best.as_ref().is_some_and(|b| d2 >= b.0) {
                    continue;
                }
                let Some(b) = c.nb(ax, ay, dx, dy) else { continue };
                if !nav[b] || basins.get(&b).is_none_or(|bb| bb.outlet == ba.outlet) {
                    continue;
                }
                if let Some(cells) = carry_cells(dx, dy) {
                    best = Some((d2, dx, dy, b, cells));
                }
            }
        }
        let Some((d2, dx, dy, b, cells)) = best else {
                p.rejected_constraint += 1;
            continue;
        };
        let carry_km = (d2 as f64).sqrt() * cell;
        let round_km = ba.down_km + basins.get(&b).map_or(0.0, |bb| bb.down_km);
        let Some(m) = c.nb(ax, ay, dx / 2, dy / 2) else {
            p.rejected_constraint += 1;
            continue;
        };
        if !(round_km >= PORTAGE_MIN_DETOUR_RATIO * carry_km) || !c.is_land(m) {
            p.rejected_constraint += 1;
            continue;
        }
        let ends = c.inp.field[a].max(c.inp.field[b]) as f64;
        let top = cells.iter().map(|&j| c.inp.field[j] as f64).fold(ends, f64::max);
        let climb_m = c.inp.dh_m(top - ends).max(0.0);
        let (x, y) = (m % gw, m / gw);
        p.cands.push(Cand {
            i: m,
            x,
            y,
            facts: vec![
                format!("a carry of {} between two river basins", fmt_km(carry_km)),
                format!("at least {} round by water", fmt_km(round_km)),
                format!("a climb of {} over the divide", fmt_m(climb_m)),
            ],
        });
        t_saved.push((round_km / carry_km.max(cell)) as f32);
        t_carry.push(-carry_km as f32);
        t_climb.push(-climb_m as f32);
    }
    p.terms = vec![
        (PORTAGE_TERMS[0].0, PORTAGE_TERMS[0].1, t_saved),
        (PORTAGE_TERMS[1].0, PORTAGE_TERMS[1].1, t_carry),
        (PORTAGE_TERMS[2].0, PORTAGE_TERMS[2].1, t_climb),
    ];
    Some(p)
}

/// **River crossing** (M8, built 2026-11-30): the lowest place a routed way
/// crosses a navigable river system.
///
/// **Category B — the "lowest bridging point".** Settlement geography treats
/// the most seaward place a river can be crossed as a site factor in its own
/// right (London on the Thames is the stock example; recalled, not cited from
/// a text here): every land route between the two banks below it must go round
/// by the sea, so it gathers the traffic of the whole lower valley. That is
/// what makes it a landmark when the other crossings of the same river are
/// not.
///
/// **Domain: crossings of navigable water**, read from data the pass already
/// holds: a channel cell at Strahler order
/// [`crate::river_class::NAVIGABLE_ORDER`] or above (the barge gate the Route
/// tool, the Journey planner and [`pool_portage`] read) on which the routed
/// way graph ([`WayGrid`]) runs. Each crossing is labelled with its river
/// system by [`drainage_basins`] and its distance down to the outlet; **one
/// candidate per system, the crossing with the least distance to its outlet**,
/// ties to the lower cell index. Every other crossing of the same system is
/// counted as a constraint reject, so the funnel says how many crossings the
/// river has and which one is the lowest.
///
/// **How it sits beside Ford and Bridge site.** Those two partition every
/// crossed channel cell by [`FORD_MAX_FLOW_MULT`]; this kind picks one cell of
/// that set per river system and says which of the two it is ("by a ford" or
/// "by a bridge", from the same constant). It is declared before them in
/// [`kinds`], so with cross-type competition on (the default) a Ford or Bridge
/// site cannot also place within the Local class radius of it: one spot, one
/// landmark, which was the reason this kind was declined on 2026-11-12.
///
/// Needs ways, channel, flow, receivers and Strahler order; without any of
/// them returns `None` (`NoTerrain`) rather than guessing navigability or a
/// crossing.
fn pool_river_crossing(c: &Ctx<'_>) -> Option<Pool> {
    let ways = c.ways.as_ref()?;
    let chan = c.chan?;
    let flow = c.flow?;
    let recv = c.recv?;
    let order = c.order?;
    let gw = c.inp.gw;
    let crossings: Vec<usize> = (0..c.n)
        .filter(|&i| {
            ways.ways_here[i] > 0
                && chan[i] != 0
                && order[i] >= crate::river_class::NAVIGABLE_ORDER
                && c.is_land(i)
        })
        .collect();
    let basins = drainage_basins(c, recv, crossings.iter().copied());
    // outlet -> (down_km, cell) of the lowest crossing found so far.
    let mut lowest: BTreeMap<usize, (f64, usize)> = BTreeMap::new();
    for &i in &crossings {
        let Some(b) = basins.get(&i) else { continue };
        let e = lowest.entry(b.outlet).or_insert((b.down_km, i));
        if b.down_km < e.0 || (b.down_km == e.0 && i < e.1) {
            *e = (b.down_km, i);
        }
    }
    let mut p = Pool::new();
    p.rejected_constraint = crossings.len() - lowest.len();
    let has_settle = !c.inp.settlements.is_empty();
    let wade_max = c.flow_thresh * FORD_MAX_FLOW_MULT;
    let (mut t_q, mut t_r, mut t_s) = (vec![], vec![], vec![]);
    // BTreeMap order (by outlet cell), so the candidate order is reproducible.
    for (_, (down_km, i)) in lowest {
        let (x, y) = (i % gw, i / gw);
        let q = flow[i] as f64;
        let rank = ways.rank[i];
        let by = if q > wade_max { "by a bridge" } else { "by a ford" };
        let mut facts = vec![
            "the lowest place a road crosses this navigable river".to_string(),
            format!("a {} crosses {}", rank_label(rank), by),
            format!("{} above the river's outlet", fmt_km(down_km)),
            format!("flow {} cells", thousands(q)),
        ];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_q.push(q as f32);
        t_r.push(rank as f32);
        t_s.push(c.influence(x, y) as f32);
    }
    p.terms = vec![
        (RIVER_CROSSING_TERMS[0].0, RIVER_CROSSING_TERMS[0].1, t_q),
        (RIVER_CROSSING_TERMS[1].0, RIVER_CROSSING_TERMS[1].1, t_r),
    ];
    if has_settle {
        p.terms.push((RIVER_CROSSING_TERMS[2].0, RIVER_CROSSING_TERMS[2].1, t_s));
    }
    Some(p)
}

/// Which of the four things a fortified hilltop is. The roles **partition**
/// one candidate set; see [`pool_military`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Garrison {
    /// Overlooking a mountain pass.
    Pass,
    /// Overlooking a river crossing a way really uses.
    Crossing,
    /// Inside a settlement's own reach, guarding its approaches.
    Fort,
    /// Beyond every settlement's reach — an outpost, not a garrison.
    Watch,
}

/// **§18's `S_castle` and its three relatives — one detector, four roles.**
///
/// The domain is commanding ground: a local maximum of the broad TPI, which is
/// a knoll or a spur rather than [`pool_peak`]'s summit (that one is a maximum
/// of the *height* over the broad window, and the two coincide only by
/// accident). The hard constraints are §18's own preconditions read literally
/// — it must command something ([`GARRISON_MIN_TPI_M`]), you must be able to
/// build on it ([`GARRISON_MAX_GRADIENT`]), and **something must be able to
/// see it**.
///
/// ## The viewshed is the gate, not a garnish
///
/// `vis > 0` is a hard constraint here, and it is the whole reason these four
/// kinds were `buildable: false` until now. A hilltop no settlement and no
/// road can see is not a fort site — it is a hill — and §18 puts `F_visibility`
/// at the joint-largest weight in the model. A candidate that fails it is
/// counted as a constraint rejection, so the funnel says so out loud.
///
/// ## Why one function
///
/// Because the four **partition** one set of hilltops rather than each
/// detecting their own, and a partition is only trustworthy if it is written
/// once. A hilltop over a pass is a fortified pass; failing that, one over a
/// crossing is a fortified crossing; failing both, one inside
/// [`FORT_SETTLEMENT_REACH_KM`] of a town is a fort and one outside it is a
/// watchtower. No cell can satisfy two of those, which is the same
/// one-spot-one-landmark rule [`pool_saddle`] and [`pool_river_crossing`] keep and
/// the same one-number-read-from-both-sides shape Ford and Bridge site
/// already use.
///
/// The six measurements are shared and the weights are each role's own; a
/// `0.0` weight means the term is not in that model at all, and a measurement
/// whose input this world lacks is dropped from the sum rather than scored
/// zero (`an_absent_term_renormalises_instead_of_scoring_zero`).
fn pool_military(c: &Ctx<'_>, role: Garrison) -> Option<Pool> {
    // The viewshed **is** this family's input. No observers, no field, no
    // military landmark — the same honest `NoTerrain` a missing raster gets.
    if c.d.vis.is_empty() || c.d.tpi_hi.is_empty() || c.d.tpi_broad.is_empty() {
        return None;
    }
    let has_settle = !c.inp.settlements.is_empty();
    // Fort and Watchtower are the two sides of one distance test. With no
    // settlement anywhere there is no test, and neither kind has a domain —
    // the refusal `a_trade_road_kind_refuses_rather_than_fabricating_without_
    // settlements` already pins for the trade kinds.
    if matches!(role, Garrison::Fort | Garrison::Watch) && !has_settle {
        return None;
    }
    if role == Garrison::Pass && c.corridors.is_none() {
        return None;
    }
    let ways = c.ways.as_ref();
    if role == Garrison::Crossing && (ways.is_none() || c.chan.is_none()) {
        return None;
    }
    let gw = c.inp.gw;
    let reach = c.cells(GARRISON_REACH_KM, GARRISON_REACH_MAX_CELLS);
    let terms: &[(&'static str, f64); 6] = match role {
        Garrison::Fort => &FORT_TERMS,
        Garrison::Watch => &WATCHTOWER_TERMS,
        Garrison::Pass => &FORTIFIED_PASS_TERMS,
        Garrison::Crossing => &FORTIFIED_CROSSING_TERMS,
    };
    let mut p = Pool::new();
    // The six raw vectors, in the order the role tables list them.
    let mut raw: [Vec<f32>; 6] = [vec![], vec![], vec![], vec![], vec![], vec![]];
    for i in 0..c.n {
        // Domain: land, and the most commanding ground within a few km.
        if !c.is_land(i) || c.d.tpi_broad(i) < c.d.tpi_hi[i] {
            continue;
        }
        // **Never the pass cell itself.** That record belongs to
        // `mountain_pass`, and a second one on the same cell would be the
        // double-count `pool_saddle` refuses the same way. The
        // fortification is on the shoulder; the gap is the pass.
        if let Some(cor) = c.corridors
            && (cor[i] as f64) >= PASS_MIN_CORRIDOR
        {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        // The partition. Both questions are asked of every candidate, whatever
        // role is running, so the four answers cannot drift apart.
        let near_pass = match c.corridors {
            Some(cor) => c.window_max(x, y, reach, |j| cor[j] as f64) >= PASS_MIN_CORRIDOR,
            None => false,
        };
        let near_crossing = match (ways, c.chan) {
            (Some(g), Some(ch)) => {
                ch[i] == 0
                    && c.window_max(x, y, reach, |j| {
                        if g.ways_here[j] > 0 && ch[j] != 0 { 1.0 } else { 0.0 }
                    }) > 0.0
            }
            _ => false,
        };
        let town_km =
            if has_settle { c.nearest_settlement_km(x, y) } else { f64::INFINITY };
        let near_town = town_km <= FORT_SETTLEMENT_REACH_KM;
        let mine = match role {
            Garrison::Pass => near_pass,
            Garrison::Crossing => !near_pass && near_crossing,
            Garrison::Fort => !near_pass && !near_crossing && near_town,
            Garrison::Watch => !near_pass && !near_crossing && !near_town,
        };
        if !mine {
            // Another role's cell, or nobody's. Not a rejection: it never
            // entered this kind's funnel.
            continue;
        }
        let tpi_m = c.inp.dh_m(c.d.tpi_broad(i) as f64);
        let vis = c.d.vis(i);
        let grad = c.gradient(i);
        if tpi_m < GARRISON_MIN_TPI_M || !(vis > 0.0) || grad > GARRISON_MAX_GRADIENT {
            p.rejected_constraint += 1;
            continue;
        }
        // `rank` is meaningless where no way runs, so the measure is
        // "rank + 1 where there is a way, 0 where there is none" — otherwise a
        // track and open country would score the same.
        let route = match ways {
            Some(g) => c.window_max(x, y, reach, |j| {
                if g.ways_here[j] > 0 { g.rank[j] as f64 + 1.0 } else { 0.0 }
            }),
            None => 0.0,
        };
        let water = match c.flow {
            Some(f) => c.window_max(x, y, reach, |j| f[j] as f64),
            None => 0.0,
        };
        let cause = match role {
            Garrison::Pass => "commanding ground on the shoulder of a mountain pass",
            Garrison::Crossing => "commanding ground over a crossing a way really uses",
            Garrison::Fort => "commanding ground inside a settlement's own reach",
            Garrison::Watch => "an isolated vantage beyond every settlement's reach",
        };
        let mut facts = vec![
            cause.to_string(),
            format!("stands {} above its surroundings", fmt_m(tpi_m)),
            format!(
                "in view of settlements and roads within {}, at observer weight {:.1}",
                c.d.view_reach_label(i, gw, c.cell_km),
                vis
            ),
        ];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(town_km)));
        }
        if ways.is_some() && route > 0.0 {
            facts.push(format!(
                "a {} within {}",
                rank_label((route as u8).saturating_sub(1)),
                fmt_km(reach as f64 * c.cell_km)
            ));
        }
        p.cands.push(Cand { i, x, y, facts });
        raw[0].push(vis as f32);
        raw[1].push(tpi_m as f32);
        if ways.is_some() {
            raw[2].push(route as f32);
        }
        if has_settle {
            raw[3].push(c.influence(x, y) as f32);
        }
        raw[4].push(-grad as f32);
        if c.flow.is_some() {
            raw[5].push(water as f32);
        }
    }
    let ncands = p.cands.len();
    for (k, (label, w)) in terms.iter().enumerate() {
        if *w > 0.0 && raw[k].len() == ncands {
            p.terms.push((*label, *w, std::mem::take(&mut raw[k])));
        }
    }
    Some(p)
}

/// A cone, a caldera or a lava field — a local maximum of the volcanism field
/// the geology map already reads, seen from somewhere that matters.
///
/// The raster has reached this pass since the M8 residual work
/// ([`LandmarkInputs::volcanism`]) and nothing read it, because §9.3 files this
/// among the seven `needs_viewshed` types whose dominant term is the
/// viewshed (`peak`, `volcanic_feature`, `fort`, `watchtower`,
/// `fortified_pass`, `fortified_crossing`, `border_marker`). Both halves are
/// here now. **Visibility is a term and not a gate**, unlike
/// [`pool_military`]'s: a volcano nobody can see is still a volcano, and the
/// honest statement is that it ranks below one that can be seen — which is
/// exactly what a weight is for.
fn pool_volcanic(c: &Ctx<'_>) -> Option<Pool> {
    let vol = c.inp.grid(c.inp.volcanism)?;
    if c.d.vis.is_empty() || c.d.tpi_broad.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let (vmin, vmax) = sep_min_max(vol, gw, c.inp.gh, c.d.r_fine, c.inp.world);
    let mut p = Pool::new();
    let (mut t_v, mut t_s, mut t_t) = (vec![], vec![], vec![]);
    for i in 0..c.n {
        // One vent per centre: a local maximum of activity, not every cell
        // above the floor — **and a window with some variation in it**. The
        // volcanic field is zero over most of the map, and without the second
        // test every cell of that plateau is its own window's maximum: 37 792
        // "candidates" on a 256 x 192 world, 37 777 of them rejected by the
        // floor. A funnel that reports the whole map has told the user
        // nothing, which is the same objection this file's own detector
        // header already makes about six million candidates.
        if !c.is_land(i) || vol[i] < vmax[i] || !(vmax[i] > vmin[i]) {
            continue;
        }
        let a = vol[i] as f64;
        if !(a >= VOLCANIC_MIN_ACTIVITY) {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let tpi_m = c.inp.dh_m(c.d.tpi_broad(i) as f64);
        let vis = c.d.vis(i);
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                "a local maximum of the same volcanism field the geology map reads".to_string(),
                format!("volcanic activity {:.2}", a),
                format!("stands {} above its surroundings", fmt_m(tpi_m)),
                format!(
                    "in view of settlements and roads within {}, at observer weight {:.1}",
                    c.d.view_reach_label(i, gw, c.cell_km),
                    vis
                ),
            ],
        });
        // VA-7: the sub-kind, as the last fact (the facts are the feature's
        // evidence, so the sub-kind is stated where its evidence is).
        if let Some(last) = p.cands.last_mut() {
            last.facts.push(volcanic_sub_kind(c, x, y));
        }
        t_v.push(a as f32);
        t_s.push(vis as f32);
        t_t.push(tpi_m as f32);
    }
    p.terms = vec![
        (VOLCANIC_TERMS[0].0, VOLCANIC_TERMS[0].1, t_v),
        (VOLCANIC_TERMS[1].0, VOLCANIC_TERMS[1].1, t_s),
        (VOLCANIC_TERMS[2].0, VOLCANIC_TERMS[2].1, t_t),
    ];
    Some(p)
}

/// VA-7 (`VOLCANO_APPEARANCE_RESEARCH.md` §7, owner Ruling CW): the sub-kind
/// of the volcanic feature at cell `(x, y)`, as a fact naming its evidence:
/// the edifice that owns the cell by the stamp's own rule
/// (`cartalith_terrain::volcano_attr::owner_of`), its morphology, its age and
/// derived activity, and a lake inside its crater from the water classes.
///
/// | owner | sub-kind |
/// |---|---|
/// | any, a lake cell inside the crater rim | crater lake |
/// | active shield | active lava lake |
/// | active cinder / strato | active cone / active crater or active caldera |
/// | dormant cinder | dormant cone |
/// | dormant strato / shield | fumarole field (alteration persists after activity, research §3.3) |
/// | extinct cinder / strato | extinct cone / extinct cone or extinct caldera |
/// | extinct shield | lava field |
/// | a VA-6 dome / maar, any state | lava dome / maar |
///
/// A stratocone is a "caldera" when it carries the morphological model's
/// collapse of about a quarter of its radius (research §4.2), and a
/// "crater" (active) or a "cone" (extinct) when VA-5's morphometry gave it a
/// summit crater instead (`PlacedEdifice::crater` is `Some`; most stratocones
/// in the app since owner Ruling CX item 1 turned the morphometry on). Never
/// a guessed sub-kind: with no table, no owning edifice, or an edifice with
/// no morphology, the fact says so and why. A generated world has no table only
/// with no volcano placed (`cartalith-engine`'s `stages::surface`); an import has
/// none, nor has a save from before 2026-10-24 or one made with the old geology
/// switch off.
fn volcanic_sub_kind(c: &Ctx<'_>, x: usize, y: usize) -> String {
    use cartalith_terrain::volcano_attr::{activity, owner_of, stands_over_the_line, years, zones, Activity};
    use cartalith_terrain::EdificeKind;
    let Some(table) = c.inp.volcanoes else {
        return "sub-kind: — (this world has no volcano table: it has no volcanoes, it was imported, or an older version saved it)".to_string();
    };
    // LC-32: a volcano over a planet's date line is one volcano.
    let planet = c.inp.volcanism.filter(|v| c.inp.world && v.len() == c.inp.gw * c.inp.gh).map(|v| (v, c.inp.gw));
    let Some(h) = owner_of(table, x as f64, y as f64, planet) else {
        return "sub-kind: — (no recorded edifice owns this cell)".to_string();
    };
    let e = h.edifice;
    let Some(kind) = e.kind else {
        return "sub-kind: — (the edifice was drawn by the reference model, which records no morphology)".to_string();
    };
    // Under the age map the row was recorded with (Ruling CX item 2).
    let act = activity(e);
    let (_, rim) = zones(e).unwrap_or((0.0, 0.0));
    // A lake inside the crater: any lake cell (`water` class 2) within the
    // rim radius of the centre.
    let crater_lake = c.water.is_some_and(|w| {
        let (gw, gh) = (c.inp.gw as i64, c.inp.gh as i64);
        let rr = (e.r * rim).max(1.0);
        let over = planet.is_some_and(|(v, gw)| stands_over_the_line(e, v, gw));
        let (y0, y1) = (((e.cy - rr).floor() as i64).max(0), ((e.cy + rr).ceil() as i64).min(gh - 1));
        let at = (e.cx - rr).floor() as i64..=(e.cx + rr).ceil() as i64;
        (y0..=y1).any(|yy| {
            at.clone().filter(|xx| over || (0..gw).contains(xx)).any(|xx| js_hypot(xx as f64 - e.cx, yy as f64 - e.cy) <= rr && w[(yy * gw + xx.rem_euclid(gw)) as usize] == 2)
        })
    });
    let sub = if crater_lake {
        "crater lake"
    } else {
        match (act, kind) {
            // VA-6's two kinds are named by their form whatever their state:
            // a dome has no crater to stain, a dry maar is still a maar.
            (_, EdificeKind::Dome) => "lava dome",
            (_, EdificeKind::Maar) => "maar",
            // Ruling DJ's two, likewise named by their form: both are
            // recorded old and quiet.
            (_, EdificeKind::Supervolcano) => "supervolcano caldera",
            (_, EdificeKind::FloodBasalt) => "flood basalt plateau",
            (Activity::Active, EdificeKind::Shield) => "active lava lake",
            (Activity::Active, EdificeKind::Cinder) => "active cone",
            (Activity::Active, EdificeKind::Strato) if e.crater.is_some() => "active crater",
            (Activity::Active, EdificeKind::Strato) => "active caldera",
            (Activity::Dormant, EdificeKind::Cinder) => "dormant cone",
            (Activity::Dormant, _) => "fumarole field",
            (Activity::Extinct, EdificeKind::Cinder) => "extinct cone",
            (Activity::Extinct, EdificeKind::Strato) if e.crater.is_some() => "extinct cone",
            (Activity::Extinct, EdificeKind::Strato) => "extinct caldera",
            (Activity::Extinct, EdificeKind::Shield) => "lava field",
        }
    };
    let years = years(e);
    let age = if years >= 1.0e6 {
        format!("{:.1} Myr", years / 1.0e6)
    } else if years >= 1.0e3 {
        format!("{:.0} kyr", years / 1.0e3)
    } else {
        format!("{years:.0} yr")
    };
    let article = if act == Activity::Dormant { "a" } else { "an" };
    format!("sub-kind: {sub} ({article} {} {}, {} since its last eruption{})", act.key(), kind.key(), age, if crater_lake { ", with a lake inside its crater" } else { "" })
}

/// **Category C** — §29 gives Border marker no formula, the same
/// unelaborated-name situation [`EXTRACTION_RESOURCES`]'s own doc explains
/// for Resource extraction site. A marker earns most of its weight from
/// actually being seen (a marker nobody notices fails at what a marker is
/// for), with the rest from nearby settled weight — the same shape
/// [`WATCHTOWER_TERMS`] uses and for the same reason.
const BORDER_MARKER_TERMS: [(&str, f64); 2] =
    [("visibility", 0.60), ("settlement demand", 0.40)];

/// §29's Border marker (Military family, Cultural class) — the political
/// sibling [`FORT_TERMS`]'s own doc comment says this whole family lacks:
/// "no faction/territory field reaches this pass". One now does
/// ([`LandmarkInputs::territory`]), and this is its only consumer — Fort,
/// Watchtower and the two fortified kinds are unchanged, deliberately; giving
/// them `F_political` too is a separate decision this pass does not make.
///
/// **Domain: a claimed cell 4-connected to a differently-claimed neighbour.**
/// `assign_territory`'s `0` is "unowned" (water or unreachable from any
/// capital, not a faction) — see [`LandmarkInputs::territory`]'s own doc — so
/// a claimed cell beside unowned ground is a frontier, not a border: there is
/// no second polity to have agreed a line with. Only faction-vs-different-
/// faction counts.
///
/// §9.3 names this one of six viewshed-dependent kinds, and here that is a
/// hard gate exactly as it is in [`pool_military`] (`vis > 0`, rejected as a
/// constraint otherwise) — not a mere term, unlike [`pool_volcanic`]'s: a
/// marker's whole job is being seen, where a volcano is a volcano whether or
/// not anyone is looking at it.
fn pool_border_marker(c: &Ctx<'_>) -> Option<Pool> {
    let territory = c.territory?;
    if c.d.vis.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let has_settle = !c.inp.settlements.is_empty();
    let mut p = Pool::new();
    let mut t_v: Vec<f32> = Vec::new();
    let mut t_s: Vec<f32> = Vec::new();
    for i in 0..c.n {
        let owner = territory[i];
        if owner <= 0 || !c.is_land(i) {
            continue;
        }
        let (x, y) = (i % gw, i / gw);
        let rival = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .filter_map(|(dx, dy)| c.nb(x, y, dx, dy))
            .find(|&j| territory[j] > 0 && territory[j] != owner);
        let Some(j) = rival else { continue };
        let vis = c.d.vis(i);
        if !(vis > 0.0) {
            p.rejected_constraint += 1;
            continue;
        }
        let mut facts = vec![
            format!("boundary between faction {} and faction {}", owner, territory[j]),
            format!(
                "in view of settlements and roads within {}, at observer weight {:.1}",
                c.d.view_reach_label(i, gw, c.cell_km),
                vis
            ),
        ];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
        }
        p.cands.push(Cand { i, x, y, facts });
        t_v.push(vis as f32);
        if has_settle {
            t_s.push(c.influence(x, y) as f32);
        }
    }
    p.terms = vec![(BORDER_MARKER_TERMS[0].0, BORDER_MARKER_TERMS[0].1, t_v)];
    if has_settle {
        p.terms.push((BORDER_MARKER_TERMS[1].0, BORDER_MARKER_TERMS[1].1, t_s));
    }
    Some(p)
}

/// **Category C.** A drawn battle is the whole reason a Battlefield exists,
/// so the only thing left to rank on — when there are more battles than the
/// cap — is how much settled weight is near enough to remember it (§13's
/// gravity term, as every other civilisation-side kind here uses it). Without
/// settlements the sum is empty, every candidate scores `0.0`, and the cap
/// takes them in cell order: the deterministic tie-break, not a judgement.
const BATTLEFIELD_TERMS: [(&str, f64); 1] = [("settlement demand", 1.0)];

/// §29's Battlefield (Military family, Cultural class) — research §24's
/// chain *regional conflict → battle occurs → site becomes historically
/// important*, with the first two links authored (SP-4's drawn battles) and
/// only the third generated.
///
/// **Domain: the cell each drawn battle sits on**, and nothing else — a
/// battlefield where nothing recorded happened is the placement this kind's
/// old `not_built` reason refused. A battle drawn off the grid, on a
/// non-finite point, or on water (a naval engagement is not a field) is a
/// constraint reject. Two battles on one cell are one candidate carrying both
/// names, not two records on one cell.
fn pool_battlefield(c: &Ctx<'_>) -> Option<Pool> {
    pool_battle(c, temporal_kinds::BattleEra::Current)
}

/// §29's **Historic battlefield** (Historical, Cultural): a drawn battle that ended before the
/// present year (`LandmarkHistory::now_year`), the era [`pool_battlefield`] leaves to it. `None`
/// (`NoTerrain`) without a present year: with no Timeline there is no "past" to read.
fn pool_battlefield_historic(c: &Ctx<'_>) -> Option<Pool> {
    c.inp.history?;
    pool_battle(c, temporal_kinds::BattleEra::Past)
}

/// The body of both battle kinds: the cell of each drawn battle in `era` at the present year
/// (`temporal_kinds::era_of`). With no present year every battle is `Current`, which is the
/// behaviour before the split, so a caller with no Timeline is unchanged.
fn pool_battle(c: &Ctx<'_>, era: temporal_kinds::BattleEra) -> Option<Pool> {
    if c.inp.battles.is_empty() {
        return None;
    }
    let now = c.inp.history.map(|h| h.now_year);
    let (gw, gh) = (c.inp.gw as f64, c.inp.gh as f64);
    let has_settle = !c.inp.settlements.is_empty();
    let mut p = Pool::new();
    // Every candidate is a battle the owner drew: exempt from spacing
    // (`Pool::authored`, Ruling CF item 7). Before the ruling a drawn battle
    // near a town often lost on spacing to a landmark an earlier class had
    // already placed inside the Cultural ring, so the field the owner drew
    // never appeared.
    p.authored = true;
    let mut t_s: Vec<f32> = Vec::new();
    for b in c.inp.battles {
        // The era is the temporal state: a battle not in this kind's era is the other kind's.
        if temporal_kinds::era_of(b, now) != era {
            continue;
        }
        let mut fx = b.x.round();
        let fy = b.y.round();
        if c.inp.world && fx.is_finite() {
            fx = fx.rem_euclid(gw);
        }
        // `!(a >= 0)` also rejects NaN; see the file-level allow.
        if !(fx >= 0.0 && fx < gw && fy >= 0.0 && fy < gh) {
            p.rejected_constraint += 1;
            continue;
        }
        let (x, y) = (fx as usize, fy as usize);
        let i = y * c.inp.gw + x;
        if !c.is_land(i) {
            p.rejected_constraint += 1;
            continue;
        }
        let name = if b.name.trim().is_empty() { "an unnamed battle" } else { b.name.as_str() };
        let years = match b.end_year {
            Some(e) if e != b.start_year => format!("{}–{}", b.start_year, e),
            Some(_) => b.start_year.to_string(),
            None => format!("{}–", b.start_year),
        };
        let fact = match (era, b.end_year, now) {
            (temporal_kinds::BattleEra::Past, Some(e), Some(n)) => {
                format!("site of {} ({}), ended {} years before year {}", name, years, n - e, n)
            }
            _ => format!("site of {} ({})", name, years),
        };
        if let Some(q) = p.cands.iter_mut().find(|q| q.i == i) {
            q.facts.insert(0, fact);
            continue;
        }
        let mut facts = vec![fact];
        if has_settle {
            facts.push(format!("nearest settlement {}", fmt_km(c.nearest_settlement_km(x, y))));
            t_s.push(c.influence(x, y) as f32);
        }
        p.cands.push(Cand { i, x, y, facts });
    }
    if has_settle {
        p.terms.push((BATTLEFIELD_TERMS[0].0, BATTLEFIELD_TERMS[0].1, t_s));
    }
    Some(p)
}

/// §29's **Abandoned settlement** (Historical family, Local class) — research
/// §20's chain *settlement → … → abandonment*, read from the Timeline rather
/// than invented: a settlement a recorded year before the live one had and
/// the live world does not ([`LandmarkHistory::settlements`]).
///
/// **Domain: those former sites.** Hard constraints, each a constraint
/// reject: the cell is on the grid and land (a site the sea has since taken
/// is gone, not abandoned), and no live settlement stands within
/// [`ABANDONED_CLEAR_KM`] (reoccupied ground is not abandoned). The chain
/// names the place and the last year it was recorded.
///
/// **Not a Ruin.** A ruin is research §20's *ruination* stage, which the
/// collapse run records per year as a flag on a settlement it left standing
/// (`CollapseFlags::ruins`, in memory only); this kind reads only absence.
/// `None` (`NoTerrain`) without a history or with no former settlement.
fn pool_abandoned(c: &Ctx<'_>) -> Option<Pool> {
    let h = c.inp.history?;
    if h.settlements.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let mut t_pop: Vec<f32> = Vec::new();
    for s in &h.settlements {
        if s.x >= gw || s.y >= c.inp.gh {
            p.rejected_constraint += 1;
            continue;
        }
        let i = s.y * gw + s.x;
        let near = c.nearest_settlement_km(s.x, s.y);
        if !c.is_land(i) || near < ABANDONED_CLEAR_KM {
            p.rejected_constraint += 1;
            continue;
        }
        let name = if s.name.trim().is_empty() { "an unnamed settlement" } else { s.name.as_str() };
        let mut facts = vec![
            format!("{} stood here until {}", name, s.last_year),
            format!("population {} at its last record", thousands(s.population)),
        ];
        if near.is_finite() {
            facts.push(format!("nearest settlement now {}", fmt_km(near)));
        }
        p.cands.push(Cand { i, x: s.x, y: s.y, facts });
        t_pop.push(s.population as f32);
    }
    p.terms.push((ABANDONED_TERMS[0].0, ABANDONED_TERMS[0].1, t_pop));
    Some(p)
}

/// §29's **Ancient road** (Historical family, Regional class) — a recorded
/// way the live network no longer carries ([`LandmarkHistory::ways`]).
///
/// **One candidate per former way, placed on the old course and off every
/// live way.** The way's control polyline is walked at [`WAY_STEP_CELLS`],
/// the same sampling [`WayGrid::build`] uses, and the landmark goes on the
/// sampled land cell nearest the course's half-way point that no live way
/// crosses. A former way whose whole course is still under live road — the
/// network re-used its line under a new id — has nothing abandoned to mark
/// and is a constraint reject; so is one with no point on the grid. The
/// chain names its class and the last year it was recorded.
///
/// `None` (`NoTerrain`) without a history or with no former way.
fn pool_ancient_road(c: &Ctx<'_>) -> Option<Pool> {
    let h = c.inp.history?;
    if h.ways.is_empty() {
        return None;
    }
    let gw = c.inp.gw;
    let mut p = Pool::new();
    let (mut t_rank, mut t_len) = (vec![], vec![]);
    for fw in &h.ways {
        let w = &fw.way;
        let Some(rank) = way_rank(crate::way_class::WayClass::from(w.way_type)) else {
            p.rejected_constraint += 1;
            continue;
        };
        // Walk the course: (cell, distance along it in cells). One body with Historic crossing
        // (`temporal_kinds::course_samples`), so the two read a former way identically.
        let (samples, along) = temporal_kinds::course_samples(c, w);
        let half = along * 0.5;
        let on_live = |i: usize| c.ways.as_ref().is_some_and(|g| g.ways_here[i] > 0);
        // Nearest the half-way point; `min_by` keeps the first of equals, so
        // the earlier sample along the course wins a tie, deterministically.
        let best = samples
            .iter()
            .filter(|(i, _)| c.is_land(*i) && !on_live(*i))
            .min_by(|a, b| (a.1 - half).abs().total_cmp(&(b.1 - half).abs()));
        let Some(&(i, _)) = best else {
            p.rejected_constraint += 1;
            continue;
        };
        let (x, y) = (i % gw, i / gw);
        let name = if w.name.trim().is_empty() { String::new() } else { format!(" ({})", w.name) };
        // `Way::km` is the network pass's own length; the walked control
        // polyline stands in only where that is absent or not a length.
        let km = if w.km.is_finite() && w.km > 0.0 { w.km } else { along * c.cell_km };
        p.cands.push(Cand {
            i,
            x,
            y,
            facts: vec![
                format!("a {}{} last recorded in {}", rank_label(rank), name, fw.last_year),
                format!("{} of road no longer travelled", fmt_km(km)),
            ],
        });
        t_rank.push(rank as f32);
        t_len.push(km as f32);
    }
    p.terms = vec![
        (ANCIENT_ROAD_TERMS[0].0, ANCIENT_ROAD_TERMS[0].1, t_rank),
        (ANCIENT_ROAD_TERMS[1].0, ANCIENT_ROAD_TERMS[1].1, t_len),
    ];
    Some(p)
}

/// The one place a key becomes a detector. A key with no arm here is not
/// buildable, and [`kinds`] must say so.
fn detect(key: &str, c: &Ctx<'_>, placed: &[Landmark]) -> Option<Pool> {
    match key {
        "waterfall" => pool_waterfall(c),
        "spring" => pool_spring(c),
        "cave" => pool_cave(c),
        "river_confluence" => pool_confluence(c),
        "lake" => pool_lake(c),
        "mountain_pass" => pool_pass(c),
        "saddle" => pool_saddle(c),
        "river_crossing" => pool_river_crossing(c),
        "peak" => pool_peak(c),
        "ridge" => pool_ridge(c),
        "cliff" => pool_cliff(c),
        "gorge" => pool_gorge(c),
        "rock_formation" => pool_rock_formation(c),
        "mine" => pool_resource(c, &MINE_RESOURCES, MINE_MIN_POTENTIAL, &MINE_TERMS, true),
        "quarry" => {
            pool_resource(c, &QUARRY_RESOURCES, QUARRY_MIN_POTENTIAL, &QUARRY_TERMS, false)
        }
        "resource_extraction_site" => {
            pool_resource(c, &EXTRACTION_RESOURCES, EXTRACTION_MIN_POTENTIAL, &EXTRACTION_TERMS, true)
        }
        "harbour" => pool_harbour(c),
        "ford" => pool_ford(c),
        "road_junction" => pool_junction(c),
        "bridge_site" => pool_bridge(c),
        "market_site" => {
            pool_trade_road(c, true, MARKET_MAX_SETTLEMENT_KM, &MARKET_TERMS)
        }
        "caravan_station" => {
            pool_trade_road(c, false, CARAVAN_MIN_SETTLEMENT_KM, &CARAVAN_TERMS)
        }
        "trade_depot" => pool_depot(c),
        "portage" => pool_portage(c),
        "abandoned_settlement" => pool_abandoned(c),
        "ancient_road" => pool_ancient_road(c),
        "fort" => pool_military(c, Garrison::Fort),
        "watchtower" => pool_military(c, Garrison::Watch),
        "fortified_pass" => pool_military(c, Garrison::Pass),
        "fortified_crossing" => pool_military(c, Garrison::Crossing),
        "volcanic_feature" => pool_volcanic(c),
        "border_marker" => pool_border_marker(c),
        "battlefield" => pool_battlefield(c),
        "delta" => natural_kinds::pool_delta(c),
        "ancient_forest" => natural_kinds::pool_ancient_forest(c),
        "salt_works" => natural_kinds::pool_salt_works(c),
        "glacial_feature" => natural_kinds::pool_glacial(c),
        "sacred_mountain" => cultural_kinds::pool_interpreted(c, pool_peak(c), cultural_kinds::Reading::HighPlaces),
        "sacred_grove" => {
            cultural_kinds::pool_interpreted(c, natural_kinds::pool_ancient_forest(c), cultural_kinds::Reading::Grove)
        }
        "shrine" => cultural_kinds::pool_interpreted(c, pool_spring(c), cultural_kinds::Reading::Shrine),
        "ceremonial_site" => {
            cultural_kinds::pool_interpreted(c, pool_rock_formation(c), cultural_kinds::Reading::Ceremonial)
        }
        "battlefield_historic" => pool_battlefield_historic(c),
        "ruin" => temporal_kinds::pool_ruin(c, false),
        "destroyed_fortress" => temporal_kinds::pool_ruin(c, true),
        "historic_crossing" => temporal_kinds::pool_historic_crossing(c),
        "temple" => raised_kinds::pool_temple(c),
        "tomb" => raised_kinds::pool_tomb(c),
        "monument" => raised_kinds::pool_monument(c),
        "pilgrimage_site" => raised_kinds::pool_pilgrimage(c, placed),
        _ => None,
    }
}

// ===========================================================================
// §30 steps 7-11 — the pass
// ===========================================================================

/// §17's `S_L(x) = Σ w_k · F_k(x)`, divided by the weight of the terms that
/// were actually measurable, so an absent input renormalises the sum instead
/// of dragging every candidate toward zero.
fn weighted_sum(terms: &[(&'static str, f64, Vec<f32>)], n: usize) -> Vec<f64> {
    let mut acc = vec![0f64; n];
    let mut wsum = 0f64;
    for (_, w, raw) in terms {
        if raw.len() != n || !(*w > 0.0) {
            continue;
        }
        let nz = norm_term(raw);
        for (a, v) in acc.iter_mut().zip(nz.iter()) {
            *a += w * *v as f64;
        }
        wsum += *w;
    }
    if !(wsum > 0.0) {
        return vec![0.0; n];
    }
    acc.iter().map(|a| (a / wsum).clamp(0.0, 1.0)).collect()
}

/// Whether `spec` is generated for these inputs: buildable, and, for the four raised kinds
/// ([`CULTURAL_RAISED_KINDS`]), only with [`LandmarkInputs::cultural_kinds`] on. With the switch
/// off those four are `NotBuildable`, as every world before Ruling IW had them.
fn built_for(spec: &LandmarkKindSpec, inputs: &LandmarkInputs<'_>) -> bool {
    spec.buildable && (inputs.cultural_kinds || !CULTURAL_RAISED_KINDS.contains(&spec.key))
}

/// What a kind's funnel says when the pass never ran it.
fn skipped_limit(spec: &LandmarkKindSpec, settings: &LandmarkSettings, inputs: &LandmarkInputs<'_>) -> LandmarkLimit {
    if !built_for(spec, inputs) {
        LandmarkLimit::NotBuildable
    } else if !settings.is_armed(spec.key) || settings.cap(spec.key) == 0 {
        LandmarkLimit::Disarmed
    } else {
        LandmarkLimit::NoTerrain
    }
}

/// The result for a pass that cannot run: `n == 0`, `field.len() != n`, or no
/// kind both buildable, armed and capped above 0. Every kind still gets a funnel
/// row whose limit comes from `skipped_limit` (NotBuildable, then Disarmed, else
/// NoTerrain), so the shell's table is never short a row.
fn all_skipped(settings: &LandmarkSettings, inputs: &LandmarkInputs<'_>, t0: std::time::Instant) -> LandmarkResult {
    LandmarkResult {
        landmarks: Vec::new(),
        // Nothing was walked, so nothing was rejected on the walk. A kind
        // skipped here is `NoTerrain`/`Disarmed`/`NotBuildable`, which the
        // funnel already says; inventing reject rows for it would be this list
        // claiming candidates that were never offered.
        rejects: Vec::new(),
        funnels: kinds()
            .iter()
            .map(|k| {
                LandmarkFunnel::empty(
                    k.key,
                    settings.cap(k.key) as usize,
                    skipped_limit(k, settings, inputs),
                )
            })
            .collect(),
        seconds: t0.elapsed().as_secs_f64(),
    }
}

/// **The pass.** Research §30's twelve steps, over whichever inputs the caller
/// really has.
///
/// Deterministic per §27: same world, same settings, same `world_seed` **and
/// the same hand-placed icons** ⇒ the same landmarks in the same order with
/// the same ids. It draws no random numbers at all — the only place a seed
/// appears is [`Landmark::seed`], which is an identity for later passes to
/// derive from, not a source of variation here.
/// `two_runs_of_the_same_world_are_identical` pins this.
///
/// **The fourth term is owner ruling 14's, and it is new.** Moving, adding or
/// deleting a hand-placed icon can move a placement, because
/// [`LandmarkInputs::manual_icons`] is an obstacle field. Any argument of the
/// form *"a pure function of the world, the settings and the seed, so
/// re-running reproduces it"* is one term short as of this change, and holds
/// only while the icon collection is also unchanged.
///
/// ## Order of work, and why kinds are processed by class
///
/// Kinds are processed **Continental first, then Regional, Local, Cultural**,
/// and within a class in table order. That ordering is load-bearing when
/// [`LandmarkSettings::cross_type_competition`] is on: §16 says a major
/// landmark exerts a large exclusion radius, which is only true if the major
/// one is placed first. Processing in table order instead would let a Physical
/// Local type claim the ground a Continental one needed, purely because
/// Physical is the first family in §29's list.
pub fn generate(
    inputs: &LandmarkInputs<'_>,
    settings: &LandmarkSettings,
    world_seed: u64,
) -> LandmarkResult {
    let t0 = std::time::Instant::now();
    let n = inputs.n();
    if n == 0 || inputs.field.len() != n {
        // A caller bug or an empty world. Neither is a reason to panic across
        // the gdext boundary, and neither is a reason to invent a landmark.
        return all_skipped(settings, inputs, t0);
    }

    let active: Vec<&'static LandmarkKindSpec> = kinds()
        .iter()
        .filter(|k| built_for(k, inputs) && settings.is_armed(k.key) && settings.cap(k.key) > 0)
        .collect();
    if active.is_empty() {
        return all_skipped(settings, inputs, t0);
    }

    let need = active.iter().fold(Needs::default(), |acc, k| acc.merge(Needs::of(k.key)));
    let ctx = Ctx::build(inputs, need);
    let cell_km = ctx.cell_km;

    // Radii in cells, and the largest of them, which is the bucket edge.
    let radius_cells = |class: LandmarkClass| -> f64 {
        if !(cell_km > 0.0) {
            return 0.0;
        }
        let r = settings.radius_km(class) / cell_km;
        if r.is_finite() && r > 0.0 {
            r
        } else {
            0.0
        }
    };
    let max_radius = active
        .iter()
        .map(|k| radius_cells(k.class))
        .fold(0.0f64, |a, b| if b > a { b } else { a });

    // Continental first. See the doc comment.
    let mut order: Vec<&'static LandmarkKindSpec> = active.clone();
    order.sort_by_key(|k| {
        (
            k.class.index(),
            kinds().iter().position(|q| q.key == k.key).unwrap_or(usize::MAX),
        )
    });

    let mut shared = Buckets::new(inputs.gw, inputs.gh, inputs.world, max_radius);
    // Owner ruling 14's obstacle field, and its own `Buckets` rather than a
    // seeding of `shared`/`own`: an icon exerts `MANUAL_ICON_EXCLUSION_KM`,
    // not the candidate's class radius, and `Buckets::fits` reads one radius
    // per query. `None` when there are no icons, so a world without any runs
    // exactly the code it ran before this input existed — the reason every
    // placement in this file's tests is unmoved.
    let icon_r = if cell_km > 0.0 {
        let r = MANUAL_ICON_EXCLUSION_KM / settings.crowding_in_force() / cell_km;
        if r.is_finite() && r > 0.0 {
            r
        } else {
            0.0
        }
    } else {
        0.0
    };
    let icon_field: Option<Buckets> = if inputs.manual_icons.is_empty() || icon_r <= 0.0 {
        None
    } else {
        let mut b = Buckets::new(inputs.gw, inputs.gh, inputs.world, icon_r);
        for m in inputs.manual_icons {
            // Not defensive about a panic — `Buckets::take`'s float-to-int
            // casts saturate, so a NaN mark is stored safely and can never
            // *block* anything (`fits` compares squared distances, and every
            // comparison against NaN is false). It is defensive about the
            // **diagnostic**: `nearest_conflict_sq` answers `Some(NaN)` for
            // such a point, which would turn a perfectly clearable
            // `needs_crowding` into a false `None` for a candidate some
            // *other* ring turned away. Measured by
            // `a_nan_point_is_reported_as_a_conflict_by_nearest_conflict_sq`.
            if m.x.is_finite() && m.y.is_finite() {
                b.take(m.x, m.y);
            }
        }
        Some(b)
    };
    let mut funnels: BTreeMap<&'static str, LandmarkFunnel> = BTreeMap::new();
    let mut out: Vec<Landmark> = Vec::new();
    let mut rejects: Vec<LandmarkReject> = Vec::new();
    // The crowding actually in force, read once. `needs_crowding` is a ratio
    // against this, and reading it from the same accessor `radius_km` uses is
    // what stops the two disagreeing.
    let crowding = settings.crowding_in_force();

    for spec in order {
        let cap = settings.cap(spec.key) as usize;
        let pool = match detect(spec.key, &ctx, &out) {
            Some(p) => p,
            None => {
                // The input this kind needs is absent. Zero candidates, zero
                // placed, and the reason said out loud.
                funnels.insert(
                    spec.key,
                    LandmarkFunnel::empty(spec.key, cap, LandmarkLimit::NoTerrain),
                );
                continue;
            }
        };
        let candidates = pool.candidates();
        let scores = match &pool.scores {
            Some(s) if s.len() == pool.cands.len() => s.clone(),
            _ => weighted_sum(&pool.terms, pool.cands.len()),
        };
        // Groups already given their one placement (`Pool::group`); empty for every kind
        // that does not group, so the test below never fires for them.
        let mut groups_done: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
        let grouped = pool.group.len() == pool.cands.len() && !pool.group.is_empty();
        let mut rejected_group = 0usize;

        // §30 step 8. Sorted by suitability, ties broken by cell index so the
        // order is total and therefore reproducible.
        let mut ord: Vec<usize> = (0..pool.cands.len()).collect();
        ord.sort_by(|a, b| {
            scores[*b]
                .partial_cmp(&scores[*a])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| pool.cands[*a].i.cmp(&pool.cands[*b].i))
        });

        let r = radius_cells(spec.class);
        // An overlay (a cultural reading of another kind's feature) keeps its own kind's spacing and
        // never touches the shared field, so it can share a cell with the feature it reads.
        let mut own = if settings.cross_type_competition && !pool.overlay {
            None
        } else {
            Some(Buckets::new(inputs.gw, inputs.gh, inputs.world, r))
        };

        let mut rejected_score = 0usize;
        let mut rejected_spacing = 0usize;
        let mut placed = 0usize;
        let mut walked = 0usize;
        // Retained rows for THIS kind, so one prolific kind cannot spend the
        // whole budget. See `REJECT_LIST_MAX_PER_KIND`.
        let mut listed = 0usize;
        while walked < ord.len() {
            if placed >= cap {
                break;
            }
            let ci = ord[walked];
            walked += 1;
            if scores[ci] < SCORE_FLOOR {
                rejected_score += 1;
                if listed < REJECT_LIST_MAX_PER_KIND {
                    listed += 1;
                    let c = &pool.cands[ci];
                    rejects.push(LandmarkReject {
                        kind: spec.key,
                        x: c.x,
                        y: c.y,
                        score: scores[ci],
                        reason: LandmarkRejectReason::Score,
                        needs_crowding: None,
                    });
                }
                continue;
            }
            if grouped && groups_done.contains(&pool.group[ci]) {
                // The group's one placement is made (a patron raised its temple): a
                // constraint, not a quality judgement, so it is counted with them.
                rejected_group += 1;
                continue;
            }
            let cand = &pool.cands[ci];
            let (fx, fy) = (cand.x as f64, cand.y as f64);
            // The icon ring never exceeds the candidate's own: see
            // `LandmarkInputs::manual_icons` for why the `min` is load-bearing
            // rather than defensive.
            let ir = if icon_r < r { icon_r } else { r };
            // An authored candidate skips both rings (`Pool::authored`); it
            // still takes its place in the field below, so generated kinds
            // keep their distance from it.
            let fits_peers = pool.authored
                || match &own {
                    Some(b) => b.fits(fx, fy, r),
                    None => shared.fits(fx, fy, r),
                };
            let fits_icons = pool.authored || icon_field.as_ref().is_none_or(|b| b.fits(fx, fy, ir));
            if !fits_peers || !fits_icons {
                rejected_spacing += 1;
                if listed < REJECT_LIST_MAX_PER_KIND {
                    listed += 1;
                    // `d < r` by construction — `fits` said so — and the ring
                    // scales as `base / crowding`, so it clears at
                    // `crowding * r / d`. Guarded on `d > 0`: a blocker on this
                    // very cell is not reachable by any finite setting, and
                    // saying `None` there is the honest answer.
                    //
                    // Two rings can block one candidate, and clearing it needs
                    // enough Crowding for **both**, so the answer is the
                    // larger of the two ratios. The icon ring divides by the
                    // same `crowding_in_force()` the class ring does, so this
                    // is the same formula twice and stays exact rather than
                    // becoming an estimate.
                    //
                    // A ring that blocked but cannot be cleared (`d == 0`, or
                    // a non-finite ratio) makes the whole answer `None`, not
                    // the other ring's number: quoting the clearable one would
                    // promise a Crowding that still would not place this
                    // candidate.
                    let peers_sq = match &own {
                        Some(b) => b.nearest_conflict_sq(fx, fy, r),
                        None => shared.nearest_conflict_sq(fx, fy, r),
                    };
                    let icons_sq = icon_field.as_ref().and_then(|b| b.nearest_conflict_sq(fx, fy, ir));
                    let mut needs: Option<f64> = None;
                    let mut unclearable = false;
                    for (sq, ring) in [(peers_sq, r), (icons_sq, ir)] {
                        let Some(d2) = sq else { continue };
                        let d = d2.sqrt();
                        let v = if d > 0.0 { crowding * ring / d } else { f64::INFINITY };
                        if v.is_finite() {
                            needs = Some(needs.map_or(v, |b| if v > b { v } else { b }));
                        } else {
                            unclearable = true;
                        }
                    }
                    let needs = if unclearable { None } else { needs };
                    rejects.push(LandmarkReject {
                        kind: spec.key,
                        x: cand.x,
                        y: cand.y,
                        score: scores[ci],
                        reason: LandmarkRejectReason::Spacing,
                        needs_crowding: needs,
                    });
                }
                continue;
            }
            match &mut own {
                Some(b) => b.take(fx, fy),
                None => shared.take(fx, fy),
            }
            placed += 1;
            if grouped {
                groups_done.insert(pool.group[ci]);
            }
            let label = pool.label.get(ci).copied().flatten();
            let mut causal = cand.facts.clone();
            causal.push(label.unwrap_or(spec.label).to_string());
            out.push(Landmark {
                id: 0,
                kind: spec.key.to_string(),
                class: spec.class,
                x: cand.x,
                y: cand.y,
                elevation: ctx.elev_m(cand.i),
                score: scores[ci],
                importance: 0.0,
                causal,
                seed: landmark_seed(
                    world_seed,
                    cand.i as u64,
                    spec.class,
                    GENERATOR_VERSION,
                ),
                label: label.map(str::to_string),
                figure: pool.figure.get(ci).cloned().flatten(),
            });
        }
        // Everything the walk never reached, because the cap ran out. Its own
        // bucket since 2026-08-30 — see `LandmarkFunnel`'s doc comment. These
        // candidates passed every test the generator applies; the only thing
        // that stopped them is the number the user set.
        let rejected_cap = ord.len() - walked;
        let rejected_constraint = pool.rejected_constraint + rejected_group;
        // The best-scoring of them, and only the best-scoring: `ord` is
        // score-sorted, so this is the head of the queue the cap cut off. The
        // tail is unbounded (a cap of 1 on a 40 000-candidate kind rejects
        // 39 999 here) and is exactly the payload `LandmarkReject`'s note is
        // about, so it is never materialised at all — not built and then
        // truncated.
        //
        // These rows are NOT a claim that the candidate would have been placed.
        // The walk stopped, so nothing tested them against the spacing field a
        // higher cap would have grown; several of them would collide with each
        // other. They are "the next in line", which is what the cap bucket
        // means and all it means.
        for &ci in ord[walked..].iter().take(REJECT_LIST_MAX_PER_KIND.saturating_sub(listed)) {
            let c = &pool.cands[ci];
            rejects.push(LandmarkReject {
                kind: spec.key,
                x: c.x,
                y: c.y,
                score: scores[ci],
                reason: LandmarkRejectReason::Cap,
                needs_crowding: None,
            });
        }

        let limit = if candidates == 0 {
            LandmarkLimit::NoTerrain
        } else if rejected_cap > 0 || (cap > 0 && placed >= cap) {
            // `rejected_cap > 0` is the direct statement — something was turned
            // away purely by the number. The second clause still matters for
            // the exact-fit case, where the walk ended on the last candidate
            // AND on the cap, so nothing was turned away but the cap is still
            // what is binding: dragging the slider right would place more if
            // more existed. Both are `at cap` to a reader.
            LandmarkLimit::AtCap
        } else if placed == 0 && rejected_constraint + rejected_score == candidates {
            LandmarkLimit::NoTerrain
        } else if rejected_spacing > 0 {
            LandmarkLimit::Spacing
        } else {
            LandmarkLimit::Candidates
        };

        funnels.insert(
            spec.key,
            LandmarkFunnel {
                kind: spec.key.to_string(),
                candidates,
                rejected_constraint,
                rejected_score,
                rejected_spacing,
                rejected_cap,
                cap,
                placed,
                limit,
            },
        );
    }

    // §30 step 11 — importance, after every kind is placed, because §24 wants
    // it to be a property of the world rather than of one detector.
    assign_importance(&mut out, &ctx);
    for (k, lm) in out.iter_mut().enumerate() {
        lm.id = k as u64 + 1;
    }

    LandmarkResult {
        funnels: kinds()
            .iter()
            .map(|k| {
                funnels.remove(k.key).unwrap_or_else(|| {
                    LandmarkFunnel::empty(
                        k.key,
                        settings.cap(k.key) as usize,
                        skipped_limit(k, settings, inputs),
                    )
                })
            })
            .collect(),
        landmarks: out,
        rejects,
        seconds: t0.elapsed().as_secs_f64(),
    }
}

/// §24 — "Cartalith should avoid assigning importance solely through a random
/// rarity variable … A feature becomes important because something makes it
/// important."
///
/// The three terms are [`IMPORTANCE_TERMS`], normalised across the whole placed
/// set so importance is comparable between a waterfall and a mine rather than
/// only within a kind. The settlement term is simply absent from the sum when
/// there are no settlements — the same renormalisation every suitability model
/// here uses.
fn assign_importance(out: &mut [Landmark], ctx: &Ctx<'_>) {
    if out.is_empty() {
        return;
    }
    let n = out.len();
    let mut t_s: Vec<f32> = Vec::with_capacity(n);
    let mut t_c: Vec<f32> = Vec::with_capacity(n);
    let mut t_i: Vec<f32> = Vec::with_capacity(n);
    for lm in out.iter() {
        t_s.push(lm.score as f32);
        t_c.push(class_weight(lm.class));
        t_i.push(ctx.influence(lm.x, lm.y) as f32);
    }
    let mut terms: Vec<(&'static str, f64, Vec<f32>)> = vec![
        (IMPORTANCE_TERMS[0].0, IMPORTANCE_TERMS[0].1, t_s),
        (IMPORTANCE_TERMS[1].0, IMPORTANCE_TERMS[1].1, t_c),
    ];
    if !ctx.inp.settlements.is_empty() {
        terms.push((IMPORTANCE_TERMS[2].0, IMPORTANCE_TERMS[2].1, t_i));
    }
    let imp = weighted_sum(&terms, n);
    for (lm, v) in out.iter_mut().zip(imp) {
        lm.importance = v;
    }
}

// ===========================================================================
// Tests
// ===========================================================================

/// Tests for the landmark pass. The hand-shaped fixtures here are built to reach
/// code that a generated world cannot (quantised grids, one-channel strips, two
/// cones); the `real_world` ones re-run the engine's own terrain so a kind cannot
/// be flagged buildable and then place nothing.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: found-bug sweep R4 for the load rank. Walking `WayClass::ALL`,
    /// every land class (one with a planner row) has a rank and the sea lane has
    /// none rather than a rank-0 stand-in; the generated types keep their ranks
    /// as literals (track and ancient 0, road 1, regional 2, highway 3), so the
    /// re-keying cannot move a landmark.
    #[test]
    fn way_rank_covers_every_land_class_and_no_sea_lane() {
        use crate::way_class::{planner_row, WayClass};
        for c in WayClass::ALL {
            assert_eq!(way_rank(c).is_some(), planner_row(c).is_some(), "{c:?}");
        }
        let r = |t: crate::WayType| way_rank(WayClass::from(t));
        assert_eq!(
            [r(crate::WayType::Track), r(crate::WayType::Ancient), r(crate::WayType::Road), r(crate::WayType::Regional), r(crate::WayType::Highway)],
            [Some(0), Some(0), Some(1), Some(2), Some(3)]
        );
    }

    /// Sea level used by every fixture: 0.42, equal to `WorldParams::defaults().sea_level`.
    const SEA: f64 = 0.42;
    /// Peak height in metres used by every fixture: 4000, equal to
    /// `WorldParams::defaults().peak_m` and the `LandmarkInputs::new` default.
    const PEAK_M: f64 = 4000.0;

    /// A small world built to reach the code rather than to look pretty: a
    /// rough mountain belt in the west, a **north-south escarpment** at 30 % of
    /// the width (the one landform that produces a real cell-scale cliff at
    /// kilometre resolution), a closed basin that pools into a lake, three
    /// summits, and a coast in the east. Deterministic, so a failure names a
    /// shape rather than a seed.
    ///
    /// Sized against the real defaults: 256 x 192 at 1 000 km across is a
    /// 3.9 km cell, the same order as `WorldParams::defaults`' 512 at 800 km.
    /// That matters — the class radii are in km, so a fixture on a 200 km map
    /// would have a 34 km regional exclusion swallowing a fifth of the world
    /// and every kind after the first would starve on spacing.
    fn test_field(gw: usize, gh: usize) -> Vec<f32> {
        let mut f = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let fx = x as f64 / gw as f64;
                let fy = y as f64 / gh as f64;
                // Tilt: land to fx ~ 0.40, then sea.
                let mut h = 0.80 - 0.633 * fx;
                // The escarpment. Half a step either side, over about one cell.
                h += 0.14 * ((0.30 - fx) * 400.0).tanh();
                // Roughness, west only — this is what makes gradients steep
                // enough for a waterfall to exist at all.
                let mask = ((0.35 - fx) * 4.0).clamp(0.0, 1.0);
                let rough = (x as f64 * 0.55).sin() * (y as f64 * 0.47).cos()
                    + 0.5 * (x as f64 * 1.3).sin() * (y as f64 * 1.1).cos();
                h += mask * 0.030 * rough;
                // Six east-west troughs. Without them the drainage runs in
                // parallel rills and no cell ever accumulates enough flow to
                // be a river, so the waterfall constraint could never fire —
                // exactly the "shape the fixture to reach the code" rule.
                h -= 0.050 * (fy * std::f64::consts::PI * 6.0).sin().abs();
                for (px, py, amp, sig) in [
                    (0.10f64, 0.22f64, 0.14f64, 0.030f64),
                    (0.18, 0.62, 0.11, 0.028),
                    (0.07, 0.86, 0.09, 0.025),
                ] {
                    let d2 = (fx - px).powi(2) + (fy - py).powi(2);
                    h += amp * (-d2 / (2.0 * sig * sig)).exp();
                }
                // A closed basin west of the escarpment, which the priority
                // flood fills as an above-sea lake.
                let d2 = (fx - 0.20f64).powi(2) + (fy - 0.50f64).powi(2);
                h -= 0.20 * (-d2 / (2.0 * 0.040f64 * 0.040)).exp();
                f[y * gw + x] = h.clamp(0.0, 1.0) as f32;
            }
        }
        f
    }

    /// A Gaussian potential blob, standing in for one of
    /// `build_resource_potentials`' fifteen fields.
    fn blob(gw: usize, gh: usize, px: f64, py: f64, sig: f64) -> Vec<f32> {
        let mut v = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let d2 = (x as f64 / gw as f64 - px).powi(2) + (y as f64 / gh as f64 - py).powi(2);
                v[y * gw + x] = (-d2 / (2.0 * sig * sig)).exp() as f32;
            }
        }
        v
    }

    /// The hand-built fixture world: the height field plus every optional raster the
    /// detectors read, built by `world(gw, gh, width_km)`. Not a model of generated
    /// output; see `RealWorld` for that.
    struct World {
        gw: usize,
        gh: usize,
        width_km: f64,
        field: Vec<f32>,
        flow: Vec<f32>,
        chan: Vec<u8>,
        recv: Vec<i32>,
        order: Vec<i16>,
        water: Vec<u8>,
        corridors: Vec<f32>,
        iron: Vec<f32>,
        stone: Vec<f32>,
        /// Stands in for one of [`EXTRACTION_RESOURCES`] — Mine and Quarry's
        /// fixtures get `iron`/`stone`, so Resource extraction site needs its
        /// own so `every_buildable_kind_can_actually_place_one` can reach it.
        timber: Vec<f32>,
        /// A tight strong-rock outcrop (granite, `s` 0.85) centred on
        /// `test_field`'s own first summit blob (cell ~(26,42) at this
        /// fixture's size), in shale (`s` 0.30) everywhere else: an outcrop
        /// with real topographic expression. Rock formation's whole domain
        /// (GF-6: it reads `s`); no knickpoints, as on a world whose
        /// processes are off.
        rock: RockView,
        /// Two vents on the western belt, standing in for
        /// `WorldState::volcanic_field`. Volcanic feature's whole domain is a
        /// local maximum of this above `VOLCANIC_MIN_ACTIVITY`, and the
        /// fixture had no such field at all until that kind was built — which
        /// is why `every_buildable_kind_can_actually_place_one` caught it
        /// rather than the flag shipping green over an absent input.
        volcanism: Vec<f32>,
        settlements: Vec<LandmarkSite>,
        /// `cartalith_civ::assign_territory`'s real cost-distance Voronoi over
        /// this same terrain and the same eight towns — `places` below makes
        /// each of them its own faction's sole capital, so the sweep carves
        /// eight wedges and every settlement boundary in this fixture is a
        /// real, computed border rather than a hand-drawn mask. Border
        /// marker's whole domain, and the same "wired through the engine's
        /// own functions" rule this struct's other fields already follow.
        territory: Vec<i32>,
        /// The **routed** way network over this same terrain, produced by the
        /// engine's own `civ_hierarchical_network_topology` +
        /// `civ_consolidate_and_smooth_ways` rather than by hand-drawn
        /// polylines — the five way-graph kinds read a graph, so a fixture
        /// that faked one would test nothing they will meet in the shell.
        ways: Vec<crate::Way>,
    }

    /// The fixture's towns, in one place because three things read them: the
    /// landmark pass's own gravity term, the network pass that routes roads
    /// between them, and Market/Caravan/Depot, whose whole constraint is the
    /// distance from one.
    ///
    /// Eight rather than the two this fixture began with, and the reason is
    /// [`JUNCTION_MIN_WAYS`]: a two-settlement world routes one edge and has
    /// no junction anywhere, so `road_junction` could never fire and the
    /// "flag flipped, places nothing" failure would ship. All eight sit on the
    /// western land strip (`test_field` runs to sea at about `fx = 0.38`) and
    /// clear of the closed basin at `(0.20, 0.50)` that floods into the lake.
    fn towns(gw: usize, gh: usize) -> Vec<(usize, usize, u32)> {
        // The first two are this fixture's original pair, spelled the way they
        // were spelled before (`gw / 4, gh / 3` and `gw / 3, gh * 2 / 3`), so
        // the six added for the network do not silently move them.
        vec![
            (gw / 4, gh / 3, 12_000u32),
            (gw / 3, gh * 2 / 3, 4_000),
            (gw * 9 / 100, gh * 12 / 100, 9_000),
            (gw * 11 / 100, gh * 52 / 100, 6_000),
            (gw * 8 / 100, gh * 83 / 100, 5_000),
            (gw * 27 / 100, gh / 10, 7_000),
            (gw * 21 / 100, gh * 89 / 100, 3_000),
            (gw * 34 / 100, gh * 47 / 100, 8_000),
        ]
    }

    /// The fixture wired through the engine's own hydrology and corridor
    /// functions rather than through hand-written masks, so the detectors are
    /// exercised against the shapes they will really see.
    fn world(gw: usize, gh: usize, width_km: f64) -> World {
        let field = test_field(gw, gh);
        let flow = cartalith_hydrology::compute_flow(gw, gh, &field, None, false, false);
        let ch = cartalith_hydrology::build_channels(
            &field, &flow, gw, gh, SEA, false, 1.0, width_km,
        );
        let order = cartalith_hydrology::strahler_from_receivers(&ch.recv, &flow, &ch.chan);
        let wb = crate::build_water_bodies(&field, gw, gh, SEA, false, None);
        let raw_slope = crate::build_raw_slope_field(&field, gw, gh, false);
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, width_km);
        let corridors = crate::build_route_corridors(
            &field,
            &raw_slope,
            Some(&flow),
            gw,
            gh,
            SEA,
            false,
            thresh,
        );
        // The real routed network, over this same terrain: the engine's own
        // MST/Dijkstra topology pass, then the busiest-first consolidation
        // that is what puts three strokes through one cell and makes a
        // junction exist at all. `biome` is a uniform `0`, whose
        // `civ_biome_friction` is exactly `1.0` — the neutral choice, stated
        // rather than a fabricated vegetation map; `order` is the same
        // Strahler field this fixture already computes.
        let places: Vec<crate::NamedSettlement> = towns(gw, gh)
            .iter()
            .enumerate()
            .map(|(k, (x, y, pop))| crate::NamedSettlement {
                tid: 0,
                placement: crate::SettlementPlacement {
                    x: *x,
                    y: *y,
                    suit: 0.0,
                    faction: k as i32 + 1,
                    capital: true,
                    kind: crate::SettlementKind::Capital,
                    coastal: false,
                },
                name: format!("T{}", k),
                pop: *pop,
            })
            .collect();
        let placements: Vec<crate::SettlementPlacement> =
            places.iter().map(|p| p.placement).collect();
        let biome = vec![0u8; gw * gh];
        let topology = crate::civ_hierarchical_network_topology(
            &placements,
            gw,
            gh,
            SEA,
            &field,
            &flow,
            &order,
            &biome,
            &wb.classification,
            false,
            width_km,
        );
        let ways = crate::civ_consolidate_and_smooth_ways(
            &topology,
            &places,
            &field,
            &wb.classification,
            gw,
            gh,
            width_km,
        );
        let territory = {
            let travel_cost = crate::build_travel_cost(&field, gw, gh, SEA, false);
            crate::assign_territory(&places, &travel_cost, gw, gh, false)
        };
        World {
            gw,
            gh,
            width_km,
            field,
            flow,
            chan: ch.chan,
            recv: ch.recv,
            order,
            water: wb.classification,
            corridors,
            iron: {
                let mut v = blob(gw, gh, 0.24, 0.20, 0.028);
                for (px, py) in [(0.26f64, 0.72f64), (0.13, 0.10)] {
                    let b = blob(gw, gh, px, py, 0.030);
                    for i in 0..v.len() {
                        if b[i] > v[i] {
                            v[i] = b[i];
                        }
                    }
                }
                v
            },
            stone: {
                let mut v = blob(gw, gh, 0.23, 0.45, 0.028);
                let b = blob(gw, gh, 0.26, 0.92, 0.028);
                for i in 0..v.len() {
                    if b[i] > v[i] {
                        v[i] = b[i];
                    }
                }
                v
            },
            timber: {
                let mut v = blob(gw, gh, 0.30, 0.30, 0.028);
                let b = blob(gw, gh, 0.10, 0.55, 0.028);
                for i in 0..v.len() {
                    if b[i] > v[i] {
                        v[i] = b[i];
                    }
                }
                v
            },
            rock: {
                // Centred on `test_field`'s first summit blob (px=0.10,
                // py=0.22) so the outcrop has genuine positive TPI, not just
                // a geology-map anomaly with no topographic expression.
                // Radius sqrt(2) cells: inside `r_fine` (2 cells at this
                // fixture's resolution), so the window holds shale and the
                // contrast is real -- the failure
                // `rock_formation_needs_contrast_not_just_high_strength`
                // pins directly.
                let (cx, cy) = ((0.10 * gw as f64).round(), (0.22 * gh as f64).round());
                let granite: Vec<bool> = (0..gw * gh)
                    .map(|i| {
                        let (x, y) = ((i % gw) as f64, (i / gw) as f64);
                        (x - cx).powi(2) + (y - cy).powi(2) <= 2.0
                    })
                    .collect();
                rock_fixture(gw, gh, |i| granite[i])
            },
            volcanism: {
                // Both centres sit on the land strip west of `fx = 0.38` and
                // clear of the closed basin at (0.20, 0.50).
                let mut v = blob(gw, gh, 0.12, 0.35, 0.030);
                let b = blob(gw, gh, 0.25, 0.75, 0.030);
                for i in 0..v.len() {
                    if b[i] > v[i] {
                        v[i] = b[i];
                    }
                }
                v
            },
            settlements: towns(gw, gh)
                .iter()
                .map(|(x, y, pop)| LandmarkSite {
                    x: *x,
                    y: *y,
                    population: *pop as f64,
                })
                .collect(),
            territory,
            ways,
        }
    }

    /// Wires every `World` raster into a `LandmarkInputs`, with `res` as the
    /// resource pairs. Fixture glue only.
    fn inputs<'a>(w: &'a World, res: &'a [(&'a str, &'a [f32])]) -> LandmarkInputs<'a> {
        let mut i = LandmarkInputs::new(&w.field, w.gw, w.gh, SEA, false, w.width_km);
        i.peak_m = PEAK_M;
        i.flow = Some(&w.flow);
        i.channel = Some(&w.chan);
        i.recv = Some(&w.recv);
        i.order = Some(&w.order);
        i.water = Some(&w.water);
        i.corridors = Some(&w.corridors);
        i.rock = Some(&w.rock);
        i.volcanism = Some(&w.volcanism);
        i.territory = Some(&w.territory);
        i.resources = res;
        i.settlements = &w.settlements;
        i.ways = &w.ways;
        i
    }

    /// The whole shipped civilisation pipeline, on a world
    /// `cartalith_engine::generate_terrain` really produced — not this
    /// module's hand-shaped fixture.
    ///
    /// The app's own pass is [`crate::pipeline::compute_civilisation_with`]. It was a
    /// private function in a cdylib when this was written (until R2 T2-d), so its call sequence is reproduced here.
    ///
    /// *This cited `examples/_peakaudit_peak.rs` as a second place doing the
    /// same thing until 2026-09-03, when that probe and its two siblings were
    /// deleted with the memory audit they were built for. This is now the only
    /// reproduction of that sequence, which is worth knowing before editing
    /// it: nothing else will disagree with you if it drifts.*
    struct RealWorld {
        gw: usize,
        gh: usize,
        width_km: f64,
        sea: f64,
        world: bool,
        ws: cartalith_engine::WorldState,
        wb: Vec<u8>,
        corridors: Vec<f32>,
        order: Vec<i16>,
        sites: Vec<LandmarkSite>,
        /// `assign_territory`'s real per-cell faction-id output over the six
        /// factions `place_settlements_with_water_edge_snap` really assigned.
        territory: Vec<i32>,
        ways: Vec<crate::Way>,
        resources: crate::ResourcePotentials,
        /// `build_biome_raster` over the world's water classification, temperature and rainfall: Ancient
        /// forest's and Salt works' input.
        biome: Vec<u8>,
        /// [`fixture_faiths`] over the six factions, so the cultural kinds have a faith to read.
        faiths: Vec<FactionFaith>,
        /// [`RockView::for_world`] on `ws`, `None` when it refuses.
        rock: Option<RockView>,
        /// The same settlements as [`CivSite`]s (Ruling IW, N1), `tid` = position + 1 (the
        /// shell assigns real ones; `0` is the unassigned sentinel, so it is not used), no
        /// founding year (a test sets one where it needs it).
        civ: Vec<CivSite>,
    }

    /// Runs `generate_terrain` (bounded map, `WorldParams::defaults`) and the civ
    /// passes the shell runs after it, so the landmark tests read the same rasters
    /// the shell hands them. Slow compared with `world()`; use it only where
    /// "a world nobody shaped for the kind" is the point.
    fn build_real_world(gw: usize, gh: usize, seed: i32) -> RealWorld {
        let mut p = cartalith_engine::WorldParams::defaults(gw, gh, seed);
        p.world = false;
        let ws = cartalith_engine::generate_terrain(&p);
        let (sea, world, width_km) = (ws.sea_level, p.world, p.map_width_km);
        let wb = crate::build_water_bodies(&ws.field, gw, gh, sea, world, Some(&ws.rainfall));
        let biome = crate::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);
        let soil_slope = crate::build_slope_field(&ws.field, gw, gh, world);
        let lithology = crate::build_lithology(
            &ws.field,
            &ws.age_field,
            &ws.volcanic_field,
            &ws.crust_field,
            &ws.resistance_field,
            &ws.rainfall,
            sea,
        );
        let soil = crate::build_soil_fertility(
            &lithology,
            &ws.temperature,
            &ws.rainfall,
            &soil_slope,
            &ws.age_field,
        );
        let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, width_km);
        let water_access =
            crate::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea, flow_thresh, world);
        let carrying_cap = crate::build_carrying_capacity(
            &soil,
            &water_access,
            Some(&biome),
            &ws.temperature,
            &ws.field,
            sea,
            0.0,
            None,
        );
        let resources = crate::build_resource_potentials(
            &lithology,
            Some(&ws.boundary_type),
            Some(&ws.shear_field),
            Some(&ws.flow_discharge),
            Some(&biome),
            &ws.field,
            &ws.rainfall,
            &ws.age_field,
            gw,
            gh,
            sea,
            Some(&ws.volcanic_field),
            true,
            false, world,
        );
        let raw_slope = crate::build_raw_slope_field(&ws.field, gw, gh, world);
        let corridors = crate::build_route_corridors(
            &ws.field,
            &raw_slope,
            Some(&ws.flow_discharge),
            gw,
            gh,
            sea,
            world,
            flow_thresh,
        );
        let landmass =
            crate::build_landmass_quality(&ws.field, Some(&carrying_cap), gw, gh, sea, world);
        // Ruling N's coastal half: proximity to a real traced ocean
        // coastline, not `build_coast_sdf`'s distance to any water cell.
        let coast_reach = crate::build_coast_reach(
            &cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea),
            &wb.classification,
            gw,
            gh,
        );
        let flood =
            crate::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea);
        // Ruling ER: rebuilt along the tree the world was routed with.
        let (order, river_polys) = crate::fresh_river_network_with(
            &ws.field,
            &ws.flow_discharge,
            gw,
            gh,
            sea,
            world,
            p.river_density,
            width_km,
            ws.integrated_drainage,
            cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, world).as_ref(),
            cartalith_engine::fill_tilt_of(ws.basin_routing),
        );
        let river_reach = crate::build_river_reach(&river_polys, &order, gw, gh);
        let ctx = crate::SuitabilityCtx {
            water_bodies: Some(&wb.classification),
            corridor: Some(&corridors),
            landmass: Some(&landmass.quality),
            flow: Some(&ws.flow_discharge),
            river_reach: Some(&river_reach),
            coast_reach: Some(&coast_reach),
            river_front: None,
            confluence: None,
            resources: Some(&resources),
            rain: Some(&ws.rainfall),
            flood: Some(&flood),
            slope_raw: Some(&raw_slope),
            flow_thresh,
        };
        let suit = crate::build_settlement_suitability(
            &soil,
            &water_access,
            &carrying_cap,
            &ws.field,
            &soil_slope,
            gw,
            gh,
            sea,
            Some(&ctx),
        );
        let seeds = crate::find_settlement_seeds(
            &suit,
            gw,
            gh,
            0.42,
            (gw as f64 / 22.0).floor().max(6.0),
        );
        let placements = crate::place_settlements_with_water_edge_snap(
            &seeds,
            &suit,
            &ws.field,
            &wb.classification,
            &wb.fill_level,
            gw,
            gh,
            sea,
            world,
            6,
            &flood,
            &ws.flow_discharge,
            flow_thresh,
            width_km,
        );
        let topology = crate::civ_hierarchical_network_topology(
            &placements,
            gw,
            gh,
            sea,
            &ws.field,
            &ws.flow_discharge,
            &order,
            &biome,
            &wb.classification,
            world,
            width_km,
        );
        let mut rng = crate::civ_name_rng();
        let settlements = crate::name_and_populate_settlements_with_rng(&placements, &mut rng, &[]);
        let ways = crate::civ_consolidate_and_smooth_ways(
            &topology,
            &settlements,
            &ws.field,
            &wb.classification,
            gw,
            gh,
            width_km,
        );
        let civ: Vec<CivSite> = settlements
            .iter()
            .enumerate()
            .map(|(k, s)| CivSite {
                x: s.placement.x,
                y: s.placement.y,
                population: s.pop as f64,
                faction: s.placement.faction,
                kind: s.placement.kind,
                tid: k as u64 + 1,
                name: s.name.clone(),
                founded: None,
                belief_faith: None,
            })
            .collect();
        let sites = settlements
            .iter()
            .map(|s| LandmarkSite {
                x: s.placement.x,
                y: s.placement.y,
                population: s.pop as f64,
            })
            .collect();
        // Real territory over this real world: `place_settlements_with_
        // water_edge_snap`'s own `faction_count` argument above (6) already
        // split `settlements` across six factions with real capitals, so
        // this is the same cost-distance Voronoi `compute_civilisation`
        // runs, not a fixture invention.
        let territory = {
            let travel_cost = crate::build_travel_cost(&ws.field, gw, gh, sea, world);
            crate::assign_territory(&settlements, &travel_cost, gw, gh, world)
        };
        // GF-6: the rock view this world's column gives (`None` here: the
        // parity defaults build no column).
        let rock = RockView::for_world(&ws, &p).ok();
        RealWorld {
            rock,
            gw,
            gh,
            width_km,
            sea,
            world,
            wb: wb.classification,
            corridors,
            order,
            sites,
            territory,
            ways,
            resources,
            biome,
            faiths: fixture_faiths(8),
            civ,
            ws,
        }
    }

    /// [`build_real_world`], generated ONCE per test binary per `(gw, gh, seed)` and shared (Ruling KH item 3: ten tests
    /// asked for `(256, 192, 24601)` and each paid the whole terrain-plus-civilisation run, about a second apiece).
    ///
    /// Why sharing is safe: every caller only reads (`let r = real_world(..)`, never `mut`; the compiler rejects a
    /// move out of the shared reference), `build_real_world` is deterministic in its arguments, and nothing here is
    /// mutated after construction. A test that must change a world builds its own with [`build_real_world`].
    /// Never hold the map's lock while generating: tests of different worlds must stay parallel, so the lock only
    /// hands out the per-key `OnceLock`, and `get_or_init` makes concurrent askers for one key wait for one build.
    /// The world is leaked on purpose (`'static` for the process, a test binary): a handful of 256 x 192 worlds.
    fn real_world(gw: usize, gh: usize, seed: i32) -> &'static RealWorld {
        use std::sync::{Mutex, OnceLock};
        type Slot = std::sync::Arc<OnceLock<&'static RealWorld>>;
        static WORLDS: Mutex<Vec<((usize, usize, i32), Slot)>> = Mutex::new(Vec::new());
        let slot = {
            let mut all = WORLDS.lock().unwrap_or_else(|e| e.into_inner());
            match all.iter().find(|(k, _)| *k == (gw, gh, seed)) {
                Some((_, s)) => s.clone(),
                None => {
                    let s: Slot = Default::default();
                    all.push(((gw, gh, seed), s.clone()));
                    s
                }
            }
        };
        slot.get_or_init(|| Box::leak(Box::new(build_real_world(gw, gh, seed))))
    }

    /// The 15 real resource-potential rasters as (key, raster) pairs, in the shape
    /// `LandmarkInputs::resources` takes.
    fn real_resource_pairs(rp: &crate::ResourcePotentials) -> Vec<(&str, &[f32])> {
        vec![
            ("copper", rp.copper.as_slice()),
            ("tin", rp.tin.as_slice()),
            ("iron", rp.iron.as_slice()),
            ("gold", rp.gold.as_slice()),
            ("salt", rp.salt.as_slice()),
            ("timber", rp.timber.as_slice()),
            ("lead", rp.lead.as_slice()),
            ("silver", rp.silver.as_slice()),
            ("gems", rp.gems.as_slice()),
            ("clay", rp.clay.as_slice()),
            ("buildstone", rp.buildstone.as_slice()),
            ("flint", rp.flint.as_slice()),
            ("obsidian", rp.obsidian.as_slice()),
            ("sulfur", rp.sulfur.as_slice()),
            ("alum", rp.alum.as_slice()),
        ]
    }

    /// Wires a `RealWorld` into a `LandmarkInputs`, with `res` as the resource
    /// pairs. The real-world counterpart of `inputs`.
    fn real_inputs<'a>(
        r: &'a RealWorld,
        res: &'a [(&'a str, &'a [f32])],
    ) -> LandmarkInputs<'a> {
        let mut i =
            LandmarkInputs::new(&r.ws.field, r.gw, r.gh, r.sea, r.world, r.width_km);
        i.flow = Some(&r.ws.flow_discharge);
        i.channel = r.ws.channels.as_ref().map(|c| c.chan.as_slice());
        i.recv = r.ws.channels.as_ref().map(|c| c.recv.as_slice());
        i.order = Some(&r.order);
        i.water = Some(&r.wb);
        i.corridors = Some(&r.corridors);
        i.volcanism = Some(&r.ws.volcanic_field);
        // GF-6: rock formation reads the column's `s`; this world is
        // `WorldParams::defaults` (no column), so the view refuses and rock
        // formation reports `NoTerrain` here.
        i.rock = r.rock.as_ref();
        i.territory = Some(&r.territory);
        i.biome = Some(&r.biome);
        i.faiths = &r.faiths;
        i.temperature = Some(&r.ws.temperature);
        i.resources = res;
        i.settlements = &r.sites;
        i.ways = &r.ways;
        i
    }

    // -- the table ----------------------------------------------------------

    /// Protects: the kind table: 49 unique keys with labels, a `not_built` reason
    /// on exactly the unbuilt kinds, the per-family counts (15/8/6/6/8/6), the
    /// seven viewshed-reading kinds, which must also agree with `Needs::of`, the
    /// 31 buildable kinds (cave since GF-6), and `buildable` agreeing with a
    /// hand-listed set of detector keys (a literal `matches!` in this test, not
    /// a call into `detect`, so a new detector arm needs this list edited too).
    #[test]
    fn the_kind_table_matches_the_research_and_the_design() {
        let ks = kinds();
        assert_eq!(ks.len(), 49, "§29 lists 49 types");
        let mut seen = std::collections::HashSet::new();
        for k in ks {
            assert!(seen.insert(k.key), "duplicate key {}", k.key);
            assert!(!k.label.is_empty());
            if k.buildable {
                assert!(k.not_built.is_empty(), "{} is built and needs no excuse", k.key);
            } else {
                assert!(!k.not_built.is_empty(), "{} must say why it is not built", k.key);
            }
        }
        // LANDMARK_UI_DESIGN.md §3: Physical 15, Transportation 8, Economic 6,
        // Military 6, Religious/Cultural 8, Historical 6.
        for (fam, want) in [
            (LandmarkFamily::Physical, 15),
            (LandmarkFamily::Transport, 8),
            (LandmarkFamily::Economic, 6),
            (LandmarkFamily::Military, 6),
            (LandmarkFamily::Cultural, 8),
            (LandmarkFamily::Historical, 6),
        ] {
            let n = ks.iter().filter(|k| k.family == fam).count();
            assert_eq!(n, want, "{:?} should have {} types", fam, want);
        }
        // The seven kinds whose pool function reads `Derived::vis`, by reading
        // every pool function (2026-09-24): `pool_military` (fort,
        // watchtower, fortified_pass, fortified_crossing), `pool_volcanic`,
        // `pool_border_marker`, and `pool_peak`'s land-in-view term (Ruling
        // AV), plus `sacred_mountain`, which reinterprets Peak's candidates and so reads the
        // same viewshed term (2026-11-12).
        let mut vs: Vec<&str> = ks.iter().filter(|k| k.needs_viewshed).map(|k| k.key).collect();
        vs.sort_unstable();
        assert_eq!(
            vs,
            vec![
                "border_marker",
                "fort",
                "fortified_crossing",
                "fortified_pass",
                "peak",
                "sacred_mountain",
                "temple",
                "tomb",
                "volcanic_feature",
                "watchtower",
            ],
            "the ten kinds whose scorer reads the viewshed (Temple's Precinct mode and Tomb since Ruling IW)"
        );
        // And the flag is the same answer `Needs::of` gives when it decides
        // whether to build the viewshed at all — a flag that drifts from the
        // field it describes is the defect this pin exists for.
        for k in ks.iter() {
            assert_eq!(
                Needs::of(k.key).viewshed,
                k.needs_viewshed,
                "{}: needs_viewshed disagrees with Needs::of",
                k.key
            );
        }
        let mut built: Vec<&str> = ks.iter().filter(|k| k.buildable).map(|k| k.key).collect();
        built.sort_unstable();
        assert_eq!(
            built,
            vec![
                "abandoned_settlement",
                "ancient_forest",
                "ancient_road",
                "battlefield",
                "battlefield_historic",
                "border_marker",
                "bridge_site",
                "caravan_station",
                "cave",
                "ceremonial_site",
                "cliff",
                "delta",
                "destroyed_fortress",
                "ford",
                "fort",
                "fortified_crossing",
                "fortified_pass",
                "glacial_feature",
                "gorge",
                "harbour",
                "historic_crossing",
                "lake",
                "market_site",
                "mine",
                "monument",
                "mountain_pass",
                "peak",
                "pilgrimage_site",
                "portage",
                "quarry",
                "resource_extraction_site",
                "ridge",
                "river_confluence",
                "river_crossing",
                "road_junction",
                "rock_formation",
                "ruin",
                "sacred_grove",
                "sacred_mountain",
                "saddle",
                "salt_works",
                "shrine",
                "spring",
                "temple",
                "tomb",
                "trade_depot",
                "volcanic_feature",
                "watchtower",
                "waterfall",
            ],
            "the forty-nine kinds, all of them, since Ruling IW built Temple, Tomb, Monument and Pilgrimage site"
        );
        // Every buildable key must have a detector, and no non-buildable key
        // may have one — otherwise the table and the pass disagree about what
        // is honest.
        for k in ks {
            assert_eq!(
                k.buildable,
                matches!(
                    k.key,
                    "waterfall"
                        | "spring"
                        | "cave"
                        | "river_confluence"
                        | "lake"
                        | "mountain_pass"
                        | "peak"
                        | "ridge"
                        | "cliff"
                        | "gorge"
                        | "rock_formation"
                        | "mine"
                        | "quarry"
                        | "resource_extraction_site"
                        | "harbour"
                        | "ford"
                        | "road_junction"
                        | "bridge_site"
                        | "market_site"
                        | "caravan_station"
                        | "trade_depot"
                        | "fort"
                        | "watchtower"
                        | "fortified_pass"
                        | "fortified_crossing"
                        | "volcanic_feature"
                        | "border_marker"
                        | "battlefield"
                        | "portage"
                        | "abandoned_settlement"
                        | "ancient_road"
                        | "delta"
                        | "ancient_forest"
                        | "salt_works"
                        | "glacial_feature"
                        | "battlefield_historic"
                        | "ruin"
                        | "destroyed_fortress"
                        | "historic_crossing"
                        | "shrine"
                        | "sacred_grove"
                        | "sacred_mountain"
                        | "ceremonial_site"
                        | "saddle"
                        | "river_crossing"
                        | "temple"
                        | "tomb"
                        | "monument"
                        | "pilgrimage_site"
                ),
                "{} disagrees with `detect`",
                k.key
            );
        }
    }

    /// Protects: the default settings arm exactly the buildable kinds at their default caps,
    /// with crowding 1.0 and a 34 km regional radius.
    #[test]
    fn default_settings_arm_exactly_the_buildable_kinds() {
        let s = LandmarkSettings::default();
        for k in kinds() {
            assert_eq!(s.is_armed(k.key), k.buildable, "{}", k.key);
            assert_eq!(s.cap(k.key), k.default_cap, "{}", k.key);
        }
        assert_eq!(s.crowding, 1.0);
        assert_eq!(s.class_radius_km, DEFAULT_CLASS_RADIUS_KM);
        // The design's own artboards draw 34 km for a regional landmark.
        assert_eq!(s.radius_km(LandmarkClass::Regional), 34.0);
    }

    /// Protects: an unknown key reads as cap 0, disarmed and no spec, never a panic.
    #[test]
    fn an_unknown_key_falls_back_rather_than_panicking() {
        let s = LandmarkSettings::default();
        assert_eq!(s.cap("no_such_kind"), 0);
        assert!(!s.is_armed("no_such_kind"));
        assert!(kind_spec("no_such_kind").is_none());
        assert!(kind_spec("waterfall").is_some());
    }

    // -- the analysis module ------------------------------------------------

    /// Protects: the separable min/max relief here agrees with `analysis::local_relief` to
    /// 1e-6, bounded and wrapped, at three radii.
    #[test]
    fn relief_agrees_with_the_analysis_module() {
        for world_wrap in [false, true] {
            let (gw, gh) = (48usize, 32usize);
            let f = test_field(gw, gh);
            for r in [2i64, 5, 9] {
                let (lo, hi) = sep_min_max(&f, gw, gh, r, world_wrap);
                let lr = analysis::local_relief(&f, gw, gh, r, world_wrap);
                for i in 0..f.len() {
                    let mine = hi[i] - lo[i];
                    assert!(
                        (mine - lr[i]).abs() < 1e-6,
                        "cell {} r {} wrap {}: {} vs {}",
                        i,
                        r,
                        world_wrap,
                        mine,
                        lr[i]
                    );
                }
            }
        }
    }

    // -- the funnel ---------------------------------------------------------

    /// Protects: every kind's funnel closes (candidates = rejects + placed); cap rejects only
    /// appear under `AtCap` at or above the cap; and the pass is not all-empty.
    #[test]
    fn funnel_arithmetic_closes_on_every_kind() {
        let w = world(256, 192, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![
            ("iron", w.iron.as_slice()),
            ("buildstone", w.stone.as_slice()),
            ("timber", w.timber.as_slice()),
        ];
        let inp = inputs(&w, &res);
        let r = generate(&inp, &LandmarkSettings::default(), 12345);
        assert_eq!(r.funnels.len(), kinds().len());
        for f in &r.funnels {
            // Printed rather than only asserted: `cargo test -- --nocapture`
            // then shows the whole funnel table, which is the one artefact a
            // reader can check this pass against by eye.
            if f.candidates > 0 || f.placed > 0 {
                println!(
                    "{:24} cand {:6} = con {:6} + sco {:6} + spa {:5} + cap {:5} + placed {:4}   cap {:4}  {}",
                    f.kind,
                    f.candidates,
                    f.rejected_constraint,
                    f.rejected_score,
                    f.rejected_spacing,
                    f.rejected_cap,
                    f.placed,
                    f.cap,
                    f.limit.as_str()
                );
            }
            assert!(
                f.closes(),
                "{}: {} != {} + {} + {} + {} + {}",
                f.kind,
                f.candidates,
                f.rejected_constraint,
                f.rejected_score,
                f.rejected_spacing,
                f.rejected_cap,
                f.placed
            );
            // **The fifth bucket must actually separate the two meanings.**
            // A kind that hit its cap and had survivors left over must report
            // them under `rejected_cap` and NOT under `rejected_score` -- the
            // whole reason the bucket exists is that "you asked for fewer" is
            // not "these were not good enough".
            if f.rejected_cap > 0 {
                assert_eq!(
                    f.limit,
                    LandmarkLimit::AtCap,
                    "{}: turned {} away on the cap but reports {}",
                    f.kind,
                    f.rejected_cap,
                    f.limit.as_str()
                );
                assert!(
                    f.placed >= f.cap,
                    "{}: cap-rejected {} while below its own cap ({} of {})",
                    f.kind,
                    f.rejected_cap,
                    f.placed,
                    f.cap
                );
            }
        }
        // The identity is only interesting if the funnels are not all empty.
        let total: usize = r.funnels.iter().map(|f| f.candidates).sum();
        assert!(total > 0, "no kind produced a single candidate");
    }

    /// Protects: a whole fixture world places over 100 landmarks of at least 10 kinds, each
    /// in bounds with unique ids, scores in 0..1 and a causal chain ending in its
    /// kind's label; only buildable kinds appear.
    #[test]
    fn a_real_world_places_landmarks_of_several_kinds() {
        let w = world(256, 192, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![
            ("iron", w.iron.as_slice()),
            ("buildstone", w.stone.as_slice()),
            ("timber", w.timber.as_slice()),
        ];
        let inp = inputs(&w, &res);
        let r = generate(&inp, &LandmarkSettings::default(), 7);
        // CLAUDE.md's standing rule: a pass that places nothing must fail a
        // test, not pass one.
        assert!(!r.landmarks.is_empty(), "the pass placed nothing at all");
        let kinds_placed: std::collections::BTreeSet<&str> =
            r.landmarks.iter().map(|l| l.kind.as_str()).collect();
        assert!(
            kinds_placed.len() >= 10,
            "only {:?} produced anything on a whole world",
            kinds_placed
        );
        assert!(r.landmarks.len() > 100, "only {} landmarks", r.landmarks.len());
        for l in &r.landmarks {
            assert!((0.0..=1.0).contains(&l.score), "{} score {}", l.kind, l.score);
            assert!(
                (0.0..=1.0).contains(&l.importance),
                "{} importance {}",
                l.kind,
                l.importance
            );
            assert!(l.x < w.gw && l.y < w.gh);
            assert!(l.id > 0);
            assert!(l.causal.len() >= 2, "{} has a bare causal chain", l.kind);
            let spec = kind_spec(&l.kind).expect("placed kind is in the table");
            assert_eq!(l.causal.last().map(String::as_str), Some(spec.label));
            assert!(spec.buildable, "{} is not supposed to be generated", l.kind);
        }
        let ids: std::collections::BTreeSet<u64> = r.landmarks.iter().map(|l| l.id).collect();
        assert_eq!(ids.len(), r.landmarks.len(), "ids are not unique");
        assert!(r.seconds >= 0.0);
    }

    /// The four kinds this file's hand-shaped fixture **cannot** reach, stated
    /// as a constant so no fifth can join them silently.
    ///
    /// All four want a trunk river, and `test_field` has none: measured on it,
    /// the largest channel anywhere carries 18.5x the channel-initiation
    /// threshold and the largest a routed way crosses carries 4.6x. Bridge
    /// site needs more than [`FORD_MAX_FLOW_MULT`] (8x) at a crossing and
    /// Trade depot needs [`DEPOT_NAVIGABLE_FLOW_MULT`] (20x) beside one, so
    /// neither can fire there. Portage (added 2026-10-17) needs a channel at
    /// Strahler order `river_class::NAVIGABLE_ORDER` (3), and its funnel on
    /// this fixture reports 0 candidates — no head of navigation, so no
    /// navigable cell at all. Its own hand-built two-basin fixture
    /// (`two_basins`) tests it instead. River crossing (added 2026-11-30) reads
    /// the same navigable gate, so it has nothing to cross here either; its own
    /// hand-built river (`m8_geo_tests.rs::river_world`) tests it.
    ///
    /// **Bending the fixture or the constants until they did would be
    /// backwards.** Both are verified instead where the shell will really run
    /// them, by
    /// `every_way_graph_kind_places_on_a_world_generate_terrain_really_made`,
    /// and that test asserts exactly this list — so a kind cannot be exempted
    /// here and left unverified there.
    const FIXTURE_HAS_NO_TRUNK_RIVER: [&str; 4] = ["bridge_site", "trade_depot", "portage", "river_crossing"];
    /// M8/M9 kinds the hand-shaped fixture cannot reach and a really generated world can, each
    /// asserted in `the_m8_and_m9_kinds_place_on_a_world_generate_terrain_really_made`: Delta (no
    /// low coastal plain at a large mouth), Ancient forest and Salt works (no biome raster), Glacial
    /// feature (needs the generated temperature and snowline), Historic crossing (a former way over a
    /// channel), and the Sacred grove that reads the forest; and Pilgrimage site (three towns of one
    /// faith within reach of a sacred place: the fixture's few settlements are spread over eight
    /// factions; covered by its own fixture and on the three real-world seeds in `raised_kinds_tests.rs`).
    const FIXTURE_CANNOT_SHAPE: [&str; 7] =
        ["delta", "ancient_forest", "salt_works", "glacial_feature", "historic_crossing", "sacred_grove", "pilgrimage_site"];

    /// Protects: **Every detector must be able to place something.** Run with cross-type
    /// competition off, because with it on a gorge and a waterfall at the same
    /// river crossing are one landmark by design and the second reports
    /// `spacing` — which is correct behaviour and would otherwise hide a
    /// detector that never fires at all.
    #[test]
    fn every_buildable_kind_can_actually_place_one() {
        // Protects: every buildable kind places at least one landmark on the fixture world (the
        // two in `FIXTURE_HAS_NO_TRUNK_RIVER` are covered on a real world instead).
        let w = world(256, 192, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![
            ("iron", w.iron.as_slice()),
            ("buildstone", w.stone.as_slice()),
            ("timber", w.timber.as_slice()),
        ];
        // Battlefield's only input, which nothing in the fixture can derive:
        // a battle has to be drawn. On the first town, which is land.
        // Fixture Field is still going at year 100; Old Field ended in year 50, so it is the
        // Historic battlefield (M9's present-year split).
        let battles = [
            battle_at(w.gw / 4, w.gh / 3, "Fixture Field"),
            // Held by the owner of its cell (Monument's input since Ruling IW, as `with_holder`
            // would read it from a recorded territory).
            BattleMark {
                x: (w.gw / 4 + 2) as f64,
                y: (w.gh / 3 + 2) as f64,
                name: "Old Field".into(),
                start_year: 40,
                end_year: Some(50),
                sides: vec![w.territory[(w.gh / 3 + 2) * w.gw + w.gw / 4 + 2], 99],
                held_by: Some(w.territory[(w.gh / 3 + 2) * w.gw + w.gw / 4 + 2]),
            },
        ];
        // Abandoned settlement's and Ancient road's only input, which the
        // fixture has no Timeline to derive: one former site three cells
        // (11.7 km) east of that town, outside the 5 km clearance, and one
        // former road beside it.
        let hist = LandmarkHistory {
            now_year: 100,
            settlements: vec![FormerSettlement {
                tid: 1,
                x: w.gw / 4 + 3,
                y: w.gh / 3,
                name: "Fixture Ghost".into(),
                last_year: 90,
                population: 500.0,
            }],
            ways: vec![FormerWay {
                way: straight((w.gw / 4 + 3, w.gh / 3 + 6), (w.gw / 4 + 12, w.gh / 3 + 6), crate::WayType::Road),
                last_year: 90,
            }],
            // Ruin's and Destroyed fortress's only input (the collapse flags, which the fixture has
            // no collapse run to derive): one unwalled and one walled ruin on land west of the escarpment.
            ruins: vec![
                RuinedSite {
                    site: FormerSettlement { tid: 2, x: w.gw / 4 + 8, y: w.gh / 3, name: "Fixture Hollow".into(), last_year: 80, population: 300.0 },
                    fortified: false,
                    still_live: false,
                },
                RuinedSite {
                    site: FormerSettlement { tid: 3, x: w.gw / 4 + 12, y: w.gh / 3 + 3, name: "Fixture Keep".into(), last_year: 80, population: 300.0 },
                    fortified: true,
                    still_live: false,
                },
            ],
        };
        // Cave's only input (GF-6), which the fixture has no rock column to
        // derive: limestone dissolving 5 m everywhere, no spring line. Spring
        // then scores on four terms with the contact zero everywhere.
        let karst = karst_fixture(w.gw, w.gh, |_| 5.0);
        let mut inp = inputs(&w, &res);
        inp.battles = &battles;
        inp.history = Some(&hist);
        inp.karst = Some(&karst);
        // The cultural kinds read each faction's faith over the fixture's territory raster.
        let faiths = fixture_faiths(8);
        inp.faiths = &faiths;
        // The raised kinds (Ruling IW) read the settlements as CivSites: each fixture settlement a
        // City of the faction whose territory it stands in, with the switch on.
        let civ: Vec<CivSite> = w
            .settlements
            .iter()
            .enumerate()
            .map(|(k, st)| CivSite {
                x: st.x,
                y: st.y,
                population: st.population,
                faction: w.territory[st.y * w.gw + st.x],
                kind: crate::SettlementKind::City,
                tid: k as u64 + 1,
                name: format!("Fixture {k}"),
                founded: None,
                belief_faith: None,
            })
            .collect();
        inp.civ_sites = &civ;
        inp.cultural_kinds = true;
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let r = generate(&inp, &s, 7);
        for k in kinds().iter().filter(|k| k.buildable) {
            if FIXTURE_HAS_NO_TRUNK_RIVER.contains(&k.key) || FIXTURE_CANNOT_SHAPE.contains(&k.key) {
                continue;
            }
            assert!(
                r.placed(k.key) > 0,
                "{} placed nothing: {:?}",
                k.key,
                r.funnel(k.key)
            );
        }
    }

    /// Protects: **The five kinds M8 closed, on a world nobody shaped for them.**
    ///
    /// `real_world` reproduces `compute_civilisation`'s own call sequence over
    /// `cartalith_engine::generate_terrain`'s output, so the way graph these
    /// read is the one the shell hands them — real settlement placement, real
    /// MST/Dijkstra routing, real busiest-first consolidation. A flag flipped
    /// to `buildable` on a kind that then places nothing is the failure this
    /// project keeps `UNWIRED_FUNCTIONS.md` for; this is what stops it.
    #[test]
    fn every_way_graph_kind_places_on_a_world_generate_terrain_really_made() {
        // Protects: the way-graph kinds place on a world `generate_terrain` really made, so a
        // flag flipped to buildable cannot ship a kind that places nothing.
        let r = real_world(256, 192, 24601);
        assert!(r.sites.len() >= 5, "only {} settlements placed", r.sites.len());
        assert!(r.ways.len() >= 5, "only {} ways routed", r.ways.len());
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let out = generate(&inp, &s, 7);
        for key in
            ["road_junction", "bridge_site", "market_site", "caravan_station", "trade_depot"]
        {
            let f = out.funnel(key).expect("every kind has a funnel");
            println!("{:18} placed {:3} of {:3}  {:?}", key, f.placed, f.cap, f);
            assert!(f.placed > 0, "{} placed nothing on a real world: {:?}", key, f);
        }
        // The exemption above may not hide a kind from this test.
        for key in FIXTURE_HAS_NO_TRUNK_RIVER {
            assert!(out.placed(key) > 0, "{} is exempted and unverified", key);
        }
        // Every placement is on a cell a way really runs through — the domain
        // all five share, and the one claim a rasterised road mask could not
        // have made.
        let g = WayGrid::build(&r.ways, r.gw, r.gh, r.world);
        for l in out.landmarks.iter().filter(|l| {
            matches!(
                l.kind.as_str(),
                "road_junction"
                    | "bridge_site"
                    | "market_site"
                    | "caravan_station"
                    | "trade_depot"
            )
        }) {
            assert!(
                g.ways_here[l.y * r.gw + l.x] > 0,
                "{} at ({}, {}) is not on the way network",
                l.kind,
                l.x,
                l.y
            );
        }
    }

    /// Protects: **The six kinds the viewshed closed, on a world nobody shaped for
    /// them** — the same bar
    /// `every_way_graph_kind_places_on_a_world_generate_terrain_really_made`
    /// set for the way graph, and for the same reason: a flag flipped to
    /// `buildable` on a kind that then places nothing is the failure
    /// `UNWIRED_FUNCTIONS.md` exists for. Border marker joined the other
    /// five once `real_world`'s own settlements carried real factions
    /// (`RealWorld::territory`, `assign_territory` over the six
    /// `place_settlements_with_water_edge_snap` really assigns) — it is
    /// checked for "placed something real" here alongside the other five,
    /// but not folded into the fort/watchtower geometry re-open below: its
    /// domain is a territory boundary, not commanding ground, and has no
    /// TPI floor, gradient ceiling or settlement-reach test to re-check.
    ///
    /// It asserts more than "something appeared". Every placement is re-opened
    /// against the field that put it there: it must really be seen from
    /// somewhere, really stand above its surroundings, and really be on the
    /// side of [`FORT_SETTLEMENT_REACH_KM`] its own kind claims.
    #[test]
    fn every_viewshed_kind_places_on_a_world_generate_terrain_really_made() {
        // Protects: the viewshed kinds place on a real world, and each placement re-opens against
        // the field that put it there (seen, above its surroundings, on the right side
        // of the settlement reach).
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let out = generate(&inp, &s, 7);
        for key in [
            "fort",
            "watchtower",
            "fortified_pass",
            "fortified_crossing",
            "volcanic_feature",
            "border_marker",
        ] {
            let f = out.funnel(key).expect("every kind has a funnel");
            println!("{:20} placed {:3} of {:3}  {:?}", key, f.placed, f.cap, f);
            assert!(f.placed > 0, "{} placed nothing on a real world: {:?}", key, f);
        }
        // Border marker's own re-open: every placement really sits where two
        // different, really-claimed factions meet.
        for l in out.landmarks.iter().filter(|l| l.kind == "border_marker") {
            let i = l.y * r.gw + l.x;
            let owner = r.territory[i];
            assert!(owner > 0, "border marker at ({}, {}) sits on unowned ground", l.x, l.y);
            let has_rival = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let (xx, yy) = (l.x as i64 + dx, l.y as i64 + dy);
                if xx < 0 || yy < 0 || xx >= r.gw as i64 || yy >= r.gh as i64 {
                    return false;
                }
                let j = yy as usize * r.gw + xx as usize;
                r.territory[j] > 0 && r.territory[j] != owner
            });
            assert!(
                has_rival,
                "border marker at ({}, {}) has no differently-owned neighbour",
                l.x,
                l.y
            );
        }
        // Re-open every placement against the fields, not against the funnel.
        let need = ["fort", "watchtower", "fortified_pass", "fortified_crossing"]
            .iter()
            .fold(Needs::default(), |a, k| a.merge(Needs::of(k)));
        let ctx = Ctx::build(&inp, need);
        let military = ["fort", "watchtower", "fortified_pass", "fortified_crossing"];
        let mut checked = 0usize;
        for l in out.landmarks.iter().filter(|l| military.contains(&l.kind.as_str())) {
            let i = l.y * r.gw + l.x;
            checked += 1;
            assert!(
                ctx.d.vis(i) > 0.0,
                "{} at ({}, {}) is visible from nowhere — the gate did not fire",
                l.kind,
                l.x,
                l.y
            );
            // Literals, not the constants: `x >= GARRISON_MIN_TPI_M` is true
            // for every value of `GARRISON_MIN_TPI_M` and would survive any
            // re-pointing of it. These are the numbers as they stand
            // (`GARRISON_MIN_TPI_M` 60 m, `GARRISON_MAX_GRADIENT` 0.12), and a
            // change to either is meant to bring this test down with it.
            assert!(
                inp.dh_m(ctx.d.tpi_broad(i) as f64) >= 60.0,
                "{} at ({}, {}) does not command its surroundings",
                l.kind,
                l.x,
                l.y
            );
            assert!(ctx.gradient(i) <= 0.12, "{} is on a face", l.kind);
            let km = ctx.nearest_settlement_km(l.x, l.y);
            // 35.0 is `FORT_SETTLEMENT_REACH_KM`, written out for the reason
            // above — and read from both sides, which is what makes the two
            // kinds a partition rather than two models.
            if l.kind == "fort" {
                assert!(km <= 35.0, "a fort {} from any town", fmt_km(km));
            }
            if l.kind == "watchtower" {
                assert!(km > 35.0, "a watchtower {} from a town", fmt_km(km));
            }
        }
        assert!(checked >= 4, "only {} military placements to check", checked);
    }

    /// Protects: **The viewshed is load-bearing, and this is how that is known.**
    ///
    /// Take the same real world and remove every observer — no settlements, no
    /// ways. The terrain (and, for Border marker, the territory raster) is
    /// untouched — every hilltop is still a hilltop and every faction still
    /// holds the same ground — and all six kinds must report `NoTerrain` and
    /// place nothing. A detector that had quietly stopped reading
    /// `Derived::vis` would still place here.
    #[test]
    fn with_no_observers_anywhere_no_viewshed_kind_places_anything() {
        // Protects: with no observers the six viewshed kinds report `NoTerrain` and place nothing,
        // so the detectors really read the visibility field.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let mut inp = real_inputs(&r, &pairs);
        inp.settlements = &[];
        inp.ways = &[];
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let out = generate(&inp, &s, 7);
        for key in [
            "fort",
            "watchtower",
            "fortified_pass",
            "fortified_crossing",
            "volcanic_feature",
            "border_marker",
        ] {
            let f = out.funnel(key).expect("every kind has a funnel");
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{}: {:?}", key, f);
            assert_eq!(f.placed, 0, "{} placed with nothing able to see it", key);
        }
        // The control: Peak reads the viewshed but is not gated on it (Ruling
        // AV: the land-in-view term is left out when there is no field), so
        // it still places — this is the viewshed going away and not the world.
        assert!(out.placed("peak") > 0, "peak needs no observer and must still place");
    }

    /// Protects: **[`GARRISON_MAX_GRADIENT`] is load-bearing**, and — like the volcanic
    /// floor — no real world here reaches it: a local maximum of the broad TPI
    /// is nearly always a hilltop, where the central differences cancel and
    /// the gradient is ~0. Mutating the constant to `9.0` changed nothing on
    /// either the fixture world or a `generate_terrain` one, which is what
    /// sent this fixture looking for the shape that does reach it.
    ///
    /// That shape is an **escarpment crest**, not a spire: a symmetric summit
    /// has no gradient at its own apex, so only an asymmetric high point can
    /// be both the most commanding ground around and unbuildable. Plateau at
    /// 0.80 west of `x = 31`, plain at 0.50 east of it, and the last high
    /// column is the TPI maximum — gradient 0.33 against a limit of 0.12.
    ///
    /// **The control is a cone and not a Gaussian, and that is not a detail.**
    /// The first draft used a Gaussian hill and it placed nothing: a convex
    /// flank hides its own summit from a low observer (the angle to the
    /// hillside at 15 km beat the angle to the top at 22 km, once the
    /// curvature drop was taken off both), so the "control" was invisible and
    /// the viewshed gate — correctly — refused it. A cone's angle rises
    /// monotonically toward its apex, which is the shape a false-crest test
    /// does not want.
    #[test]
    fn commanding_ground_you_cannot_build_on_is_refused() {
        // Protects: `GARRISON_MAX_GRADIENT` is load-bearing: the most commanding cell on an
        // escarpment crest is refused for being too steep to build on.
        let (gw, gh) = (64usize, 64usize);
        let mut f = vec![0.50f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                if x <= 31 {
                    f[y * gw + x] = 0.80;
                } else {
                    // A cone of radius 6 cells and 0.12 units (~830 m),
                    // clear of the escarpment's own 8-cell blur window.
                    let d = (((x as f64 - 48.0).powi(2) + (y as f64 - 48.0).powi(2)).sqrt()
                        / 6.0)
                        .min(1.0);
                    f[y * gw + x] = (0.50 + 0.12 * (1.0 - d)) as f32;
                }
            }
        }
        // One town for each feature, both inside `FORT_SETTLEMENT_REACH_KM`
        // (3.125 km cells: 9 cells to the crest, 8 to the cone's apex).
        let sites = [
            LandmarkSite { x: 40, y: 32, population: 9_000.0 },
            LandmarkSite { x: 56, y: 48, population: 9_000.0 },
        ];
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 200.0);
        inp.peak_m = PEAK_M;
        inp.settlements = &sites;
        let mut set = LandmarkSettings::default();
        for k in kinds() {
            set.set_armed(k.key, k.key == "fort");
        }
        let out = generate(&inp, &set, 5);
        let fun = out.funnel("fort").expect("a funnel");
        let ctx = Ctx::build(&inp, Needs::of("fort"));
        // The fixture really does present the crest to the detector: in the
        // domain, in sight, commanding — and unbuildable. Without these four
        // the rejection below could be some other cell entirely.
        let crest = 32 * gw + 31;
        assert!(ctx.d.tpi_broad(crest) >= ctx.d.tpi_hi[crest], "the crest is not in the domain");
        assert!(ctx.d.vis(crest) > 0.0, "the crest is not in sight of the town");
        assert!(inp.dh_m(ctx.d.tpi_broad(crest) as f64) >= 60.0, "the crest does not command");
        assert!(ctx.gradient(crest) > 0.12, "the crest is not steep");
        assert!(
            ctx.nearest_settlement_km(31, 32) <= 35.0,
            "the crest is out of the fort's reach and would be a watchtower"
        );
        assert!(fun.placed > 0, "the cone must still be a fort site: {:?}", fun);
        for l in &out.landmarks {
            let i = l.y * gw + l.x;
            // 0.12 is `GARRISON_MAX_GRADIENT`, written out so re-pointing the
            // constant brings this down rather than following it.
            assert!(
                ctx.gradient(i) <= 0.12,
                "a fort at ({}, {}) on ground of {:.3}",
                l.x,
                l.y,
                ctx.gradient(i)
            );
        }
    }

    /// Protects: **The field these kinds read is the curved one.** A flat plain, one
    /// settlement, nothing in the way: visibility still stops, because a 2 m
    /// eye and a 10 m target part company at about 17.5 km. Both cells tested
    /// are inside the 40 km radius, so a zero here is the curvature term and
    /// not the cap — mutate [`VIEW_EARTH_RADIUS_M`] to `0.0` and the far one
    /// lights up.
    #[test]
    fn the_visibility_field_these_kinds_read_carries_the_curve() {
        // Protects: the visibility field includes earth curvature: a far cell inside the radius is
        // not seen, and `VIEW_EARTH_RADIUS_M` mutated to 0 would show it.
        let (gw, gh) = (64usize, 64usize);
        let f = vec![0.60f32; gw * gh];
        let site = [LandmarkSite { x: 10, y: 32, population: 9_000.0 }];
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 200.0);
        inp.peak_m = PEAK_M;
        inp.settlements = &site;
        let ctx = Ctx::build(&inp, Needs::of("fort"));
        // 3.125 km cells: 4 cells is 12.5 km, 10 cells is 31.2 km, and the
        // radius in force is 13 cells (40.6 km).
        assert_eq!(ctx.d.r_view, 13);
        assert!(ctx.d.vis(32 * gw + 14) > 0.0, "12.5 km of flat ground is inside any horizon");
        assert_eq!(ctx.d.vis(32 * gw + 20), 0.0, "31 km of flat ground is over the horizon");
    }

    /// Protects: **Ruling AV: a peak scores the land it overlooks.** Two identical
    /// Gaussian summits on a plain, 64 cells (128 km) apart, each with one
    /// town 18 cells (36 km) out on the same row — inside the 20-cell horizon
    /// — on its outer side. Between B and its town, 3-4 cells from the town
    /// and 14-15 from B (just outside B's 13-cell broad window, so B's
    /// prominence, elevation and TPI are A's exactly), stands a 0.08-unit
    /// wall. The sight line from B's town clears the wall by nowhere near
    /// enough, so B overlooks nothing and A overlooks its town.
    ///
    /// Terrain alone ties the two exactly; the land-in-view term is the only
    /// thing that can separate them. The wall is no candidate (B's cone is
    /// inside its window and higher), so the pool is A and B alone, and each
    /// tied terrain term normalises to `norm_term`'s constant `0.5`. Scores
    /// are therefore literals: A is `0.8·0.5 + 0.20·1 = 0.60`, B is
    /// `0.8·0.5 + 0.20·0 = 0.40`. The control removes both towns: no
    /// observer, no field, the term is omitted, and both are `0.50`.
    #[test]
    fn a_peak_that_overlooks_more_land_outranks_an_equal_one_that_overlooks_less() {
        // Protects: Ruling AV: of two otherwise identical peaks, the one that overlooks a town
        // scores 0.60 against 0.40, and with no observers both score 0.50.
        let (gw, gh) = (128usize, 64usize);
        let mut f = vec![0.50f32; gw * gh];
        let (a, b) = ((32usize, 32usize), (96usize, 32usize));
        for (cx, cy) in [a, b] {
            for y in 0..gh {
                for x in 0..gw {
                    let d2 = ((x as f64 - cx as f64).powi(2) + (y as f64 - cy as f64).powi(2)) / 8.0;
                    let v = (0.50 + 0.20 * (-d2).exp()) as f32;
                    if v > f[y * gw + x] {
                        f[y * gw + x] = v;
                    }
                }
            }
        }
        for y in 26..=38 {
            for x in 110..=111 {
                f[y * gw + x] = 0.58;
            }
        }
        let towns = [
            LandmarkSite { x: 14, y: 32, population: 9_000.0 },
            LandmarkSite { x: 114, y: 32, population: 9_000.0 },
        ];
        // 256 km over 128 cells: 2 km cells, a 13-cell broad window and a
        // 20-cell (40 km) horizon.
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 256.0);
        inp.peak_m = PEAK_M;
        inp.settlements = &towns;

        // The fixture presents what it claims to the detector.
        let ctx = Ctx::build(&inp, Needs::of("peak"));
        assert_eq!((ctx.d.r_broad, ctx.d.r_view), (13, 20));
        let (ia, ib) = (a.1 * gw + a.0, b.1 * gw + b.0);
        assert_eq!(ctx.d.vis(ia), 1.0, "A is in sight of its town");
        assert_eq!(ctx.d.vis(ib), 0.0, "the wall hides B from its town");
        assert_eq!(ctx.d.tpi_broad(ia), ctx.d.tpi_broad(ib), "B's window must not reach the wall");
        assert_eq!(ctx.d.hmin[ia], ctx.d.hmin[ib]);

        let score = |out: &LandmarkResult, (x, y): (usize, usize)| {
            out.landmarks
                .iter()
                .find(|l| l.kind == "peak" && (l.x, l.y) == (x, y))
                .unwrap_or_else(|| panic!("no peak at ({x}, {y})"))
                .score
        };
        let out = generate(&inp, &only_peaks(64), 3);
        assert_eq!(out.funnel("peak").unwrap().placed, 2, "the pool is the two summits");
        assert!((score(&out, a) - 0.60).abs() < 1e-9, "A: {}", score(&out, a));
        assert!((score(&out, b) - 0.40).abs() < 1e-9, "B: {}", score(&out, b));
        let chain = &out.landmarks.iter().find(|l| l.kind == "peak" && (l.x, l.y) == a).unwrap().causal;
        assert!(
            chain.iter().any(|c| c == "overlooks settlements and roads within 40 km, at observer weight 1.0"),
            "{chain:?}"
        );

        // Control: no observer anywhere, the term is omitted, and terrain alone ties them.
        inp.settlements = &[];
        let bare = generate(&inp, &only_peaks(64), 3);
        assert!((score(&bare, a) - 0.50).abs() < 1e-9, "A bare: {}", score(&bare, a));
        assert!((score(&bare, b) - 0.50).abs() < 1e-9, "B bare: {}", score(&bare, b));
    }

    /// Protects: **The load-bearing test for `border_marker`.** A flat, fully visible
    /// world split down the middle into two factions' territory — faction 1
    /// west of `x = 32`, faction 2 east of it — with one observing settlement
    /// on each side of the line. If the detector is marking a real boundary
    /// rather than scattering, every placement must sit exactly on the seam
    /// (`x == 31` or `x == 32`, the two columns 4-connected across it) and
    /// must be a real cell of the territory raster where the two owners meet.
    #[test]
    fn border_marker_places_on_a_real_faction_boundary_and_nowhere_else() {
        // Protects: border markers sit only on the seam between two factions' territory, on
        // owned ground with a rival-owned neighbour.
        let (gw, gh) = (64usize, 64usize);
        let f = vec![0.60f32; gw * gh];
        let mut territory = vec![0i32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                territory[y * gw + x] = if x < 32 { 1 } else { 2 };
            }
        }
        let sites = [
            LandmarkSite { x: 31, y: 32, population: 9_000.0 },
            LandmarkSite { x: 32, y: 32, population: 9_000.0 },
        ];
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 200.0);
        inp.peak_m = PEAK_M;
        inp.settlements = &sites;
        inp.territory = Some(&territory);
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == "border_marker");
        }
        let out = generate(&inp, &s, 1);
        let fun = out.funnel("border_marker").expect("a funnel");
        assert!(fun.placed > 0, "no border marker placed on a real boundary: {:?}", fun);
        let placed: Vec<_> = out.landmarks.iter().filter(|l| l.kind == "border_marker").collect();
        assert_eq!(placed.len(), fun.placed, "funnel and landmark list disagree");
        for l in &placed {
            assert!(
                l.x == 31 || l.x == 32,
                "border marker at ({}, {}) is not on the seam between the two factions",
                l.x,
                l.y
            );
            let i = l.y * gw + l.x;
            let owner = territory[i];
            assert!(owner > 0, "border marker at ({}, {}) sits on unowned ground", l.x, l.y);
            let other_x = if l.x == 31 { 32 } else { 31 };
            let rival = territory[l.y * gw + other_x];
            assert!(
                rival > 0 && rival != owner,
                "border marker at ({}, {}) has no rival-owned neighbour (owner {}, neighbour {})",
                l.x,
                l.y,
                owner,
                rival
            );
        }
    }

    /// Protects: **The other half of the same decision, proven rather than asserted in
    /// prose.** Same seam, but the east side is unowned (`0`, `assign_territory`'s
    /// own sentinel for water or unreachable ground) rather than a second
    /// faction's. A marker needs a second polity to mark a line *against* —
    /// the edge of the only claimed territory on the map is a frontier, and
    /// this pass must refuse to invent a border there.
    #[test]
    fn border_marker_refuses_the_edge_of_unclaimed_ground() {
        // Protects: the edge of claimed ground against unowned ground (0) is a frontier, not a
        // border: no marker is placed.
        let (gw, gh) = (64usize, 64usize);
        let f = vec![0.60f32; gw * gh];
        let mut territory = vec![0i32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                territory[y * gw + x] = if x < 32 { 1 } else { 0 };
            }
        }
        let sites = [
            LandmarkSite { x: 31, y: 32, population: 9_000.0 },
            LandmarkSite { x: 32, y: 32, population: 9_000.0 },
        ];
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 200.0);
        inp.peak_m = PEAK_M;
        inp.settlements = &sites;
        inp.territory = Some(&territory);
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == "border_marker");
        }
        let out = generate(&inp, &s, 1);
        assert_eq!(out.placed("border_marker"), 0, "a frontier against unclaimed ground is not a border");
    }

    /// Protects: **The viewshed half of §9.3's gate, load-bearing here too.** Same
    /// faction seam as the placing test, no settlements and no ways at all —
    /// `Derived::vis` never gets built, and the honest answer is `NoTerrain`,
    /// not a marker placed on a boundary nobody can see.
    #[test]
    fn border_marker_needs_a_viewshed_same_as_the_other_five() {
        // Protects: with no observers a border marker reports `NoTerrain` rather than marking a
        // boundary nobody can see.
        let (gw, gh) = (64usize, 64usize);
        let f = vec![0.60f32; gw * gh];
        let mut territory = vec![0i32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                territory[y * gw + x] = if x < 32 { 1 } else { 2 };
            }
        }
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, 200.0);
        inp.peak_m = PEAK_M;
        inp.territory = Some(&territory);
        let s = LandmarkSettings::default();
        let out = generate(&inp, &s, 1);
        assert_eq!(out.funnel("border_marker").unwrap().limit, LandmarkLimit::NoTerrain);
        assert_eq!(out.placed("border_marker"), 0);
    }

    /// Protects: **[`VOLCANIC_MIN_ACTIVITY`] is load-bearing**, and a real world could
    /// not show it: every vent `generate_terrain` produced is well above the
    /// floor, so the funnel there reports zero constraint rejections and the
    /// constant is never exercised. This is the fixture shaped to reach the
    /// code — one vent, twice, once either side of the line.
    ///
    /// The assertion is against a **literal** `0.30`/`0.50` rather than
    /// against the constant, so re-pointing the constant cannot make the test
    /// agree with itself.
    #[test]
    fn the_volcanic_activity_floor_is_load_bearing() {
        // Protects: `VOLCANIC_MIN_ACTIVITY` is load-bearing: a 0.50 vent places, a 0.30 vent is
        // rejected by the constraint (not absent from the domain). The literals, not the
        // constant, are asserted so the test cannot agree with itself.
        let (gw, gh) = (64usize, 64usize);
        let field = flat(gw, gh);
        let site = [LandmarkSite { x: 10, y: 32, population: 5_000.0 }];
        let run = |peak: f32| -> LandmarkFunnel {
            let mut vol = vec![0f32; gw * gh];
            for y in 0..gh {
                for x in 0..gw {
                    let d2 = (x as f64 - 40.0).powi(2) + (y as f64 - 32.0).powi(2);
                    vol[y * gw + x] = (peak as f64 * (-d2 / 18.0).exp()) as f32;
                }
            }
            let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, 200.0);
            inp.peak_m = PEAK_M;
            inp.volcanism = Some(&vol);
            inp.settlements = &site;
            let mut s = LandmarkSettings::default();
            for k in kinds() {
                s.set_armed(k.key, k.key == "volcanic_feature");
            }
            generate(&inp, &s, 3).funnel("volcanic_feature").cloned().expect("a funnel")
        };
        let hot = run(0.50);
        assert_eq!(hot.placed, 1, "a vent at 0.50 is a volcanic feature: {:?}", hot);
        let cold = run(0.30);
        assert_eq!(cold.placed, 0, "a vent at 0.30 is below the floor: {:?}", cold);
        assert!(
            cold.rejected_constraint >= 1,
            "and it must be rejected by the constraint, not missing from the domain: {:?}",
            cold
        );
    }

    /// Protects (LC-32): a volcanic feature on the far half of a volcano over a planet's date line is named after it, with the lake in its crater on either
    /// side; where the far half was never stamped, or on a regional map, it has no volcano. MUTATIONS: `planet` as `None`; `over` as `false`;
    /// `xx.rem_euclid(gw)` as `xx.clamp(0, gw - 1)`.
    #[test]
    fn a_feature_on_the_far_half_of_a_volcano_is_named_after_it() {
        let (gw, gh) = (64usize, 64usize);
        let field = flat(gw, gh);
        let site = [LandmarkSite { x: 30, y: 32, population: 5_000.0 }];
        // A cone at the first column but one, its marks on both sides, or its far half all but gone; the strongest mark is on the far side.
        let e = cartalith_terrain::PlacedEdifice { rift_bearing: None, setting: cartalith_terrain::VolcanicSetting::Arc, cx: 1.0, cy: 32.0, r: 10.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Cinder), age: 0.01, years: None, crater: None };
        let marks = |whole: bool| -> Vec<f32> {
            (0..gw * gh)
                .map(|i| {
                    let (x, y) = ((i % gw) as f64, (i / gw) as f64);
                    let far = x > 32.0;
                    let t = (if far { x - 64.0 } else { x } - e.cx).hypot(y - e.cy) / e.r;
                    let v = (1.0 - t).max(0.0);
                    (if (x, y) == (62.0, 32.0) { 1.5 } else if far && !whole { v * 0.5 } else { v }) as f32
                })
                .collect()
        };
        let run = |world: bool, whole: bool, lake: Option<usize>| -> String {
            let vol = marks(whole);
            let mut water = vec![0u8; gw * gh];
            lake.into_iter().for_each(|x| water[32 * gw + x] = 2);
            let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, world, 200.0);
            (inp.peak_m, inp.volcanism, inp.settlements) = (PEAK_M, Some(vol.as_slice()), &site);
            let table = [e];
            (inp.volcanoes, inp.water) = (Some(table.as_slice()), Some(water.as_slice()));
            let mut s = LandmarkSettings::default();
            for k in kinds() {
                s.set_armed(k.key, k.key == "volcanic_feature");
            }
            let out = generate(&inp, &s, 3);
            let l = out.landmarks.iter().find(|l| l.kind == "volcanic_feature" && l.x > 32).expect("a vent on the far side");
            l.causal.iter().find(|f| f.starts_with("sub-kind:")).cloned().expect("a sub-kind fact")
        };
        let none = "sub-kind: — (no recorded edifice owns this cell)";
        assert!(run(true, true, None).starts_with("sub-kind: active cone"), "{}", run(true, true, None));
        assert!(run(true, true, Some(63)).starts_with("sub-kind: crater lake") && run(true, true, Some(2)).starts_with("sub-kind: crater lake"));
        assert_eq!((run(true, false, None).as_str(), run(false, true, None).as_str()), (none, none));
    }

    /// Protects: VA-7 (Ruling CW): a placed volcanic feature names its sub-kind from the
    /// volcano table, with the evidence (activity, kind, age), and dashes it
    /// with the reason when there is no table; a lake inside the crater rim
    /// makes it a crater lake.
    #[test]
    fn a_volcanic_feature_names_its_sub_kind_or_why_not() {
        // Protects: the sub-kind fact reaches the placed landmark's causal
        // chain for each case: no table (dashed with the reason), an active
        // cinder cone, an extinct shield (a lava field), and a crater lake.
        let (gw, gh) = (64usize, 64usize);
        let field = flat(gw, gh);
        let site = [LandmarkSite { x: 10, y: 32, population: 5_000.0 }];
        let mut vol = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let d2 = (x as f64 - 40.0).powi(2) + (y as f64 - 32.0).powi(2);
                vol[y * gw + x] = (0.6 * (-d2 / 18.0).exp()) as f32;
            }
        }
        let ed = |kind, age| cartalith_terrain::PlacedEdifice { rift_bearing: None, setting: cartalith_terrain::VolcanicSetting::Arc, cx: 40.0, cy: 32.0, r: 10.0, h: 0.2, kind: Some(kind), age, years: None, crater: None };
        let run = |table: Option<&[cartalith_terrain::PlacedEdifice]>, water: Option<&[u8]>| -> String {
            let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, 200.0);
            inp.peak_m = PEAK_M;
            inp.volcanism = Some(&vol);
            inp.settlements = &site;
            inp.volcanoes = table;
            inp.water = water;
            let mut s = LandmarkSettings::default();
            for k in kinds() {
                s.set_armed(k.key, k.key == "volcanic_feature");
            }
            let out = generate(&inp, &s, 3);
            let l = out.landmarks.iter().find(|l| l.kind == "volcanic_feature").expect("the vent places");
            l.causal.iter().find(|f| f.starts_with("sub-kind:")).cloned().expect("a sub-kind fact")
        };
        assert!(run(None, None).starts_with("sub-kind: — (this world has no volcano table"));
        let cone = [ed(cartalith_terrain::EdificeKind::Cinder, 0.01)];
        let f = run(Some(&cone), None);
        assert!(f.starts_with("sub-kind: active cone (an active cinder, 11 yr"), "{f}");
        let shield = [ed(cartalith_terrain::EdificeKind::Shield, 0.95)];
        assert!(run(Some(&shield), None).starts_with("sub-kind: lava field (an extinct shield, 1.7 Myr"), "{}", run(Some(&shield), None));
        let mut water = vec![0u8; gw * gh];
        water[32 * gw + 41] = 2;
        assert!(run(Some(&cone), Some(&water)).starts_with("sub-kind: crater lake"), "{}", run(Some(&cone), Some(&water)));
        // A lake outside the rim (r 10 x rim 0.38 = 3.8 cells) is not in the crater.
        let mut far = vec![0u8; gw * gh];
        far[32 * gw + 46] = 2;
        assert!(run(Some(&cone), Some(&far)).starts_with("sub-kind: active cone"));
        // A stratocone: a caldera without a VA-5 crater, a crater (active) or
        // a cone (extinct) with one (Ruling CX item 1 turned VA-5 on).
        let strato = |age, crater| [cartalith_terrain::PlacedEdifice { crater, ..ed(cartalith_terrain::EdificeKind::Strato, age) }];
        assert!(run(Some(&strato(0.01, None)), None).starts_with("sub-kind: active caldera"), "{}", run(Some(&strato(0.01, None)), None));
        assert!(run(Some(&strato(0.01, Some((0.02, 0.05)))), None).starts_with("sub-kind: active crater"), "{}", run(Some(&strato(0.01, Some((0.02, 0.05)))), None));
        assert!(run(Some(&strato(0.9, None)), None).starts_with("sub-kind: extinct caldera"));
        assert!(run(Some(&strato(0.9, Some((0.02, 0.05)))), None).starts_with("sub-kind: extinct cone"));
        // Ruling CX item 2: a row that carries its years is read under the
        // re-spread map -- the draw 0.3 is extinct (about 565 kyr), where the
        // same draw without years is dormant (about 447 yr, Ruling CW's map).
        let new_row = [cartalith_terrain::PlacedEdifice { years: Some(cartalith_terrain::volcano_attr::respread_age_years(0.3)), ..ed(cartalith_terrain::EdificeKind::Cinder, 0.3) }];
        assert!(run(Some(&new_row), None).starts_with("sub-kind: extinct cone (an extinct cinder, 565 kyr"), "{}", run(Some(&new_row), None));
        assert!(run(Some(&[ed(cartalith_terrain::EdificeKind::Cinder, 0.3)]), None).starts_with("sub-kind: dormant cone (a dormant cinder, 447 yr"), "{}", run(Some(&[ed(cartalith_terrain::EdificeKind::Cinder, 0.3)]), None));
    }

    /// Protects: the four military kinds **partition** one set of hilltops: no cell is
    /// claimed by two of them. Run with cross-type competition off, so it is
    /// the partition being tested and not the spacing rings.
    #[test]
    fn the_four_military_kinds_partition_one_set_of_hilltops() {
        // Protects: no cell is claimed by two of the four military kinds, no pass, ford or
        // bridge site shares a cell with one, and a fortified pass stands in the gap, not over it.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let out = generate(&inp, &s, 7);
        // Not the placements — the *candidates*, which is where a partition
        // either holds or does not. A placement set can be disjoint by luck.
        let need = ["fort", "watchtower", "fortified_pass", "fortified_crossing"]
            .iter()
            .fold(Needs::default(), |a, k| a.merge(Needs::of(k)));
        let ctx = Ctx::build(&inp, need);
        let mut seen: std::collections::BTreeMap<usize, &str> = Default::default();
        let mut total = 0usize;
        for (key, role) in [
            ("fort", Garrison::Fort),
            ("watchtower", Garrison::Watch),
            ("fortified_pass", Garrison::Pass),
            ("fortified_crossing", Garrison::Crossing),
        ] {
            let p = pool_military(&ctx, role).expect("every role has a pool on this world");
            println!("{:20} {:5} candidates", key, p.cands.len());
            assert!(!p.cands.is_empty(), "{} found no candidate at all", key);
            total += p.cands.len();
            for c in &p.cands {
                if let Some(other) = seen.insert(c.i, key) {
                    panic!("cell {} is both a {} and a {}", c.i, other, key);
                }
            }
        }
        assert_eq!(seen.len(), total, "a cell was counted twice");
        // And none of them is a mountain pass's own cell or a ford's. The four
        // reasons these kinds carried while unbuilt all turned on not putting
        // a second record on a cell that already has one.
        let military: std::collections::BTreeSet<(usize, usize)> = out
            .landmarks
            .iter()
            .filter(|l| {
                matches!(
                    l.kind.as_str(),
                    "fort" | "watchtower" | "fortified_pass" | "fortified_crossing"
                )
            })
            .map(|l| (l.x, l.y))
            .collect();
        for l in &out.landmarks {
            if matches!(l.kind.as_str(), "mountain_pass" | "ford" | "bridge_site")
                && military.contains(&(l.x, l.y))
            {
                panic!("a {} at ({}, {}) already carries a military landmark", l.kind, l.x, l.y);
            }
        }
        for l in out.landmarks.iter().filter(|l| l.kind == "fortified_pass") {
            let i = l.y * r.gw + l.x;
            assert!(
                (r.corridors[i] as f64) < 0.35,
                "a fortified pass is standing in the gap, not over it (0.35 is PASS_MIN_CORRIDOR)"
            );
        }
    }

    /// Protects: ford and Bridge site **partition** the channel cells a way crosses;
    /// they never both claim one. That is the whole content of
    /// [`FORD_MAX_FLOW_MULT`] being read from both sides. (River crossing picks
    /// one of these cells per river system and is kept off them by cross-type
    /// competition, which this test turns off.)
    #[test]
    fn a_way_crossing_a_channel_is_a_ford_or_a_bridge_and_never_both() {
        // Protects: Ford and Bridge site partition the crossed channel cells by
        // `FORD_MAX_FLOW_MULT`; no cell is both.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let out = generate(&inp, &s, 7);
        let cells = |k: &str| -> std::collections::BTreeSet<(usize, usize)> {
            out.landmarks.iter().filter(|l| l.kind == k).map(|l| (l.x, l.y)).collect()
        };
        let fords = cells("ford");
        let bridges = cells("bridge_site");
        assert!(!fords.is_empty() && !bridges.is_empty(), "one of the two never fired");
        assert!(
            fords.intersection(&bridges).next().is_none(),
            "a cell is both a Ford and a Bridge site: {:?}",
            fords.intersection(&bridges).collect::<Vec<_>>()
        );
        // And a Trade depot is never on a channel at all — it is the bank.
        let chan = r.ws.channels.as_ref().expect("a real world has channels");
        for (x, y) in cells("trade_depot") {
            assert_eq!(chan.chan[y * r.gw + x], 0, "a depot sits in the channel at ({x}, {y})");
        }
    }

    /// Protects: the honest-degradation contract, for the one input all five share: a
    /// caller that passes no ways gets `NoTerrain` and zero candidates from
    /// every one of them, not a fabricated placement off some other field.
    #[test]
    fn the_way_graph_kinds_degrade_when_no_ways_are_passed() {
        // Protects: with no ways, the five way-graph kinds report `NoTerrain` and zero candidates.
        let w = world(256, 192, 1000.0);
        let mut inp = inputs(&w, &[]);
        inp.ways = &[];
        let r = generate(&inp, &LandmarkSettings::default(), 11);
        for key in
            ["road_junction", "bridge_site", "market_site", "caravan_station", "trade_depot"]
        {
            let f = r.funnel(key).expect("every kind has a funnel");
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{}: {:?}", key, f);
            assert_eq!(f.candidates, 0, "{}: {:?}", key, f);
            assert_eq!(f.placed, 0, "{}: {:?}", key, f);
        }
        // The rest of the pass is unaffected — an absent way graph is not a
        // reason for the terrain kinds to stop.
        assert!(r.placed("waterfall") + r.placed("peak") > 0);
    }

    /// Protects: market site and Caravan station are the same measurement with opposite
    /// senses, so with settlements gone the first must not simply fall silent
    /// while the second fires **everywhere** on an infinite distance. Both
    /// refuse instead — `pool_trade_road`'s early return.
    #[test]
    fn a_trade_road_kind_refuses_rather_than_fabricating_without_settlements() {
        // Protects: with no settlements, Market site and Caravan station both refuse rather than
        // the station firing everywhere on an infinite distance.
        let w = world(256, 192, 1000.0);
        let mut inp = inputs(&w, &[]);
        inp.settlements = &[];
        let r = generate(&inp, &LandmarkSettings::default(), 11);
        for key in ["market_site", "caravan_station"] {
            let f = r.funnel(key).expect("every kind has a funnel");
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{}: {:?}", key, f);
            assert_eq!(f.candidates, 0, "{}: {:?}", key, f);
        }
        // Road junction needs no settlement and must be unaffected.
        assert!(r.placed("road_junction") > 0, "{:?}", r.funnel("road_junction"));
    }

    /// A straight way of a stated class through whole-cell coordinates, for
    /// the two geometry tests below. `civ_consolidate_and_smooth_ways` anchors
    /// a run's ends on `placement.x`/`.y` directly, so whole numbers are the
    /// real coordinate convention rather than a test shortcut.
    fn straight(
        (ax, ay): (usize, usize),
        (bx, by): (usize, usize),
        t: crate::WayType,
    ) -> crate::Way {
        crate::Way {
            tid: 0,
            pts: vec![(ax as f64, ay as f64), (bx as f64, by as f64)],
            brks: Vec::new(),
            km: 0.0,
            name: String::new(),
            way_type: t,
            a_idx: 0,
            b_idx: 1,
            hidden: false,
        }
    }

    /// 128 x 64 at 512 km — a 4 km cell, flat and entirely above sea, so the
    /// only thing under test is the way graph and the distance to the one
    /// settlement. Every terrain kind degrades to nothing here, which is the
    /// point.
    fn flat(gw: usize, gh: usize) -> Vec<f32> {
        vec![0.60f32; gw * gh]
    }

    /// Protects: **The 20 km band between [`MARKET_MAX_SETTLEMENT_KM`] and
    /// [`CARAVAN_MIN_SETTLEMENT_KM`] is empty on purpose**, and
    /// [`TRADE_MIN_WAY_RANK`] really is the line at `Road`. Four short ways at
    /// measured distances from one settlement, on a flat map where nothing
    /// else can fire:
    ///
    /// | way | distance | class | expected |
    /// |---|---|---|---|
    /// | A | 16-28 km | road | markets, no stations |
    /// | B | 44-56 km | road | **neither** — the empty band |
    /// | C | 84-96 km | road | stations, no markets |
    /// | D | 23-32 km | track | neither — a track carries no trade |
    #[test]
    fn a_market_sits_inside_a_settlements_reach_and_a_caravan_station_between_two() {
        // Protects: the 20 km band between the market and station distances is empty on purpose,
        // and `TRADE_MIN_WAY_RANK` excludes tracks.
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let sites = vec![LandmarkSite { x: 10, y: 32, population: 5_000.0 }];
        let ways = vec![
            straight((14, 32), (17, 32), crate::WayType::Road),
            straight((21, 32), (24, 32), crate::WayType::Road),
            straight((31, 32), (34, 32), crate::WayType::Road),
            straight((14, 36), (17, 36), crate::WayType::Track),
        ];
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.settlements = &sites;
        inp.ways = &ways;
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let r = generate(&inp, &s, 3);

        let at = |k: &str| -> Vec<(usize, usize)> {
            r.landmarks.iter().filter(|l| l.kind == k).map(|l| (l.x, l.y)).collect()
        };
        let markets = at("market_site");
        let stations = at("caravan_station");
        assert!(!markets.is_empty(), "no market on a road inside the catchment: {:?}", r.funnel("market_site"));
        assert!(!stations.is_empty(), "no station on the far road: {:?}", r.funnel("caravan_station"));
        for (x, y) in &markets {
            assert_eq!(*y, 32, "a market left way A for the track at y = 36");
            assert!((14..=17).contains(x), "a market at x = {} is outside way A", x);
        }
        for (x, y) in &stations {
            assert_eq!(*y, 32, "a station left way C for the track at y = 36");
            assert!((31..=34).contains(x), "a station at x = {} is outside way C", x);
        }
    }

    /// Protects: **A junction is where a branch leaves a trunk, and nowhere else.** One
    /// T on a flat map: 41 cells of trunk and 23 of branch, and exactly one
    /// cell carrying both. [`JUNCTION_MIN_WAYS`] at `1` would make every one
    /// of the 63 a junction; at `3` it would find none.
    #[test]
    fn a_road_junction_is_the_one_cell_two_ways_share() {
        // Protects: a junction is only the cell two ways share (`JUNCTION_MIN_WAYS` = 2), not
        // every road cell.
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let sites = vec![LandmarkSite { x: 10, y: 32, population: 5_000.0 }];
        let ways = vec![
            straight((20, 32), (60, 32), crate::WayType::Road),
            straight((40, 32), (40, 10), crate::WayType::Road),
        ];
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.settlements = &sites;
        inp.ways = &ways;
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let r = generate(&inp, &s, 3);
        let junctions: Vec<(usize, usize)> =
            r.landmarks.iter().filter(|l| l.kind == "road_junction").map(|l| (l.x, l.y)).collect();
        assert_eq!(
            junctions,
            vec![(40, 32)],
            "the T's own crossing is the only junction on this map: {:?}",
            r.funnel("road_junction")
        );
        // And the funnel must say the other 62 road cells were road, not
        // junction — the `1` mutant's tell.
        let f = r.funnel("road_junction").unwrap();
        assert!(f.rejected_constraint >= 60, "road cells not counted as road: {:?}", f);
    }

    /// Protects: the three flow lines the way-graph kinds draw on one channel, pinned
    /// against a hand-built hydrology so each is a number rather than a
    /// hope: **4x** the channel-initiation threshold is a Ford, **10x** is a
    /// Bridge site, and only **30x** — over
    /// [`DEPOT_NAVIGABLE_FLOW_MULT`]'s 20 — puts a Trade depot on the bank.
    #[test]
    fn ford_bridge_and_depot_split_one_road_by_how_much_water_it_meets() {
        // Protects: 4x the channel threshold is a Ford, 10x a Bridge site, and only 30x (over
        // `DEPOT_NAVIGABLE_FLOW_MULT`) a Trade depot.
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, width_km);
        let mut chan = vec![0u8; gw * gh];
        let mut flow = vec![0f32; gw * gh];
        // Three north-south channels, at 4x, 10x and 30x the threshold.
        for (x, mult) in [(40usize, 10.0f64), (60, 4.0), (80, 30.0)] {
            for y in 0..gh {
                chan[y * gw + x] = 1;
                flow[y * gw + x] = (thresh * mult) as f32;
            }
        }
        let sites = vec![LandmarkSite { x: 10, y: 32, population: 5_000.0 }];
        let ways = vec![
            straight((30, 32), (90, 32), crate::WayType::Road),
            // A track reaching the same navigable water. A bridge is still a
            // bridge on it — spanning the river is a physical fact — but no
            // depot, because [`TRADE_MIN_WAY_RANK`] says a track carries no
            // trade to tranship.
            straight((70, 40), (90, 40), crate::WayType::Track),
        ];
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.channel = Some(&chan);
        inp.flow = Some(&flow);
        inp.settlements = &sites;
        inp.ways = &ways;
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let r = generate(&inp, &s, 3);
        let at = |k: &str| -> Vec<(usize, usize)> {
            r.landmarks.iter().filter(|l| l.kind == k).map(|l| (l.x, l.y)).collect()
        };

        let fords = at("ford");
        assert!(!fords.is_empty(), "the 4x channel produced no ford: {:?}", r.funnel("ford"));
        for (x, _) in &fords {
            assert_eq!(*x, 60, "a ford on a channel too big to wade");
        }

        let mut bridges = at("bridge_site");
        bridges.sort_unstable();
        assert_eq!(
            bridges,
            vec![(40, 32), (80, 32), (80, 40)],
            "one bridge per unwadeable crossing, on the track as well as the road"
        );

        let depots = at("trade_depot");
        assert!(!depots.is_empty(), "no depot beside the 30x channel: {:?}", r.funnel("trade_depot"));
        for (x, y) in &depots {
            assert_eq!(*y, 32, "a depot on the track at y = 40 — a track carries no trade");
            assert!(
                *x == 79 || *x == 81,
                "a depot at x = {} — only the 30x channel is navigable, and the bank is not the crossing",
                x
            );
        }
    }

    /// Protects: [`WayGrid`] counts **distinct polylines**, not stroke pixels — the
    /// claim `road_junction`'s old `not_built` reason made a condition of
    /// being built at all. Pinned on a way that doubles back through one cell:
    /// it must count once, and a second way through it must count twice.
    #[test]
    fn a_way_grid_counts_polylines_and_not_pixels() {
        // Protects: `WayGrid` counts distinct polylines through a cell, once each, even for a
        // way that doubles back through it.
        let way = |pts: Vec<(f64, f64)>, t: crate::WayType, hidden: bool| crate::Way {
            tid: 0,
            pts,
            brks: Vec::new(),
            km: 0.0,
            name: String::new(),
            way_type: t,
            a_idx: 0,
            b_idx: 1,
            hidden,
        };
        // One way that leaves cell (2,2), turns around and comes back.
        let doubling = way(
            vec![(2.5, 2.5), (6.5, 2.5), (2.5, 2.5)],
            crate::WayType::Track,
            false,
        );
        let g = WayGrid::build(std::slice::from_ref(&doubling), 8, 8, false);
        assert_eq!(g.ways_here[2 * 8 + 2], 1, "one polyline counted twice");
        assert_eq!(g.rank[2 * 8 + 2], 0, "a track is rank 0");
        // A second, busier way through the same cell counts separately and
        // raises the rank; a hidden third is not on the map and counts not at
        // all.
        let g = WayGrid::build(
            &[
                doubling.clone(),
                way(vec![(2.5, 0.5), (2.5, 6.5)], crate::WayType::Highway, false),
                way(vec![(2.5, 0.5), (2.5, 6.5)], crate::WayType::Highway, true),
            ],
            8,
            8,
            false,
        );
        assert_eq!(g.ways_here[2 * 8 + 2], 2, "two visible ways, and only two");
        assert_eq!(g.rank[2 * 8 + 2], 3, "the busiest way on the cell sets the rank");
    }

    /// Protects: **The whole justification for closing `rock_formation`'s `not_built`
    /// reason rather than just relaxing it**: uniformly strong rock is not a
    /// formation, only a strong patch standing out from its own
    /// neighbourhood is. Pinned directly, by mutation of the fixture rather
    /// than trusted from the doc comment: flatten the contrast and the kind
    /// must fall silent, restore it and it must fire again. Since GF-6 the
    /// strength is §2.3's `s` ([`RockView::strength`]).
    #[test]
    fn rock_formation_needs_contrast_not_just_high_strength() {
        // Protects: rock formation needs neighbour contrast: flatten it and the kind falls
        // silent, restore it and it fires again.
        let w = world(256, 192, 1000.0);
        // Off for the same reason `every_buildable_kind_can_actually_place_one`
        // turns it off: this fixture's outcrop sits on the same summit Peak
        // and Ridge also read, and cross-type competition would let whichever
        // of them is processed first claim the cell before Rock formation's
        // own turn — testing spacing order, not the contrast constraint.
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };

        // Uniformly granite: every land cell's strength ties with its
        // window's, and none of them contrast with it.
        let flat = rock_fixture(w.gw, w.gh, |_| true);
        let mut inp = inputs(&w, &[]);
        inp.rock = Some(&flat);
        let r = generate(&inp, &s, 5);
        assert_eq!(
            r.placed("rock_formation"),
            0,
            "uniformly hard ground placed a formation with no contrast to stand out from"
        );
        let f = r.funnel("rock_formation").unwrap();
        assert!(
            f.rejected_constraint > 0,
            "nothing even reached the contrast test: {:?}",
            f
        );

        // The fixture's own rock — one granite outcrop standing out from
        // a low background, over real topography — places at least one.
        let inp2 = inputs(&w, &[]);
        let r2 = generate(&inp2, &s, 5);
        assert!(
            r2.placed("rock_formation") > 0,
            "an outcrop with real contrast and real relief placed nothing: {:?}",
            r2.funnel("rock_formation")
        );
    }

    /// Protects: **The M8 residual's whole justification for `resource_extraction_site`
    /// being buildable at all**: it reads a disjoint resource set from Mine
    /// and Quarry, so it is a new kind rather than a second record on cells
    /// they already claim. Pinned directly rather than trusted from the doc
    /// comment.
    #[test]
    fn resource_extraction_site_reads_a_disjoint_resource_set_from_mine_and_quarry() {
        // Protects: Resource extraction site reads a resource set disjoint from Mine and Quarry,
        // so it adds records rather than doubling theirs.
        let w = world(256, 192, 1000.0);
        // Only what Mine and Quarry read — no timber, no sulfur, no alum.
        let mine_quarry_only: Vec<(&str, &[f32])> =
            vec![("iron", w.iron.as_slice()), ("buildstone", w.stone.as_slice())];
        let inp = inputs(&w, &mine_quarry_only);
        let r = generate(&inp, &LandmarkSettings::default(), 21);
        let f = r.funnel("resource_extraction_site").unwrap();
        assert_eq!(
            f.limit,
            LandmarkLimit::NoTerrain,
            "resource_extraction_site fired on Mine/Quarry's own resources: {:?}",
            f
        );
        assert_eq!(f.candidates, 0);
        assert_eq!(r.placed("resource_extraction_site"), 0);

        // The same world, with only its residual resource added, places one —
        // proof the kind is not simply dead code that happens to pass
        // `every_buildable_kind_can_actually_place_one` through some other
        // fixture field.
        let with_timber: Vec<(&str, &[f32])> = vec![("timber", w.timber.as_slice())];
        let inp2 = inputs(&w, &with_timber);
        let r2 = generate(&inp2, &LandmarkSettings::default(), 21);
        assert!(
            r2.placed("resource_extraction_site") > 0,
            "resource_extraction_site placed nothing off timber alone: {:?}",
            r2.funnel("resource_extraction_site")
        );
        // And it must not have borrowed a Mine/Quarry cell to do it — Mine and
        // Quarry see no resources of their own in `with_timber` and must stay
        // at zero.
        assert_eq!(r2.placed("mine"), 0);
        assert_eq!(r2.placed("quarry"), 0);
    }

    /// Protects: causal chains carry measured values: the first two waterfalls
    /// placed (cross-type competition off) do not share one canned chain, and the
    /// first one's chain has a measured drop in metres.
    #[test]
    fn causal_chains_carry_measured_values_not_a_fixed_string_per_kind() {
        let w = world(256, 192, 1000.0);
        let inp = inputs(&w, &[]);
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let r = generate(&inp, &s, 3);
        let falls: Vec<&Landmark> =
            r.landmarks.iter().filter(|l| l.kind == "waterfall").collect();
        assert!(falls.len() >= 2, "need two waterfalls to compare, got {}", falls.len());
        let a = &falls[0].causal;
        let b = &falls[1].causal;
        assert_ne!(a, b, "two waterfalls share one canned chain: {:?}", a);
        assert!(
            a.iter().any(|s| s.contains("drop") && s.contains(" m")),
            "no measured drop in {:?}",
            a
        );
    }

    // -- determinism (§27) --------------------------------------------------

    /// Protects: determinism: the landmark list, the funnels and the reject list are
    /// identical across two runs with the same seed.
    #[test]
    fn two_runs_of_the_same_world_are_identical() {
        let w = world(192, 144, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![("iron", w.iron.as_slice())];
        let inp = inputs(&w, &res);
        let s = LandmarkSettings::default();
        let a = generate(&inp, &s, 999);
        let b = generate(&inp, &s, 999);
        assert_eq!(a.landmarks, b.landmarks, "landmark list is not reproducible");
        assert_eq!(a.funnels, b.funnels, "funnels are not reproducible");
        assert_eq!(a.rejects, b.rejects, "the rejected-candidate list is not reproducible");
        assert!(!a.landmarks.is_empty());
    }

    /// Protects: section 27: a peak's seed does not move when only the peak cap
    /// changes (cap 4 against cap 8, same world and seed): every peak placed at
    /// cap 4 is found at the same cell at cap 8 with the same seed. Only the
    /// peak kind is checked.
    #[test]
    fn a_landmark_seed_survives_a_cap_change() {
        let w = world(192, 144, 1000.0);
        let inp = inputs(&w, &[]);
        let mut s = LandmarkSettings::default();
        s.set_cap("peak", 4);
        let a = generate(&inp, &s, 41);
        s.set_cap("peak", 8);
        let b = generate(&inp, &s, 41);
        let first: Vec<(usize, usize, u64)> = a
            .landmarks
            .iter()
            .filter(|l| l.kind == "peak")
            .map(|l| (l.x, l.y, l.seed))
            .collect();
        assert!(!first.is_empty());
        for (x, y, seed) in first {
            let same = b
                .landmarks
                .iter()
                .find(|l| l.kind == "peak" && l.x == x && l.y == y)
                .expect("a peak placed at cap 4 is still placed at cap 8");
            assert_eq!(same.seed, seed, "§27's seed moved when only the cap did");
        }
    }

    /// Protects: [`LandmarkLimit::as_str`] and [`LandmarkLimit::from_key`] are one wire
    /// format read in both directions, and this is what keeps them one.
    ///
    /// The `match` below is exhaustive over the enum, so an eighth variant
    /// does not compile until it has a token here; the length assertion is a
    /// **literal**, so adding it to [`LandmarkLimit::all`] then fails until
    /// the count is moved with it. [`LandmarkLimit::all`]'s own doc says what
    /// this pair does and does not close.
    #[test]
    fn every_limit_token_round_trips() {
        // Protects: every `LandmarkLimit` token round-trips through `as_str` and `from_key`, and
        // the variant count is a literal so a new variant must be added here.
        assert_eq!(LandmarkLimit::all().len(), 7);
        let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for l in LandmarkLimit::all() {
            let token = match l {
                LandmarkLimit::AtCap => "at_cap",
                LandmarkLimit::Spacing => "spacing",
                LandmarkLimit::NoTerrain => "no_terrain",
                LandmarkLimit::Candidates => "candidates",
                LandmarkLimit::Disarmed => "disarmed",
                LandmarkLimit::NotBuildable => "not_buildable",
                LandmarkLimit::Unrecorded => "unrecorded",
            };
            assert_eq!(l.as_str(), token, "{l:?}");
            assert_eq!(LandmarkLimit::from_key(token), Some(l), "{l:?}");
            assert!(seen.insert(token), "two variants share the token {token}");
        }
        assert_eq!(LandmarkLimit::from_key("no_such_limit"), None);
    }

    /// Protects: `Unrecorded` is the archive reader's answer, never the generator's:
    /// a pass that ran must always give a measured reason.
    #[test]
    fn generate_never_emits_unrecorded() {
        // Protects: `Unrecorded` is only the archive reader's answer; a pass that ran never emits it.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        // A run that places things, and a run that places nothing at all --
        // `all_skipped`'s path, which is the one that fills every funnel from
        // `skipped_limit` and so is the likeliest place for a wrong default.
        let mut off = LandmarkSettings::default();
        for k in kinds() {
            off.set_armed(k.key, false);
        }
        for (label, s) in [("default", LandmarkSettings::default()), ("all disarmed", off)] {
            let out = generate(&inp, &s, 7);
            for f in &out.funnels {
                assert_ne!(f.limit, LandmarkLimit::Unrecorded, "{label}: {}", f.kind);
            }
        }
    }

    /// Protects: [`seed_for`] is what `project_bridge.rs` rebuilds a loaded landmark's
    /// seed with, so it has to agree with the generator on every row -- and
    /// the step worth measuring is `feature == y * gw + x`, which is an
    /// assumption about every detector rather than about one function.
    #[test]
    fn seed_for_matches_every_seed_a_real_run_produced() {
        // Protects: `seed_for` reproduces every seed a real run produced, which rests on
        // `feature == y * gw + x` holding for every detector.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        /// An arbitrary fixed pass seed (7). `seed_for` must agree for any value, so the
        /// number carries no meaning: a judgement, source not recorded.
        const WORLD_SEED: u64 = 7;
        let out = generate(&inp, &LandmarkSettings::default(), WORLD_SEED);
        assert!(out.landmarks.len() > 50, "only {} placed", out.landmarks.len());
        let mut kinds_seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for lm in &out.landmarks {
            assert_eq!(
                seed_for(WORLD_SEED, r.gw, &lm.kind, lm.x, lm.y),
                Some(lm.seed),
                "{} at ({}, {})",
                lm.kind,
                lm.x,
                lm.y
            );
            kinds_seen.insert(lm.kind.as_str());
        }
        // Several kinds, not one detector's worth: the `y * gw + x` claim is
        // about all of them.
        assert!(kinds_seen.len() >= 8, "only {} kinds placed: {:?}", kinds_seen.len(), kinds_seen);
        assert_eq!(seed_for(WORLD_SEED, r.gw, "not_a_landmark_kind", 0, 0), None);
        // The world seed is really an input, so a project opened against the
        // wrong seed would not quietly agree.
        assert_ne!(
            seed_for(WORLD_SEED + 1, r.gw, &out.landmarks[0].kind, out.landmarks[0].x, out.landmarks[0].y),
            Some(out.landmarks[0].seed)
        );
    }

    // -- the stable key (`Landmark::key`) -----------------------------------

    /// Protects: the precondition [`Landmark::key`] rests on, measured rather than
    /// argued: no two rows of one run share `(kind, x, y)`.
    ///
    /// Two settings, because the spacing field is what normally enforces it
    /// and one of them switches that field off. `Buckets::fits` returns
    /// `true` unconditionally for `r <= 0` (`let r = if r.is_finite() && r >
    /// 0.0 { r } else { 0.0 }`, then every comparison is guarded on `r >
    /// 0.0`), and `set_class_radius` floors at zero rather than rejecting, so
    /// **all four radii at 0 km is a reachable user state** — the case where
    /// uniqueness can only come from the detectors emitting one candidate per
    /// cell. That is the run worth asserting.
    #[test]
    fn the_stable_key_is_unique_within_a_run() {
        // Protects: `Landmark::key` precondition: no two rows of one run share (kind, x, y),
        // including with all four class radii at 0 km (spacing off).
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);

        let spaced = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let mut unspaced = spaced.clone();
        unspaced.class_radius_km = [0.0; 4];

        let mut counts = Vec::new();
        for (label, s) in [("default radii", &spaced), ("all radii at 0 km", &unspaced)] {
            let out = generate(&inp, s, 7);
            assert!(!out.landmarks.is_empty(), "{label}: nothing placed, so nothing is proven");
            let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
            for lm in &out.landmarks {
                assert!(seen.insert(lm.key()), "{label}: duplicate key {}", lm.key());
            }
            assert_eq!(seen.len(), out.landmarks.len(), "{label}");
            counts.push(out.landmarks.len());
        }
        // Removing the spacing field can only free placements — same pools,
        // same ranked walk, same caps, no spacing rejection — so the second
        // run is the strictly harder case and not a repeat of the first.
        assert!(
            counts[1] > counts[0],
            "zeroing the radii placed no more than the default did ({} vs {}), \
             so the second arm is not exercising the unspaced path",
            counts[1],
            counts[0]
        );
    }

    /// Protects: the three transitions [`Landmark::key`]'s doc claims it survives, in
    /// one test, against the one thing it must beat: [`Landmark::id`].
    ///
    /// Each arm asserts both halves — the key of a landmark that is still
    /// there is unchanged, **and** the run really did move something, so the
    /// test cannot pass by the two runs being identical.
    #[test]
    fn the_stable_key_survives_a_cap_change_and_a_disarm_where_the_id_does_not() {
        // Protects: the stable key of a surviving landmark is unchanged across cap changes and
        // disarms while the id is not, and each transition really moved something.
        let r = real_world(256, 192, 24601);
        let pairs = real_resource_pairs(&r.resources);
        let inp = real_inputs(&r, &pairs);
        let base = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let a = generate(&inp, &base, 7);

        let keyed = |res: &LandmarkResult| -> std::collections::BTreeMap<String, u64> {
            res.landmarks.iter().map(|l| (l.key(), l.id)).collect()
        };
        let ka = keyed(&a);
        assert!(ka.len() > 2, "too few landmarks to say anything: {}", ka.len());

        // (1) A regenerate of the same world at the same settings.
        let same = keyed(&generate(&inp, &base, 7));
        assert_eq!(same.keys().collect::<Vec<_>>(), ka.keys().collect::<Vec<_>>());

        // (2) A cap change on the most-placed kind, downwards. The kind is
        // read off the run rather than named, so this does not go vacuous
        // when a detector's yield changes.
        let busiest = a
            .funnels
            .iter()
            .max_by_key(|f| f.placed)
            .map(|f| f.kind.clone())
            .expect("every kind has a funnel");
        let placed = a.placed(&busiest);
        assert!(placed >= 2, "the busiest kind placed {placed}; nothing to cut");
        let mut cut = base.clone();
        cut.set_cap(&busiest, (placed / 2) as u32);
        let kc = keyed(&generate(&inp, &cut, 7));
        assert!(kc.len() < ka.len(), "the cap change moved nothing");
        for key in kc.keys() {
            assert!(ka.contains_key(key), "{key} appeared out of nowhere when only a cap fell");
        }
        // The id is what this key exists to replace: at least one survivor's
        // position in the list moved. (If this ever stops holding, the key is
        // still right and this assertion is the thing to re-examine.)
        assert!(
            kc.iter().any(|(k, id)| ka.get(k) != Some(id)),
            "no surviving landmark's id moved, so this test is not measuring what it says"
        );

        // (3) The same kind disarmed entirely.
        let mut off = base.clone();
        off.set_armed(&busiest, false);
        let kd = keyed(&generate(&inp, &off, 7));
        assert!(kd.len() < ka.len(), "the disarm removed nothing");
        for key in kd.keys() {
            assert!(!key.starts_with(&format!("{busiest}@")), "{key} survived its kind's disarm");
            assert!(ka.contains_key(key), "{key} appeared out of nowhere when a kind was disarmed");
        }
    }

    // -- honest degradation -------------------------------------------------

    /// Protects: with height only, kinds needing channels, water, corridors, ore or territory
    /// report `NoTerrain` and place nothing, while peak still places.
    #[test]
    fn a_kind_whose_input_is_absent_reports_no_terrain_and_places_none() {
        let w = world(192, 144, 1000.0);
        // Height only: no channels, no water bodies, no corridors, no ore.
        let mut inp = LandmarkInputs::new(&w.field, w.gw, w.gh, SEA, false, w.width_km);
        inp.peak_m = PEAK_M;
        let r = generate(&inp, &LandmarkSettings::default(), 5);
        for key in ["waterfall", "spring", "river_confluence", "ford", "gorge", "border_marker"] {
            let f = r.funnel(key).expect("every kind has a funnel");
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{}", key);
            assert_eq!(f.candidates, 0, "{}", key);
            assert_eq!(f.placed, 0, "{}", key);
        }
        for key in ["lake", "harbour"] {
            assert_eq!(r.funnel(key).unwrap().limit, LandmarkLimit::NoTerrain, "{}", key);
        }
        for key in ["mountain_pass", "mine", "quarry", "resource_extraction_site"] {
            let f = r.funnel(key).unwrap();
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{}", key);
            assert_eq!(f.placed, 0, "{}", key);
        }
        assert!(
            r.landmarks.iter().any(|l| l.kind == "peak"),
            "peak needs only the heightfield and should still place"
        );
        assert!(
            !r.landmarks.iter().any(|l| l.kind == "waterfall"),
            "a waterfall was invented without a river"
        );
    }

    /// Protects: a channel raster of the wrong length degrades the waterfall to `NoTerrain`,
    /// not a panic.
    #[test]
    fn a_wrongly_sized_optional_input_degrades_rather_than_panicking() {
        let w = world(128, 96, 1000.0);
        let short: Vec<u8> = vec![1; 10];
        let mut inp = LandmarkInputs::new(&w.field, w.gw, w.gh, SEA, false, w.width_km);
        inp.peak_m = PEAK_M;
        inp.channel = Some(&short);
        inp.flow = Some(&w.flow);
        let r = generate(&inp, &LandmarkSettings::default(), 1);
        assert_eq!(r.funnel("waterfall").unwrap().limit, LandmarkLimit::NoTerrain);
    }

    /// Protects: a disarmed or zero-cap kind reports `Disarmed`, and an unbuilt kind reports
    /// `NotBuildable`; Battlefield with no battles is `NoTerrain`, a different answer.
    #[test]
    fn a_disarmed_or_unbuildable_kind_says_so() {
        let w = world(128, 96, 1000.0);
        let inp = inputs(&w, &[]);
        let mut s = LandmarkSettings::default();
        s.set_armed("peak", false);
        let r = generate(&inp, &s, 1);
        assert_eq!(r.funnel("peak").unwrap().limit, LandmarkLimit::Disarmed);
        assert_eq!(r.placed("peak"), 0);
        assert_eq!(r.funnel("tomb").unwrap().limit, LandmarkLimit::NotBuildable);
        // Monument, not Battlefield or Border marker: both of
        // those are generated now (`LandmarkInputs::battles` and
        // `::territory` closed them). With no battles drawn Battlefield is
        // `NoTerrain`, an absent input, which is a different answer.
        assert_eq!(r.funnel("monument").unwrap().limit, LandmarkLimit::NotBuildable);
        // Historic battlefield is built since 2026-11-12 and needs a present year: no history, NoTerrain.
        assert_eq!(r.funnel("battlefield_historic").unwrap().limit, LandmarkLimit::NoTerrain);
        assert_eq!(r.funnel("battlefield").unwrap().limit, LandmarkLimit::NoTerrain);
        // A cap of zero is the slider's own `off` stop.
        let mut s2 = LandmarkSettings::default();
        s2.set_cap("peak", 0);
        let r2 = generate(&inp, &s2, 1);
        assert_eq!(r2.funnel("peak").unwrap().limit, LandmarkLimit::Disarmed);
    }

    /// Protects: arming an unbuilt kind still reports `NotBuildable` and places nothing.
    #[test]
    fn an_arming_a_kind_this_engine_does_not_build_still_reports_not_buildable() {
        let w = world(128, 96, 1000.0);
        let inp = inputs(&w, &[]);
        let mut s = LandmarkSettings::default();
        s.set_armed("monument", true);
        let r = generate(&inp, &s, 1);
        assert_eq!(r.funnel("monument").unwrap().limit, LandmarkLimit::NotBuildable);
        // Historic battlefield is built since 2026-11-12 and needs a present year: no history, NoTerrain.
        assert_eq!(r.funnel("battlefield_historic").unwrap().limit, LandmarkLimit::NoTerrain);
        assert_eq!(r.placed("monument"), 0);
    }

    // -- Battlefield: M9's conflict wiring ----------------------------------

    /// Test fixture: a drawn battle at cell (x, y) named `name`, years 100-104.
    fn battle_at(x: usize, y: usize, name: &str) -> BattleMark {
        BattleMark { x: x as f64, y: y as f64, name: name.into(), start_year: 100, end_year: Some(104), sides: vec![], held_by: None }
    }

    /// Every placement other than Battlefield's, in emission order.
    fn others(r: &LandmarkResult) -> Vec<(String, usize, usize, u64)> {
        r.landmarks
            .iter()
            .filter(|l| l.kind != "battlefield")
            .map(|l| (l.kind.clone(), l.x, l.y, l.score.to_bits()))
            .collect()
    }

    /// Protects: **The whole claim of the wiring**: the same world, the same settings,
    /// and a battlefield appears exactly where a battle was drawn — and only
    /// because one was.
    #[test]
    fn a_drawn_battle_places_a_battlefield_where_none_could_be_before() {
        // Protects: a drawn battle yields a battlefield exactly where it was drawn, and only
        // because it was drawn.
        let w = world(192, 144, 1000.0);
        let (bx, by) = (w.gw / 4, w.gh / 3);
        // Competition off, so this test is about the wiring alone. With it
        // on, this battle sits inside the Cultural ring of a landmark an
        // earlier class placed; that it still places is Ruling CF item 7's
        // exemption, tested by
        // `an_authored_battle_is_placed_inside_the_spacing_ring`.
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let before = generate(&inputs(&w, &[]), &s, 5);
        assert_eq!(before.funnel("battlefield").unwrap().limit, LandmarkLimit::NoTerrain);
        assert_eq!(before.placed("battlefield"), 0);

        let battles = [battle_at(bx, by, "Fixture Field")];
        let mut inp = inputs(&w, &[]);
        inp.battles = &battles;
        let after = generate(&inp, &s, 5);
        let f = after.funnel("battlefield").unwrap();
        assert_eq!((f.candidates, f.placed), (1, 1), "{:?}", f);
        let l = after.landmarks.iter().find(|l| l.kind == "battlefield").unwrap();
        assert_eq!((l.x, l.y), (bx, by));
        assert_eq!(l.causal[0], "site of Fixture Field (100–104)");
        assert_eq!(l.causal.last().unwrap(), "Battlefield");
        // With settlements present the sum has a term, so a lone candidate
        // scores the neutral 0.5, not the empty-sum 0.0.
        assert_eq!(l.score, 0.5);
    }

    /// Protects: edge-case guard, in `a_zero_or_nan_crowding_…`'s spirit: battles that
    /// cannot be placed — non-finite, off the grid, at sea — must not panic,
    /// must place nothing, and must not move a single other placement.
    #[test]
    fn unplaceable_battles_reject_as_constraints_and_move_nothing_else() {
        // Protects: non-finite, off-grid and at-sea battles do not panic, place nothing and move
        // no other placement.
        let w = world(192, 144, 1000.0);
        let sea = (w.gw * 9 / 10, w.gh / 2);
        assert_eq!(w.water[sea.1 * w.gw + sea.0], 1, "the probe cell must be ocean");
        let battles = [
            BattleMark { x: f64::NAN, ..battle_at(0, 0, "") },
            BattleMark { x: f64::INFINITY, ..battle_at(0, 0, "") },
            BattleMark { x: -1.0, ..battle_at(0, 0, "") },
            BattleMark { y: w.gh as f64, ..battle_at(0, 0, "") },
            // One past the east edge: must not alias onto the next row's
            // first cell, which is land here.
            BattleMark { x: w.gw as f64, ..battle_at(0, w.gh / 3, "") },
            battle_at(sea.0, sea.1, "Naval"),
        ];
        let s = LandmarkSettings::default();
        let base = generate(&inputs(&w, &[]), &s, 5);
        let mut inp = inputs(&w, &[]);
        inp.battles = &battles;
        let r = generate(&inp, &s, 5);
        let f = r.funnel("battlefield").unwrap();
        assert_eq!((f.candidates, f.rejected_constraint, f.placed), (6, 6, 0), "{:?}", f);
        assert_eq!(others(&r), others(&base));

        // And on a grid with nothing in it at all.
        let empty: Vec<f32> = Vec::new();
        let mut e = LandmarkInputs::new(&empty, 0, 0, SEA, false, 200.0);
        e.battles = &battles;
        assert!(generate(&e, &s, 5).landmarks.is_empty());
    }

    /// Protects: two battles on one cell are one field with two names, never two
    /// records on one cell. Spacing cannot catch the second (it is dialled
    /// off here, and an authored battle is exempt from it anyway, Ruling CF
    /// item 7), so the one-candidate-per-cell merge is the only guard.
    #[test]
    fn two_battles_on_one_cell_are_one_battlefield_naming_both() {
        // Protects: two battles on one cell make one battlefield naming both, even with spacing off.
        let w = world(192, 144, 1000.0);
        let (bx, by) = (w.gw / 4, w.gh / 3);
        let battles = [battle_at(bx, by, "First"), BattleMark { x: bx as f64 + 0.3, ..battle_at(bx, by, "Second") }];
        let mut inp = inputs(&w, &[]);
        inp.battles = &battles;
        let s = LandmarkSettings { class_radius_km: [0.0; 4], ..Default::default() };
        let r = generate(&inp, &s, 5);
        assert_eq!(r.placed("battlefield"), 1);
        let l = r.landmarks.iter().find(|l| l.kind == "battlefield").unwrap();
        assert!(l.causal.iter().any(|c| c.contains("First")), "{:?}", l.causal);
        assert!(l.causal.iter().any(|c| c.contains("Second")), "{:?}", l.causal);
    }

    /// Protects: on a wrapping world a battle drawn one map-width east of a land cell
    /// is on that land cell; on a bounded map it is off the grid.
    /// Ruling CF item 7: a battle the owner draws is exempt from the spacing
    /// rings; every generated landmark still respects them, including the
    /// ring around the placed battlefield.
    #[test]
    fn an_authored_battle_is_placed_inside_the_spacing_ring() {
        // Protects: `Pool::authored` -- a drawn battle inside another
        // landmark's Cultural ring is placed anyway (it used to lose on
        // spacing, measured `rejected_spacing: 1`), while every generated
        // landmark still keeps its class ring from everything placed before
        // it. Removing the exemption turns the first half red; applying it to
        // every pool turns the second half red.
        let w = world(192, 144, 1000.0);
        let (bx, by) = (w.gw / 4, w.gh / 3);
        let s = LandmarkSettings::default();
        assert!(s.cross_type_competition, "the default shares one spacing field");
        let battles = [battle_at(bx, by, "Inside the Ring")];
        let mut inp = inputs(&w, &[]);
        inp.battles = &battles;
        let r = generate(&inp, &s, 5);
        let cell_km = 1000.0 / w.gw as f64;
        let ring = |c: LandmarkClass| s.radius_km(c) / cell_km;
        let d = |a: &Landmark, b: &Landmark| {
            ((a.x as f64 - b.x as f64).powi(2) + (a.y as f64 - b.y as f64).powi(2)).sqrt()
        };

        // The premise, measured rather than assumed: some landmark placed
        // before the battlefield sits inside its Cultural ring.
        let bi = r.landmarks.iter().position(|l| l.kind == "battlefield").expect("the drawn battle is placed");
        let bf = &r.landmarks[bi];
        assert_eq!((bf.x, bf.y), (bx, by));
        let cultural = ring(LandmarkClass::Cultural);
        assert!(cultural > 0.0);
        assert!(
            r.landmarks[..bi].iter().any(|l| d(l, bf) < cultural),
            "the fixture must put an earlier landmark inside the battle's ring"
        );
        let f = r.funnel("battlefield").unwrap();
        assert_eq!((f.placed, f.rejected_spacing), (1, 0), "{:?}", f);

        // Every generated landmark still respects its ring against everything
        // placed before it -- the battlefield included.
        let mut checked = 0usize;
        for (j, lj) in r.landmarks.iter().enumerate() {
            if lj.kind == "battlefield" {
                continue;
            }
            for li in &r.landmarks[..j] {
                assert!(d(li, lj) >= ring(lj.class), "{} at ({}, {}) inside the ring of {}", lj.kind, lj.x, lj.y, li.kind);
            }
            checked += 1;
        }
        assert!(checked > 10, "the world must place generated landmarks to check ({checked})");

        // The hand-placed-icon ring is spacing too: an icon a quarter-cell
        // from the battle, inside its ring (premise checked), does not refuse it.
        let icon_ring = MANUAL_ICON_EXCLUSION_KM / s.crowding_in_force() / cell_km;
        assert!(icon_ring > 0.25, "the icon must sit inside its own ring ({icon_ring} cells)");
        let icons = [ManualIconMark { x: bx as f64 + 0.25, y: by as f64 }];
        inp.manual_icons = &icons;
        let r2 = generate(&inp, &s, 5);
        let f2 = r2.funnel("battlefield").unwrap();
        assert_eq!((f2.placed, f2.rejected_spacing), (1, 0), "an icon beside the battle: {:?}", f2);
    }

    /// Protects: a battle drawn one map-width east is rejected by a constraint
    /// (placed 0) on a bounded map and lands on its own land cell on a world
    /// map.
    #[test]
    fn a_battle_across_the_seam_wraps_only_on_a_world_map() {
        let w = world(192, 144, 1000.0);
        let (bx, by) = (w.gw / 4, w.gh / 3);
        let battles = [BattleMark { x: (bx + w.gw) as f64, ..battle_at(bx, by, "Seam") }];
        let mut inp = inputs(&w, &[]);
        inp.battles = &battles;
        let s = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let bounded = generate(&inp, &s, 5);
        let f = bounded.funnel("battlefield").unwrap();
        assert_eq!((f.rejected_constraint, f.placed), (1, 0), "{:?}", f);
        inp.world = true;
        let wrapped = generate(&inp, &s, 5);
        let l = wrapped.landmarks.iter().find(|l| l.kind == "battlefield").unwrap();
        assert_eq!((l.x, l.y), (bx, by));
    }

    /// Protects: only a Battle conflict becomes a `BattleMark`, it follows its settlement
    /// anchor, and an empty point list is absent rather than a panic.
    #[test]
    fn only_a_battle_becomes_a_battle_mark_and_it_follows_its_anchor() {
        use crate::conflict::{Conflict, ConflictAnchor, ConflictKind};
        let mut c = Conflict {
            id: 1,
            name: "Moved".into(),
            kind: ConflictKind::Battle,
            start_year: 7,
            end_year: None,
            sides: vec![1, 2],
            outcome: String::new(),
            points: vec![(10.0, 10.0)],
            anchor: None,
            anchor_at: (0.0, 0.0),
        };
        let m = BattleMark::from_conflict(&c, None).unwrap();
        assert_eq!((m.x, m.y, m.start_year, m.end_year), (10.0, 10.0, 7, None));
        // Attached at (11, 11); the settlement has since moved to (21, 8).
        c.set_anchor(Some(ConflictAnchor::Settlement(3)), (11.0, 11.0), c.points.clone());
        let m = BattleMark::from_conflict(&c, Some((21.0, 8.0))).unwrap();
        assert_eq!((m.x, m.y), (20.0, 7.0));
        for k in [ConflictKind::Siege, ConflictKind::Front, ConflictKind::Arrow] {
            assert!(BattleMark::from_conflict(&Conflict { kind: k, ..c.clone() }, None).is_none(), "{:?}", k);
        }
        // An empty point list (only reachable by bypassing the store's
        // validation) is absent, not a panic.
        assert!(BattleMark::from_conflict(&Conflict { points: vec![], ..c }, None).is_none());
    }

    /// Protects: empty, one-cell, all-ocean, wrong-length and zero-width inputs
    /// do not panic. The funnel-closes check runs for the one-cell, all-ocean and
    /// zero-width cases; the empty and wrong-length cases assert only that no
    /// landmarks come out (the empty case also that every kind has a funnel).
    #[test]
    fn degenerate_grids_do_not_panic() {
        let s = LandmarkSettings::default();
        // Empty.
        let empty: Vec<f32> = Vec::new();
        let inp = LandmarkInputs::new(&empty, 0, 0, SEA, false, 200.0);
        let r = generate(&inp, &s, 1);
        assert!(r.landmarks.is_empty());
        assert_eq!(r.funnels.len(), kinds().len());
        // One cell.
        let one = vec![0.9f32];
        let inp = LandmarkInputs::new(&one, 1, 1, SEA, false, 200.0);
        let r = generate(&inp, &s, 1);
        assert_eq!(r.funnels.len(), kinds().len());
        for f in &r.funnels {
            assert!(f.closes(), "{}", f.kind);
        }
        // All ocean.
        let sea = vec![0.05f32; 32 * 24];
        let inp = LandmarkInputs::new(&sea, 32, 24, SEA, false, 200.0);
        let r = generate(&inp, &s, 1);
        assert!(r.landmarks.is_empty(), "an all-ocean world grew landmarks");
        for f in &r.funnels {
            assert!(f.closes(), "{}", f.kind);
        }
        // A field of the wrong length for its declared size.
        let wrong = vec![0.5f32; 7];
        let inp = LandmarkInputs::new(&wrong, 32, 24, SEA, false, 200.0);
        let r = generate(&inp, &s, 1);
        assert!(r.landmarks.is_empty());
        // A zero map width, which makes every km conversion meaningless.
        let f = test_field(32, 24);
        let inp = LandmarkInputs::new(&f, 32, 24, SEA, false, 0.0);
        let r = generate(&inp, &s, 1);
        for fu in &r.funnels {
            assert!(fu.closes(), "{}", fu.kind);
        }
    }

    // -- spacing (§16) ------------------------------------------------------

    /// Two cones on a flat plain, sixteen cells apart. At `width_km = 128` on a
    /// 64-wide grid a cell is 2 km, so the separation is 32 km — inside the
    /// 34 km a Regional landmark keeps clear, and outside the broad analysis
    /// window, so both summits are genuinely local maxima and genuinely
    /// candidates. Quantised on purpose: the whole point is a fixture shaped to
    /// reach the code rather than a random world that might.
    fn two_cones() -> (Vec<f32>, usize, usize, f64) {
        let (gw, gh) = (64usize, 48usize);
        let mut f = vec![0.50f32; gw * gh];
        for (cx, cy, amp) in [(16usize, 24usize, 0.30f64), (32, 24, 0.20)] {
            for y in 0..gh {
                for x in 0..gw {
                    let d2 =
                        ((x as f64 - cx as f64).powi(2) + (y as f64 - cy as f64).powi(2)) / 8.0;
                    let v = 0.50 + amp * (-d2).exp();
                    if v as f32 > f[y * gw + x] {
                        f[y * gw + x] = v as f32;
                    }
                }
            }
        }
        (f, gw, gh, 128.0)
    }

    /// Test settings: only `peak` armed, with its cap set to `cap`.
    fn only_peaks(cap: u32) -> LandmarkSettings {
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == "peak");
        }
        s.set_cap("peak", cap);
        s
    }

    /// Protects: section 16: of two cones inside one radius the taller wins, and the loser is
    /// counted as a spacing reject.
    #[test]
    fn spacing_rejects_the_weaker_of_two_candidates_inside_one_radius() {
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let r = generate(&inp, &only_peaks(5), 1);
        let fu = r.funnel("peak").unwrap();
        assert_eq!(fu.placed, 1, "both cones were placed inside one radius");
        assert_eq!(fu.rejected_spacing, 1, "the loser was not counted as spacing");
        assert_eq!(fu.limit, LandmarkLimit::Spacing);
        assert!(fu.closes());
        // The one placed is the taller: §16 is a competition, and the stronger
        // candidate must win it.
        let p = r.landmarks.iter().find(|l| l.kind == "peak").unwrap();
        assert_eq!((p.x, p.y), (16, 24), "the weaker cone won the competition");
    }

    // -- owner ruling 14: hand-placed icons are obstacles --

    /// Protects: the positive and its negative in one test, because either alone is a
    /// coincidence: with a hand-placed icon on the cell the winning peak
    /// takes, the peak moves to the other cone; with the icon removed and
    /// nothing else changed, it comes back to the same cell.
    ///
    /// `two_cones()` is 64 cells across 128 km, so a cell is 2 km and the
    /// icon ring is 1.5 cells — the icon blocks its own cell and nothing near
    /// the second cone 16 cells away.
    #[test]
    fn a_manual_icon_moves_a_landmark_off_its_cell_and_removing_it_brings_it_back() {
        // Protects: a hand-placed icon blocks its own cell so the peak moves to the other cone,
        // and removing it brings the peak back.
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;

        // Negative first, so the "otherwise taken" claim is established
        // before anything relies on it.
        let without = generate(&inp, &only_peaks(1), 1);
        let p = without.landmarks.iter().find(|l| l.kind == "peak").expect("a peak");
        assert_eq!((p.x, p.y), (16, 24), "the fixture's own winning cell");

        let marks = [ManualIconMark { x: 16.0, y: 24.0 }];
        inp.manual_icons = &marks;
        let with = generate(&inp, &only_peaks(1), 1);
        let q = with.landmarks.iter().find(|l| l.kind == "peak").expect("a peak");
        assert_eq!((q.x, q.y), (32, 24), "the icon's cell must not be taken");
        assert_eq!(
            with.funnel("peak").unwrap().rejected_spacing,
            1,
            "the displaced candidate is a spacing rejection, not a vanished one"
        );

        // And back again, from the same inputs with only the slice emptied.
        inp.manual_icons = &[];
        let again = generate(&inp, &only_peaks(1), 1);
        let b = again.landmarks.iter().find(|l| l.kind == "peak").expect("a peak");
        assert_eq!((b.x, b.y), (16, 24), "removing the icon must restore the placement");
    }

    /// Protects: an empty `manual_icons` slice must leave the pass bit-identical — the
    /// state every other test in this file is in, and the reason none of them
    /// moved when this input was added.
    #[test]
    fn an_empty_icon_slice_changes_nothing() {
        // Protects: an empty `manual_icons` slice leaves the pass bit-identical.
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let base = generate(&inp, &LandmarkSettings::default(), 7);
        let empty: [ManualIconMark; 0] = [];
        inp.manual_icons = &empty;
        let with = generate(&inp, &LandmarkSettings::default(), 7);
        assert_eq!(base.landmarks, with.landmarks, "an empty slice moved a placement");
        assert_eq!(base.funnels, with.funnels);
        assert_eq!(base.rejects, with.rejects);
    }

    /// Protects: the design decision, asserted rather than argued: an icon ring is
    /// **weaker** than a class ring.
    ///
    /// A `peak` is Regional, so its own ring is 34 km — 17 cells on this
    /// fixture. An icon 8 cells away is well inside that and would block the
    /// candidate outright if icons exerted the candidate's class radius (the
    /// rejected alternative, and what `MANUAL_ICON_EXCLUSION_KM` mutated
    /// upward reproduces). At 3 km it is 1.5 cells and blocks nothing.
    ///
    /// The literal 8.0 is chosen against the two independent numbers, not
    /// against the constant: `> MANUAL_ICON_EXCLUSION_KM / cell_km` and
    /// `< class_radius_km(Regional) / cell_km`.
    #[test]
    fn an_icon_ring_is_weaker_than_a_class_ring() {
        // Protects: an icon ring is smaller than a class ring: an icon 8 cells away does not block
        // a Regional peak.
        let (f, gw, gh, width) = two_cones();
        let cell_km = width / gw as f64;
        assert_eq!(cell_km, 2.0, "the fixture's own scale, which the gap below is chosen against");
        let s = only_peaks(1);
        let class_r_cells = s.radius_km(LandmarkClass::Regional) / cell_km;
        assert!(8.0 < class_r_cells, "8 cells must be inside a peak's own 17-cell ring");
        assert!(
            8.0 > MANUAL_ICON_EXCLUSION_KM / cell_km,
            "8 cells must be outside the icon ring, or this measures nothing"
        );

        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let marks = [ManualIconMark { x: 24.0, y: 24.0 }];
        inp.manual_icons = &marks;
        let r = generate(&inp, &s, 1);
        let p = r.landmarks.iter().find(|l| l.kind == "peak").expect("a peak");
        assert_eq!(
            (p.x, p.y),
            (16, 24),
            "an icon 8 cells away must not displace a peak; only a class-radius ring would"
        );
    }

    /// Protects: A class radius of zero already means *no spacing for this class*, and
    /// an icon ring must not survive that — which is the whole of the `min`
    /// in `generate`'s `ir`.
    #[test]
    fn a_zeroed_class_radius_disables_the_icon_ring_too() {
        // Protects: a class radius of 0 disables the icon ring as well.
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let mut s = only_peaks(2);
        s.class_radius_km[LandmarkClass::Regional.index()] = 0.0;
        assert_eq!(s.radius_km(LandmarkClass::Regional), 0.0, "the dial really is off");

        // An icon on each cone's own cell. With spacing off for the class,
        // both peaks must still be placed.
        let marks =
            [ManualIconMark { x: 16.0, y: 24.0 }, ManualIconMark { x: 32.0, y: 24.0 }];
        inp.manual_icons = &marks;
        let r = generate(&inp, &s, 1);
        let fu = r.funnel("peak").unwrap();
        assert_eq!(fu.placed, 2, "a zeroed radius must place both: {fu:?}");
        assert_eq!(fu.rejected_spacing, 0, "nothing may be rejected on spacing at radius 0");
    }

    /// Protects: an icon-blocked candidate still answers §5's "what would Crowding have
    /// to be", and answers it against the icon ring it was actually turned
    /// away by — `None` there would read as "no setting clears this", which is
    /// false for a ring that divides by Crowding like every other.
    #[test]
    fn an_icon_rejection_carries_a_reachable_crowding_answer() {
        // Protects: a candidate turned away by an icon ring still reports a finite
        // `needs_crowding`, measured against that ring.
        let (f, gw, gh, width) = two_cones();
        let cell_km = width / gw as f64;
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        // One cell off the winning peak: inside the 1.5-cell icon ring, and
        // clearable by packing tighter.
        let marks = [ManualIconMark { x: 17.0, y: 24.0 }];
        inp.manual_icons = &marks;
        let r = generate(&inp, &only_peaks(1), 1);
        let row = r
            .rejects
            .iter()
            .find(|j| j.reason == LandmarkRejectReason::Spacing && (j.x, j.y) == (16, 24))
            .expect("the blocked cell is listed");
        // d = 1 cell = 2 km against a 3 km ring at Crowding 1, so it clears at
        // **1.5** — a literal, deliberately. `MANUAL_ICON_EXCLUSION_KM /
        // cell_km` would hold for every value of that constant, and the
        // mutation run proved it: 3.0 -> 6.0 SURVIVED against the derived
        // form and is killed by this one.
        assert_eq!(cell_km, 2.0, "the literal below is computed against this");
        let got = row.needs_crowding.expect("an icon ring is clearable by Crowding");
        assert!((got - 1.5).abs() < 1e-9, "needs_crowding {got} against 1.5");
    }

    /// Protects: when two rings block one candidate and **one of them cannot be
    /// cleared**, the answer is `None` — not the other ring's number, which
    /// would promise a Crowding that still would not place it.
    ///
    /// Cap 2 puts a peak on the taller cone; the weaker cone is then 16 cells
    /// away, inside the 17-cell class ring, and clears at `17/16 = 1.0625`.
    /// An icon sitting **on** the weaker cone's own cell is at `d = 0`, which
    /// no finite Crowding clears. So the honest answer is absent, and 1.0625
    /// is the wrong answer this pins against.
    #[test]
    fn a_candidate_blocked_by_an_unclearable_ring_reports_no_crowding_answer() {
        // Protects: when one of two blocking rings cannot be cleared, `needs_crowding` is None,
        // not the other ring's 1.0625.
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let marks = [ManualIconMark { x: 32.0, y: 24.0 }];
        inp.manual_icons = &marks;
        let r = generate(&inp, &only_peaks(2), 1);
        assert_eq!(
            r.landmarks.iter().filter(|l| l.kind == "peak").count(),
            1,
            "the icon must keep the second peak off its cone"
        );
        let row = r
            .rejects
            .iter()
            .find(|j| j.reason == LandmarkRejectReason::Spacing && (j.x, j.y) == (32, 24))
            .expect("the blocked cell is listed");
        assert_eq!(
            row.needs_crowding, None,
            "a clearable peer ring must not paper over an unclearable icon ring"
        );
    }

    /// Protects: cap and spacing report different limits: cap 1 is `AtCap` with
    /// one placed, and with crowding 3 (radius under the gap between the cones)
    /// both cones place, nothing is spacing-rejected and the limit is
    /// `Candidates`.
    #[test]
    fn at_cap_and_spacing_are_different_answers() {
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;

        // Cap 1: the cap binds, even though spacing would also have.
        let at_cap = generate(&inp, &only_peaks(1), 1);
        let a = at_cap.funnel("peak").unwrap();
        assert_eq!(a.limit, LandmarkLimit::AtCap);
        assert_eq!(a.placed, 1);
        assert_eq!(a.cap, 1);
        assert!(a.closes());

        // Cap 5 with the radius shrunk until both fit: neither the cap nor
        // spacing binds, so the honest answer is that the world ran out.
        let mut wide = only_peaks(5);
        wide.crowding = 3.0; // radius / 3 = 11.3 km, under the 32 km gap
        let loose = generate(&inp, &wide, 1);
        let b = loose.funnel("peak").unwrap();
        assert_eq!(b.placed, 2, "both cones should fit once packed tighter");
        assert_eq!(b.rejected_spacing, 0);
        assert_eq!(b.limit, LandmarkLimit::Candidates);
        assert!(b.closes());
    }

    // -- the rejected-candidate list (`LARGE_ITEM_RULINGS.md`, second half) --

    /// Protects: the list is a partition of the funnel, not a second opinion on it: as
    /// long as no kind hits [`REJECT_LIST_MAX_PER_KIND`], the rows per kind per
    /// reason must equal that kind's own three walk counters exactly.
    ///
    /// This is the assertion that makes the overlay trustworthy. A dot the
    /// funnel does not count, or a count with no dot, is the drift the whole
    /// `LandmarkStore`-lives-in-the-crate argument exists to prevent.
    #[test]
    fn every_reject_is_counted_by_the_funnel_and_every_count_has_its_rejects() {
        // Protects: the reject list is a partition of the funnel: per kind and reason its rows
        // equal the funnel's counters.
        let w = world(192, 144, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![("iron", w.iron.as_slice())];
        let inp = inputs(&w, &res);
        let r = generate(&inp, &LandmarkSettings::default(), 7);
        assert!(!r.rejects.is_empty(), "a world this size rejected nothing at all");
        for f in &r.funnels {
            let mut n = [0usize; 3];
            for e in r.rejects.iter().filter(|e| e.kind == f.kind) {
                n[match e.reason {
                    LandmarkRejectReason::Score => 0,
                    LandmarkRejectReason::Spacing => 1,
                    LandmarkRejectReason::Cap => 2,
                }] += 1;
            }
            let listed: usize = n.iter().sum();
            let total = f.rejected_score + f.rejected_spacing + f.rejected_cap;
            if total > REJECT_LIST_MAX_PER_KIND {
                assert_eq!(listed, REJECT_LIST_MAX_PER_KIND, "{} over-listed", f.kind);
                continue;
            }
            assert_eq!(
                (n[0], n[1], n[2]),
                (f.rejected_score, f.rejected_spacing, f.rejected_cap),
                "{}'s rejects disagree with its funnel",
                f.kind
            );
        }
        // Every row is a real cell of this grid, and carries a real key.
        for e in &r.rejects {
            assert!(e.x < inp.gw && e.y < inp.gh, "{:?} is off the grid", e);
            assert!(kind_spec(e.kind).is_some(), "{} is not a landmark kind", e.kind);
            assert!(e.score.is_finite(), "{:?} scored a non-finite value", e);
            assert!(
                e.needs_crowding.is_none() || e.reason == LandmarkRejectReason::Spacing,
                "{:?} carries a crowding figure it cannot have earned",
                e
            );
        }
        // A placed landmark is never also a reject — the walk `continue`s past
        // every rejection, so a cell cannot be in both lists for one kind.
        for lm in &r.landmarks {
            assert!(
                !r.rejects.iter().any(|e| e.kind == lm.kind && e.x == lm.x && e.y == lm.y),
                "{} at ({}, {}) is both placed and rejected",
                lm.kind,
                lm.x,
                lm.y
            );
        }
    }

    /// Protects: **The number the `Lower crowding to fit` chip is owed.**
    ///
    /// `two_cones` puts two Regional peaks 16 cells apart at 2 km per cell — 32
    /// km, inside the 34 km a Regional landmark keeps clear at `crowding 1.0`.
    /// The radius is 17 cells and the gap is 16, so the exact multiplier that
    /// clears it is `1.0 × 17 / 16 = 1.0625`, and the test brackets it: at that
    /// figure both cones are placed, and one per cent below it they are not.
    ///
    /// The bracket is the point. An arithmetic slip — the un-clamped crowding,
    /// the wrong radius, a `d` from the first conflict found rather than the
    /// nearest — still produces a plausible-looking float, and only a test that
    /// *uses* the number catches that.
    ///
    /// It is asserted **from two different starting crowdings**, and that is
    /// not belt-and-braces. The answer is an absolute setting, not a delta, so
    /// `1.0625` must come back from a run at `1.0` and from a run at `0.8`
    /// alike — and at `1.0` the `crowding *` factor is invisible, since
    /// multiplying by one changes nothing. A version that forgot the factor
    /// entirely would pass a single-crowding test and fail this one.
    #[test]
    fn a_spacing_reject_says_the_exact_crowding_that_would_have_fitted_it() {
        // Protects: `needs_crowding` is exactly 17/16 = 1.0625, bracketed (both placed at it, not
        // 1 % below) and from two starting crowdings.
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        for from in [1.0f64, 0.8, 0.5] {
            let base = LandmarkSettings { crowding: from, ..only_peaks(5) };
            let r = generate(&inp, &base, 1);
            let e = r
                .rejects
                .iter()
                .find(|e| e.kind == "peak" && e.reason == LandmarkRejectReason::Spacing)
                .unwrap_or_else(|| panic!("no spacing reject from crowding {}", from));
            assert_eq!((e.x, e.y), (32, 24), "the wrong cone was listed");
            let needs = e.needs_crowding.expect("a spacing reject owes a crowding figure");
            assert!(
                (needs - 17.0 / 16.0).abs() < 1e-9,
                "17 cells of radius over a 16-cell gap is 1.0625, not {} (from {})",
                needs,
                from
            );
            let at = generate(&inp, &LandmarkSettings { crowding: needs, ..only_peaks(5) }, 1);
            assert_eq!(at.placed("peak"), 2, "the stated crowding did not fit it after all");
            let below =
                generate(&inp, &LandmarkSettings { crowding: needs * 0.99, ..only_peaks(5) }, 1);
            assert_eq!(below.placed("peak"), 1, "one per cent below fitted it anyway");
        }
    }

    /// Protects: A blocker on the candidate's own cell has no finite answer, and saying
    /// so beats reporting an infinity. Cross-type competition puts a Regional
    /// peak and a Local rock formation in one field, so a Local candidate can
    /// land on a cell a Regional landmark already holds.
    #[test]
    fn needs_crowding_is_finite_or_absent_never_an_infinity() {
        // Protects: `needs_crowding` is finite and positive or absent, never an infinity, at every
        // crowding including 0 and NaN.
        let w = world(192, 144, 1000.0);
        let inp = inputs(&w, &[]);
        for crowding in [0.05, 1.0, 3.0, 0.0, f64::NAN] {
            let r = generate(&inp, &LandmarkSettings { crowding, ..Default::default() }, 3);
            for e in &r.rejects {
                if let Some(v) = e.needs_crowding {
                    assert!(v.is_finite() && v > 0.0, "{:?} at crowding {}", e, crowding);
                }
            }
        }
    }

    /// Protects: the bound exists so one slider drag cannot marshal 40 000 rows across
    /// the gdext boundary. A cap of 1 on a kind with hundreds of candidates is
    /// exactly that drag, and the funnel must still report the true total.
    #[test]
    fn the_reject_list_is_capped_per_kind_while_the_funnel_keeps_the_truth() {
        // Protects: the reject list is capped per kind while the funnel still reports the true total.
        let w = world(512, 384, 1000.0);
        let inp = inputs(&w, &[]);
        // The most prolific kind on this fixture, found rather than guessed —
        // which kind that is depends on the terrain `test_field` happens to
        // make, and pinning one by name is how this test would rot.
        let survey = generate(&inp, &LandmarkSettings::default(), 5);
        let key = survey
            .funnels
            .iter()
            .max_by_key(|f| f.candidates - f.rejected_constraint)
            .map(|f| f.kind.clone())
            .expect("kinds() is not empty");
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == key);
        }
        s.set_cap(&key, 1);
        let r = generate(&inp, &s, 5);
        let f = r.funnel(&key).unwrap();
        assert!(
            f.rejected_cap > REJECT_LIST_MAX_PER_KIND,
            "fixture too small to reach the bound: {:?}",
            f
        );
        assert_eq!(
            r.rejects.len(),
            REJECT_LIST_MAX_PER_KIND,
            "the list must stop at the bound, not at the funnel's own total"
        );
        assert!(f.closes(), "capping the list must not touch the counters");
        // Score-sorted, so what survives the bound is the head of the queue —
        // the near-misses, not an arbitrary slice.
        let placed = r.landmarks.iter().find(|l| l.kind == key).unwrap().score;
        for e in &r.rejects {
            assert!(!(e.score > placed), "a reject out-scored the placement: {:?}", e);
        }
        for pair in r.rejects.windows(2) {
            assert!(!(pair[1].score > pair[0].score), "the retained head is not ranked");
        }
    }

    /// Protects: why `generate` refuses to seed a non-finite [`ManualIconMark`] into
    /// the icon field, measured rather than asserted: such a point **cannot
    /// block** (`fits` says `true`, every comparison against NaN being false)
    /// and yet **is reported as a conflict** by `nearest_conflict_sq`, whose
    /// NaN-hardened `!(d2 >= r * r)` admits it.
    ///
    /// The asymmetry is the hazard: a candidate turned away by some other
    /// ring would then take `Some(NaN)` from this one and report
    /// `needs_crowding: None` — "no setting clears this" — when the real ring
    /// that blocked it clears at a finite Crowding.
    #[test]
    fn a_nan_point_is_reported_as_a_conflict_by_nearest_conflict_sq() {
        // Protects: a NaN point cannot block (`fits`) yet is reported by `nearest_conflict_sq`,
        // which is why `generate` refuses to seed a non-finite icon.
        let mut b = Buckets::new(64, 48, false, 10.0);
        b.take(f64::NAN, f64::NAN);
        assert!(b.fits(1.0, 1.0, 5.0), "a NaN point must not block");
        let got = b.nearest_conflict_sq(1.0, 1.0, 5.0);
        assert!(
            got.is_some_and(|d| d.is_nan()),
            "the diagnostic sees a conflict the pass did not: {got:?}"
        );
    }

    /// Protects: `nearest_conflict_sq` must agree with `fits` on the question `fits`
    /// answers, or `needs_crowding` is measured against a ring the pass never
    /// applied. Asserted directly on `Buckets`, since the disagreement would be
    /// invisible in a placement count.
    #[test]
    fn nearest_conflict_agrees_with_fits_and_finds_the_nearest() {
        // Protects: `nearest_conflict_sq` agrees with `fits` and finds the nearest blocker.
        for world_wrap in [false, true] {
            let mut b = Buckets::new(64, 48, world_wrap, 10.0);
            b.take(20.0, 20.0);
            b.take(26.0, 20.0);
            // Outside both: fits, and no conflict.
            assert!(b.fits(50.0, 40.0, 5.0));
            assert_eq!(b.nearest_conflict_sq(50.0, 40.0, 5.0), None);
            // (32, 20) is 6 cells from one blocker and 12 from the other.
            //
            // **The radius has to admit BOTH**, or this asserts nothing: at
            // `r = 8` the far blocker is already outside the disc and gets
            // filtered before the comparison, so a version that keeps the
            // *farthest* conflict passes. Measured — that mutant survived this
            // test until `r` was raised to 13, which puts 12 and 6 both inside
            // and makes "nearest" a real choice.
            assert!(!b.fits(32.0, 20.0, 13.0));
            let d2 =
                b.nearest_conflict_sq(32.0, 20.0, 13.0).expect("a conflict was found by fits");
            assert!((d2 - 36.0).abs() < 1e-9, "took the far blocker: {}", d2);
            // And at a radius only the near one reaches, the far one must not
            // appear at all — the filter and the minimum are two rules.
            assert!(!b.fits(32.0, 20.0, 8.0));
            let near =
                b.nearest_conflict_sq(32.0, 20.0, 8.0).expect("the near blocker is inside 8");
            assert!((near - 36.0).abs() < 1e-9, "{}", near);
            // A zero radius excludes nothing, in both.
            assert!(b.fits(20.0, 20.0, 0.0));
            assert_eq!(b.nearest_conflict_sq(20.0, 20.0, 0.0), None);
        }
        // The wrap seam: a point at x=1 and a blocker at x=63 on a 64-wide
        // wrapped grid are 2 cells apart, not 62.
        let mut w = Buckets::new(64, 48, true, 10.0);
        w.take(63.0, 10.0);
        let d2 = w.nearest_conflict_sq(1.0, 10.0, 5.0).expect("the seam must conflict");
        assert!((d2 - 4.0).abs() < 1e-9, "the seam was measured the long way round: {}", d2);
    }

    /// Protects: a higher crowding places more landmarks (2.5 over 0.5).
    #[test]
    fn crowding_higher_packs_tighter() {
        let w = world(256, 192, 1000.0);
        let inp = inputs(&w, &[]);
        let sparse = LandmarkSettings { crowding: 0.5, ..Default::default() };
        let dense = LandmarkSettings { crowding: 2.5, ..Default::default() };
        let a = generate(&inp, &sparse, 2).landmarks.len();
        let b = generate(&inp, &dense, 2).landmarks.len();
        assert!(b > a, "crowding 2.5 placed {} and crowding 0.5 placed {}", b, a);
    }

    /// Protects: a crowding of 0 gives a finite regional radius, NaN falls back
    /// to 34 km, and a run with NaN crowding on the two-cone fixture still has a
    /// peak funnel that closes. A zero crowding is checked for the radius only,
    /// not run through `generate`.
    #[test]
    fn a_zero_or_nan_crowding_does_not_take_the_map_with_it() {
        let s_zero = LandmarkSettings { crowding: 0.0, ..Default::default() };
        assert!(s_zero.radius_km(LandmarkClass::Regional).is_finite());
        let s_nan = LandmarkSettings { crowding: f64::NAN, ..Default::default() };
        assert_eq!(s_nan.radius_km(LandmarkClass::Regional), 34.0);
        let (f, gw, gh, width) = two_cones();
        let mut inp = LandmarkInputs::new(&f, gw, gh, SEA, false, width);
        inp.peak_m = PEAK_M;
        let mut s = only_peaks(5);
        s.crowding = f64::NAN;
        let r = generate(&inp, &s, 1);
        assert!(r.funnel("peak").unwrap().closes());
    }

    /// Protects: turning cross-type competition off never places fewer landmarks, and funnels
    /// close either way.
    #[test]
    fn cross_type_competition_changes_the_answer() {
        let w = world(256, 192, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![("iron", w.iron.as_slice())];
        let inp = inputs(&w, &res);
        let on = LandmarkSettings { cross_type_competition: true, ..Default::default() };
        let off = LandmarkSettings { cross_type_competition: false, ..Default::default() };
        let a = generate(&inp, &on, 4);
        let b = generate(&inp, &off, 4);
        assert!(
            b.landmarks.len() >= a.landmarks.len(),
            "turning competition off should never place fewer: {} vs {}",
            b.landmarks.len(),
            a.landmarks.len()
        );
        for f in a.funnels.iter().chain(b.funnels.iter()) {
            assert!(f.closes(), "{}", f.kind);
        }
    }

    /// Protects: every placed pair is at least the smaller of their two class radii apart.
    #[test]
    fn a_placed_landmark_is_never_inside_its_own_exclusion_radius() {
        let w = world(256, 192, 1000.0);
        let inp = inputs(&w, &[]);
        let s = LandmarkSettings::default();
        let r = generate(&inp, &s, 8);
        assert!(r.landmarks.len() > 20);
        let cell_km = w.width_km / w.gw as f64;
        for (a, la) in r.landmarks.iter().enumerate() {
            for lb in r.landmarks.iter().skip(a + 1) {
                let d_km = ((la.x as f64 - lb.x as f64).powi(2)
                    + (la.y as f64 - lb.y as f64).powi(2))
                .sqrt()
                    * cell_km;
                // See `Buckets`: the rule is the candidate's own radius, so the
                // guarantee over an unordered pair is the smaller of the two.
                let sep = s.radius_km(la.class).min(s.radius_km(lb.class));
                assert!(
                    d_km >= sep - 1e-6,
                    "{} at ({},{}) and {} at ({},{}) are {:.2} km apart, under {:.2}",
                    la.kind,
                    la.x,
                    la.y,
                    lb.kind,
                    lb.x,
                    lb.y,
                    d_km,
                    sep
                );
            }
        }
    }

    // -- the hard constraints (§2.1, §7) ------------------------------------

    /// One straight channel running east across a 32 x 8 grid at 3.125 km per
    /// cell, with a single step of `step` field units between x = 15 and
    /// x = 16. Quantised on purpose: the whole grid is arithmetic, so what
    /// passes and what fails is decided by the constants under test rather
    /// than by a generated landscape.
    fn one_channel(step: f64, flow_mult: f64) -> (Vec<f32>, Vec<u8>, Vec<i32>, Vec<f32>, f64) {
        let (gw, gh, width_km) = (32usize, 8usize, 100.0f64);
        let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, width_km);
        let mut field = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                let mut h = 0.90 - 0.002 * x as f64;
                if x >= 16 {
                    h -= step;
                }
                field[y * gw + x] = h as f32;
            }
        }
        let mut chan = vec![0u8; gw * gh];
        let mut recv = vec![-1i32; gw * gh];
        let mut flow = vec![0f32; gw * gh];
        let row = 4 * gw;
        for x in 0..gw {
            chan[row + x] = 1;
            flow[row + x] = (thresh * flow_mult) as f32;
            if x + 1 < gw {
                recv[row + x] = (row + x + 1) as i32;
            }
        }
        (field, chan, recv, flow, width_km)
    }

    /// Test settings: only `waterfall` armed, at its default cap.
    fn only_waterfalls() -> LandmarkSettings {
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == "waterfall");
        }
        s
    }

    /// Runs the waterfall pass over `one_channel(step, flow_mult)` and returns the
    /// `waterfall` funnel, so a constraint test reads exact counts.
    fn run_one_channel(step: f64, flow_mult: f64) -> LandmarkFunnel {
        let (field, chan, recv, flow, width_km) = one_channel(step, flow_mult);
        let mut inp = LandmarkInputs::new(&field, 32, 8, SEA, false, width_km);
        inp.peak_m = PEAK_M;
        inp.channel = Some(&chan);
        inp.recv = Some(&recv);
        inp.flow = Some(&flow);
        let r = generate(&inp, &only_waterfalls(), 1);
        r.funnel("waterfall").cloned().expect("waterfall has a funnel")
    }

    /// Protects: each waterfall constraint is load-bearing: the step places one, half the
    /// flow, a gentle step and no step each place none, with exact counts.
    #[test]
    fn each_waterfall_constraint_is_load_bearing() {
        // A 414 m step on a channel carrying four times the channel threshold
        // is a waterfall, and exactly one cell in the grid is that step.
        let ok = run_one_channel(0.06, 4.0);
        assert_eq!(ok.candidates, 32, "every channel cell is a candidate");
        assert_eq!(ok.placed, 1, "the step should be the one waterfall");
        assert_eq!(ok.rejected_constraint, 31);
        assert!(ok.closes());

        // Same step, a channel carrying half the threshold: §7's flow term is
        // what rejects it. Nothing else changed.
        let dry = run_one_channel(0.06, 0.5);
        assert_eq!(dry.placed, 0, "a rill down a cliff is not a waterfall");
        assert_eq!(dry.rejected_constraint, 32);
        assert_eq!(dry.limit, LandmarkLimit::NoTerrain);
        assert!(dry.closes());

        // A 152 m step on the same channel: the drop clears
        // WATERFALL_MIN_DROP_M by nearly four times, and the gradient does not
        // clear WATERFALL_MIN_GRADIENT. Only the gradient can be rejecting it.
        let gentle = run_one_channel(0.02, 4.0);
        assert_eq!(gentle.placed, 0, "a 5 % reach is not a waterfall");
        assert_eq!(gentle.rejected_constraint, 32);
        assert!(gentle.closes());

        // No step at all: nothing to fall down.
        let flat = run_one_channel(0.0, 4.0);
        assert_eq!(flat.placed, 0);
        assert_eq!(flat.rejected_constraint, 32);
        assert_eq!(flat.limit, LandmarkLimit::NoTerrain);
    }

    // -- scoring ------------------------------------------------------------

    /// Protects: `norm_term` maps a term with no variation (equal values, or a
    /// single candidate) to 0.5 rather than 0, and a varied term to 0..1. The
    /// reason given below (a zero would send a single-candidate pool under the
    /// score floor) is not itself exercised here, only the 0.5.
    #[test]
    fn a_degenerate_term_is_neutral_rather_than_zero() {
        // `analysis::normalise` answers "no variation" with zeros, which would
        // send a single-candidate pool below the score floor and report a
        // landmark-free world as `no terrain`.
        let flat = vec![3.0f32; 4];
        assert_eq!(norm_term(&flat), vec![0.5f32; 4]);
        let one = vec![7.0f32];
        assert_eq!(norm_term(&one), vec![0.5f32]);
        let varied = norm_term(&[0.0f32, 1.0, 2.0]);
        assert_eq!(varied[0], 0.0);
        assert_eq!(varied[2], 1.0);
    }

    /// Protects: `weighted_sum` renormalises over present terms, so an absent one does not
    /// drag the score.
    #[test]
    fn an_absent_term_renormalises_instead_of_scoring_zero() {
        let terms_both: Vec<(&'static str, f64, Vec<f32>)> =
            vec![("a", 0.5, vec![0.0, 1.0]), ("b", 0.5, vec![0.0, 1.0])];
        let terms_one: Vec<(&'static str, f64, Vec<f32>)> =
            vec![("a", 0.5, vec![0.0, 1.0])];
        assert_eq!(weighted_sum(&terms_both, 2), weighted_sum(&terms_one, 2));
        assert_eq!(weighted_sum(&terms_one, 2)[1], 1.0);
    }

    /// Protects: without the stream-order raster confluences still place, and no order fact
    /// appears in their causal chains.
    #[test]
    fn dropping_the_strahler_field_still_places_confluences() {
        let w = world(256, 192, 1000.0);
        let mut with = inputs(&w, &[]);
        let a = generate(&with, &LandmarkSettings::default(), 6);
        with.order = None;
        let b = generate(&with, &LandmarkSettings::default(), 6);
        assert!(a.placed("river_confluence") > 0, "fixture has no confluences to test");
        assert!(
            b.placed("river_confluence") > 0,
            "dropping the order field silenced confluences entirely"
        );
        for l in b.landmarks.iter().filter(|l| l.kind == "river_confluence") {
            assert!((0.0..=1.0).contains(&l.score));
            assert!(
                !l.causal.iter().any(|s| s.contains("stream order")),
                "an order fact survived without the order field: {:?}",
                l.causal
            );
        }
    }

    /// Protects: importance varies across landmarks (spread over 0.05) rather than being a constant.
    #[test]
    fn importance_is_emergent_and_not_a_constant() {
        let w = world(256, 192, 1000.0);
        let res: Vec<(&str, &[f32])> = vec![("iron", w.iron.as_slice())];
        let inp = inputs(&w, &res);
        let r = generate(&inp, &LandmarkSettings::default(), 11);
        assert!(r.landmarks.len() > 4);
        let lo = r.landmarks.iter().map(|l| l.importance).fold(f64::INFINITY, f64::min);
        let hi = r.landmarks.iter().map(|l| l.importance).fold(f64::NEG_INFINITY, f64::max);
        assert!(hi - lo > 0.05, "importance is flat across {} landmarks", r.landmarks.len());
    }

    // -- the seed (§27) -----------------------------------------------------

    /// Protects: `landmark_seed` changes with each of its four inputs and is stable for equal ones.
    #[test]
    fn the_seed_depends_on_every_one_of_its_four_inputs() {
        let base = landmark_seed(1, 2, LandmarkClass::Regional, 1);
        assert_ne!(base, landmark_seed(2, 2, LandmarkClass::Regional, 1));
        assert_ne!(base, landmark_seed(1, 3, LandmarkClass::Regional, 1));
        assert_ne!(base, landmark_seed(1, 2, LandmarkClass::Local, 1));
        assert_ne!(base, landmark_seed(1, 2, LandmarkClass::Regional, 2));
        assert_eq!(base, landmark_seed(1, 2, LandmarkClass::Regional, 1));
    }

    // -- the store ----------------------------------------------------------

    /// Protects: the store holds a run, reports `caps_total`, and `invalidate` forgets it.
    #[test]
    fn the_store_retains_a_run_and_can_forget_it() {
        let w = world(192, 144, 1000.0);
        let inp = inputs(&w, &[]);
        let mut store = LandmarkStore::new();
        assert!(store.last.is_none(), "a store that has not run must say so");
        let placed = store.run(&inp, 21).landmarks.len();
        assert!(placed > 0);
        assert!(store.last.is_some());
        assert_eq!(store.caps_total(), kinds().iter().filter(|k| k.buildable).map(|k| k.default_cap as u64).sum::<u64>());
        store.invalidate();
        assert!(store.last.is_none());
    }

    /// Protects: family summaries' armed counts equal the buildable kinds per family and
    /// their placed counts sum to the landmark list.
    #[test]
    fn family_summaries_add_up_to_the_landmark_list() {
        let w = world(256, 192, 1000.0);
        let inp = inputs(&w, &[]);
        let s = LandmarkSettings::default();
        let r = generate(&inp, &s, 13);
        let mut total = 0usize;
        for fam in LandmarkFamily::all() {
            let (armed, placed) = r.family_summary(fam, &s);
            total += placed;
            let buildable = kinds().iter().filter(|k| k.family == fam && k.buildable).count();
            assert_eq!(armed, buildable, "{:?}", fam);
        }
        assert_eq!(total, r.landmarks.len());
    }

    // -- formatting ---------------------------------------------------------



    /// Protects: `thousands` groups with a narrow no-break space ("12 400") and handles 0 and negatives; as plain text the
    /// same number holds ordinary spaces.
    #[test]
    fn thousands_groups_the_way_the_design_writes_it() {
        assert_eq!(thousands(12400.0), "12\u{202f}400");
        assert_eq!(thousands(84.0), "84");
        assert_eq!(plain_numbers(&format!("local relief {}", fmt_m(-1240.0))), "local relief -1 240 m");
        assert_eq!(thousands(1000.0), "1\u{202f}000");
        assert_eq!(thousands(0.0), "0");
        assert_eq!(thousands(-1500.0), "-1\u{202f}500");
    }

    /// Protects: **The wire format, pinned.**
    ///
    /// These seven strings are a contract between three components written by
    /// three different passes: this crate emits them, `landmark_bridge.rs`
    /// forwards them into a `VarDictionary`, and
    /// `civilization_workspace.gd`'s `LM_LIMIT_WORD` / `LM_LIMIT_TIP` key off
    /// them to decide a row's wording, its tooltip, and — the one that matters
    /// — whether §2.2's accent is drawn.
    ///
    /// They shipped once spelled as display words (`"at cap"`, `"no terrain"`)
    /// and the shell compared against `"at_cap"`. Nothing failed loudly: the
    /// shell echoes an unrecognised token, so the row still read correctly
    /// while the accent and tooltip were dead. **No test caught it**, in either
    /// language, which is why this one exists — a rename here now fails here,
    /// rather than three files away and only under a probe that thinks to
    /// assert on styling.
    #[test]
    fn limit_tokens_are_the_wire_format_the_shell_keys_off() {
        // Protects: the seven limit tokens are the shell's wire format.
        assert_eq!(LandmarkLimit::AtCap.as_str(), "at_cap");
        assert_eq!(LandmarkLimit::Spacing.as_str(), "spacing");
        assert_eq!(LandmarkLimit::NoTerrain.as_str(), "no_terrain");
        assert_eq!(LandmarkLimit::Candidates.as_str(), "candidates");
        assert_eq!(LandmarkLimit::Disarmed.as_str(), "disarmed");
        assert_eq!(LandmarkLimit::NotBuildable.as_str(), "not_buildable");

        // Machine keys, so: no spaces, no capitals. A future variant added
        // without reading the above fails on this rather than on a silently
        // unstyled row.
        for t in [
            LandmarkLimit::AtCap.as_str(),
            LandmarkLimit::Spacing.as_str(),
            LandmarkLimit::NoTerrain.as_str(),
            LandmarkLimit::Candidates.as_str(),
            LandmarkLimit::Disarmed.as_str(),
            LandmarkLimit::NotBuildable.as_str(),
        ] {
            assert!(!t.contains(' '), "`{t}` is a wire key, not a display word");
            assert!(
                t.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "`{t}` must be lower_snake"
            );
        }
    }

    /// Protects: same argument for the class keys, which the shell reverse-looks-up in
    /// `landmark_set_class_radius` and uses to pick a row's `CON`/`REG`/`LOC`/
    /// `CUL` badge and its map-marker radius.
    #[test]
    fn class_tokens_are_the_wire_format_too() {
        // Protects: the four class tokens are the shell's wire format.
        assert_eq!(LandmarkClass::Continental.as_str(), "continental");
        assert_eq!(LandmarkClass::Regional.as_str(), "regional");
        assert_eq!(LandmarkClass::Local.as_str(), "local");
        assert_eq!(LandmarkClass::Cultural.as_str(), "cultural");
        // The index is what `class_radius_km: [f64; 4]` is ordered by, so it
        // must not drift from the string either.
        assert_eq!(LandmarkClass::Continental.index(), 0);
        assert_eq!(LandmarkClass::Regional.index(), 1);
        assert_eq!(LandmarkClass::Local.index(), 2);
        assert_eq!(LandmarkClass::Cultural.index(), 3);
    }

    /// Protects: `OUTSTANDING_WORK.md`'s *"Nothing tells the user a landmark result
    /// predates their icons"* row: `LandmarkStore::icon_placed_since_run`'s
    /// own bookkeeping, isolated from `generate`'s placement logic (that is
    /// what every other test in this file already exercises). A trivial 4x4
    /// flat field is enough — this test asserts on the flag, not on what
    /// `run` placed.
    #[test]
    fn icon_placed_since_run_tracks_commit_and_run_not_every_call() {
        // Protects: `icon_placed_since_run` tracks icon commits and runs, not every call.
        let field = vec![0.6f32; 16];
        let inputs = LandmarkInputs::new(&field, 4, 4, SEA, false, 40.0);
        let mut store = LandmarkStore::new();

        assert!(!store.icon_placed_since_run, "false before anything happened");
        assert!(store.last.is_none());

        store.run(&inputs, 1);
        assert!(!store.icon_placed_since_run, "a fresh run cannot predate anything");
        assert!(store.last.is_some());

        store.mark_icon_committed();
        assert!(store.icon_placed_since_run, "a committed placement after the run sets it");
        // Idempotent -- repeated commits (a brush stroke's several real
        // stamps) must not need a second read to matter.
        store.mark_icon_committed();
        assert!(store.icon_placed_since_run);

        store.run(&inputs, 1);
        assert!(!store.icon_placed_since_run, "re-running the pass clears it");

        // `invalidate()` (the world moved underneath it) also clears it: once
        // `last` is gone there is no standing result left to call stale.
        store.mark_icon_committed();
        assert!(store.icon_placed_since_run);
        store.invalidate();
        assert!(store.last.is_none());
        assert!(!store.icon_placed_since_run, "nothing left to predate once `last` is gone");
    }

    // -- Portage (M8 residual, 2026-10-17) -----------------------------------

    /// Two rivers either side of one divide, each running `len` cells to its
    /// own sea, their heads `gap` cells apart across the divide. 1 km cells
    /// (`width_km == gw`), so a cell count is a km figure. Built by hand —
    /// channel, receiver and order written directly — so every portage
    /// constraint can be reached one at a time: `ord` below
    /// `NAVIGABLE_ORDER` empties the domain, a short `len` fails the detour,
    /// a wide `gap` exceeds the carry, `sea_in_gap` floods the carry.
    ///
    /// Returns `(field, chan, recv, order, gw, gh)`. The heads sit on row
    /// `gh / 2`; west of the gap the river flows west, east of it east.
    fn two_basins(
        gap: usize,
        len: usize,
        ord: i16,
        sea_in_gap: bool,
    ) -> (Vec<f32>, Vec<u8>, Vec<i32>, Vec<i16>, usize, usize) {
        let gw = 2 * len + gap + 1;
        let gh = 9usize;
        let row = gh / 2;
        let (west_head, east_head) = (len, len + gap);
        let mut field = vec![0f32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                // Ocean in the first and last columns; land rising to the
                // divide between the two heads.
                let to_sea = x.min(gw - 1 - x) as f64;
                field[y * gw + x] =
                    if x == 0 || x == gw - 1 { 0.10 } else { (0.46 + 0.003 * to_sea) as f32 };
            }
        }
        if sea_in_gap {
            field[row * gw + (west_head + east_head) / 2] = 0.10;
        }
        let mut chan = vec![0u8; gw * gh];
        let mut recv = vec![-1i32; gw * gh];
        let mut order = vec![0i16; gw * gh];
        for x in 1..=west_head {
            let i = row * gw + x;
            chan[i] = 1;
            order[i] = ord;
            recv[i] = (i - 1) as i32;
        }
        for x in east_head..gw - 1 {
            let i = row * gw + x;
            chan[i] = 1;
            order[i] = ord;
            recv[i] = (i + 1) as i32;
        }
        (field, chan, recv, order, gw, gh)
    }

    /// Test settings: only `portage` armed, at its default cap.
    fn only_portages() -> LandmarkSettings {
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == "portage");
        }
        s
    }

    /// Runs the portage pass over `two_basins(..)` and returns the result.
    fn run_two_basins(gap: usize, len: usize, ord: i16, sea_in_gap: bool) -> LandmarkResult {
        let (field, chan, recv, order, gw, gh) = two_basins(gap, len, ord, sea_in_gap);
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, gw as f64);
        inp.peak_m = PEAK_M;
        inp.channel = Some(&chan);
        inp.recv = Some(&recv);
        inp.order = Some(&order);
        generate(&inp, &only_portages(), 1)
    }

    /// Protects: the positive case — two navigable heads 4 km apart in
    /// different basins, 29 km each from the sea, place exactly one
    /// portage, on the carry's midpoint (the divide), with the measured
    /// carry and round-by-water figures in its causal chain. Both heads
    /// are candidates; the second lands on the same midpoint and loses on
    /// spacing, so one landmark marks one carry.
    #[test]
    fn a_portage_carries_between_two_basins_at_the_divide() {
        let r = run_two_basins(4, 30, crate::river_class::NAVIGABLE_ORDER, false);
        let f = r.funnel("portage").expect("portage has a funnel");
        assert_eq!(f.candidates, 2, "both heads of navigation are candidates: {f:?}");
        assert_eq!(f.placed, 1, "one carry, one portage: {f:?}");
        let l = r.landmarks.iter().find(|l| l.kind == "portage").expect("a portage");
        assert_eq!((l.x, l.y), (32, 4), "the landmark sits on the carry, not a landing");
        let chain = l.causal.join(" | ");
        assert!(chain.contains("a carry of 4 km between two river basins"), "{chain}");
        // 29 km down each river to its last cell before the sea.
        assert!(chain.contains("at least 58 km round by water"), "{chain}");
    }

    /// Protects: the basin test is load-bearing. Re-routing the east river
    /// to drain west through the gap into the west river's outlet leaves
    /// navigable channel on both sides of the old divide, all in one
    /// basin, and nothing is placed.
    #[test]
    fn one_basin_is_not_a_portage() {
        let (field, mut chan, mut recv, mut order, gw, gh) =
            two_basins(4, 30, crate::river_class::NAVIGABLE_ORDER, false);
        let row = gh / 2;
        for x in 31..gw - 1 {
            let i = row * gw + x;
            recv[i] = (i - 1) as i32;
            chan[i] = 1;
            order[i] = crate::river_class::NAVIGABLE_ORDER;
        }
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, gw as f64);
        inp.peak_m = PEAK_M;
        inp.channel = Some(&chan);
        inp.recv = Some(&recv);
        inp.order = Some(&order);
        let r = generate(&inp, &only_portages(), 1);
        assert_eq!(r.placed("portage"), 0, "{:?}", r.funnel("portage"));
    }

    /// Protects: each portage rejection against the positive fixture, and each
    /// numeric bound from both sides. Water below navigable order is no domain at
    /// all (0 candidates). Sea in the gap floods the carry (that case sets the
    /// midpoint cell, so it trips the ocean test and the midpoint test together;
    /// `the_ocean_test_and_the_midpoint_test_each_refuse_on_their_own` separates
    /// them). Then the two numbers, as literals rather than against their
    /// constants: a 20 km carry places and a 21 km one does not
    /// (`PORTAGE_MAX_CARRY_KM`), and over a 20 km carry 116 km round places while
    /// 114 km does not, the 28 / 4.9 ~ 5.714 ratio landing at 114.3 km between
    /// them (`PORTAGE_MIN_DETOUR_RATIO`). The ratio is also probed over a 4 km
    /// carry (22 km refused, 24 km placed). Every reject still counts both heads
    /// as candidates lost to a constraint.
    #[test]
    fn each_portage_constraint_is_load_bearing() {
        let nav = crate::river_class::NAVIGABLE_ORDER;
        let low = run_two_basins(4, 30, nav - 1, false);
        let f = low.funnel("portage").unwrap();
        assert_eq!((f.candidates, f.placed), (0, 0), "below navigable order: {f:?}");
        // `len` cells of river is `len - 1` km down to the last cell before
        // the sea, so round = 2 (len - 1).
        for (what, r) in [
            ("sea in the gap", run_two_basins(4, 30, nav, true)),
            ("21 km carry", run_two_basins(21, 70, nav, false)),
            ("114 km round over 20 km", run_two_basins(20, 58, nav, false)),
            ("22 km round over 4 km", run_two_basins(4, 12, nav, false)),
        ] {
            let f = r.funnel("portage").unwrap();
            assert_eq!(f.placed, 0, "{what}: {f:?}");
            assert_eq!(f.candidates, 2, "{what}: both heads still enter the funnel: {f:?}");
            assert_eq!(f.rejected_constraint, 2, "{what}: {f:?}");
        }
        for (what, r) in [
            ("20 km carry, 138 km round", run_two_basins(20, 70, nav, false)),
            ("116 km round over 20 km", run_two_basins(20, 59, nav, false)),
            ("24 km round over 4 km", run_two_basins(4, 13, nav, false)),
        ] {
            assert_eq!(r.placed("portage"), 1, "{what}: {:?}", r.funnel("portage"));
        }
    }

    /// Protects: the two carry constraints separately, each on a fixture
    /// the other passes (a mutation run found the shared "sea in the gap"
    /// case killed neither alone). A 6 km carry with one ocean cell beside
    /// the west landing, not at the midpoint: refused by the ocean test.
    /// The same carry with no ocean but a lake at the midpoint (water mask
    /// 2, neither land nor ocean): refused by the midpoint test only.
    #[test]
    fn the_ocean_test_and_the_midpoint_test_each_refuse_on_their_own() {
        let nav = crate::river_class::NAVIGABLE_ORDER;
        let (len, gap) = (40usize, 6usize);
        let run = |field: &[f32], water: Option<&[u8]>, chan: &[u8], recv: &[i32], order: &[i16], gw: usize, gh: usize| {
            let mut inp = LandmarkInputs::new(field, gw, gh, SEA, false, gw as f64);
            inp.peak_m = PEAK_M;
            inp.channel = Some(chan);
            inp.recv = Some(recv);
            inp.order = Some(order);
            inp.water = water;
            generate(&inp, &only_portages(), 1).placed("portage")
        };
        let (field, chan, recv, order, gw, gh) = two_basins(gap, len, nav, false);
        let row = gh / 2;
        assert_eq!(run(&field, None, &chan, &recv, &order, gw, gh), 1, "the control places");
        let mut sea = field.clone();
        sea[row * gw + len + 1] = 0.10;
        assert_eq!(run(&sea, None, &chan, &recv, &order, gw, gh), 0, "an ocean cell in the carry");
        let mut water: Vec<u8> = field.iter().map(|h| if (*h as f64) < SEA { 1 } else { 0 }).collect();
        water[row * gw + len + gap / 2] = 2;
        assert_eq!(run(&field, Some(&water), &chan, &recv, &order, gw, gh), 0, "a lake at the midpoint");
    }

    /// Protects: navigability is never guessed from flow — with no order
    /// raster the kind is `NoTerrain` with zero candidates, not a run over
    /// every channel.
    #[test]
    fn portage_degrades_without_strahler_order() {
        let (field, chan, recv, _order, gw, gh) =
            two_basins(4, 30, crate::river_class::NAVIGABLE_ORDER, false);
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, gw as f64);
        inp.channel = Some(&chan);
        inp.recv = Some(&recv);
        let r = generate(&inp, &only_portages(), 1);
        let f = r.funnel("portage").unwrap();
        assert_eq!(f.candidates, 0);
        assert_eq!(f.limit, LandmarkLimit::NoTerrain);
    }

    /// Protects: `drainage_basins` on a broken tree — a two-cell receiver
    /// cycle on the west river — terminates rather than looping forever (a
    /// hang on Godot's worker thread), and the run still completes.
    #[test]
    fn a_receiver_cycle_ends_a_basin_walk_instead_of_hanging() {
        let (field, chan, mut recv, order, gw, gh) =
            two_basins(4, 30, crate::river_class::NAVIGABLE_ORDER, false);
        let row = gh / 2;
        let (a, b) = (row * gw + 10, row * gw + 11);
        recv[a] = b as i32;
        recv[b] = a as i32;
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, gw as f64);
        inp.channel = Some(&chan);
        inp.recv = Some(&recv);
        inp.order = Some(&order);
        let r = generate(&inp, &only_portages(), 1);
        assert!(r.funnel("portage").is_some());
    }

    /// Protects: Portage places on real generated worlds, not only on the
    /// hand-built fixture — the `UNWIRED_FUNCTIONS.md` failure of a flag
    /// flipped to buildable on a kind that never fires. Prints each seed's
    /// funnel, the measurement behind the constants.
    #[test]
    fn portages_place_on_a_world_generate_terrain_really_made() {
        let mut total = 0;
        for seed in [24601, 483920, 71077345] {
            let r = real_world(256, 192, seed);
            let pairs = real_resource_pairs(&r.resources);
            let inp = real_inputs(&r, &pairs);
            let out = generate(&inp, &only_portages(), 7);
            let f = out.funnel("portage").unwrap();
            println!("seed {seed}: portage {f:?}");
            for l in out.landmarks.iter().filter(|l| l.kind == "portage") {
                println!("  ({}, {}) {}", l.x, l.y, l.causal.join(" | "));
                assert!(r.ws.field[l.y * r.gw + l.x] as f64 >= r.sea, "a portage on the sea");
            }
            total += f.placed;
        }
        assert!(total > 0, "no portage on three real worlds");
    }

    // -- Abandoned settlement and Ancient road (2026-10-17) -------------------

    /// A settlement record with a stable id, for the history tests: whole-cell
    /// position, population, name. The fields the history read and the two
    /// pools touch; the rest are the neutral placement values.
    fn named(tid: u64, x: usize, y: usize, pop: u32, name: &str) -> crate::NamedSettlement {
        crate::NamedSettlement {
            tid,
            placement: crate::SettlementPlacement {
                x,
                y,
                suit: 0.0,
                faction: 1,
                capital: false,
                kind: crate::SettlementKind::Town,
                coastal: false,
            },
            name: name.into(),
            pop,
        }
    }

    /// One recorded year holding `settlements` and `ways`, with an empty
    /// territory key frame (the history read never looks at territory).
    fn year(
        y: i64,
        settlements: Vec<crate::NamedSettlement>,
        ways: Vec<crate::Way>,
    ) -> crate::timeline::TimelineSnapshot {
        crate::timeline::TimelineSnapshot {
            year: y,
            territory: crate::timeline::TerritoryFrame::Key(Vec::new()),
            settlements,
            ways,
            collapse_flags: BTreeMap::new(),
            record: Default::default(),
        }
    }

    /// `straight`, with a stable id and a hidden flag.
    fn way_tid(tid: u64, a: (usize, usize), b: (usize, usize), hidden: bool) -> crate::Way {
        let mut w = straight(a, b, crate::WayType::Road);
        w.tid = tid;
        w.hidden = hidden;
        w
    }

    /// Protects: `LandmarkHistory::from_timeline`'s whole contract, each
    /// clause by its own record. Live year 25. tid 5 was recorded in 10 and
    /// 20 (moved between them) and is gone: former, at its year-20 place.
    /// tid 6 appears only in year 30, after the cursor: not history. tid 7
    /// is live: not former. tid 0 is unassigned: skipped. Way 50 is gone:
    /// former. Way 51 was hidden when recorded: skipped. Way 52 is live
    /// only as a hidden way: still present. Output in tid order.
    #[test]
    fn history_is_what_an_earlier_year_had_and_the_live_world_lacks() {
        let timeline = vec![
            year(30, vec![named(6, 9, 9, 50, "Later")], vec![]),
            year(
                10,
                vec![named(5, 1, 1, 100, "Old"), named(7, 3, 3, 10, "Kept"), named(0, 4, 4, 10, "")],
                vec![way_tid(50, (0, 0), (5, 0), false), way_tid(52, (0, 1), (5, 1), false)],
            ),
            year(
                20,
                vec![named(5, 2, 2, 80, "Old"), named(7, 3, 3, 10, "Kept")],
                vec![way_tid(50, (0, 0), (6, 0), false), way_tid(51, (0, 2), (5, 2), true)],
            ),
        ];
        let live_s = vec![named(7, 3, 3, 10, "Kept")];
        let live_w = vec![way_tid(52, (0, 1), (5, 1), true)];
        let h = LandmarkHistory::from_timeline(&timeline, 25, &live_s, &live_w);
        assert_eq!(h.now_year, 25);
        assert_eq!(
            h.settlements,
            vec![FormerSettlement {
                tid: 5,
                x: 2,
                y: 2,
                name: "Old".into(),
                last_year: 20,
                population: 80.0
            }]
        );
        assert_eq!(h.ways.len(), 1, "{:?}", h.ways);
        assert_eq!((h.ways[0].way.tid, h.ways[0].last_year), (50, 20));
        assert_eq!(h.ways[0].way.pts[1], (6.0, 0.0), "the latest recording's course");
        // The live year's own recording is the present, not history: at year
        // 30 tid 6 is not former. At 31 it is.
        let at_30 = LandmarkHistory::from_timeline(&timeline, 30, &live_s, &live_w);
        assert_eq!(at_30.settlements.iter().map(|s| s.tid).collect::<Vec<_>>(), vec![5]);
        let later = LandmarkHistory::from_timeline(&timeline, 31, &live_s, &live_w);
        let tids: Vec<u64> = later.settlements.iter().map(|s| s.tid).collect();
        assert_eq!(tids, vec![5, 6]);
    }

    /// Settings with only `key` armed, at its default cap.
    fn only(key: &str) -> LandmarkSettings {
        let mut s = LandmarkSettings::default();
        for k in kinds() {
            s.set_armed(k.key, k.key == key);
        }
        s
    }

    /// Protects: Abandoned settlement's domain and both constraints, sampled on
    /// either side of the 5 km clearance (`ABANDONED_CLEAR_KM`), not at it. On
    /// the 4 km-cell flat world with one live town at (64, 32): a former site 2
    /// cells (8 km) away places; one 1 cell (4 km) away is inside the clearance
    /// and is refused; one off the grid and one whose cell is now sea are
    /// refused. The chain names the place and its last year.
    #[test]
    fn an_abandoned_settlement_is_a_former_site_nobody_lives_near() {
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let sites = [LandmarkSite { x: 64, y: 32, population: 1000.0 }];
        let hist = LandmarkHistory {
            now_year: 100,
            settlements: vec![
                FormerSettlement { tid: 1, x: 66, y: 32, name: "Gone".into(), last_year: 90, population: 400.0 },
                FormerSettlement { tid: 2, x: 64, y: 33, name: "Absorbed".into(), last_year: 90, population: 900.0 },
                FormerSettlement { tid: 3, x: 999, y: 32, name: "Nowhere".into(), last_year: 90, population: 900.0 },
                FormerSettlement { tid: 4, x: 100, y: 10, name: "Drowned".into(), last_year: 90, population: 900.0 },
            ],
            ways: vec![],
            ruins: vec![],
        };
        // The drowned site's cell is sea now.
        let mut field = field;
        field[10 * gw + 100] = 0.10;
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.settlements = &sites;
        inp.history = Some(&hist);
        let r = generate(&inp, &only("abandoned_settlement"), 1);
        let f = r.funnel("abandoned_settlement").unwrap();
        assert_eq!((f.candidates, f.rejected_constraint, f.placed), (4, 3, 1), "{f:?}");
        let l = r.landmarks.iter().find(|l| l.kind == "abandoned_settlement").unwrap();
        assert_eq!((l.x, l.y), (66, 32));
        let chain = l.causal.join(" | ");
        assert!(chain.contains("Gone stood here until 90"), "{chain}");
        assert!(chain.contains("nearest settlement now 8 km"), "{chain}");
    }

    /// Protects: Ancient road's placement rule and its one constraint. A
    /// former road (20, 10) -> (60, 10) whose middle third is under a live
    /// road gets its mark on the old course, off the live road, at the
    /// abandoned cell nearest its half-way point (x = 40 is live, so the
    /// nearest free cell is where the live stretch ends). A former road
    /// entirely under a live one is refused. Without a history both
    /// ancient-road and abandoned-settlement are `NoTerrain`.
    #[test]
    fn an_ancient_road_is_marked_on_its_old_course_off_every_live_road() {
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let live = [straight((33, 10), (47, 10), crate::WayType::Road), straight((10, 40), (60, 40), crate::WayType::Road)];
        let hist = LandmarkHistory {
            now_year: 100,
            settlements: vec![],
            ways: vec![
                FormerWay { way: way_tid(9, (20, 10), (60, 10), false), last_year: 80 },
                FormerWay { way: way_tid(10, (20, 40), (50, 40), false), last_year: 80 },
            ],
            ruins: vec![],
        };
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.ways = &live;
        inp.history = Some(&hist);
        let r = generate(&inp, &only("ancient_road"), 1);
        let f = r.funnel("ancient_road").unwrap();
        assert_eq!((f.candidates, f.rejected_constraint, f.placed), (2, 1, 1), "{f:?}");
        let l = r.landmarks.iter().find(|l| l.kind == "ancient_road").unwrap();
        assert_eq!(l.y, 10);
        assert!(!(33..=47).contains(&l.x), "marked on a road still travelled: {}", l.x);
        assert!(l.x == 32 || l.x == 48, "not the free cell nearest half-way: {}", l.x);
        assert!(l.causal.join(" | ").contains("a road last recorded in 80"), "{:?}", l.causal);

        let bare = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        let s = LandmarkSettings::default();
        let r = generate(&bare, &s, 1);
        for key in ["ancient_road", "abandoned_settlement"] {
            let f = r.funnel(key).unwrap();
            assert_eq!((f.candidates, f.limit), (0, LandmarkLimit::NoTerrain), "{key}: {f:?}");
        }
    }

    // -- GF-6: cave and spring read GF-5 (`GEOLOGY_FIRST_SCOPE.md` §4.11) --

    /// A hand-built [`KarstView`]: limestone exposed everywhere, no spring
    /// line, single-layer columns, and `diss(i)` metres of dissolution.
    /// A [`RockView`] that is granite (`s` 0.85) where `granite(i)` and shale
    /// (`s` 0.30) elsewhere, with no knickpoints (the processes-off reason).
    /// §2.3's own values, as literals, so a change to the table does not
    /// silently move these fixtures.
    fn rock_fixture(gw: usize, gh: usize, granite: impl Fn(usize) -> bool) -> RockView {
        use cartalith_terrain::geology::Rock;
        let g: Vec<bool> = (0..gw * gh).map(granite).collect();
        RockView {
            gw,
            gh,
            strength: g.iter().map(|&b| if b { 0.85 } else { 0.30 }).collect(),
            exposed: g.iter().map(|&b| if b { Rock::Granite as u8 } else { Rock::Shale as u8 }).collect(),
            knickpoints: None,
            knick_absent: Some(rock_view::KNICK_PROCESSES_OFF),
        }
    }

    /// Test helper: a karst view of all-limestone ground with no spring lines and no buried layer, whose per-cell dissolution depth is `diss(cell index)`, metres.
    fn karst_fixture(gw: usize, gh: usize, diss: impl Fn(usize) -> f32) -> KarstView {
        let n = gw * gh;
        KarstView {
            gw,
            gh,
            dissolution_m: (0..n).map(diss).collect(),
            spring_line: vec![false; n],
            exposed: vec![cartalith_terrain::geology::Rock::Limestone as u8; n],
            substrate: vec![cartalith_terrain::geology::NO_LAYER; n],
        }
    }

    /// 128 x 64 at 512 km with one round hill (0.05 normalised high, about
    /// 345 m at the default 4000 m peak and sea 0.42) centred at (32, 32), the
    /// rest flat at 0.60.
    fn hill(gw: usize, gh: usize) -> Vec<f32> {
        (0..gw * gh)
            .map(|i| {
                let (dx, dy) = ((i % gw) as f64 - 32.0, (i / gw) as f64 - 32.0);
                (0.60 + 0.05 * (-(dx * dx + dy * dy) / 50.0).exp()) as f32
            })
            .collect()
    }

    /// Protects: cave's three rules: (1) without the view it reports
    /// `NoTerrain` with no candidates; (2) on flat dissolving ground every
    /// candidate fails the 40 m relief minimum (mutating
    /// `CAVE_MIN_RELIEF_M` to 0 places caves there and turns this red); (3)
    /// on a hill whose east half alone dissolves, caves are placed and every
    /// one is on the dissolving half (dropping the dissolution test from the
    /// domain turns this red).
    #[test]
    fn a_cave_needs_dissolving_rock_and_a_face_with_relief() {
        let (gw, gh, width_km) = (128usize, 64usize, 512.0f64);
        let field = flat(gw, gh);
        let bare = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        let f = generate(&bare, &only("cave"), 1).funnel("cave").unwrap().clone();
        assert_eq!((f.candidates, f.placed, f.limit), (0, 0, LandmarkLimit::NoTerrain), "{f:?}");

        let all = karst_fixture(gw, gh, |_| 5.0);
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.karst = Some(&all);
        let f = generate(&inp, &only("cave"), 1).funnel("cave").unwrap().clone();
        assert!(f.candidates > 0, "{f:?}");
        assert_eq!((f.rejected_constraint, f.placed, f.limit), (f.candidates, 0, LandmarkLimit::NoTerrain), "{f:?}");

        let field = hill(gw, gh);
        let east = karst_fixture(gw, gh, |i| if i % gw >= 32 { 5.0 } else { 0.0 });
        let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, width_km);
        inp.karst = Some(&east);
        let r = generate(&inp, &only("cave"), 1);
        let caves: Vec<_> = r.landmarks.iter().filter(|l| l.kind == "cave").collect();
        assert!(!caves.is_empty(), "{:?}", r.funnel("cave"));
        for l in caves {
            assert!(l.x >= 32, "a cave at x {} where nothing dissolves", l.x);
            assert_eq!(l.causal[0], "Limestone the karst model dissolves, 5.0 m at this cell");
        }
        // A view for another grid reads as absent.
        let wrong = karst_fixture(gw / 2, gh, |_| 5.0);
        inp.karst = Some(&wrong);
        let f = generate(&inp, &only("cave"), 1).funnel("cave").unwrap().clone();
        assert_eq!((f.candidates, f.limit), (0, LandmarkLimit::NoTerrain), "{f:?}");
    }

    /// Protects: pins GF-6's scoring weights by literal, so a changed judgement is a
    /// visible change: spring with the spring line scales the old three by
    /// 0.70 and gives the contact 0.30; cave is 0.45 / 0.30 / 0.25; the
    /// relief minimum is 40 m. Each sums to 1.
    #[test]
    fn the_gf6_weights_are_the_recorded_judgements() {
        let w = |t: &[(&str, f64)]| t.iter().map(|(_, w)| *w).collect::<Vec<_>>();
        assert_eq!(w(&SPRING_TERMS_KARST), vec![0.28, 0.21, 0.21, 0.30]);
        assert_eq!(w(&CAVE_TERMS), vec![0.45, 0.30, 0.25]);
        assert_eq!(CAVE_MIN_RELIEF_M, 40.0);
        for (old, new) in SPRING_TERMS.iter().zip(&SPRING_TERMS_KARST) {
            assert_eq!(old.0, new.0);
            assert!((old.1 * 0.70 - new.1).abs() < 1e-12, "{} not scaled by 0.70", old.0);
        }
        for t in [&SPRING_TERMS_KARST[..], &CAVE_TERMS[..]] {
            assert!((w(t).iter().sum::<f64>() - 1.0).abs() < 1e-12);
        }
    }

    /// Protects: rock formation reads only the rock view since GF-6: without it, or
    /// with one for another grid, it is `NoTerrain` with no candidates, and
    /// it never falls back to `resistance_field`.
    #[test]
    fn rock_formation_refuses_without_the_rock_view() {
        // Protects: the honest refusal (GEOLOGY_FIRST_SCOPE.md §4.11): no
        // column, no rock formation, and a mis-sized view reads as absent.
        let w = world(256, 192, 1000.0);
        let mut inp = inputs(&w, &[]);
        inp.rock = None;
        let f = generate(&inp, &only("rock_formation"), 5).funnel("rock_formation").unwrap().clone();
        assert_eq!((f.candidates, f.placed, f.limit), (0, 0, LandmarkLimit::NoTerrain), "{f:?}");
        let wrong = rock_fixture(w.gw / 2, w.gh, |_| true);
        inp.rock = Some(&wrong);
        let f = generate(&inp, &only("rock_formation"), 5).funnel("rock_formation").unwrap().clone();
        assert_eq!((f.candidates, f.limit), (0, LandmarkLimit::NoTerrain), "{f:?}");
        // And the fixture's own outcrop places, naming the rock.
        let r = generate(&inputs(&w, &[]), &LandmarkSettings { cross_type_competition: false, ..only("rock_formation") }, 5);
        let l = r.landmarks.iter().find(|l| l.kind == "rock_formation").expect("the outcrop places");
        assert_eq!(l.causal[0], "Granite / granitoid, standing proud of weaker rock around it");
        assert_eq!(l.causal[1], "rock strength 0.85 against 0.30 nearby");
    }

    /// Protects: the strength floor (0.55 on `s`) is a constraint of its own: a weak
    /// outcrop standing proud of weaker ground (tuff, `s` 0.35, in
    /// unconsolidated material, 0.10: a contrast of 0.25, above the 0.20
    /// minimum) is refused, while the same geometry in granite places.
    #[test]
    fn a_weak_outcrop_in_weaker_ground_is_not_a_rock_formation() {
        // Protects: `ROCK_FORMATION_MIN_RESISTANCE` is applied to `s`
        // (dropping the floor places the tuff outcrop and goes red).
        use cartalith_terrain::geology::Rock;
        let w = world(256, 192, 1000.0);
        let s = LandmarkSettings { cross_type_competition: false, ..only("rock_formation") };
        let mut weak = w.rock.clone();
        for i in 0..weak.strength.len() {
            let granite = weak.exposed[i] == Rock::Granite as u8;
            weak.strength[i] = if granite { 0.35 } else { 0.10 };
            weak.exposed[i] = if granite { Rock::Tuff as u8 } else { Rock::Unconsolidated as u8 };
        }
        let mut inp = inputs(&w, &[]);
        inp.rock = Some(&weak);
        let r = generate(&inp, &s, 5);
        let f = r.funnel("rock_formation").unwrap();
        assert_eq!(f.placed, 0, "a tuff outcrop placed: {f:?}");
        assert!(f.rejected_constraint > 0, "{f:?}");
        assert!(generate(&inputs(&w, &[]), &s, 5).placed("rock_formation") > 0, "the granite outcrop must place");
    }

    /// Protects: waterfall with knickpoints (GF-6, §4.7/§4.11): the domain and the
    /// constraints do not change, only the score and the facts. Knickpoints
    /// on every channel cell except the rock-blind placements' own pull
    /// placements onto them (the fixture's 18 passing candidates sit in a few
    /// clusters, so the spacing-rejected neighbours are what can move), and
    /// each one placed there names the rocks.
    #[test]
    fn a_waterfall_on_a_knickpoint_outranks_one_off_it() {
        // Protects: the knickpoint term is read (removing it, or zeroing its
        // weight, leaves the rock-blind ranking, so nothing lands on a
        // knickpoint and this goes red), and it never admits a candidate the
        // constraints refuse.
        let w = world(256, 192, 1000.0);
        let s = LandmarkSettings { cross_type_competition: false, ..only("waterfall") };
        let base = generate(&inputs(&w, &[]), &s, 9);
        let f0 = base.funnel("waterfall").unwrap().clone();
        let placed0: Vec<(i64, i64)> =
            base.landmarks.iter().filter(|l| l.kind == "waterfall").map(|l| (l.x as i64, l.y as i64)).collect();
        assert!(!placed0.is_empty() && f0.candidates > f0.placed, "the fixture must leave candidates unplaced: {f0:?}");
        let far = |i: usize| {
            let (x, y) = ((i % w.gw) as i64, (i / w.gw) as i64);
            placed0.iter().all(|&(px, py)| (px, py) != (x, y))
        };
        let mut view = rock_fixture(w.gw, w.gh, |_| false);
        view.knickpoints = Some((0..w.gw * w.gh).map(|i| w.chan[i] != 0 && far(i)).collect());
        view.knick_absent = None;
        let mut inp = inputs(&w, &[]);
        inp.rock = Some(&view);
        let r = generate(&inp, &s, 9);
        let f1 = r.funnel("waterfall").unwrap().clone();
        assert_eq!((f1.candidates, f1.rejected_constraint), (f0.candidates, f0.rejected_constraint), "the domain moved");
        let on: Vec<_> = r
            .landmarks
            .iter()
            .filter(|l| l.kind == "waterfall" && l.causal[0].starts_with("where the river leaves"))
            .collect();
        println!("waterfall {f0:?} -> {f1:?}, on a knickpoint {}, knick cells {}", on.len(), view.knickpoints.as_ref().unwrap().iter().filter(|&&b| b).count());
        assert!(!on.is_empty(), "no waterfall moved onto a knickpoint");
        for l in on {
            assert_eq!(l.causal[0], "where the river leaves Shale / mudstone for weaker Shale / mudstone");
        }
    }

    /// Protects: pins GF-6's rock weights and kept thresholds by literal: waterfall
    /// with knickpoints scales the old four by 0.70 and gives the knickpoint
    /// 0.30; rock formation keeps 0.55 and 0.20, now on `s`.
    #[test]
    fn the_gf6_rock_weights_are_the_recorded_judgements() {
        let w = |t: &[(&str, f64)]| t.iter().map(|(_, w)| *w).collect::<Vec<_>>();
        assert_eq!(w(&WATERFALL_TERMS_ROCK), vec![0.245, 0.21, 0.14, 0.105, 0.30]);
        for (old, new) in WATERFALL_TERMS.iter().zip(&WATERFALL_TERMS_ROCK) {
            assert_eq!(old.0, new.0);
            assert!((old.1 * 0.70 - new.1).abs() < 1e-12, "{} not scaled by 0.70", old.0);
        }
        assert!((w(&WATERFALL_TERMS_ROCK).iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert_eq!(ROCK_FORMATION_MIN_RESISTANCE, 0.55);
        assert_eq!(ROCK_FORMATION_MIN_CONTRAST, 0.20);
        assert_eq!(ROCK_FORMATION_KEY_S_PER_UNIT, 1.0e6);
        assert_eq!(ROCK_FORMATION_KEY_TPI_M, 9_999.0);
    }

    // M8 residual and M9 temporal kinds (2026-11-12): shares this module's fixtures.
    include!("landmark/m9_tests.rs");

    // M8's two geographic kinds (2026-11-30): Saddle and River crossing.
    include!("landmark/m8_geo_tests.rs");

    // The raised cultural kinds (Ruling IW, 2026-12-05): Temple, Tomb, Monument, Pilgrimage site.
    include!("landmark/raised_kinds_tests.rs");
}
