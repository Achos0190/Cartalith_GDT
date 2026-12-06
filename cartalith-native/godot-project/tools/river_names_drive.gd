extends "res://tools/settlement_names_drive.gd"
## Ruling IT item 2, the rest of Ruling IU item 9 (2026-12-06): a river's name, laid along its river by the line labels, is
## selected with the Label tool, renamed and hidden like any generated label, each undone with Edit > Undo, and the rename
## survives a save and a reopen. Rivers are named in the culture of the faction holding most of their course.
## Real input only, on the owner's route (settlement_names_drive.gd's helpers, which this extends: New World with its
## defaults, CARTO, the Label tool), one phase per launch:
##   phase "edit"   (RN_PHASE unset): CULTURE line (how many river names the switch changes); the view pinched to x16 (else
##                  x4) of the fit about a river name the line labels place; a click on one of its glyphs selects it (V1)
##                  without making a hand-placed label; its form is on screen (V2); typing renames the drawn name (V3);
##                  Edit > Undo puts the generated name back, drawn (V4); a second rename (V5); Hide hides it, not drawn (V6);
##                  Edit > Undo shows it again, drawn (V7); a drag on it moves nothing (V8: laid along its river, not at a
##                  point); File > Save project (the base's N7).
##   phase "reopen" (same --root): the world opens again; the rename is the river's row (R1), shown (R2), and drawn when the
##                  view is pinched back to where it was (R3).
## Every check is an ok/FAIL line against a literal; the launcher exits 1 on a FAIL. Frames: `$SN_SHOTS/<form>_<step>.png`.
## Mutants: `cartalith-native/tools/river_names_mutants.py`.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/river_names_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env SN_SHOTS, RN_PHASE)

const RIVER_NAME := "Quillwater"
const RN_STATE := "user://rn_drive_state.json"


## Every river name the line labels draw now: `{key, text, boxes (screen px), mid (screen px)}`.
func _river_names() -> Array:
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var out: Array = []
	for e: Dictionary in _ov._river_glyphs:
		var boxes: Array = []
		for b: Rect2 in e.get("boxes", []):
			boxes.append(xf * b)
		if boxes.is_empty():
			continue
		out.append({"key": String((e["row"] as Dictionary).get("key", "")), "text": String(e.get("text", "")), "boxes": boxes,
			"mid": (boxes[boxes.size() / 2] as Rect2).get_center()})
	return out


## Pans (REAL two-finger `InputEventPanGesture`s) until the drawn name `key` stands in the middle of the reachable map, so
## a frame shows it: a renamed name is laid on the straightest stretch that fits ITS length, which can be elsewhere on the
## river. Logs where it stood. Does nothing when it is not drawn.
func _show(key: String) -> void:
	for _p in 8:
		var d := await _drawn_river(key)
		if d.is_empty():
			_log("   %s is not drawn anywhere this view lays" % key)
			return
		var area := _map_area()
		var mid: Vector2 = d["mid"]
		if area.grow(-area.size.x * 0.25).has_point(mid):
			_log("   '%s' drawn at %s, in view" % [d["text"], str(mid)])
			return
		var pg := InputEventPanGesture.new()
		pg.position = area.get_center()
		pg.delta = (mid - area.get_center()) * 0.8
		Input.parse_input_event(pg)
		await _ctx.wait(0.6)


func _drawn_river(key: String) -> Dictionary:
	await _frames(6)
	for d in _river_names():
		if d["key"] == key:
			return d
	return {}


## Pinches (REAL `InputEventMagnifyGesture`s, as line_labels_drive.gd does) back to the fit view, then to `target` x the
## fit about grid point `pivot`; on the phone a two-finger pan first brings the pivot into the reachable map.
func _zoom_to(target: float, fit: float, pivot: Vector2) -> void:
	for goal in [1.0, target]:
		var guard := 0
		while absf(_app.viewport.zoom() / (goal * fit) - 1.0) > 0.02 and guard < 12:
			var ev := InputEventMagnifyGesture.new()
			var vr: Rect2 = _map_area()
			ev.position = _ov.get_screen_transform() * _ov._point_to_screen(pivot, _ov._displayed_rect())
			if not vr.has_point(ev.position):
				ev.position = vr.get_center()
			ev.factor = clampf(goal * fit / _app.viewport.zoom(), 0.25, 4.0)
			var before: float = _app.viewport.zoom()
			Input.parse_input_event(ev)
			var t0 := Time.get_ticks_msec()
			while is_equal_approx(_app.viewport.zoom(), before) and Time.get_ticks_msec() - t0 < 2000:
				await _ctx.wait(0.1)
			guard += 1
		await _ctx.wait(1.0)
		if true:   # after each step: the pinch moves the pivot, the pan brings it back
			for _p in 8:
				var vr2: Rect2 = _map_area()
				var sp: Vector2 = _ov.get_screen_transform() * _ov._point_to_screen(pivot, _ov._displayed_rect())
				if vr2.grow(-vr2.size.x * 0.25).has_point(sp):
					break
				var pg := InputEventPanGesture.new()
				pg.position = vr2.get_center()
				pg.delta = (sp - vr2.get_center()) * 0.8
				Input.parse_input_event(pg)
				await _ctx.wait(0.4)
	await _frames(10)


