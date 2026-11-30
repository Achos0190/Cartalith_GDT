extends AcceptDialog
class_name TravelLibraryWindow

## MS-1 S4.5 (`window_represent.gd`, `S4_INVENTORY.md` section 18.7): the contract's shared helpers.
const WindowRepresent := preload("res://shell/window_represent.gd")

## `TRAVEL_LIBRARY_SPEC.md`'s Data ▸ Travel library… window (⇧L) --
## `design/Journey Planner DCC.dc.html`'s `2a` (menu item, already wired in
## `menus.gd`) and `2b` (this window: list + inspector). An ADDITION to the
## original DCC shell, not part of `DCC_SHELL_SPEC.md` -- §1 of the spec:
## "an information layer, nothing more... no route is stored, no plan is
## computed in this window."
##
## Structure per `2b`: tabbed by definition type (Animals & mounts /
## Vehicles / Vessels / Party set-ups), each tab an entries rail (Custom
## section + Stock section, counts per section, filter box) plus an
## inspector pane for the selected entry, grouped exactly as
## `TRAVEL_LIBRARY_SPEC.md` §3 groups each type's fields.
##
## **What is real vs. disclosed, control by control**: everything this file
## shows is real, live `#[func]` data (`lib.rs`'s `tl_*` block, wired this
## dispatch) -- list/get/duplicate/add-blank/delete/edit/reset-to-stock/
## capture-from-planner all round-trip through the actual GDExtension
## boundary, not client-side mock state. The honest gaps: an animal with no
## party-form slot (the stock Ox/Yak/Reindeer, or a custom entry whose
## `species_key` and `substitutes_for` chain reach none of the four species --
## `tl_get`'s `species_slot` is `""`) and every vehicle definition are real,
## validated, inspectable data with **no live effect on a computed journey
## yet** (`travel_library.rs`'s own module doc). Vessels are live. Said
## plainly in the inspector rather than implied away. *(Corrected 2026-09-24:
## this keyed on `species_key` alone and called vessels inert.)*
##
## Edits are staged locally (`_draft`) and committed with the footer's own
## "save definition" button, matching `2b`'s own footer row exactly
## (save / duplicate / revert, "changes apply at next plan"). Stock entries
## are read-only everywhere in this file -- every field control for one is
## simply not built; "duplicate" is the only path to an editable copy,
## per §3.

## Library kinds in tab order: `key` is the engine definition kind, `label` the tab caption;
## `_build_tab_strip` and `_refresh_tab_labels` iterate it.
const KINDS: Array[Dictionary] = [
	{"key": "animal", "label": "Animals & mounts"},
	{"key": "vehicle", "label": "Vehicles"},
	{"key": "vessel", "label": "Vessels"},
	{"key": "preset", "label": "Party set-ups"},
]

# ---------------------------------------------------------------------------
# Field specs -- TRAVEL_LIBRARY_SPEC.md §3's own groupings, data-driven so
# the inspector builder below is one generic walker rather than four
# hand-written forms that could drift from each other.
# ---------------------------------------------------------------------------
#
# Each field: {key, label, type, unit?, min?, max?, step?, options?}.
# type is one of: "text" (LineEdit), "number" (SpinBox), "toggle" (CheckBox),
# "choice" (OptionButton over `options`, an Array of [wire_value, display]
# pairs), "affinity" (a multiplier SpinBox + a Blocked CheckBox, used only
# by the vehicle off_road/ford pair -- the ten terrain rows have their own
# dedicated builder since they share one slug table and one header).

## Field groups for an animal entry, in the data-driven spec form described in the comment above
## (key, label, type and options per field); looked up through `GROUPS_BY_KIND`.
const ANIMAL_GROUPS: Array[Dictionary] = [
	{"title": "Classification", "fields": [
		{"key": "name", "label": "Name", "type": "text"},
		{"key": "roles", "label": "Role", "type": "roles"},
		{"key": "substitutes_for", "label": "Substitutes for", "type": "text"},
		{"key": "size_class", "label": "Size class", "type": "text"},
		{"key": "availability_kind", "label": "Availability", "type": "choice",
			"options": [["", "(unset)"], ["global", "Global"], ["regional", "Regional"]]},
		{"key": "availability_region", "label": "Region", "type": "text"},
	]},
	{"title": "Capacity & speed", "fields": [
		{"key": "load_capacity_kg", "label": "Load capacity", "type": "number", "unit": "kg", "min": 0, "max": 2000, "step": 1},
		{"key": "draft_pull_kg", "label": "Draft pull", "type": "number", "unit": "kg towed", "min": 0, "max": 3000, "step": 1},
		{"key": "base_speed_kmh", "label": "Base speed", "type": "number", "unit": "km/h", "min": 0, "max": 30, "step": 0.1},
		{"key": "sustainable_hours_day", "label": "Sustainable hours", "type": "number", "unit": "h/day", "min": 0, "max": 24, "step": 0.5},
		{"key": "forced_pace_cap", "label": "Forced-pace cap", "type": "number", "unit": "× base", "min": 1, "max": 3, "step": 0.05},
	]},
	{"title": "Sustenance", "fields": [
		{"key": "fodder_need_kg_day", "label": "Fodder need", "type": "number", "unit": "kg/day", "min": 0, "max": 50, "step": 0.5},
		{"key": "water_need_l_day", "label": "Water need", "type": "number", "unit": "L/day", "min": 0, "max": 100, "step": 1},
		{"key": "grazing_tolerance", "label": "Grazing tolerance", "type": "choice",
			"options": [["", "(unset)"], ["unrestricted", "Unrestricted"], ["grassland_only", "Full — grasslands only"], ["none", "None"]]},
		{"key": "waterless_limit_days", "label": "Waterless limit", "type": "number", "unit": "days", "min": 0, "max": 30, "step": 0.5},
	]},
	{"title": "Requirements & prohibitions", "fields": [
		{"key": "yokeable_to_wheeled", "label": "Yokeable to wheeled vehicles", "type": "toggle"},
		{"key": "requires_road_to_tow", "label": "Requires road/track to tow", "type": "toggle"},
		{"key": "blocked_by_seasonal_closures", "label": "Blocked by seasonal closures", "type": "toggle"},
		{"key": "carryable_aboard_vessel", "label": "Carryable aboard a vessel", "type": "toggle"},
		{"key": "usable_as_mount", "label": "Usable as a mount", "type": "toggle"},
		{"key": "handlers_required_per_n_head", "label": "Handlers per N head", "type": "number", "unit": "head", "min": 0, "max": 20, "step": 1},
	]},
	{"title": "Cost", "fields": [
		{"key": "upkeep_sp_day_head", "label": "Upkeep", "type": "number", "unit": "sp/day/head", "min": 0, "max": 50, "step": 0.1},
	]},
]

## Vehicle inspector field groups (`TRAVEL_LIBRARY_SPEC.md` 3), walked by `_build_field()`. Numeric
## `min`/`max`/`step` are this window's own entry limits -- labelled judgements chosen to bracket
## the stock values, not engine constants; the engine's `tl_edit` is the validator and may refuse a
## value inside them. Field keys are the `tl_get` keys, so renaming one here silently stops that
## field loading.
const VEHICLE_GROUPS: Array[Dictionary] = [
	{"title": "Classification", "fields": [
		{"key": "name", "label": "Name", "type": "text"},
		{"key": "class", "label": "Class", "type": "choice",
			"options": [["", "(unset)"], ["wheeled", "Wheeled"], ["dragged", "Dragged"]]},
	]},
	{"title": "Capacity & draft", "fields": [
		{"key": "load_kg", "label": "Load", "type": "number", "unit": "kg", "min": 0, "max": 5000, "step": 10},
		{"key": "draft_count", "label": "Draft head required", "type": "number", "unit": "head", "min": 0, "max": 12, "step": 1},
		{"key": "draft_role", "label": "Draft role", "type": "text"},
		{"key": "speed_mult", "label": "Speed", "type": "number", "unit": "× pace", "min": 0, "max": 2, "step": 0.05},
	]},
	{"title": "Road & terrain", "fields": [
		{"key": "road_requirement", "label": "Road requirement", "type": "choice",
			"options": [["", "(unset)"], ["none", "None"], ["track", "Track"], ["road", "Road"]]},
		{"key": "off_road", "label": "Off-road", "type": "affinity"},
		{"key": "ford", "label": "Ford", "type": "affinity"},
	]},
	{"title": "Other", "fields": [
		{"key": "carryable_aboard_vessel", "label": "Carryable aboard a vessel", "type": "toggle"},
	]},
]

