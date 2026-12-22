extends RefCounted
## IA-3 and IA-4 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` sections 2 and 8): the moved, new and renamed menu rows
## driven on the real shell with real input. A bar entry is opened by a mouse click on it (a finger on the phone's MENU
## tab, `DriveCtx.menu_open`) and a row is taken with Down and Enter, the popup's own keyboard path (`_mouse_row`; a
## PopupMenu has no row-rect API, and a hover walk never focused a bar-menu row here). Keys go through `Input.parse_input_event`, the path a
## real key takes, so the text-field guard (`DccMenus._typed_into_field`) sees them held.
## Run: `fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/ia3_menu_drive.gd --dll … --out …`, with
## `IA2_FORM` set to the form asked for (asserted first). A small world is generated through the bridge as set-up only.
## Desktop (the full pass):
##   File  ▸ Reset generation parameters puts a moved parameter back; File ▸ Reset one stage ▸ 01 Planet puts a Planet
##         parameter back; File ▸ Import ▸ Heightmaps opens the Data manager; no Change locations… row.
##   Edit  ▸ Search… opens the search dialog; Edit holds no reset row.
##   Records ▸ Settlement types… and Generation rules… open their windows; Definitions opens the Data manager.
##   Preferences ▸ Storage locations… opens the storage dialog; the renamed rows are drawn under their new names.
##   Window ▸ Zoom in / Zoom out change the zoom by exactly `ViewportHost.ZOOM_BUTTON_STEP` (1.35, a literal here) within
##         1e-3 as a ratio; Fit world returns it to `reset_view()`'s zoom within 1e-3; Ctrl+=, Ctrl+- and Ctrl+0 do the
##         same; Ctrl+- typed into a focused text field leaves the zoom alone; Layers… opens the Layers popover; Show
##         Context panel and Timeline strip toggle their regions.
##   Search: ". zoom to fit" typed into the real field draws the alias, and a press on it frames the world.
## Tablet and phone (spot checks): File ▸ Reset generation parameters runs from where the bar keeps it (the wide
## tablet's File, the phone's MENU ▸ File), and Window ▸ Fit world frames the world.
## Lines start "IA3|"; a failed check prints "FAIL". Frames: `ia3_*` captures.
## Protects: `menus.gd::_file`'s WORLD and FILES IN AND OUT bands, `_on_file`'s reset arm, `_data`'s RULES rows and their
## dispatch, `_build_map_view_rows` / `_on_map_view`, the region labels, `command_index.gd`'s running aliases.
## Mutants (`tools/ia3_mut.py`): a moved row losing its id, an alias missing, a shortcut unbound; see that file.

const STEP := 1.35   ## `ViewportHost.ZOOM_BUTTON_STEP`, written as a literal so a changed step fails here

var _ctx
var _app
var _scale := Vector2.ONE
var _fails := 0


func _l(s: String) -> void:
	_ctx.log("IA3|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _find(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if str(e["text"]).strip_edges() == t:
			return e
	return {}


func _press_at(p: Vector2) -> void:
	if DccTheme.is_phone():
		for down in [true, false]:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = p * _scale
			Input.parse_input_event(t)
			await _frames(3)
	else:
		await DriveCtx.click(_ctx, p)
	await _ctx.wait(0.5)


## A real key with Ctrl held, through `Input.parse_input_event` (so `Input.is_key_pressed` sees it).
func _ctrl_key(code: Key) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.ctrl_pressed = true
		Input.parse_input_event(k)
		await _frames(3)


func _close_all() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.15)
	await _ctx.wait(0.3)


func _visible_window(title_has: String) -> bool:
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and String((w as Window).title).to_lower().contains(title_has.to_lower()):
			return true
	return false


func _hide_windows() -> void:
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and not (w is PopupMenu) and w != _app.get_window():
			(w as Window).hide()   ## teardown between legs only: each leg has already been checked
	await _ctx.wait(0.3)
	## A hidden window can keep the keyboard: hand it back to the main window, so the next menu's Down keys reach it.
	_app.get_window().grab_focus()
	await DriveCtx.click(_ctx, Vector2(40, 14))   ## the bar's CARTALITH mark: a click that runs nothing, back on the main window
	await _ctx.wait(0.3)


