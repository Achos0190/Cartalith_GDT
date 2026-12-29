//! **The civilisation layer as the app holds it**: [`CivData`], what one generation of settlements, roads, borders and
//! factions made and the user has edited since, with the methods that read and change it on its own.
//!
//! Beside it stands what a rebuild of the layer takes and gives: [`KeptCiv`] (what is held fixed), [`CivRebuild`] (which part is
//! made again) and [`CivRebuilt`] (what came of it). The pass that fills it is [`compute_civilisation_with`], below them with the
//! helpers that it and its callers share; the military reading is [`mil_world`]. In the shell stay the wrapper that logs the
//! pass's steps (`cartalith-godot`'s `compute_civilisation`) and the functions that need the Territory tool.
//!
//! **Must never** name a type of the shell's, and never decide when the layer is rebuilt: that is the caller's.

use crate::religion_library::{custom_religion_key, ReligionDef, ReligionError};
use crate::religion_profile::AxisOverrides;
use crate::{faction_roster, regen_keep};
use cartalith_engine::WorldParams;
use cartalith_jsmath::js_hypot;

/// Phase 2's civilisation layer (`cartalith-civ`, `PHASE2_SCOPE.md`
/// milestones 1-11): settlements (placed, faction-assigned, named,
/// populated) and the road network connecting them. Computed once,
/// automatically, right after a fresh `generate()`/`generate_world_structure()`
/// call, and **restored** by `project_open` from a project archive's
/// documents -- over a rebuilt `WorldSource::Generated` world when the archive
/// carries the substrate (`SAVEFILE_COMPAT.md` §8.3), and over a terrain-only
/// `Loaded` one when it does not. It is only ever *recomputed* over a
/// complete world: a `Loaded` save lacks the substrate fields (`crust_field`,
/// `boundary_type`, `shear_field`, `age_field`) the pipeline reads. A legacy
/// flat `.zip` brings its own settlements and territory in (owner Ruling AU,
/// `legacy_import`), also over a `Loaded` world. `None` before the first
/// successful `generate()`, after loading a save that carries no settlement
/// and no territory, or if generation produced zero settlement candidates (a
/// legitimate empty-map outcome, not an error).
pub struct CivData {
    /// C-8: whether this civilisation was placed on the world's rock column ([`cartalith_engine::CivParams::rock_column`]).
    /// Every later reading of its soil and resources goes through [`CivData::lithology`], which follows this and not the
    /// live switch: a civilisation from an older project keeps the rock it was made on until it is populated again (Ruling
    /// LC item 7, Q-3). Saved in `entities/settlements.json`; absent there reads `false`.
    pub rock_column: bool,
    pub settlements: Vec<crate::NamedSettlement>,
    /// Consolidated, classified, Catmull-Rom-smoothed, named road
    /// polylines (`cartalith_civ::civ_consolidate_and_smooth_ways`, Phase
    /// 2 milestone 14) -- the real auto-populate road network
    /// (`civ_hierarchical_network_topology`, milestone 12) run through its
    /// own reference consolidation tail, not the earlier placeholder
    /// (`build_road_network`, the *manual*-tool algorithm this pipeline
    /// used as a stand-in before milestone 12/14 existed to replace it).
    pub ways: Vec<crate::Way>,
    /// Sea-lane routes between port (coastal) settlements, plus, under
    /// `civ.river_ports` (Ruling JZ), river towns joined at their river's mouth
    /// (`cartalith_civ::civ_sea_routes`, Phase 2 milestone 13,
    /// `_civMstRoutes(ports,true)`) -- a separate, leaner shape than `Way`
    /// (no classification/hidden-way flag/endpoint indices), pushed
    /// straight onto the reference's `civWays` rather than going through
    /// `civ_consolidate_and_smooth_ways`'s consolidation tail, so it's kept
    /// as its own field/getter rather than merged into `ways`. Empty
    /// whenever fewer than 2 ports exist (`civ_sea_routes`'s
    /// own `n < 2` early return) -- a legitimate empty-map outcome, not an
    /// error.
    pub sea_routes: Vec<crate::SeaRoute>,
    /// The **raw** auto-populate road topology's own edges
    /// (`civ_hierarchical_network_topology`'s `RoadEdge` list), retained
    /// past `compute_civilisation` rather than dropped with `topology`.
    ///
    /// Not a second copy of `ways` above: `ways` is the consolidated,
    /// smoothed, classified polyline set the map *draws*, and an edge here
    /// is the un-smoothed cell path the router actually laid down. The
    /// Journey Planner wants the second one — `cartalith_civ::jp_road_cells`
    /// takes `ways` **and** `road_edges` (the reference's two road sources,
    /// `civWays` plus `state.roads.edges`), and until this field existed
    /// `journey_bridge::JourneyWorld::build` had no choice but to pass `&[]`
    /// for the second, so a route that followed a road the planner could not
    /// see was costed as trackless ground.
    ///
    /// Empty on the SG-02 keep path only insofar as the topology is: the
    /// endpoint remap that `ways` gets is applied before this is captured,
    /// and so is the recovery pass's (`remap_after_recovery`, which also
    /// removes an edge whose settlement it abandoned), so `a`/`b` index into
    /// `settlements` here exactly as they do there.
    /// Saved and restored since 2026-09-24 (`entities/ways.json`'s
    /// `road_edges`, `SAVEFILE_COMPAT.md` §9.3), so a reopened project plans
    /// over the same road cells as the world it saved. Empty for a project
    /// saved before then, which reopens as it always did: the smoothed `ways`
    /// only.
    ///
    /// **`build_road_network` is still not this.** That is the reference's
    /// *manual*-placement-tool MST and no tool in this port calls it; this
    /// field is the auto-populate pass's own output, which is what
    /// `UNWIRED_FUNCTIONS.md`'s row asked to retain first.
    pub road_edges: Vec<crate::RoadEdge>,
    /// `cartalith_civ::assign_territory`'s per-cell output (Phase 2
    /// milestone 10, `DECISIONS.md` §7b -- cost-distance Voronoi from
    /// capitals, population-weighted, no JS reference to match since the
    /// reference has no algorithmic territory generation at all). `0` =
    /// unowned (water, or unreachable from any capital). Always computed
    /// (cheap: one Dijkstra per capital, already-real `cost` field reused
    /// from the road network above) -- unlike `villages`, this isn't
    /// gated, since there's no reference default to match and no reason
    /// to withhold it.
    ///
    /// **Either a whole `gw * gh` grid or empty.** Empty is "no territory":
    /// a reopened project whose archive carried no `rasters/territory.i32`
    /// (`project_bridge.rs::civ_from_project`, which warns). A reader that
    /// indexes it tests `len() == gw * gh` first; the first committed
    /// Territory stroke makes it whole again.
    pub territory: Vec<i32>,
    /// `cartalith_civ::civ_generate_provinces`'s per-cell output (reference
    /// `_civGenerateProvinces`, ported once `territory` above gave it a
    /// real programmatic input to subdivide -- `PHASE2_SCOPE.md`'s earlier
    /// "territory/provinces is a dead end here" note was about the
    /// reference's own missing `civTerritory` producer, not about this
    /// port's `assign_territory`, which supplies the exact same per-cell
    /// shape). `0` = no province (unowned territory, or a faction that owns
    /// territory here but placed no settlement to seed one -- see
    /// `civ_generate_provinces`'s own doc comment for why that's a real,
    /// non-error outcome). Godot-side rendering exists: `build_province_
    /// boundary_texture` (below) and `viewport_host.gd`'s `province_view`
    /// (`a85586c`).
    ///
    /// **Either a whole `gw * gh` grid or empty**, like `territory` above.
    /// Empty is "not known": a reopened project whose archive carried no
    /// `rasters/provinces.i32` (`project_bridge.rs::civ_from_project`, which
    /// warns). A reader that indexes it tests `len() == gw * gh` first;
    /// `civ_reprovince` makes it whole again at the next territory commit.
    pub provinces: Vec<i32>,
    /// Province metadata (id/faction/name/seed settlement index) parallel
    /// to `provinces` above's cell ids.
    pub province_list: Vec<crate::Province>,
    /// Owner Ruling HR: `provinces` were grown over the border friction and
    /// snapped (`civ.border_friction` above 0 when the world was generated or
    /// opened), so `civ_reprovince` carries their shape over an edited claim
    /// grid (`cartalith_civ::border_terrain::carry_provinces`) instead of
    /// re-cutting them by nearest seat, and a polity move takes the province
    /// as drawn. `false`: the Voronoi path, exactly as before the ruling.
    pub provinces_follow_terrain: bool,
    /// Addressable landmasses (`cartalith_civ::civ_continents`,
    /// `MARKDOWN_VAULT_SCOPE.md` milestone 0) — the connected-component
    /// labelling `build_landmass_quality` has always produced and this
    /// pipeline has always discarded, kept this time because the vault
    /// integration needs a third linkable entity beside settlements and
    /// provinces. Metadata only: no per-cell raster, for the memory reason
    /// `civ_continents`' own doc comment gives.
    pub continents: Vec<crate::Continent>,
    /// Per-settlement resource trade balance (`cartalith_civ::
    /// civ_resource_trade_balance`, reference `_civPlaceTrade`'s hinterland
    /// term -- `ECONOMY_SCOPE.md`), same order/index as `settlements`
    /// above. A settlement's own catchment-mean resource profile
    /// (`civ_place_resource_context`, `_civPlaceResourceContext`) against
    /// the world mean (`civ_world_mean_resources`, the one piece of
    /// `_civFactionAggregates` that's genuinely territory-independent).
    /// Requires all 15 `CIV_RESOURCE_KEYS` -- computed here, right after
    /// `settlements` is finalized and *before* `resources`' unused six
    /// fields are freed (see `compute_civilisation`'s own comment on why
    /// that free moved). Does not include `_civFactionAggregates`'s own
    /// territory-based per-faction aggregation (population, tax, the
    /// five-axis "power" heuristic, sector output) -- that remains real,
    /// unstarted future scope, not silently folded in here.
    pub trade_balances: Vec<crate::TradeBalance>,
    /// Why each settlement is where it is (`VISION.md`'s causal chain),
    /// same order/index as `settlements`. Captured inside
    /// `compute_civilisation` while the suitability rasters are still
    /// alive -- see that function's own comment for why this is
    /// per-settlement rather than a general per-cell query.
    pub explanations: Vec<SettlementExplanation>,
    /// `build_water_bodies`'s classification (0 = land, 1 = ocean, 2 =
    /// lake), kept past `compute_civilisation`'s own return so `civ_tools_
    /// bridge`'s Settlement tool (`WorldGen::civ_drop_settlement`) can call
    /// `civ_drop_place`/the snap-to-water search without recomputing a full
    /// `build_water_bodies` flood fill on every click -- it was already
    /// real, already-computed data this function held anyway.
    pub water_bodies: Vec<u8>,
    /// `TIMELINE_SCOPE.md` milestone 1's stable-id counter -- the reference's
    /// `_civNextTid`, a field here because the functions of this crate keep no
    /// state (`ARCHITECTURE.md`) and this is the one place civ state is actually
    /// mutable. Every `settlements`/`ways` entry above is assigned a real
    /// `tid` (`cartalith_civ::timeline::civ_assign_tid`) in
    /// `compute_civilisation`, before this struct is built, so `next_tid`
    /// always starts past every id already in use. `civ_tools_bridge::
    /// drop_settlement` (the Settlement tool's manual-insertion path) draws
    /// from this same counter for anything appended afterward. See
    /// `cartalith_civ::timeline`'s own module doc for the full design
    /// decision (why eager assignment, not the reference's lazy
    /// first-touch).
    pub next_tid: u64,
    /// `TIMELINE_SCOPE.md` milestone 4's own recorded-year history -- the
    /// reference's `civTimeline` (reference line 14756: `let civTimeline=[]`).
    /// Empty until the first `civ_add_year`/`civ_run_collapse_simulation`
    /// call. Every entry's `settlements`/`ways` are frozen COPIES made at
    /// save time (`cartalith_civ::timeline::civ_snapshot_save`) --
    /// `settlements`/`ways` above stay the single always-current,
    /// always-editable arrays, exactly as the reference's own
    /// `state.places`/`civWays` do (reference lines 20559-20561).
    ///
    /// **Territory is not a copy any more** (owner ruling 27, 2026-09-06):
    /// each entry's `territory` is a `cartalith_civ::timeline::
    /// TerritoryFrame`, which records the cells whose owner changed and
    /// inherits the rest. Read it with `civ_territory_at`, and write it
    /// only through `civ_snapshot_save` -- see that type's own doc comment
    /// for why nothing else may.
    ///
    /// **`TIMELINE_MAX_YEARS` binds `civ_add_year` and NOT the simulator.**
    /// This used to say "capped at `TIMELINE_MAX_YEARS` entries" flatly,
    /// which is false and was measured false on 2026-09-06: a collapse
    /// request of 5 000 steps recorded **5 001** years, because
    /// `timeline_bridge::run_collapse_simulation` pushes one entry per step
    /// with no cap check at all. `civ_add_year` does enforce it (2 500
    /// requested, 2 000 recorded, same run). Where the cap belongs on the
    /// simulator path is a policy question and an open row, not something
    /// this comment should imply is already settled -- `TIMELINE_SCOPE.md`
    /// §9's "Snapshot cap" decision and `MEMORY_OPTIMIZATION_SCOPE.md`'s
    /// budget discipline are what it would be settled against.
    pub timeline: Vec<crate::timeline::TimelineSnapshot>,
    /// `TIMELINE_SCOPE.md` milestone 4's active-year cursor -- the
    /// reference's `civYear` (reference line 14757: `let civYear=0`). `0`
    /// before any year has ever been added, matching the reference's own
    /// init value.
    ///
    /// This used to carry "No reader yet" and an `#[allow(dead_code)]`.
    /// Milestone 5 built the readers and neither was re-checked: the cursor
    /// is exposed to GDScript by `WorldGen::get_civ_year`, read as the
    /// restore point by `civ_run_collapse_simulation` (`let active_year =
    /// civ.year`), and carried across a civ-only recompute by
    /// `recompute_civilisation` (`fresh.year = old.year`).
    pub year: i64,
    /// The recorded year whose snapshot `territory` last came from, or `None`
    /// when it did not come from one -- a fresh world, a recompute or
    /// populate that re-derived the borders, a cleared map. A reopened project
    /// restores the value it was saved with (`history/timeline.json`'s
    /// `territory_year`, `SAVEFILE_COMPAT.md` §10.1); one saved before
    /// 2026-09-24 has none and opens with `None`.
    /// Ruling AT (2026-09-24): going to an *unrecorded* year leaves territory
    /// untouched, so the claims on screen there belong to whichever year last
    /// loaded them, and that is not always the recorded year below the cursor
    /// (step back from 705 to 450 and they are 705's). The timeline strip's
    /// "territory holds at …" (`app.gd::_tl_readout_state`) reads this rather
    /// than the nearest earlier mark so it cannot name the wrong year.
    ///
    /// Set by [`CivData::civ_goto_year`] on a recorded year, and by
    /// [`CivData::civ_add_year`] when it snapshots the live grid under the
    /// cursor (the grid then *is* that year's). Paint strokes after a load
    /// are edits to the held year and leave it as it is, the way the
    /// readout's "recorded" word already treats an edited recorded year.
    pub territory_year: Option<i64>,
    /// Ruling FZ item 4: whether this build recorded which settlement names were given by hand
    /// (`PlaceExtras::name_given`). `true` for every world this build generated or re-populated; `false` for a
    /// save written before the record existed, where nothing is assumed generated ("Rename all" then leaves every
    /// name alone unless the user says to treat them all as generated). Saved in `entities/name_styles.json`.
    pub names_tracked: bool,
    /// `TIMELINE_SCOPE.md` milestone 5's own addition -- `currentAgrarianDensity()`'s
    /// per-cell output (`cartalith_civ::timeline::civ_current_agrarian_density`),
    /// computed once here from `carrying_cap`/`water_access`/`biome` (already-live
    /// locals of `compute_civilisation`, the same "it was already real, already-
    /// computed data this function held anyway" reasoning `water_bodies` above was
    /// kept for) and retained so `timeline_bridge::run_collapse_simulation` doesn't
    /// have to re-run the soil/water-access/biome sub-pipeline on every simulate
    /// call. Feeds `cartalith_civ::timeline::civ_settlement_population`'s `dens`
    /// parameter -- the collapse stepper's migration-headroom ceiling and the
    /// recovery stepper's logistic regrowth ceiling both key off it.
    pub dens: Vec<f32>,
    /// `GUI_GAP_REGISTER.md` CV-07/MS-13, `PARITY_AUDIT.md` §5 items 9/10:
    /// the reference's own mutable `CIV_FACTIONS` plus its five parallel
    /// per-faction arrays, collapsed into one row per index (see
    /// `faction_roster`'s module doc for why the caller holds the roster and
    /// the engine functions do not see it). Seeded to `civ.factions` real
    /// factions plus "Unclaimed" at index 0 on every `compute_civilisation`,
    /// then grown/shrunk by `civ_add_faction`/`civ_remove_faction`.
    ///
    /// **Generation runs at the `civ.factions` parameter** (default 6, the
    /// reference's own `CIV_FACTIONS.length-1`). `assign_factions` is called
    /// inside `generate()`/`civ_populate` with that value, so adding a
    /// faction *by hand* yields a real, paintable, assignable, editable id
    /// that no generated settlement was seeded into -- which is exactly the
    /// reference's own behaviour: its `_civAddFaction` likewise touches
    /// nothing already placed. Raising the *parameter* and re-running
    /// `civ_populate` is the other route, and that one does seed into the
    /// new ids.
    pub faction_roster: faction_roster::FactionRoster,
    /// `FACTION_HUB_DESIGN.md` §6 **R1**: the project's custom religions, each
    /// a named variant of one of the eight built-ins. A roster row's
    /// `religion` may hold `custom:<id>`; every engine reader resolves it
    /// through this library (`FactionRoster::engine_religions` /
    /// `has_religion_flags`) so belief, relations and the power axis see
    /// only built-in keys. Boundary state with no terrain input, so it
    /// travels with `faction_roster` through every `civ_merge` arm that
    /// keeps the roster, and is reset with it by a fresh generation. Saved
    /// as `entities/religions.json` (`project_bridge.rs`), written only once
    /// a religion has ever been created.
    pub religions: crate::religion_library::ReligionLibrary,
    /// `PARITY_AUDIT.md` §5 item 3 / `GUI_GAP_REGISTER.md` ED-03: the five
    /// place-editor fields `NamedSettlement` has no room for, keyed by
    /// `tid`. See `faction_roster`'s module doc for why they sit beside
    /// the settlement rather than on it, and what that costs.
    pub place_extras: faction_roster::PlaceExtrasTable,
    /// The `tid`s of the settlements `civ_seed_villages` added, when
    /// `civ.villages` is on (empty otherwise, which is the default).
    ///
    /// Exists for exactly one reason: `WorldGen::recompute_civilisation`
    /// rebuilds the road network from the settlement list, and villages are
    /// **not** network nodes. The reference seeds them *after*
    /// `_civHierarchicalNetwork` has already run, so an auto-populated world
    /// has roads between its 35 placed settlements and none to its 198
    /// villages — and a recompute that fed the whole list back in would jump
    /// to 240 ways on one button press, restructuring the world rather than
    /// catching it up. Measured, on a real 384x288 village-enabled world,
    /// before this set existed.
    ///
    /// Keyed by `tid` rather than by index or by a trailing range because
    /// `civ_delete_settlement` splices and `civ_drop_settlement` appends, so
    /// neither an index nor a range survives a session of editing. Stale
    /// entries (a deleted village's `tid`) are harmless: `tid`s are unique
    /// and monotonic, so a removed one never matches anything again.
    pub village_tids: std::collections::HashSet<u64>,
    /// `RELIGION_DIFFUSION_SCOPE.md` §3 milestone 1's per-settlement
    /// adherence (`cartalith_civ::belief::SettlementReligionState`), same
    /// order/index as `settlements` above.
    ///
    /// # Empty means "nobody ran it", and that is the whole design
    ///
    /// **Generated state, not saved state**, and not even generated by
    /// `compute_civilisation`: this starts empty and stays empty until
    /// `WorldGen::civ_belief_run` is called. Three consequences, all
    /// intended:
    ///
    /// - **World replacement needs no code.** `absorb` builds a fresh
    ///   `CivData`, so a new world starts with no belief layer, exactly as
    ///   `timeline` does. There is no equivalent of `release_world`'s vault
    ///   clear to forget — which is precisely the 2026-09-03 defect that
    ///   clear's own comment records, avoided by not having state that
    ///   outlives its world.
    /// - **`civ_merge` is already correct, unedited.** `Downstream` and
    ///   `Replace` take `fresh`, whose belief is empty — right, because the
    ///   settlement list they re-derive is what this is indexed by. `Routes`
    ///   keeps `old`, whose belief is still valid — right, because `Routes`
    ///   does not touch settlements.
    /// - **Saved when current, since 2026-12-07** (Ruling EA item 1, *"Your
    ///   saved simulation"*): `project_bridge`'s `entities/belief.json`
    ///   (`SAVEFILE_COMPAT.md` §9.11) is written only when
    ///   [`Self::belief_current`] holds, and read back with
    ///   `belief_seed_key` re-derived from the restored roster and
    ///   settlements. Absent (every older save, every unsimulated world)
    ///   restores this empty, the fresh-world state. Until then a run was
    ///   lost on reload, and with it the pilgrimage sites Ruling IW Q7
    ///   counts from it.
    ///
    /// Kept parallel to `settlements` by length check rather than by
    /// construction: the Settlement tool appends and deletes, so a run
    /// followed by an edit leaves this stale. Every reader compares
    /// `belief.len()` against `settlements.len()` and treats a mismatch as
    /// "no layer" — [`CivData::belief_current`] is the one place that check
    /// lives.
    pub belief: Vec<crate::belief::SettlementReligionState>,
    /// The roster's religion column as it stood when `belief` was seeded.
    ///
    /// **Found by `_belief_probe.gd`, not by a unit test**, and it is the
    /// `MISTAKES.md` "wire a capability into every consumer path" shape: the
    /// first version re-seeded only when `belief.len()` disagreed with
    /// `settlements.len()`, so setting a faction's religion *after* a run —
    /// which is the only way a religion ever gets set in this app — changed
    /// the seed and nothing else. The probe's own output was
    /// `after setting faction 1 to sun_cult -> any_faith: false`.
    ///
    /// Comparing the whole column rather than hooking `civ_set_faction_field`
    /// is deliberate: `project_bridge`'s restore, `civ_add_faction` and
    /// `civ_remove_faction` all rewrite this roster too, and a hook on one
    /// setter is exactly the single-consumer-path fix that mistake is about.
    pub belief_seed_key: Vec<String>,
    /// FX-08a (Ruling LC item 12): the settlements as the last placement made them, beside the live, editable list, and
    /// the edits a regenerate found no place for. A regenerate reads the user's own changes as the difference
    /// ([`regen_keep::reattach`]). Written by a placement (`compute_civilisation` without `keep`), by a regenerate and
    /// by `project_open`; carried by every rebuild that keeps the settlements (`civ_merge`). No edit may write it: an
    /// edit is seen precisely because this still holds the old value.
    pub places: regen_keep::PlaceRecord,
}

