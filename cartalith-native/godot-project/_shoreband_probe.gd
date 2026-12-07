extends Node
## The City Viewer's shallow band along a bay or lake town's SMOOTHED shore (2026-12-07, the City Viewer row
## "a bay town's smoothed shore has no shallow band of its own", in `archive/OUTSTANDING_DONE_LOG.md`; `urban_shore.gd::mask_band_lines`, drawn by
## `urban_layout_look.gd::_draw_shore_band`). WINDOWED: it reads pixels, which are a no-op headless (MISTAKES.md).
##
##   Godot_v4.7.2-stable_win64_console.exe --path . --resolution 1600x900 _shoreband_probe.tscn -- [--seed N]
##       [--grid WxH] [--ids a,b] [--shots <dir>] [--tag <name>] [--dump <dir>]
##
## Run from a project copy with its own `config/name`, under a scratch `APPDATA`. The real shell (`app.tscn`) is the
## scene root's child, so the input below goes through the window as a user's does. On the app's world it picks the
## first towns (or `--ids`) whose water is the mask alone (mask runs, no `water_poly`), opens each in the City Viewer,
## picks "Map look" with the look dropdown (a real click, then real Up and Enter keys), and checks:
##   B1 at least one such town has a band line at all (positive control for everything below);
##   B2 every band vertex lies inside the smoothed water (`SHORE.cached(...)["pieces"]`): the band is on the water side
##      (mutant: the inset's sign flipped puts it on land);
##   B3 no band vertex stands within the band's inset plus half a cell of the town box's edge, where the mask stops at the
##      box and not at a shore, and (positive control) some town's water does reach that edge;
##   B4 pixels, at the opening frame and after nine real wheel steps (about x4.4): at least 60 % of points sampled on the
##      band read the band's colour (`SEA_SHORE`) and not deep water (`SEA`), each within 0.09 per channel (mutant: the
##      band not drawn reads `SEA`); and, the palette control, a point of the same water far from every shore reads `SEA`.
## `--shots` saves the viewer canvas at each zoom to `<dir>/<tag>_<id>_x1.png` and `_x4.png`. Without
## `mask_band_lines` in `urban_shore.gd` (the tree before this change) it only takes the frames and fails.
## `--dump <dir>` writes each town's drawn water (`site_kind`, `river_w`, `river`, the mask runs, the smooth pieces and the
## band lines at the opening zoom) to `<dir>/<tag>_<id>.json`, so a frame can be read against the data it draws.
## Result line `RESULT: PASS|FAIL`; exit 0 held, 1 a check failed, 2 could not run (bad argument or the 900 s timeout).

const SHORE := preload("res://shell/urban_shore.gd")
const DRAW := preload("res://shell/urban_layout_draw.gd")
const LOOK := preload("res://shell/urban_layout_look.gd")

## Per-channel tolerance for "this pixel is that colour". Labelled judgement: the band is drawn antialiased over a flat
## fill, and 0.09 sits well inside the 0.14 to 0.26 per-channel gap between `SEA` and `SEA_SHORE`.
const TOL := 0.09

var _fails := 0
var _checks := 0
## How many far-water palette controls were on screen and read (at least one is required).
var _far_read := 0

func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print(("  PASS  %s" if cond else "  FAIL  %s") % what)
	if not cond:
		_fails += 1

func _near(a: Color, b: Color) -> bool:
	return absf(a.r - b.r) <= TOL and absf(a.g - b.g) <= TOL and absf(a.b - b.b) <= TOL

func _in_pieces(p: Vector2, pieces: Array) -> bool:
	for pc in pieces:
		if Geometry2D.is_point_in_polygon(p, pc):
			return true
	return false

func _dist_lines(p: Vector2, lines: Array) -> float:
	var best := INF
	for l in lines:
		var ln: PackedVector2Array = l
		for k in ln.size() - 1:
			best = minf(best, p.distance_to(Geometry2D.get_closest_point_to_segment(p, ln[k], ln[k + 1])))
	return best

