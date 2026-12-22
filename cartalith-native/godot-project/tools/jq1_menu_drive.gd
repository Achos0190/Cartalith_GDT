extends RefCounted
## Ruling JQ item 1 (owner, 2026-12-07): "Long menus: both." Drives the REAL shell with real input on one form per
## launch and checks the two things the ruling asked for, plus that nothing was lost on the way:
##   SCROLL  Preferences and its Lighting rig defaults submenu fit the window without scrolling. Read from the popup's
##           own internal ScrollContainer: its rows' height against its view height, and whether its bar shows.
##           Printed as "JQ1|SCROLL|<menu>|rows_h=<px> view_h=<px> … win=<w>x<h> bar=<bool>". A FAIL when it scrolls, on
##           the default text size and UI scale only (the ruling's bar); at Text size 150 % and UI scale 150 % the same
##           line is printed as a reading (`JQ1_EXTRA=1`), never failed for the submenus: a 1.5x interface on a
##           900 px screen has room for fewer rows, which is what the scrollbar is for. **Preferences' own popup is failed
##           at both** (`prefs_must_fit`; owner follow-up to Ruling JT item 3, 2026-12-08, once its TILES & LOD band moved
##           into the `Tiles & LOD` submenu).
##   ROWS    every row the APPLICATION band held is reached through Preferences > Application and works when pressed:
##           Storage locations / Assistant / Quick bar / Keyboard shortcuts / Reset to default settings open a window;
##           Open panels in their own window flips its stored setting AND its own tick (desktop); Theme, Units and
##           Diagnostic trace change their stored setting; Stylus opens its submenu.
##   LIGHT   a rung under Lighting rig defaults > Azimuth stores that bearing, and the Azimuth row then shows it.
##   PERF    (Ruling JT item 3, 2026-12-08) the PERFORMANCE band's eight rows are in Preferences > Performance, none is
##           left at the top level, each works by a real press (see `_perf`), and Performance itself is SCROLL-measured.
##   TILES   (owner follow-up to Ruling JT item 3, 2026-12-08) the TILES & LOD band's four rows are in Preferences > Tiles & LOD,
##           none is left at the top level, the Tiled LOD row keeps its value stamp, each opens its own submenu (see `_tiles`).
## Rows are pressed with real key events into the viewport (Down to the row, Enter), as `DriveCtx.click_popup_item`
## does (a PopupMenu has no row-rect API); the phone's MENU sheets are pressed with real clicks on the row.
## Run: `fennara_drive.py GODOT --shell <form> res://tools/jq1_menu_drive.gd --dll … --out …` (a private copy of the
## launcher adds 1280x720 and 393x852). Mutants that turn each check red are listed in STATUS.md's JQ item 1 entry.
## Must never call a menu handler directly: a handler called is not a row pressed.

var _ctx
var _app: Node
var _vp: Viewport
var _form := ""


func _l(s: String) -> void:
	_ctx.log("JQ1|%s" % s)


func _check(what: String, ok: bool, detail := "") -> void:
	_l("%s|%s %s" % ["PASS" if ok else "FAIL", what, detail])
	if not ok:
		_ctx.error("JQ1 %s %s" % [what, detail])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _find(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if str(e["text"]).strip_edges() == t:
			return e
	return {}


## The deepest visible popup: a submenu is a child of the popup that opened it, so the one with no visible popup
## under it is the one on top.
func _top_popup() -> PopupMenu:
	var vis: Array = []
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			vis.append(n)
	for p in vis:
		if not vis.any(func(q): return q != p and (p as Node).is_ancestor_of(q)):
			return p
	return null


func _close_all() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.1)
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			(n as PopupMenu).hide()   ## teardown between steps only
	var pm = _app.get("_phone_menu")
	if pm != null and pm.is_open():
		pm.close()
	await _ctx.wait(0.3)


