extends Node
## Verifier probe (2026-12-27): does a vertical touch swipe that starts on the elevation ramp delete a stop on the phone form,
## and does the phone's undo chip give it back? Real InputEventScreenTouch / ScreenDrag / ScreenTouch through
## Input.parse_input_event (the same sequence `_phonescroll_probe.gd` uses). Must never call the ramp's handlers directly.
##   --path . --resolution 393x852 _vsd_ramp_probe.tscn -- --force-touch --shots <dir>
var _app: Node
var _shots := ""


func _settle(n: int = 4) -> void:
	for _i in n:
		await get_tree().process_frame


func _wait(s: float) -> void:
	await get_tree().create_timer(s).timeout


func _drag(from: Vector2, to: Vector2) -> void:
	var t := InputEventScreenTouch.new()
	t.position = from
	t.pressed = true
	Input.parse_input_event(t)
	await _settle(2)
	var prev := from
	for k in range(1, 13):
		var p := from.lerp(to, float(k) / 12.0)
		var d := InputEventScreenDrag.new()
		d.position = p
		d.relative = p - prev
		d.velocity = (p - prev) * 60.0
		Input.parse_input_event(d)
		prev = p
		await _settle(1)
	var u := InputEventScreenTouch.new()
	u.position = to
	u.pressed = false
	Input.parse_input_event(u)
	await _settle(8)


func _tap(at: Vector2) -> void:
	for down in [true, false]:
		var t := InputEventScreenTouch.new()
		t.position = at
		t.pressed = down
		Input.parse_input_event(t)
		await _settle(3)
	await _settle(8)


func _root_px(c: Control, local: Vector2) -> Vector2:
	var w := c.get_window()
	var p: Vector2 = w.get_final_transform() * (c.get_global_transform_with_canvas() * local)
	if w != get_tree().root:
		p += Vector2(w.position)
	return p


func _bars() -> Array:
	var out: Array = []
	for c in get_tree().root.find_children("*", "Control", true, false):
		var s = c.get_script()
		if s != null and String(s.resource_path).ends_with("ramp_bar.gd"):
			out.append(c)
	return out


func _reveal(bar: Control) -> void:
	## Open every folded category above the bar by pressing its header.
	var chain: Array = []
	var n: Node = bar
	while n != null:
		if n is Control and not (n as Control).visible:
			chain.push_front(n)
		n = n.get_parent()
	for hidden in chain:
		var wrap: Node = hidden.get_parent()
		var head: Node = wrap.get_child(0)
		var btn: Button = head as Button
		if btn == null:
			var f := head.find_children("*", "Button", true, false)
			if not f.is_empty():
				btn = f[0]
		if btn != null:
			print("MEAS opening category '%s'" % btn.text)
			btn.pressed.emit()
		await _settle(6)


func _scroller(c: Control) -> ScrollContainer:
	var n: Node = c.get_parent()
	while n != null and not n is ScrollContainer:
		n = n.get_parent()
	return n as ScrollContainer


func _stops() -> String:
	var a: PackedStringArray = []
	for s in _app.bridge.color_ramp():
		a.append("%.3f:%s" % [float(s[0]), (s[1] as Color).to_html(false)])
	return "%d [%s]" % [a.size(), " ".join(a)]


func _visible_bar() -> Control:
	for b in _bars():
		if (b as Control).is_visible_in_tree() and (b as Control).size.x > 10:
			return b
	return null


func _chip_text() -> String:
	var chip: Button = _app._phone_undo_chip
	if chip == null:
		return "no chip"
	return "visible=%s disabled=%s text='%s'" % [chip.is_visible_in_tree(), chip.disabled, chip.text]


func _leg(where: String, opener: Callable) -> void:
	print("== %s" % where)
	for kind in ["handle up", "handle down", "empty bar up", "label above (control)"]:
		opener.call()
		await _wait(0.8)
		var bar: Control = null
		for b in _bars():
			await _reveal(b)
			if (b as Control).is_visible_in_tree():
				bar = b
				break
		if bar == null:
			bar = _visible_bar()
		if bar == null:
			print("MEAS %s: no visible ramp bar (bars built: %d)" % [where, _bars().size()])
			return
		var sc := _scroller(bar)
		if sc != null:
			sc.ensure_control_visible(bar)
			await _settle(4)
			## Keep the bar mid-view so a swipe either way has room to scroll.
			var off: float = bar.get_global_rect().get_center().y - sc.get_global_rect().get_center().y
			sc.scroll_vertical = sc.scroll_vertical + int(off)
			await _settle(6)
		var stops: Array = _app.bridge.color_ramp()
		var before := _stops()
		var sv0 := sc.scroll_vertical if sc != null else -1
		var idx := 1
		var x: float = clampf(float(stops[idx][0]), 0.0, 1.0) * bar.size.x
		var local := Vector2(x, 24.0)
		if kind == "empty bar up":
			## the middle of the widest gap, so no stop is within 22 px
			var best := 0.0
			var bx := 0.0
			for i in stops.size() - 1:
				var g := float(stops[i + 1][0]) - float(stops[i][0])
				if g > best:
					best = g
					bx = (float(stops[i][0]) + g * 0.5) * bar.size.x
			local = Vector2(bx, 8.0)
			print("MEAS widest gap %.0f px" % (best * bar.size.x))
		var from := _root_px(bar, local)
		if kind == "label above (control)":
			from = _root_px(bar, Vector2(bar.size.x * 0.5, -60.0))
		var dy := 160.0 if kind == "handle down" else -160.0
		var to := from + Vector2(0, dy)
		print("MEAS %s / %s: bar %s in window, from %s to %s, scroll %d/%d" % [where, kind, bar.get_global_rect(), from, to, sv0,
			int(sc.get_v_scroll_bar().max_value - sc.size.y) if sc != null else -1])
		if _shots != "":
			get_viewport().get_texture().get_image().save_png("%s/%s_%s_before.png" % [_shots, where, kind.replace(" ", "_")])
		await _drag(from, to)
		await _wait(0.6)
		var after := _stops()
		sc = null
		var b2 := _visible_bar()
		if b2 != null:
			sc = _scroller(b2)
		var sv1 := sc.scroll_vertical if sc != null else -1
		print("MEAS %s / %s: stops before %s" % [where, kind, before])
		print("MEAS %s / %s: stops after  %s | CHANGED=%s | scroll %d -> %d" % [where, kind, after, after != before, sv0, sv1])
		print("MEAS %s / %s: undo chip %s" % [where, kind, _chip_text()])
		if after != before:
			var chip: Button = _app._phone_undo_chip
			if chip != null and chip.is_visible_in_tree() and not chip.disabled:
				await _tap(_root_px(chip, chip.size * 0.5))
				await _wait(0.6)
				print("MEAS %s / %s: after a finger tap on the undo chip: %s | RESTORED=%s" % [where, kind, _stops(), _stops() == before])
			else:
				print("MEAS %s / %s: the undo chip is not tappable from here" % [where, kind])
			if _stops() != before:
				if _app.has_method("look_undo"):
					_app.look_undo()
					await _wait(0.6)
					print("MEAS %s / %s: after app.look_undo(): %s | RESTORED=%s" % [where, kind, _stops(), _stops() == before])


