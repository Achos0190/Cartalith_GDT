extends RefCounted
## Ruling IT item 2 (2026-12-05): line-following river names and candidate places for point labels, in the REAL shell.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/line_labels_drive.gd
##       --dll DLL --out DIR` with `LL_SHOTS=<dir>` (frames), `LL_TAG=<name>`, `LL_SEED` (default 4242), `LL_GRID`
## (default "1024x640"), `LL_KM` (default 1200).
## Steps: past the welcome card / worlds list with real clicks; a world made by the engine call Create makes; the
## labelling pass; then at x1, x4 and x16 of the fit view (REAL `InputEventMagnifyGesture`s about the largest named
## river's middle) a census per arm and a frame per arm:
##   ON   `labels_follow_lines` as a new world has it (on);
##   OFF  the switch written off and the view refreshed, as a save without the key loads.
## Each census logs `CENSUS <tag> <arm> x<z> gen=<n> hidden=<n> point=<n> point_hidden=<n> shifted=<n> rivers=<n>` and
## `DIGEST <tag> <arm> x<z> <hash>` (every row's text, class, hidden flag and drawn box to 0.01 px, plus the river names
## placed). Against an older shell (no `set_line_labels`) only the arm BASE runs: its digests must equal OFF's, which is
## the "no change with the switch off" proof (compared by the caller across the two runs).
## FAIL lines (the launcher exits 1): ON places no river name at any zoom; ON moves no point label at any zoom (the
## candidates never ran); a drawn generated label overlaps another drawn generated label or, for a point label, a pin or
## icon; a placed river name turns more than 25 degrees between neighbouring glyphs or lands on a drawn label; OFF shows
## any shifted row or any river name.

var _app: Node
var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _shot(ctx, label: String) -> void:
	var dir := OS.get_environment("LL_SHOTS")
	var img: Image = await ctx.frame(4096)
	if img != null and dir != "":
		DirAccess.make_dir_recursive_absolute(dir)
		img.save_png("%s/%s.png" % [dir, label])