## Opens `chain` (["Preferences", "Application", "Theme"]) with real input on this form; returns the top popup on a
## desktop or tablet, or null (and true in `ok`) on the phone, whose levels are sheets, not popups.
func _open(chain: Array) -> bool:
	if DccTheme.is_phone():
		if not await DriveCtx.menu_open(_ctx, chain[0]):
			return false
		for i in range(1, chain.size()):
			await _phone_reveal(chain[i])
			var r := DriveCtx._row(_ctx, chain[i])
			if r.is_empty():
				_ctx.error("phone: no row '%s'" % chain[i])
				return false
			await DriveCtx._click_text(_ctx, r)
			await _ctx.wait(0.4)
		return true
	var rest := chain.duplicate()
	if DriveCtx._menu_button(_ctx, chain[0]) == null:
		## the tablet's short bar: Preferences is under the overflow menu
		if not await DriveCtx.menu_open(_ctx, "☰", chain[0]):
			return false
	else:
		if not await DriveCtx.menu_open(_ctx, chain[0], chain[1] if chain.size() > 1 else ""):
			return false
		rest.remove_at(0)
	rest.remove_at(0)
	for item in rest:
		await _frames(3)
		var p := _top_popup()
		if p == null or not await DriveCtx.click_popup_item(_ctx, p, item):
			return false
	await _frames(4)
	return true


## The phone's MENU sheet is a scrolled list and `DriveCtx._row` sees only rows on screen: scrolls the row whose text
## starts with `label` into view (the list's own `ensure_control_visible`, what a finger's drag would do), so the click
## that follows is a real click on it. Set-up only; it presses nothing.
func _phone_reveal(label: String) -> void:
	var l := label.to_lower().trim_suffix("…")
	var bodies: Array = DriveCtx._phone_menu_bodies(_ctx)
	for n in _app.get_tree().root.find_children("*", "Control", true, false):
		var c := n as Control
		if not c.is_visible_in_tree() or not ("text" in c) or not str(c.get("text")).to_lower().begins_with(l):
			continue
		if not bodies.any(func(b): return str(c.get_path()).begins_with(b + "/")):
			continue   ## only a row of the open MENU sheet, never a control drawn under it
		var a: Node = c.get_parent()
		while a != null and not (a is ScrollContainer):
			a = a.get_parent()
		if a != null:
			(a as ScrollContainer).ensure_control_visible(c)
			await _frames(4)
			return


func _shot(tag: String) -> void:
	await _frames(4)
	await _ctx.wait(0.25)
	await _ctx.capture("jq1_%s_%s" % [_form, tag], 4000)


## Whether popup `p` scrolls. The verdict is its own ScrollContainer (an internal descendant of the PopupMenu, found
## without entering a child Window, since a submenu is one): its bar shows, or the rows' Control inside it is taller
## than it. Also printed, as readings only: `get_contents_minimum_size()` and `size`, which on the tablet are in the
## popup's own scaled units and so are not compared with the window.
func _scroll(menu: String, p: PopupMenu, must_fit: bool) -> void:
	var sc: ScrollContainer = null
	var stack: Array = [p]
	while not stack.is_empty() and sc == null:
		for c in (stack.pop_back() as Node).get_children(true):
			if c is Window:
				continue   ## a submenu is a child Window: its scroller is not this popup's
			if c is ScrollContainer:
				sc = c
				break
			stack.append(c)
	if p == null:
		_check("SCROLL %s: the popup opened" % menu, false)
		return
	var content := p.get_contents_minimum_size().y
	var given := float(p.size.y)
	var bar := sc != null and sc.get_v_scroll_bar().visible   ## no scroller found: judged on the heights alone
	## The rows' own height inside the scroller against the scroller's height, both in the popup's own units.
	var inner := -1.0
	if sc != null:
		for c in sc.get_children(true):
			if c is Control and not (c is ScrollBar):
				inner = maxf(inner, (c as Control).size.y)
	var win := _vp.get_visible_rect().size
	_l("SCROLL|%s|rows_h=%.0f view_h=%.0f contents=%.0f given=%.0f win=%dx%d bar=%s scroller=%s rows=%d text=%.2f ui=%.2f" % [menu, inner, sc.size.y if sc != null else -1.0, content, given,
		int(win.x), int(win.y), str(bar), str(sc != null), p.item_count, DccSettings.text_size(), DccSettings.ui_scale()])
	if must_fit:
		_check("SCROLL %s fits without scrolling" % menu, not bar and (sc == null or inner <= sc.size.y + 1.0),
			"rows %.0f in %.0f, bar %s" % [inner, sc.size.y if sc != null else -1.0, str(bar)])


