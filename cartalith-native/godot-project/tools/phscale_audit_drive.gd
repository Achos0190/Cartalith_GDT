extends RefCounted
## Phone menu-scaling audit (owner report 2026-11-30: "some menus don't scale properly anymore"). Drives the real
## phone shell with fingers and measures every surface it opens: the MENU sheet, each of its eight menus and every
## submenu one level down, the windows their "…" rows open, and (pass 2) the other phone surfaces.
## Run, a real window: `fennara_drive.py GODOT --shell phone res://tools/phscale_audit_drive.gd --dll … --out …` (450 x 975
## at density 1.094). The 2026-11-30 runs added two forms to a private copy of that launcher's `FORMS` table:
## `"phone384": [--resolution 450x975 -- --force-touch --density 1.171875]` (the 384 x 832 dp phone this monitor shows)
## and `"phoneland": [--resolution 1600x960 -- --force-touch --density 2.8125]` (a 569 x 341 dp landscape phone, unit 2.33).
## Run at a handset's real pixels (1080 x 2340 at 2.8125, unit 2.62, the 6T class): `tools/phscale_vp_host.tscn`, which
## hosts the shell in a SubViewport (see its header). A unit near 1 hides a double scale (44 x 1.09^2 is 52 px), so the
## 6T-class run is the one that matters.
## `PHS_PASS` = menus | other | all (default) | quick (only the surfaces the 2026-11-30 fixes touch, for mutant runs,
## `tools/phscale_mutants.py`) | debugtl | debuggr (headless size dumps of the timeline row and Generation rules);
## `PHS_ONLY` = a comma list of menu names to limit the menus walk.
## Each surface prints one "PHS|SURF|<tag>|…" line with what was measured, and one "PHS|BAD|<tag>|…" line per defect:
##   SMALLFONT  a drawn text whose physical px divided by the phone unit is under 8 (an unscaled 11-13 px font reads
##              about 5 at a unit of 2.3, a scaled one 11-13): the "not scaled" signature, independent of density;
##   SMALLTAP   an enabled tappable control under 44 units on an axis it is tapped on (height always; width unless it
##              is a field or slider), with 1 px of rounding;
##   OFFSCREEN  a visible window, popup or tappable control reaching past the screen and not inside a scroller that is
##              itself on screen;
##   POPUP      a visible PopupMenu whose item font is under 8 units (an unscaled stock menu on the phone);
##   STEPSIZE   a slider's phone -/+ (`DccWidgets._step_button`) not 43-50 units wide (scaled twice it is 115).
## Defects already on the bare map (the "base" surface) are printed once, not again under every surface over it.
## Measured in the shell viewport's physical pixels through `CanvasItem.get_screen_transform()` (which carries every
## embedded window's position and content scale). Navigation that is set-up, not the thing measured, is said so where it
## happens (a sheet's scroll, a detent, a broker request for the card kinds other than a held settlement).
## Protects: `DccWidgets.slider()`'s step-button unit and `_step_button`'s glyph size, `app.gd::_fill_phone_timeline_row`'s
## type, `StylusTester.open_in_window` and `_build_ui`'s phone column, `GenerationRulesWindow`'s phone preset row, table
## scroll and status wrap, `phone_menu.gd`'s screen-title ellipsis. Never asserts a constant against itself.

const MENUS := ["File", "Edit", "Assets", "Records", "Story", "Preferences", "Window", "Help"]
## Rows that would leave the session, block on an OS file dialog or change the world: never pressed by this audit.
const SKIP := ["new world", "open", "save", "quit", "import", "export", "close", "load", "exit", "revert",
	"delete", "clear", "reset", "print", "restart", "generate", "recompute", "re-test", "forget", "remove",
	"undo", "redo", "duplicate", "rename", "switch", "continue", "worlds"]
const FONT_FLOOR_UNITS := 8.0  ## see SMALLFONT above: halfway between an unscaled (≈5) and the smallest scaled (≈9) font
const TAP_UNITS := 44.0        ## DccTheme.PHONE_TAP_MIN, written as a literal (the canvas TARGETS card's 44 dp)

var _ctx
var _app
var _scale := Vector2.ONE
var _unit := 1.0
var _density := 1.0
var _scr := Vector2.ZERO
var _bad := 0
var _shots := 0


## One log line, prefixed `PHS|` so a reader can grep the run's own output from the engine's.
func _l(s: String) -> void:
	_ctx.log("PHS|%s" % s)


## Waits `n` process frames of the shell's tree.
func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


