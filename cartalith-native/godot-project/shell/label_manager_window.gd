extends AcceptDialog

## Records ▸ Label manager… -- Ruling JK (owner, 2026-12-07), `LABEL_MANAGER_SCOPE.md` LM-2: every label on the map in one
## window, grouped by type or by faction, with search, filters, multi-select and the verbs Locate / Edit / Hide-Show /
## Reset (generated rows) / Delete (hand-placed rows), each with a bulk form that is one undo step. The target is the
## mockup `design/label-manager-2026-12-07/label-manager.html`, desktop form: a filters column (208 px), the list, a footer
## with the status line and Undo. The mockup's Done is the dialog's own button, which reads "Close" in every shell window
## (`DccWidgets.phone_window`, hoisted to all forms).
##
## **LM-3 to LM-6** (built 2026-12-07): the Style column (`_build_style`: a scope, All labels or one category, with font,
## size, colour, halo, case, spacing and italic, and the category's placement: the ten-place grid for point labels, the
## line offset and "try other places along the line" for line labels, Lock for every category; two-line wrapping is drawn
## disabled, "later", LM-7). Every value is the engine's (`EngineBridge.label_style_state`) and every write one undo step
## (`label_style_set`, `label_place_set`, `label_lock_set`); the precedence lives in Rust (`label_bridge/style.rs`), never
## here. **The forms** (LM-4): the desktop shows filters, list and style side by side; the tablet and the phone show
## Labels and Style as two tabs (the mockup's `.tabs`), and on the phone a tapped row's verbs sit in one action line under
## the list at 44 dp (the per-row verbs run off a 393 dp screen). The list sorts by name or by the generator's weight
## (Q12) and is driven from the keyboard (`_unhandled_key_input`, D10).
##
## **What it holds.** Nothing of the world's: the rows are `WorldGen.label_manager_rows()` (columns, re-read after every
## change, undo and world load), and every verb is an engine call (`label_manager_hide` / `_reset` / `_delete`, the Label
## tool for Edit). The window keeps only its view: the filters, the grouping, the collapsed groups, the scroll and the
## selection, **as row keys** (never as list indices, which a delete shifts; scope 4.3's hand-label identity rule).
##
## **The list is virtualised** (scope 4.7): the filtered, grouped rows are flattened once per change into `_flat` (group
## headers and rows in one array, one row pitch for all, `_row_h`, so a row's y is its index times the pitch), and a fixed pool of row
## nodes (`_pool`, the visible count plus a margin, never more than `POOL_CAP`) is re-bound as the list scrolls. Nothing
## here is built per label. A sticky copy of the current group's header sits over the top of the list.
##
## **What it must never do**: call `WorldGen` while `bridge.generating` (the bridge's forwarders answer empty then); delete
## a generated row (Delete is offered on hand rows only; a mixed bulk delete reports the generated rows it left); hold a
## list index across an engine call; draw a label or move the map other than through Locate.
##
## **Locate and Edit show the label** (scope 4.3, 4.6, Q13; the verifier's defects of 2026-12-07,
## `docs/evidence/label-manager-verify-2026-12-07/`): the map goes to the nearest zoom that draws the name (`_seek`, asking
## `MapOverlay.label_draw_state`), with the name's own drawn box in the part of the map this window leaves free, and on
## the desktop the window docks itself to half the map when it would otherwise cover the name (`_dock`). Checked by
## `tools/lm_fix_drive.gd`.
## Preloaded by `app.gd` (`LABEL_MANAGER_WINDOW`) rather than given a `class_name` (no `--import` pass: CLAUDE.md).

const ContextWindow := preload("res://shell/context_window.gd")
## The shell's text-size factor (Preferences ▸ Text size), read for the row pitch (`_font_row_h`).
const TextSize := preload("res://shell/dcc_text_size.gd")
const WindowRepresent := preload("res://shell/window_represent.gd")

## The category vocabulary in group order: the engine's `kind_keys` (`LabelKind::ALL`) and the mockup's names, glyphs (ASCII,
## so every bundled face draws them: `MISTAKES.md`, non-ASCII symbols) and inks (the mockup's `KINDS` table).
const KIND_NAMES := {"continental": "Continent", "region": "Region", "settlement": "Settlement", "lake": "Lake",
	"river": "River", "range": "Range", "landmark": "Landmark", "hand": "Hand-placed"}
const KIND_GLYPHS := {"continental": "C", "region": "R", "settlement": "S", "lake": "L", "river": "~", "range": "^",
	"landmark": "*", "hand": "H"}
const KIND_INKS := {"continental": "#e0a34a", "region": "#c8cbcd", "settlement": "#a9adb0", "lake": "#6f9fb5",
	"river": "#6f9fb5", "range": "#8d9296", "landmark": "#8d9296", "hand": "#e8ebec"}
## `label_manager_rows`' `flags` bits (`label_bridge/manager.rs`). Bit 4 was a per-category "on a line" bit, retired:
## the tag is per label now, from the map (`_on_line`).
const FLAG_HIDDEN := 1
const FLAG_EDITED := 2
const FLAG_CLAIMED := 8
## The faction group of a row no faction holds: listed last under "Unclaimed" (scope 4.1), never as faction 0.
const UNCLAIMED := -1
## The kind code of a hand-placed row (`LabelKind::Hand`, last in `kind_keys`), read from the engine at refresh.
var _hand_code := 7
## The least row height (scope 4.7: 38 dp on the desktop, 48 dp at the touch floor); headers use the same pitch so a row's y
## is its flat index times the pitch. The mockup's `.row{min-height:38px}`. The pitch in force is `_row_h`, which grows
## past this with the text size (`_font_row_h`).
const ROW_H_DESKTOP := 38.0
const ROW_H_TOUCH := 48.0
## Phone only (judgement, measured on a 393 x 852 frame): the filters strip's height in dp. 140 shows Find with its box and
## leaves the list room for 4 rows beside the action line (the owner's floor for a usable list).
const PHONE_FILTERS_H := 140.0
## Space kept above and below a row's two text lines when the font, not the floor above, sets the pitch. A labelled
## judgement: at 100 % the two lines measure 32 px in the 38 px row (`tools/lm_fix_drive.gd`, ROWH line), 3 px each side;
## the same 3 px each side at 150 %, where the lines need 46 px (the verifier's defect D5: clipped at 38), gives 52.
const ROW_PAD_Y := 6.0
## Rows bound beyond the visible count. A list scrolled part of a row shows `ceil(height / pitch) + 1` rows, so 1 is the
## least that is right; the other three are a labelled judgement, spare slots for a resize that lands between the scroll
## container's `resized` and this window's re-bind. LM-2 measured 21 slots at 1180 x 760 against `POOL_CAP`.
const POOL_MARGIN := 4
## The most row nodes the window ever holds (LM-2's bar: at most 60 at any scroll position).
const POOL_CAP := 60
## A guard on Locate's search for the zoom that draws a name (scope Q13), not its rule: the search goes one
## `ViewportHost.ZOOM_BUTTON_STEP` at a time (the navpad's own step, 1.35, so a Locate lands on a zoom the + button
## reaches) and ends at the end of the map's zoom range, which is 17 steps where the range is the least there is
## (`ViewportHost.ZOOM_MIN` 0.4 to `ZOOM_MAX_FLOOR` 64) and 33 on a 40 000 km world (x8000). It was 12 until the probe
## world of seed 490060 (`tools/lm_fix_drive.gd`, LOCATE lines): a river five cells long first has room for its name
## at zoom 80.6, 14 steps in from the opening view, and a 12-step Locate reported that no zoom draws it.
const LOCATE_MAX_STEPS := 40
## Docked by Locate / Edit (desktop), the window keeps this many px clear of the half of the map it leaves free, and a
## located name counts as clear of the window only this far from it. A labelled judgement: the 8 px grid the shell's
## paddings use.
const LOCATE_CLEAR_PX := 8.0
## The free part of the map a Locate needs beside the window to leave the window where it is: wide and tall enough for a
## name as the map draws it (a generated name is 100 to 300 px wide, `map_overlay.gd::hand_label_index_at`'s note, and
## 1.3 em tall). Smaller than this and the window docks to half the map instead. A labelled judgement.
const LOCATE_FREE_MIN := Vector2(320.0, 120.0)

## The mockup's 1180 x 760. The least is 1000 wide (the filters column plus the bulk bar's five buttons, measured: at 760
## the bar, the count and Undo ran past the right edge) and 300 tall: everything but the list measures 158 px at 100 %
## (`get_contents_minimum_size`, `tools/lm_fix_drive.gd`'s MINH line), so 300 leaves the list three 38 px rows under its
## group header. It was 460 until Locate had to fit the window beside its target (`_dock`: 323 px on a 1600 x 900
## desktop, and 300 at UI scale 1.5).
const DEFAULT_SIZE := Vector2i(1180, 760)
const MIN_SIZE := Vector2i(1000, 300)

var _host
var _bridge: EngineBridge
var _phone := false
var _row_h := ROW_H_DESKTOP
## The window's size before a Locate docked it (`_dock`), put back when the window closes (`_undock_on_close`);
## `Vector2i.ZERO` while it is not docked (absent, not a size: `MISTAKES.md`, never encode "no value" as a plausible value).
var _undocked_size := Vector2i.ZERO
## The keys of the names the map has laid along a line (`MapOverlay.laid_line_keys`), re-read by every `_bind`.
var _on_line := {}

## The engine's columns (`label_manager_rows`), re-read by `refresh()`.
var _keys := PackedStringArray()
var _kind := PackedByteArray()
var _text := PackedStringArray()
var _x := PackedFloat64Array()
var _y := PackedFloat64Array()
var _flags := PackedByteArray()
var _faction := PackedInt32Array()
var _kind_keys := PackedStringArray()
## Each row's name in lower case (the search reads it), and its group-order sort key.
var _lower := PackedStringArray()
## Faction id -> `{name, color}` from `get_factions()`; empty when the world has no factions (the Faction toggle hides).
var _factions := {}
## Row index by key, rebuilt with the columns, so a selection held as keys maps back without a scan.
var _index_of := {}

## The view (the only state the window keeps).
var _query := ""
var _group := "type"
var _types_off := {}      ## kind code -> true for a type chip switched off (absent = on)
var _facs_off := {}       ## faction id -> true for a faction chip switched off
var _show_hidden := true
var _only_edited := false
var _only_hand := false
var _sel := {}            ## row key -> true
var _anchor := ""         ## the key a shift-click extends from
var _collapsed := {}      ## group key -> true
var _all_collapsed := false

## The flattened view: a row index (int >= 0), or a header `{gk, title, n, rows: PackedInt32Array, color}`.
var _flat: Array = []
## For each `_flat` entry, the `_flat` index of the header it sits under.
var _head_of := PackedInt32Array()
var _shown_rows := 0

## Widgets.
var _sub: Label
var _status: Label
var _search: LineEdit
var _group_type: Button
var _group_fac: Button
var _type_flow: HFlowContainer
var _fac_sect: VBoxContainer
var _fac_flow: HFlowContainer
var _show_hidden_cb: CheckBox
var _only_edited_cb: CheckBox
var _only_hand_cb: CheckBox
var _sel_all: CheckBox
var _collapse_btn: Button
var _count: Label
var _bulk: Container
var _bulk_sel: Label
var _b_hide: Button
var _b_show: Button
var _b_reset: Button
var _b_delete: Button
var _scroll: ScrollContainer
var _canvas: Control
var _empty: Label
var _sticky: Control
var _undo_btn: Button
## The row node pool: each slot is a `Control` with a header box and a row box (`_make_slot`).
var _pool: Array = []
## Q12 / D9: how rows sort inside a group: `"name"` (A to Z, the default) or `"weight"` (the generator's within-class rank,
## heaviest first: a settlement's population, a lake's area; hand labels, which carry none, follow by name).
var _sort := "name"
var _weight := PackedFloat64Array()
var _sort_name: Button
var _sort_weight: Button
## LM-4: the tab shown on the tablet and phone (`"list"` or `"style"`); the desktop shows both and ignores it.
var _tab := "list"
var _tabbed := false
var _tab_list: Button
var _tab_style: Button
var _list_side: Control
var _style_side: Control
## LM-4 (phone): the tapped row's action line under the list, and its verbs.
var _phone_acts: Control
var _phone_acts_name: Label
## LM-3: the Style column's scope (`"global"` or a category key), the engine's last state, and the controls by name.
var _scope := "global"
var _style_state := {}
var _sw := {}
var _style_binding := false
const SCOPES := ["global", "continental", "region", "settlement", "lake", "river", "range", "landmark", "hand"]
const POINT_KINDS := ["landmark", "settlement"]
const LINE_KINDS := ["lake", "river", "range"]
const CASE_LABELS := ["As written", "UPPERCASE", "lowercase", "Title Case"]
const CASE_VALUES := ["", "upper", "lower", "title"]
## The grid's nine places in reading order (`style.rs::PLACE_POSITIONS`), and the glyph each button shows.
const GRID := ["tl", "t", "tr", "l", "c", "r", "bl", "b", "br"]
const GRID_GLYPHS := {"tl": "TL", "t": "T", "tr": "TR", "l": "L", "c": "C", "r": "R", "bl": "BL", "b": "B", "br": "BR"}
var _binding := false

