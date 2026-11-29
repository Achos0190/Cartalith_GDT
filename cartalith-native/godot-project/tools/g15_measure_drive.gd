extends RefCounted
## Audit G-15 (`MENU_FUNCTION_AUDIT.md`, 2026-11-29): on the phone a Measure reading was computed into the selection
## sheet and nothing raised it. This drives the real phone shell with fingers (`ScreenTouch` through
## `Input.parse_input_event`, Godot emulates the mouse): GENERATE tab, the palette's Measure cell, two taps on the map,
## then checks the sheet is up, at its peek above the bottom nav, and shows the reading with no tap; a third tap ABOVE the sheet must add a
## third point (the map stays usable); MENU ▸ Window ▸ Context panel ▸ Inspect must then open it full-screen again.
## Run: `fennara_drive.py GODOT --shell phone res://tools/g15_measure_drive.gd --dll … --out …` (a known-density
## phone; `_l` asserts the form). Lines start "G15|"; a failed check prints "FAIL".
## Protects: `right_dock.gd::show_measure` -> `_show_reading_on_phone()` -> `dcc_shell.gd::phone_show_right_sheet(true)`.
## Mutant: drop the `_show_reading_on_phone()` call in `show_measure`; the "sheet up" check goes red.

var _ctx
var _app
var _scale := Vector2.ONE   ## canvas px -> window px
var _fails := 0


