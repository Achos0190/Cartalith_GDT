extends DccShell
class_name DccApp

## The application root: the frame plus everything hung off it.
##
## `DccShell` owns geometry and nothing else. This script owns composition --
## it creates the one `EngineBridge`, builds the seven program menus, attaches
## the viewport, registers the five workspaces, and answers the menu callbacks.
## Anything that needs world state goes through `bridge`.

## The one `EngineBridge`, created during setup; everything that needs world state goes through it (see the header).
var bridge: EngineBridge
## The map viewport node, created during setup and attached to the shell's viewport region.
var viewport: ViewportHost
## The program menus' model (`DccMenus`); its `ID_*` constants are what the menu callbacks in this file switch on.
var menus := DccMenus.new()

## File ▸ New world…; built once during setup and reused.
var new_world_dialog: NewWorldDialog
## The World Data window (`WorldDataWindow`), built with `setup(bridge)`.
var world_data_window: WorldDataWindow
## The resource overlay, anchored to the top-right of the shell (`Control.PRESET_TOP_RIGHT`).
var resource_overlay: ResourceOverlay
## The generation-info dialog.
var gen_info_dialog: GenInfoDialog
## The keyboard shortcuts dialog; its `UNLISTED` list names the shortcuts the menus do not carry.
var shortcuts_dialog: ShortcutsDialog
## `Preferences ▸ Assistant…` (LLM-2): the optional LLM assistant's settings and its consent card.
var assistant_settings_window: LlmSettingsWindow
## `Preferences ▸ Quick bar…` (CQ-3) and the menu-row right-click pin gesture.
var quick_bar_window: QuickBarWindow
var quick_bar_menu_pin: QuickBarMenuPin
## The phone's quick bar (CQ-6): its MAP-sheet chip row, MORE section source and `All...` list. A plain
## controller that creates nothing until a pin or the Assistant chip is wanted (`quick_bar_phone.gd`).
var phone_quick: QuickBarPhone
## LLM-3: the prose and Vault assistant (`Story ▸ Ask the assistant about the selection`). Since PC-6 its
## content is the Context panel's Ask tab on the desktop and tablet, and this dialog the window form and
## the phone's sheet (`LlmAssistantWindow.open()`).
var assistant_window: LlmAssistantWindow
## The journey planner view (`JourneyPlannerView`).
var journey_planner_view: JourneyPlannerView
## The layers popover (`LayersPopover`).
var layers_popover: LayersPopover
## The right-dock controller (`RightDock`); also appended to `_workspaces` so the selection forwarding loop reaches it.
var right_dock_ctrl: RightDock
## The shared LOOK undo/redo history (ramp stops, biome colours, style presets;
## Ruling BY item 2, `shell/look_history.gd`). Untyped on purpose: the script has
## no `class_name` (no `godot --import` pass needed). Separate from the engine's
## heightmap undo; `undo_last()`/`redo_last()` below pick whichever history the
## most recent edit belonged to. Session-only, cleared by
## `_refresh_world_dependent()`.
var look_history = preload("res://shell/look_history.gd").new()
## LLM-5: the grouped undo (`shell/undo_group.gd`): several edits applied as one
## change (an Assistant Apply) undo and redo as ONE step through `undo_last()` /
## `redo_last()` below, which ask it first. Empty unless something opened a
## group, and with no group every one of its checks answers "not mine", so the
## single-step paths below behave exactly as before. Untyped for the reason
## `look_history` is. Session-only; `_refresh_world_dependent()` tells it.
var undo_groups = preload("res://shell/undo_group.gd").new()
## PC-3 leftover: the undo history of the strip's + Record year (`year_record_history.gd`).
var year_history = preload("res://shell/year_record_history.gd").new()
## The cross-section's bottom strip (`design/Cartalith Measurement Toolbar
## .dc.html` state 2). A `viewport_content` overlay rather than a shell
## region -- see `section_strip.gd`'s own header for why. Hidden unless the
## Measure tool's Cross-section mode has a reading.
var section_strip: SectionStrip
## The unified Sculpt/Paint/Measure tool bar (`design/Cartalith Paint
## Toolbar.dc.html`). Not a `Node` -- it owns no scene state of its own, only
## the callback that fills `tool_options_row`.
var tool_bar: DccToolBar
## The data manager window (`DataManagerWindow`), long-lived like its neighbours.
var data_manager_window: DataManagerWindow
## The asset library window (`AssetLibraryWindow`), long-lived.
var asset_library_window: AssetLibraryWindow
## The travel library window (`TravelLibraryWindow`), long-lived.
var travel_library_window: TravelLibraryWindow
## `GUI_GAP_REGISTER.md` UM-02, the reference's `cityViewerModal`. Long-lived
## for the same reason as its neighbours here -- it keeps a settlement picker
## and a canvas pan/zoom worth holding between opens.
var city_viewer_window: CityViewerWindow
## `placeEditPopup` / `_civPopulatePlaceEditor` and `civFactionsModal` /
## `_civOpenFactionsModal` (`PARITY_AUDIT.md` §5 items 3, 9, 10).
var place_editor_window: PlaceEditorWindow
## The factions modal (`civFactionsModal` per the line above).
var faction_roster_window: FactionRosterWindow
## `lazy-riding-piglet.md` Batch D -- artboard 1f's own "separate popup"
## framing. A pure UI over `SettlementTypeStore`'s static state (see that
## file's own top-of-file doc), not a data path of its own.
var settlement_types_window: SettlementTypesWindow
## `lazy-riding-piglet.md` Batch F -- artboard 1h. World-level (one active
## rule set feeds every `urban_layouts()` call, except a settlement the City
## Viewer's Town plan pins to its own rule set -- Ruling J), opened from the Place
## editor's Layout tab ("Generation rules… ↗", previously a disabled
## placeholder). Not a data path of its own beyond `EngineBridge`'s
## `*_urban_rules` calls, which read/write `WorldGen.urban_rules` directly.
var generation_rules_window: GenerationRulesWindow
## The Markdown Vault panel (`MARKDOWN_VAULT_SCOPE.md` milestone 1). Opened
## scoped to one entity, or on its overview. The kinds it can be scoped to are
## `EngineBridge.vault_entity_kinds()`, never a list written here -- that list
## grew from three to five on 2026-08-25 and the transcriptions did not.
var vault_window: VaultWindow
## Long-lived, unlike `DccBrowseDialog` (which spawns and frees per pick):
## the gallery holds a scope chip and a search query worth keeping between
## opens, exactly like every other window on this list.
var open_project_dialog: OpenProjectDialog
## The phone's own entry screen (`phone_project_picker.gd`'s own header for
## the full reasoning) -- `null` on desktop and tablet, never constructed
## there at all, so `is_phone()` is what every reader below has to check
## rather than a visibility flag on a node that might not exist.
var phone_project_picker: PhoneProjectPicker

## The path `bridge.load_save(path)` last succeeded with, remembered here
## (Godot-side only, no Rust change) so File ▸ Show project on disk and
## Data ▸ Recent worlds have something real to act on --
## `DCC_SHELL_SPEC.md` §2.1. Empty until a project has been opened.
var current_project_path := ""

## Owner rulings 28/29's optional stored LOD tile pyramid: "optional, default
## off, with its size shown at save time," home is the save affordance
## (`LARGE_ITEM_RULINGS.md`, `OUTSTANDING_WORK.md` §2.4). No canvas draws
## this control -- the owner explicitly authorised building it now anyway as
## a plain undesigned checkbox, a disclosed exception to this project's usual
## "GUI needs canvas parity" rule, approved specifically for this row.
##
## Sticky for the session, not per-save: the checkbox only appears in
## `save_project_as()`'s dialog (there is no dialog on a quick File ▸ Save
## over an already-chosen path), so the last choice a person made carries
## forward to `save_project()`'s quiet re-saves rather than silently reverting
## to off every time. Starts `false`, matching ruling 28's own default.
var _include_lod_tiles_pref := false

## Lane GATE part B, 2026-09-13. The exact sentence `_load_project()`'s own
## failure branch already sends to `set_status("hint", …)` and
## `_show_phone_toast()`, kept here too for a caller whose own screen has
## neither -- `phone_project_picker.gd`'s full-screen `AcceptDialog` sits in
## front of both (see that file's `_pick_world()` for why: an embedded
## `Window` always composites over the ordinary canvas `_phone_root` toasts
## live in, full-screen or not, so a phone toast fired while this dialog is
## up is never seen). Reset to "" at the top of every `_load_project()` call,
## set only on its refusal branch -- read right after `open_recent_project()`
## returns `false`, never held across an unrelated later call.
var last_open_refusal := ""

## The built workspace controls (world, civilization, cartography, in `_register_workspaces()` order, then the right dock); the loops that forward selection, stale marks and refreshes iterate it.
var _workspaces: Array = []
## Region-visibility map from `DccMenus.ID_WIN_*` to the node whose `visible` is the whole truth (timeline and rail, plus the docks and status row where built); see its assignment.
var _region_nodes: Dictionary = {}

# -- §4.5 Tool palette ---------------------------------------------------------
#
# One shared `ButtonGroup` across every domain's TOOLS block is the entire
# mechanism `UI_SHELL_DESIGN.md`'s "one tool is armed at a time, globally" and
# "switching workspace never disarms it" both need -- see `DccWidgets.
# tool_button()`'s own doc comment for why. A domain workspace never talks to
# another domain's tool; it registers a click/drag handler under its own tool
# id and never learns whether anyone else's tool exists.

## Emitted when the armed tool changes, with its tool id; `_sync_tool_strip` listens. While the engine is busy the emit is deferred (`_arm_pending`).
signal tool_armed(id: String)

## The one `ButtonGroup` shared by every domain's tool buttons (see the block above).
var tool_group := ButtonGroup.new()
## The armed tool id; "inspect" at start. Runs ahead of `_emitted_tool` only while `_arm_pending`.
var armed_tool := "inspect"
## Ruling EK: the Stylo 2 Pen link facade (`pen_link.gd`). A child node made in `_ready`; "absent" without the plugin.
var pen_link: PenLink
## True from an `arm_tool` made while the engine was busy until `_flush_deferred_arm`
## has told the `tool_armed` listeners (see `arm_tool`'s doc comment).
var _arm_pending := false
## The tool the `tool_armed` listeners were last told about; `armed_tool` runs ahead of it
## only while `_arm_pending`.
var _emitted_tool := "inspect"

## tool id -> Callable(gx: float, gy: float). Populated by each workspace's
## own `setup()`. A click/drag while Inspect (or an unregistered id) is armed
## does nothing here -- Inspect's own behaviour is `overlay`'s unconditional
## `settlement_selected` emission, already wired in `_wire_selection()`, not a
## registered handler.
var _click_handlers: Dictionary = {}
## tool id -> Callable(gx, gy), run on drag motion for the armed tool (`register_tool_drag_handler`).
var _drag_handlers: Dictionary = {}
var _release_handlers: Dictionary = {}   ## Callable(gx, gy, valid) -- a drag gesture's end.
## tool id -> Callable(), called on Escape instead of the default disarm, for
## a multi-click tool that needs Escape to commit in-progress geometry first
## (§4.5.6: Way, Route). Returning nothing and not disarming is up to the
## handler; most tools don't need one and just fall through to the default.
var _escape_handlers: Dictionary = {}
## tool id -> Callable(), called on Backspace. Added for the measurement
## toolbar's own `⌫ drop last` (`design/Cartalith Measurement Toolbar.dc.html`
## state 1's modifier row) -- the same shape as the four dictionaries above,
## rather than a keyboard listener inside `global_tools.gd`, because Escape
## and Delete already arrive through `_unhandled_key_input` here and a second
## key path would be a second place to look when one of them stops working.
var _backspace_handlers: Dictionary = {}

## MS-5: how the armed tool treats a one-finger drag on a touch map, as `ViewportHost.TOOL_*`.
##   - `TOOL_NONE` (Inspect): the drag pans, a tap selects, and double-tap and thumb zoom are on.
##   - `TOOL_PLACING` (Measure, Settlement, Label, Icon, Conflict, Route): a tap places something, so a drag pans
##     but double-tap and thumb zoom stay off (a double tap would place twice; Ruling EC item 4).
##   - `TOOL_DRAWING` (sculpt, paint, colour paint, Region, Territory, Lasso, Way, and every id this table does not
##     name): one finger draws, the pan latch appears, and the gestures work only while it is on.
## `MOBILE_SHELL_PROPOSAL.md` section 2.5 names the seven tap tools; the table is that list. An id it does not
## know is a DRAWING tool, never a tap tool: that is today's behaviour (the finger belongs to the tool), so a
## tool added later keeps its drag until someone classifies it, and the failure is a visible latch, not a drag that
## silently stops reaching the tool.
static func tool_kind(id: String) -> int:
	match id:
		"inspect":
			return ViewportHost.TOOL_NONE
		"measure", "settlement", "label", "icon", "poi", "conflict", "route", "move_element", "colour_fill":
			## `colour_fill` (CP-5): a tap seeds the crater outline, so a one-finger drag pans, like the tap tools.
			return ViewportHost.TOOL_PLACING
	return ViewportHost.TOOL_DRAWING

## True only while `call_arming_from_map()` runs its callable (Ruling EJ item 2).
var _arm_from_map := false

## Runs `cb` (a map-side control's action: a fan slot, the tool strip's return arrow, a context-card row) with
## `arm_tool` told it came from the map, so a tool it arms drops the phone sheet to peek. Never leaves the flag set:
## it is cleared after the call whatever the callable did. Anything armed from a dock calls `arm_tool` directly and
## is unaffected.
func call_arming_from_map(cb: Callable) -> void:
	if not cb.is_valid():
		return
	_arm_from_map = true
	cb.call()
	_arm_from_map = false

## The word a status line uses for tool `id`: "Pins" for `poi` (P-12, Ruling IK, IA-6: one name everywhere a user
## reads it, as the palette and the tool fan already say), the id capitalised otherwise. Never returns the engine's "Poi".
static func tool_word(id: String) -> String:
	return "Pins" if id == "poi" else id.capitalize()

## Arms tool `id` globally -- the one entry every palette cell, key, menu row and
## workspace funnels through (`DccWidgets.tool_strip()`, `global_tools.gd`,
## `journey_planner_view.gd`). No-op when `id` is already armed, so callers that
## need a side effect on re-arm must not rely on `tool_armed` firing.
## An id nobody registered a handler for is legal: clicks just stay inert (see
## `_click_handlers`).
##
## **While a generation or landmark run holds the engine the `tool_armed` emit is
## DEFERRED, not skipped** (found-bug sweep 2026-10-11: the arming panics batch G left
## open). Twelve listeners hang off that signal -- the sculpt/paint/measure options bar,
## the Label/Icon/Way/Route/Territory panels, Measure's and Region's engine begin/clear
## calls, the right dock's context -- and every one of them reads or writes `world_gen`,
## which the worker owns for the whole run: each such call is the `Gd<T>::bind() failed`
## panic (63 over one burst of arms, 1 to 9 per tool). Gating twelve listeners one by one
## would leave the thirteenth to leak, so the gate sits at the root: `armed_tool` changes
## at once (the palette lights, the status line says what is pending, Escape and a second
## arm behave), and the listeners are told ONCE when the engine is free
## (`_flush_deferred_arm`, on `generation_finished`, `landmark_finished` and
## `landmark_refine_finished`) with the tool that is armed THEN -- so several arms in one
## run reach the listeners as one edge from the last tool they saw, and arming back onto
## that tool is no edge at all. Never emit `tool_armed` from anywhere else, and never call
## an engine `#[func]` from this function's deferred branch.
func arm_tool(id: String) -> void:
	if armed_tool == id:
		return
	## 3D-5 (`3D_VIEWPORT_SCOPE.md` §3.14): the 3D view does not edit the map, so a tool that does is refused here, at the
	## root every palette cell, key, menu row and card row arms through, and the status line says why. The palette's
	## cells carry the same reason as a tooltip (`_sync_tool_locks`), so the refusal is never the first the user hears.
	if viewport != null and viewport.is_3d() and GlobalTools.tool_3d_reason(id) != "":
		set_status("hint", "%s: %s" % [tool_word(id), GlobalTools.tool_3d_reason(id)], "warn")
		_sync_tool_strip(armed_tool)
		return
	armed_tool = id
	## Ruling EJ item 2 (MS-5): a tool armed FROM THE MAP (the fan, the strip, the context card) drops the phone
	## sheet to peek so the map is clear to use it; one armed from the dock leaves the sheet where it is. The flag
	## is set only inside `call_arming_from_map()`, so no other route can trigger it. Before the engine-busy
	## branch, like `set_tool_kind`: the sheet follows the user's choice at once, not when the listeners are told.
	if _arm_from_map and id != "inspect" and has_method("phone_drop_sheet_to_peek"):
		call("phone_drop_sheet_to_peek")
	## MS-5 (`MOBILE_SHELL_PROPOSAL.md` section 2.5, items 3 and 4): the map's touch routing and its pan latch
	## follow the armed tool. Pushed HERE, at the root and before the engine-busy branch below, because
	## `armed_tool` changes at once while the `tool_armed` emit may be deferred -- a finger that lands while a
	## generation runs must already be routed by the tool the user has just chosen.
	if viewport != null:
		viewport.set_tool_kind(tool_kind(id))
	## `BUILD_ANSWERS.md` §4's "tool arm", 10 ms. Inside the early-return guard
	## on purpose: re-arming the tool already armed is a no-op everywhere else
	## in this function and buzzing for it would be the one part that fired.
	## `_haptic()` (`DccShell`) is itself a no-op off Android/iOS, so nothing
	## about the desktop path changes.
	_haptic("tool_arm")
	if bridge != null and bridge.generating:
		_arm_pending = true
		_sync_tool_strip(id)
		set_status("hint", "%s armed — its controls appear when the world finishes generating" % tool_word(id), "text_ghost")
		return
	_complete_arm(id)

## The listener half of `arm_tool`: tells every `tool_armed` listener, then hands the
## timeline row back and writes the status hint. Runs at once when the engine is free and
## from `_flush_deferred_arm` otherwise; it is the only writer of `_arm_pending = false`
## and of `_emitted_tool`, so the deferral bookkeeping cannot drift. Must never run while
## `bridge.generating` (the listeners it fires call the engine).
func _complete_arm(id: String) -> void:
	_arm_pending = false
	_emitted_tool = id
	tool_armed.emit(id)
	## **The timeline strip's hand-back (JP-13).** `journey_planner_view.gd`
	## borrows `timeline_row` while the Journey tool is armed and empties it
	## again on disarm -- in `_recompute_visibility()`, which the emit above
	## has just run synchronously. Its comment there says it is clearing the
	## row "back to that empty state", and that premise stopped being true
	## when `_fill_timeline_strip()` gave CIVIL an owner for the row: the
	## strip simply stayed blank for the rest of the session.
	##
	## Refilling here rather than in that file keeps the borrow one-sided --
	## the view takes the row and gives it back, and this is the giving back.
	## Gated on the row actually being empty and the tool no longer being
	## Journey, so re-arming Journey (which fills the row itself, a few frames
	## into `_compute()`) is never fought over.
	if id != "journey" and timeline_row != null and timeline_bar != null and timeline_bar.visible \
			and timeline_row.get_child_count() == 0:
		_fill_timeline_strip()
	set_status("hint", "" if id == "inspect" else "%s armed — Esc to release" % tool_word(id), "text_ghost")

## Replays the `tool_armed` emit that `arm_tool` deferred while the engine was busy.
## Connected (through `call_deferred`, so every synchronous `generation_finished` listener
## -- the redraft, the bar refresh, the viewport -- has run first) to the three signals
## that end an engine-owning run; takes one ignored argument so the `bool` signal and the
## two `Dictionary` ones can share it. Does nothing while a run is still in flight (a
## replay must never itself be the unguarded call), nothing when no arm was deferred, and
## nothing when the tool armed now is the one the listeners last saw (A armed and un-armed
## inside one run is no edge).
func _flush_deferred_arm(_r: Variant = null) -> void:
	if not _arm_pending or bridge == null or bridge.generating:
		return
	if armed_tool == _emitted_tool:
		_arm_pending = false
		return
	_complete_arm(armed_tool)

## **The tool palette is its own horizontal bar at the top of the window**
## (owner, 2026-09-23: *"the tools should be in a horizontal toolbar that sits
## on top, following the dcc design"*). Each domain's `DccWidgets.tools_block()`
## call registers its entries here instead of drawing them in its dock, and
## `_tool_palette_row` draws the four global cells plus the ACTIVE domain's own,
## re-drawn on every domain or mode change (`workspace_changed`, which
## `_select_domain()` emits for both).
##
## **A bar of its own, not a prefix on the tool-options bar.** That was built
## first and measured: the palette is 135-287 px wide and the options bar's
## contents are already up to 1 440 px (CIVIL ▸ Territory), so prefixing it
## raised the window's minimum width past 1 600 px (Territory 1 756) and past
## 1 280 px in two more contexts (Settlement 1 519, CARTO ▸ Region 1 342), each
## of which pushes the right dock off screen. `ENV:108-148` is the canvas's own
## precedent for a second `--tbH` row in this position -- its "horizontal tool
## rail", `height:var(--tbH);gap:10px;padding:0 var(--pad);border-bottom:1px
## solid var(--hair)`, directly above the tool-options bar -- so the geometry
## here is that row's. Off the phone only; `tools_block()` says why the phone
## keeps its dock copy.
var _domain_tools: Dictionary = {}
## The tool palette's bar, directly above the tool-options bar (see the block above); off the phone only.
var tool_palette_bar: PanelContainer
## The row inside `tool_palette_bar` that is rebuilt for the active domain.
var _tool_palette_row: HBoxContainer
## The strip `DccWidgets.tool_strip` returns; `is_instance_valid` is tested before use because the row is rebuilt.
var _tool_strip_row: HBoxContainer
## The user's quick cluster at the palette row's right end (`quick_bar.gd`, CQ-2 of
## `CUSTOM_QUICK_BAR_SCOPE.md`) and the rule before it. Both outlive `_rebuild_tool_strip()`:
## the pins live in `DccSettings`, so only their chips are re-derived, by `refresh()`.
var _quick_bar: DccQuickBar
var _quick_rule: Control

## Inserted into the shell's own top-level stack directly above
## `tool_options_bar`, from here rather than from `dcc_shell.gd`'s desktop
## composition because the palette's buttons join `tool_group` and arm through
## `arm_tool()`, both of which live on this class.
var _palette_workspace_relay: Callable

## Adds the tool palette bar above the tool options bar (desktop and tablet only): a 1 px rule, the quick-bar cluster,
## and a row the palette fills. The quick bar is set up deferred, once the menus exist. The workspace-changed relay is
## stored in a field so unmount can disconnect exactly it.
func _install_tool_palette_bar() -> void:
	if is_phone() or tool_options_bar == null:
		return
	var bar := PanelContainer.new()
	bar.name = "ToolPaletteBar"
	bar.custom_minimum_size.y = DccTheme.role_px("h_tool_options")
	bar.add_theme_stylebox_override("panel", DccTheme.panel("panel_alt", {"bottom": 1}))
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_left", 14)
	pad.add_theme_constant_override("margin_right", 14)
	_tool_palette_row = HBoxContainer.new()
	pad.add_child(_tool_palette_row)
	bar.add_child(pad)
	var host := tool_options_bar.get_parent()
	host.add_child(bar)
	host.move_child(bar, tool_options_bar.get_index())
	tool_palette_bar = bar
	## The quick cluster: a rule, then the pins (CQ-2). Created here, filled by `setup()` once
	## the menus exist (`_ready()` builds them after this call), so its first index walk sees
	## every menu row.
	_quick_rule = _quick_bar_rule()
	_tool_palette_row.add_child(_quick_rule)
	_quick_bar = DccQuickBar.new()
	_tool_palette_row.add_child(_quick_bar)
	_quick_bar.setup.call_deferred(self)
	## MS-1 S4.2: a field, so `_unmount_app_composition()` can disconnect exactly this one (an app-owned lambda
	## outlives the bar it captured), and null-safe for the window between an unmount and the next mount.
	_palette_workspace_relay = func(_id: String):
		_rebuild_tool_strip()
		if _quick_bar != null:
			_quick_bar.refresh()
	workspace_changed.connect(_palette_workspace_relay)
	_rebuild_tool_strip()

## The 1 px rule between the palette cells and the quick cluster: the same mark
## `DccWidgets.tool_strip()` draws between the global and the domain cells.
func _quick_bar_rule() -> Control:
	var div := ColorRect.new()
	div.color = DccTheme.c("line_soft")
	div.custom_minimum_size = Vector2(1, 30)
	div.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var m := MarginContainer.new()
	m.name = "QuickBarRule"
	m.add_theme_constant_override("margin_left", 3)
	m.add_theme_constant_override("margin_right", 3)
	m.add_child(div)
	return m

## Registers `domain`'s tool-palette entries (called by each domain's
## `DccWidgets.tools_block()`). Redraws the bar only when `domain` is the active
## one; other domains are drawn when `workspace_changed` selects them.
func set_domain_tools(domain: String, entries: Array) -> void:
	_domain_tools[domain] = entries
	if domain == active_domain():
		_rebuild_tool_strip()
		_sync_phone_tool_palette()

## Ruling FL item 1 (MS-3), the phone's half of the palette: a row of the ACTIVE domain's tools at the TOP of the
## domain sheet (`_phone_dom_host`, ahead of the dock's mode switch and scroller). The cells are
## `DccWidgets.tool_palette_flow()`'s, built from `_strip_entries()` -- the registry and the SCULPT-only gating the
## desktop palette bar reads -- so there is one definition of a domain's tools and no second chip strip: the dock's
## section headers stay the only chips. Rebuilt on every domain or mode change and whenever a workspace re-registers
## (the same two triggers as `_rebuild_tool_strip()`); a no-op off the phone, and before the sheet exists. `on` false
## (the sheet is not showing the dock: a tool is armed from the pin palette, or the MAP tab) frees the row so a hidden
## copy cannot keep a shortcut live.
func _sync_phone_tool_palette(on: bool = true) -> void:
	if not _phone or _phone_dom_host == null or not is_instance_valid(_phone_dom_host):
		return
	if is_instance_valid(_phone_tool_palette):
		_phone_dom_host.remove_child(_phone_tool_palette)
		_phone_tool_palette.queue_free()
	_phone_tool_palette = null
	if not on:
		return
	## Inset like the dock's own rows (its content is 14 px in from the sheet edge); the first capture of the bare row
	## had the Inspect cell flush against the screen edge.
	var pad := MarginContainer.new()
	pad.name = "DomToolPalette"
	for side in ["left", "right"]:
		pad.add_theme_constant_override("margin_" + side, phone_px(10))
	pad.add_theme_constant_override("margin_top", phone_px(4))
	pad.add_theme_constant_override("margin_bottom", phone_px(4))
	pad.add_child(DccWidgets.tool_palette_flow(self, tool_group, _strip_entries()))
	_phone_tool_palette = pad
	_phone_dom_host.add_child(_phone_tool_palette)
	_phone_dom_host.move_child(_phone_tool_palette, 0)
	_sync_tool_strip(armed_tool)

## The phone sheet's palette row (`_sync_phone_tool_palette()`); freed and rebuilt, so `is_instance_valid` first.
var _phone_tool_palette: Control

## The active domain's entries, less any whose `modes` exclude the active mode
## (WORLD's Biome & Terrain Paint is SCULPT-only, Ruling L).
func _strip_entries() -> Array:
	var dom := active_domain()
	var mode := active_mode(dom)
	var entries: Array = []
	for e in _domain_tools.get(dom, []):
		if not (e as Dictionary).has("modes") or (e["modes"] as Array).has(mode):
			entries.append(e)
	return entries

## Frees and re-draws the palette row for the active domain/mode. Does nothing
## before `_install_tool_palette_bar()` has run (or on the phone, which has no bar).
## Not for per-arm use -- `_sync_tool_strip()` relights the lit cell instead.
func _rebuild_tool_strip() -> void:
	if _tool_palette_row == null:
		return
	for c in _tool_palette_row.get_children():
		if c == _quick_bar or c == _quick_rule:
			continue
		_tool_palette_row.remove_child(c)
		c.queue_free()
	_tool_strip_row = DccWidgets.tool_strip(_tool_palette_row, self, tool_group, _strip_entries())
	## `tool_strip()` appends its row, so the quick cluster is moved back to the end.
	if _quick_rule != null:
		_tool_palette_row.move_child(_quick_rule, -1)
		_tool_palette_row.move_child(_quick_bar, -1)

## Keeps the palette's lit cell on `armed_tool` -- arming from a key, a menu,
## the WORLD feature grid or Escape does not rebuild the palette, and its
## buttons are not the group's only members.
func _sync_tool_strip(id: String) -> void:
	for row in [_tool_strip_row, _phone_tool_palette]:
		if not is_instance_valid(row):
			continue
		for b in (row as Control).find_children("*", "Button", true, false):
			if (b as Button).toggle_mode:
				(b as Button).set_pressed_no_signal(String(b.get_meta(DccWidgets.TOOL_ID_META, "")) == id)
	_sync_tool_locks()

## 3D-5: while the 3D view shows, the palette cells of the tools that edit the 2D map are disabled and their tooltip
## says why (`GlobalTools.tool_3d_reason`); leaving 3D restores them. Never touches a cell's pressed state.
func _sync_tool_locks() -> void:
	var in3d: bool = viewport != null and viewport.is_3d()
	for row in [_tool_strip_row, _phone_tool_palette]:
		if not is_instance_valid(row):
			continue
		for b in (row as Control).find_children("*", "Button", true, false):
			var tid := String(b.get_meta(DccWidgets.TOOL_ID_META, ""))
			if tid == "":
				continue
			var why := GlobalTools.tool_3d_reason(tid) if in3d else ""
			var btn := b as Button
			if why != "":
				if not btn.has_meta("t3d_tip"):
					btn.set_meta("t3d_tip", btn.tooltip_text)
				btn.tooltip_text = "%s: %s" % [String(btn.get_meta("t3d_tip")), why]
				btn.disabled = true
				btn.add_theme_color_override("icon_disabled_color", DccTheme.c("text_ghost"))
			elif btn.has_meta("t3d_tip"):
				btn.tooltip_text = String(btn.get_meta("t3d_tip"))
				btn.remove_meta("t3d_tip")
				btn.disabled = false
				btn.remove_theme_color_override("icon_disabled_color")

## `viewport.view_mode_changed`: entering 3D disarms a tool 3D cannot run (back to Inspect), then locks the palette;
## leaving 3D unlocks it.
func _on_view_mode_changed(on: bool) -> void:
	if on and GlobalTools.tool_3d_reason(armed_tool) != "":
		var dropped := armed_tool
		arm_tool("inspect")
		set_status("hint", "%s released: %s" % [tool_word(dropped), GlobalTools.tool_3d_reason(dropped)], "warn")
	_sync_tool_locks()

## Registers `handler(gx, gy)` as tool `id`'s map-click action. One handler per
## id; a later registration replaces the earlier one.
func register_tool_click_handler(id: String, handler: Callable) -> void:
	_click_handlers[id] = handler

## Registers `handler(gx, gy)` as tool `id`'s drag-motion action (see `_drag_handlers`).
func register_tool_drag_handler(id: String, handler: Callable) -> void:
	_drag_handlers[id] = handler

## Registers `handler()` to run on Escape for tool `id` before the default
## disarm (see `_escape_handlers` and `_escape_action()`).
func register_tool_escape_handler(id: String, handler: Callable) -> void:
	_escape_handlers[id] = handler

## Registers `handler(gx, gy, valid)` for the end of a drag gesture on tool `id`;
## `valid` is the release's own validity flag as emitted by `viewport.map_released`.
func register_tool_release_handler(id: String, handler: Callable) -> void:
	_release_handlers[id] = handler

## Registers `handler()` to run on Backspace while tool `id` is armed
## (see `_backspace_handlers`).
func register_tool_backspace_handler(id: String, handler: Callable) -> void:
	_backspace_handlers[id] = handler

## `viewport.map_clicked` sink: forwards to the armed tool's click handler, if any.
## Inspect and unregistered ids fall through silently (Inspect is handled by the
## overlay's own `settlement_selected`, see `_wire_selection()`).
##
## **Dropped while a generation or landmark run holds the engine** (arming-panics sweep
## 2026-10-11, `_map_input_busy`): every registered handler (sculpt/paint strokes, Measure,
## Region, Label, Icon, Way, Route, Territory, Settlement ...) reads or writes `world_gen`,
## and each such call is the `bind() failed` panic -- 1 to 20 per tap. A refused tap says so in
## the status bar; it is not queued (a replay would land on a different world).
func _on_map_clicked(gx: float, gy: float) -> void:
	if _map_input_busy():
		return
	if _click_handlers.has(armed_tool):
		_click_handlers[armed_tool].call(gx, gy)

## True (and the status line says why) while `bridge.generating`: the gate `_on_map_clicked`
## uses. Drag and release drop silently instead -- a drag is dozens of events a second and the
## click that began the gesture already said so. A null bridge is "not busy".
func _map_input_busy() -> bool:
	if bridge == null or not bridge.generating:
		return false
	set_status("hint", "Not done: %s on the map -- the world is generating. Try again when it finishes." % tool_word(armed_tool), "warn")
	return true

## `viewport.map_dragged` sink: forwards to the armed tool's drag handler, if any (dropped
## while the engine is busy, see `_on_map_clicked`).
func _on_map_dragged(gx: float, gy: float) -> void:
	if bridge != null and bridge.generating:
		return
	if _drag_handlers.has(armed_tool):
		_drag_handlers[armed_tool].call(gx, gy)

## `viewport.map_released` sink: forwards to the armed tool's release handler, if any (dropped
## while the engine is busy, see `_on_map_clicked`).
func _on_map_released(gx: float, gy: float, valid: bool) -> void:
	if bridge != null and bridge.generating:
		return
	if _release_handlers.has(armed_tool):
		_release_handlers[armed_tool].call(gx, gy, valid)

## Ruling EO's touch chips (`element_chips.gd`). The strip the tapped element's chips are drawn in.
const ElementChipsScript := preload("res://shell/element_chips.gd")
var element_chips: PanelContainer

## `map_overlay.gd::element_tapped`: a finger tapped a map element. With Inspect armed on a touch form the element is
## selected by the overlay's own signals already; this asks the broker for the same rows a long press would present and
## shows the ones that carry a `tap` key as chips. Desktop (no tap gesture), another armed tool (a tap then places
## something) and a generating engine show nothing.
func _on_element_tapped(raw: Dictionary) -> void:
	if armed_tool != "inspect" or not (DccTheme.is_phone() or DccTheme.is_tablet()):
		return
	if bridge == null or bridge.generating or context_broker == null:
		return
	## The tap SELECTS the element it hit (Ruling EO item 1), so a label's or icon's note reaches the Context
	## panel's Note tab; the chips follow. Done before the chips so a selection change cannot hide them.
	_select_pick(raw)
	var req := context_broker.build_request(raw)
	var rows := context_broker.collect(req)
	var title := ""
	for h in req.get("hits", []):
		if String((h as Dictionary).get("label", "")) != "":
			title = String((h as Dictionary)["label"])
			break
	var unit := float(_phone_scale) if DccTheme.is_phone() else 1.0
	element_chips.show_for(title, rows, Callable(), unit)
	## **On the phone the selection above has just opened the right sheet over the map** (`RightDock._show_on_phone`),
	## and the chips are children of the map host, so they would sit UNDER it: measured, a finger on the Rename chip
	## pressed the sheet's "Why it is here" button instead. With chips up the sheet goes away (it is one swipe off);
	## a tap that made no chips (a river, bare ground that selected something) keeps the sheet it opened.
	if element_chips.visible and not right_dock_ctrl.waiting_list_open():   # FX-08c: the list leaves the map free
		phone_hide_right_sheet()
	## Placed from the tapped point, which is on the map by definition (a layout guess about the bars is not):
	## centred above the finger, or below it when there is no room above, clamped inside the host's insets.
	var ins: Dictionary = viewport._safe_insets
	var at: Vector2 = viewport.get_global_transform().affine_inverse() * (viewport.overlay.get_global_transform() * Vector2(raw.get("screen_pos", Vector2.ZERO)))
	var w: float = element_chips.size.x
	var h: float = element_chips.size.y
	var x := clampf(at.x - w * 0.5, float(ins.get("left", 10.0)), maxf(viewport.size.x - float(ins.get("right", 10.0)) - w, 0.0))
	var gap := 28.0 * unit  ## clear of the fingertip, in the form's own unit
	var y := at.y - h - gap
	if y < float(ins.get("top", 10.0)):
		y = at.y + gap
	element_chips.position = Vector2(x, y)

## Edit-from-context, the Note tab: a mouse click on the plate (`map_overlay.gd::element_clicked`). With Inspect armed
## it asks the overlay what is under the pointer and selects a label or icon there (`_select_pick`). Every other armed
## tool, and an engine that is generating, do nothing: a click then places or paints something.
func _on_element_clicked(local_pos: Vector2) -> void:
	if armed_tool != "inspect" or bridge == null or bridge.generating:
		return
	_select_pick(viewport.overlay.request_at(local_pos, "mouse"))
	_open_marker_card(local_pos)

## CL-3 (Ruling EW item 3, `CITY_MAP_LOOK_SCOPE.md` section 4.3): a left click on a MARKER (a settlement, a landmark pin or a
## placed icon) opens the existing information card for that one marker, with its Note section, through the
## existing broker (`ContextBroker.resolve`): no second path, one selection (the press already made it), no map edit.
## Reached only from `_on_element_clicked`, so only with the pointer (`inspect`) tool armed and the engine idle; an
## armed Route, Settlement or Sculpt tool never gets here and keeps placing or painting. The marker is the overlay's own
## pick (`marker_at`, the one `_pick_mark`), so the card is for exactly what the press selected. Nothing under the
## pointer, or a pick the request's hit list does not contain, opens nothing. The request's `source` is `"click"`:
## `present()` treats every source but `"touch"` as a pointer, so a click's card places like a right-click's.
## A touch tap never comes here (`element_tapped` shows the chips instead, Ruling EO).
func _open_marker_card(local_pos: Vector2) -> void:
	var m: Dictionary = viewport.overlay.marker_at(local_pos)
	if m.is_empty() or context_broker == null:
		return
	var raw: Dictionary = viewport.overlay.request_at(local_pos, "click")
	if raw.is_empty():
		return
	var hit: Dictionary = {}
	for h in raw.get("hits", []):
		var hd := h as Dictionary
		## An icon's list index is the overlay's, the hit's `id` the engine's: the nearest icon hit is the marker.
		if String(hd.get("kind", "")) == String(m["kind"]) and (String(m["kind"]) == "icon" or int(hd.get("id", -1)) == int(m["id"])):
			hit = hd
			break
	if hit.is_empty():
		return
	raw["all_hits"] = raw["hits"]
	raw["hits"] = [hit]
	context_broker.resolve(raw)

## CL-3's City Viewer half (`CITY_MAP_LOOK_SCOPE.md` section 4.3): the information card, with its NOTE section, for the town
## or POI a City Viewer pin stands for, through the same `ContextBroker.resolve` as `_open_marker_card`. The viewer has no map
## overlay to pick from, so the request is built here from the engine's own row: `kind` is `settlement` (the pin's town) or
## `poi`, `id` the handle `select()` takes, and `anchor` is the pin's place in THIS viewport's space (the broker places the
## card there instead of at an overlay point). One hit, so the card's title and NOTE rows are for exactly that subject.
## Nothing is opened while the engine is generating or when the engine has no such row. Returns whether a card was
## requested. `asker` is the viewer window, so a pop-out is found (see below). **Selection is the caller's** (the viewer already called `select`); this writes nothing.
func open_viewer_marker_card(kind: String, id: int, anchor: Vector2, source: String = "click", asker: Node = null) -> bool:
	if context_broker == null or bridge == null or bridge.generating or id < 0:
		return false
	var row: Dictionary = {}
	if kind == "settlement":
		var rows: Array = bridge.settlements()
		if id < rows.size():
			row = rows[id]
	elif kind == "poi":
		row = bridge.poi_get(id)
	else:
		return false
	if row.is_empty():
		return false
	var hit := {"kind": kind, "id": id, "dist": 0.0}
	var nm = row.get("name", row.get("kind_label", ""))
	if nm != null and String(nm) != "":
		hit["label"] = String(nm)
	var raw := {"gx": float(row.get("x", 0.0)), "gy": float(row.get("y", 0.0)), "screen_pos": Vector2.ZERO,
		"anchor": anchor, "hits": [hit], "all_hits": [hit], "source": source}
	## A viewer popped out to its own OS window (`asker` is, or sits in, a visible native pop-out): the card opens
	## inside THAT window, and `anchor` is then the pin's place in the window's own coordinates (the caller's job).
	var ph := PopoutHost.dialog_host(self, asker) if asker != null else self
	if ph != self:
		raw["host_window"] = ph
	context_broker.resolve(raw)
	return true

## Ruling FD (PP-3/PP-5): the information card, with its Note section, for user pin `idx`, anchored at the pin's tip, through
## the one broker (`open_viewer_marker_card` is the shared opener: it needs no map pick, so it also serves a pin that was just
## dropped under another armed tool). Returns whether a card was requested.
func open_poi_card(idx: int) -> bool:
	if viewport == null or viewport.overlay == null:
		return false
	var ov = viewport.overlay
	var tip: Vector2 = ov.poi_tip(idx)
	return open_viewer_marker_card("poi", idx, ov.get_global_transform_with_canvas() * tip)

## Ruling FD (PP-6): the phone tool strip's recents pick a pin kind through the CARTO workspace (one path with the palette's tiles).
func pin_pick_kind(kind: String) -> void:
	for ws in _workspaces:
		if ws.has_method("pin_pick_kind"):
			ws.pin_pick_kind(kind)
			return

## Ruling FP: the asset library's pins changed (added, edited, removed, imported, cleared): the CARTO workspace re-reads them into
## the pin palette. Ruling FR: the library store is brought in step first (a change the user just made is on disk within the
## call, bounded by `LIBRARY_STORE_BUDGET_MS`, the rest on the following ticks).
func notify_pins_changed() -> void:
	_library_store_tick()
	for ws in _workspaces:
		if ws.has_method("reload_pin_catalog"):
			ws.reload_pin_catalog()
			return

## Ruling FR: where the asset library is kept per device (`user://` is the app-private directory on Android), and the Ruling FP
## file it replaces. The store is `index.json` plus one `img/<key>.png` per picture (`asset_store.rs`).
const LIBRARY_STORE_DIR := "user://asset_library"
const LEGACY_PIN_STORE_PATH := "user://custom_pins.zip"
## How long one tick may spend encoding and writing pictures, so importing a few hundred cannot freeze the UI; the index is
## written once every picture it names is on disk. The flush at exit has no bound.
const LIBRARY_STORE_BUDGET_MS := 40
const LIBRARY_STORE_PERIOD := 1.5
## What the last `_open_library_store` found (`as_store_open`'s dictionary), for the library window and the probes.
var library_store_report: Dictionary = {}
var _library_store_open := false
var _library_store_timer: Timer = null
## The last write error warned about, so a persistent failure (a full disk) warns once rather than every tick.
var _library_store_last_error := ""

## Reads the per-device library into the engine at start (replacing Ruling FP's pin file, which a first start migrates in), and
## starts the timer that keeps it in step. A damaged entry is skipped with a warning and never repaired; a store that cannot be
## opened at all leaves the library session-only with a warning, never an error dialog.
func _open_library_store() -> void:
	var r: Dictionary = bridge.as_store_open(ProjectSettings.globalize_path(LIBRARY_STORE_DIR),
		ProjectSettings.globalize_path(LEGACY_PIN_STORE_PATH) if FileAccess.file_exists(LEGACY_PIN_STORE_PATH) else "")
	library_store_report = r
	if not bool(r.get("ok", false)):
		push_warning("Cartalith: the asset library store could not be opened (%s); the library is kept for this session only." % String(r.get("error", "unknown")))
		return
	for line in (r.get("skipped", PackedStringArray()) as PackedStringArray):
		push_warning("Cartalith: asset library: " + line)
	if int(r.get("migrated_pins", 0)) > 0:
		print("Cartalith: migrated %d custom pin(s) from %s into the asset library store" % [int(r["migrated_pins"]), LEGACY_PIN_STORE_PATH])
	_library_store_open = true
	_library_store_timer = Timer.new()
	_library_store_timer.name = "LibraryStoreTimer"
	_library_store_timer.wait_time = LIBRARY_STORE_PERIOD
	_library_store_timer.one_shot = false
	_library_store_timer.timeout.connect(_library_store_tick)
	add_child(_library_store_timer)
	_library_store_timer.start()

## One incremental sync of the store (`as_store_sync` with a time budget). Cheap when nothing changed. Skipped while the engine
## is generating (the worker holds it); the next tick catches up.
func _library_store_tick() -> void:
	if not _library_store_open or bridge.generating:
		return
	_library_store_report_result(bridge.as_store_sync(LIBRARY_STORE_BUDGET_MS))

## The unbounded flush: at exit, and when the app is paused or loses focus (Android may kill a backgrounded app without a
## further notice).
func flush_library_store() -> void:
	if not _library_store_open or bridge.generating:
		return
	_library_store_report_result(bridge.as_store_sync(0))

## Handles the asset library store's write result: on success clears the last error and, when more pictures are pending,
## comes back in 0.25 s rather than after the full period. On failure it warns once per distinct error (not every
## attempt); the library stays in memory and the next attempt is automatic.
func _library_store_report_result(r: Dictionary) -> void:
	if bool(r.get("ok", false)):
		_library_store_last_error = ""
		if bool(r.get("pending", false)) and _library_store_timer != null:
			## More pictures to write: come back soon rather than after the full period.
			_library_store_timer.start(0.25)
		elif _library_store_timer != null and not is_equal_approx(_library_store_timer.wait_time, LIBRARY_STORE_PERIOD):
			_library_store_timer.start(LIBRARY_STORE_PERIOD)
		return
	var e := String(r.get("error", ""))
	if bool(r.get("busy", false)) or e == _library_store_last_error:
		return
	_library_store_last_error = e
	push_warning("Cartalith: the asset library could not be saved to this device (%s); it is kept in memory and the next attempt is automatic." % e)

## The armed pin name the CARTO workspace holds, or `""` (nothing armed, or a free-text label).
func pin_armed_kind() -> String:
	for ws in _workspaces:
		if ws.has_method("pin_armed_kind"):
			return String(ws.pin_armed_kind())
	return ""

## Ruling FD (PP-4): the card's Change kind. Hands user pin `idx` to the CARTO workspace, which arms the Pins tool with the
## palette in change mode (the next pick replaces the pin's kind).
func begin_pin_change(idx: int) -> void:
	for ws in _workspaces:
		if ws.has_method("begin_pin_change"):
			ws.begin_pin_change(idx)
			return

## Ruling FD item 3: Change kind for GENERATED landmark `li` (an index into `bridge.landmarks()`): the same palette in change mode
## as a user pin's, whose pick is `landmark_set_kind_override`. Display only.
func begin_landmark_kind_change(li: int) -> void:
	for ws in _workspaces:
		if ws.has_method("begin_landmark_change"):
			ws.begin_landmark_change(li)
			return

## The source the overlay's pins read their orange/white state from (`MapOverlay.set_pin_note_source`): `{"linked": {"kind:id":
## true, ...}, "landmark_ids": [the vault entity id of each landmark, in `bridge.landmarks()` order]}`, or `{}` while the
## engine is generating (the overlay then asks again; an empty answer is never cached as "no notes"). `linked` is every
## link's `kind:entity_id` in the vault store; `landmark_ids` is `landmark_names()`'s `id` column, one engine call for all
## landmarks (not one `vault_landmark_entity_id` per pin, which scans every landmark and recomputes every name).
func pin_note_state() -> Dictionary:
	if bridge == null or bridge.generating:
		return {}
	var linked := {}
	for l in bridge.vault_all_links():
		var ld := l as Dictionary
		linked["%s:%d" % [String(ld.get("entity_kind", "")), int(ld.get("entity_id", 0))]] = true
	var ids: Array = []
	for n in bridge.landmark_names():
		ids.append(int((n as Dictionary).get("id", 0)))
	return {"linked": linked, "landmark_ids": ids}

## Selects the nearest label or icon of request `raw` (`map_overlay.gd::request_at`'s shape), but only when the same
## gesture selected nothing else: a settlement or landmark under the pointer already won the selection through the
## overlay's own signals, and an icon the overlay already selected is left as it is. A request with no label or icon
## hit leaves the selection exactly as the gesture's own signals set it (bare ground has already cleared it). The hit
## `id` is the engine's index (`ContextBroker.engine_picks`), the handle `select()` takes.
func _select_pick(raw: Dictionary) -> void:
	if not selection.is_empty():
		return
	for h in raw.get("hits", []):
		var k := String((h as Dictionary).get("kind", ""))
		if k == "label" or k == "icon" or k == "poi":
			select(k, int((h as Dictionary)["id"]))
			return
		if k == "settlement" or k == "landmark":
			return  ## a nearer settlement or landmark: not this function's to override.

## `_civCtxShow`'s right click, since CM-1 (`MAP_CONTEXT_SCOPE.md` §3). Unlike
## the three tool primitives above it is NOT dispatched by armed tool -- the
## reference's own menu opens regardless of which civ tool is armed -- so it
## goes to `context_broker`, which asks every workspace and `GlobalTools` for
## rows (`context_actions`) and presents the merge. It replaced a broadcast of
## `map_right_clicked` to each workspace's `on_map_right_clicked`, which only
## `civilization_workspace.gd` ever implemented.
const ContextBroker := preload("res://shell/context_broker.gd")
## The right-click context broker (`context_broker.gd`); merges context actions and presents them (see the block above).
var context_broker: ContextBroker

## Ruling BR: shows the armed paint layer's as-generated raster at a slider
## opacity. `paint_original.gd` has the whole story; it is a viewing aid only.
const PaintOriginal := preload("res://shell/paint_original.gd")
const RegenerateCards := preload("res://shell/regenerate_cards.gd")  ## FX-08b: the words and cards around a regenerate.
## The as-generated raster viewing aid of Ruling BR (see the block above).
var paint_original: PaintOriginal

## `DccShell.set_tool_options()` with one addition: when the Paint bar is the
## row being built, the "Original" slider (Ruling BR) is appended INSIDE the
## build, so the base class's phone/tablet fit pass sizes it with its siblings.
## Every other tool row passes through untouched, and `super` does the rebuild,
## so this must never replace it. `paint_original` is null before `_ready()`
## has reached its setup; the guard keeps an early call a plain pass-through.
func set_tool_options(build: Callable) -> void:
	if paint_original == null:
		super.set_tool_options(build)
		return
	super.set_tool_options(func(row: HBoxContainer):
		build.call(row)
		paint_original.decorate(row, build))
	## The Paint bar is rebuilt on a layer switch and on every commit; keep the
	## on-map layer in step with whatever the bar now offers.
	paint_original.sync()

## A left press on a part of the open sticky cartwheel that overhangs a dock panel. The ring draws on top of
## the panels but ignores the mouse, so without this the panel under it took the press (CQ-4's "found, not
## fixed", `CUSTOM_QUICK_BAR_SCOPE.md` s.14). `_input` runs before the GUI routes the event; only a press the
## ring says is on one of its parts is taken, so a tap beside the ring still reaches what is under it.
func _input(event: InputEvent) -> void:
	## `super` first (2026-12-06): this override, added 2026-11-17, silently replaced `DccShell._input`, which closes a
	## floating dock on a map press (Ruling DU Q8) and dismisses the first-run coach tips on any tap
	## (`_coachtip_probe.gd` L1 "and it dismissed the tip" was red on main from that day). Never drop the call.
	super._input(event)
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		if context_broker != null and context_broker.ring_click_over_part(event.position):
			get_viewport().set_input_as_handled()


## §4.5.6: "Escape commits an in-progress multi-click tool... and otherwise
## disarms back to Inspect." A key, not a mouse button, so it belongs on
## `_unhandled_key_input` regardless of which control has focus.
##
## Delete joins it for the same reason (`PARITY_AUDIT.md` §5 item 4,
## reference block 2's own keydown at line 26096: Delete removes the
## selected place). Broadcast rather than dispatched, like the right click
## above -- and deliberately *after* the `LineEdit`/`TextEdit` guard below,
## because `_unhandled_key_input` still fires for a focused text field on
## some platforms and deleting a settlement while the user is editing its
## name would be the worst possible surprise.
##
## **⇧J is the odd one out and says so at its own branch.** It is not a
## tool-context key; it is a menu accelerator that lost its menu row when the
## Journey planner moved to the CIVIL rail on 2026-09-05, and this is where it
## landed so the shortcut did not die with the row.
##
## **Q and Shift+F10 left this function (PC_SHELL_PROPOSAL.md §3.9, finding
## M8).** They are the accelerators of two menu rows now, Edit ▸ Cartwheel at
## the pointer and Edit ▸ Context card (`menus.gd::_build_map_surface_rows()`),
## so they are rebindable (`_bind_accelerator`) and listed by Help ▸ Keyboard
## reference, which reads the live menus. Two halves stay here because no menu
## accelerator can carry them: the cartwheel's key-UP (a hold-aim-release
## gesture; a menu accelerator fires on the press only), which follows the
## row's binding through `menus.cartwheel_keycode()`, and the Menu key, the
## card's second key (a `PopupMenu` item holds one accelerator, the Ctrl+Y
## precedent below), listed in `shortcuts_dialog.gd::UNLISTED`. Each row's
## handler keeps this function's text-field guard (`menus._typed_into_field()`).
func _unhandled_key_input(event: InputEvent) -> void:
	## CM-3's Q: key-up matters as much as key-down (§6: "Q hold (key down ->
	## aim -> key up) / Q tap"), so this one branch has to run before the
	## function-wide `event.pressed` guard below rejects every key-up outright.
	## Not gated on the ring already being open -- a key-up with no matching
	## ring is a no-op in `context_broker.gd::ring_key_release()` regardless.
	## The PRESS is Edit ▸ Cartwheel at the pointer's accelerator since PC-9;
	## the key is that row's binding (Q until rebound), read on every key-up so
	## a rebind made in Preferences ▸ Keyboard shortcuts… applies at once.
	if event is InputEventKey and not event.pressed \
			and event.keycode == menus.cartwheel_keycode():
		if context_broker != null and context_broker.ring_key_release():
			get_viewport().set_input_as_handled()
		return
	if not (event is InputEventKey and event.pressed):
		return
	if event.keycode == KEY_ESCAPE:
		## An open ring closes on Esc rather than falling through to the
		## default disarm-to-Inspect (§9.4's "an open surface never commits or
		## discards... Esc and tap-outside close the surface only" -- the same
		## rule the card already follows).
		if context_broker != null and context_broker.ring_is_open():
			context_broker.ring_close()
			get_viewport().set_input_as_handled()
			return
		## PC-9 (`PC_SHELL_PROPOSAL.md` §3.9): "With nothing open, it deselects". Everything that has a use
		## for Escape has already had it by the time this runs (a popup, an exclusive window, the ring above, a
		## draft or armed tool's escape handler, a tool to put down), so the key reaches the selection only when
		## Inspect was already armed with no handler of its own, and never from a text field, whose Escape is not
		## ours to spend. The phone's back gesture runs `_escape_action(true)` directly and does not deselect.
		var idle := armed_tool == "inspect" and not _escape_handlers.has("inspect")
		var focus := get_viewport().gui_get_focus_owner()
		var typing: bool = focus is LineEdit or focus is TextEdit or focus is SpinBox
		_escape_action()
		if idle and not typing:
			clear_selection()
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_BACKSPACE:
		## Same text-field guard Delete needs below, and for the same reason:
		## Backspace inside a `LineEdit` means "delete a character", never
		## "drop the last measured point".
		var typing := get_viewport().gui_get_focus_owner()
		if typing is LineEdit or typing is TextEdit or typing is SpinBox:
			return
		if _backspace_handlers.has(armed_tool):
			_backspace_handlers[armed_tool].call()
			get_viewport().set_input_as_handled()
	elif event.keycode == KEY_Y and event.ctrl_pressed and not (event.shift_pressed \
			or event.alt_pressed or event.meta_pressed):
		## Ctrl+Y: the Windows-convention SECOND Redo key. A `PopupMenu` item holds
		## exactly one accelerator (`Edit ▸ Redo` keeps Ctrl+Shift+Z, which is also
		## the macOS Cmd+Shift+Z via Godot's Ctrl/Cmd mapping), so the alias lives
		## here, next to the other keys that are not menu accelerators, and runs
		## the same `redo_last()` the menu row and the `↷` square run. `KEY_Y` was
		## unbound everywhere else (grepped across `shell/` 2026-10-10). A focused
		## text field keeps its own Ctrl+Y (it consumes the key before this runs;
		## the guard covers platforms where it still arrives).
		var typing_y := get_viewport().gui_get_focus_owner()
		if typing_y is LineEdit or typing_y is TextEdit or typing_y is SpinBox:
			return
		redo_last()
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_DELETE:
		var focused := get_viewport().gui_get_focus_owner()
		if focused is LineEdit or focused is TextEdit or focused is SpinBox:
			return
		if delete_selection():
			get_viewport().set_input_as_handled()
			return
	elif event.keycode == KEY_MENU:
		## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §4.2, §6): "The Menu key /
		## Shift+F10 opens the card for the current selection, anchored at the
		## selection, or at the cursor when nothing is selected." This build has
		## no persistent object *selection* separate from the pointer (settlement
		## click selects for the dock, not for the card), so "the cursor" is the
		## only anchor a keyboard press can offer -- `open_context_card()`
		## falls back to the map's own centre when the cursor is off the plate.
		## **Shift+F10 is Edit ▸ Context card's accelerator since PC-9** (rebindable,
		## `menus.gd::_build_map_surface_rows()`); the Menu key stays here as its
		## fixed second key, because a `PopupMenu` item holds one accelerator (the
		## Ctrl+Y branch above is the same case), and `shortcuts_dialog.gd::
		## UNLISTED` lists it. `KEY_MENU` is matched nowhere else in the project.
		var typing := get_viewport().gui_get_focus_owner()
		if typing is LineEdit or typing is TextEdit or typing is SpinBox:
			return
		open_context_card()
		get_viewport().set_input_as_handled()
	elif event.keycode == KEY_J and event.shift_pressed and DccTheme.is_phone() \
			and not (event.ctrl_pressed or event.alt_pressed or event.meta_pressed):
		## **⇧J on the PHONE only.** Story ▸ Journey planner carries Shift+J as its accelerator
		## since IA's leftover (D-5, Ruling IK): rebindable and listed by the live-menu walk, so
		## the forms with a real menu bar must not also answer the old key here (a rebind would
		## leave both alive). The phone's menu bar is a hidden model node where no accelerator
		## fires, so a phone with a hardware keyboard keeps its key through this branch.
		##
		## The text-field guard is Delete's and Backspace's, for the same reason:
		## `_unhandled_key_input` still fires for a focused `LineEdit` on some
		## platforms, and ⇧J while naming a settlement means the letter J.
		var typing := get_viewport().gui_get_focus_owner()
		if typing is LineEdit or typing is TextEdit or typing is SpinBox:
			return
		open_journey_planner()
		get_viewport().set_input_as_handled()


## Delete whatever is selected, in whichever workspace owns a selection.
##
## Extracted from the `KEY_DELETE` branch above so `Edit ▸ Delete` can reach
## the same path. It was reachable only from the keyboard until 2026-08-30,
## while the menu row beside it said deletion was impossible -- see
## `menus.gd`'s Edit block for what that row used to claim.
##
## Returns whether anything was actually deleted, so a caller can tell "there
## was nothing selected" from "it happened".
func delete_selection() -> bool:
	for ws in _workspaces:
		if ws.has_method("on_delete_key"):
			if ws.on_delete_key():
				return true
	return false

## Seed a fresh world's lighting from `DccSettings.lighting_defaults()`.
##
## Every key is a real `render.rs` tunable (`sun_az_deg`, `sun_alt_deg`,
## `relief_ambient`, `relief_lights`), so this is one `set_appearance()` call
## and no new rendering -- which is what the menu row's own reason said was the
## only thing missing.
##
## `set_appearance` returns how many keys it accepted; an older cdylib that
## does not publish one of the four simply takes fewer, which is the same
## degrade `render_workspace.gd` already relies on. Silent by design: this runs
## on every Generate and a status line saying "lighting applied" every time
## would be noise, not information.
func _apply_lighting_defaults() -> void:
	if not bridge.has_method("set_appearance"):
		return
	bridge.set_appearance(DccSettings.lighting_defaults())

# ── PC-1: the one selection (`PC_SHELL_PROPOSAL.md` §2 rule 1, §3.1, §5) ─────────────────────────

## How many earlier selections Edit ▸ Previous selection (Alt+←) can walk back through. A labelled
## judgement (PC-1, 2026-11-07): the proposal sets no depth, a browser keeps far more, and 64 steps is
## more than a session of clicking around a map revisits while staying a few hundred bytes.
const SELECTION_HISTORY_MAX := 64

## PC-1. The one selection: `{"kind": String, "id": int}`, kind one of "settlement", "landmark",
## "faction", "culture", "conflict", "note", "label", "icon", "poi" (the last three Edit-from-context: the id is the index in the
## engine's label or icon store, dropped by `EngineBridge.annotations_removed`); `{}` when nothing is selected (never a plausible default
## such as settlement 0: `MISTAKES.md`, "Return, marshal or default a value that can be absent").
## Written only by `select()` (and through it by `select_back()`, `select_forward()` and
## `clear_selection()`). Every surface reads it or is told by `_apply_selection()`; none keeps a copy
## (§2). For a settlement, `id` is its index in `bridge.settlements()`, the handle every shipped
## surface already uses (the right dock, CIVIL's `_selected_index`, the Place editor).
## `menus.gd::_story_selection()` reads it through `get("selection")` and copies it.
var selection: Dictionary = {}

## PC-1. Emitted after `selection` changes and after the surfaces were told, never before
## (`MISTAKES.md`, "Emit a change signal"), with a copy of the new value. Named `current`, so it cannot
## read as shadowing the property.
signal selection_changed(current: Dictionary)

## PC-1. The selections before this one, oldest first (`select_back()` pops the end), and the ones
## `select_back()` stepped away from (`select_forward()` pops the end). Each entry is a `selection`
## value, `{}` included: Deselect is a step, so Alt+← brings back what it cleared (§3.1). Both are
## dropped when the world is replaced (`_reset_selection()`), because a settlement index names a
## different town in the next world.
var _selection_back: Array = []
var _selection_forward: Array = []

## PC-1. The one path every producer calls (§3.1 "Producers"): a map click (`_wire_selection()`), a
## Find hit (`dcc_shell.gd::_select_search_hit()`), the CIVIL dock's settlement, landmark-religion,
## garrison and context-card rows, the trade-flow rows, the faction roster's settlement rows. `kind`
## "" or a negative `id` selects nothing.
##
## Records the previous selection in the history unless `opts.get("history", true)` is false (back and
## forward pass false) or the selection did not change, drops the forward history when it records, sets
## `selection`, tells the surfaces (`_apply_selection()`), then emits. Re-selecting the same subject
## re-applies it (a repeated pick refreshes the dock) without a history step.
##
## A settlement index the live list does not hold selects nothing rather than a neighbour: the same
## rule `right_dock.gd::refresh_settlement()` applies to a stale pin.
func select(kind: String, id: int, opts: Dictionary = {}) -> void:
	var next: Dictionary = {}
	if kind != "" and id >= 0:
		next = {"kind": kind, "id": id}
	if String(next.get("kind", "")) == "settlement" and id >= bridge.settlements().size():
		next = {}
	## A culture's id is its index in `bridge.get_cultures()`; one the list does not hold selects nothing.
	if String(next.get("kind", "")) == "culture" and id >= bridge.get_cultures().size():
		next = {}
	## Edit-from-context: a label's or icon's id is its index in the engine's store (`label_get` / `icon_get`); an
	## index the store does not hold (deleted, or the engine busy) selects nothing, never a neighbour.
	if String(next.get("kind", "")) == "label" and bridge.label_get(id).is_empty():
		next = {}
	if String(next.get("kind", "")) == "icon" and bridge.icon_get(id).is_empty():
		next = {}
	## Ruling EW item 4 (CL-11): a user-placed point of interest's id is its index in `poi_list()`; one the store does not
	## hold selects nothing, never a neighbour.
	if String(next.get("kind", "")) == "poi" and bridge.poi_get(id).is_empty():
		next = {}
	if bool(opts.get("history", true)) and next != selection:
		_selection_back.append(selection.duplicate())
		while _selection_back.size() > SELECTION_HISTORY_MAX:
			_selection_back.pop_front()
		_selection_forward.clear()
	selection = next
	_apply_selection()
	selection_changed.emit(selection.duplicate())

## PC-4 follow-up. The selection id of culture `key` (a faction's `culture` field, "common", "imperial",
## ...): its index in `bridge.get_cultures()`, the handle `select("culture", id)` takes. -1 when the key
## is empty or the engine's list has no such row, never a guess: an unowned settlement has no culture and
## gets no culture link (`MISTAKES.md`, "no value as a plausible value").
func culture_index(key: String) -> int:
	if key == "":
		return -1
	var cs: Array = bridge.get_cultures()
	for i in cs.size():
		if String((cs[i] as Dictionary).get("key", "")) == key:
			return i
	return -1

## PC-1. Tells the surfaces that show a settlement which one is selected: every entry of `_workspaces`
## with `on_settlement_selected` (CIVIL's `_selected_index`, which Delete and the Place editor act on,
## and the right dock), the same fan-out a map click used before PC-1, so the dock and CIVIL can no
## longer disagree (finding S1).
##
## **PC-4: the right dock is the Context panel and is told the whole selection**
## (`RightDock.on_selection()`), so a faction, conflict or landmark selection is shown by its Inspect
## builder, and a pinned panel keeps its subject (§3.3). The other surfaces still read settlements
## only: a selection of another kind empties them, which is true, since no settlement is selected.
## A culture selection is shown by Inspect's culture page (`RightDock.show_culture()`); a note selection has no producer and no Inspect builder yet, and the panel shows Sample.
## **A label and an icon are selection kinds** (Edit-from-context, Ruling EQ item 2): the panel shows their Inspect page
## and the Note tab shows their bound note (`RightDock.show_subject()`, `ContextNote.BINDABLE`). An icon pick that arrives
## together with a settlement or landmark keeps that selection and the dock's direct icon view (`_wire_selection()`).
func _apply_selection() -> void:
	var data: Variant = null
	var idx := -1
	if String(selection.get("kind", "")) == "settlement":
		idx = int(selection["id"])
		data = bridge.settlements()[idx]
	for ws in _workspaces:
		if ws == right_dock_ctrl:
			continue
		if ws.has_method("on_settlement_selected"):
			ws.on_settlement_selected(data, idx)
	if right_dock_ctrl != null:
		right_dock_ctrl.on_selection(selection.duplicate())

## Drops every Alt+Left / Alt+Right entry whose kind is `kind` (`"label"` or `"icon"`): their ids are indices into a
## store whose later rows just shifted, so stepping back to one would select a neighbour (`MISTAKES.md`, "no value as a
## plausible value"). Other kinds keep their entries; a `{}` (a Deselect step) stays.
func _forget_selection_kind(kind: String) -> void:
	var keep := func(e: Dictionary) -> bool: return String(e.get("kind", "")) != kind
	_selection_back = _selection_back.filter(keep)
	_selection_forward = _selection_forward.filter(keep)

## PC-1. Edit ▸ Previous selection (Alt+←): makes the selection before this one current again, like a
## browser's Back, through `select(…, {"history": false})`. Returns false, and changes nothing, when
## there is no earlier selection; the menu then says so in the status line. Never reached from a key
## typed into a text field (Ruling DX, PQ12: `menus.gd::_on_edit_selection()` drops that press).
func select_back() -> bool:
	if _selection_back.is_empty():
		return false
	var prev: Dictionary = _selection_back.pop_back()
	_selection_forward.append(selection.duplicate())
	select(String(prev.get("kind", "")), int(prev.get("id", -1)), {"history": false})
	return true

## PC-1. Edit ▸ Next selection (Alt+→): the reverse of `select_back()`. Returns false, and changes
## nothing, when there is nothing to go forward to.
func select_forward() -> bool:
	if _selection_forward.is_empty():
		return false
	var nxt: Dictionary = _selection_forward.pop_back()
	_selection_back.append(selection.duplicate())
	select(String(nxt.get("kind", "")), int(nxt.get("id", -1)), {"history": false})
	return true

## PC-7 leftover. Edit ▸ Previous context window (Ctrl+[): Back along the trail of context windows the
## selection opened (`context_nav.gd`), the same step the window's own BACK button takes. Alt+←/→ are the
## map's selection history, so the trail has its own keys. Returns false, changing nothing, when there is
## no earlier window.
func context_window_back() -> bool:
	if context_nav == null or not context_nav.can_back():
		return false
	context_nav.back()
	return true

## Edit ▸ Next context window (Ctrl+]): the reverse of `context_window_back()`.
func context_window_forward() -> bool:
	if context_nav == null or not context_nav.can_forward():
		return false
	context_nav.forward()
	return true

## PC-1. The faction Records ▸ Factions… and Story ▸ Faction history… open on (finding W6): the
## selected faction; for a selected settlement, the faction the engine's settlement list gives it now,
## which is the holder in the year the civilisation layer was last moved to (`civ_goto_year`; PC-2
## makes that one year the strip's); -1 when nothing is selected or the selection has no faction. -1 is
## `open_faction_roster()`'s own documented "none" (it then opens on the last faction viewed), never a
## guess. Never read from a stale copy (the right dock's `_faction_id`, CIVIL's `_selected_index`).
func current_faction() -> int:
	match String(selection.get("kind", "")):
		"faction":
			return int(selection["id"])
		"settlement":
			var all: Array = bridge.settlements()
			var i := int(selection["id"])
			if i >= 0 and i < all.size() and (all[i] as Dictionary).has("faction"):
				return int((all[i] as Dictionary)["faction"])
	return -1

# ── PC-4: the Context panel (`PC_SHELL_PROPOSAL.md` §3.3, §3.8; the contract in
#    `drafts/pc-shell/90_pc_milestone_stubs.gd`) ───────────────────────────────────────────────

## PC-4. The Context panel's tabs that exist in this build, in order: Inspect (PC-4), Note (PC-5, the
## subject's linked note in the vault editor, §3.4) and Ask (PC-6, the assistant docked, §3.5). On
## the phone (Ruling DX PQ13, §3.11) all three are listed too, because their routes exist: the selection
## sheet, the vault at the note (`_phone_open_note()`) and the assistant's sheet (`open_context_tab()`). `menus.gd::_context_tab_ready()` asks it
## once per row at build time, so a row goes live on the next boot after its tab is built and never
## before.
func context_tabs() -> PackedStringArray:
	return PackedStringArray(["inspect", "note", "ask"])

## PC-4. Shows the Context panel on `tab` and returns true; returns false, and changes nothing, for a
## tab `context_tabs()` does not list. `""` keeps the tab shown. Shows the panel first when it is
## hidden (Window ▸ Context panel's check off) or collapsed (the dock's chevron). `section` scrolls
## Inspect to a part of its page (`RightDock.focus_section()`: "history" is a place's holders, a
## faction's wars, a conflict's years). On the phone, "inspect" and `""` show the selection sheet
## (`phone_show_right_sheet()`), the phone's form of the panel (Ruling DX PQ13), and "ask" the
## assistant's sheet (§3.11: "Ask opens the assistant's sheet").
##
## PC-6: "ask" shows the Ask tab with the cursor in its input (§3.5, "Ctrl+J opens Ask from anywhere
## and focuses the input"); the conversation is the session's and is never rebuilt by an open
## (`LlmAssistantWindow.present_in()`). "inspect" switches back to Inspect. `""` keeps the tab shown.
##
## PC-10 (Ruling DY, "tabs you arrange"): `tab` may also be a module's key (desktop and tablet). A tab
## the user removed from the strip is put back at its end first and the arrangement saved, so Ctrl+1,
## Ctrl+2 and Ctrl+3 reach Inspect, Note and Ask wherever they sit and re-add one that was removed
## (§3.3, "Keys"), and `+` adds a module by showing it.
func open_context_tab(tab: String, section: String = "") -> bool:
	if tab != "" and not context_tabs().has(tab):
		if is_phone() or ContextModulesScript.spec(tab).is_empty():
			return false
	if is_phone():
		if tab == "ask":
			## The sheet: `open()` takes its phone branch, never this function again.
			assistant_window.open()
		elif tab == "note":
			## PC-5, §3.11: on the phone the Note tab is the vault at the note (the vault window is the
			## phone's editor, one writer as ever). A subject with no binding opens the vault browser.
			_phone_open_note()
		else:
			phone_show_right_sheet()
		return true
	if _region_nodes.has(DccMenus.ID_WIN_RIGHT):
		(_region_nodes[DccMenus.ID_WIN_RIGHT] as CanvasItem).visible = true
	if is_dock_collapsed("right"):
		_toggle_dock(false)
	if tab != "" and not context_panel_modules().has(tab):
		set_context_module_shown(tab, true)
	if right_dock_ctrl != null and tab != "":
		right_dock_ctrl.show_tab(tab)
	if right_dock_ctrl != null and section != "":
		right_dock_ctrl.focus_section(section)
	return true

## PC-5. The phone's Note: the vault window scoped to the selected settlement or faction (its first linked note
## preselected, or its attach flow when it has none), else the vault browser. The same `open_vault` the
## Story menu's "Notes for this place" row made before the Note tab existed, so the phone loses nothing.
func _phone_open_note() -> void:
	var kind := String(selection.get("kind", ""))
	var id := int(selection.get("id", -1))
	if kind == "settlement":
		var all: Array = bridge.settlements()
		if id >= 0 and id < all.size():
			var s: Dictionary = all[id]
			if int(s.get("tid", 0)) != 0:
				open_vault("settlement", int(s["tid"]), String(s.get("name", "")))
				return
	elif kind == "faction" and id >= 0:
		open_vault("faction", id, String(right_dock_ctrl.subject_name(selection)) if right_dock_ctrl != null else "")
		return
	open_vault_browse()

## PC-4. Window ▸ Context panel ▸ Pin to the current subject: the panel holds what it shows while
## the selection moves, and its banner offers PIN TO IT and FOLLOW (§3.3). False, and nothing
## changes, when the panel shows no subject (the menu says so). The phone has no pin (§3.11: its
## sheet follows the selection), so it answers false there.
func pin_context_panel() -> bool:
	return right_dock_ctrl != null and bool(right_dock_ctrl.pin())

## PC-4. Window ▸ Context panel ▸ Follow the selection: releases a pin, so the panel shows the
## selection again and follows each new one. A no-op when it already follows.
func follow_selection() -> void:
	if right_dock_ctrl != null:
		right_dock_ctrl.follow()

## PC-10 (Ruling DY). The modules this build can show: `context_modules.gd::registry()`, one Dictionary
## per module (key, title, kinds, without_selection, builder, empty; the contract in
## `drafts/pc-shell/90_pc_milestone_stubs.gd`). Every module is listed only because its builder exists
## and both hosts call it (the panel's tab and its own window), so `menus.gd::_context_module_ready()`
## lights exactly the rows that work. Built once per session (`_context_modules`).
func context_module_registry() -> Array:
	if _context_modules == null:
		_context_modules = ContextModulesScript.new(self)
	return _context_modules.registry()

## PC-3 leftover. The strip's recorded years changed under an undo or redo: the CIVIL workspace repaints the
## territory and rebuilds the Timeline body, which tells the strip (the same two calls `tl_record_year` makes).
func civ_year_records_changed() -> void:
	var ws := _civ_workspace()
	if ws != null:
		ws.tl_records_changed()

## PC-4 leftover. The modules' builder object (made on first use), for the Inspect page's shared sections
## (`ContextModules.roads_section`), so Inspect and the Routes module list one set of roads.
func context_modules_obj():
	if _context_modules == null:
		_context_modules = ContextModulesScript.new(self)
	return _context_modules

## PC-10. The modules' builder object (`context_modules.gd`), made on first use.
var _context_modules = null
## PC-10. `context_modules.gd`, preloaded (no `class_name`, so it needs no `--headless --import` pass).
const ContextModulesScript := preload("res://shell/context_modules.gd")
## PC-10. A module tab's own window (`context_module_window.gd`, §3.6), preloaded for the same reason.
const ContextModuleWindowScript := preload("res://shell/context_module_window.gd")

## PC-10 (Ruling DY). The arrangement the panel starts with and Reset panel returns to: Inspect · Note ·
## Ask (§3.3). Filtered to the tabs this build has wherever it is read.
const CONTEXT_PANEL_DEFAULT := ["inspect", "note", "ask"]

## PC-10. The stored arrangement as `DccSettings.context_panel_read()` answered it this session, read
## once (`_context_arrangement()`): the keys exactly as stored, unknown ones included, or the defaults.
var _context_stored: PackedStringArray = PackedStringArray()
## PC-10. Whether `_context_stored` has been read yet.
var _context_stored_ready := false
## PC-10. The sentence the panel owes the user about a stored arrangement it could not use (a newer
## version, a malformed value, an unreadable settings file), with where the file was copied; "" when
## there is none or it was shown. Shown once, on the status line (`_context_panel_notice()`).
var _context_notice := ""

## PC-10. Reads the stored arrangement once. A first run, or a settings file from before PC-10, has no
## section and gets the defaults, silently: nothing was lost. A section this build cannot use gets the
## defaults too, and a notice naming the backup (`DccSettings.CONTEXT_PANEL_BACKUP_PATH`, or the
## unreadable file's copy): the stored text is left untouched until the user arranges the panel, so a
## newer build's arrangement survives a session in an older one. Never crashes on a bad value.
func _context_arrangement() -> PackedStringArray:
	if _context_stored_ready:
		return _context_stored
	_context_stored_ready = true
	var got: Dictionary = DccSettings.context_panel_read()
	var problem := String(got.get("problem", ""))
	if problem == "":
		_context_stored = got["tabs"] if bool(got.get("stored", false)) else PackedStringArray(CONTEXT_PANEL_DEFAULT)
		if not _context_stored.has("inspect"):
			## A stored list without Inspect is one this build would draw with no anchor (Inspect cannot
			## be removed, Ruling DY's judgement); it is shown as the defaults, said so, and kept on disk.
			problem = "malformed"
			got["backup"] = ""
	if problem != "":
		_context_stored = PackedStringArray(CONTEXT_PANEL_DEFAULT)
		var why: String = {
			"newer": "was saved by a newer version of Cartalith",
			"malformed": "could not be read",
			"unreadable": "is in a settings file that could not be read",
		}.get(problem, "could not be read")
		var where := String(got.get("backup", ""))
		_context_notice = "Your Context panel arrangement %s, so the panel shows Inspect · Note · Ask. %s" % [why,
			("Your settings file was copied to %s before anything changed; arranging the panel saves a new arrangement." % where)
			if where != "" else "It is left as it is in the settings file until you arrange the panel."]
		if problem == "unreadable" and DccSettings.load_problem != "":
			_context_notice = DccSettings.load_problem
	return _context_stored

## PC-10. The last notice `_context_panel_notice()` showed, "" when none was: what the status line said,
## kept because a later status message replaces the line (read by `_pc10modules_probe`).
var context_notice_shown := ""

## PC-10. Says `_context_notice` once, on the status line and in the log, then forgets it. Called when
## the panel is first drawn after boot (`_ready()`'s deferred call).
func _context_panel_notice() -> void:
	_context_arrangement()
	if _context_notice == "":
		return
	push_warning(_context_notice)
	set_status("hint", _context_notice, "warn")
	context_notice_shown = _context_notice
	_context_notice = ""

## PC-10. The keys this build can draw: `context_tabs()` (Inspect, Ask, Note once built) and the
## registry's modules.
func _context_known() -> PackedStringArray:
	var out := context_tabs()
	for e in context_module_registry():
		out.append(String(e["key"]))
	return out

## PC-4 (Ruling DY), PC-10. The panel's tabs in strip order: the user's stored arrangement
## (`[context_panel]` in `DccSettings`, never the world file), or Inspect · Note · Ask, filtered to the
## keys this build has. A module that does not fit the subject is still listed: the strip hides it, the
## arrangement keeps it (§3.3, "Fit"). On the phone, which has no strip (§3.11), the core tabs only.
func context_panel_modules() -> PackedStringArray:
	var out := PackedStringArray()
	var known := _context_known()
	var stored := PackedStringArray(CONTEXT_PANEL_DEFAULT) if is_phone() else _context_arrangement()
	for key in stored:
		if known.has(key):
			out.append(key)
	return out

## PC-10. Writes the arrangement: `visible` (the keys this build draws, in their new order) with every
## stored key this build does not know put back at its stored position, so a module from a newer build,
## (Note was one before PC-5 built it), survives an edit here where it was. Then redraws the strip and refreshes the menu ticks' source. False when
## `DccSettings` refused the list (it is checked before the write).
func _write_context_arrangement(visible: PackedStringArray) -> bool:
	var known := _context_known()
	var out := visible.duplicate()
	var stored := _context_arrangement()
	for i in stored.size():
		var key := stored[i]
		if not known.has(key) and not out.has(key):
			out.insert(mini(i, out.size()), key)
	if not DccSettings.set_context_panel_tabs(out):
		return false
	_context_stored = out
	if right_dock_ctrl != null:
		right_dock_ctrl._rebuild()
	return true

## PC-4 (Ruling DY), PC-10. Adds (at the end of the strip) or removes tab `key`, saves the arrangement
## and returns true. Called by Window ▸ Context panel ▸ MODULES' rows, the strip's `+` menu and a tab's
## Remove. Takes the core tabs and the modules alike. Returns false and changes nothing for a key this
## build does not have, for removing Inspect (the panel's anchor, a judgement in Ruling DY), and on the
## phone (no strip, §3.11). Adding a tab already there, or removing one that is not, is a no-op that
## answers true. Removing the tab on screen shows Inspect.
func set_context_module_shown(key: String, shown: bool) -> bool:
	if is_phone() or not _context_known().has(key):
		return false
	if key == "inspect" and not shown:
		return false
	var cur := context_panel_modules()
	if shown == cur.has(key):
		return true
	if shown:
		cur.append(key)
	else:
		cur.remove_at(cur.find(key))
	if not _write_context_arrangement(cur):
		return false
	if not shown and right_dock_ctrl != null and right_dock_ctrl._tab == key:
		right_dock_ctrl.show_tab("inspect")
	return true

## PC-10. Moves tab `key` to position `to` in the strip (clamped to the ends), saves and returns true;
## false for a key not in the arrangement. Dragging a tab, and its menu's Move left and Move right, call
## it. Moving a tab to where it already is answers true and writes nothing.
func move_context_tab(key: String, to: int) -> bool:
	var cur := context_panel_modules()
	var at := cur.find(key)
	if at < 0 or is_phone():
		return false
	to = clampi(to, 0, cur.size() - 1)
	if to == at:
		return true
	cur.remove_at(at)
	cur.insert(to, key)
	return _write_context_arrangement(cur)

## PC-10. A tab's menu ▸ Open in a window (desktop only, §3.11; never Inspect or Ask, which have their
## own window paths): module `key` in a §3.6 window (`context_module_window.gd`) that follows the
## selection until pinned. One window per module, raised if it is open. False on the tablet and the
## phone, and for a key that is not a module.
func open_context_tab_window(key: String) -> bool:
	if not CONTEXT_WINDOW.applies(self) or ContextModulesScript.spec(key).is_empty():
		return false
	var w: AcceptDialog = _module_windows.get(key)
	if w == null or not is_instance_valid(w):
		w = ContextModuleWindowScript.new()
		add_child(w)
		w.setup(self, key)
		_module_windows[key] = w
	w.open()
	return true

## W7. A roster edit (a rename, a colour, a currency, a removal): the Context panel's faction page re-reads. Deferred
## and coalesced to a frame, because the edit may have come from a control inside the panel itself (a module tab's
## detached roster host forwards `roster_changed`), and a rebuild frees the control that is calling.
func _on_roster_edited() -> void:
	if right_dock_ctrl == null or _roster_refresh_queued:
		return
	_roster_refresh_queued = true
	(func() -> void:
		_roster_refresh_queued = false
		if right_dock_ctrl != null:
			right_dock_ctrl.on_roster_changed()).call_deferred()

## W7. Whether `_on_roster_edited()` has a refresh queued.
var _roster_refresh_queued := false

## W7. The assistant wrote to note `rel` (`LlmAssistantWindow.note_saved`): the vault window and the Note tab re-read
## it, so an open copy does not keep showing, and later overwrite, the text from before. See
## `VaultWindow.note_written_elsewhere()`.
func _on_assistant_note_saved(rel: String) -> void:
	if vault_window != null and is_instance_valid(vault_window):
		vault_window.note_written_elsewhere(rel)

## PC-10. The open module windows by key (`open_context_tab_window()`).
var _module_windows: Dictionary = {}

## PC-10. An edit made through a module's controls (a detached window instance's `module_refresh`), a
## bookmark toggled, or a world change: redraws the panel when a module tab is on screen and every open
## module window. Deferred and coalesced to once a frame, because a builder's own control may be the
## caller and a rebuild frees it.
func refresh_context_modules() -> void:
	if _context_refresh_queued:
		return
	_context_refresh_queued = true
	_do_refresh_context_modules.call_deferred()

## PC-10. Whether `refresh_context_modules()` has a redraw queued.
var _context_refresh_queued := false

## PC-10. `refresh_context_modules()`'s deferred body.
func _do_refresh_context_modules() -> void:
	_context_refresh_queued = false
	if right_dock_ctrl != null and not (right_dock_ctrl.current_tab() in ["inspect", "note", "ask"]):
		right_dock_ctrl._rebuild()
	for k in _module_windows:
		var w = _module_windows[k]
		if is_instance_valid(w) and w.visible:
			w.rebuild()

## PC-4 (Ruling DY), PC-10. Window ▸ Context panel ▸ Reset panel: the arrangement back to Inspect ·
## Note · Ask (filtered to the tabs built), saved; the added modules leave the strip and nothing they
## showed is touched (a module is a view). Then the panel is shown on Inspect at the top of its page.
## The pin is not touched: a pin is a subject, not an arrangement. Desktop and tablet only, as its row is.
func reset_context_panel() -> void:
	if is_phone():
		return
	var d := PackedStringArray()
	for key in CONTEXT_PANEL_DEFAULT:
		if context_tabs().has(key):
			d.append(key)
	_write_context_arrangement(d)
	open_context_tab("inspect")
	if _right_dock_scroll != null:
		_reset_dock_scroll(_right_dock_scroll)
	set_status("hint", "Context panel reset: %s." % " · ".join(Array(d).map(func(k): return String(k).capitalize())), "text_dim")

# -- PC-10: bookmarks, saved in the world file (Ruling DY: "In the world file") ---------------------

## PC-10. The world-file slot the bookmarks are saved in (`cartalith_io::DOCUMENT_SLOTS`, caller-owned,
## registered 2026-11-08; `SAVEFILE_COMPAT.md`). Omitted when there is no bookmark, so an untouched
## project's archive is unchanged.
const BOOKMARKS_SLOT := "annotations/bookmarks.json"
## PC-10. The format version `bookmarks_document()` writes and `restore_bookmarks_document()` reads.
const BOOKMARKS_VERSION := 1
## PC-10. The most bookmarks one world keeps. A labelled judgement: a list a person scans in the
## Recent & bookmarks tab; a hand-edited file holding more is cut to it on read, with a note.
const BOOKMARKS_MAX := 200

## PC-10. This world's bookmarks, oldest first: `{"kind": String, "id": int, "name": String}`, `name`
## being the subject's name when it was bookmarked (shown if the subject is gone). Saved inside the
## world file (`BOOKMARKS_SLOT`); dropped with the world (a new world, an open of another project). A settlement that is
## not on the map at the moment has minus its `tid` for an id (`_bookmarks_to_ids`).
var context_bookmarks: Array = []

## PC-10. Whether `subject` (a `selection` value) is bookmarked.
func is_bookmarked(subject: Dictionary) -> bool:
	return _bookmark_index(subject) >= 0

## PC-10. The index of `subject` in `context_bookmarks`, or -1.
func _bookmark_index(subject: Dictionary) -> int:
	for i in context_bookmarks.size():
		var b: Dictionary = context_bookmarks[i]
		if String(b["kind"]) == String(subject.get("kind", "")) and int(b["id"]) == int(subject.get("id", -2)):
			return i
	return -1

## PC-10. Bookmarks `subject`, or removes its bookmark, and refreshes the modules. A change to the
## world, so the project is marked unsaved. A no-op for `{}` and once `BOOKMARKS_MAX` is reached (said).
func toggle_bookmark(subject: Dictionary) -> void:
	if subject.is_empty():
		return
	var i := _bookmark_index(subject)
	if i >= 0:
		context_bookmarks.remove_at(i)
	elif context_bookmarks.size() >= BOOKMARKS_MAX:
		set_status("hint", "This world holds %d bookmarks, the most it keeps. Remove one first." % BOOKMARKS_MAX, "warn")
		return
	else:
		context_bookmarks.append({"kind": String(subject["kind"]), "id": int(subject["id"]),
			"name": String(right_dock_ctrl.subject_name(subject)) if right_dock_ctrl != null else ""})
	bridge.mark_world_dirty()
	refresh_context_modules()
	## IA-5: the panel header's ☆ re-reads the state after any door (card row, Edit ▸ Bookmark the selection, module).
	if right_dock_ctrl != null:
		right_dock_ctrl.refresh_bookmark_star()

## PC-10. The `BOOKMARKS_SLOT` document, or "" when there is no bookmark (so no member is written).
func bookmarks_document() -> String:
	if context_bookmarks.is_empty():
		return ""
	return JSON.stringify({"version": BOOKMARKS_VERSION, "bookmarks": context_bookmarks}, "", true)

## PC-10. Replaces the bookmarks with those in `text` (the slot's content, "" when the project has
## none: then there are none, and the outgoing world's are dropped). Returns "" or one sentence for the
## open's notes when the slot could not be used (not JSON, a newer version) or held malformed entries,
## which are dropped, never repaired into a plausible bookmark.
func restore_bookmarks_document(text: String) -> String:
	context_bookmarks = []
	refresh_context_modules()
	if text == "":
		return ""
	var parsed = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		return "The bookmarks in this project could not be read"
	var v = (parsed as Dictionary).get("version")
	if typeof(v) != TYPE_FLOAT and typeof(v) != TYPE_INT or int(v) < 1:
		return "The bookmarks in this project could not be read"
	if int(v) > BOOKMARKS_VERSION:
		return "The bookmarks in this project were saved by a newer version of Cartalith"
	var dropped := 0
	for e in (parsed as Dictionary).get("bookmarks", []):
		if typeof(e) != TYPE_DICTIONARY or typeof((e as Dictionary).get("kind")) != TYPE_STRING \
				or not (typeof((e as Dictionary).get("id")) in [TYPE_FLOAT, TYPE_INT]) \
				or context_bookmarks.size() >= BOOKMARKS_MAX:
			dropped += 1
			continue
		var b := {"kind": String(e["kind"]), "id": int(e["id"]), "name": String((e as Dictionary).get("name", ""))}
		if _bookmark_index(b) < 0:
			context_bookmarks.append(b)
	return "" if dropped == 0 else "%d bookmark%s in this project could not be read" % [dropped, "" if dropped == 1 else "s"]

## PC-1. A generate or a load replaces the world, and a settlement index then names a different town
## (`tid` is re-issued too), so the selection and both histories are dropped, with no history step and
## no fan-out (the dock drops its own context on the same signals, `right_dock.gd::setup()`). Emits so a
## listener never keeps the old subject.
func _reset_selection() -> void:
	_selection_back.clear()
	_selection_forward.clear()
	if selection.is_empty():
		return
	selection = {}
	selection_changed.emit({})

## Clear every selection the shell holds -- `Edit > Deselect` (⌘D,
## `DCC_SHELL_SPEC.md` §2.2, "Select all / Deselect ... Scoped to the active
## layer").
##
## The row was disabled until 2026-08-30 with the reason *"no shared way to
## clear them: Escape disarms the active tool without touching what is
## selected"*. Both halves of that were true and only the second is now: this
## is the shared way, and Escape still deliberately does not call it -- Escape
## means "put the tool down", which is a different act from "keep the tool,
## forget what it was pointed at".
##
## Three owners, because there are exactly three selections in this shell and
## none of them knew about the others:
##
##   - **settlements** -- `_selected_index` on `CivilizationWorkspace`, reached
##     through `on_deselect()` the same way Delete reaches `on_delete_key()`
##   - **labels** -- `label_select(-1)`, which the engine has always accepted
##     as "select nothing"
##   - **icons** -- `icon_deselect()`, which it did NOT have until this change;
##     that asymmetry is what made the row's reason true in the first place
##
## "Scoped to the active layer" is honoured by the workspace guard rather than
## by a layer test: `on_deselect()` refuses unless its own domain is active,
## and labels and icons are both Cartography's, so a Deselect in World clears
## nothing. Returns whether anything was actually cleared.
##
## **PC-1 (`PC_SHELL_PROPOSAL.md` §3.1, finding S1): it clears the one selection first**, in every
## domain, through `select("", -1)`: the right dock, CIVIL's index and the assistant's context empty
## together, and Previous selection (Alt+←) brings it back. The label and icon selections below are
## still Cartography's own and keep their domain scope.
func clear_selection() -> bool:
	var any := false
	if not selection.is_empty():
		select("", -1)
		any = true
	for ws in _workspaces:
		if ws.has_method("on_deselect"):
			if ws.on_deselect():
				any = true
	if bridge.label_get_selected() >= 0:
		bridge.label_select(-1)
		any = true
	if bridge.icon_get_selected() >= 0:
		bridge.icon_deselect()
		any = true
	if any:
		## The two on-canvas handle sets belong to whatever was selected, so
		## they go with it -- a resize handle floating over nothing is the
		## same class of lie as a menu row that claims a capability.
		viewport.tool_overlay.set_handles([])
		viewport.refresh_annotations()
		set_status("hint", "selection cleared", "text_dim")
	return any

## Escape's body, named because Android's back gesture means the same thing at
## the point it runs out of surfaces to leave (`_back_exhausted()`), and a phone
## has no Escape key to press.
##
## `force_disarm` is the one place the two diverge, and it is load-bearing.
## `GlobalTools._measure_escape()` deliberately clears the chain and leaves
## Measure **armed** -- correct for a pointer user, whose next action is
## overwhelmingly another measurement. Back inheriting that would make the
## gesture a no-op forever: every press would clear an already-clear chain,
## `armed_tool` would never reach `inspect`, and the exit below would be
## unreachable with Measure armed. A back press must always leave a level, so
## it runs the handler's cleanup *and then* disarms.
## CM-2 residual, keyboard opener (`MAP_CONTEXT_SCOPE.md` §4.2, §6): the same
## request an RMB release builds (`map_overlay.gd::request_at`), at the
## cursor's own last-tracked position -- or at the overlay's centre when
## `request_at` says there is no world coordinate there (`{}`, the same "no
## world coordinate, no request" rule the right click has always had: off the
## plate interior, or the pointer has never entered the map this session).
## Routed through `context_broker.resolve()`, never a second card-opening
## path, the same discipline `context_broker.gd::_on_ring_hold_fired()` and
## `ring_touch_open()` already follow.
func _open_context_card_from_keyboard() -> void:
	if context_broker == null or viewport == null or viewport.overlay == null:
		return
	var overlay = viewport.overlay
	## 3D-5: in 3D the 2D overlay is hidden and sees no pointer, so the card opens where the 3D view's pointer is
	## (its centre when it never moved), by the same ray pick a right click makes.
	if viewport.is_3d():
		var v3 = viewport.view3d()
		var raw3: Dictionary = viewport.complete_context_3d(v3.context_request_at(v3.pointer_local(), "keyboard"))
		if raw3.is_empty():
			raw3 = viewport.complete_context_3d(v3.context_request_at(v3.size * 0.5, "keyboard"))
		if not raw3.is_empty():
			context_broker.resolve(raw3)
		return
	var req: Dictionary = overlay.request_at(overlay.last_mouse_pos(), "keyboard")
	if req.is_empty():
		req = overlay.request_at(overlay.size * 0.5, "keyboard")
	if not req.is_empty():
		context_broker.resolve(req)

## Edit ▸ Context card (Shift+F10 until rebound) and the Menu key: opens the map's context card at the
## pointer's last position over the map, or at its centre (`_open_context_card_from_keyboard()`, which
## stays the body). A public name, so `menus.gd` calls a public method rather than reaching into a
## private one. It opens at the pointer until §3.1's S3 anchors it at the selection; that change
## belongs in the body, and `menus.gd::CONTEXT_CARD_TIP` must change with it.
func open_context_card() -> void:
	_open_context_card_from_keyboard()

## Edit ▸ Cartwheel at the pointer (Q until rebound): opens the cartwheel where the pointer last was
## over the map, through the same `context_broker.ring_key_press()` the `KEY_Q` press branch of
## `_unhandled_key_input` called until PC-9, and, like that branch, does nothing while one is open.
##
## From the row's key, the key-UP of the hold-aim-release gesture arrives in `_unhandled_key_input`.
## From a mouse click on the row no key-up comes, and none is needed: while the ring is open,
## `map_overlay.gd` gives the next left press to `context_broker.ring_click()`, which re-aims at the
## click and calls `radial_ring.gd::release()`, so clicking a slot picks it. Must not release here to
## imitate a tap: telling a click from a key would need `Input.is_key_pressed()`, which a probe that
## pushes events through `Viewport.push_input()` (`_ctxring_probe.gd`'s Q leg) never updates.
func open_cartwheel_at_pointer() -> void:
	if context_broker == null or viewport == null or viewport.overlay == null:
		return
	if context_broker.ring_is_open():
		return
	context_broker.ring_key_press(viewport.overlay.last_mouse_pos())

## Escape (and the phone's back once overlays are exhausted): first lets the armed
## tool's escape handler commit in-progress geometry; unless `force_disarm`, a
## registered handler consumes the key and nothing else happens. Otherwise it
## unpresses the palette cell and arms Inspect. Relights the palette via
## `_sync_tool_strip()` because `arm_tool()` skips its emit when already on Inspect.
func _escape_action(force_disarm := false) -> void:
	if _escape_handlers.has(armed_tool):
		_escape_handlers[armed_tool].call()
		if not force_disarm:
			return
	var btn: BaseButton = tool_group.get_pressed_button()
	if btn != null:
		btn.button_pressed = false
	arm_tool("inspect")
	## `arm_tool` is a no-op (no `tool_armed`) when Inspect was already armed,
	## and the line above has just unlit its palette cell -- so relight it here.
	_sync_tool_strip(armed_tool)

## **The app idles.** `ANDROID_BUILD_SCOPE.md`'s power-draw row: on a OnePlus 12
## the app redrew at an unbroken 60 fps with nothing on screen changing. Nothing
## in the shell was animating -- Godot's default main loop simply draws every
## iteration. Low-processor mode draws only when the RenderingServer reports a
## change (a canvas or viewport command, a `queue_redraw()`, a shader parameter
## write), and otherwise sleeps between iterations. `_idleredraw_probe.tscn`
## measures both sides; run it rather than trusting a figure quoted here.
##
## `_process` still runs while idle, so every change-gated poll in the shell
## (`tool_overlay.gd`'s zoom compare, the phone keyboard height, the generation
## stage) still sees its change and its `queue_redraw()` still gets drawn. The
## animated layer (`wind_fx_layer.gd`'s per-frame `queue_redraw()`) is a change every frame,
## so it keeps running at full rate -- the same probe asserts both.
##
## **Only when this app owns the window.** Probes host the app in a
## `SubViewport` set to `UPDATE_ALWAYS`, and that is NOT enough to keep frames
## coming under low-processor mode: forced on for a hosted app, the probe's
## `-- --hosted` check drew 0 frames in 290 iterations, so every probe awaiting
## `RenderingServer.frame_post_draw` or capturing `get_texture()` would stall
## or read a stale image. Gating on the parent keeps every probe exactly as it
## was and keeps `project.godot` untouched.
func _enable_idle_mode() -> void:
	if get_parent() == get_tree().root:
		OS.low_processor_usage_mode = true

## **Every dialog fits the app window it opens in.** Each window asks for a
## fixed size (World data 760x620, New world 620x780, Travel library 1180x780
## ...) and two dozen call sites `popup_centered()` it, so at Godot's default
## 1152x648 window nine of 17 dialogs swept ran past the edge -- their OK/Close row
## off screen, the owner's "buttons to exit menus fall outside" (2026-09-23).
## One hook here rather than a clamp at every call site: when any
## `AcceptDialog` becomes visible, shrink it (and its `min_size`) to the space
## under its title bar and re-centre it. A dialog that already fits is not
## touched. The phone presents windows its own way (`phone_present()`).
func _watch_dialog(n: Node) -> void:
	if (n is LineEdit or n is TextEdit) and DccTheme.is_touch() and not n.has_meta(_IME_WATCH_META):
		n.set_meta(_IME_WATCH_META, true)
		(n as Control).focus_entered.connect(_draw_through_ime)
		(n as Control).focus_exited.connect(_draw_through_ime)
	if n is AcceptDialog:
		## Guarded: a window re-added to the tree (the phone re-opens its settings window) fires `node_added` again
		## and the bound callable is already connected, which Godot logs as an error each time.
		var hook := _fit_dialog.bind(n)
		if not (n as Window).visibility_changed.is_connected(hook):
			(n as Window).visibility_changed.connect(hook)

## **A text field's focus keeps the frames coming for a moment** (Pad 3, 2026-12-13, build v.26.12.13-001;
## `docs/evidence/device-pad-2026-12-13/README.md` finding A, `docs/evidence/pad-lag-2026-12-13/README.md`). On the Pad
## the vault's note select, its new-note form, Create and the dock's Assistant chip showed their result about 3.0 s late,
## every time, and `OplusHecate ... didn't commit buffer within 3000ms` followed each; a tab switch, Open to edit and the
## Factions chip were not late. The one thing the slow four do and the fast three do not is move the keyboard focus
## into or out of a `LineEdit`/`TextEdit` (measured off-device by `tools/pad_lag_drive.gd`), and on Android each such
## move is a soft-keyboard request (`virtual_keyboard_show` / `_hide`), which the OS answers with a window relayout that
## waits for the app's surface to post a NEW frame. In low-processor mode (`_enable_idle_mode`) the shell draws only
## when something changed, and it had already drawn the change before the request reached the OS, so nothing came and
## the OS waited out its 3 s. This draws a frame each process tick for `IME_DRAW_S` after any such focus move, so the
## relayout gets its frame. It changes nothing drawn (an empty redraw of the app root) and never touches
## `OS.low_processor_usage_mode`, which other code saves and restores around its own work (`view3d_gate.gd`).
## Touch forms only (where a soft keyboard exists; the desktop form keeps its idle frames).
## What needs the Pad: that the 3 s is gone (the Pad-side loop, `device-pad-2026-12-13/tools/pm.sh`).
const IME_DRAW_S := 1.0   ## labelled judgement: the keyboard request crosses two threads and the system server (~100s of ms)
const _IME_WATCH_META := &"_cartalith_ime_watch"
var _ime_draw_until := 0

## Starts (or extends) the window in which `_ime_draw_tick` asks for a frame every process tick.
func _draw_through_ime() -> void:
	var was_idle := Time.get_ticks_msec() >= _ime_draw_until
	_ime_draw_until = Time.get_ticks_msec() + int(IME_DRAW_S * 1000.0)
	if was_idle and not get_tree().process_frame.is_connected(_ime_draw_tick):
		get_tree().process_frame.connect(_ime_draw_tick)

## One requested frame (an empty redraw of the app root marks the canvas changed, which is what low-processor mode
## draws on); disconnects itself when the window has passed.
func _ime_draw_tick() -> void:
	if Time.get_ticks_msec() >= _ime_draw_until:
		get_tree().process_frame.disconnect(_ime_draw_tick)
		return
	queue_redraw()

## `_watch_dialog()`'s visibility hook: clamps an over-large dialog to the app
## window and re-centres it. Skips hidden windows, the phone (it presents windows
## itself) and orphaned windows; leaves a dialog that already fits untouched.
func _fit_dialog(w: Window) -> void:
	if not w.visible or is_phone() or w.get_parent() == null:
		return
	## Ruling EA item 11 (found by `_popdlg_probe.gd`): a dialog that is its OWN native window (a popped-out
	## panel, or a dialog `PopoutHost.present()` made native) lives on a monitor, not inside this app window.
	## Clamping it to its parent's viewport shrank a 1500 px dialog to its asking pop-out's 880 px and
	## re-centred it in the PARENT'S coordinates ((0, 278) read back, as screen coordinates). Its screen
	## placement is `PopoutHost`'s (`resolve()` / `centred_in()`).
	if w.force_native and not w.is_embedded():
		return
	var vp := Vector2i(w.get_parent().get_viewport().get_visible_rect().size)
	var title := 0 if w.borderless else w.get_theme_constant("title_height")
	var avail := vp - Vector2i(0, title)
	if w.size.x <= avail.x and w.size.y <= avail.y:
		return
	var had := DccWidgets.user_size(w)
	w.min_size = w.min_size.min(avail)
	w.size = w.size.min(avail)
	DccWidgets.note_fit(w, had)
	w.position = Vector2i((vp.x - w.size.x) / 2, title + (avail.y - w.size.y) / 2)

## The status hint's words for the generation rules the last run put back (`EngineBridge.last_new_world_restored`), `""` when
## it put none back. A function because Create's auto-populate line is written to the same hint two frames later and has to
## carry it (`new_world_dialog.gd::_on_created_world`).
func rules_restored_note() -> String:
	var keys: PackedStringArray = bridge.last_new_world_restored
	if keys.is_empty():
		return ""
	## At most three names on the one-line hint; a world from a much older build can differ in twenty (the New World notice
	## lists them all before Create).
	var names := PackedStringArray()
	for i in mini(3, keys.size()):
		names.append(bridge.rule_label(keys[i]))
	var more := (" and %d more" % (keys.size() - 3)) if keys.size() > 3 else ""
	return "made with the current generation rules (%s%s differed in the world open before)" % [", ".join(names), more]


## The main window changed size with dialogs open: each is fitted again, as `_fit_dialog()` does on opening, and pulled back
## on the screen (2026-12-27: `_nwlook_probe.gd` leg shrinkall found 41 of 69 left partly off a shrunk window, New World among
## them, until reopened). It writes the window's rect, and New World restacks its columns for the new width keeping what is
## being typed (`new_world_dialog.gd::_moved_keeping_focus`). It does not grow a shrunk dialog back while it is open (closing
## it does, `DccWidgets.user_size`), and leaves the phone (its windows are the screen) and native pop-out windows alone.
func _fit_open_dialogs() -> void:
	if is_phone():
		return
	for w: Window in get_tree().root.find_children("*", "AcceptDialog", true, false):
		if not w.visible or not w.is_embedded():
			continue
		_fit_dialog(w)
		var title := Vector2i(0, 0 if w.borderless else w.get_theme_constant("title_height"))
		var room := Vector2i(w.get_parent().get_viewport().get_visible_rect().size)
		w.position = w.position.clamp(title, (room - w.size).max(title))

## Builds the application: calls `DccShell._ready()` first, then creates the
## bridge, menus, viewport, workspaces and dialogs and wires every signal between
## them. Order matters throughout (bridge before viewport, workspaces before
## `_wire_selection()`); each step's own comment gives its reason. Must not be
## reordered so that a signal is connected before its emitter exists.
func _ready() -> void:
	## LLM-10's on-device probe (`_llmandroid_probe.gd`). An exported template refuses a scene
	## path on its command line ("compiled without support for path overrides"), so a probe APK
	## is a temporary copy of the Android preset with `custom_features="llm_device_probe"`, and
	## this hands the tree to the probe before the shell builds. No shipping preset carries the
	## feature, and the shipping preset excludes `_*` so the probe is not in that APK at all.
	if OS.has_feature("llm_device_probe"):
		set_process(false)
		get_tree().change_scene_to_file.call_deferred("res://_llmandroid_probe.tscn")
		return
	## TOOLING_PLAN.md M1: `CARTALITH_TRACE=info` switches the opt-in trace on at boot (off by default;
	## JSON lines in user://logs/). The shell's Preferences switch is TR-4's remaining half.
	## TR-4: the environment variable wins (a probe or a bug report); otherwise Preferences > Diagnostic trace decides,
	## and it is off unless the user turned it on (`DccSettings.trace_level()`).
	var trace_level: String = OS.get_environment("CARTALITH_TRACE")
	if trace_level == "":
		trace_level = DccSettings.trace_level()
	if trace_level != "":
		Trace.start(trace_level, ProjectSettings.globalize_path("user://logs"))
	## Before `super._ready()`: it must be the root window's first listener (see the function).
	DccWidgets.drop_long_press_touch(get_tree().root)
	super._ready()
	undo_groups.app = self
	year_history.app = self
	get_tree().node_added.connect(_watch_dialog)
	## Deferred: the shell's own `_on_window_resized` lays out (and on touch re-classifies) first.
	get_tree().root.size_changed.connect(_fit_open_dialogs, CONNECT_DEFERRED)
	## The text fields the frame built before the hook was connected (the IME frame watch, `_draw_through_ime`).
	for cls in ["LineEdit", "TextEdit"]:
		for f in get_tree().root.find_children("*", cls, true, false):
			_watch_dialog(f)
	_enable_idle_mode()
	## The device-log witness for a late answer (`lag_log.gd`): Android, or a probe that sets `CARTALITH_LAGLOG`.
	if OS.has_feature("android") or OS.get_environment("CARTALITH_LAGLOG") != "":
		var lag := preload("res://shell/lag_log.gd").new()
		lag.name = "LagLog"
		add_child(lag)
	tool_armed.connect(_sync_tool_strip)
	pen_link = PenLink.new()
	pen_link.name = "PenLink"
	pen_link.app = self
	add_child(pen_link)

	bridge = EngineBridge.new()
	bridge.name = "EngineBridge"
	add_child(bridge)
	_open_library_store()

	## `GUI_GAP_REGISTER.md` **RF-04**, and it is a signal-ORDER bug rather than
	## a missing connection -- the first of those this register has had.
	##
	## `_refresh_world_dependent()` below already calls `TradeStore.clear()`, and
	## `infrastructure_workspace.gd`'s own comment says the Flows body "refills
	## from whatever `TradeStore` holds, which `app.gd` has just cleared on this
	## same world change". It had not. Godot delivers a signal in connection
	## order, `_register_workspaces()` runs at line 313 and `_wire_status()` at
	## 333, so on every generate the INFRA refill read the **previous** world's
	## match, redrew its flow count, its timing and its settlement names, and
	## only then did the store get dropped -- with nothing left to re-run the
	## fill. Measured: after regenerating under a live 624-flow match, CIVIL ▸
	## Trade ▸ Flows still showed 624 while `TradeStore.last()` was empty, so the
	## dock and its two fellow readers (the place editor's ledger, the way-load
	## overlay) disagreed about whether a match existed at all.
	##
	## Connected here, before anything else subscribes to either signal, so the
	## store is empty by the time any reader is asked to redraw. The call in
	## `_refresh_world_dependent()` stays: it costs nothing and keeps that
	## function's stated ownership of "the world changed identity" true.
	## The deferred `tool_armed` emit (`arm_tool`): replayed one idle frame after any run that
	## owned the engine ends -- a generate/import (`generation_finished`, success or not) or a
	## landmark pass / viewshed refine -- so every listener sees the new world.
	bridge.generation_finished.connect(func(_ok: bool): _flush_deferred_arm.call_deferred())
	bridge.generation_finished.connect(_rules_after_run)
	## CQ-2: a chip's greyed/live state is read from the menus' built state, which a new world
	## changes (Save, Export...), so re-derive the chips after a load or a generate. Deferred,
	## so no listener of the same signal sees a half-updated cluster. Null on the phone (no bar).
	## MS-1 S4.2: connected on every class, and the lambdas read `_quick_bar` at call time through
	## `_refresh_quick_bar_deferred()` (a null-safe method), because the bar is now built by
	## `_mount_app_composition()` after these two lines run and a class swap builds or frees it later. Before
	## S4.2 they were connected only `if _quick_bar != null`, so a phone boot had none; the two it now has
	## are no-ops there (`S4_INVENTORY.md` section 3.2).
	bridge.world_loaded.connect(func(): _refresh_quick_bar_deferred())
	bridge.world_loaded.connect(_arm_planner_cold)
	bridge.generation_finished.connect(_arm_planner_cold)
	bridge.generation_finished.connect(func(_ok: bool): _refresh_quick_bar_deferred())
	bridge.landmark_finished.connect(func(_r: Dictionary): _flush_deferred_arm.call_deferred())
	bridge.landmark_refine_finished.connect(func(_r: Dictionary): _flush_deferred_arm.call_deferred())
	bridge.generation_finished.connect(func(ok: bool): if ok: TradeStore.clear())
	bridge.world_loaded.connect(func(): TradeStore.clear())

	## §2.5 Graphics ▸ Lighting rig defaults (and the Relief exaggeration
	## default, `DccSettings.appearance_defaults()`), applied to each FRESH world.
	##
	## Deliberately `generation_finished` and **not** `world_loaded`: a project
	## archive carries its own `appearance.json` slot (`project_bridge.rs:92`),
	## so seeding a preference over a world someone saved would be this
	## preference destroying their work. A Generate has no such record to
	## respect -- it is the moment a new world's look is decided, which is
	## exactly what a default is for.
	##
	## **Connected BEFORE `viewport.setup()`, on purpose** (fix 2026-10-18).
	## Godot delivers a signal in connection order, and `ViewportHost.refresh()`
	## (connected inside `setup()`) is what paints the generated map. Until this
	## date the handler was connected *after* `setup()`, so the first paint used
	## the tier's rig and relief (exag 3.4 at the time) and the stored defaults landed in the
	## engine a moment later with no repaint: the map on screen disagreed with
	## the engine's appearance until something else repainted it. Found by
	## `_sealive_probe.gd` check 3 failing in a user-data dir holding `exag=2.0`
	## (a Sea level round trip repaints, so its "restored" texture was the first
	## correct one and differed from the stale base in 46 703 of 147 456 bytes).
	## Also outside the repaint bracket below, which must enclose
	## `ViewportHost`'s handler and nothing else (`_repaintbracket_probe.gd`).
	bridge.generation_finished.connect(func(ok: bool):
		if ok:
			_apply_lighting_defaults())

	## **`repaint NN ms`'s clock, and the bracket is the measurement.** See
	## `_repaint_ms` in §11 for what the number means; this is where it is
	## taken, and the position of these four lines is the whole mechanism.
	##
	## `ViewportHost.setup()` connects `generation_finished` and `world_loaded`
	## to its own `refresh()` (`viewport_host.gd`, the two lines under
	## `_bridge = bridge`), and Godot delivers a signal in **connection order**.
	## Connecting one probe immediately before that call and one immediately
	## after therefore encloses exactly the handlers registered in between --
	## which, at these three statements, is `ViewportHost`'s and nothing else.
	## Nothing is inserted between them; if anything ever is, it joins the
	## bracket silently, so `_repaintbracket_probe.gd` walks
	## `Signal.get_connections()` in order and asserts the enclosed set is
	## exactly one connection whose object is the `ViewportHost`.
	##
	## Bracketing rather than timing inside `refresh()`: that method is
	## `viewport_host.gd`'s, this pass did not own that file, and a bracket
	## re-implements none of its logic -- it measures whatever the enclosed
	## handler does, including the `if ok:` guard, without copying it here.
	## Named methods, not the one-line lambdas this was written with:
	## `Callable.get_method()` on a lambda reports its *enclosing* function, so
	## a probe walking `get_connections()` could not tell the two apart and had
	## to guess from position -- which is the very thing it exists to check.
	bridge.generation_finished.connect(_repaint_open_if)
	bridge.world_loaded.connect(_repaint_open)

	viewport = ViewportHost.new()
	viewport_content.add_child(viewport)
	viewport.setup(bridge)
	## SP-2: the year cursor (and its day) is where every saved journey's
	## party is read at, so moving it moves the markers. See
	## `ViewportHost.refresh_journey_markers()`.
	timeline_changed.connect(viewport.refresh_journey_markers)

	bridge.generation_finished.connect(_repaint_close_if)
	bridge.world_loaded.connect(_repaint_close)

	## §2.5's Tiled LOD mode is a preference, so it survives a restart -- and a
	## preference the shell forgets on boot is the same lie as a menu row with
	## nothing behind it. The default is `true`, so this is a no-op for anyone
	## who never touched it.
	viewport.set_lod_auto(DccSettings.lod_auto())
	## (The Lighting rig / Relief defaults' `generation_finished` handler used
	## to be connected here, after `viewport.setup()`; it now sits above the
	## repaint bracket -- see the comment there for why its position matters.)

	## `PARITY_AUDIT.md` §5 item 5, the reference's `#resOverlay` (Shift+D) --
	## a top-right diagnostics HUD, not part of `ViewportHost`'s own "exactly
	## five things" chrome budget (that file's own header comment), so it is
	## a second, independent child of `viewport_content` ("the map surface;
	## overlays are children" -- `dcc_shell.gd`), added after `viewport` so
	## it draws on top. Anchored/offset in its own script; static insets, not
	## `set_safe_insets()`-aware -- ponytail: fine for a debug HUD, revisit if
	## phone chrome ever needs it collision-free.
	resource_overlay = ResourceOverlay.new()
	resource_overlay.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
	resource_overlay.offset_left = -260
	resource_overlay.offset_top = 34
	resource_overlay.offset_right = -10
	resource_overlay.offset_bottom = 150
	viewport_content.add_child(resource_overlay)
	resource_overlay.setup(bridge)

	## Phone chrome sits on top of an edge-to-edge map (§13); `ViewportHost`'s
	## own corner chrome needs to know where that chrome's edges are so it
	## doesn't draw under the app bar/rail/tool sheet. Never runs off the
	## phone path -- `_phone` is false on desktop/tablet. The first call is
	## deferred a frame so the tool sheet has already had its one layout pass
	## when `phone_content_insets()` reads its real height
	## (`_phone_bottom_reserve()`); `phone_insets_changed` covers every later
	## change (rotation, and a domain switch resizing the sheet).
	## MS-1 S4.2: the safe-insets relay and `menus.build()` moved to `_mount_app_composition()`, after the
	## windows below (their order there is documented in `S4_INVENTORY.md` section 15).

	## PC-7's leftover (`PC_SHELL_PROPOSAL.md` §3.6, one host with a back stack): the trail the five context
	## windows register with. Built once, BEFORE the windows, because their `setup()` registers a Back / Forward
	## row with it (`ContextWindow.attach_nav()`); a class swap rebuilds the windows and not this.
	if context_nav == null:
		context_nav = CONTEXT_NAV.new(self)

	new_world_dialog = _make_window("new_world_dialog")

	## MS-1 S4.5: these windows are built through `_make_window()`, the one path a class swap rebuilds them by.
	world_data_window = _make_window("world_data_window")

	city_viewer_window = _make_window("city_viewer_window")

	## `placeEditPopup` and `civFactionsModal` (`PARITY_AUDIT.md` §5 items 3,
	## 9, 10). Long-lived like their neighbours -- both keep a selection
	## worth holding between opens, and the place editor in particular is
	## reopened from four different places (the context menu, the Delete-key
	## path's confirm, the roster's settlement sublist, and the CIVIL dock).
	## MS-1 S4.5: through `_make_window()`, the one path a class swap rebuilds them by (`window_represent.gd`).
	place_editor_window = _make_window("place_editor_window")
	faction_roster_window = _make_window("faction_roster_window")

	settlement_types_window = _make_window("settlement_types_window")

	generation_rules_window = _make_window("generation_rules_window")

	gen_info_dialog = _make_window("gen_info_dialog")
	shortcuts_dialog = _make_window("shortcuts_dialog")

	assistant_settings_window = _make_window("assistant_settings_window")
	## CQ-3: the Customise window for the quick bar's pins, and the right-click-a-menu-row pin
	## gesture (Q11). Pins changed in the window refresh the cluster in the same frame.
	## MS-1 S4.5: through `_make_window()`, which also wires `pins_changed` (the arm's comment says why it is there).
	quick_bar_window = _make_window("quick_bar_window")
	quick_bar_menu_pin = QuickBarMenuPin.new()
	add_child(quick_bar_menu_pin)
	quick_bar_menu_pin.setup(self)
	assistant_window = LlmAssistantWindow.new()
	add_child(assistant_window)
	assistant_window.setup(self, bridge)
	## W7 (`PC_SHELL_PROPOSAL.md` §3.6): an assistant save reaches the vault's open note. The window is kept across a
	## class swap, so this is wired once; the vault window is looked up when the signal fires.
	assistant_window.note_saved.connect(_on_assistant_note_saved)
	## CQ-6: the phone's quick bar. After the assistant panel exists, because the Assistant chip's rule asks
	## for it. Re-derived after a world load or a generate for the reason `_quick_bar` is (a pin's live or
	## greyed state is read from the menus' built state), deferred so no listener sees a half-updated row. On
	## a desktop or tablet `refresh()` returns at once; with nothing pinned it creates nothing on a phone.
	phone_quick = QuickBarPhone.new()
	phone_quick.setup(self)
	bridge.world_loaded.connect(func(): phone_quick.refresh.call_deferred())
	bridge.generation_finished.connect(func(_ok: bool): phone_quick.refresh.call_deferred())
	phone_quick.refresh.call_deferred()
	## A setting changed in the settings window must reach the open panel's status and reasons.
	## MS-1 S4.5: wired in `_make_window("assistant_settings_window")`, which a class swap runs again.
	## Ruling DF at boot: if a local provider was left active, point the compute path at the
	## low-power adapter again (the switch is never persisted, so a restart starts clean).
	## Ruling DQ: wire the assistant profiles to this bridge, then restore the last used one (only when
	## profiles were ever stored; a fresh install changes nothing). Before the GPU sync below so that
	## sync sees the restored provider.
	LlmProfiles.install(self, bridge)
	LlmProfiles.restore()
	LlmGpuRule.sync(bridge)
	## A sync refused during a generation is retried when it ends.
	bridge.generation_finished.connect(func(_ok: bool):
		if LlmGpuRule.is_pending():
			LlmGpuRule.sync(bridge))

	data_manager_window = _make_window("data_manager_window")

	asset_library_window = _make_window("asset_library_window")

	travel_library_window = _make_window("travel_library_window")

	open_project_dialog = _make_window("open_project_dialog")

	## The Markdown Vault panel (`MARKDOWN_VAULT_SCOPE.md` milestone 1).
	## Long-lived like its neighbours: it holds an entity scope, an open
	## reader and a checkbox set worth keeping between opens, and it is
	## reached from three different places (the place editor's KNOWLEDGE
	## section, and the Civilization dock's province and continent rows).
	##
	## `store_changed` -> `VaultStore.save_from` is the only writer of
	## `user://markdown_vault.json`. The window never touches the disk; it
	## says what changed and this owns when that is persisted.
	##
	## **Two things happen here, and the second is milestone 3's**
	## (`MARKDOWN_VAULT_SCOPE.md`). Since the project archive carries the links
	## (`project_save_with_documents` writes `vault.json`), a vault mutation is
	## an unsaved change to the *project*, exactly like a moved label or a
	## painted stroke. `mark_world_dirty()` is what makes File ▸ Save offer
	## itself and the autosave pick them up; without it the archive silently
	## fell behind the panel. It is a no-op with no world, so a link attached
	## before anything is generated marks nothing.
	##
	## `current_project_path != ""` is the flag `save_from` needs to know which
	## of the two writers owns the links this session — see `vault_store.gd`'s
	## own header for the rule and for what happens to a sidecar written
	## before it.
	## MS-1 S4.5: through `_make_window()`, which also wires `store_changed`.
	vault_window = _make_window("vault_window")
	VaultStore.load_into(bridge)

	layers_popover = _make_window("layers_popover")

	## MS-1 S4.2: everything in this function that depends on the composition's class, in one call.
	_mount_app_composition()

	## The cross-section strip. A second overlay child of `viewport_content`,
	## added after `viewport` so it draws on top of the map, and after
	## `resource_overlay` so the two never contend for the same corner (the
	## HUD is top-right; this is the full bottom edge). Anchored, not laid
	## out -- see `section_strip.gd`.
	section_strip = SectionStrip.new()
	viewport_content.add_child(section_strip)
	section_strip.setup(self)

	_wire_status()
	_wire_selection()
	GlobalTools.install(self)
	## Built after `GlobalTools.install` because its Measure row reads
	## `GlobalTools.measure_mode()`, and after `_register_workspaces` because
	## its Paint row reads `WorldWorkspace`'s own brush dictionary.
	## Ruling BR's paint-original comparison aid. Set up before the tool bar so
	## the first Paint options-row build already finds it (`set_tool_options`).
	paint_original = PaintOriginal.new()
	paint_original.setup(self, bridge)
	tool_bar = DccToolBar.install(self, bridge)

	workspace_changed.connect(_on_workspace_changed)
	_on_workspace_changed(active_domain())

	## Built and connected last, deliberately after the `workspace_changed`
	## connection two lines up: `JourneyPlannerView` listens to that same
	## signal to reclaim the tool options bar / dock swap after a domain
	## switch (`journey_planner_view.gd`'s own class doc), and GDScript signal
	## handlers run in connection order -- so this must connect after
	## `_on_workspace_changed` for its own re-application to win rather than
	## be immediately overwritten by `_on_workspace_changed`'s INFRA branch.
	_mount_journey_planner()

	_setup_autosave()
	## The busy overlay (owner, 2026-10-11): mounted after every other child so its `_input`
	## runs first -- see `_mount_busy_overlay`.
	_mount_busy_overlay()

	set_status("pass", "no world", "text_faint")
	## The route differs by shell, so the sentence does -- `DccShell
	## .new_world_route()` carries the measurement and the reason. On a phone
	## this line is the *only* instruction an empty session ever gives, since
	## the status bar it lives in is parked in the hidden `PhoneMenuModel` host
	## and reaches the screen only as `phone_menu.gd`'s MORE ▸ STATUS ▸ `Next`.
	set_status("hint", new_world_route() + " to begin", "text_ghost")
	set_status("top_world", "—")

	## The cold start. The reference opens onto a mandatory setup gate whose
	## intro step is exactly three buttons -- "🌍 Generate a world",
	## "📂 Load project (.zip)", "🗻 Import a heightmap" (reference HTML lines
	## 657-666) -- and nothing simulates until one is chosen. This port shows
	## the same three choices, with two differences, both deliberate:
	##
	## - **It is not a gate.** The reference's own comment calls its gate
	##   mandatory ("No Skip"); here Escape or Cancel closes the prompt and
	##   leaves the empty shell exactly as it was, with the status hint above
	##   still standing. A DCC shell with a populated menu bar, a rail and a
	##   viewport has somewhere to go with no world open; a single-file web
	##   page with a blank canvas does not. The prompt is a convenience, not
	##   a lock.
	## - **It is deferred one frame.** `popup_centered` before the shell has
	##   laid out once centres against a window that has not been sized yet.
	##
	## Suppressed entirely when a world already exists -- nothing does yet at
	## this point in `_ready`, but the guard keeps this honest if a future
	## autoload restores a session.
	##
	## **On phone, `open_welcome()` (called below via `_open_welcome_when_drawn`)
	## opens `phone_project_picker.gd` instead of this dialog** -- the locked
	## Android spec's own entry decision, not a variant of this one. See that
	## file's header for the full reasoning and `open_welcome()`'s own comment
	## for the one-line branch.
	if not bridge.has_world:
		_open_welcome_when_drawn()

## MS-1 S4.2 (`MOBILE_SHELL_MS1_SPEC.md` section 3.5; `S4_INVENTORY.md` sections 2.2, 3, 11 and 15): the part of the
## application's build that depends on the composition's class, in the order it ran inside `_ready()` before the
## split, minus the windows that sat between its first and last step (they now run ahead of it; section 15 lists
## each ordering dependency and why none of them can read the difference). In order:
##   1. `_attach_survivors()`: the viewport and its overlays under the new `viewport_content` (a no-op at boot,
##      where each was parented when it was made);
##   2. `_install_tool_palette_bar()` (desktop and tablet only; it connects `workspace_changed`, which must come
##      before `RightDock`'s and `_on_workspace_changed`'s, so it stays ahead of both);
##   3. the safe-insets relay (phone only), stored in `_phone_insets_relay` so a swap can disconnect it;
##   4. `menus.build()` (a different bar per class);
##   5. the phone project picker (phone only; the node not existing elsewhere is load-bearing, its header);
##   6. `_register_workspaces()` and `right_dock_ctrl` (the three workspaces bake the class into their rows);
##   7. `_region_nodes` (composition nodes by `ID_WIN_*`).
## Call it with a composition present (`DccShell._mount_composition()` has run) and every window already set up:
## the workspaces connect to the Place editor and the Factions window at build. Boot calls it once, from
## `_ready()`; `_remount_composition()` calls it again after `_unmount_app_composition()`. It must not
## create a survivor or connect to a long-lived emitter without a guard (the round trip counts connections).
func _mount_app_composition() -> void:
	_attach_survivors()
	_install_tool_palette_bar()
	if _phone:
		(func(): viewport.set_safe_insets(phone_content_insets())).call_deferred()
		_phone_insets_relay = func(): viewport.set_safe_insets(phone_content_insets())
		phone_insets_changed.connect(_phone_insets_relay)

	menus.build(self, bridge, self)

	## Phone only, and not merely hidden the rest of the time -- see
	## `phone_project_picker.gd`'s own header for why the node not existing at
	## all is load-bearing rather than a style choice. `is_phone()` is already
	## final by this point: `super._ready()` ran `DccShell._ready()`, which calls
	## `_compute_layout_mode()` before building anything.
	if is_phone():
		phone_project_picker = PhoneProjectPicker.new()
		add_child(phone_project_picker)
		phone_project_picker.setup(self)

	_register_workspaces()

	## Owns `right_dock_body`'s content (`DCC_SHELL_SPEC.md` §6, `right_dock.gd`).
	## Appended to `_workspaces` so `_wire_selection`'s existing forwarding loop
	## reaches it too -- it implements `on_settlement_selected`/`on_cursor_sampled`
	## exactly like a workspace does, without needing a rail button of its own.
	right_dock_ctrl = RightDock.new()
	add_child(right_dock_ctrl)
	right_dock_ctrl.setup(self, bridge)
	_workspaces.append(right_dock_ctrl)
	## PC-2: the dock's Garrison row is read at the cursor year, so any move of the year redraws it.
	timeline_changed.connect(right_dock_ctrl.on_timeline_changed)

	## The three regions that ARE a node whose `visible` is the whole truth, in
	## every composition. The other two are phone-conditional and live in
	## `toggle_region()` instead -- see its own header for why writing
	## `node.visible` was wrong for both of them on a handset.
	_region_nodes = {
		DccMenus.ID_WIN_TIMELINE: timeline_row.get_parent().get_parent(),
		## Named, not walked to: the phone bottom bar nests differently and
		## wants a different node hidden -- see `DccShell.rail_region()`.
		DccMenus.ID_WIN_RAIL: rail_region(),
	}
	if not is_phone():
		## MS-7: on the tablet the dock sits in a slot, and Window's region check hides the SLOT (the dock's own
		## `visible` belongs to the docking rule, which hides a closed floating dock; a hidden slot also gives its
		## width back to the map, which a hidden dock inside a 400 dp slot would not).
		_region_nodes[DccMenus.ID_WIN_LEFT] = left_dock if _left_slot == null else _left_slot
		_region_nodes[DccMenus.ID_WIN_RIGHT] = right_dock if _right_slot == null else _right_slot
		_region_nodes[DccMenus.ID_WIN_STATUS] = status_row.get_parent().get_parent()

## The relay `_mount_app_composition()` connects to `phone_insets_changed` on the phone. A field, not a bare
## lambda, so `_unmount_app_composition()` can disconnect exactly this one (`S4_INVENTORY.md` section 3.1 row 6).
var _phone_insets_relay: Callable

## Attaches the survivors that live inside the composition (`viewport_content`'s three children) in their
## draw order: the map, then the resource HUD, then the section strip. At boot each is already parented there (it
## was added when it was made) and this does nothing; after `_unmount_app_composition()` detached them it puts them
## under the new `viewport_content`. Never frees or recreates one: the camera, zoom and overlays live in them.
func _attach_survivors() -> void:
	if viewport_content == null:
		return
	for n in [viewport, resource_overlay, section_strip]:
		if n == null or not is_instance_valid(n) or (n as Node).get_parent() == viewport_content:
			continue
		if (n as Node).get_parent() != null:
			(n as Node).get_parent().remove_child(n)
		viewport_content.add_child(n)

## The journey planner, built last and after `workspace_changed` is connected to `_on_workspace_changed`, so its
## own handler runs after that one and wins (its class comment; `S4_INVENTORY.md` section 3.2).
func _mount_journey_planner() -> void:
	journey_planner_view = JourneyPlannerView.new()
	add_child(journey_planner_view)
	journey_planner_view.setup(self, bridge)

## The quick bar's deferred refresh, null-safe: the bar exists on the desktop and the tablet only, and a class
## swap builds or frees it. Replaces the two `if _quick_bar != null` lambdas `_ready()` used to connect.
func _refresh_quick_bar_deferred() -> void:
	if _quick_bar != null and is_instance_valid(_quick_bar):
		_quick_bar.refresh.call_deferred()

## MS-1 S4.2: the inverse of `_mount_app_composition()` plus the planner, then `DccShell._unmount_composition()`.
## Order matters: detach the survivors first (they must not be freed with the composition), free the nodes that
## are children of the app and not of the composition (the planner, `RightDock`, the phone picker), drop every
## handle and registry that pointed into the composition (`S4_INVENTORY.md` section 2.2's *reset* rows), then free
## the composition itself. A rebuilt workspace replaces only the handler ids it registers again, so the six handler
## dictionaries are cleared whole (an id it does not re-register would keep a `Callable` to a freed object).
## `menus` is replaced by a fresh `DccMenus`: it holds the freed popups. Called by the swap (S4.4) and by the probes.
func _unmount_app_composition() -> void:
	## MS-1 S4.4: two long-lived windows keep their content in a tab of the dock that is about to be freed. The
	## assistant's conversation goes back to its window (it is the session's); a docked vault note is flushed and
	## released (`release_dock()` refuses when text is unsaved, and a swap does not run while any is: `VaultWindow.
	## quiescent_blockers()`), and the remounted Note tab docks it again from the restored subject.
	if assistant_window != null and is_instance_valid(assistant_window):
		assistant_window.release_dock()
	if vault_window != null and is_instance_valid(vault_window) and vault_window.is_docked():
		vault_window.release_dock()
	if _phone_insets_relay.is_valid() and phone_insets_changed.is_connected(_phone_insets_relay):
		phone_insets_changed.disconnect(_phone_insets_relay)
	_phone_insets_relay = Callable()
	if _palette_workspace_relay.is_valid() and workspace_changed.is_connected(_palette_workspace_relay):
		workspace_changed.disconnect(_palette_workspace_relay)
	_palette_workspace_relay = Callable()
	## MS-1 S4.3: the timeline strip connects these three to survivors the first time it is filled, guarded, and a
	## phone never fills it (its bar is hidden outside CIVIL), so a strip left connected would put a desktop's or a
	## tablet's receivers on a phone that a cold boot of the phone does not have. The next fill connects them again.
	for pair in [[timeline_changed, _repaint_timeline], [timeline_records_changed, _queue_tl_rows], [selection_changed, _on_tl_selection_changed]]:
		if (pair[0] as Signal).is_connected(pair[1]):
			(pair[0] as Signal).disconnect(pair[1])
	for n in [viewport, resource_overlay, section_strip]:
		if n != null and is_instance_valid(n) and (n as Node).get_parent() != null:
			(n as Node).get_parent().remove_child(n)
	## RefCounted objects the composition owned that connected lambdas to survivors: a RefCounted is not freed with
	## the nodes, and its lambdas stay connected. `DccMenus` and the Cartography workspace's `ColourPaintTool`.
	for ws in _workspaces:
		var cp = ws.get("colour_paint")
		if cp is Object:
			_drop_connections_to(cp)
	_drop_connections_to(menus)
	menus.release_survivor_connections()
	for n in [journey_planner_view, right_dock_ctrl, phone_project_picker]:
		if n != null and is_instance_valid(n):
			(n as Node).free()
	journey_planner_view = null
	right_dock_ctrl = null
	phone_project_picker = null
	_workspaces.clear()
	_region_nodes = {}
	_click_handlers.clear()
	_drag_handlers.clear()
	_release_handlers.clear()
	_escape_handlers.clear()
	_backspace_handlers.clear()
	_domain_tools.clear()
	tool_palette_bar = null
	_tool_palette_row = null
	_tool_strip_row = null
	_phone_tool_palette = null
	_quick_bar = null
	_quick_rule = null
	_stale_recompute = null
	_reset_timeline_handles()
	menus = DccMenus.new()
	_unmount_composition()

## Disconnects every connection from a survivor's signal whose receiver is `target`. For a `RefCounted` that built
## into the composition and wired lambdas to the bridge, the viewport, the app or the look history: when it is
## replaced those lambdas would otherwise stay connected (a lambda keeps its owner reachable), doubling every
## handler on the next build. Walks every signal of each emitter, so it needs no list of what `target` connected.
func _drop_connections_to(target: Object) -> void:
	var emitters: Array = [bridge, viewport, self, get_tree(), get_tree().root, look_history, resource_overlay, section_strip]
	if viewport != null and is_instance_valid(viewport) and viewport.has_method("view3d") and viewport.view3d() != null:
		emitters.append(viewport.view3d())
	for e in emitters:
		if e == null or not is_instance_valid(e):
			continue
		for sig in (e as Object).get_signal_list():
			var sname := String(sig["name"])
			for c in (e as Object).get_signal_connection_list(sname):
				var cb: Callable = c["callable"]
				if cb.get_object() == target:
					(e as Object).disconnect(sname, cb)

## Nulls every handle into the timeline strip (`timeline_row` is rebuilt, and `_repaint_timeline()` rebuilds the
## strip when its handles are gone). The state flags (`_tl_expanded`, `_tl_scrubbing`) survive.
func _reset_timeline_handles() -> void:
	_tl_year_labels.clear()
	_tl_state_label = null
	_tl_play_button = null
	_tl_fwd_button = null
	_tl_speed_segments.clear()
	_tl_track = null
	_tl_head = null
	_tl_phone_button = null
	_tl_status_labels.clear()
	_tl_detail_label = null
	_tl_detail_dot = null
	_tl_count_row = null
	_tl_count_parts.clear()
	_tl_bubble = null
	_tl_min_label = null
	_tl_max_label = null
	_tl_end_hint = null
	_tl_collapsed_dot = null
	_tl_collapsed_slider = null
	_tl_transport.clear()
	_tl_day_slider = null
	_tl_date_label = null

## MS-1 S4.3: what the USER set in a composition that the unmount would lose and the survivors do not hold, kept
## by the app across swaps and merged, never replaced: `"open"` maps a workspace panel's path under
## `left_dock_body` to the titles of its open accordion categories, and `"context"` is `RightDock.export_state()`
## of the last panel that could express one (a phone's empty answer does not overwrite a desktop's pin). The
## shell's own half (dock widths, collapse, scrolls, the phone sheet) is `DccShell._class_memory`. What needs no
## memory because a survivor already holds it: the selection and its history (`selection`, `_selection_back`,
## `_selection_forward`), the armed tool (`armed_tool`), the active domain and each domain's mode
## (`_active_domain`, `_domain_mode`), the timeline year (the engine's cursor, `tl_year()`) and `_tl_expanded`.
## `S4_INVENTORY.md` section 15.6 lists, for each, who holds it and how the restore re-derives what draws it.
## S4.4 adds `"tools"`: the workspace tool settings held in fields (`Workspace.export_tool_state()`), keyed by the
## workspace's node name and handed to the new workspace before its `setup()` builds its controls.
var _app_memory: Dictionary = {"open": {}, "context": {}, "tools": {}, "waiting": {}}

## Writes `_app_memory` and the shell's `_class_memory` from the composition that is about to go. Reads only.
func _capture_class_state() -> void:
	_capture_shell_state()
	if left_dock_body != null and is_instance_valid(left_dock_body):
		for n in left_dock_body.find_children("*", "", true, false):
			if n is Workspace and not (n as Workspace).categories.is_empty():
				var titles: Array = []
				for e in (n as Workspace).categories:
					var body: Control = (e as Dictionary).get("body")
					if body != null and is_instance_valid(body) and body.visible:
						titles.append(String((e as Dictionary).get("title", "")))
				(_app_memory["open"] as Dictionary)[String(left_dock_body.get_path_to(n))] = titles
	if right_dock_ctrl != null and is_instance_valid(right_dock_ctrl):
		var ctx: Dictionary = right_dock_ctrl.export_state()
		if not ctx.is_empty():
			_app_memory["context"] = ctx
		_app_memory["waiting"] = right_dock_ctrl.export_waiting()
	for ws in _workspaces:
		if ws is Workspace:
			var bag: Dictionary = (ws as Workspace).export_tool_state()
			if not bag.is_empty():
				(_app_memory["tools"] as Dictionary)[String(ws.name)] = bag

## The synchronous half of the restore, run after the mount, the planner and the stale button exist: the open
## accordion categories (through `open_category()`, the click path, so a lazily built category builds), the
## Context panel's pin and tab, the selection replayed to every surface that shows it, the year to everything
## that draws it (the year needs no call: the engine holds the cursor and the strip is filled from it by the mount's
## `_on_workspace_changed()`; a `timeline_changed` emit here ran the strip's no-world gate a second time and hid
## what a cold boot leaves showing), and the armed tool re-armed so its options row is built by the same listeners a click on the
## tool would run. Orders matter: the tool is re-armed BEFORE the panel's state (arming a measuring tool makes the
## panel show its reading, which releases a pin and returns to Inspect, exactly as a click on the tool would, so
## a pin and a tab restored first would be undone), and the pin before the selection's replay (a pinned panel
## keeps its subject).
func _restore_class_state_now() -> void:
	var open: Dictionary = _app_memory["open"]
	if left_dock_body != null:
		for n in left_dock_body.find_children("*", "", true, false):
			if n is Workspace and open.has(String(left_dock_body.get_path_to(n))):
				var ws := n as Workspace
				for title in open[String(left_dock_body.get_path_to(n))]:
					if ws.category_visible(String(title)):
						ws.open_category(String(title))
	## The armed tool: the new listeners have heard nothing, so tell them. `_complete_arm()`, not `arm_tool()`,
	## because the tool IS armed (`arm_tool()` is a no-op on the armed id) and a swap must not buzz the haptic.
	## While the engine is busy the replay is deferred exactly as an arm made then would be.
	if armed_tool != "inspect":
		_emitted_tool = "inspect"
		if bridge != null and bridge.generating:
			_arm_pending = true
		else:
			_complete_arm(armed_tool)
	var ctx: Dictionary = _app_memory["context"]
	if right_dock_ctrl != null and not ctx.is_empty():
		right_dock_ctrl.import_state(ctx)
	if not selection.is_empty():
		_apply_selection()

## `DccShell._run_class_swap()`'s body for the real application: the swap is the remount below, at the class the
## host's size names now.
func _perform_class_swap() -> void:
	await _remount_composition()

## **MS-1 S4.5: the windows that are re-presented, not waited for** (`window_represent.gd` has the contract and why a
## window is built again rather than edited). Each name is a `DccApp` field that `_make_window()` can build. A window is
## added here only with its `represent_capture()` and `represent_restore()`, and its probe leg in `_ms1swap_probe.gd`
## (`--leg represent`); `S4_INVENTORY.md` section 18 says which windows are still not here and so still hold a swap.
const REPRESENTED_WINDOWS := ["place_editor_window", "faction_roster_window", "world_data_window", "city_viewer_window",
		"settlement_types_window", "gen_info_dialog", "conflicts_window", "saved_journeys_window",
		"shortcuts_dialog", "generation_rules_window", "layers_popover", "_credits_dialog", "export_dialog",
		"quick_bar_window", "assistant_settings_window", "travel_library_window", "data_manager_window", "open_project_dialog",
		"new_world_dialog", "asset_library_window", "vault_window", "label_manager_window"]
## **The windows that are KEPT across a swap** (MS-1 S4.5, `S4_INVENTORY.md` section 18.11): the same two methods, but the
## instance is never freed, because its content and its running work are connected to the instance
## (`llm_assistant_window.gd`, "MS-1 S4.5"). `represent_restore()` re-lays it out for the new class in place.
const KEPT_WINDOWS := ["assistant_window"]
## The represented windows that are built on first use (`open_conflicts_list()`, `open_saved_journeys()`) and are null until
## then: the swap leaves a never-built one unbuilt (its first open builds it for the class it is then in, as before) and
## rebuilds one that exists.
const LAZY_WINDOWS := ["conflicts_window", "saved_journeys_window", "_credits_dialog", "export_dialog", "label_manager_window"]

## What `_capture_windows()` read, by field name, until `_represent_windows()` and `_restore_windows()` have used it.
var _window_bags: Dictionary = {}
## The desktop Find dialog's share of the same swap (`DccShell.search_represent_capture()`), which is the shell's own plain dialog.
var _search_bag: Dictionary = {}
## The phone's entry screen is built by the composition (not through `_make_window()`), so its share of the swap is held here:
## `{open}` read before the unmount, used after the mount (a phone opens the list again; a tablet opens its own dialog).
var _picker_bag: Dictionary = {}

## Builds the long-lived window `field` for the class the shell is in now, exactly as `_ready()` did at boot: the one
## constructor both paths use, so a re-presented window cannot differ from a cold boot's. Returns the new window (already
## a child of this node and set up); the caller assigns the field. Never frees anything.
func _make_window(field: String) -> Node:
	var w: Node
	match field:
		"place_editor_window":
			w = PlaceEditorWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"label_manager_window":
			## LM-4: built on first use (`open_label_manager`, LAZY_WINDOWS), re-presented for the new class on a swap.
			w = LABEL_MANAGER_WINDOW.new()
			add_child(w)
			w.setup(self, bridge)
		"faction_roster_window":
			w = FactionRosterWindow.new()
			add_child(w)
			w.setup(self, bridge)
			## W7 (`PC_SHELL_PROPOSAL.md` §3.6): a roster edit reaches the Context panel's faction page, however many
			## times a swap rebuilds the window (the CIVIL workspace wires the map's half of it).
			w.roster_changed.connect(_on_roster_edited)
			w.faction_colour_dragged.connect(_on_roster_edited)
		"world_data_window":
			w = WorldDataWindow.new()
			add_child(w)
			w.setup(bridge)
		"city_viewer_window":
			w = CityViewerWindow.new()
			add_child(w)
			w.setup(bridge)
		"settlement_types_window":
			w = SettlementTypesWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"gen_info_dialog":
			w = GenInfoDialog.new()
			add_child(w)
			w.setup(self, bridge)
		"conflicts_window":
			w = CONFLICTS_WINDOW.new()
			add_child(w)
			w.setup(self, bridge)
		"saved_journeys_window":
			w = SAVED_JOURNEYS_WINDOW.new()
			add_child(w)
			w.setup(self, bridge)
		"shortcuts_dialog":
			w = ShortcutsDialog.new()
			add_child(w)
			w.setup(self)
		"generation_rules_window":
			w = GenerationRulesWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"layers_popover":
			w = LayersPopover.new()
			add_child(w)
			w.setup(bridge, viewport)
		"_credits_dialog":
			w = _build_credits_dialog()
		"export_dialog":
			## `setup()` before `add_child()`, as `open_export_dialog()` always did.
			w = EXPORT_DIALOG.new()
			w.setup(self)
			add_child(w)
		"quick_bar_window":
			w = QuickBarWindow.new()
			add_child(w)
			w.setup(self)
			## A pin changed in the window refreshes both clusters in the same frame. The lambda reads the fields when it
			## runs, so it follows the quick bar and the phone's bar a swap builds again.
			w.pins_changed.connect(func():
				if _quick_bar != null:
					_quick_bar.refresh()
				if phone_quick != null:
					phone_quick.refresh())
		"assistant_settings_window":
			w = LlmSettingsWindow.new()
			add_child(w)
			w.setup(self, bridge)
			## A setting changed in the settings window must reach the open panel's status and reasons. The panel is read
			## when the signal fires, not captured: it is built after this window at boot, and a swap does not rebuild it.
			w.settings_changed.connect(func():
				if assistant_window != null and is_instance_valid(assistant_window):
					assistant_window._refresh())
		"travel_library_window":
			w = TravelLibraryWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"data_manager_window":
			w = DataManagerWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"open_project_dialog":
			w = OpenProjectDialog.new()
			add_child(w)
			w.setup(self)
		"vault_window":
			w = VaultWindow.new()
			add_child(w)
			w.setup(self, bridge)
			## A link or entity change in the vault is saved with the project the same way, however many times a swap rebuilds it.
			w.store_changed.connect(func():
				VaultStore.save_from(bridge, current_project_path != "")
				bridge.mark_world_dirty()
				## CL-2: a link was made, removed or reloaded, so the map's pins re-read their orange/white state.
				if viewport != null and viewport.overlay != null:
					viewport.overlay.invalidate_pin_notes())
		"asset_library_window":
			w = AssetLibraryWindow.new()
			add_child(w)
			w.setup(self, bridge)
		"new_world_dialog":
			w = NewWorldDialog.new()
			add_child(w)
			w.setup(bridge)
		_:
			push_error("_make_window: no builder for '%s'" % field)
	return w

## What `ContextBroker.represent_capture()` read before the swap (an open ring, an open card's subject), handed back by
## `_restore_windows()`. Empty between swaps.
var _surface_bag: Dictionary = {}

## Step 1 of a swap's windows, BEFORE anything is unmounted: each represented window says what the user set.
func _capture_windows() -> void:
	_window_bags = {}
	_search_bag = search_represent_capture()
	_picker_bag = {}
	if phone_project_picker != null and is_instance_valid(phone_project_picker):
		_picker_bag = phone_project_picker.represent_capture()
	for f in REPRESENTED_WINDOWS + KEPT_WINDOWS:
		var w = get(f)
		if w != null and is_instance_valid(w):
			_window_bags[f] = w.call("represent_capture")

## Step 2, after the class is republished and BEFORE the app mounts (so the workspaces the mount builds connect to the
## new instances): every represented window is freed and built again for the new class, hidden or open. A hidden one is
## rebuilt too, because its `_phone` and presentation were baked for the class it was built in and a later open would
## otherwise show the wrong layout.
func _represent_windows() -> void:
	search_represent_free()
	## A kept window must not be freed with a window it was stacked under (`DccWidgets.reparent_over()` parents a dialog
	## under the exclusive window showing at its last open, such as the settings window, which is freed just below). Hidden
	## or SHOWN: a shown one is hidden for the move and shown again by its `represent_restore()` (the window's own
	## `represent_rehome()`, which ends no reply; `_ms1swap_probe.gd --leg assistant`, "stacked under a freed window").
	for f in KEPT_WINDOWS:
		var kept = get(f)
		if kept != null and is_instance_valid(kept) and kept.get_parent() != self and kept.has_method("represent_rehome"):
			kept.call("represent_rehome")
	var existed := {}
	for f in REPRESENTED_WINDOWS:
		var old = get(f)
		existed[f] = old != null and is_instance_valid(old)
		if existed[f]:
			## A window that owns another (the asset library's slicer is parented to the shell) lets it go first.
			if old.has_method("represent_release"):
				old.represent_release()
			(old as Node).free()
	## The freed windows' header labels are still in `DccTheme._elide_labels` (a window's header registers there on a tablet and
	## the composition's own pruning ran before these windows were freed): without this the registry grows by one batch of
	## dead labels per swap (`_ms1swap_probe.gd --leg roundtrip`, "elide labels: 99, before 98"). Before the new windows are
	## built, so nothing valid is touched.
	DccTheme.clear_composition_registries()
	for f in REPRESENTED_WINDOWS:
		## A lazy window that was never built stays unbuilt; one that exists is rebuilt like the rest (its state, such as the
		## conflicts filter chip, survives between opens).
		set(f, _make_window(f) if existed[f] or not LAZY_WINDOWS.has(f) else null)

## Step 3, after the mount: each rebuilt window gets its bag (an open one opens again, in the new class's form). Coroutines
## the swap does not await (a scroll offset needs laid-out frames).
func _restore_windows() -> void:
	## One frame first: the phone's insets, its gesture reserve and the dialogs' button bars are settled by the frame after
	## the mount, and a window opened before it was measured 27 px taller than the same window opened after (`_ms1swap_
	## probe.gd --leg represent`, "equals a fresh open's").
	await get_tree().process_frame
	## S4.6: the ring and the card, once the workspaces that supply their rows exist and the phone's insets are settled.
	if context_broker != null:
		context_broker.represent_restore(_surface_bag)
	_surface_bag = {}
	search_represent_restore(_search_bag)
	_search_bag = {}
	for f in REPRESENTED_WINDOWS + KEPT_WINDOWS:
		if _window_bags.has(f):
			var w = get(f)
			if w != null and is_instance_valid(w):
				w.call("represent_restore", _window_bags[f])
	_window_bags = {}
	## The phone's entry screen: open again on the phone (it is a new node, built by the mount); a tablet or desktop has none, so
	## its own dialog stands in (the dialog's restore above does the reverse, tablet to phone).
	if bool(_picker_bag.get("open", false)):
		if phone_project_picker != null and is_instance_valid(phone_project_picker):
			phone_project_picker.represent_restore(_picker_bag)
		elif open_project_dialog != null and is_instance_valid(open_project_dialog):
			## The welcome stays the welcome on the way back from the phone (which does not tell the two apart).
			if bool(_picker_bag.get("welcome", false)):
				open_project_dialog.open_welcome()
			else:
				open_project_dialog.open()
	_picker_bag = {}

## **The class swap** (MS-1 S4.4, `MOBILE_SHELL_MS1_SPEC.md` section 3.5, `S4_INVENTORY.md` sections 15 to 17):
## unmounts the whole composition and mounts it again, at the class the host's size names, carrying what the user
## set. `DccShell._run_class_swap()` calls it once `quiescent_blockers()` is empty (so no held input, no long-lived
## window and no draft is lost); the probes (`_ms1swap_probe.gd`) call it directly to bypass that gate. In order:
## capture the state, detach the survivors and free the composition, republish the class (`DccTheme`'s flags,
## the phone scale, the tablet unit, the window chrome), restore the dock widths, mount the shell and the app, give
## the viewport survivor its chrome for the new class (`ViewportHost.rebuild_chrome()`), then the planner, the
## stale button, the carried state and the status text. `touch` null keeps the current touch flag, which is what a
## real swap does (touch is hardware, never a swap dimension); the class is re-decided from the host's size either
## way, so a same-class call is a swap to the class it is already in. A coroutine because a scroll offset needs
## two laid-out frames; a caller that does not need the scroll may call it without `await`, the rest has run by the
## time it first yields. Never frees a survivor (the bridge, the viewport, the world) and never changes the world.
func _remount_composition(touch: Variant = null) -> void:
	var t0 := Time.get_ticks_usec()
	var status := status_snapshot()
	_capture_class_state()
	_capture_windows()
	## S4.6: the ring and the card are built for the class they opened in; read what they hold, then free them
	## (the broker is a survivor, the two nodes are not: `ContextBroker.represent_free()`).
	_surface_bag = context_broker.represent_capture() if context_broker != null else {}
	if context_broker != null:
		context_broker.represent_free()
	## MS-11: the phone's quick drawer is a child of the composition about to be freed. Read whether it is open and let
	## it go first, which gives back the world-pause depth an open drawer holds (a freed open drawer would leave the
	## timeline paused for good); `represent_restore()` builds it again for the new class.
	var drawer_bag: Dictionary = phone_quick.represent_capture() if phone_quick != null else {}
	_unmount_app_composition()
	_republish_class(_touch if touch == null else bool(touch))
	_represent_windows()
	_restore_dock_state()
	_mounting_composition = true
	_mount_composition()
	_mount_app_composition()
	## The viewport is a survivor, so its chrome was built for the class it booted in: build it again for this one.
	if viewport != null and is_instance_valid(viewport) and viewport.has_method("rebuild_chrome"):
		viewport.call("rebuild_chrome")
	_mounting_composition = false
	if phone_quick != null:
		phone_quick.represent_restore(drawer_bag)
	_on_workspace_changed(active_domain())
	_mount_journey_planner()
	_build_stale_recompute()
	_restore_class_state_now()
	_restore_windows()
	restore_status(status)
	last_swap_sync_ms = (Time.get_ticks_usec() - t0) / 1000.0
	await _restore_view_state()
	if right_dock_ctrl != null:   ## last: its sheet stands on the phone's domain sheet, whose height was put back just now
		right_dock_ctrl.import_waiting(_app_memory["waiting"])

## **The busy overlay and UI guard** (`busy_overlay.gd`; owner 2026-10-11: loading lines per step
## over a relief-trace bar, "That way we can block/save guard the UI"). Its own `CanvasLayer`
## (`BusyOverlay.CANVAS_LAYER`) as this node's LAST child: Godot runs `_input` on the last node in
## tree order first, so the overlay sees every event before `ViewportHost._input`,
## `layers_popover.gd`, the GUI, the `MenuBar` accelerators and this file's
## `_unhandled_key_input`, and swallows all of them while the engine is busy (it re-asserts
## last-child on every show, since later `add_child` calls land after it). It reads only
## `bridge.generating`, `bridge.busy_kind` and the bridge's signals -- never `WorldGen`. Every
## per-handler `generating` guard in the shell stays: this is the outer layer, not a replacement.
## Never call before `bridge` exists (`setup` connects to its signals).
const BusyOverlay := preload("res://shell/busy_overlay.gd")
## The busy overlay control; created by the setup call below and kept as this node's last child (see the block above).
var busy_overlay: Control

## Creates the overlay's `CanvasLayer` and the overlay, and hands it the bridge. Called once from
## `_ready`, after every other child is added.
func _mount_busy_overlay() -> void:
	var layer := CanvasLayer.new()
	layer.name = "BusyOverlayLayer"
	layer.layer = BusyOverlay.CANVAS_LAYER
	add_child(layer)
	busy_overlay = BusyOverlay.new()
	busy_overlay.name = "BusyOverlay"
	layer.add_child(busy_overlay)
	busy_overlay.setup(bridge)

## **The one door every synchronous busy action goes through** (2026-10-12): `busy_overlay.gd::
## busy_run` -- show the card with `label`'s lines, let it paint, run `work` (blocking), keep
## swallowing for one frame, hide on every exit path -- and `work`'s return value back. A coroutine:
## callers `await` it, and the synchronous function it wraps stays callable directly (the probes and
## every caller that needs the result before returning keep calling that one).
##
## Without an overlay (one not mounted yet, or freed) `work` runs at once with no frames waited, the
## behaviour every wired site had before; nothing is invented to stand in for the card.
##
## Wired 2026-10-12, each by a wrapper rather than by turning the synchronous function into a
## coroutine: `save_project`/`save_project_as`/`confirm_unsaved_world`'s save (`_write_project_busy`),
## `revert_to_saved` and `menus.gd`'s Recent worlds (`open_project_busy`), the Data manager's map,
## heightmap and channel-atlas exports and `menus.gd::_export_atlas`, `world_workspace.gd`'s bake and
## Erode, `menus.gd`'s Refine tiles, the civilisation recompute / populate / roads buttons, and the
## status bar's stale-stage Recompute (`_recompute_stale`). Not the autosave timer: it fires
## mid-gesture, and blocking would swallow a drag's release. Not the journey planner's `_compute`:
## it reruns on every plan edit, and `jp_compute` on a 512 x 320 world's longest town-to-town route
## measured a median of 26 ms (26..39, five calls, `_busysync_probe.gd` 2026-10-12), so a card would
## only flash. Not the picker dialogs' opens: see `open_project_busy`.
func busy_run(label: String, work: Callable) -> Variant:
	if busy_overlay != null and is_instance_valid(busy_overlay) and busy_overlay.is_inside_tree():
		return await busy_overlay.busy_run(label, work)
	if not work.is_valid():
		return null
	## Awaited (2026-12-01): `work` may wait on a worker (`_load_project`'s open warm); a plain function returns at once.
	return await work.call()

## `call_deferred` was not enough, and the difference is a hard crash rather
## than a cosmetic one. It runs at the end of the *current* idle frame, which
## is still before the renderer has finished standing up: a `Window` (which an
## `AcceptDialog` is) needs its own render target, and asking GL Compatibility
## for one that early fails outright --
## `_update_render_target_color: Could not create render target, status: 0`,
## preceded by `texture_free_data` on an id the GLES3 allocs cache never got,
## and followed a few frees later by a signal-11 crash inside
## `update_texture_atlas`. Reproduced on a real launch (AMD RX 7800 XT,
## OpenGL 3.3 Core) with the backtrace pointing straight at
## `open_project_dialog.gd`'s `popup_centered()`.
##
## Awaiting `frame_post_draw` puts the popup after a frame has actually been
## drawn, by which point the render target it needs can be created. Two
## `process_frame`s first so layout has settled and `popup_centered` centres
## against a real window size -- the reason the old comment gave for
## deferring at all, which still holds.
##
## **Idle mode is held off across this wait** (owner, 2026-11-08: on the OnePlus Pad 3 the
## project/new-world screen only appeared after the screen was touched). `_enable_idle_mode()`
## has already turned on `OS.low_processor_usage_mode` by now, and in that mode a frame is drawn
## only when something on screen changes. Once the shell's first frames are drawn nothing changes
## until input arrives, so `frame_post_draw` never fired and the welcome waited for a touch.
## Measured with adb on the Pad 3, build `e02fadcb`: no welcome after 30 s untouched. The wait now
## runs with idle mode off and restores the mode it found, the same pattern `view3d_gate.gd` uses
## around its own frame waits. It must never leave idle mode off: the restore runs on every path.
func _open_welcome_when_drawn() -> void:
	var lowp := OS.low_processor_usage_mode
	OS.low_processor_usage_mode = false
	await get_tree().process_frame
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	OS.low_processor_usage_mode = lowp
	if is_inside_tree() and not bridge.has_world:
		open_welcome()

## Three rail buttons, not five (`dcc_shell.gd`'s own `DOMAINS` doc comment:
## 2026-08-20 domain merge). `InfrastructureWorkspace` and `RenderWorkspace`
## still exist and still build their own real content -- they are just
## composed *into* `CivilizationWorkspace`/`CartographyWorkspace` now
## (`civilization_workspace.gd`'s own `_infra` field,
## `cartography_workspace.gd`'s own `_render` field) rather than getting a
## `register_workspace()` call of their own here.
func _register_workspaces() -> void:
	## Each workspace builds its own left-dock panel and, where it has one, its
	## own right-dock contribution. They are constructed up front and hidden,
	## so an L2 category left open in Cartography is still open when the user
	## comes back to it.
	for entry in [
		["world", WorldWorkspace.new()],
		["civilization", CivilizationWorkspace.new()],
		["cartography", CartographyWorkspace.new()],
	]:
		var ws: Control = entry[1]
		ws.name = String(entry[0]).capitalize() + "Workspace"
		## MS-1 S4.4: the tool settings the user had on this workspace before a class swap, in before the build.
		if (_app_memory["tools"] as Dictionary).has(String(ws.name)):
			ws.import_tool_state((_app_memory["tools"] as Dictionary)[String(ws.name)])
		register_workspace(entry[0], ws)
		ws.setup(self, bridge)
		_workspaces.append(ws)

## Corrected 2026-08-24 (`GUI_GAP_REGISTER.md` SG-01). This used to read "there
## is no staleness state to report", on the grounds -- verified live against
## the reference (Playwright, 2026-08-19) -- that every generation control
## regenerates the whole world on release (`tparam()`'s `change` handler), so
## the dials can never leave anything behind. That half is still true and
## `world_workspace.gd` still works that way.
##
## What it missed is that the *tools* leave real staleness behind, deliberately:
## a sculpt or a carve settles hydrology and climate but leaves the civ layer
## for `recompute_civilisation` to catch up (SG-02's measured reason), and a
## hand-dropped or deleted settlement leaves everything derived from the
## roster. That state is the engine's own -- `stale_stages()` reads
## `cartalith_spatial::StageGraph` -- not an invented dirty flag, which is the
## objection the old comment was really making. The `stale` status slot the
## shell has reserved since it was built is where it goes.
##
## The generation duration that used to occupy that slot moves into `pass`
## ("generated · 3.2s"), which is where the rest of the last run's outcome
## already is.
func _wire_status() -> void:
	## `statusMid`'s two moving parts. `generation_stage(index, name, total)` is
	## the engine's own per-stage tick -- `world_workspace.gd`'s ten state
	## labels are driven by the same signal -- so the stage name printed here is
	## the engine's, never a copy of a stage table kept in the shell.
	##
	## The signal fires when a stage *starts*, so mid-run the last **resolved**
	## stage is the one before it; at `generation_finished` the running one has
	## resolved too and becomes the last.
	##
	## **Residual gap, disclosed rather than silently left**: this remembers
	## only the immediately-preceding tick, and `EngineBridge._process()`
	## (`engine_bridge.gd:216-231`) emits on *change*, polled once a frame --
	## an index that jumps by more than one between two frames resolves
	## without ever being individually named here. `cartalith-engine/src/
	## progress.rs`'s own doc comment says stages 8 and 9 (Ecology & biomes,
	## Resources & soils) have no code and "tick through together right
	## before this function returns", which is exactly the shape that can
	## race a frame poll. This can only ever UNDERstate -- `_mid_stage` only
	## ever promotes from a tick that has genuinely started a later stage, or
	## from a successful `generation_finished` -- never claims a stage
	## resolved before it did. Fixing the understatement precisely would need
	## a stage-name-by-index table this file does not have and should not
	## grow: `world_workspace.gd`'s `_assert_stage_names()` exists specifically
	## because a duplicated copy of `progress.rs::STAGE_NAMES` drifted from it
	## once already (this function's own opening paragraph is the fix for
	## that, for this reader -- read the name off the signal, never off a
	## second table).
	bridge.generation_stage.connect(func(index: int, stage_name: String, _total: int):
		_mid_stage = _mid_running_stage
		## `BUILD_ANSWERS.md` §2.2's fixed string reads `09 Ecology`, not
		## `09 Ecology & biomes` -- the mockup names truncate at " &"
		## (`name.split(' &')[0]`, `Cartalith DCC Environment.dc.html:1984`).
		## `cartalith-engine/src/progress.rs::STAGE_NAMES` carries the full
		## names (three of the ten have a " & "), so this shell truncates the
		## same way rather than showing an ampersand the reference never does.
		_mid_running_stage = "%02d %s" % [index + 1, stage_name.split(" &")[0]]
		_refresh_status_mid())
	bridge.generation_started.connect(func():
		set_status("pass", "generating…", "accent")
		set_status("hint", "", "text_ghost")
		_mid_stage = ""
		_mid_running_stage = ""
		_refresh_status_mid())
	bridge.generation_finished.connect(func(ok: bool):
		## A new world (File > New world, heightmap import, region resample) is UNTITLED: it must
		## not inherit the previous world's project file. Read-and-cleared here on every finish so
		## a failed run leaves the open project, and its path, as they were.
		var was_new_world := bridge.new_world_pending
		bridge.new_world_pending = false
		if ok and was_new_world:
			_begin_untitled_world()
		if ok:
			_mid_stage = _mid_running_stage
		_mid_running_stage = ""
		_refresh_status_mid()
		set_status("pass", ("generated · %.1fs" % (bridge.last_generate_ms / 1000.0)) if ok
			else "generate failed", "text_dim" if ok else "accent")
		set_status("hint", bridge.last_summary, "text_ghost")
		## Ruling EV, verifier finding 2026-11-13: a run that put generation rules back to this
		## build's (New World, an import, a generate at another seed) says which, rather than
		## leaving the only trace on the console. Empty after a failed run, which puts them back.
		if ok and not bridge.last_new_world_restored.is_empty():
			set_status("hint", "%s · %s" % [bridge.last_summary, rules_restored_note()], "text_ghost")
		## The labels/overlays adjustment stack SURVIVES a generate, as the engine's Terrain and
		## Water stacks do (they reset only on a project open or close, `load_save` /
		## `close_world`). It was cleared here until 2026-10-12 (ET-C4), which made the three
		## layers disagree: a stack is a property of the LOOK, not of the generated world, so a
		## new world is seen through the look already in force. The stack still follows the
		## project through a save, an open (`restore_overlay_adjust_document`) and a close
		## (`_close_world`), and a saved look carries it (`render_workspace.gd::_on_save_look`).
		## The first of `UNWIRED_FUNCTIONS.md`'s three phone-invisible failures:
		## a generate that fails wrote `pass` and `hint`, both of which live in
		## the hidden `PhoneMenuModel` host on a handset, so the only symptom
		## was a map that never changed. `_report_failure()` rewrites the same
		## hint and adds the toast; it runs after the line above so its sentence
		## is the one that stands.
		if not ok:
			_report_failure("Generation failed. Nothing was changed on the map."
				if bridge.last_summary == ""
				else "Generation failed — %s" % bridge.last_summary)
		var g := bridge.grid_size()
		set_status("top_world", _world_pill_text() if ok else "—")
		set_status("top_res", ("%d×%d working" % [g.x, g.y]) if ok else "")
		set_status("top_mem", "%.1f GB" % (bridge.memory_bytes() / 1073741824.0))
		_refresh_rail_foot()
		_refresh_world_dependent())
	bridge.world_loaded.connect(func():
		set_status("pass", "loaded", "text_dim")
		set_status("hint", bridge.last_summary, "text_ghost")
		## `generation_finished` above is the only other writer of this slot,
		## and this handler never used to touch it at all -- opening a
		## project from Recent worlds / the gallery / the phone picker left
		## whatever `top_world` said before the open standing. Also fires for
		## a centring pass, a fjord carve, an applied asset pack and a close
		## (this function's own header, two lines down); re-stating the same
		## seed/name on those is harmless, and `_close_world()` overwrites
		## this with `"—"` immediately after `bridge.close_world()` returns.
		set_status("top_world", _world_pill_text())
		## **No document restore here.** `world_loaded` fires for a centring
		## pass, a fjord carve, an applied asset pack and a close as well as
		## for an open, while `bridge.last_documents` still holds the last
		## OPENED archive's text on every one of them -- so restoring from
		## this handler replayed the file's journeys over every journey the
		## user had planned since, on every one of those actions. The restore
		## lives in `_restore_project_documents()`, called from
		## `_load_project()`, which is the only place a new set of documents
		## actually arrives.
		## A load never goes through `generation_stage`, so there is no stage to
		## name and the composite says so rather than reprinting the stage of
		## whatever was generated before it.
		_mid_stage = ""
		_mid_running_stage = ""
		_refresh_status_mid()
		_refresh_world_dependent())
	_setup_staleness()

## `"<name> · <seed>"` for the world pill, or the bare seed when the current
## world has no generated name -- `WorldGen::get_world_name()` returns an
## empty string before the first world and for an archive loaded from before
## `project.json`'s `world.name` existed (`SAVEFILE_COMPAT.md` §7), and this
## never invents one for either case, the same "omit rather than fabricate"
## rule `MISTAKES.md`'s preflight table states for any value that can be
## absent. Replaces the `"ELDRA · %d"` literal this slot drew until now --
## `ELDRA` was never a generated name, only a placeholder string
## (`dcc_shell.gd`'s own former note on `_build_phone_app_bar()` said so).
func _world_pill_text() -> String:
	var world_name := bridge.world_gen.get_world_name()
	var seed := bridge.world_gen.get_seed()
	return ("%s · %d" % [world_name, seed]) if world_name != "" else "%d" % seed

## **Rename world** (owner, 2026-12-27): the one dialog behind the menu bar's pencil and name, the phone's app
## bar pill and `File ▸ Rename world…`. It renames the world, not the project file. Cancel, Esc and an unchanged
## name change nothing. A refused name opens the dialog again with the engine's reason under the field and the
## old name in the field, or, for one that was only too long, with what was typed, to shorten. `reason` and
## `draft` are for that second opening only.
func rename_world(reason: String = "", draft: String = "") -> void:
	if bridge.generating or not bridge.has_world:
		set_status("hint", "No world to rename yet." if not bridge.generating \
			else "A world is being generated. Wait until it is done.", "accent")
		return
	var old := bridge.world_gen.get_world_name()
	DccWidgets.prompt(self, "Rename world", "Name", old if draft == "" else draft, "Rename", func(typed: String) -> void:
		if typed == old:
			return
		var r: Dictionary = bridge.set_world_name(typed)
		if not bool(r.get("ok", false)):
			## Deferred: the dialog that sent this is still closing.
			rename_world.call_deferred(String(r.get("reason", "The name was not taken.")), typed)
			return
		set_status("top_world", _world_pill_text())
		set_status("hint", "Renamed the world to %s" % String(r["name"]), "text_ghost"),
		reason, 360, true)

# -- §11 `statusMid` -----------------------------------------------------------
#
# `BUILD_ANSWERS.md` §2.2, fixed verbatim:
#   `last pass 09 Ecology · 101 ms · repaint 84 ms · autosave 14:02`
# "The stage name is the last stage whose `stageState()` is `resolved`, so the
# middle of the bar always says what the map currently rests on. Autosave shows
# `off` when autosave is off."
#
# **`repaint NN ms` is built, and the paragraph this replaces said it could not
# be.** That paragraph was right about the obstacle and wrong to stop there: it
# read "blocked on the owner's open question 2 in `UNWIRED_FUNCTIONS.md`",
# reasoning that the prototype composites in one canvas pass and can time it
# while this shell composites through `ViewportHost` plus `map_overlay.gd` plus
# whatever overlays are live, "and has no equivalent single-pass timer to read".
# **Owner ruling 21, 2026-09-06, answers question 2: the field measures
# `_refresh_map()`'s WALL TIME** -- not frame time, not texture-upload time --
# because that is the number a user can act on and the one this shell can
# measure honestly without a rendering-server hook.
#
# It sits straight after the pass duration, which is where §2.2 draws it.
# The pass duration is `bridge.last_generate_ms`, the same figure the `pass`
# slot prints as `generated · 1.4s`.
#
# **§2.2's `autosave 14:02` field is deliberately NOT composed here, and this
# is the paragraph that owes the reader why.** It used to be, and once
# `DccShell._build_status_bar()` started drawing the `autosave` cell the same
# state stood twice in one bar. `design/proposed-2026-09-05/StatusBar.dc.html`
# settles which of the two is the design's, and not by being the newer
# document:
#
#   - **slot order.** State 3 draws autosave in the LEFT group, immediately
#     behind a 1 px `--div` rule with a 5 px `--good` dot 6 px ahead of its
#     text. `mid` is drawn past the spacer, where the artboard shows neither a
#     rule nor a dot -- so the drawing describes the cell, not this composite.
#   - **the omission rule.** "A slot with nothing to say is omitted." The cell
#     can satisfy it: `_refresh_save_status()` writes "" when autosave is off
#     with nothing unsaved, and `_apply_status_omission()` removes it. This
#     composite could not -- it appended `autosave off` unconditionally, so the
#     field was structurally un-omittable.
#   - state 4, the one state the artboard gives `mid` content of its own,
#     draws `loaded -- no generation this session` and no autosave beside it.
#
# So the cell owns the autosave state and this function no longer mentions it.
# `parts` can now come back empty -- mid-regenerate, before the first stage
# tick -- which writes "" and lets the omission rule take the slot out, rather
# than leaving a lone `autosave off` standing where a stage name will be.

var _mid_stage := ""           ## The last stage that has RESOLVED, `NN Name`.
var _mid_running_stage := ""   ## The one currently running; not yet resolved.

## `repaint NN ms` (owner ruling 21). **The wall time of the last map repaint
## this shell measured**, in milliseconds.
##
## ## What it is the wall time OF
##
## `render_workspace.gd::_refresh_map()` is one line -- `app.viewport.refresh()`
## -- so the thing the ruling names is `ViewportHost.refresh()`, and that method
## is wholly synchronous GDScript: it pulls the colour, territory and province
## textures off the bridge, pushes the civ roster, roads, sea routes and manual
## routes into `MapOverlay`, re-reads faction colours and settlement traits,
## sets the grid on the tool overlay, recomputes `_zoom_max`, redraws the deep-zoom tiles (framing the map first for a
## new world) and calls `refresh_annotations()`. Every one of those has returned
## by the time the call returns, so the wall time IS attributable -- there is
## no async tail to miss.
##
## **What it deliberately does not include, stated because the difference is
## the whole reason the field was blocked for a fortnight:** the GPU work that
## draws the textures this call assigns. `refresh()` hands Godot new
## `ImageTexture`s; the frame that rasterises them lands afterwards, on the
## rendering server's own clock, and nothing in GDScript can read it. So this
## is the shell's own repaint cost, not the screen's. Ruling 21 chose that
## deliberately.
##
## ## Negative, not zero, when nothing has been measured
##
## `0` is a plausible reading of "the repaint was instant" on a small world;
## `-1.0` cannot be mistaken for a measurement, and `_refresh_status_mid()`
## omits the field entirely rather than printing a placeholder.
## `_repaintbracket_probe.gd` drives **both** branches -- the sentinel must
## omit the field and a real `0.0` must still draw `repaint 0 ms` -- because a
## `>= 0.0` guard reads as obviously correct and would be worth nothing if the
## sentinel were zero.
##
## ## What it costs, measured
##
## `godot --path . _repaintbracket_probe.tscn -- --nowelcome --runs 9`,
## windowed, harness alone, one 2000 km world at grid 256x192, 2026-09-06:
## **median 8.8 ms**, from five separate processes whose own medians were
## 8.76 (8.65..9.12), 8.89 (8.49..9.06), 8.86 (8.42..9.00), 8.74 (8.57..8.89)
## and 8.71 (8.58..8.93) -- each inside every other's bracket, which is the
## check a median from one process cannot make and the reason three timings
## have had to be withdrawn from this repository. The first call of each
## process is reported separately and excluded (10.65 / 9.59 / 9.21 / 9.36 /
## 9.31): it pays for first-touch allocation, and folding it in measures the
## boot as well as the repaint.
##
## The real `generation_finished` path -- the bracket, not `repaint_map()` --
## measured 11.05 / 9.38 / 9.75 / 9.61 / 9.67 ms across the same five, which is
## the cold figure and not the warm one, as it should be: it is the first
## repaint of a world that has just been built.
##
## Windowed and **not** `--headless`, deliberately: `ImageTexture.update()` is
## a no-op under the dummy driver, so a headless run times a path the shipping
## build does not take.
##
## The figure is grid-dependent -- it is dominated by pulling three whole
## rasters off the bridge -- so quote the grid with it or do not quote it.
##
## ## The one repaint that does not reach this clock
##
## Two paths do: the bracket in `_ready()` (a generate that succeeded, and
## every `world_loaded`), and `repaint_map()` below.
##
## The third does not. `RenderWorkspace._refresh_map()` is `app.viewport.
## refresh()` written straight, and it has **11 call sites, all inside
## `render_workspace.gd`** -- `grep -rn "_refresh_map()" --include=*.gd shell/
## | grep -v "func _refresh_map" | grep -vE ":[0-9]+:[[:space:]]*##"`,
## 2026-09-06, which also finds this comment's own mention one screen above and
## nothing else outside that file. So a live appearance change (an NPR slider,
## a grade, the display colour space) repaints **without** updating this figure,
## and the bar goes on showing the previous repaint until the next generate,
## load or recompute.
##
## The fix is one line -- `_refresh_map()`'s body becomes `app.repaint_map()`,
## which is why that method is public -- in a file this pass was not granted.
## Written here rather than left for a reader to find, because a stale duration
## presented as current is exactly the defect class this repository keeps
## finding.
var _repaint_ms := -1.0
var _repaint_t0 := 0   ## usec, non-zero only while a bracketed repaint is open.

## Opens the repaint stopwatch (`_repaint_t0`). Paired with `_repaint_close()`;
## connected to `world_loaded` and, via `_repaint_open_if`, `generation_finished`.
func _repaint_open() -> void:
	_repaint_t0 = Time.get_ticks_usec()

## The `generation_finished(ok)` halves of the bracket. The `ok` guard mirrors
## `ViewportHost.setup()`'s own `if ok: refresh()`: a failed generate does not
## repaint, so opening a clock on one would leave `_repaint_t0` set and hand
## the *next* repaint a duration that started at the failure.
func _repaint_open_if(ok: bool) -> void:
	if ok:
		_repaint_open()

## Closes the repaint bracket only for a successful generate (see `_repaint_open_if`).
func _repaint_close_if(ok: bool) -> void:
	if ok:
		_repaint_close()

## Closes the repaint bracket: stores the elapsed ms in `_repaint_ms`. Writes
## nothing if no bracket is open (`_repaint_t0 == 0`).
func _repaint_close() -> void:
	## A close with no open is not an error and must not write a figure: it is
	## what happens if the bracket's first probe is ever disconnected while the
	## second survives, and inventing a duration from `Time.get_ticks_usec()`
	## alone would produce a number in the millions of ms.
	if _repaint_t0 == 0:
		return
	_repaint_ms = float(Time.get_ticks_usec() - _repaint_t0) / 1000.0
	_repaint_t0 = 0

## The timed entry point for a repaint the shell drives directly, rather than
## one that falls out of a bridge signal. `public` so the remaining direct
## caller in `render_workspace.gd` can move onto it -- see `_repaint_ms`.
##
## Refreshes the composite itself: unlike the bracketed paths, nothing else is
## going to call `_refresh_status_mid()` after this returns.
func repaint_map() -> void:
	if viewport == null:
		return
	_repaint_open()
	viewport.refresh()
	_repaint_close()
	_refresh_status_mid()

## Recomposes the status bar's `mid` slot ("last pass NN Stage · N ms · repaint N
## ms", or a loading/loaded note). Shows nothing while there is neither a world
## nor a run in progress. Must never show a duration it cannot attribute to the
## stage named beside it (see the in-body comment on `last_generate_ms`).
func _refresh_status_mid() -> void:
	if not bridge.has_world and not bridge.generating:
		set_status("mid", "", "text_ghost")
		return
	var parts := PackedStringArray()
	if _mid_stage != "":
		parts.append("last stage %s" % _mid_stage)
		## Only alongside a stage, and only once the run that produced it has
		## actually settled. `last_generate_ms` is written by
		## `EngineBridge._finish()` right as a run ends (`engine_bridge.gd:515`/
		## `:584`, both before that run's own `generation_finished.emit`), so
		## it is correct the instant a stage resolves via `generation_finished`
		## -- but mid-*regenerate*, while stages are still resolving one at a
		## time, it is still the PREVIOUS run's total. Showing it there
		## attributes an old run's duration to the stage this run just
		## resolved, which is a wrong number, not an approximate one. There is
		## no per-stage figure on the bridge either way -- `world_workspace.gd`'s
		## own per-stage timings are its private `_stage_elapsed_ms`, not shared
		## state -- so this waits for the run to finish rather than guess.
		if not bridge.generating and bridge.last_generate_ms > 0.0:
			parts.append("%d ms" % int(round(bridge.last_generate_ms)))
	elif bridge.has_world and not bridge.generating:
		## A loaded world: resolved, with no run behind it to name. The
		## `not bridge.generating` half of this guard is load-bearing, not
		## defensive: `generation_started` resets `_mid_stage` to "" before the
		## first stage tick of a *regenerate* lands, and `has_world` is still
		## true from the run before it (`engine_bridge.gd` never clears it at
		## the start of `generate()`) -- so without this guard the composite
		## spent the opening stretch of every regenerate reading "loaded — no
		## generation this session" in the same breath the `pass` slot beside
		## it read "generating…".
		parts.append("loaded — no generation this session")
	## §2.2's `last pass 09 Ecology · 101 ms · repaint 84 ms` -- straight after
	## the pass duration, and outside the branch above because a loaded world
	## repaints too and its figure is as real as a generated one's. Omitted
	## rather than zeroed while nothing has been measured; see `_repaint_ms`.
	if _repaint_ms >= 0.0:
		parts.append("repaint %d ms" % int(round(_repaint_ms)))
	set_status("mid", " · ".join(parts), "text_ghost")

## SG-01's clock. A `Timer` and not a `_process` tick, and not a signal either:
## staleness is produced by half a dozen unrelated `#[func]`s (every commit
## path, every place edit, every marked `set_params`), and wiring a
## notification into each of them would be six couplings for a readout that is
## a plain query. One second is well under the time it takes to notice, and
## `stale_stages()` recomputes nothing -- `StageGraph`'s accessors all take
## `&self`.
var _stale_timer: Timer

## `PARITY_AUDIT.md` §23 F16's first item: the shell has shown staleness since
## SG-01 and had no way to settle it on purpose. `recompute_stale_stages` --
## the `#[func]` that recomputes whatever the graph currently reports stale and
## answers `{recomputed, still_stale, ms}` -- was named by a probe and by
## nothing else. Every commit path (sculpt, carve, paint) already calls it
## internally, so the readout does clear eventually; what was missing is the
## explicit "recompute now" the reference offers.
##
## It lives in `status_row`, beside the readout it acts on, and it is driven by
## the same one-second poll rather than by a signal -- `_setup_staleness()`'s
## own reasoning above, unchanged: the button's visibility is a second reader
## of `stale_stages()`, not a seventh coupling into the six `#[func]`s that
## produce staleness. Hidden when nothing is stale, which is also its whole
## disabled state.
##
## **Desktop and tablet only, disclosed rather than hidden.** §13 parks the
## status bar in an invisible model host on the phone and `phone_menu.gd`
## re-presents the *readouts* as list rows (`status_slot_text()`), so a control
## added to `status_row` is not drawn there. The phone therefore still shows
## staleness and still settles it the way it always has -- as a side effect of
## the commit paths -- and reaching this button from `phone_menu.gd`'s root
## screen is that file's change to make, not this one's.
var _stale_recompute: Button

## Starts the one-second poll (`_stale_timer`) that calls `refresh_staleness()`.
## A poll rather than signals, for the reason given on `_stale_timer`.
func _setup_staleness() -> void:
	_stale_timer = Timer.new()
	_stale_timer.name = "StalenessPoll"
	_stale_timer.wait_time = 1.0
	_stale_timer.one_shot = false
	_stale_timer.timeout.connect(refresh_staleness)
	add_child(_stale_timer)
	_stale_timer.start()

	_build_stale_recompute()

## MS-1 S4.2: the status bar's "Recompute" button, split out of `_setup_staleness()` so a rebuilt status bar can be
## given one again (the poll timer and its connection are made once; the button lives in `status_row`, which is
## rebuilt with the composition). Called by `_setup_staleness()` at boot and by `_remount_composition()`.
func _build_stale_recompute() -> void:
	_stale_recompute = DccWidgets.action(status_row, "Recompute", _recompute_stale)
	_stale_recompute.visible = false
	## Corrected 2026-09-24 (ALIGNMENT_AUDIT Part 3): it cited "UNIFIED_TOOL_PLAN.md
	## milestone C measured why". That milestone measured nothing of the kind;
	## the ~7 s often quoted is `CPU_MULTITHREADING_SCOPE.md`'s full-generation
	## figure. What `recompute_stale_stages` runs is `staleness::recompute_stale`
	## (hydrology + climate via one `refresh_climate`); civ stays stale by design,
	## and `recompute_civilisation`'s own doc records its cost (seconds at 2048²).
	_stale_recompute.tooltip_text = ("Works out again only what is out of date: after a terrain edit, that is the flow of water and the climate. " +
		"The civilisation is not included, because that takes seconds on a large world: use CIVIL ▸ " +
		"Settlements ▸ Recompute civilisation.")
	## `dcc_shell.gd`'s `_build_status_bar()` fills this row in its own fixed
	## order, one child per slot: `STATUS_SLOTS` -- **pass, stale, atlas,
	## progress, autosave** -- then the spacer, then `mid` and `hint`. So child
	## 0 is `Slot_pass`, child 1 is `Slot_stale`, and index 2 is immediately
	## after the `stale` readout, which is the contract this call exists to
	## express. (`autosave` used to sit at 2; the 2026-09-05 artboard moved it
	## behind `atlas` and `progress`, and index 2 still means the same thing
	## because only the slots *after* `stale` moved.) Appended and moved rather
	## than built into that function, because the row is shell geometry and this
	## is composition, which is the split `app.gd`'s own header states.
	status_row.move_child(_stale_recompute, 2)
	## The bar keeps this button's height reserved while the button is hidden, and follows it when Preferences ▸ Text size
	## rewrites its font. Deferred: the signal fires before `Button` has re-measured its text. A method, not a lambda: a
	## queued call on a freed shell is dropped, which matters when the app quits with one pending.
	_stale_recompute.theme_changed.connect(_refit_status_height, CONNECT_DEFERRED)
	_refit_status_height()

## Settles the status bar's height on the Recompute button (`DccShell._fit_status_height()`). Does nothing when a
## composition swap freed the button before a deferred call ran: the rebuilt button makes its own call.
func _refit_status_height() -> void:
	if is_instance_valid(_stale_recompute):
		_fit_status_height(_stale_recompute)

## Reads the engine's stage graph and writes the `stale` status slot. Public
## because a control that has just cleared staleness (the Civilization dock's
## Recompute button) should show that immediately rather than up to a second
## later.
##
## Names the stale stages, then the most-upstream reason once -- "climate ·
## civ — sculpt" rather than repeating the cause per stage, since the graph
## reports the same origin all the way down a chain by design.
func refresh_staleness() -> void:
	var stale: Dictionary = bridge.stale_stages()
	if stale.is_empty():
		set_status("stale", "", "text_faint")
		if is_instance_valid(_stale_recompute):
			_stale_recompute.visible = false
		return
	var names := PackedStringArray()
	var reason := ""
	for stage in stale:
		names.append(String(EngineBridge.STALE_STAGES.get(stage, stage)))
		if reason.is_empty():
			reason = EngineBridge.stale_reason(stale[stage])
	set_status("stale", "out of date: %s — %s" % [" · ".join(names), reason], "stale")
	## Only offered on a binary that can act on it: an older extension answers
	## `stale_stages()` and not this, and a button that silently does nothing is
	## worse than no button (`GUI_GAP_REGISTER.md`'s own standing rule).
	if is_instance_valid(_stale_recompute):
		_stale_recompute.visible = bridge.world_gen != null \
			and bridge.world_gen.has_method("recompute_stale_stages")

## The "Recompute" button beside the `stale` slot. Synchronous, with no
## progress signal to subscribe to, so it does what `civilization_workspace.
## gd`'s `_recompute_civ()` does for the same reason: relabel, disable, then
## block under the busy overlay (`busy_run`, 2026-10-12, which waits the two
## paint frames this used to await itself). Labelled with the HTML's own
## "finishing…" (its validation lines): this pass re-derives whatever the
## staleness graph marked, so no single stage's lines describe it. A
## non-Dictionary result (the call aborted) reads as "nothing recomputed".
func _recompute_stale() -> void:
	if bridge.generating or bridge.world_gen == null:
		return
	var b := _stale_recompute
	if is_instance_valid(b):
		b.text = "Recomputing…"
		b.disabled = true
	var rv: Variant = await busy_run("finishing…", bridge.world_gen.recompute_stale_stages)
	var r: Dictionary = rv if rv is Dictionary else {}
	if is_instance_valid(b):
		b.disabled = false
		b.text = "Recompute"
	var ran := PackedStringArray(r.get("recomputed", PackedStringArray()))
	var left := PackedStringArray(r.get("still_stale", PackedStringArray()))
	if ran.is_empty():
		## `still_stale` without `recomputed` is the normal answer after a
		## terrain edit, not a failure: `civ` is re-derived by a full recompute
		## of its own and this pass deliberately leaves it alone.
		set_status("hint", ("Nothing was worked out again. Still out of date: %s." % " · ".join(left))
			if not left.is_empty() else "Nothing was out of date.", "text_ghost")
	else:
		set_status("hint", "Recomputed %s in %.0f ms.%s" % [" · ".join(ran), float(r.get("ms", 0.0)),
			(" Still out of date: %s." % " · ".join(left)) if not left.is_empty() else ""], "text_ghost")
		## The height/hydrology/climate fields moved, so the textures drawn from
		## them are a frame behind. Same repaint `render_workspace.gd` runs
		## after a live appearance change -- not `world_loaded`, which means "a
		## different world" and would clear the trade match with it.
		##
		## Through `repaint_map()` rather than `viewport.refresh()` directly, so
		## this repaint lands in `statusMid`'s `repaint NN ms` (ruling 21). The
		## null guard moved inside it.
		repaint_map()
	refresh_staleness()

## `GUI_GAP_REGISTER.md` **SH-07**: the status bar's `atlas` slot, which
## `dcc_shell.gd` has built since the shell shipped and nothing ever wrote.
##
## The reference's `updateAtlasStatus` (line 10748) is a chunk *count*; this
## adds the two numbers a user actually decides on — how deep the bake goes and
## what it costs on disk — plus the finalize state, since a locked world's
## single most important fact is that it is locked.
##
## Blank for a world with nothing baked: an empty slot is the honest reading of
## "no atlas", and a permanent "Atlas: empty" would spend a status slot saying
## nothing. Called after every bake, clear, finalize and generate.
## What has to be re-read when the world itself changes identity — a generate
## or a save load. Both the atlas slot and the Finalize foot describe *this*
## world's atlas, and a new world has a different `atlas_world_key()`, so both
## are stale the instant generation finishes.
##
## This existed as a gap rather than a decision: `refresh_atlas_status()`'s own
## doc already claimed it was "called after every bake, clear, finalize and
## generate", and the generate call site was never written. The visible symptom
## was a dead end rather than a stale readout — `_refresh_finalize()` runs when
## the workspace is *built*, which is before any world exists, so it left
## "Bake ALL levels & finalize" disabled, and nothing else re-enabled it. The
## only paths that called it back were the bake and clear buttons, one of which
## was the disabled one. Found by `_bakeui_shot.gd` pressing the real button.
func _refresh_world_dependent() -> void:
	refresh_atlas_status()
	## `GUI_GAP_REGISTER.md` **IN-13**. The trade match is keyed to settlement
	## indices and way indices, both of which a new world renumbers, so a stale
	## match is not merely out of date — it names the wrong places. Cleared
	## here, in the one function that already owns "the world changed
	## identity", rather than by each of its three readers.
	TradeStore.clear()
	## Ruling BY item 2: a different world means the look history's snapshots
	## describe another project's ramp/biome table -- drop them.
	look_history.clear()
	year_history.reset()
	if viewport != null and viewport.overlay != null:
		viewport.overlay.set_trade_load(PackedFloat32Array())
	for ws in _workspaces:
		if ws.has_method("on_world_changed"):
			ws.on_world_changed()
	## LLM-5: last, after the paint tool above cleared its stack -- groups keep
	## only their parameter members now (settings, not a world; s.5b.4 item 3).
	undo_groups.on_world_changed()

## The WORLD workspace, found by capability rather than by index — `_workspaces`
## also carries the right dock, which is not one.
func _world_workspace() -> WorldWorkspace:
	for ws in _workspaces:
		if ws is WorldWorkspace:
			return ws
	return null

## CM-2 residual (`MAP_CONTEXT_SCOPE.md` §9.4): "The world pauses under an
## open surface. If the timeline is playing, an open card or ring holds the
## tick and resumes on close." Ref-counted, not a bool, because CM-3's ring
## and CM-2's card can be open TOGETHER (the RMB-hold and tablet touch-hold
## rows in §6/§7.1 open both at the same anchor) -- the second surface to
## open must not steal the first's resume, and the tick must not resume until
## the LAST surface closes. Fanned out to every workspace with the method
## (capability pattern, same as `on_world_changed()` above) rather than
## reaching into `CivilizationWorkspace` by name: the timeline lives there
## today, but nothing here should need to know that.
var _context_surface_depth := 0

## A context card or ring opened: bump `_context_surface_depth` and, on the 0 -> 1
## transition only, ask each workspace that supports it to pause timeline
## playback. Must be balanced by `resume_from_context_surface()`.
func pause_for_context_surface() -> void:
	_context_surface_depth += 1
	if _context_surface_depth != 1:
		return
	for ws in _workspaces:
		if ws.has_method("pause_playback_for_context"):
			ws.pause_playback_for_context()

## A context card or ring closed: drop the depth and, only when the LAST surface
## has closed, resume playback. An unbalanced extra call is ignored, never negative.
func resume_from_context_surface() -> void:
	if _context_surface_depth <= 0:
		return
	_context_surface_depth -= 1
	if _context_surface_depth != 0:
		return
	for ws in _workspaces:
		if ws.has_method("resume_playback_for_context"):
			ws.resume_playback_for_context()

## MS-1 S4.1 (`S4_INVENTORY.md` §8): the app's sources of unconfirmed input, for `DccShell.quiescent_blockers()`.
## Each was opened at its symbol for the inventory; the list is in the inventory's order. The shell asks this
## before a class swap and waits while it is non-empty. A pure query: it must never cancel, commit or close
## what it reports. An armed tool alone is not a blocker (arming is a choice, not held input); its live draft
## is. Windows answer for themselves (`quiescent_blockers()` on each), so none is read from here.
func _app_quiescent_blockers() -> Array[String]:
	var out: Array[String] = []
	if bridge != null:
		if bridge.generating:
			out.append("the world is %s" % ("generating" if String(bridge.busy_kind) == "" else String(bridge.busy_kind)))
		if bridge.paint_draft_count() > 0:
			out.append("a paint draft is not committed")
		if bridge.sculpt_stamp_count() > 0:
			out.append("a sculpt draft is not committed")
	if busy_overlay != null and is_instance_valid(busy_overlay) and busy_overlay.visible:
		out.append("an operation is running")
	## The Way and Route tools' drafts live in the infrastructure panel, nested in CIVIL
	## (`civilization_workspace.gd`'s `_infra`): points placed under an armed tool are a draft until the tool
	## commits them (`infrastructure_workspace.gd::_on_infra_tool_armed`).
	for ws in _workspaces:
		var infra = ws.get("_infra") if ws != null else null
		if infra != null and is_instance_valid(infra) and String(infra.get("_active_infra_tool")) != "":
			var pts: PackedVector2Array = infra.get("_way_points") if String(infra.get("_active_infra_tool")) == "way" \
				else infra.get("_route_points")
			if pts.size() > 0:
				out.append("a %s draft is not committed" % String(infra.get("_active_infra_tool")))
	if undo_groups != null and undo_groups.is_open():
		out.append("an undo group is open")
	if viewport != null and is_instance_valid(viewport):
		if bool(viewport.get("_panning")):
			out.append("the map is being panned")
		var ov = viewport.get("overlay")
		if ov != null and is_instance_valid(ov) and bool(ov.get("_pin_drag_active")):
			out.append("a pin is being dragged")
	if _tl_scrubbing:
		out.append("the timeline is being scrubbed")
	## `llm_region.gd` has no `class_name`; its `painting` is a static var, read through the script.
	if bool(preload("res://shell/llm_region.gd").painting):
		out.append("the assistant is painting a region")
	if _quit_prompt != null and is_instance_valid(_quit_prompt) and _quit_prompt.visible:
		out.append("the quit prompt is open")
	if _context_surface_depth > 0:
		out.append("a context card is open")
	## The asset slicer is a window of its own, parented here, so the shell's walk (which asks only visible
	## windows that declare `quiescent_blockers()`) reaches it through the library only while the library is
	## visible; asked here otherwise, and never twice.
	if asset_library_window != null and is_instance_valid(asset_library_window) and not asset_library_window.visible:
		out.append_array(asset_library_window.quiescent_blockers())
	return out

## Rewrites the status bar's `atlas` cell from `bridge.atlas_status()`: chunk
## count, deepest LOD, byte size, and a FINALIZED flag. Blank when there is no
## atlas. Called by `menus.gd` after atlas operations.
func refresh_atlas_status() -> void:
	var st: Dictionary = bridge.atlas_status()
	if st.is_empty() or int(st.get("chunks", 0)) == 0:
		set_status("atlas", "", "text_faint")
		return
	var text := "baked tiles: %d · %s" % [int(st.get("chunks", 0)), String(st.get("bytes_text", ""))]
	if bool(st.get("finalized", false)):
		set_status("atlas", text + " · FINALIZED", "accent")
	else:
		set_status("atlas", text, "text_dim")

## Connects the viewport's selection and cursor signals (settlement, landmark,
## icon, cursor sample, Wildlife pick, Layers button, tool clicks, context card and
## ring) to the workspaces by capability (`has_method`) rather than by type, so a
## workspace opts in by defining the handler. Call once, after `viewport` and
## `_workspaces` exist.
func _wire_selection() -> void:
	## PC-1: a map pick is a producer of the one selection (`select()`), which fans the pick out to the
	## same workspaces this lambda used to; a click on empty ground (`data == null`) selects nothing.
	viewport.settlement_selected.connect(func(data, index):
		select("settlement" if data != null else "", index if data != null else -1))
	## PC-1: a new world renumbers settlements, so the selection and its history go with the old one.
	bridge.generation_finished.connect(func(_ok: bool): _reset_selection())
	bridge.world_loaded.connect(_reset_selection)
	## Edit-from-context: deleting a label or icon (or undoing or redoing an add or delete of one) renumbers the ones
	## after it, so a selection of that kind would now name a neighbour, and so would every Alt+Left / Alt+Right entry
	## of that kind. The history entries are dropped (`_forget_selection_kind`), then the selection is cleared WITHOUT
	## a history step: recording it would push the stale index straight back into the history just purged.
	bridge.annotations_removed.connect(func(kind: String) -> void:
		_forget_selection_kind(kind)
		if String(selection.get("kind", "")) == kind:
			select("", -1, {"history": false}))
	## Edit-from-context undo: a label, icon or landmark-name step was undone or redone, so every surface that draws
	## or lists them re-reads the store, and a shown Inspect page (a landmark's name too) is redrawn.
	bridge.annotations_restored.connect(func(_store: String, _shifted: bool) -> void:
		GlobalTools._annotations_changed(self)
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_shown())
	## PC-10: a new world has none of the old one's subjects, so the bookmarks go with it (an open restores the project's own, `_restore_project_documents()`).
	bridge.generation_finished.connect(func(ok: bool):
		if ok and not bridge.last_run_kept and not context_bookmarks.is_empty():
			context_bookmarks = []
			refresh_context_modules())
	## FX-08b: a run that keeps the user's work keeps the bookmarks, the drafts and the measurements too.
	bridge.world_about_to_move.connect(_bookmarks_to_ids)
	bridge.world_turned.connect(_on_world_turned)
	bridge.generation_finished.connect(_after_run)
	bridge.labels_generated.connect(_after_labels)
	## PC-10: a notice about a stored arrangement this build could not use, once the shell is drawn.
	_context_panel_notice.call_deferred()
	## Ruling AL: a landmark click, fanned out the same way. Emitted after
	## `settlement_selected` for the same click (`map_overlay.gd`'s order).
	## **PC-4: a producer of the one selection** when the same click hit no settlement (the
	## selection is then empty: `settlement_selected(null)` ran first), by the row's index in
	## `bridge.landmarks()` (`RightDock.landmark_index_of()`). A click that hit a settlement as well
	## keeps the settlement selected and the dock's direct landmark view, the shipped behaviour.
	viewport.landmark_selected.connect(func(data, index):
		if data is Dictionary and selection.is_empty() and right_dock_ctrl != null:
			var li: int = right_dock_ctrl.landmark_index_of(data)
			if li >= 0:
				select("landmark", li)
				return
		for ws in _workspaces:
			if ws.has_method("on_landmark_selected"):
				ws.on_landmark_selected(data, index))
	## And an icon glyph (2026-09-27), the same fan-out; emitted after
	## `landmark_selected` for the same click.
	## **Edit-from-context: an icon is a selection kind now** (so its note shows in the Context panel's Note tab):
	## when the same click hit no settlement and no landmark (the selection is empty), the icon is selected by its
	## engine index. A click that also hit a settlement or landmark keeps that selection and the dock's direct icon
	## view, the shipped behaviour (the landmark handler above does the same).
	viewport.icon_selected.connect(func(data, index):
		if data is Dictionary and index >= 0 and selection.is_empty():
			select("icon", index)
			return
		for ws in _workspaces:
			if ws.has_method("on_icon_selected"):
				ws.on_icon_selected(data, index))
	viewport.cursor_sampled.connect(func(gx, gy, valid):
		for ws in _workspaces:
			if ws.has_method("on_cursor_sampled"):
				ws.on_cursor_sampled(gx, gy, valid))
	## The Wildlife debug view's own click behaviour (the reference's
	## `showWildInfo`/`hideWildInfo` pair, HTML 9785-9791): while that view
	## is the one actually drawn, a map click picks the nearest ecoregion
	## marker and hands its roster to the right dock; a click that misses
	## every marker clears it back to Sample. Gated on `debug_view()` rather
	## than on a tool being armed, exactly as the reference gates on
	## `state.debug === 'wildlife'` -- so this adds no behaviour at all to
	## any other view, and no new tool to the rail.
	viewport.map_clicked.connect(func(gx, gy):
		if viewport.debug_view() != "wildlife":
			return
		if right_dock_ctrl.has_method("show_wildlife"):
			right_dock_ctrl.show_wildlife(bridge.wildlife_region_at(gx, gy)))
	## §9's layers button opens the canvas Layers popover (the reference's own
	## `#layersPopover`). It used to select the Cartography domain instead --
	## a stand-in for this, since that workspace's left dock is where the only
	## layer controls lived. Nothing it reached is gone: those toggles are
	## still on the rail, and the popover's own footer points at them.
	viewport.layers_button_pressed.connect(func(): layers_popover.open())
	viewport.map_clicked.connect(_on_map_clicked)
	viewport.view_mode_changed.connect(_on_view_mode_changed)
	viewport.map_dragged.connect(_on_map_dragged)
	viewport.map_released.connect(_on_map_released)
	context_broker = ContextBroker.new(self)
	viewport.overlay.set_context_pick_resolver(context_broker.engine_picks)
	## 3D-5: the 3D view's context request takes the same engine picks and the same broker, and its marks follow Measure.
	viewport.set_context_pick_3d(context_broker.engine_picks)
	viewport.set_armed_tool_source(func() -> String: return armed_tool)
	viewport.context_requested.connect(context_broker.resolve)
	## Ruling EO: on touch a tap on an element shows its Move / Rename / Note / Delete chips (the card's own rows
	## carrying a `tap` key); a long press still opens the full card. `element_chips.gd` has the whole story.
	element_chips = ElementChipsScript.new()
	viewport.add_child(element_chips)
	element_chips.set_anchors_preset(Control.PRESET_TOP_LEFT)
	viewport.overlay.map_clicked.connect(func(_gx: float, _gy: float) -> void: element_chips.hide_chips())
	viewport.overlay.element_tapped.connect(_on_element_tapped)
	viewport.overlay.element_clicked.connect(_on_element_clicked)
	viewport.overlay.set_pin_note_source(pin_note_state)
	tool_armed.connect(func(_id: String) -> void: element_chips.hide_chips())
	selection_changed.connect(func(cur: Dictionary) -> void:
		if cur.is_empty():
			element_chips.hide_chips())
	## CM-3's ring (`MAP_CONTEXT_SCOPE.md` §5, §6, §9.1): five plain
	## `Callable`s installed on the overlay, the same seam
	## `set_context_pick_resolver` above already uses. Q's own press/release
	## are keyboard, not mouse, so they are wired in `_unhandled_key_input`
	## below rather than here.
	viewport.overlay.set_ring_callbacks(
		context_broker.ring_press, context_broker.ring_pointer,
		context_broker.ring_release, context_broker.ring_click, context_broker.ring_is_open,
		## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1): the tablet's touch-hold, called
		## once `map_overlay.gd`'s own 500 ms timer fires.
		context_broker.ring_touch_open)
	## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1, Ruling AX F1): the phone's own hold
	## drops the sample pin and fires the same "sample" haptic pulse
	## `context_broker.gd::ring_touch_open()` already fires for the tablet's
	## equivalent moment (§7.1's table). `map_overlay.gd` stays ignorant of
	## `DccShell`/haptics -- exactly the reason every other pin/ring seam here
	## is a signal or a `Callable` rather than a direct call.
	viewport.overlay.sample_pin_dropped.connect(func(_gx: float, _gy: float) -> void:
		_haptic("sample"))


# -- Contextual chrome --------------------------------------------------------

## §4: the tool options bar "always reflects the active tool or workspace", and
## §10 says the timeline is "absent from generation and style screens --
## generation is not time-based". Both are functions of the active domain, so
## both are driven from one place rather than five workspaces each remembering.

## **REARM row A's memo** (verifier, 2026-09-12; fixed here 2026-09-13).
## `_select_domain()` (`dcc_shell.gd`) emits `workspace_changed` unconditionally
## on every call, including a bare re-entry that changes neither the domain nor
## its remembered mode -- a redundant `select_domain(id)` (Window ▸ Workspace,
## `phone_menu.gd::_go_civilization() (deleted by MS-4)`), a redundant `select_domain_mode(id,
## mode)` naming the mode already active, or a rail-node re-click on the node
## already lit. `_on_workspace_changed()` below has no other way to tell that
## apart from a genuine navigation -- `active_domain()`/`_domain_mode` have
## already been overwritten to the new call's values by the time this runs --
## so this file remembers what it last actually saw, itself.
var _last_workspace_domain := ""
## The `mode` argument of the last workspace change seen; with `_last_workspace_domain`, how re-entry is told from navigation.
var _last_workspace_mode := ""

## `workspace_changed` sink: rewrites everything that mirrors the active (domain,
## mode) -- tool-options row, rail foot, left-dock readout -- via `_workspace_panels`.
## Skips the writes that reflect the active tool when the call changed neither
## the pair nor the armed tool (`re_entry`); see the in-body comment.
## `DccShell._hold_dock_rebuilds()`: the right dock redraws once for a whole `workspace_changed` emit.
func _hold_dock_rebuilds(hold: bool) -> void:
	if right_dock_ctrl == null:
		return
	if hold:
		right_dock_ctrl.hold_rebuilds()
	else:
		right_dock_ctrl.release_rebuilds()


func _on_workspace_changed(id: String) -> void:
	## Was `id in ["civilization", "infrastructure"]` -- INFRA merged into
	## CIVIL 2026-08-20 (`dcc_shell.gd`'s `DOMAINS` doc comment), so the one
	## surviving id already covers both.
	##
	## **`re_entry`: this call changed neither the (domain, mode) pair nor the
	## armed tool** -- so every write below that exists to reflect "the active
	## tool or workspace" (this function's own header comment, the contract
	## this row was filed against) has nothing new to say, and the three
	## specific writes it gates would otherwise stomp whatever the ACTUAL
	## armed tool already painted there at arm time: Way/Route's own
	## `Commit / Discard` row (`infrastructure_workspace.gd`), the journey
	## planner's route picker and `rail_foot` reading "JOURNEY" (`_show()`,
	## `journey_planner_view.gd`), and (specifically for Journey, the one tool
	## that borrows it -- JP-13) the timeline band living in `timeline_row`.
	## `armed_tool != "inspect"` is required too: Inspect owns no row of its
	## own, so a mode change gated only on "(domain, mode) unchanged" must
	## still run the default while Inspect is armed, or Cartography's own
	## mode-named caption (below) would go stale the moment a mode changes
	## without the domain changing -- exactly the "CARTOGRAPHY · STYLE" bug
	## stage 2 already fixed once (this function's own comment on that arm).
	##
	## **A genuine navigation always has `re_entry == false`**, because
	## `_domain_mode[id]` is written before `_select_domain()` runs for every
	## real destination change (`select_domain_mode()`, `select_domain_
	## category()`'s derived mode, and `_on_rail_node_pressed()`'s own
	## disarm-to-"inspect" before it writes a different CIVIL node's mode) --
	## so this cannot suppress a genuine domain, mode or category change, only
	## a call that asked for exactly what was already on screen.
	var mode := active_mode(id)
	var re_entry := id == _last_workspace_domain and mode == _last_workspace_mode \
		and armed_tool != "inspect"
	_last_workspace_domain = id
	_last_workspace_mode = mode
	## PC-3 (CV-24): the strip is program scope -- WORLD, CIVIL and CARTO on the desktop and the tablet.
	## The PHONE keeps its shipped rule (CIVIL only): its strip is a different composition reached through
	## the phone menu, and `PC_SHELL_PROPOSAL.md` changes nothing on the phone.
	timeline_bar.visible = id == "civilization" or (not is_phone() and (id == "world" or id == "cartography"))
	## Only Journey ever borrows `timeline_row` (JP-13's own header) -- no
	## other tool has ever touched it -- so this one write is gated on that
	## specific tool rather than "any tool", unlike the two below.
	LagLog.step_begin("timeline_strip")
	if not (re_entry and armed_tool == "journey"):
		_fill_timeline_strip()
	LagLog.step_end()
	LagLog.step_begin("right_dock_contexts")
	right_dock_ctrl.hold_rebuilds()   ## three of these four calls are plain rebuilds of one state: one redraw below
	if id != "world":
		right_dock_ctrl.leave_sculpt_context()
		## Biome & Terrain Paint is a WORLD-only tool (`world_workspace.gd`'s own TOOLS
		## block), the same reason Sculpt is cleared on the line above.
		right_dock_ctrl.leave_paint_context()
	## `05-right-dock-and-bars.md` §1.9, GUI replacement stage 5:
	## `rdMode4()` rule 6, `domain==='CARTO' && tool==='inspect'`. A domain
	## switch alone fires no `tool_armed` of its own, so this is the half of
	## the rule `cartography_workspace.gd`'s own `_on_any_tool_armed` cannot
	## cover -- that file's own doc names the split. Gated on `armed_tool`
	## rather than firing unconditionally, so switching into CARTO mid-Measure
	## (say) does not steal the dock from the reading that tool is showing.
	if id == "cartography" and armed_tool == "inspect":
		right_dock_ctrl.show_stops()
	elif id != "cartography":
		right_dock_ctrl.leave_stops_context()
	right_dock_ctrl.release_rebuilds()
	LagLog.step_end()
	LagLog.step_begin("tool_options")
	if not re_entry:
		match id:
			"world": _tool_options_generate()
			## CARTO absorbed RENDER's one subject (terrain appearance) the same
			## pass; that subject is bound as of the map-coloration pass, so this
			## caption no longer claims it is not.
			## **The second half of the caption is the MODE, not a fixed word.**
			## It read "CARTOGRAPHY · STYLE" unconditionally until stage 2, which
			## was true while CARTO had one destination and became a plain
			## contradiction the moment it had four: the bar said STYLE over an open
			## Labels panel with the rail's `Labels` node lit and the rail foot
			## reading LABELS. Three surfaces agreeing and one disagreeing is worse
			## than four saying nothing. `_tool_options_*` is otherwise stage 5's
			## rewrite; this is the one word of it stage 2 is obliged to fix,
			## because stage 2 is what made it wrong. (This comment used to say the
			## whole of stage 5 was blocked on the prototype's truncated `tbLabel`
			## -- that blocker was cleared the same day the plan was written; see
			## `05-right-dock-and-bars.md` §0.)
			##
			## **Stage 3 (Lane GATE, 2026-09-13): this is no longer the only writer
			## of that caption.** `cartography_workspace.gd::_on_any_tool_armed`
			## reaches for this same idle default whenever Inspect or Region arms
			## while Cartography is already the active domain -- a transition
			## `_on_workspace_changed` never sees, since arming a tool fires no
			## `workspace_changed` of its own. (Measure's arm reaches that same
			## branch too, but `tool_bar.gd::DccToolBar` claims the row right back
			## for its own Sculpt/Paint/Measure toolbar through a separate
			## listener, so nothing about Measure's own chrome turns on this
			## caption either way.) That file used to carry a SECOND copy of this
			## string, hardcoded, because this function was off-limits to it at
			## the time (`_show_style_tool_options()`'s own comment) -- so arming
			## Region over an open Labels panel painted "CARTOGRAPHY · STYLE"
			## again, the exact bug this comment already describes fixing once.
			## `_tool_options_cartography_default()` below is now the one place
			## either caller reaches for this row, so the two call sites cannot
			## go back out of sync the way the string literal did.
			"cartography": _tool_options_cartography_default()
			## Settlement/POI/Territory (civ_tools_bridge.rs) and Way/Route/Measure/
			## Region (infra_tools_bridge.rs) are bound and tested as of 2026-08-19,
			## and §4.5's TOOLS block that arms them now exists (since 2026-09-23 in
			## the top palette bar off the phone -- `_install_tool_palette_bar()`;
			## on a phone still in this dock)
			## (`civilization_workspace.gd`'s own `_build_tools()`, which composes
			## `infrastructure_workspace.gd`'s Way/Route buttons into the same row
			## since the 2026-08-20 domain merge). The earlier wording here claimed
			## the palette "is not built yet" and was stale the moment that file
			## shipped -- it says so in its own comments. These strings are only the
			## idle default a domain switch lands on; each workspace reclaims the bar
			## with its own richer row the moment one of its tools arms.
			"civilization": _tool_options_simple("CIVIL · INSPECT",
				## POI is not offered: it has no engine call (`civ_tools_bridge.rs`).
				"Settlement, Territory, Way and Route tools are armed from the tool bar above.")
		_refresh_rail_foot()
	LagLog.step_end()
	## The collapsed left dock's line, from whichever dock is now in the frame.
	## `WorldWorkspace` was the shell's only writer of it until 2026-09-05, so
	## collapsing in CIVIL or CARTO showed WORLD's last word -- see
	## `Workspace.push_dock_readout()`, which every domain now answers.
	## Dispatched off `_workspace_panels`, `_select_domain()`'s own map, rather
	## than a `match` here that would have to be extended with each domain.
	var panel: Control = _workspace_panels.get(id)
	LagLog.step_begin("dock_readout")
	if panel != null and panel.has_method("push_dock_readout"):
		panel.call("push_dock_readout")
	LagLog.step_end()

## Appends a small mono context label (e.g. "CIVIL · INSPECT") in colour token
## `token` to a tool-options `row`.
func _tool_options_label(row: Control, text: String, token: String) -> void:
	row.add_child(DccTheme.mono_label(text, token, DccTheme.FS_SMALL, 2, true))

# -- §10 The timeline strip -------------------------------------------------
#
# **What this replaces, and why the old reason is gone rather than argued
# with.** Until 2026-08-31 this strip held a `TIMELINE` label, a clipped
# sentence and an `Open Timeline` button that pressed the CIVIL Politics
# accordion. The reason given was `TIMELINE_SCOPE.md` §4's "default to your own
# dedicated panel rather than risking the wrong shell region", plus the
# observation that "one fixed-height row" could not hold a year-pill list, an
# add-year field and three filter checkboxes. That was true, and it predates the
# specification this now builds: `01-frame-and-tokens.md` §3.7 and
# `05-right-dock-and-bars.md` §4.2 author the strip in full, and the strip they
# author is **not** the dock's panel moved down here. It is a transport, a
# speed pill group, a state readout, six layer toggles, a scrub track and a
# footer -- and the container is explicitly *auto height*, not one fixed row.
# So the old reason is not overruled; the thing it declined is still in the
# dock, and this is a different control.
#
# **One cursor.** The year lives in `DccShell`'s §10a block, which reads and
# writes the engine's `CivData::year` through `civ_goto_year()`. The CIVIL
# dock's year pills are the first view of it, this strip is the second and the
# phone sim strip is the third. Nothing here caches a year.
#
# **Collapsed and expanded.** §3.7 gives both forms; `tlOpen` defaults to
# `false`, so the strip opens collapsed -- `TIMELINE · {year} · ▴ expand` --
# and the whole row is the expand target. `Window ▸ Timeline` still toggles the
# region itself, which is a different question and stays where it was.
#
# **`timeline_row` is shared.** `journey_planner_view.gd` takes this same row
# over while the Journey tool is armed (JP-13) and empties it again on disarm.
# `arm_tool()` refills it after the `tool_armed` emit that ran that disarm, so
# the borrow is one-sided and the strip comes back rather than leaving the
# region blank for the rest of the session. `_repaint_timeline()`'s rebuild
# guard is the second line of defence for the same case, and it tests the row's
# child count because the handles this file holds survive the planner emptying
# the row underneath them.

## `tlOpen` (§4.3), false by default.
var _tl_expanded := false

## **Held so the cursor moving does not rebuild the row.** A full rebuild on
## every `timeline_changed` is what this file did first, and it broke the one
## control that emits the signal continuously: the scrub track queue-freed
## itself out from under a drag on the first motion event, so a drag moved the
## year exactly once and then died. `_repaint_timeline()` writes these instead,
## and only falls back to a rebuild when they are gone -- which is the normal
## state whenever the journey planner has taken `timeline_row` over.
var _tl_year_labels: Array[Label] = []
## Timeline state word label (`tl_state_text()`, or `no world`).
var _tl_state_label: Label
## The timeline's play/pause button.
var _tl_play_button: Button
var _tl_fwd_button: Button                ## Dead at the top of the track, with `_tl_play_button`.
var _tl_speed_segments: Dictionary = {}   ## multiplier -> Button
## The scrub track control; the playhead `_tl_head` is positioned within it.
var _tl_track: Control
## The playhead, a 2 x 13 px `ColorRect` placed along `_tl_track`.
var _tl_head: ColorRect
## The phone's TIMELINE button; its text carries the year label.
var _tl_phone_button: Button
## `Timeline.dc.html` rows 2-3, 2026-09-05. The scrub track's marks, the word
## beside the year and the clause after it, the drag bubble, and the two range
## literals that lift when the cursor is standing on one.
var _tl_status_labels: Array[Label] = []  ## `recorded` / `between` / `no years recorded` / `scrubbing`.
var _tl_detail_label: Label               ## The clause after the word; hidden when there is none.
var _tl_detail_dot: Label                 ## Its separator, hidden with it.
var _tl_count_row: HBoxContainer          ## `42 present · +3 −1 since 340 AD`; recorded years only.
var _tl_count_parts: Dictionary = {}      ## Its five labels, by name -- three inks, so three Labels.
var _tl_bubble: Label                     ## Rides the playhead, and only during a drag.
## The `YEAR TL_YEAR_MIN` range literal at the start of the track.
var _tl_min_label: Label
## The `YEAR TL_YEAR_MAX` range literal at the end of the track.
var _tl_max_label: Label
var _tl_end_hint: Label                   ## `step back or drag to resume`, row 1, end of track only.
## The tablet's collapsed strip target height in px (Ruling FO item 5; the 44 px touch floor). The bar is this plus its 1 px rule.
const TABLET_STRIP_TARGET := 44
## PC-3 leftover: the collapsed line's year slider, or null (expanded, phone).
var _tl_collapsed_slider: HSlider
var _tl_collapsed_dot: Label              ## Board B's `·`; hidden with the word it separates.
## True between a press on the scrub track and the release that ends it. Drives
## the bubble and the `scrubbing` word, and nothing else -- the cursor itself is
## written on every motion event exactly as it was before.
var _tl_scrubbing := false
## Everything `DccShell.tl_available()` gates -- the three transport squares,
## the three speed pills and the scrub track. **Not** the six layer toggles:
## those are a persisted shell preference with no engine behind them either way,
## so whether a world exists makes them neither more nor less real.
var _tl_transport: Array[Control] = []
## Row 3b (SP-2): the day slider and the `YYYY-MM-DD` beside it.
var _tl_day_slider: HSlider
## The `YYYY-MM-DD` label beside the day slider; `—` without a live timeline.
var _tl_date_label: Label

## (Re)builds the timeline strip's contents inside `timeline_row`: clears the row,
## resets every cached `_tl_*` widget reference (they would otherwise dangle on
## freed nodes), then builds the phone, expanded or collapsed composition. Does
## nothing while the strip is hidden. Idempotent; `arm_tool()` also calls it to
## hand the row back after the Journey tool borrowed it.
func _fill_timeline_strip() -> void:
	if timeline_row == null:
		return
	## Ruling KA R1: a press inside the More popup (Record year, a filter, a layer) rebuilds the strip and so frees the popup
	## the press was made in; it is reopened below, so the menu a user is working in does not vanish under them.
	var more_was_open := is_instance_valid(_tl_more_pop) and _tl_more_pop.visible
	for c in timeline_row.get_children():
		timeline_row.remove_child(c)
		c.queue_free()
	if not timeline_bar.visible:
		return
	## Connected once, on the first fill: `timeline_changed` is emitted by every
	## control in every view of the cursor, and this is the desktop view's
	## repaint. `CONNECT_REFERENCE_COUNTED` is not used -- a plain guard is
	## cheaper and says what it means.
	if not timeline_changed.is_connected(_repaint_timeline):
		timeline_changed.connect(_repaint_timeline)
	## PC-3: the records (pills, filters, conflicts) and the selection's chronos change without the year
	## moving, so the expanded rows listen for those too -- deferred and coalesced, see `_queue_tl_rows()`.
	if not timeline_records_changed.is_connected(_queue_tl_rows):
		timeline_records_changed.connect(_queue_tl_rows)
	if not selection_changed.is_connected(_on_tl_selection_changed):
		selection_changed.connect(_on_tl_selection_changed)
	_tl_year_labels = []
	_tl_state_label = null
	_tl_play_button = null
	_tl_fwd_button = null
	_tl_speed_segments = {}
	_tl_track = null
	_tl_head = null
	_tl_phone_button = null
	_tl_transport = []
	_tl_collapsed_dot = null
	_tl_collapsed_slider = null
	_tl_status_labels = []
	_tl_detail_label = null
	_tl_detail_dot = null
	_tl_count_row = null
	_tl_count_parts = {}
	_tl_bubble = null
	_tl_min_label = null
	_tl_max_label = null
	_tl_end_hint = null
	_tl_day_slider = null
	_tl_date_label = null
	_tl_more_pop = null
	_tl_more_scroll = null
	_tl_more_box = null
	_tl_more_btn = null
	_tl_layer_pills = {}
	_tl_chronos = tl_selection_events() if (_tl_expanded and not is_phone()) else []
	## A rebuild ends any drag: the `Control` that was receiving the motion
	## events is on its way out of the tree, so its release never arrives.
	_tl_scrubbing = false
	if is_phone():
		_fill_phone_timeline_row()
		return
	if _tl_expanded:
		_build_timeline_expanded()
		if more_was_open:
			_tl_open_more.call_deferred()
	else:
		_build_timeline_collapsed()

## §4.1: `TIMELINE` (`--m2` mono, `.16em`, `var(--faint)`) · `{{ tlYearLabel }}`
## (`--m1`, `var(--sec)`) · spacer · `▴ expand` (`--m2`, `var(--faint)`), and
## "the whole strip is clickable → `hTlExpand`".
func _build_timeline_collapsed() -> void:
	## §3.7's collapsed box, in the two numbers `_build_timeline()` leaves to
	## its fillers: `height:calc(var(--sbH) - 2px)` and `padding:0 var(--pad)`.
	##
	## **Measured before this line existed** (2026-09-05, `_tlheight_probe.gd`,
	## windowed, four densities): the strip came out **17 px** in all three
	## pointer/touch legs -- 1 px of top rule plus this container's 8+8 -- while
	## `hit` reported a (0,0) minimum, so the row measured **0 px tall** and the
	## three labels inside it drew 14 px (19 px on touch) of type out of it and
	## over the bar's own bottom edge. Against
	## `role_px("h_status")` the spec is **24 px pointer / 34 px touch**. The
	## fix is both numbers together: the height alone would have left 8+8 of
	## padding and 7 px for 14 px of type.
	##
	## The phone strip is a different composition (`_fill_phone_timeline_row()`,
	## measured 65 px) and §3.7 does not describe it -- it restores the expanded
	## box for itself rather than being folded in here.
	## Ruling FO item 5 (2026-11-16): the TABLET's collapsed strip is 44 px of touch target (`TABLET_STRIP_TARGET`) under
	## its 1 px top rule, so 45 px of bar, and carries the same year slider as the desktop. `h_status` (34 touch)
	## was under the 44 px floor, which is why the slider was desktop-only until now.
	set_timeline_metrics(0, TABLET_STRIP_TARGET + 1 if DccTheme.is_tablet() else DccTheme.role_px("h_status") - 2)
	var hit := Button.new()
	hit.flat = false
	hit.focus_mode = Control.FOCUS_NONE
	hit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hit.tooltip_text = "Expand the timeline: play, speed and the years."
	hit.add_theme_stylebox_override("normal", DccTheme.empty())
	hit.add_theme_stylebox_override("focus", DccTheme.empty())
	hit.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("line_soft")))
	hit.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("line_soft")))
	hit.pressed.connect(func():
		_tl_expanded = true
		_fill_timeline_strip())
	timeline_row.add_child(hit)

	var row := HBoxContainer.new()
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_theme_constant_override("separation", 12)
	row.add_child(DccTheme.mono_label("TIMELINE", "text_faint", DccTheme.role_px("fs_timeline"), 2))
	var year_lbl := DccTheme.mono_label(
		_tl_year_label() if tl_available() else "no world", "text_secondary",
		DccTheme.role_px("fs_timeline"), 0)
	_tl_year_labels.append(year_lbl)
	row.add_child(year_lbl)
	## `Timeline.dc.html` board B's one addition to §4.1's four slots, and the
	## board states its own cost: a fifth thing to read on a 24 px strip. It
	## earns the width because it is the single fact that decides whether the
	## map under the strip will change when you scrub -- a set-membership test
	## against `tl_recorded_years()`, no per-frame engine call and no new
	## binding. Board A (no world) draws neither, so both are hidden by
	## `_repaint_timeline()` rather than built conditionally: the collapsed
	## strip is not rebuilt when a world appears.
	##
	## `--faint` here and `--acc` in the expanded row 3 is the two boards'
	## own pair of literals, not one value drifting -- collapsed, the word is
	## an annotation on a status strip; expanded, it is the subject of the row.
	var dot := DccTheme.mono_label("·", "text_ghost", DccTheme.role_px("fs_timeline"), 0)
	row.add_child(dot)
	var status := DccTheme.mono_label("", "text_faint", DccTheme.role_px("fs_timeline"), 0)
	_tl_status_labels.append(status)
	row.add_child(status)
	_tl_collapsed_dot = dot
	## **The click-through fix (PC-3; the fault PC-2's probe found).** `DccTheme.spacer()` is a bare Control
	## whose mouse filter defaults to STOP, so it swallowed the press everywhere except over the words and
	## the strip, documented as "the whole strip clickable" (section 4.1, `hTlExpand`), expanded only when
	## the click landed on a label. IGNORE hands the press to `hit` beneath, across the full width.
	var gap := DccTheme.spacer()
	gap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(gap)
	## **The collapsed line's slider (PC-3 leftover, `PC_SHELL_PROPOSAL.md` 3.2 "Collapsed", CV-24), right-aligned, with a clear margin before the expand word.** One year
	## slider across the strip's range, so the year moves without expanding. It writes through the one writer
	## (`tl_set_year`) and is repainted by `_repaint_timeline()` (`set_value_no_signal`), so it never fires its
	## own change. **Desktop and tablet** (Ruling FO item 5 lifted the old desktop-only
	## departure by making the tablet's strip `TABLET_STRIP_TARGET` px high); the phone has its own strip. It is RIGHT-aligned (after the spacer) with a clear 64 px margin before the
	## expand word, for two measured reasons: left of the spacer it moved sideways whenever the year or state words
	## changed width, so a drag lost the slider under the pointer (the strip rebuilt as an expand); and at the very end it
	## took the press `_pc3strip_probe` makes at 95 percent of the strip's width, which must expand it (the whole strip
	## is one button). The slider takes presses itself (it is a child of that button, and a press on it must not expand
	## the strip); the margin is a spacer that hands its press to the button beneath.
	if true:
		var cs := HSlider.new()
		cs.name = "TimelineCollapsedSlider"
		cs.step = 1
		## Tablet: wide enough for a thumb and the full 44 px of the strip's target, so the slider itself meets the floor.
		cs.custom_minimum_size = Vector2(300, TABLET_STRIP_TARGET) if DccTheme.is_tablet() else Vector2(180, 0)
		cs.size_flags_vertical = Control.SIZE_FILL if DccTheme.is_tablet() else Control.SIZE_SHRINK_CENTER
		cs.focus_mode = Control.FOCUS_NONE
		cs.mouse_filter = Control.MOUSE_FILTER_STOP
		cs.tooltip_text = "Move the year cursor without expanding the strip. Drag, or press to jump."
		_tl_sync_collapsed_slider(cs)
		cs.value_changed.connect(func(v: float) -> void: tl_set_year(int(v)))
		_tl_collapsed_slider = cs
		_tl_transport.append(cs)
		row.add_child(cs)
		## A plain Control, not `DccTheme.spacer()`: that one EXPANDS, and two expanding spacers split the free width, which put the
		## slider in the middle of the strip (found by `_pc3strip_probe`'s 50 percent press).
		var margin := Control.new()
		margin.custom_minimum_size.x = 64
		margin.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(margin)
	## `▴` U+25B4 -- not in `DccIcons.SYMBOLS`, and the table is not this
	## file's to extend. Same `SystemFont` fallback as every other missing mark.
	row.add_child(DccTheme.mono_label("\u25b4 expand", "text_faint",
		DccTheme.role_px("fs_timeline"), 0))
	hit.add_child(row)
	row.set_anchors_preset(Control.PRESET_FULL_RECT)
	## `row` is anchored, not laid out, so its Labels stretch to the strip's
	## full height and a `Label` defaults to top-aligned text -- which put 14 px
	## of type at the top of a 23 px box the moment the box became tall enough
	## to notice. Centred here rather than at each `mono_label` call, so the
	## spacer between them is skipped without a special case.
	for c in row.get_children():
		if c is Label:
			(c as Label).vertical_alignment = VERTICAL_ALIGNMENT_CENTER

## PC-3 leftover. Sets the collapsed slider's range to the strip's range (`tl_range()`, from the world) and its
## value to the cursor's year, clamped into it (an exact write outside the range pins to the end, as the
## expanded track does), without firing `value_changed`. Assigning `min_value`/`max_value` itself clamps the slider's
## stale value and emits `value_changed`, which `tl_set_year` would take as a drag (the year snapped 300 -> 100), so
## signals are blocked around the range change; the value is then written with `set_value_no_signal`.
func _tl_sync_collapsed_slider(sl: HSlider) -> void:
	var rng := tl_range()
	sl.set_block_signals(true)
	sl.min_value = float(rng["min"])
	sl.max_value = float(rng["max"])
	sl.set_block_signals(false)
	sl.set_value_no_signal(clampf(float(tl_year()), sl.min_value, sl.max_value))

## §4.2's three rows, plus a fourth this build owes the reader -- see
## `_build_timeline_layers()`.
const ChronosItemsScript := preload("res://shell/chronos_items.gd")

## Builds the expanded timeline box (desktop and tablet): ONE slim row (Ruling KA R1) with play, step back and step forward,
## the speed pills (floored at the transport tier's height), the state word, the year and where the cursor stands, the scrub
## track and the More button, then the ladder, which is the strip's body. What older builds drew as four more rows (recorded
## years and filters, the range and readout, DATE, EVENTS, the layer pills and their footnote) is in the More popup
## (`_build_timeline_more`). It restores the vertical padding the collapsed form removes on the same container. The play and
## forward squares are held in fields so the repaint can disable them with a reason.
func _build_timeline_expanded() -> void:
	## §3.7's expanded box: `padding:8px var(--pad)` and **auto height**. Both
	## are restores -- the collapsed form above pins a height and drops the
	## vertical padding on the same shared container, and this is the other side
	## of that pair, not a new decision.
	set_timeline_metrics(8, 0)
	var col := VBoxContainer.new()
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_theme_constant_override("separation", 6)
	timeline_row.add_child(col)

	# Row 1 -- transport.
	var t := HBoxContainer.new()
	t.add_theme_constant_override("separation", 10)
	col.add_child(t)

	_tl_play_button = _tl_square(t, DccIcons.SYMBOLS["play"], "accent", tl_toggle_play)
	## `◀` U+25C0. `SYMBOLS` carries `play` (`▶`) and no left-pointing twin;
	## the table is not this file's to extend, so the literal stands beside it.
	var back := _tl_square(t, "\u25c0", "text_secondary", func(): tl_step(-1))
	back.tooltip_text = "Step the year cursor back by the selected speed."
	var fwd := _tl_square(t, DccIcons.SYMBOLS["play"], "text_secondary", func(): tl_step(1))
	fwd.tooltip_text = "Step the year cursor forward by the selected speed."
	## Held for board F: at 1200 this square and the play square are the two
	## controls with nothing behind them, and `_repaint_timeline()` draws both
	## dead with the reason. Step *back* stays live -- it is the way out.
	_tl_fwd_button = fwd

	## The speed pill group. `DccWidgets.segment()`/`set_segment_on()` is this
	## shell's own lit-one-of-a-set control, so the group reads like every other
	## segmented row rather than like a second vocabulary invented here.
	##
	## **Floored here, because `segment()` applies the wrong tier to this one
	## group.** `segment()` is §57's tier B and sets `role_px("chip_min_h")`
	## (`[0, 34]`) -- correct for a mode chip, and `ROLE`'s own comment on
	## `btn_min_h` names the tier-A set as *"Commit/discard, transport,
	## **speed**"*. So the speed pills are tier A by the table's own words and
	## were being built at tier B. Corrected at the call site rather than in
	## `segment()`, which dozens of real mode chips share.
	##
	## **They drew 44 anyway, and that is the reason this is worth writing
	## down rather than leaving alone.** `_tlfloor_probe.gd --tablet` measured
	## every pill at 44.0 px before this floor existed: an `HBoxContainer`
	## stretches its children to the row's height, and the row is 44 because
	## `_tl_square()` floors the three transport squares. The drawn height was
	## therefore borrowed from a *sibling* -- shrink or remove the transport and
	## all three pills silently drop to 34 with nothing failing. The declared
	## floor is now the same 44 the row draws.
	for mult in TL_SPEEDS:
		var seg := DccWidgets.segment(t, "×%d" % mult, tl_set_speed.bind(mult))
		seg.custom_minimum_size.y = maxf(seg.custom_minimum_size.y,
			float(DccTheme.role_px("btn_min_h")))
		seg.tooltip_text = ("How far the year cursor moves per step, and per 600 ms of "
			+ "playback: %d year%s." % [mult, "" if mult == 1 else "s"])
		_tl_speed_segments[mult] = seg
		_tl_transport.append(seg)

	_tl_state_label = DccTheme.mono_label("", "accent", DccTheme.role_px("fs_timeline"), 0)
	t.add_child(_tl_state_label)
	## Board F's way out of the end of the track, and **not where F draws it.**
	## F puts it hard right, after the `flex:1` -- but F draws no layer toggles,
	## so its right half is empty and C's is six pills and a chevron. The hint
	## is a clause on `tlState` ("end of track" says the transport is stopped;
	## this says how to restart it), so it sits beside the string it explains
	## rather than fighting the toggles for an edge that is already taken.
	##
	## **What it costs, measured rather than waved at** (`_tlscrub_probe.gd`
	## §5, 1920x1080 pointer, dark): row 1's combined minimum x goes **771 →
	## 963** while the hint is up, and it is only up at year 1200. Order within
	## the row does not change that total -- an `HBoxContainer`'s minimum is the
	## sum of its children whichever end the label is at -- so this placement
	## costs exactly what F's would; what it buys is that the string sits next
	## to the one it explains.
	_tl_end_hint = DccTheme.mono_label("step back or drag to resume", "text_ghost",
		DccTheme.FS_MICRO, 0)
	_tl_end_hint.visible = false
	t.add_child(_tl_end_hint)
	## Ruling KA R1 (2026-12-12): the slim row. What used to be four more rows above the ladder (recorded years and
	## filters, the second year track and its readout, DATE, EVENTS, the six layer pills and their footnote) is folded
	## here: the cursor's year and where it stands, the scrub track (the old second track, now the row's own) and a
	## `More` button whose popup holds everything else, **removed nothing** (`_build_timeline_more`). The ladder below
	## is the strip's body, as in the mockup (`design/timeline-designs-2026-11-22/timeline_designs.html`, option C).
	t.name = "TimelineSlim"
	t.add_child(_tl_slim_readout())
	var scrub := _build_timeline_scrub()
	## The track takes the row's slack; 140 px is the floor below which a 4-digit year cannot be told from its
	## neighbour on a 1366 px window (a labelled judgement, the old track was 700 px of the same strip).
	scrub.custom_minimum_size.x = 140.0
	t.add_child(scrub)
	_tl_more_btn = DccWidgets.segment(t, "More \u25b4", _tl_toggle_more)
	_tl_more_btn.name = "TimelineMoreButton"
	_tl_more_btn.tooltip_text = ("The rest of the timeline's controls: the recorded years and Record year, the three "
		+ "filters, the day, the conflicts list, the year range and the six simulation layers.")
	## `⌄` collapse, `color:var(--faint)`, `padding:0 4px`.
	var collapse := DccWidgets.text_button(t, DccIcons.SYMBOLS["chevron"], func():
		_tl_expanded = false
		_fill_timeline_strip())
	collapse.tooltip_text = "Collapse the timeline back to one row."
	## **The narrowest target on the row, and the floor that reaches every other
	## one misses it.** `text_button()` is borderless and sized by its own text,
	## so a one-glyph `⌄` at `FS_MICRO` measures **7 px wide**: measured at both
	## pointer and tablet by `_tlfloor_probe.gd` (7.0 x 24.0 px DESKTOP, 7.0 x
	## 44.0 px TABLET before this line). The height was never the problem -- the
	## `HBoxContainer` stretches it to the transport's 44 -- and the width is
	## about a fifth of the floor.
	##
	## `text_button()` carries a tap floor of its own and it is `is_phone()`
	## only, which is right where it is: it is the *phone* factory's floor
	## (`PHONE_TAP_MIN * phone_scale`), and the phone never builds this row.
	## Tablet has no equivalent -- `DccShell.tablet_fit()` is only ever called
	## on `tool_options_row` -- so the floor is applied here, the same way and
	## for the same reason `_tl_square()` applies it to the transport.
	var chev_floor := float(DccTheme.role_px("btn_min_h"))
	collapse.custom_minimum_size.x = maxf(collapse.custom_minimum_size.x, chev_floor)
	collapse.custom_minimum_size.y = maxf(collapse.custom_minimum_size.y, chev_floor)
	## The row is as tall as its tallest control (the 44 px squares on touch), so a bare `Label` would stand at the top of it.
	for c in t.get_children():
		if c is Label:
			(c as Label).vertical_alignment = VERTICAL_ALIGNMENT_CENTER

	# The ladder (Ruling GD/GE/GT): the consolidated timeline items, their filters and the passive vault badge. It is
	# the strip's body since Ruling KA; the rows that stood above it live in the More popup built below.
	col.add_child(ChronosItemsScript.new().setup(self, false))
	_build_timeline_more(col)

	## The transport, the lit speed and the state string are all "current
	## state", so they are written by the same function that will write them
	## again on the next `timeline_changed` rather than a second time here.
	_repaint_timeline()

## The slim row's readout (Ruling KA R1): the cursor's year and the one word for where it stands (`recorded`, `between`,
## `scrubbing`, `no years recorded`), the two parts of row 3's old readout that fit a row. Their clauses (the counts of a
## recorded year, "territory holds at ...") stay in the More popup's readout (`_build_timeline_readout`), which the repaint
## writes through the same arrays (`_tl_year_labels`, `_tl_status_labels`). Must never print a year or a state of its
## own: it only creates the two labels the one repaint writes.
func _tl_slim_readout() -> Control:
	var box := HBoxContainer.new()
	box.add_theme_constant_override("separation", 8)
	var year := DccTheme.mono_label(_tl_year_label(), "text_secondary", DccTheme.role_px("fs_timeline"), 0)
	_tl_year_labels.append(year)
	box.add_child(year)
	var word := DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 0)
	_tl_status_labels.append(word)
	box.add_child(word)
	for c in box.get_children():
		(c as Label).vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	return box

## The More popup's widest width in px (a labelled judgement: three wrapped rows of the recorded-year pills and the filters
## at 1600 px read as two lines here, and the popup stays one hand's reach from its button). Clamped to the window.
const TL_MORE_W := 820
## The popup that holds what Ruling KA R1 folded out of the strip, its scroll and its button; null when the strip is
## collapsed or on the phone (the phone's own popup is `DccShell._phone_sim_more`).
var _tl_more_pop: PopupPanel
var _tl_more_scroll: ScrollContainer
var _tl_more_box: VBoxContainer
var _tl_more_btn: Button
## The six layer pills by id, so the repaint can light the one a press turned on or off (the pills were lit at build only;
## a toggle was written to the config and the pill kept its old look until the strip was rebuilt).
var _tl_layer_pills: Dictionary = {}

## Builds the More popup (Ruling KA R1): the rows that stood above the ladder, in the order a reader needs them, each built
## by the function that always built it, so every control, tooltip, name and repaint hook is the old one. The popup is a
## child of the strip's column (freed and rebuilt with it; `_fill_timeline_strip` reopens it when it was open, because a
## press on Record year or a filter pill rebuilds the strip) and starts hidden.
## Order: the six layers and their footnote, the recorded years with Record year and the filters, DATE, EVENTS, the year range.
## Must never hold a second copy of a control: each exists once, here.
func _build_timeline_more(host: Node) -> void:
	var pop := PopupPanel.new()
	pop.name = "TimelineMore"
	pop.add_theme_stylebox_override("panel", DccTheme.panel("panel", {"left": 1, "right": 1, "top": 1, "bottom": 1}))
	var scroll := ScrollContainer.new()
	scroll.name = "TimelineMoreScroll"
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	pop.add_child(scroll)
	var pad := MarginContainer.new()
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for side in ["left", "right", "top", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, 10)
	scroll.add_child(pad)
	var box := VBoxContainer.new()
	box.name = "TimelineMoreBody"
	box.add_theme_constant_override("separation", 10)
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(box)
	# Layers and the note they owe the reader (`BUILD_ANSWERS.md` section 3: it must sit on the timeline).
	var layers := HFlowContainer.new()
	layers.name = "TimelineLayers"
	layers.add_theme_constant_override("h_separation", 6)
	layers.add_theme_constant_override("v_separation", 4)
	layers.add_child(DccTheme.mono_label("LAYERS", "text_ghost", DccTheme.role_px("fs_timeline"), 2))
	_build_timeline_layers(layers)
	box.add_child(layers)
	var note := DccTheme.mono_label("Simulation layers \u2014 %s." % TL_LAYER_NOTE, "text_ghost", DccTheme.FS_MICRO, 0)
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	box.add_child(note)
	# Row 1b: the recorded years, + Record year and the three filters (PC-3).
	box.add_child(_build_timeline_records())
	# Row 3b: the cursor's day.
	box.add_child(_build_timeline_day_row())
	# Row 3c: the events list (conflicts), capped like the pills.
	box.add_child(_build_timeline_events())
	# Row 3: the track's range, the old second track's scale line and its full readout.
	var foot := HBoxContainer.new()
	foot.name = "TimelineRange"
	_tl_min_label = DccTheme.mono_label(_tl_range_text(false), "text_ghost", DccTheme.role_px("fs_timeline"), 0)
	foot.add_child(_tl_min_label)
	foot.add_child(DccTheme.spacer())
	foot.add_child(_build_timeline_readout())
	foot.add_child(DccTheme.spacer())
	_tl_max_label = DccTheme.mono_label(_tl_range_text(true), "text_ghost", DccTheme.role_px("fs_timeline"), 0)
	foot.add_child(_tl_max_label)
	box.add_child(foot)
	_tl_more_pop = pop
	_tl_more_scroll = scroll
	_tl_more_box = box
	host.add_child(pop)

## The More button's press: closes the popup when it is open, opens it otherwise.
func _tl_toggle_more() -> void:
	if is_instance_valid(_tl_more_pop) and _tl_more_pop.visible:
		_tl_more_pop.hide()
	else:
		_tl_open_more()

## Opens the More popup above its button (the strip is the bottom bar; `DccWidgets.popup_anchored` flips it below where
## there is no room above). It is first shown at its widest and tallest, and sized to its content two frames later, because
## the flow rows wrap to the width the window gives them and their height is unknown until they have been laid out.
## Must never leave the popup larger than the window: its height is capped at 70 % of the visible area and it scrolls.
func _tl_open_more() -> void:
	if not is_instance_valid(_tl_more_pop) or not is_instance_valid(_tl_more_btn) or not _tl_more_btn.is_inside_tree():
		return
	var vis := get_tree().root.get_visible_rect()
	var w := mini(TL_MORE_W, int(vis.size.x) - 16)
	var cap := int(vis.size.y * 0.7)
	var anchor := Rect2i(Vector2i(_tl_more_btn.global_position), Vector2i(_tl_more_btn.size))
	var x := clampi(anchor.end.x - w, 8, int(vis.size.x) - w - 8)
	_tl_more_scroll.custom_minimum_size = Vector2(0, 0)
	_tl_more_pop.popup(Rect2i(x, maxi(8, anchor.position.y - 4 - cap), w, cap))
	await get_tree().process_frame
	await get_tree().process_frame
	if not is_instance_valid(_tl_more_pop) or not _tl_more_pop.visible:
		return
	var h := mini(int(_tl_more_box.get_combined_minimum_size().y) + 22, cap)
	_tl_more_pop.size = Vector2i(w, h)
	## The box's minimum is read before the wrapped rows and the footnote have taken their final height, so it can run a few
	## px short (the first frame showed the last row cut and a scrollbar). The scroll knows what is left over: grow by it.
	await get_tree().process_frame
	if not is_instance_valid(_tl_more_pop) or not _tl_more_pop.visible:
		return
	var vb := _tl_more_scroll.get_v_scroll_bar()
	h = mini(h + maxi(0, int(ceil(vb.max_value - vb.page))), cap)
	_tl_more_pop.size = Vector2i(w, h)
	var y := anchor.position.y - 4 - h
	if y < 8:
		y = mini(anchor.end.y + 4, int(vis.size.y) - 8 - h)
	_tl_more_pop.position = Vector2i(x, maxi(8, y))

## The CIVIL workspace, which owns the Timeline's recorded years and the three filters' flags, or null.
## The strip reads and writes those through it (`tl_filter`, `tl_set_filter`, `tl_record_year`,
## `tl_go_recorded`) and keeps no copy: one definition, two surfaces (PC-3).
func _civ_workspace() -> Node:
	for ws in _workspaces:
		if ws.has_method("tl_record_year"):
			return ws
	return null

## At most this many recorded-year pills are drawn on the strip (the ones nearest the cursor); the rest are
## reached by scrubbing or in CIVIL > Timeline. A collapse simulation records one year per step, so without
## a cap the row would grow with the run. A labelled judgement (PC-3): about two rows of pills at 1600 px.
const TL_STRIP_PILLS_MAX := 12

## Row 1b (PC-3, `PC_SHELL_PROPOSAL.md` 3.2 "Expanded", first row): CIVIL > Timeline's controls at program
## scope. The recorded years as pills (the cursor's lit, a click moves the year through the CIVIL
## workspace's own jump), **+ Record year** (records the shown year, the dock's Add year call), and the
## three filters as lit-one-of-a-set pills (Exist only, Ghost removed, Highlight new) that flip the
## CIVIL workspace's flags. The speeds are row 1's, in every domain. With no world the row is one note.
func _build_timeline_records() -> Control:
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 6)
	flow.add_theme_constant_override("v_separation", 4)
	flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	flow.name = "TimelineRecords"
	var ws := _civ_workspace()
	if ws == null or not tl_available():
		flow.add_child(DccTheme.mono_label("RECORDED", "text_ghost", DccTheme.role_px("fs_timeline"), 2))
		flow.add_child(DccTheme.mono_label("no world" if not tl_available() else "unavailable", "text_ghost",
			DccTheme.role_px("fs_timeline"), 0))
		return flow
	flow.add_child(DccTheme.mono_label("RECORDED", "text_ghost", DccTheme.role_px("fs_timeline"), 2))
	var years := tl_recorded_years()
	var cur := tl_year()
	## The nearest-to-the-cursor `TL_STRIP_PILLS_MAX`, shown in ascending order.
	var picked: Array = []
	for y in years:
		picked.append(int(y))
	if picked.size() > TL_STRIP_PILLS_MAX:
		picked.sort_custom(func(a: int, b: int) -> bool: return absi(a - cur) < absi(b - cur))
		picked = picked.slice(0, TL_STRIP_PILLS_MAX)
		picked.sort()
	if picked.is_empty():
		flow.add_child(DccTheme.mono_label("none yet", "text_ghost", DccTheme.role_px("fs_timeline"), 0))
	for y in picked:
		var yy: int = y
		var pill := DccWidgets.segment(flow, _tl_format_year(yy), func(): ws.tl_go_recorded(yy))
		DccWidgets.set_segment_on(pill, yy == cur)
		pill.tooltip_text = "Jump to %s (a recorded year)." % _tl_format_year(yy)
		pill.set_meta("tl_year", yy)
	if years.size() > picked.size():
		var more := DccTheme.mono_label("+%d more" % (years.size() - picked.size()), "text_ghost",
			DccTheme.role_px("fs_timeline"), 0)
		more.tooltip_text = "The strip shows the %d recorded years nearest the cursor. CIVIL > Timeline lists all %d." \
			% [TL_STRIP_PILLS_MAX, years.size()]
		flow.add_child(more)
	var rec := DccWidgets.segment(flow, "+ Record year", func(): ws.tl_record_year(tl_year()))
	rec.name = "RecordYear"
	rec.tooltip_text = ("Record a snapshot at the shown year (%s): which settlements and ways exist then "
		+ "and who holds the ground. The same call as CIVIL > Timeline's Add year.") % _tl_format_year(cur)
	var names := {"exist": "Exist only", "ghost": "Ghost removed", "highlight": "Highlight new"}
	var tips := {
		"exist": "Hide settlements and ways not present in the shown year. Hand-drawn ways are not recorded by the timeline and always show.",
		"ghost": "Fade in the settlements and ways removed since the previous recorded year, where they last stood.",
		"highlight": "Ring the settlements, and underline the ways, new since the previous recorded year.",
	}
	for key in ["exist", "ghost", "highlight"]:
		var k: String = key
		var seg := DccWidgets.segment(flow, String(names[k]), func(): ws.tl_set_filter(k, not ws.tl_filter(k)))
		DccWidgets.set_segment_on(seg, ws.tl_filter(k))
		seg.name = "Filter_" + k
		seg.tooltip_text = String(tips[k])
	for c in flow.get_children():
		if c is Button:
			(c as Button).custom_minimum_size.y = maxf((c as Button).custom_minimum_size.y,
				float(DccTheme.role_px("btn_min_h")))
	return flow

## Row 3c (PC-3, `PC_SHELL_PROPOSAL.md` 3.2 "Expanded", second row): the event list. The world's conflicts
## and the selection's chronos entries, each a button that moves the year to its start through the one
## writer (`tl_set_year`, exact) and labelled with its source -- `conflict`, or the note the chronos line
## came from. A conflict row also selects the conflict (`select("conflict", id)`; PC-4's Inspect page shows it,
## so the half that had to wait before PC-4 is built). Capped like the pills.
## An empty list is a note, never a row.
func _build_timeline_events() -> Control:
	var flow := HFlowContainer.new()
	flow.add_theme_constant_override("h_separation", 6)
	flow.add_theme_constant_override("v_separation", 4)
	flow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	flow.name = "TimelineEvents"
	flow.add_child(DccTheme.mono_label("EVENTS", "text_ghost", DccTheme.role_px("fs_timeline"), 2))
	var rows: Array = []
	for cs in tl_conflict_spans():
		var c: Dictionary = cs
		rows.append({"year": int(c["start"]), "text": "%s · conflict" % String(c["name"]),
			"conflict": int(c["id"]),
			"tip": "Conflict, %s%s." % [_tl_format_year(int(c["start"])),
				(" to " + _tl_format_year(int(c["end"]))) if c.has("end") else ", still open"]})
	## CT view issue 2 (owner's vault, 2026-11-22): this row also listed the selection's chronos entries, at
	## their START year only, while the Items rows below list the same entries in their real form
	## ("3000~4000"), so every ranged entry showed twice, once as a point and once as a range. The parser was
	## right (`chronos::parse` keeps `end`); the Items Note lane is the one list, and the track still draws
	## each entry as a tick or bar (`_tl_chronos`). Conflicts stay here: their pills select the conflict.
	rows.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return int(a["year"]) < int(b["year"]))
	if rows.is_empty():
		flow.add_child(DccTheme.mono_label("none: no conflicts",
			"text_ghost", DccTheme.role_px("fs_timeline"), 0))
		return flow
	var shown := 0
	for r in rows:
		if shown >= TL_STRIP_PILLS_MAX:
			break
		shown += 1
		var yr: int = int(r["year"])
		## A conflict row also selects the conflict (PC-3 follow-up, `PC_SHELL_PROPOSAL.md` 3.2, flow F7): the
		## year first, so the Inspect page it opens already reads the new year. `conflict` is absent on a
		## chronos row, which only moves the year (-1 here is "none", never a conflict id).
		var cid: int = int(r["conflict"]) if r.has("conflict") else -1
		var b := DccWidgets.segment(flow, "%s  %s" % [_tl_format_year(yr), String(r["text"])], func():
			tl_set_year(yr, true)
			if cid >= 0:
				select("conflict", cid))
		b.tooltip_text = String(r["tip"]) + (" Click to move the year there and select the conflict." if cid >= 0 else " Click to move the year there.")
		if cid >= 0:
			b.set_meta("tl_conflict", cid)
		b.set_meta("tl_year", yr)
		b.custom_minimum_size.y = maxf(b.custom_minimum_size.y, float(DccTheme.role_px("btn_min_h")))
	if rows.size() > shown:
		flow.add_child(DccTheme.mono_label("+%d more" % (rows.size() - shown), "text_ghost",
			DccTheme.role_px("fs_timeline"), 0))
	return flow

## Row 3b: `DATE` · `YYYY-MM-DD` · a 0..364 day slider. The slider writes the
## engine's day beside the year (`DccShell.tl_set_day()`); the year controls
## above leave the day where it is. What reads it today is the saved journeys'
## party markers on the map, and the tooltip says so rather than implying the
## rest of the simulation has a finer clock than a year.
func _build_timeline_day_row() -> Control:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	row.add_child(DccTheme.mono_label("DATE", "text_ghost", DccTheme.role_px("fs_timeline"), 2))
	_tl_date_label = DccTheme.mono_label("", "text_secondary", DccTheme.role_px("fs_timeline"), 0)
	row.add_child(_tl_date_label)
	var s := HSlider.new()
	s.min_value = 0
	s.max_value = 364
	s.step = 1
	s.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	s.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	s.focus_mode = Control.FOCUS_NONE
	s.tooltip_text = ("The day within the cursor's year, in a 365-day calendar with no "
		+ "leap year. Moves each saved journey's party along its route; the settlement "
		+ "and territory history still changes only by year.")
	s.value_changed.connect(func(v: float): tl_set_day(int(v)))
	_tl_day_slider = s
	_tl_transport.append(s)
	row.add_child(s)
	return row

## §4.2's transport square: `var(--ctl)`, radius 8, `background:var(--ins)`.
func _tl_square(parent: Control, glyph: String, token: String, on_press: Callable) -> Button:
	var b := _menu_square(glyph, on_press)
	b.add_theme_color_override("font_color", DccTheme.c(token))
	## §57's tier A: transport is one of the three controls the tablet artboard
	## floors at 44. `role_px` answers 0 on the desktop, which means "the design
	## states no constraint" -- see `ROLE`'s own note -- so this only ever grows.
	##
	## **Both axes, and the width was the half that was missing.** This line
	## floored `y` alone until 2026-09-06, and `_menu_square()` hands back
	## `Vector2(MENU_CTL[1], MENU_CTL[1])` = 36 x 36 on touch -- so the square
	## drew **36 x 44** at tablet while `Timeline.dc.html` board H draws all
	## three of them at `width:44px;height:44px`. Measured, not reasoned about:
	## `_tlfloor_probe.gd --tablet` read 36.0 x 44.0 px before this line and
	## 44.0 x 44.0 after. A tap floor is a floor on the target, not on its
	## taller axis, and 36 px is the axis a thumb actually misses.
	var floor_px := float(DccTheme.role_px("btn_min_h"))
	b.custom_minimum_size.y = maxf(b.custom_minimum_size.y, floor_px)
	b.custom_minimum_size.x = maxf(b.custom_minimum_size.x, floor_px)
	parent.add_child(b)
	_tl_transport.append(b)
	return b

## The six simulation layer toggles — `Climate · Population · Economy ·
## Politics · Infrastructure · Warfare` (`01-frame-and-tokens.md` §3.7, the
## "State defaults" line -- §3.7's own `(line 1204)` points into the prototype
## markup it documents, not into that .md, which is only 680 lines long). `grep -n "Warfare" shell/` found nothing at all before
## this pass.
##
## **They record a choice and render nothing, and they say so.**
## `BUILD_ANSWERS.md` §3 classes them *intended* rather than an oversight and
## fixes the disclosure verbatim -- `DccShell.TL_LAYER_NOTE`, quoted rather than
## reworded -- and rules that it must sit **on the timeline**, which is why the
## toggles and this strip had to be one pass: until the strip existed the note
## had nowhere to go. It is drawn as row 4 above and repeated on every pill.
##
## Enabled rather than `_todo`-disabled, which is the one place this departs
## from the shell's usual "nothing behind it, draw it dead" rule, and it departs
## on the owner's own ruling: there *is* something behind them -- the choice
## persists (`DccShell._tl_save_layers()`) -- and what is missing is the
## renderer, which the note names.
## **What this row costs in width.** Six pills whose labels are their ids adds
## about 410 px of un-clippable minimum to the transport row (a `Button` reports
## its text width as its minimum unless `clip_text` is set, and these are
## labelled controls -- clipping them would leave "Infrastr..." on a toggle
## whose whole job is to name a layer). With the transport, the speeds and the
## state readout the row measures around 850 px, which is above this shell's
## other minimums (rail 40 + docks 372 + 304 = 716) and therefore becomes the
## window's floor. That is the row both the w1366 and the w1920 artboards draw,
## so it is the design's figure rather than an accident -- recorded because the
## previous occupant of this strip was `clip_text`ed for exactly this reason and
## the next reader will otherwise wonder why this one is not.
##
## **The figure, measured** (2026-09-06, `_tlfloor_probe.gd`, headless,
## `timeline_row.get_combined_minimum_size().x` off the shipped row): **783 px
## at DESKTOP**, **1155 px at TABLET**. "Around 850" above is an estimate and is
## left as one; these two are readings. The tablet figure includes the +61 px
## the touch floors on this row cost (transport 3 x 36 -> 3 x 44, chevron 7 ->
## 44), and the row still fits at all three tablet widths sampled -- 2560, 1600
## and 1400, where it is given 2532 / 1572 / 1372 px. **The timeline bar spans
## the whole window and does not share its width with the docks**, which is why
## the 400 + 400 tablet dock pair does not enter this sum; the "rail + docks"
## arithmetic above is about the *window's* floor, not this row's space.
func _build_timeline_layers(parent: Control) -> void:
	for row in TL_LAYERS:
		var id := String(row[0])
		var on: bool = bool(tl_layers.get(id, row[1]))
		var pill := DccWidgets.segment(parent, id, func(): tl_toggle_layer(id))
		DccWidgets.set_segment_on(pill, on)
		_tl_layer_pills[id] = pill
		## The note **verbatim**, not `capitalize()`d: `BUILD_ANSWERS.md` §3
		## fixes the wording, and GDScript's `capitalize()` is title case, which
		## would have rewritten a quotation into "They Record Which Layer You
		## Want; No Layer Renders Yet".
		pill.tooltip_text = "%s: %s — %s." % [id, "on" if on else "off", TL_LAYER_NOTE]

## Row 3's centre item, widened in place rather than given a row of its own --
## `Timeline.dc.html` boards C/D/E/G, which draw four states of one composition:
## the year, one word for where the cursor is standing, and one clause after it.
##
## §4.2 binds only `{{ tlYearLabel }}` here and fixes the two literals either
## side of it. Everything after the year is this design's addition, and all of
## it is `tl_recorded_years()` and `civ_year_diff()` -- see `_tl_readout_state()`
## for which key supplies which word.
func _build_timeline_readout() -> Control:
	var box := HBoxContainer.new()
	box.add_theme_constant_override("separation", 8)
	var year := DccTheme.mono_label(_tl_year_label(), "text_secondary",
		DccTheme.role_px("fs_timeline"), 0)
	_tl_year_labels.append(year)
	box.add_child(year)
	## The word's ink changes with the word -- `--acc` for `recorded`, `--dim`
	## for the other three -- so the token is written by the repaint rather
	## than fixed here.
	var word := DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 0)
	_tl_status_labels.append(word)
	box.add_child(word)
	_tl_detail_dot = DccTheme.mono_label("·", "text_ghost", DccTheme.FS_MICRO, 0)
	box.add_child(_tl_detail_dot)
	## Board C's counts and boards D/E/G's clause are alternatives, never both:
	## a recorded year has counts and needs no "territory holds at", and an
	## unrecorded one has no counts to print. One of the two is visible at a
	## time and the `·` above serves whichever it is.
	_tl_count_row = HBoxContainer.new()
	_tl_count_row.add_theme_constant_override("separation", 8)
	box.add_child(_tl_count_row)
	_tl_count_parts = {
		"present": DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 0),
		"dot": DccTheme.mono_label("·", "text_ghost", DccTheme.FS_MICRO, 0),
		"added": DccTheme.mono_label("", "good", DccTheme.FS_MICRO, 0),
		"removed": DccTheme.mono_label("", "block", DccTheme.FS_MICRO, 0),
		"since": DccTheme.mono_label("", "text_ghost", DccTheme.FS_MICRO, 0),
	}
	for k in ["present", "dot", "added", "removed", "since"]:
		_tl_count_row.add_child(_tl_count_parts[k])
	_tl_detail_label = DccTheme.mono_label("", "text_ghost", DccTheme.FS_MICRO, 0)
	box.add_child(_tl_detail_label)
	return box

## What row 3 says about where the cursor is standing, as `word` / `token` and
## an optional `detail`.
##
## **`detail` is omitted, never blanked**, and the four states differ in which
## clauses they can support at all:
##
## - **no year recorded anywhere** -- board G, and the state every freshly
##   generated world is in: `generate()` records no timeline year, so
##   `get_civ_timeline_years()` is empty until `civ_add_year` or a collapse
##   simulation runs. The clause names the command that puts a mark on the
##   track, because a bare rail with no explanation is indistinguishable from
##   a broken one.
## - **scrubbing** -- board E. The clause is the shift-snap hint, and it is
##   omitted rather than printed dead when there is no recorded year to snap
##   to (`tl_nearest_recorded()` answers `{}`), which is the same world state
##   board G draws.
## - **on a recorded year** -- board C. No clause: the counts row takes the
##   slot, and `since` inside it is the year `civ_year_diff()` diffed against.
## - **between** -- boards D and F. The clause is built from whichever of
##   its two parts exist. "territory holds at ..." names
##   `tl_territory_year()`, the recorded year the claims on screen last loaded
##   from -- under Ruling AT an unrecorded year keeps them, so that is true as
##   written. It is not `prev`: stepping back from 705 to 450 keeps 705's
##   claims, and naming 412 would be false. With no such year (a fresh load,
##   a recompute) the part is omitted. "next ..." is the mark above; board F's
##   cursor at 1200 has no `next`.
func _tl_readout_state() -> Dictionary:
	var year := tl_year()
	var recorded := tl_recorded_years()
	if recorded.is_empty():
		return {"word": "no years recorded", "token": "text_dim",
			"detail": "CIVIL › Timeline › Add year puts a mark here"}
	var n := tl_year_neighbours(year)
	if _tl_scrubbing:
		var snap := tl_nearest_recorded(year)
		var out := {"word": "scrubbing", "token": "text_dim"}
		if snap.has("year"):
			## `⇧` U+21E7, the modifier's own glyph, as every NLE and Blender
			## label it. The hint is the only place the modifier is announced.
			out["detail"] = "⇧ snaps to %s" % _tl_format_year(int(snap["year"]))
		return out
	if n.has("at"):
		return {"word": "recorded", "token": "accent"}
	var parts: Array[String] = []
	var held := tl_territory_year()
	if held.has("year"):
		parts.append("territory holds at %s" % _tl_format_year(int(held["year"])))
	if n.has("next"):
		parts.append("next %s" % _tl_format_year(int(n["next"])))
	var between := {"word": "between", "token": "text_dim"}
	if not parts.is_empty():
		between["detail"] = " · ".join(parts)
	return between

## §4.2 row 2: `height:16px`, rail `flex:1; height:3px; background:var(--ins)`,
## playhead `width:2px; height:13px; top:-5px; background:var(--acc)`, and
## `hTlScrub` on pointer-down, and on motion with the button still held --
## §4.2 binds `onPointerDown` only, but a 3 px track that answers a click and
## refuses a drag is not a scrubber. See `_place_timeline_head()` for where the
## playhead's fraction comes from.
func _build_timeline_scrub() -> Control:
	var track := Control.new()
	## **44 on touch is a floor, not a token.** `timeline_track_h` is `[12, 20]`
	## and 20 is below the tap floor every other control on this row already
	## clears -- `_tl_square()` grows the transport squares to
	## `role_px("btn_min_h")` the same way, and that role answers `0` on the
	## desktop, which means "the design states no constraint" and leaves the 12
	## alone. `Timeline.dc.html` board H is explicit about which part grows: the
	## **row** becomes the target and the rail and the marks stay where they
	## are, drawn from the row's own centre, because a 3 px rail fattened to a
	## finger is a different drawing rather than a bigger one.
	track.custom_minimum_size.y = maxf(float(DccTheme.role_px("timeline_track_h")),
		float(DccTheme.role_px("btn_min_h")))
	track.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## `civ_goto_year` is the cursor. The recording category is CIVIL ▸
	## Timeline (`civilization_workspace.gd`); "CIVIL > Politics" was a stale
	## name (audit B15), corrected 2026-09-24. Ruling AT (2026-09-24): any
	## other year keeps the territory already on screen (`dcc_shell.gd`'s
	## §10a note).
	var rng0 := tl_range()
	track.tooltip_text = ("Drag to move the civilisation year cursor anywhere in "
		+ ("%d..%d, the range of this world's recorded years and conflicts" % [int(rng0["min"]), int(rng0["max"])]
			if bool(rng0["from_world"]) else "%d..%d, the default axis (this world has no recorded year or conflict to take a range from)" % [int(rng0["min"]), int(rng0["max"])])
		+ ". A recorded year shows its own borders; in other years the last borders stay. The marks " +
		"below the rail are the recorded years; hold Shift while dragging to jump to the nearest one.")

	var rail := ColorRect.new()
	rail.color = DccTheme.c("sunken")
	rail.set_anchors_preset(Control.PRESET_CENTER_LEFT)
	rail.anchor_right = 1.0
	rail.offset_left = 0
	rail.offset_right = 0
	rail.offset_top = -1
	rail.offset_bottom = 2
	rail.mouse_filter = Control.MOUSE_FILTER_IGNORE
	track.add_child(rail)

	var head := ColorRect.new()
	head.color = DccTheme.c("accent")
	head.mouse_filter = Control.MOUSE_FILTER_IGNORE
	head.custom_minimum_size = Vector2(2, 13)
	track.add_child(head)
	## The drag bubble -- board E. It exists only while the pointer is down, and
	## it is the only thing that travels with it: the NLE convention, so the eye
	## does not have to leave the playhead for a readout at the far end of a
	## 700 px track. One `Label` repositioned per motion event, which is the
	## same event `_repaint_timeline()` already writes on.
	##
	## Drawn inside the track's own row rather than in a gap reserved for it: the
	## board's own container grows its top padding from 8 px to 15 px to seat
	## the bubble, and growing the strip on pointer-down would relayout the
	## track under the drag that is using it. (Until Ruling KA R1 it stood above the track, over the transport row
	## that was above it; the track is now the strip's top row, so it rides beside the playhead, `_repaint_timeline_readout`.)
	_tl_bubble = DccTheme.mono_label("", "accent_ink", DccTheme.FS_MICRO, 0)
	var bub := DccTheme.flat(DccTheme.c("accent"))
	bub.content_margin_left = 7
	bub.content_margin_right = 7
	bub.content_margin_top = 2
	bub.content_margin_bottom = 2
	_tl_bubble.add_theme_stylebox_override("normal", bub)
	_tl_bubble.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_tl_bubble.visible = false
	track.add_child(_tl_bubble)

	_tl_track = track
	_tl_head = head
	_tl_transport.append(track)
	## Positioned on every resize as well as on every cursor move: the fraction
	## is a function of the year, but the pixel it lands on is a function of the
	## width, and this row sits between two resizable docks.
	track.resized.connect(_place_timeline_head)
	## The marks are a function of the width too, and they are drawn rather than
	## built: one `draw_rect` per recorded year against fourteen-plus `ColorRect`
	## children that would each need repositioning on every resize, and the
	## merge below is a line of it rather than a node-lifecycle problem.
	track.resized.connect(track.queue_redraw)
	track.draw.connect(_draw_timeline_marks.bind(track))
	_place_timeline_head.call_deferred()

	track.gui_input.connect(func(ev: InputEvent):
		var at := -1.0
		if ev is InputEventMouseButton and ev.button_index == MOUSE_BUTTON_LEFT:
			if ev.pressed:
				at = ev.position.x
				_tl_scrubbing = true
			else:
				## The drag is over: drop the bubble and the `scrubbing` word.
				## Repainted here rather than left to `timeline_changed`,
				## because a release moves no year and emits nothing.
				_tl_scrubbing = false
				_repaint_timeline()
				return
		elif ev is InputEventMouseMotion and (ev.button_mask & MOUSE_BUTTON_MASK_LEFT) != 0:
			at = ev.position.x
		elif ev is InputEventMouseMotion and _tl_scrubbing:
			## A release delivered somewhere else -- the pointer left the track
			## before letting go. The next motion with no button held is the
			## only evidence this control gets, and without this clause the
			## bubble would sit on the track until the next rebuild.
			_tl_scrubbing = false
			_repaint_timeline()
			return
		if at < 0.0 or track.size.x <= 0.0:
			return
		var f: float = clampf(at / track.size.x, 0.0, 1.0)
		var rng := tl_range()
		var year := int(rng["min"]) + int(round(f * float(int(rng["max"]) - int(rng["min"]))))
		## Shift magnets to the nearest recorded year -- board E's hint, and the
		## modifier Photoshop, Blender and every NLE already use for "snap".
		## `tl_nearest_recorded()` answers `{}` on a world with no recorded
		## year, and the drag is then unmodified rather than snapping to a
		## year that does not exist.
		var mods := ev as InputEventWithModifiers
		if mods != null and mods.shift_pressed:
			var snap := tl_nearest_recorded(year)
			if snap.has("year"):
				year = int(snap["year"])
		tl_set_year(year)
		## `tl_set_year()` emits `timeline_changed` and so repaints -- but only
		## when the year actually changed something. Dragging inside one year's
		## worth of pixels, or dragging at all before a world exists, moves
		## nothing, and the bubble still has to follow the pointer.
		_repaint_timeline())
	return track

## Row 2's marks: one per recorded year, below the rail, plus the one mark the
## cursor is on or approaching.
##
## `Timeline.dc.html` puts them **below** the rail deliberately -- the playhead
## crosses above it, so nothing 13 px tall can ever be misread as one of them.
##
## **Colliding marks merge and are never fattened.**
## `civ_run_collapse_simulation` writes one entry per step, so a run can leave
## marks five years apart -- about 2 px on a 700 px track -- and a fatter mark
## would read as a bigger year. One mark per pixel column is the whole of the
## merge.
##
## The emphasised mark is `accent` when the cursor is standing on it and
## `text_secondary` when a drag is approaching it: `accent` is the playhead's
## own ink, and two accents on one track would say the cursor is in two places.
## The year -> pixel-column mapping the marks are drawn from, pulled out of
## `_draw_timeline_marks()` so a probe can assert **the shipped function** rather
## than a replica of it.
##
## It was inline until 2026-09-06, and a verifier showed why that mattered:
## `_tlscrub_probe` §6 re-implemented this expression with a hardcoded `699` and
## asserted its own copy, so **deleting the clamp left the probe printing PASS**.
## The clamp is the whole point of the function -- `TL_YEAR_MAX` maps to `w`
## exactly, one pixel past a track whose columns are `0..w-1`, which drew the
## top-of-range mark off the right-hand edge and produced 701 distinct columns
## on a 700 px track.
func tl_mark_column(year: int, w: float) -> int:
	var rng := tl_range()
	return _tl_col(year, w, int(rng["min"]), int(rng["max"]))

## `tl_mark_column()` over a range the caller already holds, so the draw handler reads the world's range
## once per frame instead of once per mark (each `tl_range()` asks the engine for the conflicts).
func _tl_col(year: int, w: float, lo: int, hi: int) -> int:
	return mini(floori(w * float(year - lo) / float(hi - lo)), int(w) - 1)

## `draw` handler for the scrub track: one tick per recorded year (columns via
## `tl_mark_column()`, deduplicated) plus an emphasised mark for the year under the
## cursor, or the nearest recorded year while scrubbing. Must never draw outside
## `0..w-1` -- see `tl_mark_column()`.
func _draw_timeline_marks(track: Control) -> void:
	var w := track.size.x
	if w <= 0.0:
		return
	var rng := tl_range()
	var lo := int(rng["min"])
	var hi := int(rng["max"])
	var mid := track.size.y * 0.5
	var span := float(hi - lo)
	## PC-3: the conflicts as spans ON the rail and the selection's chronos entries as accent ticks ABOVE
	## it (the playhead crosses above the rail and the recorded years hang below, so neither is misread as
	## the other). Drawn before the recorded years' early return: a world can have either with no recorded
	## year. An entry outside the range is not drawn rather than pinned to an edge, which would be a mark
	## at a year it does not name.
	for cs in tl_conflict_spans():
		var c0 := int(cs["start"])
		var c1 := int(cs.get("end", c0))
		if c1 < lo or c0 > hi:
			continue
		var x0 := _tl_col(clampi(c0, lo, hi), w, lo, hi)
		var x1 := _tl_col(clampi(c1, lo, hi), w, lo, hi)
		track.draw_rect(Rect2(float(x0), mid - 1.0, float(maxi(x1 - x0, 1) + 1), 3.0), DccTheme.c("text_faint"))
	for ev in _tl_chronos:
		var e0 := int(ev["start"])
		var e1 := int(ev.get("end", e0))
		if e1 < lo or e0 > hi:
			continue
		var cx0 := _tl_col(clampi(e0, lo, hi), w, lo, hi)
		var cx1 := _tl_col(clampi(e1, lo, hi), w, lo, hi)
		track.draw_rect(Rect2(float(cx0), mid - 8.0, float(maxi(cx1 - cx0, 1) + 1), 4.0), DccTheme.c("accent"))
	var years := tl_recorded_years()
	if years.is_empty():
		return
	var dim := DccTheme.c("text_dim")
	var cols: Dictionary = {}
	for y in years:
		var yi := int(y)
		if yi < lo or yi > hi:
			continue
		## Clamped to the last column, not just floored. `TL_YEAR_MAX` maps to
		## `w` exactly, which is one pixel past a track whose columns are
		## `0..w-1` -- so the mark for the top of the range was drawn off the
		## right-hand edge. Measured by `_tlscrub_probe.gd` §6: the whole axis
		## produced **701** distinct columns on a 700 px track, and 701 marks
		## cannot fit in 700 pixels.
		cols[_tl_col(yi, w, lo, hi)] = true
	for cx in cols:
		track.draw_rect(Rect2(float(cx), mid + 3.0, 1.0, 5.0), dim)
	## Which one is emphasised, and in which ink, is exactly what row 3's word
	## says in prose -- both read the same two functions, so the track and the
	## readout cannot disagree about where the cursor is standing.
	var emph := 0
	## A separate flag, not a sentinel year: **every** integer on this track is
	## a legal year, `-1` and `0` included, so "no emphasised mark" has no year
	## value to hide behind.
	var has_emph := false
	var ink := dim
	if _tl_scrubbing:
		var snap := tl_nearest_recorded(tl_year())
		if snap.has("year"):
			emph = int(snap["year"])
			has_emph = true
			ink = DccTheme.c("text_secondary")
	else:
		var n := tl_year_neighbours(tl_year())
		if n.has("at"):
			emph = int(n["at"])
			has_emph = true
			ink = DccTheme.c("accent")
	if not has_emph or emph < lo or emph > hi:
		return
	var ex := w * float(emph - lo) / span
	track.draw_rect(Rect2(ex - 1.0, mid + 2.0, 2.0, 7.0), ink)

## The phone has no room for §4.2's row, so its timeline region carries the
## collapsed form only and the transport lives in `06-phone.md` §6.2's floating
## sim strip -- which `DccShell` builds and which this row is the only way in
## to. `phone_menu.gd` routes MORE ▸ Simulation to the CIVIL *Simulation*
## category, which is the collapse/recovery model and a different destination;
## it is left where it is.
func _fill_phone_timeline_row() -> void:
	## Its own composition, and `01-frame-and-tokens.md` §3.7 does not describe
	## it -- so it keeps the box `_build_timeline()` builds rather than the
	## desktop collapsed strip's. Restored explicitly because the height and the
	## vertical padding live on the shared bar: a desktop leg that ran first
	## would otherwise leave this row pinned to `--sbH - 2`. Measured at 65 px
	## (2026-09-05, `_tlheight_probe.gd`, 450x1000 `--force-touch`), which is
	## what it was before this line and what it is after.
	set_timeline_metrics(8, 0)
	var open := is_phone_sim_strip_open()
	var b := DccWidgets.text_button(timeline_row,
		"TIMELINE · %s" % (_tl_year_label() if tl_available() else "no world"),
		func(): set_phone_sim_strip_open(not is_phone_sim_strip_open()))
	_tl_phone_button = b
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.tooltip_text = "Close the year controls" if open else "Play, scrub and set the speed of the CIVIL year cursor."
	## Phone type through `_pfont()`, as every phone font in the shell: the row is rebuilt on every timeline fill,
	## after the phone's boot-time walk, so its button and chevron drew at the authored 9 px on a 1080 px handset
	## (3.4 units, measured by `tools/phscale_audit_drive.gd`, 2026-11-30). Type only: `text_button()` already floors
	## the button's box at 44 units, and a `phone_fit()` walk here scaled that floor a second time (301 px).
	b.add_theme_font_size_override("font_size", _pfont(DccTheme.FS_MICRO))
	timeline_row.add_child(DccTheme.mono_label(
		DccIcons.SYMBOLS["chevron"] if open else "\u25b4", "text_faint", _pfont(DccTheme.FS_MICRO), 0))

## `tlYearLabel` **is** in the prototype and this format is a deliberate
## divergence from it. Corrected 2026-09-05: this comment said the format was
## `UNSPECIFIED` and that §4.3 "lists three candidates and settles none". Line
## 1975 of `design/dcc-environment-2026-08-31/Cartalith DCC Environment.dc.html`
## reads `tlYearLabel:'YEAR '+s.tlYear`, so the canvas's own spelling of the
## cursor is bare — `YEAR 412`, `YEAR -400` — and it is used twice, in the
## collapsed strip (markup 1189) and in the middle of the scale row (1212).
##
## `412 AD` / `400 BC` is kept over it for two reasons that outrank the older
## canvas. First, `design/proposed-2026-09-05-round2/Timeline.dc.html` — the
## board the owner approved on 2026-09-05 — draws `412 AD` in every one of its
## seven states and names the grammar as "the CIVIL dock's own", and the
## standing rule is that the newer canvas wins. Second, the bare form collides
## with the scale row's own fixed literals: `YEAR −400` and `YEAR 1200` sit at
## the two ends of that row, so a centre reading `YEAR 412` makes three
## identically-shaped strings of which only the middle one moves.
##
## The cost of the divergence, stated: `YEAR -400` would have been unambiguous
## about sign, and `400 BC` relies on the reader knowing the convention.
func _tl_year_label() -> String:
	return _tl_format_year(tl_year())

## The same grammar for a year that is **not** the cursor -- the neighbours in
## row 3's clause, and the snap hint's target. Split out so `412 AD` and
## `next 500 AD` cannot spell one year two ways, which is the whole reason
## `_tl_year_label()` took the CIVIL dock's format rather than inventing one.
func _tl_format_year(y: int) -> String:
	return ("%d BC" % -y) if y < 0 else ("%d AD" % y)

## Everything on the strip that follows the cursor, the run state or the speed,
## written in place. Wired to `timeline_changed`, which every view of the cursor
## emits -- including the scrub track a few lines up, mid-drag, which is why
## this is a repaint and not a rebuild.
func _repaint_timeline() -> void:
	if timeline_row == null or not timeline_bar.visible:
		return
	## The row is shared with the journey planner (JP-13), which empties it
	## whole. Nothing held below survives that, and the strip has to be built
	## again rather than written to.
	##
	## **Testing the handles for emptiness could not see that happen.** The
	## planner removes and `queue_free`s the row's children without touching
	## this file's arrays, so `_tl_year_labels` stayed exactly as long as it
	## was -- holding Labels that were on their way out of the tree -- and the
	## guard written for precisely this case never fired once. The row's own
	## child count is the fact both owners agree on; the handle check stays
	## beside it for the case where the row was refilled by someone who did
	## not go through `_fill_timeline_strip()`.
	var have_handles := is_instance_valid(_tl_phone_button)
	if not have_handles:
		for l in _tl_year_labels:
			if is_instance_valid(l):
				have_handles = true
				break
	if timeline_row.get_child_count() == 0 or not have_handles:
		_fill_timeline_strip()
		return
	## **The gate.** `DccShell.tl_available()` is false until a world exists, and
	## before one `civ_goto_year` is a no-op -- so every transport control here
	## would answer a click with nothing at all. Drawn dead with the reason
	## instead, which is this shell's standing rule and, in this case, a rule a
	## probe run caught being broken: the strip accepted three cursor writes on a
	## world-less shell and read `0` back all three times.
	var live: bool = tl_available()
	for c in _tl_transport:
		if not is_instance_valid(c):
			continue
		if c is Button:
			(c as Button).disabled = not live
		elif c is Slider:
			(c as Slider).editable = live
		if not live:
			c.tooltip_text = TL_UNAVAILABLE
	var label := _tl_year_label() if live else "no world"
	for l in _tl_year_labels:
		if is_instance_valid(l):
			l.text = label
	if is_instance_valid(_tl_phone_button):
		_tl_phone_button.text = "TIMELINE · %s" % label
	## The layer pills follow the stored choice: a press writes it and emits `timeline_changed`, and nothing else lit the pill.
	for lid in _tl_layer_pills:
		var lp: Button = _tl_layer_pills[lid]
		if is_instance_valid(lp):
			var lon: bool = bool(tl_layers.get(lid, false))
			DccWidgets.set_segment_on(lp, lon)
			lp.tooltip_text = "%s: %s — %s." % [lid, "on" if lon else "off", TL_LAYER_NOTE]
	if is_instance_valid(_tl_date_label):
		_tl_date_label.text = tl_date_text() if live else "—"
	if is_instance_valid(_tl_day_slider):
		_tl_day_slider.set_value_no_signal(tl_day())
	if is_instance_valid(_tl_collapsed_slider):
		_tl_sync_collapsed_slider(_tl_collapsed_slider)
	if is_instance_valid(_tl_state_label):
		_tl_state_label.text = tl_state_text() if live else "no world"
		## **The ink is per state, not per label.** Board C draws `paused` in the
		## accent slot; board F draws `end of track` in `--dim`, and this label
		## shipped for one batch painting every state accent because the colour
		## was fixed at construction. Corrected 2026-09-06 by a verifier that
		## opened the board rather than the doc clause justifying it -- the
		## clause was false. `no world` follows F rather than C: it is an absence,
		## not a run state.
		var _tl_end := live and tl_state_text() == "end of track"
		_tl_state_label.add_theme_color_override("font_color",
			DccTheme.c("text_dim") if (_tl_end or not live) else DccTheme.c("accent"))
	if is_instance_valid(_tl_play_button):
		_tl_play_button.text = DccIcons.SYMBOLS["pause"] if tl_playing \
			else DccIcons.SYMBOLS["play"]
		if live:
			_tl_play_button.tooltip_text = ("Pause" if tl_playing else "Play") \
				+ " — %s. Each 600 ms tick moves the year cursor by the selected speed." % tl_state_text()
	for mult in _tl_speed_segments:
		var seg: Button = _tl_speed_segments[mult]
		if is_instance_valid(seg):
			DccWidgets.set_segment_on(seg, int(mult) == tl_speed)
	_place_timeline_head()
	## PC-3: the chronos ticks follow what the selected place's notes hold. Read only when the user is not
	## mid-drag (a drag's redraw reads the cache, never the vault); a changed list also rebuilds the event row.
	if _tl_expanded and not _tl_scrubbing and not is_phone():
		var ce := tl_selection_events()
		if ce != _tl_chronos:
			_tl_chronos = ce
			_queue_tl_rows()
	_repaint_timeline_readout(live)

## Everything `Timeline.dc.html` adds to §4.2, written on the same signal as
## the rest of the strip: the word and its clause, the counts, the two range
## literals, the drag bubble, and the two transport controls the top of the
## track kills.
##
## `live` is `tl_available()`, resolved once by the caller.
func _repaint_timeline_readout(live: bool) -> void:
	var rng := tl_range()
	var at_max: bool = live and tl_year() >= int(rng["max"])
	## Board F draws the play and step-forward squares dead at 1200 --
	## `tl_toggle_play()` refuses to start there and `_tl_tick()` has already
	## stopped, so both are controls with nothing behind them, and this shell's
	## standing rule is to draw such a control dead with the reason on it. Step
	## **back** stays live: it is the way out, and the hint beside the state
	## string names it.
	if at_max:
		for b in [_tl_play_button, _tl_fwd_button]:
			if is_instance_valid(b):
				b.disabled = true
				b.tooltip_text = ("The cursor is at year %d, the top of the track. "
					+ "Playback stops here rather than wrapping. Step back or drag "
					+ "to resume.") % int(rng["max"])
	if is_instance_valid(_tl_end_hint):
		_tl_end_hint.visible = at_max
	## The cheapest end-of-range signal there is, and it costs no width: the
	## literal is already drawn, and it lifts from `--dis` to `--faint` when the
	## cursor is standing on it. Board F draws the top; the bottom is the same
	## condition on the other literal, so both ends are written here rather than
	## one end being a special case.
	if is_instance_valid(_tl_min_label):
		_tl_min_label.text = _tl_range_text(false)
		_tl_min_label.tooltip_text = _tl_range_tip()
		_tl_min_label.add_theme_color_override("font_color",
			DccTheme.c("text_faint" if (live and tl_year() <= int(rng["min"])) else "text_ghost"))
	if is_instance_valid(_tl_max_label):
		_tl_max_label.text = _tl_range_text(true)
		_tl_max_label.tooltip_text = _tl_range_tip()
		_tl_max_label.add_theme_color_override("font_color",
			DccTheme.c("text_faint" if at_max else "text_ghost"))

	var st := _tl_readout_state()
	for l in _tl_status_labels:
		if not is_instance_valid(l):
			continue
		## Board A draws no word at all on a world-less strip, so the word and
		## the `·` beside it go away rather than printing a state for a cursor
		## that does not exist.
		l.visible = live
		l.text = String(st["word"]) if live else ""
		l.add_theme_color_override("font_color", DccTheme.c(String(st["token"])))
	if is_instance_valid(_tl_collapsed_dot):
		_tl_collapsed_dot.visible = live

	var on_recorded: bool = live and String(st["word"]) == "recorded"
	if is_instance_valid(_tl_count_row):
		_tl_count_row.visible = on_recorded
		if on_recorded:
			_repaint_timeline_counts()
	if is_instance_valid(_tl_detail_label):
		var has_detail: bool = live and st.has("detail")
		_tl_detail_label.visible = has_detail
		_tl_detail_label.text = String(st["detail"]) if has_detail else ""
	if is_instance_valid(_tl_detail_dot):
		## One `·`, serving whichever of the two alternatives is showing.
		_tl_detail_dot.visible = on_recorded or (is_instance_valid(_tl_detail_label) \
			and _tl_detail_label.visible)

	if is_instance_valid(_tl_bubble):
		_tl_bubble.visible = _tl_scrubbing and live
		if _tl_bubble.visible:
			_tl_bubble.text = _tl_year_label()
			var bw := _tl_bubble.get_combined_minimum_size()
			var f := _tl_frac(tl_year())
			_tl_bubble.size = bw
			## Ruling KA R1: the track is the slim row's own, at the strip's top edge, so the old place above the track
			## lay outside the bar and was clipped away (found by `timeline_fold_drive.gd`'s drag check). It now rides at
			## the track's own height, just right of the playhead, and flips to its left near the end of the track.
			var bx := _tl_track.size.x * f + 8.0
			if bx + bw.x > _tl_track.size.x:
				bx = _tl_track.size.x * f - 8.0 - bw.x
			_tl_bubble.position = Vector2(bx, (_tl_track.size.y - bw.y) * 0.5)
	if is_instance_valid(_tl_track):
		_tl_track.queue_redraw()

## `civ_year_diff(y)` in one call: `present`, `added` and `removed` tid sets for
## a recorded year, diffed against the chronologically previous recorded one.
## Called only when the cursor is standing on a recorded year, which is the only
## year the binding has anything to say about -- for any other it returns empty
## sets, and printing those as `+0 −0` would be a missing value wearing a
## plausible one.
func _repaint_timeline_counts() -> void:
	var diff: Dictionary = {} if bridge == null else bridge.civ_year_diff(tl_year())
	var present := (diff.get("present", PackedInt64Array()) as PackedInt64Array).size()
	var added := (diff.get("added", PackedInt64Array()) as PackedInt64Array).size()
	var removed := (diff.get("removed", PackedInt64Array()) as PackedInt64Array).size()
	(_tl_count_parts["present"] as Label).text = "%d present" % present
	## `−` is U+2212, the minus sign the board draws, not a hyphen.
	(_tl_count_parts["added"] as Label).text = "+%d" % added
	(_tl_count_parts["removed"] as Label).text = "−%d" % removed
	## The first recorded year has nothing before it, so there is no "since" to
	## print -- and `civ_year_diff` has nothing to diff against either, which is
	## why `added`/`removed` there are the whole set and not a change.
	var n := tl_year_neighbours(tl_year())
	var l := _tl_count_parts["since"] as Label
	l.visible = n.has("prev")
	l.text = ("since %s" % _tl_format_year(int(n["prev"]))) if n.has("prev") else ""

## `tlPct` **is** written down, and this is it. Prototype line 1975:
## `tlPct:((s.tlYear+400)/1600*100)+'%'`. Corrected 2026-09-05 — the comment
## here said it was `UNSPECIFIED` and that §4.3 "records `(tlYear + 400) / 1600`
## as the obvious candidate and states that it is not written down", so the
## formula below was labelled *recovered rather than read*. It is read: the
## expression is character-for-character the one in the canvas, with
## `TL_YEAR_MIN`/`TL_YEAR_MAX` standing in for the two literals -- since PC-3 the world's `tl_range()`,
## with the playhead pinned to the track when the cursor sits outside it.
##
## The playhead's own box is quoted too — markup line 1210 gives the rail
## `height:3px` and the head `top:-5px;width:2px;height:13px`, which is the
## `Vector2(2, 13)` and the half-height offset below.
func _place_timeline_head() -> void:
	if not is_instance_valid(_tl_track) or not is_instance_valid(_tl_head):
		return
	var f := _tl_frac(tl_year())
	_tl_head.position = Vector2(_tl_track.size.x * f - 1.0, _tl_track.size.y * 0.5 - 6.5)
	_tl_head.size = Vector2(2, 13)

## Where `year` sits along the track as 0..1 over `tl_range()`: clamped, so a cursor outside the range (an
## exact write from the Place editor, say) pins the playhead to the nearest end instead of drawing it off
## the track. The readout beside it still prints the true year.
func _tl_frac(year: int) -> float:
	var rng := tl_range()
	var span := float(int(rng["max"]) - int(rng["min"]))
	return clampf(float(year - int(rng["min"])) / span, 0.0, 1.0)

## The track's two end literals. A world's own range reads `YEAR 340`; the fallback axis of a world that gave
## none reads `YEAR -400 (default)`, so a track drawn from nothing never passes for the world's (PC-3,
## `MISTAKES.md`: never encode "no value" as a plausible value). `at_max` picks the right-hand literal.
func _tl_range_text(at_max: bool) -> String:
	var rng := tl_range()
	var t := "YEAR %d" % int(rng["max" if at_max else "min"])
	return t if bool(rng["from_world"]) else t + " (default)"

## The tooltip of both end literals, saying where the range came from.
func _tl_range_tip() -> String:
	if bool(tl_range()["from_world"]):
		return "The track runs from this world's earliest to its latest recorded year or conflict."
	return ("Default axis: this world has no recorded year or conflict to take a range from. "
		+ "Record a year (+ Record year) and the track follows the world.")

## The selection's chronos entries as the strip last read them (`tl_selection_events()`), kept so a drag's
## redraw reads a list and never the vault. Refreshed on a fill, a selection change, a records change and
## every repaint that is not a drag.
var _tl_chronos: Array = []

## True between `_queue_tl_rows()` queuing a rebuild of the expanded rows and it running.
var _tl_rows_queued := false

## Queues one deferred rebuild of the strip's expanded rows (recorded years, filters, event list, range
## literals). Deferred and coalesced because the usual caller is a button on the strip itself, whose own
## node the rebuild frees. Does nothing on the phone, while collapsed, hidden, mid-drag, or while the
## journey planner owns the row.
func _queue_tl_rows() -> void:
	if _tl_rows_queued or not _tl_expanded or is_phone() or timeline_bar == null or not timeline_bar.visible:
		return
	_tl_rows_queued = true
	_run_tl_rows.call_deferred()

## Runs the deferred timeline-rows refill, but only while the strip is expanded, on a non-phone, visible, not being
## scrubbed and not in the journey tool; otherwise it does nothing, so a refill never fights a drag.
func _run_tl_rows() -> void:
	_tl_rows_queued = false
	if not _tl_expanded or is_phone() or timeline_bar == null or not timeline_bar.visible \
			or _tl_scrubbing or armed_tool == "journey":
		return
	_fill_timeline_strip()

## A new selection changes the strip's chronos ticks and its event list.
func _on_tl_selection_changed(_current: Dictionary) -> void:
	_queue_tl_rows()

## WORLD's idle hint in the tool-options bar, with a mouse and keyboard. A labelled judgement (Ruling DZ): with
## no actions left on the bar, its one line says what a click and the two context gestures do. Q is the
## cartwheel at the pointer and right-click the context card (`PC_SHELL_PROPOSAL.md` §3.9).
## Must never name an action that is not on the map itself; the bar holds settings, not commands.
const WORLD_IDLE_HINT_POINTER := "Click selects and opens a marker's card · right-click drops a pin and opens its card · Q opens the cartwheel"

## The same line on a touch tablet. A 500 ms hold opens the cartwheel together with the context card (CM-3,
## CM-4, kept as shipped by Ruling DY Q12).
const WORLD_IDLE_HINT_TOUCH := "Tap selects · hold opens the cartwheel and the card"


## WORLD's idle tool-options row (Ruling DZ, owner, 2026-11-01). The bar holds the armed tool's settings
## only. So with no tool armed, WORLD shows its context name and one hint, built the way CIVIL's and CARTO's
## idle rows already are (`_tool_options_simple()`). A sculpt or paint tool reclaims the bar with its brush
## settings when it arms, as every workspace's tools already do.
## Must never: build an action into this row. Generate world, New seed, Center landmasses and Bake ALL &
## finalize live in the WORLD dock (`world_workspace.gd`), and Generate world also in File (Ctrl+R). The owner
## removed this second copy. Keeping it in step had also needed the dock to push the bake button's state
## into the bar on every refresh; that push went with it.
## **Inventory note (`MISTAKES.md`, "Delete a surface"):** the bar's Center landmasses button carried
## `CENTRE_TOOLTIP`, the full disclosure (cannot be undone, drops the civilisation layer, hand-placed
## layers do not rotate). The WORLD dock's own button carried a shorter text, so that disclosure now
## lives on the dock's button (`world_workspace.gd`), its one remaining home.
func _tool_options_generate() -> void:
	_tool_options_simple("GENERATE · WORLD",
		WORLD_IDLE_HINT_TOUCH if DccTheme.is_touch() else WORLD_IDLE_HINT_POINTER)

## Installs a minimal tool-options row: an accent `context` label, a ghost `note`
## and a spacer. For contexts with no controls of their own yet.
func _tool_options_simple(context: String, note: String) -> void:
	set_tool_options(func(row: HBoxContainer):
		_tool_options_label(row, context, "accent")
		row.add_child(DccTheme.label(note, "text_ghost", DccTheme.FS_MICRO))
		row.add_child(DccTheme.spacer())
	)

## Cartography's idle tool-options row: "CARTOGRAPHY · <MODE>", MODE read live
## from `active_mode("cartography")` rather than a fixed word -- see
## `_on_workspace_changed()`'s own comment on its "cartography" arm for why a
## fixed second half goes stale the moment CARTO has more than one
## destination. The single place both of this row's writers call: a genuine
## domain/mode navigation (`_on_workspace_changed` above) and arming Inspect
## or Region while Cartography is already active
## (`cartography_workspace.gd::_on_any_tool_armed`, which has no
## `workspace_changed` of its own to hook -- that function's own comment notes
## Measure reaches the same call and why it never shows the result). Lane
## GATE, 2026-09-13 -- replaces `cartography_workspace.gd`'s own hardcoded
## second copy of this string.
func _tool_options_cartography_default() -> void:
	_tool_options_simple("CARTOGRAPHY · " + active_mode("cartography").to_upper(),
		## These panels drive `render.rs`'s `TerrainAppearance` live.
		"These settings change only how the map looks, never the world. Map view, Map style and Rendering-advanced apply live; the quality tier they start from is set in Preferences.")

## The whole chain, which is the only granularity the engine offers: the one guarded way to regenerate
## (`WorldWorkspace._regenerate_live`), which asks before anything is lost.
func _run_pipeline() -> void:
	_world_workspace()._regenerate_live()

## The text of the button that raises this pass: `world_workspace.gd`'s WORLD-dock
## row, which calls straight into `_center_landmasses()`. The tool-options row
## carried a second button until Ruling DZ (2026-11-01) emptied that bar of actions;
## until then the dock's button had a shorter, separate text, which is the drift a
## second copy of a disclosure invites, so the dock reads this constant now.
##
## Everything after the first sentence is read off `lib.rs::center_landmasses` as it stands: the grids and everything the
## user made turn at once, the settlement layer is held until a regenerate puts it back, the undo steps are dropped
## (Ruling LC item 27). A finalized world refuses it.
const CENTRE_TOOLTIP := "Turns a whole-world map so that its edge runs through open sea. Everything you placed, drew or painted moves with the land. Settlements, roads and borders leave the map and come back as you left them when you regenerate the world.\n\nIt cannot be undone, and neither can what you did before it. Only for a whole world: a region has no edge to move."

## The reference's `#centerBtn`. Every outcome is reported in the status bar
## rather than silently: "already centred" (offset 0) is a real answer, and
## so is the Region-mode refusal the reference raises an `alert()` for.
##
## **Confirmed first**: it cannot be undone, and it empties the undo history. After it the user is offered the regenerate
## that brings the settlements back, and told what could not turn whole.
func _center_landmasses() -> void:
	if not bridge.has_world:
		set_status("hint", "no world to center", "accent")
		return
	var baked := int(bridge.atlas_status().get("chunks", 0))
	RegenerateCards.ask_center(self, baked, _do_center_landmasses)

## The confirmed half of Center landmasses (`_center_landmasses()`): turns the map and reports what came of it. Never call
## it without that question.
func _do_center_landmasses() -> void:
	var r: Dictionary = bridge.center_landmasses()
	_bookmarks_to_rows()   ## when nothing turned the settlements are still there
	if not bool(r.get("ok", false)):
		_report_failure(String(r.get("reason", "Centering is not available.")))
		return
	if int(r.get("offset", 0)) == 0:
		set_status("hint", "The map is centered already: its edge runs through the emptiest part.", "text_ghost")
		return
	## The map turned sideways under the camera, and the repaint keeps the view (`ViewportHost.refresh()`), which would
	## now show other land: frame the whole map. The 2D fit only, so the 3D camera is left alone while 3D shows.
	viewport._reset_view_2d()
	set_status("hint", "The map is centered. Settlements come back when you regenerate the world.", "text_ghost")
	RegenerateCards.centered(self, r.get("not_turned", []), _world_workspace()._regenerate_live)

# -- FX-08b: after a regenerate ------------------------------------------------------------------------------------

## What of the user's only the shell holds and another world drops, as `EngineBridge.regenerate_plan`'s `kept` rows.
func own_work() -> Array:
	var n := {"bookmarks": context_bookmarks.size()}
	if right_dock_ctrl != null:
		n["measurements"] = right_dock_ctrl.saved_measurement_count()
	if journey_planner_view != null:
		n["stops_draft"] = journey_planner_view.picked_stop_count()
	n["conflict_draft"] = int(_civ_workspace() != null and _civ_workspace().conflict_begun())
	return n.keys().filter(func(k): return n[k] > 0).map(func(k): return {"kind": k, "count": n[k]})

## The waiting list's rows that were there the last time it was looked at (`RegenerateCards.seen_key`): only something new opens it by itself.
var _waiting_seen := {}

## Opens the waiting list beside the map (`RightDock.open_waiting_list`): from WORLD ▸ Generate, CIVIL ▸ Settlements, or by itself after a
## regenerate that left something new without a place. `front` as `RightDock.open_waiting_list` takes it.
func open_waiting_list(front := true) -> void:
	for r in bridge.regenerate_unfitted():
		_waiting_seen[RegenerateCards.seen_key(r)] = true
	right_dock_ctrl.open_waiting_list(front)

## One press of "Put it on the map". Returns "" or why not.
func _put_on_map(id: int) -> String:
	var r: Dictionary = bridge.civ_put_on_map(id)
	if not bool(r.get("ok", false)):
		return String(r.get("reason", "it could not be placed"))
	_bookmarks_to_rows()
	var civ := _civ_workspace()
	if civ != null:
		civ._refresh_civ_data()
	set_status("hint", "The settlement is back on the map. Roads and borders follow with CIVIL ▸ Settlements ▸ Recompute civilisation.", "text_ghost")
	return ""

## A kept run has just ended and its labelling pass has not run yet. The edits of lake labels that wait are known only when
## it does (`EngineBridge.labels_generated`; the pass waits for the town markers' table, so it is later than any fixed number
## of frames), so the list is looked at once more then. Cleared by the next run's end and by that look.
var _waiting_after_labels := false

## The end of every run, for the user's own work: a failed one that left it waiting asks what now, one that kept it says
## what did not fit. Two frames later, because the labelling pass that runs on the same signal adds rows; the lake edits come
## with the pass itself (`_after_labels`).
func _after_run(ok: bool) -> void:
	_bookmarks_to_rows()
	_waiting_after_labels = false
	if bridge.regenerate_held():   # the waiting list ended with the world (`RightDock`, on `world_loaded`)
		RegenerateCards.failed(self, _generate_again)
		return
	if not ok or not bridge.last_run_kept:
		if ok:
			_waiting_seen.clear()
			right_dock_ctrl.close_waiting_list()
		return
	_waiting_after_labels = true
	for i in 2:
		await get_tree().process_frame
	if bridge.generating or not bridge.has_world:
		return
	bridge.waiting_changed.emit()
	_look_at_waiting(true)

## The labelling pass of a kept run has run: the lake edits that wait are in the engine's rows now. Looks again, as
## `_after_run` did, but never closes a list the first look opened for the other rows.
func _after_labels() -> void:
	if not _waiting_after_labels or bridge.generating or not bridge.has_world:
		return
	_waiting_after_labels = false
	_look_at_waiting(false)

## Says what waits in the status line and opens the list when a row is new to it (`_waiting_seen`). With nothing waiting it
## closes the list when `close_if_empty`.
func _look_at_waiting(close_if_empty: bool) -> void:
	var rows := RegenerateCards.shown_rows(bridge.regenerate_unfitted())
	if rows.is_empty():
		if close_if_empty:
			right_dock_ctrl.close_waiting_list()
		return
	set_status("hint", RegenerateCards.summary(rows), "accent")
	if rows.any(func(r): return not _waiting_seen.has(RegenerateCards.seen_key(r))):
		## The assistant's "Apply and regenerate" ends in this run: turning to the list would hide its "Undo and regenerate"
		## offer. While that stands on the Ask tab in view, the list opens behind it; the status line and the WAITING tab say
		## there is something.
		var offer: bool = right_dock_ctrl.current_tab() == "ask" and assistant_window != null and assistant_window.offer_standing()
		open_waiting_list(not offer)

## Bookmarks name a settlement by its place in the list. While the settlements leave the map or are placed anew, each holds
## the settlement's own id instead, as a negative number: no row, so it reads as "gone" with its name, also in a save.
func _bookmarks_to_ids() -> void:
	var towns: Array = bridge.settlements()
	for b in context_bookmarks:
		if b["kind"] == "settlement" and int(b["id"]) >= 0 and int(b["id"]) < towns.size():
			b["id"] = -int(towns[b["id"]]["tid"])

## The way back, for every settlement that is on the map again.
func _bookmarks_to_rows() -> void:
	if context_bookmarks.is_empty():
		return
	var at := {}
	var towns: Array = bridge.settlements()
	for i in towns.size():
		at[-int(towns[i]["tid"])] = i
	for b in context_bookmarks:
		if b["kind"] == "settlement" and int(b["id"]) < 0:
			b["id"] = at.get(int(b["id"]), b["id"])
	refresh_context_modules()

## "Center landmasses" turned the map by `offset` columns: the points the shell keeps itself move along. The engine has
## turned its own.
func _on_world_turned(offset: int) -> void:
	var gw := float(bridge.grid_size().x)
	var turn := func(points: PackedVector2Array) -> PackedVector2Array:
		## A copy: a saved measurement and the open one can share one array, which would then turn twice.
		points = points.duplicate()
		for i in points.size():
			points[i].x = fposmod(points[i].x - offset, gw)
		return points
	GlobalTools.turn_measure(self, turn)
	var region: Dictionary = bridge.region_get()
	if not region.is_empty():
		viewport.tool_overlay.set_region(Rect2(region["x"], region["y"], region["w"], region["h"]), false)
	for ws in _workspaces:
		if ws.has_method("turn_drafts"):
			ws.turn_drafts(turn)
	if right_dock_ctrl != null:
		right_dock_ctrl.turn_measurements(turn)
	if journey_planner_view != null:
		journey_planner_view.turn_stops(turn)

## The "New seed" action: asks the New-world dialog to randomise its seed, or
## opens that dialog if it cannot (a dialog without `randomise_seed`).
func _new_seed() -> void:
	if new_world_dialog.has_method("randomise_seed"):
		new_world_dialog.randomise_seed()
	else:
		open_new_world()

## §3: the rail foot carries the active context and, in World, the stage counter.
##
## **Re-based on `railFoot` (`ENV:1932`), stage 2.** That binding reads, in full:
##
##     s.domain==='WORLD' ? (wm==='b' ? 'SCULPT' : ('0'+(s.staleFrom||10)).slice(-2)+' / 10')
##   : s.domain==='CIVIL' ? this.cc().toUpperCase()
##   :                      this.ct().toUpperCase()
##
## i.e. the foot names the **mode**, not the domain -- which is the whole point
## of it now that each domain has one. The shipped version named the domain with
## three fixed strings ("TERRAIN" for WORLD, "CIVIL" for CIVIL, "STYLE" for
## CARTO), two of which were already lies about where the user was: CARTO said
## STYLE while the dock sat on Labels, and WORLD said TERRAIN while the pipeline
## was open.
##
## Two divergences from `ENV:1932`, both stated rather than silently taken:
##
## - **`staleFrom` has no counterpart here.** The prototype counts down from the
##   first stale stage, so its WORLD foot reads `03 / 10` after a stage-3 edit.
##   `bridge.stale_stages()` does expose that (`app.gd`'s own `SG-01` note), but
##   the foot is 84 px of rotated 9 px type that already carries the mode word,
##   and wiring a second live readout into it is dock work, not rail work. The
##   shipped `10`/`00` reading survives: "does a world exist at all".
## - **The mode word for WORLD `a` is the counter, not a word.** That is the
##   prototype's own asymmetry (`'SCULPT'` versus `'NN / 10'`), kept because the
##   counter is the more useful of the two and the mode is already named
##   elsewhere on the same dock -- the pill's `PIPELINE` half, and the rail
##   node, whose label Ruling L shortened to `Generate` on 2026-09-21.
func _refresh_rail_foot() -> void:
	var domain := active_domain()
	var mode := active_mode(domain)
	var text := ""
	if domain == "world":
		text = "SCULPT" if mode == "b" else "%s / 10" % ("10" if bridge.has_world else "00")
	else:
		## `cc()`/`ct()` upper-cased, verbatim -- `landmarks` → `LANDMARKS`,
		## `style` → `STYLE`. Mode ids are already the prototype's own words.
		text = mode.to_upper()
	set_rail_foot(text)

# -- Menu callbacks -----------------------------------------------------------

## File > New world... and every other route to it (`menus.gd`'s `ID_NEW_WORLD`, `open_project_dialog.gd`'s new-world tile, `phone_project_picker.gd`'s tile).
## Shows `new_world_dialog`: phone-presented full-screen via `DccWidgets.phone_present()` when that
## applies, otherwise `popup_centered()`. Does not generate anything; the dialog's own button does.
func open_new_world() -> void:
	## SM-7: the New world dialog is a generation entry point, and Session mode
	## hides generation. Its menu rows are disabled with the reason
	## (`menus.gd::SESSION_GATED_TIP`); this guard is for the routes that are not
	## menu rows -- the open-project dialog's and the phone picker's new-world
	## tiles -- so they refuse with the same way back instead of opening it.
	if is_session_mode():
		set_status("hint", "Session mode is on, so New world is hidden. Window ▸ Session mode, Ctrl+Shift+M, turns it off.", "warn")
		return
	## PH-06: on a phone the dialog fills the screen instead, and it has to be
	## *opened* by that call rather than sized by it -- `DccWidgets
	## .phone_present()`'s own doc comment carries why (an `AcceptDialog` lays
	## its content out from a resize notification, so a hidden resize followed
	## by `popup_centered()` leaves the body at its desktop rect and the form
	## overflows instead of scrolling).
	if not DccWidgets.phone_present(new_world_dialog, self):
		new_world_dialog.popup_centered()

## File ▸ Open project… (`DCC_SHELL_SPEC.md` §2.1). The generic Godot
## `FileDialog` this used to pop is gone: `design/Cartalith DCC Shell.dc.html`
## gained an "Open project dialog 1920" screen that is a world *gallery* --
## recents, seeds, edit times, a `CURRENT` badge -- not a file tree, and
## `open_project_dialog.gd` draws exactly that. Its own dashed import tile is
## the route to a `.zip` sitting somewhere else on disk.
##
## On phone this is also the *only* route back to `phone_project_picker.gd`
## after its own cold-start showing -- no second "Open project" entry was
## added to the File menu or the MORE tab; both already called this function,
## so branching here is the whole change (`phone_project_picker.gd`'s own
## header, "Dismissal").
func open_project_picker() -> void:
	if is_phone() and phone_project_picker != null:
		phone_project_picker.welcome = false
		phone_project_picker.open()
	else:
		open_project_dialog.open()

## The welcome prompt, shown once on a cold start (see `_ready`). Desktop and
## tablet get `open_project_dialog.gd`'s welcome mode -- see that file's header
## for why it is one screen with three actions rather than a second dialog in
## front of it; on the tablet that mode is the full-screen worlds grid (Ruling HO,
## `OpenProjectDialog._tablet_grid()`), on the desktop the centred card. Phone gets its own entry screen instead
## (`phone_project_picker.gd`'s own header for the full reasoning: same
## recents, same New-world/Open-.zip flows, the locked spec's one-column card
## layout rather than the desktop gallery scaled down).
func open_welcome() -> void:
	if is_phone() and phone_project_picker != null:
		phone_project_picker.welcome = true
		phone_project_picker.open()
	else:
		open_project_dialog.open_welcome()

## Import ▸ Load heightmap… — the reference's third route into a world
## (`#loadBtn` + `#inferTectBtn`, reference HTML lines 534-535). Picks a PNG,
## then hands it to the engine, which resamples it, takes it as the elevation
## field and infers a tectonic substrate underneath so every downstream layer
## has something to read.
##
## The scale settings come from `new_world_dialog.request()` rather than from
## a form of their own, and that mirrors the reference exactly: its own import
## path reopens the setup gate in `calibrate` mode, which is the *same* form
## as the new-world one with resolution and extent omitted (`_suCalSync` is
## literally `_suGenSync`). Grid *height* is the one thing not taken from it —
## the engine derives that from the image's own aspect ratio.
func open_heightmap_import() -> void:
	if not bridge.import_api:
		set_status("hint", "heightmap import is not available in this version of Cartalith", "accent")
		return
	if bridge.generating:
		return
	DccBrowseDialog.choose_file(self, "Import heightmap — browse", PackedStringArray(["png"]),
		DccSettings.storage_root("projects"),
		"PNG heightmaps, white = high. Scale comes from New world…'s width and peak.",
		func(path: String):
			## `NewWorldDialog.heightmap_grid_summary()` -- `2048 x 1311 ->
			## working grid 1024 x 656` -- written for exactly this call site
			## and never called from it. Without it the first time a person
			## learns their image was resampled is when the world comes back
			## at a resolution they did not choose, and by then the import has
			## already committed. It returns `""` for every case where it has
			## no honest answer (no import API, unreadable file, an engine too
			## old to compute the grid), which is why there is no second guard
			## here: the empty string simply leaves the old sentence standing.
			_import_heightmap_at(path))

## The import itself, once a file is picked. Its own function so the phone
## memory gate can be driven without a file browser (`_nwmem_probe.gd`).
##
## **The import runs the whole pipeline at the picture's working grid**
## (`bridge.heightmap_grid_size()`: this form's width, the image's aspect), so
## on a phone it asks Ruling AS's memory question above 2048 x 1311 cells like
## every other generate. A working grid the engine cannot compute (`ZERO`)
## skips the question rather than inventing a size: the import then fails or
## succeeds on its own terms, as it did before.
func _import_heightmap_at(path: String) -> void:
	var summary := new_world_dialog.heightmap_grid_summary(path)
	var r: Dictionary = new_world_dialog.request()
	var go := func():
		set_status("hint",
			("importing %s…" % path.get_file()) if summary == ""
				else "importing %s — %s" % [path.get_file(), summary],
			"text_ghost")
		bridge.import_heightmap(path, r)
	## FX-08b: work that waits after a failed run is lost by an import too.
	if bridge.regenerate_held():
		var import := go
		go = func(): confirm_unsaved_world("Import heightmap", "Import %s?" % path.get_file(), "Lose it and import", "", import)
	var img := Image.load_from_file(path)
	var grid := Vector2i.ZERO
	if img != null and not img.is_empty():
		grid = bridge.heightmap_grid_size(int(r["grid_w"]), img.get_size())
	if grid == Vector2i.ZERO:
		go.call()
		return
	new_world_dialog.confirm_phone_memory_then(grid.x, grid.y, go)

## The other end of `_project_documents()`: puts the archive's caller-owned
## documents back, and returns the sentences the person is owed about whatever
## did **not** come back.
##
## Called from `_load_project()` and from nowhere else, deliberately -- see the
## note in the `bridge.world_loaded` handler for the bug that put it there.
##
## **All seven slots now restore**, and the shape of each answer is the
## engine's, not this function's:
##
##   * `entities/journeys.json` -- the shell's own; a wholesale replacement of
##     the planner's list, which is right here and only here, because this is
##     the moment the list is supposed to become the file's.
##   * `annotations/measurements.json` -- the shell's other own, added
##     2026-09-03. Wholesale for the same reason, and **refused outright when
##     the document's grid is not this world's**: a measure point is a grid
##     cell, so a reading recalled over a different world would draw a
##     plausible line across ground it was never taken on. The document stays
##     in the archive; only the display of it is refused, which is what the
##     note this function returns says.
##   * `library/assets.json` -- merged into the device's library (Ruling FR):
##     pack info, collections, custom slots, slot metadata and scatter rules,
##     plus the pictures the archive embeds (Ruling GW). What of it holds no
##     picture is there only while the project is open (Ruling LC item 80). A picture that is
##     neither here nor in the archive stays a record in the project, and the
##     engine writes it back at the next save (`held_record.rs`).
##   * `library/travel.json` -- replaces the custom half of every set and
##     leaves the stock entries alone, so one project's pack mule cannot
##     survive into the next.
##   * `library/settlement_types.json` -- the shell's third own (Batch D,
##     `lazy-riding-piglet.md`), wholesale for the same reason the other two
##     are: `SettlementTypeStore.restore_document()` replaces the whole
##     library, and an absent slot clears it.
##   * `drafts/paint.json` and `drafts/sculpt.json` -- **restored by
##     `project_open` itself**, not from here. Until 2026-09-03 both were
##     written on every save and applied to nothing, and this function said so
##     in two sentences that are now gone: the engine dropped both editors on
##     load, so a painted world reopened unpainted and a stamp stack reopened
##     empty. `project_open` now builds the editor that holds each draft
##     (`project_bridge.rs`'s module doc, "The return leg was missing for both
##     drafts") and names what it applied in its own `restored` list, which
##     `EngineBridge.last_open_restored` carries here.
##
## One thing a loaded project still cannot do is **commit** a sculpt draft --
## `sculpt_commit` needs the generated world's own substrate. The draft is
## back, visible and editable; baking it needs the world it was drawn over.
##
## Returns the notes rather than drawing them so `_load_project()` can compose
## one line with the format warning it already had.
func _restore_project_documents() -> PackedStringArray:
	var notes := PackedStringArray()
	var docs: Dictionary = bridge.last_documents
	if journey_planner_view != null:
		journey_planner_view.restore_journeys_document(
			String(docs.get("entities/journeys.json", "")))

	## The sixth slot, and the second the shell writes for itself. Called
	## unconditionally, not only when the key is present: an *absent*
	## measurements slot is a genuine "this project has none" and must clear the
	## outgoing project's, which is the same data-loss shape
	## `restore_journeys_document()`'s own second guard exists for.
	if right_dock_ctrl != null and right_dock_ctrl.has_method("restore_measurements_document"):
		var mnote := String(right_dock_ctrl.restore_measurements_document(
			String(docs.get("annotations/measurements.json", ""))))
		if mnote != "":
			notes.append("%s, so they were left as they are in the file" % mnote)

	## The seventh slot, `lazy-riding-piglet.md` Batch D. Called
	## unconditionally for the identical reason the measurements slot above
	## is: an absent slot is a genuine "this project has no settlement
	## types" and must clear the outgoing project's, not leave it to follow
	## the reader into a project that never had it.
	SettlementTypeStore.restore_document(String(docs.get("library/settlement_types.json", "")))

	## PC-10: the bookmarks, called unconditionally for the measurements slot's reason: an absent slot
	## is "this project has none" and must drop the outgoing world's.
	var bnote := restore_bookmarks_document(String(docs.get(BOOKMARKS_SLOT, "")))
	if bnote != "":
		notes.append("%s, so they were left as they are in the file" % bnote)

	## PC-6 (PQ5): a saved assistant conversation replaces the session's; a project without one leaves it alone.
	var cdoc := String(docs.get("assistant/conversation.json", ""))
	if cdoc != "" and assistant_window != null:
		var cnote: String = assistant_window.restore_conversation_document(cdoc)
		if cnote != "":
			notes.append(cnote)

	var travel := String(docs.get("library/travel.json", ""))
	if travel != "":
		var tr: Dictionary = bridge.travel_library_restore_document(travel)
		if not bool(tr.get("ok", false)):
			notes.append("the travel library could not be restored (%s)"
				% String(tr.get("error", "unknown")))
		else:
			var rejected: int = (tr.get("rejected", PackedStringArray()) as PackedStringArray).size()
			if rejected > 0:
				notes.append("%d travel-library field(s) in this archive are not recognised by this version of Cartalith" % rejected)

	var assets := String(docs.get("library/assets.json", ""))
	if assets != "":
		var ar: Dictionary = bridge.asset_library_restore_document(assets)
		if not bool(ar.get("ok", false)):
			notes.append("the asset library could not be restored (%s)"
				% String(ar.get("error", "unknown")))
		## Ruling FR: no "came back without its images" note any more. The record is MERGED into the device's own library
		## (which keeps its pictures across restarts and world openings), so nothing was lost and there is nothing to re-import.

	## The two drafts, reported rather than restored: `project_open` applied
	## them before this function ran. A slot the archive carried that is NOT in
	## `restored` is the case worth a sentence -- a draft captured on another
	## world's grid is refused rather than scrambled, and silently having no
	## paint back is exactly the failure this whole row is about.
	var restored: PackedStringArray = bridge.last_open_restored
	for pair in [
		["drafts/paint.json", "paint layers", "the painted layers"],
		["drafts/sculpt.json", "sculpt draft", "the sculpt stamps"],
	]:
		if String(docs.get(pair[0], "")) != "" and not restored.has(pair[1]):
			## Two ways to land here and the sentence has to cover both without
			## claiming either: the document's grid is not this world's (the
			## common one, and a refusal rather than a scramble), or its shape
			## is one this build could not read. It is still in the file.
			notes.append("%s in this archive came from a different grid, or in a shape this version of Cartalith could not read, and were left as they are in the file" % pair[2])
	## ET-C4: the labels/overlays adjustment stack. Called unconditionally, like the
	## measurements slot: an ABSENT slot is a genuine "this project has none" and must clear the
	## outgoing project's stack. Then the adjustment panels re-read every layer, because the
	## engine's Terrain/Water stacks arrived with `project_open` and the overlay's just now.
	var oa_note := restore_overlay_adjust_document(String(docs.get(OVERLAY_ADJUST_SLOT, "")))
	if oa_note != "":
		notes.append(oa_note)
	_refresh_adjust_panels()
	## ET-F3: the style-preset variant. Called unconditionally for the overlay stack's reason:
	## an ABSENT slot must drop a variant lit in the outgoing session, or the next save would
	## write it into a project that never had one. After `world_loaded` (inside `load_save`),
	## so the render workspace has already re-read the engine's look.
	var rw := _render_workspace()
	if rw != null:
		var st_note := String(rw.restore_style_document(String(docs.get(STYLE_SLOT, ""))))
		if st_note != "":
			notes.append(st_note)
	return notes

## **Plain words for the first open warning** (Ruling JF leftovers, 2026-12-07). `project_open` reports what an
## older save never wrote as a list of raster file paths: the September fixture raised "the saved substrate is
## incomplete: rasters/flow_discharge.f32, rasters/plate_id.i32, ... missing or damaged -- ...", and the phone toast
## showed it verbatim (the claim and province grids, `rasters/territory.i32` / `provinces.i32: absent`, are the same
## kind). Those reports are TRUE (the files are missing; Ruling JF's Update regenerates them) and stay whole in
## `bridge.last_open_warnings` and the Rust tests; only the sentence shown to the person changes. When JF's card is
## about to be offered (`town_rules_offer` non-empty) the remedy it carries is named, otherwise the one the engine's
## own text gave. Any other warning passes through untouched. Must never hide a warning: a rasters line becomes a
## plainer sentence, never nothing.
func _plain_open_warning(w: String) -> String:
	var offered: bool = bridge.world_gen != null and bridge.world_gen.has_method("town_rules_offer") and not bridge.world_gen.town_rules_offer().is_empty()
	if w.begins_with("the saved substrate is incomplete"):
		return "this older save lacks the saved terrain data that journey planning, trade flows, military, town layouts and the faction economy need" + (" — Choose the new rules, offered next, regenerates it" if offered else " — regenerate the world to use them")
	if w.begins_with("rasters/territory.i32: absent") or w.begins_with("rasters/provinces.i32: absent"):
		return "this older save has no territory or province map" + (" — Choose the new rules, offered next, rebuilds it" if offered else " — Recompute civilisation rebuilds it")
	return w


## Shared by the file-picker path above and `Data ▸ Recent worlds` / the
## Data manager window's own Import ▸ World Data route -- one place remembers
## `current_project_path` and updates the recent-projects list
## (`DCC_SHELL_SPEC.md` §2.1) so neither caller has to duplicate the
## bookkeeping.
##
## **Returns whether the open succeeded, since 2026-09-13 (Lane GATE part B).**
## Every caller used to hide its own welcome/picker surface *before* calling
## this -- unconditionally, on the assumption an open cannot fail in a way
## worth waiting for. `bridge.load_save()` is synchronous (this function's own
## `if` below already blocks on its result), so the assumption cost nothing
## when it held and stranded the user in a bare, world-less main shell the
## moment it did not: `project_open` and its `world_gen.load_save` fallback
## both refuse a corrupt archive, this function's own `refusal` branch below
## already said so (`set_status`/`_show_phone_toast`, unchanged by this fix),
## and there was no longer a welcome screen left for that sentence to land on.
## `open_recent_project()` below passes this straight through so every one of
## its callers (`open_project_dialog.gd::_pick_path()`,
## `phone_project_picker.gd::_pick_world()`, `menus.gd`'s recent-worlds items,
## which never hid anything and are unaffected either way) can hide only once
## they know which surface -- the loaded world, or the one they were already
## showing -- the user should be looking at next.
##
## `warm_on_worker` (2026-12-01): open through `EngineBridge.load_save_warmed` (the opened world warmed on a worker),
## which `open_project_busy` asks for; this function then awaits it, and its own caller must too. `false` (the probes'
## direct calls) opens through the synchronous `load_save` and never waits.
func _load_project(path: String, warm_on_worker: bool = false) -> bool:
	last_open_refusal = ""
	var opened: bool = (await bridge.load_save_warmed(path)) if warm_on_worker else bridge.load_save(path)
	if opened:
		forget_domain_scrolls()   ## another world: every domain's dock starts at the top
		current_project_path = path
		DccSettings.remember_project(path)
		var notes := _restore_project_documents()
		## Ruling EV: regenerate must use the opened world's own seed and size, not the dialog's stale fields.
		new_world_dialog.adopt_opened_world(int(bridge.world_gen.get_seed()), bridge.grid_size(), bridge.last_width_km)
		## Say which format was read when it was the OLD one. The conversion is
		## one-way -- this build reads the reference app's flat layout and
		## writes only the tree -- so a user who round-trips through the
		## browser app needs to know before they save over it, not after.
		## `engine_bridge.gd`'s own comment has stated that rule since
		## 2026-08-26; it was never said to the person it affects.
		##
		## Ahead of the restore notes, not instead of them: a flat archive
		## carries no caller-owned documents at all, so the two sentences are
		## about different halves of the same open and both are owed.
		if bridge.last_open_layout == "flat":
			notes.insert(0, "the older flat format — saving converts it to the project format, which the browser app cannot reopen")
			## Owner Ruling AU: a flat archive's settlements, labels and icons
			## are imported, and `project_open`'s warnings are the report of
			## what did not map. The first line and the count go here; the
			## whole list is `bridge.last_open_warnings`.
			var nw := bridge.last_open_warnings.size()
			if nw > 0:
				notes.insert(1, "%s%s" % [String(bridge.last_open_warnings[0]),
					(" (+%d more import notes)" % (nw - 1)) if nw > 1 else ""])
		elif not bridge.last_open_warnings.is_empty():
			notes.insert(0, _plain_open_warning(String(bridge.last_open_warnings[0])))
		## FX-08b: what waited when the project was saved waits still.
		var waiting := RegenerateCards.summary(bridge.regenerate_unfitted())
		if waiting != "":
			notes.append(waiting)
		if not notes.is_empty():
			var line := "opened %s — %s" % [path.get_file(), " · ".join(notes)]
			set_status("hint", line, "accent")
			## The same phone-invisibility this file's three other failure
			## reports were fixed for: `hint` lives in the hidden
			## `PhoneMenuModel` host on a handset, and "your sculpt draft did
			## not come back" is precisely the sentence a person must not have
			## to go looking for.
			_show_phone_toast(line, null, 5.0)
		_offer_bank_sites.call_deferred()
		return true
	## `GUI_GAP_REGISTER.md` **FI-04**. "see console" names somewhere the person
	## running an exported build cannot look, and it was the *only* thing said
	## about the commonest failure by far: `File ▸ Recent worlds` remembers a
	## path, not a file, so every row in it can outlive what it points at.
	## Measured on all three rows of a real recent list, every one naming a save
	## a previous session had since deleted -- the row attempted, failed and
	## reported a reason that was true of none of them.
	##
	## The distinction is one `file_exists` and it is worth making, because the
	## two have different answers: a missing file is the list's problem and a
	## refused one is the save's.
	##
	## **And it has to be said where the person is looking.** Both sentences
	## went only to `set_status`, and on a handset the status region is hidden
	## inside the `More` list -- the same phone-invisibility the success branch
	## above was already fixed for, on the same function, three lines up.
	## Measured on glass 2026-09-07: opening the owner's own `Werk.zip` (a real
	## 3.5 MB archive that is not a Cartalith save) through the new Android
	## document picker failed correctly, said `missing zip entry: params.json`
	## in the log, and showed the person **nothing at all**.
	##
	## Ruling A is why this now matters rather than merely being untidy: SAF is
	## the first route this shell has ever had to a file it did not write, so
	## "that .zip is not a Cartalith save" stopped being a rare answer.
	var refusal := ("%s is no longer on disk" % path.get_file()) \
		if not FileAccess.file_exists(path) \
		else "could not open %s — %s" % [path.get_file(), bridge.last_open_error if bridge.last_open_error != "" else "the app could not write the file"]
	set_status("hint", refusal, "accent")
	_show_phone_toast(refusal, null, 5.0)
	last_open_refusal = refusal
	return false

## `Data ▸ Recent worlds` submenu entries all call this (`menus.gd`'s
## `_on_recent_world`) -- the exact same load path `open_project_picker()`'s
## own callback uses, just without the file dialog in front of it. Returns
## `_load_project()`'s own success bool -- see that function's header for why
## it has one now, since the picker/welcome-screen callers are the reason.
func open_recent_project(path: String) -> bool:
	if bridge.regenerate_held() and not await _may_lose_waiting_work(path):
		return false
	return await _load_project(path)

## FX-08b: opening anything loses the work that waits after a failed run, so it asks first. Before the busy overlay, which
## would cover the question. True when the user chose to go on.
func _may_lose_waiting_work(path: String) -> bool:
	last_open_refusal = "%s was not opened" % path.get_file()
	var go := [false]
	await confirm_unsaved_world("Open project", "Open %s?" % path.get_file(), "Lose it and open", "", func(): go[0] = true).tree_exiting
	return go[0]

# -- §2.1 Project lifecycle ----------------------------------------------------
#
# Save / Save as… / Autosave / Revert / Close, all of which were disabled
# menu items with "requires a save writer" on them until `cartalith-io` grew
# one (`GUI_GAP_REGISTER.md` FI-01, `SAVEFILE_COMPAT.md`).
#
# One rule runs through all five, and it is the same one `_load_project`
# already followed: `current_project_path` is the single piece of project
# bookkeeping this shell keeps, and every route through here maintains it or
# does nothing.

## The autosave clock. A `Timer` rather than a `_process` accumulator because
## the interval is minutes and the work is a file write -- nothing here wants
## per-frame resolution.
var _autosave_timer: Timer

## `HH:MM` of the last successful autosave **this session**, "" before the
## first one. It lives here rather than up in §11 because the autosave state is
## the `autosave` cell's and no longer the `mid` composite's -- see that
## section's header for which drawing settles it. Also read by
## `confirm_unsaved_world()`'s `LAST AUTOSAVE` row.
##
## (That citation said `_show_project_stats()` for one batch. **No such symbol
## exists anywhere in the project** — `grep -rn '_show_project_stats'` returned
## exactly one hit, the comment itself. Corrected 2026-09-05 by a verifier: the
## row is real, its home was not. Same class as the "cite a test file in a doc
## comment" row — a symbol citation that reads as freshly checked and resolves
## to nothing.)
var _last_autosave_at := ""

## Creates the autosave `Timer`, wires the dirty/saved signals to
## `_refresh_save_status()` and starts the clock per the user's setting
## (`apply_autosave_setting()`). Called once from `_ready()`.
func _setup_autosave() -> void:
	_autosave_timer = Timer.new()
	_autosave_timer.name = "Autosave"
	_autosave_timer.one_shot = false
	_autosave_timer.timeout.connect(_autosave_tick)
	add_child(_autosave_timer)
	## The status slot is one of the seven `DccShell._build_status_bar()`
	## reserves (`STATUS_SLOTS`'s five plus `STATUS_TAIL_SLOTS`'s two). It has
	## exactly five writers, all in this file and all below: three branches of
	## `_refresh_save_status()` and two of `_autosave_tick()`. Measured
	## 2026-09-05 with the comment lines excluded, which this sentence is one of:
	## `grep -n 'set_status("autosave"' shell/app.gd | grep -vc '^[0-9]*:\s*#'`.
	bridge.dirty_changed.connect(func(_d: bool): _refresh_save_status())
	bridge.project_saved.connect(func(_p: String): _refresh_save_status())
	apply_autosave_setting()

## Reads `DccSettings.autosave_enabled()` and starts or stops the clock.
## Called at startup and whenever the menu toggle flips.
func apply_autosave_setting() -> void:
	if _autosave_timer == null:
		return
	if DccSettings.autosave_enabled():
		_autosave_timer.wait_time = DccSettings.autosave_minutes() * 60.0
		_autosave_timer.start()
	else:
		_autosave_timer.stop()
	_refresh_save_status()

## Autosave writes **beside** the project, never over it: a background writer
## that silently replaces the file the user last chose to keep is how an
## autosave feature destroys work instead of protecting it. `world.zip`
## autosaves to `world.autosave.zip`, and recovering is File ▸ Open project…
## on that file.
##
## Skipped when there is nothing to write (no world), nowhere to write it
## (the project has never been saved, so there is no folder the user has
## chosen), or nothing new to write (`bridge.world_dirty` -- see its own doc
## comment for what that does and does not see).
func _autosave_tick() -> void:
	if not bridge.save_api or not bridge.has_world or not bridge.world_dirty:
		return
	if current_project_path == "":
		return
	## **Never while a generate is in flight.** This is a background timer, so
	## unlike every other writer it can fire at any instant -- including while
	## the worker thread holds the engine object. Both halves of the write
	## take `&mut self` on the Rust side (`project_engine_built_documents`
	## builds four documents, `project_save_with_documents` serialises the
	## world), and reaching either through a `Gd<T>::bind()` the worker
	## already holds is the failure `EngineBridge.stale_stages()` refuses for
	## the same reason. The tick is skipped rather than deferred: the next one
	## is minutes away and the world is still dirty, so nothing is lost.
	if bridge.generating:
		return
	## `.ctl`, like every project this build writes. The autosave is a project
	## archive and must be openable by the same picker.
	var target := current_project_path.get_basename() + ".autosave.ctl"
	## Deliberately does **not** clear the dirty flag: the project itself is
	## still unsaved, and an autosave that made File ▸ Save look unnecessary
	## would be worse than no autosave.
	var was_dirty := bridge.world_dirty
	## Same writer AND the same contents as File ▸ Save: `_project_documents()`
	## is shared with `_write_project()`, and `project_save_with_documents` is
	## what `EngineBridge.save_project()` itself calls once there is anything
	## to carry.
	##
	## It used to be `bridge.world_gen.project_save(target)` -- the raw engine
	## call, chosen so the dirty flag survived -- and the comment above it
	## claimed that was "the same writer as File ▸ Save". It was not:
	## `project_save` is `project_save_with_documents(path, {})`, so every
	## autosave dropped the journeys, the paint layers, the sculpt draft and
	## both libraries, and an autosave written in a different format from the
	## manual save is exactly the trap that comment was warning about.
	##
	## `EngineBridge.project_save_with_documents()` rather than
	## `save_project()`, still deliberately: this is the one caller that must
	## NOT clear the dirty flag or emit `project_saved`, because the project
	## the user chose to keep is still unwritten. That wrapper's own doc names
	## this call site as its reason for existing.
	if bool(bridge.project_save_with_documents(target, _project_documents()).get("ok", false)):
		_last_autosave_at = Time.get_time_string_from_system().substr(0, 5)
		set_status("autosave", _autosave_state_text(), "text_faint")
	else:
		set_status("autosave", "autosave failed", "accent")
		## The third of the three phone-invisible failures. The `autosave` slot
		## is a status readout like the other two, so on a handset this said
		## nothing at all -- and the whole value of an autosave is that the
		## person believes it is running. Kept as a toast rather than routed
		## through `_report_failure()`: the `hint` slot belongs to whatever the
		## user last did by hand, and a background writer must not overwrite it.
		_show_phone_toast(
			"Autosave failed — %s could not be written. Your project itself is untouched."
				% target.get_file(), null, 4.5)
	## No `_refresh_status_mid()` here any more. It was called for the composite's
	## `autosave` field, which the `autosave` cell now owns; nothing this function
	## touches is an input of `_refresh_status_mid()` (`bridge.has_world`,
	## `bridge.generating`, `_mid_stage`, `bridge.last_generate_ms`), and each of
	## those four is refreshed by the bridge signal that changes it.
	##
	## Restored through `mark_world_dirty()` rather than by writing the field,
	## so `dirty_changed` fires and the status bar cannot drift out of step
	## with the flag. A no-op on today's code path -- nothing between here and
	## `was_dirty` clears it -- and that is the point: it stays correct if
	## anything on that path ever starts clearing it.
	if was_dirty:
		bridge.mark_world_dirty()

## The interval sentence, read live off the setting every time rather than
## captured once. `DccSettings.autosave_minutes()` is `maxi(1, …)` over
## `user://cartalith_settings.cfg`'s `autosave/minutes`, whose absent-key
## default is **5**; `File ▸ Autosave interval` is the only writer and offers
## `DccMenus.AUTOSAVE_MINUTES` -- `[1, 5, 15]` -- plus `Off`, so **there is no
## one number to print**: the bar states whichever of those is armed. The
## artboard's `every 4 min` is illustrative and 4 is not on the ladder.
##
## `apply_autosave_setting()` arms `_autosave_timer.wait_time` from the same
## call and then refreshes this readout, so the sentence and the clock behind
## it cannot disagree -- and a hand-edited `minutes` outside the ladder is
## reported as it stands rather than rounded, the same rule
## `DccMenus._refresh_autosave_menu()` follows.
func _autosave_interval_text() -> String:
	return "autosave every %d min" % DccSettings.autosave_minutes()

## State 3's slot: the artboard draws `autosave every 4 min · saved 47 s ago`,
## i.e. the interval and the last write together in one cell rather than one
## replacing the other. The second half is the **clock** -- `saved HH:MM` --
## and not the artboard's relative age, because the shell holds the time of the
## write and not its elapsed (`dcc_shell.gd`'s §11 header records what an
## elapsed form would need). Before the first write of a session there is no
## second half and the slot is the interval alone, which is a fact rather than
## a promise of a time that has not happened.
func _autosave_state_text() -> String:
	if _last_autosave_at == "":
		return _autosave_interval_text()
	return "%s · saved %s" % [_autosave_interval_text(), _last_autosave_at]

## Writes the `autosave` cell and nothing else. It used to end in
## `_refresh_status_mid()`, for the composite's own copy of this state; with
## that field gone the call had no input to carry. The one caller that changes
## something `_refresh_status_mid()` reads is `_close_world()`, and
## `EngineBridge.close_world()` emits `world_loaded` before this runs -- whose
## handler already refreshes the composite with `has_world` false.
func _refresh_save_status() -> void:
	if not DccSettings.autosave_enabled():
		set_status("autosave", "" if not bridge.world_dirty else "unsaved changes",
			"text_faint" if not bridge.world_dirty else "accent")
	elif current_project_path == "":
		set_status("autosave", "autosave waiting for a saved project", "text_ghost")
	else:
		## Through the composer, so the interval survives the first successful
		## write. It did not: the tick wrote `autosaved HH:MM` and the next
		## `dirty_changed` -- the very next edit -- landed here and replaced it
		## with the bare interval, so the two halves the artboard draws together
		## could never be on screen at the same time.
		set_status("autosave", _autosave_state_text(), "text_faint")

## A failure the person has to see, on **every** composition.
##
## `set_status("hint", …)` on its own is a desktop-only report, and
## `UNWIRED_FUNCTIONS.md` registered exactly that: on a phone the status bar is
## parked inside the permanently hidden `PhoneMenuModel` host
## (`DccShell._build_phone_shell()`), so a hint written there is reachable only
## by opening MORE and going looking for it -- which nobody does after an action
## they believed had worked. `_show_phone_toast()` is the shell's own
## already-built pill (its three callers before this one were the undo chip's
## feedback and the two coach marks) and returns immediately off the phone, so
## one call site serves both compositions rather than a branch at each site.
##
## `null` for the anchor, deliberately: a failed generate or a refused write is
## not attached to any control, and `_position_phone_toast()` centres a toast
## that has nothing to point at.
##
## 4.5 s rather than the 2.8 s default -- these are sentences to read and act
## on, not the one-word acknowledgement the undo chip shows.
func _report_failure(text: String) -> void:
	set_status("hint", text, "accent")
	_show_phone_toast(text, null, 4.5)

## A conservative upper bound on the bytes a project save is about to need,
## read off what the writer actually stores rather than guessed.
##
## `project_save_with_documents` (`crates/cartalith-godot/src/project_bridge.rs`)
## hands `cartalith_io::SaveFields` five `Vec<f32>` rasters -- heightmap,
## temperature, rainfall, volcanic_field, impact_field -- plus one `u8`
## `strahler_order`, every one of them `gw * gh` long. That is 21 bytes per cell,
## and it over-states the file rather than under-stating it, because
## `cartalith-io`'s `zip_opts()` writes every entry `Deflated`.
##
## Over-stating is the right direction for a refusal. The archive is built whole
## in memory and written once -- that crate's own guarantee that a full disk
## cannot leave a half-written save over a good one -- so the peak demand really
## is the entire archive at once, and a save refused just under the line costs a
## second attempt while one allowed just over it costs the write.
##
## The 4 MiB is a flat allowance for the project layer: the civ roster, the
## timeline, the vault and the caller's own documents are JSON of no fixed size
## and are not modelled here. Named as an allowance rather than dressed up as a
## measurement.
const SAVE_BYTES_PER_CELL := 21
## Flat 4 MiB allowance for the project layer in the pre-save space check; a
## labelled judgement, not a measurement (rationale in the block above).
const SAVE_PROJECT_LAYER_ALLOWANCE := 4 * 1024 * 1024

## `include_lod_tiles` adds the real, exact estimate
## (`EngineBridge.lod_save_pyramid_estimate_bytes()`, ruling 28's own "size
## shown at save time" figure) rather than another guessed constant -- the
## pyramid can be tens of megabytes (`lod_bridge::SAVE_PYRAMID_MAX_LEVEL`'s
## own doc has the measured numbers), and leaving it out of this guard would
## make the guard it belongs to blind to the one option that can legitimately
## push a save over a full volume.
func _save_bytes_needed(include_lod_tiles: bool = false) -> int:
	var g := bridge.grid_size()
	var need := g.x * g.y * SAVE_BYTES_PER_CELL + SAVE_PROJECT_LAYER_ALLOWANCE
	if include_lod_tiles:
		need += bridge.lod_save_pyramid_estimate_bytes()
	return need

## The storage-full guard. `grep` for disk / space / ENOSPC / free-bytes across
## this workspace found nothing at all before this, so a save onto a full volume
## failed inside the engine and surfaced as *"save failed -- see console"* on a
## handset that has no console.
##
## Returns `true` when the write should be refused, having already said why.
##
## **`-1` never blocks.** `EngineBridge.disk_free_bytes()` returns `-1` for "I
## do not know" -- an unmounted volume, a platform whose query refused, or a
## GDExtension older than the binding -- and treating that as "zero free" would
## refuse every save on any build that cannot answer. When it is unknown the
## save proceeds and the real failure surfaces through `_report_failure()`,
## which is the whole reason that path was made visible on the phone first.
func _save_blocked_by_space(path: String, include_lod_tiles: bool = false) -> bool:
	var free := bridge.disk_free_bytes(path)
	if free < 0:
		return false
	var need := _save_bytes_needed(include_lod_tiles)
	if free >= need:
		return false
	var where := path.get_base_dir()
	_report_failure("Not enough space to save: about %s needed, %s free in %s. Free some space, or use File ▸ Save as… somewhere else."
		% [String.humanize_size(need), String.humanize_size(free),
			where if where != "" else path])
	return true

## File ▸ Save project. Falls through to Save as… when the world has never
## been written anywhere -- the behaviour every application has, and the
## reason there is no separate "Save" disabled state to explain.
##
## No dialog on this path, so no checkbox: `_include_lod_tiles_pref` carries
## forward whatever was last chosen in `save_project_as()`'s dialog (ruling
## 28's default, `false`, until that dialog has run once this session).
func save_project() -> void:
	if not bridge.has_world:
		set_status("hint", "no world to save", "accent")
		return
	if current_project_path == "":
		save_project_as()
		return
	_write_project_busy(current_project_path, Callable(), _include_lod_tiles_pref)

## File ▸ Save as… Uses the shell's own browser in its save mode rather than
## a stock `FileDialog`, for the same reason `open_project_picker()` uses the
## gallery: this shell draws its own chrome.
func save_project_as(then: Callable = Callable()) -> void:
	if not bridge.has_world:
		set_status("hint", "no world to save", "accent")
		return
	var suggested := current_project_path.get_file()
	if suggested == "":
		## The reference names its own exports `world_<seed>_<size>.zip`
		## (reference HTML's `exportZip`); the seed half is the part that
		## identifies the world, and the bake size means nothing here.
		suggested = "world_%d.ctl" % bridge.world_gen.get_seed()
	var start := current_project_path.get_base_dir()
	if start == "":
		start = DccSettings.storage_root("projects")
	## Owner rulings 28/29: "optional, default off, with its size shown at
	## save time," home is the save affordance. **No canvas draws this
	## control** -- the owner explicitly authorised building it now anyway as
	## a plain, functionally-worded checkbox (`OUTSTANDING_WORK.md` §2.4), a
	## disclosed exception to this project's usual "GUI needs canvas parity"
	## rule, approved specifically for this row. The size is read once, before
	## the dialog opens, from `lod_save_pyramid_estimate_bytes()` -- exact and
	## instant (it synthesizes nothing), so there is nothing to keep in sync
	## with the checkbox's own on/off state.
	var lod_option := "Include zoomable map tiles"
	var lod_bytes := bridge.lod_save_pyramid_estimate_bytes()
	if lod_bytes > 0:
		lod_option += " (adds about %s)" % String.humanize_size(lod_bytes)
	## Forward-declared so the `on_choose` closure below -- built before the
	## dialog exists -- can still read the checkbox state the dialog ends up
	## holding: `choose_save_path()` returns the `DccBrowseDialog` instance,
	## assigned to `dlg` immediately after, and `on_choose` only fires later,
	## once a person has interacted with it.
	##
	## **Writes `.ctl`; the picker still OPENS `.zip`** (`PROJECT_EXTENSIONS`).
	## Owner decision 2026-09-07. The container is unchanged -- this is a
	## filename, and `SAVEFILE_COMPAT.md` §3 does not constrain one. Asset
	## packs, the atlas cache and tile exports keep `.zip`: they are different
	## artefacts, and renaming them would break formats unrelated to saves.
	var dlg: DccBrowseDialog
	dlg = DccBrowseDialog.choose_save_path(self, "Save project as", "ctl", start,
		"", suggested, func(path: String):
			_include_lod_tiles_pref = dlg != null and dlg.lod_tiles_checked
			if FileAccess.file_exists(path):
				_confirm(
					"Overwrite %s?" % path.get_file(),
					"That file already exists. Saving replaces it.",
					"Overwrite", func(): _write_project_busy(path, then, _include_lod_tiles_pref))
			else:
				_write_project_busy(path, then, _include_lod_tiles_pref),
		lod_option)

## ET-C4: the project-archive slot the labels/overlays adjustment stack is saved in. A
## GDScript-owned (caller-owned) document: the stack is GDScript state (`overlay_adjust.gd`)
## the engine has no view of. **The slot must be registered by the engine**
## (`cartalith_io::DOCUMENT_SLOTS`, Rust): `project_save_with_documents` REFUSES THE WHOLE
## SAVE for a slot it does not know, so `overlay_adjust_document()` writes nothing, and says
## so, on a build whose `project_document_slots()` lacks this name.
const OVERLAY_ADJUST_SLOT := "appearance_overlay_adjust.json"
## `shell/overlay_adjust.gd` (static state); the same preload `look_history.gd` and `map_overlay.gd` use.
const _OverlayAdjust := preload("res://shell/overlay_adjust.gd")
## The overlay-stack revision a "cannot be saved by this build" message was last shown for, so
## an autosave tick does not repeat it every few minutes for the same stack.
var _overlay_adjust_unsaved_told := -1

## The labels/overlays stack as a project document, or `""` when there is nothing to write:
## no entries at all (an untouched project keeps its archive byte-identical -- the same
## omit-when-empty rule as `appearance.json`'s `terrain_adjust` / `water_adjust`; a stack of
## DISABLED entries is user data and is written) or this build's engine does not register
## `OVERLAY_ADJUST_SLOT` (then the person is told once per stack revision, because a silent
## drop is how an edit goes missing). The text is the stack's saved form, `{"entries":[...]}`.
func overlay_adjust_document() -> String:
	if _OverlayAdjust.entry_count() == 0:
		return ""
	if not overlay_adjust_persists():
		if _overlay_adjust_unsaved_told != _OverlayAdjust.revision:
			_overlay_adjust_unsaved_told = _OverlayAdjust.revision
			_report_failure("Labels & overlays adjustments were not saved: this version of Cartalith cannot store them in the project file.")
		return ""
	return _OverlayAdjust.get_stack_json()

## Whether this build's project format can store the labels/overlays stack at all, i.e. the engine
## registers `OVERLAY_ADJUST_SLOT` (`project_document_slots()`): `1` yes, `0` no, `-1` not known
## yet. `project_document_slots()` is a `&self` engine call, so it must not run while a generate holds
## the engine (`Gd<T>::bind() failed`, measured: the adjustment panel asked on every rebuild, and
## the overlay layer rebuilds mid-generate). The registry is a compile-time list that cannot change
## in a session, so the first answer taken while idle is kept; until then, and while generating,
## the answer is `-1` and the panel says nothing rather than guessing.
func overlay_adjust_persists_state() -> int:
	if _overlay_slot_state < 0 and not bridge.generating:
		_overlay_slot_state = 1 if bridge.project_document_slots().has(OVERLAY_ADJUST_SLOT) else 0
	return _overlay_slot_state

## `overlay_adjust_persists_state()` as a bool for the writer: true only for a known `1`.
## `overlay_adjust_document()` writes nothing when it is false.
func overlay_adjust_persists() -> bool:
	return overlay_adjust_persists_state() == 1

## Cached answer of `overlay_adjust_persists_state()`; `-1` until first asked while idle.
var _overlay_slot_state := -1

## ET-F3 (`EDITING_TOOLS_SCOPE.md` section 7): the project-archive slot recording which
## style-preset VARIANT is lit, `{"preset": <tile name>, "variant": "dark"|"light"|"pastel"}`
## (`RenderWorkspace.style_document()`). Caller-owned like `OVERLAY_ADJUST_SLOT`, and
## registered in `cartalith_io::DOCUMENT_SLOTS` for the same reason: an unregistered slot
## refuses the whole save.
const STYLE_SLOT := "appearance_style.json"
## Cached `project_document_slots().has(STYLE_SLOT)`: `1` yes, `0` no, `-1` not asked yet
## (asked only while idle -- the same `&self`-call-while-generating hazard
## `overlay_adjust_persists_state()` documents).
var _style_slot_state := -1

## The render workspace (nested in the cartography one), or `null` before it is built.
## `_restore_look()` finds it the same way.
func _render_workspace() -> RenderWorkspace:
	for ws in _workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			return ws._render
	return null

## The style-variant document for `STYLE_SLOT`, or `""` when there is nothing to write: no
## variant lit (a base preset, Custom, an untouched project -- which is what keeps their
## archives byte-identical), no render workspace, or an engine that does not register the
## slot (then the person is told, once per session, because writing nothing is a silent loss
## of the variant and writing it would refuse the whole save).
func style_document() -> String:
	var rw := _render_workspace()
	if rw == null:
		return ""
	var doc: String = rw.style_document()
	if doc == "":
		return ""
	if _style_slot_state < 0 and not bridge.generating:
		_style_slot_state = 1 if bridge.project_document_slots().has(STYLE_SLOT) else 0
	if _style_slot_state != 1:
		if _style_slot_state == 0 and not _style_unsaved_told:
			_style_unsaved_told = true
			_report_failure("The map style variant was not saved: this version of Cartalith cannot store it in the project file.")
		return ""
	return doc

## Whether `style_document()` has already said this build cannot save the variant.
var _style_unsaved_told := false

## The other end of `overlay_adjust_document()`: replace the overlay stack with the archive's,
## or CLEAR it when the archive has none (an old project, or one saved with an empty stack,
## opens with no overlay stack -- the outgoing project's must not follow the reader in).
## Goes through `ViewportHost.set_overlay_adjust` so the province-border shader follows. Returns
## a sentence for the open's notes when the archive's stack was refused (nothing is then
## applied and the overlay opens unadjusted), else `""`.
func restore_overlay_adjust_document(text: String) -> String:
	var note := ""
	var json := "{\"entries\":[]}"
	if text != "":
		var probe := JSON.new()
		if probe.parse(text) == OK and probe.data is Dictionary:
			json = text
		else:
			note = "the labels & overlays adjustments could not be read"
	if text == "" and _OverlayAdjust.entry_count() == 0:
		return ""   ## nothing to clear: no needless revision bump, no redraw
	if viewport != null:
		var r: Dictionary = viewport.set_overlay_adjust(json)
		if not bool(r.get("ok", false)):
			viewport.set_overlay_adjust("{\"entries\":[]}")
			note = "the labels & overlays adjustments in this archive were refused (%s)" % String(r.get("error", "unknown"))
	else:
		var r2: Dictionary = _OverlayAdjust.set_stack_json(json)
		if not bool(r2.get("ok", false)):
			_OverlayAdjust.clear()
			note = "the labels & overlays adjustments in this archive were refused (%s)" % String(r2.get("error", "unknown"))
	return note

## Empty the overlay stack because a DIFFERENT project is now on screen (a close; NOT a generate,
## which keeps the stack as the engine keeps its own, see `generation_finished`): a stack
## belongs to its project. Not called on `world_loaded`, which also fires for
## a centring pass, a fjord carve, an applied asset pack -- the same project -- where the
## stack must survive; a project OPEN clears it through `restore_overlay_adjust_document`.
func _clear_overlay_adjust() -> void:
	if _OverlayAdjust.entry_count() == 0:
		return
	if viewport != null:
		viewport.set_overlay_adjust("{\"entries\":[]}")
	else:
		_OverlayAdjust.clear()
	_refresh_adjust_panels()

## Re-read every adjustment panel from its owner (a project open or a new world replaced the
## stacks under it). A read, never a write.
func _refresh_adjust_panels() -> void:
	for ws in _workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			ws._render.on_adjust_restored()

## Every caller-owned document that belongs in the archive, `{slot: json_text}`
## over the slots `bridge.project_document_slots()` registers.
##
## **Both writers call this** -- `_write_project()` (File ▸ Save / Save as…)
## and `_autosave_tick()`. They used to differ: the manual path collected
## journeys and the autosave path called the raw engine `project_save`, which
## `project_bridge.rs` implements as `project_save_with_documents(path, {})`
## -- an empty document map. So every autosave silently wrote an archive with
## no journeys, no paint layers, no sculpt draft and neither library in it,
## and the one archive a person reaches for after a crash was the lossy one.
##
## Two owners, merged here and nowhere else:
##
##   * the ENGINE's four (`drafts/paint.json`, `drafts/sculpt.json`,
##     `library/assets.json`, `library/travel.json`) via
##     `project_engine_built_documents()`, whose own doc calls itself "the
##     call a Save command should make"; a slot with nothing to write is
##     absent rather than empty, so this cannot pad the archive;
##   * the SHELL's two: since 2026-09-03, `annotations/measurements.json`, whose
##     payload is a mode, the grid points that were clicked and the reading they
##     produced -- the engine models none of that as retained state: its
##     measure functions are stateless queries over points the *caller* owns
##     (`measure_bridge.rs`), so `right_dock.gd` is the only thing that has
##     them. `library/settlement_types.json` joined 2026-09-21
##     (`lazy-riding-piglet.md` Batch D) for the identical reason: a
##     settlement type is authored data `SettlementTypeStore` alone models.
##     `entities/journeys.json` is NOT one of these any more --
##     `STORY_PLANNING_SCOPE.md` SP-1 gave it a real engine type and moved it
##     into `ENGINE_OWNED_SLOTS`, so `journey_planner_view.gd::
##     journeys_document()` below is stubbed to always return `""` and this
##     merge adds nothing for it (that function's own doc comment has the
##     detail).
##
## The two sets never collide (`project_engine_built_documents()`'s own
## guarantee: none of its four is a slot GDScript writes), so this is a merge
## and not a precedence question.
func _project_documents() -> Dictionary:
	var documents: Dictionary = bridge.project_engine_built_documents()
	## ET-C4: the labels/overlays adjustment stack, omitted when empty so an
	## untouched project's archive is byte-identical (see `overlay_adjust_document`).
	var oa_doc := overlay_adjust_document()
	if oa_doc != "":
		documents[OVERLAY_ADJUST_SLOT] = oa_doc
	## ET-F3: the style-preset variant, omitted when none is lit (see `style_document`).
	var st_doc := style_document()
	if st_doc != "":
		documents[STYLE_SLOT] = st_doc
	if journey_planner_view != null:
		var doc := journey_planner_view.journeys_document()
		if doc != "":
			documents["entities/journeys.json"] = doc
	if right_dock_ctrl != null and right_dock_ctrl.has_method("measurements_document"):
		var meas := String(right_dock_ctrl.measurements_document())
		if meas != "":
			documents["annotations/measurements.json"] = meas
	## PC-10: the Context panel's bookmarks (Ruling DY: "In the world file"); omitted when there are none.
	var bm := bookmarks_document()
	if bm != "":
		documents[BOOKMARKS_SLOT] = bm
	## PC-6 (PQ5, Ruling DY): the assistant conversation, only while "Save the assistant conversation with the
	## world" is on and only when this engine build registers the slot (`project_document_slots()`): a build
	## without it is refused by the engine ("not a slot the project format defines"), which would fail the WHOLE
	## save, so it is skipped here and the preference simply has no file to write to yet.
	var conv: String = assistant_window.conversation_document() if assistant_window != null else ""
	if conv != "" and bridge.project_document_slots().has(assistant_window.CONVERSATION_SLOT):
		documents[assistant_window.CONVERSATION_SLOT] = conv
	## `lazy-riding-piglet.md` Batch D. `SettlementTypeStore` is a static
	## store (`trade_store.gd`'s own shape), so this reads it directly rather
	## than through the window -- the library survives the window being
	## closed, the same way `TradeStore`'s cache survives every window that
	## reads it.
	var stypes := SettlementTypeStore.document()
	if stypes != "":
		documents["library/settlement_types.json"] = stypes
	return documents

## A small thumbnail of the current map view for the archive's `preview.png`
## slot (`SAVEFILE_COMPAT.md`'s own comment: "a thumbnail; not map data").
## Captured here rather than in Rust because nothing on that side has a
## rendered world texture at save time (`EngineBridge.save_project()`'s own
## doc) -- this shell does, in `viewport`.
##
## 256 px on the longer edge, aspect preserved: enough to recognise a world
## by its coastline in a recents list, small enough that a dozen of them cost
## nothing next to a multi-megabyte archive. Not a figure taken from a spec --
## none of the reachable documents name a thumbnail size -- disclosed here as
## a choice rather than a measurement.
##
## Returns an empty `PackedByteArray` (which writes no `preview.png` entry at
## all -- `project_save_with_documents`'s own contract) whenever there is
## nothing sensible to capture: headless, where `get_viewport().get_texture()`
## is a no-op (`MISTAKES.md`'s pixel-probe row), no viewport host yet, or a
## degenerate rect.
const PREVIEW_THUMBNAIL_MAX_PX := 256

## Grabs the map area of the window as a PNG thumbnail for the project's
## `preview.png` (<= `PREVIEW_THUMBNAIL_MAX_PX` on the long edge). Returns an
## empty array, never an error, when nothing sensible can be captured -- the save
## then simply carries no preview.
func _capture_preview_png() -> PackedByteArray:
	if DisplayServer.get_name() == "headless":
		return PackedByteArray()
	if viewport == null:
		return PackedByteArray()
	## The framebuffer is in physical px and `get_global_rect()` in canvas units; under a tablet's dp
	## unit (MS-1 S2, spec §2.6 and R5) the crop is mapped through the viewport's final transform, which
	## is the identity wherever no unit is applied.
	var rect: Rect2 = get_viewport().get_final_transform() * viewport.get_global_rect()
	if rect.size.x < 1.0 or rect.size.y < 1.0:
		return PackedByteArray()
	var root := get_viewport()
	var region := Rect2i(Vector2i(rect.position), Vector2i(rect.size)) \
		.intersection(Rect2i(Vector2i.ZERO, Vector2i(root.get_texture().get_size())))
	if region.size.x < 1 or region.size.y < 1:
		return PackedByteArray()
	## A second look at the shell's own canvas, not a copy of the screen: dialogs, menus and the busy card are drawn on
	## canvases of their own and so are not in it. Until 2026-12-23 it was the last frame, and the project's picture showed
	## whatever lay over the map, with "Save and exit" always the exit question. `force_draw(false)` draws it now and does
	## not present a frame, so nothing flickers.
	var cam := SubViewport.new()
	cam.size = region.size
	cam.disable_3d = true
	cam.world_2d = root.find_world_2d()
	cam.canvas_transform = Transform2D(0.0, -Vector2(region.position)) * root.get_final_transform() * root.canvas_transform
	cam.canvas_item_default_texture_filter = root.canvas_item_default_texture_filter
	cam.msaa_2d = root.msaa_2d
	cam.render_target_update_mode = SubViewport.UPDATE_ONCE
	root.add_child(cam)
	viewport.show_place_ring(false)
	RenderingServer.force_draw(false)
	viewport.show_place_ring(true)
	var img := cam.get_texture().get_image()
	cam.free()
	if img == null:
		return PackedByteArray()
	var w := img.get_width()
	var h := img.get_height()
	var scale: float = float(PREVIEW_THUMBNAIL_MAX_PX) / float(maxi(w, h))
	if scale < 1.0:
		img.resize(maxi(1, roundi(w * scale)), maxi(1, roundi(h * scale)), Image.INTERPOLATE_LANCZOS)
	if img.get_format() != Image.FORMAT_RGBA8:
		img.convert(Image.FORMAT_RGBA8)
	return img.save_png_to_buffer()

## The files the user was told of that their library record is not this version's (`_write_project`): once for each is enough.
var _library_told := {}

## The one place a project is actually written. Everything above routes here
## so the bookkeeping -- `current_project_path`, the recents list, the status
## line, the optional continuation -- happens once.
##
## `include_lod_tiles` is owner rulings 28/29's checkbox state, read out of
## `save_project_as()`'s dialog (or carried forward from it by
## `save_project()`'s quiet re-save path) -- `false` unless a caller passes
## it explicitly, matching ruling 28's own default.
##
## `preview_override` (2026-10-12, `_write_project_busy`): a thumbnail captured by the caller. Null
## (every direct caller) captures it here, as before. The busy path captures it first, so the picture is
## the map as it was when the user pressed Save.
func _write_project(path: String, then: Callable = Callable(), include_lod_tiles: bool = false,
		preview_override: Variant = null) -> void:
	var documents := _project_documents()
	## Checked before the writer is called, not after it fails: the engine
	## assembles the whole archive in memory first, so a doomed save on a full
	## volume costs a full serialisation before anyone hears about it.
	if _save_blocked_by_space(path, include_lod_tiles):
		return
	var preview_png: PackedByteArray = preview_override if preview_override is PackedByteArray \
		else _capture_preview_png()
	if not bridge.save_project(path, documents, preview_png, include_lod_tiles):
		## **Was "save failed -- see console".** That named somewhere an exported
		## Android build has no way to reach, which is the half of
		## `BUILD_ANSWERS.md` §4's storage/failure gap that cost nothing to fix.
		## What replaces it says the one thing that is certain -- the engine
		## builds the archive whole and writes it once, so an existing file at
		## this path is untouched (`project_bridge.rs`'s own guarantee) -- and
		## then names the two things a person can actually do. The specific
		## engine-side reason is pushed as a warning by
		## `EngineBridge.save_project()` and is not returned to this caller;
		## see the note in the return report for the one-line change that would
		## let this sentence carry it.
		_report_failure("Could not save %s. Nothing already on disk was changed. Check the folder still exists and can be written to, or use File ▸ Save as… to pick another."
			% path.get_file())
		return
	current_project_path = path
	DccSettings.remember_project(path)
	set_status("hint", "saved %s" % path.get_file(), "text_ghost")
	if bridge.library_left_out and not _library_told.has(path):
		_library_told[path] = true
		_report_failure("Saved %s, but it does not list the pictures in your asset library: its own list was made by another version of Cartalith and was kept as it is."
			% path.get_file())
	_refresh_save_status()
	if then.is_valid():
		then.call()

## `_write_project` under the busy overlay ("saving project…"): what File ▸ Save, Save as… and the
## unsaved-world prompt's Save call, so the window shows the card instead of freezing on whatever was
## last drawn. The thumbnail is captured FIRST, while the last drawn frame is still the map (see
## `_write_project`'s `preview_override`). `then` still runs inside `_write_project`, on success
## only, exactly as before -- so it runs while the overlay is up; a `then` that starts a generate
## nests under it through the depth counter. `_write_project` itself stays synchronous for its
## direct callers (probes write then immediately reopen).
func _write_project_busy(path: String, then: Callable = Callable(), include_lod_tiles: bool = false) -> void:
	var preview := _capture_preview_png()
	await busy_run("saving project…", _write_project.bind(path, then, include_lod_tiles, preview))

## Takes over text that was typed but not entered, in every open window. For "Save and …" in the unsaved-work question only:
## what is not in the file then is gone. The shell's fields write when the focus leaves them, so it is taken from them. **Never
## on a save after which the user goes on** (Ctrl+S, Share project): without the cursor the next keys are the shell's, and
## Delete and Enter then deleted a town (2026-12-23).
func _commit_typed_text() -> void:
	var open: Array = [get_viewport()]
	open.append_array(get_viewport().get_embedded_subwindows())
	open.append_array(PopoutHost.native_windows(get_tree()))
	for vp in open:
		var field = (vp as Viewport).gui_get_focus_owner()
		if field is LineEdit or field is TextEdit:
			field.release_focus()

## `_load_project` under the busy overlay ("opening project…"), returning its success bool (false
## if the call aborted). For Recent worlds, Revert and, since 2026-11-14, both pickers' world
## cards (`open_project_dialog.gd::_pick_path()`, `phone_project_picker.gd::_pick_world()`). The
## pickers used to call `open_recent_project()` synchronously, on the reasoning that the overlay
## would draw underneath their embedded window; `busy_overlay.gd::_mute_subwindows` has since
## mirrored the card into every open embedded window, and the synchronous open was what the owner
## saw on the Pad 3 as a frozen welcome screen (about 10 s with no frame change; measured in
## `_pick_path()`'s comment). They now await this and still hide only on success.
func open_project_busy(path: String) -> bool:
	## 2026-12-01: the opened world is warmed on a worker under the overlay (`EngineBridge.load_save`'s `warm_on_worker`).
	if bridge.regenerate_held() and not await _may_lose_waiting_work(path):
		return false
	var ok: Variant = await busy_run("opening project…", _load_project.bind(path, true))
	return ok is bool and ok

## ── Ruling HN (owner, 2026-11-23): an older world is offered towns on the bank, once ──
##
## A world saved before `civ.bank_sites` existed opens with the switch off (its towns stay where they were drawn).
## Opening one shows this card, once per world: Update turns the switch on through the ordinary parameter write, so
## every unfrozen town is laid out again on its river's bank and a frozen town stays as saved and reports the rules
## change (`engine_bridge.gd::param_write` emits `urban_params_changed`); Keep leaves the world alone. Either answer
## is remembered for that world (`DccSettings.bank_offer_answer`, by the engine's world key), so it is never asked
## again; Keep writes no parameter, so it is not taken as the user's rule for the next new world (Ruling EV).
##
## **Not a dialog**: a card over the map's top edge, never exclusive, so the map, the menus and every tool work while
## it is up, and it can simply be left. It is a child of the shell, so a class change (MS-1) keeps it.
## Asked only where the engine says there is something to offer (`WorldGen.bank_sites_offer`: a save without the key,
## the switch still off, a world with its substrate and a settlement).
## **Ruling JF (owner, 2026-12-06)** made the card speak of every generation rule the save predates. Since the owner's
## answer of 2026-12-24 ("ask what new rules to apply with tick boxes") its button opens the question Generate asks
## (`RegenerateCards.ask` over `EngineBridge.rules_question`): one list, and the card is only its notice at opening. A
## save that lacks nothing but the three town switches still gets Update, which needs no Generate.
const BANK_OFFER_TEXT := "This world was made before towns sat on the bank — update?"
## Ruling HS (2026-11-23): the same card for a world made after towns sat on the bank but before the setback
## (`WorldGen.town_rules_offer` lists only the two setback switches).
const SETBACK_OFFER_TEXT := "This world was made before coastal and floodplain markets were placed by their hazards — update?"
## Ruling JF (owner, 2026-12-06): the same card for a world whose save predates any other generation rule
## (`WorldGen.town_rules_offer`; `civ.border_friction`, straight province borders on a regenerate, was the owner's case).
const RULES_OFFER_TEXT := "This world was made by older generation rules. Do you want newer ones?"
const RULES_OFFER_YES := "Choose the new rules…"
const RULES_OFFER_NOTE := "You choose which ones, and the world is then generated again. Generate world asks the same later."
## What Edit ▸ Undo calls the ticked rules of the question before Generate (`take_rules`).
const RULES_UNDO_LABEL := "New rules"
## The three switches the card offered before Ruling JF (Rulings HN, HS); any other key makes it the JF card.
const TOWN_OFFER_RULES := ["civ.bank_sites", "urban_coastal_setback", "urban_floodplain_setback"]
const BANK_OFFER_W := 420.0  ## The card's width where the window allows it, dp. A judgement: the sentence in two lines.
const BANK_OFFER_TOP := 64.0  ## Below the menu bar or the phone's status row, dp. A judgement.
const BANK_OFFER_TOUCH_MIN := 44.0  ## The touch floor for its two buttons, dp (`DccTheme.PHONE_TAP_MIN`'s rule).
var _bank_offer: PanelContainer

## Offers the user the town-rule switches (river-bank sites or the coastal setback) when the engine has one to offer and
## the user has not answered it before. It builds a card with the two choices (Update, Keep as it is), puts it above the
## phone's toasts and places it under the top bar. Never changes a setting itself: only the buttons do, and an answer is
## recorded either way.
func _offer_bank_sites() -> void:
	_close_bank_offer()
	if bridge.world_gen == null or bridge.generating or not bridge.world_gen.has_method("bank_sites_offer"):
		return
	var key := String(bridge.world_gen.bank_sites_offer())
	if key == "" or DccSettings.bank_offer_answer(key) != "":
		return
	var card := PanelContainer.new()
	card.name = "BankSitesOffer"
	card.z_index = 60  ## Above the phone's toasts (50): it carries buttons.
	var box := DccTheme.panel("raised")
	box.set_corner_radius_all(8)
	box.set_content_margin_all(12)
	card.add_theme_stylebox_override("panel", box)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 8)
	card.add_child(col)
	var keys: PackedStringArray = bridge.world_gen.town_rules_offer() if bridge.world_gen.has_method("town_rules_offer") else PackedStringArray(["civ.bank_sites"])
	var bank := keys.has("civ.bank_sites")
	var jf := _rules_beyond_towns(keys)
	var msg := DccTheme.label(RULES_OFFER_TEXT if jf else (BANK_OFFER_TEXT if bank else SETBACK_OFFER_TEXT), "text_bright", _pfont(11.5) if _phone else DccTheme.FS_BODY)
	msg.name = "BankSitesOfferText"
	msg.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	col.add_child(msg)
	var note_text: String = RULES_OFFER_NOTE if jf else (("Towns are laid out again on their river's bank. Frozen towns stay as they are." if keys.size() == 1 else "Towns are laid out again on their river's bank, their markets at the water unless a hazard sets them back. Frozen towns stay as they are.") if bank else "Markets come to the water unless storm surge, a cliff, marsh or a floodplain sets them back. Frozen towns stay as they are.")
	var note := DccTheme.label(note_text, "text_secondary", _pfont(9.5) if _phone else DccTheme.FS_SMALL)
	note.name = "BankSitesOfferNote"
	note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	col.add_child(note)
	## Phone: the two buttons stack; elsewhere they sit in a row.
	var row: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	col.add_child(row)
	var yes := DccWidgets.action(row, RULES_OFFER_YES if jf else "Update", _answer_bank_offer.bind(key, true, keys), true)
	yes.name = "BankSitesOfferYes"
	var no := DccWidgets.action(row, "Keep as it is", _answer_bank_offer.bind(key, false, keys))
	no.name = "BankSitesOfferNo"
	for b in [yes, no]:
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		if DccTheme.is_touch():
			b.custom_minimum_size.y = maxf(b.custom_minimum_size.y, float(_pscale(BANK_OFFER_TOUCH_MIN)) if _phone else BANK_OFFER_TOUCH_MIN)
	add_child(card)
	_bank_offer = card
	_place_bank_offer()
	get_viewport().size_changed.connect(_place_bank_offer)

## Centres the card under the top bar at the width the window allows (16 dp gutters), its height the content's.
func _place_bank_offer() -> void:
	if _bank_offer == null or not is_instance_valid(_bank_offer):
		return
	var screen: Vector2 = get_viewport_rect().size
	var k: float = float(_pscale(1000)) / 1000.0 if _phone else 1.0
	var w: float = minf(BANK_OFFER_W * k, screen.x - 32.0 * k)
	## A wrapping label reports the height of one word a line until it has a width, and the card took that height
	## (2 077 px on the desktop, first run): each label is given the card's inner width, then the card its content's.
	for l in _bank_offer.find_children("*", "Label", true, false):
		(l as Label).custom_minimum_size.x = w - 24.0
	_bank_offer.custom_minimum_size.x = w
	var top: float = BANK_OFFER_TOP * k
	## The phone's top bar (its title pill under the status row) reaches lower than 64 dp: on the 6T the card was drawn
	## over the bar's title (device pass 2026-12-12, frame `s08.jpg`). Below the shell's own top reserve, the same
	## number the map's floating chrome clears (`phone_content_insets`), plus the 8 dp gap a judgement keeps.
	if _phone:
		top = maxf(top, float(phone_content_insets()["top"]) + 8.0 * k)
	_bank_offer.position = Vector2((screen.x - w) * 0.5, top)
	_bank_offer.reset_size()
	_bank_offer.reset_size.call_deferred()

## Removes the bank-sites offer card and its resize connection, if there is one, so it cannot leak a handler.
func _close_bank_offer() -> void:
	if _bank_offer != null and is_instance_valid(_bank_offer):
		if get_viewport().size_changed.is_connected(_place_bank_offer):
			get_viewport().size_changed.disconnect(_place_bank_offer)
		_bank_offer.queue_free()
	_bank_offer = null

## Whether the offered `keys` hold a rule beyond HN's and HS's town switches (Ruling JF's card).
func _rules_beyond_towns(keys: PackedStringArray) -> bool:
	for k in keys:
		if not TOWN_OFFER_RULES.has(k):
			return true
	return false

## Where this form's undo lives, for prose: the phone has no menu bar, so Edit ▸ Undo is no place it can send a reader to;
## it undoes from the undo button on the map (the owner's follow-up to Ruling JF, `OUTSTANDING_WORK.md`'s JF leftovers).
func undo_where() -> String:
	return "the undo button on the map" if is_phone() else "Edit ▸ Undo"

## The card's two buttons. The answer is recorded first, so the card is never shown twice. For the town switches (`keys`)
## Update writes today's default for each as ONE Edit ▸ Undo step; the towns are laid out again at once. For any other
## older rule it opens the question of Generate world, whose boxes decide. Never writes anything on "Keep as it is".
func _answer_bank_offer(key: String, yes: bool, keys: PackedStringArray = PackedStringArray(["civ.bank_sites"])) -> void:
	DccSettings.set_bank_offer_answer(key, "yes" if yes else "no")
	_close_bank_offer()
	if not yes:
		return
	if _rules_beyond_towns(keys):
		_run_pipeline()
		return
	if _write_rules(keys, "Update"):
		set_status("hint", ("towns now stand on their river's bank; frozen towns are unchanged" if keys.has("civ.bank_sites") else "markets now stand by their hazards; frozen towns are unchanged"), "accent")

## The answer of the question before Generate, just before the run: keeps which boxes were left unticked (`left`, by id) in
## the project, then writes the rules of the others as one undo step. `false` when that failed; then nothing is written
## and the run must not start. `_rules_after_run` takes all of it back when the run is refused or fails. A project with
## older land and no box is answered too (Ruling LC item 78), so that it is not warned about land it then no longer has.
func take_rules(left: PackedStringArray) -> bool:
	var rules := bridge.rules_question()
	if rules.is_empty() and not bool(bridge.regenerate_plan().get("older_land", false)):
		return true
	var keys := PackedStringArray()
	for r in rules:
		if not left.has(String(r["id"])):
			keys.append_array(r["keys"])
	var dirty: bool = bridge.world_dirty
	bridge.rules_answer(left)
	if not keys.is_empty() and not _write_rules(keys, RULES_UNDO_LABEL):
		bridge.rules_answer_undo()
		return false
	_rules_taken = {"group": 0 if keys.is_empty() else undo_groups.undo_top_id(), "dirty": dirty}
	return true

## The answer the run under way was given (`take_rules`): its undo group (0: nothing was ticked) and whether the project had
## unsaved changes before. `{}` when no rule was asked about.
var _rules_taken := {}

## A run that was refused or failed leaves the project's settings and its answer as they were, so the question comes again; one
## that worked keeps them.
func _rules_after_run(ok: bool) -> void:
	var taken := _rules_taken
	_rules_taken = {}
	if taken.is_empty():
		return
	var id := int(taken["group"])
	if ok:
		undo_groups.held_param_moved(id, "peak_m")
		return
	if id != 0 and not undo_groups.take_back(id):
		push_error("Cartalith: the new rules of a run that failed could not be taken back.")
		return
	bridge.rules_answer_undo()
	bridge.world_dirty = bool(taken["dirty"])

## The last run once more after it failed (`EngineBridge.regenerate_again`), with the question about newer rules when the
## project still has older ones: the failed run left them as they were.
func _generate_again() -> void:
	var rules := bridge.rules_question(bridge.last_request)
	if rules.is_empty():
		bridge.regenerate_again()
		return
	RegenerateCards.ask(self, {"ok": true, "kept": [], "lost": []}, rules, func(left) -> void:
		if take_rules(left):
			bridge.regenerate_again())

## Writes today's default (`get_param_info`'s `default`) for each of `keys` through the grouped undo (`undo_group.gd`), so
## all of it is ONE Edit ▸ Undo step called `label`. `false`, with the reason in the status bar and nothing changed, when a
## write is refused.
func _write_rules(keys: PackedStringArray, label: String) -> bool:
	var why: String = undo_groups.begin(label, maxi(keys.size() + 1, undo_groups.MAX_MEMBERS))   # + 1: `peak_m`, below
	if why == "":
		if keys.has("peak_auto"):
			undo_groups.hold_param("peak_m")   # first: writing it ends `peak_auto` (`WorldGen.set_params`)
		for k in keys:
			var info: Dictionary = bridge.param_info(k)
			if not info.has("default") or not undo_groups.write_param(k, info["default"]):
				why = undo_groups.last_reason if undo_groups.last_reason != "" else "no default for %s" % k
				undo_groups.abort(why)
				break
	if why == "":
		var c: Dictionary = undo_groups.commit()
		why = "" if bool(c.get("ok", false)) else String(c.get("reason", "the change could not be grouped"))
	if why != "":
		set_status("hint", "the new rules could not be applied: %s" % why, "accent")
		return false
	bridge.mark_world_dirty()
	return true

## File ▸ Revert to last save. Throws the in-memory world away and reloads
## the file, which is exactly `_load_project` on the current path -- the
## confirm in front of it is the whole feature, since the discard is
## irreversible and the button sits two rows under Save.
func revert_to_saved() -> void:
	if current_project_path == "":
		set_status("hint", "this world has never been saved", "accent")
		return
	_confirm(
		"Revert to last save?",
		"Everything since the last save of %s is discarded." % current_project_path.get_file(),
		"Revert", func(): open_project_busy(current_project_path))

## `File ▸ New world from selection…` -- `EngineBridge.region_new_world()`, over
## `ops_bridge.rs::region_new_world` and the reference's `#regionNewWorldBtn`.
## The row and why it is in File are `menus.gd::ID_NEW_WORLD_FROM_SELECTION`'s.
##
## **The confirm is not optional here, and it is the reason this function
## exists at all rather than the menu calling the bridge.** The wrapper's own
## doc states the debt -- *"A caller must ask first; this does not, for the
## same reason `generate()` does not"* -- and the reference's handler opens
## with a `confirm()` before it touches anything. `_center_landmasses()` is the
## shape this follows: what is destroyed goes in the prose, what survives goes
## in the foot, and the answer is named after what it does rather than "OK".
##
## **The destroyed list is the engine's, read at the symbol, not a guess.**
## `region_new_world` calls `release_world()` then `absorb()`, and `absorb`
## installs fresh `sculpt`/`icons`/`civ_tools`/`paint`/`labels`/`infra` at the
## new dimensions plus the `undo`/`redo`/`ledger`/`bake.finalized`/
## `landmark_store` resets; `release_world`/`absorb` clear the vault's
## `links`/`snapshots`. `_verify_region_probe.gd` asserts the icon, label,
## marquee, undo and finalize clears against the real cdylib, and the civ layer
## is *recomputed* over the new terrain rather than carried, which is why the
## prose says "replaced" for it and "discarded" for the rest. Two more go on
## the shell side and are named too: this path emits `generation_finished`, and
## `journey_planner_view.gd` clears saved journeys on it while `right_dock.gd`
## clears saved measurements.
##
## **No tile size is offered.** The reference's `#refSize` select (1024 / 2048 /
## 4096) has no equivalent on a menu row, and the wrapper's `0` already means
## the reference's own default of 1024 -- a second tile-size control beside
## Data ▸ Export ▸ Maps' would be the "two pickers over one concept" shape this
## shell keeps having to undo. A caller that wants to choose belongs in that
## panel, next to the marquee's other consumer.
##
## Three pre-flight refusals, matching the menu row's own four gates so a
## command-index hit (which is indexed off the BUILT state, before
## `about_to_popup` disables anything) lands on the same sentence the row would
## have carried. Everything past the confirm is the engine's: all five of its
## refusals are checked before the first mutating line, and each arrives as
## `generation_finished(false)` with `bridge.last_summary` carrying the
## engine's own words, which `_report_failure()` already puts on screen and on
## a phone toast.
func new_world_from_selection() -> void:
	if not bridge.has_world:
		set_status("hint", "no world to resample", "accent")
		return
	if bridge.generating:
		return
	## Same `has_method` check `confirm_unsaved_world()` already uses for
	## `get_seed()` below -- without it, a stale cdylib missing this binding
	## would raise the destructive confirm, be answered, and silently do
	## nothing behind a status line that claims it is working. Verifier
	## finding 2026-09-20: this file's other three guards did not cover it.
	if bridge.world_gen == null or not bridge.world_gen.has_method("region_new_world"):
		set_status("hint", "region resampling is not available in this version of Cartalith", "accent")
		return
	if bridge.region_get().is_empty():
		set_status("hint",
			"no area marked — choose Region select (R) and drag a rectangle on the map",
			"accent")
		return
	## Foot text, corrected 2026-09-20 (verifier finding): a world that has
	## never been saved has no project file to claim is untouched -- the same
	## branch `confirm_unsaved_world()` already makes for its own stat row.
	var foot := (
		"this world has never been saved, so there is no project file to keep"
		+ " — File ▸ Save project first if you want to keep it"
		if current_project_path == "" else
		"the project file on disk is untouched — File ▸ Save project first if"
		+ " you want to keep this world"
	) + "; the seed and the selection's real width in km are carried into the new one"
	_confirm(
		"New world from selection",
		"The current world is replaced by the marked area in more detail, and this cannot be undone. " +
		"Settlements, roads and borders are made anew. Lost are: labels, map icons, ways and routes " +
		"you drew, painted layers, the sculpt draft, saved journeys and measurements, landmarks, " +
		"vault snapshots, the undo history and all vault links.",
		"Replace the world",
		func():
			## Re-asked because the modal spans the gap: the bridge wrapper
			## returns void and silently does nothing while `generating`, so
			## without this the press would be a no-op with nothing said. The
			## marquee is not re-asked -- the engine refuses that one atomically
			## and reports it through `generation_finished(false)`.
			if bridge.generating:
				set_status("hint", "a generation is already running", "accent")
				return
			set_status("hint", "resampling the selected region…", "text_ghost")
			bridge.region_new_world(),
		foot)

## File ▸ Close project.
func close_project() -> void:
	if not bridge.has_world:
		return
	confirm_unsaved_world("Close project", "Close it?", "Discard and close",
		"Save and close", _close_world)

## The unsaved-work gate. **The only prompt of its kind in the shell** -- File ▸
## Close project, Android's back gesture at the end of its navigation
## (`DccShell._back_exhausted()`) and the desktop window's system close
## (`DccShell._close_requested()`), both overridden below, all come here, rather
## than each growing a second, subtly different prompt of its own.
##
## Prompts **whenever a world exists**, not only when `bridge.world_dirty` is
## set -- see that flag's own doc comment for what it cannot see, and why the
## last moment before work is destroyed is the wrong one to under-report.
##
## Three answers, because the third button is the whole reason this prompt could
## not be built before there was a writer: with no Save to offer it would have
## been "discard or cancel", which is not a choice.
##
## Returns the dialog, because `_close_requested()` has to be able to *check*
## that it really went up -- see there.
##
## **Variant A of `design/proposed-2026-09-05/Modal.dc.html`**, which draws
## this exact prompt ("CLOSE WORLD ... has changes that are not saved") and is
## the reason the shared card exists. The stock `ConfirmationDialog` it
## replaced put Discard on the OK button, which is the rightmost and the
## default -- the artboard's rule is the opposite, and `DccWidgets
## .modal_choices()` now enforces it: Cancel, then Discard text-only in the
## block ink, then the filled Save last.
##
## The three keyboard behaviours the stock dialog gave for free are kept and
## are asserted in `_modalpattern_probe.gd`, not assumed: Esc cancels, Enter
## takes the *safe* answer (which under the new ordering is Save rather than
## Discard -- strictly safer than the stock default it replaces), and the
## window is `exclusive`.
##
## `_floor_prompt_buttons()` went with the stock dialog. It existed because
## `AcceptDialog` parents its button bar as an **internal** child, outside
## every fit this shell performs, and because `Window.popup()` re-lays that bar
## and clears a minimum written before it. The card's buttons are ordinary
## content children built by `DccWidgets._modal_btn()`, which floors them at
## `DccTheme.PHONE_TAP_MIN` on a phone at construction; neither trap applies
## and there is nothing left to re-apply on rotation.
func confirm_unsaved_world(prompt_title: String, question: String,
		discard_text: String, save_text: String, then: Callable) -> AcceptDialog:
	## FX-08b: after a failed run there is no world to save, only the user's work, waiting. The third answer brings it back.
	if bridge.regenerate_held():
		return RegenerateCards.waiting_work(self, prompt_title, question, discard_text, then, _generate_again)
	var body := "This world has unsaved changes." if bridge.world_dirty \
		else "Tool edits made since the last save are not tracked, so save if in doubt."
	var card := DccWidgets.modal_card(self, prompt_title, DccWidgets.MODAL_CONFIRM)
	var dlg: AcceptDialog = card["dialog"]
	DccWidgets.modal_prose(card["body"], "%s %s" % [body, question])

	## The artboard's stat block, wired field by field -- and **dashed where
	## this engine has no source**, rather than filled with a plausible number.
	## The artboard's own two rows were EDITS SINCE SAVE and LAST AUTOSAVE;
	## only the second of those has anything behind it.
	var stats := DccWidgets.modal_inset(card["body"])
	## **Dashed with its reason while `generating`** (mid-generation sweep, 2026-10-12): the OS
	## title-bar close is a window notification the busy overlay cannot swallow, so this card can
	## be built mid-run, and `get_seed()` is a `#[func]` the worker thread holds (the `bind()
	## failed` panic). The seed being written is also not the one on screen yet.
	if bridge.generating:
		DccWidgets.modal_stat_absent(stats, "seed",
			"the world is generating; its seed is readable when the run finishes")
	elif bridge.world_gen != null and bridge.world_gen.has_method("get_seed"):
		DccWidgets.modal_stat(stats, "seed", str(bridge.world_gen.get_seed()))
	else:
		## Names the missing `get_seed()` binding.
		DccWidgets.modal_stat_absent(stats, "seed",
			"the world's seed is not available in this version of Cartalith")
	if current_project_path == "":
		DccWidgets.modal_stat_absent(stats, "project file",
			"this world has never been saved, so there is no project file yet")
	else:
		DccWidgets.modal_stat(stats, "project file", current_project_path.get_file())
	## **Dashed, and this is the artboard's own EDITS SINCE SAVE row.** Nothing
	## in `EngineBridge` counts edits: `world_dirty` is a boolean and
	## `mark_world_dirty()` sets it rather than incrementing anything. A number
	## here would be invented, which is the one outcome worse than a dash.
	## `EngineBridge.world_dirty` is a boolean, not a count.
	DccWidgets.modal_stat_absent(stats, "edits since save",
		"no edit counter exists -- the app only tracks whether anything changed, not how much")
	if _last_autosave_at != "":
		DccWidgets.modal_stat(stats, "last autosave", _last_autosave_at)
	else:
		DccWidgets.modal_stat_absent(stats, "last autosave",
			"autosave is off" if not DccSettings.autosave_enabled()
			else "no autosave has written yet this session")
	## True as written, checked against `_autosave_tick()`: it writes
	## `<project>.autosave.zip` beside the project and never over it, so
	## closing cannot overwrite it.
	DccWidgets.modal_foot(card["body"],
		"the autosave is a separate slot — it is not overwritten by closing")

	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"destructive": {"text": discard_text, "on": then},
		"safe": {"text": save_text, "on": func():
			_commit_typed_text()
			if current_project_path == "":
				save_project_as(then)
			else:
				_write_project_busy(current_project_path, then, _include_lod_tiles_pref)},
	})
	## `_close_requested()` and `_backnav_probe.gd` both resolve this prompt by
	## calling `hide()` on it directly, so the free has to hang off visibility
	## as well as off the buttons.
	dlg.visibility_changed.connect(func():
		if not dlg.visible and not dlg.is_queued_for_deletion():
			dlg.queue_free())
	DccWidgets.modal_present(card, self)
	return dlg

## Android's back gesture has run out of things to leave (`DccShell`'s chain).
##
## One level remains before the app itself: an armed tool is a *mode*, and
## leaving a mode is exactly what back means -- so this does what Escape does,
## including letting a multi-click tool commit through its own handler.
##
## Then the exit gate, and deliberately **not** a "press back again to exit"
## timer. That pattern earns its place in an app whose back stack is one level
## deep, where a stray edge swipe is the only thing it can be; here back already
## walks four real levels (dialog, menu level, overlay, tool) before it can ever
## reach this function, so a press that arrives here is a considered one. It
## also has nowhere to draw its hint on the phone composition, where the status
## bar is parked hidden as the phone menu's model. The prompt is the guard where
## there is something to lose; where there is not, back exits at once, which is
## the platform convention and the only way out of a full-screen app.
func _back_exhausted() -> void:
	if armed_tool != "inspect":
		_escape_action(true)
		return
	if not _vault_safe_to_exit():
		return
	if not (bridge.has_world or bridge.regenerate_held()):
		get_tree().quit()
		return
	_ask_exit()

## The exit prompt raised by the system close, while it is outstanding. `null`
## once it resolves; `_quit_asked` records that we *tried*, and is set before the
## attempt so that it survives an attempt that fails halfway.
var _quit_prompt: AcceptDialog = null
## True once a quit prompt was attempted; see the block above for why it is set before the attempt.
var _quit_asked := false

## The desktop title bar's ×, Alt+F4, the taskbar's Close (BK-02). Same fault as
## BK-01 and the same fix: `DccShell._ready()` turns `auto_accept_quit` off so
## the request reaches code, and the request goes through the one shared
## `confirm_unsaved_world()` gate rather than a second prompt of its own.
##
## **Why this cannot leave the app un-closeable**, which is the reason the fix
## was deferred when BK-02 was registered. `auto_accept_quit = false` means the
## only way out is our own `quit()`, so the invariant this function keeps is:
##
##   *every close request either quits, or leaves a VISIBLE prompt on screen
##   whose three answers all resolve.*
##
## Each branch, in order:
##
##   1. The prompt is up and visible -> re-raise it, do not stack a second and
##      do not quit. Quitting on a double-click of × would destroy the world the
##      first click just asked about, which is the bug, not a fallback.
##   2. We already asked and there is no visible prompt -> **quit**. This is the
##      escape hatch, and it covers the failure the deferral was about: if the
##      prompt ever fails to appear -- a script error mid-way through building
##      it, a Window that never shows -- `_quit_asked` is already true, so the
##      next × ends the process unconditionally.
##   3. Nothing to lose -> quit at once.
##   4. Otherwise prompt, then **verify it is actually visible**, and quit
##      immediately if it is not. The first × is enough even for a prompt that
##      silently fails on its very first use.
##
## Resolution closes the loop from the other side: Cancel hides the dialog, which
## frees it (`visibility_changed` in `confirm_unsaved_world()`), which clears
## both flags here; Discard quits; Save writes and then quits through the same
## continuation. Nothing leaves the flags set with the app still running and
## nothing on screen.
## (The block above documents `_close_requested()`, defined below. This predicate's own doc follows.)
##
## Branches 2 and 3 above, as one predicate, so a test can exercise the real
## condition instead of restating it.
##
## `_backnav_probe.gd`'s escape-hatch checks used to assign `_quit_asked` and
## `_quit_prompt` and then assert on an expression they had just written by
## hand -- a tautology that passed whatever `_close_requested()` actually did,
## and would have gone on passing if this condition were inverted. There is
## exactly one copy of it now, and it is this one.
##
## **Precondition: the caller has already ruled out branch 1.** A visible
## prompt is handled before this is asked, so "we already asked" here always
## means "and nothing is on screen".
func _would_quit_immediately() -> bool:
	return _quit_asked or not (bridge.has_world or bridge.regenerate_held())

## The system close request (title-bar x, Alt+F4). Its full contract -- the four
## branches and why the app cannot become un-closeable -- is the doc block above
## `_would_quit_immediately()`, where it was left when that predicate was inserted.
func _close_requested() -> void:
	if not _vault_safe_to_exit():
		return
	if is_instance_valid(_quit_prompt) and _quit_prompt.visible:
		_quit_prompt.grab_focus()
		return
	if _would_quit_immediately():
		_leave_app()
		return
	_quit_asked = true
	_quit_prompt = _ask_exit_while_busy() if busy_overlay != null and busy_overlay.is_blocking() \
		else _ask_exit()
	if not (is_instance_valid(_quit_prompt) and _quit_prompt.visible):
		get_tree().quit()
		return
	_quit_prompt.tree_exiting.connect(func():
		_quit_prompt = null
		_quit_asked = false)

## What the exit question adds while a map picture is exported: that works between frames, is not "busy", and ends with the app.
const EXPORT_STOPS := "A map picture is still being exported. If you exit now, it stops. "

## The ordinary exit question. The sentence about an export goes when the export ends under the open question.
func _ask_exit() -> AcceptDialog:
	var exporting: bool = export_dialog != null and export_dialog.is_exporting()
	var dlg := confirm_unsaved_world("Exit Cartalith", (EXPORT_STOPS if exporting else "") + "Exit the app?",
		"Discard and exit", "Save and exit", func(): get_tree().quit())
	if exporting:
		export_dialog.export_finished.connect(func(_r: Dictionary):
			if is_instance_valid(dlg):
				for l in dlg.find_children("*", "Label", true, false):
					l.text = l.text.replace(EXPORT_STOPS, ""), CONNECT_ONE_SHOT)
	return dlg

## Ends the app without a question. During a run the exit waits for the worker (`EngineBridge._exit_tree`), up to tens of
## seconds in which nothing is drawn, so the busy card says so first: `quit()` still finishes and draws the frame it is called in.
func _leave_app() -> void:
	if busy_overlay != null and busy_overlay.is_blocking():
		busy_overlay.show_closing()
	get_tree().quit()

## The exit question while the app is busy (a generation, a save). The ordinary one cannot be asked then: its Save
## needs the engine, which the worker holds, and `busy_overlay.gd` takes the input of every window but one marked
## `ABOVE_BUSY`. So this one offers to leave without saving or to keep waiting (also Enter and Escape), and the moment the app is
## idle again the ordinary question takes its place. Returns the dialog, for `_close_requested`. Must never touch the engine.
func _ask_exit_while_busy() -> AcceptDialog:
	var card := DccWidgets.modal_card(self, "Exit Cartalith", DccWidgets.MODAL_CONFIRM)
	var dlg: AcceptDialog = card["dialog"]
	dlg.set_meta(BusyOverlay.ABOVE_BUSY, true)
	DccWidgets.modal_prose(card["body"], "Cartalith is still busy, so nothing can be saved until it is done. Exit the app anyway?")
	DccWidgets.modal_choices(card, {
		"destructive": {"text": "Discard and exit", "on": _leave_app},
		"safe": {"text": "Keep waiting", "on": func(): pass},
	})
	dlg.visibility_changed.connect(func():
		if not dlg.visible and not dlg.is_queued_for_deletion():
			dlg.queue_free())
	DccWidgets.modal_present(card, self)
	_ask_again_when_idle(dlg)
	return dlg

## Swaps `dlg`, if it is still open when the app is idle, for the ordinary exit question. Must never answer it.
func _ask_again_when_idle(dlg: AcceptDialog) -> void:
	while is_instance_valid(dlg) and dlg.visible and busy_overlay.is_blocking():
		await get_tree().process_frame
	if not is_instance_valid(dlg) or not dlg.visible:
		return
	dlg.hide()
	await dlg.tree_exited
	_close_requested()

## True once a refused exit has already told the person their note could not be made safe; the NEXT
## close request then quits anyway, so a vault that can never be written (a vanished drive) cannot
## make the app un-closeable (the invariant `_close_requested` documents).
var _vault_exit_warned := false

## The vault editor's quit gate (the VE-4 gap closed in the VE-5 session): an unsaved note is saved, or
## its text copied beside it when the save is refused, BEFORE any exit path continues
## (`_close_requested`, `_back_exhausted`). Returns false when the text could not be made safe: the
## window is brought back with its banner and the exit does not go ahead, once. See
## `VaultWindow.flush_for_exit`. Notes are not world data, so this is independent of the world prompt.
func _vault_safe_to_exit() -> bool:
	if vault_window == null or not is_instance_valid(vault_window):
		return true
	if vault_window.flush_for_exit(true):
		_vault_exit_warned = false
		return true
	if _vault_exit_warned:
		return true
	_vault_exit_warned = true
	vault_window.surface_for_exit()
	set_status("hint", "Not closed: the note you were editing could not be saved. Fix it in the vault window, or close again to quit and lose it.", "warn")
	return false

## The vault editor's other two flush points: Android pausing the app (the OS may end it without any
## close request, so the text is saved and, if refused, copied) and the window losing focus (a plain
## guarded save, no copy). Window notifications reach every node in the main window's tree.
func _notification(what: int) -> void:
	## Ruling FR: an Android app may be killed once it is backgrounded, so the library is flushed on pause and on focus loss,
	## ahead of the vault's own flush below (which returns early when there is no vault window).
	if what == NOTIFICATION_APPLICATION_PAUSED or what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		flush_library_store()
	if vault_window == null or not is_instance_valid(vault_window):
		return
	if what == NOTIFICATION_APPLICATION_PAUSED:
		vault_window.flush_for_exit(true)
	elif what == NOTIFICATION_WM_WINDOW_FOCUS_OUT:
		vault_window.flush_for_exit(false)
	elif what == NOTIFICATION_WM_WINDOW_FOCUS_IN or what == NOTIFICATION_APPLICATION_RESUMED:
		## VE-4 (SAF side): another app may have changed the open note while this one was behind it.
		## Coming back from another app (RESUMED only: a desktop focus change also fires FOCUS_IN, and the
		## 2026-12-13 IO-count drive saw it re-walk the whole tree on a window's hide) drops the Android handler's
		## kept folder listings first, so a note added, moved or deleted meanwhile is listed fresh.
		if what == NOTIFICATION_APPLICATION_RESUMED:
			VaultWindow.SafConnect.forget_listings()
		## The private badges are kept across opens of the vault window (`vault_window.gd::_badge_tree`); a note's
		## frontmatter may have been changed in the other app, so they are asked again from here on.
		vault_window.privacy().clear()
		vault_window.check_outside_change()

## The world on screen is a NEW one, not the project file it replaced: forget that file.
## `current_project_path = ""` makes Save behave as Save as (`save_project`), suggests a fresh
## `world_<seed>.ctl` (`save_project_as`), stops the autosave (`_autosave_tick` writes nowhere
## without a path, so `<old>.autosave.ctl` is never touched either), and makes the exit card say the
## world has never been saved. The old file on disk is not read or written here. Called only from the
## `generation_finished` handler when `EngineBridge.new_world_pending` was set; a plain re-generate
## never reaches it, so it keeps its project path.
func _begin_untitled_world() -> void:
	current_project_path = ""
	_phone_saved_at = ""   ## the phone overflow's Save time belongs to the previous world too
	_last_autosave_at = ""   ## the card's "last autosave" row belongs to the previous world
	_refresh_save_status()
	forget_domain_scrolls()   ## another world: every domain's dock starts at the top

## Closes the current world after its confirmation: drops the engine world, clears
## `current_project_path` and returns the status bar to the empty-world state
## `_ready()` boots into. Never call without the unsaved-work prompt.
func _close_world() -> void:
	bridge.close_world()
	forget_domain_scrolls()
	current_project_path = ""
	_clear_overlay_adjust()   ## ET-C4: the stack belongs to the project just closed
	set_status("pass", "no world", "text_faint")
	## Closing a world returns to the same empty state `_ready()` boots into,
	## so it gets the same composition-aware route -- `DccShell
	## .new_world_route()` for why the desktop wording is wrong on a handset.
	set_status("hint", new_world_route() + " to begin", "text_ghost")
	set_status("top_world", "—")
	_refresh_save_status()

## A yes/no prompt with the shell's own wording rules: the destructive answer
## is named after what it does, never "OK".
##
## **Variant B of `design/proposed-2026-09-05/Modal.dc.html`.** Every caller
## here is asking about an irreversible act with no safe alternative to offer,
## which is exactly the case the artboard reserves the block wash for: the
## action sits last because there is nothing safer to put after it, and it is
## never given the accent fill, which in this pattern means "the safe answer".
## `foot`, when given, is the artboard's "states what is *not* destroyed" line.
## Returns the card's dialog, so a caller can tell whether its question is still
## up (`world_workspace.gd::_ask_before_regenerate` asks once at a time); callers that
## do not need it ignore it.
func _confirm(prompt_title: String, body: String, ok_text: String,
		on_ok: Callable, foot: String = "") -> AcceptDialog:
	var card := DccWidgets.modal_card(self, prompt_title, DccWidgets.MODAL_DESTRUCTIVE)
	DccWidgets.modal_prose(card["body"], body)
	if foot != "":
		DccWidgets.modal_foot(card["body"], foot)
	DccWidgets.modal_choices(card, {
		"cancel": "Cancel",
		"destructive": {"text": ok_text, "on": on_ok},
	})
	DccWidgets.modal_present(card, self)
	return card["dialog"]

## Assets ▸ Import pack… Deliberately *not* the gallery above: the mockup's
## Open-project screen is world-shaped throughout (it captions tiles with a
## seed and an edit time, it is titled "choose a world to continue", its foot
## names the projects root), and an asset pack is none of those things. It
## gets the other new screen instead -- `DccBrowseDialog` in file mode, which
## is the "Select folder dialog 1920" browser with its file rows live rather
## than dimmed -- so no stock `FileDialog` survives on this path either.
func open_asset_pack_picker() -> void:
	## **`.zip`, and it stays `.zip` by owner ruling F (2026-09-07):** *"For
	## assetpacks let’s keep the zip and formatting as is (identical to the
	## html)."* Given right after project saves became `.ctl`, so the
	## consistency sweep this invites has already been declined.
	##
	## **The binding half is the FORMAT, not the extension.** A pack written
	## here must stay readable by the HTML app and vice versa, so its entry
	## names, layout and metadata must not drift toward this port’s
	## conventions. `SAVEFILE_COMPAT.md` governs PROJECT archives and says so;
	## a pack is not one.
	DccBrowseDialog.choose_file(self, "Import asset pack", PackedStringArray(["zip"]),
		DccSettings.storage_root("asset_packs"),
		"asset packs read from %s" % DccSettings.storage_root("asset_packs"),
		func(path: String): _import_asset_pack(path, true))

## Assets ▸ Open pack in library… (AP-1, Ruling CQ Q1): the same picker, but
## the pack goes into the Asset library only and the map is left as it is.
## The library window opens first so the result has somewhere to land.
func open_pack_in_library_picker() -> void:
	open_asset_library()
	DccBrowseDialog.choose_file(self, "Open pack in library", PackedStringArray(["zip"]),
		DccSettings.storage_root("asset_packs"),
		"opens into the Asset library for editing; the map is not changed",
		func(path: String): _import_asset_pack(path, false))

## Assets ▸ Import folder of art… (AP-8, Ruling CQ Q10): picks a FOLDER with
## the same browser the storage roots use (`choose_folder`, which Android
## keeps too, ruling A), then imports it into the library. Starts at the
## asset-packs root, where a user is likely to keep art.
##
## On Android the browser lists folders but not files other apps wrote
## (`DccBrowseDialog.choose_file`'s measurement, 2026-09-07), and the engine
## reads the folder with the same file system, so a folder there imports
## only what this app can see. Not measured on glass for this row.
func open_asset_folder_picker() -> void:
	open_asset_library()
	DccBrowseDialog.choose_folder(self, "Import folder of art",
		DccSettings.storage_root("asset_packs"),
		"a loose folder of PNGs, a Wonderdraft asset folder or an unpacked Dungeondraft folder; nothing outside it is read",
		func(path: String): _import_asset_folder(path))

## Runs the engine's dry run over `path` and hands the result to the library
## window, which asks before replacing art and then shows what happened. A
## binary without `as_import_folder` says so on the status line.
func _import_asset_folder(path: String) -> void:
	var dry: Dictionary = bridge.as_import_folder(path, "dry_run")
	if not bool(dry.get("ok", false)):
		set_status("hint", "folder not imported — %s" % String(dry.get("error", "unknown error")), "warn")
		return
	if int(dry.get("slots", 0)) == 0:
		set_status("hint", "%s holds no PNG images the library can use" % path.get_file(), "warn")
		asset_library_window.show_folder_empty(dry, path)
		return
	asset_library_window.open_folder_import(path, dry)

## Assets ▸ Compare pack with library… (AP-9): picks a pack and shows the
## library window's compare card, which offers the merge.
func open_pack_compare_picker() -> void:
	open_asset_library()
	DccBrowseDialog.choose_file(self, "Compare pack with library", PackedStringArray(["zip"]),
		DccSettings.storage_root("asset_packs"),
		"compares a pack with the Asset library slot by slot; nothing changes until you merge",
		func(path: String): _compare_pack(path))

## Reads the picked pack (under the same size check as an import) and opens
## the compare card. Exposed for the probe, which calls it with a path.
func _compare_pack(path: String) -> void:
	var bytes := _read_pack_file(path)
	if bytes.is_empty():
		return
	asset_library_window.compare_pack_bytes(bytes, path.get_file())

## Reads a picked pack and routes it (AP-1). `apply_to_map` true is Import
## pack…: the reference's header import, which loads the pack onto the map
## AND fills the library (`_alImportPackZip`, v2.11 line 12307; Ruling CQ
## Q1). False is Open pack in library….
##
## Order matters. The library's dry run reads the archive under the
## engine's caps (`cartalith_assets::ImportLimits`) before anything else, so
## a hostile archive (a zip bomb, a path-traversal entry) is refused before
## `load_asset_pack`, whose own reader has no caps, ever sees it. A binary
## without `as_import_pack` keeps the old map-only behaviour.
func _import_asset_pack(path: String, apply_to_map: bool) -> void:
	var can_library: bool = bridge.world_gen != null \
		and bridge.world_gen.has_method("as_import_pack")
	if not can_library:
		if apply_to_map and not bridge.load_asset_pack(path):
			set_status("hint", "asset pack failed — see console", "accent")
		elif not apply_to_map:
			set_status("hint", "opening a pack in the library is not available in this version of Cartalith", "warn")
		return
	var bytes := _read_pack_file(path)
	if bytes.is_empty():
		return
	var dry: Dictionary = bridge.as_import_pack(bytes, path.get_file(), "dry_run")
	if not bool(dry.get("ok", false)):
		set_status("hint", "asset pack not opened — %s" % String(dry.get("error", "unknown error")), "warn")
		return
	if apply_to_map and not bridge.load_asset_pack(path):
		set_status("hint", "asset pack failed — see console", "accent")
		return
	asset_library_window.open_pack_bytes(bytes, path.get_file(), dry, apply_to_map)

## The picked file's bytes, or empty after saying why on the status line. A
## file over the engine's archive cap is refused before it is read, so a huge
## file is never pulled into memory only to be refused (the cap itself is
## `as_pack_archive_cap()`, the engine's; -1 means this build cannot say).
func _read_pack_file(path: String) -> PackedByteArray:
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		set_status("hint", "could not read %s" % path.get_file(), "warn")
		return PackedByteArray()
	var cap: int = bridge.as_pack_archive_cap()
	var length: int = f.get_length()
	if cap > 0 and length > cap:
		f.close()
		set_status("hint", "asset pack refused — %s is %d MiB, over the %d MiB limit" % [
			path.get_file(), length / 1048576, cap / 1048576], "warn")
		return PackedByteArray()
	var bytes := f.get_buffer(length)
	f.close()
	if bytes.is_empty():
		set_status("hint", "%s is empty" % path.get_file(), "warn")
	return bytes

## `tab`, if given, opens `world_data_window` scoped straight to that tab
## ("Settlements" / "Provinces" / "Economy") -- `right_dock.gd`'s RD-03
## Settlement ▸ Economy button is the one caller that needs this; every
## other caller (the Data menu) still gets the default first-tab open.
func open_world_data(tab: String = "") -> void:
	world_data_window.open(tab)

## The City Viewer, on one settlement (`GUI_GAP_REGISTER.md` UM-02).
## `index` is an index into `bridge.settlements()`; the window's own picker
## can move off it once open.
func open_city_viewer(index: int) -> void:
	city_viewer_window.open(index)

## The place editor on one settlement (`PARITY_AUDIT.md` §5 item 3).
## `index` is an index into `bridge.settlements()`.
func open_place_editor(index: int) -> void:
	place_editor_window.open_for(index)

## Move one settlement to another polity (FH-9, `FACTION_HUB_DESIGN.md` §5.2).
## **The same flow as the Place editor's Polity picker, not a copy of it**: it
## forwards to `PlaceEditorWindow.transfer_settlement`, the one implementation
## (engine preview, confirmation, refusals, no-claim-grid fallback, then
## `polity_moved`, which the Civilization workspace turns into the territory
## texture refresh). `index` is an index into `bridge.settlements()`; `to` a
## faction id; `on_done` runs when the flow ends with nothing pending (see
## `transfer_settlement`). Callers other than the Factions hub's Settlements
## rows should not need this: the editor's picker binds it itself.
func transfer_settlement(index: int, to: int, on_done: Callable = Callable()) -> void:
	place_editor_window.transfer_settlement(index, to, on_done, false)

## F26 / Ruling GL item 4: "Make this sphere a faction" for city-state `index` (an index into
## `bridge.settlements()`). The engine appends the faction through the roster, moves the city-state and
## its aligned places into it and claims the sphere's land (`WorldGen.civ_promote_sphere`); the refresh is
## the one a polity move makes (`polity_moved`, which `civilization_workspace.gd::_on_polity_moved` turns
## into the territory texture, the hub and the civ views). One undo step: Edit > Undo unmakes it, so it
## does not ask first. A refusal is said on the status line and changes nothing.
func promote_sphere(index: int) -> void:
	var r: Dictionary = bridge.civ_promote_sphere(index)
	if not bool(r.get("ok", false)):
		set_status("hint", "Not made a faction -- %s" % String(r.get("message", "city-states are not available in this version of Cartalith.")), "accent")
		return
	place_editor_window.polity_moved.emit()
	place_editor_window.place_changed.emit()
	set_status("pass", "%s is a faction: %d places, %d cells" % [String(r.get("name", "?")), int(r.get("members", 0)), int(r.get("cells", 0))], "text_dim")
	set_status("hint", "Edit > Undo makes it a city-state again", "text_ghost")
	if right_dock_ctrl != null:
		right_dock_ctrl.refresh_history()

## The Faction Roster window (`civOpenFactionsBtn`; modal on the phone and the tablet, and since
## PC-7 non-blocking and following the selection on the desktop, `context_window.gd`). `faction` is a faction id to
## land on (the context card's CIVIL "Open <name> in roster" row), or `-1` to
## reopen on the last-selected faction -- see `FactionRosterWindow.open()`.
## `tab` is a hub tab id (`FactionRosterWindow.TAB_IDS`: identity, territory,
## settlements, economy, military, relations, history); empty or unknown means
## "the tab last used this session, else identity". It is only passed through
## here -- the window owns the validation, so a caller can never leave the hub
## on a tab that does not exist.
## `pair_with` (FH-6) is the OTHER party of a pair the caller was looking at --
## the Civilization > Relationships "Every pair" rows and the dock card's
## "Open in Factions..." pass it so the Relations tab can mark that row. `-1`
## means no pair; the window ignores it unless `faction` landed.
func open_faction_roster(faction: int = -1, tab: String = "", pair_with: int = -1) -> void:
	faction_roster_window.open(faction, tab, pair_with)

## "Claim cells for this faction": arms the Territory tool with `fid` picked, by
## running the CIVIL workspace's `claim_for_faction` -- the SAME handler the map
## context card's `civ.faction_claim` row calls, so the faction hub's Territory
## tab (FH-4) and the card share one implementation. Finds the workspace by
## capability rather than by name, and does nothing when none has it.
func claim_cells_for_faction(fid: int) -> void:
	for ws in _workspaces:
		if ws.has_method("claim_for_faction"):
			ws.claim_for_faction(fid)
			return

## PC-4 leftover (`PC_SHELL_PROPOSAL.md` 3.2 "What the year moves", flow F7, `GUI_PLANS_AUDIT_2026-11-16.md`): picking
## a conflict from a list moves the year to the conflict's FIRST year, so its campaign (drawn only while the
## year is inside its range) is on the map when it is selected. Through the one writer (`tl_set_year`, exact: a
## conflict may start outside the strip's range). Returns true when the year was written; false (the year is
## left alone, never set to 0) when there is no world or the id names no conflict in `conflict_list()`.
## It is called by the list pickers only (Story ▸ Conflicts…, the faction hub's Military tab through
## `open_conflict`, CIVIL's Military ▸ Conflicts rows): NOT by a conflict a person has just drawn or clicked
## on the map, and NOT by a link on an Inspect page (those keep the year, as `select()` always did). It also
## does nothing when the year already is the start year (no `timeline_changed` for an unchanged write).
func conflict_goto_start(id: int) -> bool:
	if not bridge.has_world or not tl_available():
		return false
	for c in bridge.conflict_list():
		var d: Dictionary = c
		if int(d.get("id", -1)) == id and d.has("start_year"):
			var y := int(d["start_year"])
			if y != int(tl_year()):
				tl_set_year(y, true)
			return true
	return false

## Opens conflict `id` in the right dock's Conflict context (where its sides are
## edited) and selects its stroke on the map: the CIVIL workspace's
## `select_conflict`, the one handler Civilization > Military > Conflicts rows call
## -- so the Faction hub's Military tab (FH-7) and that list share one
## implementation. Found by capability, as `claim_cells_for_faction` finds its
## workspace, and does nothing when none has it. On a phone it then raises the
## right sheet, which `show_conflict` does not do itself and which would
## otherwise leave the selection on a dock nothing on screen draws.
func open_conflict(id: int) -> void:
	conflict_goto_start(id)
	for ws in _workspaces:
		if ws.has_method("select_conflict"):
			ws.select_conflict(id)
			phone_show_right_sheet()
			return

## `lazy-riding-piglet.md` Batch D's Settlement types library (canvas 1f).
func open_settlement_types() -> void:
	settlement_types_window.open()

## The Markdown Vault panel, scoped to one entity
## (`MARKDOWN_VAULT_INTEGRATION.md` §28: the vault belongs in the entity's own
## information panel, not in an isolated utility). `kind` is one of
## `bridge.vault_entity_kinds()` -- `settlement`, `province`, `continent`,
## `faction` and `culture` on this build, and read from the engine rather than
## transcribed, because that list has already grown twice. `entity_id` is that
## kind's own id — a settlement's **tid**, not its index into
## `bridge.settlements()`.
func open_vault(kind: String, entity_id: int, label: String) -> void:
	vault_window.open_for(kind, entity_id, label)

## The same panel with no entity scope: the whole link store.
func open_vault_overview() -> void:
	vault_window.open_overview()

## The standalone browse-and-edit entry point (owner request, 2026-09-21):
## the same window, no entity/kind scope and no Attach — pick any note in the
## vault, see what it holds, and preview/edit/write its raw text without
## first linking it to anything.
func open_vault_browse() -> void:
	vault_window.open_browse()

## `Help ▸ Generation info`: opens the generation-info dialog.
func open_gen_info() -> void:
	gen_info_dialog.open()

## `Help ▸ Keyboard reference`. The dialog reads the accelerators off the live
## menus every time it opens, so there is no table here to keep in step.
func open_shortcuts() -> void:
	shortcuts_dialog.open()

## `Preferences ▸ Assistant…`: the optional LLM assistant's settings (LLM-2). Opens the window
## on the stored state; nothing here contacts anything.
func open_assistant_settings() -> void:
	assistant_settings_window.open()

## `Preferences ▸ Quick bar…`: the Customise window for the pinned commands (CQ-3). The one
## method the menu row, the `+` chip, `… ▸ Customise…` and a pin's right-click all call.
func open_quick_bar_window() -> void:
	quick_bar_window.open()

## `Story ▸ Ask the assistant about the selection` (Ctrl+J), the quick bar's chip and the ring dock:
## the prose and Vault assistant (LLM-3), which since PC-6 is the Context panel's Ask tab on the
## desktop and tablet and the sheet on the phone (`LlmAssistantWindow.open()` decides). Opening it
## contacts nothing; only Send does, and only through the gate.
func open_assistant_panel() -> void:
	assistant_window.open()

## PC-6 (`PC_SHELL_PROPOSAL.md` 3.5 "Entry points"): **Ask about this**, the Inspect header's and the context card's
## button. Makes `subject` (`{kind, id}`; empty = the current selection) the selection through the one path when it
## is not already, puts the selection chip back on (a chip left off earlier would otherwise send nothing about it),
## and opens Ask (`open_assistant_panel`). Never sends: the person types and presses Send, and the source
## "Send: selection and year" still decides whether the selection goes with it. Returns whether Ask opened.
func ask_about(subject: Dictionary = {}) -> bool:
	if bridge == null or not bridge.llm_api or assistant_window == null:
		return false
	if not subject.is_empty() and subject != selection:
		select(String(subject.get("kind", "")), int(subject.get("id", -1)))
	assistant_window.include_selection()
	open_assistant_panel()
	return true

## The shell is leaving: join every assistant worker thread before the library unloads (a thread
## still running this library's code when Godot unmaps it dies with an access violation; the
## `lib.rs` unload rule). `LlmRun._exit_tree` does it for its own wire; this covers a stray one.
func _exit_tree() -> void:
	flush_library_store()   ## Ruling FR: an unbounded flush, before the library unloads
	LlmWire.shutdown_all()

## Shows or hides the diagnostics HUD (`resource_overlay.gd`); the menu row's
## checkmark is read back from `resource_overlay.visible`.
func toggle_resource_overlay() -> void:
	resource_overlay.toggle()

## `Data ▸ ⧉ Data manager` and the Region-select handoff converge here --
## `group` is one of the four `DataManagerWindow.GROUP_ORDER` names, empty
## opens the window on its first route.
func open_data_manager(group: String = "") -> void:
	data_manager_window.open(group)

## The Data dropdown's **fifteen** route rows (`menus.gd::_data()`, rebuilt
## against `DCC shell tablet 2560` on 2026-08-25; fourteen until the `checks`
## route landed 2026-09-06, and this sentence said fourteen for a batch after
## it -- `menus.gd::_data()` generates one row per `DataManagerWindow.ROUTES`
## entry, so the count follows that array and nothing else). A group name picks that
## group's first route; this picks the exact one the row names.
func open_data_manager_route(route_id: String) -> void:
	data_manager_window.open_route(route_id)

## Assets ▸ ⧉ Asset library / ▦ Sprite sheet slicer, and the Icon families ▸ /
## Texture sets ▸ submenus (`menus.gd`) all converge here. `family_key` scopes
## the family rail's selection; `open_slicer` opens the slicer modal on top,
## per §2.3's "opens the library window with the slicer modal already open."
func open_asset_library(family_key: String = "", open_slicer: bool = false) -> void:
	asset_library_window.open(family_key, open_slicer)

## Story ▸ Travel library… (⇧L, `TRAVEL_LIBRARY_SPEC.md`; Data ▸ until SM-1, World ▸ until SM-2). `kind` optionally
## scopes the initial tab ("animal"/"vehicle"/"vessel"/"preset"), empty opens
## on whichever tab was last selected (or Animals & mounts, the first time).
func open_travel_library(kind: String = "") -> void:
	travel_library_window.open(kind)

## SM-5 (`STORY_MENUS_PROPOSAL.md` §5, Ruling CK): Records ▸ Places without
## notes… (Story ▸ NOTES signposts it since PC-9), the vault panel's overview scrolled to that section.
func open_places_without_notes() -> void:
	vault_window.open_places_without_notes()

## SM-6's two list windows (`STORY_MENUS_PROPOSAL.md` §3.3). Preloaded rather
## than `class_name`d, so adding them needs no `--headless --import` pass
## (CLAUDE.md: it strips `project.godot`'s `;` comments) -- `EXPORT_DIALOG`'s
## precedent below.
const SAVED_JOURNEYS_WINDOW := preload("res://shell/saved_journeys_window.gd")
## PC-7's rules for the non-blocking desktop windows; `planner_in_window()` asks it which form this is (PC-8).
const CONTEXT_WINDOW := preload("res://shell/context_window.gd")
## PC-7's leftover: the Back / Forward trail of the five context windows (`context_nav.gd`).
const CONTEXT_NAV := preload("res://shell/context_nav.gd")
## The one trail (`ContextNav`), or `null` before `_build` made it. The windows read it through their host.
var context_nav = null
const CONFLICTS_WINDOW := preload("res://shell/conflicts_window.gd")
## Story ▸ Saved journeys…'s window, built on first open and kept (it holds no
## state worth discarding, and a second instance would be a second window).
var saved_journeys_window: AcceptDialog = null
## Story ▸ Conflicts…'s window, built on first open and kept (its filter chip
## survives between opens).
var conflicts_window: AcceptDialog = null

## `shell/name_styles_window.gd` (Ruling FZ), preloaded for the reason `SAVED_JOURNEYS_WINDOW` is.
const NAME_STYLES_WINDOW := preload("res://shell/name_styles_window.gd")
## The one Name styles window, built on first open and kept (its import report and selection live in it).
var name_styles_window: AcceptDialog = null

## Records ▸ Name styles… (Ruling FZ): import, preview, assign and Rename all. Returns the window (the probes drive it).
## Records ▸ Check frozen towns… and Re-lay all frozen towns… (`TOWN_LAYOUT_SAVE_SCOPE.md` §6, Ruling HA Q7). `relay`
## false: the drift check of every frozen town, as a count line and a row per town that would change. `relay` true:
## asks first, then re-lays them all as one undo step and reports how many pins followed and which found no match.
## Returns the dialog (a probe reads its text); null when there is no world.
func open_frozen_towns_report(relay: bool) -> AcceptDialog:
	if not bridge.has_world:
		set_status("hint", "No world yet — generate one first.", "warn")
		return null
	var d: AcceptDialog
	var r := bridge.towns_check_all()
	var n := int(r.get("count", 0))
	if relay and n > 0:
		var q := ConfirmationDialog.new()
		q.title = "Re-lay all frozen towns"
		q.dialog_text = "Re-lay %d frozen town%s with the current rules? Pins, labels and icons follow their places; any that find no match stay where they are and are listed. One undo step." % [n, "" if n == 1 else "s"]
		q.ok_button_text = "Re-lay all"
		q.confirmed.connect(func():
			var got := bridge.towns_relay_all()
			var det: Array = got.get("detached", [])
			var text := "Re-laid %d town%s. %d pin%s followed their places." % [int(got.get("towns", 0)), "" if int(got.get("towns", 0)) == 1 else "s",
				int(got.get("attached", 0)) + int(got.get("ground", 0)), "" if int(got.get("attached", 0)) + int(got.get("ground", 0)) == 1 else "s"]
			if not det.is_empty():
				var names: Array[String] = []
				for x in det:
					names.append("%s %s (%s)" % [String((x as Dictionary).get("what", "")), String((x as Dictionary).get("name", "")), String((x as Dictionary).get("kind", ""))])
				text += "\n%d found no match and were left in place:\n" % det.size() + "\n".join(names)
			_frozen_report_dialog("Re-lay all frozen towns", text))
		q.visibility_changed.connect(func(): if not q.visible: q.queue_free())
		var qphone := DccWidgets.phone_window(q, self)
		add_child(q)
		if qphone:
			phone_fit(q, 1.0)
		if not DccWidgets.phone_present(q, self):
			q.popup_centered()
		return q
	var lines: Array[String] = []
	if n == 0:
		lines.append("No town is frozen in this world. A town freezes when you place a pin, label, icon or measurement in it, or with Freeze this town in the City Viewer.")
	else:
		lines.append("%d frozen: %d unchanged, %d the same within rounding, %d drawn differently by the current rules%s%s." % [n,
			int(r.get("unchanged", 0)), int(r.get("rounding", 0)), int(r.get("changed", 0)),
			"" if int(r.get("damaged", 0)) == 0 else ", %d damaged (drawn from the rules)" % int(r.get("damaged", 0)),
			"" if int(r.get("gone", 0)) == 0 else ", %d kept for a settlement that no longer exists" % int(r.get("gone", 0))])
		for row in r.get("rows", []):
			var x: Dictionary = row
			if String(x.get("verdict", "")) == "changed":
				var why: Array = Array(x.get("reasons", PackedStringArray()))
				## No cheap reason: the stored forms still differ, so say where (`WorldGen.town_check`'s `detail`: the member,
				## the index and both values), so a device pass names what moved instead of only that something did.
				var where: Array = Array(x.get("detail", PackedStringArray()))
				lines.append("• %s: %s" % [String(x.get("name", "")), "; ".join(why) if not why.is_empty() else "the generator draws it differently now" + ("" if where.is_empty() else " (differs in " + "; ".join(where) + ")")])
	d = _frozen_report_dialog("Check frozen towns", "\n".join(lines))
	return d

## The report dialog of the two frozen-town commands: a wrapped label in the shell's dialog path (phone fit included).
func _frozen_report_dialog(title_text: String, text: String) -> AcceptDialog:
	var d := AcceptDialog.new()
	d.title = title_text
	d.name = "FrozenTownsReport"
	d.size = Vector2i(560, 260)
	var phone := DccWidgets.phone_window(d, self)
	d.wrap_controls = not phone
	add_child(d)
	var l := Label.new()
	l.name = "ReportText"
	l.text = text
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size.x = 300
	d.add_child(l)
	d.visibility_changed.connect(func(): if not d.visible: d.queue_free())
	if phone:
		phone_fit(d, 1.0)
	if not DccWidgets.phone_present(d, self):
		d.popup_centered()
	return d

## `shell/label_manager_window.gd` (Ruling JK, `LABEL_MANAGER_SCOPE.md` LM-2), preloaded for the reason `SAVED_JOURNEYS_WINDOW` is.
const LABEL_MANAGER_WINDOW := preload("res://shell/label_manager_window.gd")
## The one Label manager window, built on first open and kept (its filters, grouping and selection survive between opens).
var label_manager_window: AcceptDialog = null

## Records ▸ Label manager… and the CARTO Labels category's button (Ruling JK, Q1): every label in one list. Returns the
## window (the probes drive it). `tab` "style" opens it on the Style column (the CARTO dock's pointer); it is in
## `REPRESENTED_WINDOWS` (LM-4), so a form swap rebuilds it for the new class with its view carried.
func open_label_manager(tab: String = "") -> AcceptDialog:
	if label_manager_window == null:
		label_manager_window = LABEL_MANAGER_WINDOW.new()
		add_child(label_manager_window)
		label_manager_window.setup(self, bridge)
	label_manager_window.open(tab)
	return label_manager_window

## Opens the Name styles window, creating it on first use, and returns it.
func open_name_styles() -> AcceptDialog:
	if name_styles_window == null:
		name_styles_window = NAME_STYLES_WINDOW.new()
		add_child(name_styles_window)
		name_styles_window.setup(self, bridge)
	name_styles_window.open()
	return name_styles_window

## Story ▸ JOURNEYS ▸ Saved journeys… (SM-6): every saved journey; a row opens
## it in the planner.
func open_saved_journeys() -> void:
	if saved_journeys_window == null:
		saved_journeys_window = SAVED_JOURNEYS_WINDOW.new()
		add_child(saved_journeys_window)
		saved_journeys_window.setup(self, bridge)
	saved_journeys_window.open()

## Story ▸ CONFLICTS & CAMPAIGNS ▸ Conflicts… (SM-6): every conflict with its
## years; a row selects it on the map and in the right dock.
func open_conflicts_list() -> void:
	if conflicts_window == null:
		conflicts_window = CONFLICTS_WINDOW.new()
		add_child(conflicts_window)
		conflicts_window.setup(self, bridge)
	conflicts_window.open()

## `shell/export_dialog.gd`, preloaded rather than a `class_name` so adding it
## needs no `--headless --import` pass (which strips `project.godot`'s `;`
## comments, CLAUDE.md).
const EXPORT_DIALOG := preload("res://shell/export_dialog.gd")
## The one export dialog, built on first open and kept: a running export lives
## in it, so a second instance would be a second session the engine refuses.
var export_dialog: AcceptDialog = null

## File ▸ Export ▸ Export map image… (`EXPORT_SCOPE.md` §7 E5): opens the single-image
## export dialog, re-pricing its sizes against the world as it is now. Returns
## the dialog (the probes drive it). Never starts an export by itself.
## `preset` (SM-3, File ▸ Export ▸ FOR THE TABLE): `"player"` or `"dm"` sets
## the dialog's layer switches first (`export_dialog.gd::apply_preset`); `""`
## (Export map image…) leaves them as the user last set them.
## `kind` (Ruling JV): `"pdf"` opens it on the print sheet (File ▸ Export ▸
## Print sheet (PDF)…); `"image"`, the default, leaves a print sheet for PNG
## (`export_dialog.gd::select_format`).
func open_export_dialog(preset: String = "", kind: String = "image") -> AcceptDialog:
	if export_dialog == null or not is_instance_valid(export_dialog):
		export_dialog = _make_window("export_dialog")
	export_dialog.apply_preset(preset)
	export_dialog.select_format(kind)
	export_dialog.present()
	return export_dialog

# -- Storage locations (`DCC_SHELL_SPEC.md` §2.1, §2.5's "Same modal as File") --

## File ▸ Storage locations and Preferences ▸ Application ▸ Storage
## locations… both call this -- the spec's own "Same modal as File".
##
## Originally two separate dialogs (a read-only list, and a second "Change
## locations…" item with the actual Browse buttons) -- merged into one on
## owner feedback (2026-08-19): showing the same four rows twice across two
## menu items was redundant menu surface, not two distinct capabilities.
## One dialog, one row per root, each with its own Browse… button that
## writes back to `DccSettings` immediately on pick -- no separate confirm
## step, the readout itself is the committed value.
## **Hand-built, and therefore fitted by nothing.** Until 2026-09-07 this
## function built a raw `AcceptDialog` and `popup_centered()`ed it, so none of
## the three fit passes -- `DccShell.phone_fit()`, `dock_fit()`, `tablet_fit()`
## -- ever touched it and the window carried no `content_scale_factor` either.
## Measured on glass at 1080 x 2400 `--force-touch` (`_dlgscale_probe.gd`,
## tap-driven from launch through MORE > Project > Change locations…): a
## 680 x 340 window on a 1080 px screen, `content_scale_factor` 1.0000, and
## `Browse…` **26 physical px tall against a 115 px floor** (44 dp x 2.6214).
## That is the ~7 px text the owner photographed.
##
## The fix is not new geometry, it is the shell's own dialog path, which every
## other free-floating window in this file already uses:
## `DccWidgets.phone_window()` before the body, `DccShell.phone_fit(d, 1.0)`
## after it, `DccWidgets.phone_present()` instead of a bare `popup_centered()`.
## The desktop composition is unchanged -- see `wrap_controls` below, which is
## the one place the shared helper needs telling.
func open_storage_locations() -> void:
	var d := AcceptDialog.new()
	d.title = "Storage locations"
	d.size = Vector2i(680, 340)
	var phone := DccWidgets.phone_window(d, self)
	## `phone_window()` turns `wrap_controls` off unconditionally, and its
	## header explains why: a window that grows to its content walks off a
	## handset screen. **This dialog depends on that growth on desktop** -- it
	## declares 340 px of height and has always drawn taller than that, four
	## rows plus two wrapped notes. So the phone gets the ScrollContainer that
	## replaces the growth, and the pointer build keeps the behaviour it
	## shipped with rather than gaining a scrollbar it never had.
	d.wrap_controls = not phone
	add_child(d)

	## One content child: `AcceptDialog` hands its FIRST child the whole rect
	## and lays every later sibling on top of it.
	var host := VBoxContainer.new()
	host.add_theme_constant_override("separation", 0)
	d.add_child(host)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if phone:
		## Borderless on a handset, so the title bar that named this window is
		## gone; the header inside the content is what replaces it, and unlike
		## the bar it scales.
		DccWidgets.phone_head(host, "Storage locations", "one folder picker per root")
		var scroll := ScrollContainer.new()
		scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
		host.add_child(scroll)
		scroll.add_child(body)
	else:
		host.add_child(body)

	body.add_child(DccTheme.label(
		"One folder picker per root. Each change saves immediately.", "text_ghost", DccTheme.FS_MICRO))
	body.add_child(DccTheme.rule())

	for key in DccSettings.ROOT_KEYS:
		## Side by side on a pointer, stacked on a handset. This is the one
		## thing a content scale cannot fix and `phone_window()`'s own header
		## names it: 140 px of label plus an absolute path plus a Browse button
		## inside a 412 dp column leaves the readout nothing to be read in.
		var row: BoxContainer = VBoxContainer.new() if phone else HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		var lbl := DccTheme.mono_label(String(DccSettings.ROOT_LABELS[key]), "text_dim", DccTheme.FS_SMALL)
		if not phone:
			row.custom_minimum_size.y = 24
			lbl.custom_minimum_size.x = 140
		row.add_child(lbl)
		var readout := DccTheme.mono_label(DccSettings.storage_root(key), "text", DccTheme.FS_SMALL)
		if phone:
			## The whole path, wrapped: the column is full width here, there is
			## vertical room, and the body scrolls. `clip_text` stays the
			## desktop answer because there the readout shares a row with a
			## fixed-width label and a button.
			readout.autowrap_mode = TextServer.AUTOWRAP_ARBITRARY
		else:
			readout.clip_text = true
		readout.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(readout)
		DccWidgets.action(row, "Browse…", func(): _browse_root(key, readout))
		body.add_child(row)
		if key == "atlas_cache":
			## §2.1: "Moving the atlas root invalidates the cache." As of
			## 2026-08-24 there is a real cache here -- the persistent tile
			## atlas WORLD ▸ Generate ▸ Finalize ▸ Bake writes (`bake_bridge.rs`), which
			## `EngineBridge.atlas_ready()` points at exactly this root. Moving
			## it does not delete anything: the chunks stay where they are and
			## the new root simply starts empty, which is the honest behaviour
			## and the one a browser cache pane has.
			var cache_note := DccTheme.label(
				"Baked map tiles are kept here. Moving the folder leaves the old tiles where they are. To free that space, first use Preferences ▸ Memory ▸ Clear this world's baked tiles….",
				"text_ghost", DccTheme.FS_MICRO)
			cache_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			## Desktop only, and this is load-bearing rather than tidying: a
			## `ScrollContainer` with an axis DISABLED folds its child's minimum
			## into its own on that axis, and a `Window` cannot be narrower than
			## its content. A 560 px measure inside a 412 dp column would push
			## the whole window wider than the screen with no scrollbar anywhere
			## to reveal it.
			if not phone:
				cache_note.custom_minimum_size.x = 560
			body.add_child(cache_note)

	var footnote := DccTheme.label(
		"Defaults follow this device's own user-data folder, so the paths differ by platform.",
		"text_ghost", DccTheme.FS_MICRO)
	footnote.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	if not phone:   ## See `cache_note` above for why a hard measure cannot go here.
		footnote.custom_minimum_size.x = 620
	body.add_child(footnote)

	## `1.0`, not `phone_scale()`: `phone_present()` below applies the scale once
	## as the window's `content_scale_factor`, and applying it again here would
	## square it. What this pass adds is the §13 tap floor, which a content
	## scale cannot give -- it maps 26 authored px onto 26 *dp*.
	if phone:
		phone_fit(d, 1.0)
	if not DccWidgets.phone_present(d, self):
		d.popup_centered()

## The storage-locations rows' own Browse… button. This is the call site
## "Select folder dialog 1920" was drawn for -- the mockup even titles itself
## "Select markdown vault folder", one of the roots this shell will grow
## (`MARKDOWN_VAULT_INTEGRATION.md`), and its foot states where the chosen
## folder's contents will be written. `DccBrowseDialog.choose_folder`'s
## callback takes the same single absolute path `FileDialog.dir_selected` did,
## so this function's body is otherwise unchanged.
func _browse_root(key: String, readout: Label) -> void:
	DccBrowseDialog.choose_folder(self,
		"Select %s folder" % String(DccSettings.ROOT_LABELS[key]).to_lower(),
		DccSettings.storage_root(key),
		"%s currently written to %s" % [String(DccSettings.ROOT_LABELS[key]),
			DccSettings.storage_root(key)],
		func(path: String):
			DccSettings.set_storage_root(key, path)
			readout.text = path)

## File ▸ Show project on disk (`DCC_SHELL_SPEC.md` §2.1) -- reveals
## `current_project_path`'s containing folder in the real OS file manager.
## `OS.shell_show_in_file_manager` (Godot 4.4+) is preferred; a version that
## predates it falls back to `shell_open` on the folder URI.
## Whether ANY undo history has a step to take: the look history or the
## heightmap/way stack. The ONE answer the Edit menu's Undo row and the menu-bar
## undo square both read (`menus.gd`, `dcc_shell.gd::_refresh_menu_squares`), so
## the two cannot drift. Which history `undo_last()` then consumes is
## `undo_target_label()`'s question.
## A grouped step (an Apply card's undo group) counts: it can be the only step, with the look and height stacks
## empty, and the phone chip and the toolbar squares would otherwise hide a step Edit > Undo takes (2026-11-23).
func can_undo_any() -> bool:
	return bridge.paint_can_undo() or look_history.can_undo() or bridge.can_undo() or undo_groups.wants_undo() or _planner_stops("stops_can_undo") or year_history.can_undo()

## The Redo mirror of `can_undo_any()`. `bridge.redo_available()` already answers
## false on a cdylib without the binding.
func can_redo_any() -> bool:
	return look_history.can_redo() or bridge.redo_available() or undo_groups.wants_redo() or _planner_stops("stops_can_redo") or year_history.can_redo()

## PC-8: asks the planner's stop history (`journey_planner_view.gd`, Start here / Add as stop / End here,
## one undo step each) `method`, false when the planner is not built yet. The one way the undo routing
## below reaches it, so a missing planner can never answer "yes".
func _planner_stops(method: String) -> bool:
	return journey_planner_view != null and bool(journey_planner_view.call(method))

## The gate `_undo_last_impl` / `_redo_last_impl` share. Returns `true` (caller must STOP)
## while `bridge.generating`, after writing a "Not done" status naming `what`; `false`
## otherwise, and for a null bridge. Never use it for a read.
func _engine_busy_for_history(what: String) -> bool:
	if bridge == null or not bridge.generating:
		return false
	set_status("hint", "Not done: %s -- the world is generating. Try again when it finishes." % what, "warn")
	return true

## Label of the step `undo_last()` would take right now (look or height), or ""
## when nothing can be undone. Uses `look_history.wants_undo()`, i.e. exactly the
## routing `undo_last()` uses.
func undo_target_label() -> String:
	if undo_groups.wants_undo():
		return undo_groups.undo_label()
	if _planner_stops("stops_wants_undo"):
		return journey_planner_view.stops_undo_label()
	if year_history.wants_undo():
		return year_history.undo_label()
	if bridge.paint_can_undo():
		return "Paint stroke"
	if look_history.wants_undo(bridge):
		return look_history.undo_label()
	return bridge.undo_label() if bridge.can_undo() else ""

## Label of the step `redo_last()` would take right now, or "" when none; the
## mirror of `undo_target_label()`.
func redo_target_label() -> String:
	if undo_groups.wants_redo():
		return undo_groups.redo_label()
	if _planner_stops("stops_wants_redo"):
		return journey_planner_view.stops_redo_label()
	if year_history.wants_redo():
		return year_history.redo_label()
	if look_history.wants_redo(bridge):
		return look_history.redo_label()
	return bridge.redo_label() if bridge.redo_available() else ""

## The single Undo entry point (Edit row, toolbar square, phone chip, Ctrl+Z): runs
## `_undo_last_impl()` then re-syncs every control that shows undo state, so the
## keyboard path cannot leave the squares or the Edit rows stale.
func undo_last() -> void:
	_undo_last_impl()
	_refresh_undo_ui()

## The single Redo entry point; mirror of `undo_last()` (also Ctrl+Shift+Z, Ctrl+Y).
func redo_last() -> void:
	_redo_last_impl()
	_refresh_undo_ui()

## Refresh the Edit menu's Undo/Redo rows (a disabled row swallows its accelerator,
## `menus.gd::refresh_undo_rows`) and the toolbar squares.
## Also refreshes the phone's undo chip. The planner's stop steps report their changes only here (`_record_step`,
## `stops_undo`, `stops_redo` in `journey_planner_view.gd`): a stop press has no change signal of its own, and the chip only listened to the
## bridge and the look, group and year histories (OUTSTANDING_WORK, "the undo chip does not refresh on a planner stop
## press"). `_refresh_phone_undo_chip` does nothing where no chip is built (desktop, tablet).
func _refresh_undo_ui() -> void:
	menus.refresh_undo_rows()
	_refresh_phone_undo_chip()
	if has_method("_refresh_menu_squares"):
		call("_refresh_menu_squares")

## `Edit ▸ Undo` / Ctrl+Z — the reference's `undoBtn` (`undoLast`), register
## ED-01. Pops one committed height field back off the engine's bounded stack.
##
## Repaints by writing `map_view.texture` directly rather than calling
## `ViewportHost.refresh()`, which re-reads every layer as well: an undone edit
## moved only these. The same two lines `world_workspace.gd`'s
## `_on_sculpt_commit` already uses for the commit this reverses.
##
## The engine deliberately does not re-run flow, rivers or climate here -- see
## `undo.rs` -- so the status hint says which stages are now behind the height
## field rather than leaving that to be discovered.
##
## **Refused while a generation or landmark run holds the engine** (arming-panics sweep
## 2026-10-11): the look branch writes appearance state through the bridge and the height
## branch calls `undo_last()`, and both are `Gd<WorldGen>::bind() failed` panics with the worker
## running (a generate clears the stack anyway). Says so in the status bar rather than
## claiming "Nothing to undo", and pops nothing -- the entry is still there afterwards.
func _undo_last_impl() -> void:
	if _engine_busy_for_history("Undo"):
		return
	## LLM-5: a grouped change on top of every history is undone whole, in one
	## press; a member of one that is NOT on top is refused rather than split.
	## With no group both calls answer at once and nothing below changes.
	if undo_groups.wants_undo():
		_group_step(true)
		return
	## PC-8: a planner stop press (Start here / Add as stop / End here) made after every other edit is
	## undone first; `stops_wants_undo()` derives "after" from the other histories' depth.
	if _planner_stops("stops_wants_undo"):
		journey_planner_view.stops_undo()
		return
	## PC-3 leftover: the strip's + Record year, one undo step (`year_record_history.gd`).
	if year_history.wants_undo():
		var yr: Dictionary = year_history.undo()
		set_status("pass" if bool(yr["ok"]) else "hint",
			("undid %s" % String(yr["text"]).to_lower()) if bool(yr["ok"]) else String(yr["text"]),
			"text_dim" if bool(yr["ok"]) else "warn")
		return
	## ET-D2/D3: an uncommitted paint stroke is the newest edit there is (a commit empties the draft), so
	## it is taken back before any look or height step. Only the active layer's draft; committed paint
	## has no undo (`paint_commit`'s ledger note).
	if bridge.paint_can_undo():
		bridge.paint_undo()
		if viewport != null:
			viewport.set_preview_texture(bridge.build_paint_preview_texture(), true)
		set_status("pass", "undid paint stroke", "text_dim")
		return
	var split: String = undo_groups.blocks_single_undo(look_history.wants_undo(bridge))
	if split != "":
		set_status("hint", split, "warn")
		return
	## Ruling BY item 2: when the most recent edit was a look edit, this press
	## belongs to the look history (`look_history.wants_undo()` explains how "most
	## recent" is derived). The heightmap path below is unchanged.
	if look_history.wants_undo(bridge):
		look_undo()
		return
	## Ruling BA: the next step may be a way deleted from the context card
	## rather than a height snapshot. Asked before the call, since after it the
	## answer is about the step below.
	var kind := bridge.undo_next_subsystem()
	var label := bridge.undo_last()
	if label == "":
		set_status("hint", "Nothing to undo.", "text_ghost")
		return
	## Edit-from-context undo: a label, icon or landmark-name edit. The bridge already published
	## `annotations_restored` (every surface redrew), so nothing is repainted here but the History panel.
	if kind == "annotation":
		var ast: Dictionary = bridge.undo_stats()
		var aleft := int(ast.get("depth", 0)) + int(ast.get("way_depth", 0)) + int(ast.get("annotation_depth", 0))
		set_status("pass", "undid %s" % label.to_lower(), "text_dim")
		set_status("hint", "%d undo step%s left · it is back as it was" % [aleft, "" if aleft == 1 else "s"], "text_ghost")
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_history()
		return
	## F26: a sphere made a faction, unmade. The claims, the roster and the places moved: the polity-move refresh.
	if kind == "sphere":
		place_editor_window.polity_moved.emit()
		place_editor_window.place_changed.emit()
		set_status("pass", "undid %s" % label.to_lower(), "text_dim")
		set_status("hint", "it is a city-state again", "text_ghost")
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_history()
		return
	if kind == "civ":
		notify_ways_changed()
		var st: Dictionary = bridge.undo_stats()
		var left := int(st.get("depth", 0)) + int(st.get("way_depth", 0))
		set_status("pass", "undid %s" % label.to_lower(), "text_dim")
		set_status("hint", "%d undo step%s left · the way is back where it was" % [left, "" if left == 1 else "s"], "text_ghost")
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_history()
		return
	if viewport != null:
		viewport.map_view.texture = bridge.color_texture()
		## `world_workspace.gd::_on_sculpt_commit`'s third line, same reason:
		## a live LOD tile keeps its own captured `base_tex` from the OLD
		## texture (`OUTSTANDING_WORK.md`, "the in-session tile cache is not
		## invalidated by a sculpt").
		viewport.invalidate_lod_tiles()
		viewport.set_preview_texture(null)
	var stats: Dictionary = bridge.undo_stats()
	set_status("pass", "undid %s" % label.to_lower(), "text_dim")
	set_status("hint", "%d undo step%s left · flow, rivers and climate are not re-run" % [
		int(stats.get("depth", 0)), "" if int(stats.get("depth", 0)) == 1 else "s"], "text_ghost")
	## ED-02: the ledger lost a row, so the panel showing it is stale. A no-op
	## unless History is the live context.
	if right_dock_ctrl != null:
		right_dock_ctrl.refresh_history()

## LLM-5: undo (`undo_side`) or redo the top grouped change in one step, then
## repaint what its members moved, with the same lines the single-step paths
## use: the map texture written directly (lighter than `ViewportHost.refresh()`)
## when a height step moved, the way views when a way step
## moved, the History panel always. Look and paint members refresh their own
## editors inside the group (`_restore_look`, the paint tool's step). A
## refused group changes nothing and says why. Never regenerates: a group
## whose world was replaced restores settings only, and the hint says so.
func _group_step(undo_side: bool) -> void:
	var r: Dictionary = undo_groups.undo() if undo_side else undo_groups.redo()
	if not bool(r.get("ok", false)):
		set_status("hint", "Not done: %s" % String(r.get("reason", "")), "warn")
		return
	if int(r.get("height", 0)) > 0 and viewport != null:
		viewport.map_view.texture = bridge.color_texture()
		viewport.invalidate_lod_tiles()
		viewport.set_preview_texture(null)
	if int(r.get("way", 0)) > 0:
		notify_ways_changed()
	## A label, icon or landmark-name member needs no repaint here: the bridge published `annotations_restored` as
	## the engine took the step, and every surface that draws them redrew then.
	if right_dock_ctrl != null:
		right_dock_ctrl.refresh_history()
	set_status("pass", "%s %s" % ["undid" if undo_side else "redid", String(r.get("label", "")).to_lower()], "text_dim")
	if bool(r.get("world_changed", false)):
		set_status("hint", "settings %s · the world on screen was generated after this change; Generate to see them" % ["restored" if undo_side else "re-applied"], "text_ghost")
	elif int(r.get("height", 0)) > 0:
		set_status("hint", "one step · flow, rivers and climate are not re-run", "text_ghost")

## Undo one LOOK step: write the entry's `before` snapshot back through the same
## bridge setters the editors use, then refresh every view of it (CARTO rows and
## bar, biome swatches, style gallery, right-dock stops section, the map). The
## look history is the only thing stepped; the heightmap stack is untouched.
func look_undo() -> void:
	var e: Dictionary = look_history.undo(bridge)
	if e.is_empty():
		set_status("hint", "Nothing to undo.", "text_ghost")
		return
	_restore_look(e["before"])
	set_status("pass", "undid %s" % String(e["label"]).to_lower(), "text_dim")

## Redo one LOOK step: the mirror of `look_undo()`, applying `after`.
func look_redo() -> void:
	var e: Dictionary = look_history.redo(bridge)
	if e.is_empty():
		set_status("hint", "Nothing to redo.", "text_ghost")
		return
	_restore_look(e["after"])
	set_status("pass", "redid %s" % String(e["label"]).to_lower(), "text_dim")

## Shared body of `look_undo()`/`look_redo()`. The Rendering-advanced appearance
## keys a preset moves are the render workspace's (`_preset_appearance_keys()`),
## so the write goes through it; with no render workspace there is nothing a look
## edit could have been made from, and this is a no-op.
func _restore_look(snap: Dictionary) -> void:
	var rw: RenderWorkspace = null
	for ws in _workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			rw = ws._render
	if rw == null:
		return
	look_history.apply(bridge, snap, RenderWorkspace._preset_appearance_keys())
	rw.on_look_restored(snap)
	if right_dock_ctrl != null:
		right_dock_ctrl.on_look_restored(snap)

## A way list changed under the overlay (a way deleted from the context card,
## or put back by Undo -- Ruling BA): every workspace that draws or lists ways
## re-reads them. `dcc_shell.gd`'s phone Undo chip (`_do_phone_undo()`) used to
## call `bridge.undo_last()` directly and call this itself for a "civ" kind;
## it now calls this class's own `undo_last()` above instead (so the height
## case gets the repaint that call also does), which already reaches this
## function for that same kind -- kept `func`-public rather than private since
## nothing else about the split above changed.
func notify_ways_changed() -> void:
	for ws in _workspaces:
		if ws.has_method("on_ways_changed"):
			ws.on_ways_changed()

## The mirror of `undo_last()`, and the destination the menu bar's `↷` square
## calls (`DccShell._menu_bar_redo()`). Same two lines of repaint, same reason:
## write `map_view.texture` directly rather than calling `ViewportHost.refresh()`,
## which re-reads every layer as well.
##
## Guarded on the binding rather than assumed present, exactly as `menus.gd`'s
## own `Redo` row is: `EngineBridge.redo_last()` answers `false` on a cdylib that
## predates the global redo cursor, and the square in front of this is already
## drawn disabled with that reason when it does.
##
## `menus.gd`'s `Edit ▸ Redo` row delegates here (`_on_edit`'s `ID_REDO`), so there is one
## redo path the way there is one undo path; the second copy it once held is gone.
func _redo_last_impl() -> void:
	if _engine_busy_for_history("Redo"):
		return
	## LLM-5: the mirror of `_undo_last_impl()`'s group branch and guard.
	if undo_groups.wants_redo():
		_group_step(false)
		return
	## PC-8: the mirror of `_undo_last_impl()`'s planner branch.
	if _planner_stops("stops_wants_redo"):
		journey_planner_view.stops_redo()
		return
	if year_history.wants_redo():
		var yr2: Dictionary = year_history.redo()
		set_status("pass", "redid %s" % String(yr2["text"]).to_lower(), "text_dim")
		return
	var split: String = undo_groups.blocks_single_redo(look_history.wants_redo(bridge))
	if split != "":
		set_status("hint", split, "warn")
		return
	## Ruling BY item 2: the mirror of `undo_last()`'s look branch.
	if look_history.wants_redo(bridge):
		look_redo()
		return
	if not bridge.redo_available():
		set_status("hint", "Nothing to redo.", "text_ghost")
		return
	var label := bridge.redo_label()
	if not bridge.redo_last():
		set_status("hint", "Nothing to redo.", "text_ghost")
		return
	## A redone label, icon or landmark-name edit is now the newest undo step; the bridge already
	## published `annotations_restored`, and no height texture changed.
	if bridge.undo_next_subsystem() == "annotation":
		set_status("pass", "redid %s" % label.to_lower(), "text_dim")
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_history()
		return
	## F26: a redone "Make this sphere a faction" promoted the sphere again: the polity-move refresh `promote_sphere`
	## makes, and no height texture changed.
	if bridge.undo_next_subsystem() == "sphere":
		place_editor_window.polity_moved.emit()
		place_editor_window.place_changed.emit()
		set_status("pass", "redid %s" % label.to_lower(), "text_dim")
		set_status("hint", "Edit > Undo makes it a city-state again", "text_ghost")
		if right_dock_ctrl != null:
			right_dock_ctrl.refresh_history()
		return
	if viewport != null:
		viewport.map_view.texture = bridge.color_texture()
		## Same third line `undo_last()` above uses, same reason.
		viewport.invalidate_lod_tiles()
		viewport.set_preview_texture(null)
	set_status("pass", "redid %s" % label.to_lower(), "text_dim")
	## ED-02: the ledger cursor moved, so the panel showing it is stale. A no-op
	## unless History is the live right-dock context.
	if right_dock_ctrl != null:
		right_dock_ctrl.refresh_history()

## `Edit ▸ Undo history…` (`GUI_GAP_REGISTER.md` **ED-02**). A right-dock
## context, per `DCC_SHELL_SPEC.md` §7.1 proposal 3 -- selection-adjacent, and
## the dock is already the context-driven surface. Not a window: a window for
## a list that is read *against* the map would cover the map.
func open_undo_history() -> void:
	if right_dock_ctrl != null:
		right_dock_ctrl.show_history()

## `File ▸ Show project on disk`: reveals `current_project_path` in the OS file
## manager (no-op for an unsaved world or on touch devices; see `reveal_on_disk()`).
func show_project_on_disk() -> void:
	reveal_on_disk(current_project_path)

## `File ▸ Share project…`. Saves the world to its project file (the ordinary save path: `save_project()`,
## which asks for a name first when the world has never been saved), then, once the write has succeeded:
##
##   - **Android:** `share_file()` on the `CartalithPen` plugin singleton opens the system share sheet with
##     ACTION_SEND for a FileProvider content:// uri to a cache copy of the file, read permission granted to the
##     receiver (`android/pen-plugin`, `CartalithPenPlugin.share_file`). The project is a `.ctl` zip, sent as
##     `application/zip`. A build without the plugin, or one whose plugin predates `share_file`, says so in the
##     status line; the device is the owner's check, this path has never run off a device.
##   - **Desktop:** `reveal_on_disk()` shows the saved file in the OS file manager, from which it can be attached
##     or copied. No share sheet exists there.
##
## Never silent: every outcome sets the status line. `_share_spy` is a test seam only: a probe sets a Callable
## taking the saved path and it replaces the platform call, so a desktop probe can prove the call is made.
var _share_spy: Callable = Callable()

## Shares the project: writes it first (asking where to save when it has no path yet), then hands the written file to
## the platform share through `_share_saved_file`. Refuses with a status line when there is no world.
func share_project() -> void:
	if not bridge.has_world:
		set_status("hint", "no world to share", "accent")
		return
	var shared := func() -> void:
		_share_saved_file(current_project_path)
	if current_project_path == "":
		save_project_as(shared)
		return
	await _write_project_busy(current_project_path, shared, _include_lod_tiles_pref)

## The platform half of `share_project()`; `path` is the file that was just written.
func _share_saved_file(path: String) -> void:
	if _share_spy.is_valid():
		_share_spy.call(path)
		return
	if OS.get_name() == "Android":
		if Engine.has_singleton("CartalithPen"):
			var plugin: Object = Engine.get_singleton("CartalithPen")
			if plugin.has_method("share_file"):
				var ok: Variant = plugin.call("share_file", ProjectSettings.globalize_path(path),
					"application/zip", "Share %s" % path.get_file())
				set_status("hint", "sharing %s" % path.get_file() if ok == true
					else "could not share %s; the project is saved at %s" % [path.get_file(), path], "accent")
				return
		set_status("hint", "sharing is not available here; the project is saved at %s" % path, "accent")
		return
	if reveal_on_disk(path):
		set_status("hint", "saved %s and showed it in the file manager" % path.get_file(), "text_ghost")
	else:
		set_status("hint", "saved %s; no file manager to show it in" % path.get_file(), "accent")

## Ruling FL item 2a: hands one plain file (the quick bar layout, `application/json`) to the Android share sheet through the
## same `CartalithPen.share_file` plugin call `_share_saved_file()` uses for a project, and answers the sentence to
## show (also never silent: the caller says it). A build without the plugin says so. Off Android there is no share sheet
## and the file stays where it was written. `_share_spy` replaces the platform call in a probe, as for a project.
func share_user_file(path: String, mime: String, share_title: String) -> String:
	if _share_spy.is_valid():
		_share_spy.call(path)
		return "sharing %s" % path.get_file()
	if OS.get_name() == "Android":
		if Engine.has_singleton("CartalithPen"):
			var plugin: Object = Engine.get_singleton("CartalithPen")
			if plugin.has_method("share_file"):
				var ok: Variant = plugin.call("share_file", ProjectSettings.globalize_path(path), mime, share_title)
				return "sharing %s" % path.get_file() if ok == true else "could not share %s" % path.get_file()
		return "sharing is not available here"
	return "saved %s" % ProjectSettings.globalize_path(path)

## Show `path` in the desktop file manager. Extracted from
## `show_project_on_disk()` so an export can end somewhere rather than in
## silence: `data_manager_window.gd` reported how many pixels and how many
## seconds and never where the file went.
##
## **Desktop only, and that is deliberate rather than an omission.** Android
## has no file manager to hand a path to -- `DisplayServer` reports the
## capability but the intent lands nowhere useful -- so on a phone or tablet
## the caller's status line, which names the file, is the whole answer.
## Returns whether it actually did anything, so a caller can word its status
## accordingly instead of promising a window that never opens.
func reveal_on_disk(path: String) -> bool:
	if path == "" or DccTheme.is_touch():
		return false
	if OS.has_method("shell_show_in_file_manager"):
		OS.shell_show_in_file_manager(path)
	else:
		OS.shell_open("file://" + path.get_base_dir())
	return true

## `DCC_SHELL_SPEC.md` §4.5.4's 2026-08-19 addition: Journey is an INFRA tool
## takeover, not a dialog -- this arms it exactly like any other tool
## (`journey_planner_view.gd` does the actual region swap, listening to
## `tool_armed`).
##
## **Every entry point converges here, and the list changed on 2026-09-05.** The
## owner's structural-move ruling (`LARGE_ITEM_RULINGS.md`, item 4) retired
## `Data ▸ Journey planner… ⇧J` and made the CIVIL rail node `planner` the
## planner's home, per `00-REPLACEMENT-PLAN.md` §1.1 and v3. What calls this now:
##
##   - the rail node (`dcc_shell.gd::_on_rail_node_pressed()`), desktop and phone
##   - the phone STORY tab's Journeys band (`dcc_shell.gd::PHONE_TABS`; the PLAN tab it replaced, MS-2)
##   - `right_dock.gd`'s `Logistics` and `Plan a journey` actions
##   - `infrastructure_workspace.gd`'s `Open Journey Planner`
##   - `⇧J`, now bound in `_unhandled_key_input()` below rather than as a menu
##     accelerator -- a rail node has no accelerator column
##
## **The domain switch is load-bearing** (`GUI_GAP_REGISTER.md` IN-10, owner
## report 2026-08-24: "there is no way to plan a Journey"). Journey's takeover
## only paints when CIVIL is the active domain -- `journey_planner_view.gd`'s
## `_recompute_visibility()` requires `app.active_domain() == "civilization"`,
## correctly, since the view swaps *that domain's* region and would otherwise
## paint over WORLD's or CARTO's dock. But the shell opens on WORLD, and the
## entry points reachable from anywhere only armed the tool. From WORLD or CARTO
## the result was an item that changed nothing on screen at all: the tool armed,
## the status line said so in ghost text at the far corner, and every other pixel
## stayed put. Verified live from a fresh launch before the fix.
##
## `select_domain_mode()` rather than `select_domain()` since 2026-09-05: the
## planner now owns a rail node, so every route into it must light that node and
## open its `Travel` category, or the rail would say `Landmarks` over an open
## planner. The extra work over `select_domain()` is a `RAIL_NODES` lookup, the
## mode write the rail paints from, and one `Workspace.open_category()` that
## emits only when the body is hidden.
##
## **PC-8 (Ruling DY, PQ4): on the desktop the planner is its own window**, so
## the domain switch above is the swap's and is skipped there: the window does
## not live in CIVIL's region, and switching domain would take the user's dock
## and map context away for a window that does not need it (flow F2: "the
## planner opens in its own window, the map still live"). The CIVIL rail's
## Journey planner node still lights its own node, because its press handler
## writes the mode before calling here (`dcc_shell.gd::_on_rail_node_pressed`).
func open_journey_planner() -> void:
	## Named steps for the device lag log: the planner's first open adds about 9 700 controls outside any named step on the PC
	## (`tools/tabswitch_drive.gd`), so a phone run should say which of these two it is.
	if not planner_in_window():
		LagLog.step_begin("planner/select_domain_mode")
		select_domain_mode("civilization", "planner")
		LagLog.step_end()
	LagLog.step_begin("planner/open")
	journey_planner_view.open()
	LagLog.step_end()
	_planner_cold = false

## **True until the planner has opened once for the current world** (6T 2026-12-14: the first open after a generate drew no
## frame for 6.27 s on the OnePlus 6T, later opens 0.16 s; `device-6t-2026-12-14/README.md`). The first open is where the
## engine's lazily built planner inputs are paid for (the first `jp_compute`: 15 ms of the wildlife forage cache and about
## 50 ms more for the route on the PC, measured by `tools/sixt3_drive.gd` `planner1`), on the main thread, and they cannot be
## moved to the generate's worker from the shell: `jp_compute` takes a Godot dictionary, which a worker may not touch
## (`godot-ffi`'s single-thread guard panics). Re-armed by every generate and every open of a world (`_arm_planner_cold`).
var _planner_cold := true

func _arm_planner_cold(_arg = null) -> void:
	_planner_cold = true

## `open_journey_planner()` for the menu rows: the first open of a world on the phone and tablet (the swap form; the desktop's
## window opens on its own) runs under the busy card, so the screen says something while the planner's inputs are built
## instead of showing the pressed row for seconds. Later opens, which are fast, open at once with no card to flash.
## A coroutine only on the cold path; callers that do not `await` it still open the planner.
func open_journey_planner_with_card() -> void:
	if _planner_cold and not planner_in_window():
		await busy_run("Opening the journey planner", open_journey_planner)
	else:
		open_journey_planner()

## As `open_journey_planner()`, but seeds the planner's own committed-route
## selection first -- `right_dock.gd`'s "Plan a journey" button's entry point
## once a measured path has been committed as a real route to hand off. See
## `journey_planner_view.gd::open_with_route()`'s own doc comment.
func open_journey_planner_with_route(route_index: int) -> void:
	if not planner_in_window():
		select_domain_mode("civilization", "planner")
	journey_planner_view.open_with_route(route_index)

## PC-8 (Ruling DY, PQ4). True where `open_journey_planner()` opens the planner in its own window: the
## desktop form, the form PC-7's non-blocking windows apply to (`ContextWindow.applies()`). False on the
## tablet and the phone, which keep the shipped swap (`PC_SHELL_PROPOSAL.md` §3.7, §3.11). Decided by the
## form factor, which is fixed from boot, so `menus.gd::_story()` (built once) and the planner's `setup()`
## (run once) read the same answer. Must never answer true where the window does not exist: the Story row's
## tooltip would promise a window while the swap hides the map.
func planner_in_window() -> bool:
	return CONTEXT_WINDOW.applies(self)

## `credits.gd` extends AcceptDialog and fills `%CreditsText` from `_ready`, so
## the scroll and the label have to exist *before* the script runs -- hence
## building the body first and attaching the script last. The attribution it
## carries is a standing obligation (`PROVENANCE.md`), not decoration, which is
## why this is the one Help item that is fully live.
## **The body was empty, and the reason is the order of the last four lines.**
## `_ready()` fires when a node ENTERS THE TREE, and `add_child(dlg)` is what
## puts it there -- so by the time `set_script()` attached `credits.gd`, that
## script's `_ready()` had already missed its only chance to run. Attaching a
## script to a node already inside the tree does not re-run it. The window
## therefore opened with a correctly built, correctly named, entirely blank
## `RichTextLabel` (parallel phone sweep, 2026-08-25, and true on the desktop
## build just as much -- this was never a phone bug).
##
## Fixed by attaching the script BEFORE the node enters the tree, which also
## means `owner`/`unique_name_in_owner` -- the two lines `%CreditsText` needs --
## have to be set before that. The comment this replaces had the dependency
## exactly backwards: the body has to exist before the script runs, which it
## does either way, because both are built here and neither needs the tree.
##
## Held in `_credits_dialog` rather than dropped on the floor: a second Help ▸
## Credits used to build a second dialog and leave the first one parented
## forever, and nothing in this file could close either.
var _credits_dialog: AcceptDialog = null

## `Help ▸ Credits`: builds the credits dialog once (kept in `_credits_dialog`)
## and presents it; later calls re-present the same dialog. The script must be
## attached before the node enters the tree -- see the block above `_credits_dialog`.
func open_credits() -> void:
	if not is_instance_valid(_credits_dialog):
		_credits_dialog = _build_credits_dialog()
	_present_credits()

## Builds the credits dialog for the class the shell is in now and parents it to this node (never presents it): the
## constructor `open_credits()` and `_make_window("_credits_dialog")` (MS-1 S4.5, a class swap rebuilds it) share, so a
## re-presented dialog cannot differ from a first open. The caller assigns `_credits_dialog`.
func _build_credits_dialog() -> AcceptDialog:
	var dlg := AcceptDialog.new()
	dlg.title = "Credits & academic principles"
	dlg.size = Vector2i(720, 640)
	dlg.ok_button_text = "Close"
	## PH-12. A phone gets the shared treatment: borderless, a content-scaled
	## fill and the tap floor. Neither form gives the text a least size: at 680 x 560
	## it lay over the Close row on a low main window. `phone_window()` also turns `wrap_controls` off, which
	## a `fit_content` `RichTextLabel` of this length badly needed.
	var phone := DccWidgets.phone_window(dlg, self)

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var text := RichTextLabel.new()
	text.name = "CreditsText"
	text.bbcode_enabled = true
	text.fit_content = true
	text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(text)
	if phone:
		var outer := VBoxContainer.new()
		outer.add_theme_constant_override("separation", 0)
		DccWidgets.phone_head(outer, "Credits", "attribution & academic principles")
		outer.add_child(scroll)
		dlg.add_child(outer)
	else:
		dlg.add_child(scroll)
	text.owner = dlg
	text.unique_name_in_owner = true
	dlg.set_script(load("res://credits.gd"))
	add_child(dlg)
	if phone:
		phone_fit(dlg, 1.0)
	return dlg

## Shows `dlg` (default `_credits_dialog`) the platform's way: the phone's `phone_present()`, else
## a centred popup. The parameter is for `credits.gd::represent_restore()`, which presents ITSELF, so a dialog built apart from the
## field (the probe's oracle) is not silently presented through the field's instance.
func _present_credits(dlg: AcceptDialog = null) -> void:
	var d := _credits_dialog if dlg == null else dlg
	if DccWidgets.phone_present(d, self):
		return
	d.popup_centered()

## The second instance of `open_storage_locations()`'s defect, in the same file
## and reached the same way: MORE ▸ Help & about ▸ About, which
## `phone_menu.gd::_fill_help() (deleted by MS-4)` draws through `_rest_of()` over the real Help
## popup. Measured on glass before the fix (`_dlgscale_probe.gd`): a 270 x 100
## window, `content_scale_factor` 1.0000, `OK` **29 physical px** against the
## same 115 px floor.
##
## `dialog_text` cannot survive the phone branch, and that is not a style
## preference: it is an `AcceptDialog` **internal** child, so `phone_fit()` --
## which walks `get_children()` -- has no route to it, exactly as that dialog's
## button bar had none. On a handset the same two lines are drawn as real
## content instead, under the header that replaces the title bar
## `phone_window()` takes away.
## The build version, `v.YY.MM.DD-NNN` (owner, 2026-11-17), read from
## `res://version.txt`, which `tools/bump_version.py` writes once per build.
## Returns "unversioned" when the file is absent or empty -- never a guessed
## version, so a stale or hand-run build cannot pass for a numbered one.
static func app_version() -> String:
	var f := FileAccess.open("res://version.txt", FileAccess.READ)
	if f == null:
		return "unversioned"
	var v := f.get_as_text().strip_edges()
	return v if not v.is_empty() else "unversioned"

## Opens the About dialog: the version string, the build id, the port's origin and the Godot and OS versions. Phone form
## is a full-screen sheet; the desktop dialog grows around its text.
func open_about() -> void:
	var d := AcceptDialog.new()
	d.title = "About Cartalith"
	## Version first (owner, 2026-11-17: "keep it in the help about"): the
	## `v.YY.MM.DD-NNN` string from `res://version.txt`, bumped once per build
	## by `tools/bump_version.py`; the source hash after it tells two builds of
	## one version apart. A missing file reads "unversioned", never a made-up number.
	var body := "Cartalith %s (build %s)\nNative port of Cartalith Gen1 v2.10.\nGodot %s · %s" % [
		app_version(), DccShell.build_id(), Engine.get_version_info().string, OS.get_name()]
	var phone := DccWidgets.phone_window(d, self)
	## This window declares no size at all -- on desktop it has only ever been
	## as big as `wrap_controls` grew it around `dialog_text`, so turning that
	## off (which `phone_window()` does for every platform) would leave the
	## pointer build a default-sized box with the text clipped inside it. The
	## phone does not need the growth: `phone_present()` fills the screen.
	d.wrap_controls = not phone
	add_child(d)
	if phone:
		var col := VBoxContainer.new()
		col.add_theme_constant_override("separation", 0)
		d.add_child(col)
		DccWidgets.phone_head(col, "About", "build & platform")
		var pad := DccWidgets.pad(col, 16, 12, 16, 12)
		var l := DccTheme.label(body, "text", DccTheme.FS_BODY)
		l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		pad.add_child(l)
		phone_fit(d, 1.0)
	else:
		d.dialog_text = body
	if not DccWidgets.phone_present(d, self):
		d.popup_centered()

## The five `Window ▸` region rows plus `Reset layout`.
##
## **Three of the six needed a phone branch, and `UNWIRED_FUNCTIONS.md`
## registered all three as dangerous-class: drawn live, doing the wrong thing.**
## The desktop model -- a region is a node and the row flips its `visible` --
## holds for the timeline and the domain rail in every composition, and breaks
## for the other three on a handset:
##
##   - **Left dock / Right dock.** On the phone these two nodes are the sheets,
##     and a sheet's truth is not its `visible` flag but `DccShell`'s
##     `_left_sheet_open`/`_right_sheet_open`, which the system-back chain
##     (`DccShell._phone_back()`) tests to decide whether back has a level to
##     leave. Writing `visible` behind the flag's back put a full-screen sheet
##     on the map that **back would not close** -- the one gesture Android users
##     have no alternative to. Routed through `_set_sheet_open()`, which owns
##     both halves and also closes whatever overlay was in front of it.
##   - **Status bar.** The desktop status strip is parked inside the hidden
##     `PhoneMenuModel` host on a phone, so the row moved a check mark over a
##     node that could never become visible. See
##     `DccShell.set_status_region_shown()` for what the row acts on instead and
##     why that surface is a setter pair rather than a node.
##
## `Reset layout` compounded all three: it re-showed every mapped node, which on
## a phone meant both sheets drawn at once (they are mutually exclusive) with
## both open-flags still `false`. Its phone form closes them instead, which is
## the layout the phone boots into.
func toggle_region(id: int) -> void:
	if id == DccMenus.ID_WIN_RESET:
		if is_phone():
			_set_sheet_open("left", false)
			_set_sheet_open("right", false)
			set_status_region_shown(true)
		for node in _region_nodes.values():
			(node as CanvasItem).visible = true
		## `resetlayout` (`ENV:2052`) writes `railExp:false` alongside the five
		## region flags, and it has to: the expansion column is not one of the
		## regions this loop re-shows, so a reset that left it open would leave
		## the one piece of chrome the user cannot reach from this menu in
		## whatever state they had put it in. Cheap, and it makes "reset" mean
		## the layout the shell boots into.
		set_rail_expanded(false)
		return
	## The three phone-conditional rows. `_region_nodes` carries no entry for
	## them on a phone (see where it is built), so this is the only path they
	## can take there and the desktop path is untouched.
	if is_phone():
		if id == DccMenus.ID_WIN_LEFT:
			_set_sheet_open("left", not _left_sheet_open)
			return
		if id == DccMenus.ID_WIN_RIGHT:
			_set_sheet_open("right", not _right_sheet_open)
			return
		if id == DccMenus.ID_WIN_STATUS:
			set_status_region_shown(not is_status_region_shown())
			return
	if not _region_nodes.has(id):
		return
	var node: CanvasItem = _region_nodes[id]
	node.visible = not node.visible
	## `Window ▸ Timeline` can turn the strip on from any domain, including the
	## two `_on_workspace_changed` hides it in — and its contents are built by
	## that same handler, so without this it comes back blank.
	if id == DccMenus.ID_WIN_TIMELINE:
		_fill_timeline_strip()

## The query counterpart `toggle_region()` never had. **Part A, 2026-09-13**:
## `menus.gd`'s Window popup checked each of the five region rows once at
## build time and only ever flipped that shadow locally, in
## `_sync_region_checks()`, on a press of the SAME row -- it never read the
## real state back, so a region opened or closed any other way (the phone
## sheets' own close button, `phone_menu.gd::_open_left_sheet() (deleted by MS-4)` from the
## CIVIL/Simulation rows, `Reset layout`'s phone branch, a restored layout)
## left the checkmark stale until restart. `_leftdockcheck_probe.gd`
## reproduces it at boot: Left dock reads checked while `_left_sheet_open` is
## still `false`.
##
## Mirrors `toggle_region()`'s own branches exactly, id for id, so the two
## can never name a region the other does not act on: RESET is not a region
## and is deliberately absent here, same as it is absent from
## `WIN_REGION_IDS`.
func is_region_shown(id: int) -> bool:
	if is_phone():
		if id == DccMenus.ID_WIN_LEFT:
			return _left_sheet_open
		if id == DccMenus.ID_WIN_RIGHT:
			return _right_sheet_open
		if id == DccMenus.ID_WIN_STATUS:
			return is_status_region_shown()
	if not _region_nodes.has(id):
		return false
	return (_region_nodes[id] as CanvasItem).visible