## Measured by `refresh()` and `_bind()` for the LM-2 probe's bars (ms, `Time.get_ticks_usec`): the last full read, flatten
## and bind, and the last re-bind on scroll. Read-only for callers.
var last_refresh_ms := 0.0
var last_bind_ms := 0.0
## The zoom steps the last `_seek` took: positive in, negative out, 0 none. Read-only, for the Locate probe.
var last_locate_steps := 0

## One-time construction: stores the host and the bridge, sizes the window (`DEFAULT_SIZE`, at least `MIN_SIZE`), builds
## the header, the filters column, the list column and the footer, and re-reads the rows when the labels change, a world
## loads or a generation finishes while the window is open. Call once.
func setup(host, bridge: EngineBridge) -> void:
	_host = host
	_bridge = bridge
	title = "Label manager"
	size = DEFAULT_SIZE
	min_size = MIN_SIZE
	_phone = DccWidgets.phone_window(self, host)
	_row_h = _font_row_h()
	ContextWindow.make_context(self, host, false)
	if DccTheme.is_tablet() and not _phone:
		## LM-4 (scope 4.6): on the tablet the window is not modal either, so the map stays live beside it for Locate and
		## Edit; `make_context` clears `exclusive` on the desktop only (measured: `tools/lm36_drive.gd` T2 read true).
		exclusive = false
	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	add_child(outer)
	_sub = DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL)
	_sub.name = "LmSummary"
	_sub.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	if _phone:
		DccWidgets.phone_head(outer, "Label manager", "every label on the map")
		DccWidgets.pad(outer, 14, 4, 14, 4).add_child(_sub)
	else:
		## The mockup's title bar: the tracked title, then the whole-world summary on the same line.
		var head_row := HBoxContainer.new()
		head_row.add_theme_constant_override("separation", 12)
		DccWidgets.pad(outer, 12, 6, 12, 6).add_child(head_row)
		head_row.add_child(DccTheme.mono_label("LABEL MANAGER", "text_bright", DccTheme.FS_HEADER, 2, true))
		head_row.add_child(_sub)
		outer.add_child(DccTheme.rule())
	## LM-4: the tablet and the phone show Labels and Style as two tabs (the mockup's `.tabs`, 44 px tall); the desktop
	## shows the style as a third column, unless the screen is too narrow for the three-column window (DEFAULT_SIZE.x
	## plus a 40 px margin, in UI units): at UI scale 1.5 on a 1600 px screen (1067 units) the style column ran past the
	## right edge and its pickers could not be reached (measured, `tools/lm36_drive.gd` scale mode, 2026-12-08).
	var screen_w: float = host.get_viewport().get_visible_rect().size.x if host is Node else 1600.0
	_tabbed = _phone or DccTheme.is_tablet() or screen_w < DEFAULT_SIZE.x + 40.0
	if _tabbed:
		var tabs := HBoxContainer.new()
		tabs.name = "LmTabs"
		tabs.add_theme_constant_override("separation", 0)
		outer.add_child(tabs)
		_tab_list = DccWidgets.segment(tabs, "Labels", func() -> void: _set_tab("list"))
		_tab_list.name = "LmTabLabels"
		_tab_style = DccWidgets.segment(tabs, "Style", func() -> void: _set_tab("style"))
		_tab_style.name = "LmTabStyle"
		for t: Button in [_tab_list, _tab_style]:
			t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			t.custom_minimum_size.y = maxf(t.custom_minimum_size.y, 44.0)
	var area := HBoxContainer.new()
	area.add_theme_constant_override("separation", 0)
	area.size_flags_vertical = Control.SIZE_EXPAND_FILL
	outer.add_child(area)
	var body: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	body.name = "LmBody"
	body.add_theme_constant_override("separation", 0)
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	area.add_child(body)
	_list_side = body
	_build_filters(body)
	if not _phone:
		body.add_child(DccTheme.rule(true))
	_build_list(body)
	if not _tabbed:
		area.add_child(DccTheme.rule(true))
	_build_style(area)
	outer.add_child(DccTheme.rule())
	var foot := HBoxContainer.new()
	foot.add_theme_constant_override("separation", 8)
	DccWidgets.pad(outer, 12, 6, 12, 6).add_child(foot)
	_status = DccTheme.mono_label("Ready.", "text_dim", DccTheme.FS_SMALL)
	_status.name = "LmStatus"
	_status.clip_text = true
	_status.mouse_filter = Control.MOUSE_FILTER_PASS   ## so the label shows its tooltip (`_say`)
	_status.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	foot.add_child(_status)
	_undo_btn = DccWidgets.action(foot, "Undo", _on_undo)
	_undo_btn.name = "LmUndo"
	## The tags that read the map (ON A LINE) and the Undo button follow what happened while the user was on the map.
	focus_entered.connect(func() -> void: if visible: _after_selection())
	bridge.annotations_edited.connect(func() -> void:
		if visible:
			refresh()
			_sync_style())
	bridge.generation_finished.connect(func(_ok: bool) -> void: if visible: refresh())
	bridge.world_loaded.connect(func() -> void:
		_sel.clear()
		if visible:
			refresh()
			_sync_style())
	visibility_changed.connect(_undock_on_close)
	_set_tab(_tab)

## On close, gives the window back the size it had before a Locate docked it, and stores that size as the remembered
## one. The shell remembers a tool window's size when it closes (`DccWidgets._desktop_window_size`); without this the
## docked half-height was what it remembered, and the next session's window opened at 1000 x 323 (measured,
## `tools/lm_fix_drive.gd` W1: the probe's own scratch settings held that size after a run). Written here as well, so
## the result does not depend on which of the two close handlers runs first. Never runs while the window is shown or
## was never docked.
func _undock_on_close() -> void:
	if visible or _undocked_size == Vector2i.ZERO:
		return
	size = _undocked_size
	_undocked_size = Vector2i.ZERO
	DccSettings.set_window_size(DccWidgets.window_key(self), size)

## Shows the window and reads the rows. Pops up centred unless the phone form already presents it; a window a Locate
## docked (`_dock`) opens at the size it had before, which `_undock_on_close` gave it back when it closed.
func open(tab: String = "") -> void:
	if not DccWidgets.phone_present(self, _host):
		## LM-4: the tablet's window is not modal (scope 4.6), so the map stays live beside it, as on the desktop.
		popup_centered()
	if _phone:
		_host.phone_fit(self, 1.0)
	refresh()
	if tab == "style":
		## The dock's "Font, colour and case" pointer: the Style column (a tab on the tablet and phone).
		_set_tab("style")
	_sync_style()
	if not _phone:
		_search.grab_focus()

# ---------------------------------------------------------------------------- filters column

## The filters column: Find, Group by, Type chips, Faction chips and the three Show toggles (the mockup's `.filtcol`).
func _build_filters(parent: Control) -> void:
	## The column scrolls on its own (the mockup's `.filtcol{overflow:auto}`): without it the chips' height sets the window's
	## minimum and pushes the footer off a 900 px screen (measured in the first LM-2 run: the footer was clipped).
	var fs := ScrollContainer.new()
	fs.name = "LmFiltersScroll"
	fs.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	if not _phone:
		fs.custom_minimum_size.x = 208
	else:
		## Phone: the filters scroll inline above the list and used to hold 220 dp, which with the action line and the
		## wrapped bulk bar left the list one row tall on a 393 x 852 screen (`phone_phone_actions.png`, 2026-12-08).
		## `PHONE_FILTERS_H` keeps Find in view and scrolls the rest; the list must keep 4 rows
		## (`tools/lm36_drive.gd` P5). The Filters sheet that would remove this is an open row.
		fs.custom_minimum_size.y = PHONE_FILTERS_H
	parent.add_child(fs)
	var col := VBoxContainer.new()
	col.name = "LmFilters"
	col.add_theme_constant_override("separation", 0)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fs.add_child(col)
	var find := _sect(col, "Find")
	_search = LineEdit.new()
	_search.name = "LmSearch"
	_search.placeholder_text = "Search names"
	_search.clear_button_enabled = true
	_search.text_changed.connect(func(t: String) -> void:
		_query = t.strip_edges().to_lower()
		_rebuild_view())
	find.add_child(_search)
	var grp := _sect(col, "Group by")
	var seg := HBoxContainer.new()
	seg.add_theme_constant_override("separation", 0)
	grp.add_child(seg)
	_group_type = DccWidgets.segment(seg, "Type", func() -> void: _set_group("type"))
	_group_type.name = "LmGroupType"
	_group_type.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_group_fac = DccWidgets.segment(seg, "Faction", func() -> void: _set_group("faction"))
	_group_fac.name = "LmGroupFaction"
	_group_fac.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var types := _sect(col, "Type")
	_type_flow = HFlowContainer.new()
	_type_flow.name = "LmTypeChips"
	_type_flow.add_theme_constant_override("h_separation", 5)
	_type_flow.add_theme_constant_override("v_separation", 5)
	types.add_child(_type_flow)
	_fac_sect = _sect(col, "Faction")
	_fac_flow = HFlowContainer.new()
	_fac_flow.name = "LmFactionChips"
	_fac_flow.add_theme_constant_override("h_separation", 5)
	_fac_flow.add_theme_constant_override("v_separation", 5)
	_fac_sect.add_child(_fac_flow)
	var show := _sect(col, "Show")
	_show_hidden_cb = _check(show, "Hidden labels", true, func(on: bool) -> void:
		_show_hidden = on
		_rebuild_view())
	_show_hidden_cb.name = "LmShowHidden"
	_only_edited_cb = _check(show, "Edited only", false, func(on: bool) -> void:
		_only_edited = on
		_rebuild_view())
	_only_edited_cb.name = "LmOnlyEdited"
	_only_hand_cb = _check(show, "Hand-placed only", false, func(on: bool) -> void:
		_only_hand = on
		_rebuild_view())
	_only_hand_cb.name = "LmOnlyHand"

## One filters section: a faint tracked header over a padded body (the mockup's `.sect h3`); returns the body.
func _sect(parent: Control, title_text: String) -> VBoxContainer:
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 6)
	DccWidgets.pad(parent, 12, 10, 12, 10).add_child(v)
	v.add_child(DccTheme.mono_label(title_text.to_upper(), "text_faint", DccTheme.FS_MICRO, 2, true))
	return v

## A check box with the window's text style; `on_toggle` receives the new state.
func _check(parent: Control, text: String, on: bool, on_toggle: Callable) -> CheckBox:
	var cb := CheckBox.new()
	cb.text = text
	cb.button_pressed = on
	cb.focus_mode = Control.FOCUS_NONE
	cb.add_theme_font_size_override("font_size", DccTheme.FS_BODY)
	cb.add_theme_color_override("font_color", DccTheme.c("text_secondary"))
	cb.toggled.connect(on_toggle)
	_paint_box(cb)
	parent.add_child(cb)
	return cb

## Paints `cb` as the mockup's square check box (`.chk`, 15 px: a hairline square, filled with the accent when checked) on
## an empty ground. The theme's own CheckBox draws a field slab and no visible unchecked mark in this palette (measured in
## the first LM-2 frames: the row boxes were empty slabs), and the shell's `DccWidgets.toggle` paints a switch, which the
## mockup does not use for a row selection.
## ponytail: the textures are drawn once with the palette of the moment; a theme flip while the window exists keeps the old
## inks until the next open builds new slots (the window rebuilds nothing else on a flip either).
static func _paint_box(cb: CheckBox) -> void:
	for state in ["normal", "hover", "pressed", "hover_pressed", "disabled", "focus"]:
		cb.add_theme_stylebox_override(state, DccTheme.empty())
	var off := _box_tex(false)
	var on := _box_tex(true)
	cb.add_theme_icon_override("unchecked", off)
	cb.add_theme_icon_override("unchecked_disabled", off)
	cb.add_theme_icon_override("checked", on)
	cb.add_theme_icon_override("checked_disabled", on)
	cb.add_theme_color_override("checkbox_checked_color", Color(1, 1, 1))
	cb.add_theme_color_override("checkbox_unchecked_color", Color(1, 1, 1))

## A 15 px square: a 1 px edge in the control-edge ink, filled with the accent and a dark centre mark when `on`.
static func _box_tex(on: bool) -> ImageTexture:
	const N := 15
	var img := Image.create(N, N, false, Image.FORMAT_RGBA8)
	img.fill(Color(0, 0, 0, 0))
	var edge: Color = DccTheme.c("accent") if on else DccTheme.c("text_faint")
	for i in N:
		for p in [[i, 0], [i, N - 1], [0, i], [N - 1, i]]:
			img.set_pixel(p[0], p[1], edge)
	if on:
		img.fill_rect(Rect2i(1, 1, N - 2, N - 2), DccTheme.c("accent"))
		img.fill_rect(Rect2i(5, 5, N - 10, N - 10), DccTheme.c("panel"))
	return ImageTexture.create_from_image(img)

