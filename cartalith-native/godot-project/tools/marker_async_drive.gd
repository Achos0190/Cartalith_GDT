extends RefCounted
## Ruling HU item 2 (owner, 2026-11-23): a live sea-level move, a sculpt, opening a save and a parameter write no longer
## rebuild the markers' table (`WorldGen.market_points`, every settlement's town origin and market) on the main thread;
## the engine answers the last table and builds the new one on a thread of its own, which `EngineBridge._market_poll`
## lands. Driven through the REAL shell on one form:
##   python -I <evidence>/run_drive.py desktop OUT 900 res://tools/marker_async_drive.gd [HU_SEED=… HU_GW=… HU_GH=…]
## (defaults 483920, 384, 288; `run_drive.py` holds `C:/cw/.win_lock` with an owner file). Per case it prints, from
## `WorldGen.market_points_stats()` ({main, worker, last_ms}), how many tables were built on the main thread, the
## shell's marker call right after the change (`EngineBridge.settlement_bank_offsets`, the call that used to build
## in place) and the longest frame in the four seconds after it. Checks (`ok` / `FAIL`), per case:
##   1. no table was built on the main thread;
##   2. a table landed from the job (the worker count rose) within 20 s;
##   3. once landed, the shell's markers are the exact ones (`set_markers_async(false)`, the table built in place);
##   4. the change moved the table's key at all (the control: the job ran because the world changed);
##   5. the map's markers stand where the landed table puts them (the overlay re-asked when it landed);
## then 6. a ten-step sea-level drag runs one job at a time and settles on the exact markers, and 7. an export copy made
## right after a change, before the job lands, bakes the exact markers (the last table differing is its control);
## after the OPEN case, 8. the map's roads (drawn while the table was built, read again when it landed: queue item 2a,
## 2026-11-30) are a separate `WorldGen`'s exact `get_roads()` for the same save (`_open_roads`). Each case also logs
## what the change itself held the main thread for. Mutant for 8: `tools/roads_landed_mutant.py`.
## Env `HU_MAPFIRST=1` runs the map's own rebuild before the marker call (the app's order, queue item 2a (a)); `HU_GW`, `HU_GH`, `HU_SEED` size the world;
## the line printed per case then also carries the map's colour texture ms and the job's snapshot ms on the main thread (`snap_ms`).
## Against a build without the job (no `market_points_poll`: the state before this ruling) checks 1 to 3 FAIL, which
## is the drive's mutant; that run is the BEFORE timing.

var _fails := 0
## HU_MAPFIRST=1 (queue item 2a (a), 2026-11-29): the order the app runs in. A sea-level move or a sculpt is followed at once
## by the map's own rebuild (`bridge.color_texture()`, as `world_workspace._apply_sea_level_live` calls it), which builds the
## river geometry; the markers' call comes after it. Unset, the marker call is the first reader after the change, as it
## was in this drive before, and pays for the geometry the map would have built.
var _map_first := OS.get_environment("HU_MAPFIRST") == "1"
var _map_ms := 0.0
## Queue item 2a: how many of the map's roads carried `pending` right after the last case's change (`_case`).
var _pending_after := 0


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


## The longest frame, ms, over `secs` seconds of the shell running.
func _longest_frame(ctx, secs: float) -> float:
	var tree: SceneTree = ctx.get_scene_root().get_tree()
	var worst := 0.0
	var t_end := Time.get_ticks_msec() + int(secs * 1000.0)
	var last := Time.get_ticks_usec()
	while Time.get_ticks_msec() < t_end:
		await tree.process_frame
		var now := Time.get_ticks_usec()
		worst = maxf(worst, (now - last) / 1000.0)
		last = now
	return worst


## The live (async) answer at `ppc` once every markers' job has landed: since 2026-11-29 the bank points for a new
## world state are a job of their own too (`WorldGen.bank_points_poll`), so the first async ask after the table
## lands answers the last offsets and starts it; this asks until two answers agree with no job running.
func _settled_async(ctx, bridge, ppc: float) -> PackedVector2Array:
	var r: PackedVector2Array = bridge.settlement_bank_offsets(ppc, -1.0, false)
	for _k in 200:
		await ctx.wait(0.1)
		if bridge._market_polling:
			continue
		var r2: PackedVector2Array = bridge.settlement_bank_offsets(ppc, -1.0, false)
		if r2 == r and not bridge._market_polling:
			return r2
		r = r2
	return r


