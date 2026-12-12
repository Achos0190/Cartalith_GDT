extends RefCounted
## OUTSTANDING_WORK row of 2026-11-29 ("the context card's Move row probably leaves the Context panel calling the moved
## icon deleted"), driven on the real shell with real input. An icon is placed and selected, so the Context panel shows
## its Icon page; the page's own Move row (`GlobalTools._icon_rows`, the same callable the context card carries) is
## pressed with a real click and the destination is a real click on the map (`GlobalTools._move_click`). The panel must
## still show the moved icon: `RightDock._live_icon` compares the icon's x/y with the row it captured at the click, so a
## move that does not re-select leaves it calling the icon deleted. Every check is a literal against engine state.
## Env: `TG_SHOTS=<dir>` frames, `TG_PACK=<abs path>` the fixture asset pack (`crates/cartalith-assets/tests/fixtures/reference_pack.zip`,
## which `fennara_drive.py --shell` sets when it is not exported).
## Mutant: `tools/icon_move_mutant.py` (reverts the re-select in `_move_click`).
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/icon_move_drive.gd --dll DLL --out DIR`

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
	await _frames(20)


## True when any visible Label under `n` says the icon is gone (the stale page's note).
func _stale_note(n: Node) -> bool:
	if n is Label and (n as Label).is_visible_in_tree() and (n as Label).text.contains("no longer in the icon list"):
		return true
	for c in n.get_children():
		if _stale_note(c):
			return true
	return false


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
	_app.select_domain("cartography")
	if DccTheme.is_phone():
		_app._pick_phone_tab("map")
		_app.set_phone_detent("peek")
	await _ctx.wait(1.0)
	_app.viewport.reset_view()
	await _frames(6)
	var pack := OS.get_environment("TG_PACK")
	_check("setup: the fixture asset pack loaded", pack != "" and bool(_bridge.world_gen.load_asset_pack(pack)), pack)
	_app.arm_tool("icon")
	await _frames(6)
	_check("setup: an icon is armed in the engine", _bridge.icon_arm("feature", 0, 1.0, 0.0, 0.0))
	var cell := _cell_at(_spot(0.25, 0.3))
	_check("setup: the spot is on the plate", cell.x >= 0.0, str(cell))
	var idx: int = _bridge.icon_place(cell.x, cell.y)
	_check("setup: an icon placed", idx >= 0, str(idx))
	if idx < 0:
		return
	_bridge.icon_deselect()
	_app.arm_tool("inspect")
	_app.viewport.refresh_annotations()
	await _frames(6)
	var x0 := float(_bridge.icon_get(idx)["x"])
	_app.select("icon", idx)   # the Context panel's Icon page, as a click on the icon opens it
	await _frames(10)
	var rd = _app.right_dock_ctrl
	_check("M0 the Context panel shows the icon before the move", int(rd._icon_index) == idx and not (rd._live_icon() as Dictionary).is_empty())
	if DccTheme.is_phone():
		_app.set_phone_detent("full")   # the sheet's Context tab, so the Move row is on screen
		await _ctx.wait(0.8)
	await _shot("move_0_before")
	var mv := {}
	for e in DriveCtx.dump_ui(_ctx, "Move icon"):
		if bool(e.get("enabled", true)):
			mv = e
			break
	_check("M1 the Icon page offers a Move row", not mv.is_empty())
	if mv.is_empty():
		return
	await DriveCtx.click(_ctx, _entry_centre(mv))
	await _frames(6)
	_check("M2 the Move tool is armed", _app.armed_tool == "move_element", str(_app.armed_tool))
	if DccTheme.is_phone():
		# the sheet still covers the map: a user closes it with its X (top right) before tapping the destination
		var x_btn := {}
		var sz: Vector2 = _vp.get_visible_rect().size
		for e in DriveCtx.dump_ui(_ctx, ""):
			var r: Array = e["rect"]
			if str(e["class"]).contains("Button") and r[0] > sz.x * 0.8 and r[1] < sz.y * 0.1:
				x_btn = e
		_check("setup: the sheet's close button found", not x_btn.is_empty())
		if not x_btn.is_empty():
			await DriveCtx.click(_ctx, _entry_centre(x_btn))
		await _ctx.wait(0.8)
		_app.set_phone_detent("peek")   # as `touch_grab_drive.gd::_drag`: the user lowers the map's sheet before tapping
		await _ctx.wait(0.8)
	var dest := _spot(0.6, 0.25)
	_check("setup: the destination is on the plate", _cell_at(dest).x >= 0.0)
	await _dn(dest)
	await _frames(6)
	# the press alone has run the Move tool's click handler; the release that follows is an Inspect click on the moved
	# icon and re-selects it, which would hide the stale page (a real click is both, so both states are reported)
	_ctx.log("after the press: panel icon x %s, engine icon x %s, tool %s" % [str(rd._icon_data.get("x")),
		str(_bridge.icon_get(idx)["x"]), _app.armed_tool])
	var after_press := _touch or not (rd._live_icon() as Dictionary).is_empty()   # a finger's tap acts on the release
	await _up(dest)
	await _frames(8)
	var x1 := float(_bridge.icon_get(idx)["x"])
	_check("M3 a click on the map moved the icon", absf(x1 - x0) > 1.0, "%f -> %f" % [x0, x1])
	_check("M4 the Context panel still reads the moved icon (not 'no longer in the icon list')",
		after_press and not (rd._live_icon() as Dictionary).is_empty() and int(rd._icon_index) == idx)
	_check("M5 ... and no visible note says the icon is gone", not _stale_note(rd))
	await _shot("move_1_after")
	_ctx.log("icon move drive (%s): %d failure(s)" % [_form, _fails])
