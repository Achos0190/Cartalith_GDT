extends Node
## **A change of drawing keeps the view; a new world frames the map.** Protects `ViewportHost.refresh()`, the one
## repaint every style, look, ramp, paint and recompute goes through, which also reset the view until 2026-12-28.
## The probe zooms to 16 times the fit, off centre, then walks the controls; after each the zoom and the grid point at
## the view's centre must be what they were, and each route has a control that it really changed something. A new
## world, a new map size and an opened project must still frame the map, and so must Center landmasses (it turns the map
## sideways, so the kept view would show other land), also while 3D shows. One pass in 3D.
##
## WINDOWED, a scratch APPDATA; it writes one project and one saved look under `user://`.
##   godot_console --path <copy> res://_viewkeep_probe.tscn --resolution 1600x900
##   godot_console --path <copy> res://_viewkeep_probe.tscn --resolution 1280x800 -- --force-touch
##   godot_console --path <copy> res://_viewkeep_probe.tscn --resolution 393x852 -- --force-touch
## Result: `RESULT: PASS|FAIL (<n> failed, <m> checks)`; exit 0 / 1. Must never pass without the world it zooms into.

const View3DGate := preload("res://shell/view3d_gate.gd")
const ZOOM := 16.0
## Grid cells. The centre is solved back from the camera, so an unmoved camera reads the same to float noise; 0.05
## cells is under one screen pixel at this zoom.
const HELD_CELLS := 0.05
const SEED := 71077345   ## the seed the fault was seen on

var _app: Node
var _vp: Node
var _rw: Node
var _checks := 0
var _fails := 0


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("  %s  %s" % ["ok  " if cond else "FAIL", what])


func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _ready() -> void:
	_run()


func _run() -> void:
	DccSettings.set_theme_mode("dark")
	DccSettings.set_view3d_forced_tier(View3DGate.TIER_STANDARD)
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await _frames(30)
	_vp = _app.viewport
	await _generate(SEED, 2400.0, 256, 192)
	await _to_style()
	_rw = _find(_app, "render_workspace.gd")
	_ok(_rw != null and _rw._preset_tiles.size() > 3, "set up: CARTO's Style tiles are built (form %s)" % _app.class_key())
	if _rw == null:
		_finish()
		return
	await _routes()
	await _tiles_are_new()
	await _three_d()
	await _frames_again()
	_finish()


func _finish() -> void:
	print("RESULT: %s (%d failed, %d checks) form=%s" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks, _app.class_key()])
	get_tree().quit(1 if _fails > 0 else 0)


# -- the view ---------------------------------------------------------------

func _view() -> Dictionary:
	var c: Dictionary = _vp.grid_at_view_centre()
	return {"z": float(_vp._zoom), "c": Vector2(c["gx"], c["gy"]), "valid": bool(c["valid"])}


func _same(a: Dictionary, b: Dictionary) -> bool:
	return absf(a["z"] - b["z"]) <= 1e-4 * a["z"] and Vector2(a["c"]).distance_to(b["c"]) <= HELD_CELLS and bool(b["valid"])


func _say(v: Dictionary) -> String:
	return "z %.3f at (%.2f, %.2f)" % [v["z"], v["c"].x, v["c"].y]


## Fit, then 16 times in about a point left of and above the centre.
func _zoom_in() -> Dictionary:
	_vp._reset_view_2d()
	var fit: float = _vp._zoom
	_vp._zoom_at(_vp.size * Vector2(0.3, 0.35), ZOOM)
	await _frames(4)
	var v := _view()
	_ok(absf(v["z"] / fit - ZOOM) < 0.01 and v["valid"], "  zoomed to 16 times the fit, off centre (%s)" % _say(v))
	return v


func _picture() -> int:
	return hash(_vp.map_view.texture.get_image().get_data())


## One route: zoom, act, settle, compare. `changed` is the route's positive control, read after the action.
func _route(name: String, act: Callable, changed: Callable) -> void:
	print("-- ", name)
	var before := await _zoom_in()
	var mark = _mark()
	await act.call()
	await _frames(20)
	_ok(bool(changed.call(mark)), "  control: %s did change something" % name)
	var after := _view()
	_ok(_same(before, after), "%s holds the view (%s -> %s)" % [name, _say(before), _say(after)])


