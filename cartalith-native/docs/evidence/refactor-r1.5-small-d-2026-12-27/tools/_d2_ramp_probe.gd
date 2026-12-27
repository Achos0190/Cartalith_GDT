extends "res://_vsd_ramp_probe.gd"
## Batch D round 2 (2026-12-27): the elevation ramp under a finger and under a mouse. Extends the verifier's
## `_vsd_ramp_probe.gd` for its app boot helpers. Protects: a mostly vertical swipe that starts on the bar scrolls the
## sheet and changes no stop; a sideways drag moves a stop; a sideways start carried off the bar still deletes; a tap on
## the empty bar adds; a second tap on a handle opens the colour popup; the delete button still deletes; and a real mouse
## behaves as before (acts on the press, straight down off the bar deletes).
##   --path . --resolution 393x852|1280x800 _d2_ramp_probe.tscn -- --force-touch
var _fails := 0


func _ok(name_: String, cond: bool, got := "") -> void:
	if not cond: _fails += 1
	print("%s %s %s" % ["PASS" if cond else "FAIL", name_, got])


func _n() -> int:
	return _app.bridge.color_ramp().size()


func _offs() -> Array:
	return _app.bridge.color_ramp().map(func(s): return snappedf(float(s[0]), 0.001))


var _default: Array = []


## The bar on screen, mid-view in its sheet, over the default stops again.
func _fresh(opener: Callable) -> Control:
	_app.bridge.set_color_ramp(_default.duplicate(true))
	opener.call()
	await _wait(0.6)
	for ws in _app._workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			ws._render.on_ramp_edited_elsewhere()
	await _settle(8)
	var bar: Control = _visible_bar()
	for b in _bars():
		if bar != null:
			break
		if not _app.is_phone():
			continue
		else:
			await _reveal(b)
		if (b as Control).is_visible_in_tree():
			bar = b
			break
	if bar == null:
		bar = _visible_bar()
	if bar == null:
		for b in _bars():
			print("MEAS hidden bar at %s" % b.get_path())
		return null
	var sc := _scroller(bar)
	if sc != null:
		sc.ensure_control_visible(bar)
		await _settle(4)
		sc.scroll_vertical += int(bar.get_global_rect().get_center().y - sc.get_global_rect().get_center().y)
		await _settle(6)
	return bar


## Desktop and tablet: open the folded categories above the bar only (not the dock's collapse chevrons).
func _category(bar: Control) -> void:
	var n: Node = bar
	while n != null:
		if n is Control and not (n as Control).visible:
			var head: Node = n.get_parent().get_child(0)
			for btn in [head] + head.find_children("*", "Button", true, false):
				if btn is Button and (btn as Button).text.contains("\u25b8"):
					print("MEAS opening category '%s'" % btn.text)
					btn.pressed.emit()
					await _settle(6)
					break
		n = n.get_parent()


func _handle(bar: Control, i: int) -> Vector2:
	return Vector2(float(_app.bridge.color_ramp()[i][0]) * bar.size.x, 24.0)


func _gap(bar: Control) -> Vector2:
	var s: Array = _app.bridge.color_ramp()
	var best := 0.0
	var x := 0.0
	for i in s.size() - 1:
		var g := float(s[i + 1][0]) - float(s[i][0])
		if g > best:
			best = g
			x = float(s[i][0]) + g * 0.5
	return Vector2(x * bar.size.x, 8.0)


## Touch path through `points` (local to the bar at the start).
func _path(bar: Control, points: Array) -> void:
	var px: Array = points.map(func(p): return _root_px(bar, p))
	var t := InputEventScreenTouch.new()
	t.position = px[0]
	t.pressed = true
	Input.parse_input_event(t)
	await _settle(2)
	var prev: Vector2 = px[0]
	for k in range(1, px.size()):
		for j in range(1, 9):
			var p: Vector2 = (px[k - 1] as Vector2).lerp(px[k], float(j) / 8.0)
			var d := InputEventScreenDrag.new()
			d.position = p
			d.relative = p - prev
			Input.parse_input_event(d)
			prev = p
			await _settle(1)
	var u := InputEventScreenTouch.new()
	u.position = prev
	Input.parse_input_event(u)
	await _settle(10)
	await _wait(0.3)


func _scroll_of() -> int:
	var b := _visible_bar()
	var sc := _scroller(b) if b != null else null
	return sc.scroll_vertical if sc != null else -1


