extends RefCounted
## Ruling JW (owner, 2026-12-08): river names readable on mobile and drawn whenever their river is on screen from a set
## zoom. Drives the REAL shell (`fennara_drive.py --shell desktop|tablet|phone_393`), protects `map_overlay.gd`'s
## `RIVER_LABEL_VIEW_ZOOM` view rule and the form unit on a river name's size.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell FORM res://tools/river_names_jw_drive.gd
##       --dll DLL --out DIR --root ROOT --timeout 900` with `JW_SHOTS=<dir>` (frames), `JW_TAG=<name>`, `JW_SEED`
## (default 51203, the owner's seed), `JW_GRID` (default "2048x1311", the New World default, 800 km).
## Steps: past the welcome card / worlds list with real clicks; the world made by the engine call Create makes; the
## labelling pass; a pinch (REAL `InputEventMagnifyGesture`) to camera zoom 2, 4 and 6 (the readout's 200, 400, 600 %)
## about the largest river's middle; at each, once the overlay's layer builds have landed, a census of what is DRAWN
## (`_river_glyphs` as the layer build left them: this drive never re-lays them) and a frame.
## Census lines: `RIVERS <tag> x<z> eligible=<n> named_on_screen=<n> placed=<n> off_screen=<n>` and
## `SIZE <tag> x<z> em_screen=<px> cap_screen=<px> settle_em_screen=<px> unit=<pin unit> scale=<canvas to screen>`.
## A river is ELIGIBLE when its drawn run (the zoom's fade share) has a piece in the view at least twice its name's drawn
## length AND some place the pass tries (`_why`) lies in the view clear of every kept label, mark and other river's name as
## finally drawn: the census asks whether the pass found the names the map has room for.
## FAIL lines (exit 1): over the views at x4 and x6, fewer than 2 of 3 eligible rivers named with every glyph on screen,
## or none eligible (the probe could not answer); any placed name with a glyph off screen at x4 or x6; at x2 the view rule
## on (it must start at `RIVER_LABEL_VIEW_ZOOM`); on a phone, a river name smaller on screen than 15 x the form unit.
## Mutants (must turn a line red): `RIVER_LABEL_VIEW_ZOOM` check removed (`_river_view_clip` always empty: the old whole-run
## rule, names off screen or missing); the form unit dropped from the size.

var _app: Node
var _fails := 0
## Summed over the views at x4 and x6 (`_census`).
var _eligible := 0
var _named := 0
var _off := 0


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
	var dir := OS.get_environment("JW_SHOTS")
	var img: Image = await ctx.frame(4096)
	if img != null and dir != "":
		DirAccess.make_dir_recursive_absolute(dir)
		img.save_png("%s/%s.png" % [dir, label])


## Waits until the overlay has no layer build pending (the drawn state), then a few frames more.
func _settle(ctx) -> void:
	var ov = _app.viewport.overlay
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 20000:
		var busy := 0
		if ov.has_method("pending_builds"):
			busy += int(ov.pending_builds())
		if _app.viewport.has_method("lod_pending"):
			busy += int(_app.viewport.lod_pending())
		if busy == 0:
			break
		await ctx.wait(0.1)
	await ctx.wait(1.0)


## On-screen px per local px of the overlay, without the camera: the window's own scale (the tablet's content scale, the
## phone's sub-window), i.e. what one local px is on the glass at camera zoom 1.
func _screen_scale() -> float:
	var ov: Control = _app.viewport.overlay
	var cam: float = maxf(float(_app.viewport.zoom()), 0.0001)
	var root: Window = ov.get_tree().root
	return ov.get_screen_transform().get_scale().x / cam * (root.content_scale_factor if root.content_scale_mode == Window.CONTENT_SCALE_MODE_DISABLED else 1.0)


## Height of a capital "H" over the em of `font`, measured once on the font's own glyph at 200 px (padding negligible).
func _cap_ratio(font: Font) -> float:
	var ts := TextServerManager.get_primary_interface()
	var rid: RID = font.get_rids()[0]
	var gi: int = ts.font_get_glyph_index(rid, 200, 72, 0)
	ts.font_render_glyph(rid, Vector2i(200, 0), gi)
	var sz: Vector2 = ts.font_get_glyph_size(rid, Vector2i(200, 0), gi)
	return sz.y / 200.0