func _mark() -> Dictionary:
	return {"pic": _picture(), "preset": _rw._active_preset, "variant": _rw._active_variant, "dark": DccTheme.is_dark()}


func _repainted(mark: Dictionary) -> bool:
	return _picture() != mark["pic"]


## The middle of the map as drawn, once no deep-zoom tile is still coming and its fade is over.
func _shown() -> Image:
	var t0 := Time.get_ticks_msec()
	await _frames(30)
	while not (_vp._lod_pending.is_empty() and _vp._lod_backlog.is_empty()) and Time.get_ticks_msec() - t0 < 60000:
		await _frames(5)
	await _frames(90)
	await RenderingServer.frame_post_draw
	var r: Rect2 = _vp.get_global_transform_with_canvas() * Rect2(_vp.size * 0.35, _vp.size * 0.3)
	var img := get_viewport().get_texture().get_image()
	## Canvas units to framebuffer pixels (the phone draws through a content scale).
	var k := float(img.get_width()) / get_viewport().get_visible_rect().size.x
	return img.get_region(Rect2i(Vector2i(r.position * k), Vector2i(r.size * k)))


## Fraction of pixels that differ by more than 6/255 in some channel.
func _differ(a: Image, b: Image) -> float:
	if a.get_size() != b.get_size():
		return 1.0
	var n := 0
	var all := 0
	for y in range(0, a.get_height(), 3):
		for x in range(0, a.get_width(), 3):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			all += 1
			if maxf(maxf(absf(p.r - q.r), absf(p.g - q.g)), absf(p.b - q.b)) > 6.0 / 255.0:
				n += 1
	return float(n) / float(maxi(all, 1))


## A view held across a style change must draw the new style, not the tiles of the old one: what is on screen is what a
## forced rebuild of the tiles gives, and not what was there before the change.
func _tiles_are_new() -> void:
	print("-- the zoomed picture after a style change")
	await _zoom_in()
	_ok(not _vp._lod_tiles.is_empty(), "  set up: deep-zoom tiles are up")
	var old := await _shown()
	_rw._preset_tiles[5]["button"].pressed.emit()
	var got := await _shown()
	_vp.invalidate_lod_tiles()
	var rebuilt := await _shown()
	## 0.05: the least a style change moved in the measured runs was 0.17 (the phone); a rebuild moves 0.000.
	_ok(_differ(old, got) > 0.05, "  control: the style changed what is on screen (%.3f of pixels)" % _differ(old, got))
	_ok(_differ(got, rebuilt) < 0.01, "the zoomed picture is the new style's, as a rebuild of the tiles gives it (%.3f of pixels differ)" % _differ(got, rebuilt))


# -- the routes -------------------------------------------------------------

