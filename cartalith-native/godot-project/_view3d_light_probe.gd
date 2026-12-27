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
##   relit drape must at least halve the unrelit drape's |dL*| against them over the pixels the sun change moves, and
##   over all ground be as close to them as before the softer relief (`R_ABS_MAX`). `--mutate nomirror` makes the shader
##   miss `tile_meso_match`, the fault of the first softer-relief build, and must go red.
## - **N. Snow keeps its form.** At most `N_MAX_SHARE` % of the highest summit's frame is near white, its form is
##   clearer than without the shader's snow shoulder, and darker ground is untouched. `--mutate noshoulder` goes red.
## - **E. The LIGHT row through real input** (desktop: mouse; `--force-touch`: touch with its emulated mouse):
##   pressed near its left end and dragged to near its middle, the row stores an azimuth, the shader relights and
##   the frame changes; a press near an edge of "Map sun" forgets it and gives back the map-sun frame exactly.
## - **T. Frame time**, static at one oblique pose, 300 frames each after warm-up, vsync off: unrelit and relit
##   (median, min..max, p95), against the desktop Standard bar (p95 <= 16.7 ms).
## - **F. Fog (3D-4 (a)).** Oblique at x4, x16 and x64 with the fog and with it held off (`View3D.fog_allowed`): the
##   pivot's neighbourhood is unchanged (max byte step <= 1), the far ground (the top rows of terrain) moves toward the
##   haze, the fog is off top-down and a top-down frame at fit is byte-identical with and without it (the panel
##   background beyond the world included: bar B1's view never gets the haze).
## - **L. Every look, and the Painter rig (3D-4 (c)).** For each of `WorldGen.list_looks()`, oblique x16 and top-down x16
##   frames at the map's sun and relit, and leg R's re-bake measurement at x16: the relight at least halves the error. The
##   Painter rig (`npr.multi_sun`, on in a fresh session) is modelled by the shader's `light_of`; where it is on, the
##   modelled relight must be closer to the re-bake than the same frame with the rig's model switched off (`multi_sun`
##   uniform 0: one sun, the relight before 2026-12-13) by >= 5 %.
##   Each round prints a sweep of the exponent, rig modelled and not. Then the default look again with the rig off,
##   where the two must agree.
## - **S. The tile-edge stencil rescale (3D-4 (e)).** `normal_at` rescales a one-sided stencil at a tile edge to its full
##   span. B7 cannot see a missing rescale (both tiles lose the same slope), so this leg draws coarser levels (a texel
##   about 4 px) and compares the meso slope (debug mode 11) in the `S_NEAR` px beside each node border with the slope
##   `S_FAR` px in: a missing rescale flattens the near band. Bar: near / far >= `S_RATIO_MIN` times the same ground's one level coarser. Since 2026-12-15 (B7) the
##   shading heights carry the meso reach of halo (`hgt_pad`), so the stencil is no longer one-sided at a tile edge and the
##   rescale is not reached; the leg now guards that the edge band keeps its slope with the halo read.
## - **K. §2.5's 3D detail.** `Preferences ▸ 3D detail` rows Standard, High and Ultra (through the popup's own
##   `id_pressed`) store the setting and rebind the quadtree at the patch `View3DQuadtree.detail_verts` gives; the
##   expected vertices per side are literals per tier; Ultra's frame differs from Standard's, and High is the default.
## - **X. The 3D screenshot (3D-8, bar B6).** `View3D.screenshot_3d` at 2 x the view, oblique x16 and top-down x16: cut
##   into 3 x 2 tiles (`tile_max` a third of the width) and in one pass (`tile_max` 4096) the two pictures agree (mean
##   |dL*| <= `X_AGREE_MAX`); on the tiled one, B3's seam metric on every stitch line (the mean |dL*| across the line
##   over the mean across the 8 neighbouring lines, `LOD_DETAIL_SCOPE.md`'s seam ratio) is <= 1.5; the picture gains
##   detail over the screen frame enlarged 2 x (mean |Laplacian| of L* up by >= `X_DETAIL_GAIN`); the PNG written
##   through `WorldGen.encode_png_srgb` reads back at the full size and carries an `sRGB` chunk.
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
## map-sun frames and the timing), `--legs LETTERS` (after A), `--full`, `--mutate nodiv|nomirror|noshoulder`.
## **Run length.** The whole run took about 55 min in one process on the desktop (2026-12-14,
## `device-pad-fixes-2026-12-14/README.md`), past the 1 500 s a harness run is given, because a still view never settled
## and every `_settle` ran to its 60 s limit (`view3d_quadtree.gd::update` asked for a waiting split's kids again without
## end; fixed 2026-12-15, guarded by leg C's still-view check). Measured 2026-12-15 on the desktop with the debug
## library: `--full` 259 s (99 checks), the default 123 s (71 checks). The default run checks every bar once per kind of
## view and `--full` adds the rest: leg R at oblique x16 and top-down x16 (`--full`: also x4 and x64), leg L on the
## session's own look and the Painter-rig round (`--full`: every look), legs C and F at x16 (`--full`: also x4 and x64), and the
## `relight_k` sweeps of R and L, which print the numbers the exponent was fitted on and assert nothing, only with
## `--full` (leg R keeps the sweep row at the shader's own `relight_k`, which its check compares the relit frame with).
## Each leg prints `LEG <letter> took N s`.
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
## `--full`: every pose of legs C, F and R, every look of leg L and the printed-only `relight_k` sweeps (the header's
## "Run length").
var _full := false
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
		elif s == "--full":
			_full = true
		elif s == "--legs":
			_legs = a[i + 1] if i + 1 < a.size() else ""
			i += 1
		elif s == "--mutate":
			_mutate = a[i + 1] if i + 1 < a.size() else ""
			if not _mutate in ["nodiv", "nomirror", "noshoulder"]:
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
	_lap_ms = Time.get_ticks_msec()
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
		if not _base and _run("n"):
			await _leg_n()
		if _run("t"):
			await _leg_t()
		if not _base and _run("m"):
			await _leg_m()
		if not _base and _run("f"):
			await _leg_f()
		if not _base and _run("s"):
			await _leg_s()
		if not _base and _run("k"):
			await _leg_k()
		if not _base and _run("l"):
			await _leg_l()
		if not _base and _run("x"):
			await _leg_x()
		## Every leg that was asked for must have reached its last line: a script error inside a leg ends that leg
		## silently and the run would otherwise report only the checks it made before it (seen 2026-12-12).
		for leg in ["c", "b", "d", "e", "r", "n", "t", "m", "f", "s", "k", "l", "x"]:
			var asked: bool = _run(leg) and (leg in ["c", "t"] or not _base)
			if asked:
				_ok("leg %s ran to its end" % leg, _done.has(leg))
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(-1)
	DccSettings.clear_view3d_exaggeration()
	if not _base:
		_ds.call("clear_view3d_light_az")
		_ds.call("clear_view3d_detail")
	print("RESULT checks=%d fail=%d" % [_checks, _fail])
	get_tree().quit(1 if _fail > 0 else 0)

