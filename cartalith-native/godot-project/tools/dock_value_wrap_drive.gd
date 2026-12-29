extends "res://tools/text_size_drive.gd"
## Right-dock Sample values wrap instead of ellipsising (OUTSTANDING "Text size leftovers", 2026-12-07). Run through
## `fennara_drive.py --shell <desktop|tablet>` against a scratch config (`[text_size]` unset = 100 %), once per form.
## What it does: starts a small world; for each of 100 % and 150 % (picked through Preferences > Text size with the REAL
## input `text_size_drive.gd` uses), moves the real mouse over the map so the Sample panel fills from the engine, then writes
## the two longest readings the engine produces ("— single-layer column" for Beneath, "transform (shear) · on it" for Boundary
## + distance; `cartalith-render/src/sample.rs` and `RightDock._sample_field_text`) into those rows' real value Labels and takes a frame.
## FAIL (exit 1) unless, at every size, neither value is ellipsised (every line visible, no line wider than the label, and
## the label no more than 2 lines), and a SHORT value ("1.2") still occupies one line (the wrap changes nothing else).
## The mutant that must turn it red: `row_v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART` in `RightDock._build_sample` replaced by `AUTOWRAP_OFF` (an exact-literal
## replace in the scratch copy; run 2026-12-07: red on desktop at 150 % and on the 1280x800 tablet at 100 % and 150 %).
## Never writes a world; the scratch config holds the only setting it changes.

const LONG := {"Beneath": "— single-layer column", "Boundary + distance": "transform (shear) · on it"}


func _value_label(key: String) -> Label:
	for n in _app.get_tree().root.find_children("*", "Label", true, false):
		var l := n as Label
		if l.text == key and l.is_visible_in_tree() and l.get_parent() is HBoxContainer and l.get_parent().get_child_count() == 2:
			return l.get_parent().get_child(1) as Label
	return null


## True when `v` shows all of its text: every wrapped line is visible and no line is wider than the label.
func _whole(v: Label) -> bool:
	if v.get_visible_line_count() < v.get_line_count():
		return false
	var f := v.get_theme_font("font")
	var fs := v.get_theme_font_size("font_size")
	if v.autowrap_mode == TextServer.AUTOWRAP_OFF:
		return f.get_string_size(v.text, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x <= v.size.x + 1.0
	return v.get_line_count() <= 2 and v.size.y >= float(v.get_line_count()) * float(v.get_line_height()) - 1.0


func _measure(tag: String) -> void:
	await _close_all()
	## A real mouse move over the map fills the Sample panel from the engine (and proves the rows exist and are live).
	var mid := Vector2(_scr.x * 0.45, _scr.y * 0.5)
	for k in 6:
		var m := InputEventMouseMotion.new()
		m.position = mid + Vector2(k * 3, 0)
		m.global_position = m.position
		_vp.push_input(m)
		await _frames(3)
	await _ctx.wait(0.5)
	if _value_label("Beneath") == null:
		## The tablet's 520 dp rule folds the right dock at 150 % on a 1280 px screen: open it with its real chevron (the
		## rightmost "‹" on screen; the left dock's is the other).
		var best := {}
		for e in DriveCtx.dump_ui(_ctx, "‹"):
			if str(e["text"]).strip_edges() == "‹" and (best.is_empty() or float(e["rect"][0]) > float(best["rect"][0])):
				best = e
		if not best.is_empty():
			await _press(_c(best))
			await _ctx.wait(0.8)
			await _frames(6)
	for key in LONG:
		var v := _value_label(key)
		_check("[%s] the '%s' value label is on screen" % [tag, key], v != null)
		if v == null:
			continue
		v.text = LONG[key]
		await _frames(4)
		_l("ROW|%s|%s|text='%s' size=%s lines=%d visible=%d min=%s" % [tag, key, v.text, str(v.size), v.get_line_count(), v.get_visible_line_count(), str(v.get_combined_minimum_size())])
		_check("[%s] '%s' = '%s' is not ellipsised" % [tag, key, LONG[key]], _whole(v))
	var short := _value_label("Beneath")
	if short != null:
		short.text = "1.2"
		await _frames(4)
		_check("[%s] a short value stays on one line" % tag, short.get_line_count() == 1 and short.size.y < 2.0 * float(short.get_line_height()) + 8.0)
		short.text = LONG["Beneath"]
		await _frames(4)
	## The frame must SHOW the two rows: scroll the dock's own ScrollContainer to the Boundary row, then the Beneath row.
	var sc: Node = short
	while sc != null and not (sc is ScrollContainer):
		sc = sc.get_parent()
	if sc != null:
		(sc as ScrollContainer).ensure_control_visible(_value_label("Boundary + distance"))
		(sc as ScrollContainer).ensure_control_visible(short)
		(sc as ScrollContainer).scroll_vertical += 60
	await _shot("%s_dock_values" % tag)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_scr = _vp.get_visible_rect().size
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_l("FORM|%s canvas=%s" % [_form, str(_scr)])
	await _start_world()
	await _close_all()
	await _measure("100")
	_check("picked Preferences > Text size > 150 %", await _pick("150 %"))
	await _ctx.wait(0.8)
	await _close_all()
	await _ctx.wait(0.5)
	await _measure("150")
	_check("picked Preferences > Text size > 100 %", await _pick("100 %"))
	await _ctx.wait(0.8)
	await _close_all()
	_l("DONE fails=%d frames=%d" % [_fails, _n])
