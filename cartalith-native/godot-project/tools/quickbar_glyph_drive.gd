extends RefCounted
## Proof for the tablet quick bar's `+` (owner report 2026-11-29: "the `+` does not show on Android").
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/quickbar_glyph_drive.gd --dll DLL --out DIR`
## (the phone at the owner's density: `--density 1.171875`, see `TOOLING_PLAN.md`).
##
## WHY a frame alone proves nothing: on Windows a codepoint the bundled faces lack still draws through the OS's
## font (`DccTheme.mono()` lists Segoe UI Symbol), so the old fullwidth plus (U+FF0B) looked fine here and tofu'd on the
## Pad. This script therefore MIMICS Android: it re-fonts the chip with Plex Mono and NO fallback (`FONT_MONO.
## allow_system_fallback = false`, a `FontVariation` with no `fallbacks`), then measures the glyph's INK by difference
## (font colour transparent vs drawn, the `_alignment_probe.gd` method: no palette dependence). Checks:
##   1. the chip's text is the literal ASCII `+` (U+002B), and the bundled mono face carries it;
##   2. under the Android mimic the chip draws ink (8 to 39 px; measured 16: a glyph, not an empty chip and not the 88 px tofu box);
##   3. CONTROL: under the same mimic font the engine itself says it has no glyph for the old U+FF0B (`has_char` false)
##      and the chip draws Godot's hex-code TOFU box for it (the first run measured 88 ink px, more than five times the
##      `+`'s), which is what the owner saw on the Pad ("FF 0B" box, `dcc_theme.gd`); so the mimic reproduces the symptom and
##      check 2 is not vacuous;
##   4. the `…` that replaced `⋯` on the overflow chip draws ink under the mimic too;
##   5. a real click on the chip opens the Customise window (its `+ Add to bar` button is listed).
## Prints `ok` / `FAIL` per check; the launcher exits 1 on a FAIL.

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		if cls == "" or e["class"] == cls:
			return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _grab(ctx) -> Image:
	await ctx.wait(0.3)
	return ctx.get_scene_root().get_viewport().get_texture().get_image()


## Pixels of `b`'s cell that change when its glyph colour goes transparent: the glyph's ink, any palette.
func _ink(ctx, b: Button, label: String = "") -> int:
	var cols := ["font_color", "font_hover_color", "font_pressed_color", "font_focus_color", "font_disabled_color"]
	var keep := {}
	for c in cols:
		keep[c] = b.get_theme_color(c)
		b.add_theme_color_override(c, Color(0, 0, 0, 0))
	var hidden := await _grab(ctx)
	for c in cols:
		b.add_theme_color_override(c, keep[c])
	var shown := await _grab(ctx)
	var r := DriveCtx.rect_of(b)
	## `ctx.capture` downsizes to 1280 px and drops a 1 px glyph line; a 1:1 crop of the chip is the evidence frame.
	var shots := OS.get_environment("CARTALITH_DRIVE_SHOTS")
	if shots != "" and label != "":
		shown.get_region(Rect2i(r.grow(12))).save_png("%s/%s.png" % [shots, label])
	var n := 0
	for y in range(int(r.position.y), int(r.end.y)):
		for x in range(int(r.position.x), int(r.end.x)):
			if hidden.get_pixel(x, y) != shown.get_pixel(x, y):
				n += 1
	return n


func run(ctx) -> void:
	var size: Vector2 = ctx.get_scene_root().get_viewport().get_visible_rect().size
	var phone := size.x < 700.0
	ctx.log("form: window canvas %s, %s" % [str(size), "phone" if phone else "desktop/tablet"])
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		await _click_entry(ctx, nw)
		var cancel := await _wait_for(ctx, "CANCEL")
		await _click_entry(ctx, cancel)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		_check(ctx, "welcome shows Continue", not cont.is_empty())
		await _click_entry(ctx, cont)
	await ctx.wait(1.0)
	var plus := ctx.get_scene_root().find_child("QuickBarPlus", true, false) as Button
	if plus == null or not plus.is_visible_in_tree():
		# the phone shell has its own bars; report what is there instead of failing a form that has no quick bar
		ctx.log("note: no visible QuickBarPlus on this form")
		_check(ctx, "form is the phone (the only form without a visible quick bar)", phone)
		ctx.log("RESULT: %s" % ("PASS" if _fails == 0 else "FAIL"))
		return
	ctx.log("chip: rect %s text '%s' size %s font %s color %s visible %s" % [str(DriveCtx.rect_of(plus)), plus.text, str(plus.size), plus.get_theme_font_size("font_size"), str(plus.get_theme_color("font_color")), str(plus.is_visible_in_tree())])
	_check(ctx, "chip text is the literal ASCII plus", plus.text == "+" and plus.text.unicode_at(0) == 0x2B, plus.text)
	_check(ctx, "bundled Plex Mono carries U+002B and U+2026", DccTheme.FONT_MONO.has_char(0x2B) and DccTheme.FONT_MONO.has_char(0x2026))
	ctx.capture("quickbar_system_fallback")
	await _ink(ctx, plus, "chip_plus_system_fallback")
	# --- mimic Android: no system fallback anywhere in this chip's font chain
	var plex: FontFile = DccTheme.FONT_MONO
	plex.allow_system_fallback = false
	var fv := FontVariation.new()
	fv.base_font = plex
	var keep_font := plus.get_theme_font("font")
	plus.add_theme_font_override("font", fv)
	var ink_plus := await _ink(ctx, plus, "chip_plus_mimic")
	_check(ctx, "Android mimic: the `+` chip draws ink", ink_plus >= 8 and ink_plus < 40, "ink px %d" % ink_plus)
	_check(ctx, "Android mimic: the chip's font chain has `+` and `...`, and no U+FF0B",
		fv.has_char(0x2B) and fv.has_char(0x2026) and not fv.has_char(0xFF0B))
	ctx.capture("quickbar_android_mimic")
	var real_text := plus.text
	plus.text = char(0xFF0B)
	var ink_old := await _ink(ctx, plus, "chip_old_ff0b_mimic")
	_check(ctx, "CONTROL: the old U+FF0B draws the tofu box under the mimic (the owner's symptom), not the glyph", ink_old > 3 * ink_plus, "ink px %d vs %d" % [ink_old, ink_plus])
	plus.text = char(0x2026)
	var ink_dots := await _ink(ctx, plus, "chip_dots_mimic")
	_check(ctx, "Android mimic: the `…` overflow glyph draws ink", ink_dots >= 6, "ink px %d" % ink_dots)
	plus.text = real_text
	plus.add_theme_font_override("font", keep_font)
	plex.allow_system_fallback = true
	await ctx.wait(0.3)
	# --- a real click opens the Customise window
	await DriveCtx.click(ctx, DriveCtx.rect_of(plus).get_center())
	var add := await _wait_for(ctx, "+ Add to bar", 10.0)
	_check(ctx, "a real click on the chip opens Customise (its `+ Add to bar` button exists)", not add.is_empty())
	ctx.capture("quickbar_customise")
	ctx.log("RESULT: %s" % ("PASS" if _fails == 0 else "FAIL"))