# -- helpers --------------------------------------------------------------------

## Marks leg `leg` as having reached its last line (the check after the legs reads `_done`) and prints how long it took
## since the previous leg ended (or since the world was generated), so a run's length can be read leg by leg.
var _lap_ms := 0
func _leg_done(leg: String) -> void:
	_done.append(leg)
	var now := Time.get_ticks_msec()
	print("LEG %s took %d s" % [leg, (now - _lap_ms) / 1000])
	_lap_ms = now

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
	## Never silent: every settle on main timed out for 60 s, unseen, until 2026-12-15 (`MISTAKES.md`, a probe "only long").
	print("SETTLE timed out after %.0f s: %d tiles asked" % [limit_s, _q()._asked.size() if _q() != null else -1])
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
	# The view renders only on a change now (`View3D._render_policy`); this probe writes shader parameters or the camera behind the view's back and reads the frame, so it asks for every frame (`render_always`, the seam made for exactly this).
	if v != null:
		v.render_always = true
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

## The poses legs C and F take: three distances along one oblique line (fit/4, /16, /64 of ground in view).
const POSES := [4, 16, 64]

## `POSES` with `--full`; the default run takes x16 alone, where every bar of C and F applies (F bars its haze at x16
## and x64 only), to stay inside a harness run (the header's "Run length").
func _poses() -> Array:
	return POSES if _full else [16]

func _leg_c() -> void:
	for k in _poses():
		_aim(_peak, _fit_span / k, 40.0, 30.0)
		var settled := await _settle()
		var base := await _shot3d("c_x%d_map.png" % k)
		if _base:
			continue
		## A still view must stop streaming: once settled, nothing asked and no tile built over 120 frames. Before
		## 2026-12-15 a resident kid of a node about to split was the LRU victim of its own sibling's landing and was
		## asked for again without end (about 5 000 tiles a minute at x16 here, and every `_settle` in this probe ran to
		## its 60 s limit; `view3d_quadtree.gd::update`).
		var wg: Object = app.bridge.get("world_gen")
		var b0 := int(wg.view3d_stats()["built"])
		for i in 120:
			await get_tree().process_frame
		var b1 := int(wg.view3d_stats()["built"])
		_ok("C: x%d a still view settles and stops streaming (nothing asked, 0 tiles built over 120 frames)" % k,
			settled and _q()._asked.is_empty() and b1 == b0, "settled %s, asked %d, built %d" % [settled, _q()._asked.size(), b1 - b0])
		var opp := fposmod(_map_az() + 180.0, 360.0)
		await _light(opp)
		await _settle()
		var lit := await _shot3d("c_x%d_az%d.png" % [k, int(opp)])
		## The relight factor itself at this pose (mode 6: grey f / (1 + f), water blue, node borders magenta), to look at.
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
	_leg_done("c")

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
	_leg_done("b")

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
	_leg_done("d")

## **B7** on one pose: `g` is the factor frame (mode 5, grey f / (1 + f)), `m` the same with node borders magenta (mode 6).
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
		_leg_done("e")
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
	_leg_done("e")

## **R. Relight against a re-bake.** The truth for a sun at azimuth `opp` is the 2D tiles shaded with that sun
## (`set_appearance({sun_az_deg: opp})`), drawn unrelit. The relit drape (baked at the map's sun, relit to `opp`) must
## sit closer to it than the unrelit one does, over the pixels the two suns shade differently. The numbers are printed
## (they are the relight's fidelity), the bar is "at least halves the error".
##
## **The truth needs `viewport.refresh()`** (2026-12-27): the tiles' local contrast is measured on the finished 2D
## picture, which only a refresh draws again after `set_appearance`. Without it the re-baked tiles had no local
## contrast while the relit ones did, and that alone read as 0.4 L* of relight error at x4.
const SWEEP_K := [1.2, 1.1, 1.0, 0.9, 0.8, 0.6, 0.4]

## Leg R's absolute bar per pose: the relit drape's mean |dL*| against the re-bake over ALL the ground in view (every
## pixel below the top quarter that is not the background), which must be no more than it was before the softer relief
## of 2026-12-27. The softer relief makes the unrelit error itself 2 to 4 times smaller, so "halves the error" alone
## no longer says how good the light is. Measured with the shader and the relief of before that change (`exag` 3.4,
## `tile_meso_match` 0, `zoom_detail_hold` 0), seed 483920, 1600 x 900; the tablet is held to the same figures. The
## phone's frame is another piece of ground, so it has its own, measured the same way at 432 x 936.
const R_ABS_MAX := {4: 1.00, 16: 1.73, 64: 0.62, -16: 1.74}
const R_ABS_MAX_PHONE := {4: 0.64, 16: 1.99, 64: 1.14, -16: 2.14}

## Leg L's absolute bar on the phone, by look: a look whose relight does not halve the error may still be no further
## from its re-bake than before the softer relief, measured as `R_ABS_MAX_PHONE`. Satellite relief alone needs it: its
## error to halve fell from 10.15 to 6.9 L* there, while the relit error went from 4.50 to 4.0.
const L_ABS_MAX_PHONE := {"satellite_relief": 4.50}

