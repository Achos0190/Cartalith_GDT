extends RefCounted
## Three OUTSTANDING_WORK rows of 2026-11-29, driven on the real shell with real input:
##   1. "Labels on touch ... Still open from it": the Icon and Pins tools' one-finger drags panned the map on touch. A drag on
##      the selected icon must move it, a drag on a placed pin must move it, and a drag on bare map must still pan
##      (`CartographyWorkspace._touch_grab` behind `ViewportHost.touch_grab_cb`). On the desktop the same mouse drags move them.
##   2. "Godot 4.7.2 delivers `parse_input_event` gestures twice": one `InputEventPanGesture` sent through
##      `Input.parse_input_event` (Android's gesture handler's call) must move the camera by its delta once, and one pinch
##      in the City Viewer must zoom by its factor once (`ViewportHost._last_pan_sig`, `CityViewerWindow._last_magnify_sig`).
##      Positive control: two DIFFERENT gestures in one frame both apply.
##   3. "Phone: the undo chip does not refresh on a planner stop press": pressing "Plan a journey from here" (the stop
##      press a phone has, `context_modules.gd::build_routes`) must show the undo chip (`DccApp._refresh_undo_ui`).
## Touch input is a ScreenTouch/ScreenDrag with its emulated mouse (`device = -1`), as Godot stamps a finger; desktop is a
## mouse. Every check is a literal against engine state, never a frame. Env: `TG_SHOTS=<dir>` saves frames to open;
## `TG_PACK=<abs path>` is the fixture asset pack (icons need one; `fennara_drive.py --shell` defaults it to
## `crates/cartalith-assets/tests/fixtures/reference_pack.zip`). Mutants: `tools/touch_grab_mutants.py`.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/touch_grab_drive.gd --dll DLL --out DIR`

var _fails := 0
var _ctx
var _app
var _ov
var _vp: Viewport
var _bridge
var _touch := false
var _form := ""
var _shots := ""


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _shot(name: String) -> void:
	await _frames(3)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])


# ---- real input (as `labels_touch_drive.gd`) ------------------------------------------------------------------------

