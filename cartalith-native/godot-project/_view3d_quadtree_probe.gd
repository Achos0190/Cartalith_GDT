extends Node
## **3D-3 acceptance probe** (`3D_VIEWPORT_SCOPE.md` §5, "3D-3 · Standard
## geometry: quadtree, `L_3d` levels, layer arrays, culling"; bars §5.1).
## What it protects, one leg per line of the milestone and its bars:
##
## - **A. Entry and structure.** `Window ▸ 3D view` at a forced Standard (or
##   Full) tier draws the quadtree, not Basic's patch; the patch is the tier's
##   row (literal triangle counts); 2D's LOD tiles are parked while 3D shows
##   (§3.12); the card names the tiles and levels.
## - **B. B1, 2D/3D agreement, and B6, zoom gains detail.** At 2D zooms x4,
##   x16 and x64 (overlays hidden) the 2D frame is captured; the 3D view, top-
##   down orthographic at the same centre and scale, is captured over the same
##   pixels. Mean |dL*| <= 1.0 and p99 <= 4.0; the level index per pixel (the
##   debug view's mode 2) equals 2D's `round(L)` on >= 99.9 %; the 3D frame's
##   detail (mean luminance step) is >= 2D's at each zoom; the deepest drawn
##   level rises with the zoom. Where the 3D view leaves out the added fine
##   relief (F20) 2D is drawn without it too (`_bare_ground`). At x4 and x16 the water ink of the 2D frame,
##   thin streams included, is in the 3D frame (`_rivers_missing`: no average above sees one stream missing).
## - **C. B2, no cracks.** The background is magenta; a scripted descent with
##   a yaw sweep through level changes counts magenta pixels with terrain above
##   them in the same column (a hole), every frame: 0.
## - **D. B3, no pops.** A slow dolly in: the mean absolute frame-to-frame
##   change T_i of every frame on which the drawn set changed is <= 1.5 x the
##   median of the ten frames around it. **Not** LOD-D0's depth-reprojected
##   T_i: the camera moves slowly enough that unreprojected frames differ
##   little, and that is said wherever this number is quoted. Then a dolly from x4 to x64 at the steepest low slope: the
##   height the camera turns about never steps by more than `PIVOT_STEP_MAX_M` in a frame. Then `_entry_and_jump`: over the
##   deepest valley the camera ends at the distance and pitch it was asked for.
## - **E. B4, the ground clamp,** on the quadtree's surface: a low orbit past
##   the highest ground, every frame above an independent bilinear sample of
##   the drawn node's vertex grid.
## - **F. Standard's (or Full's) frame and memory bars.** Static, orbiting and
##   zooming through level changes, 300 frames each after warm-up, vsync off:
##   median, min..max, p95 (bar p95 <= 16.7 ms desktop, 33 ms phone). Video
##   memory in 3D minus 2D's steady state <= the tier's §3.12 figure + 10 %. 2D's steady state is read in the same
##   session state as 3D's, with the 3D view dropped and re-entered around it (`_drop_3d`, `_baseline_2d`): see `_mem_2d`.
## - **G. Controls with real input** (`Input.parse_input_event`): desktop wheel
##   and right drag; touch one-finger pan and two-finger pinch. The navpad's
##   −, + and ⌖ in 3D are `_view3d_terrain_probe.gd` leg G's (the camera is
##   shared, so the tier does not change them).
## - Touch here is a composition (`--force-touch`) on this OS: the tier row is
##   chosen by `View3DGate.phone_class(OS.get_name())`, so the phone's Standard
##   row (33², 64 layers) runs only on an Android device.
## - **K. A dock moves.** The docks (the phone's sheet) are closed with the shell's own control at a top-down x16: the ground
##   they covered or took from the view is at 2D's level once settled, and so is the view after a finger or a drag pans it;
##   the quadtree holds `View3DGate.layers_for`'s layers for the size the view has then.
## - **H. Leaving 3D** gives back 2D's frame byte-identical once its parked
##   tiles have rebuilt.
##
## MUST run windowed; refuses headless with exit 2.
##
##   godot --path . --resolution 1600x900 _view3d_quadtree_probe.tscn -- --out DIR
##   godot --path . --resolution 1080x2340 _view3d_quadtree_probe.tscn -- --force-touch --out DIR
##
## Flags (an unknown one aborts with exit 2): `--out DIR` (required),
## `--force-touch`, `--grid WxH` (default 512x384), `--seed N` (default 483920),
## `--tier standard|full` (default standard), `--timing-only` (legs A and F),
## `--legs LETTERS` (run only those legs after A, e.g. `--legs bcd`; for the
## mutant runs).
## Result line: `RESULT checks=N fail=M`. Exit 0 all held, 1 a check failed,
## 2 could not run.
const Kit := preload("res://_probe_kit.gd")

const ARGS: Array[String] = ["--out", "--force-touch", "--grid", "--seed", "--tier", "--timing-only", "--legs", "--density"]
const View3DGate := preload("res://shell/view3d_gate.gd")
const View3D := preload("res://shell/view3d.gd")
const View3DCamera := preload("res://shell/view3d_camera.gd")
const Util := preload("res://_view3d_probe_util.gd")
## Triangles per patch by tier row, literals: 2(n-1)^2 surface + 8(n-1) skirt.
const PATCH_TRIS := {"standard_phone": 2304, "standard_desktop": 8704, "full": 33792}
## §3.12's GPU tile memory per row (MB, decimal), the memory bar's base.
const TIER_MB := {"standard_phone": 34.0, "standard_desktop": 136.0, "full": 272.0}

var app: Node
var vp: ViewportHost
var v: View3D
var _out := ""
var _checks := 0
var _fail := 0
var _touch := false
var _grid := Vector2i(512, 384)
var _seed := 483920
var _tier := View3DGate.TIER_STANDARD
var _timing_only := false
## The legs to run after A (`--legs`); every leg when empty.
var _legs := ""

