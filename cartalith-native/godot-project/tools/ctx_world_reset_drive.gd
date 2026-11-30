extends RefCounted
## Protects `right_dock.gd::_WORLD_BOUND_CONTEXTS` (OUTSTANDING Discipline defects row, BK batch 37): after a regenerate
## the Context panel must not keep showing a route, faction, measurement, conflict or region from the replaced world.
## Per context: the selection is made through the dock's own public entry (the call the workspace row or tool makes),
## the panel's texts that the sample panel does not draw are read back as a positive control, then the world is regenerated with REAL input
## (File > New world, the "New seed" dice, "Generate world"), and the panel must have fallen back to the sample reading.
##   fennara_drive.py GODOT --shell desktop|tablet res://tools/ctx_world_reset_drive.gd --dll DLL --out DIR --root ROOT --timeout 1500
## Mutant: in the root's copy of `shell/right_dock.gd`, cut `_WORLD_BOUND_CONTEXTS` back to its old five entries
## (`[CTX_RIVER, CTX_LANDMARK, CTX_ICON, CTX_LABEL, CTX_POI]`): every "after regenerate" check goes red.
var _fails := 0

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _centre(e: Dictionary) -> Vector2:
	return Vector2(e["rect"][0] + e["rect"][2] / 2.0, e["rect"][1] + e["rect"][3] / 2.0)

## Every visible Label/Button text inside the Context panel body, lower-cased (an independent read of the live tree).
func _panel_texts(app) -> Array:
	var out := []
	var stack: Array = [app.right_dock_body]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		if n is CanvasItem and not (n as CanvasItem).is_visible_in_tree():
			continue
		if (n is Label or n is Button) and str(n.text) != "":
			out.append(str(n.text).strip_edges().to_lower())
		stack.append_array(n.get_children())
	return out

## Real-input regenerate: File > New world, click the dice (tooltip "New seed ..."), click "Generate world";
## answers a discard prompt if one appears. True once `generation_finished` fired and the run ended.
func _regenerate(ctx, app, bridge) -> bool:
	var fin := [0]
	var cb := func(_ok): fin[0] += 1
	bridge.generation_finished.connect(cb)
	var opened: bool = await DriveCtx.menu_open(ctx, "File", "New world")
	await ctx.wait(1.5)
	var dice := {}
	for e in DriveCtx.dump_ui(ctx):
		if str(e["tooltip"]).begins_with("New seed") and e["enabled"]:
			dice = e
	if not dice.is_empty():
		await DriveCtx.click(ctx, _centre(dice))
		await ctx.wait(1.0)
	var go := {}
	for e in DriveCtx.dump_ui(ctx, "Generate world"):
		if e["class"] == "Button" and e["enabled"] and str(e["text"]) == "Generate world":
			go = e
	ctx.log("regen: menu=%s dice=%s button=%s" % [str(opened), str(not dice.is_empty()), str(not go.is_empty())])
	if not opened or dice.is_empty() or go.is_empty():
		bridge.generation_finished.disconnect(cb)
		return false
	await DriveCtx.click(ctx, _centre(go))
	await ctx.wait(1.0)
	for e in DriveCtx.dump_ui(ctx, "Discard and create"):
		await DriveCtx.click(ctx, _centre(e))
	var t0 := Time.get_ticks_msec()
	while fin[0] == 0 and Time.get_ticks_msec() - t0 < 240000:
		await ctx.wait(0.5)
	await _settle(ctx, bridge)
	bridge.generation_finished.disconnect(cb)
	if app.new_world_dialog.visible:  # cleanup only, so the next case opens it again from the menu
		app.new_world_dialog.hide()
		await ctx.wait(0.5)
	ctx.log("regen: finished=%d in %d ms" % [fin[0], Time.get_ticks_msec() - t0])
	return fin[0] > 0

## Waits until the engine has been idle for 3 s running: `generation_finished` is followed by the landmark worker,
## which sets `bridge.generating` again and holds a busy overlay that swallows input and defers the dock's rebuild.
func _settle(ctx, bridge) -> void:
	var t0 := Time.get_ticks_msec()
	var idle := 0
	while idle < 6 and Time.get_ticks_msec() - t0 < 240000:
		idle = 0 if bool(bridge.generating) else idle + 1
		await ctx.wait(0.5)

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var bridge = app.bridge
	var dock = app.right_dock_ctrl
	for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
		await DriveCtx.click(ctx, _centre(e))
	await ctx.wait(1.0)
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.5)
	await _settle(ctx, bridge)
	var roads: Array = bridge.roads()
	var conflicts: Array = bridge.conflict_list()
	ctx.log("world: %d settlements, %d roads, %d conflicts" % [bridge.settlements().size(), roads.size(), conflicts.size()])
	## [context id, header title, selection call]
	var cases := [
		["route", "route", func(): dock.show_route(roads[0], "road")],
		["faction", "faction", func(): dock.show_faction(0)],
		["measure", "measure", func():
			bridge.measure_begin()
			bridge.measure_add_point(100.0, 100.0)
			bridge.measure_add_point(200.0, 150.0)
			dock.show_measure(bridge.measure_result(), "distance")],
		["conflict", "conflict", func(): dock.show_conflict(int(conflicts[0].get("id", 0)) if not conflicts.is_empty() else 0)],
		["region", "region select", func():
			bridge.region_set(100.0, 80.0, 60.0, 40.0)
			dock.show_region(bridge.region_get())],
	]
	for c in cases:
		var id: String = c[0]
		var base := _panel_texts(app)  # the sample panel this world draws before the selection
		_check(ctx, "%s: starts from the sample reading" % id, str(dock._context) == "sample", str(dock._context))
		(c[2] as Callable).call()
		await ctx.wait(1.0)
		## the texts only the selection's panel draws: what must be gone after the regenerate
		var uniq := _panel_texts(app).filter(func(t): return not base.has(t))
		_check(ctx, "%s: selected (dock context '%s')" % [id, str(dock._context)], str(dock._context) == id)
		_check(ctx, "%s: positive control, the panel draws %d texts the sample panel does not" % [id, uniq.size()], uniq.size() > 0, str(uniq.slice(0, 4)))
		await ctx.capture("%s_selected" % id)
		var ok: bool = await _regenerate(ctx, app, bridge)
		_check(ctx, "%s: the real-input regenerate ran" % id, ok)
		var after := _panel_texts(app)
		_check(ctx, "%s: after regenerate the dock is back on sample" % id, str(dock._context) == "sample", str(dock._context))
		var left := uniq.filter(func(t): return after.has(t))
		_check(ctx, "%s: after regenerate none of the selection's texts remain" % id, uniq.size() > 0 and left.is_empty(), str(left.slice(0, 4)))
		await ctx.capture("%s_after_regen" % id)
		roads = bridge.roads()
		conflicts = bridge.conflict_list()
	ctx.log("CTX WORLD RESET %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
