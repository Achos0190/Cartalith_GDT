extends "res://tools/river_names_drive.gd"
## The rest of Ruling IT item 2 and Ruling IU item 9 (2026-12-06): a named lake's name laid along its long axis and a
## named ridge's along its crest (`WorldGen.follow_label_lines`, `map_overlay.gd::_lay_follow_line`), behind
## `labels_follow_lines`, and the Label tool renaming and hiding such a name like a river's. Real input only, on the
## owner's route (the helpers of settlement_names_drive.gd / river_names_drive.gd, which this extends: New World with its
## defaults, CARTO, the Label tool), one phase per launch:
##   phase "edit"   (FL_PHASE unset): the landmark pass (CIVIL's own `landmark_run`) and the labelling pass; then at x1, x4
##                  and x16 of the fit, pinched about the largest lake laid along its line, a CENSUS line per zoom (lake and
##                  ridge names laid along their lines, worst glyph turn, glyphs on a drawn label or a pin) and a frame; a
##                  lake (else ridge) name laid along its line is clicked with the Label tool (F1 selected, no New label),
##                  renamed (F2, still laid along its line), Edit > Undo (F3), renamed again (F4), hidden (F5, not drawn),
##                  Edit > Undo (F6, drawn again along its line), File > Save project.
##   phase "reopen" (same --root): the rename is the row's (G1) and is laid along its line when the view is pinched back (G2).
## FAIL lines (the launcher exits 1): no lake name laid along its line at any zoom; no ridge name laid along its crest at any
## zoom; a laid name turns more than 25 degrees between neighbouring glyphs; a laid lake name taller than its lake's
## width; a laid glyph on another drawn label or on a pin (a ridge's own mark excepted); any F/G check.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/follow_labels_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env SN_SHOTS, FL_PHASE)

const LAKE_NAME := "Mirrowmere"
const FL_STATE := "user://fl_drive_state.json"

var _laid_lakes := 0
var _laid_ridges := 0


## Every generated name the live pass laid along its line, as drawn now: `{key, text, kind, boxes (screen px), mid}`.
func _line_names() -> Array:
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var out: Array = []
	for lb: Dictionary in _ov._labels:
		if not lb.has("live_line") or _ov._label_hidden(lb):
			continue
		var boxes: Array = []
		for b: Rect2 in lb["live_line"]["boxes"]:
			boxes.append(xf * b)
		var key := String(lb.get("key", ""))
		out.append({"key": key, "text": String(lb["text"]), "kind": String(_ov._follow_lines.get(key, {}).get("kind", "?")),
			"boxes": boxes, "mid": (boxes[boxes.size() / 2] as Rect2).get_center()})
	return out


func _drawn_line(key: String) -> Dictionary:
	await _frames(6)
	for d in _line_names():
		if d["key"] == key:
			return d
	return {}