func _ok(name: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fail += 1
	print("%s  %s  %s" % ["PASS" if cond else "FAIL", name, detail])

func _parse() -> bool:
	var a := OS.get_cmdline_user_args()
	var i := 0
	while i < a.size():
		match a[i]:
			"--out":
				_out = a[i + 1] if i + 1 < a.size() else ""
				i += 1
			"--force-touch":
				_touch = true
			"--grid":
				var p := (a[i + 1] if i + 1 < a.size() else "").split("x")
				if p.size() != 2:
					print("RESULT could not run: --grid wants WxH")
					return false
				_grid = Vector2i(int(p[0]), int(p[1]))
				i += 1
			"--seed":
				_seed = int(a[i + 1]) if i + 1 < a.size() else _seed
				i += 1
			"--tier":
				var t := a[i + 1] if i + 1 < a.size() else ""
				if t == "full":
					_tier = View3DGate.TIER_FULL
				elif t != "standard":
					print("RESULT could not run: --tier wants standard or full")
					return false
				i += 1
			"--timing-only":
				_timing_only = true
			"--density":
				i += 1   ## The shell reads it (`DccShell._density`): 1700x1000 is a tablet at 1.0 and a landscape phone without it.
			"--legs":
				_legs = a[i + 1] if i + 1 < a.size() else ""
				if _legs == "":
					print("RESULT could not run: --legs wants letters")
					return false
				i += 1
			_:
				print("RESULT could not run: unknown argument %s -- accepted: %s" % [a[i], ", ".join(ARGS)])
				return false
		i += 1
	return _out != ""

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("RESULT could not run: headless has no rasteriser")
		get_tree().quit(2)
		return
	if not _parse():
		print("RESULT could not run: need --out DIR")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(_tier)
	DccSettings.clear_view3d_exaggeration()
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(0.8).timeout
	vp = app.viewport
	var t0 := Time.get_ticks_msec()
	app.bridge.generate({"seed": _seed, "width_km": 1200.0, "grid_w": _grid.x, "grid_h": _grid.y,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	print("WORLD seed=%d grid=%dx%d generate_ms=%d" % [_seed, _grid.x, _grid.y, Time.get_ticks_msec() - t0])
	await get_tree().create_timer(0.6).timeout
	app.open_project_dialog.hide()
	await _frames(10)
	await Util.wait_no_coach(self, app)
	await _park_pointer()
	## The first 2D read, before 3D is ever entered: it records the render buffers of an app that has not used 3D
	## (`_buf_fresh`, for leg F's own baseline later) and leaves 2D's x16 tiles built, as the legs before F were measured with
	## (B2's skirt share on the phone form read 0.00128 and 0.00142 without this pass and 0.00056 with it, bar 0.0010).
	if _run("f"):
		await _baseline_2d()
	var ok := await _leg_a()
	if ok:
		if not _timing_only:
			if _run("b"):
				await _leg_b()
			if _run("c"):
				await _leg_c()
			if _run("d"):
				await _leg_d()
			if _run("e"):
				await _leg_e()
			if _run("k"):
				await _leg_k()
			if _run("g"):
				await _leg_g()
		if _run("f"):
			await _leg_f()
		if _run("h"):
			await _leg_h()
	_ok("no wait for the quadtree to settle timed out", _settle_timeouts == 0, "%d timeouts" % _settle_timeouts)
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(-1)
	DccSettings.clear_view3d_exaggeration()
	print("RESULT checks=%d fail=%d" % [_checks, _fail])
	get_tree().quit(1 if _fail > 0 else 0)

# -- helpers --------------------------------------------------------------------

func _run(leg: String) -> bool:
	return _legs == "" or _legs.contains(leg)

func _frames(n: int) -> void:
	for i in n:
		await RenderingServer.frame_post_draw

func _shot(name: String) -> Image:
	await _frames(3)
	if name != "":
		await Kit.steady(app)
	var img := get_viewport().get_texture().get_image()
	if name != "":
		img.save_png(_out.path_join(name))
	return img

## The 3D SubViewport's own frame (no card, no navpad), saved when named.
func _shot3d(name: String) -> Image:
	await _frames(3)
	var img := v.subviewport().get_texture().get_image()
	if name != "":
		img.save_png(_out.path_join(name))
	return img

func _crop(img: Image, r: Rect2) -> Image:
	var ri := Rect2i(r).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	return img.get_region(ri)

func _rect2d() -> Rect2:
	var ins: Dictionary = vp._safe_insets
	return vp.get_global_rect().grow_individual(-float(ins.get("left", 0.0)), -float(ins.get("top", 0.0)),
		-float(ins.get("right", 0.0)), -float(ins.get("bottom", 0.0))) * get_viewport().get_final_transform()

func _park_pointer() -> void:
	if not _touch:
		var at := Vector2(4.0, get_viewport().get_visible_rect().size.y - 4.0) * get_viewport().get_final_transform().x.x
		_motion(at, Vector2.ZERO, 0)
		await _frames(4)

func _q():
	return v.quadtree()

## Waits that ran out (`_settle`), each printed as it happens and failed once at the end (`_ready`): a frame taken after a
## timed-out wait shows tiles still arriving, which reads as the app's fault (B6 x64's 0.154 and B2's skirt share on a loaded
## PC, 2026-12-20) and must never pass unseen.
var _settle_timeouts := 0

## Counts and prints one wait that ran out. **Every wait in this probe that can time out goes through here** (`_settle`,
## `_settle_2d`, `_await_placed`, the 3D view's `busy()` wait in `_enter_3d`): they used to fall through silently, so a
## frame taken after one of them showed tiles still arriving and read as the app's fault (the verifier's reading of B6 x64's
## one-off 0.154, 2026-12-20, on `612c5203`). All feed the one end-of-run check in `_ready`.
func _wait_timed_out(what: String, limit_s: float, detail := "") -> void:
	_settle_timeouts += 1
	print("WAIT TIMEOUT %s after %.0f s%s" % [what, limit_s, (" (" + detail + ")") if detail != "" else ""])

## Waits until the quadtree has drawn something and nothing it asked for is
## outstanding, for `quiet` frames running. A timeout is counted and printed, never silent (`_settle_timeouts`).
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
	_wait_timed_out("_settle", limit_s, "drawn %d, asked %d" % [_q().drawn_count if _q() != null else -1, _q()._asked.size() if _q() != null else -1])
	return false

## Waits until the 3D view has placed its own entry pose (it does so once the
## root tile lands), so a pose the probe sets afterwards is not overwritten.
func _await_placed(limit_s := 60.0) -> void:
	var t0 := Time.get_ticks_msec()
	var placed := false
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		await get_tree().process_frame
		if _q() != null and _q().world_known() and not v._place_pending and not v._frame_world_pending:
			placed = true
			break
	if not placed:
		_wait_timed_out("_await_placed", limit_s)
	await get_tree().process_frame

## Waits until 2D's deep-zoom tiles have all landed.
func _settle_2d(limit_s := 60.0) -> void:
	var t0 := Time.get_ticks_msec()
	await _frames(4)
	var landed := false
	while Time.get_ticks_msec() - t0 < limit_s * 1000.0:
		if vp.lod_pending() == 0:
			landed = true
			break
		await get_tree().process_frame
	if not landed:
		_wait_timed_out("_settle_2d", limit_s, "%d tiles pending" % vp.lod_pending())
	await _frames(8)

## Mean absolute luminance step between neighbours, 0..255: LOD-D0's detail
## per pixel.
func _detail(c: Image) -> float:
	var w := c.get_width()
	var h := c.get_height()
	var s := 0.0
	var n := 0
	for y in range(0, h - 1, 2):
		for x in range(0, w - 1, 2):
			var l := c.get_pixel(x, y).get_luminance()
			s += absf(l - c.get_pixel(x + 1, y).get_luminance()) + absf(l - c.get_pixel(x, y + 1).get_luminance())
			n += 2
	return s / maxf(n, 1) * 255.0

static func _lstar(c: Color) -> float:
	var lin := func(u: float) -> float: return u / 12.92 if u <= 0.04045 else pow((u + 0.055) / 1.055, 2.4)
	var y: float = 0.2126 * lin.call(c.r) + 0.7152 * lin.call(c.g) + 0.0722 * lin.call(c.b)
	var f := pow(y, 1.0 / 3.0) if y > 0.008856 else 7.787 * y + 16.0 / 116.0
	return 116.0 * f - 16.0

## The highest point of the root's relief, as a sample position (cells).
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

## A land cell near the world's centre (relief above sea + 0.05).
func _land_cell() -> Vector2:
	var img: Image = _q()._ref_img
	var sea: float = _q()._sea
	var best := INF
	var at := Vector2i(img.get_width() / 2, img.get_height() / 2)
	for y in range(0, img.get_height(), 2):
		for x in range(0, img.get_width(), 2):
			if img.get_pixel(x, y).r > sea + 0.05:
				var d := Vector2(x - img.get_width() / 2, y - img.get_height() / 2).length()
				if d < best:
					best = d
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

func _time(n: int, each: Callable) -> Dictionary:
	var ts := PackedFloat64Array()
	var last := Time.get_ticks_usec()
	for i in n:
		each.call(i)
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		ts.append((now - last) / 1000.0)
		last = now
	ts.sort()
	return {"frames": n, "median": ts[n / 2], "min": ts[0], "max": ts[n - 1], "p95": ts[mini(n - 1, int(n * 0.95))]}

func _mouse(pos: Vector2, button: int, pressed: bool) -> void:
	var e := InputEventMouseButton.new()
	e.position = pos
	e.global_position = pos
	e.button_index = button
	e.pressed = pressed
	Input.parse_input_event(e)

func _motion(pos: Vector2, rel: Vector2, mask: int) -> void:
	var e := InputEventMouseMotion.new()
	e.position = pos
	e.global_position = pos
	e.relative = rel
	e.button_mask = mask
	Input.parse_input_event(e)

func _touch_ev(idx: int, pos: Vector2, pressed: bool) -> void:
	var e := InputEventScreenTouch.new()
	e.index = idx
	e.position = pos
	e.pressed = pressed
	Input.parse_input_event(e)

func _drag_ev(idx: int, pos: Vector2, rel: Vector2) -> void:
	var e := InputEventScreenDrag.new()
	e.index = idx
	e.position = pos
	e.relative = rel
	Input.parse_input_event(e)

## Opens 3D through `Window ▸ 3D view` (the gate runs on the first entry).
func _enter() -> bool:
	var win: PopupMenu = null
	for ch in app.menu_bar_row.get_children():
		if ch is MenuButton:
			var p := (ch as MenuButton).get_popup()
			if _find_id(p, DccMenus.ID_WIN_VIEW_3D) != null:
				win = _find_id(p, DccMenus.ID_WIN_VIEW_3D)
	if win == null:
		return false
	win.id_pressed.emit(DccMenus.ID_WIN_VIEW_3D)
	v = vp.view3d()
	# The view renders only on a change now (`View3D._render_policy`); this probe writes shader parameters or the camera behind the view's back and reads the frame, so it asks for every frame (`render_always`, the seam made for exactly this).
	if v != null:
		v.render_always = true
	var t0 := Time.get_ticks_msec()
	while v != null and v.busy() and Time.get_ticks_msec() - t0 < 120000:
		await get_tree().process_frame
	if v != null and v.busy():
		_wait_timed_out("busy()", 120.0)
	return v != null

func _find_id(p: PopupMenu, id: int) -> PopupMenu:
	if p.get_item_index(id) >= 0:
		return p
	for c in p.get_children(true):
		if c is PopupMenu:
			var f := _find_id(c as PopupMenu, id)
			if f != null:
				return f
	return null

# -- legs -----------------------------------------------------------------------

var _fit_span := 0.0
var _skirt_share := 0.0
## The B2 skirt check's limit: a fraction of sampled pixels painted as skirt
## over the descent. A labelled judgement, about 9x what seed 483920 measured
## (0.00011, 2026-11-13), so a level boundary the skirts are papering over
## at scale fails it. It does NOT see the (since dropped, Ruling IC) position morph: that measured 0.00012
## (mutant m8), because with low-passed geometry its visible share is
## about 125 pixels in 11 million on this path.
const SKIRT_SHARE_MAX := 0.001
## Video memory (bytes) with 2D at x16 and its tiles settled and **no 3D view in the tree**; -1.0 until `_baseline_2d` has run.
## Leg F reads it again just before it enters 3D (`_ready` reads it first, see there), so what F compares is the last read.
## The old value is the "no value" the check must never read: F fails when this is still -1.0 rather than comparing against it.
##
## **Why F re-reads it with the 3D view dropped (`_drop_3d`) and does not keep `_ready`'s read.** Two things moved the
## difference, and the second is why a baseline taken at the start of the run is not enough (2026-12-19/20):
## 1. 3D's tile arrays stay allocated after `vp.set_3d(false)` (the app keeps the View3D node for the session, by design), so a
##    "2D steady state" read after A's entry already holds them: `3D above 2D` read -15 to -5 MB and could not fail.
## 2. `RENDER_TEXTURE_MEM_USED` also counts the text server's glyph atlas, which grows whenever the UI first draws a new
##    glyph or font size and is never given back (a probe of 20 new label sizes grew it 12.4 MB and kept it after the labels
##    were freed). Legs B-K draw more text than A alone, and a full run read 12.5 MB more in 3D than leg F alone (textures 192.6
##    vs 180.1 MB, 3D above 2D 151-153 MB against the bar's 149.6 MB; bisected: no one leg alone, K adds 4.1 MB, the rest
##    appears only when the legs run together; no node, no texture reachable from the tree, no object the app holds; the step
##    came with tile landing at x16, one 4.2 MB step at a time). That is Godot's cache, not a texture the app keeps, and not
##    3D's: it is in 2D's read as well, so only a 2D read taken in the same state cancels it.
var _mem_2d := -1.0
## Render-buffer memory (bytes) of the app before 3D was ever entered; -1.0 until the first `_baseline_2d`, in `_ready`. **Why:** after the first 3D
## use the engine keeps about 8 to 11 MB of render buffers (3D renderer pools: 13.0 MB fresh, 23.6 after the 3D view was freed, on
## the desktop form, 2026-12-20) whether or not a 3D view exists. They are a cost of using 3D, so `_baseline_2d` takes the growth
## over this figure out of the 2D baseline, and the check reads as strictly as it did against a never-entered baseline
## (F alone read 135 to 141 MB that way and 129 to 134 MB without this term).
var _buf_fresh := -1.0

## 2D at x16 about the world's centre, tiles settled: the baseline for leg F's `3D above 2D`. F calls it with no 3D view in the
## tree (`_drop_3d`), so it holds 2D's own memory and whatever the text server has cached by now, and no 3D layer.
## **Labelled judgement:** the world's centre, not leg F's land cell (`_land_cell` reads the quadtree, which `_drop_3d` has
## just freed); the deep-zoom tiles are fixed-size textures laid over the view, so their memory does not depend on the ground.
func _baseline_2d() -> void:
	await _set_2d(Vector2(_grid) * 0.5, 16.0)
	await _frames(20)
	var buf := Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED)
	if _buf_fresh < 0.0:
		## The first call, before any 3D: nothing to take out.
		_buf_fresh = buf
	_mem_2d = Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) - maxf(buf - _buf_fresh, 0.0)
	print("MEMORY 2D baseline, no 3D view: %.1f MB (video %.1f, textures %.1f, buffers %.1f, %.1f before 3D was entered), %d tiles live, window %s" % [_mem_2d / 1e6,
		Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1e6, Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED) / 1e6, buf / 1e6, _buf_fresh / 1e6,
		vp._lod_tiles.size(), str(get_viewport().get_visible_rect().size)])
	vp._reset_view_2d()
	await _frames(4)