## A finger down or up at `p` (physical px). In the real window it goes through `Input.parse_input_event`, which also
## emulates the mouse as a handset does; inside the `--vp` host's SubViewport both events are pushed into it, as
## `ia5_ring_card_drive.gd::_touch_at` does (`push_input` emulates nothing).
func _touch(p: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = p * _scale
	if not _hosted:
		Input.parse_input_event(t)
		return
	var vp: Viewport = _app.get_viewport()
	vp.push_input(t)
	var m := InputEventMouseButton.new()
	m.device = InputEvent.DEVICE_ID_EMULATION
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = down
	m.position = p
	m.global_position = p
	m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	vp.push_input(m)
	_last_touch = p


var _hosted := false
var _step_sizes: Array = []   ## every slider step button's width in units, for the run's summary line
var _last_touch := Vector2.ZERO


## A finger tap at `p` (physical px): down, three frames, up, then eight frames for the shell to react.
func _tap(p: Vector2) -> void:
	_touch(p, true)
	await _frames(3)
	_touch(p, false)
	await _frames(8)


## The centre of a `DriveCtx.dump_ui` entry's rect.
func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


## The drawn control whose text is `t` (exact first, then prefix), lowest on screen when `lowest`, else the first
## found below `lo` px.
func _find(t: String, lowest := false, lo := 0.0) -> Dictionary:
	var want := t.to_lower().trim_suffix("…").strip_edges()
	for exact in [true, false]:
		var best := {}
		for e in DriveCtx.dump_ui(_ctx):
			var s := str(e["text"]).to_lower().trim_suffix("…").strip_edges()
			if s == "" or float(e["rect"][1]) < lo:
				continue
			if (s == want) if exact else s.begins_with(want):
				if best.is_empty() or (lowest and float(e["rect"][1]) > float(best["rect"][1])):
					best = e
					if not lowest:
						break
		if not best.is_empty():
			return best
	return {}


## Taps the drawn control whose text is `t` (see `_find`); false, logged as TAP-MISS, when none is drawn.
func _tap_text(t: String, lowest := false, lo := 0.0) -> bool:
	var e := _find(t, lowest, lo)
	if e.is_empty():
		_l("TAP-MISS|%s" % t)
		return false
	await _tap(_c(e))
	return true


## The phone's MENU sheet (`phone_menu.gd`), or null off the phone.
func _pm():
	return _app.get("_phone_menu")


## Teardown between surfaces (never measured): closes the MENU sheet and peek card, hides every open window, and
## closes the phone overlays, the quick drawer and the sim strip a surface may leave up.
func _close_all() -> void:
	var pm = _pm()
	if pm != null and pm.is_open():
		pm.close()
	if pm != null and pm.has_method("_dismiss_peek_card") and bool(pm.get("_peek_open")):
		pm._dismiss_peek_card()
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		if (w as Window).visible and w != _app.get_window():
			(w as Window).hide()   ## teardown between surfaces only: each was measured before this
	if _app.has_method("_close_all_phone_overlays"):
		_app._close_all_phone_overlays()
	## Teardown of the other phone overlays a surface may leave up: the quick drawer and the sim strip.
	var qp = _app.get("phone_quick")
	if qp != null and qp.drawer() != null:
		qp.drawer().close_if_open()
	if _app.has_method("set_phone_sim_strip_open"):
		_app.set_phone_sim_strip_open(false)
	await _ctx.wait(0.4)


## Opens MENU with a finger on the bottom tab.
func _open_menu_sheet() -> bool:
	await _close_all()
	var pm = _pm()
	## A first tap can be eaten by a coach tip's dismissal: up to three taps, each logged.
	for k in 3:
		await _tap_text("MENU", true)
		await _ctx.wait(0.5)
		if pm != null and pm.is_open():
			return true
		_l("NOTE|MENU tap %d did not open the sheet" % k)
	return false


# ---------------------------------------------------------------------------------------------------------------------
# Measurement
# ---------------------------------------------------------------------------------------------------------------------

## Physical-pixel rect of control `c` in the shell's own viewport (the root window, or the `--vp` host's SubViewport).
## `get_screen_transform()` chains every embedded window's position and content scale up to the embedder, and both
## embedders here embed their subwindows, so it stops there: it does NOT include the OS window's position (the first cut
## subtracted that and read every rect 40 x 21 px up and left; `DriveCtx.rect_of` is the same transform).
func _phys(c: Control) -> Rect2:
	var t := c.get_screen_transform()
	return Rect2(t.origin, c.size * t.get_scale())


## Physical px per authored px of `c` (its window's content scale chained to the shell viewport).
func _phys_scale(c: CanvasItem) -> float:
	return c.get_screen_transform().get_scale().y


## True when the nearest scroller above `c` (below its window) is itself wholly on screen, so `c` past the top or
## bottom edge is scrolled away rather than lost.
func _in_onscreen_scroller(c: Control) -> bool:
	var n: Node = c.get_parent()
	while n != null and not (n is Window):
		if n is ScrollContainer:
			var r := _phys(n as Control)
			return r.position.x >= -1.0 and r.position.y >= -1.0 and r.end.x <= _scr.x + 1.0 and r.end.y <= _scr.y + 1.0
		n = n.get_parent()
	return false


## True when an ancestor scroller (below `c`'s window) scrolls sideways, so content past the screen's side edges is
## reachable there by design (the phone tool sheet, `DccShell.phone_fit(..., wide = true)`).
func _in_hscroller(c: Control) -> bool:
	var n: Node = c.get_parent()
	while n != null and not (n is Window):
		if n is ScrollContainer and (n as ScrollContainer).horizontal_scroll_mode != ScrollContainer.SCROLL_MODE_DISABLED:
			return true
		n = n.get_parent()
	return false


## True when `c` is visible in the tree and its window is shown.
func _visible_in_window(c: Control) -> bool:
	if not c.is_visible_in_tree():
		return false
	var w := c.get_window()
	return w != null and w.visible


## The text a control draws (a field's placeholder when it is empty), or "" for a control that draws none.
func _text_of(c: Control) -> String:
	if c is Label:
		return (c as Label).text
	if c is Button:
		return (c as Button).text
	if c is LineEdit:
		return (c as LineEdit).text if (c as LineEdit).text != "" else (c as LineEdit).placeholder_text
	if c is RichTextLabel:
		return (c as RichTextLabel).get_parsed_text().substr(0, 40)
	return ""


## True for an enabled control a finger operates: buttons, fields, sliders, and `phone_menu.gd`'s rows (a
## `PanelContainer` that takes its press through `gui_input`). A scroller's bar is not one.
func _is_tappable(c: Control) -> bool:
	if c.mouse_filter == Control.MOUSE_FILTER_IGNORE:
		return false
	if c is BaseButton:
		return not (c as BaseButton).disabled
	if c is ScrollBar:
		return false   ## a scroller's bar is not a tap target on a touch form (the list is dragged)
	if c is LineEdit or c is TextEdit or c is Range:
		return true
	## phone_menu.gd rows are PanelContainers that take the press through gui_input.
	return c is PanelContainer and c.mouse_filter == Control.MOUSE_FILTER_STOP and not c.gui_input.get_connections().is_empty()


## Defects already present on the bare map (`_audit("base")`) are printed once there and not again under every
## surface drawn over it: key = kind + node path.
var _base_bad := {}
var _recording_base := false


## Prints one defect and counts it; a defect already recorded on the base surface (same kind and node) is skipped.
func _bad_line(tag: String, kind: String, what: String, path: String = "") -> void:
	var key := kind + "|" + path
	if path != "" and not _recording_base and _base_bad.has(key):
		return
	if _recording_base and path != "":
		_base_bad[key] = true
	_bad += 1
	_l("BAD|%s|%s|%s" % [tag, kind, what])


## Measures every visible control and window and prints the surface line plus one line per defect.
func _audit(tag: String) -> void:
	await _frames(4)
	_shots += 1
	var shot := "phs_%02d_%s" % [_shots, tag.replace("/", "_").replace(" ", "_").replace("…", "").replace(">", "-").replace(":", "")]   ## a file name: no '>' or ':' on Windows
	await _ctx.capture(shot, 2600)   ## awaited: the frame must be this surface, not the next step's
	var n_text := 0
	var n_tap := 0
	var fonts: Array = []
	var bad_before := _bad
	var seen_win := {}
	for n in _app.get_tree().root.find_children("*", "", true, false):
		if n is Window and n != _app.get_window() and (n as Window).visible:
			var w := n as Window
			## Embedded in the shell's own viewport (`Window.get_embedder()` is not bound to GDScript): its
			## `position` and `size` are then in that viewport's pixels.
			var embedder_root: bool = w.get_parent() != null and w.get_parent().get_viewport() == _app.get_viewport()
			var wr := Rect2(Vector2(w.position), Vector2(w.size))
			seen_win[w] = true
			var wdesc := "%s %s csf=%.3f rect=%s" % [w.get_class(), w.name, w.content_scale_factor, str(wr)]
			if embedder_root and (wr.position.x < -1 or wr.position.y < -1 or wr.end.x > _scr.x + 1 or wr.end.y > _scr.y + 1):
				_bad_line(tag, "OFFSCREEN", "window " + wdesc)
			if w is PopupMenu:
				var p := w as PopupMenu
				var inner: Control = null
				for ch in p.get_children(true):
					if ch is Control:
						inner = ch
						break
				var s := _phys_scale(inner) if inner != null else p.content_scale_factor
				var fpx := float(p.get_theme_font_size("font_size")) * s
				_l("POPUP|%s|%s fs=%d phys=%.1f units=%.1f items=%d" % [tag, wdesc, p.get_theme_font_size("font_size"), fpx, fpx / _unit, p.item_count])
				if fpx / _unit < FONT_FLOOR_UNITS:
					_bad_line(tag, "POPUP", "%s font %.1f px = %.1f units" % [wdesc, fpx, fpx / _unit])
			else:
				var cm := w.get_contents_minimum_size()
				_l("WINDOW|%s|%s title=%s min=%s" % [tag, wdesc, w.title, str(cm)])
		if not (n is Control):
			continue
		var c := n as Control
		if not _visible_in_window(c):
			continue
		var r := _phys(c)
		if r.size.x < 1.0 or r.size.y < 1.0:
			continue
		var on_screen := r.intersects(Rect2(Vector2.ZERO, _scr))
		if not on_screen:
			continue
		## Clipped by an ancestor (a scroller, a clip_contents panel): only the part inside it is drawn.
		var clip := Rect2(Vector2.ZERO, _scr)
		var a: Node = c.get_parent()
		while a != null and not (a is Window):
			if a is Control and ((a as Control).clip_contents or a is ScrollContainer):
				clip = clip.intersection(_phys(a as Control))
			a = a.get_parent()
		if not clip.intersects(r):
			continue
		var txt := _text_of(c)
		if txt.strip_edges() != "":
			var key := "normal_font_size" if c is RichTextLabel else "font_size"
			var fpx := float(c.get_theme_font_size(key)) * _phys_scale(c)
			fonts.append(fpx / _unit)
			n_text += 1
			if fpx / _unit < FONT_FLOOR_UNITS:
				_bad_line(tag, "SMALLFONT", "%s '%s' %.1f px = %.1f units at %s" % [c.get_class(), txt.substr(0, 30), fpx, fpx / _unit, str(c.get_path()).substr(0, 140)], str(c.get_path()))
		## A slider's phone -/+ (`DccWidgets._step_button`, meta `slider_step_button`) is 44 units square: drawn at
		## 44 x the phone unit physical px, once. Scaled twice it is 44 x unit^2 (115 units at a unit of 2.62).
		if c is Button and c.has_meta("slider_step_button"):
			var su := r.size.x / _unit
			_step_sizes.append(su)
			if su > 50.0 or su < 43.0:
				_bad_line(tag, "STEPSIZE", "'%s' %.0fx%.0f px = %.1f units wide (44 wanted) at %s" % [(c as Button).text, r.size.x, r.size.y, su, str(c.get_path()).substr(0, 140)], str(c.get_path()))
		if _is_tappable(c):
			n_tap += 1
			var fl := TAP_UNITS * _unit - 1.0
			var check_w := not (c is LineEdit or c is TextEdit or c is Range)
			if r.size.y < fl or (check_w and r.size.x < fl):
				_bad_line(tag, "SMALLTAP", "%s '%s' %.0fx%.0f px (floor %.0f) at %s" % [c.get_class(), txt.substr(0, 24), r.size.x, r.size.y, fl + 1.0, str(c.get_path()).substr(0, 140)], str(c.get_path()))
			## Past a side edge is a defect unless a sideways scroller holds it; past the top or bottom only when no
			## on-screen scroller holds it (a long list scrolled away is not a defect).
			var side_out := (r.position.x < -1 or r.end.x > _scr.x + 1) and not _in_hscroller(c)
			var vert_out := (r.position.y < -1 or r.end.y > _scr.y + 1) and not _in_onscreen_scroller(c)
			if side_out or vert_out:
				_bad_line(tag, "OFFSCREEN", "%s '%s' rect %s at %s" % [c.get_class(), txt.substr(0, 24), str(r), str(c.get_path()).substr(0, 140)], str(c.get_path()))
	fonts.sort()
	var med: float = fonts[fonts.size() / 2] if not fonts.is_empty() else -1.0
	var lo: float = fonts[0] if not fonts.is_empty() else -1.0
	_l("SURF|%s|frame=%s texts=%d taps=%d font_units min=%.1f median=%.1f windows=%d bad=%d" % [tag, shot, n_text, n_tap, lo, med, seen_win.size(), _bad - bad_before])


# ---------------------------------------------------------------------------------------------------------------------
# Pass 1: MENU and every menu, submenu and "…" window
# ---------------------------------------------------------------------------------------------------------------------

## The eight bar menus' `PopupMenu`s by title (the phone builds the bar hidden; MENU draws these popups as rows).
func _menu_popups() -> Dictionary:
	var out := {}
	for mb in _app.find_children("*", "MenuButton", true, false):
		var t := String((mb as MenuButton).text)
		if t in MENUS and not out.has(t):
			out[t] = (mb as MenuButton).get_popup()
	return out


## A popup row's text as the MENU sheet draws it (the desktop's own submenu arrow removed).
func _clean(s: String) -> String:
	return s.replace("▸", "").strip_edges()


## True for a row this audit must never press (`SKIP`): it would leave the session, open an OS dialog or change the world.
func _skip(label: String) -> bool:
	var l := label.to_lower()
	for k in SKIP:
		if l.begins_with(k) or l.contains(" " + k):
			return true
	return false


## Pass 1: MENU's root, each of the eight menus (top and scrolled to the end), every submenu one level down and every
## "…" row's window, including those one submenu further down, each reached by finger taps from a fresh MENU.
func _menus_pass() -> void:
	if not await _open_menu_sheet():
		_bad_line("menu", "NAV", "MENU did not open")
		return
	await _audit("MENU-root")
	## scroll the root to its end too
	var pops := _menu_popups()
	var only := OS.get_environment("PHS_ONLY")
	for m in MENUS:
		if only != "" and not (m in only.split(",")):
			continue
		if not pops.has(m):
			_bad_line(m, "NAV", "no popup for menu")
			continue
		var p: PopupMenu = pops[m]
		await _open_menu_sheet()
		if not await _scroll_to_tap(m):
			continue
		await _ctx.wait(0.4)
		await _audit("%s" % m)
		await _scroll_end_audit("%s-end" % m)
		## submenus one level down, and "…" rows
		var rows: Array = []
		for i in p.item_count:
			if p.is_item_separator(i) or p.is_item_disabled(i):
				continue
			var label := _clean(p.get_item_text(i))
			var sub := p.get_item_submenu_node(i)
			if sub != null:
				rows.append(["sub", label, sub])
			elif label.ends_with("…") and not _skip(label):
				rows.append(["win", label, null])
		for r in rows:
			await _open_menu_sheet()
			await _scroll_to_tap(m)
			await _ctx.wait(0.3)
			if not await _scroll_to_tap(String(r[1])):
				continue
			await _ctx.wait(0.8)
			await _audit("%s>%s" % [m, r[1]])
			if r[0] == "sub":
				var sp := r[2] as PopupMenu
				var tag_sub := "%s>%s" % [m, r[1]]
				await _scroll_end_audit(tag_sub + "-end")
				## windows one level further down (Records ▸ … etc.)
				var sub_rows: Array = []
				for j in sp.item_count:
					var sl := _clean(sp.get_item_text(j))
					if not sp.is_item_separator(j) and not sp.is_item_disabled(j) and sp.get_item_submenu_node(j) == null and sl.ends_with("…") and not _skip(sl):
						sub_rows.append(sl)
				for sl in sub_rows:
					await _open_menu_sheet()
					await _scroll_to_tap(m)
					await _ctx.wait(0.3)
					if not await _scroll_to_tap(String(r[1])):
						continue
					await _ctx.wait(0.4)
					if await _scroll_to_tap(String(sl)):
						await _ctx.wait(0.8)
						await _audit("%s>%s>%s" % [m, r[1], sl])
	await _close_all()


## The sheet's scroller (the deepest visible ScrollContainer in phone_menu).
func _sheet_scroll() -> ScrollContainer:
	var pm = _pm()
	if pm == null:
		return null
	var best: ScrollContainer = null
	for s in (pm as Node).find_children("*", "ScrollContainer", true, false):
		if (s as ScrollContainer).is_visible_in_tree():
			best = s
	return best


## Measures the open sheet again with its list at the end (the scroll is navigation set-up, see `_scroll_to_tap`).
func _scroll_end_audit(tag: String) -> void:
	var sc := _sheet_scroll()
	if sc == null:
		return
	var vb := sc.get_v_scroll_bar()
	if vb.max_value - vb.page <= 1.0:
		return
	sc.scroll_vertical = int(vb.max_value)   ## navigation set-up, see `_scroll_to_tap`
	await _ctx.wait(0.4)
	await _audit(tag)


## A one-finger drag from `a` to `b` in eight steps (screen drags, with the emulated mouse when hosted).
func _drag(a: Vector2, b: Vector2) -> void:
	_touch(a, true)
	await _frames(2)
	for k in range(1, 9):
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = a.lerp(b, k / 8.0) * _scale
		d.relative = (b - a) / 8.0 * _scale
		if _hosted:
			_app.get_viewport().push_input(d)
			var mm := InputEventMouseMotion.new()
			mm.device = InputEvent.DEVICE_ID_EMULATION
			mm.position = d.position
			mm.global_position = d.position
			mm.relative = d.relative
			mm.button_mask = MOUSE_BUTTON_MASK_LEFT
			_app.get_viewport().push_input(mm)
		else:
			Input.parse_input_event(d)
		await _frames(1)
	_touch(b, false)
	await _frames(6)


## Taps the row `label` in the sheet. A row below the fold is first brought on screen by setting the sheet's
## `scroll_vertical` (navigation set-up, never the measured thing: synthetic drags did not move this scroller), then
## tapped with a finger like any other row.
func _scroll_to_tap(label: String) -> bool:
	var want := label.to_lower().trim_suffix("…").strip_edges()
	var sc := _sheet_scroll()
	if sc != null:
		var hit: Control = null
		for exact in [true, false]:
			for n in sc.find_children("*", "Label", true, false):
				var t := String((n as Label).text).to_lower().trim_suffix("…").strip_edges()
				if t != "" and ((t == want) if exact else t.begins_with(want)):
					hit = n
					break
			if hit != null:
				break
		if hit != null:
			var content := sc.get_child(0) as Control
			var y := (hit.get_global_transform() * Vector2.ZERO).y - (content.get_global_transform() * Vector2.ZERO).y
			sc.scroll_vertical = maxi(0, int(y - sc.size.y * 0.3))
			await _frames(4)
			var r := _phys(hit)
			await _tap(r.get_center())
			return true
	var e := _find(label, false, 60.0)
	if not e.is_empty():
		await _tap(_c(e))
		return true
	_l("TAP-MISS|%s" % label)
	return false


## Entry point (Fennara's runtime context, or `phscale_vp_host.gd`'s stand-in): reads the form, makes a world,
## measures the bare map, then runs the pass `PHS_PASS` names and prints `DONE bad=<n>`.
func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var cv: Vector2 = _app.get_viewport().get_visible_rect().size
	_hosted = _app.get_viewport() is SubViewport
	_scale = Vector2.ONE if _hosted else Vector2(DisplayServer.window_get_size()) / cv
	_scr = cv * _scale
	_unit = DccTheme.phone_scale()
	_density = float(_app._density()["value"]) if _app.has_method("_density") else 1.0
	_l("FORM|phone=%s screen=%s canvas=%s unit=%.4f density=%.4f dp=%s" % [str(DccTheme.is_phone()), str(_scr), str(cv), _unit, _density, str(DccTheme.layout().get("dp", Vector2.ZERO))])
	if not DccTheme.is_phone():
		_bad_line("boot", "FORM", "did not boot as a phone")
	await _start_world()
	await _close_all()
	var pass_ := OS.get_environment("PHS_PASS")
	if not pass_.begins_with("debug"):   ## the size dumps run headless, where a capture never returns
		_recording_base = true
		await _audit("base")
		_recording_base = false
	if pass_ in ["", "all", "menus"]:
		await _menus_pass()
	if pass_ in ["", "all", "other"]:
		await _other_pass()
	if pass_ == "quick":
		await _quick_pass()
	if pass_ == "debugst":
		var t = StylusTester.open_in_window(_app)
		await _ctx.wait(1.0)
		for b in (t as Node).find_children("*", "Button", true, false):
			var r := _phys(b as Control)
			_l("STDBG|%s rect=%s inside=%s" % [(b as Button).text, str(r), str(Rect2(Vector2.ZERO, _scr).encloses(r))])
	if pass_ == "debuggr":
		_app.generation_rules_window.open()
		await _ctx.wait(1.0)
		var w: Window = _app.generation_rules_window
		_l("GRDBG|window size=%s csf=%.3f contents_min=%s" % [str(w.size), w.content_scale_factor, str(w.get_contents_minimum_size())])
		var stack: Array = [[w, 0]]
		while not stack.is_empty():
			var it: Array = stack.pop_back()
			var nd: Node = it[0]
			for c in nd.get_children():
				if c is Control and (c as Control).visible:
					var mx := (c as Control).get_combined_minimum_size().x
					if mx > 300.0 and int(it[1]) < 12:
						_l("GRDBG|%s%s %s min_x=%.0f cms=%s" % ["  ".repeat(int(it[1])), c.get_class(), c.name, mx, str((c as Control).custom_minimum_size)])
						stack.append([c, int(it[1]) + 1])
	if pass_ == "debugtl":
		_app.select_domain("civilization")
		await _ctx.wait(1.0)
		var row: Control = _app.timeline_row
		var n: Node = row
		while n != null and n != _app:
			if n is Control:
				_l("TLDBG|anc %s %s size=%s min=%s cmin=%s" % [n.get_class(), n.name, str((n as Control).size), str((n as Control).custom_minimum_size), str((n as Control).get_combined_minimum_size())])
			n = n.get_parent()
		for c in row.get_children():
			_l("TLDBG|child %s '%s' size=%s min=%s cmin=%s fs=%d fitted=%s" % [c.get_class(), str(c.get("text")), str((c as Control).size), str((c as Control).custom_minimum_size), str((c as Control).get_combined_minimum_size()), (c as Control).get_theme_font_size("font_size"), str(c.has_meta("_phone_fitted"))])
	_step_sizes.sort()
	_l("STEPS|n=%d min=%s max=%s" % [_step_sizes.size(), str(_step_sizes[0]) if not _step_sizes.is_empty() else "-", str(_step_sizes[-1]) if not _step_sizes.is_empty() else "-"])
	_l("DONE bad=%d" % _bad)


## Set-up only: dismisses the boot worlds list with taps, then generates a small world through the bridge (seed 24601).
func _start_world() -> void:
	for _i in 80:
		if not _find("+ NEW WORLD").is_empty() or not _find("Continue without a world").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("CANCEL")
	if _find("+ NEW WORLD").is_empty() == false:
		await _tap(_c(_find("+ NEW WORLD")))
		await _ctx.wait(0.8)
		e = _find("CANCEL")
		if not e.is_empty():
			await _tap(_c(e))
	await _ctx.wait(1.0)
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 400.0, "grid_w": 256, "grid_h": 164, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _ctx.wait(0.5)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(2.0)
	_l("WORLD|%s" % str(bool(bridge.has_world)))


# ---------------------------------------------------------------------------------------------------------------------
# Pass 2: the other phone surfaces (filled in after pass 1)
# ---------------------------------------------------------------------------------------------------------------------

## Pass 2: the domain sheets, the Layers button's popover, the app bar's ⋮ popover, MENU's Quick with a pin and the
## drawer it mounts, the domain and tool fans, the context card per kind, the reading sheet and the timeline.
func _other_pass() -> void:
	await _close_all()
	## The domain sheets (the phone's docks), where every `DccWidgets.slider()` row draws its -/+ steppers: the bottom
	## tab tapped with a finger, then the sheet set to its full detent (`set_phone_detent`, navigation set-up) and its
	## scroller taken to the end.
	for dom in [["world", "GENERATE"], ["civilization", "CIVIL"], ["cartography", "CARTO"]]:
		await _close_all()
		_app.select_domain(String(dom[0]))
		await _ctx.wait(0.5)
		var tab := _find(String(dom[1]), true, _scr.y * 0.85)
		if not tab.is_empty():
			await _tap(_c(tab))
			await _ctx.wait(0.6)
		if _app.has_method("set_phone_detent"):
			_app.set_phone_detent("full")
			await _ctx.wait(0.8)
		await _audit("dock-%s-full" % String(dom[0]))
		var dsc = _app.get("_left_dock_scroll")
		if dsc != null and (dsc as ScrollContainer).is_visible_in_tree():
			var vb := (dsc as ScrollContainer).get_v_scroll_bar()
			(dsc as ScrollContainer).scroll_vertical = int(vb.max_value * 0.5)
			await _ctx.wait(0.4)
			await _audit("dock-%s-mid" % String(dom[0]))
	await _close_all()
	## The map's Layers button (the popover Window ▸ Layers… also opens).
	var lb = _app.viewport.get("_layers_btn") if _app.get("viewport") != null else null
	if lb != null and (lb as Control).is_visible_in_tree():
		await _tap(_phys(lb as Control).get_center())
		await _ctx.wait(0.8)
		await _audit("layers-popover-from-button")
	await _close_all()
	## The app bar's ⋮ popover.
	if await _tap_text("⋮"):
		await _ctx.wait(0.5)
		await _audit("overflow-popover")
	await _close_all()
	## MENU ▸ Quick with a pin (a hold on MENU ▸ Help ▸ About pins it, IA-1), then the drawer it mounts.
	if await _open_menu_sheet() and await _tap_text("Help", false, 60.0):
		await _ctx.wait(0.4)
		var e := _find("About", false, 60.0)
		if not e.is_empty():
			_touch(_c(e), true)
			await _app.get_tree().create_timer(0.9).timeout
			_touch(_c(e), false)
			await _ctx.wait(0.6)
	if await _open_menu_sheet():
		await _audit("MENU-root-with-pin")
	await _close_all()
	var dr = _app.phone_quick.drawer() if _app.get("phone_quick") != null else null
	if dr != null and dr.grip() != null and (dr.grip() as Control).is_visible_in_tree():
		await _tap(_phys(dr.grip()).get_center())
		await _ctx.wait(0.8)
		await _audit("quick-drawer")
	else:
		_l("NOTE|no quick drawer grip mounted")
	await _close_all()
	## The domain fan: a hold on the domain cell.
	var dom = _app.get("_domain_cell") if _app.get("_domain_cell") != null else null
	var de := {}
	for t in ["WORLD", "CIVIL", "CARTO", "GENERATE"]:
		de = _find(t, true, _scr.y * 0.6)
		if not de.is_empty():
			break
	if not de.is_empty():
		_touch(_c(de), true)
		await _app.get_tree().create_timer(0.8).timeout
		await _frames(4)
		await _audit("domain-fan-held")
		_touch(_c(de), false)
		await _ctx.wait(0.5)
	await _close_all()
	## The tool fan: a hold on the tool pill (tool_fan.gd draws itself; its frame is the evidence).
	var fan = _app.get("_tool_fan")
	if fan != null:
		var pr: Rect2 = fan.pill_global_rect()
		_l("TOOLFAN|pill %s" % str(pr))
		if pr.size.x > 0.0:
			## "Press and slide up opens a half-fan" (tool_fan.gd's header): a finger down on the pill, dragged up.
			var a := pr.get_center()
			_touch(a, true)
			await _frames(3)
			for k in range(1, 7):
				var d := InputEventScreenDrag.new()
				d.index = 0
				d.position = a - Vector2(0, 20.0 * _unit * k)
				d.relative = Vector2(0, -20.0 * _unit)
				if _hosted:
					_app.get_viewport().push_input(d)
					var mm := InputEventMouseMotion.new()
					mm.device = InputEvent.DEVICE_ID_EMULATION
					mm.position = d.position
					mm.global_position = d.position
					mm.relative = d.relative
					mm.button_mask = MOUSE_BUTTON_MASK_LEFT
					_app.get_viewport().push_input(mm)
				else:
					d.position *= _scale
					Input.parse_input_event(d)
				await _frames(2)
			await _frames(4)
			_l("TOOLFAN|open=%s bounds=%s state=%s" % [str(fan.is_open()), str(fan.fan_bounds_rect()), str(fan.debug_state())])
			var fb: Rect2 = fan.fan_bounds_rect()
			## The fan is a HALF fan (every slot is on or above the pill's row, `ToolFan.FAN`): the full circle `fan_bounds_rect()` answers
			## is twice what is drawn, and its lower half reaches past the screen in landscape without drawing anything there.
			var half := Rect2(fb.position, Vector2(fb.size.x, fb.size.y * 0.5 + fan.SLOT_D * 0.5 * float(_app.phone_scale())))
			if fan.is_open() and (half.position.x < -1 or half.position.y < -1 or half.end.x > _scr.x + 1 or half.end.y > _scr.y + 1):
				_bad_line("tool-fan", "OFFSCREEN", "fan bounds %s (half fan %s)" % [str(fb), str(half)])
			await _audit("tool-fan-held")
			_touch(pr.get_center(), false)
			await _ctx.wait(0.5)
	await _close_all()
	## The context (peek) card per kind: settlement and river by a real hold on the map; the rest presented from a
	## broker request built for that kind (set-up; what is measured is the phone sheet that draws it).
	await _cards()
	## The selection / reading sheet: Measure armed, two taps on the map (g15's path).
	await _close_all()
	_app.select_domain("world")
	_app.arm_tool("measure")
	await _ctx.wait(0.4)
	await _tap(Vector2(_scr.x * 0.25, _scr.y * 0.2))
	await _tap(Vector2(_scr.x * 0.7, _scr.y * 0.33))
	await _ctx.wait(0.8)
	await _audit("reading-sheet-peek")
	_app.arm_tool("inspect")
	await _close_all()
	## The timeline strip and its L2 sheet.
	await _timeline()
	await _close_all()


## `PHS_PASS=quick`: only the surfaces this audit's fixes touch, each reached the way the full pass reaches it, so a
## mutant costs one short run: the CARTO dock (its `slider()` rows' -/+), the Layers popover from the map button,
## Records ▸ Generation rules…, Preferences ▸ Stylus ▸ Stylus tester…, and the CIVIL timeline row.
func _quick_pass() -> void:
	await _close_all()
	_app.select_domain("cartography")
	await _ctx.wait(0.5)
	var tab := _find("CARTO", true, _scr.y * 0.85)
	if not tab.is_empty():
		await _tap(_c(tab))
		await _ctx.wait(0.6)
	_app.set_phone_detent("full")
	await _ctx.wait(0.8)
	await _audit("dock-cartography-full")
	var dsc = _app.get("_left_dock_scroll")
	if dsc != null and (dsc as ScrollContainer).is_visible_in_tree():
		(dsc as ScrollContainer).scroll_vertical = int((dsc as ScrollContainer).get_v_scroll_bar().max_value * 0.5)
		await _ctx.wait(0.4)
		await _audit("dock-cartography-mid")
	await _close_all()
	_app.select_domain("world")
	await _ctx.wait(0.5)
	var lb = _app.viewport.get("_layers_btn")
	if lb != null and (lb as Control).is_visible_in_tree():
		await _tap(_phys(lb as Control).get_center())
		await _ctx.wait(0.8)
		await _audit("layers-popover-from-button")
	for path in [["Records", "Generation rules…"], ["Preferences", "Application", "Stylus", "Stylus tester…"],
			["Preferences", "Performance", "Fallback when VRAM full"], ["Edit", "Search…"]]:
		await _open_menu_sheet()
		var ok := true
		for step in path:
			ok = ok and await _scroll_to_tap(String(step))
			await _ctx.wait(0.5)
		if ok:
			await _audit(">".join(path))
	await _close_all()
	_app.select_domain("civilization")
	await _ctx.wait(0.6)
	await _audit("timeline-row-civil")
	_geom("timeline-row-civil")
	await _ladder_levels()
	await _close_all()


## One `PHS|GEOM` line per shell column child: where the phone chrome's column puts the tool sheet, timeline bar, nav and gesture inset
## (screen px, y range, height, minimum height), so an OFFSCREEN nav names the child that does not fit.
func _geom(tag: String) -> void:
	var nav: Control = _app.get("_phone_menu_bar")
	if nav == null or not is_instance_valid(nav):
		return
	var col := nav.get_parent() as Control
	for c in col.get_children():
		if c is Control and (c as Control).visible:
			var r := _phys(c as Control)
			_l("GEOM|%s|%s y %.0f..%.0f h %.0f min_h %.0f" % [tag, str(c.name), r.position.y, r.end.y, r.size.y, (c as Control).get_combined_minimum_size().y])


## The phone's timeline row tapped with a finger (it opens the sim strip and the ladder in it), then the ladder taken
## up to L1 and L2 by its own `go_up()` (navigation set-up: the audit's synthetic swipe did not climb it), each measured.
func _ladder_levels() -> void:
	var tb: Control = _app.get("_tl_phone_button")
	if tb == null or not is_instance_valid(tb) or not tb.is_visible_in_tree():
		_l("NOTE|no phone timeline row on screen")
		return
	await _tap(_phys(tb).get_center())
	await _ctx.wait(0.8)
	await _audit("timeline-sim-strip")
	var lad: Node = null
	for n in _app.find_children("ChronosItems", "VBoxContainer", true, false):
		if (n as Control).is_visible_in_tree():
			lad = n
	if lad == null:
		_l("NOTE|no ladder in the sim strip")
		return
	for k in 2:
		lad.go_up()
		await _ctx.wait(0.8)
		_l("LADDER|level %d" % int(lad.get("level")))
		await _audit("timeline-L%d" % int(lad.get("level")))


## The context card per kind: a settlement by a real hold on its marker (peek and half detents), then river, road,
## label, icon, pin, faction, conflict and region presented from a broker request for that kind (set-up; the phone
## sheet that draws it is what is measured).
func _cards() -> void:
	var broker = _app.context_broker
	var sets: Array = _app.bridge.settlements()
	var pm = _pm()
	if not sets.is_empty():
		_app.select_domain("civilization")
		_app.arm_tool("inspect")
		await _ctx.wait(0.4)
		var s: Dictionary = sets[0]
		await _hold_cell(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
		await _audit("card-settlement-peek")
		if pm.peek_card_is_open():
			pm._set_peek_detent("half", false)
			await _ctx.wait(0.5)
			await _audit("card-settlement-half")
		await _close_all()
	## The other kinds: a request per kind, presented through the broker (the phone path is `_present_phone`).
	var kinds := [["world", {"kind": "river", "id": 0, "label": "River"}],
		["civilization", {"kind": "way", "id": 0, "store": "generated", "index": 0, "label": "Road"}],
		["cartography", {"kind": "label", "id": 0, "label": "Label"}],
		["cartography", {"kind": "icon", "id": 0, "label": "Icon"}],
		["cartography", {"kind": "pin", "id": 0, "label": "Pin"}],
		["civilization", {"kind": "faction", "id": 0, "label": "Faction"}],
		["civilization", {"kind": "conflict", "id": 0, "label": "Conflict"}],
		["world", {"kind": "region", "id": 0, "label": "Region"}]]
	for k in kinds:
		_app.select_domain(String(k[0]))
		await _ctx.wait(0.3)
		var hit: Dictionary = (k[1] as Dictionary).duplicate()
		var sx: float = float(sets[0]["x"]) if not sets.is_empty() else 10.0
		var sy: float = float(sets[0]["y"]) if not sets.is_empty() else 10.0
		hit["x"] = sx
		hit["y"] = sy
		var req: Dictionary = broker.build_request({"gx": sx + 0.5, "gy": sy + 0.5, "hits": [hit]})
		var acts: Array = broker.collect(req)
		broker.last_request = req
		broker.last_actions = acts
		broker.present(req, acts)
		await _ctx.wait(0.6)
		_l("CARD|%s rows=%d open=%s" % [hit["kind"], acts.size(), str(pm.peek_card_is_open())])
		await _audit("card-%s" % hit["kind"])
		await _close_all()


## Centres the map on cell (`x`, `y`) and holds a finger on it for 0.9 s (the phone's long-press, which opens the card).
func _hold_cell(x: float, y: float) -> void:
	if _app.has_method("phone_hide_right_sheet"):
		_app.phone_hide_right_sheet()
	_app.viewport.move_view_to(x, y)
	await _ctx.wait(0.8)
	var ov = _app.viewport.overlay
	var at: Vector2 = (ov as Control).get_global_transform() * ov._cell_to_screen(Vector2(x, y), ov._displayed_rect())
	_touch(at, true)
	await _app.get_tree().create_timer(0.9).timeout
	_touch(at, false)
	await _ctx.wait(1.0)


## The CIVIL timeline row, then its sim strip and the ladder's levels (`_ladder_levels`).
func _timeline() -> void:
	_app.select_domain("civilization")
	await _ctx.wait(0.6)
	await _audit("timeline-row-civil")
	_geom("timeline-row-civil")
	await _ladder_levels()
