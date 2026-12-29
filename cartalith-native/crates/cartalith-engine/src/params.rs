//! The generation-parameter table: one flat, dotted-key namespace over
//! `crate::WorldParams` and its eight sub-structs.
//!
//! Deliberately **free of any `godot` dependency** so it can be unit-tested
//! under a plain `cargo test` (`cartalith-godot/tests/params_mapping.rs`) —
//! `cartalith-godot`'s `lib.rs` owns the thin `Variant` <-> [`Value`]
//! conversion and nothing else.
//!
//! ## Why one flat table rather than ~58 individual `#[func]` setters
//!
//! `GUI_FEATURE_PARITY_SCOPE.md`'s own "honest size statement" counts
//! "~60-80 individual stage sliders" as the largest single piece of the
//! parity effort. Emitting one `#[func]` per field would make the GDScript
//! side hardcode 58 names, 58 ranges, 58 steps and 58 labels a second time —
//! the exact duplication that lets a slider silently drift from the range the
//! reference actually shipped. Instead the table below is the single source of
//! truth for *what* each parameter is, and the GUI builds its dialogs from
//! [`PARAMS`] via `get_param_info()`. Adding a parameter is one row here, and
//! no GDScript change at all.
//!
//! ## Ranges are the reference's own, not invented
//!
//! Every [`ParamSpec::min`]/[`max`](ParamSpec::max)/[`step`](ParamSpec::step)
//! for a parameter with a non-empty [`ParamSpec::reference_control`] is the
//! real reachable range of that control in `reference/Cartalith Gen1
//! v2.10.html`, converted through that control's own `tparam`/`cparam`/
//! `eparam`/`bind` mapping function (e.g. the `alpha` slider is `0..100`
//! raw and maps `v => v/100*1.2`, so this table carries `0.0..1.2` with a
//! step of `0.012`). `GENERATION_PARAMETERS.md` records the raw slider
//! range and the mapping alongside each row. A row with an empty
//! `reference_control` is a parameter the reference never surfaced as a
//! user control — its range is this port's own judgement, flagged as such
//! rather than presented as parity.

use crate::staleness::PipelineStage;
use crate::WorldParams;

/// What a parameter's value *is*, for the GUI's control-type choice and for
/// this module's own type checking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A checkbox. Only a real boolean is accepted — see [`set`].
    Bool,
    /// A whole number (`SpinBox`/integer slider). Stored as an integer field
    /// on `WorldParams`; a fractional input is rounded, not rejected.
    Int,
    /// A continuous slider.
    Float,
}

impl Kind {
    /// The name the GUI sees for this kind: `"bool"`, `"int"` or `"float"`. These strings
    /// are an API contract with the GDScript that picks a control; never rename one.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::Int => "int",
            Kind::Float => "float",
        }
    }
}

/// A single parameter value crossing the GDScript boundary, already reduced
/// to the two shapes `WorldParams` actually stores.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Num(f64),
}

/// What [`set`] did with a value. Reported back to GDScript per key so a
/// dialog can echo the *actual* stored value rather than assuming its own
/// widget won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Stored exactly as given.
    Applied,
    /// Stored, but adjusted to the parameter's valid range (or rounded to a
    /// whole number for [`Kind::Int`]). Never silently: the caller gets the
    /// key back in `set_params()`'s `"clamped"` list.
    Clamped,
    /// Not stored at all — unknown key, or a value whose type can't be
    /// coerced to this parameter's [`Kind`].
    Rejected,
}

/// One row of the parameter table.
pub struct ParamSpec {
    /// The dotted key GDScript uses, e.g. `"tect.plates"`. Mirrors the
    /// `WorldParams` field path exactly, so a reader of either side can find
    /// the other without a lookup table.
    pub key: &'static str,
    /// Which dialog section this belongs in — matches the reference HTML's
    /// own sidebar panel headings (`"tectonics"` is its **Tectonics** panel,
    /// `"weather"` its **Weather · rainfall sim** panel, and so on).
    pub group: &'static str,
    pub kind: Kind,
    /// Inclusive lower bound. Values below are clamped, not rejected.
    pub min: f64,
    /// Inclusive upper bound.
    pub max: f64,
    /// The reference control's own step, already converted into this
    /// parameter's units. Advisory: [`set`] does not snap to it.
    pub step: f64,
    /// The reference's own label text where it has one, otherwise a plain
    /// description. Wording lives here rather than in GDScript for the same
    /// reason the ranges do.
    pub label: &'static str,
    /// Display suffix (`"°"`, `"h"`, `"m"`, `"×"`), empty when unitless.
    pub unit: &'static str,
    /// The reference HTML element id this parameter's user control has
    /// (`"sea"`, `"plates"`, `"pg"`, ...), or `""` when the reference never
    /// exposed it — an internal tuning constant this port chooses to surface
    /// anyway (`DECISIONS.md` §7d: a superset is not a violation as long as
    /// the default reproduces reference behaviour).
    pub reference_control: &'static str,
    get_fn: fn(&WorldParams) -> Value,
    set_fn: fn(&mut WorldParams, f64),
}

/// The defaults every row's `default` is read from — `WorldParams::defaults`
/// itself, at a zero grid/seed (neither of which is a settable parameter;
/// both are `generate()` arguments).
/// The **shipped app's** starting parameters.
///
/// Deliberately not identical to `WorldParams::defaults`. That function is the
/// goldens' parity baseline — some 28 golden suites call
/// `generate_terrain(&WorldParams::defaults(..))` and compare against fixtures
/// captured from the reference under Node, 16 of them in `cartalith-civ` alone.
/// It therefore has to keep meaning "what the reference does".
///
/// This function is where the product's own rulings land instead: a divergence
/// recorded in `DECISIONS.md` or `LARGE_ITEM_RULINGS.md` turns on here, not
/// there, so it reaches every generated world without deleting the parity
/// baseline underneath it. The flags are enumerated, not counted, by
/// `cartalith-godot/tests/params_mapping.rs::exactly_the_ruled_divergences_ship_at_the_app_boundary`
/// (a count written here went stale at thirteen); each is independently
/// revertible by deleting its own line.
///
/// **A New World starts from these switches** (Ruling EV): the generation
/// rules in [`LOADS_WHEN_ABSENT`] that opening an older save turned off are
/// put back to their value here when the next world is created
/// ([`restore_new_world_rules`]), so a world made after opening an old one
/// is made by the current rules.
pub fn defaults() -> WorldParams {
    let mut p = WorldParams::defaults(0, 0, 0);
    // `DECISIONS.md` §7l (owner ruling, 2026-09-02): craters generate from an
    // area density and a size-frequency law, not a fixed count.
    p.crater.physical_model = true;
    // R1.5 C-6b (owner Ruling LC items 11, 20 and 34): each crater starts at the measured depth for its size and wears by its own age
    // and by the ground it struck (`CraterParams::own_age`). Off in `WorldParams::defaults`; a fix, so on for saved worlds too
    // (`R15_FIXES`). Not a user control (`NOT_OFFERED`).
    p.crater.own_age = true;
    // `DECISIONS.md` §7l-ii, owner ruling 1 (2026-09-02): both volcano
    // divergences ship. Transform margins make earthquakes and fault scarps,
    // not stratocones, and the reference's arc selector -- the sign of the
    // blurred normal stress -- cannot see shear, so a measured 34.3% of the arc
    // pool and 32.3% of the rift pool sat on cells this engine's own
    // `classify_boundary` types as TRANSFORM
    // (`cartalith-terrain/tests/terrain_it/volcano_transform_boundaries.rs`). With this on
    // both figures are 0.0% by construction.
    p.volc.exclude_transform = true;
    // Same ruling: a 200 m scoria cone and a 7 000 m shield stop sharing one
    // power-law profile, and a summit collapses rather than being subtracted.
    p.volc.edifice_model = true;
    // Owner-authorised 2026-09-22: integrated drainage (`RC_ENGINE_CHANGES.md`
    // §6g/§6k, the source's own default since v2.59). Routes flow and the
    // channel tree over the depression-filled surface, so water that reaches a
    // local pit carries on to the sea instead of stopping there. Off in
    // `WorldParams::defaults`, which the goldens compare against a reference
    // that has no fill.
    p.integrate_drainage = true;
    // Owner Ruling GL / F29 (2026-11-22): peak altitude from tectonics (`crate::derived_peak_m`),
    // `peak_m` becoming an optional override. Off in `WorldParams::defaults`; off when a save lacks the key.
    p.peak_auto = true;
    // Owner Ruling IE (2026-11-29): the derived peak at Earth-summit heights and the cones capped near 1.3x it
    // (`WorldParams::peak_earth`). Off in `WorldParams::defaults`; off when a save lacks the key. Not a user control
    // (`NOT_OFFERED`): a row so a save records which peak law and cap made its world.
    p.peak_earth = true;
    // Owner Ruling IH (2026-11-29): land heights remapped toward Earth's hypsometric curve, orogen plateaus protected
    // (`WorldParams::hypsometry_earth`). Off in `WorldParams::defaults`; off when a save lacks the key. Not a user
    // control (`NOT_OFFERED`): a row so a save records which height distribution made its world.
    p.hypsometry_earth = true;
    // Owner Ruling II (2026-11-29): the remap's follow-ups, closed basins keep their depth and the belt skirt is
    // softened (`WorldParams::hypsometry_ii`). Off in `WorldParams::defaults`; off when a save lacks the key. Not a user
    // control (`NOT_OFFERED`): a row so a save records which remap made its world.
    p.hypsometry_ii = true;
    // Owner Ruling IJ (2026-11-29): the climate's sea-level base re-anchored to the remapped land, so lowlands keep
    // their pre-remap warmth and height still cools at the same lapse (`WorldParams::hypsometry_climate`,
    // `crate::climate_base_shift_c`). Off in `WorldParams::defaults`; off when a save lacks the key. Not a
    // user control (`NOT_OFFERED`): a row so a save records which climate base made its world.
    // **Off since Ruling IL** (owner, 2026-11-29): with the gentler remap below the lowland keeps a quarter of its
    // height and its climate comes out of the unchanged model; Ruling IJ's base shift, re-measured for that remap,
    // would again freeze the belts (`docs/evidence/lowland-remap-il-2026-11-29/`). A save with the key on still
    // reopens as made.
    p.hypsometry_climate = false;
    // Owner Ruling IL (2026-11-29): the gentler lowland remap, each unprotected cell keeps a quarter of its own height
    // on top of the curve's (`WorldParams::hypsometry_il`, `cartalith_terrain::hypsometry::IL_KEEP_SHARE`). Off in
    // `WorldParams::defaults`; off when a save lacks the key. Not a user control (`NOT_OFFERED`): a row so a save
    // records which remap made its world.
    p.hypsometry_il = true;
    // Owner Ruling KI (2026-12-13, "Fix before refactor"): Ruling IL's lift passes through a knee in metres
    // (`WorldParams::hypsometry_ki`, `cartalith_terrain::hypsometry::KI_LIFT_CAP_M`), so foothills and belt skirts no
    // longer rise by the lapse alone into frozen ground (frozen land 18-33 % above Ruling II's world, the owner's guide
    // about 15 %; `docs/evidence/frozen-heights-ki-2026-12-13/`). The climate model is unchanged (Ruling IN item 1). Off
    // in `WorldParams::defaults`; off when a save lacks the key. Not a user control (`NOT_OFFERED`): a row so a save
    // records which remap made its world.
    p.hypsometry_ki = true;
    // Owner Ruling KQ (d) (2026-12-15): a world whose km belts protect so much land that the height remap cannot reach
    // Earth's median is fitted on the land the curve can move (`WorldParams::hypsometry_kq`,
    // `hypsometry::remap_land_heights`' `refit_free`), so it keeps its lakes (seed 51203, Earth-like, 2 400 km: 1 lake
    // cell to 1 203; `docs/evidence/belt-lakes-51203-2026-12-15/`). No other world moves. Off in `WorldParams::defaults`;
    // off when a save lacks the key. Not a user control (`NOT_OFFERED`).
    p.hypsometry_kq = true;
    // Owner Ruling ER (2026-11-11; `DELTA_GEOMETRY_RESEARCH.md` section 13):
    // new worlds route flow and channels with a seeded sub-grid roughness, so
    // rivers crossing planar slopes wander instead of running as ruler lines
    // on a grid axis. Off in `WorldParams::defaults`, the goldens' plain D8.
    // Acts only with `integrate_drainage` (on above).
    p.rough_routing = true;
    // Owner finding F28 (2026-11-21): plates, drift and volcano count stay
    // editable after a World-Structure archetype set them, as in the reference
    // (it derives only from the UI handlers). Off in `WorldParams::defaults`,
    // whose goldens re-derive on every generate.
    p.ws_tect_editable = true;
    // Owner Ruling EV (2026-11-13; `DELTA_GEOMETRY_RESEARCH.md` section 14):
    // new worlds tilt every filled depression floor-first, so water inside a
    // basin runs down to its floor and out by one path instead of crossing it
    // in parallel grid-axis runs (the owner's "heavy combing"). Off in
    // `WorldParams::defaults`, the goldens' breadth-first fill. Acts only with
    // `integrate_drainage` (on above).
    p.basin_routing = true;
    // Owner Ruling EW item 1 (2026-11-13): town walls hug the built-up area.
    // Off in `WorldParams::defaults`, the reference's growth-reserve circuit
    // every urban golden reads (`DECISIONS.md` section 7p). See
    // `WorldParams::urban_wall_hug`.
    p.urban_wall_hug = true;
    // Ruling EX's follow-up (c) (2026-11-15): a river town is a town on the
    // map's river, not one beside high-flow cells the map does not draw. Off in
    // `WorldParams::defaults`, the reference's flow test the urban golden pins
    // (`DECISIONS.md` section 7p). See `WorldParams::urban_river_kind_map`.
    p.urban_river_kind_map = true;
    // 2026-11-15, under Ruling EX's follow-ups ("per town placement is
    // critical"): a river town builds to its bank, the river's half-width not
    // counted twice on the real-water path. Off in `WorldParams::defaults`, the
    // reference's layouts every urban golden pins (`DECISIONS.md` section 7p).
    // See `WorldParams::urban_riverbank`.
    p.urban_riverbank = true;
    // Ruling FE item 2 (2026-11-15): villages are street villages. Off in
    // `WorldParams::defaults`, the reference's layouts every urban golden pins
    // (`DECISIONS.md` section 7p). See `WorldParams::urban_street_village`.
    p.urban_street_village = true;
    // `TOWN_GENERATOR_JUDGEMENT.md` change 6 (2026-11-15): the market square
    // is sized with the town. Off in `WorldParams::defaults`, the reference's
    // square every urban golden pins (`DECISIONS.md` section 7p). See
    // `WorldParams::urban_market_scale`.
    p.urban_market_scale = true;
    // Ruling FK item 1 (owner 2026-11-16): a harbour town lays out to its
    // water. Off in `WorldParams::defaults`, the reference's box-centre market
    // every urban golden pins (`DECISIONS.md` section 7p). See
    // `WorldParams::urban_harbour_front`.
    p.urban_harbour_front = true;
    // The 483920 #4 under-build (2026-11-17): a river town whose box centre
    // is in the channel takes its market on its roads' bank. Off in
    // `WorldParams::defaults`, the reference's market every urban golden pins
    // (`DECISIONS.md` section 7p). See `WorldParams::urban_market_road_bank`.
    p.urban_market_road_bank = true;
    // Ruling GB (2026-11-17), the under-built towns: the water-clipped growth
    // disc is widened and a both-banks town searches for a crossing. Both off
    // in `WorldParams::defaults` (every golden pins the reference); see
    // `WorldParams::urban_growth_water_widen` / `urban_town_bridge_search`.
    p.urban_growth_water_widen = true;
    p.urban_town_bridge_search = true;
    // Ruling HS (2026-11-23): the coastal and floodplain setback. Both off in `WorldParams::defaults`.
    p.urban_coastal_setback = true;
    p.urban_floodplain_setback = true;
    // TL-5 (2026-11-30): a town's world-derived inputs at its digest's precision. Off in `WorldParams::defaults`.
    p.urban_snap_inputs = true;
    // CS-3, Ruling IX (owner, 2026-12-06): a coastal town with no quay lands on a hard, and a town's landing is reported. Off in `WorldParams::defaults`.
    p.urban_landing = true;
    // Ruling IX point 3 (owner, 2026-12-06): on a coarse map a floodplain river town walks to a terrace where one is in reach. Off in `WorldParams::defaults`.
    p.urban_coarse_terrace = true;
    // Ruling IX point 2 (owner, 2026-12-06): a sheltered shore's storm band is half `H_SURGE`. Off in `WorldParams::defaults`.
    p.urban_sheltered_surge = true;
    // Ruling IY item 2 (owner, 2026-12-06): a box with any sea within the cap is coastal to the setback rule. Off in `WorldParams::defaults`.
    p.urban_coast_any_sea = true;
    // Ruling IZ item 2 (owner, 2026-12-06): harbour works only within walking reach of the market. Off in `WorldParams::defaults`.
    p.urban_harbour_reach = true;
    // Ruling JA (owner, 2026-12-06): a river town by the sea also gets a sea quay, and a river hamlet's far port is
    // moved to the market's own bank. Off in `WorldParams::defaults`.
    p.urban_sea_quay = true;
    p.urban_port_near_market = true;
    // The town census reds (2026-12-06): a town cut by the map's water (`WorldParams::urban_water_cuts`). Off in `WorldParams::defaults`.
    p.urban_water_cuts = true;
    // Ruling JB (owner, 2026-12-06): far ferry landing, islet plan, a gated wall's sea stretch (`WorldParams::urban_water_edges`). Off in `WorldParams::defaults`.
    p.urban_water_edges = true;
    // A confluence town binds to the drawn river it stands beside (2026-12-07, `WorldParams::urban_junction_nearest`). Off in `WorldParams::defaults`.
    p.urban_junction_nearest = true;
    // Ruling IN item 3 (2026-11-30): the `improvedAgrarian` levy reaches its own band
    // (`WorldParams::improved_agrarian_levy`, `cartalith_civ::manpower::IMPROVED_AGRARIAN_LEVY_BONUS`). Off in
    // `WorldParams::defaults`; off when a save lacks the key. Not offered (`NOT_OFFERED`).
    p.improved_agrarian_levy = true;
    // RR-T1 (Ruling FE item 4): the town's river is the map's drawn curve. Off in `WorldParams::defaults`.
    p.urban_river_smooth = true;
    // Ruling FZ item 5 (2026-11-17): rivers and the landmark kinds that were unnamed get names from the
    // world's name style. Off in `WorldParams::defaults` (nothing named, as every golden had it).
    // See `WorldParams::name_unnamed_kinds`.
    p.name_unnamed_kinds = true;
    // See `WorldParams::labels_follow_lines` (Ruling IT item 2, 2026-12-05).
    p.labels_follow_lines = true;
    // See `WorldParams::landmark_cultural_kinds` (Ruling IW, 2026-12-05).
    p.landmark_cultural_kinds = true;
    // See `WorldParams::landmark_pilgrim_belief` (Ruling IW Q7, 2026-12-07).
    p.landmark_pilgrim_belief = true;
    // Ruling FN (owner 2026-11-16): river towns stretch along their river.
    // On since Ruling FS (owner 2026-11-17), which accepted the riverside
    // share Ruling FQ's fix reached (4.1 % at 384, 3.7 % at 2 048, against
    // its "about 5 %") once the 246371 #11 "lost water" frame was diagnosed:
    // a drawing fault of the unstretched town, fixed in
    // `urban_layout_draw.gd::_fill_parts`, not a stretch defect. A stretched
    // layout that misses Ruling FQ's bars is laid out milder or unstretched
    // (`cartalith_urban::stretch::stretch_holds`). Off in
    // `WorldParams::defaults`, the reference's box every urban golden pins,
    // and off on load for a save without the key (`DECISIONS.md` section 7p).
    // See `WorldParams::urban_river_stretch`.
    p.urban_river_stretch = true;
    // Owner Ruling IB (2026-11-28, `PARALLEL_STREETS_SCOPE.md` section 20): new worlds lay their towns with parallel
    // streets (PS-1/PS-2's town types, direction field and back streets), once PS-7 kept every crossing the switch-off
    // towns had. Off in `WorldParams::defaults` (every urban golden pins the reference) and off on load for a save
    // without the key (`LOADS_WHEN_ABSENT`, `DECISIONS.md` section 7p). Not a user control: the owner's addition to
    // Ruling IB ("On should be the default and not have a visible switch"), so `param_catalogue::EXCLUDED` withholds it.
    p.urban_parallel_streets = true;
    // Owner Ruling ET (2026-11-12; `RIVER_REALISM_SCOPE.md` RR-6): new worlds
    // classify lakes by a per-basin water balance (a lake holds water only
    // where inflow covers evaporation, else a playa). Off in
    // `WorldParams::defaults`, the reference's per-cell rain test.
    p.lake_balance = true;
    // Owner Ruling JN (2026-12-07): a pool the inflow cannot fill holds every cell its inflow pays for, at
    // `lake_balance::RUNOFF_SHARE_FILL` (`WorldParams::lake_inflow_fill`). Off in `WorldParams::defaults`; off when a
    // save lacks the key. Not offered (`NOT_OFFERED`).
    p.lake_inflow_fill = true;
    // Owner Ruling JQ item 4 (2026-12-08): the drawn glacier layer and the Glacial feature landmark gate on the
    // snowline in metres by latitude, the line the glacial pass carves at, not on a share of the peak
    // (`WorldParams::glacier_ela_draw`). Off in `WorldParams::defaults`; off when a save lacks the key. Not offered.
    p.glacier_ela_draw = true;
    // Source v2.57 (`RC_ENGINE_CHANGES.md` §6i; `DECISIONS.md` §7n registers
    // it, Ruling AP authorises carrying it): the plate-base blur narrows from
    // 0.35 to 0.18 of `tect.blur_r`, so the coastline stops tracing the plate
    // polygons. Off in `WorldParams::defaults`, whose goldens were captured
    // from the v2.10/v2.11 reference at 0.35.
    p.tect.narrow_plate_base_blur = true;
    // Owner Ruling AU (2026-09-24, `LARGE_ITEM_RULINGS.md`; `LOD_DETAIL_SCOPE.md`
    // owner question 3): new worlds run the glacial erosion pass, so cold
    // mountains carve U-shaped troughs for LOD-D4's ice to fill. The reference
    // runs `glacialKernel` only from its `#glacBtn` button, never inside
    // generation, so this stays off in `WorldParams::defaults` and every
    // golden. Generation takes longer by the measured cost disclosed in
    // `GENERATION_PARAMETERS.md` ("The six deliberate divergences").
    p.passes.glacial = true;
    // Owner Ruling IQ item 1 (2026-12-01): the glacial pass's snowline is the real-world equilibrium-line altitude
    // for the row's latitude, in metres, not a share of the peak (`ErosionPassParams::glacial_ela`). Off in
    // `WorldParams::defaults`; off when a save lacks the key. Not a user control (`NOT_OFFERED`).
    p.passes.glacial_ela = true;
    // R1.5 C-2 with LC-31 (owner Ruling LC items 11, 22, 31, 38 and 41): the surface processes in their causal order
    // (`WorldParams::causal_tail`): the ice on its own climate, the rivers last, as deep as their water and the distance make them, the
    // closing climate on the finished land. Off in `WorldParams::defaults`; a fix, so on for saved worlds too (`R15_FIXES`). Not a
    // user control (`NOT_OFFERED`).
    p.causal_tail = true;
    // R1.5 LC-32 with OG-11b, and OG-11c (owner Ruling LC items 32, 43 and 44): a planet's land fits at the date line
    // (`WorldParams::seam_fit`), and on a region the largest sea is open sea (`WorldParams::largest_sea_open`). Fixes, as above.
    p.seam_fit = true;
    p.largest_sea_open = true;
    // R1.5 SW-2 (owner Ruling LC items 43, 51, 53 and 54): the continents wear their sediments (C-10), a rebound lifts the beds with the land and
    // towns read the world's own rock (C-8), a caldera that collapses below the sea stays there (C-9). Fixes, as above.
    p.geology_cover = true;
    p.rebound_lifts_beds = true;
    p.collapse_below_sea = true;
    p.civ.rock_column = true;
    // R1.5 C-4 (owner Ruling LC items 7, 57 and 58): the country outside the mountain belts wears by its rock (`WorldParams::relief_reads_rock`). A fix, as above.
    p.relief_reads_rock = true;
    // Owner Ruling BH (2026-09-27; `GEOLOGY_FIRST_SCOPE.md` §6.1): the
    // geology-first lithology model runs in the app and stays off in
    // `WorldParams::defaults`, the goldens' baseline. The column is built and
    // stored; no process reads it while `geology_processes` is off.
    p.geology_model = true;
    // GF-2's processes (stream power reads rock, rebound lifts the column,
    // deposition becomes regolith) stay OFF in the app for now: measured, B1
    // and B2 did not move and B8's small lakes rose past their bar on two of
    // five seeds (`GEOLOGY_FIRST_SCOPE.md` §5.6; coordinator decision
    // 2026-09-27). GF-3 re-measured with it on (§5.7), and GF-7's clock sweep
    // (§5.8) found no geological age that passes B1, B2 or B4, with B8 failing
    // above age 1. Written out, though it equals `WorldParams::defaults`, so
    // the decision is visible here. It also gates the clock (`geo.age`).
    p.geology_processes = false;
    // GF-11's relief switch (rock-aware construction, `GEOLOGY_FIRST_SCOPE.md`
    // §4.14, §4.16) stays OFF in the app until GF-13 decides (§6.3): passing
    // GF-11's own rule licensed building it behind the switch, not turning it
    // on. It also acts only with `geology_processes` on, which is off above.
    // Written out, though it equals `WorldParams::defaults`.
    p.relief_model = false;
    // Owner Ruling IU item 1 (2026-12-05): GF-5's karst (`GEOLOGY_FIRST_SCOPE.md`
    // §4.6) and GF-6's rock-dependent valley width (§4.7) run in new worlds with
    // the processes off. Since `85e480fe` (Ruling IR item 3) both act whenever the
    // world has a rock column (`geology_model`, on above), not only with
    // `geology_processes`; measured processes-off on five seeds, karst passed B5
    // and B8 and carve B8 on 5 of 5 (§7 "GF-9 after Ruling IR"). Off in
    // `WorldParams::defaults` (the goldens' baseline); off when a save lacks the
    // key (`LOADS_WHEN_ABSENT`). Not user controls (`NOT_OFFERED`).
    p.geology_karst = true;
    p.geology_carve = true;
    // Owner Ruling CM (2026-10-18, `TERRAIN_STREAK_SPIKE_2026-10-18.md`
    // variant (a)): the rain field is brought up from the coarse weather grid
    // by a C2 cubic B-spline instead of the reference's bilinear, which creased
    // it on every weather-grid line (lattice index 2.617 -> 0.984, five app
    // worlds). Off in `WorldParams::defaults`, the goldens' baseline.
    p.climate.rain_bspline = true;
    // Owner Ruling CO (2026-10-18, `EDIFICE_AND_STREAKS_2026-10-18.md`
    // variant (c-late)): fill the closed hollows the edifice gullies leave on
    // volcano flanks, in the final field (1-3-cell lakes on edifices, median
    // of five app worlds: 41 -> 10). Off in `WorldParams::defaults`, the
    // goldens' baseline. See `VolcanismParams::fill_edifice_pits`.
    p.volc.fill_edifice_pits = true;
    // The terrain-streak spike's two ablations stay OFF in the app: they are
    // measurement-only and have no `PARAMS` row (`StreakSpikeParams`' doc).
    // Written out, though it equals `WorldParams::defaults`.
    p.streak = crate::StreakSpikeParams::default();
    // Owner Ruling CU item 1 (2026-10-19; `MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md`
    // H1 and H2 at its §4 defaults): a ridged, kilometre-keyed relief term in
    // the orogenic belts, and volcano summits that saturate smoothly instead of
    // being clipped flat. Off in `WorldParams::defaults`, the goldens'
    // baseline. See `TectonicParams::orogen_relief`.
    p.tect.orogen_relief = true;
    // Owner Ruling IQ item 2 (2026-12-01): irregular gully spacing where the `MIN_LATTICE_CELLS` clamp binds
    // (`TectonicParams::orogen_gully_irregular`). Off in `WorldParams::defaults`; off when a save lacks the key.
    // Not a user control (`NOT_OFFERED`).
    p.tect.orogen_gully_irregular = true;
    // The multi-ridge port (owner 2026-12-13, "Pull in the multiridge belts"; source v2.35, `RC_ENGINE_CHANGES.md`
    // §6b.1): the plate-boundary skeleton traced with the crossing-number junction predicate
    // (`TectonicParams::boundary_crossing_number`). Off in `WorldParams::defaults`; off when a save lacks the key. Not
    // a user control (`NOT_OFFERED`): a row so a save records which tracer made its world.
    p.tect.boundary_crossing_number = true;
    // BR-1 (owner Ruling KC D1, 2026-12-13, "Window onto a planet"): a World Structure region's plates come from a
    // planet-scale layout it is a window onto (`TectonicParams::planet_window`). Off in `WorldParams::defaults`; off
    // when a save lacks the key. Not a user control (`NOT_OFFERED`): a row so a save records which plates made it.
    p.tect.planet_window = true;
    // BR-2 and LB-2 (owner Rulings KC D2 and KE, 2026-12-13): collision and ocean-continent margins are drawn as zones
    // in km, generated from the margin's tectonics and its foreland column (`TectonicParams::belt_zones`). On in the
    // app by Ruling KF (owner, 2026-12-13, with both amendments): the engine draws the belts on the planet and on
    // windows of 3 200 km and wider, and on a narrower window only where it shows a belt-sized stretch of collision
    // margin (`cartalith_terrain::belt::belts_on`); elsewhere the old stamps, because at 800 km a window's land is
    // pinned at its archetype's share and belts of real width turned most of it to high ground (the BR-2 evidence
    // README, section 4). Under `tect.belt_causal` (on here since CB-9) the shut gate draws the narrow
    // front tier instead of the stamps (CB-4, Ruling KM O1). Evidence: `cartalith-native/docs/evidence/mountain-belt-kf-2026-12-13/`. Off in
    // `WorldParams::defaults`; off when a save lacks the key. Not a user control (`NOT_OFFERED`): a row so a save
    // records which belts made it.
    p.tect.belt_zones = true;
    // BR-3 and LB-3 (owner Rulings KB, KC, KE and KF; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7.1 and 10.5): where a
    // belt is drawn, trains of doubly plunging folds parallel to the margin, their wavelength 27 times the foreland
    // column's competent member, box folds and wider spacing over salt, en echelon under oblique convergence
    // (`TectonicParams::belt_folds`). Evidence: `cartalith-native/docs/evidence/mountain-belt-br3-2026-12-14/`. Off in
    // `WorldParams::defaults`; off when a save lacks the key, so a world saved with BR-2's belts regenerates as saved.
    // Not a user control (`NOT_OFFERED`): a row so a save records whether its belts were folded.
    p.tect.belt_folds = true;
    // The causal mountain-belt pipeline (owner Rulings KK and KM, 2026-12-14; `MOUNTAIN_BELT_REALISM_STUDY.md` section
    // 11, milestones CB-0 to CB-9, `TectonicParams::belt_causal`). **On since CB-9** (2026-12-21: Ruling KM O4's one
    // switch-on at the end, after the owner's eye review found "no nay", Ruling LA (am)), together with its sheets and
    // rock below (Ruling LA (ap): the three move together, `BELT_PIPELINE`). Reaches only World Structure maps with a
    // planet frame; Classic never reads it. Off in `WorldParams::defaults` (the JS parity boundary) and when a save
    // lacks the key, so an older world regenerates as made. Not a user control since CB-9 (`NOT_OFFERED`, Ruling
    // LA (ap); offered as an early version from Ruling KV to CB-9): a row so a save records which belt pipeline made it.
    p.tect.belt_causal = true;
    // The causal pipeline's thrust sheets on wide bare flanks (CB-6's step 5b, `TectonicParams::belt_sheets`;
    // `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust sheets on wide bare flanks: the build specification";
    // owner Ruling LA (e), (o) and (p), 2026-12-20). **On since CB-9** (2026-12-21, Rulings LA (am) and (ap)), with
    // `tect.belt_causal`; read only under `tect.belt_causal` and `tect.belt_folds`. Evidence:
    // `cartalith-native/docs/evidence/causal-belts-sheets-rust-2026-12-20/`. Off in `WorldParams::defaults` and when a
    // save lacks the key. Not a user control (`NOT_OFFERED`): a row so a save records whether its flanks carry sheets.
    p.tect.belt_sheets = true;
    // The causal pipeline's rock types (CB-7, `TectonicParams::belt_rock`; `MOUNTAIN_BELT_REALISM_STUDY.md` section
    // 11.11; owner Ruling LA (r), (v), (w), (y), (z), (aa), (ab), (af) and (ai), 2026-12-20). **On since CB-9**
    // (2026-12-21, Rulings LA (am) and (ap)), with `tect.belt_causal`; read only under `tect.belt_causal` and
    // `tect.belt_folds`. Evidence:
    // `cartalith-native/docs/evidence/causal-belts-cb7-rust-2026-12-20/`. Off in `WorldParams::defaults` and when a save
    // lacks the key. Not a user control (`NOT_OFFERED`): a row so a save records whether its belts were cut by rock.
    p.tect.belt_rock = true;
    // Owner Ruling IU item 4, option E (2026-12-05): scoria cones whose grid floor (2.5 cells) is over 5 km on the
    // ground are not stamped, so only world-extent maps change (`cartalith_terrain::cinder_floor_culled`). Off in
    // `WorldParams::defaults`; off when a save lacks the key. Not a user control (`NOT_OFFERED`).
    p.volc.cinder_floor_cull = true;
    // Owner Ruling CO item 2 (built 2026-12-01): `volc.gully_by_kind` (flank gullies spaced in km by kind, depth
    // capped by the cone) is built but deliberately NOT switched on here: measured on four 800 km seeds it doubled
    // the closed hollows on 71077345's edifices (90 -> 236) and drew straighter spokes at x16, so switching it on
    // is the owner's call (`OUTSTANDING_WORK.md`). Off at both boundaries and for a save without the key.
    // Owner Ruling DB item 3 (2026-10-25): the higher world ceiling -- H2's
    // smooth top saturates toward `orogen::high_ceiling_top` (twice `peak_m`) instead
    // of 1, so a tall volcano on high ground keeps its summit instead of a
    // flat cap at 1. Off in `WorldParams::defaults`, the goldens' baseline. A
    // disclosed re-baseline of every app world with ground above the knee
    // (`STATUS.md`, Ruling DB). See `TectonicParams::high_ceiling`.
    p.tect.high_ceiling = true;
    // Owner Ruling CX item 1 (2026-10-24, after VA-5's measurements in
    // `cartalith-native/docs/STATUS.md`): VA-5's volcano morphometry ON in the
    // app -- scoria cones sized from their height at the cited fresh H/W and a
    // summit crater on most stratocones instead of the caldera. Off in
    // `WorldParams::defaults`, the goldens' baseline. A disclosed re-baseline
    // of every app world's volcanoes (`DECISIONS.md` §7p). See
    // `VolcanismParams::morphometry`.
    p.volc.morphometry = true;
    // Owner Ruling CX item 4 (2026-10-24): the grid-aware scoria-cone law --
    // cones sized to the height they keep in the final field, never below
    // 2.5 cells (fresh cinder median H/W 0.061-0.120 -> 0.132-0.167 on five
    // census worlds, cited 0.15-0.21). Off in `WorldParams::defaults`. See
    // `VolcanismParams::cinder_grid_law`.
    p.volc.cinder_grid_law = true;
    // Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry
    // crater -- the crater's pooled cells raised to a lava-lake floor
    // just under the classifier's lake depth. Off in `WorldParams::defaults`.
    // See `VolcanismParams::dry_active_craters`.
    p.volc.dry_active_craters = true;
    // Owner Ruling DB item 2 (2026-10-25): a young lava flow that reaches the
    // sea builds a small bench of new land (at most 1.5 km^2 a flow). Off in
    // `WorldParams::defaults`. See `VolcanismParams::lava_bench`.
    p.volc.lava_bench = true;
    // VA-6 (owner notes under the VA-6 row, 2026-10-25; measured first): a
    // lava dome on every active or dormant arc stratocone, the one kind whose
    // bars held on the six census worlds and that reads on the map
    // (`STATUS.md`). Off in `WorldParams::defaults`. See
    // `VolcanismParams::kind_dome`.
    p.volc.kind_dome = true;
    // Owner Ruling DJ (2026-10-25), the answers to Ruling DG's questions:
    // item 1, the caldera age rule accepted as a disclosed re-baseline that
    // moves settlements, outlets and small lakes near old stratocones;
    // item 2, maars with the site rule relaxed to the crater; item 3, the
    // supervolcano exempted from the bars (zero or one a world); item 4, the
    // flood basalt as a render-only trap plateau. Each is off in
    // `WorldParams::defaults` and for a save without its key; the moves are
    // measured in `STATUS.md`'s VA-6 entry. See
    // `VolcanismParams::kind_caldera` and its neighbours.
    p.volc.kind_caldera = true;
    p.volc.kind_maar = true;
    p.volc.kind_supervolcano = true;
    p.volc.kind_flood_basalt = true;
    // The "Volcano leftovers" row (2026-12-13; before the refactor, Ruling KG): the supervolcano's caldera follows a
    // scalloped, noisy rim instead of an exact ellipse, and a maar's site is chosen by its water setting instead of by
    // the first of eight bearings to survive the refusals (`VolcanismParams::super_scalloped_rim`,
    // `maar_water_sites`). Off in `WorldParams::defaults`; off when a save lacks the key. Not user controls
    // (`NOT_OFFERED`).
    p.volc.super_scalloped_rim = true;
    p.volc.maar_water_sites = true;
    // R1.5 C-5 with NQ-6 (owner Ruling LC items 11, 19 and 35): every volcano is weathered by its own years, and a dome or a maar may
    // cross a planet's seam (`VolcanismParams::age_weathering`). Off in `WorldParams::defaults`; a fix, so on for saved worlds too
    // (`R15_FIXES`). Not a user control (`NOT_OFFERED`).
    p.volc.age_weathering = true;
    // R1.5 C-11, with C-13 and C-12 (owner Ruling LC items 61, 62 and 67 to 71): a volcano, and a group of them, is no higher than the highest of its kind,
    // over a sea as deep as Earth's (`WorldParams::sea_floor_earth`); lava runs downhill; no new town at a living crater. Fixes, as above.
    p.volc.height_limit = true;
    p.volc.lava_course = true;
    p.sea_floor_earth = true;
    p.civ.crater_keep_out = true;
    // R1.5 C-7 (owner Ruling LC items 11, 35 and 60): a scoria cone, stratocone or shield under 10 000 years old is laid
    // on what the rivers and the ice left (`VolcanismParams::young_after_ice`). A fix, as above.
    p.volc.young_after_ice = true;
    // Owner Ruling EU item 1 (2026-11-12, `LARGE_ITEM_RULINGS.md`): the road
    // network's routes share trunks instead of running as parallel strokes
    // (`cartalith_civ::way_merge`). Off in `WorldParams::defaults`, the
    // reference's network every golden reads (`DECISIONS.md` §7p). See
    // `CivParams::merge_ways`.
    p.civ.merge_ways = true;
    // Ruling EX (owner report 2026-11-14): a river town sits on its river,
    // through the river frontage suitability term and, since the follow-ups of
    // the same day, the river constraint (`civ_settle_on_river`). Off in
    // `WorldParams::defaults`, the reference's placements every golden reads
    // (`DECISIONS.md` section 7p). See `CivParams::river_front`.
    p.civ.river_front = true;
    // Ruling GK (owner 2026-11-22): an unclaimed settlement keeps its own
    // garrison in a world with factions too. Off in `WorldParams::defaults`,
    // MM-6's rule (`DECISIONS.md` section 7p). See `CivParams::loose_garrisons`.
    p.civ.loose_garrisons = true;
    // Owner Ruling GO (2026-11-22): borders follow terrain at the research's Q7
    // default strength. 0 in `WorldParams::defaults` (section 7p). See
    // `CivParams::border_friction`.
    p.civ.border_friction = 0.6;
    // Finding F26 under Ruling GL (owner 2026-11-22): city-states and their
    // spheres of influence. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::city_states`.
    p.civ.city_states = true;
    // Ruling FF item 5 (owner 2026-11-15): town siting (Ruling N's river term)
    // and the road network's crossing costs read the map's own river network,
    // not the civ pass's rebuild. Off in `WorldParams::defaults`, the
    // reference's rebuilt network every golden reads (`DECISIONS.md` section
    // 7p). See `CivParams::map_rivers`.
    p.civ.map_rivers = true;
    // Ruling FF item 6 (owner 2026-11-15): the harbour badge, and with it port
    // and sea-lane eligibility, needs sea in the town's own box. Off in
    // `WorldParams::defaults`, the reference's radius test (section 7p). See
    // `CivParams::harbour_box`.
    p.civ.harbour_box = true;
    // Ruling FI items 1 and 3 (owner 2026-11-16): a port candidate whose own
    // box holds no sea is nudged to the nearest cell whose box does. Off in
    // `WorldParams::defaults` (section 7p). See `CivParams::port_shore`.
    p.civ.port_shore = true;
    // Owner findings F16 and F39 (2026-11-21): sea lanes call at ports, follow a
    // coast and share trunks. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::sea_lanes`.
    p.civ.sea_lanes = true;
    // Ruling JZ (owner 2026-12-12): a town on a navigable river whose mouth is close by
    // joins the sea routes at the mouth. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::river_ports`.
    p.civ.river_ports = true;
    // Owner finding F36 (2026-11-21): river-confluence and stronger coast terms
    // in the siting ranking. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::site_map_terms`.
    p.civ.site_map_terms = true;
    // Owner finding F27 / Ruling GL (2026-11-22): a hamlet founded where roads converge. Off in
    // `WorldParams::defaults` (section 7p). See `CivParams::junction_settlements`.
    p.civ.junction_settlements = true;
    // Owner Ruling HG (2026-11-22): a settlement's marker stands on the river bank, not in the
    // river. Off in `WorldParams::defaults` (section 7p). See `CivParams::bank_sites`.
    p.civ.bank_sites = true;
    // Ruling FI item 2 (owner 2026-11-16): every crossing of a river the map
    // draws is charged as a ford or bridge. Off in `WorldParams::defaults`
    // (section 7p). See `CivParams::map_crossings`.
    p.civ.map_crossings = true;
    // Ruling FK item 2 (owner 2026-11-16): ports only within about 4 km of the
    // ocean. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::port_reach`.
    p.civ.port_reach = true;
    // F33 (owner finding 2026-11-21): a planner stage is named for the biome over most of its km. Off in
    // `WorldParams::defaults` (section 7p). See `CivParams::planner_dominant_biome`.
    p.civ.planner_dominant_biome = true;
    // Ruling IM (owner 2026-11-29, built by Ruling IN item 2): new journeys read the river's current as a
    // speed and measure legs along the drawn river. Off in `WorldParams::defaults` (section 7p). See
    // `CivParams::jp_river_current_im`.
    p.civ.jp_river_current_im = true;
    // Ruling IP (owner 2026-11-30): new journeys use the rebalanced river hull table. Off in
    // `WorldParams::defaults` (section 7p). See `CivParams::jp_hull_table_io`.
    p.civ.jp_hull_table_io = true;
    // Ruling IP follow-up (the hull census over party size and cargo): a hull's hold counts the people aboard.
    // Off in `WorldParams::defaults` (section 7p). See `CivParams::jp_hull_pax_io`.
    p.civ.jp_hull_pax_io = true;
    // Ruling KI (owner 2026-12-13): new journeys read a carved bed's slope on the valley beside it.
    // Off in `WorldParams::defaults` (section 7p). See `CivParams::jp_river_reading_ki`.
    p.civ.jp_river_reading_ki = true;
    // Ruling FO item 1 (owner 2026-11-16): settlements carry a founding year. Off in
    // `WorldParams::defaults` (section 7p). See `CivParams::founding_year`.
    p.civ.founding_year = true;
    p
}

