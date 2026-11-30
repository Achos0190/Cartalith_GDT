extends RefCounted
## Phone scaling leftover (c) of the 2026-11-30 audit (`OUTSTANDING_WORK.md`, Ruling IN's list): in CIVIL, with the timeline row up, the
## bottom nav sat 49 px below a 2 340 px screen (its four buttons at y 2 221-2 389). Run in the SubViewport host at a handset's real pixels
## (`python vp_drive.py res://tools/phone_nav_drive.gd ... 1080x2340 2.8125`, `tools/drive_vp_host.tscn`) and in the real 450 x 975 window
## (`fennara_drive.py --shell phone`). It selects each domain, with the timeline row on screen, and checks the nav's bottom edge, the
## timeline bar's and every child of the shell's column against the screen; it prints each child's rect and minimum so a failure names
## the one that does not fit. Reads only.
var _fails := 0
var _ctx


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(app: Node, n: int) -> void:
	for _i in n:
		await app.get_tree().process_frame


func _dump(app: Node, col: Control) -> void:
	for c in col.get_children():
		if c is Control:
			var r := DriveCtx.rect_of(c as Control)
			_ctx.log("   child %-28s y %7.1f..%7.1f h %6.1f min_h %6.1f visible %s" % [str(c.name), r.position.y, r.end.y, r.size.y,
				(c as Control).get_combined_minimum_size().y, str((c as Control).visible)])