## The census at this zoom (the live pass re-run for the drawn region first): counts, the real-data turn limit, the lake
## width rule and the no-overlap rules, plus the pass's cost (five forced re-runs, median and range, ms).
func _census_lines(z: int) -> void:
	var rect: Rect2 = _ov._displayed_rect()
	_ov._live_cull_key = []
	_ov._ensure_river_labels(rect)
	var cs := maxf(rect.size.x / 64.0, 1.0)
	var grid: Dictionary = _ov._label_obstacle_grid(rect, cs)
	var drawn: Array = []   ## [row, boxes] of every drawn generated non-settlement row
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", false)) or String(lb.get("class", "")) == "settlement" or _ov._label_hidden(lb):
			continue
		drawn.append([lb, lb["live_line"]["boxes"] if lb.has("live_line") else [_ov._label_local_box(lb, rect)]])
	var lakes := 0
	var ridges := 0
	var worst := 0.0
	var too_tall := 0
	var on_label := 0
	var on_pin := 0
	var cell_px := Vector2(rect.size.x / float(_ov._gw), rect.size.y / float(_ov._gh))
	for d in drawn:
		var lb: Dictionary = d[0]
		if not lb.has("live_line"):
			continue
		var fl: Dictionary = _ov._follow_lines[String(lb["key"])]
		var e: Dictionary = lb["live_line"]
		if String(fl["kind"]) == "lake":
			lakes += 1
			if float(e["lu"]) * float(e["font_px"]) > float(fl["width"]) * minf(cell_px.x, cell_px.y) + 1e-6:
				too_tall += 1
		else:
			ridges += 1
		var g: PackedFloat64Array = e["glyphs"]
		for k in range(3, g.size(), 3):
			worst = maxf(worst, absf(wrapf(g[k + 2] - g[k - 1], -PI, PI)))
		var own := Vector2(INF, INF)
		if String(fl["kind"]) == "ridge":
			own = _ov._cell_to_screen(Vector2(floorf(float(fl["ax"])), floorf(float(fl["ay"]))), rect)
		for b: Rect2 in d[1]:
			if _ov._box_hits_grid_except(b, grid, cs, own):
				on_pin += 1
			for o in drawn:
				if o[0] == lb:
					continue
				for ob: Rect2 in o[1]:
					if b.intersects(ob):
						on_label += 1
		_log("   %s '%s': %d glyphs at (%.0f, %.0f)" % [fl["kind"], lb["text"], g.size() / 3, g[0], g[1]])
	_laid_lakes += lakes
	_laid_ridges += ridges
	var ts: Array = []
	for _k in 5:
		_ov._live_cull_key = []
		var t0 := Time.get_ticks_usec()
		_ov._ensure_river_labels(rect)
		ts.append(float(Time.get_ticks_usec() - t0) / 1000.0)
	ts.sort()
	_log("CENSUS %s x%d lines=%d lakes_laid=%d ridges_laid=%d worst_turn=%.2f deg live pass median %.1f ms (%.1f..%.1f)" % [_form, z,
		_ov._follow_lines.size(), lakes, ridges, rad_to_deg(worst), ts[2], ts[0], ts[4]])
	_check("x%d: laid names turn at most 25 degrees between glyphs" % z, rad_to_deg(worst) <= 25.0 + 0.01, "%.2f" % rad_to_deg(worst))
	_check("x%d: no laid lake name is taller than its lake is wide" % z, too_tall == 0, "%d" % too_tall)
	_check("x%d: no laid glyph lands on another drawn label" % z, on_label == 0, "%d" % on_label)
	_check("x%d: no laid glyph lands on a pin or icon (a ridge's own mark excepted)" % z, on_pin == 0, "%d" % on_pin)


## The grid cell under the middle glyph of a lake (else ridge) name this zoom lays anywhere on the map (the region widened
## for one pass, then restored), the one farthest inside the map; `Vector2.INF` when none.
func _laid_cell(fit: float, target: float, pivot: Vector2, kind: String) -> Vector2:
	await _zoom_to(target, fit, pivot)
	var saved: Rect2 = _ov._visible_local
	_ov._visible_local = Rect2(-1e9, -1e9, 2e9, 2e9)
	_ov._live_cull_key = []
	_ov._ensure_live_label_cull()
	var rect: Rect2 = _ov._displayed_rect()
	var gs: Vector2i = _bridge.grid_size()
	var best := Vector2.INF
	var best_in := -1.0
	for lb: Dictionary in _ov._labels:
		if not lb.has("live_line") or String(_ov._follow_lines.get(String(lb.get("key", "")), {}).get("kind", "")) != kind:
			continue
		var g: PackedFloat64Array = lb["live_line"]["glyphs"]
		var mid := g.size() / 6 * 3
		var c := (Vector2(g[mid], g[mid + 1]) - rect.position) / rect.size * Vector2(gs)
		var inside := minf(minf(c.x, float(gs.x) - c.x), minf(c.y, float(gs.y) - c.y))
		if inside > best_in:
			best_in = inside
			best = c
	_ov._visible_local = saved
	_ov._live_cull_key = []
	_ov.queue_redraw()
	return best


func _pick_line(kind: String) -> Dictionary:
	var area := _map_area()
	var chrome := _chrome_rects()
	var best := {}
	for d in _line_names():
		if d["kind"] == kind and area.has_point(d["mid"]) and _free_at(d["mid"], chrome) \
				and (best.is_empty() or (d["mid"] as Vector2).distance_to(area.get_center()) < (best["mid"] as Vector2).distance_to(area.get_center())):
			best = d
	return best


