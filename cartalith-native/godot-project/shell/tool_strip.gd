extends PanelContainer
## MS-5, second step (`MOBILE_SHELL_PROPOSAL.md` section 2.1 "The armed tool", section 5's "`tool_fan.gd` pill plus
## the per-tool phone bars -> one tool strip", section 6's MS-5 bar "every tool armed, used and disarmed from the
## strip"): the phone's one home for the ARMED tool, a strip above the sheet that shows
##   row 1   the tool chip (its name; a TAP raises or lowers the sheet to the tool's full options, a HOLD or a slide
##           opens the tool fan), a one-line hint, and one 44 dp button that disarms (X) or, from Inspect, re-arms
##           the tool that Inspect replaced;
##   row 2   the tool's main options as chips, then Commit and Discard where the tool drafts. Row 2 is absent while
##           it has nothing to say (Inspect, and every tool with neither an option nor a draft), and, for the tools in
##           `SHEET_HOLDS_OPTIONS` (Sculpt), while the sheet stands at "half" (Ruling JY item 2).
##
## ## It replaces the pill, and it does not copy anything
##
## This file owns NO tool logic. Every control calls a function that already existed:
##   - the chip IS `tool_fan.gd`'s `_Pill` (reparented here by `ToolFan.mount()`), so the press, hold, slide and
##     lift grammar and the fan it opens are the fan's own, unchanged;
##   - the option chips are the `"tool"`-section rows the context card already collects
##     (`ContextBroker.collect()`; Settlement's class, Sculpt's brush size, Paint's radius and Erase), each row's
##     own `param.value` / `param.step` callables, so the strip, the card and the dock write one state;
##   - Commit and Discard are `draft_verbs(tool_id)`, which `world_workspace.gd` and `civilization_workspace.gd`
##     answer with the SAME callables their own Commit / Discard buttons and the card's Draft rows run;
##   - disarm and re-arm are `ToolFan.toggle_inspect()`, the function the pill's tap used to call, through
##     `app.arm_tool` like every other route.
## The per-tool option bars (`tool_bar.gd`, the workspaces' `_tool_options_*` builders) are NOT replaced by this
## step: they are "the full options" the chip opens (section 2.1), still drawn in the sheet.
##
## ## Where it sits
##
## Bottom-anchored in `DccShell._phone_content_gap`, directly above the tool sheet and clear of the bottom nav, as
## the pill was. `ViewportHost` lifts the map's control row by `reserve()` (read through
## `DccShell.phone_tool_pill_reserve()`), so the row sits above the strip and the strip never covers a control;
## `DccShell._place_phone_undo_chip()` lifts the floating undo chip by the same figure.
## It is hidden, like the pill, while the MORE menu or the card's sheet covers the screen (`ToolFan._process`).
##
## ## What must never change
##
## The strip must never arm a tool by any route but `app.arm_tool`, never call an engine `#[func]` while
## `bridge.generating` (every read below is guarded; a worker owns the engine and `bind()` panics), and never
## show a Commit as live when the draft is known to be empty (`can`).

const ToolFan := preload("res://shell/tool_fan.gd")
## Named steps for the device lag log (`lag_log.gd`), used by `_on_disarm_pressed()`.
const LagLog := preload("res://shell/lag_log.gd")
## The pin palette's table and pictures (PP-6): the strip's recents row draws the same icons.
const PinPalette := preload("res://shell/pin_palette.gd")