## The row `label` of open popup `p`: the pointer is first moved onto the popup (a real `InputEventMouseMotion`, which
## runs nothing), then the row is taken with Down and Enter (`DriveCtx.click_popup_item`). Measured 2026-11-29 on this
## shell at 1600 x 900: a hover walk down the popup never focused a bar-menu row (as `drive_ctx.gd` records), and
## without the pointer on the popup, Down did not move a Records popup opened a second time (focused stayed -1).
func _mouse_row(p: PopupMenu, label: String) -> bool:
	## Onto the popup's first row (past its 14 px shadow margin), never its middle: a pointer resting on a submenu row
	## would open that submenu.
	DriveCtx._motion(_ctx, Vector2(p.position) + Vector2(float(p.size.x) * 0.5, 22.0))
	await _frames(2)
	return await DriveCtx.click_popup_item(_ctx, p, label)


## Bar menu `menu` opened by a mouse click on it, then row `row` taken by `_mouse_row` (desktop) or Down and Enter.
func _menu(menu: String, row: String) -> bool:
	if DccTheme.is_touch():
		return await DriveCtx.menu_open(_ctx, menu, row)
	if not await DriveCtx.menu_open(_ctx, menu):
		return false
	return await _mouse_row(DriveCtx._menu_button(_ctx, menu).get_popup(), row)


## Opens bar menu `menu` with real input, then its submenu row `sub` (Down + Enter opens a submenu), then `row` in it.
func _sub_row(menu: String, sub: String, row: String) -> bool:
	if not await _menu(menu, sub):
		return false
	await _ctx.wait(0.3)
	var p: PopupMenu = null
	for n in _app.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible and (n as PopupMenu).item_count > 0:
			for i in (n as PopupMenu).item_count:
				if (n as PopupMenu).get_item_text(i).begins_with(row):
					p = n
	if p == null:
		_l("NOTE|no open popup holds '%s'" % row)
		return false
	if DccTheme.is_touch():
		return await DriveCtx.click_popup_item(_ctx, p, row)
	return await _mouse_row(p, row)


func _rows_of(menu: String) -> Array:
	var mb := DriveCtx._menu_button(_ctx, menu)
	var out: Array = []
	if mb != null:
		for i in mb.get_popup().item_count:
			out.append(mb.get_popup().get_item_text(i))
	return out


## A parameter moved off its default (written and read back, so an integer key that rounds is not used).
func _moved_param(keys: Array) -> String:
	var bridge = _app.bridge
	for k in keys:
		var key := String(k)
		var dv = bridge.param_default(key)
		if typeof(dv) != TYPE_FLOAT and typeof(dv) != TYPE_INT:
			continue
		if not bridge.param_set(key, float(dv) + 0.13):
			continue
		if absf(float(bridge.param_get(key)) - float(dv)) > 0.01:
			return key
		bridge.param_set(key, dv)
	return ""


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var cv: Vector2 = _app.get_viewport().get_visible_rect().size
	_scale = Vector2(DisplayServer.window_get_size()) / cv
	var form: String = OS.get_environment("IA2_FORM")
	var booted := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_l("FORM|asked=%s booted=%s dp=%s canvas=%s" % [form, booted, str(DccTheme.layout().get("dp", Vector2.ZERO)), str(cv)])
	_check(booted == form, "booted as %s (asked %s)" % [booted, form])
	await _start_world()
	await _reset_rows()
	await _fit_world_row()
	if booted == "desktop":
		await _desktop()
	_l("DONE fails=%d" % _fails)