## Two rules no world here reaches by itself, driven through the real pass (`_lay_follow_line`) with one input forced:
##   W1 a lake name taller than its lake is wide is not laid (the laid lake's `width` set to a hundredth of a cell; the
##      name must fall back to its point), and laid again once the width is restored;
##   O1 a ridge's own landmark mark does not block its name (a mark box at the landmark's cell, grown over the whole crest,
##      handed to the pass as the only obstacle; the name must still be laid). The ridge pins in these views never
##      stood under their own names, so without O1 the exemption was inert (a shell mutant survived, 2026-12-06).
func _rule_checks(fit: float, lake_cell: Vector2, ridge_cell: Vector2) -> void:
	await _zoom_to(16.0, fit, lake_cell)
	var rect: Rect2 = _ov._displayed_rect()
	_ov._live_cull_key = []
	_ov._ensure_live_label_cull()
	var lake := {}
	for lb: Dictionary in _ov._labels:
		if lb.has("live_line") and String(_ov._follow_lines[String(lb["key"])]["kind"]) == "lake":
			lake = lb
	_check("W0 setup: a lake name is laid in this view", not lake.is_empty())
	if not lake.is_empty():
		var fl: Dictionary = _ov._follow_lines[String(lake["key"])]
		var w := float(fl["width"])
		fl["width"] = 0.01
		_ov._live_cull_key = []
		_ov._ensure_live_label_cull()
		_check("W1 a lake name taller than its lake is wide is not laid", not lake.has("live_line"))
		fl["width"] = w
		_ov._live_cull_key = []
		_ov._ensure_live_label_cull()
		_check("W1b ... and is laid again at the lake's own width", lake.has("live_line"))
	if ridge_cell == Vector2.INF:
		_check("O0 setup: a ridge name is laid somewhere", false)
		return
	await _zoom_to(4.0, fit, ridge_cell)
	rect = _ov._displayed_rect()
	_ov._live_cull_key = []
	_ov._ensure_live_label_cull()
	var ridge := {}
	for lb: Dictionary in _ov._labels:
		if lb.has("live_line") and String(_ov._follow_lines[String(lb["key"])]["kind"]) == "ridge":
			ridge = lb
	_check("O0 setup: a ridge name is laid in this view", not ridge.is_empty())
	if ridge.is_empty():
		return
	var rfl: Dictionary = _ov._follow_lines[String(ridge["key"])]
	var own: Vector2 = _ov._cell_to_screen(Vector2(floorf(float(rfl["ax"])), floorf(float(rfl["ay"]))), rect)
	var box := Rect2(own, Vector2.ZERO)
	for p: Vector2 in rfl["points"]:
		box = box.expand(_ov._point_to_screen(p, rect))
	box = box.grow(40.0)
	var cs := maxf(rect.size.x / 64.0, 1.0)
	var grid := {}
	for gx in range(floori(box.position.x / cs), floori(box.end.x / cs) + 1):
		for gy in range(floori(box.position.y / cs), floori(box.end.y / cs) + 1):
			grid[Vector2i(gx, gy)] = [box]
	ridge.erase("live_line")
	var kept: Array[Rect2] = []
	_check("O1 a ridge's own mark, over its whole crest, does not block its name", _ov._lay_follow_line(ridge, kept, rect, grid, cs))
	_ov._live_cull_key = []
	_ov.queue_redraw()