## `prefs_must_fit` fails Preferences' own popup when it scrolls even where `must_fit` (the submenus) is only a reading:
## Preferences itself must fit at Text size 150 % and UI scale 150 % (owner follow-up to Ruling JT item 3, 2026-12-08).
func _measure(tag: String, must_fit: bool, prefs_must_fit := false) -> void:
	await _close_all()
	if await _open(["Preferences"]):
		var p := _top_popup()
		await _shot("prefs_" + tag)
		_scroll("Preferences", p, must_fit or prefs_must_fit)
	await _close_all()
	if await _open(["Preferences", "Lighting rig defaults for new worlds"]):
		var p := _top_popup()
		await _shot("light_" + tag)
		_scroll("Lighting rig defaults", p, must_fit)
	await _close_all()
	if await _open(["Preferences", "Application"]):
		var p := _top_popup()
		await _shot("app_" + tag)
		_scroll("Application", p, must_fit)
	await _close_all()
	if await _open(["Preferences", "Performance"]):
		var p := _top_popup()
		await _shot("perf_" + tag)
		_scroll("Performance", p, must_fit)
	await _close_all()


func _windows() -> Array:
	var out: Array = []
	for n in _app.get_tree().root.find_children("*", "Window", true, false):
		if (n as Window).visible and not (n is PopupMenu):
			out.append(n)
	return out


## Presses `chain` and checks that a window not open before is open after; closes it again.
func _opens_window(chain: Array) -> void:
	await _close_all()
	var before := _windows()
	var ok := await _open(chain)
	await _ctx.wait(0.6)
	var fresh := _windows().filter(func(w): return not before.has(w))
	_check("ROW %s opens a window" % " > ".join(chain), ok and not fresh.is_empty(),
		"new: %s" % ", ".join(fresh.map(func(w): return "%s '%s'" % [w.name, (w as Window).title])))
	if not fresh.is_empty():
		await _shot("row_" + str(chain[-1]).replace("…", "").replace(" ", "_"))
	for w in fresh:
		(w as Window).hide()   ## teardown only: Reset's question is never answered
	await _ctx.wait(0.3)


