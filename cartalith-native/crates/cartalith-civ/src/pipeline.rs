//! **The civilisation layer as the app holds it**: [`CivData`], what one generation of settlements, roads, borders and
//! factions made and the user has edited since, with the methods that read and change it on its own.
//!
//! Beside it stands what a rebuild of the layer takes and gives: [`KeptCiv`] (what is held fixed), [`CivRebuild`] (which part is
//! made again) and [`CivRebuilt`] (what came of it). The state only: the pass that fills it is still
//! `cartalith-godot`'s `compute_civilisation_with`, and so are the functions that need the Territory tool.
//!
//! **Must never** name a type of the shell's, and never decide when the layer is rebuilt: that is the caller's.

use crate::religion_library::{custom_religion_key, ReligionDef, ReligionError};
use crate::religion_profile::AxisOverrides;
use crate::{faction_roster, regen_keep};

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

/// Hand-built layers for the tests of this crate and of the crates above it, which cannot see a `#[cfg(test)]` item of this one.
/// Not for the app: no civilisation it shows may come from here.
#[doc(hidden)]
pub mod fixtures;
#[cfg(test)]
mod tests;