## Vessel inspector field groups (`TRAVEL_LIBRARY_SPEC.md` 3), walked by `_build_field()`. `modes`
## is a comma-joined `river`/`sea` list. Numeric `min`/`max`/`step` are this window's own entry
## limits -- labelled judgements chosen to bracket the stock values, not engine constants; the
## engine's `tl_edit` is the validator and may refuse a value inside them. Field keys are the
## `tl_get` keys, so renaming one here silently stops that field loading.
const VESSEL_GROUPS: Array[Dictionary] = [
	{"title": "Classification", "fields": [
		{"key": "name", "label": "Name", "type": "text"},
		{"key": "modes", "label": "Mode", "type": "modes"},
	]},
	{"title": "Capacity & crew", "fields": [
		{"key": "hold_kg", "label": "Hold", "type": "number", "unit": "kg", "min": 0, "max": 400000, "step": 100},
		{"key": "crew_required", "label": "Crew required", "type": "number", "unit": "", "min": 0, "max": 300, "step": 1},
		{"key": "base_speed_kmh", "label": "Base speed", "type": "number", "unit": "km/h", "min": 0, "max": 30, "step": 0.5},
	]},
	{"title": "Water & sailing", "fields": [
		{"key": "water_rating", "label": "Water rating", "type": "choice",
			"options": [["", "(unset)"], ["sheltered", "Sheltered"], ["coastal", "Coastal"], ["open", "Open"]]},
		{"key": "sailing_window", "label": "Sailing window", "type": "choice",
			"options": [["", "(unset)"], ["daylight", "Daylight"], ["continuous", "Continuous"]]},
		{"key": "portage_capable", "label": "Portage-capable", "type": "toggle"},
	]},
]

## Party set-up inspector field groups (`TRAVEL_LIBRARY_SPEC.md` 3), walked by `_build_field()`.
## Numeric `min`/`max`/`step` are this window's own entry limits -- labelled judgements chosen to
## bracket the stock values, not engine constants; the engine's `tl_edit` is the validator and may
## refuse a value inside them. Field keys are the `tl_get` keys, so renaming one here silently
## stops that field loading.
const PRESET_GROUPS: Array[Dictionary] = [
	{"title": "Transport & pace", "fields": [
		{"key": "name", "label": "Name", "type": "text"},
		{"key": "transport", "label": "Transport", "type": "text"},
		{"key": "mount_animal", "label": "Mount/draft animal", "type": "text"},
		{"key": "vessel", "label": "Vessel", "type": "text"},
		{"key": "hours", "label": "Hours", "type": "number", "unit": "h/day", "min": 0, "max": 24, "step": 0.5},
		{"key": "pace", "label": "Pace", "type": "text"},
		{"key": "season", "label": "Season", "type": "text"},
	]},
	{"title": "Supply", "fields": [
		{"key": "supply_days", "label": "Supplies carried", "type": "number", "unit": "days", "min": 0, "max": 90, "step": 1},
		{"key": "carry_food", "label": "Carry food", "type": "toggle"},
		{"key": "grazing", "label": "Grazing", "type": "text"},
		{"key": "foraging", "label": "Foraging", "type": "text"},
	]},
	{"title": "Party composition", "fields": [
		{"key": "group_size", "label": "Group size", "type": "number", "unit": "people", "min": 0, "max": 500, "step": 1},
		{"key": "cargo_kg", "label": "Cargo", "type": "number", "unit": "kg", "min": 0, "max": 20000, "step": 10},
		{"key": "donkey", "label": "Donkeys", "type": "number", "unit": "", "min": 0, "max": 100, "step": 1},
		{"key": "mule", "label": "Mules", "type": "number", "unit": "", "min": 0, "max": 100, "step": 1},
		{"key": "camel", "label": "Camels", "type": "number", "unit": "", "min": 0, "max": 100, "step": 1},
		{"key": "horse", "label": "Horses", "type": "number", "unit": "", "min": 0, "max": 100, "step": 1},
		{"key": "carts", "label": "Carts", "type": "number", "unit": "", "min": 0, "max": 50, "step": 1},
		{"key": "wagons", "label": "Wagons", "type": "number", "unit": "", "min": 0, "max": 50, "step": 1},
		{"key": "sleds", "label": "Sleds", "type": "number", "unit": "", "min": 0, "max": 50, "step": 1},
		{"key": "travois", "label": "Travois", "type": "number", "unit": "", "min": 0, "max": 50, "step": 1},
	]},
]

## Definition kind (`KINDS` key) to its field-group table; `_refresh_inspector()` looks the current
## tab up here, so a new kind needs a row here as well as in `KINDS`.
const GROUPS_BY_KIND := {
	"animal": ANIMAL_GROUPS, "vehicle": VEHICLE_GROUPS, "vessel": VESSEL_GROUPS, "preset": PRESET_GROUPS,
}

## `travel_library.rs::TL_TERRAIN_KEYS` order, paired with the wire slug
## `travel_bridge.rs::terrain_slug` uses (`"terrain.<slug>"` dictionary keys).
const TERRAIN_ROWS: Array[Array] = [
	["plains", "Plains"], ["steppe", "Steppe"], ["forest", "Forest"], ["hills", "Hills"],
	["mountain", "Mountain"], ["marsh", "Marsh"], ["desert", "Desert"],
	["high_pass", "High Pass"], ["snowfield", "Snowfield"], ["river_ford", "River Ford"],
]

## The shell (`DccApp`) given to `setup`; used for `phone_fit` and other host calls.
var _host: DccApp
## The `EngineBridge` given to `setup`; the `tl_*` definition calls go through it.
var _bridge: EngineBridge

## Key of the active tab (one of `KINDS`), default "animal"; the entry's engine lookups use it with
## `_current_id`.
var _current_kind := "animal"
## Id of the selected entry within `_current_kind`, "" for none; cleared when the tab is reset.
var _current_id := ""
## Text typed in the rail's filter box; `_refresh_rail` lowercases and applies it.
var _filter_text := ""
## The rail's filter box, held so a class swap can put the typed text back (`represent_restore()`).
var _filter_edit: LineEdit
var _draft: Dictionary = {}       ## staged, uncommitted field edits
var _entry: Dictionary = {}       ## last tl_get(_current_kind, _current_id) result

var _tab_buttons: Dictionary = {} ## kind -> Button
## The rail's entry-list `VBoxContainer`, created in `_build_rail` and refilled by `_refresh_rail`.
var _rail_body: VBoxContainer
## The rail's "ENTRIES" header label, created in `_build_rail`.
var _rail_header: Label
## The inspector's `VBoxContainer` (4 px separation), created in `_build_inspector`; the field
## groups are built into it.
var _inspector_body: VBoxContainer
## The window's status line (`text_ghost`, micro size), created in `_build` and set by import and
## duplicate handlers.
var _status_label: Label
var _rail_wrap: Control        ## PH-12: held so the phone pane switch can hide it
## The inspector pane's root control, held so the phone pane switch can hide it
## (`_show_phone_entry`).
var _inspector_wrap: Control
## The in-content phone header label from `DccWidgets.phone_head` in `_build`; assigned and not
## read elsewhere.
var _phone_title: Label
var _head_row: HBoxContainer    ## PH-12: the bar Reset moves into on a phone