## Gap between the strip's bottom edge and the bottom of its container, in dp. The pill used 10 dp above the sheet
## (a labelled judgement carried over so the map's control row clears it by the same margin as before).
const GAP_DP := 10.0
## Side margin of the strip in dp: the map row's own `NAVPAD_EDGE` (12 dp, `viewport_host.gd`), so the strip and
## the row share one edge and nothing floats wider than the row below it.
const EDGE_DP := 12.0
## Poll period for the strip's live state (draft counts, option values) in seconds. 0.25 s: a stroke that adds a
## stamp turns Commit live within a quarter of a second, and four reads a second of two cheap getters is below
## `DccShell._process`'s own per-frame keyboard-height poll in cost. A labelled judgement, not a measurement.
const POLL_S := 0.25
## The strip's widest extent in dp. A phone in portrait is at most about 440 dp wide, so this changes nothing there;
## in landscape (2 340 px / 2.8 is 830 dp) a full-width strip hid a third of the map (a three-row strip measured
## 940 x 260 px at 2340 x 1080), so it is centred at this width instead. A labelled judgement: wide enough for a
## chip, a hint, three option chips and the two verbs on one or two rows.
const MAX_W_DP := 560.0

## Ruling JY item 2 (owner, 2026-12-12): the tools whose option row (row 2) the strip leaves out while the phone's sheet stands
## at "half" in portrait. At "half" the sheet's body already draws the tool's full options (the SCULPT category's brush
## controls and its Commit and Discard), so a second copy in the strip only took the map: 148 px of strip on a 393 x 852
## screen left a 157 px map band with the navpad row in its lower third (`STATUS.md`, "Phone navpad with a drawing tool
## armed"). The chip row stays; the options come back at "peek", where the sheet's body is hidden and the strip is the only
## home for them. Only tools whose options the sheet really holds are listed; every other tool keeps its row at every
## detent (a tool that is not listed must never lose its Commit to a sheet that does not draw it).
const SHEET_HOLDS_OPTIONS := ["sculpt"]

## What each tool's strip says, one short line. The words are this file's own (a labelled judgement, the way a
## status line is worded); the strings only describe what the tool's existing handlers do. An id this table does
## not name shows NO hint (an absent string, never a placeholder one). Inspect's is Ruling DZ's own sentence for
## the no-tool state, shortened for the phone (it has no cartwheel).
const HINTS := {
	"inspect": "Tap selects · hold opens the card",
	"measure": "Tap points on the map to measure",
	"sculpt": "Drag to sculpt · Commit bakes the draft",
	"paint": "Drag to paint · Commit writes the dabs",
	"colour_paint": "Drag to paint colour onto the map",
	"colour_fill": "Tap inside a crater · Commit paints the outline",
	"settlement": "Tap to place a settlement",
	"label": "Tap to place a label",
	"icon": "Tap to stamp an icon",
	"poi": "Tap to place a pin",
	"conflict": "Tap points · Commit saves the conflict",
	"route": "Tap waypoints · Commit solves the route",
	"way": "Tap points · Commit lays the way",
	"region": "Drag to outline a region",
	"territory": "Drag to paint territory · Commit",
	"territory_lasso": "Tap vertices · Commit closes the ring",
	"journey": "Plan the journey in the sheet",
}

var app  ## DccApp (== DccShell)
var fan  ## ToolFan; owns the chip and the gesture grammar
var _hint: Label
var _disarm: Button
var _row1: HBoxContainer
var _flow: HFlowContainer
var _recents_scroll: ScrollContainer
var _recents_row: HBoxContainer
## The `"tool"` rows from the last `refresh()` (each `param` carries live `value` and `step` callables).
var _rows: Array = []
## A string that changes whenever anything the strip draws changes; `_process` compares it, `refresh()` rebuilds on
## a difference. Built from the armed tool, the draft counts and every option's current value.
var _sig := ""
var _acc := 0.0
## Whether the current draw offered Commit / Discard (a probe seam, `debug_state()`).
var _has_verbs := false
var _commit: Button
var _discard: Button