func _rows() -> void:
	var phone := DccTheme.is_phone()
	for leaf in ["Storage locations…", "Assistant…", "Quick bar…", "Keyboard shortcuts…", "Reset to default settings…"]:
		await _opens_window(["Preferences", "Application", leaf])
	## Theme: pick the mode the app is not in, check it is stored, put it back.
	var t0 := DccSettings.theme_mode()
	var pick := "Light" if t0 == "dark" else "Dark"
	await _close_all()
	await _open(["Preferences", "Application", "Theme", pick])
	await _ctx.wait(0.5)
	_check("ROW Application > Theme > %s stores it" % pick, DccSettings.theme_mode() == pick.to_lower(),
		"was %s now %s" % [t0, DccSettings.theme_mode()])
	await _close_all()
	await _open(["Preferences", "Application", "Theme", "Follow system" if t0 == "system" else t0.capitalize()])
	await _ctx.wait(0.5)
	## Units (desktop and phone build it; the tablet's overflow keeps its own top-level Units row).
	if not DccTheme.is_tablet():
		var u0 := DccSettings.units_mode()
		await _close_all()
		await _open(["Preferences", "Application", "Units", DccUnits.label("mi" if u0 != "mi" else "km")])
		await _ctx.wait(0.3)
		_check("ROW Application > Units stores the unit", DccSettings.units_mode() != u0,
			"was %s now %s" % [u0, DccSettings.units_mode()])
		await _close_all()
		await _open(["Preferences", "Application", "Units", DccUnits.label(u0)])
	## Diagnostic trace: Info, then back to Off.
	await _close_all()
	await _open(["Preferences", "Application", "Diagnostic trace", "Info"])
	await _ctx.wait(0.3)
	_check("ROW Application > Diagnostic trace > Info stores it", DccSettings.trace_level() == "info",
		"now '%s'" % DccSettings.trace_level())
	await _close_all()
	await _open(["Preferences", "Application", "Diagnostic trace", "Off"])
	await _ctx.wait(0.3)
	## Stylus: its submenu opens and has rows.
	await _close_all()
	var sok := await _open(["Preferences", "Application", "Stylus"])
	if phone:
		_check("ROW Application > Stylus opens its sheet", sok)
	else:
		var sp := _top_popup()
		_check("ROW Application > Stylus opens its submenu", sok and sp != null and sp.name == "StylusChoice" and sp.item_count > 0,
			"top %s" % (sp.name if sp != null else "none"))
	## Open panels in their own window: desktop only (absent on the phone, disabled with its reason on the tablet).
	if not DccTheme.is_touch():
		var p0 := DccSettings.popout_enabled()
		await _close_all()
		await _open(["Preferences", "Application", "Open panels in their own window"])
		await _ctx.wait(0.3)
		var flipped := DccSettings.popout_enabled() != p0
		await _close_all()
		await _open(["Preferences", "Application"])
		var ap := _top_popup()
		var idx := ap.get_item_index(DccMenus.ID_PREF_POPOUT) if ap != null else -1
		var ticked := idx >= 0 and ap.is_item_checked(idx) == DccSettings.popout_enabled()
		_check("ROW Application > Open panels in their own window flips the setting and its own tick", flipped and ticked,
			"setting %s -> %s, row tick %s" % [str(p0), str(DccSettings.popout_enabled()),
			str(ap.is_item_checked(idx)) if idx >= 0 else "no row"])
		await _close_all()
		await _open(["Preferences", "Application", "Open panels in their own window"])   ## put it back
	await _close_all()