## Phone (§13) -- PH-12. Measured before the fix (parallel device sweep,
## 2026-08-25, 1440x3168): **17 of 29 tappable controls under the 44 dp floor**
## -- every animal/vehicle rail row at 26 physical px, the category tabs at 29
## -- inside a 1180x780 desktop card drawn at native resolution.
##
## Two things beyond the shared three calls. The rail (286 px) beside the
## inspector does not fit 393 dp, so they become two panes behind the tab strip
## the window already has: picking an entry moves to it, and a Back chip in the
## inspector's own header returns. And the tab strip is the category buttons (four today, `KINDS`)
## plus a Reset action in one row -- ~700 dp of minimum when measured, with six
## tabs; there are four now -- so on a phone it
## wraps.
var _phone := false
## Phone only: true while the inspector pane (rather than the rail) is shown; set by
## `_show_phone_entry`, which is its only user.
var _phone_showing_entry := false
## Phone only: the Back chip in the inspector header; `_show_phone_entry` shows it when the
## inspector is up.
var _phone_back_btn: Button

## Configure the dialog (title, size, phone fit), keep the host and bridge, and build the UI. Call
## once before `open()`. The OK button is hidden: nothing in this window is confirmed by dismissing
## it; edits commit only through the footer's save button.
func setup(host: DccApp, bridge: EngineBridge) -> void:
	_host = host
	_bridge = bridge
	title = "⧉ TRAVEL LIBRARY"
	get_ok_button().hide()
	size = Vector2i(1180, 780)
	min_size = Vector2i(940, 620)
	_phone = DccWidgets.phone_window(self, host)
	_build()
	if _phone:
		_host.phone_fit(self, 1.0)

## `kind`, if given, selects that tab; empty keeps whatever tab was last
## active (Animals & mounts the first time).
func open(kind: String = "") -> void:
	if not DccWidgets.phone_present(self, _host):
		popup_centered()
	if kind != "" and GROUPS_BY_KIND.has(kind):
		_select_kind(kind)
	else:
		_refresh_rail()
		_refresh_inspector()
	_show_phone_entry(false)
	_fit_outer.call_deferred()

## PH-12's two-pane switch. The rail is the list, the inspector is the entry;
## on a phone exactly one is visible, and the tab strip above them stays put,
## so switching category from inside an entry lands back on the list -- which
## is what `_select_kind()` already does to the selection anyway.
func _show_phone_entry(on: bool) -> void:
	if not _phone:
		return
	_phone_showing_entry = on
	_rail_wrap.visible = not on
	_inspector_wrap.visible = on
	if _phone_back_btn != null:
		_phone_back_btn.visible = on

## PH-12: the rail rows and the whole inspector are rebuilt on every refresh, so
## the one-shot fit in `setup()` never sees them. Idempotent by meta-flag.
##
## **Deferred**, and that is the whole point of the indirection: the callers are
## rebuild functions with early returns in the middle of them, so a direct call
## at the top would fit the nodes that are about to be freed and a call at the
## bottom would be skipped on exactly the paths that return early. One deferred
## pass runs after the rebuild has finished, whichever way it finished.
func _phone_refit() -> void:
	if _phone and _host != null:
		_do_phone_refit.call_deferred()

## The deferred half of `_phone_refit()`: re-apply the phone fit to the freshly rebuilt nodes.
## Guards on `is_instance_valid` because it runs a frame late and the window may have been freed.
func _do_phone_refit() -> void:
	if _phone and _host != null and is_instance_valid(self):
		_host.phone_fit(self, 1.0)

# ---------------------------------------------------------------------------
# Layout
# ---------------------------------------------------------------------------

## Build the fixed frame once: head row (Back/Close, title captions), tab strip, status line, then
## the entries rail beside the inspector (stacked on a phone), and fill both. Must never be re-run
## -- it appends to `self`.
## The column that fills the window (`_build`), kept so `open()` can re-fit it.
var _outer: Control

## F38 (owner findings 2026-11-21: "buttons ... fall behind window edges"). A bare Control child of a Window is only as
## big as its anchors and offsets say, and Godot GROWS an offset to meet a minimum size and never gives it back: while the
## entry list was being filled the column's minimum was 815 tall, so its offset_bottom stayed at +167 after the content
## shrank and after the embedder clamped the window to 648 at a 900 px viewport, leaving the footer (the read-only
## footnote) 15 px below the window edge. Re-asserting full-rect anchors resets the offsets to the window's own size.
func _fit_outer() -> void:
	if _outer != null:
		_outer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)


## Builds the window's content once: the header (title, the menu path and the "definitions only" note), the status line
## and the library's body. Called from setup; a second call would duplicate the content.
func _build() -> void:
	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	add_child(outer)
	_outer = outer
	_fit_outer()

	var head_row := HBoxContainer.new()
	_head_row = head_row
	head_row.add_theme_constant_override("separation", 12)
	var head_pad := MarginContainer.new()
	head_pad.add_theme_constant_override("margin_left", 12)
	head_pad.add_theme_constant_override("margin_top", 6)
	head_pad.add_theme_constant_override("margin_right", 12)
	head_pad.add_theme_constant_override("margin_bottom", 6)
	head_pad.add_child(head_row)
	outer.add_child(head_pad)
	## PH-12: the title, the menu path and the "definitions only" caption are
	## three captions in one row that already has to hold a Close button. On a
	## phone `phone_head()` carries the first and third below, so the bar keeps
	## the two controls -- Back (into the entry list) and Close.
	if _phone:
		_phone_back_btn = Button.new()
		_phone_back_btn.text = "‹ Entries"
		_phone_back_btn.focus_mode = Control.FOCUS_NONE
		_phone_back_btn.visible = false
		_phone_back_btn.pressed.connect(func(): _show_phone_entry(false))
		head_row.add_child(_phone_back_btn)
		head_row.add_child(DccTheme.spacer())
	else:
		head_row.add_child(DccTheme.mono_label("⧉ TRAVEL LIBRARY", "accent", DccTheme.FS_HEADER, 2, true))
		head_row.add_child(DccTheme.label("Story ▸ Travel library", "text_ghost", DccTheme.FS_TINY))
		head_row.add_child(DccTheme.spacer())
		head_row.add_child(DccTheme.label("definitions only · read by the planner at plan time", "text_ghost", DccTheme.FS_TINY))
	var close_btn := Button.new()
	close_btn.text = "Close"
	close_btn.focus_mode = Control.FOCUS_NONE
	close_btn.pressed.connect(func(): hide())
	head_row.add_child(close_btn)
	outer.add_child(DccTheme.rule())

	outer.add_child(_build_tab_strip())
	outer.add_child(DccTheme.rule())

	_status_label = DccTheme.label("", "text_ghost", DccTheme.FS_MICRO)
	var status_pad := MarginContainer.new()
	status_pad.add_theme_constant_override("margin_left", 12)
	status_pad.add_theme_constant_override("margin_top", 2)
	status_pad.add_theme_constant_override("margin_bottom", 2)
	status_pad.add_child(_status_label)
	outer.add_child(status_pad)

	var main: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	main.add_theme_constant_override("separation", 0)
	main.size_flags_vertical = Control.SIZE_EXPAND_FILL
	outer.add_child(main)
	_rail_wrap = _build_rail()
	main.add_child(_rail_wrap)
	if not _phone:
		main.add_child(DccTheme.rule(true))
	_inspector_wrap = _build_inspector()
	main.add_child(_inspector_wrap)

	if _phone:
		_phone_title = DccWidgets.phone_head(outer, "Travel library",
			"definitions read by the planner at plan time")

	_refresh_rail()
	_refresh_inspector()

