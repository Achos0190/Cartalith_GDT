extends RefCounted
## IA-1 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 8 row IA-1; audit rows G-16, X-16, X-9 of
## `MENU_FUNCTION_AUDIT.md`): the phone fixes that need no menu move, driven on the real shell.
## Run: `fennara_drive.py GODOT --shell phone|tablet|desktop res://tools/ia1_menu_drive.gd --dll … --out …`, with
## `IA1_FORM` set to the form asked for (asserted first). Fresh settings (the launcher's empty APPDATA): nothing pinned.
## Phone, with fingers (`ScreenTouch` through `Input.parse_input_event`, as `g15_measure_drive.gd`):
##   G-16  MENU's root shows the QUICK band, the one-line "Nothing pinned yet" note and Customise…, with no drawer grip
##         mounted; a HOLD (finger down 0.8 s, then up) on MENU ▸ Help ▸ About pins it (`menu:71` stored) and does not
##         run it (no About window), the drawer grip mounts, and MENU's root then lists the pin and drops the note; a
##         short TAP on About still opens it (the positive control for "did not run").
##   X-16  MENU ▸ Window ▸ Context panel shows 3 rows: Inspect, Note, Ask (no Pin, no Follow).
##   X-9   MENU ▸ Preferences has no "Brush edge sliders" row, and still has Handedness (the positive control).
## Tablet and desktop (controls, nothing there may change), with a real mouse click on the bar's Window and
## Preferences entries: the Context panel submenu still has Pin and Follow; the edge-slider row is on the tablet
## and not on the desktop (as before IA-1).
## Lines start "IA1|"; a failed check prints "FAIL". Frames: `ia1_*` captures.
## Protects: `phone_menu.gd::_fill_quick`, `_pin_row`, `_hold_to_pin`, `_row_input`'s hold timer;
## `menus.gd::_build_context_panel_menu`'s phone gate; `menus.gd::_preferences`' edge-slider gate.
## Mutants (one per item, each turns its check red): G-16 `_fill_quick`'s `if pins == 0:` -> `if false:` (the note
## check); Q10 `_hold_to_pin`'s `row.set_meta(_META_ON_HOLD, …)` line deleted (the hold check: About opens, nothing
## pinned); X-16 the `if not DccTheme.is_phone():` above Pin/Follow -> `if true:` (5 rows); X-9
## `if DccTheme.is_touch() and not DccTheme.is_phone():` -> `if DccTheme.is_touch():` (the row is back).

var _ctx
var _app
var _scale := Vector2.ONE   ## canvas px -> window px
var _fails := 0