## Ruling JT item 3 (owner, 2026-12-08): the PERFORMANCE band's eight rows are reached through Preferences >
## Performance and work when pressed, and none is left at the top level. GPU acceleration flips `use_gpu` AND its own
## tick, and its readout row under it follows (both read back from the reopened submenu); the five value groups
## (Devices, Multi-GPU mode, CPU worker threads, VRAM budget, Fallback when VRAM full) open their own submenu with rows
## (on the phone, their sheet); Fallback when VRAM full stores a different choice, shown as the Performance row's
## stamped value, and is put back; Try the GPU again is present and, with no readback failure on record, disabled
## with its reason (a real press would do nothing, by design). The ids keep their CommandIndex rows.
## TILES (owner follow-up to Ruling JT item 3, 2026-12-08): the TILES & LOD band's four rows are in
## Preferences > Tiles & LOD and none is left at the top level; each opens its own submenu from there (the node's parent
## is `DccMenus.TILES_PREFS_NODE`); and the Tiled LOD row still carries its value stamp ("Tiled LOD   Auto on zoom"),
## which only the container's own `about_to_popup` writes. The phone's MENU mirror is a list of sheets: it is checked for
## opening only. Must never call a handler: every row is reached by Down and Enter.
func _tiles() -> void:
	var phone := DccTheme.is_phone()
	var leaves := ["Tiled LOD", "Chunk debug overlay"]  ## Tile size and Atlas cache are hidden (`DccWidgets.bake_offered`)
	if not phone:
		await _close_all()
		await _open(["Preferences"])
		var top := _top_popup()
		var left: Array = []
		for i in (top.item_count if top != null else 0):
			for w in leaves:
				if top.get_item_text(i).begins_with(w):
					left.append(top.get_item_text(i))
		_check("TILES no band row is left at the Preferences top level", top != null and left.is_empty(), str(left))
		await _close_all()
		await _open(["Preferences", "Tiles & LOD"])
		var tp := _top_popup()
		var stamped := ""
		for i in (tp.item_count if tp != null else 0):
			if tp.get_item_text(i).begins_with("Tiled LOD"):
				stamped = tp.get_item_text(i)
		await _shot("tiles_open")
		_check("TILES the Tiled LOD row carries its value stamp", tp != null and tp.item_count == 4 and stamped.contains("Auto on zoom"),
			"rows %d, '%s'" % [tp.item_count if tp != null else -1, stamped])
	for leaf in leaves:
		await _close_all()
		var ok := await _open(["Preferences", "Tiles & LOD", leaf])
		if phone:
			_check("TILES Tiles & LOD > %s opens its sheet" % leaf, ok)
		else:
			var sp := _top_popup()
			_check("TILES Tiles & LOD > %s opens its submenu" % leaf, ok and sp != null and sp.get_parent() != null
				and (sp.get_parent() as Node).name == DccMenus.TILES_PREFS_NODE and sp.item_count > 0, "top %s" % (sp.name if sp != null else "none"))
	await _close_all()


