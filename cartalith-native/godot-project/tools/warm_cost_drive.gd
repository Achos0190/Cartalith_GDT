extends RefCounted
## 2026-12-12, the 6T's warm step and `generation_finished` handlers (`docs/evidence/device-6t-2026-12-12/README.md`,
## defects 1 and 2): what a generate costs after the engine's terrain and civilisation, split by cause, in the REAL
## shell on one form (`fennara_drive.py ... --shell desktop res://tools/warm_cost_drive.gd`).
##
## It generates through `EngineBridge.generate` (what the New world dialog's Create calls) and logs:
##   - `WORKER` the bridge's wall time from the call to `generation_finished` (the worker's terrain, civ and warm; the
##     warm's own steps and every slow town are the engine's `cartalith-gen` lines in `game.log`, with
##     `CARTALITH_SLOW_TOWN_MS` set by the launcher);
##   - `HANDLER <ms> <object>.<method>` for every synchronous `generation_finished` connection, each timed alone (the
##     connections are re-wired, in their own order, into one timed loop; deferred and one-shot ones are left as they
##     are), and `HANDLERS total <ms>`;
##   - `FRAME longest <ms>` the longest gap between two frames from the emit until the markers' poll settled (the
##     main thread's longest block), and `SETTLED <ms>` when it did;
##   - `DIGEST` an MD5 of the engine's answers the change must keep (settlement points, roads, town boxes, the colour
##     texture) so a before and after can be set side by side.
## Env `WC_SEED` (483920), `WC_WIDTH` (800), `WC_GW` (2048), `WC_GH` (1024), `WC_WORLD` (0; 1 = a whole world, 36
## plates). A measurement: it asserts nothing, and it takes one frame at the fit (`ctx.capture`), after the markers are
## re-read exactly (`MARKERS`).

var _longest := 0
var _last := 0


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


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	await ctx.wait(1.5)
	await _past_welcome(ctx)
	var world := _env("WC_WORLD", "0") == "1"
	if world:
		bridge.world_gen.set_params({"world": true, "tect.plates": 36})
	## The synchronous connections, re-wired into one timed loop in their own order.
	var sig: Signal = bridge.generation_finished
	var timed: Array = []
	for c in sig.get_connections():
		var f: int = int(c["flags"])
		if f & (CONNECT_DEFERRED | CONNECT_ONE_SHOT) == 0:
			timed.append(c["callable"])
	for cb in timed:
		sig.disconnect(cb)
	var times: Array = []
	var loop := func(ok: bool):
		for cb in timed:
			var t := Time.get_ticks_usec()
			(cb as Callable).call(ok)
			var o = (cb as Callable).get_object()
			var who: String = (o.get_script().resource_path.get_file() if o != null and o.get_script() != null else str(o))
			times.append([(Time.get_ticks_usec() - t) / 1000.0, "%s.%s" % [who, (cb as Callable).get_method()]])
	sig.connect(loop)
	var req := {"seed": int(_env("WC_SEED", "483920")), "width_km": float(_env("WC_WIDTH", "800")), "grid_w": int(_env("WC_GW", "2048")), "grid_h": int(_env("WC_GH", "1024")), "archetype": "", "villages": true}
	var t_emit := [0]
	sig.connect(func(_ok: bool): t_emit[0] = Time.get_ticks_msec(), CONNECT_ONE_SHOT)
	var t0 := Time.get_ticks_msec()
	bridge.generate(req)
	_longest = 0
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 900000:
		await ctx.wait(0.05)
	ctx.log("WORKER %d ms (seed %d, %s km, %dx%d, world %s)" % [Time.get_ticks_msec() - t0, req["seed"], str(req["width_km"]), req["grid_w"], req["grid_h"], str(world)])
	## Where the markers' table was built by the time the handlers returned (`{main, worker, jobs}`).
	ctx.log("STATS after the handlers %s" % str(bridge.world_gen.market_points_stats()))
	var tot := 0.0
	times.sort_custom(func(a, b): return a[0] > b[0])
	for e in times:
		tot += e[0]
	ctx.log("HANDLERS total %.0f ms over %d" % [tot, times.size()])
	for i in mini(15, times.size()):
		ctx.log("HANDLER %.1f %s" % [times[i][0], times[i][1]])
	_last = Time.get_ticks_msec()
	var tick := func():
		var now := Time.get_ticks_msec()
		_longest = maxi(_longest, now - _last)
		_last = now
	app.get_tree().process_frame.connect(tick)
	await ctx.wait(0.5)
	for _g in 1200:
		if not bridge._market_polling:
			break
		await ctx.wait(0.05)
	ctx.log("SETTLED %d ms after the emit" % (Time.get_ticks_msec() - t_emit[0]))
	await ctx.wait(1.5)
	app.get_tree().process_frame.disconnect(tick)
	ctx.log("FRAME longest %d ms after the handlers returned" % _longest)
	var wg = bridge.world_gen
	var pts: Array = wg.get_settlements()
	ctx.log("DIGEST settlements %d %s roads %s boxes %s" % [pts.size(), str(pts).md5_text(), str(wg.get_roads()).md5_text(), str(wg.urban_layout_boxes()).md5_text()])
	## What the map drew once the markers' job landed: its labels (which wait for the table) and its roads, none still
	## waiting on the table.
	var ov = app.viewport.overlay
	var pend := 0
	for w in ov._roads:
		pend += int((w as Dictionary).has("pending"))
	## The markers as drawn against the engine's exact offsets for the same zoom step (`MapOverlay._bank_sync(true)`
	## re-asks with `wait` and rewrites only what differs): how many markers stood somewhere else.
	var before: Array = []
	for st in ov._settlements:
		before.append((st as Dictionary).get("bank"))
	ov._bank_sync(true)
	var moved := 0
	var worst := 0.0
	for i in ov._settlements.size():
		var b = (ov._settlements[i] as Dictionary).get("bank")
		if not (before[i] is Vector2) or not (b is Vector2) or not (before[i] as Vector2).is_equal_approx(b):
			moved += 1
			if before[i] is Vector2 and b is Vector2:
				worst = maxf(worst, ((before[i] as Vector2) - (b as Vector2)).length())
	ctx.log("MARKERS %d of %d drawn away from the exact offsets, the farthest by %.3f cells" % [moved, ov._settlements.size(), worst])
	ctx.log("MAP labels %d roads %d pending %d settlements %d" % [ov._labels.size(), ov._roads.size(), pend, ov._settlements.size()])
	await ctx.capture("settled", 1600)
	ctx.log("RESULT DONE")
