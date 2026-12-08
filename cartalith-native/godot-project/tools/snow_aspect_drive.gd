extends RefCounted
## ALIGNMENT_AUDIT D29/H (2026-12-08): `snow_aspect_c` (Ruling AP's snow-by-
## slope-facing term) shipped at 2.0 with no control. This drive proves the
## new "Ice & snow" row in CARTO > Relief & light exists, that a real click on
## its track changes the engine value, and that the map redraws.
##
## Protects: the row is drawn (found by its `TUNABLE` label), a real mouse
## press/release on the HSlider moves `bridge.appearance().snow_aspect_c`
## from the shipped 2.0, and the settled map frame differs from the one
## before (positive control: an identical frame is a FAIL, never a pass).
## Mutant: drop "snow_aspect_c" from `APPEARANCE_GROUPS`' "Ice & snow" row in
## `render_workspace.gd` -- the row is never drawn and the first check fails.
## Run with `fennara_drive.py ... --shell desktop res://tools/snow_aspect_drive.gd`;
## `SNOWD_OUT` (optional) is where the before/after frames are written.

var _fails := 0
var app: Node
var bridge
var host


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := DriveCtx.dump_ui(ctx, t)
		if not e.is_empty():
			return e[0]
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## Fraction of map pixels (the viewport host's rect) moving by > 2/255.
func _frac(a: Image, b: Image) -> float:
	var f: float = app.get_window().content_scale_factor
	var box := Rect2i(host.get_global_rect().position * f, host.get_global_rect().size * f).intersection(Rect2i(Vector2i.ZERO, a.get_size()))
	a = a.get_region(box)
	b = b.get_region(box)
	var n := 0
	var tot := 0
	for y in range(0, a.get_height(), 2):
		for x in range(0, a.get_width(), 2):
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			tot += 1
			if (absf(p.r - q.r) + absf(p.g - q.g) + absf(p.b - q.b)) / 3.0 > 2.0 / 255.0:
				n += 1
	return float(n) / maxf(1.0, float(tot))


func _settled(ctx) -> Image:
	var prev: Image = app.get_viewport().get_texture().get_image()
	for _i in 30:
		await ctx.wait(1.5)
		var cur: Image = app.get_viewport().get_texture().get_image()
		if _frac(prev, cur) < 0.0005:
			return cur
		prev = cur
	return prev


func _find_slider_near(label: Control) -> HSlider:
	var n: Node = label
	for _i in 4:
		n = n.get_parent()
		if n == null:
			return null
		var hits := n.find_children("*", "HSlider", true, false)
		if hits.size() == 1:
			return hits[0]
	return null


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	host = app.viewport
	var out := OS.get_environment("SNOWD_OUT")
	if out != "":
		DirAccess.make_dir_recursive_absolute(out)
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		await _click_entry(ctx, cont)
	await ctx.wait(0.5)
	# A mountainous world so snow sits on slopes (seed 483920, the ramp drive's world).
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 1024, "grid_h": 655, "archetype": "", "villages": false, "sea_level": 0.45}, true)
	await ctx.wait(0.2)
	var t0 := Time.get_ticks_msec()
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	var v0 := float(bridge.appearance().get("snow_aspect_c", -1.0))
	_check(ctx, "the shipped value is 2.0 (render.rs TerrainAppearance default)", absf(v0 - 2.0) < 1e-9, str(v0))
	# CARTO shows one category at a time; open Relief & light through the shell's own
	# cross-domain entry (the click under test is the slider's, below).
	app.select_domain_category("cartography", "Relief & light")
	await ctx.wait(1.0)
	# The group header may be folded; the label is then not visible.
	if DriveCtx.dump_ui(ctx, "Snow by slope facing").is_empty():
		for e in DriveCtx.dump_ui(ctx, "Ice & snow"):
			if e["class"] == "Button":
				await _click_entry(ctx, e)
				await ctx.wait(0.6)
				break
	var label: Label = null
	for n in app.find_children("*", "Label", true, false):
		if (n as Label).text.begins_with("Snow by slope facing"):
			label = n
			break
	_check(ctx, "the Ice & snow group draws a 'Snow by slope facing' row", label != null)
	if label == null:
		ctx.log("RESULT fails=%d" % _fails)
		return
	var s := _find_slider_near(label)
	_check(ctx, "the row carries one HSlider", s != null)
	if s == null:
		ctx.log("RESULT fails=%d" % _fails)
		return
	var sc := s.get_parent()
	while sc != null and not (sc is ScrollContainer):
		sc = sc.get_parent()
	if sc != null:
		(sc as ScrollContainer).ensure_control_visible(s)
		await ctx.wait(0.4)
	_check(ctx, "the slider's range is the TUNABLE row's 0..4", absf(s.min_value) < 1e-9 and absf(s.max_value - 4.0) < 1e-9, "%s..%s" % [s.min_value, s.max_value])
	var before: Image = await _settled(ctx)
	if out != "":
		before.save_png(out.path_join("snow_aspect_2.png"))
	# A real press and release at the far right of the track: value -> max (4.0).
	var r := DriveCtx.rect_of(s)
	await DriveCtx.click(ctx, Vector2(r.end.x - 2.0, r.get_center().y))
	await ctx.wait(0.5)
	var v1 := float(bridge.appearance().get("snow_aspect_c", -1.0))
	_check(ctx, "a real click at the track's right end sets snow_aspect_c near 4.0", v1 > 3.5 and v1 <= 4.0, str(v1))
	var after: Image = await _settled(ctx)
	if out != "":
		after.save_png(out.path_join("snow_aspect_4.png"))
	var fr := _frac(before, after)
	ctx.log("map pixels moved by the 2.0 -> %.2f change: %.3f%%" % [v1, fr * 100.0])
	_check(ctx, "the map redrew (positive control: > 0.05% of map pixels moved)", fr > 0.0005, str(fr))
	# And back to off at the left end: the term's branch-off.
	await DriveCtx.click(ctx, Vector2(r.position.x + 2.0, r.get_center().y))
	await ctx.wait(0.5)
	var v2 := float(bridge.appearance().get("snow_aspect_c", -1.0))
	_check(ctx, "a real click at the track's left end sets snow_aspect_c near 0", v2 >= 0.0 and v2 < 0.5, str(v2))
	var off: Image = await _settled(ctx)
	if out != "":
		off.save_png(out.path_join("snow_aspect_0.png"))
	var fr2 := _frac(after, off)
	ctx.log("map pixels moved by %.2f -> %.2f: %.3f%%" % [v1, v2, fr2 * 100.0])
	_check(ctx, "the map redrew again for 4 -> 0", fr2 > 0.0005, str(fr2))
	ctx.capture("snow_aspect_final")
	ctx.log("RESULT fails=%d" % _fails)