## Build the category tab strip (one button per `KINDS` entry, wrapping on a phone) with the `Reset
## tab to stock...` action, which on a phone moves up to the head row so a destructive control
## never sits between two tabs. Reset is unconfirmed by design here; its tooltip says it cannot be
## undone.
func _build_tab_strip() -> Control:
	## PH-12: the category tabs plus `Reset tab to stock…` were ~700 dp of
	## minimum width, and a `BoxContainer` handed more minimum than it has
	## overlaps rather than clipping. An `HFlowContainer` wraps instead, and the
	## number of rows follows the labels rather than a count fixed here.
	var row: Container
	if _phone:
		var flow := HFlowContainer.new()
		flow.add_theme_constant_override("h_separation", 4)
		flow.add_theme_constant_override("v_separation", 4)
		row = flow
	else:
		var box := HBoxContainer.new()
		box.add_theme_constant_override("separation", 0)
		row = box
	for k in KINDS:
		var kind_info: Dictionary = k
		var btn := Button.new()
		btn.flat = true
		btn.focus_mode = Control.FOCUS_NONE
		btn.custom_minimum_size = Vector2(0, 27)
		btn.add_theme_font_override("font", DccTheme.mono(1))
		btn.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
		btn.pressed.connect(_select_kind.bind(String(kind_info["key"])))
		_tab_buttons[String(kind_info["key"])] = btn
		row.add_child(btn)
	if not _phone:
		row.add_child(DccTheme.spacer())   ## no far end in a wrapping row
	var reset_btn := Button.new()
	reset_btn.text = "Reset tab to stock…"
	reset_btn.focus_mode = Control.FOCUS_NONE
	reset_btn.tooltip_text = "Discards every custom entry of the current tab, restoring the stock-only bootstrap. Cannot be undone."
	reset_btn.pressed.connect(func():
		_bridge.tl_reset_to_stock(_current_kind)
		_current_id = ""
		_draft.clear()
		_refresh_rail()
		_refresh_inspector())
	## PH-12: `Reset tab to stock…` is a destructive action, and in a WRAPPING
	## tab strip it lands mid-flow between two category chips -- it reads as a
	## sixth tab and sits a thumb-width from the fifth. On a phone it goes up to
	## the head row instead, beside Close, where the window's other two
	## non-category controls already are.
	if _phone:
		_head_row.add_child(reset_btn)
	else:
		row.add_child(reset_btn)
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_right", 10)
	pad.add_child(row)
	return pad

## Switch to tab `kind`: drop the selection and any staged draft, then repaint tabs, rail and
## inspector. Discarding the draft silently is deliberate (same as `_select_entry`).
func _select_kind(kind: String) -> void:
	_current_kind = kind
	_current_id = ""
	_draft.clear()
	_refresh_tab_labels()
	_refresh_rail()
	_refresh_inspector()

## Rewrite every tab's label with its live entry count from `tl_counts()` and restyle the active
## one. Un-flattens the button, because a flat `Button` draws none of the style overrides set here.
func _refresh_tab_labels() -> void:
	var counts: Dictionary = _bridge.tl_counts()
	for k in KINDS:
		var kind_info: Dictionary = k
		var key := String(kind_info["key"])
		var btn: Button = _tab_buttons[key]
		var c: Dictionary = counts.get(key, {})
		btn.text = " %s · %d " % [String(kind_info["label"]).to_upper(), int(c.get("total", 0))]
		var active := key == _current_kind
		btn.add_theme_color_override("font_color", DccTheme.c("accent") if active else DccTheme.c("text_dim"))
		## `btn` is built `flat = true` in `_build_tab_strip()` (never released
		## there, since this function -- not the one-time build -- is what
		## actually knows which tab is active) and a flat `Button` draws no
		## stylebox at all, so every line below was dead: not just the active
		## tab's wash, the *inactive* tab's `line_soft` hover too.
		btn.flat = false
		btn.add_theme_stylebox_override("normal", DccTheme.active_row(true) if active else DccTheme.empty())
		btn.add_theme_stylebox_override("hover", DccTheme.active_row(true) if active else DccTheme.flat(DccTheme.c("line_soft")))

## Build the entries rail: header with new/duplicate/import-CSV/delete buttons, the filter box, a
## scrolling body that `_refresh_rail()` fills, and the read-only footnote. 286 px wide on desktop
## (a fixed design width), full pane on a phone.
func _build_rail() -> Control:
	var wrap := PanelContainer.new()
	## PH-12: 286 px is 73% of a phone's 393 dp; stacked, it is the whole pane.
	if _phone:
		wrap.size_flags_vertical = Control.SIZE_EXPAND_FILL
	else:
		wrap.custom_minimum_size.x = 286
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("panel_alt", {"right": 1}))
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	wrap.add_child(col)

	_rail_header = DccTheme.mono_label("ENTRIES", "text_dim", DccTheme.FS_HEADER, 2, true)
	var head_row := HBoxContainer.new()
	head_row.add_theme_constant_override("separation", 4)
	var head_pad := MarginContainer.new()
	for m in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		head_pad.add_theme_constant_override(m, 6)
	head_pad.add_child(head_row)
	head_row.add_child(_rail_header)
	head_row.add_child(DccTheme.spacer())
	var add_btn := Button.new()
	add_btn.text = "+"
	add_btn.tooltip_text = "New blank definition…"
	add_btn.flat = true
	add_btn.focus_mode = Control.FOCUS_NONE
	add_btn.pressed.connect(_on_add_blank)
	head_row.add_child(add_btn)
	var dup_btn := Button.new()
	dup_btn.text = "⧉"
	dup_btn.tooltip_text = "Duplicate the selected entry (the only way to edit a stock one)"
	dup_btn.flat = true
	dup_btn.focus_mode = Control.FOCUS_NONE
	dup_btn.pressed.connect(_on_duplicate)
	head_row.add_child(dup_btn)
	var csv_btn := Button.new()
	csv_btn.text = "⇪"
	csv_btn.tooltip_text = "Import definitions .csv… -- into the tab on screen. Row 1 names the columns with this tab's own field names; each other row becomes a new custom entry."
	csv_btn.flat = true
	csv_btn.focus_mode = Control.FOCUS_NONE
	csv_btn.pressed.connect(_on_import_csv)
	head_row.add_child(csv_btn)
	var del_btn := Button.new()
	del_btn.text = "✕"
	del_btn.tooltip_text = "Delete the selected custom entry"
	del_btn.flat = true
	del_btn.focus_mode = Control.FOCUS_NONE
	del_btn.pressed.connect(_on_delete)
	head_row.add_child(del_btn)
	col.add_child(head_pad)
	col.add_child(DccTheme.rule())

	var filter := LineEdit.new()
	_filter_edit = filter
	filter.placeholder_text = "filter…"
	var filter_pad := MarginContainer.new()
	for m in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		filter_pad.add_theme_constant_override(m, 6)
	filter_pad.add_child(filter)
	filter.text_changed.connect(func(t: String): _filter_text = t; _refresh_rail())
	col.add_child(filter_pad)
	col.add_child(DccTheme.rule())

	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(scroll)
	_rail_body = VBoxContainer.new()
	_rail_body.add_theme_constant_override("separation", 0)
	_rail_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(_rail_body)

	col.add_child(DccTheme.rule())
	var foot := DccTheme.label("stock entries are read-only — duplicate to edit", "text_ghost", DccTheme.FS_MICRO)
	foot.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var foot_pad := MarginContainer.new()
	for m in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		foot_pad.add_theme_constant_override(m, 8)
	foot_pad.add_child(foot)
	col.add_child(foot_pad)

	return wrap

## Build the empty inspector container (a horizontally non-scrolling scroll pane around
## `_inspector_body`); `_refresh_inspector()` fills it. Horizontal scroll is disabled so the pane's
## minimum width does not leak into the window.
func _build_inspector() -> Control:
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var pad := MarginContainer.new()
	for m in ["margin_left", "margin_top", "margin_right", "margin_bottom"]:
		pad.add_theme_constant_override(m, 14)
	scroll.add_child(pad)
	_inspector_body = VBoxContainer.new()
	_inspector_body.add_theme_constant_override("separation", 4)
	_inspector_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(_inspector_body)
	return scroll

