extends Node
## Windowed proof that no river is drawn across an above-sea lake (`OUTSTANDING_WORK.md` §2.5, 2026-09-24; the
## reference's `splitRiverPolylines`; owner, 2026-12-15, looking at the lake sheets: a river line inside a lake basin
## cannot be). It asks the question WITHOUT a rivers-off frame -- rivers always draw (F23) and the owner's 2026-12-15
## ruling ("Rivers cant be off") removed the switch this probe used to flip -- in ways that do not need one:
##   1. non-vacuous: some drawn river's traced cells run through a lake (`sample_cell`'s `water == "lake"`). Since RV-2
##      (2026-09-29) the cut is `get_rivers()`' `pieces`, made once per crossing on the shoreline;
##   2. DATA: no drawn piece (`render_points` inside `pieces`) has a point more than `SHORE_SLACK` cells inside a lake
##      (`_depth`: lake cells between the point and the nearest non-lake cell), while the traced points of the same
##      rivers DO run deeper than `DEPTH_CONTROL` (the positive control: the check can see a river through a lake);
##   3. PIXELS at x12: the frame at the middle of the longest lake stretch is the lake's colour (nearer to the base map's
##      colour there than to the river's colour), and the frame at a dry point of the widest drawn river is the river's
##      (nearer to `river_color_texture`'s colour there than to the ground's). Each is read off ONE frame, against
##      textures the engine builds, so no second render is needed.
##
##   Godot_v4.7.1-stable_win64_console.exe --path . --resolution 1600x1000 _rivlake_probe.tscn [-- --mutate traced|dry]
##
## `--mutate traced`: check 2 reads the traced points as if they were the drawn ones (an uncut river), so it must FAIL.
## `--mutate dry`: check 3's lake pixel is read at the dry river point instead, so it must FAIL. (A product mutant -- the
## cut in `stroke_pieces` bypassed -- must fail check 2 and check 3; see `STATUS.md`.)
##
## Result: an assertion. Every line is prefixed `RIVLAKE `: `ok  |FAIL  <check>` rows and a final `PASS|FAIL  (<n> failures)`.
## Exit 0 on PASS, 1 on FAIL or when no drawn river crosses a lake, 2 after `REFUSED: headless` or a bad argument, 3 after
## `WATCHDOG`.

## Lake cells a drawn point may sit inside the shore: the stroke's carried end (`extend_shore_ends`) reaches into the
## water by under a cell, and a piece ends on the shoreline crossing, which is the lake cell's edge. A labelled judgement,
## fixed from the measured run on the shipped tree (2026-12-15, seed 9137): drawn pieces 0 cells in, so 1 is one cell of
## margin; held below the control's depth.
const SHORE_SLACK := 1
## The traced run's own depth in a lake that check 2 must be able to see: measured 6 cells on seed 9137, so 2 is a third of
## that (margin for a world change), and above SHORE_SLACK.
const DEPTH_CONTROL := 2
## Rings `_depth` searches before it answers "deep".
const MAX_DEPTH := 6

var _fails := 0
var _mutate := ""
var _lake_cache := {}

func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame

func _check(what: String, cond: bool, detail: String = "") -> void:
	print("RIVLAKE %s  %s%s" % ["ok  " if cond else "FAIL", what,
		("  -- " + detail) if detail != "" else ""])
	if not cond:
		_fails += 1

func _zoom_to(host, z: float, gx: float, gy: float) -> void:
	host.reset_view()
	await _frames(2)
	host.zoom_step(z / maxf(host.zoom(), 0.0001))
	await _frames(2)
	host.move_view_to(gx, gy)
	await get_tree().create_timer(1.5).timeout
	var guard := 0
	while host.lod_pending() > 0 and guard < 40:
		await get_tree().create_timer(0.2).timeout
		guard += 1

## Where grid point `g` lands on screen: the overlay's own mapping
## (`_point_to_screen(p, displayed_rect())`; the crisp pass multiplies by the
## zoom and draws under a 1/zoom transform, so the two cancel) through the
## overlay's global canvas transform. The dry-ground check below is what proves
## this mapping right.
func _screen_of(ov: Control, g: Vector2) -> Vector2i:
	return Vector2i(ov.get_global_transform_with_canvas() * ov._point_to_screen(g, ov.displayed_rect()))