/// Which civ stage `WorldGen::civ_rebuild` is running — the two axes that
/// separate the three rebuilding `#[func]`s (`LARGE_ITEM_RULINGS.md`'s
/// civ-authoring ruling).
///
/// The axes are *what goes in* (is the settlement list an input, or derived
/// from suitability?) and *what comes out* (is the whole fresh `CivData`
/// taken, or only part of it?). Every combination that is not one of these
/// three is either `generate()` or a no-op, which is why this is an enum of
/// three and not two booleans.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CivRebuild {
    /// Settlements in, everything downstream out —
    /// `WorldGen::recompute_civilisation`, `GUI_GAP_REGISTER.md` SG-02.
    Downstream,
    /// Nothing in, everything out — `WorldGen::civ_populate`, the
    /// reference's Auto-populate.
    Replace,
    /// Settlements in, only the route network out —
    /// `WorldGen::civ_auto_routes`, the reference's Generate Roads.
    Routes,
    /// F24: [`Downstream`](Self::Downstream) with the village pass run over the kept settlements
    /// first -- `WorldGen::civ_seed_villages_now`. Merges exactly as `Downstream` does.
    Villages,
}

/// What `WorldGen::civ_rebuild_core` did, for `WorldGen::civ_rebuild`'s dictionary.
pub struct CivRebuilt {
    /// Settlements, ways and provinces in the result.
    pub settlements: usize,
    pub ways: usize,
    pub provinces: usize,
    /// The pipeline stages that ran, by name.
    pub recomputed: Vec<&'static str>,
    /// The stages still stale afterwards, by name.
    pub still_stale: Vec<&'static str>,
}

/// What `WorldGen::civ_rebuild` hands `compute_civilisation` to hold
/// fixed. See that function's `keep` parameter.
pub struct KeptCiv {
    /// [`CivData::rock_column`] of the layer being kept: its rebuild reads the same rock.
    pub rock_column: bool,
    /// F24: run the village-seeding pass over `settlements` (the keep path otherwise never does).
    pub seed_villages: bool,
    pub settlements: Vec<crate::NamedSettlement>,
    pub next_tid: u64,
    pub village_tids: std::collections::HashSet<u64>,
    /// The route network being replaced, as `timeline::civ_way_tid_index`
    /// keys it: each way's endpoint-settlement tids and pair ordinal to its
    /// tid. `compute_civilisation` hands these back to the rebuilt ways that
    /// match, so a recompute that leaves a way in place leaves its tid in
    /// place too, and the timeline does not read it as removed and re-added
    /// (`OUTSTANDING_WORK.md` §2.3, 2026-09-28). Empty is a real answer: a
    /// world with no ways has nothing to hand on.
    pub way_tids: std::collections::HashMap<crate::timeline::WayIdentity, u64>,
}

/// One settlement's "why here?" record: the real decomposition of its
/// suitability score, plus the handful of context readings the causal
/// chain in `VISION.md` actually names (river, coast, terrain, route
/// cost). Every value is read straight from a computed raster -- nothing
/// here is inferred or estimated.
pub struct SettlementExplanation {
    pub suit: crate::SuitExplanation,
    pub elevation: f32,
    /// Distance to the nearest water cell in cells (negative = offshore),
    /// from `build_coast_sdf`, in that function's own sign convention.
    ///
    /// **Context, not the coastal term's input** -- it stopped being that
    /// under Ruling N's coastal half (`LARGE_ITEM_RULINGS.md`, 2026-09-20).
    /// It measures the nearest water of ANY kind, so a cell one cell from a
    /// tarn reads `1.0` here and scores `0` on the coastal term, which now
    /// measures a real traced OCEAN coastline.
    /// [`SettlementExplanation::coast_reach`] is that term's own value, and
    /// the two are reported side by side for the same reason
    /// `river_order`/`river_reach` are.
    pub coast_dist_cells: f32,
    /// `build_coast_reach` at this cell -- the suitability `coast` term's own
    /// input, `0..1`: `0` where no traced ocean coastline runs within
    /// `SUIT_COAST_REACH_CELLS`, `1` standing on the shore.
    pub coast_reach: f32,
    /// Strahler order at this cell, `0` where no river was extracted.
    ///
    /// **Context, not the river term's input** -- it stopped being that under
    /// Ruling N (`LARGE_ITEM_RULINGS.md`, 2026-09-20). A cell reading `0` here
    /// can still score a full `river` term, because the term now measures how
    /// near a real traced river of order 2 or more runs, not what flows
    /// through this one cell. [`SettlementExplanation::river_reach`] is that
    /// term's own value, and the two are reported side by side so the panel
    /// cannot imply the wrong one is the cause.
    pub river_order: i16,
    /// `build_river_reach` at this cell -- the suitability `river` term's own
    /// input, `0..1`: `0` where no traced river of order 2+ runs within
    /// `SUIT_RIVER_REACH_CELLS`, `1` standing on a main stem.
    pub river_reach: f32,
    pub flow: f32,
    /// `build_travel_cost` at this cell -- the same movement-cost surface
    /// the road network and territory Dijkstras both run over.
    pub travel_cost: f32,
    /// `build_biome_raster`'s class id at this cell.
    pub biome: u8,
}

/// `TIMELINE_SCOPE.md` §9's own "Snapshot cap" decision: a generous ceiling
/// on recorded timeline years, bounding this struct's own memory use rather
/// than matching the reference's unbounded `civTimeline` growth. Logged here
/// (and in the retired `cartalith-native/docs/CHANGELOG.md`, history only) as a deliberate deviation,
/// not a silent one -- `civ_add_year`'s own doc comment is where it's
/// enforced.
const TIMELINE_MAX_YEARS: usize = 2000;

/// The reference's real `CIV_FACTIONS.length-1` — 7 entries including
/// "Unclaimed" at index 0, reference line ~14568.
///
/// **No longer the value generation runs at.** Since the civ `PARAMS` group
/// landed, `cartalith_engine::CivParams::factions` is what
/// `compute_civilisation` passes to `assign_factions` and seeds the roster
/// from, and `the_civ_group_defaults_are_the_references_own_constants` pins
/// that parameter's default to this same 6 so the two cannot drift apart.
///
/// Its one remaining live use is `project_bridge`'s fallback for a project
/// archive that carries no `factions.json` at all — a free function with no
/// `WorldParams` in reach, restoring a roster rather than generating one.
pub const CIV_FACTION_COUNT: i32 = 6;

/// The six-faction swatch, indexed `faction - 1` (faction `0` is always
/// "Unclaimed" and never drawn). Hoisted out of `build_territory_texture`
/// (its original, still-only-real, home) so `get_factions` -- CIVIL
/// milestone F's Territory tool right dock, `DCC_SHELL_SPEC.md` §4.5.3's
/// "faction swatch" -- can report the same colours a painted territory
/// overlay actually renders in, rather than inventing a second palette that
/// could silently drift from this one.
pub const FACTION_RGB: [(u8, u8, u8); 6] = [(230, 159, 0), (86, 180, 233), (0, 158, 115), (240, 228, 66), (0, 114, 178), (213, 94, 0)];

/// The **default** swatch for faction `f` (`1`-based): [`FACTION_RGB`]'s
/// hand-picked six for the base roster,
/// `cartalith_civ::roster::civ_faction_color`'s golden-angle rotation for
/// anything `civ_add_faction` appended past them.
///
/// That split is the reference's own (line 14565: `_civFactionColor`
/// "deterministically colours any index beyond the hand-picked base palette
/// so appended factions stay visually distinct without needing a colour
/// picker"). It replaces a `% FACTION_RGB.len()` wrap that would have given
/// faction 7 faction 1's exact colour.
///
/// **Every renderer must go through [`CivData::faction_rgb`] rather than
/// this**, which is the same function with the roster's own user override
/// (`GUI_GAP_REGISTER.md` CV-21) consulted first. This one is the fallback
/// underneath it, and is called directly only where no roster is in hand.
///
/// **One renderer does not, and it is outside Rust.**
/// `godot-project/map_overlay.gd`'s `_draw` draws a settlement pin from its
/// own `const FACTION_COLORS`, a frozen six-entry copy of
/// [`FACTION_RGB`] indexed `(faction - 1) % size()`. Its six values do match
/// byte for byte, so the divergence is not in the palette -- it is in the
/// two rules layered over it, and both are live:
///
/// * a roster identity colour set through CV-21 changes the territory wash,
///   the Political-control field and `get_factions`' swatch, and does not
///   change the pin;
/// * on a seven-faction world the `%` wrap gives faction 7 faction 1's exact
///   colour, which is the wrap this function was written to replace.
///
/// The repair belongs on the shell side and needs no new binding:
/// `get_factions()` already emits `color_r`/`color_g`/`color_b` per faction,
/// so `viewport_host.gd::refresh_annotations` can push a faction-index to
/// Color array the way it already pushes the settlement list, leaving
/// `FACTION_COLORS` as the pre-generate fallback only.
#[inline]
pub fn faction_rgb_default(f: i32) -> (u8, u8, u8) {
    let i = (f - 1).max(0) as usize;
    match FACTION_RGB.get(i) {
        Some(&c) => c,
        None => crate::roster::civ_faction_color(f as usize),
    }
}

/// Plain Rust methods over [`CivData`], below the app crate's
/// boundary to the shell: none names a type of the shell's.
///
/// This block used to carry a blanket `#[allow(dead_code)]` justified by
/// `TIMELINE_SCOPE.md` milestone 4's "Do NOT start milestone 5" -- "every
/// method below is consequently unreachable from anywhere in this crate
/// yet" (then `cartalith-godot`, where the callers named below still are). Milestone 5 wired all of them and the allow was never re-checked,
/// so a lint that should have been protecting five live methods was
/// suppressing warnings for the whole block. Every method here now has a
/// live caller: `faction_rgb` from the territory wash, the Political-control
/// field and `get_factions`; `civ_goto_year`/`civ_add_year`/
/// `civ_remove_year` from the `civ_*_year` `#[func]`s; and `civ_year_diff`
/// from `civ_year_diff_dict`. The allow is gone rather than re-dated, so the
/// next method added here has to earn its own.
impl CivData {
    /// The rock classes under this civilisation, for every reading of its soil, stone and ore after it was placed. Goes by
    /// [`Self::rock_column`], never by the live switch, so what the panels and the trade say is what the towns were placed by.
    pub fn lithology(&self, ws: &cartalith_engine::WorldState, sea: f64, peak_m: f64) -> Vec<u8> {
        crate::civ_lithology(ws, sea, peak_m, self.rock_column)
    }

    /// **The** swatch for faction `f` (`1`-based) — the roster's own
    /// identity colour when the user has set one, and
    /// [`faction_rgb_default`]'s palette rule when they have not
    /// (`GUI_GAP_REGISTER.md` **CV-21**).
    ///
    /// One function so the three surfaces that draw a faction — the
    /// territory wash, the Political-control analysis field, and
    /// `get_factions`' swatch for the roster and the banner — cannot
    /// disagree. That "cannot disagree" is not hypothetical: before this,
    /// the Political-control field indexed `FACTION_RGB` with its own
    /// `% len()` wrap while the wash used `faction_rgb`'s no-wrap rule, so
    /// on a seven-faction world the field drew faction 7 in faction 1's
    /// colour and the map did not.
    // `#[inline]` here and on `faction_rgb_default`: the territory wash asks once a cell, and a debug build, which has no
    // link-time optimisation, took 14.0 ms instead of 12.2 over 2048 x 1311 cells without the two (T2-c, `time.txt`).
    #[inline]
    pub fn faction_rgb(&self, f: i32) -> (u8, u8, u8) {
        self.faction_roster
            .0
            .get(f.max(0) as usize)
            .and_then(|e| e.color_override)
            .unwrap_or_else(|| faction_rgb_default(f))
    }

    /// The roster's religion column, the thing [`Self::belief_seed_key`]
    /// remembers.
    /// Every input [`crate::belief::belief_seed`] reads, in one value.
    ///
    /// `belief_seed(faction_of, faction_religion)` takes **two** arguments and
    /// this key must cover both, or a change to the uncovered one leaves a
    /// stale layer that reports itself current.
    ///
    /// *This returned only the roster's religion column until 2026-09-03, and
    /// a verifier measured the gap:* `civ_edit_settlement(i, {"faction": N})`
    /// writes `s.placement.faction` — which **is** `faction_of` — with no
    /// length change and no roster change, so reassigning a settlement to a
    /// faction of a different faith left it showing its old religion
    /// (`reassign … faction 1 -> 2 (edit ok=true) … re-seeded=false`). That is
    /// the identical miss `_belief_probe.gd` had already caught once for the
    /// religion column, surviving the fix for it — which is why the key is now
    /// derived from `belief_seed`'s signature rather than from the input
    /// someone happened to think of.
    pub fn belief_key(&self) -> Vec<String> {
        // `faction_religion` — the roster column **as `belief_seed` reads
        // it** (R1: custom religions resolved to their base key). Keying the
        // resolved column, not the stored one, is what makes an edit to a
        // custom religion's base re-seed the layer, while switching a faction
        // between a custom religion and its own base -- the same engine input
        // -- does not discard a run.
        let mut key: Vec<String> =
            self.faction_roster.engine_religions(&self.religions).into_iter().map(str::to_string).collect();
        // A separator no religion key can contain, so a roster of ["a", "b"]
        // with factions [0] cannot collide with a roster of ["a"] and
        // factions [b, 0] once both are flattened into one list.
        key.push("\u{1}faction_of".to_string());
        // `faction_of` — the per-settlement assignment.
        key.extend(self.settlements.iter().map(|s| s.placement.faction.to_string()));
        key
    }

    /// The belief layer, but only when it still describes *this* settlement
    /// list and **every input it was seeded from** — see [`Self::belief_key`],
    /// which is derived from `belief_seed`'s signature so a new argument
    /// cannot be forgotten here.
    ///
    /// The single place the staleness checks live, so a settlement dropped
    /// after a run cannot leave one reader emitting another settlement's
    /// adherence while its neighbour omits the key; a religion changed after a
    /// run cannot leave the map showing the faith the world used to have; and
    /// a settlement reassigned to a different faction cannot keep the old
    /// faith. `None` here and an empty `belief` are the same answer to a
    /// caller — "no layer" — deliberately: a stale layer is not partial
    /// information, it is wrong information.
    ///
    /// **Known and deliberately not covered: `culture`.** It feeds `compat` on
    /// every diffusion *step*, not the seed, so a culture edit leaves a layer
    /// that was correctly seeded and diffused under the old culture. Widening
    /// the key to cover it would re-seed — discarding diffused adherence — on
    /// an edit that should arguably only change the next run. That is a
    /// behaviour question, recorded rather than answered.
    pub fn belief_current(&self) -> Option<&[crate::belief::SettlementReligionState]> {
        (!self.belief.is_empty()
            && self.belief.len() == self.settlements.len()
            && self.belief_seed_key == self.belief_key())
        .then_some(self.belief.as_slice())
    }