## Switches the grouping (`"type"` or `"faction"`): the grouping only, never the filters or the selection (scope 4.2).
func _set_group(g: String) -> void:
	_group = g
	_collapsed.clear()
	_all_collapsed = false
	_rebuild_view()

## Refills the type and faction chips with their counts over the whole world, not the filtered view, so a chip never reads
## 0 because of another chip (scope 4.2). The faction section is hidden when no row has a faction and the world has none
## (risk 6: a map with no civilisation has no factions).
func _fill_chips() -> void:
	## Removed before freeing, so a new chip can take the old one's name now (a queued node still holds it until the frame
	## ends, and Godot would rename the new one: the first LM-2 run found every chip renamed that way).
	for flow in [_type_flow, _fac_flow]:
		for c in (flow as Node).get_children():
			flow.remove_child(c)
			c.queue_free()
	var per_kind := {}
	var per_fac := {}
	for i in _keys.size():
		per_kind[_kind[i]] = int(per_kind.get(_kind[i], 0)) + 1
		var f := _faction_of(i)
		per_fac[f] = int(per_fac.get(f, 0)) + 1
	for code in _kind_keys.size():
		var k := String(_kind_keys[code])
		var chip := _chip(_type_flow, String(KIND_NAMES.get(k, k)), int(per_kind.get(code, 0)), Color(String(KIND_INKS.get(k, "#8d9296"))),
			not _types_off.has(code), func() -> void:
				if _types_off.has(code):
					_types_off.erase(code)
				else:
					_types_off[code] = true
				_fill_chips()
				_rebuild_view())
		chip.name = "LmType_" + k
	var any_claimed := per_fac.keys().any(func(f) -> bool: return int(f) != UNCLAIMED)
	_fac_sect.get_parent().visible = any_claimed or not _factions.is_empty()
	_group_fac.disabled = not _fac_sect.get_parent().visible
	_group_fac.tooltip_text = "" if not _group_fac.disabled else "This world has no factions to group by."
	var ids: Array = _factions.keys()
	ids.sort()
	ids.append(UNCLAIMED)
	for f in ids:
		var name_text := _faction_name(int(f))
		var chip := _chip(_fac_flow, name_text, int(per_fac.get(f, 0)), _faction_color(int(f)), not _facs_off.has(f), func() -> void:
			if _facs_off.has(f):
				_facs_off.erase(f)
			else:
				_facs_off[f] = true
			_fill_chips()
			_rebuild_view())
		chip.name = "LmFaction_%d" % int(f)

## A filter chip: a dot in `dot`, the text and the count (the mockup's `.chip`); lit when `on`. Set in the interface's
## proportional face, as the mockup's chips are (`.chip{font-size:12px}` in the body face), not the shell chip's Plex
## Mono: in mono every type chip took a line of its own in the 208 px column (the verifier's defect D12), where the
## mockup's short ones share a line ("Lake" with "River").
func _chip(parent: Control, text: String, n: int, dot: Color, on: bool, on_press: Callable) -> Button:
	var b := DccWidgets.chip(parent, "%s %d" % [text, n], on_press, on, 6, 4)
	b.icon = DccWidgets._round_dot(8, dot)
	b.remove_theme_font_override("font")
	b.add_theme_color_override("font_color", DccTheme.c("accent") if on else DccTheme.c("text_dim"))
	b.tooltip_text = ("Hide " if on else "Show ") + text + " labels in the list."
	return b

# ---------------------------------------------------------------------------- list column

## The list column: the list head (Select all shown, Collapse all, the count), the bulk bar (shown while anything is
## selected) and the virtualised rows (the mockup's `.listcol`).
func _build_list(parent: Control) -> void:
	var col := VBoxContainer.new()
	col.name = "LmList"
	col.add_theme_constant_override("separation", 0)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.size_flags_vertical = Control.SIZE_EXPAND_FILL
	parent.add_child(col)
	## LM-4: on the phone the head wraps (an `HFlowContainer`): Select all, Collapse all, the sort segment and the count
	## need 477 px in one line, and on a 393 dp screen that line widened the whole window off the screen
	## (`tools/lm36_drive.gd` F5, 2026-12-08).
	var head: Container
	if _phone:
		var flow := HFlowContainer.new()
		flow.add_theme_constant_override("h_separation", 8)
		flow.add_theme_constant_override("v_separation", 4)
		head = flow
	else:
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		head = row
	DccWidgets.pad(col, 12, 6, 12, 6).add_child(head)
	_sel_all = _check(head, "Select all shown", false, func(on: bool) -> void:
		for i in _visible_rows():
			if on:
				_sel[_keys[i]] = true
			else:
				_sel.erase(_keys[i])
		_after_selection())
	_sel_all.name = "LmSelectAll"
	_collapse_btn = DccWidgets.action(head, "Collapse all", func() -> void:
		_all_collapsed = not _all_collapsed
		_collapsed.clear()
		if _all_collapsed:
			for e in _flat:
				if e is Dictionary:
					_collapsed[e["gk"]] = true
		_collapse_btn.text = "Expand all" if _all_collapsed else "Collapse all"
		_rebuild_view())
	_collapse_btn.name = "LmCollapseAll"
	## Q12 / D9: the sort choice inside each group, in the list's header.
	var sort_seg := HBoxContainer.new()
	sort_seg.add_theme_constant_override("separation", 0)
	head.add_child(sort_seg)
	_sort_name = DccWidgets.segment(sort_seg, "A-Z", func() -> void: _set_sort("name"))
	_sort_name.name = "LmSortName"
	_sort_name.tooltip_text = "Sort each group by name, A to Z."
	_sort_weight = DccWidgets.segment(sort_seg, "Weight", func() -> void: _set_sort("weight"))
	_sort_weight.name = "LmSortWeight"
	_sort_weight.tooltip_text = "Sort each group by the generator's weight, heaviest first: a settlement's population, a lake's or continent's area, a landmark's importance. Hand-placed labels have none and follow by name."
	head.add_child(DccTheme.spacer())
	_count = DccTheme.mono_label("", "text_dim", DccTheme.FS_SMALL)
	_count.name = "LmCount"
	head.add_child(_count)
	col.add_child(DccTheme.rule())
	## LM-4: on the phone the bar wraps (an `HFlowContainer`): its five verbs and the count in one line are wider than a
	## 393 dp screen, and the line widened the whole window past the screen's right edge, taking the Style tab and the
	## action line's verbs off it (measured, `tools/lm36_drive.gd` phone frame `phone_phone_actions.png`, 2026-12-08).
	if _phone:
		var flow := HFlowContainer.new()
		flow.add_theme_constant_override("h_separation", 6)
		flow.add_theme_constant_override("v_separation", 6)
		_bulk = flow
	else:
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		_bulk = row
	_bulk.name = "LmBulk"
	## The mockup's `.bulk`: the accent wash behind the bar, 12 x 7 px padding.
	var bulk_pad := PanelContainer.new()
	var wash := StyleBoxFlat.new()
	wash.bg_color = DccTheme.c("accent_wash")
	wash.content_margin_left = 12
	wash.content_margin_right = 12
	wash.content_margin_top = 6
	wash.content_margin_bottom = 6
	bulk_pad.add_theme_stylebox_override("panel", wash)
	col.add_child(bulk_pad)
	bulk_pad.add_child(_bulk)
	_bulk_sel = DccTheme.mono_label("", "accent", DccTheme.FS_SMALL)
	_bulk_sel.name = "LmBulkCount"
	_bulk_sel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_bulk.add_child(_bulk_sel)
	_b_hide = DccWidgets.action(_bulk, "Hide", func() -> void: _hide(_selected_keys(), true))
	_b_hide.name = "LmBulkHide"
	_b_show = DccWidgets.action(_bulk, "Show", func() -> void: _hide(_selected_keys(), false))
	_b_show.name = "LmBulkShow"
	_b_reset = DccWidgets.action(_bulk, "Reset edits", func() -> void: _reset(_selected_keys()))
	_b_reset.name = "LmBulkReset"
	_b_reset.tooltip_text = "Generated labels: drop your edits and let the generator place them again."
	_b_delete = DccWidgets.action(_bulk, "Delete hand-placed", func() -> void: _confirm_delete(_selected_keys()))
	_b_delete.name = "LmBulkDelete"
	_b_delete.tooltip_text = "Hand-placed labels only. Generated labels in the selection are left alone: hide or reset them."
	var clear := DccWidgets.action(_bulk, "Clear", func() -> void:
		_sel.clear()
		_after_selection())
	clear.name = "LmBulkClear"
	_scroll = ScrollContainer.new()
	_scroll.name = "LmScroll"
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(_scroll)
	_canvas = Control.new()
	_canvas.name = "LmCanvas"
	_canvas.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_canvas.mouse_filter = Control.MOUSE_FILTER_PASS
	_scroll.add_child(_canvas)
	_empty = DccTheme.label("", "text_faint", DccTheme.FS_BODY)
	_empty.name = "LmEmpty"
	_empty.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_empty.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_empty.position = Vector2(0, 30)
	_canvas.add_child(_empty)
	_sticky = _make_slot()
	_sticky.name = "LmSticky"
	_sticky.z_index = 1
	_canvas.add_child(_sticky)
	if _phone:
		## LM-4: the tapped row's verbs, one line under the list, each a share of the width and 44 dp tall.
		var pa := VBoxContainer.new()
		pa.name = "LmPhoneActs"
		pa.add_theme_constant_override("separation", 2)
		pa.visible = false
		DccWidgets.pad(col, 8, 4, 8, 4).add_child(pa)
		_phone_acts = pa
		_phone_acts_name = DccTheme.mono_label("", "text_dim", DccTheme.FS_SMALL)
		_phone_acts_name.clip_text = true
		pa.add_child(_phone_acts_name)
		var line := HBoxContainer.new()
		line.add_theme_constant_override("separation", 4)
		pa.add_child(line)
		for v in [["Locate", "locate"], ["Edit", "edit"], ["Hide", "hide"], ["Reset", "reset"], ["Delete", "delete"]]:
			var verb := String(v[1])
			var bt := _small_button(line, String(v[0]), func() -> void: _on_phone_verb(verb))
			bt.name = "LmAct" + String(v[0])
			bt.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			bt.custom_minimum_size = Vector2(44.0, 44.0)
	_scroll.get_v_scroll_bar().value_changed.connect(func(_v: float) -> void: _bind())
	_scroll.resized.connect(func() -> void: _bind())
	_canvas.resized.connect(func() -> void: _bind())

## The row pitch for the text size in force: the floor for the form (`ROW_H_DESKTOP` / `ROW_H_TOUCH`), or the height of a
## row's two text lines (the name in the interface face at `FS_BODY`, the second line in Plex Mono at `FS_SMALL`, both
## times the Preferences ▸ Text size factor, as `DccTextSize` scales them) plus `ROW_PAD_Y` when that is more. The
## verifier's defect D5: at 150 % the rows kept 38 px and clipped the second line. Computed from the fonts, not read off
## a slot's labels, because the shell scales a new node's font a frame after it is built (`DccShell._ts_flush`). Pure.
func _font_row_h() -> float:
	var base := ROW_H_TOUCH if (_phone or DccTheme.is_tablet()) else ROW_H_DESKTOP
	var k := maxf(TextSize.factor, 1.0)
	var lines := get_theme_default_font().get_height(int(round(DccTheme.FS_BODY * k))) 		+ DccTheme.mono(0).get_height(int(round(DccTheme.FS_SMALL * k)))
	return maxf(base, ceilf(lines + ROW_PAD_Y))

## Applies `_font_row_h()` when the text size moved since the pitch was set: every slot's height and the list's full
## height follow, so the next bind places the rows at the new pitch. Called by every `_bind`, so a text size changed while
## the window is open is picked up at the next scroll, selection or refresh; costs two font metric reads when nothing moved.
func _sync_row_h() -> void:
	var h := _font_row_h()
	if is_equal_approx(h, _row_h):
		return
	_row_h = h
	for s in _pool + [_sticky]:
		(s as Control).custom_minimum_size.y = h
	_canvas.custom_minimum_size.y = _flat.size() * _row_h