func _dn(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = true
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _mv(p: Vector2, from: Vector2) -> void:
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		Input.parse_input_event(d)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseMotion.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.position = p
		m.global_position = p
		m.relative = p - from
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _up(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = false
		m.position = p
		m.global_position = p
		_vp.push_input(m)
	await _frames(4)


func _drag(a: Vector2, b: Vector2, steps: int = 8) -> void:
	if DccTheme.is_phone() and _app.phone_detent() != "peek":
		# set-up: a tap that selected something raised the sheet over the map; the user would lower it first
		_app.set_phone_detent("peek")
		await _ctx.wait(0.8)
	if not _touch:
		var hv := InputEventMouseMotion.new()
		hv.position = a
		hv.global_position = a
		_vp.push_input(hv)
		await _frames(2)
	await _dn(a)
	var cur := a
	for s in steps:
		var nxt := a.lerp(b, float(s + 1) / float(steps))
		await _mv(nxt, cur)
		cur = nxt
	await _up(b)
	await _frames(4)


func _find_entry(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if str(e["text"]) == t:
			return e
	return {}


func _entry_centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


# ---- geometry --------------------------------------------------------------------------------------------------------

func _screen(cell: Vector2) -> Vector2:
	return _ov.get_global_transform_with_canvas() * _ov._cell_to_screen(cell, _ov._displayed_rect())


func _cell_at(screen: Vector2) -> Vector2:
	var loc: Vector2 = _ov.get_global_transform_with_canvas().affine_inverse() * screen
	var rect: Rect2 = _ov._displayed_rect()
	var g: Dictionary = _ov._grid_point(loc, rect, _ov._interior_rect(rect))
	return Vector2(float(g["gx"]), float(g["gy"])) if bool(g["valid"]) else Vector2(-1, -1)


func _cam() -> Vector2:
	return _app.viewport._camera.position


## A spot in the map's upper half (the phone's sheet covers the lower part), as screen px.
func _spot(fx: float, fy: float) -> Vector2:
	var r: Rect2 = (_app.viewport as Control).get_global_rect()
	return r.position + Vector2(r.size.x * fx, r.size.y * fy)


# ---- the session -----------------------------------------------------------------------------------------------------

func _boot() -> void:
	var size: Vector2 = _vp.get_visible_rect().size
	var first := "+ NEW WORLD" if DccTheme.is_phone() else "Continue without a world"
	var e: Dictionary = {}
	for _i in 80:
		e = _find_entry(first)
		if not e.is_empty():
			break
		await _ctx.wait(0.25)
	await DriveCtx.click(_ctx, _entry_centre(e))
	if DccTheme.is_phone():
		var cancel: Dictionary = {}
		for _i in 80:
			cancel = _find_entry("CANCEL")
			if not cancel.is_empty():
				break
			await _ctx.wait(0.25)
		await DriveCtx.click(_ctx, _entry_centre(cancel))
	await _ctx.wait(1.0)
	_bridge.generate({"seed": 4242, "width_km": 400.0, "grid_w": 256, "grid_h": 160,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await _ctx.wait(2.0)
	for _i in 60:
		if _app.busy_overlay == null or not _app.busy_overlay.visible:
			break
		await _ctx.wait(0.5)
	if DccTheme.is_phone():
		_app.set_phone_detent("peek")
	await _frames(20)
	_ctx.log("form %s canvas %s touch=%s" % [_form, str(size), str(_touch)])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("TG_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	await _boot()
	_ov = _app.viewport.overlay
	_check("setup: a world is up", bool(_bridge.has_world))
	if DccTheme.is_phone():
		await _chip_leg()   # first: it needs an undo stack the other legs have not filled
	# set-up for the CARTO tools (the planner swap of the chip leg covers the map on the phone)
	_app.select_domain("cartography")
	if DccTheme.is_phone():
		_app._pick_phone_tab("map")
		_app.set_phone_detent("peek")
	await _ctx.wait(1.0)
	_app.viewport.reset_view()
	await _frames(6)
	await _icon_leg()
	await _poi_leg()
	await _pan_gesture_leg()
	await _city_pinch_leg()
	ctx.log("touch grab drive (%s): %d failure(s)" % [_form, _fails])


## Row 1, Icon: a drag on the selected icon moves it (camera still), a drag on bare map pans (icon still).
func _icon_leg() -> void:
	_ctx.log("== icon ==")
	var pack := OS.get_environment("TG_PACK")
	_check("setup: the fixture asset pack loaded", pack != "" and bool(_bridge.world_gen.load_asset_pack(pack)), pack)
	_app.arm_tool("icon")
	await _frames(6)
	_check("setup: the Icon tool is armed", _app.armed_tool == "icon", str(_app.armed_tool))
	_check("setup: an icon is armed in the engine", _bridge.icon_arm("feature", 0, 1.0, 0.0, 0.0))
	var at := _spot(0.25, 0.3)
	var cell := _cell_at(at)
	_check("setup: the spot is on the plate", cell.x >= 0.0, str(cell))
	var idx: int = _bridge.icon_place(cell.x, cell.y)
	_check("setup: an icon placed", idx >= 0, str(idx))
	if idx < 0:
		return
	_check("setup: the icon selected", _bridge.icon_hit_test(cell.x + 0.5, cell.y + 0.5) == idx, str(_bridge.icon_get_selected()))
	_app.viewport.refresh_annotations()
	await _frames(6)
	await _shot("icon_0_before")
	var ic: Dictionary = _bridge.icon_get(idx)
	var x0 := float(ic["x"])
	var y0 := float(ic["y"])
	# the icon's own box (on touch it moves even where the handle's finger-sized circle covers it)
	var body := Vector2(x0 + 0.5, y0 + 0.5)
	_check("setup: the icon's centre picks it", _bridge.icon_pick_all(body.x, body.y).has(idx))
	var p0 := _screen(body)
	var cam0 := _cam()
	if not _touch:
		# the mouse keeps the reference's handle-first order, and a selected icon's handle covers a small icon: the
		# mouse moves an icon by pressing it unselected (the press selects it and starts the move)
		_bridge.icon_deselect()
		await _frames(2)
	await _drag(p0, p0 + Vector2(70.0, 30.0))
	ic = _bridge.icon_get(idx)
	_check("I1 a drag on the selected icon moves it", absf(float(ic["x"]) - x0) > 1.0, "%f -> %f" % [x0, float(ic["x"])])
	_check("I1b ... and the map did not pan", _cam().distance_to(cam0) < 1.0, str(_cam() - cam0))
	await _shot("icon_1_moved")
	var rd = _app.right_dock_ctrl
	_check("I1c ... the Context panel shows the moved icon, not 'no longer in the icon list'",
		int(rd._icon_index) == idx and not (rd._live_icon() as Dictionary).is_empty(), "panel icon %d" % int(rd._icon_index))
	if DccTheme.is_phone():
		_check("I1d ... and on the phone no sheet covers the map after the move", not bool(_app.get("_right_sheet_open")))
	_app.undo_last()   # Edit > Undo's handler: the whole drag is one step
	await _frames(6)
	_check("I1e one Undo puts the dragged icon back", absf(float(_bridge.icon_get(idx)["x"]) - x0) < 0.01,
		"%f vs %f" % [float(_bridge.icon_get(idx)["x"]), x0])
	ic = _bridge.icon_get(idx)
	if not _touch:
		_app.arm_tool("inspect")   # a mouse drag on bare map is no pan on the desktop (pan is the middle button)
		return
	# bare map, well clear of the icon: still a pan
	var x1 := float(ic["x"])
	var bare := _spot(0.6, 0.2)
	cam0 = _cam()
	await _drag(bare, bare + Vector2(-80.0, 20.0))
	ic = _bridge.icon_get(idx)
	_check("I2 a drag on bare map pans with the Icon tool", _cam().distance_to(cam0) > 20.0, str(_cam() - cam0))
	_check("I2b ... and moves no icon", absf(float(ic["x"]) - x1) < 0.01, "%f -> %f" % [x1, float(ic["x"])])
	_check("I2c ... and places none", _bridge.icon_list().size() == 1, str(_bridge.icon_list().size()))
	await _shot("icon_2_panned")
	_app.arm_tool("inspect")
	await _frames(4)


## Row 1, Pins: a drag on a placed pin moves it (camera still), a drag on bare map pans (pin still).
func _poi_leg() -> void:
	_ctx.log("== pin ==")
	_app.arm_tool("poi")
	await _frames(6)
	_check("setup: the Pins tool is armed", _app.armed_tool == "poi", str(_app.armed_tool))
	var kinds: PackedStringArray = _bridge.poi_kind_names()
	_check("setup: pin kinds exist", kinds.size() > 0)
	if kinds.is_empty():
		return
	var cell := _cell_at(_spot(0.3, 0.35))
	var idx: int = _bridge.poi_add(cell.x, cell.y, kinds[0], "Grab")
	_check("setup: a pin placed", idx >= 0, str(idx))
	if idx < 0:
		return
	_app.viewport.refresh_annotations()
	await _frames(8)
	# press where the overlay's own pick finds the pin (its footprint stands above the tip)
	var tip: Vector2 = _ov.poi_tip(idx)
	var local := Vector2(-1, -1)
	for dy in range(0, -60, -2):
		if int(_ov.poi_at(tip + Vector2(0, dy))) == idx:
			local = tip + Vector2(0, dy - 4)
			if int(_ov.poi_at(local)) != idx:
				local = tip + Vector2(0, dy)
			break
	_check("setup: the pin is pickable on screen", local.x >= 0.0, str(tip))
	if local.x < 0.0:
		return
	var p0: Vector2 = _ov.get_global_transform_with_canvas() * local
	await _shot("pin_0_before")
	var x0 := float(_bridge.poi_get(idx)["x"])
	var cam0 := _cam()
	await _drag(p0, p0 + Vector2(70.0, 30.0))
	var x1 := float(_bridge.poi_get(idx)["x"])
	_check("P1 a drag on a placed pin moves it", absf(x1 - x0) > 1.0, "%f -> %f" % [x0, x1])
	_check("P1b ... and the map did not pan", _cam().distance_to(cam0) < 1.0, str(_cam() - cam0))
	await _shot("pin_1_moved")
	if not _touch:
		_app.arm_tool("inspect")
		return
	var bare := _spot(0.6, 0.2)
	cam0 = _cam()
	var n0: int = _bridge.poi_list().size()
	await _drag(bare, bare + Vector2(-80.0, 20.0))
	_check("P2 a drag on bare map pans with the Pins tool", _cam().distance_to(cam0) > 20.0, str(_cam() - cam0))
	_check("P2b ... and moves no pin", absf(float(_bridge.poi_get(idx)["x"]) - x1) < 0.01)
	_check("P2c ... and drops none", _bridge.poi_list().size() == n0, "%d -> %d" % [n0, _bridge.poi_list().size()])
	_app.arm_tool("inspect")
	await _frames(4)


## Row 2, the map: one pan gesture through `Input.parse_input_event` moves the camera by its delta once.
func _pan_gesture_leg() -> void:
	_ctx.log("== pan gesture ==")
	var vp = _app.viewport
	var pivot: Vector2 = vp.global_position + vp.size * 0.5
	for rep in 2:
		var cam0 := _cam()
		var ev := InputEventPanGesture.new()
		ev.position = pivot
		ev.delta = Vector2(30.0, 0.0)
		Input.parse_input_event(ev)
		await _ctx.wait(0.4)
		var moved := cam0.x - _cam().x
		_check("G%d one pan gesture of 30 px moves the camera 30 px, once" % (rep + 1), absf(moved - 30.0) < 0.5,
			"moved %.2f (twice would be 60)" % moved)
	# positive control: two different pans in one frame both apply (10 + 20)
	var c0 := _cam()
	for d in [10.0, 20.0]:
		var e2 := InputEventPanGesture.new()
		e2.position = pivot
		e2.delta = Vector2(d, 0.0)
		_vp.push_input(e2)
	await _ctx.wait(0.4)
	_check("G3 two different pans in one frame both apply", absf((c0.x - _cam().x) - 30.0) < 0.5, "moved %.2f vs 30" % (c0.x - _cam().x))


## Row 2, the City Viewer: one pinch through `Input.parse_input_event` zooms the plan by its factor once.
func _city_pinch_leg() -> void:
	_ctx.log("== city viewer pinch ==")
	var ss: Array = _bridge.settlements()
	var k := -1
	for i in ss.size():
		if String((ss[i] as Dictionary).get("type", "")) in ["city", "town"]:
			k = i
			break
	if k < 0 and not ss.is_empty():
		k = 0
	_check("setup: a settlement to open", k >= 0)
	if k < 0:
		return
	_app.open_city_viewer(k)
	await _ctx.wait(2.0)
	var cv = _app.city_viewer_window
	_check("setup: the City Viewer is open", cv != null and cv.visible)
	if cv == null:
		return
	var canvas: Control = cv._canvas
	await _shot("city_0_open")
	var centre: Vector2 = DriveCtx.rect_of(canvas).get_center()
	for rep in 2:
		var z0: float = cv._zoom
		var ev := InputEventMagnifyGesture.new()
		ev.position = centre
		ev.factor = 1.25
		Input.parse_input_event(ev)
		await _ctx.wait(0.5)
		var ratio: float = cv._zoom / z0
		_check("C%d one pinch of 1.25 zooms the City Viewer x1.25, once" % (rep + 1), absf(ratio - 1.25) < 0.02,
			"ratio %.4f (twice would be 1.5625), zoom %.4f -> %.4f" % [ratio, z0, cv._zoom])
	await _shot("city_1_pinched")
	var zb: float = cv._zoom
	for f in [1.1, 1.2]:
		var e2 := InputEventMagnifyGesture.new()
		e2.position = centre
		e2.factor = f
		_vp.push_input(e2)
	await _ctx.wait(0.5)
	_check("C3 two different pinches in one frame both apply", absf(cv._zoom / zb - 1.32) < 0.03, "ratio %.4f vs 1.32" % (cv._zoom / zb))
	cv.hide()
	await _frames(6)


## Row 3 (phone): a planner stop press shows the undo chip.
func _chip_leg() -> void:
	_ctx.log("== undo chip ==")
	var chip: Button = _app.get("_phone_undo_chip")
	_check("setup: the phone undo chip exists", chip != null)
	if chip == null:
		return
	_bridge.clear_undo()
	_app._refresh_phone_undo_chip()
	await _frames(4)
	_check("setup: nothing to undo, so no chip", not chip.visible and not bool(_app.can_undo_any()),
		"chip %s can_undo_any %s" % [str(chip.visible), str(_app.can_undo_any())])
	var ss: Array = _bridge.settlements()
	_check("setup: the world has settlements", not ss.is_empty())
	if ss.is_empty():
		return
	_app.select("settlement", 0)
	await _ctx.wait(1.0)
	# the Routes module's button, built for the selection (`context_modules.gd::build_routes`)
	var btn: Button = null
	for n in _app.find_children("ModulePlanFromHere", "Button", true, false):
		if (n as Button).is_visible_in_tree():
			btn = n
	var built_here := false
	var box: VBoxContainer = null
	if btn == null:
		# The phone sheet's Context tab is a separate route; set-up only: the module the tab draws, built into a box on
		# the shell, so the press under test is the module's own button and its own callable.
		box = VBoxContainer.new()
		box.position = Vector2(20, 120)
		box.size = Vector2(380, 400)
		_app.add_child(box)
		_app.right_dock_ctrl.build_module_into(box, "routes", _app.selection)
		await _frames(4)
		for n in box.find_children("ModulePlanFromHere", "Button", true, false):
			btn = n
		built_here = true
	_check("setup: the stop press 'Plan a journey from here' is reachable and enabled", btn != null and not btn.disabled,
		"found %s built_here %s" % [str(btn != null), str(built_here)])
	if btn == null or btn.disabled:
		return
	btn.pressed.emit()
	await _ctx.wait(1.0)
	_check("U1 the press made a stop step", bool(_app.journey_planner_view.stops_can_undo()))
	_check("U2 ... and the phone undo chip shows", chip.visible, "chip.visible %s" % str(chip.visible))
	if box != null:
		box.queue_free()
	# back to the map, where the chip lives (the planner is a swap over it on the phone)
	_app.select_domain("cartography")
	_app._pick_phone_tab("map")
	_app.set_phone_detent("peek")
	await _ctx.wait(1.0)
	_check("U2b ... and is on screen once the map is back", chip.is_visible_in_tree(), "in tree %s" % str(chip.is_visible_in_tree()))
	await _shot("chip_after_stop")
	_app.journey_planner_view.stops_undo()
	await _frames(4)
	_check("U3 undoing the step hides the chip again", not chip.visible, "chip.visible %s" % str(chip.visible))
	_app.clear_selection()
	await _ctx.wait(0.5)