## The grid cell under the middle glyph of a river name this zoom places anywhere on the map (the pass lays only names near
## the drawn region, so the region is widened for one pass and restored), largest river first; `Vector2.INF` when none.
func _placed_name_cell(fit: float, target: float, pivot: Vector2) -> Vector2:
	await _zoom_to(target, fit, pivot)
	var saved: Rect2 = _ov._visible_local
	_ov._visible_local = Rect2(-1e9, -1e9, 2e9, 2e9)
	_ov._river_key = []
	_ov._ensure_river_labels(_ov._displayed_rect())
	var placed: Array = _ov._river_glyphs.duplicate()
	_ov._visible_local = saved
	_ov._river_key = []
	_ov.queue_redraw()
	if placed.is_empty():
		return Vector2.INF
	## The name standing farthest inside the map (a name at a wrapped world's seam is half drawn off the map's edge, where
	## the phone's view at x16 shows the off-map margin; seen 2026-12-06).
	var rect: Rect2 = _ov._displayed_rect()
	var gs: Vector2i = _bridge.grid_size()
	var best := Vector2.INF
	var best_in := -1.0
	for e: Dictionary in placed:
		var g: PackedFloat64Array = e["glyphs"]
		var mid := g.size() / 6 * 3
		var c := (Vector2(g[mid], g[mid + 1]) - rect.position) / rect.size * Vector2(gs)
		var inside := minf(minf(c.x, float(gs.x) - c.x), minf(c.y, float(gs.y) - c.y))
		if inside > best_in:
			best_in = inside
			best = c
	return best


## A drawn river name whose middle glyph is in the reachable map and clear of the controls over it, or {}.
func _pick_river() -> Dictionary:
	var area := _map_area()
	var chrome := _chrome_rects()
	var best := {}
	for d in _river_names():   ## the one nearest the middle of the reachable map
		if d["key"] != "" and area.has_point(d["mid"]) and _free_at(d["mid"], chrome) 				and (best.is_empty() or (d["mid"] as Vector2).distance_to(area.get_center()) < (best["mid"] as Vector2).distance_to(area.get_center())):
			best = d
	return best


func _rename_to(key: String, s: String) -> void:
	var le := _on_screen("AutoLabelText") as LineEdit
	if le == null and _app.find_child("AutoLabelText", true, false) != null:
		await _sheet_to("half")
		await _reveal(_app.find_child("AutoLabelText", true, false))
		le = _on_screen("AutoLabelText") as LineEdit
	_check("the form's text field is on screen", le != null)
	if le == null:
		return
	await _tap(DriveCtx.rect_of(le).get_center())
	if _vp.gui_get_focus_owner() == le:
		await _key(KEY_A, true)
		await _type(s)
		await _key(KEY_ENTER)
	await _ctx.wait(0.6)
	if _form == "phone":
		await _sheet_to("peek")


func _undo(what: String) -> void:
	await _ctx.wait(1.2)   # the field stream's idle merge closes the step first
	var ok: bool = await DriveCtx.menu_open(_ctx, "Edit", "Undo")
	_check("%s: Edit > Undo is offered" % what, ok)
	await _ctx.wait(0.8)
	if _form == "phone":
		await _sheet_to("peek")


func _hide_button() -> Button:
	if _form == "phone":
		await _sheet_to("half")
	var hb := _on_screen("AutoLabelHide") as Button
	if hb == null and _app.find_child("AutoLabelHide", true, false) != null:
		await _reveal(_app.find_child("AutoLabelHide", true, false))
		hb = _on_screen("AutoLabelHide") as Button
	return hb


func _select(d: Dictionary) -> void:
	await _tap(d["mid"])
	await _ctx.wait(0.7)