# ---------------------------------------------------------------------------
# Rail
# ---------------------------------------------------------------------------

## Rebuilds the left rail from `_bridge.tl_list(_current_kind)`, filtered by the search text and
## split into CUSTOM and STOCK groups with counts. Frees every old row first; re-fits the phone layout
## and refreshes the tab labels.
func _refresh_rail() -> void:
	_phone_refit()   ## PH-12: every rail row below is a fresh node.
	_refresh_tab_labels()
	for c in _rail_body.get_children():
		_rail_body.remove_child(c)
		c.queue_free()

	var entries: Array = _bridge.tl_list(_current_kind)
	var q := _filter_text.to_lower()
	var custom: Array = []
	var stock: Array = []
	for e in entries:
		var row: Dictionary = e
		if q != "" and String(row.get("name", "")).to_lower().find(q) < 0:
			continue
		if String(row.get("origin", "")) == "custom":
			custom.append(row)
		else:
			stock.append(row)

	_rail_body.add_child(DccTheme.mono_label("CUSTOM · %d" % custom.size(), "text_faint", DccTheme.FS_MICRO, 2))
	for row in custom:
		_rail_body.add_child(_build_rail_row(row))
	_rail_body.add_child(DccTheme.rule())
	_rail_body.add_child(DccTheme.mono_label("STOCK · %d" % stock.size(), "text_faint", DccTheme.FS_MICRO, 2))
	for row in stock:
		_rail_body.add_child(_build_rail_row(row))

## One rail row for an entry dict from `tl_list`: name, validation mark (warning for incomplete,
## double for conflicting), subtitle and an in-use note, coloured by state, with the selected row
## filled. Pressing it selects the entry.
func _build_rail_row(row: Dictionary) -> Control:
	var id := String(row.get("id", ""))
	var selected := id == _current_id
	var btn := Button.new()
	## Set below, once `selected` is known: a flat `Button` draws none of its
	## styleboxes, so the `accent_wash` fill this row gets when selected (at
	## the bottom of this function) had never once drawn while this stayed
	## unconditionally `true` -- the same `layers_popover.gd` mechanism.
	btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
	btn.focus_mode = Control.FOCUS_NONE
	btn.custom_minimum_size.y = 24
	var state := String(row.get("validation_state", "ok"))
	var mark := ""
	if state == "incomplete":
		mark = "  ⚠"
	elif state == "conflicting":
		mark = "  ⚠⚠"
	var usage_note := ""
	if int(row.get("usage_presets", 0)) > 0:
		usage_note = " · in use"
	btn.text = "%s%s   %s%s" % [String(row.get("name", "")), mark, String(row.get("subtitle", "")), usage_note]
	var color := "text"
	if selected:
		color = "accent"
	elif state == "incomplete":
		color = "warn"
	elif state == "conflicting":
		color = "block"
	elif String(row.get("origin", "")) == "stock":
		color = "text_dim"
	btn.add_theme_color_override("font_color", DccTheme.c(color))
	btn.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	btn.flat = not selected
	if selected:
		btn.add_theme_stylebox_override("normal", DccTheme.flat(DccTheme.c("accent_wash")))
		btn.add_theme_stylebox_override("hover", DccTheme.flat(DccTheme.c("accent_wash")))
		btn.add_theme_stylebox_override("pressed", DccTheme.flat(DccTheme.c("accent_wash")))
	btn.pressed.connect(_select_entry.bind(id))
	return btn

# ---------------------------------------------------------------------------
# Selection / CRUD
# ---------------------------------------------------------------------------

## Selects entry `id`: discards an unsaved draft when switching to a different entry, then
## refreshes the rail and the inspector and, on phone, moves to the inspector pane.
func _select_entry(id: String) -> void:
	if _draft.size() > 0 and id != _current_id:
		# Unsaved edits are discarded on switching entries -- the mockup's
		# own "revert" affordance is exactly this, just triggered implicitly
		# rather than requiring a confirm dialog for a project-state tool.
		_draft.clear()
	_current_id = id
	_refresh_rail()
	_refresh_inspector()
	## PH-12: on the desktop composition the inspector is the column beside the
	## list and a tap fills it in place; stacked, it is the pane behind, so the
	## same tap has to move there or it looks like nothing happened.
	_show_phone_entry(true)

## Rail `+`: ask the engine for a blank definition of the current kind and select it. Does nothing
## visible when the engine refuses.
func _on_add_blank() -> void:
	var kind_label := ""
	for k in KINDS:
		if String(k["key"]) == _current_kind:
			kind_label = String(k["label"])
	var result: Dictionary = _bridge.tl_add_blank(_current_kind, "New %s" % kind_label.trim_suffix("s"))
	if bool(result.get("ok", false)):
		_select_entry(String(result.get("id", "")))

## Rail import button: open a file dialog for a `.csv` and hand the path to `import_csv()`,
## reporting the outcome in the status line. The dialog frees itself on pick or cancel.
func _on_import_csv() -> void:
	var fd := FileDialog.new()
	fd.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	fd.access = FileDialog.ACCESS_FILESYSTEM
	fd.filters = PackedStringArray(["*.csv ; Comma-separated values"])
	fd.title = "Import definitions .csv"
	add_child(fd)
	fd.file_selected.connect(func(path: String) -> void:
		var r := import_csv(path)
		var refused: PackedStringArray = r["refused"]
		_status_label.text = "Imported %d definition%s%s" % [int(r["added"]),
			"" if int(r["added"]) == 1 else "s",
			("; " + "; ".join(refused)) if refused.size() > 0 else "."]
		_refresh_rail()
		fd.queue_free())
	fd.canceled.connect(fd.queue_free)
	fd.popup_centered_ratio(0.6)

## `TRAVEL_LIBRARY_SPEC.md` §2's "Import definitions .csv…" (2026-09-24). One
## file imports into the tab on screen. Row 1 names the columns with `tl_get`'s
## own field keys for that kind (unknown columns are refused by the engine and
## reported); every other non-blank row becomes a new custom entry --
## `tl_add_blank`, then `tl_edit` with the row. A value takes the type the
## stock entries carry for its key: a number, `true`/`false`, or a
## `;`-separated list. Whatever the engine refuses is reported by line and key,
## never dropped silently, and a row it refuses outright is removed again
## rather than left as an empty entry. Returns `{added, refused}`.
func import_csv(path: String) -> Dictionary:
	var out := {"added": 0, "refused": PackedStringArray()}
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		(out["refused"] as PackedStringArray).append("cannot open %s" % path)
		return out
	var header := f.get_csv_line()
	var sample := {}
	for e in _bridge.tl_list(_current_kind):
		if String((e as Dictionary).get("origin", "")) == "stock":
			sample = _bridge.tl_get(_current_kind, String((e as Dictionary).get("id", "")))
			break
	var line := 1
	while not f.eof_reached():
		var row := f.get_csv_line()
		line += 1
		if row.size() <= 1 and (row.is_empty() or row[0].strip_edges() == ""):
			continue
		var fields := {}
		for c in mini(header.size(), row.size()):
			var key := header[c].strip_edges()
			var raw := row[c].strip_edges()
			if key != "" and raw != "":
				fields[key] = _csv_value(raw, sample.get(key))
		var added: Dictionary = _bridge.tl_add_blank(_current_kind, String(fields.get("name", "Imported %d" % line)))
		if not bool(added.get("ok", false)):
			out["refused"].append("line %d: %s" % [line, String(added.get("error", "not added"))])
			continue
		var id := String(added.get("id", ""))
		var res: Dictionary = _bridge.tl_edit(_current_kind, id, fields)
		var rejected: PackedStringArray = res.get("rejected", PackedStringArray())
		if not bool(res.get("ok", false)):
			_bridge.tl_delete(_current_kind, id)
			out["refused"].append("line %d: %s" % [line, String(res.get("error", "refused"))])
			continue
		out["added"] = int(out["added"]) + 1
		if rejected.size() > 0:
			out["refused"].append("line %d: refused %s" % [line, ", ".join(rejected)])
	return out