func _leg_r() -> void:
	var q = _q()
	var wg: Object = app.bridge.get("world_gen")
	var map_az := _map_az()
	var opp := fposmod(map_az + 180.0, 360.0)
	## Oblique at x4, x16 and x64, then top-down at x16 (`-16`), where the summit's rock-styled shading is in view. Each
	## pose re-bakes the world twice, so the default run takes oblique x16 and top-down x16, one of each kind of view,
	## and `--full` all four (the header's "Run length").
	for k in ([4, 16, 64, -16] if _full else [16, -16]):
		var tag := ("x%d" % k) if k > 0 else ("top_x%d" % -k)
		if k > 0:
			_aim(_peak, _fit_span / k, 40.0, 30.0)
		else:
			_aim_top(_peak, _fit_span / -k)
		await _settle()
		if _mutate == "nomirror":
			q._mat.set_shader_parameter("meso_match", 0.0)
		var unrelit := await _shot3d("")
		await _light(opp)
		await _settle()
		var relit := await _shot3d("r_%s_relit_az%d.png" % [tag, int(opp)])
		## A sweep of the relight's strength (`relight_k`), to fit it against the re-bake; printed, not asserted. Without
		## `--full` only the row at the shader's own default is taken (the check below compares the relit frame with it).
		var kname := "relight_k"
		var kd: float = RenderingServer.shader_get_parameter_default(q._mat.shader.get_rid(), kname)
		var ks: Array = SWEEP_K if _full else SWEEP_K.filter(func(kk): return absf(float(kk) - kd) < 1e-4)
		var sweep := {}
		for kk in ks:
			q._mat.set_shader_parameter("relight_k", kk)
			await _frames(6)
			sweep[kk] = await _shot3d("")
		## Back to the shader's own default (a null clears the override), never to a value the probe guesses.
		q._mat.set_shader_parameter("relight_k", null)
		await _frames(4)
		v.follow_map_light()
		wg.set_appearance({"sun_az_deg": opp})
		app.viewport.refresh()
		v.world_changed()
		await _settle()
		var truth := await _shot3d("r_%s_rebaked_az%d.png" % [tag, int(opp)])
		_ok("R: %s the re-bake took the new sun (the quadtree's map sun reads %d)" % [tag, int(opp)], absf(q.map_sun_az() - opp) < 0.01 and not v.light_relit())
		wg.set_appearance({"sun_az_deg": map_az})
		app.viewport.refresh()
		v.world_changed()
		await _settle()
		var moved := func(x: int, y: int) -> bool:
			return absf(_lstar(unrelit.get_pixel(x, y)) - _lstar(truth.get_pixel(x, y))) > 1.0
		var e0 := _dl(unrelit, truth, moved)
		var e1 := _dl(relit, truth, moved)
		print("R: %s over %d px the sun moves: unrelit vs re-baked mean |dL*| %.2f p99 %.2f; relit vs re-baked mean %.2f p99 %.2f" % [
			tag, int(e0.get("n", 0)), float(e0.get("mean", -1)), float(e0.get("p99", -1)), float(e1.get("mean", -1)), float(e1.get("p99", -1))])
		for kk in ks:
			var es := _dl(sweep[kk], truth, moved)
			print("R: %s sweep relight_k %.2f relit vs re-baked mean %.2f p99 %.2f" % [tag, kk, float(es.get("mean", -1)), float(es.get("p99", -1))])
		## The sweep's row for it, matched within 1e-4: the shader stores a float32, so 0.4 reads back as 0.40000000596.
		var krow = null
		for kk in ks:
			if absf(float(kk) - kd) < 1e-4:
				krow = kk
		_ok("R: %s the relit frame was taken at the shader's %s (%.2f), the same as the sweep's row for it" % [tag, kname, kd],
			krow != null and _diff(relit, sweep[krow])["max"] <= 1, "no sweep row for it" if krow == null else "")
		_ok("R: %s the relight at least halves the error against a re-bake at that sun" % tag, int(e0.get("n", 0)) > 1000 and float(e1["mean"]) <= 0.5 * float(e0["mean"]),
			"%.2f vs %.2f" % [float(e1.get("mean", -1)), float(e0.get("mean", -1))])
		var bg := unrelit.get_pixel(2, 2)
		var ground := func(x: int, y: int) -> bool:
			return y > unrelit.get_height() / 4 and not unrelit.get_pixel(x, y).is_equal_approx(bg)
		var r_max: float = (R_ABS_MAX_PHONE if DccTheme.is_phone() else R_ABS_MAX)[k]
		var g0 := _dl(unrelit, truth, ground)
		var g1 := _dl(relit, truth, ground)
		_ok("R: %s the relit drape is as close to the re-bake as before the softer relief, over all ground" % tag,
			int(g1.get("n", 0)) > 1000 and float(g1["mean"]) <= r_max,
			"light on %.2f, bar %.2f, light off %.2f, %d px" % [float(g1.get("mean", -1)), r_max, float(g0.get("mean", -1)), int(g1.get("n", 0))])
	_leg_done("r")

## Leg N's bar: at most this share of the snowy summit's x64 frame may be near white (every channel >= `N_WHITE`). It
## was 18 to 20 % before the softer relief of 2026-12-27 and 58 % with it and no snow shoulder (seed 483920, Natural
## Vibrant); 250 of 255 is where a further step of light can no longer be seen.
const N_MAX_SHARE := 20.0
const N_WHITE := 250

## `{white, form, burnt}` of a frame: the near-white share in percent, and the mean L* spread inside those 8 x 8 px
## blocks that are wholly near white in `plain` (`burnt` of them): the form the eye can follow where the plain frame
## has lost it. Only there, so a view with much sharp rock (the phone's) does not hide what happens to the snow.
func _white_and_form(img: Image, plain: Image) -> Dictionary:
	var white := 0
	var seen := 0
	var form := 0.0
	var blocks := 0
	for by in range(0, img.get_height() - 8, 8):
		for bx in range(0, img.get_width() - 8, 8):
			var s := 0.0
			var ss := 0.0
			var lost := true
			for y in range(0, 8, 2):
				for x in range(0, 8, 2):
					var pp := plain.get_pixel(bx + x, by + y)
					lost = lost and mini(pp.r8, mini(pp.g8, pp.b8)) >= N_WHITE
					var px := img.get_pixel(bx + x, by + y)
					var l := _lstar(px)
					s += l
					ss += l * l
					seen += 1
					if mini(px.r8, mini(px.g8, px.b8)) >= N_WHITE:
						white += 1
			if lost:
				form += sqrt(maxf(ss / 16.0 - (s / 16.0) * (s / 16.0), 0.0))
				blocks += 1
	return {"white": 100.0 * white / maxf(seen, 1), "form": form / maxf(blocks, 1), "burnt": blocks}