## Back to the app as it stands before 3D is first entered: 2D showing and the View3D node freed with its tile arrays. The
## app never frees it (re-entry reuses the arrays), so the probe does, through `ViewportHost._view3d`: the one private it must
## reach, and what `ensure_view3d` rebuilds on the next entry. Returns the video memory (bytes) freed, which leg F bars: a
## drop that frees nothing leaves the arrays in the baseline, the first mistake `_mem_2d` names.
func _drop_3d() -> float:
	vp.set_3d(false)
	await _frames(20)
	var hidden := Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)
	var old := vp.view3d()
	vp._view3d = null
	v = null
	old.queue_free()
	await _frames(20)
	var gone := hidden - Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)
	print("MEMORY 3D view dropped: %.1f MB freed (textures %.1f, buffers %.1f MB left)" % [gone / 1e6,
		Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED) / 1e6, Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED) / 1e6])
	return gone

func _leg_a() -> bool:
	if not await _enter():
		_ok("A: Window ▸ 3D view opens the 3D view", false)
		return false
	_ok("A: the forced tier is in force", v.tier() == _tier, "tier %s" % View3DGate.TIER_NAMES[v.tier()])
	var settled := await _settle()
	var q = _q()
	_ok("A: the quadtree draws", settled and q != null and q.drawn_count > 0, "" if q == null else "%d nodes, levels %d..%d, reason '%s'" % [q.drawn_count, q.level_min, q.level_max, q.reason])
	if q == null:
		return false
	_ok("A: Basic's patch is not drawn under it", not v.terrain()._win_mi.visible and not v.terrain()._back_mi.visible)
	var key: String = q.tier_key()
	var tris := int(q._mm.mesh.get_faces().size() / 3)
	_ok("A: the patch is the tier's row (%s)" % key, tris == int(PATCH_TRIS[key]), "%d triangles per patch" % tris)
	_ok("A: 2D's LOD tiles are parked while 3D shows (§3.12)", vp._lod_tiles.is_empty() and vp._lod_cache.is_empty(), "%d live, %d cached" % [vp._lod_tiles.size(), vp._lod_cache.size()])
	## And stay parked when 2D is asked to update while 3D shows (a resize or a
	## repaint reaches `_update_lod()`; called here as that stand-in). Freeing
	## the tiles on entry alone passed the check above with the park flag
	## mutated off (2026-11-13 mutant m3).
	vp._reset_view_2d()
	vp._zoom_at(vp.size * 0.5, 16.0)
	vp._update_lod()
	await _frames(20)
	_ok("A: a 2D update while 3D shows builds no 2D tile", vp._lod_tiles.is_empty() and vp.lod_pending() == 0, "%d live, %d pending" % [vp._lod_tiles.size(), vp.lod_pending()])
	vp._reset_view_2d()
	_ok("A: the card names the tiles and levels", v._info.text.find("tiles at level") >= 0, v._info.text)
	var c: View3DCamera = v.camera_state()
	_fit_span = maxf(c.world_h_m, c.world_w_m / (float(v.subviewport().size.x) / v.subviewport().size.y))
	await _shot("a_entry.png")
	return settled

## Sets 2D to `zoom` x fit about `cell`, zooming in by steps of 1.25 as a user
## does, and waits for its tiles. Not one jump: 2D blends its first LOD level
## with the base raster until the camera first changes level
## (`ViewportHost._lod_parents_due`, LOD-D3's entry band), so a jump straight
## to x4 compared 3D's parent-tile blend with 2D's base-raster one (measured
## 2026-11-12: x4 p99 |dL*| 5.2 over all pixels, 0.55 where no partner shows).
func _set_2d(cell: Vector2, zoom: float) -> void:
	vp._reset_view_2d()
	await _frames(2)
	vp.move_view_to(cell.x, cell.y)
	var z := 1.0
	while z < zoom:
		var f := minf(1.25, zoom / z)
		vp._zoom_at(vp.size * 0.5, f)
		vp.move_view_to(cell.x, cell.y)
		z *= f
		await _frames(2)
	await _settle_2d()

## The fit scale of the 950 x 734 px desktop map (950 px over 512 cells), where B6's floors were measured: B6 compares at
## `k` times this on every form. A form's own "x64" is another ground scale (54 to 166 px per cell against 119), and F20
## leaves 3D less of 2D's detail the closer the ground, so the floor would judge the window's shape.
##
## **What B6 asks where F20 has faded the added relief** (Ruling LC, 2026-12-27: "3D up close: No, turn them off"). Until then
## it asked for 0.4 of the 2D picture's detail; but the 2D picture carries the added bumps and 3D is told not to, so that bar
## can only be met by bringing them back. What must still hold is that 3D shows the ground itself: the same view is drawn in
## 2D with the bumps taken out (`_bare_ground`), and against that picture the 3D frame, drawn without its own snow tone,
## - has no less detail (`B6_BARE_MIN`);
## - has no block of 32 x 32 px in one colour where the ground shows something, with the added bumps and without them (at x4
##   three quarters of them are still there): a tile that is missing or flat;
## - is the same picture, by B1's own bars, once no added bump is left on any level it draws (level 7).
const B6_PX_PER_CELL := 950.0 / 512.0
## The same 0.98 as where nothing is faded: the two pictures are the same ground.
const B6_BARE_MIN := 0.98
## A block (or a frame) shows something from `B6_BLOCK_SEEN` of detail (`_detail`, 0..255), and is one colour, with a step of
## one grey level here and there, under `B6_BLOCK_BLANK`. Labelled judgements.
const B6_BLOCK_SEEN := 0.5
const B6_BLOCK_BLANK := 0.1

## The same chrome-free ground in 2D and in 3D, `zoom` x the 2D fit, with map cell `at` in its middle: `{two, three}` (the
## crops), `crop` (window px), `in3d` (the same rectangle in the 3D view's px) and `expect` (`view_for_3d()`). Leaves 3D
## showing and settled. The middle of the host is under the 3D card on the landscape phone (2026-12-15), so it is the
## middle of the largest rectangle no chrome touches in either mode that is aimed and cropped.
func _pair(at: Vector2, zoom: float, chrome3d: Array[Rect2], tag: String) -> Dictionary:
	var r := await _two(at, zoom, chrome3d, tag)
	var f := get_viewport().get_final_transform().x.x
	var crop: Rect2 = r["crop"]
	var expect: Dictionary = r["expect"]
	vp.set_3d(true)
	await _await_placed()
	v.camera_state().enter_from_2d(expect["centre"], float(expect["px_per_cell"]), float(v.subviewport().size.y), false)
	v._refresh()
	await _settle()
	r["in3d"] = Rect2(crop.position - v.get_global_rect().position * f, crop.size)
	r["three"] = _crop(await _shot3d("b_3d_%s.png" % tag), r["in3d"])
	r["three"].save_png(_out.path_join("b_crop_3d_%s.png" % tag))
	## The same frame without the 3D view's own snow tone (`snow_shoulder`, held by `_view3d_light_probe.gd` leg N), the one
	## thing it draws that the 2D map does not.
	_q()._mat.set_shader_parameter("snow_shoulder", 0.0)
	r["plain"] = _crop(await _shot3d("b_3d_plain_%s.png" % tag), r["in3d"])
	_q()._apply_light()
	r["level_min"] = _q().level_min
	return r

## The 2D half of `_pair`: the map at `zoom` over `at`, cropped to what no chrome covers in either view.
func _two(at: Vector2, zoom: float, chrome3d: Array[Rect2], tag: String) -> Dictionary:
	v.set_debug_levels(0)
	vp.set_3d(false)
	vp.overlay.visible = false
	await _set_2d(at, zoom)
	var f := get_viewport().get_final_transform().x.x
	var clear := Util.clear_rect(vp, chrome3d + Util.chrome_rects(app, vp))
	vp.move_view_to(at.x, at.y, clear.get_center() - vp.get_global_rect().position)
	await _settle_2d()
	var crop := Rect2(clear.position * f, clear.size * f)
	var two := _crop(await _shot("b_2d_%s.png" % tag), crop)
	two.save_png(_out.path_join("b_crop_2d_%s.png" % tag))
	return {"two": two, "crop": crop, "expect": vp.view_for_3d()}

## Water-blue pixels of a 2D crop needed before their absence in 3D says anything, and the most that may be missing. The
## bar is a judgement over the measurement of 2026-12-28, seed 483920 at x4: 158 missing with the pixel's level alone
## choosing the river (desktop), 1 with the node's own rivers kept (`view3d_quadtree.gdshader`).
const RIVER_SEEN_MIN := 500
const RIVER_MISSING_MAX := 40

