extends Node
## Ruling FC's icon gap (`OUTSTANDING_WORK.md` "Town pins", fixed 2026-12-07; `map_overlay.gd::_drawn_ring_cells`): a landmark
## that Ruling FC hides (a town's pin while the town is not shown) must not shadow the generated POI icon at its cell, or that
## cell shows no mark at all. Windowed (refuses --headless: the framebuffer is a no-op there), under a wiped `APPDATA`:
##
##   Godot_v4.7.2-stable_win64_console.exe --path . --resolution 1600x900 _fcicon_probe.tscn -- --vp 1600x900 --shots <dir>
##
## The real path makes the data: the bridge generates seed 1200 (512 x 384, 1200 km), runs the landmark pass and the POI icon
## placement (`icon_generate`, the CARTO dock's own call) and the viewport host refreshes the annotations. The zoom moves by
## real wheel events and the pick is a real mouse press and release pushed into the viewport.
##
## Legs (literal expectations, each with its own control):
##   I0  a generated POI icon stands on the cell of a landmark that belongs to a town (else exit 2: nothing to test)
##   I1  below the town layer's zoom the landmark is hidden (`_lm_town_hidden`) and its cell is not in the drawn ring set
##   I2  the icon's glyph is drawn there: a crop around it differs from the same view with that one icon removed by more
##       than 20 pixels (the bug drew 0)
##   I3  a real click on the glyph selects that icon (`icon_selected` with its index)
##   C1  control, above the town layer's zoom: the landmark is shown, its ring set holds the cell, and a real click on the
##       icon's point does not pick the icon (the ring is the mark there, as `_draw_annotation_marks` decides)
## `--shots DIR` saves `fcicon_below.png`, `fcicon_below_noicon.png`, `fcicon_above.png`. Exit 0 held, 1 failed, 2 could not run.

