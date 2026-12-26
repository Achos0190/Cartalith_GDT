extends Node
## Province-line probe (R1.5 province lines, 2026-12-24): runs a list of the app's own steps in the real shell and
## prints what the engine holds after each. Every world is saved, so `measure.py` reads the rasters.
## Args after `--`: --steps "a;b;c" --out DIR. Steps:
##   new|SEED|KM|WORLD(0/1)|GW     File > New world: the form's own controls and Create
##   ctrlr                         the Ctrl+R key event (File > Generate world); answers its question if it asks
##   open|PATH   card|yes / card|no / card|state   the offer of an opened older project
##   save|NAME   set|KEY|VALUE   recompute   resetparams   quit_answers
##   shot|NAME                     the window (windowed runs only)
var app: Node
var bridge
var out := ""
var untick := []

func p(s: String) -> void:
	print("PL  ", s)

func w(t: float) -> void:
	await get_tree().create_timer(t).timeout

func _confirm_all() -> void:
	for d in get_tree().root.find_children("*", "AcceptDialog", true, false):
		if d.visible and d != app.get("new_world_dialog") and d != app.get("open_project_dialog"):
			p("     question: '%s' -> %s" % [d.title, d.get_ok_button().text])
			for cb in d.find_children("Rule_*", "CheckBox", true, false):
				if untick.has(String(cb.name).trim_prefix("Rule_")):
					cb.button_pressed = false
				p("     box %s ticked %s" % [cb.name, cb.button_pressed])
			if d.has_meta(DccWidgets.MODAL_DEFAULT_META):
				(d.get_meta(DccWidgets.MODAL_DEFAULT_META) as Callable).call()
			else:
				d.get_ok_button().pressed.emit()

func _run_end(started_by: String) -> bool:
	var t0 := Time.get_ticks_msec()
	while not bridge.generating and Time.get_ticks_msec() - t0 < 6000:
		await w(0.2)
		if not bridge.generating:
			_confirm_all()
	if not bridge.generating:
		p("FAIL %s started no run" % started_by)
		return false
	while bridge.generating:
		await w(0.3)
	await w(3.0)
	return true

func state(tag: String) -> void:
	var req = app.new_world_dialog.request()
	var kinds := {}
	for s in bridge.settlements():
		kinds[s["kind"]] = int(kinds.get(s["kind"], 0)) + 1
	var tex = bridge.province_boundary_texture()
	p("STATE %s | seed %s km %s grid %sx%s world %s | border_friction %s | provinces %d | province lines %d | raster line %s | offer %s | towns %s" % [tag,
		bridge.world_gen.get_seed(), req["width_km"], req["grid_w"], req["grid_h"], bridge.param_get("world"),
		bridge.param_get("civ.border_friction"), bridge.world_gen.get_provinces().size(), bridge.province_lines().size(),
		tex != null, bridge.world_gen.town_rules_offer().size() if bridge.world_gen.has_method("town_rules_offer") else -1, kinds])

func _key_r() -> void:
	for down in [true, false]:
		var e := InputEventKey.new()
		e.keycode = KEY_R
		e.physical_keycode = KEY_R
		e.ctrl_pressed = true
		e.pressed = down
		Input.parse_input_event(e)
		await w(0.1)

func step(s: String) -> void:
	var a := s.split("|")
	match a[0]:
		"new":
			var d = app.new_world_dialog
			app.menus._on_file(10) if app.get("menus") != null and app.menus.has_method("_on_file") else d.popup_centered()
			await w(0.8)
			d.seed_input.value = float(a[1])
			d.extent_input.select(int(a[3]))
			d._on_extent_selected(int(a[3]))
			d.width_input.value = float(a[2])
			var ri: int = [512, 1024, 2048, 4096, 8192].find(int(a[4]))
			d.resolution_input.select(ri)
			d._on_resolution_selected(ri)
			await w(0.3)
			p("form visible %s, archetype '%s'" % [d.visible, d._archetype])
			var done := [false]
			d.auto_populate_finished.connect(func(_r): done[0] = true, CONNECT_ONE_SHOT)
			d.get_ok_button().pressed.emit()
			await _run_end("Create")
			var t0 := Time.get_ticks_msec()
			while not done[0] and Time.get_ticks_msec() - t0 < 400000:
				await w(0.3)
			p("auto-populate finished: %s" % done[0])
			await w(1.0)
			d.hide()
		"ctrlr":
			await _key_r()
			await _run_end("Ctrl+R")
		"open":
			var ok = await app.open_project_busy(a[1])
			await w(2.0)
			p("open %s -> %s" % [a[1].get_file(), ok])
		"card":
			var c = app.get_node_or_null("BankSitesOffer")
			p("card shown: %s" % (c != null))
			if c != null and a[1] != "state":
				var b = c.find_child("BankSitesOffer" + ("Yes" if a[1] == "yes" else "No"), true, false)
				p("card button '%s'" % b.text)
				b.pressed.emit()
				if a[1] == "yes":
					await _run_end("the card")
		"untick":
			untick = Array(a[1].split(","))
		"undo":
			p("undo '%s'" % app.undo_groups.undo_label())
			app.undo_last()
			await w(1.0)
		"set":
			p("set %s -> %s" % [a[1], bridge.param_set(a[1], float(a[2]))])
		"recompute":
			p("recompute civilisation: %s" % str(bridge.civ_recompute()).left(120))
			await w(3.0)
		"populate":
			p("auto-populate: %s" % str(bridge.civ_populate()).left(120))
			await w(3.0)
		"resetparams":
			app.menus._reset_all_params() if app.get("menus") != null else bridge.reset_params()
		"save":
			p("save -> %s" % str(bridge.save_project(out.path_join(a[1] + ".zip"))).left(80))
			await w(0.5)
		"layers":
			for l in ["territory", "provinces"]:
				app.viewport.set_layer_visible(l, true)
			await w(1.0)
		"zoom":
			app.viewport._zoom_at(app.viewport.size * 0.5, float(a[1]))
			await w(0.3)
			app.viewport.move_view_to(float(a[2]), float(a[3]))
			await w(2.0)
		"shot":
			await RenderingServer.frame_post_draw
			get_viewport().get_texture().get_image().save_png(out.path_join(a[1] + ".png"))
	state(s)

func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var steps := a[a.find("--steps") + 1]
	out = a[a.find("--out") + 1]
	DirAccess.make_dir_recursive_absolute(out)
	get_tree().create_timer(1500.0).timeout.connect(func(): p("FAIL WATCHDOG"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await w(2.0)
	bridge = app.bridge
	for n in ["welcome_dialog", "open_project_dialog"]:
		if app.get(n) is Window:
			app.get(n).hide()
	for s in steps.split(";"):
		await step(s)
	p("DONE")
	get_tree().quit(0)