## `(x, y)`: the pixels of `a` (2D) with water ink (blue over red by more than 0.1, which rivers, lakes and sea have and
## ground does not), and how many of them have no such pixel within 2 px in `b` (3D, the same crop).
func _rivers_missing(a: Image, b: Image) -> Vector2i:
	var seen := 0
	var missing := 0
	for y in a.get_height():
		for x in a.get_width():
			var p := a.get_pixel(x, y)
			if p.b - p.r <= 0.1:
				continue
			seen += 1
			var found := false
			for dy in range(-2, 3):
				for dx in range(-2, 3):
					var q := b.get_pixel(clampi(x + dx, 0, b.get_width() - 1), clampi(y + dy, 0, b.get_height() - 1))
					if q.b - q.r > 0.1:
						found = true
						break
				if found:
					break
			if not found:
				missing += 1
	return Vector2i(seen, missing)

func _leg_b() -> void:
	## On the highest ground, so the frames carry relief and colour detail
	## (a first run centred on the land cell nearest the middle framed mostly
	## open sea at x16 and x64, which proves little about agreement).
	var land := _highest_cell() + Vector2(4.0, 4.0)
	var ef9: bool = vp._ef9_enabled()
	var prev_deep := -1
	var chrome3d := Util.chrome_rects(app, vp)
	var deep: Array = []
	for k in [4, 16, 64]:
		var pr := await _pair(land, float(k), chrome3d, "x%d" % k)
		var a: Image = pr["two"]
		var b: Image = pr["three"]
		var crop: Rect2 = pr["crop"]
		var expect: Dictionary = pr["expect"]
		## The detail and colour bars below are averages and do not see one thin stream missing.
		var river := _rivers_missing(a, b)
		if k == 4 or river.x >= RIVER_SEEN_MIN:
			_ok("B1 x%d: the 2D map's water, thin streams included, is in 3D" % k, river.x >= RIVER_SEEN_MIN and river.y <= RIVER_MISSING_MAX,
				"%d of %d water-blue px in 2D have none within 2 px in 3D (bar %d)" % [river.y, river.x, RIVER_MISSING_MAX])
		_ok("B x%d: a chrome-free crop of at least 200 x 150 px" % k, crop.size.x >= 200.0 and crop.size.y >= 150.0, str(crop))
		var lam: float = vp._bridge.lod_continuous_level(float(expect["px_per_cell"]))
		var gain: float = vp._ef9_gain if ef9 else 0.0
		print("LAYERS x%d view %s cap %d resident %d needed %d drawn %d levels %d..%d" % [k, v.subviewport().size, _q().layer_cap(),
			_q().resident(), _layers_needed(), _q().drawn_count, _q().level_min, _q().level_max])
		var dl := PackedFloat32Array()
		var own := PackedFloat32Array()
		var boost_img: Image = null
		if gain > 0.0 and vp._bridge.lod_ef9_boost_texture() != null:
			boost_img = vp._bridge.lod_ef9_boost_texture().get_image()
		for y in range(0, a.get_height(), 2):
			for x in range(0, a.get_width(), 2):
				var d := absf(_lstar(a.get_pixel(x, y)) - _lstar(b.get_pixel(x, y)))
				dl.append(d)
				## 2D's own-level weight here: 1 means no blend partner (base map
				## in 2D's entry band, parent tile in 3D) contributes.
				var lf := lam + gain * _boost_at(boost_img, _cell_at(crop.position + Vector2(x, y) + Vector2(0.5, 0.5), expect))
				if smoothstep(0.0, 1.0, lf - floor(lf + 0.5) + 0.5) >= 0.999:
					own.append(d)
		dl.sort()
		var mean := 0.0
		for d in dl:
			mean += d
		mean /= maxf(dl.size(), 1)
		var p99 := dl[mini(dl.size() - 1, int(dl.size() * 0.99))]
		## F20 (owner, 2026-11-21): from level 4 the 3D relief tile carries fewer zoom-detail octaves than 2D's tile
		## (`lod_bridge::view3d_detail_scale`), so the colour agreement with 2D holds only where the drawn level's
		## scale is 1; deeper it is printed, not barred, and `_bare_ground` compares with 2D drawn without that detail.
		var faded := _detail_scale(_q().level_max) < 1.0
		if faded:
			print("B1 x%d colour agreement not barred (F20, level %d scale %.2f): mean %.3f, p99 %.3f" % [k, _q().level_max, _detail_scale(_q().level_max), mean, p99])
		else:
			_ok("B1 x%d: mean |dL*| <= 1.0" % k, mean <= 1.0, "mean %.3f, p99 %.3f, %d px" % [mean, p99, dl.size()])
			_ok("B1 x%d: p99 |dL*| <= 4.0" % k, p99 <= 4.0, "p99 %.3f" % p99)
		own.sort()
		var om := 0.0
		for d in own:
			om += d
		print("B1 x%d own-level pixels only (2D weight 1, no blend partner): %d px, mean %.3f, p99 %.3f" % [k, own.size(), om / maxf(own.size(), 1), own[mini(own.size() - 1, int(own.size() * 0.99))] if own.size() > 0 else -1.0])
		var q = _q()
		_ok("B6 x%d: the deepest drawn level rises with the zoom" % k, q.level_max > prev_deep, "levels %d..%d" % [q.level_min, q.level_max])
		prev_deep = q.level_max
		## The level index per pixel: debug mode 2 writes (j + 0.5) / 16.
		v.set_debug_levels(2)
		await _frames(4)
		var lv := _crop(await _shot3d("b_levels_x%d.png" % k), pr["in3d"])
		v.set_debug_levels(0)
		var agree := _level_agreement(lv, crop.position, expect, lam, gain)
		## A pixel whose L is within 0.01 of a half-integer is a rounding tie
		## between the GPU's float32 and this f64 reference (on a boost plateau,
		## b = 1, a whole region can sit on one); it is reported, not counted.
		var away := (agree.y - float(_miss.get("tie", 0))) / maxf(agree.y, 1.0)
		var fr_away := (agree.x * agree.y) / maxf(agree.y - float(_miss.get("tie", 0)), 1.0)
		_ok("B1 x%d: level index per pixel equals 2D's on >= 99.9 %% away from rounding ties" % k, fr_away >= 0.999,
			"%.4f away from ties (%.4f raw) of %d px, decode %s; misses %s" % [fr_away, agree.x, int(agree.y), "srgb" if agree.z > 0.5 else "linear", JSON.stringify(_miss)])
		print("B1 x%d level share away from ties %.4f" % [k, away])
		var z6: float = k * k * B6_PX_PER_CELL / float(expect["px_per_cell"])
		if absf(z6 / k - 1.0) > 0.01:
			pr = await _pair(land, z6, chrome3d, "b6_x%d" % k)
			a = pr["two"]
			b = pr["three"]
		var d2 := _detail(a)
		var d3 := _detail(b)
		if faded:
			print("B6 x%d: 3D detail %.3f, 2D with its added relief %.3f" % [k, d3, d2])
			deep.append({"tag": "x%d summit" % k, "at": land, "zoom": z6, "three": pr["plain"], "full": pr["two"], "crop": pr["crop"], "level_min": pr["level_min"]})
		else:
			_ok("B6 x%d: 3D detail >= 2D detail at the same px per cell" % k, d3 >= d2 * 0.98, "3D %.3f vs 2D %.3f" % [d3, d2])
	## The highest ground is snow, which the light drives to one white close up, so it has little to miss; the steepest low
	## ground has its rock and slopes.
	for d in deep.duplicate():
		var tag := String(d["tag"]).replace("summit", "slope")
		var pr := await _pair(_steep_low_cell(), d["zoom"], chrome3d, tag.replace(" ", "_"))
		deep.append({"tag": tag, "at": _steep_low_cell(), "zoom": d["zoom"], "three": pr["plain"], "full": pr["two"], "crop": pr["crop"], "level_min": pr["level_min"]})
	if not deep.is_empty():
		await _bare_ground(chrome3d, deep)
	vp.overlay.visible = true

## B6 where the added relief is faded (above `B6_PX_PER_CELL`): each view of `deep` once more in 2D, drawn without the added
## bumps and volcano furrows, against the 3D frame already taken. The strength is a millionth and not 0, because 0 hands the
## tiles to the reference's own detail law, another ground than the one 3D draws. The look is put back afterwards.
func _bare_ground(chrome3d: Array[Rect2], deep: Array) -> void:
	var wg: Object = app.bridge.get("world_gen")
	var was: Dictionary = wg.get_appearance()
	## 2D first, then the look, then the redraw: a tile drawn in between has no local contrast and reads one grey level off.
	vp.set_3d(false)
	await _settle_2d()
	wg.set_appearance({"zoom_detail_km": 1e-6, "edifice_furrows": 0.0})
	vp.refresh()
	for d in deep:
		var k: String = d["tag"]
		var r := await _two(d["at"], d["zoom"], chrome3d, "bare_" + k.replace(" ", "_"))
		var bare: Image = r["two"]
		var three: Image = d["three"]
		_ok("B6 %s: the two pictures cover the same pixels" % k, r["crop"] == d["crop"], "%s, %s" % [r["crop"], d["crop"]])
		var g := _detail(bare)
		var dt := _detail(three)
		## The summit at x64 is one white in both, with nothing to compare but the picture itself (below); a slope always shows something.
		if g >= B6_BLOCK_SEEN or k.ends_with("slope"):
			_ok("B6 %s: 3D shows the ground's own detail (>= %.2f of 2D without the added bumps)" % [k, B6_BARE_MIN], g >= B6_BLOCK_SEEN and dt >= g * B6_BARE_MIN, "3D %.3f vs %.3f" % [dt, g])
		var blank := 0
		var seen := 0
		for y in range(0, bare.get_height() - 31, 32):
			for x in range(0, bare.get_width() - 31, 32):
				var box := Rect2i(x, y, 32, 32)
				var gb := minf(_detail(bare.get_region(box)), _detail((d["full"] as Image).get_region(box)))
				if gb >= B6_BLOCK_SEEN:
					seen += 1
					var t3 := _detail(three.get_region(box))
					if t3 < B6_BLOCK_BLANK:
						blank += 1
						print("B6 %s: block %s has %.3f in 3D, %.3f in 2D" % [k, box.position, t3, gb])
		if _detail_scale(d["level_min"] - 1) == 0.0:   # the coarser level it blends with
			var dl := PackedFloat32Array()
			var sum := 0.0
			for y in range(0, bare.get_height(), 2):
				for x in range(0, bare.get_width(), 2):
					dl.append(absf(_lstar(bare.get_pixel(x, y)) - _lstar(three.get_pixel(x, y))))
					sum += dl[-1]
			dl.sort()
			var mean := sum / maxf(dl.size(), 1)
			var p99 := dl[int(dl.size() * 0.99)]
			_ok("B1 %s: 3D is the 2D map without the added bumps, mean |dL*| <= 1.0 and p99 <= 4.0" % k, mean <= 1.0 and p99 <= 4.0, "mean %.3f, p99 %.3f" % [mean, p99])
		_ok("B6 %s: no blank or missing piece of ground" % k, blank == 0 and (seen > 0 or not k.ends_with("slope")), "%d of %d blocks" % [blank, seen])
	wg.set_appearance({"zoom_detail_km": was["zoom_detail_km"], "edifice_furrows": was["edifice_furrows"]})
	vp.refresh()
	vp.set_3d(true)
	v.world_changed()
	await _settle()