## **N. Snow keeps its form.** The highest summit, oblique, at the map's own sun: the frame with the snow shoulder
## against the same frame without it. x64 always, x4 and x16 with `--full`. `--mutate noshoulder` must go red.
func _leg_n() -> void:
	var q = _q()
	for k in ([4, 16, 64] if _full else [64]):
		_aim(_peak, _fit_span / k, 30.0, 30.0)
		await _settle()
		q._apply_light()
		_ok("N: x%d the shoulder is on by default" % k, float(q._mat.get_shader_parameter("snow_shoulder")) > 0.5)
		q._mat.set_shader_parameter("snow_shoulder", 0.0)
		var off_img := await _shot3d("n_x%d_plain.png" % k)
		var off := _white_and_form(off_img, off_img)
		q._apply_light()
		if _mutate == "noshoulder":
			q._mat.set_shader_parameter("snow_shoulder", 0.0)
		var on_img := await _shot3d("n_x%d.png" % k)
		var on := _white_and_form(on_img, off_img)
		q._apply_light()
		var note := "near white %.1f %% (plain %.1f), form %.2f (plain %.2f) in %d burnt blocks" % [on["white"], off["white"], on["form"], off["form"], off["burnt"]]
		_ok("N: x%d no more than %.0f %% is near white" % [k, N_MAX_SHARE], float(on["white"]) <= N_MAX_SHARE, note)
		if k == 64:
			_ok("N: x64 the plain frame is burnt out here, so the check has something to see", float(off["white"]) > N_MAX_SHARE, note)
			_ok("N: x64 burnt-out snow shows at least twice as much of its form with the shoulder", int(off["burnt"]) > 50 and float(on["form"]) >= 2.0 * float(off["form"]), note)
		## Darker ground is not touched: every pixel under the shoulder's knee (0.76 of 255 = 193) in all channels.
		var moved := 0
		var dark := 0
		for y in range(0, off_img.get_height(), 2):
			for x in range(0, off_img.get_width(), 2):
				var a := off_img.get_pixel(x, y)
				if maxi(a.r8, maxi(a.g8, a.b8)) < 190:
					dark += 1
					if a != on_img.get_pixel(x, y):
						moved += 1
		_ok("N: x%d ground darker than the knee keeps its bytes" % k, moved == 0, "%d of %d changed" % [moved, dark])
	_leg_done("n")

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
		_leg_done("t")
		return
	await _light(fposmod(_map_az() + 90.0, 360.0))
	for i in 60:
		await get_tree().process_frame
	var on := await _time(300)
	print("FRAME relit median=%.3f min=%.3f max=%.3f p95=%.3f ms" % [on["median"], on["min"], on["max"], on["p95"]])
	_ok("T: relit static p95 <= 16.7 ms", float(on["p95"]) <= 16.7, "p95 %.3f" % on["p95"])
	v.follow_map_light()
	await _frames(4)
	_leg_done("t")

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
	_leg_done("m")

# -- 3D-4's remainder (2026-12-13): fog, every look, the stencil rescale, the detail ---------------------------------

## The mean distance of a frame's pixels in rows `y0..y1` (every 2nd pixel) from colour `c`, in bytes per channel, over
## the pixels where `ground` (the frame without fog) is terrain, not its background `bg`: the sky never counts.
func _dist_to(img: Image, c: Color, y0: int, y1: int, ground: Image, bg: Color) -> float:
	var s := 0.0
	var n := 0
	for y in range(y0, y1, 2):
		for x in range(0, img.get_width(), 2):
			var gp := ground.get_pixel(x, y)
			if absi(gp.r8 - bg.r8) + absi(gp.g8 - bg.g8) + absi(gp.b8 - bg.b8) <= 12:
				continue
			var p := img.get_pixel(x, y)
			s += (absi(p.r8 - c.r8) + absi(p.g8 - c.g8) + absi(p.b8 - c.b8)) / 3.0
			n += 1
	return s / maxf(n, 1)

## The first row (from the top) whose middle third is terrain, not the background: where the far ground starts.
func _first_ground_row(img: Image, bg: Color) -> int:
	var w := img.get_width()
	for y in img.get_height():
		var hits := 0
		for x in range(w / 3, 2 * w / 3, 4):
			var p := img.get_pixel(x, y)
			if absi(p.r8 - bg.r8) + absi(p.g8 - bg.g8) + absi(p.b8 - bg.b8) > 12:
				hits += 1
		if hits > (w / 3) / 8:
			return y
	return -1

func _leg_f() -> void:
	var env: Environment = v.environment()
	for k in _poses():
		_aim(_peak, _fit_span / k, 25.0, 30.0)
		v.fog_allowed = false
		await _settle()
		var clear := await _shot3d("f_x%d_nofog.png" % k)
		_ok("F: x%d the control frame has no fog" % k, not env.fog_enabled)
		v.fog_allowed = true
		await _frames(4)
		var fog := await _shot3d("f_x%d_fog.png" % k)
		_ok("F: x%d oblique, the fog is on" % k, env.fog_enabled)
		var w := fog.get_width()
		var h := fog.get_height()
		## The pivot is the view's centre: a 41 px box round it must be untouched.
		var mx := 0
		for y in range(h / 2 - 20, h / 2 + 21):
			for x in range(w / 2 - 20, w / 2 + 21):
				var a := clear.get_pixel(x, y)
				var b := fog.get_pixel(x, y)
				mx = maxi(mx, maxi(absi(a.r8 - b.r8), maxi(absi(a.g8 - b.g8), absi(a.b8 - b.b8))))
		_ok("F: x%d the ground at the pivot is untouched by the fog (max byte step <= 1)" % k, mx <= 1, "max %d" % mx)
		## The far ground: the top tenth of the terrain in the frame without fog.
		var top := _first_ground_row(clear, DccTheme.c("bg"))
		var band := maxi(8, (h / 2 - maxi(top, 0)) / 5)
		if top < 0 or top + band >= h / 2:
			_ok("F: x%d the frame shows far ground above the pivot" % k, false, "first ground row %d" % top)
			continue
		var bg := DccTheme.c("bg")
		var d0 := _dist_to(clear, View3D.FOG_HAZE, top + 2, top + band, clear, bg)
		var d1 := _dist_to(fog, View3D.FOG_HAZE, top + 2, top + band, clear, bg)
		print("F: x%d far terrain rows %d..%d: distance to the haze %.1f without fog, %.1f with" % [k, top + 2, top + band, d0, d1])
		## 10 % at x16 and x64 (measured 59-69 % on desktop and tablet); the fog_off mutant moves it 0 %. x4 is printed, not
		## barred: the world's far edge there is little more than the fog's start (FOG_BEGIN) past the pivot, where the
		## haze is thin by design, and how far depends on the form (measured 18 % desktop, 13 % tablet, 2 % phone).
		if k > 4:
			_ok("F: x%d the far terrain moves toward the haze (distance down by >= 10 %%; the sky is not counted)" % k, d1 <= 0.9 * d0,
				"%.1f -> %.1f" % [d0, d1])
	## Top-down at fit (the world and the panel background beyond it): the fog and the haze never reach B1's view.
	_aim_top(_peak, _fit_span * 1.3)
	v.fog_allowed = false
	await _settle()
	var t0 := await _shot3d("f_top_fit_nofog.png")
	v.fog_allowed = true
	await _frames(4)
	var t1 := await _shot3d("f_top_fit.png")
	var dt := _diff(t0, t1)
	_ok("F: top-down, the fog is off and the frame is byte-identical with and without it", not env.fog_enabled and int(dt["max"]) == 0, "max %d" % dt["max"])
	_leg_done("f")