    /// `RELIGION_DIFFUSION_SCOPE.md` milestone 1: seed if needed, then run
    /// `years` diffusion steps over the road network.
    ///
    /// Split out of the `#[func]` wrapper so it can be tested at all —
    /// `civ_merge_tests` states the reason at length (a `#[func]` cannot run
    /// under `cargo test`: what it answers with needs a live engine).
    ///
    /// Re-seeds whenever [`Self::belief_current`] says the layer does not
    /// match the settlement list *or* the roster's religion column — which
    /// covers "never run", "run then a settlement was added or deleted", and
    /// "run then a faction's religion was changed". The last of those is the
    /// only way a religion is ever set in this app, and missing it made the
    /// whole feature inert; see [`CivData::belief_seed_key`].
    ///
    /// A re-seed **discards the previous run**, on purpose: the adherence
    /// that existed was derived from an assignment that no longer holds, and
    /// re-deriving it is free because the model is deterministic. Returns
    /// `(settlements, seeded, any_faith)`.
    ///
    /// # Culture and religion both come from the roster, not from the model
    ///
    /// The faction roster is a value the caller holds (`faction_roster`'s own
    /// module doc says why), so the two per-faction strings the model needs are
    /// resolved here and handed in as slices. That is also why the
    /// engine functions take `&[&str]` rather than a `NamedSettlement`: they
    /// cannot see a roster and must not learn to.
    ///
    /// # Trade flows feed FH-R2 R2-2's influx, and are the caller's
    ///
    /// `flows` is `cartalith_civ::trade::trade_flows`' output for this world
    /// (the `#[func]` computes it through `WorldGen::trade_network`, which needs
    /// the terrain fields this struct does not hold). It feeds
    /// `BeliefNetwork::with_trade`; an empty slice means no influx (an imported
    /// world with no trade network, or a caller that has none), which is the
    /// honest reading of "no trade", not a default. Like culture, it is read on
    /// every step and is not part of [`Self::belief_key`]: it does not change
    /// the seed.
    pub fn civ_belief_run(&mut self, years: u32, flows: &[crate::trade::TradeFlow]) -> (usize, bool, bool) {
        use crate::belief;
        let seeded = self.belief_current().is_none();
        if seeded {
            let faction_of: Vec<i32> = self.settlements.iter().map(|s| s.placement.faction).collect();
            // R1: resolved at the boundary -- `belief_seed` sees built-in keys only.
            let religions: Vec<&str> = self.faction_roster.engine_religions(&self.religions);
            self.belief = belief::belief_seed(&faction_of, &religions);
            self.belief_seed_key = self.belief_key();
        }
        if !self.belief.is_empty() && years > 0 {
            let pops: Vec<u32> = self.settlements.iter().map(|s| s.pop).collect();
            let links = belief::belief_links_from_ways(&self.ways);
            let net = belief::BeliefNetwork::build(&pops, &links).with_trade(&pops, flows);
            // A settlement in a faction the roster has no row for keeps the
            // empty key, which `compat` routes to its own stated neutral --
            // the same treatment `belief_seed` gives an unresolvable faction.
            let cultures: Vec<&str> = self
                .settlements
                .iter()
                .map(|s| {
                    self.faction_roster
                        .0
                        .get(s.placement.faction.max(0) as usize)
                        .map_or("", |e| e.culture.as_str())
                })
                .collect();
            let regime = self.belief_regime();
            for _ in 0..years {
                belief::belief_step_in(&mut self.belief, &net, &cultures, belief::BELIEF_STEP_RATE, &regime);
            }
        }
        (self.belief.len(), seeded, belief::belief_any_faith(&self.belief))
    }

    /// FH-R2 R2-3 and R2-6: which belief terms each settlement's step reads.
    /// One table per faction that needs one, applied to that faction's
    /// settlements: a `BeliefTerms::with_variant` table where its stored
    /// religion is a custom religion overriding a belief-read axis
    /// (exclusivity or membership), and/or `BeliefTerms::with_policy` where
    /// its religious policy is not the neutral `plural` and it has a state
    /// religion (R2-6, a policy over the variant when both apply). Every other
    /// settlement reads the base table. For a world with neither -- every
    /// fresh world, and every world with no edited custom religion and no
    /// policy set -- `terms` is empty and the run is the uniform step, by
    /// control flow (`BeliefRegime::is_uniform`). An unknown policy key reads
    /// as no policy.
    ///
    /// Read on every step like culture and trade, not part of
    /// [`Self::belief_key`]: an axis edit after a run keeps the diffused layer
    /// and applies from the next run, the same behaviour a culture edit has
    /// (that key's own doc records why).
    pub fn belief_regime(&self) -> crate::belief::BeliefRegime {
        use crate::belief::{religion_index, BeliefRegime, BeliefTerms};
        let mut terms = Vec::new();
        let per_faction: Vec<Option<usize>> = self
            .faction_roster
            .0
            .iter()
            .map(|e| {
                let slot = religion_index(self.religions.engine_key(&e.religion))?;
                let variant = self.religions.overrides_for(&e.religion).and_then(|o| BeliefTerms::with_variant(slot, o));
                let policy = crate::religious_policy::ReligiousPolicy::from_key(&e.religious_policy)
                    .unwrap_or_default();
                let with_policy = variant.as_ref().unwrap_or(BeliefTerms::base()).with_policy(slot, policy);
                terms.push(with_policy.or(variant)?);
                Some(terms.len() - 1)
            })
            .collect();
        let of = self
            .settlements
            .iter()
            .map(|s| usize::try_from(s.placement.faction).ok().and_then(|f| per_faction.get(f).copied().flatten()))
            .collect();
        BeliefRegime { terms, of }
    }

    /// `civGotoYear` (reference lines 20615-20617, minus `_civBuildTimelineUI()`
    /// -- UI wiring is milestone 6's job). Sets the active-year cursor and
    /// restores `territory` from that year's recorded snapshot
    /// (`cartalith_civ::timeline::civ_territory_at`) -- never touches
    /// `settlements`/`ways`, matching `TIMELINE_SCOPE.md` §7 success
    /// criterion 2.
    ///
    /// **Ruling AT (2026-09-24), a deliberate departure from the reference.**
    /// A year with no snapshot -- or one whose delta chain cannot be rebuilt,
    /// which `civ_territory_at` answers `None` for too -- leaves `territory`
    /// **untouched**. The reference (`civSnapshotLoad`, and this port's
    /// `civ_snapshot_load`, which still reproduces it) runs `terr.fill(0)`
    /// first, so scrubbing the timeline strip through an unrecorded year
    /// erased every claim, unsaved edits included. Only the cursor moves.
    ///
    /// Returns `true` when a recorded year's snapshot was loaded. The caller
    /// holding the Territory tool must then make that snapshot the paint base
    /// and drop the paint and any pending stroke (`civ_year_loaded`), or
    /// the next commit, subtract or recompute rebuilds the pre-jump map over
    /// the loaded year.
    pub fn civ_goto_year(&mut self, year: i64) -> bool {
        self.year = year;
        let Some(snap) = crate::timeline::civ_territory_at(&self.timeline, year) else {
            return false;
        };
        self.show_claims(&snap, year);
        true
    }

    /// Puts the claims `snap`, recorded for `year`, on the live grid. The caller owes the Territory tool
    /// `civ_year_loaded`, as after [`CivData::civ_goto_year`].
    pub fn show_claims(&mut self, snap: &[i32], year: i64) {
        // A live grid that was never restored (an archive without
        // `rasters/territory.i32`) takes the recorded year's size: that
        // year's claims are known even though the live ones were not.
        if self.territory.is_empty() {
            self.territory = vec![0; snap.len()];
        }
        // `civ_snapshot_load`'s own copy: zero, then the overlapping prefix, so a
        // snapshot recorded against another grid size never panics here.
        self.territory.fill(0);
        let n = self.territory.len().min(snap.len());
        self.territory[..n].copy_from_slice(&snap[..n]);
        self.territory_year = Some(year);
        self.places.claims_cleared = false;
    }

    /// The institutions and place overrides in force NOW, as a year's record
    /// (`MILITARY_MANPOWER_SCOPE.md` §5.7): every faction's ag-tech/government and the
    /// military-relevant place-editor overrides of the live settlements. Both members are
    /// `Some` -- a recorder that read the live state knows both, even when no override exists
    /// (`Some(empty)` is a recorded "none", distinct from `None`'s "not recorded").
    pub fn live_year_record(&self) -> crate::timeline::YearRecord {
        crate::timeline::YearRecord {
            institutions: Some(self.faction_roster.institutions_record()),
            place_overrides: Some(self.place_extras.override_record(self.settlements.iter().map(|s| s.tid))),
        }
    }

    /// Attaches [`Self::live_year_record`] to the recorded year `year`, which the caller has
    /// just written from the live settlements. Must never be called for a year whose settlements
    /// came from anywhere else (the record would describe another list).
    pub fn record_live_context(&mut self, year: i64) {
        let rec = self.live_year_record();
        crate::timeline::civ_snapshot_set_record(&mut self.timeline, year, rec);
    }

    /// Takes every place out of the recorded years that precede its founding (Ruling FO's stamp): a hamlet a
    /// recovery run founded in year 200 is not standing in the year-0 or year-100 frame, however the live list
    /// reached that frame (a re-snapshot after moving the cursor back, or a second run anchoring year 0).
    /// Only post-generation foundings count (`founded > 0`: generation stamps are `-1000..=-60`, year 0 being
    /// the generated world), so a world's own places are never pruned from an early frame. No stamp, no change.
    pub fn prune_unfounded(&mut self) {
        let extras = &self.place_extras;
        for snap in &mut self.timeline {
            let y = snap.year;
            snap.settlements.retain(|s| !matches!(extras.get(s.tid).founded, Some(f) if f > 0 && f > y));
        }
    }

    /// `civAddYear` (reference lines 20618-20634): if the timeline is empty,
    /// seeds the requested `year` with the LIVE state and jumps to it
    /// (reference's own v0.62 fix, its comment lines 20619-20622 -- avoids
    /// conjuring a phantom "0 AD" entry at the init `civYear=0`). Otherwise,
    /// first snapshots the CURRENTLY ACTIVE year from live state (so it is
    /// never lost -- `TIMELINE_SCOPE.md` §7 success criterion 2), then, if
    /// `year` isn't already recorded, creates a new entry carrying forward
    /// territory/settlements/ways from the nearest EARLIER recorded year (or
    /// empty, if none exists), and jumps to it.
    ///
    /// A no-op past `TIMELINE_MAX_YEARS` recorded years (this port's own
    /// deliberate cap, `TIMELINE_SCOPE.md` §9 -- the reference has no
    /// equivalent limit) -- the currently-active year's live state was
    /// already safely snapshotted above in every case before this check, so
    /// refusing to grow the timeline further never loses data, it just stops
    /// recording new ones.
    ///
    /// Returns `true` when it moved the cursor onto a recorded year and loaded
    /// it -- the same answer [`CivData::civ_goto_year`] gives, for the same
    /// caller duty (`civ_year_loaded`). The early returns move nothing.
    pub fn civ_add_year(&mut self, year: i64) -> bool {
        if self.timeline.is_empty() {
            crate::timeline::civ_snapshot_save(
                &mut self.timeline,
                year,
                self.territory.clone(),
                self.settlements.clone(),
                self.ways.clone(),
            );
            self.prune_unfounded();
            self.record_live_context(year);
            return self.civ_goto_year(year);
        }
        crate::timeline::civ_snapshot_save(
            &mut self.timeline,
            self.year,
            self.territory.clone(),
            self.settlements.clone(),
            self.ways.clone(),
        );
        self.prune_unfounded();
        self.record_live_context(self.year);
        // The live grid was just recorded as the cursor's year, so that is now
        // the year it holds.
        self.territory_year = Some(self.year);
        if self.timeline.iter().any(|s| s.year == year) {
            return false;
        }
        if self.timeline.len() >= TIMELINE_MAX_YEARS {
            return false;
        }
        let prev = self
            .timeline
            .iter()
            .filter(|s| s.year <= year)
            .max_by_key(|s| s.year);
        // Through `civ_snapshot_save` rather than a direct `push` since owner ruling 27: that is
        // the only function allowed to build a `TerritoryFrame`, because it is the only one that
        // knows the keyframe run and repairs the entry after the insert. The carry-forward is
        // unchanged in what it *means* -- the new year starts life holding exactly the nearest
        // earlier year's raster, which is now recorded as an empty delta rather than a second
        // 10 MiB copy of it.
        let (territory, settlements, ways) = match prev {
            Some(p) => (
                crate::timeline::civ_territory_at(&self.timeline, p.year)
                    .unwrap_or_default(),
                p.settlements.clone(),
                p.ways.clone(),
            ),
            None => (Vec::new(), Vec::new(), Vec::new()),
        };
        // The carried-forward settlements are the earlier year's, so its record travels with
        // them: today's institutions would describe a list this year does not hold. A year
        // with no record (or no earlier year at all) carries "not recorded".
        let carried = prev.map(|p| p.record.clone()).unwrap_or_default();
        crate::timeline::civ_snapshot_save(
            &mut self.timeline,
            year,
            territory,
            settlements,
            ways,
        );
        crate::timeline::civ_snapshot_set_record(&mut self.timeline, year, carried);
        self.civ_goto_year(year)
    }

    /// `civRemoveYear` (reference lines 20635-20641, minus `_civBuildTimelineUI()`
    /// -- milestone 6). A no-op if `year` was never recorded. Removing the
    /// active year falls back to the earliest remaining one (or year `0` if
    /// none remain, matching the reference's own `next?next.year:0`) --
    /// `TIMELINE_SCOPE.md` §7 success criterion 2. `self.timeline` stays
    /// sorted by construction (every write path above sorts), so `.first()`
    /// is always the earliest remaining year.
    ///
    /// Returns `true` when the fallback loaded a recorded year
    /// (`civ_year_loaded`). With none left, the fallback year `0` is
    /// unrecorded and, under Ruling AT, leaves `territory` as it is.
    pub fn civ_remove_year(&mut self, year: i64) -> bool {
        // `civ_timeline_remove`, not `Vec::remove`, since owner ruling 27: the entry after this
        // one may be a delta *against* it, and dropping the base would leave that entry (and
        // every entry chained behind it) unable to reconstruct at all.
        if !crate::timeline::civ_timeline_remove(&mut self.timeline, year) {
            return false;
        }
        // The grid still holds that year's claims, but the year is gone from
        // the track, so naming it would point at a mark that is not there.
        if self.territory_year == Some(year) {
            self.territory_year = None;
        }
        if self.year == year {
            let next_year = self.timeline.first().map(|s| s.year).unwrap_or(0);
            return self.civ_goto_year(next_year);
        }
        false
    }

    /// `_civYearDiff` (reference lines 20580-20595) over this instance's own
    /// timeline -- thin passthrough to `cartalith_civ::timeline::civ_year_diff`,
    /// kept as a method for callers that only have a `CivData`, not the raw
    /// timeline vec.
    pub fn civ_year_diff(&self, year: i64) -> crate::timeline::YearDiff {
        crate::timeline::civ_year_diff(&self.timeline, year)
    }

    /// The Settlement Editor's "Political history" tab (`lazy-riding-piglet.md`
    /// Batch C) over this instance's own timeline -- thin passthrough to
    /// `cartalith_civ::timeline::civ_settlement_ownership_periods`, kept as a
    /// method for the same reason [`CivData::civ_year_diff`] above is.
    pub fn civ_settlement_ownership_periods(
        &self,
        tid: u64,
    ) -> Vec<crate::timeline::OwnershipSpan> {
        crate::timeline::civ_settlement_ownership_periods(&self.timeline, tid)
    }

    /// The Settlement Editor's "Political history" tab, population/tier
    /// trajectory sub-section (`OUTSTANDING_WORK.md` §2.3 SP-3, the
    /// small/additive/shovel-ready piece) -- thin passthrough to
    /// `cartalith_civ::timeline::civ_settlement_population_trajectory`, kept
    /// as a method for the same reason [`CivData::civ_year_diff`] above is.
    pub fn civ_settlement_population_trajectory(
        &self,
        tid: u64,
    ) -> Vec<crate::timeline::PopulationPoint> {
        crate::timeline::civ_settlement_population_trajectory(&self.timeline, tid)
    }
}

impl CivData {
    /// FH-R2 R2-3's edit, all-or-nothing across both halves: the R1 members
    /// (`edit`) and, when `axes` is `Some`, the overrides (`set_axes`), applied
    /// to a copy and kept only if both succeed. So a base change to `none`
    /// together with new overrides, or overrides on a `none` base, write
    /// nothing at all.
    #[allow(clippy::too_many_arguments)]
    pub fn religion_edit(
        &mut self,
        id: u32,
        name: Option<&str>,
        base: Option<&str>,
        colour: Option<(u8, u8, u8)>,
        notes: Option<&str>,
        axes: Option<AxisOverrides>,
    ) -> Result<(), ReligionError> {
        let mut next = self.religions.clone();
        // Overrides first when they clear: a base change to `none` together
        // with "every belief back to as base" is a legal edit.
        if let Some(a) = axes.as_ref().filter(|a| a.is_empty()) {
            next.set_axes(id, a.clone())?;
        }
        next.edit(id, name, base, colour, notes)?;
        if let Some(a) = axes.filter(|a| !a.is_empty()) {
            next.set_axes(id, a)?;
        }
        self.religions = next;
        Ok(())
    }

    /// Deletes custom religion `id`, refusing while any roster row holds it.
    /// Pure, so the refusal is unit-testable.
    pub fn religion_delete(&mut self, id: u32) -> Result<ReligionDef, ReligionError> {
        let CivData { religions, faction_roster, .. } = self;
        religions.delete(id, faction_roster.0.iter().map(|e| e.religion.as_str()))
    }

    /// Roster indices whose stored religion is `custom:<id>`.
    pub fn religion_users(&self, id: u32) -> Vec<usize> {
        let key = custom_religion_key(id);
        self.faction_roster
            .0
            .iter()
            .enumerate()
            .filter(|(_, e)| e.religion == key)
            .map(|(i, _)| i)
            .collect()
    }
}

/// The custom religion's own name for a stored religion key, or `None` unless
/// the key is a `custom:<id>` that resolves in `religions`.
///
/// The one definition of "does this faction hold a *named* religion" that the
/// display surfaces share (the map hover card's `ruler_religion_name`, the
/// GeoJSON `religionName`): a built-in, a legacy unknown key and a dangling
/// reference are all `None`, so a surface never prints a base name, an empty
/// string or `"Missing religion"` as though it were a custom name. Display
/// only; it must never feed a simulation input (engine readers resolve
/// through `ReligionLibrary::engine_key`).
pub fn custom_religion_name<'a>(
    religions: &'a crate::religion_library::ReligionLibrary,
    stored: &'a str,
) -> Option<&'a str> {
    match religions.choice(stored) {
        crate::religion_library::ReligionChoice::Custom(d) => Some(d.name.as_str()),
        _ => None,
    }
}

impl CivData {
    /// The custom religion's own name for faction `faction`'s stored religion
    /// (`FactionRoster` row index), or `None` for a built-in, a dangling
    /// reference, faction `0` with no custom choice, or an out-of-range index.
    /// What `get_settlements` reports as `ruler_religion_name` so the hover
    /// card can name the ruler's faith as the user named it.
    pub fn ruler_custom_religion_name(&self, faction: i32) -> Option<&str> {
        let e = usize::try_from(faction).ok().and_then(|i| self.faction_roster.0.get(i))?;
        custom_religion_name(&self.religions, e.religion.as_str())
    }
}

impl CivData {
    /// FH-R2 R2-4 (S3a, `FH_R2_PLAN.md` §7 at Q3's default under Ruling CW):
    /// the worship-site rite for settlement `s`'s town, from its ruling
    /// faction's religion resolved to its engine key (a custom religion takes
    /// its base's rite), through
    /// `cartalith_civ::religion_profile::religion_rite`. `None` -- the culture
    /// profile's default rite, the reference's behaviour -- for Unclaimed, an
    /// unaffiliated faction, a faction the roster has no row for, and a
    /// religion with no building form of its own in today's urban crate. Read
    /// fresh on every `urban_layouts` call (`urban_bridge.rs` keeps no layout cache,
    /// its header says why; its one cache, the stretched towns' verdicts, is
    /// keyed by content that includes the faith, `WorldGen::stretch_layout`);
    /// whether a shell surface re-asks after a religion
    /// edit is that surface's own refresh rule.
    ///
    /// Called by `urban_layouts` for every town since 2026-10-25 (Ruling CY
    /// item 1), and by the M3 harness. Never invents a rite: a religion the
    /// table has no form for answers `None`, never a borrowed form.
    pub fn town_faith(&self, s: &crate::NamedSettlement) -> Option<&'static str> {
        let e = usize::try_from(s.placement.faction).ok().and_then(|f| self.faction_roster.0.get(f))?;
        crate::religion_profile::religion_rite(self.religions.engine_key(&e.religion))
    }
}

