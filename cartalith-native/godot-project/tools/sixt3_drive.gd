extends "res://tools/sixt_fix_drive.gd"
## The defects of the 6T pass of 2026-12-14 (build v.26.12.14-001; `cartalith-native/docs/evidence/device-6t-2026-12-14/
## README.md`), through the REAL shell by real input events, one phase per run (`SIX_PHASE`):
##
##   v3d      (1, 2)  the 3D view takes the platform's two-finger gestures (`InputEventMagnifyGesture`, `InputEventPanGesture`:
##                    pinch zooms about once, a drag tilts and turns), the older two-touch path still works, and a still 3D
##                    view stops rendering (`View3D.render_requests`, and the frame's draw calls) while a change, the light
##                    or a gesture, still reaches the picture within a few frames;
##   v3dtouch (1')    added 2026-12-15 after the 6T glass re-check: two fingers held while the platform's gestures arrive
##                    (Android's real sequence), raw two-index ScreenDrag spread, tilt and turn, and no double count;
##   detail   (3)     `Preferences > 3D detail`: the page header names the value just picked;
##   mapsheet (4)     the phone's MAP sheet fills its sheet (no blank tool-options strip under the body), the undo chip stays
##                    off the app bar's title with the sheet full, and the MAP tab leaves the domain tab where it was;
##   civil    (5)     the CIVIL sheet's Journeys door does not overlap the dock row under it; since 2026-12-28 the door is
##                    that list's first row and scrolls with it;
##   planner  (6)     the first journey-planner open after a generate, timed and split into its steps;
##   light    (7)     the 3D LIGHT row's track is wide enough to hit, and the phone has "Map sun".
##
## Run (the launcher is `C:/cw/fix6t_out/vp.sh`, a copy of `vprun.sh`): the shell inside `drive_vp_host.tscn`'s SubViewport at
## 1080 x 2340, density 2.8125 (phone), 1700 x 1000 (tablet), 1600 x 900 (desktop). Every check prints `ok` or `FAIL`.
## Scratch APPDATA only; nothing is saved.

const SEED_3D := 4242

var _v3 = null   ## the 3D view once entered


func _enter_3d(ctx) -> void:
	app.viewport.set_3d(true)
	_v3 = app.viewport.view3d()
	for _i in 160:
		if not _v3.busy() and _v3.draws_terrain():
			break
		await ctx.wait(0.5)
	await _settle(ctx)


## Waits until the quadtree stops changing: no tile asked and the counters unchanged for 20 frames (Basic: filled).
func _settle(ctx) -> void:
	var tree := get_tree_of(ctx)
	if not _v3.uses_quadtree():
		for _i in 400:
			await tree.process_frame
		return
	var q = _v3.quadtree()
	var last := ""
	var same := 0
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 150000:
		await tree.process_frame
		if q == null:
			q = _v3.quadtree()
			continue
		var sig := "%d|%d|%d" % [q.drawn_count, q.tiles_uploaded, q._asked.size()]
		if sig == last and q.drawn_count > 0 and q._asked.is_empty():
			same += 1
			if same >= 30:
				ctx.log("METRIC settled after %.1f s, %d tiles uploaded" % [(Time.get_ticks_msec() - t0) / 1000.0, q.tiles_uploaded])
				return
		else:
			same = 0
			last = sig
	ctx.log("METRIC DID NOT SETTLE in 150 s: %s" % last)


## The view's centre in the host window's pixels (`DriveCtx.rect_of`), where the gesture is sent through `Input.parse_input_event`:
## the route a real gesture takes (window, then the host's SubViewport, then GUI picking), as `view3d_pick_drive.gd` sends touches.
## Pushing straight into the shell's SubViewport reached the phone's view and missed the tablet's.
func _centre_3d() -> Vector2:
	return DriveCtx.rect_of(_v3).get_center()


func _gesture(ctx, e: InputEvent) -> void:
	app.get_viewport().push_input(e)
	await ctx.wait(0.15)


func _frame_image() -> Image:
	return _v3.subviewport().get_texture().get_image()


## Mean absolute channel difference between two same-size images (0 = identical).
func _img_diff(a: Image, b: Image) -> float:
	if a.get_size() != b.get_size():
		return 255.0
	var da := a.get_data()
	var db := b.get_data()
	var tot := 0
	var n := da.size()
	var step := 7   ## a stride that skips no whole row or column of a 4-byte pixel pattern
	var cnt := 0
	for i in range(0, n, step):
		tot += absi(int(da[i]) - int(db[i]))
		cnt += 1
	return float(tot) / float(maxi(cnt, 1))


## Puts the camera back at a recorded pose (`dist`, `pitch`, `yaw`, pivot) the way the shell's own card buttons do: by fields.
func _restore_pose(c, p: Dictionary) -> void:
	c.ortho = false
	c.tilt_left = 0.0
	c.dist = float(p["dist"])
	c.pitch = float(p["pitch"])
	c.yaw = float(p["yaw"])
	c.pivot_x = float(p["px"])
	c.pivot_z = float(p["pz"])