func _perf() -> void:
	var phone := DccTheme.is_phone()
	if not phone:
		await _close_all()
		await _open(["Preferences"])
		var top := _top_popup()
		var left: Array = []
		for i in (top.item_count if top != null else 0):
			var t := top.get_item_text(i)
			for w in ["GPU acceleration", "Devices", "Multi-GPU mode", "CPU worker threads", "VRAM budget", "Fallback when VRAM full", "Try the GPU again"]:
				if t.begins_with(w):
					left.append(t)
		_check("PERF no band row is left at the Preferences top level", top != null and left.is_empty(), str(left))
		await _close_all()
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge, true)
	var ids := {}
	for r in idx.all():
		if String((r as Dictionary).get("kind", "")) == "menu":
			ids[int((r as Dictionary).get("_id", -1))] = true
	_check("PERF the GPU toggle and Try the GPU again keep their CommandIndex rows (ids %d, %d)" % [DccMenus.ID_PREF_GPU, DccMenus.ID_PREF_GPU_RETRY],
		ids.has(DccMenus.ID_PREF_GPU) and ids.has(DccMenus.ID_PREF_GPU_RETRY))
	## GPU acceleration: a real press flips the parameter; the reopened submenu's tick and readout follow.
	var g0 := bool(_app.bridge.param_get("use_gpu"))
	var read0 := ""
	if not phone:
		await _close_all()
		await _open(["Preferences", "Performance"])
		var pp := _top_popup()
		var gi := pp.get_item_index(DccMenus.ID_PREF_GPU) if pp != null else -1
		read0 = pp.get_item_text(gi + 1) if gi >= 0 else ""
	await _close_all()
	await _open(["Preferences", "Performance", "GPU acceleration"])
	await _ctx.wait(0.4)
	var g1 := bool(_app.bridge.param_get("use_gpu"))
	if phone:
		_check("PERF Performance > GPU acceleration flips use_gpu", g1 != g0, "%s -> %s" % [str(g0), str(g1)])
	else:
		await _close_all()
		await _open(["Preferences", "Performance"])
		var pp := _top_popup()
		var gi := pp.get_item_index(DccMenus.ID_PREF_GPU) if pp != null else -1
		var read1 := pp.get_item_text(gi + 1) if gi >= 0 else ""
		await _shot("perf_after_gpu")
		_check("PERF Performance > GPU acceleration flips use_gpu and its own tick", g1 != g0 and gi >= 0 and pp.is_item_checked(gi) == g1,
			"%s -> %s, tick %s" % [str(g0), str(g1), str(pp.is_item_checked(gi)) if gi >= 0 else "no row"])
		_check("PERF ... and the readout row under it follows", read1 != "" and read1 != read0, "'%s' -> '%s'" % [read0, read1])
	await _close_all()
	await _open(["Preferences", "Performance", "GPU acceleration"])   ## put it back
	await _ctx.wait(0.4)
	_check("PERF GPU acceleration put back", bool(_app.bridge.param_get("use_gpu")) == g0)
	## The five value groups open their own level.
	for leaf in ["Devices", "Multi-GPU mode", "CPU worker threads", "VRAM budget", "Fallback when VRAM full"]:
		await _close_all()
		var ok := await _open(["Preferences", "Performance", leaf])
		if phone:
			_check("PERF Performance > %s opens its sheet" % leaf, ok)
		else:
			var sp := _top_popup()
			_check("PERF Performance > %s opens its submenu" % leaf, ok and sp != null and sp.get_parent() != null
				and (sp.get_parent() as Node).name == DccMenus.PERF_PREFS_NODE and sp.item_count > 0, "top %s" % (sp.name if sp != null else "none"))
	## Fallback when VRAM full: choose the other value, see it stamped on the Performance row, put it back.
	if not phone:
		await _close_all()
		await _open(["Preferences", "Performance", "Fallback when VRAM full"])
		var fp := _top_popup()
		var cur := -1
		for i in (fp.item_count if fp != null else 0):
			if fp.is_item_checked(i):
				cur = i
		var other := ""
		for i in (fp.item_count if fp != null else 0):
			if i != cur and not fp.is_item_separator(i) and not fp.is_item_disabled(i):
				other = fp.get_item_text(i)
				break
		var was := fp.get_item_text(cur) if cur >= 0 else ""
		await _close_all()
		await _open(["Preferences", "Performance", "Fallback when VRAM full", other])
		await _ctx.wait(0.3)
		await _close_all()
		await _open(["Preferences", "Performance"])
		var pp := _top_popup()
		var row := ""
		for i in (pp.item_count if pp != null else 0):
			if pp.get_item_text(i).begins_with("Fallback when VRAM full"):
				row = pp.get_item_text(i)
		_check("PERF Fallback when VRAM full > %s is stored and stamped on its row" % other, other != "" and row.ends_with(other), "row '%s'" % row)
		await _close_all()
		if was != "":
			await _open(["Preferences", "Performance", "Fallback when VRAM full", was])
		## Try the GPU again: present, and disabled with its reason while nothing is banned.
		await _close_all()
		await _open(["Preferences", "Performance"])
		pp = _top_popup()
		var ri := pp.get_item_index(DccMenus.ID_PREF_GPU_RETRY) if pp != null else -1
		var banned := bool(_app.bridge.gpu_readback_failed())
		_check("PERF Try the GPU again is in Performance, enabled exactly when a readback failure is on record",
			ri >= 0 and pp.is_item_disabled(ri) == (not banned) and pp.get_item_tooltip(ri) != "",
			"row %d disabled %s banned %s" % [ri, str(pp.is_item_disabled(ri)) if ri >= 0 else "-", str(banned)])
	await _close_all()