/// `WorldGen::civ_rebuild`'s per-mode tail: merge a fresh
/// `compute_civilisation` result with the layer it replaces, and report
/// **whether the merged layer is wholly re-derived from the settlement list
/// it now holds.**
///
/// The bool travels *with* the merge rather than beside it, and that is the
/// whole point of this signature. `Routes` takes only the route network and
/// leaves `territory`, `provinces`, `province_list`, `continents`,
/// `trade_balances`, `explanations`, `water_bodies` and `dens` at their
/// pre-run values, so after it the civ layer is current with neither the
/// settlement list nor the terrain the tail just settled. Re-deriving that
/// fact a second time at the call site is what produced the regression this
/// function exists to prevent: the shared tail cleared `civ_dirty` and marked
/// `PipelineStage::Civ` recomputed for every mode, so SG-02's "Recompute now"
/// indicator went quiet after a Generate Roads while the territory and
/// provinces it speaks for were still stale. One source of truth, returned
/// from the merge that knows.
///
/// The `false` half is not "something failed" — `Routes` succeeding is
/// exactly the case that returns it.
pub fn civ_merge(mode: CivRebuild, mut fresh: CivData, mut old: CivData) -> (CivData, bool) {
    match mode {
        CivRebuild::Routes => {
            // Only the route network is taken; everything else on `fresh`
            // is discarded unread -- the cost this stage pays for being
            // narrower than the button beside it (see `civ_auto_routes`).
            // `next_tid` comes with them because the fresh ways were issued
            // ids out of the same counter.
            old.places.road_order.clear();
            old.ways = fresh.ways;
            old.road_edges = fresh.road_edges;
            old.sea_routes = fresh.sea_routes;
            old.next_tid = old.next_tid.max(fresh.next_tid);
            old.places.network = Some(regen_keep::Network::of(&old.ways, &old.sea_routes, &old.settlements));
            old.places.ways_cleared = false;
            (old, false)
        }
        CivRebuild::Downstream | CivRebuild::Villages => {
            let was_seats = regen_keep::seats(&old);
            // Boundary state with no terrain input: moved across rather
            // than rebuilt, which is the whole difference between this and
            // `generate`.
            fresh.timeline = old.timeline;
            fresh.year = old.year;
            fresh.faction_roster = old.faction_roster;
            // R1: the custom-religion library is what the roster's
            // `custom:<id>` keys point into, so it moves with the roster.
            fresh.religions = old.religions;
            fresh.place_extras = old.place_extras;
            // The names are the old ones (kept), so what is known about them is too.
            fresh.names_tracked = old.names_tracked;
            // FX-08a: the settlements are the kept ones, so what they were generated as is unchanged too.
            fresh.places = old.places;
            fresh.places.road_order.clear();
            fresh.places.seat_order.clear();
            // After the line above: `fresh`'s seats count in its own list, not in the one from before a deletion.
            regen_keep::keep_province_ids(&was_seats, &mut fresh);
            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);
            // Laid and computed again, so nothing is removed any more.
            fresh.places.network = Some(regen_keep::Network::of(&fresh.ways, &fresh.sea_routes, &fresh.settlements));
            fresh.places.claims_cleared = false;
            fresh.places.ways_cleared = false;
            regen_keep::GivenNames::follow(&mut fresh, &was_seats, &old.continents);
            (fresh, true)
        }
        CivRebuild::Replace => {
            // `place_extras` and the timeline are keyed by `tid`, and every
            // `tid` here is new, so both stay at the empty values
            // `compute_civilisation` just built. The roster is keyed by
            // faction index and survives -- grown, never shrunk, so
            // `civ.factions` can be raised without leaving a settlement in
            // a faction the roster has no row for. `civ_populate`'s own doc
            // states all three consequences.
            regen_keep::shift_ids(&mut fresh, old.next_tid.saturating_sub(1));
            let was_seats = regen_keep::seats(&old);
            fresh.places.away = old.places.away;
            regen_keep::keep_province_ids(&was_seats, &mut fresh);
            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);
            let want = fresh.faction_roster.0.len();
            fresh.faction_roster = old.faction_roster;
            // R1: kept with the roster whose `custom:<id>` keys index it.
            fresh.religions = old.religions;
            while fresh.faction_roster.0.len() < want {
                fresh.faction_roster.add();
            }
            // FX-08a: the roster survives, so what it was seeded with does too; and edits an earlier regenerate parked
            // are still the user's (`civ_populate_keep` tries them, this alone does not).
            fresh.places.factions = old.places.factions;
            fresh.places.faction_set = old.places.faction_set;
            fresh.places.parked = old.places.parked;
            fresh.places.earlier = old.places.earlier;
            fresh.places.awaited = old.places.awaited;
            (fresh, true)
        }
    }
}

/// Cells held by each province, from the per-cell province grid: `(id, cells)`
/// rows ascending by id, one per province id that appears. `0` ("no province",
/// see `CivData::provinces`) and negative ids are skipped, so unowned land is
/// never reported as a province. Empty for an empty grid, which is "not known"
/// (a project reopened without `rasters/provinces.i32`), not "no cells".
///
/// Cost: one pass over the grid. It is a separate call from `get_provinces`
/// so the metadata call, which the shell makes often, stays O(provinces).
/// Never mutates anything.
pub fn province_cell_counts(provinces: &[i32]) -> Vec<(i32, i64)> {
    let mut counts: std::collections::BTreeMap<i32, i64> = std::collections::BTreeMap::new();
    for &id in provinces {
        if id > 0 {
            *counts.entry(id).or_insert(0) += 1;
        }
    }
    counts.into_iter().collect()
}

/// Rebuilds the province raster and list over `civ.territory` as it stands
/// now, painted borders included. The reference's `_civGenerateProvinces`
/// reads `civTerritory`, which in the reference *is* the painted grid; here
/// `compute_civilisation` builds provinces from `assign_territory`'s raw
/// output and the paint is merged afterwards, so without this a province
/// ran straight across a border the user had painted (audit 2026-09-24,
/// Part 1 A4). The list itself depends only on the settlements, so ids and
/// names do not move; only which cells carry them does.
///
/// A no-op while `civ.territory` is not a whole grid -- a reopened project
/// whose archive carried no `rasters/territory.i32` (`project_bridge.rs`,
/// `civ_from_project`): with no claim grid there is nothing to build
/// provinces over, and the stored provinces are kept as they came.
///
/// Ruling HR: on a world whose provinces follow the terrain
/// (`CivData::provinces_follow_terrain`), the stored shape is carried over
/// rather than re-cut by nearest seat.
pub fn civ_reprovince(civ: &mut CivData, gw: usize, gh: usize) {
    if civ.territory.len() != gw * gh {
        return;
    }
    let (provinces, province_list) = if civ.provinces_follow_terrain {
        crate::border_terrain::carry_provinces(&civ.provinces, &civ.settlements, &civ.territory, gw, gh)
    } else {
        crate::civ_generate_provinces(&civ.settlements, &civ.territory, gw, gh)
    };
    let was = regen_keep::seats(civ);
    civ.places.seat_order.clear();
    civ.provinces = provinces;
    civ.province_list = province_list;
    regen_keep::keep_province_ids(&was, civ);
    regen_keep::GivenNames::follow(civ, &was, &[]);
}

/// Leaves no cell of the `n` claimed and no province, and records that the user wanted it so (FX-08a).
pub fn civ_unclaim_all(civ: &mut CivData, n: usize) {
    civ.territory = vec![0; n];
    civ.provinces = vec![0; n];
    civ.province_list.clear();
    civ.territory_year = None;
    civ.places.claims_cleared = true;
}

/// The religions a settlement actually holds, as `(roster key, share)` in
/// `CIV_RELIGIONS` order -- the half of `WorldGen::get_settlements`'
/// `religion_shares` key that can be tested at all. A `#[func]` cannot run
/// under `cargo test` and `VarDictionary::new()` panics without a live
/// engine (`civ_merge_tests` states that at length), so the marshalling is
/// split from the decision about *what* to marshal, and the decision is what
/// this function is.
///
/// # Two levels of absence, and they mean different things
///
/// - **The `religion_shares` key itself** is present exactly when `religion`
///   and `adherents` are -- that is, when a belief layer covers this
///   settlement. Absent means *nobody ran the model*, and a caller asks
///   `has("religion_shares")` rather than reading a default.
/// - **Inside it**, a religion this settlement holds none of is omitted
///   rather than written as `0.0`, so the dictionary's size is the number of
///   faiths actually present and a reader iterating it cannot print a `0 %`
///   row. The roster is fixed and enumerable from the shell
///   (`civ_religion_vocabulary()`), so "absent from this dictionary" reads
///   back as "exactly zero" with no second meaning available to it.
///
/// The filter is `> 0.0`, which is
/// [`crate::belief::SettlementReligionState::adherents`]' own
/// `.max(0.0)` seen from the other side: the two dictionaries then agree
/// about *which* religions a settlement has. What they cannot agree about is
/// *how much*, and that disagreement is the entire reason this key exists --
/// `adherents(0)` is all zeroes for a population-0 settlement, so its
/// `adherents` dictionary arrives empty while its shares are untouched. Those
/// settlements are not a corner case here (see the probe measurement quoted
/// on `get_settlements` itself).
///
/// Returned as a `Vec` rather than an iterator borrowing `state`: one
/// entry per `CIV_RELIGIONS` row at most (fifteen since FH-R2 R2-1), and the caller immediately drains it into a
/// `VarDictionary`.
pub fn religion_shares(
    state: &crate::belief::SettlementReligionState,
) -> Vec<(&'static str, f64)> {
    state
        .share
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v > 0.0)
        .filter_map(|(r, &v)| crate::belief::religion_key(r).map(|k| (k, v)))
        .collect()
}

/// Smallest landmass `get_continents()` will list
/// (`cartalith_civ::civ_continents`' `min_cells`).
///
/// Grid-relative would be the tempting choice and is the wrong one: the
/// question a user is asking is "is this a place, or is it a rock", and that
/// is a property of the landmass, not of the resolution it was sampled at.
/// 64 cells is a 8x8 block — the smallest island this port's own settlement
/// placement will ever put a settlement on with room around it. Everything
/// smaller is still in the partition and still scores settlement suitability;
/// it just does not get an entry in a list a person is expected to read.
pub const CONTINENT_MIN_CELLS: usize = 64;

/// [`cartalith_engine::CivParams::recovery_phase`] as the enum
/// `cartalith_civ` actually takes. Clamped, not validated: the parameter
/// table already bounds the row to `0..=4`, and this is the reference's own
/// `Math.max(0,Math.min(4,rp.value|0))` for anything that reaches here by
/// another route.
fn recovery_phase_of(civ: &cartalith_engine::CivParams) -> crate::timeline::RecoveryPhase {
    crate::timeline::RecoveryPhase::from_index_clamped(i64::from(civ.recovery_phase))
}

/// Where each pre-recovery settlement index went: `Some(new index)` for a
/// survivor, `None` for one `civ_apply_recovery` abandoned. Reads the
/// pre-pass index `compute_civilisation` stores in `CollapsePlace::tid`
/// (real `tid`s are assigned after the pass).
fn recovery_index_map(n_before: usize, after: &[crate::timeline::CollapsePlace]) -> Vec<Option<usize>> {
    let mut map = vec![None; n_before];
    for (new, p) in after.iter().enumerate() {
        map[p.tid as usize] = Some(new);
    }
    map
}

/// Both endpoints through `map`, or `false` (leaving them untouched) when
/// either settlement was abandoned.
fn remap_endpoints(map: &[Option<usize>], a: &mut usize, b: &mut usize) -> bool {
    match (map.get(*a).copied().flatten(), map.get(*b).copied().flatten()) {
        (Some(na), Some(nb)) => {
            *a = na;
            *b = nb;
            true
        }
        _ => false,
    }
}

/// The recovery pass's re-indexing, applied to everything that names a
/// settlement by index: the raw road edges (`topology.edges`, kept as
/// `CivData::road_edges`) and the ways. A pair whose two settlements both
/// survived is re-pointed at their new indices, so every road joins the same
/// two places it joined before the pass; an edge or way with an abandoned
/// endpoint is removed.
///
/// **Removed, not kept.** The reference keeps every way (`civWays=ways`,
/// v2.11 26279 onward) with its `aIdx`/`bIdx` left pointing into the
/// pre-recovery list -- a road still drawn to the abandoned site, carrying an
/// index that now names some other town or nothing. This port's `Way` has no
/// "no endpoint" state, and trade (`RoadComponents`, `WayRouter`), belief
/// links, manpower and the save all trust both ends, so the choice is between
/// dropping the road and re-anchoring it on a place it never led to. It is
/// dropped: a phase-I/II abandonment takes its spur road with it.
///
/// **The network's ways are rebuilt, not filtered.** Consolidation gives each
/// corridor cell to the busiest edge through it, so a removed edge can own
/// the drawn stretch of a road between two survivors; filtering its ways would
/// cut a gap in that road. `rebuild` (`civ_consolidate_and_smooth_ways` over
/// the re-indexed `settlements`) re-runs consolidation on the surviving
/// edges instead. `usage_count` is left as the full network measured it, so
/// every surviving road keeps the class it was generated with.
///
/// The village connectors (`ways[n_network_ways..]`) are each one village's
/// own track and are remapped or removed in place. In phases I and II every
/// addon village carries `pop: 0`, under the drop threshold, so all of them
/// go with their villages.
fn remap_after_recovery(
    map: &[Option<usize>],
    topology: &mut crate::HierarchicalNetworkResult,
    mut ways: Vec<crate::Way>,
    n_network_ways: usize,
    rebuild: impl FnOnce(&crate::HierarchicalNetworkResult) -> Vec<crate::Way>,
) -> Vec<crate::Way> {
    let connectors = ways.split_off(n_network_ways);
    topology.edges.retain_mut(|e| remap_endpoints(map, &mut e.a, &mut e.b));
    let mut out = rebuild(topology);
    out.extend(connectors.into_iter().filter_map(|mut w| remap_endpoints(map, &mut w.a_idx, &mut w.b_idx).then_some(w)));
    out
}

/// The coarse ocean-current/wind vector fields [`crate::civ_sea_routes`]
/// needs for current/wind-costed sea-lane routing (`DECISIONS.md`, the
/// `_civSeaTimeEdgeCost` port) -- the exact same "recompute fresh, keep
/// nothing" fields the Wind/Ocean-currents debug views already sample
/// (`cartalith_climate::current_wind_field`/`current_ocean_field`,
/// "deliberately uncached"; `sample_bridge::flow_fx_raster`'s own call is
/// the recipe this mirrors field-for-field).
///
/// A free function, not a method: both callers of [`compute_civilisation_with`]
/// build this from a **local** `p: &WorldParams` (`absorb`'s own parameter,
/// `recompute_civilisation`'s own `self.recompute_params()`) rather than
/// `self.params`, which is not yet the generation this civ layer is being
/// computed for at either call site — `absorb`'s own comment right above
/// makes the same point about `sea_level`, which is why that is a separate
/// explicit parameter here too rather than `p.sea_level`. So is `settled`, the
/// world's own `sea_floor_settled` and never `p.sea_floor_earth`.
pub fn coarse_ocean_wind_fields(
    field: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea_level: f64,
    settled: bool,
    p: &WorldParams,
) -> (crate::JpCoarseField, crate::JpCoarseField) {
    let ww = gw.min(240);
    let wh = (cartalith_jsmath::js_round(ww as f64 * gh as f64 / gw.max(1) as f64) as usize).max(2);
    let cur = cartalith_climate::current_ocean_field(
        gw,
        gh,
        field,
        ww,
        wh,
        world,
        3.0,
        sea_level,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        // Ruling IJ: the sea-level base the climate was generated with (`sea_level_base_temps`).
        cartalith_engine::sea_level_base_temps(p).0,
        cartalith_engine::sea_level_base_temps(p).1,
        p.planet.axial_tilt_deg,
        p.planet.rotation_hours,
        p.climate.wind_manual,
        p.climate.wind_dir_deg,
        p.climate.press_k,
        cartalith_climate::shelf_over(sea_level, settled),
    );
    // `currentOceanField()`'s own `maxSpeed` (reference line 5577): the max
    // current SPEED over ocean cells ONLY (`if(!cur.ocean[i]){...continue;}`
    // skips land before measuring) -- `current_ocean_field`'s Rust port
    // returns `OceanCurrentResult{u,v,ocean}` with no `max_speed` field of
    // its own (its only other caller, `ocean_sst_anomaly`, has no use for
    // one), so it is measured here rather than inside `cartalith-climate`.
    let ocean_max_speed = cur
        .u
        .iter()
        .zip(cur.v.iter())
        .zip(cur.ocean.iter())
        .filter(|&(_, &o)| o != 0)
        .map(|((&u, &v), _)| js_hypot(u as f64, v as f64))
        .fold(1e-6_f64, f64::max);
    let ocean_field = crate::JpCoarseField { ww, wh, u: cur.u, v: cur.v, max_speed: ocean_max_speed };

    let wf = cartalith_climate::current_wind_field(
        gw,
        gh,
        field,
        sea_level,
        p.peak_m,
        world,
        p.climate.lat_n,
        p.climate.lat_s,
        // Ruling IJ: the sea-level base the climate was generated with (`sea_level_base_temps`).
        cartalith_engine::sea_level_base_temps(p).0,
        cartalith_engine::sea_level_base_temps(p).1,
        p.planet.axial_tilt_deg,
        p.planet.rotation_hours,
        p.climate.lapse_rate,
        p.climate.wind_manual,
        p.climate.wind_dir_deg,
        p.climate.press_k,
    );
    let wind_field = crate::JpCoarseField { ww: wf.ww, wh: wf.wh, u: wf.u, v: wf.v, max_speed: wf.max_speed };

    (ocean_field, wind_field)
}

/// Runs the full Phase 2 pipeline (milestones 1-11) over a freshly
/// generated `WorldState`, in exactly the dependency order each milestone's
/// own golden test exercises
/// (`cartalith-civ/tests/civ_it/golden_parity_settlement_placement.rs`'s
/// `compute_placements` helper is the canonical reference for this chain —
/// mirrored here, not reinvented).
///
/// `keep` is what separates the two callers (`GUI_GAP_REGISTER.md` SG-02):
///
/// - **`None`** — `absorb`'s path, and the only one that existed before
///   SG-02. Everything below is derived from the terrain, settlement
///   placement included: seeds are found, places are dropped, named,
///   populated, optionally seeded with villages and put through the recovery
///   phase. Bit-identical to what this function has always done.
/// - **`Some(kept)`** — `WorldGen::recompute_civilisation`'s
///   path. The settlement list is an **input**, not something to re-derive:
///   it is taken verbatim (positions, names, tiers, populations, factions,
///   `tid`s, and any place the user dropped or edited by hand), and
///   everything downstream of it — water bodies, biome, soil, resources,
///   roads, sea lanes, territory, provinces, trade balances, explanations,
///   agrarian density — is recomputed against the *current* terrain.
///
///   Placement is deliberately not re-derived on that path. Re-rolling it
///   would move every settlement, re-run naming from a fresh RNG (so every
///   name changes), and drop every hand-placed and hand-edited one — the
///   silent-loss failure `faction_roster`'s `tid`-keyed side table exists
///   to prevent. "Re-place the world from scratch" already has a control:
///   `generate()`.
///
///   `KeptCiv::next_tid` comes in with it because ways are re-issued `tid`s
///   from the same counter the kept settlements were numbered out of;
///   restarting it at 1 would hand a new road the `tid` of a live
///   settlement. `KeptCiv::village_tids` comes in because villages are not
///   road-network nodes — see [`CivData::village_tids`].
#[allow(clippy::too_many_arguments)]
/// `civ_faction_economy`'s computation, apart from its `Dictionary` shaping --
/// a free function so the project-substrate round trip (`project_bridge.rs`'s
/// `substrate_tests`) can compare the economy of a generated world against the
/// same world reopened, through the code the `#[func]` runs. `world`: the map wraps (RX-07).
pub fn faction_economy(
    ws: &cartalith_engine::WorldState,
    civ: &CivData,
    gw: usize,
    gh: usize,
    sea: f64,
    (map_width_km, peak_m): (f64, f64), world: bool,
) -> crate::FactionAggregates {
        let biome = crate::build_biome_raster(&civ.water_bodies, &ws.temperature, &ws.rainfall);
        let resources = crate::build_resource_potentials(
            &civ.lithology(ws, sea, peak_m),
            Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome),
            &ws.field, &ws.rainfall, &ws.age_field,
            gw,
            gh,
            sea,
            Some(&ws.volcanic_field),
            true,
            false, world,
        );
        let has_religion = civ.faction_roster.has_religion_flags(&civ.religions);
        // `dens` is per-cell and `territory` is per-cell, so a length mismatch
        // (a save restored onto a differently-sized grid) would index out of
        // bounds inside the aggregate. Dropped rather than trusted -- the
        // aggregate's own `Option` is exactly this guard, and a panic here
        // crosses the gdext boundary (`cartalith-rust-conventions`).
        let dens = (civ.dens.len() == gw * gh).then_some(civ.dens.as_slice());
        let input = crate::FactionAggregatesInput {
            faction_count: civ.faction_roster.0.len(),
            gw,
            gh,
            sea,
            map_width_km,
            field: &ws.field,
            territory: Some(&civ.territory),
            density: dens,
            resources: Some(&resources),
            // The terrain-mix half only; `civ_faction_terrain_fits` is the
            // call that pays for those two extra passes, and nothing below
            // reads `terrain_mix`.
            biome: None,
            flow: None,
            flow_thresh: f64::INFINITY,
            ocean_dist: None,
            faction_has_religion: Some(&has_religion),
        };
        let places: Vec<crate::FactionPlace> =
            civ.settlements.iter().map(crate::FactionPlace::from_settlement).collect();
        crate::civ_faction_aggregates(&input, &places)
}