## Layers the drawn set needs: the root and four kids for every split node, those outside the view included, because a split
## waits for all four.
func _layers_needed() -> int:
	var q = _q()
	var split := {}
	for d in q.drawn:
		var k: Vector3i = d
		while k.x > 0:
			k = Vector3i(k.x - 1, k.y >> 1, k.z >> 1)
			split[k] = true
	return 1 + 4 * split.size()

## Mirrors `lod_bridge::view3d_detail_scale` (literals 4 and 7, the smoothstep between): the factor on the 3D relief
## tile's zoom-detail law at pyramid level `z`. A GDScript copy because the function is not a `#[func]`.
static func _detail_scale(z: int) -> float:
	var t := clampf((float(z) - 4.0) / 3.0, 0.0, 1.0)
	return 1.0 - t * t * (3.0 - 2.0 * t)

## The map cell drawn at window px `p`. `view_for_3d()`'s `centre` is the cell at the HOST's middle.
func _cell_at(p: Vector2, expect: Dictionary) -> Vector2:
	return expect["centre"] + (p - vp.get_global_rect().get_center() * get_viewport().get_final_transform().x.x) / float(expect["px_per_cell"])

## The boost field at a map cell (`BoostField::sample`).
func _boost_at(img: Image, cell: Vector2) -> float:
	if img == null:
		return 0.0
	var u := Vector2((cell.x - 0.5) / (_grid.x - 1.0), (cell.y - 0.5) / (_grid.y - 1.0))
	var bn := img.get_width()
	var p := u * bn - Vector2(0.5, 0.5)
	var i0 := Vector2i(floor(p.x), floor(p.y))
	var f := p - Vector2(i0)
	var ax := clampi(i0.x, 0, bn - 1)
	var ay := clampi(i0.y, 0, bn - 1)
	var bx := clampi(i0.x + 1, 0, bn - 1)
	var by := clampi(i0.y + 1, 0, bn - 1)
	return clampf(lerpf(lerpf(img.get_pixel(ax, ay).r, img.get_pixel(bx, ay).r, f.x), lerpf(img.get_pixel(ax, by).r, img.get_pixel(bx, by).r, f.x), f.y), 0.0, 1.0)

## The last `_level_agreement()`'s misses: 3D coarser / finer than 2D, and how
## many of them sit within 0.01 level of a rounding boundary (a float tie).
var _miss := {}

## Fraction of pixels of `lv` (its top left at window px `at`) whose drawn level equals 2D's `round(L)` there:
## `L = lam + gain * b(x)` (`continuous_lod::effective_level`), b sampled from
## the boost texture as `BoostField::sample`. Returns (fraction, pixels,
## 1 = sRGB decode).
func _level_agreement(lv: Image, at: Vector2, expect: Dictionary, lam: float, gain: float) -> Vector3:
	var boost: Image = null
	var bn := 0
	if gain > 0.0:
		var bt: Texture2D = vp._bridge.lod_ef9_boost_texture()
		if bt != null:
			boost = bt.get_image()
			bn = boost.get_width()
	var zcap: int = _q().max_level()
	var gw := float(_grid.x)
	var gh := float(_grid.y)
	var tables := [[], []]
	for j in 16:
		var lin := (j + 0.5) / 16.0
		tables[0].append(int(round(lin * 255.0)))
		tables[1].append(int(round(Color(lin, lin, lin).linear_to_srgb().r * 255.0)))
	var best := Vector3(-1, 0, 0)   ## Below any share, so a run where nothing agrees reports its own pixels and misses.
	for ti in 2:
		var n := 0
		var eq := 0
		var miss := {"coarser": 0, "finer": 0, "tie": 0}
		for y in range(0, lv.get_height(), 3):
			for x in range(0, lv.get_width(), 3):
				## Screen px -> cell coordinate -> sample -> index space.
				var cell := _cell_at(at + Vector2(x, y) + Vector2(0.5, 0.5), expect)
				var u := Vector2((cell.x - 0.5) / (gw - 1.0), (cell.y - 0.5) / (gh - 1.0))
				if u.x < 0.0 or u.y < 0.0 or u.x > 1.0 or u.y > 1.0:
					continue
				var b := 0.0
				if boost != null:
					var p := u * bn - Vector2(0.5, 0.5)
					var i0 := Vector2i(floor(p.x), floor(p.y))
					var f := p - Vector2(i0)
					var ax := clampi(i0.x, 0, bn - 1)
					var ay := clampi(i0.y, 0, bn - 1)
					var bx := clampi(i0.x + 1, 0, bn - 1)
					var by := clampi(i0.y + 1, 0, bn - 1)
					b = lerpf(lerpf(boost.get_pixel(ax, ay).r, boost.get_pixel(bx, ay).r, f.x), lerpf(boost.get_pixel(ax, by).r, boost.get_pixel(bx, by).r, f.x), f.y)
				var lfull := lam + gain * clampf(b, 0.0, 1.0)
				var want := clampi(int(floor(lfull + 0.5)), 0, zcap)
				var val := lv.get_pixel(x, y).r8
				var got := -1
				var bd := 999
				for j in 16:
					var dd := absi(val - int(tables[ti][j]))
					if dd < bd:
						bd = dd
						got = j
				n += 1
				if got == want:
					eq += 1
				else:
					miss["coarser" if got < want else "finer"] += 1
					if absf(lfull - floor(lfull) - 0.5) < 0.01:
						miss["tie"] += 1
		var fr := float(eq) / maxf(n, 1)
		if fr > best.x:
			best = Vector3(fr, n, ti)
			_miss = miss
	return best

## Counts holes: magenta pixels with terrain above them in the same column
## whose view ray meets sea level INSIDE the world rectangle. A heightfield
## seen from above has no background below its outline, so such a pixel is
## ground the camera sees through. The ray test is there because a view past
## the world's edge shows background below the edge legitimately (seed 24601's
## highest ground is near its edge; the first run counted 17 201 such pixels).
func _magenta_holes(img: Image) -> int:
	var cam: Camera3D = v.camera3d()
	var c: View3DCamera = v.camera_state()
	var pos := c.position()
	var n := 0
	for x in range(0, img.get_width(), 4):
		var seen := false
		for y in range(0, img.get_height(), 2):
			var col := img.get_pixel(x, y)
			var mag := col.r8 > 235 and col.g8 < 20 and col.b8 > 235
			if not mag:
				seen = true
			elif seen:
				var o := cam.project_ray_origin(Vector2(x + 0.5, y + 0.5))
				var d := cam.project_ray_normal(Vector2(x + 0.5, y + 0.5))
				if d.y >= -1e-6:
					continue
				## Camera-relative: sea level is y = -camera height.
				var t := (-float(pos[1]) - o.y) / d.y
				var gx := float(pos[0]) + o.x + d.x * t
				var gz := float(pos[2]) + o.z + d.z * t
				if gx > c.cell_m and gz > c.cell_m and gx < c.world_w_m - 2.0 * c.cell_m and gz < c.world_h_m - 2.0 * c.cell_m:
					n += 1
	return n

