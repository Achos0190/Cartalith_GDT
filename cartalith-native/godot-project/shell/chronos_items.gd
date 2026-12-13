extends VBoxContainer
## The timeline ladder (Ruling GT, 2026-11-22; `design/timeline-designs-2026-11-22/timeline_designs.html` option C, with
## every default of T2-T10; `CHRONOS_TIMELINE_DESIGN.md` s.10 "Ruling GT"). It replaces the chip list of
## `CHRONOS_TIMELINE_DESIGN.md` s.2 (CT-2) at the same two mount points: `app.gd::_build_timeline_expanded` (desktop and
## tablet) and `dcc_shell.gd::_build_phone_sim_strip` (phone). Four levels, each one adding detail:
##
##   L0  a minimal strip: period bands from the vault's `@` lines (centuries when there are none), at most five landmark
##       ticks (the `=` markers, then conflicts, then capitals' foundings), the cursor and one count line.
##   L1  four lanes (Founding, Conflict, Journey, From the vault), a point against a range, a label only where it fits;
##       `Ownership` joins only when a place or faction is selected.
##   L2  a filterable table of every event: a search box and three filter menus (Kind, Source, Faction). On the desktop
##       it is the Context panel's EVENTS tab beside the live map (`RightDock.host_events`); a sheet on the tablet and phone.
##   L3  "Open as document": `WorldGen.timeline_open_document` writes `_cartalith/Consolidated timeline.md` (generated,
##       read-only, `cartalith: generated-timeline`, never over an unmarked file) and the vault editor opens it with a banner.
##
## **It owns no data and no clock.** Every mark is `WorldGen.timeline_items`' answer (the read model, the dedup of a live
## note event and its imported copy into one row, and `ev_kind`/`color` are Rust, with tests); a click or tap calls the
## shell's one year writer `tl_set_year()` / `tl_set_date()`. The vault is **never edited** by anything here but the L3 file.
##
## **Navigation** (Ruling GT): a click or tap climbs a level (an L0 press that hits no landmark, "All N events", a
## pointer's cluster at L1; the phone's finger takes the nearest mark instead); Back, Esc or the chevron steps down one
## (`go_down()`; `DccShell`'s back chain calls it before the
## exit gate); on the phone a vertical swipe on the canvas climbs or descends. The strip rests at L0 on the phone and
## L1 elsewhere, remembered **per device** (`DccSettings.timeline_level`, `[timeline_items] level`); L2 is never a rest
## state. Filters and the L2 search survive a strip rebuild (the strip is rebuilt on every selection change) in statics.
##
## **The badge is passive** (Ruling GE: *"a passive badge, no automatic prompt"*): the vault scan is read-budgeted and
## paged (`WorldGen.timelines_scan`), runs on a timer one page per tick, and only adds a count and a button; the prompt
## opens when the user presses it. `_scan` is static so a strip rebuild does not restart it.

const ChronosPrompt := preload("res://shell/chronos_prompt.gd")
const ChronosLanes := preload("res://shell/chronos_lanes.gd")