## File ▸ Reset generation parameters, from where this bar keeps it (every form but the short tablet, not run here).
func _reset_rows() -> void:
	var bridge = _app.bridge
	var pk := _moved_param(bridge.param_keys())
	_check(pk != "", "set-up: a parameter moved off its default (%s)" % pk)
	var ok := await _menu("File", "Reset generation parameters")
	await _ctx.wait(0.5)
	_check(ok and pk != "" and absf(float(bridge.param_get(pk)) - float(bridge.param_default(pk))) < 0.0001,
		"File ▸ Reset generation parameters (moved from Edit) put %s back" % pk)
	await _ctx.capture("ia3_%s_reset_ran" % OS.get_environment("IA2_FORM"))
	await _close_all()


## Window ▸ Fit world from the menu: zoom in by the map's own wheel first, then the row frames the world.
func _fit_world_row() -> void:
	var vp: ViewportHost = _app.viewport
	vp.reset_view()   ## the oracle: reset_view()'s own zoom, read once
	await _frames(4)
	var z_fit := vp.zoom()
	vp.zoom_step(STEP * STEP)   ## set-up: off the fit
	await _frames(4)
	var z_off := vp.zoom()
	var ok := await _menu("Window", "Fit world")
	await _ctx.wait(0.5)
	_l("ZOOM|fit=%.5f off=%.5f after=%.5f" % [z_fit, z_off, vp.zoom()])
	_check(absf(z_off - z_fit) > 0.1, "positive control: the set-up moved the zoom off the fit")
	_check(ok and absf(vp.zoom() - z_fit) < 1e-3, "Window ▸ Fit world returned the zoom to reset_view's (%.5f vs %.5f)" % [vp.zoom(), z_fit])
	await _ctx.capture("ia3_%s_fit_world" % OS.get_environment("IA2_FORM"))
	await _close_all()