## Wires the strip to the shell and to `fan` (already `setup()`), builds its two rows and mounts the fan's chip into
## row 1. `host` is `_phone_content_gap`. Call once, after `fan.setup(app)`. Never twice: it adds children.
func setup(app_ref, fan_ref, host: Control) -> void:
	app = app_ref
	fan = fan_ref
	name = "ToolStrip"
	mouse_filter = Control.MOUSE_FILTER_STOP  ## the strip's own padding must not let a tap fall through to the map
	var r: int = app.phone_px(14)
	## An OPAQUE backing (the `panel` token at alpha 1). `DccTheme.pill(false, ..)` is a hairline on a transparent fill, which let the
	## map's landmark pins show through the hint and the recents (coordinator review of the PP-6 phone frame, 2026-11-15). The strip
	## already draws ABOVE the map overlay in the tree (the probe asserts it), so only the fill was missing.
	var backing := DccTheme.pill(false, r, app.phone_px(6), app.phone_px(4))
	backing.bg_color = Color(DccTheme.c("panel"), 1.0)
	add_theme_stylebox_override("panel", backing)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", app.phone_px(4))
	add_child(col)
	_row1 = HBoxContainer.new()
	_row1.add_theme_constant_override("separation", app.phone_px(8))
	col.add_child(_row1)
	fan.mount(_row1)  ## the chip, first in row 1
	_hint = Label.new()
	_hint.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_hint.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	## One line, trimmed with an ellipsis: an autowrapping label reports its height at its MINIMUM width, which made
	## the whole row 317 px tall at 1440 x 3120 (found by `_ms5b_probe`). The label is the row's expanding cell, so
	## the ellipsis cannot collapse it (MISTAKES.md, "Add clip_text / ellipsis").
	_hint.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_hint.custom_minimum_size.x = app.phone_px(40)
	_hint.add_theme_font_override("font", DccTheme.mono())
	_hint.add_theme_font_size_override("font_size", app.phone_font(DccTheme.FS_MICRO))
	_hint.add_theme_color_override("font_color", DccTheme.c("text_dim"))
	_hint.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_row1.add_child(_hint)
	_disarm = _make_button("")
	_disarm.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	_disarm.pressed.connect(_on_disarm_pressed)
	_row1.add_child(_disarm)
	## PP-6: the Pins tool's recents, a row of 44 dp pin tiles that scrolls sideways. It lives HERE and not in the sheet because
	## this strip is what stays on screen above the sheet at its PEEK detent (the sheet's body is hidden there).
	_recents_scroll = ScrollContainer.new()
	_recents_scroll.name = "PinRecentsScroll"
	_recents_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO
	_recents_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_recents_scroll.visible = false
	_recents_scroll.add_theme_stylebox_override("panel", DccTheme.empty())   # the theme's dark scroller panel would box the row
	_recents_row = HBoxContainer.new()
	_recents_row.name = "PinRecents"
	_recents_row.add_theme_constant_override("separation", app.phone_px(6))
	_recents_scroll.add_child(_recents_row)
	col.add_child(_recents_scroll)
	_flow = HFlowContainer.new()
	_flow.add_theme_constant_override("h_separation", app.phone_px(6))
	_flow.add_theme_constant_override("v_separation", app.phone_px(4))
	col.add_child(_flow)
	## Bottom-anchored and growing upward: the strip's height is its content's, row 2 included.
	set_anchors_preset(Control.PRESET_BOTTOM_WIDE)
	grow_vertical = Control.GROW_DIRECTION_BEGIN
	var h: float = float(app.phone_tap(DccTheme.PHONE_TAP_MIN))
	offset_left = float(app.phone_px(EDGE_DP))
	offset_right = -float(app.phone_px(EDGE_DP))
	offset_bottom = -float(app.phone_px(GAP_DP))
	offset_top = offset_bottom - h
	host.add_child(self)
	host.resized.connect(_fit_width)
	_fit_width()
	## 2026-11-17 (the alignment probe's `⋮` failure): the strip is bottom-anchored and grows UPWARD, and it lives in the
	## gap between the app bar and the sheet. At the sheet's FULL detent that gap is a few px, so the 56 px strip rode up
	## over the app bar and, being `STOP`, swallowed taps on its search and `⋮` buttons. It now hides while the gap is
	## shorter than the strip (the sheet's own tool palette row is the tools' home there, and the map is covered anyway).
	_host = host
	host.resized.connect(_gate_height)
	minimum_size_changed.connect(_gate_height)
	_gate_height()
	## The strip grows and shrinks with its second row; the map's control row sits above it by `reserve()` and
	## re-reads that only on `phone_insets_changed`, so a height change must say so (found by `_ms5b_probe`: the
	## row overlapped a two-row strip by 14 px).
	resized.connect(func() -> void: app.phone_insets_changed.emit())
	## **A strip that comes back says so** (6T 2026-12-15, `device-6t-2026-12-15/l07_label_deleted.jpg`: after a label was deleted
	## from a raised card the undo chip sat over INSPECT and the zoom pill under the strip, two seconds later still). `ToolFan`'s
	## per-frame poll hides the whole strip while a card or the menu covers the screen and shows it when that closes, and that
	## flip announced nothing: the chip and the zoom row had been placed for `reserve()` 0 (hidden) and stayed there under a strip
	## that now reserved 62 px (reproduced on the PC with `tools/after_delete_drive.gd`). `_gate_height()` announced its own flips;
	## this covers every other writer of `visible`. Must never be the only announcement of a height change (`resized` above).
	visibility_changed.connect(func() -> void:
		if app != null and is_instance_valid(app):
			app.phone_insets_changed.emit())
	if app.has_signal("tool_armed"):
		app.tool_armed.connect(func(_id: String) -> void: refresh())
	## Ruling JY item 2: a sheet detent change shows or hides the option row (`_options_in_sheet`).
	if app.has_signal("phone_detent_changed"):
		app.phone_detent_changed.connect(func(_det: String) -> void: refresh())
	## MS-1 S4.3: wired one idle frame later. On a cold boot the shell builds this strip from `DccShell._ready()`,
	## BEFORE `DccApp._ready()` creates the bridge, so `app.bridge` is null here and the two connections were never
	## made (measured: 0 receivers after a cold phone boot, 1 after a remount, where the bridge exists), leaving a
	## strip that did not refresh after a generate or a load. A remount and a boot now both end with exactly one.
	_wire_bridge.call_deferred()
	refresh()


