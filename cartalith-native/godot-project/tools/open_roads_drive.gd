extends RefCounted
## Queue item 2a (Ruling HU's leftovers, 2026-11-30): opening a saved world by REAL input no longer builds the markers'
## table on the main thread; the map draws its roads at once with the ends that wait on the table carrying `pending`
## (`WorldGen.get_roads_live`), the table is built on its job, and the roads are read again when it lands
## (`EngineBridge.roads_landed`). Driven through the real shell on one form:
##
##   python -I <scratch>/run_drive.py desktop|phone OUT 900 res://tools/open_roads_drive.gd
##
## The run's worlds folder (`<APPDATA>/Godot/app_userdata/<project name>/Worlds/`) must hold `opentest.zip`, a save the
## shell made (`marker_async_drive.gd` writes one: `hu_marker_drive.zip`, copied there; seed 483920, which the row
## shows under the world's name). Steps: the start screen's row for that world is pressed (a mouse click on the desktop's welcome card, a touch on the phone's worlds list); then
##   1. right after the open, some drawn road waits on the table (the control: the path under test ran);
##   2. no markers' table was built on the main thread by the open (`market_points_stats().main` unchanged), and the
##      open's longest frame is logged;
##   3. once the job has landed, no drawn road waits, and the map's roads are, entry for entry, what a SEPARATE `WorldGen`
##      that opened the same file answers from `get_roads()` (the table built in place on this thread), with some end at
##      a market (control);
##   4. frames at the fit and at x16 on a town a road ends at, after the landing (opened and looked at).
## Mutant: `tools/roads_landed_mutant.py` (no `roads_landed`) leaves the roads pending: step 3 FAILs.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _pending(ov) -> int:
	var n := 0
	for w in ov._roads:
		n += int((w as Dictionary).has("pending"))
	return n


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	var wg = bridge.world_gen
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	var form := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	ctx.log("form %s, window %s" % [form, str(size)])
	## The start screen's row for the scratch world.
	var row := {}
	for _k in 80:
		var rows: Array = DriveCtx.dump_ui(ctx, "483920")
		if not rows.is_empty():
			row = rows[0]
			break
		await ctx.wait(0.25)
	_check(ctx, "the start screen lists the scratch world", not row.is_empty())
	if row.is_empty():
		ctx.capture("open_roads_%s_no_row" % form)
		ctx.log("has_world %s, welcome %s" % [str(bridge.has_world), str(app.open_project_dialog.visible)])
		for e in DriveCtx.dump_ui(ctx, ""):
			if String(e.get("text", "")) != "":
				ctx.log("ui: %s %s %s" % [String(e.get("class", "")), String(e.get("text", "")).left(60), str(e.get("rect", []))])
		ctx.log("RESULT FAIL (%d)" % _fails)
		return
	ctx.capture("open_roads_%s_start" % form)
	var s0: Dictionary = wg.market_points_stats()
	var r: Array = row["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	## A row may only select: then the screen's own open button.
	var tree: SceneTree = ctx.get_scene_root().get_tree()
	var worst := 0.0
	var last := Time.get_ticks_usec()
	var pending_at_open := -1
	var t_end := Time.get_ticks_msec() + 60000
	var pressed_open := false
	while Time.get_ticks_msec() < t_end:
		await tree.process_frame
		var now := Time.get_ticks_usec()
		worst = maxf(worst, (now - last) / 1000.0)
		last = now
		if bool(bridge.has_world) and not bool(bridge.generating) and app.viewport.overlay._roads.size() > 0:
			pending_at_open = _pending(app.viewport.overlay)
			break
		if not pressed_open and Time.get_ticks_msec() > t_end - 58000:
			for b in DriveCtx.dump_ui(ctx, "OPEN"):
				if String(b.get("class", "")) == "Button" and String(b.get("text", "")).strip_edges().to_upper() == "OPEN":
					var br: Array = b["rect"]
					pressed_open = true
					await DriveCtx.click(ctx, Vector2(br[0] + br[2] / 2.0, br[1] + br[3] / 2.0))
					break
	ctx.log("opened %s; %d drawn roads wait on the table right after; longest frame from the press %.0f ms" % [str(app.get("current_project_path")), pending_at_open, worst])
	ctx.capture("open_roads_%s_opened" % form)
	_check(ctx, "1. right after the open some drawn road waits on the table (the control)", pending_at_open > 0, "%d" % pending_at_open)
	var ov = app.viewport.overlay
	for _g in 400:
		if not bridge._market_polling and _pending(ov) == 0:
			break
		await ctx.wait(0.1)
	await ctx.wait(0.5)
	var s1: Dictionary = wg.market_points_stats()
	_check(ctx, "2. the open built no markers' table on the main thread", int(s1["main"]) == int(s0["main"]) and int(s1["worker"]) > int(s0["worker"]), "%s -> %s" % [str(s0), str(s1)])
	var path := String(app.get("current_project_path"))
	var fresh = ClassDB.instantiate("WorldGen")
	var ok: bool = bool((fresh.project_open(path) as Dictionary).get("ok", false))
	var exact: Array = fresh.get_roads() if ok else []
	var drawn: Array = ov._roads
	var off := 0
	var at_market := 0
	for i in exact.size():
		var e: Dictionary = exact[i]
		at_market += int(e.has("town_a")) + int(e.has("town_b"))
		if i >= drawn.size() or (drawn[i] as Dictionary) != e:
			off += 1
	ctx.log("landed: %d drawn, %d pending; a separate WorldGen's exact roads %d, %d ends at a market, %d differ" % [drawn.size(), _pending(ov), exact.size(), at_market, off])
	_check(ctx, "3. once landed no road waits and the map's roads are a separate in-place build's (ends at a market: the control)", _pending(ov) == 0 and exact.size() > 0 and at_market > 0 and drawn.size() == exact.size() and off == 0, "%d of %d differ, %d pending" % [off, exact.size(), _pending(ov)])
	## 4. Frames: the fit, then x16 on the first town a road ends at.
	var host = app.viewport
	host.reset_view()
	await ctx.wait(1.0)
	ctx.capture("open_roads_%s_landed_fit" % form)
	var places: Array = bridge.settlements()
	for w in drawn:
		if (w as Dictionary).has("town_a"):
			for s in places:
				if int(s["tid"]) == int(w["town_a"]):
					host._zoom_at(host.size * 0.5, 16.0)
					host.move_view_to(float(s["x"]), float(s["y"]))
					await ctx.wait(3.0)
					ctx.capture("open_roads_%s_landed_x16" % form)
					ctx.log("x16 frame on %s (%s, %s)" % [str(s.get("name", "")), str(s["x"]), str(s["y"])])
					break
			break
	ctx.log("RESULT %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
