extends Node
## **3D-4 acceptance probe: the lit drape and the LIGHT control** (`3D_VIEWPORT_SCOPE.md` §5 "3D-4", §3.4;
## `DCC_SHELL_SPEC.md` §2.5 "3D viewport defaults ▸ light"). What it protects, one leg per line:
##
## - **A. Entry.** `Window ▸ 3D view` at a forced Standard tier draws the quadtree; with no LIGHT stored the drape is
##   not relit (the 3D sun is the map's), and the map's sun was read from the engine.
## - **B. No double shading.** The drape already carries the map's hillshade. The relight is a ratio
##   `light(n, sun_3d) / light(n, sun_map)`; forcing it on with the 3D sun AT the map's sun must give back the
##   unrelit frame (every channel within 2 of 255, mean under 0.2): a light that shaded the baked drape again
##   would darken or brighten every slope here. Mutant `--mutate nodiv` drops the division and must go red.
## - **C. Frames: 3 distances x 2 suns** (the map's azimuth and the opposite one), oblique, plus top-down at x16;
##   each relit frame must differ from the map-sun frame at the same pose (a positive control: a relight that does
##   nothing would pass B), and the map-sun frames are saved under names a base-tree run (`--base`) saves too, so the
##   two trees' frames can be diffed byte for byte.
## - **D. B7, seams in shading.** Top-down x16, relit: debug mode 5 writes the relight factor as grey, mode 6 the
##   same with node borders magenta. Across every border, the factor's step over the border band must be within
##   1.5x the median step over the same distance inside the nodes.
##   The same leg checks the sea is never relit: every coastal pixel mode 5 calls sea is unchanged by the relight.
## - **R. Relight against a re-bake** at x4 and x16: the 2D tiles shaded with the opposite sun are the truth; the
##   relit drape must at least halve the unrelit drape's |dL*| against them over the pixels the sun change moves.
## - **E. The LIGHT row through real input** (desktop: mouse; `--force-touch`: touch with its emulated mouse):
##   pressed near its left end and dragged to near its middle, the row stores an azimuth, the shader relights and
##   the frame changes; a press near an edge of "Map sun" forgets it and gives back the map-sun frame exactly.
## - **T. Frame time**, static at one oblique pose, 300 frames each after warm-up, vsync off: unrelit and relit
##   (median, min..max, p95), against the desktop Standard bar (p95 <= 16.7 ms).
## - **M. The decision's measurement** (§3.4's alternative): the tiles made with the hillshade layer hidden
##   (`WorldGen.set_layer_stack`) and lit outright by the same light at the map's sun (debug mode 4), against the
##   baked drape at the same top-down pose: mean and p99 |dL*| over land pixels. Printed, not a bar: it is the
##   number the choice between a shade-free drape and the relight was made on (`STATUS.md`'s 3D-4 entry).
##
## MUST run windowed; refuses headless with exit 2.
##   godot --path . --resolution 1600x900 _view3d_light_probe.tscn -- --out DIR
##   godot --path . --resolution 1700x1000 _view3d_light_probe.tscn -- --force-touch --density=1.0 --out DIR
##   godot --path . --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --out DIR
## Flags (unknown aborts with exit 2): `--out DIR` (required), `--force-touch`, `--density X` / `--density=X` (read
## by the shell; accepted here), `--seed N` (483920), `--grid WxH` (512x384), `--base` (a tree without 3D-4: only the
## map-sun frames and the timing), `--legs LETTERS` (after A), `--mutate nodiv`.
## Result line `RESULT checks=N fail=M`; exit 0 all held, 1 a check failed, 2 could not run.

const View3DGate := preload("res://shell/view3d_gate.gd")
const View3D := preload("res://shell/view3d.gd")
const View3DCamera := preload("res://shell/view3d_camera.gd")

var app: Node
var vp: ViewportHost
## Untyped, and DccSettings reached through `_ds`, so this file also compiles in a tree without 3D-4 (`--base`).
var v
var _ds: Object = DccSettings
var _out := ""
var _checks := 0
var _fail := 0
var _touch := false
var _grid := Vector2i(512, 384)
var _seed := 483920
var _base := false
var _legs := ""
## The legs that reached their last line (see the check after the legs).
var _done: Array[String] = []
var _mutate := ""
var _fit_span := 0.0
var _peak := Vector2.ZERO

