extends RefCounted
## Ruling IC item 5, the remainder: sliders a caller builds itself (not through `DccWidgets.slider()`) get the phone's
## `-`/`+` through `DccWidgets.phone_step_buttons`. Covers the phone's year scrub (`DccShell._phone_sim_slider`, the phone's
## form of `app.gd`'s timeline sliders, which `_fill_timeline_strip` never builds on a phone) and the asset library's grid
## zoom (`_zoom_slider`) and inspector scale (`_insp_scale`).
## Run: `fennara_drive.py GODOT --shell phone|tablet|desktop res://tools/own_slider_step_drive.gd --dll DLL --root ROOT --out DIR`
## Protects: on the phone each of those sliders has a `-` and a `+` beside it; a REAL click on `+` moves the value by exactly
## one step (year +1, zoom +4 px), `-` moves it back; the buttons are >= 44 dp on screen; on desktop and tablet no slider
## has step buttons. Mutants that must turn it red: `tools/own_slider_step_mutant.py off|year`.
var _fails := 0

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

## The `+`/`-` step button that sits beside `s` in its row, or null. `host` (Ruling KA R1) is the node whose subtree holds
## them instead: the phone's year scrub keeps its pair in the popup behind the strip's `more` button.
func _sib(s: HSlider, glyph: String, host: Node = null) -> Button:
	if host != null:
		for c in host.find_children("*", "Button", true, false):
			if (c as Button).text == glyph and c.has_meta("slider_step_button"):
				return c
		return null
	if s == null or s.get_parent() == null:
		return null
	for c in s.get_parent().get_children():
		if c is Button and (c as Button).text == glyph and c.has_meta("slider_step_button"):
			return c
	return null

func _count_steps(n: Node) -> int:
	var k := 1 if (n is Button and n.has_meta("slider_step_button")) else 0
	for c in n.get_children():
		k += _count_steps(c)
	return k

## Real clicks on `+` then `-` beside `s`; `step` is the literal one step the slider must move by.
func _press_pair(ctx, name: String, s: HSlider, step: float, read: Callable, host: Node = null) -> void:
	var plus := _sib(s, "+", host)
	var minus := _sib(s, "−", host)
	_check(ctx, "%s: has a - and a + beside it" % name, plus != null and minus != null)
	if plus == null or minus == null:
		return
	_check(ctx, "%s: the + is visible" % name, plus.is_visible_in_tree())
	var r := DriveCtx.rect_of(plus)
	ctx.log("%s: + rect %s, - rect %s, slider %.2f..%.2f step %.2f" % [name, str(r), str(DriveCtx.rect_of(minus)), s.min_value, s.max_value, s.step])
	_check(ctx, "%s: + is at least 44 dp (48.1 px at density 1.094)" % name, r.size.x >= 47.5 and r.size.y >= 47.5, str(r.size))
	var v0: float = read.call()
	await DriveCtx.click(ctx, r.get_center())
	await ctx.wait(0.3)
	var v1: float = read.call()
	_check(ctx, "%s: one real + click moves %.2f by exactly %.2f" % [name, v0, step], absf(v1 - (v0 + step)) < 1e-6, str(v1))
	await DriveCtx.click(ctx, DriveCtx.rect_of(minus).get_center())
	await ctx.wait(0.3)
	var v2: float = read.call()
	_check(ctx, "%s: one real - click puts it back to %.2f" % [name, v0], absf(v2 - v0) < 1e-6, str(v2))

func run(ctx) -> void:
	var root: Node = ctx.get_scene_root()
	var app: Node = root if root.has_method("select_domain") else root.find_child("App", true, false)
	var phone: bool = DccTheme.is_phone()
	ctx.log("form phone=%s canvas %s" % [str(phone), str(root.get_viewport().get_visible_rect().size)])
	for t in ["Continue without a world", "+ NEW WORLD"]:
		var e := DriveCtx.dump_ui(ctx, t)
		if not e.is_empty():
			var r: Array = e[0]["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			break
	await ctx.wait(0.5)
	if phone:
		for e in DriveCtx.dump_ui(ctx, "CANCEL"):
			var r2: Array = e["rect"]
			await DriveCtx.click(ctx, Vector2(r2[0] + r2[2] / 2.0, r2[1] + r2[3] / 2.0))
			break
	await ctx.wait(0.5)
	var bridge = app.bridge
	bridge.generate({"seed": 7, "width_km": 400.0, "grid_w": 160, "grid_h": 100, "archetype": "", "villages": true, "sea_level": 0.45})
	await ctx.wait(0.5)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 120000:
		await ctx.wait(0.25)
	await ctx.wait(1.5)
	_check(ctx, "positive control: a world exists", bool(bridge.has_world))
	app.select_domain("civilization")
	await ctx.wait(1.0)
	if phone:
		var tb := DriveCtx.dump_ui(ctx, "TIMELINE ·")
		_check(ctx, "phone: the TIMELINE strip button is on screen", not tb.is_empty())
		if not tb.is_empty():
			var r3: Array = tb[0]["rect"]
			await DriveCtx.click(ctx, Vector2(r3[0] + r3[2] / 2.0, r3[1] + r3[3] / 2.0))
			await ctx.wait(1.0)
		var ys: HSlider = app._phone_sim_slider
		_check(ctx, "phone: the year scrub exists and is editable", ys != null and is_instance_valid(ys) and ys.editable)
		if ys != null and is_instance_valid(ys):
			## start inside the range so both directions have room
			app.tl_set_year(int((ys.min_value + ys.max_value) / 2.0))
			await ctx.wait(0.5)
			## Ruling KA R1: the pair moved into the popup behind the strip's `more` button; a real click opens it first.
			await DriveCtx.click(ctx, DriveCtx.rect_of(app._phone_sim_more_btn).get_center())
			await ctx.wait(0.8)
			await _press_pair(ctx, "year scrub", ys, 1.0, func() -> float: return float(app.tl_year()), app._phone_sim_more)
			await ctx.capture("phone_year_steps")
	app.open_asset_library()
	await ctx.wait(1.5)
	var al = app.asset_library_window
	var zs: HSlider = al._zoom_slider
	var sc: HSlider = al._insp_scale
	if phone:
		await _press_pair(ctx, "library zoom", zs, 4.0, func() -> float: return zs.value)
		await ctx.capture("phone_library_zoom_steps")
		## the inspector is a later pane; its buttons are checked as built, at the literal 44 px window-local floor
		var sp := _sib(sc, "+")
		_check(ctx, "library scale: has a - and a + beside it", sp != null and _sib(sc, "−") != null)
		if sp != null:
			_check(ctx, "library scale: + is 44 px window-local (the window's content scale makes it 44 dp)",
				sp.custom_minimum_size.x >= 44.0 - 1e-6 and sp.custom_minimum_size.x < 46.0, str(sp.custom_minimum_size))
			if sp.is_visible_in_tree():
				await _press_pair(ctx, "library scale", sc, 1.0, func() -> float: return sc.value)
			else:
				ctx.log("library scale: inspector pane not shown (no item selected); pressing its + by its signal")
				var v0 := sc.value
				sp.pressed.emit()
				_check(ctx, "library scale: + moves %.0f by exactly 1" % v0, absf(sc.value - (v0 + 1.0)) < 1e-6, str(sc.value))
	else:
		var n := _count_steps(root) + _count_steps(al)
		_check(ctx, "desktop/tablet: no step buttons anywhere (phone only)", n == 0, str(n))
		_check(ctx, "positive control: the library's sliders exist", zs != null and sc != null)
		await ctx.capture("library_no_steps")
	ctx.log("OWN SLIDER STEPS %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
