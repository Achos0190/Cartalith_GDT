extends "res://_regenflow_probe.gd"

## FX-08c's pictures for the owner, taken from the running app: the waiting list with `--rows` rows; and, on the shell that has the
## list beside the map, a row's place shown and a town put down while it is open. Runs on the shell before the step as well.
## Copy it beside `_regenflow_probe.gd` in the project copy; run `_waitpics_probe.tscn ... --legs pics --rows N --tag T`.

func _list() -> Control:
	return super() if app.right_dock_ctrl.has_method("open_waiting_list") else null

## The world of the pictures, with the settlements in `only` (ids; all when empty) edited, made again under a colder north.
func _made(only: Array) -> Array:
	app.arm_tool("inspect")
	bridge.world_gen.reset_params()
	bridge.world_gen.set_params({"tect.plates": 9})
	bridge.generate({"seed": SEED, "width_km": KM, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": bridge.param_get("sea_level")}, true)
	await _idle()
	app.new_world_dialog.adopt_opened_world(SEED, bridge.grid_size(), bridge.last_width_km)
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		var s: Dictionary = g.get_settlements()[i]
		if only.is_empty() or int(s["tid"]) in only:
			g.civ_edit_settlement(i, {"name": s["name"], "population": int(s["population"]) + 1} if s.has("population") else {"name": String(s["name"]) + " Vale"})
	bridge.param_set(_arg("--dial", "climate.lat_n"), float(_arg("--to", "62")))
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	return Cards.shown_rows(bridge.regenerate_unfitted())

func pics() -> void:
	var want := int(_arg("--rows", "10"))
	var all := (await _made([])).filter(func(r): return r["kind"] == "place")
	print("FLOW note %d settlements would wait" % all.size())
	var ids := []
	for i in want:   # spread over the list, not its first few
		ids.append(int(all[i * all.size() / want]["id"]))
	var rows := await _made(ids)
	print("FLOW note %d rows" % rows.size())
	app._select_domain("civil")
	if DccTheme.is_phone():
		app.set_phone_detent("peek")
	await get_tree().create_timer(1.0).timeout
	for d in _vp.find_children("*", "AcceptDialog", true, false):   # the cards the shell before the step opened by itself
		if d.visible:
			d.hide()
	app.open_waiting_list()
	await get_tree().create_timer(4.0).timeout   # the map's sharper tiles
	await _shot("%d_rows" % want)
	if _list() == null:
		return
	var rd = app.right_dock_ctrl
	if DccTheme.is_phone():   # the sheet's header is one tap target high, and gets its own size back at the list's end
		var head: Control = app.right_dock_title.get_parent()
		var high: float = head.size.y / app.phone_scale()
		rd.close_waiting_list()
		var after: float = head.custom_minimum_size.y / app.phone_scale()
		app.open_waiting_list()
		_check("header %.0f dp with the list, %.0f without" % [high, after], high < 46.0 and after > 80.0)
	await _press(rd._waiting_col.find_children("ShowPlace*", "", true, false)[1], "a row")
	await get_tree().create_timer(4.0).timeout
	await _shot("%d_rows_place_shown" % want)
	app.arm_tool("settlement")
	var n := bridge.settlements().size()
	var free := _free_map()
	for i in 60:
		var g: Vector2 = Vector2(rows[1]["x"], rows[1]["y"]) + Vector2.from_angle(i * 2.4) * (6.0 + i * 0.4)
		if bridge.settlements().size() == n and free.grow(-60).has_point(_at(g.x, g.y)):
			await _on_map(_at(g.x, g.y), _at(g.x, g.y))
	print("FLOW note towns %d -> %d" % [n, bridge.settlements().size()])
	await get_tree().create_timer(4.0).timeout
	await _shot("%d_rows_town_placed" % want)
	# Are the app's rivers in the pictures? Along a river the ink differs from the ground beside it; 40 px off it does not.
	var im := _vp.get_texture().get_image()
	var ink := [0, 0]
	var seen := 0
	for r in bridge.rivers(2):
		for q in r["render_points"]:
			var at := _at(q.x - 0.5, q.y - 0.5)
			if free.grow(-60).has_point(at):
				seen += 1
				for k in 2:
					ink[k] += int(_stands_out(im, at + Vector2(40, 25) * k))
	print("FLOW note rivers: %d points in view, ink at %d; beside them, at %d; drawn by the %s" % [seen, ink[0], ink[1], "overlay" if not app.viewport.overlay._layer_trivial("rivers") else "map's own tiles"])

## Whether the darkest-blue pixel within 3 px of `at` differs from the ground 10 px to each side.
func _stands_out(im: Image, at: Vector2) -> bool:
	var ground := Color(0, 0, 0)
	for d in [Vector2(10, 0), Vector2(-10, 0), Vector2(0, 10), Vector2(0, -10)]:
		ground += im.get_pixelv(Vector2i(at + d)) * 0.25
	for y in range(-3, 4):
		for x in range(-3, 4):
			var c := im.get_pixelv(Vector2i(at) + Vector2i(x, y))
			if (c.b - c.r) - (ground.b - ground.r) > 0.08:
				return true
	return false