func _phase_v3d(ctx) -> void:
	await _generate(ctx, 256, 160)
	# The tablet form leaves the welcome's "Open project" dialog open (exclusive, window-sized) under the world the drive
	# generates, and it takes every click: a real user has closed it. Set-up, not under test.
	for dlg in app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		if (dlg as AcceptDialog).visible and (dlg as AcceptDialog).title == "Open project":
			(dlg as AcceptDialog).hide()
	await ctx.wait(0.5)
	await _enter_3d(ctx)
	var c = _v3.camera_state()
	# a fixed oblique pose with room to zoom both ways and to tilt both ways
	c.tilt_left = 0.0
	c.ortho = false
	c.yaw = 0.0
	c.pitch = deg_to_rad(55.0)
	c.dist = clampf(c.dist, c.min_dist() * 4.0, c.max_dist() * 0.4)
	await _settle(ctx)
	var at := _centre_3d()
	var pose0 := {"dist": float(c.dist), "pitch": float(c.pitch), "yaw": 0.0, "px": float(c.pivot_x), "pz": float(c.pivot_z)}
	ctx.log("METRIC 3D view rect %s, tier uses quadtree %s, dist %.0f m, pitch %.1f" % [str(DriveCtx.rect_of(_v3)), str(_v3.uses_quadtree()), c.dist, rad_to_deg(c.pitch)])

	# (1) the pinch: one gesture of factor 1.3 zooms in by 1.3 once
	var d0: float = c.dist
	var mg := InputEventMagnifyGesture.new()
	mg.position = at
	mg.factor = 1.3
	await _gesture(ctx, mg)
	_check(ctx, "(1) a pinch of 1.3 brings the camera in to 1/1.3 of its distance", absf(float(c.dist) / d0 - 1.0 / 1.3) < 0.02, "dist %.1f -> %.1f, ratio %.4f (want %.4f)" % [d0, c.dist, c.dist / d0, 1.0 / 1.3])
	# the same event twice in one frame (Godot 4.7.2's double delivery) applies once
	d0 = c.dist
	var twice := InputEventMagnifyGesture.new()
	twice.position = at
	twice.factor = 1.2
	app.get_viewport().push_input(twice)
	app.get_viewport().push_input(twice)
	await ctx.wait(0.15)
	_check(ctx, "(1) a pinch delivered twice in one frame applies once", absf(float(c.dist) / d0 - 1.0 / 1.2) < 0.02, "ratio %.4f (once %.4f, twice %.4f)" % [c.dist / d0, 1.0 / 1.2, 1.0 / 1.44])
	d0 = c.dist
	var out := InputEventMagnifyGesture.new()
	out.position = at
	out.factor = 0.8
	await _gesture(ctx, out)
	_check(ctx, "(1) a spread (factor 0.8) takes the camera out", float(c.dist) / d0 > 1.2, "ratio %.4f" % (c.dist / d0))

	# (1) the two-finger drag tilts: the fingers going down by 40 px raise the camera by 10 degrees, up lowers it
	var p0: float = rad_to_deg(c.pitch)
	var pg := InputEventPanGesture.new()
	pg.position = at
	pg.delta = Vector2(0, -40)   # the platform reports old focus minus new: fingers moved down
	await _gesture(ctx, pg)
	_check(ctx, "(1) a two-finger drag down raises the camera by 10 degrees", absf(rad_to_deg(c.pitch) - p0 - 10.0) < 0.6, "pitch %.2f -> %.2f" % [p0, rad_to_deg(c.pitch)])
	p0 = rad_to_deg(c.pitch)
	var pu := InputEventPanGesture.new()
	pu.position = at
	pu.delta = Vector2(0, 80)
	await _gesture(ctx, pu)
	_check(ctx, "(1) a two-finger drag up lowers it by 20 degrees", absf(rad_to_deg(c.pitch) - p0 + 20.0) < 0.6, "pitch %.2f -> %.2f" % [p0, rad_to_deg(c.pitch)])
	# the sideways drag turns the view
	var y0: float = rad_to_deg(c.yaw)
	var ps := InputEventPanGesture.new()
	ps.position = at
	ps.delta = Vector2(40, 0)
	await _gesture(ctx, ps)
	var dy: float = wrapf(rad_to_deg(c.yaw) - y0, -180.0, 180.0)
	_check(ctx, "(1) a sideways two-finger drag turns the view by 10 degrees", absf(absf(dy) - 10.0) < 0.6, "yaw %.2f -> %.2f" % [y0, rad_to_deg(c.yaw)])

	# the older path: two fingers by ScreenTouch (a touch desktop) still pinch, and a platform gesture on top does not double it
	d0 = c.dist
	var a := at - Vector2(30, 0)
	var b := at + Vector2(30, 0)
	for ix in [0, 1]:
		var t := InputEventScreenTouch.new()
		t.index = ix
		t.pressed = true
		t.position = a if ix == 0 else b
		app.get_viewport().push_input(t)
	await ctx.wait(0.1)
	var hand_a := a
	var hand_b := b
	for k in 6:
		hand_a -= Vector2(10, 0)
		hand_b += Vector2(10, 0)
		for ix in [0, 1]:
			var dr := InputEventScreenDrag.new()
			dr.index = ix
			dr.position = hand_a if ix == 0 else hand_b
			dr.relative = Vector2(-10, 0) if ix == 0 else Vector2(10, 0)
			app.get_viewport().push_input(dr)
		await ctx.wait(0.05)
	var ratio_touch: float = float(c.dist) / d0
	var onmg := InputEventMagnifyGesture.new()
	onmg.position = at
	onmg.factor = 1.5
	await _gesture(ctx, onmg)
	var ratio_both: float = float(c.dist) / d0
	for ix in [0, 1]:
		var t := InputEventScreenTouch.new()
		t.index = ix
		t.pressed = false
		t.position = hand_a if ix == 0 else hand_b
		app.get_viewport().push_input(t)
	await ctx.wait(0.2)
	_check(ctx, "(1) two touching fingers still pinch (60 px apart to 180: the camera comes in)", ratio_touch < 0.5, "ratio %.3f" % ratio_touch)
	_check(ctx, "(1) a platform pinch while two touches are tracked adds nothing (the touches own it)", absf(ratio_both - ratio_touch) < 0.01, "%.3f -> %.3f" % [ratio_touch, ratio_both])

	# (2) idle: a still view stops drawing. The pose the gestures left (a wide oblique view) keeps the quadtree streaming
	# for good (10 000 uploads and counting), so the entry pose is put back first and must settle.
	ctx.log("METRIC after the gestures: dist %.0f m, pitch %.1f, yaw %.1f" % [c.dist, rad_to_deg(c.pitch), rad_to_deg(c.yaw)])
	_restore_pose(c, pose0)
	await _settle(ctx)
	await ctx.wait(1.0)
	var sv: SubViewport = _v3.subviewport()
	var tree := get_tree_of(ctx)
	# Two windows of 3 s each with vsync off, in the same process: A with the view held drawing every frame (the behaviour before
	# the change: `render_always`), B as shipped. Frames per second is the measure the GPU's saving shows in; `render_requests`
	# and the SubViewport's own update mode say why.
	var vs0 := DisplayServer.window_get_vsync_mode()
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var max0 := Engine.max_fps
	Engine.max_fps = 0
	var fps := {}
	var busy := {}    # estimated GPU ms the 3D SubViewport costs per second: renders per second x its measured ms per render
	var asked_b := -1
	var modes := {}
	var svrid := sv.get_viewport_rid()
	RenderingServer.viewport_set_measure_render_time(svrid, true)
	var gpu_ms := 0.0
	for arm in ["A every frame", "B shipped"]:
		if _v3.get("render_always") != null:
			_v3.set("render_always", arm == "A every frame")
		await ctx.wait(0.6)
		var req0 = _v3.get("render_requests")
		var f0 := Engine.get_process_frames()
		var t0 := Time.get_ticks_usec()
		modes = {}
		var samples: Array = []
		while Time.get_ticks_usec() - t0 < 3000000:
			await tree.process_frame
			modes[int(sv.render_target_update_mode)] = int(modes.get(int(sv.render_target_update_mode), 0)) + 1
			if arm == "A every frame" or req0 == null:
				samples.append(RenderingServer.viewport_get_measured_render_time_gpu(svrid) + RenderingServer.viewport_get_measured_render_time_cpu(svrid))
		var secs := (Time.get_ticks_usec() - t0) / 1e6
		var frames := Engine.get_process_frames() - f0
		fps[arm] = float(frames) / secs
		var req1 = _v3.get("render_requests")
		var renders: int = (int(req1) - int(req0)) if req0 != null else frames
		if not samples.is_empty():
			samples.sort()
			gpu_ms = float(samples[samples.size() / 2])   # the median cost of one render, measured while it renders every frame
		busy[arm] = float(renders) / secs * gpu_ms
		if arm == "B shipped" and req0 != null:
			asked_b = renders
		ctx.log("METRIC idle window %s: %.1f frames/s over %.1f s, SubViewport update modes %s (0 disabled, 2 when visible), renders %d (%.1f/s)" % [arm, fps[arm], secs, str(modes), renders, float(renders) / secs])
	RenderingServer.viewport_set_measure_render_time(svrid, false)
	DisplayServer.window_set_vsync_mode(vs0)
	Engine.max_fps = max0
	ctx.log("METRIC one render of the 3D SubViewport costs a median %.2f ms (CPU+GPU, measured drawing every frame); the view's cost per second: every frame %.0f ms/s, shipped %.1f ms/s" % [gpu_ms, busy["A every frame"], busy["B shipped"]])
	_check(ctx, "(2) a still 3D view asks for at most 4 renders in 3 s (the heartbeat; before the change every frame)", asked_b >= 0 and asked_b <= 4, "asked %d" % asked_b)
	_check(ctx, "(2) the SubViewport sleeps (UPDATE_DISABLED) for nearly all of the still window", int(modes.get(int(SubViewport.UPDATE_DISABLED), 0)) >= int(0.9 * float(maxi(1, int(modes.values().reduce(func(x, y): return x + y))))), str(modes))
	_check(ctx, "(2) the still view's cost per second is under 5 percent of drawing every frame (%.1f against %.0f ms/s)" % [busy["B shipped"], busy["A every frame"]], busy["B shipped"] <= 0.05 * busy["A every frame"], "%.1f vs %.0f" % [busy["B shipped"], busy["A every frame"]])
	# A nudge too small to change any tile counter: only the camera's own transform can wake the view for it (a signature that
	# dropped the camera would leave the frame stale until the 2 s heartbeat). 0.3 degrees, then the frames asked for in 0.3 s.
	var req_a = _v3.get("render_requests")
	if req_a != null:
		c.yaw += deg_to_rad(0.3)
		await ctx.wait(0.3)
		var asked_nudge: int = int(_v3.get("render_requests")) - int(req_a)
		_check(ctx, "(2) a 0.3 degree nudge after the idle asks for renders at once (%d in 0.3 s; the heartbeat would give at most 1)" % asked_nudge, asked_nudge >= 4, "%d" % asked_nudge)
		_restore_pose(c, pose0)
		await _settle(ctx)
		await ctx.wait(0.5)
	# a change still reaches the picture quickly (the positive control: a policy that never wakes passes the checks above)
	var before := _frame_image()
	var pgd := InputEventPanGesture.new()
	pgd.position = at
	pgd.delta = Vector2(0, -60)
	await _gesture(ctx, pgd)
	await ctx.wait(0.3)
	var after_tilt := _frame_image()
	var dt := _img_diff(before, after_tilt)
	_restore_pose(c, pose0)
	_check(ctx, "(2) a tilt after the idle changes the picture (mean channel step %.2f)" % dt, dt > 0.5, "%.3f" % dt)
	await _settle(ctx)
	await ctx.wait(0.5)
	var lit0 := _frame_image()
	_v3.set_light_az(135.0)
	await ctx.wait(0.3)
	var lit1 := _frame_image()
	var dl := _img_diff(lit0, lit1)
	_check(ctx, "(2) a LIGHT change after the idle changes the picture (mean channel step %.2f)" % dl, dl > 0.3, "%.3f" % dl)
	_v3.follow_map_light()
	await ctx.wait(0.3)
	var zoom0 := _frame_image()
	var zz := InputEventMagnifyGesture.new()
	zz.position = at
	zz.factor = 1.4
	await _gesture(ctx, zz)
	await ctx.wait(0.3)
	var dz := _img_diff(zoom0, _frame_image())
	_check(ctx, "(2) a pinch after the idle changes the picture (mean channel step %.2f)" % dz, dz > 0.3, "%.3f" % dz)
	await ctx.capture("v3d_after_gestures")


