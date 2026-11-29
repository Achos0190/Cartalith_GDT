extends RefCounted
## **The zoom regression's last cause** (owner report 2026-11-23 (b), `OUTSTANDING_WORK.md` "Zoom regression"): the
## live map's marker call (`MapOverlay._bank_sync` -> `EngineBridge.settlement_bank_offsets` -> `WorldGen::
## settlement_bank_offsets`) built every settlement's bank point in place on each new zoom step, 9 to 84 ms of one
## frame at 2 048 cells. Since 2026-11-29 a step already built is answered from the engine's per-step cache, a new one
## is built on a thread (`bank_site::bank_points_marker`, landed by `WorldGen.bank_points_poll` through
## `EngineBridge._market_poll`) and the last offsets are answered until it lands. Driven through the REAL shell with
## real input (a mouse wheel on desktop, a pinch, `InputEventMagnifyGesture`, on the touch forms):
##   python -I cartalith-native/tools/fennara_drive.py <godot> --shell desktop|tablet|phone res://tools/bank_async_drive.gd --dll <dll> --out <dir>
## Env: `BA_SEED`, `BA_GW`, `BA_GH` (defaults 483920, 384, 288). Checks (`ok` / `FAIL`; a FAIL fails the run):
##   1. the switch is on and the world has settlements, and some marker stands off its cell (the control);
##   2. zooming in started bank jobs (the async path ran at all: the control for 3);
##   3. after each zoom step settles, every marker stands where the exact answer puts it (`set_markers_async(false)`,
##      built in place for the density the overlay draws at) -- identical, not near;
##   4. zooming back out over steps already built starts no job (the per-step cache);
##   5. after a sea-level move, once settled, the markers are the exact ones again.
## It also prints the longest frame after each step and the shell's marker call right after the sea-level move
## (queue item 2a (a)). Mutant: `EngineBridge._market_poll` not emitting on a bank landing (`if m == 1 or b == 1:` ->
## `if m == 1:`) must turn check 3 red.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _past_welcome(ctx) -> void:
	for t in ["Continue without a world", "+ NEW WORLD"]:
		for e in DriveCtx.dump_ui(ctx, t):
			var r: Array = e["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			await ctx.wait(0.8)
			for c in DriveCtx.dump_ui(ctx, "CANCEL"):
				var rc: Array = c["rect"]
				await DriveCtx.click(ctx, Vector2(rc[0] + rc[2] / 2.0, rc[1] + rc[3] / 2.0))
			return


## One zoom step by real input at `at`: a wheel notch (desktop) or a pinch of 1.15 or 1/1.15 (touch forms).
func _zoom(app, at: Vector2, zoom_in: bool, touch: bool) -> void:
	if touch:
		var g := InputEventMagnifyGesture.new()
		g.position = at
		g.factor = 1.15 if zoom_in else 1.0 / 1.15
		app.get_viewport().push_input(g)
		return
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_WHEEL_UP if zoom_in else MOUSE_BUTTON_WHEEL_DOWN
		ev.pressed = pressed
		ev.position = at
		ev.global_position = at
		ev.factor = 1.0
		app.get_viewport().push_input(ev)


## Frames until neither markers' job runs and the overlay has re-asked (`_bank_dirty` false), longest frame ms.
func _settle(ctx, app, bridge) -> float:
	var tree: SceneTree = app.get_tree()
	var worst := 0.0
	var last := Time.get_ticks_usec()
	var quiet := 0
	var t_end := Time.get_ticks_msec() + 15000
	while quiet < 6 and Time.get_ticks_msec() < t_end:
		await tree.process_frame
		var now := Time.get_ticks_usec()
		worst = maxf(worst, (now - last) / 1000.0)
		last = now
		quiet = quiet + 1 if not bridge._market_polling and not app.viewport.overlay._bank_dirty else 0
	return worst


## How many settlements' markers the overlay stamped somewhere else than the exact answer at its own density, and
## how many of the exact ones are off their cell (the control: a world where nothing moves proves nothing).
func _off(app, bridge) -> Vector3i:
	var ov = app.viewport.overlay
	var wg = bridge.world_gen
	var ppc: float = ov._bank_ppc
	wg.set_markers_async(false)
	var exact: PackedVector2Array = wg.settlement_bank_offsets(ppc, -1.0) if ppc > 0.0 else PackedVector2Array()
	var off := 0
	var moved := 0
	for i in mini(ov._settlements.size(), exact.size()):
		var b = (ov._settlements[i] as Dictionary).get("bank")
		if not (b is Vector2) or b != exact[i]:
			off += 1
		moved += int(exact[i] != Vector2.ZERO)
	return Vector3i(off, moved, exact.size())


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	await ctx.wait(1.5)
	await _past_welcome(ctx)
	var req := {"seed": int(_env("BA_SEED", "483920")), "width_km": 800.0, "grid_w": int(_env("BA_GW", "384")), "grid_h": int(_env("BA_GH", "288")), "archetype": "", "villages": true}
	bridge.generate(req)
	await ctx.wait(0.2)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 900000:
		await ctx.wait(0.25)
	await ctx.wait(3.0)
	var wg = bridge.world_gen
	var vp = app.viewport
	var touch: bool = bool(vp._touch)
	var at: Vector2 = vp.global_position + vp.size * 0.5
	await _settle(ctx, app, bridge)
	var c0 := _off(app, bridge)
	_check(ctx, "the switch is on, the world has settlements and markers stand off their cells (the control)", bool(wg.get_params().get("civ.bank_sites", false)) and c0.z > 0 and c0.y > 0, "%d settlements, %d off their cell" % [c0.z, c0.y])
	ctx.log("form touch=%s canvas %s" % [str(touch), str(app.get_viewport().get_visible_rect().size)])
	var jobs0 := int(wg.bank_points_stats()["jobs"])
	var bad := 0
	for k in 14:
		_zoom(app, at, true, touch)
		var worst := await _settle(ctx, app, bridge)
		var c := _off(app, bridge)
		bad += int(c.x > 0)
		ctx.log("in  %2d: zoom %.2f ppc %.3f, %d of %d markers elsewhere than exact, longest frame %.1f ms, jobs %d" % [k, vp.zoom(), vp.overlay._bank_ppc, c.x, c.z, worst, int(wg.bank_points_stats()["jobs"])])
	var jobs1 := int(wg.bank_points_stats()["jobs"])
	_check(ctx, "zooming in started bank jobs (the async path ran)", jobs1 > jobs0, "%d jobs" % (jobs1 - jobs0))
	for k in 4:
		_zoom(app, at, false, touch)
		var worst := await _settle(ctx, app, bridge)
		var c := _off(app, bridge)
		bad += int(c.x > 0)
		ctx.log("out %2d: zoom %.2f ppc %.3f, %d of %d markers elsewhere than exact, longest frame %.1f ms" % [k, vp.zoom(), vp.overlay._bank_ppc, c.x, c.z, worst])
	var jobs2 := int(wg.bank_points_stats()["jobs"])
	_check(ctx, "every settled zoom step has the exact markers", bad == 0, "%d of 18 steps had a marker elsewhere" % bad)
	_check(ctx, "zooming back out over built steps starts no job (the cache)", jobs2 == jobs1, "%d jobs" % (jobs2 - jobs1))
	## Queue item 2a (a): the shell's marker call right after a terrain change, then the settled answer.
	var sea := float(wg.get_params().get("sea_level", 0.5))
	bridge.sea_level_live(sea + 0.01)
	var tq := Time.get_ticks_usec()
	bridge.settlement_bank_offsets(vp.overlay._bank_ppc, -1.0, false)
	ctx.log("SEA LEVEL +0.01: the shell's marker call %.1f ms" % ((Time.get_ticks_usec() - tq) / 1000.0))
	vp.overlay.bank_stale()
	await ctx.wait(0.2)
	var w2 := await _settle(ctx, app, bridge)
	var c2 := _off(app, bridge)
	_check(ctx, "after a sea-level move the settled markers are the exact ones", c2.x == 0 and c2.z > 0, "%d of %d elsewhere, longest frame %.1f ms" % [c2.x, c2.z, w2])
	ctx.capture("bank_async_settled")
	ctx.log("RESULT %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
	if _fails > 0:
		ctx.log("FAIL %d checks" % _fails)