func _river_edit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	# Ruling IT item 2's culture choice, in the app: how many named rivers the switch renames (owned rivers take their
	# culture's style; a river no faction holds keeps the world's).
	var on_names: Array = _bridge.rivers(2).map(func(r): return String(r.get("name", "")))
	_bridge.param_set("labels_follow_lines", false)
	var off_names: Array = _bridge.rivers(2).map(func(r): return String(r.get("name", "")))
	_bridge.param_set("labels_follow_lines", true)
	var differ := 0
	for i in mini(on_names.size(), off_names.size()):
		if on_names[i] != off_names[i]:
			differ += 1
	_log("CULTURE %s: %d of %d river names differ with the switch on (first: %s)" % [_form, differ, on_names.size(),
		str(range(mini(6, on_names.size())).map(func(i): return "%s/%s" % [on_names[i], off_names[i]]))])
	_check("C1 the switch names some rivers in their culture's style", differ > 0, "%d" % differ)
	_check("C2 ... and the same number of rivers either way", on_names.size() == off_names.size())
	await _reach_label_tool()
	if _form == "phone":
		await _ctx.wait(0.6)
	var fit: float = _app.viewport.zoom()
	var gs: Vector2i = _bridge.grid_size()
	var pivot := Vector2(gs) * 0.5
	var pick := {}
	var z := 0.0
	for target in [16.0, 4.0]:
		var cell := await _placed_name_cell(fit, target, pivot)
		if cell == Vector2.INF:
			_log("   x%d: no river name placed anywhere" % int(target))
			continue
		await _zoom_to(target, fit, cell)
		pick = _pick_river()
		_log("   x%d about %s: %d river names drawn, picked %s" % [int(target), str(cell), _river_names().size(), str(pick.get("text", "-"))])
		if not pick.is_empty():
			z = target
			pivot = cell
			break
	_check("setup: a river name is drawn in the reachable map", not pick.is_empty())
	if pick.is_empty():
		return
	await _shot("10_x%d_river_name" % int(z))
	var key := String(pick["key"])
	var orig := String(pick["text"])
	var n_labels0: int = _bridge.label_list().size()
	# V1 select
	await _select(pick)
	_check("V1 a click on a river name's glyph selects it", _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	_check("V1b ... it is a river's name, and no New label was started", _ov.is_river_label_key(key)
		and _bridge.label_list().size() == n_labels0 and _label_prompt() == "", _label_prompt())
	await _shot("11_selected")
	# V2, V3 rename
	await _rename_to(key, RIVER_NAME)
	_check("V3 typing renames it", String(_bridge.auto_label_get(key).get("text", "")) == RIVER_NAME, String(_bridge.auto_label_get(key).get("text", "")))
	_check("V3b ... and the river is drawn with the new name", String((await _drawn_river(key)).get("text", "")) == RIVER_NAME, str((await _drawn_river(key)).get("text", "-")))
	await _show(key)
	await _shot("12_renamed")
	# V4 undo the rename
	await _undo("V4")
	_check("V4 undo puts the generated name back", String(_bridge.auto_label_get(key).get("text", "")) == orig, String(_bridge.auto_label_get(key).get("text", "")))
	_check("V4b ... drawn", String((await _drawn_river(key)).get("text", "")) == orig, str((await _drawn_river(key)).get("text", "-")))
	await _show(key)
	await _shot("13_rename_undone")
	# V5 rename again (kept for the save)
	var again := await _drawn_river(key)
	if not again.is_empty():
		await _select(again)
	await _rename_to(key, RIVER_NAME)
	_check("V5 renamed again", String((await _drawn_river(key)).get("text", "")) == RIVER_NAME)
	# V6 hide
	var hb := await _hide_button()
	_check("V6a the form's Hide button is on screen", hb != null)
	if hb != null:
		await _tap(DriveCtx.rect_of(hb).get_center())
		await _ctx.wait(0.5)
		if _form == "phone":
			await _sheet_to("peek")
		_check("V6 Hide hides it", bool(_bridge.auto_label_get(key).get("hidden", false)))
		_check("V6b ... and the river's name is not drawn", (await _drawn_river(key)).is_empty())
		await _shot("14_hidden")
		await _undo("V7")
		_check("V7 undo shows it again", not bool(_bridge.auto_label_get(key).get("hidden", true)))
		_check("V7b ... drawn, still renamed", String((await _drawn_river(key)).get("text", "")) == RIVER_NAME, str((await _drawn_river(key)).get("text", "-")))
		await _show(key)
	await _shot("15_hide_undone")
	# V8 a drag on it moves nothing
	var d := await _drawn_river(key)
	if not d.is_empty():
		var x0 := float(_bridge.auto_label_get(key).get("x", 0.0))
		var m: Vector2 = d["mid"]
		await _drag(m, m + Vector2(60.0, 30.0), 8)
		await _ctx.wait(0.5)
		_check("V8 a drag on a river's name does not move its label", absf(float(_bridge.auto_label_get(key).get("x", 0.0)) - x0) < 1e-6)
	var path := await _save_project()
	var f := FileAccess.open(RN_STATE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"key": key, "path": path, "orig": orig, "cx": pivot.x, "cy": pivot.y, "z": z}))
	f.close()


func _river_reopen_leg() -> void:
	var f := FileAccess.open(RN_STATE, FileAccess.READ)
	_check("setup: the edit phase left its state", f != null)
	if f == null:
		return
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	await _reopen(st)
	var key := String(st["key"])
	var row := {}
	for r in _bridge.river_name_rows():
		if String(r.get("key", "")) == key:
			row = r
	_check("R1 the renamed river's row is there with the new name", String(row.get("text", "")) == RIVER_NAME, str(row))
	_check("R2 ... and shown", not row.is_empty() and not bool(row.get("hidden", true)))
	var fit: float = _app.viewport.zoom()
	await _zoom_to(float(st["z"]), fit, Vector2(float(st["cx"]), float(st["cy"])))
	await _show(key)
	var d := await _drawn_river(key)
	_check("R3 ... and drawn with it", String(d.get("text", "")) == RIVER_NAME, str(_river_names().map(func(x): return x["text"])))
	await _shot("20_reopened_x%d" % int(st["z"]))


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("SN_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	var phase := OS.get_environment("RN_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	match phase:
		"reopen": await _river_reopen_leg()
		_: await _river_edit_leg()
	_log("river names drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
