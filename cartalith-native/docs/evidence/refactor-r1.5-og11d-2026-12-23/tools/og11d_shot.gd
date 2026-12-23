extends Node
## The picture: a planet of the app in its own window, the labels made by the app's own run, the map's right and left ends at the
## lake on the date line set side by side. `-- --out <png> --seed <n>`. Prints the lake labels near the line. A crash or a wait of
## 15 minutes ends it with exit 3.

func arg(n: String) -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(n) + 1]

func fr(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func(): get_tree().quit(3))
	var app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(2.0).timeout
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null:
			app.get(n).hide()
	var b = app.bridge
	b.param_set("use_gpu", false)
	b.param_set("world", true)
	# The first planet from the given seed on whose drawn water meets over the date line in eight rows or more.
	var rows := []
	var g := Vector2i.ZERO
	for seed in range(int(arg("--seed")), int(arg("--seed")) + 15):
		b.generate({"seed": seed, "width_km": 40075.0, "grid_w": 1024, "grid_h": 512})
		await fr(6)
		while b.generating:
			await fr(2)
		await fr(60)
		g = b.grid_size()
		var gg := g
		rows = range(g.y).filter(func(y): return b.sample_cell(0, y).get("water", "") == "lake" and b.sample_cell(gg.x - 1, y).get("water", "") == "lake")
		print("OG11D seed ", seed, " grid ", g, " rows ", rows.size())
		if rows.size() >= 8:
			break
	if rows.is_empty():
		get_tree().quit(1)
		return
	for l in ["settlements", "roads", "sea_routes", "landmarks", "territory", "provinces", "coast"]:
		app.viewport.set_layer_visible(l, false)
	b.labels_generate({"cull": {"on": true, "px_per_cell": app.viewport.label_px_per_cell()}})
	app.viewport.refresh_annotations()
	var y: float = rows[rows.size() / 2]
	for r in b.labels_render_list():
		if r["class"] == "water" and (r["x"] < 160 or r["x"] > g.x - 160):
			print("OG11D label ", r["text"], " at ", r["x"], ", ", r["y"])
	print("OG11D rows ", rows.size(), " middle ", y)
	app.viewport.reset_view()
	for i in 8:
		app.viewport.zoom_step(1.35)
	var halves := []
	for x in [float(g.x), 0.0]:
		app.viewport.move_view_to(x, y)
		await fr(10)
		await get_tree().create_timer(12.0).timeout
		await RenderingServer.frame_post_draw
		var r := Rect2i(app.viewport.get_global_rect())
		var edge := Vector2i((app.viewport.overlay.get_global_transform_with_canvas() * app.viewport.overlay._point_to_screen(Vector2(x, y), app.viewport.overlay.displayed_rect())).round())
		var im := get_viewport().get_texture().get_image()
		var w := mini(480, r.end.x - edge.x if x == 0.0 else edge.x - r.position.x)
		halves.append(im.get_region(Rect2i(edge.x if x == 0.0 else edge.x - w, r.position.y + 60, w, r.size.y - 120)))
		print("OG11D edge ", edge, " view ", r, " zoom ", app.viewport.overlay._camera_zoom)
	var out := Image.create(halves[0].get_width() + 4 + halves[1].get_width(), halves[0].get_height(), false, halves[0].get_format())
	out.fill(Color.WHITE)
	out.blit_rect(halves[0], Rect2i(Vector2i.ZERO, halves[0].get_size()), Vector2i.ZERO)
	out.blit_rect(halves[1], Rect2i(Vector2i.ZERO, halves[1].get_size()), Vector2i(halves[0].get_width() + 4, 0))
	out.save_png(arg("--out"))
	print("OG11D saved ", out.get_size())
	get_tree().quit(0)