/// Faction `f`'s claimed-cell count, or `None` while the claim grid is not
/// known (not a whole `gw * gh` grid -- `CivData::territory`'s own doc). The
/// one rule `get_factions()` and the faction aggregates' callers share, so
/// "unknown" cannot come back as "claims nothing" from either.
pub fn faction_claimed_cells(territory: &[i32], gw: usize, gh: usize, f: i32) -> Option<usize> {
    claim_grid_known(territory, gw, gh).then(|| territory.iter().filter(|&&t| t == f).count())
}

/// Whether `territory` is a whole claim grid for a `gw x gh` world -- the
/// test every reader of `CivData::territory` makes before trusting a count.
pub fn claim_grid_known(territory: &[i32], gw: usize, gh: usize) -> bool {
    gw > 0 && gh > 0 && territory.len() == gw * gh
}

/// `sample_cell`'s `controlling_faction` / `controlling_faction_name` pair for
/// one cell, or `None` -- which `sample_cell` turns into two OMITTED keys.
///
/// `control` is `sample_bridge::CellSample::control`, i.e. the stored claim grid
/// (`CivData::territory`) read at the cell: `None` without a civilisation layer
/// or with a claim grid that is not a whole grid, `Some(0)` for unclaimed
/// ground, `Some(id)` (ids `1..`) for a claimed cell. The claim grid is the
/// ONLY ownership source -- this never recomputes territory (no second
/// ownership computation, and none per call), it only decides whether the
/// stored answer is a faction worth naming.
///
/// `None` (key omitted, never `0` or `""`: `0` is the grid's own "unowned"
/// sentinel and a blank name would read as a real faction called nothing) when:
/// * there is no claim grid, or the cell is unclaimed (`control` is not `> 0`);
/// * the cell is drawn as ocean (`live_water == Some(1)`, `sample_water_word`'s
///   encoding) -- a claim grid can hold a stale owner over cells a later sculpt
///   or a forced sea turned to ocean, and a context card must not offer "Open
///   <faction> in roster" over open water. A lake is NOT excluded: lakes are
///   inside a faction's territory;
/// * the roster has no entry for the id (an owner id past the roster's end,
///   which `civ_remove_faction` prevents but this must not trust) -- a row
///   that opens the roster on a faction the roster does not contain would land
///   nowhere. Omitted, not named `"Faction N"`.
///
/// Introduced for `OUTSTANDING_WORK.md` "CM-2 follow-ups" (the CIVIL territory
/// row's per-cell faction read): the context card's `Open <faction> in
/// roster...` / `Claim for <faction>` rows gate on the key being present.
pub fn controlling_faction(
    control: Option<i64>,
    live_water: Option<u8>,
    roster: Option<&faction_roster::FactionRoster>,
) -> Option<(i64, String)> {
    let id = control.filter(|&c| c > 0)?;
    if live_water == Some(1) {
        return None;
    }
    let entry = roster?.0.get(id as usize)?;
    Some((id, entry.name.clone()))
}

/// Runs the whole Phase 2 civilisation pass over a finished world: water bodies, biome, soil, water
/// access, carrying capacity, resource potentials, settlement suitability and placement, factions
/// and territory, provinces, roads and sea routes, names, trade balances and explanations, and
/// returns them as a [`CivData`].
///
/// With `keep` ([`KeptCiv`]) it re-derives everything below the existing settlement list without
/// placing anything (SG-02); without it, it auto-populates. Pure over its inputs apart from
/// `gpu_stages`, which it appends to when a kernel really ran on the GPU, and it must not touch
/// Godot types: that is what lets the tests drive it under `cargo test`. `forced_lakes` is Ruling
/// BO's mask, applied right after `build_water_bodies`, and `None` must reproduce the unforced
/// result byte for byte.
/// The river network the map draws and the town layouts read:
/// `WorldState::stream_order` traced along `channels` (`min_order` 1, as
/// `urban_bridge` and the map's river layer trace it), as `(polylines,
/// order)`. `None` when the world carries no such network (a loaded save,
/// which keeps neither field). Shared by [`compute_civilisation_with`] and the
/// export's suitability layer so both read one network. Must never return a
/// rebuilt network: callers fall back to that themselves, by name.
pub fn map_river_network(ws: &cartalith_engine::WorldState, gw: usize, gh: usize) -> Option<(Vec<Vec<(f64, f64)>>, &[i16])> {
    match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
        (Some(order), Some(ch)) => Some((cartalith_hydrology::trace_river_polylines(order, &ch.recv, gw, gh, 1), order.as_slice())),
        _ => None,
    }
}

/// **Ruling IO item 4**: the map's river network as the planner's
/// [`crate::JpRiverNet`] -- `WorldState::stream_order` along `channels`'
/// receivers, the pair [`map_river_network`] traces the drawn rivers from -- for
/// `JpWorld::drawn_net` and the River Transport router. `None` for a world that keeps
/// no traced network (a loaded save); callers then keep the rebuilt network. Must
/// never return a rebuilt network in its place.
pub fn map_river_net(ws: &cartalith_engine::WorldState) -> Option<crate::JpRiverNet<'_>> {
    match (ws.stream_order.as_deref(), ws.channels.as_ref()) {
        (Some(order), Some(ch)) => Some(crate::JpRiverNet { order, recv: &ch.recv }),
        _ => None,
    }
}

/// The river network the civilisation pass sites towns (Ruling N's river
/// term) and prices road crossings on, as `(order, polylines)`.
///
/// With `map_rivers` (`CivParams::map_rivers`, Ruling FF item 5, owner
/// 2026-11-15) and the map's network in hand (`map_net`, from
/// [`map_river_network`]): that network, so a town is drawn by, and a road
/// priced across, the rivers the map shows. Otherwise the reference's rebuild
/// on the final field (`fresh_river_network_with`, along the tree the world
/// was routed with, Ruling ER), which shares only about two thirds of its cells
/// with the map's (4 408 of 6 941 map cells on seed 483920 at 384,
/// `town_river_census.rs::town_placement_audit`). That is the reference
/// boundary (`WorldParams::defaults`, `map_rivers` false) and every golden, and
/// the fallback for a world with no map network. Must never mix the two: the
/// order raster and the polylines always come from one network.
#[allow(clippy::too_many_arguments)]
pub fn civ_river_network(
    ws: &cartalith_engine::WorldState,
    gw: usize,
    gh: usize,
    sea_level: f64,
    world: bool,
    river_density: f64,
    map_width_km: f64,
    map_rivers: bool,
    map_net: Option<&(Vec<Vec<(f64, f64)>>, &[i16])>,
) -> (Vec<i16>, Vec<Vec<(f64, f64)>>) {
    match map_net {
        Some((polys, order)) if map_rivers => (order.to_vec(), polys.clone()),
        // Ruling ER: rebuilt along the tree the world was routed with.
        _ => crate::fresh_river_network_with(&ws.field, &ws.flow_discharge, gw, gh, sea_level, world, river_density, map_width_km, ws.integrated_drainage, cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, world).as_ref(), cartalith_engine::fill_tilt_of(ws.basin_routing)),
    }
}

/// The harbour badge under Ruling FF item 6 (`CivParams::harbour_box`, owner
/// 2026-11-15): `radius_badge` (`civ_is_coastal`'s verdict, ocean within about
/// 12.5 km) kept only when the town's own box holds sea
/// (`cartalith_civ::urban_adapter::um_box_has_sea` at the settlement's cell,
/// the test the town layout draws its coast from). Never turns a badge on: a
/// town the radius test refused stays inland. Callers apply it only with the
/// switch on.
#[allow(clippy::too_many_arguments)]
pub fn harbour_badge(
    radius_badge: bool,
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    sea_level: f64,
    map_width_km: f64,
    x: usize,
    y: usize,
) -> bool {
    radius_badge && crate::urban_adapter::um_box_has_sea(field, water_bodies, gw, gh, sea_level, map_width_km, x as f64, y as f64)
}

/// `class`, the world's water classes, with the cells barred that the craters of its volcanoes close to a new settlement
/// (`cartalith_civ::crater_zone`, `civ.crater_keep_out`); `None` without a volcano table. For generation and the timeline, so that both ask one rule.
fn barred_sites(class: &[u8], ws: &cartalith_engine::WorldState, soil: &[f32], gw: usize, gh: usize, map_width_km: f64, world: bool) -> Option<Vec<u8>> {
    let volcanoes = ws.volcanoes.as_deref()?;
    let mut class = class.to_vec();
    crate::crater_zone::bar_craters(&mut class, volcanoes, soil, &ws.field, ws.sea_level, gw, gh, map_width_km / gw as f64, world);
    Some(class)
}

/// Where a recovery run may found a hamlet, cell by cell: on land and, with `civ.crater_keep_out` (C-12), off the craters by generation's own rule
/// ([`barred_sites`]), on soil read the way the civilisation was placed on it ([`CivData::lithology`]).
///
/// Its own function so that a test can ask it without Godot: `civ_simulate_timeline` and `junction_timeline_tests` found on the same ground.
#[allow(clippy::too_many_arguments)] // the world's shape, as `barred_sites` takes it
pub fn hamlet_ground(ws: &cartalith_engine::WorldState, civ: &CivData, opts: &cartalith_engine::CivParams, sea: f64, peak_m: f64, gw: usize, gh: usize, map_width_km: f64, world: bool) -> Vec<bool> {
    let barred = opts.crater_keep_out.then(|| {
        let slope = crate::build_slope_field(&ws.field, gw, gh, world);
        let soil = crate::build_soil_fertility(&civ.lithology(ws, sea, peak_m), &ws.temperature, &ws.rainfall, &slope, &ws.age_field);
        barred_sites(&civ.water_bodies, ws, &soil, gw, gh, map_width_km, world)
    });
    let barred = barred.flatten();
    ws.field.iter().enumerate().map(|(i, &h)| f64::from(h) >= sea && barred.as_ref().is_none_or(|b| b[i] != crate::crater_zone::SITE_BARRED)).collect()
}