func _ok(name: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fail += 1
	print("%s  %s  %s" % ["PASS" if cond else "FAIL", name, detail])

func _parse() -> bool:
	var a := OS.get_cmdline_user_args()
	var i := 0
	while i < a.size():
		var s := String(a[i])
		if s == "--out":
			_out = a[i + 1] if i + 1 < a.size() else ""
			i += 1
		elif s == "--force-touch":
			_touch = true
		elif s == "--density":
			i += 1
		elif s.begins_with("--density="):
			pass
		elif s == "--seed":
			_seed = int(a[i + 1]) if i + 1 < a.size() else _seed
			i += 1
		elif s == "--grid":
			var p := (a[i + 1] if i + 1 < a.size() else "").split("x")
			if p.size() != 2:
				return false
			_grid = Vector2i(int(p[0]), int(p[1]))
			i += 1
		elif s == "--base":
			_base = true
		elif s == "--legs":
			_legs = a[i + 1] if i + 1 < a.size() else ""
			i += 1
		elif s == "--mutate":
			_mutate = a[i + 1] if i + 1 < a.size() else ""
			if _mutate != "nodiv":
				return false
			i += 1
		else:
			print("RESULT could not run: unknown argument %s" % s)
			return false
		i += 1
	return _out != ""

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("RESULT could not run: headless has no rasteriser")
		get_tree().quit(2)
		return
	if not _parse():
		print("RESULT could not run: bad arguments (need --out DIR)")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(View3DGate.TIER_STANDARD)
	DccSettings.clear_view3d_exaggeration()
	if not _base:
		_ds.call("clear_view3d_light_az")
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(0.8).timeout
	vp = app.viewport
	app.bridge.generate({"seed": _seed, "width_km": 1200.0, "grid_w": _grid.x, "grid_h": _grid.y,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(0.6).timeout
	for k in ["open_project_dialog", "phone_project_picker"]:
		if k in app and app.get(k) != null:
			app.get(k).hide()
	await _frames(10)
	print("FORM phone=%s tablet=%s touch=%s window=%s" % [DccTheme.is_phone(), DccTheme.is_tablet(), DccTheme.is_touch(), get_viewport().get_visible_rect().size])
	if await _leg_a():
		if _run("c"):
			await _leg_c()
		if not _base:
			if _run("b"):
				await _leg_b()
			if _run("d"):
				await _leg_d()
			if _run("e"):
				await _leg_e()
		if not _base and _run("r"):
			await _leg_r()
		if _run("t"):
			await _leg_t()
		if not _base and _run("m"):
			await _leg_m()
		## Every leg that was asked for must have reached its last line: a script error inside a leg ends that leg
		## silently and the run would otherwise report only the checks it made before it (seen 2026-12-12).
		for leg in ["c", "b", "d", "e", "r", "t", "m"]:
			var asked: bool = _run(leg) and (leg in ["c", "t"] or not _base)
			if asked:
				_ok("leg %s ran to its end" % leg, _done.has(leg))
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(-1)
	DccSettings.clear_view3d_exaggeration()
	if not _base:
		_ds.call("clear_view3d_light_az")
	print("RESULT checks=%d fail=%d" % [_checks, _fail])
	get_tree().quit(1 if _fail > 0 else 0)

# -- helpers --------------------------------------------------------------------

func _run(leg: String) -> bool:
	return _legs == "" or _legs.contains(leg)

func _frames(n: int) -> void:
	for i in n:
		await RenderingServer.frame_post_draw

## The 3D SubViewport's own frame (no card), saved when named.
func _shot3d(name: String) -> Image:
	await _frames(3)
	var img: Image = v.subviewport().get_texture().get_image()
	img.convert(Image.FORMAT_RGBA8)
	if name != "":
		img.save_png(_out.path_join(name))
	return img

func _q():
	return v.quadtree()

## Until the quadtree has drawn and nothing it asked for is outstanding, `quiet` frames running.
func _settle(limit_s := 60.0, quiet := 8) -> bool:
	var t0 := Time.get_ticks_msec()
	var still := 0
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		await get_tree().process_frame
		var q = _q()
		if q != null and q.drawn_count > 0 and q._asked.is_empty():
			still += 1
			if still >= quiet:
				await _frames(3)
				return true
		else:
			still = 0
	return false

func _await_placed(limit_s := 60.0) -> void:
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		await get_tree().process_frame
		if _q() != null and _q().world_known() and not v._place_pending and not v._frame_world_pending:
			break
	await get_tree().process_frame

## The highest point of the root's relief, as a sample position (cells): frames there carry relief.
func _highest_cell() -> Vector2:
	var img: Image = _q()._ref_img
	var best := -1.0
	var at := Vector2i.ZERO
	for y in img.get_height():
		for x in img.get_width():
			var h := img.get_pixel(x, y).r
			if h > best:
				best = h
				at = Vector2i(x, y)
	return Vector2(at.x / float(img.get_width() - 1) * (_grid.x - 1), at.y / float(img.get_height() - 1) * (_grid.y - 1))

func _aim(cell: Vector2, span_m: float, pitch_deg: float, yaw_deg := 0.0) -> void:
	var c: View3DCamera = v.camera_state()
	c.set_ortho(false)
	c.pivot_x = cell.x * c.cell_m
	c.pivot_z = cell.y * c.cell_m
	c.dist = clampf(span_m * 0.5 / tan(deg_to_rad(View3DCamera.FOV_DEG) * 0.5), c.min_dist(), c.max_dist())
	c.pitch = deg_to_rad(pitch_deg)
	c.yaw = deg_to_rad(yaw_deg)
	c.tilt_left = 0.0

## Top-down orthographic over `cell` showing `span_m` of ground across the view's height.
func _aim_top(cell: Vector2, span_m: float) -> void:
	var c: View3DCamera = v.camera_state()
	c.pivot_x = cell.x * c.cell_m
	c.pivot_z = cell.y * c.cell_m
	c.yaw = 0.0
	c.tilt_left = 0.0
	c.set_ortho(true)
	c.ortho_size = span_m

static func _lstar(c: Color) -> float:
	var lin := func(u: float) -> float: return u / 12.92 if u <= 0.04045 else pow((u + 0.055) / 1.055, 2.4)
	var y: float = 0.2126 * lin.call(c.r) + 0.7152 * lin.call(c.g) + 0.0722 * lin.call(c.b)
	var f := pow(y, 1.0 / 3.0) if y > 0.008856 else 7.787 * y + 16.0 / 116.0
	return 116.0 * f - 16.0

## `{max, mean}` of the per-channel byte difference between two same-sized frames (every 2nd pixel each way).
func _diff(a: Image, b: Image) -> Dictionary:
	var mx := 0
	var s := 0.0
	var n := 0
	for y in range(0, mini(a.get_height(), b.get_height()), 2):
		for x in range(0, mini(a.get_width(), b.get_width()), 2):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			for d in [absi(p.r8 - q.r8), absi(p.g8 - q.g8), absi(p.b8 - q.b8)]:
				mx = maxi(mx, d)
				s += d
				n += 1
	return {"max": mx, "mean": s / maxf(n, 1)}

## Mean and 99th percentile of |dL*| between two frames over the pixels `keep` accepts (every 2nd pixel each way).
func _dl(a: Image, b: Image, keep: Callable) -> Dictionary:
	var ds := PackedFloat32Array()
	for y in range(0, mini(a.get_height(), b.get_height()), 2):
		for x in range(0, mini(a.get_width(), b.get_width()), 2):
			if keep.call(x, y):
				ds.append(absf(_lstar(a.get_pixel(x, y)) - _lstar(b.get_pixel(x, y))))
	if ds.is_empty():
		return {"n": 0}
	ds.sort()
	var s := 0.0
	for d in ds:
		s += d
	return {"n": ds.size(), "mean": s / ds.size(), "p99": ds[mini(ds.size() - 1, int(ds.size() * 0.99))]}

func _time(n: int) -> Dictionary:
	var ts := PackedFloat64Array()
	var last := Time.get_ticks_usec()
	for i in n:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		ts.append((now - last) / 1000.0)
		last = now
	ts.sort()
	return {"median": ts[n / 2], "min": ts[0], "max": ts[n - 1], "p95": ts[mini(n - 1, int(n * 0.95))]}

## Opens 3D through `Window ▸ 3D view` where the menu bar has it, else through the host (the phone's MAP sheet
## button calls the same `set_3d`).
func _enter() -> bool:
	var win: PopupMenu = null
	if "menu_bar_row" in app and app.menu_bar_row != null:
		for ch in app.menu_bar_row.get_children():
			if ch is MenuButton:
				var f := _find_id((ch as MenuButton).get_popup(), DccMenus.ID_WIN_VIEW_3D)
				if f != null:
					win = f
	if win != null and win.is_inside_tree() and app.menu_bar_row.is_visible_in_tree():
		win.id_pressed.emit(DccMenus.ID_WIN_VIEW_3D)
	else:
		vp.set_3d(true)
	v = vp.view3d()
	var t0 := Time.get_ticks_msec()
	while v != null and v.busy() and Time.get_ticks_msec() - t0 < 120000:
		await get_tree().process_frame
	return v != null and vp.is_3d()

func _find_id(p: PopupMenu, id: int) -> PopupMenu:
	if p.get_item_index(id) >= 0:
		return p
	for c in p.get_children(true):
		if c is PopupMenu:
			var f := _find_id(c as PopupMenu, id)
			if f != null:
				return f
	return null

## The relight on with the 3D sun at `az` (the shell's own call; leg E drives it through the row instead).
func _light(az: float) -> void:
	v.set_light_az(az)
	await _frames(4)

func _map_az() -> float:
	return _q().map_sun_az()

# -- legs -----------------------------------------------------------------------

func _leg_a() -> bool:
	if not await _enter():
		_ok("A: the 3D view opens", false)
		return false
	var settled := await _settle()
	var q = _q()
	_ok("A: the quadtree draws at the forced Standard tier", settled and q != null and q.drawn_count > 0 and v.tier() == View3DGate.TIER_STANDARD,
		"" if q == null else "%d nodes, reason '%s'" % [q.drawn_count, q.reason])
	if q == null or q.drawn_count == 0:
		return false
	var c: View3DCamera = v.camera_state()
	_fit_span = maxf(c.world_h_m, c.world_w_m / (float(v.subviewport().size.x) / v.subviewport().size.y))
	_peak = _highest_cell() + Vector2(4.0, 4.0)
	if not _base:
		_ok("A: the map's sun was read from the engine", q.map_sun_known(), "map azimuth %.1f" % q.map_sun_az())
		_ok("A: with no LIGHT stored the drape is not relit", not v.light_relit() and not bool(_ds.call("has_view3d_light_az")))
		_ok("A: the shader's relight switch is off", float(q._mat.get_shader_parameter("relight")) == 0.0)
	return true

## The poses legs C and B share: three distances along one oblique line (fit/4, /16, /64 of ground in view).
const POSES := [4, 16, 64]

func _leg_c() -> void:
	for k in POSES:
		_aim(_peak, _fit_span / k, 40.0, 30.0)
		await _settle()
		var base := await _shot3d("c_x%d_map.png" % k)
		if _base:
			continue
		var opp := fposmod(_map_az() + 180.0, 360.0)
		await _light(opp)
		await _settle()
		var lit := await _shot3d("c_x%d_az%d.png" % [k, int(opp)])
		## The relight factor itself at this pose (mode 6: grey f/2, water blue, node borders magenta), to look at.
		_q().debug_levels = 6
		await _frames(6)
		await _shot3d("c_x%d_factor.png" % k)
		_q().debug_levels = 0
		await _frames(4)
		var d := _diff(base, lit)
		_ok("C: x%d oblique, the sun at %d° relights the frame (mean byte step > 1)" % [k, int(opp)], float(d["mean"]) > 1.0, "max %d mean %.2f" % [d["max"], d["mean"]])
		v.follow_map_light()
		await _frames(4)
		var back := await _shot3d("")
		var d2 := _diff(base, back)
		_ok("C: x%d, back to the map's sun gives the map-sun frame exactly" % k, int(d2["max"]) == 0, "max %d mean %.3f" % [d2["max"], d2["mean"]])
	_aim_top(_peak, _fit_span / 16)
	await _settle()
	var top := await _shot3d("c_top_x16_map.png")
	if not _base:
		var opp2 := fposmod(_map_az() + 180.0, 360.0)
		await _light(opp2)
		await _settle()
		var top_lit := await _shot3d("c_top_x16_az%d.png" % int(opp2))
		_q().debug_levels = 6
		await _frames(6)
		await _shot3d("c_top_x16_factor.png")
		_q().debug_levels = 0
		await _frames(4)
		var dt := _diff(top, top_lit)
		_ok("C: top-down x16, the opposite sun relights it", float(dt["mean"]) > 1.0, "max %d mean %.2f" % [dt["max"], dt["mean"]])
		v.follow_map_light()
		await _frames(4)
	_done.append("c")

func _leg_b() -> void:
	var q = _q()
	_aim(_peak, _fit_span / 16, 40.0, 30.0)
	await _settle()
	var base := await _shot3d("")
	## The ratio at the map's own sun, forced on: the shader computes light(n, sun) / light(n, sun) on every land
	## pixel. `--mutate nodiv` multiplies by light(n, sun) alone, which is what lighting the baked drape again does.
	q._mat.set_shader_parameter("relight", 1.0)
	q._mat.set_shader_parameter("sun_3d", q._mat.get_shader_parameter("sun_map"))
	if _mutate == "nodiv":
		q._mat.set_shader_parameter("debug_levels", 4)
		q.debug_levels = 4
	await _frames(6)
	var same := await _shot3d("b_ratio_at_map_sun.png")
	## Positive control for the leg: the same forced relight with the opposite sun must change the frame, so a shader
	## that failed to compile (and so draws neither) cannot pass B.
	q._mat.set_shader_parameter("sun_3d", q.sun_vector(fposmod(_map_az() + 180.0, 360.0), float(q._map_alt)))
	await _frames(6)
	var ctl := _diff(base, await _shot3d(""))
	_ok("B: control -- the forced relight with the opposite sun changes the frame", float(ctl["mean"]) > 1.0, "mean %.2f" % ctl["mean"])
	q.debug_levels = 0
	q._apply_light()
	await _frames(4)
	var d := _diff(base, same)
	_ok("B: no double shading -- the relight at the map's own sun gives the baked drape back (max <= 2, mean < 0.2)",
		int(d["max"]) <= 2 and float(d["mean"]) < 0.2, "max %d mean %.3f" % [d["max"], d["mean"]])
	_done.append("b")

var _d_map: Image
var _d_lit: Image

## A land cell beside the sea nearest the highest point (relief within a band of sea level, with sea in the next texel):
## B7's frames are centred there so they hold land, sea and coast.
func _coast_cell() -> Vector2:
	var img: Image = _q()._ref_img
	var sea: float = _q()._sea
	var pk := _peak / Vector2(_grid.x - 1, _grid.y - 1) * Vector2(img.get_width() - 1, img.get_height() - 1)
	var best := INF
	var at := Vector2i(pk)
	for y in range(1, img.get_height() - 1):
		for x in range(1, img.get_width() - 1):
			if img.get_pixel(x, y).r > sea and img.get_pixel(x + 1, y).r <= sea:
				var d := Vector2(x, y).distance_to(pk)
				if d < best:
					best = d
					at = Vector2i(x, y)
	return Vector2(at.x / float(img.get_width() - 1) * (_grid.x - 1), at.y / float(img.get_height() - 1) * (_grid.y - 1))

## B7 across node borders: for each border pixel (mode 6's magenta), the across-border direction is the one whose
## magenta run is short; the grey factor (mode 5) either side of the run is compared, and the same distance is
## sampled inside the nodes for the reference.
func _leg_d() -> void:
	var q = _q()
	_aim_top(_coast_cell(), _fit_span / 16)
	await _settle()
	_d_map = await _shot3d("")
	await _light(fposmod(_map_az() + 180.0, 360.0))
	await _settle()
	_d_lit = await _shot3d("d_relit_colour.png")
	q.debug_levels = 5
	await _frames(6)
	var g := await _shot3d("d_factor.png")
	q.debug_levels = 6
	await _frames(6)
	var m := await _shot3d("d_borders.png")
	q.debug_levels = 0
	v.follow_map_light()
	await _frames(4)
	## The sea is never relit: every pixel mode 5 calls sea (pure blue) that touches land must be the same in the relit
	## colour frame as in the map-sun one at this pose (the coastal ring is where a shore gradient would reach it).
	var w := m.get_width()
	var h := m.get_height()
	var blue := func(x: int, y: int) -> bool:
		var c := g.get_pixel(x, y)
		return c.b8 > 240 and c.r8 < 20 and c.g8 < 20
	var coast := 0
	var coast_bad := 0
	for y in range(1, h - 1):
		for x in range(1, w - 1):
			if blue.call(x, y) and not (blue.call(x - 1, y) and blue.call(x + 1, y) and blue.call(x, y - 1) and blue.call(x, y + 1)):
				coast += 1
				var a := _d_map.get_pixel(x, y)
				var b := _d_lit.get_pixel(x, y)
				if a.r8 != b.r8 or a.g8 != b.g8 or a.b8 != b.b8:
					coast_bad += 1
	_ok("D: coastal water (sea and lakes) is never relit", coast > 50 and coast_bad == 0, "%d coastal water px, %d changed" % [coast, coast_bad])
	_b7(g, m, "coast")
	## B7 again over the summit, top-down at x16, where the relief (and so the factor) varies most.
	_aim_top(_peak, _fit_span / 16)
	await _settle()
	await _light(fposmod(_map_az() + 180.0, 360.0))
	await _settle()
	q.debug_levels = 5
	await _frames(6)
	var g2 := await _shot3d("d_peak_factor.png")
	q.debug_levels = 6
	await _frames(6)
	var m2 := await _shot3d("d_peak_borders.png")
	q.debug_levels = 0
	v.follow_map_light()
	await _frames(4)
	_b7(g2, m2, "summit")
	_done.append("d")

## **B7** on one pose: `g` is the factor frame (mode 5, grey f/2), `m` the same with node borders magenta (mode 6).
## Across each border (a magenta run of at most 8 px), the largest step between neighbouring pixels of `g` from just
## before the run to just after it, the border texels included; against the same walk the same length inside the node
## beside it (offset 6 px along the border, clear of magenta). A seam the normals did not join shows as a larger step
## across than inside.
func _b7(g: Image, m: Image, where: String) -> void:
	var w := m.get_width()
	var h := m.get_height()
	var mag := func(x: int, y: int) -> bool:
		var c := m.get_pixel(x, y)
		return c.r8 > 240 and c.g8 < 20 and c.b8 > 240
	var walk := func(p0: Vector2i, p1: Vector2i, dir: Vector2i) -> float:
		var top := 0.0
		var s: Vector2i = p0
		while s != p1:
			top = maxf(top, absf(g.get_pixel(s.x, s.y).r - g.get_pixel(s.x + dir.x, s.y + dir.y).r) * 255.0)
			s += dir
		return top
	var seam := PackedFloat32Array()
	var inner := PackedFloat32Array()
	for y in range(2, h - 2, 3):
		for x in range(2, w - 2, 3):
			if not mag.call(x, y):
				continue
			for dir: Vector2i in [Vector2i(1, 0), Vector2i(0, 1)]:
				var a: Vector2i = Vector2i(x, y)
				while a.x > 0 and a.y > 0 and mag.call(a.x - dir.x, a.y - dir.y):
					a -= dir
				var b: Vector2i = Vector2i(x, y)
				while b.x < w - 1 and b.y < h - 1 and mag.call(b.x + dir.x, b.y + dir.y):
					b += dir
				var run: int = (b - a).x + (b - a).y + 1
				if run > 8:
					continue
				var p0: Vector2i = a - dir
				var p1: Vector2i = b + dir
				if p0.x < 0 or p0.y < 0 or p1.x >= w or p1.y >= h:
					continue
				var gb := g.get_pixel(p0.x, p0.y)
				var ge := g.get_pixel(p1.x, p1.y)
				## Water on either side is not relit: no factor to compare.
				if gb.b8 > 240 and gb.r8 < 20 or ge.b8 > 240 and ge.r8 < 20:
					continue
				seam.append(walk.call(p0, p1, dir))
				var along: Vector2i = Vector2i(dir.y, dir.x) * 6
				var q0: Vector2i = p0 + along + dir * (-run - 3)
				var q1: Vector2i = q0 + (p1 - p0)
				if q0.x >= 0 and q0.y >= 0 and q1.x < w and q1.y < h:
					var clear := true
					var s: Vector2i = q0
					while s != q1 + dir:
						if mag.call(s.x, s.y):
							clear = false
							break
						s += dir
					if clear:
						inner.append(walk.call(q0, q1, dir))
	if seam.size() < 20 or inner.size() < 20:
		_ok("D: B7 (%s) has border samples" % where, false, "%d seam, %d inner" % [seam.size(), inner.size()])
		return
	seam.sort()
	inner.sort()
	var ms := seam[seam.size() / 2]
	var mi := inner[inner.size() / 2]
	var p95s := seam[int(seam.size() * 0.95)]
	var p95i := inner[int(inner.size() * 0.95)]
	print("B7 %s: largest neighbour step across a border median %.2f p95 %.2f (n %d); inside median %.2f p95 %.2f (n %d), grey levels of f/2" % [where, ms, p95s, seam.size(), mi, p95i, inner.size()])
	_ok("D: B7 (%s) -- the relight factor's step across node borders <= 1.5 x its step inside (median and p95)" % where,
		ms <= 1.5 * maxf(mi, 0.5) and p95s <= 1.5 * maxf(p95i, 0.5), "median %.2f vs %.2f, p95 %.2f vs %.2f" % [ms, mi, p95s, p95i])

## The LIGHT row through real input (desktop: the card; touch: the card at the tablet composition). The phone's row is
## in the MAP sheet and is driven by `_p3dheight_probe.gd`.
func _leg_e() -> void:
	if DccTheme.is_phone():
		_ok("E: the phone's card has no LIGHT row (its home is the MAP sheet)", v._light_box == null)
		_done.append("e")
		return
	_aim(_peak, _fit_span / 16, 40.0, 30.0)
	await _settle()
	var base := await _shot3d("")
	var sl: HSlider = v._light_slider
	_ok("E: the card shows the LIGHT row", sl != null and sl.is_visible_in_tree() and sl.editable)
	if sl == null:
		return
	_ok("E: the row opens at the map's sun", absf(sl.value - snappedf(_map_az(), 5.0)) < 0.01, "slider %.1f map %.1f" % [sl.value, _map_az()])
	var r := sl.get_global_rect()
	if DccTheme.is_touch():
		_ok("E: the track is a 44 dp touch target", r.size.y >= 43.5, "%.1f px" % r.size.y)
	## Press at the left end (an edge, not the centre: `MISTAKES.md`), drag to 45 % along.
	var y := r.get_center().y
	var p0 := Vector2(r.position.x + 3.0, y)
	var p1 := Vector2(r.position.x + r.size.x * 0.45, y)
	await _press(p0)
	var cur := p0
	for s in 4:
		var nxt := p0.lerp(p1, float(s + 1) / 4.0)
		await _move(nxt, cur)
		cur = nxt
	await _release(p1)
	await _frames(6)
	var stored := bool(_ds.call("has_view3d_light_az"))
	var az := float(_ds.call("view3d_light_az", -1.0))
	print("E: after the drag the slider reads %.1f, stored %s %.1f, relit %s" % [sl.value, stored, az, v.light_relit()])
	_ok("E: the drag moved the row off the map's sun and stored it", stored and absf(az - sl.value) < 0.01 and absf(sl.value - snappedf(_map_az(), 5.0)) >= 5.0)
	_ok("E: the drape is relit for it", v.light_relit() and float(_q()._mat.get_shader_parameter("relight")) == 1.0)
	await _settle()
	var lit := await _shot3d("e_after_drag.png")
	var d := _diff(base, lit)
	_ok("E: the frame changed (mean byte step > 1)", float(d["mean"]) > 1.0, "mean %.2f" % d["mean"])
	var mb: Button = v._light_map_btn
	_ok("E: Map sun is enabled once a LIGHT is stored", mb != null and not mb.disabled)
	var br := mb.get_global_rect()
	var at := br.position + Vector2(br.size.x - 4.0, 4.0)
	await _press(at)
	await _release(at)
	await _frames(6)
	_ok("E: a press near Map sun's edge forgets the stored LIGHT", not bool(_ds.call("has_view3d_light_az")) and not v.light_relit())
	var back := await _shot3d("")
	var d2 := _diff(base, back)
	_ok("E: and the frame is the map-sun frame again exactly", int(d2["max"]) == 0, "max %d" % d2["max"])
	_done.append("e")

## **R. Relight against a re-bake.** The truth for a sun at azimuth `opp` is the 2D tiles shaded with that sun
## (`set_appearance({sun_az_deg: opp})`), drawn unrelit. The relit drape (baked at the map's sun, relit to `opp`) must
## sit closer to it than the unrelit one does, over the pixels the two suns shade differently. The numbers are printed
## (they are the relight's fidelity), the bar is "at least halves the error".
const SWEEP_K := [1.0, 0.75, 0.5, 0.35, 0.25, 0.15]

func _leg_r() -> void:
	var q = _q()
	var wg: Object = app.bridge.get("world_gen")
	var map_az := _map_az()
	var opp := fposmod(map_az + 180.0, 360.0)
	## Oblique at x4, x16 and x64, then top-down at x16 (`-16`), where the summit's rock-styled shading is in view.
	for k in [4, 16, 64, -16]:
		var tag := ("x%d" % k) if k > 0 else ("top_x%d" % -k)
		if k > 0:
			_aim(_peak, _fit_span / k, 40.0, 30.0)
		else:
			_aim_top(_peak, _fit_span / -k)
		await _settle()
		var unrelit := await _shot3d("")
		await _light(opp)
		await _settle()
		var relit := await _shot3d("r_%s_relit_az%d.png" % [tag, int(opp)])
		## A sweep of the relight's strength (`relight_k`), to fit it against the re-bake; printed, not asserted.
		var sweep := {}
		for kk in SWEEP_K:
			q._mat.set_shader_parameter("relight_k", kk)
			await _frames(6)
			sweep[kk] = await _shot3d("")
		## Back to the shader's own default (a null clears the override), never to a value the probe guesses.
		q._mat.set_shader_parameter("relight_k", null)
		await _frames(4)
		v.follow_map_light()
		wg.set_appearance({"sun_az_deg": opp})
		v.world_changed()
		await _settle()
		var truth := await _shot3d("r_%s_rebaked_az%d.png" % [tag, int(opp)])
		_ok("R: %s the re-bake took the new sun (the quadtree's map sun reads %d)" % [tag, int(opp)], absf(q.map_sun_az() - opp) < 0.01 and not v.light_relit())
		wg.set_appearance({"sun_az_deg": map_az})
		v.world_changed()
		await _settle()
		var moved := func(x: int, y: int) -> bool:
			return absf(_lstar(unrelit.get_pixel(x, y)) - _lstar(truth.get_pixel(x, y))) > 1.0
		var e0 := _dl(unrelit, truth, moved)
		var e1 := _dl(relit, truth, moved)
		print("R: %s over %d px the sun moves: unrelit vs re-baked mean |dL*| %.2f p99 %.2f; relit vs re-baked mean %.2f p99 %.2f" % [
			tag, int(e0.get("n", 0)), float(e0.get("mean", -1)), float(e0.get("p99", -1)), float(e1.get("mean", -1)), float(e1.get("p99", -1))])
		for kk in SWEEP_K:
			var es := _dl(sweep[kk], truth, moved)
			print("R: %s sweep relight_k %.2f relit vs re-baked mean %.2f p99 %.2f" % [tag, kk, float(es.get("mean", -1)), float(es.get("p99", -1))])
		var kd: float = RenderingServer.shader_get_parameter_default(q._mat.shader.get_rid(), "relight_k")
		_ok("R: %s the relit frame was taken at the shader's relight_k (%.2f), the same as the sweep's row for it" % [tag, kd],
			not sweep.has(kd) or _diff(relit, sweep[kd])["max"] <= 1)
		_ok("R: %s the relight at least halves the error against a re-bake at that sun" % tag, int(e0.get("n", 0)) > 1000 and float(e1["mean"]) <= 0.5 * float(e0["mean"]),
			"%.2f vs %.2f" % [float(e1.get("mean", -1)), float(e0.get("mean", -1))])
	_done.append("r")

func _leg_t() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	OS.low_processor_usage_mode = false
	_aim(_peak, _fit_span / 16, 45.0, 30.0)
	await _settle()
	for i in 60:
		await get_tree().process_frame
	var off := await _time(300)
	print("FRAME unrelit median=%.3f min=%.3f max=%.3f p95=%.3f ms" % [off["median"], off["min"], off["max"], off["p95"]])
	_ok("T: unrelit static p95 <= 16.7 ms", float(off["p95"]) <= 16.7, "p95 %.3f" % off["p95"])
	if _base:
		_done.append("t")
		return
	await _light(fposmod(_map_az() + 90.0, 360.0))
	for i in 60:
		await get_tree().process_frame
	var on := await _time(300)
	print("FRAME relit median=%.3f min=%.3f max=%.3f p95=%.3f ms" % [on["median"], on["min"], on["max"], on["p95"]])
	_ok("T: relit static p95 <= 16.7 ms", float(on["p95"]) <= 16.7, "p95 %.3f" % on["p95"])
	v.follow_map_light()
	await _frames(4)
	_done.append("t")

func _leg_m() -> void:
	var q = _q()
	var wg: Object = app.bridge.get("world_gen")
	_aim_top(_peak, _fit_span / 16)
	await _settle()
	var baked := await _shot3d("m_baked.png")
	var rows: Array = wg.get_layer_stack()
	var hidden: Array = []
	for r in rows:
		var d: Dictionary = (r as Dictionary).duplicate()
		if String(d["id"]) == "hillshade":
			d["visible"] = false
		hidden.append(d)
	_ok("M: the engine takes the stack with the hillshade hidden", int(wg.set_layer_stack(hidden)) == 3)
	v.world_changed()
	await _settle()
	var albedo := await _shot3d("m_albedo.png")
	q.debug_levels = 4
	q._mat.set_shader_parameter("sun_3d", q._mat.get_shader_parameter("sun_map"))
	await _frames(6)
	var lit := await _shot3d("m_albedo_lit.png")
	q.debug_levels = 0
	wg.set_layer_stack(rows)
	v.world_changed()
	await _settle()
	var restored := await _shot3d("")
	var land := func(x: int, y: int) -> bool:
		return absf(_lstar(baked.get_pixel(x, y)) - _lstar(albedo.get_pixel(x, y))) > 0.5
	var ctl := _dl(baked, albedo, func(_x, _y): return true)
	_ok("M: the hillshade-hidden tiles reached the 3D view (positive control: albedo differs from baked)", int(ctl["n"]) > 0 and float(ctl["mean"]) > 1.0, "mean %.2f" % float(ctl.get("mean", 0.0)))
	var r := _dl(baked, lit, land)
	print("M: shade-free drape x the 3D light at the map's sun vs the baked drape, land pixels: n %d mean |dL*| %.2f p99 %.2f (B1's bar: mean <= 1.0, p99 <= 4.0)" % [int(r.get("n", 0)), float(r.get("mean", -1.0)), float(r.get("p99", -1.0))])
	var dr := _diff(baked, restored)
	_ok("M: restoring the stack gives the baked drape back", int(dr["max"]) <= 1, "max %d" % dr["max"])
	_done.append("m")

# -- input ------------------------------------------------------------------------

func _press(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		Input.parse_input_event(t)
	var m := InputEventMouseButton.new()
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = true
	m.position = p
	m.global_position = p
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	Input.parse_input_event(m)
	await _frames(2)

func _move(p: Vector2, from: Vector2) -> void:
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		Input.parse_input_event(d)
	var m := InputEventMouseMotion.new()
	m.position = p
	m.global_position = p
	m.relative = p - from
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	Input.parse_input_event(m)
	await _frames(2)

func _release(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		Input.parse_input_event(t)
	var m := InputEventMouseButton.new()
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = false
	m.position = p
	m.global_position = p
	Input.parse_input_event(m)
	await _frames(3)
