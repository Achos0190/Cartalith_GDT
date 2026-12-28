extends RefCounted
## ET-D4 commit cost (2026-11-29): a long guided road drag, through the real map input path, commits after the router
## change (`cartalith-civ` `civ_route_leg`: one cost grid per commit, a guided leg searched in its corridor's window, a search
## that stops at the target).
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet res://tools/etd4_long_drag_drive.gd --dll DLL --out OUT
## Env: ETD4_MUTATE=1 drags without the press (the gesture never starts), which must turn check 1 red.
## Checks: (1) the drag commits exactly one new hand way; (2) it starts and ends within 1.5 cells of the drag's two ends;
## (3) it is routed, not the straight raster: more than 40 points over a drag of 60+ control points. Logs the commit time
## (release to the way being present) and the engine's relaxed / unreachable leg counts. Frame: `long_drag`.
## Equality with the old whole-map router is not checked here: `cargo test` proves it per leg
## (`tests/civ_it/route_leg_window.rs`, `way_drag_window_census`); this proves the shell still reaches and commits it.
var _fails := 0
var app: Node
var bridge
const GW := 512
const GH := 328

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _screen_of(gx: float, gy: float) -> Vector2:
	var ov: Control = app.viewport.overlay
	var rect: Rect2 = ov._displayed_rect()
	return ov.get_global_transform() * (rect.position + Vector2(gx / float(GW), gy / float(GH)) * rect.size)

func _push(ctx, e: InputEvent) -> void:
	ctx.get_scene_root().get_viewport().push_input(e, true)

func _manual_count() -> int:
	var n := 0
	while not bridge.world_gen.way_get("manual", n).is_empty():
		n += 1
	return n

func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
		var r: Array = e["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(0.8)
		break
	bridge.generate({"seed": 4242, "width_km": 2000.0, "grid_w": GW, "grid_h": GH, "sea_level": 0.3, "villages": true})
	await bridge.generation_finished
	await ctx.wait(2.0)
	app.arm_tool("inspect")
	await ctx.wait(0.2)
	app.arm_tool("way")
	await ctx.wait(0.5)
	var n0 := _manual_count()
	var mutate := OS.get_environment("ETD4_MUTATE") == "1"
	## A wobbling drag across 80 % of the map's width, one motion per frame in 1.5-cell steps.
	var pts: Array = []
	for k in 241:
		var t := float(k) / 240.0
		pts.append(Vector2(GW * (0.1 + 0.8 * t), GH * (0.5 + 0.12 * sin(t * 12.0))))
	var a: Vector2 = pts[0]
	var prev := _screen_of(a.x, a.y)
	var mv := InputEventMouseMotion.new()
	mv.position = prev
	mv.global_position = prev
	_push(ctx, mv)
	await DriveCtx._frames(ctx, 2)
	if not mutate:
		var down := InputEventMouseButton.new()
		down.button_index = MOUSE_BUTTON_LEFT
		down.pressed = true
		down.position = prev
		down.global_position = prev
		down.button_mask = MOUSE_BUTTON_MASK_LEFT
		_push(ctx, down)
		await DriveCtx._frames(ctx, 1)
	for i in range(1, pts.size()):
		var p: Vector2 = pts[i]
		var at := _screen_of(p.x, p.y)
		var m := InputEventMouseMotion.new()
		m.position = at
		m.global_position = at
		m.relative = at - prev
		m.button_mask = 0 if mutate else MOUSE_BUTTON_MASK_LEFT
		m.pressure = 1.0
		_push(ctx, m)
		prev = at
		await DriveCtx._frames(ctx, 1)
	var up := InputEventMouseButton.new()
	up.button_index = MOUSE_BUTTON_LEFT
	up.pressed = false
	up.position = prev
	up.global_position = prev
	var t0 := Time.get_ticks_usec()
	_push(ctx, up)
	var waited := 0
	while _manual_count() == n0 and waited < 600:
		await DriveCtx._frames(ctx, 1)
		waited += 1
	var ms := (Time.get_ticks_usec() - t0) / 1000.0
	var n1 := _manual_count()
	ctx.log("commit: %d new way(s) %.0f ms after the release (frames %d); hint '%s'" % [n1 - n0, ms, waited, String((app._status_labels["hint"] as Label).text).left(120)])
	_check(ctx, "1. the drag commits exactly one new hand way", n1 == n0 + 1, "%d -> %d" % [n0, n1])
	if n1 == n0 + 1:
		var w: Dictionary = bridge.world_gen.way_get("manual", n0)
		var wp: PackedVector2Array = w.get("points", PackedVector2Array())
		ctx.log("way: %d points, km %s, keys %s" % [wp.size(), str(w.get("km", "-")), str(w.keys())])
		var b: Vector2 = pts[pts.size() - 1]
		_check(ctx, "2. it starts and ends at the drag's ends", wp.size() >= 2 and wp[0].distance_to(a) < 1.5 and wp[wp.size() - 1].distance_to(b) < 1.5,
			"%s vs %s, %s vs %s" % [str(wp[0]) if wp.size() > 0 else "-", str(a), str(wp[wp.size() - 1]) if wp.size() > 0 else "-", str(b)])
		_check(ctx, "3. it is routed (more than 40 points)", wp.size() > 40, str(wp.size()))
	await ctx.wait(1.0)
	ctx.capture("long_drag")
	await ctx.wait(1.5)
	ctx.log("RESULT fails=%d" % _fails)