func _routes() -> void:
	## The fault's own route, with a real press on the tile.
	await _route("a press on a map style tile", func(): await _press(_rw._preset_tiles[2]["button"]),
		func(m): return _rw._active_preset == 2 and m["preset"] != 2 and _repainted(m))
	await _route("a style's variant chip", func(): await _press(_rw._preset_tiles[2]["chips"]["dark"]),
		func(m): return _rw._active_variant == "dark" and m["variant"] != "dark")
	await _route("the base look list", func():
		var pick: OptionButton = _rw._look_pick
		var i := (pick.selected + 1) % pick.item_count
		pick.selected = i
		pick.item_selected.emit(i)
		, _repainted)
	await _route("a Painter slider", func():
		var s: HSlider = _rw._npr_rows["contour"]["slider"] if _rw._npr_rows.has("contour") else _rw._npr_rows.values()[0]["slider"]
		s.value = s.max_value if s.value < s.max_value * 0.5 else s.min_value
		s.drag_ended.emit(true)
		, _repainted)
	await _route("a colour ramp from the list", func():
		var pick: OptionButton = _rw._ramp_preset_pick
		pick.selected = 1 if pick.selected != 1 else 2
		pick.item_selected.emit(pick.selected)
		, _repainted)
	await _route("a terrain layer's dot", func():
		for b in _rw._layer_host.find_children("*", "Button", true, false):
			if (b as Button).text == DccIcons.SYMBOLS["on"]:
				(b as Button).pressed.emit()
				return
		, _repainted)
	await _route("a layer switch", func(): _vp.set_layer_visible("roads", false),
		func(_m): return not _vp.overlay._show_roads)
	_vp.set_layer_visible("roads", true)
	await _route("the light theme", func(): _menu_row(DccMenus.ID_PREF_THEME_LIGHT, "Light"),
		func(m): return m["dark"] and not DccTheme.is_dark())
	await _route("the dark theme again", func(): _menu_row(DccMenus.ID_PREF_THEME_DARK, "Dark"),
		func(m): return not m["dark"] and DccTheme.is_dark())
	await _route("a style to undo", func(): _rw._preset_tiles[1]["button"].pressed.emit(), func(m): return m["preset"] != 1)
	## The phone has no accelerators: its undo is the chip, its redo Edit ▸ Redo in the menu.
	var phone: bool = _app.class_key() == "phone"
	await _route("undo of a style", func():
		if phone:
			await _press(_app._phone_undo_chip)
		else:
			await _chord(false)
		, _repainted)
	await _route("redo of a style", func():
		if phone:
			_menu_row(DccMenus.ID_REDO, "Redo")
		else:
			await _chord(true)
		, _repainted)
	## A saved look: save this one, change the style, load it back.
	_rw._preset_name.text = "viewkeep"
	_rw._on_save_look()
	_rw._preset_tiles[3]["button"].pressed.emit()
	await _frames(20)
	await _route("opening a saved look", func():
		var at: int = _rw._preset_slugs.size() - 1
		for i in _rw._preset_pick.item_count:
			if _rw._preset_pick.get_item_text(i) == "viewkeep":
				at = i
		_rw._preset_pick.selected = at
		_rw._on_load_look()
		, _repainted)
	await _route("a repaint after a recompute", func(): _app.repaint_map(), func(_m): return _app._repaint_ms >= 0.0)


## Chooses the menu row with this id and a text starting `label` (ids repeat between menus).
func _menu_row(id: int, label: String) -> void:
	for n in _app.find_children("*", "PopupMenu", true, false):
		var p := n as PopupMenu
		var i := p.get_item_index(id)
		if i >= 0 and p.get_item_text(i).begins_with(label):
			p.id_pressed.emit(id)
			return


func _chord(shift: bool) -> void:
	var f := get_viewport().gui_get_focus_owner()
	if f != null:
		f.release_focus()
	for down in [true, false]:
		var k := InputEventKey.new()
		k.keycode = KEY_Z
		k.physical_keycode = KEY_Z
		k.ctrl_pressed = true
		k.shift_pressed = shift
		k.pressed = down
		Input.parse_input_event(k)
	await _frames(2)


## A real mouse press at the control's centre, scrolling it into view first.
func _press(b: Control) -> void:
	var p := b.get_parent()
	while p != null:
		if p is ScrollContainer:
			(p as ScrollContainer).ensure_control_visible(b)
		p = p.get_parent()
	await _frames(6)
	var at := b.get_global_transform_with_canvas() * (b.size * 0.5)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		get_viewport().push_input(ev, true)
		await _frames(2)


# -- 3D ---------------------------------------------------------------------

func _cam() -> Array:
	var c = _vp.view3d().camera_state()
	return [c.pivot_x, c.pivot_z, c.dist, c.yaw, c.pitch, c.ortho]


func _open_3d() -> bool:
	_vp.set_3d(true)
	var t0 := Time.get_ticks_msec()
	while Time.get_ticks_msec() - t0 < 60000 and not (_vp.is_3d() and _vp.view3d().camera_state().has_world()):
		await _frames(10)
	await _frames(60)
	if _vp.is_3d() and _vp.view3d().camera_state().has_world():
		return true
	print("  3D: on=%s tier=%d result=%s" % [_vp.is_3d(), _vp.view3d().tier(), str(_vp.view3d().result())])
	_ok(false, "set up: 3D opened on the world")
	return false