func _follow_edit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	var lr: Dictionary = await _bridge.landmark_run()
	_log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await _ctx.wait(1.0)
	_carto._regenerate_labels()
	await _ctx.wait(1.0)
	var kinds := {}
	for k in _ov._follow_lines:
		var kd := String(_ov._follow_lines[k]["kind"])
		kinds[kd] = int(kinds.get(kd, 0)) + 1
	var by_class := {}
	for lb in _ov._labels:
		if bool(lb.get("generated", false)):
			by_class[String(lb.get("class", ""))] = int(by_class.get(String(lb.get("class", "")), 0)) + 1
	_log("LINES %s: %s for generated rows %s" % [_form, str(kinds), str(by_class)])
	_check("setup: some lake has a line", int(kinds.get("lake", 0)) > 0)
	_check("setup: some ridge has a crest line", int(kinds.get("ridge", 0)) > 0)
	await _reach_label_tool()
	var fit: float = _app.viewport.zoom()
	var gs: Vector2i = _bridge.grid_size()
	var pivot := await _laid_cell(fit, 16.0, Vector2(gs) * 0.5, "lake")
	if pivot == Vector2.INF:
		pivot = Vector2(gs) * 0.5
	for z in [1, 4, 16]:
		await _zoom_to(float(z), fit, pivot)
		_census_lines(z)
		await _shot("3%d_x%d_lake" % [z, z])
	var rp := await _laid_cell(fit, 4.0, pivot, "ridge")
	if rp != Vector2.INF:
		for z in [4, 16]:
			await _zoom_to(float(z), fit, rp)
			_census_lines(z)
			await _shot("4%d_x%d_ridge" % [z, z])
	await _rule_checks(fit, pivot, rp)
	_check("a lake name is laid along its long axis at some zoom", _laid_lakes > 0, "%d" % _laid_lakes)
	_check("a ridge name is laid along its crest at some zoom", _laid_ridges > 0, "%d" % _laid_ridges)
	# The Label tool over a laid lake name.
	var pick := {}
	var z := 0.0
	for target in [16.0, 4.0]:
		var cell := await _laid_cell(fit, target, pivot, "lake")
		if cell == Vector2.INF:
			continue
		await _zoom_to(target, fit, cell)
		pick = _pick_line("lake")
		if not pick.is_empty():
			z = target
			pivot = cell
			break
	_check("setup: a lake name laid along its line is drawn in the reachable map", not pick.is_empty())
	if pick.is_empty():
		return
	await _shot("50_x%d_lake_name" % int(z))
	var key := String(pick["key"])
	var orig := String(pick["text"])
	var n_labels0: int = _bridge.label_list().size()
	await _select(pick)
	_check("F1 a click on a laid lake name's glyph selects it", _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	_check("F1b ... and no New label was started", _bridge.label_list().size() == n_labels0 and _label_prompt() == "", _label_prompt())
	await _rename_to(key, LAKE_NAME)
	_check("F2 typing renames it", String(_bridge.auto_label_get(key).get("text", "")) == LAKE_NAME, String(_bridge.auto_label_get(key).get("text", "")))
	_check("F2b ... still laid along its line with the new name", String((await _drawn_line(key)).get("text", "")) == LAKE_NAME, str((await _drawn_line(key)).get("text", "-")))
	await _shot("51_renamed")
	await _undo("F3")
	await _frames(6)
	for lb: Dictionary in _ov._labels:
		if String(lb.get("key", "")) == key:
			var fl0: Dictionary = _ov._follow_lines.get(key, {})
			_log("   after undo: row text '%s' edited %s x %s y %s (line ax %s ay %s) size %s mode %s live_line %s culled %s hidden %s" % [lb["text"],
				str(lb.get("edited")), str(lb["x"]), str(lb["y"]), str(fl0.get("ax")), str(fl0.get("ay")), str(lb.get("size")),
				str(lb.get("size_mode")), str(lb.has("live_line")), str(lb.get("live_culled", false)), str(_ov._label_hidden(lb))])
	await _shot("51b_rename_undone")
	_check("F3 undo puts the generated name back, laid along its line", String((await _drawn_line(key)).get("text", "")) == orig, str((await _drawn_line(key)).get("text", "-")))
	var again := await _drawn_line(key)
	if not again.is_empty():
		await _select(again)
	await _rename_to(key, LAKE_NAME)
	_check("F4 renamed again", String((await _drawn_line(key)).get("text", "")) == LAKE_NAME)
	var hb := await _hide_button()
	_check("F5a the form's Hide button is on screen", hb != null)
	if hb != null:
		await _tap(DriveCtx.rect_of(hb).get_center())
		await _ctx.wait(0.5)
		if _form == "phone":
			await _sheet_to("peek")
		_check("F5 Hide hides it", bool(_bridge.auto_label_get(key).get("hidden", false)))
		_check("F5b ... and it is not drawn", (await _drawn_line(key)).is_empty())
		await _shot("52_hidden")
		await _undo("F6")
		_check("F6 undo shows it again, laid along its line, renamed", String((await _drawn_line(key)).get("text", "")) == LAKE_NAME, str((await _drawn_line(key)).get("text", "-")))
	await _shot("53_hide_undone")
	var path := await _save_project()
	var f := FileAccess.open(FL_STATE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"key": key, "path": path, "cx": pivot.x, "cy": pivot.y, "z": z}))
	f.close()


func _follow_reopen_leg() -> void:
	var f := FileAccess.open(FL_STATE, FileAccess.READ)
	_check("setup: the edit phase left its state", f != null)
	if f == null:
		return
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	await _reopen(st)
	var key := String(st["key"])
	_check("G1 the renamed lake's row has the new name", String(_bridge.auto_label_get(key).get("text", "")) == LAKE_NAME, str(_bridge.auto_label_get(key)))
	var fit: float = _app.viewport.zoom()
	await _zoom_to(float(st["z"]), fit, Vector2(float(st["cx"]), float(st["cy"])))
	var d := await _drawn_line(key)
	_check("G2 ... and it is laid along its line with it", String(d.get("text", "")) == LAKE_NAME, str(_line_names().map(func(x): return x["text"])))
	await _shot("60_reopened_x%d" % int(st["z"]))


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
	var phase := OS.get_environment("FL_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	match phase:
		"reopen": await _follow_reopen_leg()
		_: await _follow_edit_leg()
	_log("follow labels drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