func run(ctx) -> void:
	_ctx = ctx
	var app = ctx.get_scene_root()
	var vp: Viewport = app.get_viewport()
	var scr := vp.get_visible_rect().size
	var nw := DriveCtx.dump_ui(ctx, "+ NEW WORLD")
	if not nw.is_empty():
		var r: Array = nw[0]["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(1.0)
		var cn := DriveCtx.dump_ui(ctx, "CANCEL")
		if not cn.is_empty():
			var c: Array = cn[0]["rect"]
			await DriveCtx.click(ctx, Vector2(c[0] + c[2] / 2.0, c[1] + c[3] / 2.0))
	await ctx.wait(1.0)
	var nav: Control = app.get("_phone_menu_bar")
	var tl: Control = app.get("timeline_bar")
	_check("setup: the phone nav and the timeline bar exist", nav != null and tl != null)
	if nav == null or tl == null:
		return
	ctx.log("screen %s, phone scale %.3f" % [str(scr), DccTheme.phone_scale()])
	## (domain, detent): the timeline bar appears with CIVIL, so the sheet must be re-seated at each detent the audit found it overflowing at
	## (`full`, set while a domain without the bar was up) and at the other two.
	for step in [["world", "full"], ["civilization", "full"], ["civilization", "half"], ["cartography", "full"], ["civilization", "peek"], ["world", "half"], ["civilization", "half"]]:
		var dom: String = step[0]
		app.select_domain(dom)
		app.set_phone_detent(String(step[1]))
		await ctx.wait(1.0)
		await _frames(app, 6)
		dom = "%s/%s" % [dom, step[1]]
		var nr := DriveCtx.rect_of(nav)
		var tr := DriveCtx.rect_of(tl)
		ctx.log("%s: nav y %.1f..%.1f, timeline bar y %.1f..%.1f (visible %s), sheet %s" % [dom, nr.position.y, nr.end.y, tr.position.y, tr.end.y,
			str(tl.visible), str(app.phone_detent())])
		_dump(app, nav.get_parent().get_parent() as Control)
		_check("%s: the bottom nav ends on the screen" % dom, nr.end.y <= scr.y + 1.0, "ends at %.1f of %.1f" % [nr.end.y, scr.y])
		var gi: Control = app.get("_phone_gesture_inset")
		_check("%s: and so does the gesture inset under it (the column's last child)" % dom, gi == null or DriveCtx.rect_of(gi).end.y <= scr.y + 1.0,
			"" if gi == null else "ends at %.1f of %.1f" % [DriveCtx.rect_of(gi).end.y, scr.y])
		_check("%s: the timeline row ends above the nav" % dom, not tl.visible or tr.end.y <= nr.position.y + 1.0, "%.1f vs nav top %.1f" % [tr.end.y, nr.position.y])
	await _fan(app, vp, scr)
	ctx.log("PHONE NAV %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))


## Touch events the way a finger makes them: a ScreenTouch plus the emulated mouse button (what the label and town drives push).
func _touch(vp: Viewport, p: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = p
	vp.push_input(t)
	var m := InputEventMouseButton.new()
	m.device = InputEvent.DEVICE_ID_EMULATION
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = down
	m.position = p
	m.global_position = p
	m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	vp.push_input(m)


func _drag_to(vp: Viewport, p: Vector2, from: Vector2) -> void:
	var d := InputEventScreenDrag.new()
	d.index = 0
	d.position = p
	d.relative = p - from
	vp.push_input(d)
	var m := InputEventMouseMotion.new()
	m.device = InputEvent.DEVICE_ID_EMULATION
	m.position = p
	m.global_position = p
	m.relative = p - from
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	vp.push_input(m)


## The tool fan (phone audit leftover (e)): with a tool armed the chip is on screen; a finger pressed on it and slid up opens the half fan,
## and every slot circle it draws (the 8 compass slots at `ToolFan.FAN`'s angles and radii, `SLOT_D` across) lies inside the screen.
## A slot's position is computed from the fan's own centre and the constants; nothing is asserted against the fan's own bounds method.
func _fan(app: Node, vp: Viewport, scr: Vector2) -> void:
	app.select_domain("cartography")
	await _ctx.wait(0.6)
	app.arm_tool("label")
	await _ctx.wait(0.8)
	var fan = app.get("_tool_fan")
	_check("fan: the tool fan exists and the Label tool is armed", fan != null and str(app.armed_tool) == "label", str(app.armed_tool))
	if fan == null:
		return
	var pr: Rect2 = fan.pill_global_rect()
	_ctx.log("   pill %s" % str(pr))
	_check("fan: the chip is on screen and tap-sized", pr.size.x > 0.0 and Rect2(Vector2.ZERO, scr).encloses(pr) and pr.size.y >= 44.0 * DccTheme.phone_scale() - 1.0, str(pr))
	var a := pr.get_center()
	_touch(vp, a, true)
	await _frames(app, 3)
	var cur := a
	for k in range(1, 9):
		var nxt := a - Vector2(0.0, 18.0 * DccTheme.phone_scale() * k)
		_drag_to(vp, nxt, cur)
		cur = nxt
		await _frames(app, 2)
	await _frames(app, 6)
	_check("fan: a press and slide up opens it", bool(fan.is_open()), str(fan.debug_state()))
	if bool(fan.is_open()):
		var s: float = DccTheme.phone_scale()
		var c: Vector2 = fan._fan_center
		var worst := 0.0
		for e in fan.FAN:
			var ang := deg_to_rad(float(e[1]))
			var pos := c + Vector2(cos(ang), -sin(ang)) * float(e[2]) * s
			var r: float = fan.SLOT_D * 0.5 * s
			worst = maxf(worst, maxf(maxf(-(pos.x - r), pos.x + r - scr.x), maxf(-(pos.y - r), pos.y + r - scr.y)))
		_ctx.log("   fan centre %s, scale %.3f, worst slot overshoot %.1f px" % [str(c), s, worst])
		_check("fan: every slot circle is inside the screen", worst <= 1.0, "%.1f px past an edge" % worst)
		## The slot labels are drawn text (no Control to measure), at `_Overlay._fs(FS_MICRO)`: 8 units is the audit's floor
		## (`phscale_audit_drive.gd` FONT_FLOOR_UNITS, halfway between an unscaled 9 px at a unit of 2.6 and the smallest scaled one).
		var lbl: int = fan._overlay._fs(DccTheme.FS_MICRO)
		_check("fan: its slot labels are at least 8 units tall", float(lbl) / s >= 8.0, "%d px at a unit of %.2f = %.1f units" % [lbl, s, float(lbl) / s])
		var img: Image = await _ctx.frame(4096)
		if img != null and OS.get_environment("NAV_SHOTS") != "":
			DirAccess.make_dir_recursive_absolute(OS.get_environment("NAV_SHOTS"))
			img.save_png("%s/fan_open.png" % OS.get_environment("NAV_SHOTS"))
	_touch(vp, cur, false)
	await _ctx.wait(0.4)
