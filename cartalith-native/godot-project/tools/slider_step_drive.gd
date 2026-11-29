extends RefCounted
## Ruling IC item 5 probe: phone `DccWidgets.slider()` rows carry `-`/`+` fine-adjust buttons (and no other form does).
## Run: `fennara_drive.py GODOT --shell phone|desktop res://tools/slider_step_drive.gd --dll DLL --root ROOT --out DIR`
## (phone is 450x975, --force-touch, --density 1.094). Real clicks on the buttons; asserts literals, not constants.
## Protects: one press = one `step`; clamp at max; each press ends the gesture (on_release) so undo steps once; the
## button rect is >= 44 dp (48.1 px at 1.094) and inside the window; the REAL Adjustments panel's `+` pushes one look-history
## entry and `app.look_undo()` puts the slider's value back; desktop/tablet rows carry no step buttons.
## Mutants that must turn it red: `tools/slider_step_mutant.py`.
## Stand-in undo (synthetic row only): the same begin-snapshot / commit-on-release contract `adjust_panel.gd` gives look history.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find_btn(host: Node, glyph: String, nth: int) -> Button:
	var hits: Array = []
	var stack: Array = [host]
	while not stack.is_empty():
		var n: Node = stack.pop_front()
		if n is Button and (n as Button).text == glyph and n.has_meta("slider_step_button"):
			hits.append(n)
		for c in n.get_children():
			stack.append(c)
	return hits[nth] if nth < hits.size() else null