func _touch_legs(where: String, opener: Callable) -> void:
	var bar := await _fresh(opener)
	if bar == null:
		_ok("%s: a ramp bar is on screen" % where, false)
		return
	print("MEAS %s bar %s scroller %s" % [where, bar.get_global_rect(), _scroller(bar) != null])
	var n0 := _n()
	for kind in [["handle up", -160.0, false], ["handle down", 160.0, false], ["empty bar up", -160.0, true]]:
		bar = await _fresh(opener)
		var o0 := _offs()
		var sv := _scroll_of()
		var from: Vector2 = _gap(bar) if kind[2] else _handle(bar, 1)
		await _path(bar, [from, from + Vector2(3, kind[1])])
		_ok("%s: swipe %s changes no stop" % [where, kind[0]], _offs() == o0, "%s -> %s" % [o0, _offs()])
		_ok("%s: swipe %s scrolls the sheet" % [where, kind[0]], _scroll_of() != sv, "%d -> %d" % [sv, _scroll_of()])
	bar = await _fresh(opener)
	var o := _offs()
	var h := _handle(bar, 1)
	await _path(bar, [h, h + Vector2(30, 4)])
	_ok("%s: sideways drag moves the stop" % where, _n() == n0 and float(_offs()[1]) > float(o[1]) + 0.01, "%s -> %s" % [o, _offs()])
	bar = await _fresh(opener)
	h = _handle(bar, 1)
	await _path(bar, [h, h + Vector2(24, 0), h + Vector2(24, 140)])
	_ok("%s: sideways start then off the bar deletes" % where, _n() == n0 - 1, "%d -> %d" % [n0, _n()])
	bar = await _fresh(opener)
	await _tap(_root_px(bar, _gap(bar)))
	await _wait(0.3)
	_ok("%s: a tap on the empty bar adds a stop" % where, _n() == n0 + 1, "%d -> %d" % [n0, _n()])
	bar = await _fresh(opener)
	await _tap(_root_px(bar, _handle(bar, 1)))
	_ok("%s: a tap on a handle changes nothing" % where, _n() == n0 and bar.selected == 1, "n %d selected %d" % [_n(), bar.selected])
	bar = _visible_bar()
	for down in [true, false]:
		var t := InputEventScreenTouch.new()
		t.position = _root_px(bar, _handle(bar, 1))
		t.pressed = down
		t.double_tap = down
		Input.parse_input_event(t)
		await _settle(4)
	await _settle(8)
	var pick: ColorPickerButton = bar._pick
	_ok("%s: a double tap on a handle opens its colour" % where, pick != null and pick.get_popup().visible)
	if pick != null:
		pick.get_popup().hide()
	await _settle(8)


func _mouse(bar: Control, points: Array) -> void:
	var px: Array = points.map(func(p): return _root_px(bar, p))
	var m := InputEventMouseButton.new()
	m.button_index = MOUSE_BUTTON_LEFT
	m.position = px[0]
	m.global_position = px[0]
	m.pressed = true
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	Input.parse_input_event(m)
	await _settle(3)
	for k in range(1, px.size()):
		for j in range(1, 9):
			var mm := InputEventMouseMotion.new()
			mm.position = (px[k - 1] as Vector2).lerp(px[k], float(j) / 8.0)
			mm.global_position = mm.position
			mm.button_mask = MOUSE_BUTTON_MASK_LEFT
			Input.parse_input_event(mm)
			await _settle(1)
	var u := InputEventMouseButton.new()
	u.button_index = MOUSE_BUTTON_LEFT
	u.position = px[-1]
	u.global_position = px[-1]
	Input.parse_input_event(u)
	await _settle(10)
	await _wait(0.3)


func _ready() -> void:
	get_tree().create_timer(600.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await _wait(1.2)
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	if _app.phone_project_picker != null and _app.phone_project_picker.visible:
		_app.phone_project_picker.hide()
	await _settle(6)
	_app.bridge.generate({"seed": 483920, "width_km": 1200.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": false, "sea_level": 0.42})
	while _app.bridge.generating:
		await _wait(0.25)
	await _wait(1.0)
	if _app.phone_project_picker != null and _app.phone_project_picker.visible:
		_app.phone_project_picker.hide()
	await _settle(8)
	_default = _app.bridge.color_ramp()
	if _default.size() < 3:
		_app.bridge.set_color_ramp([[0.0, Color.BLUE], [0.3, Color.GREEN], [0.6, Color.YELLOW], [1.0, Color.WHITE]])
		_default = _app.bridge.color_ramp()
	print("MEAS phone=%s tablet=%s stops %d" % [_app.is_phone(), DccTheme.is_tablet(), _default.size()])
	var carto := func():
		if _app.is_phone():
			_app._pick_bar_domain("cartography")
			_app.set_phone_detent("full")
		else:
			_app.select_domain_category("cartography", "Colours")
	var right := func():
		_app._pick_bar_domain("cartography")
		if _app.is_phone():
			_app.set_phone_detent("peek")
			_app.arm_tool("inspect")
			_app.phone_show_right_sheet()
	if _app.is_phone():
		await _touch_legs("carto sheet", carto)
		await _touch_legs("right sheet", right)
	else:
		await _touch_legs("dock", carto)
	## A real mouse: no touch is emulated from it here.
	var bar := await _fresh(carto)
	if bar != null:
		var n0 := _n()
		var h := _handle(bar, 1)
		await _mouse(bar, [h, h + Vector2(2, 140)])
		_ok("mouse: straight down off the bar deletes, as before", _n() == n0 - 1, "%d -> %d" % [n0, _n()])
		bar = await _fresh(carto)
		await _mouse(bar, [_gap(bar)])
		_ok("mouse: a click on the empty bar adds", _n() == n0 + 1, "%d -> %d" % [n0, _n()])
	print("RESULT: %d failed" % _fails)
	get_tree().quit(1 if _fails else 0)