func _census(ctx, tag: String, z: int) -> void:
	var ov = _app.viewport.overlay
	var rect: Rect2 = ov._displayed_rect()
	var view: Rect2 = ov._visible_local_rect()
	## What the next built frame draws: the river pass for the top layer's guard at the live zoom, finished (as
	## `label_draw_state` asks it). The list a chunk left may be a partial plan (Ruling JW spreads it over the chunks).
	var saved: Rect2 = ov._visible_local
	ov._visible_local = ov._locate_guard()
	ov._ensure_river_labels(rect)
	ov._visible_local = saved
	var plan: Dictionary = ov.get("_river_plan") if ov.get("_river_plan") != null else {}
	var placed: Array = ov._river_glyphs
	var share := float(_app.bridge.river_label_visible_share(rect.size.x / float(ov._gw) * float(_app.viewport.zoom())))
	var unit: float = ov._pin_unit()
	## Eligible rivers: the run's longest piece in the view (shrunk 5 % a side) at least two name lengths, with room (`_why`).
	var inner := view.grow_individual(-view.size.x * 0.05, -view.size.y * 0.05, -view.size.x * 0.05, -view.size.y * 0.05)
	var eligible := {}
	## Each placed river name's own boxes, by key: a river's oracle (`_why`) sees every box but its own.
	var own_boxes := {}
	for e: Dictionary in placed:
		var d := {}
		for b: Rect2 in e["boxes"]:
			d[b] = true
		own_boxes[String(e["row"].get("key", e["text"]))] = d
	for row: Dictionary in ov._river_label_rows:
		var ed: Dictionary = ov._river_names.get(String(row.get("key", "")), {})
		if bool(ed.get("hidden", false)):
			continue
		var text := String(ed.get("text", row.get("name", "")))
		if text == "":
			continue
		var lb := {"size": float(ed.get("size", row.get("size", 15.0))) * unit, "size_mode": "fixed",
			"tracking_em": float(ed.get("tracking_em", row.get("tracking_em", 0.0)))}
		var font: Font = ov._label_font_for(row)
		var fpx: int = ov._label_font_px(lb, rect)
		var need: float = ov._label_unit(lb) * ov._glyph_advances(font, text, fpx, fpx * float(lb["tracking_em"]))[text.length()]
		var best := 0.0
		## Pieces strictly inside `inner` (point by point; no edge points), so the length is the on-screen run.
		var pts: PackedVector2Array = ov._river_screen_points(row["points"], rect)
		var ranks: PackedFloat32Array = row.get("ranks", PackedFloat32Array())
		var run := 0.0
		for i in pts.size():
			var ok: bool = inner.has_point(pts[i]) and (ranks.is_empty() or (i < ranks.size() and ranks[i] <= share))
			if ok and i > 0 and inner.has_point(pts[i - 1]) and absf(pts[i].x - pts[i - 1].x) < rect.size.x * 0.5:
				run += pts[i].distance_to(pts[i - 1])
				best = maxf(best, run)
			elif not ok:
				run = 0.0
		if best >= 2.0 * need:
			## Ruling IT item 2 stands: a river's name gives way to every kept label, mark and other river's name. So a river
			## counts only when some place the pass tries lies in the view and clear of all of them as finally drawn: the
			## census asks whether the pass found the name the map has room for, not whether there was room.
			var mine: Dictionary = own_boxes.get(String(row.get("key", text)), {})
			var others: Array[Rect2] = []
			for b: Rect2 in plan.get("taken", []):
				if not mine.has(b):
					others.append(b)
			var why: Array = _why(ov, row, text, lb, font, share, rect, plan, others)
			ctx.log("   in view %s (key %s): run %.1f px local, name %.1f px local%s%s" % [text, String(row.get("key", "")), best, need, why[0], "" if why[1] else ", no free place"])
			if bool(why[1]) or not ov.has_method("_generalise_run"):
				eligible[String(row.get("key", text))] = true
	var named := 0
	var off := 0
	var em := 0.0
	var font_any: Font = null
	for e: Dictionary in placed:
		var g: PackedFloat64Array = e["glyphs"]
		var all_in := true
		for k in range(0, g.size(), 3):
			if not view.has_point(Vector2(g[k], g[k + 1])):
				all_in = false
		ctx.log("   placed %s key %s on screen %s" % [String(e["text"]), String(e["row"].get("key", "")), str(all_in)])
		if not all_in:
			off += 1
		elif eligible.has(String(e["row"].get("key", e["text"]))):
			named += 1
		em = maxf(em, float(e["font_px"]) * float(e["lu"]))
		font_any = ov._label_font_for(e.get("style", e["row"]))
	var sc := _screen_scale()
	var cam: float = float(_app.viewport.zoom())
	var em_screen := em * cam * sc
	var cap := em_screen * (_cap_ratio(font_any) if font_any != null else 0.0)
	## A settlement name as the pins drew it (`label_px`, rasterised at screen size: `_draw_settlement_name`).
	var settle_em := 0.0
	var sl: Dictionary = ov._layers.get("settlements", {})
	if not sl.is_empty() and sl.get("plan") != null and sl["plan"][int(sl["front"])] != null:
		for en: Dictionary in sl["plan"][int(sl["front"])]["entries"]:
			if en.has("label_px"):
				settle_em = maxf(settle_em, float(en["label_px"]) * sc)
	ctx.log("RIVERS %s x%d zoom=%.3f eligible=%d named_on_screen=%d placed=%d off_screen=%d clip=%s" % [tag, z, cam,
		eligible.size(), named, placed.size(), off, str(plan.get("clip", "n/a"))])
	ctx.log("SIZE %s x%d em_screen=%.1f cap_screen=%.1f settle_em_screen=%.1f unit=%.3f scale=%.3f" % [tag, z, em_screen, cap,
		settle_em, unit, sc])
	if z >= 4:
		_eligible += eligible.size()
		_named += named
		_off += off
	else:
		_check(ctx, "x%d: below RIVER_LABEL_VIEW_ZOOM the whole-run rule stands (no view clip)" % z,
			not plan.is_empty() and not (plan["clip"] as Rect2).has_area(), str(plan.get("clip", "no plan")))
	if DccTheme.is_phone() and em > 0.0:
		## The form law: 15 nominal px times the phone's unit, on screen (Ruling JW item 1).
		_check(ctx, "x%d: phone river name em >= 15 x unit on screen" % z, em_screen >= 15.0 * unit * sc - 0.5,
			"%.1f vs %.1f" % [em_screen, 15.0 * unit * sc])