func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var phone: bool = DccTheme.is_phone()
	# past the worlds list (phone) or the welcome card (desktop)
	for _i in 40:
		var e := DriveCtx.dump_ui(ctx, "+ NEW WORLD" if phone else "Continue without a world")
		if not e.is_empty():
			var r: Array = e[0]["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			break
		await ctx.wait(0.25)
	await ctx.wait(0.5)
	if phone:
		for e in DriveCtx.dump_ui(ctx, "CANCEL"):
			var r2: Array = e["rect"]
			await DriveCtx.click(ctx, Vector2(r2[0] + r2[2] / 2.0, r2[1] + r2[3] / 2.0))
			break
		await ctx.wait(0.5)
	ctx.log("form phone=%s" % str(phone))
	## The shell may be generating its boot world (a busy overlay dims everything): wait it out so the frame shows the row.
	var app0: Node = root
	if not app0.has_method("select_domain"):
		app0 = root.find_child("App", true, false)
	var tw := Time.get_ticks_msec()
	while app0 != null and bool(app0.bridge.generating) and Time.get_ticks_msec() - tw < 120000:
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	var panel := PanelContainer.new()
	panel.set_anchors_and_offsets_preset(Control.PRESET_TOP_WIDE)
	root.add_child(panel)
	panel.position = Vector2(10.0, 120.0)
	panel.size = Vector2(root.get_viewport().get_visible_rect().size.x - 20.0, 0.0)
	var col := VBoxContainer.new()
	panel.add_child(col)
	var value := [0.5]
	var releases := [0]
	var undo: Array = []
	var before := [0.5]
	var made := DccWidgets.slider(col, "Test amount", 0.0, 1.0, 0.05, 0.5, "",
		func(v: float):
			value[0] = v,
		"probe",
		func():
			releases[0] += 1
			undo.append(before[0])
			before[0] = value[0])
	var s: HSlider = made["slider"]
	var made2 := DccWidgets.slider(col, "Edge amount", 0.0, 1.0, 0.05, 1.0, "", func(_v: float): pass)
	await ctx.wait(0.5)
	if not phone:
		_check(ctx, "desktop/tablet row carries NO step buttons (phone only)",
			_find_btn(col, "+", 0) == null and _find_btn(col, "−", 0) == null)
		panel.queue_free()
		ctx.log("RESULT fails=%d" % _fails)
		return
	var plus := _find_btn(col, "+", 0)
	var minus := _find_btn(col, "−", 0)
	_check(ctx, "row has a + and a - button", plus != null and minus != null)
	if plus == null or minus == null:
		ctx.log("RESULT fails=%d" % _fails)
		return
	var rowc: Control = made["row"]
	ctx.log("row min %s size %s panel %s; label min %s readout min %s track min %s sep %s" % [rowc.get_combined_minimum_size(), rowc.size, panel.size,
		rowc.get_child(0).get_combined_minimum_size(), (made["readout"] as Control).get_combined_minimum_size(), s.get_combined_minimum_size(),
		rowc.get_theme_constant("separation")])
	var floor_px := 44.0 * 1.094
	var rp := DriveCtx.rect_of(plus)
	_check(ctx, "+ is at least 44 dp (%.1f px)" % floor_px, rp.size.x >= floor_px - 0.6 and rp.size.y >= floor_px - 0.6, str(rp.size))
	_check(ctx, "+ sits inside the 450 px window", rp.end.x <= 450.0 and rp.position.x >= 0.0, str(rp))
	await DriveCtx.click(ctx, rp.get_center())
	_check(ctx, "one + press raises 0.50 by exactly one step to 0.55", absf(s.value - 0.55) < 1e-9, str(s.value))
	_check(ctx, "the on_change value matches", absf(value[0] - 0.55) < 1e-9)
	_check(ctx, "the press ended one gesture", releases[0] == 1, str(releases[0]))
	await DriveCtx.click(ctx, DriveCtx.rect_of(minus).get_center())
	await DriveCtx.click(ctx, DriveCtx.rect_of(minus).get_center())
	_check(ctx, "two - presses lower 0.55 to 0.45", absf(s.value - 0.45) < 1e-9, str(s.value))
	_check(ctx, "three presses, three gestures", releases[0] == 3, str(releases[0]))
	# undo: pop the last snapshot, value goes back one step
	value[0] = undo.pop_back()
	_check(ctx, "undo restores the value before the last press (0.50)", absf(value[0] - 0.50) < 1e-9, str(value[0]))
	# clamp
	var plus2 := _find_btn(col, "+", 1)
	var changes := [0]
	(made2["slider"] as HSlider).value_changed.connect(func(_v): changes[0] += 1)
	await DriveCtx.click(ctx, DriveCtx.rect_of(plus2).get_center())
	_check(ctx, "+ at max stays at 1.0 and fires no change",
		absf((made2["slider"] as HSlider).value - 1.0) < 1e-9 and changes[0] == 0)
	## `ctx.capture` is queued and lands after the later generate, so the frame is taken here, now.
	var out := OS.get_environment("SLIDER_OUT")
	if out != "":
		DirAccess.make_dir_recursive_absolute(out)
		root.get_viewport().get_texture().get_image().save_png(out.path_join("slider_steps_phone.png"))
	panel.queue_free()
	await _real_undo(ctx)
	ctx.log("RESULT fails=%d" % _fails)


func _sliders(n: Node, out: Array) -> void:
	if n is HSlider and n.has_meta("adj_param"):
		out.append(n)
	for c in n.get_children():
		_sliders(c, out)


func _value_of(panel: Node, param: String) -> float:
	var hs: Array = []
	_sliders(panel, hs)
	for h in hs:
		if h.get_meta("adj_param") == param:
			return (h as HSlider).value
	return -999.0


## The REAL undoable slider: the Adjustments panel in CARTO's render workspace (`adjust_panel.gd`), wired to the app's
## look history. A `+` press on a Levels slider must move the value by one step, push ONE history entry, and
## `app.look_undo()` must put the slider's value back.
func _real_undo(ctx) -> void:
	var app: Node = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	bridge.generate({"seed": 7, "width_km": 400.0, "grid_w": 160, "grid_h": 100, "archetype": "", "villages": false, "sea_level": 0.45}, true)
	await ctx.wait(0.3)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 120000:
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	var rw = null
	for ws in app._workspaces:
		if ws is CartographyWorkspace and ws._render != null:
			rw = ws._render
	_check(ctx, "real: a render workspace with an Adjustments panel exists", rw != null and rw._adjust_panel != null)
	if rw == null or rw._adjust_panel == null:
		return
	var panel = rw._adjust_panel
	panel.select_layer("terrain")
	panel._on_add("levels")
	await ctx.wait(1.0)
	var hs: Array = []
	_sliders(panel, hs)
	_check(ctx, "real: the Levels entry shows adjustment sliders", hs.size() > 0, str(hs.size()))
	var sl: HSlider = null
	for h in hs:
		if (h as HSlider).value + (h as HSlider).step <= (h as HSlider).max_value + 1e-9:
			sl = h
			break
	_check(ctx, "real: a slider with room above its value exists", sl != null)
	if sl == null:
		return
	var param: String = sl.get_meta("adj_param")
	var v0 := sl.value
	var step := sl.step
	var up_btn: Button = null
	for c in (sl.get_parent() as Node).get_children():
		if c is Button and (c as Button).text == "+":
			up_btn = c
	_check(ctx, "real: the panel's slider row carries a + step button", up_btn != null)
	if up_btn == null:
		return
	var prow := sl.get_parent() as Control
	var pr := DriveCtx.rect_of(prow.get_child(prow.get_child_count() - 1) as Control)
	ctx.log("real row: min %s, rect of its last child %s, visible %s, window 450 wide" % [prow.get_combined_minimum_size(), pr, str(prow.is_visible_in_tree())])
	_check(ctx, "real: the row's minimum width fits a 450 px phone", prow.get_combined_minimum_size().x <= 450.0, str(prow.get_combined_minimum_size().x))
	var n0: int = app.look_history.entries.size()
	var target := minf(v0 + step, sl.max_value)
	up_btn.pressed.emit()
	await ctx.wait(1.0)
	var after := _value_of(panel, param)
	_check(ctx, "real: one + press moved %s by one step (%.4f -> %.4f)" % [param, v0, after],
		absf(after - target) < 1e-6 and absf(after - v0) > 0.0, "step %s" % str(step))
	_check(ctx, "real: it pushed exactly one look-history entry", app.look_history.entries.size() == n0 + 1,
		"%d -> %d" % [n0, app.look_history.entries.size()])
	app.look_undo()
	await ctx.wait(1.0)
	var undone := _value_of(panel, param)
	_check(ctx, "real: undo restores the slider to %.4f" % v0, absf(undone - v0) < 1e-6, str(undone))