## Leg S's bar: the meso slope's mean within `S_NEAR` px of a node border over its mean `S_FAR` px in, over the same
## figure for the same ground drawn one level coarser, where that border is the inside of a tile. Without that control the
## leg read the ground: on a phone the summit's own slope falls 4 to 5 % toward the borders, so the leg stood at 0.979, and at
## 0.964 with the softer relief of 2026-12-27, whose smaller slopes no longer saturate the scale and weigh the two places
## anew (`tile_meso_match` alone 0.968; `exag` and `zoom_detail_hold` hardly count). The tile-edge
## rescale keeps it near 1 (a one-sided stencil read at its full span); without it the slope beside the border is the
## one-sided difference read as if it spanned the full stencil, so it falls. A labelled judgement set between the two
## measurements it separates (printed by every run: the
## shader as built and the Python mutant `no_edge_rescale`, `tools/view3d_light_mutants.py`).
const S_RATIO_MIN := 0.98
## The level choice's scale during leg S (`View3D._shot_scale`): 0.25 draws the levels a view a quarter the size would,
## so a tile texel spans about 4 screen px.
const S_LEVEL_SCALE := 0.25
## Leg S's bands in screen px from a node border, and how far it walks. Chosen from the printed profile, not from the
## stencil's reach: the mutant's slope is 6 % low at 1 px and back to the code's by 4-5 px (about one texel at 0.25),
## and both profiles drift by about 3 % between 10 and 30 px with the ground itself, so the far band sits just past the
## dip rather than deep inside the node. Measured 2026-12-27 against the control: code 1.017 desktop, 1.019 tablet, 1.004
## phone; mutant 0.933 desktop, 0.907 phone.
const S_NEAR := [1, 2]
const S_FAR := [4, 8]
const S_REACH := 30

func _leg_s() -> void:
	var q = _q()
	var near_s := 0.0
	var far_s := 0.0
	var near_g := 0.0
	var far_g := 0.0
	var n := 0
	var prof := PackedFloat64Array()
	prof.resize(S_REACH + 1)
	## Coarser levels than the view would choose (the level choice scaled as for a view a quarter the size), so a tile
	## texel spans about 4 screen px and the band the rescale acts on is wide enough to sample.
	v._shot_scale = S_LEVEL_SCALE
	## The flank, 16 cells west of the summit, is the steepest of the three: without it a phone's small frame holds so little
	## slope that the mutant reads 0.988 there.
	for pose in ["summit", "coast", "flank"]:
		_aim_top(_coast_cell() if pose == "coast" else (_peak if pose == "summit" else _peak - Vector2(16.0, 0.0)), _fit_span / 16)
		await _settle()
		## Debug mode 11 writes the meso normal's horizontal length (`normal_at` at reach `ms`, this level only, no blend
		## with the parent) as a plain grey. An earlier version read the relight factor (mode 5) instead: the factor
		## divides two lights made from the same normal, which cancels most of the slope, and the mutant moved it by
		## under 1 % (1.017 against 1.026, and 0.931 against the code's profile at these levels).
		q.debug_levels = 11
		await _frames(6)
		var g := await _shot3d("s_%s_slope.png" % pose)
		q.debug_levels = 6
		await _frames(6)
		var m := await _shot3d("")
		## The control: the same ground one level coarser, where half of these borders are the inside of a tile.
		v._shot_scale = S_LEVEL_SCALE * 0.5
		q.debug_levels = 11
		await _settle()
		await _frames(6)
		var g2 := await _shot3d("")
		q.debug_levels = 6
		await _frames(6)
		var m2 := await _shot3d("")
		v._shot_scale = S_LEVEL_SCALE
		q.debug_levels = 0
		await _frames(4)
		var w := m.get_width()
		var h := m.get_height()
		var bad := func(x: int, y: int) -> bool:
			var c := m.get_pixel(x, y)
			return (c.r8 > 240 and c.g8 < 20 and c.b8 > 240) or (c.b8 > 240 and c.r8 < 20 and c.g8 < 20)
		var dev := func(x: int, y: int) -> float:
			return g.get_pixel(x, y).r * 255.0
		for y in range(14, h - 14, 3):
			for x in range(14, w - 14, 3):
				var c := m.get_pixel(x, y)
				if not (c.r8 > 240 and c.g8 < 20 and c.b8 > 240):
					continue
				for dir: Vector2i in [Vector2i(1, 0), Vector2i(0, 1)]:
					var a := Vector2i(x, y)
					while mag_at(m, a - dir):
						a -= dir
					var b := Vector2i(x, y)
					while mag_at(m, b + dir):
						b += dir
					if (b - a).x + (b - a).y + 1 > 8:
						continue
					for side in [[a, -dir], [b, dir]]:
						var o: Vector2i = side[0]
						var d: Vector2i = side[1]
						var ok := true
						var ns := 0.0
						var fs := 0.0
						var ng := 0.0
						var fg := 0.0
						var row := PackedFloat64Array()
						row.resize(S_REACH + 1)
						for t in range(1, S_REACH + 1):
							var p: Vector2i = o + d * t
							if p.x < 0 or p.y < 0 or p.x >= w or p.y >= h or bad.call(p.x, p.y) or (t <= S_FAR[1] and m2.get_pixel(p.x, p.y).b8 > 240):
								ok = false
								break
							var dv: float = dev.call(p.x, p.y)
							var dg := g2.get_pixel(p.x, p.y).r * 255.0
							row[t] = dv
							if t >= S_NEAR[0] and t <= S_NEAR[1]:
								ns += dv / float(S_NEAR[1] - S_NEAR[0] + 1)
								ng += dg / float(S_NEAR[1] - S_NEAR[0] + 1)
							elif t >= S_FAR[0] and t <= S_FAR[1]:
								fs += dv / float(S_FAR[1] - S_FAR[0] + 1)
								fg += dg / float(S_FAR[1] - S_FAR[0] + 1)
						if ok:
							near_s += ns
							far_s += fs
							near_g += ng
							far_g += fg
							n += 1
							for t in range(1, S_REACH + 1):
								prof[t] += row[t]
	v._shot_scale = 1.0
	var raw := near_s / maxf(far_s, 1e-6)
	var ground := near_g / maxf(far_g, 1e-6)
	var ratio := raw / maxf(ground, 1e-6)
	var pr := PackedStringArray()
	for t in range(1, S_REACH + 1):
		pr.append("%.2f" % (prof[t] / maxf(n, 1)))
	print("S: meso slope (grey) by px from the border 1..%d: %s" % [S_REACH, ", ".join(pr)])
	print("S: meso slope beside node borders (%d-%d px) %.3f, inside (%d-%d px) %.3f grey levels; ratio %.3f, the ground's own %.3f, over %d sides" % [S_NEAR[0], S_NEAR[1], near_s / maxf(n, 1), S_FAR[0], S_FAR[1], far_s / maxf(n, 1), raw, ground, n])
	_ok("S: the one-sided stencil keeps the slope at tile edges (near/far deviation >= %.2f of the same ground's without an edge)" % S_RATIO_MIN, n >= 200 and ratio >= S_RATIO_MIN, "ratio %.3f, n %d" % [ratio, n])
	_leg_done("s")

