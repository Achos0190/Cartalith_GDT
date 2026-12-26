extends Node
## small-a item 2 (2026-12-24), in the app's own window: lake edits that wait after a regenerate.
## godot --path <copy>/godot-project --resolution WxH small_a_waiting.tscn -- <out dir> [--force-touch]
## SA ok|FAIL <check> | detail ; `SA DONE bad N`. Asks, with every lake of a planet renamed and the sea then moved a little:
##  A after the regenerate and the label pass the waiting list is open without anyone pressing a button, and says so in the status line
##  B with the list open, "restore all generated labels" (the bridge call the Label panel makes) takes the lake rows out of the list
const Cards := preload("res://shell/regenerate_cards.gd")
var app: Node
var b: Node
var bad := 0

func chk(name: String, ok: bool, detail := "") -> void:
	if not ok: bad += 1
	print("SA ", "ok" if ok else "FAIL", " ", name, " | ", detail)

func fr(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func labels() -> void:
	var t0 := Time.get_ticks_msec()
	while not b.market_table_ready() and Time.get_ticks_msec() - t0 < 300000:
		await fr(5)
	await get_tree().create_timer(1.0).timeout
	await fr(10)

func idle() -> void:
	await fr(8)
	while b.generating or (app.busy_overlay != null and app.busy_overlay.visible):
		await fr(2)
	await labels()

func rows() -> Array:
	return Cards.shown_rows(b.regenerate_unfitted()).filter(func(r): return r["kind"] == "label").map(func(r): return String(r["name"]))

func lakes() -> Array:
	return b.world_gen.labels_render_list().filter(func(r): return r.get("kind", "") == "lake")

func listed() -> Array:
	var t := []
	for l in app.right_dock_ctrl._waiting_col.find_children("*", "Label", true, false):
		t.append(l.text)
	return t

func hide_cards() -> void:
	for d in get_tree().root.find_children("*", "AcceptDialog", true, false):
		if d.visible:
			d.hide()

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func(): print("SA FAIL watchdog"); get_tree().quit(3))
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
	chk("CONTROL: lakes named, none waiting yet", l.size() >= 3 and rows().is_empty(), "%d lakes, waiting %s" % [l.size(), str(rows())])
	var ww = app._world_workspace()
	app.select_domain_mode("world", "a")
	b.param_set("sea_level", float(b.param_get("sea_level")) + 0.1)
	ww._gen_btn.pressed.emit()
	await idle()
	hide_cards()
	chk("CONTROL: a kept run that left lake edits without a label", b.last_run_kept and rows().size() >= 2, "kept %s, waiting %s" % [str(b.last_run_kept), str(rows())])
	var summary: String = Cards.summary(Cards.shown_rows(b.regenerate_unfitted()))
	chk("A: the waiting list opened by itself", app.right_dock_ctrl.waiting_list_open(), "open %s" % str(app.right_dock_ctrl.waiting_list_open()))
	var said: String = app._status_labels["hint"].text
	chk("A: the status line says what waits", summary != "" and said == summary, "status '%s' / summary '%s'" % [said, summary])
	if not app.right_dock_ctrl.waiting_list_open():
		app.open_waiting_list()
	await fr(20)
	var shown := listed()
	chk("CONTROL B: the open list shows the rows", rows().all(func(n): return shown.has(n)) and not rows().is_empty(), "%d rows, %d texts" % [rows().size(), shown.size()])
	b.auto_label_reset_all()
	await fr(30)
	var left := listed().filter(func(t): return String(t).begins_with("My lake"))
	chk("B: the engine has no lake row left", rows().is_empty(), str(rows()))
	chk("B: the open list shows none of them", left.is_empty(), str(left))
	print("SA DONE bad ", bad)
	get_tree().quit(0 if bad == 0 else 1)
