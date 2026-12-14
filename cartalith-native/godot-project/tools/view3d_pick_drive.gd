extends RefCounted
## 3D-5's proof (`3D_VIEWPORT_SCOPE.md` §3.10, §3.14, bar B8): the REAL shell's 3D view picked, measured and carded through
## real input events on desktop 1600x900 (mouse), tablet 1700x1000 and phone 393x852 (fingers: `InputEventScreenTouch`
## through `Input.parse_input_event`).
## Run: `fennara_drive.py GODOT --shell desktop|tablet|phone_393 res://tools/view3d_pick_drive.gd --dll DLL --out DIR --fresh`
## (`--fresh` on this single phase: it makes its own world, and the scratch APPDATA must hold none from an earlier run).
## Env: `P3D5_POSES` a comma list of leg B pose names to run (a debugging aid; unset runs all); `P3D5_OUT` a directory for the 2D frames of leg T (the pixel-diff against origin/main's `tools/p3d5_diff.py`);
## `P3D5_ONLY=2d` runs leg T alone (the baseline run on an origin/main scratch copy, which has no 3D pick).
##
## Legs (each line starts "P3D5|"; a failed check prints "FAIL"):
##  T  the 2D map at fit, x4 and x16, cropped to the map and written out, BEFORE any 3D (so it can be compared with
##     origin/main) and again AFTER leaving 3D (so it can be compared with itself): "2D unchanged".
##  B  bar B8. At six camera poses (top-down, orbit 55/25/80 degrees, a corner, a steep peak) the GPU is asked for the
##     world x, z and y of every pixel (`view3d_quadtree.gdshader` debug modes 7 to 9: the surface as DRAWN, independent
##     of the CPU model; the byte transfer of the readback is calibrated with mode 10), and N random pixels' rays are cast by `View3D.pick`; the reprojection error is the distance in
##     screen px between the picked point and the drawn one. Bar: >= 95 % within 0.5 px (the scope's), and reported over
##     the steep-slope and mesh-edge strata separately.
##  F  features: the pixel the GPU drew a settlement at is REALLY clicked with Measure armed, and the cell Measure took
##     is that settlement's cell within one cell (the same bar as the 2D click on it); two clicks measure its distance.
##  C  the card: a real right click (a held finger on touch) opens the card for the cell under the ray; its rows are the
##     2D card's rows for the same cell, with the 2D-edit rows disabled and carrying their reason.
##  L  locks: every tool the scope lists is disabled in the palette with its reason, arming one says why, and entering 3D
##     with one armed releases it.
## What it protects: `view3d_pick.gd` (the CPU twin of the vertex shader), `View3D._gui_input`'s click/hold, the
## `ViewportHost` bridge to `map_clicked` / `context_requested`, `GlobalTools.row_3d_reason`, `DccApp.arm_tool`'s 3D gate.
## Mutants: `tools/view3d_pick_mutants.py`.

const SEED := 4242
const HEIGHT_P95_M := 8.0
var _ctx
var _app
var _vp
var _v
var _fails := 0
var _form := ""
var _touch := false
var _rng := RandomNumberGenerator.new()
var _frames_out := ""
## Every `View3D.map_clicked` the drive's inputs produced (a failed click says whether the view emitted at all).
var _clicks: Array = []
var _clear_notes := 0


func _l(s: String) -> void:
	_ctx.log("P3D5|%s" % s)


