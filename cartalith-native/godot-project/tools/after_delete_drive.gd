extends "res://tools/sixt_fix_drive.gd"
## **After a label is deleted from a raised card, the phone's undo chip and zoom pill clear the tool strip** (6T 2026-12-15,
## `OUTSTANDING_WORK.md` "Found on the 6T 2026-12-15" item 2, `device-6t-2026-12-15/l07_label_deleted.jpg`: at the peek detent the
## undo chip sat over INSPECT and the zoom pill under the tool strip, and stayed there 2 s later). Through the real shell on the
## phone form by real touches (the sequence Android sends): a label is made, the map is long-pressed, the card is swiped up to its
## raised (`half`) detent, the Delete row is tapped. Then, once the layout has settled, in root canvas px:
##   - the undo chip, the armed-tool strip and the zoom row (`ViewportHost._navpad`) are all on screen (the positive control: an
##     empty intersection of things that are not there proves nothing);
##   - the undo chip's rect does not meet the strip's, and neither does the zoom row's.
## Run, per form: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone_393 res://tools/after_delete_drive.gd
## --dll DLL --out DIR --root C:/cw/<own scratch> --fresh` (or `vp_drive.py` for 1080 x 2340 at density 2.8125). Desktop and tablet
## have no peek detent, no chip and no strip: it prints one METRIC and passes nothing. Env DRIVE_SHOTS saves full-size frames.

func _rect(c: Control) -> Rect2:
	return DriveCtx.rect_of(c)


func _tap(ctx, at: Vector2) -> void:
	await _touch(ctx, at, at, 0, 0.05)


func _measure(ctx, what: String) -> Dictionary:
	var chip: Control = app._phone_undo_chip
	var strip: Control = app._tool_strip
	var pad: Control = app.viewport._navpad
	var m := {"chip_on": chip != null and chip.is_visible_in_tree(), "strip_on": strip != null and strip.is_visible_in_tree(),
		"pad_on": pad != null and pad.is_visible_in_tree()}
	for k in ["chip", "strip", "pad"]:
		var c: Control = {"chip": chip, "strip": strip, "pad": pad}[k]
		m[k] = _rect(c) if bool(m[k + "_on"]) else Rect2()
	ctx.log("METRIC %s: detent %s; undo chip %s %s; tool strip %s %s; zoom row %s %s; strip reserve %.1f" % [what, app.phone_detent(),
		"on" if m["chip_on"] else "off", str(m["chip"]), "on" if m["strip_on"] else "off", str(m["strip"]),
		"on" if m["pad_on"] else "off", str(m["pad"]), app.phone_tool_pill_reserve()])
	return m


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	_k = app.phone_scale() if phone else 1.0
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = "afterdel_%s" % (OS.get_environment("SIX_TAG") if OS.get_environment("SIX_TAG") != "" else "run")
	ctx.log("form: %s, canvas %s, unit %.3f" % [form, str(ctx_root_size()), _k])
	await _past_welcome(ctx)
	if not phone:
		ctx.log("METRIC no peek detent, undo chip or tool strip on this form: nothing to check")
		return
	await _generate(ctx)
	app.select_domain("cartography")
	await ctx.wait(1.0)
	app.set_phone_detent("peek")
	await ctx.wait(1.0)
	var c: Dictionary = app.viewport.grid_at_view_centre()
	var li: int = bridge.label_create(float(c["gx"]), float(c["gy"]), "Testmark")
	_check(ctx, "a hand-placed label exists", li >= 0, str(li))
	app.viewport.refresh_annotations()
	await ctx.wait(1.0)
	var at := _rect(app.viewport).get_center()
	await _touch(ctx, at, at, 1, 0.9)   # the long press
	await ctx.wait(0.5)
	var pm = app._phone_menu
	_check(ctx, "the hold opened the card", bool(pm.peek_card_is_open()))
	var title: Label = pm.get("_peek_title")
	var hp := _rect(title).get_center()
	await _touch(ctx, hp, hp - Vector2(0, 0.4 * _vh()), 16)
	_check(ctx, "the card is raised (half)", String(pm.peek_detent()) == "half", String(pm.peek_detent()))
	var del: Button = null
	for wrap in pm.get("_peek_full_col").get_children():
		for b in wrap.get_children():
			if b is Button and (b as Button).text.begins_with("Delete label"):
				del = b
	_check(ctx, "the raised card carries a Delete label row", del != null)
	if del == null:
		return
	await _reveal(ctx, del)
	await _tap(ctx, _rect(del).get_center())
	await ctx.wait(2.0)
	_check(ctx, "the label is gone (Delete label ran)", not Array(bridge.label_list()).any(func(l): return String((l as Dictionary).get("text", "")) == "Testmark"), str(bridge.label_list().size()))
	await _cap(ctx, "after_delete")
	var m := _measure(ctx, "2 s after the delete")
	_check(ctx, "the tool strip is on screen at the peek detent (positive control)", bool(m["strip_on"]))
	_check(ctx, "the undo chip is on screen (a delete is undoable; positive control)", bool(m["chip_on"]))
	_check(ctx, "the zoom row is on screen (positive control)", bool(m["pad_on"]))
	if bool(m["strip_on"]) and bool(m["chip_on"]):
		_check(ctx, "the undo chip does not meet the tool strip", not (m["chip"] as Rect2).intersects(m["strip"]), "%s vs %s" % [str(m["chip"]), str(m["strip"])])
	if bool(m["strip_on"]) and bool(m["pad_on"]):
		_check(ctx, "the zoom row does not meet the tool strip", not (m["pad"] as Rect2).intersects(m["strip"]), "%s vs %s" % [str(m["pad"]), str(m["strip"])])
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])