## One pooled slot: a fixed-height `Control` holding a group-header box and a row box, one of them visible. Built once;
## `_bind_slot` fills it. Its children are named so a probe finds the verbs.
func _make_slot() -> Control:
	var slot := Control.new()
	slot.custom_minimum_size.y = _row_h
	slot.mouse_filter = Control.MOUSE_FILTER_STOP
	slot.clip_contents = true
	slot.set_meta("flat", -1)
	var bg := Panel.new()
	bg.name = "Bg"
	bg.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	bg.mouse_filter = Control.MOUSE_FILTER_IGNORE
	slot.add_child(bg)
	# The group header.
	var hb := HBoxContainer.new()
	hb.name = "Head"
	hb.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	hb.offset_left = 12
	hb.offset_right = -12
	hb.add_theme_constant_override("separation", 8)
	hb.mouse_filter = Control.MOUSE_FILTER_IGNORE
	slot.add_child(hb)
	var caret := DccTheme.mono_label("v", "text_faint", DccTheme.FS_TINY)
	caret.name = "Caret"
	caret.custom_minimum_size.x = 12
	hb.add_child(caret)
	var gsel := CheckBox.new()
	gsel.name = "GroupSelect"
	gsel.focus_mode = Control.FOCUS_NONE
	gsel.tooltip_text = "Select the group"
	_paint_box(gsel)
	gsel.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	gsel.pressed.connect(func() -> void: _on_group_select(slot))
	hb.add_child(gsel)
	var gname := DccTheme.mono_label("", "text_secondary", DccTheme.FS_TINY, 2, true)
	gname.name = "GroupName"
	gname.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	hb.add_child(gname)
	var gn := DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL)
	gn.name = "GroupCount"
	gn.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	hb.add_child(gn)
	# The label row.
	var rb := HBoxContainer.new()
	rb.name = "Row"
	rb.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	rb.offset_left = 12
	rb.offset_right = -12
	rb.add_theme_constant_override("separation", 8)
	rb.mouse_filter = Control.MOUSE_FILTER_IGNORE
	slot.add_child(rb)
	var sel := CheckBox.new()
	sel.name = "Select"
	_paint_box(sel)
	sel.focus_mode = Control.FOCUS_NONE
	sel.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	sel.pressed.connect(func() -> void: _on_row_check(slot))
	rb.add_child(sel)
	var glyph := DccTheme.mono_label("", "text_secondary", DccTheme.FS_TINY, 0, true)
	glyph.name = "Glyph"
	glyph.custom_minimum_size = Vector2(22, 22)
	glyph.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	glyph.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	glyph.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var gbox := StyleBoxFlat.new()
	gbox.bg_color = Color(0, 0, 0, 0)
	gbox.border_color = DccTheme.c("border")
	gbox.set_border_width_all(1)
	glyph.add_theme_stylebox_override("normal", gbox)
	rb.add_child(glyph)
	var main := VBoxContainer.new()
	main.name = "Main"
	main.add_theme_constant_override("separation", 0)
	main.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	main.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	main.mouse_filter = Control.MOUSE_FILTER_IGNORE
	rb.add_child(main)
	var line := HBoxContainer.new()
	line.add_theme_constant_override("separation", 6)
	line.mouse_filter = Control.MOUSE_FILTER_IGNORE
	main.add_child(line)
	var nm := DccTheme.label("", "text_bright", DccTheme.FS_BODY)
	nm.name = "Name"
	nm.clip_text = true
	nm.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	nm.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	nm.mouse_filter = Control.MOUSE_FILTER_PASS
	line.add_child(nm)
	for t in [["TagEdited", "EDITED", "accent"], ["TagLine", "ON A LINE", "water"]]:
		var tag := DccTheme.mono_label(String(t[1]), String(t[2]), DccTheme.FS_MICRO, 1)
		tag.name = String(t[0])
		var tb := StyleBoxFlat.new()
		tb.bg_color = Color(0, 0, 0, 0)
		tb.border_color = DccTheme.c(String(t[2]))
		tb.set_border_width_all(1)
		tb.content_margin_left = 5
		tb.content_margin_right = 5
		tag.add_theme_stylebox_override("normal", tb)
		tag.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		line.add_child(tag)
	var meta := DccTheme.mono_label("", "text_faint", DccTheme.FS_SMALL)
	meta.name = "Meta"
	meta.clip_text = true
	meta.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	main.add_child(meta)
	var acts := HBoxContainer.new()
	acts.name = "Acts"
	acts.add_theme_constant_override("separation", 4)
	acts.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	rb.add_child(acts)
	for v in [["Locate", "locate"], ["Edit", "edit"], ["Hide", "hide"], ["Reset", "reset"], ["Delete", "delete"]]:
		var verb := String(v[1])
		var b := _small_button(acts, String(v[0]), func() -> void: _on_verb(slot, verb))
		b.name = String(v[0])
	slot.gui_input.connect(func(ev: InputEvent) -> void: _on_slot_input(slot, ev))
	return slot

## A row verb button: the shell's secondary button at the row's compact size (the mockup's `.acts .btn`, 26 px).
func _small_button(parent: Control, text: String, on_press: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size.y = 44.0 if _row_h >= ROW_H_TOUCH else 26.0
	b.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	b.add_theme_color_override("font_color", DccTheme.c("text_secondary"))
	b.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	for state in ["normal", "hover", "pressed", "disabled"]:
		b.add_theme_stylebox_override(state, DccTheme.button_box(false, state, 8, 2))
	b.pressed.connect(on_press)
	parent.add_child(b)
	return b

# ---------------------------------------------------------------------------- data and view

## Re-reads the rows from the engine and rebuilds the chips and the view; drops selected keys the world no longer holds.
## Records `last_refresh_ms`. Never writes to the engine.
func refresh() -> void:
	var t0 := Time.get_ticks_usec()
	var d: Dictionary = _bridge.label_manager_rows()
	_keys = d.get("keys", PackedStringArray())
	_kind = d.get("kind", PackedByteArray())
	_text = d.get("text", PackedStringArray())
	_x = d.get("x", PackedFloat64Array())
	_y = d.get("y", PackedFloat64Array())
	_flags = d.get("flags", PackedByteArray())
	_faction = d.get("faction", PackedInt32Array())
	_kind_keys = d.get("kind_keys", PackedStringArray())
	_weight = d.get("weight", PackedFloat64Array())
	_hand_code = maxi(_kind_keys.find("hand"), 0)
	_lower = PackedStringArray()
	_lower.resize(_keys.size())
	_index_of = {}
	for i in _keys.size():
		_lower[i] = _text[i].to_lower()
		_index_of[_keys[i]] = i
	for k in _sel.keys():
		if not _index_of.has(k):
			_sel.erase(k)
	_factions = {}
	for f in _bridge.get_factions():
		var fd: Dictionary = f
		_factions[int(fd.get("id", 0))] = {"name": String(fd.get("name", "")),
			"color": Color8(int(fd.get("color_r", 128)), int(fd.get("color_g", 128)), int(fd.get("color_b", 128)))}
	_fill_chips()
	_rebuild_view()
	if d.is_empty():
		_say("No labels to list: generate or open a world first." if not _bridge.generating else "The world is generating; the list fills when it finishes.")
	last_refresh_ms = (Time.get_ticks_usec() - t0) / 1000.0

## The faction group of row `i`: its faction id, or `UNCLAIMED` when no faction holds it (`FLAG_CLAIMED` clear).
func _faction_of(i: int) -> int:
	return _faction[i] if (_flags[i] & FLAG_CLAIMED) != 0 else UNCLAIMED

## A faction's display name; "Unclaimed" for `UNCLAIMED`, and the id with its reason for a faction the roster does not list.
func _faction_name(f: int) -> String:
	if f == UNCLAIMED:
		return "Unclaimed"
	return String(_factions[f]["name"]) if _factions.has(f) else "Faction %d (not in the roster)" % f

## A faction's swatch, the territory map's own (`get_factions`' `color_*`); a grey for Unclaimed.
func _faction_color(f: int) -> Color:
	return _factions[f]["color"] if _factions.has(f) else DccTheme.c("text_faint")

## True when row `i` passes every filter (type, faction, the three Show toggles, the search).
func _passes(i: int) -> bool:
	if _types_off.has(int(_kind[i])) or _facs_off.has(_faction_of(i)):
		return false
	var fl := int(_flags[i])
	if not _show_hidden and (fl & FLAG_HIDDEN) != 0:
		return false
	if _only_edited and (fl & FLAG_EDITED) == 0:
		return false
	if _only_hand and int(_kind[i]) != _hand_code:
		return false
	return _query == "" or _lower[i].contains(_query)

## Re-flattens the filtered rows into groups (type order or faction id order, Unclaimed last), each sorted by name A to Z
## (Q12's default), then re-binds the pool. O(n log n) per filter change, never per frame.
func _rebuild_view() -> void:
	var buckets := {}
	_shown_rows = 0
	for i in _keys.size():
		if not _passes(i):
			continue
		_shown_rows += 1
		var g: int = int(_kind[i]) if _group == "type" else _faction_of(i)
		if not buckets.has(g):
			buckets[g] = []
		(buckets[g] as Array).append(i)
	var order: Array = []
	if _group == "type":
		for code in _kind_keys.size():
			order.append(code)
	else:
		var ids: Array = _factions.keys()
		for g in buckets.keys():
			if int(g) != UNCLAIMED and not ids.has(g):
				ids.append(g)
		ids.sort()
		ids.append(UNCLAIMED)
		order = ids
	_flat = []
	_head_of = PackedInt32Array()
	for g in order:
		if not buckets.has(g):
			continue
		var rows: Array = buckets[g]
		if _sort == "weight" and _weight.size() == _keys.size():
			## Heaviest first; a tie (every hand label's 0) falls back to the name, then the engine's order.
			rows.sort_custom(func(a: int, b: int) -> bool:
				if _weight[a] != _weight[b]:
					return _weight[a] > _weight[b]
				return _lower[a] < _lower[b] if _lower[a] != _lower[b] else a < b)
		else:
			rows.sort_custom(func(a: int, b: int) -> bool: return _lower[a] < _lower[b] if _lower[a] != _lower[b] else a < b)
		var gk := "%s:%d" % [_group, int(g)]
		var title_text: String
		var color: Color
		if _group == "type":
			var k := String(_kind_keys[int(g)])
			title_text = String(KIND_NAMES.get(k, k))
			color = Color(String(KIND_INKS.get(k, "#8d9296")))
		else:
			title_text = _faction_name(int(g))
			color = _faction_color(int(g))
		var h := _flat.size()
		_flat.append({"gk": gk, "title": title_text, "n": rows.size(), "rows": PackedInt32Array(rows), "color": color})
		_head_of.append(h)
		if not _collapsed.has(gk):
			for i in rows:
				_flat.append(i)
				_head_of.append(h)
	_canvas.custom_minimum_size.y = _flat.size() * _row_h
	_empty.visible = _flat.is_empty()
	_empty.text = "No label matches. Clear the search or switch a type back on." if not _keys.is_empty() else "No labels to list."
	var hidden_n := 0
	var edited_n := 0
	for fl in _flags:
		hidden_n += 1 if (fl & FLAG_HIDDEN) != 0 else 0
		edited_n += 1 if (fl & FLAG_EDITED) != 0 else 0
	_sub.text = "%d labels  |  %d hidden  |  %d edited" % [_keys.size(), hidden_n, edited_n]
	_count.text = "%d of %d shown" % [_shown_rows, _keys.size()]
	DccWidgets.set_segment_on(_sort_name, _sort == "name")
	DccWidgets.set_segment_on(_sort_weight, _sort == "weight")
	DccWidgets.set_segment_on(_group_type, _group == "type")
	DccWidgets.set_segment_on(_group_fac, _group == "faction")
	_after_selection()

## Every row index the filters let through, in list order (collapsed groups included: "Select all shown" means the filter).
func _visible_rows() -> PackedInt32Array:
	var out := PackedInt32Array()
	for e in _flat:
		if e is Dictionary:
			out.append_array(e["rows"])
	return out

## The selected keys, in list order where shown, as the engine calls take them.
func _selected_keys() -> PackedStringArray:
	var out := PackedStringArray()
	for k in _sel.keys():
		out.append(String(k))
	return out

## Updates everything that reads the selection (the bulk bar, Select all shown) and re-binds the rows.
func _after_selection() -> void:
	var n := _sel.size()
	## Phone: one selected row's verbs are the action line (`_sync_phone_acts`: Locate, Edit, Hide, Reset, Delete), so
	## the wrapped bulk bar would only repeat them in 115 dp the list needs; it appears from two rows on. It must
	## never hide with two or more selected: that bar is the only way to act on them together.
	_bulk.get_parent().visible = n > (1 if _phone else 0)
	_bulk_sel.text = "%d selected" % n
	var any_hand := false
	var any_edited := false
	for k in _sel.keys():
		var i: int = _index_of.get(k, -1)
		if i < 0:
			continue
		if int(_kind[i]) == _hand_code:
			any_hand = true
		elif (_flags[i] & FLAG_EDITED) != 0:
			any_edited = true
	_b_delete.disabled = not any_hand
	_b_reset.disabled = not any_edited
	var vis := _visible_rows()
	var all_sel := vis.size() > 0
	for i in vis:
		if not _sel.has(_keys[i]):
			all_sel = false
			break
	_sel_all.set_pressed_no_signal(all_sel)
	_undo_btn.disabled = not _host.can_undo_any()
	_undo_btn.tooltip_text = ("Undo: " + _host.undo_target_label()) if not _undo_btn.disabled else "Nothing to undo."
	_sync_phone_acts()
	_bind()

## Re-binds the pool to the rows under the scroll position: grows the pool to the visible count plus `POOL_MARGIN` (never
## past `POOL_CAP`), places each slot at its flat index times the row height and fills it, and keeps the current group's
## header stuck to the top. First brings the pitch up to the text size (`_sync_row_h`) and re-reads which names the map
## has laid along a line (`_on_line`, the ON A LINE tag). Records `last_bind_ms`.
func _bind() -> void:
	if _binding or _canvas == null:
		return
	_binding = true
	var t0 := Time.get_ticks_usec()
	_sync_row_h()
	_on_line = _host.viewport.overlay.laid_line_keys() if _host.viewport != null else {}
	var top := _scroll.scroll_vertical
	var view_h := maxf(_scroll.size.y, _row_h)
	var want := mini(int(ceil(view_h / _row_h)) + POOL_MARGIN, POOL_CAP)
	while _pool.size() < want:
		var s := _make_slot()
		s.name = "LmSlot%d" % _pool.size()
		_canvas.add_child(s)
		_pool.append(s)
	var first := int(floor(top / _row_h))
	var w := _canvas.size.x
	for j in _pool.size():
		var slot: Control = _pool[j]
		var fi := first + j
		if fi >= _flat.size() or j >= want:
			slot.visible = false
			slot.set_meta("flat", -1)
			continue
		slot.visible = true
		slot.position = Vector2(0, fi * _row_h)
		slot.size = Vector2(w, _row_h)
		_bind_slot(slot, fi)
	var sticky_on := first < _flat.size() and not _flat.is_empty() and top > 0.0
	_sticky.visible = sticky_on
	if sticky_on:
		_sticky.position = Vector2(0, top)
		_sticky.size = Vector2(w, _row_h)
		_bind_slot(_sticky, _head_of[first])
	last_bind_ms = (Time.get_ticks_usec() - t0) / 1000.0
	_binding = false

## Fills one slot for flat entry `fi`: a group header (caret, tri-state select box, title, count) or a label row (select
## box, category glyph, name, second line, tags, verbs). The ON A LINE tag shows on a row whose name the map has laid
## along a line in its current view (a river's, and a lake's, ridge's or range's when it fits its line), not on a category. A hidden row stays listed, its name dimmed and its second
## line ending "hidden" (a Godot `Label` has no strike-through, the mockup's `.row.hid .nm`). Delete shows on hand rows only, Reset on generated rows (enabled only when
## the row has an override).
func _bind_slot(slot: Control, fi: int) -> void:
	slot.set_meta("flat", fi)
	var e = _flat[fi]
	var head: HBoxContainer = slot.get_node("Head")
	var row: HBoxContainer = slot.get_node("Row")
	var bg: Panel = slot.get_node("Bg")
	if e is Dictionary:
		head.visible = true
		row.visible = false
		bg.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("panel_alt")))
		(head.get_node("Caret") as Label).text = ">" if _collapsed.has(e["gk"]) else "v"
		var rows: PackedInt32Array = e["rows"]
		var n_sel := 0
		for i in rows:
			if _sel.has(_keys[i]):
				n_sel += 1
		var gsel: CheckBox = head.get_node("GroupSelect")
		gsel.set_pressed_no_signal(n_sel == rows.size() and rows.size() > 0)
		gsel.modulate.a = 0.6 if (n_sel > 0 and n_sel < rows.size()) else 1.0
		var gname: Label = head.get_node("GroupName")
		gname.text = String(e["title"]).to_upper()
		(head.get_node("GroupCount") as Label).text = str(int(e["n"]))
		return
	var i: int = e
	head.visible = false
	row.visible = true
	var key := _keys[i]
	var selected := _sel.has(key)
	bg.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("accent_wash_2")) if selected else DccTheme.empty())
	var kk := String(_kind_keys[int(_kind[i])])
	var fl := int(_flags[i])
	var hidden := (fl & FLAG_HIDDEN) != 0
	(row.get_node("Select") as CheckBox).set_pressed_no_signal(selected)
	var glyph: Label = row.get_node("Glyph")
	glyph.text = String(KIND_GLYPHS.get(kk, "?"))
	glyph.add_theme_color_override("font_color", Color(String(KIND_INKS.get(kk, "#8d9296"))))
	var nm: Label = row.get_node("Main").get_child(0).get_node("Name")
	nm.text = _text[i] if _text[i] != "" else "(unnamed)"
	nm.add_theme_color_override("font_color", DccTheme.c("text_ghost") if hidden else DccTheme.c("text_bright"))
	var line: Control = row.get_node("Main").get_child(0)
	(line.get_node("TagEdited") as Control).visible = (fl & FLAG_EDITED) != 0
	## Per label, from the map (the verifier's defect D13): the name is laid along its line in the view the map shows now.
	(line.get_node("TagLine") as Control).visible = _on_line.has(key)
	(row.get_node("Main/Meta") as Label).text = "%s · %s%s" % [String(KIND_NAMES.get(kk, kk)), _faction_name(_faction_of(i)), " · hidden" if hidden else ""]
	var acts: HBoxContainer = row.get_node("Acts")
	var hand := int(_kind[i]) == _hand_code
	(acts.get_node("Hide") as Button).text = "Show" if hidden else "Hide"
	var reset: Button = acts.get_node("Reset")
	reset.visible = not hand
	reset.disabled = (fl & FLAG_EDITED) == 0
	reset.tooltip_text = "Drop your edits; the generator places it again." if not reset.disabled else "Nothing to reset: this label is as the generator made it."
	(acts.get_node("Delete") as Button).visible = hand
	## LM-4: on the phone the verbs are the action line under the list (`_sync_phone_acts`), not five buttons per row.
	acts.visible = not _phone

