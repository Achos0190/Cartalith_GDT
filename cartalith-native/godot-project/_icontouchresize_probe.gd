extends Node
## Proof for the OUTSTANDING_WORK row "Icon and pin touch drags" (2026-12-01), the icon half: on a touch form the selected
## icon's resize handle lies inside the icon's own pick box (`icon_handle` puts its centre 0.91 of the box's half-side out
## along each axis), so `CartographyWorkspace._on_icon_click` handed every press there to the MOVE and a finger could
## resize an icon only from the rim of the handle circle. The fix splits the overlap on touch at the midline between the
## icon's centre and the handle point: nearer the handle resizes, nearer the centre moves; the mouse keeps the
## reference's handle-first order.
##
## With real pointer input (a `ScreenTouch` plus the emulated mouse, `device = DEVICE_ID_EMULATION`, as a finger is
## delivered; a plain mouse on the desktop) the probe places one icon, selects it, zooms in until it is finger-sized and:
##   H0  control: the handle point IS inside the icon's pick box (`icon_pick_all`), the geometry that made the defect;
##   H1  a drag that starts ON the handle point scales the icon (> 1.5x), moves it nowhere and pans nothing;
##   H2  (touch only) a drag that starts on the icon's centre moves it (scale unchanged): the 2026-11-29 move stays;
##   H3  (desktop) the same handle drag resizes, and an unselected icon is moved by a press on its centre.
## Every threshold is a literal. Frames: `--shots <dir>` (before, after the resize, after the move).
##
## Windowed, scratch APPDATA and `CARTALITH_CONFIG_PATH`:
##   godot --path . --resolution 1600x900 _icontouchresize_probe.tscn -- --form desktop --vp 1600x900 --pack <reference_pack.zip>
##   godot --path . --resolution 1280x800 _icontouchresize_probe.tscn -- --form tablet --vp 1280x800 --force-touch --pack <zip>
##   godot --path . --resolution 393x852 _icontouchresize_probe.tscn -- --form phone --vp 393x852 --density 1.0 --force-touch --pack <zip>
##   godot --path . --resolution 393x852 _icontouchresize_probe.tscn -- --form phone --vp 1080x2340 --density 2.8125 --force-touch --pack <zip>
## Arguments read here: `--form`, `--vp WxH`, `--shots`, `--pack`; the shell reads `--density` and `--force-touch`. Anything
## else aborts with exit 2. Result `RESULT: PASS|FAIL (<n> failed, <m> checks)`; exit 0 pass, 1 fail, 2 bad argument or the
## shell booted as another form. Mutant (python, exact literal): `on_body = press.distance_to(` -> `on_body = true or
## press.distance_to(` in `_on_icon_click` (the box always wins) must turn H1 red on the touch forms.

var _fails := 0
var _checks := 0
var _vp: SubViewport
var _app: Node
var _bridge
var _ov
var _shots := ""
var _form_name := ""
var _touch := false

func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("%s %s" % ["ok:  " if cond else "FAIL:", what])

func _frames(n: int) -> void:
	for k in n:
		await get_tree().process_frame

func _arg(name: String, dflt: String) -> String:
	var args := OS.get_cmdline_user_args()
	var k := args.find(name)
	return String(args[k + 1]) if k >= 0 and k + 1 < args.size() else dflt

func _shot(tag: String) -> void:
	if _shots == "":
		return
	await _frames(3)
	DirAccess.make_dir_recursive_absolute(_shots)
	_vp.get_texture().get_image().save_png("%s/%s_%s.png" % [_shots, _form_name, tag])

func _ready() -> void:
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--force-touch":
			i += 1
		elif a in ["--vp", "--density", "--shots", "--form", "--pack", "--order"]:
			i += 2
		else:
			print("ABORT: unknown argument ", a)
			get_tree().quit(2)
			return
	var parts := _arg("--vp", "").split("x")
	_form_name = _arg("--form", "")
	if parts.size() != 2 or not (_form_name in ["desktop", "tablet", "phone"]) or _arg("--pack", "") == "":
		print("ABORT: needs --vp WxH, --form desktop|tablet|phone and --pack <zip>")
		get_tree().quit(2)
		return
	_shots = _arg("--shots", "")
	_touch = _form_name != "desktop"
	var code := await _run(int(parts[0]), int(parts[1]))
	if code == 2:
		get_tree().quit(2)
		return
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)

# ---- pointer: a finger is a ScreenTouch/ScreenDrag plus the emulated mouse; the desktop is a plain mouse ------------

func _mouse_btn(p: Vector2, pressed: bool) -> void:
	var m := InputEventMouseButton.new()
	m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = pressed
	m.position = p
	m.global_position = p
	if pressed:
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)

func _dn(p: Vector2) -> void:
	## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
	_mouse_btn(p, true)
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		_vp.push_input(t)
	await _frames(2)