## True once the bridge connections exist, so a deferred call that finds them made does nothing.
var _bridge_wired := false

## Connects the strip to the bridge's `world_loaded` and `generation_finished`, once. Does nothing while the bridge
## does not exist yet or after the strip has left the tree (a swap freed it before this deferred call ran).
func _wire_bridge() -> void:
	var b = app.bridge if app != null and is_instance_valid(app) else null
	if _bridge_wired or b == null or not is_inside_tree():
		return
	_bridge_wired = true
	b.world_loaded.connect(refresh)
	b.generation_finished.connect(func(_ok: bool) -> void: refresh())


## Anchors the strip full width (less the side margins), or, when the container is wider than `MAX_W_DP`, centred at
## that width. Runs on every resize of the container (a rotation or a window change).
func _fit_width() -> void:
	var edge: float = float(app.phone_px(EDGE_DP))
	var max_w: float = float(app.phone_px(MAX_W_DP))
	var host_w: float = (get_parent() as Control).size.x
	if host_w - 2.0 * edge > max_w:
		anchor_left = 0.5
		anchor_right = 0.5
		offset_left = -max_w * 0.5
		offset_right = max_w * 0.5
	else:
		anchor_left = 0.0
		anchor_right = 1.0
		offset_left = edge
		offset_right = -edge


## The container the strip is mounted in (the phone's content gap); `_gate_height` compares its height to the strip's.
var _host: Control


## Hides the strip while its container is shorter than the strip needs (`reserve()`), shows it again when it fits. A hidden
## strip reserves 0, so the map's control row drops back down; the change is announced like any other height change.
func _gate_height() -> void:
	if _host == null or not is_instance_valid(_host):
		return
	var need: float = maxf(size.y, get_combined_minimum_size().y) - offset_bottom
	var fits: bool = _host.size.y + 0.5 >= need
	if fits != visible:
		visible = fits
		if app != null and is_instance_valid(app):
			app.phone_insets_changed.emit()