## Coerce one CSV cell to the type the stock entry carries for that column (`like` is that stock
## value, or null): bool, int, float, or a `;`-separated list; with no sample it guesses int, then
## float, then keeps the string. A cell that does not parse as the sample's type stays a string for
## the engine to refuse -- never silently coerced.
func _csv_value(raw: String, like: Variant) -> Variant:
	match typeof(like):
		TYPE_BOOL:
			return raw.to_lower() in ["true", "1", "yes"]
		TYPE_INT:
			return int(raw) if raw.is_valid_int() else raw
		TYPE_FLOAT:
			return float(raw) if raw.is_valid_float() else raw
		TYPE_PACKED_STRING_ARRAY, TYPE_ARRAY:
			var parts := PackedStringArray()
			for s in raw.split(";"):
				if s.strip_edges() != "":
					parts.append(s.strip_edges())
			return parts
	if raw.is_valid_int():
		return int(raw)
	if raw.is_valid_float():
		return float(raw)
	return raw

## Duplicate the selected entry into an editable custom copy and select it -- the only route to
## edit a stock entry. Shows the engine's error in the status line on failure.
func _on_duplicate() -> void:
	if _current_id == "":
		return
	var result: Dictionary = _bridge.tl_duplicate(_current_kind, _current_id)
	if bool(result.get("ok", false)):
		_select_entry(String(result.get("id", "")))
	else:
		_status_label.text = String(result.get("error", "duplicate failed"))

## Delete the selected entry, custom ones only (a stock entry is a no-op), then clear selection and
## draft.
func _on_delete() -> void:
	if _current_id == "" or String(_entry.get("origin", "")) != "custom":
		return
	_bridge.tl_delete(_current_kind, _current_id)
	_current_id = ""
	_draft.clear()
	_refresh_rail()
	_refresh_inspector()

## Commit the staged `_draft` through `tl_edit`; clears it on success and shows the engine's error
## otherwise (the draft is kept so the user can fix it). Always repaints, so validation reflects
## the saved state.
func _on_save() -> void:
	if _current_id == "" or _draft.is_empty():
		return
	var result: Dictionary = _bridge.tl_edit(_current_kind, _current_id, _draft)
	if bool(result.get("ok", false)):
		_draft.clear()
	else:
		_status_label.text = String(result.get("error", "save failed"))
	_refresh_rail()
	_refresh_inspector()

## Throw away the staged `_draft` and repaint the inspector from the last saved entry.
func _on_revert() -> void:
	_draft.clear()
	_refresh_inspector()

# ---------------------------------------------------------------------------
# Inspector
# ---------------------------------------------------------------------------

## The value the inspector shows for `key`: the staged draft if present,
## otherwise the last-loaded entry's own value, otherwise `default`.
func _val(key: String, default):
	if _draft.has(key):
		return _draft[key]
	if _entry.has(key):
		return _entry[key]
	return default

## Rebuild the whole inspector for the selected entry: header and usage, the read-only or
## live-effect notes, every field group for the current kind, the animal terrain rows, validation
## banners and the footer. Reloads `_entry` from `tl_get`; a vanished entry clears the selection.
## Rebuilds from fresh nodes, so it also steals focus -- `_refresh_footer_state()` exists for
## edits.
func _refresh_inspector() -> void:
	_phone_refit()   ## PH-12: this rebuilds the whole pane from fresh nodes.
	for c in _inspector_body.get_children():
		_inspector_body.remove_child(c)
		c.queue_free()

	if _current_id == "":
		DccWidgets.note(_inspector_body, "Select an entry, or + New blank definition…")
		return

	_entry = _bridge.tl_get(_current_kind, _current_id)
	if not bool(_entry.get("ok", false)):
		DccWidgets.note(_inspector_body, "This entry no longer exists.")
		_current_id = ""
		return

	var editable := bool(_entry.get("editable", false))
	var origin := String(_entry.get("origin", "stock"))

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 10)
	_inspector_body.add_child(head)
	head.add_child(DccTheme.mono_label(String(_entry.get("name", "")).to_upper(), "accent", DccTheme.FS_HEADER, 2, true))
	head.add_child(DccTheme.label(origin if editable else "stock · read-only", "text_dim", DccTheme.FS_TINY))
	head.add_child(DccTheme.spacer())
	var usage_p := int(_entry.get("usage_presets", 0))
	var usage_j := _usage_journeys()
	if usage_p > 0 or usage_j > 0:
		head.add_child(DccTheme.label("in use by %d party set-up(s) · %d journey(s)" % [usage_p, usage_j], "text_ghost", DccTheme.FS_TINY))
	_inspector_body.add_child(DccTheme.rule())

	if not editable:
		DccWidgets.note(_inspector_body, "Stock entries are read-only. Duplicate this entry (⧉ above) to create an editable custom copy.")

	## Keyed on the ENGINE's `species_slot` (`tl_get` ->
	## `TravelLibrary::animal_species_slot`: its own `species_key`, else the
	## species its `substitutes_for` chain reaches), not on `species_key` alone.
	## Until 2026-09-24 an entry with an empty key but a substitute was told it
	## had no live effect while the planner offered it and it re-planned.
	if _current_kind == "animal" and String(_entry.get("species_slot", "")) == "":
		DccWidgets.note(_inspector_body,
			"No effect on journeys yet: this is not one of the four built-in party species (donkey, mule, camel, horse), and its Substitutes for field names none of them. Set Substitutes for to one of the four, or duplicate one of them, and it will affect computed journeys.")
	elif _current_kind == "animal" and String(_entry.get("species_key", "")) == "":
		DccWidgets.note(_inspector_body,
			"Live through its substitute: the Journey planner offers this entry in the %s slot, which its Substitutes for chain reaches, and it changes computed journeys." % String(_entry.get("species_slot", "")))
	## **Split 2026-09-01.** These two used to share one note saying neither had
	## a resolver hook. That is still true of vehicles and has not been true of
	## vessels since the vessel resolver landed: `lib.rs`'s `jp_compute` builds
	## `vessel_overrides()` -> `vessel_resolver_fn` -> `JpVesselResolver` and
	## hands it to `jp_plan_full`, so a custom hull's speed, hold, crew and water
	## rating drive the water legs for real. Telling the user otherwise here
	## while `journey_planner_view.gd`'s own Vessel field tells them the opposite
	## is the two halves of one feature disagreeing on screen.
	elif _current_kind == "vehicle":
		DccWidgets.note(_inspector_body,
			"No effect on journeys yet: vehicles are saved and checked, but the journey planner does not use them.")
	elif _current_kind == "vessel":
		DccWidgets.note(_inspector_body,
			"Live: this definition reaches the Journey planner. jp_compute resolves a vessel by NAME through vessel_overrides -> vessel_resolver_fn, so speed, hold, crew and water rating drive the water legs. An entry still missing one of those four numbers is declined by the resolver -- it falls back to the built-in table rather than sailing a hull with a zero hold, and the planner's Vessel field draws it disabled. One limit worth knowing: §3.3 has no per-water-type blacklist field, so a custom vessel is constrained by its mode and water rating only.")

	for group in GROUPS_BY_KIND.get(_current_kind, []):
		var g: Dictionary = group
		_inspector_body.add_child(DccTheme.header(String(g["title"]), ""))
		for f in g["fields"]:
			_build_field(_inspector_body, f, editable)

	if _current_kind == "animal":
		_inspector_body.add_child(DccTheme.header("Terrain constraints · multiplier, or blocked", ""))
		for row in TERRAIN_ROWS:
			_build_terrain_row(_inspector_body, String(row[0]), String(row[1]), editable)

	_build_validation_banners(_inspector_body)

	_inspector_body.add_child(DccTheme.rule())
	var footer := HBoxContainer.new()
	footer.add_theme_constant_override("separation", 8)
	_inspector_body.add_child(footer)
	var save_btn := DccWidgets.action(footer, "save definition", _on_save, true)
	save_btn.disabled = not editable or _draft.is_empty()
	var dup_btn := DccWidgets.action(footer, "duplicate", _on_duplicate)
	dup_btn.disabled = _current_id == ""
	var revert_btn := DccWidgets.action(footer, "revert", _on_revert)
	revert_btn.disabled = _draft.is_empty()
	footer.add_child(DccTheme.spacer())
	footer.add_child(DccTheme.label("changes apply at next plan", "text_ghost", DccTheme.FS_MICRO))