func _case(ctx, app, bridge, name: String, change: Callable) -> void:
	var wg = bridge.world_gen
	var has_job: bool = wg.has_method("market_points_poll")
	var s0: Dictionary = wg.market_points_stats()
	## Queue item 2a (2026-11-30): what the change itself held the main thread for (an open's `refresh` read the roads,
	## and through them built the markers' table, here).
	var tc := Time.get_ticks_usec()
	await change.call()
	_pending_after = 0
	for w in app.viewport.overlay._roads:
		_pending_after += int((w as Dictionary).has("pending"))
	ctx.log("%s: the change itself took %.0f ms; %d drawn roads wait on the table right after it" % [name, (Time.get_ticks_usec() - tc) / 1000.0, _pending_after])
	_map_ms = 0.0
	if _map_first:
		var tm := Time.get_ticks_usec()
		bridge.color_texture()
		_map_ms = (Time.get_ticks_usec() - tm) / 1000.0
	## What the shell does next: the map asks for its markers (`MapOverlay.bank_stale`, as a repaint or a zoom does).
	var tq := Time.get_ticks_usec()
	bridge.settlement_bank_offsets(2.4, -1.0, false)
	var q_ms := (Time.get_ticks_usec() - tq) / 1000.0
	app.viewport.overlay.bank_stale()
	var worst := await _longest_frame(ctx, 4.0)
	var t0 := Time.get_ticks_msec()
	while int(wg.market_points_stats()["worker"]) == int(s0["worker"]) and Time.get_ticks_msec() - t0 < 20000:
		await ctx.wait(0.1)
	await ctx.wait(0.3)
	var s1: Dictionary = wg.market_points_stats()
	ctx.log("%s: main-thread builds %d -> %d, job tables %d -> %d (last %.0f ms); the shell's marker call %.1f ms (map first %s: colour texture %.1f ms; the job's snapshot on the main thread %.1f ms); longest frame in 4 s %.0f ms" % [name, int(s0["main"]), int(s1["main"]), int(s0["worker"]), int(s1["worker"]), float(s1["last_ms"]), q_ms, str(_map_first), _map_ms, float(s1.get("snap_ms", -1.0)), worst])
	_check(ctx, name + ": no table built on the main thread", int(s1["main"]) == int(s0["main"]), str(s1))
	_check(ctx, name + ": a table landed from the job", int(s1["worker"]) > int(s0["worker"]), str(s1))
	var got: PackedVector2Array = await _settled_async(ctx, bridge, 2.4)
	if has_job:
		wg.set_markers_async(false)
	var exact: PackedVector2Array = wg.settlement_bank_offsets(2.4, -1.0)
	var s2: Dictionary = wg.market_points_stats()
	_check(ctx, name + ": the markers are the exact ones once landed", got.size() > 0 and got == exact, "%d markers" % got.size())
	_check(ctx, name + ": the change moved the table (the control)", int(s1["worker"]) > int(s0["worker"]) or int(s1["main"]) > int(s0["main"]) or int(s2["main"]) > int(s1["main"]), str(s2))
	## 5. The map took the landed table: the offsets the overlay stamped on its markers are the exact ones for the
	## density it draws at (`EngineBridge._market_poll` re-asks through `bank_params_changed`).
	var ov = app.viewport.overlay
	for _g in 200:
		if not bridge._market_polling and not ov._bank_dirty:
			break
		await ctx.wait(0.1)
	var ppc: float = ov._bank_ppc
	var at_ppc: PackedVector2Array = wg.settlement_bank_offsets(ppc, -1.0) if ppc > 0.0 else PackedVector2Array()
	var off := 0
	for i in mini(ov._settlements.size(), at_ppc.size()):
		var b = (ov._settlements[i] as Dictionary).get("bank")
		if not (b is Vector2) or (b as Vector2).distance_to(at_ppc[i]) > 1e-4:
			off += 1
	_check(ctx, name + ": the map's markers stand where the landed table puts them", ppc > 0.0 and at_ppc.size() > 0 and off == 0, "%d of %d markers elsewhere at ppc %.3f" % [off, at_ppc.size(), ppc])


