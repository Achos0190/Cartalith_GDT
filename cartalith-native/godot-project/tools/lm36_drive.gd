extends RefCounted
## The Label manager's LM-3 to LM-6 probe (Ruling JK, JL; `LABEL_MANAGER_SCOPE.md`): the Style column, placement, lock,
## the sort choice and keyboard navigation (the LM-2 leftovers D9, D10), and the tablet and phone forms (LM-4), each checked
## in the REAL shell with real clicks and keys, on what the engine hands the map and what the map draws (its live pass and
## frames), never on the window's own answer.
##
## Run (windowed; the launcher holds `C:/cw/.win_lock`, scratches APPDATA, LOCALAPPDATA and CARTALITH_CONFIG_PATH):
##   python -I tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/lm36_drive.gd --dll DLL --out DIR --root ROOT
## Env: LM36_MODE `desktop` (default), `scale` (desktop at UI scale 1.5 and text size 150 %, restored on exit), `tablet`,
## `phone`; LM36_SHOTS a folder for full-resolution frames; LM36_SEED the world seed (default 490060, the LM-2 probes').
## Logs `ok` / `FAIL` / `INFO`; one FAIL makes the launcher exit 1. Each check's mutant is named in
## `docs/evidence/label-manager-lm3-lm6-2026-12-07/README.md`. Saves only to LM36_SAVE (a scratch folder).

var _ctx
var _app
var _b
var _fails := 0
var _n := 0
var _mode := ""
var _shots := ""


func _check(what: String, cond: bool, detail: String = "") -> bool:
	_n += 1
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])
	return cond


func _info(s: String) -> void:
	_ctx.log("INFO " + s)


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _frames(n: int) -> void:
	await DriveCtx._frames(_ctx, n)


