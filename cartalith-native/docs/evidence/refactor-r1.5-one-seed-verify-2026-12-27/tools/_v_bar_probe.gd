extends Node
## Independent check of the top bar with long names: every visible button under the menu bar (desktop, tablet) or the
## app bar (phone) is inside the window and none overlaps another or the world's name; the pencil opens the field.
## -- --vp WxH [--force-touch] [--density N] [--ui-scale F]. Windowed, scratch APPDATA.

var _fails := 0
var _checks := 0
var _view: SubViewport
var _app: Node
var _bridge

func _ok(c: bool, what: String) -> void:
	_checks += 1
	if not c:
		_fails += 1
		print("  FAIL ", what)

func _settle(n: int = 6) -> void:
	for _i in n:
		await get_tree().process_frame

func _rect(c: Control) -> Rect2:
	var xf := c.get_global_transform_with_canvas()
	return Rect2(xf * Vector2.ZERO, c.size * xf.get_scale())

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var vp := args[args.find("--vp") + 1]
	get_tree().create_timer(280.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	_view = SubViewport.new()
	_view.size = Vector2i(int(vp.split("x")[0]), int(vp.split("x")[1]))
	_view.gui_embed_subwindows = true
	_view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_view)
	if args.has("--force-touch"):
		Input.set_emulate_touch_from_mouse(true)
	_app = load("res://shell/app.tscn").instantiate()
	_view.add_child(_app)
	await get_tree().create_timer(1.5).timeout
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	_bridge = _app.bridge
	var mode := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	print("== %s %s ==" % [mode, str(_view.get_visible_rect().size)])
	_bridge.generate({"seed": 555, "width_km": 2400.0, "grid_w": 128, "grid_h": 96, "archetype": "", "villages": true, "sea_level": 0.45}, true)
	await _settle(2)
	while bool(_bridge.generating):
		await _settle(10)
	await _settle(30)
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	var names := ["", "Al", "Realm: The #2", "W".repeat(48), "Abcdefgh Ijklmnop Qrstuvwx Yzabcdef Ghijklmn Opq", String.chr(0x6F22).repeat(48),
		String.chr(0x1F30D).repeat(24), "Al"]
	for n in names:
		if n != "":
			_ok(bool(_bridge.set_world_name(n).get("ok", false)), "name taken: " + n)
			_app.set_status("top_world", _app._world_pill_text())
			await _settle(14)
		_measure("len %d" % n.length())
	## The pencil opens the field on the current name.
	var pencil: Control = _app._world_edit
	_ok(pencil != null and pencil.is_visible_in_tree() and _view.get_visible_rect().grow(0.5).encloses(_rect(pencil)), "pencil shown")
	if pencil != null and pencil.is_visible_in_tree():
		var at := _rect(pencil).get_center()
		for down in [true, false]:
			var ev := InputEventMouseButton.new()
			ev.button_index = MOUSE_BUTTON_LEFT
			ev.pressed = down
			ev.position = at
			ev.global_position = at
			_view.push_input(ev, true)
			await _settle(3)
		await _settle(10)
		var fields := _app.find_children("*", "LineEdit", true, false).filter(func(f): return (f as LineEdit).is_visible_in_tree() and (f as LineEdit).text == "Al")
		_ok(not fields.is_empty(), "the pencil opens a field holding the name")
	print("RESULT %s vbar fail=%d checks=%d" % [mode, _fails, _checks])
	get_tree().quit(0)

func _measure(what: String) -> void:
	var pencil: Control = _app._world_edit
	var row: Control = _app._menu_row.get_parent() if not DccTheme.is_phone() else _app
	var screen := _view.get_visible_rect().grow(0.5)
	var seen: Array = []
	var label: Control = _app._status_labels["top_world"]
	for n in row.find_children("*", "BaseButton", true, false):
		var c := n as Control
		if not c.is_visible_in_tree() or c.size.x < 1.0:
			continue
		var r := _rect(c)
		## The phone: the app bar is every button level with the pencil.
		if DccTheme.is_phone() and (r.get_center().y < _rect(pencil).position.y or r.get_center().y > _rect(pencil).end.y):
			continue
		var id := (n as Button).text if (n as Button).text != "" else (n as Button).tooltip_text.left(24)
		_ok(screen.encloses(r), "%s: off screen '%s' %s" % [what, id, str(r)])
		for o in seen:
			var inter: Rect2 = r.intersection(o[0])
			if inter.size.x > 1.0 and inter.size.y > 1.0 and not (c.is_ancestor_of(o[2]) or (o[2] as Node).is_ancestor_of(c)):
				_ok(false, "%s: '%s' overlaps '%s' by %s" % [what, id, o[1], str(inter.size)])
		seen.append([r, id, c])
	var lr := _rect(label)
	if label.is_visible_in_tree():
		_ok(screen.encloses(lr), "%s: name off screen %s" % [what, str(lr)])
		_ok(lr.size.x >= 24.0, "%s: name width %d" % [what, int(lr.size.x)])
		for o in seen:
			var inter: Rect2 = lr.intersection(o[0])
			if inter.size.x > 1.0 and inter.size.y > 1.0 and not (o[2] as Node).is_ancestor_of(label):
				_ok(false, "%s: name overlaps '%s' by %s" % [what, o[1], str(inter.size)])
	print("  MEAS %s: %d buttons, name %d px, rightmost %d of %d" % [what, seen.size(), int(lr.size.x),
		int(seen.reduce(func(m, o): return maxf(m, o[0].end.x), 0.0)), int(_view.get_visible_rect().size.x)])
	_ok(seen.size() >= (2 if DccTheme.is_phone() else 7), "%s: buttons found %d" % [what, seen.size()])
