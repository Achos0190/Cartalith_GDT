extends Node
## Godot 4.8's second touch press (2026-12-15): while a finger rests, 4.8 on Android sends another `InputEventScreenTouch`
## with `pressed` and `long_press` set. `DccWidgets.drop_long_press_touch` must keep it from every control, or a held tool
## fan closes under the finger. Boots the real shell as a phone and sends real events through `Input.parse_input_event`.
##
## Run (4.8 only; a 4.7 engine has no `long_press` and the probe exits 2; windowed or --headless):
##   godot --path . --resolution 393x852 _longpress48_probe.tscn -- --force-touch [--mutate]
## `--mutate` disconnects the filter after boot, so the probe must turn red.
## Result: `RESULT: PASS|FAIL`. Exit 0 pass, 1 fail, 2 cannot run. An assertion, no pixels.

var _fails := 0
## The (pressed, index) of every touch that reached `_input`, i.e. after the root window's filter.
var _seen: Array = []

func _ok(cond: bool, what: String) -> void:
	_fails += 0 if cond else 1
	print("%s%s" % ["ok:   " if cond else "FAIL: ", what])

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _input(ev: InputEvent) -> void:
	if ev is InputEventScreenTouch:
		_seen.append([(ev as InputEventScreenTouch).pressed, (ev as InputEventScreenTouch).index])

## One touch event the way the platform delivers it; `long` marks 4.8's extra press.
func _touch(at: Vector2, down: bool, long := false) -> void:
	var t := InputEventScreenTouch.new()
	t.position = at
	t.pressed = down
	if long:
		t.set("long_press", true)
	Input.parse_input_event(t)
	Input.flush_buffered_events()

func _ready() -> void:
	if not ("long_press" in InputEventScreenTouch.new()):
		print("CANNOT RUN: this engine has no InputEventScreenTouch.long_press")
		get_tree().quit(2)
		return
	var root := get_tree().root
	## Phone form whatever the command line asked for: a headless run ignores `--resolution`.
	root.size = Vector2i(393, 852)
	await _frames(2)
	var before := root.window_input.get_connections().size()
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _frames(20)
	if OS.get_cmdline_user_args().has("--mutate"):
		root.window_input.disconnect(root.window_input.get_connections()[before]["callable"])
	for w in root.find_children("*", "Window", true, false):
		(w as Window).hide()
	app.arm_tool("label")
	await _frames(20)
	var fan = app.get("_tool_fan")
	_ok(fan != null, "(setup) the shell booted as a phone with its tool fan (root %s)" % root.size)
	if fan == null:
		get_tree().quit(1)
		return
	var at: Vector2 = fan.pill_global_rect().get_center()
	_touch(at, true)
	await get_tree().create_timer(0.35).timeout
	_ok(_seen == [[true, 0]], "(control) the real press was routed once: %s" % str(_seen))
	_ok(bool(fan.is_open()), "the tool fan is open after a 0.35 s hold")
	_touch(at, true, true)
	_ok(_seen.size() == 2, "(control) the long-press event was routed too: %s" % str(_seen))
	_ok(bool(fan.is_open()), "the fan is still open when 4.8's long-press event arrives")
	_touch(at, false)
	await _frames(4)
	print("RESULT: %s" % ("PASS" if _fails == 0 else "FAIL"))
	get_tree().quit(0 if _fails == 0 else 1)