func _light() -> void:
	await _close_all()
	await _open(["Preferences", "Lighting rig defaults for new worlds", "Azimuth", "270 deg"])
	await _ctx.wait(0.3)
	var stored := DccSettings.lighting_defaults()
	_check("LIGHT Azimuth > 270 deg stores it", DccSettings.has_lighting_default("sun_az_deg")
		and is_equal_approx(float(stored.get("sun_az_deg", -1.0)), 270.0), "stored %s" % str(stored))
	await _close_all()
	if not DccTheme.is_phone():
		await _open(["Preferences", "Lighting rig defaults for new worlds"])
		var lp := _top_popup()
		var row := ""
		for i in (lp.item_count if lp != null else 0):
			if lp.get_item_text(i).begins_with("Azimuth"):
				row = lp.get_item_text(i)
		await _shot("light_after_270")
		_check("LIGHT the Azimuth row shows the stored rung", row.contains("270 deg"), "row '%s'" % row)
		await _close_all()
	await _open(["Preferences", "Lighting rig defaults for new worlds", "Use the engine's own rig"])
	await _ctx.wait(0.3)
	_check("LIGHT Use the engine's own rig forgets it", not DccSettings.has_lighting_default("sun_az_deg"))
	await _close_all()


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_form = OS.get_environment("JQ1_FORM")
	if _form == "":
		_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_l("FORM|%s phone=%s tablet=%s touch=%s canvas=%s" % [_form, str(DccTheme.is_phone()), str(DccTheme.is_tablet()),
		str(DccTheme.is_touch()), str(_vp.get_visible_rect().size)])
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
		await DriveCtx.click(_ctx, Vector2(e["rect"][0] + e["rect"][2] / 2.0, e["rect"][1] + e["rect"][3] / 2.0))
		await _ctx.wait(0.8)
		if DccTheme.is_phone():
			var c := _find("CANCEL")
			if not c.is_empty():
				await DriveCtx.click(_ctx, Vector2(c["rect"][0] + c["rect"][2] / 2.0, c["rect"][1] + c["rect"][3] / 2.0))
	await _ctx.wait(1.0)
	await _close_all()
	var only := OS.get_environment("JQ1_ONLY")
	if not DccTheme.is_phone() and only in ["", "scroll"]:
		await _measure("default", OS.get_environment("JQ1_FIT") != "0")
	if DccTheme.is_phone():
		## Frames of the phone's MENU mirror of the new levels (no popup to measure: the phone's sheet is a list).
		for chain in [["Preferences"], ["Preferences", "Application"], ["Preferences", "Performance"], ["Preferences", "Lighting rig defaults for new worlds"],
				["Preferences", "Lighting rig defaults for new worlds", "Azimuth"]]:
			await _close_all()
			_check("PHONE MENU > %s opens" % " > ".join(chain), await _open(chain))
			await _shot("phone_" + str(chain[-1]).split(" ")[0])
	if only in ["", "rows"]:
		await _rows()
	if only in ["", "light"]:
		await _light()
	if only in ["", "perf"]:
		await _perf()
	if only in ["", "tiles"]:
		await _tiles()
	if OS.get_environment("JQ1_EXTRA") == "1" and not DccTheme.is_phone():
		## Text size 150 %, set by pressing the moved row itself; then UI scale 150 % the same way.
		await _close_all()
		await _open(["Preferences", "Application", "Text size", "150 %"])
		await _ctx.wait(1.0)
		_check("ROW Application > Text size > 150 % stores it", is_equal_approx(DccSettings.text_size(), 1.5),
			"now %.2f" % DccSettings.text_size())
		await _measure("text150", false, true)
		await _open(["Preferences", "Application", "Text size", "100 %"])
		await _ctx.wait(1.0)
		await _close_all()
		await _open(["Preferences", "Application", "UI scale", "150 %"])
		await _ctx.wait(1.5)
		_check("ROW Application > UI scale > 150 % stores it", is_equal_approx(DccSettings.ui_scale(), 1.5),
			"now %.2f" % DccSettings.ui_scale())
		await _measure("ui150", false, true)
		await _close_all()
		await _open(["Preferences", "Application", "UI scale", "100 %"])   ## restore: the scratch config outlives this run
		await _ctx.wait(1.0)
	_l("DONE")