func _shot(label: String) -> Image:
	await _frames(4)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _mode, label])
	return img


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _wait_entry(pred: Callable, secs: float = 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(_ctx):
			if pred.call(e):
				return e
		await _ctx.wait(0.25)
	return {}


func _click(c: Control) -> void:
	await _reach(c)
	await DriveCtx.click(_ctx, DriveCtx.rect_of(c).get_center())
	await _frames(3)


## A real press on the track of slider `s` at fraction `t` of its width (Godot jumps the grabber there and emits
## drag_started / drag_ended), so a drag's one-gesture undo path runs.
func _slide(s: HSlider, t: float) -> void:
	await _reach(s)
	var r := DriveCtx.rect_of(s)
	var at := Vector2(r.position.x + r.size.x * t, r.get_center().y)
	DriveCtx._motion(_ctx, at)
	await _frames(2)
	DriveCtx._button(_ctx, at, true)
	await _frames(2)
	DriveCtx._button(_ctx, at, false)
	await _frames(4)


## Opens OptionButton `ob` with a real click and activates its row `label` with real keys.
func _choose(ob: OptionButton, label: String) -> bool:
	await _click(ob)
	await _ctx.wait(0.3)
	var ok: bool = await DriveCtx.click_popup_item(_ctx, ob.get_popup(), label)
	await _frames(4)
	return ok


## Where the window shows Labels and Style as tabs (tablet, phone, a narrow desktop), a real tap on the tab that holds
## `c` first; then the style column is scrolled to show it, as a user's scroll would (`ensure_control_visible`). A no-op
## on the three-column desktop, where everything is already on screen.
func _reach(c: Control) -> void:
	var w = _lm()
	if w == null or c == null or not w.visible or not w.is_ancestor_of(c):
		return
	var tabs: Control = _node("LmTabs")
	var sc: ScrollContainer = _node("LmStyleScroll")
	if tabs != null and tabs.is_visible_in_tree() and not c.is_visible_in_tree() and not tabs.is_ancestor_of(c):
		var tab: Control = _node("LmTabStyle") if sc.is_ancestor_of(c) else _node("LmTabLabels")
		await DriveCtx.click(_ctx, DriveCtx.rect_of(tab).get_center())
		await _frames(4)
	if sc.is_ancestor_of(c) and c.is_visible_in_tree():
		sc.ensure_control_visible(c)
		await _frames(3)


func _key(code: Key, shift := false, ctrl := false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.shift_pressed = shift
		k.ctrl_pressed = ctrl
		DriveCtx._vp(_ctx).push_input(k)
		await _frames(2)


func _wait_world() -> void:
	await _ctx.wait(2.0)
	var end := Time.get_ticks_msec() + 600000
	while Time.get_ticks_msec() < end and (_b.generating or not _b.has_world \
			or (_app.busy_overlay != null and _app.busy_overlay.visible)):
		await _ctx.wait(1.0)
	await _ctx.wait(4.0)
	await _frames(20)


## Past the boot screen, then a world with seed LM36_SEED through the engine call New World's Create makes (setup only,
## as `line_labels_drive.gd` makes its world; the windows under test are driven with real input).
func _new_world() -> void:
	if _mode in ["tablet", "phone"]:
		await _touch_world()
		return
	var cont := await _wait_entry(func(e): return str(e["text"]).strip_edges() in ["Continue without a world", "CANCEL", "Cancel"] and e["class"].contains("Button"), 40.0)
	if not cont.is_empty():
		await DriveCtx.click(_ctx, _centre(cont))
		await _ctx.wait(0.8)
	var ok: bool = await DriveCtx.menu_open(_ctx, "File", "New world")
	await _ctx.wait(1.5)
	var gen := await _wait_entry(func(e): return e["class"].contains("Button") and e["enabled"] \
		and str(e["text"]).strip_edges().to_lower() in ["generate world", "create", "create world"] \
		and (_app.get_node(NodePath(e["path"])) as Node).get_window() != _app.get_window(), 20.0)
	if gen.is_empty():
		_check("New World offers its generate button", false, "menu %s" % ok)
		return
	for nd in _app.get_tree().root.find_children("*", "SpinBox", true, false):
		var holder: Node = nd.get_parent()
		while holder != null:
			if "seed_input" in holder and holder.get("seed_input") == nd:
				await DriveCtx.type_text(_ctx, (nd as SpinBox).get_line_edit(), _env("LM36_SEED", "490060"))
				break
			holder = holder.get_parent()
	await DriveCtx.click(_ctx, _centre(gen))
	await _wait_world()
	_check("a world exists", _b.has_world, str(_b.grid_size()))


## The touch forms boot onto the worlds grid / list: past it with real taps (the phone's "+ NEW WORLD" then CANCEL, the
## tablet's "Continue without a world"), then the world New World's Create makes (`line_labels_drive.gd`'s setup).
func _touch_world() -> void:
	var size: Vector2 = _app.get_viewport().get_visible_rect().size
	var first := await _wait_entry(func(e): return str(e["text"]).strip_edges() in ["+ NEW WORLD", "Continue without a world"], 40.0)
	if not first.is_empty():
		await DriveCtx.click(_ctx, _centre(first))
		await _ctx.wait(0.8)
	if str(first.get("text", "")).strip_edges() == "+ NEW WORLD":
		var cancel := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "CANCEL", 20.0)
		if not cancel.is_empty():
			await DriveCtx.click(_ctx, _centre(cancel))
			await _ctx.wait(0.8)
	_b.generate({"seed": int(_env("LM36_SEED", "490060")), "width_km": 1200.0, "grid_w": 1024, "grid_h": 640,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	await _wait_world()
	var t_end := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < t_end and not _b.market_table_ready():
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	_check("a world exists", _b.has_world, "%s, screen %s" % [str(_b.grid_size()), str(size)])


func _lm():
	return _app.get("label_manager_window")


func _open() -> bool:
	var ok := false
	if _mode == "phone":
		ok = await _phone_open()
	else:
		ok = await DriveCtx.menu_open(_ctx, "Records", "Label manager")
	await _ctx.wait(0.8)
	var w = _lm()
	if not ok:
		for e in DriveCtx.dump_ui(_ctx, "abel"):
			_info("open: saw %s %s at %s" % [e["class"], str(e["text"]).left(40), str(e["rect"])])
	return ok and w != null and w.visible


## The phone: MENU, then Records (real taps through `DriveCtx.menu_open`), then the "Label manager…" row, scrolled into
## view as a user's swipe would (`ensure_control_visible`: the Records page is taller than the 6T's screen), then a tap.
func _phone_open() -> bool:
	if not await DriveCtx.menu_open(_ctx, "Records", ""):
		return false
	await _frames(10)
	for n in _app.get_tree().root.find_children("*", "Control", true, false):
		var c := n as Control
		if not c.is_visible_in_tree() or not ("text" in c) or str(c.get("text")).strip_edges().trim_suffix("…") != "Label manager":
			continue
		var sc: Node = c.get_parent()
		while sc != null and not (sc is ScrollContainer):
			sc = sc.get_parent()
		if sc != null:
			(sc as ScrollContainer).ensure_control_visible(c)
			await _frames(4)
		await DriveCtx.click(_ctx, DriveCtx.rect_of(c).get_center())
		await _frames(10)
		return true
	for n in _app.get_tree().root.find_children("*", "Control", true, false):
		if "text" in n and str(n.get("text")).to_lower().contains("label"):
			_info("phone open: saw %s '%s' visible %s at %s" % [n.get_class(), str(n.get("text")).left(30), (n as Control).is_visible_in_tree(), str(DriveCtx.rect_of(n))])
	return false


func _node(name: String) -> Node:
	return _lm().find_child(name, true, false)


## The engine's renderer rows (`labels_render_list`), by key.
func _render_rows() -> Dictionary:
	var out := {}
	for r in _b.world_gen.labels_render_list():
		if (r as Dictionary).has("key"):
			out[String(r["key"])] = r
	return out


func _rows_of(kind: String) -> Array:
	var out: Array = []
	for r in _render_rows().values():
		if String(r.get("kind", "")) == kind:
			out.append(r)
	return out


## Every visible button-like control of the window, for the touch-floor checks (both axes against 44 dp in click px).
func _small_targets(root: Node, floor_px: float) -> Array:
	var out: Array = []
	for c in root.find_children("*", "BaseButton", true, false):
		var bc := c as BaseButton
		if not bc.is_visible_in_tree() or bc.disabled:
			continue
		var r := DriveCtx.rect_of(bc)
		if r.size.x < floor_px - 0.5 or r.size.y < floor_px - 0.5:
			out.append("%s %s" % [bc.name, str(r.size.round())])
	return out


func _redraw() -> void:
	_app.viewport.refresh_annotations()
	_app.viewport.overlay.queue_redraw()
	await _frames(12)


# ------------------------------------------------------------------------------------------------- desktop legs

func _leg_layout() -> void:
	var w = _lm()
	var style: Control = _node("LmStyleScroll")
	var list: Control = _node("LmList")
	_check("L1 the Style column is drawn beside the list on the desktop", style != null and style.is_visible_in_tree() \
		and list.is_visible_in_tree() and DriveCtx.rect_of(style).position.x >= DriveCtx.rect_of(list).end.x - 2.0,
		"style %s list %s" % [str(DriveCtx.rect_of(style)) if style else "none", str(DriveCtx.rect_of(list))])
	var scr := DriveCtx.rect_of(_app.get_tree().root.get_visible_rect()) if false else Rect2(Vector2.ZERO, _app.get_tree().root.get_visible_rect().size * _app.get_tree().root.content_scale_factor)
	var wr := Rect2(Vector2(w.position), Vector2(w.size))
	## The window, and every control of its third column (the content can outgrow a window the shell keeps on screen:
	## at UI scale 1.5 the style column ran past the right edge before it became a tab).
	var past := []
	for c in style.find_children("*", "Control", true, false):
		if (c as Control).is_visible_in_tree() and DriveCtx.rect_of(c).end.x > scr.end.x + 1.0:
			past.append(c.name)
	_check("L2 the window, with its third column, fits the screen", scr.grow(1.0).encloses(wr) and past.is_empty(), "window %s screen %s, past the edge %s" % [str(wr), str(scr), str(past.slice(0, 4))])
	await _shot("open")


## Region: font Cinzel (real popup keys), then the size slider (a real press): the engine's rows carry the font, the class
## slot moved, the dock's dial shows it, the map's drawn region name changed, and Ctrl+Z gives the font back.
func _leg_style() -> void:
	var regions := _rows_of("region")
	if not _check("S0 the world has region rows", not regions.is_empty()):
		return
	_check("S1 Style for: Region chosen with real keys", await _choose(_node("LmScope"), "Region"))
	var before: Image = await _map_shot("region_before")
	_check("S2 Font: Cinzel chosen with real keys", await _choose(_node("LmFont"), "Cinzel"))
	await _redraw()
	var r1 := _rows_of("region")
	_check("S3 every region row now carries the Cinzel face", r1.all(func(r): return String(r.get("font", "")) == "Cinzel"), str(r1.map(func(r): return r.get("font"))))
	_check("S4 the shell's next undo is the font step", String(_app.undo_target_label()).to_lower().contains("font"), _app.undo_target_label())
	var after: Image = await _map_shot("region_cinzel")
	var ov = _app.viewport.overlay
	## Every region name drawn, its box clipped to the frame by `_diff`: the one that changed most (on the phone some lie
	## under the bottom sheet or off the narrow screen, where the frame cannot show a change).
	var drawn_box := Rect2()
	var diff := -1
	for r in regions:
		var st: Dictionary = ov.label_draw_state(String(r["key"]))
		if bool(st.get("drawn", false)) and st.get("box") is Rect2:
			var cb := _grid_to_canvas(st["box"])
			var d := _diff(before, after, cb.grow(4.0))
			if d > diff:
				diff = d
				drawn_box = cb
	_check("S5 the drawn region name changed face on the map (pixels in its box)", drawn_box.size.x > 0.0 and diff > 30, "box %s changed px %d" % [str(drawn_box), diff])
	var size0: float = _class_size("region")
	await _slide(_node("LmSize"), 0.9)
	await _redraw()
	var size1: float = _class_size("region")
	_check("S6 the size slider moved the region class slot (one source with the dock)", size1 > size0 + 1.0, "%.1f -> %.1f" % [size0, size1])
	var carto = _lm()._carto_workspace()
	var dock_size := -1.0
	if carto != null:
		for s in carto.get("_label_class_specs"):
			if String(s.get("key", "")) == "region":
				dock_size = float(s["size"])
	_check("S7 the CARTO dock's region dial reads the same size", is_equal_approx(dock_size, size1), "dock %.1f engine %.1f" % [dock_size, size1])
	_check("S8 the region rows are drawn at the new size", _rows_of("region").all(func(r): return is_equal_approx(float(r["size"]), size1)))
	# Undo twice (the size step, then the font step) with real presses on the window's Undo.
	for i in 2:
		await _click(_node("LmUndo"))
		await _frames(6)
	await _ctx.wait(0.5)
	_check("S9 undo gives the font back", _rows_of("region").all(func(r): return String(r.get("font", "")) != "Cinzel"))
	_check("S10 the window follows the undo (Font reads Default)", (_node("LmFont") as OptionButton).selected == 0, str((_node("LmFont") as OptionButton).selected))
	_check("S11 undo gives the class size back", is_equal_approx(_class_size("region"), size0), "%.1f" % _class_size("region"))


## A frame of the map with the window closed (its Close, a real press) and opened again from the Records menu, so the
## window does not cover the names the check reads; the window keeps its scope (it is kept between opens).
func _map_shot(label: String) -> Image:
	await _click(_lm().get_ok_button())
	await _ctx.wait(0.5)
	var img := await _shot(label)
	await _open()
	return img


func _class_size(key: String) -> float:
	for r in _b.label_class_table().get("classes", []):
		if String(r["key"]) == key:
			return float(r["size"])
	return -1.0


func _grid_to_canvas(b: Rect2) -> Rect2:
	var ov = _app.viewport.overlay
	var rect: Rect2 = ov._displayed_rect()
	var gs: Vector2 = Vector2(_b.grid_size())
	var p0: Vector2 = ov.get_global_transform_with_canvas() * (rect.position + b.position / gs * rect.size)
	var p1: Vector2 = ov.get_global_transform_with_canvas() * (rect.position + b.end / gs * rect.size)
	var k: float = _app.get_tree().root.content_scale_factor
	return Rect2(p0 * k, (p1 - p0) * k)


func _diff(a: Image, b: Image, r: Rect2) -> int:
	if a == null or b == null or a.get_size() != b.get_size():
		return -1
	var n := 0
	var ri := Rect2i(r).intersection(Rect2i(Vector2i.ZERO, a.get_size()))
	for y in range(ri.position.y, ri.end.y):
		for x in range(ri.position.x, ri.end.x):
			var ca := a.get_pixel(x, y)
			var cb := b.get_pixel(x, y)
			if absf(ca.r - cb.r) + absf(ca.g - cb.g) + absf(ca.b - cb.b) > 0.15:
				n += 1
	return n


## Lake: Case UPPERCASE (real keys): the rows' drawn text is the name in capitals and the name itself is kept.
func _leg_case() -> void:
	if _rows_of("lake").is_empty():
		_info("no lake rows in this world: the case leg runs on regions")
	var scope := "Lake" if not _rows_of("lake").is_empty() else "Region"
	await _choose(_node("LmScope"), scope)
	_check("C1 Case: UPPERCASE chosen with real keys", await _choose(_node("LmCase"), "UPPERCASE"))
	await _redraw()
	var rows := _rows_of(scope.to_lower())
	_check("C2 every %s row is drawn in capitals, its name kept" % scope.to_lower(), not rows.is_empty() and rows.all(func(r):
		var nm := String(r.get("name", r["text"]))
		return String(r["text"]) == nm.to_upper() and String(r.get("case", "")) == "upper"), str(rows.slice(0, 2).map(func(r): return [r["text"], r.get("name")])))
	await _shot("lake_upper")
	_check("C3 Reset this scope pressed", true)
	await _click(_node("LmResetScope"))
	await _redraw()
	_check("C4 the reset gives the written case back", _rows_of(scope.to_lower()).all(func(r): return not r.has("case")))


## Ruling JL: with no style set, a mountain range's name is drawn in spaced capitals with a halo (the range default).
func _leg_range() -> void:
	var rows := _rows_of("range")
	if rows.is_empty():
		_info("no range rows in this world (labels_follow_lines off or no named range): JL leg skipped")
		return
	_check("J1 every range name is drawn in capitals with tracking and a halo by default (Ruling JL)", rows.all(func(r):
		return String(r.get("case", "")) == "upper" and float(r.get("tracking_em", 0.0)) >= 0.25 and float(r.get("halo_em", 0.0)) > 0.1),
		str(rows.slice(0, 2).map(func(r): return [r["text"], r.get("tracking_em"), r.get("halo_em")])))


## Settlement: grid place BL (a real press): the pins' name plan sets the placed names below-left of their pins (a
## landmark's name is drawn only beside a shown landmark pin, and none is at the fit view of a new world).
func _leg_place() -> void:
	await _choose(_node("LmScope"), "Settlement")
	var auto := await _bl_count()
	await _click(_node("LmPos_bl"))
	await _redraw()
	var rows: Array = _b.settlement_name_rows()
	_check("P1 the settlement name rows carry the chosen place", not rows.is_empty() and rows.all(func(r): return String(r.get("place", "")) == "bl"))
	var chosen := await _bl_count()
	## More names below-left of their pin than under Automatic (a crowded map, or text at 150 %, keeps some elsewhere:
	## the chosen place is tried first, never forced).
	_check("P2 more settlement names stand below-left of their pin than under Automatic", chosen[1] > 0 and chosen[0] > auto[0],
		"%d of %d (Automatic: %d of %d)" % [chosen[0], chosen[1], auto[0], auto[1]])
	await _map_shot("settlement_bl")
	await _click(_node("LmPosAuto"))
	await _redraw()
	_check("P3 Automatic drops the place", _b.settlement_name_rows().all(func(r): return not r.has("place")))


## `[below-left, placed]`: the pins' drawn names (the front placement plan) whose box centre is left of and below its pin.
func _bl_count() -> Array:
	await _redraw()
	var ov = _app.viewport.overlay
	var rows: Array = _b.settlement_name_rows()
	if not rows.is_empty():
		ov.label_draw_state(String(rows[0]["key"]))   ## lays the pins' name plan for the live view
	var n := 0
	var bl := 0
	var sl: Dictionary = ov.get("_layers").get("settlements", {})
	if not sl.is_empty() and sl.get("plan") != null and sl["plan"][int(sl["front"])] != null:
		for en: Dictionary in sl["plan"][int(sl["front"])]["entries"]:
			if not (en.get("box") is Rect2) or not en.has("pin"):
				continue
			n += 1
			var bb: Rect2 = en["pin"]["bbox"]
			var box: Rect2 = en["box"]
			if box.get_center().x < bb.get_center().x and box.get_center().y > bb.get_center().y:
				bl += 1
	return [bl, n]


## River: offset slider and other places. The laid river glyphs move off the line; "try other places" offers more.
func _leg_line() -> void:
	var ov = _app.viewport.overlay
	if not ov.get("_line_labels_on"):
		_info("labels_follow_lines off: line legs skipped")
		return
	await _choose(_node("LmScope"), "River")
	await _redraw()
	## x16 about the longest named river's middle, by REAL magnify gestures (`line_labels_drive.gd`'s way): at the fit view
	## of a 2048-cell world no river carries its name.
	var rl: Array = ov.get("_river_label_rows")
	if not rl.is_empty():
		var pts: PackedVector2Array = rl[0]["points"]   ## the rows are sorted by discharge: the largest river
		await _click(_lm().get_ok_button())   ## the window must not take the pinch
		await _zoom_by(16.0, pts[pts.size() / 2])   ## this world lays river names from about x16 (line_labels_drive census)
		await _open()
	await _slide((_node("LmOffset") as HSlider), 0.98)
	var g0 := await _river_glyphs()
	await _slide((_node("LmOffset") as HSlider), 0.02)
	var g1 := await _river_glyphs()
	_check("R1 the river offset reached the engine rows", _b.river_name_rows().any(func(r): return r.has("line_off")))
	_check("R2 the laid river names moved with the offset", (not g0.is_empty() or not g1.is_empty()) and g0 != g1, "%d names before, %d after" % [g0.size(), g1.size()])
	_info("R rows %d, names now %d, river_name_rows %d" % [ov.get("_river_label_rows").size(), ov.get("_river_glyphs").size(), _b.river_name_rows().size()])
	await _map_shot("river_offset")
	_info("R after a drawn frame: names %d" % ov.get("_river_glyphs").size())
	await _click(_node("LmOther"))
	await _redraw()
	_check("R3 Try other places reached the engine rows", _b.river_name_rows().any(func(r): return bool(r.get("line_other", false))))
	var rows: Array = ov.get("_river_label_rows")
	var most := 0
	if not rows.is_empty():
		var pts := PackedVector2Array()
		for p: Vector2 in rows[0]["points"]:
			pts.append(p * 4.0)
		var adv := PackedFloat64Array([6.0, 6.0, 6.0, 6.0])
		most = ov._line_places(pts, adv, 0.0, true).size()
	_check("R4 with it on, the map has more than one place along a long river to try", most > 1, "places %d" % most)
	## Back to the fit view for the legs after this one (the region names the lock leg reads are drawn there).
	await _click(_lm().get_ok_button())
	_app.viewport.reset_view()
	await _ctx.wait(1.5)
	await _open()


## Zooms the map by `factor` about grid point `pivot` with REAL `InputEventMagnifyGesture`s (one delivery per event).
func _zoom_by(factor: float, pivot: Vector2) -> void:
	var ov = _app.viewport.overlay
	var goal: float = _app.viewport.zoom() * factor
	var guard := 0
	while absf(_app.viewport.zoom() / goal - 1.0) > 0.02 and guard < 10:
		var ev := InputEventMagnifyGesture.new()
		var vr: Rect2 = DriveCtx.rect_of(_app.viewport)
		ev.position = ov.get_screen_transform() * ov._point_to_screen(pivot, ov._displayed_rect())
		if not vr.has_point(ev.position):
			ev.position = vr.get_center()
		ev.factor = clampf(goal / _app.viewport.zoom(), 0.25, 4.0)
		var before: float = _app.viewport.zoom()
		Input.parse_input_event(ev)
		var t0 := Time.get_ticks_msec()
		while is_equal_approx(_app.viewport.zoom(), before) and Time.get_ticks_msec() - t0 < 2000:
			await _ctx.wait(0.1)
		guard += 1
	await _ctx.wait(1.0)
	_info("zoom now %.3f (goal %.3f)" % [_app.viewport.zoom(), goal])


## The river names the map laid after the last change (they are laid on the frame that draws them): waits for a set.
func _river_glyphs() -> Array:
	await _redraw()
	var ov = _app.viewport.overlay
	## Every name this zoom lays anywhere, not only near the drawn region (`line_labels_drive.gd`'s way: the layout does
	## not depend on where the view is, and the pass lays only names near the region), then the real region back.
	var saved: Rect2 = ov._visible_local
	ov._visible_local = Rect2(-1e9, -1e9, 2e9, 2e9)
	ov.set("_river_key", [])
	ov._ensure_river_labels(ov._displayed_rect())
	var g: Array = ov.get("_river_glyphs").map(func(e): return e["glyphs"])
	ov._visible_local = saved
	ov.set("_river_key", [])
	ov.queue_redraw()
	return g


## Region lock: a real press on Lock records where the region names are drawn; a regenerate leaves them there.
func _leg_lock() -> void:
	await _choose(_node("LmScope"), "Region")
	await _click(_node("LmLock"))
	await _ctx.wait(0.5)
	var st: Dictionary = _b.label_style_state()
	var n := int(st["locked_n"].get("region", 0))
	_check("L3 Lock records the drawn region names", n > 0, "locked %d" % n)
	var before := {}
	for r in _rows_of("region"):
		if bool(r.get("locked", false)):
			before[r["key"]] = Vector2(r["x"], r["y"])
	var carto = _lm()._carto_workspace()
	if carto != null:
		carto._regenerate_labels()
		await _ctx.wait(1.0)
	var kept := 0
	for r in _rows_of("region"):
		if before.has(r["key"]) and Vector2(r["x"], r["y"]).is_equal_approx(before[r["key"]]):
			kept += 1
	_check("L4 after a regenerate every locked region name is where it was locked", kept == before.size() and kept > 0, "%d of %d" % [kept, before.size()])
	await _click(_node("LmLock"))
	var st5: Dictionary = _b.label_style_state()
	_check("L5 Unlock clears the records and the category's lock", int(st5["locked_n"].get("region", 0)) == 0 		and not bool(st5["place"]["region"].get("lock", true)))


## Q12 sort and D10 keys.
func _leg_sort_keys() -> void:
	var w = _lm()
	await _click(_node("LmSortWeight"))
	var flat: Array = w.get("_flat")
	var weight: PackedFloat64Array = w.get("_weight")
	var ok := true
	var cur: Array = []
	for e in flat + [{}]:
		if e is Dictionary:
			for j in range(1, cur.size()):
				if weight[cur[j - 1]] < weight[cur[j]]:
					ok = false
			cur = []
		else:
			cur.append(int(e))
	_check("K1 Weight sorts every group heaviest first", ok and weight.size() > 0)
	await _click(_node("LmSortName"))
	# Keys: a real click on the first row, then Down twice and Space.
	var first: Control = null
	for s in w.get("_pool"):
		if (s as Control).visible and int(s.get_meta("flat", -1)) >= 0 and w.get("_flat")[int(s.get_meta("flat"))] is int:
			first = s
			break
	if not _check("K2 a row to start from", first != null):
		return
	var r := DriveCtx.rect_of(first)
	await DriveCtx.click(_ctx, Vector2(r.position.x + r.size.x * 0.45, r.get_center().y))
	var a0: String = w.get("_anchor")
	var keys: PackedStringArray = w.get("_keys")
	var rows := PackedStringArray()
	for e in w.get("_flat"):
		if e is int:
			rows.append(keys[int(e)])
	_info("K focus window %s, focus owner %s, anchor at %d" % [str(_app.get_viewport().gui_get_focus_owner()), str(w.gui_get_focus_owner()), rows.find(a0)])
	await _key(KEY_DOWN)
	_info("K after one Down: %d" % rows.find(String(w.get("_anchor"))))
	await _key(KEY_DOWN)
	var a2: String = w.get("_anchor")
	_check("K3 Down twice moves the selection two rows on", rows.find(a2) == rows.find(a0) + 2 and (w.get("_sel") as Dictionary).size() == 1, "%d -> %d" % [rows.find(a0), rows.find(a2)])
	await _key(KEY_UP, true)
	_check("K4 Shift+Up extends the selection", (w.get("_sel") as Dictionary).size() == 2)
	await _key(KEY_HOME)
	_check("K5 Home goes to the first row", String(w.get("_anchor")) == rows[0])


## The style survives a save and a reopen (engine round trip through `annotations/labels.json`).
func _leg_save() -> void:
	var dir := _env("LM36_SAVE", "")
	if dir == "" or dir.to_lower().contains("writing"):
		_info("no LM36_SAVE: save leg skipped")
		return
	_b.label_style_set("river", "color", "#336699")
	_b.label_style_set("settlement", "font", "Fira Sans")
	DirAccess.make_dir_recursive_absolute(dir)
	var path := dir + "/styled.ctl"
	_app._write_project(path)
	await _ctx.wait(1.0)
	var ok: bool = await _app.open_project_busy(path)
	await _wait_world()
	var st: Dictionary = _b.label_style_state()
	_check("V1 a styled world reopens with its style", ok and String(st["kinds"].get("river", {}).get("color", "")) == "#336699" \
		and String(st["kinds"].get("settlement", {}).get("font", "")) == "Fira Sans", str(st.get("kinds")))


# ------------------------------------------------------------------------------------------------- touch forms

func _leg_touch() -> void:
	var w = _lm()
	var tabs: Control = _node("LmTabs")
	_check("T1 Labels and Style tabs are shown", tabs != null and tabs.is_visible_in_tree())
	if tabs == null:
		return
	_check("T2 the window is not modal off the phone (the map stays live)", _mode == "phone" or not w.exclusive, "exclusive %s" % w.exclusive)
	## 44 dp in click pixels: the window's own content scale on the phone (`phone_present`), 1 on the tablet at density 1,
	## times the root's content scale (1.5 in the scale mode).
	var floor_px: float = 44.0 * (w.content_scale_factor if _mode == "phone" else 1.0) * _app.get_tree().root.content_scale_factor
	_info("touch floor %.1f px, root scale %.2f" % [floor_px, _app.get_tree().root.content_scale_factor])
	await _shot("touch_list")
	var small := _small_targets(_node("LmTabs"), floor_px)
	_check("T3 the tabs meet the 44 dp floor on both axes", small.is_empty(), str(small))
	await _click(_node("LmTabStyle"))
	_check("T4 the Style tab shows the style and hides the list", _node("LmStyleScroll").is_visible_in_tree() and not _node("LmList").is_visible_in_tree())
	await _choose(_node("LmScope"), "Landmark")
	await _shot("touch_style")
	var small2 := _small_targets(_node("LmPlaceGrid"), floor_px)
	_check("T5 the placement grid's buttons meet the 44 dp floor", small2.is_empty(), str(small2))
	var scr := Rect2(Vector2.ZERO, _app.get_tree().root.get_visible_rect().size * _app.get_tree().root.content_scale_factor)
	var over := []
	for c in _node("LmStyle").find_children("*", "Control", true, false):
		if (c as Control).is_visible_in_tree() and DriveCtx.rect_of(c).end.x > scr.end.x + 1.0:
			over.append(c.name)
	_check("T6 nothing in the Style tab runs past the screen's right edge", over.is_empty() and not _node("LmStyle").find_children("*", "Control", true, false).is_empty(), str(over.slice(0, 6)))
	await _click(_node("LmTabLabels"))
	_check("T7 the Labels tab shows the list again", _node("LmList").is_visible_in_tree())
	if _mode == "phone":
		var slot: Control = null
		for s in w.get("_pool"):
			if (s as Control).visible and int(s.get_meta("flat", -1)) >= 0 and w.get("_flat")[int(s.get_meta("flat"))] is int:
				slot = s
				break
		if slot != null:
			var r := DriveCtx.rect_of(slot)
			await DriveCtx.click(_ctx, Vector2(r.position.x + r.size.x * 0.5, r.get_center().y))
			await _frames(4)
		var acts: Control = _node("LmPhoneActs")
		_check("F1 a tapped row opens its action line", acts != null and acts.is_visible_in_tree())
		_check("F2 the rows carry no verbs of their own on the phone", slot != null and not (slot.get_node("Row/Acts") as Control).visible)
		var smalls := _small_targets(acts, floor_px)
		_check("F3 the action line's verbs meet the 44 dp floor", smalls.is_empty(), str(smalls))
		var past := []
		for c in acts.find_children("*", "BaseButton", true, false):
			if (c as Control).is_visible_in_tree() and DriveCtx.rect_of(c).end.x > scr.end.x + 1.0:
				past.append(c.name)
		_check("F4 every verb of the action line is on screen", past.is_empty(), str(past))
		## The window itself stays inside the screen with a row selected (the bulk bar shows then): its right-hand tab
		## is the widest-reaching control a widened window pushes off first.
		var tab_end: float = DriveCtx.rect_of(_node("LmTabStyle")).end.x
		if tab_end > scr.end.x + 1.0:
			for c in w.find_children("*", "Control", true, false):
				var cc := c as Control
				if cc.is_visible_in_tree() and cc.get_combined_minimum_size().x > scr.size.x / w.content_scale_factor and cc.get_children().all(func(k): return not (k is Control) or (k as Control).get_combined_minimum_size().x <= scr.size.x / w.content_scale_factor):
					_info("F5 wide: %s %s min %.0f" % [cc.get_class(), str(w.get_path_to(cc)), cc.get_combined_minimum_size().x])
		_check("F5 with a row selected the window still fits the screen (the Style tab is on it)", tab_end <= scr.end.x + 1.0,
			"Style tab ends at %.0f, screen %.0f" % [tab_end, scr.end.x])
		## P5 (2026-12-08): with a row selected, the list keeps at least 4 slots (rows and group headers) fully inside the
		## scroll's rect, counted from the drawn slots by `DriveCtx.rect_of`, not from the layout constants. Red (1) while
		## the wrapped bulk bar and a 220 dp filters strip stood above the list (`phone_phone_actions.png`).
		var bulk: Control = _node("LmBulk").get_parent()
		var vp := DriveCtx.rect_of(_node("LmScroll"))
		var fit := 0
		var tall := 0.0
		for sl in w.get("_pool"):
			var sc := sl as Control
			if sc.is_visible_in_tree() and int(sc.get_meta("flat", -1)) >= 0:
				var sr := DriveCtx.rect_of(sc)
				if vp.grow(1.0).encloses(sr):
					fit += 1
					tall = sr.size.y
		_check("P5 positive control: the bulk bar is hidden with one row selected (its verbs are the action line)", not bulk.visible)
		_check("P5 with a row selected the list shows at least 4 slots", fit >= 4, "%d slots of %.0f px in a %.0f px list" % [fit, tall, vp.size.y])
		await _shot("phone_actions")


## T8 (2026-12-08, every form): a real click on a row's select box adds that row to the selection (the box is the
## touch form's only multi-select), so after one tapped row and one ticked box exactly two are selected and the bulk bar
## shows. Red while a press on the box also reached the row's own handler, which selected the row alone and let the box
## then toggle it off (0 selected). Runs after P5, which needs the single-selection state, and leaves two rows selected.
func _leg_tick() -> void:
	var w = _lm()
	var rows: Array[Control] = []
	for sl in w.get("_pool"):
		var sc := sl as Control
		if sc.is_visible_in_tree() and int(sc.get_meta("flat", -1)) >= 0 and w.get("_flat")[int(sc.get_meta("flat"))] is int:
			rows.append(sc)
	rows.sort_custom(func(a: Control, b: Control) -> bool: return DriveCtx.rect_of(a).position.y < DriveCtx.rect_of(b).position.y)
	_check("T8 positive control: two row slots are on screen to tick", rows.size() >= 2, str(rows.size()))
	if rows.size() < 2:
		return
	var r := DriveCtx.rect_of(rows[0])
	await DriveCtx.click(_ctx, Vector2(r.position.x + r.size.x * 0.5, r.get_center().y))
	await _frames(4)
	_check("T8 setup: a tap on the first row selects it alone", w.get("_sel").size() == 1, str(w.get("_sel").size()))
	await _click(rows[1].get_node("Row/Select"))
	var bulk: Control = _node("LmBulk").get_parent()
	_check("T8 a real click on a second row's box selects it too (two selected, the bulk bar shows)",
		w.get("_sel").size() == 2 and bulk.is_visible_in_tree() and _node("LmBulkCount").text == "2 selected", "%d selected, bar %s" % [w.get("_sel").size(), str(bulk.is_visible_in_tree())])
	await _shot("two_selected")


## LM36_LEGS, a comma list (layout, touch, tick, range, style, case, place, line, lock, keys, save), runs only those legs: the
## mutant runner's way to spend one launch on the checks a mutant aims at. Empty runs them all.
func _leg_on(leg: String) -> bool:
	var want := _env("LM36_LEGS", "")
	return want == "" or leg in want.split(",")


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_b = _app.bridge
	_mode = _env("LM36_MODE", "desktop")
	_shots = _env("LM36_SHOTS", "")
	await _new_world()
	if not _b.has_world:
		_ctx.log("RESULT %s checks=%d fails=%d (no world)" % [_mode, _n, _fails + 1])
		return
	if _mode == "scale":
		DccSettings.set_ui_scale(1.5)
		DccSettings.set_text_size(1.5)
		_app.ui_scale_changed()
		_app.apply_text_size()
		await _ctx.wait(2.0)
	if not _check("O1 Records > Label manager opens it", await _open()):
		_ctx.log("RESULT %s checks=%d fails=%d" % [_mode, _n, _fails])
		return
	## Every form runs every leg: the desktop its three-column layout, the others their tabs and 44 dp floors first (the
	## scale mode is a desktop too narrow for three columns at UI scale 1.5, so it takes the tabs). The save leg is the
	## desktop's alone (one world file is enough to prove the member round-trips).
	if _mode == "desktop":
		if _leg_on("layout"): await _leg_layout()
	elif _leg_on("touch"):
		await _leg_touch()
	if _leg_on("tick"): await _leg_tick()
	if _leg_on("range"): await _leg_range()
	if _leg_on("style"): await _leg_style()
	if _leg_on("case"): await _leg_case()
	if _leg_on("place"): await _leg_place()
	if _leg_on("line"): await _leg_line()
	if _leg_on("lock"): await _leg_lock()
	if _leg_on("keys"): await _leg_sort_keys()
	if _mode == "desktop" and _leg_on("save"):
		await _leg_save()
	if _mode == "scale":
		DccSettings.set_ui_scale(1.0)
		DccSettings.set_text_size(1.0)
	_ctx.log("RESULT %s checks=%d fails=%d" % [_mode, _n, _fails])
