extends Control
class_name JourneyPlannerView

## The one route name (Ruling FO item 2): "Route N" from 1, a typed name wins.
const RouteName := preload("res://shell/route_name.gd")
## Named steps for the device lag log (`lag_log.gd`), used by `_recompute_visibility()`.
const LagLog := preload("res://shell/lag_log.gd")
## The touch forms' crosshair for dropping waypoints (`journey_crosshair.gd`; no `class_name`, so no import pass).
const CROSSHAIR := preload("res://shell/journey_crosshair.gd")

## The Journey Planner as an in-shell tool takeover -- `JOURNEY_PLANNER_SPEC.md`'s
## direction 1a (distance spine), replacing the old `journey_planner_window.gd`
## (`extends AcceptDialog`, deleted this pass).
##
## **Architecture decision (2026-08-19).** `DCC_SHELL_SPEC.md` §4.5.4's own
## addition reads: arming the JOURNEY tool "swaps the whole INFRA viewport
## region (map, both docks, tool options bar)... rather than drawing an
## overlay on the map like Way/Route do." This file is that swap, built the
## same way `app.gd`'s `_on_workspace_changed` already swaps chrome per
## domain -- one `Control` per swapped region, built once and hidden, shown
## by listening to signals that already exist (`app.tool_armed`,
## `app.workspace_changed`) rather than inventing a second dispatch
## mechanism:
##
## **Domain merge (2026-08-20).** INFRA (and the Way/Route/Journey tools with
## it) merged into CIVIL -- `dcc_shell.gd`'s `DOMAINS` doc comment. Journey
## still swaps the *whole* domain region it lives under, which is now
## `"civilization"`, not `"infrastructure"`; every reference to that domain
## id below was updated to match, and the swap now hides all of CIVIL's own
## content (Settlement/Territory/Roads/Rivers/... alike), not just the
## INFRA slice of it -- correct under the merge, since Journey's own contract
## was always "the whole domain region", never "just the INFRA half of it".
##
## - `_left_panel` is appended to `app.left_dock_body` alongside every
##   domain's `register_workspace()` panel, but is never registered as one --
##   it is shown/hidden by this file directly, and `CivilizationWorkspace`'s
##   own panel (which now also contains the nested `InfrastructureWorkspace`)
##   is hidden the same way while Journey is active (reached via
##   `app._workspace_panels["civilization"]`; a leading-underscore, same-
##   layer read, not a public API this file invented).
## - `_center_panel` is appended to `app.viewport_content` next to
##   `app.viewport` (the map surface) and swaps places with it -- `app.viewport
##   .visible = false` while this is showing, restored on disarm. **Desktop and
##   tablet only.** On phone the map stays live underneath instead (`_show()`'s
##   own comment has the reasoning): `DCC_SHELL_SPEC.md` §13 requires the map
##   to draw edge-to-edge behind every inset, and `_center_panel` already
##   covers it opaquely row by row, so nothing is lost by leaving the Node on.
## - The right dock is NOT taken over directly. `right_dock.gd` already owns
##   `right_dock_body` end to end and rebuilds it on every selection change
##   (`RightDock`'s own doc: "contents follow the selection, not the
##   workspace"); fighting that ownership would mean two files clearing the
##   same container. This registers an **appended section** with `RightDock`
##   instead -- `TOOL_JOURNEY`, one of its seven `TOOL_*` ids -- which
##   delegates the content-building back to `build_results()` below.
##   `right_dock.gd` carries ~20 lines for this; nothing here reaches into its
##   container directly.
##
##   **It was a replacing `CTX_JOURNEY` context until 2026-09-04**, alongside a
##   `CTX_SCULPT` this text used to name as its precedent (that one was
##   converted a day earlier). The owner's dock ruling -- *"selection wins; the
##   tool appends a section"* -- now covers rule 8 too, so arming Journey no
##   longer takes a selected settlement off the dock. The half of that defect
##   which lived in **this** file was `build_results()` clearing
##   `right_dock_body` itself; see its own comment.
## - The tool options bar follows the exact pattern every other tool already
##   uses (`app.set_tool_options`, `_tool_options_way`/`_tool_options_route`
##   in `infrastructure_workspace.gd`) -- `_tool_options_journey()` below is a
##   sibling of those, not a new mechanism.
##
## Visibility is computed, not stored as a single flag: `_active` is true
## exactly when `app.armed_tool == "journey"` AND `app.active_domain() ==
## "civilization"` (was `"infrastructure"` before the 2026-08-20 domain
## merge), recomputed on both `tool_armed` and `workspace_changed`
## so switching domains away and back while Journey stays armed (the "one
## tool armed at a time, globally" rule every other tool already lives under)
## restores the swap correctly instead of leaving stale chrome.
##
## ## What is real vs. disclosed placeholder
##
## Every number in the route map, route totals, terrain profile, stops strip,
## stage inspector, stage matrix and results panel traces to a real
## `bridge.route_get()` / `bridge.jp_compute()` call -- there is no invented
## data anywhere in this file. Specific, named simplifications against the
## mockup's own example content:
##
## - **Journeys list**: real as of 2026-08-23 (JP-06/JP-08) — "save journey"
##   names the selected route *plus* the whole party form and adds it to the
##   list, which reloads it in one click, for the duration of this session.
##   **A real, engine-owned `Journey` entity as of `STORY_PLANNING_SCOPE.md`
##   SP-1**: `entities/journeys.json` (the §9.6 slot `SAVEFILE_COMPAT.md`
##   reserved) moved from this file's own caller-built document to
##   `cartalith_civ::travel_library::Journey` / `InfraTools::journeys`
##   (`ENGINE_OWNED_SLOTS`), because the old shape here was never actually
##   the §9.6 one — a route **array index** (renumbers on delete, meaningless
##   across a regenerate) and a raw party-form snapshot, not an `id`-bearing
##   entity naming a `PartyPreset`. `_save_journey()` below now ALSO registers
##   a real `Journey` — a captured `PartyPreset` plus the committed route's
##   own geometry, snapshotted — through `journey_save()`, and `_delete_journey()`
##   mirrors a delete through `journey_delete()`. **What moved afterwards
##   (Ruling AR)**: the richer per-journey working state a session edits
##   (`plan`, `stage_overrides`/`layovers`/`animal_entries`/`trim`, and the two
##   auto flags) is now saved WITH the journey through `journey_set_plan()` and
##   restored by `_restore_from_engine()`; this file's own `_journeys` stays the
##   live working copy, and `journeys_document()` below is still a stub (the
##   slot is the engine's to write). A journey saved before the ruling has no
##   plan and restores from its party preset as it always did. See
##   "Journeys, on disk (F10)" at the foot of this file for the restore half.
## - **Carriage auto/manual**: real as of 2026-08-23 (JP-01).
##   `jpAutoPickTransport` was already ported (`cartalith_civ::
##   jp_auto_pick_transport`); what was missing was the call. Auto now sends
##   `jp_compute`'s own `auto_carriage` key, the picker mutates the plan
##   before it is computed (the reference's `_jpRunAuto`, line 19614, one
##   call site per refresh), and `_sync_auto_carriage()` writes the picked
##   counts back into the form — its `_jpSyncAssetInputs` (line 19632),
##   including the `promoted` -> structural-rebuild rule.
## - **Party set-ups**: real as of 2026-08-20 (JP-02). Not the reference's
##   JS-only `JP_PRESETS` (~line 17595) — the Travel Library's own stored
##   rows, stock and captured alike (`tl_list`/`tl_get("preset")`,
##   `tl_capture_preset_from_plan`), which is the strictly larger thing.
##   Applying one fills the party form; "capture party…" writes the current
##   form back as a new row (`TRAVEL_LIBRARY_SPEC.md` §3.4).
## - **Travel Library definitions in the party form**: real as of
##   2026-08-20 (TL-01) for animals — see the "Travel Library wiring"
##   section below for exactly what is offerable and what is not, and why.
## - **Re-route for <mode>…**: real as of 2026-08-23 (JP-03).
##   `_jpRerouteForMode` (reference line 20391) ported into `cartalith-civ`
##   and bound as `jp_reroute`; it re-paths the committed route's two
##   endpoints under the domain the journey's transport implies and rewrites
##   the route in place. An unreachable answer is refused with the
##   reference's own message rather than drawn as the straight-line fallback
##   `route_commit` tolerates.
## - **Cost group**: real as of 2026-08-23 (JP-04). The model
##   (`jp_journey_cost`) had been ported and golden-tested since milestone 3
##   and was called by nothing; `jp_plan_cost` is the reference's own call
##   site (line 19854) and `jp_compute` now returns its `cost` dict. Priced
##   in **day-wages**, never a currency — that is the model's own unit, not
##   a simplification here.
## - **Calculation trace**: real as of 2026-08-23 (JP-05), built as
##   `GUI_GAP_REGISTER.md` §7.12 proposed — an inline group over the
##   selected stage rather than the spec's `⧉` window, one row per
##   multiplicative term. The reference's `formula`
##   *string* still does not cross the boundary; what crosses is the
##   structured `trace` (`JpTerm`), whose product is asserted engine-side to
##   equal the leg's own `daily_km`. Since 2026-09-06 it is a four-column
##   table -- step, the panel that term's input is read off, the factor, and
##   what the LEG'S OWN DURATION becomes once the term is applied -- ending in
##   a reconciliation row against the `days` the stage matrix already reports.
##   See `_build_trace_group()` for what that row measures to, and why it is
##   drawn rather than assumed.
## - **Elevation-profile sparkline**: unlike the old dialog (which reported
##   `plan.profile`'s presence and stopped), this pass DOES draw it --
##   `_ProfileView` plots the real 0-1 normalised samples. It was only
##   time-boxed out before; rebuilding this view was the right time to close
##   it for real.
## - **⇧-drag spine trim**: real as of 2026-08-23 (JP-07). `jp_compute` gained
##   a `trim` request key (two fractions of the route's arc length) which
##   cuts the polyline through `cartalith_civ::jp_trim_points` *before*
##   anything reads it — so every stage index, stop key and per-stage
##   override that comes back belongs to the trimmed route, and a trim is
##   indistinguishable from having drawn the shorter route by hand. ⇧ click
##   without dragging clears it. Click-to-select and ⌥-click-to-isolate are
##   unchanged.
## - **Stage inspector disabled-with-reason**: implemented for the two cases
##   `JOURNEY_PLANNER_SPEC.md` §6 names explicitly (vessel on a land stage,
##   mount when the effective transport isn't Mounted Rider). The other
##   fields are always editable (blank/auto is always a legal value even when
##   it will not matter for this stage's category) rather than an exhaustive,
##   unexposed per-field validity matrix.
## - **Stops strip x-position**: real -- each stop's fractional position is
##   the nearest route-point's cumulative chord length divided by the route's
##   total chord length, which is exactly proportional to km on this port's
##   flat-projection map (`map_width_km` is uniform across the grid).
## - **Wildlife forage modifier**: real as of 2026-08-26 (F12).
##   `jp_compute` used to pass `&|_, _| 1.0` as the forage modifier over a
##   comment calling that *"the reference's own answer on a world whose
##   wildlife layer was never built"* -- a description of the port as of
##   Journey Planner milestone 4, stale ever since `cartalith_civ::wildlife`
##   landed (`PARITY_AUDIT.md` §23 F12). Foraging now reads this world's own
##   ecoregion species richness at each stage midpoint, exactly as the
##   reference's `_jpWildlifeForageMod(mx,my)` does, bounded to [0.5, 1.8]
##   against the world's own mean. **It only moves anything when Foraging is
##   not "None"** -- `jp_foraging` returns before it reads the modifier in
##   that mode, which is the default. The cost that made this a cache
##   problem rather than a one-liner, and the fingerprint that keeps it from
##   going stale, are documented on `sample_bridge::WildlifeCache`.
## - **Fodder ceiling under "Supplies carried"**: real as of 2026-08-26
##   (JP-16, `PARITY_AUDIT.md` §23 F13). This line used to restate the
##   current supply setting from the last compute's own `capacity.fodder`;
##   it now states the **ceiling**, from `jp_pack_range`, before the user
##   configures past it -- which is the whole content of the reference's
##   v1.49 fix. See `_refresh_pack_range_note()` for what it replaced.
## - **Campaign-duration advisory**: real as of 2026-08-26 (JP-17).
##   `jp_risk` rides on `jp_compute`'s `plan.risk`, the reference's own field
##   on `_jpPlan`'s return, and is drawn where the reference draws it --
##   after the cost group, before the stage table.
## - **Vessel matrix**: real as of 2026-08-26 (JP-17). `jp_vessel_matrix`
##   in both of the reference's own two views (route-scored and general
##   reference). One disclosed divergence, in `jp_vessel_matrix`'s own
##   `#[func]` doc comment: the water **column order** is `(cat, terrain)`
##   alphabetical rather than the reference's physical order, because that
##   order lives in two private `const`s inside `cartalith-civ` and copying
##   them here would be a second table.
## - **`jp_auto_stage_picks` still runs at a flat forage modifier of 1.0**,
##   disclosed at its call site in `lib.rs`: it takes one scalar for the
##   whole journey rather than the per-stage closure `jp_plan_full` takes,
##   so there is no honest per-stage value to give it. It only *ranks*
##   candidate per-stage packages; whatever it picks is recomputed under the
##   real per-stage modifier before anything is reported.

## ## PC-8: on the desktop, a window instead of the swap
##
## Ruling DY, PQ4 (`PC_SHELL_PROPOSAL.md` §3.7, milestone PC-8), one change with PW-4
## (`POPOUT_WINDOWS_SCOPE.md`). Where `DccApp.planner_in_window()` is true (the desktop form only),
## `setup()` builds `planner_window.gd` and parents this view's panels into it instead of into the left
## dock and the map's place: `_left_panel` into its left column, `_center_panel` into its centre, the
## results `build_results()` draws into its right column (the right dock's appended Journey section is
## not used), the day band into its own row (the main window's `timeline_row` is never borrowed), and the
## tool-options row into its toolbar (Ruling DZ). Everything this file computes and draws is unchanged;
## only where it is parented moved, so the plan a route gives is the same request and the same answer.
##
## In that form the planner no longer arms a tool or takes a domain: it is open exactly while its window
## is visible (`_active`), so the map keeps whatever tool and domain the user had, and a click on a
## settlement selects it. The selection feeds the stop buttons (`_rebuild_stops_row()`): Start here, Add
## as stop and End here, each one step of Edit ▸ Undo (`stops_undo()`, `_stops_hist`). Where
## `planner_in_window()` is false (the tablet and the phone) every line below runs exactly as it did
## before PC-8: the window is never built and `_window` stays null.

## `planner_window.gd`, preloaded: it declares no `class_name` (see its header).
const PLANNER_WINDOW := preload("res://shell/planner_window.gd")

## The planner's window on the desktop (PC-8), or null where the planner keeps the shipped swap (the tablet
## and the phone). Null is the swap form, and every branch below tests it, never the form factor again.
var _window: AcceptDialog = null

## PC-8 (§3.7, flow F2): the stops picked from the selection and not yet made a route, oldest first, each
## `{name: String, x: int, y: int, index: int}` (a settlement's cell and its index in
## `bridge.settlements()`). Start here replaces it, Add as stop appends, End here commits it with the
## last stop as a route the planner opens on, and empties it.
var _stops_draft: Array = []
## PC-8's undo history for the three stop buttons, oldest first: one entry per press, `{label: String,
## before: Array, after: Array, route: int, prev_route: int, end: Dictionary, sig: String}`. `route` is
## the index End here committed (-1 for Start and Add), `prev_route` the route the planner showed before
## it, `end` the stop End here added, `sig` the other histories' depth when the step was taken (see
## `_history_sig()`). Entries at and above `_stops_cursor` are the redo tail.
var _stops_hist: Array = []
## How many entries of `_stops_hist` are applied; `stops_undo()` lowers it, `stops_redo()` raises it.
var _stops_cursor := 0
## The other histories' depth (`_history_sig()`) right after the last undo of one of these steps; the
## redo half of the recency rule (`stops_wants_redo()`). Empty when no step was undone.
var _stops_redo_sig := ""
## Most entries `_stops_hist` keeps; the oldest is dropped past it. A labelled judgement: the look
## history keeps 64 (`look_history.gd::MAX_ENTRIES`), and a stop press is far smaller.
const STOPS_HISTORY_MAX := 64

## The shell (`DccApp`) bound in `setup()`; every dock, viewport and status-bar call in this file
## goes through it.
var app: DccApp
## The `EngineBridge` bound in `setup()`; every `jp_*` planner call and the route and journey
## stores are reached through it.
var bridge: EngineBridge

# -- Plan / route state --------------------------------------------------------

## Result of `setup()`'s `has_method` probe for the planner bindings; when false both panels show a
## one-line "rebuild" note and nothing computes (see `setup()`).
var _bound := false
## `bridge.jp_options()`, fetched once in `_build_left_panel`; the route-condition table and the
## form's choice lists are read from it.
var _options: Dictionary = {}
## `bridge.jp_default_plan()`, fetched in `_build_left_panel`; `_rebuild_party_form` uses it as the
## seed when no route is selected.
var _default_plan: Dictionary = {}
## The party form's current values, field key -> value; the form's number rows read and write it,
## and `_load_journey` replaces it with a copy of a saved journey's plan.
var _plan_values: Dictionary = {}
## Index of the selected committed route, or -1 for none; set by `open_with_route`,
## `_refresh_route_choice` and `_load_journey`.
var _route_index := -1
## The last `jp_compute` result Dictionary, assigned in `_compute` (emptied when nothing can
## compute); readers check its `ok` flag before using `plan`.
var _last_result: Dictionary = {}
var _stage_overrides: Dictionary = {}   ## int stage idx -> Dictionary (JpStageOverride field pairs)
## Ruling EA item 10: the notice `_load_journey()` leaves when a saved journey's manual overrides no longer sit on the
## legs they were set on and were dropped (`""` = nothing was dropped). Shown under the Journeys list beside the
## journey it names, until another journey is loaded, this one is forgotten, or a world change clears the list.
var _override_notice: String = ""
var _layovers: Dictionary = {}          ## stop key (String) -> int days
## Ruling BS: the resupply stops the user accepted -- each the very
## `plan.resupply_suggestions` Dictionary it was offered as, sent back to
## `jp_compute` as `resupply_accepted`. Reset with the layovers, since both
## name places on one particular route.
var _resupply_accepted: Array = []
## Ruling BS: suggestion keys the user declined (key -> true). Declining only
## hides the Accept prompt: the engine still counts the stop as needed, so the
## verdict keeps saying so until it is accepted or the plan changes.
var _resupply_declined: Dictionary = {}
## Ruling EU item 3: the river stretches the user accepted, each the very
## `river_offers` entry it was offered as (`{key, cells, entry, exit, vessel,
## hulls, ...}`), sent back to `jp_compute` as `river_legs` (the engine reads
## `cells`, `entry`, `exit` and `vessel`, and ignores the rest). Saved with the
## journey's plan (`journey_set_plan`); reset with the layovers, since a leg
## names points of one particular route.
var _river_legs: Array = []
## Ruling EU item 3: offer keys the user declined this session (key -> true).
## Sent to `jp_compute` as `river_declined`, so the engine sets a declined stretch
## aside before it applies `river_stretch::MAX_MEASURED` and the next candidate is
## measured on the compute that follows the decline (2026-11-13: a decline used to
## stay here and only hide the row, so it kept its slot). Whether a decline is
## saved with the journey is owner question Q8, so it is not yet.
var _river_declined: Dictionary = {}
## Ruling EU item 3: the hull chosen in an offer's menu before it is accepted
## (offer key -> hull name); absent means the recommended one.
var _river_pick: Dictionary = {}
## Index of the stage selected on the profile spine; set by `_on_stage_clicked`, reset to 0 when
## the route or journey changes and clamped to the stage count in `_apply_result`.
var _selected_stage := 0
var _isolated_stage := -1               ## -1 = no isolation
var _carriage_auto := true              ## Sent as `jp_compute`'s own `auto_carriage` (JP-01).
## Sent as `jp_compute`'s `auto_stage` (`DECISIONS.md` §7j). Off by default:
## it rewrites per-stage overrides, and a planner that silently re-tacks the
## train the first time a route is opened would be doing it behind the user.
var _stage_auto := false

## JP-07. The ⇧-drag spine trim, as two fractions of the route's arc length.
## `Vector2(0, 1)` is the whole route and is not sent at all, so an untrimmed
## journey's request is byte-identical to what it was before this existed.
var _trim := Vector2(0.0, 1.0)

## JP-06 / JP-08. The journeys list: a route index plus the whole party form,
## named. The named journey itself is SP-1's engine `Journey`, persisted in
## `entities/journeys.json`; on project open `_restore_from_engine()` rebuilds
## this list from it (2026-09-24). Ruling AR: the whole plan persists with the
## journey (`journey_set_plan`), so a restored entry comes back as it was
## saved; only a journey saved before the ruling (no stored plan) restores
## from its party preset with per-stage edits at their defaults, and says so.
## `route` is an index into the routes saved beside it, which is why
## `setup()` clears this list on a world change.
## Entries: `{name: String, route: int, plan: Dictionary, stage_overrides:
## Dictionary, layovers: Dictionary, animal_entries: Dictionary, trim: Vector2,
## carriage_auto: bool, stage_auto: bool}` (the two flags are absent on an
## entry restored from a pre-AR journey, and `_load_journey` then leaves the
## session's current flags alone).
var _journeys: Array = []
## Index into `_journeys` of the journey last saved (`_commit_saved_journey`) or loaded
## (`_load_journey`), -1 for none; `_delete_journey` keeps it pointing at the same entry. Read only
## to mark the open list with a dot.
var _active_journey := -1

## The `EngineBridge.last_documents` dictionary the last restore read -- held
## for `is_same()` identity only, and never indexed. `world_loaded` re-announces
## the *same* documents on every in-place field op, and re-restoring them threw
## away every journey planned since the file was opened; see
## `restore_journeys_document()` for the whole reasoning.
var _restored_documents: Dictionary = {}

## TL-01: which Travel Library animal definition occupies each of the four
## built-in party-form species slots -- species key (String) -> entry id
## (String). Sent as `jp_compute`'s own `animal_entries` request key, NOT as
## a `plan` field: it is a library reference, not one of `JpPlan`'s values,
## and `plan_from_pairs` would rightly reject it. Defaults to each species'
## own stock entry (which the engine reads as "no override"), so an untouched
## form computes exactly what it did before this existed.
var _animal_entries: Dictionary = {}
var _library_animals: Array = []   ## last `tl_list("animal")`, refreshed per form rebuild
var _library_vessels: Array = []   ## last `tl_list("vessel")`

## Whether the planner is the shown view; assigned from `should_show` in `_recompute_visibility`,
## which calls `_show()` when it becomes true.
var _active := false

# -- Region roots ---------------------------------------------------------------

## Root of the left-dock region: built hidden by `_build_left_panel` and appended to
## `app.left_dock_body` (see the header).
var _left_panel: VBoxContainer
## The left panel's "Journeys" section, made by `DccWidgets.section` in `_build_left_panel`;
## `_refresh_route_choice` clears and refills its children.
var _left_route_section: VBoxContainer
## Container for the party form inside the left panel, created in `_build_left_panel`;
## `_rebuild_party_form` clears and refills it.
var _left_party_body: VBoxContainer
## True while `_show()` is the reason the phone's left dock sheet is up, so
## `_hide()` closes that sheet and only that sheet -- never one the user opened
## themselves. See `_show()`'s own block for why this view opens it at all.
var _phone_sheet_opened := false
var _auto_obs: Dictionary = {}   ## JP-15: field_key (String) -> OptionButton, the party form's own "Auto" fields -- refreshed post-compute by `_refresh_auto_labels()` rather than rebuilt, so a live numeric edit elsewhere in the form never loses focus.
## JP-16: the fodder-ceiling advisory under "Supplies carried", refreshed in
## place by `_refresh_pack_range_note()` for exactly the reason `_auto_obs`
## above is -- it changes on every party-form keystroke and rebuilding the
## form to update one line would drop focus out of the SpinBox being typed in.
var _pack_range_label: Label
## JP-17: `jp_vessel_matrix()`'s output, fetched once. A **static table** --
## eleven hulls against nine water types, no world state anywhere in it -- so
## re-fetching it per compute would be re-reading a constant.
var _vessel_matrix: Dictionary = {}

## Root of the centre region: built hidden by `_build_center_panel` and appended to
## `app.viewport_content` (see the header).
var _center_panel: Control
## Container for the route map and its line layer, created in `_build_center_panel`.
var _route_map_wrap: Control
## The route-map backdrop (`_RouteMapView`, an inner class), created in `_build_center_panel`;
## `_route_line` draws against it via `backdrop`.
var _route_map: _RouteMapView
## The route polyline layer (`_RouteLineLayer`, an inner class), created in `_build_center_panel`,
## with `backdrop` set to `_route_map`.
var _route_line: _RouteLineLayer
## Button that opens the route-map layer picker; built in `_build_route_map_layer_button`.
var _route_map_layer_btn: Button
## The layer picker's `PopupMenu`, built in `_build_route_map_layer_button`.
var _route_map_layer_popup: PopupMenu
## Which `EngineBridge.debug_texture()` id the route-map backdrop shows --
## `"off"` (the pre-existing plain background) by default, so this feature is
## purely additive until picked.
var _route_map_layer_id := "map"
## F33: the biome a stage row prints. The engine gives a sea stage the biome of the last land point it passed
## (the reference's rule, kept because the weather odds read it), so printing it named a desert the route
## never entered whenever a route left a desert coast by sea. A sea stage prints "open water" instead; every
## other stage prints the engine's name.
func _stage_biome_label(s: Dictionary) -> String:
	return "open water" if String(s.get("cat", "land")) == "sea" else String(s.get("biome", "?"))

## F6: true while `_route_map`'s backdrop is current for `_route_map_layer_id` (see `_refresh_route_map_layer_texture`).
var _layer_tex_fresh := false
## Body of the "Route totals" panel, created in `_build_center_panel`; `_rebuild_route_map` clears
## it and refills it with `_totals_row` rows.
var _totals_body: VBoxContainer
## The distance-spine profile view (`_ProfileView`, an inner class that emits `stage_clicked` and
## `trim_dragged`), created in `_build_center_panel`.
var _profile: _ProfileView
## `HBoxContainer` of stop chips inside the stops strip; created in `_build_center_panel` and
## cleared and refilled by `_rebuild_stops`.
var _stops_row: HBoxContainer
## One-line caption under the stops strip, created in `_build_center_panel` and set by
## `_rebuild_stops`.
var _stops_note: Label
## Body of the stage inspector, a `VBoxContainer` inside a scroll container, created in
## `_build_center_panel`.
var _inspector_body: VBoxContainer
## Body of the stage matrix, a `VBoxContainer` in a scroll container, created in
## `_build_center_panel`; the matrix builders (`_matrix_header`, `_rebuild_matrix`) add their rows
## to it.
var _matrix_body: VBoxContainer
## Declared but never read or assigned anywhere in this repository's shell scripts (grep finds no
## other use); intent unverified, apparently a leftover.
var _matrix_problem_count: Label
var _timeline_view: _TimelineBandView   ## JP-13: lives in `app.timeline_row` (in the window's own row in PC-8's form), not under `_center_panel` -- see `_rebuild_timeline_band()`.

# ================================================================= Setup ====

## Binds the view to the shell and engine, builds both panels once (hidden), and wires the visibility signals.
## `_bound` is the has_method probe for the five bindings the planner cannot run without; when it is false both panels are built as a one-line "rebuild cartalith-godot" note rather than failing, because a stale GDExtension binary must degrade visibly. Must be called exactly once, after `app.left_dock_body` and `app.viewport_content` exist.
func setup(a: DccApp, b: EngineBridge) -> void:
	app = a
	bridge = b
	_bound = bridge.world_gen.has_method("jp_options") \
		and bridge.world_gen.has_method("jp_default_plan") \
		and bridge.world_gen.has_method("jp_compute") \
		and bridge.world_gen.has_method("route_count") \
		and bridge.world_gen.has_method("route_get")

	_build_left_panel()
	_build_center_panel()
	_left_panel.visible = false
	_center_panel.visible = false

	## PC-8: the desktop's window form (see the header). The two signals below are the swap's; the window
	## form is open exactly while its window is visible, so it connects neither.
	if app.has_method("planner_in_window") and app.planner_in_window():
		_build_window()
	else:
		app.tool_armed.connect(func(_id: String): _recompute_visibility())
		app.workspace_changed.connect(func(_id: String): _recompute_visibility())

	## **The journeys list has a world lifecycle, and until now had none.**
	##
	## A journey is a *route index* plus a party form (see `_journeys`), and a
	## route index only means anything against the world that produced it. A
	## list carried across a world change indexes routes that no longer exist,
	## and `journeys_document()` then writes those dangling indices into the
	## NEXT project's archive on the next save. Two connections close that:
	##
	## - `generation_finished`: a generate replaces `WorldGen.infra` wholesale,
	##   so every committed route is gone and `route_count()` answers 0.
	##   Heightmap import arrives here too (`EngineBridge.import_heightmap()`
	##   emits it), which is right -- an imported heightmap is a new world.
	## - `world_loaded`, but **only when no world remains**. That signal fires
	##   for seven different reasons (a project open, an import, `close_world`,
	##   an asset pack, `center_landmasses`, `carve_fjords`, `as_apply_to_map`)
	##   and only `close_world()` leaves `has_world == false`. The four in-place
	##   ops keep the same routes and must not touch the list; a project *open*
	##   is `restore_journeys_document()`'s job, which `app.gd` calls from
	##   `_restore_project_documents()` (itself called only from `_load_project`,
	##   the one place a new set of documents actually arrives).
	##
	## A close is therefore the one case both ends could touch: `close_world()`
	## emits `world_loaded` and leaves `last_documents` holding the previous
	## archive's text. The clear below handles it, and
	## `restore_journeys_document()`'s own identity guard means a later stray
	## call with those same bytes cannot undo it.
	##   FX-08b: a run that keeps the user's work keeps the journeys in the engine, some laid again: read from there.
	bridge.generation_finished.connect(func(ok: bool):
		if ok:
			clear_journeys()
			if bridge.last_run_kept:
				_restore_from_engine())
	## F6: the backdrop texture is re-fetched only after one of these says it may have changed
	## (`_refresh_route_map_layer_texture`), not on every compute.
	bridge.generation_finished.connect(func(_ok: bool): _layer_tex_fresh = false)
	bridge.world_loaded.connect(func(): _layer_tex_fresh = false)
	bridge.layer_stack_changed.connect(func(): _layer_tex_fresh = false)
	bridge.color_texture_rebuilt.connect(func(): _layer_tex_fresh = false)
	bridge.world_loaded.connect(func(): if not bridge.has_world: clear_journeys())
	## PC-8: the stop draft and its undo steps name settlements and a route of the world that made them,
	## so they go with it. Unlike the journeys list, on EVERY `world_loaded`, not only a close: a project
	## open replaces every route and settlement. A step that deletes "the route End here made" must never run against
	## another world's route list, and dropping a few stop presses is the cheaper error.
	## FX-08b: a run that keeps the user's work keeps the stops picked so far; they are places on the same ground. So do a
	## failed run whose work waits for the next one (its card promises everything back), and "Center landmasses", which has
	## turned them with the map by then (`turn_stops`). The steps go in all three.
	bridge.generation_finished.connect(func(ok: bool): if ok: _clear_stops(bridge.last_run_kept))
	bridge.world_loaded.connect(func():
		_clear_stops(bridge.regenerate_held() or _stops_turned)
		_stops_turned = false)

## MS-1 S4.2: the planner's window and its route-map layer popup are children of the APP, not of this view, so
## freeing the view (`DccApp._unmount_app_composition()`) would leave both behind, one more of each per mount.
## `queue_free()`, because the tree is locked while this runs.
func _exit_tree() -> void:
	for n in [_window, _route_map_layer_popup, _crosshair]:
		if n != null and is_instance_valid(n) and (n as Node).get_parent() != null:
			(n as Node).queue_free()

## The crosshair mode's control (`journey_crosshair.gd`), built on first use, a child of the app so it floats over the map the
## planner hands back. Null until a touch form first asks for it.
var _crosshair: Control = null

## True where waypoints are dropped with the fixed crosshair: the touch forms (phone, tablet), which keep the planner as a
## swap that covers the map. The desktop clicks (the context card, the Route tool, PC-8's Start here / Add as stop / End
## here), and its planner window leaves the map live, so it is never offered the crosshair.
func _touch_crosshair_wanted() -> bool:
	return _window == null and DccTheme.is_touch()

## The crosshair control, created on demand. A probe and the button both go through it.
func crosshair() -> Control:
	if _crosshair == null or not is_instance_valid(_crosshair):
		_crosshair = CROSSHAIR.new()
		app.add_child(_crosshair)
		_crosshair.call("setup", app, bridge, self)
	return _crosshair

## Starts the crosshair mode: the planner steps aside and the map shows its fixed centre crosshair
## (`journey_crosshair.gd`). Refused, with its reason in the status line, with no world or while one generates.
func start_crosshair() -> void:
	if not _bound or bridge.generating or not bool(bridge.has_world):
		app.set_status("hint", "There is no world to place waypoints on yet.", "text_ghost")
		return
	crosshair().call("begin")

## The one commit path for a list of stops `[{x, y}]` (grid points): `_commit_stops()`, the same three engine calls
## the desktop's End here makes. Public for the crosshair, which keeps no route model of its own. Returns the route's
## index, or -1 when the engine committed nothing.
func commit_waypoints(stops: Array) -> int:
	return _commit_stops(stops)

## The centre panel (route map, stage list, inspector, matrix), which lives under `app.viewport_content` and not in a dock, so
## `DccShell._on_tablet_node_added()` needs it by name to arbitrate its controls for touch scroll.
func center_panel() -> Control:
	return _center_panel

## PC-8: builds the planner's window and moves both panels into it. Called once, from `setup()`, only where
## `DccApp.planner_in_window()` is true. The panels were built into the left dock and the map's place by
## their builders (which the tablet and the phone still use), and are reparented here, so neither builder
## carries a second form.
func _build_window() -> void:
	_window = PLANNER_WINDOW.new()
	app.add_child(_window)
	_window.setup(app)
	_left_panel.get_parent().remove_child(_left_panel)
	_window.left_slot.add_child(_left_panel)
	_left_panel.visible = true
	_center_panel.get_parent().remove_child(_center_panel)
	## The swap form anchors it over `viewport_content`; in the window it fills the centre slot instead,
	## and its full-rect column keeps filling it.
	_center_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	_center_panel.custom_minimum_size = Vector2(400, 0)
	_window.center_slot.add_child(_center_panel)
	_window.center_slot.custom_minimum_size = Vector2(400, 0)
	_center_panel.visible = true
	_window.window_closed.connect(_on_window_closed)
	app.selection_changed.connect(func(_sel: Dictionary) -> void:
		if _active:
			_rebuild_stops_row())

## PC-8: whether the planner is in its own window (the desktop) rather than the swap. `menus.gd` and the
## probes read the app's `planner_in_window()`; this is the view's own answer, the same fact.
func in_window() -> bool:
	return _window != null

## PC-8: the planner's window, or null in the swap form. For the probes and Window ▸ Open windows.
func window() -> AcceptDialog:
	return _window

## PC-8: the window was closed by the user (never for a Pop out / Dock move; `planner_window.gd` filters
## that). Nothing on the main screen was taken, so nothing is given back: the planner keeps its route,
## party form, stage edits and draft for the next open, as the swap form kept them across a disarm.
func _on_window_closed() -> void:
	_active = false

## Redraws the results wherever this form draws them: the window's right column in PC-8's form, else the
## right dock's appended Journey section (`right_dock.gd::refresh_journey()`, a no-op unless that section
## is on screen). The one call every recompute and stage click makes, so the two forms cannot diverge.
func _refresh_side() -> void:
	if _window != null:
		_refresh_results()
		return
	if app != null and app.right_dock_ctrl != null:
		app.right_dock_ctrl.refresh_journey()

## PC-8: rebuilds the window's results column from `build_results()`, the builder the right dock's section
## calls, so the verdict, time, load, supply, resupply, cost, risk, vessels and trace groups are the same
## nodes from the same data in both forms. Drawn while the window is closed too (cheap, and an open then
## shows a current column with no extra compute).
func _refresh_results() -> void:
	## The one-line figure the right dock's collapsed Journey header showed (`right_dock.gd`'s TOOL_JOURNEY
	## readout, `readout_text()`), so it keeps a home when the section is not used: the window's title, which
	## Window ▸ Open windows also lists.
	_window.title = "Journey planner · %s" % readout_text()
	var body: VBoxContainer = _window.results_body
	for c in body.get_children():
		body.remove_child(c)
		c.queue_free()
	build_results(body)

# ======================================= PC-8: stops from the selection ====

## The selected settlement as a draft stop, or `{}` when the selection is not a settlement (or names one
## this world no longer has). Never a stand-in: a stop is a real settlement's cell or nothing.
func _selected_stop() -> Dictionary:
	if app == null or String(app.selection.get("kind", "")) != "settlement" or bridge.generating:
		return {}
	var i := int(app.selection.get("id", -1))
	var all: Array = bridge.settlements()
	if i < 0 or i >= all.size():
		return {}
	var s: Dictionary = all[i]
	return {"name": String(s.get("name", "")), "x": int(s.get("x", 0)), "y": int(s.get("y", 0)), "index": i}

## Why Start here cannot run now, or `""` when it can. Each reason names what to do; it is the button's
## tooltip and the status line, never silent.
func _start_reason(stop: Dictionary) -> String:
	if not _bound:
		return "The journey planner is not available in this version of Cartalith."
	if bridge.generating:
		return "The world is generating; try again when it finishes."
	if not bool(bridge.has_world):
		return "There is no world yet."
	if stop.is_empty():
		return "Select a settlement on the map (or in Find, or a list) first."
	return ""

## Why Add as stop cannot run, or `""`. Needs a start, and a stop that is not the one just added (a route
## between a place and itself has no length, which `jp_compute` refuses as zero-length).
func _add_reason(stop: Dictionary) -> String:
	var r := _start_reason(stop)
	if r != "":
		return r
	if _stops_draft.is_empty():
		return "Press Start here on the first settlement first."
	if int((_stops_draft[_stops_draft.size() - 1] as Dictionary).get("index", -1)) == int(stop.get("index", -2)):
		return "%s is already the last stop; select another settlement." % String(stop.get("name", ""))
	return ""

## Why End here cannot run, or `""`. As Add as stop, and the Route tool must not hold a draft: the engine
## keeps ONE route draft (`route_begin`), which committing this one would throw away.
func _end_reason(stop: Dictionary) -> String:
	var r := _add_reason(stop)
	if r != "":
		return r
	if String(app.armed_tool) == "route":
		return "The Route tool is armed and may hold a draft; commit it or press Esc, then End here."
	return ""

## The stop row: what is selected, the three buttons (each disabled with its reason as the tooltip), and
## the draft so far. Rebuilt on every selection change while the window is open, and after every press.
func _rebuild_stops_row() -> void:
	if _window == null:
		return
	var row: HBoxContainer = _window.stops_row
	for c in row.get_children():
		row.remove_child(c)
		c.queue_free()
	row.add_child(DccTheme.mono_label("FROM THE SELECTION", "accent", DccTheme.FS_SMALL, 2, true))
	var stop := _selected_stop()
	var subject := DccTheme.label(String(stop.get("name", "")) if not stop.is_empty() \
		else "no settlement selected", "text" if not stop.is_empty() else "text_ghost", DccTheme.FS_SMALL)
	subject.name = "StopsSubject"
	row.add_child(subject)
	for spec in [["Start here", "StopStart", _start_reason(stop), _stop_start,
			"Starts a new journey draft at the selected settlement (one undo step)."],
		["Add as stop", "StopAdd", _add_reason(stop), _stop_add,
			"Adds the selected settlement as the next stop (one undo step)."],
		["End here", "StopEnd", _end_reason(stop), _stop_end,
			"Ends the journey at the selected settlement: the stops become a committed route, drawn on the map, and the planner opens on it (one undo step)."]]:
		var b := DccWidgets.action(row, String(spec[0]), spec[3])
		b.name = String(spec[1])
		b.disabled = String(spec[2]) != ""
		b.tooltip_text = String(spec[2]) if b.disabled else String(spec[4])
	row.add_child(DccTheme.spacer())
	var names: PackedStringArray = []
	for d in _stops_draft:
		names.append(String((d as Dictionary).get("name", "")))
	var draft := DccTheme.mono_label("draft: " + (" → ".join(names) if not names.is_empty() else "none"),
		"text_dim" if not names.is_empty() else "text_ghost", DccTheme.FS_SMALL, 0)
	draft.name = "StopsDraft"
	row.add_child(draft)

## Start here: the draft becomes the selected settlement alone.
func _stop_start() -> void:
	var stop := _selected_stop()
	if _refuse(_start_reason(stop)):
		return
	_push_stops_step("Journey: start at %s" % String(stop["name"]), [stop])

## Add as stop: the selected settlement appended to the draft.
func _stop_add() -> void:
	var stop := _selected_stop()
	if _refuse(_add_reason(stop)):
		return
	var after := _stops_draft.duplicate(true)
	after.append(stop)
	_push_stops_step("Journey: add %s" % String(stop["name"]), after)

## End here: the draft plus the selected settlement committed as a route through the Route tool's own three
## calls (`route_begin("mixed")`, `route_append_stop`, `route_commit`, as `right_dock.gd::_on_plan_journey`
## and `infrastructure_workspace.gd::_commit_route` make them), drawn on the map, and opened in the planner
## as `open_with_route()` opens one. Refused, with the reason, when the engine commits nothing.
func _stop_end() -> void:
	var stop := _selected_stop()
	if _refuse(_end_reason(stop)):
		return
	var prev := _route_index
	var idx := _commit_stops(_stops_draft + [stop])
	if idx < 0:
		_refuse("The route could not be committed -- it needs two stops the map can route between.")
		return
	var entry := {"label": "Journey: end at %s" % String(stop["name"]), "before": _stops_draft.duplicate(true),
		"after": [], "route": idx, "prev_route": prev, "end": stop}
	_stops_draft = []
	_record_step(entry)
	_select_route(idx)

## Commits `stops` as a route and repaints the map's routes; returns its index, or -1.
func _commit_stops(stops: Array) -> int:
	if stops.size() < 2 or not bridge.route_begin("mixed"):
		return -1
	for d in stops:
		bridge.route_append_stop(float((d as Dictionary)["x"]), float((d as Dictionary)["y"]))
	var idx := bridge.route_commit()
	if idx >= 0 and app.viewport != null:
		app.viewport.overlay.set_manual_routes(app.viewport.manual_routes())
	## Ruling EU item 2: say what the way join did (absent when it did not run).
	if idx >= 0 and app != null:
		var join: Dictionary = bridge.route_get(idx).get("join", {})
		if not join.is_empty():
			app.set_status("hint", _join_text(join), "text_dim")
	return idx

## Opens route `idx` in the planner with fresh per-route state, as `open_with_route()` does.
func _select_route(idx: int) -> void:
	_route_index = idx
	_stage_overrides.clear()
	_layovers.clear()
	_resupply_accepted.clear()
	_resupply_declined.clear()
	_river_legs.clear()
	_river_declined.clear()
	_river_pick.clear()
	_selected_stage = 0
	_isolated_stage = -1
	_trim = Vector2(0.0, 1.0)
	_refresh_route_choice()
	_tool_options_journey()
	_compute()
	_rebuild_stops_row()

## Says `reason` on the status line and answers true when it is not empty (the press is refused).
func _refuse(reason: String) -> bool:
	if reason == "":
		return false
	app.set_status("hint", "Not done: " + reason, "warn")
	return true

## Applies a Start / Add step: the draft becomes `after`, and the step is recorded.
func _push_stops_step(label: String, after: Array) -> void:
	var entry := {"label": label, "before": _stops_draft.duplicate(true), "after": after.duplicate(true),
		"route": -1, "prev_route": _route_index, "end": {}}
	_stops_draft = after.duplicate(true)
	_record_step(entry)
	_rebuild_stops_row()

## Records `entry` as the newest step: drops the redo tail (a new step ends redo, the linear-history rule
## every history here keeps), caps the length, stamps the other histories' depth, and refreshes Edit's rows.
func _record_step(entry: Dictionary) -> void:
	_stops_hist.resize(_stops_cursor)
	entry["sig"] = _history_sig()
	_stops_hist.append(entry)
	while _stops_hist.size() > STOPS_HISTORY_MAX:
		_stops_hist.pop_front()
	_stops_cursor = _stops_hist.size()
	_stops_redo_sig = ""
	app.set_status("hint", "%s · Ctrl+Z undoes it" % String(entry["label"]), "text_ghost")
	app._refresh_undo_ui()

## How many stops are picked for a journey that is not ended yet (`DccApp.own_work`).
func picked_stop_count() -> int:
	return _stops_draft.size()

## The stops picked so far, moved along by "Center landmasses" (`DccApp._on_world_turned`); `turn` takes and answers points.
## The `world_loaded` that follows the turn keeps them; without a turn before it, it means another world.
func turn_stops(turn: Callable) -> void:
	for d in _stops_draft:
		var at: Vector2 = turn.call(PackedVector2Array([Vector2(d["x"], d["y"])]))[0]
		d["x"] = at.x
		d["y"] = at.y
	_stops_turned = true

## True from `turn_stops` to the `world_loaded` of the same turn.
var _stops_turned := false

## Drops the draft and every step (a world change; see `setup()`). `keep_draft`: only the steps, and each stop gets the row
## its settlement has now (-1: none), which is all a stop knows of the list.
func _clear_stops(keep_draft := false) -> void:
	if keep_draft:
		var towns: Array = bridge.settlements()
		for d in _stops_draft:
			d["index"] = towns.find_custom(func(t): return int(t["x"]) == int(d["x"]) and int(t["y"]) == int(d["y"]))
	else:
		_stops_draft = []
	_stops_hist = []
	_stops_cursor = 0
	_stops_redo_sig = ""
	if _active:
		_rebuild_stops_row()

## The depth of every OTHER undo history, as one string: the engine's height and way stacks, the look
## history and the grouped changes. A step of this history is "on top" when the others are back at the
## depth they had when it was taken, which is how the app's one Edit ▸ Undo interleaves several stacks in
## the order the edits were made (the look history's `wants_undo` uses a fingerprint the same way). Depths,
## not the whole of `undo_stats()`: an undo elsewhere changes the redo half but returns the depth, and it is
## the depth that says "everything after my step has been undone". Read only off the worker's engine.
func _history_sig() -> String:
	if bridge == null or bridge.generating:
		return "generating"
	var st: Dictionary = bridge.undo_stats()
	return "%s|%s|%s|%d|%d" % [str(st.get("depth", "")), str(st.get("way_depth", "")), str(st.get("annotation_depth", "")),
		int(app.look_history.cursor), int(app.undo_groups.cursor)]

## Whether any other history could take an undo now (the fallback half of `stops_wants_undo()`).
func _others_can_undo() -> bool:
	return app.look_history.can_undo() or bridge.can_undo() or app.undo_groups.wants_undo()

## Whether this history has a step to undo.
func stops_can_undo() -> bool:
	return _stops_cursor > 0

## Whether this history has a step to redo.
func stops_can_redo() -> bool:
	return _stops_cursor < _stops_hist.size()

## True when the next Edit ▸ Undo belongs to these stop steps: one is applied, and either nothing was
## done elsewhere since it (the others' depth equals its stamp) or nothing else can be undone. Read by
## `app.gd::_undo_last_impl()` before the look and height stacks.
func stops_wants_undo() -> bool:
	if not stops_can_undo() or bridge.generating:
		return false
	return String((_stops_hist[_stops_cursor - 1] as Dictionary).get("sig", "")) == _history_sig() \
		or not _others_can_undo()

## The Redo mirror: a step is undone and either nothing was done elsewhere since that undo or nothing
## else can be redone.
func stops_wants_redo() -> bool:
	if not stops_can_redo() or bridge.generating:
		return false
	return _stops_redo_sig == _history_sig() or not (app.look_history.can_redo() \
		or bridge.redo_available() or app.undo_groups.wants_redo())

## The label of the step Undo would take here, for Edit ▸ Undo's row.
func stops_undo_label() -> String:
	return String((_stops_hist[_stops_cursor - 1] as Dictionary).get("label", "")) if stops_can_undo() else ""

## The label of the step Redo would take here.
func stops_redo_label() -> String:
	return String((_stops_hist[_stops_cursor] as Dictionary).get("label", "")) if stops_can_redo() else ""

## Undoes the newest applied stop step. Start and Add put the draft back. End here deletes the route it
## committed and puts the draft and the planner's previous route back, but only while that route is still
## the last one and no saved journey names it: a route the user has since built on is never deleted by an
## undo, and the step is then dropped with the reason (the route stays; nothing is half-undone).
func stops_undo() -> void:
	if not stops_can_undo():
		return
	var e: Dictionary = _stops_hist[_stops_cursor - 1]
	var idx := int(e.get("route", -1))
	if idx >= 0:
		var why := ""
		if bridge.route_count() != idx + 1:
			why = "routes were added or removed since"
		for j in _journeys:
			if int((j as Dictionary).get("route", -1)) == idx:
				why = "a saved journey uses that route"
		if why != "":
			_stops_hist.remove_at(_stops_cursor - 1)
			_stops_cursor -= 1
			app.set_status("hint", "Not undone: %s -- %s, so the route stays." % [String(e["label"]), why], "warn")
			app._refresh_undo_ui()
			return
		bridge.route_delete(idx)
		if app.viewport != null:
			app.viewport.overlay.set_manual_routes(app.viewport.manual_routes())
		var prev := int(e.get("prev_route", -1))
		_stops_draft = (e["before"] as Array).duplicate(true)
		_stops_cursor -= 1
		_select_route(prev if prev < bridge.route_count() else -1)
	else:
		_stops_draft = (e["before"] as Array).duplicate(true)
		_stops_cursor -= 1
		_rebuild_stops_row()
	_stops_redo_sig = _history_sig()
	app.set_status("pass", "undid %s" % String(e["label"]).to_lower(), "text_dim")
	app._refresh_undo_ui()

## Redoes the oldest undone stop step: the same change its press made (End here commits the route again,
## which takes the next free index, and the step records that index).
func stops_redo() -> void:
	if not stops_can_redo():
		return
	var e: Dictionary = _stops_hist[_stops_cursor]
	if int(e.get("route", -1)) >= 0:
		var idx := _commit_stops((e["before"] as Array) + [e["end"]])
		if idx < 0:
			app.set_status("hint", "Not redone: the route could not be committed again.", "warn")
			return
		e["route"] = idx
		e["prev_route"] = _route_index
		_stops_draft = []
		_stops_cursor += 1
		_select_route(idx)
	else:
		_stops_draft = (e["after"] as Array).duplicate(true)
		_stops_cursor += 1
		_rebuild_stops_row()
	e["sig"] = _history_sig()
	app.set_status("pass", "redid %s" % String(e["label"]).to_lower(), "text_dim")
	app._refresh_undo_ui()

## Both entry points this pass wires (`DCC_SHELL_SPEC.md` §2.4, §4.5.4):
## `Data ▸ Journey planner… ⇧J` and the INFRA dock's own Logistics button both
## call this. It only arms the tool -- `_recompute_visibility()` (driven by
## the `tool_armed` signal this triggers) does the actual region swap, the
## same one-way flow every other tool already uses.
func open() -> void:
	## PC-8: the desktop opens the window; nothing below (the tool, the swap, the phone sheet) applies.
	if _window != null:
		_open_window()
		return
	app.arm_tool("journey")
	## **Re-assert this view's own region, because a second open does not.**
	## `arm_tool()` early-returns when the tool is already armed, so it emits no
	## `tool_armed`, `_recompute_visibility()` stops at `should_show == _active`
	## and `_show()` never runs. That would be harmless if opening were
	## idempotent, and it is not: every entry point reaches
	## `app.gd::open_journey_planner()`, which calls `select_domain_mode(
	## "civilization", "planner")` **first**, and `_select_domain()` re-shows
	## `_workspace_panels["civilization"]` on its way through -- the exact panel
	## `_show()` hides. Re-opening an already-open planner therefore put the
	## CIVIL dock back over this view's own controls.
	##
	## Caught on glass 2026-09-07 and only there: PLAN -> close the sheet ->
	## PLAN again returned the `TOOLS`/`Civilizations`/`Factions` dock instead of
	## `§ JOURNEYS` and the party form. Invisible on desktop, where the two
	## panels share a dock that is always open and the civ panel simply appears
	## *below* the planner's rather than instead of it.
	##
	## The three visibility writes only, not a second `_show()`: `_compute()`
	## and `_rebuild_party_form()` would re-run for a repaint that changed
	## nothing, and this is the hot path for every PLAN tap.
	if _active:
		_reassert_shown()
	## **Every control this view has lives in the left dock, and on a phone that
	## dock is a sheet that starts closed** -- `dcc_shell.gd::
	## _build_phone_shell()` builds it `visible = false`. `_build_left_panel()`
	## parents `_left_panel` (the `Journeys` list AND the whole party form --
	## TRAVELER, SEASON & WEATHER, CARRIAGE, ROUTE, STOPS) into
	## `app.left_dock_body`, so `_show()`'s `_left_panel.visible = true` was
	## putting this view's entire control surface inside a hidden sheet.
	##
	## **What that looked like on the owner's OnePlus 6T** (2026-09-07, driven
	## on glass by `adb` tap from a cold launch with a world generated, never by
	## calling a function to get there): tapping PLAN painted `_center_panel`
	## and nothing else -- route map, `ROUTE TOTALS`, `PROFILE - STAGE
	## SELECTOR` and `STOPS - LAYOVER DAYS`, each reading "no committed route
	## selected", and no control anywhere on screen to select one with. The tool
	## sheet's route picker opened and held exactly one entry, `(no committed
	## route)`. The party form was reachable only by MORE -> scrolling past a
	## heading that reads `NOT ON THE MORE LIST` -> `Window` -> `Left dock`:
	## six taps ending in a menu whose name says nothing about journeys. That is
	## the owner report "the planner doesn't seem to be functioning", and it is
	## why a desktop probe never caught it -- `_left_panel.visible` is `true`
	## throughout, and on desktop the dock it hangs in is always on screen.
	##
	## **`phone_menu.gd` already states the rule** in `_go_civilization()`'s
	## header -- "on a phone the dock is a sheet that is closed -- so a bare
	## `select_domain()` ... is a menu row that appears to do nothing" -- and
	## both it and `_go_simulation()` (both deleted by MS-4) called `_open_left_sheet()`.
	## `_go_journey_planner()` (also deleted) and `dcc_shell.gd::_pick_phone_tab()`'s `plan`
	## branch are the two routes that never did.
	##
	## **Here rather than in either caller, and here rather than in `_show()`.**
	## Every entry point converges on this function -- the PLAN tab, the CIVIL
	## rail node, `phone_menu.gd`'s `Open journey planner` row,
	## `right_dock.gd`'s `Logistics` and `Plan a journey`,
	## `infrastructure_workspace.gd`'s button and `Shift+J` -- so one line fixes
	## all seven and a route added later inherits it. `_show()` looks like the
	## tidier home and is the wrong one: `arm_tool()` early-returns when the
	## tool is already armed, so re-opening an already-open planner emits no
	## `tool_armed` and `_recompute_visibility()` returns at `should_show ==
	## _active` without reaching `_show()`. Hooked there, tapping PLAN again
	## after closing the sheet would leave the controls unreachable a second
	## time -- verified on glass before this was moved.
	##
	## `left_dock` is non-null whenever `_phone` is true (`is_phone()` implies
	## `_build_phone_shell()` ran and built it), but it is asserted rather than
	## assumed: `_phone` comes from `is_phone()`, which a bare `DccShell` under
	## `--force-touch` also answers true, and `_set_sheet_open()` writes
	## `left_dock.visible` unguarded.
	if _phone and app.left_dock != null:
		_phone_sheet_opened = true
		app._set_sheet_open("left", true)

## Seeds the planner with an already-committed route, then opens it exactly
## like `open()` -- `right_dock.gd`'s "Plan a journey" button's entry point
## when a measurement exists to hand off (owner report, 2026-09-22: clicking
## it "opens only the journey planner. It doesn't mutate the measure to a
## journey path"). `right_dock.gd`'s handler commits the measured chain as a
## real route first (`bridge.route_begin`/`route_append_stop`/`route_commit`
## -- the same three calls the INFRA Route tool's own ✓ Commit button makes,
## `infrastructure_workspace.gd::_commit_route()`), then hands the resulting
## index here rather than leaving the planner to default to whichever route
## was last selected.
##
## Runs `open()` first for everything that entails (arming the tool, the
## phone-sheet fix, `_reassert_shown()` on a second open), then re-asserts
## the route selection over whatever `open()`'s own path left it at. This
## repeats `_refresh_route_choice()`/`_compute()` when `_show()` already ran
## them once for the *previous* selection -- deliberately: `_reassert_
## shown()` (the already-open branch) calls neither, so skipping the repeat
## would leave an already-open planner still showing its old route.
func open_with_route(route_index: int) -> void:
	open()
	if not _bound or route_index < 0 or route_index >= bridge.route_count():
		return
	_route_index = route_index
	## Mirrors `_refresh_route_choice()`'s own selection-changed callback
	## exactly (the `DccWidgets.choice` handler a few hundred lines below) --
	## a freshly seeded route is a new selection, not a continuation of
	## whatever stage edits/layovers/trim applied to the old one.
	_stage_overrides.clear()
	_layovers.clear()
	_resupply_accepted.clear()
	_resupply_declined.clear()
	_river_legs.clear()
	_river_declined.clear()
	_river_pick.clear()
	_selected_stage = 0
	_isolated_stage = -1
	_trim = Vector2(0.0, 1.0)
	_refresh_route_choice()
	_compute()
	## PC-8: the window's toolbar carries a route picker too, built before the route was seeded; the swap
	## form's bar keeps its shipped behaviour.
	if _window != null:
		_tool_options_journey()
		_rebuild_stops_row()

## SM-6 (`STORY_MENUS_PROPOSAL.md` §3.3, Ruling CK): Story ▸ Saved journeys…'s
## row press. Opens the planner as every entry point does (`app.open_journey_
## planner()`), then loads the journey
## whose engine id is `engine_id` through `_load_journey` -- the same restore
## the left dock's Journeys list does on a press, so a journey opened from the
## window and one opened from the list are the same state. Returns `false`, and
## loads nothing, when this session's list holds no entry with that id (it is
## rebuilt from the engine on every project open and cleared on regenerate, so
## that means the two stores disagree) -- never a different journey.
func open_saved(engine_id: int) -> bool:
	## Through the app's entry point, not bare `open()`: that one only arms
	## the tool, and from WORLD or CARTO the planner would not show
	## (`app.gd::open_journey_planner`'s header; `_storylists_probe` caught it).
	app.open_journey_planner()
	for i in _journeys.size():
		if int((_journeys[i] as Dictionary).get("engine_id", -1)) == engine_id:
			_load_journey(i)
			return true
	return false

## PC-8: shows the window, with the same first-show refresh `_show()` runs for the swap (the route list, the
## party form, the toolbar, the stop row, a compute, which also fills the results column and the day band).
## A second open while it is visible only raises it and refreshes nothing, as `_reassert_shown()` does for
## the swap, so a field being typed in keeps its focus and text.
func _open_window() -> void:
	if _active and _window.visible:
		_window.open()
		return
	_active = true
	_refresh_route_choice()
	_rebuild_party_form()
	_tool_options_journey()
	_rebuild_stops_row()
	_compute()
	_window.open()

## The single place that decides whether the planner is showing, and routes the change to `_show()`, `_hide()` or `_reassert_shown()`.
## Driven by `app.tool_armed` and `app.workspace_changed`. Must keep `active_mode("civilization") == "planner"` in the formula: domain plus armed tool alone re-covers other CIVIL destinations (REARM row B, details in the body).
func _recompute_visibility() -> void:
	## PC-8: never connected in the window form (`setup()`); guarded anyway, because the swap below would
	## hide the live map, the exact thing the window form exists not to do.
	if _window != null:
		return
	## **REARM row B, narrowed after a refuted fix** (filed 2026-09-07;
	## `.claude/resume-2026-09-12/rearm_2026-09-12.patch` reverted). Requires
	## `active_mode("civilization") == "planner"` now, not just the domain and
	## the armed tool -- because neither of those two changes when the user
	## navigates from the planner to another CIVIL destination while Journey is
	## still the globally-armed tool ("switching workspace never disarms it",
	## `app.gd`'s own `tool_armed` header): `select_domain_category(
	## "civilization", "Landmarks"/"Factions"/"Military"/"Simulation")`
	## (`menus.gd`, `faction_roster_window.gd`, `cartography_workspace.gd`,
	## `phone_menu.gd::_go_simulation() (deleted by MS-4)`) all write a mode other than "planner"
	## and none of them touch `armed_tool`. Mode is the one signal that always
	## moves on a real destination change within CIVIL -- `_on_rail_node_
	## pressed()` disarms to "inspect" for exactly this reason on its own three
	## sibling nodes, but these four cross-jumps reach `_select_domain()`
	## without going through that function at all.
	var should_show := _bound and app.armed_tool == "journey" and app.active_domain() == "civilization" \
		and app.active_mode("civilization") == "planner"
	if should_show == _active:
		## **The refuted patch's mistake, avoided by the mode check above.** It
		## reasserted on every unchanged call whose `should_show` was true,
		## using the OLD (domain + armed_tool only) formula -- so a bare
		## navigation to Landmarks/Factions/Military/phone-Simulation left
		## `should_show` sitting at `true` the whole time (domain still
		## "civilization", Journey still armed) and this branch re-covered
		## each of them with the planner's own panels right after `_select_
		## domain()` had correctly shown CIVIL's dock on the new category. With
		## mode in the formula, one of those cross-jumps flips `should_show` to
		## `false` before this branch is ever reached (`_active` transitions
		## instead, into `_hide()`, below) -- so a reassert here only ever fires
		## while the planner truly is still the destination: a redundant
		## `select_domain("civilization")` (Window ▸ Workspace,
		## `phone_menu.gd::_go_civilization() (deleted by MS-4)`) or `select_domain_mode(
		## "civilization", "planner")` (a Journey layout, or a rail re-click)
		## that `_select_domain()` (`dcc_shell.gd`) answered by unconditionally
		## repainting `_workspace_panels["civilization"].visible = true` again,
		## which is what this reassert undoes.
		if should_show:
			_reassert_shown()
		return
	_active = should_show
	## Named steps (6T 2026-12-15: closing the planner stalled about 2.5 s, opening it 2.1 s then 8.7 s with no frame): the PC
	## counts 9 700 controls built in `show` and none in `hide`, so a phone run says which of the two holds the time.
	if _active:
		LagLog.step_begin("planner_show")
		_show()
		LagLog.step_end()
	else:
		LagLog.step_begin("planner_hide")
		_hide()
		LagLog.step_end()

## The cheap half of `_show()` -- the three visibility writes only, never
## `_compute()` / `_rebuild_party_form()` / `_tool_options_journey()`, which
## would re-run for a repaint that changed nothing. Two callers: `open()`,
## when a second PLAN tap finds the tool already armed (`arm_tool()` then
## emits no `tool_armed` for `_recompute_visibility()` to react to), and
## `_recompute_visibility()` itself, for the re-entry case its own comment
## above describes.
func _reassert_shown() -> void:
	var civ_reopen: Control = app._workspace_panels.get("civilization")
	if civ_reopen != null:
		civ_reopen.visible = false
	_left_panel.visible = true
	_center_panel.visible = true

## Takes over the civilization region: hides CIVIL's own panel, shows `_left_panel` and `_center_panel`, and runs the full first-show refresh (route list, party form, tool options, right-dock section, compute, phone refit).
## On phone the live map is deliberately left visible underneath (PH-16, reasoning in the body). Must not be called for a repaint that changed nothing; that is `_reassert_shown()`.
func _show() -> void:
	## Hides the WHOLE civilization panel -- which now nests
	## `InfrastructureWorkspace` too (2026-08-20 domain merge) -- not just an
	## INFRA slice of it. Matches Journey's own contract of swapping the whole
	## domain region it lives under.
	var civ_panel: Control = app._workspace_panels.get("civilization")
	if civ_panel != null:
		civ_panel.visible = false
	## PH-16, second half (`GUI_GAP_REGISTER.md` §50): desktop's own swap turns
	## the live map off, and that is correct there -- `_center_panel` is the
	## only content `viewport_content` shows either way, on a shell where
	## nothing else floats over that region. Phone is not that shell.
	## `DCC_SHELL_SPEC.md` §13 states the phone's own rule in so many words:
	## "Map draws edge-to-edge behind every inset" -- `dcc_shell.gd::
	## _build_phone_shell()` builds the live map (`vp`) and every floating
	## chrome layer (app bar, tool sheet, bottom nav) as siblings under the
	## SAME `_phone_root`, with the map always rendering underneath. This
	## panel is parented into that identical stack (`app.viewport_content`,
	## itself inside `vp`) for the same reason the map is -- so it can sit
	## under the same floating chrome -- and disabling the map's own Node
	## while this panel covers it switches the map off instead of covering
	## it, which is the wrong half of that sentence to satisfy. `_center_panel`
	## already paints every row of its own stack with an opaque `PanelContainer`
	## background (verified: `_jp16_probe.gd` at 1080x2400 finds its six panel
	## rows tiling y=0..2400 with no gap), so leaving the map live underneath
	## costs nothing visible.
	##
	## **It also buys nothing visible, and the sentence that used to end here
	## claimed otherwise.** It read "buys back the one thing turning it off
	## broke". A verifier ran the discriminating test — flip
	## `app.viewport.visible` true->false with the planner open on phone and diff
	## the framebuffer — and got **0 of 288 000 sampled pixels changed**. The
	## panel *is* the opaque cover, so the map's own visibility is unobservable
	## while it is up, in either state.
	##
	## The line stays `true` on phone anyway, on the narrower ground that a
	## covered Node is the reference's own arrangement and switching it off is a
	## second state to get wrong.
	##
	## **What the band actually is, measured 2026-09-03** (`_ph16band_probe.gd`,
	## real GL render, dark palette forced, 1080x2400, exhaustive full-width
	## scan — not the every-fifth-row sweep the register describes). Four states,
	## because the register only ever measured one and one cannot discriminate:
	##
	##   | state | blank rows / 2 400 | longest band |
	##   |---|---|---|
	##   | planner **closed**, no world (control) | 1 494 | 1 078 |
	##   | planner open, no world | 1 047 | 253 |
	##   | planner open, world, no route | 978 -> **694** | 253 -> **98** |
	##   | planner open, world + route | 331 -> **291** | 66 |
	##
	## Two things follow, and they point in opposite directions:
	##
	## - **In the no-world state the band is the app's, not this panel's.**
	##   Opening the planner *removes* 447 blank rows from the same screen. There
	##   is nothing honest this file can draw into a world that does not exist,
	##   and filling it would be decoration.
	## - **With a world and no route there was a real 253-row hole**, and it was
	##   this panel's: the route-map box refused to draw a texture it was already
	##   holding. `_RouteMapView.world_bounds` closes it — the arrows above are
	##   before/after that change.
	if not _phone:
		app.viewport.visible = false
	_left_panel.visible = true
	_center_panel.visible = true
	app.set_rail_foot("JOURNEY")
	_refresh_route_choice()
	_rebuild_party_form()
	_tool_options_journey()
	app.right_dock_ctrl.show_journey(self)
	_compute()
	_phone_refit()

## Gives the region back: closes the phone dock sheet if `open()` raised it, hides both panels, restores the map and CIVIL's panel, clears the right-dock Journey section and hands `timeline_row` back to `app.gd`.
## Must not leave Journey's timeline band in `timeline_row`, nor skip `_fill_timeline_strip()`, or the desktop timeline strip stays blank (JP-13 correction in the body).
func _hide() -> void:
	## Close the phone's left dock sheet if `open()` was what raised it. Leaving
	## it up would strand the next domain's dock over the map on a PLAN -> MAP
	## tap -- `_pick_phone_tab()` closes `PhoneMenu` on every tab press but
	## never a dock sheet, so nothing else would.
	##
	## **The flag means "this view opened it", not "this view still owns it",
	## and the difference is a real case rather than a quibble:** the sheet's
	## own `x` (`dcc_shell.gd::_sheet_close_button()`) goes straight to
	## `_set_sheet_open()` without passing through here, so after a close the
	## flag is still set. A user who then reopens the dock themselves via
	## `MORE -> Window -> Left dock` and switches domain gets it closed by this
	## line. Left that way deliberately: a domain switch repoints the dock at
	## the new domain's panel regardless, so what this closes is not the sheet
	## the user was reading. Stated rather than claimed away -- an earlier
	## draft of this comment asserted the opposite and the code never did it.
	if _phone_sheet_opened:
		_phone_sheet_opened = false
		if app.left_dock != null:
			app._set_sheet_open("left", false)
	_left_panel.visible = false
	_center_panel.visible = false
	app.viewport.visible = true
	var civ_panel: Control = app._workspace_panels.get("civilization")
	if civ_panel != null and app.active_domain() == "civilization":
		civ_panel.visible = true
	if app.right_dock_ctrl != null:
		app.right_dock_ctrl.clear_journey()
	## JP-13, **corrected**: hand `timeline_row` back to `app.gd` rather than
	## leaving it empty.
	##
	## The original premise -- "this view is the only thing that ever populates
	## `timeline_row`; CV-09 leaves it deliberately empty in CIVIL" -- stopped
	## being true when `app.gd` grew `_fill_timeline_strip()` and the desktop
	## timeline strip that lives in that row. Clearing the row to empty on disarm
	## therefore blanked the strip *permanently*: `_repaint_timeline()`'s own
	## rebuild fallback tests `_tl_year_labels.is_empty()`, and those labels were
	## still held (freed, but held), so the guard written for exactly this case
	## could never fire.
	##
	## `_fill_timeline_strip()` clears the row itself before rebuilding and resets
	## every held label/button reference in the same breath, so nothing of
	## Journey's band leaks into the domain switch either.
	##
	## `app.gd::arm_tool()` also refills after its `tool_armed` emit, gated on the
	## row being empty. That gate is now a no-op for this path rather than a
	## second fill — which is the intended relationship, not an oversight: the
	## borrower gives the row back here, and that gate stays as the backstop for
	## any disarm route that never reaches this function.
	_timeline_view = null
	if app.timeline_row != null:
		app._fill_timeline_strip()

# ============================================================ Left panel ====

## Builds the left-dock column: the Journeys list section and an empty party-form container that `_rebuild_party_form()` fills, and reads `jp_options()` / `jp_default_plan()` once.
## When `_bound` is false it draws only an explanatory note. Must not wrap the column in its own `ScrollContainer` (it costs the dock 28 px of width; measured, see the body).
func _build_left_panel() -> void:
	_left_panel = VBoxContainer.new()
	_left_panel.add_theme_constant_override("separation", 0)
	_left_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	app.left_dock_body.add_child(_left_panel)

	if not _bound:
		DccWidgets.note(_left_panel,
			"The journey planner is not available in this version of Cartalith.")
		return

	_left_route_section = DccWidgets.section(_left_panel, "Journeys")
	## **No `ScrollContainer` here.** `app.left_dock_body` is already inside the
	## dock's own `_scroll()` (`dcc_shell.gd::_build_left_dock()`), and nesting a
	## second scroller inside it cost the dock **28 px of content width** it does
	## not have -- 8 px for a vertical `ScrollBar` duplicating the dock's, plus
	## 20 px of `panel` stylebox content margin that the dock's `_scroll()` kills
	## with `DccTheme.empty()` and this one never did. `ScrollContainer` folds
	## both into its horizontal minimum because its horizontal axis is DISABLED.
	## Measured: `left_dock_body`'s content minimum 364 -> 336, which is what put
	## this panel 41 px over the `LAPTOP` band's 330 (`ENV:1819`) and left it
	## +1 px inside the 1920 budget where its nine sibling panels have +42…+149.
	##
	## **What actually changed on screen, stated rather than left to be
	## rediscovered:** the "Journeys" list above no longer stays pinned while the
	## party form scrolls under it -- the whole panel scrolls as one column, in
	## the dock's own scroller, exactly as every other workspace panel does. That
	## is the canvas's left dock (`ENV:1819`'s single `--ldW` column), and the
	## nine siblings are the precedent.
	##
	## **The risk this carries, and how it is held:** before this change the
	## dock's outer scroller had nothing to scroll at the planner (`page == max`,
	## measured) because a nested scroller reports a vertical minimum of 0, so it
	## absorbed the whole 1054 px party form and the dock never knew. Removing it
	## hands that height back to `left_dock_body`, and the OUTER scrollbar is what
	## must now appear -- if it did not, the bottom of the party form would be
	## unreachable. `_jpdock_probe.gd` §A2 drives the dock's scrollbar to its end
	## and asserts the last row comes into the visible rect (and back out again),
	## with both preconditions asserted so it cannot pass vacuously.
	_left_party_body = VBoxContainer.new()
	_left_party_body.add_theme_constant_override("separation", 0)
	_left_party_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_left_panel.add_child(_left_party_body)

	_options = bridge.jp_options()
	_default_plan = bridge.jp_default_plan()

## Rebuilds the "Journeys" section: first the saved journeys (open and forget buttons), then a `Committed route` choice over the engine's routes.
## Picking a different route resets every per-route state (stage overrides, layovers, resupply accept/decline, selected/isolated stage, trim) because all of them are keyed to that route's stage indices, then recomputes. Clamps a stale `_route_index` to 0 and sets it to -1 when no route exists.
func _refresh_route_choice() -> void:
	if not _bound:
		return
	for c in _left_route_section.get_children():
		_left_route_section.remove_child(c)
		c.queue_free()

	## Touch forms: the crosshair is the way to place waypoints (`journey_crosshair.gd`). At the top, in thumb reach, above
	## the list, and always (also with routes committed: a second journey starts here too).
	if _touch_crosshair_wanted():
		var xb := DccWidgets.action(_left_route_section, "Drop waypoints with a crosshair", start_crosshair, true)
		xb.name = "CrosshairStart"
		xb.custom_minimum_size.y = maxf(xb.custom_minimum_size.y, float(DccTheme.role_px("btn_min_h")))
		xb.tooltip_text = "Pan the map under a fixed crosshair and press Add waypoint for the start and each stop, then Commit journey."

	var count := bridge.route_count()
	if count == 0:
		DccWidgets.note(_left_route_section,
			("No committed routes yet -- use the crosshair above to drop waypoints, then Commit journey." if _touch_crosshair_wanted()
			else "No committed routes yet -- arm Route (⇧R) below, click waypoints, ✓ Commit, then this list re-reads it."))
		_route_index = -1
		## F8: saved journeys stay listed (and deletable) with no committed route left, e.g. after deleting the last one.
		if _journeys.is_empty():
			return

	# JP-08's journeys list: the named, saved journeys first (a journey is a
	# route *plus* a party form), then the raw committed routes underneath.
	for i in _journeys.size():
		var j: Dictionary = _journeys[i]
		var jrow := HBoxContainer.new()
		jrow.add_theme_constant_override("separation", 4)
		var pad := MarginContainer.new()
		pad.add_theme_constant_override("margin_left", 13)
		pad.add_theme_constant_override("margin_right", 13)
		pad.add_child(jrow)
		_left_route_section.add_child(pad)
		var open_btn := Button.new()
		open_btn.text = "%s%s" % ["● " if i == _active_journey else "", String(j.get("name", "journey"))]
		open_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		open_btn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		## A restored journey can carry route -1 (no committed route index this
		## session); a "Route 0" read as a real index (audit B15 nit).
		var route_i := int(j.get("route", 0))
		var route_txt := RouteName.default_name(route_i) if route_i >= 0 else "Its saved route"
		open_btn.tooltip_text = ("%s + this party form. Saved with the project and listed here again on File ▸ Open project." % route_txt) + (
			" Restored from a project saved before the full plan was kept: its party set-up and route came back, but per-stage overrides, layovers, animal choices and the trim were not saved with it and start at their defaults." if bool(j.get("restored", false)) else "")
		open_btn.pressed.connect(func(): _load_journey(i))
		jrow.add_child(open_btn)
		var ren_btn := Button.new()
		ren_btn.name = "JourneyRename"
		ren_btn.text = "✎"
		ren_btn.tooltip_text = "Rename this journey."
		ren_btn.pressed.connect(func(): _rename_journey(i))
		jrow.add_child(ren_btn)
		var del_btn := Button.new()
		del_btn.name = "JourneyDelete"
		del_btn.text = "×"
		del_btn.tooltip_text = "Forget this journey."
		del_btn.pressed.connect(func(): _delete_journey(i))
		jrow.add_child(del_btn)
	if not _journeys.is_empty():
		_build_departure_row()
		if _override_notice != "":
			DccWidgets.note(_left_route_section, _override_notice)
		_left_route_section.add_child(DccTheme.rule())
	if count == 0:
		return

	## F8 (owner 2026-11-21): every plotted route as a row -- open (select), rename, delete -- so the planner is
	## the overview the dropdown below never was. The same committed routes CIVIL > Routes & ways draws;
	## `route_set_name` / `route_delete` are the engine's own, nothing is mirrored.
	_left_route_section.add_child(DccTheme.label("PLOTTED ROUTES (%d)" % count, "text_dim", DccTheme.FS_MICRO))
	for i in count:
		var rr: Dictionary = bridge.route_get(i)
		var prow := HBoxContainer.new()
		prow.name = "RouteRow%d" % i
		prow.add_theme_constant_override("separation", 4)
		_left_route_section.add_child(prow)
		var sel := Button.new()
		sel.name = "RouteOpen"
		sel.text = "%s%s — %s" % ["● " if i == _route_index else "", RouteName.display(rr, i), DccUnits.format_thousands(float(rr.get("km", 0.0)))]
		sel.alignment = HORIZONTAL_ALIGNMENT_LEFT
		sel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		sel.clip_text = false
		sel.tooltip_text = "Plan this route."
		sel.pressed.connect(func(): _select_route(i))
		prow.add_child(sel)
		var rb := Button.new()
		rb.name = "RouteRename"
		rb.text = "✎"
		rb.tooltip_text = "Rename this route."
		rb.pressed.connect(func(): _rename_route(i))
		prow.add_child(rb)
		var xb2 := Button.new()
		xb2.name = "RouteDelete"
		xb2.text = "×"
		xb2.tooltip_text = "Delete this route (saved journeys keep their own copy of it)."
		xb2.pressed.connect(func(): _delete_route(i))
		prow.add_child(xb2)

	var labels: Array = []
	for i in count:
		var r: Dictionary = bridge.route_get(i)
		var km := float(r.get("km", 0.0))
		var mode := String(r.get("mode", "?"))
		var unreach := int(r.get("unreachable_legs", 0))
		var label_text := "%s — %s (%s)" % [RouteName.display(r, i), DccUnits.format_thousands(km), mode]
		if unreach > 0:
			label_text += "  [%d unreachable]" % unreach
		labels.append(label_text)
	if _route_index < 0 or _route_index >= count:
		_route_index = 0
	DccWidgets.choice(_left_route_section, "Committed route", labels, _route_index,
		func(i: int):
			_route_index = i
			_stage_overrides.clear()
			_layovers.clear()
			_resupply_accepted.clear()
			_resupply_declined.clear()
			_river_legs.clear()
			_river_declined.clear()
			_river_pick.clear()
			_selected_stage = 0
			_isolated_stage = -1
			_trim = Vector2(0.0, 1.0)
			_compute(),
		"The route's own points, distance and mode. \"save journey\" in the tool options bar names the route + party form together and adds it to the list above; that list travels in the project archive and comes back when the project is reopened.")

# -- Party form fields (shared field-binding vocabulary, matching journey_planner_window.gd's own convention) --

## Common tail of every party-form edit: rebuild the form first when the edit is structural (it changes which rows exist, e.g. Season, Weather), then recompute.
## Must not rebuild on a non-structural edit; that would destroy the focused control mid-typing.
func _plan_value_changed(structural: bool) -> void:
	if structural:
		_rebuild_party_form()
	_compute()

## Party-form number row bound to `_plan_values[key]`. `integer` stores an int (counts, days) rather than a float. Non-structural: it recomputes but does not rebuild the form.
func _number_field(parent: Control, label_text: String, key: String, minimum: float,
		maximum: float, step: float, integer: bool, tooltip: String = "") -> void:
	var v := float(_plan_values.get(key, 0.0))
	DccWidgets.number(parent, label_text, minimum, maximum, step, v,
		func(nv: float):
			_plan_values[key] = (int(nv) if integer else nv)
			_plan_value_changed(false),
		tooltip)

## Party-form checkbox row bound to `_plan_values[key]`. `structural` is true when the toggle changes which other rows exist and so forces a form rebuild.
func _toggle_field(parent: Control, label_text: String, key: String, structural: bool = false, tooltip: String = "") -> void:
	var v := bool(_plan_values.get(key, false))
	DccWidgets.toggle(parent, label_text, v,
		func(nv: bool):
			_plan_values[key] = nv
			_plan_value_changed(structural),
		tooltip)

## Party-form drop-down bound to `_plan_values[key]`. With `allow_auto`, item 0 is the Auto entry (stored as the empty string, meaning "let the engine pick") labelled by `_auto_label()`, and the OptionButton is registered in `_auto_obs` so the Auto labels can be refreshed after each compute without a rebuild. An unknown stored value falls back to item 0.
func _choice_field(parent: Control, label_text: String, key: String, opts: PackedStringArray,
		allow_auto: bool, structural: bool = false, tooltip: String = "") -> void:
	var labels: Array = []
	var raw: Array = []
	if allow_auto:
		labels.append(_auto_label(key))
		raw.append("")
	for o in opts:
		labels.append(String(o))
		raw.append(String(o))
	var current := String(_plan_values.get(key, ""))
	var idx: int = raw.find(current)
	if idx < 0:
		idx = 0
	var ob := DccWidgets.choice(parent, label_text, labels, idx,
		func(i: int):
			_plan_values[key] = raw[i]
			_plan_value_changed(structural),
		tooltip)
	if allow_auto:
		_auto_obs[key] = ob

## Like `_choice_field()` but for the route-condition vocabulary, grouped by land / river / sea and shown as `Category: option`. The selection is reported through `on_pick` with the raw option (or "" for Auto) instead of being written to `_plan_values`, because the caller decides whether it is journey-wide or a per-stage override. Registered in `_auto_obs` under `key` like every Auto field.
func _route_cond_field(parent: Control, label_text: String, key: String, current: String,
		on_pick: Callable, tooltip: String = "") -> void:
	var labels: Array = [_auto_label(key)]
	var raw: Array = [""]
	var conds: Dictionary = _options.get("route_cond", {})
	for cat in ["land", "river", "sea"]:
		var opts: PackedStringArray = conds.get(cat, PackedStringArray())
		for o in opts:
			labels.append("%s: %s" % [cat.capitalize(), String(o)])
			raw.append(String(o))
	var idx: int = raw.find(current)
	if idx < 0:
		idx = 0
	var ob := DccWidgets.choice(parent, label_text, labels, idx, func(i: int): on_pick.call(raw[i]), tooltip)
	_auto_obs[key] = ob

## JP-15 (`JOURNEY_PLANNER_SPEC.md` §5: "Auto-valued fields show `auto ·
## <resolved value>` so the resolved value is never hidden") -- already true
## for stage overrides via `_inherit_label` above; this is its party-form
## sibling. `"Auto"` alone when nothing has been computed yet, or when this
## field genuinely has no single resolved value to show (`weather_override`:
## `jp_weather_factor`'s auto is a continuous blend across every condition,
## not one chosen condition -- there is nothing honest to print).
func _auto_label(key: String) -> String:
	var resolved := _party_auto_resolved(key)
	return ("Auto · %s" % resolved) if resolved != "" else "Auto"

## The real resolved value behind one auto-valued party-form field, read from
## the last compute -- the party form is journey-wide, so this reads the
## first stage/leg carrying a real answer (a per-stage breakdown already
## exists, in the stage inspector's own `_inherit_label`). The fodder-ceiling
## note this once cited as the same convention no longer works that way --
## `_refresh_pack_range_note()` reads the party plan itself now, not a leg.
func _party_auto_resolved(key: String) -> String:
	if _last_result.is_empty() or not bool(_last_result.get("ok", false)):
		return ""
	var plan: Dictionary = _last_result.get("plan", {})
	match key:
		"rest_cadence":
			return String(plan.get("rest_basis", ""))
		"route_cond", "infra":
			var stages: Array = plan.get("stages", [])
			for st in stages:
				var v := String((st as Dictionary).get(key, ""))
				if v != "":
					return v
		"mount_animal":
			for r in plan.get("results", []):
				var land: Dictionary = (r as Dictionary).get("land", {})
				var mk := String(land.get("mount_key", ""))
				if mk != "":
					return mk
		"desert_water":
			for r in plan.get("results", []):
				var land: Dictionary = (r as Dictionary).get("land", {})
				if land.is_empty() or not bool(land.get("is_desert", false)) or not bool(land.get("desert_tier_auto", false)):
					continue
				var tier := String(land.get("desert_tier", ""))
				if tier != "":
					return tier
	return ""

## Cheap post-compute refresh for the party form's own "Auto" fields --
## relabels item 0 in place rather than calling `_rebuild_party_form()`,
## which would rebuild every SpinBox in the form and drop focus out of
## whichever one the party is mid-edit in (`_plan_value_changed`'s
## structural/non-structural split exists for exactly this reason).
func _refresh_auto_labels() -> void:
	for key in _auto_obs.keys():
		var ob: OptionButton = _auto_obs[key]
		if not is_instance_valid(ob) or ob.item_count == 0:
			continue
		ob.set_item_text(0, _auto_label(key))
	_refresh_pack_range_note()

## Tears down and rebuilds the whole left-dock party form from `_plan_values`.
## The first build of a session seeds `_plan_values` from the route-aware `jp_plan_for_route()` when a route is selected, else the route-blind default plan (the reference's `isNewPlan` gate: a re-entry never overwrites a party the user has edited). Never calls `_compute()`, so it cannot recurse with `_apply_result()`, and clears `_auto_obs` because the OptionButtons it held are freed here.
func _rebuild_party_form() -> void:
	if not _bound or _left_party_body == null:
		return
	for c in _left_party_body.get_children():
		_left_party_body.remove_child(c)
		c.queue_free()
	_auto_obs.clear()

	if _plan_values.is_empty():
		# `_jpEnsurePlan`, and only on a genuinely new plan -- which is the
		# reference's own `isNewPlan` gate, so re-entering the form never
		# overwrites a party the user has since edited. The route-aware
		# defaults (Sea Faring for a route the `mixed` cost grid took mostly
		# across open water, plus `jpAutoPickVessel`'s correction from the
		# route's real stages) when a route is selected; the route-blind
		# `jp_default_plan()` when none is, or on a binary without it.
		var seed_plan: Dictionary = _default_plan
		if _route_index >= 0:
			var rp: Dictionary = bridge.jp_plan_for_route(_route_index)
			if not rp.is_empty():
				seed_plan = rp
		for key in seed_plan.keys():
			if key != "party_fields" and key != "sea_journey":
				_plan_values[key] = seed_plan[key]

	# The Travel Library is edited in its own window (⇧L), which can be open
	# alongside this form, so the entry lists are re-read on every rebuild
	# rather than cached at bind time.
	_refresh_library()

	# -- Traveler --------------------------------------------------------------
	var traveler := DccWidgets.section(_left_party_body, "Party · Traveler")
	_number_field(traveler, "Group size", "group_size", 1.0, 100000.0, 1.0, true, "people")
	_choice_field(traveler, "Pace", "pace", _options.get("pace", PackedStringArray()), false)
	_number_field(traveler, "Hours/day (land)", "hours", 1.0, 16.0, 0.5, false)
	_number_field(traveler, "Trade cargo (kg)", "cargo_kg", 0.0, 500000.0, 10.0, false)
	_number_field(traveler, "Supplies carried (d)", "supply_days", 1.0, 90.0, 1.0, true)
	## JP-16. The wagon-equation ceiling, immediately under the control that
	## crosses it -- the reference's own placement (line 19657) and its own
	## reason: the threshold is knowable in advance and belongs beside the
	## control, not in a warning after the fact.
	_pack_range_label = DccWidgets.note(traveler, "")
	_refresh_pack_range_note()
	_toggle_field(traveler, "Carry food (off = live off the land)", "carry_food")
	_choice_field(traveler, "Grazing", "grazing", _options.get("grazing", PackedStringArray()), false)
	_choice_field(traveler, "Foraging", "foraging", _options.get("foraging", PackedStringArray()), false)

	# -- Season & weather --------------------------------------------------------
	var season := DccWidgets.section(_left_party_body, "Season & weather")
	_choice_field(season, "Season", "season", _options.get("season", PackedStringArray()), false, true)
	_choice_field(season, "Weather", "weather_override", _options.get("weather_override", PackedStringArray()), true, true,
		"Auto weighs every condition by the season's own odds for this route's biome.")
	_choice_field(season, "Rest days", "rest_cadence", _options.get("rest_cadence", PackedStringArray()), true, true,
		"Auto = the reference's own 1-in-5 default.")
	_toggle_field(season, "Season advances during the journey", "season_drift", true)

	# -- Carriage ------------------------------------------------------------
	var carriage := DccWidgets.section(_left_party_body, "Carriage")
	var mode_row := HBoxContainer.new()
	mode_row.add_theme_constant_override("separation", 4)
	var auto_btn := Button.new()
	auto_btn.text = "Auto"
	auto_btn.toggle_mode = true
	auto_btn.button_pressed = _carriage_auto
	auto_btn.focus_mode = Control.FOCUS_NONE
	var manual_btn := Button.new()
	manual_btn.text = "Manual"
	manual_btn.toggle_mode = true
	manual_btn.button_pressed = not _carriage_auto
	manual_btn.focus_mode = Control.FOCUS_NONE
	auto_btn.pressed.connect(func(): _carriage_auto = true; manual_btn.button_pressed = false; _rebuild_party_form(); _compute())
	manual_btn.pressed.connect(func(): _carriage_auto = false; auto_btn.button_pressed = false; _rebuild_party_form(); _compute())
	mode_row.add_child(auto_btn)
	mode_row.add_child(manual_btn)
	carriage.add_child(mode_row)
	if _carriage_auto:
		DccWidgets.note(carriage, _auto_carriage_note())

	# JP-10 / DECISIONS.md 7j: per-stage auto-pick. Separate from the
	# Auto/Manual pair above because it answers a different question -- that
	# one sizes ONE train for the whole route, this one re-tacks it stage by
	# stage where the ground rewards it.
	DccWidgets.toggle(carriage, "Re-pack per stage where it pays", _stage_auto,
		func(nv: bool):
			_stage_auto = nv
			_compute(),
		"jp_auto_stage_picks: measures each land stage's own best species, vehicle and land mode against that stage's terrain, and applies the swap when it beats the current setup by more than 10% -- or when it turns an impassable stage passable, where no percentage applies. Scales with group size and cargo, because every candidate is measured through the same jp_calc_land the stage itself uses. Never picks a mode the party lacks the animals for, and never overrules a per-stage field you set by hand.")
	if _stage_auto:
		DccWidgets.note(carriage, _stage_picks_note())

	_choice_field(carriage, "Transport", "transport", _options.get("transport", PackedStringArray()), false, true)
	var transport := String(_plan_values.get("transport", "Walking"))
	if transport == "Mounted Rider":
		_mount_field(carriage)
	if transport == "River Transport" or transport == "Sea Faring":
		_vessel_field(carriage)

	var animals := HBoxContainer.new()
	animals.add_theme_constant_override("separation", 4)
	_animal_pair(carriage, "Donkeys / Mules", "donkey", "mule")
	_animal_pair(carriage, "Camels / Horses", "camel", "horse")
	_animal_pair(carriage, "Carts / Wagons", "carts", "wagons")
	_animal_pair(carriage, "Travois / Sleds", "travois", "sleds")
	_toggle_field(carriage, "Auto-promote Walking → Baggage Train if overloaded", "auto_promote")

	_build_animal_definitions(carriage)

	# -- Route conditions --------------------------------------------------------
	var route_group := DccWidgets.section(_left_party_body, "Route conditions")
	_route_cond_field(route_group, "Road quality", "route_cond", String(_plan_values.get("route_cond", "")),
		func(v: String): _plan_values["route_cond"] = v; _plan_value_changed(false))
	_choice_field(route_group, "Infrastructure", "infra", _options.get("infra", PackedStringArray()), true)
	_choice_field(route_group, "Desert water", "desert_water", _options.get("desert_water", PackedStringArray()), true,
		false, "Auto measures the longest waterless run on this route and picks the matching tier.")
	_toggle_field(route_group, "Respect seasonal closures (winter passes)", "seasonal_closures", true)

	var footer := DccTheme.mono_label(
		"party set-ups live in Story ▸ Travel library…%s; apply or capture one from the tool options bar above" % DccMenus.travel_library_key_suffix(),
		"text_ghost", DccTheme.FS_TINY)
	footer.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var footer_pad := MarginContainer.new()
	footer_pad.add_theme_constant_override("margin_left", 14)
	footer_pad.add_theme_constant_override("margin_top", 8)
	footer_pad.add_theme_constant_override("margin_bottom", 8)
	footer_pad.add_child(footer)
	_left_party_body.add_child(footer_pad)

## JP-01. `jpAutoPickTransport`'s own outcome, in prose -- the reference's
## `auto.hint`. Every number here is the picker's own return
## (`jp_auto_transport_dict`), not a re-derivation in GDScript.
## What the per-stage picker actually changed, in the party form's own words.
## Every number here is `jp_compute`'s `stage_picks` -- nothing is recomputed
## on this side.
func _stage_picks_note() -> String:
	if not bool(_last_result.get("ok", false)):
		return "Compute a route to see what each stage would rather be carried by."
	var picks: Array = _last_result.get("stage_picks", [])
	if picks.is_empty():
		return "No stage is better off re-packed: every land stage is already within 10% of the best species, vehicle and mode available to this party on its own ground."
	var lines: Array[String] = []
	for p in picks:
		var d: Dictionary = p
		var changed: Array[String] = []
		if String(d.get("species", "")) != "":
			changed.append(String(d["species"]))
		if String(d.get("vehicle", "")) != "":
			changed.append(String(d["vehicle"]))
		if String(d.get("transport", "")) != "":
			changed.append(String(d["transport"]))
		var head := "Stage %d (%s): %s" % [int(d.get("stage", 0)) + 1, d.get("terrain", "?"), " + ".join(changed)]
		if bool(d.get("unblocks", false)):
			lines.append("%s -- was impassable, now %.0f %s/day. %s" % [
				head, DccUnits.to_unit(float(d.get("daily_km_after", 0.0))), DccUnits.suffix(),
				d.get("reason", "")])
		else:
			lines.append("%s -- %.0f -> %.0f %s/day (+%.0f%%). %s" % [
				head, DccUnits.to_unit(float(d.get("daily_km_before", 0.0))),
				DccUnits.to_unit(float(d.get("daily_km_after", 0.0))), DccUnits.suffix(),
				float(d.get("gain_pct", 0.0)), d.get("reason", "")])
	return "\n".join(lines)

## One explanatory sentence for the Carriage section, chosen by the `reason` the engine's auto-carriage pass returned in `_last_result.auto` (no_land_stages, not_a_land_mode, walking, walking_overloaded, mount, baggage_train).
## Reads the last compute, so it is generic help text until a route has been computed. Must report the infeasible-fodder case as a floor, not an answer.
func _auto_carriage_note() -> String:
	var auto: Dictionary = _last_result.get("auto", {})
	if auto.is_empty():
		return "Auto picks the transport, animal species and vehicle count for this route (jpAutoPickTransport: best animal for the route's terrain × biome, km-weighted). Compute a route to see the pick."
	var reason := String(auto.get("reason", ""))
	match reason:
		"no_land_stages":
			return "Auto has nothing to pick: this route has no land stage. A water leg picks its own vessel (jp_auto_stage_vessel)."
		"not_a_land_mode":
			return "Auto applies to Walking / Mounted Rider / Baggage Train. \"%s\" is a water mode, so the carriage counts below are left alone." % String(_plan_values.get("transport", ""))
		"walking":
			return "Walking: the party carries its own load — %s kg needed against %s kg of porter capacity, so no animals or vehicles are assigned." % [
				_fmt_thousands(float(auto.get("total_need", 0.0)), 0), _fmt_thousands(float(auto.get("porter_cap", 0.0)), 0)]
		"walking_overloaded":
			return "⚠ Walking, over capacity: %s kg needed against %s kg of porter capacity, and auto-promote is off — so animals and vehicles stay cleared rather than a pack train being invented. Turn on \"Auto-promote\" below, or reduce the load." % [
				_fmt_thousands(float(auto.get("total_need", 0.0)), 0), _fmt_thousands(float(auto.get("porter_cap", 0.0)), 0)]
		"mount":
			return "Mounted Rider on %s — %s" % [String(auto.get("species", "")), String(auto.get("why", ""))]
		"baggage_train":
			var head := "Baggage Train"
			if bool(auto.get("promoted", false)):
				head = "Promoted Walking → Baggage Train"
			var txt := "%s: %d × %s, %d cart(s), %d wagon(s) — %s" % [
				head, int(auto.get("count", 0)), String(auto.get("species", "")),
				int(auto.get("carts", 0)), int(auto.get("wagons", 0)), String(auto.get("why", ""))]
			if bool(auto.get("fodder_infeasible", false)):
				txt += "  ⚠ No animal count solves this trip: at this length one animal can no longer carry its own fodder, so every animal added makes the shortfall worse. The count shown is an honest floor (cargo + supplies), not an answer — shorten the trip, raise grazing, or resupply."
			return txt
	return "Auto ran but reported no outcome Cartalith understands (\"%s\")." % reason

## Row with two small spin boxes bound to `key_a` / `key_b`. They are read-only while `_carriage_auto` is on, because auto-carriage then owns those numbers. The 0..2000 range is a judgement ceiling for a UI spinner, not an engine limit.
func _animal_pair(parent: Control, label_text: String, key_a: String, key_b: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 24
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	## Same gap `dcc_widgets.gd::_row()` had -- clipped at a fixed width with
	## no ellipsis, unreachable by `phone_fit()`'s generalised pass (that walk
	## only trims a `SIZE_EXPAND` label; this one is sized by the constant
	## above instead). GUI_GAP_REGISTER.md's phone residue.
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	## Tablet: the label takes its own line above the two spin boxes. One line is
	## `ROW_LABEL_W` (132) + two 81 px spin boxes + separations = 312 px, wider than the
	## 320 px landscape dock (`DccTheme.W_DOCK_TABLET`) can hold once its margins are
	## taken, and the dock would otherwise grow past its declared width
	## (`_ds03fit_probe`). Desktop and phone keep the one-line row unchanged.
	var stacked: VBoxContainer = null
	if DccTheme.is_tablet():
		stacked = VBoxContainer.new()
		stacked.add_theme_constant_override("separation", 2)
		l.custom_minimum_size.x = 0
		stacked.add_child(l)
	else:
		row.add_child(l)
	for key in [key_a, key_b]:
		var sb := SpinBox.new()
		## `DccWidgets.style_spin()` -- the paint `number()` applies, without
		## `number()`'s row. These four sit inside custom rows (a checkbox beside
		## the field) that the factory's own shape cannot express, so they never
		## reached it and took the stale project theme instead: measured at 81x29
		## on a `#f4f2ee` ground beside the 170x24 `#eceae4` chips their siblings
		## draw. Alignment was already right, so this is ground, height and
		## radius only.
		DccWidgets.style_spin(sb)
		sb.min_value = 0
		sb.max_value = 2000
		sb.step = 1
		sb.value = float(_plan_values.get(key, 0.0))
		sb.editable = not _carriage_auto
		sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		sb.value_changed.connect(func(v: float): _plan_values[key] = int(v); _plan_value_changed(false))
		row.add_child(sb)
	if stacked != null:
		stacked.add_child(row)
		parent.add_child(stacked)
	else:
		parent.add_child(row)

# =============================================== Travel Library wiring (TL-01) ====
#
# `TRAVEL_LIBRARY_SPEC.md` §1's own promise -- "everything defined here becomes
# a selectable option in the planner's party form" -- and gap-register rows
# JP-02/IN-06. Three controls read the live library rather than `jp_options()`'s
# built-in vocabulary: the per-species animal-definition pickers, the Mount
# picker, and the Vessel picker.
#
# The boundary, and where it is stated: only the four built-in party-form
# species (donkey/mule/camel/horse) have a `JpParty` slot, so an animal entry
# is offerable only if it *resolves* to one of them -- its own `species_key`
# (every stock species entry, and any custom duplicate of one) or the one its
# "Substitutes for" chain reaches. `tl_list("animal")`'s `species_slot` key is
# that resolution, computed engine-side by
# `travel_bridge::TravelLibrary::animal_species_slot`; nothing here re-derives
# it. Entries that resolve to no slot -- the stock Ox/Yak/Reindeer, and every
# from-blank custom animal until its owner fills "Substitutes for" in -- are
# named in `_unslotted_note()` with the fix, rather than silently omitted.
#
# Vessels and vehicles remain data-only engine-side (no resolver equivalent to
# the animal one exists for `jp_ship_stats`/`jp_capacity`'s constants), so the
# Vessel picker lists every library vessel but leaves the ones with no engine
# counterpart *disabled with the reason on the item*, which is where a user
# actually hits the limit.

## The four species with a `JpParty` slot, in display order. Fixed by the engine's party struct (no generic animal-count map), so the Travel Library can only substitute into these.
const _SPECIES := ["donkey", "mule", "camel", "horse"]
## Display names for `_SPECIES`, keyed by the engine's lower-case species key.
const _SPECIES_LABEL := {"donkey": "Donkey", "mule": "Mule", "camel": "Camel", "horse": "Horse"}

## Re-reads the Travel Library's animal and vessel lists (the library is edited in its own window and may change while this form is open) and repairs `_animal_entries` so every species points at a live entry, defaulting to its stock entry, which the engine reads as "no override".
func _refresh_library() -> void:
	_library_animals = bridge.tl_list("animal") if bridge != null else []
	_library_vessels = bridge.tl_list("vessel") if bridge != null else []
	# Seed (and repair) the per-species selection: each species defaults to
	# its own stock entry, which `animal_overrides_selected` reads as "no
	# override" -- so an untouched form computes exactly what it always did.
	for species in _SPECIES:
		var current := String(_animal_entries.get(species, ""))
		if current != "" and _library_row(_library_animals, current).size() > 0:
			continue
		_animal_entries[species] = _stock_entry_id(species)

## Finds the row with `id` in a `tl_list` result; returns an empty Dictionary when absent (callers test `.size() > 0`).
func _library_row(rows: Array, id: String) -> Dictionary:
	for r in rows:
		if String((r as Dictionary).get("id", "")) == id:
			return r
	return {}

## Id of the built-in (origin `stock`) animal entry occupying `species`, or "" when the library has none.
func _stock_entry_id(species: String) -> String:
	for r in _library_animals:
		var row: Dictionary = r
		if String(row.get("origin", "")) == "stock" and String(row.get("species_slot", "")) == species:
			return String(row.get("id", ""))
	return ""

## Every animal entry that may occupy `species`, in the library's own list
## order (stock first, then custom in add order).
func _slot_candidates(species: String) -> Array:
	var out: Array = []
	for r in _library_animals:
		var row: Dictionary = r
		if String(row.get("species_slot", "")) == species:
			out.append(row)
	return out

## One entry's dropdown label. The `· custom` tag is `2b`'s own mono
## `custom · edited …` treatment, cut to the part that is true here (no edit
## timestamps exist in this port); `⚠` carries §4's validation state through.
func _entry_label(row: Dictionary) -> String:
	var text := String(row.get("name", ""))
	if String(row.get("origin", "")) == "custom":
		text += "  · custom"
	match String(row.get("validation_state", "ok")):
		"incomplete":
			text += "  ⚠"
		"conflicting":
			text += "  ⚠⚠"
	return text

## The four per-species definition pickers. Rendered whether or not any
## custom entry exists: the row is where a user learns the choice is theirs.
func _build_animal_definitions(parent: Control) -> void:
	parent.add_child(DccTheme.rule())
	var head := DccTheme.mono_label("ANIMAL DEFINITIONS · TRAVEL LIBRARY", "text_faint", DccTheme.FS_MICRO, 2)
	## Tablet only: 341 px on one line, wider than the 320 px landscape dock
	## (`DccTheme.W_DOCK_TABLET`). Wrapping collapses its minimum to the longest word.
	if DccTheme.is_tablet():
		head.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	parent.add_child(head)
	for species in _SPECIES:
		_animal_entry_field(parent, species)
	var note := _unslotted_note()
	if note != "":
		DccWidgets.note(parent, note)

## One species' Travel Library definition picker, listing `_slot_candidates()`. A custom pick is tinted with the accent colour. Changing it is structural (the form rebuilds and recomputes) because the entry's own capacity, speed and fodder feed the plan.
func _animal_entry_field(parent: Control, species: String) -> void:
	var candidates := _slot_candidates(species)
	var labels: Array = []
	var ids: Array = []
	for row in candidates:
		labels.append(_entry_label(row))
		ids.append(String((row as Dictionary).get("id", "")))
	if labels.is_empty():
		# Only reachable if the stock entry for this species was somehow
		# absent; say so rather than drawing an empty control.
		DccWidgets.note(parent, "%s: no Travel Library definition available." % _SPECIES_LABEL[species])
		return
	var current := String(_animal_entries.get(species, ""))
	var idx: int = ids.find(current)
	if idx < 0:
		idx = 0
	var ob := DccWidgets.choice(parent, _SPECIES_LABEL[species], labels, idx,
		func(i: int):
			_animal_entries[species] = ids[i]
			_plan_value_changed(true),
		"Which Travel Library definition this species' capacity, speed, fodder, water and terrain table come from. A stock entry means the built-in figures; a custom one re-plans the journey from its own.")
	ob.custom_minimum_size.y = 22
	if String(_library_row(_library_animals, current).get("origin", "")) == "custom":
		ob.add_theme_color_override("font_color", DccTheme.c("accent"))

## The honest boundary, stated where a user meets it: every custom animal
## that cannot be offered at all, by name, with the one edit that fixes it.
func _unslotted_note() -> String:
	var names: Array[String] = []
	for r in _library_animals:
		var row: Dictionary = r
		if String(row.get("species_slot", "")) != "":
			continue
		if String(row.get("origin", "")) != "custom":
			continue
		names.append(String(row.get("name", "")))
	if names.is_empty():
		return ""
	return ("Not offerable: %s. A party has four fixed species slots (donkey, mule, camel, horse), so a wholly new species has nowhere to sit. Set \"Substitutes for\" on it (Story ▸ Travel library…%s) to the id of the built-in species it stands in for — it then occupies that slot with its own capacity, speed, fodder, water and terrain table. Seasonal physiology and desert food/water multipliers still come from the substituted species: the Travel library has no fields for either." % [", ".join(names), DccMenus.travel_library_key_suffix()])

## Mount picker, library-backed. Selecting a custom entry sets both the
## engine's `mount_animal` species key AND that species' definition slot --
## the same two facts one choice implies.
func _mount_field(parent: Control) -> void:
	var labels: Array = [_auto_label("mount_animal")]
	var species_of: Array = [""]
	var ids: Array = [""]
	for species in _SPECIES:
		for r in _slot_candidates(species):
			var row: Dictionary = r
			if not bool(row.get("usable_as_mount", false)):
				continue
			labels.append("%s  ›  %s" % [_SPECIES_LABEL[species], _entry_label(row)])
			species_of.append(species)
			ids.append(String(row.get("id", "")))
	var current_species := String(_plan_values.get("mount_animal", ""))
	var current_id := String(_animal_entries.get(current_species, ""))
	var idx := 0
	for i in ids.size():
		if String(species_of[i]) == current_species and String(ids[i]) == current_id:
			idx = i
			break
	var ob := DccWidgets.choice(parent, "Mount", labels, idx,
		func(i: int):
			_plan_values["mount_animal"] = species_of[i]
			if String(species_of[i]) != "":
				_animal_entries[species_of[i]] = ids[i]
			_plan_value_changed(true),
		"Only consulted when the party carries no donkeys/mules/camels/horses of its own. Entries are the Travel Library's own mount-capable definitions (those marked usable as a mount).")
	_auto_obs["mount_animal"] = ob

## Every vessel `jp_compute` will accept for `plan.vessel`: the built-in
## roster plus every Travel Library definition the vessel resolver can turn
## into `ShipStats`. Used by this picker and by the stage inspector's own
## per-stage Vessel override, so both offer the same set.
##
## IN-06's remainder, closed: a library vessel reaches the engine through
## `TravelLibrary::vessel_overrides` -> `travel_library::vessel_resolver_fn`
## -> `JpVesselResolver`, the exact sibling of the animal resolver. Only an
## entry still missing one of its four numeric fields stays out, because the
## resolver declines an incomplete definition rather than shipping a hull
## with a zero hold.
func _vessel_names() -> Array:
	var out: Array = []
	for n in (_options.get("vessel", PackedStringArray()) as PackedStringArray):
		out.append(String(n))
	for r in _library_vessels:
		var row: Dictionary = r
		var vessel_name := String(row.get("name", ""))
		if vessel_name != "" and not out.has(vessel_name) and String(row.get("validation_state", "")) == "ok":
			out.append(vessel_name)
	return out

## Vessel picker: every library vessel plus any engine hull the library lacks. An entry is selectable when the engine knows its name or its library definition is complete (`validation_state == ok`); otherwise it is shown "— incomplete" and disabled, so the limit is visible where the user hits it. Selecting writes the vessel *name* to `plan.vessel`.
func _vessel_field(parent: Control) -> void:
	var engine_names: PackedStringArray = _options.get("vessel", PackedStringArray())
	var labels: Array = []
	var names: Array = []
	var live: Array = []
	for r in _library_vessels:
		var row: Dictionary = r
		var vessel_name := String(row.get("name", ""))
		var complete := String(row.get("validation_state", "")) == "ok"
		var hooked := engine_names.has(vessel_name) or complete
		labels.append(_entry_label(row) if hooked else "%s  — incomplete" % _entry_label(row))
		names.append(vessel_name)
		live.append(hooked)
	# Any engine vessel with no library row at all still has to be reachable.
	for n in engine_names:
		if not names.has(String(n)):
			labels.append(String(n))
			names.append(String(n))
			live.append(true)
	var current := String(_plan_values.get("vessel", ""))
	var idx: int = names.find(current)
	if idx < 0:
		idx = 0
	## The eleven built-in hulls are backed by `jp_ship_stats`.
	var ob := DccWidgets.choice(parent, "Vessel", labels, idx,
		func(i: int):
			if not bool(live[i]):
				return
			_plan_values["vessel"] = String(names[i])
			_plan_value_changed(false),
		"Every vessel here drives the real water calculation: the eleven built-in hulls, and any Travel Library definition through the vessel resolver (its speed, hold, crew and water rating). An entry still missing one of those four fields is disabled — the resolver declines an incomplete definition rather than sailing a hull with a zero hold. One limit worth knowing: the Travel library has no per-water-type blacklist field, so a custom vessel is constrained by its mode and water rating only, never by a named water type the way \"River Barge cannot navigate River with Rapids\" is.")
	for i in live.size():
		if not bool(live[i]):
			ob.set_item_disabled(i, true)

## JP-16. `_jpPackRange`'s own ceiling advisory (reference line 19657, the
## v1.49 fix), attached to the supplies field per `JOURNEY_PLANNER_SPEC.md`
## §5 -- now computed by `cartalith_civ::jp_pack_range` through the
## `jp_pack_range` binding rather than approximated here.
##
## **What this replaces, and why the replacement is not cosmetic.** Until
## 2026-08-26 this function read the last compute's own land-leg `capacity
## .fodder` and reported "roughly N day(s) as configured" -- which restated
## the *current* supply setting and never stated the **ceiling**. That is
## precisely the pre-v1.48 behaviour the reference wrote `_jpPackRange` to
## end (`PARITY_AUDIT.md` §23 F13, the owner's own report: *"250kg of cargo
## now necessitates roughly 213 mules"*). The engine function had been
## ported and golden-tested since milestone 6 and was called by nothing.
##
## Three states, all the reference's own: full grazing (no ceiling exists),
## under the ceiling, and past it -- the last coloured `warn`, because
## beyond it no pack-train size works at all.
func _refresh_pack_range_note() -> void:
	if _pack_range_label == null or not is_instance_valid(_pack_range_label):
		return
	var pr := _pack_range()
	if pr.is_empty() or not bool(pr.get("ok", false)):
		## No pack animal in the party -- the reference's own `return null`.
		## There is no fodder ceiling without an animal carrying its own fodder.
		_pack_range_label.text = ""
		_pack_range_label.visible = false
		return
	_pack_range_label.visible = true
	var species := String(pr.get("label", "animal")).to_lower()
	if bool(pr.get("unlimited", false)):
		_pack_range_label.text = "Full grazing — the %ss feed themselves on route, so no carry-duration ceiling applies." % species
		_pack_range_label.add_theme_color_override("font_color", DccTheme.c("text_ghost"))
		return
	var ratio := float(pr.get("ratio", 0.0))
	var max_days := float(pr.get("max_days", 0.0))
	var text := "A %s can carry at most ~%.0f days of its own fodder at this grazing setting — past that its whole load is its own food." % [species, max_days]
	var token := "text_ghost"
	if ratio >= 1.0:
		token = "warn"
		text = "%s %s Beyond this no pack-train size works: shorten the carry, graze more, or resupply at a stop." % [DccIcons.SYMBOLS["warn_tri"], text]
	elif ratio >= 0.7:
		token = "stale"
		text += " You are close to that ceiling."
	_pack_range_label.text = text
	_pack_range_label.add_theme_color_override("font_color", DccTheme.c(token))

## `jp_pack_range(plan, has_desert)`. Pure and world-free, so it answers
## before a route is committed and before `generate()` -- which is the whole
## point of the v1.49 fix. `has_desert` comes off the last computed journey
## when there is one (the reference reads it off the finished plan for the
## same reason: a desert crossing changes what an animal eats); `false`
## otherwise, which is the reference's own value when `_jpPlan` throws.
func _pack_range() -> Dictionary:
	if not _bound:
		return {}
	var plan: Dictionary = _last_result.get("plan", {}) if bool(_last_result.get("ok", false)) else {}
	## Through the bridge, not around it. `EngineBridge.jp_pack_range()` performs
	## the same `has_method` probe this used to do inline -- and additionally
	## records the miss in `missing_bindings()`, which is the shell's staleness
	## fingerprint. A call site that reaches `world_gen` directly is invisible to
	## it, so a stale binary looks healthy from the one place that reports on it.
	return bridge.jp_pack_range(_plan_values, bool(plan.get("has_desert", false)))

# =========================================================== Compute path ====

## Runs the engine for the current route and party and refreshes every view.
## With no bound bindings or no route it stores an empty result and still calls `_apply_result()`, so each view shows its empty state instead of stale numbers. The request comes from `_plan_request()`.
func _compute() -> void:
	if not _bound or _route_index < 0:
		_last_result = {}
		_apply_result()
		return
	var request: Dictionary = _plan_request()
	request["route"] = _route_index
	## Ruling EU item 3: ask for the river stretches along the route. Sent by
	## the compute only, never saved with the plan (`_plan_request()`).
	request["river_offers"] = true
	## The declined stretches, by key: the engine does not offer them again and
	## they no longer take one of its measured slots. Sent by the compute only,
	## like `river_offers`; never saved with the plan.
	if not _river_declined.is_empty():
		request["river_declined"] = PackedStringArray(_river_declined.keys())
	_last_result = bridge.jp_compute(request)
	_apply_result()

## Everything about the plan the engine needs, as `jp_compute`'s request
## vocabulary, minus the route. **The one builder** behind `_compute()` and
## `_save_journey()` (Ruling AR): the plan a journey is saved with is
## literally the request the planner computed its dates from, so the two
## cannot drift, and a field the planner gains is saved the moment it is sent.
## Optional keys are omitted when empty/default, exactly as `_compute()` has
## always sent them (an untrimmed request carries no `trim`).
func _plan_request() -> Dictionary:
	var request: Dictionary = {"plan": _plan_values.duplicate(true)}
	if _carriage_auto:
		request["auto_carriage"] = true
	if _stage_auto:
		request["auto_stage"] = true
	if _trim.x > 0.0 or _trim.y < 1.0:
		request["trim"] = _trim
	if not _animal_entries.is_empty():
		request["animal_entries"] = _animal_entries.duplicate()
	if not _stage_overrides.is_empty():
		var ov: Dictionary = {}
		for idx in _stage_overrides:
			ov[idx] = (_stage_overrides[idx] as Dictionary).duplicate(true)
		request["stage_overrides"] = ov
	if not _layovers.is_empty():
		request["layovers"] = _layovers.duplicate(true)
	if not _resupply_accepted.is_empty():
		request["resupply_accepted"] = _resupply_accepted.duplicate(true)
	if not _river_legs.is_empty():
		request["river_legs"] = _river_legs.duplicate(true)
	return request

## The carriage keys `jpAutoPickTransport` mutates on the plan -- the exact
## set the reference's `_jpSyncAssetInputs` (line 19632) writes back into the
## form's own disabled inputs.
const _AUTO_CARRIAGE_KEYS := ["donkey", "mule", "camel", "horse",
	"carts", "wagons", "travois", "sleds", "transport", "mount_animal"]

## `_jpRunAuto` mutates the plan; the form has to show what it picked, or the
## Auto counts stay at whatever Manual last set (which is exactly the gap the
## old "toggling Auto only disables editing them" note disclosed). Writes the
## picked values back into `_plan_values` and rebuilds the form when the
## picker *promoted* the transport, matching the reference's own
## `if(auto&&auto.promoted) structural=true`.
func _sync_auto_carriage() -> bool:
	if not _carriage_auto:
		return false
	var auto: Dictionary = _last_result.get("auto", {})
	if auto.is_empty() or not bool(auto.get("ok", false)):
		return false
	var picked: Dictionary = auto.get("plan", {})
	for key in _AUTO_CARRIAGE_KEYS:
		if picked.has(key):
			_plan_values[key] = picked[key]
	return bool(auto.get("promoted", false))

## Fans one compute result out to every view: map, profile, stops, inspector, matrix, timeline band, auto labels, phone refit and the right-dock Journey section.
## Order matters: `_sync_auto_carriage()` runs first and may rebuild the party form (Walking promoted to Baggage Train changes the rows); the form rebuild does not recompute, so this cannot recurse. Clamps `_selected_stage` to the new stage count.
func _apply_result() -> void:
	var plan: Dictionary = {}
	if bool(_last_result.get("ok", false)):
		plan = _last_result.get("plan", {})
	if _sync_auto_carriage():
		# Walking -> Baggage Train changes which rows the form shows, so it
		# has to be a rebuild rather than a relabel. `_rebuild_party_form()`
		# does not recompute, so this cannot recurse.
		_rebuild_party_form()
	var stages: Array = plan.get("stages", [])
	if _selected_stage >= stages.size():
		_selected_stage = maxi(0, stages.size() - 1)

	_rebuild_route_map(plan)
	_refresh_route_map_layer_texture()
	_rebuild_profile(plan)
	_rebuild_stops(plan)
	_rebuild_inspector(plan)
	_rebuild_matrix(plan)
	_rebuild_timeline_band(plan)
	_refresh_auto_labels()
	_phone_refit()   ## PH-12: five of those six rebuilt from fresh nodes.
	_refresh_side()
	## OUTSTANDING_WORK.md §2.7, found 2026-09-13 by the wf53 verifier: PLAN's
	## phone sheet subtitle ("journey · <from> → <to>") went stale on a new
	## plan. `_refresh_phone_sheet_header()` used to run only from the two call
	## sites that fire at runtime -- `_pick_phone_tab()` (a tab press) and
	## `_refresh_viewport_context()` (world/seed signals); a third call site,
	## inside `_build_phone_tool_sheet()`, only fires at construction time and
	## never on recompute -- and neither of the two runtime ones fires when a
	## plan is RECOMPUTED while PLAN is already the open tab (a different route
	## picked, a party-form field edited, `refresh_units()`'s repaint).
	## `_apply_result()` is where every one of those converges -- `_compute()`
	## and `refresh_units()` both end here -- so this is the one hook that
	## covers all of them, not just the route-picker case the row's own report
	## happened to hit. Self-guarded (`_refresh_phone_sheet_header()` returns at
	## once when the phone sheet header does not exist; otherwise it re-writes
	## both labels idempotently even when `_phone_tab != "plan"`), so it is
	## harmless -- not a literal no-op, just idempotent -- on desktop and on
	## every other tab. (The residual this comment used to record --
	## `_on_stage_clicked()` isolating a stage never reaching `_apply_result()`,
	## so the header's TITLE half, "PLAN · STAGE n", went stale -- is closed by
	## its own guarded call to `app._refresh_phone_sheet_header()`, added where
	## `_on_stage_clicked()` actually changes `_isolated_stage`, same shape as
	## this one.)
	if app != null:
		app._refresh_phone_sheet_header()

## Phone sheet header support: `dcc_shell.gd::_refresh_phone_sheet_header()`'s
## PLAN branch, wired 2026-09-13 to close the gap that function's own doc
## comment named -- "`journey_planner_view.gd` exposes no public accessor for
## the selected journey's endpoint names" (gate S2, this lane's file this
## batch).
##
## Mirrors the canvas's own `titles.plan` (`AND:1466`,
## `s.planView==='stage'?'PLAN · STAGE '+(s.plan.sel+1):'PLAN'`): `stage` is
## `_isolated_stage` (1-based when isolated, this file's existing field --
## isolating ONE stage IS `planView==='stage'`, there is no separate flag for
## it), and `from`/`to` are the committed route's own endpoint names --
## `plan.stops`' first and last entries, the exact array `_rebuild_stops()`
## already reads to label every stop chip on the centre panel.
##
## **Both halves of the pair fall back to the literal word "journey"** when
## there are fewer than two resolved stops to name (no committed route yet,
## or one whose stops have not resolved) -- this file's own existing
## convention for an unnamed thing (`_refresh_route_choice()`:
## `String(j.get("name", "journey"))`), and specifically NOT "" or "?": the
## caller checks for exactly this sentinel to decide whether to fall through
## to `PHONE_TABS`' static "PLAN" / "Journey planner" instead of printing a
## made-up pair.
func phone_header_info() -> Dictionary:
	var plan: Dictionary = _last_result.get("plan", {}) \
		if bool(_last_result.get("ok", false)) else {}
	var stops: Array = plan.get("stops", [])
	if stops.size() < 2:
		return {"stage": -1, "from": "journey", "to": "journey"}
	return {
		"stage": (_isolated_stage + 1) if _isolated_stage >= 0 else -1,
		"from": String((stops[0] as Dictionary).get("name", "journey")),
		"to": String((stops[stops.size() - 1] as Dictionary).get("name", "journey")),
	}

## Redraw every readout after `Preferences ▸ Units` changed, without asking the
## engine for anything.
##
## `menus.gd::_on_units_choice()`'s own comment states the shell's rule --
## *"every readout picks it up through `DccUnits` on its own next read"* -- and
## names `viewport_host.gd`'s scale bar as the one exception, because it has no
## event of its own to ride a unit change in on and so is called directly.
## **This view is a second such surface and this is its entry point.** While
## JOURNEY is armed the left panel, centre panel, stage matrix, inspector and
## right-dock section are all standing text that nothing repaints until the
## next `_compute()`; a user who switches units with the planner open would
## otherwise watch a converted scale bar sit beside an unconverted journey.
##
## **Not yet called from anywhere.** The one-line call belongs in
## `menus.gd::_on_units_choice()` beside the `refresh_scale_bar()` it already
## makes, and `menus.gd` is not this change's file to edit -- reported rather
## than reached into. Measured in the same edit, from the project root:
## `grep -rn "\.refresh_units()" --include=*.gd .` returns **four hits, all four
## in `_jpunits_probe.gd`** -- nothing in the shell calls it yet. A plain
## `grep -rn refresh_units` looks busier than that and is misleading: four of
## its hits are `menus.gd`'s `_refresh_units_menu`, a **different, pre-existing
## symbol** that ticks the Units popup's own radio checkmarks and touches no
## readout. Do not read those four as the wiring.
##
## Costs one full rebuild and no `jp_compute` -- `_apply_result()` re-reads the
## cached `_last_result`, so this is a repaint, not a recomputation.
func refresh_units() -> void:
	_refresh_route_choice()
	_apply_result()

## Stage bands as fractions of total route km (real: `stages[i].km`, cumulative)
## and the elevation sparkline as `plan.profile`'s own 0-1 normalised samples
## -- one per route point, sharing the route map's own polyline in index
## space (`the_assembled_world_actually_drives_jp_plan`'s own test: "one
## elevation sample per route point").
func _rebuild_profile(plan: Dictionary) -> void:
	var stages: Array = plan.get("stages", [])
	var results: Array = plan.get("results", [])
	var profile: PackedFloat64Array = plan.get("profile", PackedFloat64Array())
	_profile.profile = profile
	var total_km := float(plan.get("km", 0.0))
	var bands: Array = []
	if total_km > 0.0:
		var cum := 0.0
		for i in stages.size():
			var s: Dictionary = stages[i]
			var r: Dictionary = results[i] if i < results.size() else {}
			var km := float(s.get("km", 0.0))
			var start := cum / total_km
			cum += km
			var end := cum / total_km
			var lr := 0.0
			if r.has("land"):
				lr = float((r["land"] as Dictionary).get("load_ratio", 0.0))
			elif r.has("water"):
				lr = float((r["water"] as Dictionary).get("load_ratio", 0.0))
			var label_text := "%d" % (i + 1)
			if bool(r.get("blocked", false)):
				label_text += " %s" % DccIcons.SYMBOLS["blocked"]
			elif String(s.get("cat", "land")) != "land":
				label_text += " · %s" % String(s.get("cat", ""))
			bands.append({
				"start": start, "end": end, "cat": String(s.get("cat", "land")),
				"blocked": bool(r.get("blocked", false)), "warn": lr > 0.9, "label": label_text,
			})
	_profile.bands = bands
	_profile.selected_idx = _selected_stage
	_profile.isolated_idx = _isolated_stage
	_profile.trim = _trim
	_profile.queue_redraw()

## JP-13 (`JOURNEY_PLANNER_SPEC.md` §2: "Timeline bar carries the journey
## calendar: one band per day, coloured travel / water / weather hold /
## rest-layover") -- `app.timeline_row` sat visible and empty in INFRA while
## JOURNEY was armed (`GUI_GAP_REGISTER.md` JP-13, §11: "the one place in the
## shell showing an empty region with no explanation"). Lives in
## `app.timeline_row`, not `_center_panel`, because that container belongs to
## `DccShell`/`DccApp`, not this file -- see this file's own class doc for
## why every other region this view takes over is reached the same
## read-only way.
## **`app.timeline_row` is the one container in this shell that no fit walk
## reaches**, and everything this file puts in it therefore drew at native
## device resolution. `DccShell::_on_phone_node_added()` fits only descendants
## of `left_dock`/`right_dock`; `_do_phone_refit()` above fits only
## `_center_panel`; `DccShell.tablet_fit()` has exactly one call site
## (`dcc_shell.gd`'s `tool_options_row`). The strip is a sibling of both docks
## under `shell`/`chrome`, so it is outside all three, and unlike a `Window` it
## has no `content_scale_factor` either -- the same hole `_build_center_panel()`
## records for the centre panel, in the one region that file does not own.
##
## Measured 2026-09-06, windowed, `--force-touch`, `_phonesweep_probe.tscn`:
## the empty-state label below drew **10.0 physical px** on 14 of 23 screens at
## 1440x3168 (`phone=true`, `phone_scale` 3.495) and 19 of 23 at 1080x2400
## (2.622) -- 33 of the 34 sub-11 px label measurements the whole sweep found.
##
## Two scalings, both copied rather than invented:
##
## - **Density**: `role_px("fs_timeline")` is `[10, 13]`, and it is what
##   `app.gd` -- the *other* filler of this same row -- already uses for all
##   nine of its own strip labels. Identical to the `FS_TINY` this replaced on
##   pointer (both 10), so the desktop strip is unchanged.
## - **Phone**: `round(px * phone_scale())`, which is `phone_fit()`'s own
##   expression for a font size, applied here because the walk cannot reach
##   this subtree. Font sizes and `custom_minimum_size` only -- exactly what
##   that walk scales, so a container separation is left alone here for the
##   same reason it is left alone there.
##
## `role_px()` is not enough on its own: `is_tablet()` is `_touch and not
## _phone_mode`, so it answers the pointer half of every pair on a handset.
func _tl_fs(px: int) -> int:
	if app != null and app.has_method("is_phone") and app.is_phone():
		return maxi(1, int(round(px * app.phone_scale())))
	return px

## The `custom_minimum_size` half of `_tl_fs()`, for the marks laid beside that
## type: a 7 px legend swatch or an 8 px band next to 35 px of glyph is the
## mismatch this pass exists to avoid, one axis over.
func _tl_px(px: float) -> float:
	if app != null and app.has_method("is_phone") and app.is_phone():
		return round(px * app.phone_scale())
	return px

## Fills `app.timeline_row` with the JP-13 day-band strip and legend while Journey owns that row.
## Segments are real per-stage `days`, then one combined rest+layover block, then resupply days; "weather hold" is never drawn because the engine reports no discrete weather-hold count. The row's metrics are reset to (8, 0), this band's own box, since the last filler wins.
func _rebuild_timeline_band(plan: Dictionary) -> void:
	if not _bound or app == null:
		return
	## PC-8: the window form draws the band in the window's own row and never borrows the main window's
	## `timeline_row`, so the strip there keeps its own content and JP-13's hand-back has nothing to do.
	var row: HBoxContainer = _window.timeline_slot if _window != null else app.timeline_row
	if row == null:
		return
	## The band is the fourth filler of `app.timeline_row`, and since 2026-09-05
	## the strip's height and vertical padding are set by whichever filler ran
	## last (`DccShell.set_timeline_metrics()`, for §3.7's two different
	## boxes). The collapsed desktop strip pins `--sbH - 2` and zero vertical
	## padding; this band is neither of §3.7's forms, so it takes the box
	## `_build_timeline()` builds -- `8px var(--pad)`, auto height -- the same
	## one it had before that pair existed.
	if _window == null:
		app.set_timeline_metrics(8, 0)
	for c in row.get_children():
		row.remove_child(c)
		c.queue_free()
	_timeline_view = null

	if _route_index < 0:
		row.add_child(DccTheme.mono_label(
			"no committed route selected", "text_ghost",
			_tl_fs(DccTheme.role_px("fs_timeline"))))
		return
	var total_days := float(plan.get("total_days", -1.0))
	if plan.is_empty() or total_days < 0.0:
		var reason := "journey blocked -- no calendar to show" if not plan.is_empty() else "no result yet"
		row.add_child(DccTheme.mono_label(reason, "block" if not plan.is_empty() else "text_ghost", _tl_fs(DccTheme.role_px("fs_timeline"))))
		return

	## Real segments only: `results[i].days` per stage (land -> accent, water
	## and river -> the water token) plus one trailing block for
	## `rest_days + layover_days` combined (`text_dim`). Combined, not
	## interleaved, because the engine's own model already treats rest and
	## layover as calendar time laid on top of travel rather than assigned to
	## specific days (`JpJourneyPlan::days`'s own doc comment, v1.52: "rest
	## days and layovers are calendar time laid on top") -- a trailing block
	## is not an approximation of something more precise the data could give,
	## it is what "laid on top" means. "Weather hold" is never drawn: `jp_plan`
	## carries no discrete weather-hold day count anywhere -- weather is
	## `jp_weather_factor`'s continuous per-leg speed multiplier, already
	## folded into each stage's own `days` below -- the legend still names it
	## (per the spec and the mockup's own legend), with a tooltip stating why
	## no segment is ever lit for it rather than silently dropping one of the
	## spec's four categories.
	var stages: Array = plan.get("stages", [])
	var results: Array = plan.get("results", [])
	var segments: Array = []
	for i in stages.size():
		var s: Dictionary = stages[i]
		var r: Dictionary = results[i] if i < results.size() else {}
		var d := float(r.get("days", 0.0))
		if d <= 0.0:
			continue
		var cat := String(s.get("cat", "land"))
		segments.append({"days": d, "token": "water" if cat != "land" else "accent"})
	var rest_layover := float(plan.get("rest_days", 0)) + float(plan.get("layover_days", 0))
	if rest_layover > 0.0:
		segments.append({"days": rest_layover, "token": "text_dim"})
	## Ruling BS: accepted resupply stops are calendar time laid on top too.
	var resupply_days := float(plan.get("resupply_stop_days", 0.0))
	if resupply_days > 0.0:
		segments.append({"days": resupply_days, "token": "text"})

	row.add_child(DccTheme.mono_label("day 1", "text_faint", _tl_fs(DccTheme.role_px("fs_timeline"))))
	_timeline_view = _TimelineBandView.new()
	_timeline_view.segments = segments
	_timeline_view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_timeline_view.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_timeline_view.custom_minimum_size = Vector2(0, _tl_px(8.0))
	row.add_child(_timeline_view)
	row.add_child(DccTheme.mono_label("day %d" % int(roundf(total_days)), "text_faint", _tl_fs(DccTheme.role_px("fs_timeline"))))

	var legend := HBoxContainer.new()
	legend.add_theme_constant_override("separation", 10)
	_timeline_legend_item(legend, "accent", "travel")
	_timeline_legend_item(legend, "water", "water")
	var wx := _timeline_legend_item(legend, "block", "weather hold")
	## `jp_plan` reports no discrete weather-hold day count.
	wx.tooltip_text = "There's no separate weather-hold day count -- weather is a continuous per-leg speed multiplier, already folded into each stage's own travel days to the left. Never lit."
	_timeline_legend_item(legend, "text_dim", "rest / layover")
	if resupply_days > 0.0:
		_timeline_legend_item(legend, "text", "resupply")
	row.add_child(legend)

## One legend entry for the timeline band: a coloured swatch (colour token `token`) and a caption. Returns the row so callers can attach a tooltip.
func _timeline_legend_item(parent: Control, token: String, label_text: String) -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 4)
	var sw := ColorRect.new()
	sw.custom_minimum_size = Vector2(_tl_px(7.0), _tl_px(7.0))
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	sw.color = DccTheme.c(token)
	row.add_child(sw)
	## **`fs_dock_header` is borrowed for its PAIR, not for its name**, and that
	## is worth stating because a legend caption is not a dock header.
	## `ROLE` holds exactly one `[9, N]` row and this is it: 9 on pointer, which
	## is byte-identical to the bare `FS_MICRO` this caption drew before, and 11
	## on tablet, which is the legibility floor itself.
	##
	## The alternative -- keeping bare `FS_MICRO`, which is what `app.gd` does
	## for this row's own sub-marks -- was measured and rejected rather than
	## assumed: `_jptlfs_probe.tscn -- --tablet --force-touch` read all four of
	## these captions at **9 px** while the `fs_timeline` labels beside them had
	## moved to 13. That 4-step gap is not the 1-step gap the desktop draws, so
	## leaving it would have been this pass creating a mismatch on the density it
	## was not looking at -- `MISTAKES.md`'s "check the other density before
	## naming one", and its re-base row: the *relationship* is what a moved token
	## leaves unverified, not just the value.
	row.add_child(DccTheme.mono_label(label_text, "text_ghost",
		_tl_fs(DccTheme.role_px("fs_dock_header"))))
	parent.add_child(row)
	return row

# ============================================================ Center panel ====

## Phone (§13) -- PH-12.
##
## Journey is the one screen in this pass that is **not** a `Window`: it swaps
## the whole domain region in place (this file's own header). Half of it is
## therefore already covered -- `_left_panel` hangs off `app.left_dock_body`,
## and `DccShell::_on_phone_node_added()` phone-fits every dock descendant; the
## results panel goes through `right_dock.gd`, same thing. What is NOT covered
## is this centre panel: it is parented to `app.viewport_content`, which the
## dock walker deliberately does not touch, so every one of its constants was
## drawn at native device resolution.
##
## And unlike a `Window`, it has no `content_scale_factor` to lean on -- there
## is no sub-viewport here, so an authored pixel in the main viewport really is
## one physical pixel. That is why `phone_fit()` is called with
## `app.phone_scale()` rather than the `1.0` every window in this pass uses:
## the compositor has applied nothing, so the walk has to apply everything.
##
## Two compositions do not survive the scale and are answered here instead:
## the route map's 196 dp totals column beside it, and the 642 dp stage matrix
## beside the stage inspector. Both stack.
##
## **PH-16, found and fixed 2026-09-03: every fixed-height row below was
## scaled twice.** This function used to be `_pp(px)`, a local
## "authored px -> physical px" helper (`px * app.phone_scale()`) that
## `_build_center_panel()` called when setting `map_row_pad` / `map_row` /
## `_route_map_wrap` / `profile_wrap` / `profile_head` / `stops_wrap`'s
## `custom_minimum_size.y` -- pre-scaling them before they ever joined the
## tree. `_do_phone_refit()` below then calls `phone_fit(_center_panel,
## app.phone_scale())`, whose own walk (`DccShell.phone_fit()`) multiplies
## every `Control.custom_minimum_size` it finds by that same `unit` -- with no
## way to tell a value it is seeing for the first time from one this file had
## already scaled. Every row this file pre-scaled therefore left the panel at
## `phone_scale()^2` its intended height rather than `phone_scale()` -- on the
## `GUI_GAP_REGISTER.md` §50 handset that is 236 dp rendering at ~1 623
## physical px instead of ~619, which is where the
## measured "1 434 px of nothing, the map hidden behind it" came from: the
## inflated map row alone consumed most of the screen, pushing the profile
## spine, the stops strip, the stage inspector and the stage matrix below the
## bottom of the framebuffer.
##
## The rest of this file's own phone pattern (`tool_options_row`,
## `dcc_widgets.gd`'s row/slider/action factories) never pre-scales: every
## caller authors desktop-pixel constants and leaves ALL of the scaling to the
## one `phone_fit()` walk. `_build_center_panel()` now follows the same rule
## -- its six fixed heights are the bare authored ints (236, 150, 22, 32) --
## so `phone_fit()`'s single pass is the only multiplication that happens, and
## the composition above (the map needing "a height of its own... so the
## numbers under it still read") renders at the size it was designed for.
var _phone := false

## PH-12: `app.viewport_content` is outside `DccShell._on_phone_node_added()`'s
## dock walk, so nothing fits this subtree unless this file asks. Every one of
## the centre panel's regions -- totals, profile, stops, inspector, matrix -- is
## cleared and rebuilt on each `_compute()`, so the ask is deferred and repeated
## rather than one-shot; `phone_fit()` is idempotent by meta-flag, so a repeat
## costs one visit per already-sized control.
##
## `app.phone_scale()`, not `1.0`: there is no content-scaled sub-viewport here.
## See `_build_center_panel()`'s own header.
func _phone_refit() -> void:
	if _phone and _center_panel != null:
		_do_phone_refit.call_deferred()

## Deferred body of `_phone_refit()`: applies `app.phone_fit()` to the centre panel at the current phone scale. Guarded with `is_instance_valid` because it runs a frame later and the panel may have been freed.
func _do_phone_refit() -> void:
	if _phone and is_instance_valid(_center_panel):
		app.phone_fit(_center_panel, app.phone_scale())
		_fit_center_to_chrome()

## Phone only: the centre panel stops under the app bar and above the bottom nav, the timeline and the gesture inset
## (`phone_content_insets()["top"]`, `phone_nav_reserve()`), instead of filling `viewport_content`, which runs under both:
## the matrix's last stage row was drawn below the bottom nav (6T pass 2026-12-13, `f16_bottom_strip_crop`). The tool
## sheet is not reserved: it is dragged over the panel by design. Re-run on `phone_insets_changed` (rotation, the timeline
## shown or hidden). Must never move the panel off the phone.
func _fit_center_to_chrome() -> void:
	if not _phone or not is_instance_valid(_center_panel):
		return
	_center_panel.offset_top = float(app.phone_content_insets()["top"])
	_center_panel.offset_bottom = -app.phone_nav_reserve()

## `clip_text` + `OVERRUN_TRIM_ELLIPSIS` on a Label, **phone only**, with an
## explicit authored-px floor. Returned for chaining.
##
## Three properties, and all three are load-bearing:
##
## - The pair `clip_text` / `OVERRUN_TRIM_ELLIPSIS` is what stops a hard cut
##   with no sign anything was lost (the `GUI_GAP_REGISTER.md` phone residue
##   `dcc_widgets.gd::_row()` now fixes for every dock row).
## - It is also what collapses `Label.get_minimum_size().x` to **1**, which is
##   why `stops_outer` stops setting a 1 314 px minimum on a 1 080 px screen.
## - And that collapse is exactly why `min_w` is not optional. `stops_outer` is
##   an `HBoxContainer` whose middle child (`stops_clip`) is `SIZE_EXPAND_FILL`,
##   so a non-expanding sibling is laid out at its minimum -- 1 -- and vanishes.
##   Measured: applying only the first two properties took `No stops on this
##   route.` off the screen and *raised* the blank-row count by 25.
##
## Phone-gated because desktop never had the problem: a 1 684 px dock fits both
## labels at natural width, and a floor there would ellipsise text that used to
## read in full. `phone_fit()` multiplies `custom_minimum_size` by
## `phone_scale()` on its single walk, so the number here is authored px like
## every other constant in this panel (`_build_center_panel()`'s own header).
func _ellipsised(l: Label, min_w: int) -> Label:
	if not _phone:
		return l
	l.clip_text = true
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	l.custom_minimum_size.x = min_w
	return l

## Builds the whole centre column once: route map with its layer button, totals, stops strip, terrain profile, stage inspector and stage matrix, each in its own opaque panel row.
## All heights here are authored desktop pixels; `phone_fit()` scales them once afterwards, so they must not be pre-scaled (PH-16). The map backdrop, LOD sprites and line layer are siblings in tree order rather than using z_index (reason in the body). When `_bound` is false it draws only a note.
func _build_center_panel() -> void:
	_phone = app != null and app.has_method("is_phone") and app.is_phone()
	_center_panel = Control.new()
	_center_panel.set_anchors_preset(Control.PRESET_FULL_RECT)
	app.viewport_content.add_child(_center_panel)
	if _phone:
		app.phone_insets_changed.connect(_fit_center_to_chrome)

	if not _bound:
		var note := DccTheme.label(
			"The journey planner is not available in this version of Cartalith.",
			"text_ghost", DccTheme.FS_SMALL)
		note.set_anchors_preset(Control.PRESET_CENTER)
		_center_panel.add_child(note)
		return

	var col := VBoxContainer.new()
	col.set_anchors_preset(Control.PRESET_FULL_RECT)
	col.add_theme_constant_override("separation", 0)
	_center_panel.add_child(col)

	# -- Route map row (236px) --------------------------------------------------
	## PH-12/PH-16: every fixed height in this panel is *authored* desktop
	## pixels, left un-scaled here -- exactly like `tool_options_row`'s own
	## constants (`dcc_shell.gd`'s `set_tool_options()` header). `phone_fit()`
	## is what multiplies it by `phone_scale()`, once, from `_do_phone_refit()`
	## below; pre-scaling it here too was PH-16 (this function's own header).
	## 236 authored px becomes ~619 physical px at that handset's measured
	## `phone_scale` of **2.621**, about 11 mm of a 165 mm screen, for the
	## panel's principal view.
	##
	## *2.748 was this comment's figure until 2026-09-03. It predates
	## `dcc_theme.gd`'s 393 -> 412 `PHONE_REF_SHORT` rebase, which dropped the
	## scale at 1080 to 2.621 — the value this file's own probe prints. A
	## verifier caught the two disagreeing.*
	var map_row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	map_row.custom_minimum_size.y = 236
	map_row.add_theme_constant_override("separation", 0)
	var map_row_pad := PanelContainer.new()
	map_row_pad.custom_minimum_size.y = 236
	map_row_pad.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"bottom": 1}))
	map_row_pad.add_child(map_row)
	col.add_child(map_row_pad)

	## Three stacked layers, tree order not z_index -- `ViewportHost` itself
	## never needs z_index for exactly this kind of stack (`map_view` then
	## `_lod_layer` then `overlay`, three siblings added in draw order): a
	## CHILD always draws after its own PARENT's `_draw()`, but a negative
	## `z_index` to push behind a PARENT bleeds into comparisons against
	## ancestors too and can land behind an opaque panel background several
	## levels up -- found live, not guessed, when the LOD tiles this wrap
	## exists for went fully invisible under exactly that.
	_route_map_wrap = Control.new()
	_route_map_wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_route_map_wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	if _phone:
		## Stacked, the map needs a height of its own or the totals column takes
		## the row; 60% of the band, so the numbers under it still read. Bare
		## authored px -- see the "Route map row" comment above.
		_route_map_wrap.custom_minimum_size.y = 150
	map_row.add_child(_route_map_wrap)

	_route_map = _RouteMapView.new()
	_route_map.set_anchors_preset(Control.PRESET_FULL_RECT)
	## `scale_factor` -- see that field's own doc. Gated on `_phone` rather
	## than assigned unconditionally so desktop/tablet keep the class default
	## (1.0) exactly, the same guard every other `phone_scale()` read in this
	## file already uses.
	if _phone:
		_route_map.scale_factor = app.phone_scale()
	_route_map_wrap.add_child(_route_map)

	_route_line = _RouteLineLayer.new()
	_route_line.backdrop = _route_map
	_route_line.set_anchors_preset(Control.PRESET_FULL_RECT)
	_route_line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_route_map_wrap.add_child(_route_line)

	_build_route_map_layer_button()

	var totals_panel := PanelContainer.new()
	if not _phone:
		totals_panel.custom_minimum_size.x = 196
	totals_panel.add_theme_stylebox_override("panel", DccTheme.panel("panel_alt", {"left": 1}))
	map_row.add_child(totals_panel)
	var totals_col := VBoxContainer.new()
	totals_col.add_theme_constant_override("separation", 0)
	totals_panel.add_child(totals_col)
	DccWidgets.section(totals_col, "Route totals")   ## Adds the header + an empty body to totals_col; the body is discarded, `_totals_body` below is what this file actually fills.
	_totals_body = VBoxContainer.new()
	_totals_body.add_theme_constant_override("separation", 4)
	var totals_body_pad := MarginContainer.new()
	totals_body_pad.add_theme_constant_override("margin_left", 11)
	totals_body_pad.add_theme_constant_override("margin_right", 11)
	totals_body_pad.add_child(_totals_body)
	totals_col.add_child(totals_body_pad)

	# -- Terrain profile row (150px) --------------------------------------------
	var profile_wrap := PanelContainer.new()
	profile_wrap.custom_minimum_size.y = 150
	profile_wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"bottom": 1}))
	col.add_child(profile_wrap)
	var profile_col := VBoxContainer.new()
	profile_col.add_theme_constant_override("separation", 0)
	profile_wrap.add_child(profile_col)
	var profile_head := HBoxContainer.new()
	profile_head.custom_minimum_size.y = 22
	var head_pad := MarginContainer.new()
	head_pad.add_theme_constant_override("margin_left", 12)
	head_pad.add_child(profile_head)
	profile_col.add_child(head_pad)
	profile_head.add_child(DccTheme.mono_label("PROFILE · STAGE SELECTOR", "text_dim", DccTheme.FS_HEADER, 2, true))
	profile_head.add_child(DccTheme.label("  click a band to inspect · ⌥ click isolates", "text_ghost", DccTheme.FS_MICRO))

	_profile = _ProfileView.new()
	_profile.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_profile.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_profile.stage_clicked.connect(_on_stage_clicked)
	_profile.trim_dragged.connect(_on_trim_dragged)
	profile_col.add_child(_profile)

	# -- Stops strip (32px) ------------------------------------------------------
	var stops_wrap := PanelContainer.new()
	stops_wrap.custom_minimum_size.y = 32
	stops_wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"bottom": 1}))
	col.add_child(stops_wrap)
	var stops_outer := HBoxContainer.new()
	stops_outer.add_theme_constant_override("separation", 14)
	var stops_pad := MarginContainer.new()
	stops_pad.add_theme_constant_override("margin_left", 12)
	stops_pad.add_theme_constant_override("margin_right", 12)
	stops_pad.add_child(stops_outer)
	stops_wrap.add_child(stops_pad)
	## Both fixed labels on this row ellipsise. A `Label` with neither
	## `clip_text` nor an overrun behaviour reports its whole text width as its
	## minimum size, and `stops_outer` is the second of the two nodes measured
	## dragging the centre panel past the screen (`min_w = 1314` against a
	## 1080 px handset; `inspector_scroll` above was the other). The chip row
	## between them was already contained by `stops_clip` below -- these two
	## were not, and a clipped label with no ellipsis is separately the
	## `GUI_GAP_REGISTER.md` phone residue `dcc_widgets.gd::_row()` now fixes
	## for every dock row.
	stops_outer.add_child(_ellipsised(
		DccTheme.mono_label("STOPS · LAYOVER DAYS", "text_dim", DccTheme.FS_HEADER, 2, true), 150))
	# The chip row goes inside a plain `Control`, not straight into the
	# HBox. Measured 2026-08-23 on a real 1684 px-wide session: a 34-stop
	# route's chips (a settlement name at natural width plus a 60 px SpinBox
	# each) report a combined minimum width of ~7 400 px, and because a
	# Container propagates its children's minimum size upward with nothing
	# clipping it, **the whole centre column was being stretched to 7 417 px
	# inside its 748 px parent** — pushing the route map, the profile spine,
	# the inspector and the matrix mostly off-screen. A physical mouse could
	# reach only the first two of fourteen stage bands, which silently capped
	# the spine's own click-to-select and ⌥-isolate (both long shipped) as
	# well as this pass's ⇧-drag trim.
	#
	# A plain `Control` reports only its OWN `custom_minimum_size`, so the
	# propagation stops here while the row still receives the real width and
	# lays its chips across the distance axis exactly as designed; anything
	# that genuinely does not fit is clipped rather than shoving the layout.
	var stops_clip := Control.new()
	stops_clip.clip_contents = true
	stops_clip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stops_clip.size_flags_vertical = Control.SIZE_EXPAND_FILL
	stops_outer.add_child(stops_clip)
	_stops_row = HBoxContainer.new()
	_stops_row.add_theme_constant_override("separation", 8)
	_stops_row.set_anchors_preset(Control.PRESET_FULL_RECT)
	stops_clip.add_child(_stops_row)
	_stops_note = _ellipsised(DccTheme.mono_label("", "text_ghost", DccTheme.FS_TINY), 105)
	stops_outer.add_child(_stops_note)

	# -- Lower area: inspector + matrix -------------------------------------------
	## PH-12: the stage inspector beside a 642 dp stage matrix is 642 physical px
	## of a 1440 px screen for one of two panes, at authored type. Stacked, the
	## matrix keeps its own horizontal scroll (it is genuinely wide) and the
	## inspector gets the full width.
	var lower: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	lower.size_flags_vertical = Control.SIZE_EXPAND_FILL
	lower.add_theme_constant_override("separation", 0)
	col.add_child(lower)

	var inspector_wrap := PanelContainer.new()
	inspector_wrap.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inspector_wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"right": 1}))
	lower.add_child(inspector_wrap)
	var inspector_scroll := ScrollContainer.new()
	## **Phone: AUTO, not DISABLED, and that is not cosmetic.** A
	## `ScrollContainer` folds its child's minimum size into its own along any
	## axis whose scrolling is DISABLED, so the inspector's widest row set the
	## minimum width of every ancestor up to `col` -- which Godot then clamps
	## `_center_panel` up to, `PRESET_FULL_RECT` or not. Measured 2026-09-03 at
	## 1080x2400 with a route committed: `inspector_scroll` reported
	## `min_w = 1436` and `_route_map_wrap` laid out **1437 px wide on a 1080 px
	## screen** -- 357 px of the centre panel, the route map's right third
	## included, off the right edge with no scrollbar anywhere to reach it.
	## `phone_menu.gd::_note_row()`'s own comment records this exact trap ("a
	## `Label` reports its full text width as its minimum size ... inside a
	## `ScrollContainer` whose horizontal scrolling is disabled"), and
	## `stops_clip` below is this file's own second instance of it.
	##
	## AUTO stops the propagation and offers a scrollbar when a row genuinely
	## does not fit, so every field stays reachable instead of being clipped
	## off-screen. Desktop keeps DISABLED, because a horizontal scrollbar in a
	## docked pane would be a regression, not a fix.
	##
	## **Two corrections, both from `_jpinsw_probe.gd` on 2026-09-06.** First,
	## the sentence that stood here -- "a 1 684 px dock never triggered it" --
	## was wrong: DISABLED was folding the inspector's own minimum in on desktop
	## too, `inspector_scroll` measuring 585 px against a 405 px pane. Second,
	## AUTO is now a **guard rather than a live scrollbar**: the two rows that
	## demanded 1 396 and 1 265 px are `HFlowContainer`s as of the same date
	## (see `_rebuild_inspector()`). Across three seeds x three stages each --
	## nine samples, two of which land on a blocked stage, which draws a
	## `BLOCKED:` row and no footer -- `_inspector_body` measures **733-826**
	## and **0** nodes exceed the 1 080 px screen in any of them (25 nodes
	## walked, 20 on a blocked stage). It stays AUTO because a longer biome or
	## terrain name in
	## the stage header -- the widest remaining row, 709-802 and content-driven
	## -- can still reach the edge, and this is the containment for that.
	inspector_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO \
		if _phone else ScrollContainer.SCROLL_MODE_DISABLED
	inspector_wrap.add_child(inspector_scroll)
	_inspector_body = VBoxContainer.new()
	_inspector_body.add_theme_constant_override("separation", 0)
	_inspector_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inspector_scroll.add_child(_inspector_body)

	var matrix_wrap := PanelContainer.new()
	if _phone:
		matrix_wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	else:
		matrix_wrap.custom_minimum_size.x = 642
	lower.add_child(matrix_wrap)
	var matrix_scroll := ScrollContainer.new()
	matrix_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	matrix_wrap.add_child(matrix_scroll)
	_matrix_body = VBoxContainer.new()
	_matrix_body.add_theme_constant_override("separation", 0)
	_matrix_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	matrix_scroll.add_child(_matrix_body)

# -- Route map + totals ---------------------------------------------------------

## The route-map backdrop's own layer picker. Default is `"map"` -- the real
## rendered terrain (`EngineBridge.color_texture()`, the same colour +
## hillshade texture `ViewportHost.refresh()` puts in `map_view`), which is
## what "a cutout of the map" meant in the first place. The other options are
## `debug_texture()`'s field rasters -- the same ones the main map's Layers
## popover (`layers_popover.gd`) offers, reduced to the four that actually
## bear on whether a route is viable (what the ground is, what water is near,
## what lives there, the shape of the land) -- plus None, the plain
## background this view had before any of this existed. Not a second copy of
## `LayersPopover`: six rows fit a plain `PopupMenu`, styled the same way this
## file already styles `mode_ob`/`pace_ob`'s option-button popups
## (`DccWidgets.style_popup`), with no need for a whole second `PopupPanel`
## class.
##
## `"map"` alone gets `ViewportHost`'s own deep-zoom LOD tiles
## (`_RouteMapView.set_backdrop`'s own doc explains why the other five
## can't) -- the same shader that composites them onto `color_texture()`.
const LOD_TILE_SHADER := preload("res://shell/lod_tile.gdshader")
## The LOD tile fetch targets THIS resolution on the crop's SHORTER world
## axis -- `_sync_lod()` takes `maxf()` of the two px-per-cell ratios, so it
## is the shorter axis that lands on exactly this figure and the longer one
## that gets proportionally more. Not the panel's own on-screen size:
## `_RouteMapView._sync_lod()`'s
## own doc explains why: the panel is ~230 px tall, but the engine can
## synthesize far more than that, and capping the fetch at display size
## would throw away real detail the world already has just because the
## widget showing it is small. Sprites still land on-screen through the
## panel's own `_fit()`, unchanged -- this only changes how much source
## detail feeds that downscale.
const ROUTE_MAP_CAPTURE_PX := 2048.0
## Route-map backdrop choices, in popup order. The id is also the popup item id, so index == id. "map" is the rendered terrain, "off" the plain panel, the rest are `EngineBridge.debug_texture()` ids.
const _ROUTE_MAP_LAYER_IDS := ["map", "water", "bclass", "cterrain", "wildlife", "off"]
## Popup captions for `_ROUTE_MAP_LAYER_IDS`.
const _ROUTE_MAP_LAYER_LABELS := {
	"map": "Map", "off": "None", "water": "Water", "bclass": "Biome",
	"cterrain": "Terrain", "wildlife": "Wildlife",
}

## Builds the backdrop-layer button (top-right of the route map) and its popup. Icon-only and flat on desktop; on phone it is floored to `PHONE_TAP_MIN` square because it is a finger target (measurement in the body).
func _build_route_map_layer_button() -> void:
	_route_map_layer_btn = Button.new()
	_route_map_layer_btn.flat = true
	_route_map_layer_btn.focus_mode = Control.FOCUS_NONE
	_route_map_layer_btn.icon = DccIcons.get_icon("layers", 15)
	_route_map_layer_btn.tooltip_text = "Route map background — what the cutout under the line shows."
	## Icon-only, so `icon_alignment`'s `LEFT` default hangs the glyph off the
	## left edge of its own hit box -- `ViewportHost`'s own `_layers_btn` (the
	## same widget, same icon) carries the OnePlus 6T history that found this.
	_route_map_layer_btn.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	## **Phone: a 44 dp square, because this is a finger target.** Measured on a
	## 1080-wide handset composition, where `phone_scale` is 2.621: **35 x 115**
	## physical px once `phone_fit()` has run -- 13 dp wide against a 44 dp
	## floor -- and 35 x 27 before it runs, which is the state the planner sits
	## in until it is first opened. The height was already floored; the width
	## never was, and that is what shipped. `_route_map_layer_popup.popup()` has
	## exactly one caller, this button's own `pressed`, so it is the only way to
	## change the route map's backdrop on a phone -- not one of the
	## popup-opening controls `_phonechrome_probe.gd` exempts from the floor.
	##
	## `phone_fit()`'s own `BaseButton` floor does not reach it, and the reason
	## is worth stating: it raises `custom_minimum_size.y` unconditionally but
	## `.x` only `if min_size.x > 0.0`, so an icon-only button that declares no
	## width keeps whatever narrow minimum the theme gave it. Declaring a width
	## here is what satisfies that condition; both axes then land on the floor.
	##
	## **44, not 115.** Authored desktop px, like every other constant in this
	## panel (`_build_center_panel()`'s PH-16 header): the one
	## `phone_fit(_center_panel, phone_scale())` walk multiplies
	## `custom_minimum_size` by `phone_scale()`, and pre-scaling here is the
	## double-multiplication PH-16 exists to prevent. Measured: 44 -> 115 px,
	## the same figure `_phonechrome_probe.gd`'s own `_pscale(44)` floor prints.
	##
	## The glyph is *not* part of that walk -- `phone_fit()` re-rasterises icons
	## only for `TOOL_GLYPH_META` buttons -- so flooring the box alone would
	## leave a 15 px mark adrift in a 115 px cell, which is the fault
	## `_phone_fit_tool_button()` was written for. Re-rasterised rather than
	## stretched, at the same `round(15 * scale)` `ViewportHost._apply_touch_
	## scale()` uses for this same widget with this same glyph.
	if _phone:
		_route_map_layer_btn.custom_minimum_size = Vector2(
			DccTheme.PHONE_TAP_MIN, DccTheme.PHONE_TAP_MIN)
		_route_map_layer_btn.icon = DccIcons.get_icon("layers",
			maxi(1, int(round(15.0 * app.phone_scale()))))
	## Anchored to the panel's top-right, growing LEFT and DOWN off that
	## corner. `position = Vector2(-26, 6)` + `size = Vector2(20, 20)` (what
	## this was) does NOT survive: a `Control` is clamped up to its combined
	## minimum size, and this themed icon button's is 35 x 27 -- so the rect
	## grew rightwards from a 20-wide assumption and hung 9 px off the panel's
	## right edge. Measured live, not guessed. `grow_horizontal` is the same
	## lever `dcc_shell.gd` uses for exactly this ("picks which edge stays put
	## while it grows"), which makes the inset exact whatever the theme says
	## the button's minimum is -- and on a phone that minimum is the 44 dp
	## square set just above (115 px), not the desktop 35 x 27.
	_route_map_layer_btn.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	_route_map_layer_btn.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_route_map_layer_btn.grow_vertical = Control.GROW_DIRECTION_END
	_route_map_layer_btn.offset_right = -6
	_route_map_layer_btn.offset_top = 6
	## On the wrap, not `_route_map` -- `_route_map`/`_route_line` are two
	## siblings under it now (see `_build_center_panel()`'s own comment), and
	## the button has to sit above both regardless of which one currently
	## draws a cutout under it.
	_route_map_wrap.add_child(_route_map_layer_btn)

	## A child of `app`, not of the button -- `app.gd`'s own `layers_popover`
	## does the same (`add_child(layers_popover)` on the app root), and a
	## `Popup`/`Window` node's placement in the tree is about lifetime, not
	## visual parenting, so it belongs beside every other top-level popup
	## rather than nested inside this panel's own layout.
	_route_map_layer_popup = PopupMenu.new()
	DccWidgets.style_popup(_route_map_layer_popup)
	_route_map_layer_popup.id_pressed.connect(_on_route_map_layer_picked)
	app.add_child(_route_map_layer_popup)
	_route_map_layer_btn.pressed.connect(func():
		_rebuild_route_map_layer_popup()
		var pos := _route_map_layer_btn.global_position + Vector2(0, _route_map_layer_btn.size.y)
		_route_map_layer_popup.position = Vector2i(pos)
		_route_map_layer_popup.popup())

## Rebuilt on every open rather than held, matching `LayersPopover.rebuild()`:
## `available` can change between opens (a route drawn, then a save loaded
## over it) and re-reading `debug_layers()` is the only honest way to know.
func _rebuild_route_map_layer_popup() -> void:
	_route_map_layer_popup.clear()
	var flat := {}
	for g in bridge.debug_layers():
		for it in (g as Dictionary).get("items", []):
			var item: Dictionary = it
			flat[String(item.get("id", ""))] = item
	for i in _ROUTE_MAP_LAYER_IDS.size():
		var id: String = _ROUTE_MAP_LAYER_IDS[i]
		var label: String = String(_ROUTE_MAP_LAYER_LABELS[id])
		_route_map_layer_popup.add_radio_check_item(label, i)
		var idx := i   ## Items are added in `_ROUTE_MAP_LAYER_IDS` order with id == i, so index == id.
		_route_map_layer_popup.set_item_checked(idx, id == _route_map_layer_id)
		if id == "off":
			_route_map_layer_popup.set_item_tooltip(idx, "The plain background this view always had.")
			continue
		if id == "map":
			_route_map_layer_popup.set_item_tooltip(idx, "The rendered terrain — the same colour and hillshade texture the main map shows.")
			_route_map_layer_popup.set_item_disabled(idx, not bridge.has_world)
			continue
		var item: Dictionary = flat.get(id, {})
		var available: bool = bool(item.get("available", true))
		_route_map_layer_popup.set_item_disabled(idx, not available)
		_route_map_layer_popup.set_item_tooltip(idx, String(item.get("hint", "")))

## Popup handler: stores the chosen layer id and refetches its texture. Ignores an out-of-range id.
func _on_route_map_layer_picked(id_index: int) -> void:
	if id_index < 0 or id_index >= _ROUTE_MAP_LAYER_IDS.size():
		return
	_route_map_layer_id = _ROUTE_MAP_LAYER_IDS[id_index]
	_layer_tex_fresh = false
	_refresh_route_map_layer_texture()

## Re-fetches the current layer id's texture and redraws. Called on a manual
## pick, and also from `_apply_result()` -- a plan recompute can follow a
## regenerate, and `color_texture()`/`debug_texture()` build fresh off
## whatever world is live, so a texture fetched before that regenerate would
## otherwise sit stale (wrong, not crashing) until the next manual pick.
func _refresh_route_map_layer_texture() -> void:
	## F6 (owner finding 2026-11-21, "slow, eating processing time"): `color_texture()` renders the
	## WHOLE world (about 1.2 s at 2048 x 1311, measured by `_feng1_probe.gd`) and `_compute()` ran it
	## on every plan edit. It is now fetched once per change of the layer or the world
	## (`_layer_tex_fresh`, cleared by the bridge signals connected in `setup()` and by a layer pick).
	if _layer_tex_fresh:
		return
	var id := _route_map_layer_id
	var tex: Texture2D = null
	if id == "off":
		pass
	elif id == "map":
		tex = bridge.color_texture()
	else:
		## `debug_texture()`'s own contract: null for an unknown id or a view
		## this world has no input for -- exactly "no cutout", so no branch is
		## needed here for the disabled case.
		tex = bridge.debug_texture(id)
	## LOD tiling only for "map" -- `set_backdrop`'s own doc says why the
	## other four fields (and the flat base raster all six fall back to)
	## can't use it.
	_route_map.set_backdrop(tex, id == "map", bridge)
	## The halo pass `_route_line` draws is gated on `backdrop.map_texture !=
	## null`, which just changed.
	_route_line.queue_redraw()
	## After the fetch: building the colour texture emits `color_texture_rebuilt`, which cleared the flag.
	_layer_tex_fresh = true

## Pushes the current route, its stage segments, settlement stops and resupply marks into the map views, then rebuilds the totals block (distance, land/water split, ascent, high point, stages, settlements, mean speed).
## `world_bounds` is set before the no-route early-out because the no-route case is exactly what consumes it. Must always redraw both `_route_map` and `_route_line`.
func _rebuild_route_map(plan: Dictionary) -> void:
	for c in _totals_body.get_children():
		_totals_body.remove_child(c)
		c.queue_free()

	## Set before the no-route early-out below, because the no-route case is
	## exactly the one that consumes it -- `_RouteMapView.world_bounds`'s own
	## doc carries the measurement. `Rect2()` whenever there is no world, which
	## `_draw_world_crop()` reads as "nothing to crop" and falls back to the
	## bare panel the empty state always had.
	var grid: Vector2i = bridge.grid_size() if bridge != null else Vector2i.ZERO
	_route_map.world_bounds = Rect2(Vector2.ZERO, Vector2(grid.x, grid.y)) \
		if (bridge != null and bridge.has_world and grid.x > 1 and grid.y > 1) else Rect2()

	if _route_index < 0 or not _bound:
		_route_map.pts = PackedVector2Array()
		_route_map.stage_segments = []
		_route_map.stops = []
		_route_map.resupply = []
		_route_map.queue_redraw()
		_route_line.queue_redraw()
		DccWidgets.note(_totals_body, "No committed route selected.")
		return

	var route: Dictionary = bridge.route_get(_route_index)
	## Ruling EU item 3: with river legs applied the stages index the route
	## with the legs spliced in, which the plan carries as `route_points`.
	var pts: PackedVector2Array = plan.get("route_points", route.get("points", PackedVector2Array()))
	var stages: Array = plan.get("stages", [])
	var results: Array = plan.get("results", [])
	var segments: Array = []
	for i in stages.size():
		var s: Dictionary = stages[i]
		var r: Dictionary = results[i] if i < results.size() else {}
		segments.append({
			"i0": int(s.get("i0", 0)), "i1": int(s.get("i1", 0)),
			"cat": String(s.get("cat", "land")), "blocked": bool(r.get("blocked", false)),
		})
	_route_map.pts = pts
	_route_map.stage_segments = segments
	var stops: Array = plan.get("stops", [])
	var stop_pts: Array = []
	for st in stops:
		var d: Dictionary = st
		stop_pts.append(Vector2(float(d.get("x", 0.0)), float(d.get("y", 0.0))))
	_route_map.stops = stop_pts
	## Ruling BS: every resupply stop the route needs, accepted or not.
	var resupply_marks: Array = []
	for rs in plan.get("resupply_suggestions", []):
		var rd: Dictionary = rs
		resupply_marks.append({"at": Vector2(float(rd.get("x", 0.0)), float(rd.get("y", 0.0))),
			"accepted": bool(rd.get("accepted", false))})
	_route_map.resupply = resupply_marks
	## Ruling EU item 2: the stretches the route rides a way, drawn as a casing.
	_route_map.way_spans = (_last_result.get("way_spans", []) as Array) if not plan.is_empty() else []
	## Ruling EU item 3: each offered river stretch, numbered as in the list.
	var offer_marks: Array = []
	var extra := PackedVector2Array()
	var base_n: int = (plan.get("river_legs_applied", []) as Array).size()
	var offers: Array = _last_result.get("river_offers", []) if not plan.is_empty() else []
	for i in offers.size():
		var o: Dictionary = offers[i]
		var op := _cells_to_points(o.get("cells", PackedInt32Array()), grid.x)
		extra.append_array(op)
		offer_marks.append({"pts": op, "n": base_n + i + 1, "declined": _river_declined.has(String(o.get("key", "")))})
	_route_map.river_offers = offer_marks
	_route_map.bounds_extra = extra
	_route_map.queue_redraw()
	_route_line.queue_redraw()

	if plan.is_empty():
		var err := String(_last_result.get("error", "No result yet."))
		## A refused zero-length route dashes the distance rather than leaving
		## the block to a bare note, so the reason sits under the figure it
		## replaces (`_build_zero_length_card` does the same in the dock).
		if bool(_last_result.get("zero_length", false)):
			_totals_row(_totals_body, "distance", "—", "warn")
		DccWidgets.note(_totals_body, err)
		return

	var total_km := float(plan.get("km", 0.0))
	var land_km := 0.0
	var water_km := 0.0
	var blocked_count := 0
	for i in stages.size():
		var s: Dictionary = stages[i]
		var r: Dictionary = results[i] if i < results.size() else {}
		if String(s.get("cat", "land")) == "land":
			land_km += float(s.get("km", 0.0))
		else:
			water_km += float(s.get("km", 0.0))
		if bool(r.get("blocked", false)):
			blocked_count += 1

	_totals_row(_totals_body, "distance", DccUnits.format_thousands(total_km))
	## The two halves carry no suffix of their own -- the `distance` row above
	## is the legend for both, which is why they convert with it rather than
	## staying km beside a converted total.
	_totals_row(_totals_body, "land · water", "%s · %s" % [
		_fmt_thousands(DccUnits.to_unit(land_km), 0), _fmt_thousands(DccUnits.to_unit(water_km), 0)])
	## Metres in every unit mode, deliberately -- `right_dock.gd`'s own Δ
	## vertical readout draws the same line for the same reason: `DccUnits`
	## converts a *linear map distance*, and an ascent is not one.
	_totals_row(_totals_body, "ascent", "%s m" % _fmt_thousands(float(plan.get("ascent", 0.0)), 0))
	_totals_row(_totals_body, "high point", "%s m" % _fmt_thousands(float(plan.get("hi_m", 0.0)), 0))
	var stage_text := "%d" % stages.size()
	if blocked_count > 0:
		stage_text += " · %d blocked" % blocked_count
	_totals_row(_totals_body, "stages", stage_text)
	_totals_row(_totals_body, "settlements", "%d on path" % stops.size())
	_totals_body.add_child(DccTheme.rule())
	## A rate, not a length: only the numerator is a distance, so the linear
	## factor applies once and the `/d` is untouched. `DccUnits` has no rate
	## formatter to call for this (see `_rate_text()`).
	_totals_row(_totals_body, "mean speed", _rate_text(float(plan.get("avg_km_day", 0.0)), 1), "accent")

## One label/value line in the map-side totals block.
func _totals_row(parent: Control, label_text: String, value_text: String, token: String = "text") -> void:
	var row := HBoxContainer.new()
	row.custom_minimum_size.y = 18
	row.add_child(DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL))
	row.add_child(DccTheme.spacer())
	row.add_child(DccTheme.mono_label(value_text, token, DccTheme.FS_SMALL))
	parent.add_child(row)

# -- Stops strip ---------------------------------------------------------------

## Rebuilds the stops strip under the map from `plan.stops`: one chip per settlement stop, with a 0..365 day layover spin box (365 is a judgement ceiling; the starting value is the stop's own `layover_days` unless the user set one). Edits live in `_layovers` by stop key and are sent on the next compute. Sets the "No stops" note when there are none.
func _rebuild_stops(plan: Dictionary) -> void:
	for c in _stops_row.get_children():
		_stops_row.remove_child(c)
		c.queue_free()

	var stops: Array = plan.get("stops", [])
	if stops.is_empty():
		_stops_note.text = "No stops on this route."
		return

	var pts: PackedVector2Array = PackedVector2Array()
	if _route_index >= 0:
		pts = bridge.route_get(_route_index).get("points", PackedVector2Array())
	var fracs := _stop_fractions(stops, pts)

	var total_layover := 0
	for i in stops.size():
		var d: Dictionary = stops[i]
		var key := String(d.get("key", ""))
		var days := int(_layovers.get(key, int(d.get("layover_days", 0))))
		total_layover += days
		var chip := HBoxContainer.new()
		chip.add_theme_constant_override("separation", 6)
		var stretch := 1.0
		if i + 1 < fracs.size():
			stretch = maxf(0.2, (fracs[i + 1] - fracs[i]) * 40.0)
		chip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		chip.size_flags_stretch_ratio = stretch
		chip.add_child(DccTheme.mono_label(String(d.get("name", "?")), "text_dim", DccTheme.FS_SMALL))
		var sb := SpinBox.new()
		## `style_spin()` -- see the first of these four above.
		DccWidgets.style_spin(sb)
		sb.min_value = 0
		sb.max_value = 365
		sb.step = 1
		sb.value = days
		sb.custom_minimum_size.x = 60
		sb.value_changed.connect(func(v: float):
			if v > 0:
				_layovers[key] = int(v)
			else:
				_layovers.erase(key)
			_compute())
		chip.add_child(sb)
		chip.add_child(DccTheme.mono_label("d", "text_ghost", DccTheme.FS_TINY))
		_stops_row.add_child(chip)

	_stops_note.text = "%d layover day%s · placed at the settlements the route threads" % [
		total_layover, "" if total_layover == 1 else "s"]

## Nearest-point-index projection onto the route's own chord-length axis --
## exact for position purposes since `map_width_km` is uniform across the
## grid (see this file's own doc comment).
func _stop_fractions(stops: Array, pts: PackedVector2Array) -> PackedFloat64Array:
	var out := PackedFloat64Array()
	if pts.size() < 2:
		for _s in stops:
			out.append(0.0)
		return out
	var cum := PackedFloat64Array()
	cum.append(0.0)
	for i in range(1, pts.size()):
		cum.append(cum[i - 1] + pts[i - 1].distance_to(pts[i]))
	var total: float = cum[cum.size() - 1]
	if total <= 0.0:
		total = 1.0
	for st in stops:
		var d: Dictionary = st
		var p := Vector2(float(d.get("x", 0.0)), float(d.get("y", 0.0)))
		var best_i := 0
		var best_d2 := INF
		for i in pts.size():
			var d2 := pts[i].distance_squared_to(p)
			if d2 < best_d2:
				best_d2 = d2
				best_i = i
		out.append(cum[best_i] / total)
	return out

# -- Stage selection -------------------------------------------------------------

## Profile-spine click: selects a stage, or toggles isolation when `isolate` (alt-click). Redraws the spine selection and rebuilds the inspector, matrix and right-dock trace, and refreshes the phone sheet header (which reads `_isolated_stage`) at the point the value changes.
func _on_stage_clicked(idx: int, isolate: bool) -> void:
	_selected_stage = idx
	if isolate:
		_isolated_stage = -1 if _isolated_stage == idx else idx
	_profile.selected_idx = _selected_stage
	_profile.isolated_idx = _isolated_stage
	_profile.queue_redraw()
	var plan: Dictionary = _last_result.get("plan", {}) if bool(_last_result.get("ok", false)) else {}
	_rebuild_inspector(plan)
	_rebuild_matrix(plan)
	## Both rebuilt from fresh nodes, so the phone walk runs again: a stage picked on the spine left the matrix's mode and
	## pace menus unfitted, their lists drawn at desktop size (6T pass 2026-12-13, `f19_mode_dd`).
	_phone_refit()
	# The trace group traces the SELECTED stage, so it follows the spine.
	_refresh_side()
	## OUTSTANDING_WORK.md row, re-derived 2026-09-20 -- `554d953`'s own
	## RESIDUAL note named this exact gap: isolating a stage here changes
	## `_isolated_stage`, which `phone_header_info()` reads to derive the
	## header's TITLE half ("PLAN · STAGE n"), but this function never reached
	## `_apply_result()` -- the only place that fix wired
	## `app._refresh_phone_sheet_header()` -- so the title stayed plain "PLAN"
	## until the PLAN tab was re-picked. Same guard, same idempotent call, at
	## the point that actually changes `_isolated_stage`.
	if app != null:
		app._refresh_phone_sheet_header()

## JP-07. The trim cuts the route polyline inside `jp_compute` (its own
## `trim` request key -> `cartalith_civ::jp_trim_points`), so every stage
## index, stop key and per-stage override that comes back belongs to the
## trimmed route -- which is why the per-stage state is reset here, exactly
## as picking a different route already does.
func _on_trim_dragged(from_frac: float, to_frac: float) -> void:
	var next := Vector2(from_frac, to_frac)
	if next.is_equal_approx(_trim):
		return
	_trim = next
	_stage_overrides.clear()
	_layovers.clear()
	_resupply_accepted.clear()
	_resupply_declined.clear()
	_river_legs.clear()
	_river_declined.clear()
	_river_pick.clear()
	_selected_stage = 0
	_isolated_stage = -1
	_tool_options_journey()
	_compute()

## Ruling EU item 3 (verifier finding, 2026-11-13): the key `_stage_overrides` holds displayed stage `idx` under -- the
## stage of the route as walked it is, or is a cut piece of (`plan.stages[idx].base`, `JpDerivedStage::base`) -- or -1
## for a river leg's own stage, which takes no per-stage override. With no leg accepted `base` is `idx` itself. Keying
## by it means accepting or removing a river leg, which inserts and removes stages, never moves an override onto
## another leg. Every read and write of `_stage_overrides` by a displayed stage index goes through this.
func _ov_key(idx: int) -> int:
	var stages: Array = (_last_result.get("plan", {}) as Dictionary).get("stages", [])
	if idx < 0 or idx >= stages.size():
		return idx
	var st: Dictionary = stages[idx]
	return int(st["base"]) if st.has("base") else -1

## The override Dictionary for stage `idx` (field -> value), or an empty one. Do not mutate the result; use `_set_stage_override()`.
func _stage_override(idx: int) -> Dictionary:
	var k := _ov_key(idx)
	return _stage_overrides.get(k, {}) if k >= 0 else {}

## Writes one field of stage `idx`'s override. An empty string means "inherit", which erases the field; an empty entry is erased entirely so `overrides: N` counts are honest. Copies the entry before editing.
func _set_stage_override(idx: int, field: String, value) -> void:
	var k := _ov_key(idx)
	if k < 0:
		app.set_status("hint", "A river leg's stages follow the leg: choose its hull under River stretches.", "text_dim")
		return
	idx = k
	var entry: Dictionary = (_stage_overrides.get(idx, {}) as Dictionary).duplicate()
	var is_blank: bool = (typeof(value) == TYPE_STRING and value == "")
	if is_blank:
		entry.erase(field)
	else:
		entry[field] = value
	if entry.is_empty():
		_stage_overrides.erase(idx)
	else:
		_stage_overrides[idx] = entry
	_compute()

# ============================================ Units at the formatting sites ====
#
# **Every distance and rate this view prints goes through `DccUnits`**
# (`Preferences ▸ Units`, km / mi / nmi, persisted by
# `DccSettings.units_mode()`), the same way `viewport_host.gd`'s scale bar and
# `right_dock.gd`'s ~25 readouts already do. Nothing below the formatting layer
# moved: `jp_compute`'s plan, `route_get()`, `journeys_document()` and every
# intermediate arithmetic (`km / daily_km` -> days, `seg_frac * total_km`,
# `water_km / days`) stay canonical kilometres, which is `DccUnits`' own stated
# rule and the reference's ("units: display-only. Canonical storage stays km").
#
# **Four sites deliberately do NOT convert, and each has its reason in place:**
# the clipboard CSV (`_export_stage_table`, a machine-readable export whose
# header names its own units), `per tonne-km` (`_build_cost_group`, a
# *reciprocal* length that `to_unit()`'s division cannot express), every
# elevation in metres, and every `kg`/`t`/`d`/`%` figure, none of which is a
# linear map distance.

## A distance-per-day rate in the current unit -- `"31.2 mi/d"`.
##
## **`DccUnits` offers no rate formatter, and this does not invent a second
## conversion factor to fill the gap.** Everything it exposes formats a
## *length* (`format`, `format_adaptive`, `format_thousands`) or an *area*
## (`format_area`, the linear factor squared); a speed is neither, so the only
## piece of it that fits is `to_unit()` -- the one division its own header
## calls "the one division every formatter below builds on" -- with `suffix()`
## supplying the word. No factor and no `match` on the mode is restated here.
##
## The denominator is left alone on purpose: converting a rate converts its
## numerator only, and this shell has no time-unit preference for `/d` to
## follow.
##
## Reported rather than fixed in place: the natural home is a
## `DccUnits.format_rate()` beside `format_area()`, and `dcc_units.gd` is not
## this change's file to edit.
func _rate_text(km_per_day: float, decimals: int) -> String:
	return "%.*f %s" % [decimals, DccUnits.to_unit(km_per_day), _rate_suffix()]

## `"km/d"` / `"mi/d"` / `"nm/d"` -- the unit word a rate **column header**,
## legend or stat label carries. A header names the unit for every number
## beneath it, so it follows the preference exactly as its cells do; a header
## left at `km/d` over converted cells is the disagreement this pass exists to
## remove, not a cosmetic one.
##
## All three suffixes are two characters (`DccUnits._SUFFIX`), so no header
## built from this changes width between modes.
func _rate_suffix(per: String = "d") -> String:
	return "%s/%s" % [DccUnits.suffix(), per]

## Formats `v` with `decimals` places and the shell's thousands separator (`DccUnits.group_digits`, e.g. `12 345.6`). Handles negatives; does not convert units.
func _fmt_thousands(v: float, decimals: int) -> String:
	return DccUnits.group_digits("%.*f" % [decimals, v])

# ==================================================== Stage inspector (§6) ====

## The transport a stage actually uses: its own override if set, else the party's journey-wide value (default "Walking").
func _effective_transport(idx: int, ov: Dictionary) -> String:
	var t := String(ov.get("transport", ""))
	if t != "":
		return t
	return String(_plan_values.get("transport", "Walking"))

## Caption of the blank item in a stage-override choice. A set journey-wide value reads `Inherit (value)`; otherwise it reads `Auto (resolved)` using the stage's / result's resolved value (route condition, infrastructure, mount) so an auto field never hides what it resolved to (JP-15).
func _inherit_label(field_key: String, stage: Dictionary, results_entry: Dictionary) -> String:
	var pv := String(_plan_values.get(field_key, ""))
	if pv != "":
		return "Inherit (%s)" % pv
	match field_key:
		"route_cond":
			return "Auto (%s)" % String(stage.get("route_cond", "?"))
		"infra":
			return "Auto (%s)" % String(stage.get("infra", "?"))
		"mount_animal":
			var land: Dictionary = results_entry.get("land", {})
			var mk := String(land.get("mount_key", ""))
			return "Auto (%s)" % mk if mk != "" else "Auto"
		_:
			return "Auto"

## Stage-inspector drop-down for one overridable field. Item 0 (`inherit_label`) clears the override. `disabled` greys it with `disabled_reason` as the tooltip.
func _override_choice_row(parent: Control, idx: int, ov: Dictionary, field: String, label_text: String,
		opts: PackedStringArray, inherit_label: String, disabled: bool = false, disabled_reason: String = "") -> void:
	var labels: Array = [inherit_label]
	var raw: Array = [""]
	for o in opts:
		labels.append(String(o))
		raw.append(String(o))
	var current := String(ov.get(field, ""))
	var i0: int = raw.find(current)
	if i0 < 0:
		i0 = 0
	var ob := DccWidgets.choice(parent, label_text, labels, i0, func(i: int): _set_stage_override(idx, field, raw[i]))
	if disabled:
		ob.disabled = true
		ob.tooltip_text = disabled_reason

## Stage-inspector number row: a checkbox that turns the override on, and a spin box showing the override or, when off, the inherited journey-wide value. Unticking erases the override; editing while ticked writes it.
func _override_number_row(parent: Control, idx: int, ov: Dictionary, field: String, label_text: String,
		minimum: float, maximum: float, step: float, integer: bool) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = 24
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	## Same gap as `_animal_pair()` above -- GUI_GAP_REGISTER.md's phone
	## residue, unreachable by `phone_fit()`'s generalised Label pass because
	## this one is sized by the fixed constant above, not `SIZE_EXPAND`.
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)
	var has_ov := ov.has(field)
	var cb := CheckBox.new()
	cb.button_pressed = has_ov
	cb.focus_mode = Control.FOCUS_NONE
	cb.tooltip_text = "Override this stage"
	row.add_child(cb)
	var base_v := float(_plan_values.get(field, 0.0))
	var sb := SpinBox.new()
	## `style_spin()` -- see the first of these four above.
	DccWidgets.style_spin(sb)
	sb.min_value = minimum
	sb.max_value = maximum
	sb.step = step
	sb.value = float(ov.get(field, base_v))
	sb.editable = has_ov
	sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	cb.toggled.connect(func(on: bool):
		sb.editable = on
		if on:
			_set_stage_override(idx, field, (int(sb.value) if integer else sb.value))
		else:
			_set_stage_override(idx, field, ""))
	sb.value_changed.connect(func(v: float):
		if cb.button_pressed:
			_set_stage_override(idx, field, (int(v) if integer else v)))
	row.add_child(sb)
	parent.add_child(row)

## Stage-inspector boolean row: an override checkbox plus an `on` checkbox that is disabled until the override is enabled. Unticking the override erases it (inherit).
func _override_toggle_row(parent: Control, idx: int, ov: Dictionary, field: String, label_text: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	row.custom_minimum_size.y = 24
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	## Same gap as `_animal_pair()` above -- GUI_GAP_REGISTER.md's phone
	## residue, unreachable by `phone_fit()`'s generalised Label pass because
	## this one is sized by the fixed constant above, not `SIZE_EXPAND`.
	l.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	row.add_child(l)
	var has_ov := ov.has(field)
	var cb := CheckBox.new()
	cb.button_pressed = has_ov
	cb.focus_mode = Control.FOCUS_NONE
	row.add_child(cb)
	var base_v := bool(_plan_values.get(field, false))
	var vcb := CheckBox.new()
	vcb.text = "on"
	vcb.button_pressed = bool(ov.get(field, base_v))
	vcb.disabled = not has_ov
	cb.toggled.connect(func(on: bool):
		vcb.disabled = not on
		_set_stage_override(idx, field, (vcb.button_pressed if on else "")))
	vcb.toggled.connect(func(v: bool):
		if cb.button_pressed:
			_set_stage_override(idx, field, v))
	row.add_child(vcb)
	parent.add_child(row)

## Rebuilds the stage inspector for `_selected_stage`: header with terrain/km/gain/biome, a BLOCKED banner when applicable, then one override row per field and the footer stats. Falls back to stage 0 if the selection is out of range, and shows a note when there are no stages.
func _rebuild_inspector(plan: Dictionary) -> void:
	for c in _inspector_body.get_children():
		_inspector_body.remove_child(c)
		c.queue_free()

	var stages: Array = plan.get("stages", [])
	if stages.is_empty():
		DccWidgets.note(_inspector_body, "No stages -- pick a committed route and configure the party form.")
		return
	if _selected_stage < 0 or _selected_stage >= stages.size():
		_selected_stage = 0
	var idx := _selected_stage
	var s: Dictionary = stages[idx]
	var results: Array = plan.get("results", [])
	var r: Dictionary = results[idx] if idx < results.size() else {}
	var ov: Dictionary = _stage_override(idx)
	var cat := String(s.get("cat", "land"))

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 12)
	head.custom_minimum_size.y = 26
	var head_pad := MarginContainer.new()
	head_pad.add_theme_constant_override("margin_left", 12)
	head_pad.add_theme_constant_override("margin_right", 12)
	head_pad.add_child(head)
	_inspector_body.add_child(head_pad)
	_inspector_body.add_child(DccTheme.rule())
	head.add_child(DccTheme.mono_label("STAGE %02d" % (idx + 1), "block" if bool(r.get("blocked", false)) else "accent",
		DccTheme.FS_HEADER, 2, true))
	## The `%.0f m` is the stage's own ascent and stays metres in every mode --
	## the same line `right_dock.gd`'s Δ vertical readout draws.
	head.add_child(DccTheme.label("%s · %s · %.0f m · %s" % [
		String(s.get("terrain", "?")), DccUnits.format_thousands(float(s.get("km", 0.0))),
		float(s.get("gain", 0.0)), _stage_biome_label(s)], "text_faint", DccTheme.FS_MICRO))
	head.add_child(DccTheme.spacer())
	head.add_child(DccTheme.label("overrides: %d" % ov.size(), "text_ghost", DccTheme.FS_MICRO))
	if _isolated_stage == idx:
		head.add_child(DccTheme.mono_label("isolated", "accent", DccTheme.FS_MICRO))

	if bool(r.get("blocked", false)):
		var blk := DccTheme.label("BLOCKED: %s" % String(r.get("blocked_reason", "")), "block", DccTheme.FS_SMALL)
		blk.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		var blk_pad := MarginContainer.new()
		blk_pad.add_theme_constant_override("margin_left", 12)
		blk_pad.add_theme_constant_override("margin_top", 8)
		blk_pad.add_child(blk)
		_inspector_body.add_child(blk_pad)

	var grid := VBoxContainer.new()
	grid.add_theme_constant_override("separation", 2)
	var grid_pad := MarginContainer.new()
	grid_pad.add_theme_constant_override("margin_left", 12)
	grid_pad.add_theme_constant_override("margin_right", 12)
	grid_pad.add_theme_constant_override("margin_top", 8)
	grid_pad.add_child(grid)
	_inspector_body.add_child(grid_pad)
	DccWidgets.note(grid, "OVERRIDES · BLANK INHERITS THE PARTY FORM")

	var eff_transport := _effective_transport(idx, ov)
	_override_choice_row(grid, idx, ov, "transport", "Travel mode",
		_options.get("transport", PackedStringArray()), _inherit_label("transport", s, r))
	_override_number_row(grid, idx, ov, "group_size", "Group size", 1.0, 100000.0, 1.0, true)
	_override_number_row(grid, idx, ov, "cargo_kg", "Cargo (kg)", 0.0, 500000.0, 10.0, false)
	_override_choice_row(grid, idx, ov, "pace", "Pace", _options.get("pace", PackedStringArray()), _inherit_label("pace", s, r))
	_override_number_row(grid, idx, ov, "hours", "Hours/day", 1.0, 16.0, 0.5, false)
	_override_choice_row(grid, idx, ov, "weather_override", "Weather",
		_options.get("weather_override", PackedStringArray()), _inherit_label("weather_override", s, r))
	_override_toggle_row(grid, idx, ov, "carry_food", "Carry food")
	_override_number_row(grid, idx, ov, "supply_days", "Supplies (d)", 0.0, 90.0, 1.0, true)
	_override_choice_row(grid, idx, ov, "grazing", "Grazing", _options.get("grazing", PackedStringArray()), _inherit_label("grazing", s, r))
	_override_choice_row(grid, idx, ov, "foraging", "Foraging", _options.get("foraging", PackedStringArray()), _inherit_label("foraging", s, r))
	var cat_opts: PackedStringArray = (_options.get("route_cond", {}) as Dictionary).get(cat, PackedStringArray())
	_override_choice_row(grid, idx, ov, "route_cond", "Road quality", cat_opts, _inherit_label("route_cond", s, r))
	_override_choice_row(grid, idx, ov, "infra", "Infrastructure", _options.get("infra", PackedStringArray()), _inherit_label("infra", s, r))
	_override_choice_row(grid, idx, ov, "mount_animal", "Mount", _options.get("mount_animal", PackedStringArray()),
		_inherit_label("mount_animal", s, r), eff_transport != "Mounted Rider",
		"Only applies when this stage's travel mode is Mounted Rider.")
	_override_choice_row(grid, idx, ov, "desert_water", "Desert water", _options.get("desert_water", PackedStringArray()),
		_inherit_label("desert_water", s, r))
	## Ruling EU item 3: a river leg sails the hull chosen for it under River
	## stretches, so its stage's own vessel override is greyed with that reason.
	_override_choice_row(grid, idx, ov, "vessel", "Vessel", PackedStringArray(_vessel_names()),
		_inherit_label("vessel", s, r), cat == "land" or s.has("river_leg"),
		"— land stage, no vessel applies." if cat == "land" else
		"— river leg #%d: its hull is chosen under River stretches." % (int(s.get("river_leg", 0)) + 1))

	## **`HFlowContainer`, and it is these three buttons that were the whole of
	## the panel's 1 408 px minimum.** Measured 2026-09-06, `_jpinsw_probe.gd`,
	## three seeds, 1 080 x 2 400 physical px at `phone_scale() = 2.62`
	## (so 412 dp): `clear overrides` 415 + `copy to all land stages` 595 +
	## `isolate stage` 370 + two 8 px gaps = **1 396** on all three seeds (the
	## text is seed-independent), and `actions_pad`'s own 12 px `margin_left`
	## makes the 1 408 that `_inspector_body` reported. The next widest row in
	## the panel is the stage header at 709-802; every one of the fifteen
	## override rows is 469-588. Two rows were setting the width for all of
	## them -- 3 of the 25 nodes the probe walks exceeded the screen, and one of
	## those 3 was `_inspector_body` inheriting from the other two.
	##
	## The tax was not theoretical: a `VBoxContainer` lays every child out at
	## its own width, so all fifteen override rows were laid out `22..1406` on a
	## 1 080 px screen. Every `OptionButton` spanned `376..1406` and every
	## `SpinBox` `495..1406` -- **326 px, including the dropdown arrow and the
	## spinner arrows, off the right edge** -- and the header's `overrides: N`
	## sat entirely off-screen at `1278..1406`. Reaching any of it meant
	## dragging the whole inspector sideways, which dragged the rows that
	## already fitted off the *left*.
	##
	## Flowing this one group is the shell's own established answer, not an
	## invention: `dcc_shell.gd`'s phone search chips are an `HFlowContainer`
	## for the stated reason that "six chips do not fit one phone line and the
	## sixth wrapping is the correct answer, not a horizontal scroll", and
	## `dcc_widgets.gd::_tools_row()` is one for the same shape. It is a *button
	## group*, not a data row -- nothing reflows into a per-field ladder, and no
	## button's own text wraps: `DccWidgets.action()`'s `horizontal_parent`
	## guard already names `HFlowContainer`, so each button keeps its full-label
	## minimum and only the group wraps. At 1 080 px that is `[clear
	## overrides][copy to all land stages]` on one line and `[isolate stage]` on
	## the next.
	##
	## **Unconditional, and desktop was measured rather than divided by
	## `phone_scale()`.** `_tools_row()`'s own "nothing changes on desktop" does
	## NOT carry over to this row, and that is the point rather than a side
	## effect. Desktop's `inspector_scroll` is `SCROLL_MODE_DISABLED`, so this
	## row's 461 px minimum did not overflow its pane -- it **inflated** it, and
	## that width then propagated into `col` beside the 642 px matrix. Same
	## probe, same three seeds, 1 684 x 1 050: `_inspector_body` 557 -> **376**
	## and `inspector_scroll` 585 -> **404**, the pane 405 px afterwards, and
	## `isolate stage` wrapping onto a second line there too.
	##
	## What that does **not** fix, said rather than implied: `col` still
	## measures 1 047 against a 910 px `_center_panel` on desktop afterwards.
	## The remainder is `matrix_wrap`'s own `custom_minimum_size.x = 642`, which
	## is a separate row and is not touched here.
	var actions := HFlowContainer.new()
	actions.add_theme_constant_override("h_separation", 8)
	actions.add_theme_constant_override("v_separation", 8)
	var actions_pad := MarginContainer.new()
	actions_pad.add_theme_constant_override("margin_left", 12)
	actions_pad.add_theme_constant_override("margin_top", 6)
	actions_pad.add_child(actions)
	_inspector_body.add_child(actions_pad)
	DccWidgets.action(actions, "clear overrides", func(): _stage_overrides.erase(_ov_key(idx)); _compute())
	DccWidgets.action(actions, "copy to all land stages", func(): _copy_override_to_land_stages(idx, plan))
	DccWidgets.action(actions, "isolate stage", func(): _on_stage_clicked(idx, true))

	_inspector_body.add_child(DccTheme.spacer())
	## The panel's second over-wide row and the only other one, for the same
	## reason and with the same answer. Measured 2026-09-06 with the same probe
	## and the same three seeds: five stat pairs at 265 + 178 + 126 + 160 + 456
	## with four 20 px gaps = **1 265** at 412 dp on seed 483920 (1 248 and
	## 1 265 on the other two -- only the `km/day` and `load` pairs move with
	## the world). **Those figures still hold under Preferences ▸ Units:** the
	## rate pair's label is `_rate_suffix("day")`, whose three values are all
	## two characters wide, and mi/nmi are larger units, so a converted value
	## carries fewer digits, never more -- the km measurement above is the
	## widest of the three modes, not one of three. The widest is the fifth
	## pair, `arrive` /
	## `~day N (travel only)`, at 456 on its own. Wrapping that last pair onto
	## a second line is what a stat strip does on a handset; the pairs stay
	## atomic, so nothing is split across lines and no value leaves its label.
	##
	## `v_separation` 6 rather than the 20 the horizontal axis wants: 6 is this
	## block's own vertical vocabulary (`footer_pad`'s and `actions_pad`'s
	## `margin_top`), and 20 px between two lines of one strip reads as two
	## strips. `custom_minimum_size.y = 26` stays a floor and the flow's own
	## two-line minimum exceeds it.
	var footer := HFlowContainer.new()
	footer.add_theme_constant_override("h_separation", 20)
	footer.add_theme_constant_override("v_separation", 6)
	footer.custom_minimum_size.y = 26
	var footer_pad := MarginContainer.new()
	footer_pad.add_theme_constant_override("margin_left", 12)
	footer_pad.add_theme_constant_override("margin_top", 6)
	footer_pad.add_child(footer)
	_inspector_body.add_child(DccTheme.rule())
	_inspector_body.add_child(footer_pad)
	if not bool(r.get("blocked", false)):
		var load_ratio := 0.0
		if r.has("land"):
			load_ratio = float((r["land"] as Dictionary).get("load_ratio", 0.0))
		elif r.has("water"):
			load_ratio = float((r["water"] as Dictionary).get("load_ratio", 0.0))
		var travel_days_so_far := 0.0
		for i in range(0, idx + 1):
			if i < results.size():
				travel_days_so_far += float((results[i] as Dictionary).get("days", 0.0))
		_footer_stat(footer, "this stage", "%.1f d" % float(r.get("days", 0.0)))
		_footer_stat(footer, _rate_suffix("day"), "%.1f" % DccUnits.to_unit(float(r.get("daily_km", 0.0))))
		_footer_stat(footer, "load", "%.0f%%" % (load_ratio * 100.0), "warn" if load_ratio > 0.9 else "text_bright")
		_footer_stat(footer, "ascent", "%s m" % _fmt_thousands(float(s.get("gain", 0.0)), 0))
		## Ruling CD item 2: the stage's mean grade, the input of the trace's
		## `slope (Tobler)` row (`_TRACE_TERMS["slope"]` names this stat as its
		## source). `jp_stage_dict` OMITS `slope_grade`/`slope_on_way` when the
		## stage has no slope data -- a river or sea stage, or a world with no
		## elevation raster -- and `MISTAKES.md`'s absent-value rule applies: the
		## stat is simply not drawn then, never a bare `0.0 %` (which would read
		## as "measured flat"). A fraction x 100, not a distance, so Preferences
		## > Units has nothing to convert. The strip is an `HFlowContainer`, so
		## one more pair wraps rather than widening the dock.
		## Ruling CG item 4 (2026-10-12): the term is direction-dependent, so the
		## stat also shows the grade's climbing and descending halves
		## (`slope_rise` / `slope_fall`, emitted together with `slope_grade`):
		## the same stage walked the other way swaps them, which is why its days
		## differ.
		if s.has("slope_grade"):
			var updown := ""
			if s.has("slope_rise") and s.has("slope_fall"):
				updown = " (%.1f up / %.1f down)" % [float(s["slope_rise"]) * 100.0, float(s["slope_fall"]) * 100.0]
			_footer_stat(footer, "slope", "%.1f %%%s%s" % [float(s["slope_grade"]) * 100.0, updown,
				" · on a way" if bool(s.get("slope_on_way", false)) else ""])
		## Ruling IM: a river stage's measured current along the travel (`jp_stage_dict`
		## omits `current_kmh` when there is none: the switch off for this journey, a
		## hand-set condition), signed (+ with the travel), and whether the hull was
		## hauled from the bank. "on the floor slope" says the level-reach floor was
		## read, never as a measured slope.
		if s.has("current_kmh"):
			var tracked: bool = r.has("water") and bool((r["water"] as Dictionary).get("tracking", false))
			var floor_share := float(s.get("current_floor_share", 0.0))
			_footer_stat(footer, "current", "%s km/h%s%s" % [_signed_kmh(float(s["current_kmh"])),
				" · tracked from the bank" if tracked else "",
				(" · %.0f%% on the floor slope" % (floor_share * 100.0)) if floor_share > 0.0 else ""],
				"warn" if tracked else "text_bright")
		_footer_stat(footer, "arrive", "~day %.0f (travel only)" % travel_days_so_far)

## Ruling IM: a current in km/h with its sign (+ with the travel, - against it), one decimal.
func _signed_kmh(v: float) -> String:
	return ("+%.1f" % v) if v >= 0.0 else ("-%.1f" % -v)

## One label/value pair in the inspector footer.
func _footer_stat(parent: Control, label_text: String, value_text: String, token: String = "text_bright") -> void:
	var box := HBoxContainer.new()
	box.add_theme_constant_override("separation", 4)
	box.add_child(DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL))
	box.add_child(DccTheme.mono_label(value_text, token, DccTheme.FS_SMALL))
	parent.add_child(box)

## Copies stage `idx`'s whole override to every land stage (water stages are skipped), then recomputes. No-op when the source has no override.
func _copy_override_to_land_stages(idx: int, plan: Dictionary) -> void:
	var src: Dictionary = _stage_override(idx)
	if src.is_empty():
		return
	var stages: Array = plan.get("stages", [])
	for i in stages.size():
		var s: Dictionary = stages[i]
		if String(s.get("cat", "land")) == "land" and _ov_key(i) >= 0:
			_stage_overrides[_ov_key(i)] = src.duplicate()
	_compute()

# ======================================================== Stage matrix (§7) ====

## Column count of the stage matrix; it must equal the length of the header list passed to `_matrix_header()` and the cells added per row in `_rebuild_matrix()` (stage, mode, pace, hrs, terrain, weather, cargo, supply, rate, days).
const _MATRIX_COLS := 10

## Adds the matrix's column-header row (micro mono captions over a `_MATRIX_COLS`-wide grid) and a rule under it.
func _matrix_header(cols: Array) -> void:
	var grid := GridContainer.new()
	grid.columns = _MATRIX_COLS
	grid.add_theme_constant_override("h_separation", 4)
	grid.add_theme_constant_override("v_separation", 3)
	for c in cols:
		grid.add_child(DccTheme.mono_label(String(c), "text_faint", DccTheme.FS_MICRO, 1, true))
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 10)
	pad.add_theme_constant_override("margin_right", 10)
	pad.add_theme_constant_override("margin_top", 6)
	pad.add_theme_constant_override("margin_bottom", 4)
	pad.add_child(grid)
	_matrix_body.add_child(pad)
	_matrix_body.add_child(DccTheme.rule())

## Rebuilds the stage matrix: header, a blocked-stage count, then one row per stage ordered blocked first, then load above 0.9, then route order (ties keep route order). When a stage is isolated only that row shows. A lit cell is an override; a dim cell is computed and read-only.
func _rebuild_matrix(plan: Dictionary) -> void:
	for c in _matrix_body.get_children():
		_matrix_body.remove_child(c)
		c.queue_free()

	var stages: Array = plan.get("stages", [])
	if stages.is_empty():
		DccWidgets.note(_matrix_body, "No stages -- pick a committed route and configure the party form.")
		return
	var results: Array = plan.get("results", [])

	var head := HBoxContainer.new()
	head.custom_minimum_size.y = 26
	var head_pad := MarginContainer.new()
	head_pad.add_theme_constant_override("margin_left", 12)
	head_pad.add_theme_constant_override("margin_right", 12)
	head_pad.add_child(head)
	_matrix_body.add_child(head_pad)
	head.add_child(DccTheme.mono_label("STAGE MATRIX", "text_dim", DccTheme.FS_HEADER, 2, true))
	head.add_child(DccTheme.label("  lit cell = override · dim = computed, read-only", "text_ghost", DccTheme.FS_MICRO))
	head.add_child(DccTheme.spacer())
	var blocked_total := 0
	for r in results:
		if bool((r as Dictionary).get("blocked", false)):
			blocked_total += 1
	if blocked_total > 0:
		head.add_child(DccTheme.mono_label("%s %d" % [DccIcons.SYMBOLS["blocked"], blocked_total], "block", DccTheme.FS_MICRO))
	_matrix_body.add_child(DccTheme.rule())

	## The rate column's heading is built, not written: it names the unit for
	## every cell beneath it, so a fixed `km/d` over converted cells would make
	## the header and its own numbers disagree. `cargo kg` / `supply d` / `hrs`
	## are not linear map distances and stay put.
	_matrix_header(["stage", "mode", "pace", "hrs", "terrain · biome", "weather", "cargo kg", "supply d", _rate_suffix(), "days"])

	# -- Problem stages first (blocked, then warned), then route order. --
	var order: Array = range(stages.size())
	var priority := func(i: int) -> int:
		var r: Dictionary = results[i] if i < results.size() else {}
		if bool(r.get("blocked", false)):
			return 0
		var lr := 0.0
		if r.has("land"):
			lr = float((r["land"] as Dictionary).get("load_ratio", 0.0))
		elif r.has("water"):
			lr = float((r["water"] as Dictionary).get("load_ratio", 0.0))
		return 1 if lr > 0.9 else 2
	order.sort_custom(func(a, b):
		var pa: int = priority.call(a)
		var pb: int = priority.call(b)
		if pa != pb:
			return pa < pb
		return a < b)

	if _isolated_stage >= 0:
		order = order.filter(func(i): return i == _isolated_stage)

	var grid := GridContainer.new()
	grid.columns = _MATRIX_COLS
	grid.add_theme_constant_override("h_separation", 4)
	grid.add_theme_constant_override("v_separation", 3)
	var grid_pad := MarginContainer.new()
	grid_pad.add_theme_constant_override("margin_left", 10)
	grid_pad.add_theme_constant_override("margin_right", 10)
	grid_pad.add_theme_constant_override("margin_top", 4)
	grid_pad.add_child(grid)
	_matrix_body.add_child(grid_pad)

	for i in order:
		var s: Dictionary = stages[i]
		var r: Dictionary = results[i] if i < results.size() else {}
		var ov: Dictionary = _stage_override(i)
		var blocked := bool(r.get("blocked", false))
		var lr := 0.0
		if r.has("land"):
			lr = float((r["land"] as Dictionary).get("load_ratio", 0.0))
		elif r.has("water"):
			lr = float((r["water"] as Dictionary).get("load_ratio", 0.0))
		var warn := (not blocked) and lr > 0.9
		var token := "block" if blocked else ("warn" if warn else "text_dim")
		var mark := (" %s" % DccIcons.SYMBOLS["blocked"]) if blocked else ((" %s" % DccIcons.SYMBOLS["warn_tri"]) if warn else "")
		var stage_btn := Button.new()
		stage_btn.focus_mode = Control.FOCUS_NONE
		stage_btn.text = "%02d %s%s" % [i + 1, String(s.get("terrain", "?")), mark]
		stage_btn.clip_text = true
		## Button half of the same GUI_GAP_REGISTER.md gap -- `dcc_shell.gd`'s
		## `text_overrun_behavior = OVERRUN_TRIM_ELLIPSIS` companion to
		## `clip_text` already proven on `Button` there, just never applied to
		## this one. Not `SIZE_EXPAND`, so `phone_fit()`'s own Button pass
		## does not reach it either.
		stage_btn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		stage_btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		stage_btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
		stage_btn.add_theme_font_override("font", DccTheme.mono(0, i == _selected_stage))
		stage_btn.add_theme_color_override("font_color", DccTheme.c(token if token != "text_dim" else ("accent" if i == _selected_stage else "text_dim")))
		## No canvas draws this grid (it is not in `design/`'s vocabulary at
		## all), so the fill is derived from `DccTheme.outline()`'s own
		## documented "selected row" shape rather than invented -- see
		## `faction_roster_window.gd`'s identical derivation. It matters more
		## here than there: a **blocked** stage keeps its `block`/`warn` ink
		## whether or not it is the selected one (the font-colour line above),
		## so before this fill existed a blocked, selected cell and a blocked,
		## unselected cell were pixel-identical -- ink alone had nothing left
		## to say "this is the one open below".
		stage_btn.flat = i != _selected_stage
		if i == _selected_stage:
			var slab := DccTheme.outline("accent", "accent_wash")
			for sb_name in ["normal", "hover", "pressed"]:
				stage_btn.add_theme_stylebox_override(sb_name, slab)
		stage_btn.pressed.connect(func(): _on_stage_clicked(i, false))
		grid.add_child(stage_btn)

		var mode_ob := OptionButton.new()
		mode_ob.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
		mode_ob.focus_mode = Control.FOCUS_NONE
		var transport_opts: PackedStringArray = _options.get("transport", PackedStringArray())
		mode_ob.add_item("—")
		var mode_current := String(ov.get("transport", ""))
		var mode_sel := 0
		for ti in transport_opts.size():
			mode_ob.add_item(transport_opts[ti])
			if transport_opts[ti] == mode_current:
				mode_sel = ti + 1
		mode_ob.selected = mode_sel
		mode_ob.item_selected.connect(func(sel: int): _set_stage_override(i, "transport", ("" if sel == 0 else transport_opts[sel - 1])))
		DccWidgets.style_popup(mode_ob.get_popup())
		grid.add_child(mode_ob)

		var pace_ob := OptionButton.new()
		pace_ob.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
		pace_ob.focus_mode = Control.FOCUS_NONE
		var pace_opts: PackedStringArray = _options.get("pace", PackedStringArray())
		pace_ob.add_item("—")
		var pace_current := String(ov.get("pace", ""))
		var pace_sel := 0
		for pi in pace_opts.size():
			pace_ob.add_item(pace_opts[pi])
			if pace_opts[pi] == pace_current:
				pace_sel = pi + 1
		pace_ob.selected = pace_sel
		pace_ob.item_selected.connect(func(sel: int): _set_stage_override(i, "pace", ("" if sel == 0 else pace_opts[sel - 1])))
		DccWidgets.style_popup(pace_ob.get_popup())
		grid.add_child(pace_ob)

		var hrs_sb := SpinBox.new()
		## `style_spin()` -- see the first of these four above.
		DccWidgets.style_spin(hrs_sb)
		hrs_sb.min_value = 0
		hrs_sb.max_value = 16
		hrs_sb.step = 0.5
		hrs_sb.custom_minimum_size.x = 38
		hrs_sb.value = float(ov.get("hours", 0.0))
		hrs_sb.value_changed.connect(func(v: float): _set_stage_override(i, "hours", ("" if v <= 0.0 else v)))
		grid.add_child(hrs_sb)

		grid.add_child(DccTheme.mono_label("%s · %s" % [String(s.get("terrain", "?")), _stage_biome_label(s)],
			"water" if String(s.get("cat", "land")) != "land" else "text_dim", DccTheme.FS_TINY))
		var eff: Dictionary = r.get("eff", {})
		grid.add_child(DccTheme.mono_label(String(eff.get("weather_override", "")).capitalize() if String(eff.get("weather_override", "")) != "" else "—",
			"text_dim", DccTheme.FS_TINY))

		var cargo_l := DccTheme.mono_label("—" if blocked else _fmt_thousands(float(eff.get("cargo_kg", 0.0)), 0), "text_dim", DccTheme.FS_TINY)
		cargo_l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		grid.add_child(cargo_l)
		var supply_l := DccTheme.mono_label("—" if blocked else "%.1f" % float(eff.get("supply_days", 0.0)), "text_dim", DccTheme.FS_TINY)
		supply_l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		grid.add_child(supply_l)
		var kmd_l := DccTheme.mono_label("—" if blocked else "%.1f" % DccUnits.to_unit(float(r.get("daily_km", 0.0))), "text_dim", DccTheme.FS_TINY)
		kmd_l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		grid.add_child(kmd_l)
		var days_l := DccTheme.mono_label("—" if blocked else "%.1f" % float(r.get("days", 0.0)), token if blocked else "text", DccTheme.FS_TINY)
		days_l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		grid.add_child(days_l)

	var footer := HBoxContainer.new()
	footer.add_theme_constant_override("separation", 8)
	footer.custom_minimum_size.y = 24
	var footer_pad := MarginContainer.new()
	footer_pad.add_theme_constant_override("margin_left", 12)
	footer_pad.add_theme_constant_override("margin_right", 12)
	footer_pad.add_theme_constant_override("margin_top", 6)
	footer_pad.add_child(footer)
	_matrix_body.add_child(DccTheme.rule())
	_matrix_body.add_child(footer_pad)
	DccWidgets.action(footer, "clear column", func(): _matrix_clear_column())
	DccWidgets.action(footer, "fill down", func(): _matrix_fill_down(stages))
	if _isolated_stage >= 0:
		DccWidgets.action(footer, "show all stages", func(): _isolated_stage = -1; _apply_result())
	footer.add_child(DccTheme.spacer())
	footer.add_child(DccTheme.label("cargo and supply columns run cumulatively down the route", "text_ghost", DccTheme.FS_TINY))

## `clear column`/`fill down` act on the three matrix-editable fields
## together (mode/pace/hours) -- the mockup shows one tool row for the whole
## matrix, not per-column, and with only three editable columns splitting it
## further would be more chrome than the feature earns this pass.
func _matrix_clear_column() -> void:
	for idx in _stage_overrides.keys().duplicate():
		var entry: Dictionary = _stage_overrides[idx]
		entry.erase("transport")
		entry.erase("pace")
		entry.erase("hours")
		if entry.is_empty():
			_stage_overrides.erase(idx)
		else:
			_stage_overrides[idx] = entry
	_compute()

## Copies the selected stage's transport / pace / hours overrides onto every later stage, then recomputes. Only those three fields are filled down (the matrix's editable columns); no-op when the selected stage has none.
func _matrix_fill_down(stages: Array) -> void:
	var src: Dictionary = _stage_override(_selected_stage)
	var picked: Dictionary = {}
	for f in ["transport", "pace", "hours"]:
		if src.has(f):
			picked[f] = src[f]
	if picked.is_empty():
		return
	for i in range(_selected_stage + 1, stages.size()):
		var k := _ov_key(i)
		if k < 0:
			continue
		var entry: Dictionary = (_stage_overrides.get(k, {}) as Dictionary).duplicate()
		for f in picked:
			entry[f] = picked[f]
		_stage_overrides[k] = entry
	_compute()

# ============================================================== Tool options ====

## Installs the JOURNEY tool's options bar through `app.set_tool_options()`: route chooser, party preset controls, carriage mode, re-route, trim hint, save journey and export table. Called again after any change that affects its labels (route, trim, journey saved). The builder lambda reads `_route_index` and `_trim` when the bar is built.
func _tool_options_journey() -> void:
	## PC-8 / Ruling DZ (§3.12): in the window form the row is the window's own toolbar, and the shell's
	## tool-options bar is left alone (it holds the armed tool's settings only). The builder is the same
	## callable either way, so the row's contents cannot drift between the two forms.
	if _window != null:
		for c in _window.toolbar.get_children():
			_window.toolbar.remove_child(c)
			c.queue_free()
		_tool_options_build(_window.toolbar)
		return
	app.set_tool_options(_tool_options_build)

## The planner's row: the route picker, the party set-ups, the carriage readout, re-route…, the trim hint,
## save journey and export table, built into `row` (the tool-options bar in the swap form, the window's
## toolbar in PC-8's). Split out of `_tool_options_journey()` unchanged.
func _tool_options_build(row: HBoxContainer) -> void:
	row.add_child(DccTheme.mono_label("JOURNEY PLANNER", "accent", DccTheme.FS_SMALL, 2, true))
	var count := bridge.route_count()
	var labels: Array = []
	for i in count:
		labels.append(RouteName.display(bridge.route_get(i), i))
	if labels.is_empty():
		labels.append("(no committed route)")
	DccWidgets.choice(row, "journey", labels, maxi(0, _route_index),
		func(i: int):
			if i < count:
				_route_index = i
				_compute())
	_preset_controls(row)
	var carriage_lbl := DccTheme.mono_label("carriage: %s" % ("auto" if _carriage_auto else "manual"), "text_ghost", DccTheme.FS_SMALL)
	row.add_child(carriage_lbl)
	var transport := String(_plan_values.get("transport", "Walking"))
	var reroute_btn := DccWidgets.action(row, "re-route for %s…" % transport, _reroute_journey)
	reroute_btn.disabled = count == 0
	## Backed by `_jpRerouteForMode`; the straight-line fallback it refuses is what `route_commit` tolerates.
	reroute_btn.tooltip_text = "Re-paths this committed route's two endpoints under the domain %s implies (sea / river / land), and refuses an unreachable answer rather than drawing a straight-line fallback." % transport
	var trim_text := "⇧ drag spine to trim · ⌥ click isolates a stage"
	if _trim.x > 0.0 or _trim.y < 1.0:
		trim_text = "trimmed %d–%d%% · click the spine outside the range to clear" % [roundi(_trim.x * 100.0), roundi(_trim.y * 100.0)]
	row.add_child(DccTheme.label(trim_text, "accent" if (_trim.x > 0.0 or _trim.y < 1.0) else "text_ghost", DccTheme.FS_MICRO))
	row.add_child(DccTheme.spacer())
	var save_btn := DccWidgets.action(row, "save journey", _save_journey)
	save_btn.disabled = count == 0
	save_btn.tooltip_text = "Names this route + party form and adds it to the Journeys list in the left dock. File ▸ Save project writes that list into the archive as entities/journeys.json and reopening the project restores it -- it is not lost when the app closes. One real limit: this list stores a route INDEX, so generating a new world clears it rather than pointing it at routes that no longer exist. The saved journey itself is kept: it is re-snapped onto the new world and its party still shows on the map at the timeline's date (dropped only if its start or end settlement no longer exists)."
	var export_btn := DccWidgets.action(row, "export table", _export_stage_table)

# ================================== Journeys list / save (JP-06, JP-08) ====

## Asks for a name and hands it to `_commit_saved_journey()`, which does the saving. Kept separate so the prompt can be bypassed by probes.
func _save_journey() -> void:
	## `DccWidgets.prompt()`, not `confirm()` -- this site has a FIELD, and the
	## helper carries the label, the initial text, the hint line and the
	## focus-grab that a hand-built version has to remember. It also fixes the
	## Enter key: a focused `LineEdit` consumes Enter before the dialog's own
	## default button sees it, which this site never handled.
	##
	## Host is `app`, not `self`. `phone_window()` asks the host whether it is
	## a phone, and this view has no `is_phone()`; every other converted site
	## parents to `app` for the same reason.
	##
	## The OK button gains the verb "Save" where it read "OK" before. On a
	## phone `phone_window()` drops the title bar, so the primary button is the
	## only thing naming the action.
	var km := 0.0
	if bool(_last_result.get("ok", false)):
		km = float((_last_result.get("plan", {}) as Dictionary).get("km", 0.0))
	## The suggestion follows Preferences ▸ Units like every other readout, and
	## carries its unit word into the string -- so the name still says what it
	## means after it is saved, when it is frozen user text that no later unit
	## change re-converts (`journeys_document()` stores the typed name, not a
	## distance).
	## Ruling EA item 11: the asker is the planner WINDOW (this view is not under it in the tree), so a popped-out
	## planner opens this prompt on its own monitor; docked it is `app`, as before (the note above about `app` still
	## holds for `phone_window()`: `dialog_host()` returns `app` unless a native pop-out asks).
	DccWidgets.prompt(PopoutHost.dialog_host(app, _window if _window != null else self), "Save journey", "Name for this journey:",
		## `plain`: this text becomes the saved name (FX-13).
		"Journey %d — %s" % [_journeys.size() + 1, DccUnits.plain(DccUnits.format_thousands(km))],
		"Save",
		func(jname: String): _commit_saved_journey(jname),
		"Stored in this project — written by File ▸ Save project, restored on open.", 380)

## What saving a journey does once it has a name: registers the engine-owned
## `Journey`, stores its whole plan (Ruling AR) and appends this session's
## working entry. **Its own function, not the prompt's lambda**, so the
## `_journeyplan_probe.gd` drives exactly the code the Save button runs without
## faking a dialog click. Never call it with an empty `_route_index` expecting
## an engine journey: it then saves only the local entry (`engine_id` -1).
func _commit_saved_journey(jname: String) -> void:
	## SP-1 (`STORY_PLANNING_SCOPE.md`): register a real, engine-owned
	## `Journey` alongside this session's own richer local entry
	## below. `journey_save()` needs a `PartyPreset` id, and this
	## planner's `_plan_values` is a raw form snapshot with no
	## tracked "which preset is this" identity -- so every save mints
	## a fresh preset from the current form
	## (`tl_capture_preset_from_plan`, the same call `_capture_preset()`
	## below already makes by hand), named after the journey so it is
	## identifiable in the Travel Library. Honest and minimal: it can
	## leave one preset per save rather than reusing an unchanged one,
	## a small cost against inventing "was the form edited since the
	## last apply" tracking that is not part of SP-1's own scope.
	var engine_id := -1
	if _route_index >= 0:
		var cap: Dictionary = bridge.tl_capture_preset_from_plan(
			"%s — party" % jname, _plan_values.duplicate(true))
		if bool(cap.get("ok", false)):
			engine_id = bridge.journey_save(
				jname, String(cap.get("id", "")), _route_index, bridge.get_civ_year())
			## Ruling BS: the accepted resupply stops are saved WITH the
			## journey (`entities/journeys.json`), unlike the layovers
			## beside them, so SP-2's party pauses where it restocks.
			if engine_id >= 0 and not _resupply_accepted.is_empty():
				bridge.journey_set_resupply(engine_id, _resupply_accepted.duplicate(true))
			## Ruling AR: the WHOLE plan is saved with the journey, so
			## it plans -- and dates -- the same after a reopen, not
			## only its party preset. The very request `_compute()`
			## sent (`_plan_request()`); a binary without the call
			## answers `ok: false` and the journey keeps just its
			## preset, as before the ruling.
			if engine_id >= 0:
				var set_plan: Dictionary = bridge.journey_set_plan(engine_id, _plan_request())
				if not bool(set_plan.get("ok", false)):
					push_warning("journey_set_plan failed: %s" % String(set_plan.get("error", "")))
				else:
					## Ruling EA item 10: each manual override is saved with the leg the planner is showing it on
					## right now (`set_plan` cleared the keys; the request vocabulary carries none).
					var legs := _override_legs_now()
					if not legs.is_empty():
						bridge.journey_set_override_legs(engine_id, legs)
				## SP-2 residual: the journey departs on the Timeline cursor's date, year AND day -- the cursor is
				## what the user moved to choose it. `journey_save` took the year; this adds the day so the saved
				## journey has a departure date and is not merely "1 January of the cursor's year".
				var dep: Dictionary = bridge.journey_set_departure(engine_id, bridge.get_civ_year(), bridge.get_civ_day_of_year())
				if not bool(dep.get("ok", false)):
					push_warning("journey_set_departure failed: %s" % String(dep.get("error", "")))
	_journeys.append({
		"name": jname,
		"route": _route_index,
		"plan": _plan_values.duplicate(true),
		"stage_overrides": _stage_overrides.duplicate(true),
		"layovers": _layovers.duplicate(true),
		"resupply_accepted": _resupply_accepted.duplicate(true),
		"river_legs": _river_legs.duplicate(true),
		"animal_entries": _animal_entries.duplicate(),
		"trim": _trim,
		"carriage_auto": _carriage_auto,
		"stage_auto": _stage_auto,
		## The engine `Journey`'s own stable id, or `-1` if the
		## registration above could not run (no committed route).
		## `_delete_journey()` uses this to keep the two in sync;
		## nothing else in this file reads it -- this list's own
		## richer fields stay the working state a session edits.
		"engine_id": engine_id,
	})
	_active_journey = _journeys.size() - 1
	_refresh_route_choice()
	## SP-2: the new journey's party appears on the map at the cursor.
	if app.viewport != null:
		app.viewport.refresh_journey_markers()
	app.set_status("hint", "Saved journey \"%s\" — save the project to keep it." % jname, "accent")

## Ruling EA item 10: `{stage: leg fingerprint}` for every manual override held now, read from the stages of the plan
## the planner last computed (`plan.stages[i].leg`) -- the leg each override is being applied to at this moment. A stage
## the last result does not have, or one that reports no `leg`, is left out rather than keyed to an empty string: an
## override with no recorded leg is "unverified" in the engine, never "matches". Ruling EU item 3: with a river leg
## accepted the overrides are keyed by the stages of the route as walked (`_ov_key`), so their fingerprints come from
## those (`plan.walked_legs`), never from the spliced stage that now holds the same number.
func _override_legs_now() -> Dictionary:
	var legs: Dictionary = {}
	var plan: Dictionary = _last_result.get("plan", {})
	var walked: PackedStringArray = plan.get("walked_legs", PackedStringArray())
	var stages: Array = plan.get("stages", [])
	for idx in _stage_overrides:
		var i := int(idx)
		var leg := ""
		if plan.has("walked_legs"):
			if i >= 0 and i < walked.size():
				leg = walked[i]
		elif i >= 0 and i < stages.size():
			leg = String((stages[i] as Dictionary).get("leg", ""))
		if leg != "":
			legs[i] = leg
	return legs

## Ruling EA item 10: asks the engine whether journey `engine_id`'s saved overrides still sit on their legs, erases
## each one that does not from `_stage_overrides`, and returns the notice that names them (`""` when nothing was
## dropped, no engine journey backs this entry, or the check could not run). Stages are numbered from 1 in the
## notice, as everywhere else the planner names one. The report's `unverified` list (a journey saved before the
## fingerprints existed) is deliberately not a drop: those overrides apply as they always did.
func _prune_stale_overrides(journey_name: String, engine_id: int) -> String:
	if engine_id < 0 or _stage_overrides.is_empty():
		return ""
	var rep: Dictionary = bridge.journey_override_report(engine_id)
	if not bool(rep.get("ok", false)):
		return ""
	var parts: PackedStringArray = []
	for d in (rep.get("dropped", []) as Array):
		var row: Dictionary = d
		_stage_overrides.erase(int(row.get("stage", -1)))
		var now := ("now a %s leg" % String(row["now"])) if row.has("now") else "and the route no longer has that stage"
		parts.append("stage %d (was a %s leg, %s)" % [int(row.get("stage", 0)) + 1, String(row.get("was", "")), now])
	if parts.is_empty():
		return ""
	return "Dropped %d manual override%s on \"%s\" because the leg moved since %s set: %s. Nothing was applied to a different leg." % [
		parts.size(), "" if parts.size() == 1 else "s", journey_name, "it was" if parts.size() == 1 else "they were", ", ".join(parts)]

## The departure line for the active saved journey, under the Journeys list: when it sets out, whether a day was ever
## chosen, and two buttons that tie it to the Timeline's cursor -- "set to cursor" writes the cursor's year and day as
## the departure; "go to" moves the cursor to it (`tl_set_year`/`tl_set_day`, the only writers). Nothing is drawn when
## no engine journey is active. A journey with no day set says so ("day not set, planned from 1 January") rather
## than showing 1 January as if it had been picked.
func _build_departure_row() -> void:
	if _active_journey < 0 or _active_journey >= _journeys.size():
		return
	var engine_id := int((_journeys[_active_journey] as Dictionary).get("engine_id", -1))
	if engine_id < 0:
		return
	var row_data: Dictionary = {}
	for r in bridge.journey_list():
		if int((r as Dictionary).get("id", -1)) == engine_id:
			row_data = r
			break
	if row_data.is_empty():
		return
	var text := "departs %s" % String(row_data.get("departure", ""))
	if not row_data.has("start_day"):
		text += " · day not set, planned from 1 January"
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 13)
	pad.add_theme_constant_override("margin_right", 13)
	var box := HBoxContainer.new()
	box.name = "JourneyDeparture"
	box.add_theme_constant_override("separation", 4)
	pad.add_child(box)
	_left_route_section.add_child(pad)
	var lbl := DccTheme.mono_label(text, "text_dim", DccTheme.FS_SMALL)
	lbl.name = "DepartureText"
	lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	lbl.tooltip_text = "The date this journey's party sets out. The Timeline's year and day place the party along the route, and the arrival is derived from the plan."
	box.add_child(lbl)
	var set_btn := DccWidgets.action(box, "set to cursor", func(): _set_departure_to_cursor(engine_id))
	set_btn.name = "DepartureSet"
	set_btn.tooltip_text = "Sets this journey's departure to the Timeline cursor's date: move the cursor first (the strip's year and day)."
	var go_btn := DccWidgets.action(box, "go to", func(): _goto_departure(row_data))
	go_btn.name = "DepartureGo"
	go_btn.tooltip_text = "Moves the Timeline cursor to this journey's departure."

## Writes the Timeline cursor's year and day as journey `engine_id`'s departure, then redraws the list (the line and
## the party markers). The cursor is read through `app.tl_year()` and `bridge.get_civ_day_of_year()`, the values the
## map's own markers are placed from.
func _set_departure_to_cursor(engine_id: int) -> void:
	var res: Dictionary = bridge.journey_set_departure(engine_id, app.tl_year(), bridge.get_civ_day_of_year())
	if not bool(res.get("ok", false)):
		app.set_status("hint", "Could not set the departure: %s" % String(res.get("error", "")), "warn")
		return
	if app.viewport != null:
		app.viewport.refresh_journey_markers()
	_refresh_route_choice()
	app.set_status("hint", "Departure set to the cursor date, %s." % app.tl_date_text(), "accent")

## Moves the Timeline cursor to a saved journey's departure (`row_data` is its `journey_list` row). A journey with no
## day set moves the year only and leaves the day where it is -- there is no day to go to.
func _goto_departure(row_data: Dictionary) -> void:
	app.tl_set_year(int(row_data.get("start_year", 0)), true)
	if row_data.has("start_day"):
		app.tl_set_day(int(row_data["start_day"]))
	app.set_status("hint", "Timeline moved to the departure, %s." % app.tl_date_text(), "accent")

## Restores a saved journey into the live planner state (copying every container so edits do not write back into the saved entry), then rebuilds the form and recomputes. A journey saved before Ruling AR has no auto flags and keeps the session's current ones.
func _load_journey(i: int) -> void:
	if i < 0 or i >= _journeys.size():
		return
	var j: Dictionary = _journeys[i]
	_active_journey = i
	_route_index = int(j.get("route", 0))
	_plan_values = (j.get("plan", {}) as Dictionary).duplicate(true)
	_stage_overrides = (j.get("stage_overrides", {}) as Dictionary).duplicate(true)
	_layovers = (j.get("layovers", {}) as Dictionary).duplicate(true)
	_resupply_accepted = (j.get("resupply_accepted", []) as Array).duplicate(true)
	_resupply_declined.clear()
	_river_legs = (j.get("river_legs", []) as Array).duplicate(true)
	_river_declined.clear()
	_river_pick.clear()
	_animal_entries = (j.get("animal_entries", {}) as Dictionary).duplicate()
	_trim = j.get("trim", Vector2(0.0, 1.0))
	## Ruling AR: the auto flags travel with the journey. An entry restored
	## from a pre-AR journey has none, and keeps the session's current flags.
	if j.has("carriage_auto"):
		_carriage_auto = bool(j["carriage_auto"])
	if j.has("stage_auto"):
		_stage_auto = bool(j["stage_auto"])
	_selected_stage = 0
	_isolated_stage = -1
	## Ruling EA item 10: drop (and name) every manual override whose leg has changed since it was set, BEFORE the
	## first compute, so a stage number is never applied to a leg it was not set on. The engine's stored plan is not
	## rewritten: re-saving this journey is what makes a drop permanent.
	_override_notice = _prune_stale_overrides(String(j.get("name", "")), int(j.get("engine_id", -1)))
	_rebuild_party_form()
	_tool_options_journey()
	_compute()
	## Redrawn so the active-journey dot, the departure line and any drop notice follow the journey just loaded.
	_refresh_route_choice()
	if _override_notice != "":
		app.set_status("hint", _override_notice, "warn")
	else:
		app.set_status("hint", "Loaded journey \"%s\"." % String(j.get("name", "")), "accent")

## Forgets journey `i`, mirroring the delete to the engine's own store, and keeps `_active_journey` pointing at the same entry (cleared if it was the one removed, decremented if it was after it).
## F8: renames committed route `i` (the engine's `route_set_name`, which a blank name clears to the default).
func _rename_route(i: int) -> void:
	var r: Dictionary = bridge.route_get(i)
	if r.is_empty():
		return
	DccWidgets.prompt(PopoutHost.dialog_host(app, _window if _window != null else self), "Rename route", "Name for this route:",
		String(r.get("name", "")), "Rename",
		func(nm: String):
			bridge.route_set_name(i, nm)
			_refresh_route_choice())

## F8: deletes committed route `i` after a confirm. The engine renumbers the routes above it, so the saved
## journeys' local route indexes follow (a journey that used `i` goes to -1, "its saved route": it holds its own copy).
func _delete_route(i: int) -> void:
	var r: Dictionary = bridge.route_get(i)
	if r.is_empty():
		return
	DccWidgets.confirm(PopoutHost.dialog_host(app, _window if _window != null else self), "Delete route?",
		"Delete %s? Saved journeys that used it keep their own copy." % RouteName.display(r, i), "Delete",
		func():
			_delete_route_now(i))

## F8: the delete itself, apart from its confirm so a probe drives exactly what the button runs.
func _delete_route_now(i: int) -> void:
	if not bridge.route_delete(i):
		return
	for j in _journeys:
		var jd: Dictionary = j
		var jr := int(jd.get("route", -1))
		if jr == i:
			jd["route"] = -1
		elif jr > i:
			jd["route"] = jr - 1
	if _route_index == i:
		_select_route(-1 if bridge.route_count() == 0 else 0)
	else:
		if _route_index > i:
			_route_index -= 1
		_refresh_route_choice()
	if app.viewport != null:
		app.viewport.overlay.set_manual_routes(app.viewport.manual_routes())

## F8: renames saved journey `i` -- this session's entry and the engine's own `Journey`, so the Story >
## Saved journeys window and the save file agree.
func _rename_journey(i: int) -> void:
	if i < 0 or i >= _journeys.size():
		return
	DccWidgets.prompt(PopoutHost.dialog_host(app, _window if _window != null else self), "Rename journey", "Name for this journey:",
		String((_journeys[i] as Dictionary).get("name", "")), "Rename",
		func(nm: String): _rename_journey_now(i, nm))

## Renames saved journey `i` (trimmed; an empty name or an index out of range does nothing) and mirrors the rename to the
## engine's own journey store when the journey has an engine id, so the two never drift.
func _rename_journey_now(i: int, nm: String) -> void:
	if i < 0 or i >= _journeys.size() or nm.strip_edges() == "":
		return
	_journeys[i]["name"] = nm.strip_edges()
	var engine_id := int((_journeys[i] as Dictionary).get("engine_id", -1))
	if engine_id >= 0:
		bridge.journey_rename(engine_id, nm)
	_refresh_route_choice()

## Deletes saved journey `i`, and its engine counterpart when it has an engine id, so the two stores never drift. An
## index out of range does nothing.
func _delete_journey(i: int) -> void:
	if i < 0 or i >= _journeys.size():
		return
	## Mirrors the delete through to the engine's own `Journey` store, so the
	## two never drift while the session runs -- see `_save_journey()`'s own
	## comment on why `engine_id` exists.
	var engine_id := int((_journeys[i] as Dictionary).get("engine_id", -1))
	if engine_id >= 0:
		bridge.journey_delete(engine_id)
		if app.viewport != null:
			app.viewport.refresh_journey_markers()
	_journeys.remove_at(i)
	_override_notice = ""
	if _active_journey == i:
		_active_journey = -1
	elif _active_journey > i:
		_active_journey -= 1
	_refresh_route_choice()

## JP-03. `_jpRerouteForMode` over the selected committed route: re-paths its
## endpoints under the domain this journey's transport implies, rewrites the
## route in place (so `route_get`/`jp_compute`'s `route` index still names
## it), and recomputes. An unreachable answer is reported, not drawn -- the
## reference refuses `reachable:false` outright.
func _reroute_journey() -> void:
	if _route_index < 0 or not bridge.world_gen.has_method("jp_reroute"):
		app.set_status("hint", "Rerouting is not available in this version of Cartalith.", "warn")
		return
	var transport := String(_plan_values.get("transport", "Walking"))
	var r: Dictionary = bridge.world_gen.jp_reroute(_route_index, transport, "")
	if not bool(r.get("ok", false)):
		app.set_status("hint", String(r.get("error", "re-route failed")), "warn")
		return
	# The route's geometry changed under every stage index, so per-stage
	# overrides and layovers no longer name the same ground -- the same reset
	# picking a different route already does.
	_stage_overrides.clear()
	_layovers.clear()
	_resupply_accepted.clear()
	_resupply_declined.clear()
	_river_legs.clear()
	_river_declined.clear()
	_river_pick.clear()
	_selected_stage = 0
	_isolated_stage = -1
	_trim = Vector2(0.0, 1.0)
	_refresh_route_choice()
	_tool_options_journey()
	_compute()
	app.set_status("hint", "Re-routed for %s — %s." % [transport, DccUnits.format_thousands(float(r.get("km", 0.0)))], "accent")

# ================================================ Party set-ups (JP-02) ====
#
# `TRAVEL_LIBRARY_SPEC.md` §3.4: one row = one preset of *party-form values
# only*, no route, and applying one leaves per-stage overrides untouched.
# `tl_get("preset", id)` returns exactly `PRESET_FIELD_KEYS` -- the same
# twenty keys `_plan_values` already speaks (`travel_bridge::preset_to_pairs`
# is `PartyPreset::apply_to`'s own inverse) -- so applying is an assignment,
# not a translation table that could drift.
#
# The reference's `JP_PRESETS` (JS-only, ~line 17595) is *not* what this
# reads: this port's presets are the Travel Library's own stored rows, stock
# and captured alike, which is the strictly larger thing.

## Adds the "party set-up..." preset picker and the "capture party..." button to the tool options row. Presets are the Travel Library's stored rows, stock and captured alike.
func _preset_controls(row: HBoxContainer) -> void:
	var presets: Array = bridge.tl_list("preset") if bridge != null else []
	var labels: Array = ["party set-up…"]
	var ids: Array = [""]
	for p in presets:
		var pr: Dictionary = p
		labels.append(_entry_label(pr))
		ids.append(String(pr.get("id", "")))
	DccWidgets.choice(row, "set-up", labels, 0,
		func(i: int):
			if i > 0:
				_apply_preset(String(ids[i])),
		"Applies a Travel Library party set-up to the form below (party-form values only — no route, and per-stage overrides are left untouched).")
	DccWidgets.action(row, "capture party…", _capture_preset).tooltip_text = \
		"Writes the current party form into a new Travel Library party set-up."

## Copies a Travel Library party set-up into the form. Only keys the default plan owns are applied (`tl_get` also returns metadata that is not plan data), per-stage overrides are untouched, then rebuilds and recomputes.
func _apply_preset(id: String) -> void:
	if id == "":
		return
	var entry: Dictionary = bridge.tl_get("preset", id)
	if not bool(entry.get("ok", false)):
		app.set_status("hint", "That party set-up no longer exists.", "warn")
		return
	# Only the keys the form itself owns: `tl_get` also returns the entry's
	# own metadata (`id`/`origin`/`validation_*`/…), which is not plan data.
	var applied := 0
	for key in _default_plan.keys():
		if key == "party_fields" or not entry.has(key):
			continue
		_plan_values[key] = entry[key]
		applied += 1
	_rebuild_party_form()
	_compute()
	app.set_status("hint", "Applied party set-up \"%s\" (%d fields)." % [String(entry.get("name", "")), applied], "accent")

## Prompts for a name and stores the current party form as a new Travel Library party set-up.
func _capture_preset() -> void:
	## `DccWidgets.prompt()` -- see `_save_journey` above. Same shape, and the
	## empty-name guard goes with it: the helper only calls back on a non-empty
	## stripped string, so `if preset_name != ""` was doing the helper's job.
	## Ruling EA item 11: the asker is the planner WINDOW (this view is not under it in the tree), so a popped-out
	## planner opens this prompt on its own monitor; docked it is `app`, as before.
	DccWidgets.prompt(PopoutHost.dialog_host(app, _window if _window != null else self), "Capture party from planner",
		"Name for the new party set-up:", "Captured party", "Capture",
		func(preset_name: String):
			var result: Dictionary = bridge.tl_capture_preset_from_plan(preset_name, _plan_values.duplicate(true))
			if bool(result.get("ok", false)):
				app.set_status("hint", "Captured party set-up \"%s\"." % preset_name, "accent")
				_tool_options_journey()
			else:
				app.set_status("hint", "Capture failed: %s" % String(result.get("error", "")), "warn"),
		"", 360)

## The one export path with real data behind it: the stage matrix as CSV, to
## the OS clipboard. No CSV file-writer exists to save it to disk -- unrelated
## to the Journeys list, which does persist (`journeys_document()`); this is
## a missing *text file* writer, not a missing archive. A clipboard export is
## honest and immediately useful meanwhile.
func _export_stage_table() -> void:
	if not bool(_last_result.get("ok", false)):
		return
	var plan: Dictionary = _last_result.get("plan", {})
	var stages: Array = plan.get("stages", [])
	var results: Array = plan.get("results", [])
	## **Canonical kilometres, whatever Preferences ▸ Units says**, and the
	## header names them so the file says which. `right_dock.gd` draws the same
	## line for its own measurements CSV, for the same reason: this is an
	## export, not a screenshot of whatever the unit toggle happened to be set
	## to, and a column called `km` that sometimes holds miles is worse than
	## one that never converts.
	var lines: Array[String] = ["stage,cat,terrain,biome,km,days,km_per_day,blocked"]
	for i in stages.size():
		var s: Dictionary = stages[i]
		var r: Dictionary = results[i] if i < results.size() else {}
		lines.append("%d,%s,%s,%s,%.1f,%.2f,%.2f,%s" % [
			i + 1, String(s.get("cat", "")), String(s.get("terrain", "")), _stage_biome_label(s),
			float(s.get("km", 0.0)), float(r.get("days", 0.0)), float(r.get("daily_km", 0.0)),
			str(bool(r.get("blocked", false)))])
	DisplayServer.clipboard_set("\n".join(lines))
	app.set_status("hint", "Stage table copied to clipboard (%d rows)." % stages.size(), "text_ghost")

# =========================================================== Results (§8) ====
#
# Delegated from `right_dock.gd`'s appended `TOOL_JOURNEY` section -- see this
# file's own class doc for why the right dock is not taken over directly.

## **Appends into `body`; it must not clear it.** This tore the container down
## itself until 2026-09-04 -- three lines that were merely redundant while
## Journey was a replacing context (`RightDock._rebuild()` had already emptied
## `right_dock_body` one call earlier, and nothing else drew into it), and that
## became destructive the moment the section started appending: the selection
## `_dispatch()` had just drawn sat in this same container, and this swept it
## away. `_rebuild()` remains the one and only place that clears the dock.
func build_results(body: Control) -> void:
	if _route_index < 0:
		DccWidgets.note(body, "Pick a committed route in the left dock to begin.")
		return
	if _last_result.is_empty():
		DccWidgets.note(body, "No result yet.")
		return

	var rejected: PackedStringArray = _last_result.get("rejected", PackedStringArray())
	if rejected.size() > 0:
		DccWidgets.note(body, "Rejected keys (defaults used instead): %s" % ", ".join(rejected))

	if bool(_last_result.get("zero_length", false)):
		_build_zero_length_card(body, String(_last_result.get("error", "")))
		return
	if not bool(_last_result.get("ok", false)):
		DccWidgets.note(body, "Compute failed: %s" % String(_last_result.get("error", "unknown error")))
		return

	var plan: Dictionary = _last_result.get("plan", {})
	var verdict: Dictionary = _last_result.get("verdict", {})
	var confidence: Dictionary = _last_result.get("confidence", {})

	_build_verdict_card(body, plan, verdict, confidence)
	_build_time_group(body, plan, confidence)
	_build_load_group(body, plan)
	_build_supply_group(body, plan)
	_build_resupply_group(body, plan)
	_build_river_group(body, plan)
	_build_ways_group(body)
	_build_cost_group(body)
	_build_risk_note(body, plan)
	_build_vessels_group(body, plan)
	_build_trace_group(body)

## The verdict card's place when `jp_compute` refused a zero-length route
## (`zero_length: true`, found-bug row of 2026-10-11): the calendar-day and
## distance figures are dashed and the engine's own refusal text is the reason
## printed under them. It must never show a 0 -- a 0 km, 0 day plan is exactly
## the plausible non-answer the refusal exists to keep off the screen.
func _build_zero_length_card(body: Control, reason: String) -> void:
	var card := VBoxContainer.new()
	card.add_theme_constant_override("separation", 4)
	var pad := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, 11)
	pad.add_child(card)
	body.add_child(pad)
	body.add_child(DccTheme.rule())
	card.add_child(DccTheme.mono_label("NO JOURNEY", "warn", DccTheme.FS_HEADER, 2, true))
	for pair in [["—", "calendar days"], ["—", "distance"]]:
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		row.add_child(DccTheme.mono_label(pair[0], "text_bright", 26, 0, true))
		row.add_child(DccTheme.mono_label(pair[1], "text_dim", DccTheme.FS_SMALL))
		card.add_child(row)
	var why := DccTheme.label(reason, "warn", DccTheme.FS_SMALL)
	why.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	card.add_child(why)

## JP-17. `jp_risk` (reference line 19385, a port of V1.915's
## `assessCampaignRisk` tiers) -- the campaign-duration advisory.
## `PARITY_AUDIT.md` §23 F13: ported with milestone 6, called by nothing.
##
## Placed exactly where the reference places it (line 19872: after the cost
## group, before the stage table) and for its reason: it is not a verdict
## about whether the journey *works* -- `_build_verdict_card` above owns
## that -- it is an advisory about what a journey of this *length* costs in
## attrition, fatigue and supply lines regardless of how feasible it is.
## Silent under ten travel days, which is the reference's own `null`.
func _build_risk_note(body: Control, plan: Dictionary) -> void:
	var risk := String(plan.get("risk", ""))
	if risk == "":
		return
	var l := DccWidgets.note(body, "%s %s" % [DccIcons.SYMBOLS["warn_tri"], risk])
	l.add_theme_color_override("font_color", DccTheme.c("warn"))

## `right_dock.gd`'s RD-11 collapsed-readout call, reached through
## `_fallback_readout()`'s `TOOL_JOURNEY` arm -- the one number worth keeping
## visible when the Journey section is on screen and the dock is collapsed.
##
## **It fills the slot a selection is not using, and cannot overwrite one.**
## That is `_push_dock_readout()`'s own stated rule for every appended tool
## section (*"the selection's readout wins whenever there is a selection"*);
## before 2026-09-04 Journey was a context and this number displaced whatever
## the dock had been reporting. Reads `_last_result` rather than
## exposing it, matching this file's own convention that every other reader
## of the plan (`build_results` and its `_build_*_group` helpers) goes
## through a method here instead of the underscore-prefixed field directly.
func readout_text() -> String:
	if _route_index < 0:
		return "no route"
	## A refused zero-length route (`_build_zero_length_card`): dashed with its
	## reason, never "0 d".
	if bool(_last_result.get("zero_length", false)):
		return "— d · zero-length route"
	if _last_result.is_empty() or not bool(_last_result.get("ok", false)):
		return "no result"
	var plan: Dictionary = _last_result.get("plan", {})
	var days := float(plan.get("total_days", -1.0))
	var km := float(plan.get("km", 0.0))
	var dist := DccUnits.format(km)
	return ("%.0f d · %s" % [days, dist]) if days >= 0.0 else dist

## The supply-block sentence with its three distances in the current unit. The engine's own
## `supply_block.reason` bakes kilometres into prose (`cartalith-civ` `jp_supply`: "between km 623 and km 1282 ... only 84 km of
## provisions"), which would stay in km under `Preferences > Units`; `from_km`, `to_km` and `range_km` ride beside it, so the shell
## rebuilds the sentence from the numbers. The wording is the engine's, word for word, so km mode reads byte-identical (the
## `_jpunits_probe` round trip proves it). Falls back to the engine's `reason` untouched if the numbers are absent (a block with no
## keys is an engine change this must not mask). Never parses the engine's string.
func _supply_block_text(block: Dictionary) -> String:
	if not (block.has("from_km") and block.has("to_km") and block.has("range_km")):
		return String(block.get("reason", ""))
	return "Supplies run out between %s and %s: the party can carry only %s of provisions after foraging, and no settlement lies on or near that stretch to restock at. Add pack animals, reduce cargo, forage harder, or reroute through a settlement." % [
		_unit_pos(float(block["from_km"])), _unit_pos(float(block["to_km"])), DccUnits.format(float(block["range_km"]))]

## "km 623" in km mode, "mi 387" in miles: a position along the route, unit word first as the engine writes it.
func _unit_pos(km: float) -> String:
	return "%s %.0f" % [DccUnits.suffix(), DccUnits.to_unit(km)]

## Top card of the right dock's Journey section: verdict label (colour by level: severe/blocked, strained, otherwise accent), calendar days, travel vs rest split, the confidence range when present, the engine's verdict text and reasons, and inline fixes for a blocked stage. The level-to-colour mapping must stay in step with the engine's verdict levels.
func _build_verdict_card(body: Control, plan: Dictionary, verdict: Dictionary, confidence: Dictionary) -> void:
	var level := String(verdict.get("level", ""))
	var token := "block" if level in ["severe", "blocked"] else ("warn" if level == "strained" else "accent")
	var glyph := DccIcons.SYMBOLS["blocked"] if level == "blocked" else (DccIcons.SYMBOLS["warn_tri"] if level in ["strained", "severe"] else "")
	var card := VBoxContainer.new()
	card.add_theme_constant_override("separation", 4)
	var pad := MarginContainer.new()
	for side in ["left", "right", "top", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, 11)
	pad.add_child(card)
	body.add_child(pad)
	body.add_child(DccTheme.rule())

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 6)
	if glyph != "":
		head.add_child(DccTheme.mono_label(glyph, token, DccTheme.FS_SMALL))
	head.add_child(DccTheme.mono_label(String(verdict.get("label", "?")).to_upper(), token, DccTheme.FS_HEADER, 2, true))
	card.add_child(head)

	var total_days := float(plan.get("total_days", -1.0))
	var days_row := HBoxContainer.new()
	days_row.add_theme_constant_override("separation", 6)
	days_row.add_child(DccTheme.mono_label(("%.0f" % total_days) if total_days >= 0.0 else "—", "text_bright", 26, 0, true))
	days_row.add_child(DccTheme.mono_label("calendar days", "text_dim", DccTheme.FS_SMALL))
	card.add_child(days_row)

	var split := HBoxContainer.new()
	split.add_theme_constant_override("separation", 12)
	split.add_child(DccTheme.mono_label("%.1f travel" % float(plan.get("travel_days", 0.0)), "text_dim", DccTheme.FS_TINY))
	split.add_child(DccTheme.mono_label("%d rest / layover" % (int(plan.get("rest_days", 0)) + int(plan.get("layover_days", 0))), "text_dim", DccTheme.FS_TINY))
	if not confidence.is_empty():
		split.add_child(DccTheme.mono_label("%.0f – %.0f d" % [float(confidence.get("lo_days", 0.0)), float(confidence.get("hi_days", 0.0))], "text", DccTheme.FS_TINY))
	card.add_child(split)

	## A blocked-by-supply verdict's text IS the block's reason (`jp_verdict`); rebuild it from the numbers so it follows the unit.
	var vtext := String(verdict.get("text", ""))
	var sblock: Dictionary = plan.get("supply_block", {})
	if not sblock.is_empty() and vtext == String(sblock.get("reason", "")):
		vtext = _supply_block_text(sblock)
	var text_l := DccTheme.label(vtext, token, DccTheme.FS_SMALL)
	text_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	card.add_child(text_l)
	var reasons: PackedStringArray = verdict.get("reasons", PackedStringArray())
	for reason in reasons:
		var rl := DccTheme.label("· %s" % String(reason), "text_ghost", DccTheme.FS_TINY)
		rl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		card.add_child(rl)

	var blocked_idx := int(plan.get("blocked_idx", -1))
	if blocked_idx >= 0:
		var results: Array = plan.get("results", [])
		var br: Dictionary = results[blocked_idx] if blocked_idx < results.size() else {}
		card.add_child(DccTheme.mono_label("RESOLVE INLINE · STAGE %02d" % (blocked_idx + 1), "text_ghost", DccTheme.FS_MICRO, 1, true))
		card.add_child(_blocked_resolution_row(br))

## JP-14 (`JOURNEY_PLANNER_SPEC.md` §9: "offers its resolutions inline (turn
## off closures, re-route land-only, depart earlier)") -- three `_plan_values`
## edits plus a `_compute()` recall, not a route-level reroute. v2.10's own
## "re-route journey, land-only" quick fix (`_jpRerouteForMode`) replaces the
## drawn path with a fresh Dijkstra land route -- real pathfinding work with
## no Rust port (`GUI_GAP_REGISTER.md` JP-01/JP-03, deliberately left alone
## by this pass, not reimplemented under a different row's name here).
## What genuinely IS a plain plan edit, and resolves the three land-stage
## block reasons that name it in their own text ("Switch to Walking or
## reroute", "Remove carts/wagons or reroute", "Add travois or pack animals,
## or reroute" -- `cartalith-civ/src/lib.rs`'s own `jp_calc_land_ex`):
## forcing the party's transport to Walking AND zeroing carts/wagons -- the
## wheeled-vehicle block is gated on cart/wagon *count*, not on `transport`
## (`jp_calc_land_ex`: `(wagons>0||carts>0) && JP_WHEEL_BLOCKED.contains
## (terrain)`, checked independently of which mode is selected), so the
## transport flip alone clears the Mounted-Rider and Baggage-Train reasons
## but not this one; both together clear all three. It does nothing for a
## genuinely blocked WATER leg (`jp_calc_water` never reads `plan.transport`,
## only `plan.vessel`) -- offered anyway, since recomputing is how the party
## finds that out, not a claim this always resolves it.
##
## **An `HFlowContainer`, not an `HBox`, and that is the whole width fix for the
## verdict card.** These are up to three buttons each carrying a sentence, and a
## `Button`'s minimum width is its entire label, so in a box they demanded the
## sum of every button present. Measured 2026-09-04 (`_jpwidth_probe.gd`, seeds
## 483920 / 77021 / 4242): the two that this route offered -- `force Walking
## (land-only)` at 209 px and `depart in Spring instead` at 202 px -- came to
## 419 px, and inside the card's 11 px padding that was **441 px**, the single
## widest thing in the results panel on every one of the three seeds. A flow
## container takes its widest child instead of their sum, so afterwards the
## card is no longer the panel's widest child at all and the widest-children
## list reports **231 px** where it used to report 441 -- the 209 px button plus
## that same 22 px of padding: the buttons sit in a row where there is room and
## wrap onto a second line where there is not. Every button is kept whole --
## `DccWidgets.action()` counts an `HFlowContainer` as a horizontal parent and
## so does not autowrap the label,
## which is right here: the flow is what reflows, not the text.
func _blocked_resolution_row(r: Dictionary) -> Control:
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 8)
	row.add_theme_constant_override("v_separation", 4)
	if bool(r.get("blocked_seasonal", false)):
		DccWidgets.action(row, "turn off seasonal closures", func():
			_plan_values["seasonal_closures"] = false
			_plan_value_changed(true))
	DccWidgets.action(row, "force Walking (land-only)", func():
		_plan_values["transport"] = "Walking"
		_plan_values["carts"] = 0
		_plan_values["wagons"] = 0
		_plan_value_changed(true))
	var seasons: PackedStringArray = _options.get("season", PackedStringArray())
	var cur := String(_plan_values.get("season", ""))
	var si: int = seasons.find(cur)
	if si > 0:
		var earlier := String(seasons[si - 1])
		DccWidgets.action(row, "depart in %s instead" % earlier, func():
			_plan_values["season"] = earlier
			_plan_value_changed(true))
	return row

## The results panel's own key/value row -- `DccWidgets._row()`'s sibling, not
## its caller: that one is a *parameter* row (a fixed `ROW_LABEL_W` label beside
## an editable control) and this one is a *readout* (two pieces of text, one
## flush left and one flush right).
##
## **The expanding slot goes to whichever side is longer, and that side wraps.**
## Both sides used to sit at their natural width with a `DccTheme.spacer()`
## between them, so the row demanded the full width of both. Measured 2026-09-04
## over three worlds (`_jpwidth_probe.gd`, seeds 483920 / 77021 / 4242) that put
## `rest days · auto — 1 rest day per 5 travel days` at **310 px** of label on
## every seed, and the Calculation trace's `key · detail` rows at 218 / 277 /
## 238; the dock's `ScrollContainer` has `horizontal_scroll_mode =
## SCROLL_MODE_DISABLED`, which folds a child's minimum into its own, so those
## numbers propagated out and the dock grew over the map -- `MISTAKES.md`'s
## disabled-axis trap again, in the same shape `DccWidgets.action()` records for
## the left dock.
##
## **That trace sample is history: since 2026-09-06 the Calculation trace does
## not come through here at all.** It is a four-column `GridContainer` inside
## its own horizontally-scrolled `ScrollContainer` (`_build_trace_group()`), so
## its grid -- 644 / 776 / 736 px wide over stage 01 of the same three seeds,
## measured 2026-09-06 with `_jptraceshot_probe.gd` -- reaches this dock's
## minimum through a scroll bar (`min.x` 20) rather than through `_kv_row`. Everything the paragraph above
## says about the mechanism still holds for the rows that DO come through here;
## only that example moved.
##
## Only ONE side is bound, and it is chosen by measurement rather than by
## position, because either side can be the sentence: the label is long in
## `rest days · <basis>` and the VALUE is long in the vessel rows, where
## `⛔ cannot enter <water>` measured 161-200 px against a 47-93 px hull name.
## Binding both would split the row in half and leave a short value stranded in
## the middle of it; binding the wrong one would leave the row as wide as it
## was. The unbound side keeps its whole text on one line, which is what a
## readout is for.
##
## **Nothing that already fitted moves, and that is measured rather than
## argued.** Autowrap lowers a Label's *minimum*; the expanding side is still
## handed every pixel the other side does not use, so wherever the pair fitted
## before, the long one still draws on one line in the same place.
## `_jpwshot_probe.gd` renders the dock at 597 px -- past the 456 px this panel
## used to demand -- and the cropped framebuffer is byte-identical across this
## change on all three seeds, with the same probe showing the rendered dock at
## the shipped width going 456 x 867 -> 280 x 867 so the comparison is known to
## be able to see a difference at all.
func _kv_row(parent: Control, label_text: String, value_text: String, token: String = "text") -> void:
	var row := HBoxContainer.new()
	row.custom_minimum_size.y = 18
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL)
	var v := DccTheme.mono_label(value_text, token, DccTheme.FS_SMALL)
	row.add_child(l)
	row.add_child(v)
	parent.add_child(row)
	## Both minimums are read after parenting and before autowrap is set on
	## either, so these are the two NATURAL widths -- which is what the choice
	## is about. Measuring off the face instead (`Font.get_string_size()`), in
	## case a freshly-parented Control reported a stale minimum here, was tried
	## and changed nothing -- the same side chosen on every row the probe printed
	## for all three seeds, the same 59 / 61 / 57 row counts, the same 258 px
	## panel. The simpler read stands.
	##
	## Those row counts are the 2026-09-04 tree's. Re-measured 2026-09-06 with
	## the same probe, seeds and resolution they are **55 / 63 / 58**, and no
	## attempt is made here to attribute the move: two of the three went UP,
	## which the trace's departure from this function cannot explain, and the
	## file has taken several unrelated passes since. What IS re-measured and
	## unchanged is the figure the paragraph exists for -- `body min.x` 231 and
	## `right_dock min.x` 280 on all three seeds.
	if l.get_combined_minimum_size().x >= v.get_combined_minimum_size().x:
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	else:
		v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		## Right-aligned inside the slot it now fills, so the value stays flush
		## with the dock edge exactly where the spacer used to leave it.
		v.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT

## Right-dock "Time" group: travel, rest and layover days, resupply days, mean/best/worst days (when a confidence range exists) and arrival season.
func _build_time_group(body: Control, plan: Dictionary, confidence: Dictionary) -> void:
	var g := DccWidgets.section(body, "Time")
	_kv_row(g, "travel days", "%.1f" % float(plan.get("travel_days", 0.0)))
	_kv_row(g, "rest days · %s" % String(plan.get("rest_basis", "")), str(int(plan.get("rest_days", 0))))
	var stops: Array = plan.get("stops", [])
	_kv_row(g, "layovers", "%d at %d stops" % [int(plan.get("layover_days", 0)), stops.size()])
	var resupply_days := float(plan.get("resupply_stop_days", 0.0))
	if resupply_days > 0.0:
		_kv_row(g, "resupply stops", "%.0f d" % resupply_days)
	if not confidence.is_empty():
		_kv_row(g, "mean · best · worst", "%.0f · %.0f · %.0f" % [
			float(plan.get("total_days", 0.0)), float(confidence.get("lo_days", 0.0)), float(confidence.get("hi_days", 0.0))])
	var seasons: PackedStringArray = plan.get("seasons_crossed", PackedStringArray())
	var arrival := seasons[seasons.size() - 1] if seasons.size() > 0 else String(_plan_values.get("season", "?"))
	_kv_row(g, "arrival season", arrival, "accent")

## Thin horizontal ratio bar. The fill turns warn at `warn_from` and block at `block_from` (defaults 0.7 and 1.0, matching the Load group's text thresholds; the 0.7 is a judgement for "getting heavy"). The fill width is clamped to 0..1 and the stretch ratios are floored at 0.001 because a zero ratio is ignored by the container.
func _bar(parent: Control, ratio: float, warn_from: float = 0.7, block_from: float = 1.0) -> void:
	var track := HBoxContainer.new()
	track.custom_minimum_size.y = 5
	track.add_theme_constant_override("separation", 0)
	var filled_ratio := clampf(ratio, 0.0, 1.0)
	var fill := ColorRect.new()
	fill.color = DccTheme.c("block" if ratio >= block_from else ("warn" if ratio >= warn_from else "accent"))
	fill.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fill.size_flags_stretch_ratio = maxf(0.001, filled_ratio)
	track.add_child(fill)
	var empty := ColorRect.new()
	empty.color = DccTheme.c("line")
	empty.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	empty.size_flags_stretch_ratio = maxf(0.001, 1.0 - filled_ratio)
	track.add_child(empty)
	parent.add_child(track)

## Right-dock "Load" group: capacity figures for the most heavily loaded land leg (the last leg wins ties), with the load bar, and a note that load slowing is already inside each leg's rate.
func _build_load_group(body: Control, plan: Dictionary) -> void:
	var g := DccWidgets.section(body, "Load")
	var results: Array = plan.get("results", [])
	var worst_cap: Dictionary = {}
	var worst_trace: Array = []
	var worst_ratio := 0.0
	for r in results:
		var d: Dictionary = r
		var land: Dictionary = d.get("land", {})
		if land.is_empty():
			continue
		var lr := float(land.get("load_ratio", 0.0))
		if lr >= worst_ratio:
			worst_ratio = lr
			worst_cap = land.get("capacity", {})
			worst_trace = land.get("trace", [])
	if worst_cap.is_empty():
		DccWidgets.note(g, "No land leg computed for this journey -- capacity is a land-transport concept (river/sea legs report crew and hold instead, see Vessels below).")
	else:
		_bar(g, worst_ratio)
		_kv_row(g, "cargo · supplies", "%s · %s kg" % [
			_fmt_thousands(float(_plan_values.get("cargo_kg", 0.0)), 0), _fmt_thousands(float(worst_cap.get("fodder", 0.0)) + float(worst_cap.get("human_food", 0.0)), 0)])
		_kv_row(g, "capacity", "%s kg" % _fmt_thousands(float(worst_cap.get("capacity", 0.0)), 0))
		var carriers: Array[String] = []
		for pair in [["donkey", "donkeys"], ["mule", "mules"], ["camel", "camels"], ["horse", "horses"],
				["carts", "carts"], ["wagons", "wagons"], ["travois", "travois"], ["sleds", "sleds"]]:
			var n := int(_plan_values.get(pair[0], 0))
			if n > 0:
				carriers.append("%d %s" % [n, pair[1]])
		_kv_row(g, "carriers", " · ".join(carriers) if not carriers.is_empty() else "none carried")
		_kv_row(g, "load", "%.0f%% of capacity" % (worst_ratio * 100.0), "block" if worst_ratio >= 1.0 else ("warn" if worst_ratio >= 0.7 else "text"))
	## `_rate_suffix()` rather than a written `km/day`: the note points at the
	## stage matrix's rate column, and a note naming a column heading that no
	## longer reads that way sends the reader looking for a column that is not
	## there.
	##
	## Corrected 2026-09-24 (`ALIGNMENT_AUDIT.md` B15): it said the plan
	## returns no load term. Every land leg's `trace` carries one
	## (`jp_calc_land`'s `term("load", ..., load_mod_final)`), so the worst-loaded
	## leg's factor is read here; with no such term (no land leg, or an older
	## library) the sentence simply omits the number.
	var load_factor := -1.0
	for t in worst_trace:
		if String((t as Dictionary).get("key", "")) == "load":
			load_factor = float((t as Dictionary).get("factor", -1.0))
			break
	if load_factor >= 0.0:
		DccWidgets.note(g, ("Load slows the most heavily loaded land leg to %.0f%% of its unloaded "
			+ "pace. That is already folded into each leg's own %s.") % [load_factor * 100.0, _rate_suffix("day")])
	else:
		DccWidgets.note(g, "Any slowing from load is already folded into each leg's own %s." % _rate_suffix("day"))

## Right-dock "Supply reach" group: days carried (the shortest capped pack when a leg cannot carry the full `supply_days`, Ruling BS), longest gap, desert distance, stops needed and the reach bar. The resupply accept/decline prompts live in `_build_resupply_group()`, not here.
func _build_supply_group(body: Control, plan: Dictionary) -> void:
	var g := DccWidgets.section(body, "Supply reach")
	var reach: Dictionary = plan.get("resupply_reach", {})
	if reach.is_empty():
		DccWidgets.note(g, "No resupply-reach figure for this journey.")
		return
	## Ruling BS: a leg whose full `supply_days` would not fit carries less
	## (`land.carry_days`, `carry_capped`) -- the row names the shortest
	## such pack, since the form's own number is no longer what leaves.
	var carried_days := float(_plan_values.get("supply_days", 0.0))
	var capped := false
	for r in plan.get("results", []):
		var land: Dictionary = (r as Dictionary).get("land", {})
		if bool(land.get("carry_capped", false)) and land.has("carry_days"):
			carried_days = minf(carried_days, float(land.get("carry_days")))
			capped = true
	## `required_km` is `resupply_reach`'s own supply_days x speed, so it is
	## only printed beside the uncapped figure it was computed from.
	if capped:
		_kv_row(g, "carried · capped by load", "%.0f d" % carried_days, "warn")
	else:
		_kv_row(g, "carried", "%.0f d · %s" % [carried_days, DccUnits.format_thousands(float(reach.get("required_km", 0.0)))])
	var gap := float(reach.get("max_gap_km", 0.0))
	## Both terms canonical km, so the division is a length over a rate and
	## gives days -- converting either here would leave the ratio unchanged and
	## the arithmetic harder to read. The DISPLAY of `gap` converts below.
	var gap_km_per_day := float(plan.get("avg_km_day", 1.0))
	var gap_days := gap / maxf(1.0, gap_km_per_day)
	_kv_row(g, "longest gap", "%.1f d · %s" % [gap_days, DccUnits.format_thousands(gap)], "warn" if bool(reach.get("unmet", false)) else "text")
	## The LABEL carried the unit here -- `desert km` names what its value is
	## measured in, so it follows the preference with the number.
	_kv_row(g, "desert %s" % DccUnits.suffix(), DccUnits.format_thousands(float(plan.get("desert_km", 0.0))))
	_kv_row(g, "stops needed", str(int(reach.get("stops", 0))), "block" if bool(reach.get("unmet", false)) else "text")
	_build_reach_bar(g, plan, reach)
	DccWidgets.note(g, "Foraging offset is not broken out as a separate figure by jp_plan -- it is already folded into the food/water totals above.")

## Ruling BS (owner, 2026-09-28): the resupply stops the route needs, each
## with Accept / Decline. Built from the existing results vocabulary only --
## a `DccWidgets.section`, `_kv_row` readouts, a ghost note and
## `DccWidgets.action` buttons in an `HFlowContainer` (the verdict card's own
## resolution row, and for its measured reason: a flow takes its widest
## button, a box the sum of them).
##
## Accept sends the suggestion Dictionary back unchanged as one of
## `jp_compute`'s `resupply_accepted` and recomputes: the engine then restocks
## there and adds the stop's own days to `total_days` (and so to the cost).
## Decline is local -- the engine still counts the stop as needed, so the
## verdict keeps saying so; the row only stops asking. Nothing is drawn when
## the carried provisions reach every settlement, which is the common case.
func _build_resupply_group(body: Control, plan: Dictionary) -> void:
	var sugg: Array = plan.get("resupply_suggestions", [])
	var block: Dictionary = plan.get("supply_block", {})
	if sugg.is_empty() and block.is_empty():
		return
	var g := DccWidgets.section(body, "Resupply stops")
	if not block.is_empty():
		var bl := DccWidgets.note(g, "%s %s" % [DccIcons.SYMBOLS["blocked"], _supply_block_text(block)])
		bl.add_theme_color_override("font_color", DccTheme.c("block"))
	for s in sugg:
		var d: Dictionary = s
		var key := String(d.get("key", ""))
		var accepted := bool(d.get("accepted", false))
		var declined := not accepted and _resupply_declined.has(key)
		var state := "accepted" if accepted else ("declined" if declined else "suggested")
		_kv_row(g, "%s · %s" % [String(d.get("name", "settlement")), DccUnits.format_thousands(float(d.get("at_km", 0.0)))],
			## Cost in day-wages, the Cost group's own unit, unsuffixed there too.
			"%s · +%.0f d · %s" % [state, float(d.get("days", 0.0)), _fmt_wages(float(d.get("cost", 0.0)))],
			"accent" if accepted else ("text_ghost" if declined else "warn"))
		var restocks: PackedStringArray = d.get("restocks", PackedStringArray())
		var row := HFlowContainer.new()
		row.add_theme_constant_override("h_separation", 8)
		row.add_theme_constant_override("v_separation", 4)
		row.add_child(DccTheme.mono_label("restocks %s" % " · ".join(restocks), "text_ghost", DccTheme.FS_TINY))
		if accepted:
			DccWidgets.action(row, "remove stop", func():
				for i in range(_resupply_accepted.size() - 1, -1, -1):
					if String((_resupply_accepted[i] as Dictionary).get("key", "")) == key:
						_resupply_accepted.remove_at(i)
				_compute())
		else:
			DccWidgets.action(row, "accept", func():
				var a := d.duplicate(true)
				a["accepted"] = true
				_resupply_accepted.append(a)
				_resupply_declined.erase(key)
				app.set_status("hint", "Resupply stop at %s accepted (+%.0f d)." % [String(d.get("name", "")), float(d.get("days", 0.0))], "accent")
				_compute(), true)
			if not declined:
				DccWidgets.action(row, "decline", func():
					_resupply_declined[key] = true
					_apply_result())
		g.add_child(row)
	DccWidgets.note(g, "Only a settlement extends how far the provisions last: water refills at every river, lake or oasis the route passes, and grazing is already taken off the fodder carried.")

## Ruling EU item 2: one sentence for what the way join did on a route
## (`route_get`'s `join` or `jp_reroute`'s): how many legs rode a way and the
## dearest leg's extra effort over its direct line, or that none could within the
## margin. Never invents a ratio: with no measured leg it says so.
func _join_text(join: Dictionary) -> String:
	var legs := int(join.get("legs", 0))
	var joined := int(join.get("joined_legs", 0))
	var margin := float(join.get("margin", 0.0))
	if not join.has("cost_ratio_max"):
		return "No leg of this route crosses land, so no way was joined."
	var spliced := int(join.get("spliced_runs", 0))
	if joined == 0 and spliced > 0:
		return "Drawn on the way it follows (%d stretch%s); no detour onto another way was worth more than +%d%% effort." % [
			spliced, "" if spliced == 1 else "es", roundi(margin * 100.0)]
	if joined == 0:
		return "No way led toward the destination within +%d%% effort, so the direct line was kept." % roundi(margin * 100.0)
	var extra := maxf(0.0, float(join["cost_ratio_max"]) - 1.0)
	return "Joined a way on %d of %d legs (at most +%d%% effort over the direct line); the stretches on a way are drawn on its own line." % [
		joined, legs, roundi(extra * 100.0)]

## Ruling EU item 3: grid cell indices (row-major, `gw` wide) as the grid
## points the route map draws in, one per cell -- the same `(c % gw, c / gw)`
## the engine splices a leg's cells in at (`river_stretch::jp_apply_river_legs`).
func _cells_to_points(cells: PackedInt32Array, gw: int) -> PackedVector2Array:
	var out := PackedVector2Array()
	if gw <= 0:
		return out
	for c in cells:
		out.append(Vector2(float(c % gw), float(c / gw)))
	return out

## Ruling EU item 3: an `HFlowContainer` row for an offer's buttons, so they wrap
## on a narrow dock and a phone instead of widening it (MISTAKES.md: a row of
## buttons is a panel's minimum width).
func _river_row(parent: Control) -> HFlowContainer:
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 8)
	row.add_theme_constant_override("v_separation", 4)
	parent.add_child(row)
	return row

## Ruling EU item 3: drops the accepted leg `key` from `_river_legs`.
func _remove_river_leg(key: String) -> void:
	for i in range(_river_legs.size() - 1, -1, -1):
		if String((_river_legs[i] as Dictionary).get("key", "")) == key:
			_river_legs.remove_at(i)

## Ruling EU item 3: a hull menu over an offer's or a leg's ranked `hulls` (one
## row per hull: `name`, `fits`, `days` or `reason`). The recommended hull is
## starred; a hull that cannot work the stretch is listed disabled with the
## planner's own refusal as its tooltip, so the user sees why. `on_pick` gets the
## chosen hull's name. `current` is the hull selected now.
func _hull_menu(parent: Control, hulls: Array, recommended: String, current: String, on_pick: Callable) -> OptionButton:
	var labels: Array = []
	var names: Array = []
	for h in hulls:
		var d: Dictionary = h
		var hull_name := String(d.get("name", ""))
		var star := "★ " if hull_name == recommended else ""
		## Ruling IP (HT-4): a hull of the rebalanced table names its draft (sent only
		## for those, never a 0) and whether it goes downstream only.
		var extra := ""
		if d.has("draft_m"):
			extra = " · draft %.1f m" % float(d["draft_m"])
			if bool(d.get("downstream_only", false)):
				extra += " · downstream only"
		labels.append("%s%s · %.1f d%s" % [star, hull_name, float(d.get("days", 0.0)), extra] if bool(d.get("fits", false))
			else "%s · cannot%s" % [hull_name, extra])
		names.append(hull_name)
	## `DccWidgets.choice`: the shell's own dropdown, so it takes the form's
	## type size and touch height (the phone fit walk scales it like every other).
	var ob := DccWidgets.choice(parent, "hull", labels, maxi(0, names.find(current)),
		func(i: int): on_pick.call(String(names[i])))
	for i in hulls.size():
		var d2: Dictionary = hulls[i]
		if not bool(d2.get("fits", false)):
			ob.set_item_disabled(i, true)
			ob.set_item_tooltip(i, String(d2.get("reason", "")))
	ob.tooltip_text = "Hull for this river stretch: days on the stretch, the recommended one starred."
	return ob

## Ruling EU item 3, the river stretches offered per stretch: one row per
## navigable stretch along the route that `jp_compute` measured as quicker
## (`river_offers`), with its direction, length along the route, the days it
## saves (an exact re-plan, `saving_days`) and a hull menu; "use river" adds it
## to `_river_legs` and recomputes, "decline" sends the key to the engine (`river_declined`) and recomputes, so the next candidate is measured.
## Accepted legs (`plan.river_legs_applied`) are listed first with "walk
## instead" and their own hull menu; a saved leg the engine could not apply is
## named with the engine's reason. On a journey that already travels by water,
## or where no stretch saves time, the engine's note stands in for the list.
## Nothing is drawn when the result carries no river key at all (a binary
## without the offers).
func _build_river_group(body: Control, plan: Dictionary) -> void:
	var offers: Array = _last_result.get("river_offers", [])
	var applied: Array = plan.get("river_legs_applied", [])
	var dropped: Array = plan.get("river_legs_dropped", [])
	if not _last_result.has("river_offers") and applied.is_empty() and dropped.is_empty():
		return
	var g := DccWidgets.section(body, "River stretches")
	for i in applied.size():
		var a: Dictionary = applied[i]
		var key := String(a.get("key", ""))
		var hull := String(a.get("vessel", ""))
		_kv_row(g, "#%d · river leg" % (i + 1), "sailing · %s" % (hull if hull != "" else "recommended hull"), "accent")
		## Ruling IM (scope Q7): a leg the drawn river does not cover keeps its traced
		## cells' km, and says so. `on_drawn` is sent only for a journey with the switch on.
		if a.has("on_drawn") and not bool(a["on_drawn"]):
			DccWidgets.note(g, "Measured along the traced channel cells: no drawn river covers this leg.")
		var stored: Dictionary = {}
		for l in _river_legs:
			if String((l as Dictionary).get("key", "")) == key:
				stored = l
		## The leg's ranked hulls come with the result (`river_legs_applied[i].hulls`), so a leg restored from a save has
		## its menu too; the copy stored from the offer is the fallback for a binary that does not send them.
		var hulls: Array = a.get("hulls", stored.get("hulls", []))
		## The menu on a row of its own: beside the buttons it is squeezed to a
		## few letters on the phone (measured 2026-11-13, `_jpwayriver_probe`).
		if not hulls.is_empty() and not stored.is_empty():
			_hull_menu(g, hulls, String(a.get("recommended", stored.get("recommended", ""))), hull, func(name: String):
				stored["vessel"] = name
				app.set_status("hint", "River leg #%d now sails a %s." % [i + 1, name], "accent")
				_compute())
		var row := _river_row(g)
		var n := i + 1
		DccWidgets.action(row, "walk instead", func():
			_remove_river_leg(key)
			app.set_status("hint", "River leg #%d removed; that stretch is walked again." % n, "text_dim")
			_compute())
	for d in dropped:
		var dd: Dictionary = d
		var lab := DccWidgets.note(g, "%s A saved river leg was not applied: %s" % [DccIcons.SYMBOLS["blocked"], String(dd.get("reason", ""))])
		lab.add_theme_color_override("font_color", DccTheme.c("warn"))
	## The engine measures at most `river_stretch::MAX_MEASURED` candidates per compute (after the accepted ones are set
	## aside); any beyond are counted, and said, so a bound never reads as "no more stretches".
	if _last_result.has("river_offers_unmeasured"):
		var unmeasured := int(_last_result["river_offers_unmeasured"])
		DccWidgets.note(g, ("1 more stretch along this route was" if unmeasured == 1 else "%d more stretches along this route were" % unmeasured)
			+ " not measured this time; accept or decline some to see them.")
	## The engine no longer returns a declined stretch, so it is said here, with a
	## way to offer them again (a decline is never a silent loss).
	if not _river_declined.is_empty():
		var nd := _river_declined.size()
		DccWidgets.note(g, ("1 stretch declined this session." if nd == 1 else "%d stretches declined this session." % nd))
		DccWidgets.action(_river_row(g), "offer declined again", func():
			_river_declined.clear()
			_compute())
	if offers.is_empty():
		if _last_result.has("river_offers_note") and applied.is_empty():
			DccWidgets.note(g, String(_last_result["river_offers_note"]))
		return
	var base := applied.size()
	var open: Array = []
	for i in offers.size():
		var o: Dictionary = offers[i]
		var key := String(o.get("key", ""))
		var declined := _river_declined.has(key)
		var recommended := String(o.get("recommended", ""))
		var pick := String(_river_pick.get(key, recommended))
		var num := base + i + 1
		_kv_row(g, "#%d · %s · %s" % [num, String(o.get("dir", "")), DccUnits.format_thousands(float(o.get("route_km", 0.0)))],
			"%s · saves %.1f d" % ["declined" if declined else "offered", float(o.get("saving_days", 0.0))],
			"text_ghost" if declined else "water")
		var terrains: PackedStringArray = o.get("terrains", PackedStringArray())
		var conds: PackedStringArray = o.get("conditions", PackedStringArray())
		## "why": the water types and currents on the stretch, and how directly
		## it runs along the route (route km per km of river; past 1 the river
		## cuts across bends the route makes, so it is said that way).
		var eta := float(o.get("eta", 0.0))
		var along := "cuts across the route's bends" if eta >= 1.0 else "%.0f%% as direct as the route" % (eta * 100.0)
		## Ruling IM: the current of each of the leg's stages in km/h beside its label
		## (`currents_kmh` is sent only when every stage has one), and when the
		## recommended hull is hauled from the bank against it.
		var cur_text := " → ".join(conds)
		if o.has("currents_kmh"):
			var cs: PackedFloat64Array = o["currents_kmh"]
			var parts: PackedStringArray = []
			for k in conds.size():
				parts.append("%s %s km/h" % [conds[k], _signed_kmh(cs[k])] if k < cs.size() else conds[k])
			cur_text = " → ".join(parts)
		if bool(o.get("tracking", false)):
			cur_text += " · tracked from the bank"
		## Ruling IP (HT-4; owner 2026-11-30: depth is a number for the planner, never
		## drawn on the map): the stretch's shallowest depth, which the draft gate reads.
		if o.has("depth_m"):
			cur_text += " · depth ~%.1f m" % float(o["depth_m"])
		DccWidgets.note(g, "%s · %s · %s" % [" → ".join(terrains), cur_text, along])
		if declined:
			continue
		open.append(o)
		_hull_menu(g, o.get("hulls", []), recommended, pick, func(name: String):
			_river_pick[key] = name)
		var row := _river_row(g)
		DccWidgets.action(row, "use river", func():
			var leg := o.duplicate(true)
			leg["vessel"] = String(_river_pick.get(key, recommended))
			_river_legs.append(leg)
			app.set_status("hint", "River stretch #%d accepted: a %s, about %.1f d saved." % [num, String(leg["vessel"]), float(o.get("saving_days", 0.0))], "accent")
			_compute(), true)
		DccWidgets.action(row, "decline", func():
			_river_declined[key] = true
			## Recompute, not just redraw: the engine frees the declined stretch's
			## slot and measures the next candidate on this compute.
			_compute())
	if open.size() > 1:
		DccWidgets.action(_river_row(g), "use all recommended", func():
			## Each offer was measured alone, so taking several is re-planned
			## as a whole; the engine drops any that overlap the first taken.
			for o2 in open:
				var leg2: Dictionary = (o2 as Dictionary).duplicate(true)
				leg2["vessel"] = String(leg2.get("recommended", ""))
				_river_legs.append(leg2)
			app.set_status("hint", "Accepted %d river stretches with their recommended hulls." % open.size(), "accent")
			_compute())
	## Ruling JQ item 2: a journey planned with the rebalanced hull table (`hull_table_io`) is recommended the fastest hull
	## that can work the whole stretch (cost decides only a tie in days); an older journey keeps the 10% rule.
	var pick_rule := "the fastest" if bool(_plan_values.get("hull_table_io", false)) else "the cheapest within 10% of the fastest"
	DccWidgets.note(g, "Each saving is a full re-plan with that one stretch sailed. The recommended hull is %s that can work the whole stretch." % pick_rule)

## Ruling EU item 2: `way_spans`' `class` keys as the words the stretch list
## prints (`ancient` is the generated village connector, drawn as a track).
const _WAY_CLASS_LABEL := {"highway": "highway", "regional": "regional road", "road": "road",
	"track": "track", "ancient": "old track", "sealane": "sea lane"}

## Ruling EU item 2: the stretches of the planned route that ride a way
## (`jp_compute`'s `way_spans`), longest first, each "on <name> (<class>)" and
## its length, and what the way join did when the route was committed
## (`route_get`'s `join`, present only when it ran this session). Nothing is
## drawn for a route that rides no way and was not joined this session.
func _build_ways_group(body: Control) -> void:
	var spans: Array = (_last_result.get("way_spans", []) as Array).duplicate()
	var join: Dictionary = bridge.route_get(_route_index).get("join", {}) if _route_index >= 0 else {}
	if spans.is_empty() and join.is_empty():
		return
	var g := DccWidgets.section(body, "On ways")
	if not join.is_empty():
		DccWidgets.note(g, _join_text(join))
	spans.sort_custom(func(a, b): return float(a.get("km", 0.0)) > float(b.get("km", 0.0)))
	var total := 0.0
	for sp in spans:
		total += float((sp as Dictionary).get("km", 0.0))
	var shown := mini(spans.size(), 6)
	for k in shown:
		var d: Dictionary = spans[k]
		var cls := String(_WAY_CLASS_LABEL.get(String(d.get("class", "")), "way"))
		## A raw network edge has no name of its own (the key is absent).
		var label := "on %s (%s)" % [String(d["name"]), cls] if d.has("name") else "on an unnamed %s" % cls
		_kv_row(g, label, DccUnits.format_thousands(float(d.get("km", 0.0))))
	if spans.size() > shown:
		DccWidgets.note(g, "and %d shorter stretches" % (spans.size() - shown))
	if not spans.is_empty():
		_kv_row(g, "on ways in all", DccUnits.format_thousands(total), "accent")

## JP-12 (§8: "per-leg bar with resupply ticks") -- `resupply_reach` itself
## carries no per-stop positions (`required_km`/`max_gap_km`/`stops`/`unmet`
## are route-wide scalars), but `plan.stops` does, via the same
## `_stop_fractions()` chord-length projection the stops strip above already
## uses. One segment per gap between consecutive resupply stops (route ends
## counting as the first/last boundary), lit `block` when that specific leg's
## own distance would outrun `required_km` -- the carry range this journey's
## `supply_days` actually give it -- `accent` otherwise, with a tick between
## every pair of segments marking the stop itself. Real geometry, not the
## single worst-gap figure the kv rows above already show; this is what
## "per-leg", plural, adds.
func _build_reach_bar(parent: Control, plan: Dictionary, reach: Dictionary) -> void:
	var stops: Array = plan.get("stops", [])
	var total_km := float(plan.get("km", 0.0))
	if stops.is_empty() or total_km <= 0.0 or _route_index < 0:
		return
	var pts: PackedVector2Array = bridge.route_get(_route_index).get("points", PackedVector2Array())
	var fracs := _stop_fractions(stops, pts)
	var required_km := float(reach.get("required_km", 0.0))

	var track := HBoxContainer.new()
	track.custom_minimum_size.y = 6
	track.add_theme_constant_override("separation", 0)
	var bounds := PackedFloat64Array([0.0])
	bounds.append_array(fracs)
	bounds.append(1.0)
	for i in range(bounds.size() - 1):
		var seg_frac: float = bounds[i + 1] - bounds[i]
		if seg_frac > 0.0:
			var seg_km: float = seg_frac * total_km
			var seg := ColorRect.new()
			seg.color = DccTheme.c("block") if (required_km > 0.0 and seg_km > required_km) else DccTheme.c("accent")
			seg.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			seg.size_flags_stretch_ratio = maxf(0.001, seg_frac)
			seg.tooltip_text = "%s leg" % DccUnits.format_thousands(seg_km)
			track.add_child(seg)
		if i < bounds.size() - 2:   ## a tick at every interior boundary -- a real stop, not a route end
			var tick := ColorRect.new()
			tick.color = DccTheme.c("bg")
			tick.custom_minimum_size.x = 2
			track.add_child(tick)
	parent.add_child(track)

## The reference's own cost formatter (line 19855): `1.2k` past a thousand,
## whole numbers past a hundred, one decimal below.
func _fmt_wages(v: float) -> String:
	if v >= 1000.0:
		return "%.1fk" % (v / 1000.0)
	return ("%.0f" % v) if v >= 100.0 else ("%.1f" % v)

## JP-04. `jp_compute`'s own `cost` key -- `jp_plan_cost` -> the milestone-3
## `jp_journey_cost` that nothing used to call. Empty on a blocked journey,
## which is the reference's own `null` (it bails on `plan.blocked` before
## pricing anything), not a missing binding.
func _build_cost_group(body: Control) -> void:
	var g := DccWidgets.section(body, "Cost")
	var cost: Dictionary = _last_result.get("cost", {})
	if cost.is_empty():
		DccWidgets.note(g, "No cost for a blocked journey -- jpJourneyCost returns null when any stage is impassable, because there is no trip to price. Clear the block above and this fills in.")
		return
	var plan: Dictionary = _last_result.get("plan", {})
	var total := float(cost.get("total", 0.0))
	var cargo_t := float(cost.get("cargo_t", 0.0))
	## Tonnes stay tonnes -- a mass is not a linear map distance; the route
	## length beside it converts.
	_kv_row(g, "carriage", "%s  (%.2f t over %s)" % [
		_fmt_wages(float(cost.get("carriage", 0.0))), cargo_t, DccUnits.format_thousands(float(plan.get("km", 0.0)))])
	_kv_row(g, "wages", "%s  (%d × %.0f d)" % [
		_fmt_wages(float(cost.get("wages", 0.0))), int(_plan_values.get("group_size", 1)), float(cost.get("days", 0.0))])
	if float(cost.get("crew", 0.0)) > 0.0:
		_kv_row(g, "crew", _fmt_wages(float(cost.get("crew", 0.0))))
	if float(cost.get("upkeep", 0.0)) > 0.0:
		_kv_row(g, "animals & vehicles", _fmt_wages(float(cost.get("upkeep", 0.0))))
	if float(cost.get("tolls", 0.0)) > 0.0:
		var borders := int(cost.get("borders", 0))
		_kv_row(g, "tolls", "%s  (%d frontier%s)" % [_fmt_wages(float(cost.get("tolls", 0.0))), borders, "" if borders == 1 else "s"])
	if float(cost.get("transship", 0.0)) > 0.0:
		_kv_row(g, "transshipment", "%s  (%d)" % [_fmt_wages(float(cost.get("transship", 0.0))), int(plan.get("transshipments", 0))])
	_kv_row(g, "total", "%s day-wages" % _fmt_wages(total), "text_bright")
	## **The one distance-bearing figure in this view that stays canonical, and
	## it is a deliberate refusal rather than a miss.** Every other readout here
	## is a length or a length-per-day, which `DccUnits.to_unit()` converts by
	## dividing; this is day-wages per tonne-**kilometre**, an INVERSE length,
	## which needs the same factor MULTIPLIED in. `DccUnits` exposes no helper
	## for that -- `format`, `format_adaptive` and `format_thousands` all divide
	## once, `format_area` squares -- and hand-rolling `ptk * KM_PER_MI` here
	## would put a second copy of the conversion table in a file that is not
	## the one that owns it. Reported upward instead; the label names its own
	## unit meanwhile, so the number is readable rather than ambiguous.
	var ptk := float(cost.get("per_tonne_km", -1.0))
	if ptk >= 0.0:
		_kv_row(g, "per tonne-km", "%.3f" % ptk, "text_dim")
	var be := float(cost.get("break_even_per_tonne", -1.0))
	if be >= 0.0:
		DccWidgets.note(g, "The cargo must fetch at least %s day-wages per tonne more at the destination than it cost at the origin, simply to cover this journey." % _fmt_wages(be))
	else:
		DccWidgets.note(g, "No trade cargo -- this is the cost of moving the party itself.")
	DccWidgets.note(g, "Priced in day-wages (one day of unskilled labour), never a currency: the land/river/sea carriage ratios follow Diocletian's Price Edict, which this engine already uses for food logistics, while the absolute level of money in a world is the owner's to set. Tolls are approximated from territory changes along the route (JpDerivedStage.claimed_frac crossing 0.5), and the reference labels that an approximation itself.")

## Right-dock "Vessels" group: for every water stage, vessel, hold used, crew and sailing window from `results[i].water`, then the vessel reference matrix. Shows a "No water legs" note when the route has none.
func _build_vessels_group(body: Control, plan: Dictionary) -> void:
	var g := DccWidgets.section(body, "Vessels · water legs")
	var stages: Array = plan.get("stages", [])
	var results: Array = plan.get("results", [])
	var any := false
	for i in stages.size():
		var r: Dictionary = results[i] if i < results.size() else {}
		var water: Dictionary = r.get("water", {})
		if water.is_empty():
			continue
		any = true
		var s: Dictionary = stages[i]
		_kv_row(g, "stage %02d · %s" % [i + 1, String(s.get("cat", "water"))], String(water.get("transport_label", "?")))
		_kv_row(g, "hold used", "%s / %s kg" % [
			_fmt_thousands(float(_plan_values.get("cargo_kg", 0.0)), 0), _fmt_thousands(float(water.get("hold_kg", 0.0)), 0)])
		_kv_row(g, "crew", str(int(water.get("crew", 0))))
		# JP-09. `jp_water_window(cat, terrain)` -- hours actually under way
		# per day on this water type, which is a factor of the leg's own
		# daily_km rather than a label bolted beside it.
		_kv_row(g, "sailing window", "%.0f h/day · %s" % [
			float(water.get("sailing_window_h", 0.0)), String(s.get("terrain", ""))], "water")
	if not any:
		DccWidgets.note(g, "No water legs on this route.")
	else:
		DccWidgets.note(g, "The sailing window is the engine's own jp_water_window for each water type (a sheltered bay is worked in daylight; open sea is stood through the night), not the vessel's Travel Library \"sailing window\" field -- nothing in the engine couples the two, and pretending otherwise would invent a model.")
	_build_vessel_matrix_groups(body, plan, any)

## JP-17. `jp_vessel_matrix` (reference line 17984) -- `PARITY_AUDIT.md` §23
## F13: ported with milestone 2, called by nothing until 2026-08-26.
##
## The reference draws two views of this one pure table (line 19883) and both
## are built here, for its own stated reason: *"when the route HAS water, the
## vessels are scored on this route's own water types and the ones that
## cannot make it say why; with no water stages it falls back to the general
## reference, so the information is reachable from any route."*
##
## - **On this route** — every hull's speed and days over *these* legs, ranked,
##   with the ones that cannot make it named and dimmed. Only when the route
##   has water legs. The speed is drawn in whatever `Preferences ▸ Units`
##   holds (`_rate_text()`); the engine figure behind it is km/day, as
##   everywhere else here.
## - **By water type** — the full hull x water grid, collapsed by default.
##   The fastest hull per column is lit in accent, which is the whole point:
##   an open-sea passage sails through the night (22 h) while a sheltered bay
##   is daylight-limited (9 h), so hull speed and hull rating pull against
##   each other and the fastest vessel is **not** the same everywhere.
##
## The grid scrolls horizontally inside the dock rather than widening it --
## same discipline the stops strip already had to learn (see its own note).
func _build_vessel_matrix_groups(body: Control, plan: Dictionary, has_water: bool) -> void:
	var vm := _vessel_matrix_data()
	if vm.is_empty():
		return
	var waters: Array = vm.get("waters", [])
	var vessels: Array = vm.get("vessels", [])
	if waters.is_empty() or vessels.is_empty():
		return
	var current := String(_plan_values.get("vessel", ""))

	if has_water:
		_build_vessels_on_route(body, plan, waters, vessels, current)

	var g := DccWidgets.group(body, "vessel reference · speed by water", false)
	## The grid's cells carry no suffix of their own -- this note is the LEGEND
	## that names the unit for the whole hull x water table, so it follows the
	## preference with them.
	DccWidgets.note(g, "%s per water type: cruise x that water's sailing window x the fraction of cruise the hull realises. A dash is a hull not rated for that water at all -- a different statement from slow. Lit = fastest hull for that water." % _rate_suffix("day"))
	## Ruling IP (HT-4, `HULL_TABLE_SCOPE.md` §7): a draft column, only for a journey planned with the
	## rebalanced hull table (`hull_table_io`), whose depth gate reads it; without the switch the
	## reference has no draft and no column is drawn. A hull the table does not model on a river (a sea
	## hull: no `draft_m` key from the engine) gets a dash, never a 0.
	var show_draft := bool(_plan_values.get("hull_table_io", false)) and vessels.any(func(v): return (v as Dictionary).has("draft_m"))
	if show_draft and vm.has("draft_margin"):
		DccWidgets.note(g, "Draft (m): a river hull works a stage only where the river is at least %.1f x its draft deep, a planner number the map never draws. A dash is a sea hull: the table never takes one up a river." % float(vm["draft_margin"]))
	var grid := GridContainer.new()
	grid.columns = waters.size() + 1 + (1 if show_draft else 0)
	grid.add_theme_constant_override("h_separation", 4)
	grid.add_theme_constant_override("v_separation", 3)
	grid.add_child(DccTheme.mono_label("vessel", "text_dim", DccTheme.FS_MICRO, 1, true))
	if show_draft:
		grid.add_child(DccTheme.mono_label("draft m", "text_dim", DccTheme.FS_MICRO, 1, true))
	for w in waters:
		grid.add_child(DccTheme.mono_label(_water_column_label(w), "text_dim", DccTheme.FS_MICRO, 1, true))
	for v in vessels:
		var vd: Dictionary = v
		var vname := String(vd.get("name", ""))
		var is_current := vname == current
		grid.add_child(DccTheme.mono_label(("%s%s" % ["> " if is_current else "", vname]), "accent" if is_current else "text", DccTheme.FS_MICRO))
		if show_draft:
			if vd.has("draft_m"):
				grid.add_child(DccTheme.mono_label("%.1f" % float(vd["draft_m"]), "text", DccTheme.FS_MICRO))
			else:
				grid.add_child(DccTheme.mono_label("—", "text_ghost", DccTheme.FS_MICRO))
		var cells: PackedFloat64Array = vd.get("cells", PackedFloat64Array())
		for ci in waters.size():
			var km: float = cells[ci] if ci < cells.size() else -1.0
			if km < 0.0:
				grid.add_child(DccTheme.mono_label("—", "text_ghost", DccTheme.FS_MICRO))
				continue
			var best := String((waters[ci] as Dictionary).get("best_vessel", ""))
			grid.add_child(DccTheme.mono_label("%.0f" % DccUnits.to_unit(km), "accent" if best == vname else "text_dim", DccTheme.FS_MICRO))
	var scroll := ScrollContainer.new()
	scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.custom_minimum_size.y = grid.get_combined_minimum_size().y
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(grid)
	g.add_child(scroll)

## The route-aware half: each hull totalled over *this* journey's water legs.
func _build_vessels_on_route(body: Control, plan: Dictionary, waters: Array, vessels: Array, current: String) -> void:
	var stages: Array = plan.get("stages", [])
	## (cat, terrain) -> column index in `waters`, so a leg finds its own
	## column rather than this file restating the water vocabulary.
	var col: Dictionary = {}
	for i in waters.size():
		var w: Dictionary = waters[i]
		col["%s|%s" % [String(w.get("cat", "")), String(w.get("terrain", ""))]] = i
	var legs: Array = []
	var water_km := 0.0
	for s in stages:
		var sd: Dictionary = s
		if String(sd.get("cat", "")) == "land":
			continue
		var key := "%s|%s" % [String(sd.get("cat", "")), String(sd.get("terrain", ""))]
		if not col.has(key):
			continue
		legs.append({"col": int(col[key]), "km": float(sd.get("km", 0.0)), "terrain": String(sd.get("terrain", ""))})
		water_km += float(sd.get("km", 0.0))
	if legs.is_empty() or water_km <= 0.0:
		return

	var scored: Array = []
	for v in vessels:
		var vd: Dictionary = v
		var cells: PackedFloat64Array = vd.get("cells", PackedFloat64Array())
		var days := 0.0
		var blocked_on := ""
		for leg in legs:
			var l: Dictionary = leg
			var ci: int = l["col"]
			var km: float = cells[ci] if ci < cells.size() else -1.0
			if km <= 0.0:
				blocked_on = String(l["terrain"])
				break
			days += float(l["km"]) / km
		scored.append({
			"name": String(vd.get("name", "")),
			"ok": blocked_on == "" and days > 0.0,
			"why": blocked_on,
			"days": days,
			"kmday": (water_km / days) if (blocked_on == "" and days > 0.0) else 0.0,
			"hold": float(vd.get("cargo_kg", 0.0)),
			"crew": int(vd.get("crew", 0)),
		})
	scored.sort_custom(func(a, b):
		if bool(a["ok"]) != bool(b["ok"]):
			return bool(a["ok"])
		return float(a["kmday"]) > float(b["kmday"]))

	var g := DccWidgets.group(body, "vessels on this route", false)
	DccWidgets.note(g, "%s of water across %d leg(s). Speed is cruise x that water's sailing window x the fraction of cruise it realises -- cargo and weather aside, this is the ranking that matters." % [DccUnits.format_thousands(water_km), legs.size()])
	for s in scored:
		var sd: Dictionary = s
		var vname := String(sd["name"])
		var mark := "> " if vname == current else ""
		if bool(sd["ok"]):
			_kv_row(g, "%s%s" % [mark, vname], "%s · %.1f d" % [_rate_text(float(sd["kmday"]), 0), float(sd["days"])],
				"accent" if vname == current else "text")
		else:
			_kv_row(g, "%s%s" % [mark, vname], "%s cannot enter %s" % [DccIcons.SYMBOLS["blocked"], String(sd["why"])], "text_ghost")

## The reference's own column abbreviation (line 19921): a water-type name
## with its "River with "/"River " prefix stripped, so nine columns fit.
func _water_column_label(w: Variant) -> String:
	var d: Dictionary = w
	var t := String(d.get("terrain", ""))
	if t.begins_with("River with "):
		return t.substr(11)
	if t.begins_with("River "):
		return t.substr(6)
	return t

## `jp_vessel_matrix()`, fetched once per session. Empty on a binary without
## the binding, which is the same "rebuild cartalith-godot" state every other
## `has_method` guard in this file reports by simply drawing nothing.
func _vessel_matrix_data() -> Dictionary:
	if not _vessel_matrix.is_empty():
		return _vessel_matrix
	if not _bound:
		return {}
	## Through the bridge -- see `_pack_range()` for why the inline `has_method`
	## probe this replaces was the wrong shape.
	_vessel_matrix = bridge.jp_vessel_matrix()
	return _vessel_matrix

## JP-05. `GUI_GAP_REGISTER.md` §7.12's own proposal, built as an inline
## group rather than the spec's `⧉` window: one row per multiplicative term
## in the engine's application order, in four columns -- the step, the panel
## its input is read off, the factor, and the running value. The rows come
## from `land.trace`/`water.trace` -- structured factors, not the reference's
## `formula` prose string, which stays out of the engine on purpose.
##
## **The running column counts DAYS, not km/day, and that is the whole point
## of the screen.** The complaint a trace answers is never "what is the
## answer" but *"why is this leg three days"*, so the chain starts at the
## stage's own length and every substitution shows what the leg's duration
## becomes once that term is applied -- Excel's Evaluate Formula, one
## substitution at a time. `days == km / daily_km` on every path
## (`jp_calc_land`'s convergence loop assigns `daily_km` and `days` together
## on both its exits; `jp_calc_water`'s `trip_days` likewise), so dividing the
## length by the running product is the calculator's own arithmetic rather
## than a re-derivation on this side.
##
## **The last row is a reconciliation and it is drawn with a real value.** A
## trace whose steps do not multiply out to the headline has been caught
## lying, which is worse than not having one, so the residual against the
## `days` the stage matrix and the inspector footer already print is a row
## rather than an assumption. Measured 2026-09-06 over seeds 483920 / 77021 /
## 4242 on every unblocked leg of all three, land and water --
## `_jptraceshot_probe.gd` reads the drawn cell on **29 legs** and
## `_jptrace_probe.gd` recomputes the arithmetic to twelve decimals -- and it
## is **0.000000000000 d on every one of them**, as is `∏ factor - daily_km`.
##
## **Exactly zero is more than the engine promises, which is why the row is
## drawn rather than assumed.** `cartalith-civ`'s
## `the_calculation_trace_reproduces_daily_km_on_every_leg` -- the single test,
## despite `JpTerm`'s doc calling it *"both"* -- asserts a **tolerance**,
## `(product - daily_km).abs() < 1e-9 * daily_km.max(1.0)`, not equality. So
## nothing guarantees this cell reads `+0.000000`; it reads that because the
## shell multiplies the same `f64` factors in the same order the calculator
## did. A world where it does not is exactly what the row exists to surface.
##
## **A land leg has no `crossing` row, and that is the engine's answer rather
## than a gap in this table.** `jp_calc_water`'s `sailing window` is the only
## crossing-shaped factor either calculator applies; `jp_calc_land` applies
## none, and a stage's river crossings (`JpDerivedStage::rx`, summed into
## `plan.riv_x`) never reach `daily_km` or `days` at all -- their only
## consumer is a verdict reason pushed at `plan.riv_x >= 6`. So a ford costs
## this model nothing in time, and inventing a row to say otherwise would put
## a number on screen the calculator does not have.
##
## **Nothing here is a new engine call.** `land.trace`/`water.trace` already
## cross the boundary and this function already read them; the source column
## is assembled from controls this shell already draws.
##
## The row that scheduled this expected the reconciliation to be non-zero, on
## the premise that only six of a leg's terms are visible to the shell and the
## rest live inside `jp_plan_full` (the planner's own call is `jp_plan_full`,
## not its vessel-less `jp_plan_ex` sibling -- see `EngineBridge.jp_compute`).
## Measured, that premise is false in both
## directions and the numbers are worth keeping: **every** term crosses (14 on
## a land leg, 8 on a water one), and the six that premise named -- length,
## terrain, pace, load, weather, crossing -- account between them for only a
## **1/25.8 to 1/49.3 share of a land leg's speed and 1/3.4 to 1/4.0 of a
## water leg's**. A six-row trace would have been wrong by that factor; this
## one is not, because it drops no term.
const _TRACE_TERMS := {
	## `key` -> {label, field, party, stage}.
	##
	## `label` is the human name -- `JpTerm`'s own doc splits it that way
	## (*"Stable machine key ... Godot owns the human label"*).
	##
	## **`party`/`stage` quote a section title VERBATIM as a locator, not a literal -- `DccTheme.header()` upper-cases and prefixes a section sigil, and `Stage matrix` is the centre pane's own header rather than a section at all, so none of the seven is drawn character-for-character**
	## -- `Party · Traveler`, `Carriage`, `Season & weather`, `Route
	## conditions`, `Load`, `Vessels · water legs`, `Stage matrix` -- because a
	## source cell is only worth a column if the reader can find the control it
	## names by looking for that exact string. A tidier invented locator
	## ("Party · Carriage", say, which is not a heading anywhere) reads better
	## and cannot be searched for.
	##
	## `field` is the plan key that drives the term, so a stage carrying an
	## override for it sources to the **stage inspector's** own row rather
	## than the party form's; `""` means no control drives it and `party`
	## then names whatever surface does show the input. Both branches are
	## real and both are exercised (`_jptraceshot_probe.gd` plants an
	## override and re-reads the column).
	##
	## Where nothing in this shell shows the input at all, `party` is `""`
	## and `_trace_source()` dashes the cell with that as its reason instead
	## of naming a panel that does not carry the number. `column` is the only
	## such term: `col_km`/`col_mod` reach no readout in this shell (grep
	## returns the trace itself and nothing else), and their only other
	## surface is a verdict reason the engine pushes solely when `col_mod <
	## 0.75`.
	"base": {"label": "base rate", "field": "transport",
		"party": "Carriage · Transport", "stage": "Travel mode"},
	"hours": {"label": "hours on the road", "field": "hours",
		"party": "Party · Traveler · Hours/day (land)", "stage": "Hours/day"},
	"sailing window": {"label": "crossing · sailing window", "field": "",
		"party": "Vessels · water legs · sailing window", "stage": ""},
	"terrain": {"label": "terrain rate", "field": "",
		"party": "Stage matrix · terrain · biome", "stage": ""},
	"route": {"label": "road quality", "field": "route_cond",
		"party": "Route conditions · Road quality", "stage": "Road quality"},
	## Ruling CD item 2 (batch 3, 2026-10-11): the engine emits a `slope` term
	## (`cartalith-civ`'s `jp_calc_land`, `term("slope", "<n> % grade · <u> %
	## up / <d> % down[ · on a way]", factor)`) on a LAND leg whose stage
	## carries slope data (every land row, `Hills` / `Mountain Trails`
	## included), and on no other leg -- so this row is only ever looked up for
	## those. The factor is
	## Tobler's (1993) hiking function normalised to flat ground, signed since
	## Ruling CG (downhill faster than uphill, a steep descent slow again): the
	## stage's km split into a climb and a descent at its mean grade, each
	## priced on Tobler's curve, combined as a harmonic mean, the grade halved
	## on a way (`cartalith_civ::jp_slope_mod`); hence the label.
	##
	## **No plan field drives it** (`field` is `""`): slope is measured off the
	## terrain, not chosen on any form, so no stage override can re-point it at
	## the inspector the way `route_cond` can. The one control that SHOWS the
	## input is the stage inspector's footer strip, whose `slope` stat
	## (`_rebuild_inspector`) prints the same `slope_grade` the term's detail
	## quotes -- hence `party` names that surface and `stage` stays `""`.
	## Before this row existed the source cell read `no source mapped for
	## slope` (the gap `_trace_source`'s own fallback exists to expose).
	"slope": {"label": "slope (Tobler)", "field": "",
		"party": "Stage inspector · slope", "stage": ""},
	"group": {"label": "column class", "field": "group_size",
		"party": "Party · Traveler · Group size", "stage": "Group size"},
	"pace": {"label": "party pace", "field": "pace",
		"party": "Party · Traveler · Pace", "stage": "Pace"},
	"infra": {"label": "infrastructure", "field": "infra",
		"party": "Route conditions · Infrastructure", "stage": "Infrastructure"},
	"weather": {"label": "weather", "field": "weather_override",
		"party": "Season & weather · Weather", "stage": "Weather"},
	"fatigue": {"label": "fatigue", "field": "hours",
		"party": "Party · Traveler · Hours/day (land)", "stage": "Hours/day"},
	"grazing": {"label": "grazing", "field": "grazing",
		"party": "Party · Traveler · Grazing", "stage": "Grazing"},
	"foraging": {"label": "foraging", "field": "foraging",
		"party": "Party · Traveler · Foraging", "stage": "Foraging"},
	"desert water": {"label": "desert water", "field": "desert_water",
		"party": "Route conditions · Desert water", "stage": "Desert water"},
	"column": {"label": "column length", "field": "", "party": "", "stage": ""},
	"load": {"label": "load penalty", "field": "",
		"party": "Load · % of capacity", "stage": ""},
	## Ruling IP (HT-4): the draft gate the river stage passed, a factor-1 row the
	## engine adds (`jp_calc_water_ex`, `term("depth", ...)`) so the trace names the
	## depth and the hull's draft. Measured off the river, chosen on no form.
	"depth": {"label": "depth vs draft", "field": "",
		"party": "Vessels · water legs · hull menu", "stage": ""},
}

## Which panel this stage read one term's input off, as a string for the
## trace's source column. `ov` is `_stage_override(idx)`, so a field the party
## has overridden here points at the stage inspector's own row -- the value in
## the trace is that override's, and sending the reader to the party form
## would send them to a control that is not what the leg was computed with.
func _trace_source(key: String, idx: int, ov: Dictionary) -> String:
	if not _TRACE_TERMS.has(key):
		## A term this build's engine emits that this table has no row for --
		## named rather than blanked, so a newly added engine term shows up as
		## a gap to fill instead of silently losing its source.
		return "— no source mapped for %s" % key
	var m: Dictionary = _TRACE_TERMS[key]
	var field := String(m.get("field", ""))
	if field != "" and ov.has(field) and String(m.get("stage", "")) != "":
		return "Stage %02d · %s" % [idx + 1, String(m["stage"])]
	var party := String(m.get("party", ""))
	if party == "":
		return "— no panel shows this"
	return party

## `FS_SMALL`, which is what every `_kv_row` in this results panel already
## draws at and what this trace drew at before it became a grid. The matrix's
## own `FS_TINY` cells are a fixed-width pane paying for ten columns; this grid
## scrolls horizontally instead (see the `ScrollContainer` below), so there is
## nothing to buy by shrinking the type and a point of legibility to lose --
## at tablet density in particular, where `DccShell.tablet_fit()` never reaches
## the right dock and so would not floor it back up.
func _trace_cell(grid: GridContainer, text: String, token: String, right: bool = false,
		medium: bool = false, size: int = DccTheme.FS_SMALL, spacing: int = 0) -> void:
	var l := DccTheme.mono_label(text, token, size, spacing, medium)
	if right:
		l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	grid.add_child(l)

## Right-dock "Calculation trace" for the selected stage: the engine's speed chain, one term per row, with the running value and whether the chain closes on the headline day count. Shows a note instead for a blocked stage or a build that returns no trace.
func _build_trace_group(body: Control) -> void:
	var g := DccWidgets.section(body, "Calculation trace")
	var plan: Dictionary = _last_result.get("plan", {})
	var results: Array = plan.get("results", [])
	if results.is_empty():
		DccWidgets.note(g, "No computed stage to trace.")
		return
	var idx: int = clampi(_selected_stage, 0, results.size() - 1)
	var r: Dictionary = results[idx]
	if bool(r.get("blocked", false)):
		DccWidgets.note(g, "Stage %02d is blocked, so no speed chain was computed for it: %s" % [idx + 1, String(r.get("blocked_reason", ""))])
		return
	var calc: Dictionary = r.get("land", r.get("water", {}))
	var trace: Array = calc.get("trace", [])
	if trace.is_empty():
		DccWidgets.note(g, "No route trace is available in this version of Cartalith.")
		return
	var km := float(r.get("km", 0.0))
	DccWidgets.note(g, "Stage %02d · %s — click a band on the spine to trace another stage. Each row substitutes one term and shows what the leg becomes once it is applied; the source names the control that term's INPUT is read off, not a second printing of the multiplier." % [idx + 1, String(r.get("cat", ""))])

	var ov: Dictionary = _stage_override(idx)
	var grid := GridContainer.new()
	grid.columns = 4
	grid.add_theme_constant_override("h_separation", 10)
	grid.add_theme_constant_override("v_separation", 3)
	## `FS_MICRO`, tracked and medium -- `_matrix_header()`'s own vocabulary for
	## a column header sitting over larger cells.
	for h in ["step", "read off", "value", "leg"]:
		_trace_cell(grid, h, "text_faint", h == "value" or h == "leg", true, DccTheme.FS_MICRO, 1)

	## Step 1 is the numerator, not a multiplier -- the leg's own length, which
	## the stage inspector's header prints and the matrix sorts its rows by.
	## Its `leg` cell is dashed because a distance with no rate against it has
	## no duration yet; that is the reason, not a missing number.
	##
	## **The trace converts, and it still closes.** Exactly one term in the
	## chain carries a length -- `base` (`cartalith-civ`'s `term("base", ...)`,
	## `base_speed` on land and `ship.speed_kmh` on water, and its own test
	## asserts `trace[0].key == "base"`); every other factor is a dimensionless
	## multiplier. So converting `base`, this length, and the `= <unit>/day`
	## total by the one linear factor scales both sides of the identity
	## equally: the displayed terms still multiply to the displayed rate, and
	## the `leg` column stays untouched because days are a ratio of two lengths
	## and the factor cancels. `running` is accumulated from RAW factors below
	## for the same reason -- the arithmetic is canonical, only the printing
	## moves.
	##
	## Leaving this panel in km was the alternative and it is the worse one:
	## the `read off` column sends the reader to the stage matrix's rate
	## column, which now reads in their chosen unit, and a trace that prints a
	## different number for the same leg than the column it points at is the
	## half-converted state this pass exists to remove.
	_trace_cell(grid, "stage length", "text_bright")
	_trace_cell(grid, "Stage %02d · inspector header" % (idx + 1), "text_ghost")
	_trace_cell(grid, "%s %s" % [_fmt_thousands(DccUnits.to_unit(km), 1), DccUnits.suffix()], "text_bright", true)
	_trace_cell(grid, "— no rate yet", "text_ghost", true)

	var running := 1.0
	for t in trace:
		var term: Dictionary = t
		var factor := float(term.get("factor", 1.0))
		running *= factor
		var key := String(term.get("key", ""))
		var detail := String(term.get("detail", ""))
		var meta: Dictionary = _TRACE_TERMS.get(key, {})
		var label_text := String(meta.get("label", key))
		## Ruling IM: on a river stage with a measured current the `route` term is
		## the current as a speed (its detail names it in km/h), not a road quality.
		if key == "route" and r.has("water") and detail.contains(" km/h"):
			label_text = "river current"
		if detail != "":
			label_text = "%s · %s" % [label_text, detail]
		# The first term is the base speed, not a multiplier: printing it as
		# "×4.0" would read as a factor applied to something. It is also the
		# only term with a length in it, so it is the only one the unit
		# preference touches -- see the block above the `stage length` row.
		var rhs := ("%.3f" % DccUnits.to_unit(factor)) if key == "base" else "×%.3f" % factor
		var token := "text" if factor >= 0.999 else ("warn" if factor < 0.7 else "text_dim")
		_trace_cell(grid, label_text, "text_bright" if key == "base" else token)
		_trace_cell(grid, _trace_source(key, idx, ov), "text_ghost")
		_trace_cell(grid, rhs, "text_bright" if key == "base" else token, true)
		_trace_cell(grid, ("%.3f d" % (km / running)) if running > 0.0 else "— zero rate", "text_dim", true)

	_trace_cell(grid, "= %s" % _rate_suffix("day"), "accent", false, true)
	## A locator quoted verbatim so the reader can find the column by looking
	## for that exact string (`_TRACE_TERMS`' own rule) -- which is why it is
	## built from `_rate_suffix()` rather than written, now that the heading it
	## names is.
	_trace_cell(grid, "Stage matrix · %s" % _rate_suffix(), "text_ghost")
	_trace_cell(grid, "%.3f" % DccUnits.to_unit(float(calc.get("daily_km", 0.0))), "accent", true, true)
	_trace_cell(grid, "%.3f d" % float(r.get("days", 0.0)), "accent", true, true)

	## The reconciliation, drawn as a real row with a real value: the chain's
	## own product against the `days` the matrix and the inspector footer
	## already print for this leg. A disagreement is shown, never rounded away
	## -- six decimals is three orders past the 0.001 d the rows above are drawn
	## to, so a residual cannot hide behind the formatting.
	var chain_days := (km / running) if running > 0.0 else 0.0
	var headline_days := float(r.get("days", 0.0))
	var resid := chain_days - headline_days
	## Closes within floating-point rounding: a river stage's current term is the
	## engine's `daily / (v_w x hours)`, so re-multiplying the chain lands a few ulps
	## off the headline (it printed "-0.000000 d ... does NOT close", filed
	## 2026-11-30). 1e-9 relative is six orders under the 0.001 d the rows print, so
	## a real unrecorded term still opens it.
	var closes := absf(resid) <= 1e-9 * maxf(1.0, absf(headline_days))
	_trace_cell(grid, "reconciliation", "accent" if closes else "block", false, true)
	_trace_cell(grid, "chain − Stage matrix · days", "text_ghost")
	_trace_cell(grid, "%.6f d" % headline_days, "text_dim", true)
	_trace_cell(grid, "%+.6f d" % (0.0 if closes else resid), "accent" if closes else "block", true, true)

	## Horizontally scrolled rather than widened, which is this file's own
	## established answer for a table with more columns than the dock has room
	## for (`_build_vessel_matrix_groups`, and the stops strip before it). The
	## dock's outer `ScrollContainer` has its horizontal axis DISABLED, so a
	## grid left to size itself would fold its whole minimum into the dock and
	## push it over the map.
	var scroll := ScrollContainer.new()
	scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.custom_minimum_size.y = grid.get_combined_minimum_size().y
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(grid)
	g.add_child(scroll)

	## The reconciliation's own sentence, because a number alone does not say
	## what a reader should do about it. Both branches are real: the closing
	## one is what every measured leg produces, and the open one is what a
	## build whose engine applies a term it does not put in `trace` would
	## produce -- which is exactly the state this row exists to catch.
	if closes:
		DccWidgets.note(g, "The chain closes: the %d terms above multiply to this leg's %s exactly, and the length divided by that is the days the stage matrix reports. Nothing in this leg's speed is applied outside the trace." % [trace.size(), _rate_suffix("day")])
	else:
		var l := DccWidgets.note(g, "The chain does NOT close. %+.6f d of this leg comes from a step the planner applied without recording it in the leg's cost breakdown, so it cannot be named here -- the gap is real and is not guessed at. It is a defect against the %d terms listed above, not a rounding artefact." % [resid, trace.size()])
		l.add_theme_color_override("font_color", DccTheme.c("block"))

# ================================================================ Draw views ====

## The route-map polyline, coloured per stage category with real geometry --
## `route_get()`'s own points, sliced per `plan.stages[i].{i0,i1}` (the same
## index range `jp_plan` derived that stage over). No SVG-cloning of the
## mockup's specific example curve; whatever route is actually committed
## draws its own real shape.
##
## **The backdrop is a real cutout, not a mockup.** `map_texture`, when set,
## is one of `EngineBridge.debug_texture()`'s grid-sized rasters -- the same
## bitmap the Layers popover paints over the main map -- cropped to exactly
## the world-space rect `_fit()` already computes for the line (same 12%
## margin, same bounding box), so the terrain under the line and the line
## itself are always in registration. The outer script's layer-picker button
## owns which id (`off`/`water`/`bclass`/`cterrain`/`wildlife`) is live; this
## class only draws whatever texture it is handed.
class _RouteMapView extends Control:
	## `ViewportHost.MAX_LOD_TILES_PER_UPDATE`'s own figure -- what that
	## budgets per single input event during interactive pan/zoom, this
	## panel needs once per route pick, layer switch or resize. `_sync_lod()`
	## backs off to a shallower zoom level rather than truncating the fetch
	## when a crop would need more than this -- see that call site's own
	## comment for why a truncated fetch is a real, found-live bug, not a
	## theoretical one.
	const _LOD_TILE_BUDGET := 48
	## GUI_GAP_REGISTER.md PH-16's remaining band: `phone_fit()`'s one walk
	## (`dcc_shell.gd`'s own header) rescales a Control's OWN themed
	## properties, never what a raw `_draw()` call paints -- and this whole
	## class is raw `_draw()` -- so the "no route" placeholder below has to
	## carry its own multiplier rather than ride that walk. Set from
	## `_build_center_panel()`, fed the exact figure everything else in the
	## shell already trusts (`app.phone_scale()`), 1.0 off-phone.
	var scale_factor := 1.0
	var pts: PackedVector2Array = PackedVector2Array()
	var stage_segments: Array = []   ## [{i0,i1,cat,blocked}]
	var stops: Array = []            ## [Vector2] world grid coords
	## Ruling BS: [{at: Vector2 grid coords, accepted: bool}] -- resupply stops,
	## drawn by `_RouteLineLayer` as squares (filled once accepted) so they
	## read apart from the settlement rings above.
	var resupply: Array = []
	## Ruling EU item 2: `jp_compute`'s `way_spans` ([{i0, i1, ...}] into `pts`),
	## drawn by `_RouteLineLayer` as a casing under the stretches on a way.
	var way_spans: Array = []
	## Ruling EU item 3: [{pts: PackedVector2Array grid coords, n: int, declined:
	## bool}] -- the river stretches offered, drawn dashed in the water colour with
	## their list number (faint once declined; an accepted one is a river stage).
	var river_offers: Array = []
	## Ruling EU item 3: points `_bounds()` must also frame (the offered
	## stretches, which can lie up to a day's travel off the route).
	var bounds_extra: PackedVector2Array = PackedVector2Array()
	var map_texture: Texture2D = null
	## True only for the "map" layer -- see `set_backdrop`.
	var _use_lod := false
	var _lod_bridge: EngineBridge = null
	var _lod_sprites: Array = []   ## [Sprite2D] children -- draw order is tree order, see `_build_center_panel()`.
	## The grid-aligned union of every synthesized tile's own world footprint
	## -- NOT the route's `[minv,maxv]` (`_bounds()`), which `_sync_lod()` only
	## uses to pick which tiles to fetch. A tile is grid-square; the route's
	## own bbox+margin rarely lines up with that grid, so the tiles almost
	## always cover a bit more ground than the route asked for. `_route_line`
	## dims exactly this rect, not `[minv,maxv]` -- dimming the tighter box
	## left an undimmed sliver of full-brightness map wherever a tile stuck
	## out past it, a real seam, not a rounding nicety.
	var lod_world_bounds := Rect2()
	## The whole world's grid extent, `Rect2()` when no world is loaded. Written
	## by `_rebuild_route_map()` on every compute from `bridge.grid_size()`.
	##
	## **PH-16's remaining band, second half.** Measured 2026-09-03 at 1080x2400,
	## dark, real GL: with a world generated and NO route committed, the whole
	## screen scanned 978 of 2 400 rows with no pixel above RGB(23,23,23) and the
	## longest single band -- 253 rows at y=283..535 -- was exactly this box. The
	## texture was already in `map_texture` (`_refresh_route_map_layer_texture()`
	## fetches it on every compute, route or not); `_draw()` simply refused to
	## use it because `_bounds()` had nowhere to crop from. A world is a perfectly
	## good crop window, and it is the one a party about to draw a route wants:
	## it is where they are going to draw it.
	var world_bounds := Rect2()

	## Redraws on resize (and re-syncs LOD tiles, whose placement depends on size) and pins linear texture filtering for the magnified crop.
	func _ready() -> void:
		resized.connect(func(): _sync_lod(); queue_redraw())
		## `map_texture` is a `gw x gh` per-cell raster -- one texel per world
		## grid cell, cropped to a small local region and magnified well past
		## 1:1 -- so it needs to lean on smoothing between texels rather than
		## show them as hard squares. Explicit rather than trusting the
		## project default: this node has no ancestor that overrides it today,
		## but `ViewportHost`'s own base map (`_raster()`) deliberately sets
		## `TEXTURE_FILTER_NEAREST`, and this class living beside that code is
		## exactly the situation where an inherited default is worth pinning.
		texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR

	## The one entry point the outer script uses to change what the backdrop
	## shows -- replaces a plain `map_texture = ...` assignment because the
	## "map" layer needs more than a texture swap: it also owns a set of
	## LOD-tile `Sprite2D` children (`_sync_lod`), which every other layer
	## must NOT carry.
	##
	## **Why only "map" gets LOD tiles.** Since `LOD_DETAIL_SCOPE.md` LOD-D2
	## a tile is the **terrain's own biome colour** at tile resolution
	## (`render::render_biome_tile_rgba`), and `debug_texture()`'s four field
	## views are not that picture at any resolution: `bclass`/`cterrain` are
	## categorical class ids and `water`/`wildlife` are derived scores.
	## Drawing a biome tile over one of them would replace the field the user
	## asked to see with the terrain underneath it -- wrong, not just blurry.
	##
	## The conclusion is older than the reason. Until 2026-09-21 a tile was a
	## relief-detail *shade ratio* the shader multiplied into
	## `color_texture()`'s colour, and the argument was that multiplying a
	## real detail ratio into a field it was never computed against is
	## meaningless. The tile changed; which layer may carry one did not.
	## Those four (and "off") keep the flat, bilinear-smoothed crop `_draw()`
	## already draws; only "map" gets the sharper composited version.
	func set_backdrop(tex: Texture2D, use_lod: bool, bridge: EngineBridge) -> void:
		map_texture = tex
		_use_lod = use_lod
		_lod_bridge = bridge
		_sync_lod()
		queue_redraw()

	## Frees every LOD `Sprite2D` and resets `lod_world_bounds`. Must run before any rebuild so tiles from an old route never linger.
	func _clear_lod_sprites() -> void:
		for s in _lod_sprites:
			if is_instance_valid(s):
				s.queue_free()
		_lod_sprites.clear()
		lod_world_bounds = Rect2()

	## Rebuilds `_lod_sprites` from scratch against the current route bounds
	## and world (fetch) and the panel's own size (placement only -- see
	## `ROUTE_MAP_CAPTURE_PX`). Cheap to just discard and refetch rather than
	## diff against the previous set: a route-preview panel redraws on a
	## route pick or a panel resize, neither of which is a per-frame event
	## the way `ViewportHost`'s camera pan/zoom is -- the incremental
	## reconciliation `_apply_lod_tiles` needs for THAT doesn't earn its
	## complexity here.
	func _sync_lod() -> void:
		_clear_lod_sprites()
		## `_lod_bridge.generating`: `lod_level_for_zoom` / `lod_tiles_per_axis` below are
		## ungated `#[func]`s (2026-10-12); a run's worker holds `WorldGen`, so the panel
		## shows the plain route map (no deep-zoom tiles) until its next redraw after the run.
		if not _use_lod or _lod_bridge == null or _lod_bridge.generating or pts.size() < 2 or map_texture == null:
			return
		var rect := Rect2(Vector2.ZERO, size)
		var b := _bounds()
		var minv: Vector2 = b[0]
		var maxv: Vector2 = b[1]
		var bw: float = maxf(1e-6, maxv.x - minv.x)
		var bh: float = maxf(1e-6, maxv.y - minv.y)
		## Targets `ROUTE_MAP_CAPTURE_PX` on the crop's SHORTER world axis (the
		## longer one gets proportionally more, since `maxf` picks the bigger
		## of the two px-per-cell ratios) -- NOT `rect.size`, the panel's own
		## physical pixel size. Over-asking is safe: the backoff loop below
		## walks `z` back down until the tile count fits the budget, so this
		## only sets the ceiling that loop starts from. `_fit()`
		## still places the resulting tiles on-screen at the panel's real
		## size below; this only decides how much source detail is fetched
		## before that downscale, so a small panel still gets a genuinely
		## sharp capture rather than one throttled to its own display size.
		var s: float = maxf(ROUTE_MAP_CAPTURE_PX / bw, ROUTE_MAP_CAPTURE_PX / bh)
		var z: int = _lod_bridge.lod_level_for_zoom(s)
		var n: int = _lod_bridge.lod_tiles_per_axis(z)
		if n <= 0:
			return   ## No LOD binding on this build -- degrade to the flat crop.
		var g: Vector2i = _lod_bridge.grid_size()
		if g.x < 2 or g.y < 2:
			return
		var fit := _fit(rect, minv, maxv)
		## `tile_bounds`'s own definition (`lod_bridge.rs`): `[0,gw-1]x[0,gh-1]`
		## split `n` ways per axis, tiles sharing their edge sample. Each sprite
		## covers exactly its tile's sample span -- the same layout
		## `viewport_host.gd`'s `_lod_tile_rect` uses since 2026-09-27 -- and
		## `lod_tile.gdshader` pulls the UVs in by half a texel, so the first and
		## last texel centres sit on the rect's edges and neighbours meet on
		## their shared sample.
		##
		## **`_lod_tile_rect`'s OTHER term is not optional, and is kept.**
		## `TILE_OFFSET` below is its `+ Vector2(0.5, 0.5)`, which is half a
		## *cell*, not half a texel: the pyramid indexes *samples* (cell
		## indices, `[0, gw-1]`), while `pts` -- and therefore `_fit`, and
		## `map_texture`'s own pixels -- are in the continuous cell-span
		## `[0, gw]` this shell draws route points in (`place_search.gd`'s
		## coordinate-space note: `_point_to_screen` divides by `gw` with no
		## `+0.5`, unlike `_cell_to_screen`'s cell-indexed markers). Sample
		## `i` therefore lives at cell-span `i + 0.5`. Dropping the conversion
		## slides the relief detail half a cell off the colour it multiplies,
		## which is the exact registration `lod_tile.gdshader`'s own header
		## says the two agree by construction on. It is ~1.6 px on a
		## world-crossing route and tens of px on a short local one, since the
		## panel's fit scale grows as the crop shrinks.
		const TILE_OFFSET := Vector2(0.5, 0.5)
		var step := Vector2(float(g.x - 1) / float(n), float(g.y - 1) / float(n))
		## Cell-span crop -> sample space, the same shift `_update_lod()`
		## writes inline as `(gx0 - 0.5) / step.x`.
		var smin := minv - TILE_OFFSET
		var smax := maxv - TILE_OFFSET
		var col0: int = clampi(int(floor(smin.x / step.x)), 0, n - 1)
		var col1: int = clampi(int(floor(smax.x / step.x)), 0, n - 1)
		var row0: int = clampi(int(floor(smin.y / step.y)), 0, n - 1)
		var row1: int = clampi(int(floor(smax.y / step.y)), 0, n - 1)
		## Back off to a shallower level -- fewer, BIGGER tiles, still real
		## LOD detail, just less of it -- until the full intersecting grid
		## fits `_LOD_TILE_BUDGET`. Capping the fetch LOOP instead (tried
		## first) truncates mid-grid and leaves the untouched remainder of
		## the panel solid black -- found live, not guessed, not a corner
		## case: it reproduced at a perfectly ordinary 1024x768 world. Every
		## tile in the FINAL [col0,col1]x[row0,row1] range always gets
		## fetched, so there is no resolution at which this can leave a gap.
		while (col1 - col0 + 1) * (row1 - row0 + 1) > _LOD_TILE_BUDGET and z > 0:
			z -= 1
			n = _lod_bridge.lod_tiles_per_axis(z)
			step = Vector2(float(g.x - 1) / float(n), float(g.y - 1) / float(n))
			col0 = clampi(int(floor(smin.x / step.x)), 0, n - 1)
			col1 = clampi(int(floor(smax.x / step.x)), 0, n - 1)
			row0 = clampi(int(floor(smin.y / step.y)), 0, n - 1)
			row1 = clampi(int(floor(smax.y / step.y)), 0, n - 1)
		## The grid-aligned union `lod_world_bounds`'s own doc explains --
		## the selected tile RANGE, not which fetches happen to succeed
		## below; a tile that fails to synthesize still occupies its square of
		## "this is the intended dim area" as far as the line layer is
		## concerned.
		var union_min := Vector2(col0 * step.x, row0 * step.y) + TILE_OFFSET
		var union_max := Vector2((col1 + 1) * step.x, (row1 + 1) * step.y) + TILE_OFFSET
		lod_world_bounds = Rect2(union_min, union_max - union_min)
		for row in range(row0, row1 + 1):
			for col in range(col0, col1 + 1):
				var tex: Texture2D = _lod_bridge.lod_synthesize_tile(z, col, row)
				if tex == null:
					continue
				## Sample bounds -> cell-span, so the sprite's screen rect AND
				## its `base_uv*` both land where `map_texture`'s own pixels
				## are -- see `TILE_OFFSET` above. Shifting both together
				## keeps the base colour identical to the flat-crop path's
				## `draw_texture_rect_region` while moving the relief detail
				## onto the ground it was computed for.
				var twmin := Vector2(col * step.x, row * step.y) + TILE_OFFSET
				var twmax := Vector2((col + 1) * step.x, (row + 1) * step.y) + TILE_OFFSET
				var p0: Vector2 = fit.call(twmin)
				var p1: Vector2 = fit.call(twmax)
				var sprite := Sprite2D.new()
				sprite.texture = tex
				sprite.centered = false
				## `LINEAR`, matching `_build_lod_tile`'s own reasoning: a tile
				## drawn at its own texel size must not reintroduce the hard
				## single-cell squares this whole feature exists to remove.
				sprite.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
				sprite.position = p0
				var tsz := Vector2(maxf(float(tex.get_width()), 1.0), maxf(float(tex.get_height()), 1.0))
				sprite.scale = (p1 - p0) / tsz
				## No explicit z_index: default 0, which already draws after
				## this control's own `_draw()` (nothing to be "behind" for
				## the LOD case -- `_draw()` skips the flat-crop path
				## whenever `_use_lod` did produce tiles, see below), and `_route_line`
				## (the line/markers/dim) is a SIBLING added after this whole
				## control in `_build_center_panel()`, so it draws after
				## these sprites without needing z_index at all. A negative
				## z_index was tried first and made every sprite invisible --
				## `z_as_relative` compares the accumulated z against
				## ancestors too, and it landed behind this panel's own
				## opaque background several levels up, not just behind this
				## control's `_draw()` as intended.
				var mat := ShaderMaterial.new()
				mat.shader = JourneyPlannerView.LOD_TILE_SHADER
				mat.set_shader_parameter("base_tex", map_texture)
				mat.set_shader_parameter("base_uv0", twmin / Vector2(g.x, g.y))
				mat.set_shader_parameter("base_uv1", twmax / Vector2(g.x, g.y))
				sprite.material = mat
				add_child(sprite)
				_lod_sprites.append(sprite)

	## The route's own world-space bounding box, 12% margin included -- the
	## exact rect `_fit()` used to normalise into before this existed, now
	## also the crop window for `map_texture`.
	##
	## Without a route it is the **whole world** (`world_bounds`), with no
	## margin: the world edge is the frame. `Rect2()` when no world is loaded
	## either, which every caller already treats as "nothing to crop". This
	## branch also removes a latent `pts[0]` index-out-of-range -- the guard
	## used to live entirely in the two call sites.
	func _bounds() -> Array:
		if pts.size() < 2:
			return [world_bounds.position, world_bounds.end]
		var minv := pts[0]
		var maxv := pts[0]
		for p in pts + bounds_extra:
			minv.x = minf(minv.x, p.x)
			minv.y = minf(minv.y, p.y)
			maxv.x = maxf(maxv.x, p.x)
			maxv.y = maxf(maxv.y, p.y)
		var margin_x: float = maxf(1.0, (maxv.x - minv.x) * 0.12)
		var margin_y: float = maxf(1.0, (maxv.y - minv.y) * 0.12)
		minv -= Vector2(margin_x, margin_y)
		maxv += Vector2(margin_x, margin_y)
		return [minv, maxv]

	## Returns a Callable mapping world grid coordinates inside `[minv, maxv]` to pixel positions in `rect`, uniformly scaled (aspect preserved) and centred, with a 10 px inset per side (a judgement margin so strokes and markers are not clipped).
	func _fit(rect: Rect2, minv: Vector2, maxv: Vector2) -> Callable:
		var bw: float = maxf(1e-6, maxv.x - minv.x)
		var bh: float = maxf(1e-6, maxv.y - minv.y)
		var s: float = minf((rect.size.x - 20.0) / bw, (rect.size.y - 20.0) / bh)
		var ox: float = rect.position.x + (rect.size.x - bw * s) * 0.5
		var oy: float = rect.position.y + (rect.size.y - bh * s) * 0.5
		return func(p: Vector2) -> Vector2: return Vector2(ox + (p.x - minv.x) * s, oy + (p.y - minv.y) * s)

	## Only the backdrop: the "no route" placeholder, and the flat crop path
	## for every layer except "map" (which draws nothing here -- `_sync_lod`'s
	## sprite children are this control's own children, and they need to
	## render AFTER this call, which is exactly what a plain, non-negative
	## z_index child already does. The dim wash and the line/markers moved to
	## `_RouteLineLayer`, a SIBLING added after this whole control -- see
	## `_build_center_panel()`'s comment for why tree order replaces z_index
	## here, and `_RouteLineLayer._draw()` for where the rest of this went.
	func _draw() -> void:
		if pts.size() < 2:
			_draw_world_crop()
			_draw_empty_state()
			return
		## Only when tiles were actually built. `_sync_lod()`'s three early
		## returns (no LOD binding on this build, a degenerate grid, a null
		## `color_texture()`) each say "degrade to the flat crop" -- and a
		## bare `if _use_lod` here made that comment false, leaving the "Map"
		## layer blank in exactly the cases it promised a fallback for.
		if _use_lod and not _lod_sprites.is_empty():
			return
		var rect := Rect2(Vector2.ZERO, size)
		var b := _bounds()
		var minv: Vector2 = b[0]
		var maxv: Vector2 = b[1]
		var fit := _fit(rect, minv, maxv)
		if map_texture != null:
			var tsz := Vector2(map_texture.get_size())
			var src := Rect2(minv, maxv - minv).intersection(Rect2(Vector2.ZERO, tsz))
			if src.size.x > 0.0 and src.size.y > 0.0:
				var dest := Rect2(fit.call(src.position), fit.call(src.position + src.size) - fit.call(src.position))
				draw_texture_rect_region(map_texture, dest, src)
				## Dimmed so the route line and stop markers stay legible
				## over real map detail instead of competing with it.
				draw_rect(dest, Color(0, 0, 0, 0.32))

	## The no-route backdrop: the whole world, when one is loaded.
	##
	## **This corrects a claim that was written here and is false.** The
	## comment on `_draw_empty_state()` below used to read *"this box is
	## genuinely route-relative -- `_bounds()` needs at least one point to know
	## what region of the world to crop, so there is no texture this view could
	## show without a route regardless of whether one is loaded -- so the fix is
	## this state's own legibility, not a missing texture."* Both halves are
	## wrong: `_refresh_route_map_layer_texture()` already fetches
	## `color_texture()` on every compute whether or not a route exists, so the
	## texture *is* loaded and sitting in `map_texture`; and the whole world is a
	## legal crop window, so `_bounds()` did not need a route point, only a
	## fallback. Measured consequence, dark 1080x2400, world generated and no
	## route: 253 contiguous rows of uniform `panel` in this box.
	##
	## Dimmed to the same 0.32 the routed path uses, for the same reason
	## restated: the empty-state line above has to stay legible over real map
	## detail. No LOD tiles here -- `_sync_lod()` needs a route bbox to pick a
	## zoom level from, and the flat bilinear crop is what every non-"map" layer
	## already shows.
	func _draw_world_crop() -> void:
		if map_texture == null or world_bounds.size.x <= 0.0 or world_bounds.size.y <= 0.0:
			return
		var b := _bounds()
		var minv: Vector2 = b[0]
		var maxv: Vector2 = b[1]
		var src := Rect2(minv, maxv - minv).intersection(
			Rect2(Vector2.ZERO, Vector2(map_texture.get_size())))
		if src.size.x <= 0.0 or src.size.y <= 0.0:
			return
		var fit := _fit(Rect2(Vector2.ZERO, size), minv, maxv)
		var dest := Rect2(fit.call(src.position), fit.call(src.position + src.size) - fit.call(src.position))
		draw_texture_rect_region(map_texture, dest, src)
		draw_rect(dest, Color(0, 0, 0, 0.32))

	## The "no committed route" line, drawn over `_draw_world_crop()`'s backdrop
	## when there is one and over the bare panel when there is not.
	##
	## The line this replaces drew at a bare `Vector2(14, 20)` and font size
	## `11`: authored physical pixels on a Control with no compositor scaling of
	## its own (`_build_center_panel()`'s own header explains why phone_scale has
	## to be applied by hand here), so on the phone box this measured against --
	## 536 physical px tall, measured, at 1080x2400 -- it drew as an ~11 px
	## corner label, easy for a panel-coloured field to swallow entirely. (The
	## register's own "316" is a different number: the *blank band* the box
	## produced, not the box.) Centred and scaled by
	## `scale_factor` instead: at the desktop default (1.0) this reproduces the
	## exact pixel size the line always drew, so desktop is unchanged.
	##
	## **Ink and scrim, re-derived because the second term moved.** This line was
	## `text_ghost` straight onto the panel; `_draw_world_crop()` above replaces
	## that panel with a live relief render, so the contrast pair it was chosen
	## against no longer exists (MISTAKES.md, "Change a widget's ink"). It gets
	## `viewport_host.gd`'s own §5.2/5.3/5.5 HUD treatment instead -- `text_dim`
	## on a `hud_scrim` pill -- which is this shell's shipped answer to exactly
	## this problem and not a new one. Computed for both palettes over a map
	## dimmed by the 0.32 above:
	##
	##   dark  #8d9296 on scrim  6.35:1 over black · 4.58:1 over mid grey · 3.06:1 over ice
	##   light #6b6f6a on scrim  2.31:1 over black · 3.02:1 over mid grey · 3.69:1 over ice
	##   (bare panel, no world:  6.06:1 dark · 4.66:1 light)
	##
	## The same partial-AA shortfall `viewport_host.gd`'s HUD block already
	## records and reports rather than quietly darkening: the lever is the
	## token's alpha, and `hud_scrim`'s own comment forbids deriving from it.
	const _EMPTY_PAD_X := 9
	## Vertical padding of the empty-state label's scrim, authored px (judgement); multiplied by `scale_factor` when drawn.
	const _EMPTY_PAD_Y := 4
	## Corner radius of the empty-state scrim, authored px (judgement); multiplied by `scale_factor` when drawn.
	const _EMPTY_RADIUS := 6

	## Draws the "no committed route selected" caption centred on a `hud_scrim` box so it stays legible over a world crop. Scaled by `scale_factor` because raw `_draw()` text is not reached by `phone_fit()`.
	func _draw_empty_state() -> void:
		var txt := "no committed route selected"
		var fs: int = maxi(DccTheme.FS_SMALL, int(round(DccTheme.FS_SMALL * scale_factor)))
		var font := ThemeDB.fallback_font
		var txt_w: float = font.get_string_size(txt, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		var baseline := Vector2((size.x - txt_w) * 0.5, size.y * 0.5 + font.get_ascent(fs) * 0.5)
		var pad := Vector2(_EMPTY_PAD_X, _EMPTY_PAD_Y) * scale_factor
		var box := Rect2(
			Vector2(baseline.x, baseline.y - font.get_ascent(fs)) - pad,
			Vector2(txt_w, font.get_ascent(fs) + font.get_descent(fs)) + pad * 2.0)
		draw_style_box(DccTheme.flat(DccTheme.c("hud_scrim"),
			int(round(_EMPTY_RADIUS * scale_factor))), box)
		draw_string(font, baseline, txt, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, DccTheme.c("text_dim"))

## The line/markers/dim-wash layer -- a SIBLING of `_RouteMapView`, added
## after it (`_build_center_panel()`), so it always draws on top of both the
## flat-crop backdrop AND the LOD sprite children by tree order, with no
## z_index needed anywhere. Reads its geometry from `backdrop` rather than
## owning a second copy: `pts`/`stage_segments`/`stops`/`map_texture`/
## `_use_lod` all still live on `_RouteMapView`, which is what
## `_rebuild_route_map`/`set_backdrop` already write to.
class _RouteLineLayer extends Control:
	var backdrop: _RouteMapView = null

	## Redraws on resize.
	func _ready() -> void:
		resized.connect(func(): queue_redraw())

	## Draws, in order, the dim wash over the LOD tile footprint, the route polyline (per-stage colour, with a halo over a cutout), settlement rings and resupply squares, all through `backdrop`'s own `_fit()` so line and terrain stay in registration. Draws nothing without a route (the backdrop shows the placeholder).
	func _draw() -> void:
		if backdrop == null or backdrop.pts.size() < 2:
			return   ## `_RouteMapView._draw()` already shows the placeholder text.
		var pts := backdrop.pts
		var stage_segments := backdrop.stage_segments
		var stops := backdrop.stops
		var map_texture := backdrop.map_texture
		var rect := Rect2(Vector2.ZERO, size)
		var b := backdrop._bounds()
		var minv: Vector2 = b[0]
		var maxv: Vector2 = b[1]
		var fit := backdrop._fit(rect, minv, maxv)
		if backdrop._use_lod and map_texture != null:
			## The LOD sprites are `backdrop`'s children, drawn before this
			## whole sibling control -- the dim wash belongs here, not there,
			## so it lands on top of them instead of under.
			##
			## Dims `lod_world_bounds` (what the tiles actually cover), NOT
			## `[minv,maxv]` (what the route asked for) -- see that field's
			## own doc. Using `[minv,maxv]` here left an undimmed sliver of
			## full-brightness map wherever a grid-aligned tile stuck out
			## past the route's own tighter bbox, a real visible seam.
			var lb := backdrop.lod_world_bounds
			if lb.size.x > 0.0 and lb.size.y > 0.0:
				var dest := Rect2(fit.call(lb.position), fit.call(lb.end) - fit.call(lb.position))
				draw_rect(dest, Color(0, 0, 0, 0.32))
		## A halo pass under the line, cutout only. `DccTheme.c("water")`'s
		## stage colour is exactly the biome/water cutout's own hue family --
		## plain background never had this problem, so the halo is scoped to
		## the one condition that creates it rather than changed unconditionally.
		var halo := map_texture != null
		## Ruling EU item 2: a casing under every stretch the route rides a way,
		## so "on the road" reads at a glance; drawn first, under the line.
		for wsp in backdrop.way_spans:
			var wd: Dictionary = wsp
			var a0: int = clampi(int(wd.get("i0", 0)), 0, pts.size() - 1)
			var a1: int = clampi(int(wd.get("i1", a0)), a0, pts.size() - 1)
			var cas := PackedVector2Array()
			for i in range(a0, a1 + 1):
				cas.append(fit.call(pts[i]))
			if cas.size() >= 2:
				draw_polyline(cas, DccTheme.c("text_dim"), 5.0, true)
		if stage_segments.is_empty():
			var poly := PackedVector2Array()
			for p in pts:
				poly.append(fit.call(p))
			if halo:
				draw_polyline(poly, Color(0, 0, 0, 0.6), 3.6, true)
			draw_polyline(poly, DccTheme.c("accent"), 1.6, true)
		else:
			for seg in stage_segments:
				var d: Dictionary = seg
				var i0: int = clampi(int(d.get("i0", 0)), 0, pts.size() - 1)
				var i1: int = clampi(int(d.get("i1", i0)), i0, pts.size() - 1)
				## Extended one point past `i1` (when one exists): a single-
				## point stage (`i0 == i1`, real -- e.g. a waypoint with no
				## length of its own) would otherwise build a 1-point `poly`
				## and hit the `size() < 2` guard below, leaving that point
				## joined to NEITHER neighbour and a real gap in the line.
				## Every segment reaching one point into the next makes
				## consecutive segments always share a point, at the cost of
				## redrawing one point-length of the junction in each of the
				## two colours it touches -- imperceptible, and cheaper than
				## carrying `i1`'s successor across iterations by hand.
				var i1_ext: int = mini(i1 + 1, pts.size() - 1)
				var poly := PackedVector2Array()
				for i in range(i0, i1_ext + 1):
					poly.append(fit.call(pts[i]))
				if poly.size() < 2:
					continue
				var cat := String(d.get("cat", "land"))
				var blocked := bool(d.get("blocked", false))
				var col := DccTheme.c("block") if blocked else (DccTheme.c("water") if cat != "land" else DccTheme.c("accent"))
				var w := 3.0 if cat != "land" else 1.8
				if halo:
					draw_polyline(poly, Color(0, 0, 0, 0.6), w + 2.0, true)
				draw_polyline(poly, col, w, true)
		## Ruling EU item 3: each offered river stretch, dashed in the water
		## colour with its list number at its middle (faint once declined).
		var font := ThemeDB.fallback_font
		for ro in backdrop.river_offers:
			var rd: Dictionary = ro
			var rp: PackedVector2Array = rd.get("pts", PackedVector2Array())
			if rp.size() < 2:
				continue
			var col := DccTheme.c("water")
			if bool(rd.get("declined", false)):
				col.a = 0.35
			var prev: Vector2 = fit.call(rp[0])
			for k in range(1, rp.size()):
				var cur: Vector2 = fit.call(rp[k])
				draw_dashed_line(prev, cur, col, 2.2, 4.0, true, true)
				prev = cur
			var mid: Vector2 = fit.call(rp[rp.size() / 2])
			draw_circle(mid, 7.0, DccTheme.c("bg"))
			draw_arc(mid, 7.0, 0, TAU, 20, col, 1.4)
			draw_string(font, mid + Vector2(-7.0, 4.0), str(int(rd.get("n", 0))), HORIZONTAL_ALIGNMENT_CENTER, 14.0, 10, col)
		for i in range(0, pts.size(), maxi(1, pts.size() / 40)):
			var p: Vector2 = fit.call(pts[i])
			draw_circle(p, 1.2, DccTheme.c("line_soft"))
		for st in stops:
			var p2: Vector2 = fit.call(st)
			draw_circle(p2, 3.0, DccTheme.c("bg"))
			draw_arc(p2, 3.0, 0, TAU, 16, DccTheme.c("accent"), 1.4)
		for rs in backdrop.resupply:
			var rd: Dictionary = rs
			var p3: Vector2 = fit.call(rd.get("at", Vector2.ZERO))
			var sq := Rect2(p3 - Vector2(4, 4), Vector2(8, 8))
			var accepted := bool(rd.get("accepted", false))
			draw_rect(sq, DccTheme.c("accent") if accepted else DccTheme.c("bg"), true)
			draw_rect(sq, DccTheme.c("accent") if accepted else DccTheme.c("warn"), false, 1.4)

## The terrain-profile spine (`JOURNEY_PLANNER_SPEC.md` §3, §4): stage bands
## along a shared distance axis with the real elevation sparkline
## (`plan.profile`) overlaid, and the stage selector interaction (click,
## ⌥-click isolate).
class _ProfileView extends Control:
	signal stage_clicked(idx: int, isolate: bool)
	## JP-07: `JOURNEY_PLANNER_SPEC.md` §3's "⇧ drag trims". Two fractions of
	## the distance axis, always ordered low-high; `(0, 1)` clears the trim.
	signal trim_dragged(from_frac: float, to_frac: float)

	var profile: PackedFloat64Array = PackedFloat64Array()
	var bands: Array = []   ## [{start, end, cat, blocked, warn, label}] fractions 0..1
	var selected_idx := -1
	var isolated_idx := -1
	var trim := Vector2(0.0, 1.0)   ## the committed trim, drawn as dimmed margins

	var _drag_from := -1.0   ## >= 0 while a ⇧ drag is live
	var _drag_to := -1.0

	## Redraws on resize and takes mouse input (the spine is clickable and draggable).
	func _ready() -> void:
		resized.connect(func(): queue_redraw())
		mouse_filter = Control.MOUSE_FILTER_STOP

	## Mouse handling: a shift-press starts a trim drag and release emits `trim_dragged` (a drag under 1% of the axis counts as a click and emits (0, 1) to clear the trim); a plain press on a band emits `stage_clicked`, with `isolate` when alt is held. Mouse motion only moves the live drag end.
	func _gui_input(event: InputEvent) -> void:
		if size.x <= 0.0:
			return
		if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
			var frac: float = clampf(event.position.x / size.x, 0.0, 1.0)
			if event.pressed and event.shift_pressed:
				_drag_from = frac
				_drag_to = frac
				queue_redraw()
				return
			if not event.pressed and _drag_from >= 0.0:
				var a: float = minf(_drag_from, _drag_to)
				var b: float = maxf(_drag_from, _drag_to)
				_drag_from = -1.0
				_drag_to = -1.0
				queue_redraw()
				# A ⇧ click (rather than a drag) clears the trim: a zero-width
				# range is not a journey, and "click to clear" is the cheapest
				# undo the gesture can have.
				if b - a < 0.01:
					trim_dragged.emit(0.0, 1.0)
				else:
					trim_dragged.emit(a, b)
				return
			if event.pressed and not bands.is_empty():
				for i in bands.size():
					var band: Dictionary = bands[i]
					if frac >= float(band.get("start", 0.0)) and frac <= float(band.get("end", 1.0)):
						stage_clicked.emit(i, event.alt_pressed)
						return
		elif event is InputEventMouseMotion and _drag_from >= 0.0:
			_drag_to = clampf(event.position.x / size.x, 0.0, 1.0)
			queue_redraw()

	## Draws gridlines, the stage bands (colour by category/blocked, dimmed when another stage is isolated), the elevation sparkline from `profile`, the selection outline, the committed trim as dimmed margins and any live drag range.
	func _draw() -> void:
		var w := size.x
		var h := size.y
		if w <= 0.0 or h <= 0.0:
			return
		for i in range(1, 4):
			var y := h * float(i) / 4.0
			draw_line(Vector2(0, y), Vector2(w, y), DccTheme.c("line_soft"), 1.0)
		for i in bands.size():
			var b: Dictionary = bands[i]
			var x0 := float(b.get("start", 0.0)) * w
			var x1 := float(b.get("end", 1.0)) * w
			var blocked := bool(b.get("blocked", false))
			var warn := bool(b.get("warn", false))
			var cat := String(b.get("cat", "land"))
			var dimmed := isolated_idx >= 0 and i != isolated_idx
			var base_col := DccTheme.c("block") if blocked else (DccTheme.c("water") if cat != "land" else DccTheme.c("accent"))
			var fill := Color(base_col, 0.16 if i == selected_idx else (0.05 if warn else 0.0))
			if dimmed:
				fill.a *= 0.3
			if fill.a > 0.0:
				draw_rect(Rect2(x0, 0, x1 - x0, h), fill)
			if i == selected_idx:
				draw_rect(Rect2(x0, 0, x1 - x0, h), base_col, false, 1.0)
			if x0 > 0.0:
				draw_line(Vector2(x0, 0), Vector2(x0, h), DccTheme.c("line"), 1.0)
		if profile.size() >= 2:
			var poly := PackedVector2Array()
			var fill_poly := PackedVector2Array()
			var lo := profile[0]
			var hi := profile[0]
			for v in profile:
				lo = minf(lo, v)
				hi = maxf(hi, v)
			var span: float = maxf(1e-6, hi - lo)
			var track_h := h - 15.0   ## bottom 15px reserved for the stage index strip
			for i in profile.size():
				var x := w * float(i) / float(profile.size() - 1)
				var y := track_h - ((profile[i] - lo) / span) * (track_h - 8.0) - 2.0
				poly.append(Vector2(x, y))
			fill_poly.append(Vector2(0, track_h))
			fill_poly.append_array(poly)
			fill_poly.append(Vector2(w, track_h))
			draw_colored_polygon(fill_poly, Color(DccTheme.c("accent"), 0.10))
			draw_polyline(poly, DccTheme.c("accent"), 1.4, true)
		for i in bands.size():
			var b: Dictionary = bands[i]
			var x0 := float(b.get("start", 0.0)) * w
			var label_text := String(b.get("label", ""))
			var col := DccTheme.c("block") if bool(b.get("blocked", false)) else (DccTheme.c("accent") if i == selected_idx else DccTheme.c("text_ghost"))
			draw_string(ThemeDB.fallback_font, Vector2(x0 + 3, h - 4), label_text,
				HORIZONTAL_ALIGNMENT_LEFT, maxf(4.0, (float(b.get("end", 1.0)) - float(b.get("start", 0.0))) * w - 4.0), 9, col)
		# JP-07's trim, drawn last so it reads as a mask over the whole spine
		# rather than as another band: the trimmed-away margins are veiled,
		# and a live ⇧ drag previews its own range the same way.
		var live: bool = _drag_from >= 0.0
		var lo: float = (minf(_drag_from, _drag_to) if live else trim.x)
		var hi: float = (maxf(_drag_from, _drag_to) if live else trim.y)
		if lo > 0.0 or hi < 1.0:
			var veil := Color(DccTheme.c("bg"), 0.62)
			if lo > 0.0:
				draw_rect(Rect2(0, 0, lo * w, h), veil)
			if hi < 1.0:
				draw_rect(Rect2(hi * w, 0, (1.0 - hi) * w, h), veil)
			var edge := DccTheme.c("accent")
			draw_line(Vector2(lo * w, 0), Vector2(lo * w, h), edge, 1.5)
			draw_line(Vector2(hi * w, 0), Vector2(hi * w, h), edge, 1.5)

## JP-13's day-band strip -- see `_rebuild_timeline_band()`'s own doc comment
## for what each segment means and why "weather hold" never lights up. Same
## `_draw()` convention as `_RouteMapView`/`_ProfileView` above.
class _TimelineBandView extends Control:
	var segments: Array = []   ## [{days: float, token: String}], route order

	## Redraws on resize.
	func _ready() -> void:
		resized.connect(func(): queue_redraw())

	## Draws `segments` as consecutive blocks whose widths are proportional to their `days`; an empty or zero-total list draws a plain `line`-coloured bar.
	func _draw() -> void:
		var w := size.x
		var h := size.y
		if w <= 0.0 or h <= 0.0:
			return
		var total := 0.0
		for seg in segments:
			total += float((seg as Dictionary).get("days", 0.0))
		if total <= 0.0:
			draw_rect(Rect2(0, 0, w, h), DccTheme.c("line"))
			return
		var x := 0.0
		for i in segments.size():
			var seg: Dictionary = segments[i]
			var frac: float = float(seg.get("days", 0.0)) / total
			var sw: float = frac * w
			draw_rect(Rect2(x, 0, sw, h), DccTheme.c(String(seg.get("token", "accent"))))
			x += sw
			if i + 1 < segments.size() and sw > 1.5:
				draw_line(Vector2(x, 0), Vector2(x, h), DccTheme.c("bg"), 1.0)


# ================================================ Journeys, on disk (F10) ====
#
# `entities/journeys.json`, the slot `SAVEFILE_COMPAT.md` §9.6 reserved.
# Written and read by *this file* from 2026-08-26 until `STORY_PLANNING_SCOPE.md`
# SP-1, in a shape that never actually matched §9.6 (a route **array index**,
# not the nested `{points, breaks, length_km, mode}` object; a raw party-form
# snapshot, not a `party_preset` id; no `id`/`next_id`). SP-1 gave the slot a
# real engine type (`cartalith_civ::travel_library::Journey`,
# `InfraTools::journeys`) and moved it into `ENGINE_OWNED_SLOTS`
# (`project_bridge.rs`) — this view no longer owns the document, and
## `_save_journey()`/`_delete_journey()` above keep a real `Journey` in sync
## through `journey_save()`/`journey_delete()` instead.

## Stubbed out (SP-1): `entities/journeys.json` is engine-owned now, so
## `app.gd::_project_documents()` -- which still calls this, unchanged, to
## build its caller-owned merge -- must get back `""` and add nothing. This
## view's own `_journeys` (the richer per-session working state:
## `stage_overrides`/`layovers`/`animal_entries`/`trim`) is not part of SP-1's
## persisted entity and no longer round-trips through the archive at all; see
## this section's own header.
func journeys_document() -> String:
	return ""

## Also stubbed (SP-1): `text` is always `""` now (the engine slot is
## excluded from `bridge.last_documents`, `caller_slot_refusal`'s own
## contract), so parsing it is dead code. What still matters is the
## **world-changed** signal this call carries: opening a project (or an
## import that lands here through the same call site) means every route
## index this session's `_journeys` might be holding is stale, so the local
## list is still cleared, the same rule regenerate/`clear_journeys()` already
## enforce. Restoring the persisted `Journey`s themselves needs no call here
## at all — `project_open` (Rust) restores them into `InfraTools::journeys`
## directly; `journey_list()`/`journey_get()` read them back whenever a
## caller wants them.
func restore_journeys_document(_text: String) -> void:
	if bridge != null:
		if is_same(bridge.last_documents, _restored_documents):
			return
		_restored_documents = bridge.last_documents
	clear_journeys()
	_restore_from_engine()

## Rebuilds this list from the engine's persisted `Journey`s (SP-1,
## `entities/journeys.json`), so a reopened project's journeys are back in the
## planner and not only on the map (2026-09-24; until then this list started
## empty on every open). A `Journey` keeps a name, a party-preset id and a
## route SNAPSHOT, so each entry gets that preset's party form and the saved
## route whose points equal the snapshot (`-1` when none does -- the route
## was deleted or redrawn).
##
## **Ruling AR**: a journey saved with its whole plan (`journey_get`'s `plan`
## member, `jp_compute`'s request shape) restores that plan -- the plan form,
## stage overrides, layovers, animal entries, trim and both auto flags --
## exactly as saved. A journey saved before the ruling has no `plan` member;
## it keeps the old preset-only restore (defaults overlaid with its preset,
## everything else at its defaults) and carries `restored: true` so the list
## says so. The two are told apart by `has("plan")`, never by an empty or
## default-valued plan, because a default plan is also a legitimate saved one.
func _restore_from_engine() -> void:
	if bridge == null:
		return
	var saved: Array = bridge.journey_list()
	if saved.is_empty():
		return
	var defaults: Dictionary = bridge.jp_default_plan()
	for s in saved:
		var sd: Dictionary = s
		var id := int(sd.get("id", -1))
		var full: Dictionary = bridge.journey_get(id)
		var entry: Dictionary = {
			"name": String(sd.get("name", "journey")),
			"route": _route_matching(full.get("points", PackedVector2Array())),
			## Ruling BS: the accepted resupply stops, saved with the journey
			## on both paths (`journey_get`'s `resupply_stops`).
			"resupply_accepted": (full.get("resupply_stops", []) as Array).duplicate(true),
			"engine_id": id,
		}
		if full.has("plan"):
			var saved_plan: Dictionary = full["plan"]
			## Over the defaults, so a key a newer build adds to the plan form
			## and this file's saved plan lacks still has a value.
			var plan_form: Dictionary = defaults.duplicate(true)
			for key in (saved_plan.get("plan", {}) as Dictionary).keys():
				plan_form[key] = saved_plan["plan"][key]
			entry["plan"] = plan_form
			entry["stage_overrides"] = (saved_plan.get("stage_overrides", {}) as Dictionary).duplicate(true)
			entry["layovers"] = (saved_plan.get("layovers", {}) as Dictionary).duplicate(true)
			entry["animal_entries"] = (saved_plan.get("animal_entries", {}) as Dictionary).duplicate()
			entry["trim"] = saved_plan.get("trim", Vector2(0.0, 1.0))
			## Ruling EU item 3: absent on a journey with no accepted legs.
			entry["river_legs"] = (saved_plan.get("river_legs", []) as Array).duplicate(true)
			entry["carriage_auto"] = bool(saved_plan.get("auto_carriage", false))
			entry["stage_auto"] = bool(saved_plan.get("auto_stage", false))
		else:
			var plan: Dictionary = defaults.duplicate(true)
			var preset: Dictionary = bridge.tl_get("preset", String(sd.get("party_preset", "")))
			if bool(preset.get("ok", false)):
				for key in defaults.keys():
					if key != "party_fields" and preset.has(key):
						plan[key] = preset[key]
			entry["plan"] = plan
			entry["stage_overrides"] = {}
			entry["layovers"] = {}
			entry["animal_entries"] = {}
			entry["trim"] = Vector2(0.0, 1.0)
			entry["restored"] = true
		_journeys.append(entry)
	if _bound:
		_refresh_route_choice()

## The saved route whose points equal `points` exactly (a `Journey` stores a
## copy of its route's points at save time), or `-1`.
func _route_matching(points: PackedVector2Array) -> int:
	if points.is_empty():
		return -1
	for i in bridge.route_count():
		if (bridge.route_get(i).get("points", PackedVector2Array()) as PackedVector2Array) == points:
			return i
	return -1

## Empties the list because the world its route indices pointed into is gone.
##
## Public: `setup()` connects it to `generation_finished` and to the
## world-less half of `world_loaded`, and `restore_journeys_document()` calls
## it when a newly opened project carries no journeys slot of its own.
## `_refresh_route_choice()` is what redraws the left dock's list, and it is
## only safe once `_build_left_panel()` has run — which `_bound` implies, since
## that is the only branch which creates `_left_route_section`.
## **The gate asks the whole aggregate, not one member of it.** It read
## `_journeys.is_empty() and _active_journey < 0` until 2026-09-04, and that
## early-return swallowed the reset of the *live* plan: `_route_index` is the
## third thing a new world invalidates, and with no saved journeys the guard
## was always true, so `_refresh_route_choice()` never ran and `_route_index`
## stayed pointing at a route the regenerate had destroyed.
##
## Measured (`_jp8append_probe.gd` T8, 2026-09-04): after a regenerate,
## `route_count 1 -> 0` while the right dock still drew the full plan --
## `["TIME", "LOAD", "SUPPLY REACH", "COST", "VESSELS · WATER LEGS",
## "CALCULATION TRACE"]` -- for a route that no longer existed. Pre-existing,
## not caused by the append conversion (the replacing `CTX_JOURNEY` read the
## same two fields); the conversion is what put it under a live selection,
## where it is harder to miss.
##
## `_refresh_route_choice()` is the reset: it sets `_route_index = -1` itself
## when `route_count()` is 0, and `build_results()` / `readout_text()` both
## check that first, so nothing downstream needs its own copy of the rule.
## The right dock is poked afterwards because its own `generation_finished`
## rebuild may already have run -- two connections to one signal, and only
## this one knows the plan is now stale.
func clear_journeys() -> void:
	if _journeys.is_empty() and _active_journey < 0 and _route_index < 0:
		return
	_journeys = []
	_active_journey = -1
	_override_notice = ""
	if _bound:
		_refresh_route_choice()
		_refresh_side()

## How many saved journeys reference one Travel Library entry —
## `TRAVEL_LIBRARY_SPEC.md` §4's "how many saved journeys reference it", which
## the inspector printed as a hard-coded `0`.
##
## It is answered here rather than in `travel_bridge.rs` because the journeys
## list is the shell's own state by design (see `_journeys`): the engine holds
## no journey to count. `travel_bridge.rs::animal_usage_in_journeys` was
## written when that was true of every journey anywhere; it is still true of
## the *engine*, and this is the reader that closes the gap on the shell side.
##
## `kind` is the Travel Library kind. An `animal` is matched by entry **id**
## through `animal_entries` (`_save_journey` stores that map verbatim); a
## `vessel` by **name**, because `JpPlan.vessel` is a name and the resolver
## keys on it (`travel_bridge.rs::vessel_overrides`). `vehicle` is always 0 and
## honestly so — no vehicle reaches a computed journey at all.
func journey_usage(kind: String, entry_id: String, entry_name: String) -> int:
	var n := 0
	for j in _journeys:
		var journey: Dictionary = j
		if kind == "animal":
			var entries: Dictionary = journey.get("animal_entries", {})
			if entry_id != "" and entries.values().has(entry_id):
				n += 1
		elif kind == "vessel":
			var plan: Dictionary = journey.get("plan", {})
			if entry_name != "" and String(plan.get("vessel", "")) == entry_name:
				n += 1
	return n