# ---- v3dtouch: the 2026-12-15 glass re-check's failure (`device-6t-2026-12-15/README.md`) -------------------------------

## One finger event as Android hands it to Godot: the `InputEventScreenTouch` and, for index 0, the emulated LEFT mouse
## button (`emulate_mouse_from_touch`, device -1) that `Input` would add, so a handler that let the emulated press eat the
## touch would show here.
func _finger(ctx, ix: int, pos: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = ix
	t.pressed = down
	t.position = pos
	app.get_viewport().push_input(t)
	if ix == 0:
		var m := InputEventMouseButton.new()
		m.device = -1
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = down
		m.position = pos
		m.global_position = pos
		app.get_viewport().push_input(m)


## Both fingers move by `step` per event, `n` events (`InputEventScreenDrag`, two indices, as a raw multi-touch delivers).
func _drag_pair(ctx, a: Vector2, b: Vector2, step_a: Vector2, step_b: Vector2, n: int) -> void:
	for k in n:
		a += step_a
		b += step_b
		for ix in [0, 1]:
			var dr := InputEventScreenDrag.new()
			dr.index = ix
			dr.position = a if ix == 0 else b
			dr.relative = step_a if ix == 0 else step_b
			app.get_viewport().push_input(dr)
		await ctx.wait(0.05)


## The 3D view's two-finger input as a handset delivers it. (A) Android's path while its scale detector has the pair: both
## fingers' presses arrive, then only `InputEventMagnifyGesture` / `InputEventPanGesture` (no drags): pinch zooms by the
## factor, a drag tilts and turns. Red on `8a8f3600`, whose gesture arms ignored any gesture while two touches were held.
## (B) the raw path (`InputEventScreenDrag` on two indices, a one-finger drag already in progress on Android, or a touch
## screen): a spread zooms, both fingers down tilts, both sideways turns. (C) never both: a gesture after the raw pair moved
## adds nothing.
func _phase_v3dtouch(ctx) -> void:
	await _generate(ctx, 256, 160)
	for dlg in app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		if (dlg as AcceptDialog).visible and (dlg as AcceptDialog).title == "Open project":
			(dlg as AcceptDialog).hide()
	await ctx.wait(0.5)
	await _enter_3d(ctx)
	var c = _v3.camera_state()
	c.tilt_left = 0.0
	c.ortho = false
	c.yaw = 0.0
	c.pitch = deg_to_rad(55.0)
	c.dist = clampf(c.dist, c.min_dist() * 4.0, c.max_dist() * 0.4)
	await _settle(ctx)
	var at := _centre_3d()
	var pose0 := {"dist": float(c.dist), "pitch": float(c.pitch), "yaw": 0.0, "px": float(c.pivot_x), "pz": float(c.pivot_z)}
	ctx.log("METRIC 3D view rect %s, dist %.0f m, pitch %.1f" % [str(DriveCtx.rect_of(_v3)), c.dist, rad_to_deg(c.pitch)])
	var a := at - Vector2(30, 0)
	var b := at + Vector2(30, 0)

	# (A) Android: two presses held, then the platform's gestures
	var d0: float = c.dist
	await _finger(ctx, 0, a, true)
	await _finger(ctx, 1, b, true)
	await ctx.wait(0.1)
	var mg := InputEventMagnifyGesture.new()
	mg.position = at
	mg.factor = 1.3
	await _gesture(ctx, mg)
	_check(ctx, "(A) with two fingers held, a platform pinch of 1.3 brings the camera to 1/1.3", absf(float(c.dist) / d0 - 1.0 / 1.3) < 0.02, "ratio %.4f (want %.4f)" % [c.dist / d0, 1.0 / 1.3])
	var p0: float = rad_to_deg(c.pitch)
	var pg := InputEventPanGesture.new()
	pg.position = at
	pg.delta = Vector2(0, -40)
	await _gesture(ctx, pg)
	_check(ctx, "(A) with two fingers held, a platform two-finger drag down raises the camera by 10 degrees", absf(rad_to_deg(c.pitch) - p0 - 10.0) < 0.6, "pitch %.2f -> %.2f" % [p0, rad_to_deg(c.pitch)])
	var y0: float = rad_to_deg(c.yaw)
	var ps := InputEventPanGesture.new()
	ps.position = at
	ps.delta = Vector2(40, 0)
	await _gesture(ctx, ps)
	_check(ctx, "(A) with two fingers held, a platform sideways drag turns the view by 10 degrees", absf(absf(wrapf(rad_to_deg(c.yaw) - y0, -180.0, 180.0)) - 10.0) < 0.6, "yaw %.2f -> %.2f" % [y0, rad_to_deg(c.yaw)])
	await _finger(ctx, 1, b, false)
	await _finger(ctx, 0, a, false)
	await ctx.wait(0.2)
	_restore_pose(c, pose0)

	# (B) raw: spread 60 px -> 180 px
	d0 = c.dist
	await _finger(ctx, 0, a, true)
	await _finger(ctx, 1, b, true)
	await ctx.wait(0.1)
	await _drag_pair(ctx, a, b, Vector2(-10, 0), Vector2(10, 0), 6)
	await _finger(ctx, 0, a - Vector2(60, 0), false)
	await _finger(ctx, 1, b + Vector2(60, 0), false)
	await ctx.wait(0.2)
	_check(ctx, "(B) a raw two-finger spread (60 to 180 px) brings the camera in", float(c.dist) / d0 < 0.5, "ratio %.3f" % (c.dist / d0))
	_restore_pose(c, pose0)
	# (B) raw: both fingers 60 px down tilts, and neither zooms nor turns
	d0 = c.dist
	p0 = rad_to_deg(c.pitch)
	y0 = rad_to_deg(c.yaw)
	await _finger(ctx, 0, a, true)
	await _finger(ctx, 1, b, true)
	await ctx.wait(0.1)
	await _drag_pair(ctx, a, b, Vector2(0, 10), Vector2(0, 10), 6)
	await _finger(ctx, 0, a + Vector2(0, 60), false)
	await _finger(ctx, 1, b + Vector2(0, 60), false)
	await ctx.wait(0.2)
	var dp: float = rad_to_deg(c.pitch) - p0
	_check(ctx, "(B) a raw two-finger drag down raises the camera (pitch up > 2 degrees), no zoom, no turn", dp > 2.0 and absf(float(c.dist) / d0 - 1.0) < 0.01 and absf(wrapf(rad_to_deg(c.yaw) - y0, -180.0, 180.0)) < 0.5, "pitch %+.2f, dist ratio %.4f, yaw %+.2f" % [dp, c.dist / d0, wrapf(rad_to_deg(c.yaw) - y0, -180.0, 180.0)])
	_restore_pose(c, pose0)
	# (B) raw: both fingers 60 px right turns the view the way the platform's sideways drag does (the pan arm's sign:
	# its delta is old minus new, so fingers right is delta.x < 0, which turns yaw down)
	p0 = rad_to_deg(c.pitch)
	y0 = rad_to_deg(c.yaw)
	await _finger(ctx, 0, a, true)
	await _finger(ctx, 1, b, true)
	await ctx.wait(0.1)
	await _drag_pair(ctx, a, b, Vector2(10, 0), Vector2(10, 0), 6)
	await _finger(ctx, 0, a + Vector2(60, 0), false)
	await _finger(ctx, 1, b + Vector2(60, 0), false)
	await ctx.wait(0.2)
	var dyw: float = wrapf(rad_to_deg(c.yaw) - y0, -180.0, 180.0)
	_check(ctx, "(B) a raw two-finger drag right turns the view (yaw down > 2 degrees), no tilt", dyw < -2.0 and absf(rad_to_deg(c.pitch) - p0) < 0.5, "yaw %+.2f, pitch %+.2f" % [dyw, rad_to_deg(c.pitch) - p0])
	_restore_pose(c, pose0)

	# (C) never both: once the raw pair has moved, a platform pinch on top adds nothing
	await _finger(ctx, 0, a, true)
	await _finger(ctx, 1, b, true)
	await ctx.wait(0.1)
	await _drag_pair(ctx, a, b, Vector2(-10, 0), Vector2(10, 0), 3)
	var d1: float = c.dist
	var on := InputEventMagnifyGesture.new()
	on.position = at
	on.factor = 1.5
	await _gesture(ctx, on)
	_check(ctx, "(C) a platform pinch after the raw pair moved adds nothing", absf(float(c.dist) / d1 - 1.0) < 0.01, "ratio %.4f" % (c.dist / d1))
	await _finger(ctx, 0, a - Vector2(30, 0), false)
	await _finger(ctx, 1, b + Vector2(30, 0), false)
	await ctx.wait(0.2)
	_restore_pose(c, pose0)
	await ctx.capture("v3dtouch_end")


# ---- phone chrome helpers -------------------------------------------------------------------------------------------

## A real tap on a bottom-bar tab (`MAP`, `domain`, `story`, `menu`): the button's centre, through the shell's own routing.
func _tap_tab(ctx, id: String) -> void:
	var cell: Dictionary = app._phone_tab_cells[id]
	await DriveCtx.click(ctx, DriveCtx.rect_of(cell["button"] as Control).get_center())
	await ctx.wait(0.8)


## A finger on the sheet's grab handle, pressed, moved up `rise` px in 12 steps and released: the real route to a higher detent.
func _drag_sheet_up(ctx, rise: float) -> void:
	var at: Vector2 = DriveCtx.rect_of(app._phone_sheet_grab).get_center()
	DriveCtx._motion(ctx, at)
	await DriveCtx._frames(ctx, 2)
	DriveCtx._button(ctx, at, true)
	await DriveCtx._frames(ctx, 2)
	for i in 12:
		at.y -= rise / 12.0
		DriveCtx._motion(ctx, at)
		await DriveCtx._frames(ctx, 1)
	DriveCtx._button(ctx, at, false)
	await DriveCtx._frames(ctx, 4)


func _rect_text(c: Control) -> String:
	return str(DriveCtx.rect_of(c)) if c != null and is_instance_valid(c) else "null"


## Preferences > 3D detail on the phone: the page header names the value just picked.
## The visible Label under the phone menu whose text starts with `t` (rows are Labels over a button; `DriveCtx.dump_ui` lists only
## controls inside the host window, which the 2340 px phone canvas outgrows).
func _phone_label(pm: Node, t: String) -> Label:
	var best: Label = null
	for n in pm.find_children("*", "Label", true, false):
		var l := n as Label
		if l.is_visible_in_tree() and l.text.strip_edges().to_lower().begins_with(t.to_lower()):
			if best == null or l.text.length() < best.text.length():
				best = l
	return best


func _phase_detail(ctx) -> void:
	if not app.is_phone():
		ctx.log("(3) the detail page is the phone's MENU sub-page (a popup closes on a pick elsewhere); nothing to do on the %s form" % form)
		return
	await _generate(ctx, 128, 80)
	var pm = app._phone_menu
	await _tap_tab(ctx, "menu")
	await ctx.wait(0.6)
	var prow := _phone_label(pm, "Preferences")
	_check(ctx, "MENU lists Preferences", prow != null)
	await DriveCtx.click(ctx, DriveCtx.rect_of(prow).get_center())
	await ctx.wait(0.8)
	var drow := _phone_label(pm, "3D detail")
	ctx.log("METRIC the 3D detail row %s" % (str(DriveCtx.rect_of(drow)) if drow != null else "missing"))
	_check(ctx, "Preferences lists 3D detail", drow != null)
	await DriveCtx.click(ctx, DriveCtx.rect_of(drow).get_center())
	await ctx.wait(0.8)
	_check(ctx, "the 3D detail page is open", pm.is_open())
	var head: Label = pm._screen_head_title
	ctx.log("METRIC page header on opening: '%s'" % head.text)
	var start_detail: int = DccSettings.view3d_detail()
	for pick in ["Ultra", "Standard", "High"]:
		var row := _phone_label(pm, pick)
		_check(ctx, "the page lists %s" % pick, row != null)
		if row == null:
			continue
		await DriveCtx.click(ctx, DriveCtx.rect_of(row).get_center())
		await ctx.wait(0.5)
		ctx.log("METRIC after picking %s the header reads '%s'" % [pick, head.text])
		_check(ctx, "(3) after picking %s the page header names %s" % [pick, pick], head.text.to_upper().contains(pick.to_upper()), "header '%s'" % head.text)
		var want := ["Standard", "High", "Ultra"].find(pick)
		_check(ctx, "(3) the pick is stored (view3d_detail %d)" % want, DccSettings.view3d_detail() == want, str(DccSettings.view3d_detail()))
	await ctx.capture("detail_page")
	DccSettings.set_view3d_detail(start_detail)


## The phone's MAP sheet. Tapping the tab at peek raises it to half; the sheet is also raised by the drag the grab handle takes
## (which never passed through the tab's refresh) and by the detent calls; each state's body must fill the sheet.
func _sheet_fill_checks(ctx, what: String) -> void:
	var sheet: Control = app._phone_tool_sheet
	var body: Control = app._phone_map_body
	var tool_scroll: Control = app._phone_tool_scroll
	var sr := DriveCtx.rect_of(sheet)
	var br := DriveCtx.rect_of(body)
	var tool_h := DriveCtx.rect_of(tool_scroll).size.y if tool_scroll.visible else 0.0
	ctx.log("METRIC %s: detent %s, armed %s, sheet %s, map body %s (visible %s), tool-options strip visible %s height %.0f px" % [what, app._phone_detent, app.armed_tool, str(sr), str(br), str(body.visible), str(tool_scroll.visible), tool_h])
	_check(ctx, "(4) %s: the MAP body is shown" % what, body.visible and br.size.y > 100.0)
	_check(ctx, "(4) %s: no blank tool-options strip shares the sheet with the MAP body (strip height %.0f px, the body is %.0f)" % [what, tool_h, br.size.y], tool_h < 4.0, "strip %.0f px" % tool_h)
	_check(ctx, "(4) %s: the MAP body reaches the sheet's foot (body end %.0f, sheet end %.0f)" % [what, br.end.y, sr.end.y], br.end.y >= sr.end.y - 6.0 * maxf(_k, 1.0), "gap %.0f px" % (sr.end.y - br.end.y))


func _undo_chip_checks(ctx, what: String) -> void:
	var chip: Control = app._phone_undo_chip
	var bar: Control = app._phone_app_bar
	var cr := DriveCtx.rect_of(chip)
	var ar := DriveCtx.rect_of(bar)
	ctx.log("METRIC %s: undo chip visible %s %s, app bar %s, can_undo_any %s" % [what, str(chip.visible), str(cr), str(ar), str(app.can_undo_any())])
	_check(ctx, "(4) %s: the chip's state is the glass's (an edit exists)" % what, app.can_undo_any())
	_check(ctx, "(4) %s: the undo chip is not drawn over the app bar" % what, not (chip.is_visible_in_tree() and cr.intersects(ar)), "chip %s bar %s" % [str(cr), str(ar)])


func _phase_mapsheet(ctx) -> void:
	if not app.is_phone():
		ctx.log("(4) the MAP sheet is the phone's; nothing to do on the %s form" % form)
		return
	await _generate(ctx, 256, 160)
	# The 6T had made edits, so its undo chip was showing: one look-history entry (two different snapshots; never applied,
	# only there so `can_undo_any()` is true) puts the chip in the state the glass was in.
	app.look_history.commit("probe edit", {"probe": 1}, app.bridge, {"probe": 0})
	app.set_phone_detent("peek")
	await ctx.wait(0.6)
	var dom0: String = app.active_domain()
	var chip_possible: bool = bool(app.can_undo_any())
	ctx.log("METRIC start: domain %s, can_undo_any %s" % [dom0, str(chip_possible)])
	# MAP tab at peek: the tap raises the sheet to half
	await _tap_tab(ctx, "map")
	await ctx.wait(0.6)
	await ctx.capture("map_half_2d")
	await _sheet_fill_checks(ctx, "2D, half after a tab tap")
	ctx.log("METRIC the MAP tab left the domain at %s (it was %s before): MAP selecting CARTOGRAPHY is the shipped design (_ms2_probe leg 11, 'MAP still selects CARTOGRAPHY'); left as built" % [app.active_domain(), dom0])
	# The 6T's route (g00 -> g02): the MAP tab re-tapped (the lit tab folds the sheet to peek, and that tap refreshes the
	# sheet body at peek), then a finger on the grab handle dragged up. The tab path refreshes the body; the drag's own
	# `_set_phone_detent` did not, which left the tool-options strip drawn under the MAP body.
	await _tap_tab(ctx, "map")
	await ctx.wait(0.6)
	_check(ctx, "the lit MAP tab re-tapped folds the sheet to peek", app.phone_detent() == "peek", app.phone_detent())
	await _drag_sheet_up(ctx, 1500.0)
	await ctx.wait(0.8)
	await ctx.capture("map_after_drag_up")
	await _sheet_fill_checks(ctx, "2D, after a finger drag from peek (the 6T's route)")
	await _undo_chip_checks(ctx, "2D, after a finger drag from peek")
	# the sheet taken down and up by the detent calls a drag ends in
	app.set_phone_detent("peek")
	await ctx.wait(0.6)
	app.set_phone_detent("half")
	await ctx.wait(0.6)
	await _sheet_fill_checks(ctx, "2D, half after peek then a detent call (the drag's route)")
	app.set_phone_detent("full")
	await ctx.wait(0.6)
	await ctx.capture("map_full_2d")
	await _sheet_fill_checks(ctx, "2D, full")
	await _undo_chip_checks(ctx, "2D, full")
	# 3D by the sheet's own "2D / 3D" button
	app.set_phone_detent("half")
	await ctx.wait(0.6)
	var b3: Button = null
	for b in app._phone_map_body.find_children("*", "Button", true, false):
		if (b as Button).text.strip_edges().to_upper() == "2D / 3D" and (b as Button).is_visible_in_tree():
			b3 = b
	_check(ctx, "the MAP body has a 2D / 3D button", b3 != null)
	if b3 != null:
		await DriveCtx.click(ctx, DriveCtx.rect_of(b3).get_center())
		await ctx.wait(2.0)
	_check(ctx, "2D / 3D entered the 3D view", app.viewport.is_3d())
	app.set_phone_detent("peek")
	await ctx.wait(0.6)
	app.set_phone_detent("half")
	await ctx.wait(0.6)
	await ctx.capture("map_half_3d")
	await _sheet_fill_checks(ctx, "3D, half")
	app.set_phone_detent("full")
	await ctx.wait(0.6)
	await ctx.capture("map_full_3d")
	await _sheet_fill_checks(ctx, "3D, full")
	await _undo_chip_checks(ctx, "3D, full")
	# the chip is still there where it has room (half): a fix that hides it always would pass the checks above
	app.set_phone_detent("half")
	await ctx.wait(0.6)
	if chip_possible:
		_check(ctx, "(4) positive control: at half the undo chip is shown (the fix hides it only where it cannot clear the bar)", app._phone_undo_chip.visible, _rect_text(app._phone_undo_chip))


func _phase_civil(ctx) -> void:
	if not app.is_phone():
		ctx.log("(5) the Journeys door is the phone's CIVIL sheet row; nothing to do on the %s form" % form)
		return
	await _generate(ctx, 256, 160)
	app.select_domain("civilization")
	await ctx.wait(0.8)
	app.set_phone_detent("peek")
	await ctx.wait(0.5)
	await _tap_tab(ctx, "domain")
	await ctx.wait(0.8)
	await ctx.capture("civil_half")
	var door: Control = app._phone_dom_journeys_row
	_check(ctx, "the CIVIL sheet has its Journeys door", door != null and door.is_visible_in_tree())
	if door == null:
		return
	var dr := DriveCtx.rect_of(door)
	var host: Control = app._phone_dom_host
	var worst := 0.0
	var worst_name := ""
	# every visible control that is not the door, its ancestors or its own children: none may overlap the door's rect
	var all: Array = host.find_children("*", "Control", true, false)
	for n in all:
		var c := n as Control
		if c == door or door.is_ancestor_of(c) or c.is_ancestor_of(door) or not c.is_visible_in_tree():
			continue
		if c is ScrollContainer or c is VBoxContainer or c is HBoxContainer or c is MarginContainer or c is BoxContainer:
			if not (c is ScrollContainer):
				continue
		var ov := DriveCtx.rect_of(c).intersection(dr)
		var a := ov.size.x * ov.size.y
		if a > worst and c.get_class() != "ScrollBar" and c.get_class() != "VScrollBar":
			worst = a
			worst_name = "%s %s" % [c.name, str(DriveCtx.rect_of(c))]
	ctx.log("METRIC door %s; largest overlap with another visible control %.0f px2: %s" % [str(dr), worst, worst_name])
	_check(ctx, "(5) nothing else in the CIVIL sheet is drawn under the Journeys door (largest overlap %.0f px2)" % worst, worst < 40.0, worst_name)
	## The door is the list's first row (owner, 2026-12-28: it scrolls with the categories instead of standing above them).
	var scroll: ScrollContainer = app._left_dock_scroll
	var sr := DriveCtx.rect_of(scroll)
	_check(ctx, "(5) the door is inside the dock's scroller, whole, at the top of the list (door %s, scroller %s)" % [str(dr), str(sr)], scroll.is_ancestor_of(door) and sr.encloses(dr))
	var dpx: float = float(app._density()["value"]) if bool(app._density()["known"]) else 2.8125
	var sheet_w: float = DriveCtx.rect_of(app._phone_dom_host).size.x
	_check(ctx, "(5) the door is inset from both sheet edges like the palette above it (at least 8 dp; left %.0f, right %.0f px)" % [dr.position.x, sheet_w - dr.end.x], dr.position.x >= 8.0 * dpx and sheet_w - dr.end.x >= 8.0 * dpx, "left %.0f right %.0f" % [dr.position.x, sheet_w - dr.end.x])
	_check(ctx, "(5) a gap of at least 3 dp separates the door from the list's top edge (gap %.0f px)" % (dr.position.y - sr.position.y), dr.position.y - sr.position.y >= 3.0 * dpx, "%.0f px" % (dr.position.y - sr.position.y))
	scroll.scroll_vertical = 60
	await ctx.wait(0.5)
	await ctx.capture("civil_scrolled")
	var moved := dr.position.y - DriveCtx.rect_of(door).position.y
	_check(ctx, "(5) with the list scrolled the door moves up with it (%.0f px for %d px of scroll)" % [moved, scroll.scroll_vertical], scroll.scroll_vertical > 0 and absf(moved - float(scroll.scroll_vertical)) <= 1.0)
	scroll.scroll_vertical = 0
	var pal: Control = app.get("_phone_tool_palette")
	if pal != null and pal.is_visible_in_tree():
		_check(ctx, "(5) the door starts below the tool palette", dr.position.y >= DriveCtx.rect_of(pal).end.y - 1.0, "%s vs %s" % [str(dr), str(DriveCtx.rect_of(pal))])


## The first planner open after a generate (the 6T: 6.27 s with no frame drawn, later opens 0.16 s). The cold part is the
## engine's first `jp_compute`, which cannot move to the generate's worker from the shell (a worker may not hand it a Godot
## dictionary), so the first open from the Story menu row shows the busy card at once on the swap forms (phone, tablet) and the
## later ones open with no card. Driven through the row's own dispatcher, `menus._on_story`.
func _phase_planner1(ctx) -> void:
	await _generate(ctx, 512, 384)
	app.select_domain("civilization")
	await ctx.wait(1.0)
	var wg = app.bridge.world_gen
	var c0 := Time.get_ticks_usec()
	wg.jp_compute({})
	var c1 := Time.get_ticks_usec()
	wg.jp_compute({})
	var c2 := Time.get_ticks_usec()
	ctx.log("METRIC the first jp_compute after a generate: cold %.1f ms, warm %.1f ms (the wildlife forage cache; the route's own inputs come on top)" % [(c1 - c0) / 1000.0, (c2 - c1) / 1000.0])
	var swap_form: bool = not app.planner_in_window()
	var id: int = app.menus.ID_STORY_JOURNEY_PLANNER
	for round_no in 3:
		var t0 := Time.get_ticks_usec()
		app.menus._on_story(id)
		var card_now: bool = app.busy_overlay.is_blocking()
		var opened_now: bool = app.journey_planner_view._active
		await get_tree_of(ctx).process_frame
		var card_f1: bool = app.busy_overlay.is_blocking()
		var t1 := Time.get_ticks_usec()
		var waited := 0
		while (app.busy_overlay.is_blocking() or not app.journey_planner_view._active) and waited < 120:
			await get_tree_of(ctx).process_frame
			waited += 1
		var t2 := Time.get_ticks_usec()
		ctx.log("METRIC open #%d via the Story row: card at once %s, card a frame later %s, planner open at once %s, %.0f ms to the planner with the card gone (%d frames)" % [round_no + 1, str(card_now), str(card_f1), str(opened_now), (t2 - t0) / 1000.0, waited])
		_check(ctx, "(6) open #%d: the planner is open and the card is gone afterwards" % (round_no + 1), app.journey_planner_view._active and not app.busy_overlay.is_blocking())
		if round_no == 0:
			_check(ctx, "(6) the first open after a generate shows the busy card at once on the %s form (before the planner draws)" % form, card_now == swap_form and not opened_now if swap_form else not card_now, "card %s, open %s" % [str(card_now), str(opened_now)])
		else:
			_check(ctx, "(6) open #%d, a later open, shows no card" % (round_no + 1), not card_now and not card_f1)
		await ctx.wait(1.0)
		app.arm_tool("inspect")
		await ctx.wait(1.0)


func _phase_light(ctx) -> void:
	await _generate(ctx, 256, 160)
	if not app.is_phone():
		ctx.log("(7) the LIGHT row's phone form is the MAP sheet's; nothing to do on the %s form" % form)
		return
	app.set_phone_detent("half")
	await _tap_tab(ctx, "map")
	await _enter_3d(ctx)
	app.set_phone_detent("full")
	await ctx.wait(0.8)
	var box: Control = app._phone_height_box
	_check(ctx, "the 3D height section shows in 3D", box != null and box.visible)
	var ls: HSlider = app._phone_light["slider"]
	await _reveal(ctx, ls)
	await ctx.wait(0.4)
	var tr := DriveCtx.rect_of(ls)
	var dpd: float = float(app._density()["value"]) if bool(app._density()["known"]) else 2.8125
	ctx.log("METRIC LIGHT track %s = %.0f dp wide at %.4f px/dp" % [str(tr), tr.size.x / dpd, dpd])
	_check(ctx, "(7) the LIGHT track is at least 120 dp wide (the 6T had 57)", tr.size.x / dpd >= 120.0, "%.0f dp" % (tr.size.x / dpd))
	var ht := DriveCtx.rect_of(app._phone_height["slider"])
	_check(ctx, "(7) the HEIGHT track is at least 120 dp wide too", ht.size.x / dpd >= 120.0, "%.0f dp" % (ht.size.x / dpd))
	var ms: Button = app.get("_phone_map_sun")   # by name: the tree before the change has no such field
	_check(ctx, "(7) the phone has a Map sun button", ms != null and is_instance_valid(ms) and ms.is_visible_in_tree())
	if ms == null:
		return
	_check(ctx, "(7) Map sun is greyed while no azimuth is stored", ms.disabled)
	# a real press on the track moves the sun and stores an azimuth
	await DriveCtx.click(ctx, Vector2(tr.position.x + tr.size.x * 0.3, tr.get_center().y))
	await ctx.wait(0.6)
	_check(ctx, "(7) pressing the track near its left end stores an azimuth", DccSettings.has_view3d_light_az(), "az %s" % str(DccSettings.view3d_light_az(-1.0)))
	_check(ctx, "(7) Map sun is live once an azimuth is stored", not ms.disabled)
	await ctx.capture("light_row_set")
	await _reveal(ctx, ms)
	ctx.log("METRIC Map sun button %s, in the tree %s" % [str(DriveCtx.rect_of(ms)), str(ms.is_visible_in_tree())])
	await DriveCtx.click(ctx, DriveCtx.rect_of(ms).get_center())
	await ctx.wait(0.6)
	_check(ctx, "(7) pressing Map sun forgets the azimuth", not DccSettings.has_view3d_light_az())
	_check(ctx, "(7) the 3D drape is not relit after Map sun", not _v3.light_relit())
	_check(ctx, "(7) the slider reads the map's sun again", is_equal_approx(ls.value, _v3.current_light_az()), "%.0f vs %.0f" % [ls.value, _v3.current_light_az()])
	_check(ctx, "(7) Map sun is greyed again", ms.disabled)
	await ctx.capture("light_row_mapsun")


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	var phase := OS.get_environment("SIX_PHASE")
	tag = "six3_%s_%s" % [OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "after", phase]
	ctx.log("form: %s, canvas %s, unit %.3f, phase %s" % [form, str(ctx_root_size()), _k, phase])
	await _past_welcome(ctx)
	match phase:
		"v3d": await _phase_v3d(ctx)
		"v3dtouch": await _phase_v3dtouch(ctx)
		"detail": await _phase_detail(ctx)
		"mapsheet": await _phase_mapsheet(ctx)
		"civil": await _phase_civil(ctx)
		"planner1": await _phase_planner1(ctx)
		"light": await _phase_light(ctx)
		_: ctx.error("FAIL unknown SIX_PHASE '%s'" % phase)
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