## The kinds the ladder asks the read model for. Snapshot and Ownership join only with a selection (below).
const BASE_KINDS := ["Founding", "Conflict", "Journey", "Note", "Imported"]
## The Kind filter's words; `Notes` is the lane the vault's two sources share ("Note" in the menu).
const KIND_WORDS := ["Founding", "Conflict", "Journey", "Note"]
const SOURCE_WORDS := ["Cartalith", "Note (live)", "Imported", "Note + Imported"]
const MONTH_DAYS := [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
## Notes read per scan page and the pause between pages (a labelled judgement: 200 reads is a few
## milliseconds of file I/O; the pause leaves the frames to the UI).
const SCAN_PAGE := 200
const SCAN_PAUSE_SEC := 0.25
## The L2 table's height as a share of the window, floored and capped (a labelled judgement: the table is read beside
## the map, which stays live, so it must not take the screen).
const TABLE_SHARE := 0.34
const TABLE_SHARE_PHONE := 0.24
const TABLE_SHARE_TABLET := 0.22
## One century, in years, for the bands drawn when the vault has no `@` lines (Ruling GT, T8).
const CENTURY := 100

## The vault scan, shared by every instance: `candidates` (accumulated pages), `next` (-1 when covered),
## `done`, and `error` (empty when fine). Reset by `invalidate_scan()`.
static var _scan := {"candidates": [], "next": 0, "done": false, "error": ""}
## Survive a strip rebuild: the level (-1 = not yet read from the device settings), the filters and the cluster.
static var _s_level := -1
static var _s_kinds: Array = []
static var _s_sources: Array = []
static var _s_factions: Array = []
static var _s_search := ""
static var _s_cluster: Array = []
static var _s_filter_open := false
## True while L2 is open in the desktop's Context panel (the EVENTS tab), so a strip rebuild (every records or selection
## change frees this ladder and builds a new one) reopens it there instead of dropping the table from beside the map.
## Session only: L2 is never a rest state on the device (`_remember`).
static var _s_docked := false

var _shell: Node = null
var _compact := false
var level := 1
var _up: Button = null
var _down: Button = null
var _spacer: Control = null
var _count: Label = null
var _badge: Button = null
var _filter_btn: Button = null
var _all_btn: Button = null
var _canvas: Control = null
var _picked: Label = null
var _filters: HFlowContainer = null
var _search: LineEdit = null
var _menus: Dictionary = {}
var _nof: Label = null
var _doc_btn: Button = null
var _cluster_chip: Button = null
var _table: Tree = null
var _note: Label = null
var _sheet: AcceptDialog = null
## The desktop's L2 host: the Context panel's EVENTS tab body (`RightDock.host_events`), or null.
var _docked: Control = null
## The L2 row to bring to the top on the table's next draw (`_on_table_drawn`), or null.
var _scroll_target: TreeItem = null
## The model, rebuilt by `_refresh()`: every non-period item (with `lane`), the periods, and the track.
var _events: Array = []
var _periods: Array = []
var _bands: Array = []
var _landmarks: Array = []
var _shown: Array = []
var _total := 0
var _off := 0
var _last_sel := ""

## Builds the head, the canvas, the filter bar and the table. `compact` is the phone.
func setup(shell: Node, compact: bool) -> VBoxContainer:
	_shell = shell
	_compact = compact
	name = "ChronosItems"
	size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_theme_constant_override("separation", 4)
	level = _initial_level()
	## The head is ONE quiet line, the mockup's count line (`.t-faint`): the counts, "N vault timelines new" as part of
	## that line rather than a badge, then (L1) "All N events ›" and "Filter", and the level chevron at the end. Every
	## control is a flat text button (`DccWidgets.text_button`, which floors the phone's tap target), not an outlined
	## chip: the design's ladder has no chips at L0 or L1. On the phone the line sits UNDER the canvas (design: "tap to
	## expand ⌃", "All 18 events ›" below the lanes).
	var head := HBoxContainer.new()
	head.name = "LadderHead"
	head.add_theme_constant_override("separation", 10)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(head)
	_count = DccTheme.mono_label("", "text_faint", _fs(), 0)
	_count.name = "LadderCount"
	head.add_child(_count)
	_badge = DccWidgets.text_button(head, "", _open_prompt)
	_badge.name = "TimelinesBadge"
	_badge.visible = false
	_spacer = DccTheme.spacer()
	head.add_child(_spacer)
	if _compact:
		head.alignment = BoxContainer.ALIGNMENT_CENTER # the phone's L0 caption is centred under the strip
	_up = DccWidgets.text_button(head, "tap to expand ⌃" if _compact else "⌃", go_up)
	_up.name = "LadderUp"
	_up.tooltip_text = "Show more: lanes, then every event in a table."
	_all_btn = DccWidgets.text_button(head, "", func(): _set_level(2))
	_all_btn.name = "AllEvents"
	_filter_btn = DccWidgets.text_button(head, "Filter", func():
		_s_filter_open = not _s_filter_open
		_sync_visibility())
	_filter_btn.name = "FilterToggle"
	_down = DccWidgets.text_button(head, "⌄", go_down)
	_down.name = "LadderDown"
	_down.tooltip_text = "Step down one level (Back or Esc does the same)."
	for b in [_down, _up, _badge, _all_btn, _filter_btn]:
		(b as Button).add_theme_font_size_override("font_size", _fs())
		(b as Button).add_theme_color_override("font_color", DccTheme.c("text_faint" if b == _badge else "text_dim"))
		(b as Button).custom_minimum_size.y = maxf((b as Button).custom_minimum_size.y, float(ChronosPrompt.tap_h()))
	_canvas = ChronosLanes.new()
	_canvas.phone = shell.is_phone() if shell != null and shell.has_method("is_phone") else compact
	_canvas.touch = _canvas.phone or DccTheme.is_tablet()
	_canvas.short_titles = DccTheme.is_tablet() or _canvas.phone
	_canvas.on_pick = _pick_item
	_canvas.on_cluster = _open_cluster
	_canvas.on_expand = func(): _set_level(1)
	_canvas.on_swipe = func(dir: int):
		if dir < 0:
			go_up()
		else:
			go_down()
	add_child(_canvas)
	_picked = DccTheme.mono_label("", "text_dim", _fs(), 0)
	_picked.name = "LadderPicked"
	_picked.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_picked.visible = false
	add_child(_picked)
	if _compact:
		move_child(head, _picked.get_index()) # the phone: lanes, the tapped title, then the line of actions
	_build_filters()
	_table = Tree.new()
	_table.name = "LadderTable"
	_table.hide_root = true
	_table.column_titles_visible = true
	_table.select_mode = Tree.SELECT_ROW
	_table.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_table.add_theme_font_override("font", DccTheme.mono())
	_table.add_theme_font_size_override("font_size", maxi(10, _fs()))
	# the mockup's table (`.tbl`): faint, left-aligned column titles on no button, a soft rule under every row
	for st in ["title_button_normal", "title_button_hover", "title_button_pressed"]:
		_table.add_theme_stylebox_override(st, DccTheme.empty())
	_table.add_theme_color_override("title_button_color", DccTheme.c("text_faint"))
	_table.add_theme_font_override("title_button_font", DccTheme.mono())
	_table.add_theme_constant_override("draw_guides", 1)
	# A flat list has no tree to indent: with the root hidden every row still stood one `item_margin` (16 px) to the right
	# of its column title, and its rule started there too, so "3021" did not sit under "Year" (2026-12-12 frames against
	# the mockup's `.tbl`, whose cells and titles share one left edge).
	_table.add_theme_constant_override("item_margin", 0)
	_table.add_theme_color_override("guide_color", DccTheme.c("line_soft"))
	_table.add_theme_color_override("font_color", DccTheme.c("text"))
	_table.item_mouse_selected.connect(_on_table_clicked)
	_table.draw.connect(_on_table_drawn, CONNECT_DEFERRED)
	add_child(_table)
	_note = DccTheme.mono_label("", "text_ghost", _fs(), 0)
	_note.name = "LadderNote"
	_note.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_note.visible = false
	add_child(_note)
	move_child(_note, 1)
	_home_filters()
	if _shell != null:
		if _shell.has_signal("timeline_records_changed") and not _shell.timeline_records_changed.is_connected(_on_records_changed):
			_shell.timeline_records_changed.connect(_on_records_changed)
		if _shell.has_signal("timeline_changed") and not _shell.timeline_changed.is_connected(_on_cursor):
			_shell.timeline_changed.connect(_on_cursor)
		# the Ownership and Snapshot lanes follow the selection (they are drawn for a selected place or faction only)
		if _shell.has_signal("selection_changed") and not _shell.selection_changed.is_connected(_on_selection):
			_shell.selection_changed.connect(_on_selection)
	return self

## The strip builds this before it is in the tree, so the first read and the scan wait for `_ready`.
func _ready() -> void:
	if level == 2:
		_sync_sheet() # the desktop's EVENTS tab, reopened after a strip rebuild
	_refresh()
	_start_scan()

## A selection changed: only a change of the *entity* (`settlement:7`, `faction:2`, or none) matters to the lanes, so the
## model is re-read then and not on every hover-following update of the selection signal.
func _on_selection(_sel: Dictionary) -> void:
	if not is_inside_tree():
		return
	var k := _selection_key()
	if k != _last_sel:
		_last_sel = k
		_refresh.call_deferred()

## Lets go of everything outside this node that still points at it: releases the EVENTS tab it may hold in the right dock
## and disconnects from the shell's signals. It must do this, because a rebuilt strip frees this ladder while the shell
## lives on, and a dangling connection would call a freed node.
func _exit_tree() -> void:
	# a rebuilt strip frees this ladder while it holds the EVENTS tab; the dock frees the lent nodes and the new ladder
	# (`_s_docked`) takes the tab again
	if _docked != null:
		_docked = null
		var dock := _right_dock()
		if dock != null:
			dock.release_events(self)
	if _shell != null:
		if _shell.has_signal("selection_changed") and _shell.selection_changed.is_connected(_on_selection):
			_shell.selection_changed.disconnect(_on_selection)
		if _shell.has_signal("timeline_records_changed") and _shell.timeline_records_changed.is_connected(_on_records_changed):
			_shell.timeline_records_changed.disconnect(_on_records_changed)
		if _shell.has_signal("timeline_changed") and _shell.timeline_changed.is_connected(_on_cursor):
			_shell.timeline_changed.disconnect(_on_cursor)

## The engine bridge, or null when the shell has none or it has no world. Callers must treat null as "nothing to read",
## never as an empty timeline.
func _bridge() -> Object:
	if _shell == null or not _shell.has_method("_find_engine_bridge"):
		return null
	var b: Object = _shell._find_engine_bridge()
	if b == null or not bool(b.get("has_world")):
		return null
	return b

## The records changed (a year recorded, an import, a link, an undo, the user's range): re-read on the next idle frame,
## not inside the emit. **Deferred on purpose**: on the phone this ladder is connected to `timeline_records_changed`
## before the shell's own extent-cache drop (`DccShell._tl_ext_drop`, connected on the first `tl_range()` with a world),
## so a read inside the emit took the pre-change track (2026-11-28, the import that "doesn't seem to work").
func _on_records_changed() -> void:
	if is_inside_tree():
		_refresh_live.call_deferred()

## Re-reads the records and restarts the vault scan, but only while this node is in the tree. It is the deferred target
## of the records-changed handler, so it never runs inside the emit.
func _refresh_live() -> void:
	if is_inside_tree():
		_refresh()
		_start_scan()

# -- levels ------------------------------------------------------------------------------------------------

## The remembered level of this device, or the form's default: L0 on the phone, L1 elsewhere (Ruling GT, T4).
func _initial_level() -> int:
	if _s_docked and not _compact and not DccTheme.is_tablet():
		return 2
	if _s_level >= 0:
		return _s_level
	_s_level = clampi(DccSettings.timeline_level(0 if _compact else 1), 0, 1)
	return _s_level

## Persists the level through `DccSettings.set_timeline_level`, clamped to at most 1: L2 is a table opened on demand and
## is never the level a device wakes up in. Skipped when unchanged, so no needless write.
func _remember(l: int) -> void:
	var rest := mini(l, 1)
	if rest == _s_level:
		return
	_s_level = rest
	DccSettings.set_timeline_level(rest)

## Switches the ladder level (clamped to 0..2), remembers it, drops a cluster filter when leaving L2, moves the table
## sheet to match and refreshes.
func _set_level(l: int) -> void:
	level = clampi(l, 0, 2)
	_remember(level)
	if level < 2:
		_s_cluster = []
	_sync_sheet()
	_refresh()

## L2 is not a body under the lanes: the strip's other rows already fill the room under the map (measured windowed:
## inline, the table started at y 867 of 1000 on the tablet and at 677 of 900 on the desktop, its bottom off the window on
## both). The design places it per form: "Desktop: the table opens as a Context-panel tab beside the map, which stays
## live" (`RightDock.host_events`, the EVENTS tab); "Tablet: a 520 dp sheet"; the phone's sheet. Where the desktop has no
## Context panel to lend (none built), it falls back to the sheet.

## Opens or closes L2's host to match `level`. The filter bar, the note line and the table are *moved* into it (so there
## is one table, not two) and moved back on close. Closing the sheet by its own X, Esc or the system Back, or the EVENTS
## tab by its ✕, is stepping down to L1.
func _sync_sheet() -> void:
	if level == 2 and _sheet == null and _docked == null:
		var dock := _right_dock() if not _compact and not DccTheme.is_tablet() else null
		_docked = dock.host_events(self) if dock != null else null
		if _docked != null:
			_s_docked = true
			for n in [_note, _filters, _table]:
				(n as Node).reparent(_docked, false)
			_table.size_flags_vertical = Control.SIZE_EXPAND_FILL
			_table.custom_minimum_size.y = 200.0
			return
		_sheet = AcceptDialog.new()
		_sheet.name = "LadderSheet"
		_sheet.title = "Timeline events"
		_sheet.exclusive = false
		_sheet.get_ok_button().hide()
		var pad := MarginContainer.new()
		var m := int(round(8.0 * (DccTheme.phone_scale() if _compact else 1.0)))
		for side in ["left", "right", "top", "bottom"]:
			pad.add_theme_constant_override("margin_" + side, m)
		_sheet.add_child(pad)
		var box := VBoxContainer.new()
		box.name = "LadderSheetBody"
		box.add_theme_constant_override("separation", 6)
		pad.add_child(box)
		if _compact:
			## The phone's sheet is not a stock dialog: its title bar is drawn by the parent at 1x (a close box of about
			## 5 units), so it is borderless with its own header in the phone's type and a 44-unit close, the shell's own
			## window recipe (`DccWidgets.phone_window`). It is not content-scaled: everything in it is already in phone
			## units (the strip's `_fs()`), so scaling the window too would scale it twice.
			_sheet.borderless = true
			var hdr := HBoxContainer.new()
			hdr.name = "LadderSheetHeader"
			box.add_child(hdr)
			var ttl := DccTheme.mono_label("TIMELINE EVENTS", "text_dim", _fs(), 1)
			ttl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			hdr.add_child(ttl)
			var close := DccWidgets.text_button(hdr, DccIcons.SYMBOLS["cross"], func(): _set_level(1))
			close.name = "LadderSheetClose"
			close.accessibility_name = "Close"
			close.add_theme_font_size_override("font_size", _fs())
			close.custom_minimum_size = Vector2(float(ChronosPrompt.tap_h()), float(ChronosPrompt.tap_h()))
		add_child(_sheet)
		for n in [_note, _filters, _table]:
			(n as Node).reparent(box, false)
		_table.size_flags_vertical = Control.SIZE_EXPAND_FILL
		_table.custom_minimum_size.y = 200.0
		_sheet.visibility_changed.connect(func():
			if _sheet != null and not _sheet.visible and level == 2:
				_set_level(1))
		var vp := get_viewport_rect().size
		if _compact:
			## Fixed between the app bar and the bottom nav, never grown by its content (6T pass 2026-12-13, frame g08):
			## an AcceptDialog wraps its controls by default, so when the "no Markdown vault" line appeared its wrapped
			## height was added to the table's and the sheet grew down over the nav. With `wrap_controls` off the table
			## (EXPAND_FILL) gives up the room instead. The 0.78 height is the earlier judgement, now capped by the chrome.
			_sheet.wrap_controls = false
			var top := 0.0
			var bot := vp.y
			if _shell != null and _shell.has_method("phone_nav_reserve"):
				top = float(_shell.phone_content_insets()["top"])
				bot = vp.y - float(_shell.phone_nav_reserve())
			var h := minf(vp.y * 0.78, bot - top - 16.0)
			_sheet.popup(Rect2i(8, int(top + (bot - top - h) * 0.5), int(vp.x) - 16, int(h)))
		elif DccTheme.is_tablet():
			_sheet.popup_centered(Vector2i(mini(int(vp.x) - 16, 560), int(vp.y * 0.78)))
		else:
			var w := mini(int(vp.x) - 16, 760)
			_sheet.popup(Rect2i(int(vp.x) - w - 8, 52, w, int(vp.y * 0.72)))
	elif level < 2 and (_sheet != null or _docked != null):
		var sh := _sheet
		_sheet = null
		var was_docked := _docked != null
		_docked = null
		_s_docked = false
		for n in [_table, _filters, _note]:
			(n as Node).reparent(self, false)
		move_child(_note, 1)
		_home_filters()
		_table.size_flags_vertical = Control.SIZE_FILL
		if sh != null:
			sh.queue_free()
		if was_docked:
			var dock := _right_dock()
			if dock != null:
				dock.release_events(self)

## Finding R11 (2026-12-12): at L1 the Filter button's three menus opened under the lanes, at the foot of the ladder, away
## from the button in the head ("behind a single Filter button in the strip header"). The bar's home in the ladder is
## therefore right under the head (index 2: the head, then the L2 result line, hidden below L2), so it opens beside the
## button that opened it. The phone's head sits under its lanes and the phone has no Filter button at L1, so its bar keeps
## its place there. Called after setup and after L2's host gives the bar back.
func _home_filters() -> void:
	if not _compact:
		move_child(_filters, 2)

## The shell's Context panel controller (`RightDock`), or null where there is none.
func _right_dock() -> Object:
	if _shell == null:
		return null
	var rd: Variant = _shell.get("right_dock_ctrl")
	return rd if rd != null and is_instance_valid(rd) and (rd as Object).has_method("host_events") else null

## One level up (more detail); a no-op at L2.
func go_up() -> void:
	if level < 2:
		_set_level(level + 1)

## One level down; returns false at L0 so a caller (Esc, the back chain) knows it did nothing.
func go_down() -> bool:
	if level <= 0:
		return false
	_set_level(level - 1)
	return true

## Escape steps the ladder one level down while it is above L0 and visible, and marks the key handled only when it did.
## It must not consume Escape otherwise, or it would eat the key from a dialog or the map.
func _unhandled_key_input(ev: InputEvent) -> void:
	if ev is InputEventKey and (ev as InputEventKey).pressed and not (ev as InputEventKey).echo \
			and (ev as InputEventKey).keycode == KEY_ESCAPE and level > 0 and is_visible_in_tree():
		if go_down():
			get_viewport().set_input_as_handled()

## Visibility per level; one place so L0/L1/L2 cannot disagree.
func _sync_visibility() -> void:
	_canvas.visible = true
	_canvas.level = mini(level, 1)
	_down.visible = level > 0
	_up.visible = level == 0 and not DccTheme.is_tablet() # the tablet's L0 is the strip alone; a tap on it climbs
	## The count line (design "Every level"): the desktop's at every level; the tablet's L0 strip has none ("the same
	## strip in the bottom dock, without the count line"); the phone shows none ("bands and ticks only", then lanes, a
	## tapped title and "All N events ›"). "N vault timelines new" stays wherever there is one: it is the prompt's door.
	_count.visible = not _compact and not (DccTheme.is_tablet() and level == 0)
	_spacer.visible = not (_compact and level == 0)
	_all_btn.visible = level == 1
	_filter_btn.visible = level == 1 and not _compact
	_filters.visible = level == 2 or (level == 1 and _s_filter_open)
	_search.visible = level == 2
	_doc_btn.visible = level == 2
	_table.visible = level == 2
	_cluster_chip.visible = level == 2 and not _s_cluster.is_empty()
	_picked.visible = level < 2 and _picked.text != ""
	# the L3 result line ("Wrote _cartalith/...") belongs to L2's host (sheet or EVENTS tab); it stayed in the strip under the lanes after
	# stepping down, a stale message the mockup's L0 and L1 do not have (2026-11-28)
	if level < 2:
		_note.visible = false
	var nf := _filter_count()
	_filter_btn.text = "Filter (%d)" % nf if nf > 0 else "Filter"
	_filter_btn.add_theme_color_override("font_color", DccTheme.c("accent" if (_s_filter_open or nf > 0) else "text_dim"))
	_update_badge()

# -- the model ---------------------------------------------------------------------------------------------

## Rebuilds the model from the Rust read model and redraws the visible level.
func _refresh() -> void:
	if _canvas == null:
		return
	_update_badge()
	var b := _bridge()
	if b == null:
		_events = []
		_periods = []
		_total = 0
		_count.text = "no world"
		_canvas.set_model(mini(level, 1), 0, 1, 0, [], [], [])
		_sync_visibility()
		_fill_table()
		return
	if bool(b.get("generating")):
		# keep the last model; `timeline_items` against the generate worker raises "already bound" (error 1337)
		if not b.generation_finished.is_connected(_refresh_after_generate):
			b.generation_finished.connect(_refresh_after_generate, CONNECT_ONE_SHOT | CONNECT_DEFERRED)
		return
	var got: Dictionary = b.world_gen.timeline_items({"kinds": PackedStringArray(BASE_KINDS)})
	if not bool(got.get("ok", false)):
		_count.text = String(got.get("error", "unavailable"))
		return
	var items: Array = (got.get("items", []) as Array).duplicate()
	items.append_array(_selection_rows(b))
	_events = []
	_periods = []
	for it in items:
		var d: Dictionary = it
		if String(d.get("lane", "")) == "Snapshot":
			d["lane"] = "Ownership"
		if String(d.get("ev_kind", "")) == "period":
			_periods.append(d)
		else:
			_events.append(d)
	_total = _events.size()
	var rng: Dictionary = _shell.tl_range() if _shell != null and _shell.has_method("tl_range") else {"min": 0, "max": 1}
	var lo := int(rng["min"])
	var hi := int(rng["max"])
	_bands = _make_bands(lo, hi)
	_landmarks = _pick_landmarks(b, lo, hi)
	for e in _events:
		(e as Dictionary)["era"] = _era_of(int(e["start_year"]))
	_sync_visibility()
	_rebuild_menus(b)
	_shown = _filtered()
	var cur := int(_shell.tl_year()) if _shell != null else 0
	_feed_canvas(lo, hi, cur)
	_all_btn.text = "All %d event%s ›" % [_total, "" if _total == 1 else "s"]
	_fill_table()
	_update_badge()

## Hands the canvas the marks that lie on its axis. The axis is the strip's track (`tl_range()`), which does not widen
## for a founding year (CT view issue 1: a founding at -635 dragged the whole track back), so an event outside it has no
## place to be drawn and is **counted, not drawn at the edge** ("N off the axis"); every event stays in the L2 table.
func _feed_canvas(lo: int, hi: int, cur: int) -> void:
	var on: Array = _shown.filter(func(i): return _reaches(i, lo, hi))
	_off = _shown.size() - on.size()
	_canvas.set_model(mini(level, 1), lo, hi, cur, _bands, on if level >= 1 else [], _landmarks)
	var parts: Array = ["%d event%s" % [_total, "" if _total == 1 else "s"]]
	## The phone's count line is shorter: at its body size (12, was 10) the long form was wider than the transport panel
	## and widened the whole strip past the screen edge (frame `L1_transport_phone`, 2026-11-22).
	parts.append("%d period%s" % [_periods.size(), "" if _periods.size() == 1 else "s"] if not _periods.is_empty() else ("no periods" if _compact else "no periods (centuries shown)"))
	if _off > 0 and level >= 1:
		parts.append("%d off the axis" % _off if _compact else "%d off the axis (all events lists them)" % _off)
	_count.text = " · ".join(PackedStringArray(parts))

## True when the item's years touch `[lo, hi]`: a range that starts before the axis and runs into it is drawn (clipped).
func _reaches(it: Dictionary, lo: int, hi: int) -> bool:
	var a := int(it["start_year"])
	var z := int(it["end_year"]) if it.has("end_year") else (hi if bool(it.get("open_end", false)) else a)
	return z >= lo and a <= hi

## Snapshot and Ownership rows: only for a selected place (its own spans) or faction (every span it holds), as the old
## spans lane drew them (a world has one ownership span per settlement per owner, thousands in a big one).
func _selection_rows(b: Object) -> Array:
	var sel: Variant = _shell.get("selection") if _shell != null else null
	if not (sel is Dictionary) or (sel as Dictionary).is_empty():
		return []
	var d := {"kinds": PackedStringArray(["Ownership"])}
	var kind := String((sel as Dictionary).get("kind", ""))
	if kind == "faction":
		d["factions"] = PackedInt32Array([int((sel as Dictionary).get("id", -1))])
	else:
		var key := _selection_key()
		if key == "":
			return []
		d["entities"] = PackedStringArray([key])
	var own: Dictionary = b.world_gen.timeline_items(d)
	var snap: Dictionary = b.world_gen.timeline_items({"kinds": PackedStringArray(["Snapshot"])})
	var out: Array = []
	if bool(own.get("ok", false)):
		out.append_array(own["items"])
	if bool(snap.get("ok", false)):
		out.append_array(snap["items"])
	return out

## `settlement:<tid>` / `faction:<id>` for the shell's selection, or "" with none.
func _selection_key() -> String:
	if _shell == null:
		return ""
	var sel: Variant = _shell.get("selection")
	if not (sel is Dictionary) or (sel as Dictionary).is_empty():
		return ""
	var kind := String((sel as Dictionary).get("kind", ""))
	var id := int((sel as Dictionary).get("id", -1))
	var b := _bridge()
	if b == null:
		return ""
	if kind == "settlement":
		var all: Array = b.settlements()
		if id < 0 or id >= all.size():
			return ""
		return "settlement:%d" % int((all[id] as Dictionary).get("tid", 0))
	if kind == "faction":
		return "faction:%d" % id
	return ""

## Period bands: the vault's `@` lines (Ruling GT, T8: vault periods only), or centuries across the track when there
## are none. An open-ended period runs to the end of the track.
func _make_bands(lo: int, hi: int) -> Array:
	var out: Array = []
	if not _periods.is_empty():
		var ps: Array = _periods.duplicate()
		ps.sort_custom(func(a, c): return int(a["start_year"]) < int(c["start_year"]))
		for p in ps:
			var d: Dictionary = p
			var band := {"name": String(d["title"]), "from": int(d["start_year"]), "to": int(d["end_year"]) if d.has("end_year") else hi, "synthetic": false}
			if d.has("color"):
				band["color"] = String(d["color"])
			out.append(band)
		return out
	var step := CENTURY if hi - lo <= 24 * CENTURY else 10 * CENTURY
	var y := int(floorf(float(lo) / float(step))) * step
	while y < hi:
		out.append({"name": "%ds" % y, "from": y, "to": y + step, "synthetic": true})
		y += step
	return out

## The period an event's start falls in (the last one starting at or before it), or "".
func _era_of(year: int) -> String:
	var name_ := ""
	for b in _bands:
		var d: Dictionary = b
		if bool(d.get("synthetic", false)):
			return ""
		if int(d["from"]) <= year and year <= int(d["to"]):
			name_ = String(d["name"])
	return name_

## At most `ChronosLanes.LANDMARKS_MAX` landmarks (Ruling GT, T5): the vault's `=` markers first, then conflicts, then
## capitals' foundings; within a tier, if there are more than the room left, spread evenly over the years so the ticks do
## not bunch at one end. **Then any other event on the track** fills the room the three tiers leave (2026-12-13, the Pad's
## third pass: a world whose track is a vault's own imported timeline has few markers and no conflict or capital founding
## on it, so its L0 drew the period bands and three marker ticks while 16 imported points and ranges had no tick at all,
## and the strip looked as if the import had done nothing; the design's three tiers are kept first, so a world that fills
## the five places with them draws exactly what it drew before). Returned in year order. **Only years on the track** (`lo..hi`): a world's own conflicts and
## foundings can sit centuries before a vault's range (Ruling HF), and a tick there has no place on the strip, so it
## would be drawn off the canvas and take one of the five places from a tick that can be seen.
func _pick_landmarks(b: Object, lo: int, hi: int) -> Array:
	var capitals := {}
	for s in b.settlements():
		var sd: Dictionary = s
		if bool(sd.get("capital", false)) or String(sd.get("kind", "")) in ["capital", "metropolis"]:
			capitals[int(sd.get("tid", -1))] = true
	var on: Array = _events.filter(func(i): return int(i["start_year"]) >= lo and int(i["start_year"]) <= hi)
	var markers: Array = on.filter(func(i): return String(i.get("ev_kind", "")) == "marker")
	var conflicts: Array = on.filter(func(i): return String(i["source"]) == "Conflict")
	var founds: Array = on.filter(func(i): return String(i["source"]) == "Founding" and capitals.has(int(i.get("entity_id", -1))))
	var out: Array = []
	var others: Array = on.filter(func(i): return not (markers.has(i) or conflicts.has(i) or founds.has(i)))
	for tier in [markers, conflicts, founds, others]:
		var room: int = ChronosLanes.LANDMARKS_MAX - out.size()
		if room <= 0:
			break
		var t: Array = tier.duplicate()
		t.sort_custom(func(a, c): return int(a["start_year"]) < int(c["start_year"]))
		if t.size() <= room:
			out.append_array(t)
		else:
			for k in room:
				out.append(t[int(roundf(float(k) * float(t.size() - 1) / maxf(1.0, float(room - 1))))] if room > 1 else t[t.size() / 2])
	out.sort_custom(func(a, c): return int(a["start_year"]) < int(c["start_year"]))
	return out

## The Source column's word for an item: `Note (live)` for a vault note, `Imported`, or `Note + Imported` when a note is
## also linked to an import, else `Cartalith` for the world's own events.
func _source_word(it: Dictionary) -> String:
	match String(it["source"]):
		"Note":
			return "Note (live)"
		"Imported":
			return "Note + Imported" if bool(it.get("also_linked", false)) else "Imported"
	return "Cartalith"

## The Kind column's word for an item: its lane name, with the `Notes` lane shown as `Note`.
func _kind_word(it: Dictionary) -> String:
	var lane := String(it.get("lane", ""))
	return "Note" if lane == "Notes" else lane

## The events the strip's filters leave (empty list = no restriction; groups AND, values OR).
func _filtered() -> Array:
	var out: Array = []
	var q := _s_search.strip_edges().to_lower()
	for it in _events:
		var d: Dictionary = it
		if not _s_kinds.is_empty() and not _s_kinds.has(_kind_word(d)):
			continue
		if not _s_sources.is_empty() and not _s_sources.has(_source_word(d)):
			continue
		if not _s_factions.is_empty():
			var fs: PackedInt32Array = d.get("factions", PackedInt32Array())
			if not _s_factions.any(func(f): return fs.has(int(f))):
				continue
		if q != "" and not (String(d["title"]).to_lower().contains(q) or str(int(d["start_year"])).contains(q)):
			continue
		out.append(d)
	return out

## How many of the four filter groups (kind, source, faction, search text) are restricting the table; the filter chip's
## badge shows it.
func _filter_count() -> int:
	return (1 if not _s_kinds.is_empty() else 0) + (1 if not _s_sources.is_empty() else 0) + (1 if not _s_factions.is_empty() else 0) + (1 if _s_search.strip_edges() != "" else 0)

# -- the filter bar ----------------------------------------------------------------------------------------

func _build_filters() -> void:
	_filters = HFlowContainer.new()
	_filters.name = "LadderFilters"
	_filters.add_theme_constant_override("h_separation", 6)
	_filters.add_theme_constant_override("v_separation", 4)
	_filters.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	add_child(_filters)
	_search = LineEdit.new()
	_search.name = "LadderSearch"
	_search.placeholder_text = "Search events"
	_search.clear_button_enabled = true
	_search.text = _s_search
	_search.custom_minimum_size = Vector2(150, float(ChronosPrompt.tap_h()))
	if not _compact and not DccTheme.is_tablet():
		## Finding R3 (2026-12-12): on the desktop (pointer, `tap_h()` is 0) the stock field stood 36 px tall beside the
		## 16 px pills; the mockup's bar (`.l2-bar`) is one height. The field takes the pills' look and type: a 1 px `line`
		## outline, no margin above or below the mono text (the pills have none), centred on the line. Touch forms keep the 44 dp floor every
		## control of the bar shares, so they are one height already.
		_search.custom_minimum_size.y = 0.0
		_search.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		_search.add_theme_font_override("font", DccTheme.mono())
		_search.add_theme_font_size_override("font_size", maxi(10, _fs()))
		for st in ["normal", "focus", "read_only"]:
			var sb := StyleBoxFlat.new()
			sb.bg_color = Color(0, 0, 0, 0)
			sb.set_border_width_all(1)
			sb.border_color = DccTheme.c("accent" if st == "focus" else "line")
			sb.set_corner_radius_all(3)
			sb.content_margin_left = 8
			sb.content_margin_right = 8
			sb.content_margin_top = 0
			sb.content_margin_bottom = 0
			_search.add_theme_stylebox_override(st, sb)
	if _compact:
		_search.add_theme_font_size_override("font_size", _fs())
		_search.custom_minimum_size.x = 150.0 * DccTheme.phone_scale()
	_search.text_changed.connect(func(t: String):
		_s_search = t
		_on_filters_changed())
	_filters.add_child(_search)
	for k in ["Kind", "Source", "Faction"]:
		var mb := MenuButton.new()
		mb.name = "Menu_" + String(k)
		mb.flat = false
		mb.custom_minimum_size.y = float(ChronosPrompt.tap_h())
		# its own height, centred on the line: a flow container stretches a child to the line's tallest (the search
		# field), so the first line's pill was half as tall again as the same pills on the next line (2026-12-12 frames)
		mb.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		mb.add_theme_font_override("font", DccTheme.mono())
		mb.add_theme_font_size_override("font_size", maxi(10, _fs()))
		_filters.add_child(mb)
		_menus[k] = mb
	_nof = DccTheme.mono_label("", "text_ghost", _fs(), 0)
	_nof.name = "LadderNOf"
	_filters.add_child(_nof)
	_cluster_chip = DccWidgets.segment(_filters, "", func():
		_s_cluster = []
		_on_filters_changed())
	_cluster_chip.name = "ClusterChip"
	if _compact:
		_cluster_chip.add_theme_font_size_override("font_size", _fs())
	_cluster_chip.custom_minimum_size.y = maxf(_cluster_chip.custom_minimum_size.y, float(ChronosPrompt.tap_h()))
	_doc_btn = DccWidgets.chip(_filters, "Open as document", _open_document) # `.btn`: a plain outline, not the accent
	_doc_btn.name = "OpenAsDocument"
	_doc_btn.tooltip_text = "Write the whole timeline as a read-only Markdown document in Chronos syntax (_cartalith/Consolidated timeline.md in your vault) and open it. It is regenerated each time and never replaces a file of yours. Private notes' events are left out."
	_doc_btn.custom_minimum_size.y = maxf(_doc_btn.custom_minimum_size.y, float(ChronosPrompt.tap_h()))
	# the bar's one type size on every form (the mockup's `.l2-bar`): a chip's own 10 px stood beside the menus' 13 px on
	# the tablet's sheet (2026-12-12 frames); the phone already took the ladder's size
	_doc_btn.add_theme_font_size_override("font_size", maxi(10, _fs()))

## The ladder's text size: the strip's role size on desktop and tablet; the phone's body size on the phone, where the
## strip role (10) and `segment()`'s 10 were the finding "count, Back and Filter read about 10 px on the 6T" (2026-11-22).
func _fs() -> int:
	## The phone strip is built in the phone's own units, outside every `phone_fit()` walk and not content-scaled, so its type
	## is the shell's `phone_font` (once): 12 px was 4.6 units at a unit of 2.62 (phone audit 2026-11-30).
	if _compact:
		return _shell.phone_font(DccTheme.FS_BODY) if _shell != null and _shell.has_method("phone_font") else DccTheme.FS_BODY
	return DccTheme.role_px("fs_timeline")

## Fills the three menus from the current model (the faction list changes with the world). A checkable row toggles and
## the popup stays open.
func _rebuild_menus(b: Object) -> void:
	var kinds: Array = KIND_WORDS.duplicate()
	if _events.any(func(i): return String(i.get("lane", "")) == "Ownership"):
		kinds.append("Ownership")
	_fill_menu("Kind", kinds.map(func(k): return [k, k]), _s_kinds)
	_fill_menu("Source", SOURCE_WORDS.map(func(k): return [k, k]), _s_sources)
	var roster: Array = b.get_factions() if b != null else []
	var rows: Array = []
	var ids := {}
	for fa in roster:
		var fd: Dictionary = fa
		ids[int(fd.get("id", -1))] = true
		rows.append([String(fd.get("name", "Faction %d" % int(fd.get("id", 0)))), int(fd.get("id", 0))])
	# a saved faction filter whose faction is gone would silently hide every row (Ruling GK item 3)
	if not bool(b.get("generating")):
		_s_factions = _s_factions.filter(func(f): return ids.has(int(f)))
	_fill_menu("Faction", rows, _s_factions)

## Rebuilds one filter menu (`Kind`, `Source` or `Faction`) as check items, ticking those in `active` and keeping the
## popup open on a click so several values can be ticked. It first drops the old `id_pressed` connections, which would
## otherwise stack up one per rebuild. The button text reads `which: all` or the count.
func _fill_menu(which: String, rows: Array, active: Array) -> void:
	var mb: MenuButton = _menus[which]
	var pm := mb.get_popup()
	pm.clear()
	pm.hide_on_checkable_item_selection = false
	if _compact:
		## The menu's rows are the strip's type and a 44-unit row (`phone_fit`'s rule: a row is its font plus `v_separation`).
		pm.add_theme_font_size_override("font_size", _fs())
		pm.add_theme_constant_override("v_separation", int(round(22.0 * DccTheme.phone_scale())))
	for pc in pm.id_pressed.get_connections():
		pm.id_pressed.disconnect(pc["callable"])
	for i in rows.size():
		pm.add_check_item(String(rows[i][0]), i)
		pm.set_item_checked(i, active.has(rows[i][1]))
		pm.set_item_metadata(i, rows[i][1])
	mb.text = "%s: %s ▾" % [which, "all" if active.is_empty() else str(active.size())]
	_pill(mb, not active.is_empty())
	pm.id_pressed.connect(func(id: int):
		var v: Variant = pm.get_item_metadata(id)
		var arr: Array = _s_kinds if which == "Kind" else (_s_sources if which == "Source" else _s_factions)
		if arr.has(v):
			arr.erase(v)
		else:
			arr.append(v)
		pm.set_item_checked(id, arr.has(v))
		mb.text = "%s: %s ▾" % [which, "all" if arr.is_empty() else str(arr.size())]
		_pill(mb, not arr.is_empty())
		_on_filters_changed())

## A filter menu as the mockup's pill (`.pill`, `.pill.on`): a 1 px rounded outline, the accent while it filters.
static func _pill(mb: MenuButton, on: bool) -> void:
	var sb := StyleBoxFlat.new()
	sb.draw_center = false
	sb.set_border_width_all(1)
	sb.border_color = DccTheme.c("accent" if on else "line")
	sb.set_corner_radius_all(10)
	sb.content_margin_left = 8
	sb.content_margin_right = 8
	for st in ["normal", "hover", "pressed", "focus"]:
		mb.add_theme_stylebox_override(st, sb)
	mb.add_theme_color_override("font_color", DccTheme.c("text_bright" if on else "text_dim"))

## A filter changed: re-derives the shown events, re-feeds the canvas with the current range and cursor year, and refills
## the table.
func _on_filters_changed() -> void:
	_shown = _filtered()
	var cur := int(_shell.tl_year()) if _shell != null else 0
	var rng: Dictionary = _shell.tl_range()
	_feed_canvas(int(rng["min"]), int(rng["max"]), cur)
	_sync_visibility()
	_fill_table()

# -- the table (L2) ----------------------------------------------------------------------------------------

func _columns() -> Array:
	if _compact or _docked != null:
		## the Context panel is a narrow column: the design's tab beside the map draws year, mark and title only (the
		## mark leads the title; Kind and Source are the filters above it)
		return ["Year", "Event"]
	if DccTheme.is_tablet():
		return ["Year", "Event"] # the tablet's sheet: year, mark, title (the mark leads the title)
	return ["Year", "Event", "Kind", "Source", "Era"]

## The lanes' mark for an item, by name (the mockup's legend, `ChronosLanes._draw_mark`): a generated point `dot` or range
## `pill`, a live note `ring`, an imported copy `diamond`, both shown once `ring_dot`, a vault range `pill_hollow`.
static func mark_shape(it: Dictionary) -> String:
	var o := ChronosLanes.origin_of(it)
	if it.has("end_year") or bool(it.get("open_end", false)):
		return "pill" if o == "gen" else "pill_hollow"
	return {"gen": "dot", "note": "ring", "imported": "diamond", "both": "ring_dot"}[o]

## Finding R2 (2026-12-12 comparison): L2's mark column was a font glyph (a box for a vault range, a diamond, a ring) where
## the mockup's table draws the lanes' own marks. This is that mark as a white coverage mask, `h` px tall (a range twice as
## wide), drawn as the Tree's cell icon and tinted by the row (`TreeItem.set_icon_modulate`), so it scrolls, clips and
## lines up with its text with no drawing code of the table's own. The shapes are the lanes': a disc of radius 0.4 h, a
## 1.4 px ring (the lanes' stroke) with a 0.45 r dot for both, a diamond of the same reach, a pill 0.6 h tall with round
## ends; hollow shapes leave their middle transparent, where the lanes fill it with the panel the table already is.
## Coverage is the signed distance to the outline with half a pixel of ramp, so the edge is anti-aliased at any size.
## Cached per shape and size. Must never return null: an unknown shape draws as a pill (`mark_shape` names only six).
static var _mark_cache := {}
static func mark_icon(shape: String, h: int) -> ImageTexture:
	var key := "%s/%d" % [shape, h]
	if _mark_cache.has(key):
		return _mark_cache[key]
	var w := h * 2 if shape.begins_with("pill") else h
	var img := Image.create(w, h, false, Image.FORMAT_RGBA8)
	var r := float(h) * 0.4
	var stroke := maxf(1.4, float(h) / 7.0)
	var c := Vector2(w, h) * 0.5
	var filled := shape == "dot" or shape == "pill"
	for y in h:
		for x in w:
			var p := Vector2(x + 0.5, y + 0.5) - c
			var d := 0.0 # signed distance to the outline, negative inside
			match shape:
				"dot", "ring", "ring_dot":
					d = p.length() - r
				"diamond":
					d = (absf(p.x) + absf(p.y) - r * 1.05) * 0.7071
				_:
					var hs := Vector2(float(w) * 0.5 - 1.0, float(h) * 0.3)
					var q := Vector2(absf(p.x), absf(p.y)) - hs + Vector2(hs.y, hs.y)
					d = Vector2(maxf(q.x, 0.0), maxf(q.y, 0.0)).length() + minf(maxf(q.x, q.y), 0.0) - hs.y
			var a := clampf(0.5 - d, 0.0, 1.0) if filled else clampf(0.5 - (absf(d) - stroke * 0.5), 0.0, 1.0)
			if shape == "ring_dot":
				a = maxf(a, clampf(0.5 - (p.length() - r * 0.45), 0.0, 1.0))
			img.set_pixel(x, y, Color(1, 1, 1, a))
	var tex := ImageTexture.create_from_image(img)
	_mark_cache[key] = tex
	return tex

## The When column text: the start year, `start-end` for a range, and `start-` (open dash) for an open-ended item. No end
## is ever invented for a point event.
func _when_text(it: Dictionary) -> String:
	var s := str(int(it["start_year"]))
	if it.has("end_year"):
		s += "–" + str(int(it["end_year"]))
	elif bool(it.get("open_end", false)):
		s += "–"
	return s

## Rebuilds the L2 table from `_shown`: titles, column widths (92 px for the first and 130 px for the third on,
## judgement, source not recorded), one row per event with the item as metadata. It does nothing while the table is
## hidden, so L0 and L1 pay nothing for it.
func _fill_table() -> void:
	if _table == null or not _table.visible:
		return
	var cols := _columns()
	_table.clear()
	_table.columns = cols.size()
	for c in cols.size():
		_table.set_column_title(c, String(cols[c]))
		_table.set_column_title_alignment(c, HORIZONTAL_ALIGNMENT_LEFT)
		_table.set_column_expand(c, c == 1)
		_table.set_column_custom_minimum_width(c, 92 if c == 0 else (130 if c >= 2 else 0))
	var root := _table.create_item()
	var rows: Array = _shown
	if not _s_cluster.is_empty():
		rows = _shown.filter(func(i): return _s_cluster.has(String(i["key"])))
	rows = rows.duplicate()
	rows.sort_custom(func(a, c): return int(a["start_year"]) < int(c["start_year"]))
	var cur := int(_shell.tl_year()) if _shell != null else 0
	var rng: Dictionary = _shell.tl_range() if _shell != null else {"min": -1000000000, "max": 1000000000}
	for it in rows:
		var d: Dictionary = it
		var row := _table.create_item(root)
		if row == null:
			break
		row.set_metadata(0, d)
		row.set_text(0, _when_text(d))
		row.set_custom_color(0, DccTheme.c("text_dim")) # `.tbl td.num`: the year is dim
		# the mark the lanes draw, before the title on every form (design L2: "year, mark, title"), as the cell's icon in the
		# lanes' own shape and ink (R2); kept in the title column so every reader of column 1 (drives, the HF note below)
		# still finds the title there. Its height is the table's type size, so it scales with the phone's type.
		row.set_icon(1, mark_icon(mark_shape(d), maxi(8, _fs())))
		row.set_icon_modulate(1, ChronosLanes._tint(d, DccTheme.c("accent") if String(d.get("source", "")) == "Ownership" else DccTheme.c("text_secondary")))
		row.set_text(1, "%s%s" % [String(d["title"]), "  [private]" if bool(d.get("private", false)) else ""])
		## Ruling HF: an event outside the track keeps its year; the table says so (the canvas does not draw it).
		if not _reaches(d, int(rng["min"]), int(rng["max"])):
			row.set_text(1, row.get_text(1) + ("  (before the range)" if int(d["start_year"]) < int(rng["min"]) else "  (after the range)"))
			row.set_tooltip_text(1, row.get_text(1)) ## the column can clip the note on a narrow sheet
		if cols.size() > 2:
			row.set_text(2, _kind_word(d))
		if cols.size() > 3:
			row.set_text(3, _source_word(d))
			row.set_text(4, String(d.get("era", "")))
	_tint_rows()
	# The When column is as wide as its longest text, never narrower than the 92 px above: a fixed 92 px clipped a range's
	# end on the phone, whose type is larger ("-150–" for "-150–-20", 6T pass 2026-12-13). Measured in the table's own font
	# and size, plus the cell's margins (h_separation each side, and 8 px for the clip guard; judgement).
	var f: Font = _table.get_theme_font("font")
	var fsz: int = _table.get_theme_font_size("font_size")
	var when_w := 0.0
	var wi := root.get_first_child()
	while wi != null:
		when_w = maxf(when_w, f.get_string_size(wi.get_text(0), HORIZONTAL_ALIGNMENT_LEFT, -1, fsz).x)
		wi = wi.get_next()
	_table.set_column_custom_minimum_width(0, maxi(92, ceili(when_w) + 2 * _table.get_theme_constant("h_separation") + 8))
	# open on the track, not on the world events listed before it (Ruling HF keeps their years, so they sort first; on the
	# owner's world that was 222 rows before the first vault event): the first row on the track at the top, as the
	# mockup's table starts at the track's first year
	var target: TreeItem = null
	var ti := root.get_first_child()
	while ti != null and target == null:
		if _reaches(ti.get_metadata(0), int(rng["min"]), int(rng["max"])):
			target = ti
		ti = ti.get_next()
	_scroll_target = target # scrolled on the table's next draw, when the sheet has given it its size
	_nof.text = "%d of %d" % [rows.size(), _total]
	_table.custom_minimum_size.y = _table_height()
	_table.tooltip_text = ""

## Scrolls the table so `_scroll_target` is its top row, once, on the draw after a fill (a deferred call ran before the
## phone's sheet had sized the table, and scrolled nothing). From the last row up, `Tree.scroll_to_item` moves only as
## far as it must, which leaves the row at the top (from above it would leave it at the bottom).
func _on_table_drawn() -> void:
	var row := _scroll_target
	_scroll_target = null
	if _table == null or _table.get_root() == null or row == null or _table.get_root().get_child_count() == 0:
		return
	var last := _table.get_root().get_child(_table.get_root().get_child_count() - 1)
	_table.scroll_to_item(last)
	_table.scroll_to_item(row)

## Tints the row that starts at the cursor's year and clears the rest. Called when the cursor moves; **never rebuilds
## the table**, because a row click moves the year from inside the Tree's own signal and a `clear()` there left the
## Tree without a root (`create_item` returned null).
func _tint_rows() -> void:
	if _table == null or _table.get_root() == null:
		return
	var cur := int(_shell.tl_year())
	var row := _table.get_root().get_first_child()
	while row != null:
		var d: Variant = row.get_metadata(0)
		var on: bool = d is Dictionary and int((d as Dictionary)["start_year"]) == cur
		for c in _table.columns:
			if on:
				row.set_custom_bg_color(c, DccTheme.c("accent_wash"))
			else:
				row.clear_custom_bg_color(c)
		row = row.get_next()

## The table's height: 200 px when it sits in a sheet or the docked tab; otherwise a share of the viewport height (a
## different share on phone, tablet and desktop) clamped to 160..420 px. The shares and clamps are layout judgement,
## source not recorded.
func _table_height() -> float:
	if _sheet != null or _docked != null:
		return 200.0
	var vh := float(get_viewport_rect().size.y) if is_inside_tree() else 800.0
	return clampf(vh * (TABLE_SHARE_PHONE if _compact else (TABLE_SHARE_TABLET if DccTheme.is_tablet() else TABLE_SHARE)), 160.0, 420.0)

## A click in the table: for the left button only, picks the selected row's item (moves the cursor to it). Other buttons
## and an empty selection do nothing.
func _on_table_clicked(_pos: Vector2, button: int) -> void:
	if button != MOUSE_BUTTON_LEFT:
		return
	var row := _table.get_selected()
	if row == null:
		return
	var d: Variant = row.get_metadata(0)
	if d is Dictionary:
		_pick_item(d)

## A mark, a landmark or a row was pressed: the year (and day) it starts on, in one write; then the strip says what it was.
func _pick_item(it: Dictionary) -> void:
	if _shell == null:
		return
	var y := int(it["start_year"])
	if it.has("start_month"):
		_shell.tl_set_date(y, _day_of_year(int(it["start_month"]), int(it.get("start_day", 1))), true)
	else:
		_shell.tl_set_year(y, true)
	_canvas.selected_key = String(it.get("key", ""))
	# the tapped title on its own line under the lanes, on every form (design: "a tap shows one title below")
	_picked.text = ChronosLanes.describe(it)
	_picked.visible = level < 2
	_canvas.queue_redraw()

## A cluster of overlapping marks was pressed: remembers their keys as a filter, shows the `N events here` chip and opens
## L2 so the table lists exactly those events.
func _open_cluster(hit: Array) -> void:
	_s_cluster = []
	for it in hit:
		_s_cluster.append(String((it as Dictionary)["key"]))
	_cluster_chip.text = "%d events here ✕" % _s_cluster.size()
	_set_level(2)

## The cursor moved (any writer): the canvas redraws its line and the table re-tints its row, no rebuild.
func _on_cursor() -> void:
	if _canvas == null or not is_inside_tree():
		return
	_canvas.set_cursor(int(_shell.tl_year()))
	if level == 2:
		_tint_rows()

## The 0-based day of the 365-day calendar (`chronos::MonthDay::day_of_year`).
static func _day_of_year(month: int, day: int) -> int:
	var before := 0
	for i in range(clampi(month, 1, 12) - 1):
		before += int(MONTH_DAYS[i])
	return before + day - 1

# -- L3 ----------------------------------------------------------------------------------------------------

## "Open as document": the Rust call writes (or refuses) `_cartalith/Consolidated timeline.md`; on success the vault
## editor opens it with its read-only banner (`VaultWindow._build_editor_pane`); on a refusal the strip says why and
## **nothing was written**.
func _open_document() -> void:
	var b := _bridge()
	if b == null or _shell == null:
		return
	var got: Dictionary = b.world_gen.timeline_open_document(String(b.world_gen.get_world_name()))
	if not bool(got.get("ok", false)):
		_note.text = String(got.get("error", "could not write the document"))
		_note.visible = true
		return
	_note.text = "Wrote %s (%d lines). Generated and read-only; it is rewritten each time you open it." % [String(got["rel"]), int(got["written"])]
	_note.visible = true
	var vw: Variant = _shell.get("vault_window")
	if vw != null and is_instance_valid(vw):
		vw.note_written_elsewhere(String(got["rel"]))
		vw.open_note(String(got["rel"]))

# -- the passive badge -------------------------------------------------------------------------------------

## Pages the vault scan, one `SCAN_PAGE` per tick, until covered. A note not read is not decided; the badge
## counts only what has been looked at.
func _start_scan() -> void:
	if bool(_scan["done"]) or _shell == null or not is_inside_tree():
		return
	var b := _bridge()
	if b == null:
		# the phone strip is built before any world exists: look again shortly, not never
		get_tree().create_timer(1.0).timeout.connect(_start_scan)
		return
	if bool(_scan.get("busy", false)):
		return
	# A generate worker holds the engine for its whole run; `timelines_scan` here would raise gdext's
	# "already bound" (the phone's error 1337, 5 of 11 runs, 2026-11-23). Wait for the bridge's own
	# finished signal; every `generating = false` is followed by `generation_finished`.
	if bool(b.get("generating")):
		if not b.generation_finished.is_connected(_scan_after_generate):
			b.generation_finished.connect(_scan_after_generate, CONNECT_ONE_SHOT | CONNECT_DEFERRED)
		return
	_scan["busy"] = true
	var got: Dictionary = b.world_gen.timelines_scan(int(_scan["next"]), SCAN_PAGE)
	_scan["busy"] = false
	if not bool(got.get("ok", false)):
		_scan["error"] = String(got.get("error", ""))
		if _scan["error"].contains("no vault"):
			# a vault may be connected later; look again, cheaply, while the strip is up
			get_tree().create_timer(5.0).timeout.connect(_start_scan)
		else:
			_scan["done"] = true
		return
	_scan["candidates"].append_array(got.get("candidates", []))
	var nxt := int(got.get("next", -1))
	_scan["next"] = nxt
	if nxt < 0:
		_scan["done"] = true
	_update_badge()
	if nxt >= 0:
		get_tree().create_timer(SCAN_PAUSE_SEC).timeout.connect(_start_scan)

## Redraws the ladder after a world generation (the signal's success flag is not needed: a failed generation just re-
## reads what is there).
func _refresh_after_generate(_ok: bool) -> void:
	_refresh()

## Restarts the vault scan after a world generation, since the candidates depend on the world's year range.
func _scan_after_generate(_ok: bool) -> void:
	_start_scan()

## Forgets the scan so the next strip build starts again (after a decision, or a vault change).
static func invalidate_scan() -> void:
	_scan = {"candidates": [], "next": 0, "done": false, "error": ""}

## Candidates that still need attention: undecided, or changed since the decision.
static func attention_count() -> int:
	var n := 0
	for c in _scan["candidates"]:
		if String((c as Dictionary).get("standing", "undecided")) != "decided":
			n += 1
	return n

static func candidates() -> Array:
	return _scan["candidates"]

## "1 vault timeline new" beside the counts (the design's L0 count line), a button that opens the quiet prompt.
func _update_badge() -> void:
	if _badge == null:
		return
	var n := attention_count()
	_badge.visible = n > 0
	if n > 0:
		# part of the count line when there is one ("18 events · 5 periods · 1 vault timeline new"), else on its own
		_badge.text = "%s%d vault timeline%s new" % ["· " if _count.visible else "", n, "" if n == 1 else "s"]
		_badge.tooltip_text = "Timelines found in your notes. Nothing has been changed; press to look at each."
	# a head with nothing in it takes no row (the tablet's L0 with no new timeline: the mockup draws the strip alone)
	var head := _badge.get_parent() as Control
	head.visible = head.get_children().any(func(n): return n != _spacer and (n as Control).visible)

## Opens the per-timeline prompt (`ChronosPrompt`) as a child of the shell, giving it the candidates, the change hook,
## the events, the bands and the year range, centred, 760 px wide (judgement, source not recorded; on a phone the screen less 16 px, content-scaled) and as
## tall as its lines (finding R8, 2026-12-12: a fixed 560 px left half the window empty under a short list; the prompt
## fits itself to its list, `ChronosPrompt.fit_to_list`, up to its cap).
func _open_prompt() -> void:
	var d: AcceptDialog = ChronosPrompt.new()
	_shell.add_child(d)
	var rng: Dictionary = _shell.tl_range()
	d.setup(_shell, candidates(), _change_hook(_shell), _events, _bands, int(rng["min"]), int(rng["max"]))
	if _shell.is_phone():
		## The phone's prompt is content-scaled by the phone's unit and spans the screen less 8 px each side: at a flat
		## 420 px it was drawn at desktop size, 150 dp wide with 5 dp text (6T pass 2026-12-13, defect 4). Its own tap
		## floor is in its units for that reason (`ChronosPrompt._tap`); `oversample` keeps the scaled text sharp.
		d.content_scale_mode = Window.CONTENT_SCALE_MODE_CANVAS_ITEMS
		d.content_scale_aspect = Window.CONTENT_SCALE_ASPECT_IGNORE
		d.content_scale_factor = _shell.phone_scale()
		DccWidgets.oversample(d)
		d.popup_centered(Vector2i(int(_shell.get_viewport_rect().size.x) - 16, 0))
	else:
		d.popup_centered(Vector2i(760, 0))
	d.fit_to_list.call_deferred()

## The prompt's change callback. Made inside a STATIC function, so the lambda is bound to the script and to no ladder
## (a lambda made in an instance method is bound to that ladder and goes invalid when the strip rebuild frees it).
static func _change_hook(shell: Node) -> Callable:
	return func(): vault_changed(shell)

## A decision in the prompt changed what the vault puts on the timeline (an Import, a Link, any Undo): forget the scan
## and emit the shell's `timeline_records_changed`, which drops `tl_range()`'s two-second extent cache and rebuilds the
## strip, so **the track follows the vault at once** (Ruling HF). The defect this replaces (owner, 2026-11-28: "the
## timeline import ... doesn't seem to work"): the prompt called this ladder's `_refresh()` directly, which read the
## cached extent from before the import, so the imported events fell outside the old track and were counted "off the
## axis" instead of drawn, and nothing re-read it after the cache expired. **Static, and bound to the shell, never to a
## ladder**: the desktop strip is rebuilt on that signal, which frees the ladder that opened the prompt while the prompt
## stays open, and a callable bound to the freed ladder would silently stop the next decision from reaching the strip.
static func vault_changed(shell: Node) -> void:
	invalidate_scan()
	if shell != null and is_instance_valid(shell) and shell.has_signal("timeline_records_changed"):
		shell.timeline_records_changed.emit()