static func mag_at(m: Image, p: Vector2i) -> bool:
	if p.x < 0 or p.y < 0 or p.x >= m.get_width() or p.y >= m.get_height():
		return false
	var c := m.get_pixel(p.x, p.y)
	return c.r8 > 240 and c.g8 < 20 and c.b8 > 240

## Expected vertices per side for Standard / High / Ultra, by tier key: literals, `View3DGate.WORKLOADS`' own patch at
## High, half the steps and twice the steps either side, Ultra capped at Full's 129.
const DETAIL_VERTS := {"standard_desktop": [33, 65, 129], "standard_phone": [17, 33, 65], "full": [65, 129, 129]}

func _leg_k() -> void:
	var q = _q()
	_ok("K: High is the default detail", int(_ds.call("view3d_detail")) == 1 and v.current_detail() == 1 and q.detail() == 1)
	var pop: PopupMenu = null
	if "menus" in app and app.menus != null and app.menus.get("_d3d_popup") != null:
		pop = app.menus._d3d_popup
	_ok("K: Preferences has the 3D detail rows", pop != null and pop.item_count == 3, "" if pop == null else "%d rows" % pop.item_count)
	_aim(_peak, _fit_span / 16, 40.0, 30.0)
	var frames := {}
	for i in [0, 2, 1]:
		if pop != null:
			pop.id_pressed.emit(DccMenus.ID_GFX_D3D_FIRST + i)
		else:
			v.set_detail(i)
		await _frames(3)
		await _settle()
		var want: int = DETAIL_VERTS[q.tier_key()][i]
		_ok("K: detail %d stored and the patch is %d vertices a side" % [i, want], int(_ds.call("view3d_detail")) == i and q.patch_verts() == want and q.detail() == i,
			"stored %d, patch %d" % [int(_ds.call("view3d_detail")), q.patch_verts()])
		frames[i] = await _shot3d("k_detail%d.png" % i)
	var d := _diff(frames[0], frames[2])
	_ok("K: Ultra's frame differs from Standard's (the mesh changed)", float(d["mean"]) > 0.05, "max %d mean %.3f" % [d["max"], d["mean"]])
	_leg_done("k")