var app: Node
var _vp: SubViewport
var _ov: Control
var _bridge
var _checks := 0
var _fails := 0
var _out := ""
var _picked := -2


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("FCIC %s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _quit(code: int) -> void:
	print("FCIC ---- %d checks, %s ----" % [_checks, "PASS" if _fails == 0 and code == 0 else "FAIL"])
	get_tree().quit(code)


func _ready() -> void:
	var vp_size := Vector2i(1600, 900)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--vp":
			var wh := String(args[i + 1]).split("x")
			vp_size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a == "--shots":
			_out = String(args[i + 1])
			i += 2
		else:
			print("FCIC ABORT unknown argument %s" % a)
			get_tree().quit(2)
			return
	if DisplayServer.get_name() == "headless":
		print("FCIC ABORT run windowed")
		get_tree().quit(2)
		return
	var wd := get_tree().create_timer(600.0)
	wd.timeout.connect(func():
		print("FCIC WATCHDOG")
		get_tree().quit(3))
	_vp = SubViewport.new()
	_vp.size = vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	if app.get("open_project_dialog") != null:
		app.open_project_dialog.hide()
	await _frames(4)
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	_bridge = app.bridge
	_bridge.generate({"seed": 1200, "width_km": 1200.0, "grid_w": 512, "grid_h": 384,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while _bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(0.8).timeout
	if not _bridge.has_world:
		print("FCIC ABORT no world")
		_quit(2)
		return
	_ov = app.viewport.overlay
	await _bridge.landmark_run()
	var res: Dictionary = _bridge.icon_generate({"family": "POI", "enforce_spacing": false, "avoid_labels": false})
	print("FCIC icon_generate %s" % str(res))
	app.viewport.refresh_annotations()
	await _frames(20)
	_ov.icon_selected.connect(func(_d, idx: int): _picked = idx)
	await _run()
	_quit(1 if _fails > 0 else 0)


## The first generated POI icon whose cell holds a landmark that belongs to a town, as `[icon index, landmark index]`.
func _pair() -> Array:
	var members: Dictionary = _ov._town_pin_membership()["lm"]
	var cell_lm := {}
	for li in _ov._landmarks.size():
		var lm: Dictionary = _ov._landmarks[li]
		if members.has(li) and _ov._landmark_shown(lm):
			cell_lm[Vector2i(int(lm.get("x", 0)), int(lm.get("y", 0)))] = li
	for ii in _ov._manual_icons.size():
		var ic: Dictionary = _ov._manual_icons[ii]
		if _ov._icon_is_generated(ic) and String(ic.get("family", "")) == "poi":
			var c: Vector2i = _ov._mark_cell(float(ic["x"]), float(ic["y"]))
			if cell_lm.has(c):
				return [ii, int(cell_lm[c])]
	return [-1, -1]


## The icon's point in the SubViewport's pixels (what `push_input` and the frame both use).
func _icon_vp(ii: int) -> Vector2:
	var ic: Dictionary = _ov._manual_icons[ii]
	var local: Vector2 = _ov._point_to_screen(Vector2(float(ic["x"]), float(ic["y"])), _ov._displayed_rect())
	return _ov.get_global_transform_with_canvas() * local


func _wheel(at: Vector2, up: bool, n: int) -> void:
	for _k in n:
		for pressed in [true, false]:
			var ev := InputEventMouseButton.new()
			ev.button_index = MOUSE_BUTTON_WHEEL_UP if up else MOUSE_BUTTON_WHEEL_DOWN
			ev.pressed = pressed
			ev.position = at
			ev.global_position = at
			_vp.push_input(ev)
		await _frames(2)
	await _frames(8)


func _click(at: Vector2) -> void:
	var mv := InputEventMouseMotion.new()
	mv.position = at
	mv.global_position = at
	_vp.push_input(mv)
	await _frames(2)
	for pressed in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = pressed
		ev.position = at
		ev.global_position = at
		_vp.push_input(ev)
		await _frames(2)
	await _frames(4)


func _img() -> Image:
	await _frames(6)
	await RenderingServer.frame_post_draw
	return _vp.get_texture().get_image()


func _save(img: Image, name: String) -> void:
	if _out == "":
		return
	DirAccess.make_dir_recursive_absolute(_out)
	img.save_png(_out.path_join(name))
	print("FCIC shot %s" % name)


## Pixels differing by more than 30 (sum of channels, 0-255 scale) in a `half`-px box around `at`.
func _diff(a: Image, b: Image, at: Vector2, half: int) -> int:
	var n := 0
	for y in range(int(at.y) - half, int(at.y) + half + 1):
		for x in range(int(at.x) - half, int(at.x) + half + 1):
			if x < 0 or y < 0 or x >= a.get_width() or y >= a.get_height():
				continue
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			if (absf(p.r - q.r) + absf(p.g - q.g) + absf(p.b - q.b)) * 255.0 > 30.0:
				n += 1
	return n


## The view with icon `ii` removed, then restored: the pixels that one icon contributes around its point.
func _icon_pixels(ii: int, tag: String) -> int:
	var at := _icon_vp(ii)
	var with := await _img()
	var all: Array = _ov._manual_icons.duplicate()
	var without := all.duplicate()
	without.remove_at(ii)
	_ov.set_manual_icons(without)
	var wo := await _img()
	_ov.set_manual_icons(all)
	await _frames(4)
	_save(with, "fcicon_%s.png" % tag)
	_save(wo, "fcicon_%s_noicon.png" % tag)
	return _diff(with, wo, at, 14)


func _save_now(name: String) -> void:
	_save(await _img(), name)


func _run() -> void:
	var pr := _pair()
	var ii: int = pr[0]
	var li: int = pr[1]
	print("FCIC icons %d, landmarks %d, pair icon %d landmark %d" % [_ov._manual_icons.size(), _ov._landmarks.size(), ii, li])
	if ii < 0:
		_ok("I0 a generated POI icon stands on a town landmark's cell", false)
		_quit(2)
		return
	_ok("I0 a generated POI icon stands on a town landmark's cell", true)
	var ic: Dictionary = _ov._manual_icons[ii]
	var cell: Vector2i = _ov._mark_cell(float(ic["x"]), float(ic["y"]))
	# Below the town layer: four real wheel notches toward the icon (1.15^4 = 1.75x), far under the layer's zoom.
	await _wheel(_icon_vp(ii), true, 4)
	var rect: Rect2 = _ov._displayed_rect()
	print("FCIC zoom %.3f below" % float(_ov._camera_zoom))
	_ok("I1 below the town layer the landmark is hidden (Ruling FC)", _ov._lm_town_hidden(li, rect))
	_ok("I1 and its cell is not in the drawn ring set", not _ov._drawn_ring_cells(rect).has(cell))
	print("FCIC icon at %s px" % str(_icon_vp(ii)))
	var px := await _icon_pixels(ii, "below")
	_ok("I2 the icon's glyph draws at its cell (> 20 px)", px > 20, "%d px" % px)
	_picked = -2
	await _click(_icon_vp(ii))
	_ok("I3 a real click on the glyph selects that icon", _picked == ii, "icon_selected index %d, want %d" % [_picked, ii])
	# The click opens the marker's card under the pointer, which takes the wheel: Escape closes it, as a user would.
	for pressed in [true, false]:
		var k := InputEventKey.new()
		k.keycode = KEY_ESCAPE
		k.physical_keycode = KEY_ESCAPE
		k.pressed = pressed
		_vp.push_input(k)
		await _frames(2)
	await _frames(6)
	# Control: above the town layer (40 more notches, 1.15^40 ~ 270x; the view clamps at its own maximum).
	await _wheel(_icon_vp(ii), true, 40)
	rect = _ov._displayed_rect()
	print("FCIC zoom %.3f above" % float(_ov._camera_zoom))
	_ok("C1 above the town layer the landmark is shown", not _ov._lm_town_hidden(li, rect))
	_ok("C1 and its ring set holds the cell", _ov._drawn_ring_cells(rect).has(cell))
	# Not a frame diff here: at this depth the terrain tiles are still refining between any two frames (measured
	# 2026-12-07: 253 591 px differed across the whole map with only the icon list changed), so the control is the pick,
	# which reads the same `_drawn_ring_cells` the draw does. The frame is kept as evidence.
	await _save_now("fcicon_above.png")
	_picked = -2
	await _click(_icon_vp(ii))
	_ok("C1 the ring is the mark: a real click on the icon's point does not pick the icon", _picked != ii and _picked != -2,
		"icon_selected index %d" % _picked)
