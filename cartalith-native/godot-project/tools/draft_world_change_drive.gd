extends RefCounted
## G1 caveat (found-bug sweep 2026-10-11): `world_loaded` from a world change that KEEPS the world (a fjord carve, a centring) must
## not restart an open Way draft; a different world (a save opened through the call File > Open makes, `bridge.load_save`) may.
## Real input: the Way tool is armed through `app.arm_tool` and two points are CLICKED on the map with real mouse events.
##   fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/draft_world_change_drive.gd --dll DLL --out DIR --root ROOT
## Mutant: `draft_world_change_mutant.py` (the epoch guard off: the carve then restarts the draft and the keep checks go red).
var _fails := 0

## Phone only: canvas spots on the open map (450x975 phone form, measured on the 2026-11-29 frame
## `r1_draft_two_points`): below the top bar and the scale bar, above the hint toast (y 460) and the WAY sheet,
## clear of the big map label. `reset_view` frames the phone's map at 338 percent, so a settlement-based pick
## projected off screen (settlement 0 at view x -283) and the clicks never reached the map.
const PHONE_SPOTS := [Vector2(120, 300), Vector2(320, 300), Vector2(220, 420), Vector2(200, 250)]

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _infra(app) -> Object:
	for ws in app._workspaces:
		var i = ws.get("_infra") if ws != null else null
		if i != null and is_instance_valid(i):
			return i
	return null

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var bridge = app.bridge
	var size: Vector2 = root.get_viewport().get_visible_rect().size
	var phone := size.x < 700.0
	ctx.log("form: canvas %s %s" % [str(size), "phone" if phone else "desktop/tablet"])
	var start := {}
	for t in ["Continue without a world", "+ NEW WORLD"]:
		for e in DriveCtx.dump_ui(ctx, t):
			start = e
		if not start.is_empty():
			break
	if not start.is_empty():
		await DriveCtx.click(ctx, Vector2(start["rect"][0] + start["rect"][2] / 2.0, start["rect"][1] + start["rect"][3] / 2.0))
		if phone:
			for e in DriveCtx.dump_ui(ctx, "CANCEL"):
				await DriveCtx.click(ctx, Vector2(e["rect"][0] + e["rect"][2] / 2.0, e["rect"][1] + e["rect"][3] / 2.0))
	await ctx.wait(1.0)
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.5)
	await ctx.wait(3.0)
	app.select_domain("civilization")
	await ctx.wait(1.0)
	var infra := _infra(app)
	_check(ctx, "the infrastructure workspace is reachable", infra != null)
	app.arm_tool("way")
	await ctx.wait(1.0)
	app.viewport.reset_view()
	await ctx.wait(0.5)
	var ss: Array = bridge.settlements()
	## Three places far apart (the click snaps to a place or way, and a repeat on one point is not a new stop).
	var picks: Array = [0]
	for want in 2:
		var best := -1
		var bd := 1.0e9
		for i in ss.size():
			if picks.has(i):
				continue
			var dmin := 1.0e9
			for j in picks:
				dmin = minf(dmin, Vector2(ss[i]["x"], ss[i]["y"]).distance_to(Vector2(ss[j]["x"], ss[j]["y"])))
			var x := float(ss[i]["x"])
			var y := float(ss[i]["y"])
			## inland of the map edge (the dock and bars cover the rim) and 40+ cells from every earlier pick; nearest 70 cells away
			if x < 40.0 or y < 40.0 or x > 470.0 or y > 290.0 or dmin < 40.0:
				continue
			if best < 0 or absf(dmin - 70.0) < bd:
				bd = absf(dmin - 70.0)
				best = i
		picks.append(best)
	for k in 2:
		var p: Vector2 = PHONE_SPOTS[k] if phone else app.viewport.global_position + app.viewport.grid_to_view(float(ss[picks[k]]["x"]), float(ss[picks[k]]["y"]))
		await DriveCtx.click(ctx, p)
		await ctx.wait(0.4)
	var n0: int = (infra.get("_way_points") as PackedVector2Array).size()
	_check(ctx, "two real clicks made a two-point draft", n0 == 2, str(n0))
	await ctx.capture("draft_two_points")
	var loads := [0]
	bridge.world_loaded.connect(func(): loads[0] += 1)
	# same world: a fjord carve and a centring both emit world_loaded and keep the engine's InfraTools
	var epoch := int(bridge.world_epoch)
	var f: Dictionary = bridge.carve_fjords()
	await ctx.wait(2.0)
	ctx.log("carve_fjords: %s loads=%d" % [str(f), loads[0]])
	_check(ctx, "positive control: the fjord carve answered ok and emitted world_loaded", bool(f.get("ok", false)) and loads[0] >= 1, "%s loads=%d" % [str(f), loads[0]])
	_check(ctx, "a same-world change does not move the epoch", int(bridge.world_epoch) == epoch)
	_check(ctx, "the draft survived the same-world changes (2 points)", (infra.get("_way_points") as PackedVector2Array).size() == 2, str((infra.get("_way_points") as PackedVector2Array).size()))
	app.viewport.reset_view()
	await ctx.wait(0.5)
	var p2: Vector2 = PHONE_SPOTS[2] if phone else app.viewport.global_position + app.viewport.grid_to_view(float(ss[picks[2]]["x"]), float(ss[picks[2]]["y"]))
	await DriveCtx.click(ctx, p2)
	await ctx.wait(0.4)
	_check(ctx, "a third click still lands in the engine's draft (3 points)", (infra.get("_way_points") as PackedVector2Array).size() == 3, str((infra.get("_way_points") as PackedVector2Array).size()))
	await ctx.capture("draft_after_same_world")
	# a different world: save this one, generate another, then open the first (File > Open's own call)
	var path: String = ProjectSettings.globalize_path("user://r8_g1_save.zip")
	_check(ctx, "positive control: the world saved to a scratch file", bool(bridge.save_project(path)), path)
	var e1 := int(bridge.world_epoch)
	var ok_open: bool = bridge.load_save(path)
	await ctx.wait(2.0)
	_check(ctx, "positive control: the save opened", ok_open)
	_check(ctx, "opening a save moves the epoch", int(bridge.world_epoch) > e1)
	_check(ctx, "opening a world drops the old draft (0 points)", (infra.get("_way_points") as PackedVector2Array).size() == 0, str((infra.get("_way_points") as PackedVector2Array).size()))
	app.viewport.reset_view()
	await ctx.wait(1.0)
	ctx.log("after open: armed_tool=%s active_infra_tool=%s" % [app.armed_tool, str(infra.get("_active_infra_tool"))])
	var ss2: Array = bridge.settlements()
	var p3: Vector2 = PHONE_SPOTS[3] if phone else app.viewport.global_position + app.viewport.grid_to_view(float(ss2[0]["x"]), float(ss2[0]["y"]))
	await DriveCtx.click(ctx, p3)
	await ctx.wait(0.4)
	_check(ctx, "and the armed Way tool draws on the opened world (1 point)", (infra.get("_way_points") as PackedVector2Array).size() == 1, str((infra.get("_way_points") as PackedVector2Array).size()))
	if (infra.get("_way_points") as PackedVector2Array).size() == 0:
		ctx.log("diag: click at canvas %s (desktop/tablet: settlement 0 %s); direct engine append says %s; has_world=%s" % [str(p3), str(ss2[0]), str(bridge.way_append_point(float(ss2[0]["x"]), float(ss2[0]["y"]))), str(bridge.has_world)])
	await ctx.capture("draft_after_open")
	ctx.log("G1 DRAFT %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