## Height in device px of the band the strip takes above the bottom of its container (its own height plus the gap
## under it); 0 while it is hidden. `ViewportHost` lifts the map's control row by it.
func reserve() -> float:
	if not visible:
		return 0.0
	return maxf(size.y, get_combined_minimum_size().y) - offset_bottom


## A 44 dp-tall pill button in the strip's idiom. Its width is its text's plus padding, floored at 44 dp.
func _make_button(text: String, primary: bool = false) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	var d: int = app.phone_tap(DccTheme.PHONE_TAP_MIN)
	b.custom_minimum_size = Vector2(d, d)
	var rest := DccTheme.pill(primary, d / 2, app.phone_px(12), app.phone_px(4))
	var lit := DccTheme.pill(primary, d / 2, app.phone_px(12), app.phone_px(4))
	lit.bg_color = DccTheme.c("accent_hover") if primary else DccTheme.c("accent_wash_2")
	var off := DccTheme.pill(false, d / 2, app.phone_px(12), app.phone_px(4))
	b.add_theme_stylebox_override("normal", rest)
	b.add_theme_stylebox_override("hover", lit)
	b.add_theme_stylebox_override("pressed", lit)
	b.add_theme_stylebox_override("disabled", off)
	b.add_theme_stylebox_override("focus", DccTheme.empty())
	b.add_theme_font_override("font", DccTheme.mono(0, true))
	b.add_theme_font_size_override("font_size", app.phone_font(DccTheme.FS_SMALL))
	var ink := DccTheme.c("accent_ink") if primary else DccTheme.c("text_bright")
	b.add_theme_color_override("font_color", ink)
	b.add_theme_color_override("font_hover_color", ink)
	b.add_theme_color_override("font_pressed_color", ink)
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	return b


## The tool-section rows for the armed tool, asked of the context broker with NO map point (the strip is not a
## gesture on the map), so a provider that reads `gx` / `gy` sees 0, which its `"tool"` rows ignore. A provider
## answers only while its own domain is the active one (the card's rule: a settlement right-clicked in CARTO gets
## CIVIL's verbs through one jump row), and the strip must show the ARMED tool's options whichever tab is lit, so
## the request is made once per domain and the rows are de-duplicated by `id` (a `"tool"` row has one provider).
## Empty while the engine is busy or the shell has no broker (a bare shell in a probe).
func _tool_rows() -> Array:
	if app.bridge != null and app.bridge.generating:
		return []
	if app.context_broker == null:
		return []
	var out: Array = []
	var seen := {}
	for dom in ["world", "civilization", "cartography"]:
		## `gx` / `gy` are present (0.0) because several providers read `req["gx"]` unconditionally; their
		## `"tool"` rows never use the point.
		var req: Dictionary = app.context_broker.build_request({"gx": 0.0, "gy": 0.0})
		req["domain"] = dom
		for row in app.context_broker.collect(req):
			var d := row as Dictionary
			if String(d.get("section", "")) == "tool" and d.has("param") and not seen.has(d.get("id", "")):
				seen[d.get("id", "")] = true
				out.append(d)
	return out


## The armed tool's draft verbs from whichever workspace drafts with it, `{}` if none does (Inspect, Measure ...).
func _verbs() -> Dictionary:
	var id := String(app.armed_tool)
	if id == "inspect":
		return {}
	for ws in app._workspaces:
		if ws.has_method("draft_verbs"):
			var v: Dictionary = ws.draft_verbs(id)
			if not v.is_empty():
				return v
	return {}


## True while tool `id`'s options are drawn by the phone's sheet and so left out of the strip: the sheet is at "half" in
## portrait (landscape's docked sheet has no half-height body over the map) and `id` is in `SHEET_HOLDS_OPTIONS`. Never true
## at "peek", where the sheet's body is hidden: that is the user's way back to the options.
func _options_in_sheet(id: String) -> bool:
	return id in SHEET_HOLDS_OPTIONS and app.phone_detent() == "half" and not app.phone_is_landscape()


