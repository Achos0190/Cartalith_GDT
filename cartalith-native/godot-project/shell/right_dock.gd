extends Node
class_name RightDock

## Controller for the right dock's content (`DCC_SHELL_SPEC.md` §6):
## "contents follow the selection, not the workspace." One instance, wired
## from `app.gd`, owns `app.right_dock_body` and swaps what's in it whenever
## the viewport's selection changes -- independent of which domain rail
## button is active. §3 also says a domain switch "swaps both docks"; that
## is honoured only in the weak sense that nothing here contradicts it (no
## domain-specific default view exists to switch to besides Sample), because
## §6 -- named as this file's own specification -- is unambiguous that the
## dock tracks selection, not the rail.
##
## Ported from `main.gd`'s old Sample panel (`_refresh_sample_panel`, lines
## ~1567-1600 as last read) and its `_build_causal_chain_text` (the
## "WHY HERE?" explanation, ~1508-1551). Everything else in this file is new:
## the old Sample panel only ever had cursor position and settlement hover to
## show.
##
## **That causal chain is no longer a block of prose here.** It was re-hosted
## unchanged under this dock, then on 2026-09-05 the approved
## `design/proposed-2026-09-05/SettlementExtras.dc.html` turned it into WHY
## HERE's ranked bars -- `_build_settlement_why()`, over the same
## `explain_settlement()` terms and the same 0.005 threshold. The `main.gd`
## function it was ported from is gone with the prose; what the bars cannot
## draw (the score, the four terrain readings, and the sentence an *opened*
## project gets instead of a decomposition) is stated under them.
##
## **The per-cell field sampler this file used to say did not exist now
## does** (`sample_bridge.rs`, `bridge.sample_cell()`), so §6's Sample
## context is fully live -- see `SAMPLE_FIELDS` below for what each row
## reads and, in one case, for a correction to what the old comment claimed
## the ceiling was.

const CTX_SAMPLE := "sample"  ## Context id: the cursor-sample readout, the dock's default (`_context` starts here).
const CTX_SETTLEMENT := "settlement"  ## Context id: a selected settlement (`_settlement_data`, `_settlement_index`).
const CTX_ROUTE := "route"  ## Context id: a selected route (`_route_entry`).
const CTX_RIVER := "river"  ## Context id: a picked river (`_river`).
## Ruling AL: a generated landmark clicked on the map (`on_landmark_selected`).
const CTX_LANDMARK := "landmark"
## A drawn icon glyph clicked on the map (`on_icon_selected`, 2026-09-27) -- the
## owner's "POI markers aren't clickable for more information in the right pane".
const CTX_ICON := "icon"
## Edit-from-context (Ruling EO / EQ item 2): a hand-placed map label picked on the map (a click, or a tap with its
## chips). A selection kind like the landmark and the icon, so its bound vault note shows in the Context panel's
## Note tab (`context_note.gd::BINDABLE`). Its id is the label's index in the engine's store (`label_get`).
const CTX_LABEL := "label"
## Ruling EW item 4 (CL-11): a user-placed point of interest picked on the map. A selection kind like the label and the
## icon, so its bound vault note shows in the Note tab (`context_note.gd::BINDABLE`). Its id is its index in `poi_list()`.
const CTX_POI := "poi"
## `STORY_PLANNING_SCOPE.md` SP-4: a drawn conflict, selected from CIVIL ▸
## Military ▸ Conflicts or just committed by the Conflict tool. A selection,
## so a context -- the tool itself appends nothing here.
const CTX_CONFLICT := "conflict"
const CTX_FACTION := "faction"  ## Context id: a selected faction (`_faction_id`).
## PC-4 follow-up (2026-11-08, the owner's "Culture selection is unreachable from the GUI"): a selected
## culture, drawn by `_build_culture()` from the Faith module's own culture card. Its id is the culture's
## index in `bridge.get_cultures()` (`_culture_id`), the handle `context_modules.gd::build_faith` reads.
const CTX_CULTURE := "culture"
const CTX_MEASURE := "measure"  ## Context id: a measurement reading (`_measure_result`).
const CTX_REGION := "region"  ## Context id: a selected region (`_region_result`) or Wildlife ecoregion (`_wildlife_region`).
## `CTX_SCULPT` and `CTX_JOURNEY` were here. They are now `TOOL_STAMPS` and
## `TOOL_JOURNEY`, appended section ids -- see those constants for the
## measurements that caught each of them replacing a selected settlement. Do
## not re-add either as a context: a `CTX_` name, a `CTX_TITLES` row and a
## `_dispatch()` arm are the three things that made the dock replace the
## selection, and the ruling rejects all three.
## The Wildlife debug view's roster popup -- the reference's own
## `#wildInfo` panel (`showWildInfo`, HTML 8259), re-hosted here rather than
## rebuilt as a floating panel: §6 already says this dock's contents follow
## the selection, and a clicked ecoregion is a selection.
const CTX_WILDLIFE := "wildlife"
## `GUI_GAP_REGISTER.md` **ED-02** -- the history ledger. A right-dock context
## and not a window, following `DCC_SHELL_SPEC.md` §7.1 proposal 3: it is
## selection-adjacent (a row IS a selection) and this dock is already the
## context-driven surface.
const CTX_HISTORY := "history"

## `05-right-dock-and-bars.md` §1.8-§1.14, GUI replacement stage 5. **Seven**
## sections from `rdMode4()`'s own fall-through table (§1.2b): `tool` is
## `sculpt`/`freehand` -> stamps (rule 1, `TOOL_STAMPS`, converted from a
## context on 2026-09-03 -- see its own doc), `tool === 'biome'` -> paint,
## `tool` is `label`/`icon` -> anno, `tool === 'territory'`
## -> terr, `domain==='CARTO' && tool==='inspect'` -> stops, `tool` is
## `way`/`route` with a non-empty draft -> way (rule 7, `TOOL_WAY`), and the
## planner results -> plan (rule 8, `TOOL_JOURNEY`, converted from a context
## on 2026-09-04 -- see its own doc). All seven
## read live engine state fresh on every rebuild, the same "no private draft"
## shape the Stamp stack already used -- there is nothing here for a second
## editor to disagree with.
##
## **Rule 5 (`place`) is deliberately absent, and that is the ruling rather
## than an omission.** Its panel (§1.11 `rdPlace`) *is* the settlement
## inspector, and this dock already draws it -- as `CTX_SETTLEMENT`, driven by
## the selection, which is the half of rule 5 that reads `cv.sel >= 0`
## (`civilization_workspace.gd::_settlement_click` pins it for a fresh drop
## too). Its other half, `tool === 'settlement'`, would draw that same
## inspector for whatever is selected, so under *"selection wins"* it asks for
## nothing this dock is not already doing; and the Settlement tool's own four
## inputs (class, faction, name, snap-to-water) are in the options bar, where
## §2 puts them. Duplicating them here would be the "two pickers over one
## concept" shape `_append_layers()` records this shell having had to undo
## three times.
##
## **Rule 8 (`plan`) was the last arm that still replaced**, and the owner
## extended the ruling to it on 2026-09-04 (`LARGE_ITEM_RULINGS.md`: *"it
## becomes an appended section like every other"*). It is now `TOOL_JOURNEY`;
## see that constant, and `show_journey()`.
##
## **These are `TOOL_*`, not `CTX_*`, and that is the owner's 2026-09-03
## ruling rather than a naming preference** (`LARGE_ITEM_RULINGS.md`,
## verbatim): *"Selection wins; the tool appends a section."* They shipped as
## four `CTX_` constants with four `CTX_TITLES` rows and four `_dispatch()`
## arms, which made arming a tool **replace** whatever the dock was showing --
## measured in a booted app on 2026-09-03, selecting a settlement and then
## arming Territory: `title=Territory`, `settlement name SURVIVED=false`. That
## is the exact naive merge the ruling rejects in its own reasoning ("the dock
## flips away from a selected settlement the moment a tool arms"). They are now
## section ids, appended by `_append_tool()` **after** `_dispatch()` draws the
## selection -- `_append_layers()`'s shape, which was already the worked example
## of this ruling and is one section lower down.
##
## Do not give any of these a `CTX_` name, a `CTX_TITLES` row or a `_dispatch()`
## arm again: each of those three is what made the dock replace the selection.
##
## **They are not stored, either.** Which one is drawn is derived from
## `app.armed_tool` (plus the domain, for Stops) on every rebuild -- that IS
## `rdMode4()`'s own fall-through table, quoted above, so a remembered copy of
## it would be a second answer to a question the shell already answers. The
## `show_*` calls below carry the per-tool *data* these sections cannot
## otherwise see (`_paint_ctx_layer`, `_paint_on_pick`, `_terr_faction`) and
## nothing else. Measured reason, not taste: while it was stored, arming a
## different WORLD tool left the Paint section behind, because the only caller
## of `leave_paint_context()` is a *domain* switch -- `_rightdock5_probe.gd`
## had recorded that as expected behaviour when it was a whole-dock takeover,
## and appending would have turned it into a stale panel sitting under a live
## selection until the user changed domain. `_tool_section()` is the derivation.
##
## **One tool id genuinely differs from the design file's own markup**:
## `PaintTarget` (`paint_bridge.rs`) is `Biome`/`Terrain`/`Splat`, and this
## shell's own armed-tool id is `"paint"`, not `"biome"` -- `world_workspace
## .gd` registers `register_tool_click_handler("paint", ...)`. The constant
## below is named for what this port actually calls it.
const TOOL_PAINT := "paint"
## `rdStops` (§1.9). Triggered when the CARTO domain is active with no more
## specific tool armed -- see `show_stops()`'s own doc for the two call
## sites this needs (a domain switch fires no `tool_armed` of its own).
const TOOL_STOPS := "stops"
## `rdAnno` (§1.10) -- Label and Icon share one section, exactly as they
## share one entry in the design's own right-dock title table.
const TOOL_ANNO := "anno"
## Ruling FD (`PIN_PALETTE_SCOPE.md` PP-3): the pin palette, shown while CARTO's Pins tool (`poi`) is armed. Drawn by
## `cartography_workspace.gd::build_pin_palette`, never here (this file only hosts it).
const TOOL_PINS := "pins"
## `rdTerr` (§1.12). Named `TOOL_TERR` (not `TOOL_TERRITORY`) to match the
## design doc's own short id and the grep this stage's own brief was
## written against.
const TOOL_TERR := "territory"
## `rdStamps` -- **`rdMode4()`'s rule 1, and the last place in this dock where
## the owner's 2026-09-03 ruling was not yet applied.**
##
## The Stamp stack shipped as `CTX_SCULPT`: a context constant, a `CTX_TITLES`
## row and a `_dispatch()` arm -- the exact three things the `TOOL_*` block
## above warns never to give a tool again, because each of them is what makes
## arming a tool *replace* whatever the dock was showing. It was measured doing
## precisely that (`_rdappend_probe.gd`, 2026-09-03): with a settlement
## selected, arming Sculpt gave `title=Stamp stack` and the settlement's own
## name gone from the body. Territory's identical defect was found and fixed on
## the same day; this one was rule 1 of the same table and was left standing.
##
## **Derived from two clauses, both gated on WORLD, and the second is
## behaviour preservation rather than a new rule.** The design's own rule 1 is
## `tool is sculpt or freehand -> stamps`, which is the first clause. The
## second -- a draft that still holds stamps -- exists because the old context
## flag survived a disarm and three call sites depended on that:
##
## * `world_workspace.gd::_sculpt_escape()` disarms to Inspect after cancelling
##   a stroke. Under the tool clause alone, Escape would take the Commit and
##   Discard controls away from a draft that is still uncommitted.
## * `menus.gd`'s Edit > Select All in WORLD selects every stamp and
##   re-announces this dock, with whatever tool the user had armed.
## * `_deadwire_probe.gd::_audit_warm_sculpt()` draws two real strokes and then
##   audits the stack's four gated buttons without arming anything.
##
## The WORLD gate is `leave_sculpt_context()`'s own condition read off
## `app.gd::_on_workspace_changed` (`if id != "world"`), not a new opinion --
## the same source `TOOL_PAINT`'s gate came from.
const TOOL_STAMPS := "stamps"
## `rdWay` (§1.14) -- `rdMode4()`'s **rule 7**: `tool` is `way` or `route`
## **and the draft is non-empty**. The last rung of the ladder that had no
## surface anywhere in this shell; §1.14's four rows were never drawn, and the
## draft's own controls (type, Commit, Discard) are in the tool options bar
## (§2), which is where the design puts them and where they stay.
##
## **One section id for two tools, and two titles -- a recorded deviation.**
## `rdMode4()` collapses Way and Route into one mode, which is why §1.3's
## `ROUTE` title is a dead entry the spec itself flags (*"`rdMode4()` returns
## `'way'` for both the Way and Route tools, so `ROUTE` is unreachable"*). This
## port revives it, because the two are genuinely different things here rather
## than the reference's alias: a way is a permanent edge in the network
## (`way_bridge.rs`, committed into `get_roads()`/`get_sea_routes()`), a route
## is a planned traversal over it (`route_bridge.rs`, committed into
## `route_get()`), they carry different options and land in different lists. So
## the section header names whichever tool drew the draft.
##
## **And it says "draft", which §1.3's `WAY` does not.** `_build_route()`
## already titles the *selected* committed route's section `Route`, so under
## the ruling both can now be on screen at once -- a collision that cannot
## happen in the reference, where `rdWay` **replaces** the dock and the two
## are mutually exclusive by construction. Appending is this port's change, so
## the disambiguation is this port's to make; the word is `rdMode4()` rule 7's
## own (`wy().draft.length > 0`), not a new one.
##
## **No domain gate, unlike `TOOL_PAINT` and `TOOL_STAMPS`, and for the same
## kind of reason those two have one**: nothing in the shell clears a Way or
## Route draft on a domain switch (`app.gd`'s `_on_workspace_changed` calls no
## `leave_*` for either, and the draft itself lives in Rust), so gating on CIVIL
## would *remove* a live draft's readout that the old code left alone. Rules 3
## and 4 got no gate for exactly this reason and rule 7 gets none either.
const TOOL_WAY := "way"
## `rdPlan` (§1.13) -- `rdMode4()`'s **rule 8**, and the last arm in this dock
## that still replaced the selection. Converted 2026-09-04 on the owner's own
## extension of the 2026-09-03 ruling (`LARGE_ITEM_RULINGS.md`: *"`rdMode4()`
## (rule 8) is the last built context that replaces the selection; it becomes
## an appended section like every other"*).
##
## It shipped as `CTX_JOURNEY`: a context constant, a `CTX_TITLES` row and a
## `_dispatch()` arm -- the exact three things the `TOOL_*` block above warns
## never to give a tool, because each of them is what makes arming a tool
## *replace* whatever the dock was showing. Those three are readable in the
## conversion's own diff and are not restated here as a measurement.
##
## **It had a fourth, and that one was measured.**
## `journey_planner_view.gd::build_results()` **cleared `right_dock_body`
## itself** before drawing -- redundant while Journey replaced the dock, fatal
## the moment it appended, since the selection `_dispatch()` had just drawn sat
## in that same container. Re-introducing only that teardown under
## `_jp8append_probe.gd` (2026-09-04, mutation run, restored after) turned T1
## red exactly there: `the selected settlement's name SURVIVES arming Journey`
## FAIL, and `settlement@-1 journey@2` -- the settlement section swept out from
## under the appended plan. The teardown is gone; `_rebuild()` was already the
## only clear.
##
## **The condition is this port's own, and deliberately not §1.2b's literal
## text.** Rule 8 reads `domain==='CIVIL' && civCat==='planner' && tool in
## {inspect, pan}` -- a *category* selection in a dock this port does not
## have. This shell arms a real tool for it instead (`journey_planner_view
## .open()` calls `app.arm_tool("journey")`), so the equivalent condition is
## `armed_tool == "journey" && active_domain() == "civilization"`. That is
## `_recompute_visibility()`'s own condition, copied rather than invented: the
## section must draw exactly when the planner's own panels are showing, or the
## dock would carry results for a surface that is not on screen.
##
## **Plus `_journey_view != null`, which is a data clause, not a third rule** --
## the same shape `TOOL_WAY`'s `_way_draft.size() > 0` carries. The delegate is
## what `build_results()` is called on, and `show_journey()` is what supplies
## it; with no delegate there is nothing to draw and the section is absent
## rather than drawing an empty one.
const TOOL_JOURNEY := "journey"

## Noun phrases for `explain_settlement()`'s suitability term keys. Copied
## verbatim from `main.gd`'s own `SUIT_TERM_LABELS` -- wording belongs to the
## UI, not the engine (`ARCHITECTURE.md`), so this is the same wording, not
## a rewrite.
const SUIT_TERM_LABELS := {
	"carrying_capacity": "fertile land",
	"water_access": "fresh water",
	"gentle_slope": "gentle terrain",
	"terrain_form": "terrain form",
	"coastal_access": "coastal access",
	"river": "river access",
	"lake": "lakeside",
	"minerals": "mineral deposits",
	"route_corridor": "natural route corridor",
	"farmland": "farmland",
	"buildable_ground": "buildable ground",
	"flood_risk": "flood risk",
	"islet_penalty": "isolation",
	"water_bonus": "water",
}

## §6's Sample fields, in the spec's own order, each with the `sample_cell()`
## key it reads and the tooltip explaining where that reading comes from.
##
## **All twelve fields that used to read `—` here are live.** The block this
## replaces (`MISSING_SAMPLE_FIELDS`) listed each one with "no per-cell query"
## against a `WorldGen` that exported no field sampler; `sample_bridge.rs` is
## that sampler, and it needed no new retention anywhere to build -- every
## reading is either a raster generation already keeps (`WorldState::field`/
## `temperature`/`rainfall`/`flow_discharge`/`plate_id`/`boundary_mask`/
## `boundary_type`/`stress_field`/`age_field`/`crust_field`/`resistance_field`,
## `CivData::water_bodies`/`territory`) or is derived from those at the one
## queried cell.
##
## **One of the old comments was wrong and is corrected rather than deleted
## quietly.** The Biome row said `explain_settlement()`'s doc comment meant
## "retaining the rasters for arbitrary-cell queries would cost hundreds of
## MB". That doc comment is about the *suitability* rasters (coast SDF, river
## order, travel cost, the weighted terms), which genuinely are computed and
## dropped inside `compute_civilisation`. Biome is not one of them:
## `build_water_bodies`' classification is already retained on `CivData` for
## the Settlement tool's snap-to-water, and `classify_biome(t, m)` is a pure
## two-argument function over two rasters `WorldState` already holds. Nothing
## about the memory budget (`MEMORY_OPTIMIZATION_SCOPE.md`) had to move.
const SAMPLE_FIELDS := [
	{"label": "Slope", "key": "slope_deg",
		"tip": "Real ground angle, from the central-difference gradient of the height field at this cell (O(1), no slope raster). The parenthesised figure is slopeAt*GW, the engine's own resolution-independent unit -- the one build_settlement_suitability and buildCartTerrain threshold against."},
	{"label": "Aspect", "key": "aspect_deg",
		"tip": "Downslope bearing (the direction the ground faces), from the same gradient. New work: the reference's aspectFactor is a shading scalar, not a bearing, so no parity claim is made. Reads — on perfectly flat ground, where aspect is undefined."},
	## `WorldState::plate_id` and the sign of `crust_field`.
	{"label": "Plate + type", "key": "plate",
		"tip": "Which tectonic plate this cell sits on, and whether that plate is oceanic or continental crust."},
	## `WorldState::boundary_type` and an expanding-ring search over `boundary_mask`.
	{"label": "Boundary + distance", "key": "boundary_type",
		"tip": "What kind of plate boundary is nearest this cell, and roughly how far away it is. The search only looks up to 96 cells out, so a world with no tagged boundary nearby says so instead of guessing a distance."},
	## `WorldState::resistance_field`, the erosion-resistance input.
	{"label": "Resistance", "key": "resistance",
		"tip": "How resistant the ground here is to erosion, kept from the older lithology model."},
	{"label": "Lithology", "key": "lithology",
		"tip": "The older rock label, worked out at this one cell from the finished (eroded) terrain and present rainfall. The civilisation layer still reads it. It is not the rock model -- see Rock (surface) below."},
	## GF-1 (`GEOLOGY_FIRST_SCOPE.md` §9 Q3): the rock model's rows. Each key is
	## omitted when there is no value, and the row then shows a dash with the
	## engine's own reason (`rock_reason`, `rock_beneath_reason`) -- never a
	## zero or "none".
	{"label": "Rock (surface)", "key": "rock",
		"tip": "The exposed rock of the geology model (11 types), built before erosion from plate crust, the nearest plate boundary's type and distance, structural lows, latitude and the volcanic setting. A volcanic setting (arc, rift, hotspot) is appended where a volcano reached this cell. No erosion process reads it yet."},
	{"label": "Beneath", "key": "rock_beneath",
		"tip": "The unit under the cap and how far down its contact lies, in metres. Dashed with the reason on a single-layer column, or where the cap is already eroded through."},
	{"label": "Strength", "key": "rock_strength",
		"tip": "Selby rock-mass strength class of the exposed rock (very weak to very strong)."},
	{"label": "Soluble · permeable", "key": "rock_soluble",
		"tip": "Whether the exposed rock dissolves (karst: limestone only), and its permeability class."},
	{"label": "Regolith", "key": "regolith_m",
		"tip": "Unconsolidated material on bedrock, in metres. 0 m is a real reading: bare rock. Deposition does not write it yet, so every cell reads bare rock for now."},
	## `WorldState::temperature`, degrees Celsius.
	{"label": "Temperature", "key": "temperature_c",
		"tip": "Air temperature at this cell, in degrees Celsius."},
	## `WorldState::rainfall`, the engine's normalised [0,1] moisture.
	{"label": "Precipitation", "key": "precipitation",
		"tip": "How much rain this cell gets, on a 0-1 scale rather than millimetres -- this port's climate model never computes an actual rainfall depth."},
	## `WorldState::flow_discharge` and its Strahler order from `stream_order`.
	{"label": "Drainage", "key": "drainage",
		"tip": "How much water flows through this cell, with the stream's Strahler order (a measure of how major a river branch it is) once river tracing has run."},
	## `CivData::water_bodies` for ocean/lake, else `classifyBiome(temperature, rainfall)`.
	{"label": "Biome", "key": "biome",
		"tip": "The biome at this cell (ocean, lake, or classified from temperature and rainfall). Dashes -- on a world opened from a save missing its hydrology and tectonic data (an older save file, or a project saved before 2026-09-24), which this reading needs."},
	## `buildSoilFertility()`, per-cell.
	{"label": "Soil", "key": "soil",
		"tip": "Soil fertility at this one cell."},
	## `CivData::territory` -- `assign_territory()`'s owner per cell, 0 = unowned.
	{"label": "Control", "key": "control",
		"tip": "Which faction controls this cell, if any. Dashes -- on a world opened from a save missing its hydrology and tectonic data (an older save file, or a project saved before 2026-09-24)."},
]

## `05-right-dock-and-bars.md` §1.4's footnote, verbatim: *"fields owned by
## stale stages read —"*. Which pipeline stage owns which row, derived from what
## `sample_cell()` actually reads (`sample_bridge::sample_cell()`, named
## rather than cited by line -- that file moves) rather than from where the
## row sits in the panel:
##
## * `height` -- `WorldState::field` and the two gradients taken from it. The
##   graph's root stage has no upstream, so `staleness()` can never report it
##   (`cartalith-spatial/src/staleness.rs:243-267 pub fn staleness`) and
##   these three never dash.
##   That is the correct answer rather than a dead entry: a sculpt writes the
##   height field in place, so elevation IS current the instant the stroke
##   commits -- it is everything downstream of it that is not. Named anyway, so
##   the ownership is stated once here instead of inferred from an absence.
## * `hydrology` -- `flow_discharge`, and `stream_order` for the order suffix.
## * `climate` -- `temperature`/`rainfall`, and the two per-cell functions
##   `sample_cell()` evaluates over them: `build_lithology` takes rainfall and
##   `build_soil_fertility` takes both, so neither row is upstream of climate
##   however geological it reads. Each field is gated on its DEEPEST input only,
##   which is sufficient because `pipeline_stage_graph()` makes every stage
##   depend on all of its upstreams -- a stale `height` is always a stale
##   `climate` too.
## * `civ` -- `CivData`'s own rasters (`water_bodies` for Biome, `territory`
##   for Control) and `get_settlements()` for `Nearest`.
##
## **Deliberately absent, and therefore never gated:** `Plate + type`,
## `Boundary + distance` and `Resistance` read `plate_id`, `crust_field`,
## `boundary_mask`, `boundary_type` and `resistance_field` -- tectonic-era
## fields that no stage in `pipeline_stage_graph()` writes, so no stage's
## staleness says anything at all about them. `Position` and `Cell` are the
## cursor, not the engine. Gating those on a stage would dash them for a reason
## that is not true of them, which this file treats as exactly as bad as
## leaving a stale value on screen.
const SAMPLE_STAGE := {
	"Elevation": "height",
	"Slope": "height",
	"Aspect": "height",
	"Drainage": "hydrology",
	"Temperature": "climate",
	"Precipitation": "climate",
	"Lithology": "climate",
	## The rock model reads the height field (the exposure rule compares it
	## with the contact) and a column built at generation, so it is gated on
	## `height` -- which, as above, never reports stale.
	"Rock (surface)": "height",
	"Beneath": "height",
	"Strength": "height",
	"Soluble · permeable": "height",
	"Regolith": "height",
	"Soil": "climate",
	"Biome": "civ",
	"Control": "civ",
	"Nearest": "civ",
}

## `Nearest`'s own tip, named because both `_build_sample()` and
## `on_cursor_sampled()` compose the staleness reason onto it.
## Computed here from each settlement's x/y position against the cursor cell.
const _NEAREST_TIP := "The closest settlement to the cursor's cell, computed on the fly, not stored."

## The `DccApp` shell; reached for readouts, the city viewer and other windows.
var app: DccApp
## The engine facade every section reads; its `generating` flag gates rebuilds.
var bridge: EngineBridge
## GF-8: the Rock paint target's shared vocabulary (`rock_paint_ui.gd`).
const RockPaintUI := preload("res://shell/rock_paint_ui.gd")
const PinPaletteScript := preload("res://shell/pin_palette.gd")

## Which `CTX_*` the dock is drawing; it follows the selection.
var _context := CTX_SAMPLE
## The settlement dictionary handed to `on_settlement_selected()`; null when none. Re-read fresh from the bridge where it must not be stale (`_live_settlement`).
var _settlement_data: Variant = null
## Index of the selected settlement in the engine's places list; -1 when none.
var _settlement_index := -1

## The settlement this dock is showing, as an index into `bridge.settlements()`,
## or -1 when the dock is on any other context. SM-2's Story rows, in their
## shipped forms (Political history of this place…, Notes for this place), read it
## as "the current place" (`STORY_MENUS_PROPOSAL.md` §3.3). Gated on `CTX_SETTLEMENT`, not on
## `_settlement_index` alone: other contexts (a route, a conflict) replace the
## view without clearing the index, and a row naming a place the dock no longer
## shows would act on something the user is not looking at. Reads only.
func current_settlement_index() -> int:
	return _settlement_index if _context == CTX_SETTLEMENT else -1
## The selected route's entry; its `points` feed the length readout.
var _route_entry: Dictionary = {}
var _route_kind := ""      ## "road" | "sea"
## The selected faction's id; -1 when none.
var _faction_id := -1
## The other party of the pair the reader asked for, or -1 when the faction was
## opened on its own (a Factions-list row, a map click). See `show_faction`.
var _faction_pair := -1
## The latest measurement result shown under `CTX_MEASURE`.
var _measure_result: Dictionary = {}
var _measure_mode := "distance"   ## One of `GlobalTools.MEASURE_MODES`' ids.
## The saved-measurements store -- the canvas's own "Saved measurements" list,
## and `annotations/measurements.json` on disk. Entries are
## `{mode: String, points: PackedVector2Array, value: float, unit: String}`,
## with `value`/`unit` **omitted together** when the reading had no single
## number to keep (`_measure_primary()`); the list dashes such a row rather
## than printing a zero that would read as a measurement.
##
## `value` is canonical km / km² / metres / degrees, never the display unit --
## `DccUnits`' own rule ("Canonical storage stays km; this only converts what a
## readout shows"), which is what makes the CSV an export rather than a
## screenshot of whatever Preferences ▸ Units happened to be set to.
##
## Anchored to one world, and cleared rather than carried when that world is
## replaced -- see `clear_measurements()`.
var _saved_measurements: Array = []
## The picked river -- one `river_at()` entity, whole. Empty means CTX_RIVER
## has nothing to draw, which after this file's own click wiring can only
## happen if the world is regenerated under a selection.
var _river: Dictionary = {}
## The picked landmark -- one `bridge.landmarks()` row, whole (Ruling AL). A
## snapshot, so it is dropped whenever the landmark list can have been
## replaced: a regenerate, a world load, and a landmark pass (see `setup()`).
var _landmark: Dictionary = {}
## The picked icon: the `icon_list()` index and the row as it was clicked. The
## row is re-read from `bridge.icon_get()` on every rebuild and the context
## shows a note if that index no longer holds the same icon -- the same test
## `refresh_settlement()` applies to a settlement index.
var _icon_index := -1
## The picked icon's row as it was clicked (see the block above).
var _icon_data: Dictionary = {}
## `CTX_LABEL`'s selection: the label's index in `bridge.label_list()` / `label_get()`, re-read on every rebuild.
## -1 when no label is shown (never a plausible index such as 0: `MISTAKES.md`, "no value as a plausible value").
var _label_index := -1
## `CTX_POI`'s selection: the POI's index in `bridge.poi_list()` / `poi_get()`, re-read on every rebuild. -1 when none is shown.
var _poi_index := -1
## `CTX_CONFLICT`'s selection: an id, re-read from `conflict_get()` on every
## rebuild so the form can never show a copy the engine has moved past.
var _conflict_id := -1
## `CTX_CULTURE`'s selection: an index into `bridge.get_cultures()`, re-read on every rebuild. -1 when
## no culture is shown (never a plausible index such as 0: `MISTAKES.md`, "no value as a plausible value").
var _culture_id := -1
## The selected region's result dictionary; its `cell_count` feeds the readout.
var _region_result: Dictionary = {}
## The clicked Wildlife ecoregion's record; its `richness` feeds the readout.
var _wildlife_region: Dictionary = {}
## ECOREGION's `12 more` collapse row (`design/proposed-2026-09-05/Wildlife.dc
## .html`). Per-dock view state, not world state: reset whenever a different
## ecoregion is shown, so the roster never opens itself for a region the user
## did not expand.
var _wildlife_show_all := false
var _journey_view: JourneyPlannerView = null   ## TOOL_JOURNEY delegate -- see `show_journey()`.

## -- HISTORY's `COMMITTED` boundary (`design/proposed-2026-09-05/Main.dc.html`).
##
## **The engine holds it now, and this file only reads it.** Until 2026-09-06
## the boundary was derived here, from `EngineBridge.project_saved`: correct
## within one session and blank for a project saved in an earlier one, which
## the panel disclosed rather than papered over. `undo_stats()` carries it
## instead -- `saved_seq`, `saved_at_ms`, `saved_reverted_past`, documented on
## `WorldGen::undo_stats` -- set by `project_save_with_documents` after the
## bytes land and by `load_save` on the floor row it has just recorded.
##
## Three answers, and the panel says a different thing for each:
##
## | | |
## |---|---|
## | `saved_seq` present | draw the rule below the last row whose `seq` is at or below it |
## | absent, `saved_reverted_past` false | nothing here is on disk -- generated and never saved |
## | absent, `saved_reverted_past` true | a revert unwound past the save; a file exists and no row here is in it |
##
## **The absent cases are absent keys, not `0`.** `0` is a legal `seq` and a
## legal instant, so a defaulted read could not tell "never saved" from "saved
## at the very beginning". `_saved_boundary()` is the one reader.
##
## No member variable stands for any of this any more: a cached copy would go
## stale against a revert, which changes the answer without any signal firing.

## -- TOOL_PAINT. `_paint_ctx_layer` mirrors `world_workspace.gd`'s own private
## `_paint_layer` -- the caller passes it on every `show_paint()`, the same
## shape `show_measure(result, mode)` already uses, rather than this file
## reaching into another workspace's state. `_paint_on_pick` is bound by that
## same caller so a click on this dock's legend can arm a value without this
## file guessing at the other four `paint_set_brush` fields (radius/hardness/
## softness/land_only) it has no way to know -- see `show_paint()`.
var _paint_ctx_layer := "biome"
## Callback bound by the Paint tool's caller so a legend click can arm a value (see the block above).
var _paint_on_pick: Callable = Callable()

## -- TOOL_STOPS. Which ramp stop (by position in `bridge.color_ramp()`, sorted)
## this dock's own "Selected stop" section edits -- local to this file, since
## the ramp itself carries no selection of its own (unlike labels/icons,
## which do: `label_get_selected()`/`icon_get_selected()`).
var _stops_selected := -1

## -- TOOL_TERR. The faction the Territory tool is currently armed for --
## passed in on every `show_territory()`, the same reason `_paint_ctx_layer`
## is: `civilization_workspace.gd` owns `_territory_faction`, not this file.
var _terr_faction := -1

## -- TOOL_WAY. The Way/Route draft, handed over by
## `infrastructure_workspace.gd` on every change (`show_way()`): which tool owns
## it, its points in grid coordinates, and the way type's display label ("" for
## Route, which has no type -- `route_begin("mixed")` is hardcoded, matching the
## reference; see that file's `_on_infra_tool_armed`).
##
## **Remembered, and structurally unable to leave a stale section on screen.**
## `_way_owner` is compared against `app.armed_tool` *live* in
## `_tool_section()`, so a draft left over from a tool that is no longer armed
## can only ever **suppress** this section -- never draw one. That inverts the
## failure the `TOOL_*` block above records (a stored section id kept Paint on
## screen after its tool disarmed): here the remembered half is the data and the
## deciding half is live.
##
## Remembered at all because the draft lives in Rust behind
## `way_append_point`/`route_append_stop`, neither of which reads it back, and
## there is no `way_draft()` getter to derive it from -- the same reason
## `infrastructure_workspace.gd` keeps `_way_points` for the canvas preview.
var _way_owner := ""
## The draft way's points as the dock remembers them (see the block above for why they are kept here).
var _way_draft: PackedVector2Array = PackedVector2Array()
## The draft way's kind label, set when a draft starts and cleared with it.
var _way_kind := ""

## Live-updated in place on every `cursor_sampled` rather than triggering a
## full `_rebuild()` -- the overlay emits that signal on every mouse-motion
## event over the viewport, and tearing the dock down and rebuilding it at
## that rate would be needless churn for sixteen labels.
## The cursor's coordinate, as **two rows carrying a pair each** rather than
## the four single-number rows this used to be (`X`, `Y`, and nothing in km at
## all). A latitude is not a separate fact from its longitude, and one row per
## axis both read as two unrelated readings and gave each axis its own value
## label to size itself against -- see `_field()`'s own note on why that
## mattered for the dock's width.
## `05-right-dock-and-bars.md` §1.4's footnote, held so it can be rewritten
## without a rebuild. See `_stale_footnote_text()`.
var _sample_stale_note: Label
var _sample_pos: Label     ## km from the map's north-west corner, X · Y
var _sample_cell: Label    ## the raster index every other row in this panel reads
## The Elevation readout label; nulled when the dock is torn down.
var _sample_elev: Label
## The Nearest-settlement readout label; its tip is `_NEAREST_TIP` plus any staleness reason.
var _sample_nearest: Label
## `SAMPLE_FIELDS` label -> its value `Label`, so one `sample_cell()` dict
## per motion event fills every row. **One call, not sixteen**: the engine
## returns the whole cell in one `Dictionary` precisely so this handler
## never crosses the GDExtension boundary more than once per mouse-move.
var _sample_rows: Dictionary = {}

## `stale_stages()` is a pure read on the engine side -- every `StageGraph`
## query takes `&self` -- but it is not a free one: it walks every tile of every
## stage. `on_cursor_sampled()` fires on every mouse-motion event over the
## viewport, and this panel's whole design is ONE boundary crossing per motion
## (see `_sample_rows`), so the answer is cached and re-read on the same
## one-second cadence `app.gd`'s own staleness poll uses rather than per motion.
## Nothing makes a stage stale except a tool commit, so a reading up to a second
## old is the same reading.
var _stale_cache: Dictionary = {}
var _stale_cache_ms := -1000000  ## Millisecond timestamp of the last `stale_stages()` read; the `-1000000` start makes the first call read at once.

## The `stale_stages()` answer, re-read from the bridge at most once a second (see
## `_stale_cache`). Called per cursor sample by `on_cursor_sampled()`; must never call
## `bridge.stale_stages()` on every mouse motion.
func _stale_now() -> Dictionary:
	var t := Time.get_ticks_msec()
	if t - _stale_cache_ms >= 1000:
		_stale_cache = bridge.stale_stages()
		_stale_cache_ms = t
	return _stale_cache

## Empty when this row's value is current; otherwise the reason it reads `—`.
## The stage graph reports the most-upstream unconsumed change all the way down
## the chain by design, so `reason` names the edit that caused it ("sculpt"),
## not the intermediate stage that passed it on.
func _stale_reason(label_text: String, stale: Dictionary) -> String:
	var stage := String(SAMPLE_STAGE.get(label_text, ""))
	if stage == "" or not stale.has(stage):
		return ""
	var e: Dictionary = stale[stage]
	var cause := String(e.get("reason", ""))
	if cause == "":
		cause = String(e.get("origin", ""))
	return ("Stale: the %s stage has not re-run since %s, so the engine's answer " +
		"for this cell is from before that edit. Recompute (status bar) to settle it.") % [stage, cause]

## A row's base tooltip with its staleness reason appended after a blank line, or the
## base tip unchanged when `why` is empty. Pure string helper; reads and writes no state.
func _tip_with(tip: String, why: String) -> String:
	return tip if why == "" else "%s\n\n%s" % [tip, why]

## `05-right-dock-and-bars.md` §1.4's footnote for the staleness `stale_stages()`
## reports right now, or `""` when nothing is stale.
##
## The first clause is the prototype's own line, verbatim and lower-case. The
## parenthesis after it is this port's: `stale_stages()`' keys are the stage
## *names* the graph actually reports (`height`, `hydrology`, `climate`, `civ`),
## and naming them turns "some of these rows are old" into "these rows are old"
## without the reader having to hover twelve tooltips to find which. Sorted so
## the sentence does not reorder itself between two readings of one unchanged
## state -- `Dictionary.keys()` gives insertion order, and the engine builds that
## dictionary by walking a graph.
##
## **Only the stages this panel actually reads count.** `SAMPLE_STAGE`'s own doc
## comment lists which row each stage owns; a stale stage that owns no row here
## would make this footnote claim a dash the reader cannot find. Derived from
## `SAMPLE_STAGE`'s values rather than from a second hand-written list, so a row
## added to that table is covered by this sentence on the same edit.
func _stale_footnote_text(stale: Dictionary) -> String:
	if stale.is_empty():
		return ""
	var owned: Array = []
	for stage in stale:
		if SAMPLE_STAGE.values().has(String(stage)) and not owned.has(String(stage)):
			owned.append(String(stage))
	if owned.is_empty():
		return ""
	owned.sort()
	return "fields owned by stale stages read — (%s)" % ", ".join(owned)

## `_field()` hangs the tooltip on the row `HBoxContainer` it returns the value
## `Label` out of, and staleness starts and stops without a dock rebuild -- so a
## row that begins dashing mid-session has its reason rewritten here, rather
## than keeping the tip it was built with. A dashed row with no reason for the
## dash is the exact defect this pass exists to remove.
func _set_row_tip(v: Label, tip: String) -> void:
	var box := v.get_parent() as Control
	if box != null:
		box.tooltip_text = tip

## One-time wiring from `app.gd`: stores `app`/`bridge`, connects the engine and shell signals
## that must repaint or reset the dock (`generation_finished`, `world_loaded`, `landmark_finished`,
## `sculpt_draft_changed`, `layer_stack_changed`, `project_saved`, `workspace_changed`, `tool_armed`,
## the viewport's `map_clicked`), then does the first `_rebuild()`. Call once; the per-signal
## comments below say why each handler drops or keeps selection state.
## The Faction card's Government value: the vocabulary label for the roster's
## key, "Unknown form (<key>), from a newer build" for a key this build does not
## know (kept as saved, `SAVEFILE_COMPAT.md` §9.2), or a dash with its reason
## when the record has none. Never a substitute label (G1-3).
func _government_label(roster: Dictionary) -> String:
	if not roster.has("government"):
		return "— (none recorded)"
	var key := String(roster.get("government", ""))
	var vocab := bridge.civ_government_vocabulary()
	if vocab.is_empty():
		## No vocabulary to judge against (mid-generation, or an older
		## library): the stored key as-is, which §9.2 allows.
		return key
	for e in vocab:
		var v: Dictionary = e
		if String(v.get("key", "")) == key:
			return String(v.get("label", key))
	return "Unknown form (%s), from a newer build" % key


## The contexts that point into one world (an index, id or grid cell) and so must not survive a regenerate:
## `setup()`'s `generation_finished` handler drops any of them back to `CTX_SAMPLE`. Settlement is not listed because it
## has its own drop (`on_settlement_selected(null, -1)`), which also clears the pinned town. Never add a context here
## whose content is world-independent (a sample re-reads the new world on its own).
const _WORLD_BOUND_CONTEXTS := [CTX_RIVER, CTX_LANDMARK, CTX_ICON, CTX_LABEL, CTX_POI, CTX_ROUTE, CTX_FACTION,
	CTX_MEASURE, CTX_CONFLICT, CTX_REGION, CTX_WILDLIFE, CTX_HISTORY, CTX_CULTURE]

## Gives the dock its app and bridge and subscribes to the world signals: after a generation or when no world remains it
## drops everything that points into the old world (the picked river, saved measurements, the pinned subject, the
## settlement, the way draft, and every context in `_WORLD_BOUND_CONTEXTS`), because an index or grid cell from a world
## that is gone would draw a plausible reading over ground it was never made on. Call once.
func setup(a: DccApp, b: EngineBridge) -> void:
	app = a
	bridge = b
	bridge.generation_finished.connect(func(ok: bool):
		## A regenerate replaces the receiver tree, so the picked river's own
		## index and geometry are from a world that no longer exists.
		_river = {}
		## And so are every saved measurement's points, unless the run made the same world again and kept the user's work
		## (FX-08b): the same grid, so the same places. Otherwise for the same reason and
		## one worse: a measure point is a grid cell, so the old chain would not
		## merely point at the wrong river, it would draw a plausible line over
		## ground it was never measured on. A heightmap import arrives here too
		## (`EngineBridge.import_heightmap()` emits this signal), which is
		## right -- an imported heightmap is a new world.
		if ok and not bridge.last_run_kept:
			clear_measurements()
		## Every context that holds an index, id or grid cell into the replaced
		## world falls back to the plain sample reading (OUTSTANDING Discipline
		## defects row, BK batch 37: route, faction, measure, conflict, region,
		## wildlife and history used to survive here and show the old object).
		if _context in _WORLD_BOUND_CONTEXTS:
			_context = CTX_SAMPLE
		## And the pinned settlement, which had no clause here at all until
		## 2026-09-05 and kept drawing a town out of the world that was just
		## replaced. **`refresh_settlement()` is the wrong tool on this path:** it matches by `tid`, and a new world deals
		## those from 1 again, so the panel would refresh into a *different* town under the old one's identity. A
		## regenerate that keeps the user's work keeps the ids too, but its places can move or wait, so it costs the same
		## re-click.
		##
		## PC-4: a pin holds a subject by its index in a world that no longer exists.
		_release_pin()
		_forget_waiting_marks()
		if _context == CTX_SETTLEMENT:
			on_settlement_selected(null, -1)
		## And the Way/Route draft, for the measurements' own reason one line
		## up: its points are grid cells, so a draft kept across a regenerate
		## would report a length and a grade over ground it was never drawn on.
		_forget_way_draft()
		_rebuild())
	bridge.world_loaded.connect(func():
		_river = {}
		## **Only when no world remains.** This signal fires for seven different
		## reasons and only `close_world()` leaves `has_world` false; the
		## in-place ops (centre landmasses, carve fjords, apply an asset pack)
		## keep the same grid and must not throw a reading away, and a project
		## *open* is `restore_measurements_document()`'s job, called from
		## `app.gd::_restore_project_documents()`. Same split
		## `journey_planner_view.gd` already draws for its own list.
		## Nor while the user's work waits after a failed run (FX-08b): the next run brings the world back.
		if not bridge.has_world and not bridge.regenerate_held():
			clear_measurements()
		## A project open (`load_save`) replaces the world through this signal
		## alone, so the world-bound contexts drop here too; after an in-place op
		## that keeps the grid it costs a re-click, the same trade the settlement
		## drop below makes.
		if _context in _WORLD_BOUND_CONTEXTS:
			_context = CTX_SAMPLE
		## Unconditional, unlike the measurements two lines up, and that is a
		## decision rather than an oversight: this signal's emitters split in
		## half. `grep -n "world_loaded.emit" shell/engine_bridge.gd`,
		## 2026-09-05 -- `load_save` (a project open), `close_world`,
		## `_finish_import` and `_finish_region_new_world` each replace the
		## roster and every `tid` with it; `load_asset_pack`,
		## `center_landmasses`, `carve_fjords` and `as_apply_to_map` keep it --
		## and nothing carried by the signal says which arrived. Closing the
		## panel after `carve_fjords` costs a re-click; keeping it open after a
		## project open draws the previous project's town, which is the failure
		## this clause exists to stop. The two `_finish_*` emitters also fire
		## `generation_finished`, so they reach the handler above first and
		## this is a second, already-satisfied drop for them.
		## PC-4: the same split as the settlement drop above, for the same reason.
		_release_pin()
		if _context == CTX_SETTLEMENT:
			on_settlement_selected(null, -1)
		_forget_way_draft()
		_forget_waiting_marks()
		if RegenerateCards.shown_rows(bridge.regenerate_unfitted()).is_empty():
			close_waiting_list()
		_rebuild())
	bridge.waiting_changed.connect(_refresh_waiting)
	app.viewport.view_mode_changed.connect(_on_waiting_view_mode)
	app.viewport.visibility_changed.connect(_refresh_waiting)
	bridge.annotations_edited.connect(func():   # a mark was moved, deleted or brought back: its row follows, or is flat
		if _waiting_on and _places_now() != _waiting_places:
			_refresh_waiting())
	app.right_dock.visibility_changed.connect(func():
		if DccTheme.is_phone() and not app.right_dock.visible and not _waiting_moving:
			close_waiting_list())
	app.phone_insets_changed.connect(func():
		if _waiting_on and app.phone_is_landscape() != _waiting_landscape:
			_waiting_landscape = app.phone_is_landscape()
			_waiting_turned.call_deferred(_waiting_top()))
	## The stamp-count backstop -- see `_sculpt_draft_backstop()` for why it is
	## deferred and gated rather than a plain `_rebuild`.
	bridge.sculpt_draft_changed.connect(_sculpt_draft_backstop, CONNECT_DEFERRED)
	## Replay a rebuild skipped during a landmark / viewshed-refine run (they hold
	## the engine but do not emit `generation_finished`); see `_rebuild()`'s gate.
	bridge.landmark_finished.connect(_flush_deferred_rebuild)
	bridge.landmark_refine_finished.connect(_flush_deferred_rebuild)
	## River selection (`OUTSTANDING_WORK.md` §2.2). Connected here rather than
	## in `app.gd`'s `_wire_selection()` for the same reason
	## `asset_library_window.gd` reaches `world_gen` directly: `app.gd` is a
	## concurrently-edited file this pass. The signal contract is `app.gd`'s own
	## and unchanged -- `_wire_selection` already hangs the Wildlife debug
	## view's ecoregion pick off this exact signal, so a right-dock context
	## driven by `map_clicked` is the established shape, not a new one.
	##
	## **Ordering is guaranteed, not lucky.** `map_overlay._gui_input` emits
	## `settlement_selected` and *then* `map_clicked`, and Godot delivers a
	## signal synchronously to every connection before the next `emit` begins.
	## So by the time this runs, `on_settlement_selected` has already set
	## `_context` -- `CTX_SETTLEMENT` if the click hit a pin, `CTX_SAMPLE` if it
	## missed everything. Only the second case is a river click, which is what
	## makes "settlement wins over river" fall out rather than need arbitrating.
	app.viewport.map_clicked.connect(_on_map_clicked_river)
	## Ruling AL: a landmark pass replaces every row, so a pinned landmark is a
	## snapshot of a list that no longer exists -- drop it rather than draw it.
	bridge.landmark_finished.connect(func(_r):
		if _context == CTX_LANDMARK:
			_context = CTX_SAMPLE
			_landmark_index = -1
			## PC-4: a pin on a landmark names a row of the replaced list.
			if String(_pin_subject.get("kind", "")) == "landmark":
				_release_pin()
			_rebuild())
	## RD-10. Two sources, and neither alone covers the section: the domain
	## decides whether it is drawn at all, and the stack decides what it says.
	## `workspace_changed` is `DccShell`'s own signal -- `app.gd`'s
	## `_on_workspace_changed` already reaches this dock for Sculpt, Paint and
	## Stops, but only through calls that are conditional on a context, so a
	## CARTO switch with (say) Measure armed rebuilds nothing.
	app.workspace_changed.connect(func(_id: String): _rebuild())
	## The appended tool section is derived from `app.armed_tool` on every
	## rebuild (`_tool_section()`), so every tool change has to cause one. The
	## `show_*` calls cover arming; **nothing covered disarming inside the
	## same domain** -- `app.gd` calls `leave_paint_context()` only on a domain
	## switch, so arming any other WORLD tool used to leave Paint on screen.
	## Measured: `_rdappend_probe.gd`'s "paint: disarm drops the tool's section"
	## failed on the first run of this pass, with `PAINT · BIOME` still in the
	## header list after `arm_tool("inspect")`. One connection here, rather than
	## a `leave_*` call added to each workspace's own `_on_tool_armed`, because
	## the rule being satisfied is this dock's and the miss was one of the four
	## already having no owner.
	app.tool_armed.connect(func(_id: String): _rebuild())
	bridge.layer_stack_changed.connect(_rebuild)
	## HISTORY's `COMMITTED` rule -- see `_saved_boundary()`. The boundary
	## itself is the engine's now (`project_save_with_documents` marks it as
	## the bytes land), so this connection carries no state and exists only to
	## repaint: nothing else tells the dock that a save happened, and the rule
	## has to appear without waiting for the next edit.
	bridge.project_saved.connect(func(_path: String):
		if _context == CTX_HISTORY:
			_rebuild())
	_rebuild()

## §2.2's viewport river hit-testing. Gated four ways, each for its own reason:
##
## * `armed_tool != "inspect"` -- a click belongs to whatever tool is armed.
##   Inspect is the shell's own default and the only tool with no click handler
##   of its own (`app.gd`'s `_on_map_clicked` dispatches by armed tool and finds
##   nothing for it), so this claims no click any tool wanted.
## * `debug_view() == "wildlife"` -- that view already owns the map click and
##   drives this same dock (`app.gd`'s `_wire_selection`). Its connection is
##   made after this one, so without this guard both would fire and the dock
##   would flip to Ecoregion a frame after showing a river.
## * `_context != CTX_SAMPLE` -- the click hit a settlement (see `setup()`).
## * `has_method` -- the same degrade-rather-than-crash probe every `_has()`
##   guard in `engine_bridge.gd` uses; an older cdylib has no `river_at`.
##
## A click that finds no river leaves the dock in Sample, which is what it
## already showed: no rebuild, no flicker.
func _on_map_clicked_river(gx: float, gy: float) -> void:
	if app == null or bridge == null or not bridge.has_world:
		return
	if app.armed_tool != "inspect" or _context != CTX_SAMPLE:
		return
	if app.viewport.debug_view() == "wildlife":
		return
	if bridge.world_gen == null or not bridge.world_gen.has_method("river_at"):
		return
	var hit: Dictionary = bridge.world_gen.river_at(
		gx, gy, _river_pick_radius_cells(), RIVER_PICK_MIN_ORDER)
	if hit.is_empty():
		return
	# RZ-6 (Ruling EN item 4): a river the zoom rule hides cannot be picked, so a
	# click agrees with what the map draws. An older cdylib without the method
	# keeps the old behaviour (every river pickable) rather than refusing all.
	if bridge.world_gen.has_method("river_visible_near") \
			and not bridge.world_gen.river_visible_near(gx, gy, _river_pick_radius_cells(), _river_px_per_cell()):
		return
	show_river(hit)

## Trace every river, headwater trickles included, so nothing drawn on the map
## is unselectable. `EXPORT_MIN_RIVER_ORDER`'s 2 is the right filter for a
## file; it is the wrong one for a pointer, which should pick what the eye can
## see. Measured on a 192x144 world through this exact binding (a headless
## `get_rivers()` probe): **784 runs at min_order 1, 128 at 2** -- so a `2`
## here would make five rivers in six unclickable. (`tests/river_entities.rs`
## reports 773 / 125 for the same seed and size; it builds its world from
## `WorldParams::defaults`, where the divergence flags are `false`, while the
## shell's own `params::defaults()` sets them `true`. Two real worlds, not a
## discrepancy.)
const RIVER_PICK_MIN_ORDER := 1

## The pointer target, in screen pixels of *radius* -- 44 px across, the touch
## minimum this shell holds every hit target to.
const RIVER_PICK_PX := 22.0

## `RIVER_PICK_PX` expressed in grid cells at the current zoom, which is what
## `river_at()` takes.
##
## The raster is fitted into the panel preserving aspect and then scaled by the
## camera, so its drawn width is `min(panel_w, panel_h * gw/gh)` and one cell is
## `drawn_w * zoom / gw` screen pixels. That `min` is the whole of the fit --
## not a second copy of `map_overlay`'s projection, which also carries pan,
## plate margins and LOD tiling that a hit radius has no use for.
##
## Using the bare panel width instead would shrink the target on a portrait
## world in exact proportion to the letterboxing, which is the wrong direction
## for a touch minimum to be wrong.
func _river_pick_radius_cells() -> float:
	var px_per_cell := _river_px_per_cell()
	if px_per_cell <= 0.0:
		return 0.0
	return RIVER_PICK_PX / maxf(0.0001, px_per_cell)

## Screen pixels per grid cell at the current zoom (the contain fit times the
## camera zoom -- see `_river_pick_radius_cells`), `0` with no world. Also the
## density the river visibility rule (`river_stroke::river_visibility`, RZ-6)
## is asked at, so a pick and the map's drawing use one number.
func _river_px_per_cell() -> float:
	var gs := bridge.grid_size()
	if gs.x <= 0 or gs.y <= 0 or app == null:
		return 0.0
	var panel := app.viewport.size
	var drawn_w := minf(maxf(1.0, panel.x), maxf(1.0, panel.y) * float(gs.x) / float(gs.y))
	return drawn_w * maxf(0.01, app.viewport.zoom()) / float(gs.x)

# -- Selection API --------------------------------------------------------
#
# `on_settlement_selected` / `on_cursor_sampled` match the method names
# `app.gd`'s `_wire_selection` already forwards to any workspace that has
# them; this node is added to that same forwarding list (`app.gd`). The
# other two are called directly by the workspaces that list routes and
# factions, since no viewport signal exists for either selection yet.

## Dock-side handler for a settlement pick, called by `app.gd` (via `has_method` on each workspace) and by the civilization, infrastructure and faction-list paths. A non-null `data` switches the dock to the Settlement context and, on a phone, opens the right sheet; `null` drops back to Sample and must NOT pull the sheet up (a tap on empty ground). `data` is a snapshot, so a live-edit refresh must re-push it through here (see `_live_settlement`).
func on_settlement_selected(data: Variant, index: int) -> void:
	if data == null:
		_context = CTX_SAMPLE
		_settlement_data = null
		_settlement_index = -1
	else:
		_context = CTX_SETTLEMENT
		## PC-4 leftover: edit mode belongs to the place it was turned on for; a name still being typed is
		## written to that place first.
		if index != _settlement_index:
			_commit_inspect_name()
			_inspect_edit = false
		_settlement_data = data
		_settlement_index = index
	_rebuild()
	## CM-5 residual (`OUTSTANDING_WORK.md`'s "Four map-data defects" row 4):
	## `on_landmark_selected` / `on_icon_selected` below already open the
	## phone's right sheet on a pick (`_show_on_phone()`, added `19d3ba8`), for
	## the same reason this call needs it too -- a settlement tap otherwise
	## sets `_context` to `CTX_SETTLEMENT` on a dock nothing on a phone screen
	## draws. Only on an actual pick: a deselect (`data == null`) must not pull
	## the sheet up over whatever the user was doing when they tapped empty
	## ground.
	if data != null:
		_show_on_phone()

## The engine's settlement list changed under a live Settlement context: push
## the entry again so this panel stops drawing a snapshot of how that town used
## to be, or leave the context when the index is no longer that town.
##
## **Why this exists.** Everything `_build_settlement` draws except the faith
## section comes from `_settlement_data`, the dictionary handed to
## `on_settlement_selected` at click time; `place_editor_window.gd` writes the
## engine live. `_pesibling_probe.gd` measured the disagreement against a
## 40-settlement world: a rename left the dock drawing the OLD name, a delete
## left it drawing a town that no longer exists.
##
## **Why a `{}` from `_live_settlement` closes the panel instead of hunting the
## town down by `tid` at its new index.** Re-pointing would fix the six fields
## above and break the two below them. `lib.rs`'s `civ_delete_settlement` says
## so itself -- *"`explanations` is not re-indexed either, so
## `explain_settlement` is stale past the deleted row until the layer is
## rebuilt"* -- and `_build_settlement_why` and the `Water access` row are both
## `bridge.explain_settlement(_settlement_index)`. So `_live_settlement`'s test
## is exactly the right one to close on: the index still holding this town is
## the same fact as everything keyed to that index still being this town's.
## Deleting a settlement *below* this one leaves both true and the panel open;
## deleting one above renumbers both and the panel goes rather than draw a
## neighbour's causal chain under this name. A recompute re-indexes the
## explanations, and a re-select after it opens the panel with all of it live.
##
## **Not for a world replacement.** `tid` identifies a town within one world
## and a new world deals them from 1 again (only a regenerate that keeps the user's work keeps them), so this function
## would happily "refresh" the pin into a same-tid stranger. `setup()`'s `generation_finished`
## and `world_loaded` handlers drop the context outright instead -- see the
## clauses there.
func refresh_settlement() -> void:
	if _context != CTX_SETTLEMENT or not (_settlement_data is Dictionary):
		return
	var live := _live_settlement(_settlement_data)
	if live.is_empty():
		var was := String((_settlement_data as Dictionary).get("name", "that place"))
		on_settlement_selected(null, -1)
		if app != null:
			app.set_status("hint", ("%s is no longer the settlement at that position in the "
				+ "roster, so the right dock is back to Sample — re-select it on the map.")
				% was, "text_ghost")
		return
	on_settlement_selected(live, _settlement_index)

## W7 (`PC_SHELL_PROPOSAL.md` §3.6): the faction roster changed (a rename, a colour, a currency, a removal). A faction
## page is read live from the engine on every rebuild, so redrawing it is the whole refresh; any other context holds
## nothing the roster edits (a settlement's Faction row is refreshed by the CIVIL workspace's `_on_civ_edited`).
## Connected by `DccApp._on_roster_edited()`, deferred and coalesced there.
func on_roster_changed() -> void:
	if _context == CTX_FACTION:
		_rebuild()

## PC-2 (`PC_SHELL_PROPOSAL.md` §3.2, finding T2): the year moved, from any surface. The two
## contexts that read the cursor -- a settlement's Garrison row (`_build_settlement`) and a
## conflict's siege garrison (`_build_siege_garrison`) -- redraw; every other context holds no
## year-keyed row, so it is left alone (a rebuild per strip-playback tick would be wasted there).
## A full `_rebuild()` and not `refresh_settlement()`: the year does not renumber the roster, and
## `refresh_settlement()` closes the panel when it cannot find the place, which is not this
## function's business. Connected by `app.gd` to `timeline_changed`. If a context that reads
## `get_civ_year()` is added, add it here.
func on_timeline_changed() -> void:
	if _note != null:
		## PC-5: the Note tab lights the dated entry the year falls in. A re-light, not a rebuild: the editor stays put.
		_note.on_timeline()
	if _context == CTX_SETTLEMENT or _context == CTX_CONFLICT:
		_rebuild()

# -- PC-4: the Context panel (`PC_SHELL_PROPOSAL.md` §3.3, milestone PC-4) ---------------------
#
# The right dock becomes the Context panel: one subject, the selection or what the panel is
# pinned to, with a header (back and forward through the selection history, the subject's name and
# one line of facts, FOLLOWING or PINNED with a pin button) and a tab strip: Inspect (PC-4), Note
# (PC-5) and Ask (PC-6), each drawn only because something is behind it (a tab with nothing behind it
# would be a control that claims a capability). The panel is this dock: Inspect is `_dispatch()`'s
# builders, extended so every name selects (`_link_field()`), and the armed tool's section is still
# appended below the subject (`_append_tool()`, the ruling "Selection wins; the tool appends a
# section", unchanged).
#
# **The phone is unchanged** (§3.11: the phone gets "the model, not the panel"): no header, no tab
# strip, no links; its sheet keeps drawing the shipped rows, and `_panel_chrome()` is the one test.

## PC-4. Whether the panel holds its subject while the selection moves (§3.3, "Pinning"). Written only
## by `pin()`, `follow()`, `pin_to_selection()`, `_release_pin()` and the two world-replacement
## handlers in `setup()`; read by `on_selection()`, the header and `DccApp.pin_context_panel()`.
var _pinned := false

## PC-4. The subject the pin holds, as a `DccApp.selection` value (`{kind, id}`), set when pinning.
## Only meaningful while `_pinned`; `{}` otherwise. The banner compares it with the live selection,
## so the dock keeps no copy of the selection itself (§2: "No surface keeps a copy").
var _pin_subject: Dictionary = {}

## PC-6. The Context panel's core tabs this build draws (§3.3): Inspect (PC-4), Ask (PC-6) and, below, Note (PC-5).
const TAB_INSPECT := "inspect"
const TAB_ASK := "ask"
## PC-5. The Note tab's key (§3.4): the subject's linked note, edited in the vault editor. `DccApp.CONTEXT_PANEL_DEFAULT`
## has held this key second since PC-10; the tab itself is built here and in `context_note.gd`.
const TAB_NOTE := "note"
## PC-5. The Note tab's content and logic (`context_note.gd`; preloaded, no `class_name`).
const ContextNote := preload("res://shell/context_note.gd")
## PC-10. The ten modules' specs and builders (`context_modules.gd`; preloaded, no `class_name`, so it
## needs no `--headless --import` pass).
const ContextModules := preload("res://shell/context_modules.gd")
## PC-10. PC-7's window rules: `applies()` says whether a tab's "Open in a window" exists (the desktop).
const ContextWindow := preload("res://shell/context_window.gd")

## PC-6. The tab the panel shows. Written only by `show_tab()` and `_show_reading()`; Inspect at boot.
## Session state, never saved: the per-user store (PC-10, `DccSettings.context_panel_read()`) keeps
## which tabs the strip holds, not which one is open.
## PC-10: it can also be a module's key (`context_modules.gd`). A module that does not fit the subject
## shown is hidden from the strip and Inspect is drawn in its place (`_effective_tab()`), but `_tab`
## keeps the user's choice, so the module returns when a subject it fits is shown (§3.3, "Fit").
var _tab := TAB_INSPECT

## PC-6. The Ask tab's frame: a sibling of the dock's scroll in the dock column (`dcc_shell.gd`'s
## `_build_right_dock()` builds that column), so the assistant's own transcript scroll and input row
## fill the dock's height instead of scrolling inside Inspect's scroll. Built on first use; holds
## `_ask_head` (the panel header, drawn by the same `_build_context_header()` Inspect uses) and
## `_ask_body` (where `LlmAssistantWindow.present_in()` puts the conversation). Desktop and tablet.
var _ask_frame: VBoxContainer
var _ask_head: VBoxContainer
var _ask_body: VBoxContainer
## PC-6. Scrolls `_ask_body` when the conversation's minimum height exceeds the dock's (measured on the
## touch tablet at 1600x1000: its 44 px rows put the chips below the window's edge). When it fits, the
## body fills the height (expand), so the transcript's own scroll takes the slack.
var _ask_scroll: ScrollContainer
## Below `_ask_scroll`: the assistant's pinned action rows (see `_ensure_ask_frame`).
var _ask_foot: VBoxContainer

## PC-5. The Note tab's frame, a sibling of Inspect's scroll exactly as `_ask_frame` is, and for the same
## reason: the vault editor is persistent (it holds the user's unsaved text and its own scroll), so it cannot
## live in the body that every `_rebuild()` frees. `_note_head` is the panel header redrawn above it;
## `_note_body` holds `ContextNote`'s structure. Built on first use. Desktop and tablet.
var _note_frame: VBoxContainer
var _note_head: VBoxContainer
var _note_body: VBoxContainer
## PC-5. The Note tab's logic and the vault window it asks for the editor (`context_note.gd`).
var _note = null

## Ruling GT, L2 on the desktop (`design/timeline-designs-2026-11-22/timeline_designs.html` option C: "Desktop: the table
## opens as a Context-panel tab beside the map, which stays live"). The timeline ladder (`chronos_items.gd`) **lends** its
## filter bar, note line and table to this tab while it is at L2; it is not one of the user's arranged tabs (it is never in
## `DccApp.context_panel_modules()`, never saved) and it exists in the strip only while a ladder holds it.
const TAB_EVENTS := "events"
## The EVENTS tab's frame, a sibling of Inspect's scroll as `_note_frame` is (the table scrolls itself, and a scroll
## around it would hand it an unbounded height). `_events_head` is the panel header redrawn above it; `_events_body` is
## where the ladder puts its nodes. Built on first use, kept (hidden) after.
var _events_frame: VBoxContainer
var _events_head: VBoxContainer
var _events_body: VBoxContainer
## The ladder that holds the EVENTS tab, or null when none does. Written only by `host_events()` and `release_events()`.
var _events_owner: Node = null
## The tab shown before the EVENTS tab took over, restored when the ladder lets it go (never `TAB_EVENTS` itself).
var _events_prev_tab := TAB_INSPECT

## FX-08c (Ruling LC item 40): the waiting list beside the map, as a tab of this panel that is there only while the list is
## open, like the EVENTS tab: never in the user's arrangement, never saved. Whatever else wants the panel (a reading, another
## tab) is shown as always, and the list keeps its tab, its scroll and its place in the strip until its ✕. The phone has no tabs:
## there the list takes the selection's sheet, low enough to leave the map in use (`phone_show_right_sheet`), and is
## closed when anything else opens a sheet or a menu. Closing never loses anything: the rows are the engine's.
const TAB_WAITING := "waiting"
const RegenerateCards := preload("res://shell/regenerate_cards.gd")
## The least of the phone's sheet for the list, dp, and the most of the screen's height it takes. Judgements: the header and
## two rows with their buttons; the share keeps a small phone's map.
const WAITING_SHEET_DP := 300.0
const WAITING_SHEET_SHARE := 0.4
## Clear of the edge of the free part of the map, px, for a place that is shown (`_waiting_move_map`): the ring and a little; a
## quarter of a very small part. As much void can show there beside a place at the world's own edge. A judgement.
const WAITING_EDGE := 24.0
var _waiting_on := false
var _waiting_frame: VBoxContainer   ## The tab's frame, built on first use, kept (hidden) after.
var _waiting_head: VBoxContainer   ## The panel's header, redrawn above the list (none on the phone).
var _waiting_scroll: ScrollContainer
var _waiting_col: VBoxContainer   ## What `RegenerateCards.fill_waiting` writes.
var _waiting_prev_tab := TAB_INSPECT   ## The tab that comes back at the ✕.
var _waiting_refused := {}   ## Why a "Put it on the map" did not work, by settlement id; of this world only.
var _waiting_chosen := ""   ## `RegenerateCards.key` of the row whose place is ringed on the map, or "".
var _waiting_places := {}   ## Each drawn row's place on the map by its key, as it was drawn (`_places_now`).
var _waiting_fill_due := false
var _waiting_landscape := false   ## How the phone was held when the list took its sheet: turned, it takes it again.
var _waiting_centre := Vector2.INF   ## `_map_centre()` as the last shown place left it.
var _waiting_held := []   ## `_waiting_back_to`'s entry, the px it came to (-1 on the way there) and the number of entries then.
var _waiting_coming := {}   ## `import_waiting`'s, until the list is open again: a form left at once passes it on.
var _waiting_owed := false   ## The last place was shown in 3D: the 2D map has not been moved to it yet.
var _waiting_moving := false   ## The list's own sheet is being shown afresh, which hides it first: not the list's end.
var _waiting_pinned_dock := false   ## The list pinned the tablet's floating dock, so it lets go of it again.

## PC-4. The landmark the Landmark context shows, as an index into `bridge.landmarks()` (the
## selection's id for kind "landmark"), or -1 when it was shown by a path that carries no index.
var _landmark_index := -1

## PC-4. True on the surfaces that draw the Context panel's chrome and links: the desktop and the
## tablet. False on the phone, whose sheet keeps its shipped form (§3.11). One predicate, so the
## header, the tab strip and every link agree about where they exist.
func _panel_chrome() -> bool:
	return not DccTheme.is_phone()

## PC-4. `DccApp._apply_selection()` tells the panel the selection changed. Following, the panel shows
## the new selection (`show_subject()`); pinned, it keeps its subject and only redraws, so the banner
## can say what the selection is now (§3.3, "Pinning"). On the phone there is no pin to hold (the
## header that would release it is not drawn), so the sheet always follows.
func on_selection(sel: Dictionary) -> void:
	if _pinned and _panel_chrome():
		_rebuild()
		return
	show_subject(sel)

## PC-4. Draws `sel` (a `DccApp.selection` value) through the context that already shows its kind:
## a settlement through `on_settlement_selected()` (which also opens the phone's sheet on a pick), a
## faction through `show_faction()`, a conflict through `show_conflict()`, a landmark through
## `on_landmark_selected()`, a culture through `show_culture()`. `{}`, and the one kind with no Inspect
## builder yet (note: no producer selects it today), show Sample, which is true: nothing the panel can
## draw is selected. An index the live lists no longer hold also shows Sample rather than a neighbour.
func show_subject(sel: Dictionary) -> void:
	var kind := String(sel.get("kind", ""))
	var id := int(sel.get("id", -1))
	match kind:
		"settlement":
			var all: Array = bridge.settlements()
			if id >= 0 and id < all.size():
				on_settlement_selected(all[id], id)
				return
		"faction":
			if id >= 0:
				show_faction(id)
				return
		"conflict":
			if id >= 0:
				show_conflict(id)
				return
		"landmark":
			var lms: Array = bridge.landmarks()
			if id >= 0 and id < lms.size():
				_context = CTX_LANDMARK
				_landmark = lms[id]
				_landmark_index = id
				_rebuild()
				_show_on_phone()
				return
		"culture":
			if id >= 0 and id < bridge.get_cultures().size():
				show_culture(id)
				_show_on_phone()
				return
		"label":
			if id >= 0 and not bridge.label_get(id).is_empty():
				_context = CTX_LABEL
				_label_index = id
				_rebuild()
				_show_on_phone()
				return
		"poi":
			## Ruling EW item 4 (CL-11): a user-placed point of interest; `poi_get` is the engine's row at that index.
			if id >= 0 and not bridge.poi_get(id).is_empty():
				_context = CTX_POI
				_poi_index = id
				_rebuild()
				_show_on_phone()
				return
		"icon":
			## The icon's context is `on_icon_selected`'s, minus its pin release (a selection follows the pin
			## rules of PC-4 like a landmark's). `icon_get` is the engine's row at that index.
			var ic: Dictionary = bridge.icon_get(id) if id >= 0 else {}
			if not ic.is_empty():
				_context = CTX_ICON
				_icon_index = id
				_icon_data = ic
				_rebuild()
				_show_on_phone()
				return
	on_settlement_selected(null, -1)

## PC-4. The subject the panel shows now, as a `DccApp.selection` value, or `{}` when it shows no
## selectable subject (Sample, or a context that is not a selection: a route, a river, a measure, a
## region, an ecoregion, the history ledger, or an icon the dock was handed directly). A label and an icon picked on the
## map ARE selections (Edit-from-context, `show_subject()`). Derived from `_context` and its own field on
## every call, never stored.
func shown_subject() -> Dictionary:
	match _context:
		CTX_SETTLEMENT:
			if _settlement_data != null and _settlement_index >= 0:
				return {"kind": "settlement", "id": _settlement_index}
		CTX_FACTION:
			if _faction_id >= 0:
				return {"kind": "faction", "id": _faction_id}
		CTX_CONFLICT:
			if _conflict_id >= 0:
				return {"kind": "conflict", "id": _conflict_id}
		CTX_LANDMARK:
			if _landmark_index >= 0:
				return {"kind": "landmark", "id": _landmark_index}
		CTX_CULTURE:
			if _culture_id >= 0:
				return {"kind": "culture", "id": _culture_id}
		CTX_LABEL:
			if _label_index >= 0:
				return {"kind": "label", "id": _label_index}
		CTX_POI:
			if _poi_index >= 0:
				return {"kind": "poi", "id": _poi_index}
		CTX_ICON:
			if _icon_index >= 0:
				return {"kind": "icon", "id": _icon_index}
	return {}

## PC-4. Whether the panel is pinned. Read by the header, `DccApp` and the probes.
func is_pinned() -> bool:
	return _pinned

## MS-1 S4.3 (`S4_INVENTORY.md` section 15.5): what the user did to this panel that a class swap must carry,
## as plain data: whether it is pinned and to what, and which tab is open. Empty on the phone, whose sheet has
## no pin and no tab strip (section 3.11), so a phone never overwrites what the desktop last held. The
## arrangement of the tabs themselves is `DccSettings.context_panel_read()`, per user and on disk, so it
## survives a swap by not living here. Reads only.
func export_state() -> Dictionary:
	if not _panel_chrome():
		return {}
	return {"pinned": _pinned, "pin_subject": _pin_subject.duplicate(), "tab": _waiting_prev_tab if _tab == TAB_WAITING else _tab}

## MS-1 S4.3: the inverse of `export_state()`, called on a freshly built panel after the selection's replay has
## NOT yet run (`DccApp._restore_class_state()` orders it so). A pin is restored by showing its subject and
## pinning what is shown (`pin()` reads `shown_subject()`), so a subject the lists no longer hold pins nothing
## rather than a neighbour. The tab goes through `show_tab()`, which refuses a module the user's arrangement no
## longer holds. Does nothing on the phone or for `{}`.
func import_state(d: Dictionary) -> void:
	if d.is_empty() or not _panel_chrome():
		return
	var subject: Dictionary = d.get("pin_subject", {})
	if bool(d.get("pinned", false)) and not subject.is_empty():
		show_subject(subject)
		pin()
	var tab := String(d.get("tab", TAB_INSPECT))
	if tab != TAB_INSPECT:
		show_tab(tab)

## PC-4. Window ▸ Context panel ▸ Pin to the current subject, and the header's pin button: holds what
## the panel shows now. Returns false, and changes nothing, when it shows no selectable subject
## (`shown_subject()` is `{}`), so the menu can say "Nothing to pin". Never on the phone (§3.11).
func pin() -> bool:
	if not _panel_chrome():
		return false
	var subject := shown_subject()
	if subject.is_empty():
		return false
	_pinned = true
	_pin_subject = subject
	_rebuild()
	return true

## PC-4. Follow the selection, and the banner's FOLLOW: releases the pin and shows the selection
## (`DccApp.selection`, read now, never a copy). A no-op when the panel already follows.
func follow() -> void:
	if not _pinned:
		return
	_pinned = false
	_pin_subject = {}
	show_subject(app.selection if app != null else {})

## PC-4. The banner's PIN TO IT: the panel stays pinned, now to the selection. A no-op unless pinned
## and something is selected.
func pin_to_selection() -> void:
	if not _pinned or app == null or app.selection.is_empty():
		return
	_pin_subject = (app.selection as Dictionary).duplicate()
	show_subject(_pin_subject)
	## `show_subject()` can find nothing to draw (a stale index); a pin on nothing is no pin.
	if shown_subject().is_empty():
		_pinned = false
		_pin_subject = {}
		_rebuild()

## PC-4. Drops the pin without drawing anything: a context that is not a selection (a route row, a
## river, a measurement, a region, an ecoregion, the history ledger, an icon handed over by `on_icon_selected`) was asked for directly,
## so the panel shows it and no longer claims to hold the pinned subject. A labelled judgement
## (PC-4, 2026-11-08): the proposal pins the selection; these readings are the user's own request for
## this dock, and a Measure reading that a pin hid would be a tool that silently stopped answering.
## Each caller rebuilds after.
func _release_pin() -> void:
	_pinned = false
	_pin_subject = {}

## PC-4. The section `DccApp.open_context_tab(…, section)` scrolls Inspect to: "history" is a
## settlement's political history, a faction's conflicts, a conflict's years (each built under the
## node name `INSPECT_HISTORY_NODE`). Deferred twice: the body was just rebuilt and its rows have no
## layout until the next frame. An unknown section or a page without one leaves the scroll alone.
func focus_section(section: String) -> void:
	if section == "" or app == null:
		return
	await app.get_tree().process_frame
	await app.get_tree().process_frame
	var node := app.right_dock_body.find_child(INSPECT_HISTORY_NODE, true, false) as Control
	if section == "history" and node != null and app._right_dock_scroll != null:
		app._right_dock_scroll.ensure_control_visible(node)

## PC-4. The node name of the Inspect section `focus_section("history")` scrolls to.
const INSPECT_HISTORY_NODE := "InspectHistory"

## PC-6. The facts line `_subject_text()` gives a subject whose index the live lists no longer hold.
const _GONE_FACTS := "no longer in this world"

## PC-6. The subject's name as the header draws it, or "" for no subject and for one the live lists
## no longer hold (`_GONE_FACTS`). Read by the assistant's context chip and its `shown` block, so the
## chip, the header and the model name the same thing. Never writes state.
func subject_name(subj: Dictionary) -> String:
	if String(subj.get("kind", "")) == "":
		return ""
	var txt := _subject_text(subj)
	return "" if String(txt[1]) == _GONE_FACTS else String(txt[0])

## PC-6. The tab the panel shows ("inspect", "ask" or, since PC-10, a module's key): the tab drawn,
## which is Inspect while the chosen module does not fit the subject (`_effective_tab()`). Read by
## `DccApp`, the probes and the menus.
func current_tab() -> String:
	return _effective_tab()

## PC-10. The tab drawn now: `_tab`, or Inspect when `_tab` is a module that is not in the user's
## arrangement any more or does not fit the subject shown (`ContextModules.fits()`).
func _effective_tab() -> String:
	if _tab == TAB_EVENTS:
		return TAB_EVENTS if _events_held() else TAB_INSPECT
	if _tab == TAB_WAITING:
		return TAB_WAITING if _waiting_on else TAB_INSPECT
	if _tab == TAB_INSPECT or _tab == TAB_ASK or app == null:
		return _tab
	if _tab == TAB_NOTE:
		## Note fits every subject (it says why when there is no note), but only while the user's
		## arrangement holds it.
		return TAB_NOTE if app.context_panel_modules().has(TAB_NOTE) else TAB_INSPECT
	if not app.context_panel_modules().has(_tab) or not ContextModules.fits(_tab, _module_subject()):
		return TAB_INSPECT
	return _tab

## PC-10. The subject a module tab is built for: what the panel holds when pinned, else what it shows.
func _module_subject() -> Dictionary:
	return _pin_subject if _pinned else shown_subject()

## PC-6. Shows tab `tab` ("inspect", "ask", or since PC-10 a module in the user's arrangement) and
## returns true; false, and nothing changes, for any other key and on the phone, whose sheet has no tabs
## (§3.11). Ask hides Inspect's scroll and shows the Ask
## frame, with the panel header redrawn above the conversation; Inspect does the reverse. Neither
## rebuilds Inspect's body, which stays built (and live) underneath, so switching back costs nothing
## and a reading being drawn there is not lost.
func show_tab(tab: String) -> bool:
	if not _panel_chrome() or app == null:
		return false
	## PC-10: a module is shown only while the user's arrangement holds it (`DccApp.open_context_tab()`
	## adds it first); Inspect and Ask as before.
	if not (tab in [TAB_INSPECT, TAB_ASK]) and not (tab == TAB_NOTE and app.context_panel_modules().has(TAB_NOTE)) \
			and not (tab == TAB_EVENTS and _events_held()) and not (tab == TAB_WAITING and _waiting_on) \
			and not (app.context_panel_modules().has(tab) and not ContextModules.spec(tab).is_empty()):
		return false
	_tab = tab
	_apply_tab()
	return true

## PC-6. A reading the user asked this dock for (a route row, a river, a measurement, a region, an
## ecoregion, the history ledger, an icon handed over by `on_icon_selected`: each a context that is not a selection) is drawn in Inspect,
## so the panel switches there and releases a pin (`_release_pin()`, PC-4's judgement). A labelled
## judgement (PC-6, 2026-11-08): a tool that answered into a hidden tab would look like one that
## stopped answering. A selection does NOT switch tabs: Ask follows the selection where it is.
func _show_reading() -> void:
	_release_pin()
	if _tab != TAB_INSPECT and _panel_chrome():
		_tab = TAB_INSPECT
		_apply_tab()

## PC-6. Makes the drawn state match `_tab`. Builds the Ask frame on first use.
func _apply_tab() -> void:
	var scroll: Control = app.get("_right_dock_scroll")
	if scroll == null:
		return
	if _tab == TAB_ASK:
		_ensure_ask_frame(scroll)
	if _tab == TAB_NOTE:
		_ensure_note_frame(scroll)
	if _ask_frame != null:
		_ask_frame.visible = _tab == TAB_ASK
	if _note_frame != null:
		_note_frame.visible = _tab == TAB_NOTE
	var events := _effective_tab() == TAB_EVENTS
	if _events_frame != null:
		_events_frame.visible = events
	var waiting := _effective_tab() == TAB_WAITING
	if _waiting_frame != null:
		_waiting_frame.visible = waiting and (DccTheme.is_phone() or not app.is_dock_collapsed("right"))
	scroll.visible = _tab != TAB_ASK and _tab != TAB_NOTE and not events and not waiting
	app.set_right_dock_title(_current_title())
	if _tab == TAB_ASK:
		refresh_ask(true)
	elif _tab == TAB_NOTE:
		refresh_note(true)
	elif events:
		refresh_events()
	elif waiting:
		_refresh_waiting_head()
	else:
		## The Inspect header's tab strip shows which tab is on; it is in the body, so redraw it.
		## PC-10: a module tab is drawn in the same body, by the same rebuild.
		_rebuild()

## PC-6. The Ask frame, added once to the dock column right after the scroll (see `_ask_frame`).
func _ensure_ask_frame(scroll: Control) -> void:
	if _ask_frame != null:
		return
	_ask_frame = VBoxContainer.new()
	_ask_frame.name = "ContextAskFrame"
	_ask_frame.add_theme_constant_override("separation", 0)
	_ask_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_ask_frame.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_ask_head = VBoxContainer.new()
	_ask_head.name = "ContextAskHead"
	_ask_head.add_theme_constant_override("separation", 0)
	_ask_frame.add_child(_ask_head)
	_ask_scroll = ScrollContainer.new()
	_ask_scroll.name = "ContextAskScroll"
	_ask_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_ask_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_ask_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_ask_scroll.add_theme_stylebox_override("panel", DccTheme.empty())
	## Focus in the input (Ctrl+J, Ctrl+3) scrolls it into view when the conversation is taller than the dock.
	_ask_scroll.follow_focus = true
	_ask_frame.add_child(_ask_scroll)
	## The pinned footer (2026-11-22): the assistant's reason / token / Send / Save rows, outside the scroll, so Send is in
	## view on a 1000 px tablet where the conversation is about 1 300 px (`LlmAssistantWindow.present_in`'s `foot_slot`).
	_ask_foot = VBoxContainer.new()
	_ask_foot.name = "ContextAskFoot"
	_ask_foot.add_theme_constant_override("separation", 0)
	_ask_frame.add_child(_ask_foot)
	_ask_body = VBoxContainer.new()
	_ask_body.name = "ContextAskBody"
	_ask_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_ask_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_ask_scroll.add_child(_ask_body)
	var col := scroll.get_parent()
	col.add_child(_ask_frame)
	col.move_child(_ask_frame, scroll.get_index() + 1)

## PC-5. The Note frame, added once to the dock column right after the Ask frame (or the scroll), built like
## `_ensure_ask_frame()`: a header slot and a body that fills the dock, with no scroll of its own, because the
## editor scrolls its own text and a scroll around it would hand it an unbounded height.
func _ensure_note_frame(scroll: Control) -> void:
	if _note_frame != null:
		return
	_note_frame = VBoxContainer.new()
	_note_frame.name = "ContextNoteFrame"
	_note_frame.add_theme_constant_override("separation", 0)
	_note_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_note_frame.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_note_head = VBoxContainer.new()
	_note_head.name = "ContextNoteHead"
	_note_head.add_theme_constant_override("separation", 0)
	_note_frame.add_child(_note_head)
	_note_body = VBoxContainer.new()
	_note_body.name = "ContextNoteBody"
	_note_body.add_theme_constant_override("separation", 4)
	_note_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_note_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pad := DccWidgets.pad(_note_frame, 8, 4, 8, 6)
	pad.size_flags_vertical = Control.SIZE_EXPAND_FILL
	pad.add_child(_note_body)
	_note = ContextNote.new(app)
	_note.build_into(_note_body)
	var col := scroll.get_parent()
	col.add_child(_note_frame)
	col.move_child(_note_frame, (_ask_frame.get_index() if _ask_frame != null else scroll.get_index()) + 1)

## Ruling GT, L2 (desktop). True while a live ladder holds the EVENTS tab.
func _events_held() -> bool:
	return _events_owner != null and is_instance_valid(_events_owner) and _events_owner.is_inside_tree()

## Ruling GT, L2 (desktop). The timeline ladder `owner` asks for the EVENTS tab: the panel is revealed (as
## `DccApp.open_context_tab()` reveals it), the tab is shown, and the empty body is returned for the ladder to move its
## filter bar, note line and table into. Returns null where there is no Context panel to host it (the phone; the
## tablet keeps its sheet by the design's own words, so its ladder never asks). A ladder that replaces another (the
## strip is rebuilt on every records or selection change) takes the tab over: the old ladder's nodes still in the body
## are freed here, because their ladder is on its way out and will never take them back. Must never touch the user's
## tab arrangement.
func host_events(owner: Node) -> Control:
	if not _panel_chrome() or app == null:
		return null
	var scroll: Control = app.get("_right_dock_scroll")
	if scroll == null:
		return null
	if _events_frame == null:
		_events_frame = VBoxContainer.new()
		_events_frame.name = "ContextEventsFrame"
		_events_frame.add_theme_constant_override("separation", 0)
		_events_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
		_events_frame.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_events_head = VBoxContainer.new()
		_events_head.name = "ContextEventsHead"
		_events_head.add_theme_constant_override("separation", 0)
		_events_frame.add_child(_events_head)
		_events_body = VBoxContainer.new()
		_events_body.name = "ContextEventsBody"
		_events_body.add_theme_constant_override("separation", 6)
		_events_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
		_events_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var pad := DccWidgets.pad(_events_frame, 8, 4, 8, 6)
		pad.size_flags_vertical = Control.SIZE_EXPAND_FILL
		pad.add_child(_events_body)
		var col := scroll.get_parent()
		col.add_child(_events_frame)
		col.move_child(_events_frame, scroll.get_index() + 1)
	_clear_events_body()
	if _tab != TAB_EVENTS:
		_events_prev_tab = _tab
	_events_owner = owner
	app.open_context_tab("") # reveal the panel (shown, not collapsed); "" shows no tab of the arrangement
	_tab = TAB_EVENTS
	_apply_tab()
	return _events_body

## Ruling GT, L2 (desktop). The ladder `owner` lets the EVENTS tab go (stepped down from L2, or left the tree): the tab
## leaves the strip and the tab shown before it comes back. A no-op for any ladder but the holder, so an old ladder
## leaving after a new one took the tab over changes nothing. Anything still in the body is freed (the holder takes its
## nodes back before it calls this; a ladder leaving the tree does not).
func release_events(owner: Node) -> void:
	if owner != _events_owner:
		return
	_events_owner = null
	_clear_events_body()
	if _events_head != null: # its tab strip still holds the EVENTS tab; the frame is hidden, but a search would find it
		for c in _events_head.get_children():
			_events_head.remove_child(c)
			c.queue_free()
	if _tab == TAB_EVENTS:
		_tab = _events_prev_tab
		if app != null:
			_apply_tab()
	elif app != null:
		_rebuild() # the strip's EVENTS tab goes

## Removes and frees every child of the EVENTS tab body, if it exists, so it can be refilled.
func _clear_events_body() -> void:
	if _events_body == null:
		return
	for c in _events_body.get_children():
		_events_body.remove_child(c)
		c.queue_free()

## Ruling GT, L2 (desktop). Redraws the EVENTS tab's header (the subject, the pin and the tab strip, as the Note tab's).
## A no-op unless the EVENTS tab is shown. Called on every `_rebuild()` and on a tab switch.
func refresh_events() -> void:
	if _events_frame == null or _effective_tab() != TAB_EVENTS:
		return
	for c in _events_head.get_children():
		_events_head.remove_child(c)
		c.queue_free()
	_build_context_header(_events_head)

## FX-08c. Opens the waiting list beside the map, or brings it to the front. The rows are read afresh.
func open_waiting_list() -> void:
	var scroll: Control = app.get("_right_dock_scroll")
	if scroll == null:
		return
	_ensure_waiting_frame(scroll)
	if _panel_chrome():
		app.open_context_tab("")   # reveal the panel (shown, not collapsed); "" shows no tab of the arrangement
		if app._right_floating and not app._right_pinned:   # or the first press on the map would close it
			app._right_pin.button_pressed = true
			_waiting_pinned_dock = true
	else:
		_waiting_moving = true
		app.phone_show_list_sheet(minf(WAITING_SHEET_DP, app.get_viewport_rect().size.y / app.phone_scale() * WAITING_SHEET_SHARE))
		_waiting_moving = false
		_waiting_landscape = app.phone_is_landscape()
		_size_sheet_head(true)
	if not _waiting_on:
		_waiting_on = true
		_waiting_scroll.scroll_vertical = 0
	if _tab != TAB_WAITING:
		_waiting_prev_tab = _tab
	_tab = TAB_WAITING
	_fill_waiting()
	_apply_tab()

## FX-08c. Whether the list is open, in front or behind another tab.
func waiting_list_open() -> bool:
	return _waiting_on

## FX-08c. The ✕, and the end of a list that has nothing left to say. A no-op when it is not open.
func close_waiting_list() -> void:
	if not _waiting_on:
		return
	_waiting_on = false
	_forget_waiting_marks()
	if _waiting_pinned_dock:
		_waiting_pinned_dock = false
		app._right_pin.button_pressed = false
	for box in [_waiting_head, _waiting_col]:
		for c in box.get_children():
			box.remove_child(c)
			c.queue_free()
	if _tab == TAB_WAITING:
		_tab = _waiting_prev_tab
		_apply_tab()
	elif _panel_chrome():
		_rebuild()   # its tab leaves the strip
	if DccTheme.is_phone():
		_size_sheet_head(false)
		app.phone_hide_right_sheet()

## FX-08c. What a list that is open takes along when the shell changes its form (`DccApp._capture_class_state`), `{}` when none
## is. Of its own, because `export_state` is the panel's and says nothing on a phone. Reads only.
func export_waiting() -> Dictionary:
	if not _waiting_on:
		return _waiting_coming
	return {"front": _tab == TAB_WAITING, "top": _waiting_top(), "chosen": _waiting_chosen, "refused": _waiting_refused.duplicate(),
		"in_view": _waiting_in_view(), "phone": DccTheme.is_phone()}

## FX-08c. The inverse, on the dock of the new form, after the panel's own state and the selection. A list that was behind another
## tab is there again; the phone has no tabs, so there it comes to the front.
func import_waiting(d: Dictionary) -> void:
	if d.is_empty():
		return
	_waiting_coming = d
	for i in 2:   # the new form has to be laid out: the list's sheet stands on another one
		await app.get_tree().process_frame
	_waiting_coming = {}
	_waiting_chosen = d["chosen"]
	_waiting_refused = d["refused"]
	if d["front"] or DccTheme.is_phone():
		open_waiting_list()
	else:
		_ensure_waiting_frame(app.get("_right_dock_scroll"))
		_waiting_on = true
		_waiting_frame.visible = false
		_fill_waiting()
		_rebuild()   # its tab
	## In another form always: the window had its new size before the old form was asked, so `in_view` says nothing there.
	_waiting_back_to(d["top"], d["in_view"] or d["phone"] != DccTheme.is_phone())

## FX-08c. The phone was turned: the list takes the other sheet, at the row that was at its top (`top`, `_waiting_top()`).
func _waiting_turned(top: Vector2) -> void:
	if _waiting_on:
		open_waiting_list()
		_waiting_back_to(top)

## FX-08c. Where the list is scrolled to, as the number of the entry at its top and how far that one is past it (0 to 1): in
## another width every entry has another height, so px would be another place.
## While it stands as `_waiting_back_to` left it, that is the answer: measured anew at every change of form, half laid out at
## times, it drifted by an entry or more each time.
func _waiting_top() -> Vector2:
	if _waiting_held.size() == 3 and (_waiting_held[1] == -1 or _waiting_held[1] == _waiting_scroll.scroll_vertical) and _waiting_held[2] == _waiting_col.get_child_count():
		return _waiting_held[0]
	for c in _waiting_col.get_children():
		var past: float = _waiting_scroll.scroll_vertical - _waiting_col.position.y - c.position.y
		if past < c.size.y:
			return Vector2(c.get_index(), clampf(past / maxf(c.size.y, 1.0), 0.0, 1.0))
	return Vector2.ZERO

## FX-08c. Whether the ringed place lies in the free part of the map now.
func _waiting_in_view() -> bool:
	if not _waiting_places.has(_waiting_chosen):
		return false
	var at: Vector2 = _waiting_places[_waiting_chosen]
	return _waiting_free_map().has_point(app.viewport.grid_to_view(at.x, at.y))

## FX-08c. Scrolls to `top`, and brings the ringed place back into the free part of the map if it was there (`in_view`, or the
## map is still as the row's press left it), or if the dock covers the place now. Over a few frames: wrapped text takes that long to find its
## height.
func _waiting_back_to(top: Vector2, in_view := false) -> void:
	_waiting_held = [top, -1, _waiting_col.get_child_count()]
	for i in 6:
		await app.get_tree().process_frame
		if not _waiting_on or top.x >= _waiting_col.get_child_count():
			_waiting_held = []
			return
		var c: Control = _waiting_col.get_child(int(top.x))
		if top != Vector2.ZERO:
			_waiting_scroll.scroll_vertical = roundi(_waiting_col.position.y + c.position.y + top.y * c.size.y)
	_waiting_held[1] = _waiting_scroll.scroll_vertical
	if _waiting_places.has(_waiting_chosen):
		var vp: ViewportHost = app.viewport
		var p: Vector2 = vp.grid_to_view(_waiting_places[_waiting_chosen].x, _waiting_places[_waiting_chosen].y)
		var covered := Rect2(Vector2.ZERO, vp.size).has_point(p) and not _waiting_free_map().has_point(p)
		if covered or in_view or _waiting_centre.distance_to(_map_centre()) < 1.0:
			_waiting_bring(_waiting_places[_waiting_chosen])

## FX-08c. The dock was collapsed, closed or opened again (`DccShell._toggle_dock`, which knows only the scroll).
func on_dock_toggled() -> void:
	if _effective_tab() == TAB_WAITING:
		_apply_tab()

## FX-08c. The list's frame, added once to the dock's column: the header stays, the rows scroll under it.
func _ensure_waiting_frame(scroll: Control) -> void:
	if _waiting_frame != null:
		return
	_waiting_frame = VBoxContainer.new()
	_waiting_frame.name = "ContextWaitingFrame"
	_waiting_frame.add_theme_constant_override("separation", 0)
	_waiting_frame.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_waiting_head = VBoxContainer.new()
	_waiting_head.name = "ContextWaitingHead"
	_waiting_head.add_theme_constant_override("separation", 0)
	_waiting_frame.add_child(_waiting_head)
	_waiting_scroll = ScrollContainer.new()
	_waiting_scroll.name = "ContextWaitingScroll"
	_waiting_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_waiting_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_waiting_scroll.add_theme_stylebox_override("panel", DccTheme.empty())
	_waiting_frame.add_child(_waiting_scroll)
	var k := _waiting_k()
	var pad := DccWidgets.pad(_waiting_scroll, roundi(10 * k), roundi(8 * k), roundi(10 * k), roundi(10 * k))
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_waiting_col = VBoxContainer.new()
	_waiting_col.name = "WaitingList"
	_waiting_col.add_theme_constant_override("separation", roundi(11 * k))
	pad.add_child(_waiting_col)
	var col := scroll.get_parent()
	col.add_child(_waiting_frame)
	col.move_child(_waiting_frame, scroll.get_index() + 1)

## FX-08c, the phone: the sheet's header and ✕ at their 44 dp while the list is open, and as they were afterwards. The shell scales
## them twice (`DccShell._sheet_close_button` in px, then `phone_fit`), 107 dp at density 2.8, which made the header a third of the
## list's sheet. The header is every reading's, so its size elsewhere is not this step's to change.
func _size_sheet_head(for_list: bool) -> void:
	var head: Control = app.right_dock_title.get_parent()
	for b in [head] + head.get_children():
		if b == head or b is Button:
			if not b.has_meta("size_before"):
				b.set_meta("size_before", b.custom_minimum_size)
			b.custom_minimum_size = Vector2.ONE * app.phone_tap(44) if for_list else b.get_meta("size_before")
			if not for_list:
				b.remove_meta("size_before")

## The phone's px per dp, for the margins its fit pass does not scale; 1 elsewhere.
func _waiting_k() -> float:
	return app.phone_scale() if DccTheme.is_phone() else 1.0

## FX-08c. Reads the list again, once a frame and never inside a press: that frees the button that was pressed.
func _refresh_waiting() -> void:
	if _waiting_on and not _waiting_fill_due:
		_waiting_fill_due = true
		_fill_waiting.call_deferred()

## FX-08c. Writes the rows. While a run is on there is nothing to read: the old ones stay, and its end reads them again.
func _fill_waiting() -> void:
	_waiting_fill_due = false
	if not _waiting_on or bridge.generating:
		return
	_waiting_places = _places_now()
	if _waiting_places.has(_waiting_chosen):
		_choose_waiting(_waiting_chosen, _waiting_places[_waiting_chosen])
	else:
		_choose_waiting("", Vector2.INF)   # it is on the map now, or gone
	RegenerateCards.fill_waiting(_waiting_col, bridge, _waiting_refused, _waiting_chosen, _put_waiting,
		_show_waiting_place if _waiting_can_show() else Callable(), _waiting_k())

## The place on the map of every row that has one, by the row's key.
func _places_now() -> Dictionary:
	var out := {}
	for r in RegenerateCards.shown_rows(bridge.regenerate_unfitted()):
		var at := RegenerateCards.place_of(bridge, r)
		if at != Vector2.INF:
			out[RegenerateCards.key(r)] = at
	return out

## FX-08c. "Put it on the map" of settlement `id`.
func _put_waiting(id: int) -> void:
	var why := String(app._put_on_map(id))
	if why != "":
		_waiting_refused[id] = why
	_refresh_waiting()

## FX-08c. A row was pressed: rings the place on the map and brings it into the part of the map that nothing covers, at the
## zoom the user has. Never selects anything.
func _show_waiting_place(r: Dictionary) -> void:
	var at := RegenerateCards.place_of(bridge, r)
	if at == Vector2.INF:
		return
	if DccTheme.is_phone():
		app.phone_lower_right_sheet()   # raised over the map to read, it would hide what was asked for
	_choose_waiting(RegenerateCards.key(r), at)
	_refresh_waiting()
	_waiting_bring(at)

## FX-08c. The part of the map that nothing covers, in the map's own px.
func _waiting_free_map() -> Rect2:
	var vp: ViewportHost = app.viewport
	var ins: Dictionary = app.phone_content_insets()
	var free := vp.get_global_rect().grow_individual(-float(ins["left"]), -float(ins["top"]), -float(ins["right"]), 0.0)
	var dock: Rect2 = app.right_dock.get_global_rect()
	if DccTheme.is_phone() and not app.phone_is_landscape():
		free.end.y = minf(free.end.y, dock.position.y)
	else:
		free.end.x = minf(free.end.x, dock.position.x)   # the tablet's floating docks lie over the map
		if app.left_dock.is_visible_in_tree():
			free = free.grow_side(SIDE_LEFT, -maxf(0.0, app.left_dock.get_global_rect().end.x - free.position.x))
	if vp.is_3d():   # the larger part beside or under the 3D view's own card, in the corner
		var card: Rect2 = vp.view3d().card_rect()
		var beside := free.grow_side(SIDE_LEFT, -maxf(0.0, card.end.x - free.position.x))
		var under := free.grow_side(SIDE_TOP, -maxf(0.0, card.end.y - free.position.y))
		free = beside if minf(beside.size.x, beside.size.y) >= minf(under.size.x, under.size.y) else under
	free.position -= vp.global_position
	return free

## FX-08c. Whether a row's press can show anything: the tablet's planner takes the map's place, and on a phone the 3D view's
## card can fill what the list leaves of it.
func _waiting_can_show() -> bool:
	if not app.viewport.visible:
		return false
	var free := _waiting_free_map().size
	return not app.viewport.is_3d() or minf(free.x, free.y) >= 2.0 * WAITING_EDGE

## FX-08c. Back from 3D the 2D map shows the place whose row was pressed there.
func _on_waiting_view_mode(three: bool) -> void:
	_refresh_waiting()
	if not three and _waiting_owed and _waiting_places.has(_waiting_chosen):
		_waiting_bring(_waiting_places[_waiting_chosen])

## FX-08c. The point in the middle of the view, in cells: what a change of the view's size keeps in place. Beside the map as
## well, unlike `grid_at_view_centre()`: a place that is shown over a sheet can leave the middle there. `INF` without a map.
func _map_centre() -> Vector2:
	var o: Vector2 = app.viewport.grid_to_view(0.0, 0.0)
	return Vector2.INF if o == Vector2.INF else (app.viewport.size * 0.5 - o) / (app.viewport.grid_to_view(1.0, 1.0) - o)

## FX-08c. Moves the map so that the point `at` lies in its free part.
func _waiting_bring(at: Vector2) -> void:
	_waiting_move_map(at)
	_waiting_centre = _map_centre()

func _waiting_move_map(at: Vector2) -> void:
	var vp: ViewportHost = app.viewport
	var free := _waiting_free_map()
	if not free.has_area():
		free = Rect2(Vector2.ZERO, vp.size)
	if vp.is_3d():
		vp.view3d().move_view_to(at, free.get_center())
		_waiting_owed = true
		for i in 4:   # the ground under the camera is another one there, and lifts it
			await app.get_tree().process_frame
			await app.get_tree().process_frame
			if not vp.is_3d() or _waiting_places.get(_waiting_chosen, Vector2.INF) != at:
				return   # out of 3D, or another row by now
			if free.grow(-WAITING_EDGE).has_point(vp.view3d().project_cell(at)):
				return
			vp.view3d().move_view_to(at, free.get_center())
		return
	_waiting_owed = false
	var edge := minf(WAITING_EDGE, minf(free.size.x, free.size.y) * 0.25)
	vp.move_view_to(at.x - 0.5, at.y - 0.5, free.get_center(), free.grow(-edge))   # it centres a cell

## FX-08c. The chosen row and the ring that goes with it, always written together.
func _choose_waiting(row_key: String, at: Vector2) -> void:
	_waiting_chosen = row_key
	if app.viewport != null:
		app.viewport.tool_overlay.set_place_ring(at)

## FX-08c. What was said and shown about the world before this one.
func _forget_waiting_marks() -> void:
	_waiting_refused.clear()
	_choose_waiting("", Vector2.INF)

## FX-08c. Redraws the list's header, as `refresh_events` does its own. A no-op unless the list is in front, and on the phone.
func _refresh_waiting_head() -> void:
	if _waiting_frame == null or not _panel_chrome() or _effective_tab() != TAB_WAITING:
		return
	for c in _waiting_head.get_children():
		_waiting_head.remove_child(c)
		c.queue_free()
	_build_context_header(_waiting_head)

## PC-5. Redraws the Note tab: the panel header and `ContextNote.refresh()` for the panel's subject (the
## pinned one, else what it shows). A no-op unless the Note tab is the one shown; a note already docked
## is kept when another tab is shown (the editor lives on, hidden, and its autosave runs). `present` (a tab
## switch) also puts the cursor in the editor. Called on every `_rebuild()` and by `ContextNote` when the
## vault window's state moved.
func refresh_note(present := false) -> void:
	if _note_frame == null or _note == null or _tab != TAB_NOTE:
		return
	for c in _note_head.get_children():
		_note_head.remove_child(c)
		c.queue_free()
	_build_context_header(_note_head)
	_note.refresh(_module_subject())
	## PC-5 leftover (`PC_SHELL_PROPOSAL.md` 3.3 "Pop out"): the docked note can leave the panel for its own window,
	## which pops out to a second screen (the vault window is a `PopoutHost` window). Desktop only; shown only
	## while a note is docked, so a tab that says "no note" offers nothing to move.
	if not DccTheme.is_tablet() and app.vault_window.is_docked():
		var prow := HBoxContainer.new()
		prow.name = "NotePopRow"
		prow.alignment = BoxContainer.ALIGNMENT_END
		var pb := DccWidgets.action(prow, "Pop out" if PopoutHost.supported() else "Open in a window", note_pop_out)
		pb.name = "NotePopOut"
		pb.tooltip_text = "Opens this note in the vault window and, where the system allows, moves that window out of the main one for a second screen. The note keeps autosaving; this tab says where it went."
		DccWidgets.pad(_note_head, 8, 2, 8, 2).add_child(prow)
	if present and app.vault_window.is_docked():
		app.vault_window._refocus_editor.call_deferred()

## PC-5 leftover. The Note tab's **Pop out**: hands the docked editor back (saved first; a note that cannot be
## saved stays here with the reason, `release_dock()` says false), opens the same note in the vault window, and
## moves that window out of the main one when the platform can (`PopoutHost`), unless the setting already did.
## One editor throughout: the tab's frame releases it before the window takes it (`MISTAKES.md`, one writer).
func note_pop_out() -> void:
	var vw = app.vault_window
	if vw == null or not vw.is_docked():
		return
	var rel: String = vw.docked_path()
	if not vw.release_dock():
		return
	vw.open_note(rel)
	if PopoutHost.supported():
		await get_tree().process_frame
		if vw.visible and vw.is_embedded():
			PopoutHost.toggle(vw)

## PC-5. Whether the Note tab's editor holds text not yet on disk. Read by the probes.
func note_dirty() -> bool:
	return app != null and app.vault_window != null and app.vault_window.is_docked() and app.vault_window.dock_dirty()

## PC-6. Redraws the Ask tab: the panel header (the subject, the pin, the tabs) and the conversation,
## which `LlmAssistantWindow.present_in()` moves here without rebuilding it. While the conversation is
## in its own window ("Open in a window") the tab says so: closing that window brings it back. No button
## here does it, because the window is exclusive and a click on the dock would not reach one (measured
## in `_pc6ask_probe`, 2026-11-08). PC-7 (§3.6) made five context windows non-blocking; the
## assistant's window is not one of them (its list is the roster, the Place editor, the City viewer,
## Conflicts and Saved journeys), so this still holds. A no-op unless
## the Ask tab is the one shown. Called on every `_rebuild()` (the header follows the selection and
## the pin; the conversation, already here, is left alone) and by the assistant when its window
## closes. `present` (a tab switch, an open) also refreshes the conversation from the live app and
## puts the cursor in its input (`LlmAssistantWindow.present_in()`).
func refresh_ask(present := false) -> void:
	if _tab != TAB_ASK or _ask_frame == null:
		return
	for c in _ask_head.get_children():
		_ask_head.remove_child(c)
		c.queue_free()
	_build_context_header(_ask_head)
	var aw = app.get("assistant_window")
	if aw == null:
		return
	for c in _ask_body.get_children():
		if c.name == "AskInWindow":
			_ask_body.remove_child(c)
			c.queue_free()
	if not present and not aw.visible and aw.is_docked() and aw.get("_host") != null 			and (aw.get("_host") as Node).get_parent() == _ask_body:
		return
	if not aw.present_in(_ask_body, _ask_foot):
		var pad := DccWidgets.pad(_ask_body, 10, 10, 10, 10)
		pad.name = "AskInWindow"
		var col := VBoxContainer.new()
		col.add_theme_constant_override("separation", 6)
		pad.add_child(col)
		var l := DccTheme.label("The conversation is open in its own window. Close that window to bring it back here; a reply still running is stopped, as closing the window always does.", "text_secondary", DccTheme.FS_SMALL)
		l.name = "AskInWindowNote"
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.custom_minimum_size.x = 160
		col.add_child(l)

## PC-4. The header's name and one line of facts for the subject `subj`, as `[name, facts]`. Read
## fresh from the bridge; a subject the lists no longer hold names itself by kind and id rather than
## a neighbour. Never writes state.
func _subject_text(subj: Dictionary) -> Array:
	var kind := String(subj.get("kind", ""))
	var id := int(subj.get("id", -1))
	match kind:
		"settlement":
			var all: Array = bridge.settlements()
			if id >= 0 and id < all.size():
				var s: Dictionary = all[id]
				var fname := String(_faction_roster(int(s.get("faction", 0))).get("name", ""))
				var facts := "%s · pop %s" % [String(s.get("kind", "place")).capitalize(),
					_thousands(float(s.get("population", 0)))]
				if fname != "":
					facts += " · " + fname
				return [String(s.get("name", "(unnamed)")), facts]
		"faction":
			var r := _faction_roster(id)
			if not r.is_empty():
				return [String(r.get("name", "Faction %d" % id)), "Faction · %d settlements · %s" % [
					int(r.get("settlement_count", 0)), String(r.get("culture", "?")).capitalize()]]
		"conflict":
			var c := bridge.conflict_get(id)
			if not c.is_empty():
				var nm := String(c.get("name", ""))
				return [nm if nm != "" else "Conflict #%d" % id, "%s · %d–%s" % [
					String(c.get("kind", "")).capitalize(), int(c.get("start_year", 0)),
					str(int(c["end_year"])) if c.has("end_year") else "ongoing"]]
		"landmark":
			var lms: Array = bridge.landmarks()
			if id >= 0 and id < lms.size():
				var lm: Dictionary = lms[id]
				return [_landmark_shown_label(lm), "Landmark · %s" %
					String(lm.get("class", "")).capitalize()]
		"culture":
			var cs: Array = bridge.get_cultures()
			if id >= 0 and id < cs.size():
				var cr: Dictionary = cs[id]
				var fc := int(cr.get("faction_count", 0))
				return [String(cr.get("name", String(cr.get("key", "")).capitalize())),
					"Culture · %d faction%s" % [fc, "" if fc == 1 else "s"]]
		"label":
			var lb: Dictionary = bridge.label_get(id) if id >= 0 else {}
			if not lb.is_empty():
				var lt := String(lb.get("text", ""))
				return [lt if lt != "" else "(untitled label)", "Label · cell %d, %d" % [
					floori(float(lb.get("x", 0.0))), floori(float(lb.get("y", 0.0)))]]
		"poi":
			var pd: Dictionary = bridge.poi_get(id) if id >= 0 else {}
			if not pd.is_empty():
				return [_poi_title(pd), "%s · cell %d, %d" % [String(pd.get("kind_label", "Pin")),
					floori(float(pd.get("x", 0.0))), floori(float(pd.get("y", 0.0)))]]
		"icon":
			var ic: Dictionary = bridge.icon_get(id) if id >= 0 else {}
			if not ic.is_empty():
				return [_icon_title(ic), "Icon · %s" % _icon_family_label(String(ic.get("family", "")))]
	if kind == "":
		return ["Nothing selected", ""]
	return ["%s #%d" % [kind.capitalize(), id], _GONE_FACTS]

## PC-4. The header button factory: a `DccWidgets.chip()`, floored to the touch row on the tablet on
## both axes (`MISTAKES.md`, "Floor a control that a rebuild creates": this is built on every rebuild,
## after any fitter has run). Named, so a probe finds it by name rather than by text.
## IA-5. The ☆ / ★ header buttons drawn so far (one per header: Inspect, Note, Ask and Events each draw one). Held here
## because the headers are built into bodies the shell owns, not under this node, so `find_children` cannot reach them.
var _stars: Array = []

## IA-5. Re-reads every live ☆ / ★ header button against `DccApp.is_bookmarked`, so a toggle through any of the four
## doors shows in the header without a rebuild (the panel does not rebuild its Inspect, Note or Ask tab on a bookmark
## change). Freed buttons are dropped from `_stars`.
func refresh_bookmark_star() -> void:
	_stars = _stars.filter(func(b): return is_instance_valid(b) and not (b as Node).is_queued_for_deletion())
	for b in _stars:
		(b as Button).text = "★" if app.is_bookmarked(b.get_meta("subject", {})) else "☆"
	_refresh_sheet_star()

## IA leftover (X-16): the phone selection sheet's header ☆ (`DccShell.right_dock_star`, built only for the sheet). Visible
## only for a subject the bookmarks can hold (a `ContextNote.BINDABLE` kind), glyphed from `DccApp.is_bookmarked`, and
## given the subject as meta so its press toggles exactly what the sheet shows. A no-op off the phone (no such button).
func _refresh_sheet_star() -> void:
	var star: Button = app.right_dock_star if app != null else null
	if star == null or not is_instance_valid(star):
		return
	var subj := shown_subject()
	var ok := not subj.is_empty() and not _waiting_on and ContextNote.BINDABLE.has(String(subj.get("kind", "")))
	star.visible = ok
	star.set_meta("subject", subj.duplicate() if ok else {})
	star.text = "★" if ok and app.is_bookmarked(subj) else "☆"

## A small chip button for the Context header, named, with a tooltip; on the tablet it is at least the row height square
## so a finger can press it.
func _header_button(parent: Control, node_name: String, text: String, on_press: Callable,
		tip: String, accent := false) -> Button:
	var b := DccWidgets.chip(parent, text, on_press, accent, 7, 2)
	b.name = node_name
	b.tooltip_text = tip
	if DccTheme.is_tablet():
		var t := DccTheme.role_px("row_min_h")
		b.custom_minimum_size = Vector2(t, t)
	return b

## PC-4. The Context panel's header and tab strip, drawn at the top of the body on every rebuild
## (desktop and tablet only, `_panel_chrome()`):
##   row 1  ◀ ▶ (`DccApp.select_back()` / `select_forward()`, the selection history, §3.1), the
##          subject's name, then FOLLOWING or PINNED as the pin button (pin, or follow when pinned);
##   row 2  the subject's one line of facts;
##   banner while pinned and the selection is something else: "Selection is now X" with PIN TO IT
##          and FOLLOW (§3.3, flow F8);
##   tabs   the user's arrangement (PC-10, `_build_tab_strip()`): Inspect (PC-4), Ask (PC-6) and the
##          modules added, in strip order; Note (PC-5) is a core tab like Ask.
## Hiding the panel stays the dock's own collapse button and Window ▸ Context panel's check.
## Must never change `_context` or the selection: it only reads them.
func _build_context_header(body: Control) -> void:
	var tablet := DccTheme.is_tablet()
	var box := VBoxContainer.new()
	box.name = "ContextHeader"
	box.add_theme_constant_override("separation", 4)
	var pad := DccWidgets.pad(body, 10, 6, 10, 6)
	pad.add_child(box)
	var subj := _pin_subject if _pinned else shown_subject()
	var txt := _subject_text(subj)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 4)
	box.add_child(row)
	var can_back := app != null and not app._selection_back.is_empty()
	var can_fwd := app != null and not app._selection_forward.is_empty()
	var back := _header_button(row, "CtxBack", "◀", func(): app.select_back(),
		"Previous selection (Alt+←)")
	back.disabled = not can_back
	var fwd := _header_button(row, "CtxForward", "▶", func(): app.select_forward(),
		"Next selection (Alt+→)")
	fwd.disabled = not can_fwd
	var nm := DccTheme.label(String(txt[0]), "text_bright" if not subj.is_empty() else "text_dim",
		DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL)
	nm.name = "CtxName"
	nm.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	nm.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(nm)
	## IA-5 (G-13, proposal 3.3): ☆ Bookmark, one of the four doors to `DccApp.toggle_bookmark` (the Recent & bookmarks
	## module, the card's Bookmark row, Edit ▸ Bookmark the selection). Only for a subject the bookmarks can hold (a
	## `ContextNote.BINDABLE` kind); `refresh_bookmark_star()` re-reads the state after any door toggles it.
	if not subj.is_empty() and ContextNote.BINDABLE.has(String(subj.get("kind", ""))):
		var star_subj: Dictionary = subj.duplicate()
		var star := _header_button(row, "CtxBookmark", "★" if app.is_bookmarked(star_subj) else "☆",
			func() -> void: app.toggle_bookmark(star_subj), "Bookmark %s, or remove its bookmark. Saved in the world file." % String(txt[0]))
		star.set_meta("subject", star_subj)
		_stars = _stars.filter(func(b): return is_instance_valid(b) and not (b as Node).is_queued_for_deletion())
		_stars.append(star)
	var pin_btn: Button
	if _pinned:
		pin_btn = _header_button(row, "CtxPin", "PINNED", follow,
			"The panel is pinned to %s. Press to follow the selection again." % String(txt[0]), true)
	else:
		pin_btn = _header_button(row, "CtxPin", "FOLLOWING", func(): pin(),
			"The panel follows the selection. Press to pin it to what it shows now.")
		pin_btn.disabled = shown_subject().is_empty()
	if String(txt[1]) != "":
		var facts := DccTheme.label(String(txt[1]), "text_dim",
			DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_TINY)
		facts.name = "CtxFacts"
		facts.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		box.add_child(facts)
	## PC-6 (`PC_SHELL_PROPOSAL.md` 3.5 "Entry points": "Every Inspect page ... get Ask about this"). Inspect's header
	## only (the Ask tab already is the assistant), and only where the assistant exists in this build; a subject
	## the selection cannot name (a pinned one) is selected first, which `ask_about` does. Opens Ask with the
	## selection chip on; contacts nothing, since only Send does, through the gate.
	if _effective_tab() == TAB_INSPECT and not subj.is_empty() and app != null and app.bridge != null and app.bridge.llm_api:
		var ask_subj: Dictionary = subj.duplicate()
		_header_button(box, "CtxAskAbout", "ASK ABOUT THIS", func() -> void: app.ask_about(ask_subj),
			"Open Ask about %s. Nothing is sent until you press Send." % String(txt[0]))

	if _pinned and app != null and app.selection != _pin_subject:
		var banner := HBoxContainer.new()
		banner.name = "CtxBanner"
		banner.add_theme_constant_override("separation", 4)
		box.add_child(banner)
		var now := String(_subject_text(app.selection)[0])
		var bl := DccTheme.label("Selection is now %s" % now, "accent",
			DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_TINY)
		bl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		bl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		banner.add_child(bl)
		var to_it := _header_button(banner, "CtxPinToIt", "PIN TO IT", pin_to_selection,
			"Keep the panel pinned, now to %s." % now)
		to_it.disabled = app.selection.is_empty()
		_header_button(banner, "CtxFollow", "FOLLOW", follow,
			"Release the pin: the panel shows the selection and follows each new one.")

	_build_tab_strip(box)
	body.add_child(DccTheme.rule())

## PC-10 (§3.3, "Arranging the tabs"; Ruling DY "Tabs you arrange"). The tab strip: one tab per key of
## the user's arrangement (`DccApp.context_panel_modules()`) in its order, a module that does not fit
## the subject hidden (never removed, `ContextModules.fits()`), then `+`, which lists every tab and
## module with a check on the ones in the panel. Each tab:
##   press         shows it (`DccApp.open_context_tab()`);
##   right press   (or a press held `TAB_HOLD_MS`, the only path on touch) opens its menu: Move left,
##                 Move right, Open in a window (desktop only, §3.11), Remove (every tab but Inspect);
##   drag          onto another tab moves it to that tab's place (`set_drag_forwarding`).
## Inspect keeps the node name `CtxTabInspect` and Ask `CtxTabAsk` (the PC-4 and PC-6 probes find them);
## a module's tab is `CtxTab_<key>`. `+` sits outside `CtxTabs`, so the strip holds tabs only. Built on
## every rebuild, so each control is floored here on both axes on the tablet (`MISTAKES.md`, "Floor a
## control that a rebuild creates"). Must never write the arrangement except through `DccApp`.
func _build_tab_strip(box: Control) -> void:
	var tablet := DccTheme.is_tablet()
	var row := HBoxContainer.new()
	row.name = "CtxTabRow"
	row.add_theme_constant_override("separation", 4)
	box.add_child(row)
	var tabs := HFlowContainer.new()
	tabs.name = "CtxTabs"
	tabs.add_theme_constant_override("h_separation", 4)
	tabs.add_theme_constant_override("v_separation", 4)
	tabs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(tabs)
	var eff := _effective_tab()
	var subj := _module_subject()
	var keys: PackedStringArray = app.context_panel_modules()
	for key in keys:
		if key != TAB_INSPECT and key != TAB_ASK and key != TAB_NOTE and not ContextModules.fits(key, subj):
			continue
		var b := DccWidgets.segment(tabs, _tab_label(key), _on_tab_pressed.bind(key))
		b.name = _tab_node_name(key)
		b.tooltip_text = _tab_tip(key)
		b.set_meta("ctx_tab", key)
		DccWidgets.set_segment_on(b, eff == key)
		if tablet:
			var t := float(DccTheme.role_px("row_min_h"))
			b.custom_minimum_size = Vector2(maxf(b.custom_minimum_size.x, t), maxf(b.custom_minimum_size.y, t))
		b.gui_input.connect(_on_tab_input.bind(b, key))
		b.button_down.connect(_on_tab_down.bind(b, key))
		b.set_drag_forwarding(_tab_drag_data.bind(b, key), _tab_can_drop.bind(key), _tab_drop.bind(key))
	## Ruling GT, L2: the timeline's EVENTS tab, last, only while a ladder holds it. Not arranged (no hold menu, no drag):
	## its ✕ steps the ladder down to L1, as Esc and the strip's chevron do, which closes the tab.
	if _events_held():
		var eb := DccWidgets.segment(tabs, "EVENTS", func(): show_tab(TAB_EVENTS))
		eb.name = "CtxTabEvents"
		eb.tooltip_text = "Every timeline event in a table, opened from the timeline strip (All N events). The map stays live beside it; a row moves the year."
		DccWidgets.set_segment_on(eb, eff == TAB_EVENTS)
		var xb := DccWidgets.segment(tabs, "✕", func():
			if _events_held():
				_events_owner.go_down())
		xb.name = "CtxTabEventsClose"
		xb.tooltip_text = "Close the events table (the timeline steps down to its lanes; Esc does the same)."
		if tablet:
			var t := float(DccTheme.role_px("row_min_h"))
			for x in [eb, xb]:
				(x as Button).custom_minimum_size = Vector2(maxf((x as Button).custom_minimum_size.x, t), maxf((x as Button).custom_minimum_size.y, t))
	## FX-08c: the waiting list's tab, only while it is open, with its own ✕; not arranged either.
	if _waiting_on:
		var wb := DccWidgets.segment(tabs, "WAITING", func(): show_tab(TAB_WAITING))
		wb.name = "CtxTabWaiting"
		wb.tooltip_text = "Waiting list: your work that has no place in this world. The map stays live beside it."
		DccWidgets.set_segment_on(wb, eff == TAB_WAITING)
		var wx := DccWidgets.segment(tabs, "✕", close_waiting_list)
		wx.name = "CtxTabWaitingClose"
		wx.tooltip_text = "Close the waiting list. It stays under WORLD ▸ Generate."
		if tablet:
			var t := float(DccTheme.role_px("row_min_h"))
			for x in [wb, wx]:
				(x as Button).custom_minimum_size = Vector2(maxf((x as Button).custom_minimum_size.x, t), maxf((x as Button).custom_minimum_size.y, t))
	var add := DccWidgets.segment(row, "+", _open_add_menu)
	add.name = "CtxTabAdd"
	add.tooltip_text = "Add a tab: the modules this panel can show, each checked when it is already here. The arrangement is saved with your settings, never in the world file."
	add.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	if tablet:
		var t := float(DccTheme.role_px("row_min_h"))
		add.custom_minimum_size = Vector2(t, t)

## PC-10. A tab's label: the core tabs in capitals as PC-4 drew them, a module by its
## `DccMenus.CTX_MODULES` title in capitals.
func _tab_label(key: String) -> String:
	match key:
		TAB_INSPECT: return "INSPECT"
		TAB_ASK: return "ASK"
		"note": return "NOTE"
	return ContextModules._title(key).to_upper()

## PC-10. The tab's node name (see `_build_tab_strip()`).
func _tab_node_name(key: String) -> String:
	match key:
		TAB_INSPECT: return "CtxTabInspect"
		TAB_ASK: return "CtxTabAsk"
		TAB_NOTE: return "CtxTabNote"
	return "CtxTab_" + key

## PC-10. A tab's tooltip: the core tabs' PC-4 and PC-6 wording; a module's `DccMenus.CTX_MODULE_TIPS`
## text, which describes what the tab shows, plus how to arrange it.
func _tab_tip(key: String) -> String:
	match key:
		TAB_INSPECT: return "Inspect (Ctrl+1): the subject's facts. Every name selects it."
		TAB_ASK: return "Ask (Ctrl+3): the assistant, about the subject and the year shown. One conversation lasts the session."
		TAB_NOTE: return "Note (Ctrl+2): the subject's own note, edited in place. Autosaves; the vault window opens the same note with split view, backlinks and rename."
	return String(DccMenus.CTX_MODULE_TIPS.get(key, "")) + " Right-click it (or hold it) for Move, Open in a window and Remove; drag it to reorder."

## PC-10. How long a press on a tab is held before its menu opens. 500 ms is the shell's own hold
## (`radial_ring.gd` opens the cartwheel at 500 ms, `MAP_CONTEXT_SCOPE.md` §7.1), so a tab holds as the
## map does.
const TAB_HOLD_MS := 500

## PC-10. A tab's press shows it, unless the press was a hold that opened the tab's menu or the start of
## a drag (`_on_tab_down()`, `_tab_drag_data()` set the metas); either way the metas are cleared.
func _on_tab_pressed(key: String) -> void:
	var b := app.right_dock_body.find_child(_tab_node_name(key), true, false) as Button
	if b != null and (b.has_meta("_ctx_held") or b.has_meta("_ctx_dragging")):
		b.remove_meta("_ctx_held")
		b.remove_meta("_ctx_dragging")
		return
	app.open_context_tab(key)

## PC-10. A right press on a tab opens its menu; accepted, so the tab does not also activate.
func _on_tab_input(ev: InputEvent, b: Button, key: String) -> void:
	var mb := ev as InputEventMouseButton
	if mb != null and mb.pressed and mb.button_index == MOUSE_BUTTON_RIGHT:
		b.accept_event()
		_open_tab_menu(b, key)

## PC-10. A press starts the hold timer: still held after `TAB_HOLD_MS` and not dragging, the tab's
## menu opens and the coming release is swallowed (`_on_tab_pressed()`). The same gesture with a mouse
## and a finger, and touch's only way to the menu (it has no right press).
func _on_tab_down(b: Button, key: String) -> void:
	## By instance id, not a captured reference: a press usually rebuilds the strip before the timer
	## fires, and a lambda whose captured button was freed logs an error when it runs.
	app.get_tree().create_timer(TAB_HOLD_MS / 1000.0).timeout.connect(_on_tab_hold.bind(b.get_instance_id(), key))

## PC-10. The hold timer's end (`_on_tab_down()`): the tab, if it still exists, is still held and is not
## being dragged, so its menu opens and the coming release is swallowed.
func _on_tab_hold(id: int, key: String) -> void:
	var b := instance_from_id(id) as Button
	if b != null and b.is_pressed() and not b.has_meta("_ctx_dragging"):
		b.set_meta("_ctx_held", true)
		_open_tab_menu(b, key)

## PC-10. A tab's menu, under the tab: Move left, Move right, Open in a window (desktop only, and not for
## Ask, whose window is the assistant's own Open in a window), Remove (not on Inspect). A move that
## cannot happen (the first tab left) is disabled. Built on each open, so it reads the arrangement now.
func _open_tab_menu(b: Button, key: String) -> void:
	var keys: PackedStringArray = app.context_panel_modules()
	var at := keys.find(key)
	var pm := PopupMenu.new()
	pm.name = "CtxTabMenu"
	app.style_popup(pm)
	pm.add_item("Move left", 0)
	pm.set_item_disabled(pm.get_item_index(0), at <= 0)
	pm.add_item("Move right", 1)
	pm.set_item_disabled(pm.get_item_index(1), at < 0 or at >= keys.size() - 1)
	if ContextWindow.applies(app) and key != TAB_ASK and key != TAB_INSPECT and key != TAB_NOTE:
		pm.add_item("Open in a window", 2)
	if key != TAB_INSPECT:
		pm.add_item("Remove", 3)
	pm.id_pressed.connect(_on_tab_menu.bind(key, at))
	pm.popup_hide.connect(pm.queue_free, CONNECT_DEFERRED)
	app.add_child(pm)
	var r := b.get_global_rect()
	pm.popup(Rect2i(Vector2i(int(r.position.x), int(r.end.y)), Vector2i.ZERO))

## PC-10. `+`'s menu: Note and Ask, then the ten modules, each a check row ticked when it is
## in the panel. Picking an unticked row adds it at the end of the strip and shows it; a ticked one
## removes it. Inspect is not listed: it cannot be removed (a judgement in Ruling DY).
func _open_add_menu() -> void:
	var pm := PopupMenu.new()
	pm.name = "CtxAddMenu"
	app.style_popup(pm)
	var keys: PackedStringArray = app.context_panel_modules()
	var rows: Array = []
	for core in ["note", TAB_ASK]:
		if app.context_tabs().has(core):
			rows.append([core, "Note" if core == "note" else "Ask (assistant)"])
	for e in app.context_module_registry():
		rows.append([String(e["key"]), String(e["title"])])
	for i in rows.size():
		pm.add_check_item(String(rows[i][1]), i)
		pm.set_item_checked(i, keys.has(String(rows[i][0])))
		pm.set_item_tooltip(i, String(DccMenus.CTX_MODULE_TIPS.get(String(rows[i][0]), "")))
	pm.id_pressed.connect(_on_add_menu.bind(rows))
	pm.popup_hide.connect(pm.queue_free, CONNECT_DEFERRED)
	app.add_child(pm)
	var add := app.right_dock_body.find_child("CtxTabAdd", true, false) as Control
	var r := add.get_global_rect() if add != null else Rect2()
	pm.popup(Rect2i(Vector2i(int(r.position.x), int(r.end.y)), Vector2i.ZERO))

## PC-10. A tab menu's row `id` for tab `key` at strip position `at` (`_open_tab_menu()`'s ids).
func _on_tab_menu(id: int, key: String, at: int) -> void:
	match id:
		0:
			app.move_context_tab(key, at - 1)
		1:
			app.move_context_tab(key, at + 1)
		2:
			app.open_context_tab_window(key)
		3:
			if not app.set_context_module_shown(key, false):
				app.set_status("hint", DccMenus.CTX_MODULE_REFUSED, "text_ghost")

## PC-10. `+`'s row `id` of `rows` (`[key, title]`, `_open_add_menu()`): a tab in the panel is removed,
## any other is added and shown.
func _on_add_menu(id: int, rows: Array) -> void:
	var k := String(rows[id][0])
	if app.context_panel_modules().has(k):
		if not app.set_context_module_shown(k, false):
			app.set_status("hint", DccMenus.CTX_MODULE_REFUSED, "text_ghost")
	else:
		app.open_context_tab(k)

## PC-10. Drag source: a preview of the tab's label, and the payload `{"ctx_tab": key}`.
func _tab_drag_data(_at: Vector2, b: Button, key: String) -> Variant:
	b.set_meta("_ctx_dragging", true)
	b.set_drag_preview(DccTheme.label(b.text, "accent", DccTheme.FS_TINY))
	return {"ctx_tab": key}

## PC-10. A tab accepts another tab dropped on it.
func _tab_can_drop(_at: Vector2, data: Variant, key: String) -> bool:
	return data is Dictionary and (data as Dictionary).has("ctx_tab") \
		and String((data as Dictionary)["ctx_tab"]) != key

## PC-10. A tab dropped on tab `key` takes `key`'s place in the strip (`DccApp.move_context_tab()`).
func _tab_drop(_at: Vector2, data: Variant, key: String) -> void:
	var moving := String((data as Dictionary)["ctx_tab"])
	app.move_context_tab(moving, app.context_panel_modules().find(key))

## PC-10. A module tab's page, in a box named `CtxModule_<key>` where Inspect's page goes.
##
## The page sits in its own horizontally scrolling box (`CtxModuleScroll`), because a window's builder is
## laid out for the window's width: measured on the touch tablet at 1600x1000 (`_pc10modules_probe`),
## the City layout page's minimum width, folded up through the dock's scroll (whose horizontal axis is
## disabled, `MISTAKES.md` "Read a layout that overflows the screen"), widened the dock over most of the
## map. Here a wider page scrolls sideways inside the dock instead, and the dock keeps its width.
func _build_module_tab(body: Control, key: String) -> void:
	var pad := DccWidgets.pad(body, 0, 0, 0, 0)
	var sc := ScrollContainer.new()
	sc.name = "CtxModuleScroll"
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	sc.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	sc.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_theme_stylebox_override("panel", DccTheme.empty())
	pad.add_child(sc)
	var box := VBoxContainer.new()
	box.name = "CtxModule_" + key
	box.add_theme_constant_override("separation", 4)
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(box)
	build_module_into(box, key, _module_subject())

## PC-10. Runs module `key`'s builder (its `DccApp.context_module_registry()` entry, the one Callable
## both hosts call: this dock's tab and `context_module_window.gd`) into `box` for `subject` at the
## strip's year. A builder that drew nothing gets the module's `empty` sentence, never a blank tab.
## Returns false when `key` is not a registered module.
func build_module_into(box: Control, key: String, subject: Dictionary) -> bool:
	for e in app.context_module_registry():
		if String(e["key"]) == key:
			(e["builder"] as Callable).call(box, subject, int(app.tl_year()))
			## Controls only: a module's detached window host is a hidden `Window` child of `box`.
			if box.get_children().filter(func(c): return c is Control).is_empty():
				DccWidgets.note(box, String(e["empty"]))
			return true
	return false

## PC-10. The Here module's body (`context_modules.gd::build_here`): the Sample section this dock draws,
## filled at `subject`'s cell (a settlement's or a landmark's position) and then left as it is, or, with
## no subject, left live on the cursor exactly as Inspect's Sample is (`on_cursor_sampled()`). After a
## subject fill, or in a window, the dock's own live rows are put back, so a Here built for a subject or
## in a window never takes the cursor readout from the panel.
func build_here(parent: Control, subject: Dictionary) -> void:
	var keep := [_sample_pos, _sample_cell, _sample_elev, _sample_nearest, _sample_stale_note,
		_sample_rows.duplicate()]
	var in_window: bool = parent.has_meta("ctx_module_window")
	_build_sample(parent)
	var at := _subject_cell(subject)
	if at != Vector2.INF:
		_fill_sample(at.x, at.y, true, false)
	elif in_window:
		DccWidgets.note(parent, "Nothing is selected: the Context panel's Here tab reads the cursor live. Select a place or a landmark for this window to read it.")
	if at != Vector2.INF or in_window:
		_sample_pos = keep[0]
		_sample_cell = keep[1]
		_sample_elev = keep[2]
		_sample_nearest = keep[3]
		_sample_stale_note = keep[4]
		_sample_rows = keep[5]

## PC-10. The grid cell a subject sits on: a settlement's or a landmark's `x`, `y`; `Vector2.INF` for any
## other kind, a gone index or no subject (never a plausible (0, 0)).
func _subject_cell(subject: Dictionary) -> Vector2:
	var id := int(subject.get("id", -1))
	match String(subject.get("kind", "")):
		"settlement":
			var all: Array = bridge.settlements()
			if id >= 0 and id < all.size():
				return Vector2(float((all[id] as Dictionary).get("x", 0)), float((all[id] as Dictionary).get("y", 0)))
		"landmark":
			var lms: Array = bridge.landmarks()
			if id >= 0 and id < lms.size() and (lms[id] as Dictionary).has("x"):
				return Vector2(float(lms[id]["x"]), float(lms[id]["y"]))
	return Vector2.INF

## PC-4 (§3.3, "Every name is a link"). A key/value row like `_field()` whose value is a link that
## selects `kind`/`id` through `DccApp.select()`, the one selection path, so it honours the pin and
## the history. On the phone (`_panel_chrome()` false) it is exactly `_field()`, so the sheet's rows
## are unchanged (§3.11). Returns the value control.
func _link_field(parent: Control, label_text: String, value_text: String, kind: String, id: int,
		tooltip: String = "") -> Control:
	if not _panel_chrome():
		return _field(parent, label_text, value_text, tooltip)
	var tablet := DccTheme.is_tablet()
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", ROW_GAP)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	row.tooltip_text = tooltip
	var label_fs := DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL
	var l := DccTheme.label(label_text, "text_dim", label_fs)
	_field_label_fit(l, row, tooltip, _FIELD_LABEL_W)
	row.add_child(l)
	var b := _link(row, value_text, func(): app.select(kind, id),
		tooltip if tooltip != "" else "Select %s." % value_text, {"kind": kind, "id": id})
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.alignment = HORIZONTAL_ALIGNMENT_RIGHT
	## Expanded, so it can elide: a long name must not widen the dock (`_field()`'s value does the same).
	b.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	parent.add_child(row)
	return b

## PC-4. A link: a borderless button in the accent ink that runs `on_press` (a selection or a year
## move). `DccWidgets.text_button()`'s shape at the dock's row size. Two metas name what it does, so a
## probe can enumerate every link Inspect drew, press each one and check the outcome: `ctx_target`
## (the `{kind, id}` a selection link selects; set from `target`) and `ctx_year` (set by
## `_year_link()`). Floored to the touch row on the tablet.
func _link(parent: Control, text: String, on_press: Callable, tip: String,
		target: Dictionary = {}) -> Button:
	var tablet := DccTheme.is_tablet()
	var b := DccWidgets.text_button(parent, text, on_press)
	b.add_theme_font_override("font", DccTheme.mono(0))
	b.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL)
	b.add_theme_color_override("font_color", DccTheme.c("accent"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	## No ellipsis here: an overrun behaviour collapses a Button's minimum width to the ellipsis, and a
	## link beside a spacer then draws as a few pixels of "…" (measured: the year links and conflict
	## names in the first probe run were too small to hit). Callers that EXPAND the link set it.
	b.tooltip_text = tip
	b.set_meta("ctx_link", true)
	if not target.is_empty():
		b.set_meta("ctx_target", target)
	if tablet:
		b.custom_minimum_size.y = DccTheme.role_px("row_min_h")
	return b

## PC-4. A year link: moves the one year (`DccShell.tl_set_year(year, true)`, PC-2's one writer;
## `exact`, because a recorded year is a value and the strip's clamp would load the wrong snapshot).
func _year_link(parent: Control, year: int, text: String = "") -> Button:
	var b := _link(parent, text if text != "" else str(year), func(): app.tl_set_year(year, true),
		"Move the timeline to %d." % year)
	b.set_meta("ctx_year", year)
	return b

## PC-4. The settlement index holding `tid` in the live list, or -1. A conflict's anchor and a siege's
## besieged place are keyed on `tid` (Ruling AO), and a selection is an index.
func _settlement_index_of_tid(tid: int) -> int:
	var all: Array = bridge.settlements()
	for i in all.size():
		if int((all[i] as Dictionary).get("tid", -1)) == tid:
			return i
	return -1

## Sample panel's live path, called on every mouse motion over the viewport. Rewrites the
## coordinate rows, staleness footnote, Nearest, Elevation (also pushed to the collapsed dock via
## `app.set_dock_readout`) and every `SAMPLE_FIELDS` row **in place** from one `bridge.sample_cell()`
## read. No-op outside `CTX_SAMPLE`. Must never `_rebuild()` per motion event; the only rebuild is
## the first call before the Sample widgets exist.
func on_cursor_sampled(gx: float, gy: float, valid: bool) -> void:
	if _context != CTX_SAMPLE:
		return
	## PC-10: only the two tabs that draw the cursor readout read it (Inspect's Sample, and the Here
	## module with nothing selected); another module tab has no Sample rows, and rebuilding it on every
	## mouse motion would only redraw the same module.
	if _panel_chrome() and not (_effective_tab() in [TAB_INSPECT, "here"]):
		return
	if _sample_pos == null:
		## With the Pins palette as the page no Sample rows are ever built, so this branch ran on EVERY sample and rebuilt the
		## dock, freeing the palette's tiles: on touch the press that moves the pointer from the map onto a tile (the overlay's
		## MOUSE_EXIT is itself a sample) freed the tile before it received the press, and the first tile tap after touching the
		## map was lost (`_pinpalette_touch_probe` T6, 2026-12-06). Nothing to fill and nothing to rebuild for.
		if _palette_first():
			return
		_rebuild()
		return
	_fill_sample(gx, gy, valid)

## The Sample rows' fill for cell (`gx`, `gy`): the cursor's, from `on_cursor_sampled()`, or a subject's,
## from `build_here()` (PC-10's Here module, `readout` false: the collapsed dock's number stays the
## cursor's). Writes only into the `_sample_*` handles the last `_build_sample()` set.
func _fill_sample(gx: float, gy: float, valid: bool, readout := true) -> void:
	var coord := _coord_texts(gx, gy, valid)
	_sample_pos.text = coord[0]
	_sample_cell.text = coord[1]
	## §1.4's staleness gate, read once for the whole panel -- see
	## `SAMPLE_STAGE` for which row each stage owns, and which rows no stage
	## owns. `Position` and `Cell` above are the cursor's own reading and are
	## never gated.
	var stale := _stale_now()
	## §1.4's footnote, rewritten in place for the same reason `_set_row_tip()`
	## exists: staleness starts and stops without a dock rebuild, so a footnote
	## written once at build time would go on explaining dashes that had settled --
	## a stale sentence about staleness, which is the worst version of it.
	if _sample_stale_note != null:
		_sample_stale_note.text = _stale_footnote_text(stale)
		_sample_stale_note.visible = _sample_stale_note.text != ""
	## `readable`: false while a worker owns `world_gen` (a generation, landmark or
	## refine run). `_nearest_settlement_text` (`get_settlements`) and `sample_cell`
	## would each panic once per mouse-motion event (see `_rebuild()`'s gate), so
	## both are asked as "not on the map" -- the same dashes the rows show before a
	## first generate -- and the next motion after the run fills them in. The
	## coordinate rows above are the cursor's own reading and stay live. Never
	## widen this to skip the whole function: the rows would keep a stale cell.
	var readable := valid and not bridge.generating
	var nearest_why := _stale_reason("Nearest", stale)
	_sample_nearest.text = "—" if nearest_why != "" else _nearest_settlement_text(gx, gy, readable)
	_set_row_tip(_sample_nearest, _tip_with(_NEAREST_TIP, nearest_why))
	var cell: Dictionary = bridge.sample_cell(int(round(gx)), int(round(gy))) if readable else {}
	## `height` cannot be reported stale (see `SAMPLE_STAGE`), so this branch
	## never takes today -- written the same way as every other row so that a
	## stage added upstream of height gates the dock's one big number too,
	## instead of leaving it the single unguarded readout.
	_sample_elev.text = "—" if _stale_reason("Elevation", stale) != "" else _elevation_text(cell)
	## RD-11: live-updated in place for the same reason the rows above are --
	## a full `_rebuild()` on every mouse-motion event would be needless
	## churn, and the collapsed dock's one number is this same elevation
	## reading, not a stale one from the moment the dock last rebuilt.
	if app != null and readout:
		app.set_dock_readout("right", _sample_elev.text)
	for f in SAMPLE_FIELDS:
		var row: Label = _sample_rows.get(f["label"])
		if row == null:
			continue
		## The owning stage is stale, so the engine's answer for this cell is
		## from before the last edit: dashed rather than printed. The same rule
		## `_sample_field_text()` already applies to an absent key -- never a
		## real-looking number for something that is not a reading of the world
		## as it stands.
		var why := _stale_reason(f["label"], stale)
		var text := "—" if why != "" else _sample_field_text(f["key"], cell)
		row.text = text
		_set_row_tip(row, _tip_with(String(f["tip"]), why))
		## `text_ghost` is this dock's own "nothing behind this row" tone
		## (`_field`'s `reachable` argument). A row goes ghost when its
		## reading is genuinely absent for this world -- no civ layer, no
		## river network, flat ground, no boundary inside the search cap --
		## not when it is merely off-map.
		row.add_theme_color_override("font_color",
			DccTheme.c("text_ghost" if text.begins_with("—") else "text"))

## Called by `infrastructure_workspace.gd` when a road or sea-route row is
## clicked. `kind` is `"road"` or `"sea"` -- the two calls this dock's Route
## context actually has (`bridge.roads()` / `bridge.sea_routes()`).
func show_route(entry: Dictionary, kind: String) -> void:
	## PC-4: a route is not a selection; asking for it releases a pin and shows Inspect (`_show_reading()`).
	_show_reading()
	_context = CTX_ROUTE
	_route_entry = entry
	_route_kind = kind
	_rebuild()

## Called by this file's own `_on_map_clicked_river`, with one `river_at()`
## entity. Public so a future river list (an Infrastructure-style rows panel
## over `get_rivers()`) can drive the same context the way
## `infrastructure_workspace.gd` drives Route.
## Ruling AL: `app.gd::_wire_selection()` forwards `map_overlay`'s
## `landmark_selected` here. A `null` (a click that hit no landmark) changes
## nothing: `settlement_selected` for the same click has already set the
## context, and a second rebuild here would only repeat it.
##
## **PC-4:** the map's landmark pick is a producer of the one selection now
## (`app.gd::_wire_selection()` calls `DccApp.select("landmark", i)` when the click hit no settlement),
## so this direct path is reached only when the same click also hit a settlement (settlement wins the
## selection; the dock shows the landmark, as it always did). While the panel is pinned it changes
## nothing: the pin holds (§3.3). `_index` is the overlay's own index; the selection's id is the row's
## index in `bridge.landmarks()` (`landmark_index_of()`), so a pin can name it.
func on_landmark_selected(data: Variant, _index: int) -> void:
	if not (data is Dictionary):
		return
	if _pinned and _panel_chrome():
		return
	_context = CTX_LANDMARK
	_landmark = data
	_landmark_index = landmark_index_of(data)
	_rebuild()
	_show_on_phone()

## Edit-from-context: redraws the page of the subject already shown (a rename or a move just changed what it reads)
## WITHOUT presenting anything: `show_subject()` ends in `_show_on_phone()`, which opens the phone's right sheet over
## the map, and an edit made from a tap's chips must not pop that sheet up under the user's finger. A no-op when
## nothing selectable is shown.
func refresh_shown() -> void:
	if not shown_subject().is_empty():
		_rebuild()

## PC-4. The index in `bridge.landmarks()` of landmark row `data`, matched on its cell and kind (the
## overlay's own list can be filtered by the landmark filter, so its index is not the bridge's), or
## -1 when the live list holds no such row.
func landmark_index_of(data: Variant) -> int:
	if not (data is Dictionary):
		return -1
	var d: Dictionary = data
	var lms: Array = bridge.landmarks()
	for i in lms.size():
		var lm: Dictionary = lms[i]
		if int(lm.get("x", -1)) == int(d.get("x", -2)) and int(lm.get("y", -1)) == int(d.get("y", -2)) 				and String(lm.get("kind", "")) == String(d.get("kind", "")):
			return i
	return -1

## `map_overlay.gd::icon_selected`, forwarded by `app.gd::_wire_selection()` --
## `on_landmark_selected`'s twin for a drawn icon glyph. A `null` changes
## nothing, for the same reason.
func on_icon_selected(data: Variant, index: int) -> void:
	if not (data is Dictionary) or index < 0:
		return
	## PC-4: this direct path is reached only when the same click also hit a settlement or a landmark (which won the
	## selection; `app.gd::_wire_selection()` selects the icon itself otherwise), so it is a reading: it releases a pin
	## and shows Inspect (`_show_reading()`).
	_show_reading()
	_context = CTX_ICON
	_icon_index = index
	_icon_data = data
	_rebuild()
	_show_on_phone()

## The phone has no right dock on screen: its right dock is the edge-swipe
## right sheet (`MAP_CONTEXT_SCOPE.md` §8.1.5's "the edge-swipe inspector is
## its detail"), closed by default. A tap that selects a mark therefore has to
## open it, or the selection lands in a sheet nobody can see -- measured
## 2026-09-27 (`_poiclick_probe.gd`, 1080x2340 `--force-touch`): a landmark tap
## set this dock's context to Landmark and put nothing on screen. Desktop and
## tablet draw the dock already, so this is a no-op there.
func _show_on_phone() -> void:
	if _waiting_on:   # FX-08c: the list keeps the sheet and the map its room; the pick is selected all the same
		return
	if app != null and DccTheme.is_phone() and app.has_method("phone_show_right_sheet"):
		app.phone_show_right_sheet()

## Audit G-15 (2026-11-29; Ruling IK, IA-1 and Q9): `_show_on_phone()` for a tool's reading (Measure, Region). The
## tool is still armed and the next tap must land on the map, so the sheet opens at its peek
## (`phone_show_right_sheet(true)`), never full-screen over the map it measures. A no-op off the phone.
func _show_reading_on_phone() -> void:
	if app != null and DccTheme.is_phone() and app.has_method("phone_show_right_sheet"):
		app.phone_show_right_sheet(true)

## SP-4. Called by `civilization_workspace.gd::select_conflict`.
func show_conflict(id: int) -> void:
	_context = CTX_CONFLICT
	_conflict_id = id
	_rebuild()

## PC-4 follow-up. Shows culture `id` (an index into `bridge.get_cultures()`), reached only through
## `show_subject()` so that `DccApp.select("culture", id)` is its one producer. An index the engine's
## list does not hold is drawn as the "no culture" note by `_build_culture()`, never as a neighbour.
func show_culture(id: int) -> void:
	_context = CTX_CULTURE
	_culture_id = id
	_rebuild()

## Pins one `river_at()` entity as the dock's River context and rebuilds. Selection state
## only; the engine is not written.
func show_river(entity: Dictionary) -> void:
	_show_reading()  ## PC-4/PC-6: not a selection (`_show_reading()`).
	_context = CTX_RIVER
	_river = entity
	_rebuild()

## Called by `civilization_workspace.gd` when a faction row is clicked.
##
## `pair_with` is `GUI_GAP_REGISTER.md` **RL-01**. CIVIL ▸ Relationships lists
## one row per *pair* (`Aurelia ↔ Korrath — wary (−22)`) and every row called
## `show_faction(a)` — so a row claiming a pair opened one side of it, and any
## two consecutive rows sharing that side were a press with **no visible effect
## at all**: measured 5 of 15 rows dead on a real six-faction world. Naming the
## other party here does both halves of the fix. The dock draws the pair the
## row actually named, and pressing a different row always changes something,
## because the marked pair is part of what is drawn.
##
## **FH-1 (`FACTION_HUB_DESIGN.md` §4) moved Military rows away from here and
## FH-6 moved the Relationships pair rows after them**: CIVIL ▸ Relationships ▸
## Every pair now opens the hub's Relations tab with the other party marked
## (`open_faction_roster(a, "relations", other)`). `pair_with` stays for the
## callers that still address this card -- the map context card -- and the
## card's own "Open in Factions…" action forwards it to the hub.
func show_faction(faction_id: int, pair_with: int = -1) -> void:
	_context = CTX_FACTION
	_faction_id = faction_id
	_faction_pair = pair_with
	_rebuild()

## Called by `GlobalTools` on every point added to (or cleared from) the
## Measure chain. `mode` is one of `GlobalTools.MEASURE_MODES`' own ids and
## `result` is whichever engine dict that mode reads --
## `measure_result()` for Distance/Bearing, `measure_area()`,
## `measure_radius()`, `measure_vertical()` or `measure_section()` for the
## other four.
##
## **One context, not six.** All six are "the Measure tool is armed and has a
## reading"; a `CTX_MEASURE_AREA` and four siblings would each need their own
## title, their own readout branch and their own dispatch arm for what is one
## selection with six presentations.
func show_measure(result: Dictionary, mode: String = "distance") -> void:
	_show_reading()  ## PC-4/PC-6: not a selection (`_show_reading()`).
	_context = CTX_MEASURE
	_measure_result = result
	_measure_mode = mode
	_rebuild()
	## Audit G-15: on the phone this dock is a closed sheet, so a reading computed here was on no screen. Raised
	## only once there is a reading: an empty dict, or a distance/bearing chain with no leg yet, is the click
	## prompt, and would cover the map for nothing.
	if not result.is_empty() and not (result.has("segments") and (result["segments"] as Array).is_empty()):
		_show_reading_on_phone()

## Called by `GlobalTools` when a Region marquee commits -- `result` is
## `region_get()`'s own dict.
func show_region(result: Dictionary) -> void:
	_show_reading()  ## PC-4/PC-6: not a selection (`_show_reading()`).
	_context = CTX_REGION
	_region_result = result
	_rebuild()
	_show_reading_on_phone()  ## Audit G-15: see `show_measure`.

## Called by `app.gd` on a map click while the Wildlife debug view is drawn
## -- `rec` is `bridge.wildlife_region_at()`'s own dict, straight through.
## An empty dict is the reference's own `hideWildInfo()`: the click missed
## every marker, so the dock falls back to Sample rather than keeping a
## stale roster on screen.
func show_wildlife(rec: Dictionary) -> void:
	## A different region is a different roster, so the `N more` row closes.
	## Compared on `id`, not on the whole dict: the record carries floats and a
	## nested `guilds` array, and a re-click on the same marker must not fold a
	## roster the user has just opened.
	if int(rec.get("id", -1)) != int(_wildlife_region.get("id", -2)):
		_wildlife_show_all = false
	_wildlife_region = rec
	if not rec.is_empty():
		_show_reading()  ## PC-4/PC-6: not a selection (`_show_reading()`).
	elif _pinned and _panel_chrome():
		## PC-4: a Wildlife click that missed every marker clears the roster, never a pin.
		_rebuild()
		return
	_context = CTX_WILDLIFE if not rec.is_empty() else CTX_SAMPLE
	_rebuild()

## Called by `world_workspace.gd`, `tool_bar.gd` and `menus.gd` whenever
## something has changed the sculpt draft, and by this file's own stack rows --
## a stroke ending, a commit, a discard, an undo, a Select All. Never on a bare
## cursor move.
##
## **A plain rebuild, and no longer a context setter.** It used to assign
## `_context = CTX_SCULPT`, which made arming Sculpt replace whatever the dock
## was showing -- the shape the owner's 2026-09-03 ruling rejects, measured
## doing it with a settlement selected. Whether the Stamp stack draws is now
## `_tool_section()`'s answer, derived from the armed tool and the draft on
## every rebuild; see `TOOL_STAMPS` for the derivation and the measurement.
##
## Kept as a method rather than deleted, exactly as `leave_paint_context()`
## was: five files call it by name, and a redraw is what every one of them is
## actually asking for. `_build_sculpt` already read the stack fresh from the
## bridge on every `_rebuild()`, so this never carried data of its own the way
## `show_measure`/`show_region` do and nothing is lost by the change.
func show_sculpt_stack() -> void:
	_rebuild()

## Called from `app.gd`'s `_on_workspace_changed` when the new domain is not
## WORLD. Sculpt is a World-only tool (`world_workspace.gd`), and before the
## 2026-09-03 ruling this was the only thing that ever cleared the Stamp
## stack's context -- a visual sweep on 2026-08-20 found the dock stuck showing
## it in CIVIL and CARTOGRAPHY without it.
##
## **A plain rebuild now, because there is no context left to clear.**
## `_tool_section()` carries that same `id != "world"` condition as
## `TOOL_STAMPS`' own domain gate, so the section stops drawing on a domain
## switch by derivation rather than by a flag somebody has to remember to
## reset. Kept as a method for the reason `leave_paint_context()` is: `app.gd`
## calls it by name, and a redraw at a domain switch is what it is asking for.
##
## Settlement / route / faction / measure / region selections are still left
## untouched -- those stay meaningful across a domain switch (Inspect's own
## selection is wired domain-independently in `app.gd`'s `_wire_selection`).
func leave_sculpt_context() -> void:
	_rebuild()

## Called by `journey_planner_view.gd` when the JOURNEY tool arms -- hands
## this dock the delegate it draws the results panel through
## (`JOURNEY_PLANNER_SPEC.md` §8), rather than duplicating that rendering here.
## Mirrors `show_sculpt_stack()`'s own delegation shape (that one re-reads
## `bridge.sculpt_*` fresh each rebuild; this one re-reads `view`'s own cached
## compute result, since a fresh `jp_compute()` per rebuild would be a wasted
## boundary crossing on every unrelated `right_dock.gd` refresh).
##
## **Arms the appended Journey section; it does not claim `_context`.** Whatever
## the dock was showing -- a selected settlement, a route, a river -- is still
## showing after this call, with the plan below it. That is the owner's
## 2026-09-04 extension of the dock ruling; see `TOOL_JOURNEY`'s own doc for
## the measurement that caught this replacing the selection instead, and for
## the second half of that defect, which was in `build_results()`.
##
## The delegate is the only thing stored, exactly as `show_paint()` stores
## `_paint_ctx_layer`: *whether* the section draws is `_tool_section()`'s
## answer, derived from the armed tool and the domain on every rebuild.
## `Edit ▸ Undo history…` (`GUI_GAP_REGISTER.md` **ED-02**) -- claims this
## dock for the ledger. No data of its own: `_build_history` reads
## `bridge.undo_ledger()` fresh on every rebuild, the same shape
## `show_sculpt_stack()` uses, because the answer changes on every commit and
## a cached copy would be one more thing to invalidate.
func show_history() -> void:
	_show_reading()  ## PC-4/PC-6: not a selection (`_show_reading()`).
	_context = CTX_HISTORY
	_rebuild()

## Called after any revert, so the rows and the budget both move. A no-op
## unless History is the live context.
func refresh_history() -> void:
	if _context == CTX_HISTORY:
		_rebuild()

## Hands the dock the Journey Planner delegate (`journey_planner_view.gd`) and rebuilds so
## `_append_tool()` can draw its appended results section. Does not claim `_context`.
func show_journey(view: JourneyPlannerView) -> void:
	_journey_view = view
	_rebuild()

## Called by `journey_planner_view.gd` after every recompute, while the
## appended Journey section is actually on screen -- a no-op otherwise
## (Journey disarmed, or the domain switched away under it), so a recompute
## that lands after a disarm cannot force a redraw of a section that is gone.
##
## **Gated on `_tool_section()`, not on `_context`.** Since 2026-09-04 the
## planner does not own `_context` at all, and a selection can be live
## underneath it; asking the derivation is asking the one thing that decides
## whether `_append_tool()` will draw this section, so the two cannot drift.
func refresh_journey() -> void:
	if _tool_section() == TOOL_JOURNEY:
		_rebuild()

## Called by `journey_planner_view.gd` when the JOURNEY tool disarms --
## drops the delegate so the appended results section stops drawing, and
## leaves whatever the dock was *selecting* exactly where it was.
##
## **It no longer resets `_context` to `CTX_SAMPLE`, and that is the point of
## the conversion rather than an omission.** While Journey was a context,
## disarming it had to name a context to go back to, and Sample was the only
## honest answer -- which threw away a settlement/route/river selection the
## user had made before arming the planner. Now the selection was never
## touched on the way in, so there is nothing to restore on the way out.
##
## Unconditional, because `_tool_section()` has already stopped answering
## `TOOL_JOURNEY` by the time the disarm path reaches here in the domain-switch
## case (`_hide()` runs off `workspace_changed`), so a guard reading the
## derivation would skip the one clear that matters. Clearing a null field and
## rebuilding is idempotent.
func clear_journey() -> void:
	_journey_view = null
	_rebuild()

## Called by `world_workspace.gd`'s own `_on_tool_armed` when `"paint"` arms,
## and again after every layer switch / commit / discard / stroke release --
## the same "re-announce the current picture" cadence `show_sculpt_stack()`
## already uses, since this dock keeps no draft of its own to patch in place.
## `on_pick_value`, when given, is bound to a closure that knows the other
## four `Brush` fields this file cannot see; omitted (or an invalid
## `Callable`), the legend's rows still show swatch/label/count, just not a
## click-to-arm affordance -- see `_build_paint`.
##
## **Arms the appended Paint section; it does not claim `_context`.** Whatever
## the dock was showing -- a selected settlement mid-edit, a route, a river --
## is still showing after this call, with Paint below it. That is the owner's
## 2026-09-03 ruling; see `TOOL_PAINT`'s own doc for the measurement that
## caught this replacing the selection instead.
func show_paint(layer: String, on_pick_value: Callable = Callable()) -> void:
	if layer != "":
		_paint_ctx_layer = layer
	_paint_on_pick = on_pick_value
	_rebuild()

## Mirrors `leave_sculpt_context()` exactly -- called from `app.gd`'s
## workspace-switch handler for the same reason: Biome & Terrain Paint is a WORLD-only
## tool. Named `..._context` because that is what every call site already says.
##
## **A plain rebuild, because whether the section draws is `_tool_section()`'s
## answer and not a flag this could clear.** Kept as a method rather than
## deleted: `app.gd` calls it by name, and a redraw at a domain switch is
## exactly what it was asking for.
func leave_paint_context() -> void:
	_rebuild()

## `rdMode4()` rule 6: `domain==='CARTO' && tool==='inspect'`. Two call sites
## need this, and neither alone covers the rule -- `cartography_workspace.gd`'s
## `_on_any_tool_armed` (armed tool changes, but a domain switch fires no
## `tool_armed` of its own) and `app.gd`'s `_on_workspace_changed` (domain
## changes, but arming Inspect while already in CARTO fires no workspace
## change). Both are wired to call this only when both halves of the rule
## already hold.
##
## **This file re-checks them anyway now, and that sentence used to say it did
## not.** `_tool_section()` reads the same `armed_tool == "inspect" && domain
## == "cartography"` rule directly, so these two calls are re-announcements --
## a redraw at the moment the answer could have changed -- and not the thing
## that decides. Trusting the callers is what left the Paint section on screen
## after its tool disarmed: the rule had a third case neither caller covered.
func show_stops() -> void:
	_rebuild()

## Drops the ramp-stop *selection* -- the one piece of state this section owns
## that outlives a rebuild -- and redraws. Whether the section itself draws is
## `_tool_section()`'s answer, which already reads the same domain-and-tool rule
## both of this method's call sites check before calling it.
func leave_stops_context() -> void:
	if _stops_selected != -1:
		_stops_selected = -1
	_rebuild()

## Called by `cartography_workspace.gd`'s `_on_any_tool_armed` for both
## `"label"` and `"icon"` -- one section for both tools, matching §1.3's own
## right-dock title table (`ANNOTATION` names neither tool by itself) and
## `_append_tool()`'s single `TOOL_ANNO` branch.
func show_anno() -> void:
	_rebuild()

## Ruling FD: called by `cartography_workspace.gd` when the Pins tool arms and whenever its palette state changes from outside
## the palette (change mode begun or ended). A plain rebuild: the section is derived from `app.armed_tool` by `_tool_section()`.
func show_pins() -> void:
	_rebuild()

## The Pins section: the palette, built by the CARTO workspace that owns the tool and its state (one drop path, never a
## second copy here). A build without that workspace says so rather than drawing nothing.
func _build_pins(body: Control) -> void:
	## PP-6: the phone's palette is the phone tool sheet's body (`_build_poi_tool_options_row`), not a section of the
	## right sheet, which a tap on a placed pin opens over the map for its card.
	if DccTheme.is_phone():
		return
	var sec := DccWidgets.section(body, "Pins")
	for ws in app._workspaces:
		if ws.has_method("build_pin_palette"):
			ws.build_pin_palette(sec)
			return
	DccWidgets.note(sec, "This build has no pin palette.")

## Called when the Label/Icon tools disarm: a plain rebuild so the appended Annotation
## section (derived from `app.armed_tool` by `_tool_section()`) goes away. Holds no state.
func leave_anno_context() -> void:
	_rebuild()

## Called by `civilization_workspace.gd` on arming `"territory"`, on every
## faction re-pick while it stays armed, and after a commit/discard -- the
## live stats this shows (`civ_faction_territory_stats`) only change at
## commit, but re-announcing costs nothing and keeps this in step with
## whichever faction is actually armed.
func show_territory(faction_id: int) -> void:
	_terr_faction = faction_id
	_rebuild()

## Called when the Territory tool disarms: a plain rebuild so the appended Territory
## section goes away. The remembered `_terr_faction` is left alone; the tool section is derived.
func leave_territory_context() -> void:
	_rebuild()

## `rdMode4()` rule 7. Called by `infrastructure_workspace.gd::_push_way_draft()`
## whenever the Way or Route draft changes -- arm, every click, a way-type
## change, commit, discard, and the disarm that hands the tool back. `owner_tool`
## is `"way"`, `"route"` or `""`; the last is how neither-armed arrives and
## clears what this dock remembers.
##
## **Arms the appended Way section; it does not claim `_context`.**
## `show_paint()`'s shape exactly -- whatever the dock was showing is still
## showing, with the draft's readings below it.
##
## `points` is duplicated rather than aliased: `_way_points` is appended to in
## place on the next click, and a dock reading a live buffer would be a second
## owner of the caller's state.
func show_way(owner_tool: String, points: PackedVector2Array, kind_label: String) -> void:
	_way_owner = owner_tool
	_way_draft = points.duplicate()
	_way_kind = kind_label
	_rebuild()

## Drops the remembered draft without a rebuild -- the two world-replacement
## handlers in `setup()` rebuild once at the end of their own work, and this is
## called from inside both.
func _forget_way_draft() -> void:
	_way_owner = ""
	_way_draft = PackedVector2Array()
	_way_kind = ""

# -- Dispatch ---------------------------------------------------------------

## §6's own per-context header title, mirroring `DccWidgets.section()`'s title
## one call below it -- kept as one table here rather than a `match` inline in
## `_rebuild()` so a new `CTX_*` can't add a body section without this table
## reminding whoever adds it that the dock chrome needs the same name.
##
## **No row here for the seven `TOOL_*` sections, by ruling.** §1.3 gives each
## of them a right-dock title (`STAMP STACK`, `PAINT · BIOME`, `RAMP · STOPS`,
## `ANNOTATION`, `TERRITORY`, `WAY`, `JOURNEY — RESULTS`), and those titles are real -- they are drawn by each section's
## own `DccWidgets.section()` header inside the body, where an appended section
## puts its name. Putting one in this table instead is how the dock came to
## rename itself the moment a tool armed, which is the replacement the owner's
## 2026-09-03 ruling rejects. The header names the selection; the section names
## the tool; neither overwrites the other, and the header no longer moves at
## all when a tool arms or disarms.
const CTX_TITLES := {
	CTX_SETTLEMENT: "Settlement", CTX_ROUTE: "Route", CTX_RIVER: "River",
	CTX_FACTION: "Faction", CTX_MEASURE: "Measure", CTX_REGION: "Region select",
	CTX_WILDLIFE: "Ecoregion", CTX_HISTORY: "History", CTX_LANDMARK: "Landmark", CTX_ICON: "Icon",
	CTX_CONFLICT: "Conflict", CTX_CULTURE: "Culture", CTX_LABEL: "Label", CTX_POI: "Pin",
}

## Ruling FD: with the Pins tool armed and NOTHING selected the palette is the dock's page and comes first (the idle
## Sample readout alone is 800 px tall and would push it off the screen). A selection still wins, as the ruling says:
## a picked pin's page is drawn first and the palette appends below it. The one test `_rebuild` draws by and
## `on_cursor_sampled` skips its rebuild by, so the two cannot disagree about whether Sample rows exist.
func _palette_first() -> bool:
	var eff := _effective_tab() if _panel_chrome() else TAB_INSPECT
	return eff == TAB_INSPECT and _context == CTX_SAMPLE and _tool_section() == TOOL_PINS

## Tears the dock body down and redraws it: frees every child of `app.right_dock_body`,
## nulls the Sample live-update handles (`_sample_*`), then `_dispatch` (the selection), `_append_tool`
## (the armed tool) and `_append_layers`, in that order, and refreshes title and collapsed readout.
## **Never call it synchronously from a control's own signal handler or from a live colour-sample /
## drag handler** -- it frees the very widget emitting (picker, bar, slider); use
## `_rebuild.call_deferred()` or repaint in place (see `_on_stop_color_changed`).
func _rebuild() -> void:
	if app == null:
		return
	## Held by `hold_rebuilds()`: remember that one is owed and let `release_rebuilds()` pay it once.
	if _rebuild_hold > 0:
		_rebuild_held = true
		return
	## **While a worker owns the engine, draw nothing and say so.** `_dispatch`,
	## `_append_tool` and `_push_dock_readout` below all query `bridge.world_gen`
	## (`sample_cell`, `sculpt_get_globals`, `sculpt_stamp_count`), and the
	## generation / landmark worker holds that object mutably for the whole run, so
	## each query is a `Gd<T>::bind() failed, already bound` panic from the
	## extension (466 of them in one 100-frame run of the 2026-10-11 dockpanic
	## probe). `bridge.generating` is the gate every neighbour uses (`app.gd`,
	## `EngineBridge._gpu_read`). The request is remembered, not dropped:
	## `_flush_deferred_rebuild()` replays it when the run ends, and
	## `generation_finished` rebuilds unconditionally anyway.
	if bridge != null and bridge.generating:
		_rebuild_deferred = true
		return
	_rebuild_deferred = false
	var body := app.right_dock_body
	for child in body.get_children():
		body.remove_child(child)
		child.queue_free()
	_sample_pos = null
	_sample_cell = null
	_sample_elev = null
	_sample_nearest = null
	_sample_stale_note = null
	_sample_rows.clear()
	## PC-4: the Context panel's header and tab strip first (desktop and tablet; the phone's sheet
	## keeps its shipped form, `_panel_chrome()`). It reads `_context` and the pin, so it is built
	## from the same state `_dispatch()` draws.
	if _panel_chrome():
		_build_context_header(body)
	## The selection, then the armed tool below it, then Layers below that.
	## The order is the whole of the owner's ruling -- see `_append_tool()`.
	## PC-10: a module tab draws its module where Inspect's page goes; the armed tool and Layers still
	## append below it, so a tool armed while a module is open still answers (the ruling's order).
	var eff := _effective_tab() if _panel_chrome() else TAB_INSPECT
	var palette_first := _palette_first()
	if palette_first:
		_append_tool(body)
	elif eff != TAB_INSPECT and eff != TAB_ASK and eff != TAB_NOTE and eff != TAB_EVENTS and eff != TAB_WAITING:
		_build_module_tab(body, eff)
	else:
		_dispatch(body)
	if not palette_first:
		_append_tool(body)
	## **After** the dispatch, deliberately -- see `_append_layers()`.
	_append_layers(body)
	app.set_right_dock_title(_current_title())
	_refresh_sheet_star()
	_push_dock_readout()
	## The draft size this body was built for -- `_sculpt_draft_backstop()`'s
	## whole state. Recorded here rather than in `_build_sculpt`, because the
	## count decides whether that section is drawn AT ALL (`_tool_section()`'s
	## draft clause), so a rebuild that drew no stack still answered the
	## question and still has to say so.
	_sculpt_drawn_stamps = bridge.sculpt_stamp_count() if bridge != null else -1
	## PC-6: the Ask tab draws the same header above the conversation, so it follows this rebuild too.
	refresh_ask()
	## PC-5: so does the Note tab.
	refresh_note()
	## Ruling GT: and the timeline's EVENTS tab.
	refresh_events()
	_refresh_waiting_head()

## `_build_settlement` falls back to `_build_sample()` when its own data is
## missing (a settlement deselected out from under the dock) -- mirrored here
## so the header never claims a context the body didn't actually draw.
##
## **`CTX_JOURNEY` had the second clause here and no longer needs one.** The
## planner is an appended section since 2026-09-04 (`TOOL_JOURNEY`), so it
## cannot name this header at all; a missing `_journey_view` now means the
## section is simply absent, and the header goes on naming the selection.
##
## Reads `_context` only. `_tool_section()` deliberately cannot reach this -- see
## `CTX_TITLES`' own note directly above.
func _current_title() -> String:
	if _effective_tab() == TAB_WAITING:
		return "Waiting list"
	if _context == CTX_SETTLEMENT and _settlement_data == null:
		return "Sample"
	return String(CTX_TITLES.get(_context, "Sample"))

## RD-11: §6's own last line -- "elevation for Sample, layer dots for
## Layers, stamp count for the stack" -- is the right dock's collapsed
## primary readout, and `DccShell.set_dock_readout("right", …)` already
## exists for it, kept current whether or not the dock is actually
## collapsed (`dcc_shell.gd`'s own doc comment). `Workspace
## .push_dock_readout()` (overridden in `world_workspace.gd`) calls the left
## dock's equivalent; this dock never called the right-dock one at all. So this
## reads one honest number per context.
##
## **There is still no `Layers` arm, and after RD-10 that is a decision rather
## than an omission.** The owner's 2026-09-03 ruling made Layers an *appended
## section* (`_append_layers()`), not a context: a selected settlement keeps the
## dock and the layer rows arrive under it. Reporting layer dots collapsed would
## therefore mean overwriting the readout of whatever the selection is -- which
## is the replacement the ruling rejects, one line lower down. §6's "layer dots
## for Layers" is a line about a context this dock deliberately does not have.
##
## **The armed tool obeys the same rule, and the design says nothing further.**
## §6 lists one readout per context and the five tool sections are no longer
## contexts, so there is no delivered answer for "a settlement is selected AND
## Paint is armed" -- that pairing could not occur in the shape §6 was written
## for. Stated rather than guessed: **the selection's readout wins whenever
## there is a selection.** The tool's own figure fills only the slot the
## selection was never using -- the `_:` default, which is Sample, and the two
## arms that already fall back to it -- so a tool armed with nothing selected
## keeps reporting exactly what it reported before this change (painted cells,
## ramp-stop count, label/icon counts, claimed cells, stamp count, draft
## waypoints) and a tool armed
## *over* a selection cannot overwrite it. See `_fallback_readout()`.
##
## §6's "stamp count for the stack" is therefore still delivered, and is the
## one line of §6 that changed side: it used to be a context arm, and the Stamp
## stack stopped being a context on 2026-09-03 (`TOOL_STAMPS`). The number is
## the same one; what changed is that a selected settlement now keeps the
## readout while the stack is on screen beneath it.
func _push_dock_readout() -> void:
	if app == null:
		return
	app.set_dock_readout("right", _dock_readout_text())

## The readout when `_context` is carrying no selection of its own: the armed
## tool's own figure, else Sample's elevation. Two call sites, which is the
## point -- CTX_SETTLEMENT degrades to Sample when its data is missing
## (`_current_title()` mirrors that), so both have to give an armed tool the
## same slot or the readout would change on a deselect for no reason the reader
## could see. **It was three until 2026-09-04**: `CTX_JOURNEY` had the same
## degrade-to-Sample arm, and the planner is an appended section now, so its
## figure arrives through `TOOL_JOURNEY` below instead -- which is the same
## slot, reached by the same rule (*the selection's readout wins whenever there
## is a selection*), for one fewer context.
func _fallback_readout() -> String:
	match _tool_section():
		TOOL_PAINT:
			return ("%s cells" % _thousands(float(bridge.paint_painted_counts().get("total", 0)))) if bridge.has_world else "no world"
		TOOL_STOPS:
			var n := bridge.color_ramp().size() if bridge.ramp_api else 0
			return ("%d stop%s" % [n, "" if n == 1 else "s"]) if n > 0 else "no ramp"
		TOOL_ANNO:
			return "%d labels · %d icons" % [bridge.label_list().size(), bridge.icon_list().size()]
		TOOL_PINS:
			return "%d pins" % bridge.poi_list().size()
		TOOL_TERR:
			var stats := bridge.civ_faction_territory_stats(_terr_faction) if _terr_faction >= 0 else {}
			return ("%s cells" % _thousands(float(stats.get("claimed_cells", 0)))) if not stats.is_empty() else "no claim"
		TOOL_WAY:
			## The same figure the tool options bar reports, in each tool's own
			## noun -- `_tool_options_way()` says "waypoints", `_tool_options_
			## route()` says "stops", and a collapsed dock should not rename
			## what the bar beside it is already calling the thing.
			var pts := _way_draft.size()
			var noun := "waypoint" if _way_owner == "way" else "stop"
			return "%d %s%s" % [pts, noun, "" if pts == 1 else "s"]
		TOOL_JOURNEY:
			## `_tool_section()` answers `TOOL_JOURNEY` only with a non-null
			## delegate (its own third clause), so this cannot be reached
			## without one -- the same guarantee `TOOL_WAY` above relies on for
			## `_way_draft`. The plan's own one-line figure, not a second
			## opinion about it: `journey_planner_view.gd::readout_text()` is
			## the single reader of `_last_result` for this purpose.
			return _journey_view.readout_text()
		TOOL_STAMPS:
			## §6's own "stamp count for the stack", moved here verbatim from the
			## `CTX_SCULPT` arm it used to sit in. `sculpt_stamp_count()` rather
			## than `sculpt_list_stamps().size()`: the same number without
			## marshalling every stamp dictionary to ask for it.
			var n := bridge.sculpt_stamp_count()
			return ("%d stamp%s" % [n, "" if n == 1 else "s"]) if bridge.has_world else "no world"
	return _sample_elev.text if _sample_elev != null else "—"

## The one-line figure shown when the dock is collapsed, by the selection's context
## (settlement name, route/river length, faction, measure reading, cell/species counts, history
## depth). Reads the bridge and `_context` fields only; contexts with no figure of their own fall
## through to `_fallback_readout()`. Never writes state.
func _dock_readout_text() -> String:
	match _context:
		CTX_SETTLEMENT:
			if _settlement_data == null:
				return _fallback_readout()
			return String((_settlement_data as Dictionary).get("name", "—"))
		CTX_ROUTE:
			return _route_length_text(_route_entry.get("points", PackedVector2Array()))
		CTX_RIVER:
			## Length, matching CTX_ROUTE's own readout: the two contexts
			## describe the same kind of thing (a line on the map with a real
			## routed length) and a reader collapsing the dock should get the
			## same number from both.
			if _river.is_empty():
				return "no river"
			return DccUnits.format_adaptive(float(_river.get("km", 0.0)))
		CTX_FACTION:
			var culture := ""
			for f in bridge.get_factions():
				var d: Dictionary = f
				if int(d.get("id", -1)) == _faction_id:
					culture = String(d.get("culture", ""))
					break
			return ("%d · %s" % [_faction_id, culture.capitalize()]) if culture != "" else "faction %d" % _faction_id
		CTX_MEASURE:
			return _measure_readout()
		CTX_LANDMARK:
			return _landmark_shown_label(_landmark) if not _landmark.is_empty() else "no landmark"
		CTX_POI:
			var pdr: Dictionary = bridge.poi_get(_poi_index) if _poi_index >= 0 else {}
			return _poi_title(pdr) if not pdr.is_empty() else "no pin"
		CTX_ICON:
			return _icon_title(_icon_data) if not _icon_data.is_empty() else "no icon"
		CTX_LABEL:
			var lbr: Dictionary = bridge.label_get(_label_index) if _label_index >= 0 else {}
			return String(lbr.get("text", "")) if not lbr.is_empty() else "no label"
		CTX_CULTURE:
			var cn: String = String(_subject_text({"kind": "culture", "id": _culture_id})[0])
			return cn if _culture_id >= 0 and bridge.get_cultures().size() > _culture_id else "no culture"
		CTX_CONFLICT:
			var cf := bridge.conflict_get(_conflict_id)
			if cf.is_empty():
				return "no conflict"
			var cfn := String(cf.get("name", ""))
			return cfn if not cfn.is_empty() else "conflict #%d" % _conflict_id
		CTX_REGION:
			return ("%d cells" % int(_region_result.get("cell_count", 0))) if not _region_result.is_empty() else "no region"
		CTX_WILDLIFE:
			return ("%d species" % int(_wildlife_region.get("richness", 0))) if not _wildlife_region.is_empty() else "no ecoregion"
		CTX_HISTORY:
			var st := bridge.undo_stats()
			return "%d of %d reversible" % [int(st.get("depth", 0)), bridge.undo_ledger().size()]
		_:
			return _fallback_readout()

## Named rather than inlined in `_rebuild()` -- a `match` cannot be the tail
## statement of a lambda closed with `)` in this GDScript version, and this
## keeps `_rebuild()`'s teardown loop and this dispatch legible as two
## separate concerns anyway.
func _dispatch(body: Control) -> void:
	match _context:
		CTX_SETTLEMENT:
			_build_settlement(body)
		CTX_ROUTE:
			_build_route(body)
		CTX_RIVER:
			_build_river(body)
		CTX_LANDMARK:
			_build_landmark(body)
		CTX_ICON:
			_build_icon(body)
		CTX_LABEL:
			_build_label(body)
		CTX_POI:
			_build_poi(body)
		CTX_CONFLICT:
			_build_conflict(body)
		CTX_CULTURE:
			_build_culture(body)
		CTX_FACTION:
			_build_faction(body)
		CTX_MEASURE:
			_build_measure(body)
		CTX_REGION:
			_build_region(body)
		CTX_WILDLIFE:
			_build_wildlife(body)
		CTX_HISTORY:
			_build_history(body)
		_:
			_build_sample(body)

# -- The armed tool's appended section (`LARGE_ITEM_RULINGS.md`, 2026-09-03) --
#
# The owner's ruling on this dock, verbatim: *"Selection wins; the tool appends
# a section."* An armed tool adds its own section **below** whatever the dock is
# showing rather than replacing it -- the ruling's own reasoning being that
# "merging naively makes the dock flip away from a selected settlement the
# moment a tool arms". So this runs after `_dispatch()`, never instead of it,
# and touches neither `_context` nor the dock header.
#
# **This is not a second `_dispatch()`.** `_dispatch()` answers *what is
# selected* from `_context`, and exactly one of its arms draws. This answers
# *what is armed*, from `app.armed_tool` -- an independent question with an
# independent source; both answers are on screen at once, which is the whole
# point. `_append_layers()` below is the same shape with a one-valued question,
# and was this ruling's first worked example.
#
# **No selection is needed for a section to append.** `_dispatch()`'s default
# arm draws Sample, so a tool armed with nothing selected still gets its own
# section -- under the cursor readout, which is a useful pairing while painting
# rather than a fallback being tolerated.

## Which section `_append_tool()` will draw, or `""`. **`rdMode4()`'s own
## fall-through table (§1.2b) read live, and nothing else** -- rules 3
## (`label`/`icon`) and 4 (`territory`) are unconditional on the armed tool,
## rules 1 (`sculpt`) and 6 (`inspect`) also read the domain, rule 7
## (`way`/`route`) also reads the draft, and rule 8 (`journey`) reads the
## domain and the delegate. See the `TOOL_*` block at the top of
## this file for why this is derived rather than remembered.
##
## **One section at a time, which is the table's own shape**: `rdMode4()` is
## first-match-wins and returns a single mode, so a tool that matches two rules
## cannot draw two panels. The arms below are mutually exclusive on
## `app.armed_tool` anyway; only `TOOL_STAMPS`' draft clause is not keyed on
## the tool, and it is deliberately reached last so an explicitly armed tool
## always beats a draft left lying in the WORLD domain.
##
## `_rebuild()` therefore has to run on every tool change, which is why
## `setup()` connects `app.tool_armed` -- the five `show_*` calls cover the
## arms, but nothing covered a *disarm* that stayed inside the same domain.
##
## **Paint carries a domain condition §1.2b's own table does not give it**, and
## that is behaviour preservation rather than a new rule: `app.gd`'s
## `_on_workspace_changed` called `leave_paint_context()` on every switch away
## from WORLD, "Biome & Terrain Paint is a WORLD-only tool", and `armed_tool` survives a
## domain switch (nothing in the shell re-arms Inspect on one -- checked
## against every `arm_tool(` call site). Without this the Paint section would
## follow the still-armed tool into CIVIL, which is one thing the old code
## demonstrably did not do. Territory and Annotation get no such condition for
## the same reason in reverse: the old code never cleared them on a domain
## switch either, and rules 3 and 4 say not to.
func _tool_section() -> String:
	if app == null:
		return ""
	match app.armed_tool:
		"paint":
			return TOOL_PAINT if app.active_domain() == "world" else ""
		"territory", "territory_lasso":
			return TOOL_TERR
		"label", "icon":
			return TOOL_ANNO
		"poi":
			return TOOL_PINS
		"inspect":
			if app.active_domain() == "cartography":
				return TOOL_STOPS
		"way", "route":
			## Rule 7's own `wy().draft.length > 0`. **`_way_owner` must be the
			## tool that is armed right now**, not merely non-empty: arming Route
			## while a Way draft is live commits the way
			## (`infrastructure_workspace.gd::_on_infra_tool_armed`), and that
			## handler and this dock's own `tool_armed` rebuild are two
			## connections to one signal -- whichever runs first, this comparison
			## is what stops the committed way's points being drawn under the
			## Route tool for a rebuild.
			if _way_owner == app.armed_tool and _way_draft.size() > 0:
				return TOOL_WAY
		"journey":
			## Rule 8, in this port's own vocabulary -- see `TOOL_JOURNEY` for
			## why the condition is `armed_tool`/`active_domain()` rather than
			## §1.2b's `civCat === 'planner'`. Both halves are
			## `journey_planner_view.gd::_recompute_visibility()`'s own, so the
			## section is on screen exactly while the planner's panels are.
			##
			## **No `else` and no `return ""`, deliberately**: `"inspect"` above
			## does the same, and for the same reason. Journey armed while the
			## domain has moved to WORLD means the planner is hidden and a live
			## sculpt draft below is the honest answer, so this arm falls
			## through to the draft clause exactly as `"inspect"` does.
			if app.active_domain() == "civilization" and _journey_view != null:
				return TOOL_JOURNEY
	## Rule 1, and its draft clause -- see `TOOL_STAMPS`. Reached after the
	## `match` on purpose: the clause is not keyed on the armed tool at all, so
	## it cannot be an arm of a `match` over `app.armed_tool`. `sculpt` itself
	## is answered here too rather than in the `match`, so the tool half and the
	## draft half share one domain gate instead of stating it twice.
	if app.active_domain() != "world" or bridge == null:
		return ""
	if app.armed_tool == "sculpt" or bridge.sculpt_stamp_count() > 0:
		return TOOL_STAMPS
	return ""

## Draws the appended tool section for the one id `_tool_section()` answers (Paint, Stops,
## Annotation, Territory, Sculpt stamps, Way, Journey), below the selection `_dispatch()` drew. Called
## only from `_rebuild()`. It then appends the draft Commit/Discard controls described below, so
## an uncommitted draft keeps them whichever tool is armed.
func _append_tool(body: Control) -> void:
	var section := _tool_section()
	match section:
		TOOL_PAINT:
			_build_paint(body)
		TOOL_STOPS:
			_build_stops(body)
		TOOL_ANNO:
			_build_anno(body)
		TOOL_PINS:
			_build_pins(body)
		TOOL_TERR:
			_build_territory(body)
		TOOL_STAMPS:
			_build_sculpt(body)
		TOOL_WAY:
			_build_way(body)
		TOOL_JOURNEY:
			_build_journey(body)
	## An uncommitted draft keeps its own controls whatever else is armed.
	##
	## `_tool_section()` answers with exactly ONE id, and its `match` reaches
	## `paint`/`territory`/`label`/`icon` (and now `way`/`route`) before the
	## draft clause -- so arming any of those took Commit, Discard, Undo and
	## Redo away from a draft
	## the user had not committed. Worse than merely hidden: Paint draws its own
	## Commit/Discard in that slot, so the user was shown a Commit belonging to
	## a different draft.
	##
	## That is the owner's 2026-09-03 ruling breaking in the one place it most
	## matters ("nothing is yanked away, so no *is editing* signal is needed"),
	## and it is what HEAD already did before rule 1 was converted -- the stack
	## came from `_dispatch()` then, so it and the tool section were both on
	## screen. The disarm path was guarded and the arm-another-tool path was not.
	## Caught by a verifier, not by the conversion.
	if section != TOOL_STAMPS and _draft_stack_live():
		_build_sculpt(body)

## What `sculpt_stamp_count()` answered the last time `_rebuild()` ran, and
## `-1` before the first one. Read only by `_sculpt_draft_backstop()`.
var _sculpt_drawn_stamps := -1

## `EngineBridge.sculpt_draft_changed` -- the backstop for a draft that changes
## with nothing behind it that rebuilds this dock.
##
## **Connected `CONNECT_DEFERRED`, and gated, so the covered paths pay nothing.**
## `EngineBridge`'s seven mutators of `sculpt_stamp_count()` were re-walked on
## 2026-09-05: `sculpt_end_stroke`, `sculpt_delete_stamp`, `sculpt_undo`,
## `sculpt_redo`, `sculpt_commit`, `sculpt_discard` and
## `sculpt_restore_document`. Every shell caller of the first six already
## redraws this dock itself -- `_on_sculpt_stack_commit/discard/undo/redo` and
## `_on_stamp_delete` here, `tool_bar.gd`'s Commit and Discard chips, and
## `world_workspace.gd`'s `_on_sculpt_commit`, `_on_sculpt_discard` and
## `_sculpt_release`. The seventh has no shell caller at all (the load path
## restores the archive's draft inside the engine, so `app.gd` never calls it).
##
## A second rebuild on a covered path would be its own defect, so by the time
## the deferred call runs the explicit one has landed, the counts agree, and
## this returns having done nothing -- measured, not assumed:
## `_rdrefresh_probe.gd` counts `child_exiting_tree` on `right_dock_body` and
## holds every covered path to exactly one rebuild. Removing either the
## deferral or the count gate takes those paths to two.
##
## The uncovered creator is a direct `bridge.sculpt_*` call, which fires no
## `tool_armed` (`app.arm_tool()` early-returns when the tool is already armed)
## and calls nothing here. At HEAD that left the dock drawing `["SAMPLE"]` over
## a one-stamp draft with **zero** rebuilds, and the collapsed readout on "—".
##
## **The key is the draft's SIZE, not its arrangement.** A reorder or a
## hidden-toggle leaves the count where it was and this skips -- and neither
## needs it: `_on_stamp_move_up/down` and `_on_stamp_toggle_hidden` are the only
## ways to reach either, and both redraw directly. The count is what decides
## whether the section is on screen at all, which is the state this backstops.
func _sculpt_draft_backstop() -> void:
	if app == null or bridge == null:
		return
	## Never ask the engine for the count while a worker owns it (panic, see
	## `_rebuild()`'s gate). Nothing is lost: a generation replaces the draft with
	## the new world's, and `generation_finished` rebuilds the dock and re-records
	## `_sculpt_drawn_stamps`; a landmark pass leaves the draft alone and
	## `_flush_deferred_rebuild()` re-runs this check when it ends.
	if bridge.generating:
		_backstop_deferred = true
		return
	_backstop_deferred = false
	if bridge.sculpt_stamp_count() == _sculpt_drawn_stamps:
		return
	_rebuild()

## **Several rebuilds in one handler cost one** (6T 2026-12-15: every bottom-nav switch stalled about 2 s; counted on the PC, a
## domain pick rebuilt this dock four times in a row, 172 controls each: `leave_sculpt_context()`, `leave_paint_context()`,
## `show_stops()` or `leave_stops_context()`, then this dock's own `workspace_changed` handler, and each rebuild draws
## from the same state, so the last one alone is the one that shows). `hold_rebuilds()` and `release_rebuilds()` bracket the
## handler; the calls nest, and the one rebuild owed (if any call asked for one) runs when the outermost releases. A held
## rebuild is never dropped and the state each call sets is still set at once; only the redraw waits. Never hold across a frame.
var _rebuild_hold := 0
var _rebuild_held := false

func hold_rebuilds() -> void:
	_rebuild_hold += 1


func release_rebuilds() -> void:
	_rebuild_hold = maxi(0, _rebuild_hold - 1)
	if _rebuild_hold == 0 and _rebuild_held:
		_rebuild_held = false
		_rebuild()

## A `_rebuild()` / `_sculpt_draft_backstop()` that arrived while `bridge.generating`
## and was skipped. Cleared by the call that finally runs. Read only by
## `_flush_deferred_rebuild()`.
var _rebuild_deferred := false
## Set when `_sculpt_draft_backstop()` was skipped because `bridge.generating`; cleared when it next runs, and read by `_flush_deferred_rebuild()`.
var _backstop_deferred := false

## Replays what the `bridge.generating` gates skipped, once the worker has let go
## of the engine. Connected to `landmark_finished` and `landmark_refine_finished`
## in `setup()` (the two worker runs that do not go through `generation_finished`,
## whose handler already rebuilds). Does nothing when nothing was skipped or the
## engine is still owned; never rebuilds unprompted, so a normal run pays nothing.
func _flush_deferred_rebuild(_r: Variant = null) -> void:
	if bridge == null or bridge.generating:
		return
	if _rebuild_deferred:
		_rebuild()
	elif _backstop_deferred:
		_sculpt_draft_backstop()

## True while a sculpt draft is uncommitted and reachable -- the condition the
## draft clause in `_tool_section()` carries, named once so the two cannot
## drift. Domain-gated exactly as that clause is: a draft is world-domain work.
func _draft_stack_live() -> bool:
	if app == null or bridge == null:
		return false
	if app.active_domain() != "world":
		return false
	return bridge.sculpt_stamp_count() > 0

# -- Layers (`GUI_GAP_REGISTER.md` RD-10) -----------------------------------
#
# §6's `Layers` context -- "ordered list with visibility dot, name, opacity bar,
# blend mode; nested children under Terrain" -- built as an **appended section**
# and deliberately not as a `CTX_LAYERS`.
#
# That is the owner's 2026-09-03 ruling on this dock, verbatim
# (`LARGE_ITEM_RULINGS.md`): *"Selection wins; the tool appends a section."* The
# dock keeps showing the selected entity and the layer rows arrive **below** it.
# So there is no context constant, no `CTX_TITLES` row and no `_dispatch()` arm:
# every one of those would be the replacement the ruling explicitly rejects, and
# nothing is yanked away from a user mid-edit.
#
# Drawn while the CARTO domain is active, which is `show_stops()`'s own trigger
# (`rdMode4()` rule 6 reads the domain, not a selection). A settlement inspector
# open in WORLD has no use for the terrain raster's compositing order.
#
# **The editor is the left dock, not this.** `render_workspace.gd`'s
# `_build_layer_stack()` owns the opacity slider and the blend picker; this is
# §6's ordered list, so the two continuous values are readouts here and the two
# discrete ones -- visibility and order -- are live **on a row whose layer is
# actually drawing** (see `_relief_is_dark`, which folds the one row that can be
# inert). Two sliders over one `set_layer_stack` is the "two pickers over one
# concept" shape this shell has had to undo three times. Both halves read the
# engine fresh and both write through `EngineBridge.set_layer_stack`, whose
# `layer_stack_changed` signal rebuilds the other, so they cannot drift apart in
# either direction -- and `render_workspace.gd`'s ramp-strength slider emits that
# same signal when it crosses zero, so the fold below flips in both docks at
# once instead of going stale in whichever one the user is not looking at.

## Appends the 'Layers' section (the terrain raster's three categories, top drawn last) to whatever context the dock is showing, only for the Cartography domain and only when the engine has the layer-stack API and returns rows. It is an appended section, not a context, so it runs after the context dispatch. Colour relief is folded to a note when its ramp contributes nothing (`_relief_is_dark`). Opacity and blend are edited in the Cartography Layers panel, not here.
func _append_layers(body: Control) -> void:
	if app == null or bridge == null or not bridge.layer_stack_api:
		return
	if app.active_domain() != "cartography":
		return
	var rows: Array = bridge.layer_stack()
	if rows.is_empty():
		return
	var sec := DccWidgets.section(body, "Layers")
	for i in rows.size():
		_layer_row(sec, rows[i] as Dictionary, i, rows.size())
	DccWidgets.note(sec,
		"The terrain raster's three categories, top drawn last. Opacity and "
		+ "blend are set in Cartography - Layers; the dot and the order are live "
		+ "here.")
	if _relief_is_dark("colour_relief"):
		DccWidgets.note(sec,
			"Colour relief is folded to a name and a state because its ramp is "
			+ "contributing nothing: at Colour relief 0 the renderer skips the "
			+ "layer, so a dot, an opacity, a blend and an order over it would be four "
			+ "controls that move no pixel. Raise it in Cartography - Terrain "
			+ "appearance - Colour relief and the full row comes back here.")
	DccWidgets.action(sec, "Layer properties...",
		func(): app.select_domain_category("cartography", "Layers"))

## True only when this row is Colour relief **and the engine has said** its ramp
## strength is zero.
##
## `EngineBridge.appearance()` returns `{}` when the appearance API is missing,
## and an absent key is *unknown*, never `0.0` -- a build that cannot read the
## strength draws the full row, which is the honest fallback: a wrongly-folded
## row hides four working controls, where a wrongly-drawn one is only the state
## this dock shipped with.
##
## `<= 0.0` rather than `== 0.0`: `TUNABLE` clamps the value into `0.0..1.0`, so
## nothing below zero can reach here, but `composite`'s own gate is "contributes
## nothing" and this should not disagree with it over a sign.
func _relief_is_dark(id: String) -> bool:
	if id != "colour_relief" or bridge == null:
		return false
	var a: Dictionary = bridge.appearance()
	return a.has("ramp_strength") and float(a["ramp_strength"]) <= 0.0

## The folded row: the layer's name and its state, and nothing to operate.
##
## Deliberately still a row rather than an omission, for two reasons that are
## about the list and not about this layer. A user looking for Colour relief in
## the stack would find no trace of it at all -- the cost the fold has to pay,
## and paying it with a name is cheaper than paying it with silence. And the
## reorder buttons on the rows that remain step through the **engine's** stack
## positions, so a hidden row is still a position: Hillshade's Down would swap
## it with something the reader cannot see, which is a gesture whose result is
## invisible rather than absent.
func _dark_layer_row(parent: Control, label_text: String) -> void:
	var tablet := DccTheme.is_tablet()
	var fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 20
	row.tooltip_text = "Colour relief is not drawing: its ramp strength is 0, " \
		+ "so the renderer skips the layer entirely. Raise it in Cartography - " \
		+ "Terrain appearance - Colour relief and this row's dot, opacity, " \
		+ "blend and order come back."
	## The dash this shell uses for a field with no value, in the slot the
	## visibility dot occupies on a live row -- not the "off" glyph, which
	## would claim the layer had been hidden by hand.
	var mark := DccTheme.mono_label("—", "text_ghost", fs)
	if tablet:
		mark.custom_minimum_size.x = DccTheme.role_px("row_min_h")
	row.add_child(mark)
	var name_label := DccTheme.mono_label(label_text, "text_ghost", fs)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	row.add_child(name_label)
	row.add_child(DccTheme.mono_label("not drawing", "text_ghost", fs))
	parent.add_child(row)

## One row: dot, name, opacity bar, blend name, and the two reorder buttons
## WCAG 2.2 SC 2.5.7 requires beside the left dock's drag.
func _layer_row(parent: Control, d: Dictionary, index: int, count: int) -> void:
	## Read through `has()`, never `get(k, default)`: a row that arrived without
	## `visible` must not draw as a hidden layer, and one without `opacity` must
	## not draw an empty bar. Both are indistinguishable from the real thing.
	var missing: Array = []
	for k in ["id", "label", "visible", "opacity", "blend"]:
		if not d.has(k):
			missing.append(k)
	if not missing.is_empty():
		DccWidgets.note(parent, "Layer %d is unreadable - no %s." % [index, ", ".join(missing)])
		return

	var id := String(d["id"])

	## **Since Ruling IC (2026-11-28) `ramp_strength` ships at 0.3, so this fold now shows only after the user sets it to 0**; the
	## measurements below were taken at the old 0.0 default and still describe the dark state.
	## **Folded, not disclosed** -- the judgement this row was sent back for.
	##
	## `TerrainAppearance::ramp_strength` ships at `0.0` and `LayerStack::
	## composite` skips Colour relief whenever the ramp contributes nothing
	## (`None => continue`), so at the shipped default the dot, the opacity bar,
	## the blend readout and the two reorder buttons below are four live
	## controls over a layer that draws nothing. Measured windowed 2026-09-06,
	## `_rampstrength_probe.gd`, 192x121 grid over 400 km, seeds 1234 / 483920 /
	## 4242: hiding the layer, dropping it to opacity 0.25, switching it to
	## Multiply and moving it to the top of the stack each move **0 bytes** at
	## strength 0.00 (max channel delta 0), and 39.2-55.4 % of them at 0.35.
	##
	## Two honest end states, and this is the one taken: the four controls are
	## **removed** while the layer is dark, and what stays is the layer's name
	## and its state -- this shell's own "dash the field with its reason" idiom,
	## applied to a whole row instead of a field. Leaving them live and
	## explaining them in a note is what shipped before and is the one end state
	## this row must not have twice.
	##
	## The other end state -- a non-zero `ramp_strength` default, so the row
	## controls something the moment a user sees it -- was **not** taken here
	## and is reported rather than made: it is a `render.rs` change that moves
	## every new world's picture, and `appearance_tiers.rs` pins the current
	## value twice on purpose ("CA-02 must ship off", "the JS-parity path must
	## never enter the ramp"), so it needs an owner and a re-baseline, not a
	## shell edit.
	if _relief_is_dark(id):
		_dark_layer_row(parent, String(d["label"]))
		return

	var shown := bool(d["visible"])
	var tablet := DccTheme.is_tablet()
	var fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 20

	var dot := Button.new()
	dot.flat = true
	dot.focus_mode = Control.FOCUS_NONE
	dot.text = DccIcons.SYMBOLS["on"] if shown else DccIcons.SYMBOLS["off"]
	dot.add_theme_font_override("font", DccTheme.mono(0))
	dot.add_theme_font_size_override("font_size", fs)
	dot.add_theme_color_override("font_color",
		DccTheme.c("text") if shown else DccTheme.c("text_ghost"))
	dot.tooltip_text = "%s %s." % ["Hide" if shown else "Show", String(d["label"])]
	if tablet:
		dot.custom_minimum_size = Vector2(DccTheme.role_px("row_min_h"), DccTheme.role_px("row_min_h"))
	dot.pressed.connect(func(): _set_layer_key(id, "visible", not shown))
	row.add_child(dot)

	var name_label := DccTheme.mono_label(String(d["label"]),
		"text" if shown else "text_ghost", fs)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	name_label.tooltip_text = name_label.text
	name_label.mouse_filter = Control.MOUSE_FILTER_PASS
	row.add_child(name_label)

	## §6's "opacity bar" -- a readout, since the slider lives in the left dock.
	var opacity := clampf(float(d["opacity"]), 0.0, 1.0)
	var bar := ProgressBar.new()
	bar.show_percentage = false
	bar.min_value = 0.0
	bar.max_value = 1.0
	bar.value = opacity
	bar.custom_minimum_size = Vector2(44, 4)
	bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	bar.add_theme_stylebox_override("background", DccTheme.outline("border"))
	bar.add_theme_stylebox_override("fill",
		DccTheme.outline("accent" if shown else "text_ghost",
			"accent" if shown else "text_ghost", 0))
	bar.tooltip_text = "Opacity %.2f. Set it in Cartography - Layers." % opacity
	row.add_child(bar)

	var blend := DccTheme.mono_label(String(d["blend"]), "text_dim", fs)
	blend.tooltip_text = "Blend mode. Set it in Cartography - Layers."
	row.add_child(blend)

	_reorder(row, "Up", fs, tablet, index > 0, index, index - 1)
	_reorder(row, "Down", fs, tablet, index < count - 1, index, index + 1)
	parent.add_child(row)

## One Up/Down flat button of a layer row: disabled when `enabled` is false, and when pressed
## calls `_move_layer(from, to)` to move the layer one place in the stack. `fs`/`tablet` size it;
## it holds no state and writes the stack only through `_move_layer`.
func _reorder(parent: Control, text: String, fs: int, tablet: bool,
		enabled: bool, from: int, to: int) -> void:
	var b := Button.new()
	b.flat = true
	b.focus_mode = Control.FOCUS_NONE
	b.text = text
	b.disabled = not enabled
	b.tooltip_text = "Move this layer one place %s the stack." % text.to_lower()
	b.add_theme_font_size_override("font_size", fs)
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	if tablet:
		b.custom_minimum_size.y = DccTheme.role_px("btn_min_h")
	b.pressed.connect(func(): _move_layer(from, to))
	parent.add_child(b)

## One gesture, one key. An absent key means *unchanged* at the boundary, so the
## row carries its id and nothing else -- restating the values this dock only
## reads would let it overwrite an opacity the left dock had just set.
func _set_layer_key(id: String, key: String, value: Variant) -> void:
	var out: Array = []
	for r in bridge.layer_stack():
		var d: Dictionary = r
		var row := {"id": String(d.get("id", ""))}
		if String(d.get("id", "")) == id:
			row[key] = value
		out.append(row)
	_write_layers(out)

## The new order, sent as data -- the engine decides what the stack is and both
## docks are rebuilt from its answer. Nothing here reorders its own children.
func _move_layer(from: int, to: int) -> void:
	var ids: Array = []
	for r in bridge.layer_stack():
		ids.append(String((r as Dictionary).get("id", "")))
	if from < 0 or from >= ids.size() or to < 0 or to >= ids.size() or from == to:
		return
	var moved: String = ids[from]
	ids.remove_at(from)
	ids.insert(to, moved)
	var out: Array = []
	for id in ids:
		out.append({"id": id})
	_write_layers(out)

## 3 or 0 -- all three rows or none, nothing changed on a refusal. The repaint
## and the rebuild both hang off `layer_stack_changed`, which
## `EngineBridge.set_layer_stack` emits only on success, so a refusal costs
## exactly one warning and no redraw.
##
## Returns whether it was accepted. Nothing in this file reads that today; it is
## returned because otherwise the refusal branch's only effect is a log line and
## no probe can tell the two apart -- mutation testing scored `!= 3` SURVIVED
## while it returned `void`.
func _write_layers(rows: Array) -> bool:
	if bridge.set_layer_stack(rows) != 3:
		push_warning("Layers: the engine refused the stack; nothing changed.")
		return false
	return true

# -- Sample -------------------------------------------------------------

## Builds the Sample context (the default): cursor position and cell readout fields, elevation, the `SAMPLE_FIELDS` rows with their stale-stage reasons, and the nearest-settlement row. The `_sample_*` members it assigns are the live-updated labels that `on_cursor_sampled` fills, so it must run again after every dock rebuild.
func _build_sample(body: Control) -> void:
	var sec := DccWidgets.section(body, "Sample")
	var valid: bool = bridge.has_world
	_sample_pos = _field(sec, "Position", "—",
		("Cursor position in %s from the map's north-west corner, X then Y. " % DccUnits.suffix()) +
		"Printed to %d decimal%s for this world: a cell is %s across, and no " %
			[_coord_decimals(), "" if _coord_decimals() == 1 else "s", _cell_km_text()] +
		"reading in this port distinguishes two points inside one cell, so the " +
		"step shown is the largest power of ten that still fits inside one.",
		true, true)
	_sample_cell = _field(sec, "Cell", "—",
		"The raster index every other row in this panel is read at, X then Y. " +
		"Live once the cursor is over a generated map.", true, true)

	## `WorldState::field` through `metersPerUnit()`'s anchoring (1 - seaLevel maps to peak altitude).
	_sample_elev = _accent_readout(sec, "Elevation", "—",
		"Metres above sea level at the cursor cell. Negative below the waterline, " +
		"which is the honest reading for an ocean cell.",
		true)

	## §1.4's staleness gate. Read once for the whole panel -- `_stale_now()`
	## caches, but a dozen calls to it would still be a dozen dictionary lookups
	## per rebuild for one answer that cannot change between rows.
	var stale := _stale_now()
	for f in SAMPLE_FIELDS:
		var row_v := _field(sec, f["label"], "—",
			_tip_with(String(f["tip"]), _stale_reason(f["label"], stale)), false)
		## A reading with its reason ("— single-layer column", "transform (shear) · on it") is longer than the value column
		## at 150 % text size, and at 100 % on the tablet: it wraps to a second line rather than ending in an ellipsis
		## (OUTSTANDING "Text size leftovers", 2026-12-07). Two lines is the longest reading the engine writes
		## (measured by `tools/dock_value_wrap_drive.gd`); a third would still end in the ellipsis `_field` set. An
		## autowrapped Label's minimum width is tiny, like an ellipsised one, so the "pane width is an input" rule
		## above `_field` holds. Sample rows only: the other dock rows keep the one-line ellipsis they had.
		row_v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		row_v.max_lines_visible = 2
		_sample_rows[f["label"]] = row_v

	## "Nearest settlement" was this dock's single widest row -- and its value
	## changes on every mouse-move, which is what made the whole pane breathe
	## (see `_field()`). The label is shortened and its column narrowed so the
	## name and its distance both still fit inside the pane's own width instead
	## of pushing against it.
	var nearest_why := _stale_reason("Nearest", stale)
	_sample_nearest = _field(sec, "Nearest", "—",
		_tip_with(_NEAREST_TIP, nearest_why),
		valid and nearest_why == "", false, 60)

	## §1.4's footnote, verbatim: *"fields owned by stale stages read —"*. Until
	## now the reason a row dashed lived only in that row's tooltip, which is
	## hover-only and therefore absent on the tablet composition this same dock
	## serves -- so on a touch device a stale panel was a panel of em dashes with
	## no explanation anywhere on screen.
	##
	## **Drawn only while something actually is stale, and it names what.** The
	## prototype draws it unconditionally, and that is wrong for this panel rather
	## than a difference worth copying: the two rows immediately below it ("Route
	## cost", "E-W profile") dash permanently for reasons that have nothing to do
	## with staleness, and an always-on sentence about stale stages would be read
	## as their explanation. It also sits **above** them for the same reason --
	## directly under the rows it actually describes. See `_stale_footnote_text()`.
	_sample_stale_note = DccWidgets.note(sec, _stale_footnote_text(stale))
	_sample_stale_note.visible = _sample_stale_note.text != ""

	## §6's no-selection list has two more entries than the rows above, and
	## both were simply absent rather than disclosed (2026-08-20 menu-structure
	## audit). Drawn as permanently-dashed rows with their real reason, the
	## same shape every other unavailable field in this panel already takes.
	## The Journey Planner's own route-cost solver (`jp_plan`, per-leg, over a
	## chosen party and season) -- no per-cell traversal cost is computed or exposed.
	_field(sec, "Route cost", "—",
		"Not available at a single cell -- travel cost only has meaning for an " +
		"actual journey, with a party and a season. Plan a journey " +
		"(CIVIL ▸ Journey planner, ⇧J) for the real figure.", false)
	## Every input exists (a per-cell reader covers any cell), but there is no
	## call to fetch a whole row of cells at once, and one call per column per
	## mouse-move (1 000-4 000 crossings per frame at working resolution) is too
	## slow to draw live. A real gap in the native binding, not in the data.
	_field(sec, "E–W profile", "—",
		"Not available -- drawing an elevation profile across the row would need " +
		"reading every cell in it on every mouse move, which cannot be done " +
		"fast enough to keep live.", false)

	if not valid:
		DccWidgets.note(sec, "No world generated -- every field goes live once one exists.")
	elif bridge.sample_cell(0, 0).is_empty():
		## A `WorldSource::Loaded` world -- a legacy .zip, or a project saved
		## before Ruling AR (2026-09-24) -- has no substrate, so `sample_refs()`
		## returns nothing and the whole panel stays dashed. A project saved
		## since reopens complete and samples normally. Said out loud rather
		## than left looking broken.
		DccWidgets.note(sec,
			"This world was opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24), so it lacks the substrate " +
			"fields (crust, boundary type, resistance) the Sample panel reads. " +
			EngineBridge.REGENERATE_KEEPS_NOTE)

## `sample_cell()` omits a key whose backing data genuinely is not there, so
## every read here is `has()`-guarded and an absent key becomes an em dash --
## never `get(key, 0.0)`, which would report a real-looking zero for
## something that was never computed.
func _sample_field_text(key: String, cell: Dictionary) -> String:
	if cell.is_empty():
		return "—"
	if not cell.has(key):
		## The rock rows dash with the engine's reason rather than a bare dash:
		## a world with no column says why, and so does a column with no
		## second layer here.
		if key == "rock_beneath" and cell.has("rock_beneath_reason"):
			return "— %s" % String(cell["rock_beneath_reason"])
		if key in ["rock", "rock_beneath", "rock_strength", "rock_soluble", "regolith_m"] and cell.has("rock_reason"):
			return "— %s" % String(cell["rock_reason"])
		## Same idiom as the rock rows above: `sample_cell()` pairs an omitted
		## `stress`/`resistance`/`drainage` with a `<key>_reason` key rather
		## than leaving the dash unexplained.
		if key in ["stress", "resistance", "drainage"] and cell.has("%s_reason" % key):
			return "— %s" % String(cell["%s_reason" % key])
		return "—"
	match key:
		"slope_deg":
			return "%.1f° · n %.2f" % [float(cell["slope_deg"]), float(cell.get("slope_n", 0.0))]
		"aspect_deg":
			return "%s %.0f°" % [String(cell.get("aspect", "?")), float(cell["aspect_deg"])]
		"plate":
			return "%d · %s" % [int(cell["plate"]), String(cell.get("plate_type", "?"))]
		"boundary_type":
			return _boundary_text(cell)
		"resistance":
			return "%.3f" % float(cell["resistance"])
		"lithology":
			return String(cell["lithology"])
		"rock":
			var rock := String(cell["rock"])
			if cell.has("volcanic_setting"):
				rock += " · %s volcanic" % String(cell["volcanic_setting"])
			return rock
		"rock_beneath":
			## The engine sets the depth whenever it sets the unit; the guard is
			## for a dict that breaks that pairing, which then shows the name only.
			if not cell.has("rock_contact_depth_m"):
				return String(cell["rock_beneath"])
			## Depth first: the dock clips a long value, and the number is the
			## part a clipped rock name would otherwise take with it.
			return "%.0f m down · %s" % [float(cell["rock_contact_depth_m"]), String(cell["rock_beneath"])]
		"rock_strength":
			return String(cell["rock_strength"])
		"rock_soluble":
			return "%s · %s" % ["soluble" if bool(cell["rock_soluble"]) else "insoluble",
				String(cell.get("rock_permeability", "?"))]
		"regolith_m":
			var reg := float(cell["regolith_m"])
			return "0 m · bare rock" if reg == 0.0 else "%.1f m" % reg
		"temperature_c":
			return "%.1f °C" % float(cell["temperature_c"])
		"precipitation":
			return "%.2f" % float(cell["precipitation"])
		"drainage":
			return _drainage_text(cell)
		"biome":
			return String(cell["biome"]).capitalize()
		"soil":
			return "%.2f" % float(cell["soil"])
		"control":
			var owner := int(cell["control"])
			return "unclaimed" if owner <= 0 else "faction %d" % owner
	return "—"

## §6 asks for "boundary + distance" as one field. On a boundary cell the
## type is the reading and the distance is zero; off one the type raster is
## 0 ("none") everywhere, so the distance carries the information. An absent
## `boundary_dist_cells` means nothing was found inside the engine's own
## search cap -- reported as such rather than as a number.
func _boundary_text(cell: Dictionary) -> String:
	var kind := String(cell.get("boundary_type", "none"))
	if bool(cell.get("boundary", false)):
		return "%s · on it" % kind
	if not cell.has("boundary_dist_cells"):
		return "none within 96 cells"
	return "%s · %.1f cells" % [kind, float(cell["boundary_dist_cells"])]

## Sample row text for `cell["drainage"]` (one decimal), with `· order N` appended when
## `river_order` is present and positive. Expects `drainage` to exist (indexes it directly), so call
## it only with a non-empty `sample_cell()` dictionary.
func _drainage_text(cell: Dictionary) -> String:
	var flow := "%.1f" % float(cell["drainage"])
	if not cell.has("river_order"):
		return flow
	var order := int(cell["river_order"])
	return flow if order <= 0 else "%s · order %d" % [flow, order]

## Sample Elevation text: `"%.0f m"` of `elevation_m` plus ` · ocean`/` · lake`, or a dash
## when the cell is empty or has no elevation (never a plausible zero). Pure; reads the dictionary only.
func _elevation_text(cell: Dictionary) -> String:
	if cell.is_empty() or not cell.has("elevation_m"):
		return "—"
	var suffix := ""
	match String(cell.get("water", "")):
		"ocean": suffix = " · ocean"
		"lake": suffix = " · lake"
	return "%.0f m%s" % [float(cell["elevation_m"]), suffix]

# -- Settlement -----------------------------------------------------------

## Builds the Settlement context from `_settlement_data`: name, class, population, faction, coastal and capital rows, the garrison share at the Timeline cursor, a Water access row from `explain_settlement` (dashed with a reason when the world was opened rather than generated), Defensibility and Routes rows dashed as not available, the Actions group (Economy, Politics, Logistics) and the appended SettlementExtras sections. Falls back to `_build_sample` when no settlement is held.
func _build_settlement(body: Control) -> void:
	if _settlement_data == null:
		_build_sample(body)
		return
	var s: Dictionary = _settlement_data
	var sec := DccWidgets.section(body, "Settlement")
	## PC-4 leftover (PQ9, Ruling DY): Inspect's edit mode, desktop and tablet only (the phone's sheet keeps its
	## shipped rows, `PC_SHELL_PROPOSAL.md` 3.11). Off whenever another place is shown (`on_settlement_selected`).
	var editing := _panel_chrome() and _inspect_edit and _settlement_index >= 0
	if _panel_chrome():
		var eb := DccWidgets.action(sec, "Done editing" if editing else "Edit", func() -> void:
			## The DCC buttons take no focus, so a name still being typed has not lost focus and `focus_exited`
			## will not commit it: commit it here, before the page is rebuilt without the field.
			_commit_inspect_name()
			_inspect_edit = not _inspect_edit
			_rebuild())
		eb.name = "InspectEditToggle"
		eb.tooltip_text = ("Leave edit mode: the page reads the place again." if editing else
			"Edit this place's name, class, faction and walls here. Everything else stays in the Place editor window, which follows the selection.")
	if editing:
		_build_settlement_edit_rows(sec, s)
	else:
		_field(sec, "Name", String(s.get("name", "—")))
		_field(sec, "Class", String(s.get("kind", "—")).capitalize())
	_field(sec, "Population", str(int(s.get("population", 0))))
	if not editing:
		_settlement_faction_row(sec, int(s.get("faction", 0)))
		_settlement_sphere_rows(sec)
	_settlement_founded_rows(sec, s, editing)
	_field(sec, "Coastal", "yes" if s.get("coastal", false) else "no")
	_field(sec, "Capital", "yes" if s.get("capital", false) else "no")
	## MM-6/MM-8: this place's share of its faction's standing army, read at
	## the Timeline cursor like CIVIL ▸ Military (MILITARY_MANPOWER_SCOPE.md
	## §5.6-5.7). Fresh from the bridge, keyed by tid, for the reason Faith is.
	var cursor := bridge.get_civ_year()
	var gr := CivilizationWorkspace.garrison_row(
		bridge.civ_settlement_garrison(int(s.get("tid", 0)), cursor), cursor)
	_field(sec, "Garrison", String(gr["value"]), String(gr["why"]), bool(gr["ok"]), bool(gr["ok"]))

	var why: Dictionary = bridge.explain_settlement(_settlement_index)
	var water := _term_value(why, "water_access")
	## Two different absences, and the row used to blame the narrow one for
	## both (2026-09-01). An EMPTY `why` means this world was opened rather
	## than generated -- `project_bridge.rs` stores no explanations at all --
	## which is a whole-project fact, not "no water_access entry for this
	## cell". The per-cell sentence is still right when `why` has terms and
	## none of them is `water_access`.
	_field(sec, "Water access", water if water != "" else "—",
		"" if water != "" else
			("Suitability diagnostics are computed at generate time and the project "
				+ "format does not store them, so an opened "
				+ "project has none. Regenerate this world to get them back."
				if why.is_empty() else
			"This settlement's suitability terms carry no water_access entry for this cell."),
		water != "")
	## The siting model's suitability terms have no defensibility axis; gentle
	## slope and terrain form are the closest inputs but neither is labelled
	## defensibility.
	_field(sec, "Defensibility", "—",
		"Not scored -- this world's settlement-siting model has no separate " +
		"defensibility measure.", false)
	## Roads and sea routes are plain polylines with no settlement index, so
	## nothing associates a route with a particular settlement (tracked in
	## STRANDED_TOOLS.md row 11).
	## PC-4 leftover: the page now lists the roads that end here (`Roads from here`, below), found by
	## geometry because `bridge.roads()` carries no endpoint settlement; the row says so.
	if _panel_chrome():
		_field(sec, "Routes", "see Roads from here",
			"Roads and sea routes are not linked back to the settlements they connect, so the Roads from here " +
			"section lists the roads whose first or last point lies within two cells of this place (a judgement).", true)
	else:
		## The phone's sheet keeps its shipped rows (`PC_SHELL_PROPOSAL.md` 3.11): no roads section there.
		_field(sec, "Routes", "—",
			"Not available -- roads and sea routes are not linked back to the " +
			"settlements they connect.", false)

	## RD-03: all three destinations now exist, so these are live rather than
	## disabled placeholders. Economy opens `world_data_window`'s own Economy
	## tab, scoped by name (`WorldDataWindow.open(tab)`, mirroring
	## `DataManagerWindow.open(group)`'s "scope to X" shape) -- the uncapped
	## settlement/province/trade tables §6 itself points Economy at. Politics
	## reuses this same dock's own Faction context (`show_faction()`, already
	## wired from `civilization_workspace.gd`'s Roster and Territory rows) for
	## this settlement's faction. Logistics arms the Journey Planner tool
	## takeover (`app.open_journey_planner()` -> `journey_planner_view.open()`
	## -> `app.arm_tool("journey")`, `DCC_SHELL_SPEC.md` §4.5.4's 2026-08-19
	## addition) rather than opening a dialog.
	var actions := DccWidgets.group(sec, "Actions")
	DccWidgets.action(actions, "Economy", func(): app.open_world_data("Economy"))
	## PC-4: through the one selection path, so the history and a pin see it (was `show_faction()`).
	DccWidgets.action(actions, "Politics", func(): app.select("faction", int(s.get("faction", 0))))
	DccWidgets.action(actions, "Logistics", func(): app.open_journey_planner())
	## **`GUI_GAP_REGISTER.md` UM-02's launcher used to be a fourth action here
	## and is now the CITY LAYOUT section's own `open viewer ›` link**, which is
	## where `SettlementExtras.dc.html` draws it: that artboard's chip row is
	## exactly these three, and the viewer opens from beside the plan it opens.
	## One launcher in this panel, not two. It is still in **both** surfaces the
	## earlier note meant -- this dock and `PlaceEditorWindow`'s own Actions
	## section (the reference's `peCityOpen`) -- and still live regardless of
	## whether the town can be laid out, because the window itself explains a
	## refusal where a disabled control would imply a missing feature.

	## `SettlementExtras.dc.html`'s three appended sections, in the artboard's
	## order, each opened by its own `--div` rule. Its footnote is binding and
	## is the reason they are built on `body` rather than inside `sec`: *"the
	## four sections above are appended, not a replacement — the eight rows are
	## §1.11 unchanged. A section with no data is omitted, not drawn empty."*
	##
	## The one place this shell keeps something the artboard would omit is a
	## field whose absence has a **reason a reader can act on** — no belief
	## binding in this build, no diffusion run yet, an opened project that
	## never stored its suitability diagnostics. Those are dashed with that
	## reason rather than omitted, per `MISTAKES.md`'s standing rule; a section
	## with nothing to say and nothing to explain is genuinely not drawn.
	## PC-4: the Inspect page's history, conflicts and neighbours (§3.3, "A settlement shows"), every
	## name and year a link. Desktop and tablet only: the phone's sheet keeps its shipped rows (§3.11).
	if _panel_chrome():
		_build_settlement_history(body, s)
	_build_settlement_faith(body, s)
	_build_settlement_layout(body)
	_build_settlement_why(body, why)

## PC-4 leftover. True while Inspect's settlement page is in edit mode (`InspectEditToggle`). Cleared when
## another place is shown (`on_settlement_selected`), so edit mode never follows the selection onto a place
## the person did not choose to edit.
var _inspect_edit := false

## PC-4 leftover (PQ9, Ruling DY: "quick fields only"). Edit mode's four fields, each writing through the
## Place editor's own paths so there is ONE implementation of each edit and one refusal message:
## name (`civ_edit_settlement`, on Enter or focus loss, as the Place editor), class (the same call; class and the
## capital flag move together in the engine), faction (`PlaceEditorWindow.transfer_settlement`, which asks
## before it moves land and is not undoable, as that window's Polity row) and walls (`civ_edit_settlement`
## `walls`: -1 auto, 0 none, 1 fortified; the settlement record has no "fortified" flag, so Walls is the
## nearest real field, as PC-10's Military module found). After a write `place_changed` is emitted, which
## re-reads CIVIL and this page. The engine keeps no undo step for these edits (the Place editor's neither).
func _build_settlement_edit_rows(sec: Control, s: Dictionary) -> void:
	var idx := _settlement_index
	var tablet := DccTheme.is_tablet()
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	var l := DccTheme.label("Name", "text_dim", DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL)
	l.custom_minimum_size.x = _FIELD_LABEL_W
	row.add_child(l)
	var le := LineEdit.new()
	le.name = "InspectEditName"
	le.text = String(s.get("name", ""))
	le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	le.custom_minimum_size.y = float(DccTheme.role_px("btn_min_h")) if tablet else 0.0
	le.tooltip_text = "Rename this place. Press Enter, or click away, to apply."
	_edit_name_field = le
	_edit_name_idx = idx
	var commit := func(t: String) -> void:
		_commit_inspect_name()
	le.text_submitted.connect(commit)
	le.focus_exited.connect(func() -> void: _commit_inspect_name())
	row.add_child(le)
	sec.add_child(row)
	var kinds: Array = PlaceEditorWindow.KIND_ORDER
	var kc := DccWidgets.choice(sec, "Class", kinds.map(func(k): return String(k).capitalize()),
		maxi(0, kinds.find(String(s.get("kind", "town")))),
		func(i: int) -> void: _inspect_edit_apply(idx, {"kind": kinds[i]}),
		"The size class. A capital or metropolis is its polity's seat, so changing it also sets or clears the capital flag.")
	kc.name = "InspectEditClass"
	var facs: Array = bridge.get_factions()
	var ids: Array = []
	var labels: Array = []
	for f in facs:
		ids.append(int((f as Dictionary).get("id", 1)))
		labels.append("%d · %s" % [int((f as Dictionary).get("id", 1)), String((f as Dictionary).get("name", "?"))])
	if not ids.is_empty():
		var fc := DccWidgets.choice(sec, "Faction", labels, maxi(0, ids.find(int(s.get("faction", 1)))),
			func(i: int) -> void: app.place_editor_window.transfer_settlement(idx, int(ids[i]),
				func() -> void: app.place_editor_window.place_changed.emit(), true),
			"Moves the place to this faction, with its land (a metropolis, capital or city takes its whole province). Asks first; not undoable.")
		fc.name = "InspectEditFaction"
	var det: Dictionary = bridge.civ_settlement_details(idx)
	var walls := int(det.get("walls", -1))
	var wc := DccWidgets.choice(sec, "Walls", ["Auto", "No fortifications", "Fortified"],
		0 if walls < 0 else (1 if walls == 0 else 2),
		func(i: int) -> void: _inspect_edit_apply(idx, {"walls": (-1 if i == 0 else (0 if i == 1 else 1))}),
		"Auto lets the settlement's size and age decide; the other two override it.")
	wc.name = "InspectEditWalls"

## Ruling FO item 1, the founding year on the settlement page, beside the Faction row that says who holds the place
## in the year the timeline shows. **Unknown is a dash with its reason, never a stand-in year**: the key
## `founded` is absent from `get_settlements()` for an old save, a world made without `civ.founding_year`, or a
## place whose year the user cleared, and year 0 (present) is a real year. Read fresh from `civ_settlement_details`
## for the same reason Faith is read fresh: `_settlement_data` is a snapshot, and an edit must show at once.
## Viewing: on desktop and tablet the year is a link that moves the timeline there (`_year_link`); on the phone's
## sheet a plain row (`PC_SHELL_PROPOSAL.md` 3.11). The tooltip says when the place is not yet founded in the year
## the timeline shows. Editing: an Unknown/Set choice, then a year field only while Set (the Place editor's Age
## pattern); every write is `civ_edit_settlement`'s `founded` / `founded_clear`, all-or-nothing.
func _settlement_founded_rows(sec: Control, s: Dictionary, editing: bool) -> void:
	var det: Dictionary = bridge.civ_settlement_details(_settlement_index)
	var known: bool = det.has("founded")
	var year := int(det.get("founded", 0))
	var idx := _settlement_index
	if editing:
		var fc := DccWidgets.choice(sec, "Founded", ["Unknown", "Set"], 1 if known else 0,
			func(i: int) -> void:
				## Set starts at the year the timeline shows (the one year the user is looking at), so switching
				## over writes a real choice rather than an invented one.
				_inspect_edit_apply(idx, {"founded": bridge.get_civ_year()} if i == 1 else {"founded_clear": true}),
			"Unknown clears the founding year. Set starts from the year the timeline shows.")
		fc.name = "InspectEditFoundedMode"
		if known:
			var sb := DccWidgets.number(sec, "Year", -100000.0, 100000.0, 1.0, float(year),
				func(v: float) -> void: _inspect_edit_apply(idx, {"founded": int(v)}),
				"The year the place was founded; negative is before year 0. Negative years read as BC.")
			sb.name = "InspectEditFoundedYear"
		return
	if not known:
		_field(sec, "Founded", "—",
			"Unknown. A world made before founding years, or one made with them off, records none, and a place "
			+ "whose year was cleared has none. Edit the place to set it.", false)
		return
	var cursor := bridge.get_civ_year()
	var tip := "Founded in %s (year %d; year 0 is the world as generated)." % [app._tl_format_year(year), year]
	if cursor < year:
		tip += " It is not yet founded in the year the timeline shows (%s)." % app._tl_format_year(cursor)
	if not _panel_chrome():
		_field(sec, "Founded", app._tl_format_year(year), tip)
		return
	var row := HBoxContainer.new()
	row.name = "InspectFoundedRow"
	row.add_theme_constant_override("separation", ROW_GAP)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 22
	row.tooltip_text = tip
	var l := DccTheme.label("Founded", "text_dim", DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL)
	_field_label_fit(l, row, tip, _FIELD_LABEL_W)
	row.add_child(l)
	var b := _year_link(row, year, app._tl_format_year(year))
	b.name = "InspectFoundedLink"
	b.tooltip_text = tip + " Select to move the timeline there."
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.alignment = HORIZONTAL_ALIGNMENT_RIGHT
	sec.add_child(row)

## The name editor Inspect's edit mode drew, and the settlement index it was drawn for (a later selection must
## write to THAT place, not to whatever is shown by then).
var _edit_name_field: LineEdit = null
var _edit_name_idx := -1

## Commits the name editor's text when it differs from the engine's name for the place it was drawn for and is not
## blank. Called on Enter, on focus loss, by Done editing and before a selection change rebuilds the page. A blank
## or unchanged name writes nothing; a refusal is said on the status line by `_inspect_edit_apply`.
func _commit_inspect_name() -> void:
	if _edit_name_field == null or not is_instance_valid(_edit_name_field) or _edit_name_idx < 0:
		return
	var all: Array = bridge.settlements()
	if _edit_name_idx >= all.size():
		return
	var t := _edit_name_field.text
	if t.strip_edges() == "" or t == String((all[_edit_name_idx] as Dictionary).get("name", "")):
		return
	var idx := _edit_name_idx
	_edit_name_field = null
	_inspect_edit_apply(idx, {"name": t})

## One quick-field write: the engine call all-or-nothing, a refusal said on the status line (never left showing a
## value the engine refused), then `place_changed` so CIVIL, the Place editor and this page re-read. Returns whether
## the engine accepted it.
func _inspect_edit_apply(idx: int, fields: Dictionary) -> bool:
	if idx < 0:
		return false
	if not bridge.civ_edit_settlement(idx, fields):
		app.set_status("hint", "Edit refused — a value was outside the engine's own vocabulary.", "accent")
		_rebuild()
		return false
	app.place_editor_window.place_changed.emit()
	return true

## PC-4 (§3.3, "A settlement shows": "its political history as dated periods, each with its holder
## and a 'go to' year; the conflicts fought over it, its nearest neighbours"). Three sections, each
## from a call the shell already makes: `civ_settlement_ownership_periods(tid)` (the Place editor's
## Political history tab draws the same periods), `conflicts_touching_settlement(tid)` (SP-5) and the
## live settlement list. Every holder, conflict and neighbour selects; every year moves the timeline.
## The section's node is `INSPECT_HISTORY_NODE`, which Story ▸ Political history of the selection
## scrolls to (`focus_section()`). Its last row opens the Place editor's full tab, so the window's
## stacked bar and population trajectory stay one click away (`MISTAKES.md`, "Delete a surface": the
## shipped form of that Story row opened the tab directly).
func _build_settlement_history(body: Control, s: Dictionary) -> void:
	var tid := int(s.get("tid", 0))
	var idx := _settlement_index
	var sec := DccWidgets.section(body, "Political history")
	sec.name = INSPECT_HISTORY_NODE
	var periods: Array = bridge.civ_settlement_ownership_periods(tid)
	if periods.is_empty():
		DccWidgets.note(sec, "No recorded ownership history yet: it is derived from the recorded "
			+ "years (CIVIL ▸ Timeline). Record a year, or run a collapse/recovery simulation.")
	for p in periods:
		var pd: Dictionary = p
		var fid := int(pd.get("faction_id", 0))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", ROW_GAP)
		sec.add_child(row)
		var y0 := int(pd.get("start_year", 0))
		_year_link(row, y0)
		row.add_child(DccTheme.label("–", "text_dim", DccTheme.FS_SMALL))
		if bool(pd.get("current", false)):
			row.add_child(DccTheme.label("present", "text_dim", DccTheme.FS_SMALL))
		else:
			_year_link(row, int(pd.get("end_year", y0)))
		row.add_child(DccTheme.spacer())
		var fname := String(_faction_roster(fid).get("name", ""))
		if fid > 0 and fname != "":
			_link(row, fname, func(): app.select("faction", fid), "Select %s." % fname,
				{"kind": "faction", "id": fid})
		else:
			## Faction 0 is the engine's "unclaimed" sentinel (see `_settlement_faction_row()`).
			row.add_child(DccTheme.label("unclaimed" if fid <= 0 else "faction %d" % fid,
				"text_ghost", DccTheme.FS_SMALL))
	_link(sec, "Full history in the Place editor…",
		func(): app.place_editor_window.open_for_tab(idx, "political"),
		"Opens the Place editor's Political history tab: the ownership bar and the population trajectory.")

	## PC-4 leftover (§3.3, "its roads"): the same road rows the Routes module draws, from the one helper.
	app.context_modules_obj().roads_section(body, Vector2(float(s.get("x", 0)), float(s.get("y", 0))), "InspectRoads")

	var conflicts: Array = bridge.conflicts_touching_settlement(tid)
	var csec := DccWidgets.section(body, "Conflicts here" if conflicts.is_empty() else
		"Conflicts here · %d" % conflicts.size())
	if conflicts.is_empty():
		DccWidgets.note(csec, "No conflict is attached to this place or its province.")
	for c in conflicts:
		var cd: Dictionary = c
		var cid := int(cd.get("id", -1))
		var cn := String(cd.get("name", ""))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", ROW_GAP)
		csec.add_child(row)
		_link(row, cn if cn != "" else "Conflict #%d" % cid, func(): app.select("conflict", cid),
			"Select this conflict.", {"kind": "conflict", "id": cid})
		row.add_child(DccTheme.spacer())
		_year_link(row, int(cd.get("start_year", 0)))

	var all: Array = bridge.settlements()
	var near: Array = []
	for i in all.size():
		if i == idx:
			continue
		var o: Dictionary = all[i]
		var dx := float(o.get("x", 0)) - float(s.get("x", 0))
		var dy := float(o.get("y", 0)) - float(s.get("y", 0))
		near.append([dx * dx + dy * dy, i])
	near.sort_custom(func(a, b): return float(a[0]) < float(b[0]))
	var nsec := DccWidgets.section(body, "Nearest neighbours")
	if near.is_empty():
		DccWidgets.note(nsec, "This is the only settlement in the world.")
	## Three: a labelled judgement (PC-4, 2026-11-08). The proposal names "its nearest neighbours"
	## and no count; three reads at a glance and keeps the page short.
	for e in near.slice(0, 3):
		var j := int(e[1])
		var o: Dictionary = all[j]
		var km := sqrt(float(e[0])) * _cell_km()
		_link_field(nsec, DccUnits.format_adaptive(km) if km > 0.0 else "—",
			String(o.get("name", "(unnamed)")), "settlement", j,
			"Select %s, straight-line distance between the two cells." % String(o.get("name", "")))

## `05-right-dock-and-bars.md` §1.11's `placeRows` gives this row as *"the
## owning faction name"*. It printed `str(int(s["faction"]))` -- a bare index --
## until 2026-09-05, so the dock answered `3` to a question about a name while
## `_build_faction()`, further down this same file, already had the roster entry
## that carries one.
##
## Read through `_faction_roster()`, the lookup `_build_faction` and
## `_build_territory` already share, rather than a third copy of the same loop.
## `get_factions()` enumerates `1..roster.len` (`cartalith-godot/src/lib.rs`,
## `fn get_factions`), so `0` is never an entry there and never a name.
##
## Two absences, dashed apart rather than folded together, because they have
## different answers:
##
## - **`faction <= 0` is unclaimed.** `Continent::faction`'s own doc in
##   `cartalith-civ/src/lib.rs` states the sentinel -- *"or `0` for
##   unclaimed"* -- and `_sample_field_text()`'s own `"control"` arm in this
##   file already renders `owner <= 0` as `unclaimed`. The word is borrowed
##   from there so a settlement and a sampled cell do not describe the same
##   state two ways.
## - **A positive id with no roster row** is a stale selection or a world that
##   has not generated a civilisation yet, which is the same sentence the four
##   `_build_faction` rows already carry for the same miss.
func _settlement_faction_row(sec: Control, faction_id: int) -> void:
	if faction_id <= 0:
		## The engine reports faction 0 as its "unclaimed" sentinel.
		_field(sec, "Faction", "—",
			"This settlement is not claimed by any faction. " +
			"Generate or extend territory to give it an owner.", false)
		return
	var roster := _faction_roster(faction_id)
	var fname := String(roster.get("name", ""))
	if fname == "":
		## The settlement's faction id has no matching entry in the faction
		## roster -- an owner outside the roster, not an absent one.
		_field(sec, "Faction", "—",
			("This settlement's owning faction (id %d) is not in the faction " +
				"list -- its owner exists but cannot be named here.") % faction_id,
			false)
		return
	## PC-4 (§3.3, "Every name is a link"): the holder selects the faction.
	_link_field(sec, "Faction", fname, "faction", faction_id,
		"%s holds this place in the year the timeline shows. Select it to inspect the faction." % fname)
	## PC-4 follow-up: the holder's culture, a link that selects it. Desktop and tablet only (the phone's
	## sheet keeps its shipped rows, §3.11), and only when the holder has a culture the engine lists:
	## an unclaimed place (above) has no culture, so it gets no row rather than a "Common" one.
	var cul_key := String(roster.get("culture", ""))
	var cul_idx: int = app.culture_index(cul_key)
	if _panel_chrome() and cul_idx >= 0:
		var cul_name := String((bridge.get_cultures()[cul_idx] as Dictionary).get("name", cul_key.capitalize()))
		_link_field(sec, "Culture", cul_name, "culture", cul_idx,
			"The culture of %s, the holder in the year the timeline shows. Select it to inspect the culture." % fname)

## F26 / Ruling GL: the place's sphere of influence, under its Faction row. A city-state reads
## `City-state · N aligned` and offers **Make this sphere a faction** (`app.promote_sphere`, one undo step);
## a place inside a sphere reads `Aligned to <city>`, a link that selects the city (a plain row when that
## city is not a live place, or on the phone's sheet). A place in no sphere, or a world with city-states
## off (`civ_settlement_sphere` answers `{}`), gets no row: an absence here is not a fact to dash. The
## year clause names the recorded year whose settlements the spheres were read from, when it is one.
func _settlement_sphere_rows(sec: Control) -> void:
	var sp: Dictionary = bridge.civ_settlement_sphere(_settlement_index)
	if sp.is_empty():
		return
	var seat: Dictionary = sp.get("seat", {})
	var when := (" in %s" % app._tl_format_year(int(sp["year"]))) if sp.has("year") else ""
	var seat_name := String(seat.get("name", "?"))
	if String(sp.get("role", "")) == "seat":
		var n := (seat.get("members", PackedInt64Array()) as PackedInt64Array).size()
		_field(sec, "Sphere", "City-state · %d aligned" % n,
			"A large place of no faction%s: its sphere of influence holds the unclaimed land around it, and the %d places inside are aligned to it. They are not a faction until you make one." % [when, n])
		var b := DccWidgets.action(sec, "Make this sphere a faction", func() -> void: app.promote_sphere(_settlement_index))
		b.name = "InspectPromoteSphere"
		b.tooltip_text = "Make %s and its %d aligned places a new faction, with the sphere's land. Edit > Undo unmakes it." % [seat_name, n]
		return
	var tip := "Inside the sphere of influence of %s%s, a city-state. Aligned, not a member: it joins a faction only if that sphere is made one." % [seat_name, when]
	var si := int(seat.get("index", -1))
	if si >= 0:
		_link_field(sec, "Aligned to", seat_name, "settlement", si, tip + " Select to inspect it.")
	else:
		_field(sec, "Aligned to", seat_name, tip)

## -- Faith -------------------------------------------------------------------
##
## `RELIGION_DIFFUSION_SCOPE.md` milestone 1's settlement-inspector half. The
## CIVIL > Religion category is the world roll-up; this is the one settlement
## the dock is already showing.
##
## **The two keys are absent until a diffusion has run**, and that absence is
## read as absence. `lib.rs`'s `get_settlements` says why in its own doc:
## *"omitted, not defaulted to `none` and an empty dictionary, because those
## are exactly what a fully secular settlement in a world that has been
## simulated looks like."* So a missing `religion` is dashed with its reason,
## and a present `"none"` is printed as the real answer it is -- most of these
## people follow no faith -- rather than as a second kind of dash.
##
## **Read fresh from the bridge, not from `_settlement_data`.** That dictionary
## is the snapshot last pushed into this panel -- at click time, or by
## `refresh_settlement()` after a place edit -- and a diffusion run afterwards
## adds the two keys to the engine's answer without being able to add them to a
## copy taken before it. `refresh_settlement()` does not narrow that: the
## diffusion is `_religion_run()`, which refreshes the map overlay and the
## Religion panel and emits nothing this dock listens to, so a belief run still
## reaches this section and no other. Every other row here is a placement fact
## that does not move, which is why they still read the snapshot and this one
## does not.
##
## **Matched by `tid`, not by position.** `_settlement_index` is an index into
## `get_settlements()`; deleting a settlement makes index N a different town,
## and printing its adherence under this town's name is precisely the "never
## show a faith a settlement does not hold" rule failing. `tid` is the engine's
## own stable id and is on every entry.
##
## Labels, shares **and hues** come from `CivilizationWorkspace`'s own statics
## rather than a second copy of them. CIVIL > Religion is the other surface
## that prints these numbers, and two renderings of one faith -- "Sun Cult"
## against "Sun cult", a real congregation of two people as `0.0%` against
## `<0.1%`, a bar segment in one amber here and another there -- costs more
## than the coupling does. A rename over there breaks this file at parse time,
## which is loud rather than silent.
##
## **`SettlementExtras.dc.html`'s FAITH section since 2026-09-05**, replacing
## the `Faith` row plus an `Adherence` group of prose notes this drew before.
## Three things move with the shape: the plurality is the section head's own
## trailing note rather than a row of the eight above it (the artboard has no
## FAITH row among them); the shares are a stacked bar over a top-three list
## rather than one note per faith; and the tail beyond three becomes the
## artboard's own remainder line. Nothing is dropped -- the head-counts the
## notes carried are each row's tooltip, and the denominator sentence is the
## bar's.
func _build_settlement_faith(body: Control, snapshot: Dictionary) -> void:
	if not bridge.has_belief_api():
		## No `civ_belief_run()` binding in this build's native library.
		_faith_absent(body,
			"This version of Cartalith cannot report religion " +
			"yet. That does not mean the world has no faiths -- update " +
			"Cartalith to see them.")
		return
	var live := _live_settlement(snapshot)
	if live.is_empty():
		_faith_absent(body,
			"The engine's settlement list no longer carries this town under the id it was "
			+ "selected with, so there is no entry to ask about its adherence. Re-select it "
			+ "on the map.")
		return
	if not live.has("religion"):
		_faith_absent(body,
			"The belief layer does not cover this settlement. Either no diffusion has been "
			+ "run in this world -- the layer is built on demand -- or the last run was discarded because something it was seeded from "
			+ "changed. CIVIL > Religion tells the two apart, and runs it.")
		return

	var key := String(live["religion"])
	var pop := int(live.get("population", 0))
	var sec := _ext_section(body, "Faith", CivilizationWorkspace._religion_label(key),
		"The plurality faith: the one with the most adherents here, which is not necessarily "
		+ "a majority -- the shares below are the whole answer. \"No religion\" is one of the "
		+ "rows and one of the possible pluralities; it means most of these people follow no "
		+ "faith, not that the model has nothing to say.", true)

	if not live.has("adherents"):
		DccWidgets.note(sec, "— no head-counts for this settlement: the engine gave a "
			+ "plurality without the adherents dictionary it is derived from. Nothing here "
			+ "can be turned into a share.")
		return
	var adherents: Dictionary = live["adherents"]
	var rows := CivilizationWorkspace._religion_sorted(adherents)
	if rows.is_empty():
		if pop <= 0:
			DccWidgets.note(sec, "— no adherents to count: this settlement's population "
				+ "is 0, so every share is real and every head-count floors to nobody.")
		else:
			DccWidgets.note(sec, ("— no adherents listed for %s people. A faith with "
				+ "nobody in it is omitted rather than written as 0, so an empty list under a "
				+ "real population is the engine disagreeing with itself.")
				% _thousands(float(pop)))
		return

	## The whole list feeds the bar, in `_religion_sorted()`'s descending order,
	## so the segments run left to right in the order of the rows under them --
	## and so the tail beyond the third row is drawn even though it is not
	## listed. The denominator is stated here because a bar without one is a
	## shape rather than a reading.
	var parts: Array = []
	var counted := 0
	for r in rows:
		parts.append([float(r[0]), CivilizationWorkspace._religion_color(String(r[1]))])
		counted += int(r[0])
	_stacked_bar(sec, parts, ("Shares of this settlement's own population, %s people -- the "
		+ "denominator is this town and not the world. The engine hands the rounding "
		+ "remainder to the largest fractions rather than rounding each share alone, so "
		+ "these read as head-counts. A faith with nobody in it is not listed at all, so "
		+ "every segment above has at least one follower.") % _thousands(float(pop)))

	var shown: int = mini(3, rows.size())
	var shown_keys: Array = []
	for i in shown:
		var rkey := String(rows[i][1])
		shown_keys.append(rkey)
		_faith_row(sec, rkey, int(rows[i][0]), pop)

	## The artboard's `2 more · unaffiliated 9 %`. Both halves are omitted when
	## they are not true of this town -- there is no "0 more", and the
	## unaffiliated share is not repeated when it is already one of the rows
	## above. `counted` is the bar's own total, which is the population only
	## when the engine accounted for everybody; when it is not, the gap is
	## stated rather than rounded away.
	var tail_parts: Array = []
	if rows.size() > shown:
		tail_parts.append("%d more" % (rows.size() - shown))
	if adherents.has("none") and not shown_keys.has("none"):
		tail_parts.append("unaffiliated %s"
			% CivilizationWorkspace._religion_pct(int(adherents["none"]), pop))
	if pop > 0 and counted < pop:
		tail_parts.append("%s unaccounted" % _thousands(float(pop - counted)))
	if not tail_parts.is_empty():
		var tail := DccTheme.mono_label(" · ".join(tail_parts), "text_ghost",
			DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO)
		tail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		tail.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		tail.tooltip_text = ("The rest of the list: every faith below the third, and the "
			+ "unaffiliated share when it is not already one of the three. Open CIVIL > "
			+ "Religion for the full table.")
		sec.add_child(tail)

## The FAITH section with nothing in it but the reason. The artboard omits a
## section with no data; this shell keeps one whose absence has an **actionable
## reason** -- rebuild the library, re-select the town, run a diffusion -- since
## a silently missing section reads as a dock that is broken on this world.
func _faith_absent(body: Control, reason: String) -> void:
	DccWidgets.note(_ext_section(body, "Faith", "—", reason), reason)

## One row of the top-three list: the swatch, the faith's name, its share.
##
## The swatch is `_religion_swatch_glyph()`'s own mark painted in
## `_religion_color()`'s own hue, which is both encodings in one control:
## shape carries the distinction colour cannot ("No religion" is a row in this
## list and is not one of the faiths, so it draws hollow), colour keys the row
## to its segment in the bar above. The head-count the prose notes used to
## carry is this row's tooltip.
func _faith_row(parent: Control, key: String, n: int, pop: int) -> void:
	var tablet := DccTheme.is_tablet()
	var fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 7)
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 20
	row.tooltip_text = "%s people" % _thousands(float(n))
	var chip := DccTheme.mono_label(
		CivilizationWorkspace._religion_swatch_glyph(key), "text", fs)
	chip.add_theme_color_override("font_color", CivilizationWorkspace._religion_color(key))
	row.add_child(chip)
	var name_l := DccTheme.mono_label(
		CivilizationWorkspace._religion_label(key), "text_secondary", fs)
	name_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(name_l)
	row.add_child(DccTheme.mono_label(
		CivilizationWorkspace._religion_pct(n, pop), "text_secondary", fs))
	parent.add_child(row)

## -- City layout --------------------------------------------------------------
##
## `SettlementExtras.dc.html`'s CITY LAYOUT section, and **`GUI_GAP_REGISTER.md`
## UM-03's open half**: an 84 px plan beside three readings and the viewer's
## launcher. That row has stood open since 2026-08-23 on *"it needs a rendered
## layout at icon size, not a modal"* -- see `_plan_thumb()` for why the answer
## turned out to be yes, and for the two parameters that make it legible.
##
## **Three rows in the artboard, two of them wired and the third dashed.** The
## dash is the point of this comment:
##
## * **WARDS** is the count of distinct district tags `assignDistricts` put on
##   this town's lots (`parcel_district`), which is the engine's own word for
##   the same civic subdivision the artboard labels WARDS. A real world's town
##   returns seven of them (`artisan`, `market`, `church`, `harbour`,
##   `burgher`, `agrarian`, `craftriver`) -- measured, not assumed.
## * **WALLS** is `um_wall_spec`'s own rung, straight through: the ladder's
##   verdict for this place, present on every layout whether or not a ring was
##   built.
## * **BRIDGES cannot be counted and is dashed with the reason.** The engine
##   models `bridge_pt` as an `Option<Vec2>` -- *one* designated crossing, so a
##   count could only ever be 0 or 1 -- and `urban_bridge.rs`'s own doc calls
##   even that a **candidate point** rather than a validated crossing. The
##   artboard's `2` is illustrative, and printing `1` here would be minting a
##   tally out of a flag.
##
##   **This comment claimed `detectRiverCrossings` was unported. It is ported**
##   -- `cartalith-urban/src/water.rs::detect_river_crossings`, called at
##   `generate.rs:683` on the final graph, writing `site.bridges`/`site.ford`,
##   with dedicated ordering tests. The gap is one layer nearer: `cartalith-civ`'s
##   `UrbanLayout` adapter drops those fields, which is what `urban_bridge.rs`'s
##   own doc means by *"still 'one field away' and unsurfaced"*. Corrected
##   2026-09-05 after a verifier opened the crate; the false version had also
##   reached a **user-visible tooltip**, and it would have scheduled a port of a
##   subsystem that already exists.
func _build_settlement_layout(body: Control) -> void:
	if not bridge.has_world or _settlement_index < 0:
		return
	var got: Array = bridge.urban_layouts(PackedInt32Array([_settlement_index]))
	if got.is_empty():
		DccWidgets.note(_ext_section(body, "City layout", "—",
			"No plan for this settlement."),
			"The engine refuses a layout when the settlement's own 1.7 x 1.25 km box is "
			+ "open water -- a mid-lake or mid-sea pin has no shore to build on. That is "
			+ "the reference's own _umModelFor refusal, which leaves the bare pin standing; "
			+ "it is not a missing feature. (An older version of Cartalith exports no "
			+ "town layouts at all, and reads the same way here.)")
		return
	var l: Dictionary = got[0]
	var sec := _ext_section(body, "City layout", String(l.get("site_kind", "—")),
		("The plan this town's site generates: %s lots in %s blocks, %s buildings. "
			+ "Water is %s and terrain is %s -- when either reads \"synthetic\" the plan "
			+ "is drawn on a stand-in rather than on this world's own ground.") % [
			_thousands(float((l.get("parcels", []) as Array).size())),
			_thousands(float((l.get("blocks", []) as Array).size())),
			_thousands(float((l.get("buildings", []) as Array).size())),
			"real" if bool(l.get("uses_real_water", false)) else "synthetic",
			"real" if bool(l.get("uses_real_terrain", false)) else "synthetic"])

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(_plan_thumb(l))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 2)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(col)
	sec.add_child(row)

	## The label column is narrowed from `_FIELD_LABEL_W` because 84 px of
	## thumbnail plus a 116 px label leaves the value nothing at dock width.
	var lw := 66
	var wards: Dictionary = {}
	for d in (l.get("parcel_district", PackedStringArray()) as PackedStringArray):
		if String(d) != "":
			wards[String(d)] = true
	var names: Array = wards.keys()
	names.sort()
	_field(col, "Wards", str(names.size()) if not names.is_empty() else "—",
		("assignDistricts' own zoning over this town's lots: %s." % ", ".join(names))
			if not names.is_empty() else
		("This town's lots carry no district tag at all. assignDistricts runs over the "
			+ "platted lots, so a settlement too small to plat any has nothing to zone."),
		not names.is_empty(), true, lw)
	_field(col, "Walls", String(l.get("wall_spec", "—")),
		"um_wall_spec's rung for this place -- the wall ladder's verdict, which is a "
		+ "verdict whether or not a ring was built. The circuit itself is %s."
			% ("drawn in the plan beside this" if bool(l.get("walls", false))
				else "absent: this rung does not build one"),
		l.has("wall_spec"), true, lw)
	## `urban_bridge.rs` has emitted `"bridges"` (always present, often empty)
	## and `"ford"` (present only for an unbridged through-town) since
	## 2026-09-05 -- `detect_river_crossings`' own result. This row used to say
	## the adapter dropped them; corrected 2026-09-24 (audit B14b). An absent
	## `"bridges"` key means an older library, and dashes.
	var has_cross := l.has("bridges")
	var n_bridges := (l.get("bridges", PackedVector2Array()) as PackedVector2Array).size()
	var cross_text := "—"
	if has_cross:
		cross_text = str(n_bridges) if n_bridges > 0 else ("ford" if l.has("ford") else "none")
	_field(col, "Bridges", cross_text,
		("Where this town's roads cross its river: the number of bridges the layout "
			+ "built, or \"ford\" where the river is crossed on foot because no road "
			+ "bridges it, or \"none\" where no road crosses water.")
			if has_cross else
		"This build's town layout does not report river crossings.",
		has_cross, true, lw)

	var link := Button.new()
	link.flat = true
	link.focus_mode = Control.FOCUS_NONE
	link.alignment = HORIZONTAL_ALIGNMENT_LEFT
	link.text = "open viewer %s" % DccIcons.SYMBOLS["expand"]
	link.tooltip_text = ("Opens the City Viewer on this town -- the same plan at full size, "
		+ "with zoom, pan and a legend.")
	link.add_theme_font_override("font", DccTheme.mono(0))
	link.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_TINY)
	link.add_theme_color_override("font_color", DccTheme.c("accent"))
	link.add_theme_color_override("font_hover_color", DccTheme.c("accent_hover"))
	link.add_theme_stylebox_override("normal", DccTheme.empty())
	link.add_theme_stylebox_override("hover", DccTheme.empty())
	link.add_theme_stylebox_override("pressed", DccTheme.empty())
	link.pressed.connect(func(): app.open_city_viewer(_settlement_index))
	col.add_child(link)
	_build_setback_rows(sec, l)


## Rulings HS and IX (`COASTAL_SETBACK_RESEARCH.md` 3.2 to 3.4): the rows saying where this town's market stands
## for its water, under the plan and at the section's full width (the phrases are longer than the column beside
## the thumbnail). `l` is the town's `urban_layouts` dictionary. A row is drawn only for a town that has something
## to say: `setback` is absent where no hazard reason was found (and for a frozen town, whose row does not carry
## the record), and `coast_unread` is set only for a coast the world's grid is too coarse to read. `landing_m` and
## `landing_min` (CS-3) are present only for a town whose path from its market reaches the water at a landing.
## Must never draw a dash for a town with no record: no record means the rule had nothing to report.
func _build_setback_rows(sec: Control, l: Dictionary) -> void:
	var unread := bool(l.get("coast_unread", false))
	if l.has("setback"):
		## The engine's phrase is "<outcome> (<reasons>)": two short rows, since the whole phrase is wider than the
		## dock's value column (measured 2026-12-06: "no terrace in reach (floodplain)" was cut at "(floo"). The
		## tooltip carries the phrase whole.
		var phrase := String(l["setback"])
		var tip := ("%s. Where the market stands for its water: a coastal market comes to the sea unless storm surge, "
			+ "a cliff edge or marsh is there; a river town on floodplain stands on the first ground above flood "
			+ "level, where a terrace is in reach.") % phrase
		_field(sec, "Setback", phrase.get_slice(" (", 0), tip)
		if phrase.contains(" ("):
			_field(sec, "Reason", phrase.get_slice(" (", 1).trim_suffix(")"), tip)
	if unread:
		_field(sec, "Coast", "no reading",
			"This map's cells are too coarse to read storm surge, cliffs or marsh inside a town's own ground, "
			+ "so the coastal setback did not act here. A map of 2 048 cells or more across is read.")
	if l.has("landing_m") and l.has("landing_min"):
		_field(sec, "Landing", "%d m, %d min on foot" % [roundi(float(l["landing_m"])), maxi(1, roundi(float(l["landing_min"])))],
			("Where this town's path from its market reaches the water, and the walk there (Tobler's walking "
			+ "speed over the ground's slope). %s") % ("A hard: the town has no quay, so boats land on the shore."
				if bool(l.get("landing_hard", false)) else "The path ends at the town's own waterfront."))

## -- Why here -----------------------------------------------------------------
##
## `SettlementExtras.dc.html`'s WHY HERE section: the same
## `explain_settlement()` decomposition that fed a `RichTextLabel` of prose
## here until 2026-09-05, ranked and drawn as bars.
##
## **The bar's denominator is `SuitTerm::value`, and it is 1.0 by the engine's
## own definition** -- *"the term's own value before weighting. `0..1` for
## every term, the two penalties included (stored positive, weighted
## negative)"* (`cartalith-civ/src/lib.rs`). So a full bar means "this axis is
## as good as it gets here", which is a reading rather than a shape. The
## **order** is `contribution` (`weight * value`, signed), because that is what
## actually decided the placement: a 1.0 on a 0.06-weighted axis is not why a
## town is here.
##
## Penalties and non-contributors draw in the artboard's dim treatment. They
## are different things and the tooltip says which: `flood_risk` and
## `islet_penalty` carry negative weights, while a term at `value 0` simply did
## not apply. Both are ghost because neither is a reason the town is *here*.
##
## The rows below the bars are what the prose carried and the artboard does not
## draw -- the score, and the four terrain readings. They are one note each
## rather than four `_field` rows, so no row shape is invented that the
## artboard has no place for.
func _build_settlement_why(body: Control, why: Dictionary) -> void:
	if why.is_empty():
		## **Said, not silently dropped** (2026-09-01, and unchanged by the
		## 2026-09-05 restyle). `explain_settlement()` returns an empty
		## dictionary for every settlement of a world that was *opened* rather
		## than generated: `project_bridge.rs` rebuilds `CivData` with
		## `explanations: Vec::new()` and says why in as many words -- an
		## explanation is a diagnostic over suitability rasters the archive does
		## not store (`SAVEFILE_COMPAT.md` §16.2), and synthesising one from what
		## is stored would be inventing a reason rather than recalling it.
		DccWidgets.note(_ext_section(body, "Why here", "—",
			"Not available for an opened project."),
			"The suitability diagnostics behind this list -- and the river, "
			+ "water-distance, elevation and travel-cost readings that went with it -- are "
			+ "computed at generate time, and the project format does not store them "
			+ "They are omitted rather than "
			+ "reconstructed from what was saved. Regenerating this world from its "
			+ "parameters brings them back.")
		return
	if why.has("excluded"):
		DccWidgets.note(_ext_section(body, "Why here", "excluded",
			"This cell was excluded from suitability before any term was scored."),
			("Cell excluded from suitability (%s). No term was weighed, so there is "
				+ "no ranking to draw.") % why["excluded"])
		return

	var terms: Array = why.get("terms", [])
	## Ranked by signed contribution, which puts the penalties last by
	## construction. The 0.005 threshold is the reference's own, carried here
	## from `main.gd`'s `_build_causal_chain_text` when that prose became these
	## bars: it separates "a reason" from "a term that scored nothing", and the
	## count of the rest is stated rather than hidden.
	var ranked: Array = terms.duplicate()
	ranked.sort_custom(func(a, b): return _contribution_of(a) > _contribution_of(b))
	var drawn := 0
	for t in ranked:
		if absf(float((t as Dictionary).get("contribution", 0.0))) > 0.005:
			drawn += 1
	var sec := _ext_section(body, "Why here", "%d factor%s" % [drawn, "" if drawn == 1 else "s"],
		("%d of this cell's %d suitability terms moved its score; the rest scored 0 on "
			+ "their own axis and are listed under the bars.") % [drawn, terms.size()])

	var silent: Array = []
	for t in ranked:
		var d: Dictionary = t
		var key := String(d.get("key", ""))
		var value := float(d.get("value", 0.0))
		var weight := float(d.get("weight", 0.0))
		var contribution := float(d.get("contribution", 0.0))
		var label_text: String = SUIT_TERM_LABELS.get(key, key.replace("_", " "))
		if absf(contribution) <= 0.005:
			silent.append(label_text)
			continue
		var penalty := weight < 0.0
		_factor_row(sec, label_text, "%.2f" % value, value, penalty,
			("%s %s: this axis scores %.2f of a possible 1.00, and at weight %+.2f that "
				+ "%s the cell's suitability by %+.4f. The bar is the axis, the ranking is "
				+ "the contribution.") % [
				_term_strength(value), label_text, value, weight,
				"lowers" if penalty else "raises", contribution])
	if not silent.is_empty():
		DccWidgets.note(sec, "Scored nothing here: %s." % ", ".join(silent))

	DccWidgets.note(sec, "Suitability %.2f overall." % float(why.get("score", 0.0)))
	## Two different river readings, and they are deliberately both here.
	## `river_order` is the Strahler order of whatever runs through this one
	## cell; `river_reach` is what the "river access" bar above actually reads
	## -- how near a real traced river of order 2 or more runs (Ruling N,
	## LARGE_ITEM_RULINGS.md 2026-09-20). They disagree often and legitimately:
	## a cell two cells from a main stem reads order 0 and reach 0.6. Showing
	## only the order would make the bar look wrong; showing only the reach
	## would drop a real reading the causal chain in VISION.md names.
	var ord_i := int(why.get("river_order", 0))
	var river_txt := ("Strahler %d here" % ord_i) if ord_i > 0 else "none in this cell"
	var reach := float(why.get("river_reach", 0.0))
	var reach_txt := ("%.2f" % reach) if reach > 0.0 else "0 (no traced river in range)"
	## The coast pair is the same story as the river pair, for the same reason
	## (Ruling N's coastal half). `coast_dist_cells` is how far the nearest
	## water of ANY kind is -- a tarn counts; `coast_reach` is what the
	## "coastal access" bar reads, how near a real traced OCEAN coastline runs.
	## A lakeside cell reads "1.0 cells to water" and coast 0, and that is
	## correct, not a contradiction: its lake is scored by the lake term.
	var creach := float(why.get("coast_reach", 0.0))
	var coast_txt := ("%.2f" % creach) if creach > 0.0 else "0 (no traced ocean coast in range)"
	DccWidgets.note(sec, ("River %s · reach %s · flow %.0f · coast %s · "
		+ "%.1f cells to nearest water · elevation %.3f (normalised) · travel cost %.2f") % [
		river_txt, reach_txt, float(why.get("flow", 0.0)), coast_txt,
		float(why.get("coast_dist_cells", 0.0)),
		float(why.get("elevation", 0.0)), float(why.get("travel_cost", 0.0))])

## `contribution` off one `terms` entry, for the ranking sort. A named function
## because a multi-line lambda body is not GDScript, and the expression is too
## long for one line inside `sort_custom`.
func _contribution_of(t: Variant) -> float:
	return float((t as Dictionary).get("contribution", 0.0))

## This settlement as the engine describes it *now*, or `{}` when the entry at
## `_settlement_index` is no longer the same town.
##
## `{}` is the honest answer for both failures and they are not distinguished
## here on purpose: an index past the end of the list and an index that now
## holds a different `tid` are the same fact for a caller -- there is no entry
## for this settlement -- and each caller says so once, in its own vocabulary.
## Two of them now: `_build_settlement_faith` dashes its own section and leaves
## the rest of the panel standing, and `refresh_settlement` closes the panel,
## because a `{}` there also means every row keyed to `_settlement_index` --
## `explain_settlement`, `urban_layouts`, `open_city_viewer` -- has stopped
## being about this town.
##
## Falls back to comparing names only when `tid` is missing from either side,
## which is what an older cdylib looks like; a name is a weaker id than a tid
## and a stronger one than the bare index this replaces.
func _live_settlement(snapshot: Dictionary) -> Dictionary:
	if _settlement_index < 0 or bridge == null:
		return {}
	var places: Array = bridge.settlements()
	if _settlement_index >= places.size():
		return {}
	var live: Dictionary = places[_settlement_index]
	if snapshot.has("tid") and live.has("tid"):
		return live if int(live["tid"]) == int(snapshot["tid"]) else {}
	return live if String(live.get("name", "")) == String(snapshot.get("name", "")) else {}

## The siting `terms` entry named `key` in a settlement's `why` dictionary, formatted `%.2f`,
## or `""` when `why` is empty, has no `terms`, or no such key. Empty means "absent", not 0.00.
func _term_value(why: Dictionary, key: String) -> String:
	if why.is_empty() or not why.has("terms"):
		return ""
	for t in why["terms"]:
		var d: Dictionary = t
		if String(d.get("key", "")) == key:
			return "%.2f" % float(d["value"])
	return ""

## Maps a 0..1 siting-term value to a word: >= 0.75 strong, >= 0.45 moderate, > 0.05 weak,
## else negligible. The cut points are this panel's own presentation judgement (no reference or
## engine source); the value shown beside the word is the real figure.
func _term_strength(value: float) -> String:
	if value >= 0.75:
		return "strong"
	if value >= 0.45:
		return "moderate"
	if value > 0.05:
		return "weak"
	return "negligible"


# -- Route ------------------------------------------------------------------

# -- Conflict (`STORY_PLANNING_SCOPE.md` SP-4) ---------------------------

## PC-4 follow-up. The Inspect page of a selected culture: the Faith module's own builder
## (`context_modules.gd::build_faith`, whose "culture" arm calls `FactionRosterWindow._build_culture_card`,
## the Identity tab's profile card), reached through the module registry's `builder` so there is one
## implementation of the card, then the factions that hold the culture as links that select them.
## Nothing is invented for an index the engine does not hold: the note says so.
func _build_culture(body: Control) -> void:
	var cs: Array = bridge.get_cultures()
	if _culture_id < 0 or _culture_id >= cs.size():
		DccWidgets.note(DccWidgets.section(body, "Culture"),
			"No culture is selected. Pick one from Edit ▸ Search… (Ctrl+F, c prefix), a faction's Culture row or the Faith module.")
		return
	var key := String((cs[_culture_id] as Dictionary).get("key", ""))
	for m in app.context_module_registry():
		if String((m as Dictionary).get("key", "")) == "faith":
			((m as Dictionary)["builder"] as Callable).call(body, {"kind": "culture", "id": _culture_id}, app.tl_year())
			break
	var sec := DccWidgets.section(body, "Factions with this culture")
	sec.name = "CultureFactions"
	var any := false
	for f in bridge.get_factions():
		var fd: Dictionary = f
		if String(fd.get("culture", "")) != key:
			continue
		any = true
		var fid := int(fd.get("id", -1))
		var fname := String(fd.get("name", "Faction %d" % fid))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", ROW_GAP)
		sec.add_child(row)
		_link(row, fname, func(): app.select("faction", fid), "Select %s." % fname,
			{"kind": "faction", "id": fid})
	if not any:
		DccWidgets.note(sec, "No faction uses this culture.")

## The form Way/Route's Route context never needed: a conflict is authored
## after it is drawn. Every control writes straight through `conflict_update`
## and rebuilds from `conflict_get`, so what is shown is always the engine's
## own answer -- a refused edit (an end before the start) reappears as the
## value that was kept, with the reason in the status bar.
func _build_conflict(body: Control) -> void:
	var sec := DccWidgets.section(body, "Conflict")
	var c := bridge.conflict_get(_conflict_id)
	if c.is_empty():
		DccWidgets.note(sec, "No conflict selected. Draw one with the Conflict tool, or pick one in CIVIL ▸ Military ▸ Conflicts.")
		return
	var id := _conflict_id
	_accent_readout(sec, "Kind", String(c.get("kind", "")).capitalize(),
		"Front and arrow are lines; siege and battle are one-point markers. The kind is " +
		"chosen when drawing (the Conflict tool's options bar).")

	var name_row := HBoxContainer.new()
	name_row.add_theme_constant_override("separation", 8)
	var nl := DccTheme.label("Name", "text_dim", DccTheme.FS_SMALL)
	nl.custom_minimum_size.x = _FIELD_LABEL_W
	name_row.add_child(nl)
	var name_edit := LineEdit.new()
	name_edit.text = String(c.get("name", ""))
	name_edit.placeholder_text = "(unnamed)"
	name_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_edit.text_submitted.connect(func(v: String): _conflict_set(id, {"name": v}))
	name_edit.focus_exited.connect(func():
		if is_instance_valid(name_edit) and name_edit.text != String(c.get("name", "")):
			_conflict_set(id, {"name": name_edit.text}))
	name_row.add_child(name_edit)
	sec.add_child(name_row)

	var start := int(c.get("start_year", 0))
	DccWidgets.number(sec, "Start year", -100000, 100000, 1, start,
		func(v: float): _conflict_set(id, {"start_year": int(v)}),
		"The first year it is drawn in. It shows on the map while the Timeline cursor is inside its range.")
	var ongoing := not c.has("end_year")
	DccWidgets.toggle(sec, "Ongoing", ongoing,
		func(on: bool): _conflict_set(id, {"ongoing": true} if on else {"end_year": start}),
		"No end year: drawn from its start year onwards.")
	if not ongoing:
		DccWidgets.number(sec, "End year", -100000, 100000, 1, int(c["end_year"]),
			func(v: float): _conflict_set(id, {"end_year": int(v)}),
			"The last year it is drawn in (inclusive). Refused if before the start year.")

	var outcome_row := HBoxContainer.new()
	outcome_row.add_theme_constant_override("separation", 8)
	var ol := DccTheme.label("Outcome", "text_dim", DccTheme.FS_SMALL)
	ol.custom_minimum_size.x = _FIELD_LABEL_W
	ol.tooltip_text = "Authored, in your words. Nothing here decides who wins."
	outcome_row.add_child(ol)
	var out_edit := LineEdit.new()
	out_edit.text = String(c.get("outcome", ""))
	out_edit.placeholder_text = "(not stated)"
	out_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	out_edit.text_submitted.connect(func(v: String): _conflict_set(id, {"outcome": v}))
	out_edit.focus_exited.connect(func():
		if is_instance_valid(out_edit) and out_edit.text != String(c.get("outcome", "")):
			_conflict_set(id, {"outcome": out_edit.text}))
	outcome_row.add_child(out_edit)
	sec.add_child(outcome_row)

	## -- Attached to (Ruling AO). Keyed on `tid` both ways: a province is
	## named by its seed settlement's tid, since its own id is re-issued by
	## every province pass (`cartalith_civ::conflict::ConflictAnchor`).
	var settlements := bridge.settlements()
	var labels: Array = ["None (free geometry)"]
	var keys: Array = [["none", 0]]
	for s: Dictionary in settlements:
		labels.append("Settlement · %s" % String(s.get("name", "?")))
		keys.append(["settlement", int(s.get("tid", 0))])
	for p: Dictionary in bridge.provinces():
		var ci := int(p.get("capital_settlement_index", -1))
		if ci >= 0 and ci < settlements.size():
			labels.append("Province · %s" % String(p.get("name", "?")))
			keys.append(["province", int((settlements[ci] as Dictionary).get("tid", 0))])
	var cur := 0
	if c.has("anchor_kind"):
		cur = -1
		for i in keys.size():
			if keys[i][0] == String(c["anchor_kind"]) and int(keys[i][1]) == int(c.get("anchor_tid", 0)):
				cur = i
				break
		if cur < 0:
			## The anchor no longer resolves: say so in the picker itself rather
			## than show "None", which would be a lie about what is stored.
			labels.append("(missing) %s tid %d" % [String(c["anchor_kind"]), int(c.get("anchor_tid", 0))])
			keys.append([String(c["anchor_kind"]), int(c.get("anchor_tid", 0))])
			cur = keys.size() - 1
	DccWidgets.choice(sec, "Attached to", labels, cur,
		func(i: int): _conflict_set(id, {"anchor_kind": keys[i][0], "anchor_tid": keys[i][1]}),
		"Attach it to a place and it moves with the place; \"what conflicts happened here\" " +
		"is then a real query (conflicts_attached_to). Attaching keeps the drawing where it is.")
	var anchor_idx := _settlement_index_of_tid(int(c.get("anchor_tid", 0))) if c.has("anchor_kind") else -1
	if _panel_chrome() and c.has("anchor_kind") and bool(c.get("anchor_resolved", false)) and anchor_idx >= 0:
		## PC-4: the anchor place selects (a province anchor is keyed on its seed settlement's tid,
		## Ruling AO, so it selects that settlement).
		_link_field(sec, "Anchor", String(c.get("anchor_name", "")), "settlement", anchor_idx,
			"Select the place this conflict is attached to.")
	elif c.has("anchor_kind"):
		var resolved: bool = c.get("anchor_resolved", false)
		_field(sec, "Anchor", String(c.get("anchor_name", "")) if resolved else "missing",
			"" if resolved else ("That place is gone (deleted, or no longer a province seed). The link is " +
			"kept, and the drawing stays where it was attached, half-strength on the map; it " +
			"re-attaches if the place comes back. Pick None to detach."), resolved)

	## -- Sides. Faction indices; Unclaimed is not a side.
	var sides: Array = Array(c.get("sides", PackedInt32Array()))
	var sides_group := DccWidgets.group(sec, "Sides")
	for f: Dictionary in bridge.get_factions():
		var fid := int(f.get("id", 0))
		if fid <= 0:
			continue
		DccWidgets.toggle(sides_group, String(f.get("name", "Faction %d" % fid)), sides.has(fid),
			func(on: bool):
				var next := sides.duplicate()
				if on and not next.has(fid):
					next.append(fid)
				elif not on:
					next.erase(fid)
				_conflict_set(id, {"sides": PackedInt32Array(next)}))

	## PC-4: the conflict's years and sides as links (§3.3, "A conflict shows its years, sides and
	## places, all links"). The Sides toggles above stay the editor; this is the reading. Desktop and
	## tablet only (§3.11).
	if _panel_chrome():
		var ysec := DccWidgets.section(body, "Years and sides")
		ysec.name = INSPECT_HISTORY_NODE
		var yrow := HBoxContainer.new()
		yrow.add_theme_constant_override("separation", ROW_GAP)
		ysec.add_child(yrow)
		yrow.add_child(DccTheme.label("From", "text_dim", DccTheme.FS_SMALL))
		_year_link(yrow, start)
		yrow.add_child(DccTheme.label("to", "text_dim", DccTheme.FS_SMALL))
		if c.has("end_year"):
			_year_link(yrow, int(c["end_year"]))
		else:
			yrow.add_child(DccTheme.label("ongoing", "text_dim", DccTheme.FS_SMALL))
		if sides.is_empty():
			DccWidgets.note(ysec, "No sides yet: tick the factions involved above.")
		for fid in sides:
			var fname := String(_faction_roster(int(fid)).get("name", ""))
			if fname != "":
				_link_field(ysec, "Side", fname, "faction", int(fid), "Select %s." % fname)
			else:
				_field(ysec, "Side", "faction %d" % int(fid),
					"Faction %d is not in the roster any more." % int(fid), false)
	_build_conflict_manpower(body, id, sides.is_empty())
	_build_siege_garrison(body, id)

	var del := DccWidgets.action(sec, "Delete conflict", delete_conflict.bind(id))
	del.tooltip_text = "Removes it from the map, the Military list and the next save."

## SP-4's "reads the numbers": each side's real manpower, from the same
## `cartalith_civ::manpower` pass CIVIL ▸ Military shows.
func _build_conflict_manpower(body: Control, id: int, no_sides: bool) -> void:
	var sec := DccWidgets.section(body, "Manpower by side")
	if no_sides:
		DccWidgets.note(sec, "No sides yet -- tick the factions involved above.")
		return
	for row: Dictionary in bridge.conflict_sides_manpower(id):
		var g := DccWidgets.group(sec, String(row.get("name", "Faction %d" % int(row.get("faction", 0)))))
		if not row.has("standing_army"):
			_field(g, "Manpower", "—",
				"This world has no manpower row for faction %d (no civilisation layer, or the roster no longer has it)." % int(row.get("faction", 0)), false)
			continue
		## The manpower model's first output.
		_field(g, "Standing army", _thousands(float(row["standing_army"])),
			"Continuously maintained under arms.", true, true)
		_field(g, "Field army", _thousands(float(row["field_army"])),
			"Concentrable in one place and feedable there (output 2).", true, true)
		_field(g, "Emergency levy", _thousands(float(row["emergency_mobilization"])),
			"Callable up at all, temporarily (output 3).", true, true)
		_field(g, "Field army lasts", "%d days" % roundi(float(row["field_duration_days"])),
			"Sustainable war duration for the field army (output 4).", true, true)
		_field(g, "Levy lasts", "%d days" % roundi(float(row["emergency_duration_days"])),
			"Sustainable war duration at full emergency mobilisation (output 4).", true, true)
		_field(g, "Era", String(row.get("era", "")),
			"The era band these five variables put the polity in -- derived, never an input.")
	DccWidgets.note(sec,
		"These are the world as it stands now, not as of the conflict's own years: the model reads " +
		"today's settlements and roster, and moving the Timeline cursor changes only the territory term. " +
		"Capacity, not outcome -- nothing here decides who wins.")

## MM-6 in a siege (`MILITARY_MANPOWER_SCOPE.md` §5.1): the besieged place's
## garrison in the cursor's year -- the defenders' starting force. Read from the
## Conflict layer's own row, so the dock and the layer name the same number.
## Drawn only for a siege that is active this year and names a place.
func _build_siege_garrison(body: Control, id: int) -> void:
	var cursor := bridge.get_civ_year()
	for row: Dictionary in bridge.conflict_campaigns(cursor):
		if int(row.get("id", -1)) != id or not row.has("siege"):
			continue
		var sg: Dictionary = row["siege"]
		if not sg.has("besieged_tid"):
			return
		var sec := DccWidgets.section(body, "Besieged")
		var name := String(sg.get("besieged_name", "the besieged place"))
		## PC-4: the besieged place selects.
		var bi := _settlement_index_of_tid(int(sg["besieged_tid"]))
		if _panel_chrome() and bi >= 0:
			_link_field(sec, "Place", name, "settlement", bi, "Select the besieged place.")
		if sg.has("garrison"):
			_field(sec, "Garrison of %s" % name, _thousands(float(sg["garrison"])),
				"Its share of its faction's standing army in year %d's reading: the defenders at the start. The siege ring does not scale with it -- a siege line's length is not related to the number inside." % cursor,
				true, true)
		else:
			_field(sec, "Garrison of %s" % name, "—",
				"No garrison figure for this place in year %d's reading: it is unclaimed, not in the recorded year, or its faction's army could not be split." % cursor,
				false)
		return

## Writes `fields` to conflict `id` via `bridge.conflict_update()`; a refusal is shown as a
## status hint, and the map layer and Military list are refreshed via `_conflicts_changed()`. The
## rebuild is **deferred** because the editing control's own signal is still on the stack and
## `_rebuild()` frees it. Never rebuild synchronously here.
func _conflict_set(id: int, fields: Dictionary) -> void:
	var r := bridge.conflict_update(id, fields)
	if not r.get("ok", false):
		app.set_status("hint", String(r.get("error", "Edit refused.")), "text_ghost")
	_conflicts_changed()
	## Deferred: a control's own signal is still on the stack, and `_rebuild()`
	## frees it.
	_rebuild.call_deferred()

## The map layer and the Military list follow every edit.
## IA-5 (G-14): deletes conflict `id` through `EngineBridge.conflict_delete` and redraws what showed it. The ONE delete every
## door calls -- this panel's Conflict button, the context card's "Delete conflict" row and the Conflicts window's row -- so
## the three can never disagree about what a delete clears. Leaves the panel's conflict context only when it showed `id`.
func delete_conflict(id: int) -> void:
	if not bridge.conflict_delete(id):
		app.set_status("hint", "That conflict is not in this world any more.", "text_ghost")
		return
	if _conflict_id == id:
		_conflict_id = -1
	## A deleted conflict must not stay the selection: the card would offer Delete for a conflict that is gone.
	if String(app.selection.get("kind", "")) == "conflict" and int(app.selection.get("id", -1)) == id:
		app.clear_selection()
	_conflicts_changed()
	_rebuild()
	## The Conflicts window lists it too; redraw it when it is open (it is built lazily, so it may not exist).
	var cw = app.get("conflicts_window")
	if cw != null and is_instance_valid(cw) and cw.visible:
		cw._refresh()

## Tells the CIVIL workspace panel to refresh its conflicts list after this dock changed a conflict. Does nothing when
## the panel is not built.
func _conflicts_changed() -> void:
	var civ = app.workspace_panel("civilization") if app.has_method("workspace_panel") else null
	if civ != null and civ.has_method("refresh_conflicts"):
		civ.refresh_conflicts()

## Route context body (a road or sea-route row picked in Infrastructure): name, type, source
## (hand-drawn vs generated), point count and length from `_route_entry`, plus dashed rows for the
## fields only a hand-drawn journey carries. Read-only; writes nothing to the engine.
func _build_route(body: Control) -> void:
	var sec := DccWidgets.section(body, "Route")
	var e := _route_entry
	## A hand-drawn way is committed nameless (`civ_commit_way` sets
	## `name: ""`), so the em-dash fallback has to catch the empty string,
	## not just a missing key.
	var nm := String(e.get("name", ""))
	_field(sec, "Name", nm if not nm.is_empty() else "—")
	_field(sec, "Type", String(e.get("way_type", "")).capitalize() if _route_kind == "road" else "Sea lane")
	## `manual` (`GUI_GAP_REGISTER.md` IN-02): the map draws hand-drawn and
	## generated ways identically, on purpose (the reference styles by
	## `way_type` alone), so this readout is the only place the distinction
	## is visible -- and it is worth showing, because only one of the two is
	## something the user authored.
	_field(sec, "Source", "Hand-drawn (Way tool)" if e.get("manual", false) else "Generated network")

	var pts: PackedVector2Array = e.get("points", PackedVector2Array())
	_field(sec, "Points", str(pts.size()))
	## `km` is the engine's own routed length (`Way::km`/`ManualWay::km`,
	## computed in `f64` over the real grid). Preferred over
	## `_route_length_text`, which re-measures the `f32` `PackedVector2Array`
	## this getter rounds to -- that fallback stays for any caller still
	## passing a dict from before `km` was emitted.
	var km := float(e.get("km", 0.0))
	_field(sec, "Length", (DccUnits.format(km, 1)) if km > 0.0 else _route_length_text(pts))

	var unreachable := ["Stages", "Vessels", "Cost trace", "Per-stage overrides", "Daily stages"]
	for f in unreachable:
		## Roads and sea routes only carry their geometry, type, name and length;
		## the manual-route authoring data that would supply this has no read
		## path back out to this panel (tracked in STRANDED_TOOLS.md row 11).
		_field(sec, f, "—",
			"Not available for a road or sea route -- only a hand-drawn journey " +
			"carries this level of detail.", false)

## Fallback route length for a point list with no engine `km`: summed cell distance scaled
## by `bridge.last_width_km` over the grid width, else `"N cells"`. Dash under two points. Prefer the
## engine's own `km` (computed in f64) when it exists.
func _route_length_text(pts: PackedVector2Array) -> String:
	if pts.size() < 2:
		return "—"
	var cells := 0.0
	for i in range(1, pts.size()):
		cells += pts[i - 1].distance_to(pts[i])
	var gw := bridge.grid_size().x
	if gw > 0 and bridge.last_width_km > 0.0:
		return DccUnits.format(cells * bridge.last_width_km / float(gw))
	return "%.0f cells" % cells

# -- River --------------------------------------------------------------

## **This context is reachable, as of `OUTSTANDING_WORK.md` §2.2.** The note
## that stood here until now said "there is no `get_rivers()`, so there is no
## river to name, to total a length for, or to select in the viewport", and
## every clause of it is now false: `WorldGen::get_rivers(min_order)` returns
## the entities and `WorldGen::river_at(gx, gy, radius, min_order)` picks one,
## both over `cartalith_hydrology::river_entities`. `_on_map_clicked_river` in
## this file is the trigger the context never had.
##
## Of the seven rows this context used to dash, **six now carry a real
## reading**; Name is the only genuine remainder, and its reason is narrower
## than the old blanket one -- it is a missing name generator, not a missing
## binding. Length is promoted to the accent readout (Route's own shape) and
## four rows are new: Order, Fall, At the mouth, and Channel (drawn).
func _build_river(body: Control) -> void:
	var sec := DccWidgets.section(body, "River")
	if _river.is_empty():
		DccWidgets.note(sec,
			"No river selected. Arm Inspect and click a river on the map. " +
			"A river the map does not draw cannot be picked: a world opened from a project " +
			"file keeps no river channels, so its rivers exist only in the map image.")
		return

	## §6's one big accent readout per context. Length, matching Route's --
	## the two contexts describe the same kind of thing and the collapsed-dock
	## readout is this same number.
	## The sum of the traced run's cell-to-cell steps, converted to real
	## distance. A river here is one drawable receiver chain, so a main stem is
	## measured from its own headwater, not from every source that feeds it.
	_accent_readout(sec, "Length", DccUnits.format_adaptive(float(_river.get("km", 0.0))),
		"This river's traced length, from its headwater to where it was clicked.")

	var order := int(_river.get("order", 0))
	## Rivers have no name generator in this engine -- the feature-naming
	## system covers continents, provinces, bays, mountain ranges and lakes,
	## but has no river form, so there is no toponym to print.
	_field(sec, "Name", "—",
		"Rivers are not named: a name made up here would appear " +
		"nowhere else in the world.", false)
	## The Strahler order, rescanned over every cell of this run and reported
	## as its maximum, which also decides the drawn stroke's colour. A
	## tributary's last point is its trunk's junction cell, so a short
	## tributary can report its trunk's order.
	_field(sec, "Order", "Strahler %d" % order,
		"How major a branch this river is in its drainage network (the Strahler " +
		"stream-order scale) -- also what colours it on the map.")
	_field(sec, "Source elevation", _m_text(float(_river.get("source_m", 0.0))),
		"Metres at the headwater cell this run was traced from. The row under " +
		"it is the fall from there to the mouth.")
	## Negative is possible and is not a bug: the traced chain follows an
	## aspect-projected receiver, and the later carve pass moves the height
	## field under it.
	_field(sec, "Fall", _m_text(float(_river.get("drop_m", 0.0))),
		"Source elevation minus mouth elevation.")
	## Ruling ES follow-up (RR-4): the white-water reaches and falls downstream of the picked cell, the
	## marks the map draws from x16. No row when the world could not classify (the keys are absent).
	if _river.has("rapids") and _river.has("falls"):
		_field(sec, "Rapids and falls", "rapids %d · falls %d" % [int(_river["rapids"]), int(_river["falls"])],
			"The separate white-water reaches and falls on this river from the picked cell down to where it ends, " +
			"from the same slope and rock rules the map draws them with (visible from about x16).")
	## Deliberately the maximum flow accumulation on the run, not the value at
	## the mouth: the polyline follows one receiver tree and the accumulation
	## was built on another, so discharge is not monotone downstream. Measured
	## on a 192x144 world, 194 of 773 runs peak above their own mouth -- the
	## mouth reading is the row below.
	_field(sec, "Discharge", "%s" % _thousands(float(_river.get("discharge", 0.0))),
		"This river's largest flow reading anywhere along its traced run, which " +
		"can be higher than the reading right at its mouth (see the row below).")
	_field(sec, "At the mouth", "%s" % _thousands(float(_river.get("mouth_discharge", 0.0))),
		"Flow accumulation at the outlet cell specifically -- what leaves this " +
		"river. See the Discharge row for why the two differ.")
	## The Discharge reading as an area. Rainfall-weighted, not a plain cell
	## count, so a wetter-than-average basin reads larger than its true area
	## and a drier one smaller; an unweighted area would need a second
	## whole-grid flow pass, too costly to run on a dock rebuild.
	_field(sec, "Catchment", DccUnits.format_area(float(_river.get("catchment_km2", 0.0))),
		"The drainage area feeding this river, weighted by rainfall rather than " +
		"a plain cell count -- so a wetter basin reads larger than its true area.")
	## **"Channel (drawn)", not "Channel width".** The number is twice the
	## drawing law's half-width, the width of the ink the map's river renderer
	## lays down, and it deliberately grows as the map's real extent shrinks so
	## a river stays visible on a zoomed-in sheet. On an 800 km / 192-cell
	## world that is ~1.9 cells, which converts to ~8 km: true of the drawn
	## channel, absurd of a river. Both units are printed, cells first, and the
	## row is named for what it measures.
	if _river.has("width_cells"):
		var wc := float(_river["width_cells"])
		var km := _cell_km()
		var span := ("%.2f cells" % wc) if km <= 0.0 else \
			("%.2f cells · %s" % [wc, DccUnits.format_adaptive(wc * km)])
		_field(sec, "Channel (drawn)", span,
			"How wide this river is drawn on the map, not a real hydraulic " +
			"measurement -- it is widened on purpose so a river stays legible " +
			"even on a zoomed-out sheet. The converted figure is the ground " +
			"distance that drawn width covers.")
	else:
		_field(sec, "Channel (drawn)", "—",
			"Not available -- this run's mouth has no measurable flow to size a " +
			"drawn width from.", false)
	## Exact, not estimated: a traced run stops at the first already-visited
	## cell and records that shared cell as its last point, so a tributary's
	## mouth is always a cell of its trunk.
	_field(sec, "Tributaries", str(int(_river.get("tributaries", 0))),
		"Traced runs that end on a cell of this one.")
	## The engine's own barge/raft gate, not a display convention: Strahler
	## order 3 and above is treated as navigable and discounts travel cost
	## across it; below 3 there is no discount. This row states the threshold;
	## the discount curve itself stays private to the routing cost.
	_field(sec, "Navigation", "Navigable" if order >= 3 else "Not navigable",
		"Rivers of this order or larger are treated as barge- or raft-navigable " +
		"and make travel across them cheaper for routing; smaller ones are not.")

	var actions := DccWidgets.group(sec, "Actions")
	## **Two actions, not three.** The "Hydrology" action that stood here was
	## defined by its own tooltip as "would report this river's Strahler order,
	## discharge and channel width"; all three are rows above now, so a button
	## that opens them would open what is already open. Removed rather than
	## re-labelled with a new pretext.
	##
	## The remaining two keep their disabled state, and both tooltips are
	## rewritten because both had gone false in the same way the audit's
	## dangerous class describes -- a control disabled for a reason that no
	## longer holds.
	## A river's course is re-derived from the flow field on every call, and
	## nothing writes an edited course back into that field, so a hand edit
	## would be discarded the next time the river is traced.
	var why := {
		"Edit geometry":
			"Would let you move the river's course by hand. This river's shape " +
			"comes from the terrain every time it is drawn, so an edit here " +
			"would be lost the next time the map recomputes it.",
		## The same missing input `landmark.rs` names for Portage (not River
		## confluence, which is built): no labelled drainage-basin entity.
		"Analyse catchment":
			"Would break the catchment down -- which sub-basins feed this river, and " +
			"where. The total is on the Catchment row above; what does not exist yet " +
			"is the breakdown, which needs a map of which basin each river belongs to.",
	}
	for label_text in ["Edit geometry", "Analyse catchment"]:
		var b := DccWidgets.action(actions, label_text, func(): pass)
		b.disabled = true
		b.tooltip_text = String(why[label_text])

## Metres, at the precision a metre reading in this shell can honestly carry:
## whole metres, since every elevation here is one cell's `field` value through
## `peak_m`, and no reading in this port resolves finer than a cell.
func _m_text(m: float) -> String:
	return "%s m" % _thousands(m)

# -- Landmark (Ruling AL) -----------------------------------------------

## The engine's display label for a kind key (`landmark_kinds()`), else the
## key made readable. The registry is static for the session and cached by the
## bridge, so this is a dictionary scan, never a `Gd<T>` crossing.
## Ruling FD item 3: the words for the kind a landmark is SHOWN as: the user's chosen pin kind when it has one
## (`PinPalette.label_for`, the palette's own words), else the engine's label for the generated kind.
## Ruling IW Q11: a placement's own label (a Temple raised as an Abbey or a Monastery) wins over its kind's.
func _landmark_shown_label(lm: Dictionary) -> String:
	if lm.has("kind_override"):
		return String(PinPaletteScript.label_for(String(lm["kind_override"])))
	if lm.has("label"):
		return String(lm["label"])
	return _landmark_label(String(lm.get("kind", "")))

## The display label of a landmark kind key from the engine's kind list, or the key capitalised when the engine does not
## list it. Never an invented label.
func _landmark_label(key: String) -> String:
	for k in bridge.landmark_kinds():
		if String((k as Dictionary).get("key", "")) == key:
			return String(k["label"])
	return key.capitalize()

## Every field `bridge.landmarks()` returns for one landmark, and nothing
## invented: `seed` is deliberately not exposed by `lib.rs::landmark_dict`.
func _build_landmark(body: Control) -> void:
	var sec := DccWidgets.section(body, "Landmark")
	var lm := _landmark
	var key := String(lm.get("kind", ""))
	## The engine's own label for landmark kind key '%s'. Ruling FD item 3: a kind the user chose reads as that kind, and
	## the tooltip keeps the generated one (the generation data never moved).
	_accent_readout(sec, "Kind", _landmark_shown_label(lm),
		("The landmark type this placement is (internal key: '%s')." % key) if not lm.has("kind_override")
		else ("Shown as %s: your choice from Change kind. Generated as %s ('%s'); Restore generated kind brings it back."
			% [_landmark_shown_label(lm), _landmark_label(key), key]))
	_field(sec, "Class", String(lm.get("class", "")).capitalize(),
		"The landmark class hierarchy. On the map the ring's " +
		"radius is the class: continental largest, local smallest.")
	_field(sec, "Elevation", _m_text(float(lm.get("elevation", 0.0))),
		"Metres above sea level at the landmark's cell, with the same metersPerUnit " +
		"anchoring the Sample panel uses.", true, true)
	_field(sec, "Importance", "%d%%" % roundi(100.0 * float(lm.get("importance", 0.0))),
		"Emergent importance, 0..1 -- computed from the world, never a rarity " +
		"roll. On the map it sizes the ring within its class (±25%).", true, true)
	_field(sec, "Suitability", "%d%%" % roundi(100.0 * float(lm.get("score", 0.0))),
		"Suitability score, 0..1: the weighted sum of the normalised terms " +
		"that could be measured here, divided by their total weight.", true, true)
	_field(sec, "Cell", "%d, %d" % [int(lm.get("x", 0)), int(lm.get("y", 0))],
		"Grid cell indices (x, y) the landmark was placed on.", true, true)
	## M9's temporal state (research §25), read live from the settlements at the Timeline year in force. The
	## row is absent -- not "Natural" -- when the world has no settlement at all: there is no record of people
	## either way, so any phase would be a claim.
	var phase: Dictionary = bridge.landmark_phase("%s@%d,%d" % [key, int(lm.get("x", 0)), int(lm.get("y", 0))])
	if phase.has("phase"):
		_field(sec, "Phase", String(phase["phase"]).capitalize(),
			"The lifecycle as the world stands at the current year: %s. It changes as the Timeline year moves." % String(phase.get("because", "")))
	var why := DccWidgets.group(sec, "Why it is here")
	var chain: Array = Array(lm.get("causal", []))
	if chain.is_empty():
		DccWidgets.note(why, "The engine recorded no causal chain for this landmark.")
		return
	## §22's causal chain, cause -> consequence -> landmark, with the measured
	## values the engine wrote into it -- this is what 'inspect' is for.
	for i in chain.size():
		DccWidgets.note(why, "%d. %s" % [i + 1, String(chain[i])])

# -- Icon (2026-09-27) -------------------------------------------------

## The icon family's name as the Icon tool and CARTO's automatic-placement
## chips say it. Only the keys whose `capitalize()` reads wrong are spelled
## out; a family this build does not know is still named, from its own key.
func _icon_family_label(key: String) -> String:
	match key:
		"poi": return "Pin icons"   ## Ruling IU item 7: the family; "Pins" is the tool and the user-pin set
		"seamarks": return "Sea marks"
	return key.capitalize()

## What the glyph is, by its own `slot` ("hamlet", "conifer", ...).
func _icon_title(ic: Dictionary) -> String:
	var slot := String(ic.get("slot", ""))
	return slot.capitalize() if slot != "" else _icon_family_label(String(ic.get("family", "")))

## The live row at `_icon_index`, or `{}` when that index no longer holds the
## icon that was clicked (a delete, a clear, a re-run of placement).
func _live_icon() -> Dictionary:
	var live: Dictionary = bridge.icon_get(_icon_index) if _icon_index >= 0 else {}
	if live.is_empty():
		return {}
	for k in ["x", "y", "family", "slot"]:
		if live.get(k) != _icon_data.get(k):
			return {}
	return live

## Every field `icon_get()` carries for the icon, what it was placed for, and
## the ground it stands on. Nothing is invented: a generated icon's source is
## found by its cell (the `floori` cell `map_overlay.gd::_mark_cell` keys
## marks by), and a row with no source says so instead of guessing one.
func _build_icon(body: Control) -> void:
	var sec := DccWidgets.section(body, "Icon")
	var ic := _live_icon()
	if ic.is_empty():
		DccWidgets.note(sec, "That icon is no longer in the icon list -- it was deleted, " +
			"cleared or replaced since it was clicked. Click it again on the map.")
		return
	var fam := String(ic.get("family", ""))
	var generated := String(ic.get("origin", "")) == "generated"
	_accent_readout(sec, "Kind", _icon_title(ic),
		"The icon's slot -- '%s' in the %s family." % [String(ic.get("slot", "")), _icon_family_label(fam)])
	## Edit-from-context: the card's own icon verbs (Move, Delete, Note) on the page.
	_element_actions(sec, "icon", _icon_index, _icon_title(ic))
	_field(sec, "Family", _icon_family_label(fam),
		"Which icon family the glyph belongs to; the family decides its shape on the map.")
	_field(sec, "Placed by", "Automatic placement" if generated else "Icon tool, by hand",
		"Generated icons come from CARTO's automatic placement; hand-placed ones from the Icon tool.")
	var gx := floori(float(ic.get("x", 0.0)))
	var gy := floori(float(ic.get("y", 0.0)))
	_field(sec, "Cell", "%d, %d" % [gx, gy], "Grid cell (x, y) the icon stands in.", true, true)
	_field(sec, "Scale", "%.2f×" % float(ic.get("scale", 1.0)), "The glyph's size multiplier.", true, true)
	var cell: Dictionary = bridge.sample_cell(gx, gy)
	_field(sec, "Elevation", _elevation_text(cell),
		"The ground under the icon, as the Sample panel reads it.", true, true)
	_field(sec, "Biome", _sample_field_text("biome", cell), "The biome at the icon's cell.")

	## What it stands for. Only the two families whose placement copies a
	## source's own cell can be traced back: PLACES (a settlement) and POI (a
	## landmark) -- `icon_bridge/generate.rs::icon_candidates`. Trees and sea
	## marks are scatter; they stand for their slot.
	var src := DccWidgets.group(sec, "Placed for")
	if not generated:
		DccWidgets.note(src, "Placed by hand -- it stands for whatever its author meant.")
		return
	match fam:
		"settlement":
			var sets: Array = bridge.settlements()
			for i in sets.size():
				var st: Dictionary = sets[i]
				if int(st.get("x", -1)) == gx and int(st.get("y", -1)) == gy:
					_field(src, "Settlement", String(st.get("name", "")),
						"The settlement at this icon's cell, which automatic placement put it on.")
					## PC-4: through the one selection path (was the dock's own pin).
					DccWidgets.action(src, "Show settlement", func(): app.select("settlement", i))
					return
			DccWidgets.note(src, "No settlement stands at this cell any more.")
		"poi":
			for lm: Dictionary in bridge.landmarks():
				if int(lm.get("x", -1)) == gx and int(lm.get("y", -1)) == gy:
					_field(src, "Landmark", _landmark_label(String(lm.get("kind", ""))),
						"The landmark at this icon's cell, which automatic placement put it on.")
					## PC-4: through the one selection path, by the row's index in the live list.
					var li := landmark_index_of(lm)
					DccWidgets.action(src, "Show landmark", func(): app.select("landmark", li))
					return
			DccWidgets.note(src, "The landmark this was placed for is gone: a later landmark " +
				"pass replaced the list. Re-run pin placement to match the current landmarks.")
		_:
			DccWidgets.note(src, "Scattered over the terrain by automatic placement; it " +
				"stands for its kind, not for a single feature.")

## A point of interest's name, or its kind when the user gave none (never an invented name).
func _poi_title(pd: Dictionary) -> String:
	var nm := String(pd.get("name", ""))
	return nm if nm != "" else String(pd.get("kind_label", "Pin"))

## The Context panel's page for a selected user-placed point of interest (Ruling EW item 4, CL-11): what the engine's
## store holds for it (`poi_get`: name, kind, cell) and the card's own verbs as buttons (`_element_actions`: Move, Rename,
## Delete, Note). Reads fresh from the bridge on every rebuild; an index the store no longer holds says so rather than
## showing a neighbour.
func _build_poi(body: Control) -> void:
	var sec := DccWidgets.section(body, "Pin")
	var pd: Dictionary = bridge.poi_get(_poi_index) if _poi_index >= 0 else {}
	if pd.is_empty():
		DccWidgets.note(sec, "That pin is no longer on the map -- it was deleted or the world was replaced " +
			"since it was picked. Pick it again on the map.")
		return
	_accent_readout(sec, "Name", _poi_title(pd), "The name you gave it; a pin with none is shown by its kind.")
	_field(sec, "Kind", String(pd.get("kind_label", "")), "What kind of place it is; it decides the pictogram on its pin.")
	_field(sec, "Cell", "%d, %d" % [floori(float(pd.get("x", 0.0))), floori(float(pd.get("y", 0.0)))],
		"Grid cell (x, y) the pin's tip stands in.", true, true)
	_element_actions(sec, "poi", _poi_index, _poi_title(pd))

## The Context panel's page for a selected label (Edit-from-context, Ruling EO / EQ item 2). What the engine's
## store holds for it (`label_get`: text, cell, size mode) and the card's own verbs as buttons. Reads fresh from the
## bridge on every rebuild; an index the store no longer holds says so rather than showing a neighbour.
func _build_label(body: Control) -> void:
	var sec := DccWidgets.section(body, "Label")
	var lb: Dictionary = bridge.label_get(_label_index) if _label_index >= 0 else {}
	if lb.is_empty():
		DccWidgets.note(sec, "That label is no longer in the label list -- it was deleted or the world was replaced " +
			"since it was picked. Pick it again on the map.")
		return
	var txt := String(lb.get("text", ""))
	_accent_readout(sec, "Text", txt if txt != "" else "(untitled)", "The label's text, as drawn on the map.")
	_field(sec, "Cell", "%d, %d" % [floori(float(lb.get("x", 0.0))), floori(float(lb.get("y", 0.0)))],
		"Grid cell (x, y) the label's anchor stands in.", true, true)
	_field(sec, "Size", "%.0f · %s" % [float(lb.get("size", 0.0)), String(lb.get("size_mode", ""))],
		"The label's size and whether it scales with the zoom.", true, true)
	_element_actions(sec, "label", _label_index, txt)

## The selected element's verbs as buttons: the SAME rows a right click or a tap's chips present
## (`GlobalTools.element_rows`), asked with a one-hit request, so this page is a third view of one implementation and
## never a second one (Ruling EO item 3). Rows are skipped when they only re-select (`Select`) -- the element is
## already selected here. On a touch form each button is floored to the 44 dp row (`role_px("row_min_h")`) on both
## axes, because this group is built on every rebuild after the fitters have run (`MISTAKES.md`, "Floor a control
## that a rebuild creates"). Draws nothing when the element has no row, rather than a dead control.
func _element_actions(parent: Control, kind: String, id: int, label: String) -> void:
	var req := {"domain": app.active_domain() if app != null else "", "hits": [{"kind": kind, "id": id, "label": label}]}
	var rows: Array = GlobalTools.element_rows(app, req)
	## Ruling FJ: the element rows no longer carry a note row; the card's ONE `note.open` row (`ContextNote.card_rows`, through
	## the broker) is appended here, so this page, the card and the phone sheet (which has no Note tab) offer the same single entry.
	if app.context_broker != null:
		rows.append_array(app.context_broker.note_rows(req))
	var grp: Control = null
	for r in rows:
		var rid := String((r as Dictionary).get("id", ""))
		if rid.ends_with("_select") or not bool((r as Dictionary).get("enabled", true)) or (r as Dictionary).has("children"):
			continue
		if grp == null:
			grp = DccWidgets.group(parent, "Actions")
			grp.name = "ElementActions"
		var cb: Callable = (r as Dictionary).get("callable", Callable())
		var b := DccWidgets.action(grp, String((r as Dictionary).get("label", rid)), cb)
		b.name = "Act_" + rid.replace(".", "_")  ## a node name cannot hold a dot
		if bool((r as Dictionary).get("danger", false)):
			b.add_theme_color_override("font_color", DccTheme.c("accent"))
		if DccTheme.is_tablet() or DccTheme.is_phone():
			## The phone's floor is in its own unit (`DccApp._ptap`: 44 reference px x short side / 412), the
			## tablet's the `row_min_h` role; neither fitter reaches a button built after the sheet was fitted.
			var t := float(app._ptap(44)) if DccTheme.is_phone() else float(DccTheme.role_px("row_min_h"))
			b.custom_minimum_size = Vector2(maxf(b.custom_minimum_size.x, t), maxf(b.custom_minimum_size.y, t))

# -- Faction ------------------------------------------------------------

## Builds the Faction context for `_faction_id`: the roster entry from `get_factions` (culture, government, ag-tech and so on), territory and province-count rows, the state religion row and an Actions group that opens the Factions window. Reads fresh from the bridge, never from a cached copy.
func _build_faction(body: Control) -> void:
	var sec := DccWidgets.section(body, "Faction")
	var mine: Array[Dictionary] = []
	for p in bridge.provinces():
		var d: Dictionary = p
		if int(d.get("faction", -1)) == _faction_id:
			mine.append(d)

	## RD-08: this used to list province names under "Roster" -- a list of
	## who claims the faction, not a reading of the faction itself. §6 calls
	## for a "roster entry", singular: `WorldGen::get_factions`
	## (`cartalith-godot/src/lib.rs:6559 fn get_factions`) carries the real
	## per-faction culture/government/ag-tech/colour/settlement_count, so that's
	## what fills this section now.
	##
	## (Citation history, because it is the point: this number has been wrong
	## three times. It read `3442`, then `6225`, then `6295` -- each re-derived
	## in good faith and each stale before it was committed, because other
	## agents were editing `lib.rs` in the same window. The third value was the
	## worst of them: `6295` had drifted into `civ_faction_territory_stats`'s
	## doc comment, whose `dict!` a few lines below carries a plausible
	## `"faction"` key -- so following the citation landed a reader in a
	## different function that *looks* like the right one, and this file calls
	## that function too, at `_build_faction`'s Territory row below. Corrected
	## the third time on 2026-08-31, in a pass with nothing else editing the
	## tree, and every number here now carries the symbol name beside it so the
	## next drift is a `grep` away instead of a silent lie.)
	var roster := _faction_roster(_faction_id)

	_field(sec, "Faction", str(_faction_id))
	## `Government` and `Ag. technology` ride the same `roster` dict `Culture`
	## does -- the `"government"` and `"ag_tech"` keys of `get_factions`'s own
	## `dict!` (`cartalith-godot/src/lib.rs:6578-6579`, the `"government"` and
	## `"ag_tech"` rows, two under `"culture"` at `:6365`) -- and were shown
	## nowhere in this dock, while
	## `faction_roster_window.gd`'s `_government_choice`/`_ag_tech_choice` rows
	## (`:432`, `:438`) both read *and* edit them. Named
	## with that window's own labels rather than a second vocabulary for the
	## same two fields. Found by the 2026-08-31 unwired audit.
	## No entry in the faction list for this faction id.
	if roster.is_empty():
		_field(sec, "Culture", "—",
			"No data for faction %d -- generate a world first." % _faction_id, false)
		_field(sec, "Government", "—",
			"No data for faction %d -- generate a world first." % _faction_id, false)
		_field(sec, "Ag. technology", "—",
			"No data for faction %d -- generate a world first." % _faction_id, false)
		## The same reason its three siblings carry, not an empty string. A
		## ghosted row whose tooltip says nothing is indistinguishable from a
		## control that is broken, and this one is neither -- the roster is
		## simply empty until a world exists. Found by the 2026-09-01
		## integration audit, which reported the empty argument twice.
		_field(sec, "Settlements", "—",
			"No data for faction %d -- generate a world first." % _faction_id, false)
	else:
		## PC-4 follow-up: a link that selects the culture when the engine lists it (desktop and tablet;
		## `_link_field()` is `_field()` itself on the phone, so the sheet's row is unchanged). A key the
		## list does not hold stays the plain field, with the same text as before.
		var cul_idx: int = app.culture_index(String(roster.get("culture", "")))
		if cul_idx >= 0:
			_link_field(sec, "Culture", String(roster.get("culture", "?")).capitalize(), "culture", cul_idx)
		else:
			_field(sec, "Culture", String(roster.get("culture", "?")).capitalize())
		## Government shows its vocabulary LABEL (G1-3, `GOVERNMENTS_SCOPE.md`
		## §4.4): `capitalize()` on the key read "City State" for "City-State"
		## and would only have read the G1 forms correctly by accident. A key
		## this build does not know is named as such, never prettified into
		## a plausible form; an absent one is dashed with its reason.
		_field(sec, "Government", _government_label(roster))
		## `capitalize()` is the same formatting `Culture` above uses, and it
		## reads the camelCase ag-tech keys (`traditionalAgrarian`) as words.
		_field(sec, "Ag. technology", String(roster.get("ag_tech", "?")).capitalize())
		_faction_colour_row(sec, roster)
		_field(sec, "Settlements", str(int(roster.get("settlement_count", 0))))

	## RD-06: `civ_faction_territory_stats(faction)` is real and live now --
	## same call `civilization_workspace.gd`'s `_tool_options_territory()`
	## already reads for the CIVIL ▸ Territory options row. Reads — only when
	## the answer is unknown: an empty dict, which is "no world" or "no claim
	## grid" (a project opened without its territory map), never a zeroed one,
	## so a genuine zero-cells faction still reads its zero.
	## `format_area`, not `format`: the linear factor squared, so 100 km² is
	## 38.6 mi² and not 62.1. Cells and contested cells are counts and carry no
	## unit, so only the middle term moves. **This is the same sentence, off the
	## same call, as `civilization_workspace.gd::_tool_options_territory()` --
	## the two are drawn from one dictionary and must not be able to disagree
	## about their unit.** That pair is why this line was converted here rather
	## than left to the whole-file `right_dock.gd` pass: it was the one raw-km
	## site whose twin had already moved.
	var stats := bridge.civ_faction_territory_stats(_faction_id)
	_field(sec, "Territory",
		("%d cells · %s · %d contested" % [
			int(stats.get("claimed_cells", 0)),
			DccUnits.format_area(float(stats.get("area_km2", 0.0))),
			int(stats.get("contested_cells", 0))]) if not stats.is_empty() else "—",
		"" if not stats.is_empty() else
			(FactionRosterWindow.NO_CLAIM_GRID if not roster.is_empty()
				else "No world generated -- generate one first."),
		not stats.is_empty())
	_field(sec, "Provinces", str(mine.size()))
	## §6's Faction context asks for "state religion", and it was dashed with a
	## reason that looked at the wrong source: *"get_provinces() doesn't carry
	## it and there is no get_faction_aggregates() binding."* Both halves are
	## true and neither is relevant -- **this row is built from `roster`, not
	## from `get_provinces()`**, and `get_factions()` has carried `"religion"`
	## since the roster window shipped -- the `"religion"` key of
	## `get_factions`'s `dict!` (`cartalith-godot/src/lib.rs:6578`, the
	## `"religion"` row; the citation read `6243`, then `6313`, and both had
	## drifted -- `6313` onto `civ_faction_territory_stats`'s own `"faction"`
	## row, which reads convincingly and is the wrong function. Third
	## correction, 2026-08-31; see the note on `get_factions` above).
	##
	## `roster` is fetched at the head of this same function, by the
	## `bridge.get_factions()` loop in `_build_faction` -- deliberately named
	## rather than numbered, since a self-citation into this file drifts every
	## time this file is touched. `Culture` two rows up already reads out of it. The binding was one
	## `.get()` away for as long as the row has said it was missing.
	##
	## Found by the 2026-08-31 unwired audit. Not stale WIRING -- a stale
	## REASON, which `audit_wiring.py` structurally cannot see: every `#[func]`
	## involved is called, and it is the tooltip that lies.
	## No entry in the faction list for this faction id.
	if roster.is_empty():
		_field(sec, "State religion", "—",
			"No data for faction %d -- generate a world first." % _faction_id, false)
	else:
		var rel := String(roster.get("religion", "")).strip_edges()
		## `"none"` is a real answer from `cartalith-civ`'s own vocabulary, not
		## an absence -- a faction with no state religion is a fact about the
		## world, so it prints rather than dashing.
		## FH-R1: a custom religion prints its own name and what it behaves as
		## (`get_factions()` carries `religion_name` only for one); a built-in
		## prints exactly as before.
		if roster.has("religion_name"):
			_field(sec, "State religion", CivilizationWorkspace._faction_religion_label(roster))
		else:
			## `"none"` keeps its old "None" here; any other key takes the shared
			## label (FH-R2 R2-1's appended religions do not capitalise to theirs).
			var shown := "—" if rel == "" else ("None" if rel == "none" else CivilizationWorkspace._religion_label(rel))
			_field(sec, "State religion", shown)
	## FH-1 (`FACTION_HUB_DESIGN.md` §4): this card is now a thin entry point,
	## and the one door from it into the Factions hub. It lands on
	## **Identity**, or on **Relations** when the card was opened naming a pair
	## (`_faction_pair >= 0`, `show_faction`'s `pair_with`) -- the pair is what
	## that caller was looking at, and FH-6 carries it into the hub as the third
	## argument so the Relations tab marks the same row this card marks.
	## `app` is this file's own reference (`Politics`/`Economy` below call
	## through it too), so no new dependency.
	## Always passes `_faction_id`: a bare open would land on the hub's
	## last-selected faction, not the one this card is headed by. Drawn even when
	## `roster` is empty: the hub's own roster handles an unknown id ("ignored,
	## not clamped") and is the way to add a faction.
	var open_actions := DccWidgets.group(sec, "Actions")
	DccWidgets.action(open_actions, "Open in Factions…", func() -> void:
		app.open_faction_roster(_faction_id,
			"relations" if _faction_pair >= 0 else "identity", _faction_pair))
	## PC-4 (§3.3, "A faction shows"): its capital and settlements in the shown year, and its
	## conflicts, every name a link. Desktop and tablet only (§3.11).
	if _panel_chrome():
		_build_faction_places(body)
	_build_faction_relations(body)
	if _panel_chrome():
		_build_faction_conflicts(body)

## How many of a faction's settlements Inspect lists by name. A labelled judgement (PC-4, 2026-11-08):
## the proposal says "its settlements in the shown year" and gives no count; a large faction holds
## hundreds, and Records ▸ Factions… (the Open in Factions… row above) lists every one.
const INSPECT_FACTION_PLACES := 12

## PC-4. The faction's capital and its settlements, largest first, from the live settlement list,
## whose `faction` is the holder in the year the civilisation layer was last moved to (PC-2's one
## year). Each name selects that settlement. A faction with no capital says so instead of naming one.
func _build_faction_places(body: Control) -> void:
	var all: Array = bridge.settlements()
	var mine: Array = []
	var capital := -1
	for i in all.size():
		var d: Dictionary = all[i]
		if int(d.get("faction", 0)) != _faction_id:
			continue
		mine.append(i)
		if bool(d.get("capital", false)) and capital < 0:
			capital = i
	var sec := DccWidgets.section(body, "Settlements" if mine.is_empty() else
		"Settlements · %d" % mine.size())
	if capital >= 0:
		_link_field(sec, "Capital", String((all[capital] as Dictionary).get("name", "(unnamed)")),
			"settlement", capital, "Select the capital.")
	else:
		_field(sec, "Capital", "—", "No settlement of this faction is marked as its capital.", false)
	if mine.is_empty():
		DccWidgets.note(sec, "It holds no settlement in the year the timeline shows.")
		return
	mine = DccWidgets.largest_first(mine, func(i): return int((all[i] as Dictionary).get("population", 0)))
	for i in mine.slice(0, INSPECT_FACTION_PLACES):
		var d: Dictionary = all[i]
		_link_field(sec, String(d.get("kind", "")).capitalize(), String(d.get("name", "(unnamed)")),
			"settlement", int(i), "Select this settlement (population %s)." % _thousands(float(d.get("population", 0))))
	if mine.size() > INSPECT_FACTION_PLACES:
		DccWidgets.note(sec, "And %d more: Open in Factions… lists every one." % (mine.size() - INSPECT_FACTION_PLACES))

## PC-4. The conflicts the faction is a side in (`conflict_list()` rows, whose `sides` are faction
## ids), each a link that selects it and its start year a link that moves the timeline. The section's
## node is `INSPECT_HISTORY_NODE` ("a faction's wars", `focus_section()`).
func _build_faction_conflicts(body: Control) -> void:
	var rows: Array = []
	for c in bridge.conflict_list():
		var cd: Dictionary = c
		if Array(cd.get("sides", PackedInt32Array())).has(_faction_id):
			rows.append(cd)
	var sec := DccWidgets.section(body, "Conflicts" if rows.is_empty() else "Conflicts · %d" % rows.size())
	sec.name = INSPECT_HISTORY_NODE
	if rows.is_empty():
		DccWidgets.note(sec, "Not a side in any drawn conflict.")
	for cd: Dictionary in rows:
		var cid := int(cd.get("id", -1))
		var cn := String(cd.get("name", ""))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", ROW_GAP)
		sec.add_child(row)
		_link(row, cn if cn != "" else "Conflict #%d" % cid, func(): app.select("conflict", cid),
			"Select this conflict.", {"kind": "conflict", "id": cid})
		row.add_child(DccTheme.spacer())
		_year_link(row, int(cd.get("start_year", 0)))

## `GUI_GAP_REGISTER.md` **RL-01**. Every relation this faction is a party to,
## with the pair the reader actually clicked marked. `civ_faction_relations()`
## is symmetric and derived per call (§40) — it is the same read
## `civilization_workspace.gd`'s own Relationships list makes, filtered here to
## one faction rather than restated, so the two cannot disagree about a value.
##
## Reads from the *other* side's point of view deliberately: this panel is
## already headed by one faction, so each row names who it is a relation *with*.
##
## **Re-laid out to `design/proposed-2026-09-05/Relations.dc.html`**, approved
## by the owner that day: swatch, name, standing score, stance chip, closed by
## a BALANCE bar. The design's own claim -- *"stance is a band over the
## standing score, not a stored field"* -- is what this engine already does, in
## `cartalith_civ::relations::stance_for()`, so the band edges are **not**
## restated in GDScript; see `STANCE_INK` for the one thing that is decided
## here and why the rest is not.
func _build_faction_relations(body: Control) -> void:
	var pairs: Array = bridge.civ_faction_relations()
	var mine: Array[Dictionary] = []
	for p in pairs:
		var d: Dictionary = p
		if int(d.get("a", -1)) == _faction_id or int(d.get("b", -1)) == _faction_id:
			mine.append(d)
	## `Relations · N`, which is the artboard's own heading (`RELATIONS · 5`).
	## The count shipped dropped on 2026-09-05 even though `mine.size()` is two
	## lines above it -- caught by the batch-34 verifier as layout drift. Bare
	## when empty, because the empty branch below replaces the list entirely and
	## `Relations · 0` would label a paragraph that already says there are none.
	var sec := DccWidgets.section(body,
		"Relations" if mine.is_empty() else "Relations · %d" % mine.size())
	if mine.is_empty():
		DccWidgets.note(sec,
			"No other faction to stand with or against. A relation needs two "
			+ "parties; add one in the faction roster.")
		return
	mine.sort_custom(func(x, y): return float(x.get("value", 0.0)) > float(y.get("value", 0.0)))
	## The approved row (`design/proposed-2026-09-05/Relations.dc.html`):
	## swatch, name, standing score, stance chip. The swatch is the other
	## faction's own `color_r/g/b` off `get_factions()`, through the
	## `_faction_roster()` lookup `_build_faction` and `_build_territory`
	## already share.
	##
	## `this year` in the artboard's section caption is **dashed**: relations
	## are derived per call and carry no year. `civ_faction_relations()`'s own
	## doc says so in as many words -- *"Derived and recomputed, never stored.
	## There is no relation on `CivData` … change over time [is] out of scope by
	## design, not by omission."* A year printed there would be a claim the
	## engine cannot make.
	var counts := {"allied": 0, "friendly": 0, "neutral": 0, "wary": 0, "hostile": 0}
	for d in mine:
		var other := int(d.get("b", -1)) if int(d.get("a", -1)) == _faction_id else int(d.get("a", -1))
		var other_name := String(d.get("b_name", "?")) if int(d.get("a", -1)) == _faction_id \
			else String(d.get("a_name", "?"))
		var stance := String(d.get("stance", "neutral"))
		if counts.has(stance):
			counts[stance] = int(counts[stance]) + 1
		_relation_row(sec, other, other_name, stance,
			int(round(100.0 * float(d.get("value", 0.0)))), other == _faction_pair,
			## The relationship stance word is a band over the combined score
			## below, not a separately stored value.
			"Border %d cells (%d%% of the widest on this map) · culture %+d · "
			% [int(d.get("border_cells", 0)),
				int(round(100.0 * float(d.get("border_fraction", 0.0)))),
				int(round(30.0 * float(d.get("culture_term", 0.0))))]
			+ "faith %+d · trade %+d · rivalry %d%%. The stance label above is "
			% [int(round(20.0 * float(d.get("religion_term", 0.0)))),
				int(round(25.0 * float(d.get("trade_term", 0.0)))),
				int(round(100.0 * float(d.get("rivalry_term", 0.0))))]
			+ "just this score sorted into a named range, not a separate fact.")
	_build_relation_balance(sec, counts, mine.size())

## One relation. The stance chip's word comes from the engine
## (`FactionRelation::stance`, which is `stance_for(value)` and therefore
## cannot disagree with the number beside it); only its **ink** is decided
## here, by `STANCE_INK`.
##
## The `▸ ` prefix marks the pair the reader clicked in CIVIL ▸ Relationships
## and is load-bearing: `_wiredfix_probe.gd` asserts on `"▸ %s" % rhs` in this
## dock's text to prove RL-01 stayed fixed.
func _relation_row(parent: Control, other_id: int, other_name: String, stance: String,
		score: int, marked: bool, tip: String) -> void:
	var tablet := DccTheme.is_tablet()
	var small := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var micro := DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_MICRO
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation",
		DccTheme.role_px("dock_row_gap") if tablet else 9)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.tooltip_text = tip
	parent.add_child(row)

	var roster := _faction_roster(other_id)
	var sw := ColorRect.new()
	sw.custom_minimum_size = Vector2(11, 11)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	## No roster row means no colour -- drawn as the dock's own inset rather
	## than as a plausible black or a palette guess.
	sw.color = Color8(int(roster.get("color_r", 0)), int(roster.get("color_g", 0)),
		int(roster.get("color_b", 0))) if not roster.is_empty() else DccTheme.c("sunken")
	row.add_child(sw)

	var shown := ("▸ %s" % other_name) if marked else other_name
	if _panel_chrome() and other_id > 0:
		## PC-4 (§3.3, "Every name is a link"): the other party selects. The `▸ ` mark stays in the
		## text, which `_wiredfix_probe.gd` reads.
		var nl := _link(row, shown, func(): app.select("faction", other_id), "Select %s." % other_name,
			{"kind": "faction", "id": other_id})
		nl.add_theme_font_size_override("font_size", small)
		nl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		nl.alignment = HORIZONTAL_ALIGNMENT_LEFT
		nl.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	else:
		var n := DccTheme.mono_label(shown, "accent" if marked else "text_secondary", small)
		n.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		n.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		row.add_child(n)
	var v := DccTheme.mono_label("%+d" % score, "text_ghost", micro)
	v.custom_minimum_size.x = 26
	v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(v)
	_stance_chip(row, stance)

## BALANCE (`Relations.dc.html`) -- how this faction's relations divide across
## the five stances, hostile on the left. Real counts, not a mood: each segment
## is `count / total` and the tooltip names both numbers.
func _build_relation_balance(parent: Control, counts: Dictionary, total: int) -> void:
	if total <= 0:
		return
	_caption_row(parent, "balance", "")
	var track := HBoxContainer.new()
	track.add_theme_constant_override("separation", 0)
	track.custom_minimum_size.y = 6
	track.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(track)
	for stance in ["hostile", "wary", "neutral", "friendly", "allied"]:
		var n := int(counts.get(stance, 0))
		if n <= 0:
			continue
		var seg := Panel.new()
		seg.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		seg.size_flags_stretch_ratio = float(n)
		seg.tooltip_text = "%d of %d %s" % [n, total, stance]
		seg.add_theme_stylebox_override("panel",
			DccTheme.flat(DccTheme.c(String(STANCE_INK.get(stance, "text_dim"))), 0))
		track.add_child(seg)
	var ends := HBoxContainer.new()
	ends.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var micro := DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO
	var lo := DccTheme.mono_label("hostile", "text_ghost", micro)
	lo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	ends.add_child(lo)
	ends.add_child(DccTheme.mono_label("allied", "text_ghost", micro))
	parent.add_child(ends)
	DccWidgets.note(parent,
		"Stance is a band over the standing score, not a stored field: a score that "
		+ "crosses a band edge renames the chip and nothing else. The edges live in "
		+ "the relations code and are not restated here -- this "
		+ "shell reads the word the engine ships beside the number. Relations carry no "
		+ "year: they are recomputed from territory, culture, faith and trade on every "
		+ "call and nothing about them is saved.")

## `bridge.get_factions()`'s own row for one faction id, or an empty
## Dictionary if this world has none (no world yet, or a stale id). Factored
## out of `_build_faction` on 2026-09-02 so `_build_territory` -- which needs
## the same lookup for the same reason (a swatch and a name, not a province
## roster) -- reads it rather than growing a second copy of the loop.
func _faction_roster(faction_id: int) -> Dictionary:
	for f in bridge.get_factions():
		var d: Dictionary = f
		if int(d.get("id", -1)) == faction_id:
			return d
	return {}

## Colour swatch + hex -- the same 11×11 `ColorRect` legend `layers_popover
## .gd`'s `_refresh_legend` already uses for a faction/layer colour, just
## right-aligned to match `_field()`'s own value column instead of a
## left-aligned legend list. `_field()` itself can't carry a swatch (its
## value is one `Label`), so this is a second, small row builder local to
## the one context that needs one.
func _faction_colour_row(parent: Control, roster: Dictionary) -> void:
	var r := int(roster.get("color_r", 0))
	var g := int(roster.get("color_g", 0))
	var b := int(roster.get("color_b", 0))
	var tablet := DccTheme.is_tablet()
	var fs := DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL
	var row := HBoxContainer.new()
	## Follows `_field()` rather than carrying its own figure -- this builder's
	## own doc above says it exists to match that row's value column, so it
	## takes that row's `ENV:961` gap with it.
	row.add_theme_constant_override("separation", ROW_GAP)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	var l := DccTheme.label("Colour", "text_dim", fs)
	_field_label_fit(l, row, "", _FIELD_LABEL_W)
	row.add_child(l)
	var trail := HBoxContainer.new()
	trail.add_theme_constant_override("separation", 6)
	trail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	trail.alignment = BoxContainer.ALIGNMENT_END
	var sw := ColorRect.new()
	sw.color = Color8(r, g, b)
	sw.custom_minimum_size = Vector2(11, 11)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	trail.add_child(sw)
	trail.add_child(DccTheme.label("#%02X%02X%02X" % [r, g, b], "text", fs))
	row.add_child(trail)
	parent.add_child(row)

# -- Measure --------------------------------------------------------------
#
# §4.5.1's original right-dock spec was one line -- "Segment table (bearing,
# length), total, straight-line vs along-path difference" -- and that is
# Distance mode, still built exactly that way below. The other five come from
# `design/Cartalith Measurement Toolbar.dc.html`, whose own caption puts the
# "readouts in the right dock". Every number in all six comes straight off an
# engine dict (`measure_result` / `measure_area` / `measure_radius` /
# `measure_vertical` / `measure_section`); nothing is derived a second time
# here, which is why there is no arithmetic in this section at all beyond the
# one along-path-minus-straight-line difference §4.5.1 asks for by name.

## The one number this mode's reading comes down to, in **canonical** units:
## `{value: float, unit: String}`, or an empty dictionary when there is no
## reading yet. `unit` is one of `km`, `km2`, `m`, `deg`.
##
## The single place the six modes' primary keys are named. Both the collapsed
## dock's readout and the saved-measurements store read it, so a mode whose key
## changes cannot come back right in one and wrong in the other -- which is the
## drift a second copy of this `match` would have invited.
##
## **The key is omitted, not defaulted.** A mode that has not been given enough
## points returns `{}` and every caller branches on that, rather than being
## handed a `0.0` that reads exactly like a real measurement of nothing.
func _measure_primary() -> Dictionary:
	if _measure_result.is_empty():
		return {}
	var segs: Array = _measure_result.get("segments", [])
	match _measure_mode:
		"area":
			if _measure_result.has("projected_km2"):
				return {"value": float(_measure_result["projected_km2"]), "unit": "km2"}
		"radius":
			if _measure_result.has("radius_km"):
				return {"value": float(_measure_result["radius_km"]), "unit": "km"}
		"vertical":
			if _measure_result.has("delta_m"):
				return {"value": float(_measure_result["delta_m"]), "unit": "m"}
		"section":
			if _measure_result.has("length_km"):
				return {"value": float(_measure_result["length_km"]), "unit": "km"}
		"bearing":
			## `has()`, not `get(.., 0.0)`: the engine OMITS `bearing_deg` for a zero-length leg
			## (found-bug sweep 2026-10-11, R6), and a defaulted 0.0 would read as "due north" and
			## be saved, copied and exported as a real measurement (MISTAKES.md, "Return, marshal or
			## default a value that can be absent").
			if not segs.is_empty() and (segs[0] as Dictionary).has("bearing_deg"):
				return {"value": float((segs[0] as Dictionary)["bearing_deg"]), "unit": "deg"}
		_:
			## Distance. `segments` empty means a one-point chain, which
			## `_build_measure_distance` already treats as no reading.
			if not segs.is_empty() and _measure_result.has("total_km"):
				return {"value": float(_measure_result["total_km"]), "unit": "km"}
	return {}

## The one reason a leg has no bearing, said wherever a bearing is dashed. The engine omits
## `bearing_deg` only for a zero-length leg or section (`infra_tools_bridge::compass_bearing`
## answers `None` when both endpoints are the same cell, and `measure_section` follows it), so
## this is the whole truth and not a guess. Found-bug sweep 2026-10-11, R6/G4.
const NO_BEARING_REASON := "zero length"

## A bearing key of a measure dictionary as the dock prints it: `"%03d°"`, or `"—"` when the
## engine omitted the key. **Never** a default number -- 0 reads as due north and 180 as due
## south, and a zero-length leg has neither (MISTAKES.md, "Return, marshal or default a value
## that can be absent"). Pure; reads only `d`.
static func _bearing_text(d: Dictionary, key: String) -> String:
	if not d.has(key):
		return "—"
	return "%03d°" % int(round(float(d[key])))

## The reciprocal of the same bearing key (`"%03d°"` of bearing + 180), or `"—"` when the key is
## absent for the same reason as `_bearing_text`. Pure; reads only `d`.
static func _reciprocal_text(d: Dictionary, key: String) -> String:
	if not d.has(key):
		return "—"
	return "%03d°" % int(round(fmod(float(d[key]) + 180.0, 360.0)))

## Why `overall_bearing_deg` is absent, as visible words. The engine omits it for fewer than two
## points and for a chain whose last point is its first (no direction either way); `point_count`
## tells the two apart. Pure; reads only `r`.
static func _overall_bearing_reason(r: Dictionary) -> String:
	if int(r.get("point_count", 0)) < 2:
		return "needs two points"
	return "chain ends on its start"

## The collapsed dock's one number, per mode. Values from `_measure_primary()`;
## the affixes ("r ", " section") and the per-mode precision are presentation
## and stay here.
func _measure_readout() -> String:
	if _measure_result.is_empty():
		return "no reading"
	var p := _measure_primary()
	match _measure_mode:
		"area":
			return DccUnits.format_area(float(p.get("value", 0.0)))
		"radius":
			return "r %s" % DccUnits.format(float(p.get("value", 0.0)))
		"vertical":
			## Metres, deliberately: `DccUnits` converts a *linear map distance*
			## between km/mi/nmi, and an elevation delta is neither -- nautical
			## miles of altitude is not a reading anyone wants. Left as metres
			## until a vertical-unit setting exists, which is its own question.
			return "%+.0f m" % float(p.get("value", 0.0))
		"section":
			return "%s section" % DccUnits.format(float(p.get("value", 0.0)))
		"bearing":
			return ("%03d°" % int(round(float(p["value"])))) if not p.is_empty() else "no bearing"
		_:
			return DccUnits.format(float(p.get("value", 0.0)), 1)

## Measure context body: dispatches on `_measure_mode` to the per-mode builder, defaulting
## to distance. Reads `_measure_result`; writes nothing.
func _build_measure(body: Control) -> void:
	match _measure_mode:
		"area": _build_measure_area(body)
		"radius": _build_measure_radius(body)
		"vertical": _build_measure_vertical(body)
		"section": _build_measure_section(body)
		"bearing": _build_measure_bearing(body)
		_: _build_measure_distance(body)

## Shared empty state for a Measure mode: a titled section holding only the click prompt,
## returned so callers can append to it. Draws nothing from the engine.
func _measure_empty(body: Control, title: String, prompt: String) -> VBoxContainer:
	var sec := DccWidgets.section(body, title)
	DccWidgets.note(sec, prompt)
	return sec

## Measure distance body: Total length, per-segment length and bearing (0 deg = north,
## clockwise, with the reciprocal), then the Derived block and the action row. Empty chain shows the
## prompt only. Reads `_measure_result`; writes nothing to the world.
func _build_measure_distance(body: Control) -> void:
	var segments: Array = _measure_result.get("segments", [])
	if segments.is_empty():
		_measure_empty(body, "Measure · distance",
			"Click the map to drop points. ⌫ drops the last one, Esc clears the chain. Nothing here writes to the world -- a reading persists until you clear it.")
		return
	var sec := DccWidgets.section(body, "Measure · distance")
	## Each leg measured through the same distance code every route length in
	## this port uses.
	_accent_readout(sec, "Total length", DccUnits.format(float(_measure_result.get("total_km", 0.0))),
		"Summed leg by leg, in the same real-world distance scale every route uses.",
		true)
	DccWidgets.note(sec, "%d segment%s · %d points" % [
		segments.size(), "" if segments.size() == 1 else "s",
		int(_measure_result.get("point_count", 0))])

	var segs := DccWidgets.group(sec, "Segments")
	for i in segments.size():
		var seg: Dictionary = segments[i]
		## A zero-length leg has no bearing key at all (the engine omits it): dash it with its
		## reason instead of printing 000° · ↺ 180°, which would claim a direction it lacks.
		if seg.has("bearing_deg"):
			_field(segs, "%d" % (i + 1), "%s · %s · ↺ %s" % [
				DccUnits.format(float(seg.get("km", 0.0))), _bearing_text(seg, "bearing_deg"), _reciprocal_text(seg, "bearing_deg")],
				"Bearing is this port's own convention: 0° = north, clockwise. ↺ is its reciprocal.")
		else:
			_field(segs, "%d" % (i + 1), "%s · — (%s)" % [
				DccUnits.format(float(seg.get("km", 0.0))), NO_BEARING_REASON],
				"This leg starts and ends on the same cell, so it has no direction: no bearing and no reciprocal.")

	_build_measure_derived(body)
	_build_measure_actions(body)

## Measure bearing body (two points: observer then target): bearing, reciprocal, distance, then
## Derived and actions. Empty shows the prompt. Reads `_measure_result`; writes nothing.
func _build_measure_bearing(body: Control) -> void:
	var segments: Array = _measure_result.get("segments", [])
	if segments.is_empty():
		_measure_empty(body, "Measure · bearing",
			"Click two points. The first is the observer, the second the target.")
		return
	var seg: Dictionary = segments[0]
	var sec := DccWidgets.section(body, "Measure · bearing")
	## Both rows dash together when the engine omitted `bearing_deg` (a zero-length leg), and the
	## reason is printed under them -- a bare dash would not say why.
	_accent_readout(sec, "Bearing", _bearing_text(seg, "bearing_deg"),
		"Grid y increases southward in every raster in this port, so 0° is north (-y), 90° east (+x), compass-clockwise.",
		true)
	_field(sec, "Reciprocal", _reciprocal_text(seg, "bearing_deg"))
	if not seg.has("bearing_deg"):
		DccWidgets.note(sec, "No bearing: %s. Both points are the same cell, so there is no direction to read." % NO_BEARING_REASON)
	_field(sec, "Distance", DccUnits.format(float(seg.get("km", 0.0)), 1))
	_build_measure_derived(body)
	_build_measure_actions(body)

## The canvas's DERIVED block. The three relief rows read `—` rather than a
## zero when `has_relief` is false -- a loaded save carries none of the
## substrate the height field needs, exactly as the Sample panel already says.
func _build_measure_derived(body: Control) -> void:
	var sec := DccWidgets.section(body, "Derived")
	var straight: float = float(_measure_result.get("straight_line_km", 0.0))
	var total: float = float(_measure_result.get("total_km", 0.0))
	var diff := total - straight
	_field(sec, "Straight line", DccUnits.format(straight, 1),
		("Along-path exceeds straight-line by %s." % DccUnits.format(diff, 1)) if diff > 0.01 else "")
	## `overall_bearing_deg` is omitted for fewer than two points and for a chain that ends on its
	## start (no direction): dash it with that reason, never 000° · ↺ 180°.
	if _measure_result.has("overall_bearing_deg"):
		_field(sec, "Overall bearing", "%s · ↺ %s" % [
			_bearing_text(_measure_result, "overall_bearing_deg"), _reciprocal_text(_measure_result, "overall_bearing_deg")])
	else:
		_field(sec, "Overall bearing", "— (%s)" % _overall_bearing_reason(_measure_result),
			"The first-to-last direction is undefined here: the engine reports none for fewer than two points or a chain that ends where it started.")
	var relief := bool(_measure_result.get("has_relief", false))
	_field(sec, "Sinuosity", ("%.2f" % float(_measure_result.get("sinuosity", 1.0))) if relief else "—",
		"Along-path over straight-line. 1.00 is a straight run.", relief)
	_field(sec, "Δ elevation", ("%+.0f m" % float(_measure_result.get("elevation_delta_m", 0.0))) if relief else "—",
		"First point to last, from the height field.", relief)
	_field(sec, "3D length", (DccUnits.format(float(_measure_result.get("total_km_3d", 0.0)), 1)) if relief else "—",
		"The chain followed over the ground rather than across the map.", relief)
	if not relief:
		DccWidgets.note(sec, "The three relief rows need the full world, which one opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24) lacks.")

## The canvas's foot: save · copy · CSV · plan journey, with the canvas's
## Saved measurements list above them.
##
## **All four are real now.** This block carried Copy alone until 2026-09-03,
## with a note arguing that "there is no saved-measurements store in this port
## and inventing one would be a persistence feature, not a measuring one". The
## owner ruled the other way and named the shape that makes the objection moot:
## the store is a caller-owned save **slot** (`annotations/measurements.json`)
## riding the `project_save_with_documents` channel the other five documents
## already use -- *"deliberately not a second persistence mechanism"*. So no
## new persistence was invented; this is the fifth caller of one that existed.
func _build_measure_actions(body: Control) -> void:
	_build_saved_measurements(body)
	var actions := DccWidgets.group(body, "Actions")
	var save_btn := DccWidgets.action(actions, "Save measurement", _on_measure_save)
	save_btn.disabled = _measure_primary().is_empty()
	DccWidgets.action(actions, "Copy reading", _on_measure_copy)
	var csv_btn := DccWidgets.action(actions, "Copy saved as CSV", _on_measure_csv)
	csv_btn.disabled = _saved_measurements.is_empty()
	DccWidgets.action(actions, "Plan a journey", _on_plan_journey)
	DccWidgets.note(actions,
		"Saved measurements travel in the project file and are dropped when the world is replaced: a measure " +
		"point is a grid cell, so a reading recalled over another world would draw a plausible line across " +
		"ground it was never taken on.")
	## Named rather than left to be discovered from a spreadsheet: the CSV is a
	## different promise from the readouts above it, which do follow the Units
	## preference (`DccUnits`, and every `_field` in this panel).
	DccWidgets.note(actions,
		"Copy reading puts THIS reading on the clipboard as tab-separated text. Copy saved as CSV puts the " +
		"list there in canonical km, km², metres and degrees -- never the Units preference, so the same " +
		"measurements export the same numbers on every machine.")

## The canvas's "Saved measurements" list. Newest first, the same order (and
## for the same reason) as the Sculpt stamp stack: the entry just added is the
## one most likely to be acted on.
##
## Absent rather than empty when nothing is saved. An always-drawn "nothing
## here yet" section would sit above every reading in the dock for the price of
## a sentence that the Save button below it already implies.
func _build_saved_measurements(body: Control) -> void:
	if _saved_measurements.is_empty():
		return
	var sec := DccWidgets.section(body, "Saved measurements")
	for i in range(_saved_measurements.size() - 1, -1, -1):
		_saved_measurement_row(sec, i)
	## Ruling HJ: disclose, never migrate. Names the rows (1-based, as the list prints them).
	var odd: Array = []
	for i in _saved_measurements.size():
		if suspect_zero_bearing(_saved_measurements[i]):
			odd.append("#%d" % (i + 1))
	if not odd.is_empty():
		var n := DccWidgets.note(sec, ZERO_BEARING_NOTE % ", ".join(odd))
		n.name = "ZeroBearingNote"
	DccWidgets.action(sec, "Clear all", _on_measure_clear_all)

## One row of the Saved measurements list for `_saved_measurements[i]`: `#n mode · value`
## label plus `recall` and `drop` buttons (bound to `_on_measure_recall`/`_on_measure_drop`). Tablet
## sizing uses `chip_min_h`/`row_min_h` roles. The value is display-converted; the store stays canonical.
func _saved_measurement_row(parent: Control, i: int) -> void:
	var e: Dictionary = _saved_measurements[i]
	var pts: PackedVector2Array = e.get("points", PackedVector2Array())
	var mode := String(e.get("mode", ""))
	var tablet := DccTheme.is_tablet()
	var readout_fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 20
	row.tooltip_text = "%d point%s, the first at cell %.1f · %.1f. Recall re-arms Measure in %s mode with these exact points, so the reading is taken again rather than replayed from a number." % [
		pts.size(), "" if pts.size() == 1 else "s",
		pts[0].x if not pts.is_empty() else 0.0, pts[0].y if not pts.is_empty() else 0.0,
		_measure_mode_label(mode)]
	var l := DccTheme.mono_label("#%d %s · %s" % [i + 1, _measure_mode_label(mode), _saved_value_text(e)],
		"text", DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	if suspect_zero_bearing(e):
		l.text += " ⚠"
		row.tooltip_text = "Zero-length bearing saved by an older build: 0° is not a real heading here. " + row.tooltip_text
	row.add_child(l)
	## §57 tier B, the same call the stamp-stack row makes: one row of many, so
	## `chip_min_h` rather than the discrete-action `btn_min_h`.
	for spec in [["recall", _on_measure_recall], ["drop", _on_measure_drop]]:
		var b := Button.new()
		b.flat = true
		b.focus_mode = Control.FOCUS_NONE
		b.text = String(spec[0])
		b.add_theme_font_size_override("font_size", readout_fs)
		if tablet:
			b.custom_minimum_size.y = DccTheme.role_px("chip_min_h")
		b.pressed.connect((spec[1] as Callable).bind(i))
		row.add_child(b)
	parent.add_child(row)

## Ruling HJ (2026-11-22): before found-bug sweep batch G (2026-10-11) a zero-length Bearing was saved as a
## defaulted 0 degrees. Saved projects may still hold one. They are disclosed where they are listed, never
## rewritten (a genuine due-north bearing is also 0, so the data cannot be told apart by value alone).
const ZERO_BEARING_NOTE := "%s: a 0° bearing between two identical points. Projects saved before 2026-10-11 stored a zero-length bearing as 0°, which is not a real heading. Left as saved; drop it and measure again if it is not wanted."

## True for a saved Bearing of exactly 0° whose two points coincide: the old zero-length default. Pure; reads only
## `e`, changes nothing. A 0° bearing between two different points is a real due-north reading and is NOT flagged.
static func suspect_zero_bearing(e: Dictionary) -> bool:
	if String(e.get("mode", "")) != "bearing" or String(e.get("unit", "")) != "deg" or float(e.get("value", 1.0)) != 0.0:
		return false
	var pts: PackedVector2Array = e.get("points", PackedVector2Array())
	return pts.size() >= 2 and pts[0] == pts[1]

## A saved entry's reading, converted for **display only** -- the store itself
## is canonical (see `_saved_measurements`), and `measurements_csv()`
## deliberately does not call this.
##
## A unit this build does not know is printed with the producer's own unit
## string rather than being assumed to be kilometres: §14.3's unknown-member
## rule, applied to a value instead of a member.
func _saved_value_text(e: Dictionary) -> String:
	if not e.has("value"):
		return "—"
	var v := float(e["value"])
	var unit := String(e.get("unit", ""))
	match unit:
		"km": return DccUnits.format(v, 1)
		"km2": return DccUnits.format_area(v)
		"m": return "%+.0f m" % v
		"deg": return "%03d°" % int(round(v))
		_: return "%.2f %s" % [v, unit]

## The display label of Measure mode `id` from `GlobalTools.MEASURE_MODES`, or the id itself
## when it is unknown (so a saved entry from a newer build still prints something true).
func _measure_mode_label(id: String) -> String:
	for m in GlobalTools.MEASURE_MODES:
		if String((m as Dictionary)["id"]) == id:
			return String((m as Dictionary)["label"])
	return id

## Seeds the Journey Planner with the chain this Measure reading was taken
## from, rather than opening it blank (owner report, 2026-09-22: "When using
## the measure tool there is an option to plan a journey. But this opens only
## the journey planner. It doesn't mutate the measure to a journey path.").
##
## Commits the measured points as a real committed route through the SAME
## three calls the INFRA Route tool's own ✓ Commit button makes
## (`infrastructure_workspace.gd::_commit_route()`) -- `route_begin("mixed")`
## matches that tool's own hardcoded mode (the reference's `_civCommitRoute`
## has no mode choice either; see that function's own note), so this reuses
## the one real commit path rather than inventing a second one that bypasses
## `civ_join_dijkstra_segs`'s least-cost solve. `GlobalTools.measure_points()`
## already returns grid cells -- the same points `_measure_click()` sends to
## `bridge.measure_add_point()` -- which is the exact coordinate space
## `route_append_stop`/`route_commit` take, so no conversion is needed.
##
## Falls back to a blank `open_journey_planner()` -- this button's behaviour
## before this fix -- for the two cases with nothing real to seed: fewer
## than two measured points (a route needs two stops), and no generated
## world (`bridge.route_begin` returns `false` before `generate()`).
func _on_plan_journey() -> void:
	var pts := GlobalTools.measure_points()
	if pts.size() < 2 or not app.bridge.route_begin("mixed"):
		app.open_journey_planner()
		return
	for p in pts:
		app.bridge.route_append_stop(p.x, p.y)
	var idx := app.bridge.route_commit()
	if idx < 0:
		app.open_journey_planner()
		return
	## The same one-liner `infrastructure_workspace.gd::_refresh_map_routes()`
	## uses after a real commit -- otherwise the route exists in the engine's
	## own list but does not appear on the map until something else happens
	## to repaint it.
	app.viewport.overlay.set_manual_routes(app.viewport.manual_routes())
	## F1 (owner, 2026-11-21: "a 897 km measure into a 206 km Journey"). The journey is a least-cost route between
	## the measured points, not the measured line: on a 2048 x 1311 world it is 1.06x to 4.5x the straight chain (it
	## walks round water and relief; measured 2026-11-23, `docs/evidence/f1-measure-journey-2026-11-23/`) and it
	## is never shorter. So the route says what it came from, in its own name (the planner's list shows the name and
	## the route's km), and the status line says why the two figures differ. A non-distance mode exports only the
	## points that mode places (Radius: centre and rim), so its reading (a circumference, an area) is a different
	## quantity from the journey's length and the name says which mode it came from.
	var measured_km := float(app.bridge.measure_result().get("total_km", 0.0))
	var planned_km := float(app.bridge.route_get(idx).get("km", 0.0))
	app.bridge.route_set_name(idx, plan_route_name(_measure_mode_label(_measure_mode), measured_km))
	app.set_status("hint", plan_route_status(measured_km, planned_km), "accent")
	app.open_journey_planner_with_route(idx)

## The name a route committed from a Measure reading carries: the mode and the straight length of the points
## exported, e.g. `From Distance measure (933 km straight)`. `plain`: the name is saved with the project (FX-13). Pure.
static func plan_route_name(mode_label: String, measured_km: float) -> String:
	return "From %s measure (%s straight)" % [mode_label, DccUnits.plain(DccUnits.format_thousands(measured_km))]

## The status line after Plan a journey: both figures and why they differ. Pure.
static func plan_route_status(measured_km: float, planned_km: float) -> String:
	return "Planned along terrain: %s; as measured (straight between the points): %s" % [
		DccUnits.format_thousands(planned_km), DccUnits.format_thousands(measured_km)]

## `Save measurement` button: appends the live reading (mode, points, value, unit) to
## `_saved_measurements` and rebuilds. Refuses with a hint when there is no reading yet. Saved
## entries persist in the project file on the next save, not here.
func _on_measure_save() -> void:
	var p := _measure_primary()
	var pts := GlobalTools.measure_points()
	if p.is_empty() or pts.is_empty():
		app.set_status("hint", "nothing to save yet -- place the points this mode needs first", "warn")
		return
	var e: Dictionary = {"mode": _measure_mode, "points": pts,
		"value": float(p["value"]), "unit": String(p["unit"])}
	_saved_measurements.append(e)
	## Ruling HA Q6 (`TOWN_LAYOUT_SAVE_SCOPE.md`): a saved measurement inside a town freezes it, as a pin does, so the
	## streets it measures are not redrawn under it by a later rule change. One undo step in the engine.
	if bridge != null:
		bridge.town_freeze_points(pts)
	app.set_status("hint",
		"saved #%d (%s) -- it goes into the project file on the next save" % [
			_saved_measurements.size(), _saved_value_text(e)], "accent")
	_rebuild()

## Ruling HA Q6: before the City Viewer applies "Re-lay with current rules" to settlement `index`, every saved
## measurement with a point in that town follows it: its points move as pins do (`town_relay_map_points`, a point that
## finds no match stays put). Its stored value and unit are dropped together (the row then dashes, the store's own rule
## above), since the old number no longer measures the moved points; Recall measures them again. Not undone with the
## re-lay: the shell owns this store, and the points stay valid places on the map either way.
func follow_town_relay(index: int) -> void:
	if bridge == null:
		return
	var moved := 0
	for i in _saved_measurements.size():
		var e: Dictionary = _saved_measurements[i]
		var pts: PackedVector2Array = e.get("points", PackedVector2Array())
		if not Array(pts).any(func(q: Vector2) -> bool: return bridge.town_at_point(q) == index):
			continue
		var to := bridge.town_relay_map_points(index, pts)
		if to.size() != pts.size() or to == pts:
			continue
		e["points"] = to
		e.erase("value")
		e.erase("unit")
		moved += 1
	if moved > 0:
		_rebuild()

## Saved row's `recall` button: re-arms Measure in that entry's mode with its exact points
## through `GlobalTools.recall_measurement`, so the reading is recomputed, not replayed. Ignores a
## stale index.
func _on_measure_recall(i: int) -> void:
	if i < 0 or i >= _saved_measurements.size():
		return
	var e: Dictionary = _saved_measurements[i]
	GlobalTools.recall_measurement(app, String(e.get("mode", "distance")),
		e.get("points", PackedVector2Array()))

## Saved row's `drop` button: removes entry `i` from `_saved_measurements` and rebuilds.
## Ignores an out-of-range index.
func _on_measure_drop(i: int) -> void:
	if i < 0 or i >= _saved_measurements.size():
		return
	_saved_measurements.remove_at(i)
	_rebuild()

## `Clear all` in Saved measurements: `clear_measurements()` then rebuild.
func _on_measure_clear_all() -> void:
	clear_measurements()
	_rebuild()

## `Copy saved as CSV`: puts `measurements_csv()` of the store (canonical units) on the
## clipboard and says so in the status bar. No-op when nothing is saved.
func _on_measure_csv() -> void:
	if _saved_measurements.is_empty():
		return
	DisplayServer.clipboard_set(measurements_csv(_saved_measurements))
	app.set_status("hint", "%d saved measurement%s copied as CSV, in canonical units" % [
		_saved_measurements.size(), "" if _saved_measurements.size() == 1 else "s"], "text_ghost")

## `Copy reading`: copies the live `_measure_result`'s scalar fields and one line per
## segment to the clipboard as tab-separated text. Reads only; arrays and dictionaries are skipped.
func _on_measure_copy() -> void:
	var lines: Array[String] = []
	for key in _measure_result.keys():
		var v = _measure_result[key]
		if v is Array or v is Dictionary:
			continue
		lines.append("%s\t%s" % [key, str(v)])
	for i in (_measure_result.get("segments", []) as Array).size():
		var seg: Dictionary = (_measure_result["segments"] as Array)[i]
		## An omitted bearing is copied as a dash with its reason, never as 0.00 deg.
		if seg.has("bearing_deg"):
			lines.append("segment %d\t%.4f km\t%.2f deg" % [i + 1, float(seg.get("km", 0.0)), float(seg["bearing_deg"])])
		else:
			lines.append("segment %d\t%.4f km\t— (%s)" % [i + 1, float(seg.get("km", 0.0)), NO_BEARING_REASON])
	## A key the engine omitted is named, so the clipboard text says "absent" rather than staying silent.
	if _measure_mode in ["distance", "bearing"] and not _measure_result.is_empty() and not _measure_result.has("overall_bearing_deg"):
		lines.append("overall_bearing_deg\t— (%s)" % _overall_bearing_reason(_measure_result))
	if _measure_mode == "section" and not _measure_result.is_empty() and not _measure_result.has("bearing_deg"):
		lines.append("bearing_deg\t— (%s)" % NO_BEARING_REASON)
	DisplayServer.clipboard_set("\n".join(lines))
	app.set_status("hint", "measurement copied to the clipboard", "text_ghost")

## Measure area body: projected (shoelace) area, true surface, perimeter, water subtracted,
## land area, centroid, bounding box and mean elevation, with a note when sampling was strided
## (only the projected area is exact then). Empty shows the prompt. Read-only.
func _build_measure_area(body: Control) -> void:
	if _measure_result.is_empty():
		_measure_empty(body, "Measure · area",
			"Click at least three points. The ring closes itself -- the edge back to the first point is always part of it.")
		return
	var r := _measure_result
	var sec := DccWidgets.section(body, "Measure · area")
	_accent_readout(sec, "Area · projected", DccUnits.format_area(float(r.get("projected_km2", 0.0))),
		"The exact shoelace figure over the ring's own vertices (polyArea, reference line 28290) times the map's km per cell. Never an estimate.",
		true)
	DccWidgets.note(sec, "true surface %s · %d vertices" % [
		DccUnits.format_area(float(r.get("true_surface_km2", 0.0))), int(r.get("vertices", 0))])
	_field(sec, "Perimeter", DccUnits.format(float(r.get("perimeter_km", 0.0))))
	_field(sec, "Water subtracted", "−%s" % DccUnits.format_area(float(r.get("water_km2", 0.0))),
		"Ocean and lake cells inside the ring." if bool(r.get("water_from_civ", false)) else
			"No water-body classification for this world (no civilisation layer, or one opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24)), so water here means \"below sea level\" -- it counts no lake standing above the waterline.")
	_field(sec, "Land area", DccUnits.format_area(float(r.get("land_km2", 0.0))))
	_field(sec, "Centroid", "%.0f E · %.0f N" % [float(r.get("centroid_x", 0.0)), float(r.get("centroid_y", 0.0))],
		"polyCentroid (reference line 28291) -- area-weighted, in grid cells.")
	_field(sec, "Bounding box", "%s × %s" % [DccUnits.format(float(r.get("bbox_w_km", 0.0))), DccUnits.format(float(r.get("bbox_h_km", 0.0)))])
	_field(sec, "Mean elevation", "%.0f m" % float(r.get("mean_elev_m", 0.0)))
	var stride := int(r.get("stride", 1))
	DccWidgets.note(sec, ("%d cells tested, every one inside the ring." % int(r.get("sampled_cells", 0))) if stride <= 1 else
		("%d cells tested at a stride of %d -- the projected area above is still exact; only the water split, the true surface and the mean elevation are sampled." % [int(r.get("sampled_cells", 0)), stride]))
	_build_measure_actions(body)

## Measure radius body (centre then a rim point): radius, diameter, circumference and
## enclosed pi r^2 area on the map plane (not clipped to the coast). Empty shows the prompt. Read-only.
func _build_measure_radius(body: Control) -> void:
	if _measure_result.is_empty():
		_measure_empty(body, "Measure · radius", "Click the centre, then a point on the rim.")
		return
	var r := _measure_result
	var sec := DccWidgets.section(body, "Measure · radius")
	_accent_readout(sec, "Radius", DccUnits.format(float(r.get("radius_km", 0.0))), "", true)
	_field(sec, "Diameter", DccUnits.format(float(r.get("diameter_km", 0.0))))
	_field(sec, "Circumference", DccUnits.format(float(r.get("circumference_km", 0.0))))
	_field(sec, "Enclosed area", DccUnits.format_area(float(r.get("area_km2", 0.0))),
		"πr² on the map plane. It is not clipped to the coastline -- use Area for a ring that follows real ground.")
	_build_measure_actions(body)

## `DeltaVertical.dc.html`, and the owner's 2026-09-05 ruling that this stays
## live in 2D and is **rotated to a horizontal profile, X = distance,
## Y = height**.
##
## **The two endpoints were never the whole reading.** `measure_vertical()` is a
## stateless query over exactly two cells -- it has no ground between them --
## so this asks `measure_section()` for the same A→B line at
## `PROFILE_SAMPLES` and draws that. Both come from the same
## `GlobalTools.measure_points()` chain, so the trace and the hero number
## cannot describe different lines. Measured at **0.60 ms** for the section
## call on a 2048x1311 world, which is why it is asked for on every rebuild
## rather than cached into a staleness problem.
##
## Six rows, all from the profile the artboard draws: HIGH/LOW POINT are
## `stats.max_m`/`min_m` with the km of the sample that holds each, TOTAL
## CLIMB/DESCENT are `ascent_m`/`descent_m` (the engine already signs the
## descent negative), MEAN GRADE is `measure_vertical()`'s own end-to-end
## `grade_pct`, and SAMPLES is `samples.size()` beside `spacing_m`.
##
## Without a profile -- no chain to read the points from, or an engine with no
## `measure_section` binding -- the six rows are dashed with that reason and
## the chart is not drawn. The hero, the endpoints and the grade are
## `measure_vertical()`'s own and still stand.
func _build_measure_vertical(body: Control) -> void:
	if _measure_result.is_empty():
		_measure_empty(body, "Measure · Δ vertical", "Click two points to read the drop between them.")
		return
	var r := _measure_result
	var sec := DccWidgets.section(body, "Measure · Δ vertical")
	_accent_readout(sec, "Δ vertical", "%+.0f m" % float(r.get("delta_m", 0.0)),
		"The height difference between the two clicked cells, B minus A. Metres in both "
		+ "unit modes: DccUnits converts a linear map distance, and an elevation delta is "
		+ "not one.", true)
	DccWidgets.note(sec, "A %s m → B %s m · %s apart" % [
		_thousands(float(r.get("p1_elev_m", 0.0))), _thousands(float(r.get("p2_elev_m", 0.0))),
		DccUnits.format(float(r.get("horizontal_km", 0.0)), 1)])

	var pts := GlobalTools.measure_points()
	var prof: Dictionary = {}
	if pts.size() >= 2:
		prof = bridge.measure_section(pts[0].x, pts[0].y, pts[1].x, pts[1].y, PROFILE_SAMPLES)
	var samples: Array = prof.get("samples", [])
	var stats: Dictionary = prof.get("stats", {})
	## **These two branches shipped inverted on 2026-09-05 and were caught by a
	## verifier the same day**: each state was dashed with the other state's
	## cause. `pts.size() >= 2` is the case where the chain IS live and
	## `measure_section()` above was actually called, so an empty result means
	## the engine could not answer -- not that the chain went stale. The probe
	## could not see it because it only exercises the path where samples exist.
	var no_profile := ("The two points are live and the engine was asked, but it "
		+ "returned no samples for the ground between them." if pts.size() >= 2 else
		"Measure needs two points. Drop A and B on the map with the Measure tool "
		+ "and the profile fills in.") if samples.is_empty() else ""

	if not samples.is_empty():
		_profile_chart(sec, samples, stats, float(prof.get("length_km", 0.0)),
			"The ground between A and B: X is distance along the line, Y is height. The "
			+ "trace fills min…max and no vertical exaggeration is applied.")

	var hi_km := 0.0
	var lo_km := 0.0
	if not samples.is_empty():
		var hi_m := float(stats.get("max_m", 0.0))
		var lo_m := float(stats.get("min_m", 0.0))
		var best_hi := -INF
		var best_lo := INF
		for s in samples:
			var d: Dictionary = s
			var e := float(d.get("elev_m", 0.0))
			if e > best_hi:
				best_hi = e
				hi_km = float(d.get("km", 0.0))
			if e < best_lo:
				best_lo = e
				lo_km = float(d.get("km", 0.0))
		_field(sec, "High point", "%s m · %s" % [_thousands(hi_m), DccUnits.format(hi_km)],
			"The highest sample on the line, and how far along it stands.")
		_field(sec, "Low point", "%s m · %s" % [_thousands(lo_m), DccUnits.format(lo_km)],
			"The lowest sample on the line, and how far along it stands.")
		_field(sec, "Total climb", "+%s m" % _thousands(float(stats.get("ascent_m", 0.0))),
			"Every rise between consecutive samples, summed -- so a line that goes up, "
			+ "down and up again climbs more than its endpoints differ by.")
		_field(sec, "Total descent", "%s m" % _thousands(float(stats.get("descent_m", 0.0))),
			"Every fall between consecutive samples, summed. Already negative from the "
			+ "engine.")
	else:
		_field(sec, "High point", "—", no_profile, false)
		_field(sec, "Low point", "—", no_profile, false)
		_field(sec, "Total climb", "—", no_profile, false)
		_field(sec, "Total descent", "—", no_profile, false)

	_field(sec, "Mean grade", "%.2f %%" % float(r.get("grade_pct", 0.0)),
		"Rise over run end to end -- %.2f° of angle, over a 3D distance of %s. It says "
		% [float(r.get("angle_deg", 0.0)),
			DccUnits.format(float(r.get("distance_3d_km", 0.0)), 1)]
		+ "nothing about the ground in between, which is what the profile above is for.")
	if samples.is_empty():
		_field(sec, "Samples", "—", no_profile, false)
	else:
		_field(sec, "Samples", "%d · 1 per %s" % [samples.size(),
			DccUnits.format(float(prof.get("spacing_m", 0.0)) / 1000.0, 1)],
			"What the profile above was sampled at. 121, not 120: the prototype's own "
			+ "header says 120 while its loop runs i = 0 to n inclusive with n = 120 "
			+ "(05-right-dock-and-bars.md section 5.7, defect 2). The spacing figure is "
			+ "consistent with 120 intervals.")

	DccWidgets.note(sec,
		"The canvas gates this pair on 3D relief and disables it in 2D. This port reads the same height field either way, " +
		"so it stays live in both -- there is nothing the 3D view knows about elevation that the 2D one does not.")
	_build_measure_actions(body)

## The canvas's state 2 dock: SAMPLED FIELDS, SECTION LINE, CROSSINGS. The
## profile itself is the strip's (`section_strip.gd`); this is everything
## about the line that is a number rather than a curve.
func _build_measure_section(body: Control) -> void:
	if _measure_result.is_empty():
		_measure_empty(body, "Measure · cross-section",
			"Click A then B. The profile draws in the strip under the map; scrubbing it marks the sampled cell on the map.")
		return
	var r := _measure_result
	var stats: Dictionary = r.get("stats", {})
	var samples: Array = r.get("samples", [])

	var sec := DccWidgets.section(body, "Section line")
	_accent_readout(sec, "Length", DccUnits.format(float(r.get("length_km", 0.0))), "", true)
	## `bearing_deg` is omitted for a zero-length section (A and B the same cell): dash it, say why.
	_field(sec, "Bearing", _bearing_text(r, "bearing_deg"),
		"" if r.has("bearing_deg") else "A and B are the same cell, so the line has no direction.")
	if not r.has("bearing_deg"):
		DccWidgets.note(sec, "No bearing: %s. A and B are the same cell." % NO_BEARING_REASON)
	_field(sec, "3D length", DccUnits.format(float(r.get("length_3d_km", 0.0))),
		"Following the sampled ground rather than the map plane.")
	_field(sec, "Samples · spacing", "%d · %s" % [samples.size(),
		DccUnits.format(float(r.get("spacing_m", 0.0)) / 1000.0, 1)])

	var st := DccWidgets.section(body, "Profile statistics")
	_field(st, "min · max", "%.0f m · %.0f m" % [float(stats.get("min_m", 0.0)), float(stats.get("max_m", 0.0))])
	_field(st, "mean", "%.0f m" % float(stats.get("mean_m", 0.0)))
	_field(st, "ascent", "%+.0f m" % float(stats.get("ascent_m", 0.0)))
	_field(st, "descent", "%.0f m" % float(stats.get("descent_m", 0.0)))
	_field(st, "net Δ", "%+.0f m" % float(stats.get("net_m", 0.0)))
	_field(st, "mean · max slope", "%.1f° · %.1f°" % [
		float(stats.get("mean_slope_deg", 0.0)), float(stats.get("max_slope_deg", 0.0))])
	_field(st, "above 2 000 m", DccUnits.format(float(stats.get("above_2000m_km", 0.0))))
	_field(st, "river crossings", str(int(stats.get("river_crossings", 0))))
	_field(st, "ridge crossings", str(int(stats.get("ridge_crossings", 0))),
		"A local maximum standing at least 100 m above the lower of the two valleys flanking it. That prominence floor is this port's own -- nothing in the reference defines a ridge crossing.")
	_field(st, "shore crossings", str(int(stats.get("shore_crossings", 0))))

	var cr := DccWidgets.section(body, "Crossings")
	var crossings: Array = r.get("crossings", [])
	if crossings.is_empty():
		DccWidgets.note(cr, "The line crosses no river, ridge or shoreline.")
	else:
		for c in crossings:
			var cd: Dictionary = c
			_field(cr, DccUnits.format(float(cd.get("km", 0.0))), String(cd.get("label", "")),
				"%.0f m at this crossing." % float(cd.get("elev_m", 0.0)))
		## **Corrected with §2.2's binding.** This read "no river entity crosses
		## the GDExtension boundary (see this dock's own River context), so
		## there is no toponym to print" -- and the first half stopped being
		## true the day `get_rivers()`/`river_at()` landed. The conclusion is
		## unchanged and the reason is now the real one: `naming::FeatureKind`
		## has no river form, so nothing names a river in the first place.
		DccWidgets.note(cr,
			"Rivers are described by Strahler order, not by name: nothing in Cartalith names a river, " +
			"so there is no name to print here.")
	_build_measure_actions(body)

# ======================================= Saved measurements, on disk (F10) ====
#
# `annotations/measurements.json` -- registered in `cartalith-io`'s
# `DOCUMENT_SLOTS` on 2026-09-03 and **caller-owned**, so the shell writes it
# and the engine carries it without modelling it. `entities/journeys.json`
# used to be the other example of this shape; `STORY_PLANNING_SCOPE.md` SP-1
# gave it a real engine type (`cartalith_civ::travel_library::Journey`) and
# moved it to `ENGINE_OWNED_SLOTS` (`project_bridge.rs`), so this slot is now
# the caller-owned one of its kind (`SAVEFILE_COMPAT.md` §6.5, §11.4).
#
# The owner's ruling was that a measurement store is a save SLOT and
# "deliberately not a second persistence mechanism", and that is what this is:
# `app.gd::_project_documents()` merges the text below into the same dictionary
# `project_save_with_documents` already takes for the other five documents, and
# `project_open` hands it back byte for byte. Nothing new was opened, written
# or scheduled -- this file is the sixth caller of one channel.
#
# The three functions that do the work are `static` so a probe can exercise the
# document and the CSV with no world, no bridge and no dock: everything below
# that is not static is one line of plumbing over them.

## This dock's half of the project file, as JSON **text**, or `""` when there
## is nothing to write.
##
## Empty string rather than an empty document, the same contract
## `project_bridge.rs::paint_document_json()` states for its own slot: an
## absent slot and an empty one read the same to a parser and differ to anyone
## diffing two saves.
func measurements_document() -> String:
	if _saved_measurements.is_empty():
		return ""
	var g: Vector2i = bridge.grid_size() if bridge != null else Vector2i.ZERO
	return measurements_document_text(_saved_measurements, g.x, g.y)

## `entries` in the `_saved_measurements` shape -> the slot's text.
##
## `gw`/`gh` are **this world's** grid, and they are the whole of the
## world-anchoring answer: a measure point is a fractional grid cell, so the
## grid the points were clicked on is what a reader needs to know whether they
## still mean anything. Same two members, same names and same reason as
## `drafts/paint.json`'s (`PaintDoc`), so a second implementation meets one
## rule rather than two.
##
## `Vector2` becomes a two-element array because JSON has no vector -- the same
## conversion `journey_planner_view.gd::journeys_document()` made for its own
## `trim` field before `STORY_PLANNING_SCOPE.md` SP-1 moved that slot to
## `ENGINE_OWNED_SLOTS` and stubbed this file's counterpart out.
static func measurements_document_text(entries: Array, gw: int, gh: int) -> String:
	var out: Array = []
	for raw in entries:
		var e: Dictionary = raw
		var d: Dictionary = {"mode": String(e.get("mode", "distance"))}
		var arr: Array = []
		for p in (e.get("points", PackedVector2Array()) as PackedVector2Array):
			arr.append([p.x, p.y])
		d["points"] = arr
		## Omitted **together**, never written as a zero: a mode that produced
		## no single number has no value, and `0.0 km` is a measurement.
		if e.has("value") and _is_num(e["value"]):
			d["value"] = float(e["value"])
			d["unit"] = String(e.get("unit", ""))
		out.append(d)
	return JSON.stringify({"gw": gw, "gh": gh, "measurements": out})

## The inverse: `{ok: bool, reason: String, entries: Array}`.
##
## **A grid mismatch refuses the whole document.** Three answers were open --
## refuse, carry the entries with a staleness mark, or clear -- and this is
## refuse-then-clear, which is the answer this port has already given twice for
## the same question. `WorldGen::absorb` clears the vault's links and snapshots
## on every path that replaces a world; `project_open` refuses a
## `drafts/paint.json` whose `gw`/`gh` are not this world's, because a layer
## decoded against another grid is a scrambled picture rather than a smaller
## one. A staleness mark is the worst of the three here specifically: the number
## on a measurement stays readable and plausible while the points under it have
## come to name different ground.
##
## The document is left in the archive either way. Refusing to *show* a reading
## is not a reason to delete it from the file, and `app.gd` says so on screen.
static func measurements_from_document(text: String, gw: int, gh: int) -> Dictionary:
	var parsed = JSON.parse_string(text)
	if not (parsed is Dictionary):
		return {"ok": false, "entries": [],
			"reason": "annotations/measurements.json is not an object"}
	var doc: Dictionary = parsed
	var dgw := int(doc.get("gw", 0))
	var dgh := int(doc.get("gh", 0))
	if dgw != gw or dgh != gh:
		return {"ok": false, "entries": [],
			"reason": "these measurements were taken on a %dx%d grid and this world is %dx%d; a measure point is a grid cell and does not carry over" % [dgw, dgh, gw, gh]}
	var arr = doc.get("measurements", [])
	if not (arr is Array):
		return {"ok": false, "entries": [],
			"reason": "annotations/measurements.json carries no measurements array"}
	var entries: Array = []
	for raw in (arr as Array):
		if not (raw is Dictionary):
			continue
		var e: Dictionary = raw
		var praw = e.get("points", [])
		if not (praw is Array):
			continue
		var pts := PackedVector2Array()
		for p in (praw as Array):
			## Type-guarded, not just size-guarded. `float(<null>)` is not a
			## conversion in GDScript, it is a runtime error ("Invalid call.
			## Nonexistent float constructor") that aborts this whole function
			## -- so one malformed coordinate silently discarded every healthy
			## measurement beside it, and the caller's `ok == false` branch then
			## cleared the in-memory list too. Measured before the fix: a
			## document with one bad entry and one good one recovered zero.
			if p is Array and (p as Array).size() == 2 \
					and _is_num((p as Array)[0]) and _is_num((p as Array)[1]):
				pts.append(Vector2(float(p[0]), float(p[1])))
		## A measurement with no points is not a measurement -- it is the one
		## thing the reading cannot be recomputed or recalled from.
		if pts.is_empty():
			continue
		var out_e: Dictionary = {"mode": String(e.get("mode", "distance")), "points": pts}
		## `has()` is not enough: **this build writes `"value":null` itself**
		## when a mode produced a NaN (Godot warns about it at the writer), and
		## `float(null)` is the same aborting runtime error as above. A null
		## value means the same thing an absent key means -- no reading -- so
		## it takes the same path: omit the pair and let the list dash the row,
		## rather than lose the measurement's points along with it.
		if e.has("value") and _is_num(e["value"]):
			out_e["value"] = float(e["value"])
			out_e["unit"] = String(e.get("unit", ""))
		entries.append(out_e)
	return {"ok": true, "entries": entries, "reason": ""}

## Is `v` a number this build can convert without raising?
##
## `float(<null>)` and `float(<Dictionary>)` are runtime errors in GDScript,
## not conversions, and a raise inside a restore loop takes the whole document
## with it. Kept as one predicate so the point reader and the value reader
## cannot drift into two different ideas of "numeric".
static func _is_num(v: Variant) -> bool:
	return typeof(v) == TYPE_FLOAT or typeof(v) == TYPE_INT

## The saved list as CSV text.
##
## **Canonical units, always.** `unit` names them per row and is
## `km`/`km2`/`m`/`deg` whatever `DccSettings.units_mode()` is set to. A CSV
## whose numbers moved with a display preference would not be an export -- it
## would be a screenshot of one session's settings, with nothing in the file
## saying which. `DccUnits`' own header draws the same line for the same
## reason, quoting the reference: *"units: display-only. Canonical storage
## stays km"*.
##
## One row per measurement over a fixed six-column header, rather than a column
## per mode's own fields. The six modes measure different things -- a bearing
## has no length, an area has no elevation drop -- so a wide table would carry
## an empty cell for every mode a row is not; `value`+`unit` is the shape a
## heterogeneous readings table actually has.
##
## An absent reading writes an **empty cell**, which is CSV's own way of saying
## "no value" and is not `0`.
##
## `points_cells` is the coordinate list in grid cells, semicolon-separated and
## quoted: it is the one part of a measurement a spreadsheet cannot recompute
## from the other columns.
static func measurements_csv(entries: Array) -> String:
	var lines: Array[String] = ["index,mode,point_count,value,unit,points_cells"]
	for i in entries.size():
		var e: Dictionary = entries[i]
		var pts: PackedVector2Array = e.get("points", PackedVector2Array())
		var coords: Array[String] = []
		for p in pts:
			coords.append("%.4f %.4f" % [p.x, p.y])
		lines.append("%d,%s,%d,%s,%s,\"%s\"" % [
			i + 1, String(e.get("mode", "")), pts.size(),
			("%.4f" % float(e["value"])) if e.has("value") else "",
			String(e.get("unit", "")), ";".join(coords)])
	return "\n".join(lines)

## `app.gd::_restore_project_documents()` calls this once per project open with
## whatever the archive's slot held -- `""` when it carried none, which is a
## genuine "this project has no measurements" and clears the list, for the same
## reason `restore_journeys_document()` clears its own: keeping them is how
## project A's readings follow the reader into project B and get written into
## B's archive on the next save.
##
## Returns the sentence the person is owed, or `""` when there is nothing to
## say. No identity guard of the kind the journey planner needs: `app.gd` calls
## this only from `_load_project()`, the one place a new set of documents
## actually arrives.
func restore_measurements_document(text: String) -> String:
	var note := ""
	if text.strip_edges() == "":
		clear_measurements()
	else:
		var g: Vector2i = bridge.grid_size() if bridge != null else Vector2i.ZERO
		var r := measurements_from_document(text, g.x, g.y)
		if bool(r.get("ok", false)):
			_saved_measurements = r.get("entries", [])
		else:
			## The outgoing project's readings go either way: they were grid
			## cells of a world that is no longer on screen.
			clear_measurements()
			note = String(r.get("reason", ""))
	if _context == CTX_MEASURE:
		_rebuild()
	return note

## Empties the store because the world its points were grid cells of is gone.
##
## Public: `setup()` connects it to `generation_finished` and to the world-less
## half of `world_loaded`, `restore_measurements_document()` calls it when a
## newly opened project carries no measurements of its own, and the list's own
## Clear all button calls it. Deliberately does not rebuild -- every caller
## either rebuilds already or is about to.
func clear_measurements() -> void:
	_saved_measurements = []

## How many measurements are saved with this world (`DccApp.own_work`).
func saved_measurement_count() -> int:
	return _saved_measurements.size()

## FX-08b: the saved measurements' points after "Center landmasses" (`DccApp._on_world_turned`); `turn` takes and answers
## a point list. The readings stay: a turn changes no distance.
func turn_measurements(turn: Callable) -> void:
	for e in _saved_measurements:
		e["points"] = turn.call(e["points"])

# -- Region select --------------------------------------------------------

## §4.5.1's own right-dock spec: "Extent in both units, cell count, tile
## estimate per LOD, and Send to Data > Export." `region_get()`'s
## `tile_estimates` is `infra_tools_bridge::REGION_LOD_GRIDS`' own three-tier
## ladder -- see that constant's doc comment for why this port picked one
## with no reference precedent to match.
func _build_region(body: Control) -> void:
	var sec := DccWidgets.section(body, "Region select")
	if _region_result.is_empty():
		DccWidgets.note(sec, "Drag a marquee on the map to select a region.")
		return
	## `05-right-dock-and-bars.md` §1.6 left `regionRows` `UNSPECIFIED:` because
	## the delivered prototype was truncated; the 2026-08-31 re-export supplies it
	## (`Cartalith DCC Environment.dc.html`, the `const regionRows` line in
	## `valsCore()`), and its **first** row is the origin -- `X · Y` in cells.
	## This panel had every other row and never said *where* the marquee was, so
	## two different rects of the same size read identically. `region_get()`
	## (`cartalith-godot/src/lib.rs`, `fn region_get`) has carried `x`/`y` all
	## along; nothing had to move on the engine side.
	##
	## Read through `has()` rather than `get(k, 0)`: cell `0 · 0` is the map's own
	## north-west corner and a perfectly legal marquee origin, so a defaulted zero
	## would be indistinguishable from a real one.
	if _region_result.has("x") and _region_result.has("y"):
		_field(sec, "Origin",
			"%d · %d cells" % [int(_region_result["x"]), int(_region_result["y"])])
	else:
		## The region lookup answered without an x/y position.
		_field(sec, "Origin", "—",
			"The marquee's corner position is not readable. " +
			"The extent below is still exact.", false)
	_field(sec, "Extent",
		"%d × %d cells" % [int(_region_result.get("w", 0)), int(_region_result.get("h", 0))])
	_field(sec, "Extent (%s)" % DccUnits.suffix(),
		"%s × %s" % [DccUnits.format(float(_region_result.get("w_km", 0.0))),
			DccUnits.format(float(_region_result.get("h_km", 0.0)))])
	## §1.6's `CELLS` row is `toLocaleString('en-US')` -- grouped. A marquee over
	## a working-resolution map runs to seven digits, and `str()` printed them
	## unbroken.
	_field(sec, "Cells", _thousands(float(int(_region_result.get("cell_count", 0)))))
	sec.add_child(DccTheme.rule())
	var estimates: Array = _region_result.get("tile_estimates", [])
	for e in estimates:
		var d: Dictionary = e
		_field(sec, String(d.get("lod", "")).capitalize(),
			"%d tiles (%d×%d)" % [int(d.get("tiles", 0)), int(d.get("tile_w", 0)), int(d.get("tile_h", 0))])
	## RD-09, live since 2026-08-20. Still deliberately **not**
	## `app.open_world_data()`: that window is the settlement/province/economy
	## tables (`world_data_window.gd`), not §9's export route. It now opens the
	## Data manager straight onto Export ▸ Maps, which is the panel that was
	## missing -- `region_export_tiles()` was bound and tested
	## (`LOD_TILING_INTEGRATION_SCOPE.md`'s M2, "Z4 is done") but callerless
	## until that pane was built.
	var actions := DccWidgets.group(sec, "Actions")
	DccWidgets.action(actions, "Export this region…", func():
		app.data_manager_window.open_tile_export())
	## §1.6's footnote, verbatim and lower-case as the prototype writes it. It is
	## the one line that says why the button above is not a second, competing
	## export extent -- the marquee and Data ▸ Export ▸ Maps' bounds are one rect
	## seen twice, which is exactly the "two pickers over one concept" shape this
	## shell has had to undo three times elsewhere. Worth drawing rather than
	## leaving to a tooltip: this dock is also the tablet's, where there is no
	## hover.
	DccWidgets.note(sec, "the marquee and the export route are two views of one rect")


# -- Wildlife ecoregion (the reference's own #wildInfo popup) ---------------

## `showWildInfo` (reference HTML 8259-8269) re-laid out to the ECOREGION
## artboard the owner approved on 2026-09-05
## (`design/proposed-2026-09-05/Wildlife.dc.html`): a coordinate line, a hero,
## a biome/area line, key/value rows, an abundance-ranked fauna list with
## micro-bars and an `N more` collapse row, then flora.
##
## Every reference field survives the re-layout -- the biome, the species
## count, the area, the summary sentence, the NPP/ruggedness/water triple, the
## lat + coastal + rugged meta, and the per-species `~4.5M` population wording
## (formatted engine-side by `wild_fmt_pop`, so this file does not carry a
## second copy of that formatter). What changed is the *shape*: the fauna list
## is flattened and ranked by `population_est` instead of grouped by guild,
## with the guild moved into each species' tooltip.
##
## **Four of the artboard's rows and its whole flora section have no source
## and are drawn as such.** See `_build_wildlife_fauna()` for the flora reason
## and the dashed `_field()` calls below for the other four -- an ecoregion
## record aggregates energy, ruggedness, water and latitude and nothing about
## elevation bands, temperature, precipitation, soil or drainage.
# -- History ledger (`GUI_GAP_REGISTER.md` ED-02) ----------------------------

## One glyph per `undo_ledger()` row kind. Shape carries the state and the
## row's own text repeats it -- nothing here is distinguished by colour alone.
## `way` (Ruling BA, 2026-09-28): a way deleted from the map context card,
## held so Undo can put it back -- reversible while the way list it came out
## of is unchanged (`context_pick_bridge.rs`). `annotation`: a label, icon or landmark-name edit, held whole so Undo
## can put the store back -- reversible while the store is as the edit left it (`annotation_undo.rs`).
const HISTORY_GLYPH := {"height": "▲", "recorded": "·", "floor": "◼", "way": "◆", "annotation": "◇"}

## The ledger, drawn in the two tiers `DCC_SHELL_SPEC.md` §7.1 proposal 2
## names -- and which are this engine's own draft/commit seam rather than an
## invented one.
##
## **Open draft** first, because it is what has not happened yet: an
## uncommitted Sculpt stack is reversible in place, by its own tool, and is
## deliberately not a row below. **Steps** after it, one row per commit whether
## or not the commit can be walked back.
##
## **Oldest first since 2026-09-05**, reversing what shipped here before, and
## the reason is the `COMMITTED` rule the owner approved that day
## (`design/proposed-2026-09-05/Main.dc.html`): the boundary sits *between* two
## rows, so a newest-first list would have to draw it before the rows it
## separates. See `_committed_rule()` for what the boundary can and cannot
## know, and `_history_undone()` for the undone tail that continues below the
## cursor.
##
## Three glyphs, and the text says the same thing the glyph does -- a row is
## never distinguished by colour alone:
##
## | | |
## |---|---|
## | `▲` | a height snapshot is held; "revert to here" is real |
## | `·` | recorded only, and the row carries the specific reason |
## | `◼` | a generate or a load: history starts here |
##
## Reading `bridge.undo_ledger()` fresh each rebuild is deliberate: the
## reversible flag is a property of the live undo stack, which evicts on its
## own byte budget, so a cached row would go stale silently.
func _build_history(body: Control) -> void:
	var rows: Array = bridge.undo_ledger()
	var stats := bridge.undo_stats()
	## The undone tail, read **once** and recorded before anything is drawn.
	## `_process()` compares this record against the live tail and rebuilds when
	## they part, so it has to be written on every path through this function --
	## including the `rows.is_empty()` branch below, which draws no undone rows
	## and has still answered the question. Recorded here rather than inside
	## `_history_undone()` for that reason: that function returns early on an
	## empty tail and would leave the record stale, and a stale record makes the
	## poll rebuild every frame.
	var undone: PackedStringArray = bridge.redo_labels()
	_history_drawn_undone = undone

	## The draft tier. `sculpt_list_stamps()` is the only draft this shell has
	## that survives across a dock rebuild; Paint's and Territory's live in
	## their own tool bodies with their own Discard.
	var stamps: Array = bridge.sculpt_list_stamps() if bridge.has_world else []
	if not stamps.is_empty():
		var d := DccWidgets.section(body, "Open draft")
		DccWidgets.note(d, "◐  Sculpt · %d stamp%s, uncommitted" % [
			stamps.size(), "" if stamps.size() == 1 else "s"])
		DccWidgets.note(d,
			"A draft's steps are its own, reversible in place from the Sculpt panel, and "
			+ "not entered below -- nothing has happened to the world yet.")

	## **No section header here, and that is the artboard.** `Main.dc.html`'s
	## HISTORY panel has exactly one heading -- the dock title -- and opens
	## straight into `_stack_head()`'s own `12 STEPS` row. This drew
	## `DccWidgets.section(body, "Steps")` until 2026-09-05, which put a
	## `§ STEPS` header immediately above a row that says `STEPS` again.
	##
	## Built without the factory rather than by adding a headerless variant to
	## it: `dcc_widgets.gd` has 100-odd `section()` call sites and a second
	## optional parameter on the shell's most-used factory is a wider change
	## than one caller needs. The body below is `section()`'s own, margins and
	## separation included, with the header's `margin_top:10` kept so the block
	## sits where it did rather than riding up against the dock title.
	var sec := _headless_section(body)
	if rows.is_empty():
		DccWidgets.note(sec,
			"Nothing committed this session. A generate, a load, a Sculpt or Paint "
			+ "commit, a carve or a territory commit all enter here.")
	else:
		## The approved header (`Main.dc.html`, and `05-right-dock-and-bars.md`
		## §1.7's own anatomy for its twin): count, label, spacer, undo/redo
		## squares. Through `app.undo_last()`/`app.redo_last()` rather than
		## `bridge.*` directly -- those two repaint the map without resetting
		## the camera and call `refresh_history()`, which is exactly what a
		## press here has to do and is written once already.
		_stack_head(sec, "%d" % rows.size(), "steps",
			func(): app.undo_last(), func(): app.redo_last(),
			bridge.can_undo(), bridge.redo_available())

		## Oldest first, which is the order the artboard draws and the order the
		## `COMMITTED` rule needs: the boundary sits *between* two rows, so a
		## newest-first list would have to draw it before the rows it separates.
		## (This reverses what shipped here until 2026-09-05.)
		var cursor_seq := int((rows[rows.size() - 1] as Dictionary).get("seq", -1))
		var saved_seq := _saved_boundary(stats)
		var drawn_rule := false
		for i in range(rows.size()):
			var d: Dictionary = rows[i]
			var seq := int(d.get("seq", 0))
			## The boundary is drawn once, before the first row that is NOT in
			## the saved file. `saved_seq < 0` means the engine reported no
			## boundary at all, so none is drawn and none is invented.
			if saved_seq >= 0 and not drawn_rule and seq > saved_seq:
				_committed_rule(sec, stats)
				drawn_rule = true
			_history_row(sec, d, i + 1, seq <= saved_seq and saved_seq >= 0, seq == cursor_seq)
		if saved_seq >= 0 and not drawn_rule:
			## Every row is in the file -- the boundary is below the last one.
			## This is what a project reopened and not yet edited looks like:
			## one `Open project` floor, the rule under it.
			_committed_rule(sec, stats)
		_history_undone(sec, rows.size(), undone)
		if saved_seq < 0:
			## The two ways there is no rule are different facts and get
			## different sentences -- a file that exists and was reverted past
			## is not a project that was never written.
			DccWidgets.note(sec, ("No COMMITTED rule: a revert unwound past the point this "
				+ "project was last saved, so no step listed here is in the file on disk. "
				+ "File ▸ Save draws the rule again.")
				if bool(stats.get("saved_reverted_past", false)) else
				("No COMMITTED rule: this project has not been saved. File ▸ Save draws it "
				+ "from that point on, and reopening a saved project draws it under the "
				+ "Open project row -- the engine takes the age from the archive's own "
				+ "timestamp, so an earlier session's save is readable here."))

	var cost := DccWidgets.section(body, "Cost")
	var bytes := int(stats.get("bytes", 0))
	var budget := int(stats.get("budget_bytes", 1))
	DccWidgets.note(cost, "Reversible: %s of %s · %d of %d steps" % [
		String.humanize_size(bytes), String.humanize_size(budget),
		int(stats.get("depth", 0)), int(stats.get("max_steps", 5))])
	DccWidgets.note(cost,
		"A recorded-only row costs nothing -- it is a label and a timestamp. Only a "
		+ "height snapshot occupies the budget, which is Preferences ▸ Memory ▸ "
		+ "Undo history.")

	## The artboard's `✕ discard the N undone steps` row, drawn below the list
	## and above the footnote exactly as the artboard orders them. See
	## `_history_discard()`; it draws nothing when there is no tail.
	_history_discard(body, undone)

	## The artboard's footnote, carried with one correction rather than the two
	## this comment used to hold. **The `✕ discard` bullet is gone because the
	## claim behind it is:** it said *"there is no binding for it -- `clear_undo()`
	## is the only control over these buffers and it clears the undo stack too"*,
	## which was true until `WorldGen::discard_redo_tail()` landed on 2026-09-06.
	## That `#[func]` touches the tail and nothing else, so the row is now drawn
	## and does exactly what it says.
	##
	## What still needs saying is the ledger half: *"steps below it are undone,
	## not deleted"* is true of the redo tail and **false of `undo_ledger()`**,
	## which drops them -- `undo_last()` calls `ledger.pop_newest_height()` and
	## `undo_revert_to()` calls `ledger.truncate_to(seq)`. The rows are drawn
	## from the tail instead (`_history_undone()`), so the panel matches the
	## artboard; the sentence below says which store they are surviving in,
	## because that is what decides how long they last.
	DccWidgets.note(body,
		"Click a step to move the cursor there, undone steps included. An undone step "
		+ "leaves the engine's ledger and survives on the redo tail, named and "
		+ "clickable here, until the next committed operation drops the whole tail. "
		+ "Reverting past COMMITTED asks first.")

## The approved row (`Main.dc.html`): two-digit ordinal, state pip, label,
## trailing meta. Clicking it moves the cursor -- which for a reversible row is
## `_revert_history()`, the same call the button here made until 2026-09-05.
##
## Three inks, and they are the artboard's three: `text_secondary` for a row
## inside the saved file, `text_dim` for one committed since, `text_bright` on
## an `accent_wash` band for the cursor itself. The kind glyph (`HISTORY_GLYPH`)
## stays in the label rather than being replaced by the pip -- the pip carries
## *state* (in the file / not) and the glyph carries *kind* (height snapshot /
## recorded-only / floor), and neither answers the other's question.
func _history_row(parent: Control, entry: Variant, ordinal: int,
		committed: bool, is_cursor: bool) -> void:
	var d: Dictionary = entry
	var kind := String(d.get("kind", "recorded"))
	var reversible := bool(d.get("reversible", false))
	var glyph := String(HISTORY_GLYPH.get(kind, "·"))
	var seq := int(d.get("seq", 0))
	var steps := int(d.get("steps", 0))
	var tablet := DccTheme.is_tablet()
	var small := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var micro := DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_MICRO
	var ink := "text_bright" if is_cursor else ("text_secondary" if committed else "text_dim")

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation",
		DccTheme.role_px("dock_row_gap") if tablet else 9)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if is_cursor:
		var band := PanelContainer.new()
		var sb := StyleBoxFlat.new()
		sb.bg_color = DccTheme.c("accent_wash")
		sb.border_color = DccTheme.c("accent")
		sb.border_width_left = 2
		sb.content_margin_left = 6
		sb.content_margin_right = 4
		band.add_theme_stylebox_override("panel", sb)
		band.add_child(row)
		parent.add_child(band)
	else:
		parent.add_child(row)

	var idx := DccTheme.mono_label("%02d" % ordinal, "accent" if is_cursor else "text_ghost", micro)
	idx.custom_minimum_size.x = 18
	idx.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(idx)
	row.add_child(_pip(committed or is_cursor, "accent" if is_cursor else
		("text_secondary" if committed else "text_dim")))

	var l := DccTheme.mono_label("%s %s" % [glyph, String(d.get("label", "?"))], ink, small)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)

	## The trailing slot is the row's own `detail` -- `"seed 771155"`,
	## `"512 x 512"` -- which is what the artboard draws there. When the row is
	## not reversible its `reason` is appended, because *why* it cannot be
	## reverted is the only thing about it a reader can act on.
	var meta := String(d.get("detail", ""))
	if not reversible and String(d.get("reason", "")) != "":
		meta = "%s — %s" % [meta, String(d.get("reason", ""))] if meta != "" else String(d.get("reason", ""))
	if meta != "":
		var m := DccTheme.mono_label(meta, "accent" if is_cursor else "text_ghost", micro)
		m.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		m.custom_minimum_size.x = 40
		row.add_child(m)

	var tip := "%s · %s" % [String(d.get("subsystem", "")), String(d.get("detail", ""))]
	if reversible:
		tip += (". Click to move the cursor here: the deleted way is put back where it was, "
			if kind == "way" else
			(". Click to move the cursor here: the labels, icons or landmark names go back to the state before this edit, "
			if kind == "annotation" else
			". Click to move the cursor here: the height field goes back to the state before this operation, "))
		tip += "and the %d step%s after it %s dropped -- " % [
			steps - 1, "" if steps == 2 else "s", "is" if steps == 2 else "are"]
		tip += "history here is linear, so there is no branch to come back to."
		row.mouse_filter = Control.MOUSE_FILTER_STOP
		row.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		row.gui_input.connect(func(ev: InputEvent):
			if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT \
					and (ev as InputEventMouseButton).pressed:
				_revert_history(seq, steps))
	row.tooltip_text = tip

## The engine's `COMMITTED` boundary as a ledger `seq`, or `-1` for "there is
## none". `-1` and not `0`, because `0` is a legal `seq`; and the two ways
## there can be none -- never saved, or reverted past the save -- are told
## apart by `saved_reverted_past` rather than by this number.
##
## `stats` is `bridge.undo_stats()`, which `_build_history()` already reads on
## every rebuild. Passed in rather than fetched so one rebuild asks the engine
## once and every row is drawn against the same answer.
func _saved_boundary(stats: Dictionary) -> int:
	return int(stats["saved_seq"]) if stats.has("saved_seq") else -1

## The labelled `COMMITTED` rule, with the last save's age on the right
## (`Main.dc.html`). Drawn only when `_saved_boundary()` is non-negative.
func _committed_rule(parent: Control, stats: Dictionary) -> void:
	_caption_row(parent, "committed", _saved_age(stats))

## The artboard's own trailing readout, `saved 4 min ago`.
##
## Unix milliseconds on both paths -- `HistoryLedger::mark_saved_now()` after a
## save in this session, the archive's own mtime after a reopen -- so one
## subtraction covers a save two minutes ago and a project written last week.
## It used to be `Time.get_ticks_msec()`, which counts from this process's
## start and cannot express either.
##
## **An absent `saved_at_ms` is a real answer and reads as one.** The rule is
## placeable (the engine gave a `saved_seq`) and the filesystem would not give
## up a write time; that is never rendered as "just now".
func _saved_age(stats: Dictionary) -> String:
	if not stats.has("saved_at_ms"):
		return "save time unknown"
	var secs := int(Time.get_unix_time_from_system()) - int(int(stats["saved_at_ms"]) / 1000)
	## A file whose stamp is ahead of this clock -- copied off another machine,
	## or a drive with a skewed clock. A minute of slack absorbs granularity;
	## past that the honest thing is to name the problem, not the age.
	if secs < -60:
		return "saved · file clock ahead"
	if secs < 60:
		return "saved just now"
	var mins := int(secs / 60)
	if mins < 60:
		return "saved %d min ago" % mins
	var hours := int(mins / 60)
	if hours < 24:
		return "saved %d h ago" % hours
	return "saved %d d ago" % int(hours / 24)

## Everything the cursor has stepped *off*, one named row per step, continuing
## the ordinals of the committed rows above -- the artboard's `07 add label ·
## "Ashen Reach"` / `08 move label`, which sit below the cursor band in exactly
## this ink.
##
## **This drew one row by name and counted the rest until 2026-09-06, and the
## reason it did is gone.** `redo_label()` is `RedoTail::label()` and names only
## the top of the tail; there was no accessor for the others, so the rest could
## only be counted and a generated name would have been the fabricated row this
## panel exists to avoid. `WorldGen::redo_labels()` now returns the whole tail.
## Nothing is retained to make that work -- the tail has always been a
## `HeightUndo` holding one labelled snapshot per undone step, and only the read
## was missing, so undo semantics and the save format are untouched.
##
## **The ledger still deletes them, and that is not a contradiction.**
## `undo_last()` calls `ledger.pop_newest_height()` and `undo_revert_to()` calls
## `ledger.truncate_to(seq)`, so an undone operation leaves `undo_ledger()`
## entirely and the loop over `rows` above cannot draw it. These rows come from
## the tail instead. The artboard's *"undone, not deleted"* is a statement about
## the tail's lifetime, and it is accurate about that.
##
## `labels[i]` is what the i-th press of Redo re-applies, so the array order
## **is** the oldest-first continuation this list needs and nothing is reversed
## here: element 0 sits immediately under the cursor because one Redo makes it
## the new cursor row.
##
## **Bounded by the tail's own byte budget, not by how much was undone.** A step
## whose snapshot has been evicted is neither named here nor redoable, so this
## is what the engine can still give back rather than a record of what happened
## -- the same thing the `reversible` flag says about the rows above.
##
## `labels` is the caller's read rather than a second one. `_build_history()`
## records it as `_history_drawn_undone` before drawing and `_process()` rebuilds
## when the live tail stops matching it, so re-reading here would put the poll's
## reference and the drawn rows one call apart. `labels.is_empty()` is also the
## `redo_available()` gate this used to open with: `RedoTail::labels()` carries
## the same `is_current()` check `RedoTail::label()` does, so the list is empty
## exactly when there is nothing to redo.
##
## The trailing `undone` word stays, though the artboard distinguishes these
## rows by ink alone: this panel's own rule, stated at `HISTORY_GLYPH`, is that
## nothing in it is distinguished by colour alone.
func _history_undone(parent: Control, committed_rows: int, labels: PackedStringArray) -> void:
	if labels.is_empty():
		return
	var tablet := DccTheme.is_tablet()
	var small := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var micro := DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_MICRO

	for i in range(labels.size()):
		## How many presses of Redo reaching this row costs -- captured by value
		## into the click handler below, which is what GDScript lambdas do with
		## a local at the moment they are created.
		var steps := i + 1
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation",
			DccTheme.role_px("dock_row_gap") if tablet else 9)
		## The same floor `_history_row()` and `_caption_row()` take, so the
		## clickable rows in this list are all one height: `role_px("row_min_h")`
		## is 44 at touch density and these rows are targets there.
		row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.mouse_filter = Control.MOUSE_FILTER_STOP
		row.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		row.tooltip_text = ("Undone. Click to move the cursor here: %d step%s re-applied. "
			% [steps, "" if steps == 1 else "s"]
			+ "The next committed operation drops the whole tail.")
		row.gui_input.connect(func(ev: InputEvent):
			if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT \
					and (ev as InputEventMouseButton).pressed:
				_redo_to(steps))
		parent.add_child(row)
		var idx := DccTheme.mono_label("%02d" % (committed_rows + steps), "text_ghost", micro)
		idx.custom_minimum_size.x = 18
		idx.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(idx)
		row.add_child(_pip(false, "text_ghost"))
		var text := String(labels[i])
		var l := DccTheme.mono_label(text if text != "" else "—", "text_ghost", small)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		row.add_child(l)
		row.add_child(DccTheme.mono_label("undone", "text_ghost", micro))

## Step the cursor forward `steps` presses of Redo -- what clicking the i-th
## undone row means, since `redo_labels()[i]` is the i-th press.
##
## Only the last press goes through `app.redo_last()`, which repaints the map
## and calls `refresh_history()`; the ones before it go straight to the bridge.
## So a click on the third undone row costs one repaint and one dock rebuild
## rather than three of each, and `bridge.redo_last()` is the same engine call
## the wrapper wraps -- `app.gd`'s own note says the wrapper adds two repaint
## lines and the status text, not a different operation.
##
## Stops early if the engine refuses. `redo_one` clears the tail rather than
## half-applying when a snapshot's length no longer matches the live grid, so
## `redo_available()` can go false mid-walk; the final `app.redo_last()` then
## reports "Nothing to redo" and rebuilds, which is the honest end of a walk
## that could not finish.
##
## Refused while `bridge.generating` (`_engine_busy`, arming-panics sweep 2026-10-11): the
## History rows stay clickable across a Generate and every call here reaches the engine.
func _redo_to(steps: int) -> void:
	if _engine_busy("Redo"):
		return
	## LLM-5: a walk that would re-apply part of an undone grouped change on
	## its own is refused with the reason (`undo_group.gd::blocks_engine_redo`);
	## a single-row click (`steps` 1) goes to `app.redo_last()`, which redoes a
	## group whole when it owns the press.
	if steps > 1 and "undo_groups" in app:
		var split: String = app.undo_groups.blocks_engine_redo(steps)
		if split != "":
			app.set_status("hint", split, "warn")
			return
	for _i in range(steps - 1):
		if not bridge.redo_available() or not bridge.redo_last():
			break
	app.redo_last()

## The artboard's `✕ discard the 2 undone steps`, drawn below the list and above
## the footnote where the artboard puts it, opened by the same `--div` rule.
##
## **Wired to `WorldGen::discard_redo_tail()`, which touches the tail and
## nothing else** -- not the height field, not the undo stack, not the ledger.
## That is what makes this row honest where `clear_undo()` would not have been:
## `clear_undo()` drops the backward half too, which is more than the button
## offers, and is a `Preferences ▸ Memory` control instead.
##
## The count comes from the same array the rows above were drawn from, so the
## caption and the list cannot disagree.
##
## **One deviation from the artboard, deliberately.** It draws `.danger` as a
## chip sized to its own text (`align-self:flex-start`); this is a full-width
## `DccWidgets.action` with `block` ink, which is the shell's own vocabulary for
## a destructive text affordance in this dock -- `✕ delete label` in
## `_build_anno_selected()` is the same two lines. Sizing it to its text would
## mean turning off the factory's `AUTOWRAP_WORD_SMART`, and a `Button`'s
## minimum width is then its whole label inside a 304 px dock whose
## `ScrollContainer` has its horizontal axis disabled: `MISTAKES.md`'s
## disabled-axis trap, which `DccWidgets.action()`'s own note calls its fourth
## instance in this shell.
##
## **No confirmation, and that is the artboard too.** Its footnote asks first
## for exactly one gesture -- *"reverting above COMMITTED asks first"* -- and
## this is not that gesture: it destroys no committed work and no height field,
## only the offer to walk forward again, which the next edit destroys anyway
## (`RedoTail::at_undo_depth`). `_confirm_revert()` stays the one confirmation
## in this panel.
func _history_discard(parent: Control, labels: PackedStringArray) -> void:
	if labels.is_empty():
		return
	parent.add_child(_soft_rule())
	var n := labels.size()
	var b := DccWidgets.action(parent, "✕ discard the %d undone step%s" % [
		n, "" if n == 1 else "s"], _on_history_discard)
	b.add_theme_color_override("font_color", DccTheme.c("block"))
	b.tooltip_text = ("Throw the redo tail away. The height field, the undo stack and "
		+ "the ledger are untouched -- only the offer to step forward again goes, and "
		+ "the next committed operation would drop it anyway.")

## `discard_redo_tail()` returns how many steps went, so the status line names
## what actually happened rather than what was printed on the button. The two
## agree unless the tail was invalidated between the draw and the click, which
## is the one case worth telling the user about -- and `_process()` should have
## taken the row off screen before that click was possible.
##
## No repaint: the height field did not move. `_rebuild()` alone, because the
## rows this drew are now gone.
func _on_history_discard() -> void:
	var n := bridge.discard_redo_tail()
	if app != null:
		if n > 0:
			app.set_status("pass", "discarded %d undone step%s" % [
				n, "" if n == 1 else "s"], "text_dim")
		else:
			app.set_status("hint",
				"Nothing to discard -- a committed operation had already dropped the tail.",
				"text_ghost")
	_rebuild()

## What `redo_labels()` answered the last time `_build_history()` drew. Empty
## before the first History build, which is also what is on screen then.
var _history_drawn_undone := PackedStringArray()

## The undone rows' invalidation backstop, and the reason it is a poll rather
## than a signal.
##
## A new committed operation drops the redo tail -- `RedoTail::at_undo_depth`
## stops matching `undo.depth()` -- so rows drawn from it stop being an offer
## the instant one lands, and a stale undone list is worse than none: it invites
## a click that cannot work.
##
## **`refresh_history()` is not what catches that.** Its three callers, walked
## 2026-09-06 with `grep -rn refresh_history --include=*.gd .`, are `app.gd`'s
## `undo_last()` and `redo_last()` and `menus.gd`'s redo; none is a commit. Two
## of the engine's three `self.undo.push` sites are covered anyway, by accident
## rather than by design, and the accident is measured rather than assumed:
## `carve_fjords()` emits `world_loaded`, which `setup()` connects straight to
## `_rebuild`, and `sculpt_commit()` emits `sculpt_draft_changed`, whose
## deferred `_sculpt_draft_backstop` sees the stamp count fall to 0 and rebuilds.
##
## **The third is not covered, and it is a real shell path.**
## `world_workspace.gd::_run_erode()` calls `bridge.world_gen.erode_op()`
## *directly* -- past every wrapper in `engine_bridge.gd`, so no signal fires --
## and never touches this dock. With HISTORY open, an erosion pass left the
## undone rows drawn and clickable against a tail the engine had already
## dropped. `_redodock_probe.gd` T3 drives exactly that path, and asserts the
## rows are still there on the frame of the edit and gone four frames later, so
## the removal is attributable to this function and to nothing else.
##
## **Polled rather than wired to those three sites.** No signal covers all
## three, the coverage two of them have is incidental to signals emitted for
## other reasons, and a fourth push site added later would break a wired list
## silently. Asking `redo_labels()` itself cannot fall out of step with its own
## definition.
##
## Costs one `bool` across the boundary per frame while HISTORY is the live
## context and nothing at all otherwise, and rebuilds only when the answer
## moved -- the emit-on-change shape `EngineBridge._process()` already uses for
## the generation stage. The record it compares against is written by
## `_build_history()` on every path, so a rebuild always converges.
func _process(_delta: float) -> void:
	if _context != CTX_HISTORY or bridge == null or app == null:
		return
	## `redo_labels()` is empty exactly when `redo_available()` is false, so the
	## common case -- no tail at all -- costs a bool and allocates no array.
	if not bridge.redo_available():
		if not _history_drawn_undone.is_empty():
			_rebuild()
		return
	if bridge.redo_labels() != _history_drawn_undone:
		_rebuild()

## Linear revert, confirmed when it discards more than the row itself --
## `DCC_SHELL_SPEC.md` §7.1's own choice of Photoshop's linear history over
## the non-linear kind, and the one place in this panel that destroys work.
func _revert_history(seq: int, steps: int) -> void:
	## The artboard's own footnote -- *"reverting above COMMITTED asks first"*.
	## `_reverts_past_committed()` is that condition in the ledger's terms. A
	## single-step revert of unsaved work still goes straight through.
	if steps > 1 or _reverts_past_committed(seq):
		_confirm_revert(seq, steps)
		return
	_do_revert(seq)

## Whether reverting *to* `seq` unwinds work that is already in the file on
## disk -- the artboard footnote's third clause, and the exact condition
## `HistoryLedger::truncate_to` uses to drop the mark.
##
## **`<=`, not `<`, and the difference is one real gesture.** `truncate_to`
## drops `seq` *and everything above it*, so reverting to the boundary row
## itself puts the world at the state **before** that operation while the file
## holds the state after it. This read `seq < saved_seq` until 2026-09-06,
## which let exactly that click through with no prompt whenever the saved row
## was also the newest reversible one (`steps == 1`).
func _reverts_past_committed(seq: int) -> bool:
	var saved_seq := _saved_boundary(bridge.undo_stats())
	return saved_seq >= 0 and seq <= saved_seq

## Asks before a History revert that discards more than one step or reverts past the
## COMMITTED boundary, via `DccWidgets.confirm` (not a hand-built dialog, so the phone shell
## grades it); the confirm callback runs `_do_revert(seq)`. Never reverts by itself.
func _confirm_revert(seq: int, steps: int) -> void:
	## `DccWidgets.confirm()`, not a hand-built `ConfirmationDialog`. This site
	## was the verifier's known-bad specimen for `phone_protocol_grade()`:
	## unmodified it graded `fails:shape,present,tap worst=29dp('Revert')` at
	## 638x136 with `content_scale_factor` 1.0000 -- a desktop dialog shown on a
	## phone, its primary button at two thirds of the 44 dp floor.
	##
	## The question moves out of the body and becomes the title, because that is
	## what the phone body draws as its header (`_phone_dialog_body()`); leaving
	## it inside the prose would render it twice on the phone and namelessly on
	## the desktop, which is why every other confirm site here already splits
	## them that way.
	var body := ("%d committed operation%s after it will be discarded. History "
		+ "here is linear -- there is no branch to come back to.") % [
			steps - 1, "" if steps == 2 else "s"]
	if _reverts_past_committed(seq):
		body += ("\n\nSome of them are in the project as last saved: this "
			+ "reverts past the COMMITTED rule, and the rule goes with them.")
	DccWidgets.confirm(app, "Revert to this state?", body, "Revert",
		func(): _do_revert(seq))

## Performs the History revert: `bridge.undo_revert_to(seq)`, then repaints `map_view` directly
## (not `ViewportHost.refresh()`, which would reset the camera), invalidates LOD tiles and clears the
## preview, reports the step count in the status bar and rebuilds. A dropped snapshot (<= 0 steps)
## is reported and rebuilt without touching the map. Refused while `bridge.generating`
## (`_engine_busy`, arming-panics sweep 2026-10-11): the bridge would answer 0 and this would
## then wrongly say the snapshot was dropped.
func _do_revert(seq: int) -> void:
	if _engine_busy("Revert"):
		return
	## LLM-5: a revert that would pop part of a grouped change is refused with
	## the reason (`undo_group.gd::blocks_revert_to`); no group, no change.
	if "undo_groups" in app:
		var split: String = app.undo_groups.blocks_revert_to(seq)
		if split != "":
			app.set_status("hint", split, "warn")
			_rebuild()
			return
	var done := bridge.undo_revert_to(seq)
	if done <= 0:
		app.set_status("hint",
			"that step is no longer available — its snapshot was dropped to stay inside the undo budget",
			"text_ghost")
		_rebuild()
		return
	## The same repaint `app.undo_last()` does, and for the same reason: write
	## `map_view.texture` directly rather than calling `ViewportHost.refresh()`,
	## which would also reset the camera. Reverting should leave you looking at
	## exactly where you were looking.
	if app.viewport != null:
		app.viewport.map_view.texture = bridge.color_texture()
		## Same third line `app.gd::undo_last()` uses, same reason: a live LOD
		## tile keeps its own captured `base_tex` from the OLD texture
		## (`OUTSTANDING_WORK.md`, "the in-session tile cache is not
		## invalidated by a sculpt").
		app.viewport.invalidate_lod_tiles()
		app.viewport.set_preview_texture(null)
	var stats: Dictionary = bridge.undo_stats()
	app.set_status("pass", "reverted %d step%s" % [done, "" if done == 1 else "s"], "text_dim")
	app.set_status("hint", "%d undo step%s left · flow, rivers and climate are not re-run" % [
		int(stats.get("depth", 0)), "" if int(stats.get("depth", 0)) == 1 else "s"], "text_ghost")
	_rebuild()


## Ecoregion context body from `_wildlife_region` (coordinates, hero id, biome, area,
## neighbours, species roster with a show-all toggle); falls back to Sample when no region is pinned.
## Read-only: ecoregions have no name, so none is invented.
func _build_wildlife(body: Control) -> void:
	if _wildlife_region.is_empty():
		_build_sample(body)
		return
	var rec := _wildlife_region
	## The biome name is a row, not the section title: a section header is
	## `DccTheme.header()`'s uppercase Plex Mono tracked 2 px wide and does not
	## trim, so "TROPICAL SEASONAL FOREST ECOREGION" was a ~270 px minimum this
	## panel handed the dock for a value that varies by ecoregion -- the same
	## width-follows-text fault `_field()` documents, one level up.
	var sec := DccWidgets.section(body, "Ecoregion")

	## The approved hero block (`design/proposed-2026-09-05/Wildlife.dc.html`):
	## coordinate line, hero name, biome/area/neighbours line.
	##
	## **The hero is the region's id, because ecoregions have no name.**
	## `cartalith_civ::wildlife::Ecoregion` (`crates/cartalith-civ/src/
	## wildlife.rs`) carries `id, biome, cells, nppn, tri, water, k, lat_abs,
	## ridge_frac, valley_frac, coastal, cx, cy, richness, guilds, summary,
	## area_km2, col` -- no name field, and no name generator anywhere touches
	## it. The artboard's `Kell Uplands` is illustrative; a name invented here
	## would be exactly the fabricated data this pass exists to keep out.
	var cx := int(rec.get("cx", 0))
	var cy := int(rec.get("cy", 0))
	## `_coord_texts()` answers `[position in the Units preference, cell index]`
	## -- this shell has no lat/lon readout anywhere, so the artboard's
	## `49.2°N 12.8°E` is drawn in the units the dock's own coordinate row
	## already uses rather than in a geographic frame the engine does not
	## define.
	var coords: Array = _coord_texts(float(cx), float(cy), true)
	sec.add_child(DccTheme.mono_label(
		"%s · cell %s" % [coords[0], coords[1]], "text_faint",
		DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO))
	var hero := DccTheme.hero("Ecoregion %d" % int(rec.get("id", 0)))
	hero.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	## The wildlife-region lookup returns an id and no name field.
	hero.tooltip_text = ("Ecoregions are connected areas of matching biome and " +
		"have no proper name, only this number.")
	sec.add_child(hero)
	## `12 neighbouring regions` is dashed: `Ecoregions` holds `region_id` (the
	## per-cell component map) but `wildlife_region_at()` returns one record and
	## no adjacency, and nothing in `cartalith-civ` computes region-to-region
	## neighbours. Counting them would need a new `#[func]` over `region_id`.
	sec.add_child(DccTheme.mono_label(
		"%s · %s · %d cells · neighbours —" % [
			String(rec.get("biome_name", "Unknown")),
			DccUnits.format_area(float(rec.get("area_km2", 0.0))), int(rec.get("cells", 0))],
		"text_faint",
		DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO))
	sec.add_child(_soft_rule())

	## Six key/value rows, the artboard's anatomy filled from what the record
	## actually carries. Four of the six labels it draws have no source and are
	## dashed with their reason instead of being filled from the region's
	## centroid cell -- a single cell's temperature is not the region's mean,
	## and printing one under a `MEAN TEMP` label would be the plausible-looking
	## wrong number this dock is built to refuse.
	_field(sec, "Biome", String(rec.get("biome_name", "Unknown")), "", true, false, 92)
	_field(sec, "Species", "%d" % int(rec.get("richness", 0)),
		"Species richness: species-area x energy (NPP) x ruggedness x latitude, "
		+ "cut to the biome's Earth-analogue roster.", true, true, 92)
	_field(sec, "Productivity", "%d g/m²/yr" % int(round(float(rec.get("npp", 0.0)))),
		"Net primary productivity, Miami model (Lieth 1975) -- the energy the whole "
		+ "food web is built on.", true, true, 92)
	_field(sec, "Ruggedness", "%.3f" % float(rec.get("tri", 0.0)),
		"Terrain Ruggedness Index (Riley 1999), averaged over the region.", true, true, 92)
	_field(sec, "Water access", "%.2f" % float(rec.get("water", 0.0)),
		"Mean water access across the region: 1 at a river or coast, falling away "
		+ "inland.", true, true, 92)
	var meta := "lat %d°" % int(round(float(rec.get("lat_abs", 0.0))))
	if bool(rec.get("coastal", false)):
		meta += " · coastal"
	if bool(rec.get("rugged", false)):
		meta += " · rugged"
	_field(sec, "Setting", meta, "", true, true, 92)
	## The ecoregion record aggregates productivity, ruggedness, water access
	## and latitude, not elevation; a band would need a min/max height pass
	## over the region's cells, which the native library does not expose.
	_field(sec, "Elevation band", "—",
		"Not available -- this region's data does not include an elevation range.",
		false, true, 92)
	## Per-cell sampling answers for one cell only, and this region spans many.
	_field(sec, "Mean temp", "—",
		"Not available -- this region's data has no climate average, only " +
		"single-cell readings, and this region spans %s." % (
			"%d cells" % int(rec.get("cells", 0))), false, true, 92)
	_field(sec, "Precipitation", "—",
		"Not available, for the same reason as Mean temp: no region-wide climate " +
		"average exists.",
		false, true, 92)
	## Soil class and drainage are per-cell fields (see the Sample panel), and
	## the ecoregion record aggregates neither.
	_field(sec, "Soil · drainage", "—",
		"Not available -- soil and drainage are read per cell, not averaged " +
		"across a region.", false, true, 92)
	if String(rec.get("summary", "")) != "":
		DccWidgets.note(sec, String(rec.get("summary", "")))

	_build_wildlife_fauna(sec, rec)

	## FLORA. The artboard draws four plant chips; **there is no flora model**.
	## `cartalith_civ::wildlife` rosters animals only (`GuildRoster`/`Species`,
	## `WILD_GUILDS`), and the nearest thing to a plant vocabulary in this shell
	## is the Paint tool's `vegetation` target (dense/open/sparse/barren), which
	## is a user-painted cover class, not the region's flora.
	_caption_row(sec, "flora", "")
	DccWidgets.note(sec,
		"No flora roster: Cartalith's wildlife model assigns animal guilds and "
		+ "species only. Productivity above is the plant term it does carry, as an "
		+ "energy figure rather than a species list.")

## FAUNA, abundance-ranked with micro-bars and an `N more` collapse row
## (`Wildlife.dc.html`). Flattened across guilds and sorted by
## `population_est`, which is what "by abundance" can mean here: the record's
## own per-species estimate. The guild each species belongs to rides along as
## the trailing label, so flattening loses nothing the grouped list carried.
##
## The bar is a share of the **largest population in this region**, stated in
## every bar's tooltip. It is not a rank, a percentile or a scarcity band --
## `Species` carries `name`, `mass_kg` and `population_est` and no abundance
## class, so the artboard's `abundant`/`common`/`scarce` words would be a
## vocabulary invented here.
func _build_wildlife_fauna(sec: Control, rec: Dictionary) -> void:
	var guilds: Array = rec.get("guilds", [])
	var all: Array = []
	for g in guilds:
		var d: Dictionary = g
		for sp in (d.get("species", []) as Array):
			var s: Dictionary = sp
			all.append({
				"name": String(s.get("name", "")),
				"pop": float(s.get("population_est", 0.0)),
				"pop_text": String(s.get("population_text", "")),
				"mass": float(s.get("mass_kg", 0.0)),
				"guild": String(d.get("label", "")),
			})
	_caption_row(sec, "fauna · %d" % all.size(), "by population")
	if all.is_empty():
		DccWidgets.note(sec,
			"No fauna assigned: this biome has no roster entry that clears its terrain "
			+ "gates. The region is real and its energy figures above are live -- there "
			+ "is simply no species list behind them.")
		return
	all = DccWidgets.largest_first(all, func(e): return float(e["pop"]))
	var top := 0.0
	for e in all:
		top = maxf(top, float(e["pop"]))

	const _FAUNA_HEAD := 5
	var shown: int = all.size() if _wildlife_show_all else mini(_FAUNA_HEAD, all.size())
	for i in range(shown):
		_wildlife_species_row(sec, all[i], top)
	if all.size() > shown:
		var more := HBoxContainer.new()
		more.add_theme_constant_override("separation", 9)
		more.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 22
		more.mouse_filter = Control.MOUSE_FILTER_STOP
		more.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
		more.tooltip_text = "Show every species in this region's roster."
		more.gui_input.connect(func(ev: InputEvent):
			if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT \
					and (ev as InputEventMouseButton).pressed:
				_wildlife_show_all = true
				_rebuild())
		sec.add_child(more)
		var l := DccTheme.mono_label("%s  %d more" % [DccIcons.SYMBOLS["caret"], all.size() - shown],
			"text_faint", DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_TINY)
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		more.add_child(l)
		more.add_child(DccTheme.mono_label("smallest populations", "text_ghost",
			DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO))

## One species row: name, `~population`, and a micro bar of its share of the region's
## largest population (`top`; no bar fill when `top <= 0`). Display only; values come from the
## region record, with the derivation named in the bar's tooltip.
func _wildlife_species_row(parent: Control, e: Dictionary, top: float) -> void:
	var tablet := DccTheme.is_tablet()
	var small := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var micro := DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_MICRO
	var wrap := VBoxContainer.new()
	wrap.add_theme_constant_override("separation", 3)
	wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(wrap)
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 10)
	wrap.add_child(head)
	var n := DccTheme.mono_label(String(e["name"]), "text_secondary", small)
	n.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	n.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	head.add_child(n)
	head.add_child(DccTheme.mono_label("~%s" % String(e["pop_text"]), "text_dim", micro))
	var pop := float(e["pop"])
	_micro_bar(wrap, 0.0 if top <= 0.0 else pop / top,
		"%s · %s kg body mass · %s of this region's largest population (%s). Population "
		% [String(e["guild"]), String.num(float(e["mass"]), 2), String(e["pop_text"]),
			"—" if top <= 0.0 else String.num(pop / top * 100.0, 1) + "%"]
		+ "from the region's energy budget (Lindeman 10% cascade) over Kleiber "
		+ "metabolic demand. The bar is that share and not an abundance class -- the "
		+ "species record carries no such class.")

## A count (population, claimed cells) or a height in metres, rounded to a whole number and grouped by
## `DccUnits.thousands`. **No unit conversion**: these are not distances, so they never go through
## `DccUnits.format_*`. A space and not a comma is the canvas's own separator (`Cartalith DCC
## Environment.dc.html` writes `4 210`, `120 000`); that it is the narrow no-break one is Ruling LC item 7.
func _thousands(v: float) -> String:
	return DccUnits.thousands(int(round(v)))

# -- Journey (delegate to journey_planner_view.gd) --------------------------

## **Appended** below the selection while the Journey tool is armed in CIVIL
## (`rdMode4()` rule 8 -- see `TOOL_JOURNEY`), never instead of it.
##
## The null guard is a bare `return`, not the `_build_sample()` fallback it
## carried as a context: `_dispatch()` has already drawn Sample by the time
## this runs when nothing is selected, so falling back here would draw the
## cursor readout **twice**. `_tool_section()` will not answer `TOOL_JOURNEY`
## without a delegate anyway; this is the belt to that brace.
func _build_journey(body: Control) -> void:
	if _journey_view == null:
		return
	_journey_view.build_results(body)

# -- Sculpt stamp stack -----------------------------------------------------
#
# §6's own table lists this context twice under two names: "Stamp stack
# (Sculpt)" (stamps, hide/show/move/delete, selected-stamp parameters, undo/
# redo, commit/discard, finalize-lock) and "Brush / Stamp" (the eight brush/
# noise globals, "stamp stack, commit / discard"). Built as ONE context, not
# two: both read the exact same live state (`bridge.sculpt_list_stamps()`,
# `sculpt_get_globals()`), and the brush/noise globals already have their own
# live editors in `world_workspace.gd`'s left-dock Sculpt panel -- duplicating
# eight sliders here under a second name would be two views of one state
# fighting to be the one a caller edits, not two contexts. This context shows
# what the left-dock panel doesn't: the stack itself, newest-first, with the
# per-stamp actions and the selected stamp's own frozen parameters.

## Builds the Sculpt-stamp-stack context: the newest-first stamp list, the selected stamp's frozen parameters, an Undo/Redo History group and the Commit/Discard group (disabled with the engine's own refusal text when the finalize lock refuses a height edit). Shows a note and stops when there is no world or no sculpt editor (a world opened without its rasters). The brush and noise globals live in the left dock's Sculpt panel, not here.
func _build_sculpt(body: Control) -> void:
	var sec := DccWidgets.section(body, "Stamp stack")
	if not bridge.has_world:
		DccWidgets.note(sec, "Generate a world first.")
		return
	if bridge.sculpt_get_globals().is_empty():
		DccWidgets.note(sec, "No sculpt editor for this world -- one opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24) has no draft session.")
		return

	var stamps: Array = bridge.sculpt_list_stamps()   ## already newest-first
	var selected := bridge.sculpt_get_selected_stamp()
	if stamps.is_empty():
		DccWidgets.note(sec, "No stamps yet -- arm a Sculpt feature (World ▸ Terrain ▸ Sculpt) and draw a stroke on the map.")
	else:
		for s in stamps:
			var d: Dictionary = s
			_sculpt_stamp_row(sec, d, selected)

	if selected >= 0:
		_build_selected_stamp(body, selected, stamps)

	var hist := DccWidgets.group(body, "History")
	var undo_btn := DccWidgets.action(hist, "%s Undo" % DccIcons.SYMBOLS["undo"], _on_sculpt_stack_undo)
	undo_btn.disabled = not bridge.sculpt_can_undo()
	var redo_btn := DccWidgets.action(hist, "%s Redo" % DccIcons.SYMBOLS["redo"], _on_sculpt_stack_redo)
	redo_btn.disabled = not bridge.sculpt_can_redo()
	DccWidgets.note(hist, "Draft-scoped only (add/delete/hide/reorder) -- never touches the real heightfield.")

	## `GUI_GAP_REGISTER.md` RD-13: WW-01 (`948e15a`) gave `FinalizeLock` a real
	## engine, and `sculpt_commit` is one of its five guarded call sites --
	## `finalize_check("height_edit")` returns the same refusal sentence the
	## engine itself would print, so the button and the note agree with what a
	## press would actually do instead of failing silently against a locked
	## world.
	var lock_msg := String(bridge.finalize_check("height_edit"))
	var actions := DccWidgets.group(body, "Commit")
	var commit_btn := DccWidgets.action(actions, "%s Commit to map" % DccIcons.SYMBOLS["tick"], _on_sculpt_stack_commit, true)
	commit_btn.disabled = stamps.is_empty() or not lock_msg.is_empty()
	var discard_btn := DccWidgets.action(actions, "Discard draft", _on_sculpt_stack_discard)
	discard_btn.disabled = stamps.is_empty()
	DccWidgets.note(body,
		"Commit bakes the whole stamp stack into the heightfield and marks the tiles it " +
		"touched stale -- it does not re-run erosion, hydrology or climate " +
		"(DCC_SHELL_SPEC.md header correction #1).")
	if not lock_msg.is_empty():
		DccWidgets.note(body, lock_msg)

## One stamp-stack row for stamp dictionary `d`: visibility mark, `#index label (n pt)`
## and a `select` button bound to `_on_stamp_select` (accent-outlined when `selected`). Display only;
## stack edits go through the `_on_stamp_*` handlers.
func _sculpt_stamp_row(parent: Control, d: Dictionary, selected: int) -> void:
	var idx := int(d.get("index", -1))
	var hidden := bool(d.get("hidden", false))
	var label_text := String(d.get("label", "?"))
	var pts := int(d.get("point_count", 0))
	var tablet := DccTheme.is_tablet()
	var readout_fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 20
	var mark := DccTheme.mono_label(DccIcons.SYMBOLS["off"] if hidden else DccIcons.SYMBOLS["on"],
		"text_ghost" if hidden else "text_dim", readout_fs)
	row.add_child(mark)
	var text := "#%d %s (%d pt%s)" % [idx, label_text, pts, "" if pts == 1 else "s"]
	var l := DccTheme.mono_label(text, "accent" if idx == selected else "text",
		DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	l.tooltip_text = l.text
	l.mouse_filter = Control.MOUSE_FILTER_PASS
	row.add_child(l)
	## §57 tier B: one row of many, one selected -- the same "one of a set is
	## lit" shape as a mode chip, so it takes `chip_min_h`/`fs_readout` rather
	## than the discrete-action `btn_min_h`.
	var select_btn := Button.new()
	select_btn.focus_mode = Control.FOCUS_NONE
	select_btn.text = "selected" if idx == selected else "select"
	select_btn.disabled = idx == selected
	select_btn.add_theme_font_size_override("font_size", readout_fs)
	if tablet:
		select_btn.custom_minimum_size.y = DccTheme.role_px("chip_min_h")
	## The row had a "selected" *label* -- this button's own text, and `l`'s
	## ink two lines up -- and no fill at all: `MISTAKES.md`'s fingerprint for
	## this pass, a `flat` `Button` whose active state is ink-only. This one
	## has no dead override to un-suppress (unlike `faction_roster_window.gd`'s
	## row), so the fill is new, derived the way `outline()`'s own doc
	## prescribes for "a selected row" -- the same accent-outline / accent-wash
	## shape `browse_dialog.gd`'s selected folder row already uses. It targets
	## "disabled" rather than "normal": `select_btn` is disabled exactly when
	## it is the selected one, so that is the only draw mode this state ever
	## reaches.
	select_btn.flat = idx != selected
	if idx == selected:
		select_btn.add_theme_stylebox_override("disabled",
			DccTheme.outline("accent", "accent_wash"))
		select_btn.add_theme_color_override("font_disabled_color", DccTheme.c("text_bright"))
	select_btn.pressed.connect(_on_stamp_select.bind(idx))
	row.add_child(select_btn)
	parent.add_child(row)

## §6: "selected-stamp parameters (length, width, asymmetry, ridge noise,
## blend)" -- that exact axis list is main.gd's old sculpt-overlay prose, not
## this engine's own controls (`SculptStamp`'s frozen `params` are whichever
## feature it was painted with, per `sculpt_bridge::feature_param_pairs`), so
## this reads the real per-stamp dictionary instead of reproducing a list
## that doesn't match what got captured.
func _build_selected_stamp(parent: Control, selected: int, stamps: Array) -> void:
	var data: Dictionary = {}
	for s in stamps:
		var d: Dictionary = s
		if int(d.get("index", -1)) == selected:
			data = d
			break
	if data.is_empty():
		return
	var sec := DccWidgets.section(parent, "Selected stamp")
	_field(sec, "Feature", String(data.get("label", "?")))
	_field(sec, "Points", str(int(data.get("point_count", 0))))
	var params: Dictionary = data.get("params", {})
	for key in params.keys():
		var v = params[key]
		_field(sec, String(key).capitalize(), ("%.3f" % float(v)) if v is float else str(v))

	var hidden := bool(data.get("hidden", false))
	var actions := DccWidgets.group(sec, "Actions")
	DccWidgets.action(actions, "Deselect", _on_stamp_deselect)
	DccWidgets.action(actions, "Show" if hidden else "Hide", _on_stamp_toggle_hidden.bind(selected, hidden))
	DccWidgets.action(actions, "Move up", _on_stamp_move_up.bind(selected))
	DccWidgets.action(actions, "Move down", _on_stamp_move_down.bind(selected))
	DccWidgets.action(actions, "Delete", _on_stamp_delete.bind(selected))

## **The gate for a stamp-stack / History handler** (arming-panics sweep 2026-10-11). These
## buttons stay clickable across a Generate (a draft survives one), and the map context card's
## stamp rows reach the same handlers from a card built while idle; while a worker holds the
## `WorldGen` each `bridge.sculpt_*` / undo call below is the `Gd<T>::bind() failed` panic.
## Returns `true` (the caller must STOP) while `bridge.generating`, after a "Not done" status
## naming `what`; the write is SKIPPED, not queued -- a replayed click would hit a different
## world. `false` otherwise. Never use it for a read (reads use the deferred-rebuild gates).
func _engine_busy(what: String) -> bool:
	if bridge == null or not bridge.generating:
		return false
	if app != null:
		app.set_status("hint", "Not done: %s -- the world is generating. Try again when it finishes." % what, "warn")
	return true

## Stamp stack Undo button: `bridge.sculpt_undo()` then redraw via `show_sculpt_stack()`.
func _on_sculpt_stack_undo() -> void:
	if _engine_busy("Undo last stamp"):
		return
	bridge.sculpt_undo()
	show_sculpt_stack()

## Stamp stack Redo button: `bridge.sculpt_redo()` then redraw via `show_sculpt_stack()`.
func _on_sculpt_stack_redo() -> void:
	if _engine_busy("Redo stamp"):
		return
	bridge.sculpt_redo()
	show_sculpt_stack()

## `map_view` is written directly (not `ViewportHost.refresh()`, which would
## also reset the camera to fit) -- the same reasoning
## `world_workspace.gd`'s own `_on_sculpt_commit` uses.
func _on_sculpt_stack_commit() -> void:
	if _engine_busy("Commit to map"):
		return
	bridge.sculpt_commit("sculpt")
	if app != null and app.viewport != null:
		app.viewport.map_view.texture = bridge.color_texture()
		## Same third line `world_workspace.gd::_on_sculpt_commit` uses, same
		## reason: a live LOD tile keeps its own captured `base_tex` from the
		## OLD texture.
		app.viewport.invalidate_lod_tiles()
		app.viewport.set_preview_texture(null)
	show_sculpt_stack()

## Stamp stack `Discard draft`: `bridge.sculpt_discard()`, clears the viewport preview
## texture, redraws. Never touches the committed heightfield.
func _on_sculpt_stack_discard() -> void:
	if _engine_busy("Discard draft"):
		return
	bridge.sculpt_discard()
	if app != null and app.viewport != null:
		app.viewport.set_preview_texture(null)
	show_sculpt_stack()

## Stamp row `select` button: `bridge.sculpt_select_stamp(index)` then redraw.
func _on_stamp_select(index: int) -> void:
	if _engine_busy("Select stamp"):
		return
	bridge.sculpt_select_stamp(index)
	show_sculpt_stack()

## Selected-stamp `Deselect` button: `bridge.sculpt_select_stamp(-1)` then redraw.
func _on_stamp_deselect() -> void:
	if _engine_busy("Deselect stamp"):
		return
	bridge.sculpt_select_stamp(-1)
	show_sculpt_stack()

## Selected-stamp `Show`/`Hide`: sets the stamp hidden to the opposite of its current
## `hidden` via `bridge.sculpt_set_stamp_hidden`, then redraws.
func _on_stamp_toggle_hidden(index: int, hidden: bool) -> void:
	if _engine_busy("Show / Hide stamp"):
		return
	bridge.sculpt_set_stamp_hidden(index, not hidden)
	show_sculpt_stack()

## Selected-stamp `Move up`: `bridge.sculpt_move_stamp_up(index)` then redraw.
func _on_stamp_move_up(index: int) -> void:
	if _engine_busy("Move stamp up"):
		return
	bridge.sculpt_move_stamp_up(index)
	show_sculpt_stack()

## Selected-stamp `Move down`: `bridge.sculpt_move_stamp_down(index)` then redraw.
func _on_stamp_move_down(index: int) -> void:
	if _engine_busy("Move stamp down"):
		return
	bridge.sculpt_move_stamp_down(index)
	show_sculpt_stack()

## Selected-stamp `Delete`: `bridge.sculpt_delete_stamp(index)` then redraw.
func _on_stamp_delete(index: int) -> void:
	if _engine_busy("Delete stamp"):
		return
	bridge.sculpt_delete_stamp(index)
	show_sculpt_stack()

# -- Paint (`rdPaint`, §1.8) -------------------------------------------------
#
# **Appended** while the "paint" tool is armed (this port's own id for the
# design's `biome` tool -- see the `TOOL_PAINT` const's own doc). Reads
# `world_workspace.gd`'s live paint-editor state fresh every rebuild, the
# same "no private draft" shape `TOOL_STAMPS` already uses -- Commit/Discard
# here, in the left-dock Biome & Terrain Paint panel, and (since 2026-09-05, §2.2.6) on
# the tool options bar are all the same two engine calls, so no two of the
# three can disagree about what is pending.
# (They CAN both be on screen showing the same number, which is fine -- see
# `TOOL_STAMPS`'s own header comment on why that is not the two-drafts bug
# class `WW-13` was.)
#
# **The legend does not match §1.8's own table**, and that is a divergence in
# the engine, not a guess: that table names six biome / four soil / four
# vegetation entries (`bpLegend()`, the truncated prototype's own fixture).
# This port's real `PaintTarget` (`paint_bridge.rs`) is `Biome`/`Terrain`/
# `Splat` -- Biome alone has 13 paintable values, and neither Terrain nor
# Splat is named "soil" or "vegetation". Read from `bridge.get_paint_layers()`
# / `get_paint_palette()` instead of the design's fixed table, matching
# `world_workspace.gd::_build_paint`'s own precedent for the identical
# mismatch.

## Builds the Paint context for `_paint_ctx_layer` (first engine layer when that is unknown): painted-cell count, the pending-dab note (pending counts span every layer), the legend of painted counts per class (a swatch picks a class when `_paint_on_pick` is valid) and a Commit/Discard group wired to the `_from_dock` handlers. Notes and stops when there is no world or no paint editor.
func _build_paint(body: Control) -> void:
	if not bridge.has_world:
		DccWidgets.note(DccWidgets.section(body, "Paint"), "Generate a world first.")
		return
	var layers := bridge.get_paint_layers()
	if layers.is_empty():
		DccWidgets.note(DccWidgets.section(body, "Paint"),
			"No paint editor for this world -- one opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24) has no draft session, same ceiling as Sculpt.")
		return
	## GF-8: a Rock layer is not in `get_paint_layers()` (it bakes into the geology
	## column rather than an override array), so it is accepted here by name.
	if RockPaintUI.is_rock(_paint_ctx_layer) and bool(bridge.rock_paint_status().get("available", false)):
		_build_rock_paint(body, _paint_ctx_layer)
		return
	var layer: String = _paint_ctx_layer if layers.has(_paint_ctx_layer) else String(layers[0])

	## §1.3's own right-dock title for this tool, `PAINT · BIOME`/`· TERRAIN`/
	## `· SPLAT`, which is drawn here now that the dock header keeps naming the
	## selection instead (`CTX_TITLES`' own note). It read `Painted · %s` while
	## the header carried `Paint · %s`; one name for one thing, and the
	## "painted" wording survives on the count row directly below.
	var sec := DccWidgets.section(body, "Paint · %s" % layer.capitalize())
	var counts: Dictionary = bridge.paint_painted_counts()
	var total := int(counts.get("total", 0))
	## The composite of every committed dab plus whatever is still in the
	## draft, for the active layer -- the same figure the left-dock Biome
	## paint panel's own Legend group totals.
	_accent_readout(sec, "Painted cells", _thousands(float(total)),
		"How many cells have paint on this layer, committed and still-pending combined.",
		true)
	var pending := bridge.paint_draft_count()
	DccWidgets.note(sec, "Nothing pending across any layer." if pending == 0 else
		("%d dab%s pending across every layer, not just %s -- Commit/Discard below act on all three at once " +
			"(one Commit for all layers).") % [pending, "" if pending == 1 else "s", layer])

	var palette := bridge.get_paint_palette(layer)
	var by_index: Dictionary = counts.get("counts", {})
	var swatches := _paint_swatch_colors(layer)
	var legend := DccWidgets.group(sec, "Legend · painted counts")
	if palette.is_empty():
		DccWidgets.note(legend, "No palette for this layer.")
	else:
		for i in palette.size():
			var pd: Dictionary = palette[i]
			var idx := int(pd.get("index", i + 1))
			_paint_legend_row(legend, String(pd.get("label", "?")), int(by_index.get(idx, 0)),
				swatches[i] if i < swatches.size() else {}, idx)

	var commit_group := DccWidgets.group(sec, "Commit")
	var commit_btn := DccWidgets.action(commit_group, "%s Commit" % DccIcons.SYMBOLS["tick"], _on_paint_commit_from_dock, true)
	commit_btn.disabled = pending == 0
	var discard_btn := DccWidgets.action(commit_group, "Discard draft", _on_paint_discard_from_dock)
	discard_btn.disabled = pending == 0
	if pending == 0:
		var why := "Nothing pending. Paint on the map to enable this." if total == 0 \
			else "Nothing pending -- the %s cells above are already committed." % _thousands(float(total))
		commit_btn.tooltip_text = why
		discard_btn.tooltip_text = why
	DccWidgets.note(sec,
		"Commit writes every layer's pending dabs into their own override arrays and refreshes the map -- which " +
		"stages that marks stale depends on the layer; the " +
		"status bar names them once you press it.")

## GF-8 (`GEOLOGY_FIRST_SCOPE.md` §4.13): the right dock for the **Rock** target --
## "the painted-cell count, the rock legend with painted counts per class, the
## re-erosion window's size, and Commit / Discard". The counts are the **draft's**
## (committed rock is in the column, counted separately as `painted_cells`); the
## window is the padding before a commit and the last commit's real `W` after one,
## with its skips and not-re-run list (`RockPaintUI.commit_status`); and the save
## caveat is always drawn. Same Commit / Discard handlers as the other layers, so the
## one draft has one pair of buttons everywhere.
func _build_rock_paint(body: Control, layer: String) -> void:
	var st := bridge.rock_paint_status()
	var sec := DccWidgets.section(body, "Paint · Rock · %s" % RockPaintUI.layer_label(st, layer))
	var counts: Dictionary = bridge.paint_painted_counts()
	var total := int(counts.get("total", 0))
	_accent_readout(sec, "Painted in draft", _thousands(float(total)),
		"Cells this Rock layer's uncommitted draft covers. Committed rock is baked into the geology column.", true)
	if st.has("painted_cells"):
		_accent_readout(sec, "Committed rock", _thousands(float(int(st["painted_cells"]))),
			"Cells of this world's geology column marked painted (GeologyColumn::painted).", false)
	var pending := bridge.paint_draft_count()
	DccWidgets.note(sec, "Nothing pending across any layer." if pending == 0 else
		"%d dab%s pending across every layer -- Commit/Discard below act on all of them at once." % [pending, "" if pending == 1 else "s"])
	var legend := DccWidgets.group(sec, "Legend · painted counts")
	if layer == "rock_cap":
		DccWidgets.note(legend, "%s cells given a cap thickness (10 m classes)." % _thousands(float(total)))
	else:
		var by_index: Dictionary = counts.get("counts", {})
		for pd in bridge.get_paint_palette(layer):
			var d: Dictionary = pd
			var idx := int(d.get("index", 0))
			_paint_legend_row(legend, String(d.get("label", "?")), int(by_index.get(idx, 0)), {}, idx)
	var ws = app._workspace_panels.get("world") if app != null else null
	var last: Dictionary = ws.rock_last_commit if ws != null and "rock_last_commit" in ws else {}
	if last.is_empty():
		DccWidgets.note(sec, "Re-erosion window: the painted cells' box plus %d cells each side (shown here after a commit)." % int(st.get("pad_cells", 16)))
	else:
		var s := RockPaintUI.commit_status({"rock": last})
		var l := DccWidgets.note(sec, "Last commit: " + String(s[0]))
		l.tooltip_text = l.text
	var commit_group := DccWidgets.group(sec, "Commit")
	var commit_btn := DccWidgets.action(commit_group, "%s Commit" % DccIcons.SYMBOLS["tick"], _on_paint_commit_from_dock, true)
	commit_btn.disabled = pending == 0
	var discard_btn := DccWidgets.action(commit_group, "Discard draft", _on_paint_discard_from_dock)
	discard_btn.disabled = pending == 0
	if pending == 0:
		commit_btn.tooltip_text = "Nothing pending. Paint rock on the map to enable this."
		discard_btn.tooltip_text = commit_btn.tooltip_text
	var save := DccWidgets.note(sec, RockPaintUI.save_label(st))
	save.tooltip_text = String(st.get("save_note", EngineBridge.ROCK_PAINT_SAVE_NOTE_FALLBACK))
	save.mouse_filter = Control.MOUSE_FILTER_STOP

## Real per-value colour for the Biome and Terrain palettes, pulled from
## `bridge.debug_layers()`'s own "Biomes"/"Terrain" legend rows (`"bclass"`/
## `"cterrain"`, `sample_bridge::legend()`) rather than invented -- there is
## no `get_paint_palette` colour, so this is the one real source. Verified
## directly against `paint_bridge.rs`: `PaintTarget::palette()` slices
## `CART_BIOMES[..13]` / the whole of `CART_TERRAINS`, and `legend()` builds
## `"bclass"`/`"cterrain"` by enumerating `CART_BIOME_COLS`/`CART_TERRAIN_COLS`
## over those same arrays in the same order -- position `i` in one is
## position `i` in the other. Splat has no debug-layer legend (it forces a
## ground texture, not a colour -- `world_workspace.gd`'s own "Splat has no
## map colour of its own" note), so this returns empty for it and the legend
## row below falls back to no swatch.
func _paint_swatch_colors(layer: String) -> Array:
	var debug_id: String = {"biome": "bclass", "terrain": "cterrain"}.get(layer, "")
	if debug_id == "":
		return []
	for g in bridge.debug_layers():
		for it in (g as Dictionary).get("items", []):
			var item: Dictionary = it
			if String(item.get("id", "")) == debug_id:
				return item.get("legend", [])
	return []

## One legend row: swatch (when known) + label + painted count, and -- only
## when the caller wired one into `show_paint()` -- a click that arms this
## value for painting (§1.8: "Click arms that value"). This file cannot
## build that click itself: `paint_set_brush` takes radius/hardness/
## softness/land_only alongside the value, and only `world_workspace.gd`
## knows the brush's current values for those -- see `show_paint()`'s own
## doc. Read-only when no callback was given, which is still the swatch,
## label and count §1.8 asks for.
func _paint_legend_row(parent: Control, label_text: String, count: int, swatch: Dictionary, value_index: int) -> void:
	var tablet := DccTheme.is_tablet()
	var row := HBoxContainer.new()
	## **Not `_field()`'s row, and the canvas says so twice.** `ENV:1044` draws
	## the paint legend as `min-height:var(--row);...;gap:9px` -- a full
	## `--row` (28), where every key/value row in this dock is `--row - 6`
	## (22), and a 9 px gap where those are 10. It is a pickable list row, not
	## a reading. Both figures were 8/22, borrowed from `_field()`.
	row.add_theme_constant_override("separation", PAINT_ROW_GAP)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else H_ROW
	if not swatch.is_empty():
		var sw := ColorRect.new()
		sw.color = Color8(int(swatch.get("r", 0)), int(swatch.get("g", 0)), int(swatch.get("b", 0)))
		sw.custom_minimum_size = Vector2(10, 10)
		sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		row.add_child(sw)
	var fs := DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL
	var l := DccTheme.label(label_text, "text", fs)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	l.tooltip_text = l.text
	l.mouse_filter = Control.MOUSE_FILTER_PASS
	row.add_child(l)
	row.add_child(DccTheme.mono_label(str(count), "text_dim", fs))
	if _paint_on_pick.is_valid():
		var pick := Button.new()
		pick.text = "arm"
		pick.tooltip_text = "Arms %s for painting -- the same brush value the left-dock Biome & Terrain Paint panel's own Value picker sets." % label_text
		pick.focus_mode = Control.FOCUS_NONE
		pick.custom_minimum_size = Vector2(34, _chip_btn_h(tablet))
		pick.pressed.connect(func(): _paint_on_pick.call(value_index))
		row.add_child(pick)
	parent.add_child(row)

## Both call sites are a "select this one of several" row button --
## `_sculpt_stamp_row`'s own "select"/"selected" precedent (`right_dock.gd`
## §57 tier B: "the same 'one of a set is lit' shape as a mode chip, so it
## takes `chip_min_h`... rather than the discrete-action `btn_min_h`"), not a
## standalone Commit/Delete-class action -- `chip_min_h` on tablet accordingly,
## not `btn_min_h`.
func _chip_btn_h(tablet: bool) -> int:
	return int(DccTheme.role_px("chip_min_h")) if tablet else 20

## Dock Paint `Commit`: `bridge.paint_commit()`, repaints `map_view`, invalidates LOD tiles
## and clears the preview (same three lines as the other commit paths), reports any stale stages in
## the status bar and redraws the Paint section. Same engine call as the left-dock and options-bar
## Commit, so the three cannot disagree.
func _on_paint_commit_from_dock() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12), like the stamp-stack buttons
	## beside it: `paint_commit` and `color_texture` reach the engine the worker thread holds (the
	## `bind() failed` panic). The draft stays pending, so Commit works after the run.
	if _engine_busy("Commit paint"):
		return
	var summary: Dictionary = bridge.paint_commit()
	if app != null and app.viewport != null:
		app.viewport.map_view.texture = bridge.color_texture()
		## Same third line the other commit paths use, same reason: a live
		## LOD tile keeps its own captured `base_tex` from the OLD texture.
		app.viewport.invalidate_lod_tiles()
		app.viewport.set_preview_texture(null)
	var stale: PackedStringArray = summary.get("stale_stages", PackedStringArray())
	if app != null:
		app.set_status("hint", ("painted -- stale: %s" % ", ".join(stale)) if stale.size() > 0 else "painted", "text_ghost")
		## GF-8: a commit that carried Rock dabs reports its bake and re-erosion instead.
		var ws = app._workspace_panels.get("world")
		if ws != null and ws.has_method("note_paint_commit"):
			ws.note_paint_commit(summary)
	show_paint(_paint_ctx_layer, _paint_on_pick)

## Dock Paint `Discard`: `bridge.paint_discard()` and re-installs the paint preview texture
## (with `true`, keeping the committed layer as the base for the next dab), then redraws the section.
func _on_paint_discard_from_dock() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12), for `_on_paint_commit_from_dock`'s
	## reason; the draft is kept for after the run.
	if _engine_busy("Discard paint draft"):
		return
	bridge.paint_discard()
	if app != null and app.viewport != null:
		## `true` for the same reason `world_workspace.gd`'s own
		## `_on_paint_discard` passes it: the committed layer that survives a
		## discard is the base the next dab's bounded window blits onto.
		app.viewport.set_preview_texture(bridge.build_paint_preview_texture(), true)
	show_paint(_paint_ctx_layer, _paint_on_pick)

# -- Ramp · stops (`rdStops`, §1.9) ------------------------------------------
#
# **Appended** whenever the CARTO domain is active with nothing more specific
# armed (`rdMode4()` rule 6) -- see `show_stops()`'s own doc for the two triggers
# this needs. Reads and writes the exact engine ramp `render_workspace.gd`'s
# own "Colour relief" panel already edits (`bridge.color_ramp()`/
# `set_color_ramp()`) -- there is no second ramp to disagree with, only a
# second view of the one the map actually draws from.
#
# **Two real divergences from §1.9's own table, adjudicated per §7's own
# instruction for a "contradiction in the delivered design" rather than
# guessed:**
#
# - **A stop's position is not an elevation in metres.** `get_color_ramp()`'s
#   own doc: "relative land elevation... 0 = the shoreline, 1 = the world's
#   highest point" -- not §1.9's literal `eMin=-410, eMax=4210`, which was
#   the truncated prototype's own placeholder range for a fixed-size demo
#   world. Metres shown here are that fraction of THIS world's own relief
#   (`peak_m`), so the same stop reads a different metre figure on a
#   different world -- correct, because the ramp is defined relative to each
#   world's own peak, not to a constant.
# - **Interpolation is the ramp's, not a stop's.** §1.9 draws `interp` inside
#   the "selected stop" editor; `render.rs`'s own `ElevationRamp::set_mode`
#   takes no stop index, and `render_workspace.gd`'s own note already says
#   so ("This belongs to the ramp rather than to a stop"). Drawn once, above
#   the stop list, not per stop.

## Builds the Ramp-stops context: the ramp's own Blend choice (interpolation belongs to the ramp, not a stop), the draggable ramp bar, the stop rows, add and reverse actions, the selected stop's editor and an Actions group. It resets the `_stops_*` widget handles first because the previous rebuild's widgets were freed. Notes and stops when the engine has no `set_color_ramp` binding. The Compare action is drawn disabled with its reason as the tooltip (§1.9's own "(mock)" caption; no previous-ramp store exists).
func _build_stops(body: Control) -> void:
	if not bridge.ramp_api:
		DccWidgets.note(DccWidgets.section(body, "Ramp · stops"),
			"No colour-ramp editor is available in this version of Cartalith.")
		return
	var sec := DccWidgets.section(body, "Ramp · stops")
	## Fresh widgets are about to be built; the previous rebuild's were freed.
	_stops_bar = null
	_stops_row_sw.clear()
	_stops_row_lbl.clear()
	_stops_head_lbl = null
	var modes: Array = bridge.ramp_modes()
	if not modes.is_empty():
		DccWidgets.choice(sec, "Blend", modes, maxi(0, modes.find(bridge.ramp_mode())),
			_on_stops_mode_changed.bind(modes),
			"How the colour crosses from one stop to the next -- the whole ramp's own setting, not this stop's (see this section's own header note).")

	var stops: Array = bridge.color_ramp()   ## [[position, Color], ...], already sorted by get_color_ramp()
	_build_ramp_bar(sec, stops, bridge.ramp_mode())

	if stops.is_empty():
		DccWidgets.note(sec, "This ramp has no stops -- Add one below.")
	else:
		var list := DccWidgets.group(sec, "Stops")
		for i in stops.size():
			_stops_row(list, i, stops)

	var edit_group := DccWidgets.group(sec, "Edit")
	DccWidgets.action(edit_group, "+ add", _on_stops_add)
	var reverse_btn := DccWidgets.action(edit_group, "reverse", _on_stops_reverse)
	reverse_btn.disabled = stops.size() < 2

	if _stops_selected >= 0 and _stops_selected < stops.size():
		_build_selected_stop(body, _stops_selected, stops)

	var actions := DccWidgets.group(body, "Actions")
	var compare_btn := DccWidgets.action(actions, "Compare", func(): pass)
	compare_btn.disabled = true
	compare_btn.tooltip_text = "Would hold the previous ramp for an A/B toggle. Not available yet."
	## `render_workspace.gd`'s ramp editor, this dock and the map all read the one
	## engine ramp; §1.9's Apply is a mock in the delivered prototype.
	DccWidgets.note(actions,
		"Every edit above is already live -- the ramp editor, this panel and the map all " +
		"use the same ramp, so there is no separate Apply step.")

## The interactive ramp bar (milestone B of the editing-tools plan): a gradient
## with a draggable handle per stop, built from `shell/ramp_bar.gd` (no
## `class_name`, so it is loaded by path). Additive: the per-stop rows and
## buttons below keep working. Drag a handle to move it, drag it off the bar to
## delete it, click the bar to add one, double-click a handle for its colour;
## every gesture writes the engine live and ends in ONE `_on_ramp_bar_edited`
## call with `final = true`. Draws nothing for an empty ramp (nothing to
## interpolate, and `Add` below is the way back in).
func _build_ramp_bar(parent: Control, stops: Array, mode: String) -> void:
	if stops.is_empty():
		return
	var bar: Control = preload("res://shell/ramp_bar.gd").new()
	bar.setup(bridge, _on_ramp_bar_edited, _ramp_metres, _look_begin)
	parent.add_child(bar)
	bar.set_stops(stops, mode, _stops_selected)
	_stops_bar = bar

## The ramp bar's callback. Live ticks (`final == false`) only tell the map and
## the CARTO editor (`on_ramp_edited_elsewhere`, the hook a colour edit uses) --
## **never `_rebuild()` here**: it frees the bar mid-gesture (the confirmed bug
## `_on_stop_color_changed` documents). The one `final` call re-syncs the
## selection and rebuilds ONCE, deferred, because this runs inside the bar's own
## input handler. The engine has no ramp history of its own (its global Undo is
## heightmap-only); the shared look history (`look_history.gd`, Ruling BY item 2)
## records one step per final call, so Edit > Undo / Ctrl+Z reverses it.
func _on_ramp_bar_edited(_stops_now: Array, selected: int, final: bool) -> void:
	_stops_selected = selected
	_sync_carto_ramp()
	if final:
		## Shared look history (Ruling BY item 2): the bar's `on_begin`
		## (`_look_begin`) snapshotted at press; this is the one entry per gesture.
		## A Cancelled colour popup reverted already, so the data-equality check in
		## `LookHistory.commit` pushes nothing for it.
		_look_commit("Ramp bar edit")
		call_deferred("_rebuild")

## The CARTO render workspace, which owns the look snapshot/commit helpers
## (`RenderWorkspace.look_begin/look_commit`), or null. Same lookup
## `_sync_carto_ramp()` uses.
func _look_render() -> RenderWorkspace:
	for ws in app._workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			return ws._render
	return null

## Open a look-history gesture for the ramp (snapshot BEFORE the first write).
func _look_begin() -> void:
	var rw := _look_render()
	if rw != null:
		rw.look_begin(["ramp"])

## Close it with one entry named `label` (nothing is pushed when the ramp ended
## up equal to what it was).
func _look_commit(label: String) -> void:
	var rw := _look_render()
	if rw != null:
		rw.look_commit(label, ["ramp"])

## `RenderWorkspace.on_look_restored` is the CARTO half of an undo/redo; this is
## the dock's own: rebuild the stops section from the engine ramp so the rows, the
## bar and the selected-stop picker show the restored stops. Called by
## `DccApp.look_undo/redo` through the workspace broadcast.
func on_look_restored(snap: Dictionary) -> void:
	if not (snap.has("ramp") or snap.has("mode")):
		return   ## a biome-only or style-only step leaves the stops section alone
	_stops_selected = -1
	_rebuild()

## Tell the CARTO render workspace that the engine ramp changed from this dock,
## so it re-renders the map and rebuilds its own ramp rows and bar. Every dock
## edit that writes `bridge.set_color_ramp` must call this: the row buttons
## (move, delete, add, reverse, blend mode) used to skip it, which left the CARTO
## rows at a stale stop count (found by the 2026-10 ramp-bar probe).
func _sync_carto_ramp() -> void:
	for ws in app._workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			ws._render.on_ramp_edited_elsewhere()

## One row of the ramp's Stops list: colour swatch, hex, metres, and a `select` chip that sets
## `_stops_selected` and rebuilds (safe: it is a button press, not a live drag). Registers its swatch
## and label in `_stops_row_sw`/`_stops_row_lbl` so `_refresh_stops_in_place()` can repaint them.
func _stops_row(parent: Control, idx: int, stops: Array) -> void:
	var tablet := DccTheme.is_tablet()
	var pair: Array = stops[idx]
	var col := pair[1] as Color
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	var sw := ColorRect.new()
	sw.color = Color(col.r, col.g, col.b, 1.0)
	sw.custom_minimum_size = Vector2(14, 14)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(sw)
	_stops_row_sw[idx] = sw
	var fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL
	var l := DccTheme.mono_label("#%s" % col.to_html(false).to_upper(), "accent" if idx == _stops_selected else "text_dim", fs)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(l)
	_stops_row_lbl[idx] = l
	row.add_child(DccTheme.mono_label("%d m" % int(round(_ramp_metres(float(pair[0])))), "text_dim", fs))
	var sel := Button.new()
	sel.text = "selected" if idx == _stops_selected else "select"
	sel.disabled = idx == _stops_selected
	sel.focus_mode = Control.FOCUS_NONE
	sel.custom_minimum_size = Vector2(58, _chip_btn_h(tablet))
	## Same shape as `_sculpt_stamp_row`'s own `select_btn`, and the same fix:
	## a selected/unselected chip with no fill at all, ink (`l`, two lines up)
	## carrying the whole state. `flat` here so the unselected chip stays the
	## quiet ghost button every other chip in this dock is, rather than the
	## legacy boxed `Button` default this one drew before -- the selected chip
	## turns it off for the accent-outline / accent-wash fill on its
	## "disabled" stylebox, the mode `sel.disabled` actually draws in.
	sel.flat = idx != _stops_selected
	if idx == _stops_selected:
		sel.add_theme_stylebox_override("disabled", DccTheme.outline("accent", "accent_wash"))
		sel.add_theme_color_override("font_disabled_color", DccTheme.c("text_bright"))
	sel.pressed.connect(func(): _stops_selected = idx; _rebuild())
	row.add_child(sel)
	parent.add_child(row)

## Selected-stop picker for stop `idx`: a `ColorPickerButton` (live samples go to
## `_on_stop_color_changed`, OK/Cancel through `DccWidgets.confirmable_color` wrapped in
## `_look_begin`/`_look_commit`), hex and metres, an Elevation slider (commits on drag end via
## `_on_stop_position_committed`) and Delete (disabled at <= 1 stop). **Never rebuild from the picker's
## live colour handler** -- that frees the picker mid-drag (see `_on_stop_color_changed`).
func _build_selected_stop(body: Control, idx: int, stops: Array) -> void:
	var pair: Array = stops[idx]
	var col := pair[1] as Color
	var sec := DccWidgets.section(body, "Selected stop")

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	var picker := ColorPickerButton.new()
	## Opaque on purpose, the same reasoning `render_workspace.gd`'s own
	## swatch carries: this control owns hue, the stop's own alpha rides
	## along untouched by it -- **and it replaces §1.9's own hue slider
	## rather than reproducing it**: §7 item 26 flags that slider's thumb as
	## permanently pinned at 50%, never tracking the real hue, a documented
	## bug in the delivered prototype. A real colour picker is strictly
	## better and is what `render_workspace.gd`'s own editor already uses.
	picker.color = Color(col.r, col.g, col.b, 1.0)
	picker.custom_minimum_size = Vector2(34, 22)
	picker.edit_alpha = false
	picker.color_changed.connect(_on_stop_color_changed.bind(idx))
	## OK / Cancel / was-now. Cancel, Escape and an outside click send the opening
	## colour back through the SAME handler the live drag uses, so the engine
	## ramp, the in-place repaint and the CARTO editor all return together.
	DccWidgets.confirmable_color(picker, func(c: Color): _on_stop_color_changed(c, idx),
		_look_begin, func(): _look_commit("Ramp stop colour"))
	head.add_child(picker)
	_stops_head_lbl = DccTheme.mono_label("#%s" % col.to_html(false).to_upper(), "text", DccTheme.FS_SMALL)
	head.add_child(_stops_head_lbl)
	head.add_child(DccTheme.spacer())
	head.add_child(DccTheme.mono_label("%d m" % int(round(_ramp_metres(float(pair[0])))), "accent",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_SMALL))
	sec.add_child(head)

	## Hand-built rather than `DccWidgets.slider()`: the readout is a
	## DERIVED metre figure (position × peak_m), not the raw 0..1 value that
	## helper's own unit-suffix formatter would print -- the same reason
	## `render_workspace.gd`'s own position slider bypasses it too.
	var pos_row := HBoxContainer.new()
	pos_row.add_theme_constant_override("separation", 8)
	pos_row.custom_minimum_size.y = 24
	var pos_l := DccTheme.label("Elevation", "text_dim", DccTheme.FS_SMALL)
	pos_l.custom_minimum_size.x = _FIELD_LABEL_W
	pos_row.add_child(pos_l)
	var pos_slider := HSlider.new()
	pos_slider.min_value = 0.0
	pos_slider.max_value = 1.0
	pos_slider.step = 0.005
	pos_slider.value = float(pair[0])
	pos_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pos_slider.custom_minimum_size.y = 14
	pos_slider.focus_mode = Control.FOCUS_NONE
	pos_row.add_child(pos_slider)
	var pos_readout := DccTheme.mono_label("%d m" % int(round(_ramp_metres(float(pair[0])))), "text", DccTheme.FS_SMALL)
	pos_readout.custom_minimum_size.x = 56
	pos_readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	pos_row.add_child(pos_readout)
	pos_slider.value_changed.connect(func(v: float): pos_readout.text = "%d m" % int(round(_ramp_metres(v))))
	pos_slider.drag_started.connect(_look_begin)
	pos_slider.drag_ended.connect(func(_c: bool): _on_stop_position_committed(idx, pos_slider.value))
	sec.add_child(pos_row)

	var del := DccWidgets.action(sec, "Delete", _on_stop_delete.bind(idx))
	del.disabled = stops.size() <= 1
	if stops.size() <= 1:
		del.tooltip_text = "A ramp needs at least two stops."

## Metres above sea level a relative ramp position stands for on THIS world --
## the same formula `render_workspace.gd::_ramp_metres` uses, duplicated for
## the same "no shared home for a two-line helper" reason `_build_ramp_bar`
## gives. `0` before parameters are read, which reads as `0 m` honestly
## rather than a metre figure derived from a peak nobody has measured yet.
func _ramp_metres(at: float) -> float:
	if not bridge.params_available():
		return 0.0
	var peak = bridge.param_get("peak_m")
	return at * (float(peak) if peak != null else 0.0)

## Re-finds a stop by the position it should now have, after any edit that
## can change `get_color_ramp()`'s own sort order (a moved stop crossing a
## neighbour, an add, a reverse). `_stops_selected` is a plain index into
## that sorted list, so it cannot simply be kept from before such an edit --
## this re-derives it from the one thing that is still true: the position the
## edit itself just gave the stop we care about.
func _find_stop_near(stops: Array, position: float) -> int:
	var best := -1
	var best_d := INF
	for i in stops.size():
		var d: float = absf(float(stops[i][0]) - position)
		if d < best_d:
			best_d = d
			best = i
	return best

## Blend `choice` handler: wraps `bridge.set_ramp_mode(modes[i])` in a look-history entry
## (`Ramp blend: ...`), syncs the CARTO editor (`_sync_carto_ramp`) and rebuilds. A discrete pick,
## so a rebuild is safe here.
func _on_stops_mode_changed(i: int, modes: Array) -> void:
	_look_begin()
	bridge.set_ramp_mode(String(modes[i]))
	_look_commit("Ramp blend: %s" % String(modes[i]))
	_sync_carto_ramp()
	_rebuild()

## Live widgets of the stops section that show a stop's colour, so a colour
## sample can repaint them in place. Cleared at the top of `_build_stops` and
## guarded with `is_instance_valid` at use: a `_rebuild()` frees them.
var _stops_bar: Control
## Stop index -> colour swatch of that stop's row (see the block above).
var _stops_row_sw: Dictionary = {}
## Stop index -> the row's label (see the block above).
var _stops_row_lbl: Dictionary = {}
## The selected stop's `#RRGGBB` readout label (see the block above).
var _stops_head_lbl: Label

## A colour sample from the selected-stop picker. **Deliberately no
## `_rebuild()`**: that frees the `ColorPickerButton` and its popup on the very
## first sample, so a drag could never continue (found by the 2026-10 paint QA).
## The engine ramp is written, the one swatch/label/bar is repainted in place,
## and the map and the CARTO ramp editor are told through
## `RenderWorkspace.on_ramp_edited_elsewhere()`, which is the same refresh a
## CARTO swatch edit does (`_push_ramp`).
func _on_stop_color_changed(c: Color, idx: int) -> void:
	var stops: Array = bridge.color_ramp()
	if idx < 0 or idx >= stops.size():
		return
	var old := stops[idx][1] as Color
	stops[idx][1] = Color(c.r, c.g, c.b, old.a)
	if bridge.set_color_ramp(stops) <= 0:
		return
	_refresh_stops_in_place(bridge.color_ramp(), idx)
	for ws in app._workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			ws._render.on_ramp_edited_elsewhere()

## Repaint, without rebuilding, everything the stops section shows of a colour:
## the row swatch and hex, the selected-stop hex and the gradient bar. `stops`
## is the engine's own (sorted) list read back after the write, so the dock
## shows what the engine holds rather than what the picker last said.
func _refresh_stops_in_place(stops: Array, idx: int) -> void:
	if idx < 0 or idx >= stops.size():
		return
	var col := stops[idx][1] as Color
	var sw = _stops_row_sw.get(idx)
	if sw != null and is_instance_valid(sw):
		sw.color = Color(col.r, col.g, col.b, 1.0)
	var lbl = _stops_row_lbl.get(idx)
	if lbl != null and is_instance_valid(lbl):
		lbl.text = "#%s" % col.to_html(false).to_upper()
	if _stops_head_lbl != null and is_instance_valid(_stops_head_lbl):
		_stops_head_lbl.text = "#%s" % col.to_html(false).to_upper()
	if _stops_bar != null and is_instance_valid(_stops_bar):
		_stops_bar.set_stops(stops, bridge.ramp_mode(), idx)

## Elevation slider `drag_ended` handler: writes the stop's new 0..1 position via
## `bridge.set_color_ramp`, closes the look entry (opened by the slider's `drag_started` ->
## `_look_begin`), re-finds the selection by position (the sort order may change), syncs CARTO and
## rebuilds. Not called on live slider ticks.
func _on_stop_position_committed(idx: int, target: float) -> void:
	var stops: Array = bridge.color_ramp()
	if idx < 0 or idx >= stops.size():
		return
	stops[idx][0] = target
	if bridge.set_color_ramp(stops) <= 0:
		return
	_look_commit("Move ramp stop")
	_stops_selected = _find_stop_near(bridge.color_ramp(), target)
	_sync_carto_ramp()
	_rebuild()

## Selected-stop `Delete`: removes the stop (refused at <= 1 stops) via
## `bridge.set_color_ramp` inside a look-history entry, clears the selection, syncs CARTO, rebuilds.
func _on_stop_delete(idx: int) -> void:
	var stops: Array = bridge.color_ramp()
	if stops.size() <= 1 or idx < 0 or idx >= stops.size():
		return
	_look_begin()
	stops.remove_at(idx)
	if bridge.set_color_ramp(stops) <= 0:
		return
	_look_commit("Delete ramp stop")
	_stops_selected = -1
	_sync_carto_ramp()
	_rebuild()

## New stop in the widest gap, coloured with what the ramp already shows
## there, and selected -- `render_workspace.gd::_on_add_stop`'s own
## algorithm, reused rather than reinvented; the "and selects it" half is
## §1.9's own spec, which that panel (no stop-selection concept) doesn't need.
func _on_stops_add() -> void:
	var stops: Array = bridge.color_ramp()
	var sorted := stops.duplicate()
	sorted.sort_custom(func(a, b): return float(a[0]) < float(b[0]))
	var at := 0.5
	var col := Color(0.5, 0.5, 0.5)
	if sorted.size() >= 2:
		var best := -1.0
		for i in sorted.size() - 1:
			var gap: float = float(sorted[i + 1][0]) - float(sorted[i][0])
			if gap > best:
				best = gap
				at = (float(sorted[i][0]) + float(sorted[i + 1][0])) * 0.5
				col = (sorted[i][1] as Color).lerp(sorted[i + 1][1] as Color, 0.5)
	elif sorted.size() == 1:
		at = clampf(float(sorted[0][0]) + 0.25, 0.0, 1.0)
		col = sorted[0][1] as Color
	_look_begin()
	stops.append([at, col])
	if bridge.set_color_ramp(stops) <= 0:
		return
	_look_commit("Add ramp stop")
	_stops_selected = _find_stop_near(bridge.color_ramp(), at)
	_sync_carto_ramp()
	_rebuild()

## The design's own Reverse: the same colours, top to bottom.
func _on_stops_reverse() -> void:
	var stops: Array = bridge.color_ramp()
	var target := -1.0
	if _stops_selected >= 0 and _stops_selected < stops.size():
		target = 1.0 - float(stops[_stops_selected][0])
	_look_begin()
	for s in stops:
		s[0] = 1.0 - float(s[0])
	if bridge.set_color_ramp(stops) <= 0:
		return
	_look_commit("Reverse ramp")
	if target >= 0.0:
		_stops_selected = _find_stop_near(bridge.color_ramp(), target)
	_sync_carto_ramp()
	_rebuild()

# -- Annotation (`rdAnno`, §1.10) --------------------------------------------
#
# **Appended** while the Label or Icon tool is armed (`rdMode4()` rule 3) --
# one section for both, matching §1.3's own title table. Reads
# `bridge.label_get_selected()`/`label_list()`/`icon_list()` fresh every
# rebuild, so there is no draft of its own to fall out of step.
#
# **The selected label's own text field commits on submit/defocus, not on
# every keystroke.** `cartography_workspace.gd`'s own left-dock Labels panel
# already carries a fuller seven-field form for the same selection (size,
# size mode, angle, font, colour, plus Confirm/Cancel over the same
# `label_bridge` edit session `label_confirm_edit`/`label_cancel_edit` gates)
# -- its own doc comment names §1.10's own shape as what it was standing in
# for. Both this section and that form write through the identical
# `label_set()`, so neither can hold a value the other disagrees with once
# either one loses focus; committing on submit/defocus here (matching that
# form's own Font field, not its Text field's more eager live-apply) keeps
# the two from visibly disagreeing while one is mid-keystroke.

## Builds the Annotation context (appended while the Label or Icon tool is armed): the selected label's editor when one is selected, then a 'placed this session' section with label and icon counts and a Clear all action. It re-reads the bridge on every rebuild, so it keeps no draft of its own.
func _build_anno(body: Control) -> void:
	var sel := bridge.label_get_selected()
	if sel >= 0:
		var lb := bridge.label_get(sel)
		if not lb.is_empty():
			_build_anno_selected(body, sel, lb)

	## §1.3's `ANNOTATION` -- the tool's own name, which is this section's job
	## to carry now that the dock header keeps naming the selection instead
	## (`CTX_TITLES`' own note). The old header said only "Placed · this
	## session", which was a fine subtitle under a dock titled `Annotation` and
	## names nothing on its own once that title is the selection's.
	var sec := DccWidgets.section(body, "Annotation · placed this session")
	var label_count := bridge.label_list().size()
	var icon_count := bridge.icon_list().size()
	_field(sec, "Labels", str(label_count))
	_field(sec, "Icons", str(icon_count))
	var clear := DccWidgets.action(sec, "Clear all", _on_anno_clear_all)
	clear.disabled = label_count == 0 and icon_count == 0
	if clear.disabled:
		clear.tooltip_text = "Nothing placed yet."
	DccWidgets.note(sec,
		"Labels and icons are presentation -- they add nothing to and take nothing from the world model.")

## Selected-label editor for label `idx` (`lb` = `label_get`): text `LineEdit` (commits on
## submit or focus loss) and an Arc slider (-50..50, commits on drag end), plus delete. All writes go
## through `label_set`/`label_delete` handlers below.
func _build_anno_selected(body: Control, idx: int, lb: Dictionary) -> void:
	var sec := DccWidgets.section(body, "Selected label")

	var text_row := HBoxContainer.new()
	text_row.add_theme_constant_override("separation", 8)
	text_row.custom_minimum_size.y = 24
	var text_edit := LineEdit.new()
	text_edit.text = String(lb.get("text", ""))
	text_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	text_edit.text_submitted.connect(func(v: String): _on_anno_text_committed(idx, v))
	text_edit.focus_exited.connect(func(): _on_anno_text_committed(idx, text_edit.text))
	text_row.add_child(text_edit)
	sec.add_child(text_row)

	## `arc` is clamped `[-1,1]` in the engine (`label_bridge.rs`'s own
	## `set_arc`) -- §1.10 draws it `-50…+50`. `/50` is an exact round-trip of
	## that range, not a fabricated one: the reference's own arc control is a
	## percentage, and this port renormalised it the same way Hardness/
	## Softness were renormalised to `0..1` rather than kept as a second,
	## differently-scaled percentage field (`DECISIONS.md` §7k).
	var arc_pct := int(round(float(lb.get("arc", 0.0)) * 50.0))
	var arc_row := HBoxContainer.new()
	arc_row.add_theme_constant_override("separation", 8)
	arc_row.custom_minimum_size.y = 24
	var arc_l := DccTheme.label("Arc", "text_dim", DccTheme.FS_SMALL)
	arc_l.custom_minimum_size.x = _FIELD_LABEL_W
	arc_row.add_child(arc_l)
	var arc_slider := HSlider.new()
	arc_slider.min_value = -50
	arc_slider.max_value = 50
	arc_slider.step = 1
	arc_slider.value = arc_pct
	arc_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	arc_slider.custom_minimum_size.y = 14
	arc_slider.focus_mode = Control.FOCUS_NONE
	arc_row.add_child(arc_slider)
	var arc_readout := DccTheme.mono_label(str(arc_pct), "text", DccTheme.FS_SMALL)
	arc_readout.custom_minimum_size.x = 34
	arc_readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	arc_row.add_child(arc_readout)
	arc_slider.value_changed.connect(func(v: float): arc_readout.text = str(int(v)))
	arc_slider.drag_ended.connect(func(_c: bool): _on_anno_arc_committed(idx, arc_slider.value))
	sec.add_child(arc_row)

	var del := DccWidgets.action(sec, "✕ delete label", _on_anno_delete.bind(idx))
	del.add_theme_color_override("font_color", DccTheme.c("block"))
	DccWidgets.note(sec,
		"Size, size mode, angle, font and colour, plus Confirm/Cancel over this same edit -- Cartography ▸ Labels.")

## Selected-label text field commit: `bridge.label_set(idx, {text})`, refreshes the map's
## annotations and rebuilds.
func _on_anno_text_committed(idx: int, text: String) -> void:
	bridge.label_set(idx, {"text": text})
	if app != null and app.viewport != null:
		app.viewport.refresh_annotations()
	_rebuild()

## Selected-label Arc slider `drag_ended`: stores `pct / 50` clamped to -1..1 (the engine's
## arc range) via `label_set`, refreshes annotations, rebuilds.
func _on_anno_arc_committed(idx: int, pct: float) -> void:
	bridge.label_set(idx, {"arc": clampf(pct / 50.0, -1.0, 1.0)})
	if app != null and app.viewport != null:
		app.viewport.refresh_annotations()
	_rebuild()

## Selected-label delete button: `bridge.label_delete(idx)`, refreshes annotations,
## hints in the status bar, rebuilds.
func _on_anno_delete(idx: int) -> void:
	bridge.label_delete(idx)
	if app != null and app.viewport != null:
		app.viewport.refresh_annotations()
	if app != null:
		app.set_status("hint", "label deleted", "text_ghost")
	_rebuild()

## Annotation `Clear all`: clears every label and icon (`label_clear_all`,
## `icon_clear_all`), refreshes annotations, hints, rebuilds. Presentation only; no world effect.
func _on_anno_clear_all() -> void:
	bridge.label_clear_all()
	bridge.icon_clear_all()
	if app != null and app.viewport != null:
		app.viewport.refresh_annotations()
	if app != null:
		app.set_status("hint", "labels and icons cleared", "text_ghost")
	_rebuild()

# -- Territory (`rdTerr`, §1.12) ---------------------------------------------
#
# **Appended** while the Territory tool is armed (`rdMode4()` rule 4 --
# unconditional on the tool). This comment used to end that sentence "so it
# wins over Faction/Settlement whenever Territory is armed", which was true of
# the code and is now the thing the owner's 2026-09-03 ruling overturned:
# **it wins over nothing.** A selected settlement or faction keeps the dock and
# this section arrives under it. That is the single case the ruling names --
# "the dock flips away from a selected settlement the moment a tool arms" --
# and it was the case measured failing.
#
# `civilization_workspace.gd` used to route a territory commit to this dock's
# own Faction context instead, with its own comment naming that gap
# ("right_dock.gd is explicitly not this pass's to change" --
# `_commit_territory`'s doc) -- that call is repointed to `show_territory`
# as part of wiring this section in.
#
# **Stats are commit-only, not live per dab.** `civ_faction_territory_stats`
# reads the COMMITTED `civ.territory`, never the in-progress draft
# (`CivTools::paint_at` only touches `territory_draft`, baked in on
# `commit()`) -- the same reason `civilization_workspace.gd`'s own
# tool-options row only refreshes this figure at arm/commit/discard, not per
# drag sample. `show_territory()` is called at exactly those same three
# events, never per dab.

## Builds the Territory context for `_terr_faction`: the faction's colour swatch and name, then claimed cells, area and contested cells from `civ_faction_territory_stats`. These are COMMITTED territory figures, refreshed when the tool arms and on commit or discard, never per dab. Shows 'No faction armed.' when `_terr_faction` is negative.
func _build_territory(body: Control) -> void:
	if _terr_faction < 0:
		DccWidgets.note(DccWidgets.section(body, "Territory"), "No faction armed.")
		return
	var roster := _faction_roster(_terr_faction)
	var sec := DccWidgets.section(body, "Territory")

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	if not roster.is_empty():
		var sw := ColorRect.new()
		sw.color = Color8(int(roster.get("color_r", 0)), int(roster.get("color_g", 0)), int(roster.get("color_b", 0)))
		sw.custom_minimum_size = Vector2(12, 12)
		sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		head.add_child(sw)
	var name_text := ("%d · %s" % [_terr_faction, String(roster.get("culture", "?")).capitalize()]) \
		if not roster.is_empty() else "faction %d" % _terr_faction
	head.add_child(DccTheme.mono_label(name_text, "text", DccTheme.FS_SMALL))
	sec.add_child(head)

	var stats := bridge.civ_faction_territory_stats(_terr_faction)
	if stats.is_empty():
		_accent_readout(sec, "Claimed cells", "0",
			"This faction has no committed territory yet.")
		_field(sec, "Area", "—", "No committed territory to measure.", false)
		_field(sec, "Contested", "—", "No committed territory to measure.", false)
	else:
		## Recomputed over the committed territory when the tool arms, and on
		## every commit and discard, not per paint dab.
		_accent_readout(sec, "Claimed cells", _thousands(float(stats.get("claimed_cells", 0))),
			"Cells this faction has claimed. Updates when territory is committed " +
			"or discarded, not with every brush stroke.")
		_field(sec, "Area", DccUnits.format_area(float(stats.get("area_km2", 0.0))))
		_field(sec, "Contested", str(int(stats.get("contested_cells", 0))), "Cells more than one faction has claimed.")

	DccWidgets.note(sec,
		"A claim dab is an ungated circle -- civ_tools_bridge::CivTools::paint_at pushes no coastline mask, so " +
		"painting into open water claims it too (civilization_workspace.gd's own disclosed gap, not new here).")

# -- Way / Route draft (`rdMode4()` rule 7, §1.14) --------------------------
#
# **Appended** while Way or Route is armed over a non-empty draft. Every
# reading is computed here from the draft this dock was handed plus the live
# world -- nothing in this section is a number somebody else measured earlier.
#
# **Two of §1.14's four rows are deliberately not the reference's.**
#
# * `LENGTH` is `fmtKm(Σ|Δ| × 2.5)` there -- 2.5 km per cell, hardcoded in a
#   prototype with one map size. This port has a real one, so it goes through
#   `_route_length_text()`, the same call the Route context and the collapsed
#   readout already use.
# * `GRADE · MAX` is the literal **`4.2%`** in the reference's own markup, which
#   §1.14 flags as hardcoded. A placeholder is not a reading, so it is computed
#   from `sample_cell()`'s `elevation_m` at each waypoint and **dashed with its
#   reason** when the elevation is not there to read -- never defaulted to a
#   plausible-looking zero (`MISTAKES.md`, "no value as a plausible value").
#
# **These are the draft's lengths, not the committed way's, and the note says
# so.** `way_commit()`/`route_commit()` Dijkstra-join the waypoints, so the
# path that actually lands is longer than the straight chain measured here and
# does not exist until the commit runs. The reference's own footnote -- *"Esc
# commits the way · hovering shows the live snap preview"* -- is half false in
# this port (`tool_overlay.set_path_preview()` draws the placed points, not a
# hover preview), so the true half is kept and the false half replaced by the
# disclosure above rather than copied.

## Builds the Way or Route draft context from `_way_draft` (`_way_owner` picks the title): waypoint count, the straight-chain length, and the maximum grade computed from the live height field (dashed with a reason rather than a 0 when it cannot be read). These are the draft's figures, not the committed path's, which is Dijkstra-joined cell by cell and will differ.
func _build_way(body: Control) -> void:
	var is_way := _way_owner == "way"
	var sec := DccWidgets.section(body, "Way draft" if is_way else "Route draft")
	var pts := _way_draft.size()
	## The draft lives in the native engine, which snaps each point before
	## returning it; this is the copy kept for the canvas preview, handed over
	## on every change.
	_accent_readout(sec, "Waypoints" if is_way else "Stops", str(pts),
		"Points placed in this draft so far.")
	_field(sec, "Length", _route_length_text(_way_draft),
		"Straight-line total over the placed points, converted with this world's own " +
		"map width -- not the reference's hardcoded 2.5 km cell. Not the committed " +
		"distance either: the commit Dijkstra-joins the waypoints, so what lands is " +
		"a cell-by-cell path and not this straight chain.", true, true)
	var grade := _way_max_grade()
	if grade.is_empty():
		## Elevation reads are omitted when there is no height field to read;
		## this row dashes rather than printing a 0 that would look like flat
		## ground.
		_field(sec, "Grade · max", "—",
			"Needs two points on distinct cells over a generated world to compute.",
			false, true)
	else:
		_field(sec, "Grade · max", "%.1f%%" % float(grade[0]),
			"Steepest segment of the draft: |Δ elevation_m| over the ground distance " +
			"between two consecutive points. The reference hardcodes 4.2% here; this row " +
			"is computed from the live height field instead. The committed way is routed " +
			"cell by cell, so its own maximum will differ from this one.", true, true)
	if is_way and _way_kind != "":
		## A draft's way type is fixed for its whole lifetime, unlike the
		## legacy reference, which re-read the chosen type at commit time.
		_field(sec, "Surface", _way_kind,
			"The way type this draft was begun with. Changing it restarts the draft.",
			true, true)
	DccWidgets.note(sec,
		("Esc commits the way" if is_way else "Esc commits the route") +
		" and leaves the tool armed; arming any other tool commits it too. Commit, " +
		"Discard and the way type are in the tool options bar, where the design puts them.")

## `GRADE · MAX`'s reading, or `[]` when there is nothing honest to report --
## the caller dashes the row with the reason rather than printing a number.
##
## The steepest straight-line segment of the draft: |Δ elevation| over the
## ground distance between two consecutive points, both in metres. The same
## segments `Length` totals, for the same reason -- the routed path the commit
## produces does not exist yet.
##
## Bails on the **first** point whose `elevation_m` is absent rather than
## skipping it: a maximum computed over some of the segments is not the
## maximum, and reporting it as one would be worse than the dash.
func _way_max_grade() -> Array:
	if bridge == null or not bridge.has_world or _way_draft.size() < 2:
		return []
	var gw := bridge.grid_size().x
	if gw <= 0 or bridge.last_width_km <= 0.0:
		return []
	var m_per_cell := bridge.last_width_km * 1000.0 / float(gw)
	var elev := PackedFloat64Array()
	for p in _way_draft:
		var cell := bridge.sample_cell(roundi(p.x), roundi(p.y))
		if not cell.has("elevation_m"):
			return []
		elev.append(float(cell["elevation_m"]))
	var worst := -1.0
	for i in range(1, _way_draft.size()):
		var run := _way_draft[i - 1].distance_to(_way_draft[i]) * m_per_cell
		if run <= 0.0:
			continue
		worst = maxf(worst, absf(elev[i] - elev[i - 1]) / run * 100.0)
	return [] if worst < 0.0 else [worst]

# -- Shared row/field vocabulary ------------------------------------------
#
# `DccWidgets` has category/section/group/advanced plus slider/toggle/
# choice/number/action/note -- every one of those either edits a value or
# explains a rule. A dock built entirely from live readouts needs a plain
# label:value row that reports rather than edits, which `DccWidgets`
# doesn't have; adding one there would be adding a control that edits
# nothing to a file whose whole job is drawing editable rows, so it stays
# local to the file that actually needs read-only inspection.

## Ruling BK: what `_field_label_fit` does, why, and what it must never do. It sizes a key/value row's LABEL column and makes
## a label that still does not fit end in an ellipsis rather than being cut mid-letter ("Boundary + distan", the 2026-11-15
## spot-check of the 320 dock's tablet capture, `OUTSTANDING_WORK.md`). The column is `base_w` scaled by the row's font
## ratio (`fs_prose` / `FS_SMALL`, 14 / 11 on touch, so 116 becomes 148 there; the pointer band is exactly `base_w`, so
## desktop is unchanged): the column was a pixel width fixed for the 11 px font and the tablet's 14 px text outgrew it.
## `OVERRUN_TRIM_ELLIPSIS` still collapses the label's own minimum width, but the custom minimum below restores the column,
## which is what keeps the value column's left edge aligned row to row. The row's tooltip is set to the full label text when
## the caller gave none, so a trimmed label is still readable on hover (a Label ignores no mouse here: an empty tooltip
## bubbles to the row). Must never touch the value column, widen the dock, or replace a caller's own tooltip.
func _field_label_fit(l: Label, row: Control, tooltip: String, base_w: int) -> void:
	var ratio := float(DccTheme.role_px("fs_prose")) / float(DccTheme.FS_SMALL) if DccTheme.is_tablet() else 1.0
	l.custom_minimum_size.x = roundi(float(base_w) * ratio)
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	if tooltip == "" and row.tooltip_text == "":
		row.tooltip_text = l.text

const _FIELD_LABEL_W := 116  ## Width in px of a row's label column (for example the Name row); no source found for the 116. The plan thumbnail's row narrows it.

# -- Artboard primitives (`design/proposed-2026-09-05`) ----------------------
#
# The three contexts the owner approved on 2026-09-05 -- HISTORY
# (`Main.dc.html`), ECOREGION (`Wildlife.dc.html`) and FACTION ▸ RELATIONS
# (`Relations.dc.html`) -- share five shapes the rest of this dock did not
# have: a stack header, a `--ctl` square, a state pip, a micro-bar and a
# caption/rule row. Built here once rather than three times.
#
# **Every colour goes through `DccTheme.c()`; not one hex from the artboard is
# pasted below.** The mapping was derived from `dcc_theme.gd`'s own `DARK`
# block, whose entries annotate themselves with the prototype property name
# (`"bg": Color("#0d0e0f")  ## --sur.`), and confirmed against the palette
# header's own `--prototype → here` table:
#
# | artboard | token | | artboard | token |
# |---|---|---|---|---|
# | `--sur` #0d0e0f | `bg` | | `--acc` #e0a34a | `accent` |
# | `--pan` #121314 | `panel` | | `--accInk` #141005 | `accent_ink` |
# | `--ins` #191c1e | `sunken` | | `--wash` α.09 | `accent_wash` |
# | `--ink` #e8ebec | `text_bright` | | `--wash2` α.16 | `accent_wash_2` |
# | `--body` #c8cbcd | `text` | | `--hair` α.10 | `line` |
# | `--sec` #a9adb0 | `text_secondary` | | `--div` α.07 | `line_soft` |
# | `--dim` #8d9296 | `text_dim` | | `--bor` α.16 | `border` |
# | `--faint` #6f7478 | `text_faint` | | `--good` #6fae7d | `good` |
# | `--dis` #5f6468 | `text_ghost` | | `--block` #c96a5a | `block` |
#
# Metrics likewise: `--m2` 9 is `FS_MICRO`/`fs_dock_header`, `--m1` 10 is
# `FS_TINY`/`fs_readout`, `--fs` is `FS_SMALL`/`fs_prose`, and `--row`'s drawn
# `calc(var(--row) - 6px)` = 22 is the figure every `_field()` above already
# uses. **`--ctl` is the one metric with no `DccTheme` role**: `ROLE`'s own
# header names it among four `densStr` tokens that "have no row at all"
# (`--ctl` 24 → 36, `--btnH`/`--row` 28 → 44), and `dcc_theme.gd` is not this
# lane's file, so the canvas's own pair is carried here.
const _CTL_PX := [24, 36]

## The plan thumbnail's renderer, and its box. `84 × 84` is
## `SettlementExtras.dc.html`'s own literal (`width:84px;height:84px`) and no
## `DccTheme` role carries it — `ROLE` holds type sizes, region boxes, bar and
## dock interiors, control padding and five density-varying widths, and has no
## row for a thumbnail. Stated here rather than routed through a role that
## would be the wrong one, the same way `_CTL_PX` above is.
const URBAN_DRAW := preload("res://shell/urban_layout_draw.gd")
const PLAN_THUMB_PX := 84  ## Plan thumbnail edge, `SettlementExtras.dc.html`'s `84px` (see the block above).

## `05-right-dock-and-bars.md` §5.7's own geometry, in its own units. The strip
## authors its chart as `viewBox="0 0 1000 130" preserveAspectRatio="none"`, so
## the four figures below are y positions inside that 130-unit box and are
## scaled to whatever height the dock gives them. `PROFILE_H` is the drawn box
## and `PROFILE_AXIS_H` the x-label strip under it (`height:14px`), which is
## why the artboard's chart column is 132 px tall; `PROFILE_Y_COL` is the
## metre-label column, 40 px at dock width against §5.7's 52 at viewport width.
const PROFILE_VIEWBOX_H := 130.0
const PROFILE_GRID_Y := [43.0, 86.0]  ## Grid-line y positions in the 130-unit viewBox (§5.7); read from the artboard per the block above.
const PROFILE_TRACE_BASE := 126.0  ## Trace baseline y in the 130-unit viewBox (§5.7, see the block above).
const PROFILE_TRACE_SPAN := 118.0  ## Trace vertical span in the 130-unit viewBox (§5.7, see the block above).
const PROFILE_H := 118  ## Drawn chart box height in px (see the block above).
const PROFILE_AXIS_H := 14  ## x-label strip under the chart, `height:14px` (see the block above).
const PROFILE_Y_COL := 40  ## Metre-label column width in px: 40 at dock width against §5.7's 52 (see the block above).
## The narrowest plot the trace is drawn into at all. Not a design figure: it
## is the width below which 121 samples collapse into a polygon Godot's
## triangulator rejects. See `_profile_chart()`'s own guard.
const PROFILE_MIN_PLOT_W := 8.0
## What the dock asks `measure_section()` for when it draws the Δ vertical
## profile. **121, not 120**: §5.7 records the prototype's own header as saying
## "120 samples" where its loop `for (i = 0; i <= n; i++)` with `n = 120`
## produces 121, and the SAMPLES row prints `samples.size()` rather than this
## constant so the two cannot disagree.
const PROFILE_SAMPLES := 121

## `cartalith_civ::relations::RELATION_STANCES`, the engine's five words, to
## the ink each chip draws in.
##
## **The band edges are deliberately not here.** `stance_for()` in
## `crates/cartalith-civ/src/relations.rs` is the single place they live, and
## `civ_faction_relations()` ships the resulting word beside the score in the
## same dictionary -- so the chip cannot drift out of sync with the number it
## sits next to, which is the design's own reason for the shape. Copying the
## thresholds into GDScript would create the second source of truth the design
## exists to avoid.
const STANCE_INK := {
	"allied": "good", "friendly": "accent", "neutral": "text_dim",
	"wary": "text_dim", "hostile": "block",
}

## The canvas's `--ctl` control size for the current density: 24 on desktop, 36 on tablet
## (`_CTL_PX`). Reads `DccTheme.is_tablet()` only.
func _ctl_px() -> int:
	return int(_CTL_PX[1] if DccTheme.is_tablet() else _CTL_PX[0])

## `DccWidgets.section()`'s body with no `§ TITLE` above it, for a block whose
## artboard draws no heading. Same margins, same separation, and the header's
## own `margin_top:10` folded in so the block keeps its place in the column.
func _headless_section(parent: Control) -> VBoxContainer:
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	pad.add_theme_constant_override("margin_right", 12)
	pad.add_theme_constant_override("margin_top", 10)
	pad.add_theme_constant_override("margin_bottom", 6)
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(body)
	parent.add_child(pad)
	return body

## The artboard's `.rule` is `1px var(--div)`; `DccTheme.rule()` draws `--hair`
## (`line`), which is the heavier *region* separator. Both exist in the
## prototype and this is the lighter one.
func _soft_rule() -> Control:
	var r := ColorRect.new()
	r.color = DccTheme.c("line_soft")
	r.custom_minimum_size = Vector2(0, 1)
	r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	r.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return r

## `.cap` — uppercase Plex tracked `.2em`, `var(--faint)`.
func _cap(text: String) -> Label:
	return DccTheme.mono_label(text.to_upper(), "text_faint",
		DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO,
		2, true)

## The caption ▸ rule ▸ trailing-note row all three artboards use to open a
## sub-section (`FAUNA · 17 —————— by abundance`). `trailing` may be empty.
func _caption_row(parent: Control, cap_text: String, trailing: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if DccTheme.is_tablet() else 22
	row.add_child(_cap(cap_text))
	row.add_child(_soft_rule())
	if trailing != "":
		row.add_child(DccTheme.mono_label(trailing, "text_ghost",
			DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO))
	parent.add_child(row)

## `05-right-dock-and-bars.md` §1.7's header, which the approved HISTORY
## artboard is deliberately the twin of: count, literal label, spacer, undo and
## redo `--ctl` squares, closed by a `--div` rule.
##
## The count is `DccTheme.hero2()` rather than a literal font size. §1.7 draws
## it at 20 px and **no `ROLE` row carries 20**; `fs_hero_2` (22 / 26) is the
## nearest token and its own doc names exactly this case -- "the second,
## smaller accent readout … inside a dock rather than at the top of one".
func _stack_head(parent: Control, count_text: String, cap_text: String,
		on_undo: Callable, on_redo: Callable, can_undo: bool, can_redo: bool) -> void:
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 6)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(head)
	head.add_child(DccTheme.hero2(count_text))
	head.add_child(_cap(cap_text))
	var sp := Control.new()
	sp.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(sp)
	head.add_child(_ctl_square(DccIcons.SYMBOLS["undo"], on_undo, can_undo,
		"Undo the newest step." if can_undo else "Nothing to undo."))
	head.add_child(_ctl_square(DccIcons.SYMBOLS["redo"], on_redo, can_redo,
		"Redo the step the cursor last stepped off." if can_redo
		else "Nothing to redo — the tail is empty, or a new operation dropped it."))
	parent.add_child(_soft_rule())

## §1.7's `var(--ctl)` square: `background:var(--ins)`, radius 8,
## `color:var(--sec)`.
func _ctl_square(glyph: String, on_press: Callable, enabled: bool, tip: String) -> Button:
	var b := Button.new()
	b.text = glyph
	## Not flat: every state below (`normal`/`disabled`/`pressed`/`hover`) is a
	## real fill, and a flat `Button` draws none of them -- this square was
	## always bare glyph-on-nothing, the "§1.7 `var(--ctl)` square" comment
	## above notwithstanding. Same mechanism `layers_popover.gd` found first.
	b.flat = false
	b.focus_mode = Control.FOCUS_NONE
	b.disabled = not enabled
	b.tooltip_text = tip
	b.custom_minimum_size = Vector2(_ctl_px(), _ctl_px())
	b.add_theme_font_override("font", DccTheme.mono(0))
	b.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_readout") if DccTheme.is_tablet() else DccTheme.FS_SMALL)
	b.add_theme_color_override("font_color", DccTheme.c("text_secondary"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	var rest := DccTheme.flat(DccTheme.c("sunken"), 8)
	b.add_theme_stylebox_override("normal", rest)
	b.add_theme_stylebox_override("disabled", rest)
	b.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash_2"), 8))
	b.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("accent_wash"), 8))
	if on_press.is_valid():
		b.pressed.connect(on_press)
	return b

## The 7 px state dot: filled above the boundary, hollow below (`Main.dc.html`).
func _pip(filled: bool, token: String) -> Control:
	var p := Panel.new()
	p.custom_minimum_size = Vector2(7, 7)
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var sb := StyleBoxFlat.new()
	sb.set_corner_radius_all(4)
	if filled:
		sb.bg_color = DccTheme.c(token)
	else:
		sb.bg_color = Color(0, 0, 0, 0)
		sb.border_color = DccTheme.c(token)
		sb.set_border_width_all(1)
	p.add_theme_stylebox_override("panel", sb)
	return p

## `.bar` — a 4 px `var(--ins)` track with an accent fill. `frac` is clamped,
## and `tip` must say what the fraction is *of*: a bar with no stated
## denominator is a shape, not a reading.
##
## `token` is the fill's ink. `SettlementExtras.dc.html`'s WHY HERE list draws
## its last row's bar in `var(--dis)` rather than `var(--acc)` — the artboard's
## own way of saying "this factor is not why the town is here" — so the fill is
## a parameter rather than a constant. Every earlier caller keeps `accent`.
func _micro_bar(parent: Control, frac: float, tip: String,
		token: String = "accent") -> void:
	var track := Panel.new()
	track.custom_minimum_size.y = 4
	track.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	track.tooltip_text = tip
	track.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("sunken"), 2))
	var fill := Panel.new()
	fill.mouse_filter = Control.MOUSE_FILTER_IGNORE
	fill.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c(token), 2))
	fill.anchor_right = clampf(frac, 0.0, 1.0)
	fill.anchor_bottom = 1.0
	track.add_child(fill)
	parent.add_child(track)

## `SettlementExtras.dc.html`'s own section head, for the three sections that
## artboard **appends** to §1.11's rows: a `▾` caret, the title in the same
## faint tracked micro `_cap()` draws, and a trailing note pushed right.
##
## Neither existing factory fits, and the reason is the trailing slot rather
## than the ink. `DccWidgets.section()` draws `§ TITLE` — the artboard's only
## `§` is the dock title — and `DccWidgets.group()` already has this caret,
## this ink (`text_faint`), this size (`FS_HEADER` 9 = `--m2`) and this
## tracking (2 ≈ `.2em`); what neither has is somewhere to put `Kel Vharan`,
## `draft` or `5 factors`. The body below is `group()`'s, `margin_left:10`,
## and the caret is drawn because these collapse.
##
## `emphasis` picks the trailing ink the artboard actually draws, which is not
## one value: FAITH's plurality is `var(--sec)` at `--m1`, while CITY LAYOUT's
## `draft` and WHY HERE's `5 factors` are `var(--dis)` at `--m2`.
func _ext_section(parent: Control, title: String, trailing: String,
		tooltip: String = "", emphasis: bool = false) -> VBoxContainer:
	var tablet := DccTheme.is_tablet()
	parent.add_child(_soft_rule())
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.tooltip_text = tooltip
	parent.add_child(head)

	var btn := Button.new()
	btn.flat = true
	btn.focus_mode = Control.FOCUS_NONE
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.text = "%s %s" % [DccIcons.SYMBOLS["caret"], title.to_upper()]
	btn.tooltip_text = tooltip
	btn.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	btn.add_theme_font_override("font", DccTheme.mono(2, true))
	btn.add_theme_font_size_override("font_size",
		DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_HEADER)
	btn.add_theme_color_override("font_color", DccTheme.c("text_faint"))
	btn.add_theme_stylebox_override("normal", DccTheme.empty())
	btn.add_theme_stylebox_override("hover", DccTheme.empty())
	btn.add_theme_stylebox_override("pressed", DccTheme.empty())
	head.add_child(btn)

	## The expanding half of the row, and the same arrangement `_field()` uses
	## for the same reason: an ellipsis rather than `clip_text`, so a long
	## faith name says it was trimmed instead of collapsing this row's
	## reported minimum width and taking the dock's width with it.
	var tail := DccTheme.mono_label(trailing,
		"text_secondary" if emphasis else "text_ghost",
		DccTheme.role_px("fs_readout" if emphasis else "fs_dock_header") if tablet
		else (DccTheme.FS_TINY if emphasis else DccTheme.FS_MICRO))
	tail.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tail.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	tail.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	head.add_child(tail)

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 10)
	pad.add_theme_constant_override("margin_bottom", 6)
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(body)
	parent.add_child(pad)
	btn.pressed.connect(func(): body.visible = not body.visible)
	return body

## The adherence bar: one `var(--ins)` track, `parts` laid across it in
## proportion. `parts` is `[[weight, Color], ...]` in the order they are drawn,
## which must be the order of the list under it — the bar is a second encoding
## of a list that is complete without it (`civilization_workspace.gd`'s own
## rule for the same bar in CIVIL ▸ Religion), never the only one.
##
## Nothing is drawn at all when there is no weight to lay out: an empty track
## would read as a measured zero.
func _stacked_bar(parent: Control, parts: Array, tip: String) -> void:
	var total := 0.0
	for p in parts:
		total += maxf(0.0, float(p[0]))
	if total <= 0.0:
		return
	var track := Panel.new()
	track.custom_minimum_size.y = 6
	track.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	track.tooltip_text = tip
	track.clip_contents = true
	track.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("sunken"), 3))
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 0)
	row.set_anchors_preset(Control.PRESET_FULL_RECT)
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	track.add_child(row)
	for p in parts:
		var w := maxf(0.0, float(p[0]))
		if w <= 0.0:
			continue
		var seg := ColorRect.new()
		seg.color = p[1]
		seg.mouse_filter = Control.MOUSE_FILTER_IGNORE
		seg.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		seg.size_flags_stretch_ratio = w
		row.add_child(seg)
	parent.add_child(track)

## One WHY HERE row: the factor's name, its number, and a bar under both.
## `dim` draws the artboard's disfavoured row — ghost ink and a ghost bar —
## which is how a penalty and a factor that contributed nothing read.
func _factor_row(parent: Control, label_text: String, value_text: String,
		frac: float, dim: bool, tip: String) -> void:
	var tablet := DccTheme.is_tablet()
	var wrap := VBoxContainer.new()
	wrap.add_theme_constant_override("separation", 3)
	wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	wrap.tooltip_text = tip
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var l := DccTheme.mono_label(label_text, "text_ghost" if dim else "text_secondary",
		DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_TINY)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)
	row.add_child(DccTheme.mono_label(value_text, "text_ghost" if dim else "text_dim",
		DccTheme.role_px("fs_dock_header") if tablet else DccTheme.FS_MICRO))
	wrap.add_child(row)
	_micro_bar(wrap, frac, tip, "text_ghost" if dim else "accent")
	parent.add_child(wrap)

## The artboard's `84 × 84` plan, drawn from `urban_layouts()`' own dictionary
## through `urban_layout_draw.gd`'s static renderer — the same data and the
## same code the City Viewer and the map's deep-zoom layer draw.
##
## **`GUI_GAP_REGISTER.md` UM-03's open half, and the answer to "can a layout be
## produced at icon size" is yes.** That row said `peCityPreview` "needs a
## rendered layout at icon size, not a modal"; nothing about `draw_layout()` is
## modal-shaped — it takes a `CanvasItem`, a projection and a scale, and
## `map_overlay.gd` already calls it at a town box of a few dozen pixels.
##
## Two of its parameters are what make 84 px legible rather than mush, and both
## are borrowed from `map_overlay.gd`'s own call rather than invented here:
##
## * `detail = 0.0` — below 1.0 `draw_layout()` skips the per-lot district
##   fills, the farm furrows and the three per-roof passes (ink, ridge, drop
##   shadow). `map_overlay.gd` passes exactly this under `URBAN_FINE_BOX_PX`
##   (620 px); 84 is well under it, and a 3 800-lot town would otherwise spend
##   four passes each on sub-pixel detail.
## * `show_route_ends = false` — the approach-road terminals sit outside the
##   built mass and the fit below deliberately crops to it.
##
## The box is `CityViewerWindow.fit_box()`, the City Viewer's own opening frame, water included (Ruling LC item 18,
## S-04): the thumbnail previews that view, and a river town drawn without its river reads as a dry town. No margin is
## added around it: that box already carries the reference's own 8 % padding, and the City Viewer's further 16 px would be a
## fifth of this frame.
##
## **One pre-existing engine warning is visible through this, and it is not
## caused by drawing small.** Seed 77021 at 256x192 emits one `Invalid polygon
## data, triangulation failed` per draw of settlement 0's layout. Measured in
## `_triage_probe.gd` at three scales on the same layout: the **City Viewer's
## own** parameters (400 px, `px_floor` 1.0, `detail` 1.0) emit exactly the same
## one, as do 84 px with and without a 4x supersample. So it is a degenerate
## polygon in that town's own `blocks`/`markets`/`farmland` -- every ring in
## `urban_layout_draw.gd` is already guarded on `size() >= 3`, which a
## zero-area ring passes -- and it reaches the City Viewer and the map's
## deep-zoom layer identically. Seeds 483920 and 4242 emit none. Reported
## rather than worked around: `urban_layout_draw.gd` is not this lane's file,
## and a supersample was tried here and reverted because it removed neither the
## warning nor any measurable aliasing (374 distinct colours against 480 for
## the plain projection, same warm-pixel count).
func _plan_thumb(layout: Dictionary) -> Control:
	var frame := Panel.new()
	frame.custom_minimum_size = Vector2(PLAN_THUMB_PX, PLAN_THUMB_PX)
	frame.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
	frame.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	frame.clip_contents = true
	var sb := DccTheme.flat(DccTheme.c("sunken"), 6)
	sb.border_color = DccTheme.c("line_soft")
	sb.set_border_width_all(1)
	frame.add_theme_stylebox_override("panel", sb)
	var canvas := Control.new()
	canvas.set_anchors_preset(Control.PRESET_FULL_RECT)
	canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	frame.add_child(canvas)
	var box := CityViewerWindow.fit_box(layout)
	canvas.draw.connect(func() -> void:
		var size := canvas.size
		if size.x <= 0.0 or size.y <= 0.0:
			return
		URBAN_DRAW.draw_ground(canvas, Rect2(Vector2.ZERO, size), layout)
		var fit: float = minf(size.x / maxf(1.0, box.size.x), size.y / maxf(1.0, box.size.y))
		var origin := (size - box.size * fit) * 0.5 - box.position * fit
		var to_screen := func(p: Vector2) -> Vector2: return origin + p * fit
		URBAN_DRAW.draw_layout(canvas, layout, to_screen, fit, 1.0, 1.0, false, 0.0))
	return frame

## `05-right-dock-and-bars.md` §5.7's cross-section strip, at dock width.
##
## **This is a re-siting of a drawn design, not a new one**, so every figure is
## §5.7's: the `viewBox="0 0 1000 130"` box, the two gridlines at `y=43` and
## `y=86`, the trace's own `y = 126 − ((v − min)/range × 118)` with a
## `max(max − min, 1)` range floor, and the three x labels `A · 0` /
## `fmtKm(len/2)` / `B · {len}`. The y column is §5.7's `secTop` = max,
## `secMid` = `round((min+max)/2)`, `secBot` = min.
##
## **§5.7 records two defects in the delivered prototype and neither is
## reproduced here.** Its header claims `×4 exaggeration` where `secSample()`
## applies none — this draws the profile normalised to min…max, which is what
## that function actually does — and it says *120 samples* where its own loop
## (`for i = 0; i <= n; i++`, `n = 120`) yields **121**. The caller asks the
## engine for 121 and prints what came back.
##
## Ink through tokens, not §5.7's hexes, and the two halves settle each other:
## `secLineCol` is `#e0a34a` dark / `#a4650f` light, which is `accent` in both
## palettes exactly; `secGridCol` is `line_soft`, which is what
## `section_strip.gd` already draws its own gridlines with. `secFillCol`
## shares `accent_wash`'s RGB in both themes and differs only in alpha
## (.13/.12 against the token's .09) — the token is taken rather than a fourth
## literal amber introduced to gain four hundredths.
func _profile_chart(parent: Control, samples: Array, stats: Dictionary,
		length_km: float, tip: String) -> void:
	var lo := float(stats.get("min_m", 0.0))
	var hi := float(stats.get("max_m", 0.0))
	var span := maxf(1.0, hi - lo)
	var chart := Control.new()
	chart.custom_minimum_size.y = PROFILE_H + PROFILE_AXIS_H
	chart.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	chart.tooltip_text = tip
	chart.draw.connect(func() -> void:
		var font := DccTheme.mono(0)
		var fs := DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() \
			else DccTheme.FS_MICRO
		var ghost := DccTheme.c("text_ghost")
		var rule := DccTheme.c("line_soft")
		var k := float(PROFILE_H) / PROFILE_VIEWBOX_H
		var x0 := float(PROFILE_Y_COL + 9)
		## **Nothing is drawn before the container has given this a width.** A
		## `Control` draws once at its own construction size, which is zero, and
		## `maxf(1.0, ...)` below would then put all 121 trace points inside one
		## pixel -- a sliver `draw_colored_polygon` cannot triangulate, which
		## Godot reports as `Invalid polygon data, triangulation failed` twice
		## per profile and which is how this guard was found. The layout pass
		## queues a second draw at the real width.
		if chart.size.x <= x0 + PROFILE_MIN_PLOT_W:
			return
		var w := maxf(1.0, chart.size.x - x0)
		chart.draw_string(font, Vector2(0, fs), _thousands(hi),
			HORIZONTAL_ALIGNMENT_RIGHT, PROFILE_Y_COL, fs, ghost)
		chart.draw_string(font, Vector2(0, PROFILE_H * 0.5 + fs * 0.5),
			_thousands((lo + hi) * 0.5), HORIZONTAL_ALIGNMENT_RIGHT, PROFILE_Y_COL, fs, ghost)
		chart.draw_string(font, Vector2(0, PROFILE_H), _thousands(lo),
			HORIZONTAL_ALIGNMENT_RIGHT, PROFILE_Y_COL, fs, ghost)
		chart.draw_line(Vector2(x0 - 1, 0), Vector2(x0 - 1, PROFILE_H), rule, 1.0)
		for gy in PROFILE_GRID_Y:
			chart.draw_line(Vector2(x0, float(gy) * k), Vector2(x0 + w, float(gy) * k), rule, 1.0)
		var n := samples.size()
		var pts := PackedVector2Array()
		for i in n:
			var d: Dictionary = samples[i]
			var vy: float = PROFILE_TRACE_BASE \
				- ((float(d.get("elev_m", 0.0)) - lo) / span) * PROFILE_TRACE_SPAN
			pts.append(Vector2(x0 + w * float(i) / float(maxi(1, n - 1)), vy * k))
		if pts.size() >= 2:
			var fill := pts.duplicate()
			fill.append(Vector2(x0 + w, PROFILE_H))
			fill.append(Vector2(x0, PROFILE_H))
			chart.draw_colored_polygon(fill, DccTheme.c("accent_wash"))
			chart.draw_polyline(pts, DccTheme.c("accent"), 1.6, true)
		var by := float(PROFILE_H + PROFILE_AXIS_H - 3)
		chart.draw_string(font, Vector2(x0, by), "A · 0",
			HORIZONTAL_ALIGNMENT_LEFT, w, fs, ghost)
		chart.draw_string(font, Vector2(x0, by), DccUnits.format(length_km * 0.5),
			HORIZONTAL_ALIGNMENT_CENTER, w, fs, ghost)
		chart.draw_string(font, Vector2(x0, by), "B · %s" % DccUnits.format(length_km),
			HORIZONTAL_ALIGNMENT_RIGHT, w, fs, ghost))
	parent.add_child(chart)

## The stance pill. Word from the engine, ink from `STANCE_INK`, background a
## .16 wash of that same ink -- except `text_dim`, whose wash would be
## invisible and which the artboard draws on `var(--ins)` instead.
func _stance_chip(parent: Control, stance: String) -> Label:
	var ink := String(STANCE_INK.get(stance, "text_dim"))
	var bg := DccTheme.c("sunken")
	if ink == "accent":
		bg = DccTheme.c("accent_wash_2")
	elif ink != "text_dim":
		bg = Color(DccTheme.c(ink), 0.16)
	var l := DccTheme.mono_label(stance.to_upper(), ink,
		DccTheme.role_px("fs_dock_header") if DccTheme.is_tablet() else DccTheme.FS_MICRO, 1)
	var sb := DccTheme.flat(bg, 999)
	sb.content_margin_left = 8
	sb.content_margin_right = 8
	sb.content_margin_top = 2
	sb.content_margin_bottom = 2
	l.add_theme_stylebox_override("normal", sb)
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	parent.add_child(l)
	return l

## **The pane's width is an input, never an output.** A Godot `Label` with no
## trimming reports its own text width as its *minimum* width, and that number
## travels up through the row, the section, the `ScrollContainer` (whose
## horizontal scrolling is disabled, so it forwards its child's minimum width
## whole) and into the right dock's `PanelContainer`, whose `custom_minimum_size
## .x` is a floor and not a ceiling. So a value wider than the dock made the
## dock wider, and since the viewport is the one `SIZE_EXPAND_FILL` child of
## the same `HBoxContainer`, the map lost exactly those pixels -- on every
## mouse-move that changed a value's length. Measured before this line existed:
## the Sample panel's "Nearest settlement" row forced a 286 px minimum against
## a 300 px dock, so the dock breathed 300 <-> 319 px and the viewport 440 <->
## 421 px as the cursor crossed from one settlement's neighbourhood to another.
##
## `text_overrun_behavior` is the fix rather than `clip_text`: both collapse the
## reported minimum width to 1 px, but the ellipsis says the value was trimmed
## instead of amputating it silently. Every row in this dock reports rather than
## edits, so there is nothing here that a trimmed value can break.
##
## `label_w` narrows the label column for the handful of rows whose *value* is
## the content (a settlement name) rather than a short reading.
## `GUI_GAP_REGISTER.md` §57 / `UNWIRED_FUNCTIONS.md` "the tablet interior
## walk": this dock's single most-repeated row builder, resolved at
## construction the same way `DccWidgets._row()` now is -- `role_px("row_min_h")`
## for the row, `"fs_prose"` for the label (prose, `DccTheme.label()`) and
## `"fs_readout"` for a mono value (Plex, `DccTheme.mono_label()`). A non-mono
## value stays prose-sized, matching the label beside it.
func _field(parent: Control, label_text: String, value_text: String,
		tooltip: String = "", reachable: bool = true, mono: bool = false,
		label_w: int = _FIELD_LABEL_W) -> Label:
	var tablet := DccTheme.is_tablet()
	var row := HBoxContainer.new()
	## `gap:10px`, a markup literal on the key/value row (`ENV:961`) and the
	## same literal on every other key/value row this dock draws -- measure
	## (`ENV:982`), region (`ENV:990`), place (`ENV:1120`), territory
	## (`ENV:1133`) and way (`ENV:1166`) all write `gap:10px`, so this is one
	## figure and not five. It was 8. `--g` is also 10 at the base density but
	## is **not** what the canvas cites here: on touch `--g` goes to 12
	## (`ENV:1819`) while these rows keep the literal, so reading the token
	## would silently widen the tablet.
	row.add_theme_constant_override("separation", ROW_GAP)
	## `min-height:calc(var(--row) - 6px)` = 28 - 6 (`ENV:961`). Already
	## conformant on the pointer band before this pass -- stated because
	## "still 22" is a measurement. **The touch band deliberately is not**:
	## `calc(--row - 6)` is 38 there and `row_min_h` is 44, because 44 dp is the
	## tap floor and 38 would put every reading row under it. Disclosed rather
	## than converged.
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	row.tooltip_text = tooltip
	var label_fs := DccTheme.role_px("fs_prose") if tablet else DccTheme.FS_SMALL
	var l := DccTheme.label(label_text, "text_dim", label_fs)
	_field_label_fit(l, row, tooltip, label_w)
	row.add_child(l)
	var token := "text" if reachable else "text_ghost"
	var v: Label
	if mono:
		var mono_fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL
		v = DccTheme.mono_label(value_text, token, mono_fs)
	else:
		v = DccTheme.label(value_text, token, label_fs)
	v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	v.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(v)
	parent.add_child(row)
	return v

## §6: "elevation (large accent readout)". The only such readout the dock
## has. Returns the value `Label` so `on_cursor_sampled` can write metres
## into it in place, the same way every other Sample row is updated.
func _accent_readout(parent: Control, label_text: String, value_text: String,
		tooltip: String, divider: bool = false) -> Label:
	var wrap := VBoxContainer.new()
	## `gap:2px` between the caption and the number (`ENV:955`, and the same
	## figure again at `ENV:971` and `ENV:1039`). It was 0.
	wrap.add_theme_constant_override("separation", HERO_GAP)
	wrap.tooltip_text = tooltip
	var caption_fs := DccTheme.role_px("fs_prose") if DccTheme.is_tablet() else DccTheme.FS_SMALL
	wrap.add_child(DccTheme.label(label_text, "text_dim", caption_fs))
	## This used to hard-code `26` and argue that §6's "one big accent readout
	## per context" was deliberately pinned. `BUILD_ANSWERS.md` §2.4 reverses
	## that on 2026-08-31 -- *"The three unscaled values -- all three now scale.
	## They were oversights."* -- so the size comes from `fs_hero`'s own
	## desktop/tablet pair instead.
	##
	## Through `DccTheme.hero()`, not a second `role_px("fs_hero")` read here:
	## that helper's own doc names this exact readout ("§6's elevation") and had
	## no caller, so this row is what it was written for. It also draws in Plex,
	## which is what `mono_label()` is for -- every numeric readout in this
	## shell -- where `DccTheme.label()` left the dock's one big number in prose.
	var v := DccTheme.hero(value_text)
	## Same rule as `_field()`: this is the fastest row in the dock to outgrow
	## the pane, and it is rewritten on every mouse-move.
	v.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	wrap.add_child(v)
	parent.add_child(wrap)
	if divider:
		parent.add_child(_hero_divider())
	return v

# -- The hero block's own geometry (`ENV:955`) --------------------------------
#
# Measured against the PC canvas 2026-09-07. The canvas closes a hero block
# with `padding-bottom:10px; border-bottom:1px solid var(--div);
# margin-bottom:9px` -- `ENV:955` (sample), `ENV:971` (measure), `ENV:1039`
# (paint), and `ENV:997` in the stamp counter's row form. `--div`, not
# `--hair`, which is why this draws `_soft_rule()` and not `DccTheme.rule()`.
# Nothing in this dock drew it.

const HERO_GAP := 2          ## `ENV:955` `gap:2px`, caption to number.
const HERO_RULE_ABOVE := 10  ## `ENV:955` `padding-bottom:10px`.
const HERO_RULE_BELOW := 9   ## `ENV:955` `margin-bottom:9px`.
## `DccWidgets.section()`'s body `separation`, which Godot inserts on BOTH
## sides of the divider node. Subtracted below so the DRAWN gaps are the
## canvas's 10 and 9 rather than 12 and 11 -- `_rdconform_probe.gd` asserts the
## drawn distances, not these constants, for exactly that reason.
const SECTION_BODY_SEP := 2
const ROW_GAP := 10          ## `ENV:961` `gap:10px`, the key/value row.
const PAINT_ROW_GAP := 9     ## `ENV:1044` `gap:9px`, the paint legend row.
const H_ROW := 28            ## `--row` (`ENV:25`). Touch 44 via `row_min_h`.

## **Opt-in, because three of this file's twelve accent readouts are not hero
## blocks in the canvas at all.** Territory (`ENV:1133`) and Way (`ENV:1166`)
## are plain key/value rows with a `500 20px` accent value and no rule under
## them, and the river panel has no canvas counterpart to take one from. A
## divider built into the factory would have drawn three the canvas denies.
func _hero_divider() -> MarginContainer:
	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_top", HERO_RULE_ABOVE - SECTION_BODY_SEP)
	m.add_theme_constant_override("margin_bottom", HERO_RULE_BELOW - SECTION_BODY_SEP)
	m.add_child(_soft_rule())
	return m

# -- Coordinate readout ----------------------------------------------------
#
# Two rules, one shared reason: the coordinate is the one reading in this dock
# that changes on literally every mouse-move, so it is both the row most able
# to destabilise the pane's width and the row most able to lie about how much
# the map actually knows.

## One cell's real size in km -- `map_width_km / gw`, the single quotient
## `GENERATION_PARAMETERS.md` says every resolution-dependent figure in this
## port is derived from (`terrain_detail_k`, `river_flow_thresh`,
## `civ_catchment_radius_cells`, `suppression_radius_cells` all take it).
## `0.0` when there is no world, or when a loaded save carried no extent.
func _cell_km() -> float:
	var gw := bridge.grid_size().x
	if gw <= 0 or bridge.last_width_km <= 0.0:
		return 0.0
	return bridge.last_width_km / float(gw)

## How many decimals a coordinate, in whatever unit is on screen, may
## honestly carry **for this world**.
##
## Every raster in this port is per-cell; nothing it can be asked -- elevation,
## biome, slope, territory -- distinguishes two points inside one cell. So the
## finest meaningful step in a coordinate is one cell, and one cell is not a
## fixed size: 2 400 km over 384 cells is 6.25 km per cell, 1 000 km over 2 048
## is 0.49 km, 200 km over 2 048 is 0.098 km. A fixed decimal count would print
## false precision on the first and throw real precision away on the last.
##
## The rule: the displayed step is the **largest power of ten no larger than
## one cell** -- `ceil(-log10(cell_km))`, clamped to 0..3. That gives 0
## decimals at 6.25 km/cell (1 km steps, one step ≈ a sixth of a cell), 1 at
## 0.49 km/cell, 2 at 0.098 km/cell. A decimal count can only move in factors
## of ten, so "no finer than a cell, and within one factor of ten of it" is the
## tightest honest rule available; the clamp at 3 stops a pathological
## metre-scale world asking for a column of digits nobody reads.
func _coord_decimals() -> int:
	var km := _cell_km()
	if km <= 0.0:
		return 0
	## The rule is "no larger than one cell IN THE UNIT SHOWN" -- converting
	## the printed value without re-deriving decimals here would let a step
	## that was <= one cell in km read as > one cell once mi/nmi shrinks the
	## cell's own number (1.5 km/cell rounds to the nearest 1 km, 2/3 of the
	## cell; the same 0-decimal rule over the converted 0.93 mi/cell would
	## round to the nearest 1 mi, wider than the cell it is meant to bound).
	return clampi(int(ceil(-log(DccUnits.to_unit(km)) / log(10.0))), 0, 3)

## The cell size as the `Position` row's tooltip states it, at whatever
## precision the number itself needs to be legible.
func _cell_km_text() -> String:
	var km := _cell_km()
	if km <= 0.0:
		return "of unknown size"
	## Metres is km's own subunit and stays km-mode-only: mi/nmi have no
	## equivalent this shell prints (feet, yards), so a sub-1-unit cell in
	## those modes reports through DccUnits like everything else rather than
	## inventing a subdivision nothing else here uses.
	if DccSettings.units_mode() == "km" and km < 1.0:
		return "%d m" % int(round(km * 1000.0))
	return "%.2f %s" % [DccUnits.to_unit(km), DccUnits.suffix()]

## Pad to a fixed character count so the pair keeps its columns in a mono
## label. Cosmetic only -- the row's *width* is already nailed down by
## `_field()`'s ellipsis; this is what stops the two numbers sliding past each
## other as digits come and go.
func _coord_pad(s: String, chars: int) -> String:
	return " ".repeat(maxi(0, chars - s.length())) + s

## `[position, cell]` for the two Sample coordinate rows. Both are pairs on one
## line: X and Y are one reading, and one row per axis was both a worse read
## and a second label free to size itself to its own digit count.
func _coord_texts(gx: float, gy: float, valid: bool) -> Array:
	if not valid or not bridge.has_world:
		return ["—", "—"]
	var gs := bridge.grid_size()
	var cw := str(maxi(gs.x, gs.y) - 1).length()
	var cell := "%s · %s" % [
		_coord_pad(str(int(round(gx))), cw), _coord_pad(str(int(round(gy))), cw)]
	var km := _cell_km()
	if km <= 0.0:
		## A loaded save with no recorded extent: the cell index is still real,
		## the km figure would be invented.
		return ["—", cell]
	## Converted once, here -- the canonical `km`/cell stays what `_cell_km()`
	## and the staleness/decimal math above use, and only this row's own
	## printed pair moves with the Units preference.
	var u := DccUnits.to_unit(km)
	var fmt := "%%.%df" % _coord_decimals()
	var kw := (fmt % DccUnits.to_unit(maxf(bridge.last_width_km, bridge.last_height_km))).length()
	return ["%s · %s %s" % [
		_coord_pad(fmt % (gx * u), kw), _coord_pad(fmt % (gy * u), kw), DccUnits.suffix()], cell]

## Sample `Nearest` row: the settlement closest to cell (gx, gy) by squared grid distance,
## `name (N cells)`; a dash when the cursor is off-map or no settlements exist. Reads
## `bridge.settlements()`; never invents a name.
func _nearest_settlement_text(gx: float, gy: float, valid: bool) -> String:
	if not valid:
		return "—"
	var list := bridge.settlements()
	if list.is_empty():
		return "—"
	var best_name := ""
	var best_d2 := INF
	for s in list:
		var d: Dictionary = s
		var dx := float(d["x"]) - gx
		var dy := float(d["y"]) - gy
		var d2 := dx * dx + dy * dy
		if d2 < best_d2:
			best_d2 = d2
			best_name = String(d["name"])
	return "%s (%.0f cells)" % [best_name, sqrt(best_d2)]