/// `p` with the four call-argument fields of a generation filled in -- the body
/// `WorldGen::call_params` always had, lifted out so the New World preview
/// (`cartalith-godot`'s `preview_world_params`) fills them **the same way** without a `WorldGen`.
/// `width_km <= 0` becomes 800 km, as it always has for `generate()`; changing
/// that here changes it for both.
pub fn with_call_args(mut p: WorldParams, seed: i32, width_km: f64, gw: usize, gh: usize) -> WorldParams {
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = seed;
    p.map_width_km = if width_km > 0.0 { width_km } else { 800.0 };
    p
}

/// `gridH(gw)` (reference HTML line 5049): the reference app's own grid
/// height for a chosen working resolution — `round(gw * 0.5)` in world mode
/// (2:1 equirectangular) and `round(gw * 0.64)` in region mode (a 1.5625:1
/// frame). **The reference's maps are never square**; this port's square
/// default came from `generate()`'s single `resolution` argument, not from
/// anything the reference does.
///
/// Exposed so a setup dialog gets it from the engine side rather than
/// hardcoding `0.64` a second time in GDScript (`ARCHITECTURE.md`: "Godot
/// computes nothing beyond layout").
///
/// One deliberate deviation from the reference: floored at 4, matching
/// `generate_sized`'s own minimum, so this can never hand back a grid the
/// generator would then clamp behind the caller's back.
pub fn reference_grid_h(gw: usize, world: bool) -> usize {
    let k = if world { 0.5 } else { 0.64 };
    ((gw as f64 * k).round() as usize).max(4)
}

/// **Internal switches: no user control anywhere** (owner, Ruling IB, 2026-11-28: "On should be the default and not
/// have a visible switch"). Each keeps its [`PARAMS`] row, so a save records the key and an older save loads it off
/// ([`LOADS_WHEN_ABSENT`], `DECISIONS.md` section 7p), but no surface offers it: `get_param_info` marks it
/// `offered: false`, the shell's command search skips it (`command_index.gd::_add_parameters`), the WORLD workspace
/// draws no row for it (`world_workspace.gd::_build_param_row`, since CB-9: before, it drew every hidden row), and
/// `param_catalogue::EXCLUDED` withholds it from the assistant. `urban_parallel_streets`, `peak_earth` (Ruling IE) and
/// `hypsometry_earth` (Ruling IH), `hypsometry_ii` (Ruling II), `hypsometry_il` (Ruling IL), `hypsometry_ki` (Ruling KI), `hypsometry_kq` (Ruling KQ (d)) and `urban_snap_inputs`
/// (TL-5), `improved_agrarian_levy` (Ruling IN item 3), `civ.jp_river_current_im` (Ruling IM) and `civ.jp_hull_table_io` (Ruling IP), `civ.river_ports` (Ruling JZ), `passes.glacial_ela` and `tect.orogen_gully_irregular` (Ruling IQ), `tect.boundary_crossing_number` (the multi-ridge port, 2026-12-13) and `tect.planet_window` (BR-1, Ruling KC D1, 2026-12-13) and `tect.belt_zones` (BR-2, Rulings KC D2, KE and KF, 2026-12-13) and `tect.belt_folds` (BR-3 and LB-3, 2026-12-14) and `labels_follow_lines` (Ruling IT item 2), `landmark_cultural_kinds` (Ruling IW) and `landmark_pilgrim_belief` (Ruling IW Q7) and `geology_karst` and `geology_carve` (Ruling IU item 1) and `urban_sheltered_surge` (Ruling IX point 2) and `urban_coarse_terrace` (Ruling IX point 3) and `urban_landing` (CS-3, Ruling IX) and `urban_coast_any_sea` (Ruling IY item 2) and `urban_harbour_reach` (Ruling IZ item 2) and `urban_water_cuts` (the town census reds) and `urban_water_edges` (Ruling JB) and `urban_junction_nearest` (the 532187 #4 row, 2026-12-07) and `lake_inflow_fill` (Ruling JN) and `glacier_ela_draw` (Ruling JQ item 4) and `urban_sea_quay` and `urban_port_near_market` (Ruling JA) are on at the app boundary, `urban_burgage`, `hypsometry_climate` (Ruling IJ, off since Ruling IL) and `volc.cinder_floor_cull` (Ruling IU item 4, 2026-12-05) on, and `volc.gully_by_kind` (Ruling CO item 2, built, not yet switched on) off, and `tect.belt_causal` (Rulings KK and KM, 2026-12-14; offered as an early version from Ruling KV until CB-9 hid it, Ruling LA (ap), 2026-12-21) and `tect.belt_sheets` (Ruling LA (e)) and `tect.belt_rock` (CB-7, Ruling LA (r)) on since CB-9 (2026-12-21), and the fixes of R1.5 (`R15_FIXES`: `gen.causal_tail`, `crater.own_age`, `volc.age_weathering`) on since SW-1 (2026-12-23). Must never hold a key a
/// user must be able to set.
pub const NOT_OFFERED: &[&str] = &["urban_burgage", "urban_parallel_streets", "peak_earth", "hypsometry_earth", "hypsometry_ii", "hypsometry_climate", "hypsometry_il", "hypsometry_ki", "hypsometry_kq", "urban_snap_inputs", "improved_agrarian_levy", "civ.jp_river_current_im", "civ.jp_hull_table_io", "civ.jp_hull_pax_io", "civ.jp_river_reading_ki", "civ.river_ports", "passes.glacial_ela", "tect.orogen_gully_irregular", "tect.boundary_crossing_number", "tect.planet_window", "tect.belt_zones", "tect.belt_folds", "tect.belt_causal", "tect.belt_sheets", "tect.belt_rock", "volc.gully_by_kind", "labels_follow_lines", "landmark_cultural_kinds", "landmark_pilgrim_belief", "geology_karst", "geology_carve", "volc.cinder_floor_cull", "urban_sheltered_surge", "urban_coarse_terrace", "urban_landing", "urban_coast_any_sea", "urban_harbour_reach", "urban_water_cuts", "urban_water_edges", "urban_sea_quay", "urban_port_near_market", "urban_junction_nearest", "lake_inflow_fill", "glacier_ela_draw", "volc.super_scalloped_rim", "volc.maar_water_sites", "gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover", "gen.rebound_lifts_beds", "gen.collapse_below_sea", "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice", "volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"];