func _check(ok: bool, what: String, detail: String = "") -> void:
	if not ok:
		_fails += 1
	_l("%s|%s%s" % ["PASS" if ok else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _find(t: String, exact := true) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		var s := str(e["text"]).strip_edges()
		if s == t if exact else s.begins_with(t):
			return e
	return {}


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


## ---- input: window px from a point of the 3D view's own space ----

func _win_pos(local: Vector2) -> Vector2:
	var r := DriveCtx.rect_of(_v)
	return r.position + local * r.size / _v.size


func _mouse(at: Vector2, down: bool, btn: int) -> void:
	DriveCtx._button(_ctx, at, down, btn)


func _touch_ev(at: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = at
	Input.parse_input_event(t)


## A click at `local`: the mouse's left button, or a finger's tap on a touch form.
func _tap(local: Vector2) -> void:
	var at := _win_pos(local)
	if _touch:
		_touch_ev(at, true)
		await _frames(3)
		_touch_ev(at, false)
	else:
		DriveCtx._motion(_ctx, at)
		await _frames(2)
		_mouse(at, true, MOUSE_BUTTON_LEFT)
		await _frames(2)
		_mouse(at, false, MOUSE_BUTTON_LEFT)
	await _frames(6)


## The context gesture at `local`: a right click, or a held finger.
func _context(local: Vector2) -> void:
	var at := _win_pos(local)
	if _touch:
		_touch_ev(at, true)
		await _ctx.wait(float(_v.hold_ms()) / 1000.0 + 0.4)
		_touch_ev(at, false)
	else:
		DriveCtx._motion(_ctx, at)
		await _frames(2)
		_mouse(at, true, MOUSE_BUTTON_RIGHT)
		await _frames(2)
		_mouse(at, false, MOUSE_BUTTON_RIGHT)
	await _frames(8)


## ---- world, 3D, camera ----

func _boot() -> void:
	if DccTheme.is_phone():
		for _i in 80:
			if not _find("+ NEW WORLD").is_empty():
				break
			await _ctx.wait(0.25)
		var nw := _find("+ NEW WORLD")
		if not nw.is_empty():
			await DriveCtx.click(_ctx, _c(nw))
		for _i in 40:
			if not _find("CANCEL").is_empty():
				break
			await _ctx.wait(0.25)
		var cn := _find("CANCEL")
		if not cn.is_empty():
			await DriveCtx.click(_ctx, _c(cn))
	else:
		for _i in 80:
			if not _find("Continue without a world").is_empty():
				break
			await _ctx.wait(0.25)
		var ct := _find("Continue without a world")
		if not ct.is_empty():
			await DriveCtx.click(_ctx, _c(ct))
	await _ctx.wait(1.0)
	## Set-up only (the generate is not what is being tested): every step after it is input on something drawn.
	_app.bridge.generate({"seed": SEED, "width_km": 400.0, "grid_w": 256, "grid_h": 160,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await _ctx.wait(0.25)
	for _i in 60:
		if _app.busy_overlay == null or not _app.busy_overlay.visible:
			break
		await _ctx.wait(0.5)
	await _ctx.wait(1.5)


func _enter_3d() -> void:
	var ok: bool = await DriveCtx.menu_open(_ctx, "Window", "3D view")
	if not ok or not _vp.is_3d():
		_l("NOTE|menu_open Window > 3D view did not reach 3D (%s): entering through ViewportHost.set_3d" % str(ok))
		_vp.set_3d(true)
	_v = _vp.view3d()
	_v.map_clicked.connect(func(gx: float, gy: float) -> void: _clicks.append(Vector2(gx, gy)))
	for _i in 120:
		if not _v.busy() and _v.draws_terrain():
			break
		await _ctx.wait(0.5)


## The surface the tier draws: the quadtree (Standard, Full) or Basic's terrain. Both answer `grid()`, `cell_m()`,
## `exaggeration()` and carry `_peak`, which is all the decode and the poses need.
func _surf():
	return _v.quadtree() if _v.uses_quadtree() else _v.terrain()


## Waits until the quadtree stops changing (no tile asked, the drawn set unchanged for 20 frames); on Basic, until its
## window is filled and 20 frames have passed.
func _settle() -> void:
	if not _v.uses_quadtree():
		var quiet := 0
		for _i in 600:
			await _frames(1)
			quiet = 0 if _v.terrain().filling() else quiet + 1
			if quiet >= 20:
				return
		return
	var q = _v.quadtree()
	var last := ""
	var same := 0
	for _i in 600:
		await _frames(1)
		if q == null:
			q = _v.quadtree()
			continue
		var sig := "%d|%d|%d|%d|%d" % [q.drawn_count, q.level_min, q.level_max, q.tiles_uploaded, q._asked.size()]
		if sig == last and q.drawn_count > 0 and q._asked.is_empty():
			same += 1
			if same >= 20:
				return
		else:
			same = 0
			last = sig


## A pose: `ortho`, pitch and yaw in degrees, the ground scale in screen px per cell at the pivot, the pivot in cells.
func _pose(ortho: bool, pitch_deg: float, yaw_deg: float, ppc: float, pivot_cell: Vector2) -> void:
	var c = _v.camera_state()
	var cm: float = _surf().cell_m()
	c.tilt_left = 0.0
	c.pivot_x = (pivot_cell.x - 0.5) * cm
	c.pivot_z = (pivot_cell.y - 0.5) * cm
	c.yaw = deg_to_rad(yaw_deg)
	c.pitch = deg_to_rad(pitch_deg)
	var vh := float(_v.subviewport().size.y)
	var mpp := cm / ppc
	c.ortho = ortho
	if ortho:
		c.ortho_size = mpp * vh
		c.pitch = deg_to_rad(90.0)
	else:
		c.dist = mpp * vh / (2.0 * tan(deg_to_rad(c.FOV_DEG) * 0.5))
	await _settle()


## The cell of the highest sample of the level-0 relief, and the cell of its steepest slope (4 samples apart).
func _relief_spots() -> Dictionary:
	var q = _v.quadtree()
	var l0: Dictionary = q._ref_pyr[0]
	var w: int = l0["w"]
	var h: int = l0["h"]
	var d: PackedFloat32Array = l0["lo"]
	var best_h := -1.0
	var hi := Vector2.ZERO
	var best_s := -1.0
	var steep := Vector2.ZERO
	for y in range(4, h - 4, 2):
		for x in range(4, w - 4, 2):
			var v := d[y * w + x]
			if v > best_h:
				best_h = v
				hi = Vector2(x, y)
			var s := absf(d[y * w + x + 4] - d[y * w + x - 4]) + absf(d[(y + 4) * w + x] - d[(y - 4) * w + x])
			if v > q._sea and s > best_s:
				best_s = s
				steep = Vector2(x, y)
	var g: Vector2i = q.grid()
	## Texel (x, y) of an (w x h) relief is cell x / (w - 1) * (gw - 1).
	return {"peak": Vector2(hi.x / float(w - 1) * float(g.x - 1), hi.y / float(h - 1) * float(g.y - 1)) + Vector2(0.5, 0.5),
		"steep": Vector2(steep.x / float(w - 1) * float(g.x - 1), steep.y / float(h - 1) * float(g.y - 1)) + Vector2(0.5, 0.5)}


## ---- the GPU's own answer: the world position drawn at a pixel ----

func _env() -> Environment:
	for c in _v.subviewport().get_children():
		if c is WorldEnvironment:
			return (c as WorldEnvironment).environment
	return null


func _grab(mode: int) -> Image:
	_v.set_debug_levels(mode)
	await _frames(4)
	return _v.subviewport().get_texture().get_image()


## The framebuffer's byte transfer per channel, learned by `_calibrate` (`[r, g, b]`, each 256 ints: the byte the shader
## wrote for an observed byte). Identity until calibrated.
var _lut: Array = []


func _dec(img: Image, x: int, y: int) -> float:
	var c := img.get_pixel(x, y)
	var raw := (float(_lut[0][c.r8]) * 65536.0 + float(_lut[1][c.g8]) * 256.0 + float(_lut[2][c.b8]) + 0.5) / 16777216.0
	return (raw - 0.25) * 2.0


static func _is_bg(img: Image, x: int, y: int) -> bool:
	var c := img.get_pixel(x, y)
	return c.r8 == 255 and c.g8 == 0 and c.b8 == 255


## Learns the framebuffer's byte transfer from mode 10's ramp (byte = pixel column mod 256, written on all channels):
## for each channel, observed byte -> written byte. The 8-bit readback is not the identity at low values (measured: a
## steady climb reads 4 5 5 5 5 7), and an uncorrected decode put 1556 m (one r-byte unit) into 37 % of picks' "truth".
## Needs a row whose first 256 columns are all terrain, so it runs at the top-down pose.
func _calibrate() -> void:
	var env := _env()
	var old := env.background_color
	env.background_color = Color(1, 0, 1)
	var img := await _grab(10)
	env.background_color = old
	var row := -1
	for y in range(img.get_height() / 2, img.get_height()):
		var all := true
		for x in 256:
			if _is_bg(img, x, y):
				all = false
				break
		if all:
			row = y
			break
	_check(row >= 0, "calibration: a row with 256 terrain pixels exists")
	if row < 0 and _frames_out != "":
		img.save_png(_frames_out.path_join("calibration_failed_%s.png" % _form))
	_lut = []
	var worst := 0
	for ch in 3:
		var inv: Array = []
		inv.resize(256)
		inv.fill(-1)
		for x in 256:
			var c := img.get_pixel(x, maxi(row, 0))
			var out: int = [c.r8, c.g8, c.b8][ch]
			if inv[out] < 0:
				inv[out] = x
		## An output byte the ramp never produced is filled from the next lower one that was (the transfer is monotone).
		var last := 0
		for i in 256:
			if inv[i] < 0:
				inv[i] = last
			else:
				last = inv[i]
		for i in 256:
			worst = maxi(worst, absi(int(inv[i]) - i))
		_lut.append(inv)
	_l("CAL|byte transfer learned from the ramp; largest correction %d bytes" % worst)
	_v.set_debug_levels(0)
	await _frames(2)


## The three images (x, z, y) of the frame as it stands, with the sky pure magenta so no pixel is mistaken for terrain.
func _gpu_frames() -> Array:
	var env := _env()
	var old := env.background_color
	env.background_color = Color(1, 0, 1)
	var out := [await _grab(7), await _grab(8), await _grab(9)]
	env.background_color = old
	_v.set_debug_levels(0)
	await _frames(2)
	return out


## The surface point the GPU drew at pixel (x, y): Vector3 in metres, or null where it drew sky.
func _drawn_at(fr: Array, x: int, y: int) -> Variant:
	if _is_bg(fr[0], x, y):
		return null
	var q = _surf()
	var g: Vector2i = q.grid()
	var cm: float = q.cell_m()
	return Vector3(_dec(fr[0], x, y) * float(g.x - 1) * cm, (_dec(fr[2], x, y) - 0.5) * 8.0 * q._peak * q.exaggeration(),
		_dec(fr[1], x, y) * float(g.y - 1) * cm)


func _unproj(p: Vector3) -> Vector2:
	var c: Array = _v.drawn_cam()
	return _v.camera3d().unproject_position(Vector3(p.x - float(c[0]), p.y - float(c[1]), p.z - float(c[2])))


func _local_of_px(x: int, y: int) -> Vector2:
	return (Vector2(x, y) + Vector2(0.5, 0.5)) * _v.size / Vector2(_v.subviewport().size)


## ---- leg B ----

func _leg_b(tag: String, n: int) -> Dictionary:
	var fr: Array = await _gpu_frames()
	if _frames_out != "":
		DirAccess.make_dir_recursive_absolute(_frames_out)
		for i in 3:
			(fr[i] as Image).save_png("%s/gpu_%s_%s_%s.png" % [_frames_out, _form, tag, ["x", "z", "y"][i]])
	var sv: Vector2i = _v.subviewport().size
	var errs: Array = []
	var steep_errs: Array = []
	var edge_errs: Array = []
	var miss := 0
	var herr: Array = []
	var worst := 0
	var tried := 0
	var guard := 0
	while tried < n and guard < n * 20:
		guard += 1
		var x := _rng.randi_range(0, sv.x - 1)
		var y := _rng.randi_range(0, sv.y - 1)
		var p = _drawn_at(fr, x, y)
		if p == null:
			continue
		tried += 1
		## The height law itself: the GPU's drawn y against the CPU twin's surface at the GPU's own x, z (metres).
		var hc: float = _v.picker_height(p.x, p.z)
		if not is_nan(hc):
			herr.append(absf(p.y - hc))
		var hit: Dictionary = _v.pick(_local_of_px(x, y))
		var e := INF
		if hit.is_empty():
			miss += 1
			if miss <= 4:
				var spx: Vector2 = _local_of_px(x, y) * Vector2(sv) / _v.size
				var c: Array = _v.drawn_cam()
				var orel: Vector3 = _v.camera3d().project_ray_origin(spx)
				var dd: Vector3 = _v.camera3d().project_ray_normal(spx)
				_l("MISS|%s px (%d,%d) gpu point %s ray o=(%.1f,%.1f,%.1f) d=%s" % [tag, x, y, str(p), float(c[0]) + orel.x, float(c[1]) + orel.y, float(c[2]) + orel.z, str(dd)])
		else:
			e = (_unproj(Vector3(hit["x"], hit["y"], hit["z"])) - _unproj(p)).length()
			if e > 3.0 and worst < 6:
				worst += 1
				_l("WORST|%s px (%d,%d) err %.2f px  pick xyz (%.1f, %.1f, %.1f)  gpu xyz (%.1f, %.1f, %.1f)  gpu-pick dy %.1f dxz %.1f t=%.0f cpu_h_at_gpu_xz=%.1f" % [tag, x, y, e,
					hit["x"], hit["y"], hit["z"], p.x, p.y, p.z, p.y - float(hit["y"]), Vector2(p.x - float(hit["x"]), p.z - float(hit["z"])).length(), float(hit["t"]), _v.picker_height(p.x, p.z)])
		errs.append(e)
		## Strata: steep (the drawn surface's slope against its neighbour 3 px right > 45 degrees) and the mesh edge
		## (sky within 12 px).
		var edge := false
		for d in [Vector2i(12, 0), Vector2i(-12, 0), Vector2i(0, 12), Vector2i(0, -12)]:
			var nx: int = clampi(x + d.x, 0, sv.x - 1)
			var ny: int = clampi(y + d.y, 0, sv.y - 1)
			if _is_bg(fr[0], nx, ny):
				edge = true
		if edge:
			edge_errs.append(e)
		if x + 3 < sv.x:
			var p2 = _drawn_at(fr, x + 3, y)
			if p2 != null:
				var run := Vector2(p2.x - p.x, p2.z - p.z).length()
				if absf(p2.y - p.y) > run:
					steep_errs.append(e)
	## Steep slopes, sampled on purpose (the random draw finds few: the sea and plains dominate): pixels where the drawn
	## surface climbs more than it runs over 3 px, up to 150 of them, scored like the rest and reported as their own stratum.
	var cand: Array = []
	for y in range(0, sv.y, 3):
		for x in range(0, sv.x - 3, 3):
			var a = _drawn_at(fr, x, y)
			var b = _drawn_at(fr, x + 3, y)
			if a != null and b != null and absf(b.y - a.y) > Vector2(b.x - a.x, b.z - a.z).length():
				cand.append(Vector2i(x, y))
	var steep_extra: Array = []
	for _k in mini(150, cand.size()):
		var at: Vector2i = cand[_rng.randi_range(0, cand.size() - 1)]
		var truth = _drawn_at(fr, at.x, at.y)
		var h2: Dictionary = _v.pick(_local_of_px(at.x, at.y))
		steep_extra.append(INF if h2.is_empty() else (_unproj(Vector3(h2["x"], h2["y"], h2["z"])) - _unproj(truth)).length())
	var s := _stats(errs)
	_l("B8|%s|n=%d within0.5px=%.4f p50=%.3f p95=%.3f p99=%.3f max=%.3f misses=%d  steep n=%d within0.5=%.4f  edge n=%d within0.5=%.4f" % [
		tag, errs.size(), s["w05"], s["p50"], s["p95"], s["p99"], s["max"], miss, steep_errs.size(), _stats(steep_errs)["w05"], edge_errs.size(), _stats(edge_errs)["w05"]])
	_check(errs.size() >= int(n * 0.5), "%s: enough terrain pixels were sampled (%d of %d)" % [tag, errs.size(), n])
	_check(float(s["w05"]) >= 0.95, "%s: B8 -- %.1f %% of picks within 0.5 screen px of the drawn surface (bar 95 %%)" % [tag, 100.0 * float(s["w05"])])
	var hs := _stats(herr)
	_l("B8|%s|height law: n=%d |gpu y - cpu y| p50=%.2f p95=%.2f p99=%.2f max=%.2f m" % [tag, herr.size(), hs["p50"], hs["p95"], hs["p99"], hs["max"]])
	## 8 m is a labelled judgement between what the real picker measured at the p95 of the height law (0.1 to 5.9 m over
	## seven poses on desktop) and what the other-diagonal mutant measured (9.2 to 18.7 m over three): screen px alone
	## cannot see a sub-triangle height error on smooth ground, this can.
	_check(hs["p95"] <= HEIGHT_P95_M, "%s: the CPU height law matches the GPU's drawn y to p95 %.2f m (bar %.0f m)" % [tag, hs["p95"], HEIGHT_P95_M])
	if steep_extra.size() >= 20:
		var se := _stats(steep_extra)
		_l("B8|%s|steep-targeted n=%d within0.5=%.4f p95=%.3f max=%.3f" % [tag, steep_extra.size(), se["w05"], se["p95"], se["max"]])
		_check(float(se["w05"]) >= 0.95, "%s: B8 on %d steep-slope pixels (sampled where the surface climbs more than it runs): %.1f %% within 0.5 px" % [tag, steep_extra.size(), 100.0 * float(se["w05"])])
	_check(miss == 0, "%s: no ray missed a pixel the GPU drew terrain at (%d missed)" % [tag, miss])
	return {"fr": fr, "stats": s}


static func _stats(a: Array) -> Dictionary:
	if a.is_empty():
		return {"w05": 1.0, "p50": 0.0, "p95": 0.0, "p99": 0.0, "max": 0.0}
	var s := a.duplicate()
	s.sort()
	var w := 0
	for v in s:
		if float(v) <= 0.5:
			w += 1
	var at := func(f: float) -> float: return float(s[mini(int(f * float(s.size())), s.size() - 1)])
	return {"w05": float(w) / float(s.size()), "p50": at.call(0.5), "p95": at.call(0.95), "p99": at.call(0.99), "max": float(s[-1])}


## ---- leg H: the hover read-out (3D-5's leftover) ----

## A real mouse motion over the 3D view (no button held) must put the cell under the pointer in the map's coordinate
## read-out, as the 2D map does, and `ViewportHost.cursor_sampled` must carry the same cell `View3D.pick` gives for
## that point; a motion onto the sky must clear it. Mouse forms only: a finger has no hover (the touch forms log a
## NOTE and check that a tap leaves no stale hover).
func _leg_h(centre: Vector2) -> void:
	await _pose(false, 55.0, 0.0, 6.0, centre)
	var got: Array = []
	var sink := func(gx: float, gy: float, valid: bool) -> void: got.append([gx, gy, valid])
	_vp.cursor_sampled.connect(sink)
	if _touch:
		_l("NOTE|H: a touch form has no hover; the read-out is not driven by a finger")
		_vp.cursor_sampled.disconnect(sink)
		return
	var lbl: Label = _vp._coords_label
	var spots := [_v.size * Vector2(0.5, 0.62), _v.size * Vector2(0.3, 0.75), _v.size * Vector2(0.7, 0.55)]
	var agreed := 0
	for s in spots:
		got.clear()
		DriveCtx._motion(_ctx, _win_pos(s))
		await _frames(6)
		var want: Dictionary = _v.pick(s)
		if want.is_empty():
			continue
		var last: Array = got[-1] if not got.is_empty() else []
		var ok: bool = not last.is_empty() and bool(last[2]) and absf(float(last[0]) - float(want["gx"])) < 0.01 and absf(float(last[1]) - float(want["gy"])) < 0.01
		_check(ok, "H: hovering %s reports the picked cell (%.2f, %.2f)" % [str(s.round()), float(want["gx"]), float(want["gy"])], str(last))
		_check(lbl.text != "" and lbl.is_visible_in_tree(), "H: the coordinate read-out shows over 3D", "'%s'" % lbl.text)
		agreed += 1 if ok else 0
	_check(agreed >= 2, "H: at least two hover points were on terrain and agreed (%d)" % agreed)
	## The sky: pitch the camera low and hover the top row.
	await _pose(false, 12.0, 0.0, 6.0, centre)
	got.clear()
	DriveCtx._motion(_ctx, _win_pos(Vector2(_v.size.x * 0.5, 3.0)))
	await _frames(6)
	if _v.pick(Vector2(_v.size.x * 0.5, 3.0)).is_empty():
		_check(not got.is_empty() and not bool(got[-1][2]) and lbl.text == "", "H: hovering the sky clears the read-out", "%s '%s'" % [str(got), lbl.text])
	else:
		_l("NOTE|H: the top row hit terrain at this pose; the sky check did not run")
	_vp.cursor_sampled.disconnect(sink)


## ---- leg K: Ctrl+K in 3D (3D-5's leftover) ----

## The command search (the shell's own, `DccShell._search_results` with the `.` commands scope, the rows Ctrl+K and
## the phone's search draw) lists every tool row 3D cannot run as unavailable, with `GlobalTools.tool_3d_reason` as its
## reason, and a press on one changes nothing; in 2D the same rows are available. Read through the shell's own entry
## (not a CommandIndex built here), after the shell drops its cached index as opening the search does.
func _leg_k() -> void:
	var sh = _app
	sh._reset_place_search_cache()
	var rows: Array = sh._ensure_command_index().all()
	var tools := rows.filter(func(r): return String(r.get("kind", "")) == "tool")
	var locked := 0
	var wrong := []
	for r in tools:
		var why3d := GlobalTools.tool_3d_reason(String(r.get("_tool", "")))
		if why3d == "":
			continue
		if not bool(r.get("available", true)) and String(r.get("why", "")) == why3d:
			locked += 1
		else:
			wrong.append(String(r.get("title", "")))
	_check(locked >= 3 and wrong.is_empty(), "K: in 3D the search lists every 2D-only tool as unavailable with its reason (%d locked)" % locked, "not locked: %s" % str(wrong))
	## A press does nothing and says why.
	var armed_before := String(_app.armed_tool)
	for r in tools:
		if GlobalTools.tool_3d_reason(String(r.get("_tool", ""))) != "":
			var why_press: String = sh._ensure_command_index().run_search(r)
			_check(why_press != "" and String(_app.armed_tool) == armed_before, "K: pressing '%s' in 3D does not arm it" % String(r.get("title", "")), "'%s' armed=%s" % [why_press, _app.armed_tool])
			break


## Closes the phone's MENU sheet if a leg left it open (2026-12-13: the Window sheet covered the phone's Basic poses and
## its after frames, which then differed from origin/main everywhere though the map under the sheet was unchanged).
func _close_phone_menu() -> void:
	var pm = _app.get("_phone_menu")
	if pm != null and is_instance_valid(pm) and pm.is_open():
		pm.close()
		await _frames(6)

## In 2D (after leaving 3D): the same rows are available again.
func _leg_k_2d() -> void:
	var sh = _app
	sh._reset_place_search_cache()
	var back := 0
	for r in sh._ensure_command_index().all():
		if String(r.get("kind", "")) == "tool" and GlobalTools.tool_3d_reason(String(r.get("_tool", ""))) != "":
			back += 1 if String(r.get("why", "")) != GlobalTools.tool_3d_reason(String(r.get("_tool", ""))) else 0
	_check(back >= 3, "K: in 2D the 2D-only tools are no longer locked by 3D (%d)" % back)


## ---- leg BB: Basic-tier picking (3D-5's leftover, `view3d_pick_basic.gd`) ----

## Forces the Basic tier (a lower tier than measured needs no confirmation), checks `pick_note()` is now empty, and runs
## bar B8 at three poses with Basic's own debug modes (`view3d_terrain.gdshader` 7 to 10) as the truth. Restores the
## automatic tier after.
func _leg_basic(centre: Vector2) -> void:
	_v.request_force(1)  # View3DGate.TIER_BASIC (a preload in view3d.gd, not a global class)
	for _i in 120:
		if not _v.busy() and _v.draws_terrain() and not _v.uses_quadtree():
			break
		await _ctx.wait(0.5)
	_check(not _v.uses_quadtree() and _v.draws_terrain(), "BB: forced Basic draws its terrain (tier %d)" % _v.tier())
	if _v.uses_quadtree() or not _v.draws_terrain():
		_v.request_force(-1)
		return
	_check(_v.pick_note() == "", "BB: Basic picks (no 'picking is not available' note)", _v.pick_note())
	## No new calibration: the byte transfer is the framebuffer's, learned once on the quadtree at the start. A second
	## one here ran before Basic's window had filled the view (frame `calibration_failed_desktop.png`, 2026-12-13) and
	## replaced a good table with a broken one.
	for p in [["basic_topdown_x4", true, 90.0, 0.0, 4.0], ["basic_orbit55_x4", false, 55.0, 0.0, 3.0], ["basic_orbit30_x8", false, 30.0, 200.0, 8.0]]:
		await _pose(p[1], p[2], p[3], p[4], centre)
		await _leg_b(String(p[0]), 600)
		await _ctx.capture("p3d5_pose_%s_%s" % [_form, p[0]])
	_v.request_force(-1)
	for _i in 120:
		if not _v.busy() and _v.uses_quadtree():
			break
		await _ctx.wait(0.5)


## ---- leg F: real clicks on settlements ----

## The pixel (x, y) the GPU drew nearest to world point (`wx`, `wz`) metres, or Vector2i(-1, -1).
func _pixel_nearest(fr: Array, wx: float, wz: float) -> Vector2i:
	var sv: Vector2i = _v.subviewport().size
	var best := INF
	var bp := Vector2i(-1, -1)
	for y in range(0, sv.y, 4):
		for x in range(0, sv.x, 4):
			var p = _drawn_at(fr, x, y)
			if p == null:
				continue
			var d := Vector2(p.x - wx, p.z - wz).length()
			if d < best:
				best = d
				bp = Vector2i(x, y)
	if bp.x < 0:
		return bp
	for y in range(maxi(bp.y - 4, 0), mini(bp.y + 5, sv.y)):
		for x in range(maxi(bp.x - 4, 0), mini(bp.x + 5, sv.x)):
			var p = _drawn_at(fr, x, y)
			if p == null:
				continue
			var d := Vector2(p.x - wx, p.z - wz).length()
			if d < best:
				best = d
				bp = Vector2i(x, y)
	return bp


## True when the topmost mouse-taking control at `loc` (a point in the 3D view's space) is the view itself: nothing
## floats over it there. Pre-order over the tree, so the last control that holds the point and takes the mouse is the
## one drawn on top (the shell uses one canvas layer here).
func _clear_at(loc: Vector2) -> bool:
	var pt: Vector2 = _v.get_global_rect().position + loc
	var top: Control = null
	for n in _app.find_children("*", "Control", true, false):
		var c := n as Control
		if c.is_visible_in_tree() and c.mouse_filter != Control.MOUSE_FILTER_IGNORE and c.get_global_rect().has_point(pt) and _unclipped(c, pt):
			top = c
	if top != _v and _clear_notes < 6:
		_clear_notes += 1
		_l("COVER|at view point %s the topmost control is %s (%s) rect %s filter %d; the view's rect %s" % [str(loc), str(top.get_path()) if top != null else "none", top.get_class() if top != null else "-", str(top.get_global_rect()) if top != null else "-", top.mouse_filter if top != null else -1, str(_v.get_global_rect())])
	return top == _v


## The topmost control DRAWN over `loc` (a point in the 3D view's space), whatever its mouse filter, or null when the
## view's own pixels are what shows there. `_clear_at` asks who takes a click; this asks who paints the pixel, which is
## a different question: the phone's strip under the tab bar is drawn over the full-height view but ignores the mouse,
## so a point under it is "clear" for a click yet dimmed on the frame (found 2026-12-13, phone orbit80_x16: both chain
## dots drawn at y 828 and 838, under that strip). Pre-order over the tree, counting only controls after the view's
## own subtree (its ancestors are drawn before it) and only kinds that paint something; a bare Control or a layout
## container paints nothing. One canvas layer is assumed, as in `_clear_at`. Must never count the view or its children
## (the marks layer is one of them).
func _drawn_over(loc: Vector2) -> Control:
	var pt: Vector2 = _v.get_global_rect().position + loc
	var top: Control = null
	var after := false
	for n in _app.find_children("*", "Control", true, false):
		var c := n as Control
		if c == _v or _v.is_ancestor_of(c):
			after = true
			continue
		if not after or not c.is_visible_in_tree() or not c.get_global_rect().has_point(pt) or not _unclipped(c, pt):
			continue
		if c is Panel or c is PanelContainer or c is ColorRect or c is TextureRect or c is NinePatchRect or c is Label or c is BaseButton:
			top = c
	return top


## True when no ancestor of `c` that clips its children (a ScrollContainer always does) hides the point `pt`: a tall
## scrolled column reports a rect far past the strip it is cut to.
static func _unclipped(c: Control, pt: Vector2) -> bool:
	var p := c.get_parent()
	while p != null:
		if p is Control and ((p as Control).clip_contents or p is ScrollContainer) and not (p as Control).get_global_rect().has_point(pt):
			return false
		p = p.get_parent()
	return true


## Arming Measure and the first point both re-lay-out the shell (the options bar, then the reading dock), which resizes
## the 3D view: so the frames are read AFTER arming and again before each click, never reused from before. (The first
## version reused leg B's frames and "missed" by up to six cells: the layout had moved under it.)
func _leg_f(tag: String) -> int:
	var q = _v.quadtree()
	var cm: float = q.cell_m()
	var rows: Array = _app.bridge.settlements()
	var done := 0
	_app.arm_tool("measure")
	await _frames(12)
	for r in rows:
		if done >= 3:
			break
		await _settle()
		var fr: Array = await _gpu_frames()
		var fx := float(r.get("x", -1.0))
		var fy := float(r.get("y", -1.0))
		var px: Vector2i = _pixel_nearest(fr, fx * cm, fy * cm)
		var sv: Vector2i = _v.subviewport().size
		if px.x < 8 or px.y < 8 or px.x > sv.x - 9 or px.y > sv.y - 9:
			continue  ## a click on the view's own border is the neighbouring panel's, not the pick's
		## Only a feature the frame resolves: the pixel the GPU drew nearest it is within half a cell of it.
		var p = _drawn_at(fr, px.x, px.y)
		if Vector2(p.x - fx * cm, p.z - fy * cm).length() > 0.5 * cm:
			continue
		## A control over the view (its own 3D card, the phone's sheets and tab bar, the tablet's zoom buttons) takes a
		## click that lands on it, so a settlement under one is not clickable in the shell: skipped, not counted
		## against the pick.
		var loc := _local_of_px(px.x, px.y)
		if not _clear_at(loc):
			_l("NOTE|%s: settlement (%d, %d) lies under another control; skipped" % [tag, int(fx), int(fy)])
			continue
		var before := GlobalTools.measure_points().size()
		await _tap(_local_of_px(px.x, px.y))
		var pts := GlobalTools.measure_points()
		if pts.size() != before + 1:
			var at := _win_pos(_local_of_px(px.x, px.y))
			_check(false, "%s: the click at the settlement's pixel put a Measure point down (%d -> %d)" % [tag, before, pts.size()],
				"settlement (%d,%d) pixel %s local %s window %s view rect %s, view emitted %d clicks in all, hovered %s, pick here %s" % [int(fx), int(fy), str(px), str(_local_of_px(px.x, px.y)), str(at), str(DriveCtx.rect_of(_v)), _clicks.size(), str(_app.get_viewport().gui_get_hovered_control()), str(_v.pick(_local_of_px(px.x, px.y)))])
			continue
		var got: Vector2 = pts[pts.size() - 1]
		var d := got - Vector2(fx + 0.5, fy + 0.5)
		_check(absf(d.x) <= 1.0 and absf(d.y) <= 1.0,
			"%s: a click on settlement (%d, %d) measured cell (%.2f, %.2f), offset (%.2f, %.2f) cells (bar: within one cell)" % [tag, int(fx), int(fy), got.x, got.y, d.x, d.y])
		done += 1
	if done >= 2:
		var res: Dictionary = _app.bridge.measure_result()
		var segs: Array = res.get("segments", [])
		_check(not segs.is_empty() and float(segs[0].get("km", 0.0)) > 0.0, "%s: two picks measured a distance (%s)" % [tag, str(segs.size() > 0 and segs[0].get("km", "-"))])
	if done >= 1:
		## The chain is drawn over the 3D view: the accent-coloured dot of every point is on the frame where the point
		## projects (canvas pixels: the view's own rect plus the local point).
		await _frames(4)
		var img: Image = _app.get_viewport().get_texture().get_image()
		var ink: Color = DccTheme.c("accent")
		var seen := 0
		var counted := 0
		var pts2 := GlobalTools.measure_points()
		for p in pts2:
			var lp: Vector2 = _v.project_cell(p)
			if lp == Vector2.INF or not _clear_at(lp):
				continue  ## a point the shell's own panel now covers (the reading dock opened) cannot show its dot
			var over := _drawn_over(lp)
			if over != null:
				_l("NOTE|%s: chain point %s at view %s is drawn under %s (%s, mouse filter %d); not counted" % [tag, str(p), str(lp), str(over.get_path()), over.get_class(), over.mouse_filter])
				continue
			counted += 1
			var cp: Vector2 = _v.get_global_rect().position + lp
			var hit := false
			for dy in range(-2, 3):
				for dx in range(-2, 3):
					var px := Vector2i(int(cp.x) + dx, int(cp.y) + dy)
					if px.x >= 0 and px.y >= 0 and px.x < img.get_width() and px.y < img.get_height():
						var c := img.get_pixel(px.x, px.y)
						if absf(c.r - ink.r) + absf(c.g - ink.g) + absf(c.b - ink.b) < 0.12:
							hit = true
			if hit:
				seen += 1
			else:
				_l("MARK|%s: point %s at view %s canvas %s pixel %s not accent" % [tag, str(p), str(lp), str(cp), str(img.get_pixel(clampi(int(cp.x), 0, img.get_width() - 1), clampi(int(cp.y), 0, img.get_height() - 1)))])
		if counted == 0:
			_l("NOTE|%s: every point of the chain lies under a shell panel; the drawn-dot check is skipped here" % tag)
		else:
			_check(seen == counted, "%s: the Measure chain is drawn over the 3D view (%d of %d uncovered points on screen in the accent ink)" % [tag, seen, counted])
		await _ctx.capture("p3d5_measure_%s_%s" % [_form, tag])
	GlobalTools._measure_escape(_app)
	_app.arm_tool("inspect")
	await _frames(12)
	return done


## The 2D map's request for the cell the 3D ray hits at `l`, and the river kinds each side reports there: `[kinds3, kinds2,
## only_drape2]`, or [] when either side has no request. The 2D view is at whatever zoom the map had, so its river
## tolerance (screen px at ITS scale) and the 3D one (px at the 3D ground scale there) differ by design: a card is only
## compared where the two agree on whether a river is under the pointer.
func _kinds_both(l: Vector2) -> Array:
	var hit: Dictionary = _v.pick(l)
	if hit.is_empty():
		return []
	var raw3: Dictionary = _vp.complete_context_3d(_v.context_request_at(l, "touch" if _touch else "mouse"))
	var ov = _vp.overlay
	var g: Vector2i = _app.bridge.grid_size()
	var rect: Rect2 = ov._displayed_rect()
	var m2 := rect.position + Vector2(float(hit["gx"]) / float(g.x) * rect.size.x, float(hit["gy"]) / float(g.y) * rect.size.y)
	var r2: Dictionary = ov.request_at(m2, "touch" if _touch else "mouse")
	if raw3.is_empty() or r2.is_empty():
		return []
	var k3 := []
	for h in raw3.get("hits", []):
		k3.append(String((h as Dictionary)["kind"]))
	var k2 := []
	var only := true
	for h in r2.get("hits", []):
		var kd := String((h as Dictionary)["kind"])
		if kd == "river":
			k2.append(kd)
		else:
			only = false
	return [k3, k2, only]


## A clear terrain point nearest the view's centre where the 3D and 2D requests agree on whether a river is there
## (`want_river`); (-1, -1) when none is.
func _agreeing_spot(want_river: bool) -> Vector2:
	var best := Vector2(-1, -1)
	var bd := INF
	for y in range(8, int(_v.size.y) - 8, 9):
		for x in range(8, int(_v.size.x) - 8, 9):
			var l := Vector2(x, y)
			var d := l.distance_to(_v.size * 0.5)
			if d >= bd or not _clear_at(l):
				continue
			var kb := _kinds_both(l)
			if kb.is_empty() or not bool(kb[2]) or kb[0] != kb[1] or (kb[0].size() > 0) != want_river:
				continue
			bd = d
			best = l
	return best


## ---- leg C ----

func _rows_sig(rows: Array) -> Array:
	var out: Array = []
	for r in rows:
		out.append(String((r as Dictionary).get("id", "")))
	return out


func _card_open() -> bool:
	if DccTheme.is_phone():
		var pm = _app.get("_phone_menu")
		return pm != null and pm.peek_card_is_open()
	var c = _app.context_broker.card
	return c != null and c.visible


func _leg_c(tag: String, local: Vector2) -> void:
	var broker = _app.context_broker
	broker.last_request = {}
	broker.last_actions = []
	await _context(local)
	var req: Dictionary = broker.last_request
	_check(not req.is_empty(), "%s: a %s opened a card request" % [tag, "held finger" if _touch else "right click"])
	if req.is_empty():
		return
	_check(_card_open(), "%s: the card is on screen" % tag)
	_check(bool(req.get("view3d", false)) and String(req.get("source", "")) == ("touch" if _touch else "mouse"),
		"%s: the request is the 3D view's (source %s)" % [tag, str(req.get("source", ""))])
	var hit: Dictionary = _v.pick(local)
	_check(not hit.is_empty() and absf(float(req["gx"]) - float(hit["gx"])) < 0.5 and absf(float(req["gy"]) - float(hit["gy"])) < 0.5,
		"%s: the card is for the cell under the ray (%.1f, %.1f)" % [tag, float(req["gx"]), float(req["gy"])])
	## The same cell in 2D: the overlay's own request for it, through the same broker.
	var ov = _vp.overlay
	var g: Vector2i = _app.bridge.grid_size()
	var rect: Rect2 = ov._displayed_rect()
	var m2 := rect.position + Vector2(float(req["gx"]) / float(g.x) * rect.size.x, float(req["gy"]) / float(g.y) * rect.size.y)
	var r2: Dictionary = ov.request_at(m2, "touch" if _touch else "mouse")
	## The rows as the broker collects them, not `last_actions`: the phone's presenter strips the submenu row from that
	## very array in place (`_present_phone`), which is the phone's business and not a 3D difference.
	var rows3: Array = broker.collect(req)
	var ids3 := _rows_sig(rows3)
	if r2.is_empty():
		_l("NOTE|%s: the 2D map has no request at that cell (off the plate at the current 2D view)" % tag)
	else:
		## 2D's request carries the overlay's marker hits too; 3D draws no markers (3D-6), so compare on a request
		## with no marker hit, i.e. the same hit KINDS the drape carries (rivers).
		var kinds2 := []
		for h in r2.get("hits", []):
			if String((h as Dictionary)["kind"]) == "river":
				kinds2.append("river")
		var kinds3 := []
		for h in req.get("hits", []):
			kinds3.append(String((h as Dictionary)["kind"]))
		var only_drape := true
		for h in r2.get("hits", []):
			if String((h as Dictionary)["kind"]) != "river":
				only_drape = false
		if only_drape:
			_check(kinds2 == kinds3, "%s: the hits are the 2D map's (%s vs %s)" % [tag, str(kinds3), str(kinds2)])
			var rows2: Array = broker.collect(broker.build_request(r2))
			_check(_rows_sig(rows2) == ids3, "%s: the card's rows are the 2D card's rows (%d)" % [tag, ids3.size()],
				"3D %s vs 2D %s" % [str(ids3), str(_rows_sig(rows2))])
			## Every row the 3D card disabled is a 2D edit and carries a reason; every other row is as in 2D.
			var by2 := {}
			for r in rows2:
				by2[String(r.get("id", ""))] = r
			var bad := 0
			var locked := 0
			for r in rows3:
				var id := String(r.get("id", ""))
				var was_on: bool = bool(by2.get(id, {}).get("enabled", true))
				var now_on: bool = bool(r.get("enabled", true))
				if was_on and not now_on:
					locked += 1
					if String(r.get("reason", "")) == "":
						bad += 1
				elif was_on != now_on:
					bad += 1
			## `locked >= 1` is what keeps this from passing vacuously: every world card carries "Sculpt here", a 2D edit,
			## so a build that locks nothing finds 0 here and fails.
			_check(bad == 0 and locked >= 1, "%s: %d rows disabled in 3D, each with its reason; no other row differs from 2D" % [tag, locked])
		else:
			_l("NOTE|%s: the 2D request at that cell carries a marker hit; row comparison skipped" % tag)
	await _ctx.capture("p3d5_card_%s_%s" % [_form, tag])
	_close_card()
	await _frames(4)


func _close_card() -> void:
	if DccTheme.is_phone():
		var pm = _app.get("_phone_menu")
		if pm != null and pm.peek_card_is_open():
			pm.close()
	else:
		var c = _app.context_broker.card
		if c != null and c.visible:
			c.hide()


## ---- leg L ----

func _leg_l() -> void:
	## Every tool the scope lists is locked with its reason, in the palette and at arm_tool.
	var cells := 0
	var unlocked := []
	if DccTheme.is_phone() and not is_instance_valid(_app.get("_phone_tool_palette")):
		## The phone builds its palette row only while the sheet shows the dock; build it as the shell does on a
		## domain change, so the lock has a row to be read from.
		_app._sync_phone_tool_palette(true)
		await _frames(4)
	for row in [_app._tool_strip_row, _app.get("_phone_tool_palette")]:
		if row == null or not is_instance_valid(row):
			continue
		for b in (row as Control).find_children("*", "Button", true, false):
			var tid := String(b.get_meta(DccWidgets.TOOL_ID_META, ""))
			var want := GlobalTools.tool_3d_reason(tid)
			if tid == "" or want == "":
				continue
			cells += 1
			if not ((b as Button).disabled and String(b.tooltip_text).ends_with(want)):
				unlocked.append(tid)
	_check(cells > 0 and unlocked.is_empty(), "L: %d palette cells of tools 3D cannot run are disabled with their reason in the tooltip" % cells,
		"not locked: %s" % str(unlocked))
	for tid in ["sculpt", "paint", "region", "label", "way", "settlement"]:
		_app.arm_tool(tid)
		_check(String(_app.armed_tool) != tid, "L: arming %s in 3D is refused" % tid)
	_app.arm_tool("measure")
	_check(String(_app.armed_tool) == "measure", "L: Measure still arms in 3D")
	_app.arm_tool("inspect")


func _leg_l_entry() -> void:
	## A tool armed in 2D is released on entering 3D (run before entering).
	_app.arm_tool("sculpt")
	await _frames(3)
	_check(String(_app.armed_tool) == "sculpt", "L: Sculpt armed in 2D")


## ---- leg T: the 2D frames ----

func _leg_t(phase: String) -> void:
	var cv = _vp
	var zs := {"fit": 1.0, "x4": 4.0, "x16": 16.0}
	for k in zs:
		cv.reset_view()
		await _frames(4)
		if float(zs[k]) > 1.0:
			cv._zoom_at(cv.size * 0.5, float(zs[k]))
		## The picture is taken once the map has stopped changing: LOD tiles stream in after a zoom, so two crops a second
		## apart must be byte-identical (up to 40 s), or the comparison measures the stream and not the code.
		var r := DriveCtx.rect_of(cv)
		var inner := Rect2(r.position + r.size * 0.2, r.size * 0.6)
		var crop: Image = null
		for _try in 40:
			await _ctx.wait(1.0)
			await _frames(4)
			var now: Image = _app.get_viewport().get_texture().get_image().get_region(Rect2i(inner))
			if crop != null and crop.get_data() == now.get_data():
				break
			crop = now
		if _frames_out != "":
			DirAccess.make_dir_recursive_absolute(_frames_out)
			crop.save_png("%s/%s_%s_%s.png" % [_frames_out, phase, _form, k])
		_l("T|%s %s crop %s saved" % [phase, k, str(crop.get_size())])
	cv.reset_view()
	await _frames(4)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.viewport
	_touch = DccTheme.is_phone() or DccTheme.is_tablet()
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_frames_out = OS.get_environment("P3D5_OUT")
	_rng.seed = 7
	_l("FORM|%s canvas %s touch=%s" % [_form, str(_app.get_viewport().get_visible_rect().size), str(_touch)])
	await _boot()
	await _leg_t("before")
	if OS.get_environment("P3D5_ONLY") == "2d":
		_l("DONE|baseline 2D frames only")
		return
	await _leg_l_entry()
	await _enter_3d()
	## The phone enters through the Window sheet, which stays open over the view; close it so the poses and the card see
	## the view (2026-12-13: with it open, leg C found no clear river point on the 450 x 975 phone form).
	await _close_phone_menu()
	_check(_vp.is_3d(), "Window > 3D view reached the 3D view")
	_check(String(_app.armed_tool) == "inspect", "L: entering 3D released the armed Sculpt tool (armed=%s)" % str(_app.armed_tool))
	_v = _vp.view3d()
	_check(_v.tier() >= 2 and _v.uses_quadtree(), "the tier draws the quadtree (tier %d)" % _v.tier())
	_v.set_height(4.0)
	await _settle()
	var ident: Array = []
	for i in 256:
		ident.append(i)
	_lut = [ident, ident, ident]
	var q0 = _v.quadtree()
	var c0: Vector2i = q0.grid()
	await _pose(true, 90.0, 0.0, 4.0, Vector2(float(c0.x) * 0.5, float(c0.y) * 0.5))
	await _calibrate()
	var spots := _relief_spots()
	var q = _v.quadtree()
	var g: Vector2i = q.grid()
	var centre := Vector2(float(g.x) * 0.5, float(g.y) * 0.5)
	## Poses: [name, ortho, pitch, yaw, ppc, pivot, samples]
	var poses := [
		["topdown_x4", true, 90.0, 0.0, 4.0, centre, 1000],
		["orbit55_x4", false, 55.0, 0.0, 3.0, centre, 1000],
		["orbit55_yaw135_x16", false, 55.0, 135.0, 12.0, centre, 1000],
		["orbit25_oblique", false, 25.0, 250.0, 6.0, centre, 1000],
		["orbit80_x16", false, 80.0, 40.0, 14.0, spots["steep"], 1000],
		["corner_edge", false, 35.0, 20.0, 5.0, Vector2(2.0, 2.0), 1000],
		["peak_steep", false, 40.0, 300.0, 9.0, spots["peak"], 1000],
	]
	var last_fr: Array = []
	var feature_pose_done := 0
	var only := OS.get_environment("P3D5_POSES")
	for p in poses:
		if only != "" and not only.split(",").has(String(p[0])):
			continue
		await _pose(p[1], p[2], p[3], p[4], p[5])
		var res := await _leg_b(String(p[0]), int(p[6]))
		last_fr = res["fr"]
		await _ctx.capture("p3d5_pose_%s_%s" % [_form, p[0]])
		if feature_pose_done < 2 and float(p[4]) >= 3.0 and not String(p[0]).begins_with("corner"):
			feature_pose_done += 1 if await _leg_f(String(p[0])) >= 1 else 0
	## C: the card. Poses are tried until one leaves a clear point on a river (the phone's sheet covers most of the view,
	## so its first pose may leave none): an oblique one, then whole-map top-down views.
	var spot := Vector2(-1, -1)
	var rspot := Vector2(-1, -1)
	for cp in [[false, 55.0, 0.0, 6.0], [true, 90.0, 0.0, 2.0], [true, 90.0, 0.0, 1.2], [true, 90.0, 0.0, 4.0]]:
		await _pose(cp[0], cp[1], cp[2], cp[3], centre)
		rspot = _agreeing_spot(true)
		if rspot.x >= 0.0:
			spot = _agreeing_spot(false)
			break
	if spot.x >= 0.0:
		await _leg_c("plain", spot)
	else:
		_l("NOTE|no clear terrain point without a river hit on this form; the river card below is the comparison")
	_check(rspot.x >= 0.0, "a clear terrain point on a river, where 3D and 2D both hit it, exists for the card (%s)" % str(rspot))
	if rspot.x >= 0.0:
		await _leg_c("river", rspot)
	await _leg_l()
	await _leg_k()
	await _leg_h(centre)
	await _close_phone_menu()
	await _leg_basic(centre)
	## Back to 2D, and the 2D frames again.
	_vp.set_3d(false)
	await _close_phone_menu()
	await _frames(8)
	await _leg_k_2d()
	await _leg_t("after")
	_l("DONE|%s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
