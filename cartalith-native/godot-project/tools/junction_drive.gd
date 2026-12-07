extends RefCounted
## The owner's 532187 #4 row (2026-12-07, `WorldParams::urban_junction_nearest`): a confluence town binds to the drawn
## river it stands beside. Driven through the REAL shell on the desktop form:
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/junction_drive.gd --dll DLL --out DIR
## Inputs are environment variables: JN_OUT (frames, required), JN_PARAMS (an owner's `key: value` file), JN_SEED,
## JN_GW, JN_GH (default 532187, 384, 288), JN_TOWNS ("4"). The world is made by the engine call and handed to the shell
## as `EngineBridge._finish` hands it over (MISTAKES.md, an owner's world). Per town and switch state (off, then on, set
## live with `param_set`) it prints the engine's census row and saves the City Viewer's plan at its opening frame and at
## x4: <JN_OUT>/t<i>_<off|on>_city_x<1|4>.png. Checks: the world has the town; with the switch on the town houses more
## than with it off (the row's case); and the viewer's x1 frame differs between the two states (the switch reaches the
## drawn town, read live).

var _fails := 0
var app: Node
var bridge


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var out := _env("JN_OUT", "")
	if out == "":
		ctx.error("JN_OUT is required")
		return
	DirAccess.make_dir_recursive_absolute(out)
	await ctx.wait(1.0)
	var cont: Array = DriveCtx.dump_ui(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont[0]["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(0.6)
	var set := {}
	var pfile := _env("JN_PARAMS", "")
	if pfile != "":
		var f := FileAccess.open(pfile, FileAccess.READ)
		var known: Dictionary = bridge.world_gen.get_params()
		while f != null and not f.eof_reached():
			var line := f.get_line()
			var key := line.get_slice(": ", 0)
			if not known.has(key) or line.find(": ") < 0:
				continue
			var v := line.get_slice(": ", 1).strip_edges()
			match typeof(known[key]):
				TYPE_BOOL: set[key] = v == "true"
				TYPE_INT: set[key] = int(v)
				TYPE_FLOAT: set[key] = float(v)
				_: set[key] = v
	ctx.log("params from %s: %d keys" % [pfile, set.size()])
	bridge.world_gen.set_params(set)
	bridge.world_gen.set_villages_enabled(true)
	bridge.world_gen.generate_sized(int(_env("JN_SEED", "532187")), 800.0, int(_env("JN_GW", "384")), int(_env("JN_GH", "288")))
	bridge.last_width_km = bridge.world_gen.get_map_width_km()
	bridge.last_height_km = bridge.world_gen.get_map_height_km()
	bridge.has_world = true
	bridge.params_dirty = false
	bridge.generation_finished.emit(true)
	bridge.params_applied.emit()
	await ctx.wait(2.0)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	var places: Array = bridge.settlements()
	var towns: Array = []
	for t in _env("JN_TOWNS", "4").split(",", false):
		towns.append(int(t))
	_check(ctx, "the towns exist", towns.all(func(k): return k >= 0 and k < places.size()), "%s of %d" % [str(towns), places.size()])
	var housed := {}
	var frames := {}
	for on in [false, true]:
		var state := "on" if on else "off"
		bridge.param_set("urban_junction_nearest", on)
		await ctx.wait(1.0)
		for row in bridge.world_gen.town_bank_census(PackedInt32Array(towns), 1600.0, 900.0):
			ctx.log("%s #%d: housed %s of %s, buildings %s, river_w %s, market_river_m %s" % [state, int(row["i"]), str(row.get("pop")), str(row.get("pop_target")), str(row.get("of_b")), str(row.get("river_w")), str(row.get("market_river_m"))])
			housed["%d_%s" % [int(row["i"]), state]] = float(row.get("pop", 0.0))
		for k in towns:
			app.open_city_viewer(k)
			await ctx.wait(2.5)
			var cv = app.city_viewer_window
			for z in [1.0, 4.0]:
				cv._zoom = z
				cv._pan = Vector2.ZERO
				cv._canvas.queue_redraw()
				await ctx.wait(0.8)
				var r: Rect2 = DriveCtx.rect_of(cv._canvas)
				var img: Image = app.get_viewport().get_texture().get_image()
				var kk: float = float(img.get_width()) / app.get_viewport().get_visible_rect().size.x
				var crop := img.get_region(Rect2i(Vector2i(r.position * kk), Vector2i(r.size * kk)).intersection(Rect2i(Vector2i.ZERO, img.get_size())))
				crop.save_png(out.path_join("t%d_%s_city_x%d.png" % [k, state, int(z)]))
				if z == 1.0:
					frames["%d_%s" % [k, state]] = crop
			cv._zoom = 1.0
			cv.hide()
			await ctx.wait(0.4)
	for k in towns:
		var a: Image = frames.get("%d_off" % k)
		var b: Image = frames.get("%d_on" % k)
		var diff := 0
		if a != null and b != null and a.get_size() == b.get_size():
			for y in range(0, a.get_height(), 2):
				for x in range(0, a.get_width(), 2):
					if not a.get_pixel(x, y).is_equal_approx(b.get_pixel(x, y)):
						diff += 1
		_check(ctx, "#%d: the viewer's x1 frame changes with the switch (read live)" % k, diff > 500, "%d sampled pixels differ" % diff)
		_check(ctx, "#%d: houses more with the switch on" % k, float(housed.get("%d_on" % k, 0.0)) > float(housed.get("%d_off" % k, 0.0)), "%s -> %s" % [str(housed.get("%d_off" % k)), str(housed.get("%d_on" % k))])
	ctx.log("RESULT: %s" % ("PASS" if _fails == 0 else "FAIL (%d)" % _fails))