## 8. Queue item 2a (2026-11-30): after an open the live map drew its roads without the markers' table
## (`WorldGen.get_roads_live`: ends that wait on it carry `pending`) and read them again when the job landed
## (`EngineBridge.roads_landed`). Once settled, the map's roads are the exact ones: entry for entry what a SEPARATE
## `WorldGen` that opened the same save answers from `get_roads()`, whose table is built in place on this thread
## (an independent build, not the cache the job filled). Controls: some road ends at a town's market (`town_a`/`town_b`,
## so the table was read at all) and the save's roads are not empty. Mutant: `EngineBridge._market_poll` never emitting
## `roads_landed` (`tools/roads_landed_mutant.py`) leaves the map's roads pending and turns both checks red.
func _open_roads(ctx, app, bridge, path: String) -> void:
	## The control: right after the open the map drew roads that waited on the table (the path under test ran).
	_check(ctx, "OPEN ROADS: right after the open some drawn road waited on the table (the control)", _pending_after > 0, "%d" % _pending_after)
	var ov = app.viewport.overlay
	for _g in 200:
		if not bridge._market_polling:
			break
		await ctx.wait(0.1)
	var drawn: Array = ov._roads
	var pending := 0
	for w in drawn:
		pending += int((w as Dictionary).has("pending"))
	var fresh = ClassDB.instantiate("WorldGen")
	var r: Dictionary = fresh.project_open(path)
	var tq := Time.get_ticks_usec()
	var exact: Array = fresh.get_roads() if bool(r.get("ok", false)) else []
	var exact_ms := (Time.get_ticks_usec() - tq) / 1000.0
	var at_market := 0
	var off := 0
	for i in exact.size():
		var e: Dictionary = exact[i]
		at_market += int(e.has("town_a")) + int(e.has("town_b"))
		if i >= drawn.size() or (drawn[i] as Dictionary) != e:
			off += 1
	ctx.log("OPEN ROADS: %d drawn, %d still pending; a separate WorldGen's exact roads %d (%.0f ms in place), %d ends at a market, %d differ from the map's" % [drawn.size(), pending, exact.size(), exact_ms, at_market, off])
	_check(ctx, "OPEN ROADS: no road on the map still waits on the table", drawn.size() > 0 and pending == 0, "%d pending" % pending)
	_check(ctx, "OPEN ROADS: the map's roads are a separate in-place build's, entry for entry (ends at a market: the control)", exact.size() > 0 and at_market > 0 and drawn.size() == exact.size() and off == 0, "%d of %d differ" % [off, exact.size()])


## 6. A sea-level drag (ten steps 100 ms apart, the map asking after each) starts one job at a time, not one per step,
## builds nothing on the main thread, and once it settles the markers are the exact ones.
func _drag(ctx, bridge) -> void:
	var wg = bridge.world_gen
	var s0: Dictionary = wg.market_points_stats()
	var worst := 0.0
	var t_drag := Time.get_ticks_msec()
	for k in 10:
		bridge.sea_level_live(0.52 + 0.002 * k)
		if _map_first:
			bridge.color_texture()
		var tq := Time.get_ticks_usec()
		bridge.settlement_bank_offsets(2.4, -1.0, false)
		worst = maxf(worst, (Time.get_ticks_usec() - tq) / 1000.0)
		await ctx.wait(0.1)
	var drag_s := (Time.get_ticks_msec() - t_drag) / 1000.0
	await ctx.wait(8.0)
	var s1: Dictionary = wg.market_points_stats()
	var landed := int(s1["worker"]) - int(s0["worker"])
	var jobs := int(s1.get("jobs", 0)) - int(s0.get("jobs", 0))
	ctx.log("SEA LEVEL DRAG, 10 steps: main-thread builds %d -> %d, jobs started %d, tables landed %d; the slowest marker call %.1f ms" % [int(s0["main"]), int(s1["main"]), jobs, landed, worst])
	_check(ctx, "DRAG: no table built on the main thread", int(s1["main"]) == int(s0["main"]), str(s1))
	## A job takes about 0.8 s and the drag 1 s, so one at a time starts 2 or 3; one per step would start 10. With the map
	## first (HU_MAPFIRST) each step also pays the map's own rebuild, which at 2 048 cells (1.5 s) outlasts a job, so a job per
	## step is still one at a time there: the bound is the drag's length over a job's, plus the one the last step starts.
	var job_s := maxf(0.1, float(s1["last_ms"]) / 1000.0)
	var bound := maxi(4, int(ceil(drag_s / job_s)) + 1)
	_check(ctx, "DRAG: one job at a time (at most %d started for 10 steps over %.1f s) and a table landed" % [bound, drag_s], jobs >= 1 and jobs <= bound and landed >= 1, "%d started, %d landed" % [jobs, landed])
	var got: PackedVector2Array = await _settled_async(ctx, bridge, 2.4)
	var exact: PackedVector2Array = bridge.settlement_bank_offsets(2.4, -1.0)
	_check(ctx, "DRAG: once settled the markers are the exact ones", got.size() > 0 and got == exact, "%d markers" % got.size())


