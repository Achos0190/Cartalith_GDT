extends Node
## The look in the real window: the map area at small zoom steps, tiles settled, then the time a zoom or a pan takes until every tile stands.
var app; var b; var _vp: SubViewport; var out := ""
func arg(n: String, d := "") -> String:
	var a := OS.get_cmdline_user_args(); var i := a.find(n); return a[i + 1] if i >= 0 and i + 1 < a.size() else d
func fr(n := 4) -> void:
	for i in n: await get_tree().process_frame
func idle() -> void:
	await fr(6)
	while b.generating: await fr(2)
	await fr(30)
func settle(maxs := 25.0) -> float:   ## until the picture has not changed for 12 frames
	var t0 := Time.get_ticks_usec(); var last := PackedByteArray(); var same := 0; var end := t0
	while (Time.get_ticks_usec() - t0) / 1e6 < maxs and same < 12:
		await RenderingServer.frame_post_draw
		var im := _vp.get_texture().get_image().get_region(Rect2i(app.viewport.get_global_rect())); im.resize(im.get_width() / 4, im.get_height() / 4, Image.INTERPOLATE_NEAREST)
		var d := im.get_data()
		if d == last: same += 1
		else: same = 0; end = Time.get_ticks_usec()
		last = d
		await get_tree().process_frame
	return (end - t0) / 1000.0
func grab(n: String) -> void:
	await RenderingServer.frame_post_draw
	_vp.get_texture().get_image().get_region(Rect2i(app.viewport.get_global_rect())).save_png("%s/%s.png" % [out, n])
func _ready() -> void:
	get_tree().create_timer(800.0).timeout.connect(func(): print("LKW WATCHDOG"); get_tree().quit(3))
	out = arg("--out"); DirAccess.make_dir_recursive_absolute(out); var s := arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new(); _vp.size = Vector2i(int(s[0]), int(s[1])); _vp.gui_embed_subwindows = true; _vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; add_child(_vp)
	app = load("res://shell/app.tscn").instantiate(); _vp.add_child(app); await get_tree().create_timer(2.0).timeout; b = app.bridge
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null: app.get(n).hide()
	for w in [["P", 810621, 40075.0, true, 0.871, 0.6875], ["R", 1200, 3200.0, false, 0.62, 0.30]]:
		if arg("--worlds", "P,R").find(w[0]) < 0: continue
		b.param_set("use_gpu", false); b.generate({"seed": w[1], "width_km": w[2], "grid_w": 2048, "grid_h": b.world_gen.reference_grid_height(2048, w[3]), "world": w[3]}); await idle()
		app.select_domain_mode("cartography", "") if false else null
		for l in ["settlements", "roads", "sea_routes", "labels", "landmarks", "territory", "provinces", "coast", "conflicts", "pois", "icons"]: app.viewport.set_layer_visible(l, false)
		b.world_gen.set_look("Natural Vibrant"); app.viewport.refresh(); await fr(20); await settle()
		var g: Vector2i = b.grid_size(); print("LKW world ", w[0], " grid ", g, " map area ", app.viewport.size, " look ", b.world_gen.get_look() if b.world_gen.has_method("get_look") else "?")
		app.viewport.reset_view(); await settle(); await grab(w[0] + "_z001.00")
		var at := Vector2(w[4] * g.x, w[5] * g.y); var z := 1.0; var times := []
		for i in int(arg("--steps", "26")):
			app.viewport.zoom_step(1.189207); app.viewport.move_view_to(at.x, at.y); var ms: float = await settle(); var zz: float = app.viewport.overlay._camera_zoom
			times.append([snappedf(zz, 0.01), snappedf(ms, 1.0)]); await grab("%s_z%06.2f" % [w[0], zz])
		print("LKW zoom ", w[0], " ", times)
		var pans := []
		for i in 6:
			app.viewport.move_view_to(at.x + (i + 1) * g.x / zt() * 0.5, at.y); pans.append(snappedf(await settle(), 1.0))
		print("LKW pan ", w[0], " ", pans)
	print("LKW DONE"); get_tree().quit(0)
func zt() -> float: return app.viewport.overlay._camera_zoom