func _l(s: String) -> void:
	_ctx.log("IA1|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _touch(p: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = p * _scale
	Input.parse_input_event(t)


func _tap(p: Vector2) -> void:
	_touch(p, true)
	await _frames(2)
	_touch(p, false)
	await _frames(6)


## The lowest drawn control whose text is `t` (bottom tabs over titles), at or below `lo`.
func _find(t: String, exact := true, lo := 0.0) -> Dictionary:
	var best := {}
	for e in DriveCtx.dump_ui(_ctx, t):
		var s := str(e["text"]).strip_edges()
		if (s == t if exact else s.begins_with(t)) and float(e["rect"][1]) >= lo:
			if best.is_empty() or float(e["rect"][1]) > float(best["rect"][1]):
				best = e
	return best


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _tap_text(t: String, exact := true, lo := 0.0) -> bool:
	var e := _find(t, exact, lo)
	if e.is_empty():
		_l("TAP-MISS|%s" % t)
		return false
	await _tap(_c(e))
	await _ctx.wait(0.6)
	return true


## Every Label text drawn inside the phone MENU overlay right now (visible in tree).
func _menu_texts() -> PackedStringArray:
	var out := PackedStringArray()
	for n in (_app._phone_menu as Node).find_children("*", "Label", true, false):
		if (n as Label).is_visible_in_tree():
			out.append((n as Label).text)
	return out


func _about_open() -> bool:
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and String((w as Window).title).to_lower().contains("about"):
			return true
	return false


func _pinned(key: String) -> bool:
	for e in DccSettings.quick_bar_value("bar"):
		if String(e["k"]) == key:
			return true
	return false


func _open_menu_root() -> void:
	var pm = _app._phone_menu
	if not pm.is_open():
		await _tap_text("MENU", true, _app.get_viewport().get_visible_rect().size.y * 0.7)
	## Back to the root by the screen's own Back button, as a user would.
	for _i in 4:
		if pm.current_page_title() == "" or pm._stack.size() <= 1:
			break
		var back := {}
		for e in DriveCtx.dump_ui(_ctx):
			if str(e.get("tooltip", "")) == "Back":
				back = e
		if back.is_empty():
			break
		await _tap(_c(back))
		await _ctx.wait(0.5)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var vp: Viewport = _app.get_viewport()
	var cv := vp.get_visible_rect().size
	_scale = Vector2(DisplayServer.window_get_size()) / cv
	var form := OS.get_environment("IA1_FORM")
	var dp: Vector2 = DccTheme.layout().get("dp", Vector2.ZERO)
	_l("FORM|asked=%s phone=%s tablet=%s dp=%s canvas=%s scale=%s" % [form, DccTheme.is_phone(), DccTheme.is_tablet(), str(dp), str(cv), str(_scale)])
	var booted := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_check(booted == form, "booted as %s (asked %s)" % [booted, form])
	_check(DccSettings.quick_bar_value("bar") == [], "fresh settings: nothing pinned at launch")
	if booted == "phone":
		await _phone()
	else:
		await _bar(booted)
	_l("DONE fails=%d" % _fails)


func _phone() -> void:
	var cv: Vector2 = _app.get_viewport().get_visible_rect().size
	for _i in 80:
		if not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	await _tap_text("+ NEW WORLD")
	for _i in 40:
		if not _find("CANCEL").is_empty():
			break
		await _ctx.wait(0.25)
	await _tap_text("CANCEL")
	await _ctx.wait(1.0)

	## G-16: the empty Quick section.
	await _tap_text("MENU", true, cv.y * 0.7)
	await _ctx.wait(0.8)
	var pm = _app._phone_menu
	_check(pm.is_open(), "MENU opens")
	var texts := _menu_texts()
	var note := pm.find_child("QuickEmptyNote", true, false) as Control
	var cust := pm.find_child("QuickCustomise", true, false) as Control
	_check(texts.has("QUICK") or texts.has("Quick"), "MENU root shows the Quick band with nothing pinned (%s)" % str(texts.slice(0, 6)))
	_check(note != null and note.is_visible_in_tree() and texts.has(pm.QUICK_EMPTY_NOTE), "MENU root shows the one-line nothing-pinned note")
	_check(cust != null and cust.is_visible_in_tree(), "MENU root shows Customise…")
	_check(_app.phone_quick.drawer() == null, "no drawer grip is mounted while nothing is pinned")
	await _ctx.capture("ia1_phone_menu_empty")

	## Q10: hold MENU ▸ Help ▸ About.
	await _tap_text("Help", true, 100.0)
	await _ctx.wait(0.6)
	var about := _find("About", true, 100.0)
	_check(not about.is_empty(), "Help lists About")
	if not about.is_empty():
		_touch(_c(about), true)
		await _ctx.wait(0.8)
		_touch(_c(about), false)
		await _frames(6)
		await _ctx.wait(0.6)
		_check(_pinned("menu:71"), "a hold on About pinned it (bar %s)" % str(DccSettings.quick_bar_value("bar")))
		_check(not _about_open(), "the hold did not run About")
		_check(_app.phone_quick.drawer() != null, "the drawer grip mounts once a pin exists")
		await _ctx.capture("ia1_phone_hold_pinned")
		## Positive control: a short tap on the same row still runs it.
		about = _find("About", true, 100.0)
		if pm.is_open() and not about.is_empty():
			await _tap(_c(about))
			await _ctx.wait(1.0)
		_check(_about_open(), "a short tap on About still opens it (control)")
		await _ctx.capture("ia1_phone_tap_runs")
		for w in _app.find_children("*", "Window", true, false):
			if (w as Window).visible and String((w as Window).title).to_lower().contains("about"):
				(w as Window).hide()   ## clean-up only, so MENU can be reopened
		await _ctx.wait(0.5)
	await _open_menu_root()
	await _ctx.wait(0.6)
	_check(pm.find_child("QuickRow_menu_71", true, false) != null, "MENU root lists the new pin")
	_check(pm.find_child("QuickEmptyNote", true, false) == null, "and the nothing-pinned note is gone")
	await _ctx.capture("ia1_phone_menu_onepin")

	## X-16: Window ▸ Context panel.
	await _tap_text("Window", true, 100.0)
	await _ctx.wait(0.6)
	await _tap_text("Context panel", false, 100.0)
	await _ctx.wait(0.6)
	var sub := _ctx_panel_popup()
	var rows := _rows_of(sub)
	_l("X16|popup rows=%s" % str(rows))
	texts = _menu_texts()
	_check(rows == ["Inspect", "Note", "Ask (assistant)"], "phone Window ▸ Context panel has 3 rows: Inspect, Note, Ask (%s)" % str(rows))
	_check(texts.has("Inspect") and texts.has("Note") and texts.has("Ask (assistant)"), "the three rows are drawn")
	_check(not texts.has("Pin to the current subject") and not texts.has("Follow the selection"), "no Pin and no Follow row is drawn")
	await _ctx.capture("ia1_phone_context_panel")

	## X-9: Preferences.
	await _open_menu_root()
	await _ctx.wait(0.4)
	await _tap_text("Preferences", true, 100.0)
	await _ctx.wait(0.8)
	texts = _menu_texts()
	var prefs := _bar_popup("Preferences")
	var prow := _rows_of(prefs)
	_l("X9|phone Preferences popup %s, %d rows: %s" % ["found" if prefs != null else "MISSING", prow.size(), str(prow)])
	_check(prow.size() > 20, "the phone's Preferences popup was read (%d rows; an empty read would pass the checks below)" % prow.size())
	_check(not prow.any(func(t): return String(t).begins_with("Brush edge sliders")), "phone Preferences has no edge-slider row")
	_check(not texts.has("Brush edge sliders (tablet)"), "and none is drawn")
	## Row texts carry their value after an open ("Handedness   Right"), so the control matches the prefix.
	_check(prow.any(func(t): return String(t).begins_with("Handedness")), "phone Preferences still has Handedness (control)")
	await _ctx.capture("ia1_phone_preferences")
	DccSettings.quick_bar_remove("bar", "menu:71")


## Desktop and tablet controls: a real click on Window and on Preferences in the bar.
func _bar(form: String) -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty():
			break
		await _ctx.wait(0.25)
	var cont := _find("Continue without a world")
	if not cont.is_empty():
		await DriveCtx.click(_ctx, _c(cont))
	await _ctx.wait(1.5)
	var ok: bool = await DriveCtx.menu_open(_ctx, "Window")
	_check(ok, "a click on Window opens its menu")
	await _ctx.wait(0.4)
	var rows := _rows_of(_ctx_panel_popup())
	_l("X16|%s popup rows=%s" % [form, str(rows)])
	_check(rows.has("Pin to the current subject") and rows.has("Follow the selection"), "%s Context panel keeps Pin and Follow" % form)
	_check(rows.has("Inspect") and rows.has("Note") and rows.has("Ask (assistant)"), "%s Context panel keeps Inspect, Note, Ask" % form)
	await _ctx.capture("ia1_%s_window_menu" % form)
	await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
	await _ctx.wait(0.3)
	ok = await DriveCtx.menu_open(_ctx, "Preferences")
	_check(ok, "a click on Preferences opens its menu")
	await _ctx.wait(0.4)
	var prow := _rows_of(_bar_popup("Preferences"))
	_check(prow.size() > 20, "%s: the Preferences popup was read (%d rows)" % [form, prow.size()])
	var has_edge := prow.has("Brush edge sliders (tablet)")
	_check(has_edge == (form == "tablet"), "%s: edge-slider row %s (as before IA-1)" % [form, "present" if has_edge else "absent"])
	await _ctx.capture("ia1_%s_preferences" % form)
	await DriveCtx.tap_key(_ctx, KEY_ESCAPE)


func _bar_popup(title: String) -> PopupMenu:
	for mb in _app.menu_bar_row.get_children():
		if mb is MenuButton and String((mb as MenuButton).text) == title:
			return (mb as MenuButton).get_popup()
	return null


func _ctx_panel_popup() -> PopupMenu:
	var w := _bar_popup("Window")
	return null if w == null else w.get_node_or_null(NodePath("ContextPanelMenu")) as PopupMenu


func _rows_of(p: PopupMenu) -> Array:
	var out: Array = []
	if p == null:
		return out
	for i in p.item_count:
		if not p.is_item_separator(i):
			out.append(p.get_item_text(i))
	return out