/// The civilisation pass over a finished world: biome, soil, water access, carrying capacity, resource potentials,
/// settlement suitability, placement, roads, provinces and naming, in the order the body below runs them, returned as one [`CivData`].
///
/// Why a free function: it reads only the world state and the arguments, so generation, a re-run after an edit and the
/// tests all call the same body. `keep` set means the SG-02 keep path (existing places are re-used and nothing is placed);
/// `None` is auto-populate. `ocean_wind` and `faction_cultures` are passed in rather than re-derived, for the reasons at
/// each parameter.
///
/// Must never read `self` or any state outside `ws` and its arguments (two calls with equal arguments must give equal
/// civilisations), and runs on the CPU whatever `use_gpu` says (Ruling EZ item 3, noted at the resource potentials). The
/// early `drop`s below are memory only: a release must follow the value's last reader, never precede it.
#[allow(clippy::too_many_arguments)] // one parameter per fact read, so that a test can hand over each
pub fn compute_civilisation_with(
    // Told each of the fourteen steps as it begins, in order and on the calling thread, for the log and its watchdog. A hook, so that
    // nothing here logs (`REFACTOR_PLAN.md` D-7); nothing computed here may depend on it.
    mark: &dyn Fn(&'static str),
    ws: &cartalith_engine::WorldState,
    gw: usize,
    gh: usize,
    world: bool,
    map_width_km: f64,
    // `WorldParams::peak_m`: what turns the column's 5 m of loose sediment into height units (C-8).
    peak_m: f64,
    river_density: f64,
    opts: &cartalith_engine::CivParams,
    // The faction roster's culture column (`FactionRoster::cultures`) that
    // will be in force over the result -- the reference names from the
    // editable `civFactionCulture[faction]` (v2.10 20718). `&[]` names every
    // faction in its default culture, which is what a fresh roster holds.
    // Read only where this function authors names (auto-populate + villages).
    faction_cultures: &[&str],
    keep: Option<KeptCiv>,
    // `_civSeaTimeEdgeCost`'s port (`DECISIONS.md` §7i): current/wind-costed
    // sea lanes. Both callers build this via `coarse_ocean_wind_fields`,
    // which needs `self.params`/a local `p: &WorldParams` this free
    // function does not otherwise take -- see that function's own doc
    // comment for why it is computed there and handed in rather than
    // re-derived here.
    ocean_wind: (&crate::JpCoarseField, &crate::JpCoarseField),
    // Ruling BO: the world's forced lakes (`WorldGen::forced_lakes`), applied
    // to the classification straight after `build_water_bodies` -- where the
    // reference applies `forceLake`, inside `buildWaterBodies` -- so every
    // stage below (biome, settlement siting, routing) reads the same water
    // the map draws. `None` for a fresh generation, which has no forced lake
    // yet, and for every test caller: the civ layer of a world with no forced
    // lake is byte-identical to before this parameter existed.
    forced_lakes: Option<&[u8]>,
    // Ruling ET: `WorldParams::lake_balance`, so the civ layer reads the
    // lakes the map draws (the balance runs inside
    // `render::water_bodies_floored_balanced`, the one body both share).
    lake_balance: bool,
    // Ruling JN: `WorldParams::lake_inflow_fill`, the balance's rule for a pool its inflow cannot fill, for the same
    // reason (read only with `lake_balance`).
    lake_inflow_fill: bool,
) -> CivData {
    mark("civ: water bodies, biome, soil, carrying capacity");
    let keeping = keep.is_some();
    // The reference's `wantCounts`. Only the auto-populate path reads it: the
    // SG-02 keep path places nothing.
    let want = opts.want_counts();
    let sea_level = ws.sea_level;
    // The one body the drawn map uses too (`WorldGen::drawn_water_bodies`),
    // so a live sea-level move (`sea_live_bridge`) that refreshes
    // `CivData::water_bodies` from the drawn classification holds exactly
    // what this pass would have built at that level.
    // Owner Ruling DJ item 2: the world's own table, so a maar's lake stands
    // under the lake-area floor here as on the drawn map.
    let mut wb = crate::water::water_bodies_at(&ws.field, &ws.rainfall, gw, gh, sea_level, world, forced_lakes, ws.volcanoes.as_deref().map(|v| v.as_slice()), crate::water::LakeBalanceInputs::when(lake_balance, lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature));
    let biome = crate::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);

    let soil_slope = crate::build_slope_field(&ws.field, gw, gh, world);
    // C-8: the finished land's own rock where the world has a column. A kept layer reads what it was placed on, whatever the
    // switch says now; only a new world or a re-populate asks the switch.
    let rock_column = keep.as_ref().map_or(opts.rock_column, |k| k.rock_column) && ws.geology.column().is_some();
    let lithology = crate::civ_lithology(ws, sea_level, peak_m, rock_column);
    let soil = crate::build_soil_fertility(&lithology, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);

    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
    let water_access = crate::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea_level, flow_thresh, world);
    // `civBiomeKChk` (`set_biome_k_enabled`, `CivParams::biome_k`). The
    // reference's own `currentCarryingCapacity` (line 6453) passes
    // `{biomeK:_biomeK, wetMask:_biomeK?currentWetlandMask():null}` -- the
    // wetland mask is built ONLY when the residual is on, and the `0.0`
    // default short-circuits the whole correction, so the OFF path below is
    // byte-identical to what this line always did.
    let wetland = if opts.biome_k {
        Some(crate::build_wetland_mask(&wb.classification, &ws.field, &ws.rainfall, &soil_slope, sea_level))
    } else {
        None
    };
    let carrying_cap = crate::build_carrying_capacity(
        &soil, &water_access, Some(&biome), &ws.temperature, &ws.field, sea_level,
        if opts.biome_k { 1.0 } else { 0.0 }, wetland.as_deref(),
    );
    // Its only reader. Memory only (`MEMORY_OPTIMIZATION_SCOPE.md`, the
    // 2026-09-27 pass): every early release in this function frees a raster
    // after its last reader, so no value computed here can change.
    drop(wetland);

    // The civilisation layer runs on the CPU whatever `WorldParams::use_gpu`
    // says (Ruling EZ item 3, 2026-11-15; `cartalith_engine::GPU_PATH_KERNELS`).
    // Its two GPU kernels (resource potentials' per-cell kernel and settlement
    // suitability, `OUTSTANDING_WORK.md` §2.6) gave different civilisations on
    // the PC and the 6T over the same CPU terrain (`device_stage_bench` with
    // `SNAP_GPU=0 SNAP_CIV_GPU=1`: civ digest `ffb0fad0` against `92a11160`;
    // `PERFORMANCE_BENCHMARKS.md` §12.8) and were not faster end to end on
    // either. The kernels stay in `cartalith-gpu` with their own tests.
    mark("civ: resource potentials");
    let mut resources = crate::build_resource_potentials(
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
        sea_level,
        Some(&ws.volcanic_field),
        true,
        false, world,
    );
    // Soil and the resource kernel were its last two readers.
    drop(lithology);
    // `ResourcePotentials` carries all 15 fields (`build_resource_potentials`
    // computes them together in one shared per-cell loop -- not splittable
    // without real restructuring, `MEMORY_OPTIMIZATION_SCOPE.md`). Only 9
    // (`SUIT_RESOURCE_KEYS`) feed `build_settlement_suitability`'s mineral
    // term via `ctx.resources` below, but as of the economy wiring
    // (`ECONOMY_SCOPE.md`) the other 6 (clay/buildstone/flint/obsidian/
    // sulfur/alum) are no longer dead weight either -- the per-settlement
    // trade-balance computation further down (right before this struct's
    // free point) genuinely needs the full 15-key vocabulary. The free that
    // used to happen right here (immediately after this call) has moved to
    // just after that computation, once `settlements` exists -- a real,
    // bounded, measured tradeoff (these 6 fields, ~96 MB at 2048x2048, now
    // stay resident through settlement placement/roads/naming instead of
    // being dropped immediately), not a silent revert of the memory fix:
    // steady-state after `compute_civilisation()` returns is unaffected,
    // only this function's own transient peak grows by that bounded amount.

    mark("civ: corridors, landmass, coast reach, flood");
    let raw_slope = crate::build_raw_slope_field(&ws.field, gw, gh, world);
    let corridors = crate::build_route_corridors(&ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea_level, world, flow_thresh);
    let landmass = crate::build_landmass_quality(&ws.field, Some(&carrying_cap), gw, gh, sea_level, world);
    // `coast_sdf` is no longer the suitability coastal term's input -- Ruling
    // N's coastal half replaced that with `coast_reach` below. Its one reader
    // is the settlement panel's `coast_dist_cells`, so it is built beside the
    // explanations further down, after the six extra resource grids are
    // freed, rather than here: held from here it sat 10.24 MiB (at 2048x1311)
    // under the civ pass's peak, and its jump-flood scratch spiked 46 MiB on
    // top of the plateau (`MEMORY_OPTIMIZATION_SCOPE.md`, 2026-09-27 pass).
    // Ruling N's coastal half: proximity to a real traced OCEAN coastline
    // (EF-6's tracer, intersected with `build_water_bodies`' ocean class),
    // not distance to the nearest water cell of any kind.
    let coast_reach = crate::build_coast_reach(
        &cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea_level),
        &wb.classification,
        gw,
        gh,
    );
    let flood = crate::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea_level);
    // The river network the MAP draws and the town layouts read
    // (`WorldState::stream_order` traced along `channels`), traced only when a
    // switch below reads it, so the reference boundary allocates nothing for
    // it. `None` for a world without that network (a loaded save).
    mark("civ: river network and river terms");
    let map_net = if opts.river_front || opts.map_rivers || opts.site_map_terms { map_river_network(ws, gw, gh) } else { None };
    // One network, two products: `river_order` for the road network's
    // crossing costs and the settlement diagnostics below, `river_polys` for
    // Ruling N's suitability river term. Ruling FF item 5 (`civ.map_rivers`,
    // owner 2026-11-15): the map's own network; off (the reference, and a
    // world with no map network), the civ pass's rebuild, which shares only
    // about two thirds of its cells with the map's
    // (`cartalith_civ::build_river_front`'s doc). See `civ_river_network`.
    let (river_order, river_polys) = civ_river_network(ws, gw, gh, sea_level, world, river_density, map_width_km, opts.map_rivers, map_net.as_ref());
    let river_reach = crate::build_river_reach(&river_polys, &river_order, gw, gh);
    // Ruling EX (2026-11-14): the river frontage term and the river constraint
    // (`river_on`, read by placement and village seeding below), built only
    // when `civ.river_front` is on, so the reference boundary allocates nothing
    // for them. Both read the map's network (`map_net`) whatever
    // `civ.map_rivers` says; a world without it falls back to the network
    // above.
    let cell_m = map_width_km * 1000.0 / gw as f64;
    let (river_front, river_on) = if opts.river_front {
        let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
            Some((p, o)) => (p, o),
            None => (&river_polys, &river_order),
        };
        (
            Some(crate::build_river_front(polys, order, gw, gh, cell_m)),
            Some(crate::build_river_on(polys, gw, gh, cell_m)),
        )
    } else {
        (None, None)
    };
    // Finding F36 (`civ.site_map_terms`): the confluence term, on the same
    // network as the frontage term. Built only when on.
    let confluence = opts.site_map_terms.then(|| {
        let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
            Some((p, o)) => (p, o),
            None => (&river_polys, &river_order),
        };
        crate::build_river_confluence(polys, order, gw, gh)
    });
    // The proxy's own search square (`um_site_kind_from_terrain`): the towns
    // the constraint moves are the ones the layout would call river towns.
    let river_constraint = river_on.as_deref().map(|on| crate::RiverOn {
        on,
        reach: crate::urban_adapter::um_site_kind_radius_cells(gw, map_width_km) as isize,
    });
    drop(river_polys);
    drop(map_net);

    // One definition, built twice: here for the suitability grid, and again
    // for the per-settlement explanations below, after the six extra
    // resource grids have been freed (a live `ctx` borrows `resources`, so
    // the free cannot happen while this one is still in use). A macro rather
    // than two literals so the explanations can never read a different
    // context from the one that placed the towns.
    macro_rules! suitability_ctx {
        () => {
            crate::SuitabilityCtx {
                water_bodies: Some(&wb.classification),
                corridor: Some(&corridors),
                landmass: Some(&landmass.quality),
                flow: Some(&ws.flow_discharge),
                river_reach: Some(&river_reach),
                coast_reach: Some(&coast_reach),
                river_front: river_front.as_deref(),
                confluence: confluence.as_deref(),
                resources: Some(&resources),
                rain: Some(&ws.rainfall),
                flood: Some(&flood),
                slope_raw: Some(&raw_slope),
                flow_thresh,
            }
        };
    }
    let ctx = suitability_ctx!();

    // The reference names its own two slope reads separately (`currentSoil`'s
    // `slopeN` and the suitability pass's), and this port had followed it into
    // calling `build_slope_field` twice with the identical four arguments over
    // an immutable `ws.field` -- 2.65 ms of the same answer at 2048x2048.
    // `soil_slope` above IS that answer, bit for bit.
    // CPU whatever `use_gpu` says (Ruling EZ item 3; see the resource
    // potentials above).
    mark("civ: settlement suitability");
    let mut suit = crate::build_settlement_suitability(
        &soil, &water_access, &carrying_cap, &ws.field, &soil_slope, gw, gh, sea_level, Some(&ctx),
    );
    // C-12 (`civ.crater_keep_out`): the water classes as the passes that place a settlement read them, with the cells beside a living
    // crater barred, and no suitability there for a seed to stand on. Off: the world's own classes, by control flow.
    let barred = opts.crater_keep_out.then(|| barred_sites(&wb.classification, ws, &soil, gw, gh, map_width_km, world)).flatten();
    if let Some(b) = &barred {
        for (s, _) in suit.iter_mut().zip(b).filter(|(_, c)| **c == crate::crater_zone::SITE_BARRED) {
            *s = 0.0;
        }
    }
    let site_class: &[u8] = barred.as_deref().unwrap_or(&wb.classification);
    // SG-02: which kept settlements are road-network nodes, as indices back
    // into the kept list. Villages are excluded (see `CivData::village_tids`),
    // so this is not the identity map and `topology`'s edge endpoints have to
    // be remapped through it below. Empty on the auto-populate path, where
    // `placements` *is* the network and no remap is needed.
    let net_idx: Vec<usize> = match keep.as_ref() {
        Some(k) => (0..k.settlements.len())
            .filter(|&i| !k.village_tids.contains(&k.settlements[i].tid))
            .collect(),
        None => Vec::new(),
    };
    let mut placements: Vec<crate::SettlementPlacement> = match keep.as_ref() {
        // SG-02: the kept list's own placements, straight through. Roads,
        // territory and provinces below are then rebuilt around exactly the
        // settlements that are actually on the map.
        Some(k) => net_idx.iter().map(|&i| k.settlements[i].placement).collect(),
        None => {
            // Reference `_civIterativeAutoWorld` (the real auto-populate entry
            // point this function mirrors -- not the standalone .f32/JSON export
            // path, which the earlier golden-parity fixtures were built against):
            // `findSettlementSeeds(suit,GW,GH,{thresh:wantCounts?0.35:SETTLE_SEED_THRESH,suppR})`
            // with `suppR=wantCounts?...:Math.max(6,(GW/22)|0)` (v2.11 25878-25879).
            //
            // Without fixed counts: `SETTLE_SEED_THRESH=0.42`/`max(6, floor(GW/22))`
            // -- found and flagged by Phase 2 milestone 15's own investigation
            // (`PHASE2_SCOPE.md`), corrected here rather than left as the
            // placeholder 0.65/GW/20 an earlier pass used. Both are `civ.*`
            // parameters now, and both DEFAULT to exactly those two reference
            // values. The `6`-cell floor stays a literal: it is the reference's
            // own guard against a small grid suppressing nothing, not a knob.
            //
            // With fixed counts (`civ.fixed_counts`, `CivParams::want_counts`)
            // the reference SUBSTITUTES both, and so does this
            // (`civ_want_counts_seed_params`), the two dials unread.
            let (thresh, supp_r) = match want {
                Some(w) => crate::civ_want_counts_seed_params(gw, w.iter().sum()),
                None => (opts.seed_thresh, (gw as f64 / opts.seed_suppress_div.max(1.0)).floor().max(6.0)),
            };
            let seeds = crate::find_settlement_seeds(&suit, gw, gh, thresh, supp_r);
            // `river_constraint` is `None` with `civ.river_front` off: the
            // reference's placement by control flow.
            let mut placed = crate::place_settlements_on_rivers(
                &seeds, &suit, &ws.field, site_class, &wb.fill_level, gw, gh, sea_level, world, opts.factions.max(0),
                &flood, &ws.flow_discharge, flow_thresh, map_width_km, want, river_constraint,
                // Ruling FI items 1 and 3: port candidates nudged to the shore.
                opts.port_shore,
                // Ruling FK item 2: port candidates within about 4 km of the ocean.
                opts.port_reach, world,
            );
            // Ruling FF item 6 (`civ.harbour_box`): the harbour badge needs sea
            // in the town's own box. Here, on the placements' final cells and
            // before anything reads `coastal` (the sea lanes, recovery's ports
            // and trade navigability all come later); the SG-02 keep path above
            // keeps each settlement's saved badge. Off: the reference's radius
            // test alone, by control flow.
            if opts.harbour_box {
                for p in placed.iter_mut() {
                    p.coastal = harbour_badge(p.coastal, &ws.field, &wb.classification, gw, gh, sea_level, map_width_km, p.x, p.y);
                }
            }
            placed
        }
    };
    // Village seeding is the only reader of `suit` and `wb.fill_level` after
    // placement, so without it both are freed here, before the road network
    // (the civ pass's highest spike). One flag for both sites, so the free and
    // the seeding cannot disagree about whether the grids are still wanted.
    // F24: the explicit "Seed villages" action seeds over a kept list too, whatever `civ.villages` says.
    let seed_now = keep.as_ref().is_some_and(|k| k.seed_villages);
    let seeding_villages = (opts.villages && !keeping) || seed_now;
    if !seeding_villages {
        suit = Vec::new();
        wb.fill_level = Vec::new();
        // `basin` (4 bytes a cell) has no reader yet; freed beside `fill_level`
        // so the new per-basin data adds nothing to the civ pass's peak.
        wb.basin = Vec::new();
        wb.basin_outlet = Vec::new();
    }

    // Real auto-populate road network, not `build_road_network` (that's
    // `buildRoadNetwork`, the reference's *manual*-placement-tool
    // algorithm -- an earlier pass here used it as a stand-in for the
    // auto-populate system before that system was ported at all). Now
    // that both exist: `civ_hierarchical_network_topology` (Phase 2
    // milestone 12, the real `_civHierarchicalNetwork` raw topology) then
    // `civ_consolidate_and_smooth_ways` (milestone 14) for the
    // Catmull-Rom-smoothed, classified, named polylines this map actually
    // draws.
    //
    // Built through `_civIterativeAutoWorld`'s centrality -> tier loop
    // (`civ_iterative_network`): three network builds, re-tiering every
    // settlement from its betweenness between them, as the reference's
    // Auto-populate does. Until 2026-09-23 this was one build and no
    // re-tiering. The SG-02 keep path takes one pass: its `kind`s may be a
    // user's own edits, which the loop would overwrite -- the same reason the
    // metropolis pass below is skipped there. Fixed counts take one pass too,
    // the reference's own `if(wantCounts) break` (v2.11 26107): re-tiering by
    // centrality would undo the counts the user asked for.
    mark("civ: settlement placement and road network (civ_iterative_network_with)");
    let passes = if keeping || want.is_some() { 1 } else { crate::CIV_AUTO_WORLD_PASSES };
    // Ruling FI item 2 (`civ.map_crossings`): every crossing of a river the
    // pricing network draws is charged; off, the reference's flow gate.
    let mut topology = crate::civ_iterative_network_with(
        &mut placements, passes, gw, gh, sea_level, &ws.field, &ws.flow_discharge, &river_order, &biome, &wb.classification, world, map_width_km,
        opts.map_crossings,
    );
    // `RoadEdge::a`/`.b` index into `placements`, and
    // `civ_consolidate_and_smooth_ways` below reads them as indices into
    // `settlements` -- an identity the auto-populate path gets for free
    // (villages are appended after, never interleaved) and the SG-02 path
    // does not, since `net_idx` skipped the villages. `path` is cell
    // indices, and `usage_count` is per cell, so neither is affected;
    // `degree_of` is internal to the topology pass and read by nothing here.
    if keeping {
        for e in topology.edges.iter_mut() {
            e.a = net_idx[e.a];
            e.b = net_idx[e.b];
        }
    }
    // v0.75 imperial-seat promotion (`_civSelectMetropolises`, reference
    // lines 24961-24989), wired exactly where the reference wires it: inside
    // auto-populate, AFTER the road network exists and its betweenness has
    // been measured, BEFORE naming/population -- reference line 25711, whose
    // own guard is `_civMetropolis && !wantCounts` (v2.11 26229) -- and so is
    // this one's: `want.is_none()` below. Default OFF like the reference's.
    //
    // The reference reads betweenness out of `_civNetworkMetrics(places,
    // ways)` (line 21931), which this port has never needed and does not
    // have. What `civ_select_metropolises` actually consumes is only the
    // RATIO `betweenness[i]/max_btw`, so the missing piece is just Brandes
    // over the ways graph -- which `cartalith-civ` already ships as
    // `timeline::civ_betweenness_from_adjacency` (its own doc: "the same
    // algorithm `_civNetworkMetrics` uses"). `_civNetworkMetrics`' own
    // `(n-1)(n-2)` normalisation cancels in that ratio, so feeding it the
    // un-normalised values is bit-identical, and
    // `golden_parity_metropolis_recovery.rs`'s
    // `betweenness_normalisation_cancels_out` pins exactly that.
    //
    // Adjacency is built from `topology.edges`' own place indices (`a`/`b`),
    // which is what the reference's `w.aIdx`/`w.bIdx` preferred branch uses
    // too -- its geometric `nearestPlace` fallback exists only for ways that
    // carry no logical endpoints, a shape this port never produces. Sea
    // lanes are excluded here for the same reason the reference excludes
    // them (`if(w.sea) continue`): they are not part of `topology.edges` at
    // all.
    // `keep.is_none()`: promotion overwrites `kind`, and on the SG-02 path
    // `kind` may be a user's own choice from the place editor. Re-running it
    // there would quietly undo an edit, which is the one thing that path
    // exists not to do.
    if opts.metropolis && keep.is_none() && want.is_none() {
        let mut adj: Vec<std::collections::BTreeSet<usize>> =
            vec![Default::default(); placements.len()];
        for e in &topology.edges {
            if e.a != e.b && e.a < adj.len() && e.b < adj.len() {
                adj[e.a].insert(e.b);
                adj[e.b].insert(e.a);
            }
        }
        let adj: Vec<Vec<usize>> = adj.into_iter().map(|s| s.into_iter().collect()).collect();
        let btw = crate::timeline::civ_betweenness_from_adjacency(&adj);
        let max_btw = btw.iter().copied().fold(0.0f64, f64::max);
        // The reference's caller also pushes `trade_hub`/`administrative`
        // onto the promoted place's `traits` (line 25713-25714). This port
        // has no per-settlement trait vector at all (`NamedSettlement` is
        // tid/placement/name/pop) -- the same already-disclosed boundary
        // `timeline_bridge.rs` records for `fortified`/`ruins` -- so `kind`
        // is the whole of the promotion here. Nothing downstream in this
        // port reads either trait.
        for i in crate::civ_select_metropolises(
            &placements,
            &btw,
            max_btw,
            crate::MetropolisOpts::default(),
        ) {
            placements[i].kind = crate::SettlementKind::Metropolis;
        }
    }
    let placements = placements;
    // Owner Ruling EU item 1 (2026-11-12): routes that come close on the way to
    // the same place share one trunk (`cartalith_civ::way_merge`). After the
    // centrality loop and the metropolis pick, so the pairs, tiers and seats are
    // the ones those chose; before village seeding and consolidation, so the
    // villages, the drawn ways and `road_edges` all read the merged network.
    // Gravity reads `placements` (pass 1's own list); the order reads each
    // edge end's tier in the index space the edges are in by now (the kept
    // list on the SG-02 path, remapped above). Off in `WorldParams::defaults`
    // and for a save without the key: the reference's network, by control flow.
    if opts.merge_ways {
        let kinds: Vec<crate::SettlementKind> = match keep.as_ref() {
            Some(k) => k.settlements.iter().map(|s| s.placement.kind).collect(),
            None => placements.iter().map(|p| p.kind).collect(),
        };
        crate::way_merge::civ_merge_network_paths(
            &mut topology, &placements, &kinds, gw, gh, sea_level, &ws.field, &ws.flow_discharge, &river_order, &biome,
            &wb.classification, world, map_width_km, &crate::way_merge::WayMergeOpts::default(),
            opts.map_crossings,
        );
    }

    let roads = &topology.edges;
    // Still needed below by `assign_territory` (independent of which road
    // algorithm produced `roads` above -- territory's own Dijkstra runs
    // over this same real terrain-cost field directly, per capital).
    mark("civ: travel cost, names, settlements");
    let cost = crate::build_travel_cost(&ws.field, gw, gh, sea_level, world);

    // Reference `_civIterativeAutoWorld`: placement-naming and village
    // seeding draw from ONE continuous mulberry32 stream, not two
    // independent ones (`civ_seed_villages`'s own doc comment). Only
    // matters when villages are actually requested -- the plain
    // `name_and_populate_settlements()` (fresh RNG each call, milestones
    // 8/9's own golden-verified default path) stays exactly as before
    // when they're not, so disabling this toggle is still bit-identical
    // to every existing golden fixture. `_civVillages` (reference default
    // OFF, Phase 2 milestone 15's own "flagged, not resolved" note): opt-
    // in here too, matching JS's real default.
    //
    // The stream is hoisted out of that branch (it used to be created
    // inside it) because the v0.82 recovery pass below is the reference's
    // *third* consumer of the same continuous `rng` closure -- reference
    // line 25761 draws from the very stream naming and village seeding
    // already drew from. Hoisting is bit-identical for the villages-off
    // path: `name_and_populate_settlements()` is literally
    // `civ_name_rng()` followed by the `_with_rng` call now made here.
    let mut rng = crate::civ_name_rng();
    // F24: a second seeding must not replay the names the first one drew. The stream is advanced by a
    // count taken from the live tid counter, so the result is a function of the world's state alone
    // (deterministic) and differs from press to press (`next_tid` grows with every settlement added).
    if let Some(k) = keep.as_ref().filter(|k| k.seed_villages) {
        for _ in 0..(k.next_tid * 3 + 1) {
            rng.next_f64();
        }
    }
    // SG-02: naming, village seeding and the recovery phase all *author*
    // settlements. On the keep path they have already run once, and their
    // output is part of what is being kept -- re-running them would rename
    // every place, append a second copy of every village, and apply the
    // collapse a second time on top of itself.
    let (mut settlements, kept_next_tid, kept_village_tids, kept_way_tids) = match keep {
        Some(k) => (k.settlements, k.next_tid, k.village_tids, k.way_tids),
        None => (
            crate::name_and_populate_settlements_with_rng(&placements, &mut rng, faction_cultures),
            1u64,
            Default::default(),
            Default::default(),
        ),
    };
    // Which entries are villages, tracked positionally until `tid`s are
    // assigned further down. Rebuilt through the recovery pass below, which
    // can drop entries and so invalidates any index range captured here.
    let mut is_village = vec![false; settlements.len()];
    // Ruling EU item 1: a merged network is consolidated without the
    // extend-back pass, which would draw each shared trunk twice
    // (`civ_consolidate_merged_ways`' doc). The reference's network keeps it. Its three calls are never one: `civ_consolidate_and_smooth_ways`' doc.
    let consolidate = if opts.merge_ways {
        crate::civ_consolidate_merged_ways
    } else {
        crate::civ_consolidate_and_smooth_ways
    };
    // Owner finding F27 / Ruling GL (`civ.junction_settlements`): hamlets founded where the roads
    // converge, likelier near a river and between larger settlements. Found BEFORE the village pass,
    // from the base network's ways, so they claim their sites first and the villages then keep their
    // spacing from them: after it, the ten-kilometre village spacing had already filled every
    // junction's surroundings (measured: 0-1 founded in six worlds). Appended like villages (flagged
    // `is_village`: the connector below joins them and they carry the village `tid` set). Never on
    // the SG-02 keep path, which would author settlements twice. Own stream, so no other draw moves.
    // Off: control flow skips it.
    if opts.junction_settlements && !keeping {
        let ways0 = consolidate(&topology, &settlements, &ws.field, &wb.classification, gw, gh, map_width_km);
        let (field, class, flow) = (&ws.field, site_class, &ws.flow_discharge);
        let dry = |x: usize, y: usize| field[y * gw + x] as f64 >= sea_level && class[y * gw + x] == 0;
        let river = |x: usize, y: usize| flow[y * gw + x] as f64 >= flow_thresh;
        let jw = crate::junction::JunctionWorld { gw, gh, map_width_km, dry: &dry, river: &river, cultures: faction_cultures };
        let mut jrng = cartalith_rng::Mulberry32::new(crate::junction::JUNCTION_STREAM_SEED ^ settlements.len() as u32);
        let founded = crate::junction::civ_junction_settlements(&ways0, &settlements, &jw, 1.0, &mut jrng);
        is_village.resize(settlements.len() + founded.len(), true);
        settlements.extend(founded.into_iter().map(junction_hamlet));
    }
    if seeding_villages {
        // `civ_seed_villages` needs the downsampled routing grid's
        // (rw, sc) that `civ_hierarchical_network_topology` builds
        // internally (`civ_routing_grid`, private to `cartalith-civ`) --
        // replicated here rather than widening that crate's public API
        // mid-flight while another fork is concurrently editing it. Pure
        // function of `field`/`gw`/`gh` alone, independent of which road
        // algorithm actually produced `roads` above.
        //
        // `cartalith_civ::RW_CAP` (Ruling BT, `LARGE_ITEM_RULINGS.md`,
        // 2026-09-28) is `pub` for exactly this replication, so this stays
        // in lockstep with `civ_routing_grid`'s own cap rather than a
        // second hardcoded literal drifting from it.
        let routing_rw = gw.min(crate::RW_CAP);
        let routing_sc = routing_rw as f64 / gw as f64;
        let villages = crate::civ_seed_villages_on_rivers(
            &settlements,
            roads,
            routing_rw,
            routing_sc,
            &mut rng,
            &suit,
            &ws.field,
            site_class,
            &wb.fill_level,
            gw,
            gh,
            sea_level,
            map_width_km,
            faction_cultures,
            river_constraint,
        );
        // Reference `_civSeedVillages`'s own added object has no
        // suitability score, no capital/coastal flags, and an
        // unconditional `pop:0` -- `VillageSettlement`'s own doc comment
        // is explicit these are never populated for a village. Wrapped as
        // a `NamedSettlement`/`SettlementPlacement` here (not a distinct
        // rendered shape) purely so `get_settlements()`/`map_overlay.gd`
        // need zero changes: a village renders exactly like any other
        // hamlet, which is what the reference's own hamlet-tier tagging
        // for these already implies.
        settlements.extend(villages.into_iter().map(|v| crate::NamedSettlement {
            tid: 0,
            placement: crate::SettlementPlacement {
                x: v.x,
                y: v.y,
                suit: 0.0,
                faction: v.faction,
                capital: false,
                kind: crate::SettlementKind::Hamlet,
                coastal: false,
            },
            name: v.name,
            pop: 0,
        }));
        is_village.resize(settlements.len(), true);
    }

    // Milestone 14 consolidation/smoothing needs NAMED settlements
    // (`pa.name`/`pb.name`) -- must run after the naming/village block
    // above, not alongside `topology`. `topology.edges`' `a`/`b` indices
    // are into the pre-village `placements` order, which `settlements`
    // preserves as its own prefix (villages are appended after, never
    // interleaved), so indexing stays valid whether or not villages ran.
    //
    // Built HERE, before the recovery pass below, rather than after it: the
    // reference names its ways inside `_civHierarchicalNetwork`, long before
    // `_civApplyRecovery` (v2.11 26279), and the village connectors below
    // route against these ways. Recovery can DROP entries, which re-indexes
    // `settlements`; the recovery block remaps and rebuilds what hangs off
    // the old indices (`remap_after_recovery`). With recovery at its default
    // (`Stable`, a strict no-op) `settlements` is the same list at both
    // points, so the default path is unchanged.
    mark("civ: consolidate ways");
    let mut ways = consolidate(&topology, &settlements, &ws.field, &wb.classification, gw, gh, map_width_km);
    // Where the network's ways end and the village connectors begin, for the
    // recovery remap below.
    let n_network_ways = ways.len();

    // `_civConnectVillageAddons` (reference v2.11 25766): every addon village
    // gets a dirt track (`WayType::Ancient`) into the network just built. The
    // reference calls it unconditionally right after seeding (26213, "must run
    // right here, AFTER places.push") and again from Generate Roads (21999),
    // which is this function's SG-02 keep path -- there the villages are the
    // kept `village_tids`, and the connectors are regenerated onto the
    // rebuilt network rather than kept (the reference's v1.72 BUG-B note).
    //
    // Before recovery, as there (26279 comes after 26213). Its `a_idx`/`b_idx`
    // are indices into this pre-recovery `settlements`, like every other
    // way's.
    //
    // The cost grid is the reference's plain `_civLandCostGrid`: no
    // `DECISIONS.md` §7i corridor/flow terms, which the reference applies to
    // the Route/Way tools and never to this pass.
    {
        let conn_villages: Vec<bool> = if keeping {
            // `is_village` is all `false` on the keep path except for villages this very call seeded (F24),
            // which have no `tid` yet and so are not in `kept_village_tids`.
            settlements.iter().enumerate().map(|(i, s)| kept_village_tids.contains(&s.tid) || is_village.get(i).copied().unwrap_or(false)).collect()
        } else {
            is_village.clone()
        };
        if conn_villages.iter().any(|&v| v) {
            let way_refs: Vec<crate::tools::WayRef> = ways.iter().map(crate::tools::WayRef::from).collect();
            let ctx = crate::tools::RouteContext {
                field: &ws.field,
                water_bodies: &wb.classification,
                biome: None,
                river_order: None,
                places: &settlements,
                ways: &way_refs,
                gw,
                gh,
                sea: sea_level,
                world, wrap_slope: world,
                map_width_km,
                corridors: None,
                flow: None,
                flow_thresh: 0.0,
            };
            let conn = crate::tools::civ_connect_village_addons(&ctx, &conn_villages);
            ways.extend(conn);
        }
    }

    // v0.82 static post-collapse recovery (`_civApplyRecovery`, reference
    // lines 24619-24640), wired where the reference wires it: reference line
    // 25761, `if(_civRecoveryPhase>0) places=_civApplyRecovery(places,
    // _civRecoveryPhase, rng, {})` -- after the population pass, so tiers and
    // populations are final before collapse is applied, and drawing from the
    // same continuous stream. Phase `Stable` is a strict no-op that consumes
    // nothing, so the default path is byte-identical to not running it.
    //
    // `CollapsePlace` is the crate's own type for this pass (shared with the
    // v0.85 stepper); `timeline_bridge` already owns both conversions, and
    // the same disclosure applies here as there -- the `ruins`/`fortified`
    // flags this pass sets have no home on `NamedSettlement`, so they are
    // computed and then dropped at this boundary. `kind` and `pop`, which
    // everything downstream actually reads, survive intact.
    if !keeping && recovery_phase_of(opts) != crate::timeline::RecoveryPhase::Stable {
        let before: Vec<crate::timeline::CollapsePlace> = settlements
            .iter()
            .enumerate()
            .map(|(i, s)| crate::timeline::CollapsePlace {
                // `tid` is still 0 at this point (assigned further down), so
                // the index stands in as the identity for the map-back.
                tid: i as u64,
                x: s.placement.x,
                y: s.placement.y,
                kind: s.placement.kind,
                pop: f64::from(s.pop),
                fortified: false,
                ruins: false,
                port: s.placement.coastal,
            })
            .collect();
        let after = crate::timeline::civ_apply_recovery(
            &before,
            recovery_phase_of(opts),
            &mut rng,
            crate::timeline::RecoveryOpts::default(),
        );
        // `civ_apply_recovery` can drop entries, so the village flags are
        // carried through the same index map rather than left behind.
        is_village = after.iter().map(|p| is_village[p.tid as usize]).collect();
        let index_map = recovery_index_map(before.len(), &after);
        settlements = after
            .into_iter()
            .map(|p| {
                let mut s = settlements[p.tid as usize].clone();
                s.placement.kind = p.kind;
                s.pop = p.pop.max(0.0).round() as u32;
                s
            })
            .collect();
        // ...and so does everything that names a settlement by index: the
        // raw edges and every way (audit 2026-09-24, Part 1 A3 -- until then
        // they kept their pre-recovery indices, so trade, belief links,
        // manpower and the save all read a different town at each end).
        // Only phases I and II drop anything; III and IV keep every entry,
        // the map is the identity, and nothing here runs.
        if settlements.len() < before.len() {
            ways = remap_after_recovery(&index_map, &mut topology, ways, n_network_ways, |topo| {
                consolidate(topo, &settlements, &ws.field, &wb.classification, gw, gh, map_width_km)
            });
        }
    }


    // Ruling EU item 1: with shared trunks, a branch's junction end is joined
    // onto the drawn line of the way it meets (consolidation cuts it at a routed
    // cell, a smoothing tolerance off the drawn trunk). After recovery, so the
    // rebuilt ways and the village tracks are joined too.
    // Village tracks then end where a road (or an earlier village track) that
    // carries them to their own destination begins to run beside them, instead
    // of running beside it into town (`civ_join_tracks_to_network`'s doc) --
    // after the roads' own junctions are joined, so a track lands on the final
    // road line.
    if opts.merge_ways {
        crate::way_merge::civ_snap_junction_ends(&mut ways, &settlements, gw);
        crate::way_merge::civ_join_tracks_to_network(&mut ways, gw);
    }

    // Economy (`ECONOMY_SCOPE.md`): per-settlement resource trade balance,
    // `_civPlaceTrade`'s hinterland term against `_civFactionAggregates`'s
    // world mean -- the one piece of that pair genuinely independent of
    // territory, so it runs here, right after `settlements` (not after
    // `territory` below, which it doesn't need). Real 15-key vocabulary,
    // hence run before `resources`' six extra fields are freed just below.
    mark("civ: trade balances");
    let world_mean_resources = crate::civ_world_mean_resources(&resources, &ws.field, sea_level);
    let trade_balances: Vec<crate::TradeBalance> = settlements
        .iter()
        .map(|s| {
            let cat_km2 = crate::civ_catchment_km2(s.placement.kind);
            let radius = crate::civ_catchment_radius_cells(cat_km2, map_width_km, gw);
            let ctx_mean = crate::civ_place_resource_context(
                &resources, &ws.field, gw, gh, sea_level, s.placement.x as i64,
                s.placement.y as i64, radius, world,
            );
            crate::civ_resource_trade_balance(&ctx_mean, &world_mean_resources)
        })
        .collect();
    // See the comment on `build_resource_potentials`'s own call site: this
    // free used to happen immediately after that call, before the economy
    // wiring above needed the full 15-key vocabulary through settlement
    // placement. The trade balances just above are the last reader of these
    // six; the explanations below read only `SUIT_RESOURCE_KEYS`. Freed
    // before the explanations rather than after them so that `coast_sdf`'s
    // jump-flood scratch, built next, lands on the lower plateau.
    resources.clay = Vec::new();
    resources.buildstone = Vec::new();
    resources.flint = Vec::new();
    resources.obsidian = Vec::new();
    resources.sulfur = Vec::new();
    resources.alum = Vec::new();
    // The panel's `coast_dist_cells` -- see where it used to be built, above.
    mark("civ: coast distance, settlement explanations");
    let coast_sdf = crate::build_coast_sdf(&ws.field, gw, gh, sea_level);
    // The same context the suitability grid was built from (the macro above).
    let ctx = suitability_ctx!();
    // Causal-chain explainer (`VISION.md`): decompose the suitability score
    // at each settlement's own cell into its real weighted terms, so the UI
    // can answer "why is this town here?" from the actual arithmetic that
    // placed it rather than a template.
    //
    // Computed HERE, and per-settlement rather than per-cell, for a real
    // reason: every raster this needs (soil/water/carrying-capacity/coast
    // SDF/river order/flow/corridor/landmass/flood/slope/resources) is a
    // local of this function and dies inside it -- most of them straight
    // after this pass, below. Answering "why here?" for
    // an arbitrary cell later would mean retaining all of them -- hundreds
    // of MB at 2048x2048, straight back into what
    // `MEMORY_OPTIMIZATION_SCOPE.md` spent real measurement getting out of.
    // A settlement list is ~40 entries, so explaining all of them costs
    // nothing and covers the question actually being asked.
    let explanations: Vec<SettlementExplanation> = settlements
        .iter()
        .map(|s| {
            let (x, y) = (s.placement.x, s.placement.y);
            let i = y * gw + x;
            SettlementExplanation {
                suit: crate::explain_settlement_suitability(
                    &soil,
                    &water_access,
                    &carrying_cap,
                    &ws.field,
                    &soil_slope,
                    gw,
                    gh,
                    sea_level,
                    Some(&ctx),
                    x,
                    y,
                ),
                elevation: ws.field[i],
                // `build_coast_sdf` is negative offshore / positive inland,
                // negated here so the panel reads "cells to water" the way a
                // reader expects. It is NOT the coastal term's input any
                // more -- `coast_reach` below is (Ruling N) -- and the two
                // legitimately disagree beside a lake.
                coast_dist_cells: -coast_sdf[i],
                coast_reach: coast_reach[i],
                river_order: river_order[i],
                river_reach: river_reach[i],
                flow: ws.flow_discharge[i],
                travel_cost: cost[i],
                biome: biome[i],
            }
        })
        .collect();

    // Territory (`DECISIONS.md` §7b): reuses the same real terrain
    // travel-cost field the road network above already computed --
    // capitals only (villages/non-capital settlements don't project
    // territory, `assign_territory`'s own `if !capital continue`), so
    // whether villages were added above doesn't change this at all.
    // Owner Ruling GO (`civ.border_friction`): above 0 the sweep runs over a
    // terrain friction built from that cost (which stays as it is: the roads
    // above already read it) and its seams snap to ridges, canyons and rivers.
    // At 0 it is `assign_territory` after the drop, exactly as before. Above 0
    // it runs before the drop below because it reads the river, biome
    // and corridor rasters.
    mark("civ: territory");
    let terrain_territory = (opts.border_friction > 0.0).then(|| {
        let t = crate::border_terrain::BorderTerrain {
            field: &ws.field,
            river_order: &river_order,
            biome: &biome,
            corridors: &corridors,
            flow: &ws.flow_discharge,
            flow_thresh,
            gw,
            gh,
            sea: sea_level,
            world,
        };
        let territory = crate::border_terrain::assign_territory_terrain(&settlements, &cost, &t, opts.border_friction);
        // Owner Ruling HR: the provinces grow over the same friction and snap
        // to the same walls, so they are built here, while the rasters live.
        let provinces = crate::border_terrain::provinces_terrain(&settlements, &territory, &cost, &t, opts.border_friction);
        (territory, provinces)
    });
    // Every raster below was read for the last time by the explanations
    // above and the territory -- the suitability inputs, the six-field-lighter
    // `resources`, the deferred `coast_sdf` and the river grids. Released before
    // the provinces, continents and sea routes rather than at function exit
    // (`MEMORY_OPTIMIZATION_SCOPE.md`, 2026-09-27). Ruling GO moved this below
    // the territory sweep, which reads the river, biome and corridor
    // rasters; at strength 0 the sweep runs after the drop as it always did, so
    // only a strength-above-0 world's peak grows.
    drop((soil, soil_slope, raw_slope, corridors, coast_sdf, coast_reach, flood, river_reach, river_order, suit, resources, confluence));
    let (territory, terrain_provinces) = match terrain_territory {
        Some((t, p)) => (t, Some(p)),
        None => (crate::assign_territory(&settlements, &cost, gw, gh, world), None),
    };
    // Provinces (`_civGenerateProvinces`, PHASE2_SCOPE.md) over
    // `assign_territory`'s output above, the same per-cell shape (`Vec<i32>`
    // faction id, 0 = unowned) as the reference's `civTerritory`, which its
    // `_civAutoPolity` (v2.10 20665) and the paint tool write. Paint is not
    // in this grid yet: the caller merges it afterwards, and rebuilds the
    // provinces over the merged grid when there is any
    // (`civ_rebase_territory_paint`), so a province never crosses a painted
    // border and a world with no paint keeps exactly these. Above strength 0
    // (Ruling HR) they were grown with the territory above.
    mark("civ: provinces");
    let (provinces, province_list) =
        terrain_provinces.unwrap_or_else(|| crate::civ_generate_provinces(&settlements, &territory, gw, gh));
    // Addressable landmasses (`MARKDOWN_VAULT_SCOPE.md` milestone 0). Free:
    // `landmass` above is already the golden-verified flood fill, and this
    // only keeps its component bookkeeping instead of dropping it. After
    // `territory` because the naming culture comes from whichever faction
    // holds the most of each landmass.
    //
    // `CONTINENT_MIN_CELLS` is a floor on what gets *listed*, not a claim
    // about what a continent is: a two-cell rock is not something a user
    // wants a note attached to, and an archipelago world legitimately has no
    // large landmass at all and correctly reports none.
    mark("civ: continents, ports, sea routes");
    let continents = crate::civ_continents_with_cultures(
        &landmass, gw, gh, CONTINENT_MIN_CELLS, Some(&territory), faction_cultures);

    // Sea routes (milestone 13): reference calls `_civMstRoutes(ports,true)`
    // unconditionally whenever >=2 port-tagged settlements exist, over the
    // SAME `settlements` list `ways` was just built from (villages included,
    // if enabled -- `civ_sea_routes` itself gates on `.coastal`, and a
    // village's own `coastal: false` above means villages never qualify as
    // ports here, matching the reference's own hamlet-tier village shape).
    let mut ports: Vec<crate::NamedSettlement> =
        settlements.iter().filter(|s| s.placement.coastal).cloned().collect();
    // Ruling JZ (`civ.river_ports`, owner 2026-12-12): a town on a navigable river
    // whose mouth lies within `RIVER_PORT_MOUTH_KM` along it is one more port,
    // standing at the mouth, so its lane starts where the map's river meets the sea
    // and the river stroke is the leg (`cartalith_civ::river_port`). A term in the
    // port rule, not a second router: the lanes are `civ_sea_routes_lanes`' own.
    // Villages and hamlets stay out, as they do of the coastal ports (their
    // `coastal` is always false). Needs the map's channel network; a world without
    // one (a loaded save) gains none. Appended after the coastal ports, so the
    // MST's first port and its tie-breaks among those are unchanged.
    let mut river_mouths: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
    if opts.river_ports {
        if let Some(net) = map_river_net(ws) {
            let reach = crate::urban_adapter::um_site_kind_radius_cells(gw, map_width_km);
            let cell_km = map_width_km / gw as f64;
            for s in settlements.iter().filter(|s| {
                !s.placement.coastal
                    && !matches!(s.placement.kind, crate::SettlementKind::Village | crate::SettlementKind::Hamlet)
            }) {
                if let Some((mouth, _)) = crate::river_port::river_port_mouth(
                    s.placement.x, s.placement.y, net.order, net.recv, &wb.classification, gw, gh, world, cell_km, reach,
                    crate::river_port::RIVER_PORT_MOUTH_KM,
                ) {
                    let mut p = s.clone();
                    p.placement.x = mouth % gw;
                    p.placement.y = mouth / gw;
                    river_mouths.insert((p.placement.x, p.placement.y));
                    ports.push(p);
                }
            }
        }
    }
    // Findings F16 and F39 (`civ.sea_lanes`): lanes call at ports,
    // stop running side by side and share trunks. Off: `civ_sea_routes`' own lanes, by control flow.
    let mut sea_routes = crate::civ_sea_routes_lanes(
        &ports, &ws.field, &wb.classification, gw, gh, world, map_width_km,
        Some(ocean_wind.0), Some(ocean_wind.1), opts.sea_lanes,
    );
    // Ruling JZ: a lane ends at its port's cell corner, `(x, y)` exactly, which the
    // shell moves onto a settlement's marker (`map_overlay.gd::_attach_route_ends`).
    // A mouth is no settlement, so its end is put at the mouth cell's centre, where
    // the map's river polyline ends (`trace_river_polylines`' `(col + 0.5, row + 0.5)`),
    // so lane and river meet at every zoom rather than half a cell apart.
    if !river_mouths.is_empty() {
        for r in sea_routes.iter_mut() {
            let n = r.pts.len();
            for e in [0, n.saturating_sub(1)] {
                let Some(q) = r.pts.get_mut(e) else { continue };
                if q.0.fract() == 0.0 && q.1.fract() == 0.0 && river_mouths.contains(&(q.0 as usize, q.1 as usize)) {
                    *q = (q.0 + 0.5, q.1 + 0.5);
                }
            }
        }
    }

    // `TIMELINE_SCOPE.md` milestone 1: stamp every settlement/way with a
    // real `tid` right here -- the "placement/road-generation time" this
    // port chose over the reference's lazy first-touch (see `cartalith_civ::
    // timeline`'s module doc). Every entry above was freshly constructed
    // with `tid: 0` (the crate's own unassigned sentinel), so a simple
    // counter starting at 1 assigns every one of them in one pass; nothing
    // here can already carry a nonzero tid, but `civ_assign_tid` is
    // idempotent regardless.
    // `kept_next_tid` is 1 on the auto-populate path (nothing has an id yet)
    // and the live counter on the SG-02 keep path, where every settlement
    // already carries one and only the freshly rebuilt `ways` that match no
    // way of the network they replace need new ones (see just below).
    let mut next_tid = kept_next_tid;
    for s in settlements.iter_mut() {
        s.tid = crate::timeline::civ_assign_tid(s.tid, &mut next_tid);
    }
    // Before the counter runs: a rebuilt way that matches one of the network
    // it replaces takes that way's tid back, so only genuinely new ways draw
    // a fresh one (`timeline::civ_inherit_way_tids`, 2026-09-28). Without
    // this, every recompute re-issued every way's tid and the timeline showed
    // the whole network removed and re-added. A no-op on the auto-populate
    // path, whose `kept_way_tids` is empty -- its settlements are new, so no
    // way between them can be an old one.
    crate::timeline::civ_inherit_way_tids(&mut ways, &settlements, &kept_way_tids);
    for w in ways.iter_mut() {
        w.tid = crate::timeline::civ_assign_tid(w.tid, &mut next_tid);
    }
    // Positional village flags become `tid`s here, the moment `tid`s exist
    // and the moment the positions stop being trustworthy. Empty on the keep
    // path, where `kept_village_tids` is already the answer.
    let village_tids: std::collections::HashSet<u64> = if keeping {
        let mut v = kept_village_tids;
        // F24: the villages this call seeded (positions are still valid: the recovery pass does not run on the keep path).
        v.extend(settlements.iter().zip(is_village.iter()).filter(|(_, f)| **f).map(|(s, _)| s.tid));
        v
    } else {
        settlements
            .iter()
            .zip(is_village.iter())
            .filter(|(_, v)| **v)
            .map(|(s, _)| s.tid)
            .collect()
    };

    // `TIMELINE_SCOPE.md` milestone 5: `currentAgrarianDensity()`'s per-cell output,
    // computed here (not in `timeline_bridge.rs`) because `carrying_cap`/`water_access`/
    // `biome` are already-live locals of THIS function -- exactly the reasoning
    // `water_bodies` above already documents for its own retention past this point.
    mark("civ: agrarian density, place extras, assembly");
    let dens = crate::timeline::civ_current_agrarian_density(
        &carrying_cap, &water_access, Some(&biome), &ws.rainfall, &ws.field, sea_level,
    );

    // `TIMELINE_SCOPE.md` §1 Cluster D: the reference's own `generate()` wrapper clears
    // `civTerritory`/`civTimeline`/`civYear` back to empty on every fresh procedural
    // generation -- this is that same reset, for the one function that (re)builds `CivData`
    // from scratch. A loaded save never reaches this function at all (`self.civ` is only
    // ever set here, never restored from `SaveData` -- this struct's own top-of-file doc
    // comment), so there is no case where a real recorded timeline needs preserving across
    // this call.
    //
    // On the SG-02 keep path there *is* such a case, and it is handled one
    // level up rather than here: `recompute_civilisation` moves the previous
    // `timeline`/`year`/`faction_roster`/`place_extras` onto the struct this
    // builds. They are boundary state with no terrain input at all, so the
    // reset below would be a pure loss there — see that method's own doc.
    // Ruling FO item 1: the founding years, stamped here because this is where every settlement of a
    // fresh generation gets its `tid` (above). The keep paths discard this table for the old one
    // (`recompute_civilisation`), so a kept place keeps the year it was given, or none.
    let place_extras = faction_roster::generation_place_extras(&settlements, opts.founding_year);
    // `civ.base_ag_tech`: the technology level every faction row starts at (default 1 = the reference's own,
    // so this is `seeded(n)` exactly for a default world).
    let faction_roster = faction_roster::FactionRoster::seeded_with_tech(opts.factions.max(0) as usize, opts.base_ag_tech);
    // FX-08a: what this placement made, for a later regenerate to tell the user's edits by. A keep pass placed
    // nothing; `civ_merge` hands it the record of the placement it kept.
    let places = if keeping {
        Default::default()
    } else {
        regen_keep::PlaceRecord { network: Some(regen_keep::Network::of(&ways, &sea_routes, &settlements)), ..regen_keep::PlaceRecord::of(&settlements, &faction_roster) }
    };
    CivData {
        rock_column,
        places,
        provinces_follow_terrain: opts.border_friction > 0.0,
        settlements,
        ways,
        // The raw topology, kept rather than dropped with `topology` at the
        // end of this function -- see `CivData::road_edges`. Taken after the
        // `net_idx` remap and the recovery remap above, so the endpoints
        // index into `settlements`.
        road_edges: topology.edges,
        sea_routes,
        territory,
        provinces,
        province_list,
        continents,
        trade_balances,
        explanations,
        water_bodies: wb.classification,
        next_tid,
        timeline: Vec::new(),
        year: 0,
        dens,
        // Same Cluster-D reset the timeline gets: a fresh generation is a
        // fresh roster. `civ.factions` is what `assign_factions` was just run
        // with, so the roster and the settlements agree on which ids exist at
        // the moment this struct is built. (`CIV_FACTION_COUNT` until the civ
        // `PARAMS` group made the count a dial; that constant is now only the
        // default's origin, kept where it is documented.)
        faction_roster,
        religions: Default::default(),
        place_extras,
        village_tids,
        // Milestone 1's belief layer is not built here -- see `CivData::belief`.
        belief: Vec::new(),
        belief_seed_key: Vec::new(),
        territory_year: None,
        names_tracked: true,
    }
}

