extends Workspace
class_name CivilizationWorkspace

## The one route name (Ruling FO item 2): "Route N" from 1, a typed name wins.
const RouteName := preload("res://shell/route_name.gd")
const RegenerateCards := preload("res://shell/regenerate_cards.gd")  ## FX-08b: the waiting list's button.

## CIVIL domain (§3): settlements, population, economy, politics, culture,
## and (§4.5.3) the Settlement and Territory tools.
##
## The engine backs all five browsing categories as *readable* data
## (`get_settlements`, `get_provinces`, `get_trade_balances`,
## `get_factions`, `get_cultures`).
##
## **Culture was the exception until 2026-09-01, and had stopped being one
## on 2026-08-25.** This doc, and a note on screen in the panel itself, both
## said "there is no `get_cultures()` to read one from". There is: `lib.rs`'s
## `#[func] fn get_cultures()` closed `GUI_GAP_REGISTER.md` CV-02 and returns
## `{id, key, name, terrain_affinity, faction_count, factions,
## settlement_count, population}` per culture. Nothing called it -- not this
## file, and not `engine_bridge.gd`, which still has no wrapper for it (see
## `_cultures()` below for how this file reaches it in the meantime).
##
## `civ_tools_bridge.rs` (`UNIFIED_TOOL_PLAN.md` milestone F) now backs
## placing a settlement and painting territory too -- `STRANDED_TOOLS.md`
## rows 10 and 12, closed by the TOOLS block below. POI is the one third of
## §4.5.3's own table that stays unbuilt: `_civDropPOI` has no Rust
## counterpart anywhere in this workspace (`civ_tools_bridge.rs`'s own doc
## comment), so there is no `civ_drop_poi` to arm a button against -- see
## `_build_tools()`'s own comment for where that button would have gone.
##
## The five browsing categories below (Settlements/Population/Economy/
## Politics/Culture) stay read-only -- clicking a settlement or faction row
## pins it into the right dock (`right_dock.gd`'s Settlement/Faction
## contexts) exactly like clicking it on the map does. Only the TOOLS block
## writes to `bridge`.
##
## **Domain merge (2026-08-20, owner instruction: "Infra can be dropped as a
## name and can be absorbed by civil").** This dock now also carries the
## former INFRA domain's five subjects and its Way/Route tools, via `_infra`
## below -- a real `InfrastructureWorkspace` instance, unmodified in what it
## does, appended as a nested `VBoxContainer` after this file's own six
## categories. `_build_tools()` draws ONE combined TOOLS block (Settlement ·
## Territory · Way · Route) rather than two stacked ones; `_infra`'s own
## `_build_tools()` (called from its own `setup()`, `_nested = true`) skips
## drawing its half of that row but still registers the Way/Route click/drag/
## escape handlers, since those don't care which file drew the button. See
## `InfrastructureWorkspace`'s own class doc for the mechanism, and
## `DCC_SHELL_SPEC.md`'s correction notice for the disclosure.

## The engine's six `SettlementKind` tiers, highest first -- the same order
## and vocabulary `journey_bridge::settlement_kind_key` emits and
## `civ_tools_bridge::kind_from_str` accepts. `metropolis` was added
## 2026-08-20 with the port of `_civSelectMetropolises`.
const KIND_ORDER := ["metropolis", "capital", "city", "town", "village", "hamlet"]
## Plural display word per `KIND_ORDER` key, used when a settlement-kind count is not 1 in the tally sentence.
const KIND_PLURAL := {
	"metropolis": "metropolises",
	"capital": "capitals", "city": "cities", "town": "towns",
	"village": "villages", "hamlet": "hamlets",
}

## Which of our two tools (if either) is armed -- tracked locally for the
## same reason `infrastructure_workspace.gd`'s own `_active_infra_tool` is:
## `app.tool_armed` fires with the new id already written into `app.armed_
## tool`, so there is no other way to learn what is being armed away FROM.
var _active_civ_tool := ""

## -- Conflict tool (`STORY_PLANNING_SCOPE.md` SP-4). The draft lives here and
## nowhere else: unlike Way/Route there is no engine routing to run on it, so
## the click chain is the whole draft and `conflict_add` receives it at commit.
var _conflict_points := PackedVector2Array()
## The world (`EngineBridge.world_epoch`) those points were clicked on.
var _conflict_epoch := 0
## The Conflict tool's kind (`front`, `arrow`, `siege`, `battle`; labels in `CONFLICT_KIND_LABELS`); set by `_set_conflict_kind`, sent as `kind` to `conflict_add` at commit. Siege and battle are single-point markers.
var _conflict_kind := "front"
## The Military ▸ Conflicts list's own section, refilled by `refresh_conflicts`
## without rebuilding the rest of Military (whose manpower pass is not free).
var _conflicts_section: Control = null

## -- Settlement tool state (§4.5.3's own options row). Persists across
## re-arms/rebuilds of the tool options bar so the row always reflects the
## shell's last choice, the same reasoning `cartography_workspace.gd`'s own
## `_icon_*` state vars follow. --
var _settlement_kind := "town"
## The faction id a dropped settlement is assigned, set from the faction choice; passed to `bridge.civ_drop_settlement`. Default 1; no source found at this declaration.
var _settlement_faction := 1
## Cleared back to "" after every successful placement (`_settlement_click`)
## -- a name left in this field would otherwise get stamped onto every
## settlement dropped afterward, verbatim (`manual_settlement_name` only
## generates one when the given name is blank).
var _settlement_name := ""
## The "Snap to water" toggle's state, passed to `bridge.civ_drop_settlement`; default off.
var _settlement_snap_water := false

## -- Territory tool state. `_territory_radius`'s default is the reference's
## own `_civTerRadius` initial value (`TERRITORY_BRUSH_RADIUS`, `tools.rs`
## line 102), not an arbitrary number. --
var _territory_faction := 1
## Territory brush radius in cells (slider 1-20); default 5.0 is the reference's `_civTerRadius` initial value per the block above. Drives the brush cursor.
var _territory_radius := 5.0
## MS-1 S4.4: the field a class swap carries (`Workspace.export_tool_state()`): the territory brush radius.
func tool_state_keys() -> Array:
	return ["_territory_radius"]
## True when the Territory brush removes cells rather than adds; set by `_arm_ring_territory` and the options row's Mode choice.
var _territory_subtract := false
## Territory lasso's ring, grid coords. Faction and Add/Subtract are the
## brush's own two vars above -- one choice, shared by both input methods.
var _lasso_points := PackedVector2Array()

## -- Timeline state (`TIMELINE_SCOPE.md` milestone 6). See the Timeline
## category's own header comment, below `_build_culture()`, for why this is a
## `DccWidgets.category()` here rather than a new `right_dock.gd` CTX_*
## context. --
##
## v3 split what used to be one Timeline category in two -- Politics (the
## recorded years, the scrubber, playback and the existence filters) and
## Simulation (the collapse/recovery model that writes into those years).
## Ruling L (`design/owner-references-2026-09-12/left_rail_tree_resorted.md`
## L236-247) puts them back in one category, **Timeline**, so this state backs
## one body again: `_tl_body` holds the years and, as a closed `Simulate
## collapse / recovery` expander, the model every `_tl_sim_*` field below
## feeds. `_rebuild_timeline()` refills all of it from one place -- a simulation
## run has to re-draw the year list it just appended to, and the year list has
## to re-draw the result note.
var _tl_body: VBoxContainer
var _tl_add_year := 100                 ## Reference default (`#civTlYear` value="100").
## True while Timeline Animate playback is running; drives the Animate/Stop caption and is cleared when the world changes.
var _tl_playing := false
## The Timer that steps Timeline playback; stopped on a world change and paused by the context-surface hooks (`_tl_paused_by_context`).
var _tl_play_timer: Timer
## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §9.4): true only while `app.gd`'s
## `pause_for_context_surface()`/`resume_from_context_surface()` are the
## reason `_tl_play_timer.paused` is set -- so a resume never un-pauses a
## timer this workspace stopped for its own reasons (there are none today,
## but the guard costs nothing and means the two pause sources can never
## fight).
var _tl_paused_by_context := false
var _tl_sim_mode := "collapse"          ## "collapse" | "recovery"
var _tl_sim_character := "mixed"        ## "mixed" | "trade" | "disease" | "conflict"
var _tl_sim_severity := 0.5             ## fraction [0,1] -- reference slider/100
var _tl_sim_rate := 0.01                ## fraction/yr -- reference slider(tenths-%)/1000
## Simulation "Start year" (number field -9999..9999), sent as `start_year`, and F11's END year (owner finding
## 2026-11-21: a field named Duration read as an end year turned 4200 + 4700 into 8900), sent as `end_year`, are
## **the world's own timeline start and end** (Ruling HF): typing one saves it per world and moves the strip's
## track (`app.tl_override_set`); until then they show the vault's lowest/highest year, else the reference's 0 and 100
## (`#civSimStartYear` v2.11 line 1944, and its 100-year duration). `app.tl_sim_span()` answers.
## Simulation "Step years" (1..1000000), sent as `step_years`. Default 10 is the reference's `#civSimStepYears` `value` (v2.11 line 1947).
var _tl_sim_step_years := 10
## The Timeline "Exist only" filter; `_tl_push_marks` hands the overlay the year's tids while it is on.
var _tl_filter_exist_only := false
## The Timeline "Ghost removed" toggle: also pass the entries removed at the cursor year (`civ_year_diff_removed`) to the map as ghost marks.
var _tl_filter_ghost := false
## The Timeline "Highlight new" toggle: pass the entries added at the cursor year (`civ_year_diff`) to the map as highlight marks.
var _tl_filter_highlight := false
## The note text of the last simulation run, shown under the Simulate group when non-empty; cleared on a world change.
var _tl_sim_out := ""

## The former INFRA domain, nested into this dock -- see this file's own
## class doc and `InfrastructureWorkspace`'s own class doc for the mechanism.
var _infra: InfrastructureWorkspace

## -- Selection, context menu and Delete key (`PARITY_AUDIT.md` §5 items 2,
## 3, 4). The reference keeps one `_civSelectedPlace`; this is the same
## thing as an index into `get_settlements()`, which is the identity every
## `#[func]` in this area keys on. `-1` for nothing selected. --
var _selected_index := -1
## The map context row being run (`_run_ctx`). The menu itself moved to
## `shell/context_broker.gd` with CM-1.
var _ctx_gx := 0.0
## Grid y of the map context row being run, set by `_run_ctx` and read by the legacy menu-id dispatch.
var _ctx_gy := 0.0
## Settlement index under the context point, or `-1` for none; menu ids 0, 1, 2 and 5 assume `>= 0`.
var _ctx_hit := -1
## `civPopEstimateOut` ("Land sustains ≈ N") and the Settlements roster
## body, both refreshed after any place/roster edit.
var _settlements_body: Control
## The other data-backed categories' own bodies, held for the same
## reason and cleared/refilled by the same `_rebuild_readouts()`. Culture
## joined them on 2026-09-01: its seven rows exist without a world (they are
## `CIV_CULTURES`, compile-time constants) but their faction, settlement and
## population counts do not, so the category has to refill like the rest.
## `_tl_body` (Timeline) is declared with the rest of the timeline state
## above, because it also carries playback and simulation state to reset.
##
## `_politics_body` became `_factions_body` + `_territories_body` on
## 2026-08-24 with v3, which splits the old Politics category in two -- who
## the polities *are*, and what ground they hold. Politics became the
## time-varying half (v3: "political change over time"), which Ruling L
## renames Timeline.
##
## `_populate_body` is Ruling L's Populate section (L147-148): the live copy
## `_fill_settlements` used to build under the roster, and since Ruling L the
## only one (`_build_civilizations`). `_economy_faction_body` is Economy ▸ By
## faction (L232), a body of its own because the Trade flows section between
## it and `_economy_body` is built once and this refill must never clear it.
var _population_body: Control
## Ruling L's Populate section body; cleared and refilled by `rebuild_readouts()`, null-guarded.
var _populate_body: Control
## The Economy category body; refilled lazily through `DccWidgets.fill_when_visible(..., _refill_economy)` because the aggregate is costly.
var _economy_body: Control
## The Economy ▸ By faction body; cleared and refilled by `rebuild_readouts()`.
var _economy_faction_body: Control
## The Culture category body; cleared and refilled with `_fill_culture`.
var _culture_body: Control
## The Religion category body; cleared and refilled with `_fill_religion`.
var _religion_body: Control
## The Factions half of the former Politics body; cleared and refilled by `rebuild_readouts()`.
var _factions_body: Control
## The Territories half of the former Politics body; cleared and refilled by `rebuild_readouts()`; hosts `_influence_body`.
var _territories_body: Control
## `RELIGION_DIFFUSION_SCOPE.md` §3 milestone 1's Religion category state.
##
## `_religion_status` is the **last `civ_belief_run` return, verbatim**, and
## it is held rather than recomputed because it is the only place three
## otherwise identical-looking states are distinguishable: "no binding"
## (`{}`), "nothing to spread" (`any_faith` false, with the engine's own
## `reason`), and a real run. `{}` and `{"any_faith": false}` are NOT the same
## answer and must never collapse into one blank panel -- `civ_belief_run`'s
## own doc comment in `lib.rs` is written around that distinction.
##
## Empty until this session runs one. That is honest: nothing about the
## belief layer is persisted (`CivData::belief`), so a fresh boot over a
## loaded save genuinely has no run to report.
var _religion_status: Dictionary = {}
## The roster's **culture** column as it stood when `_religion_status` was
## taken, and the reason this field exists at all.
##
## `CivData::belief_current`'s staleness guard is deliberately partial: it
## covers every argument of `belief_seed(faction_of, faction_religion)` and
## **not** culture, which feeds `compat` on every diffusion *step* rather than
## on the seed. Its own doc comment says so and records why widening the key
## would be wrong (it would re-seed, discarding diffused adherence, on an edit
## that arguably should only change the next run).
##
## So the engine cannot report this staleness and the shell must, or the
## panel implies a currency the guard does not provide. Snapshotting the
## column here is derived from `belief_step(states, net, culture_of, rate)`'s
## own signature -- the one argument the engine's key does not cover -- not
## from the input that happened to come to mind.
var _religion_culture_key := PackedStringArray()
## Reference default (`#civTlYear` value="100") halved. `BELIEF_STEP_RATE`'s
## own doc records the measured takeover time as **17-25 years where
## conversion happens at all**, so fifty years is comfortably past the far end
## of that range and still one human lifetime rather than an epoch.
var _religion_years := 50
## `design/proposed-2026-09-05/Religion.dc.html`'s three-way segment, and the
## sort state its table header carries. Both are shell-side view state and
## neither is written to the engine: switching a segment or a sort column
## re-fills this category's body from `bridge.settlements()` and does nothing
## else.
##
## `"share"` is the artboard's own default -- it draws the caret on SHARE and
## the rows in descending share order, which is also `_religion_sorted()`'s
## existing order, so the default view is byte-identical to what shipped
## before the segment existed.
var _religion_view := "adherence"   ## "adherence" | "diffusion" | "divergence"
var _religion_sort := "share"       ## "share" | "faith"
## §6's right-hand count slot on the category header, drawn as a child of the
## header `Button` rather than through `DccWidgets.category()`.
##
## The factory has no parameter for one and its `categories` entry reuses a
## single `title` field as both the button's redraw source and the exact string
## `Workspace.open_category()` matches -- see the LANDMARKS block below, which
## disclosed that and stopped there. A `Label` parented to the button is the
## way past it that needs no edit to a shared factory: `_toggle_category()`
## rewrites `btn.text` and `font_color` and touches no child, so the count
## survives every sibling's toggle instead of being repainted away by it.
var _religion_head_count: Label
## CV-25's and CV-26's category bodies. Both refill on `_rebuild_readouts()` (when their category is on screen: `DccWidgets.fill_when_visible`)
## like the four above: their inputs are the settlement roster, the place
## editor's overrides and the territory raster, and all three move under a
## place edit or a recompute. Both calls are one O(cells) aggregate pass and
## one O(cells) border pass -- the same cost class as `civ_faction_terrain_fits`,
## which the roster window already pays on open, and unlike `_influence_body`
## above they run no Dijkstra.
var _military_body: Control
## MM-8: which reading `_military_body` was last filled from -- the recorded
## year in force at the cursor plus the number of records -- so a cursor step
## refills the category only when that changes (`_on_military_cursor`). The
## aggregate behind it rebuilds the resource passes, which is a click's cost,
## not a frame's.
var _military_reading_key := ""
## The Relations category body; refilled lazily through `fill_when_visible(..., _refill_relations)`.
var _relations_body: Control
## CV-23's on-demand influence readout, inside `_territories_body`. Refilled
## by `_analyse_influence()` only -- never by `_rebuild_readouts()`, which
## would run one Dijkstra per capital on every place rename.
var _influence_body: VBoxContainer
## SG-02's Recompute row. Held as fields because the handler is a coroutine
## that has to find both again after the blocking engine call, and because a
## GDScript lambda captures locals by value at creation time -- a
## `func(): _recompute_civ(b)` closing over its own button would capture null.
var _recompute_btn: Button
## The note Label under the Recompute button; written with the outcome of a recompute.
var _recompute_note: Label
## SG-01's badge: what the engine's own stage graph says about `civ` right
## now, above the button that clears it. Polled on the same 1 s clock
## `app.gd`'s status-slot indicator uses, because the states it reports are
## produced in three other workspaces (a sculpt, a carve, a dropped place).
var _recompute_badge: Label
## The Timer named `CivStalenessPoll` that re-reads the engine's stage graph for `_recompute_badge` on the 1 s clock the block above names.
var _stale_timer: Timer
## The civ-authoring ruling's Populate row (`LARGE_ITEM_RULINGS.md`,
## 2026-08-31). Held as fields for exactly the reason `_recompute_btn` above
## is: `_populate_world` is a coroutine that has to find its own button again
## after the blocking engine call.
var _populate_btn: Button
## The note Label of the Populate row; `_populate_world` writes its outcome here, null/freed-guarded.
var _populate_note: Label
## The "Clear places & routes" button of the Populate row; disabled while there is no world.
var _clear_places_btn: Button
## F24: the Populate section's village-seeding buttons (`_seed_villages`, `_undo_seed_villages`).
var _seed_villages_btn: Button
var _undo_villages_btn: Button
## `PARITY_AUDIT.md` §23 F13's `civ_regional_population` readout -- held so
## `_on_compute_regional_population` can find the label it already built
## instead of rebuilding the section, the same reasoning `_recompute_note`
## documents above.
var _regional_pop_note: Label

## -- CIVIL ▸ Landmarks (`design/landmark-generation/LANDMARK_UI_DESIGN.md`).
## See the `# -- CIVIL ▸ Landmarks` block near the foot of this file for what
## each of these backs; they are declared together here with the rest of the
## dock's category state rather than beside their own code, so the "what does
## this workspace retain" question has one answer. --
var _landmarks_body: Control
## One record per type row, keyed by the ENGINE's own kind key. Holds both the
## nodes (`row`/`under`/`bar`/`line`/`count`/`token`/`slider`/`readout`) and the
## row's model (`cap`/`armed`/`rung`/`retained`/`default_cap`/`funnel`), because
## §2.2's second line is a function of all of them at once and recomputing it
## from a walk of the tree would be reading the display to redraw the display.
var _lm_rows := {}
## family key -> {button, body, title}. The `button` is `DccWidgets.group()`'s
## header, which that factory does not return -- §3.2's counts live on it.
var _lm_groups := {}
## class key ("" for `all`) -> the lit-set chip. §3.1's filter.
var _lm_chips := {}
## The Landmarks class filter currently lit (`""` for all); reset in `_fill_landmarks` and set by the chip handler.
var _lm_filter := ""
var _lm_head_note: Label       ## §4.4's headroom line.
var _lm_crowd_note: Label      ## §4.1's "a regional landmark keeps 34 km clear".
var _lm_crowd_readout: Label   ## The `× 1.00` the slider factory cannot format.
var _lm_crowd_slider: HSlider  ## §5's fit chip writes the dial through this.
## The "Run landmark pass" button; relabelled and disabled while a pass runs, restored after.
var _lm_run_btn: Button
## The note Label under the run button: the no-`landmark_run()` refusal, the engine's error, or the run result.
var _lm_run_note: Label
## The landmark staleness note; `_lm_refresh_stale()` writes "No world yet..." or the stale-stage text from `bridge.stale_stages()`.
var _lm_stale_note: Label
var _lm_stale_timer: Timer    ## `_stale_timer`'s own 1 s poll pattern, this panel's subject.
## §5's funnel, built lazily on the first click and reused: one popover, refilled
## per type, rather than 49 that mostly never open.
var _lm_funnel: PopupPanel
## The Crowding dial's value; read from the engine's `crowding` setting (default 1.0 if absent) and clamped to `LM_CROWDING_MIN..MAX` when a fit chip sets it.
var _lm_crowding := 1.0
## Copy of the engine's `class_radius_km` array, positional in `LM_CLASSES` order; read for the Crowding readout and extended on write as needed.
var _lm_radii: Array = []


## Builds the CIVIL dock once at startup: the nested `InfrastructureWorkspace`, the TOOLS row, the thirteen Ruling L categories and the
## signal wiring (place editor, faction roster, tariff). Everything that needs a world is refilled later by `_rebuild_readouts()`; this must not read engine
## data that only exists after generation, and must not draw a second copy of any section a category already owns.
func _build() -> void:
	_infra = InfrastructureWorkspace.new()
	_infra._nested = true
	## Both flags have to be set before `setup()`, because `setup()` runs
	## `_infra._build()` and `_build()` reads them: `_nested` suppresses the
	## duplicate TOOLS row, `_dock_hosted` suppresses the categories this dock
	## now draws itself (v3): FOUR of `InfrastructureWorkspace`'s old five are
	## redrawn here as Routes & ways / Travel / Trade, through its own
	## `build_*_into()` entry points, and the fifth -- Rivers -- left this dock
	## entirely for WORLD ▸ Hydrology, which draws its one disclosure from the
	## same `InfrastructureWorkspace.rivers_note()`. Setting `_dock_hosted` inside
	## `build_ways_into()` alone was not enough -- that call happens *after*
	## `setup()`, so the old Roads/Rivers/Ports/Trade/Logistics categories
	## still got built once, under the wrong parent, before it ran.
	_infra._dock_hosted = true

	_build_tools()

	## Added and set up *before* the categories, because those categories are
	## what it draws into now. `_infra.setup()` runs its own `_build()`, which
	## draws no categories of its own while `_dock_hosted` (set above) but
	## still registers the Way/Route click, drag and escape handlers
	## `_build_tools()` above already drew buttons for. See
	## `InfrastructureWorkspace`'s own `_dock_hosted` doc.
	add_child(_infra)
	_infra.setup(app, bridge)

	## Ruling L's thirteen CIVIL categories, in the owner's tree order
	## (`design/owner-references-2026-09-12/left_rail_tree_resorted.md`
	## L143-247; `LARGE_ITEM_RULINGS.md` Ruling L). The tree's four
	## `── people & places ──` / `── polities ──` / `── society ──` /
	## `── time ──` markers are not drawn: no DCC canvas draws a divider between
	## CIVIL categories, only the hairline `DccWidgets.category()` already puts
	## under each one.
	##
	## **Religion is #11 and is its own category rather than a section inside
	## Culture.** The two are coupled in the model -- `belief.rs`'s `compat`
	## takes a religion *and* a culture -- and folding it in would have cost
	## nothing structurally. It is separate because Culture is a pure readout
	## of seven compile-time rows and Religion **runs a simulation that
	## mutates engine state**, and a category header that says CULTURE over a
	## button that rewrites every settlement's adherence is the naming lie
	## `GUI_GAP_REGISTER.md` §8.3 spends a section on. No design canvas covers
	## it either way (§57: the religion screens have no artboard), so the
	## owner's 2026-08-25 ruling applies -- derive from the DCC canvases' own
	## vocabulary -- and `DccWidgets.category()` beside its nearest sibling is
	## that vocabulary.
	_build_civilizations()                                                ## 1 Populate
	_build_settlements()                                                  ## 2
	_build_landmarks()                                                    ## 3
	_infra.build_ways_into(
		DccWidgets.category(self, "Routes & ways", categories))           ## 4
	_infra.build_travel_into(
		DccWidgets.category(self, "Travel", categories))                  ## 5
	_build_factions()                                                     ## 6
	_build_territories()                                                  ## 7
	_build_relationships()                                                ## 8
	_build_military()                                                     ## 9
	_build_culture()                                                      ## 10
	_build_religion()                                                     ## 11
	_build_economy()                                                      ## 12 (absorbs Trade)
	_build_timeline()                                                     ## 13 (Politics + Simulation)

	## Ruling L L144: Populate is "the tab's default-open floor" (it was
	## `04-left-dock.md` §6's Landmarks). All thirteen categories above
	## (`_infra`'s two included -- they share this same `categories` array, per
	## its own header comment) now exist, so this is the one place to attach the
	## floor to every one of their headers at once. See `_lm_enforce_floor()`'s
	## own doc comment for the mechanism.
	for cat_entry: Dictionary in categories:
		var cat_btn: Button = cat_entry.get("button")
		if cat_btn != null and is_instance_valid(cat_btn):
			cat_btn.pressed.connect(_lm_enforce_floor)

	## **The rail node lit on entry does not own the category the dock opens on,
	## and that is left standing.** `DccShell._domain_mode` seeds CIVIL from its
	## first `RAIL_NODES` node, `landmarks` (the tree's node order, L24-27, less
	## the unbuilt Settlements node at L23); L144 makes Populate the built-open
	## floor, and `factions` owns Populate. A boot-time `apply_domain_mode()`
	## here closed that gap for a day (2026-09-13) and was removed: it also moved
	## the baseline `app.gd::_on_workspace_changed()` derives `re_entry` from, so
	## a Way draft armed before the first in-CIVIL rail press or category jump
	## kept or lost its Commit/Discard row differently from before Ruling L --
	## the lost-Commit/Discard class `MISTAKES.md` records. Ruling L is a visual
	## reshuffle; behaviour stays HEAD's. Closing the gap is the owner's call
	## (plan C1): reordering `RAIL_NODES` contradicts the tree's node order, and
	## the tree's Settlements node needs a fifth CIVIL mode id.

	## Both windows are owned by `app` (long-lived, opened from four places
	## between them); this workspace is the one that knows how to put the
	## map back in sync afterwards, so it owns the connections rather than
	## either window reaching into `viewport` itself.
	app.place_editor_window.place_changed.connect(_on_civ_edited)
	app.place_editor_window.place_deleted.connect(_on_civ_edited)
	app.place_editor_window.polity_moved.connect(_on_polity_moved)
	app.faction_roster_window.roster_changed.connect(_on_roster_changed)
	app.faction_roster_window.faction_colour_dragged.connect(_on_faction_colour_dragged)
	app.faction_roster_window.tariff_changed.connect(_on_tariff_changed)
	## FH-6: the hub's Faith group has a "Run belief model" button. The run is
	## THIS workspace's (`_religion_status` and the overlay live here), so the
	## hub only asks and the one existing consumer does it.
	app.faction_roster_window.belief_run_requested.connect(_religion_run)

	## `GUI_GAP_REGISTER.md` RF-01. Everything above ran ONCE, at launch, from
	## `app.gd`'s `_register_workspaces` -- before any world exists -- so every
	## category drew its "generate a world first" empty state against an empty
	## engine. Nothing then re-ran it: `app.gd`'s own `generation_finished`
	## handler only writes status-bar text, and the only subscriber this file
	## had was Timeline's (below, now folded into `_on_world_changed`). The
	## result was a dock that stayed permanently empty over a world the map
	## was already drawing -- found live against 40 settlements, 6 factions and
	## a full road network. `_infra` connects its own five categories to the
	## same two signals, in its own `_build()`.
	bridge.generation_finished.connect(func(ok: bool): if ok: _on_world_changed())
	bridge.world_loaded.connect(_on_world_changed)

## FX-08b: the drawn copies of what is begun here and in the nested Infrastructure workspace, after "Center landmasses"
## (`DccApp._on_world_turned`). `_infra` is this one's child and in no list of the app's, so nobody else can tell it. The
## conflict's points are held here alone until it is committed.
func turn_drafts(turn: Callable) -> void:
	_infra.turn_drafts(turn)
	_conflict_points = turn.call(_conflict_points)

## Draws again what is begun with the armed tool. After every change of the world, deferred: the sculpt and colour tools wipe
## the one preview line they all share on the same signals, whether or not it was theirs.
func _draw_begun() -> void:
	if _active_civ_tool == "conflict":
		app.viewport.tool_overlay.set_path_preview(_conflict_points)
	else:
		_infra.draw_begun()

## Whether a conflict is begun and not committed (`DccApp.own_work`): the engine knows nothing of it.
func conflict_begun() -> bool:
	return not _conflict_points.is_empty()

## A fresh generate or a loaded save replaces every settlement, province,
## trade balance and recorded year this dock reads -- and invalidates the
## selection, which is an index into a settlement list that no longer exists.
func _on_world_changed() -> void:
	_selected_index = -1
	## The belief layer does not survive a world replacement: `absorb` builds a
	## fresh `CivData` whose `belief` is empty (that field's own doc comment --
	## "World replacement needs no code"). The shell's memory of the last run
	## has to go with it, or the panel reports a run over settlements that no
	## longer exist, and the culture-staleness warning compares against a
	## roster from a different world.
	_religion_status = {}
	_religion_culture_key = PackedStringArray()
	## Points clicked on another world are places on that one. A run that keeps the user's work keeps them (FX-08b).
	if bridge.world_epoch != _conflict_epoch and not bridge.last_run_kept:
		_conflict_points = PackedVector2Array()
	_conflict_epoch = bridge.world_epoch
	_draw_begun.call_deferred()
	_rebuild_readouts()
	_tl_on_world_changed()
	## Landmarks rebuild here and NOT in `_rebuild_readouts()`: a new world
	## replaces every placed landmark and every funnel, but a place rename does
	## not, and rebuilding on a rename would shut whichever family group the user
	## had open under them.
	_lm_rebuild()

## A place edit or delete moved map data: repaint the pins, refresh the
## selection state that may now point at a different (or no) settlement,
## rebuild the dock's own rosters/readouts, and re-push the RIGHT dock's
## settlement snapshot.
##
## **The right dock's line is the 2026-09-05 fix and it belongs here rather
## than in either window.** `right_dock.gd`'s Settlement context draws a
## snapshot handed to it by `on_settlement_selected(data, index)` at click
## time; `place_editor_window.gd` writes the engine live and emits
## `place_changed` / `place_deleted` correctly. Nothing re-pushed the snapshot,
## so the two surfaces drew the same town differently --
## `_pesibling_probe.gd`, 40 settlements: a rename left the dock on the OLD
## name, a delete left it drawing a town that no longer exists. This handler is
## the only place that owns both connections (see the `connect` calls in
## `_build`, and their own comment for why they are here), so it is where the
## third refresh goes.
##
## **It covers five entry points, not two**, which is the reason it sits in
## this function rather than on the two signals: `place_changed`,
## `place_deleted`, `_on_roster_changed` (a faction removed reverts its
## settlements to Unclaimed -- the dock draws a Faction row), `_recompute_civ`
## and `_after_civ_layer_replaced` (both replace the layer under the dock
## wholesale). Measured in the same edit -- `grep -rn "_on_civ_edited" shell/`
## is two `connect(...)` lines and three direct calls, 2026-09-05.
##
## Last, after the two refreshes above, so one handler leaves the map, this
## dock and the right dock agreeing; and after the engine call by construction,
## since every entry point above is a listener or a post-call tail.
func _on_civ_edited() -> void:
	if _selected_index >= bridge.settlements().size():
		_selected_index = -1
	_refresh_civ_data()
	_rebuild_readouts()
	app.right_dock_ctrl.refresh_settlement()
	## Its faction chips carry the roster's names and colours, and it may stand open beside the hub.
	if app.label_manager_window != null and app.label_manager_window.visible:
		app.label_manager_window.refresh()

## A tick of the hub's colour picker: the three surfaces that draw a faction colour on the map (claim wash, pins, the
## Political-control field), and no more, so a drag stays smooth. `_on_roster_changed` runs once when the picker closes.
func _on_faction_colour_dragged() -> void:
	app.viewport.territory_view.texture = bridge.territory_texture()
	app.viewport.refresh_faction_colors()
	if app.viewport.debug_view() == "control":
		app.viewport.set_debug_layer("control")

## `faction_roster_window.roster_changed` handler: a roster edit (added or removed faction, currency or identity-colour edit) repaints the
## territory and its border lines, re-asks the Political-control field if it is the debug view, and refills the trade-flow labels. Render-time only: it re-reads faction
## colours from the engine and never writes one back; a rate or colour change must never re-run a trade match (that is `_on_tariff_changed`).
func _on_roster_changed() -> void:
	## Removing a faction reverts its settlements AND its territory cells to
	## Unclaimed, so the territory raster and the border lines are stale too --
	## the write `_commit_territory` uses, without `refresh()`'s camera reset.
	app.viewport.refresh_territory()
	## The Political-control analysis field draws in the same swatches
	## (`GUI_GAP_REGISTER.md` CV-21), so an identity-colour edit leaves it
	## stale too. Re-asking for whatever view is up is free for every other
	## one, and this signal fires at the rate a roster is edited.
	if app.viewport.debug_view() == "control":
		app.viewport.set_debug_layer("control")
	## A currency edit (Ruling AU) re-labels the held trade match: Trade flows
	## shows each value in the importer's currency. A redraw of what
	## `TradeStore` holds, never a re-match -- a rate changes no flow.
	_infra.refill_flows()
	_on_civ_edited()

## FH-5 (`FACTION_HUB_DESIGN.md` §5.2): the Place editor's Polity picker moved
## claim-grid cells (`place_editor_window.gd::_do_polity_move`, emitted after
## `civ_polity_reassign`). The same refresh a Territory-tool commit makes
## (`_commit_territory`: `refresh_territory()`, not `ViewportHost.refresh()`
## and its camera reset), the Political-control field `_on_roster_changed`
## re-asks for, the Factions hub when it is open (its claims, provinces and
## settlement lists all moved), then `_on_civ_edited` for the pins, this dock and
## the right dock -- one handler, so every surface agrees after the move.
func _on_polity_moved() -> void:
	app.viewport.refresh_territory()
	if app.viewport.debug_view() == "control":
		app.viewport.set_debug_layer("control")
	if app.faction_roster_window.visible:
		app.faction_roster_window.refresh_after_edit()
	app._on_roster_edited()   ## the Context panel's faction page: a promoted sphere adds a faction, its undo removes one
	_on_civ_edited()

## A tariff edit (Ruling AE, `faction_roster_window.gd::_set_tariff`) changes
## real matched volume, unlike the currency/colour edits `_on_roster_changed`
## above re-labels -- so this re-runs the match rather than just redrawing it,
## and only when one is already held: `TradeStore.refresh` costs a real match
## over every settlement pair, and a tariff typed before anyone has pressed
## "Match trade flows" has nothing yet to refresh.
func _on_tariff_changed() -> void:
	if TradeStore.is_matched():
		TradeStore.refresh(bridge)
		_infra.refill_flows()

## Rebuilds every category whose content depends on world data, scoped the way
## `_rebuild_timeline` already scopes its own -- one held body node per
## category, cleared and refilled, so the accordion around them (`categories`,
## which holds these same body nodes) is untouched and whichever L2 the user
## has open stays open.
##
## Called from two places, and it took a live 40-settlement world to notice
## only one of them existed: a place/roster edit (`_on_civ_edited`, always
## did) and a fresh generate or loaded save (`_on_world_changed`, RF-01 --
## never did). The old scoping comment here claimed Population and Economy
## "read nothing this touches", which was wrong on both counts: Population
## sums `get_settlements()`, and a Recompute (SG-02, which routes through
## `_on_civ_edited` too) rewrites the trade balances Economy reads and the
## provinces Factions and Territories read.
##
## Cheap on purpose for the Populate / Settlements / Population / Culture /
## Religion / Factions / Territories fills (the O(grid) Economy, Military and
## Relationships ones wait for their category to open -- see the calls below),
## and checked rather than assumed: every call those make is a pure read of already-computed state -- `get_settlements`/
## `get_provinces`/`get_trade_balances`/`get_factions` copy stored `Vec`s of a
## few dozen entries, and the one O(grid) call in the set
## (`civ_agrarian_regional_total`) is a single linear pass over the stored
## `civ.dens`/`ws.field` that recomputes neither. This is a *presentation*
## rebuild, not the civ *recompute* the staleness work deliberately refused to
## cascade after every stroke -- that one is seconds per press and stays
## behind its own button.
func _rebuild_readouts() -> void:
	## Ruling L's Populate section. Its two buttons enable over a world, so it
	## refills on exactly the triggers the Settlements roster it used to sit
	## under does.
	if _populate_body != null and is_instance_valid(_populate_body):
		_clear_body(_populate_body)
		_build_settlement_gaps(_populate_body)
	if _settlements_body != null and is_instance_valid(_settlements_body):
		_clear_body(_settlements_body)
		_fill_settlements(_settlements_body)
	if _population_body != null and is_instance_valid(_population_body):
		_clear_body(_population_body)
		_fill_population(_population_body)
	## Economy, Military and Relationships each make an O(grid) Rust call
	## (`civ_faction_economy`, `civ_military_summary_at`, `civ_faction_relations`:
	## ~230 ms apiece at 2048 wide, ~950 ms at 4096), so they refill when their
	## category is on screen, not on every generate -- see
	## `DccWidgets.fill_when_visible`. Same content, same data, drawn the moment
	## the category opens.
	if _economy_body != null and is_instance_valid(_economy_body):
		DccWidgets.fill_when_visible(_economy_body, _refill_economy)
	if _culture_body != null and is_instance_valid(_culture_body):
		_clear_body(_culture_body)
		_fill_culture(_culture_body)
	## Religion refills here for the same reason Culture does, and for one
	## more: `_on_roster_changed` routes through this function, and a religion
	## or culture edit in the roster window is exactly what makes the standing
	## layer stale. The refill is a pure read -- it never calls
	## `civ_belief_run`, so drawing the panel cannot re-seed and discard a run.
	if _religion_body != null and is_instance_valid(_religion_body):
		_clear_body(_religion_body)
		_fill_religion(_religion_body)
	if _factions_body != null and is_instance_valid(_factions_body):
		_clear_body(_factions_body)
		_fill_factions(_factions_body)
	if _territories_body != null and is_instance_valid(_territories_body):
		_clear_body(_territories_body)
		_fill_territories(_territories_body)
	if _military_body != null and is_instance_valid(_military_body):
		DccWidgets.fill_when_visible(_military_body, _refill_military)
	if _relations_body != null and is_instance_valid(_relations_body):
		DccWidgets.fill_when_visible(_relations_body, _refill_relations)

## The three self-contained refills `_rebuild_readouts` hands to
## `DccWidgets.fill_when_visible`: each clears its own body (and Economy's
## sibling By-faction body) and fills it from the engine as it stands when the
## refill runs, never from a value captured when it was scheduled.
func _refill_economy() -> void:
	if _economy_body == null or not is_instance_valid(_economy_body):
		return
	_clear_body(_economy_body)
	if _economy_faction_body != null and is_instance_valid(_economy_faction_body):
		_clear_body(_economy_faction_body)
	_fill_economy(_economy_body, _economy_faction_body)

## `fill_when_visible` callback for the Military category: tears the body down and redraws it. No-op while the body is freed or null.
func _refill_military() -> void:
	if _military_body == null or not is_instance_valid(_military_body):
		return
	_clear_body(_military_body)
	_fill_military(_military_body)

## `fill_when_visible` callback for the Relationships category: tears the body down and redraws it. No-op while the body is freed or null.
func _refill_relations() -> void:
	if _relations_body == null or not is_instance_valid(_relations_body):
		return
	_clear_body(_relations_body)
	_fill_relationships(_relations_body)

## `remove_child` before `queue_free` on purpose: `queue_free` defers to the
## end of the frame, so a child left parented is still in `get_children()`
## while the refill runs and would draw twice for one frame. Same teardown
## `_rebuild_timeline` performs inline, factored out here because four
## categories now need it.
static func _clear_body(node: Control) -> void:
	for c in node.get_children():
		node.remove_child(c)
		c.queue_free()

## Ruling L lifts three expanders to category level -- Sea lanes (L178), By
## faction (L232), Simulate collapse / recovery (L241) -- where a bare
## `DccWidgets.group()` draws flush against the dock edge while every `§`
## section beside it sits 14 px in. This gives such an expander a section's
## geometry: its heading at `DccWidgets.section()`'s own 14, and its rows at
## that same 14 rather than the 10 further in that a group nested inside a
## section takes -- what `§ By faction` drew before L232 made it an expander,
## so `› Territory, food and resources` inside it keeps its place, and the one
## content wider than the dock (the simulator form, 290 at 800x1280) is not
## pushed 10 more. Presentation only: the same `group()` node in the same body,
## with the same refresh owner. Public because `_infra` builds one of the three
## (`_build_sea_lanes`).
static func category_expander(parent: Control, title: String, open: bool = true) -> VBoxContainer:
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	parent.add_child(pad)
	var col := VBoxContainer.new()
	pad.add_child(col)
	var body := DccWidgets.group(col, title, open)
	(body.get_parent() as MarginContainer).add_theme_constant_override("margin_left", 0)
	return body

# -- Selection, right-click menu, Delete key ---------------------------------

## `app.gd`'s `_wire_selection` forwards every map selection here (this
## workspace is in `_workspaces`). The reference's `_civSelectedPlace` is
## what Delete and the place editor both act on; this is that.
func on_settlement_selected(_data: Variant, index: int) -> void:
	_selected_index = index

## `Edit > Deselect` (§2.2), the sibling of `on_delete_key` above and reached
## the same way: `DccApp.clear_selection()` walks the workspaces and calls
## whichever ones answer.
##
## Domain-guarded exactly as `on_delete_key` is -- deselecting a settlement
## while the user is in Cartography would clear a selection they cannot see,
## and the register's own rule is that a command acts on what is in front of
## the person issuing it.
##
## Returns whether there was anything to clear, so the caller can tell "there
## was no selection" from "it happened".
func on_deselect() -> bool:
	if app.active_domain() != "civilization":
		return false
	if _selected_index < 0:
		return false
	_selected_index = -1
	return true

## MS-5 (`MOBILE_SHELL_PROPOSAL.md` section 2.1, the tool strip): the armed tool's own draft verbs for the phone's
## tool strip (`tool_strip.gd`); the same contract as `world_workspace.gd::draft_verbs`. Returns `{}` for a tool
## that drafts nothing here. Way and Route live in `InfrastructureWorkspace` (`_infra`), whose Commit / Discard
## buttons run `_commit_way` / `_discard_way` and `_commit_route` / `_discard_route`; Conflict, Territory and the
## lasso are this file's own. Every callable is the function the tool's own Commit / Discard button already calls.
## `can` is always true and `count` is -1 ("not known"): none of these tools has a bound count of its draft (the
## card's own Territory row says the same: a commit of nothing is the documented no-op both engine calls have), and
## a disabled Commit on a guess would be a fake value. Read-only.
func draft_verbs(tool_id: String) -> Dictionary:
	match tool_id:
		"way":
			return {"commit": _infra._commit_way, "discard": _infra._discard_way, "can": true, "count": -1}
		"route":
			return {"commit": _infra._commit_route, "discard": _infra._discard_route, "can": true, "count": -1}
		"conflict":
			return {"commit": _commit_conflict, "discard": _discard_conflict, "can": true, "count": -1}
		"territory":
			return {"commit": _commit_territory, "discard": _discard_territory, "can": true, "count": -1}
		"territory_lasso":
			return {"commit": _lasso_commit, "discard": _lasso_discard, "can": true, "count": -1}
	return {}

## `_civCtxShow` (reference 25857) and the `contextmenu` handler that builds
## its item list (25888). Five of the reference's six operations; the sixth
## ("Drop POI here") is absent because POI was not a ported concept (since Ruling EW item 4, 2026-11-14, the CARTO Point of interest tool places user POIs; this CIVIL row stays absent)
## (`GUI_GAP_REGISTER.md` CV-01, `civ_tools_bridge.rs`'s own module doc) --
## omitted rather than shown disabled, matching how this file's own
## `_build_tools()` already treats the POI tool.
##
## **CM-1 (`MAP_CONTEXT_SCOPE.md` §9.1): this was `on_map_right_clicked`, and it
## built and popped its own `PopupMenu`.** It is now this workspace's
## `context_actions` provider: it returns CX-01's five rows and
## `shell/context_broker.gd` presents them -- CM-2 (`a5e44b3`) replaced the
## `PopupMenu` on desktop and tablet with `shell/context_card.gd`'s sectioned
## card; the phone keeps a `PopupMenu` re-presented as CM-5's peek/half sheet
## (`shell/phone_menu.gd::peek_card()`), not this file's old one. The rows'
## text, order and enabled state are unchanged from before CM-2, and each row
## runs the same `_on_ctx_id` arm it always did (`_run_ctx`), which is the
## milestone's regression test (`_ctxbroker_probe.gd`). The contract is in the
## broker's header.
##
## The reference gates its menu on "a civ-capable tab is open"; the
## equivalent gate here is this workspace being the active domain -- the
## broker asks every provider, so it is checked here, as it always was. A
## settlement right-clicked in CARTO reaches these verbs through that
## workspace's one "…in CIVIL" row (Ruling AX F4), not inline.
##
## The settlement is `req.hits`' first `"settlement"` entry, which
## `map_overlay.gd::hits_at()` guarantees is `_hit_test_settlement`'s own
## answer -- the one hit the old signal carried.
func context_actions(req: Dictionary) -> Array:
	if String(req.get("domain", "")) != "civilization":
		return []
	if not bridge.has_world:
		return []
	var gx: float = req["gx"]
	var gy: float = req["gy"]
	var hit := -1
	var landmark_hit := -1
	var way_hit: Dictionary = {}
	for h in req.get("hits", []):
		if h["kind"] == "settlement" and hit < 0:
			hit = int(h["id"])
		elif h["kind"] == "landmark" and landmark_hit < 0:
			landmark_hit = int(h["id"])
		elif h["kind"] == "way" and way_hit.is_empty():
			way_hit = h
	var rows: Array = []
	if hit >= 0:
		var s: Dictionary = bridge.settlements()[hit]
		var nm := String(s.get("name", "(unnamed)"))
		## The phone sheet's title -- `"Place"` for an unnamed one, as before.
		var head := String(s.get("name", "Place"))
		rows.append({"id": "civ.edit", "label": "Edit %s" % nm, "section": "object",
			"enabled": true, "header": head, "callable": _run_ctx.bind(0, hit, gx, gy)})
		rows.append({"id": "civ.move_viewer", "label": "Move viewer to %s" % nm, "section": "object",
			"enabled": true, "header": head, "callable": _run_ctx.bind(1, hit, gx, gy)})
		## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §4.3 CIVIL row 2): the reference
		## has no city-layout screen, so this is new-port surface, not a ported
		## verb -- `app.open_city_viewer` is the same call the left dock's own
		## settlement row already makes.
		## SM-4 (`STORY_MENUS_PROPOSAL.md` §4, A4): renamed from "Open city
		## layout for X…" to the proposal's "Open in city viewer…" -- the
		## window it opens is the City Viewer. Same id and call. `chip` is its
		## place on the phone peek sheet (see `STORY_CHIP_NOTE`).
		rows.append({"id": "civ.open_city_layout", "label": "Open in city viewer…", "section": "object",
			"enabled": true, "header": head, "callable": _run_ctx.bind(5, hit, gx, gy),
			"chip": STORY_CHIP_CITY, "chip_label": "City viewer"})
		## IA-5 (2.17): a city-state seat's "Make this sphere a faction", the right dock's own action
		## (`RightDock._settlement_sphere_rows`) presented again: the same `DccApp.promote_sphere` call, the same gate.
		var sph: Dictionary = bridge.civ_settlement_sphere(hit)
		if String(sph.get("role", "")) == "seat":
			rows.append({"id": "civ.promote_sphere", "label": "Make this sphere a faction", "section": "object",
				"enabled": true, "header": head, "callable": func() -> void: app.promote_sphere(hit)})
		rows.append({"id": "civ.delete", "label": "Delete %s" % nm, "section": "object",
			"enabled": true, "danger": true, "header": head, "callable": _run_ctx.bind(2, hit, gx, gy),
			"tap": "Delete"})
		## CM-2 residual (§4.3 CIVIL Info row): "Open vault note / Attach vault
		## note… (for a vault-kind hit)". `open_vault()`'s own doc says
		## `entity_id` is the entity's **tid**, not its index into
		## `bridge.settlements()` -- `place_editor_window.gd`'s own
		## `app.open_vault("settlement", tid, name)` is the precedent this
		## follows. The label switches on whether a link already exists, the
		## same `vault_entity_summary()`/`link_count` reading `_knowledge_row()`
		## (this file's dock row for continents etc.) already does -- one row,
		## since `vault_window.gd::open_for()` handles both the "open the
		## existing note" and "nothing linked yet, attach one" cases itself.
		## PC-4 follow-up: the holder's culture as a subject of its own. Only when the place has a holder
		## whose culture the engine lists (`culture_index()` is -1 otherwise: unowned land gets no row,
		## never a "Common" one). Runs the one selection path, so Inspect, history and the assistant follow.
		var holder_culture := ""
		for fr in bridge.get_factions():
			if int((fr as Dictionary).get("id", -1)) == int(s.get("faction", 0)):
				holder_culture = String((fr as Dictionary).get("culture", ""))
				break
		var cul_idx: int = app.culture_index(holder_culture) if int(s.get("faction", 0)) > 0 else -1
		if cul_idx >= 0:
			var cul_name := String((bridge.get_cultures()[cul_idx] as Dictionary).get("name", holder_culture))
			## IA-5 (P-8): an Object row, not Info -- it selects a subject, as the other Object rows act on one.
			rows.append({"id": "civ.select_culture", "label": "Select culture: %s" % cul_name, "section": "object",
				"enabled": true, "header": head,
				"callable": func() -> void: app.select("culture", cul_idx)})
		## Ruling FJ: no note row here. The card's one `note.open` row (`ContextNote.card_rows`, from `ContextBroker.note_rows`)
		## is every domain's, and carries the `Note` tap and the peek chip this provider's `civ.vault_note` used to.
	## §4.3's Landmark row (**P**, `MAP_CONTEXT_SCOPE.md` §9.2 row 1): the hit
	## itself is already `map_overlay.gd::hits_at`'s own "landmark" kind (CM-1
	## put it there for the hover/select pair, and a multi-hit hit list makes
	## no distinction between a hover pick and this one) -- so CM-7 only adds
	## the card row, no new pick. "Why here?" is the placement funnel
	## (`landmark_funnels()`, already **B**); this reads it into the status
	## line rather than opening a second floating popover, the same choice
	## CX-01's own "Info here" row already made for the same reason.
	if landmark_hit >= 0:
		var lms := bridge.landmarks()
		if landmark_hit < lms.size():
			var lm: Dictionary = lms[landmark_hit]
			var lname := String(lm.get("kind", "landmark")).capitalize()
			rows.append({"id": "civ.landmark_inspect", "label": "Inspect %s" % lname, "section": "object",
				"enabled": true, "callable": _inspect_landmark.bind(lm)})
			rows.append({"id": "civ.landmark_why", "label": "Why here?", "section": "object",
				"enabled": true, "callable": _landmark_why_here.bind(lm)})
	## §4.3's Route row (**P**, `MAP_CONTEXT_SCOPE.md` §9.2 row 2): point-to-
	## polyline distance over `route_get(i).points`, in GDScript -- routes are
	## few, so a linear scan every open is cheap. Not carried in `map_overlay.
	## gd`'s `hits[]` (that file is another lane's; see this pass's own report
	## for the exact addition it would need), so this pick runs locally over
	## `req.gx`/`req.gy` instead, the same way WORLD's eyedropper row already
	## does its own cell read without a `hits[]` entry.
	var route_hit := _route_hit(gx, gy)
	if route_hit >= 0:
		var r := bridge.route_get(route_hit)
		## `route_get` always carries a `name` key -- blank until
		## `route_set_name` is called (`infrastructure_workspace.gd`'s own
		## `_manual_route_row` placeholder text) -- so `.get()`'s own default
		## never fires; the blank has to be caught explicitly, the same
		## "Route N" fallback that dock row already shows.
		var rname := RouteName.display(r, route_hit)
		rows.append({"id": "civ.route_open_planner", "label": "Open “%s” in Journey Planner" % rname,
			"section": "object", "enabled": true,
			"callable": func() -> void: app.open_journey_planner_with_route(route_hit)})
		## Edit-from-context: Rename through `route_set_name` (the planner's and the dock's own setter); a
		## way has no name setter at all, so only a route gets this row.
		rows.append({"id": "civ.route_rename", "label": "Rename “%s”…" % rname, "section": "object",
			"enabled": true, "tap": "Rename", "callable": func() -> void:
				GlobalTools.rename_prompt(app, "Rename route", rname, func(t: String) -> void:
					if bridge.route_set_name(route_hit, t):
						app.viewport.refresh_annotations()
						_infra._refresh_manual_routes()
						app.set_status("hint", "Route renamed to %s" % t, "text_ghost")
					else:
						app.set_status("hint", "Rename refused.", "accent"))})
		rows.append({"id": "civ.route_delete", "label": "Delete “%s”" % rname, "section": "object",
			"enabled": true, "danger": true, "callable": _delete_route_ctx.bind(route_hit)})
	## §4.3's Way row (**P** + **E**, `MAP_CONTEXT_SCOPE.md` §9.2 row 4; Ruling
	## BA): the way is a `hits[]` entry (`context_broker.gd::engine_picks`, over
	## `WorldGen::way_pick_all`), so Select ▸ lists it and a Select pick narrows
	## the card to it. Re-read by `(store, index)` rather than trusted from the
	## hit, so the row names the way as it is now.
	##
	## **A settlement pin takes precedence.** Every generated road ends on a
	## settlement's own cell, so a right-click on any town also lands within
	## the way pick's 6 px of one or more roads: measured by
	## `_ctxcard_probe.gd` leg A and `_ctxbroker_probe.gd` leg A, whose
	## settlements both carried a road's Inspect/Delete pair before this gate.
	## A danger row for a road beside the town's own Delete is a misclick
	## waiting to happen, so with a settlement under the pointer the way is
	## left to Select ▸ -- it is still in `hits[]`, and picking it there
	## narrows the request to the way alone, which shows these rows.
	if not way_hit.is_empty() and hit < 0:
		var wstore := String(way_hit.get("store", ""))
		var widx := int(way_hit.get("index", -1))
		var w := bridge.way_get(wstore, widx)
		if not w.is_empty():
			var wtitle := way_title(w)
			var generated := wstore != "manual"
			rows.append({"id": "civ.way_inspect", "label": "Inspect %s" % wtitle, "section": "object",
				"enabled": true, "callable": _inspect_way.bind(w)})
			## A generated way comes back with the next network rebuild -- said
			## on the row itself, not left for the user to discover.
			var way_row := {"id": "civ.way_delete",
				"label": ("Delete %s — generated; Generate roads brings it back" % wtitle) if generated
					else ("Delete %s" % wtitle),
				"section": "object", "enabled": true, "danger": true,
				"callable": _delete_way_ctx.bind(wstore, widx, wtitle, generated)}
			## Ruling EO chip: a way's delete is already one engine undo step (Ruling BA), so the chip runs it
			## without a confirm, like the card row. **Only when the way is the NEAREST hit**: a finger's pick
			## tolerance (22 px) catches a road beside a landmark or label, and a Delete chip offered next to
			## that element's own Rename and Note would be a misclick waiting to happen (the same reasoning as the
			## settlement-pin precedence above).
			var hits_now: Array = req.get("hits", [])
			if not hits_now.is_empty() and String((hits_now[0] as Dictionary).get("kind", "")) == "way":
				way_row["tap"] = "Delete"
			rows.append(way_row)
	## CM-2 follow-up (`MAP_CONTEXT_SCOPE.md` §4.3 CIVIL "Territory under cell"
	## row; `OUTSTANDING_WORK.md` "CM-2 follow-ups", part 1): who controls the
	## cell, from `sample_cell`'s `controlling_faction` -- the stored claim grid
	## (`CivData::territory`, what the map's own territory wash paints), read for
	## ONE cell. No ownership is recomputed here. The key is OMITTED over ocean
	## and over unclaimed land (and on a world opened without a claim grid), so
	## `has()` is the right test: the key's only present value is a real
	## controlling faction id, never a 0 meaning "nobody".
	##
	## **Offered under a settlement pin too.** Until this pass the rows were built
	## only with no settlement under the pointer (`hit < 0`): the reasoning was
	## that the settlement's own object rows already reach its place editor
	## (which holds the faction field) and a second "object" noun would double
	## the section. That was a judgement, never an owner ruling, and
	## `OUTSTANDING_WORK.md` "CM-2 follow-ups" left it as an open question. The
	## default taken here, until the owner rules otherwise: a settlement sits in
	## some faction's territory, and "Open <faction>…" / "Claim for <faction>"
	## are different verbs from Edit/Delete (they act on the claim, not the
	## place), so they are appended AFTER the settlement's own rows -- the
	## existing rows keep their text and order. The faction named is the one
	## controlling the CLICKED cell (the same `sample_cell` read as everywhere
	## else), not the settlement's own `faction` field: a pin on a border can
	## sit in one faction's cell while belonging to another, and the card
	## reports the cell under the cursor. A judgement; revert by restoring
	## `if hit < 0:` around the block (`_ctxpicks_probe.gd`'s REG leg then
	## fails, by design -- it is the gate's mutation check).
	##
	## **The gate is `has("controlling_faction")` and nothing else.** An ocean
	## cell (key omitted) offers neither row; `_ctxpicks_probe.gd`'s `_faction_
	## rows_match` asserts the rows are drawn exactly when the engine reads a
	## controlling faction, over a settlement, over land and over ocean.
	var cf := bridge.sample_cell(floori(gx), floori(gy))
	if cf.has("controlling_faction"):
		var cf_id := int(cf["controlling_faction"])
		var cf_name := String(cf["controlling_faction_name"])
		## FH-1 (`FACTION_HUB_DESIGN.md` §4): opens the Factions hub on this
		## faction's **Territory** tab -- the user clicked land, so the
		## verdict on land is the relevant first view. The label drops "in
		## roster" because the window is the Factions hub, not a list. Never
		## open without the faction id: a bare `open_faction_roster()` would
		## land on the last-selected faction, not the one under the cursor.
		## MS-5: on a claimed cell with nothing under the finger the Open row leads the sheet (rank -5, ahead of the
		## lead verbs below at -4 to -1), as it did before those verbs were ranked (`_ctxphone_probe` FR leg).
		rows.append(GlobalTools.lead_chip({"id": "civ.faction_open", "label": "Open %s…" % cf_name,
			"section": "object", "enabled": true,
			"callable": func() -> void: app.open_faction_roster(cf_id, "territory")}, -5, req))
		## "Claim for this faction" is the Territory tool armed with this
		## faction pre-picked -- the eyedropper of the scope's own wording --
		## through the same `_territory_faction` state the options bar's
		## faction picker writes, so ring, bar and this row agree.
		rows.append({"id": "civ.faction_claim", "label": "Claim for %s" % cf_name,
			"section": "object", "enabled": true,
			"callable": claim_for_faction.bind(cf_id)})
		## IA-5 (proposal 3.2): the faction's political history, the Inspect section `RightDock.focus_section("history")`
		## scrolls to, reached through the one selection path first so Inspect shows this faction.
		rows.append({"id": "civ.faction_history", "label": "Political history of %s" % cf_name,
			"section": "object", "enabled": true, "callable": func() -> void:
				app.select("faction", cf_id)
				app.open_context_tab("inspect", "history")})
	## MS-5 (`MOBILE_SHELL_PROPOSAL.md` section 2.1): CIVIL's lead verbs on empty ground are Drop settlement, Start way,
	## Start route and Info here (`GlobalTools.lead_chip`, ranks -4 to -1, ahead of the SM-4 story chips (ranks 1 to 4), which Add event and Journey from here still reach through the half-detent list).
	## Over open water (ocean or lake, `sample_cell`'s `water` word; absent when the world has no sample fields, which keeps
	## the row on) the drop is refused by `civ_drop_settlement` unless Snap to water is on, so the row is drawn disabled
	## with that reason instead of offering a drop the engine will refuse (menu visual check 2026-12-05, finding h).
	var on_water: bool = cf.has("water") and String(cf["water"]) != "land" and not _settlement_snap_water
	rows.append(GlobalTools.lead_chip({"id": "civ.drop_settlement", "label": "Drop settlement here", "section": "place",
		"enabled": not on_water, "callable": _run_ctx.bind(3, hit, gx, gy),
		"reason": "Open water: a settlement needs land. Turn on Snap to water to drop it on the nearest shore."}, -4, req))
	## CM-2 residual (§4.3 CIVIL row 12): `way_begin`/`route_begin` fire the
	## moment the tool arms (`_on_infra_tool_armed`), so "start … here" is arm
	## then place the first point at this cell -- exactly `_settlement_click`'s
	## own two-step shape for "Drop settlement here" above, over `_infra`'s
	## click handlers rather than duplicating them.
	rows.append(GlobalTools.lead_chip({"id": "civ.start_way", "label": "Start way here", "section": "place",
		"enabled": true, "callable": func() -> void:
			app.arm_tool("way")
			_infra._way_click(gx, gy)}, -3, req))
	rows.append(GlobalTools.lead_chip({"id": "civ.start_route", "label": "Start route here", "section": "place",
		"enabled": true, "callable": func() -> void:
			app.arm_tool("route")
			_infra._route_click(gx, gy)}, -2, req))
	## IA-5 (Ruling IK, Q6): "Start conflict here" -- arm the Conflict tool and place its first point at this cell, the same
	## two-step shape as Start way / Start route above, over the tool's own click handler (never a second conflict writer).
	if bridge._has("conflict_add"):
		rows.append({"id": "civ.start_conflict", "label": "Start conflict here", "section": "place",
			"enabled": true, "callable": func() -> void:
				app.arm_tool("conflict")
				_conflict_click(gx, gy)})
	## IA-5 (G-14): the selected conflict's Delete, the card's door to the one `RightDock.delete_conflict` (the Conflict
	## context's button and the Conflicts window's row are the other two). Offered only while a conflict IS the selection.
	var sel: Dictionary = app.selection
	if String(sel.get("kind", "")) == "conflict" and app.right_dock_ctrl != null:
		var cid := int(sel.get("id", -1))
		rows.append({"id": "civ.conflict_delete", "label": "Delete conflict", "section": "object",
			"enabled": true, "danger": true,
			"callable": func() -> void: app.right_dock_ctrl.delete_conflict(cid)})
	rows.append_array(_story_ctx_rows(req, gx, gy))
	rows.append(GlobalTools.lead_chip({"id": "civ.info_here", "label": "Info here (settlement & ecology)", "section": "info",
		"enabled": true, "callable": _run_ctx.bind(4, hit, gx, gy)}, -1, req))
	## CM-2 residual (§4.3 CIVIL Draft row): shown while Territory is the armed
	## tool -- there is no bound territory-draft cell count to gate on the way
	## Sculpt/Paint's own draft rows do (`civ_territory_paint_at`/`_polygon`
	## stage into `CivTools`' own draft with no `#[func]` that reports its
	## size), so this follows the tool-options row's OWN rule instead: Commit
	## and Discard are always offered while Territory is armed, committing or
	## discarding "nothing" being the documented no-op both engine calls
	## already have.
	if String(req.get("armed_tool", "")) == "territory":
		rows.append({"id": "civ.territory_commit", "label": "Commit territory", "section": "draft",
			"enabled": true, "callable": _commit_territory})
		rows.append({"id": "civ.territory_discard", "label": "Discard territory draft", "section": "draft",
			"enabled": true, "danger": true, "callable": _discard_territory})
	## CM-2 residual (§4.3 CIVIL Tool row): the settlement-class param, mirrors
	## `_tool_options_settlement`'s own `Class` choice over the same
	## `KIND_ORDER`/`_settlement_kind` state, so arming from the ring, the
	## options bar or this row all agree.
	if String(req.get("armed_tool", "")) == "settlement":
		rows.append({"id": "civ.settlement_class", "label": "Class", "section": "tool", "enabled": true,
			"param": {"value": func() -> String: return String(_settlement_kind).capitalize(),
				"step": _step_settlement_class}})
	return rows

# -- SM-4 story verbs on the card (`STORY_MENUS_PROPOSAL.md` §4, Ruling CK) --

## The phone peek sheet shows the first four ENABLED rows as chips
## (`phone_menu.gd::_rebuild_peek_chip_row`), which in card order would be
## Edit · Move viewer · Open in city viewer · Delete for a town. A8 draws the
## four story verbs there instead, in this order; a row's `chip` key is its
## place, and rows without one follow in card order. Taken from the mockup
## Ruling CK approved, not a separate ruling.
const STORY_CHIP_NOTE := 1
const STORY_CHIP_EVENT := 2  ## Add event (phone row).
const STORY_CHIP_JOURNEY := 3  ## Plan journey from here.
const STORY_CHIP_CITY := 4  ## Open in city viewer….

## What Add event cannot record yet, on the row (Q7's default: "the tooltip
## names the gap").
const ADD_EVENT_TIP := "Records a conflict at the Timeline cursor's year: a battle or a siege here, or a front or an arrow starting here. Only these four kinds can be recorded -- free timeline events (a founding, a coronation) have no store yet."
## Reason Add event is unavailable on a build without the conflict store.
const ADD_EVENT_NO_API := "Recording conflicts is not available in this version of Cartalith."
## Reason "Journey to here" is unavailable: no origin pending.
const JOURNEY_TO_NO_ORIGIN := "Pick a start first: right-click it ▸ Plan journey from here (or arm the Route tool and click a first stop)."

## SM-4's card rows: *Add event to timeline here* (Place here) and *Plan
## journey from here* / *Journey to here* (Go). §4 adds no section: each verb
## goes where `MAP_CONTEXT_SCOPE.md` §4.1's grammar puts it.
##
## **Add event** is a one-level submenu on the card (§4.2: one level only) of
## the four conflict kinds. Battle and Siege are one point, so they are
## recorded at once (`_add_marker_event`); Front and Arrow are lines, so they
## arm the Conflict tool with that kind and this cell as the first point
## (`_start_line_event`), and the user draws on and commits. The phone sheet
## cannot draw `children` (`context_broker.gd` drops them there), so on the
## phone it is ONE row that arms the Conflict tool at this cell with its
## current kind -- the tool's own options row then offers all four.
##
## **Journeys**: the planner plans over a committed route
## (`open_journey_planner_with_route`), so *Plan journey from here* starts a
## route draft at this cell (the Route tool; `route_begin` runs as it arms)
## and *Journey to here* adds this cell as the last stop, commits the route
## and opens the planner on it. *Journey to here* is drawn disabled with its
## reason until a route draft has a first stop.
##
## Never reaches the engine while a generation holds it: `conflict_add` and
## the `route_*` wrappers refuse then (their bridge gates), and a refusal is
## reported in the status line.
func _story_ctx_rows(req: Dictionary, gx: float, gy: float) -> Array:
	var rows: Array = []
	var has_store: bool = bridge.world_gen != null and bridge.world_gen.has_method("conflict_add")
	if not has_store:
		rows.append({"id": "civ.add_event", "label": "Add event to timeline here", "section": "place",
			"enabled": false, "reason": ADD_EVENT_NO_API})
	## `context_broker.gd::card_form(req)`'s own test, inline: that script
	## declares no `class_name` (project rule), so it cannot be named here.
	elif String(req.get("form", "")) != "phone":
		var kids: Array = []
		for k in ["battle", "siege", "front", "arrow"]:
			var kind := String(k)
			var marker := kind == "battle" or kind == "siege"
			kids.append({"id": "civ.add_event.%s" % kind, "label": String(CONFLICT_KIND_LABELS[kind]),
				"section": "place", "enabled": true, "tip": ADD_EVENT_TIP,
				"callable": _add_marker_event.bind(kind, gx, gy) if marker
					else _start_line_event.bind(kind, gx, gy)})
		rows.append({"id": "civ.add_event", "label": "Add event to timeline here", "section": "place",
			"enabled": true, "tip": ADD_EVENT_TIP, "children": kids})
	else:
		rows.append({"id": "civ.add_event", "label": "Add event here", "section": "place",
			"enabled": true, "chip": STORY_CHIP_EVENT, "chip_label": "Add event",
			"callable": _start_line_event.bind("", gx, gy)})
	rows.append({"id": "civ.journey_from", "label": "Plan journey from here", "section": "go",
		"enabled": true, "chip": STORY_CHIP_JOURNEY, "chip_label": "Journey from here",
		"tip": "Starts a route here. Right-click the destination ▸ Journey to here (or click more stops and Commit), and the Journey planner opens on it.",
		"callable": _journey_from_here.bind(gx, gy)})
	var pending := String(app.armed_tool) == "route" and _infra._route_points.size() >= 1
	if pending:
		rows.append({"id": "civ.journey_to", "label": "Journey to here", "section": "go",
			"enabled": true, "callable": _journey_to_here.bind(gx, gy),
			"tip": "Adds this as the last stop, commits the route and opens the Journey planner on it."})
	else:
		rows.append({"id": "civ.journey_to", "label": "Journey to here", "section": "go",
			"enabled": false, "reason": JOURNEY_TO_NO_ORIGIN})
	return rows

## Add event ▸ Battle / Siege: records a one-point conflict of `kind` at this
## cell and the cursor's year with the calls the Conflict tool's own commit
## makes (`conflict_add`, then `refresh_conflicts` and `select_conflict`, so
## the right dock opens it for its name, sides and years). Leaves any armed
## tool and its draft alone.
func _add_marker_event(kind: String, gx: float, gy: float) -> void:
	var year := bridge.get_civ_year()
	var r := bridge.conflict_add({"kind": kind, "points": PackedVector2Array([Vector2(gx, gy)]),
		"start_year": year})
	if not r.get("ok", false):
		app.set_status("hint", String(r.get("error", "The event was refused.")), "text_ghost")
		return
	var id := int(r.get("id", 0))
	refresh_conflicts()
	select_conflict(id)
	app.set_status("hint", "%s #%d recorded at year %d -- name it, set its sides and years in the right dock." % [
		CONFLICT_KIND_LABELS.get(kind, "Conflict"), id, year], "text_ghost")

## Add event ▸ Front / Arrow (and the phone's single Add event row, `kind`
## ""): arms the Conflict tool with `kind` (the tool's current kind when "")
## and places this cell as the first point. A draft already open on the tool
## is committed first -- the tool's own Escape rule -- so it is never lost.
func _start_line_event(kind: String, gx: float, gy: float) -> void:
	if String(app.armed_tool) == "conflict":
		if not _conflict_points.is_empty():
			_commit_conflict()
	else:
		app.arm_tool("conflict")
	if kind != "":
		_set_conflict_kind(kind)
	_conflict_click(gx, gy)
	app.set_status("hint", "%s started here -- click to add points, then ✓ Commit in the tool options." %
		String(CONFLICT_KIND_LABELS.get(_conflict_kind, "Conflict")), "text_ghost")

## Plan journey from here: a fresh route draft whose first stop is this cell.
## Arming Route from another tool commits that tool's draft
## (`_on_infra_tool_armed`'s rule); a route draft already open is committed
## too and a new one begun, so "from here" always starts here.
func _journey_from_here(gx: float, gy: float) -> void:
	if String(app.armed_tool) == "route":
		if not _infra._route_points.is_empty():
			_infra._commit_route()
		bridge.route_begin("mixed")
	else:
		app.arm_tool("route")
	_infra._route_click(gx, gy)
	app.set_status("hint", "Journey starts here -- right-click the destination ▸ Journey to here.", "text_ghost")

## Journey to here: this cell as the last stop, the route committed, and the
## Journey planner opened on it. If the engine commits nothing (fewer than two
## routable stops, or a generation started), says so and opens nothing.
func _journey_to_here(gx: float, gy: float) -> void:
	_infra._route_click(gx, gy)
	var idx: int = _infra._commit_route()
	if idx < 0:
		app.set_status("hint", "The route could not be committed -- it needs two stops the map can route between.", "text_ghost")
		return
	app.arm_tool("inspect")
	app.open_journey_planner_with_route(idx)

## Cycles `_settlement_kind` through `KIND_ORDER`, wrapping -- the card's own
## step convention (`world_workspace.gd::_step_paint_radius` and friends).
func _step_settlement_class(dir: int) -> void:
	var i := KIND_ORDER.find(_settlement_kind)
	if i < 0:
		i = 0
	i = (i + dir) % KIND_ORDER.size()
	if i < 0:
		i += KIND_ORDER.size()
	_settlement_kind = KIND_ORDER[i]

## "Claim for <faction>" (`civ.faction_claim`): arm the Territory tool with
## `fid` already picked, so the next brush stroke paints that faction. Sets
## `_territory_faction` BEFORE arming because `_on_civ_tool_armed`'s `"territory"`
## arm builds the options bar and right-dock companion from it. When Territory
## is already the armed tool `app.arm_tool()` is a no-op (its own first guard),
## so the bar and dock are refreshed here by the same two calls that arm would
## have made -- otherwise the bar would keep showing the previous faction while
## the brush painted the new one. Never paints anything itself: arming is the
## whole action, matching how a toolbar click behaves.
##
## Public (was `_claim_for_faction`) since FH-4: the faction hub's Territory tab
## runs this same handler through `app.claim_cells_for_faction()` rather than
## re-implementing the arm sequence, so the context card and the hub cannot
## drift apart.
func claim_for_faction(fid: int) -> void:
	_territory_faction = fid
	if app.armed_tool == "territory":
		_tool_options_territory()
		if app.right_dock_ctrl.has_method("show_territory"):
			app.right_dock_ctrl.show_territory(fid)
	else:
		app.arm_tool("territory")

## The honest readout CX-01's own "Info here" row already chose over a second
## floating panel: this landmark's kind/class/importance/causal chain, into
## the status line. `lm` is one `landmarks()` row.
func _inspect_landmark(lm: Dictionary) -> void:
	var causal: Array = lm.get("causal", [])
	var why := (" — " + ", ".join(causal)) if not causal.is_empty() else ""
	app.set_status("hint",
		"%s (%s) — elevation %.2f, importance %.2f%s." % [
			String(lm.get("kind", "landmark")).capitalize(),
			String(lm.get("class", "local")),
			float(lm.get("elevation", 0.0)),
			float(lm.get("importance", 0.0)),
			why],
		"text_ghost")

## This landmark's kind's placement funnel (`landmark_funnels()`, **B**), read
## into the status line rather than the dock's anchored popover
## (`_lm_open_funnel`), which needs a dock row's own `Control` to anchor
## against and has none here.
func _landmark_why_here(lm: Dictionary) -> void:
	var kind := String(lm.get("kind", ""))
	for f in bridge.landmark_funnels():
		if String((f as Dictionary).get("kind", "")) == kind:
			app.set_status("hint",
				"%s: placed %d of %d candidates (cap %d) — %s. Rejected: %d by constraint, %d by score, %d by spacing, %d at cap." % [
					kind.capitalize(), int(f.get("placed", 0)), int(f.get("candidates", 0)),
					int(f.get("cap", 0)), String(f.get("limit", "")),
					int(f.get("rejected_constraint", 0)), int(f.get("rejected_score", 0)),
					int(f.get("rejected_spacing", 0)), int(f.get("rejected_cap", 0))],
				"text_ghost")
			return
	app.set_status("hint", "No placement funnel recorded for %s -- run the landmark pass again." % kind.capitalize(), "text_ghost")

## `MAP_CONTEXT_SCOPE.md` §9.2 row 2's route pick: the nearest committed
## route whose polyline passes within a small screen-pixel tolerance of
## `(gx, gy)`, or `-1`. `label_px_per_cell()` converts that tolerance into
## grid units so it stays a constant few pixels regardless of zoom, the same
## reason `HOVER_RADIUS_PAD` (`map_overlay.gd`) is a pixel constant rather
## than a grid one; `6.0` is `HOVER_RADIUS_PAD` (4px) plus a little slack for
## a route's own thin drawn stroke width. Falls back to a fixed 1.5-cell
## tolerance with no world displayed to measure a pixel-per-cell ratio from
## (`label_px_per_cell()` returns `0.0` then), so a probe with no viewport
## on screen can still exercise this.
const ROUTE_HIT_PX := 6.0
## Returns the index of the committed route nearest `(gx, gy)` within `ROUTE_HIT_PX`, or `-1` when none is within tolerance
## or the world has no routes. `-1` means "no route", never a valid index; callers must test `>= 0`. Reads `route_count()` / `route_get()`; writes nothing.
func _route_hit(gx: float, gy: float) -> int:
	var n := bridge.route_count()
	if n <= 0:
		return -1
	var ppc := 0.0
	if app.viewport != null and app.viewport.overlay != null and app.viewport.overlay.has_method("label_px_per_cell"):
		ppc = app.viewport.overlay.label_px_per_cell()
	var tol := ROUTE_HIT_PX / ppc if ppc > 0.0 else 1.5
	var p := Vector2(gx, gy)
	var best := -1
	var best_d := INF
	for i in n:
		var r := bridge.route_get(i)
		var pts: PackedVector2Array = r.get("points", PackedVector2Array())
		var d := Workspace.point_to_polyline_distance(p, pts)
		if d <= tol and d < best_d:
			best_d = d
			best = i
	return best

## A way described from `way_get()`: `road “Old Mill Road”`, or `unnamed
## track` -- never a made-up name (rivers and hand-drawn ways often have none).
static func way_title(w: Dictionary) -> String:
	var kind := String(w.get("way_type", "way")).replace("_", " ")
	if w.has("name"):
		return "%s “%s”" % [kind, String(w["name"])]
	return "unnamed %s" % kind

## Context-card "Inspect way" row: only writes a status-bar hint (type, name, length, hand-drawn or generated). It must not mutate the way.
func _inspect_way(w: Dictionary) -> void:
	var origin := "hand-drawn" if bool(w.get("manual", false)) else \
		"generated network -- Generate roads rebuilds it"
	var t := way_title(w)
	app.set_status("hint", "%s — %s, %s." % [t.left(1).to_upper() + t.substr(1),
		DccUnits.format(float(w.get("km", 0.0))), origin], "text_ghost")

## Ruling BA: an undoable delete. The engine records the undo step; this only
## repaints, after the engine call, and says how to get it back.
func _delete_way_ctx(store: String, index: int, title: String, generated: bool) -> void:
	if not bridge.way_delete(store, index):
		app.set_status("hint", "That way is no longer there -- the way list changed after the card opened.", "accent")
		return
	app.notify_ways_changed()
	app.set_status("pass", "deleted %s" % title, "text_dim")
	app.set_status("hint", "Edit ▸ Undo puts it back." + (
		" A generated way also returns with the next Generate roads." if generated else ""), "text_ghost")
	if app.right_dock_ctrl != null:
		app.right_dock_ctrl.refresh_history()

## `app.notify_ways_changed()`'s receiver: a way was deleted, or put back by
## Undo. The map's road layers and the hand-drawn list re-read, and the trade
## match is dropped -- it is keyed by way index, and every index after the
## change moved (`app.gd::_refresh_world_dependent`'s own reason for clearing
## it on a new world).
func on_ways_changed() -> void:
	_refresh_civ_data()
	_infra._refresh_manual_ways()
	TradeStore.clear()
	if app.viewport != null and app.viewport.overlay != null:
		app.viewport.overlay.set_trade_load(PackedFloat32Array())

## Context-card "Delete route" row: calls `bridge.route_delete(index)`, then repaints annotations and the Infrastructure manual-route list.
## A refused delete (stale index) returns silently with no repaint; it never touches settlements or ways.
func _delete_route_ctx(index: int) -> void:
	if not bridge.route_delete(index):
		return
	if app.viewport != null and app.viewport.has_method("refresh_annotations"):
		app.viewport.refresh_annotations()
	_infra._refresh_manual_routes()

## The row's context, restored exactly as `on_map_right_clicked` used to leave
## it before the menu opened, then the same arm of `_on_ctx_id`.
func _run_ctx(id: int, hit: int, gx: float, gy: float) -> void:
	_ctx_gx = gx
	_ctx_gy = gy
	_ctx_hit = hit
	_on_ctx_id(id)

## Dispatches a legacy right-click menu id against the state `_run_ctx` restored (`_ctx_hit` = settlement index or -1, `_ctx_gx/_ctx_gy` = cell):
## 0 edit place, 1 centre view, 2 delete (confirm dialog), 3 drop a settlement with the tool's current kind and faction, 4 pin or explain an empty cell,
## 5 open the city viewer. Ids 0, 1, 2 and 5 assume `_ctx_hit >= 0`; callers only offer them over a settlement.
func _on_ctx_id(id: int) -> void:
	match id:
		0:
			_selected_index = _ctx_hit
			app.open_place_editor(_ctx_hit)
		1:
			var s: Dictionary = bridge.settlements()[_ctx_hit]
			app.viewport.move_view_to(float(int(s.get("x", 0))), float(int(s.get("y", 0))))
		2:
			app.place_editor_window.confirm_delete(_ctx_hit)
		3:
			## The reference's own "⌂ Drop settlement here" calls
			## `_civDropPlace` with the menu's own cell, using whatever class
			## and faction the Settlement tool is currently set to -- exactly
			## what `_settlement_click` already does, so it is reused rather
			## than duplicated.
			_settlement_click(_ctx_gx, _ctx_gy)
		4:
			## `_civInfoAt`: the reference opens its own info readout. This
			## shell's equivalent is the Sample dock, which is already fed by
			## `cursor_sampled` -- so the honest action is to select whatever
			## is here and say where to read it, not to build a second panel.
			if _ctx_hit >= 0:
				app.select("settlement", _ctx_hit)  ## PC-1: the one selection, not a dock-only pin
				app.set_status("hint", "Pinned in the right dock — the reference's _civInfoAt readout.", "text_ghost")
			else:
				## **Both halves ARE bound, and this message said they were not**
				## (corrected 2026-09-01). Biome: `sample_cell()` sets a `biome`
				## key and `right_dock.gd`'s Sample panel has drawn a Biome row
				## off it for as long as the panel has existed. Wildlife:
				## `wildlife_region_at()` is bound, wrapped, and already called
				## by `app.gd`'s cursor handler whenever the Wildlife view is the
				## drawn layer -- the reference's own `state.debug === 'wildlife'`
				## gate. The real limitation is narrower and is what this now
				## says: the biome reading needs `sample_refs()`, which is None on
				## a `WorldSource::Loaded` world. Since Ruling AR (2026-09-24) a
				## project reopens as the complete world when it was saved with
				## its substrate, so only a legacy .zip or an older project is
				## still that case.
				app.set_status("hint",
					"Nothing here. This cell's readings are in the Sample panel (right dock) — biome included. On a world opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24), Biome reads — there; that world's imported settlements, labels and icons stay drawn and editable, and regenerating would replace them with a new world's rather than restore what is missing. Wildlife appears in the same dock while Layers ▸ Wildlife is the drawn view.",
					"text_ghost")
		5:
			## CM-2 residual: the same call the left dock's own settlement row
			## makes (`app.open_city_viewer`, `PARITY_AUDIT.md` §5 item 3's
			## sibling). New-port surface -- the reference has no city-layout
			## screen for this to port.
			app.open_city_viewer(_ctx_hit)

## `MAP_CONTEXT_SCOPE.md` CM-3's ring, CIVIL's four diagonals (§5.1). Matches
## `design/map-context-2026-09-25/Main.dc.html`'s `DIAG.civil` table.
const RING_SETTLE_KINDS := ["metropolis", "city", "town", "village", "hamlet"]

## Radial-ring request for the Civilization domain: returns the NW Settle, NE Territory, SE Way and SW slots keyed by diagonal, or `{}` for any other
## domain. With no world loaded every slot is returned disabled with reason "no world loaded" (empty label, not a hidden slot); a finalized world disables
## the editing slots. Each slot only arms a tool through a bound callable; it performs no engine write itself.
func ring_slots(req: Dictionary) -> Dictionary:
	if String(req.get("domain", "")) != "civilization":
		return {}
	var finalized := bool(req.get("finalized", false))
	var armed := String(req.get("armed_tool", ""))
	if not bridge.has_world:
		var none := {}
		for dir in ["NW", "NE", "SE", "SW"]:
			none[dir] = {"label": "", "enabled": false, "reason": "no world loaded"}
		return none
	var out := {}
	var settle_children: Array = []
	for kind in RING_SETTLE_KINDS:
		settle_children.append({"label": kind.capitalize(), "callable": _arm_ring_settlement.bind(kind)})
	out["NW"] = {"label": "Settle", "glyph": "tool_settlement", "shortcut": "S",
		"children": settle_children, "armed": armed == "settlement", "enabled": not finalized}
	if finalized:
		out["NW"]["reason"] = "world finalized"

	var territory_children := [
		{"label": "Add", "callable": _arm_ring_territory.bind(false)},
		{"label": "Subtract", "callable": _arm_ring_territory.bind(true)},
		## IA-5 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 3.1, Q7 default): the lasso joins Territory's sub-ring, so it
		## costs no ring slot. It arms the same tool the palette's "Territory lasso (⇧T)" button arms; it draws nothing itself.
		{"label": "Lasso", "callable": func() -> void: app.arm_tool("territory_lasso")},
	]
	out["NE"] = {"label": "Territory", "glyph": "tool_territory", "shortcut": "T",
		"children": territory_children, "armed": armed in ["territory", "territory_lasso"], "enabled": not finalized}
	if finalized:
		out["NE"]["reason"] = "world finalized"

	out["SE"] = _ring_way_group(armed, finalized)
	out["SW"] = {"label": "Route", "glyph": "tool_route", "shortcut": "⇧R",
		"armed": armed == "route", "enabled": not finalized,
		"callable": func() -> void: app.arm_tool("route")}
	if finalized:
		out["SW"]["reason"] = "world finalized"
	return out

## Ring Settle child: remembers the chosen kind for the Settlement tool, arms it and redraws its options row. Writes no settlement; placement is `_settlement_click`.
func _arm_ring_settlement(kind: String) -> void:
	_settlement_kind = kind
	app.arm_tool("settlement")
	_tool_options_settlement()

## Ring Territory child: sets Add or Subtract for the brush, arms the Territory tool and redraws its options row. Paints nothing by itself.
func _arm_ring_territory(subtract: bool) -> void:
	_territory_subtract = subtract
	app.arm_tool("territory")
	_tool_options_territory()

## Built against `infra_tools_bridge::parse_way_type`'s real, tested
## vocabulary -- road / track / sea_lane / ancient (`infrastructure_workspace.
## gd`'s own `WAY_DRAW_TYPES`) -- not `DCC_SHELL_SPEC.md` §4.5.4's "road ·
## track · trail · bridge", which names two types the engine has never had.
## CM-3 residual (`OUTSTANDING_WORK.md`): a prior pass found this and flagged
## `MAP_CONTEXT_SCOPE.md` §5.1's Way row as copying that same wrong list
## rather than fixing the scope document it did not own; that row now reads
## Road · Track · Sea lane · Ancient, matching this function.
func _ring_way_group(armed: String, finalized: bool) -> Dictionary:
	var children: Array = []
	for i in _infra.WAY_DRAW_TYPES.size():
		var key := String(_infra.WAY_DRAW_TYPES[i])
		var label := String(_infra.WAY_DRAW_TYPE_LABELS[i])
		children.append({"label": label, "callable": _arm_ring_way.bind(key)})
	var row := {"label": "Way", "glyph": "tool_way", "shortcut": "W", "children": children,
		"armed": armed == "way"}
	if finalized:
		row["enabled"] = false
		row["reason"] = "world finalized"
	else:
		row["enabled"] = true
	return row

## Ring Way child: sets the draw type (`road`, `track`, `sea_lane` or `ancient`) on the nested `InfrastructureWorkspace`, arms Way and redraws its options row.
func _arm_ring_way(key: String) -> void:
	_infra._set_way_type(key)
	app.arm_tool("way")
	_infra._tool_options_way()

## `PARITY_AUDIT.md` §5 item 4 / reference block 2's keydown at line 26096:
## Delete removes the selected place. Returns `true` when it handled the key,
## so `app.gd`'s broadcast stops at the first workspace that did.
func on_delete_key() -> bool:
	if app.active_domain() != "civilization":
		return false
	if _selected_index < 0 or _selected_index >= bridge.settlements().size():
		return false
	app.place_editor_window.confirm_delete(_selected_index)
	return true

# -- Tools (§4.5.3: Settlement, Territory -- and, since the 2026-08-20 merge,
# §4.5.4: Way, Route) -----------------------------------------------------

## §4.5's TOOLS block -- drawn in the top palette bar off the phone since
## 2026-09-23 (`DccWidgets.tools_block()`), in this dock on a phone: the
## three global tools (`GlobalTools.install`) plus
## this domain's own four, built first (§4.5: "every left dock opens with a
## TOOLS block"). One combined row rather than two stacked ones -- Settlement
## and Territory are this file's own; Way and Route belong to `_infra`
## (`InfrastructureWorkspace`, composed in via `_build()` above since the
## 2026-08-20 domain merge) and are registered by its own `_build_tools()`
## when `_infra.setup()` runs, `_nested = true` so it draws no second row.
##
## POI is not a fifth button here: §4.5.3's own table lists it ("Click drops
## a point of interest, `_civDropPOI`"), but `civ_tools_bridge.rs`'s own
## module doc says outright that POI "is not a ported concept" -- no Rust
## function anywhere in this workspace drops one, so there is nothing an
## armed POI tool could call. Arming a button with no engine behind it would
## be the fake control this port's own discipline (`DECISIONS.md`) exists to
## avoid, so it is omitted rather than built disabled or wired to a stub.
func _build_tools() -> void:
	DccWidgets.tools_block(self, app, app.tool_group, [
		{"id": "settlement", "glyph": "tool_settlement", "label": "Settlement (S)"},
		{"id": "territory", "glyph": "tool_territory", "label": "Territory (T)"},
		{"id": "territory_lasso", "glyph": "tool_lasso", "label": "Territory lasso (⇧T)"},
		{"id": "way", "glyph": "tool_way", "label": "Way (W)"},
		{"id": "route", "glyph": "tool_route", "label": "Route (⇧R)"},
		## SP-4 left the letter off as a guess nobody asked for; IA-5 (Ruling IK, Q6) asked for C. `_tool_entry()` binds the
		## letter the label advertises; C was checked free against every TOOLS block and `GLOBAL_TOOL_ENTRIES` (V M R B S T
		## ⇧T W ⇧R I L) and every bare-letter key handler in `shell/` on 2026-11-30.
		{"id": "conflict", "glyph": "tool_conflict", "label": "Conflict (C)"},
	])
	app.register_tool_click_handler("conflict", func(gx, gy): _conflict_click(gx, gy))
	## Escape commits and leaves the tool armed -- Way/Route's own rule
	## (`infrastructure_workspace.gd::_build_tools`), since this is their
	## vocabulary.
	app.register_tool_escape_handler("conflict", _commit_conflict)
	## The cursor moved: re-pull the list so `active` answers for the new year.
	if app.has_signal("timeline_changed"):
		app.timeline_changed.connect(refresh_conflicts)
		## MM-8: Military's headcounts and garrisons follow the recorded year.
		app.timeline_changed.connect(_on_military_cursor)
		## Every move of the year (since PC-2, CIVIL's own included) emits this, so the
		## Timeline's filters, marks, territory and pills listen here.
		app.timeline_changed.connect(_tl_on_cursor_moved)
	app.register_tool_click_handler("settlement", func(gx, gy): _settlement_click(gx, gy))
	app.register_tool_drag_handler("territory", func(gx, gy): _territory_drag(gx, gy))
	## Measure's Area-ring conventions (`global_tools.gd`): click adds a
	## vertex, the ring is implicitly closed from three, ⌫ drops the last,
	## Esc clears and stays armed. Commit is the options row's button.
	app.register_tool_click_handler("territory_lasso", func(gx, gy): _lasso_click(gx, gy))
	app.register_tool_backspace_handler("territory_lasso", _lasso_drop_last)
	app.register_tool_escape_handler("territory_lasso", _lasso_clear)
	app.tool_armed.connect(_on_civ_tool_armed)

## Reacts to ANY tool arming anywhere in the app (`app.tool_armed` is one
## shared signal across every domain), not just ours -- see `_active_civ_
## tool`'s own doc for why a local flag, not `app.armed_tool`, is what tells
## us whether *we* were the one just disarmed.
##
## Deliberately does NOT auto-commit an in-progress Territory stroke on
## switching away, unlike `infrastructure_workspace.gd`'s Way/Route (whose
## own `_on_infra_tool_armed` commits on switch). Territory's engine state
## (`civ_tools_bridge::CivTools`) is modelled on Paint's `PassBuffer`/
## `PaintLayer` draft, not Way/Route's click-chain (that module's own doc
## comment: "Milestone C's own precedent -- territory paint is PaintStamp/
## PaintLayer, unchanged"), and Paint's own precedent
## (`world_workspace.gd`'s `_on_tool_armed`) leaves its draft pending across
## a tool switch too, trusting the explicit Commit/Discard buttons rather
## than silently baking in whatever was mid-stroke when the user clicked
## away. A stray auto-commit of a half-finished territory claim would be a
## worse surprise than a draft that just waits.
func _on_civ_tool_armed(id: String) -> void:
	## The lasso's ring is tool chrome, not a draft: leaving the lasso for ANY
	## tool (Territory's brush included, which the `_:` arm never sees) drops
	## it, Measure's own rule. No staged polygon can be stranded -- the lasso
	## stages and commits in one step.
	if _active_civ_tool == "territory_lasso" and id != "territory_lasso":
		_lasso_points = PackedVector2Array()
		app.viewport.tool_overlay.set_path_preview(_lasso_points)
	## Conflict follows Way/Route, not Territory: arming any other tool
	## commits the draft (`_on_infra_tool_armed`'s rule), before the new tool
	## arms, so the draft never leaks into it.
	if _active_civ_tool == "conflict" and id != "conflict":
		_commit_conflict()
		app.viewport.tool_overlay.set_path_preview(PackedVector2Array())
	match id:
		"conflict":
			_active_civ_tool = "conflict"
			_conflict_points = PackedVector2Array()
			app.viewport.tool_overlay.set_path_preview(_conflict_points)
			if not bridge.has_world:
				app.set_status("hint", "Generate a world first -- a conflict is drawn over a generated map.", "text_ghost")
			_tool_options_conflict()
			if app.right_dock_ctrl.has_method("leave_territory_context"):
				app.right_dock_ctrl.leave_territory_context()
		"settlement":
			_active_civ_tool = "settlement"
			_tool_options_settlement()
		"territory":
			_active_civ_tool = "territory"
			_tool_options_territory()
			## `05-right-dock-and-bars.md` §1.12, GUI replacement stage 5:
			## `rdMode4()` rule 4 -- unconditional on the tool. `leave_
			## territory_context()` below is the disarm half.
			##
			## Both halves add and remove an **appended section**; neither
			## touches what the right dock is showing (`right_dock.gd`'s
			## `TOOL_TERR`, and the owner's 2026-09-03 ruling behind it).
			## Arming Territory over a selected settlement leaves that
			## settlement on screen, and disarming leaves it there too --
			## there is nothing here for a disarm to restore.
			if app.right_dock_ctrl.has_method("show_territory"):
				app.right_dock_ctrl.show_territory(_territory_faction)
		"territory_lasso":
			_active_civ_tool = "territory_lasso"
			_lasso_clear()
			_tool_options_lasso()
			if app.right_dock_ctrl.has_method("show_territory"):
				app.right_dock_ctrl.show_territory(_territory_faction)
		_:
			if _active_civ_tool != "":
				_active_civ_tool = ""
				## Matches `infrastructure_workspace.gd`'s own reasoning:
				## only reclaim the options bar for the plain "back to
				## Inspect" case -- Measure/Region set no options-bar content
				## of their own, so guessing at something to show while one
				## of those is armed would just be a different flavour of
				## stale.
				if id == "inspect":
					_tool_options_civ_idle()
			if app.right_dock_ctrl.has_method("leave_territory_context"):
				app.right_dock_ctrl.leave_territory_context()

# -- Conflict tool (`STORY_PLANNING_SCOPE.md` SP-4) --------------------------
#
# Way/Route's vocabulary, deliberately: arm, click to add a point, ✓ Commit /
# Discard in the options row, Escape commits and stays armed, arming another
# tool commits. A siege or battle is one point, so a second click MOVES it
# rather than adding one. Commit creates the entity at the cursor's year and
# selects it; name, years, sides, outcome and the anchor are then filled in
# the right dock's Conflict context (`right_dock.gd::_build_conflict`), which
# is also where each side's real manpower is read.

## Display label per conflict kind key, used by the kind choice, the status line and the list rows; unknown keys fall back to a capitalised key or `?`.
const CONFLICT_KIND_LABELS := {"front": "Front", "arrow": "Arrow", "siege": "Siege", "battle": "Battle"}

## True for single-point conflicts (siege, battle); false for polylines (front, arrow). Decides the minimum draft size and whether a click replaces the draft.
func _conflict_is_marker() -> bool:
	return _conflict_kind == "siege" or _conflict_kind == "battle"

## Map click while the Conflict tool is armed: a marker kind replaces the draft with this cell, a line kind appends a waypoint. Updates the path preview and
## options row only; nothing reaches the engine until `_commit_conflict`. No-op with no world.
func _conflict_click(gx: float, gy: float) -> void:
	if not bridge.has_world:
		return
	if _conflict_is_marker():
		_conflict_points = PackedVector2Array([Vector2(gx, gy)])
	else:
		_conflict_points.append(Vector2(gx, gy))
	app.viewport.tool_overlay.set_path_preview(_conflict_points)
	_tool_options_conflict()

## Conflict options-row Kind choice: switches kind, trims a marker draft to its first point so the preview shows what Commit will store, and redraws. Engine untouched.
func _set_conflict_kind(kind: String) -> void:
	_conflict_kind = kind
	## A line drawn as a front is still a fine arrow, but a marker keeps one
	## point -- trimmed here so the preview shows what Commit will store.
	if _conflict_is_marker() and _conflict_points.size() > 1:
		_conflict_points = PackedVector2Array([_conflict_points[0]])
	app.viewport.tool_overlay.set_path_preview(_conflict_points)
	_tool_options_conflict()

## Fewest draft points `conflict_add` is given a chance with: 1 for a marker, 2 for a front or arrow. Below it Commit is disabled.
func _conflict_min_points() -> int:
	return 1 if _conflict_is_marker() else 2

## Shared by ✓ Commit, Escape and arming another tool. Under the kind's
## minimum the draft is dropped with nothing created -- `way_commit`'s own
## "no-op under two waypoints, but the draft is gone either way".
func _commit_conflict() -> void:
	var pts := _conflict_points
	_conflict_points = PackedVector2Array()
	app.viewport.tool_overlay.set_path_preview(_conflict_points)
	if pts.size() >= _conflict_min_points():
		var r := bridge.conflict_add({"kind": _conflict_kind, "points": pts,
			"start_year": bridge.get_civ_year()})
		if r.get("ok", false):
			var id := int(r.get("id", 0))
			refresh_conflicts()
			select_conflict(id)
			app.set_status("hint",
				"%s #%d drawn -- name it, set its years and sides in the right dock." % [
					CONFLICT_KIND_LABELS.get(_conflict_kind, "Conflict"), id], "text_ghost")
		else:
			app.set_status("hint", String(r.get("error", "The conflict was refused.")), "text_ghost")
	if _active_civ_tool == "conflict":
		_tool_options_conflict()

## Drops the draft and clears the preview without touching the stored conflict list; the options row is redrawn only while the Conflict tool is armed.
func _discard_conflict() -> void:
	_conflict_points = PackedVector2Array()
	app.viewport.tool_overlay.set_path_preview(_conflict_points)
	if _active_civ_tool == "conflict":
		_tool_options_conflict()

## Draws the CIVIL · CONFLICT options row (Kind, point count, Commit, Discard). Kinds come from `bridge.conflict_kinds()`;
## Commit is disabled under `_conflict_min_points()` and Discard on an empty draft.
func _tool_options_conflict() -> void:
	var kinds: Array = Array(bridge.conflict_kinds())
	app.set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, "CIVIL · CONFLICT")
		DccWidgets.choice(row, "Kind", kinds.map(func(k): return CONFLICT_KIND_LABELS.get(k, String(k).capitalize())),
			maxi(0, kinds.find(_conflict_kind)), func(i: int): _set_conflict_kind(String(kinds[i])))
		var n := _conflict_points.size()
		row.add_child(DccTheme.mono_label(
			("%d point%s" % [n, "" if n == 1 else "s"]) if not _conflict_is_marker()
				else ("placed" if n > 0 else "click to place"),
			"text_ghost", DccTheme.FS_SMALL))
		row.add_child(DccTheme.spacer())
		var commit_btn := DccWidgets.action(row, "✓ Commit", _commit_conflict, true)
		commit_btn.disabled = n < _conflict_min_points()
		var discard_btn := DccWidgets.action(row, "Discard", _discard_conflict)
		discard_btn.disabled = n == 0
	)

## Re-pulls `conflict_list()` into the map layer and the Military list. Public:
## the right dock calls it after every edit, and it is wired to
## `timeline_changed` because `active` is answered for the cursor's year.
func refresh_conflicts() -> void:
	if app == null or app.viewport == null:
		return
	var rows := bridge.conflict_list()
	if app.viewport.overlay.has_method("set_conflicts"):
		app.viewport.overlay.set_conflicts(rows)
	## CARTO ▸ Conflict (Ruling AW) reads the same store and the same cursor.
	if app.viewport.has_method("refresh_campaigns"):
		app.viewport.refresh_campaigns()
	if _conflicts_section != null and is_instance_valid(_conflicts_section):
		_clear_body(_conflicts_section)
		_fill_conflicts(_conflicts_section, rows)

## Selects conflict `id`: the right dock's Conflict context, and the map's
## selected stroke. `-1` clears the stroke only.
##
## **PC-4:** the dock half goes through the one selection path (`DccApp.select("conflict", id)`), so
## the selection history and a pinned Context panel see it; it called `show_conflict()` directly.
## The map's highlight stays here: it is the map's own mark, not a surface that keeps a selection.
func select_conflict(id: int) -> void:
	if app.viewport.overlay.has_method("set_selected_conflict"):
		app.viewport.overlay.set_selected_conflict(id)
	if id >= 0:
		app.select("conflict", id)

## Fills Military ▸ Conflicts from `conflict_list()` rows: one button per conflict (● active in the cursor's year, ○ not) that selects it in the right dock.
## A row without an end year reads "ongoing"; it is never shown as 0. An empty list shows how to draw one.
func _fill_conflicts(parent: Control, rows: Array) -> void:
	if rows.is_empty():
		DccWidgets.note(parent,
			"None drawn. Arm Conflict in %s, click the map (a front or arrow takes two points or more, a siege or battle one), then ✓ Commit." % DccWidgets.tools_home())
		return
	var year := bridge.get_civ_year()
	for c: Dictionary in rows:
		var nm := String(c.get("name", ""))
		var span := "%d–%s" % [int(c.get("start_year", 0)),
			str(int(c["end_year"])) if c.has("end_year") else "ongoing"]
		var b := DccWidgets.action(parent, "%s%s · %s · %s" % [
			"● " if c.get("active", false) else "○ ",
			nm if not nm.is_empty() else "(unnamed #%d)" % int(c.get("id", 0)),
			CONFLICT_KIND_LABELS.get(String(c.get("kind", "")), "?"), span],
			func() -> void:
				## PC-4 leftover (F7): a list pick moves the year to the conflict's first year, then selects it.
				app.conflict_goto_start(int(c.get("id", 0)))
				select_conflict(int(c.get("id", 0))))
		b.tooltip_text = ("Active in %d -- drawn on the map." % year) if c.get("active", false) \
			else ("Not active in %d -- hidden on the map until the year cursor enters its range." % year)

## §10's brush ring, wired from `on_cursor_sampled` per the tool-arming
## substrate's own instructions (`app.gd`'s `_wire_selection` forwards every
## viewport cursor sample to any workspace that implements this method).
##
## Deliberately has no `else: hide` branch. `world_workspace.gd`'s own
## `on_cursor_sampled` (registered first -- `app.gd`'s `_register_
## workspaces` builds `["world", "civilization", ...]` in that order, and
## `_wire_selection`'s forwarding loop runs in the same order) already hides
## the brush ring for every tool that isn't sculpt/paint, Territory included
## -- so this only ever needs to say when to SHOW it; the "otherwise hide"
## half is already handled upstream. Adding a redundant `else` here would
## instead race it: this file's handler runs AFTER world's in that same
## loop, so an unconditional hide here would win the frame and blank the
## sculpt/paint ring the instant this file is present at all.
func on_cursor_sampled(gx: float, gy: float, valid: bool) -> void:
	if app.armed_tool == "territory":
		app.viewport.tool_overlay.set_brush_cursor(valid, gx, gy, _territory_radius)

## Accent mono caption that starts every CIVIL tool-options row (for example "CIVIL · CONFLICT").
func _tool_options_label(row: HBoxContainer, text: String) -> void:
	row.add_child(DccTheme.mono_label(text, "accent", DccTheme.FS_SMALL, 2, true))

## Reclaims the options bar once Settlement/Territory hands it back to plain
## Inspect. Same in-session-only caveat `infrastructure_workspace.gd`'s own
## twin carries: `app.gd`'s domain-switch default is stale the moment this
## file ships, but `app.gd` isn't ours to touch this pass.
func _tool_options_civ_idle() -> void:
	app.set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, "CIVIL · INSPECT")
		row.add_child(DccTheme.label("Settlement and Territory tools are armed from %s." % DccWidgets.tools_home(), "text_ghost", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
	)

## Shared by Settlement's and Territory's own options rows -- both need "pick
## a faction id", and `bridge.get_factions()` (`CIV_FACTION_COUNT` real ids,
## 1-based) is the one live source for what a valid faction actually is; a
## bare number spinbox would let either tool arm against an id the engine
## has never heard of. Renders a plain note instead of the dropdown before
## any world exists (`get_factions()` is empty then -- `lib.rs`'s own guard,
## no `civ` to read faction ids from yet).
func _faction_choice(row: HBoxContainer, current: int, on_change: Callable) -> void:
	var factions := bridge.get_factions()
	if factions.is_empty():
		## Ruling GI: a world can have no faction at all; say which empty this is.
		row.add_child(DccTheme.label("no factions -- add one in Factions" if bridge.has_world
			else "no world generated -- factions unknown", "text_ghost", DccTheme.FS_MICRO))
		return
	var ids: Array = []
	var labels: Array = []
	for f in factions:
		var d: Dictionary = f
		var fid := int(d.get("id", 1))
		ids.append(fid)
		labels.append("%d · %s" % [fid, String(d.get("culture", "?")).capitalize()])
	DccWidgets.choice(row, "Faction", labels, maxi(0, ids.find(current)),
		func(i: int): on_change.call(ids[i]))

## `DccWidgets` has no bare-text-field row builder (`choice`/`slider`/
## `toggle`/`number`/`action` cover every other row shape this shell uses,
## per that file's own L4 disclosure-grammar comment) -- built by hand here
## rather than adding a sixth for this one call site, matching its private
## `_row()`'s own label+control layout (`DccWidgets.ROW_LABEL_W`) so it reads
## as one more row in the bar, not a visual outlier. `text_changed` updates
## the state var in place with no row rebuild, unlike a family/mode change
## elsewhere in this file -- rebuilding on every keystroke would steal focus
## out of the field mid-word.
func _settlement_name_field(row: HBoxContainer) -> void:
	var mini := HBoxContainer.new()
	mini.add_theme_constant_override("separation", 8)
	mini.custom_minimum_size.y = 24
	var l := DccTheme.mono_label("Name", "text_dim", DccTheme.FS_SMALL, 0)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	mini.add_child(l)
	var edit := LineEdit.new()
	edit.text = _settlement_name
	edit.placeholder_text = "(blank = generated)"
	edit.custom_minimum_size.x = 130
	edit.text_changed.connect(func(t: String): _settlement_name = t)
	mini.add_child(edit)
	row.add_child(mini)

## §4.5.3's Settlement options row: `CIVIL · SETTLEMENT` · class · faction ·
## name · snap to water. §4.5.3's own class list ("metropolis / city / town /
## village / hamlet") used to be one tier wider than the engine modelled;
## since `_civSelectMetropolises` was ported (2026-08-20) the two agree
## exactly, and `civ_tools_bridge::kind_from_str` accepts all six tiers.
## This dropdown reuses `KIND_ORDER` (this file's own highest-first tier
## order, `_build_settlements()` above) and so offers every one of them.
##
## No pick-radius control: `civ_drop_settlement` (`lib.rs`) computes its own
## pick radius internally (`cartalith_civ::tools::civ_place_pick_radius(gw)`)
## and takes no radius argument at all, so a slider here would be decoration
## with nothing behind it -- the same kind of stale-spec-vs-engine gap this
## task's own brief names for Sculpt, treated the same way.
func _tool_options_settlement() -> void:
	app.set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, "CIVIL · SETTLEMENT")
		DccWidgets.choice(row, "Class", KIND_ORDER.map(func(k): return String(k).capitalize()),
			KIND_ORDER.find(_settlement_kind), func(i: int): _settlement_kind = KIND_ORDER[i])
		_faction_choice(row, _settlement_faction, func(fid: int): _settlement_faction = fid)
		_settlement_name_field(row)
		DccWidgets.toggle(row, "Snap to water", _settlement_snap_water,
			func(v: bool): _settlement_snap_water = v)
		row.add_child(DccTheme.spacer())
	)

## One click, one drop (`DCC_SHELL_SPEC.md` §4.5.3: "Click drops a place").
func _settlement_click(gx: float, gy: float) -> void:
	var idx := bridge.civ_drop_settlement(gx, gy, _settlement_kind, _settlement_faction, _settlement_name, _settlement_snap_water)
	if idx < 0:
		app.set_status("hint", "Settlement refused -- out of bounds, or water without Snap to water.", "accent")
		return
	_settlement_name = ""
	## `lazy-riding-piglet.md` Batch D: if the armed faction has a default
	## settlement type, apply its field bundle now, before `_refresh_civ_data()`
	## rereads the roster -- the same `civ_edit_settlement`/
	## `civ_settlement_toggle_trait` calls `place_editor_window.gd` already
	## uses to edit a live settlement. A no-op when `_settlement_faction` has
	## no default (`SettlementTypeStore.apply_default_to_settlement`'s own
	## doc comment): today's behaviour is unchanged for every faction left on
	## None.
	SettlementTypeStore.apply_default_to_settlement(bridge, _settlement_faction, idx)
	_refresh_civ_data()
	## §4.5.3's own right-dock column: "The new settlement's inspector, live,
	## focused on the name field." `right_dock.gd`'s Settlement context
	## (`_build_settlement`) renders every field, name included, as a plain
	## read-only Label, not a LineEdit -- there is no name field to focus,
	## and `right_dock.gd` is explicitly not this pass's to change. The
	## closest honest equivalent is selecting the new settlement the same
	## way clicking one on the map already does (`map_overlay.gd`'s own
	## `settlement_selected` -> `right_dock.gd`'s `on_settlement_selected`).
	var settlements := bridge.settlements()
	if idx < settlements.size():
		## Also the selection Delete and the place editor act on -- this path
		## pins the right dock directly rather than through `map_overlay.gd`'s
		## `settlement_selected`, so `on_settlement_selected` above never fires
		## for it and `_selected_index` would otherwise stay stale.
		## PC-1: `select()` sets `_selected_index` through `on_settlement_selected()` too.
		app.select("settlement", idx)
	## §4.5.6: "A tool that writes world data ... reports its staleness
	## consequence in the status bar the moment it commits." Not `bridge.
	## mark_dirty()` -- that flags the GENERATION PARAMETERS stale, prompting
	## a full regenerate, which would rebuild `civ.settlements` from scratch
	## and silently discard this manual drop. The real consequence is
	## narrower: provinces/trade balances/roads were computed before this
	## edit and won't reflect it until the civ layer is rebuilt -- which as
	## of SG-02 is a button in this dock (Settlements ▸ Recompute), not a
	## full regenerate, so the hint names it.
	app.set_status("hint",
		"Settlement placed -- provinces/trade/roads still predate it. Settlements ▸ Recompute civilisation catches them up.",
		"text_ghost")
	if _active_civ_tool == "settlement":
		_tool_options_settlement()

## Repopulates `map_overlay.gd`'s settlement layer without the full
## `ViewportHost.refresh()` this same data normally goes through after a
## generate -- that call also runs `reset_view()` (recentres/rezooms the
## camera), which would be actively hostile here and worse for Territory
## (`_commit_territory` below calls this too, and a camera snap on every
## paint commit would be disorienting mid-session). `viewport.overlay` is a
## public field (`ViewportHost.overlay: Control`) for exactly this -- the
## same call `refresh()` itself makes for civ data, just without the camera
## reset wrapped around it.
func _refresh_civ_data() -> void:
	var g := bridge.grid_size()
	app.viewport.overlay.set_civ_data(bridge.settlements(), bridge.roads(),
		bridge.sea_routes(), g.x, g.y)
	## Ruling IF: a place renamed or added here has its name row at once (`WorldGen.sync_pin_name`), so the pins re-read
	## the rows with the roster; otherwise the renamed pin draws its record's name, unpickable, until the next labelling pass.
	app.viewport.overlay.set_settlement_names(bridge.settlement_name_rows())
	## Ruling LC item 28: the pins' colour table, one entry per faction, goes with the places that index it. A picked
	## colour never reached the pins, and a place moved into an added faction drew a fallback colour.
	app.viewport.refresh_faction_colors()
	## Ruling FQ: a place edit can change a town's size and so its stretched box (`ViewportHost.refresh_urban_boxes`).
	if app.viewport.has_method("refresh_urban_boxes"):
		app.viewport.refresh_urban_boxes()
	## The Timeline's per-pin marks follow the same year the filter above did.
	_tl_push_marks()
	## The faith-divergence layer's second input, pushed here rather than at
	## the one place that runs the diffusion.
	##
	## `map_overlay.gd` compares a settlement's plurality against its faction's
	## state religion, and the settlement half arrives in the call above. If
	## the roster half were only pushed on a run, a religion edit made *after*
	## a run would leave the map ringing against the old roster while CIVIL >
	## Religion counted against the new one -- two surfaces disagreeing over
	## one fact. Every path that refreshes the pins now refreshes both halves,
	## which is the same "cover every input, not the one you edited" rule the
	## engine's own `belief_key` was rewritten for.
	app.viewport.overlay.set_faction_religions(_religion_faction_column("religion"))
	## SP-4: the left-dock Timeline's year pills land here, not on
	## `timeline_changed`, and a conflict's `active` is keyed to that year.
	refresh_conflicts()

## The shell's `timeline_changed` -- the strip's scrub, its transport, and every
## other cursor move, CIVIL's own since PC-2 (`_tl_goto_year` is a caller of the one writer). Before
## 2026-09-28 only CIVIL's own pills did this for *Exist only*. All three filters are marks on the whole rosters, so
## the push is all a move needs; it must not re-run `_refresh_civ_data`, which drops every cached town layout.
func _tl_on_cursor_moved() -> void:
	if app == null or app.viewport == null:
		return
	## Our own move (`_tl_goto_year`) does all of this itself, in full, after the writer returns.
	if _tl_own_move:
		return
	## PC-2: the territory texture follows the claims the engine loaded, whichever surface moved
	## the year. Only when the loaded year changed -- `civ_goto_year` reloads the territory from
	## a recorded year's snapshot only on crossing one, and a texture rebuild per playback tick
	## would pay for nothing. Before PC-2 only CIVIL's own pills repainted it, so a strip scrub
	## across a recorded year left the claims drawn for the old one.
	var terr: Dictionary = bridge.get_civ_territory_year()
	var terr_key: Variant = int(terr["year"]) if terr.has("year") else null
	if terr_key != _tl_last_territory_year:
		_tl_last_territory_year = terr_key
		_tl_refresh_territory_view()
	_tl_push_marks()
	## CIVIL > Timeline's pills and "Active year" show the year, so they redraw when the year was
	## moved from anywhere else (T2). Skipped for our own moves (their callers rebuild), while the
	## body is not on screen (a rebuild per strip playback tick would be wasted), and coalesced
	## to one deferred call so a burst of ticks rebuilds once.
	if not _tl_own_move and _tl_body != null and is_instance_valid(_tl_body) \
			and _tl_body.is_visible_in_tree() and not _tl_rebuild_queued:
		_tl_rebuild_queued = true
		_tl_rebuild_deferred.call_deferred()

## The deferred half of `_tl_on_cursor_moved()`'s pill redraw; clears the queue flag first so a
## move landing during the rebuild queues another rather than being swallowed.
func _tl_rebuild_deferred() -> void:
	_tl_rebuild_queued = false
	if _tl_body != null and is_instance_valid(_tl_body) and _tl_body.is_visible_in_tree():
		_rebuild_timeline()

## True while `_tl_goto_year()` is inside the writer, so `_tl_on_cursor_moved()` does not rebuild
## the Timeline body under the caller that is about to rebuild it (or under a slider mid-drag).
var _tl_own_move := false
## True between `_tl_on_cursor_moved()` queueing a pill redraw and it running.
var _tl_rebuild_queued := false
## The recorded year the territory texture was last repainted for (`get_civ_territory_year()`'s
## `year`), or `null` when the claims did not come from one -- not a year-shaped stand-in, because
## `get_civ_territory_year()` answers `{}` for "none" and any int is a real year.
var _tl_last_territory_year: Variant = null

## Pushes the Timeline's *Exist only* set and its *Highlight new* and *Ghost removed* marks to the map
## (`map_overlay.gd::set_timeline_marks`), closing `GUI_GAP_REGISTER.md` CV-03
## and `TIMELINE_SCOPE.md` success criterion 5.
##
## Each toggle contributes only when it is on, so the overlay is handed exactly
## what to draw and holds no toggle state of its own. The added tids are the
## cursor year's `civ_year_diff().added` (settlement and way tids alike -- the
## overlay matches each against its own layer); the ghosts are
## `civ_year_diff_removed()` and `civ_year_diff_removed_ways()`, the removed
## settlements and ways read from the PREVIOUS recorded year's snapshot,
## because a removed place or way may not exist live.
##
## *Exist only* (`civ_year_diff().present`, settlement and way tids alike) goes as a set beside the WHOLE rosters
## `_refresh_civ_data` pushes, never as shortened rosters: a row's position is its id for every click and layout
## (`map_overlay.gd::_tl_present`). An empty `present` shows every row, as it always did.
##
## Clears every mark with no recorded years: with nothing to diff there is nothing true to mark, and `present`
## would be empty. Must be called on
## every cursor move and world change -- `_refresh_civ_data`,
## `_rebuild_timeline` and `_tl_on_cursor_moved` all do -- because the overlay
## keeps the last marks until told otherwise.
func _tl_push_marks() -> void:
	if app == null or app.viewport == null or app.viewport.overlay == null:
		return
	if not app.viewport.overlay.has_method("set_timeline_marks"):
		return
	var added := PackedInt64Array()
	var ghosts: Array = []
	var ghost_ways: Array = []
	var present := PackedInt64Array()
	if (_tl_filter_highlight or _tl_filter_ghost or _tl_filter_exist_only) and not _tl_years().is_empty():
		var year := bridge.get_civ_year()
		if _tl_filter_exist_only:
			present = bridge.civ_year_diff(year).get("present", PackedInt64Array())
		if _tl_filter_highlight:
			added = bridge.civ_year_diff(year).get("added", PackedInt64Array())
		if _tl_filter_ghost:
			ghosts = bridge.civ_year_diff_removed(year)
			ghost_ways = bridge.civ_year_diff_removed_ways(year)
	app.viewport.overlay.set_timeline_marks(added, ghosts, ghost_ways, present)

## §4.5.3's Territory options row: `CIVIL · TERRITORY` · faction · radius ·
## add/subtract · a live stats readout · Commit/Discard. No "respect
## coastlines" toggle: `civ_territory_paint_at` (`civ_tools_bridge::CivTools
## ::paint_at`) always pushes an ungated circular dab (`PaintStamp::
## ungated`) with no coastline mask behind it, so there is nothing to wire a
## toggle to -- the same disclosed-gap treatment this file already gives
## Settlement's missing pick-radius control above.
##
## The stats readout (`civ_faction_territory_stats`) reads the COMMITTED
## `civ.territory`, not the in-progress draft (`CivTools::paint_at` only
## touches `territory_draft`, baked in on `commit()` -- that module's own
## doc comment) -- so like Paint's own painted-cell counts (`world_workspace
## .gd`'s `_build_paint`), this is only "live" per commit, not per dab. Same
## reason there is no live preview texture here either: nothing in `civ_
## tools_bridge.rs`/`lib.rs` builds one for Territory (checked against every
## `civ_*` `#[func]` in `lib.rs` -- `build_sculpt_preview_texture`/`build_
## paint_preview_texture` exist, no Territory equivalent does).
func _tool_options_territory() -> void:
	app.set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, "CIVIL · TERRITORY")
		_faction_choice(row, _territory_faction, func(fid: int):
			_territory_faction = fid
			## Unlike Radius/Mode just below, a faction re-pick changes
			## WHICH faction's stats this dock's own right-dock companion
			## is showing -- `right_dock.gd`'s `TOOL_TERR` section keeps no
			## state of its own, so it has to be told.
			if app.right_dock_ctrl.has_method("show_territory"):
				app.right_dock_ctrl.show_territory(fid))
		DccWidgets.slider(row, "Radius", 1.0, 20.0, 1.0, _territory_radius, " c",
			func(v: float): _territory_radius = v)
		DccWidgets.choice(row, "Mode", ["Add", "Subtract (⇧)"], 1 if _territory_subtract else 0,
			func(i: int): _territory_subtract = (i == 1))
		var stats := bridge.civ_faction_territory_stats(_territory_faction)
		if not stats.is_empty():
			## `format_area`, not `format`: the linear factor squared. 100 km²
			## is 38.6 mi², not 62.1. Cells and contested cells are counts and
			## carry no unit, so only the middle term moves.
			row.add_child(DccTheme.mono_label(
				"%d cells · %s · %d contested" % [
					int(stats.get("claimed_cells", 0)),
					DccUnits.format_area(float(stats.get("area_km2", 0.0))),
					int(stats.get("contested_cells", 0))],
				"text_dim", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
		DccWidgets.action(row, "✓ Commit", _commit_territory, true)
		DccWidgets.action(row, "Discard", _discard_territory)
	)

## Paints on every drag sample (§4.5.3: "Drag paints the armed faction's
## claim"). ⇧ is a momentary modifier ORed with the Mode choice's own
## Subtract state, not a replacement for it -- matching Paint's own "⇧
## erases" precedent (`world_workspace.gd`'s `_paint_apply_dab`).
func _territory_drag(gx: float, gy: float) -> void:
	var subtract := _territory_subtract or Input.is_key_pressed(KEY_SHIFT)
	## `false` is "nothing staged". Today the faction picker offers only roster
	## ids, so the one refusal a user could meet is unreachable from here; the
	## hint is for the day an id arrives from somewhere else, and says the same
	## as the lasso's `-1` below. Only for an out-of-range id: a `false` for
	## "no world yet" is not this faction's fault and would be the wrong words.
	var staged := bridge.civ_territory_paint_at(gx, gy, _territory_faction, _territory_radius, subtract)
	if not staged and not subtract and (_territory_faction < 0 or _territory_faction > 255):
		app.set_status("hint", "Faction %d cannot be painted -- territory holds ids 0 to 255. Nothing assigned." % _territory_faction, "accent")

## ✓ Commit of the Territory brush and of the lasso: `civ_territory_commit()`, a direct territory-texture write (no camera reset), then the right dock's
## Territory section (appended, never replacing a selection). Provinces and trade are not recomputed here; the status line says so.
func _commit_territory() -> void:
	bridge.civ_territory_commit()
	## Same reasoning as `_refresh_civ_data()`'s own doc comment: the direct
	## write `ViewportHost.refresh()` itself would make for the territory,
	## without that call's camera-resetting side effects.
	app.viewport.refresh_territory()
	## §4.5.3's own right-dock column: "Faction inspector with live area,
	## claimed-cell count, and contested-cell warning." **This used to pin
	## `show_faction()` instead**, with a comment explaining `right_dock.gd`'s
	## real Territory panel "is explicitly not this pass's to change" --
	## true when that sentence was written; `right_dock.gd`'s `TOOL_TERR`
	## section (`05-right-dock-and-bars.md` §1.12) now exists and is the exact
	## live cells/area/contested reading that comment was waiting for, so this
	## points at it instead. `civ_faction_territory_stats` is unchanged --
	## this dock's own tool-options row above still reads it too.
	##
	## **This no longer takes the right dock away from a selection.** Under the
	## owner's 2026-09-03 ruling (`LARGE_ITEM_RULINGS.md`: "Selection wins; the
	## tool appends a section") `show_territory()` appends the Territory section
	## and leaves whatever was selected in place, so committing a claim while a
	## settlement is open adds the stats under it rather than replacing it.
	app.right_dock_ctrl.show_territory(_territory_faction)
	app.set_status("hint",
		"Territory committed -- provinces/trade were computed before this edit.", "text_ghost")
	_refresh_territory_options()

## Discard of the brush or lasso draft: `civ_territory_discard()` drops uncommitted dabs, then redraws the options row and the right dock's Territory stats. Committed claims are untouched.
func _discard_territory() -> void:
	bridge.civ_territory_discard()
	_refresh_territory_options()
	## Discard only touches the draft (`civ_territory_discard`'s own doc);
	## the committed stats the `TOOL_TERR` section reads are unaffected, but re-announcing
	## costs nothing and keeps this symmetric with commit and arm above.
	if app.right_dock_ctrl.has_method("show_territory"):
		app.right_dock_ctrl.show_territory(_territory_faction)

## Redraws whichever territory options row is armed (brush or lasso); does nothing for any other tool.
func _refresh_territory_options() -> void:
	match _active_civ_tool:
		"territory": _tool_options_territory()
		"territory_lasso": _tool_options_lasso()

# -- Territory lasso -----------------------------------------------------

## The owner's 2026-09-23 request: assign an area to a faction by drawing a
## polygon round it. A second INPUT for the brush's backend, not a second
## backend -- `civ_territory_paint_polygon` stages the ring's interior as one
## masked `PaintStamp` in the same draft a brush dab goes to, and ✓ Commit is
## `_commit_territory()` itself. So the faction, Add/Subtract, the stats and
## the commit/rebase/subtract-restores-the-base semantics are the brush's,
## unmodified. Faction-level only: provinces are regenerated from territory
## by `civ_generate_provinces` and have no hand-assignable state to paint.
func _tool_options_lasso() -> void:
	app.set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, "CIVIL · TERRITORY LASSO")
		_faction_choice(row, _territory_faction, func(fid: int):
			_territory_faction = fid
			if app.right_dock_ctrl.has_method("show_territory"):
				app.right_dock_ctrl.show_territory(fid))
		DccWidgets.choice(row, "Mode", ["Add", "Subtract"], 1 if _territory_subtract else 0,
			func(i: int): _territory_subtract = (i == 1))
		var n := _lasso_points.size()
		row.add_child(DccTheme.mono_label(
			"%d vertices · click to add, ⌫ drop last, Esc clear" % n if n > 0
				else "click the map to place the first vertex",
			"text_dim", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
		DccWidgets.action(row, "✓ Commit", _lasso_commit, true)
		DccWidgets.action(row, "Discard", _lasso_discard)
	)

## Redraws the lasso ring preview (closed once there are three vertices) and its options row. Display only.
func _lasso_redraw() -> void:
	var ring := _lasso_points.duplicate()
	if ring.size() >= 3:
		ring.append(ring[0])
	app.viewport.tool_overlay.set_path_preview(ring)
	_tool_options_lasso()

## Map click while the Territory lasso is armed: appends a vertex and redraws. Nothing is staged until `_lasso_commit`.
func _lasso_click(gx: float, gy: float) -> void:
	_lasso_points.append(Vector2(gx, gy))
	_lasso_redraw()

## Options-row Undo: removes the last lasso vertex (no-op when empty) and redraws.
func _lasso_drop_last() -> void:
	if not _lasso_points.is_empty():
		_lasso_points.remove_at(_lasso_points.size() - 1)
	_lasso_redraw()

## Empties the lasso ring and redraws. Does not touch the staged brush draft.
func _lasso_clear() -> void:
	_lasso_points = PackedVector2Array()
	_lasso_redraw()

## Stages the ring and commits in one step. A pending brush draft commits with
## it -- one draft, one Commit, exactly as the brush's own button behaves.
func _lasso_commit() -> void:
	if _lasso_points.size() < 3:
		app.set_status("hint", "Territory lasso needs at least three vertices.", "text_ghost")
		return
	var staged := bridge.civ_territory_paint_polygon(_lasso_points, _territory_faction, _territory_subtract)
	_lasso_clear()
	## `-1` is the engine refusing the faction id (outside 0..255, which the
	## territory layer cannot hold), not an empty ring -- nothing was staged.
	if staged < 0:
		app.set_status("hint", "Faction %d cannot be painted -- territory holds ids 0 to 255. Nothing assigned." % _territory_faction, "accent")
		return
	if staged == 0:
		app.set_status("hint", "That ring encloses no cell centre -- nothing assigned.", "text_ghost")
		return
	_commit_territory()

## Options-row Discard: clears the ring, then also calls `_discard_territory()`, so a pending brush draft is dropped with it.
func _lasso_discard() -> void:
	_lasso_points = PackedVector2Array()
	app.viewport.tool_overlay.set_path_preview(_lasso_points)
	_discard_territory()


# -- Settlements --------------------------------------------------------

## Ruling L CIVIL ▸ POPULATE (`left_rail_tree_resorted.md` L144-148; v3's
## CIVIL ▸ CIVILIZATIONS, renamed): *"Auto-populate world · Clear places &
## routes · + Placement model"* -- the world-scale act of putting people on a
## map, which v3 lifts out of Settlements (a browser over the result) and gives
## its own category, first on the rail.
##
## Its Populate section is `_build_settlement_gaps`'s content, built into
## `_populate_body` so `_rebuild_readouts()` can refill it. **This category
## used to build a second copy of that section, and of Diagnostics, at boot**,
## which nothing ever refilled -- the "independent rebuilds" L346 removes. The
## placement model's own dials are in File ▸ New world ▸ Generation, and the
## note says where.
##
## **Built open again, and the floor.** L144 makes Populate "the tab's
## default-open floor" and L162 says Landmarks is "no longer the default-open
## category", so the `true` moved back here from `_build_landmarks()` and
## `floor_category()` names Populate. The category CIVIL opens with and the one
## every fall-back lands on stay the same one, which is what
## `04-left-dock.md` §6's Landmarks floor was protecting.
func _build_civilizations() -> void:
	var cat := DccWidgets.category(self, "Populate", categories, true)
	DccWidgets.note(DccWidgets.section(cat, "How people get placed"),
		"Settlement placement is not a separate pass: "
		+ "civilisation is worked out while the world generates, reading the finished "
		+ "terrain, climate and biome fields. So the act v3 draws here is "
		+ "the WORLD dock ▸ Generate, and what is tunable is the placement model -- "
		+ "biome carrying-capacity, the imperial-seat tier, village seeding, "
		+ "urban layouts and the recovery phase -- which lives in File ▸ New "
		+ "world ▸ Generation because it is a creation-time choice.")
	var newworld := DccWidgets.action(cat, "Placement model → File ▸ New world…",
		func(): app.open_new_world())
	newworld.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_populate_body = VBoxContainer.new()
	_populate_body.add_theme_constant_override("separation", 0)
	_populate_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cat.add_child(_populate_body)
	_build_settlement_gaps(_populate_body)

## v3 CIVIL ▸ FACTIONS. The roster is the writable half (add/remove/edit,
## CV-07) and the province tally below it is the derived half.
##
## v3 also puts *identity colour* here, and marks it authoritative: "how it
## paints -- tint, opacity, border width -- is CARTO". That split is designed
## and not built on either side; the note says so rather than offering a
## colour picker nothing reads.
func _build_factions() -> void:
	_factions_body = DccWidgets.category(self, "Factions", categories)
	_fill_factions(_factions_body)

## CIVIL ▸ Factions ▸ Open factions…: opens the Factions window on the current faction when the one
## selection names one (`DccApp.current_faction()`, PC-1: the selected faction, or the holder of a
## selected settlement), and otherwise exactly as before -- on the last faction viewed.
## `PC_SHELL_PROPOSAL.md` §3.6 ("Opening on the right subject", finding W6) lists this row beside
## Records ▸ Factions… and Story ▸ Faction history…, which `DccMenus._open_factions()` already
## routes this way. `-1` is `open_faction_roster()`'s own documented "none" (it then reopens on the
## last faction viewed), never a guessed id, so an empty selection changes nothing. Looked up through
## `has_method` the way `DccMenus._host_has()` does, so a host without PC-1 keeps the old call.
func _open_roster_on_current() -> void:
	var fid := -1
	if app.has_method("current_faction"):
		fid = int(app.current_faction())
	app.open_faction_roster(fid)

## Fills CIVIL ▸ Factions: the door to the Factions hub (`open_faction_roster`), the Settlement types library door and a by-province-count list whose rows
## open the hub's Territory tab. Faction colour editing lives in the hub, not here; this must never write or tint a faction colour.
func _fill_factions(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Roster")
	## FH-1 (`FACTION_HUB_DESIGN.md` §4): the first row of the category is the
	## one door into the Factions hub, relabelled from "Faction roster…". Same
	## call, no faction and no tab: it reopens on the last-selected faction and
	## the tab last used this session. FH-2 (2026-10-05) retired the Culture
	## profiles… row: its content is the Identity tab's Culture profile card.
	## The Settlement types… row below stays as the library door: FH-3 moved the
	## per-faction default into the hub's Identity tab and left only the library here.
	var roster_btn := DccWidgets.action(sec, "Open factions…", _open_roster_on_current, true)
	DccWidgets.as_command(roster_btn, "open_factions")
	roster_btn.tooltip_text = "The Factions window (the reference's Faction Roster, grown into tabs): world overview, per-faction cards, and the inspector (name / culture / religion / government / ag-tech, procedural banner, Territory fit, settlement sublist), plus add and remove faction."

	## `lazy-riding-piglet.md` Batch D, artboard 1f. Beside the roster because the
	## library feeds it: a faction's default type is chosen on the hub's Identity
	## tab (FH-3) from the types this window authors.
	var types_btn := DccWidgets.action(sec, "Settlement types…", func(): app.open_settlement_types())
	DccWidgets.as_command(types_btn, "settlement_types")
	types_btn.tooltip_text = "Named bundles (kind, specialisation, traits, walls, age policy) the settlement tool applies on drop. Each faction's default type is picked in Factions > Identity. A faction left on None behaves exactly as today."

	_fill_city_states(parent)

	var provinces := bridge.provinces()
	var settlements := bridge.settlements()
	if provinces.is_empty():
		DccWidgets.note(sec, "No provinces -- generate a world first.")
	else:
		var by_faction := {}
		for p in provinces:
			var d: Dictionary = p
			var f := int(d.get("faction", 0))
			if not by_faction.has(f):
				by_faction[f] = []
			by_faction[f].append(d)
		var factions: Array = by_faction.keys()
		factions.sort()
		var roster := DccWidgets.group(sec, "By province count")
		for f in factions:
			var provs: Array = by_faction[f]
			var cap_name := "—"
			if not provs.is_empty():
				var cap_idx := int((provs[0] as Dictionary).get("capital_settlement_index", -1))
				if cap_idx >= 0 and cap_idx < settlements.size():
					cap_name = String((settlements[cap_idx] as Dictionary).get("name", "—"))
			var text := "Faction %d -- %d provinces, capital %s" % [f, provs.size(), cap_name]
			## FH-4: the row is a link into the faction hub's Territory tab (where
			## this faction's provinces are listed in full), no longer the right
			## dock's faction card -- the dock card has its own route to the hub.
			var b := DccWidgets.action(roster, text, func(): app.open_faction_roster(f, "territory"))
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.tooltip_text = "Open this faction's Territory tab in the faction hub."

	## FH-9 (`FACTION_HUB_DESIGN.md`): this category used to carry three more
	## sections, all of which the Factions hub now carries and which were removed
	## rather than kept as a second copy:
	## - **Identity colour** (CV-21): the colour picker is the hub's Identity tab's
	##   first row; the "how heavily it paints -> Cartography > Feature style" link
	##   and the faction-emblem "not built" note moved to that tab
	##   (`PaintLink`, `EmblemNotBuilt`).
	## - **Linked notes** (CV-22): the hub's History tab lists the selected
	##   faction's notes with the same `vault_entity_summary` and `app.open_vault`
	##   (`HistoryVault`, `HistoryVaultOpen`), and carries the "what Cartalith
	##   fills in" prose (`HistoryVaultFillNote`).
	## - **Not built**: that was the emblem note, above.
	## What stays is what the hub does not carry: the Settlement types library door
	## and the by-province tally.

## Ruling HX (2026-11-24): CIVIL ▸ Factions ▸ City-states. One row per city-state seat (`bridge.civ_spheres()`, the read
## Inspect's `Sphere` row already uses, minor seats of Ruling HK included): name, population, aligned places and sphere
## size. Pressing a row selects the seat (Inspect, and the map's pin) and moves the view to it; the button under it is
## "Make this sphere a faction" (`app.promote_sphere`: `civ_promote_sphere`, one undo step, which refills this section
## through `polity_moved`). With `civ.city_states` off (a world opened from before it existed) the section says so and
## names the switch, rather than listing nothing. Reads the engine and writes nothing itself.
func _fill_city_states(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "City-states")
	if not bridge.has_world:
		DccWidgets.note(sec, "No world generated yet.")
		return
	if bridge.param_get("civ.city_states") != true:
		DccWidgets.note(sec, "City-states are off for this world (an older save made before they existed). Turn on Generation rules > City-states with spheres of influence to read them; the world is not regenerated.")
		return
	var seats: Array = bridge.civ_spheres().get("seats", [])
	if seats.is_empty():
		DccWidgets.note(sec, "No city-states: no unclaimed settlement is large enough to hold a sphere.")
		return
	seats = DccWidgets.largest_first(seats, func(d: Dictionary) -> int: return int(d.get("population", 0)))
	var settlements := bridge.settlements()
	for k in seats.size():
		var d: Dictionary = seats[k]
		var idx := int(d.get("index", -1))
		var n := (d.get("members", PackedInt64Array()) as PackedInt64Array).size()
		## The engine's `population` is the settlement's own `pop`; a minor seat (Ruling HK) can be a hamlet whose pop is 0, i.e.
		## "no figure" -- shown as a dash, never as the plausible value 0 (MISTAKES: no value must not look like a value).
		var pop := int(d.get("population", 0))
		var pop_text := ("pop %d" % pop) if pop > 0 else "pop --"
		var text := "%s -- %s, %d aligned, sphere %d km²" % [String(d.get("name", "?")), pop_text, n, int(round(float(d.get("km2", 0.0))))]
		var row := DccWidgets.action(sec, text, func() -> void:
			if idx >= 0:
				app.select("settlement", idx)
				if idx < settlements.size():
					var st: Dictionary = settlements[idx]
					app.viewport.move_view_to(float(int(st.get("x", 0))), float(int(st.get("y", 0)))))
		row.name = "CityStateRow%d" % k
		row.alignment = HORIZONTAL_ALIGNMENT_LEFT
		row.disabled = idx < 0
		row.tooltip_text = "Select this city-state and show it on the map. Its sphere of influence holds the unclaimed land around it; the %d aligned places are not a faction until you make one." % n
		var mk := DccWidgets.action(sec, "Make this sphere a faction", func() -> void: app.promote_sphere(idx))
		mk.name = "CityStatePromote%d" % k
		mk.disabled = idx < 0
		mk.tooltip_text = "Make %s and its %d aligned places a new faction, with the sphere's land. Edit > Undo unmakes it." % [String(d.get("name", "?")), n]

## v3 CIVIL ▸ TERRITORIES: recompute, provinces, the territory brush, and the
## linked notes for the two entity kinds a territory is made of.
func _build_territories() -> void:
	_territories_body = DccWidgets.category(self, "Territories", categories)
	_fill_territories(_territories_body)

## Fills CIVIL ▸ Territories: Recompute (Recalculate and Generate provinces both run `_recompute_civ`; Clear territory confirms first), Borders & influence,
## province knowledge rows and the Not-built note. Writes only via those buttons; nothing here repaints on its own.
func _fill_territories(parent: Control) -> void:
	## **Two of these rows stopped being gaps when SG-02 shipped and nobody
	## moved them** (found 2026-08-24 by driving the dock rather than reading
	## it). Both tooltips asserted, in the shipped build, that no `#[func]`
	## re-runs territory or provinces -- and `civ_recompute()` re-derives
	## *both*. They are shortcuts onto that one call now, exactly the shape the
	## bake pass used for the tool-options bar's dead copy of "Bake ALL levels":
	## one owner of the action, two ways in, no second implementation to drift.
	var pol := DccWidgets.section(parent, "Recompute")
	var recalc := DccWidgets.action(pol, "Recalculate territories", _recompute_civ)
	DccWidgets.as_command(recalc, "recalculate_territories")
	recalc.disabled = not bridge.has_world
	recalc.tooltip_text = ("The reference's territory recompute. Runs Settlements ▸ Recompute "
		+ "civilisation, which re-derives the whole civ layer downstream of the settlement "
		+ "list — territory included — against the current terrain and the current settlements, "
		+ "hand-dropped and hand-edited ones kept. It does NOT re-place settlements; only "
		+ "Generate does that. Painting a claim by hand stays available too — the Territory "
		+ "tool in %s." % DccWidgets.tools_home())
	var gen_prov := DccWidgets.action(pol, "Generate provinces", _recompute_civ)
	DccWidgets.as_command(gen_prov, "generate_provinces")
	gen_prov.disabled = not bridge.has_world
	gen_prov.tooltip_text = ("The original's province generator. Same one call: Recompute "
		+ "civilisation rebuilds the province partition and reports how many it produced. "
		+ "Their map tint is a separate switch — Cartography ▸ Political display.")
	DccWidgets.note(pol,
		"The Territory brush is in %s; arming it" % DccWidgets.tools_home()
		+ " puts the radius in the tool options bar.")

	_build_influence(parent)

	_fill_knowledge(parent, bridge.provinces())

	## Wired 2026-09-02 (`LARGE_ITEM_RULINGS.md`'s civ-authoring ruling, stage
	## 5 of 5). It sat disabled in "Not built" saying "there is no
	## civ_clear_territory #[func], so there is no way to leave the claim map
	## empty"; there is one now, so the control moves into the Recompute
	## section beside the two buttons that rebuild what it empties, rather than
	## staying in a section named for what it no longer is.
	##
	## Destructive and irreversible, so it confirms first
	## (`_confirm_destructive`) -- the same shape the timeline's own overwrite
	## guard uses, and the reference's own handler does exactly this
	## (`if(civTerritory && civTerritory.some(...) && !confirm(...)) return;`,
	## reference 26665), skipping the prompt when there is nothing to lose.
	var clear_ter := DccWidgets.action(pol, "Clear territory", _clear_territory)
	DccWidgets.as_command(clear_ter, "clear_territory")
	clear_ter.disabled = not bridge.has_world
	## The computed borders come from the engine's `assign_territory`.
	clear_ter.tooltip_text = ("Empties the claim map: both the computed borders "
		+ "derived from the capitals and every dab of hand-painted territory, plus the provinces "
		+ "cut out of them. Settlements, roads and the timeline are untouched.\n\n"
		+ "Not undoable. Recalculate territories re-derives the computed borders from the "
		+ "capitals; erased paint is gone for good.")

	var gaps := DccWidgets.section(parent, "Not built")
	## `GUI_GAP_REGISTER.md` §42's Not-built anatomy: the noun, the blocker
	## named specifically, and what does exist instead.
	## Rewritten 2026-09-24 (`ALIGNMENT_AUDIT.md` B13): it said the timeline
	## holds no per-year ownership grid. `TimelineSnapshot::territory` is a
	## `TerritoryFrame` per recorded year, and `civ_goto_year` loads it when the
	## Timeline cursor moves. What this panel lacks is a history readout of its
	## own (GUI_GAP_REGISTER.md CV-23's third quantity).
	DccWidgets.note(gaps,
		"An occupation history in this panel\n"
		+ "The Timeline records each year's borders along with its settlements, "
		+ "and moving its cursor to a recorded year shows that year's territory. "
		+ "This panel reads the present year only; it has no summary of who held "
		+ "each place over time.\n"
		+ "Borders, claims and influence at the present year are built: "
		+ "Borders & influence, above.")

## `GUI_GAP_REGISTER.md` **CV-23**: borders, claims and influence as three
## separate quantities rather than one plurality-owner-per-cell grid.
##
## **Behind a button, and that is the design, not a shortcut.** The influence
## field is not stored anywhere: `CivData` keeps only `assign_territory`'s
## `i32` owner grid, because a per-cell influence field is 16 bytes a cell --
## 1.07 GB at this port's 8192² ceiling, the same objection `civ_continents`
## already records. So the engine rebuilds it on demand, reads it, and drops
## it, exactly the way `wildlife_regions` works. Refilling this section on
## every dock rebuild would run one Dijkstra per capital each time a place is
## renamed; asking for it is the honest surface for a computation that costs
## something.
func _build_influence(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Borders & influence")
	var run := DccWidgets.action(sec, "Analyse contested borders", _analyse_influence)
	DccWidgets.as_command(run, "analyse_contested_borders")
	run.disabled = not bridge.has_world
	run.tooltip_text = ("Rebuilds the cost-distance influence field the territory pass computes "
		+ "and discards, and reports it three ways: how far each faction's capitals actually "
		+ "reach (influence), which rival comes closest to every cell (claims), and which pairs "
		+ "of factions genuinely meet and how evenly (borders). Nothing is retained -- the field "
		+ "is dropped before the numbers come back, and the reading reports what it cost. "
		+ "The map view of the same field is Layers ▸ Civilization ▸ Contested borders.")
	_influence_body = VBoxContainer.new()
	_influence_body.add_theme_constant_override("separation", 4)
	_influence_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(_influence_body)
	DccWidgets.note(_influence_body,
		"Not run yet. The same field draws as a map layer under "
		+ "Layers ▸ Civilization ▸ Contested borders.")

## "Analyse contested borders" button: calls `civ_territory_influence()` on demand and prints owned and frontier cells and the cost of the call.
## An empty dictionary means no analysis (no capitals, or a save without its rasters), not zero contested cells; the note says so. Retains nothing.
func _analyse_influence() -> void:
	if _influence_body == null or not is_instance_valid(_influence_body):
		return
	_clear_body(_influence_body)
	var d := bridge.civ_territory_influence()
	if d.is_empty():
		DccWidgets.note(_influence_body,
			"No territory to analyse. Either this world has no capitals to project "
			+ "territory from, or it was opened from a save without its hydrology and tectonic rasters (a legacy .zip, or a project saved before 2026-09-24): "
			+ "the analysis needs the terrain behind the borders, which such a save does "
			+ "not carry even though it keeps its borders and settlements. " + EngineBridge.REGENERATE_KEEPS_NOTE)
		## `civ_territory_influence` returns `{}` whenever `sample_refs()` is None,
		## i.e. on a `WorldSource::Loaded` world. Since Ruling AR (2026-09-24) a
		## project saved with its substrate reopens complete and answers here;
		## the old "every loaded save carries no civilisation layer" was false
		## for any project.
		return
	var owned := int(d.get("owned_cells", 0))
	var frontier := int(d.get("contested_cells", 0))
	var pct := (100.0 * float(frontier) / float(owned)) if owned > 0 else 0.0
	var margin := int(round(100.0 * (1.0 - float(d.get("frontier_threshold", 0.88)))))
	var head := "%s owned land cells; %s of them (%.1f%%) sit on a frontier -- a rival faction reaches them within %d%% of the owner's own effective cost-distance. Mean contest %.3f (0 = uncontested, 1 = evenly split)."
	DccWidgets.note(_influence_body, head % [
		FactionRosterWindow._thousands(owned), FactionRosterWindow._thousands(frontier), pct,
		margin, float(d.get("mean_contested", 0.0))])

	## "By faction", Ruling L L203's own name for it.
	var by_f := DccWidgets.group(_influence_body, "By faction")
	for row in d.get("factions", []):
		var r: Dictionary = row
		DccWidgets.note(by_f, "%s -- %s cells, %s on a frontier; mean reach %.1f, mean contest %.3f"
			% [String(r.get("name", "?")), FactionRosterWindow._thousands(int(r.get("cells", 0))),
				FactionRosterWindow._thousands(int(r.get("frontier_cells", 0))),
				float(r.get("mean_influence", 0.0)), float(r.get("mean_contested", 0.0))])

	var borders: Array = d.get("borders", [])
	var by_b := DccWidgets.group(_influence_body, "Contested borders")
	if borders.is_empty():
		DccWidgets.note(by_b,
			"No two factions meet on this world: every frontier cell's nearest rival is too "
			+ "far to count, or there is only one faction holding ground.")
	else:
		for row in borders:
			var r: Dictionary = row
			DccWidgets.note(by_b, "%s ↔ %s -- %s frontier cells, mean contest %.3f"
				% [String(r.get("a_name", "?")), String(r.get("b_name", "?")),
					FactionRosterWindow._thousands(int(r.get("cells", 0))),
					float(r.get("mean_contested", 0.0))])

	var foot := "Built on demand and dropped: %.1f MB of per-cell working set for this world, at its peak, held for the length of the call and retained nowhere. Four fifths of that is what generating this world's territory already spent."
	DccWidgets.note(_influence_body, foot % (float(d.get("transient_bytes", 0)) / 1048576.0))

## Builds CIVIL ▸ Settlements: recompute section, the refillable roster body, Population, coastal settlements and the vault block. Built once; `_rebuild_readouts()` refills the roster body only.
func _build_settlements() -> void:
	var cat := DccWidgets.category(self, "Settlements", categories)
	## Outside `_settlements_body` on purpose: this section is not a readout
	## of the roster, and `_rebuild_readouts()` -- which the recompute itself
	## triggers -- would otherwise free the label the result was just written
	## to. Being outside also means it exists before a world does, which the
	## roster inside does not (this dock is built once at startup and only
	## refills on a place edit).
	_build_recompute(cat)
	## Everything a place edit or delete invalidates lives under this one
	## node, so `_rebuild_readouts()` can tear down exactly that much --
	## same scoping discipline `_rebuild_timeline` already uses for `_tl_body`.
	_settlements_body = VBoxContainer.new()
	_settlements_body.add_theme_constant_override("separation", 4)
	_settlements_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cat.add_child(_settlements_body)
	_fill_settlements(_settlements_body)
	## v3 folds Population into Settlements ▸ § Properties ▸ Population rather
	## than leaving it a category of its own -- the totals are a fact *about*
	## the roster above, and a category whose whole content is two summary
	## lines was the emptiest row on the rail.
	_build_population(cat)
	## Ruling L L159: *"Coastal settlements [expander] (plain list) ◄ Routes &
	## ways"*. Still `_infra`'s body, refilled by its own `rebuild_readouts()`:
	## a sibling of the two bodies above, never inside one, so neither refill
	## clears the other's rows.
	_infra.build_ports_into(cat)
	_build_settlement_vault(cat)

## Fills the Settlements roster body: counts by tier (`KIND_ORDER`), population estimate, the largest settlements, and per-place rows that pin the right dock.
## With no settlements it prints a note instead of a list. Read-only; edits go through the place editor.
func _fill_settlements(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Roster")
	var settlements := bridge.settlements()
	if settlements.is_empty():
		DccWidgets.note(sec, "No settlements -- generate a world first (WORLD dock ▸ Generate).")
		_build_settlement_diagnostics(parent)
		return

	var counts := {}
	for s in settlements:
		var kind := String((s as Dictionary).get("kind", "?"))
		counts[kind] = int(counts.get(kind, 0)) + 1
	var parts: Array[String] = []
	for kind in KIND_ORDER:
		if counts.has(kind):
			parts.append("%d %s" % [counts[kind], kind if int(counts[kind]) == 1 else KIND_PLURAL[kind]])
	DccWidgets.note(sec, "%d settlements -- %s." % [settlements.size(), ", ".join(parts)])
	_build_pop_estimate(sec)

	var by_pop := DccWidgets.group(sec, "Largest, by population")
	var ranked: Array = []
	for i in range(settlements.size()):
		ranked.append({"index": i, "data": settlements[i]})
	ranked = DccWidgets.largest_first(ranked, func(e): return int(e.data.population))
	for i in range(mini(8, ranked.size())):
		_settlement_row(by_pop, ranked[i].data, ranked[i].index)

	## Diagnostics only: the Populate section that used to open this call is
	## CIVIL ▸ Populate's since Ruling L (`_build_civilizations`).
	_build_settlement_diagnostics(parent)

## `GUI_GAP_REGISTER.md` SG-02's "Recompute now", and the recompute ED-03d
## says a place edit never triggered.
##
## Lives here rather than in a menu because this is the dock that shows what
## goes stale: the roster above it, the Economy and Timeline categories below
## it, and the territory/roads the map draws are all products of the one call
## this button makes. A menu item would have been further from every readout
## it fixes.
##
## Still deliberately always enabled, and now for a *narrower* reason than
## before. The old note here said a greyed-out button would be reporting a
## state the user cannot see, and pointed at SG-01. SG-01 is built (the badge
## below, and the shell's `stale` status slot), so that objection is gone --
## but the button must stay pressable anyway, because "stale" is not the only
## thing it is for: a recompute is also how a user re-derives roads and
## borders after an edit the engine cannot classify, and pressing it with
## nothing stale is a real recompute of the same answer, not an error. What
## the badge changes is that the user now knows *in advance* whether it will
## do anything, which is what greying it out was only a proxy for.
func _build_recompute(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Recompute")
	_recompute_badge = DccWidgets.note(sec, "")
	_refresh_staleness()
	_recompute_btn = DccWidgets.action(sec, "Recompute civilisation", _recompute_civ)
	DccWidgets.as_command(_recompute_btn, "recompute_civilisation")
	var b := _recompute_btn
	b.tooltip_text = ("Re-derives everything downstream of the settlement list against the current "
		+ "terrain: roads, sea lanes, territory, provinces, trade balances and the suitability "
		+ "explanations. The settlements themselves are kept exactly as they are -- including "
		+ "hand-dropped and hand-edited ones, their traits and history, the faction roster and "
		+ "hand-painted territory. It does NOT re-place settlements; sculpt a mountain under a "
		+ "city and the city stays put. Re-placing from terrain is what Generate does.\n\n"
		+ "Seconds, not milliseconds, and it runs on the main thread -- the window will hold "
		+ "still. Measured in a release build: about 1.0 s at 512², 1.6 s at 1024² and 4.2 s at "
		+ "2048², roughly half the cost of a full Generate of the same world. That is why it is "
		+ "a button and not an automatic cascade after every brush stroke.")
	## Where a user looks for a settlement that is no longer on the map.
	RegenerateCards.button(sec, app, bridge)
	_recompute_note = DccWidgets.note(sec,
		"A terrain or place edit leaves the civ layer stale on purpose -- press this when you "
		+ "want roads, territory, provinces and economy to catch up with it.")
	_stale_timer = Timer.new()
	_stale_timer.name = "CivStalenessPoll"
	_stale_timer.wait_time = 1.0
	_stale_timer.timeout.connect(_refresh_staleness)
	sec.add_child(_stale_timer)
	_stale_timer.start()

## SG-01, per-stage rather than per-shell: `civ`'s own entry out of
## `stale_stages()`, said in the vocabulary of the button below it.
##
## Three states, all read from the engine and none of them inferred here: no
## world at all; `civ` absent from the reply, which is genuinely up to date;
## or present, with the graph's own most-upstream reason ("sculpt",
## "carve_fjords", "param:climate.rain_k") or the settlements flag
## ("place_edited") that the graph structurally cannot carry.
func _refresh_staleness() -> void:
	if _recompute_badge == null or not is_instance_valid(_recompute_badge):
		return
	if not bridge.has_world:
		_recompute_badge.text = "No world yet."
		return
	var civ: Dictionary = bridge.stale_stages().get("civ", {})
	if civ.is_empty():
		_recompute_badge.text = "Up to date -- nothing has changed under it since the last recompute."
		return
	var reason := String(civ.get("reason", ""))
	if reason.is_empty():
		reason = String(civ.get("origin", "an edit"))
	var scope := ""
	if int(civ.get("tiles", 0)) > 0:
		scope = " over %d tiles" % int(civ.get("tiles", 0))
	_recompute_badge.text = "Stale%s -- %s. Recompute to catch it up." % [scope, reason]

## The button's own progress affordance. `recompute_civilisation` is a
## synchronous engine call with no progress signal to subscribe to, so the
## honest minimum is to say so before blocking: relabel, disable, then run it
## through `DccApp.busy_run` (2026-10-12), which shows the busy overlay and
## waits two frames so the card and the label both paint before the block. Two
## frames rather than one because a single `process_frame` await returns before
## the redraw has reached the screen on the frame the label changed.
func _recompute_civ() -> void:
	var b := _recompute_btn
	if b != null and is_instance_valid(b):
		b.text = "Recomputing…"
		b.disabled = true
	## Under the busy overlay (`DccApp.busy_run`, 2026-10-12), which owns the two
	## paint frames this used to await itself and hides on every exit. A
	## non-Dictionary result (the call aborted) reads as the refusal branch below.
	var rv: Variant = await app.busy_run("recomputing civilisation…", bridge.civ_recompute)
	var r: Dictionary = rv if rv is Dictionary else {}
	if b != null and is_instance_valid(b):
		b.disabled = false
		b.text = "Recompute civilisation"
	## **The outcome now also reaches the status bar** (2026-09-01).
	## `_recompute_note` lives in CIVIL ▸ Settlements ▸ Recompute, but this
	## same handler is what CIVIL ▸ Territories' own "Recalculate territories"
	## and "Generate provinces" buttons call -- and these are accordion
	## categories, one open at a time, so pressing either of those wrote the
	## only feedback into a panel that was necessarily closed. That included
	## the failure branch: a refusal reported nowhere the presser could see.
	## One line onto a surface that is visible from every category, rather
	## than a second note node per button to keep in sync.
	var outcome := ""
	if not bool(r.get("ok", false)):
		outcome = "Not recomputed. %s" % String(r.get("reason", "Unknown reason."))
	else:
		outcome = ("Recomputed in %.1f s: %d settlements kept, %d ways and %d "
			+ "provinces rebuilt against the current terrain.") % [
			float(r.get("ms", 0.0)) / 1000.0, int(r.get("settlements", 0)),
			int(r.get("ways", 0)), int(r.get("provinces", 0))]
	if _recompute_note != null and is_instance_valid(_recompute_note):
		_recompute_note.text = outcome
	app.set_status("hint", outcome, "text" if bool(r.get("ok", false)) else "accent")
	## Territory and the pins/roads overlay both moved. Same direct writes
	## `_commit_territory` and `_refresh_civ_data` use, for the same reason
	## (no camera reset), and `_on_civ_edited` rebuilds the roster readouts --
	## which is also what puts `_recompute_note` on screen.
	app.viewport.refresh_territory()
	_on_civ_edited()
	## Both SG-01 readouts, immediately rather than up to a second later --
	## the button that just cleared the state is the one place a lagging
	## badge would read as "it didn't work".
	_refresh_staleness()
	if app.has_method("refresh_staleness"):
		app.refresh_staleness()

## One Yes/No gate for the three destructive civ operations, so "confirm
## before an irreversible action" is decided once rather than three times.
##
## `ConfirmationDialog` built by hand and `add_child`ed onto `app`, which is
## this shell's own established pattern (`_tl_show_confirm` above, `app.gd`'s
## `open_storage_locations`, `cartography_workspace.gd`'s
## `_prompt_label_name`).
##
## `skip_when_empty` is the reference's own behaviour, not a shortcut: all
## three of its Clear handlers check whether there is anything to lose first
## and only then call `confirm()`, with the comment "skipped when there's
## nothing to lose, so an empty map's Clear buttons stay instant" (reference
## 26662). A prompt asking permission to delete nothing trains people to
## dismiss prompts.
func _confirm_destructive(title: String, body: String, ok_text: String, skip_when_empty: bool, on_confirm: Callable) -> void:
	if skip_when_empty:
		on_confirm.call()
		return
	## `DccWidgets.confirm()`, and this is the highest-leverage of the sixteen
	## conversions because it is a SHARED helper -- every destructive action in
	## this workspace reaches the phone correctly by this one edit, rather than
	## by sixteen. See `right_dock.gd::_confirm_revert` for what the hand-built
	## form measured as: 29 dp against a 44 dp floor, at desktop scale.
	DccWidgets.confirm(app, title, body, ok_text, on_confirm)

## The reference's Auto-populate world (`#civAutoPopulateBtn`), stage 1 of the
## civ-authoring ruling's five.
##
## Same progress affordance as `_recompute_civ`, and for the same reason:
## `civ_populate` is a synchronous engine call with no progress signal, so the
## honest minimum is to relabel, disable, and run it under the busy overlay
## (`DccApp.busy_run`, which waits the two paint frames), then block.
func _populate_world() -> void:
	_confirm_destructive(
		"Re-place every settlement?",
		"Auto-populate replaces all %d settlement%s, their names, tiers, populations and "
			% [bridge.settlements().size(), "" if bridge.settlements().size() == 1 else "s"]
			+ "per-place notes, and drops the recorded timeline with them.\n\n"
			+ "Faction names and colours, and hand-painted territory, are kept. This cannot be undone.",
		"Re-place",
		bridge.settlements().is_empty(),
		func(): _populate_world_now())

## Runs `bridge.civ_populate()` after the confirm: shows "Populating…", runs it under the busy overlay (`DccApp.busy_run`), reports settlements, ways and provinces
## or the engine's refusal reason, then `_after_civ_layer_replaced()`. Replaces the civ layer; never call it without the confirm.
func _populate_world_now() -> void:
	var b := _populate_btn
	if b != null and is_instance_valid(b):
		b.text = "Populating…"
		b.disabled = true
	## Under the busy overlay, as `_recompute_civ` (2026-10-12).
	var rv: Variant = await app.busy_run("populating world…", bridge.civ_populate)
	var r: Dictionary = rv if rv is Dictionary else {}
	if b != null and is_instance_valid(b):
		b.disabled = false
		b.text = "Auto-populate world"
	var outcome := ""
	if not bool(r.get("ok", false)):
		outcome = "Not populated. %s" % String(r.get("reason", "Unknown reason."))
	else:
		outcome = ("Populated in %.1f s: %d settlements placed, %d ways and %d provinces "
			+ "built around them.") % [
			float(r.get("ms", 0.0)) / 1000.0, int(r.get("settlements", 0)),
			int(r.get("ways", 0)), int(r.get("provinces", 0))]
	if _populate_note != null and is_instance_valid(_populate_note):
		_populate_note.text = outcome
	app.set_status("hint", outcome, "text" if bool(r.get("ok", false)) else "accent")
	_after_civ_layer_replaced()

## F24: `Seed villages`. Under the busy overlay like Auto-populate, then reports how many were added (or
## why none were) in the Populate note and the status bar. Not confirmed: it only adds, and
## `_undo_seed_villages` takes the villages away again.
func _seed_villages() -> void:
	var b := _seed_villages_btn
	if b != null and is_instance_valid(b):
		b.disabled = true
	var rv: Variant = await app.busy_run("seeding villages…", bridge.civ_seed_villages_now)
	var r: Dictionary = rv if rv is Dictionary else {}
	var outcome := ""
	if bool(r.get("ok", false)):
		outcome = "Seeded %d village%s in %.1f s; %d settlements and %d ways now." % [
			int(r.get("added", 0)), "" if int(r.get("added", 0)) == 1 else "s",
			float(r.get("ms", 0.0)) / 1000.0, int(r.get("settlements", 0)), int(r.get("ways", 0))]
	else:
		outcome = "No villages added. %s" % String(r.get("reason", "Unknown reason."))
	if _populate_note != null and is_instance_valid(_populate_note):
		_populate_note.text = outcome
	app.set_status("hint", outcome, "text" if bool(r.get("ok", false)) else "accent")
	if bool(r.get("ok", false)):
		_after_civ_layer_replaced()
	if b != null and is_instance_valid(b):
		b.disabled = false
	if _undo_villages_btn != null and is_instance_valid(_undo_villages_btn):
		_undo_villages_btn.disabled = not bridge.civ_seed_villages_can_undo()

## F24: `Undo village seeding`: removes exactly the villages the last seeding added.
func _undo_seed_villages() -> void:
	var rv: Variant = await app.busy_run("undoing village seeding…", bridge.civ_seed_villages_undo)
	var r: Dictionary = rv if rv is Dictionary else {}
	var outcome := "Removed %d village%s." % [int(r.get("removed", 0)), "" if int(r.get("removed", 0)) == 1 else "s"] 		if bool(r.get("ok", false)) else "Nothing undone. %s" % String(r.get("reason", "Unknown reason."))
	if _populate_note != null and is_instance_valid(_populate_note):
		_populate_note.text = outcome
	app.set_status("hint", outcome, "text" if bool(r.get("ok", false)) else "accent")
	if bool(r.get("ok", false)):
		_after_civ_layer_replaced()
	if _undo_villages_btn != null and is_instance_valid(_undo_villages_btn):
		_undo_villages_btn.disabled = not bridge.civ_seed_villages_can_undo()

## The reference's Clear places & routes (`#civClearPlacesBtn`), stage 4.
func _clear_places() -> void:
	var n := bridge.settlements().size()
	_confirm_destructive(
		"Clear all settlements?",
		"Removes %d settlement%s and every way, sea lane and journey with them, along with "
			% [n, "" if n == 1 else "s"]
			+ "their territory, provinces and the recorded timeline.\n\nThis cannot be undone.",
		"Clear",
		n == 0 and bridge.roads().is_empty(),
		func(): _clear_places_now())

## Runs `bridge.civ_clear_places()` after the confirm: removes settlements, ways, sea lanes and journeys, reports each count, then `_after_civ_layer_replaced()`. Territory is left alone.
func _clear_places_now() -> void:
	var r: Dictionary = bridge.civ_clear_places()
	var outcome := "Cleared %d settlement(s), %d way(s), %d sea lane(s) and %d journey(s)." % [
		int(r.get("settlements", 0)), int(r.get("ways", 0)),
		int(r.get("sea_routes", 0)), int(r.get("journeys", 0))]
	if _populate_note != null and is_instance_valid(_populate_note):
		_populate_note.text = outcome + " Auto-populate builds a new world's worth."
	app.set_status("hint", outcome, "text")
	_after_civ_layer_replaced()

## The reference's Clear territory (`#civClearTerrBtn`), stage 5.
func _clear_territory() -> void:
	_confirm_destructive(
		"Clear all territory?",
		"Empties the claim map: the computed borders and every hand-painted dab, plus the "
			+ "provinces cut out of them. Settlements and roads are untouched.\n\n"
			+ "Recalculate territories re-derives the computed borders; erased paint cannot be "
			+ "recovered.",
		"Clear",
		bridge.provinces().is_empty() and not bridge.has_world,
		func(): _clear_territory_now())

## Runs `bridge.civ_clear_territory()` after the confirm. `cleared_cells` is omitted from the result when the claim grid was unknown, and the status
## then says the count is unknown rather than printing 0.
func _clear_territory_now() -> void:
	var r: Dictionary = bridge.civ_clear_territory()
	## `civ_clear_territory`'s own doc: `cleared_cells` is omitted, not `0`,
	## when the claim grid was not known before the clear (a reopened
	## archive that did not carry one) -- how many cells it cleared is then
	## unknown, never a count of zero.
	var outcome := ("Cleared %d claimed cell(s) -- computed borders and paint both." % int(r["cleared_cells"])) \
		if r.has("cleared_cells") else \
		"Cleared the claim grid -- count unknown, no claim grid was known before the clear. Computed borders and paint both."
	app.set_status("hint", outcome, "text")
	_after_civ_layer_replaced()

## What every stage that replaces or empties the civ layer has to do
## afterwards, in one place rather than four copies: the territory wash and
## the pins/roads overlay both moved, the roster readouts have to rebuild, and
## both SG-01 staleness readouts have to update immediately rather than up to
## a second later -- a button that just changed the world is the one place a
## lagging badge reads as "it didn't work". Lifted verbatim out of
## `_recompute_civ`'s tail, which is where all four lines came from.
func _after_civ_layer_replaced() -> void:
	app.viewport.refresh_territory()
	_on_civ_edited()
	_refresh_staleness()
	if app.has_method("refresh_staleness"):
		app.refresh_staleness()

## `civPopEstimateOut` / `_civAgrarianRegionalTotal` (reference 23516) --
## `PARITY_AUDIT.md` §5 item 7, "the only world-level population sanity
## figure the reference shows", which had no Rust function at all until this
## pass ported one.
##
## Shown beside the settled total on purpose: the number is only useful as a
## comparison, which is exactly how the reference's own readout row uses it.
func _build_pop_estimate(parent: Control) -> void:
	var agr := bridge.civ_agrarian_regional_total()
	if agr.is_empty():
		return
	var sustains := int(agr.get("sustains", 0))
	var settled := int(agr.get("settled", 0))
	var land := int(agr.get("land_km2", 0))
	var pct := (100.0 * float(settled) / float(sustains)) if sustains > 0 else 0.0
	## The two people counts stay `_thousands` (a headcount has no unit); the
	## area follows `Preferences ▸ Units` through `DccUnits.format_area`, which
	## groups thousands the same way with the same separator.
	DccWidgets.note(parent,
		"Land sustains ≈ %s people over %s of land; %s actually live in settlements (%.1f%%). "
		% [FactionRosterWindow._thousands(sustains), DccUnits.format_area(float(land)),
			FactionRosterWindow._thousands(settled), pct]
		+ "Σ agrarian density × cell area over land -- the ceiling settlement nuclei are sized "
		+ "against, not a target.")
	_build_regional_population(parent)

## `PARITY_AUDIT.md` §23 F13: `civ_regional_population` (`estimateRegionalDensityKm2`
## via the reference's own `_civRegionalPopulation`, HTML line 23297) --
## ported, tested, and until now called by nothing. A DIFFERENT figure from
## the agrarian total above (`cartalith_civ::estimate_regional_density_km2`'s
## own doc comment: "additive to carrying capacity k, never feeds back into
## it"), so it gets its own row rather than replacing that one -- the
## reference draws both as separate concepts (the agrarian ceiling
## settlements are sized against vs. the conservative regional-average `Pop
## density` layer), even though only the agrarian total had a live readout
## in this port before this pass.
##
## A button, not an automatic readout: the engine call recomputes water
## access, lithology, soil and carrying capacity fresh every time (none of
## them are retained on `CivData` the way agrarian density's own input is --
## see `civ_regional_population`'s own doc comment), so it costs a real
## fraction of what `Recompute civilisation` costs. Auto-running it on every
## roster refresh (a place edit) would put that cost on a path that today
## costs nothing.
## **Reaches `bridge`, not `bridge.world_gen`** (2026-09-01). Both halves of
## this pair used to test `bridge.world_gen.has_method(...)` and then call
## `bridge.world_gen.civ_regional_population()` directly, past the wrapper
## `engine_bridge.gd` already carries -- which meant the shell's one
## missing-binding warning never fired for this call, and the wrapper read
## as dead code. The wrapper performs the same guard and answers `{}`, so
## the local test is not merely redundant, it is the deviation.
##
## The button is drawn unconditionally now: `_build_pop_estimate` above only
## reaches here when `civ_agrarian_regional_total()` came back non-empty,
## which needs a world, so there is no state in which this row appears over
## nothing. A binary too old to answer says so when pressed, in the handler.
## **`persons/km²` here stays km², and it is the one site on this panel that
## does.** It is a RATE, not a length or an area: `DccUnits` offers `to_unit`
## (linear), `format_area` (linear squared) and nothing that inverts a factor,
## so there is no helper to route it through and hand-rolling `× 2.59` here is
## exactly the second conversion path `dcc_units.gd`'s header exists to
## prevent. It is also the name of the reference's own field --
## `currentPopulationDensity`'s `persons/km²` -- quoted in the tooltip below,
## and a quoted field name is not a readout. The *result* the button computes
## is a headcount and an area, and the area does convert (`_on_compute_
## regional_population`).
func _build_regional_population(parent: Control) -> void:
	var btn := DccWidgets.action(parent, "Compute regional population (persons/km²)…",
		_on_compute_regional_population)
	DccWidgets.as_command(btn, "regional_population")
	btn.tooltip_text = ("The reference's OTHER modeled-population figure (currentPopulationDensity's "
		+ "persons/km² field, integrated over land) -- a conservative regional average that includes "
		+ "waste ground, as opposed to the settled-core productivity the total above is grounded in. "
		+ "Recomputed fresh on every press; not automatic.")
	_regional_pop_note = DccWidgets.note(parent, "")

## Button on the population estimate: `civ_regional_population()` fills the note with total people, land area and, when above 0,
## the share inside painted territory. An empty result is a message (no world, or an older native library), never a figure of 0.
func _on_compute_regional_population() -> void:
	if _regional_pop_note == null or not is_instance_valid(_regional_pop_note):
		return
	var r: Dictionary = bridge.civ_regional_population()
	if r.is_empty():
		## Two different causes, and the old text asserted the wrong one
		## whenever the binding was the missing half rather than the world.
		_regional_pop_note.text = ("No world yet." if not bridge.has_world
			else "Regional population is not available in this version of Cartalith. "
				+ "Update Cartalith to use it.")
		return
	var total := int(r.get("total", 0))
	var land := int(r.get("land_km2", 0))
	var claimed := int(r.get("claimed", 0))
	## "the same" is a claim about `_build_pop_estimate`'s figure directly
	## above, so this area has to be printed in the same unit that one is --
	## both go through `DccUnits.format_area`, and neither can drift alone.
	var text := "Regional average model ≈ %s people over the same %s." \
		% [FactionRosterWindow._thousands(total), DccUnits.format_area(float(land))]
	if claimed > 0:
		text += " %s of that falls inside painted faction territory." % FactionRosterWindow._thousands(claimed)
	_regional_pop_note.text = text


## The reference's own settlement-population operations.
##
## **Both were wired 2026-09-02** (`LARGE_ITEM_RULINGS.md`'s civ-authoring
## ruling, stages 1 and 4 of 5), so they live in their own **Populate**
## section now rather than under "Not built", which keeps only the settlement
## diagnostics overlay it still honestly describes. Ruling L moved that section
## into CIVIL ▸ Populate (`_build_civilizations`, into `_populate_body`); the
## diagnostics stay in Settlements, and `_fill_settlements` builds them itself.
##
## The two notes this replaces are worth keeping as history, because both were
## true when written and both stopped being true in the same direction: first
## "`generate()` places the world as part of the one-shot chain, so there is
## no separate populate step" (SG-02 made the *downstream* half re-entrant in
## 2026-08-24, and this ruling made placement itself re-entrant), then "nor
## any parameter for the three counts — `params.rs` exposes no civ parameters
## at all" (the civ `PARAMS` group is 13 rows at 2026-09-24, several of them
## placement dials Auto-populate reads; the tooltip below states no count,
## since the seven it used to say had gone stale).
func _build_settlement_gaps(parent: Control) -> void:
	var pop_sec := DccWidgets.section(parent, "Populate")
	_populate_btn = DccWidgets.action(pop_sec, "Auto-populate world", _populate_world)
	DccWidgets.as_command(_populate_btn, "auto_populate", "Auto-populate world")
	_populate_btn.disabled = not bridge.has_world
	_populate_btn.tooltip_text = ("The reference's #civAutoPopulateBtn. Re-places every settlement "
		+ "from the current suitability field and rebuilds everything under it — roads, sea lanes, "
		+ "territory, provinces, economy — without re-rolling the terrain. This is how the "
		+ "civilisation parameters in File ▸ New world ▸ Generation become adjustable: move one, "
		+ "press this, see the world it makes.\n\n"
		+ "Replaces every settlement, so names, tiers, populations and per-place notes are all "
		+ "new; the recorded timeline is dropped with them. Faction names, cultures and colours "
		+ "survive, and so does hand-painted territory. Not undoable.\n\n"
		+ "Seconds, not milliseconds, on the main thread — the same cost as Recompute "
		+ "civilisation, which measured about 1.0 s at 512², 1.6 s at 1024² and 4.2 s at 2048².")
	_populate_note = DccWidgets.note(pop_sec,
		"Keeps the terrain and re-derives the people on it. To re-roll the land as well, "
		+ "use the WORLD dock ▸ Generate.")
	## F24 (owner finding 2026-11-21): village seeding after the first generation.
	_seed_villages_btn = DccWidgets.action(pop_sec, "Seed villages", _seed_villages)
	DccWidgets.as_command(_seed_villages_btn, "seed_villages", "Seed villages")
	_seed_villages_btn.disabled = not bridge.has_world or bridge.settlements().is_empty()
	_seed_villages_btn.tooltip_text = ("Runs the village pass that generation runs, over the settlements already "
		+ "on the map, and ADDS hamlet-tier villages where there is room: nothing existing is moved, renamed "
		+ "or replaced, and each new village gets a dirt track to the network. Works whether or not the "
		+ "Villages generation option was on. Deterministic. Press again for more where room is left. "
		+ "Seconds on the main thread, like Recompute civilisation.")
	_undo_villages_btn = DccWidgets.action(pop_sec, "Undo village seeding", _undo_seed_villages)
	DccWidgets.as_command(_undo_villages_btn, "undo_village_seeding", "Undo village seeding")
	_undo_villages_btn.disabled = not bridge.civ_seed_villages_can_undo()
	_undo_villages_btn.tooltip_text = ("Takes away the villages the last Seed villages added and rebuilds "
		+ "the roads and borders around the settlements that remain. Available until anything else adds "
		+ "a place.")
	_clear_places_btn = DccWidgets.action(pop_sec, "Clear places & routes", _clear_places)
	DccWidgets.as_command(_clear_places_btn, "clear_places", "Clear places & routes")
	_clear_places_btn.disabled = not bridge.has_world
	_clear_places_btn.tooltip_text = ("The reference's #civClearPlacesBtn. Empties the settlement "
		+ "list and everything indexed by it: per-place notes, trade balances, provinces and the "
		+ "territory derived from the capitals. Ways and journeys go too — the reference's own "
		+ "rule, since a route network with no places to connect is meaningless.\n\n"
		+ "The recorded timeline is dropped: every snapshot refers to settlements that no longer "
		+ "exist. Not undoable — Auto-populate derives a new set rather than restoring these.")

## The reference's `#civDiagnosticsChk` (`drawCivLayer` §2.6) fact card, per
## settlement -- rewritten 2026-09-02 from a permanently-disabled
## placeholder. The old tooltip blamed "urban milestones 9, 10 and 13" and
## an unported `_umSiteProfile`; `UNWIRED_FUNCTIONS.md`'s own 2026-09-02
## dangerous-class entry found both false the same day all three milestones
## shipped and `urban_adapter.rs`'s own doc table started calling
## `um_site_profile`/`um_harbour_scale` **"ported."** The real, narrower gap
## was that nothing exposed either function to Godot at all --
## `urban_bridge.rs::settlement_diagnostics` is that exposure, and this is
## its presentation.
##
## **Shown in the dock, not drawn on the map.** The reference draws the
## SITE_WM×SITE_HM footprint box and this card directly on the canvas
## (`map_overlay.gd`'s own `_draw()`); wiring a second on-map layer is out of
## this pass's file ownership (`urban_bridge.rs`/this file only), so the same
## per-settlement facts are listed here instead. Disclosed in the section's
## own note below rather than left for a reader to notice.
func _build_settlement_diagnostics(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Diagnostics")
	var places := bridge.settlements()
	if places.is_empty():
		DccWidgets.note(sec, "No settlements -- generate a world first.")
		return

	var indices := PackedInt32Array()
	for i in range(places.size()):
		indices.append(i)
	var cards := bridge.settlement_diagnostics(indices)
	if cards.is_empty():
		DccWidgets.note(sec,
			"Settlement diagnostics are not available in this version of Cartalith. "
			+ "Update Cartalith to use them.")
		return

	DccWidgets.note(sec,
		"Per settlement: specialisation + the fortification rung on the first line, river "
		+ "classification on the second. The reference's own third line (bridge/ford/harbour "
		+ "validity) is not here -- see each card's own tooltip for why -- and harbour "
		+ "eligibility stands in its place. A dash always carries its reason, in the card "
		+ "itself, never left blank.")
	var list := DccWidgets.group(sec, "%d of %d settlements" % [cards.size(), places.size()],
		cards.size() <= 12)
	for c in cards:
		var d: Dictionary = c
		var index := int(d.get("index", -1))
		var settlement: Dictionary = places[index] if index >= 0 and index < places.size() else {}
		_diag_card(list, settlement, d, index)

## The two engine thresholds this card quotes at the user, in canonical km.
## Named rather than repeated as literals because each is printed **twice** --
## once in a readout and once in the tooltip that explains it -- and both
## copies go through `DccUnits`, so a threshold and the distance measured
## against it can never end up in two different units. `2.125` is
## `um_water_near_km()`'s `um_site_box_km() * 1.25` with `SITE_WM` 1700 m (it
## prints as `2.1 km`, which is the figure the prose carried before);
## `25.0` is `UM_RIVER_CONTEXT_KM`. The engine is unchanged -- these are the
## same numbers it uses, converted only where they are drawn.
const SITE_WATER_REACH_KM := 2.125
## Distance in km within which the site card reports a river; stated to be the engine's `UM_RIVER_CONTEXT_KM` (25.0) per the block above, not re-checked here.
const SITE_RIVER_CONTEXT_KM := 25.0

## One `_build_settlement_diagnostics` card. `has_river`/`has_harbour` are
## the dictionary's own presence guards -- read those, never infer "missing"
## from a zero, which is a real value on both axes (a settlement can
## honestly sit at `harbour_scale` 0.6, the floor, or `river_order` 1).
##
## **The owner's one binding condition on this card is that a field with no
## data is dashed *with its reason*, never left blank and never printed as a
## bare zero.** A verifier pass on 2026-09-03 measured 19 of 203 settlements
## (9.4 %) rendering `River, Strahler order 0, 3.3 km off` -- an unresolved
## field shown as a measured zero. Five fields were audited the same way and
## four of them could do it; all five are handled below and each one names
## the state that produces it:
##
## 1. `river_order == 0` **with** `has_river` true. `um_site_profile` fills
##    order and width in only when the nearest traced stem is inside
##    `um_water_reach_km` = `max(2.125 km, 1.5 cells)` (`um_water_near_km()`
##    is `um_site_box_km() * 1.25`, and `SITE_WM` is 1700 m). Between that
##    reach and `UM_RIVER_CONTEXT_KM` (25 km) the distance is real and the
##    order is deliberately left at `0` -- v1.32's own fix, "so the profile
##    cannot claim a river the settlement does not have". A bare `order 0`
##    reports that refusal as a measurement.
## 2. `confluence` in the same state. It is only ever evaluated inside the
##    same reach test, so `false` there means "never asked", not "no second
##    stem". The order-0 branch prints no confluence marker at all rather
##    than a silent negative, and says so in the tooltip.
## 3. `specialisation == ""`. Real, and usually empty -- it is the place
##    editor's override, `'none'` until a player sets one. It already
##    carried its reason and now carries the dash too, so it reads as the
##    same kind of absence as the other dashed readings.
## 4. `name == ""`. `d.get("name", "?")` only defends against a *missing*
##    key; an empty string passes straight through and draws a button with
##    no label, which is the "left blank" case verbatim.
## 5. `harbour_scale` / `wall_spec` **key absent** (an older cdylib whose
##    dictionary is a different shape). The old defaults were `1.0` and
##    `"none"` -- both indistinguishable from real readings, so a shape
##    mismatch would have printed "Harbour scale 1.0x if built" and
##    "unwalled" as though measured. Sentinel defaults plus a dash instead.
##
## Not changed, and considered: `has_river == false` says "No river within
## context range (25 km)", which stays true even for a world generated with
## no river extraction at all -- the profile then finds no stem and the
## sentence is still correct, just less specific. Nothing in this dictionary
## distinguishes the two, and inventing the distinction here would be a
## guess. `wall_spec == "none"` likewise stays "unwalled": that is
## `um_wall_spec`'s real answer, not an unresolved field.
func _diag_card(parent: Control, settlement: Dictionary, d: Dictionary, index: int) -> void:
	var spec := String(d.get("specialisation", ""))
	var spec_text := spec.capitalize() if not spec.is_empty() else "— no specialisation set"
	## `""`, not `"none"`: `"none"` is a real `um_wall_spec` answer and must
	## not double as "the key was missing".
	var wall := String(d.get("wall_spec", ""))
	var wall_text := "— wall rung not available" if wall.is_empty() \
		else ("unwalled" if wall == "none" else "%s walls" % wall.capitalize())

	var river_text: String
	if bool(d.get("has_river", false)):
		var order := int(d.get("river_order", 0))
		var dist := float(d.get("river_dist_km", -1.0))
		if order <= 0:
			river_text = ("River %s off · order — beyond this site's water reach "
				+ "(%s or 1.5 cells), so no stem was resolved") % [
					DccUnits.format(dist, 1),
					DccUnits.format(SITE_WATER_REACH_KM, 1)]
		else:
			river_text = "River, Strahler order %d, %s off%s" % [order,
				DccUnits.format(dist, 1),
				" (confluence)" if bool(d.get("confluence", false)) else ""]
	else:
		river_text = "No river within context range (%s)" % DccUnits.format(SITE_RIVER_CONTEXT_KM)

	var harbour_text: String
	if not d.has("harbour_scale"):
		harbour_text = "Harbour — scale not available"
	elif bool(d.get("has_harbour", false)):
		harbour_text = "Harbour scale %.1f× if built" % float(d.get("harbour_scale", -1.0))
	else:
		harbour_text = "Landlocked -- no harbour"

	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 0)
	var place_name := String(d.get("name", ""))
	if place_name.is_empty():
		place_name = "— unnamed (no name set on this settlement)"
	var b := DccWidgets.action(box, place_name, func():
		if index >= 0:
			app.arm_tool("inspect")
			app.select("settlement", index))  ## PC-1; this row skipped `_selected_index` before (S1)
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.tooltip_text = "Pin this settlement in the right dock (same as clicking it on the map)."
	DccWidgets.note(box, "%s · %s" % [spec_text, wall_text])
	var second := DccWidgets.note(box, river_text)
	## The tooltip quotes the same two thresholds the readout above does, so it
	## converts with it: a reader in miles cannot judge "2.1 mi off" against a
	## reach printed in km.
	## The engine deliberately leaves this dashed rather than 0 (`um_site_profile`'s
	## v1.32 fix: the profile must not claim a river the settlement does not have).
	second.tooltip_text = ("Distance is always honest, however far, out to the %s context "
		% DccUnits.format(SITE_RIVER_CONTEXT_KM)
		+ "range. Strahler order and channel width are a separate question and are filled in "
		+ "only when the nearest traced stem is inside this site's water reach -- %s, or "
		% DccUnits.format(SITE_WATER_REACH_KM, 1)
		+ "1.5 grid cells where those are coarser. Past that reach the site cannot draw on the "
		+ "river, so the order is dashed rather than printed as 0, which the engine reserves for "
		+ "a river the settlement genuinely does not have. The confluence marker is dropped in "
		+ "that state too -- it is evaluated inside the same reach test, so its absence there "
		+ "would be a question never asked, not an answer of no.")
	## The reference's third line also carried bridge/ford off its cached town
	## model (`_umModelCache`). Here the validated crossings arrive with the
	## town layout (`urban_layouts()`' `"bridges"`/`"ford"`, since 2026-09-05)
	## and are shown by the right dock's town plan (its Bridges row), not by
	## `settlement_diagnostics()`, which carries neither. The old text said no
	## binding surfaced them; corrected 2026-09-24 (audit B14a).
	var third := DccWidgets.note(box, harbour_text)
	third.tooltip_text = ("How large a harbour this site would support, from its shoreline. "
		+ "River crossings -- bridges and fords -- come with the town's plan: pin the "
		+ "settlement and read the Bridges row beside the plan in the right dock.")
	parent.add_child(box)

## `04-left-dock.md` §6b's `hCivPlaceSel`: "selects the place, arms inspect,
## and opens the right dock." `arm_tool()` no-ops when Inspect is already
## armed (`app.gd`'s own early return), so this costs nothing on the common
## path and only matters when the row is clicked with Territory, Way or
## Route still armed from a previous action.
func _settlement_row(parent: Control, data: Dictionary, index: int) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 4)
	var text := "%s -- %s, pop %d" % [data.get("name", "?"), String(data.get("kind", "?")).capitalize(), int(data.get("population", 0))]
	var b := DccWidgets.action(row, text, func():
		app.arm_tool("inspect")
		app.select("settlement", index))  ## PC-1: the one selection
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## DS-03, and the one call site that has to overrule `action()`'s own rule.
	## The factory refuses to wrap inside a horizontal parent because a button
	## sharing a bar with siblings must keep its width (see its comment); this
	## button is the exception the rule needs, because it is the row's
	## `SIZE_EXPAND_FILL` member -- it takes whatever the fixed-width edit
	## button beside it leaves, which is bounded, so wrapping cannot collapse
	## anything. And it must wrap: the label is a *generated* place name and
	## has no length bound. Measured at 423 px inside a 400 px dock on one
	## seed ("Thorndunthornbaldstone -- Capital, pop 22647"), which forced the
	## whole dock open; a longer name forces it further. Wrapping rather than
	## `clip_text`, both because the ruling is "keep everything" and because
	## `clip_text` collapses a minimum width to 1 (`MISTAKES.md`).
	b.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	b.tooltip_text = "Pin this settlement in the right dock (same as clicking it on the map)."
	var edit := DccWidgets.action(row, "✎", func():
		_selected_index = index
		app.open_place_editor(index))
	edit.tooltip_text = "Open the place editor (name, class, polity, population, economy, traits, history, delete)."
	parent.add_child(row)

# -- Population -----------------------------------------------------------

## Split build/fill, like Settlements above: `_build_*` runs once and claims
## the category body, `_fill_*` is what `_rebuild_readouts()` can re-run.
func _build_population(parent: Control) -> void:
	_population_body = VBoxContainer.new()
	_population_body.add_theme_constant_override("separation", 0)
	_population_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(_population_body)
	_fill_population(_population_body)

## v3 CIVIL ▸ SETTLEMENTS ▸ `§ Vault note`, and it is the one place in v3's
## civic half where the Markdown vault is fully backed: a settlement is an
## `EntityKind` in `cartalith-vault`, keyed by its `tid`, which survives a
## rename and a `civ_recompute()`.
##
## v3's own rule for this band -- *"numbers the model reads stay app-native,
## everything descriptive is a heading in the settlement's note"* -- is
## already how this port is built: the place editor writes name/class/polity/
## population, and the vault holds the prose.
##
## Three of v3's five rows exist and three do not, and this says which is
## which rather than drawing five and letting three of them do nothing.
func _build_settlement_vault(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Linked notes")
	var info := bridge.vault_info()
	var root := String(info.get("root", ""))
	if root.is_empty():
		DccWidgets.note(sec,
			"No vault connected. A vault is any folder of .md files -- Obsidian is "
			+ "one, and nothing here requires it. Cartalith reads on demand and "
			+ "writes only on an explicit, previewed action; it never rewrites a "
			+ "note's body.")
	else:
		DccWidgets.note(sec, "Vault: %s" % root)
	var open := DccWidgets.action(sec, "Markdown vault…", func(): app.open_vault_overview(), true)
	open.tooltip_text = "Connect or re-link a vault folder, browse it, and see every knowledge link in this world -- settlements, provinces and continents together."
	DccWidgets.note(sec,
		"A settlement's own notes are on its place editor, under Knowledge -- "
		+ "click a settlement above, then ✎. The link is keyed to the "
		+ "settlement's tid, so it survives a rename and a recompute.")

	## `GUI_GAP_REGISTER.md` **VA-02**, built 2026-08-25.
	var n_templates := bridge.vault_templates().size()
	DccWidgets.note(sec,
		("A settlement with no note yet can be created from one of your own "
		+ "templates, in the vault panel: %s. Cartalith copies the template "
		+ "as Obsidian would -- {{title}}, {{date}} and {{time}} filled, the "
		+ "settlement's name in its own name placeholders -- at "
		+ "Settlements/{name}.md, and refuses if that path already exists -- it "
		+ "never overwrites a note. Author-field population is separate and "
		+ "previewed: OnlyIfEmpty by default, reporting what it skipped.")
		% ("%d found in this vault" % n_templates if n_templates > 0
			else "none found yet -- templates are the notes in the folder your Obsidian Templates settings name, or, with none set, any .md with \"template\" in its path"))

	## `GUI_GAP_REGISTER.md` **VA-01**, built 2026-08-25. What was a "Not
	## built" note is now a live readout: the index answers both halves, and
	## the per-entity rows are on the place editor beside the link that
	## produced them.
	var idx := bridge.vault_backlink_stats()
	if bool(idx.get("built", false)):
		DccWidgets.note(sec,
			("Backlinks are indexed: %d notes, %d links, %d Cartalith blocks. A "
			+ "settlement's own incoming references and unlinked mentions are on its "
			+ "place editor, under Knowledge.") % [
				int(idx.get("notes", 0)), int(idx.get("links", 0)),
				int(idx.get("entities", 0))])
	else:
		DccWidgets.note(sec,
			"Backlinks and unlinked mentions are not indexed for this vault yet "
			+ "Build the index once from the vault "
			+ "panel above and a settlement's place editor shows what points at it; "
			+ "after that a refresh only re-opens the notes that changed.")

## Fills the Population body: totals and largest settlement, By faction (population sums from `get_factions()`, rows open the faction in the right dock),
## Trade balance and the per-faction economy. Read-only; faction colours and names are shown as stored.
func _fill_population(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Totals")
	var settlements := bridge.settlements()
	if settlements.is_empty():
		DccWidgets.note(sec, "No settlements -- generate a world first.")
		return

	var total := 0
	var largest_name := ""
	var largest_pop := -1
	for s in settlements:
		var d: Dictionary = s
		var pop := int(d.get("population", 0))
		total += pop
		if pop > largest_pop:
			largest_pop = pop
			largest_name = String(d.get("name", "?"))
	DccWidgets.note(sec, "Total population %d across %d settlements. Largest: %s (%d)." % [
		total, settlements.size(), largest_name, largest_pop])
	## **The faction half of the sentence that used to be here was false, and
	## had been since the roster shipped** (found 2026-09-01). It said
	## "faction- or province-level population aggregation has no binding".
	## `get_factions()` sums `s.pop` over each faction's own settlements and
	## emits it as `population` (`lib.rs`), and the roster window has been
	## drawing that number all along. The PROVINCE half is true and is kept:
	## `get_provinces()` carries `{id, faction, name,
	## capital_settlement_index}` and nothing more, and a settlement's `tid` is
	## its timeline stable id, not a province id -- so there is no membership
	## to group by from this side either.
	var factions := bridge.get_factions()
	if not factions.is_empty():
		var by_faction := DccWidgets.group(sec, "By faction")
		var rows := DccWidgets.largest_first(factions, func(f): return int((f as Dictionary).get("population", 0)))
		for f in rows:
			var fd: Dictionary = f
			var fpop := int(fd.get("population", 0))
			var share := (100.0 * float(fpop) / float(total)) if total > 0 else 0.0
			var sc := int(fd.get("settlement_count", 0))
			var b := DccWidgets.action(by_faction,
				"%s -- %s over %d settlement%s (%.1f%%)" % [
					String(fd.get("name", "?")), FactionRosterWindow._thousands(fpop),
					sc, "" if sc == 1 else "s", share],
				## PC-4: through the one selection path (was the dock's `show_faction()`).
				func(): app.select("faction", int(fd.get("id", 0))))
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			## The engine's own population field (`get_factions()`).
			b.tooltip_text = "The faction's total population -- the sum of its settlements' population. Opens the faction in the right dock."
	## Rewritten 2026-09-24 (`ALIGNMENT_AUDIT.md` B13). The old text said no
	## settlement belongs to a province across the bridge; the per-cell
	## province raster does cross it (`conflict_bridge.rs::anchors_touching`
	## resolves a settlement's province). What is missing is a per-province
	## sum -- `get_provinces()` carries name, faction and capital index only.
	DccWidgets.note(sec,
		"Per-settlement population and each faction's total (the sum of its "
		+ "settlements) are real. Province totals are not shown yet: the map knows "
		+ "which province each settlement lies in, but nothing adds them up.")

# -- Economy ----------------------------------------------------------------

## Ruling L CIVIL ▸ ECONOMY (L228-233): Economy absorbs Trade, and the two
## same-named Flows sections become one readout and one match. Four blocks in
## the tree's order, each keeping the refresh it had -- Trade balance and By
## faction are `_rebuild_readouts()`'s (two bodies, because the Trade flows
## section between them is built once: a match costs a real computation, so a
## place rename must not wipe it), Trade flows is `_infra`'s own, and Not built
## is drawn once.
func _build_economy() -> void:
	var cat := DccWidgets.category(self, "Economy", categories)
	_economy_body = VBoxContainer.new()
	_economy_body.add_theme_constant_override("separation", 0)
	_economy_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cat.add_child(_economy_body)
	_infra.build_trade_into(cat)
	_economy_faction_body = VBoxContainer.new()
	_economy_faction_body.add_theme_constant_override("separation", 0)
	_economy_faction_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cat.add_child(_economy_faction_body)
	_infra.build_trade_gaps_into(cat)
	_fill_economy(_economy_body, _economy_faction_body)

## `faction_parent` is where the By faction expander goes -- Economy's own
## `_economy_faction_body`, below Trade flows. Left null, it goes into `parent`
## after the balance, which is where it sat before Ruling L and what a caller
## holding one host (`_civunits_probe.gd`) still gets.
func _fill_economy(parent: Control, faction_parent: Control = null) -> void:
	var sec := DccWidgets.section(parent, "Trade balance")
	var settlements := bridge.settlements()
	var balances := bridge.trade_balances()
	if balances.is_empty():
		DccWidgets.note(sec, "No trade balances -- generate a world first.")
		return

	var exports := {}
	var imports := {}
	var trading := 0
	for i in range(balances.size()):
		var t: Dictionary = balances[i]
		var ex: PackedStringArray = t.get("exports", PackedStringArray())
		var im: PackedStringArray = t.get("imports", PackedStringArray())
		if ex.size() > 0 or im.size() > 0:
			trading += 1
		for r in ex:
			exports[r] = int(exports.get(r, 0)) + 1
		for r in im:
			imports[r] = int(imports.get(r, 0)) + 1
	DccWidgets.note(sec, "%d of %d settlements carry a trade relationship (surplus or deficit)." % [
		trading, settlements.size()])
	DccWidgets.note(sec, "Most-exported: %s. Most-imported: %s." % [
		_top_key(exports), _top_key(imports)])
	## `civ_resource_trade_balance`: the per-settlement hinterland term.
	DccWidgets.note(sec,
		"Each settlement's surplus or shortfall against its own hinterland. The " +
		"faction-level totals are below.")
	## L229: the Trade ▸ Flows readout and this one, "one copy". Its count line
	## repeated the first note above, so only its disclosure moved here --
	## reworded, because it named this category from outside it.
	##
	## Rewritten 2026-09-24 (`ALIGNMENT_AUDIT.md` B13): it said nothing ties a
	## trade relationship to a road or sea lane, but the Trade flows match
	## (`civ_trade_bridge.rs`, `WayRouter`) routes each flow over the way
	## network and the coast, and caravans are listed per way.
	DccWidgets.note(sec,
		"These are surpluses and shortfalls, not routes: Trade flows matches them " +
		"to trading partners along the roads and sea lanes that carry the goods.")
	_fill_faction_economy(faction_parent if faction_parent != null else parent)

## `OUTSTANDING_WORK.md` §2.3: `_civFactionAggregates`' resource- and
## density-fed half, "as a *surfaced* readout" -- the row's own note was "the
## aggregate is ported and has three callers; nothing shows this half", and
## this is the surface.
##
## Collapsed by default (`DccWidgets.group(..., false)`), and that is the
## design rather than tidiness: `civ_faction_economy` rebuilds the lithology
## and resource rasters on every call, so opening Economy must not pay for
## them until somebody asks for this specific answer.
##
## The note this replaces claimed the faction-level aggregation was "real
## future scope per ECONOMY_SCOPE.md, not yet computed". Half of that was
## already false when written -- `civ_faction_aggregates` has been ported and
## called since the military bridge landed -- and what was genuinely missing
## was a caller that fed it `pots`/`dens` and showed the result. Tax and four
## of the five power axes really are still unsurfaced (`power.military` is
## drawn by Military and the roster), so the note below names those.
func _fill_faction_economy(parent: Control) -> void:
	var rows := bridge.civ_faction_economy()
	if rows.is_empty():
		return
	## Ruling L L232: an expander, not a section. Open, so the closed group inside
	## is one press away, as it was under the old heading.
	var sec := category_expander(parent, "By faction")
	var grp := DccWidgets.group(sec, "Territory, food and resources", false)
	## Faction id -> name. An id is NOT a place in `get_factions()`: ids start at 1 and the array at 0, so `names[f]` on the
	## array printed every row under the next faction's name (Ruling LC item 24).
	var names := {}
	for fr in bridge.get_factions():
		names[int((fr as Dictionary).get("id", -1))] = String((fr as Dictionary).get("name", ""))
	var claims_absent := false
	for r in rows:
		var d: Dictionary = r
		var f := int(d.get("faction", 0))
		var label := String(names.get(f, "Faction %d" % f))
		## `civ_faction_economy`'s own doc: with no claim grid every figure
		## below except `pop` is omitted, not zero -- the aggregate has no
		## cells to sum over, and a zero here would read as a real answer.
		if String(d.get("absent", "")) == "no_claim_grid":
			claims_absent = true
			DccWidgets.note(grp, "%s -- %s people. Territory, food and resources: —" % [
				label, FactionRosterWindow._thousands(int(float(d.get("pop", 0.0))))])
			continue
		var surplus := float(d.get("food_surplus", 0.0))
		## The sign is the whole point of the pair, so it is said in words
		## rather than left as a leading minus in a run of numbers.
		var verdict := "feeds itself with %s to spare" % FactionRosterWindow._thousands(int(surplus))
		if surplus < 0.0:
			verdict = "short by %s" % FactionRosterWindow._thousands(int(-surplus))
		DccWidgets.note(grp, "%s -- %s, %s people, %s." % [
			label, DccUnits.format_area(float(d.get("territory_km2", 0.0))),
			FactionRosterWindow._thousands(int(float(d.get("pop", 0.0)))), verdict])
		var strat: PackedStringArray = d.get("strategic", PackedStringArray())
		var ex: PackedStringArray = d.get("exports", PackedStringArray())
		var im: PackedStringArray = d.get("imports", PackedStringArray())
		DccWidgets.note(grp, "    Strategic: %s.  Exports: %s.  Imports: %s." % [
			"none" if strat.is_empty() else ", ".join(strat),
			"none" if ex.is_empty() else ", ".join(ex),
			"none" if im.is_empty() else ", ".join(im)])
	if claims_absent:
		DccWidgets.note(grp, FactionRosterWindow.NO_CLAIM_GRID)
	DccWidgets.note(grp,
		"Food capacity is the agrarian carrying capacity of the faction's own cells; the " +
		"surplus is that against the population actually living on them, so a shortfall means " +
		"a polity that has to import. Strategic resources are catchment means above the " +
		"reference's own 0.4 bar; exports and imports compare that catchment against the world " +
		"mean, with food added by the surplus sign.")
	## `FactionAggregates::tax_income` and `FactionPower`'s economic /
	## political / cultural / religious axes are undrawn (ECONOMY_SCOPE.md);
	## `power.military` IS drawn (CIVIL ▸ Military, faction roster).
	DccWidgets.note(grp,
		"Tax income and four of the five power scores (economic, political, cultural, " +
		"religious) come out of the same calculation and are not shown anywhere yet. " +
		"The military score is shown under Military and in the faction roster.")

## Names the largest entry of a `{key: count}` map as "key (N settlements)". Returns the string "none" for an empty map, which is a label, not a key;
## ties go to the first key iterated.
func _top_key(counts: Dictionary) -> String:
	if counts.is_empty():
		return "none"
	var best_key := ""
	var best_n := -1
	for k in counts:
		if int(counts[k]) > best_n:
			best_n = int(counts[k])
			best_key = String(k)
	return "%s (%d settlements)" % [best_key, best_n]

# -- Knowledge: provinces and continents (Markdown vault) --------------------

## `MARKDOWN_VAULT_INTEGRATION.md` §28 for the two entity kinds that have no
## floating editor of their own. A settlement gets its KNOWLEDGE block inside
## `place_editor_window.gd`; a province and a continent are only ever listed,
## so their affordance is a row in the list.
##
## **Continents live here, in Politics, and that is a judgement worth stating.**
## A landmass is geography, not politics — but this port's continents are
## `civ_continents`' output, they carry the faction holding the most of them,
## and this is the one dock that already reads `CivData`. Splitting them into
## the World workspace would mean a second file reading the same civ layer for
## one list. If a real geography dock appears, they belong there.
func _fill_knowledge(parent: Control, provinces: Array) -> void:
	var sec := DccWidgets.section(parent, "Linked notes")
	DccWidgets.note(sec,
		"Provinces and continents can each be linked to a note in an external Markdown vault " +
		"(any folder of .md files — Obsidian is one, and nothing here requires it). Cartalith " +
		"reads on demand and writes only on an explicit, previewed action.")

	if provinces.is_empty():
		DccWidgets.note(sec, "No provinces — generate a world first.")
	else:
		var pg := DccWidgets.group(sec, "Provinces", false)
		for p in provinces:
			var d: Dictionary = p
			var pid := int(d.get("id", 0))
			var pname := String(d.get("name", "?"))
			_knowledge_row(pg, "province", pid, pname)

	## `id` here is a **rank by area**, not a persistent identity — the
	## engine's `get_continents()` doc comment carries the whole reasoning.
	## The row says so rather than leaving a user to find out when a sculpted
	## land bridge renumbers two landmasses into one.
	var continents := bridge.continents()
	if continents.is_empty():
		DccWidgets.note(sec, "No continents listed. Either no world has been generated, or every " +
			"landmass in this one is below the listing floor — an all-islands world legitimately " +
			"has none, which is a real outcome rather than missing data.")
	else:
		var cg := DccWidgets.group(sec, "Continents", false)
		for c in continents:
			var d: Dictionary = c
			var cid := int(d.get("id", 0))
			var cname := String(d.get("name", "?"))
			_knowledge_row(cg, "continent", cid, cname,
				"%d cells · centre %d, %d" % [int(d.get("cells", 0)), int(d.get("cx", 0)), int(d.get("cy", 0))])
		DccWidgets.note(cg,
			"A continent's id is its rank by area, largest first — it is derived from the height " +
			"field on every generate, not stored. Editing terrain so two landmasses merge will " +
			"renumber them, so every link also remembers the name it was made against.")


## One Knowledge row (province, continent or culture): a button that opens the Markdown vault scoped to the entity, with a linked-notes count from
## `vault_entity_summary`. Opens a panel only; writes no entity.
func _knowledge_row(parent: Control, kind: String, entity_id: int, label: String, detail: String = "") -> void:
	var summary := bridge.vault_entity_summary(kind, entity_id)
	var n := int(summary.get("link_count", 0))
	var mark := ""
	if n > 0:
		mark = " · %d note%s %s" % [n, "" if n == 1 else "s",
			String(VaultWindow.STATUS_TEXT.get(String(summary.get("status", "")), ""))]
	var text := label + (" — " + detail if detail != "" else "") + mark
	var b := DccWidgets.action(parent, text, func(): app.open_vault(kind, entity_id, label))
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.tooltip_text = "Open the Markdown vault panel scoped to %s." % label


# -- Culture ----------------------------------------------------------------

## Creates the CIVIL 'Culture' category (slot 10 of the category build order in `_build`) and fills its body with `_fill_culture`. `_culture_body` keeps the body so later refreshes can rebuild it.
func _build_culture() -> void:
	_culture_body = DccWidgets.category(self, "Culture", categories)
	_fill_culture(_culture_body)

## `get_cultures()` (`GUI_GAP_REGISTER.md` CV-02, closed 2026-08-25), reached
## without an `engine_bridge.gd` wrapper because this pass does not own that
## file.
##
## Prefers a wrapper if one lands, so the day it does this function keeps
## working and the fallback becomes dead weight to delete rather than a
## second path to reconcile. The direct `world_gen` call underneath is the
## deviation, not the shape to copy: every other reader in this dock goes
## through `bridge`, and this one should too as soon as it can.
func _cultures() -> Array:
	if bridge.has_method("get_cultures"):
		return bridge.get_cultures()
	if bridge.world_gen != null and bridge.world_gen.has_method("get_cultures"):
		return bridge.world_gen.get_cultures()
	return []

## The seven naming cultures as rows, replacing the note that told the user
## the binding did not exist.
##
## **No "generate a world first" empty state, deliberately.** Unlike every
## other category in this dock, these seven rows are real before any
## `generate()`: they are `cartalith_civ::CIV_CULTURES`, compile-time
## constants, and `get_cultures()`'s own doc calls that "the honest answer
## rather than an inconsistency". Only the aggregates need a world, and they
## come back zero -- so the counts line says which world it is counting over
## rather than the panel pretending to be empty.
##
## `terrain_affinity` is `""` for `common` and `imperial` by design (they are
## identity-flavoured, not terrain-themed, and `civ_culture_terrain_fit`
## refuses to invent a verdict for them), so those two rows say so instead of
## showing a blank column.
func _fill_culture(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Profiles")
	var cultures := _cultures()
	if cultures.is_empty():
		DccWidgets.note(sec,
			"Cultures are not available in this version of Cartalith. "
			+ "Update Cartalith before treating the "
			+ "empty list as a missing feature.")
		return

	var placed := 0
	for c in cultures:
		placed += int((c as Dictionary).get("settlement_count", 0))
	if placed > 0:
		DccWidgets.note(sec,
			"%d cultures; %d settlements carry one through the faction that holds them."
			% [cultures.size(), placed])
	else:
		DccWidgets.note(sec,
			"%d cultures. They exist without a world -- CIV_CULTURES is a compile-time "
			% cultures.size()
			+ "table and a culture id survives both a regenerate and a save/load, which "
			+ "is why a linked note below stays attached to the right one. The faction, "
			+ "settlement and population counts are zero until a world is generated.")

	for c in cultures:
		var d: Dictionary = c
		var affinity := String(d.get("terrain_affinity", ""))
		var terrain := affinity.capitalize() if not affinity.is_empty() else "no terrain theme"
		var fc := int(d.get("faction_count", 0))
		var detail := "%s · %d faction%s" % [terrain, fc, "" if fc == 1 else "s"]
		if fc > 0:
			detail += " (%s) · %d settlements · %s people" % [
				String(d.get("factions", "")), int(d.get("settlement_count", 0)),
				FactionRosterWindow._thousands(int(d.get("population", 0)))]
		_knowledge_row(sec, "culture", int(d.get("id", 0)), String(d.get("name", "?")), detail)

	DccWidgets.note(sec,
		"A culture is set per FACTION, on the Factions window's Identity tab "
		+ "(its Culture picker, civ_set_faction_field); "
		+ "a settlement takes its faction's and has no override of its own, which "
		+ "is why the counts above are counts of factions and of what they hold. "
		+ "Three things read it: the settlement name pool (_civSettleName), the "
		+ "roster's Territory fit verdict, and faction relations -- two factions "
		+ "sharing a culture score one point of affinity toward each other "
		+ "(the relations code), which is what puts a culture in Relationships above.")
	## Inside Profiles, where it was before Ruling L: the tree's L222 lists it
	## beside `Profiles → per-culture`, but `X → Y` there means "X holds Y" and
	## cannot show a second child, no `◄` marks a move, and "What changed" does
	## not list one.
	##
	## Opens the Factions hub on its Identity tab (FH-2, 2026-10-05): the
	## standalone Culture profiles window this once pointed at is retired and
	## its profile / name pool / assigned-factions content now sits under the
	## Identity tab's Culture picker. `-1` = the last-selected faction.
	var roster := DccWidgets.action(sec, "Which faction has which culture → Factions ▸ Identity",
		func(): app.open_faction_roster(-1, "identity"))
	roster.alignment = HORIZONTAL_ALIGNMENT_LEFT
	roster.tooltip_text = "Opens the Factions window on its Identity tab: the Culture picker, the selected culture's profile, a real settlement-name pool with rerolls, and the other factions that share it."

# -- Religion (`RELIGION_DIFFUSION_SCOPE.md` §3 milestone 1) -------------------
#
# `GUI_GAP_REGISTER.md` §57 designed these screens on 2026-08-29 and its own
# audit refuted the design: *"No data path exists, and the design never said
# one was needed. get_settlements() emits x, y, name, population, kind,
# faction, capital, coastal, tid -- no religion field, no adherent counts."*
# That is fixed. This category is written against the bindings, and every
# value below names the symbol it comes from.
#
# ## The three things §57's lesson makes non-negotiable
#
# 1. **Adherence is a distribution.** `belief.rs`'s module doc: the model
#    wants *"one global calibration constant belonging beside the diffusion
#    step, not eight per-religion values"*, and `SettlementReligionState`
#    stores a `share` array precisely so a minority is not rounded out of
#    existence. So a settlement is never labelled with one faith alone: the
#    plurality is always printed with its percentage and every other faith
#    present is listed beside it.
# 2. **A settlement with no resolved religion is dashed with its reason.**
#    There are three distinct reasons and they are not interchangeable --
#    see `_religion_state()`.
# 3. **The staleness guard is partial, and the panel says so.**
#    `CivData::belief_current` covers `belief_seed`'s arguments and not
#    culture. `_religion_culture_key` is the shell's half of that.
#
# ## Why the map half is a mark, not a wash
#
# Answered with evidence rather than assumed, because the question was open.
# The layer stack that landed today is **terrain-only** -- `tests/layer_stack
# .rs`'s own first line calls it *"the raster's three terrain sub-layers"*,
# and `EngineBridge.set_layer_stack` feeds `render.rs`, which has no civ
# input at all -- so religion does not belong in it. And a per-settlement
# religion wash would duplicate the faction wash `territory_view` already
# draws: `belief_seed` starts every settlement wholly in its faction's own
# state religion, and `BELIEF_CONFORMITY_K > 1` makes the model fixate rather
# than mix, so the two rasters agree everywhere the network has moved
# nothing. `map_overlay.gd`'s faith-divergence ring draws the difference
# instead, which is the only part a panel cannot show at a glance.

## Creates the CIVIL 'Religion' category (slot 11 of the build order), adds the header count via `_religion_build_head_count` and fills its body with `_fill_religion`. `_religion_body` keeps the body for refreshes. Find the category by title, not position, because the build order may be reordered.
func _build_religion() -> void:
	_religion_body = DccWidgets.category(self, "Religion", categories)
	_religion_build_head_count()
	_fill_religion(_religion_body)

## §6's `{{ lmCatCount }}` slot, for Religion: a right-aligned mono readout on
## the category header itself, visible before the accordion opens.
##
## Attached to the header `Button` as a child rather than folded into its text.
## The button's own label is rewritten by `DccWidgets._toggle_category()` on
## every press of every sibling, from `entry["title"]` -- which is also the
## string `Workspace.open_category()` matches to jump here from another domain
## -- so a count baked into it would be wrong the moment a neighbour was
## clicked and would break the jump. A child `Label` is outside that rewrite
## entirely.
##
## The header entry `categories` holds is the authority for which node this is;
## it is found by `title` rather than by position, because the fifteen
## `_build_*` calls above may be reordered and `categories` is shared with
## `InfrastructureWorkspace`.
func _religion_build_head_count() -> void:
	## Not on the phone. `DccWidgets.category()` already draws a count there --
	## the number of controls inside, which is a different number for a
	## different purpose (`design/Cartalith Android Phone.dc.html`'s `02 Domain`
	## screen: "depth is legible before the tap") -- and two numbers at the end
	## of one row is one too many.
	if DccTheme.is_phone():
		return
	var btn: Button = null
	for e: Dictionary in categories:
		if String(e.get("title", "")) == "Religion":
			btn = e.get("button")
			break
	if btn == null or not is_instance_valid(btn):
		return
	## `--m2` faint, the same rung and ink §6 gives `lmCatCount`.
	_religion_head_count = DccTheme.mono_label("", "text_faint", DccTheme.FS_MICRO, 0)
	_religion_head_count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	_religion_head_count.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	## `MOUSE_FILTER_IGNORE` so the label cannot eat the header click. A
	## `Label` already defaults to it; set explicitly because this one sits on
	## top of a `Button` whose whole area is the control.
	_religion_head_count.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_religion_head_count.set_anchors_preset(Control.PRESET_RIGHT_WIDE)
	## `category()` insets its own label by 12 on both sides
	## (`DccTheme.inset(12, 0, 12, 0)`); the count sits inside the same margin.
	_religion_head_count.offset_right = -12
	_religion_head_count.offset_left = -180
	btn.add_child(_religion_head_count)

## What that slot says, and the one thing the artboard draws in it that this
## engine cannot supply.
##
## `design/proposed-2026-09-05/Religion.dc.html` draws `5 faiths · year 412`.
## The faith count is real -- it is the same count `_religion_totals()` prints,
## computed the same way, over `adherents` keys with the unaffiliated slot
## excluded. **The year half is not drawn, and is not replaced by a plausible
## substitute.** `bridge.get_civ_year()` exists and would render, but printing
## it here would assert a relationship that does not hold: the belief layer is
## not year-indexed, `civ_snapshot_load()` restores `territory` and nothing
## else, and `_tl_goto_year()` does not refill this category. A year beside an
## adherence count reads as "this is the adherence at that year", which would
## be false for every year but the one the run happened to end on.
func _religion_head_refresh(places: Array, state: String) -> void:
	if _religion_head_count == null or not is_instance_valid(_religion_head_count):
		return
	if state != "live":
		## Not "0 faiths": no run and no faiths are different answers, and a
		## zero here would be the plausible-value failure the panel below
		## spends four states avoiding.
		_religion_head_count.text = "— not run"
		return
	var seen := {}
	for p in places:
		var ad: Dictionary = (p as Dictionary).get("adherents", {})
		for k in ad.keys():
			if String(k) != "none" and int(ad[k]) > 0:
				seen[String(k)] = true
	var n := seen.size()
	_religion_head_count.text = "%d faith%s" % [n, "" if n == 1 else "s"]

## Which of the four states this world is in, as a `{state, reason}` pair.
##
## The four are genuinely different and each has a different fix, which is why
## this is a function and not an `is_empty()` test at the call site:
##
## - `"no_binding"` -- `civ_belief_run` is not in the loaded cdylib. Nothing
##   about the world; the native library is older than this shell.
## - `"no_world"` -- no settlements to hold a religion.
## - `"not_run"` -- a world with settlements, and `get_settlements()` carries
##   no `religion` key on any of them. `lib.rs` omits both keys entirely
##   until a diffusion has run, *"omitted, not defaulted to `none` and an
##   empty dictionary, because those are exactly what a fully secular
##   settlement in a world that has been simulated looks like."*
## - `"invalidated"` -- the same missing keys, but this session HAS run one.
##   `CivData::belief_current` refuses a layer whose settlement list, roster
##   religion column or settlement-to-faction assignment has moved under it,
##   *"deliberately: a stale layer is not partial information, it is wrong
##   information"* -- and refusing it makes `get_settlements()` omit the keys
##   again, which is indistinguishable from never having run unless the shell
##   remembers. It does, in `_religion_status`. Saying "no diffusion has been
##   run" here would be false prose about the user's own last action.
## - `"secular"` -- it HAS run and `belief_any_faith` is false. Every
##   faction's religion is None, so there is nothing to spread. A
##   configuration state with a fix the user can act on, and the engine
##   hands back the sentence to show.
## - `"live"` -- a real layer with at least one faith in it.
func _religion_state(places: Array) -> Dictionary:
	if not bridge.has_belief_api():
		return {"state": "no_binding", "reason":
			"Faith runs are not available in this version of Cartalith. "
			+ "Update Cartalith before treating the missing "
			+ "readout as a missing feature."}
	if places.is_empty():
		return {"state": "no_world", "reason": "No settlements -- generate a world first."}
	var any_key := false
	for p in places:
		if (p as Dictionary).has("religion"):
			any_key = true
			break
	if not any_key:
		if not _religion_status.is_empty():
			return {"state": "invalidated", "reason":
				"The last run has been discarded. Something it was seeded from changed -- a "
				+ "settlement was added, deleted or moved to another faction, or a faction's "
				+ "religion was set -- and the engine drops a layer that no longer describes "
				+ "the world rather than showing adherence from the one before it. Run again; "
				+ "the model is deterministic, so nothing is lost but the time."}
		return {"state": "not_run", "reason":
			"No diffusion has been run in this world. The belief layer is built on demand and "
			+ "saved with the world once run -- press Run below. It is deterministic, so the "
			+ "same world and roster always reproduce the same adherence."}
	for p in places:
		var d: Dictionary = p
		if d.has("religion") and String(d["religion"]) != "none":
			return {"state": "live", "reason": ""}
		var ad: Dictionary = d.get("adherents", {})
		for k in ad.keys():
			if String(k) != "none":
				return {"state": "live", "reason": ""}
	return {"state": "secular", "reason":
		"The diffusion has run and there is nothing to spread: no settlement's faction holds a "
		+ "religion (each is None or Unclaimed). That is a setting, not an empty result -- give "
		+ "a faction a religion in the Faction Roster and run again."}

## The category body, laid out to `design/proposed-2026-09-05/Religion.dc.html`.
##
## The artboard is a **specification** (owner, 2026-09-05: *"I like the layouts
## as proposed, implement those"*), and its order is the order below: a
## three-way segment, then -- on ADHERENCE -- a three-cell totals strip, a
## stacked share bar, a sortable table, a BY FACTION disclosure, the primary
## action, and the footnote.
##
## **The segment is a view switch, not three new subsystems.** Every pane's
## content already existed as a `DccWidgets.section()` in this same function;
## what changed is that one of the three is drawn at a time instead of all
## three stacked. Nothing was deleted: DIFFUSION holds the years field, the run
## button, the last-run line and the culture-staleness warning; DIVERGENCE
## holds the ring's toggle, its sentence and its row list.
##
## No `§` section header inside a pane, deliberately. The artboard draws none,
## and the lit segment already names the pane -- a `§ ADHERENCE` under a lit
## ADHERENCE chip would be the same word twice.
func _fill_religion(parent: Control) -> void:
	var places := bridge.settlements()
	var st := _religion_state(places)
	var state := String(st["state"])
	_religion_segments(parent)
	var body := _religion_pane(parent)
	match _religion_view:
		"diffusion":
			_religion_pane_diffusion(body, st, state)
		"divergence":
			_religion_pane_divergence(body, st, state, places)
		_:
			_religion_pane_adherence(body, st, state, places)
	_religion_head_refresh(places, state)

## The artboard's `display:flex;gap:4px;background:var(--ins);border-radius:14px`
## track carrying three chips.
##
## `--ins` is `sunken` and `--wash2` is `accent_wash_2`; the lit chip is drawn
## by `DccWidgets.set_segment_on()`.
##
## ~~which paints `accent_wash` (`--wash`) behind an accent border rather than
## `--wash2` behind none.~~ **The wash half of that stopped being true on
## 2026-09-06**: `set_segment_on()` paints `accent_wash_2` now, so the fill
## here matches the artboard's `--wash2` exactly. The border does not -- the
## factory keeps its accent hairline where the artboard has none, and that is
## still deliberate. It is this shell's one lit-segment vocabulary and DS-02's
## ruling about filled accent surfaces sits behind it, so the factory is used
## as it stands rather than restyled here for one category.
const SEG_TRACK_PAD := 2   ## `ENV:838` `padding:2px` on the segment track.
const SEG_CHIP_GAP := 0    ## `ENV:838`/`ENV:1087`/`ENV:311` -- chips abut.

## Draws the three-chip segmented control (Adherence, Diffusion, Divergence) and wires each chip to `_religion_set_view`. Lit chip is `_religion_view`.
func _religion_segments(parent: Control) -> void:
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	pad.add_theme_constant_override("margin_right", 12)
	pad.add_theme_constant_override("margin_top", 10)
	var track := PanelContainer.new()
	## **Re-anchored 2026-09-07: the figure held, the reason for it did not.**
	## 14 is now `ENV:838` -- the current PC canvas's own wrapping segment
	## track, `background:var(--ins);border-radius:14px;padding:2px`, which is
	## this control's shape exactly (a `--ins` track holding pill chips). The
	## citation it replaces argued from §11's "radius 0 for the desktop
	## artboards", and that is the stale document: the owner ruled 2026-09-07
	## *"The radius should follow the newest designs"*, and the newest design
	## draws **no** `border-radius:0` anywhere -- counted, not asserted, off
	## `Cartalith DCC Environment.dc.html`: 81 x 999px, 76 x 8px, 47 x 2px,
	## and this single 14. No `DccTheme` role carries a corner radius, so the
	## figure is still written here rather than routed through one that does
	## not exist.
	var box := DccTheme.flat(DccTheme.c("sunken"), 14)
	## `padding:2px` on the track (`ENV:838`). It was 0, so the chips sat
	## tangent to the track edge and the lit pill had no ring of `--ins` around
	## it on three sides.
	box.content_margin_left = SEG_TRACK_PAD
	box.content_margin_right = SEG_TRACK_PAD
	box.content_margin_top = SEG_TRACK_PAD
	box.content_margin_bottom = SEG_TRACK_PAD
	track.add_theme_stylebox_override("panel", box)
	var row := HBoxContainer.new()
	## The chips abut inside the track: `ENV:838`'s `sc-for` writes no gap, and
	## neither does the interp track at `ENV:1087` nor the left dock's mode
	## switch at `ENV:311`. It was 4, which drew two stripes of track colour
	## between three chips that the canvas draws touching.
	row.add_theme_constant_override("separation", SEG_CHIP_GAP)
	track.add_child(row)
	pad.add_child(track)
	parent.add_child(pad)
	for spec in [["ADHERENCE", "adherence"], ["DIFFUSION", "diffusion"],
			["DIVERGENCE", "divergence"]]:
		var key: String = spec[1]
		var b := DccWidgets.segment(row, String(spec[0]), func(): _religion_set_view(key))
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		DccWidgets.set_segment_on(b, _religion_view == key)

## Segment chip handler: stores the pane and refills the Religion body. No-op when unchanged; engine untouched.
func _religion_set_view(view: String) -> void:
	if _religion_view == view:
		return
	_religion_view = view
	if _religion_body != null and is_instance_valid(_religion_body):
		_clear_body(_religion_body)
		_fill_religion(_religion_body)

## The padded column a pane draws into -- `DccWidgets.section()`'s own body
## margins without its header, for the reason `_fill_religion()` gives.
func _religion_pane(parent: Control) -> VBoxContainer:
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var bpad := MarginContainer.new()
	bpad.add_theme_constant_override("margin_left", 14)
	bpad.add_theme_constant_override("margin_right", 12)
	bpad.add_theme_constant_override("margin_top", 10)
	bpad.add_theme_constant_override("margin_bottom", 6)
	bpad.add_child(body)
	parent.add_child(bpad)
	return body

## DIFFUSION -- the run controls, unchanged in content from what this function
## drew as its `Diffusion` section before the segment existed.
func _religion_pane_diffusion(body: Control, st: Dictionary, state: String) -> void:
	DccWidgets.note(body,
		"Religion spreads along the generated road network, one step per simulated year "
		+ "Each settlement starts wholly in its "
		+ "faction's state religion; exposure is weighted by neighbour population and by the "
		+ "road network's own carriage decay, so ports and crossroads become hubs without any "
		+ "spread radius being drawn. Sea lanes carry nothing yet -- SeaRoute has no endpoint "
		+ "indices, so this port's religion travels overland only.")
	if state == "no_binding" or state == "no_world":
		DccWidgets.note(body, String(st["reason"]))
		_religion_stranded_layer(body)
		return
	## Step 1, not 10. `Range.set_value` snaps to `min + k*step`, so a step of
	## 10 with a minimum of 1 would have silently turned the shipped default
	## of 50 into 51 -- a control that disagrees with the field behind it.
	DccWidgets.number(body, "Years", 1, 2000, 1, float(_religion_years),
		func(v: float): _religion_years = int(v),
		"Diffusion steps to run, one per simulated year. A religion needs roughly 17-25 years "
		+ "to carry a settlement it has reached at all (BELIEF_STEP_RATE's own measured range), "
		+ "so fifty is past the far end of it. This is not the CIVIL timeline's year cursor: "
		+ "the belief layer has no recorded snapshots and does not move with Timeline.")
	## Labelled without the year count on purpose **on this pane**: the number
	## lives in the field directly above it, and this label is built once per
	## fill, so baking it in would leave the button naming a span the spinbox no
	## longer holds. ADHERENCE's copy of this action does carry the count, and
	## can, because the field is not on that pane at all -- see there.
	var go := DccWidgets.action(body, "Run diffusion", func(): _religion_run())
	DccWidgets.as_command(go, "run_diffusion", "Run diffusion")
	go.tooltip_text = ("Seeds the layer from the faction roster if it is missing or stale, then "
		+ "runs the steps. A second press continues from where the first left off rather than "
		+ "restarting. Nothing is written to the save file.")
	if not _religion_status.is_empty():
		var years := int(_religion_status.get("years", 0))
		var seeded := bool(_religion_status.get("seeded", false))
		DccWidgets.note(body, "Last run: %d year%s over %d settlements%s." % [
			years, "" if years == 1 else "s",
			int(_religion_status.get("settlements", 0)),
			" (the layer was re-seeded first)" if seeded else ""])
	_religion_culture_warning(body)

## DIVERGENCE -- the ring, its sentence and its rows.
func _religion_pane_divergence(body: Control, st: Dictionary, state: String,
		places: Array) -> void:
	if state != "live":
		DccWidgets.note(body, String(st["reason"]))
		_religion_stranded_layer(body)
		return
	_religion_divergence(body, places)

## ADHERENCE -- the artboard's own pane, in its own order.
func _religion_pane_adherence(body: Control, st: Dictionary, state: String,
		places: Array) -> void:
	if state != "live":
		DccWidgets.note(body, String(st["reason"]))
		if state == "secular":
			var jump := DccWidgets.action(body, "Set a faction's religion → Faction roster…",
				func(): app.open_faction_roster())
			jump.alignment = HORIZONTAL_ALIGNMENT_LEFT
			jump.tooltip_text = ("The roster inspector's Religion picker is the only thing in "
				+ "this application that ever writes a religion. Setting one re-seeds the "
				+ "belief layer on the next run.")
		elif state == "not_run" or state == "invalidated":
			## Added 2026-10-12: these two states' sentence (`_religion_state`) says
			## "press Run below", but only the DIFFUSION pane drew a Run control, so a
			## reader on the default ADHERENCE pane was told to press a button that was
			## not there. `_religion_run` seeds a missing or stale layer itself.
			var first := DccWidgets.action(body, "Run diffusion → %d year%s"
				% [_religion_years, "" if _religion_years == 1 else "s"],
				func(): _religion_run(), true)
			DccWidgets.as_command(first, "run_diffusion", "Run diffusion")
			first.tooltip_text = ("Seeds the layer from the faction roster, then runs the span "
				+ "set in DIFFUSION. Nothing is written to the save file.")
		_religion_stranded_layer(body)
		return
	_religion_totals(body, places)
	_religion_by_faction(body, places)
	_religion_settlement_lists(body, places)
	## The artboard's primary action, at the foot of the pane. It carries the
	## span because the years field lives on the DIFFUSION pane and cannot
	## change while this one is drawn -- switching panes re-fills, so the number
	## here is always the one the press will use.
	var go := DccWidgets.action(body, "Run diffusion → %d more year%s"
		% [_religion_years, "" if _religion_years == 1 else "s"],
		func(): _religion_run(), true)
	DccWidgets.as_command(go, "run_diffusion", "Run diffusion")
	go.tooltip_text = ("Continues from where the last run left off, over the span set in "
		+ "DIFFUSION. Re-seeds first if the layer is missing or stale. Nothing is written to "
		+ "the save file.")
	_religion_footnote(body)

## The artboard's footnote, with its second sentence corrected against the code.
##
## Drawn: *"adherence is a result, not an input — edit faiths and their seeds,
## then run. The table re-reads on the Timeline's year cursor; it never writes
## to it."*
##
## The first clause is true and is kept. **The second is false and is not
## shipped.** Checked at three symbols rather than reasoned about:
## `civ_snapshot_load()` (`cartalith-civ/src/timeline.rs`) fills `territory` and
## copies a snapshot's territory into it -- settlements are not in a
## `TimelineSnapshot` restore at all; `EngineBridge.settlements()` is a bare
## `world_gen.get_settlements()` with no year argument; and `_tl_goto_year()`
## calls `_refresh_civ_data()`, which does not touch `_religion_body`. So this
## table does not re-read on the year cursor and would not change if it did.
##
## The half that IS true -- it never writes to the cursor -- is kept and is
## worth keeping: this pane's only engine call is `civ_belief_run()`, and the
## three `civ_*_year` writes all live in the Timeline category.
func _religion_footnote(parent: Control) -> void:
	## Kept from the `Adherence` section this pane replaced: how the shares are
	## made, and the two readings a percentage can carry that a reader would
	## otherwise have to guess between.
	DccWidgets.note(parent,
		"Adherent counts sum to exactly each settlement's population -- the engine hands the "
		+ "rounding remainder to the largest fractions rather than rounding every share on its "
		+ "own, so these percentages can be read as head-counts. A faith with nobody in it is "
		+ "not listed at all; `<1%` is a real congregation too small to round, and it is not "
		+ "the same reading as an absent row.")
	DccWidgets.note(parent,
		"Adherence is a result, not an input — set a faction's religion in the Faction "
		+ "Roster, then run. The belief layer is not year-indexed: a Timeline snapshot "
		+ "restores territory and nothing else, so these shares are the last run's, whatever "
		+ "year the cursor is on. Nothing here writes to that cursor.")

## The settlement list, split by whether the rows in it can carry a head-count.
##
## One group of 173 was measured (`_faithdenom_probe.gd`, seed 77021 at
## 256x192) to be **15 rows that answer the section's question and 158 that
## cannot**, in world order, with no way to reach the 15 but scrolling. The
## partition is the same fact `_religion_totals`' headline now states, applied
## to the list: a reader who wants adherence gets the settlements that have it,
## and the rest stay one collapsed group away rather than deleted -- they are
## where 43 of this world's leading faiths live.
##
## `DccWidgets.group`'s own `open` argument does the disclosure; no new widget
## and no new state. The second group is opened only when it is small enough to
## be the whole list anyway, matching the 12-row rule the single group used.
##
## Not a filter control: a dropdown would need somewhere to keep its selection
## across the `_clear_body` / `_fill_religion` rebuild that every run and every
## roster edit performs, and the split needs no selection to be right.
func _religion_settlement_lists(parent: Control, places: Array) -> void:
	var with_people: Array = []
	var without: Array = []
	for i in places.size():
		if int((places[i] as Dictionary).get("population", 0)) > 0:
			with_people.append(places[i])
		else:
			without.append(places[i])
	## Headed by what the group holds rather than by "settlements": the two
	## counts sum to the world and neither is the world.
	if without.is_empty():
		var all := DccWidgets.group(parent, "%d settlements" % places.size(),
			places.size() <= 12)
		for d in with_people:
			_religion_row(all, d)
		return
	if not with_people.is_empty():
		var lead := DccWidgets.group(parent, "%d with a population" % with_people.size(),
			with_people.size() <= 12)
		for d in with_people:
			_religion_row(lead, d)
	else:
		## Stated, not skipped. An Adherence section whose only list is the
		## dashed one should say that nobody in this world is counted, rather
		## than let a collapsed group imply the rows above it were the others.
		DccWidgets.note(parent, "— no settlement in this world has a population the engine "
			+ "counts, so every row below carries a leading faith and no head-count")
	var rest := DccWidgets.group(parent, "%d with no population" % without.size(),
		without.size() <= 12)
	for d in without:
		_religion_row(rest, d)

## The world roll-up: how many people follow each faith, and how many
## settlements each one leads.
##
## Plain sums over the dictionaries `get_settlements()` already returned --
## the same presentation arithmetic CIVIL > Population does over `population`,
## not a second model. A faith with no adherents anywhere never appears,
## because `lib.rs` omits a zero count from `adherents` rather than writing it.
##
## So the row list is exactly what is present -- but its **length is not the
## number of faiths**, because the unaffiliated slot is one of those rows. The
## headline sentence below counts them apart; see its own comment for the
## measured sentence that made this worth spelling out.
##
## # `leads` and `people` do not count the same settlements, and until
## # 2026-09-03 one sentence printed both as though they did
##
## Measured, `_faithdenom_probe.gd` over seed 77021 at 256x192: **158 of 173
## settlements have `population` 0.** They are the hamlet-tier village add-ons,
## and the zero is faithful rather than missing -- `cartalith-civ/src/lib.rs`
## records the reference's own shape as `{...,kind:'hamlet',...,pop:0,...}`.
## `belief_seed` still gives every one of them a share vector, so
## `get_settlements()` reports a real `religion` for each, while
## `SettlementReligionState::adherents(0)` is all zeroes and `lib.rs` omits
## every zero -- so `adherents` arrives **empty**.
##
## The consequence is that a faith's head-count and its settlement count are
## drawn from disjoint sets. On that world the shipped line read
##
##   `Sun Cult - 9 816 people (8.0%), leads 20 settlements`
##
## where the 9 816 people live in settlements Sun Cult does **not** lead (it is
## a minority in all 15 populated ones) and all 20 it leads hold nobody. Both
## halves were arithmetically right and the sentence was not. So the count is
## now split, and the split is stated in the headline rather than left for the
## reader to infer from a per-faith parenthesis.
func _religion_totals(parent: Control, places: Array) -> void:
	var people := {}
	var leads := {}
	var leads_pop := {}
	## One definition of "has a population", shared with the divergence
	## sentence below so the two denominators cannot drift apart.
	var populated := _religion_populated(places)
	var total := 0
	for p in places:
		var d: Dictionary = p
		var pop := int(d.get("population", 0))
		total += pop
		var ad: Dictionary = d.get("adherents", {})
		for k in ad.keys():
			people[k] = int(people.get(k, 0)) + int(ad[k])
		if d.has("religion"):
			var r: String = String(d["religion"])
			leads[r] = int(leads.get(r, 0)) + 1
			if pop > 0:
				leads_pop[r] = int(leads_pop.get(r, 0)) + 1
	var rows := _religion_sorted(people)
	## `rows` carries the unaffiliated slot, because it IS a row -- the list
	## below prints it, with its own glyph and its own share. It is **not a
	## faith**, and counting it as one is the one place this panel folded back
	## in the distinction `_religion_label` and `_religion_swatch_glyph` exist
	## to keep. Measured before the fix (`_lbrelig_probe.gd`, 2026-09-03): a
	## world holding sun_cult, sea_lords and old_gods rendered *"138 415 people
	## across 230 settlements, in 4 faiths."*
	##
	## The unaffiliated are named in the same sentence rather than dropped from
	## it -- a headline that counts three faiths over a population that is
	## mostly secular would be true and still misread.
	var faiths := 0
	for r in rows:
		if String(r[1]) != "none":
			faiths += 1
	## The artboard's three-cell totals strip: FAITHS, ADHERENTS, UNAFFILIATED.
	_religion_strip(parent, faiths, total, int(people.get("none", 0)))
	## The artboard's stacked share bar, directly under the strip.
	_religion_bar(parent, people, total)
	## The artboard's table.
	_religion_table(parent, rows, total)
	## The two sentences that reconcile this panel's two ways of counting
	## settlements. They were the headline before the strip existed and are
	## still the only place the denominators are stated; the strip carries the
	## numbers, this carries what they are numbers of.
	##
	## The denominator is the number of settlements the head-counts actually
	## come from, not `places.size()`. "123 159 people across 173 settlements"
	## was true of a world whose people are in 15 of them.
	DccWidgets.note(parent, "%s people across %d of %d settlements, in %d faith%s%s." % [
		FactionRosterWindow._thousands(total), populated, places.size(), faiths,
		"" if faiths == 1 else "s",
		" and the unaffiliated" if int(people.get("none", 0)) > 0 else ""])
	## Said once, here, rather than repeated on every dashed row below: the
	## rest of this panel counts settlements in two different ways and this is
	## the sentence that reconciles them.
	if populated < places.size():
		DccWidgets.note(parent, "The other %d have no population for the engine to count. "
			% (places.size() - populated)
			+ "That 0 is a real value and not a missing one — the reference creates its "
			+ "village add-ons at population 0 and this port matches it — so each of them "
			+ "still carries a real share vector: a leading faith, and no head-count. Every "
			+ "count below says which of the two it is made of.")
	## Where each faith LEADS, which the artboard's table has no column for.
	##
	## Moved into its own disclosure rather than dropped: the artboard draws
	## FAITH / TYPE / SHARE / TREND and nothing else, and repurposing one of
	## those headings to carry a lead count would be a mislabelled column. The
	## information is real and this function's whole header is about how easily
	## it is misread beside a head-count, so it keeps its sentences.
	var lead_rows: Array = []
	for r in rows:
		if int(leads.get(String(r[1]), 0)) > 0:
			lead_rows.append(r)
	if not lead_rows.is_empty():
		var lg := DccWidgets.group(parent, "where each faith leads", false)
		for r in lead_rows:
			var key: String = r[1]
			var n: int = r[0]
			var lead := int(leads.get(key, 0))
			var lead_pop := int(leads_pop.get(key, 0))
			## `lead` and `n` are drawn from disjoint settlement sets whenever
			## `lead_pop` is 0, which is the common case -- see this function's
			## own header. The tail names the overlap instead of leaving
			## "leads N" looking like the settlements the people are in.
			var where := ""
			if lead_pop == 0:
				where = ", none of them with a population"
			elif lead_pop < lead:
				where = ", %d of them with a population" % lead_pop
			DccWidgets.note(lg, "%s %s — %s people (%s), leads %d settlement%s%s" % [
				_religion_swatch_glyph(key), _religion_label(key),
				FactionRosterWindow._thousands(n), _religion_pct(n, total),
				lead, "" if lead == 1 else "s", where])

## The artboard's three-cell totals strip.
##
## Each cell is a large mono number over a tracked `--m2` caption. `hero2()` is
## the number's rung: `ROLE["fs_hero_2"]` is `--hero2`, the design system's
## *second* large readout, the one that "sits inside a dock rather than at the
## top of one" -- which is exactly this. The artboard's own inline `20px` has no
## `DccTheme` role at all, and inventing one for a single strip would put a
## fourth type size in a table of two.
##
## Every one of the three has a real source and none is defaulted:
##
## - **FAITHS** -- `_religion_sorted(people)` with the unaffiliated slot
##   excluded, the same count the headline sentence prints.
## - **ADHERENTS** -- the summed `population` column, which
##   `SettlementReligionState::adherents` is guaranteed to sum to exactly.
## - **UNAFFILIATED** -- `people["none"]` over that total. A *missing* `none`
##   key is a real zero and not an absence: `lib.rs` omits a zero adherent
##   count from `adherents` rather than writing it, so "no key" means "nobody
##   unaffiliated", and `_religion_pct(0, total)` is the honest render. The one
##   absence this cell can have is `total == 0`, and `_religion_pct` already
##   answers that with `—`.
func _religion_strip(parent: Control, faiths: int, total: int, unaffiliated: int) -> void:
	var strip := HBoxContainer.new()
	strip.add_theme_constant_override("separation", 8)
	strip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_religion_strip_cell(strip, "%d" % faiths, "FAITHS", "accent")
	_religion_strip_cell(strip, FactionRosterWindow._thousands(total), "ADHERENTS",
		"text_bright")
	_religion_strip_cell(strip, _religion_pct(unaffiliated, total), "UNAFFILIATED",
		"text_secondary")
	parent.add_child(strip)

## One cell. `hero2()` hard-codes `accent`, so the two non-accent cells the
## artboard draws (`--ink` and `--sec`) take the same size through
## `role_px("fs_hero_2")` with their own token -- the size stays in the role
## table either way, which is the part that must not become a literal.
func _religion_strip_cell(parent: Control, value: String, caption: String,
		token: String) -> void:
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_child(DccTheme.mono_label(value, token, DccTheme.role_px("fs_hero_2"), 0, true))
	## `.14em` at `--m2`, faint -- `mono()`'s spacing argument reads 1 as
	## roughly .12 em and 2 as roughly .22 em at these sizes, so 1 is the rung.
	col.add_child(DccTheme.mono_label(caption, "text_faint", DccTheme.FS_MICRO, 1))
	parent.add_child(col)

## The artboard's table: a colour swatch, the faith, its type, its share and
## its trend, sorted by share descending with a caret on the sorted column.
##
## The shape is taken from Azgaar's Fantasy Map Generator Religions editor,
## which is the closest comparable that already works over this data.
##
## # TYPE is the engine's; TREND has no source and is dashed
##
## - **TYPE** (organized / folk / cult / heresy) is read from
##   `civ_religion_vocabulary()`'s `type` key, which is
##   `cartalith_civ::religion_profile::RELIGION_PROFILES`' `kind` (FH-R2 R2-1,
##   Ruling CJ, 2026-10-18: the research document's draft classification of the
##   reference's seven, approved, and a stated derivation for the seven R2-1
##   religions). Until then this column was dashed on every row, because
##   `CIV_RELIGIONS` was a key and a label and a taxonomy inferred from the
##   labels would have been fabrication; the taxonomy now exists as authored
##   content in the engine, and this shell still infers nothing. **The engine
##   omits `type` where the profile has none** -- the unaffiliated row (`none`
##   has no profile) and `covenant_folk` (its source row names no
##   institution) -- and those cells stay `—`, with the reason in the note
##   below the table. A custom religion's row is keyed by its base (the belief
##   layer reports engine keys), so it shows its base's TYPE.
## - **TREND** (`▲ 2.1`). A trend needs two observations. `civ_belief_run()`
##   returns `{years, settlements, seeded, ...}` for the run just made and the
##   layer keeps no history -- `CivData::belief` is a single current state, it
##   is not persisted with the project, and `civ_snapshot_load()` restores
##   `territory` only, so the Timeline cannot supply a previous year either.
##   Every row's TREND is `—`.
##   **What would supply it:** either a per-run previous-share snapshot held in
##   this shell (cheap, but it would measure "since you last pressed Run",
##   which is not a year-over-year trend and would be a mislabelled column), or
##   a belief history in `CivData` that `civ_belief_run` appends to. The second
##   is the real answer and it is engine work.
##
## Both headings are drawn dim and are **not** pressable: TREND because a sort
## control over a column with no values is an affordance that cannot do
## anything, TYPE because FH-R2 R2-1 filled its values and added no sort over
## them (the artboard carries its one caret on SHARE). FAITH and SHARE are the
## two that sort.
func _religion_table(parent: Control, rows: Array, total: int) -> void:
	var types := _religion_types()
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var sw := Control.new()
	sw.custom_minimum_size.x = SWATCH_PX
	head.add_child(sw)
	_religion_sort_head(head, "FAITH", "faith", 0)
	head.add_child(_religion_col_label("TYPE", "text_faint", COL_TYPE_PX,
		HORIZONTAL_ALIGNMENT_LEFT, DccTheme.FS_MICRO, 1))
	_religion_sort_head(head, "SHARE", "share", COL_SHARE_PX)
	head.add_child(_religion_col_label("TREND", "text_faint", COL_TREND_PX,
		HORIZONTAL_ALIGNMENT_RIGHT, DccTheme.FS_MICRO, 1))
	parent.add_child(head)
	parent.add_child(_religion_hairline())

	var ordered := _religion_table_rows(rows)
	for i in ordered.size():
		var r: Array = ordered[i]
		var key: String = r[1]
		var line := HBoxContainer.new()
		line.add_theme_constant_override("separation", 8)
		line.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		## `role_px("row_min_h")` is `[0, 44]`; the desktop 0 means "the design
		## states no constraint", so the row keeps its content height there and
		## takes the 44 px touch floor on a tablet.
		line.custom_minimum_size.y = DccTheme.role_px("row_min_h")
		var chip := ColorRect.new()
		chip.color = _religion_color(key)
		chip.custom_minimum_size = Vector2(SWATCH_PX, SWATCH_PX)
		chip.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		chip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		line.add_child(chip)
		## The artboard inks the first row `--ink` and the rest `--sec`.
		var name_label := DccTheme.mono_label(_religion_label(key),
			"text_bright" if i == 0 else "text_secondary", DccTheme.FS_TINY, 0)
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		line.add_child(name_label)
		## The engine's TYPE word, inked `--dim` as the artboard's TYPE cells
		## are; dashed in `text_ghost` (`--dis`, the artboard's `— 0.0` ink)
		## only where the engine omitted the key (this function's header).
		if types.has(key):
			line.add_child(_religion_col_label(String(types[key]), "text_dim", COL_TYPE_PX,
				HORIZONTAL_ALIGNMENT_LEFT, DccTheme.FS_MICRO, 0))
		else:
			line.add_child(_religion_col_label("—", "text_ghost", COL_TYPE_PX,
				HORIZONTAL_ALIGNMENT_LEFT, DccTheme.FS_MICRO, 0))
		line.add_child(_religion_col_label(_religion_pct(int(r[0]), total),
			"text_secondary", COL_SHARE_PX, HORIZONTAL_ALIGNMENT_RIGHT,
			DccTheme.FS_TINY, 0))
		line.add_child(_religion_col_label("—", "text_ghost", COL_TREND_PX,
			HORIZONTAL_ALIGNMENT_RIGHT, DccTheme.FS_TINY, 0))
		parent.add_child(line)
		parent.add_child(_religion_hairline())
	DccWidgets.note(parent, "TYPE is each faith's category from the engine's religion profile "
		+ "table; it is dashed for the unaffiliated row and for a faith whose profile names "
		+ "no category (The Covenant: its source names no institution). TREND is dashed "
		+ "because the belief layer keeps no history to compare a share against — "
		+ "a faith run reports only the run it just made and a Timeline snapshot restores "
		+ "territory only. Neither dash is a zero and neither is guessed.")

## Key -> the engine's TYPE word, for every built-in religion whose profile has
## one (`civ_religion_vocabulary()`'s `type`, omitted by the engine where there
## is none). Empty without the API or mid-generation (`engine_bridge.gd`
## answers `[]`), which dashes every TYPE cell -- the honest reading of "no
## engine answer", not a guess.
func _religion_types() -> Dictionary:
	var out := {}
	for e in bridge.civ_religion_vocabulary():
		var d: Dictionary = e
		if d.has("type"):
			out[String(d.get("key", ""))] = String(d["type"])
	return out

## The table's own row rule, at `--div` rather than `--hair`.
##
## `DccTheme.rule()` draws `line` (`--hair`, alpha .10), which is the rule
## BETWEEN regions; `Religion.dc.html` separates its table rows with
## `border-bottom:1px solid var(--div)` (alpha .07), the lighter rule used
## INSIDE a surface -- `line_soft` here, and `dcc_theme.gd` states that
## distinction in `line_soft`'s own comment. Three points of alpha, and it is
## the difference between a table and a stack of regions.
func _religion_hairline() -> Control:
	var r := ColorRect.new()
	r.color = DccTheme.c("line_soft")
	r.custom_minimum_size = Vector2(0, DccTheme.role_px("hairline"))
	r.mouse_filter = Control.MOUSE_FILTER_IGNORE
	r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	return r

## `rows` in the order the sort caret says.
##
## `_religion_sorted()` has already put them in descending share with a
## by-key tie-break, which IS the SHARE order and the artboard's default; the
## FAITH order re-sorts by the printed label so the list reads alphabetically
## the way the reader sees it, not by the underlying key.
func _religion_table_rows(rows: Array) -> Array:
	if _religion_sort != "faith":
		return rows
	var out := rows.duplicate()
	out.sort_custom(func(a, b): return _religion_label(String(a[1])).naturalnocasecmp_to(
		_religion_label(String(b[1]))) < 0)
	return out

## A pressable column heading: its own name, plus `▾` when it is the sorted one.
func _religion_sort_head(parent: Control, text: String, key: String, width: int) -> void:
	var b := Button.new()
	b.flat = true
	b.focus_mode = Control.FOCUS_NONE
	b.text = "%s %s" % [text, DccIcons.SYMBOLS["caret"]] if _religion_sort == key else text
	b.alignment = HORIZONTAL_ALIGNMENT_RIGHT if width > 0 else HORIZONTAL_ALIGNMENT_LEFT
	if width > 0:
		b.custom_minimum_size.x = width
	else:
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.add_theme_font_override("font", DccTheme.mono(1))
	b.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
	b.add_theme_color_override("font_color",
		DccTheme.c("accent") if _religion_sort == key else DccTheme.c("text_faint"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("text_bright"))
	b.add_theme_stylebox_override("normal", DccTheme.empty())
	b.add_theme_stylebox_override("pressed", DccTheme.empty())
	b.add_theme_stylebox_override("hover", DccTheme.empty())
	b.pressed.connect(func(): _religion_set_sort(key))
	parent.add_child(b)

## Column-head handler: switches the adherence table between SHARE and FAITH order and refills the body. No-op when unchanged.
func _religion_set_sort(key: String) -> void:
	if _religion_sort == key:
		return
	_religion_sort = key
	if _religion_body != null and is_instance_valid(_religion_body):
		_clear_body(_religion_body)
		_fill_religion(_religion_body)

## A fixed-width cell. `clip_text` is deliberately NOT set: it collapses a
## `Label`'s `get_minimum_size().x` to 1, and beside a `SIZE_EXPAND_FILL`
## sibling -- which the FAITH column is -- the cell would vanish.
func _religion_col_label(text: String, token: String, width: int, align: int,
		size: int, spacing: int) -> Label:
	var l := DccTheme.mono_label(text, token, size, spacing)
	l.custom_minimum_size.x = width
	l.horizontal_alignment = align
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	return l

## The only way to turn the faith-divergence ring **off** in a world that can
## no longer draw it, and it exists because the alternative was measured.
##
## `_lbrelig_probe.gd`, 2026-09-03: turn the layer on over a live world, then
## generate another one -- `layer on=true  toggle drawn=false`. The overlay
## flag survives a world replacement (nothing in `_on_world_changed` clears it,
## and clearing it would silently undo the user's own choice), while the toggle
## that owns it is drawn only under the `live` branch below. The control was
## gone and the layer was still armed.
##
## Drawn ONLY when the flag is actually on, so a state that can show nothing
## does not grow a control that promises something. The note says plainly that
## the ring is drawing nothing right now, rather than leaving a checked box to
## imply otherwise.
##
## Guarded on the node and the method rather than assumed: `_build_religion()`
## runs while the workspace is being constructed, and this function is reached
## from the `no_world` branch that build hits first.
func _religion_stranded_layer(parent: Control) -> void:
	if app == null or app.viewport == null or not is_instance_valid(app.viewport):
		return
	var ov = app.viewport.overlay
	if ov == null or not is_instance_valid(ov) or not ov.has_method("faith_divergence_visible"):
		return
	if not ov.faith_divergence_visible():
		return
	DccWidgets.note(parent,
		"The faith-divergence ring is still switched on from an earlier world. It is drawing "
		+ "nothing here -- there is no adherence to compare against a ruler's religion -- and "
		+ "it will start drawing again by itself once a diffusion has run.")
	DccWidgets.toggle(parent, "Show on map", true,
		func(on: bool): app.viewport.overlay.set_faith_divergence_visible(on),
		"Switch the ring off. It is the same control the Adherence section carries once a "
		+ "diffusion has run; it appears here only because the layer is armed and that section "
		+ "is not being drawn.")

## Settlements the engine gives a population the head-counts can be summed
## from. Shared by the two sentences whose denominators differ because of it,
## so neither can drift from the other's idea of what "populated" means.
static func _religion_populated(places: Array) -> int:
	var n := 0
	for p in places:
		if int((p as Dictionary).get("population", 0)) > 0:
			n += 1
	return n

## Divergence pane body: the sentence and `compared` / diverged counts, the list of diverged settlements and the "Show on map" ring toggle.
## Definition is `map_overlay.gd::_faith_diverged`: a settlement whose plurality faith differs from its ruling faction's state religion. Unclaimed
## settlements have no ruler to differ from and are excluded from the count and from the drawing alike, so the number and the rings are the same set.
## The pane reports how many were compared, how many diverged and which ones (`_religion_diverged_rows`); the count alone left the map as the only
## way to find out where. Read-only: it toggles an overlay flag and never changes a faith.
func _religion_divergence(parent: Control, places: Array) -> void:
	var faiths := _religion_faction_column("religion")
	## `compared` is carried beside the divergence count for the same reason
	## `_religion_by_faction` carries its own: a settlement whose ruler has set
	## no religion, or which has no ruler, is in neither number. "0 settlements
	## no longer follow their ruler's faith" is true of a world where nobody has
	## a ruler with a faith at all, and reads as a measurement of agreement.
	var compared := 0
	var diverged: Array = []
	for i in places.size():
		var d: Dictionary = places[i]
		if not d.has("religion"):
			continue
		var f := int(d.get("faction", 0))
		if f <= 0 or f > faiths.size() or faiths[f - 1].is_empty():
			continue
		compared += 1
		if String(d["religion"]) != faiths[f - 1]:
			diverged.append(i)
	var n := diverged.size()
	## "State religion" rather than "faith", deliberately: a ruler who has set
	## `none` has set one, and `map_overlay.gd::_faith_diverged` compares
	## against it like any other value -- *"`none` on both sides is agreement,
	## not absence."* Saying "a ruler with a religion set" would have implied
	## the denominator counted rulers holding a faith, and it does not.
	if compared == 0:
		DccWidgets.note(parent, "No settlement here has a ruler whose state religion this "
			+ "shell could read, so there is nothing to compare a population against.")
	elif n == 0:
		DccWidgets.note(parent, "All %d settlement%s share their ruler's state religion."
			% [compared, "" if compared == 1 else "s"])
	else:
		DccWidgets.note(parent, "%d of %d settlements no longer share their ruler's state "
			% [n, compared] + "religion.")
	## Said whenever this denominator can differ from the head-count one above,
	## which is whenever the world holds a settlement with no population. Both
	## sentences count settlements and they count DIFFERENT settlements: the
	## roll-up sums people, and this compares two religion keys, which a
	## settlement of nobody has exactly as much as a city does.
	if compared > 0 and _religion_populated(places) < places.size():
		DccWidgets.note(parent, "That count is over religion keys, not over people — a "
			+ "settlement with no population has a leading faith and can differ from its "
			+ "ruler, so it is compared here even though it is in none of the head-counts "
			+ "above.")
	_religion_diverged_rows(parent, places, faiths, diverged)
	DccWidgets.toggle(parent, "Show on map", app.viewport.overlay.faith_divergence_visible(),
		func(on: bool): app.viewport.overlay.set_faith_divergence_visible(on),
		"Draws a broken ring outside the pin of every settlement whose plurality faith is not "
		+ "its faction's state religion. A broken ring rather than a religion colour on purpose: "
		+ "the plurality map would be a recolour of the faction wash the map already draws, "
		+ "because every settlement is seeded from its faction's own religion and the model "
		+ "fixates rather than mixes. The difference is the only part that is new information.")

## The ring's text twin: **which** settlements diverged, not just how many.
##
## The map draws one bit per pin and the sentence above draws one number; a
## reader who wants to act on either had to hover every pin on the map to find
## the ones carrying a ring. This is the same set, by construction -- it is
## built from the same comparison in the same pass -- and each row is the
## established dock vocabulary for a settlement (`_settlement_row` above): a
## `DccWidgets.action` that pins it in the right dock, which is what clicking
## it on the map does.
##
## Drawn only when there is at least one. A group headed "0 diverged" is an
## empty container that reads as a missing list rather than as an absence, and
## the sentence above already states the absence in words.
##
## **Not a second definition of divergence.** The caller passes the indices it
## already computed against `map_overlay.gd`'s `_faith_diverged` rule (no
## religion key, no ruler, an unread roster row -- none of them a divergence),
## so this function cannot drift from the ring. It formats; it does not decide.
func _religion_diverged_rows(parent: Control, places: Array, faiths: PackedStringArray,
		diverged: Array) -> void:
	if diverged.is_empty():
		return
	var grp := DccWidgets.group(parent, "%d diverged" % diverged.size(), diverged.size() <= 12)
	## FH-R1: a ruler holding a custom religion is NAMED by it; `faiths` (the
	## engine keys) still decided the divergence, so the base is said too.
	var ruler_names := _religion_faction_column("religion_name")
	for i in diverged:
		var d: Dictionary = places[i]
		var place_name := String(d.get("name", "")).strip_edges()
		if place_name.is_empty():
			place_name = "— unnamed"
		var pop := int(d.get("population", 0))
		var ad: Dictionary = d.get("adherents", {})
		var here := String(d["religion"])
		var ruler := faiths[int(d.get("faction", 0)) - 1]
		var ruler_label := _religion_label(ruler)
		var fi := int(d.get("faction", 0)) - 1
		if fi >= 0 and fi < ruler_names.size() and ruler_names[fi] != "":
			ruler_label = "%s (as %s)" % [ruler_names[fi], ruler_label]
		## `has(here)` rather than `get(here, 0)`: `lib.rs` omits a zero
		## adherent count from `adherents` entirely, so a missing key is "no
		## head-count for this faith", and `_religion_pct(0, pop)` would print
		## a flat `0.0%` beside the name of the faith that leads the town.
		var share := _religion_pct(int(ad[here]), pop) if ad.has(here) else ""
		var b := DccWidgets.action(grp, "%s — %s%s, ruler %s" % [place_name,
			_religion_label(here), (" " + share) if share != "" else "",
			ruler_label],
			func(): _religion_pin(int(i)))
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.tooltip_text = ("Pin this settlement in the right dock (same as clicking it on the "
			+ "map). Which of the two a faction's religion IS has not been decided -- "
			+ "so neither is called the wrong one.")

## Pin a settlement in the right dock, exactly as `_settlement_row` does.
##
## Re-reads `bridge.settlements()` rather than closing over the dictionary the
## row was built from: this dock is rebuilt on a roster edit, and a captured
## dictionary would pin the adherence a *previous* fill saw. The index is the
## same list position `_fill_settlements` uses, which is what
## `on_settlement_selected` expects.
func _religion_pin(index: int) -> void:
	var places := bridge.settlements()
	if index < 0 or index >= places.size():
		return
	app.arm_tool("inspect")
	app.select("settlement", index)  ## PC-1: the one selection

## Each faction's own religious composition, and whether its people still hold
## the state religion its ruler has set.
##
## # The gap this closes was measured, not assumed
##
## `_faithmeasure_probe.gd`, 2026-09-03, over a real generated world with three
## factions given three different faiths: at 384x256 / 50 years **one** faction's
## summed adherents put a different faith in the plurality than the roster's own
## Religion dropdown holds; at 160x112 / 25 years, **two**. Nothing in this shell
## showed that. The roster window's inspector *edits* the flag
## (`_religion_choice`), `right_dock.gd`'s Faction context
## *prints* the flag ("State religion"), and the roll-up above this is
## world-wide. A faction is where the hand-set flag and the simulated population
## meet, and it had no surface.
##
## # It reports the disagreement; it deliberately does not resolve it
##
## `RELIGION_DIFFUSION_SCOPE.md` §4 is the port's one open fork on this
## subsystem: *"is a faction's state religion still the player's hand-set
## `civFactionReligion` flag ... or does it become the derived plurality"* --
## explicitly milestone 5's decision, not milestone 1's. So both are printed as
## what they are, the flag is never called stale or wrong, and neither is named
## the faction's real religion. Naming a winner here would settle an owner
## decision in a dock row.
##
## # Denominator
##
## The percentages are over the summed **adherents**, not over
## `get_factions()`' own `population` column. Those two are equal whenever the
## layer is live -- `SettlementReligionState::adherents` returns exactly `pop`
## for every settlement -- but summing the counts makes the shares add to 100 %
## by construction rather than by that equality holding, and it means a
## settlement the layer does not cover is absent from both sides of the
## fraction instead of only the top.
##
## The settlement that is absent in practice is not the uncovered one -- the
## engine's guard is all-or-nothing, so there are none -- it is the one created
## at population 0, whose `adherents` dictionary arrives empty. Measured on
## seed 77021 at 256x192, that is 158 of 173 settlements, and Aurelia's
## composition line is summed over 4 of its 22. The row states that count
## rather than leaving the shares to read as the whole faction.
func _religion_by_faction(parent: Control, places: Array) -> void:
	var rows := bridge.get_factions()
	if rows.is_empty():
		## Reachable while a generate is in flight: `EngineBridge.get_factions`
		## returns `[]` on `generating` where `settlements()` may still answer
		## from the previous world. Said rather than skipped -- a breakdown that
		## silently omits its own middle level reads as "this world has no
		## factions", which is a different and false claim.
		DccWidgets.note(parent, "— the faction roster is not readable right now (a world is "
			+ "being generated), so there is no per-faction breakdown to draw")
		return
	## One pass over the settlements, keyed by the faction id
	## `get_settlements()` reports -- not by position, so a roster gap cannot
	## shift one faction's people onto its neighbour (the same reason
	## `_religion_faction_column` writes `out[id - 1]` rather than appending).
	var people := {}   ## faction id -> {religion key: adherents}
	var covered := {}  ## faction id -> settlements that carried the keys
	var held := {}     ## faction id -> settlements assigned to it at all
	## faction id -> settlements the head-counts below actually come from.
	## Distinct from `covered`: `adherents` is empty for a settlement created
	## at population 0, so `covered` can be 22 while the composition line is
	## summed over 4. Carried so that line can print its own denominator
	## instead of reading as the whole faction.
	var counted := {}
	for p in places:
		var d: Dictionary = p
		var f := int(d.get("faction", 0))
		held[f] = int(held.get(f, 0)) + 1
		if not d.has("religion"):
			continue
		covered[f] = int(covered.get(f, 0)) + 1
		if int(d.get("population", 0)) > 0:
			counted[f] = int(counted.get(f, 0)) + 1
		if not people.has(f):
			people[f] = {}
		var ad: Dictionary = d.get("adherents", {})
		for k in ad.keys():
			people[f][k] = int(people[f].get(k, 0)) + int(ad[k])

	## `compared` is carried beside `disagree` on purpose. A faction with no
	## settlements, or none the layer covers, has no plurality to compare and is
	## counted in neither -- so the all-agree sentence below says how many
	## factions it actually examined rather than claiming something about every
	## row in the group, some of which are dashed.
	var disagree := 0
	var compared := 0
	for r in rows:
		var d: Dictionary = r
		var plurality := _religion_faction_plurality(people.get(int(d.get("id", 0)), {}))
		if plurality == "":
			continue
		compared += 1
		if plurality != String(d.get("religion", "")):
			disagree += 1
	if compared == 0:
		DccWidgets.note(parent, "No faction has settlements this belief layer covers, so there "
			+ "is nothing to compare against the state religions below.")
	elif disagree == 0:
		DccWidgets.note(parent, "All %d faction%s with people in them hold the faith their "
			% [compared, "" if compared == 1 else "s"] + "ruler has set.")
	elif disagree == 1:
		DccWidgets.note(parent, "1 faction's people no longer put its state religion first, "
			+ "of %d compared." % compared)
	else:
		DccWidgets.note(parent, "%d factions' people no longer put their state religion first, "
			% disagree + "of %d compared." % compared)

	var grp := DccWidgets.group(parent, "%d factions" % rows.size(), rows.size() <= 8)
	for r in rows:
		_religion_faction_row(grp, r, people, covered, held, counted)
	## Settlements under no ruler are not in `get_factions()` at all -- it
	## enumerates `1..=count` and skips Unclaimed -- so without this row they
	## would vanish silently from a breakdown that reads as complete. Drawn
	## only when there are any: a world where every settlement is claimed
	## should not carry an empty partition. Measured as reachable but not
	## generated: `_faithmeasure_probe.gd` found `unclaimed=0` on both worlds
	## it ran, and `FactionRoster::remove_last` reverts a removed faction's
	## settlements to `0`, which is how one appears.
	if int(held.get(0, 0)) > 0:
		_religion_faction_row(grp, {"id": 0, "name": "Unclaimed", "religion": ""},
			people, covered, held, counted)

## The largest summed faith in one faction, or `""` when there is nothing to
## take a plurality of.
##
## `""` is not a religion key and cannot collide with one: `"none"` is a real
## answer here, meaning most of these people follow no religion, exactly as
## `SettlementReligionState::plurality` reports it per settlement. Ties go to
## the lower key so two reads of one world order them the same way, matching
## `_religion_sorted`'s own tie-break.
static func _religion_faction_plurality(counts: Dictionary) -> String:
	var rows := _religion_sorted(counts)
	return "" if rows.is_empty() else String(rows[0][1])

## One faction's row: its name and state religion, its composition, and the one
## sentence that says whether those two agree.
##
## Three absences, each dashed with the reason that produced it rather than
## with a `0`:
##
## - **no settlements** -- a faction with territory but no towns, or one whose
##   settlements were all reassigned. There is no population to hold a faith,
##   which is not the same as a secular one;
## - **not covered** -- it has settlements and the belief layer does not carry
##   them. Unreachable while `CivData::belief_current` is all-or-nothing
##   (`belief.len() == settlements.len()` or no layer at all), and printed
##   rather than assumed away because that guard lives in another crate;
## - **population 0** -- covered settlements whose head-counts all floor to
##   nobody. The shares exist; the people do not.
func _religion_faction_row(parent: Control, row: Dictionary, people: Dictionary,
		covered: Dictionary, held: Dictionary, counted: Dictionary) -> void:
	var f := int(row.get("id", 0))
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 0)
	var fname := String(row.get("name", "")).strip_edges()
	if fname.is_empty():
		fname = "Faction %d" % f
	var state := String(row.get("religion", ""))
	## Unclaimed is passed a deliberately empty key, because it has no ruler to
	## set one -- distinct from a ruler who has set `none`, which is a choice.
	## FH-R1: a custom state religion prints its own name (and what it behaves
	## as); `state` stays the engine key for the comparisons below.
	DccWidgets.note(box, "%s — state religion %s" % [fname,
		"— (no ruler to set one)" if state.is_empty() else _faction_religion_label(row)])

	var counts: Dictionary = people.get(f, {})
	var total := 0
	for k in counts.keys():
		total += int(counts[k])
	if int(held.get(f, 0)) == 0:
		DccWidgets.note(box, "— no settlements, so no population to hold a faith")
	elif int(covered.get(f, 0)) == 0:
		DccWidgets.note(box, "— the belief layer does not cover this faction's settlements; "
			+ "run the diffusion again")
	elif total == 0:
		DccWidgets.note(box, "— no adherents to count (population 0); the shares exist, the "
			+ "head-counts round to nobody")
	else:
		_religion_bar(box, counts, total)
		var parts := PackedStringArray()
		for r in _religion_sorted(counts):
			parts.append("%s %s %s" % [_religion_swatch_glyph(r[1]), _religion_label(r[1]),
				_religion_pct(r[0], total)])
		## The denominator, for the same reason the world headline now carries
		## one: on seed 77021 Aurelia's composition is summed over 4 of its 22
		## settlements, the other 18 being population 0, and the line read as
		## the whole faction.
		var n_counted := int(counted.get(f, 0))
		var n_held := int(held.get(f, 0))
		DccWidgets.note(box, "%s people · %s" % [FactionRosterWindow._thousands(total),
			" · ".join(parts)])
		if n_counted < n_held:
			DccWidgets.note(box, "— from %d of its %d settlements; the other %d have no "
				% [n_counted, n_held, n_held - n_counted]
				+ "population to count and are in neither side of these shares")
		## The comparison, and the only place the two models are set beside each
		## other. Never a verdict -- see this block's own header on §4.
		var plurality := _religion_faction_plurality(counts)
		if state.is_empty():
			pass
		elif plurality == state:
			pass
		elif state == "none":
			DccWidgets.note(box, "Its ruler has set no state religion, and %s leads its people."
				% _religion_label(plurality))
		else:
			DccWidgets.note(box, "Its state religion is %s; %s leads its people. Which of the "
				% [_faction_religion_label(row), _religion_label(plurality)]
				+ "two a faction's religion IS has not been decided -- the dropdown stays "
				+ "authoritative for diplomacy (relations.rs' religion term reads the flag, "
				+ "not this), and this is not where the choice "
				+ "is made.")
	parent.add_child(box)

## The culture half of the staleness question, which the engine deliberately
## cannot answer.
##
## `CivData::belief_current`'s own doc: *"Known and deliberately not covered:
## culture. It feeds compat on every diffusion step, not the seed, so a
## culture edit leaves a layer that was correctly seeded and diffused under
## the old culture."* The engine will keep reporting that layer current,
## correctly by its own definition, so this warning is the only place a user
## can learn it. Derived from `belief_step`'s signature -- `culture_of` is the
## argument the engine's key omits -- rather than from whichever input came to
## mind.
func _religion_culture_warning(parent: Control) -> void:
	if _religion_status.is_empty():
		return
	var now := _religion_faction_column("culture")
	if now == _religion_culture_key:
		return
	## Written as visible prose rather than through `DccWidgets.stale_mark()`.
	## That helper is a four-character "stale" `Label` whose own doc records
	## it has had **no caller repo-wide since 2026-09-01** and is scheduled for
	## deletion beside the dead row type it belongs to; claiming it here would
	## make that comment false in a file this pass does not own, and would
	## trade a paragraph the reader needs for one word they cannot act on.
	DccWidgets.note(parent,
		"STALE — a faction's culture has changed since that run. Culture feeds the "
		+ "religion/culture "
		+ "compatibility term on every diffusion step, but the engine's staleness guard covers "
		+ "only what the layer was SEEDED from -- the settlement list, the roster's religion "
		+ "column and each settlement's faction -- so it still reports this layer current. "
		+ "The adherence above was diffused under the old culture. Run again to pick the new "
		+ "one up; it re-seeds, so the previous run's spread is discarded.")

## One settlement: its plurality with a share, then every faith present.
##
## `d.has("religion")` rather than `d.get("religion", "none")`: a settlement
## missing the key while its neighbours carry it means `belief_current()`
## returned a slice shorter than the settlement list, which is a shape
## mismatch and not a secular town. It is dashed with that reason instead of
## printing a faith or a blank.
##
## # The population-0 row used to drop the one fact it had
##
## A settlement created at `pop:0` gets an empty `adherents` dictionary (see
## `_religion_totals`' header for why), so `_religion_sorted` returns nothing
## and this row printed only the dash. Its `religion` key is real and was
## thrown away -- while the roll-up above counted it in "leads N settlements".
## Measured on seed 77021 at 256x192: **43 settlements were led by a faith and
## not one of their 43 rows named it**, so the only two numbers a reader could
## reconcile were 20 and 23 against a list that showed neither. The plurality
## is now printed with the reason there is no percentage beside it, which is
## the same dash-with-its-reason the missing-key branch above uses.
func _religion_row(parent: Control, data: Dictionary) -> void:
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 0)
	var place_name := String(data.get("name", ""))
	if place_name.is_empty():
		place_name = "— unnamed (no name set on this settlement)"
	## No tooltip on this row, and not an oversight: `DccWidgets.note()`
	## returns a `Label`, whose Godot default `mouse_filter` is
	## `MOUSE_FILTER_IGNORE`, so a `tooltip_text` set on one can never be
	## picked and never shows. Anything a reader must know is printed.
	DccWidgets.note(box, "%s · %s people" % [place_name,
		FactionRosterWindow._thousands(int(data.get("population", 0)))])
	if not data.has("religion"):
		DccWidgets.note(box, "— no adherence for this settlement: the belief layer covers a "
			+ "different settlement list than the one drawn here. Run the diffusion again.")
		parent.add_child(box)
		return
	var pop := int(data.get("population", 0))
	var adherents: Dictionary = data.get("adherents", {})
	_religion_bar(box, adherents, pop)
	var parts := PackedStringArray()
	for r in _religion_sorted(adherents):
		parts.append("%s %s %s" % [_religion_swatch_glyph(r[1]), _religion_label(r[1]),
			_religion_pct(r[0], pop)])
	if parts.is_empty():
		## Reachable only for a settlement of population 0: every share is
		## real but every head-count floors to nothing. The leading faith is
		## still known -- `religion` is emitted from the share vector, not from
		## the counts -- so it is named, and the share is dashed rather than
		## printed as a number this settlement cannot support.
		DccWidgets.note(box, "%s %s — no population to count, so no share: the belief layer "
			% [_religion_swatch_glyph(String(data["religion"])),
				_religion_label(String(data["religion"]))]
			+ "gives this settlement a leading faith and no head-count")
	else:
		DccWidgets.note(box, " · ".join(parts))
	parent.add_child(box)

## A 100 % stacked bar, and deliberately not a slider.
##
## `GUI_GAP_REGISTER.md` §57's audit killed the obvious version: *"a read-only
## proportion bar would grow a grabber on the phone"*, because `phone_fit()`
## walks every Control under the dock and unconditionally re-styles an
## `HSlider` with a 22 dp accent thumb. This is an `HBoxContainer` of
## `ColorRect`s sized by stretch ratio -- no `Range`, nothing for that pass to
## find, and the container is one `phone_fit` already sets to
## `MOUSE_FILTER_PASS` so a flick on it still scrolls the sheet.
##
## Each rect is `MOUSE_FILTER_IGNORE`: a `ColorRect` defaults to `STOP` and is
## matched by none of `phone_fit`'s three unblocking rules (it is not a
## `BoxContainer`, not a bare `Control`, not a `Button`), so left alone every
## bar in a 200-settlement list would be a strip that swallows the gesture.
##
## **Colour never carries the meaning here.** Every segment is named in the
## line under the bar with its own percentage, in the same order; the bar is a
## second encoding of a list that is already complete without it -- which is
## the documented mitigation for a categorical palette that cannot be made
## colourblind-safe at eight entries.
func _religion_bar(parent: Control, counts: Dictionary, total: int) -> void:
	var bar := HBoxContainer.new()
	bar.add_theme_constant_override("separation", 1)
	bar.custom_minimum_size.y = 6
	bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var rows := _religion_sorted(counts)
	if total <= 0 or rows.is_empty():
		## An empty bar would read as a measured zero. Draw nothing at all --
		## the line under it says why in words.
		return
	for r in rows:
		var seg := ColorRect.new()
		seg.color = _religion_color(String(r[1]))
		seg.mouse_filter = Control.MOUSE_FILTER_IGNORE
		seg.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		seg.size_flags_stretch_ratio = maxf(0.001, float(r[0]))
		bar.add_child(seg)
	parent.add_child(bar)

## `{key: count}` as `[count, key]` rows, largest first, ties broken by key so
## two runs of the same world list them in the same order.
static func _religion_sorted(counts: Dictionary) -> Array:
	var rows: Array = []
	for k in counts.keys():
		var n := int(counts[k])
		if n > 0:
			rows.append([n, String(k)])
	rows.sort_custom(func(a, b): return a[0] > b[0] if a[0] != b[0] else a[1] < b[1])
	return rows

## `CIV_RELIGIONS[0]`'s own label is "None / secular", which reads as a
## missing value in a list of faiths. This says what it means: `RELIGION_NONE`
## is *"the unaffiliated share of the population, not an absent value"* --
## that constant's own doc comment.
static func _religion_label(key: String) -> String:
	if key == "none":
		return "No religion"
	return String(RELIGION_LABELS.get(key, key.capitalize()))

## The `CIV_RELIGIONS` labels `String.capitalize()` does not reproduce: six of
## the seven FH-R2 R2-1 appended on 2026-10-12, copied from
## `cartalith_civ::roster::CIV_RELIGIONS` (`one_god` would otherwise read "One
## God" for "The One God"; `spirit_ways` capitalises to its label and is not
## here). Every reference key capitalises to its own label. Must match the
## engine's labels; a key missing here still renders, capitalised. Read by
## `_religion_label` here, `map_overlay.gd::_faith_label` and
## `right_dock.gd`'s State religion field.
const RELIGION_LABELS := {
	"one_god": "The One God",
	"revealed_law": "The Revealed Law",
	"covenant_folk": "The Covenant",
	"the_path": "The Middle Path",
	"mysteries": "The Mysteries",
	"god_king": "The Divine Throne",
}

## FH-R1 (`FACTION_HUB_DESIGN.md` §6 R1): a faction row's STATE religion as a
## person reads it. `get_factions()` keeps `religion` as the ENGINE key (a
## custom religion's base, "none" for a dangling one) so every comparison
## against a settlement's plurality stays like-for-like, and adds
## `religion_name` only when the stored choice is a custom religion. A custom
## one also says what it behaves as, because every share printed beside it
## counts the base faith; a dangling one prints its "Missing religion" name
## alone. Never prints a raw `custom:<id>`.
static func _faction_religion_label(row: Dictionary) -> String:
	var key := String(row.get("religion", ""))
	if row.has("religion_name"):
		if bool(row.get("religion_missing", false)):
			return String(row["religion_name"])
		return "%s (as %s)" % [String(row["religion_name"]), _religion_label(key)]
	return _religion_label(key)

## A share, and the two ways it can fail to be one.
##
## `—` when there is no denominator (a settlement of population 0): that is
## not a share of zero, it is no share, and the row beside it says why.
##
## `<0.1%` when a real, nonzero count rounds below the last printed digit.
## `lib.rs` omits a zero adherent count from `adherents` entirely, so every
## count reaching here has at least one follower -- and a live 96x64 world
## put three congregations of one or two people in front of this formatter,
## every one of which `%.1f%%` rendered as `0.0%`. A reader cannot tell that
## from a defaulted zero, which is the failure `MISTAKES.md` counts five of.
static func _religion_pct(n: int, total: int) -> String:
	if total <= 0:
		return "—"
	var pct := 100.0 * float(n) / float(total)
	if n > 0 and pct < 0.05:
		return "<0.1%"
	## And the same at the top end: a row must not read `100.0%` while the
	## rows under it list other faiths. `map_overlay.gd`'s hover card carries
	## the same pair of guards for the same reason.
	if n < total and pct > 99.95:
		return ">99.9%"
	return "%.1f%%" % pct

## Marks the unaffiliated slot apart from the seven faiths **by shape**, not by
## its grey swatch alone.
##
## What identifies a row is its name, which is always printed -- the bar is a
## second encoding of a list that is already complete. This glyph carries the
## one distinction the names alone blur: "No religion" is a row in the same
## list as seven faiths and is not one of them.
static func _religion_swatch_glyph(key: String) -> String:
	return "◇" if key == "none" else "◆"

## Derived, not hand-authored, for the reason `belief.rs`'s own module doc
## gives for refusing a 56-cell compatibility matrix: *"a matrix of 8
## religions x 7 cultures would be 56 magic numbers with no basis ... and no
## answer when somebody adds a ninth religion."* A hue rotation keyed by
## position in `CIV_RELIGIONS` extends by construction and is reproducible.
##
## The golden angle is the engine's own rule for the same problem --
## `civ_faction_color` rotates by it for any faction past the hand-picked six,
## explicitly so appended entries stay distinct. `none` is outside the
## rotation entirely: it is not a faith and must not read as one.
static func _religion_color(key: String) -> Color:
	if key == "none":
		return Color(0.42, 0.45, 0.47)
	var idx := 0
	for i in RELIGION_KEYS.size():
		if RELIGION_KEYS[i] == key:
			idx = i
			break
	return Color.from_hsv(fposmod(0.08 + 0.381966 * float(idx), 1.0), 0.55, 0.86)

## `cartalith_civ::roster::CIV_RELIGIONS`' key order, for the hue rotation
## above only. Not a second vocabulary: `civ_religion_vocabulary()` is the
## authority and a key this list does not carry still renders -- it just takes
## slot 0's hue. Kept local so a colour lookup does not have to call the
## engine once per settlement row.
##
## FH-R2 R2-1 (2026-10-12) appended seven religions to `CIV_RELIGIONS`; they are
## appended here in the same order, so every reference religion keeps its hue
## and a hand-picked new religion gets its own rather than slot 0's.
const RELIGION_KEYS := ["none", "sun_cult", "earth_mother", "sea_lords", "sky_pantheon",
	"ancestor_rites", "flame_creed", "old_gods",
	"one_god", "revealed_law", "covenant_folk", "the_path", "mysteries", "spirit_ways", "god_king"]

## The Religion table's column widths, from `Religion.dc.html`'s own inline
## `width:` values -- swatch 12, TYPE 56, SHARE 44, TREND 40.
##
## **These are the four figures in this pass that no `DccTheme` role carries,
## and they are stated here rather than routed through a role that would be the
## wrong one.** `ROLE` holds type sizes, region boxes, bar interiors, dock
## interiors, control padding and five density-varying widths; it has no table
## geometry at all, because §6 of `04-left-dock.md` describes no table. Naming
## them once, beside the palette they sit in, is the closest this shell gets to
## a token for them; picking `slider_track_w` or `w_popover` because the number
## happened to be near would be worse than a literal, since it would move when
## that control moved.
const SWATCH_PX := 12
## Width in px of the Religion table's TYPE column (header and rows): the design's inline `width:56px` (`Religion.dc.html`, per the block above). No theme role carries it.
const COL_TYPE_PX := 56
## Width in px of the Religion table's SHARE column: the design's inline `width:44px` (`Religion.dc.html`, per the block above). No theme role carries it.
const COL_SHARE_PX := 44
## Width in px of the Religion table's TREND column: the design's inline `width:40px` (`Religion.dc.html`, per the block above). No theme role carries it.
const COL_TREND_PX := 40

## One column of the faction roster as a `faction - 1` indexed array, matching
## `map_overlay.gd`'s `_faction_colors` convention.
##
## `get_factions()` enumerates ids `1..n` (it skips Unclaimed, `lib.rs`'s own
## range), so a row's `id` is written straight into `id - 1` rather than
## trusted to arrive in order -- a gap would otherwise shift every faction
## after it onto its neighbour's religion.
func _religion_faction_column(field: String) -> PackedStringArray:
	var rows := bridge.get_factions()
	var out := PackedStringArray()
	for r in rows:
		var d: Dictionary = r
		var id := int(d.get("id", 0))
		if id <= 0:
			continue
		while out.size() < id:
			out.append("")
		out[id - 1] = String(d.get(field, ""))
	return out

## Run the diffusion, then bring every surface that reads it back in step.
##
## The culture snapshot is taken **after** the run and from the same roster the
## run read, so the warning it drives cannot fire against the run that just
## happened.
func _religion_run() -> void:
	_religion_status = bridge.civ_belief_run(_religion_years)
	_religion_culture_key = _religion_faction_column("culture")
	## Re-reads `get_settlements()`, which only now carries the `religion` and
	## `adherents` keys, and pushes both halves of the divergence test into the
	## overlay.
	_refresh_civ_data()
	if _religion_body != null and is_instance_valid(_religion_body):
		_clear_body(_religion_body)
		_fill_religion(_religion_body)

# -- Timeline (`TIMELINE_SCOPE.md` milestone 6) --------------------------------
#
# Built as a sixth L2 category in THIS workspace's left dock, alongside
# Settlements/Population/Economy/Politics/Culture above, rather than a new
# `right_dock.gd` CTX_* context. The precedent this milestone's own brief
# pointed at was `right_dock.gd`'s CTX_SCULPT/CTX_JOURNEY, and **neither is a
# context any more** -- both were converted to appended `TOOL_*` sections under
# the owner's "selection wins; the tool appends a section" ruling (Sculpt
# 2026-09-03, Journey 2026-09-04), which only sharpens the argument below:
# both are driven by an actual map TOOL arming (`app.tool_armed`) tied to
# viewport interaction -- Sculpt shows the live stamp stack while the Sculpt
# tool is armed or a stroke just ended; Journey appends its results panel below
# whatever is selected while the JOURNEY tool is armed. (That last clause read
# "swaps the whole INFRA region" until 2026-09-04 -- written in the same pass
# that stopped it being true, which is the failure mode this file's own
# preflight table calls "a reworded reason that is still false". It swaps
# nothing now.) Timeline has no map click of its own: add year / goto year /
# run simulation are all pure state edits with no tool to arm, exactly like
# THIS FILE's own Settlements/Population/Politics categories already are
# (click a row, pin something, done). Given that, `DccWidgets.category()` --
# this file's own established vocabulary, used five times already above -- is
# the correctly-scoped precedent, not `right_dock.gd`'s tool-armed dispatch.
#
# Also deliberately NOT wired into `dcc_shell.gd`'s own `timeline_bar`/
# `timeline_row` (`_build_timeline()` there -- the empty bottom strip
# `DCC_CONTROL_INDEX.md` §10 reserves, shown for civilization (was
# civilization/infrastructure before the 2026-08-20 domain merge -- one
# surviving id already covers both), `app.gd`'s `_on_workspace_changed`).
# `TIMELINE_SCOPE.md` §4's own
# words: "if you're unsure whether a given shell region is the discrete
# scrub mechanism vs the continuous six-toggle feature, stop and default to
# building your own dedicated panel rather than risking the wrong one." That
# bar is one fixed-height HBox row -- no room for a year-pill list, an add-
# year field, three filter checkboxes AND the whole collapse-sim form -- and
# §10 never disambiguates whether ITS OWN scrub track is meant for this
# discrete `civTimeline` or the still-open six-toggle continuous simulation.
# Left untouched rather than risk building into the wrong one; this category
# is the "dedicated panel" that note calls for instead.
# *Superseded since:* the bar was wired afterwards as a second view of the same
# `CivData::year` (`dcc_shell.gd`'s timeline strip, over `civ_goto_year()`/
# `get_civ_year()`). This category stays the full panel; the bar is the compact
# scrubber. The paragraph above is kept as the reason the panel exists.
#
# `get_settlements()` (`lib.rs`) now carries a real `tid` field (previously a
# disclosed gap here -- `NamedSettlement` had one at the Rust level but
# nothing exported it). The three filters are all marks keyed by it, pushed by
# `_tl_push_marks` beside the whole rosters: "Exist only" hands over the active
# year's `civ_year_diff().present` tids, and the overlay leaves the rest out
# (`_tl_absent`; until 2026-12-22 a shortened list was pushed, so a click
# opened another town). "Ghost removed"/"Highlight
# new" style individual pins (CV-03, closed 2026-09-28): the halo keys
# on `civ_year_diff().added`, and the fade draws the previous recorded year's
# removed settlements from `civ_year_diff_removed()` -- see `_tl_push_marks`
# and `map_overlay.gd::set_timeline_marks`. Ways follow the same three filters
# since 2026-09-28: `get_roads()` carries a generated way's `tid`, *Exist only*
# leaves ways out too, and removed ways ghost from
# `civ_year_diff_removed_ways()`.

## `open_timeline_category()` stood here until 2026-09-01 and had no caller.
## Its own doc named one twice -- `app.gd`'s timeline strip, which pressed
## this dock's Politics accordion from a button the 2026-08-31 strip rewrite
## removed. `app.gd`'s §10 header records that removal and why: the strip that
## replaced it is a transport, a speed pill group, six layer toggles and a
## scrub track, not a pointer at this panel. Deleted rather than kept as a
## named entry point, because the argument for keeping it was ownership of the
## string "Politics", and its own body already conceded that
## `Workspace.open_category("Politics")` -- which every cross-domain jump in
## this shell uses -- is the shared version of the same search.

## v3 CIVIL ▸ POLITICS: *"Political change over time · #civTlAddYearBtn"* --
## **Timeline** since Ruling L (L236-247), which also gives it v3's SIMULATION
## category, as a closed expander.
##
## The recorded years, the scrubber, playback and the existence filters -- the
## timeline as a *record of political change*, which is what it actually is
## here: `civ_add_year` snapshots which settlements exist, and going to a year
## reloads that snapshot's territory.
##
## **v3 calls the scrubber program scope, and it stays here anyway.** Its
## reasoning is sound ("time is not a domain; every domain reads the current
## year") and the shell already reserves a bottom strip for it
## (`dcc_shell.gd`'s `timeline_bar`). But that strip is one fixed-height HBox
## row with no space for a year-pill list, an add-year field and three filter
## checkboxes, and `TIMELINE_SCOPE.md` §4's standing instruction is to build a
## dedicated panel rather than risk the wrong region. Moving it is a shell-
## frame change, not a menu change, so it is out of this pass's scope --
## recorded in `GUI_GAP_REGISTER.md` CV-24 rather than half-done.
func _build_timeline() -> void:
	var cat := DccWidgets.category(self, "Timeline", categories)
	_tl_body = cat
	## The two `bridge.generation_finished`/`bridge.world_loaded` connections
	## that used to live here are now `_build()`'s single pair, calling
	## `_on_world_changed()` -- which calls `_tl_on_world_changed()` below
	## alongside the other categories. For a long time this was the ONLY
	## subscriber in the file, which is exactly why the rest of the dock never
	## refreshed (RF-01); one connection point makes that hard to repeat.
	_rebuild_timeline()

# -- CIVIL ▸ Landmarks --------------------------------------------------------
#
# `design/landmark-generation/LANDMARK_UI_DESIGN.md`, built. This replaces v3's
# `Points of interest` category and the "Not built" stub that stood in it
# (`_build_poi`, deleted with this block) -- §1.1: *"the existing v3 category
# Points of interest, renamed, with its 'Not built' stub replaced."*
#
# **Why CIVIL and not WORLD**, restated here because it is measured rather than
# tasteful and the next reader will be tempted the same way §1.2 was: a WORLD
# parameter row calls `_mark_stale_from` then `_regenerate_live`
# (`world_workspace.gd:1113`, `:1140`), which calls `bridge.generate()` -- the
# whole world from stage 01, every time, because `generate()` is monolithic. A
# landmark cap slider on that path would re-run tectonics, erosion, hydrology
# and climate to move Waterfall from 40 to 41. CIVIL's recompute is a *button*
# (`_build_recompute` below), and a button-driven pass is also what makes the
# cap-vs-placed readout possible at all: "11 placed" is a fact about the last
# run, and a panel that silently re-ran on every drag would have no last run to
# report.
#
# **Every value here comes from the bridge and nothing is hardcoded.** The type
# vocabulary, the families, the classes, the caps and the funnels are all read
# from `landmark_*` on `EngineBridge`. If those methods are absent the category
# draws a disclosed empty state (`_lm_not_built`) rather than a list this file
# invented -- the same rule `menus.gd:233`'s `_todo` follows, one level up.
#
# **Cross-checked against GUI replacement stage 4's own authority,
# `design/dcc-environment-2026-08-31/spec/04-left-dock.md` §6a, 2026-09-01.**
# The two documents describe the same feature independently -- different
# section numbers, same ladder (`0,1,2,3,5,8,12,20,30,50,80,120,200`), same
# crowding range (0.25-2.00), same class set (CON/REG/LOC/CUL), same "types
# compete" toggle, same family bulk arm-all/off, same five-integer funnel --
# and every place they could conflict on a NUMBER, this file already reads
# the number from the bridge rather than copying either document's, which is
# what let one specific check settle clean: §6a.1 prints example class radii
# of 120/34/12/8 km, this port's real default is 200/34/10/6 km
# (`landmark.rs::DEFAULT_CLASS_RADIUS_KM`), and the two agree only on
# Regional -- because §6a's own table is illustrative UI-mockup arithmetic,
# not this engine's ground truth, and `_lm_class_radius()` below was already
# built to read the live value instead of either spec's number. Nothing in
# this pass changed a value for that reason. Two header-level rules this
# check found needed a decision of their own:
#
# - §6's "Landmarks is the floor" (closing whichever CIVIL category is open
#   falls back to Landmarks, never to nothing) is real accordion behaviour,
#   not styling, and this port's 13-category CIVIL accordion needs a floor
#   even more than the design's own four-wide one did -- an all-collapsed
#   CIVIL dock is a worse empty state than the prototype ever had to defend
#   against. Built: `_lm_enforce_floor()`, wired once at the foot of
#   `_build()` after every category in the shared `categories` group exists.
#   **Ruling L moved the floor to Populate** (L144) and builds Landmarks
#   closed (L162); the mechanism is unchanged -- `floor_category()` names it.
# - §6's `{{ lmCatCount }}` (an "N armed · N on the map" readout ON the
#   category header, visible before the accordion opens) is NOT built.
#   `DccWidgets.category()` returns only the body VBox and has no parameter
#   for one (its own doc comment names a `header_extra` the function it sits
#   above does not actually take), and the entry it appends to `categories`
#   reuses one `title` field as both the button's redraw source AND the
#   exact string `Workspace.open_category()` matches to jump here from
#   outside this file -- so writing a live count into it would silently
#   break every cross-domain "open Landmarks" jump the moment a sibling
#   category's own toggle next repainted this button from that same
#   (now-wrong) title. That factory is not this pass's to edit; disclosed
#   here rather than shipped as a readout that goes stale the instant a
#   neighbour is clicked.
#   **A way past that landed 2026-09-05, for Religion, and Landmarks could
#   take it too.** `_religion_build_head_count()` parents a `Label` to the
#   header `Button` instead of folding the count into its text:
#   `_toggle_category()` rewrites `btn.text` and `font_color` and touches no
#   child, so a child label survives every sibling's toggle and
#   `entry["title"]` is never touched. Landmarks is NOT converted here --
#   `_lm_rebuild()` and `_fill_landmarks()` are a different lane's rows and
#   the armed/placed counts would need their own refresh call -- but the
#   paragraph above should no longer be read as "this cannot be built".
#
# Places the design and what is buildable disagreed are marked **DIVERGENCE**
# in place, with the reason, rather than left for a reader to find by holding
# the artboard next to the running dock.

## §2.4's cap ladder, verbatim: `off · 1 · 2 · 3 · 5 · 8 · 12 · 20 · 30 · 50 ·
## 80 · 120 · 200`. Thirteen detents on a rounded 1-2-3-5 ladder, because "a
## linear 0-200 slider spends most of its travel in a range nobody wants" and
## the step from 1 to 2 deserves as much travel as the step from 120 to 200 --
## for a Continental-class type one versus two is the design of the world and
## 120 versus 200 means nothing.
##
## The slider therefore carries the ladder INDEX (0..12), never the cap, and
## `_lm_refresh_row()` rewrites the readout from this table -- the `fmt` closure
## `DccWidgets.slider()` installs (`dcc_widgets.gd:387`) would otherwise print
## the index. Index 0 is the detented zero stop, which reads `off`.
## Track width in px of a landmark cap row on tablet (both orientations). A labelled
## judgement, not a measurement of the canvas: with the glyph (13), badge (22),
## `[viewshed]` tag and the 44 px readout, 90 made the row 301 px, which forces the
## 320 px dock (`DccTheme.W_DOCK_TABLET`) open past its width (`_ds03fit_probe`);
## 48 brings it under the dock's ~279 px usable width. Never read it for desktop.
const LM_TABLET_TRACK_W := 48
const LM_LADDER: Array[int] = [0, 1, 2, 3, 5, 8, 12, 20, 30, 50, 80, 120, 200]

## §23's four classes, in §23's own order.
##
## This is the ONE place the panel assumes an order the bridge states
## positionally: `landmark_settings()` returns `class_radius_km` as a
## four-element `Array`, so something has to say which element is which.
## `landmark_set_class_radius()` takes the key, so only the READ is positional
## and a mis-ordered write is not possible.
const LM_CLASSES: Array[String] = ["continental", "regional", "local", "cultural"]
## Display name per landmark class key of `LM_CLASSES`, used in the class chips, counts and row tooltips.
const LM_CLASS_LABEL := {
	"continental": "Continental", "regional": "Regional",
	"local": "Local", "cultural": "Cultural",
}
## What a `[viewshed]` tag means, for a kind whose `needs_viewshed` is true
## (the engine's flag for "this scorer reads `Derived::vis`", whose observers
## are settlements and sampled roads -- `landmark.rs` `view_observers`). Shared
## by the desktop row and the phone caption so the two cannot drift.
const LM_VIEWSHED_WHY := ("Scored partly on line of sight: how well the site "
	+ "can be seen from settlements and roads.")
## Which element of `class_radius_km` the Crowding readout quotes. §4.1's own
## example sentence is about a *regional* landmark, and regional is the
## middle-of-the-road class most of §29's types fall in.
const LM_QUOTED_CLASS := 1

## The Crowding dial's own range and step, as one definition instead of three
## literals. §5's "Raise crowding to × N" chip has to know the ceiling it can
## honestly promise and the step it must land on, so a dial widened here cannot
## leave the chip offering a value the slider would then misreport.
##
## **The engine's ceiling is 3.0** (`landmark_bridge::CROWDING_MAX`), higher
## than this dial's, and `LandmarkReject::needs_crowding` is not clamped at all
## -- a figure of × 7.40 arrives meaning *"not at any setting"*. `_lm_fit_plan()`
## refuses rather than writing a number this dial could not show, which is the
## same choice `rejects.rs` made one layer down and for the same reason.
const LM_CROWDING_MIN := 0.25
## Crowding dial ceiling, 2.00. The engine's own ceiling is 3.0 per the block above (not re-checked here); the dial and fit chip refuse beyond this.
const LM_CROWDING_MAX := 2.00
## Crowding dial step, 0.05; the fit chip rounds its target up to a multiple of it.
const LM_CROWDING_STEP := 0.05

## §2.2's limiting-reason vocabulary: the engine's token -> the word the row
## prints. `at_cap` is the only one drawn in accent, which is what makes §2.2's
## "a panel where nothing is at cap has no accent on any second line" true by
## construction rather than by a rule someone has to remember.
const LM_LIMIT_WORD := {
	"at_cap": "at cap", "spacing": "spacing", "no_terrain": "no terrain",
	"candidates": "candidates", "disarmed": "off", "not_buildable": "not buildable",
	## `LandmarkLimit::Unrecorded`: a reopened project whose saved landmarks carry
	## no funnel for this type (written by a build with a different type table).
	"unrecorded": "not recorded",
	## `not_generated` had a row here until 2026-09-01. `LandmarkLimit` has seven
	## variants (`as_str()` in `landmark.rs`) and none of them is that token:
	## nothing in `landmark.rs` ever emitted it,
	## and the case it was written for -- a declared type with no generator --
	## reports `not_buildable`. Dropped rather than kept defensively, because
	## `_lm_limit_word`/`_lm_limit_why` below already answer an unknown token
	## honestly, by echoing it and saying this panel has no wording for it.
}
## The same four rows of §2.2's table, as the tooltip each token carries. Every
## reason other than `at cap` is the panel saying *the cap is not what is
## limiting you*, which is the sentence the owner's brief is entirely about, so
## each one names what to touch instead.
const LM_LIMIT_WHY := {
	"at_cap": "The cap was the binding constraint. Dragging this slider right WILL place more.",
	## **Said "lower Crowding" until 2026-09-03, and that was backwards.**
	## `LandmarkSettings::radius_km` is `base / crowding_in_force()`, pinned by
	## `landmark.rs`'s `crowding_higher_packs_tighter` (crowding 2.5 places more
	## than 0.5), so raising the dial is what recovers a spacing-limited type.
	## This string is the note printed directly above §5's chips, so it and the
	## chip would have instructed opposite directions.
	"spacing": "The exclusion radius rejected the rest. Raising the cap changes nothing -- raise Crowding, or lower this class's radius.",
	## `LandmarkLimit::NoTerrain` also means "the input this type reads is not
	## present at all" (its own doc in `landmark.rs`), and since GF-6 (2026-10-17)
	## Cave is the case an app world always hits: it reads GF-5's karst model,
	## which ships off. The line said only the first half until then.
	"no_terrain": "Every candidate failed this type's own constraints, or the input it reads is absent from this world (Cave reads the karst model, which is off in this app). The cap is not what is limiting you.",
	"candidates": "The candidate pool ran out before the cap or the spacing did. The world is too small or too coarse for more of these.",
	"disarmed": "Disarmed. The cap is retained and the row says what it was.",
	## The per-type reason is the engine's own `not_built` string, which the row
	## tooltip shows (`_lm_type_row`); this is the generic line for a place that
	## has only the token, such as the funnel popover.
	"not_buildable": "This type is not placed by the generator. It is listed and disabled rather than quietly omitted; its row says why.",
	"unrecorded": "This project was saved without a record of how this type's last run went, so there is nothing to report. Run the landmark pass again to measure it.",
}

## The reason a `buildable: false` type is not placed: the engine's own
## `not_built` text from `landmark_kinds()` (`LandmarkKindSpec::not_built`),
## falling back to the generic line only when a build does not carry it.
static func _lm_not_built_why(kind: Dictionary) -> String:
	var why := String(kind.get("not_built", "")).strip_edges()
	return why if not why.is_empty() else String(LM_LIMIT_WHY["not_buildable"])

## The engine's `limit` token, normalised before it is looked up.
##
## **The deviation this was written for is gone**, and this comment had not
## caught up (re-checked 2026-09-01). It landed because the engine shipped its
## reasons as display words -- `"at cap"`, `"no terrain"`, `"off"` -- against a
## contract that says machine keys, and a bare dictionary lookup missed every
## one in the worst available way: the row still *read* correctly, because the
## fallback echoes an unrecognised token, while §2.2's accent and the whole
## tooltip were silently dead. Found by `_landmark_probe.gd` half E asserting
## the styling rather than the text, against a real 384x288 world.
##
## `LandmarkLimit::as_str()` emits `at_cap` / `spacing` / `no_terrain` /
## `candidates` / `disarmed` / `not_buildable` now, and `landmark.rs`'s
## `limit_tokens_are_the_wire_format_the_shell_keys_off` test pins all six --
## a rename there fails there rather than three files away, under a probe that
## thinks to assert on styling. So this is kept only as a widened door for a
## binary older than that fix, not as a patch over live behaviour.
static func _lm_limit_key(raw: String) -> String:
	return raw.strip_edges().to_lower().replace(" ", "_").replace("-", "_")

## The word the row prints for a reason token, raw or normalised. An unknown
## token is printed verbatim rather than swallowed -- a reason this panel has no
## wording for is still a reason, and dropping it would make the row look as
## though nothing limited it.
static func _lm_limit_word(raw: String) -> String:
	return String(LM_LIMIT_WORD.get(_lm_limit_key(raw), raw.strip_edges()))

## ...and its explanation, which is never blank: a token with no wording says
## so, in place, instead of hovering to nothing.
static func _lm_limit_why(raw: String) -> String:
	var k := _lm_limit_key(raw)
	if LM_LIMIT_WHY.has(k):
		return String(LM_LIMIT_WHY[k])
	if raw.strip_edges().is_empty():
		return "The engine gave no limiting reason for this type."
	return ("The engine gave \"%s\" as the limiting reason and this "
		+ "panel has no wording for it; the funnel is the arithmetic it came "
		+ "from.") % raw.strip_edges()

## v3 CIVIL ▸ LANDMARKS (`design/landmark-generation/LANDMARK_UI_DESIGN.md`
## §1.1). Three L3 sections -- PLACEMENT, TYPES, LAST RUN -- and five
## disclosure levels, never six (§3: domain / category / section / family /
## the row's own fold), which is why the class is a badge on the row and not a
## second tree over the family one.
##
## Built closed since Ruling L: L162 calls Landmarks "points of interest; no
## longer the default-open category", and L144 gives that to Populate -- see
## `_build_civilizations()`'s own comment, and `_lm_enforce_floor()` for the
## rest of §6's rule. (`04-left-dock.md` §6's `Default civCat = 'landmarks'` is
## what built it open until then.)
func _build_landmarks() -> void:
	_landmarks_body = DccWidgets.category(self, "Landmarks", categories)
	_fill_landmarks(_landmarks_body)

## `Assets ▸ Landmark types ▸ <family> ▸ Open … in the dock` lands here
## (`menus.gd`'s `_open_landmark_dock`). `select_domain_category()` has already
## switched the domain and opened the category; this opens the family group
## *inside* it, which is the half §9.1 row 20 calls owed for the category jump.
##
## Presses the group's own header rather than flipping `visible`, for the same
## reason `open_category()` presses a category header: the caret text and the
## count line are written by that handler and by ours behind it, and setting
## `visible` directly would leave both saying the opposite of what the panel
## shows. Scrolling the dock down to the group is still owed -- the scroller
## belongs to `dcc_shell.gd`, which this pass does not own.
func open_landmark_family(family: String) -> void:
	open_category("Landmarks")
	var g: Dictionary = _lm_groups.get(family, {})
	if g.is_empty():
		return
	var body: Control = g.get("body")
	var btn: Button = g.get("button")
	if body == null or btn == null or not is_instance_valid(body) or not is_instance_valid(btn):
		return
	if not body.visible:
		btn.pressed.emit()

## `04-left-dock.md` §6, verbatim: *"clicking the open Landmarks header does
## nothing… clicking any other open header collapses back to Landmarks…
## Landmarks is the floor — one category is always open, and it is never
## zero."* `DccWidgets.category()`'s own accordion has no floor: re-clicking
## whichever header is open always leaves the whole group closed, CIVIL
## included, and that all-collapsed state is what this corrects, once, right
## after it happens. Ruling L keeps the rule and moves the floor to Populate
## (L144) -- `floor_category()` below.
##
## Connected to every CIVIL category button's `pressed` (the loop at the foot
## of `_build()`) rather than only to Landmarks' own: the spec's rule fires
## on re-clicking ANY open header, not just Landmarks', and a listener added
## after `category()`'s own `pressed.connect()` runs SECOND on every press
## (Godot fires a signal's connections in connection order) -- so by the time
## this runs, the built-in toggle has already produced whatever the click
## caused, and this only ever has to detect and correct the one outcome the
## spec forbids, never race it.
##
## Calls `DccWidgets._toggle_category()` directly rather than re-emitting a
## button press, for two reasons: it cannot recurse into this same handler
## (`_toggle_category` sets properties; it never re-fires `pressed`), and it
## never touches `entry["title"]` -- seen live-mutated by
## `Workspace.open_category()`'s own string match, one more reason that field
## has to stay exactly `"Landmarks"` (see the header comment above this
## section for the readout this same constraint already ruled out).
## **The body moved to `Workspace._enforce_open_floor()` on 2026-09-05** and
## this is now the name CIVIL's thirteen `pressed` connections still call. The
## reasoning above is unchanged and still lives here, because CIVIL is the only
## dock the spec gives a *named* floor to; what changed is that WORLD's Sculpt
## mode also needs a floor (`04-left-dock.md` §3 renders one category there, and
## re-clicking its header would otherwise leave that dock with no body at all),
## and two implementations of "never leave the accordion empty" is one more than
## this shell should have. The shared one skips a named floor its mode hides, so
## the gate cannot be reopened behind its own back.
func _lm_enforce_floor() -> void:
	_enforce_open_floor()

## The floor, stated once: Ruling L L144 makes Populate "the tab's default-open
## floor" (§6's rule named Landmarks). `Workspace._enforce_open_floor()` reads
## it; the base returns `""` for the two docks the spec names no floor for.
func floor_category() -> String:
	return "Populate"

## Rebuild the category from the bridge. Called on a new world and after a
## settings reset -- NOT from `_rebuild_readouts()`, because a place edit does
## not change a landmark cap and rebuilding here would close whichever family
## group the user had open.
func _lm_rebuild() -> void:
	if _landmarks_body == null or not is_instance_valid(_landmarks_body):
		return
	_clear_body(_landmarks_body)
	_fill_landmarks(_landmarks_body)

## Fills CIVIL ▸ Landmarks: reads settings, kinds and last-run funnels from the landmark bridge and draws Placement, Types and Last run. With no kinds
## (older library, or an empty vocabulary) it draws the disclosed not-built state instead of an empty panel. Resets filter, rows, groups and chips first.
func _fill_landmarks(parent: Control) -> void:
	_lm_rows.clear()
	_lm_groups.clear()
	_lm_chips.clear()
	_lm_filter = ""
	var kinds := _lm_kinds()
	if kinds.is_empty():
		_lm_not_built(parent)
		return
	var st := _lm_settings()
	_lm_crowding = float(st.get("crowding", 1.0))
	_lm_radii = (st.get("class_radius_km", []) as Array).duplicate()
	_lm_placement(parent, st)
	_lm_types(parent, kinds, st, _lm_funnel_map())
	_lm_last_run(parent)

## The disclosed empty state. Drawn when the landmark bridge is absent (an
## older cdylib, or a build where the pass has not landed) or when it returns
## no vocabulary at all -- this repository's own silently-empty-output trap,
## which four subsystems have already been bitten by, so the two cases say
## different things rather than sharing one vague sentence.
func _lm_not_built(parent: Control) -> void:
	var has_api: bool = bridge != null and bridge.has_method("landmark_kinds")
	var sec := DccWidgets.section(parent, "Not wired")
	if has_api:
		DccWidgets.note(sec,
			"The landmark bridge is here and it reports no types at all. That is "
			+ "an empty vocabulary, not an empty world: the landmark type list is the "
			+ "type table and it does not depend on a world existing, so an empty "
			+ "one means landmarks are not available in this version of Cartalith rather than that there is "
			+ "nothing to place.")
	else:
		DccWidgets.note(sec,
			"The panel is built; landmarks are not available in this version of Cartalith. There is no "
			+ "landmark type list, so there is no vocabulary to draw rows from, "
			+ "no caps to write and no pass to run. Every control this category "
			+ "would hold is withheld rather than drawn inert.")
	DccWidgets.note(sec,
		"What it expects, and nothing more: landmark_kinds, landmark_settings, "
		+ "landmark_run, landmark_last_run, landmark_funnels, landmark_headroom, "
		+ "and the five "
		+ "setters (cap, armed, crowding, class radius, cross-type competition). "
		+ "The moment they exist this category fills itself -- no type list, "
		+ "family or class name is written down in this file.")
	DccWidgets.note(sec,
		"Hand-stamped icons are unaffected and still work. They are annotation, "
		+ "not entities, and they live where annotation lives -- a hand-placed "
		+ "mark has no causal chain and no emergent importance, which is what a "
		+ "generated landmark is, so the two lists never merge into one count.")
	var go := DccWidgets.action(parent, "Place an icon → Cartography ▸ Icons",
		func(): app.select_domain_category("cartography", "Icons"))
	go.alignment = HORIZONTAL_ALIGNMENT_LEFT

# -- § PLACEMENT --------------------------------------------------------------

## §4. One dial named after its effect, one toggle that changes the meaning of
## the whole panel, and the headroom line above both.
func _lm_placement(parent: Control, st: Dictionary) -> void:
	var sec := DccWidgets.section(parent, "Placement")

	## §4.4, the panel-scale answer: "caps total 640 · room for about 210 at
	## this spacing · last run placed 187". The arithmetic that explains
	## everything below it, on screen *before* the user goes hunting for a
	## broken slider. The word `about` is doing real work and stays.
	_lm_head_note = DccWidgets.note(sec, "")
	_lm_refresh_headroom()

	## §4.1. `× 1.00` is arithmetic; `34 km` is a fact about the map the user is
	## looking at. Nobody needs to know what the multiplier multiplies, so the
	## word "Poisson" and the letter `r` appear nowhere in this control.
	##
	## The `on_change`/`on_release` split is `dcc_widgets.gd:349`'s own, and the
	## reference's `tparam()` split before it: every tick updates the readout and
	## the distance sentence below it (cheap, local -- and that sentence follows
	## `Preferences ▸ Units`, see `_lm_refresh_crowding`), and the write to the
	## engine happens once, on release.
	var crowd := DccWidgets.dock_slider(sec, "Crowding",
		LM_CROWDING_MIN, LM_CROWDING_MAX, LM_CROWDING_STEP, _lm_crowding,
		"", func(v: float): _lm_on_crowding(v),
		"Divides every class's exclusion radius at once, 0.25x (sparse) to 2.00x "
		+ "(dense). This is the control the reason token `spacing` is pointing "
		+ "at: when a type places fewer than its cap because the radius rejected "
		+ "the rest, this moves the number and the cap does not.",
		func(): _lm_write("landmark_set_crowding", [_lm_crowding]))
	_lm_crowd_readout = crowd["readout"]
	## Retained so §5's "Raise crowding to × N" chip can drive the dial the user
	## is looking at rather than a second copy of the number.
	_lm_crowd_slider = crowd["slider"]
	_lm_crowd_note = DccWidgets.note(sec, "")
	_lm_refresh_crowding()

	## §4.3, the one toggle that changes the meaning of the whole panel, in
	## nineteen words with no jargon in them.
	DccWidgets.toggle(sec, "Types compete with each other",
		bool(st.get("cross_type_competition", true)),
		func(v: bool): _lm_write("landmark_set_cross_competition", [v]),
		"On: one exclusion field over every type at once, so a dense Physical "
		+ "family genuinely crowds out the Religious one. Off: one field per "
		+ "type, and the families stop interacting. Both are legitimate worlds "
		+ "and the difference is enormous.")
	DccWidgets.note(sec,
		"Off lets a shrine sit beside a waterfall. On keeps every landmark clear "
		+ "of every other one.")

	## §4.2's L5: the four class radii the Crowding dial scales. "One dial for
	## everyone; four for the person who wants a world where regional landmarks
	## crowd and continental ones do not."
	var adv := DccWidgets.advanced(sec, "advanced")
	DccWidgets.note(adv,
		"Exclusion radius per class, before Crowding. Continental landmarks keep "
		+ "the most ground clear and cultural ones the least, which is what makes "
		+ "one world landmark per continent and a shrine every few valleys come "
		+ "out of the same rule.")
	## **These four stay kilometres whatever `Preferences ▸ Units` says, and
	## that is deliberate.** A slider is an INPUT, not a readout: its value goes
	## straight back to the engine on release (`landmark_set_class_radius`,
	## which takes km), and its `1.0 … 400.0` bounds and `1.0` step are km
	## bounds. Converting the face of it without converting the write would
	## corrupt the setting; converting both would make the user's own typed
	## number a round trip through two divisions and land them somewhere they
	## did not choose. `dcc_units.gd`'s own header draws this line -- "canonical
	## storage stays km; this only converts what a readout shows". The
	## *consequence* of these radii, the "keeps N clear" sentence above, is a
	## readout and does convert.
	for i in LM_CLASSES.size():
		var ck: String = LM_CLASSES[i]
		var km := _lm_class_radius(i)
		var cname := String(LM_CLASS_LABEL.get(ck, ck))
		DccWidgets.dock_slider(adv, cname, 1.0, 400.0, 1.0, km, " km",
			func(v: float): _lm_on_radius(i, v),
			"The clear ground a %s-class landmark keeps around itself before " % cname.to_lower()
			+ "Crowding scales it. Every type of this class inherits it.",
			func(): _lm_write("landmark_set_class_radius", [ck, _lm_class_radius(i)]))

	## **DIVERGENCE.** No artboard draws a reset, and §9.1's control table does
	## not list one. It is here because the locked bridge contract offers
	## `landmark_reset_settings()` and a panel that never calls it leaves that
	## call dead -- and because `UI_SHELL_DESIGN.md`'s own rule for an L5 fold is
	## "expert dials only, defaults already correct", which is only true if there
	## is a way back to those defaults. One row, in the fold, beside the dials it
	## undoes.
	DccWidgets.action(adv, "Reset every cap and radius to its default", _lm_reset)

# -- § TYPES ------------------------------------------------------------------

## §3. Family is the grouping, class is a badge on the row, and the four class
## chips filter rather than nest -- §29's six families and §23's four classes
## are orthogonal, and nesting both would produce a six-level tree that
## `UI_SHELL_DESIGN.md` forbids outright ("A sixth level means the L2 category
## is wrong and should be split").
func _lm_types(parent: Control, kinds: Array, st: Dictionary, funnels: Dictionary) -> void:
	var sec := DccWidgets.section(parent, "Types")

	## Family order is the ENGINE's first-seen order, not a list written here.
	## `landmark_kinds()` is the vocabulary and this file must not carry a second
	## copy of it that can drift -- the same argument `params.rs`'s own header
	## makes about 58 names, 58 ranges and 58 labels.
	var fams: Array[String] = []
	var by_fam := {}
	var by_class := {}
	var unbuildable := 0
	for k in kinds:
		var kd: Dictionary = k
		var f := String(kd.get("family", "other"))
		if not by_fam.has(f):
			by_fam[f] = []
			fams.append(f)
		(by_fam[f] as Array).append(kd)
		var c := String(kd.get("class", ""))
		by_class[c] = int(by_class.get(c, 0)) + 1
		if not bool(kd.get("buildable", true)):
			unbuildable += 1

	DccWidgets.note(sec,
		"%d types in %d families. The four classes are a badge on the row and a "
		% [kinds.size(), fams.size()]
		+ "filter, not a second tree -- a waterfall is Physical by family and "
		+ "regional by class, and those are different questions.")

	## §9.3 asked for the viewshed GAP to show on the row. There is no gap now:
	## `landmark.rs`'s `Derived::vis` (M7) is read by Fort, Watchtower, Fortified
	## pass, Fortified crossing, Volcanic feature, Border marker and -- since
	## Ruling AV (2026-09-24) gave it a land-in-view term -- Peak, and
	## `needs_viewshed` says exactly that (a test in `landmark.rs` pins it to
	## what the scorer builds). So the row carries a `[viewshed]` tag driven by
	## the flag -- a statement of what the type is scored on, not a gap.
	if unbuildable > 0:
		DccWidgets.note(sec,
			"%d are listed and disabled because the generator does not place them " % unbuildable
			+ "yet; hover a row to see why. Omitting them would be worse -- a reader "
			+ "who finds no row cannot tell whether the type is unimplemented or "
			+ "simply hidden.")

	## **DIVERGENCE.** §3.1 gives every type row an L5 `+ advanced` fold holding
	## its own constraints (§7's four hydraulic tests for a waterfall, §8's
	## topological one for a pass, a per-type Minimum separation, an importance
	## floor). The locked bridge contract exposes none of them: there is no
	## per-type setter of any kind, only the four per-class radii above. Rather
	## than draw ~50 folds of permanently dead sliders, the gap is stated once,
	## here, where a reader looking for the fold will meet it.
	DccWidgets.note(sec,
		"No row carries a + advanced fold. A type's own thresholds -- minimum "
		+ "drop and flow for a waterfall, corridor strength for a pass, its own "
		+ "minimum separation, its importance floor -- are not exposed by the "
		+ "landmark bridge, so the four class radii under Placement are the only "
		+ "spacing controls that exist.")

	## §3.1's four filter chips, plus `all`. `segment()` is the shell's own
	## "one of a lit set" control (`dcc_widgets.gd:959`) and `set_segment_on`
	## carries the accent wash, so the lit chip reads as lit rather than as a
	## hairline colour change.
	## DS-03's reflow, and the one place in this shell where the tablet's own
	## density is what breaks the row rather than a long string. The five chips
	## are `all - CON n - REG n - LOC n - CUL n`. **Corrected after a verifier
	## refuted the first version of this comment, twice over:** the desktop row
	## measures **248 px**, not the 330 written here, and desktop segments do
	## not read `chip_pad_x` at all -- `dcc_widgets.gd`'s segment factory takes
	## that role only on the tablet branch, so naming a "desktop `chip_pad_x`
	## of 9" described a value the desktop path never reads. What is true and
	## is what this fix rests on: at the tablet density the same five chips
	## exceed the dock, and with `section()`'s 26 px of padding they forced the
	## 400 px dock open to **417**. `HFlowContainer` wraps the overflow onto a second line
	## instead, which keeps every chip -- the ruling is "keep everything,
	## reflow only" -- and lowers the row's minimum width to that of its widest
	## single chip (79 px). It lays out identically to the `HBoxContainer` it
	## replaces whenever the chips fit on one line, which is every desktop
	## case, so the pointer composition does not move. `HFlowContainer` splits
	## `separation` into two axes, hence the pair below where there was one.
	var chips := HFlowContainer.new()
	chips.add_theme_constant_override("h_separation", 3)
	chips.add_theme_constant_override("v_separation", 3)
	sec.add_child(chips)
	_lm_chips[""] = DccWidgets.segment(chips, "all", func(): _lm_set_filter(""))
	_lm_chips[""].tooltip_text = "Show every class."
	for ck in LM_CLASSES:
		if not by_class.has(ck):
			continue
		var n := int(by_class[ck])
		var b := DccWidgets.segment(chips, "%s %d" % [_lm_badge(ck), n],
			func(): _lm_set_filter(ck))
		b.tooltip_text = "%d %s-class types. Dims every row that is not one." % [
			n, String(LM_CLASS_LABEL.get(ck, ck)).to_lower()]
		_lm_chips[ck] = b

	## §3.1: the six families, one open at a time by default.
	for fi in fams.size():
		var f: String = fams[fi]
		var title := _lm_pretty(f)
		var body := DccWidgets.group(sec, title, fi == 0)
		var btn := _lm_last_button(sec)
		_lm_groups[f] = {"button": btn, "body": body, "title": title}
		## §3.2: a collapsed group is not silent. `group()`'s own toggle handler
		## rewrites the header text from the title it captured, so this
		## connection is made AFTER it -- signal callbacks fire in connection
		## order, so ours re-appends the counts every time the caret is clicked.
		if btn != null:
			btn.pressed.connect(func(): _lm_refresh_group(f))

		## §3.2's bulk gesture. **DIVERGENCE:** the artboard puts `arm all · off`
		## on the group header row. `DccWidgets.group()` builds that header as a
		## single `Button` with no room for children and this pass may not edit
		## that factory, so the pair is the first row *inside* the group instead.
		## It is a bulk operation, not a second copy of the row control -- the
		## same distinction `Assets ▸ Asset pack ▸ Batch` already draws.
		var bulk := HBoxContainer.new()
		bulk.add_theme_constant_override("separation", 4)
		body.add_child(bulk)
		var arm_all := DccWidgets.chip(bulk, "arm all", func(): _lm_bulk(f, true))
		DccWidgets.as_command(arm_all, "lm_arm_all_" + str(f), "Arm all: %s landmarks" % title,
			"A bulk switch for one landmark family, made from the families this world has, so it cannot be pinned; it runs from search.")
		arm_all.tooltip_text = (
			"Arms every buildable type in this family at its retained cap, or at "
			+ "its default where it has never been set. Thirteen detents six times "
			+ "is not the way to turn a family on.")
		var arm_none := DccWidgets.chip(bulk, "off", func(): _lm_bulk(f, false))
		DccWidgets.as_command(arm_none, "lm_arm_none_" + str(f), "Arm none: %s landmarks" % title,
			"A bulk switch for one landmark family, made from the families this world has, so it cannot be pinned; it runs from search.")
		arm_none.tooltip_text = (
			"Disarms every type in this family. Each row keeps its number and "
			+ "says so, so this is reversible without retyping anything.")

		for k in (by_fam[f] as Array):
			_lm_type_row(body, k, st, funnels)
		_lm_refresh_group(f)

	_lm_apply_filter()

## §2. One slider, two jobs: it arms the type and it sets the cap. The zero stop
## is detented and reads `off`, because "zero waterfalls" and "waterfalls
## disabled" are the same outcome and there is no reason to make the user say it
## twice.
##
## The STORE is still two fields (`{armed, cap}`), which is not a contradiction
## -- it is what stops a papercut this codebase has already met: `ScatterRule`
## (`cartalith-assets/src/scatter.rs:133`) keeps `enabled` and `density` apart
## for the identical reason, that a user who switches something off briefly
## should get their number back. So disarming writes `landmark_set_armed(false)`
## and never `landmark_set_cap(0)`, and the row prints `was 40`.
func _lm_type_row(parent: Control, kind: Dictionary, st: Dictionary,
		funnels: Dictionary) -> void:
	var key := String(kind.get("key", ""))
	if key.is_empty():
		return
	var label := String(kind.get("label", key))
	var fam := String(kind.get("family", "other"))
	var cls := String(kind.get("class", ""))
	var buildable := bool(kind.get("buildable", true))
	var needs_vs := bool(kind.get("needs_viewshed", false))
	var default_cap := int(kind.get("default_cap", 0))
	var caps: Dictionary = st.get("caps", {})
	var armed_map: Dictionary = st.get("armed", {})
	var cap := int(caps.get(key, default_cap))
	var armed: bool = buildable and bool(armed_map.get(key, false))
	var rung := _lm_rung(cap) if armed else 0

	var tip := "%s -- %s class." % [label, String(LM_CLASS_LABEL.get(cls, cls))]
	if needs_vs:
		tip += " " + LM_VIEWSHED_WHY
	if not buildable:
		## The engine's own per-type reason (`LandmarkKindSpec::not_built`).
		tip += " Not placed by the generator. " + _lm_not_built_why(kind)
	else:
		tip += (" Drag to the zero stop to disarm; the cap is kept and the row "
			+ "says what it was. The track is a 1-2-3-5 ladder, not a linear "
			+ "0-200 count.")

	var parts := DccWidgets.slider(parent, label, 0.0, float(LM_LADDER.size() - 1),
		1.0, float(rung), "", func(v: float): _lm_on_cap(key, v), tip,
		func(): _lm_commit_cap(key))
	var row: HBoxContainer = parts["row"]
	var slider: HSlider = parts["slider"]
	## Tablet: the track is the row's one fixed-width part, and the row also holds
	## the glyph, the class badge and the `[viewshed]` tag, which the two-line
	## cell (`DccWidgets.stack_slider_row`) cannot take because the under-bars
	## below share this track's column. Narrowed to `LM_TABLET_TRACK_W` so the
	## row fits the 320 px landscape dock; `_lm_track_w()` reads the same figure
	## so the bars stay flush with the track. Desktop and phone keep `slider()`'s own.
	if DccTheme.is_tablet():
		slider.custom_minimum_size.x = LM_TABLET_TRACK_W
	var name_label := row.get_child(0) as Label
	## `slider()` puts a `DccTheme.spacer()` between the label and the track,
	## which expands. Captured BEFORE the badge is inserted, and identified by
	## its exact class rather than by a surviving index, because a bare `Control`
	## is the only thing in that row that is one.
	var slack: Control = null
	if row.get_child_count() > 1 and row.get_child(1).get_class() == "Control":
		slack = row.get_child(1)

	## §3.1's class badge, in the row's left gutter: a three-letter mono mark,
	## not a nested level. `_row()` builds its label as child 0, so the badge is
	## inserted ahead of it and the name label gives up its fixed width to take
	## the slack instead -- 49 names of very different lengths through one
	## `clip_text` column would clip the long ones on every row that has a tag.
	## §12's drawn glyph for this type, ahead of the class badge.
	##
	## `DccIcons.landmark_glyph()` resolves the engine's own key, including the
	## three that reuse a shipped sculpt-feature glyph rather than carrying a
	## near-duplicate (`cliff`, `lake`, `volcanic_feature`). It returns `""` for
	## a key this build has no glyph for, and then **no icon is drawn at all** --
	## the engine's type list is data and can grow ahead of the glyph table, and
	## a wrong icon is worse than none.
	##
	## `modulate` rather than a second asset: the glyph is drawn in white and
	## takes its colour from the row, so it dims with a `not buildable` row and
	## inverts with the light theme without a light-mode copy existing. That is
	## `currentColor` by the route `dcc_icons.gd`'s own header describes.
	var glyph := DccIcons.landmark_glyph(key)
	if glyph != "":
		var ic := TextureRect.new()
		ic.texture = DccIcons.get_icon(glyph, 13)
		ic.custom_minimum_size = Vector2(13, 13)
		ic.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
		ic.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		ic.modulate = DccTheme.c("text_dim" if buildable else "text_ghost")
		ic.tooltip_text = label
		row.add_child(ic)
		row.move_child(ic, 0)

	var badge := DccTheme.mono_label(_lm_badge(cls), "text_ghost", DccTheme.FS_MICRO, 0)
	badge.custom_minimum_size.x = 22
	badge.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	row.add_child(badge)
	row.move_child(badge, 1 if glyph != "" else 0)
	## The canvas gives the *name* the slack (`flex:1` on the row's name span),
	## so the expansion moves off `_row()`'s spacer and onto the label, and the
	## label's fixed `ROW_LABEL_W` goes to zero. Both halves matter: with the
	## width left at 132 a row carrying the old, longer `[no viewshed]` tag
	## needed ~334 px of a dock the user can drag down to `W_LEFT_DOCK_MIN`
	## (300), and the row would overflow rather than clip. At zero it clips,
	## which is what `_row()`'s own `clip_text` is already there for.
	if name_label != null:
		name_label.custom_minimum_size.x = 0
		name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if slack != null:
		slack.size_flags_horizontal = Control.SIZE_FILL

	## §9.3 / `Dock.dc.html`: the bracketed tag beside the type's name, on the
	## row, never in a footnote. It used to read `[no viewshed]`, which was false
	## once M7 built the viewshed; it now reads `[viewshed]` and is driven by
	## `needs_viewshed`, which the engine pins to the kinds whose scorer really
	## reads `Derived::vis` -- see the note in `_lm_types()`.
	if needs_vs:
		var tag := DccTheme.mono_label("[viewshed]", "text_faint", DccTheme.FS_MICRO, 0)
		tag.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		tag.tooltip_text = LM_VIEWSHED_WHY
		tag.mouse_filter = Control.MOUSE_FILTER_PASS
		row.add_child(tag)
		row.move_child(tag, name_label.get_index() + 1 if name_label != null else 2)

	## §2.2 part 1 -- **the crux**. A second 2 px rule directly under the slider
	## track, its length the placed count as a fraction of the cap. Two bars,
	## same origin, different lengths; the gap between them IS the
	## cap-versus-quota distinction, rendered on every row with no reading
	## required, and they sit flush when a type tops out.
	##
	## The columns are `_row()`'s own: `TRACK_W` wide, ending `ROW_VALUE_W` plus
	## one row separation from the right edge, so the two bars share an origin
	## exactly rather than approximately.
	var under := HBoxContainer.new()
	under.add_theme_constant_override("separation", 0)
	under.custom_minimum_size.y = 2
	under.add_child(DccTheme.spacer())
	var track := HBoxContainer.new()
	track.add_theme_constant_override("separation", 0)
	track.custom_minimum_size = Vector2(_lm_track_w(), 2)
	var bar := ColorRect.new()
	bar.color = DccTheme.c("text_dim")
	bar.custom_minimum_size = Vector2(0, 2)
	track.add_child(bar)
	under.add_child(track)
	var gutter := Control.new()
	gutter.custom_minimum_size.x = DccWidgets.ROW_VALUE_W + 8
	under.add_child(gutter)
	parent.add_child(under)

	## §2.2 parts 2 and 3: the count, and the one word that names what actually
	## stopped the generator. The word is a `text_button` because clicking it
	## opens §5's funnel -- the design's three depths are the under-bar at a
	## glance, the token in one word, and the popover in five numbers.
	var line := HBoxContainer.new()
	line.add_theme_constant_override("separation", 4)
	var indent := Control.new()
	indent.custom_minimum_size.x = 30
	line.add_child(indent)
	var count := DccTheme.mono_label("", "text_ghost", DccTheme.FS_MICRO, 0)
	line.add_child(count)
	parent.add_child(line)
	var token := DccWidgets.text_button(line, "", func(): _lm_open_funnel(key))
	## On the count line, not the slider row: the under-bars share the slider track's right edge, which a widget added to the
	## slider row would move.
	_lm_visibility_box(line, key, label)

	_lm_rows[key] = {
		"family": fam, "class": cls, "label": label, "buildable": buildable,
		"needs_viewshed": bool(kind.get("needs_viewshed", false)), "row": row, "under": under, "bar": bar,
		"line": line, "count": count, "token": token, "slider": slider,
		"readout": parts["readout"], "cap": cap, "armed": armed, "rung": rung,
		"retained": cap, "default_cap": default_cap,
		"funnel": funnels.get(key, {}), "drag_from_off": false,
	}
	if not buildable:
		slider.editable = false
	slider.drag_started.connect(func(): _lm_drag_start(key))
	_lm_refresh_row(key)

## The row's "show on map" box: the same per-kind visibility the Layers popover's Landmarks filter holds
## (`ViewportHost.landmark_kind_visible` / `set_landmark_kind_visible`), so this row and that panel can never disagree
## (OUTSTANDING "Landmark filter: CIVIL > Landmarks per-kind rows not linked to visibility"). Visibility only: arming and
## the cap stay the slider's. Kept in step with the other panel through `landmark_filter_changed`; the connection goes
## when the row is freed (a rebuild frees every row).
func _lm_visibility_box(row: HBoxContainer, key: String, label: String) -> void:
	var vp = app.viewport if app != null else null
	if vp == null or not vp.has_method("landmark_kind_visible"):
		return
	var cb := CheckBox.new()
	cb.name = "LmShow_" + key
	cb.focus_mode = Control.FOCUS_NONE
	cb.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	cb.set_pressed_no_signal(bool(vp.landmark_kind_visible(key)))
	## No spacer ahead of the box: right-aligned it falls under the map on a tablet in portrait, where this dock is narrower
	## than its widest row (`TABLET_UI_SPEC.md` 2.4).
	cb.tooltip_text = "Show %s on the map (the same switch as Layers > Landmarks)." % label.to_lower()
	cb.toggled.connect(func(on: bool): vp.set_landmark_kind_visible(key, on))
	var sync := func():
		if is_instance_valid(cb):
			cb.set_pressed_no_signal(bool(vp.landmark_kind_visible(key)))
	vp.landmark_filter_changed.connect(sync)
	cb.tree_exiting.connect(func():
		if vp.landmark_filter_changed.is_connected(sync):
			vp.landmark_filter_changed.disconnect(sync))
	row.add_child(cb)

# -- § LAST RUN ---------------------------------------------------------------

## §9.1 rows 15-17. The run button relabels and disables itself for the length
## of the pass. It used to do that and then *block the main thread* for the
## whole run, which is what the owner reported on 2026-09-01 as a freeze;
## `EngineBridge.landmark_run()` is threaded now, so the relabel is a live
## busy state rather than the last thing the window painted before dying.
func _lm_last_run(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Last run")
	_lm_stale_note = DccWidgets.note(sec, "")
	_lm_refresh_stale()
	## `_stale_timer`'s own pattern (§ Recompute, above): an icon commits in
	## Cartography, a different workspace, so this note needs its own poll
	## rather than depending on this panel being rebuilt to notice.
	_lm_stale_timer = Timer.new()
	_lm_stale_timer.name = "LandmarkStalenessPoll"
	_lm_stale_timer.wait_time = 1.0
	_lm_stale_timer.timeout.connect(_lm_refresh_stale)
	sec.add_child(_lm_stale_timer)
	_lm_stale_timer.start()
	_lm_run_btn = DccWidgets.action(sec, "Run landmark pass", _lm_run, true)
	DccWidgets.as_command(_lm_run_btn, "run_landmark_pass", "Run landmark pass")
	_lm_run_btn.tooltip_text = ("Generates candidates for every armed type, scores "
		+ "them, and spaces them under the exclusion radii above. Seconds, not "
		+ "milliseconds -- but it runs on a worker thread, so the window stays "
		+ "live and the map updates itself when it lands.\n\nDeliberately a "
		+ "button and not a cascade after every slider: a "
		+ "panel that silently re-ran on every drag would have no *last run* to "
		+ "report, and '11 placed' is a fact about a run.")
	## Always pressable, for `_build_recompute`'s own reason: pressing it with
	## nothing stale is a real re-run of the same answer, not an error, and a
	## greyed button reports a state the badge above it already reports better.
	_lm_run_note = DccWidgets.note(sec,
		"Not run yet in this session. Every row's second line will say what the "
		+ "pass actually did and, in one word, what stopped it.")

	## §1.4: hand-stamped icons keep their own group at the foot and are never
	## mixed into a generated family's counts. A hand-placed mark has no causal
	## chain and no emergent importance -- the two fields a landmark *is* -- so a
	## generated 11 and a hand-placed 3 are different claims and this panel never
	## adds them together.
	var hand := DccWidgets.group(sec, "placed by hand", false)
	var icons: Array = bridge.icon_list() if bridge != null and bridge.has_method("icon_list") else []
	DccWidgets.note(hand,
		"%d icon(s) stamped on the map by hand. They are annotation, not " % icons.size()
		+ "entities: no causal chain, no emergent importance, and never counted "
		+ "into a family above.")
	var go := DccWidgets.action(hand, "Place an icon → Cartography ▸ Icons",
		func(): app.select_domain_category("cartography", "Icons"))
	go.alignment = HORIZONTAL_ALIGNMENT_LEFT

## `_recompute_civ`'s pattern, in this panel's own subject.
##
## The `await` on `landmark_run()` is not optional and not cosmetic: the bridge
## runs the pass on a `Thread` and hands the reply back through
## `landmark_finished`, so a bare call would return the coroutine rather than
## the result and every row below would read an empty funnel. Nothing here
## pushes the placements at the map -- `ViewportHost` connects itself to
## `landmark_finished` for that, so a second caller of `landmark_run()` cannot
## forget the way this one did.
func _lm_run() -> void:
	var b := _lm_run_btn
	if b != null and is_instance_valid(b):
		b.text = "Running…"
		b.disabled = true
	var r: Dictionary = {}
	if bridge != null and bridge.has_method("landmark_run"):
		r = await bridge.landmark_run()
	if b != null and is_instance_valid(b):
		b.disabled = false
		b.text = "Run landmark pass"
	if _lm_run_note != null and is_instance_valid(_lm_run_note):
		if r.is_empty():
			_lm_run_note.text = ("No pass ran: landmark runs are not available in this version of Cartalith. "
				+ "Nothing was changed.")
		elif not bool(r.get("ok", false)):
			_lm_run_note.text = "Not run. %s" % String(r.get("error", "Unknown reason."))
		else:
			_lm_run_note.text = ("Placed %d landmarks in %.1f s. Every armed row's "
				+ "second line now says what stopped it; click that word for the "
				+ "arithmetic.") % [int(r.get("placed", 0)), float(r.get("seconds", 0.0))]
	## The funnels the run just produced, from the run's own reply where it
	## carries them and from `landmark_funnels()` otherwise -- the contract
	## returns them in both places and this must not depend on which.
	var funnels := {}
	for f in (r.get("funnels", []) as Array):
		funnels[String((f as Dictionary).get("kind", ""))] = f
	if funnels.is_empty():
		funnels = _lm_funnel_map()
	for key in _lm_rows:
		var rec: Dictionary = _lm_rows[key]
		rec["funnel"] = funnels.get(key, {})
		_lm_refresh_row(String(key))
	for f in _lm_groups:
		_lm_refresh_group(String(f))
	_lm_refresh_headroom()
	_lm_refresh_stale()

# -- §5 the "why fewer" funnel ------------------------------------------------

## §5. Clicking a row's reason token opens the funnel for that type from the
## last run: one arithmetic, no prose. Its shape and its division of labour are
## `explain_settlement`'s (`cartalith-godot/src/lib.rs:4920`), whose own doc
## comment states the rule this popover keeps -- *"All wording is left to the
## caller: this returns facts, not prose."* The engine returns the integers;
## this file writes the labels.
##
## A `PopupPanel` rather than a `PopupMenu`: these are numbers, not actions, and
## `layers_popover.gd` is the shell's own precedent for a panel-shaped popover.
## Built here rather than in `dcc_widgets.gd`, which this pass may not edit --
## the same way this file built its map context `PopupMenu` inline until
## CM-1 moved it to `context_broker.gd`.
func _lm_open_funnel(key: String) -> void:
	var r: Dictionary = _lm_rows.get(key, {})
	if r.is_empty():
		return
	var f: Dictionary = r.get("funnel", {})
	if f.is_empty():
		return
	if _lm_funnel == null or not is_instance_valid(_lm_funnel):
		_lm_funnel = PopupPanel.new()
		_lm_funnel.add_theme_stylebox_override("panel",
			DccTheme.panel("panel", {"left": 1, "right": 1, "top": 1, "bottom": 1}))
		add_child(_lm_funnel)
	for c in _lm_funnel.get_children():
		_lm_funnel.remove_child(c)
		c.queue_free()
	_lm_funnel.add_child(_lm_funnel_body(key, r, f))
	var tok: Control = r["token"]
	## Main-viewport space, which is what an embedded popup's rect is in.
	## `get_screen_position()` adds the OS window's own offset on top.
	## Anchored, flipped and clamped against the visible area (2026-09-24).
	DccWidgets.popup_anchored(_lm_funnel, tok.get_global_rect(), 342)

## `key` is the engine's kind key, carried in so §5's two chips can filter
## `landmark_rejects()` down to this type. `r` does not hold it -- `_lm_rows` is
## keyed BY it -- and deriving it back out of the label would be a second copy
## of the vocabulary this panel is careful never to write down.
func _lm_funnel_body(key: String, r: Dictionary, f: Dictionary) -> Control:
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 12)
	pad.add_theme_constant_override("margin_right", 12)
	pad.add_theme_constant_override("margin_top", 10)
	pad.add_theme_constant_override("margin_bottom", 10)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", 3)
	pad.add_child(box)

	var raw_limit := String(f.get("limit", ""))
	var limit := _lm_limit_key(raw_limit)
	box.add_child(DccTheme.header("%s · last pass" % String(r["label"]), ""))
	var cand := int(f.get("candidates", 0))
	var c_con := int(f.get("rejected_constraint", 0))
	var c_sc := int(f.get("rejected_score", 0))
	var c_sp := int(f.get("rejected_spacing", 0))
	## The fifth bucket (engine, 2026-08-30). Before it existed these were
	## folded into `rejected_score`, and this popover reported them as "below
	## the importance floor" -- a quality judgement the generator never made.
	## Measured on the fixture the moment the bucket landed: `ford` had **320**
	## candidates blamed on score, and every one of them had passed every test
	## and simply lost to the number 24.
	var c_cap := int(f.get("rejected_cap", 0))
	var cap := int(f.get("cap", int(r["cap"])))
	var placed := int(f.get("placed", 0))
	var left := cand
	_lm_funnel_row(box, "candidates evaluated", "", str(cand), limit == "candidates")
	left -= c_con
	_lm_funnel_row(box, "failed this type's constraints", "− %d" % c_con,
		"%d left" % left, limit == "no_terrain")
	left -= c_sc
	## Drawn even at zero, and it IS zero on every kind today. That is a real
	## fact about the pipeline rather than a gap: §30 has no suitability-
	## rejection step (step 6 rejects on constraints, step 8 on spacing, step 7
	## only ranks), so the engine's score floor is 0.0 and nothing falls under
	## it. Showing the row keeps the funnel's five terms visible and lets a
	## future floor appear here without the popover changing shape.
	_lm_funnel_row(box, "below the importance floor", "− %d" % c_sc,
		"%d left" % left, false)
	left -= c_sp
	_lm_funnel_row(box, "rejected by spacing", "− %d" % c_sp,
		"%d left" % left, limit == "spacing")
	left -= c_cap
	## **The row the owner's brief is about.** These passed everything and were
	## turned away by the number alone -- so the wording says exactly that, and
	## deliberately does not use the verb "rejected", which the four rows above
	## have earned and this one has not.
	_lm_funnel_row(box, "over the cap — would have fit", "− %d" % c_cap,
		"%d left" % left, limit == "at_cap")
	## §5's own annotation: this row subtracts nothing and it is the most
	## important line here. It is the panel stating, in its own funnel, whether
	## the number the user set was what limited them -- which is the whole of the
	## owner's brief. Omit it and the funnel silently drops the one term the user
	## came to check.
	_lm_funnel_row(box, "cap %d" % cap, "",
		"reached" if limit == "at_cap" else "not reached", limit == "at_cap")
	box.add_child(DccTheme.rule())
	var unused: int = maxi(cap - placed, 0)
	_lm_funnel_row(box, "%d placed" % placed, "",
		"%d of the cap unused" % unused, false)

	DccWidgets.note(box, _lm_limit_why(raw_limit))

	## §5's two actions, **wired 2026-09-03**. They were drawn disabled with a
	## reason attached, and both reasons had gone false hours after they were
	## written: the funnel's second half landed `landmark_rejects()`
	## (`engine_bridge.gd`), which carries every rejected candidate's position
	## *and* the exact multiplier that would have cleared it, and `map_overlay
	## .gd`'s reject layer already draws them a colour per reason. The capability
	## was built by a lane that could not touch this file, so the chips were
	## stranded on reasons rather than wired to what existed.
	##
	## **The design canvas draws the first one as "Lower crowding to × 0.70" and
	## that direction is wrong** -- against this engine, not against the canvas's
	## own model. `LandmarkSettings::radius_km` is `base / crowding_in_force()`,
	## and `landmark.rs`'s `crowding_higher_packs_tighter` pins it: crowding 2.5
	## places more than 0.5. So the verb is `Raise`, the number is still computed
	## and still in the label -- which is the half of the canvas that was the
	## point ("computed, not offered as a gesture") -- and this file's three
	## other inherited copies of the inversion are corrected beside it (the
	## `spacing` tooltip, and `_lm_refresh_crowding()`'s km arithmetic).
	##
	## One `landmark_rejects()` pull serves both chips, on the popover's own
	## click: 3 216 rows in 6.0 ms at the shipping 2048x1311 default, which is a
	## click and not a frame. The renderer's path stays packed (`viewport_host
	## .gd`'s `refresh_annotations`); this one reads `needs_crowding`, which the
	## packed form does not carry, and is exactly the surface `rejects.rs` says
	## the record shape exists for.
	##
	## Neither chip is ever enabled on an *unbuilt capability*. A world where the
	## cap was the binding constraint, or where every spacing rejection was
	## blocked on its own cell, gets a *disabled* chip again -- but disabled on a
	## fact about this world, which is a different claim from the
	## unbuilt-capability reasons these replace.
	##
	## **What this cannot promise, corrected 2026-09-03 after it was measured:**
	## an enabled fit chip is not a guarantee of more landmarks. The figure is a
	## *first-order* floor -- it clears the ring that blocked one candidate, and
	## each newly placed landmark then carries a ring of its own. Measured on
	## seed 483920 / 2400 km / 512x384: the one kind that reached `ok` (`lake`,
	## × 1.05) placed its promised candidate at (54,96) exactly as computed, and
	## that candidate's new ring then rejected (239,208), which had been placed
	## at × 1.00. Net 15 -> 15, total 304 -> 304. The arithmetic was right and
	## the gain was zero.
	##
	## The chip's own tooltip says "floor", not "gain", so the control is honest;
	## an earlier version of *this comment* claimed "neither chip is ever enabled
	## onto a no-op", which is a stronger claim than the mechanism supports and
	## was the same class of false statement as the three crowding inversions
	## this pass removed. Stated here rather than fixed, because suppressing the
	## chip until a *net* gain is proven would need a full trial pass per kind
	## per popover open -- and the honest floor is still the number §5 asks for.
	var rejects := _lm_rejects()
	var acts := HBoxContainer.new()
	acts.add_theme_constant_override("separation", 5)
	box.add_child(acts)
	_lm_fit_chip(acts, _lm_fit_plan(rejects, key, unused))
	_lm_show_chip(acts, _lm_reject_count(rejects, key))
	return pad

## §5's first action, in whichever of `_lm_fit_plan()`'s five states this world
## puts it. Only `ok` is pressable, and it is the only one that carries a
## `Callable` at all -- an enabled chip whose press changes nothing would be a
## new false reason, which is the defect this whole pass exists to remove.
func _lm_fit_chip(row: Control, plan: Dictionary) -> void:
	var state := String(plan.get("state", "none"))
	if state == "ok":
		var target := float(plan["target"])
		var gain := int(plan["gain"])
		var c := DccWidgets.chip(row, "Raise crowding to × %.2f" % target,
			func(): _lm_apply_crowding(target), true)
		c.tooltip_text = (("Sets the Crowding dial above to × %.2f and writes it "
			+ "to the engine. It does NOT re-generate: every count in this "
			+ "popover stays the last pass's until you run the pass again.\n\n"
			+ "× %.2f is the smallest setting this dial offers at which %d of "
			+ "this type's spacing-rejected candidates clear the landmark that "
			+ "blocked them -- measured per candidate by the pass itself, not "
			+ "estimated here. It is a floor rather than a promise: each one "
			+ "that does get placed carries an exclusion ring of its own, so the "
			+ "next pass can still place fewer than %d.")
			% [target, target, gain, gain])
		return
	var label := "Crowding cannot place more"
	if state == "over":
		label = "Needs crowding × %.2f — off this dial" % float(plan.get("target", 0.0))
	var c := DccWidgets.chip(row, label, Callable())
	c.disabled = true
	match state:
		"capped":
			c.tooltip_text = ("The cap was the binding constraint for this type, "
				+ "not the spacing: every candidate it accepted, it placed. Raise "
				+ "the cap on the row above and run the pass again. Moving "
				+ "Crowding would change nothing while the cap is full.")
		"none":
			c.tooltip_text = ("Nothing of this type was rejected by spacing in the "
				+ "last pass, so there is no candidate a denser setting could "
				+ "recover. The highlighted row above says what did stop it.")
		"no_figure":
			c.tooltip_text = (("All %d of this type's listed spacing rejections "
				+ "were blocked by a landmark standing on the candidate's own "
				+ "cell, where no finite Crowding helps. The engine reports that "
				+ "by omitting the figure rather than sending a zero, so this "
				+ "chip has no number to offer instead of a rounded one.")
				% int(plan.get("listed", 0)))
		"over":
			c.tooltip_text = (("The best-placed rejected candidate needs Crowding "
				+ "× %.2f. This dial stops at × %.2f, and the engine does not "
				+ "clamp the figure precisely so that this reads as *not at any "
				+ "setting this app offers* rather than as \"set it to the "
				+ "maximum\". Lower this class's exclusion radius under Placement "
				+ "▸ advanced, or accept the count.")
				% [float(plan.get("target", 0.0)), LM_CROWDING_MAX])
		_:
			c.tooltip_text = ("This build reported no reject rows for this type, "
				+ "so no crowding figure can be derived.")

## §5's second action. The layer, the legend and the colour-per-reason are all
## `map_overlay.gd`'s already; this only turns it on and gets out of the way.
func _lm_show_chip(row: Control, n: int) -> void:
	if n <= 0:
		var off := DccWidgets.chip(row, "No rejects to show", Callable())
		off.disabled = true
		off.tooltip_text = ("This type produced no rejected candidate with a "
			+ "position in the last pass. The rejection list covers the score, "
			+ "spacing and cap rejections; it deliberately does not list the "
			+ "constraint bucket -- \"this cell is not a waterfall\", counted per "
			+ "scanned cell, millions of them at this grid size -- and the funnel "
			+ "above still carries that number.")
		return
	var c := DccWidgets.chip(row, "Show %d rejected" % n, _lm_show_rejects)
	c.tooltip_text = ("Turns on the map's rejected-candidate layer and closes "
		+ "this popover. Each mark is one candidate the pass offered and did not "
		+ "place, coloured by why; seeing them sitting inside the placed ones' "
		+ "exclusion rings is the whole of the spacing argument, and it needs no "
		+ "vocabulary at all.\n\nThe layer is shared: it draws every type's "
		+ "rejections, not only this one's, and stays on until you clear "
		+ "Cartography ▸ Layers ▸ \"Landmark rejects (diagnostic)\".")

## Writes the chip's figure to the dial and to the engine, then says what it did
## and -- the half that matters -- what it did not do.
##
## `HSlider.value` fires `value_changed`, which is `_lm_on_crowding` and so the
## readout and the km line; it does **not** fire `drag_ended`, which is where
## `DccWidgets.slider()` hangs the engine write. That write is therefore made
## here explicitly rather than assumed, the same way `_lm_commit_cap()` makes
## its own.
func _lm_apply_crowding(target: float) -> void:
	var was := _lm_crowding
	_lm_crowding = clampf(target, LM_CROWDING_MIN, LM_CROWDING_MAX)
	if _lm_crowd_slider != null and is_instance_valid(_lm_crowd_slider):
		## Written to the dial and then read back: `Range` snaps to its own step
		## and range, and the number the user acts on next is the dial's, not
		## the one this function was handed.
		_lm_crowd_slider.value = _lm_crowding
		_lm_crowding = _lm_crowd_slider.value
	_lm_refresh_crowding()
	_lm_write("landmark_set_crowding", [_lm_crowding])
	_lm_refresh_headroom()
	if _lm_funnel != null and is_instance_valid(_lm_funnel):
		_lm_funnel.hide()
	if _lm_run_note != null and is_instance_valid(_lm_run_note):
		_lm_run_note.text = (("Crowding is now × %.2f (was × %.2f). Nothing has "
			+ "been regenerated -- every count below is still the previous "
			+ "pass's. Run the landmark pass again to place against the new "
			+ "spacing.") % [_lm_crowding, was])

## Turns the diagnostic layer on and closes the popover so the map is the thing
## being looked at.
##
## `refresh_annotations()` first, and not defensively: it is the one call that
## pushes `landmark_reject_points()` into the overlay, and showing a layer whose
## buffer was never filled would be a chip that does nothing -- the exact shape
## this pass is removing. `ViewportHost` runs it on `landmark_finished` already,
## so this is a guarantee rather than a repair, and it costs the same few
## milliseconds the Icon tool's drag path spends on it every mouse-motion event.
func _lm_show_rejects() -> void:
	if _lm_funnel != null and is_instance_valid(_lm_funnel):
		_lm_funnel.hide()
	if app == null or app.viewport == null:
		return
	if app.viewport.has_method("refresh_annotations"):
		app.viewport.refresh_annotations()
	if app.viewport.has_method("set_layer_visible"):
		app.viewport.set_layer_visible("landmark_rejects", true)

## One line of the placement funnel: label, optional "− N" loss, and the surviving count. The binding stage (the one that limited the run) is accent-coloured; others are faint.
func _lm_funnel_row(box: Control, label_text: String, minus: String, right: String,
		binding: bool) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var token := "accent" if binding else "text_faint"
	var l := DccTheme.mono_label(label_text, token, DccTheme.FS_TINY, 0)
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(l)
	if minus != "":
		var m := DccTheme.mono_label(minus, token, DccTheme.FS_TINY, 0)
		m.custom_minimum_size.x = 52
		m.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		row.add_child(m)
	var rr := DccTheme.mono_label(right, "text_bright" if binding else "text_ghost",
		DccTheme.FS_TINY, 0)
	rr.custom_minimum_size.x = 88
	rr.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	row.add_child(rr)
	box.add_child(row)

# -- landmark refreshes and handlers ------------------------------------------

## Rewrites the landmark panel's headroom note. When the bridge cannot report headroom (`_lm_headroom()` empty) it states only the cap total and says why the rest is missing, rather than inventing a figure; otherwise it shows caps total, the estimated room at the current spacing and the last run's placed count. A no-op when the note label is gone (panel not built or freed).
func _lm_refresh_headroom() -> void:
	if _lm_head_note == null or not is_instance_valid(_lm_head_note):
		return
	var h := _lm_headroom()
	if h.is_empty():
		_lm_head_note.text = ("Caps total %d. The packing estimate and the last " % _lm_caps_total()
			+ "run's total are not reported by this version of Cartalith, so this line "
			+ "carries the one figure it can stand behind.")
		return
	_lm_head_note.text = ("caps total %d · room for about %d at this spacing · "
		+ "last run placed %d") % [int(h.get("caps_total", _lm_caps_total())),
		int(h.get("room_estimate", 0)), int(h.get("last_placed", 0))]

## Sum of the caps of every armed type row in `_lm_rows`; unarmed rows count 0. Feeds the headroom note.
func _lm_caps_total() -> int:
	var n := 0
	for key in _lm_rows:
		var r: Dictionary = _lm_rows[key]
		if bool(r["armed"]):
			n += int(r["cap"])
	return n

## Updates the Crowding readout ("× 0.00") and the second line stating the quoted class's clear radius, formatted through `DccUnits.format`. Display only; no engine write.
func _lm_refresh_crowding() -> void:
	if _lm_crowd_readout != null and is_instance_valid(_lm_crowd_readout):
		_lm_crowd_readout.text = "× %.2f" % _lm_crowding
	if _lm_crowd_note == null or not is_instance_valid(_lm_crowd_note):
		return
	## §4.1: the second line is the whole point. `× 1.00` is arithmetic; `34 km`
	## is a fact about the map the user is looking at.
	##
	## **Follows `Preferences ▸ Units` as of 2026-09-07.** This block used to
	## say kilometres unconditionally, on the grounds that the preference was
	## two reserved ids nothing read. It is a live three-way radio now
	## (`menus.gd`'s `_on_units_choice`, persisted by
	## `DccSettings.set_units_mode`), and `DccUnits.format` is the one
	## formatter every readout in the shell reads it through -- so honouring it
	## here is not a second copy of the preference, it is the only copy.
	##
	## The value handed to it stays canonical km: `_lm_radius_in_force` divides
	## the class radius by Crowding and nothing else, and the engine write on
	## the slider's release (`landmark_set_class_radius`) is untouched.
	##
	## **This multiplied until 2026-09-03 and the engine divides.** The two
	## agreed at the default × 1.00 and nowhere else: at × 2.00 the panel read
	## *"a regional landmark keeps 68 km clear"* while the pass was keeping 17.
	## `LandmarkSettings::radius_km` is `base / crowding_in_force()`, pinned by
	## `crowding_higher_packs_tighter`, and `landmark_settings()` returns
	## `class_radius_km` raw (`lib.rs`'s `landmark_settings_dict`), so this is
	## the only place the division could have been applied and it was not. The
	## slider's own `sparse -> dense` direction was right all along; this line,
	## the `spacing` tooltip and §5's chip label were the three that were not.
	var km := _lm_radius_in_force(_lm_class_radius(LM_QUOTED_CLASS), _lm_crowding)
	var cname := String(LM_CLASS_LABEL.get(LM_CLASSES[LM_QUOTED_CLASS], "")).to_lower()
	_lm_crowd_note.text = "a %s landmark keeps %s clear · sparse → dense" % [
		cname, DccUnits.format(km)]

## Radius in km for landmark class `i` from the mirrored settings. Out-of-range `i` returns 0.0, which is "unknown", never a real radius.
func _lm_class_radius(i: int) -> float:
	return float(_lm_radii[i]) if i >= 0 and i < _lm_radii.size() else 0.0

## Crowding slider tick: mirrors the value and refreshes the readout only. The engine write happens when the drag ends.
func _lm_on_crowding(v: float) -> void:
	_lm_crowding = v
	_lm_refresh_crowding()

## Class-radius slider tick: grows the mirrored array if needed, stores the value, and refreshes the Crowding note when it is the quoted class. No engine write.
func _lm_on_radius(i: int, v: float) -> void:
	while _lm_radii.size() <= i:
		_lm_radii.append(0.0)
	_lm_radii[i] = v
	if i == LM_QUOTED_CLASS:
		_lm_refresh_crowding()

## Reset button: `landmark_reset_settings` through `_lm_write`, then a full panel rebuild so every row re-reads the engine's defaults.
func _lm_reset() -> void:
	_lm_write("landmark_reset_settings", [])
	_lm_rebuild()

## §2.1's zero stop, live: every tick rewrites the readout and the second line
## so the row's own state is honest mid-drag, and nothing is written to the
## engine until the drag ends.
func _lm_on_cap(key: String, v: float) -> void:
	var r: Dictionary = _lm_rows.get(key, {})
	if r.is_empty():
		return
	var rung: int = clampi(int(round(v)), 0, LM_LADDER.size() - 1)
	r["rung"] = rung
	r["armed"] = rung > 0
	if rung > 0:
		r["cap"] = LM_LADDER[rung]
	_lm_refresh_row(key)

## Slider drag start: records whether the row was off, so `_lm_commit_cap` can resume at the retained cap. Unknown key is ignored.
func _lm_drag_start(key: String) -> void:
	var r: Dictionary = _lm_rows.get(key, {})
	if not r.is_empty():
		r["drag_from_off"] = not bool(r["armed"])

## §2.1's *"Drag up from `off` and the slider resumes at 40."*
##
## Implemented as a snap on release rather than mid-drag: leaving the zero stop
## re-arms the type at the number the row was already promising it had kept, and
## the row's own `was 40` is what made that promise, so the value the user lands
## on is the one they were shown. Changing it from there is an ordinary drag
## from an armed state.
##
## **A resumed cap is restored exactly, not re-quantised.** The ladder has no
## 40 -- `off · 1 · 2 · 3 · 5 · 8 · 12 · 20 · 30 · 50 · 80 · 120 · 200` -- so
## running the retained number back through `_lm_rung()` and taking the rung's
## value would silently turn the 40 the row promised into 30, which is a
## different world and a broken promise. The rung is where the *handle* goes;
## `cap` stays the number the store actually holds. Caught by
## `_landmark_probe.gd` §B9, which is why the fixture's default is 40.
func _lm_commit_cap(key: String) -> void:
	var r: Dictionary = _lm_rows.get(key, {})
	if r.is_empty():
		return
	var rung := int(r.get("rung", 0))
	var resumed := 0
	if rung > 0 and bool(r.get("drag_from_off", false)):
		resumed = int(r["retained"])
		if resumed <= 0:
			resumed = int(r["default_cap"])
		if resumed > 0:
			rung = _lm_rung(resumed)
			r["rung"] = rung
			(r["slider"] as HSlider).set_value_no_signal(float(rung))
	r["drag_from_off"] = false
	r["armed"] = rung > 0
	if rung > 0:
		r["cap"] = resumed if resumed > 0 else LM_LADDER[rung]
		r["retained"] = int(r["cap"])
		_lm_write("landmark_set_cap", [key, int(r["cap"])])
	## Disarming writes `armed` and NOT a zero cap -- see `_lm_type_row`'s own
	## header for why the store keeps two fields.
	_lm_write("landmark_set_armed", [key, bool(r["armed"])])
	_lm_refresh_row(key)
	_lm_refresh_group(String(r["family"]))
	_lm_refresh_headroom()

## Family "all on" / "all off": for each buildable row in the family, on restores the retained (else default) cap exactly and arms it, off sets rung 0. Writes
## `landmark_set_cap` and `landmark_set_armed` per row; non-buildable rows are never touched.
func _lm_bulk(family: String, on: bool) -> void:
	for key in _lm_rows:
		var r: Dictionary = _lm_rows[key]
		if String(r["family"]) != family or not bool(r["buildable"]):
			continue
		if on:
			var cap := int(r["retained"])
			if cap <= 0:
				cap = int(r["default_cap"])
			if cap <= 0:
				continue
			## The exact number, not the rung's -- see `_lm_commit_cap()` for
			## why re-quantising a retained cap is a broken promise.
			r["rung"] = _lm_rung(cap)
			r["cap"] = cap
			r["retained"] = cap
			r["armed"] = true
			(r["slider"] as HSlider).set_value_no_signal(float(r["rung"]))
			_lm_write("landmark_set_cap", [String(key), int(r["cap"])])
			_lm_write("landmark_set_armed", [String(key), true])
		else:
			r["rung"] = 0
			r["armed"] = false
			(r["slider"] as HSlider).set_value_no_signal(0.0)
			_lm_write("landmark_set_armed", [String(key), false])
		_lm_refresh_row(String(key))
	_lm_refresh_group(family)
	_lm_refresh_headroom()

## §2.2, all three parts at once: the readout, the placed under-bar and the
## resolved line with its one-word reason.
func _lm_refresh_row(key: String) -> void:
	var r: Dictionary = _lm_rows.get(key, {})
	if r.is_empty():
		return
	var readout: Label = r["readout"]
	var count: Label = r["count"]
	var token: Button = r["token"]
	var under: Control = r["under"]
	var bar: ColorRect = r["bar"]
	var armed := bool(r["armed"])
	var cap := int(r["cap"])
	if not is_instance_valid(readout):
		return
	readout.text = ("%d max" % cap) if armed else "off"

	if not bool(r["buildable"]):
		readout.text = "—"
		count.text = "not buildable"
		token.visible = false
		under.visible = false
		(r["row"] as Control).modulate.a = 0.55
		return
	if not armed:
		var retained := int(r["retained"])
		count.text = ("was %d" % retained) if retained > 0 else "never set"
		token.visible = false
		under.visible = false
		return

	var f: Dictionary = r.get("funnel", {})
	if f.is_empty():
		count.text = "not run yet"
		token.visible = false
		under.visible = false
		return

	var placed := int(f.get("placed", 0))
	var raw := String(f.get("limit", ""))
	var limit := _lm_limit_key(raw)
	count.text = "%d placed ·" % placed
	token.visible = true
	token.text = _lm_limit_word(raw)
	token.tooltip_text = "%s Click for the funnel." % _lm_limit_why(raw)
	## §2.2: `at cap` in accent, every other reason in ink-dim. A panel where
	## nothing is at cap therefore has no accent on any second line, and a user
	## who has genuinely maxed something sees it immediately.
	token.add_theme_color_override("font_color",
		DccTheme.c("accent") if limit == "at_cap" else DccTheme.c("text_ghost"))
	under.visible = true
	bar.custom_minimum_size.x = _lm_bar_px(placed, cap, int(r["rung"]))

## The placed bar's length, in pixels of the same track the slider fills.
##
## §2.2 fixes the invariant rather than the arithmetic: "two bars, same origin,
## different lengths", flush when placed equals cap. The artboard draws every
## armed row's cap bar at full width because it is not drawing a real slider; a
## real one fills to where the cap sits on the ladder, so the placed bar is
## scaled to *that* fill. Do it any other way and a topped-out row stops reading
## as topped out, which is the one thing the pair of bars exists to show.
func _lm_bar_px(placed: int, cap: int, rung: int) -> float:
	if cap <= 0 or rung <= 0:
		return 0.0
	var frac := clampf(float(placed) / float(cap), 0.0, 1.0)
	var fill := float(rung) / float(LM_LADDER.size() - 1)
	return round(frac * fill * float(_lm_track_w()))

## §3.2: `› PHYSICAL   6 of 15 armed · 74 placed`. A count on a closed container
## is worth more than the container -- the same principle `Assets ▸ Icon
## families` already draws, and the reason a user who opens this panel with
## everything collapsed can still see where the map's markers came from.
func _lm_refresh_group(family: String) -> void:
	var g: Dictionary = _lm_groups.get(family, {})
	if g.is_empty():
		return
	var btn: Button = g.get("button")
	if btn == null or not is_instance_valid(btn):
		return
	var armed := 0
	var total := 0
	var placed := 0
	for key in _lm_rows:
		var r: Dictionary = _lm_rows[key]
		if String(r["family"]) != family:
			continue
		total += 1
		if bool(r["armed"]):
			armed += 1
		placed += int((r.get("funnel", {}) as Dictionary).get("placed", 0))
	btn.text = "%s %s   %d of %d armed · %d placed" % [
		DccIcons.SYMBOLS["expand"], String(g["title"]).to_upper(), armed, total, placed]

## Class-chip handler: sets the dimming filter ("" = all) and re-applies it. Rows are dimmed, never hidden.
func _lm_set_filter(cls: String) -> void:
	_lm_filter = cls
	_lm_apply_filter()

## §3.1: the chips DIM the non-matching rows rather than hiding them. A row that
## vanishes takes its own count with it, and a user cannot tell a filtered panel
## from a short one.
func _lm_apply_filter() -> void:
	for k in _lm_chips:
		var b: Button = _lm_chips[k]
		if b != null and is_instance_valid(b):
			DccWidgets.set_segment_on(b, String(k) == _lm_filter)
	for key in _lm_rows:
		var r: Dictionary = _lm_rows[key]
		var hit: bool = _lm_filter == "" or String(r["class"]) == _lm_filter
		var a := 1.0 if hit else 0.28
		if not bool(r["buildable"]):
			a = minf(a, 0.55)
		(r["row"] as Control).modulate.a = a
		(r["line"] as Control).modulate.a = a
		(r["under"] as Control).modulate.a = a

## §9.1 row 17, now closed: `stale_stages()` gained a `landmarks` key (engine
## side, `cartalith-godot/src/lib.rs::stale_stages`) for
## `OUTSTANDING_WORK.md`'s *"Nothing tells the user a landmark result predates
## their icons"* row. Same badge-above-the-button vocabulary as
## `_refresh_staleness`/`_recompute_badge` (§ Recompute, above): plain prose,
## no new chrome.
##
## Three states, checked in the order that matters most to the pass about to
## run: no world; `civ` stale (a run now would place against settlements and
## roads that have not caught up -- worth fixing first); a hand-placed icon
## committed since the last landmark pass (may sit where a landmark would now
## be sited, or block one that already is); else up to date. The two stale
## conditions are independent and both read from `stale_stages()` -- neither
## is inferred from the other, the same discipline this function's previous
## revision could not yet apply to the second one.
func _lm_refresh_stale() -> void:
	if _lm_stale_note == null or not is_instance_valid(_lm_stale_note):
		return
	if bridge == null or not bridge.has_world:
		_lm_stale_note.text = "No world yet -- generate one before running a landmark pass."
		return
	var stages: Dictionary = bridge.stale_stages()
	var civ: Dictionary = stages.get("civ", {})
	if not civ.is_empty():
		var why := String(civ.get("reason", ""))
		if why.is_empty():
			why = String(civ.get("origin", "an edit"))
		_lm_stale_note.text = ("The civ layer under this pass is stale (%s), so a run " % why
			+ "now would place against settlements and roads that have not caught up. "
			+ "Recompute civilisation first.")
		return
	var lm: Dictionary = stages.get("landmarks", {})
	if not lm.is_empty():
		_lm_stale_note.text = ("Stale -- an icon has been placed since the last run. A "
			+ "landmark may now sit under it, or the icon may now block one that "
			+ "would otherwise place. Run landmark pass to catch it up.")
		return
	_lm_stale_note.text = "Up to date -- nothing has changed under it since the last run."

# -- landmark bridge access ---------------------------------------------------
#
# Every call is guarded. A concurrent pass is writing these wrappers and the
# panel must degrade to a disclosed empty state against a build that does not
# have them yet, not crash the dock -- the same `_has()` shape
# `engine_bridge.gd` uses for `sized_api`/`import_api`/`save_api`.

## Landmark kinds from the bridge's `landmark_kinds`, or an empty Array when there is no bridge or an older library lacks the method. Empty means 'unavailable', so callers must not treat it as 'zero kinds exist'.
func _lm_kinds() -> Array:
	if bridge == null or not bridge.has_method("landmark_kinds"):
		return []
	return bridge.landmark_kinds()

## Landmark settings dictionary from the bridge, or `{}` when the bridge lacks `landmark_settings` (older library). `{}` means "unavailable", not default settings.
func _lm_settings() -> Dictionary:
	if bridge == null or not bridge.has_method("landmark_settings"):
		return {}
	return bridge.landmark_settings()

## Landmark headroom estimate from the bridge, or `{}` when it lacks `landmark_headroom` (older library); `{}` means unavailable, not zero headroom.
func _lm_headroom() -> Dictionary:
	if bridge == null or not bridge.has_method("landmark_headroom"):
		return {}
	return bridge.landmark_headroom()

## Last run's placement funnels keyed by kind, or `{}` when `landmark_funnels` is missing. A kind absent from the map has no recorded funnel.
func _lm_funnel_map() -> Dictionary:
	var out := {}
	if bridge == null or not bridge.has_method("landmark_funnels"):
		return out
	for f in bridge.landmark_funnels():
		out[String((f as Dictionary).get("kind", ""))] = f
	return out

## The last pass's rejected candidates, whole rows -- `{kind,x,y,score,reason,
## needs_crowding}`, capped at the best-scoring 256 per kind. Pulled only when
## §5's popover opens: it is 3 216 dictionaries and 6.0 ms at the shipping
## 2048x1311 default, which is fine for a click and would not be for a frame.
## The map's own path uses the packed `landmark_reject_points()` instead
## (`viewport_host.gd`'s `refresh_annotations`); this one is here because
## `needs_crowding` exists in no other shape.
func _lm_rejects() -> Array:
	if bridge == null or not bridge.has_method("landmark_rejects"):
		return []
	return bridge.landmark_rejects()

## The one write path to the landmark bridge: `callv(method, args)` when the bridge has that method, silently nothing otherwise (older library).
func _lm_write(method: String, args: Array) -> void:
	if bridge != null and bridge.has_method(method):
		bridge.callv(method, args)

# -- landmark helpers ---------------------------------------------------------

## The nearest rung to a cap, never equality: a cap stored before this ladder
## changed (or handed over as the engine's own default) must still land on a
## detent rather than on nothing. Same rule `menus.gd`'s
## `_refresh_lighting_menu()` applies to its four value ladders.
static func _lm_rung(cap: int) -> int:
	if cap <= 0:
		return 0
	var best := 1
	for i in range(1, LM_LADDER.size()):
		if absi(LM_LADDER[i] - cap) < absi(LM_LADDER[best] - cap):
			best = i
	return best

## `LandmarkSettings::crowding_in_force()`, mirrored exactly: clamped to
## `[0.05, 3.0]`, and `1.0` for a non-finite value.
##
## Copied rather than approximated for that function's own stated reason -- *"a
## diagnostic that disagrees with the pass it is diagnosing is worse than
## none"*. The floor is not cosmetic either: a literal zero sends the radius to
## infinity and takes the map with it.
static func _lm_crowding_in_force(c: float) -> float:
	return clampf(c, 0.05, 3.0) if is_finite(c) else 1.0

## The ground one class actually keeps clear, km, after Crowding.
##
## **Crowding divides the base radius; it does not multiply it.** Higher packs
## *tighter* -- `radius_km` is `base / crowding_in_force()` and `landmark.rs`'s
## `crowding_higher_packs_tighter` asserts that crowding 2.5 places more than
## 0.5. Three separate statements in this file said the opposite until
## 2026-09-03, all inherited from `WhyFewer.dc.html`'s "Lower crowding to
## × 0.70", a canvas that predates the engine and is the stale party here.
static func _lm_radius_in_force(base_km: float, crowding: float) -> float:
	var base := base_km if is_finite(base_km) and base_km > 0.0 else 0.0
	return base / _lm_crowding_in_force(crowding)

## §5's "Raise crowding to × N": what the dial would have to read for this
## kind's spacing-rejected candidates to clear the ring that blocked them, and
## whether that is a number this app can honestly offer.
##
## `rejects` is `landmark_rejects()`'s row list; `room` is the funnel's
## `cap - placed`. Pure and `static` so `_lmfitchip_probe.gd` can assert every
## branch without standing a dock up.
##
## **`needs_crowding` is absent, never zero, when there is no figure** -- the
## blocker sat on the candidate's own cell, where no finite setting helps. Read
## with `has()`. `get("needs_crowding", 0.0)` is the defect that shipped one
## layer down and was fixed the same day this was written: `0.0` is a plausible
## Crowding rather than an obvious sentinel, and 44 of 614 spacing rows on a
## real world carried it and read as measurements.
##
## Always returns a `state`, never an empty dictionary, so every outcome has a
## sentence of its own instead of one vague disabled tooltip:
##
##   `capped`    -- the cap stopped this type; no crowding places more
##   `none`      -- nothing of this kind was rejected by spacing at all
##   `no_figure` -- every listed spacing reject was blocked on its own cell
##   `over`      -- the smallest workable figure is above this dial's ceiling
##   `ok`        -- `target` is settable and admits `gain` candidates
static func _lm_fit_plan(rejects: Array, kind: String, room: int) -> Dictionary:
	var figures: Array[float] = []
	var listed := 0
	for e in rejects:
		var d: Dictionary = e
		if String(d.get("kind", "")) != kind or String(d.get("reason", "")) != "spacing":
			continue
		listed += 1
		var v: float = float(d["needs_crowding"]) if d.has("needs_crowding") else 0.0
		## `> 0.05` and not `> 0.0`, and it is the same guard twice over.
		##
		## A real figure is `crowding * r / d` with `d < r` and `crowding_in_
		## force()` floored at `0.05`, so it is *strictly greater than the
		## crowding that produced it* and can never be at or under the floor --
		## `rejects.rs`'s own test says so in as many words ("zero must not be
		## reachable as a real figure").
		##
		## Which makes this the shell's guard against **an older cdylib**, and
		## not a theoretical one: measured 2026-09-03 against the extension
		## binary then in `target/debug` (02:43, eleven minutes older than the
		## `rejects.rs` fix at 02:54), all 512 spacing rows on a 512x384 world
		## arrived carrying the key, some of them `0.0`, because that build still
		## marshalled `needs_crowding.unwrap_or(0.0)`. Read on `has()` alone,
		## every one of those became a figure, snapped to × 0.05, and lit a
		## pressable chip offering a setting that places nothing -- the exact
		## false-reason shape this pass exists to remove, re-created by the fix
		## for it. `has()` is still the contract; this is the floor under it.
		if v > 0.05 and is_finite(v):
			figures.append(v)
	## Checked first, and before the reject list is even consulted: a full cap
	## is the dominant fact about this type, and a chip offering a spacing fix
	## under one would be pressable and inert.
	if room <= 0:
		return {"state": "capped", "listed": listed}
	if listed == 0:
		return {"state": "none"}
	if figures.is_empty():
		return {"state": "no_figure", "listed": listed}
	figures.sort()
	var k: int = mini(room, figures.size())
	## Snapped **up** to the dial's step. The nearest step below a candidate's
	## figure is the one setting that provably still rejects it, so rounding to
	## nearest would hand back a chip that moves the number and places nothing.
	## The `1e-9` keeps a figure that is already exactly on a step from being
	## pushed to the next one by the division's own rounding.
	var target: float = ceilf(figures[k - 1] / LM_CROWDING_STEP - 1e-9) * LM_CROWDING_STEP
	if target > LM_CROWDING_MAX:
		return {"state": "over", "target": target, "listed": listed}
	## Recounted against the snapped figure rather than reported as `k`: the
	## snap can only admit more, and claiming the smaller number would understate
	## what the press actually does. Still floored by `room`, because the cap
	## takes them in score order and stops.
	var gain := 0
	for v in figures:
		if v <= target:
			gain += 1
	return {
		"state": "ok", "target": target, "gain": mini(gain, room), "listed": listed,
	}

## How many of `landmark_rejects()`'s rows belong to one kind, any reason --
## §5's "Show N rejected". Counted here rather than read off the funnel because
## the funnel's totals are the TRUE ones and this list is capped at 256 per
## kind: the chip must promise what the map will actually draw.
static func _lm_reject_count(rejects: Array, kind: String) -> int:
	var n := 0
	for e in rejects:
		if String((e as Dictionary).get("kind", "")) == kind:
			n += 1
	return n

## `CON` / `REG` / `LOC` / `CUL` -- §3.1's three-letter mono badge. Derived from
## the engine's own class key rather than tabulated, so a fifth class would get
## a badge instead of a blank gutter.
static func _lm_badge(cls: String) -> String:
	return cls.substr(0, 3).to_upper() if cls.length() >= 3 else cls.to_upper()

## A family key as a group title: `religious_cultural` -> `RELIGIOUS CULTURAL`
## once `group()` upper-cases it.
static func _lm_pretty(key: String) -> String:
	return key.replace("_", " ")

## The dock's own track width, which is a tablet figure on tablet -- the placed
## bar has to share the slider's column exactly, so it reads the same expression
## `DccWidgets.slider()` does rather than the desktop constant.
static func _lm_track_w() -> int:
	return LM_TABLET_TRACK_W if DccTheme.is_tablet() else DccWidgets.TRACK_W

## The header `Button` `DccWidgets.group()` just appended -- it returns the body
## and not the header, and §3.2's counts have to live on the header. Searched
## backwards for the last `Button` child rather than indexed off the end, so a
## change to what `group()` appends after its header does not silently return
## the wrong node.
static func _lm_last_button(parent: Control) -> Button:
	for i in range(parent.get_child_count() - 1, -1, -1):
		var c := parent.get_child(i)
		if c is Button:
			return c
	return null

## v3 CIVIL ▸ MILITARY (`GUI_GAP_REGISTER.md` **CV-25**, built 2026-08-25).
##
## **The register's own reason for calling this new design was wrong**, in the
## way §37 has now been wrong four times: it said the reference models no
## garrisons or fortifications. It models both halves of what this category
## shows. `_umWallSpec`/`_umInferWalls` (reference 22109-22136) are a real
## four-rung fortification ladder, `_civPlaceDefensibility` (23802) is a real
## per-settlement defensive strength, and `_civFactionAggregates`'
## `power.military` -- already ported -- is a real per-faction readout. All
## three are ports now (`cartalith_civ::military`, golden-verified).
##
## The port had also been feeding that military axis a constant zero for its
## `0.35 * fortifiedFraction` term, because `FactionPlace::fortified` had no
## producer. It has one now, so these numbers are *closer* to the reference
## than the ones any other caller has been getting.
##
## What is still genuinely absent, and stays absent: unit movement and combat
## (Ruling AW excluded both). Garrison headcounts are derived now
## (`MILITARY_MANPOWER_SCOPE.md` §5.6, MM-6), campaigns are drawn in CARTO ▸
## Conflict (§5), and the whole category reads at the Timeline cursor (§5.7,
## MM-8) -- see the section's own note.
func _build_military() -> void:
	_military_body = DccWidgets.category(self, "Military", categories)
	_fill_military(_military_body)

## The three `sort_custom` comparators CV-25/CV-26 need, as named statics
## rather than inline lambdas: a GDScript lambda body cannot wrap onto a
## second line, and one written as a long single line is unreadable.
static func _by_military(x, y) -> bool:
	return float((x as Dictionary).get("military", 0.0)) > float((y as Dictionary).get("military", 0.0))

## Sort predicate for the fortification list: highest `defensibility` first; a missing value counts as 0.0.
static func _by_defensibility(x, y) -> bool:
	return float((x as Dictionary).get("defensibility", 0.0)) > float((y as Dictionary).get("defensibility", 0.0))

## Sort predicate for relationship pairs: highest `value` first; a missing value counts as 0.0.
static func _by_relation_value(x, y) -> bool:
	return float((x as Dictionary).get("value", 0.0)) > float((y as Dictionary).get("value", 0.0))

## Fills CIVIL ▸ Military at the Timeline cursor's year: Conflicts, Faction strength, Manpower, Garrisons, Fortifications, Campaigns and the Not-built note.
## Reads `civ_military_summary_at(cursor)`; a missing reading prints why. Stores `_military_reading_key` so a cursor move can refill it. Read-only.
func _fill_military(parent: Control) -> void:
	## SP-4's drawn conflicts. Here, not a fourteenth category: Ruling L fixed
	## CIVIL's thirteen in the owner's order, and a conflict reads this
	## category's own manpower model. ● = active in the cursor's year.
	_conflicts_section = DccWidgets.section(parent, "Conflicts")
	_fill_conflicts(_conflicts_section, bridge.conflict_list())
	## MM-8: read at the Timeline cursor, from the record in force there.
	var cursor := bridge.get_civ_year()
	var data: Dictionary = bridge.civ_military_summary_at(cursor)
	_military_reading_key = _military_key(cursor)
	var factions: Array = data.get("factions", [])
	var places: Array = data.get("settlements", [])

	var strength := DccWidgets.section(parent, "Faction strength")
	var reading := DccWidgets.note(strength, _military_reading_text(data, cursor))
	reading.tooltip_text = _military_basis_text(data)
	reading.mouse_filter = Control.MOUSE_FILTER_PASS
	if factions.is_empty():
		## Ruling GI: with a world and no faction, the empty list is the answer, not a missing world.
		var why := FactionRosterWindow.NO_FACTIONS if bridge.has_world else "No factions -- generate a world first."
		match String(data.get("reading", "")):
			"none_in_force", "unreadable":
				why = "No reading at this year -- see the line above."
		DccWidgets.note(strength, why)
	else:
		DccWidgets.note(strength,
			"_civFactionAggregates' military axis: 45% relative population, 35% "
			+ "the share of this faction's settlements that are fortified, 20% its "
			+ "capital's tier. The reference's own words for the whole power "
			+ "breakdown are \"explicitly derived/heuristic, never presented as "
			+ "simulated\", and that holds here.")
		## Descending by military power: the readout's whole job is to let
		## two factions be compared, and a roster-index order buries that.
		var rows := factions.duplicate()
		rows.sort_custom(_by_military)
		var list := DccWidgets.group(strength, "By military power")
		for r in rows:
			var d: Dictionary = r
			var f := int(d.get("faction", 0))
			var b := DccWidgets.action(list, "%s -- %d/100 · %d of %d fortified" % [
				String(d.get("name", "?")), int(round(float(d.get("military", 0.0)))),
				int(d.get("fortified_count", 0)), int(d.get("settlement_count", 0))],
				## FH-1 (`FACTION_HUB_DESIGN.md` §4): opens the Factions hub on its
				## Military tab, not the right-dock card -- the card stays reachable
				## from Settlement ▸ Politics, the Factions category's own rows and
				## the manpower rows below, and it links on to the hub
				## (`right_dock.gd` `_build_faction`). Must pass `f`: without it the
				## hub lands on the last-selected faction, not the row's.
				func(): app.open_faction_roster(f, "military"))
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.tooltip_text = ("Capital %s · overall power %d/100 · walls: %d stone, "
				+ "%d palisade, %d ditch. Opens this faction in Factions, on its Military tab.") % [
				String(d.get("capital", "—")), int(round(float(d.get("overall", 0.0)))),
				int(d.get("walled_stone", 0)), int(d.get("walled_palisade", 0)),
				int(d.get("walled_ditch", 0))]

	_fill_manpower(parent, factions)
	_fill_garrisons(parent, factions, places)

	var forts := DccWidgets.section(parent, "Fortifications")
	if places.is_empty():
		DccWidgets.note(forts, "No settlements -- generate a world first.")
	else:
		DccWidgets.note(forts,
			"_umWallSpec's ladder -- none · ditch · palisade · stone -- from tier, "
			+ "function, threat (the fortified trait), wealth, age and command of "
			+ "the ground. Defensive strength blends the terrain's own ruggedness "
			+ "with whether the place is walled. The place editor's Walls, Age, "
			+ "Traits and Specialisation overrides all feed this; before today "
			+ "Walls and Age reached nothing at all.")
		var walled: Array = []
		for p in places:
			if bool((p as Dictionary).get("walled", false)):
				walled.append(p)
		walled.sort_custom(_by_defensibility)
		DccWidgets.note(forts, "%d of %d settlements are fortified." % [walled.size(), places.size()])
		var list := DccWidgets.group(forts, "Strongest places", walled.size() <= 12)
		## `civ_military_summary`'s `index` is into `bridge.settlements()`, so
		## a row pins the settlement through the same call `_settlement_row`
		## uses rather than a second selection path.
		var roster := bridge.settlements()
		for p in walled:
			var d: Dictionary = p
			## Absent for a recorded settlement that is gone from the live list.
			var idx := int(d["index"]) if d.has("index") else -1
			var b := DccWidgets.action(list, "%s -- %s wall · defence %d%%" % [
				String(d.get("name", "?")), String(d.get("wall_spec", "none")),
				int(round(100.0 * float(d.get("defensibility", 0.0))))],
				func():
					if idx >= 0 and idx < roster.size():
						app.select("settlement", idx))  ## PC-1: the one selection
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.tooltip_text = "%s · population %d · faction %d. Pin it in the right dock." % [
				String(d.get("kind", "")).capitalize(), int(d.get("pop", 0)), int(d.get("faction", 0))]

	## STATUS MM-6/7/8. Ruling AV's one-line "considered and declined" wording
	## (`70adb7a`) is superseded by **Ruling AW** (2026-09-24): campaigns over
	## time are not declined. They are drawn in CARTO ▸ Conflict
	## (`MILITARY_MANPOWER_SCOPE.md` §5, `conflict_campaigns`), so this panel
	## points there. Garrisons (MM-6, §5.6) and this panel following the cursor
	## (MM-8, §5.7) are built; what the ruling excluded is said as excluded.
	var camp := DccWidgets.section(parent, "Campaigns")
	DccWidgets.note(camp,
		"War campaigns over time are drawn on the map in CARTO ▸ Conflict: siege lines, fronts, and the cells that changed hands since each conflict began, following the year cursor. A siege names its besieged place's garrison. The conflict overlay shows each side's manpower.")
	var gaps := DccWidgets.section(parent, "Not built")
	DccWidgets.note(gaps,
		"Units do not move and battles are not simulated; nothing here decides a fight. A year recorded before ag-tech, government and place overrides were kept with it is read with today's; the line above says which.")

## MM-8: the reading this panel was filled from, as a key -- the recorded year
## in force at `cursor` and the number of records, so adding or removing a year
## counts as a change too.
func _military_key(cursor: int) -> String:
	var yif: Dictionary = bridge.civ_year_in_force(cursor)
	return "%s|%d" % [str(yif.get("year", "-")), bridge.get_civ_timeline_years().size()]

## Refill Military when the cursor's reading changes, and only then.
func _on_military_cursor() -> void:
	if _military_body == null or not is_instance_valid(_military_body):
		return
	## A refill is already waiting for the category to open; it reads the
	## cursor when it runs, so stepping the cursor now would only compute the
	## same aggregate twice (and the key below belongs to the old fill).
	if DccWidgets.has_pending_fill(_military_body):
		return
	if _military_key(bridge.get_civ_year()) == _military_reading_key:
		return
	_clear_body(_military_body)
	_fill_military(_military_body)

## The reading line's tooltip: what each input of the reading is taken from.
## Says "today's" for ag-tech/government and for the place editor's overrides
## only when the year did not record them (`institutions_recorded` /
## `overrides_recorded` from `civ_military_summary_at`, SAVEFILE_COMPAT §10.1).
## An absent flag is read as "not recorded" -- an older engine without the keys
## really does read today's, so the fallback is the true statement.
static func _military_basis_text(data: Dictionary) -> String:
	var text := "Settlements, roads and claims are the recorded year's. "
	if String(data.get("reading", "")) != "recorded":
		return text + "Edits made since a year was recorded are not in its reading until you record it again."
	var inst := bool(data.get("institutions_recorded", false))
	var ovr := bool(data.get("overrides_recorded", false))
	if inst and ovr:
		text += "Ag-tech, government and the place editor's overrides are the recorded year's too. "
	elif inst:
		text += ("Ag-tech and government are the recorded year's; the place editor's "
			+ "overrides are today's (this year did not record them). ")
	elif ovr:
		text += ("The place editor's overrides are the recorded year's; ag-tech and "
			+ "government are today's (this year did not record them). ")
	else:
		text += ("Ag-tech, government and the place editor's overrides are today's: "
			+ "this year was recorded before they were kept with it. ")
	return text + "Edits made since a year was recorded are not in its reading until you record it again."

## The one line that says what year the headcounts below are, per
## `civ_military_summary_at`'s `reading`.
static func _military_reading_text(data: Dictionary, cursor: int) -> String:
	match String(data.get("reading", "")):
		"recorded":
			var y := int(data.get("year_in_force", cursor))
			if y == cursor:
				return "Reading: year %d, as recorded." % y
			return "Reading: year %d, the record in force at the cursor's %d." % [y, cursor]
		"none_in_force":
			return ("No reading at year %d: nothing is recorded that early. The earliest "
				+ "recorded year is %d.") % [cursor, int(data.get("earliest_year", cursor))]
		"unreadable":
			return ("No reading at year %d: the claims recorded for year %d cannot be "
				+ "rebuilt on this map's grid.") % [cursor, int(data.get("year_in_force", cursor))]
		"live":
			return "Reading: the world as it stands -- no year is recorded yet."
	return "Reading: unknown (a year-aware military summary is not available in this version of Cartalith)."

## One settlement's MM-6 garrison as a row: `{value, why, ok}`, from
## `civ_settlement_garrison(tid, year)`. Shared by the right dock and the place
## editor so the two cannot word the same figure two ways. An absent figure is
## a dash with its reason, never a 0 (`MISTAKES.md`).
static func garrison_row(g: Dictionary, cursor: int) -> Dictionary:
	var when := "the world as it stands"
	if String(g.get("reading", "")) == "recorded":
		when = "year %d, the record in force at the cursor's %d" % [int(g.get("year_in_force", cursor)), cursor]
	if g.is_empty():
		return {"value": "—", "ok": false,
			"why": "No garrison figure: no world yet, or garrisons are not available in this version of Cartalith."}
	## Ruling GI: in a world with no faction the figure is the settlement's own (`loose`), not a share.
	if g.has("garrison") and bool(g.get("loose", false)):
		return {"value": _head(float(g["garrison"])), "ok": true,
			"why": ("Read at %s. Its own garrison: there are no factions, so no faction army is split; "
				+ "this is the standing army the manpower model gives a polity of this one settlement "
				+ "Where it is quartered, not a deployment.") % when}
	if g.has("garrison"):
		return {"value": _head(float(g["garrison"])), "ok": true,
			"why": ("Read at %s. %.1f%% of its faction's standing army of %s, by population, "
				+ "walls and capital (×%.2f) and border exposure %.2f -- "
				+ "Where the army is quartered, not a deployment.") % [
				when, 100.0 * float(g.get("garrison_share", 0.0)),
				_head(float(g.get("faction_garrison", 0))),
				float(g.get("garrison_multiplier", 1.0)), float(g.get("border_exposure", 0.0))]}
	var why := ""
	match String(g.get("absent", "")):
		"no_reading":
			why = "Nothing is recorded at or before year %d, so there is no reading." % cursor
		"not_recorded":
			why = "This settlement is not in the settlements recorded for %s." % when
		"unclaimed":
			why = "Unclaimed: no faction's standing army is split here."
		"no_standing":
			why = "Its faction's standing army could not be split at %s (no settlement with a population)." % when
		"no_claim_grid":
			## `civ_settlement_garrison`'s own doc: a live reading with no claim
			## grid splits no army -- border exposure and the standing army are
			## both claimed-cell figures -- so this is not `no_standing`.
			why = FactionRosterWindow.NO_CLAIM_GRID
		_:
			why = "No garrison figure."
	return {"value": "—", "ok": false, "why": why}

## MM-6 (`MILITARY_MANPOWER_SCOPE.md` §5.6): each faction's standing army split
## across its settlements. The rule is on screen in one sentence, and each row's
## tooltip shows the terms, because the split has no reference to check it by.
static func _by_garrison(x, y) -> bool:
	return int((x as Dictionary).get("garrison", 0)) > int((y as Dictionary).get("garrison", 0))

## Garrisons section: per-faction quartering of the standing army, plus the Border-exposure weight slider, which writes `set_garrison_exposure_scale` (Ruling AZ).
## Rows pin a settlement in the right dock. With no faction it lists the loose garrisons instead (`_fill_loose_garrisons`).
func _fill_garrisons(parent: Control, factions: Array, places: Array) -> void:
	var sec := DccWidgets.section(parent, "Garrisons")
	if factions.is_empty():
		_fill_loose_garrisons(sec, places)
		return
	DccWidgets.note(sec,
		"Where each standing army is quartered when no campaign runs. Each place "
		+ "weighs its population, times the reference's own military weights for "
		+ "walls and the capital (0.35 and 0.20 against population's 0.45), times "
		+ "one plus its border exposure times the dial below: its share of the "
		+ "faction's frontier with another faction. The parts add up to the "
		+ "standing army exactly.")
	## Ruling AZ (2026-09-28, `LARGE_ITEM_RULINGS.md`): the border-exposure
	## scale is a user setting now, not the fixed `1.0` the rule shipped with
	## (`MILITARY_MANPOWER_SCOPE.md` §5.6). `0` turns the border term off; the
	## slider's own tooltip carries the reason for its upper end.
	DccWidgets.dock_slider(sec, "Border-exposure weight", 0.0, 5.0, 0.1,
		bridge.get_garrison_exposure_scale(), "×",
		func(v: float): bridge.set_garrison_exposure_scale(v),
		"How much more a faction's most-exposed place garrisons than the same "
		+ "place would in the interior. 0 removes the border term; 1 is the "
		+ "reference figure this rule shipped with (double); above 5 the "
		+ "border term alone would already outweigh the whole walls/capital "
		+ "multiplier, so the split stops being about emphasis and starts "
		+ "being decided by this dial alone.",
		func():
			_clear_body(_military_body)
			_fill_military(_military_body))
	var rows := factions.duplicate()
	rows.sort_custom(_by_standing)
	for r in rows:
		var d: Dictionary = r
		var f := int(d.get("faction", 0))
		var mine: Array = []
		for p in places:
			var pd: Dictionary = p
			if int(pd.get("faction", 0)) == f and pd.has("garrison"):
				mine.append(pd)
		mine.sort_custom(_by_garrison)
		if not d.has("garrison_total"):
			DccWidgets.note(sec, "%s -- no garrison figure: this faction's standing army could not be split (no settlement with a population)." % String(d.get("name", "?")))
			continue
		var g := DccWidgets.group(sec, "%s -- %s in %d places" % [String(d.get("name", "?")),
			_head(float(d["garrison_total"])), int(d.get("garrisoned_count", mine.size()))], false)
		for p in mine:
			var pd: Dictionary = p
			var idx := int(pd["index"]) if pd.has("index") else -1
			var b := DccWidgets.action(g, "%s -- %s (%.0f%%)" % [String(pd.get("name", "?")),
				_head(float(pd["garrison"])), 100.0 * float(pd.get("garrison_share", 0.0))],
				func():
					var roster := bridge.settlements()
					if idx >= 0 and idx < roster.size():
						app.select("settlement", idx))  ## PC-1: the one selection
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.disabled = idx < 0
			b.tooltip_text = ("Population %d · %s wall · border exposure %.2f · walls/capital "
				+ "multiplier ×%.2f.%s") % [int(pd.get("pop", 0)), String(pd.get("wall_spec", "none")),
				float(pd.get("border_exposure", 0.0)), float(pd.get("garrison_multiplier", 1.0)),
				" Pin it in the right dock." if idx >= 0 else " Not in today's settlement list."]

## Ruling GI (owner 2026-11-21): a world with no faction has no faction army to quarter. Each
## settlement keeps its own garrison (`garrisons_for` in `civ_military_bridge.rs`: the manpower
## model's standing army for a polity of one), and the engine sends it on the settlement rows with
## no faction. Lists those, largest first; a reading with none says so. Rows pin the settlement.
func _fill_loose_garrisons(sec: Control, places: Array) -> void:
	var mine: Array = []
	for p in places:
		var pd: Dictionary = p
		if int(pd.get("faction", 0)) == 0 and pd.has("garrison"):
			mine.append(pd)
	if mine.is_empty():
		DccWidgets.note(sec, "No factions to garrison at this reading.")
		return
	mine.sort_custom(_by_garrison)
	var total := 0
	for pd in mine:
		total += int((pd as Dictionary)["garrison"])
	DccWidgets.note(sec,
		"No factions: every settlement is loose and keeps its own garrison, the standing army "
		+ "the manpower model gives a polity of that one settlement. There are no faction armies, "
		+ "levies or wars.")
	var g := DccWidgets.group(sec, "Loose settlements -- %s in %d places" % [_head(float(total)), mine.size()], false)
	for p in mine:
		var pd: Dictionary = p
		var idx := int(pd["index"]) if pd.has("index") else -1
		var b := DccWidgets.action(g, "%s -- %s" % [String(pd.get("name", "?")), _head(float(pd["garrison"]))],
			func():
				var roster := bridge.settlements()
				if idx >= 0 and idx < roster.size():
					app.select("settlement", idx))  ## PC-1: the one selection
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.disabled = idx < 0
		b.tooltip_text = "Population %d · %s wall.%s" % [int(pd.get("pop", 0)), String(pd.get("wall_spec", "none")),
			" Pin it in the right dock." if idx >= 0 else " Not in today's settlement list."]

## The manpower half of CIVIL ▸ MILITARY (`MILITARY_MANPOWER_SCOPE.md`, built
## 2026-08-25 on the owner's own supplied specification).
##
## **Four outputs, not one "military size" statistic**, because they diverge
## radically: Imperial Rome kept ~250 000 regulars over perhaps 45-120 million
## people, while Republican Rome temporarily mobilised 17-29 % of its citizen
## body in the Second Punic War. A single number cannot say both.
##
## The five variables are shown beside the four outputs on purpose. This model
## has **no reference implementation to check against** -- the frozen snapshot
## has no army-size code at any line -- so the only defensible presentation is
## one that shows its working and lets the reader disagree with a driver
## rather than with a headcount.
##
## The era row is a **sanity band, never a driver**: it is derived from the
## five variables and reported with "within"/"above"/"below" rather than
## clamping anything. The owner's own words: *"these are modelling ranges, not
## historical laws."*
static func _by_standing(x, y) -> bool:
	return float(((x as Dictionary).get("manpower", {}) as Dictionary).get("standing_army", 0.0)) > float(((y as Dictionary).get("manpower", {}) as Dictionary).get("standing_army", 0.0))

## `1 240` rather than `1240.0` everywhere below -- these are headcounts, and
## a decimal point on a headcount reads as precision the model does not have.
static func _head(v: float) -> String:
	return FactionRosterWindow._thousands(int(round(v)))

## Everything one faction's row cannot fit: the populations the four outputs
## are drawn from, the two durations, and the era band with its verdict.
##
## The band is quoted with the verdict rather than instead of it, so a faction
## outside its era's range reads as a finding about that faction and not as a
## bug in the table.
##
## The era percentages are shares of the CITIZEN / FREE population and are
## labelled as such, so the citizen figure is quoted on its own line first
## (owner ruling, 2026-08-25). A band verdict whose denominator is invisible
## is a number a reader cannot argue with, which is the one thing this whole
## section is built not to be.
static func _manpower_tooltip(m: Dictionary) -> String:
	return ("Total population %s (%s in farming, %s of military age).\n"
		+ "Citizen / free population %s — %.0f%% of the total, and the "
		+ "denominator the era bands are read against.\n"
		+ "Professional core %s of the standing army.\n"
		+ "A field army stays out %d days; a full levy %d.\n"
		+ "Era: %s — %s. Standing %.2f%% of citizens (band %.1f-%.1f%%, %s); "
		+ "mobilization %.1f%% (band %.0f-%.0f%%, %s).\n"
		+ "Open this faction in the right dock.") % [
		_head(float(m.get("total_population", 0.0))),
		_head(float(m.get("farming_population", 0.0))),
		_head(float(m.get("mobilization_pool", 0.0))),
		_head(float(m.get("citizen_population", 0.0))),
		100.0 * float(m.get("citizen_fraction", 0.0)),
		_head(float(m.get("professional_core", 0.0))),
		int(round(float(m.get("field_duration_days", 0.0)))),
		int(round(float(m.get("emergency_duration_days", 0.0)))),
		String(m.get("era", "?")), String(m.get("era_constraint", "")),
		100.0 * float(m.get("standing_citizen_share", 0.0)),
		100.0 * float(m.get("era_standing_lo", 0.0)),
		100.0 * float(m.get("era_standing_hi", 0.0)),
		String(m.get("era_standing_verdict", "?")),
		100.0 * float(m.get("emergency_citizen_share", 0.0)),
		100.0 * float(m.get("era_mobilization_lo", 0.0)),
		100.0 * float(m.get("era_mobilization_hi", 0.0)),
		String(m.get("era_mobilization_verdict", "?"))]

## Manpower section: standing, field and emergency figures per faction, how long each can stay out, what drives it and the reference bands, from each
## faction's `manpower` dictionary (a faction without one is skipped). Rows open the faction in the right dock. Read-only.
func _fill_manpower(parent: Control, factions: Array) -> void:
	var sec := DccWidgets.section(parent, "Manpower")
	if factions.is_empty():
		DccWidgets.note(sec, "No faction armies or levies: there are no factions. Each settlement's own garrison is under Garrisons."
			if bridge.has_world else "No factions -- generate a world first.")
		return

	DccWidgets.note(sec,
		"Agricultural technology does not set army size. It sets surplus, "
		+ "labour requirements, transport, the taxation base and administrative "
		+ "capacity, and manpower is supported out of those -- so this reports "
		+ "four separate figures that can differ radically for one population, "
		+ "and the five variables behind them.")

	var rows := factions.duplicate()
	rows.sort_custom(_by_standing)

	var list := DccWidgets.group(sec, "Standing · field · emergency")
	for r in rows:
		var d: Dictionary = r
		var m: Dictionary = d.get("manpower", {})
		if m.is_empty():
			continue
		var f := int(d.get("faction", 0))
		var b := DccWidgets.action(list, "%s -- standing %s · field %s · levy %s" % [
			String(d.get("name", "?")), _head(float(m.get("standing_army", 0.0))),
			_head(float(m.get("field_army", 0.0))),
			_head(float(m.get("emergency_mobilization", 0.0)))],
			## PC-4: through the one selection path (was the dock's `show_faction()`).
			func(): app.select("faction", f))
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.tooltip_text = _manpower_tooltip(m)

	## Closed by default: it is the model's most informative output and also
	## its densest, and the three headcounts above are what a first read wants.
	var dur := DccWidgets.group(sec, "How long each can stay out", false)
	DccWidgets.note(dur,
		"The largest force sustainable for a given campaign length. 30 days is "
		+ "feasible, 90 difficult, 180 severe disruption, and a year needs a "
		+ "substantially different fiscal system -- a feudal obligation typically "
		+ "expired at about two months. A figure marked ⌈pool⌉ is capped by how "
		+ "many can be raised at all rather than by how long they can be fed.")
	for r in rows:
		var d: Dictionary = r
		var m: Dictionary = d.get("manpower", {})
		var ladder: Array = m.get("force_ladder", [])
		if ladder.size() < 4:
			continue
		var parts := PackedStringArray()
		for e in ladder:
			var l: Dictionary = e
			parts.append("%dd %s%s" % [int(l.get("days", 0)), _head(float(l.get("force", 0.0))),
				" ⌈pool⌉" if bool(l.get("capped_by_pool", false)) else ""])
		DccWidgets.note(dur, "%s -- %s" % [String(d.get("name", "?")), " · ".join(parts)])

	var drv := DccWidgets.group(sec, "What drives it", false)
	DccWidgets.note(drv,
		"Five interacting variables. Technology is deliberately not one of "
		+ "them: it enters only through the agricultural labour ratio, which is "
		+ "why two factions on the same ag-tech row with different governments, "
		+ "roads and land get different answers.")
	for r in rows:
		var d: Dictionary = r
		var m: Dictionary = d.get("manpower", {})
		if m.is_empty():
			continue
		var n := DccWidgets.note(drv, "%s -- farming %.0f%% · surplus/farmer %.2f · extraction %.1f%% · professional %.0f%% · logistics %.2f" % [
			String(d.get("name", "?")),
			100.0 * float(m.get("agricultural_labour_ratio", 0.0)),
			float(m.get("food_surplus_per_farmer", 0.0)),
			100.0 * float(m.get("fiscal_extraction_efficiency", 0.0)),
			100.0 * float(m.get("professionalization", 0.0)),
			float(m.get("logistics_capacity", 0.0))])
		n.tooltip_text = ("Ag-tech %s · government %s. State capacity %.2f, the "
			+ "term both extraction and professionalisation scale from. Ecological "
			+ "factor %.2f -- how well this faction's own territory feeds the "
			+ "people on it RELATIVE TO THE WORLD'S (1.0 = the world's own land "
			+ "per person, so the map's scale drops out), and the reason "
			+ "geography moves the answer at all: below 1 it cuts the standing "
			+ "army's budget in proportion; above 1 it adds no revenue but feeds "
			+ "a larger field army on the march, up to 90%% of the levy. "
			+ "A soldier costs the treasury "
			+ "%.2f subsistence-equivalents at this agricultural labour ratio.") % [
			String(m.get("ag_tech", "?")), String(m.get("government", "?")),
			float(m.get("state_capacity", 0.0)), float(m.get("ecological_factor", 0.0)),
			float(m.get("soldier_upkeep", 0.0))]
		n.mouse_filter = Control.MOUSE_FILTER_PASS

	## The era band's denominator, on screen rather than buried in a tooltip
	## (owner ruling, 2026-08-25). Before this, a "below" verdict was a
	## percentage of an invisible divisor; now the divisor is a headcount a
	## reader can disagree with, next to the government that produced it.
	var civ := DccWidgets.group(sec, "Who the bands are measured against", false)
	DccWidgets.note(civ,
		"The era percentages are shares of the CITIZEN / FREE population, not "
		+ "of the total -- the specification's own Republican Rome figure is "
		+ "quoted as \"17-29 % of its citizen population\". That body is a "
		+ "government's own share (a kin-based chiefdom counts nearly everyone; "
		+ "a slave-holding empire counts a minority), widened as a society "
		+ "leaves agriculture behind, since serfdom and slavery are agrarian "
		+ "institutions. It sets no headcount above -- only what they are a "
		+ "percentage of.")
	for r in rows:
		var d: Dictionary = r
		var m: Dictionary = d.get("manpower", {})
		if m.is_empty():
			continue
		var n := DccWidgets.note(civ, "%s -- citizens %s of %s (%.0f%%) · standing %.2f%% %s · mobilization %.1f%% %s · %s" % [
			String(d.get("name", "?")),
			_head(float(m.get("citizen_population", 0.0))),
			_head(float(m.get("total_population", 0.0))),
			100.0 * float(m.get("citizen_fraction", 0.0)),
			100.0 * float(m.get("standing_citizen_share", 0.0)),
			String(m.get("era_standing_verdict", "?")),
			100.0 * float(m.get("emergency_citizen_share", 0.0)),
			String(m.get("era_mobilization_verdict", "?")),
			String(m.get("era", "?"))])
		n.tooltip_text = ("Government %s. Bands: standing %.1f-%.1f%%, "
			+ "mobilization %.0f-%.0f%%. Against TOTAL population the same two "
			+ "figures would read %.2f%% and %.1f%%, which is the reading the "
			+ "first build of this model used.") % [
			String(m.get("government", "?")).replace("_", " "),
			100.0 * float(m.get("era_standing_lo", 0.0)),
			100.0 * float(m.get("era_standing_hi", 0.0)),
			100.0 * float(m.get("era_mobilization_lo", 0.0)),
			100.0 * float(m.get("era_mobilization_hi", 0.0)),
			100.0 * float(m.get("standing_share", 0.0)),
			100.0 * float(m.get("emergency_share", 0.0))]
		n.mouse_filter = Control.MOUSE_FILTER_PASS

	## The owner's own modelling caution, and the reason it is a number rather
	## than a warning string: ancient army figures are massively exaggerated
	## (Xerxes' invasion is described in millions and reconstructs to ~70 000
	## infantry and 9 000 cavalry), so the honest check is what could have been
	## fed in one place, not what a chronicle claims.
	##
	## `concentration_ratio` is field_army / emergency_mobilization; the engine
	## writes 0.0 when the emergency figure is zero, which means "no value",
	## not "0 %". A bound on EVERY faction is the largest ratio, not the
	## smallest; with no faction carrying a value, no percentage is printed.
	var highest := -1.0
	for r in rows:
		var m: Dictionary = (r as Dictionary).get("manpower", {})
		var c := float(m.get("concentration_ratio", 0.0))
		if c > 0.0 and c > highest:
			highest = c
	if highest > 0.0:
		DccWidgets.note(sec,
			"Plausibility: no faction here can concentrate more than %.0f%% of what "
			% [100.0 * highest]
			+ "it can raise. A host reported above its own field-army figure could "
			+ "not have been supplied in one place, whatever the source says.")
	else:
		DccWidgets.note(sec,
			"Plausibility: a host reported above a faction's own field-army figure "
			+ "could not have been supplied in one place, whatever the source says. "
			+ "No faction here can raise an emergency force, so there is no share "
			+ "to report.")

	## Said on screen rather than only in the scope document, because the
	## denominator the bands are read against is a modelling decision and not
	## an implementation detail -- it moves every verdict on this screen.
	DccWidgets.note(sec,
		"Era bands are a sanity check and never a driver — the era is derived "
		+ "from the five variables, not chosen, and nothing is clamped into "
		+ "range. They are shares of the citizen / free population (owner "
		+ "ruling, 2026-08-25), which is the reading the specification's own "
		+ "Republican Rome citation states outright and the one that stops its "
		+ "own Imperial Rome figure — ~250 000 regulars over 45–120 million — "
		+ "sitting under the classical band's 1 % floor. The four headcounts "
		+ "above are calibrated on the specification's worked examples and are "
		+ "unaffected by it.")


## v3 CIVIL ▸ RELATIONSHIPS (`GUI_GAP_REGISTER.md` **CV-26**, built 2026-08-25).
##
## The register's structural objection was the right one and it is what this
## builds: *there was no edge between two factions to hold a value*. There is
## one now (`cartalith_civ::relations`) -- **derived and recomputed**, the same
## shape as the aggregates and the wildlife regions, never stored, never
## saved, never changing on its own.
##
## Unlike Military above, this one has no reference implementation: the frozen
## snapshot's only hits for diplomacy, alliance, vassal or treaty are prose.
## So it is deliberately the smallest defensible thing -- four symmetric terms
## over quantities the civ layer already computes, each reported beside the
## verdict so the reader can disagree with it.
##
## Diplomacy actions, treaties, vassalage and change over time are **out of
## scope by design**, not by omission; the section's own note says so.
func _build_relationships() -> void:
	_relations_body = DccWidgets.category(self, "Relationships", categories)
	_fill_relationships(_relations_body)

## Fills CIVIL ▸ Relationships from `civ_faction_relations()`: every faction pair, strongest first, each opening the hub's Relations tab. The standing is
## derived on every open and never stored; fewer than two factions prints a note, not an empty list.
func _fill_relationships(parent: Control) -> void:
	var pairs: Array = bridge.civ_faction_relations()

	var sec := DccWidgets.section(parent, "Standing")
	if pairs.is_empty():
		DccWidgets.note(sec,
			"Fewer than two factions -- generate a world, or add a faction in the "
			+ "roster window. A relation needs two parties.")
	else:
		DccWidgets.note(sec,
			"Derived, not simulated: shared culture (+30), shared or opposed faith "
			+ "(±20), how much of what each side lacks the other exports (+25), and "
			+ "friction along a shared border, weighted by how evenly matched the "
			+ "two are (−55). Recomputed on every open; nothing here is stored.")
		var rows := pairs.duplicate()
		rows.sort_custom(_by_relation_value)
		var list := DccWidgets.group(sec, "Every pair")
		var claims_absent := false
		for r in rows:
			var d: Dictionary = r
			var a := int(d.get("a", 0))
			## `GUI_GAP_REGISTER.md` **RL-01**: the second id. This row names a
			## pair, so the dock is told both parties -- without it the callback
			## was `show_faction(a)` alone, which meant a row claiming a pair
			## opened one side of it and two consecutive rows sharing that side
			## were a press with no visible effect anywhere (5 of 15 rows on a
			## real six-faction world). `_build_faction_relations` draws the
			## marked pair.
			## **FH-6: routed to the Factions hub, Relations tab.** These two
			## callbacks used to call `show_faction(a, other)` on the right dock,
			## because the hub's Relations tab was a placeholder and a hub route
			## would have dropped the pair (FH-1's reversal of the design's section 4).
			## The tab now lists this faction's pairs and marks the row of the
			## second party, so `open_faction_roster(a, "relations", other)`
			## carries what RL-01 fixed: the pair, not one side of it. The dock's own
			## Relations section still marks a carried pair when something else
			## calls `show_faction(a, other)` (the context card does).
			var other := int(d.get("b", 0))
			## `civ_faction_relations`' own doc: with no claim grid the border,
			## trade and rivalry terms -- and the value/stance built from them --
			## are unknown, not zero. Only the names and the culture/religion
			## terms (not claimed-cell figures) are carried.
			if String(d.get("absent", "")) == "no_claim_grid":
				claims_absent = true
				var ab := DccWidgets.action(list, "%s ↔ %s -- standing —" % [
					String(d.get("a_name", "?")), String(d.get("b_name", "?"))],
					func(): app.open_faction_roster(a, "relations", other))
				ab.alignment = HORIZONTAL_ALIGNMENT_LEFT
				ab.tooltip_text = ("culture %+d · faith %+d · border, trade and rivalry unknown (no claim grid). "
					+ "Opens %s in the Factions window on its Relations tab, with %s marked.") % [
					int(round(30.0 * float(d.get("culture_term", 0.0)))),
					int(round(20.0 * float(d.get("religion_term", 0.0)))),
					String(d.get("a_name", "?")), String(d.get("b_name", "?"))]
				continue
			var b := DccWidgets.action(list, "%s ↔ %s -- %s (%+d)" % [
				String(d.get("a_name", "?")), String(d.get("b_name", "?")),
				String(d.get("stance", "neutral")),
				int(round(100.0 * float(d.get("value", 0.0))))],
				func(): app.open_faction_roster(a, "relations", other))
			b.alignment = HORIZONTAL_ALIGNMENT_LEFT
			b.tooltip_text = ("Border %d cells (%d%% of the widest on this map) · "
				+ "culture %+d · faith %+d · trade %+d · rivalry %d%%. "
				## RL-01: this used to read "Opens %s in the right dock" with
				## `a_name`, which was true and was the defect -- the row names
				## a pair. It names both, and FH-6 sends it to the hub.
				+ "Opens %s in the Factions window on its Relations tab, with %s marked.") % [
				int(d.get("border_cells", 0)),
				int(round(100.0 * float(d.get("border_fraction", 0.0)))),
				int(round(30.0 * float(d.get("culture_term", 0.0)))),
				int(round(20.0 * float(d.get("religion_term", 0.0)))),
				int(round(25.0 * float(d.get("trade_term", 0.0)))),
				int(round(100.0 * float(d.get("rivalry_term", 0.0)))),
				String(d.get("a_name", "?")), String(d.get("b_name", "?"))]
		if claims_absent:
			DccWidgets.note(list, FactionRosterWindow.NO_CLAIM_GRID)

	var gaps := DccWidgets.section(parent, "Not built")
	DccWidgets.note(gaps,
		"Treaties · vassalage · diplomacy actions · change over time  ·  needs a decision\n"
		+ "Three unanswered questions rather than one gap: who acts, on what clock, "
		+ "and what a treaty does to the map. "
		+ "Vassalage and alliances under v3's Politics are the "
		+ "same open question.\n"
		+ "The standing between every pair is derived and live above -- a reading "
		+ "of the world as it is, which stops short of anything anyone did.")

## A fresh generate/loaded save invalidates any in-flight playback and the
## last simulation's own readout -- same reasoning `right_dock.gd`'s
## `_rebuild()` already applies on the same two signals.
func _tl_on_world_changed() -> void:
	_tl_playing = false
	_tl_paused_by_context = false
	if _tl_play_timer != null:
		_tl_play_timer.stop()
	_tl_sim_out = ""
	_rebuild_timeline()   ## ...which also re-pushes the map's timeline marks.

## Tears down and rebuilds just this category's body -- the same "whole-
## section rebuild on every action" discipline `right_dock.gd`'s own
## `_rebuild()`/`show_sculpt_stack()` pair already establishes, scoped to
## `_tl_body` rather than the whole workspace so Settlements/Population/etc.
## above are untouched.
##
## One body since Ruling L (L236-247), in the tree's order: the years, scrub,
## playback and filters, then v3's SIMULATION -- collapse and recovery, its own
## category (`_build_simulation()`) until L241 folded it in -- as a closed
## expander, then Not built. It is still a *model*, not a record -- v3's own
## footnote: "writes one timeline entry per step: history, never the live
## editable world" -- which is why it sits closed under the years rather than
## beside them. With no world the whole body is one note (L236).
func _rebuild_timeline() -> void:
	if _tl_body != null and is_instance_valid(_tl_body):
		_clear_body(_tl_body)
		if not bridge.has_world:
			DccWidgets.note(_tl_body, "Generate a world first.")
		else:
			_build_timeline_years(_tl_body)
			_build_timeline_scrub(_tl_body)
			_build_timeline_playback(_tl_body)
			_build_timeline_filters(_tl_body)
			_build_timeline_sim(_tl_body)
			_build_politics_gaps(_tl_body)
	## Every timeline mutation in this file -- add, remove, a collapse run, a
	## world change -- ends here, and each can move the cursor or rewrite the
	## year it diffs against, so the map's per-pin marks are re-pushed with it.
	## Outside the body guard: the map needs them even with this dock closed.
	_tl_push_marks()
	## PC-3: the strip's expanded rows list the same recorded years and filters, so every Timeline mutation
	## that ends here tells it (`DccShell.timeline_records_changed`, coalesced on the strip's side).
	_tl_records_changed()

## PC-3. Tells the strip that the recorded years or a Timeline filter changed without the year moving.
## Does nothing before `setup()` gave this workspace its app.
func _tl_records_changed() -> void:
	if app != null:
		app.timeline_records_changed.emit()

## PC-3, the strip's reads of the Timeline's three filters: `"exist"` (Exist only), `"ghost"` (Ghost
## removed) and `"highlight"` (Highlight new). The flags live here, one copy, because they decide what the
## CIVIL map overlay is handed (`_tl_push_marks`); the strip shows and flips these and
## keeps none of its own. An unknown name answers false.
func tl_filter(which: String) -> bool:
	match which:
		"exist":
			return _tl_filter_exist_only
		"ghost":
			return _tl_filter_ghost
		"highlight":
			return _tl_filter_highlight
	return false

## PC-3, the strip's write of a Timeline filter (names as `tl_filter()`): exactly what the dock's toggle does
## for that flag -- re-push the map's marks -- and
## then tells the strip and the dock to redraw. An unknown name changes nothing.
func tl_set_filter(which: String, on: bool) -> void:
	match which:
		"exist":
			_tl_filter_exist_only = on
			_tl_push_marks()
		"ghost":
			_tl_filter_ghost = on
			_tl_push_marks()
		"highlight":
			_tl_filter_highlight = on
			_tl_push_marks()
		_:
			return
	_rebuild_timeline()

## PC-3, the strip's **+ Record year**: records a snapshot at `year` through the same call the dock's Add year
## makes (`bridge.civ_add_year`), then repaints the territory and rebuilds the Timeline body, which tells
## the strip. One undo step since the PC-3 leftover pass (`year_record_history.gd`: the engine keeps none
## for a recorded year, so the strip's own history removes the year with `civ_remove_year` and records it again on
## redo); the dock's own Add year still has none.
func tl_record_year(year: int) -> void:
	var was_new: bool = not Array(bridge.get_civ_timeline_years()).has(year)
	bridge.civ_add_year(year)
	_tl_refresh_territory_view()
	_rebuild_timeline()
	## PC-3 leftover: one undo step, only for a year that was not recorded (an already-recorded year is a no-op).
	if was_new and Array(bridge.get_civ_timeline_years()).has(year):
		app.year_history.note_recorded(year, "record year %d" % year)
		app._refresh_undo_ui()

## PC-3 leftover: the recorded years changed through the strip's undo or redo; repaint exactly as a record does.
func tl_records_changed() -> void:
	_tl_refresh_territory_view()
	_rebuild_timeline()

## PC-3, a recorded-year pill on the strip: moves the cursor through `_tl_goto_year` (the one writer, with
## the territory repaint and the civ-data refresh the dock's pill does) and rebuilds the Timeline body.
func tl_go_recorded(year: int) -> void:
	_tl_goto_year(year)
	_rebuild_timeline()

## `_civFormatYear` (reference line 20644), ported verbatim: negative years
## are BC.
static func _tl_format_year(year: int) -> String:
	return ("%d BC" % -year) if year < 0 else ("%d AD" % year)

## `get_civ_timeline_years()` is already ascending (`lib.rs`'s own doc
## comment) -- re-sorted defensively rather than trusted blindly, since
## nothing here is on a hot path.
func _tl_years() -> Array:
	var out: Array = Array(bridge.get_civ_timeline_years())
	out.sort()
	return out

## Nearest recorded year to `target`. Requires a non-empty `years` (reads `years[0]`); the only caller, the scrubber, is built only with years.
func _tl_nearest_year(years: Array, target: int) -> int:
	var nearest: int = years[0]
	for y in years:
		if absi(int(y) - target) < absi(nearest - target):
			nearest = int(y)
	return nearest

## Same reasoning as `_refresh_civ_data()`/`_commit_territory()` above: every
## call that moves the timeline cursor (`civGotoYear`) reloads `territory`
## engine-side but does not itself touch the rendered texture -- this is the
## direct field write that does, without `ViewportHost.refresh()`'s camera-
## reset side effect.
func _tl_refresh_territory_view() -> void:
	if app != null and app.viewport != null and app.viewport.territory_view != null:
		app.viewport.refresh_territory()

## Moves the Timeline cursor **through the one writer**, `DccShell.tl_set_year()` (PC-2, finding
## T1), with `exact` because a pill or the scrub names a recorded year, which must not be clamped
## to the strip's track. It must never call the engine directly.
##
## `_tl_own_move` tells `_tl_on_cursor_moved()` (reached by the writer's `timeline_changed`) that
## this move is ours and it should do nothing: this function repaints the territory and refreshes
## the civ data itself, as it always did, and the callers below rebuild the Timeline body
## themselves -- a listener rebuild in the middle of the Scrub slider's drag would destroy the
## slider being dragged.
func _tl_goto_year(year: int) -> void:
	_tl_own_move = true
	app.tl_set_year(year, true)
	_tl_own_move = false
	## What this function always did after its engine call, kept for our own moves (the listener
	## skips them): repaint the territory and refresh the civ data unconditionally, since a
	## caller such as the Timeline probes edits settlements and then jumps, relying on this push.
	var terr: Dictionary = bridge.get_civ_territory_year()
	_tl_last_territory_year = int(terr["year"]) if terr.has("year") else null
	_tl_refresh_territory_view()
	_refresh_civ_data()

## "Add year" button: `civ_add_year(_tl_add_year)`, then repaints territory and rebuilds the Timeline body.
func _tl_add_year_action() -> void:
	bridge.civ_add_year(_tl_add_year)
	_tl_refresh_territory_view()
	_rebuild_timeline()

## Pill ✕ handler: `civ_remove_year(year)`, then repaints territory and rebuilds the Timeline body.
func _tl_remove_year_action(year: int) -> void:
	bridge.civ_remove_year(year)
	_tl_refresh_territory_view()
	_rebuild_timeline()

# -- Years pill row + Add year (Cluster A: civAddYear/civRemoveYear/civGotoYear) --

## Builds the Timeline 'Years' section: a year SpinBox with Add year, the recorded years as pills (the current one highlighted) in a wrapping flow, the active-year note and a help note. Dispatched from the timeline rebuild alongside the scrub, playback, filters and sim builders.
func _build_timeline_years(body: Control) -> void:
	var sec := DccWidgets.section(body, "Years")
	var add_row := HBoxContainer.new()
	add_row.add_theme_constant_override("separation", 6)
	var yi := SpinBox.new()
	yi.min_value = -9999
	yi.max_value = 9999
	yi.step = 1
	yi.value = _tl_add_year
	yi.custom_minimum_size.x = 90
	yi.value_changed.connect(func(v: float): _tl_add_year = int(v))
	add_row.add_child(yi)
	DccWidgets.as_command(DccWidgets.action(add_row, "Add year", _tl_add_year_action), "add_year")
	sec.add_child(add_row)

	var years := _tl_years()
	if years.is_empty():
		DccWidgets.note(sec, "No years added yet.")
	else:
		var flow := HFlowContainer.new()
		flow.add_theme_constant_override("h_separation", 4)
		flow.add_theme_constant_override("v_separation", 4)
		var cur := bridge.get_civ_year()
		for y in years:
			flow.add_child(_tl_year_pill(int(y), int(y) == cur))
		sec.add_child(flow)
		DccWidgets.note(sec, "Active year: %s" % _tl_format_year(cur))
	DccWidgets.note(sec,
		"Each year stores a snapshot of the territory paint plus which settlements/roads " +
		"existed then. Negative years are BC. Tap a pill to jump to that era, or %s to remove it." %
			DccIcons.SYMBOLS["cross"])

## Builds one recorded-year pill: a jump button (filled accent when active) and a remove ✕; the jump calls `_tl_goto_year` then rebuilds the body.
func _tl_year_pill(year: int, active: bool) -> Control:
	var pill := HBoxContainer.new()
	pill.add_theme_constant_override("separation", 1)
	var go := Button.new()
	go.text = _tl_format_year(year)
	## Both states below (the filled accent pill when `active`, the sunken one
	## otherwise) are real "normal"/"hover" overrides -- a flat `Button` draws
	## neither, so every timeline pill read as bare text regardless of year.
	go.flat = false
	go.focus_mode = Control.FOCUS_NONE
	go.custom_minimum_size.y = 22
	go.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	go.add_theme_font_override("font", DccTheme.mono(1))
	## `accent_ink` on the filled half since the 2026-08-31 re-base -- see the
	## token's own comment in `dcc_theme.gd`; `c("bg")` was near-black on amber.
	go.add_theme_color_override("font_color",
		DccTheme.c("accent_ink") if active else DccTheme.c("text"))
	go.add_theme_color_override("font_hover_color",
		DccTheme.c("accent_ink") if active else DccTheme.c("text_bright"))
	go.add_theme_stylebox_override("normal", DccTheme.flat(DccTheme.c("accent") if active else DccTheme.c("sunken")))
	go.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("accent").lightened(0.1) if active else DccTheme.c("raised")))
	## Calls the engine's `civ_goto_year`.
	go.tooltip_text = "Jump to %s." % _tl_format_year(year)
	go.pressed.connect(func(): _tl_goto_year(year); _rebuild_timeline())
	pill.add_child(go)
	var rm := Button.new()
	rm.text = DccIcons.SYMBOLS["cross"]
	rm.flat = true
	rm.focus_mode = Control.FOCUS_NONE
	rm.custom_minimum_size = Vector2(18, 22)
	rm.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	rm.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
	rm.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	## Calls the engine's `civ_remove_year`.
	rm.tooltip_text = "Remove %s." % _tl_format_year(year)
	rm.pressed.connect(func(): _tl_remove_year_action(year))
	pill.add_child(rm)
	return pill

# -- Scrub track (Cluster C: _civWireYearSlider, v0.91 real time-scale) --------

## Builds the Timeline 'Scrub' section: a slider over the real recorded years (not a snapshot index) that snaps to the nearest recorded year on drag and rebuilds on release. Built only when two or more years are recorded, matching the reference's slider-row gate.
func _build_timeline_scrub(body: Control) -> void:
	var years := _tl_years()
	if years.size() < 2:
		return   ## Gated exactly like the reference's #explTimelineSliderRow (>1 recorded year).
	var sec := DccWidgets.section(body, "Scrub")
	var lo: int = years[0]
	var hi: int = years[years.size() - 1]
	var cur := bridge.get_civ_year()
	var caps := HBoxContainer.new()
	caps.add_child(DccTheme.mono_label(_tl_format_year(lo), "text_ghost", DccTheme.FS_TINY))
	caps.add_child(DccTheme.spacer())
	caps.add_child(DccTheme.mono_label(_tl_format_year(hi), "text_ghost", DccTheme.FS_TINY))
	sec.add_child(caps)
	DccWidgets.dock_slider(sec, "Year", float(lo), float(hi), 1.0, float(cur), "",
		func(v: float): _tl_goto_year(_tl_nearest_year(years, int(round(v)))),
		"Real time-scale -- min/max/value are the actual recorded years, not a snapshot-count " +
			"index (reference v0.91). Dragging snaps to the nearest recorded year.",
		func(): _rebuild_timeline())
	DccWidgets.note(sec, "Active year: %s" % _tl_format_year(cur))

# -- Playback transport (Cluster C: _civTlStartPlay/_civTlStopPlay, 1200ms) ----

## Builds the Timeline 'Playback' section: an Animate/Stop toggle (by `_tl_playing`) and a Step button. Built only when two or more years are recorded, the same gate as the scrub row. The 1.2 s tick lives in `_tl_ensure_timer`.
func _build_timeline_playback(body: Control) -> void:
	var years := _tl_years()
	if years.size() < 2:
		return   ## Same gate as the scrub row -- reference shares one markup section for both.
	var sec := DccWidgets.section(body, "Playback")
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	var label_text := ("%s Stop" % DccIcons.SYMBOLS["pause"]) if _tl_playing else ("%s Animate" % DccIcons.SYMBOLS["play"])
	DccWidgets.action(row, label_text, func(): _tl_stop_play() if _tl_playing else _tl_start_play())
	DccWidgets.action(row, "Step", _tl_step)
	sec.add_child(row)

## Creates the playback Timer on first use (1.2 s, the reference's 1200 ms interval) and parents it here.
func _tl_ensure_timer() -> void:
	if _tl_play_timer == null:
		_tl_play_timer = Timer.new()
		_tl_play_timer.wait_time = 1.2   ## Reference's own 1200ms interval, verbatim.
		_tl_play_timer.one_shot = false
		_tl_play_timer.timeout.connect(_tl_on_play_tick)
		add_child(_tl_play_timer)

## Play: needs two or more recorded years, otherwise does nothing; starts the timer and rebuilds the body.
func _tl_start_play() -> void:
	var years := _tl_years()
	if years.size() < 2:
		return
	_tl_ensure_timer()
	_tl_playing = true
	_tl_play_timer.start()
	_rebuild_timeline()

## Stop: clears playing and context-pause flags, stops the timer and rebuilds the body. Safe when no timer exists.
func _tl_stop_play() -> void:
	_tl_playing = false
	_tl_paused_by_context = false
	if _tl_play_timer != null:
		_tl_play_timer.stop()
	_rebuild_timeline()

## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §9.4): "If the timeline is playing,
## an open card or ring holds the tick and resumes on close" -- called from
## `app.gd::pause_for_context_surface()`'s fan-out, once, the moment the
## FIRST context surface of a group opens. `Timer.paused` (not `stop()`,
## which is `_tl_stop_play()`'s own call and resets `time_left`) holds the
## timer exactly where it was, so the resume lands on the same point in the
## 1200 ms interval it was holding at, not a fresh one. A no-op when nothing
## is playing (the guard the row itself asks for: "whatever the scope says
## should pause... pauses while the card is open" -- there is nothing to
## pause if `_tl_playing` is false).
func pause_playback_for_context() -> void:
	if _tl_playing and _tl_play_timer != null and not _tl_play_timer.paused:
		_tl_play_timer.paused = true
		_tl_paused_by_context = true

## The matching resume, from `app.gd::resume_from_context_surface()`'s fan-out
## once the LAST context surface closes. Only un-pauses a timer THIS function
## paused (`_tl_paused_by_context`) -- Stop/the world-changed reset
## (`_tl_on_world_changed()`) already clear `_tl_playing` and stop the timer
## outright while a surface was open, and this must not un-stop it.
func resume_playback_for_context() -> void:
	if _tl_paused_by_context and _tl_play_timer != null:
		_tl_play_timer.paused = false
	_tl_paused_by_context = false

## Playback tick: advances the cursor to the next recorded year, stopping on the last (or with fewer than two years). Starts from the first year when the cursor is off the list.
##
## **Skipped while `generating`** (mid-generation sweep, 2026-10-12): this 1.2 s timer keeps firing
## under the busy overlay, which blocks input only, and every line below reads or writes the engine
## (`get_civ_timeline_years`, `get_civ_year`, `civ_goto_year`) while the worker thread holds it, the
## `bind() failed` panic. Nothing is lost: a run that lands stops playback (`_tl_on_world_changed`,
## on `generation_finished(true)`), and after a failed one the next tick carries on from here.
func _tl_on_play_tick() -> void:
	if bridge != null and bridge.generating:
		return
	var years := _tl_years()
	if years.size() < 2:
		_tl_stop_play()
		return
	var cur := bridge.get_civ_year()
	var idx := years.find(cur)
	var next: int = (idx + 1) if idx >= 0 else 0
	if next >= years.size():
		_tl_stop_play()
		return
	_tl_goto_year(int(years[next]))
	if next == years.size() - 1:
		_tl_stop_play()
	else:
		_rebuild_timeline()

## Step button: moves the cursor to the next recorded year; no-op at the last year or with fewer than two years.
func _tl_step() -> void:
	var years := _tl_years()
	if years.size() < 2:
		return
	var cur := bridge.get_civ_year()
	var idx := years.find(cur)
	var next: int = (idx + 1) if idx >= 0 else 0
	if next >= years.size():
		return
	_tl_goto_year(int(years[next]))
	_rebuild_timeline()

# -- Filters (Cluster C: explTlExistOnly/Ghost/Highlight, _civYearDiff) --------

## Builds the Timeline 'Filters' section: Exist only, Ghost removed and Highlight new (each re-pushes the map marks). The state lives in the `_tl_filter_*` flags; hand-drawn ways are never recorded by the timeline, so Exist only never hides them.
func _build_timeline_filters(body: Control) -> void:
	var sec := DccWidgets.section(body, "Filters")
	## Reads the engine's `civ_year_diff().present` set.
	## Settlements and generated ways (`_tl_push_marks`); hand-drawn ways are
	## never recorded by the timeline, so they always stay -- the tooltip says so.
	DccWidgets.toggle(sec, "Exist only", _tl_filter_exist_only,
		func(v: bool): _tl_filter_exist_only = v; _tl_push_marks(); _tl_records_changed(),
		"Hide settlements and ways not present in the selected year. " +
			"Hand-drawn ways are not recorded by the timeline and always show.")
	## Enabled since CV-03 closed (was drawn disabled 2026-09-24 because nothing
	## read it). Each flips its flag and re-pushes the map's marks
	## (`_tl_push_marks`); the overlay draws a faded grey pin at every settlement,
	## and a faded dashed line along every way, the previous recorded year held
	## and this one does not, read from that year's snapshot by
	## `civ_year_diff_removed()` / `civ_year_diff_removed_ways()` (reference
	## v2.11 lines 16022-16033 and 16271-16284).
	DccWidgets.toggle(sec, "Ghost removed", _tl_filter_ghost,
		func(v: bool): _tl_filter_ghost = v; _tl_push_marks(); _tl_records_changed(),
		"Fade in the settlements and ways removed since the previous recorded year, " +
			"where they last stood.")
	## `civ_year_diff().added`: a ring on the live pin, and a stroke under the
	## live way, that carries the tid (reference v2.11 lines 15989, 16266).
	DccWidgets.toggle(sec, "Highlight new", _tl_filter_highlight,
		func(v: bool): _tl_filter_highlight = v; _tl_push_marks(); _tl_records_changed(),
		"Ring the settlements, and underline the ways, new since the previous recorded year.")
	var years := _tl_years()
	if not years.is_empty():
		var diff: Dictionary = bridge.civ_year_diff(bridge.get_civ_year())
		var present: int = (diff.get("present", PackedInt64Array()) as PackedInt64Array).size()
		var removed: int = (diff.get("removed", PackedInt64Array()) as PackedInt64Array).size()
		var added: int = (diff.get("added", PackedInt64Array()) as PackedInt64Array).size()
		## The counts are `civ_year_diff()`'s, which mixes settlement and way
		## tids -- so the note says "objects", not "settlements".
		DccWidgets.note(sec,
			"%d present, %d removed, %d added objects (settlements and ways) vs. the previous recorded year." %
				[present, removed, added])
	else:
		## The toggles stay live with no recorded years (a later Add year makes
		## them act at once), but there is nothing to diff yet -- say so.
		DccWidgets.note(sec, "Record at least two years for Ghost removed and Highlight new to mark anything.")

## v3 POLITICS' second row -- *"Vassalage · alliances · rivalries"* -- rests on
## the same open question as RELATIONSHIPS above, so it says so here and points
## at the one category that owns the finding rather than repeating it.
##
## **Corrected 2026-09-03.** The note below used to give the reason as
## *"cartalith-civ has no such relation to record at any year"*. That is false:
## `cartalith-civ/src/relations.rs` exists precisely to build that edge
## (`FactionRelation`, `civ_faction_relations`, bound at
## `civ_military_bridge.rs`), and `_build_relationships()` 330 lines above in
## this same file already draws it pair by pair. The conclusion survived the
## correction and the reason did not -- what no recorded year carries is a
## *snapshot* of a relation, because the relation is derived on every open and
## stored nowhere.
func _build_politics_gaps(body: Control) -> void:
	var sec := DccWidgets.section(body, "Not built")
	DccWidgets.note(sec,
		"Vassalage, alliances and rivalries over time. "
		+ "The standing between two factions is derived and live -- "
		+ "the relations code builds exactly that edge, and "
		+ "Relationships above draws it for every pair. What no recorded year "
		+ "carries is a snapshot of it: the year record keeps which settlements "
		+ "exist and who holds which cell, while a relation is recomputed from the "
		+ "world as it stands, stored nowhere, with no transition over time to "
		+ "record. The whole finding is under Relationships above.")


# -- Collapse / recovery simulator form (Cluster B/impure wiring) -------------

## Builds the collapsed 'Simulate collapse / recovery' expander: the mode choice, the mode's own parameters (character and severity for collapse, regrowth rate for recovery), start year, end year and step, a Simulate button that calls `_tl_run_simulation(false)` and the last run's output note. Parameters are stored in the `_tl_sim_*` members as the controls change; nothing runs until Simulate is pressed.
func _build_timeline_sim(body: Control) -> void:
	var grp := category_expander(body, "Simulate collapse / recovery", false)
	DccWidgets.choice(grp, "Mode", ["Collapse (decline + migration)", "Recovery (regrowth)"],
		0 if _tl_sim_mode == "collapse" else 1,
		func(i: int): _tl_sim_mode = ("collapse" if i == 0 else "recovery"); _rebuild_timeline())
	if _tl_sim_mode == "collapse":
		var chars := ["mixed", "trade", "disease", "conflict"]
		DccWidgets.choice(grp, "Character",
			["Mixed (default)", "Trade -- hubs fall hardest", "Disease -- dense/connected fall first",
				"Conflict -- undefended fall first"],
			maxi(0, chars.find(_tl_sim_character)),
			func(i: int): _tl_sim_character = chars[i])
		DccWidgets.dock_slider(grp, "Severity", 0.0, 100.0, 1.0, _tl_sim_severity * 100.0, "%",
			func(v: float): _tl_sim_severity = v / 100.0)
	else:
		DccWidgets.dock_slider(grp, "Regrowth rate", 0.1, 3.0, 0.1, _tl_sim_rate * 100.0, "%/yr",
			func(v: float): _tl_sim_rate = v / 100.0)
	var span: Array = app.tl_sim_span()
	DccWidgets.number(grp, "Start year", -9999.0, 9999.0, 1.0, float(span[0]),
		func(v: float): app.tl_override_set(int(v), app.tl_override().get("end")))
	DccWidgets.number(grp, "End year", -9999.0, 9999999.0, 1.0, float(span[1]),
		func(v: float): app.tl_override_set(app.tl_override().get("start"), int(v)))
	DccWidgets.number(grp, "Step years", 1.0, 1000000.0, 1.0, float(_tl_sim_step_years),
		func(v: float): _tl_sim_step_years = int(v))
	DccWidgets.as_command(DccWidgets.action(grp, "Simulate", func(): _tl_run_simulation(false), true),
		"simulate", "Simulate (collapse / recovery)")
	DccWidgets.note(grp,
		"Runs a year-by-year simulation from the CURRENT settlements and writes one " +
		"timeline entry per step. Collapse: each settlement's stress (trade/density/ " +
		"undefended exposure, weighted by Character) drives mortality and gravity-model " +
		"out-migration each step; a nucleus below its tier's floor demotes or is " +
		"abandoned. Recovery: logistic regrowth toward each settlement's catchment " +
		"ceiling. See docs/research/collapse-timeline-dynamics.md.")
	if _tl_sim_out != "":
		DccWidgets.note(grp, _tl_sim_out)

## Runs `civ_run_collapse_simulation` with the form's values. A `needs_confirm` result opens the overwrite confirmation instead; an error or
## the formatted result goes to `_tl_sim_out`. Overwrites timeline years only when `confirm_overwrite` is true.
func _tl_run_simulation(confirm_overwrite: bool) -> void:
	var request := {
		"mode": _tl_sim_mode,
		"character": _tl_sim_character,
		"severity": _tl_sim_severity,
		"rate": _tl_sim_rate,
		"start_year": int(app.tl_sim_span()[0]),
		"end_year": int(app.tl_sim_span()[1]),
		"step_years": _tl_sim_step_years,
		"confirm_overwrite": confirm_overwrite,
	}
	var result: Dictionary = bridge.civ_run_collapse_simulation(request)
	if not bool(result.get("ok", false)):
		if bool(result.get("needs_confirm", false)):
			_tl_show_confirm(result)
			return
		_tl_sim_out = String(result.get("error", "Simulation failed."))
		_rebuild_timeline()
		return
	_tl_sim_out = _tl_format_sim_result(result)
	_tl_refresh_territory_view()
	if int(result.get("hamlets", 0)) > 0:
		_after_civ_layer_replaced()  # finding F27: junction hamlets joined the live list, repaint pins and staleness
	_rebuild_timeline()

## `_civRunCollapseSimulation`'s own blocking `confirm()` (reference line
## 24911), reimplemented as a real Yes/No dialog -- this shell's own
## precedent is `AcceptDialog` built by hand and `add_child`ed onto `app`
## (`app.gd`'s `open_storage_locations`/`open_credits`, `cartography_
## workspace.gd`'s `_prompt_label_name`), none of which needed a Cancel path.
## `ConfirmationDialog` (a built-in `AcceptDialog` subclass adding exactly
## that Cancel/close-as-No button) is the closest match to that convention
## for a real two-way choice.
func _tl_show_confirm(result: Dictionary) -> void:
	var years: PackedInt64Array = result.get("clobber_years", PackedInt64Array())
	var parts: Array[String] = []
	for y in years:
		parts.append(_tl_format_year(int(y)))
	## `DccWidgets.confirm()` -- see `_confirm_destructive` above. This one does
	## not route through that helper because it predates it and because its
	## confirm arm passes an argument (`_tl_run_simulation(true)`), which the
	## helper's `skip_when_empty` shape does not carry.
	DccWidgets.confirm(app, "Overwrite recorded years?",
		"Simulation will overwrite %d existing timeline year%s (%s).\n\nContinue?" % [
			years.size(), "" if years.size() == 1 else "s", ", ".join(parts)],
		"Overwrite", func(): _tl_run_simulation(true))

## Reference's own `civSimOut` innerHTML (lines 24940-24949), ported field-
## for-field -- `fmt()`'s k/M abbreviation is skipped (this port's numbers
## are small enough in practice, and DccTheme has no established large-number
## abbreviation convention elsewhere to match).
func _tl_format_sim_result(r: Dictionary) -> String:
	var steps := int(r.get("steps", 0))
	var end_year := int(r.get("end_year", 0))
	var final_n := int(r.get("final_settlements", 0))
	var head := "Simulated %d step%s (%d yr each), %s -> %s. %d settlements remain." % [
		steps, "" if steps == 1 else "s", _tl_sim_step_years,
		_tl_format_year(int(app.tl_sim_span()[0])), _tl_format_year(end_year), final_n]
	if _tl_sim_mode == "recovery":
		return head
	var died := int(r.get("died", 0))
	var migrated := int(r.get("migrated", 0))
	var unplaced := int(r.get("unplaced", 0))
	var failed := int(r.get("failed", 0))
	return "%s %d died, %d migrated (%d lost in transit/diaspora), %d settlement%s failed/abandoned." % [
		head, died, migrated, unplaced, failed, "" if failed == 1 else "s"]