## Leg L: one look's frames and its re-bake measurement at x16 (oblique). `tag` names the files.
func _look_round(tag: String) -> void:
	var q = _q()
	var wg: Object = app.bridge.get("world_gen")
	var npr: Dictionary = wg.get_npr()
	var map_az := _map_az()
	var opp := fposmod(map_az + 180.0, 360.0)
	_aim_top(_peak, _fit_span / 16)
	await _settle()
	await _shot3d("l_%s_top_map.png" % tag)
	await _light(opp)
	await _settle()
	await _shot3d("l_%s_top_relit.png" % tag)
	v.follow_map_light()
	_aim(_peak, _fit_span / 16, 40.0, 30.0)
	await _settle()
	if _mutate == "nomirror":
		q._mat.set_shader_parameter("meso_match", 0.0)
	var unrelit := await _shot3d("l_%s_x16_map.png" % tag)
	await _light(opp)
	await _settle()
	var relit := await _shot3d("l_%s_x16_relit.png" % tag)
	q._mat.set_shader_parameter("multi_sun", 0.0)
	await _frames(6)
	var single := await _shot3d("")
	q._apply_light()
	await _frames(4)
	## The relight's strength swept with the rig modelled and not (printed, not asserted): `relight_k` was fitted in
	## 3D-4 with one sun modelled, so whether it suits the rig's model is measured here.
	## Printed only, so taken only with `--full` (the header's "Run length").
	var sweep := {}
	for model in ([1.0, 0.0] if _full else []):
		for kk in SWEEP_K:
			q._mat.set_shader_parameter("multi_sun", model if bool(npr.get("multi_sun", false)) else 0.0)
			q._mat.set_shader_parameter("relight_k", kk)
			await _frames(6)
			sweep[[model, kk]] = await _shot3d("")
	q._mat.set_shader_parameter("relight_k", null)
	q._apply_light()
	await _frames(4)
	v.follow_map_light()
	wg.set_appearance({"sun_az_deg": opp})
	app.viewport.refresh()
	v.world_changed()
	await _settle()
	var truth := await _shot3d("l_%s_x16_rebaked.png" % tag)
	wg.set_appearance({"sun_az_deg": map_az})
	app.viewport.refresh()
	v.world_changed()
	await _settle()
	var moved := func(x: int, y: int) -> bool:
		return absf(_lstar(unrelit.get_pixel(x, y)) - _lstar(truth.get_pixel(x, y))) > 1.0
	var e0 := _dl(unrelit, truth, moved)
	var e1 := _dl(relit, truth, moved)
	var e2 := _dl(single, truth, moved)
	var rig := bool(npr.get("multi_sun", false))
	for key in sweep:
		print("L: %s sweep rig model %s relight_k %.2f: relit vs re-baked mean %.2f" % [tag, key[0] > 0.5, key[1], float(_dl(sweep[key], truth, moved).get("mean", -1))])
	print("L: %s (multi_sun %s) over %d px: unrelit %.2f, relit %.2f, relit without the rig's model %.2f mean |dL*| against the re-bake" % [
		tag, rig, int(e0.get("n", 0)), float(e0.get("mean", -1)), float(e1.get("mean", -1)), float(e2.get("mean", -1))])
	var l_max: float = L_ABS_MAX_PHONE.get(tag, 0.0) if DccTheme.is_phone() else 0.0
	_ok("L: %s the relight at least halves the error against a re-bake%s" % [tag, "" if l_max == 0.0 else ", or is within %.2f" % l_max],
		int(e0.get("n", 0)) > 1000 and float(e1["mean"]) <= maxf(0.5 * float(e0["mean"]), l_max),
		"%.2f vs %.2f" % [float(e1.get("mean", -1)), float(e0.get("mean", -1))])
	if rig:
		_ok("L: %s with the Painter rig on, modelling it brings the relight closer to the re-bake (by >= 5 %%)" % tag,
			float(e1["mean"]) <= 0.95 * float(e2["mean"]), "%.2f vs %.2f" % [float(e1["mean"]), float(e2["mean"])])
	else:
		_ok("L: %s with the Painter rig off, the rig's model changes nothing" % tag, int(_diff(relit, single)["max"]) == 0)

## Leg X's bars. `X_AGREE_MAX` (L* units): the tiled and one-pass pictures are the same camera cut differently, so only
## rasterisation at the cut differs (labelled judgement, above the measured value, below what a wrong offset gives).
## `X_DETAIL_GAIN`: the shot must carry more fine detail than the same shot at the screen's levels (`deeper` false), the
## picture a shot that only enlarged the screen's tiles would give. Measured 1.33 x oblique and 1.87 x top-down; the
## `shot_no_lod` mutant gives 1.00 (labelled judgement between them). The screen frame enlarged 2 x is printed too: it
## was the first reference and could not tell them apart (the mutant read 1.9 x it).
const X_AGREE_MAX := 1.0
const X_DETAIL_GAIN := 1.1

## B3's seam ratio across the stitch line before column (or row) `at` of `img`: mean |dL*| between the line's two
## sides over the mean of the same difference at the 8 neighbouring lines (4 each side).
func _seam_ratio(img: Image, at: int, vertical: bool) -> float:
	var n := img.get_height() if vertical else img.get_width()
	var step := func(k: int) -> float:
		var s := 0.0
		var c := 0
		for i in range(0, n, 2):
			var a := img.get_pixel(k - 1, i) if vertical else img.get_pixel(i, k - 1)
			var b := img.get_pixel(k, i) if vertical else img.get_pixel(i, k)
			s += absf(_lstar(a) - _lstar(b))
			c += 1
		return s / maxf(float(c), 1.0)
	var nb := 0.0
	for d in [-4, -3, -2, -1, 1, 2, 3, 4]:
		nb += float(step.call(at + d))
	return float(step.call(at)) / maxf(nb / 8.0, 1e-3)

## Mean |Laplacian| of L* over the picture (every 2nd pixel): its fine detail.
func _detail(img: Image) -> float:
	var s := 0.0
	var c := 0
	for y in range(1, img.get_height() - 1, 2):
		for x in range(1, img.get_width() - 1, 2):
			var l := 4.0 * _lstar(img.get_pixel(x, y)) - _lstar(img.get_pixel(x - 1, y)) - _lstar(img.get_pixel(x + 1, y)) \
				- _lstar(img.get_pixel(x, y - 1)) - _lstar(img.get_pixel(x, y + 1))
			s += absf(l)
			c += 1
	return s / maxf(float(c), 1.0)