## 7. An export copy made right after a change, before the job lands, bakes the exact markers, not the last table.
func _export(ctx, app, bridge) -> void:
	var ov = app.viewport.overlay
	var opts := {"settlements": true, "settlement_tier": "all"}
	var eo = load("res://shell/export_overlay.gd").new()
	app.add_child(eo)
	var err: String = eo.setup(ov, 4096, 3072, opts)
	if err != "":
		_check(ctx, "EXPORT: the export copy builds", false, err)
		return
	eo.overlay._settle_pos(eo.overlay._settlements[0], eo.overlay.displayed_rect())
	var xppc: float = eo.overlay._bank_ppc
	eo.queue_free()
	await ctx.wait(0.2)
	bridge.sea_level_live(0.6)
	var stale: PackedVector2Array = bridge.settlement_bank_offsets(xppc, -1.0, false)
	var eo2 = load("res://shell/export_overlay.gd").new()
	app.add_child(eo2)
	err = eo2.setup(ov, 4096, 3072, opts)
	_check(ctx, "EXPORT: the export copy builds", err == "", err)
	if err != "":
		return
	var xo = eo2.overlay
	xo._settle_pos(xo._settlements[0], xo.displayed_rect())
	var exact: PackedVector2Array = bridge.settlement_bank_offsets(xo._bank_ppc, -1.0)
	var off := 0
	var moved := 0
	for i in mini(xo._settlements.size(), exact.size()):
		off += int(((xo._settlements[i] as Dictionary).get("bank", Vector2.ZERO) as Vector2).distance_to(exact[i]) > 1e-4)
		moved += int(i < stale.size() and stale[i].distance_to(exact[i]) > 1e-4)
	ctx.log("EXPORT right after sea level 0.60: ppc %.2f, %d of %d markers differ between the last table and the exact one; %d of the copy's stand elsewhere than the exact" % [xo._bank_ppc, moved, exact.size(), off])
	_check(ctx, "EXPORT: the last table differs from the exact one (the control)", moved > 0, "%d" % moved)
	_check(ctx, "EXPORT: the copy's markers are the exact ones", exact.size() > 0 and off == 0 and is_equal_approx(xo._bank_ppc, xppc), "%d elsewhere" % off)
	eo2.queue_free()


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	await ctx.wait(1.5)
	await _past_welcome(ctx)
	var req := {"seed": int(_env("HU_SEED", "483920")), "width_km": 800.0, "grid_w": int(_env("HU_GW", "384")), "grid_h": int(_env("HU_GH", "288")), "archetype": "", "villages": true}
	bridge.generate(req)
	await ctx.wait(0.2)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 900000:
		await ctx.wait(0.25)
	await ctx.wait(3.0)
	var on: bool = bool(bridge.world_gen.get_params().get("civ.bank_sites", false))
	_check(ctx, "the switch is on and the world has settlements (the control)", on and bridge.settlements().size() > 0, "%d settlements" % bridge.settlements().size())
	## Saved now, opened after the sculpt: the opened world differs from the one on screen, as a real open does.
	var path := OS.get_environment("HN_OUT").path_join("hu_marker_drive.zip")
	bridge.save_project(path)
	await _case(ctx, app, bridge, "SEA LEVEL 0.50 -> 0.51", func() -> void:
		bridge.sea_level_live(0.51))
	await _case(ctx, app, bridge, "SCULPT a stroke, committed", func() -> void:
		var gs: Vector2i = bridge.grid_size()
		bridge.sculpt_begin_stroke()
		for k in 12:
			bridge.sculpt_add_point(gs.x * (0.3 + 0.02 * k), gs.y * 0.5)
		bridge.sculpt_end_stroke()
		bridge.sculpt_commit("Ruling HU drive"))
	await _case(ctx, app, bridge, "OPEN the save made before the sea-level move", func() -> void:
		bridge.load_save(path))
	await _open_roads(ctx, app, bridge, path)
	var hug: bool = bool(bridge.world_gen.get_params().get("urban_wall_hug", false))
	await _case(ctx, app, bridge, "PARAMETER WRITE urban_wall_hug", func() -> void:
		bridge.param_write("urban_wall_hug", not hug))
	await _drag(ctx, bridge)
	await _export(ctx, app, bridge)
	ctx.log("RESULT %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