func _desktop() -> void:
	var vp: ViewportHost = _app.viewport
	var bridge = _app.bridge
	## File: the bands' rows by real input.
	var frows := _rows_of("File")
	_l("FILE|%s" % str(frows))
	_check(not frows.has("Change locations…") and frows.has("Import"), "File has Import and no Change locations…")
	var planet_keys: Array = _app.menus._stage_param_keys(WorldWorkspace.STAGES[0])
	var pk := _moved_param(planet_keys)
	var ok := await _sub_row("File", "Reset one stage", "01 Planet")
	await _ctx.wait(0.5)
	_check(ok and pk != "" and absf(float(bridge.param_get(pk)) - float(bridge.param_default(pk))) < 0.0001,
		"File ▸ Reset one stage ▸ 01 Planet put %s back" % pk)
	await _close_all()
	ok = await _sub_row("File", "Import", "Heightmaps")
	await _ctx.wait(0.8)
	await _ctx.capture("ia3_desktop_import_heightmaps")
	_check(ok and _app.data_manager_window != null and _app.data_manager_window.visible, "File ▸ Import ▸ Heightmaps opened the Data manager")
	await _close_all()
	await _hide_windows()
	## Edit.
	var erows := _rows_of("Edit")
	_check(erows.has("Search…") and not erows.has("Find on map…") and not erows.has("Reset generation parameters"),
		"Edit reads Search… and holds no reset row")
	ok = await _menu("Edit", "Search…")
	await _ctx.wait(0.6)
	var dlg = _app.get("_desktop_search_dialog")
	_check(ok and dlg != null and dlg.visible and String(dlg.title) == "Search", "Edit ▸ Search… opened the dialog titled Search")
	await _ctx.capture("ia3_desktop_search_dialog")
	## Search: the alias runs.
	var field: LineEdit = _app.get("_desktop_search_field")
	if field != null and field.is_visible_in_tree():
		vp.zoom_step(STEP)
		await _frames(4)
		await DriveCtx.type_text(_ctx, field, ". zoom to fit")
		await _ctx.wait(0.6)
		var b: Button = null
		for x in _app.find_children("*", "Button", true, false):
			if x.has_meta("search_row") and (x as Button).is_visible_in_tree() and String((x.get_meta("search_row") as Dictionary).get("title", "")) == "Zoom to fit":
				b = x
		_check(b != null, "'. zoom to fit' draws the Zoom to fit row")
		await _ctx.capture("ia3_desktop_search_zoom_to_fit")
		var z0 := vp.zoom()
		if b != null:
			await _press_at(DriveCtx.rect_of(b).get_center())
		vp.reset_view()
		var z_fit := vp.zoom()
		_l("ALIAS|before=%.5f fit=%.5f" % [z0, z_fit])
		_check(b != null and absf(z0 - z_fit) > 0.1, "the Zoom to fit row is pressed from a zoom off the fit")
	await _close_all()
	await _hide_windows()
	## The alias's effect, measured without the oracle in between: zoom off, press, read.
	await _alias_zoom()
	## Records.
	for e in [["Generation rules…", "generation_rules_window"], ["Settlement types…", "settlement_types_window"]]:
		ok = await _menu("Records", String(e[0]))
		await _ctx.wait(0.8)
		var w = _app.get(String(e[1]))
		_check(ok and w != null and w.visible, "Records ▸ %s opened its window" % e[0])
		await _ctx.capture("ia3_desktop_%s" % String(e[1]))
		await _close_all()
		await _hide_windows()
	ok = await _menu("Records", "Definitions")
	await _ctx.wait(0.8)
	_check(ok and _app.data_manager_window.visible, "Records ▸ Definitions opened the Data manager")
	await _close_all()
	await _hide_windows()
	## Preferences.
	## Ruling JQ item 1: the APPLICATION band (Text size, UI scale, Stylus, Storage locations…) is under Preferences > Application.
	ok = await _sub_row("Preferences", "Application", "Storage locations…")
	await _ctx.wait(0.8)
	_check(ok and _visible_window("Storage locations"), "Preferences ▸ Storage locations… opened the storage dialog")
	await _ctx.capture("ia3_desktop_storage")
	await _close_all()
	await _hide_windows()
	var prows := _rows_of("Preferences")
	for t in ["Lighting rig defaults for new worlds", "Relief exaggeration for new worlds", "Clear this world's baked tiles…"]:
		_check(prows.has(t), "Preferences draws '%s'" % t)
	for t in ["Anti-aliasing · anisotropy", "3D viewport defaults"]:
		_check(not prows.has(t), "Preferences no longer draws '%s'" % t)
	## Window: zoom rows and keys.
	await _zoom_rows_and_keys()
	ok = await _menu("Window", "Layers…")
	await _ctx.wait(0.6)
	_check(ok and _app.layers_popover != null and _app.layers_popover.visible, "Window ▸ Layers… opened the Layers popover")
	await _ctx.capture("ia3_desktop_layers")
	await _close_all()
	if _app.layers_popover.visible:
		_app.layers_popover.hide()
	for e in [["Show Context panel", DccMenus.ID_WIN_RIGHT], ["Timeline strip", DccMenus.ID_WIN_TIMELINE]]:
		var before: bool = _app.is_region_shown(int(e[1]))
		ok = await _menu("Window", String(e[0]))
		await _ctx.wait(0.5)
		var after: bool = _app.is_region_shown(int(e[1]))
		_check(ok and after != before, "Window ▸ %s toggled its region (%s -> %s)" % [e[0], str(before), str(after)])
		await _close_all()
		await _menu("Window", String(e[0]))   ## back as it was
		await _ctx.wait(0.4)
		await _close_all()
	## A frame of each touched menu, open.
	for m in ["File", "Records", "Window"]:
		await DriveCtx.menu_open(_ctx, m)
		await _ctx.wait(0.5)
		await _ctx.capture("ia3_desktop_menu_%s" % m.to_lower())
		await _close_all()