func _l(s: String) -> void:
	_ctx.log("G15|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _touch(p: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = p * _scale
	Input.parse_input_event(t)


func _tap(p: Vector2) -> void:
	_touch(p, true)
	await _frames(2)
	_touch(p, false)
	await _frames(6)


## The lowest drawn control whose text is `t` (bottom tabs over titles), at or below `lo`.
func _find(t: String, exact := true, lo := 0.0) -> Dictionary:
	var best := {}
	for e in DriveCtx.dump_ui(_ctx, t):
		var s := str(e["text"]).strip_edges()
		if (s == t if exact else s.begins_with(t)) and float(e["rect"][1]) >= lo:
			if best.is_empty() or float(e["rect"][1]) > float(best["rect"][1]):
				best = e
	return best


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _tap_text(t: String, exact := true, lo := 0.0) -> bool:
	var e := _find(t, exact, lo)
	if e.is_empty():
		_l("TAP-MISS|%s" % t)
		return false
	await _tap(_c(e))
	await _ctx.wait(0.6)
	return true


## True when a visible control whose text starts with `t` is drawn inside `rect`.
func _drawn_in(t: String, rect: Rect2) -> bool:
	for e in DriveCtx.dump_ui(_ctx, t):
		if rect.has_point(_c(e)):
			return true
	return false


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var vp: Viewport = _app.get_viewport()
	var cv := vp.get_visible_rect().size
	_scale = Vector2(DisplayServer.window_get_size()) / cv
	_l("FORM|is_phone=%s canvas=%s scale=%s" % [str(DccTheme.is_phone()), str(cv), str(_scale)])
	_check(DccTheme.is_phone(), "booted as a phone")
	for _i in 80:
		if not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	await _tap_text("+ NEW WORLD")
	for _i in 40:
		if not _find("CANCEL").is_empty():
			break
		await _ctx.wait(0.25)
	await _tap_text("CANCEL")
	await _ctx.wait(1.0)
	## Set-up only: the world is generated through the bridge; every step after it is a tap on something drawn.
	_app.bridge.generate({"seed": 4242, "width_km": 400.0, "grid_w": 256, "grid_h": 160,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _app.bridge.generating:
		await _ctx.wait(0.25)
	for _i in 60:
		if _app.busy_overlay == null or not _app.busy_overlay.visible:
			break
		await _ctx.wait(0.5)
	await _ctx.wait(1.5)

	var dom := _find("GENERATE", true, cv.y * 0.7)
	_check(not dom.is_empty(), "GENERATE tab drawn")
	await _tap(_c(dom))
	await _ctx.wait(1.0)
	await _tap_text("Measure", true, cv.y * 0.3)
	_check(String(_app.armed_tool) == "measure", "Measure armed from the palette (armed=%s)" % str(_app.armed_tool))
	var rd: Control = _app.right_dock
	## First point: no leg yet, so no reading, so the sheet must stay down.
	await _tap(Vector2(cv.x * 0.25, cv.y * 0.2))
	await _ctx.wait(0.5)
	_check(not bool(_app.get("_right_sheet_open")), "one point: sheet stays down (no reading yet)")
	await _tap(Vector2(cv.x * 0.72, cv.y * 0.33))
	await _ctx.wait(0.8)
	var r := rd.get_global_rect()
	_l("AFTER2|points=%d open=%s visible=%s rect=%s" % [GlobalTools._measure_points.size(),
		str(_app.get("_right_sheet_open")), str(rd.is_visible_in_tree()), str(r)])
	await _ctx.capture("g15_phone_measure_two_taps")
	_check(GlobalTools._measure_points.size() == 2, "two taps put two points down")
	_check(bool(_app.get("_right_sheet_open")) and rd.is_visible_in_tree(), "the reading raised the sheet")
	var menu_tab := _find("MENU", true, cv.y * 0.7)
	var nav_top := float(menu_tab["rect"][1]) if not menu_tab.is_empty() else -1.0
	_check(r.position.y >= cv.y * 0.6 and nav_top > 0.0 and r.end.y <= nav_top + 1.0,
		"sheet at its peek, above the bottom nav (top %.0f, bottom %.0f, nav %.0f, of %.0f)" % [r.position.y, r.end.y, nav_top, cv.y])
	_check(_drawn_in("Total length", r) and _drawn_in("km", r), "Total length and its value drawn in the peek, with no tap")
	## A third tap above the sheet: the map must still take it.
	await _tap(Vector2(cv.x * 0.5, cv.y * 0.12))
	await _ctx.wait(0.8)
	_check(GlobalTools._measure_points.size() == 3, "a tap above the sheet adds a third point (points=%d)" % GlobalTools._measure_points.size())
	await _ctx.capture("g15_phone_measure_third_tap")
	## A tap on the header raises the peek full-screen.
	var hr := rd.get_global_rect()
	await _tap(Vector2(hr.position.x + hr.size.x * 0.4, hr.position.y + 20.0))
	await _ctx.wait(0.6)
	var r1 := rd.get_global_rect()
	_check(r1.position.y < 1.0 and r1.size.y > cv.y * 0.9, "a tap on the header raises it full-screen (rect %s)" % str(r1))
	_check(_drawn_in("2 segments", r1), "the raised sheet follows the chain (2 segments)")
	await _ctx.capture("g15_phone_measure_raised")
	## Close it with its ✕, then a selection-style open is full-screen: MENU ▸ Window ▸ Context panel ▸ Inspect.
	var x := {}
	for e in DriveCtx.dump_ui(_ctx):
		if str(e.get("tooltip", "")) == "Close" and r1.has_point(_c(e)) and float(e["rect"][1]) < 120.0:
			x = e
	if not x.is_empty():
		await _tap(_c(x))
		await _ctx.wait(0.6)
	_check(not bool(_app.get("_right_sheet_open")), "the ✕ closed the sheet")
	await _tap_text("MENU", true, cv.y * 0.7)
	await _tap_text("Window", false, 100.0)
	await _tap_text("Context panel", false, 100.0)
	await _tap_text("Inspect", false, 100.0)
	await _ctx.wait(0.8)
	var r2 := rd.get_global_rect()
	_l("INSPECT|open=%s rect=%s" % [str(_app.get("_right_sheet_open")), str(r2)])
	await _ctx.capture("g15_phone_inspect_full")
	_check(bool(_app.get("_right_sheet_open")) and r2.position.y < 1.0 and r2.size.y > cv.y * 0.9, "Inspect opens the sheet full-screen")
	_l("DONE fails=%d" % _fails)
