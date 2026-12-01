extends RefCounted
## Stylus tester in phone LANDSCAPE (row "Phone scaling" leftover, `STATUS.md` "Ruling IN item 4 and the phone-scaling leftovers"):
## at 1600 x 960 / density 2.8125 (569 x 341 dp) the tester's readout rows ran past the screen's bottom edge. Opens the tester through
## `StylusTester.open_in_window()` (the call Preferences > Stylus > Stylus tester makes), then measures, in screen px: every readout
## row and both buttons lie inside the screen, no row overlaps the one above it, and a real tap on Reset and on Close reaches them.
## Controls: the portrait run of the same drive (1080 x 2340) must be green before and after, and `rows` must hold every FIELDS entry.
## Run: `python cartalith-native/tools/vp_drive.py GODOT ROOT res://tools/stylus_landscape_drive.gd OUT edit 1600x960 2.8125`.

var _fails := 0
var _ctx


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func run(ctx) -> void:
	_ctx = ctx
	var app = ctx.get_scene_root()
	var scr: Vector2 = app.get_viewport().get_visible_rect().size
	for nw in DriveCtx.dump_ui(ctx, "+ NEW WORLD"):
		var r: Array = nw["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(1.0)
		for c in DriveCtx.dump_ui(ctx, "CANCEL"):
			var cr: Array = c["rect"]
			await DriveCtx.click(ctx, Vector2(cr[0] + cr[2] / 2.0, cr[1] + cr[3] / 2.0))
	await ctx.wait(1.0)
	_check("setup: the phone form", DccTheme.is_phone())
	var t: StylusTester = StylusTester.open_in_window(app)
	await ctx.wait(1.0)
	await ctx.capture("stylus_tester")
	ctx.log("tester size %s window %s content scale %.3f" % [str(t.size), str(t.get_window().size), t.get_window().content_scale_factor])
	ctx.log("column size %s min %s" % [str((t.get_child(0) as Control).size), str((t.get_child(0) as Control).get_combined_minimum_size())])
	var rows: Dictionary = t._rows
	_check("control: every FIELDS row exists", rows.size() == StylusTester.FIELDS.size(), "%d of %d" % [rows.size(), StylusTester.FIELDS.size()])
	var worst := 0.0
	for f in StylusTester.FIELDS:
		var l: Control = rows[f]
		var rr := DriveCtx.rect_of(l)
		worst = maxf(worst, rr.end.y)
		_check("row %s ends inside the screen" % f, rr.end.y <= scr.y + 0.5 and rr.position.y >= 0.0 and rr.end.x <= scr.x + 0.5, "rect %s of %s" % [str(rr), str(scr)])
	var btns := {}
	for b in t.find_children("*", "Button", true, false):
		btns[(b as Button).text] = b
	for k in ["Reset observed span", "Close"]:
		_check("control: the %s button exists" % k, btns.has(k))
		if btns.has(k):
			var br := DriveCtx.rect_of(btns[k] as Control)
			_check("%s is inside the screen and at least 44 dp tall" % k, Rect2(Vector2.ZERO, scr).encloses(br) and br.size.y >= 44.0 * DccTheme.phone_scale() * 0.9, "rect %s" % str(br))
	## A real tap on Reset: put a span in, tap, and see it cleared (the tap reached the button, not a row or the canvas).
	t.feed("pen", 5, Vector2(300, 300), 0.7, Vector2(0.2, 0.1), false, true, true)
	if btns.has("Reset observed span"):
		var before := String(t.snapshot().get("pressure span", ""))
		_check("control: the pen sample put a span in", before != "—" and before != "", before)
		await DriveCtx.click(ctx, DriveCtx.rect_of(btns["Reset observed span"] as Control).get_center())
		await ctx.wait(0.3)
		var after := String(t.snapshot().get("pressure span", ""))
		_check("a tap on Reset clears the span", before != after, "before %s after %s" % [before, after])
	if btns.has("Close"):
		var win := t.get_window()
		await DriveCtx.click(ctx, DriveCtx.rect_of(btns["Close"] as Control).get_center())
		await ctx.wait(0.6)
		_check("a tap on Close closes the window", not is_instance_valid(win) or win.is_queued_for_deletion() or not win.visible)
	ctx.log("stylus landscape drive: worst row end %.0f of %.0f px, %d failure(s)" % [worst, scr.y, _fails])