## Append the validation block: the unsaved-changes note (validation reflects the last save, not
## the draft), the incomplete or conflicting messages, or for a valid entry whether editing it
## re-plans anything. The live/not-live test here must stay in step with the notes in
## `_refresh_inspector()`.
func _build_validation_banners(parent: Control) -> void:
	var state := String(_entry.get("validation_state", "ok"))
	if state == "ok" and _draft.is_empty():
		return
	parent.add_child(DccTheme.rule())
	parent.add_child(DccTheme.header("Validation", ""))
	if not _draft.is_empty():
		_banner(parent, "water",
			"%d unsaved change(s) staged. Validation below reflects the last saved state -- press save definition to re-check." % _draft.size())
	if state == "incomplete":
		var missing: PackedStringArray = _entry.get("validation_missing", PackedStringArray())
		_banner(parent, "warn", "Incomplete -- unset: %s. The planner falls back to this entry's declared substitute and flags the stage." % ", ".join(missing))
	elif state == "conflicting":
		var conflicts: PackedStringArray = _entry.get("validation_conflicts", PackedStringArray())
		for c in conflicts:
			_banner(parent, "block", String(c))
	elif state == "ok":
		## Only a definition that reaches a computed journey re-plans anything.
		## A vehicle never does (no `vehicle_overrides()` resolver), and neither
		## does an animal with no party-form slot (`species_slot == ""`) -- the
		## inspector's own "No live effect yet" notes above say so, and this
		## banner used to contradict them (audit B15, corrected 2026-09-24).
		var live := _current_kind != "vehicle" \
			and not (_current_kind == "animal" and String(_entry.get("species_slot", "")) == "")
		if live:
			_banner(parent, "water", "Selectable in the party form. Changing capacity, fodder or a constraint re-plans %d saved set-up(s)/journey(s)." % (int(_entry.get("usage_presets", 0)) + _usage_journeys()))
		else:
			_banner(parent, "water", "Valid. Editing it changes no computed journey yet -- see the note at the top of this entry.")

## How many saved journeys reference this entry (`TRAVEL_LIBRARY_SPEC.md` §4).
##
## `tl_get`'s own `usage_journeys` is hard-wired to `0` by
## `travel_bridge.rs::animal_usage_in_journeys`, and that function's doc gives
## the reason: "no persistent, referenceable saved journey exists anywhere in
## this port". That stopped being true when the Journey planner's list became
## part of the project archive -- but it is still true of the *engine*, which
## owns no journey to count. So the count is taken here, from the list that
## does exist, rather than being invented on the Rust side.
##
## `journey_usage()` matches an animal by entry **id** (the party form stores
## `animal_entries` as species -> id) and a vessel by **name** (`JpPlan.vessel`
## is a name, and `vessel_overrides` keys on it). A vehicle is always 0, and
## honestly so: no vehicle reaches a computed journey at all. `maxi` keeps
## whatever the engine reports if it ever grows a real answer of its own.
func _usage_journeys() -> int:
	var n := int(_entry.get("usage_journeys", 0))
	if _host == null or _host.journey_planner_view == null:
		return n
	return maxi(n, _host.journey_planner_view.journey_usage(
		_current_kind, _current_id, String(_entry.get("name", ""))))

## One banner: a coloured left rule plus washed background, matching `2b`'s own
## amber/blue inline styling -- `warn` for incomplete, `water` for info, `block`
## for a conflict.
##
## **The hexes this comment used to quote are gone, not updated.** It read
## *"`warn` (`#e0a840`) and `water` (`#7d9dae`) ... and `block` (`#b55950`) ...
## are the exact same hex the mockup's own banners use"*, and the 2026-08-31
## token re-base falsified all three: `water` is now #6a9bc4, `block` #c96a5a,
## and `warn` -- unchanged on dark -- moved to #9a6a12 on light, where it had
## been drawing the dark amber against a #f4f2ee ground. Restating the new
## triple here would only re-arm the same trap, since this file reads the tokens
## and has no opinion of its own about their values. `dcc_theme.gd` holds them,
## with the prototype line each is sourced from.
##
## The .09 wash alpha below is this file's own and is not a token: it happens to
## equal `--wash`, which is a coincidence worth one sentence rather than a
## dependency.
func _banner(parent: Control, token: String, text: String) -> void:
	var box := PanelContainer.new()
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(DccTheme.c(token), 0.09)
	sb.border_width_left = 2
	sb.border_color = DccTheme.c(token)
	sb.content_margin_left = 8
	sb.content_margin_right = 8
	sb.content_margin_top = 4
	sb.content_margin_bottom = 4
	box.add_theme_stylebox_override("panel", sb)
	var l := DccTheme.label(text, token, DccTheme.FS_SMALL)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	box.add_child(l)
	parent.add_child(box)