/// `over` layered on `base`, field by field -- `base` wins wherever it has a
/// value, because `base` is the user's own per-stage override and `auto_stage`
/// fills gaps rather than overruling a hand-set field.
pub fn jp_merge_stage_override(
    base: crate::JpStageOverride,
    over: crate::JpStageOverride,
) -> crate::JpStageOverride {
    crate::JpStageOverride {
        transport: base.transport.or(over.transport),
        mount_animal: base.mount_animal.or(over.mount_animal),
        vessel: base.vessel.or(over.vessel),
        hours: base.hours.or(over.hours),
        pace: base.pace.or(over.pace),
        season: base.season.or(over.season),
        supply_days: base.supply_days.or(over.supply_days),
        carry_food: base.carry_food.or(over.carry_food),
        grazing: base.grazing.or(over.grazing),
        foraging: base.foraging.or(over.foraging),
        desert_water: base.desert_water.or(over.desert_water),
        weather_override: base.weather_override.or(over.weather_override),
        seasonal_closures: base.seasonal_closures.or(over.seasonal_closures),
        route_cond: base.route_cond.or(over.route_cond),
        infra: base.infra.or(over.infra),
        group_size: base.group_size.or(over.group_size),
        cargo_kg: base.cargo_kg.or(over.cargo_kg),
        donkey: base.donkey.or(over.donkey),
        mule: base.mule.or(over.mule),
        camel: base.camel.or(over.camel),
        horse: base.horse.or(over.horse),
        carts: base.carts.or(over.carts),
        wagons: base.wagons.or(over.wagons),
        sleds: base.sleds.or(over.sleds),
        travois: base.travois.or(over.travois),
    }
}