/// Every exposed generation parameter, in the order the GUI should show them
/// (grouped, and within a group in the reference's own panel order).
#[rustfmt::skip]
pub const PARAMS: &[ParamSpec] = &[
    // ---- world: Source & resolution + Scale & calibration ----------------
    ParamSpec { key: "world", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Whole world (wrap in longitude)", unit: "", reference_control: "extentSeg",
        get_fn: |p| Value::Bool(p.world), set_fn: |p, v| p.world = v != 0.0 },
    ParamSpec { key: "sea_level", group: "world", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Sea level", unit: "", reference_control: "sea",
        get_fn: |p| Value::Num(p.sea_level), set_fn: |p, v| p.sea_level = v },
    ParamSpec { key: "peak_m", group: "world", kind: Kind::Float, min: 1.0, max: 30000.0, step: 50.0,
        label: "Peak override (optional)", unit: "m", reference_control: "peak",
        get_fn: |p| Value::Num(p.peak_m), set_fn: |p, v| p.peak_m = v },
    // Ruling GL / F29: "Peak override (optional)" -- off means peak_m above is used as typed. `WorldGen::set_params`
    // clears it when `peak_m` is typed (not here: saves apply their keys alphabetically).
    ParamSpec { key: "peak_auto", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Peak altitude from tectonics (off = use the override)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.peak_auto), set_fn: |p, v| p.peak_auto = v != 0.0 },
    // Ruling IE (2026-11-29): Earth-summit peak law and the cone cap (`WorldParams::peak_earth`). ON at the app
    // boundary, OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "peak_earth", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Earth-summit peaks, cones capped", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.peak_earth), set_fn: |p, v| p.peak_earth = v != 0.0 },
    // Ruling IH (2026-11-29): land heights toward Earth's hypsometric curve (`WorldParams::hypsometry_earth`). ON at the
    // app boundary, OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_earth", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Land heights on Earth's curve, plateaus kept", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_earth), set_fn: |p, v| p.hypsometry_earth = v != 0.0 },
    // Ruling II (2026-11-29): the remap keeps closed basins' depth and softens the belt skirt
    // (`WorldParams::hypsometry_ii`). ON at the app boundary, OFF in `WorldParams::defaults` and for a save without the
    // key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_ii", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Remapped land keeps its basins, soft range skirts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_ii), set_fn: |p, v| p.hypsometry_ii = v != 0.0 },
    // Ruling IJ (2026-11-29): the climate's sea-level base re-anchored to the remapped land
    // (`WorldParams::hypsometry_climate`). OFF at the app boundary since Ruling IL (2026-11-29), OFF in
    // `WorldParams::defaults` and for a save without the key; a save with it on keeps it. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_climate", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Remapped lowlands keep their warmth", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_climate), set_fn: |p, v| p.hypsometry_climate = v != 0.0 },
    // Ruling IL (2026-11-29): the gentler lowland remap (`WorldParams::hypsometry_il`). ON at the app boundary, OFF in
    // `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_il", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Remapped lowlands keep a quarter of their height", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_il), set_fn: |p, v| p.hypsometry_il = v != 0.0 },
    // Ruling KI (2026-12-13): Ruling IL's lift bounded in metres (`WorldParams::hypsometry_ki`). ON at the app boundary,
    // OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_ki", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Remapped uplands keep a bounded share of their height", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_ki), set_fn: |p, v| p.hypsometry_ki = v != 0.0 },
    // Ruling KQ (d) (2026-12-15): mostly protected belt worlds fitted on their free land (`WorldParams::hypsometry_kq`).
    // ON at the app boundary, OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "hypsometry_kq", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Worlds full of mountain belts keep their lowland relief", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.hypsometry_kq), set_fn: |p, v| p.hypsometry_kq = v != 0.0 },
    ParamSpec { key: "carve_rivers", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Carve river valleys on generation", unit: "", reference_control: "carveRiversChk",
        get_fn: |p| Value::Bool(p.carve_rivers), set_fn: |p, v| p.carve_rivers = v != 0.0 },
    ParamSpec { key: "river_density", group: "world", kind: Kind::Float, min: 0.30, max: 3.0, step: 0.05,
        label: "River density", unit: "\u{d7}", reference_control: "riverDensR",
        get_fn: |p| Value::Num(p.river_density), set_fn: |p, v| p.river_density = v },
    // No reference control in v2.10/v2.11: the source added it at v2.41
    // (`state.hydro.integrate`, `RC_ENGINE_CHANGES.md` §6g) after both
    // snapshots. ON at the app boundary, OFF in `WorldParams::defaults`. A save
    // without the key loads ON (Ruling BW item 4, `apply_saved_state`).
    ParamSpec { key: "integrate_drainage", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Integrated drainage (route over filled depressions)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.integrate_drainage), set_fn: |p, v| p.integrate_drainage = v != 0.0 },
    // Ruling ER (2026-11-11): rough routing. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control (the reference routes
    // plain D8). A row so a save records how its world was routed; a save
    // without the key loads OFF (`apply_saved_state`), the routing every
    // world before the ruling had. No GUI control.
    // F28: see `WorldParams::ws_tect_editable`. No GUI control; a row so a save records
    // which rule its world used, and the shell reads it to un-dim Plates/Drift/Volcanoes.
    ParamSpec { key: "ws_tect_editable", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Plates and drift editable under World Structure", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.ws_tect_editable), set_fn: |p, v| { p.ws_tect_editable = v != 0.0; crate::apply_world_structure_derivation(p); } },
    ParamSpec { key: "rough_routing", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Rough routing (rivers wander across smooth slopes)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.rough_routing), set_fn: |p, v| p.rough_routing = v != 0.0 },
    // Ruling EV (2026-11-13): basin routing, the floor-first tilt of every
    // filled depression (`cartalith_hydrology::FillTilt::Floor`). ON at the
    // app boundary, OFF in `WorldParams::defaults`; no reference control (the
    // reference has no fill). A row so a save records how its world's basins
    // were routed; a save without the key loads OFF (`LOADS_WHEN_ABSENT`).
    // No GUI control, like `rough_routing`.
    ParamSpec { key: "basin_routing", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Basin routing (rivers in filled basins run to the floor)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.basin_routing), set_fn: |p, v| p.basin_routing = v != 0.0 },
    // Ruling EW item 1 (2026-11-13): town walls hug the built-up area. ON at
    // the app boundary, OFF in `WorldParams::defaults`; no reference control
    // (the reference has no such step). A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a town layout is asked for
    // (`urban_layouts`), never by a generation stage, so it invalidates
    // nothing (`invalidates` -> `None`) and `param_catalogue::regen` calls it
    // live.
    ParamSpec { key: "urban_wall_hug", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Town walls hug the built-up area", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_wall_hug), set_fn: |p, v| p.urban_wall_hug = v != 0.0 },
    // Ruling EX's follow-up (c) (2026-11-15): which towns are river towns reads
    // the map's rivers. ON at the app boundary, OFF in `WorldParams::defaults`;
    // no reference control (the reference reads flow cells). A save without the
    // key loads OFF (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout, a trade
    // answer or a water-access row is asked for, never by a generation stage, so
    // it invalidates nothing (`invalidates` -> `None`) and
    // `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_river_kind_map", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns read the map's rivers", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_river_kind_map), set_fn: |p, v| p.urban_river_kind_map = v != 0.0 },
    // 2026-11-15 (Ruling EX's follow-ups): a river town builds to its bank. ON
    // at the app boundary, OFF in `WorldParams::defaults`; no reference control
    // (the reference adds the river's half-width to a distance already measured
    // from the bank). A save without the key loads OFF (`LOADS_WHEN_ABSENT`).
    // Read fresh whenever a layout is asked for, never by a generation stage,
    // so it invalidates nothing (`invalidates` -> `None`) and
    // `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_riverbank", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns build to the bank", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_riverbank), set_fn: |p, v| p.urban_riverbank = v != 0.0 },
    // Ruling FE item 2 (2026-11-15): street villages. ON at the app boundary,
    // OFF in `WorldParams::defaults`; no reference control (the reference
    // lays a village out as a small town). A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout is asked for, so it
    // invalidates nothing and `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_street_village", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Villages line their roads", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_street_village), set_fn: |p, v| p.urban_street_village = v != 0.0 },
    // `TOWN_GENERATOR_JUDGEMENT.md` change 6 (2026-11-15): the market square
    // sized with the town. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control (the reference's square is
    // one size). A save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read
    // fresh whenever a layout is asked for, so it invalidates nothing and
    // `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_market_scale", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Market square sized with the town", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_market_scale), set_fn: |p, v| p.urban_market_scale = v != 0.0 },
    // Ruling FK item 1 (owner 2026-11-16): harbour towns lay out to their
    // water. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control (the reference pins every real-water town's market at
    // its box centre). A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout is asked for, so it
    // invalidates nothing and `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_harbour_front", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Harbour towns built to their water", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_harbour_front), set_fn: |p, v| p.urban_harbour_front = v != 0.0 },
    // Ruling FN (owner 2026-11-16): river towns stretch along their river.
    // OFF at the app boundary and in `WorldParams::defaults` until the owner
    // rules on Ruling FQ's riverside shortfall; no reference control (the reference lays every town out in one
    // 1 700 x 1 250 m box).
    // A save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read fresh
    // whenever a layout is asked for, so it invalidates nothing and
    // `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_river_stretch", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns stretch along their river", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_river_stretch), set_fn: |p, v| p.urban_river_stretch = v != 0.0 },
    // Owner Ruling FE item 3 (2026-11-15): deep burgage plots, a PROTOTYPE
    // (`cartalith_urban::burgage`). OFF at both boundaries: `defaults()` above
    // leaves `WorldParams::defaults`' `false` until the owner rules on the
    // measurements (`STATUS.md`, "Deep burgage plots, a prototype"). No
    // reference control. A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout is asked for, so it
    // invalidates nothing and `param_catalogue::regen` calls it live. Not a user control since Ruling IB
    // (2026-11-28): `NOT_OFFERED` withholds it from every surface.
    ParamSpec { key: "urban_burgage", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Deep burgage plots (prototype)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_burgage), set_fn: |p, v| p.urban_burgage = v != 0.0 },
    // The 483920 #4 under-build (2026-11-17): a river town's market on its
    // roads' bank (`cartalith_urban::GenOpts::market_road_bank`). ON at the
    // app boundary, OFF in `WorldParams::defaults`; no reference control. A
    // save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read fresh
    // whenever a layout is asked for, so `param_catalogue::regen` calls it live.
    ParamSpec { key: "urban_market_road_bank", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River town markets on their roads' bank", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_market_road_bank), set_fn: |p, v| p.urban_market_road_bank = v != 0.0 },
    // Ruling GB cause A (2026-11-17): the growth disc of a town whose ground is mostly water is
    // widened (`cartalith_urban::GenOpts::water_widen`). ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control. A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout is asked for (`param_catalogue::regen` live).
    ParamSpec { key: "urban_growth_water_widen", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Widen the growth of water-clipped towns", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_growth_water_widen), set_fn: |p, v| p.urban_growth_water_widen = v != 0.0 },
    // Ruling GB cause B: a both-banks town searches the river for a crossing when the site's bridge
    // point fails (`GenOpts::town_bridge_search`). Same defaults, load rule and regen as the row above.
    ParamSpec { key: "urban_town_bridge_search", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns search for a crossing", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_town_bridge_search), set_fn: |p, v| p.urban_town_bridge_search = v != 0.0 },
    // Ruling HS (owner, 2026-11-23): a coastal market comes to the water unless storm surge, a cliff or marsh
    // sets it back (`cartalith_urban::setback`). Same defaults, load rule and regen as the rows above.
    ParamSpec { key: "urban_coastal_setback", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Coastal markets set back only for a hazard", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_coastal_setback), set_fn: |p, v| p.urban_coastal_setback = v != 0.0 },
    // Ruling HS: a river town on floodplain stands on the first ground above flood level. Same as above.
    ParamSpec { key: "urban_floodplain_setback", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns stand above the floodplain", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_floodplain_setback), set_fn: |p, v| p.urban_floodplain_setback = v != 0.0 },
    // TL-5 (2026-11-30): a town's world-derived inputs snapped to its digest's precision, so a frozen town re-lays
    // the same on another machine. ON at the app boundary, OFF in `WorldParams::defaults` and on load without the
    // key; not offered (`NOT_OFFERED`): a row so a save records which inputs drew its towns.
    ParamSpec { key: "urban_snap_inputs", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Town inputs at stored precision", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_snap_inputs), set_fn: |p, v| p.urban_snap_inputs = v != 0.0 },
    // CS-3, Ruling IX (owner, 2026-12-06): a coastal town with no quay lands on a hard, and a town's landing is reported. ON at the app boundary, OFF in `WorldParams::defaults` and on load
    // without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_landing", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns without a quay land on a hard", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_landing), set_fn: |p, v| p.urban_landing = v != 0.0 },
    // Ruling IX point 3 (owner, 2026-12-06): on a coarse map a floodplain river town walks to a terrace where one is in reach. ON at the app boundary, OFF in `WorldParams::defaults` and on load
    // without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_coarse_terrace", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Coarse maps walk river towns to a terrace", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_coarse_terrace), set_fn: |p, v| p.urban_coarse_terrace = v != 0.0 },
    // Ruling IX point 2 (owner, 2026-12-06): a sheltered shore's storm band is half `H_SURGE`. ON at the app boundary, OFF in `WorldParams::defaults` and on load
    // without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_sheltered_surge", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Sheltered shores take half the surge height", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_sheltered_surge), set_fn: |p, v| p.urban_sheltered_surge = v != 0.0 },
    // Ruling IY item 2 (owner, 2026-12-06): a box with any sea within the rule's cap is coastal to the setback rule. ON at the app boundary, OFF in
    // `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_coast_any_sea", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Any sea in a town's box makes it coastal", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_coast_any_sea), set_fn: |p, v| p.urban_coast_any_sea = v != 0.0 },
    // Ruling IZ item 2 (owner, 2026-12-06): harbour works are laid only within walking reach (600 m) of the market. ON at the app boundary, OFF in
    // `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`): a row so a save records which rule laid its harbours.
    ParamSpec { key: "urban_harbour_reach", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Harbour works only within walking reach of the town", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_harbour_reach), set_fn: |p, v| p.urban_harbour_reach = v != 0.0 },
    // Ruling JA item 1 (owner, 2026-12-06): a river town by the sea also gets a sea quay. ON at the app boundary, OFF in
    // `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`): a row so a save records which rule laid its harbours.
    ParamSpec { key: "urban_sea_quay", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns by the sea also get a sea quay", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_sea_quay), set_fn: |p, v| p.urban_sea_quay = v != 0.0 },
    // Ruling JA item 2 (owner, 2026-12-06): a river hamlet's far port is moved to the market's own bank. ON at the app boundary, OFF in
    // `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its ports.
    ParamSpec { key: "urban_port_near_market", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A hamlet's far river port moves to the market's bank", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_port_near_market), set_fn: |p, v| p.urban_port_near_market = v != 0.0 },
    // The town census reds (2026-12-06): a town cut by the map's water keeps its market's streets and a street's dry
    // part, no shoreline is bridged, and a wall over a drawn river gets a water gate. ON at the app boundary, OFF in
    // `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`): a row so a save records which
    // rule placed its towns.
    ParamSpec { key: "urban_water_cuts", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns cut by the map's water keep their market", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_water_cuts), set_fn: |p, v| p.urban_water_cuts = v != 0.0 },
    // Ruling JB (owner, 2026-12-06): a far ferry landing from the drawn river's edge, a small plan on a dry islet, and a
    // gated wall's sea stretch routed along the shore. ON at the app boundary, OFF in `WorldParams::defaults` and on load
    // without the key; not offered (`NOT_OFFERED`): a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_water_edges", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns meet the map's water at its drawn edge", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_water_edges), set_fn: |p, v| p.urban_water_edges = v != 0.0 },
    // 2026-12-07 (the owner's 532187 #4 row): at a junction of drawn runs a town binds to the run nearest its centre.
    // ON at the app boundary, OFF in `WorldParams::defaults` and on load without the key; not offered (`NOT_OFFERED`):
    // a row so a save records which rule placed its towns.
    ParamSpec { key: "urban_junction_nearest", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A confluence town binds to the river it stands beside", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_junction_nearest), set_fn: |p, v| p.urban_junction_nearest = v != 0.0 },
    // Ruling IN item 3 (2026-11-30): the `improvedAgrarian` (bracket 3) levy gains its derived bonus, which clears the
    // logistics-floor class and lifts the levy to its band. ON at the app boundary, OFF in `WorldParams::defaults` and
    // on load without the key; not offered (`NOT_OFFERED`): a row so a save records which levy rule read its armies.
    // Read fresh at every military read (`MilWorld::improved_agrarian_levy`), so it regenerates nothing.
    ParamSpec { key: "improved_agrarian_levy", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Improved-agrarian levy reaches its band", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.improved_agrarian_levy), set_fn: |p, v| p.improved_agrarian_levy = v != 0.0 },
    // RR-T1 (Ruling FE item 4): a riverbank town's river is the curve the map draws. Same defaults, load
    // rule (`LOADS_WHEN_ABSENT`: off) and live regen as the rows above.
    ParamSpec { key: "urban_river_smooth", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Town rivers follow the map's curve", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_river_smooth), set_fn: |p, v| p.urban_river_smooth = v != 0.0 },
    // PARALLEL_STREETS_SCOPE.md PS-1 (owner Rulings FY, GC, GF): the town-type rule, the direction
    // field and the ground gate (`cartalith_urban::field`); at PS-2 (Ruling GM) a town with a grain also grows back
    // streets and a bent heading. ON at the app boundary since Ruling IB (2026-11-28, `defaults()` above), OFF in
    // `WorldParams::defaults`. No reference control, and no user control either (Ruling IB: not offered, withheld by
    // `param_catalogue::EXCLUDED`); the row stays so a save records the key. A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read fresh whenever a layout is asked for, so it invalidates nothing.
    ParamSpec { key: "urban_parallel_streets", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Parallel streets", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.urban_parallel_streets), set_fn: |p, v| p.urban_parallel_streets = v != 0.0 },
    // Ruling FZ item 5 (2026-11-17): names for rivers and the landmark kinds the engine did not name
    // (`cartalith_civ::name_style`). ON at the app boundary, OFF in `WorldParams::defaults`; no reference
    // control. A save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read when the names are asked
    // for, so `param_catalogue::regen` calls it live.
    ParamSpec { key: "name_unnamed_kinds", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Name rivers, mounts, cliffs and holy sites", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.name_unnamed_kinds), set_fn: |p, v| p.name_unnamed_kinds = v != 0.0 },
    // Ruling IT item 2 (2026-12-05): river names along their runs and point-label candidates. ON at the app
    // boundary, OFF in `WorldParams::defaults`; internal (`NOT_OFFERED`). A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read by the shell's label pass only.
    ParamSpec { key: "labels_follow_lines", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River names along their rivers; labels try other places", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.labels_follow_lines), set_fn: |p, v| p.labels_follow_lines = v != 0.0 },
    // Ruling IW (2026-12-05): Temple, Tomb, Monument and Pilgrimage site in the landmark pass. ON at the app
    // boundary, OFF in `WorldParams::defaults`; internal (`NOT_OFFERED`). A save without the key loads OFF
    // (`LOADS_WHEN_ABSENT`). Read when the user runs the landmark pass, so it moves no generated field.
    ParamSpec { key: "landmark_cultural_kinds", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Temples, tombs, monuments and pilgrimage sites", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.landmark_cultural_kinds), set_fn: |p, v| p.landmark_cultural_kinds = v != 0.0 },
    // Ruling IW Q7 (2026-12-07): Pilgrimage site counts a town by the faith most of its people hold in the belief
    // layer. ON at the app boundary, OFF in `WorldParams::defaults`; internal (`NOT_OFFERED`). A save without the key
    // loads OFF (`LOADS_WHEN_ABSENT`). Read when the user runs the landmark pass, so it moves no generated field.
    ParamSpec { key: "landmark_pilgrim_belief", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Pilgrims counted by belief", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.landmark_pilgrim_belief), set_fn: |p, v| p.landmark_pilgrim_belief = v != 0.0 },
    // Ruling ET (2026-11-12): the lake water balance. ON at the app boundary,
    // OFF in `WorldParams::defaults`; no reference control (the reference
    // classifies lakes by per-cell rain). A save without the key loads OFF
    // (`apply_saved_state`), the lakes every world before the ruling had.
    // User-facing (New World and the generation settings).
    ParamSpec { key: "lake_balance", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Lake water balance (dry basins become playas)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.lake_balance), set_fn: |p, v| p.lake_balance = v != 0.0 },
    // Ruling JQ item 4 (2026-12-08): the drawn glacier layer and the Glacial feature landmark read the snowline in
    // metres by latitude. ON at the app boundary, OFF in `WorldParams::defaults` and on load without the key; not
    // offered (`NOT_OFFERED`): a row so a save records which snowline its ice was drawn at.
    ParamSpec { key: "glacier_ela_draw", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Drawn glaciers at the snowline in metres", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.glacier_ela_draw), set_fn: |p, v| p.glacier_ela_draw = v != 0.0 },
    // Ruling JN (2026-12-07): a pool the inflow cannot fill holds every cell its inflow pays for (no second
    // `LAKE_DEPTH` margin). ON at the app boundary, OFF in `WorldParams::defaults` and on load without the key; not
    // offered (`NOT_OFFERED`): a row so a save records which lake rule classified its water.
    ParamSpec { key: "lake_inflow_fill", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A pool fills as far as its inflow pays", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.lake_inflow_fill), set_fn: |p, v| p.lake_inflow_fill = v != 0.0 },
    // Ruling BH's switch (`GEOLOGY_FIRST_SCOPE.md` §6.1): ON at the app
    // boundary, OFF in `WorldParams::defaults`. A row so a save records which
    // model its world was generated with; **no GUI control** (§6.1) -- no
    // workspace lists this key. GF-9 deletes it.
    ParamSpec { key: "geology_model", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Geology-first lithology model", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.geology_model), set_fn: |p, v| p.geology_model = v != 0.0 },
    // GF-2's switch (`GEOLOGY_FIRST_SCOPE.md` §5.6): OFF at both boundaries
    // until the bars pass. A row so a save records whether its world's
    // processes read rock; no GUI control, like `geology_model`.
    ParamSpec { key: "geology_processes", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Landform processes read the rock column", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.geology_processes), set_fn: |p, v| p.geology_processes = v != 0.0 },
    // GF-11's relief switch (`GEOLOGY_FIRST_SCOPE.md` §4.16): OFF at both
    // boundaries until GF-13. A row so a save records whether its world was
    // constructed; no GUI control, like `geology_processes`.
    ParamSpec { key: "relief_model", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Rock-aware relief construction", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.relief_model), set_fn: |p, v| p.relief_model = v != 0.0 },
    // GF-5's karst switch (`GEOLOGY_FIRST_SCOPE.md` §4.6): on in `defaults()`
    // since Ruling IU item 1 (2026-12-05), off in `WorldParams::defaults`. A row so a save records whether its world dissolved
    // limestone and seeded its rivers with permeability-reduced runoff; no
    // GUI control, like `relief_model`.
    ParamSpec { key: "geology_karst", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Karst dissolution and permeable runoff", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.geology_karst), set_fn: |p, v| p.geology_karst = v != 0.0 },
    // GF-6's carve switch (`GEOLOGY_FIRST_SCOPE.md` §4.7): on in `defaults()`
    // since Ruling IU item 1 (2026-12-05), off in `WorldParams::defaults`. A row so a save records whether its valleys were cut to a
    // rock-dependent width; no GUI control, like `geology_karst`.
    ParamSpec { key: "geology_carve", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Valley width reads rock", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.geology_carve), set_fn: |p, v| p.geology_carve = v != 0.0 },
    // R1.5 C-2's switch: ON at the app boundary and after opening any save (`R15_FIXES`), OFF in `WorldParams::defaults`. A saved
    // `true` therefore says what the next regenerate does, not which order made the stored land. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "gen.causal_tail", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Surface processes in causal order", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.causal_tail), set_fn: |p, v| p.causal_tail = v != 0.0 },
    // R1.5 LC-32's and OG-11c's switches, as `gen.causal_tail`. The first is read on planets only, the second on regions only. How the
    // stored volcanoes lie over the date line is in their marks (`volcano_attr::stands_over_the_line`), not here.
    ParamSpec { key: "gen.seam_fit", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A planet's land fits at the date line", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.seam_fit), set_fn: |p, v| p.seam_fit = v != 0.0 },
    ParamSpec { key: "gen.largest_sea_open", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A region's largest sea is open sea", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.largest_sea_open), set_fn: |p, v| p.largest_sea_open = v != 0.0 },
    // R1.5 SW-2's switches of the land, as `gen.causal_tail`; `civ.rock_column` stands in the `civ` group.
    ParamSpec { key: "gen.geology_cover", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "The continents wear their sediments", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.geology_cover), set_fn: |p, v| p.geology_cover = v != 0.0 },
    ParamSpec { key: "gen.rebound_lifts_beds", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A rebound lifts the beds with the land", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.rebound_lifts_beds), set_fn: |p, v| p.rebound_lifts_beds = v != 0.0 },
    ParamSpec { key: "gen.collapse_below_sea", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A caldera below the sea stays there", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.collapse_below_sea), set_fn: |p, v| p.collapse_below_sea = v != 0.0 },
    // R1.5 C-4's switch, as `gen.causal_tail`.
    ParamSpec { key: "gen.relief_reads_rock", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Hills outside the mountain belts follow the rock", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.relief_reads_rock), set_fn: |p, v| p.relief_reads_rock = v != 0.0 },
    // R1.5 C-13's switch, as `gen.causal_tail`. How the stored sea floor was made is the world's own record (`WorldState::sea_floor_settled`).
    ParamSpec { key: "gen.sea_floor_earth", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "The sea is as deep as Earth's", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.sea_floor_earth), set_fn: |p, v| p.sea_floor_earth = v != 0.0 },
    ParamSpec { key: "use_gpu", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "GPU acceleration", unit: "", reference_control: "gpuToggle",
        get_fn: |p| Value::Bool(p.use_gpu), set_fn: |p, v| p.use_gpu = v != 0.0 },

    // ---- planet ----------------------------------------------------------
    ParamSpec { key: "planet.g", group: "planet", kind: Kind::Float, min: 0.30, max: 2.50, step: 0.05,
        label: "Gravity", unit: "g", reference_control: "pg",
        get_fn: |p| Value::Num(p.planet.g), set_fn: |p, v| p.planet.g = v },
    ParamSpec { key: "planet.rotation_hours", group: "planet", kind: Kind::Float, min: 6.0, max: 96.0, step: 1.0,
        label: "Day length", unit: "h", reference_control: "prot",
        get_fn: |p| Value::Num(p.planet.rotation_hours), set_fn: |p, v| p.planet.rotation_hours = v },
    ParamSpec { key: "planet.axial_tilt_deg", group: "planet", kind: Kind::Float, min: 0.0, max: 45.0, step: 0.5,
        label: "Axial tilt", unit: "\u{b0}", reference_control: "ptilt",
        get_fn: |p| Value::Num(p.planet.axial_tilt_deg), set_fn: |p, v| p.planet.axial_tilt_deg = v },

    // ---- world structure -------------------------------------------------
    ParamSpec { key: "world_structure.enabled", group: "world_structure", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Enable continental steering", unit: "", reference_control: "wsEnabled",
        get_fn: |p| Value::Bool(p.world_structure.enabled), set_fn: |p, v| { p.world_structure.enabled = v != 0.0; crate::apply_world_structure_derivation(p); } },
    ParamSpec { key: "world_structure.continentality", group: "world_structure", kind: Kind::Float, min: 0.01, max: 0.90, step: 0.01,
        label: "Continentality", unit: "", reference_control: "wsCont",
        get_fn: |p| Value::Num(p.world_structure.continentality), set_fn: |p, v| p.world_structure.continentality = v },
    ParamSpec { key: "world_structure.fragmentation", group: "world_structure", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Fragmentation", unit: "", reference_control: "wsFrag",
        get_fn: |p| Value::Num(p.world_structure.fragmentation), set_fn: |p, v| { p.world_structure.fragmentation = v; crate::apply_world_structure_derivation(p); } },
    ParamSpec { key: "world_structure.tectonic_energy", group: "world_structure", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Tectonic energy", unit: "", reference_control: "wsTect",
        get_fn: |p| Value::Num(p.world_structure.tectonic_energy), set_fn: |p, v| { p.world_structure.tectonic_energy = v; crate::apply_world_structure_derivation(p); } },
    ParamSpec { key: "world_structure.ocean_depth", group: "world_structure", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Ocean depth", unit: "", reference_control: "wsOcean",
        get_fn: |p| Value::Num(p.world_structure.ocean_depth), set_fn: |p, v| p.world_structure.ocean_depth = v },
    ParamSpec { key: "world_structure.hotspot_density", group: "world_structure", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Hotspot density", unit: "", reference_control: "wsHot",
        get_fn: |p| Value::Num(p.world_structure.hotspot_density), set_fn: |p, v| { p.world_structure.hotspot_density = v; crate::apply_world_structure_derivation(p); } },

    // ---- tectonics -------------------------------------------------------
    ParamSpec { key: "tect.plates", group: "tectonics", kind: Kind::Int, min: 4.0, max: 40.0, step: 1.0,
        label: "Plates", unit: "", reference_control: "plates",
        get_fn: |p| Value::Num(p.tect.plates as f64), set_fn: |p, v| p.tect.plates = v as usize },
    ParamSpec { key: "tect.vel", group: "tectonics", kind: Kind::Float, min: 0.0, max: 2.0, step: 0.02,
        label: "Drift", unit: "\u{d7}", reference_control: "vel",
        get_fn: |p| Value::Num(p.tect.vel), set_fn: |p, v| p.tect.vel = v },
    ParamSpec { key: "tect.warp", group: "tectonics", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Warp", unit: "", reference_control: "warp",
        get_fn: |p| Value::Num(p.tect.warp), set_fn: |p, v| p.tect.warp = v },
    ParamSpec { key: "tect.blur_r", group: "tectonics", kind: Kind::Float, min: 2.0, max: 42.0, step: 0.4,
        label: "Uplift spread", unit: "px", reference_control: "sigma",
        get_fn: |p| Value::Num(p.tect.blur_r), set_fn: |p, v| p.tect.blur_r = v },
    ParamSpec { key: "tect.alpha", group: "tectonics", kind: Kind::Float, min: 0.0, max: 1.2, step: 0.012,
        label: "Tectonic \u{3b1}", unit: "", reference_control: "alpha",
        get_fn: |p| Value::Num(p.tect.alpha), set_fn: |p, v| p.tect.alpha = v },
    ParamSpec { key: "tect.beta", group: "tectonics", kind: Kind::Float, min: 0.0, max: 0.6, step: 0.006,
        label: "Noise \u{3b2}", unit: "", reference_control: "beta",
        get_fn: |p| Value::Num(p.tect.beta), set_fn: |p, v| p.tect.beta = v },
    ParamSpec { key: "tect.age_inf", group: "tectonics", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Erosion / age", unit: "", reference_control: "age",
        get_fn: |p| Value::Num(p.tect.age_inf), set_fn: |p, v| p.tect.age_inf = v },
    ParamSpec { key: "tect.ridged", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Ridged mountain detail", unit: "", reference_control: "ridged",
        get_fn: |p| Value::Bool(p.tect.ridged), set_fn: |p, v| p.tect.ridged = v != 0.0 },
    ParamSpec { key: "tect.flexure", group: "tectonics", kind: Kind::Float, min: 0.0, max: 0.36, step: 0.006,
        label: "Flexure F", unit: "", reference_control: "flexure",
        get_fn: |p| Value::Num(p.tect.flexure), set_fn: |p, v| p.tect.flexure = v },
    ParamSpec { key: "tect.hetero", group: "tectonics", kind: Kind::Float, min: 0.0, max: 0.16, step: 0.004,
        label: "Heterogeneity C", unit: "", reference_control: "hetero",
        get_fn: |p| Value::Num(p.tect.hetero), set_fn: |p, v| p.tect.hetero = v },
    ParamSpec { key: "tect.resist", group: "tectonics", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Rock resistance", unit: "", reference_control: "resist",
        get_fn: |p| Value::Num(p.tect.resist), set_fn: |p, v| p.tect.resist = v },
    ParamSpec { key: "tect.dynamic_lithology", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Dynamic lithology (exhumation hardens rock)", unit: "", reference_control: "dynLithChk",
        get_fn: |p| Value::Bool(p.tect.dynamic_lithology), set_fn: |p, v| p.tect.dynamic_lithology = v != 0.0 },
    ParamSpec { key: "tect.lloyd", group: "tectonics", kind: Kind::Int, min: 0.0, max: 8.0, step: 1.0,
        label: "Lloyd relaxation passes", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.tect.lloyd as f64), set_fn: |p, v| p.tect.lloyd = v as usize },
    // No reference control: the source names this as a constant
    // (`PLATE_BASE_BLUR_K`, v2.57), never a dial, and neither frozen snapshot
    // has it. ON at the app boundary, OFF in `WorldParams::defaults`.
    ParamSpec { key: "tect.narrow_plate_base_blur", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Coastline leaves the plate outlines", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.narrow_plate_base_blur), set_fn: |p, v| p.tect.narrow_plate_base_blur = v != 0.0 },
    // No reference control: a port-only term (Ruling CU item 1). ON at the app
    // boundary, OFF in `WorldParams::defaults`. A save without the key loads
    // OFF (`apply_saved_state`).
    ParamSpec { key: "tect.orogen_relief", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Ridged mountain ranges in the orogenic belts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.orogen_relief), set_fn: |p, v| p.tect.orogen_relief = v != 0.0 },
    // No reference control: a port-only term (Ruling DB item 3). ON at the app
    // boundary, OFF in `WorldParams::defaults`. A save without the key loads
    // OFF (`apply_saved_state`). Inert unless `tect.orogen_relief` is on.
    ParamSpec { key: "tect.high_ceiling", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Higher world ceiling (tall volcanoes keep their summits)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.high_ceiling), set_fn: |p, v| p.tect.high_ceiling = v != 0.0 },
    // Ruling IQ item 2 (2026-12-01): irregular gully spacing where the lattice clamp binds. ON at the app boundary,
    // OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "tect.orogen_gully_irregular", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Irregular gully spacing on coarse worlds", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.orogen_gully_irregular), set_fn: |p, v| p.tect.orogen_gully_irregular = v != 0.0 },
    // The multi-ridge port (owner 2026-12-13; source v2.35, `RC_ENGINE_CHANGES.md` §6b.1): the crossing-number
    // junction predicate for the plate-boundary tracer. ON at the app boundary, OFF in `WorldParams::defaults` and for
    // a save without the key. Not offered (`NOT_OFFERED`). Reaches terrain only with World Structure on.
    ParamSpec { key: "tect.boundary_crossing_number", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Trace plate margins through diagonal steps", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.boundary_crossing_number), set_fn: |p, v| p.tect.boundary_crossing_number = v != 0.0 },
    // BR-1 (owner Ruling KC D1, 2026-12-13; `MOUNTAIN_BELT_REALISM_STUDY.md` section 7.1): a World Structure region is a
    // window onto a planet's plates. ON at the app boundary, OFF in `WorldParams::defaults` and for a save without the
    // key. Not offered (`NOT_OFFERED`). Reaches terrain only with World Structure on and on a map that does not wrap.
    ParamSpec { key: "tect.planet_window", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Region plates from a planet's plate layout", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.planet_window), set_fn: |p, v| p.tect.planet_window = v != 0.0 },
    // BR-2 and LB-2 (owner Rulings KC D2 and KE, 2026-12-13; `MOUNTAIN_BELT_REALISM_STUDY.md` sections 7 and 10.5):
    // collision and ocean-continent margins drawn as zones in km from their tectonics and foreland column. ON at the
    // app boundary (Ruling KF, `params::defaults`), OFF in `WorldParams::defaults` and for a save without the key. Not
    // offered (`NOT_OFFERED`).
    // Reaches terrain only with World Structure on and on a map with a planet frame (a window or a world map), and
    // there through Ruling KF's gate (`cartalith_terrain::belt::belts_on`): the planet and windows of 3 200 km and
    // wider always, a narrower window only with a belt-sized collision margin.
    ParamSpec { key: "tect.belt_zones", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Mountain belts as zones in kilometres", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.belt_zones), set_fn: |p, v| p.tect.belt_zones = v != 0.0 },
    // BR-3 and LB-3: the fold field over the belts (`TectonicParams::belt_folds`); hidden (`NOT_OFFERED`), on for new
    // worlds, off for a save without the key.
    ParamSpec { key: "tect.belt_folds", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Folds in the mountain belts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.belt_folds), set_fn: |p, v| p.tect.belt_folds = v != 0.0 },
    // The causal belt pipeline (`TectonicParams::belt_causal`, Rulings KK and KM); on for new worlds since CB-9, off
    // for a save without the key. Offered as "New mountain ranges (early version)" from Ruling KV (2026-12-15) until
    // CB-9 hid it (`NOT_OFFERED`, Ruling LA (ap), 2026-12-21). Its `set_fn` writes all three `BELT_PIPELINE` switches
    // (Ruling LA (ap): the half pipeline, causal belts without their sheets and rock, is never made by a write); a save
    // still loads each key as written (`apply_saved_state` applies this row first and restores absent keys after).
    // Must never be given a `set_fn` that writes only itself.
    ParamSpec { key: "tect.belt_causal", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "New mountain ranges", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.belt_causal),
        set_fn: |p, v| (p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock) = (v != 0.0, v != 0.0, v != 0.0) },
    // The causal pipeline's thrust sheets on wide bare flanks (`TectonicParams::belt_sheets`, Ruling LA (e)); hidden
    // (`NOT_OFFERED`), on for new worlds since CB-9 (2026-12-21), off for a save without the key.
    ParamSpec { key: "tect.belt_sheets", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Thrust sheets on wide mountain flanks", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.belt_sheets), set_fn: |p, v| p.tect.belt_sheets = v != 0.0 },
    // The causal pipeline's rock types (`TectonicParams::belt_rock`, CB-7, Ruling LA (r)); hidden (`NOT_OFFERED`), off
    // on for new worlds since CB-9 (2026-12-21), off for a save without the key.
    ParamSpec { key: "tect.belt_rock", group: "tectonics", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Rock types in mountain belts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.tect.belt_rock), set_fn: |p, v| p.tect.belt_rock = v != 0.0 },

    // ---- volcanism & impacts --------------------------------------------
    ParamSpec { key: "volc.count", group: "volcanism", kind: Kind::Int, min: 0.0, max: 100.0, step: 1.0,
        label: "Volcanoes", unit: "", reference_control: "volc",
        get_fn: |p| Value::Num(p.volc.count as f64), set_fn: |p, v| p.volc.count = v as i32 },
    ParamSpec { key: "volc.age", group: "volcanism", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Volcano age", unit: "", reference_control: "volca",
        get_fn: |p| Value::Num(p.volc.age), set_fn: |p, v| p.volc.age = v },
    ParamSpec { key: "volc.provinces", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Provinces & arc/rift placement", unit: "", reference_control: "volcProv",
        get_fn: |p| Value::Bool(p.volc.provinces), set_fn: |p, v| p.volc.provinces = v != 0.0 },
    // No reference counterpart: the reference has no transform-exclusion
    // control, because it never noticed it was placing arcs on transforms.
    // Defaulted ON at the app boundary on the owner's ruling 1 of 2026-09-02
    // (`DECISIONS.md` §7l-ii), and OFF in `WorldParams::defaults`, which stays
    // the goldens' parity baseline -- same shape as `crater.physical_model`.
    ParamSpec { key: "volc.exclude_transform", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Exclude transform margins", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.exclude_transform), set_fn: |p, v| p.volc.exclude_transform = v != 0.0 },
    // No reference counterpart either: the reference stamps one cone shape at
    // every scale and has no control for the thing it does not distinguish.
    // Also ON at the app boundary on the same ruling.
    ParamSpec { key: "volc.edifice_model", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Shaped edifices (shield/strato/cone)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.edifice_model), set_fn: |p, v| p.volc.edifice_model = v != 0.0 },
    // Owner Ruling CO (2026-10-18): fill the closed hollows on edifice flanks
    // in the final field. ON at the app boundary, OFF in
    // `WorldParams::defaults`. A row so a save records whether its world was
    // filled; a save without the key reloads OFF (`apply_saved_state`). No
    // GUI control: no workspace lists this key.
    ParamSpec { key: "volc.fill_edifice_pits", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Drain volcano flank pits", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.fill_edifice_pits), set_fn: |p, v| p.volc.fill_edifice_pits = v != 0.0 },
    // VA-5 (Ruling CW, 2026-10-24): cinder footprints at the cited H/W and
    // summit craters on most stratocones. ON at the app boundary since owner
    // Ruling CX item 1 (2026-10-24), OFF in `WorldParams::defaults`; a row so
    // a save records it; a save without the key reloads OFF
    // (`apply_saved_state`). No GUI row.
    ParamSpec { key: "volc.morphometry", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Volcano morphometry", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.morphometry), set_fn: |p, v| p.volc.morphometry = v != 0.0 },
    // Owner Ruling CX item 4 (2026-10-24): the grid-aware scoria-cone law
    // under the morphometry. ON at the app boundary, OFF in
    // `WorldParams::defaults`; a row so a save records it; a save without the
    // key reloads OFF (`apply_saved_state`). No GUI row.
    ParamSpec { key: "volc.cinder_grid_law", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Scoria cones sized for the grid", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.cinder_grid_law), set_fn: |p, v| p.volc.cinder_grid_law = v != 0.0 },
    // Ruling IU item 4 (2026-12-05): no scoria cone where its 2.5-cell floor is over 5 km on the ground. ON at the
    // app boundary, OFF in `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    // Inert unless `volc.cinder_grid_law` (and the morphometry) is on.
    ParamSpec { key: "volc.cinder_floor_cull", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "No scoria cone where its floor exceeds 5 km", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.cinder_floor_cull), set_fn: |p, v| p.volc.cinder_floor_cull = v != 0.0 },
    // Ruling CO item 2 (2026-12-01): flank gullies by kind, capped by the cone. Built and OFF at both boundaries
    // until the owner switches it on (see `defaults`); OFF for a save without the key. Not offered (`NOT_OFFERED`).
    // Inert unless `volc.morphometry` is on.
    ParamSpec { key: "volc.gully_by_kind", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Volcano gullies spaced by kind", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.gully_by_kind), set_fn: |p, v| p.volc.gully_by_kind = v != 0.0 },
    // Owner Ruling CX item 6 (2026-10-24): active craters stay dry. ON at the
    // app boundary, OFF in `WorldParams::defaults`; a row so a save records
    // it; a save without the key reloads OFF (`apply_saved_state`). No GUI row.
    ParamSpec { key: "volc.dry_active_craters", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Active craters stay dry", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.dry_active_craters), set_fn: |p, v| p.volc.dry_active_craters = v != 0.0 },
    // Port-only (Ruling DB item 2): ON at the app boundary, OFF in
    // `WorldParams::defaults`; a save without the key reloads OFF
    // (`apply_saved_state`). No GUI row.
    ParamSpec { key: "volc.lava_bench", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Young lava flows build benches at the sea", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.lava_bench), set_fn: |p, v| p.volc.lava_bench = v != 0.0 },
    // Port-only (VA-6, owner Rulings DG and DJ): the dome, the caldera age
    // rule, the maar, the supervolcano and the flood basalt are each ON at
    // the app boundary and OFF in `WorldParams::defaults`. A save without
    // a key reloads it OFF (`apply_saved_state`), so an old project reopens
    // as it was saved. No GUI row.
    ParamSpec { key: "volc.kind_dome", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Lava domes on young stratocones", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.kind_dome), set_fn: |p, v| p.volc.kind_dome = v != 0.0 },
    ParamSpec { key: "volc.kind_maar", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Maars beside scoria cones on wet ground", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.kind_maar), set_fn: |p, v| p.volc.kind_maar = v != 0.0 },
    ParamSpec { key: "volc.kind_caldera", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Old arc stratocones collapse into calderas", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.kind_caldera), set_fn: |p, v| p.volc.kind_caldera = v != 0.0 },
    ParamSpec { key: "volc.kind_supervolcano", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A supervolcano caldera where a hotspot sits under a continent", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.kind_supervolcano), set_fn: |p, v| p.volc.kind_supervolcano = v != 0.0 },
    ParamSpec { key: "volc.kind_flood_basalt", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A flood-basalt plateau, drawn only", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.kind_flood_basalt), set_fn: |p, v| p.volc.kind_flood_basalt = v != 0.0 },
    // The "Volcano leftovers" row (2026-12-13): ON at the app boundary, OFF in `WorldParams::defaults` and for a save
    // without the key. Not offered (`NOT_OFFERED`): rows so a save records which rule made its caldera and maars.
    ParamSpec { key: "volc.super_scalloped_rim", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Supervolcano caldera with a scalloped rim", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.super_scalloped_rim), set_fn: |p, v| p.volc.super_scalloped_rim = v != 0.0 },
    ParamSpec { key: "volc.maar_water_sites", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Maars sited by groundwater (rivers, lakes, the sea)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.maar_water_sites), set_fn: |p, v| p.volc.maar_water_sites = v != 0.0 },
    // R1.5 C-5's switch, as `gen.causal_tail`. How the stored volcanoes were stamped is the world's own record
    // (`WorldState::volcanoes_aged`).
    ParamSpec { key: "volc.age_weathering", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Volcanoes weathered by their own age", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.age_weathering), set_fn: |p, v| p.volc.age_weathering = v != 0.0 },
    // R1.5 C-7's switch, as `gen.causal_tail`.
    ParamSpec { key: "volc.young_after_ice", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Young volcanoes stand on what the ice left", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.young_after_ice), set_fn: |p, v| p.volc.young_after_ice = v != 0.0 },
    // R1.5 C-11's switch and the lava course's, as `gen.causal_tail`. The second is also read by every drawing of the flows, of a stored world too.
    ParamSpec { key: "volc.height_limit", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Volcanoes no higher than the highest of their kind", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.height_limit), set_fn: |p, v| p.volc.height_limit = v != 0.0 },
    ParamSpec { key: "volc.lava_course", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Lava runs downhill", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.lava_course), set_fn: |p, v| p.volc.lava_course = v != 0.0 },
    ParamSpec { key: "crater.count", group: "volcanism", kind: Kind::Int, min: 0.0, max: 200.0, step: 2.0,
        label: "Craters", unit: "", reference_control: "crat",
        get_fn: |p| Value::Num(p.crater.count as f64), set_fn: |p, v| p.crater.count = v as i32 },
    // How fast craters wear, 0-1 and unitless (`crater_age::slider_speed`, owner Ruling LC items 20 and 29): 0.5 the chosen speeds,
    // 0 a quarter of them, 1 four times; never none. NOT an elapsed time, and not `surface_age_myr` below, which is a geological
    // age in Myr. Without `crater.own_age` it shallows every crater alike instead (`DECISIONS.md` §7l-i).
    ParamSpec { key: "crater.age", group: "volcanism", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Crater age", unit: "", reference_control: "crata",
        get_fn: |p| Value::Num(p.crater.age), set_fn: |p, v| p.crater.age = v },
    // `DECISIONS.md` §7l. No `reference_control`: the reference has no such
    // control, because it has no such model. Defaulted ON at the app boundary
    // rather than in `WorldParams::defaults`, which stays the goldens' parity
    // baseline -- see the comment on `defaults`' own `crater` block.
    //
    // The label covers BOTH halves of the flag: it gates the area-density
    // count/size law (§7l) and the diffusive degradation that relaxes each
    // crater over `surface_age_myr` (`crater_degradation_tau`). It read
    // "Scale craters to map area" while it only did the first.
    ParamSpec { key: "crater.physical_model", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Physical crater model (map area + wear)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.crater.physical_model), set_fn: |p, v| p.crater.physical_model = v != 0.0 },
    // GEOLOGICAL, not the civilisation Timeline -- six orders of magnitude
    // apart and not convertible. See `cartalith_terrain::CRATER_SURFACE_AGE_MYR`.
    // Drives BOTH how many craters accumulated and how far each has since
    // relaxed; one exposure age, both consequences.
    ParamSpec { key: "crater.surface_age_myr", group: "volcanism", kind: Kind::Float, min: 0.0, max: 4000.0, step: 10.0,
        label: "Surface age", unit: "Myr", reference_control: "",
        get_fn: |p| Value::Num(p.crater.surface_age_myr), set_fn: |p, v| p.crater.surface_age_myr = v },
    // R1.5 C-6b's switch, as `gen.causal_tail`.
    ParamSpec { key: "crater.own_age", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Craters wear by their own age and ground", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.crater.own_age), set_fn: |p, v| p.crater.own_age = v != 0.0 },

    // ---- erosion (the stream-power pass carveRiverValleys runs) ----------
    // GF-7's geological clock (`GEOLOGY_FIRST_SCOPE.md` §4.12, Ruling BJ):
    // first in the group because it scales every process below ("at the top
    // of the stage, above the per-process groups"). 1.0 at both boundaries,
    // which is the identity by control flow, and it acts only with
    // `geology_processes` on. No reference control: the reference has no
    // clock. The stage-06 row dims it with its reason while the processes are
    // off (`world_workspace.gd`), and shows the effective counts beneath it.
    ParamSpec { key: "geo.age", group: "erosion", kind: Kind::Float, min: 0.25, max: 4.0, step: 0.05,
        label: "Geological age", unit: "\u{d7}", reference_control: "",
        get_fn: |p| Value::Num(p.geo_age), set_fn: |p, v| p.geo_age = v },
    ParamSpec { key: "stream.uplift", group: "erosion", kind: Kind::Float, min: 0.0, max: 0.4, step: 0.004,
        label: "Uplift", unit: "", reference_control: "sUp",
        get_fn: |p| Value::Num(p.stream.uplift), set_fn: |p, v| p.stream.uplift = v },
    ParamSpec { key: "stream.k", group: "erosion", kind: Kind::Float, min: 0.0, max: 0.03, step: 0.0003,
        label: "Channeling", unit: "", reference_control: "sK",
        get_fn: |p| Value::Num(p.stream.k), set_fn: |p, v| p.stream.k = v },
    ParamSpec { key: "stream.iters", group: "erosion", kind: Kind::Int, min: 4.0, max: 40.0, step: 1.0,
        label: "Iterations", unit: "", reference_control: "sIt",
        get_fn: |p| Value::Num(p.stream.iters as f64), set_fn: |p, v| p.stream.iters = v as i32 },
    ParamSpec { key: "stream.deposit", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Deposition", unit: "", reference_control: "sDep",
        get_fn: |p| Value::Num(p.stream.deposit), set_fn: |p, v| p.stream.deposit = v },
    ParamSpec { key: "stream.climate_k", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Rain \u{2192} erosion", unit: "", reference_control: "sClim",
        get_fn: |p| Value::Num(p.stream.climate_k), set_fn: |p, v| p.stream.climate_k = v },

    // ---- erosion passes (the reference's manual buttons, as parameters) ---
    // `GUI_GAP_REGISTER.md` §19 / WW-02 / MS-04 / MS-05, and
    // `crate::ErosionPassParams`' own doc comment for why these are
    // parameters here and buttons there. The six `.enabled` rows have an empty
    // `reference_control` for exactly that reason -- the reference's control is
    // a *button*, not a checkbox, so this port's toggle is a §7d addition and
    // says so. Every knob row *does* name its reference slider, and carries
    // that slider's real reachable range through its own `eparam` mapping.
    ParamSpec { key: "passes.velocity", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Velocity (momentum) erosion", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.velocity), set_fn: |p, v| p.passes.velocity = v != 0.0 },
    ParamSpec { key: "passes.velo_iters", group: "erosion", kind: Kind::Int, min: 10.0, max: 160.0, step: 1.0,
        label: "Velocity iterations", unit: "", reference_control: "vIt",
        get_fn: |p| Value::Num(p.passes.velo_iters as f64), set_fn: |p, v| p.passes.velo_iters = v as i32 },
    ParamSpec { key: "passes.velo_strength", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Velocity strength", unit: "", reference_control: "vStr",
        get_fn: |p| Value::Num(p.passes.velo_strength), set_fn: |p, v| p.passes.velo_strength = v },
    ParamSpec { key: "passes.velo_meander", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Velocity meander", unit: "", reference_control: "vMnd",
        get_fn: |p| Value::Num(p.passes.velo_meander), set_fn: |p, v| p.passes.velo_meander = v },
    ParamSpec { key: "passes.glacial", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Glacial erosion", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.glacial), set_fn: |p, v| p.passes.glacial = v != 0.0 },
    ParamSpec { key: "passes.glacial_snowline", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Snowline", unit: "", reference_control: "gSnow",
        get_fn: |p| Value::Num(p.passes.glacial_snowline), set_fn: |p, v| p.passes.glacial_snowline = v },
    // Ruling IQ item 1 (2026-12-01): the snowline in metres by latitude. ON at the app boundary, OFF in
    // `WorldParams::defaults` and for a save without the key. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "passes.glacial_ela", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Glacial snowline in metres by latitude", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.glacial_ela), set_fn: |p, v| p.passes.glacial_ela = v != 0.0 },
    ParamSpec { key: "passes.glacial_kg", group: "erosion", kind: Kind::Float, min: 0.01, max: 1.0, step: 0.01,
        label: "Glacial intensity", unit: "", reference_control: "gKg",
        get_fn: |p| Value::Num(p.passes.glacial_kg), set_fn: |p, v| p.passes.glacial_kg = v },
    ParamSpec { key: "passes.glacial_mg", group: "erosion", kind: Kind::Float, min: 0.0, max: 2.0, step: 0.05,
        label: "Glacial discharge exponent", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.passes.glacial_mg), set_fn: |p, v| p.passes.glacial_mg = v },
    ParamSpec { key: "passes.glacial_u_factor", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "U-width", unit: "", reference_control: "gUF",
        get_fn: |p| Value::Num(p.passes.glacial_u_factor), set_fn: |p, v| p.passes.glacial_u_factor = v },
    ParamSpec { key: "passes.glacial_passes", group: "erosion", kind: Kind::Int, min: 1.0, max: 30.0, step: 1.0,
        label: "Glacial passes", unit: "", reference_control: "gPas",
        get_fn: |p| Value::Num(p.passes.glacial_passes as f64), set_fn: |p, v| p.passes.glacial_passes = v as i32 },
    ParamSpec { key: "passes.coastal", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Coastal processes", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.coastal), set_fn: |p, v| p.passes.coastal = v != 0.0 },
    ParamSpec { key: "passes.wave_str", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Wave strength", unit: "", reference_control: "cWave",
        get_fn: |p| Value::Num(p.passes.wave_str), set_fn: |p, v| p.passes.wave_str = v },
    ParamSpec { key: "passes.estuary_depth", group: "erosion", kind: Kind::Float, min: 0.0, max: 0.2, step: 0.002,
        label: "Estuary depth", unit: "", reference_control: "cEst",
        get_fn: |p| Value::Num(p.passes.estuary_depth), set_fn: |p, v| p.passes.estuary_depth = v },
    ParamSpec { key: "passes.marsh_band", group: "erosion", kind: Kind::Float, min: 0.0, max: 0.1, step: 0.001,
        label: "Marsh band", unit: "", reference_control: "cMar",
        get_fn: |p| Value::Num(p.passes.marsh_band), set_fn: |p, v| p.passes.marsh_band = v },
    ParamSpec { key: "passes.coastal_passes", group: "erosion", kind: Kind::Int, min: 1.0, max: 15.0, step: 1.0,
        label: "Coastal passes", unit: "", reference_control: "cPas",
        get_fn: |p| Value::Num(p.passes.coastal_passes as f64), set_fn: |p, v| p.passes.coastal_passes = v as i32 },
    ParamSpec { key: "passes.hillslope", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Hillslope diffuse", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.hillslope), set_fn: |p, v| p.passes.hillslope = v != 0.0 },
    // The label says "also craters" ON PURPOSE. Owner ruling 2 of 2026-09-02
    // (`DECISIONS.md` §7l-ii) made this the world's one hillslope diffusivity:
    // `cartalith_terrain::crater_degradation_tau` reads it, so under
    // `crater.physical_model` -- on above -- moving this slider changes how worn
    // craters look, even with `passes.hillslope` off. A coupling the user cannot
    // see is worse than no coupling, so it is named in the control itself and
    // not only in the doc comments.
    ParamSpec { key: "passes.diffuse_d", group: "erosion", kind: Kind::Float, min: 0.002, max: 0.2, step: 0.002,
        label: "Diffusivity D (also weathers craters)", unit: "", reference_control: "edD",
        get_fn: |p| Value::Num(p.passes.diffuse_d), set_fn: |p, v| p.passes.diffuse_d = v },
    ParamSpec { key: "passes.diffuse_passes", group: "erosion", kind: Kind::Int, min: 1.0, max: 40.0, step: 1.0,
        label: "Diffuse passes", unit: "", reference_control: "edPas",
        get_fn: |p| Value::Num(p.passes.diffuse_passes as f64), set_fn: |p, v| p.passes.diffuse_passes = v as i32 },
    ParamSpec { key: "passes.sediment_fill", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Sediment fill (route + redeposit)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.sediment_fill), set_fn: |p, v| p.passes.sediment_fill = v != 0.0 },
    ParamSpec { key: "passes.sediment_capacity", group: "erosion", kind: Kind::Float, min: 0.0, max: 20.0, step: 0.5,
        label: "Sediment transport capacity", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.passes.sediment_capacity), set_fn: |p, v| p.passes.sediment_capacity = v },
    // 0 is off -- the reference's own slider starts at 2 because pressing the
    // button *is* the "on", which a parameter has no equivalent of.
    ParamSpec { key: "passes.evolve_cycles", group: "erosion", kind: Kind::Int, min: 0.0, max: 12.0, step: 1.0,
        label: "Evolve climate \u{2194} terrain cycles", unit: "", reference_control: "evoCyc",
        get_fn: |p| Value::Num(p.passes.evolve_cycles as f64), set_fn: |p, v| p.passes.evolve_cycles = v as i32 },
    // The seventh pass. Unlike the six above it, the reference gates its
    // button on `state.planet.tides.enabled` as well -- this toggle is both,
    // because turning it on is what builds the tide field it reads. See
    // `ErosionPassParams::tidal_flats`.
    ParamSpec { key: "passes.tidal_flats", group: "erosion", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Tidal flats (mudflat accretion)", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.passes.tidal_flats), set_fn: |p, v| p.passes.tidal_flats = v != 0.0 },
    ParamSpec { key: "passes.tidal_k", group: "erosion", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Tidal accretion rate", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.passes.tidal_k), set_fn: |p, v| p.passes.tidal_k = v },

    // ---- climate & biomes ------------------------------------------------
    ParamSpec { key: "climate.lat_n", group: "climate", kind: Kind::Float, min: -90.0, max: 90.0, step: 1.0,
        label: "North edge", unit: "\u{b0}", reference_control: "latN",
        get_fn: |p| Value::Num(p.climate.lat_n), set_fn: |p, v| p.climate.lat_n = v },
    ParamSpec { key: "climate.lat_s", group: "climate", kind: Kind::Float, min: -90.0, max: 90.0, step: 1.0,
        label: "South edge", unit: "\u{b0}", reference_control: "latS",
        get_fn: |p| Value::Num(p.climate.lat_s), set_fn: |p, v| p.climate.lat_s = v },
    ParamSpec { key: "climate.equator_temp", group: "climate", kind: Kind::Float, min: 0.0, max: 45.0, step: 1.0,
        label: "Equator temperature", unit: "\u{b0}C", reference_control: "teq",
        get_fn: |p| Value::Num(p.climate.equator_temp), set_fn: |p, v| p.climate.equator_temp = v },
    ParamSpec { key: "climate.pole_temp", group: "climate", kind: Kind::Float, min: -50.0, max: 10.0, step: 1.0,
        label: "Pole temperature", unit: "\u{b0}C", reference_control: "tpo",
        get_fn: |p| Value::Num(p.climate.pole_temp), set_fn: |p, v| p.climate.pole_temp = v },
    ParamSpec { key: "climate.lapse_rate", group: "climate", kind: Kind::Float, min: 0.0, max: 12.0, step: 0.1,
        label: "Lapse rate", unit: "\u{b0}C/km", reference_control: "lapse",
        get_fn: |p| Value::Num(p.climate.lapse_rate), set_fn: |p, v| p.climate.lapse_rate = v },
    ParamSpec { key: "climate.albedo_k", group: "climate", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Ice albedo", unit: "", reference_control: "albedo",
        get_fn: |p| Value::Num(p.climate.albedo_k), set_fn: |p, v| p.climate.albedo_k = v },
    ParamSpec { key: "climate.currents", group: "climate", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Ocean currents", unit: "", reference_control: "currents",
        get_fn: |p| Value::Bool(p.climate.currents), set_fn: |p, v| p.climate.currents = v != 0.0 },
    ParamSpec { key: "climate.current_k", group: "climate", kind: Kind::Float, min: 0.0, max: 3.0, step: 0.05,
        label: "Ocean-current strength", unit: "\u{d7}", reference_control: "",
        get_fn: |p| Value::Num(p.climate.current_k), set_fn: |p, v| p.climate.current_k = v },
    ParamSpec { key: "climate.terrain_wind_deflection", group: "climate", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Terrain wind deflection", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.climate.terrain_wind_deflection), set_fn: |p, v| p.climate.terrain_wind_deflection = v != 0.0 },

    // ---- weather - rainfall sim ------------------------------------------
    ParamSpec { key: "climate.w_iters", group: "weather", kind: Kind::Int, min: 20.0, max: 200.0, step: 5.0,
        label: "Iterations", unit: "", reference_control: "wIters",
        get_fn: |p| Value::Num(p.climate.w_iters as f64), set_fn: |p, v| p.climate.w_iters = v as i32 },
    ParamSpec { key: "climate.rain_k", group: "weather", kind: Kind::Float, min: 0.0, max: 2.0, step: 0.01,
        label: "Orographic", unit: "\u{d7}", reference_control: "rainK",
        get_fn: |p| Value::Num(p.climate.rain_k), set_fn: |p, v| p.climate.rain_k = v },
    ParamSpec { key: "climate.evap", group: "weather", kind: Kind::Float, min: 0.0, max: 0.3, step: 0.003,
        label: "Evaporation", unit: "", reference_control: "evap",
        get_fn: |p| Value::Num(p.climate.evap), set_fn: |p, v| p.climate.evap = v },
    ParamSpec { key: "climate.rain_dep", group: "weather", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.01,
        label: "Dryness", unit: "", reference_control: "rainDep",
        get_fn: |p| Value::Num(p.climate.rain_dep), set_fn: |p, v| p.climate.rain_dep = v },
    ParamSpec { key: "climate.ocean", group: "weather", kind: Kind::Float, min: 0.0, max: 2.0, step: 0.01,
        label: "Ocean supply", unit: "\u{d7}", reference_control: "ocean",
        get_fn: |p| Value::Num(p.climate.ocean), set_fn: |p, v| p.climate.ocean = v },
    ParamSpec { key: "climate.wind_manual", group: "weather", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Manual wind direction", unit: "", reference_control: "windModeSeg",
        get_fn: |p| Value::Bool(p.climate.wind_manual), set_fn: |p, v| p.climate.wind_manual = v != 0.0 },
    ParamSpec { key: "climate.wind_dir_deg", group: "weather", kind: Kind::Float, min: 0.0, max: 360.0, step: 5.0,
        label: "Wind direction", unit: "\u{b0}", reference_control: "windDir",
        get_fn: |p| Value::Num(p.climate.wind_dir_deg), set_fn: |p, v| p.climate.wind_dir_deg = v },
    ParamSpec { key: "climate.press_k", group: "weather", kind: Kind::Float, min: 0.0, max: 1.5, step: 0.05,
        label: "Pressure influence", unit: "", reference_control: "pressK",
        get_fn: |p| Value::Num(p.climate.press_k), set_fn: |p, v| p.climate.press_k = v },
    ParamSpec { key: "climate.zonal_k", group: "weather", kind: Kind::Float, min: 0.0, max: 1.5, step: 0.05,
        label: "Zonal belts", unit: "", reference_control: "zonalK",
        get_fn: |p| Value::Num(p.climate.zonal_k), set_fn: |p, v| p.climate.zonal_k = v },
    ParamSpec { key: "climate.ocean_hum", group: "weather", kind: Kind::Float, min: 0.0, max: 2.0, step: 0.01,
        label: "Sea-surface humidity", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.climate.ocean_hum), set_fn: |p, v| p.climate.ocean_hum = v },
    ParamSpec { key: "climate.bulk_evap", group: "weather", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Bulk aerodynamic evaporation", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.climate.bulk_evap), set_fn: |p, v| p.climate.bulk_evap = v != 0.0 },
    // Owner Ruling CM (2026-10-18): the rain field's coarse-to-full up-sample,
    // C2 B-spline instead of the reference's bilinear. ON at the app boundary,
    // OFF in `WorldParams::defaults`. A row so a save records which up-sample
    // its world was generated with; a save without the key reloads OFF
    // (`apply_saved_state`). No GUI control: no workspace lists this key.
    ParamSpec { key: "climate.rain_bspline", group: "weather", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Smooth (B-spline) rain up-sample", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.climate.rain_bspline), set_fn: |p, v| p.climate.rain_bspline = v != 0.0 },

    // ---- civilisation ----------------------------------------------------
    // `LARGE_ITEM_RULINGS.md`, owner 2026-08-31: "five re-entrant `#[func]`s
    // over an existing world, plus a civ `PARAMS` group". This is that group.
    //
    // These are the first rows in this table `generate_terrain` does not read
    // (see `crate::CivParams`); their consumer is
    // `compute_civilisation`, and the five `civ_*` `#[func]`s in `cartalith-godot`'s `lib.rs` are
    // what re-run it without re-generating terrain. Every default is the
    // reference's own, so the civ layer a default world gets is unchanged.
    //
    // The first four had four hand-written `#[func]` setters
    // (`set_villages_enabled`/`set_metropolis_enabled`/`set_recovery_phase`/
    // `set_biome_k_enabled`) and lived on `WorldGen` rather than in the
    // parameters. Those setters survive as one-line wrappers over these rows
    // -- `engine_bridge.gd` drives them -- but the values now round-trip
    // through a save like every other parameter, which they never did before.
    ParamSpec { key: "civ.villages", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Seed villages", unit: "", reference_control: "civVillagesChk",
        get_fn: |p| Value::Bool(p.civ.villages), set_fn: |p, v| p.civ.villages = v != 0.0 },
    ParamSpec { key: "civ.metropolis", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Imperial seats (metropolis tier)", unit: "", reference_control: "civMetropolisChk",
        get_fn: |p| Value::Bool(p.civ.metropolis), set_fn: |p, v| p.civ.metropolis = v != 0.0 },
    // `0..=4`, the reference's own `Math.max(0,Math.min(4,rp.value|0))`
    // (reference 26643). An `Int` row, so `set` rounds rather than rejects a
    // dropdown that hands back `2.0000001`.
    ParamSpec { key: "civ.recovery_phase", group: "civ", kind: Kind::Int, min: 0.0, max: 4.0, step: 1.0,
        label: "Post-collapse recovery phase", unit: "", reference_control: "civRecoveryPhase",
        get_fn: |p| Value::Num(f64::from(p.civ.recovery_phase)), set_fn: |p, v| p.civ.recovery_phase = v as i32 },
    ParamSpec { key: "civ.biome_k", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Biome carrying-capacity residual", unit: "", reference_control: "civBiomeKChk",
        get_fn: |p| Value::Bool(p.civ.biome_k), set_fn: |p, v| p.civ.biome_k = v != 0.0 },
    // Floor `0` (Ruling GI/HK, 2026-11-22): a world may have no faction at all. `0` is
    // `assign_territory`'s "unclaimed" sentinel, so every settlement is loose (Ruling GI:
    // base tech, loose garrisons) and, with `civ.city_states` on, the city-state spheres
    // cover them (`cartalith_civ::city_states`). Raising a minimum changes no output for a
    // value that was already allowed, so no `DECISIONS.md` section 7p switch gates it.
    // Ceiling `24` is this port's own judgement, and a soft limit rather than
    // a technical one -- `faction_rgb_default` hands anything past its 6-wide
    // Okabe-Ito palette to `roster::civ_faction_color`'s golden-angle hue
    // walk, which is well-defined for any index. What 24 bounds is legibility:
    // a hundred one-town "factions" is not a world, and their swatches stop
    // being tellable apart long before that.
    ParamSpec { key: "civ.factions", group: "civ", kind: Kind::Int, min: 0.0, max: 24.0, step: 1.0,
        label: "Factions", unit: "", reference_control: "",
        get_fn: |p| Value::Num(f64::from(p.civ.factions)), set_fn: |p, v| p.civ.factions = v as i32 },
    // `SETTLE_SEED_THRESH` is a suitability score in `[0,1]`, but the usable
    // range is much narrower: `build_settlement_suitability`'s output rarely
    // reaches 0.8, so a threshold above that settles nothing at all. `0.10`
    // at the bottom is where the suppression radius, not the score, becomes
    // the only thing limiting placement.
    ParamSpec { key: "civ.seed_thresh", group: "civ", kind: Kind::Float, min: 0.10, max: 0.80, step: 0.01,
        label: "Settlement suitability floor", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.civ.seed_thresh), set_fn: |p, v| p.civ.seed_thresh = v },
    // The radius is `max(6, floor(gw / this))`, so this is inversely
    // proportional to spacing: `8` on a 384-cell grid is a 48-cell radius
    // (a handful of settlements), `60` is the 6-cell floor (the densest the
    // suppression rule allows at any grid size).
    ParamSpec { key: "civ.seed_suppress_div", group: "civ", kind: Kind::Float, min: 8.0, max: 60.0, step: 1.0,
        label: "Settlement packing", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.civ.seed_suppress_div), set_fn: |p, v| p.civ.seed_suppress_div = v },
    // The reference's five Auto-populate count inputs (v2.11 lines
    // 1393-1399), each with that input's own `min`/`max`. On, they OVERRIDE
    // the two dials above outright -- `thresh 0.35` and a `suppR` derived from
    // the total, the reference's own substitution -- and cut the centrality
    // loop to one pass (`compute_civilisation`). Off, they are read by
    // nothing. See `CivParams::want_counts` for why this is a flag plus five
    // plain counts rather than five "blank-able" numbers.
    ParamSpec { key: "civ.fixed_counts", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Fixed settlement counts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.fixed_counts), set_fn: |p, v| p.civ.fixed_counts = v != 0.0 },
    ParamSpec { key: "civ.n_capital", group: "civ", kind: Kind::Int, min: 0.0, max: 50.0, step: 1.0,
        label: "Capitals", unit: "", reference_control: "civNCap",
        get_fn: |p| Value::Num(f64::from(p.civ.counts[0])), set_fn: |p, v| p.civ.counts[0] = v as i32 },
    ParamSpec { key: "civ.n_city", group: "civ", kind: Kind::Int, min: 0.0, max: 200.0, step: 1.0,
        label: "Cities", unit: "", reference_control: "civNCity",
        get_fn: |p| Value::Num(f64::from(p.civ.counts[1])), set_fn: |p, v| p.civ.counts[1] = v as i32 },
    ParamSpec { key: "civ.n_town", group: "civ", kind: Kind::Int, min: 0.0, max: 500.0, step: 1.0,
        label: "Towns", unit: "", reference_control: "civNTown",
        get_fn: |p| Value::Num(f64::from(p.civ.counts[2])), set_fn: |p, v| p.civ.counts[2] = v as i32 },
    ParamSpec { key: "civ.n_village", group: "civ", kind: Kind::Int, min: 0.0, max: 1000.0, step: 1.0,
        label: "Villages", unit: "", reference_control: "civNVil",
        get_fn: |p| Value::Num(f64::from(p.civ.counts[3])), set_fn: |p, v| p.civ.counts[3] = v as i32 },
    ParamSpec { key: "civ.n_hamlet", group: "civ", kind: Kind::Int, min: 0.0, max: 2000.0, step: 1.0,
        label: "Hamlets", unit: "", reference_control: "civNHam",
        get_fn: |p| Value::Num(f64::from(p.civ.counts[4])), set_fn: |p, v| p.civ.counts[4] = v as i32 },
    // Ruling AZ (2026-09-28, `LARGE_ITEM_RULINGS.md`): the garrison rule's
    // border-exposure scale, CIVIL ▸ Military ▸ Garrisons' own slider. Folded
    // in from a standalone `WorldGen` field (382945a) once the lock on this
    // file lifted -- the slider's range and default are unchanged from that
    // commit (`0.0..5.0` step `0.1`, default `1.0`), duplicated here as
    // literals from `cartalith_civ::pipeline::mil_world`'s own
    // `GARRISON_EXPOSURE_SCALE_MIN`/`MAX` rather than imported, since a row's
    // `min`/`max` here are `f64` literals by this table's own shape, not
    // `const` references -- every other row in this file does the same.
    // Read fresh by `mil_world`'s garrison computation, never
    // cached, so `params::invalidates` special-cases this one key rather
    // than let the `civ.*` wildcard claim it.
    ParamSpec { key: "civ.garrison_exposure_scale", group: "civ", kind: Kind::Float, min: 0.0, max: 5.0, step: 0.1,
        label: "Garrison border-exposure scale", unit: "\u{d7}", reference_control: "",
        get_fn: |p| Value::Num(p.civ.garrison_exposure_scale), set_fn: |p, v| p.civ.garrison_exposure_scale = v },
    // Ruling GK (owner 2026-11-22): unclaimed settlements keep their own
    // garrison in a world with factions too. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control (the reference has no
    // garrisons). A save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read
    // fresh at every garrison read, like the exposure scale, so `invalidates`
    // carves it out of the `civ.*` wildcard too.
    ParamSpec { key: "civ.loose_garrisons", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Unclaimed settlements keep their own garrison", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.loose_garrisons), set_fn: |p, v| p.civ.loose_garrisons = v != 0.0 },
    // Owner Ruling GO (2026-11-22): how strongly borders follow terrain. 0.6 at
    // the app boundary, 0 in `WorldParams::defaults` (today's territory exactly);
    // no reference control. A save without the key loads 0. Read by
    // `compute_civilisation`'s territory, and (Ruling HR) its provinces.
    ParamSpec { key: "civ.border_friction", group: "civ", kind: Kind::Float, min: 0.0, max: 1.0, step: 0.05,
        label: "Borders follow terrain", unit: "", reference_control: "",
        get_fn: |p| Value::Num(p.civ.border_friction), set_fn: |p, v| p.civ.border_friction = v },
    // Finding F26 under Ruling GL (2026-11-22): city-states and spheres of
    // influence. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control (the reference has no city-states). A save without the
    // key loads OFF (`LOADS_WHEN_ABSENT`). Read live by the sphere view, never
    // by `compute_civilisation`, so `invalidates` carves it out of `civ.*`.
    ParamSpec { key: "civ.city_states", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "City-states with spheres of influence", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.city_states), set_fn: |p, v| p.civ.city_states = v != 0.0 },
    // Ruling EU item 1 (2026-11-12): shared road trunks. ON at the app
    // boundary, OFF in `WorldParams::defaults`; no reference control (the
    // reference has no such pass). A save without the key loads OFF
    // (`apply_saved_state`), so an old world's Recompute rebuilds the roads it
    // had. Read by `compute_civilisation`, so the `civ.*` wildcard in
    // `invalidates` marks the civ layer stale, which is true of it.
    ParamSpec { key: "civ.merge_ways", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Merge roads into shared trunks", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.merge_ways), set_fn: |p, v| p.civ.merge_ways = v != 0.0 },
    // Ruling EX (owner report 2026-11-14): the river frontage suitability
    // term and the river constraint (its follow-ups, the same day), so a river
    // town sits on its river. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control (the reference has no such
    // term). A save without the key loads OFF (`LOADS_WHEN_ABSENT`), so an old
    // world's regenerate places its towns where they were. Read by
    // `compute_civilisation`, so the `civ.*` wildcard in `invalidates` marks the
    // civ layer stale, which is true of it.
    ParamSpec { key: "civ.river_front", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns sit on their river", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.river_front), set_fn: |p, v| p.civ.river_front = v != 0.0 },
    // Ruling FF item 5 (owner 2026-11-15): town siting and the road network read
    // the map's own river network. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control (the reference always
    // rebuilds). A save without the key loads OFF (`LOADS_WHEN_ABSENT`). Read by
    // `compute_civilisation`, so the `civ.*` wildcard marks the civ layer stale.
    ParamSpec { key: "civ.map_rivers", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns and roads use the map's rivers", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.map_rivers), set_fn: |p, v| p.civ.map_rivers = v != 0.0 },
    // Ruling FF item 6 (owner 2026-11-15): the harbour badge (port, sea lanes)
    // needs sea in the town box. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control. A save without the key
    // loads OFF. Read by `compute_civilisation` and the Settlement tool's drop.
    ParamSpec { key: "civ.harbour_box", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Harbours need sea in the town", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.harbour_box), set_fn: |p, v| p.civ.harbour_box = v != 0.0 },
    // Ruling FI items 1 and 3 (owner 2026-11-16): port candidates nudged to the
    // shore. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control. A save without the key loads OFF. Read by
    // `compute_civilisation`'s placement.
    ParamSpec { key: "civ.port_shore", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Port towns move to the shore", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.port_shore), set_fn: |p, v| p.civ.port_shore = v != 0.0 },
    // Owner finding F16/F39 (2026-11-21): sea lanes call at ports,
    // stop running side by side and share trunks. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control. A save without the key loads OFF. Read by
    // `compute_civilisation`'s sea routes.
    ParamSpec { key: "civ.sea_lanes", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Sea lanes call at ports and share trunks", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.sea_lanes), set_fn: |p, v| p.civ.sea_lanes = v != 0.0 },
    // Ruling JZ (owner 2026-12-12): a town on a navigable river whose mouth lies within
    // `cartalith_civ::river_port::RIVER_PORT_MOUTH_KM` is a port at the mouth for the sea routes.
    // ON at the app boundary, OFF in `WorldParams::defaults`; no reference control; not offered
    // (`NOT_OFFERED`). A save without the key loads OFF. Read by `compute_civilisation`'s sea routes.
    ParamSpec { key: "civ.river_ports", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "River towns near the sea take sea routes at the mouth", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.river_ports), set_fn: |p, v| p.civ.river_ports = v != 0.0 },
    // Owner finding F36 (2026-11-21): river-confluence and stronger coast terms in
    // the siting ranking. ON at the app boundary, OFF in `WorldParams::defaults`;
    // no reference control. A save without the key loads OFF. Read by
    // `compute_civilisation`'s suitability.
    ParamSpec { key: "civ.site_map_terms", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns favour river confluences and coasts", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.site_map_terms), set_fn: |p, v| p.civ.site_map_terms = v != 0.0 },
    // Owner finding F27 / Ruling GL (2026-11-22): settlements founded at road junctions. ON at the
    // app boundary, OFF in `WorldParams::defaults`; no reference control. A save without the key
    // loads OFF. Read by `compute_civilisation` and the recovery timeline.
    ParamSpec { key: "civ.junction_settlements", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Hamlets arise where roads meet", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.junction_settlements), set_fn: |p, v| p.civ.junction_settlements = v != 0.0 },
    // Owner Ruling HG (2026-11-22): settlement markers stand on the river bank. ON at the app
    // boundary, OFF in `WorldParams::defaults`; no reference control. A save without the key loads
    // OFF. Read by `WorldGen::settlement_bank_offsets` (the marker) and, since Ruling HM (2026-11-23),
    // by the town layout: with it on a river town is laid round the drawn river's edge with a river
    // as wide as the map draws it (`bank_site::town_origin`, `urban_bridge`), which moves layouts.
    ParamSpec { key: "civ.bank_sites", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Settlements stand on the river bank", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.bank_sites), set_fn: |p, v| p.civ.bank_sites = v != 0.0 },
    // Ruling FI item 2 (owner 2026-11-16): every drawn river crossing charged.
    // ON at the app boundary, OFF in `WorldParams::defaults`; no reference
    // control. A save without the key loads OFF. Read by `compute_civilisation`'s
    // road network.
    ParamSpec { key: "civ.map_crossings", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Roads pay to cross every drawn river", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.map_crossings), set_fn: |p, v| p.civ.map_crossings = v != 0.0 },
    // Ruling FK item 2 (owner 2026-11-16): a port candidate within about 4 km of
    // the ocean. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control. A save without the key loads OFF. Read by
    // `compute_civilisation`'s placement.
    ParamSpec { key: "civ.port_reach", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Ports only within about 4 km of the sea", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.port_reach), set_fn: |p, v| p.civ.port_reach = v != 0.0 },
    // F33 (owner finding 2026-11-21): the Journey Planner names a stage for the biome over most of its km, not
    // the neighbour a short stage was merged into. ON at the app boundary, OFF in `WorldParams::defaults`; no
    // reference control. A save without the key loads OFF. Read when a journey is planned, so it invalidates
    // nothing.
    ParamSpec { key: "civ.planner_dominant_biome", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Planner names a stage for its main biome", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.planner_dominant_biome), set_fn: |p, v| p.civ.planner_dominant_biome = v != 0.0 },
    // Ruling IM (owner 2026-11-29, built by Ruling IN item 2): new journeys read the river's current as a speed
    // from discharge and slope and measure river legs along the drawn river. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control; not offered (`NOT_OFFERED`). A save without the key loads
    // OFF. Read only when a journey is created (the journey keeps its own copy), so it invalidates nothing.
    ParamSpec { key: "civ.jp_river_current_im", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Journeys read the river current as a speed", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.jp_river_current_im), set_fn: |p, v| p.civ.jp_river_current_im = v != 0.0 },
    // Ruling IP (owner 2026-11-30): new journeys use the rebalanced river hull table. ON at the app boundary,
    // OFF in `WorldParams::defaults`; no reference control; not offered (`NOT_OFFERED`). A save without the key
    // loads OFF. Read only when a journey is created (the journey keeps its own copy), so it invalidates nothing.
    ParamSpec { key: "civ.jp_hull_table_io", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Journeys use the rebalanced river hull table", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.jp_hull_table_io), set_fn: |p, v| p.civ.jp_hull_table_io = v != 0.0 },
    // Ruling IP follow-up (2026-12-07): the hold counts the people aboard. ON at the app boundary, OFF in
    // `WorldParams::defaults`; no reference control; not offered (`NOT_OFFERED`). A save without the key loads
    // OFF. Read only when a journey is created (the journey keeps its own copy), so it invalidates nothing.
    ParamSpec { key: "civ.jp_hull_pax_io", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "A hull's hold counts the people aboard", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.jp_hull_pax_io), set_fn: |p, v| p.civ.jp_hull_pax_io = v != 0.0 },
    // Ruling KI (2026-12-13): a journey's current reads a carved bed's slope on the valley beside it. ON at the
    // app boundary, OFF in `WorldParams::defaults`; no reference control; not offered (`NOT_OFFERED`). A save
    // without the key loads OFF. Read only when a journey is created (the journey keeps its own copy).
    ParamSpec { key: "civ.jp_river_reading_ki", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Journeys read a carved river's slope on its valley", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.jp_river_reading_ki), set_fn: |p, v| p.civ.jp_river_reading_ki = v != 0.0 },
    // Ruling FO item 1 (owner 2026-11-16): every generated settlement gets a founding year. ON at the app
    // boundary, OFF in `WorldParams::defaults`; no reference control. A save without the key loads OFF.
    // Read by `compute_civilisation`, which stamps `PlaceExtras::founded`.
    ParamSpec { key: "civ.founding_year", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Settlements have a founding year", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.founding_year), set_fn: |p, v| p.civ.founding_year = v != 0.0 },
    // Owner request 2026-11-13 (New World's base technology, next to the recovery phase): the
    // `AG_TECH_LEVELS` index every faction's roster row is seeded with. `0..=5` is the table's own length; an `Int`
    // row, so a dropdown's `2.0000001` rounds rather than is rejected. Default `1` (`traditionalAgrarian`) is the
    // reference's own default for every faction at BOTH boundaries, so a world made without touching it is
    // bit-identical and there is no `DECISIONS.md` §7p split. No reference control: the reference edits the level
    // per faction (`civFactionAgTech`). Read where a generation seeds the roster, so it needs a new Generate
    // (`invalidates`' `civ.*` wildcard marks the civ layer stale, which is true of it) and a save without the key
    // loads the default.
    // R1.5 C-8's switch (SW-2), as `gen.causal_tail`. A stored civilisation keeps the rock it was placed on, whatever this says (`CivData::rock_column`).
    ParamSpec { key: "civ.rock_column", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Towns read the world's own rock", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.rock_column), set_fn: |p, v| p.civ.rock_column = v != 0.0 },
    // R1.5 C-12's switch, as `gen.causal_tail`. It asks where a new settlement may stand and moves none that stands.
    ParamSpec { key: "civ.crater_keep_out", group: "civ", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "No new town at a living crater", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.civ.crater_keep_out), set_fn: |p, v| p.civ.crater_keep_out = v != 0.0 },
    ParamSpec { key: "civ.base_ag_tech", group: "civ", kind: Kind::Int, min: 0.0, max: 5.0, step: 1.0,
        label: "Base agricultural technology", unit: "", reference_control: "",
        get_fn: |p| Value::Num(f64::from(p.civ.base_ag_tech)), set_fn: |p, v| p.civ.base_ag_tech = v as i32 },
];

// ===========================================================================
// Saving and restoring the table (`SAVEFILE_COMPAT.md`, FI-01)
// ===========================================================================
//
// The `.zip` save's `params.json` carries a `state` object, and this module
// is where that object's *parameter* half is built and read back.
//
// ## Two copies of every value, deliberately
//
// A save written here holds each parameter twice:
//
// 1. Under [`NATIVE_PARAMS_KEY`] (`state.cartalith`), keyed by this table's
//    own dotted key. **This is the authoritative copy** and the only one
//    [`apply_saved_state`] reads. It is lossless by construction: every row
//    below round-trips, including the ten this port added that the reference
//    has no equivalent for (`use_gpu`, the six erosion-pass toggles,
//    `passes.sediment_capacity`, `passes.tidal_k`,
//    `climate.terrain_wind_deflection`).
// 2. At its **reference** `state` path (`tect.blurR`, `climate.latN`, ...),
//    where the row has one. This copy exists for one reader only: the
//    original HTML app, whose `loadZip()` can then reopen a file this port
//    wrote.
//
// The duplication is what keeps both honest. Without (1), the ten port-only
// parameters would be silently lost on every save. Without (2), a save this
// port wrote would reopen in the reference app with the reference app's
// *defaults* silently standing in for the world's real settings.
//
// ## Why (2) is not optional even if reference compatibility were dropped
//
// `loadZip()` merges the saved state **shallowly** — `Object.assign(state,
// pk.state)` — so any nested block written here *replaces* the reference's
// whole default block rather than merging into it. `state.tect.seed` is
// mandatory (this port's own reader requires it, `SAVEFILE_COMPAT.md`), so
// `tect` is written no matter what; writing it with only a seed in it would
// leave the reference app with an undefined plate count, drift, warp and
// blur radius. Once `tect` must be complete, every sibling block costs one
// table column.
//
// ## The one block deliberately not written: `state.erosion`
//
// `loadZip()` has no `Object.assign` shim for `erosion` (it does for
// `climate`, `stream`, `velo`, `glacial`, `coastal`, `planet`,
// `world_structure` and `viz`), and this port models 2 of its 16 keys —
// `diffuseD` and `diffusePasses`. Writing those two would replace the
// reference's entire droplet-erosion parameter set with a two-key object.
// Both rows therefore carry an empty reference path and travel in
// `state.cartalith` only; a save this port writes leaves the reference app
// on its own `erosion` defaults, which is a visible, documented limitation
// rather than a silently mangled block.

/// Where the parameter half of a save lives inside `state` — this port's
/// own dotted keys, verbatim, as the lossless copy. A key the reference
/// never wrote, so `loadZip()`'s `Object.assign` carries it through
/// untouched and `serializeState()` writes it back out: a save can make a
/// round trip *through the reference app* without losing this port's
/// parameters.
pub const NATIVE_PARAMS_KEY: &str = "cartalith";

/// Each [`PARAMS`] key's path inside the reference's own `state` object, or
/// `""` where the reference has no equivalent. Kept as its own table rather
/// than a tenth column on [`ParamSpec`] because it is a property of the
/// *reference*, not of this port's parameter — and because a row here that
/// names no key is caught by `every_param_has_a_reference_path_decision`,
/// which is the drift guard a column would otherwise provide.
///
/// Every path was read out of `reference/Cartalith Gen1 v2.10.html`'s own
/// `state` literal (line 2257) and its `loadZip()` shims (line 12624).
#[rustfmt::skip]
const JS_PATHS: &[(&str, &str)] = &[
    ("world", "world"),
    // The *effective* sea level is written over this by
    // `cartalith_io::params_json` -- the reference's own `state.seaLevel` is
    // likewise post-`deriveFromWorldStructure`, so the two agree. The input
    // value stays in the `cartalith` copy.
    ("sea_level", "seaLevel"),
    ("peak_m", "peakM"),
    ("carve_rivers", "carveRivers"),
    ("river_density", "viz.riverDensity"),
    // No path, deliberately. The source's key is `hydro.integrate`, but no
    // snapshot here carries a `hydro` block, and `loadZip()`'s shallow
    // `Object.assign` would let a one-key `hydro` object replace a newer
    // source's whole block (the `state.erosion` hazard in the module note).
    // Travels in `state.cartalith` only.
    ("integrate_drainage", ""),
    // Port-only (Ruling GL); the reference's peak is always the slider.
    ("peak_auto", ""),
    // Port-only (Ruling IE); the reference's peak is always the slider.
    ("peak_earth", ""),
    // Port-only (Ruling IH); the reference's land heights are the substrate's, linear.
    ("hypsometry_earth", ""),
    // Port-only (Ruling II); the reference has no remap to follow up.
    ("hypsometry_ii", ""),
    // Port-only (Ruling IJ); the reference's climate base is its sliders', unshifted.
    ("hypsometry_climate", ""),
    // Port-only (Ruling IL); the reference has no remap to soften.
    ("hypsometry_il", ""),
    // Port-only (Ruling KI); the reference has no remap whose lift to bound.
    ("hypsometry_ki", ""),
    // Port-only (Ruling KQ (d)); the reference has neither the remap nor belts in km.
    ("hypsometry_kq", ""),
    // Port-only (Ruling ER); the reference routes plain D8.
    ("rough_routing", ""),
    // Port-only (F28); the reference's sliders simply stay editable.
    ("ws_tect_editable", ""),
    // Port-only (Ruling EV); the reference has no fill to tilt.
    ("basin_routing", ""),
    // Port-only (Ruling EW item 1); the reference's wall stands at its growth-reserve hull.
    ("urban_wall_hug", ""),
    // Port-only (Ruling EX follow-up (c)); the reference counts flow cells as river.
    ("urban_river_kind_map", ""),
    // Port-only (2026-11-15, Ruling EX's follow-ups); the reference counts a real river's half-width twice.
    ("urban_riverbank", ""),
    // Port-only (Ruling FE item 2); the reference lays a village out as a small town.
    ("urban_street_village", ""),
    // Port-only (change 6); the reference's market square is one size.
    ("urban_market_scale", ""),
    // Port-only (Ruling FK item 1); the reference pins a real-water town's
    // market at its box centre.
    ("urban_harbour_front", ""),
    // Port-only (Ruling FN); the reference lays every town out in one box.
    ("urban_river_stretch", ""),
    // Port-only (Ruling FE item 3's prototype); the reference plats house-deep lots.
    ("urban_burgage", ""),
    // Port-only (the 483920 #4 row); the reference takes the first dry ring point.
    ("urban_market_road_bank", ""),
    // Port-only (Ruling GB); the reference's growth radius and single bridge point.
    ("urban_growth_water_widen", ""),
    ("urban_town_bridge_search", ""),
    // Port-only (Ruling HS); the reference's market is the box centre or its harbour point.
    ("urban_coastal_setback", ""),
    ("urban_floodplain_setback", ""),
    // Port-only (TL-5); the reference reads its context unrounded.
    ("urban_snap_inputs", ""),
    // Port-only (CS-3, Ruling IX); the reference has no setback.
    ("urban_landing", ""),
    // Port-only (Ruling IX point 3); the reference has no setback.
    ("urban_coarse_terrace", ""),
    // Port-only (Ruling IX point 2); the reference has no setback.
    ("urban_sheltered_surge", ""),
    // Port-only (Ruling IY item 2); the reference has no setback.
    ("urban_coast_any_sea", ""),
    // Port-only (Ruling IZ item 2); the reference lays a harbour at any distance.
    ("urban_harbour_reach", ""),
    // Port-only (Ruling JA); the reference has one harbour per town, at its own point.
    ("urban_sea_quay", ""),
    ("urban_port_near_market", ""),
    // Port-only (the town census reds, 2026-12-06); the reference has no drawn water.
    ("urban_water_cuts", ""),
    // Port-only (Ruling JB, 2026-12-06); the reference has no drawn water.
    ("urban_water_edges", ""),
    // Port-only (2026-12-07); the reference has no drawn water.
    ("urban_junction_nearest", ""),
    // Port-only (Ruling IN item 3); the reference has no manpower model.
    ("improved_agrarian_levy", ""),
    // Port-only (RR-T1); the reference's river through a town is the raw trace.
    ("urban_river_smooth", ""),
    // Port-only (PARALLEL_STREETS_SCOPE.md PS-1); the reference has no town types or field.
    ("urban_parallel_streets", ""),
    // Port-only (Ruling FZ item 5); the reference names none of these kinds.
    ("name_unnamed_kinds", ""),
    // Port-only (Ruling IT item 2); the reference arches a label on one circle at most.
    ("labels_follow_lines", ""),
    // Port-only (Ruling IW); the reference generates no landmarks.
    ("landmark_cultural_kinds", ""),
    // Port-only (Ruling IW Q7); the reference generates no landmarks.
    ("landmark_pilgrim_belief", ""),
    // Port-only (Ruling ET); the reference classifies lakes by per-cell rain.
    ("lake_balance", ""),
    // Port-only (Ruling JN); the reference has no lake water balance.
    ("lake_inflow_fill", ""),
    // Port-only (Ruling JQ item 4); the reference draws its ice from the share of the peak.
    ("glacier_ela_draw", ""),
    // Port-only (Ruling BH); the reference has no lithology model.
    ("geology_model", ""),
    // Port-only (GF-2); the reference has no lithology model.
    ("geology_processes", ""),
    // Port-only (GF-11); the reference has no lithology model.
    ("relief_model", ""),
    // Port-only (GF-5); the reference has no lithology model.
    ("geology_karst", ""),
    // Port-only (GF-6); the reference has no lithology model.
    ("geology_carve", ""),
    // Port-only (R1.5 C-2); the reference has one order.
    ("gen.causal_tail", ""),
    // Port-only (R1.5 LC-32 and OG-11c); the reference's passes stop at the map's edge.
    ("gen.seam_fit", ""),
    ("gen.largest_sea_open", ""),
    // Port-only (R1.5 C-10, C-8 and C-9); the reference has no rock column and no caldera below the sea.
    ("gen.geology_cover", ""),
    ("gen.rebound_lifts_beds", ""),
    ("gen.collapse_below_sea", ""),
    ("civ.rock_column", ""),
    // Port-only (R1.5 C-12); the reference asks no volcano where a town may stand.
    ("civ.crater_keep_out", ""),
    // Port-only (R1.5 C-4); no relief of the reference reads the rock.
    ("gen.relief_reads_rock", ""),
    // Port-only (R1.5 C-13); the reference reads its sea floor at no scale.
    ("gen.sea_floor_earth", ""),
    // Port-only (GF-7); the reference has no geological clock.
    ("geo.age", ""),
    // No reference equivalent: this port's own GPU switch.
    ("use_gpu", ""),

    ("planet.g", "planet.g"),
    ("planet.rotation_hours", "planet.rotationHours"),
    ("planet.axial_tilt_deg", "planet.axialTiltDeg"),

    ("world_structure.enabled", "world_structure.enabled"),
    ("world_structure.continentality", "world_structure.continentality"),
    ("world_structure.fragmentation", "world_structure.fragmentation"),
    ("world_structure.tectonic_energy", "world_structure.tectonicEnergy"),
    ("world_structure.ocean_depth", "world_structure.oceanDepth"),
    ("world_structure.hotspot_density", "world_structure.hotspotDensity"),

    ("tect.plates", "tect.plates"),
    ("tect.vel", "tect.vel"),
    ("tect.warp", "tect.warp"),
    ("tect.blur_r", "tect.blurR"),
    ("tect.alpha", "tect.alpha"),
    ("tect.beta", "tect.beta"),
    ("tect.age_inf", "tect.age"),
    ("tect.ridged", "tect.ridged"),
    ("tect.flexure", "tect.flexure"),
    ("tect.hetero", "tect.hetero"),
    ("tect.resist", "tect.resist"),
    ("tect.dynamic_lithology", "tect.dynamicLithology"),
    ("tect.lloyd", "tect.lloyd"),
    // No path: the source's `PLATE_BASE_BLUR_K` is a constant, not a `state`
    // key, so there is nowhere in the reference's `tect` block to write it.
    ("tect.narrow_plate_base_blur", ""),
    // Port-only (Ruling CU item 1): the reference has no orogen relief term,
    // so there is no `state.tect` key to write it to.
    ("tect.orogen_relief", ""),
    // Port-only (Ruling DB item 3): the reference clips at 1 and has no
    // ceiling key.
    ("tect.high_ceiling", ""),
    // Port-only (Ruling IQ item 2); the reference has no gully term.
    ("tect.orogen_gully_irregular", ""),
    // v2.35 traces with the crossing number unconditionally, so the reference has no key for it.
    ("tect.boundary_crossing_number", ""),
    // Port-only (BR-1, Ruling KC D1); the reference lays plates out in the map's own rectangle.
    ("tect.planet_window", ""),
    // Port-only (BR-2, Rulings KC D2 and KE); the reference stamps its belts in grid cells.
    ("tect.belt_zones", ""),
    // Port-only (BR-3 and LB-3); the reference has no fold field.
    ("tect.belt_folds", ""),
    // Port-only (the causal belt pipeline, Rulings KK and KM); the reference stamps its belts in grid cells.
    ("tect.belt_causal", ""),
    // Port-only (the causal pipeline's thrust sheets, Ruling LA (e)); the reference has no flank geometry.
    ("tect.belt_sheets", ""),
    // Port-only (the causal pipeline's rock types, CB-7, Ruling LA (r)); the reference has no bed stack.
    ("tect.belt_rock", ""),

    ("volc.count", "volc.count"),
    ("volc.age", "volc.age"),
    ("volc.provinces", "volc.provinces"),
    ("volc.exclude_transform", ""),
    // No reference path: `stampOneVolcano` has one profile, so there is nothing
    // in `state.volc` to map this onto.
    ("volc.edifice_model", ""),
    // Port-only (Ruling CO): the reference's cone has no gullies and so no
    // flank pits to fill; there is no `state.volc` key to write it to.
    ("volc.fill_edifice_pits", ""),
    // Port-only (VA-5): the reference has one cone profile and no crater
    // split; there is no `state.volc` key to write it to.
    ("volc.morphometry", ""),
    ("volc.cinder_grid_law", ""),
    // Port-only (Ruling CO item 2): the reference's cone has no gullies.
    ("volc.gully_by_kind", ""),
    // Port-only (Ruling IU item 4): the reference has no grid floor to cull.
    ("volc.cinder_floor_cull", ""),
    ("volc.dry_active_craters", ""),
    // Port-only (Ruling DB item 2): the reference builds no new land.
    ("volc.lava_bench", ""),
    // Port-only (VA-6): the reference has no dome, maar, age-ruled caldera,
    // supervolcano or flood basalt.
    ("volc.kind_dome", ""),
    ("volc.kind_maar", ""),
    ("volc.kind_caldera", ""),
    ("volc.kind_supervolcano", ""),
    ("volc.kind_flood_basalt", ""),
    // Port-only (the "Volcano leftovers" row): the reference has no supervolcano or maar.
    ("volc.super_scalloped_rim", ""),
    ("volc.maar_water_sites", ""),
    // Port-only (R1.5 C-5); the reference damps a cone by its age draw alone.
    ("volc.age_weathering", ""),
    // Port-only (R1.5 C-7); the reference stamps every cone before its rivers.
    ("volc.young_after_ice", ""),
    // Port-only (R1.5 C-11 and the lava course); the reference limits no height and has no flows.
    ("volc.height_limit", ""),
    ("volc.lava_course", ""),
    ("crater.count", "crater.count"),
    ("crater.age", "crater.age"),
    // No reference path: the reference has no density model and no geological
    // surface age. Both are this port's own, `DECISIONS.md` §7l.
    ("crater.physical_model", ""),
    ("crater.surface_age_myr", ""),
    // Port-only (R1.5 C-6b); the reference wears no crater.
    ("crater.own_age", ""),

    ("stream.uplift", "stream.uplift"),
    ("stream.k", "stream.k"),
    ("stream.iters", "stream.iters"),
    ("stream.deposit", "stream.deposit"),
    ("stream.climate_k", "stream.climateK"),

    // The six pass *toggles* are this port's own (`ParamSpec`'s own comment:
    // the reference's control is a button, not a checkbox), so none of them
    // has a reference path -- only the knobs behind them do.
    ("passes.velocity", ""),
    ("passes.velo_iters", "velo.iters"),
    ("passes.velo_strength", "velo.strength"),
    ("passes.velo_meander", "velo.meander"),
    ("passes.glacial", ""),
    ("passes.glacial_snowline", "glacial.snowline"),
    // Port-only (Ruling IQ item 1); the reference's snowline is the share.
    ("passes.glacial_ela", ""),
    ("passes.glacial_kg", "glacial.kg"),
    ("passes.glacial_mg", "glacial.mg"),
    ("passes.glacial_u_factor", "glacial.uFactor"),
    ("passes.glacial_passes", "glacial.passes"),
    ("passes.coastal", ""),
    ("passes.wave_str", "coastal.waveStr"),
    ("passes.estuary_depth", "coastal.estuaryDepth"),
    ("passes.marsh_band", "coastal.marshBand"),
    ("passes.coastal_passes", "coastal.passes"),
    ("passes.hillslope", ""),
    // See the module note above: `state.erosion` is unshimmed and only
    // 2/16 modelled, so it is not written at all.
    ("passes.diffuse_d", ""),
    ("passes.diffuse_passes", ""),
    ("passes.sediment_fill", ""),
    ("passes.sediment_capacity", ""),
    ("passes.evolve_cycles", "stream.cycles"),
    // Turning this on is what builds the tide field the pass reads, so the
    // reference's own gate (`state.planet.tides.enabled`) is the closest
    // thing it has. `planet.tides` is `Object.assign`-shimmed, so writing
    // `enabled` alone leaves `k2` and `moons` intact.
    ("passes.tidal_flats", "planet.tides.enabled"),
    ("passes.tidal_k", ""),

    ("climate.lat_n", "climate.latN"),
    ("climate.lat_s", "climate.latS"),
    ("climate.equator_temp", "climate.equatorTemp"),
    ("climate.pole_temp", "climate.poleTemp"),
    ("climate.lapse_rate", "climate.lapseRate"),
    ("climate.albedo_k", "climate.albedo"),
    ("climate.currents", "climate.currents"),
    ("climate.current_k", "climate.currentK"),
    // Reference v1.78 deleted `state.climate.terrainWind` outright
    // (`loadZip` still runs `delete state.climate.terrainWind`), so there is
    // no key to write it to.
    ("climate.terrain_wind_deflection", ""),
    ("climate.w_iters", "climate.wIters"),
    ("climate.rain_k", "climate.rainK"),
    ("climate.evap", "climate.evap"),
    ("climate.rain_dep", "climate.rainDep"),
    ("climate.ocean", "climate.ocean"),
    // A bool here, the string `'manual'`/`'auto'` there -- written by
    // `save_state` rather than through this table, which only carries
    // same-typed values.
    ("climate.wind_manual", ""),
    ("climate.wind_dir_deg", "climate.windDir"),
    ("climate.press_k", "climate.pressK"),
    ("climate.zonal_k", "climate.zonalK"),
    ("climate.ocean_hum", "climate.oceanHum"),
    ("climate.bulk_evap", "climate.bulkEvap"),
    // Port-only (Ruling CM): the reference has `bilC` and no choice, so there
    // is no `state.climate` key to write it to.
    ("climate.rain_bspline", ""),

    // No reference path for any of the seven. The four flags are module-level
    // `let`s the reference itself marks *not serialized* / *transient UI
    // preference* in its own comments (reference 6441-6444), and the three
    // placement knobs are JS constants (`SETTLE_SEED_THRESH`, reference 6415;
    // the `GW/22` in reference 25360; `CIV_FACTIONS`' literal length,
    // reference 14568) with no `state` key at all. They travel in
    // `state.cartalith` only -- which is strictly more than the reference
    // does, since the reference loses all seven on every reload.
    ("civ.villages", ""),
    ("civ.metropolis", ""),
    ("civ.recovery_phase", ""),
    ("civ.biome_k", ""),
    ("civ.factions", ""),
    ("civ.seed_thresh", ""),
    ("civ.seed_suppress_div", ""),
    // DOM inputs read once by `_civIterativeAutoWorld` and never written to
    // `state`: the reference forgets them on reload, like the seven above.
    ("civ.fixed_counts", ""),
    ("civ.n_capital", ""),
    ("civ.n_city", ""),
    ("civ.n_town", ""),
    ("civ.n_village", ""),
    ("civ.n_hamlet", ""),
    // No reference control at all -- the reference has no such setting
    // (`MILITARY_MANPOWER_SCOPE.md` §5.6). Travels in `state.cartalith` only.
    ("civ.garrison_exposure_scale", ""),
    // Ruling GK: no reference control; the reference has no garrisons.
    ("civ.loose_garrisons", ""),
    // Ruling GO: no reference control; the reference draws no generated territory.
    ("civ.border_friction", ""),
    // F26 / Ruling GL: no reference control; the reference has no city-states.
    ("civ.city_states", ""),
    // Ruling EU item 1: no reference control; the reference has no trunk pass.
    ("civ.merge_ways", ""),
    // Ruling EX: no reference control; the reference has no frontage term.
    ("civ.river_front", ""),
    // Ruling FF items 5 and 6: no reference control; the reference always
    // rebuilds its river network and badges harbours on the radius alone.
    ("civ.map_rivers", ""),
    ("civ.harbour_box", ""),
    // Ruling FI: no reference control; the reference neither nudges ports nor
    // charges a crossing below the flow threshold.
    ("civ.port_shore", ""),
    // Findings F16/F39/F36: no reference control; the reference has neither.
    ("civ.sea_lanes", ""),
    // Ruling JZ: no reference control; the reference's ports are the coastal towns only.
    ("civ.river_ports", ""),
    ("civ.site_map_terms", ""),
    ("civ.junction_settlements", ""),
    ("civ.bank_sites", ""),
    ("civ.map_crossings", ""),
    // Ruling FK item 2: no reference control; the reference badges ports within
    // its own radius.
    ("civ.port_reach", ""),
    // Port-only (F33); the reference names a merged stage for the survivor's biome.
    ("civ.planner_dominant_biome", ""),
    // Port-only (Ruling IM); the reference bands the river current as a factor.
    ("civ.jp_river_current_im", ""),
    // Port-only (Ruling IP); the reference's `JP_SHIPS` has no draft or new hulls.
    ("civ.jp_hull_table_io", ""),
    // Port-only (Ruling IP follow-up); the reference's hold counts no people.
    ("civ.jp_hull_pax_io", ""),
    // Port-only (Ruling KI); the reference reads no river slope.
    ("civ.jp_river_reading_ki", ""),
    // Ruling FO item 1: no reference control; the reference has no founding year.
    ("civ.founding_year", ""),
    ("civ.base_ag_tech", ""),
];

/// A parameter's path inside the reference's own `state` object; `Some("")`
/// for a row this port added that the reference has no equivalent for, and
/// `None` only for a [`PARAMS`] row nobody has decided about — which
/// `every_param_has_a_reference_path_decision` fails on.
pub fn reference_path(key: &str) -> Option<&'static str> {
    JS_PATHS.iter().find(|(k, _)| *k == key).map(|(_, p)| *p)
}

/// Writes `value` at a dotted path, creating intermediate objects. A
/// non-object sitting where an intermediate object is needed is replaced —
/// this only ever builds a fresh map, so that branch is unreachable in
/// practice and exists so the function has no panic in it.
fn put(root: &mut serde_json::Map<String, serde_json::Value>, path: &str, value: serde_json::Value) {
    match path.split_once('.') {
        None => {
            root.insert(path.to_string(), value);
        }
        Some((head, rest)) => {
            let child = root.entry(head).or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if !child.is_object() {
                *child = serde_json::Value::Object(serde_json::Map::new());
            }
            if let Some(map) = child.as_object_mut() {
                put(map, rest, value);
            }
        }
    }
}

/// One parameter as JSON. [`Kind::Int`] rows become JSON integers so a
/// reference-app slider reading `state.tect.plates` gets `14`, not `14.0`.
///
/// A non-finite value becomes `null` rather than panicking — [`set`] rejects
/// non-finite input, so this is unreachable via the public API, but a save
/// writer is the wrong place to discover that assumption was wrong.
fn as_json(spec: &ParamSpec, p: &WorldParams) -> serde_json::Value {
    match (spec.get_fn)(p) {
        Value::Bool(b) => serde_json::Value::Bool(b),
        Value::Num(n) if spec.kind == Kind::Int => serde_json::Value::from(n as i64),
        Value::Num(n) => serde_json::Number::from_f64(n).map_or(serde_json::Value::Null, serde_json::Value::Number),
    }
}

/// The `state` object for a save (`SAVEFILE_COMPAT.md`): every parameter in
/// this table, twice — once under [`NATIVE_PARAMS_KEY`] by this port's own
/// key, once at its reference path where it has one. See the module note
/// above for why both.
///
/// Does **not** carry `GW`, `GH`, `state.tect.seed`, `state.seaLevel`,
/// `state.mapWidthKm` or `state.world` as authoritative values —
/// `cartalith_io::params_json` fills those in from the world's own
/// `SaveParams`, so the file cannot disagree with itself.
pub fn save_state(p: &WorldParams) -> serde_json::Value {
    let mut state = serde_json::Map::new();
    let mut native = serde_json::Map::new();
    for spec in PARAMS {
        let value = as_json(spec, p);
        native.insert(spec.key.to_string(), value.clone());
        match reference_path(spec.key) {
            Some(path) if !path.is_empty() => put(&mut state, path, value),
            _ => {}
        }
    }
    // The one type-changing mapping (see `JS_PATHS`).
    put(
        &mut state,
        "climate.windMode",
        serde_json::Value::from(if p.climate.wind_manual { "manual" } else { "auto" }),
    );
    state.insert(NATIVE_PARAMS_KEY.to_string(), serde_json::Value::Object(native));
    serde_json::Value::Object(state)
}

/// [`save_state`] with the **civ group removed** — what
/// `bake_bridge::world_key_signature` hashes.
///
/// The bake module's own rule is "every parameter that changes what a baked
/// tile would contain, and nothing that only changes how it is drawn", and it
/// implemented that as *the whole of `save_state`* on the reasoning that the
/// table "is by construction every value `generate_terrain` reads". The civ
/// group is the first thing in it that `generate_terrain` does **not** read
/// (see [`crate::CivParams`]), so hashing it would invalidate a
/// baked terrain atlas the moment somebody moved the village toggle — an
/// atlas that would be byte-identical either way.
///
/// Derived from `group == "civ"` rather than a second hardcoded key list, so
/// a row added to the group is excluded automatically; `no_civ_row_reaches_
/// the_world_key` is the guard that keeps the two from drifting.
pub fn world_key_state(p: &WorldParams) -> serde_json::Value {
    let mut state = save_state(p);
    if let Some(native) = state.get_mut(NATIVE_PARAMS_KEY).and_then(|v| v.as_object_mut()) {
        for spec in PARAMS.iter().filter(|s| s.group == "civ") {
            native.remove(spec.key);
        }
    }
    state
}

/// **What a save WITHOUT a key loads, for every key whose absence is
/// information** -- the one list [`apply_saved_state`] writes before a save's
/// own values and [`restore_new_world_rules`] reads (Ruling EV: one
/// definition, so the two can never drift).
///
/// Each row is a parameter added after saves already existed. `save_state`
/// writes every row of [`PARAMS`], so a save from the row's own change on
/// always carries it, and its absence means "written before this existed":
/// the world was generated without it, and a regenerate from the save's
/// parameters must reproduce that world. A save that carries the key -- an
/// explicit `false` included -- is honoured by `apply_saved_state`'s loop.
///
/// The boolean rows are **generation rules** (each a ruled divergence of
/// `DECISIONS.md` §7p, or a geology switch measured off): opening an old save
/// turns them off for that world only, and a new world -- New World's Create,
/// a heightmap import, or a generate at another seed than the open world's --
/// puts them back to [`defaults`] ([`restore_new_world_rules`]), as does the numeric rule
/// `civ.border_friction` ([`NUMERIC_RULES`], Ruling HY). The other two numeric rows are
/// **settings** a user moves on a dial; their absence means only that the
/// save predates the dial, and a New World carries them like every other
/// setting of the world on screen.
pub const LOADS_WHEN_ABSENT: &[(&str, Value)] = &[
    // Owner Ruling BW item 4 (2026-10-10): every archive written before
    // `integrate_drainage` existed, and every reference-app export, was
    // generated without integrated drainage. Until 2026-10-10 it reloaded as
    // that world (off), as the source's own loader does for
    // `state.hydro.integrate` (`RC_ENGINE_CHANGES.md` §6k); the ruling
    // reversed that, so such a save now loads with it ON, accepting that its
    // rivers visibly change on load. The only row whose absent value is on.
    ("integrate_drainage", Value::Bool(true)),
    // Every save without the key was generated at the pre-v2.57 plate-base
    // blur, so a regenerate from its parameters must reproduce that
    // coastline. (The source has no key to consult -- K is a constant there
    // -- so this follows `integrate_drainage` here, not a source loader.)
    ("tect.narrow_plate_base_blur", Value::Bool(false)),
    // Rough routing (Ruling ER, 2026-11-11): every save without the key was
    // generated with plain D8 routing, so a regenerate reproduces its rivers.
    ("rough_routing", Value::Bool(false)),
    // F28: every save without the key was generated with the archetype's values
    // overriding plates, drift and volcanoes at generate time.
    ("ws_tect_editable", Value::Bool(false)),
    // Basin routing (Ruling EV, 2026-11-13): every save without the key was
    // routed over the breadth-first fill, so a regenerate reproduces it.
    ("basin_routing", Value::Bool(false)),
    // Wall hug (Ruling EW item 1, 2026-11-13): every save without the key drew
    // the reference's growth-reserve circuit.
    ("urban_wall_hug", Value::Bool(false)),
    // River towns from the map's rivers (Ruling EX follow-up (c), 2026-11-15):
    // every save without the key called its river towns from flow cells.
    ("urban_river_kind_map", Value::Bool(false)),
    // River towns build to the bank (2026-11-15): every save without the key
    // drew its river towns a doubled half-width back from the water.
    ("urban_riverbank", Value::Bool(false)),
    // Street villages (Ruling FE item 2, 2026-11-15): every save without the
    // key drew its villages as the reference's small-town blocks.
    ("urban_street_village", Value::Bool(false)),
    // The market square sized with the town (change 6, 2026-11-15): every
    // save without the key drew the reference's one-size square.
    ("urban_market_scale", Value::Bool(false)),
    // Harbour towns laid out to their water (Ruling FK item 1, 2026-11-16):
    // every save without the key drew its harbour towns round a box-centre market.
    ("urban_harbour_front", Value::Bool(false)),
    // River towns stretched along their river (Ruling FN, 2026-11-16): every
    // save without the key drew its river towns in the reference's box.
    ("urban_river_stretch", Value::Bool(false)),
    // Deep burgage plots (Ruling FE item 3's prototype, 2026-11-17): every
    // save without the key drew the reference's house-deep lots.
    ("urban_burgage", Value::Bool(false)),
    // A river town's market on its roads' bank (2026-11-17): every save
    // without the key drew the reference's first dry ring point.
    ("urban_market_road_bank", Value::Bool(false)),
    // Ruling GB (2026-11-17): every save without the keys drew the reference's radius and bridge point.
    ("urban_growth_water_widen", Value::Bool(false)),
    ("urban_town_bridge_search", Value::Bool(false)),
    // Ruling HS (2026-11-23): every save without the keys placed its markets with no setback.
    ("urban_coastal_setback", Value::Bool(false)),
    ("urban_floodplain_setback", Value::Bool(false)),
    // TL-5 (2026-11-30): every save without the key laid its towns out from unrounded inputs.
    ("urban_snap_inputs", Value::Bool(false)),
    // CS-3, Ruling IX (owner, 2026-12-06): every save without the key placed its towns without this rule.
    ("urban_landing", Value::Bool(false)),
    // Ruling IX point 3 (owner, 2026-12-06): every save without the key placed its towns without this rule.
    ("urban_coarse_terrace", Value::Bool(false)),
    // Ruling IX point 2 (owner, 2026-12-06): every save without the key placed its towns without this rule.
    ("urban_sheltered_surge", Value::Bool(false)),
    // Ruling IY item 2 (owner, 2026-12-06): every save without the key placed its towns without this rule.
    ("urban_coast_any_sea", Value::Bool(false)),
    // Ruling IZ item 2 (owner, 2026-12-06): every save without the key laid its harbours without this rule.
    ("urban_harbour_reach", Value::Bool(false)),
    // Ruling JA (owner, 2026-12-06): every save without the keys laid its harbours without these rules.
    ("urban_sea_quay", Value::Bool(false)),
    ("urban_port_near_market", Value::Bool(false)),
    // The town census reds (2026-12-06): every save without the key placed its towns without this rule.
    ("urban_water_cuts", Value::Bool(false)),
    // Ruling JB (owner, 2026-12-06): every save without the key placed its towns without this rule.
    ("urban_water_edges", Value::Bool(false)),
    // 2026-12-07 (the 532187 #4 row): every save without the key bound its confluence towns without this rule.
    ("urban_junction_nearest", Value::Bool(false)),
    // Ruling IN item 3 (2026-11-30): every save without the key read its armies with the levy as it was.
    ("improved_agrarian_levy", Value::Bool(false)),
    // RR-T1 (2026-11-22): every save without the key drew the raw trace.
    ("urban_river_smooth", Value::Bool(false)),
    // Parallel streets, PS-1 (2026-11-18): every save without the key had no town types or field.
    ("urban_parallel_streets", Value::Bool(false)),
    // Names for rivers and the other unnamed kinds (Ruling FZ, 2026-11-17): every save without the key
    // had none.
    ("name_unnamed_kinds", Value::Bool(false)),
    // Line labels and point-label candidates (Ruling IT item 2, 2026-12-05): every save without the key drew
    // neither.
    ("labels_follow_lines", Value::Bool(false)),
    // The raised cultural landmark kinds (Ruling IW, 2026-12-05): every save without the key had them
    // not generated.
    ("landmark_cultural_kinds", Value::Bool(false)),
    // Pilgrimage site's adherent towns by belief (Ruling IW Q7, 2026-12-07): every save without the key counted them by
    // faction.
    ("landmark_pilgrim_belief", Value::Bool(false)),
    // The lake water balance (Ruling ET, 2026-11-12): every save without the
    // key kept the per-cell rain-test lakes.
    ("lake_balance", Value::Bool(false)),
    // Ruling JN (2026-12-07): every save without the key balanced its lakes with the second `LAKE_DEPTH` margin.
    ("lake_inflow_fill", Value::Bool(false)),
    // Ruling JQ item 4 (2026-12-08): every save without the key drew its ice and named its glacial features from the
    // share of the peak.
    ("glacier_ela_draw", Value::Bool(false)),
    // The orogen relief term (Ruling CU item 1, 2026-10-19): every save
    // without the key was generated with smooth belts and clipped summits.
    ("tect.orogen_relief", Value::Bool(false)),
    // The higher world ceiling (Ruling DB item 3, 2026-10-25): every save
    // without the key was generated with the top at 1.
    ("tect.high_ceiling", Value::Bool(false)),
    // Ruling IQ item 2 (2026-12-01): a save without the key had the regular gully lattice.
    ("tect.orogen_gully_irregular", Value::Bool(false)),
    // The multi-ridge port (2026-12-13): a save without the key traced its margins with the raw neighbour count.
    ("tect.boundary_crossing_number", Value::Bool(false)),
    // BR-1 (Ruling KC D1, 2026-12-13): a save without the key laid its plates out in the map's own rectangle.
    ("tect.planet_window", Value::Bool(false)),
    // BR-2 (Rulings KC D2 and KE, 2026-12-13): a save without the key stamped its belts in grid cells.
    ("tect.belt_zones", Value::Bool(false)),
    // BR-3 and LB-3 (2026-12-14): a save without the key drew its belts without folds.
    ("tect.belt_folds", Value::Bool(false)),
    // The causal belt pipeline (Rulings KK and KM, 2026-12-14): a save without the key built its belts as stacked effects.
    ("tect.belt_causal", Value::Bool(false)),
    // The causal pipeline's thrust sheets (Ruling LA (e), 2026-12-20): a save without the key drew no sheets.
    ("tect.belt_sheets", Value::Bool(false)),
    // The causal pipeline's rock types (CB-7, Ruling LA (r), 2026-12-20): a save without the key cut its belts rock-blind.
    ("tect.belt_rock", Value::Bool(false)),
    // Ruling IQ item 1 (2026-12-01): a save without the key had the snowline as a share of the peak.
    ("passes.glacial_ela", Value::Bool(false)),
    // The glacial pass (Ruling AU). Every save this port has written since
    // `1f7c295` (2026-08-23) carries `passes.glacial`, so the key is missing
    // only from a reference-app export -- whose world was generated without
    // it, because the reference runs `glacialKernel` from a button and never
    // inside generation -- or a native block from before that commit.
    ("passes.glacial", Value::Bool(false)),
    // The geology model (Ruling BH, GF-1): every save without the key was
    // generated before the model existed.
    ("geology_model", Value::Bool(false)),
    // GF-2's processes: a save without the key was generated with no process
    // reading rock.
    ("geology_processes", Value::Bool(false)),
    // GF-11's relief switch: a save without the key was generated with no
    // construction (§4.16: "a save without the key reloads off").
    ("relief_model", Value::Bool(false)),
    // GF-5's karst switch: a save without the key was generated with no
    // dissolution and the rain itself seeding its rivers.
    ("geology_karst", Value::Bool(false)),
    // Ruling GL / F29: a save without the key kept its stored peak_m as typed.
    ("peak_auto", Value::Bool(false)),
    // Ruling IE (2026-11-29): a save without the key had Ruling IC item 8's peak law and cones up to twice it.
    ("peak_earth", Value::Bool(false)),
    // Ruling IH (2026-11-29): a save without the key had the substrate's linear land heights.
    ("hypsometry_earth", Value::Bool(false)),
    // Ruling II (2026-11-29): a save without the key had Ruling IH's remap (basins flattened, the belt's own skirt).
    ("hypsometry_ii", Value::Bool(false)),
    // Ruling IJ (2026-11-29): a save without the key had the parameters' own sea-level base.
    ("hypsometry_climate", Value::Bool(false)),
    // Ruling IL (2026-11-29): a save without the key had Ruling IH's full remap (Ruling II's follow-ups as saved).
    ("hypsometry_il", Value::Bool(false)),
    // Ruling KI (2026-12-13): a save without the key had Ruling IL's lift unbounded.
    ("hypsometry_ki", Value::Bool(false)),
    // Ruling KQ (d) (2026-12-15): a save without the key had its median fitted over the whole land, protected or not.
    ("hypsometry_kq", Value::Bool(false)),
    // GF-6's carve switch: a save without the key was generated with every
    // valley at the rock-blind width.
    ("geology_carve", Value::Bool(false)),
    // GF-7's geological age, a setting: a save without the key was generated
    // before the clock, and τ = 1 reproduces exactly those pass counts by
    // control flow (`GEOLOGY_FIRST_SCOPE.md` §2.6: "Its clock is read as 1.0").
    ("geo.age", Value::Num(crate::geo_clock::GEO_AGE_DEFAULT)),
    // The rain up-sample (Ruling CM, 2026-10-18), like the plate-base blur and
    // the geology model rather than like `integrate_drainage`: every save
    // without the key was generated with the reference's bilinear rain, so a
    // regenerate reproduces the rain, rivers and biomes it was saved with.
    ("climate.rain_bspline", Value::Bool(false)),
    // The edifice flank-pit fill (Ruling CO, 2026-10-18): every save without
    // the key was generated with the pits unfilled, so a regenerate
    // reproduces the small volcano lakes it was saved with.
    ("volc.fill_edifice_pits", Value::Bool(false)),
    // VA-5's morphometry (2026-10-24).
    ("volc.morphometry", Value::Bool(false)),
    // Ruling CX item 4's cinder law (2026-10-24).
    ("volc.cinder_grid_law", Value::Bool(false)),
    // Ruling CO item 2's gullies by kind (2026-12-01).
    ("volc.gully_by_kind", Value::Bool(false)),
    // Ruling IU item 4's scoria-cone cull (2026-12-05).
    ("volc.cinder_floor_cull", Value::Bool(false)),
    // Ruling CX item 6's dry active craters (2026-10-24).
    ("volc.dry_active_craters", Value::Bool(false)),
    // Ruling DB item 2's lava benches (2026-10-25).
    ("volc.lava_bench", Value::Bool(false)),
    // VA-6's domes and maars (2026-10-25), and Ruling DJ's calderas,
    // supervolcano and flood basalt (2026-10-25).
    ("volc.kind_dome", Value::Bool(false)),
    ("volc.kind_maar", Value::Bool(false)),
    ("volc.kind_caldera", Value::Bool(false)),
    ("volc.kind_supervolcano", Value::Bool(false)),
    ("volc.kind_flood_basalt", Value::Bool(false)),
    // The "Volcano leftovers" row (2026-12-13): the elliptical caldera and the eight-bearing maar sites.
    ("volc.super_scalloped_rim", Value::Bool(false)),
    ("volc.maar_water_sites", Value::Bool(false)),
    // The garrison border-exposure scale (Ruling AZ), a setting: a save
    // without `civ.garrison_exposure_scale` at all is either a genuine
    // reference-app export or one written between 382945a and the `CivParams`
    // fold-in -- both predate this key, so this row and
    // `project_bridge.rs`'s `resolve_garrison_exposure_scale` (which reads the
    // 382945a-era `factions.json` fallback) are what actually decide that
    // value. Its absent value is not `false` but
    // `cartalith_civ::garrison::EXPOSURE_SCALE`'s own `1.0`, duplicated as a
    // literal for the reason `CivParams::garrison_exposure_scale`'s own doc
    // comment gives.
    ("civ.garrison_exposure_scale", Value::Num(1.0)),
    // The shared road trunks (Ruling EU item 1, 2026-11-12), like the lake
    // balance: every save without the key was built with the reference's
    // network, so a Recompute or Generate roads on it rebuilds those roads.
    ("civ.merge_ways", Value::Bool(false)),
    // River frontage (Ruling EX, 2026-11-14): every save without the key placed
    // its towns without the term, so a regenerate places them there again.
    ("civ.river_front", Value::Bool(false)),
    // Ruling GK (2026-11-22): every save without the key read its unclaimed
    // places with no garrison (MM-6), so it reopens reading them that way.
    ("civ.loose_garrisons", Value::Bool(false)),
    // Ruling GO (2026-11-22): every save without the key swept its territory over
    // the road cost, with no snapping and no drawn line.
    ("civ.border_friction", Value::Num(0.0)),
    // F26 / Ruling GL (2026-11-22): every save without the key showed no
    // city-states or spheres, so it reopens without them.
    ("civ.city_states", Value::Bool(false)),
    // Ruling FF items 5 and 6 (2026-11-15): every save without the keys sited
    // its towns and roads on the rebuilt network and badged harbours on the
    // radius alone, so a regenerate puts them back there.
    ("civ.map_rivers", Value::Bool(false)),
    ("civ.harbour_box", Value::Bool(false)),
    // Ruling FI (2026-11-16): every save without the keys placed its ports
    // without the shore nudge and priced roads with the reference's flow gate.
    ("civ.port_shore", Value::Bool(false)),
    // Findings F16/F39/F36 (2026-11-21): every save without the keys drew its
    // lanes pair by pair and ranked sites without the terms.
    ("civ.sea_lanes", Value::Bool(false)),
    // Ruling JZ (2026-12-12): every save without the key gave river towns no sea route.
    ("civ.river_ports", Value::Bool(false)),
    ("civ.site_map_terms", Value::Bool(false)),
    // Finding F27 / Ruling GL (2026-11-22): every save without the key founded no junction hamlets.
    ("civ.junction_settlements", Value::Bool(false)),
    // Ruling HG (2026-11-22): every save without the key drew its markers at the cell centre.
    ("civ.bank_sites", Value::Bool(false)),
    ("civ.map_crossings", Value::Bool(false)),
    // Ruling FK item 2 (2026-11-16): every save without the key badged its
    // port candidates within the reference's radius.
    ("civ.port_reach", Value::Bool(false)),
    // F33 (2026-11-21): every save without the key was planned with the reference's stage naming.
    ("civ.planner_dominant_biome", Value::Bool(false)),
    // Ruling IM (2026-11-30): every save without the key made its journeys with the banded river factor.
    ("civ.jp_river_current_im", Value::Bool(false)),
    // Ruling IP (2026-11-30): every save without the key made its journeys with the reference's hull table.
    ("civ.jp_hull_table_io", Value::Bool(false)),
    // Ruling IP follow-up (2026-12-07): every save without the key made its journeys with a hold that counts no people.
    ("civ.jp_hull_pax_io", Value::Bool(false)),
    // Ruling KI (2026-12-13): every save without the key made its journeys with Ruling IO's slope reading.
    ("civ.jp_river_reading_ki", Value::Bool(false)),
    // Ruling FO item 1 (2026-11-16): every save without the key has no founding years, and stays so.
    ("civ.founding_year", Value::Bool(false)),
];

/// The user's choice for this device (Preferences, GPU acceleration), which a New World takes like a rule although it is no
/// row of [`LOADS_WHEN_ABSENT`]. The GPU makes another world of the same seed, and until Ruling HP (2026-11-23) it was the PC's
/// default, so every project made there before then holds `true`. A project keeps its own when it is generated again
/// (`DECISIONS.md`, Ruling HP's entry). Without this it was left in the table for the next New World too, which then made
/// another world than the same seed did before the project was opened (measured 2026-12-27, `_oneseed_probe.gd`).
pub const DEVICE_CHOICE: &str = "use_gpu";

/// Whether `key` is one of [`LOADS_WHEN_ABSENT`]'s **generation rules** (its
/// boolean rows) or [`DEVICE_CHOICE`], the switches a New World puts back to the
/// user's choice or [`defaults`] (Ruling EV). `false` for every setting and every unknown key.
pub fn is_new_world_rule(key: &str) -> bool {
    new_world_rule_key(key).is_some()
}

/// The table's own `&'static str` for a [`is_new_world_rule`] key, so a
/// caller can record it without allocating; `None` for anything else.
pub fn new_world_rule_key(key: &str) -> Option<&'static str> {
    let rule = LOADS_WHEN_ABSENT.iter().find(|&&(k, v)| k == key && matches!(v, Value::Bool(_))).map(|&(k, _)| k);
    rule.or((key == DEVICE_CHOICE).then_some(DEVICE_CHOICE))
}

/// The numeric rows of [`LOADS_WHEN_ABSENT`] that are generation rules, not settings (Ruling HY).
pub const NUMERIC_RULES: &[&str] = &["civ.border_friction"];

/// **Puts the generation rules back to [`defaults`] for a new world**
/// (owner Ruling EV, 2026-11-13). Opening an older save writes its
/// generation rules into the live table -- off, for a rule the save predates
/// ([`LOADS_WHEN_ABSENT`]) -- and New World generates from the live table, so
/// before this every world made after opening an old one was made by the old
/// rules (the owner's "heavy combing" world had rough routing, the lake
/// balance and the shared trunks off for exactly that reason, while the build
/// it ran had all three on).
///
/// Sets every rule to the value the user chose for it this session --
/// `chosen(key)`, the caller's record of the last value the user wrote
/// (`WorldGen::rules_chosen`) -- or, where the user chose nothing, to its
/// [`defaults`] value, and returns the keys whose value it changed. So a
/// rule the user turned off by hand stays off, and a value that came from a
/// save, present or absent, is never taken as the user's choice for the next
/// world (an older save carries an explicit `false` for a rule that was simply
/// off by default when it was written: the fixture
/// `project_pre_substrate_2026-09-24.zip`'s `passes.glacial`). [`DEVICE_CHOICE`]
/// goes the same way. Settings (the numeric rows, and every other parameter
/// outside the table) are never touched: a
/// New World carries the world on screen's settings by design
/// (`new_world_dialog.gd`'s `_sync_from_engine`).
///
/// Must never be called for a regenerate of the open world at its own seed,
/// which keeps the rules it was saved with. A generate at another seed is a
/// new world and does call it (`engine_bridge.gd` `_makes_another_world`,
/// verifier finding 2026-11-13).
pub fn restore_new_world_rules(p: &mut WorldParams, chosen: &dyn Fn(&str) -> Option<Value>) -> Vec<&'static str> {
    let app = defaults();
    // Compared after the loop, not per write: `tect.belt_causal`'s `set_fn` also writes `tect.belt_sheets` and
    // `tect.belt_rock` (Ruling LA (ap)), and a key written that way is still a rule this restore changed.
    let keys = || LOADS_WHEN_ABSENT.iter().map(|&(k, _)| k).chain([DEVICE_CHOICE]);
    let before: Vec<Option<Value>> = keys().map(|k| get(p, k)).collect();
    for &(key, absent) in LOADS_WHEN_ABSENT.iter().chain(&[(DEVICE_CHOICE, Value::Bool(false))]) {
        // Ruling HY (2026-11-24): a numeric row that is a generation RULE (a §7p
        // switch with a strength, `civ.border_friction`) restarts from the app's value
        // like the on/off rules; the numeric rows that are user SETTINGS (`geo.age`,
        // `civ.garrison_exposure_scale`) are carried, as before.
        if !matches!(absent, Value::Bool(_)) && !NUMERIC_RULES.contains(&key) {
            continue;
        }
        let Some(want) = chosen(key).or_else(|| get(&app, key)) else { continue };
        if get(p, key) != Some(want) {
            set(p, key, want);
        }
    }
    keys().zip(before).filter(|&(k, b)| get(p, k) != b).map(|(k, _)| k).collect()
}

/// **The generation rules a save predates** (Ruling JF): every rule row of
/// [`LOADS_WHEN_ABSENT`] (the boolean rows and [`NUMERIC_RULES`], the rows
/// [`restore_new_world_rules`] restarts) that `state` carries no value for
/// ([`saved_without`]). Read once by the loader, so the open world can later be
/// offered exactly these ([`rules_behind`]). Settings rows are never listed.
pub fn rules_absent_from(state: &serde_json::Value) -> Vec<&'static str> {
    LOADS_WHEN_ABSENT
        .iter()
        .filter(|&&(k, v)| (matches!(v, Value::Bool(_)) || NUMERIC_RULES.contains(&k)) && saved_without(state, k))
        .map(|&(k, _)| k)
        .collect()
}

/// **Ruling JF (owner, 2026-12-06): the rules an "Update to the new rules"
/// would write for an old world**, in [`LOADS_WHEN_ABSENT`] order: each key of
/// `absent` (the save's own [`rules_absent_from`]) whose live value in `p` is
/// still its load-absent value while [`defaults`] holds another. A rule the
/// user has since changed by hand, or whose load-absent value is already
/// today's default (`integrate_drainage`), is not listed. The owner's case:
/// a save from before Ruling GO loads `civ.border_friction` 0, so a regenerate
/// drew straight province borders; today's default is 0.6.
///
/// Reads only; must never write `p` (the offer changes nothing until clicked).
///
/// **Ruling LA (ap) (2026-12-21): [`BELT_PIPELINE`] is offered as one group.** When any of its three keys is listed,
/// every member whose live value differs from [`defaults`] is listed too, so an Update never writes the causal belts
/// without their sheets and rock (a save from between CB-4 and CB-9 carries an explicit `belt_causal: false` and no
/// sheets or rock key).
pub fn rules_behind(p: &WorldParams, absent: &[&str]) -> Vec<&'static str> {
    let app = defaults();
    let behind = |k: &str, v: Value| absent.contains(&k) && get(p, k) == Some(v) && get(&app, k) != Some(v);
    let belt_listed = LOADS_WHEN_ABSENT.iter().any(|&(k, v)| BELT_PIPELINE.contains(&k) && behind(k, v));
    LOADS_WHEN_ABSENT
        .iter()
        .filter(|&&(k, v)| behind(k, v) || (belt_listed && BELT_PIPELINE.contains(&k) && get(p, k) != get(&app, k)))
        .map(|&(k, _)| k)
        .collect()
}

/// **The causal mountain-belt pipeline's three switches** (CB-9, owner Ruling LA (ap), 2026-12-21): the causal belts,
/// their thrust sheets and their rock types. The app ships them only together; `tect.belt_causal`'s `set_fn` writes all
/// three and [`rules_behind`] offers them as one group. Must never be used to change how a save LOADS: each key still
/// loads exactly as saved, or its [`LOADS_WHEN_ABSENT`] value ([`apply_saved_state`]).
pub const BELT_PIPELINE: [&str; 3] = ["tect.belt_causal", "tect.belt_sheets", "tect.belt_rock"];

/// **Ruling HN: whether a save's `state` was written before parameter `key`
/// existed**: it carries no value for it in [`NATIVE_PARAMS_KEY`] (or no such
/// block at all). [`save_state`] writes every key, so absence means an older
/// build wrote the file, and an explicit `false` is somebody's answer. Read
/// by the loader for `civ.bank_sites`, to offer an older world the update
/// once (`WorldGen::bank_sites_offer`).
pub fn saved_without(state: &serde_json::Value, key: &str) -> bool {
    state.get(NATIVE_PARAMS_KEY).and_then(|v| v.as_object()).is_none_or(|o| !o.contains_key(key))
}

/// Restores what [`save_state`] wrote, from a save's `state` object.
/// Returns how many parameters were applied.
///
/// Reads **only** [`NATIVE_PARAMS_KEY`], never the reference paths. A
/// genuine HTML-app export carries no such key, so opening one leaves every
/// parameter at its default — exactly the behaviour this port had before a
/// writer existed, rather than a new and differently-wrong reconstruction
/// from a state object whose 200+ keys this port models a fraction of.
///
/// Every value goes through [`set`], so an out-of-range or wrong-typed entry
/// in a hand-edited (or future-version) save is clamped or rejected on the
/// same terms as a GUI write, and never panics.
///
/// Ends by putting every key of [`R15_FIXES`] at the app's own value ([`settle_fixes`]), whatever the save said, also for a
/// save with no native block.
pub fn apply_saved_state(p: &mut WorldParams, state: &serde_json::Value) -> usize {
    let applied = apply_as_saved(p, state);
    settle_fixes(p, R15_FIXES);
    applied
}

/// **The switches of R1.5's fixes** (`REFACTOR_PLAN.md` D-2; owner Ruling LC items 1 and 12): a fix is on in every world of the app, saved
/// ones included, so opening a save never turns one off. Its switch exists for the goldens alone.
///
/// Three things hold for a key here, and `every_fix_switch_is_on_whatever_a_save_says` checks them: on in [`defaults`], in
/// [`NOT_OFFERED`], and **never** in [`LOADS_WHEN_ABSENT`], which would load it off from an older save.
///
/// Why absence alone does not do it: a key that is missing keeps the live table's value, and nothing resets that table when a
/// project is opened. One save with an explicit `false` (made while the switch had a row and was off) would leave the fix off for
/// every project opened after it and for every new world, until a restart, and each of those would save `false` again.
pub const R15_FIXES: &[&str] = &["gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover", "gen.rebound_lifts_beds", "gen.collapse_below_sea", "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice", "volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"];

/// Puts each of `keys` at [`defaults`]' value. The end of [`apply_saved_state`]; a function of its own so that its rule can be tested
/// on any switch.
pub fn settle_fixes(p: &mut WorldParams, keys: &[&str]) {
    let app = defaults();
    for key in keys {
        if let Some(v) = get(&app, key) {
            set(p, key, v);
        }
    }
}

/// [`apply_saved_state`] without its last step: the save's own word on every key.
fn apply_as_saved(p: &mut WorldParams, state: &serde_json::Value) -> usize {
    // Parameters whose *absence* is information (`LOADS_WHEN_ABSENT`, where
    // each row says why): every row is written first, so a key the save does
    // not carry keeps that value, and one it carries -- an explicit `false`
    // included -- is set in the loop below like any other row. The key is
    // always written by `save_state`, which is what makes absence mean "old
    // save". Every row is a real parameter whose value applies exactly
    // (`every_absent_row_is_a_parameter_and_applies_exactly`).
    for &(key, value) in LOADS_WHEN_ABSENT {
        set(p, key, value);
    }
    let Some(native) = state.get(NATIVE_PARAMS_KEY).and_then(|v| v.as_object()) else {
        return 0;
    };
    let mut applied = 0;
    // `tect.belt_causal`'s `set_fn` writes all three `BELT_PIPELINE` switches (Ruling LA (ap)), so it is applied
    // first, whatever the map's order, and the other two then take the save's own values; a key the save lacks is put
    // back to its absent value after the loop. So a save loads exactly as written (an early-trial world, causal on
    // with no sheets or rock keys, loads them off, as it was generated).
    let mut entries: Vec<(&String, &serde_json::Value)> = native.iter().collect();
    entries.sort_by_key(|(k, _)| k.as_str() != BELT_PIPELINE[0]);
    for (key, value) in entries {
        let parsed = match value {
            serde_json::Value::Bool(b) => Some(Value::Bool(*b)),
            serde_json::Value::Number(n) => n.as_f64().map(Value::Num),
            _ => None,
        };
        let Some(parsed) = parsed else { continue };
        if set(p, key, parsed) != Outcome::Rejected {
            applied += 1;
        }
    }
    for &(key, value) in LOADS_WHEN_ABSENT {
        if !native.contains_key(key) {
            set(p, key, value);
        }
    }
    applied
}

/// Every distinct `group`, in first-appearance order — the section order a
/// generated dialog should use.
pub fn groups() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for s in PARAMS {
        if !out.contains(&s.group) {
            out.push(s.group);
        }
    }
    out
}

/// The spec for a dotted key, or `None` if no such parameter exists.
pub fn spec(key: &str) -> Option<&'static ParamSpec> {
    PARAMS.iter().find(|s| s.key == key)
}

/// `GUI_GAP_REGISTER.md` **SG-03**: which node of
/// [`crate::staleness::pipeline_stage_graph`] a moved dial has to
/// mark changed — or `None` for a parameter with **no live-apply path at
/// all**, which is most of them (61 of the 100 rows, 2026-09-24).
///
/// ## The rule the table is derived from, not a judgement call
///
/// A parameter belongs here only if some function *other than*
/// `generate_terrain` reads it, because marking a stage stale is a promise
/// that recomputing it will apply the new value. There are exactly two such
/// functions today, and each fixes one row's answer:
///
/// - [`crate::refresh_climate`] — the whole of what
///   `recompute_stale` runs. It reads `climate_params_for` +
///   `weather_params_for` (which between them take every `climate.*` field,
///   plus `peak_m` and all three `planet.*` fields) and, directly,
///   `climate.w_iters`, `climate.zonal_k` and `climate.currents`. Those 24
///   keys map to **[`PipelineStage::Hydrology`]**.
/// - `compute_civilisation` via `WorldGen::recompute_civilisation` and the
///   four other re-entrant civ stages — reads `river_density` (through
///   `fresh_river_order`, so it reaches affordances, roads and territory)
///   and, since the civ `PARAMS` group landed, every `civ.*` row. All of
///   them map to **[`PipelineStage::Climate`]**. (This bullet used to read
///   "exactly one `WorldParams` field the user can move"; that was true
///   until the civ group existed.)
///
/// The two remaining `ClimateParams`/`WeatherParams` inputs are deliberately
/// absent: `sea_level`, because `recompute_stale` is handed
/// `WorldState::sea_level` (a World-Structure archetype re-anchors it during
/// generation, so the dial is not what the recompute reads); and `world`,
/// because `WorldGen::recompute_params` pins it to the value `absorb`
/// snapshotted rather than reading the dial — a moved geometry switch must
/// not make a recompute describe a different world.
/// `params_mapping.rs`'s `every_key_that_moves_refresh_climate_is_marked`
/// derives the Hydrology half mechanically, by running `refresh_climate`
/// twice per key, so the list cannot drift from the code.
///
/// ## Why the node marked is one *above* the stage that goes stale
///
/// [`cartalith_spatial::StageGraph`] has no "this stage's own inputs moved"
/// state: `mark_changed(S)` means *S's output changed*, which makes S's
/// **consumers** stale and S itself current (`staleness.rs`'s own
/// `a_downstream_only_edit_recomputes_nothing_upstream_of_it`). So the node
/// to mark is the one immediately upstream of the shallowest stage the dial
/// actually invalidates:
///
/// - a climate dial ⇒ mark `Hydrology` ⇒ climate **and** civ go stale, and
///   `recompute_stale`'s `any_stale(clim)` gate fires, so one
///   `refresh_climate` runs. Not a fiction for the weather half —
///   `refresh_climate` recomputes `flow_discharge` from the new rainfall,
///   which *is* hydrology's output. (True since 2026-09-29; until then it
///   routed with the rainfall it was handed, so a weather dial moved
///   discharge only on the *next* recompute.) It is one node coarser than
///   the truth for the few temperature-only dials (`lapse_rate`, `albedo_k`),
///   where discharge does not in fact move; representing those exactly would
///   need a fifth, `params` source node, which SG-03 was briefed against the
///   existing four-node set rather than adding.
/// - `river_density` ⇒ mark `Climate` ⇒ **only** civ goes stale, and
///   `recompute_stale` runs nothing at all (neither hydrology nor climate has
///   a changed upstream), leaving `still_stale = ["civ"]` for the
///   Civilization dock's Recompute button. Marking `Civ` itself would mark
///   nothing stale — it is the leaf.
pub fn invalidates(key: &str) -> Option<PipelineStage> {
    match key {
        // The one `civ.*` row `compute_civilisation` does not read at all --
        // `cartalith_civ::pipeline::mil_world`'s garrison computation reads it fresh
        // every time a garrison is asked for, never through a cached stage,
        // so unlike every sibling row below there is nothing to invalidate.
        // Carved out of the wildcard arm rather than folded into it, so that
        // arm's own claim ("every `civ.*` row is read by
        // `compute_civilisation`") stays true of what it actually matches.
        "civ.garrison_exposure_scale" => None,
        // Ruling GK's switch: read at the same garrison read, never cached.
        "civ.loose_garrisons" => None,
        // F26's switch: read by the sphere view on demand, never cached by
        // `compute_civilisation`.
        "civ.city_states" => None,
        // Same node, same reasoning, for the same reason: `Climate`'s only
        // consumer is `civ`, so marking it makes the civ layer stale and runs
        // nothing. Every other `civ.*` row is read by `compute_civilisation`
        // and by no `refresh_climate` input at all, which is what makes this
        // the right node rather than `Hydrology` -- and is derived, not
        // asserted, by `every_key_that_moves_refresh_climate_is_marked_and_no_other`.
        _ if key.starts_with("civ.") => Some(PipelineStage::Climate),
        "river_density" => Some(PipelineStage::Climate),
        // Ruling ET: the water the civ layer scored against changes with the
        // balance, and nothing upstream of civ does -- the same node and the
        // same reasoning as `river_density`.
        "lake_balance" => Some(PipelineStage::Climate),
        // Ruling JN: the same water classification, read at the same places.
        "lake_inflow_fill" => Some(PipelineStage::Climate),
        // The four non-`climate.` fields `climate_params_for`/
        // `weather_params_for` read. `sea_level` and `world` are the two
        // documented exclusions above.
        "peak_m" | "planet.g" | "planet.rotation_hours" | "planet.axial_tilt_deg" => {
            Some(PipelineStage::Hydrology)
        }
        // `refresh_climate` routes `flow_discharge` with it, directly.
        "integrate_drainage" => Some(PipelineStage::Hydrology),
        // Every `climate.*` row — the `climate` and `weather` groups both —
        // is read by `refresh_climate`, without exception. A future row that
        // is not fails the mechanical test rather than silently promising a
        // recompute that would apply nothing.
        _ if key.starts_with("climate.") => Some(PipelineStage::Hydrology),
        _ => None,
    }
}

/// Current value of `key` on `p`, or `None` for an unknown key.
pub fn get(p: &WorldParams, key: &str) -> Option<Value> {
    spec(key).map(|s| (s.get_fn)(p))
}

/// Writes `value` into `p` at `key`.
///
/// Invalid-value policy, decided once here and identical for every parameter
/// (`GENERATION_PARAMETERS.md` states it for the GUI side too):
///
/// - **Unknown key** -> [`Outcome::Rejected`], nothing written. A typo in a
///   GDScript dialog must not silently do nothing *and* look like it worked.
/// - **Wrong type** -> [`Outcome::Rejected`]. A [`Kind::Bool`] parameter
///   takes only a real boolean (no truthy numbers); an [`Kind::Int`] or
///   [`Kind::Float`] parameter takes only a number. GDScript's own `int`
///   literals reach here as numbers, so `{"tect.warp": 1}` is fine.
/// - **Out of range** -> **clamped**, written, and reported as
///   [`Outcome::Clamped`]. Rejecting would be the purer choice, but every one
///   of these values feeds a generation kernel that has no meaningful
///   behaviour outside its range (a negative plate count, a sea level of 4.0)
///   — clamping keeps generation always well-defined, matches the precedent
///   `set_sea_level`/`generate`'s `resolution.max(4)` already set in this
///   file's own history, and is *reported*, so a dialog can read the stored
///   value back rather than assume its widget won.
/// - **NaN / infinity** -> [`Outcome::Rejected`]. Clamping a NaN silently
///   produces a NaN (`f64::clamp` panics on a NaN bound, and `NaN.max(x)` is
///   `x` — either way the result is a lie), and one NaN in the height field
///   propagates through every downstream stage (`cartalith-rust-conventions`:
///   NaN comparison differs between JS and Rust). Rejecting is the only
///   honest option.
/// - A fractional value for a [`Kind::Int`] parameter is **rounded** (and
///   reported as [`Outcome::Clamped`]), not rejected — a GDScript `Slider`
///   with a float `step` will produce `13.999999` for "14".
pub fn set(p: &mut WorldParams, key: &str, value: Value) -> Outcome {
    let Some(s) = spec(key) else { return Outcome::Rejected };
    match (s.kind, value) {
        (Kind::Bool, Value::Bool(b)) => {
            (s.set_fn)(p, if b { 1.0 } else { 0.0 });
            Outcome::Applied
        }
        (Kind::Int, Value::Num(n)) | (Kind::Float, Value::Num(n)) => {
            if !n.is_finite() {
                return Outcome::Rejected;
            }
            let mut v = n;
            if s.kind == Kind::Int {
                v = v.round();
            }
            let clamped = v.clamp(s.min, s.max);
            (s.set_fn)(p, clamped);
            // `!=` on the raw input, so a rounded int and an out-of-range
            // float both report -- the caller is told the stored value is
            // not what it sent, whichever adjustment did it.
            if clamped == n { Outcome::Applied } else { Outcome::Clamped }
        }
        _ => Outcome::Rejected,
    }
}