func _three_d() -> void:
	print("-- in 3D")
	var two_d := await _zoom_in()
	if not await _open_3d():
		return
	_vp.view3d().zoom_step(2.0)
	_vp.view3d().camera_state().yaw += 0.6
	await _frames(90)
	var before := _cam()
	var mark := _mark()
	_rw._preset_tiles[4]["button"].pressed.emit()
	await _frames(90)
	_ok(mark["preset"] != 4 and _rw._active_preset == 4 and _repainted(mark), "  control: a style changed while 3D shows")
	var after := _cam()
	var held := true
	for i in 5:
		held = held and absf(float(before[i]) - float(after[i])) <= 1e-3 * maxf(1.0, absf(float(before[i])))
	_ok(held and before[5] == after[5], "a style in 3D holds the 3D camera (%s -> %s)" % [str(before), str(after)])
	_vp.set_3d(false)
	await _frames(30)
	var back := _view()
	_ok(_same(two_d, back), "and the 2D view under it is where it was left (%s -> %s)" % [_say(two_d), _say(back)])


# -- what still frames ------------------------------------------------------

## The view now against what a fit gives now.
func _framed(name: String) -> void:
	var got := _view()
	_vp._reset_view_2d()
	await _frames(2)
	var fit := _view()
	_ok(_same(fit, got), "%s frames the whole map (%s, fit %s)" % [name, _say(got), _say(fit)])


func _frames_again() -> void:
	print("-- what still frames")
	## Whole-world mode (the map wraps in longitude): centring is refused in Region mode, the default.
	_app.bridge.param_set("world", true)
	await _zoom_in()
	await _generate(24601, 2400.0, 256, 192)
	await _framed("a new world")
	await _zoom_in()
	await _center()
	await _framed("Center landmasses")
	var path := "user://viewkeep.zip"
	_ok(_app.bridge.save_project(ProjectSettings.globalize_path(path)), "set up: the project is saved")
	await _zoom_in()
	_ok(_app.bridge.load_save(ProjectSettings.globalize_path(path)), "set up: the project opens")
	await _frames(40)
	await _framed("an opened project")
	await _zoom_in()
	await _generate(24601, 3200.0, 384, 256)
	await _framed("a new map size")
	await _zoom_in()
	if not await _open_3d():
		return
	await _center()
	_vp.set_3d(false)
	await _frames(30)
	await _framed("Center landmasses while 3D shows, the 2D view under it")


## The command as the user has it: its question, then the card's own button. The control is that the map did turn (a map
## already centred answers offset 0 and turns nothing).
func _center() -> void:
	var mark := _mark()
	_app._center_landmasses()
	await _frames(6)
	var pressed := false
	for b in get_tree().root.find_children("*", "Button", true, false):
		if (b as Button).text == "Center the map" and (b as Button).is_visible_in_tree():
			(b as Button).pressed.emit()
			pressed = true
			break
	await _frames(40)
	_ok(pressed and _repainted(mark), "  control: the question was answered (%s) and centring turned the map (%s)" % [pressed, _repainted(mark)])
	for w in _app.find_children("*", "Window", true, false):
		(w as Window).hide()


func _generate(seed_value: int, km: float, w: int, h: int) -> void:
	var b = _app.bridge
	b.generate({"seed": seed_value, "width_km": km, "grid_w": w, "grid_h": h, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _frames(2)
	while bool(b.generating) and Time.get_ticks_msec() - t0 < 240000:
		await _frames(10)
	await _frames(60)
	_ok(bool(b.has_world) and _vp.map_view.texture != null, "set up: world %d stands (%d x %d)" % [seed_value, w, h])


## To CARTO's Style category, past whatever the boot shows.
func _to_style() -> void:
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	if _app.get("phone_project_picker"):
		_app.phone_project_picker.hide()
	for w in _app.find_children("*", "Window", true, false):
		(w as Window).hide()
	_app.select_domain_category("cartography", "Style")
	if _app.class_key() == "phone":
		_app.set_phone_detent("half")
	await _frames(20)


func _find(node: Node, file: String) -> Node:
	var s: Script = node.get_script()
	if s != null and s.resource_path.ends_with("/" + file):
		return node
	for c in node.get_children():
		var r := _find(c, file)
		if r != null:
			return r
	return null