## Q12: the sort inside each group (`"name"` or `"weight"`); re-flattens the view.
func _set_sort(s: String) -> void:
	_sort = s
	_rebuild_view()

## LM-4: shows tab `t` (`"list"` or `"style"`) on the tablet and phone; the desktop shows both columns whatever it holds.
func _set_tab(t: String) -> void:
	_tab = t if t in ["list", "style"] else "list"
	if not _tabbed or _list_side == null:
		return
	_list_side.visible = _tab == "list"
	_style_side.visible = _tab == "style"
	DccWidgets.set_segment_on(_tab_list, _tab == "list")
	DccWidgets.set_segment_on(_tab_style, _tab == "style")
	if _tab == "list":
		_bind()

## LM-4 (phone): the action line follows the anchor row (the row last tapped), named, with Hide reading Show for a hidden
## row, Reset on generated rows and Delete on hand rows. Hidden when no row is the anchor or the anchor is not selected.
func _sync_phone_acts() -> void:
	if _phone_acts == null:
		return
	var i: int = _index_of.get(_anchor, -1)
	_phone_acts.visible = i >= 0 and _sel.has(_anchor)
	if not _phone_acts.visible:
		return
	var hand := int(_kind[i]) == _hand_code
	var hidden := (_flags[i] & FLAG_HIDDEN) != 0
	_phone_acts_name.text = _text[i] if _text[i] != "" else "(unnamed)"
	var line := _phone_acts.get_child(1)
	(line.get_node("LmActHide") as Button).text = "Show" if hidden else "Hide"
	(line.get_node("LmActReset") as Button).visible = not hand
	(line.get_node("LmActReset") as Button).disabled = (_flags[i] & FLAG_EDITED) == 0
	(line.get_node("LmActDelete") as Button).visible = hand

## A verb of the phone's action line, on the anchor row.
func _on_phone_verb(verb: String) -> void:
	var i: int = _index_of.get(_anchor, -1)
	if i < 0:
		return
	var key := _keys[i]
	match verb:
		"locate":
			locate(key, false)
		"edit":
			locate(key, true)
		"hide":
			_hide(PackedStringArray([key]), (_flags[i] & FLAG_HIDDEN) == 0)
		"reset":
			_reset(PackedStringArray([key]))
		"delete":
			_confirm_delete(PackedStringArray([key]))

## D10: the list from the keyboard while the window has focus and no text field holds it (`handle_list_key`). Never acts
## while the search field is being typed in, or while the Style tab is showing on the tablet and phone. `_input`, not
## `_unhandled_key_input`: with no control focused, the GUI's own focus navigation takes the first arrow key to focus a
## control, so the first Down never reached the list (measured, `tools/lm36_drive.gd` K3: Down twice moved one row).
func _input(ev: InputEvent) -> void:
	var k := ev as InputEventKey
	if k == null or not k.pressed or not visible or (_tabbed and _tab != "list"):
		return
	var f := gui_get_focus_owner()
	if f is OptionButton or f is HSlider:
		return
	if f is LineEdit or f is TextEdit:
		return
	if handle_list_key(k):
		set_input_as_handled()

## `_unhandled_key_input`'s body: Up and Down move the selection one row (Shift extends it), Home and End jump to the first
## and last row, Space toggles the anchor row, Enter locates it (Shift+Enter edits it), Ctrl+A selects every row shown, H
## hides the selection (or shows it, when every selected row is hidden). A group header is stepped over. True when the key
## was the list's.
func handle_list_key(k: InputEventKey) -> bool:
	var rows := PackedInt32Array()   ## flat indices of the rows (headers skipped), in list order
	for j in _flat.size():
		if _flat[j] is int:
			rows.append(j)
	if rows.is_empty():
		return false
	var at := -1
	for r in rows.size():
		if _keys[int(_flat[rows[r]])] == _anchor:
			at = r
			break
	match k.keycode:
		KEY_UP, KEY_DOWN, KEY_HOME, KEY_END:
			var to: int
			match k.keycode:
				KEY_UP: to = maxi(at - 1, 0) if at >= 0 else 0
				KEY_DOWN: to = mini(at + 1, rows.size() - 1)
				KEY_HOME: to = 0
				_: to = rows.size() - 1
			var key := _keys[int(_flat[rows[to]])]
			if not (k.shift_pressed and at >= 0):
				_sel.clear()
			_sel[key] = true
			_anchor = key
			scroll_to_key(key)
			_after_selection()
			return true
		KEY_SPACE:
			if at >= 0:
				_toggle(_anchor)
				_after_selection()
				return true
		KEY_ENTER, KEY_KP_ENTER:
			if at >= 0:
				locate(_anchor, k.shift_pressed)
				return true
		KEY_A:
			if k.ctrl_pressed or k.meta_pressed:
				for i in _visible_rows():
					_sel[_keys[i]] = true
				_after_selection()
				return true
		KEY_H:
			if not _sel.is_empty():
				var any_shown := false
				for key in _sel.keys():
					var i: int = _index_of.get(key, -1)
					if i >= 0 and (_flags[i] & FLAG_HIDDEN) == 0:
						any_shown = true
				_hide(_selected_keys(), any_shown)
				return true
	return false

# ---------------------------------------------------------------------------- style column (LM-3, LM-5, LM-6)

