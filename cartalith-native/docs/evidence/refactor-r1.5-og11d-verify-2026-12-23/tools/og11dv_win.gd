extends Node
## The waiting list in the app's own window (desktop): lake edits after a regenerate, a turn and an opening. `-- <out dir>`.
const Cards := preload("res://shell/regenerate_cards.gd")
var app: Node
var b: Node
var out: String

func fr(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func idle() -> void:
	await fr(8)
	while b.generating or (app.busy_overlay != null and app.busy_overlay.visible):
		await fr(2)
	await labels()

## Until the app's own label pass has run for the world as it stands: it waits for the town markers' table.
func labels() -> void:
	var t0 := Time.get_ticks_msec()
	while not b.market_table_ready() and Time.get_ticks_msec() - t0 < 300000:
		await fr(5)
	await get_tree().create_timer(1.0).timeout
	await fr(10)

func engine() -> Array:
	return Cards.shown_rows(b.regenerate_unfitted()).filter(func(r): return r["kind"] == "label").map(func(r): return String(r["name"]))

## What the open list says, and which engine rows it lacks; whether every text lies inside the dock; a frame.
func look(what: String, open := true) -> void:
	if open and not app.right_dock_ctrl.waiting_list_open():
		print("WIN ", what, ": the list had to be opened by hand")
		app.open_waiting_list()
	await fr(20)
	var texts := []
	var cut := []
	var dock: Rect2 = app.right_dock.get_global_rect()
	for l in app.right_dock_ctrl._waiting_col.find_children("*", "Label", true, false):
		texts.append(l.text)
		var r: Rect2 = l.get_global_rect()
		if r.position.x < dock.position.x - 0.5 or r.end.x > dock.end.x + 0.5 or l.get_visible_line_count() < l.get_line_count():
			cut.append(l.text)
	print("WIN ", what, ": engine ", engine(), " | not in the list ", engine().filter(func(n): return not texts.has(n)), " | cut off ", cut, " | list open ", app.right_dock_ctrl._waiting_frame.is_visible_in_tree(), " | says ", texts.slice(0, 9))
	print("WIN   lakes on the map ", lakes().size(), ", edited ", lakes().filter(func(r): return r["edited"]).size(), ", label pass ran ", b.world_gen.auto_label_list().size())
	print("WIN   status: ", app._status_labels["hint"].text)
	await RenderingServer.frame_post_draw
	var im := get_viewport().get_texture().get_image()
	im.get_region(Rect2i(dock)).save_png(out + "/win_" + what + ".png")

func hide_cards() -> void:
	for d in get_tree().root.find_children("*", "AcceptDialog", true, false):
		if d.visible:
			print("WIN card: ", d.title)
			d.hide()

func lakes() -> Array:
	return b.world_gen.labels_render_list().filter(func(r): return r.get("kind", "") == "lake")

func _ready() -> void:
	out = OS.get_cmdline_user_args()[0]
	get_tree().create_timer(900.0).timeout.connect(func(): print("WIN TIMEOUT"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(2.0).timeout
	b = app.bridge
	hide_cards()
	b.param_set("use_gpu", false)
	b.param_set("world", true)
	b.generate({"seed": 1, "width_km": 40075.0, "grid_w": 1024, "grid_h": 512, "archetype": "", "villages": true, "sea_level": b.param_get("sea_level")}, true)
	await idle()
	app.new_world_dialog.adopt_opened_world(1, b.grid_size(), b.last_width_km)
	var l := lakes()
	for i in l.size():
		b.auto_label_set(l[i]["key"], {"text": "My lake %d" % i})
	print("WIN ", l.size(), " lakes named, waiting ", engine())
	var ww = app._world_workspace()
	app.select_domain_mode("world", "a")
	var sea: float = b.param_get("sea_level")
	b.param_set("sea_level", sea + 0.1)
	ww._gen_btn.pressed.emit()
	await idle()
	hide_cards()
	print("WIN kept ", b.last_run_kept, " sea ", b.param_get("sea_level"))
	await look("regenerate")
	app._do_center_landmasses()
	await labels()
	hide_cards()
	await look("turn")
	var p := out + "/win.ctl"
	print("WIN saved ", b.save_project(p, app._project_documents()))
	print("WIN opened ", await app.open_project_busy(p))
	await idle()
	hide_cards()
	await look("opened")
	# The list open, all edits taken off: does it follow?
	b.auto_label_reset_all()
	await look("reset_all", false)
	get_tree().quit(0)