## Until the deep-zoom pyramid has caught up (`lod_pending() == 0`) and the
## per-tile morph has run -- a condition, not a frame count.
func _settle_lod(host: Node) -> void:
	await _frames(6)
	var t0 := Time.get_ticks_msec()
	while host.lod_pending() > 0 and Time.get_ticks_msec() - t0 < 20000:
		await get_tree().process_frame
	await get_tree().create_timer(0.6).timeout
	await RenderingServer.frame_post_draw

## Is cell (x, y) an above-sea lake (`sample_cell`'s `water`), as the map draws it? Cached: the depth search asks the same cells again.
func _lake(bridge: Node, x: int, y: int) -> bool:
	var k := Vector2i(x, y)
	if not _lake_cache.has(k):
		_lake_cache[k] = String(bridge.sample_cell(x, y).get("water", "")) == "lake"
	return _lake_cache[k]

## Lake cells between point `p` and the nearest non-lake cell: 0 in a shore cell, -1 when `p`'s cell is not lake, and
## `MAX_DEPTH` when no non-lake cell lies within that many rings.
func _depth(bridge: Node, p: Vector2) -> int:
	var cx := int(floor(p.x))
	var cy := int(floor(p.y))
	if not _lake(bridge, cx, cy):
		return -1
	for r in range(1, MAX_DEPTH + 1):
		for dy in range(-r, r + 1):
			for dx in range(-r, r + 1):
				if maxi(absi(dx), absi(dy)) == r and not _lake(bridge, cx + dx, cy + dy):
					return r - 1
	return MAX_DEPTH

## The deepest lake point among `pts[from_i .. to_i)`.
func _max_depth(bridge: Node, pts: PackedVector2Array, from_i: int, to_i: int) -> int:
	var m := -1
	for i in range(from_i, to_i):
		m = maxi(m, _depth(bridge, pts[i]))
	return m