## The Style column (the mockup's `.stylecol`): Style for (the scope), Type (font, size, colour, halo, case, spacing,
## italic, the two resets) and Placement (the category's grid place, line offset, other places, lock, and the disabled
## wrapping row). A third column 330 px wide on the desktop, the Style tab on the tablet and phone. Every control reads the
## engine (`_sync_style`) and writes it; nothing is held here but the scope.
func _build_style(parent: Control) -> void:
	var sc := ScrollContainer.new()
	sc.name = "LmStyleScroll"
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	sc.size_flags_vertical = Control.SIZE_EXPAND_FILL
	if _tabbed:
		sc.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	else:
		sc.custom_minimum_size.x = 330
	parent.add_child(sc)
	_style_side = sc
	var col := VBoxContainer.new()
	col.name = "LmStyle"
	col.add_theme_constant_override("separation", 0)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(col)
	var scope := _sect(col, "Style for")
	var ob := OptionButton.new()
	ob.name = "LmScope"
	ob.add_item("All labels")
	for s in SCOPES.slice(1):
		ob.add_item(String(KIND_NAMES.get(s, s)))
	ob.selected = 0
	if _tabbed:
		ob.custom_minimum_size.y = 44.0
	ob.item_selected.connect(func(i: int) -> void:
		_scope = SCOPES[i]
		_sync_style())
	scope.add_child(ob)
	_sw["scope"] = ob
	_sw["scope_hint"] = _hint(scope, "LmScopeHint")
	var ty := _sect(col, "Type")
	_sw["font"] = DccWidgets.choice(ty, "Font", ["Default"], 0, func(i: int) -> void:
		var fonts: Array = Array(_style_state.get("fonts", PackedStringArray()))
		_style_write("font", null if i == 0 else String(fonts[i - 1])))
	(_sw["font"] as OptionButton).name = "LmFont"
	_sw["size"] = _style_slider(ty, "Size", 8.0, 34.0, 1.0, "size", "LmSize")
	var crow := HBoxContainer.new()
	crow.add_theme_constant_override("separation", 8)
	ty.add_child(crow)
	crow.add_child(DccTheme.label("Colour", "text_secondary", DccTheme.FS_SMALL))
	crow.add_child(DccTheme.spacer())
	var pick := ColorPickerButton.new()
	pick.name = "LmColor"
	pick.edit_alpha = false
	pick.custom_minimum_size = Vector2(64.0, 44.0 if _tabbed else 24.0)
	pick.popup_closed.connect(func() -> void: _style_write("color", "#" + pick.color.to_html(false)))
	crow.add_child(pick)
	_sw["color"] = pick
	_sw["halo"] = _style_slider(ty, "Halo", 0.0, 4.0, 0.1, "halo", "LmHalo")
	_sw["case"] = DccWidgets.choice(ty, "Case", CASE_LABELS, 0, func(i: int) -> void:
		_style_write("case", null if i == 0 else CASE_VALUES[i]))
	(_sw["case"] as OptionButton).name = "LmCase"
	_sw["tracking"] = _style_slider(ty, "Spacing", 0.0, 0.4, 0.01, "tracking", "LmSpacing")
	var it := _check(ty, "Italic", false, func(on: bool) -> void: _style_write("italic", on))
	it.name = "LmItalic"
	_sw["italic"] = it
	_sw["cascade"] = _hint(ty, "LmCascadeHint")
	var rr := HFlowContainer.new()
	rr.add_theme_constant_override("h_separation", 6)
	ty.add_child(rr)
	var r1 := DccWidgets.action(rr, "Reset this scope", func() -> void:
		if _bridge.label_style_reset(_scope):
			_say("Style reset for %s. Undo brings it back." % _scope_name())
		_redraw_map()
		_sync_style())
	r1.name = "LmResetScope"
	var r2 := DccWidgets.action(rr, "Reset all styles", func() -> void:
		DccWidgets.confirm(self, "Reset all label styles", "Every category and All labels go back to the shipped style, and the class dials to their defaults. Placements and locks are kept. Undo brings the styles back as one step.", "Reset all",
			func() -> void: reset_all_styles_now()))
	r2.name = "LmResetAll"
	var pl := _sect(col, "Placement")
	_sw["place_sect"] = pl.get_parent()
	var point := VBoxContainer.new()
	point.name = "LmPointPlace"
	point.add_theme_constant_override("separation", 4)
	pl.add_child(point)
	_hint(point, "", "Where the name stands beside its mark. The automatic order follows if the chosen place is taken.")
	var grid := GridContainer.new()
	grid.name = "LmPlaceGrid"
	grid.columns = 3
	grid.add_theme_constant_override("h_separation", 4)
	grid.add_theme_constant_override("v_separation", 4)
	point.add_child(grid)
	for pos in GRID:
		var gb := _small_button(grid, String(GRID_GLYPHS[pos]), func() -> void: _place_write("pos", pos))
		gb.name = "LmPos_" + pos
		gb.toggle_mode = true
		gb.custom_minimum_size = Vector2(44.0, 44.0) if _tabbed else Vector2(40.0, 26.0)
	var auto := _small_button(point, "Automatic", func() -> void: _place_write("pos", "auto"))
	auto.name = "LmPosAuto"
	auto.toggle_mode = true
	_sw["point"] = point
	var line := VBoxContainer.new()
	line.name = "LmLinePlace"
	line.add_theme_constant_override("separation", 4)
	pl.add_child(line)
	_sw["off"] = DccWidgets.slider(line, "Offset", -1.5, 1.5, 0.05, 0.0, " em",
		func(v: float) -> void:
			if not _style_binding:
				_bridge.annotation_stream_begin()
				_place_write("off", v),
		"Above (positive) or below (negative) the line, in the label's own font size.",
		func() -> void: _bridge.annotation_stream_end())
	(_sw["off"]["slider"] as HSlider).name = "LmOffset"
	var oth := _check(line, "Try other places along the line", false, func(on: bool) -> void: _place_write("other", on))
	oth.name = "LmOther"
	_sw["other"] = oth
	_sw["line"] = line
	var lock := _check(pl, "Lock this category's placements", false, _lock_write)
	lock.name = "LmLock"
	_sw["lock"] = lock
	_sw["lock_hint"] = _hint(pl, "LmLockHint")
	var wrap := _check(pl, "Wrap long names onto two lines (later)", false, func(_on: bool) -> void: pass)
	wrap.name = "LmWrap"
	wrap.disabled = true
	wrap.tooltip_text = "LM-7, a later milestone: not built yet."

## "Reset all styles" once confirmed (the confirm's answer; a probe calls it after pressing the confirm's button).
func reset_all_styles_now() -> void:
	if _bridge.label_style_reset("all"):
		_say("Every label style reset. Undo brings them back.")
	_redraw_map()
	_sync_style()

## A faint wrapped hint line in the style column; returns it.
func _hint(parent: Control, node_name: String, text: String = "") -> Label:
	var l := DccTheme.label(text, "text_faint", DccTheme.FS_SMALL)
	if node_name != "":
		l.name = node_name
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size.x = 120
	parent.add_child(l)
	return l

## A style slider: every sample writes the engine inside one gesture (`annotation_stream_begin` before the first sample,
## `_end` on release; begin is harmless when one is open), so a drag is one undo step.
func _style_slider(parent: Control, text: String, lo: float, hi: float, step: float, field: String, node_name: String) -> Dictionary:
	var d := DccWidgets.slider(parent, text, lo, hi, step, lo, "",
		func(v: float) -> void:
			if not _style_binding:
				_bridge.annotation_stream_begin()
				_style_write(field, v),
		"", func() -> void: _bridge.annotation_stream_end())
	(d["slider"] as HSlider).name = node_name
	return d

## The scope's display name for the status line.
func _scope_name() -> String:
	return "all labels" if _scope == "global" else String(KIND_NAMES.get(_scope, _scope)).to_lower() + " labels"

## Writes one style field of the current scope (`null` inherits again); says a refusal in the status line.
func _style_write(field: String, value: Variant) -> void:
	if _style_binding:
		return
	var r := _bridge.label_style_set(_scope, field, value)
	if not bool(r.get("ok", false)):
		_say(String(r.get("reason", "That style was refused.")), "warn")
	elif bool(r.get("changed", false)):
		_say("%s: %s set. Undo takes it back." % [_scope_name().capitalize(), field])
	_redraw_map()

## Writes one placement field of the current category.
func _place_write(field: String, value: Variant) -> void:
	if _style_binding or _scope == "global":
		return
	var r := _bridge.label_place_set(_scope, field, value)
	if not bool(r.get("ok", false)):
		_say(String(r.get("reason", "That placement was refused.")), "warn")
	_redraw_map()
	_sync_style()

## Lock (or unlock) the current category: records where each of its labels is drawn now, as the map answers it
## (`MapOverlay.label_draw_state`, the box's centre in grid cells); a label not drawn at this view is left automatic, and
## the status line says how many were locked.
func _lock_write(on: bool) -> void:
	if _style_binding or _scope == "global":
		return
	var pts := {}
	var skipped := 0
	if on:
		var code := _kind_keys.find(_scope)
		var ov = _host.viewport.overlay if _host.viewport != null else null
		for i in _keys.size():
			if int(_kind[i]) != code:
				continue
			var st: Dictionary = ov.label_draw_state(_keys[i]) if ov != null else {}
			if bool(st.get("drawn", false)) and st.get("box") is Rect2:
				pts[_keys[i]] = (st["box"] as Rect2).get_center()
			else:
				skipped += 1
	var n := _bridge.label_lock_set(_scope, on, pts)
	if on:
		_say("Locked %d %s where they are drawn now%s. Undo unlocks." % [n, _scope_name(), "" if skipped == 0 else "; %d not drawn at this view stay automatic" % skipped])
	else:
		_say("Unlocked %s: they are placed automatically again." % _scope_name())
	_redraw_map()
	_sync_style()

## Re-reads the engine's style state and shows the current scope's values in force, which fields this scope sets itself
## (the cascade hint), and the placement section for the category's kind (grid for point labels, offset and other places
## for line labels, Lock for every category, nothing for All labels). Never writes.
func _sync_style() -> void:
	if _sw.is_empty():
		return
	_style_state = _bridge.label_style_state()
	var ok := not _style_state.is_empty()
	_style_side.modulate.a = 1.0 if ok else 0.5
	if not ok:
		(_sw["scope_hint"] as Label).text = "Style is unavailable until a world is open."
		return
	_style_binding = true
	var eff: Dictionary = (_style_state["effective"] as Dictionary).get(_scope, {})
	var own: Dictionary = _style_state["global"] if _scope == "global" else (_style_state["kinds"] as Dictionary).get(_scope, {})
	var fonts: Array = Array(_style_state.get("fonts", PackedStringArray()))
	var fo: OptionButton = _sw["font"]
	if fo.item_count != fonts.size() + 1:
		fo.clear()
		fo.add_item("Default")
		for f in fonts:
			fo.add_item(String(f))
	fo.selected = fonts.find(String(eff.get("font", ""))) + 1
	for f in ["size", "halo", "tracking"]:
		(_sw[f]["slider"] as HSlider).set_value_no_signal(float(eff.get(f, 0.0)))
		(_sw[f]["readout"] as Label).text = _sw[f]["format"].call(float(eff.get(f, 0.0)))
	(_sw["color"] as ColorPickerButton).color = Color(String(eff.get("color", "#f0e4c8")))
	(_sw["case"] as OptionButton).selected = maxi(CASE_VALUES.find(String(eff.get("case", ""))), 0)
	(_sw["italic"] as CheckBox).set_pressed_no_signal(bool(eff.get("italic", false)))
	(_sw["scope"] as OptionButton).selected = SCOPES.find(_scope)
	var hint := "The %s; its own values win over All labels, and a label's own edit wins over both." % _scope_name()
	if _scope == "global":
		hint = "Every label, under each category's own style."
	elif _scope == "range":
		hint = "Mountain range names have their own style: larger, spaced capitals with a halo, so they read on snow and rock."
	(_sw["scope_hint"] as Label).text = hint
	var set_names := PackedStringArray()
	for x in own.keys():
		set_names.append(String(x))
	(_sw["cascade"] as Label).text = ("Set here: " + ", ".join(set_names)) if not set_names.is_empty() else "Nothing set here: every value is inherited."
	(_sw["place_sect"] as Control).visible = _scope != "global"
	(_sw["point"] as Control).visible = POINT_KINDS.has(_scope)
	(_sw["line"] as Control).visible = LINE_KINDS.has(_scope)
	if _scope != "global":
		var pl: Dictionary = (_style_state["place"] as Dictionary).get(_scope, {})
		var pos := String(pl.get("pos", "auto"))
		var grid: Control = (_sw["point"] as Control).get_node("LmPlaceGrid")
		for g in GRID:
			(grid.get_node("LmPos_" + g) as Button).set_pressed_no_signal(pos == g)
		((_sw["point"] as Control).get_node("LmPosAuto") as Button).set_pressed_no_signal(pos == "auto")
		(_sw["off"]["slider"] as HSlider).set_value_no_signal(float(pl.get("off", 0.0)))
		(_sw["off"]["readout"] as Label).text = _sw["off"]["format"].call(float(pl.get("off", 0.0)))
		(_sw["other"] as CheckBox).set_pressed_no_signal(bool(pl.get("other", false)))
		var locked := bool(pl.get("lock", false))
		(_sw["lock"] as CheckBox).set_pressed_no_signal(locked)
		var n := int((_style_state["locked_n"] as Dictionary).get(_scope, 0))
		(_sw["lock_hint"] as Label).text = ("%d locked: they stay where they were drawn when you locked them." % n) if locked \
			else "Keeps where each label of this category is drawn now; regenerating stops moving them."
	_style_binding = false

## LM-4 window contract (`window_represent.gd`): what a form swap carries to the rebuilt window: open, tab, scroll,
## filters, grouping, sort, selection (as keys) and the style scope.
func represent_capture() -> Dictionary:
	return {"open": visible, "tab": _tab, "scroll": WindowRepresent.scroll_value(_scroll) if _scroll != null else 0,
		"query": _query, "group": _group, "sort": _sort, "types_off": _types_off.duplicate(), "facs_off": _facs_off.duplicate(),
		"show_hidden": _show_hidden, "only_edited": _only_edited, "only_hand": _only_hand, "sel": _sel.keys(), "anchor": _anchor,
		"scope": _scope}

