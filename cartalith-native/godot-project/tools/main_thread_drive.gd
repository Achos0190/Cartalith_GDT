extends RefCounted
## 2026-12-01, the slow first frame after a generate or an open of a 40 075 km world (STATUS "The main thread after a
## generate or an open"): `urban_layout_boxes`' contexts judged on rayon's threads, RR-3/RR-4's detail field warmed on the
## generation worker, and every settlement's town origin built at once on threads. Driven through the REAL shell on one
## form (`fennara_drive.py ... --shell desktop|phone res://tools/main_thread_drive.gd`): a 2048 x 1024 world of
## 40 075 km is generated through `EngineBridge.generate` (what the New world dialog calls), saved, and opened again
## through `DccApp.open_project_busy` (what the pickers, Recent worlds and Revert call; since 2026-12-01 it warms the
## opened world on `EngineBridge.load_save_warmed`'s worker, and the drive checks every town origin was built there and
## logs the longest frame while the open ran; since the colour texture's inputs are warmed there too, it checks the
## valley shading was built off the main thread). After each, the shell's own state is checked against the
## engine read afresh, and a frame is taken at the fit (none at other zooms: the change moves no pixel, which
## `hang_repro.gd`'s texture digests show):
##   1. the map texture is up (`ViewportHost.map_view.texture`);
##   2. the overlay's roads are the engine's exact `get_roads()` entry for entry, none still `pending`;
##   3. the overlay's town boxes are `urban_layout_boxes()` (and some town has one: the control);
##   4. the overlay holds every settlement, and the map draws labels (`MapOverlay._labels`).
## Env `MT_SEED` (default 123). Prints `RESULT PASS` or `FAIL (n)`. A measurement of the main thread is
## `tools/hang_repro.gd`'s; this drive checks that what the map draws is still right.

var _fails := 0
## The longest gap between two frames while the open ran (ms): the main thread's longest stall.
var _longest_frame := 0
var _last_frame := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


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


## Waits for the markers' poll to settle (the roads read again once the table landed), at most 60 s.
func _settle(ctx, bridge) -> void:
	await ctx.wait(1.0)
	for _g in 600:
		if not bridge._market_polling:
			break
		await ctx.wait(0.1)
	await ctx.wait(1.5)


func _checks(ctx, app, bridge, tag: String) -> void:
	var ov = app.viewport.overlay
	var wg = bridge.world_gen
	_check(ctx, tag + ": the map texture is up", app.viewport.map_view.texture != null)
	var drawn: Array = ov._roads
	var exact: Array = wg.get_roads()
	var off := 0
	var pending := 0
	for i in drawn.size():
		pending += int((drawn[i] as Dictionary).has("pending"))
		if i >= exact.size() or (drawn[i] as Dictionary) != exact[i]:
			off += 1
	_check(ctx, tag + ": the map's roads are the engine's exact ones, none pending", drawn.size() > 0 and drawn.size() == exact.size() and off == 0 and pending == 0, "%d drawn, %d exact, %d differ, %d pending" % [drawn.size(), exact.size(), off, pending])
	var boxes: Dictionary = wg.urban_layout_boxes()
	var ob: Dictionary = ov._urban_boxes
	_check(ctx, tag + ": the map's town boxes are urban_layout_boxes() (some town has one: the control)", boxes.size() > 0 and ob == boxes, "%d engine, %d map" % [boxes.size(), ob.size()])
	var n: int = bridge.settlements().size()
	var labels: Array = ov._labels
	_check(ctx, tag + ": the map holds every settlement and the world has labels", n > 0 and ov._settlements.size() == n and labels.size() > 0, "%d settlements, %d on the map, %d labels" % [n, ov._settlements.size(), labels.size()])
	ctx.capture(tag)


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	await ctx.wait(1.5)
	await _past_welcome(ctx)
	bridge.world_gen.set_params({"world": true, "tect.plates": 36})
	var req := {"seed": int(OS.get_environment("MT_SEED")) if OS.get_environment("MT_SEED") != "" else 123, "width_km": 40075.0, "grid_w": 2048, "grid_h": 1024, "archetype": "", "villages": false}
	var t0 := Time.get_ticks_msec()
	bridge.generate(req)
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 900000:
		await ctx.wait(0.25)
	ctx.log("generated in %d ms (world %s)" % [Time.get_ticks_msec() - t0, str(bridge.world_gen.get_params().get("world", "?"))])
	await _settle(ctx, bridge)
	await _checks(ctx, app, bridge, "GENERATE")
	var path := OS.get_environment("APPDATA").path_join("mt_drive.zip")
	bridge.save_project(path)
	## 2026-12-01: opened the way every picker and Recent worlds open (`DccApp.open_project_busy`): under the busy
	## overlay, the opened world warmed on `EngineBridge.load_save`'s worker before `world_loaded`.
	var tO := Time.get_ticks_msec()
	_longest_frame = 0
	_last_frame = Time.get_ticks_msec()
	var tick := func():
		var now := Time.get_ticks_msec()
		_longest_frame = maxi(_longest_frame, now - _last_frame)
		_last_frame = now
	app.get_tree().process_frame.connect(tick)
	var opened: bool = await app.open_project_busy(path)
	app.get_tree().process_frame.disconnect(tick)
	ctx.log("open returned %s after %d ms; longest frame during it %d ms" % [opened, Time.get_ticks_msec() - tO, _longest_frame])
	var n_set: int = bridge.settlements().size()
	_check(ctx, "OPEN: the opened world was warmed on the worker (every town origin built there)", opened and n_set > 0 and int(bridge.last_open_warmed) == n_set, "opened %s, %d origins warmed, %d settlements" % [opened, int(bridge.last_open_warmed), n_set])
	## 2026-12-01, the colour texture's inputs warmed there too (`WorldGen.warm_open_caches`): the last uncached valley
	## shading build (`valley_shade_stats`, which the map's first `build_color_texture` would otherwise have run in
	## `world_loaded`) ran off the main thread. Read before `_settle`, while nothing else has rebuilt it.
	var vs: Dictionary = bridge.world_gen.valley_shade_stats() if bridge.world_gen.has_method("valley_shade_stats") else {}
	_check(ctx, "OPEN: the colour texture's inputs were warmed on the worker (valley shading built off the main thread)", bool(vs.get("built", false)) and not bool(vs.get("main_thread", true)), "valley_shade_stats %s" % str(vs))
	await _settle(ctx, bridge)
	await _checks(ctx, app, bridge, "OPEN")
	ctx.log("RESULT %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
	if _fails > 0:
		ctx.log("FAIL %d checks" % _fails)