## Diagnostic only: over every stretch and generalisation level the pass tries, how many places the layout offered, how
## many lay in the clip, and how many glyphs hit a kept box or a mark.
func _why(ov, row: Dictionary, text: String, lb: Dictionary, font: Font, share: float, rect: Rect2, plan: Dictionary,
		others: Array[Rect2]) -> Array:
	if plan.is_empty() or not ov.has_method("_generalise_run"):
		return ["", false]
	var fpx: int = ov._label_font_px(lb, rect)
	var lu: float = ov._label_unit(lb)
	var wd: PackedFloat32Array = ov._glyph_advances(font, text, fpx, fpx * float(lb["tracking_em"]))
	var adv := PackedFloat64Array()
	for i in text.length():
		adv.append(lu * (wd[i + 1] - wd[i]))
	var clip: Rect2 = plan["clip"]
	var n_pl := 0
	var n_in := 0
	var n_tk := 0
	var n_ob := 0
	var half := lu * fpx * 0.65
	var feasible := false
	for st in ov._river_stretches(row, share, rect, clip):
		for gen in ov.RIVER_LABEL_GENERALISE_EM:
			var line: PackedVector2Array = st[0] if gen <= 0.0 else ov._generalise_run(st[0], 0.25 * lu * fpx, int(gen * 4.0))
			for g: PackedFloat64Array in ov._line_places(line, adv, lu * fpx * 0.75, true):
				n_pl += 1
				var inn := true
				var tk := false
				var ob := false
				for k in range(0, g.size(), 3):
					var b := Rect2(g[k] - half, g[k + 1] - half, 2 * half, 2 * half)
					inn = inn and clip.has_point(Vector2(g[k], g[k + 1]))
					tk = tk or ov._box_hits_any(b, others)
					ob = ob or (not ov._live_obstacles.is_empty() and ov._box_hits_grid(b, ov._live_obstacles[0], ov._live_obstacles[1]))
				n_in += int(inn)
				n_tk += int(tk)
				n_ob += int(ob)
				feasible = feasible or (inn and not tk and not ob)
	return [" (places %d, in view %d, on a kept box %d, on a mark %d)" % [n_pl, n_in, n_tk, n_ob], feasible]