## The other half, on the window built for the new form: the view is put back, then the window opens on its tab if it was
## open. A coroutine: the scroll waits for the new layout.
func represent_restore(bag: Dictionary) -> void:
	_query = String(bag.get("query", ""))
	_search.text = _query
	_group = String(bag.get("group", "type"))
	_sort = String(bag.get("sort", "name"))
	_types_off = bag.get("types_off", {})
	_facs_off = bag.get("facs_off", {})
	_show_hidden = bool(bag.get("show_hidden", true))
	_only_edited = bool(bag.get("only_edited", false))
	_only_hand = bool(bag.get("only_hand", false))
	_show_hidden_cb.set_pressed_no_signal(_show_hidden)
	_only_edited_cb.set_pressed_no_signal(_only_edited)
	_only_hand_cb.set_pressed_no_signal(_only_hand)
	_sel = {}
	for k in bag.get("sel", []):
		_sel[String(k)] = true
	_anchor = String(bag.get("anchor", ""))
	_scope = String(bag.get("scope", "global")) if SCOPES.has(String(bag.get("scope", ""))) else "global"
	_tab = String(bag.get("tab", "list"))
	if bool(bag.get("open", false)):
		open(_tab)
		_set_tab(_tab)
		await WindowRepresent.restore_scroll(_scroll, int(bag.get("scroll", 0)))

# ---------------------------------------------------------------------------- input

## A press on a row: a plain click selects it alone and remembers it as the shift anchor; Ctrl (Cmd) toggles it; Shift
## extends from the anchor over the rows as listed. A press on a group header collapses or expands the group.
func _on_slot_input(slot: Control, ev: InputEvent) -> void:
	var mb := ev as InputEventMouseButton
	if mb == null or not mb.pressed or mb.button_index != MOUSE_BUTTON_LEFT:
		return
	var fi: int = slot.get_meta("flat", -1)
	if fi < 0 or fi >= _flat.size():
		return
	## A press on the row's own select box belongs to the box (`_on_row_check` toggles). On the touch forms the same press
	## also reached this handler first, which selected the row alone, and the box then toggled it off: a tick selected
	## nothing and a second row could never be added (measured, `tools/lm36_drive.gd` T8: 0 selected on the tablet and the
	## phone, 2 on the desktop, 2026-12-08). Never act on a press the box covers.
	var box := slot.get_node_or_null("Row/Select") as Control
	if box != null and box.is_visible_in_tree() and Rect2(box.global_position - slot.global_position, box.size).has_point(mb.position):
		return
	slot.accept_event()
	var e = _flat[fi]
	if e is Dictionary:
		var gk: String = e["gk"]
		if _collapsed.has(gk):
			_collapsed.erase(gk)
		else:
			_collapsed[gk] = true
		_rebuild_view()
		return
	var key := _keys[int(e)]
	## D10: a press in the list gives the keyboard to the list: whatever held focus (the search field, a style dropdown)
	## lets it go, or the first arrow key would go to that control (measured, `tools/lm36_drive.gd` K3).
	var fo := gui_get_focus_owner()
	if fo != null:
		fo.release_focus()
	if mb.shift_pressed and _anchor != "" and _index_of.has(_anchor):
		_extend_to(fi)
	elif mb.ctrl_pressed or mb.meta_pressed:
		_toggle(key)
	else:
		_sel.clear()
		_sel[key] = true
		_anchor = key
	_after_selection()

## The row's select box toggles its row (as a Ctrl-click does) and makes it the anchor.
func _on_row_check(slot: Control) -> void:
	var fi: int = slot.get_meta("flat", -1)
	if fi < 0 or not (_flat[fi] is int):
		return
	_toggle(_keys[int(_flat[fi])])
	_after_selection()

## Adds or removes `key` from the selection and makes it the anchor.
func _toggle(key: String) -> void:
	if _sel.has(key):
		_sel.erase(key)
	else:
		_sel[key] = true
	_anchor = key

## Selects every row listed between the anchor and flat entry `fi`, inclusive (headers skipped).
func _extend_to(fi: int) -> void:
	var a := -1
	for j in _flat.size():
		if _flat[j] is int and _keys[int(_flat[j])] == _anchor:
			a = j
			break
	if a < 0:
		return
	for j in range(mini(a, fi), maxi(a, fi) + 1):
		if _flat[j] is int:
			_sel[_keys[int(_flat[j])]] = true

## The group header's select box: selects the whole group, or clears it when every row of it is selected.
func _on_group_select(slot: Control) -> void:
	var fi: int = slot.get_meta("flat", -1)
	if fi < 0 or not (_flat[fi] is Dictionary):
		return
	var rows: PackedInt32Array = _flat[fi]["rows"]
	var all := true
	for i in rows:
		if not _sel.has(_keys[i]):
			all = false
			break
	for i in rows:
		if all:
			_sel.erase(_keys[i])
		else:
			_sel[_keys[i]] = true
	_after_selection()

## A row verb: Locate, Edit, Hide (Show), Reset or Delete on that row alone.
func _on_verb(slot: Control, verb: String) -> void:
	var fi: int = slot.get_meta("flat", -1)
	if fi < 0 or not (_flat[fi] is int):
		return
	var i: int = _flat[fi]
	var key := _keys[i]
	match verb:
		"locate":
			locate(key, false)
		"edit":
			locate(key, true)
		"hide":
			_hide(PackedStringArray([key]), (_flags[i] & FLAG_HIDDEN) == 0)
		"reset":
			_reset(PackedStringArray([key]))
		"delete":
			_confirm_delete(PackedStringArray([key]))

# ---------------------------------------------------------------------------- verbs

## Hide (`hidden` true) or Show the rows `keys`: one engine call, one undo step, whatever the count (scope 4.3).
func _hide(keys: PackedStringArray, hidden: bool) -> void:
	if keys.is_empty():
		return
	var n := _bridge.label_manager_hide(keys, hidden)
	_redraw_map()
	refresh()
	if keys.size() == 1:
		var i: int = _index_of.get(keys[0], -1)
		var name_text := _text[i] if i >= 0 else ""
		var gen := i >= 0 and int(_kind[i]) != _hand_code
		_say(("Hidden: %s%s" % [name_text, " (a generated label stays listed so it can come back)" if gen else ""]) if hidden else "Shown: %s" % name_text)
	else:
		_say("%s %d labels as one step." % ["Hid" if hidden else "Showed", n])

## Reset the generated rows among `keys` (drop their overrides): one undo step. Hand rows are not touched.
func _reset(keys: PackedStringArray) -> void:
	if keys.is_empty():
		return
	var n := _bridge.label_manager_reset(keys)
	_redraw_map()
	refresh()
	if keys.size() == 1 and n == 1:
		var i: int = _index_of.get(keys[0], -1)
		_say("Reset: \"%s\" is where the generator puts it again." % (_text[i] if i >= 0 else ""))
	else:
		_say("Reset %d generated label%s as one step." % [n, "" if n == 1 else "s"])

## Asks before deleting the hand-placed rows among `keys` (the confirm names any generated rows it will leave), then
## deletes them as one undo step and clears the selection.
func _confirm_delete(keys: PackedStringArray) -> void:
	var hand := PackedStringArray()
	for k in keys:
		var i: int = _index_of.get(k, -1)
		if i >= 0 and int(_kind[i]) == _hand_code:
			hand.append(k)
	if hand.is_empty():
		_say("Nothing to delete: only hand-placed labels can be deleted. Hide or reset a generated one.", "warn")
		return
	var skip := keys.size() - hand.size()
	var text: String
	if hand.size() == 1:
		text = "Delete \"%s\"? This removes it from the map; Undo brings it back." % _text[int(_index_of[hand[0]])]
	else:
		text = "Delete %d hand-placed labels? Undo brings them back as one step." % hand.size()
	if skip > 0:
		text += " The %d generated label%s in the selection %s left alone: use Hide or Reset for them." % [skip, "" if skip == 1 else "s", "is" if skip == 1 else "are"]
	DccWidgets.confirm(self, "Delete hand-placed label" + ("" if hand.size() == 1 else "s"), text, "Delete",
		func() -> void: delete_now(keys))

## Deletes the hand-placed rows among `keys` without asking (the confirm's answer; a probe calls it after pressing the
## confirm's button). One undo step; the selection is cleared, since every hand index after a delete may have moved.
func delete_now(keys: PackedStringArray) -> Dictionary:
	var r := _bridge.label_manager_delete(keys)
	_redraw_map()
	_sel.clear()
	_anchor = ""
	refresh()
	var d := int(r.get("deleted", 0))
	var s := int(r.get("skipped", 0))
	_say("Deleted %d hand-placed label%s as one step.%s" % [d, "" if d == 1 else "s",
		(" %d generated label%s left alone." % [s, "" if s == 1 else "s"]) if s > 0 else ""])
	return r

## Locate (`edit` false) or Edit (`edit` true) the row `key` (scope 4.3, Q13): hands the label to the Label tool
## (`CartographyWorkspace.select_label_for_manager`), which selects it (the glow) and, for Edit, opens its form; Edit
## first switches the shell to CARTO ▸ Labels, where that form is (the verifier's defect D4: from WORLD the form was
## never on screen). Then it shows the name on the map (`_seek`): the view goes to the zoom that draws it and the name
## stands in the part of the map this window leaves free. On the desktop, a window that leaves too little of the map
## free, or would still cover the name, docks itself to the lower half of the map, or the upper half when the name
## cannot be brought into the other (`_dock`; defect D3: the 1180 x 760 window covered every target). A hidden row is
## only centred and the status line says it is hidden. The status line says what happened, including a name no zoom
## draws. The tablet and phone forms (LM-4) are not built: there the name is centred in the map as before.
func locate(key: String, edit: bool) -> void:
	var i: int = _index_of.get(key, -1)
	if i < 0 or _host.viewport == null:
		return
	var ws = _carto_workspace()
	if ws == null:
		_say("Not done: the map's label tools are not built yet.", "warn")
		return
	if edit:
		_host.select_domain_category(ws.domain_id, "Labels")
	## False only when the shell refused the switch (Session mode hides CARTO): the status line then says where the form is.
	var form_shown: bool = _host.active_domain() == ws.domain_id
	_host.arm_tool("label")
	ws.select_label_for_manager(key, edit)
	var vp: ViewportHost = _host.viewport
	var anchor := Vector2(_x[i], _y[i])
	if _kind_keys[int(_kind[i])] == "river":
		## A river's row stands at its mouth; its name is laid somewhere along its course. Start at the middle point of
		## the course so the map lays this river's name (it lays the rivers whose run meets the view), then `_seek`
		## follows the name to where it is laid.
		for r in vp.overlay.get("_river_label_rows"):
			var pts: PackedVector2Array = (r as Dictionary).get("points", PackedVector2Array())
			if String((r as Dictionary).get("key", "")) == key and not pts.is_empty():
				anchor = pts[pts.size() / 2]
				break
	var hidden := (_flags[i] & FLAG_HIDDEN) != 0
	var desktop := ContextWindow.applies(_host)
	var pane := vp.get_global_rect()
	var st := {}
	var clear := false
	var sought := false
	var steps := 0
	last_locate_steps = 0
	## The window where it is, then docked to the lower half of the map, then to the upper half: the first that leaves
	## the name clear of the window wins. Off the desktop only the first, with the whole map as the free part. Edit on a
	## screen where the window cannot stand beside the left dock tries the upper half first: the label's form is scrolled
	## to the lower part of that dock (`CartographyWorkspace._rebuild_label_panel`), which a window over the lower half
	## would cover (measured at UI scale 1.5, `tools/lm_fix_drive.gd` E5).
	var docks := ["bottom", "top"]
	if edit and pane.position.x + float(min_size.x) > get_parent().get_viewport().get_visible_rect().size.x:
		docks = ["top", "bottom"]
	for mode in ((["keep"] + docks) if desktop else ["keep"]):
		if mode != "keep":
			_dock(mode == "top", pane)
		var free := _free_part(pane) if desktop else pane
		if desktop and (free.size.x < LOCATE_FREE_MIN.x or free.size.y < LOCATE_FREE_MIN.y):
			continue
		sought = true
		st = _show_at(key, anchor, free.get_center() - pane.position, hidden)
		steps += last_locate_steps
		var target := _target_rect(st, anchor, pane)
		clear = not desktop or not _frame_rect().grow(LOCATE_CLEAR_PX).intersects(target) 			or (mode != "keep" and _dock_short_of(mode == "top", target))
		if clear:
			break
	if not sought:
		## A map too small to leave `LOCATE_FREE_MIN` beside the window in any of the three: the name is still brought
		## to the map's centre at its zoom, and the status line says the window covers it.
		st = _show_at(key, anchor, pane.size * 0.5, hidden)
		steps += last_locate_steps
	## Over every placement tried: a second placement starts from the zoom the first one found.
	last_locate_steps = steps
	_bind()
	var name_text := _text[i]
	var tail := "" if clear else " This window covers it: move the window to see it."
	if hidden:
		_say("Located \"%s\": it is hidden, so it is not drawn. Show it to see it on the map.%s" % [name_text, tail])
	elif bool(st.get("off", false)):
		_say("Located \"%s\": its layer is switched off on the map, so the name is not drawn.%s" % [name_text, tail], "warn")
	elif not st.is_empty() and not bool(st.get("drawn", false)):
		_say("Located \"%s\": no zoom tried draws its name (other names take its place); the view is on its spot.%s" % [name_text, tail], "warn")
	elif edit and form_shown:
		_say("Edit: the Label tool holds \"%s\"; its form is open in the CARTO dock's Labels category.%s" % [name_text, tail])
	elif edit:
		_say("Edit: the Label tool holds \"%s\"; its form is in the CARTO dock's Labels category, which this mode hides.%s" % [name_text, tail], "warn")
	else:
		_say("Located \"%s\" and selected it with the Label tool.%s" % [name_text, tail])