func _leg_c() -> void:
	var env: Environment = null
	for ch in v.subviewport().get_children():
		if ch is WorldEnvironment:
			env = (ch as WorldEnvironment).environment
	var bg := env.background_color
	env.background_color = Color(1, 0, 1)
	var peak := _highest_cell()
	var holes := 0
	var frames := 0
	var lv := {}
	for i in 48:
		var t := i / 47.0
		_aim(peak + Vector2(6.0, 6.0), _fit_span / pow(2.0, 1.0 + 6.0 * t), lerpf(60.0, 20.0, t), 360.0 * t)
		await _frames(2)
		var img := await _shot3d("c_path_%02d.png" % i if i % 12 == 0 else "")
		holes += _magenta_holes(img)
		frames += 1
		lv["%d-%d" % [_q().level_min, _q().level_max]] = true
	## The same path again with skirts painted green (debug mode 3): how much
	## skirt shows, i.e. how much gap between nodes the skirts are covering
	## (see `SKIRT_SHARE_MAX` for what it can and cannot see). **Each step settles first** (`_settle`): the path above runs
	## in real time, and on a loaded PC its frames catch a finer node drawn beside coarse neighbours that are still loading,
	## the skirt doing its job for a few frames and not a gap at rest (0.00142 against 0.00001 on the same tree, 2026-12-20).
	## The bar is for the gaps between nodes that stay.
	v.set_debug_levels(3)
	var green := 0
	var total := 0
	## The same count over the steps whose settle timed out, for the INFO line below: no bar, only the reading of how
	## much of the share came from frames the quadtree had not finished.
	var green_unsettled := 0
	var total_unsettled := 0
	var steps_unsettled := 0
	for i in 48:
		var t := i / 47.0
		_aim(peak + Vector2(6.0, 6.0), _fit_span / pow(2.0, 1.0 + 6.0 * t), lerpf(60.0, 20.0, t), 360.0 * t)
		await _frames(2)
		var settled := await _settle(30.0, 4)
		if not settled:
			steps_unsettled += 1
		var img := await _shot3d("c_skirt_%02d.png" % i if i % 24 == 0 else "")
		var d := img.get_data()
		for p in range(0, d.size(), 4 * 3):
			total += 1
			if not settled:
				total_unsettled += 1
			if d[p] < 10 and d[p + 1] > 245 and d[p + 2] < 10:
				green += 1
				if not settled:
					green_unsettled += 1
	v.set_debug_levels(0)
	print("INFO skirt share on the %d of 48 steps whose settle timed out: %s (%d of %d sampled pixels; no bar)" % [
		steps_unsettled, "-" if total_unsettled == 0 else "%.5f" % (float(green_unsettled) / float(total_unsettled)), green_unsettled, total_unsettled])
	_skirt_share = float(green) / maxf(total, 1)
	print("SKIRT share of sampled pixels over the path: %.5f (%d of %d)" % [_skirt_share, green, total])
	_ok("B2: skirt shows on at most %.4f of pixels (gaps the skirts cover)" % SKIRT_SHARE_MAX, _skirt_share <= SKIRT_SHARE_MAX, "%.5f" % _skirt_share)
	env.background_color = bg
	_ok("B2: no hole on any frame of a descent through level changes", holes == 0, "%d hole px over %d frames, level spans %s" % [holes, frames, str(lv.keys())])
	_ok("B2: the path crossed level changes", lv.size() >= 3, str(lv.keys()))

func _leg_d() -> void:
	var land := _land_cell()
	_aim(land, _fit_span / 3.0, 45.0)
	await _settle()
	var ts: Array = []
	var changed: Array = []
	var prev := await _shot3d("")
	var sig := [_q().drawn_count, _q().level_min, _q().level_max]
	var c: View3DCamera = v.camera_state()
	for i in 90:
		c.zoom(1.02)
		await _frames(2)
		var img := await _shot3d("")
		var d := 0.0
		var a := prev.get_data()
		var b := img.get_data()
		var n := 0
		for p in range(0, a.size(), 4 * 13):
			d += absi(a[p] - b[p]) + absi(a[p + 1] - b[p + 1]) + absi(a[p + 2] - b[p + 2])
			n += 3
		ts.append(d / maxf(n, 1))
		var s2 := [_q().drawn_count, _q().level_min, _q().level_max]
		changed.append(s2 != sig)
		sig = s2
		prev = img
	var pops := 0
	var events := 0
	for i in ts.size():
		if not changed[i]:
			continue
		events += 1
		var nb: Array = []
		for j in range(maxi(0, i - 5), mini(ts.size(), i + 6)):
			if j != i:
				nb.append(ts[j])
		nb.sort()
		var med: float = nb[nb.size() / 2]
		if float(ts[i]) > 1.5 * med:
			pops += 1
			print("POP frame %d T=%.3f neighbours median %.3f" % [i, ts[i], med])
	_ok("B3: no pop at a selection change (T_i <= 1.5 x neighbours, unreprojected)", pops == 0, "%d of %d change frames" % [pops, events])
	_ok("B3: the dolly changed the selection", events >= 3, "%d change frames" % events)
	## The camera's own part of a pop: where the ground is steep, the height it turns about must follow the drawn ground.
	_aim(_steep_low_cell(), _fit_span / 4.0, 35.0)
	await _settle()
	var last := c.pivot_y
	var step := 0.0
	for i in 140:
		c.zoom(1.02)
		await _frames(2)
		step = maxf(step, absf(c.pivot_y - last))
		last = c.pivot_y
	_ok("B3: on a steep slope the camera's aim never drops (at most %.0f m in one step of 2 %%)" % PIVOT_STEP_MAX_M, step <= PIVOT_STEP_MAX_M, "%.1f m" % step)
	await _entry_and_jump()

## **The camera stands where it was asked to**, over the deepest valley, where the ground's highest point nearby is far above
## its floor: entering 3D from 2D at zoom 512 ends at the entry pitch and at the distance that shows the ground 2D showed; and
## a jump to the closest distance at a pitch the walls allow ends there too, not looking straight down. The distances are
## worked out here from the view's height, not read back from the camera. MUTANTS: the camera tested against
## `_quad.surface_bound` while its aim stands on the drawn ground (the fault this was written for: 8 154 m); in
## `clamp_to_ground` a way back that does not ask whether it is clear, and none at all (the last two checks).
func _entry_and_jump() -> void:
	var c: View3DCamera = v.camera_state()
	var at := _deep_valley_cell()
	vp.set_3d(false)
	await _set_2d(at + Vector2(0.5, 0.5), 512.0)
	var ppc := float(vp.view_for_3d()["px_per_cell"])
	vp.set_3d(true)
	await _await_placed()
	await _frames(90)
	await _settle()
	var asked := maxf(float(v.subviewport().size.y) / ppc * c.cell_m, c.min_span_m) * 0.5 / tan(deg_to_rad(25.0))
	_ok("B4: entering 3D over the deepest valley ends at the distance and pitch asked for", absf(c.dist / asked - 1.0) < 0.01 and absf(rad_to_deg(c.pitch) - 55.0) < 0.5,
		"dist %.0f of %.0f m, pitch %.1f of 55" % [c.dist, asked, rad_to_deg(c.pitch)])
	_aim(at, _fit_span / 4.0, 35.0)
	await _settle()
	c.dist = c.min_dist()
	await _frames(90)
	await _settle()
	_ok("B4: a jump down to the valley floor ends there, at the pitch it had", absf(c.dist / c.min_dist() - 1.0) < 0.01 and absf(rad_to_deg(c.pitch) - 35.0) < 0.5,
		"dist %.0f of %.0f m, pitch %.1f of 35" % [c.dist, c.min_dist(), rad_to_deg(c.pitch)])
	## A slope behind the camera holds it up: it must rest there, not swing between the pitch asked for and the one allowed.
	_aim(_steep_low_cell(), 5000.0, 5.0, 90.0)
	await _frames(60)
	await _settle()
	await _frames(60)
	var lo := c.pitch
	var hi := c.pitch
	for i in 60:
		await get_tree().process_frame
		lo = minf(lo, c.pitch)
		hi = maxf(hi, c.pitch)
	_ok("B4: a camera held up by a slope rests", rad_to_deg(lo) > 6.0 and rad_to_deg(hi - lo) < 0.01, "pitch %.2f to %.2f for 5 asked" % [rad_to_deg(lo), rad_to_deg(hi)])
	## Turned away from that slope nothing holds it any more: it goes back to the pitch it was asked for.
	c.yaw = 0.0
	await _frames(90)
	await _settle()
	await _frames(30)
	_ok("B4: and goes back to the pitch asked for once the way is clear", absf(rad_to_deg(c.pitch) - 5.0) < 0.5, "pitch %.2f of 5" % rad_to_deg(c.pitch))

## The land point that lies deepest under the ground around it (8 points 4 to 6 samples off), in map cells, off the level-0
## relief.
func _deep_valley_cell() -> Vector2:
	var img: Image = _q()._ref_img
	var best := -1.0
	var at := Vector2i.ZERO
	for y in range(8, img.get_height() - 8, 2):
		for x in range(8, img.get_width() - 8, 2):
			var h := img.get_pixel(x, y).r
			var around := 0.0
			for d in [[6, 0], [-6, 0], [0, 6], [0, -6], [4, 4], [-4, 4], [4, -4], [-4, -4]]:
				around = maxf(around, img.get_pixel(x + d[0], y + d[1]).r)
			if h > _q()._sea and around - h > best:
				best = around - h
				at = Vector2i(x, y)
	return Vector2(at.x / float(img.get_width() - 1) * (_grid.x - 1), at.y / float(img.get_height() - 1) * (_grid.y - 1))

## The most the ground under the camera's aim may move in one step of leg D's second dolly, metres. A labelled judgement
## between the two measurements it separates (2026-12-27, seed 483920, desktop): under 10 m on every form with the aim on the drawn
## ground, 1 070 m with it on `surface_bound` (455 m on a like move, 268 m before the softer relief). MUTANT: `_ground_at` returning `_quad.surface_bound` in `view3d.gd`.
const PIVOT_STEP_MAX_M := 40.0

## The steepest ground among the low land (5 to 35 % of the way from the sea to the highest point), in map cells, read off the
## level-0 relief: where a step in the aim's height shows most, because the ground falls away on one side.
func _steep_low_cell() -> Vector2:
	var img: Image = _q()._ref_img
	var hi := 0.0
	for y in range(0, img.get_height(), 2):
		for x in range(0, img.get_width(), 2):
			hi = maxf(hi, img.get_pixel(x, y).r)
	var sea: float = _q()._sea
	var best := -1.0
	var at := Vector2i.ZERO
	for y in range(8, img.get_height() - 8, 2):
		for x in range(8, img.get_width() - 8, 2):
			var h := img.get_pixel(x, y).r
			if h < sea + 0.05 * (hi - sea) or h > sea + 0.35 * (hi - sea):
				continue
			var g := Vector2(img.get_pixel(x + 3, y).r - img.get_pixel(x - 3, y).r, img.get_pixel(x, y + 3).r - img.get_pixel(x, y - 3).r).length()
			if g > best:
				best = g
				at = Vector2i(x, y)
	return Vector2(at.x / float(img.get_width() - 1) * (_grid.x - 1), at.y / float(img.get_height() - 1) * (_grid.y - 1))