/// The recovery step's founding rule as `run_collapse_simulation_with` takes it (owner finding F27): per
/// step, `cartalith_civ::junction::civ_junction_settlements` over the carried-forward ways on a stream of
/// the step's year, each hamlet given a fresh tid from `next_tid` and logged with that year into `log`.
/// Shared by the `#[func]` and its tests so the tests drive the shipped wiring, not a copy of it.
pub fn junction_step_hook<'a>(
    jw: &'a crate::junction::JunctionWorld<'a>,
    step_scale: f64,
    next_tid: &'a mut u64,
    log: &'a mut Vec<(crate::NamedSettlement, i64)>,
) -> impl FnMut(i64, &[crate::NamedSettlement], &[crate::Way]) -> Vec<crate::NamedSettlement> + 'a {
    move |year, standing, ways| {
        let mut rng = cartalith_rng::Mulberry32::new(crate::junction::JUNCTION_STREAM_SEED ^ (year as u32).wrapping_mul(2_654_435_761));
        crate::junction::civ_junction_settlements(ways, standing, jw, step_scale, &mut rng)
            .into_iter()
            .map(|v| {
                let mut h = junction_hamlet(v);
                h.tid = crate::timeline::civ_assign_tid(0, next_tid);
                log.push((h.clone(), year));
                h
            })
            .collect()
    }
}

/// Owner finding F27 / Ruling FO item 1: puts the hamlets a recovery run founded into the live list, each
/// stamped (with `stamp`, `civ.founding_year`) as founded in its step's year and flagged a village (`village_tids`), as
/// generation flags them. Returns how many joined (the
/// shell repaints; village-flagged, no derived layer goes stale). A tid already live is skipped, so a
/// repeat can never double a place. Must never be called for a run that did not happen; with no hamlets
/// it changes nothing at all.
pub fn adopt_junction_hamlets(civ: &mut CivData, founded: Vec<(crate::NamedSettlement, i64)>, stamp: bool) -> usize {
    let mut n = 0;
    for (h, year) in founded {
        if civ.settlements.iter().any(|s| s.tid == h.tid) {
            continue;
        }
        if stamp {
            civ.place_extras.stamp_founded(h.tid, year);
        }
        civ.village_tids.insert(h.tid); // flagged as generation flags them: not a road-network node (`CivData::village_tids`)
        civ.settlements.push(h);
        n += 1;
    }
    n
}

/// Whether a timeline run founds junction hamlets: `civ.junction_settlements` on **and** recovery mode (collapse
/// never founds). The `#[func]`'s only gate, lifted out so a test can hold it (owner finding F27).
pub fn junction_founding_on(switch: bool, mode: crate::timeline::SimulateMode) -> bool {
    switch && mode == crate::timeline::SimulateMode::Recovery
}

/// A founded junction hamlet as a settlement: a village's shape (`pop` 0, no suitability, hamlet tier),
/// so the map and every consumer treat it as the villages are treated.
pub(crate) fn junction_hamlet(v: crate::VillageSettlement) -> crate::NamedSettlement {
    crate::NamedSettlement {
        tid: 0,
        placement: crate::SettlementPlacement {
            x: v.x,
            y: v.y,
            suit: 0.0,
            faction: v.faction,
            capital: false,
            kind: crate::SettlementKind::Hamlet,
            coastal: false,
        },
        name: v.name,
        pop: 0,
    }
}

/// §14/§8/§12's route-corridor and resource-potential fields, plus the
/// lithology classification `resources` is itself derived from.
/// `compute_civilisation` (above) already derives all three from `ws`/`civ`,
/// but does not retain any past its own return — only `CivData::
/// water_bodies` survives onto the struct this pass can otherwise reuse.
/// This is a repeat of that function's own composition (same inputs, same
/// call order, `scarcity`/`scarcity_legacy` pinned to its literal
/// `true, false` production default), not a new one — see
/// `compute_civilisation`'s body for the calls this mirrors.
///
/// **`lithology` used to be computed here and dropped** — `landmark.rs`
/// named this exact function as the reason `rock_formation` stayed
/// unbuildable ("`build_lithology` runs on every `landmark_run()` call but
/// is discarded after deriving resource potentials rather than reaching this
/// pass"). It is retained now; `volcanism`/`resistance` need no such
/// retention since they are plain `WorldState` fields the caller already
/// holds — see `WorldGen::landmark_run_inner` for where those two are set.
///
/// Not cheap: an extra lithology + biome + resource-potential + slope +
/// corridor pass. `landmark_run()` is already a synchronous, user-
/// triggered, seconds-scale call by design (matching
/// `recompute_civilisation`'s own budget, `civilization_workspace.gd:1154`'s
/// busy-state pattern on the caller's side) — this is within that same cost
/// class, not a new one.
pub fn landmark_geology_inputs(
    ws: &cartalith_engine::WorldState,
    civ: &CivData,
    gw: usize,
    gh: usize,
    world: bool,
    sea_level: f64,
    (map_width_km, peak_m): (f64, f64),
) -> (crate::ResourcePotentials, Vec<f32>, Vec<u8>) {
    let lithology = civ.lithology(ws, sea_level, peak_m);
    let biome = crate::build_biome_raster(&civ.water_bodies, &ws.temperature, &ws.rainfall);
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
        sea_level,
        Some(&ws.volcanic_field),
        true,
        false, world,
    );
    let raw_slope = crate::build_raw_slope_field(&ws.field, gw, gh, world);
    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
    let corridors = crate::build_route_corridors(
        &ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea_level, world, flow_thresh,
    );
    (resources, corridors, lithology)
}

/// `RESOURCE_KEYS`' own declaration order (`cartalith-civ/src/lib.rs`),
/// zipped against [`crate::ResourcePotentials`]' own field order --
/// the shape `LandmarkInputs::resources` wants, built once per
/// `landmark_run()` call rather than duplicated at every call site.
pub fn landmark_resource_pairs(rp: &crate::ResourcePotentials) -> Vec<(&str, &[f32])> {
    vec![
        ("copper", rp.copper.as_slice()),
        ("tin", rp.tin.as_slice()),
        ("iron", rp.iron.as_slice()),
        ("gold", rp.gold.as_slice()),
        ("salt", rp.salt.as_slice()),
        ("timber", rp.timber.as_slice()),
        ("lead", rp.lead.as_slice()),
        ("silver", rp.silver.as_slice()),
        ("clay", rp.clay.as_slice()),
        ("buildstone", rp.buildstone.as_slice()),
        ("flint", rp.flint.as_slice()),
        ("obsidian", rp.obsidian.as_slice()),
        ("gems", rp.gems.as_slice()),
        ("sulfur", rp.sulfur.as_slice()),
        ("alum", rp.alum.as_slice()),
    ]
}

/// `landmark_headroom()`'s own approximate packing estimate —
/// `LANDMARK_UI_DESIGN.md` §4.4's "room for about N at this spacing", not a
/// promise (the word "about" is doing real work there and here). Land area
/// (`field > sea_level` cells times this world's own square cell area,
/// `map_width_km / gw` a side) divided by a circle-packing area per
/// landmark at [`crate::landmark::LandmarkSettings::radius_km`]'s
/// own crowding-adjusted mean class radius. Zero before a generated world
/// of the right size exists.
pub fn landmark_room_estimate(
    ws: &cartalith_engine::WorldState,
    gw: i32,
    gh: i32,
    map_width_km: f64,
    sea_level: f64,
    settings: &crate::landmark::LandmarkSettings,
) -> i64 {
    if gw <= 0 || gh <= 0 {
        return 0;
    }
    let n = (gw as usize) * (gh as usize);
    if ws.field.len() != n {
        return 0;
    }
    let sea = sea_level as f32;
    let land_cells = ws.field.iter().filter(|&&h| h > sea).count();
    if land_cells == 0 {
        return 0;
    }
    let cell_km = map_width_km / gw as f64;
    let land_area_km2 = land_cells as f64 * cell_km * cell_km;
    // **Per class, capped by what was actually asked for** — NOT the mean of
    // the four radii, which is what this computed until it was measured on a
    // real world and read `room for about 18` where the pass then placed
    // **214**. An order of magnitude out, on the one line whose job is to make
    // the cap-versus-placed distinction believable before the user runs
    // anything.
    //
    // The mean is the wrong statistic for a specific and instructive reason.
    // The four radii span 200 / 34 / 10 / 6 km, and there is exactly **one**
    // Continental type against 23 Local ones. Averaging gives 62.5 km, so
    // every landmark is charged pi*62.5^2 = 12 272 km^2 of ground — the
    // footprint of a class that can contribute at most a handful — while a
    // Local one really occupies pi*10^2 = 314 km^2 and fits forty times over.
    // A single rare class was setting the price for all four.
    //
    // So: sum each class's own capacity, and cap each by the caps the user
    // actually set for the types in that class. Both halves matter. Without
    // the packing term the line would just echo `caps total` and say nothing;
    // without the cap term it would promise room for 1 300 Local landmarks
    // when only 23 types exist to fill it.
    //
    // `radius_km()` already folds `crowding` in, so dragging that dial moves
    // this number, which is the whole point of showing them on the same line.
    //
    // Still an estimate, and the panel still says "about": real terrain is not
    // a disc-packing problem, most of these types need a channel or a coast or
    // an ore body, and `cross_type_competition` makes the classes share ground
    // rather than tile it independently. It is a ceiling on a ceiling. What it
    // must not be is off by 12x.
    use std::collections::BTreeMap;
    let mut cap_by_class: BTreeMap<usize, u32> = BTreeMap::new();
    for k in crate::landmark::kinds() {
        if !k.buildable || !settings.is_armed(k.key) {
            continue;
        }
        *cap_by_class.entry(k.class.index()).or_insert(0) += settings.cap(k.key);
    }
    let mut room: f64 = 0.0;
    for c in crate::landmark::LandmarkClass::all() {
        let asked = *cap_by_class.get(&c.index()).unwrap_or(&0) as f64;
        if asked <= 0.0 {
            continue;
        }
        let r = settings.radius_km(c);
        if r <= 0.0 {
            // No separation for this class: the caps are the only limit.
            room += asked;
            continue;
        }
        let fits = land_area_km2 / (std::f64::consts::PI * r * r);
        room += asked.min(fits);
    }
    room.floor().max(0.0) as i64
}

/// Hand-built layers for the tests of this crate and of the crates above it, which cannot see a `#[cfg(test)]` item of this one.
/// Not for the app: no civilisation it shows may come from here.
#[doc(hidden)]
pub mod fixtures;
#[cfg(test)]
mod tests;
pub mod mil_world;
#[cfg(test)]
mod crater_keep_out_tests;
#[cfg(test)]
mod pass_tests;