func _mv(p: Vector2, from: Vector2) -> void:
	var m := InputEventMouseMotion.new()
	m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
	m.position = p
	m.global_position = p
	m.relative = p - from
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		_vp.push_input(d)
	await _frames(2)

func _up(p: Vector2) -> void:
	_mouse_btn(p, false)
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		_vp.push_input(t)
	await _frames(4)

func _drag(a: Vector2, b: Vector2) -> void:
	if _form_name == "phone" and _app.phone_detent() != "peek":
		_app.set_phone_detent("peek")   ## a tap that selected something raised the sheet over the map
		await get_tree().create_timer(0.8).timeout
	if not _touch:
		var hv := InputEventMouseMotion.new()
		hv.position = a
		hv.global_position = a
		_vp.push_input(hv)
		await _frames(2)
	await _dn(a)
	var cur := a
	for s in 8:
		var nxt := a.lerp(b, float(s + 1) / 8.0)
		await _mv(nxt, cur)
		cur = nxt
	await _up(b)
	await _frames(4)

func _screen(cell: Vector2) -> Vector2:
	return _ov.get_global_transform_with_canvas() * _ov._cell_to_screen(cell, _ov._displayed_rect())

func _cell_at(screen: Vector2) -> Vector2:
	var loc: Vector2 = _ov.get_global_transform_with_canvas().affine_inverse() * screen
	var rect: Rect2 = _ov._displayed_rect()
	var g: Dictionary = _ov._grid_point(loc, rect, _ov._interior_rect(rect))
	return Vector2(float(g["gx"]), float(g["gy"])) if bool(g["valid"]) else Vector2(-1, -1)

func _cam() -> Vector2:
	return _app.viewport._camera.position

# ---- the run -----------------------------------------------------------------------------------------------------

func _run(vw: int, vh: int) -> int:
	DisplayServer.window_set_size(Vector2i(mini(vw, 1600), mini(vh, 1000)))
	Input.emulate_touch_from_mouse = _touch
	_vp = SubViewport.new()
	_vp.size = Vector2i(vw, vh)
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	_app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(_app)
	await get_tree().create_timer(1.6).timeout
	if "open_project_dialog" in _app and _app.open_project_dialog != null:
		_app.open_project_dialog.hide()
	if "phone_project_picker" in _app and _app.phone_project_picker != null:
		_app.phone_project_picker.hide()
	await _frames(6)
	var is_phone := DccTheme.is_phone()
	var is_tablet := DccTheme.is_tablet()
	var form_ok := (_form_name == "phone" and is_phone) or (_form_name == "tablet" and is_tablet and not is_phone) \
		or (_form_name == "desktop" and not is_phone and not is_tablet)
	_ok(form_ok, "boots as the %s form (phone=%s tablet=%s)" % [_form_name, is_phone, is_tablet])
	if not form_ok:
		return 2
	_bridge = _app.bridge
	_app._run_pipeline()
	var waited := 0
	while _bridge.generating and waited < 3600:
		await get_tree().process_frame
		waited += 1
	await _frames(8)
	_ok(_bridge.has_world, "a world generated (%d frames)" % waited)
	if not _bridge.has_world:
		return 1
	_app.select_domain("cartography")
	if is_phone:
		_app._pick_phone_tab("map")
		_app.set_phone_detent("peek")
	await get_tree().create_timer(1.0).timeout
	_app.viewport.reset_view()
	await _frames(6)
	_ov = _app.viewport.overlay
	await _icon_leg()
	return 0

## Places a fresh selected icon at the map centre, zooms in until it is finger-sized and returns its facts, or `{}`.
func _fresh_icon() -> Dictionary:
	_bridge.icon_clear_all()
	## The resize leg's press selected its icon and the phone opened the right sheet over the map; a user closes it
	## before the next gesture (a press on the sheet is not a press on the map). A no-op off the phone.
	_app.phone_hide_right_sheet()
	await get_tree().create_timer(0.6).timeout
	_app.viewport.reset_view()
	await _frames(4)
	var rect: Rect2 = (_app.viewport as Control).get_global_rect()
	var cell := _cell_at(rect.get_center())
	var idx: int = _bridge.icon_place(cell.x, cell.y)
	_ok(idx >= 0, "setup: an icon placed (%d at %s)" % [idx, str(cell)])
	if idx < 0:
		return {}
	_ok(_bridge.icon_hit_test(cell.x + 0.5, cell.y + 0.5) == idx, "setup: the icon is selected")
	## Zoom in about the view centre until the icon is finger-sized.
	for z in 3:
		_app.viewport.zoom_step(1.5)
		await _frames(3)
	_app.viewport.refresh_annotations()
	await _frames(6)
	var ic: Dictionary = _bridge.icon_get(idx)
	var c := Vector2(float(ic["x"]) + 0.5, float(ic["y"]) + 0.5)
	var h: Dictionary = _bridge.icon_handles(idx, _app.viewport.zoom()).get("resize", {})
	_ok(not h.is_empty(), "setup: the selected icon has a resize handle")
	if h.is_empty():
		return {}
	var hp := Vector2(float(h["x"]), float(h["y"]))
	var cs := _screen(c)
	var hs := _screen(hp)
	print("     zoom %.2f, icon %s -> screen %s, handle %s -> screen %s (r %.2f cells), view %s" % [_app.viewport.zoom(), c, cs, hp, hs, float(h["r"]), rect])
	_ok(rect.has_point(cs) and rect.has_point(hs), "setup: icon and handle are both on the map view")
	_ok(cs.distance_to(hs) >= 4.0, "setup: the handle point is at least 4 px from the icon centre on screen (%.1f)" % cs.distance_to(hs))
	return {"idx": idx, "ic": ic, "c": c, "hp": hp, "cs": cs, "hs": hs}