## One placement of `locate`: a hidden row's spot `anchor` is put at `at_view` (nothing to look for: it is not drawn at
## any zoom), any other row is sought (`_seek`). Returns `_seek`'s answer, `{}` for a hidden row.
func _show_at(key: String, anchor: Vector2, at_view: Vector2, hidden: bool) -> Dictionary:
	if hidden:
		_host.viewport.move_view_to(anchor.x - 0.5, anchor.y - 0.5, at_view)
		return {}
	return _seek(key, anchor, at_view)

## Brings the name `key` to where the map draws it (scope 4.3 and Q13; the verifier's defects D1 and D2), with the name
## at `at_view` (the map node's own coordinates). If the map draws the name at the zoom the view is at, the zoom is not
## touched (Q13: never lower a zoom that shows the name). Otherwise it looks for the nearest zoom that draws it, one
## navpad step at a time (`ViewportHost.ZOOM_BUTTON_STEP`, so the result is a zoom the + and - buttons reach), to the
## end of the zoom range each way (`LOCATE_MAX_STEPS` is only a guard): first the way the map points (out when the name only draws further out: a continent's
## name fades as the view closes in, so a Locate that follows a deep one must come back out; in otherwise), then, from
## the starting zoom again, the other way (a name crowded out at every closer zoom draws further out). It stops at the
## first zoom that draws the name, so the result is the least change from where the view was; each direction ends early
## at the end of the zoom range, and the way in ends when the map says the name only draws further out. When no zoom
## tried draws it, the zoom is put back where it was with `anchor` at `at_view`. Returns the map's last answer: `{}` for
## a row the map holds no generated name for (a hand-placed label: always drawn, at its anchor), else
## `{drawn, box?, off?}`. Sets `last_locate_steps`. Never edits or selects anything.
func _seek(key: String, anchor: Vector2, at_view: Vector2) -> Dictionary:
	var vp: ViewportHost = _host.viewport
	var z0 := vp.zoom()
	last_locate_steps = 0
	var st := _settle_on(key, anchor, at_view)
	if st.is_empty() or bool(st.get("off", false)) or bool(st.get("drawn", false)):
		return st
	var first := -1 if bool(st.get("too_close", false)) else 1
	for dir in [first, -first]:
		for n in range(1, LOCATE_MAX_STEPS + 1):
			var z := vp.zoom()
			vp.zoom_step(ViewportHost.ZOOM_BUTTON_STEP if dir > 0 else 1.0 / ViewportHost.ZOOM_BUTTON_STEP)
			if is_equal_approx(vp.zoom(), z):
				break
			st = _settle_on(key, anchor, at_view)
			if bool(st.get("drawn", false)):
				last_locate_steps = n * dir
				return st
			if dir > 0 and bool(st.get("too_close", false)):
				break
		vp.zoom_step(z0 / vp.zoom())
	return _settle_on(key, anchor, at_view)

## One look at the current zoom for `_seek`: puts `anchor` at `at_view` and asks the map for the name
## (`MapOverlay.label_draw_state`); when it is drawn, what goes to `at_view` is the name's own drawn box (a settlement's
## name stands beside its pin, a river's is laid somewhere along its course, not at the row's anchor), asked again
## after each move because a move can re-place a name, three times at most. A name the move itself un-places (one that
## only just fits) is left where it was last drawn. `move_view_to` centres a cell index (it adds the half cell); a
## label's x and y are already a point, hence the half cell taken off. Returns the map's answer for the view it leaves.
func _settle_on(key: String, anchor: Vector2, at_view: Vector2) -> Dictionary:
	var vp: ViewportHost = _host.viewport
	var at := anchor
	vp.move_view_to(at.x - 0.5, at.y - 0.5, at_view)
	var st: Dictionary = vp.overlay.label_draw_state(key)
	for _turn in 3:
		if not (st.get("box") is Rect2):
			break
		var c := (st["box"] as Rect2).get_center()
		if c.is_equal_approx(at):
			break
		vp.move_view_to(c.x - 0.5, c.y - 0.5, at_view)
		var moved: Dictionary = vp.overlay.label_draw_state(key)
		if not bool(moved.get("drawn", false)):
			vp.move_view_to(at.x - 0.5, at.y - 0.5, at_view)
			return vp.overlay.label_draw_state(key)
		at = c
		st = moved
	return st

## The window with its title bar, in the root's coordinates (an embedded window's `position` is its content's corner; the
## title bar sits `title_height` above it).
func _frame_rect() -> Rect2:
	var th := float(get_theme_constant("title_height"))
	return Rect2(Vector2(position) - Vector2(0, th), Vector2(size) + Vector2(0, th))

## The largest part of the map `pane` (root coordinates) this window leaves free: the whole pane when the window is off
## it, else the widest of the four strips beside the window (kept `LOCATE_CLEAR_PX` off it). May be empty. Pure.
func _free_part(pane: Rect2) -> Rect2:
	var win := _frame_rect().grow(LOCATE_CLEAR_PX)
	if not win.intersects(pane):
		return pane
	var best := Rect2()
	for strip in [Rect2(pane.position, Vector2(win.position.x - pane.position.x, pane.size.y)),
			Rect2(Vector2(win.end.x, pane.position.y), Vector2(pane.end.x - win.end.x, pane.size.y)),
			Rect2(pane.position, Vector2(pane.size.x, win.position.y - pane.position.y)),
			Rect2(Vector2(pane.position.x, win.end.y), Vector2(pane.size.x, pane.end.y - win.end.y))]:
		var r: Rect2 = strip
		if r.size.x > 0.0 and r.size.y > 0.0 and r.get_area() > best.get_area():
			best = r
	return best

## Where the located name is on screen, in the root's coordinates: the box the map draws it in (`st["box"]`, grid cells),
## or a point at `anchor` when the map gave none (a hand-placed or hidden label, a name not drawn).
func _target_rect(st: Dictionary, anchor: Vector2, pane: Rect2) -> Rect2:
	var vp: ViewportHost = _host.viewport
	if not (st.get("box") is Rect2):
		return Rect2(pane.position + vp.grid_to_view(anchor.x, anchor.y), Vector2.ZERO)
	var b: Rect2 = st["box"]
	var p0 := vp.grid_to_view(b.position.x, b.position.y)
	return Rect2(pane.position + p0, vp.grid_to_view(b.end.x, b.end.y) - p0)

## Docks the window (desktop) so a Locate can show its name: over the lower half of the map `pane`, or its upper half
## with `top`, half the pane tall less the title bar and `LOCATE_CLEAR_PX`, so the other half of the map is free
## whatever the window's width. `min_size` is the floor: on a map shorter than two such windows (UI scale 1.5 on a
## 1600 x 900 screen leaves a 430 px map) the window keeps its edge `LOCATE_CLEAR_PX` from the pane's middle line and
## runs out over the bars below the map, or above it, as far as the screen's edge, rather than over more of the map.
## Its left edge goes to the map's left edge when the window fits beside the left dock (Edit's form is in that dock:
## the verifier's defect D3), else it keeps to the screen's right edge. Remembers the size it had for the next
## `open()`. Changes nothing but this window's rectangle.
func _dock(top: bool, pane: Rect2) -> void:
	if _undocked_size == Vector2i.ZERO:
		_undocked_size = size
	var screen: Vector2 = get_parent().get_viewport().get_visible_rect().size
	var th := float(get_theme_constant("title_height"))
	var h := maxi(int(pane.size.y * 0.5 - th - LOCATE_CLEAR_PX), min_size.y)
	var w := clampi(int(screen.x - pane.position.x), min_size.x, mini(size.x, int(screen.x)))
	var mid := pane.position.y + pane.size.y * 0.5
	## The content's top edge: the frame (title bar and content) starts, or ends, `LOCATE_CLEAR_PX` from the middle line.
	var y := clampf(mid - LOCATE_CLEAR_PX - h, th, pane.position.y + th) if top 		else clampf(mid + LOCATE_CLEAR_PX + th + h, pane.end.y, screen.y) - h
	size = Vector2i(w, h)
	position = Vector2i(int(pane.position.x) if pane.position.x + w <= screen.x else int(screen.x) - w, int(y))

## Shortens the docked window (`_dock`, `top` as there) so that it ends `LOCATE_CLEAR_PX` short of `target` (root
## coordinates), keeping the edge it is docked to. For a name the view cannot bring to the free half's middle: at a
## zoom near the whole map the view has almost no room to pan (`ViewportHost._keep_map_covering`), so a name near the
## map's middle line stays there, under the edge of either half-height dock (measured on seed 490060: "Lake
## Valarccastra" at zoom 1.2, 2.6 px under the lower dock and 10 px under the upper). True when the window now leaves
## `target` clear; false, with the window untouched, when that needs a window under `min_size`.
func _dock_short_of(top: bool, target: Rect2) -> bool:
	var th := float(get_theme_constant("title_height"))
	var fr := _frame_rect()
	var h := int((target.position.y - LOCATE_CLEAR_PX - fr.position.y if top else fr.end.y - target.end.y - LOCATE_CLEAR_PX) - th - 1.0)
	if h < min_size.y or h >= size.y:
		return false
	if not top:
		position = Vector2i(position.x, position.y + size.y - h)
	size = Vector2i(size.x, h)
	return not _frame_rect().grow(LOCATE_CLEAR_PX).intersects(target)

## Re-pulls the map's labels after a verb changed them (`ViewportHost.refresh_annotations`, what every other label editor
## calls): the bridge's `annotations_edited` refreshes this list, not the map. Found by the LM-2 probe: a label hidden here
## stayed drawn (and its rank stayed in the glow's count) until something else refreshed the map.
func _redraw_map() -> void:
	if _host.viewport != null:
		_host.viewport.refresh_annotations()

## The CARTO workspace (the Label tool's owner), or null before the shell built it.
func _carto_workspace():
	for ws in _host.get("_workspaces"):
		if ws is CartographyWorkspace:
			return ws
	return null

## The footer's Undo: the shell's own Undo (the same step Edit ▸ Undo takes), then a re-read.
func _on_undo() -> void:
	var what: String = _host.undo_target_label()
	_host.undo_last()
	refresh()
	_say("Undid: " + what if what != "" else "Nothing to undo.")

## Writes the status line, coloured by a theme token. The only place the window reports a result or a refusal. The line
## clips at the window's width, so its tooltip carries the whole sentence.
func _say(text: String, token: String = "text_dim") -> void:
	_status.text = text
	_status.tooltip_text = text
	_status.add_theme_color_override("font_color", DccTheme.c(token))

## Shows row `key` in the list, selected alone: clears the search and any filter that hides it, opens its group and
## scrolls to it. The context card's "Label manager…" on a label lands here (scope Q1, 4.6). False for a key the world
## does not hold. Changes only the window's view.
func reveal(key: String) -> bool:
	var i: int = _index_of.get(key, -1)
	if i < 0:
		return false
	if not _passes(i):
		_search.text = ""
		_query = ""
		_types_off.clear()
		_facs_off.clear()
		_show_hidden = true
		_only_edited = false
		_only_hand = false
		_show_hidden_cb.set_pressed_no_signal(true)
		_only_edited_cb.set_pressed_no_signal(false)
		_only_hand_cb.set_pressed_no_signal(false)
		_fill_chips()
	_collapsed.clear()
	_all_collapsed = false
	_collapse_btn.text = "Collapse all"
	_sel.clear()
	_sel[key] = true
	_anchor = key
	_rebuild_view()
	return scroll_to_key(key)

## Row count and pool size, for the LM-2 probe: `{rows, flat, pool, visible_slots}`.
func probe_counts() -> Dictionary:
	var vis := 0
	for s in _pool:
		if (s as Control).visible:
			vis += 1
	return {"rows": _keys.size(), "flat": _flat.size(), "pool": _pool.size(), "visible_slots": vis}

## The slot currently bound to row `key`, or null when it is scrolled out of view (the probe clicks its verbs).
func slot_for_key(key: String) -> Control:
	for s in _pool:
		var fi: int = (s as Control).get_meta("flat", -1)
		if (s as Control).visible and fi >= 0 and fi < _flat.size() and _flat[fi] is int and _keys[int(_flat[fi])] == key:
			return s
	return null

## Scrolls the list so row `key` is in view (the probe's "find a row"); false when the filters hide it or its group is
## collapsed.
func scroll_to_key(key: String) -> bool:
	for j in _flat.size():
		if _flat[j] is int and _keys[int(_flat[j])] == key:
			_scroll.scroll_vertical = int(maxf(0.0, j * _row_h - _row_h))
			_bind()
			return true
	return false