## Build one inspector row from a field-spec dict (`key`, `label`, `type`, ...), dispatching on
## `type`: text, number, toggle, choice, roles, modes or affinity. Every control writes into
## `_draft[key]` and calls `_refresh_footer_state()`; nothing reaches the engine until save.
## Read-only entries get the controls disabled rather than omitted, so the layout matches the
## editable one.
func _build_field(parent: Control, f: Dictionary, editable: bool) -> void:
	var key := String(f["key"])
	var label := String(f["label"])
	var kind := String(f["type"])
	match kind:
		"text":
			var row := HBoxContainer.new()
			row.add_theme_constant_override("separation", 8)
			row.custom_minimum_size.y = 24
			var l := DccTheme.mono_label(label, "text_dim", DccTheme.FS_SMALL)
			l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
			row.add_child(l)
			var le := LineEdit.new()
			le.text = String(_val(key, ""))
			le.editable = editable
			le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			le.text_submitted.connect(func(t: String): _draft[key] = t; _refresh_footer_state())
			le.focus_exited.connect(func(): _draft[key] = le.text; _refresh_footer_state())
			row.add_child(le)
			parent.add_child(row)
		"number":
			var mn: float = f.get("min", 0.0)
			var mx: float = f.get("max", 1000.0)
			var st: float = f.get("step", 1.0)
			var unit := String(f.get("unit", ""))
			var full_label := "%s (%s)" % [label, unit] if unit != "" else label
			var sb := DccWidgets.number(parent, full_label, mn, mx, st, float(_val(key, mn)),
				func(v: float): _draft[key] = v; _refresh_footer_state())
			sb.editable = editable
		"toggle":
			var cb := DccWidgets.toggle(parent, label, bool(_val(key, false)),
				func(v: bool): _draft[key] = v; _refresh_footer_state())
			cb.disabled = not editable
		"choice":
			var options: Array = f["options"]
			var current := String(_val(key, ""))
			var sel := 0
			for i in options.size():
				if String(options[i][0]) == current:
					sel = i
			var labels: Array = []
			for o in options:
				labels.append(String(o[1]))
			var ob := DccWidgets.choice(parent, label, labels, sel,
				func(i: int): _draft[key] = String(options[i][0]); _refresh_footer_state())
			ob.disabled = not editable
		"roles":
			var row := HBoxContainer.new()
			row.add_theme_constant_override("separation", 8)
			row.custom_minimum_size.y = 24
			var l := DccTheme.mono_label(label, "text_dim", DccTheme.FS_SMALL)
			l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
			row.add_child(l)
			var current: Array = String(_val(key, "")).split(",", false)
			for role in ["pack", "mount", "draft"]:
				var cb := CheckBox.new()
				cb.text = role
				cb.button_pressed = current.has(role)
				cb.disabled = not editable
				cb.focus_mode = Control.FOCUS_NONE
				cb.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
				cb.toggled.connect(func(_v: bool):
					var picked: Array = []
					for c in row.get_children():
						if c is CheckBox and (c as CheckBox).button_pressed:
							picked.append((c as CheckBox).text)
					_draft[key] = ",".join(picked)
					_refresh_footer_state())
				row.add_child(cb)
			parent.add_child(row)
		"modes":
			var row := HBoxContainer.new()
			row.add_theme_constant_override("separation", 8)
			row.custom_minimum_size.y = 24
			var l := DccTheme.mono_label(label, "text_dim", DccTheme.FS_SMALL)
			l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
			row.add_child(l)
			var current: Array = String(_val(key, "")).split(",", false)
			for m in ["river", "sea"]:
				var cb := CheckBox.new()
				cb.text = m
				cb.button_pressed = current.has(m)
				cb.disabled = not editable
				cb.focus_mode = Control.FOCUS_NONE
				cb.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
				cb.toggled.connect(func(_v: bool):
					var picked: Array = []
					for c in row.get_children():
						if c is CheckBox and (c as CheckBox).button_pressed:
							picked.append((c as CheckBox).text)
					_draft[key] = ",".join(picked)
					_refresh_footer_state())
				row.add_child(cb)
			parent.add_child(row)
		"affinity":
			var row := HBoxContainer.new()
			row.add_theme_constant_override("separation", 8)
			row.custom_minimum_size.y = 24
			var l := DccTheme.mono_label(label, "text_dim", DccTheme.FS_SMALL)
			l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
			row.add_child(l)
			var raw = _val(key, 1.0)
			var blocked := typeof(raw) == TYPE_STRING and String(raw) == "blocked"
			var sb := SpinBox.new()
			sb.min_value = 0.0
			sb.max_value = 3.0
			sb.step = 0.05
			sb.value = 0.0 if blocked else float(raw)
			sb.editable = editable and not blocked
			sb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			row.add_child(sb)
			var blocked_cb := CheckBox.new()
			blocked_cb.text = "blocked"
			blocked_cb.button_pressed = blocked
			blocked_cb.disabled = not editable
			blocked_cb.focus_mode = Control.FOCUS_NONE
			row.add_child(blocked_cb)
			sb.value_changed.connect(func(v: float): _draft[key] = v; _refresh_footer_state())
			blocked_cb.toggled.connect(func(v: bool):
				sb.editable = editable and not v
				_draft[key] = "blocked" if v else sb.value
				_refresh_footer_state())
			parent.add_child(row)

## One animal terrain-constraint row (`terrain.<slug>`): a 0 to 3 multiplier spin box (a labelled
## judgement bound, with 0.05 steps) plus a `blocked` check box; blocked is stored as the string
## `blocked`, which is what the engine reads, not a number.
func _build_terrain_row(parent: Control, slug: String, label: String, editable: bool) -> void:
	var key := "terrain.%s" % slug
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 22
	var l := DccTheme.mono_label(label.to_lower(), "text_dim", DccTheme.FS_TINY)
	l.custom_minimum_size.x = 90
	row.add_child(l)
	var raw = _val(key, 1.0)
	var blocked := typeof(raw) == TYPE_STRING and String(raw) == "blocked"
	var sb := SpinBox.new()
	sb.min_value = 0.0
	sb.max_value = 3.0
	sb.step = 0.05
	sb.value = 0.0 if blocked else float(raw)
	sb.editable = editable and not blocked
	sb.custom_minimum_size.x = 90
	row.add_child(sb)
	var blocked_cb := CheckBox.new()
	blocked_cb.text = "blocked"
	blocked_cb.button_pressed = blocked
	blocked_cb.disabled = not editable
	blocked_cb.focus_mode = Control.FOCUS_NONE
	blocked_cb.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	row.add_child(blocked_cb)
	sb.value_changed.connect(func(v: float): _draft[key] = v; _refresh_footer_state())
	blocked_cb.toggled.connect(func(v: bool):
		sb.editable = editable and not v
		_draft[key] = "blocked" if v else sb.value
		_refresh_footer_state())
	parent.add_child(row)

## Enables/disables the save/revert footer buttons in place, without a full
## `_refresh_inspector()` rebuild that would steal keyboard focus from
## whatever control the user is mid-edit in.
func _refresh_footer_state() -> void:
	for c in _inspector_body.get_children():
		if c is HBoxContainer and c.get_child_count() >= 3:
			var maybe_save := c.get_child(0)
			if maybe_save is Button and String((maybe_save as Button).text) == "save definition":
				(maybe_save as Button).disabled = _draft.is_empty()
				var maybe_revert := c.get_child(2)
				if maybe_revert is Button:
					(maybe_revert as Button).disabled = _draft.is_empty()

## MS-1 S4.1 (`S4_INVENTORY.md` §5.3 and §8, Q-S4-2's default): staged field edits (`_draft`, which "nothing
## reaches the engine until save") are held input, so a class swap waits for Save or Revert.
## `DccShell.quiescent_blockers()` asks this only while the window is visible. A pure query.
func quiescent_blockers() -> Array[String]:
	if not _draft.is_empty():
		return ["a travel definition has unsaved edits"]
	return []


## MS-1 S4.5 (`window_represent.gd`, `S4_INVENTORY.md` section 18.7): what the user set, read BEFORE the swap unmounts anything.
## The tab, the selected entry, the rail's filter text, the phone's pane, the staged `_draft` and the inspector's scroll. A staged
## draft is held input and makes the swap WAIT (`quiescent_blockers()`, Q-S4-2), so a real swap never reaches here with one; it is
## carried anyway so a caller that bypasses the gate (a probe, a later change to Q-S4-2) cannot lose typed edits. A closed window
## carries `open: false` and the same fields (a later open shows the tab it was left on, as before). No node is held.
func represent_capture() -> Dictionary:
	## A field the user is typing in has staged nothing yet (`_draft` takes a value on Enter or when the field loses focus), so
	## the focused inspector field is released first: its `focus_exited` handler stages the text, and the draft below holds it.
	var f := gui_get_focus_owner()
	if f is LineEdit and _inspector_body.is_ancestor_of(f):
		f.release_focus()
	return {"open": visible, "kind": _current_kind, "id": _current_id, "filter": _filter_edit.text, "draft": _draft.duplicate(true),
		"entry": _phone_showing_entry if _phone else _current_id != "", "scroll": WindowRepresent.scroll_value(_inspector_body)}

## On the NEW window, after the mount. The tab, the entry, the filter box and the draft are put back as fields; an open window is
## then redrawn from them, presented, and given its phone pane and scroll.
func represent_restore(bag: Dictionary) -> void:
	## A closed window only gets its fields back: the nodes were built for the new class and a refresh here would change what a
	## window that was never opened looks like (`--leg roundtrip` compares a swapped composition with a cold boot's); `open()`
	## refreshes from these fields when the user next opens it.
	_current_kind = String(bag["kind"])
	_current_id = String(bag["id"])
	_filter_text = String(bag["filter"])
	_filter_edit.text = _filter_text
	_draft = (bag["draft"] as Dictionary).duplicate(true)
	if bool(bag["open"]):
		_refresh_tab_labels()
		_refresh_rail()
		_refresh_inspector()
		if not DccWidgets.phone_present(self, _host):
			popup_centered()
		_show_phone_entry(bool(bag["entry"]))
		await WindowRepresent.restore_scroll(_inspector_body, int(bag["scroll"]))