func _key(code: Key) -> void:
	for pressed in [true, false]:
		var e := InputEventKey.new()
		e.keycode = code
		e.physical_keycode = code
		e.pressed = pressed
		Input.parse_input_event(e)
		await get_tree().process_frame

func _mouse(pos: Vector2, button: MouseButton) -> void:
	var m := InputEventMouseMotion.new()
	m.position = pos
	m.global_position = pos
	Input.parse_input_event(m)
	await get_tree().process_frame
	for pressed in [true, false]:
		var e := InputEventMouseButton.new()
		e.position = pos
		e.global_position = pos
		e.button_index = button
		e.pressed = pressed
		Input.parse_input_event(e)
		await get_tree().process_frame

func _frames(n: int) -> void:
	for _f in n:
		await get_tree().process_frame

## The viewer canvas's top-left in root-window pixels.
func _canvas_origin(cv) -> Vector2:
	return cv._canvas.get_global_transform_with_canvas().origin + Vector2(cv.position)

## B4 at the current view: the share of band samples that read `SEA_SHORE`, and whether the far-water control reads `SEA`.
## Answers the root-window position of the on-screen band sample nearest the canvas centre (the wheel's focus), or the
## canvas centre when no sample is on screen.
func _pixels(cv, lay: Dictionary, lines: Array, far: PackedVector2Array, shots: String, name: String) -> Vector2:
	await RenderingServer.frame_post_draw
	var img: Image = get_viewport().get_texture().get_image()
	var vt: Dictionary = cv._view_transform()
	var org := _canvas_origin(cv)
	var csize: Vector2 = cv._canvas.size
	var to_px := func(p: Vector2) -> Vector2i:
		return Vector2i((org + (vt["origin"] as Vector2) + p * float(vt["scale"])).round())
	var inside := func(q: Vector2i) -> bool:
		var r := Rect2i(Vector2i(org) + Vector2i(2, 2), Vector2i(csize) - Vector2i(4, 4))
		return r.has_point(q) and Rect2i(Vector2i.ZERO, img.get_size()).has_point(q)
	var n := 0
	var hit := 0
	var centre := Vector2(org) + csize * 0.5
	var focus := centre
	for l in lines:
		var ln: PackedVector2Array = l
		for k in ln.size():
			var q: Vector2i = to_px.call(ln[k])
			if not inside.call(q):
				continue
			n += 1
			if Vector2(q).distance_to(centre) < focus.distance_to(centre) or focus == centre:
				focus = Vector2(q)
			var c := img.get_pixelv(q)
			if _near(c, LOOK.SEA_SHORE) and not _near(c, LOOK.SEA):
				hit += 1
	_ok(n >= 10, "%s: at least 10 band samples on screen (%d)" % [name, n])
	_ok(n > 0 and float(hit) >= 0.6 * float(n), "%s: band samples reading SEA_SHORE %d of %d (bar 60 %%)" % [name, hit, n])
	var read := false
	for fp in far:
		var fq: Vector2i = to_px.call(fp)
		if not inside.call(fq):
			continue
		var fc := img.get_pixelv(fq)
		## Piers, boats and pins stand on the water too, so skip a point under one: a control must read the fill.
		if not _near(fc, LOOK.SEA) and not _near(fc, LOOK.SEA_SHORE):
			continue
		_far_read += 1
		read = true
		_ok(_near(fc, LOOK.SEA), "%s: far-water control at %s reads SEA (%s)" % [name, str(fq), str(fc)])
		break
	if not read:
		print("  note  %s: no far-water control on screen at this zoom" % name)
	if shots != "":
		var r := Rect2i(Vector2i(org), Vector2i(csize)).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
		img.get_region(r).save_png(shots.path_join(name + ".png"))
	return focus

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func() -> void:
		print("RESULT: FAIL (timeout)")
		get_tree().quit(2))
	var seed_n := 483920
	var gw := 384
	var gh := 288
	var shots := ""
	var tag := "band"
	var dump := ""
	var ids: Array[int] = []
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--seed": seed_n = int(args[i + 1])
			"--grid":
				var wh := String(args[i + 1]).split("x")
				gw = int(wh[0])
				gh = int(wh[1])
			"--shots": shots = args[i + 1]
			"--tag": tag = args[i + 1]
			"--dump": dump = args[i + 1]
			"--ids":
				for t in String(args[i + 1]).split(",", false):
					ids.append(int(t))
			_:
				push_error("unknown argument " + args[i])
				get_tree().quit(2)
				return
		i += 2
	if DisplayServer.get_name() == "headless":
		push_error("windowed only: pixels are a no-op headless")
		get_tree().quit(2)
		return
	if shots != "":
		DirAccess.make_dir_recursive_absolute(shots)
	var has_band := false
	for m in (SHORE as Script).get_script_method_list():
		if String(m["name"]) == "mask_band_lines":
			has_band = true
	print("mask_band_lines present: %s" % has_band)
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.5).timeout
	var bridge = app.bridge
	bridge.generate({"seed": seed_n, "width_km": 800.0, "grid_w": gw, "grid_h": gh, "archetype": "", "villages": true})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	for n in ["open_project_dialog", "welcome_dialog"]:
		if n in app and app.get(n) is Window:
			(app.get(n) as Window).hide()
	var places: Array = bridge.settlements()
	var chosen: Array[int] = ids.duplicate()
	if chosen.is_empty():
		for k in places.size():
			var l: Dictionary = bridge.urban_layouts(PackedInt32Array([k]))[0]
			if Array(l.get("water_mask_runs", [])).size() > 20 and PackedVector2Array(l.get("water_poly", PackedVector2Array())).size() < 3:
				chosen.append(k)
				if chosen.size() >= 3:
					break
	print("towns: %s" % str(chosen))
	if chosen.is_empty():
		print("RESULT: FAIL (no mask-only water town in this world)")
		get_tree().quit(2)
		return
	var any_lines := false
	var any_box_water := false
	app.open_city_viewer(chosen[0])
	await _frames(10)
	var cv = app.city_viewer_window
	for id in chosen:
		app.open_city_viewer(id)
		await _frames(12)
		cv.size = Vector2i(1560, 860)
		cv.position = Vector2i(20, 20)
		await _frames(8)
		## The look, by a real click on the dropdown and real keys (row 0 is "Map look").
		var picker: OptionButton = cv._look_picker
		var pr := picker.get_global_rect()
		await _mouse(Vector2(cv.position) + pr.get_center(), MOUSE_BUTTON_LEFT)
		await _frames(4)
		## The popup focuses the current row and wraps, so step with real Up keys until row 0 has the focus.
		var pop := picker.get_popup()
		_ok(pop.visible, "#%d: the click opened the look dropdown" % id)
		for _k in 3:
			if pop.get_focused_item() == 0:
				break
			await _key(KEY_UP)
		await _key(KEY_ENTER)
		await _frames(6)
		_ok(DccSettings.city_look() == "map", "#%d: the dropdown left the map look chosen (%s)" % [id, DccSettings.city_look()])
		cv._reset_view()
		await _frames(6)
		var lay: Dictionary = cv._layout
		var lines: Array = []
		var pieces: Array = SHORE.cached(lay, DRAW.mask_release(lay)).get("pieces", []) if has_band else []
		var vt: Dictionary = cv._view_transform()
		var band_px := clampf(LOOK.SHORE_BAND_M * float(vt["scale"]), LOOK.SHORE_BAND_MIN_PX, LOOK.SHORE_BAND_MAX_PX)
		var inset := band_px * 0.5 / float(vt["scale"])
		if has_band:
			lines = SHORE.mask_band_lines(lay, DRAW.mask_release(lay), inset)
		var cell := float((SHORE.cached(lay, DRAW.mask_release(lay))["rings"] as Dictionary).get("cell", 22.0)) if has_band else 22.0
		var wm := float(lay.get("wm", 0.0))
		var hm := float(lay.get("hm", 0.0))
		var nv := 0
		var on_land := 0
		var at_edge := 0
		for l in lines:
			for p in (l as PackedVector2Array):
				nv += 1
				if not _in_pieces(p, pieces):
					on_land += 1
				var e := minf(minf(p.x, p.y), minf(wm - p.x, hm - p.y))
				if e < inset + 0.5 * cell:
					at_edge += 1
		for pc in pieces:
			for p in (pc as PackedVector2Array):
				if minf(minf(p.x, p.y), minf(wm - p.x, hm - p.y)) < 0.5 * cell:
					any_box_water = true
		any_lines = any_lines or nv > 0
		print("#%d: %d band lines, %d vertices, inset %.1f m, cell %.1f m, box %.0f x %.0f" % [id, lines.size(), nv, inset, cell, wm, hm])
		if dump != "":
			DirAccess.make_dir_recursive_absolute(dump)
			var pts := func(a: PackedVector2Array) -> Array:
				var o: Array = []
				for v in a:
					o.append([v.x, v.y])
				return o
			var js := {"site_kind": lay.get("site_kind", ""), "river_w": lay.get("river_w", 0.0), "wm": wm, "hm": hm,
				"river": pts.call(lay.get("river", PackedVector2Array())), "runs": [], "pieces": [], "lines": []}
			for r in lay.get("water_mask_runs", []):
				js["runs"].append(pts.call(r))
			for pc in pieces:
				js["pieces"].append(pts.call(pc))
			for l in lines:
				js["lines"].append(pts.call(l))
			var fd := FileAccess.open(dump.path_join("%s_%d.json" % [tag, id]), FileAccess.WRITE)
			fd.store_string(JSON.stringify(js))
			fd.close()
		_ok(on_land == 0, "#%d B2: band vertices outside the smoothed water %d of %d" % [id, on_land, nv])
		_ok(at_edge == 0, "#%d B3: band vertices at the box edge %d of %d" % [id, at_edge, nv])
		## The far-water controls: water points (a 12 m lattice inside the pieces) at least three insets and 20 m from
		## every band line, so the band cannot reach them.
		var far := PackedVector2Array()
		for pc in pieces:
			var bb := Rect2((pc as PackedVector2Array)[0], Vector2.ZERO)
			for p in (pc as PackedVector2Array):
				bb = bb.expand(p)
			var y := bb.position.y
			while y < bb.end.y:
				var x := bb.position.x
				while x < bb.end.x:
					var q := Vector2(x, y)
					if q.x > cell and q.y > cell and q.x < wm - cell and q.y < hm - cell and Geometry2D.is_point_in_polygon(q, pc):
						if lines.is_empty() or _dist_lines(q, lines) >= maxf(3.0 * inset, 20.0):
							far.append(q)
					x += 12.0
				y += 12.0
		var focus: Vector2 = await _pixels(cv, lay, lines, far, shots, "%s_%d_x1" % [tag, id])
		## Nine real wheel steps at the on-screen band sample nearest the canvas centre (about x4.4): the band must read at that zoom too.
		for _w in 9:
			await _mouse(focus, MOUSE_BUTTON_WHEEL_UP)
		await _frames(6)
		_ok(cv._zoom > 4.0, "#%d: nine real wheel steps zoomed the viewer past x4 (%.2f)" % [id, cv._zoom])
		vt = cv._view_transform()
		band_px = clampf(LOOK.SHORE_BAND_M * float(vt["scale"]), LOOK.SHORE_BAND_MIN_PX, LOOK.SHORE_BAND_MAX_PX)
		if has_band:
			lines = SHORE.mask_band_lines(lay, DRAW.mask_release(lay), band_px * 0.5 / float(vt["scale"]))
		await _pixels(cv, lay, lines, far, shots, "%s_%d_x4" % [tag, id])
		cv.hide()
		await _frames(4)
	_ok(has_band, "urban_shore.gd has mask_band_lines")
	_ok(any_lines, "B1: at least one mask-only water town has a band line")
	_ok(_far_read >= 1, "palette control: a far-water point was on screen and read (%d)" % _far_read)
	_ok(any_box_water, "B3 control: some town's smoothed water reaches its box edge")
	print("RESULT: %s (%d failed) checks=%d" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)
