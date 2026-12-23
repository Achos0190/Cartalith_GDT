extends "res://_lkw_probe.gd"
## Peak altitude changed while zoomed in, no Generate: what does the map show, at once and after panning? And the forms, styles and saved looks through the shell.
func mean_sea(im: Image) -> Array:   ## mean colour of blue pixels in a 8 x 6 raster of blocks: a patchwork shows as two groups
	var o := []
	for by in 6:
		for bx in 8:
			var r := 0.0; var gg := 0.0; var bb := 0.0; var n := 0
			for y in range(by * im.get_height() / 6, (by + 1) * im.get_height() / 6, 5):
				for x in range(bx * im.get_width() / 8, (bx + 1) * im.get_width() / 8, 5):
					var p := im.get_pixel(x, y)
					if p.b > p.r * 1.5: r += p.r8; gg += p.g8; bb += p.b8; n += 1
			o.append(int(bb / n) if n > 40 else -1)
	return o
func shot(n: String) -> Image:
	await RenderingServer.frame_post_draw
	var i := _vp.get_texture().get_image().get_region(Rect2i(app.viewport.get_global_rect())); i.save_png("%s/%s.png" % [out, n]); return i
func _ready() -> void:
	get_tree().create_timer(500.0).timeout.connect(func(): print("LKP WATCHDOG"); get_tree().quit(3))
	out = arg("--out"); DirAccess.make_dir_recursive_absolute(out); var s := arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new(); _vp.size = Vector2i(int(s[0]), int(s[1])); _vp.gui_embed_subwindows = true; _vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; add_child(_vp)
	app = load("res://shell/app.tscn").instantiate(); _vp.add_child(app); await get_tree().create_timer(2.0).timeout; b = app.bridge
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null: app.get(n).hide()
	b.param_set("use_gpu", false); b.generate({"seed": 810621, "width_km": 800.0, "grid_w": 1024, "grid_h": 656}); await idle()
	for l in ["settlements", "roads", "sea_routes", "labels", "landmarks", "territory", "provinces", "coast", "conflicts", "pois", "icons"]: app.viewport.set_layer_visible(l, false)
	b.world_gen.set_look("Natural Vibrant"); app.viewport.refresh(); await fr(20); await settle()
	print("LKP form ", _vp.size, " peak ", b.param_get("peak_m"), " auto ", b.param_get("peak_auto"))
	for l in arg("--legs", "peak,styles").split(","): await call(l)
	print("LKP DONE"); get_tree().quit(0)
func peak() -> void:
	var g: Vector2i = b.grid_size(); app.viewport.reset_view(); await settle()
	app.viewport.zoom_step(5.0); app.viewport.move_view_to(g.x * 0.14, g.y * 0.2); await settle()
	var i0 := await shot("peak_0before"); print("LKP before      ", mean_sea(i0))
	print("LKP param_set ", b.param_set("peak_m", 2500.0)); await fr(30); await settle()
	print("LKP after, still", mean_sea(await shot("peak_1after")))
	app.viewport.move_view_to(g.x * 0.14 + g.x / 5.0 * 0.25, g.y * 0.2); await settle(); print("LKP panned       ", mean_sea(await shot("peak_2panned")))
	app.viewport.reset_view(); await settle(); print("LKP whole map    ", mean_sea(await shot("peak_3whole")))
	app.viewport.zoom_step(5.0); app.viewport.move_view_to(g.x * 0.14, g.y * 0.2); await settle(); print("LKP zoomed again ", mean_sea(await shot("peak_4again")))
	var d: Dictionary = b.sample_cell(int(g.x * 0.14), int(g.y * 0.2)) if b.has_method("sample_cell") else {}; print("LKP the Sample panel says ", d.get("elevation_m"))
func styles() -> void:
	app.viewport.reset_view(); await settle()
	var rw = null
	for x in app.find_children("*", "", true, false):
		if x.has_method("_apply_preset") and x.has_method("_preset_tile"): rw = x; break
	if rw == null:
		app.select_domain_category("cartography", "Style"); await fr(20)
		for x in app.find_children("*", "", true, false):
			if x.has_method("_apply_preset"): rw = x; break
	var P: Array = rw.STYLE_PRESETS; print("LKP presets ", P.map(func(e): return e[0]))
	for i in P.size():
		rw._apply_preset(i); await fr(12); await settle(); await shot("style_%02d_%s" % [i, String(P[i][0]).replace(" ", "").replace("/", "")])
func info() -> void:   ## the data layers and 3D: do they stand, and does the map come back as it was
	app.viewport.reset_view(); await settle(); var a := (await shot("info_0map")).get_data()
	for v in ["elevation", "slope", "flow"]:
		app.viewport.set_debug_layer(v) if app.viewport.has_method("set_debug_layer") else null; await settle(); await shot("info_" + v)
	app.viewport.set_debug_layer("off") if app.viewport.has_method("set_debug_layer") else null; await settle(); print("LKP the map after the data layers is the same: ", a == (await shot("info_9map")).get_data())
