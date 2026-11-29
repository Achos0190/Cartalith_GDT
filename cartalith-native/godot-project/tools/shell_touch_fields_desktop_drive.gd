extends RefCounted
## Desktop CONTROL for `shell_batch_b_census_drive.gd` (row "Touch scroll, still blocking after shell batch B", 2026-11-29): the
## touch fixes must change nothing for a pointer. In a window with a plain `LineEdit`, `HSlider` and `SpinBox` in a scroller,
## on the desktop form: none of them carries a touch-gesture script, `LineEdit` keeps its stock focus mode, a real mouse click on
## the field focuses it at once (not on release after a verdict), and a real click on the slider sets its value on the press.
## Run: `python tools/fennara_drive.py <godot> --shell desktop res://tools/shell_touch_fields_desktop_drive.gd --dll <dll> --root <root> --out <dir>`.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func run(ctx) -> void:
	var app: Node = ctx.get_scene_root()
	var e: Dictionary = {}
	var end := Time.get_ticks_msec() + 20000
	while e.is_empty() and Time.get_ticks_msec() < end:
		for r in DriveCtx.dump_ui(ctx, "Continue without a world"):
			e = r
		await ctx.wait(0.25)
	var rr: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(rr[0] + rr[2] / 2.0, rr[1] + rr[3] / 2.0))
	await ctx.wait(1.0)
	var dlg := AcceptDialog.new()
	dlg.title = "desktop bed"
	var sc := ScrollContainer.new()
	sc.custom_minimum_size = Vector2(380, 260)
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var vb := VBoxContainer.new()
	vb.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sc.add_child(vb)
	var le := LineEdit.new()
	var hs := HSlider.new()
	hs.custom_minimum_size = Vector2(0, 44)
	var sb := SpinBox.new()
	for c in [le, hs, sb]:
		vb.add_child(c)
	dlg.add_child(sc)
	app.add_child(dlg)
	dlg.popup_centered(Vector2i(420, 340))
	await ctx.wait(1.0)
	_check(ctx, "control: this is the desktop form", not DccTheme.is_touch())
	_check(ctx, "the LineEdit has no touch-gesture script", le.get_script() == null)
	_check(ctx, "the HSlider has no touch-gesture script", hs.get_script() == null)
	_check(ctx, "the LineEdit keeps its stock focus mode (FOCUS_ALL)", le.focus_mode == Control.FOCUS_ALL, str(le.focus_mode))
	await DriveCtx.click(ctx, DriveCtx.rect_of(le).get_center())
	_check(ctx, "a mouse click focuses the field", le.has_focus())
	var r := DriveCtx.rect_of(hs)
	await DriveCtx.click(ctx, Vector2(r.position.x + r.size.x * 0.75, r.get_center().y))
	_check(ctx, "a mouse click sets the slider on the press (stock)", hs.value > 50.0, str(hs.value))
	await ctx.capture("desktop_bed")
	ctx.log("shell touch fields desktop drive: %d failure(s)" % _fails)
