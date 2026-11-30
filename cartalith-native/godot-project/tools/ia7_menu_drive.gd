extends "res://tools/ia3_menu_drive.gd"
## IA-6 and IA-7 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` sections 4 and 8): the renamed names and the per-form
## menus driven on the real shell with real input (IA-3's helpers: a bar entry opened by a mouse click or a finger on
## the phone's MENU tab, a row taken with Down and Enter). Run with `fennara_drive.py … res://tools/ia7_menu_drive.gd`
## and `IA2_FORM` set (desktop, tablet, phone). Checks:
##   every form: the index holds the Pins tool under "Pins" and no tool row titled "Point of interest"; the old titles
##     "Point of interest", "POI" and "Find on map" are each found once by title, as aliases that run a row, and the
##     "Point of interest" alias arms the Pins tool (`armed_tool` "poi");
##   short tablet bar: File holds no New world… row; World ▸ Reset generation parameters puts a moved parameter back;
##     World ▸ New world… opens the New world dialog; ☰ ▸ Fit world returns the zoom to `reset_view()`'s within 1e-3;
##   every form: each menu of the bar opened in turn, one frame each (`ia7_<form>_menu_<name>`), for a reader to open.
## Lines start "IA3|" (the base's logger); a failed check prints "FAIL". Protects: `menus.gd::_build_world_band`,
## `_build_fit_world_row`, `_overflow`, `command_index.gd`'s IA-6 aliases. Mutants: see the STATUS entry for IA-6/IA-7.

const BAR_FULL := ["File", "Edit", "Assets", "Records", "Story", "Preferences", "Window", "Help"]
const BAR_SHORT := ["☰", "File", "World", "Records", "Story"]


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
	await _names()
	var short: bool = DriveCtx._menu_button(_ctx, "World") != null
	var tag := form + ("_short" if short else "")
	if short:
		await _short_bar()
	for m in (BAR_SHORT if short else BAR_FULL):
		await _close_all()
		## Teardown between menus on the phone: Escape alone left every second MENU tap closing the sheet instead of
		## opening it (measured on this run, 4 of 8), so the sheet is closed by its own call before the next real tap.
		var pm = _app.get("_phone_menu")
		if pm != null and pm.is_open():
			pm.close()
			await _ctx.wait(0.6)
		var ok := await DriveCtx.menu_open(_ctx, m)
		await _ctx.wait(0.5)
		_check(ok, "%s opened by real input" % m)
		await _ctx.capture("ia7_%s_menu_%s" % [tag, "burger" if m == "☰" else m.to_lower()])
		await _close_all()
	_l("DONE fails=%d" % _fails)


## P-12 and the alias sweep, read from a freshly built index.
func _names() -> void:
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var tools := idx.all().filter(func(r): return String(r.get("kind", "")) == "tool" and String(r.get("pin_key", "")) == "tool:poi")
	_check(tools.size() == 1 and String(tools[0]["title"]) == "Pins", "the Pins tool is indexed as \"Pins\" (%s)" % str(tools.map(func(r): return r["title"])))
	for t in ["Point of interest", "POI", "Find on map"]:
		var rs := idx.all().filter(func(r): return String(r["title"]) == t)
		_check(rs.size() == 1 and String(rs[0].get("alias_of", "")) != "", "the old title '%s' is found once, as an alias that runs a row (%d)" % [t, rs.size()])
		if t == "Point of interest" and rs.size() == 1:
			_app.armed_tool = "inspect"
			var why := idx.run_search(rs[0])
			await _frames(4)
			_check(why == "" and String(_app.armed_tool) == "poi", "the Point of interest alias arms the Pins tool (%s, armed %s)" % [why, str(_app.armed_tool)])
			await _ctx.wait(0.3)
		if t == "Point of interest" and rs.size() == 1 and not DccTheme.is_phone():   ## the phone draws no status line (measured: only the strip hint)
			var said := DriveCtx.dump_ui(_ctx, "armed").map(func(e): return str(e["text"]))
			_check(said.any(func(x): return x.begins_with("Pins armed")) and not said.any(func(x): return x.begins_with("Poi armed")),
				"the status line says \"Pins armed\", never \"Poi armed\" (%s)" % str(said))
			_app.armed_tool = "inspect"


## The short tablet bar: World is File's WORLD band plus its mode rows, and ☰ carries Fit world.
func _short_bar() -> void:
	_check(not _rows_of("File").has("New world…"), "the short bar's File leaves the WORLD band out (%s)" % str(_rows_of("File").slice(0, 3)))
	_check(_rows_of("World").slice(0, 3) == ["New world…", "Generate world", "Reset generation parameters"], "World opens with the band (%s)" % str(_rows_of("World").slice(0, 3)))
	var bridge = _app.bridge
	var pk := _moved_param(bridge.param_keys())
	var ok := await _menu("World", "Reset generation parameters")
	await _ctx.wait(0.5)
	_check(ok and pk != "" and absf(float(bridge.param_get(pk)) - float(bridge.param_default(pk))) < 0.0001,
		"World ▸ Reset generation parameters put %s back" % pk)
	await _close_all()
	ok = await _menu("World", "New world…")
	await _ctx.wait(1.0)
	_check(ok and _visible_window("new world"), "World ▸ New world… opened the New world dialog")
	await _ctx.capture("ia7_tablet_short_new_world")
	await _hide_windows()
	await _close_all()
	var vp: ViewportHost = _app.viewport
	vp.reset_view()
	await _frames(4)
	var z_fit := vp.zoom()
	vp.zoom_step(STEP * STEP)
	await _frames(4)
	var z_off := vp.zoom()
	ok = await _menu("☰", "Fit world")
	await _ctx.wait(0.5)
	_l("ZOOM|fit=%.5f off=%.5f after=%.5f" % [z_fit, z_off, vp.zoom()])
	_check(absf(z_off - z_fit) > 0.1, "positive control: the set-up moved the zoom off the fit")
	_check(ok and absf(vp.zoom() - z_fit) < 1e-3, "☰ ▸ Fit world returned the zoom to reset_view's (%.5f vs %.5f)" % [vp.zoom(), z_fit])
	await _ctx.capture("ia7_tablet_short_fit_world")
	await _close_all()