func _under(at: Vector2) -> String:
	## The last-drawn STOP/PASS control containing `at`, main window only.
	var last := "nothing"
	for c in get_tree().root.find_children("*", "Control", true, false):
		var k := c as Control
		if k.get_window() == get_tree().root and k.is_visible_in_tree() and k.mouse_filter != Control.MOUSE_FILTER_IGNORE and Rect2(Vector2.ZERO, k.size).has_point(k.get_global_transform_with_canvas().affine_inverse() * at):
			last = "%s '%s'" % [k.get_class(), k.get("text") if k.get("text") != null else k.name]
	return last


func _undo_leg() -> void:
	print("== undo routes")
	_app._pick_bar_domain("cartography")
	_app.set_phone_detent("peek")
	_app.arm_tool("inspect")
	_app.phone_show_right_sheet()
	await _wait(0.8)
	var bar: Control = null
	for b in _bars():
		await _reveal(b)
		if (b as Control).is_visible_in_tree():
			bar = b
			break
	var before := _stops()
	var x: float = 0.1 * bar.size.x
	var from := _root_px(bar, Vector2(x, 24.0))
	await _drag(from, from + Vector2(0, -160))
	await _wait(0.8)
	print("MEAS delete: %s -> %s" % [before, _stops()])
	var chip: Button = _app._phone_undo_chip
	var mid := _root_px(chip, chip.size * 0.5)
	print("MEAS chip rect %s visible=%s under its centre: %s | can_undo_any %s look_wants %s" % [chip.get_global_rect(), chip.is_visible_in_tree(), _under(mid), _app.can_undo_any(), _app.look_history.wants_undo(_app.bridge)])
	get_viewport().get_texture().get_image().save_png("%s/undo_chip_sheet.png" % _shots)
	chip.pressed.connect(func(): print("MEAS chip pressed signal"))
	chip.button_down.connect(func(): print("MEAS chip button_down"))
	await _tap(mid)
	await _wait(0.8)
	print("MEAS after tap with sheet open: %s RESTORED=%s" % [_stops(), _stops() == before])
	## close the right sheet the way Back does, then look for the chip again
	var ev := InputEventKey.new()
	ev.keycode = KEY_ESCAPE
	ev.pressed = true
	Input.parse_input_event(ev)
	await _wait(0.3)
	_app.notification(Node.NOTIFICATION_WM_GO_BACK_REQUEST)
	await _wait(0.8)
	mid = _root_px(chip, chip.size * 0.5)
	print("MEAS after closing the sheet: chip visible=%s under: %s stops %s" % [chip.is_visible_in_tree(), _under(mid), _stops()])
	get_viewport().get_texture().get_image().save_png("%s/undo_chip_closed.png" % _shots)
	if _stops() != before and chip.is_visible_in_tree():
		await _tap(mid)
		await _wait(0.8)
		print("MEAS after tapping the chip with the sheet closed: %s RESTORED=%s" % [_stops(), _stops() == before])


func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	for i in args.size():
		if args[i] == "--shots" and i + 1 < args.size():
			_shots = args[i + 1]
			DirAccess.make_dir_recursive_absolute(_shots)
	get_tree().create_timer(600.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	Input.emulate_touch_from_mouse = true
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await _wait(1.2)
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	if _app.phone_project_picker != null and _app.phone_project_picker.visible:
		_app.phone_project_picker.hide()
	await _settle(6)
	print("MEAS phone form: %s" % _app.is_phone())
	_app.bridge.generate({"seed": 483920, "width_km": 1200.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": false, "sea_level": 0.42})
	while _app.bridge.generating:
		await _wait(0.25)
	await _wait(1.0)
	if _app.phone_project_picker != null and _app.phone_project_picker.visible:
		_app.phone_project_picker.hide()
	await _settle(8)
	await _undo_leg()
	print("RESULT: done")
	get_tree().quit(0)