func _alias_zoom() -> void:
	var vp: ViewportHost = _app.viewport
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var row := {}
	for r in idx.all():
		if String(r["title"]) == "Zoom to fit":
			row = r
	## Every old title of a moved or dropped row is still found by title, once (proposal risk 1; counted by TITLE, never
	## by `search()`, which matches blurbs: `MISTAKES.md`, "Move a command off the menu bar").
	for t in ["Find on map", "Change locations", "Draw a conflict", "Records ▸ Import", "Zoom to fit"]:
		var n := idx.all().filter(func(r): return String(r["title"]) == t).size()
		_check(n == 1, "the old title '%s' is found once by title (%d)" % [t, n])
	vp.reset_view()
	await _frames(3)
	var z_fit := vp.zoom()
	vp.zoom_step(STEP * STEP)
	await _frames(3)
	var why := idx.run_search(row) if not row.is_empty() else "no row"
	await _frames(4)
	_check(why == "" and absf(vp.zoom() - z_fit) < 1e-3, "the Zoom to fit alias runs Fit world (%s; %.5f vs %.5f)" % [why, vp.zoom(), z_fit])


func _zoom_rows_and_keys() -> void:
	var vp: ViewportHost = _app.viewport
	vp.reset_view()
	await _frames(4)
	var z_fit := vp.zoom()
	## Rows.
	var z0 := vp.zoom()
	var ok := await _menu("Window", "Zoom in")
	await _ctx.wait(0.4)
	var r_in := vp.zoom() / z0
	await _close_all()
	var z1 := vp.zoom()
	ok = ok and await _menu("Window", "Zoom out")
	await _ctx.wait(0.4)
	var r_out := z1 / vp.zoom()
	await _close_all()
	_l("ZOOMROWS|z0=%.5f in=%.5f out=%.5f" % [z0, r_in, r_out])
	_check(ok and absf(r_in - STEP) < 1e-3 and absf(r_out - STEP) < 1e-3, "Window ▸ Zoom in / Zoom out step by 1.35 (%.5f, %.5f)" % [r_in, r_out])
	## Keys.
	z0 = vp.zoom()
	await _ctrl_key(KEY_EQUAL)
	var k_in := vp.zoom() / z0
	await _ctrl_key(KEY_EQUAL)
	var z2 := vp.zoom()
	await _ctrl_key(KEY_MINUS)
	var k_out := z2 / vp.zoom()
	_l("ZOOMKEYS|z0=%.5f ctrl= %.5f ctrl- %.5f" % [z0, k_in, k_out])
	_check(absf(k_in - STEP) < 1e-3 and absf(k_out - STEP) < 1e-3, "Ctrl+= and Ctrl+- step by 1.35 (%.5f, %.5f)" % [k_in, k_out])
	_check(absf(vp.zoom() - z_fit) > 0.1, "positive control: the keys left the zoom off the fit")
	await _ctrl_key(KEY_0)
	_check(absf(vp.zoom() - z_fit) < 1e-3, "Ctrl+0 returned the zoom to reset_view's (%.5f vs %.5f)" % [vp.zoom(), z_fit])
	await _ctx.capture("ia3_desktop_ctrl0")
	## The guard: Ctrl+- typed into a focused field is the field's.
	await _menu("Edit", "Search…")
	await _ctx.wait(0.6)
	var field: LineEdit = _app.get("_desktop_search_field")
	if field != null:
		vp.zoom_step(STEP)   ## off the fit first, so a zoom-out would show (it is not clamped there)
		await _frames(3)
		field.grab_focus()
		await _frames(2)
		var zf := vp.zoom()
		await _ctrl_key(KEY_MINUS)
		_check(field.has_focus() and absf(vp.zoom() - zf) < 1e-6, "Ctrl+- in a focused text field leaves the zoom alone (%.5f vs %.5f)" % [vp.zoom(), zf])
	await _close_all()
	await _hide_windows()


func _start_world() -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
		await _press_at(_c(e))
		await _ctx.wait(0.8)
		if DccTheme.is_phone():
			var c := _find("CANCEL")
			if not c.is_empty():
				await _press_at(_c(c))
	await _ctx.wait(1.0)
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 400.0, "grid_w": 256, "grid_h": 164, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _ctx.wait(0.5)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(2.0)
	_check(bool(bridge.has_world), "a world is up")
