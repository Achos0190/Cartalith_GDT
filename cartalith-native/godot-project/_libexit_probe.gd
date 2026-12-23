extends Node
## FX-17b: a picture imported just before a generation is still in the asset library after the app is closed DURING that
## generation. The library's 1.5 s write and its write at exit both refused while the engine was generating, so it was lost.
##
## Two processes on ONE scratch APPDATA (a fresh one, never the owner's), because the claim is about a restart:
##   godot --headless --path <project copy> res://_libexit_probe.tscn -- --phase write
##   godot --headless --path <project copy> res://_libexit_probe.tscn -- --phase read
## `write` imports picture A and lets the timer store it (the control), imports picture B, starts a generation in the same
## frame and closes the app by the window's close request while it runs. `read` starts again and looks for both.
## Headless is enough: nothing here is read off pixels. Prints `LEX ok|FAIL <what>`; exit 0 held, 1 a check failed, 3 watchdog.

var app: Node
var _bad := 0
var _t := 0


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_bad += int(not cond)
	print("LEX %s %s%s" % ["ok  " if cond else "FAIL", what, "  -- " + detail if detail != "" else ""])


## A 32 x 32 picture of one colour, as PNG bytes.
func _png(c: Color) -> PackedByteArray:
	var img := Image.create(32, 32, false, Image.FORMAT_RGBA8)
	img.fill(c)
	return img.save_png_to_buffer()


## The names of the two test slots that hold a picture.
func _held() -> Array:
	return app.bridge.as_family_slots("custom").filter(func(s): return int(s["item_count"]) > 0).map(func(s): return String(s["name"]))


func _import(slot: String, c: Color) -> void:
	var r: Dictionary = app.bridge.as_add_custom_slot(slot, "")
	var i: Dictionary = app.bridge.as_import_item(String(r.get("uid", "")), slot, _png(c))
	_ok("control: picture %s was imported" % slot, _held().has(slot), "%s %s" % [r, i])


func _ready() -> void:
	get_tree().create_timer(300.0).timeout.connect(func() -> void:
		print("LEX FAIL watchdog")
		get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.0).timeout
	if OS.get_cmdline_user_args().has("read"):
		_ok("control: the picture stored by the timer is back", _held().has("alpha"), str(_held()))
		_ok("the picture imported just before the generation is back", _held().has("beta"), str(_held()))
		print("LEX RESULT %s" % ("PASS" if _bad == 0 else "FAIL"))
		get_tree().quit(int(_bad > 0))
		return
	_import("alpha", Color.RED)
	await get_tree().create_timer(3.0).timeout   ## twice `LIBRARY_STORE_PERIOD`
	_import("beta", Color.BLUE)
	app.bridge.generate({"seed": 1200, "width_km": 800.0, "grid_w": 512, "grid_h": 384, "villages": true})
	await get_tree().create_timer(0.3).timeout
	_ok("control: the generation still runs at the close", app.bridge.generating)
	_t = Time.get_ticks_msec()
	app.bridge.tree_exited.connect(func() -> void: print("LEX info the close waited %d ms for the generation" % (Time.get_ticks_msec() - _t)))
	app.tree_exited.connect(func() -> void: print("LEX info the shell was gone after %d ms" % (Time.get_ticks_msec() - _t)))
	print("LEX RESULT %s" % ("PASS" if _bad == 0 else "FAIL"))
	get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST)