func _icon_leg() -> void:
	var pack := _arg("--pack", "")
	_ok(bool(_bridge.load_asset_pack(pack)), "setup: the fixture asset pack loaded (%s)" % pack)
	_app.arm_tool("icon")
	await _frames(6)
	_ok(_app.armed_tool == "icon", "setup: the Icon tool is armed")
	_ok(_bridge.icon_arm("feature", 0, 1.0, 0.0, 0.0), "setup: an icon is armed in the engine")
	for leg in _arg("--order", "resize,move").split(","):
		if leg == "resize":
			await _leg_resize()
		else:
			await _leg_move()

func _leg_resize() -> void:
	var f := await _fresh_icon()
	if f.is_empty():
		return
	var idx: int = f["idx"]
	var ic: Dictionary = f["ic"]
	var c: Vector2 = f["c"]
	var hp: Vector2 = f["hp"]
	var cs: Vector2 = f["cs"]
	var hs: Vector2 = f["hs"]
	_ok(_bridge.icon_pick_all(hp.x, hp.y).has(idx), "H0 control: the handle point lies inside the icon's own pick box")
	await _shot("0_before")
	var scale0 := float(ic["scale"])
	var cam0 := _cam()
	## H1: a drag that starts on the handle point and runs outward along the centre-to-handle ray. 70 screen px: past the
	## map's 28 px touch slop (`MapOverlay._TOUCH_SLOP`), under which the press is withheld and no drag begins; a shorter
	## drag is a tap on every form whose handle sits a few px from the centre.
	await _drag(hs, hs + (hs - cs).normalized() * 70.0)
	var ic1: Dictionary = _bridge.icon_get(idx)
	_ok(float(ic1["scale"]) > scale0 * 1.5, "H1 a drag from the handle point scales the icon (%.2f -> %.2f)" % [scale0, float(ic1["scale"])])
	_ok(absf(float(ic1["x"]) - float(ic["x"])) < 0.01 and absf(float(ic1["y"]) - float(ic["y"])) < 0.01,
		"H1b ... and moves it nowhere (%s,%s)" % [ic1["x"], ic1["y"]])
	_ok(_cam().distance_to(cam0) < 1.0, "H1c ... and pans nothing (%s)" % str(_cam() - cam0))
	await _shot("1_resized")
	_app.undo_last()
	await _frames(6)
	_ok(_bridge.icon_list().size() == 1 and absf(float(_bridge.icon_get(idx)["scale"]) - scale0) < 0.01, "H1d one Undo puts the scale back")

func _leg_move() -> void:
	var f := await _fresh_icon()
	if f.is_empty():
		return
	var idx: int = f["idx"]
	var ic: Dictionary = f["ic"]
	var cs: Vector2 = f["cs"]
	var x0 := float(ic["x"])
	var y0 := float(ic["y"])
	var cam0 := _cam()
	if _touch:
		## H2: the icon's centre still moves it (the 2026-11-29 rule), scale untouched.
		await _drag(cs, cs + Vector2(50.0, 30.0))
		var ic2: Dictionary = _bridge.icon_get(idx)
		_ok(Vector2(float(ic2["x"]) - x0, float(ic2["y"]) - y0).length() > 0.5,
			"H2 a drag from the icon's centre moves it (%.2f,%.2f -> %.2f,%.2f)" % [x0, y0, float(ic2["x"]), float(ic2["y"])])
		_ok(absf(float(ic2["scale"]) - float(ic["scale"])) < 0.01, "H2b ... without scaling it")
		_ok(_cam().distance_to(cam0) < 1.0, "H2c ... and pans nothing (%s)" % str(_cam() - cam0))
	else:
		## H3: an unselected icon is moved by a press on its centre (the mouse keeps handle-first, so deselect first).
		_bridge.icon_deselect()
		await _frames(2)
		await _drag(cs, cs + Vector2(60.0, 30.0))
		_ok(absf(float(_bridge.icon_get(idx)["x"]) - x0) > 0.5, "H3 a mouse drag on an unselected icon moves it")
	await _shot("2_moved")