## An independent sample of the drawn surface under (x_m, z_m): bilinear in
## the deepest drawn node's vertex grid (not `surface_bound()`'s maximum).
func _point_surface(x_m: float, z_m: float) -> float:
	var q = _q()
	var cm: float = q._cell_m
	var sx: float = x_m / ((_grid.x - 1) * cm)
	var sz: float = z_m / ((_grid.y - 1) * cm)
	var best := -INF
	for key in q.drawn:
		var n := float(1 << key.x)
		var u: float = sx * n - key.y
		var w: float = sz * n - key.z
		if u < 0.0 or w < 0.0 or u > 1.0 or w > 1.0:
			continue
		var g: PackedFloat32Array = q._tiles[key]["geo"]
		var nn: int = q._n
		var fu := clampf(u * (nn - 1), 0.0, nn - 1.001)
		var fv := clampf(w * (nn - 1), 0.0, nn - 1.001)
		var i0 := int(fu)
		var j0 := int(fv)
		var a := lerpf(g[j0 * nn + i0], g[j0 * nn + i0 + 1], fu - i0)
		var b := lerpf(g[(j0 + 1) * nn + i0], g[(j0 + 1) * nn + i0 + 1], fu - i0)
		best = maxf(best, q.metres(lerpf(a, b, fv - j0)))
	return best

func _leg_e() -> void:
	var peak := _highest_cell()
	v.set_height(4.0)
	var below := 0
	var minm := INF
	var c: View3DCamera = v.camera_state()
	for i in 120:
		_aim(peak + Vector2(2.0, 2.0), 3000.0, 8.0, i * 3.0)
		await get_tree().process_frame
		await get_tree().process_frame
		var p := c.position()
		var s := _point_surface(p[0], p[2])
		if s > -INF:
			minm = minf(minm, float(p[1]) - s)
			if float(p[1]) < s:
				below += 1
	_ok("B4: no frame below the drawn surface (quadtree, 4x, 8° pitch)", below == 0, "%d below, min margin %.1f m" % [below, minm])
	await _shot3d("e_low_orbit_4x.png")
	v.set_height(1.0)

## The first point of a 9 x 9 lattice over the 3D view (its middle first) where GUI picking lands on the view itself at the
## point and at leg G's finger positions around it, found by real mouse motions and `gui_get_hovered_control()`, in window
## px. A failed check if none is.
func _free_point() -> Vector2:
	var f := get_viewport().get_final_transform().x.x
	var r := v.get_global_rect()
	var pts: Array[Vector2] = [r.get_center() * f]
	for j in 9:
		for i in 9:
			pts.append((r.position + r.size * Vector2((i + 0.5) / 9.0, (j + 0.5) / 9.0)) * f)
	for p in pts:
		## The point and where leg G's fingers go from it: 150 px either side (the pinch) and 130 px down (the pan).
		var free := true
		for q in [p, p - Vector2(150, 0), p + Vector2(150, 0), p + Vector2(0, 130)]:
			var mm := InputEventMouseMotion.new()
			mm.position = q
			mm.global_position = q
			Input.parse_input_event(mm)
			await _frames(2)
			free = free and get_viewport().gui_get_hovered_control() == v
		if free:
			print("G: touches at %s (the 3D view takes it)" % p)
			return p
	_ok("G: some point of the 3D view is not under a dock", false)
	return r.get_center() * f

func _leg_g() -> void:
	var c: View3DCamera = v.camera_state()
	_aim(_land_cell(), _fit_span / 4.0, 50.0)
	await _frames(4)
	## A point where the 3D view itself takes the finger (`_free_point`), not the middle of its rect: on the tablet
	## composition the view spans the window under the rail, the 3D card and the sheet, and its middle is a dock's
	## (`HFlowContainer`), the visible map's middle the card's (a Button), 2026-12-15, so the gestures went to them, as a
	## user's finger would (G red on the tablet on main).
	var centre := await _free_point()
	if not _touch:
		var d0 := c.dist
		_mouse(centre, MOUSE_BUTTON_WHEEL_UP, true)
		_mouse(centre, MOUSE_BUTTON_WHEEL_UP, false)
		await _frames(2)
		_ok("G: the wheel zooms the 3D camera in", c.dist < d0 * 0.99, "%.0f -> %.0f m" % [d0, c.dist])
		var y0 := c.yaw
		_mouse(centre, MOUSE_BUTTON_RIGHT, true)
		for i in 10:
			_motion(centre + Vector2(10 * (i + 1), 0), Vector2(10, 0), MOUSE_BUTTON_MASK_RIGHT)
			await get_tree().process_frame
		_mouse(centre + Vector2(100, 0), MOUSE_BUTTON_RIGHT, false)
		await _frames(2)
		_ok("G: a right drag orbits", absf(wrapf(c.yaw - y0, -PI, PI)) > deg_to_rad(5.0), "yaw %.1f° -> %.1f°" % [rad_to_deg(y0), rad_to_deg(c.yaw)])
	else:
		var px0 := Vector2(c.pivot_x, c.pivot_z)
		_touch_ev(0, centre, true)
		for i in 10:
			_drag_ev(0, centre + Vector2(0, 12 * (i + 1)), Vector2(0, 12))
			await get_tree().process_frame
		_touch_ev(0, centre + Vector2(0, 120), false)
		await _frames(2)
		_ok("G: one finger pans", Vector2(c.pivot_x, c.pivot_z).distance_to(px0) > 1.0, "pivot moved %.0f m" % Vector2(c.pivot_x, c.pivot_z).distance_to(px0))
		var d0 := c.dist
		var a := centre - Vector2(60, 0)
		var b := centre + Vector2(60, 0)
		_touch_ev(0, a, true)
		_touch_ev(1, b, true)
		for i in 10:
			_drag_ev(0, a - Vector2(8 * (i + 1), 0), Vector2(-8, 0))
			_drag_ev(1, b + Vector2(8 * (i + 1), 0), Vector2(8, 0))
			await get_tree().process_frame
		_touch_ev(0, a - Vector2(80, 0), false)
		_touch_ev(1, b + Vector2(80, 0), false)
		await _frames(2)
		_ok("G: two fingers pinch the 3D camera in", c.dist < d0 * 0.9, "%.0f -> %.0f m" % [d0, c.dist])
	await _settle()
	_ok("G: the quadtree still draws after the gestures", _q().drawn_count > 0)

## The share of the whole 3D view drawn at 2D's level for the camera as it stands (ties excluded, as B1), chrome or not:
## the ground under a dock counts, because it is what shows when the dock goes.
func _view_agreement(name: String) -> float:
	var c: View3DCamera = v.camera_state()
	var expect := {"centre": Vector2(c.pivot_x, c.pivot_z) / c.cell_m + Vector2(0.5, 0.5),
		"px_per_cell": c.cell_m / c.metres_per_px(float(v.subviewport().size.y))}
	v.set_debug_levels(2)
	await _frames(4)
	var lv := await _shot3d(name)
	v.set_debug_levels(0)
	var at: Vector2 = v.get_global_rect().position * get_viewport().get_final_transform().x.x
	var r := _level_agreement(lv, at, expect, vp._bridge.lod_continuous_level(float(expect["px_per_cell"])), vp._ef9_gain if vp._ef9_enabled() else 0.0)
	print("AGREE %s %.4f of %d px, misses %s; view %s cap %d resident %d needed %d" % [name, r.x, int(r.y), JSON.stringify(_miss), v.subviewport().size, _q().layer_cap(), _q().resident(), _layers_needed()])
	return r.x * r.y / maxf(r.y - float(_miss.get("tie", 0)), 1.0)

## One finger down on the middle of `c`, `up` of the window's height upward, and off, then a second for what it moves.
func _tap_on(c: Control, up := 0.0) -> void:
	var p := c.get_global_rect().get_center() * get_viewport().get_final_transform().x.x
	_touch_ev(0, p, true)
	await _frames(2)
	for i in (10 if up > 0.0 else 0):
		var step := Vector2(0.0, -up * DisplayServer.window_get_size().y / 10.0)
		p += step
		_drag_ev(0, p, step)
		await _frames(1)
	_touch_ev(0, p, false)
	await get_tree().create_timer(1.0).timeout

## `Window ▸` left and right dock, pressed as rows (the desktop's and the tablet's docks sit beside the map).
func _toggle_docks() -> void:
	for id in [DccMenus.ID_WIN_LEFT, DccMenus.ID_WIN_RIGHT]:
		for ch in app.menu_bar_row.get_children():
			if ch is MenuButton and _find_id((ch as MenuButton).get_popup(), id) != null:
				_find_id((ch as MenuButton).get_popup(), id).id_pressed.emit(id)
				break