func _leg_x() -> void:
	for pose in ["oblique", "top"]:
		if pose == "oblique":
			_aim(_peak, _fit_span / 16, 40.0, 30.0)
		else:
			_aim_top(_peak, _fit_span / 16)
		await _settle()
		var screen := await _shot3d("x_%s_screen.png" % pose)
		## The screen at the shot's levels (what a window twice the size would draw), for the eye: a level boundary the
		## shot shows is then the renderer's at that size, not the screenshot's.
		v._shot_scale = 2.0
		await _settle()
		await _shot3d("x_%s_screen_at_shot_levels.png" % pose)
		v._shot_scale = 1.0
		await _settle()
		var sv: Vector2i = v.subviewport().size
		var one: Dictionary = await v.screenshot_3d("", 2, 4096)
		## Six tiles, three along the longer side and two along the shorter (a phone's view is portrait): the tile edge is
		## the larger of the two cuts.
		var nc := 3 if sv.x >= sv.y else 2
		var nr := 5 - nc
		var tiled: Dictionary = await v.screenshot_3d("", 2, maxi(ceili(float(sv.x * 2) / nc), ceili(float(sv.y * 2) / nr)))
		_ok("X: %s both shots rendered at 2 x the view (%s)" % [pose, str(sv * 2)], bool(one.get("ok", false)) and bool(tiled.get("ok", false))
			and int(one["w"]) == sv.x * 2 and int(tiled["h"]) == sv.y * 2 and int(one["tiles"]) == 1 and int(tiled["tiles"]) == 6,
			"%s / %s" % [str(one.get("tiles", one.get("why"))), str(tiled.get("tiles", tiled.get("why")))])
		if not (bool(one.get("ok", false)) and bool(tiled.get("ok", false))):
			continue
		var a: Image = one["image"]
		var b: Image = tiled["image"]
		a.save_png(_out.path_join("x_%s_onepass.png" % pose))
		b.save_png(_out.path_join("x_%s_tiled.png" % pose))
		var agree := _dl(a, b, func(_x: int, _y: int) -> bool: return true)
		print("X: %s tiled vs one pass: mean |dL*| %.3f p99 %.3f over %d px (terrain settled before the shot: %s, %s)" % [pose, float(agree.get("mean", -1)), float(agree.get("p99", -1)), int(agree.get("n", 0)), one["settled"], tiled["settled"]])
		_ok("X: %s the tiled picture is the one-pass picture (mean |dL*| <= %.1f)" % [pose, X_AGREE_MAX], int(agree.get("n", 0)) > 1000 and float(agree["mean"]) <= X_AGREE_MAX,
			"%.3f" % float(agree.get("mean", -1)))
		var worst := 0.0
		var lines := []
		## The stitch lines where `screenshot_3d` cuts (its `full * k / n` split).
		for k in range(1, nc):
			lines.append([b.get_width() * k / nc, true])
		for k in range(1, nr):
			lines.append([b.get_height() * k / nr, false])
		for ln in lines:
			var r := _seam_ratio(b, int(ln[0]), bool(ln[1]))
			print("X: %s stitch %s %d seam ratio %.3f" % [pose, "column" if ln[1] else "row", ln[0], r])
			worst = maxf(worst, r)
		_ok("X: %s no seam on any stitch line (B3's seam ratio <= 1.5)" % pose, worst <= 1.5, "worst %.3f" % worst)
		var up := screen.duplicate()
		up.convert(Image.FORMAT_RGB8)
		up.resize(sv.x * 2, sv.y * 2, Image.INTERPOLATE_BILINEAR)
		var same: Dictionary = await v.screenshot_3d("", 2, 4096, false)
		var d_shot := _detail(a)
		var d_up := _detail(up)
		var d_same := _detail(same["image"]) if bool(same.get("ok", false)) else INF
		(same.get("image", Image.new()) as Image).save_png(_out.path_join("x_%s_screen_levels_2x.png" % pose))
		print("X: %s detail (mean |Laplacian L*|): shot %.3f, the same shot at the screen's levels %.3f, the screen enlarged %.3f" % [pose, d_shot, d_same, d_up])
		_ok("X: %s the shot gains detail over the same shot at the screen's levels (>= %.2f x)" % [pose, X_DETAIL_GAIN], d_shot >= X_DETAIL_GAIN * d_same,
			"%.3f vs %.3f" % [d_shot, d_same])
	## The file: written through the engine's sRGB PNG encoder, read back whole.
	var path := _out.path_join("x_written.png")
	var w: Dictionary = await v.screenshot_3d(path)
	var bytes := FileAccess.get_file_as_bytes(path)
	var back := Image.load_from_file(path)
	var srgb_at := -1
	for i in range(8, mini(bytes.size(), 4096) - 4):
		if bytes[i] == 0x73 and bytes[i + 1] == 0x52 and bytes[i + 2] == 0x47 and bytes[i + 3] == 0x42:
			srgb_at = i
			break
	_ok("X: the screenshot file is a PNG at 2 x the view with an sRGB chunk", bool(w.get("ok", false)) and back != null
		and back.get_width() == int(w["w"]) and back.get_height() == int(w["h"]) and srgb_at > 0,
		"%s %d bytes, sRGB chunk at byte %d" % [str(w.get("why", "")), bytes.size(), srgb_at])
	_leg_done("x")

func _leg_l() -> void:
	var wg: Object = app.bridge.get("world_gen")
	var looks: Array = app.bridge.looks()
	var start := String(app.bridge.look())
	_ok("L: the engine lists its looks", looks.size() >= 4, str(looks))
	print("L: Painter rig in this session: %s" % wg.get_npr().get("multi_sun"))
	## Each look's round re-bakes the world three times, so the default run takes the session's own look (and the rig
	## round below, which flips the Painter rig on it); `--full` every look.
	for lk in (looks if _full else [start]):
		_ok("L: look '%s' selected" % lk, app.bridge.set_look(String(lk)))
		app.viewport.refresh()
		v.world_changed()
		await _settle()
		await _look_round(String(lk).to_lower().replace(" ", "_"))
	app.bridge.set_look(start)
	var was := bool(wg.get_npr().get("multi_sun", false))
	wg.set_npr({"multi_sun": not was})
	app.viewport.refresh()
	v.world_changed()
	await _settle()
	await _look_round("%s_rig_%s" % [start.to_lower().replace(" ", "_"), "on" if not was else "off"])
	wg.set_npr({"multi_sun": was})
	app.viewport.refresh()
	v.world_changed()
	await _settle()
	_leg_done("l")

# -- input ------------------------------------------------------------------------

func _press(p: Vector2) -> void:
	if _touch:
		## The host is the main window, so the engine makes the emulated mouse twin from this touch itself (`MISTAKES.md`, "Send a finger from a probe through `push_input`"); a hand-made mouse event as well pressed twice.
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		Input.parse_input_event(t)
	else:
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
		## The host is the main window, so the engine makes the emulated mouse twin from this touch itself (`MISTAKES.md`, "Send a finger from a probe through `push_input`"); a hand-made mouse event as well pressed twice.
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		Input.parse_input_event(d)
	else:
		var m := InputEventMouseMotion.new()
		m.position = p
		m.global_position = p
		m.relative = p - from
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		Input.parse_input_event(m)
	await _frames(2)

func _release(p: Vector2) -> void:
	if _touch:
		## The host is the main window, so the engine makes the emulated mouse twin from this touch itself (`MISTAKES.md`, "Send a finger from a probe through `push_input`"); a hand-made mouse event as well pressed twice.
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		Input.parse_input_event(t)
	else:
		var m := InputEventMouseButton.new()
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = false
		m.position = p
		m.global_position = p
		Input.parse_input_event(m)
	await _frames(3)