func _census(ctx, tag: String, arm: String, z: int) -> void:
	var ov = _app.viewport.overlay
	var rect: Rect2 = ov._displayed_rect()
	## What the next draw does first: the live pass, then (switch on) the river names for the drawn region.
	if ov.has_method("_ensure_river_labels"):
		ov._ensure_river_labels(rect)
	else:
		ov._ensure_live_label_cull()
	var has_ll: bool = ov.has_method("set_line_labels")
	var shift_key := "live_shift"
	var gen := 0
	var hidden := 0
	var point := 0
	var point_hidden := 0
	var shifted := 0
	var parts: Array = []
	var drawn_gen: Array = []   ## [box, is_point]
	for lb in ov._labels:
		var text := String(lb.get("text", ""))
		if text == "":
			continue
		var h: bool = ov._label_hidden(lb)
		var box: Rect2 = ov._label_local_box(lb, rect)
		parts.append("%s|%s|%s|%.2f,%.2f,%.2f,%.2f" % [text, String(lb.get("class", "")), str(h), box.position.x, box.position.y, box.size.x, box.size.y])
		if not bool(lb.get("generated", false)) or String(lb.get("class", "")) == "settlement" or ov._label_below_lod(lb):
			continue
		gen += 1
		var is_point := String(lb.get("class", "")) == "landmark"
		if is_point:
			point += 1
		if h:
			hidden += 1
			if is_point:
				point_hidden += 1
			continue
		## A lake or ridge name laid along its line (the rest of Ruling IT item 2) is drawn as glyphs, not in its box:
		## `follow_labels_drive.gd` checks those.
		if lb.has("live_line"):
			continue
		if lb.has(shift_key):
			shifted += 1
		drawn_gen.append([box, is_point])
	var rivers: Array = ov.get("_river_glyphs") if has_ll else []
	for e in rivers:
		parts.append("river|%s|%d" % [String(e["row"]["name"]), (e["glyphs"] as PackedFloat64Array).size() / 3])
	var digest := "|".join(parts).sha256_text().substr(0, 16)
	## The live pass's cost at this zoom: five forced re-runs (`_live_cull_key` cleared), median and range, in ms.
	var ts: Array = []
	for _k in 5:
		ov._live_cull_key = []
		var t0 := Time.get_ticks_usec()
		if ov.has_method("_ensure_river_labels"):
			ov._ensure_river_labels(rect)
		else:
			ov._ensure_live_label_cull()
		ts.append(float(Time.get_ticks_usec() - t0) / 1000.0)
	ts.sort()
	ctx.log("TIMING %s %s x%d live pass median %.1f ms (%.1f..%.1f)" % [tag, arm, z, ts[2], ts[0], ts[4]])
	ctx.log("CENSUS %s %s x%d zoom=%.3f gen=%d hidden=%d point=%d point_hidden=%d shifted=%d rivers=%d" % [tag, arm, z, _app.viewport.zoom(), gen, hidden, point, point_hidden, shifted, rivers.size()])
	ctx.log("DIGEST %s %s x%d %s" % [tag, arm, z, digest])
	if arm == "OFF":
		_check(ctx, "OFF x%d: no row moved and no river named" % z, shifted == 0 and rivers.is_empty(), "shifted %d rivers %d" % [shifted, rivers.size()])
		## What the candidates trade against: OFF's drawn point labels that cover a pin or an icon (ON draws none).
		var cs0 := maxf(rect.size.x / 64.0, 1.0)
		var grid0: Dictionary = ov._label_obstacle_grid(rect, cs0)
		var covering := 0
		for d in drawn_gen:
			if bool(d[1]) and ov._box_hits_grid(d[0], grid0, cs0):
				covering += 1
		ctx.log("OFF x%d: %d drawn point labels cover a pin or icon" % [z, covering])
	if arm != "ON":
		return
	_on_shifted += shifted
	_on_rivers += rivers.size()
	## Drawn generated labels never overlap one another, and a drawn point label never covers a pin or an icon.
	var cs := maxf(rect.size.x / 64.0, 1.0)
	var grid: Dictionary = ov._label_obstacle_grid(rect, cs)
	var overlaps := 0
	var on_marks := 0
	for i in drawn_gen.size():
		var bi: Rect2 = drawn_gen[i][0]
		if bool(drawn_gen[i][1]) and ov._box_hits_grid(bi, grid, cs):
			on_marks += 1
		for j in range(i + 1, drawn_gen.size()):
			if bi.intersects(drawn_gen[j][0]):
				overlaps += 1
	_check(ctx, "ON x%d: drawn generated labels overlap none of each other" % z, overlaps == 0, "%d pairs" % overlaps)
	_check(ctx, "ON x%d: no drawn point label covers a pin or icon" % z, on_marks == 0, "%d" % on_marks)
	## River names: real-data turn limit, and no glyph on a drawn label.
	var worst_turn := 0.0
	var on_labels := 0
	var on_pins := 0
	for e in rivers:
		var g: PackedFloat64Array = e["glyphs"]
		var half: float = float(e["lu"]) * float(e["font_px"]) * 0.65
		for k in range(0, g.size(), 3):
			if k >= 3:
				worst_turn = maxf(worst_turn, absf(wrapf(g[k + 2] - g[k - 1], -PI, PI)))
			var gb := Rect2(g[k] - half, g[k + 1] - half, 2.0 * half, 2.0 * half)
			for d in drawn_gen:
				if gb.intersects(d[0]):
					on_labels += 1
			if ov._box_hits_grid(gb, grid, cs):
				on_pins += 1
		ctx.log("   river %s: %d glyphs, first at (%.1f, %.1f)" % [String(e["row"]["name"]), g.size() / 3, g[0], g[1]])
	_check(ctx, "ON x%d: river names turn at most 25 degrees between glyphs" % z, rad_to_deg(worst_turn) <= 25.0 + 0.01, "worst %.2f deg" % rad_to_deg(worst_turn))
	_check(ctx, "ON x%d: no river glyph lands on a drawn label" % z, on_labels == 0, "%d" % on_labels)
	_check(ctx, "ON x%d: no river glyph lands on a pin or icon" % z, on_pins == 0, "%d" % on_pins)


var _on_shifted := 0
var _on_rivers := 0


## The switch written through the engine, then pushed to the overlay exactly as `viewport_host.gd::refresh` pushes it (a
## whole refresh would also reset the camera to the fit view, so the arms would not share a zoom).
func _set_arm(ctx, on: bool) -> void:
	_app.bridge.param_set("labels_follow_lines", on)
	var z: float = _app.viewport.zoom()
	var ll_on: bool = _app.bridge.line_labels_on()
	_app.viewport.overlay.set_line_labels(ll_on, _app.bridge.river_label_lines() if ll_on else [])
	await ctx.wait(1.5)
	ctx.log("   arm %s: switch reads %s, zoom %.3f -> %.3f" % ["ON" if on else "OFF", str(_app.bridge.param_get("labels_follow_lines")), z, _app.viewport.zoom()])