func _leg_k() -> void:
	## A device whose Full is too slow still measures whether Full's layers can be held: that is who borrows them.
	v.gate().debug_fail_from_tier = View3DGate.TIER_FULL
	await v.retest()
	v.gate().debug_fail_from_tier = -1
	var r := DccSettings.view3d_result()
	_ok("K: with Full too slow the gate says Standard and has stored and read back Full's layers", int(r.get("tier", -1)) == View3DGate.TIER_STANDARD
		and bool(((r.get("memory", {}) as Dictionary).get("full", {}) as Dictionary).get("ok", false)), "tier %s cause %s memory %s" % [r.get("tier"), r.get("cause"), JSON.stringify(r.get("memory"))])
	## Literals: 256 covers the desktop's 950 x 734, not 1 684 x 1 000; a device that could not hold 512 keeps 256; the
	## phone's 64 and Full's 512 never move.
	for t in [["standard_desktop", 950 * 734, true, 256], ["standard_desktop", 1684 * 1000, true, 512],
			["standard_desktop", 1684 * 1000, false, 256], ["standard_phone", 1080 * 2340, true, 64], ["full", 400 * 300, true, 512]]:
		_ok("K: layers for %s at %.2f million px, 512 held: %s" % [t[0], t[1] / 1e6, t[2]], View3DGate.layers_for(t[0], t[1], t[2]) == t[3], "%d" % View3DGate.layers_for(t[0], t[1], t[2]))
	vp.set_3d(false)
	await _set_2d(_highest_cell() + Vector2(4.0, 4.0), 16.0)
	var expect := vp.view_for_3d()
	vp.set_3d(true)
	await _await_placed()
	v.camera_state().enter_from_2d(expect["centre"], float(expect["px_per_cell"]), float(v.subviewport().size.y), false)
	await _settle()
	if DccTheme.is_phone():
		## The sheet rests at its peek; dragged up by its handle it opens, its close button puts it back.
		await _tap_on(app._phone_sheet_grab, 0.35)
		_ok("K: the sheet opens at its handle", app.phone_detent() != "peek", app.phone_detent())
		await _settle()
	var before := Util.chrome_rects(app, vp)
	var size0 := v.subviewport().size
	await _shot("k_docks_open.png")
	if DccTheme.is_phone():
		for b in app._phone_tool_sheet.find_children("*", "Button", true, false):
			if (b as Button).is_visible_in_tree() and (b as Button).accessibility_name == "Close":
				await _tap_on(b)
				break
	else:
		_toggle_docks()
	await get_tree().create_timer(1.0).timeout
	_ok("K: closing the docks changed what covers or bounds the view", Util.chrome_rects(app, vp) != before or v.subviewport().size != size0, "view %s -> %s" % [size0, v.subviewport().size])
	_ok("K: the quadtree settles after the docks close", await _settle())
	await _shot("k_docks_closed.png")
	var a := await _view_agreement("k_levels_closed.png")
	_ok("K: the whole view is at 2D's level after the docks close", a >= 0.999, "%.4f" % a)
	var px := v.subviewport().size.x * v.subviewport().size.y
	_ok("K: the layers follow the view's size", _q().layer_cap() == (512 if _tier == View3DGate.TIER_FULL or px > 911000 else 256) or View3DGate.phone_class(OS.get_name()), "%d for %.2f million px" % [_q().layer_cap(), px / 1e6])
	var at := await _free_point()
	if _touch:
		_touch_ev(0, at, true)
		for i in 10:
			_drag_ev(0, at + Vector2(0, 12 * (i + 1)), Vector2(0, 12))
			await get_tree().process_frame
		_touch_ev(0, at + Vector2(0, 120), false)
	else:
		_mouse(at, MOUSE_BUTTON_LEFT, true)
		for i in 10:
			_motion(at + Vector2(0, 12 * (i + 1)), Vector2(0, 12), MOUSE_BUTTON_MASK_LEFT)
			await get_tree().process_frame
		_mouse(at + Vector2(0, 120), MOUSE_BUTTON_LEFT, false)
	await _settle()
	a = await _view_agreement("k_levels_panned.png")
	_ok("K: the whole view is at 2D's level after a pan", a >= 0.999, "%.4f" % a)
	if not DccTheme.is_phone():
		## Back as they were: the larger layer set stays while 3D is open and is given back on the next entry.
		_toggle_docks()
		await get_tree().create_timer(1.0).timeout
		await _settle()
		var held := _q().layer_cap()
		var mem := Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)
		vp.set_3d(false)
		vp.set_3d(true)
		await _await_placed()
		_ok("K: re-entering 3D with the docks back gives their layers back", await _settle() and _q().layer_cap() == (512 if _tier == View3DGate.TIER_FULL else 256), "%d, view %s" % [_q().layer_cap(), v.subviewport().size])
		## The same view either side, so the difference is the layers' own memory: §3.12's 136 MB for 256 of them, with F's
		## 10 %. F reads 3D's whole cost against a 2D baseline taken with the 3D view dropped; this reads only the borrowed layers'
		## share, as the difference of the same view with and without them. Full keeps 512 throughout.
		await get_tree().create_timer(1.0).timeout
		var freed := (mem - Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)) / 1e6
		print("LAYER MEMORY %d -> %d layers at %s: %.1f MB freed of %.1f" % [held, _q().layer_cap(), v.subviewport().size, freed, mem / 1e6])
		if _tier != View3DGate.TIER_FULL:
			_ok("K: the 256 borrowed layers cost no more than §3.12's 136 MB + 10 %", held == 512 and freed > 0.0 and freed <= 136.0 * 1.1, "%.1f MB" % freed)

func _leg_f() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	OS.low_processor_usage_mode = false
	var land := _land_cell()
	## The layer count 3D holds now, read before the view is dropped: the freed-memory bar and the memory bar both follow it.
	var layers: int = _q().layer_cap()
	var key: String = "full" if layers == 512 else _q().tier_key()
	var freed := await _drop_3d() / 1e6
	await _baseline_2d()
	## Half of §3.12's figure for the layers held, a literal: the drop must give back most of them (a mutant that skips it
	## frees nothing, and the baseline would again hold 3D's arrays).
	_ok("F: dropping the 3D view freed its tile layers before 2D's baseline was read", freed >= float(TIER_MB[key]) * 0.5, "%.1f MB freed, %d layers, bar %.1f MB" % [freed, layers, float(TIER_MB[key]) * 0.5])
	await _set_2d(land, 16.0)
	var mem2d := _mem_2d
	var expect := vp.view_for_3d()
	_ok("F: the dropped view comes back", await _enter())
	await _await_placed()
	var c: View3DCamera = v.camera_state()
	c.enter_from_2d(expect["centre"], float(expect["px_per_cell"]), float(v.subviewport().size.y), false)
	c.set_ortho(false)
	c.pitch = deg_to_rad(45.0)
	await _settle()
	for i in 60:
		await get_tree().process_frame
	var mem3d := Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED)
	var q = _q()
	var bar := 33.0 if View3DGate.phone_class(OS.get_name()) else 16.7
	var st := await _time(300, func(_i): pass)
	var prims := Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME)
	var draws := Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME)
	print("FRAME static median=%.3f min=%.3f max=%.3f p95=%.3f ms primitives=%d draws=%d nodes=%d levels=%d..%d resident=%d select_ms=%.2f" % [
		st["median"], st["min"], st["max"], st["p95"], prims, draws, q.drawn_count, q.level_min, q.level_max, q.resident(), q.last_select_ms])
	_ok("F: %s frame bar, static: p95 <= %.1f ms" % [View3DGate.TIER_NAMES[_tier], bar], float(st["p95"]) <= bar, "p95 %.3f ms" % float(st["p95"]))
	var mv := await _time(300, func(_i): c.orbit(deg_to_rad(0.5), 0.0))
	print("FRAME orbiting median=%.3f min=%.3f max=%.3f p95=%.3f ms" % [mv["median"], mv["min"], mv["max"], mv["p95"]])
	_ok("F: frame bar, orbiting: p95 <= %.1f ms" % bar, float(mv["p95"]) <= bar, "p95 %.3f ms" % float(mv["p95"]))
	var up0: int = q.tiles_uploaded
	var zf := await _time(300, func(i): c.zoom(1.015 if i < 150 else 1.0 / 1.015))
	print("FRAME zooming (level changes) median=%.3f min=%.3f max=%.3f p95=%.3f ms tiles_uploaded=%d" % [zf["median"], zf["min"], zf["max"], zf["p95"], q.tiles_uploaded - up0])
	_ok("F: frame bar, zooming through levels: p95 <= %.1f ms" % bar, float(zf["p95"]) <= bar, "p95 %.3f ms, %d tiles landed" % [float(zf["p95"]), q.tiles_uploaded - up0])
	var mb := (mem3d - mem2d) / 1e6
	## A large Standard view holds Full's layers (`View3DGate.layers_for`), so it answers to Full's figure.
	var cap: float = float(TIER_MB["full" if q.layer_cap() == 512 else q.tier_key()]) * 1.1
	print("MEMORY 2D steady %.1f MB, 3D steady %.1f MB, 3D above 2D %.1f MB (bar %.1f MB), layers %d; 3D view %s, textures %.1f, buffers %.1f MB" % [mem2d / 1e6, mem3d / 1e6, mb, cap, q.layer_cap(),
		str(v.subviewport().size), Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED) / 1e6, Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED) / 1e6])
	_ok("F: 2D's baseline was read (the placeholder is -1.0)", mem2d >= 0.0, "%.1f MB" % (mem2d / 1e6))
	_ok("F: 3D video memory above 2D's steady state <= the tier's §3.12 figure + 10 %", mem2d >= 0.0 and mb <= cap, "%.1f MB vs %.1f MB" % [mb, cap])
	var peak := _highest_cell() + Vector2(4.0, 4.0)
	for k in [4, 16, 64]:
		_aim(peak, _fit_span / k, 40.0, 30.0)
		await _settle()
		await _shot3d("f_oblique_x%d.png" % k)
	v.set_debug_levels(1)
	await _frames(4)
	await _shot3d("f_oblique_levels.png")
	v.set_debug_levels(0)

func _leg_h() -> void:
	## The same deep-zoom 2D view before and after a visit to 3D: 3D parks
	## 2D's tiles (§3.12), so leaving must rebuild them to the same picture.
	## A first cut compared against the session's opening view after a
	## `_reset_view_2d()`, which on the touch composition is not the opening
	## view (453 577 px differed for that reason alone, 2026-11-13).
	vp.set_3d(false)
	await _set_2d(_highest_cell() + Vector2(4.0, 4.0), 16.0)
	await _park_pointer()
	var before := _crop(await _shot("h_2d_before.png"), _rect2d())
	var tiles_before: int = vp._lod_tiles.size()
	vp.set_3d(true)
	await _settle()
	_ok("H: 2D's tiles are freed while 3D shows", vp._lod_tiles.is_empty(), "%d live before, %d in 3D" % [tiles_before, vp._lod_tiles.size()])
	vp.set_3d(false)
	await _settle_2d()
	await _park_pointer()
	var after := _crop(await _shot("h_2d_after.png"), _rect2d())
	var n := 0
	var a := before.get_data()
	var b := after.get_data()
	if a.size() != b.size():
		n = -1
	else:
		for i in range(0, a.size(), 4):
			if a[i] != b[i] or a[i + 1] != b[i + 1] or a[i + 2] != b[i + 2]:
				n += 1
	_ok("H: leaving 3D rebuilds 2D's deep-zoom frame byte-identical", n == 0 and tiles_before > 0, "%d px differ; %d tiles before, %d after" % [n, tiles_before, vp._lod_tiles.size()])