## The change signature `_process` polls: armed tool, the verbs' `can` and `count`, and each option's value text.
func _signature() -> String:
	var parts: Array = [String(app.armed_tool)]
	var v := _verbs()
	parts.append("%s:%d" % [str(v.get("can", "-")), int(v.get("count", -2))])
	for row in _rows:
		parts.append(String(((row as Dictionary)["param"] as Dictionary)["value"].call()))
	if String(app.armed_tool) == "poi":
		parts.append(",".join(PackedStringArray(DccSettings.pin_recents())) + ">" + String(app.pin_armed_kind()))
	return "|".join(PackedStringArray(parts))


## Rebuilds both rows from the live state. Safe at any time; draws only what the state supports.
func refresh() -> void:
	if app == null:
		return
	var id := String(app.armed_tool)
	_hint.text = String(HINTS.get(id, ""))
	_hint.visible = not _hint.text.is_empty()
	## The disarm / re-arm button. Armed: X, disarms (arm Inspect, remembering the tool). Inspect with a remembered
	## tool: the return arrow, which re-arms it. Inspect with nothing remembered: absent, not a dead button.
	if id != "inspect":
		_disarm.text = "✕"
		_disarm.visible = true
		_disarm.accessibility_name = "Disarm %s" % id.capitalize()
		_disarm.tooltip_text = "Disarm %s (back to Inspect)" % id.capitalize()
	elif fan.can_rearm():
		_disarm.text = "↩"
		_disarm.visible = true
		_disarm.accessibility_name = "Re-arm %s" % fan.prev_tool().capitalize()
		_disarm.tooltip_text = "Re-arm %s" % fan.prev_tool().capitalize()
	else:
		_disarm.visible = false
	for c in _flow.get_children():
		_flow.remove_child(c)
		c.queue_free()
	_commit = null
	_discard = null
	_rows = _tool_rows() if id != "inspect" else []
	for row in _rows:
		_add_param_chips(row as Dictionary)
	var v := _verbs()
	_has_verbs = not v.is_empty()
	if _has_verbs:
		var can := bool(v.get("can", true))
		_commit = _make_button("Commit", true)
		_commit.disabled = not can
		_commit.accessibility_name = "Commit"
		_commit.pressed.connect(_run_verb.bind(v["commit"]))
		_flow.add_child(_commit)
		_discard = _make_button("Discard")
		_discard.disabled = not can
		_discard.accessibility_name = "Discard"
		_discard.pressed.connect(_run_verb.bind(v["discard"]))
		_flow.add_child(_discard)
	## The chips are still built (the signature and `debug_state()` read them) and only the row is left out of the layout.
	_flow.visible = _flow.get_child_count() > 0 and not _options_in_sheet(id)
	_fill_pin_recents(id)
	## No `reset_size()`: it sets the size to the MINIMUM and drops the anchors' width (the strip came out 567 px wide
	## and 510 tall at 1080 x 2340). The offsets own the size; the container grows it upward when a row appears.
	_sig = _signature()


## PP-6: the Pins tool's recents (the last eight picks, newest first, `DccSettings.pin_recents`) as one scrolling row of square
## 44 dp tiles holding the pin's picture; a tap picks it (`app.pin_pick_kind`, the palette's own pick: it arms the kind, or in
## change mode changes the pin). The armed one is lit. Empty and hidden for every other tool and while there are no recents.
func _fill_pin_recents(id: String) -> void:
	for c in _recents_row.get_children():
		_recents_row.remove_child(c)
		c.queue_free()
	var rec: Array = DccSettings.pin_recents() if id == "poi" else []
	rec = rec.filter(func(k) -> bool: return PinPalette.recent_shows(String(k)))   ## Ruling FP: no blank tile for a custom pin with no picture
	var armed := String(app.pin_armed_kind()) if id == "poi" else ""
	var d: int = app.phone_tap(DccTheme.PHONE_TAP_MIN)
	## No gap for the floating undo chip: `DccShell._place_phone_undo_chip` lifts it above this whole strip.
	for k in rec:
		var kind := String(k)
		var b := _make_button("", kind == armed)
		b.name = "Recent_" + kind
		b.icon = PinPalette.tile_texture(kind)
		b.expand_icon = true
		b.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
		b.vertical_icon_alignment = VERTICAL_ALIGNMENT_CENTER
		b.custom_minimum_size = Vector2(d, d)
		for st in ["normal", "hover", "pressed"]:
			b.add_theme_stylebox_override(st, DccTheme.pill(kind == armed, d / 2, app.phone_px(5), app.phone_px(5)))   # a tight margin so the picture fills the tile
		b.accessibility_name = "Recent pin: %s" % PinPalette.label_for(kind)
		b.tooltip_text = PinPalette.label_for(kind)
		b.pressed.connect(func() -> void: app.pin_pick_kind(kind))
		_recents_row.add_child(b)
	_recents_scroll.visible = not rec.is_empty()