func run(ctx) -> void:
	_app = ctx.get_scene_root()
	var seed_v := int(OS.get_environment("JW_SEED")) if OS.get_environment("JW_SEED") != "" else 51203
	var grid := (OS.get_environment("JW_GRID") if OS.get_environment("JW_GRID") != "" else "2048x1311").split("x")
	var tag := OS.get_environment("JW_TAG") if OS.get_environment("JW_TAG") != "" else "form"
	var size: Vector2 = _app.get_viewport().get_visible_rect().size
	if size.x < 700.0:
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
	else:
		await _click_entry(ctx, await _wait_for(ctx, "Continue without a world"))
	await ctx.wait(1.0)
	_app.bridge.generate({"seed": seed_v, "width_km": 800.0, "grid_w": int(grid[0]), "grid_h": int(grid[1]),
		"archetype": "", "villages": true}, true)
	while _app.bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await ctx.wait(2.0)
	var t_end := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < t_end and not _app.bridge.market_table_ready():
		await ctx.wait(0.5)
	_app.viewport.refresh()
	await ctx.wait(1.0)
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			w._regenerate_labels()
	await ctx.wait(1.0)
	var ov = _app.viewport.overlay
	ctx.log("form %s canvas %s phone %s unit %.3f seed %d grid %s switch %s rows %d" % [tag, str(size), str(DccTheme.is_phone()),
		float(ov._pin_unit()), seed_v, str(grid), str(_app.bridge.line_labels_on()), ov._river_label_rows.size()])
	## Views: the middles of the three largest named rivers (`_river_label_rows` is sorted by discharge), so the census
	## spans more than one neighbourhood (one view was a town cluster where the one river gave way to the towns' names).
	var pivots: Array = []
	for row: Dictionary in ov._river_label_rows:
		var pts: PackedVector2Array = row["points"]
		var mid := pts[pts.size() / 2]
		var far := true
		for q: Vector2 in pivots:
			far = far and q.distance_to(mid) > float(int(grid[0])) * 0.12
		if far:
			pivots.append(mid)
		if pivots.size() == 3:
			break
	ctx.log("pivots %s" % str(pivots))
	for pi in pivots.size():
		for target in ([2, 4, 6] if pi == 0 else [4, 6]):
			await _zoom_to(ctx, float(target), pivots[pi])
			await _settle(ctx)
			_census(ctx, "%s_v%d" % [tag, pi], target)
			await _shot(ctx, "%s_v%d_x%d" % [tag, pi, target])
	ctx.log("TOTAL %s x4+x6 eligible=%d named_on_screen=%d off_screen=%d" % [tag, _eligible, _named, _off])
	_check(ctx, "x4/x6: the probe found eligible rivers in view", _eligible > 0, "%d" % _eligible)
	_check(ctx, "x4/x6: at least 2 of 3 eligible rivers named with every glyph on screen", _eligible > 0 and _named * 3 >= _eligible * 2,
		"%d of %d" % [_named, _eligible])
	_check(ctx, "x4/x6: no placed river name has a glyph off screen", _off == 0, "%d" % _off)
	ctx.log("river names jw drive %s: %d failing check(s)" % [tag, _fails])


## To camera zoom `goal` (the readout's percent / 100) about grid point `pivot` by REAL pinch gestures, after a pan that
## brings the pivot near the middle (`line_labels_drive.gd::_zoom_to`'s method, absolute here).
func _zoom_to(ctx, goal: float, pivot: Vector2) -> void:
	var ov = _app.viewport.overlay
	## Out to the fit view first (pinches until the zoom stops moving), so the pan below can reach any pivot.
	for _o in 6:
		var before0: float = _app.viewport.zoom()
		var out := InputEventMagnifyGesture.new()
		out.position = DriveCtx.rect_of(_app.viewport).get_center()
		out.factor = 0.25
		Input.parse_input_event(out)
		await ctx.wait(0.4)
		if is_equal_approx(_app.viewport.zoom(), before0):
			break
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
	var guard := 0
	while absf(_app.viewport.zoom() / goal - 1.0) > 0.02 and guard < 12:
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
			await ctx.wait(0.1)
		guard += 1
	ctx.log("zoom %.3f (goal %.1f)" % [_app.viewport.zoom(), goal])
