extends Node
## FX-16e: what one tick of a dragged faction colour costs, split into its parts. Every arm is measured once a round, in turn,
## so a busy PC slows them all alike; the medians are compared as ratios, and an absolute time needs a quiet PC.
##
##   godot --path <project copy> res://_dragcost_probe.tscn -- --grid 2048x1536 [--rounds 30]
##
## Windowed (a layer's cost is its draw). `tick` is the hub's own signal after a new colour; `tick_all` is the same with the whole map
## redrawn, which is what a tick was until 2026-12-22. Fails when a tick rebuilds any map layer but the one that draws the
## colour (the pins), or if the frame then differs from a full redraw's: neither is a time. Prints `DRC` lines and `DRC RESULT`; exit 0 held, 1 failed, 3 watchdog.

var app: Node
var ov: Control
var _grid := Vector2i(2048, 1536)
var _rounds := 30
var _k := 0


func _ready() -> void:
	get_tree().create_timer(560.0).timeout.connect(func() -> void:
		print("DRC FAIL watchdog")
		get_tree().quit(3))
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		match a[i]:
			"--grid": _grid = Vector2i(int(a[i + 1].get_slice("x", 0)), int(a[i + 1].get_slice("x", 1)))
			"--rounds": _rounds = int(a[i + 1])
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.5).timeout
	app.open_project_dialog.hide()
	app.bridge.generate({"seed": 1200, "width_km": 800.0, "grid_w": _grid.x, "grid_h": _grid.y, "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(6.0).timeout   ## the markers' and the tiles' jobs land
	ov = app.viewport.overlay
	app.select_domain("civilization")
	app.open_faction_roster(1, "identity")
	await get_tree().create_timer(2.0).timeout
	## Frames as fast as they come, or every arm under 16.7 ms reads the same.
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	OS.low_processor_usage_mode = false
	Engine.max_fps = 0
	await _run()


## A colour no earlier tick used, set on faction 1 as the picker sets it.
func _colour() -> void:
	_k += 1
	app.bridge.civ_set_faction_color(1, Color8(40 + (_k * 37) % 200, 40 + (_k * 91) % 200, 40 + (_k * 53) % 200))


func _tick() -> void:
	_colour()
	app.faction_roster_window.faction_colour_dragged.emit()


## The window's pixels once it has settled.
func _frame() -> PackedByteArray:
	await get_tree().create_timer(1.0).timeout
	await RenderingServer.frame_post_draw
	return get_viewport().get_texture().get_image().get_data()


func _run() -> void:
	var b = app.bridge
	var arms := {
		"idle": func(): pass,
		"tick": _tick,
		"tick_all": func(): _tick(); ov.queue_redraw(),
		"engine: claim wash": func(): _colour(); app.viewport.territory_view.texture = b.territory_texture(),
		"engine: get_factions": func(): b.get_factions(),
		"engine: border lines": func(): b.border_lines(),
		"engine: province lines": func(): b.province_lines(),
		"right dock": func(): app.right_dock_ctrl.on_roster_changed(),
		"map: all layers": func(): ov.queue_redraw(),
	}
	for l in ov.CACHED_LAYERS:
		arms["map layer: " + l] = func(): ov._build_now(l, ov._desired_key(l))
	var ms := {}
	for name in arms:
		ms[name] = []
	for _r in _rounds:
		for name in arms:
			await get_tree().process_frame
			await get_tree().process_frame
			var t := Time.get_ticks_usec()
			(arms[name] as Callable).call()
			await get_tree().process_frame
			ms[name].append((Time.get_ticks_usec() - t) / 1000.0)
	for name in ms:
		var v: Array = ms[name]
		v.sort()
		print("DRC %-24s median %7.1f ms   %6.1f .. %6.1f" % [name, v[v.size() / 2], v[0], v[-1]])
	print("DRC tick / tick_all = %.2f" % (ms["tick"][_rounds / 2] / ms["tick_all"][_rounds / 2]))
	## Which layers a tick rebuilds: a set built again carries a new key object.
	var before := {}
	for l in ov.CACHED_LAYERS:
		before[l] = ov._layers[l]["keys"][ov._layers[l]["front"]]
	_tick()
	await get_tree().process_frame
	await get_tree().process_frame
	var rebuilt := []
	for l in ov.CACHED_LAYERS:
		if not is_same(before[l], ov._layers[l]["keys"][ov._layers[l]["front"]]):
			rebuilt.append(l)
	var ok: bool = rebuilt == ["settlements"]
	print("DRC %s a colour tick rebuilds the pins and no other layer  -- %s" % ["ok  " if ok else "FAIL", rebuilt])
	## And that is enough: with the wash hidden, so that only pins carry the colour, the frame after a tick is the frame
	## after the whole map is drawn again, and not the one from before it.
	app.faction_roster_window.hide()
	app.viewport.set_layer_visible("territory", false)
	var was := await _frame()
	_tick()
	var after := await _frame()
	ov.queue_redraw()
	var full := await _frame()
	print("DRC %s the frame after a tick is the fully redrawn one, and not the old one" % ["ok  " if after == full and after != was else "FAIL"])
	ok = ok and after == full and after != was
	print("DRC RESULT %s" % ("PASS" if ok else "FAIL"))
	get_tree().quit(0 if ok else 1)