## One option row as chips: a toggle (its value is "on" / "off") is one chip; a stepped value is a minus, the
## value, a plus. Each press calls the row's own `param.step(dir)` and then refreshes, so the strip never shows a
## value the provider did not just write.
func _add_param_chips(row: Dictionary) -> void:
	var p: Dictionary = row["param"]
	var label := String(row.get("label", ""))
	var val := String((p["value"] as Callable).call())
	var step: Callable = p["step"]
	if val == "on" or val == "off":
		var t := _make_button("%s %s" % [label, val], val == "on")
		t.accessibility_name = "%s %s" % [label, val]
		t.pressed.connect(func() -> void: _step(step, 1))
		_flow.add_child(t)
		return
	var minus := _make_button("−")
	minus.accessibility_name = "%s less" % label
	minus.pressed.connect(func() -> void: _step(step, -1))
	_flow.add_child(minus)
	var shown := _make_button("%s %s" % [label, val])
	shown.disabled = true  ## the value reads like a chip but is not a control: the signs step it
	_flow.add_child(shown)
	var plus := _make_button("+")
	plus.accessibility_name = "%s more" % label
	plus.pressed.connect(func() -> void: _step(step, 1))
	_flow.add_child(plus)


## Runs a stepper's callable in direction `dir` and redraws. Ignored while a generation runs, because the engine belongs
## to the worker then.
func _step(step: Callable, dir: int) -> void:
	if app.bridge != null and app.bridge.generating:
		return
	step.call(dir)
	refresh()


## Runs a draft verb the workspace handed over, then redraws (a Commit empties the draft, so Commit goes dim).
func _run_verb(cb: Callable) -> void:
	if cb.is_valid():
		cb.call()
	refresh()


## The return arrow: disarms the tool by arming Inspect from the map, which drops the phone's sheet to its peek (Ruling
## EJ item 2).
func _on_disarm_pressed() -> void:
	## Ruling EJ item 2: the return arrow arms a tool from the map, so it drops the sheet to peek.
	## A named step: closing the journey planner stalled about 2.5 s on the 6T (2026-12-15) with no node churn on the PC (0 added).
	LagLog.step_begin("disarm")
	app.call_arming_from_map(fan.toggle_inspect)
	LagLog.step_end()


## Polls about every `POLL_S` while visible: redraws when the strip's signature changed (so a value changed elsewhere
## shows). Skipped while a generation runs.
func _process(dt: float) -> void:
	_acc += dt
	if _acc < POLL_S or not is_visible_in_tree():
		return
	_acc = 0.0
	if app.bridge != null and app.bridge.generating:
		return
	if _signature() != _sig:
		refresh()


## Probe seam: what the strip shows now. Read-only; never feed it back into logic.
func debug_state() -> Dictionary:
	return {
		"hint": _hint.text, "disarm_text": _disarm.text if _disarm.visible else "",
		"options": _rows.size(), "verbs": _has_verbs,
		"commit_disabled": _commit != null and _commit.disabled,
		"flow_visible": _flow.visible,
	}