func _rgb(c: Color) -> Vector3:
	return Vector3(c.r, c.g, c.b) * 255.0

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("RIVLAKE REFUSED: headless")
		get_tree().quit(2)
		return
	var args := OS.get_cmdline_user_args()
	var ai := 0
	while ai < args.size():
		if args[ai] == "--mutate" and ai + 1 < args.size() and args[ai + 1] in ["traced", "dry"]:
			_mutate = args[ai + 1]
			ai += 2
		else:
			print("RIVLAKE REFUSED: unknown argument %s" % args[ai])
			get_tree().quit(2)
			return
	var wd := Timer.new()
	wd.wait_time = 600.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func(): print("RIVLAKE WATCHDOG"); get_tree().quit(3))
	wd.start()
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.0).timeout
	var bridge: Node = app.bridge
	bridge.generate({"seed": 9137, "width_km": 2400.0, "grid_w": 384, "grid_h": 288,
		"archetype": "", "villages": true, "sea_level": 0.45})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	if app.open_project_dialog:
		app.open_project_dialog.hide()
	await _frames(6)
	var host: Node = app.viewport
	var ov: Control = host.overlay

	# 1. the longest lake stretch of any drawn river, in traced cells
	## The engine's own list (the overlay no longer holds one since 2026-09-27).
	var rivers: Array = bridge.rivers(1)
	var best_len := 0
	var best: Dictionary = {}
	var crossing := 0
	for r in rivers:
		var rd: Dictionary = r
		if not rd.has("widths") or rd.has("parallel_of"):
			continue
		var tp: PackedVector2Array = rd["points"]
		var run := 0
		var crossed := false
		for i in tp.size():
			var wet := _lake(bridge, int(tp[i].x), int(tp[i].y))
			run = run + 1 if wet else 0
			crossed = crossed or wet
			if run > best_len:
				best_len = run
				best = {"lake": tp[i - run / 2]}
		if crossed:
			crossing += 1
	_check("some river crosses an above-sea lake", crossing > 0 and best_len >= 3,
		"%d rivers cross a lake; longest stretch %d traced cells" % [crossing, best_len])
	if best.is_empty():
		get_tree().quit(1)
		return

	# 2. DATA: how deep inside a lake the DRAWN pieces go, against the traced run (the control)
	var drawn_max := -1
	var traced_max := -1
	for r in rivers:
		var rd: Dictionary = r
		if not rd.has("widths") or rd.has("parallel_of"):
			continue
		var tp2: PackedVector2Array = rd["points"]
		var tm := _max_depth(bridge, tp2, 0, tp2.size())
		traced_max = maxi(traced_max, tm)
		if _mutate == "traced":
			drawn_max = maxi(drawn_max, tm)
			continue
		var rp: PackedVector2Array = rd["render_points"]
		var pc: PackedInt32Array = rd["pieces"]
		for k in range(0, pc.size() - 1, 2):
			drawn_max = maxi(drawn_max, _max_depth(bridge, rp, pc[k], pc[k + 1]))
	print("RIVLAKE   deepest lake point: drawn pieces %d cells in, traced runs %d cells in" % [drawn_max, traced_max])
	_check("control: a traced run goes deep into a lake (%d >= %d)" % [traced_max, DEPTH_CONTROL], traced_max >= DEPTH_CONTROL)
	_check("no drawn piece goes more than %d cell(s) into a lake" % SHORE_SLACK, drawn_max <= SHORE_SLACK, "deepest %d" % drawn_max)

	## Control point: a point well inside a drawn piece (3 render points from either
	## end) of the widest drawn river, so the stroke is thick enough to see at z12
	## -- and 10% of the grid in from every edge, where the map's frame is drawn
	## over the terrain (the widest point on this world first found sat at
	## x = 0.87, under the frame, and read 0 px).
	var dry := Vector2(-1, -1)
	var dry_w := -1.0
	for r in rivers:
		var rd: Dictionary = r
		if not rd.has("widths") or rd.has("parallel_of"):
			continue
		var ws: PackedFloat32Array = rd["widths"]
		var ps: PackedVector2Array = rd["render_points"]
		var pc: PackedInt32Array = rd["pieces"]
		for k in range(0, pc.size() - 1, 2):
			for i in range(pc[k] + 3, pc[k + 1] - 3):
				var q: Vector2 = ps[i]
				if q.x < ov._gw * 0.1 or q.x > ov._gw * 0.9 or q.y < ov._gh * 0.1 or q.y > ov._gh * 0.9:
					continue
				if ws[i] > dry_w:
					dry = ps[i]
					dry_w = ws[i]
	_check("control point found on a drawn river", dry.x >= 0, "%s, width %.2f cells" % [dry, dry_w])
	if dry.x < 0:
		get_tree().quit(1)
		return

	# 3. PIXELS: the engine's own textures as the references, one frame per place
	var base_img: Image = bridge.color_texture().get_image()
	var river_img: Image = bridge.river_color_texture().get_image()
	var lp: Vector2 = best["lake"] if _mutate != "dry" else dry
	await _zoom_to(host, 12.0, lp.x, lp.y)
	await _settle_lod(host)
	var lake_at := _screen_of(ov, lp)
	var lake_px := get_viewport().get_texture().get_image().get_pixel(lake_at.x, lake_at.y)
	var dp := Vector2i(int(dry.x), int(dry.y))
	var river_c := _rgb(river_img.get_pixel(dp.x, dp.y))
	var lake_base := _rgb(base_img.get_pixel(int(lp.x), int(lp.y)))
	var d_lake := _rgb(lake_px).distance_to(lake_base)
	var d_river := _rgb(lake_px).distance_to(river_c)
	print("RIVLAKE   lake middle %s: frame %s, base map %s, the river's colour %s" % [lp, _rgb(lake_px).round(), lake_base.round(), river_c.round()])
	_check("the middle of the lake is the lake's colour, not the river's", d_lake < d_river, "%.1f from the base map, %.1f from the river" % [d_lake, d_river])

	await _zoom_to(host, 12.0, dry.x, dry.y)
	await _settle_lod(host)
	var dry_at := _screen_of(ov, dry)
	var dry_px := get_viewport().get_texture().get_image().get_pixel(dry_at.x, dry_at.y)
	var ground := _rgb(base_img.get_pixel(dp.x, dp.y))
	var e_river := _rgb(dry_px).distance_to(river_c)
	var e_ground := _rgb(dry_px).distance_to(ground)
	print("RIVLAKE   dry river point %s: frame %s, the river's colour %s, base map %s" % [dry, _rgb(dry_px).round(), river_c.round(), ground.round()])
	_check("control: on dry ground the frame is the river's colour, not the ground's", e_river < e_ground, "%.1f from the river, %.1f from the ground" % [e_river, e_ground])
	print("RIVLAKE %s  (%d failures)" % ["PASS" if _fails == 0 else "FAIL", _fails])
	get_tree().quit(0 if _fails == 0 else 1)
