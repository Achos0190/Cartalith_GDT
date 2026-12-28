extends RefCounted
## The switch-on in the real app, windowed (`app.py` runs it, one world or one project a run).
## GOLIVE_MAKE=seed:km:planet:archetype  the New World screen, its fields set and its own Create clicked; the world is saved to GOLIVE_SAVE.
## GOLIVE_OPEN=<archive>                 the archive opened as File > Open does; GOLIVE_AT=x,y,k (parts of the map, zoom over the fit) is looked at instead of the whole map,
##                                       and then again close up in the 3D view (`_three`).
## Then a frame a style, from the Style presets as a press applies them. Every check prints `ok` or `FAIL`; the frames are judged by `app_read.py`.
const STYLES := ["Satellite relief", "Default", "Natural Vibrant", "Antique", "Ink", "Atlas", "Night", "Nautical", "Tanaka relief"]
const SWITCHES := ["volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"]
var _fails := 0

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var bridge = app.bridge
	var host = app.viewport
	var out := OS.get_environment("GOLIVE_OUT")
	for i in 80:
		var e: Array = DriveCtx.dump_ui(ctx, "Continue without a world")
		if not e.is_empty():
			var r: Array = e[0]["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			break
		await ctx.wait(0.25)
	await ctx.wait(0.5)
	var made := OS.get_environment("GOLIVE_MAKE")
	if made != "":
		var f := made.split(":")
		_check(ctx, "File > New world opens", await DriveCtx.menu_open(ctx, "File", "New world"))
		await ctx.wait(1.5)
		var dlg: Node = null
		for n in root.get_viewport().find_children("*", "", true, false):
			if n.get("_factions_spin") != null and n.has_method("_on_resolution_selected"):
				dlg = n
				break
		_check(ctx, "the New World screen is up", dlg != null)
		if dlg == null:
			return
		dlg.seed_input.value = int(f[0])
		dlg.extent_input.select(int(f[2]))
		dlg._on_extent_selected(int(f[2]))
		if f[2] != "1":
			dlg.width_input.value = float(f[1])
		var a := (dlg._archetype_names as PackedStringArray).find(f[3]) + 1
		_check(ctx, "the archetype is on the list", a > 0 or f[3] == "classic", ", ".join(dlg._archetype_names))
		dlg.archetype_input.select(a)
		dlg._on_archetype_selected(a)
		dlg.resolution_input.select(1)
		dlg._on_resolution_selected(1)
		await ctx.wait(1.5)
		await DriveCtx.click(ctx, DriveCtx.rect_of((dlg as AcceptDialog).get_ok_button()).get_center())
	else:
		_check(ctx, "the project opens", bridge.load_save(OS.get_environment("GOLIVE_OPEN")))
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.5)
	await ctx.wait(4.0)
	_check(ctx, "a world is open", bool(bridge.has_world), "seed %d, %d x %d cells, %.0f km, planet %s, %d settlements" % [bridge.world_gen.get_seed(), bridge.world_gen.get_width(), bridge.world_gen.get_height(), bridge.world_gen.get_map_width_km(), str(bridge.param_get("world")), bridge.settlements().size()])
	for k in SWITCHES:
		_check(ctx, k + " is on", bridge.param_get(k) == true, str(bridge.param_get(k)))
	var save := OS.get_environment("GOLIVE_SAVE")
	if save != "":
		_check(ctx, "the project is saved", bool(bridge.save_project(save)))
	var ws: Node = app._render_workspace()
	_check(ctx, "the Style presets are there", ws != null)
	if ws == null:
		return
	host.reset_view()
	await ctx.wait(1.0)
	var at := OS.get_environment("GOLIVE_AT").split(",", false)
	var where: Rect2 = host.get_global_rect()
	ctx.log("RECT %s %s" % [str(where.position * app.get_window().content_scale_factor), str(where.size * app.get_window().content_scale_factor)])
	for s in STYLES:
		var i: int = ws.preset_index(s)
		_check(ctx, "preset " + s, i >= 0)
		if i < 0:
			continue
		ws._apply_preset(i)
		await ctx.wait(1.0)
		if at.size() == 3:  # after the style: applying one fits the whole map again (`viewport_host.gd::refresh`)
			var g := Vector2(float(at[0]) * bridge.world_gen.get_width(), float(at[1]) * bridge.world_gen.get_height())
			host._zoom_at(host.size * 0.5, float(at[2]))
			host.move_view_to(g.x - 0.5, g.y - 0.5)
			await ctx.wait(4.0)
			var c: Dictionary = host.grid_at_view_centre()
			_check(ctx, "%s: the place is under the view's centre" % s, bool(c["valid"]) and Vector2(c["gx"], c["gy"]).distance_to(g) < 1.0, "zoom %.1f, asked %s, got %s" % [host.zoom(), g, c])
		await ctx.wait(4.0)
		(app.get_viewport().get_texture().get_image() as Image).save_png(out.path_join(s.replace(" ", "_") + ".png"))
	if at.size() == 3:
		await _three(ctx, app, host, ws, Vector2(float(at[0]) * bridge.world_gen.get_width(), float(at[1]) * bridge.world_gen.get_height()), out)
	ctx.log("GOLIVE %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))

## Close up in 3D over the cell `cell`, in the two looks with the softer relief: 45 degrees down, `SPAN` metres of ground over the view's height, which asks for tile levels of 7 and more, where the added bumps
## and the volcanoes' furrows are off (Ruling LC item 66). Written for the lava: it must be drawn on the drape there too.
const SPAN := 6000.0
func _three(ctx, app: Node, host, ws: Node, cell: Vector2, out: String) -> void:
	host.set_3d(true)
	var v = host.view3d()
	v.render_always = true
	var t0 := Time.get_ticks_msec()
	while (v.busy() or v.quadtree() == null or v.quadtree().drawn_count == 0) and Time.get_ticks_msec() - t0 < 120000:
		await ctx.wait(0.25)
	await ctx.wait(3.0)
	_check(ctx, "the 3D view is open and draws the quadtree", host.is_3d() and v.uses_quadtree() and v.quadtree().drawn_count > 0, "tier %d" % v.tier())
	for s in ["Natural Vibrant", "Satellite relief"]:
		ws._apply_preset(ws.preset_index(s))
		await ctx.wait(3.0)
		var c = v.camera_state()
		c.set_ortho(false)
		c.pivot_x = (cell.x + 0.5) * c.cell_m
		c.pivot_z = (cell.y + 0.5) * c.cell_m
		c.dist = clampf(SPAN * 0.5 / tan(deg_to_rad(c.FOV_DEG) * 0.5), c.min_dist(), c.max_dist())
		c.pitch = deg_to_rad(45.0)
		c.yaw = 0.0
		c.tilt_left = 0.0
		var still := 0
		t0 = Time.get_ticks_msec()
		while still < 20 and Time.get_ticks_msec() - t0 < 90000:
			await ctx.wait(0.1)
			var q = v.quadtree()
			still = still + 1 if q != null and q.drawn_count > 0 and q._asked.is_empty() else 0
		_check(ctx, "3D, %s: the view settles, close enough for the fine levels" % s, still >= 20 and v.quadtree().level_max >= 7, "tile levels %d to %d, %.0f m off" % [v.quadtree().level_min, v.quadtree().level_max, c.dist])
		(app.get_viewport().get_texture().get_image() as Image).save_png(out.path_join("3D_" + s.replace(" ", "_") + ".png"))