func run(ctx) -> void:
	_app = ctx.get_scene_root()
	var seed_v := int(OS.get_environment("LL_SEED")) if OS.get_environment("LL_SEED") != "" else 4242
	var grid := (OS.get_environment("LL_GRID") if OS.get_environment("LL_GRID") != "" else "1024x640").split("x")
	var km := float(OS.get_environment("LL_KM")) if OS.get_environment("LL_KM") != "" else 1200.0
	var tag := OS.get_environment("LL_TAG") if OS.get_environment("LL_TAG") != "" else "form"
	var size: Vector2 = _app.get_viewport().get_visible_rect().size
	if size.x < 700.0:
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
	else:
		await _click_entry(ctx, await _wait_for(ctx, "Continue without a world"))
	await ctx.wait(1.0)
	_app.bridge.generate({"seed": seed_v, "width_km": km, "grid_w": int(grid[0]), "grid_h": int(grid[1]),
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await ctx.wait(2.0)
	## The labelling pass waits on the markers' table (`_regenerate_labels_when_ready`) and names the placed landmarks
	## (`landmark_store.last`): wait for both, so the landmark class (the point labels) is in the list.
	var t_end := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < t_end and not _app.bridge.market_table_ready():
		await ctx.wait(0.5)
	## The landmark pass is the user's own run (CIVIL's landmark panel calls the same `landmark_run`): the point labels
	## the candidates are for are the landmarks' names.
	var lr: Dictionary = await _app.bridge.landmark_run()
	ctx.log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await ctx.wait(1.0)
	ctx.log("markers ready %s, landmarks %d" % [str(_app.bridge.market_table_ready()), _app.bridge.landmarks().size()])
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			w._regenerate_labels()
	await ctx.wait(1.0)
	var ov = _app.viewport.overlay
	var has_ll: bool = ov.has_method("set_line_labels")
	var by_class := {}
	for lb in ov._labels:
		var kc := "%s/%s" % [String(lb.get("class", "?")), "gen" if bool(lb.get("generated", false)) else "hand"]
		by_class[kc] = int(by_class.get(kc, 0)) + 1
	ctx.log("LABELS by class %s" % str(by_class))
	var rows: Array = _app.bridge.river_label_lines() if _app.bridge.has_method("river_label_lines") else []
	ctx.log("form canvas %s seed %d grid %s km %.0f labels %d named major rivers %d" % [str(size), seed_v, str(grid), km, ov._labels.size(), rows.size()])
	var pivot_cell := Vector2(float(int(grid[0])) * 0.5, float(int(grid[1])) * 0.5)
	## The pivot comes from `rivers()` (`get_rivers`), which the older shell has too, so BASE and OFF frame one view.
	var all_rivers: Array = _app.bridge.rivers(2)
	if not all_rivers.is_empty():
		var big: Dictionary = all_rivers[0]
		for r in all_rivers:
			if float(r.get("discharge", 0.0)) > float(big.get("discharge", 0.0)):
				big = r
		var pts: PackedVector2Array = big["render_points"]   ## the largest river's middle
		pivot_cell = pts[pts.size() / 2]
		ctx.log("pivot on the largest river (%s) at %s" % [String(big.get("name", "?")), str(pivot_cell)])
	var fit: float = _app.viewport.zoom()
	for target in [1, 4, 16]:
		await _zoom_to(ctx, target, fit, pivot_cell)
		if not has_ll:
			_census(ctx, tag, "BASE", target)
			await _shot(ctx, "%s_BASE_x%d" % [tag, target])
			continue
		_census(ctx, tag, "ON", target)
		await _shot(ctx, "%s_ON_x%d" % [tag, target])
		await _set_arm(ctx, false)
		_census(ctx, tag, "OFF", target)
		await _shot(ctx, "%s_OFF_x%d" % [tag, target])
		await _set_arm(ctx, true)
	## Frames where a river name stands in view: from the fit view, zoom about the first glyph of the largest river
	## name the pass placed at that zoom (the layout does not depend on where the view is), then ON and OFF there.
	if has_ll:
		for target in [4, 16]:
			await _zoom_to(ctx, target, fit, pivot_cell)
			## Every name this zoom places anywhere (the pass lays only those near the drawn region, so widen it for one
			## pass), then back to the real region.
			var saved: Rect2 = ov._visible_local
			ov._visible_local = Rect2(-1e9, -1e9, 2e9, 2e9)
			ov._ensure_river_labels(ov._displayed_rect())
			var placed: Array = ov._river_glyphs.duplicate()
			ov._visible_local = saved
			ov._river_key = []
			if placed.is_empty():
				ctx.log("VIEW x%d: no river name placed at this zoom" % target)
				continue
			var g: PackedFloat64Array = placed[0]["glyphs"]
			var mid := g.size() / 6 * 3
			var rect: Rect2 = ov._displayed_rect()
			var cell := (Vector2(g[mid], g[mid + 1]) - rect.position) / rect.size * Vector2(float(int(grid[0])), float(int(grid[1])))
			ctx.log("VIEW x%d on %s at cell %s" % [target, String(placed[0]["row"]["name"]), str(cell)])
			await _zoom_to(ctx, target, fit, cell)
			_census(ctx, tag + "_view", "ON", target)
			await _shot(ctx, "%s_view_ON_x%d" % [tag, target])
			await _set_arm(ctx, false)
			await _shot(ctx, "%s_view_OFF_x%d" % [tag, target])
			await _set_arm(ctx, true)
	if has_ll:
		_check(ctx, "ON named at least one river at some zoom", _on_rivers > 0, "%d" % _on_rivers)
		_check(ctx, "ON moved at least one point label to a candidate place", _on_shifted > 0, "%d" % _on_shifted)
	ctx.log("line labels drive %s: %d failing check(s)" % [tag, _fails])


## Back to the fit view, then to `target` x the fit about grid point `pivot`, by REAL `InputEventMagnifyGesture`s (the
## pinch the viewport reads; one delivery per event since the `ViewportHost._input` guard).
func _zoom_to(ctx, target: int, fit: float, pivot: Vector2) -> void:
	var ov = _app.viewport.overlay
	for goal in [1.0, float(target)]:
		var guard := 0
		while absf(_app.viewport.zoom() / (goal * fit) - 1.0) > 0.02 and guard < 12:
			var ev := InputEventMagnifyGesture.new()
			## Root-canvas coordinates (`get_screen_transform`): the phone's map sits in a scaled sub-window, where the
			## overlay's global transform is not where an event lands (`DriveCtx.rect_of`'s own note).
			var vr: Rect2 = DriveCtx.rect_of(_app.viewport)
			ev.position = ov.get_screen_transform() * ov._point_to_screen(pivot, ov._displayed_rect())
			if not vr.has_point(ev.position):
				ev.position = vr.get_center()
			ev.factor = clampf(goal * fit / _app.viewport.zoom(), 0.25, 4.0)
			var before: float = _app.viewport.zoom()
			Input.parse_input_event(ev)
			var t0 := Time.get_ticks_msec()
			while is_equal_approx(_app.viewport.zoom(), before) and Time.get_ticks_msec() - t0 < 2000:
				await ctx.wait(0.1)
			if is_equal_approx(_app.viewport.zoom(), before):
				ev.position = DriveCtx.rect_of(_app.viewport).get_center()
				Input.parse_input_event(ev)
				t0 = Time.get_ticks_msec()
				while is_equal_approx(_app.viewport.zoom(), before) and Time.get_ticks_msec() - t0 < 3000:
					await ctx.wait(0.1)
			guard += 1
		await ctx.wait(1.0)
		## At the fit view the phone shows part of the map: a REAL two-finger pan (`InputEventPanGesture`, the gesture
		## `ViewportHost._input` pans by) brings the pivot to the middle before zooming in about it.
		if goal == 1.0:
			for _p in 8:
				var vr2: Rect2 = DriveCtx.rect_of(_app.viewport)
				var sp: Vector2 = ov.get_screen_transform() * ov._point_to_screen(pivot, ov._displayed_rect())
				if vr2.grow_individual(-vr2.size.x * 0.3, -vr2.size.y * 0.3, -vr2.size.x * 0.3, -vr2.size.y * 0.3).has_point(sp):
					break
				var pg := InputEventPanGesture.new()
				pg.position = vr2.get_center()
				pg.delta = (sp - vr2.get_center()) * 0.8
				Input.parse_input_event(pg)
				await ctx.wait(0.4)
