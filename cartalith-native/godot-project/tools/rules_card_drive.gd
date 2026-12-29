extends RefCounted
## The question about newer rules, second part (its check, 2026-12-24): the tick box can be seen, the card fits its text and its
## window, one undo brings the peak altitude back, and a run that does not come about leaves the project as it was. Run as
## `rules_question_drive.gd`, with the same RQ_SAVE, RQ_OUT and RQ_THEME, on desktop and phone.
## Steps:
##   1. unticked, a box has a frame of 3 : 1 or more on the card, and after a flip of the colours too (the theme is flipped back);
##   2. one old rule: its sentence is on the card whole, with nothing to scroll (desktop, tablet); the note on a doubted rule;
##   3. every rule: in a window 500 and 420 px high the answers stay inside (desktop);
##   4. refused for want of graphics memory, and failed in the worker (a debug library's seam): the settings, the answer and the
##      unsaved mark are as before, no undo step is left, and the question returns;
##   5. the land ticked: one undo brings `peak_m` back, redo takes it again.

var _fails := 0
var app: Node
var bridge
var _form := "desktop"
var _out := ""

func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])

func _click(ctx, c: Control) -> void:
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())
	await ctx.wait(0.5)

func _boxes() -> Dictionary:
	var out := {}
	for c in app.get_tree().root.find_children("Rule_*", "CheckBox", true, false):
		if c.is_visible_in_tree() and not c.get_window().is_queued_for_deletion():
			out[String(c.name).trim_prefix("Rule_")] = c
	return out

func _button(kinds: Array) -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) in kinds and b.is_visible_in_tree() and not String(b.name).begins_with("Rules"):
			return b
	return null

func _screen() -> Image:
	return app.get_viewport().get_texture().get_image()

func _shot(ctx, name: String) -> void:
	await ctx.wait(0.5)
	_screen().save_png(_out.path_join("%s_%s.png" % [_form, name]))

func _ask(ctx) -> Dictionary:
	app._run_pipeline()
	await ctx.wait(1.2)
	return _boxes()

func _cancel(ctx) -> void:
	await _click(ctx, _button(["quiet"]))
	await ctx.wait(0.5)

func _open(ctx, src: String, drop: Callable) -> void:
	var to := _out.path_join("rc_%s.zip" % _form)
	DirAccess.copy_absolute(src, to)
	bridge.world_dirty = false
	await app.open_project_busy(to)
	await ctx.wait(1.5)
	app._close_bank_offer()
	drop.call()

func _ran(ctx) -> void:
	await ctx.wait(0.3)
	while bridge.generating:
		await ctx.wait(0.3)
	await ctx.wait(2.0)

## The strongest contrast the pixels of an unticked box have with the card beside it.
func _frame_contrast(cb: CheckBox) -> float:
	var img := _screen()
	var r := DriveCtx.rect_of(cb)
	var s: float = r.size.y / cb.size.y
	var ground := img.get_pixelv(Vector2i(r.position + Vector2(-3.0 * s, r.size.y / 2)))
	var best := 1.0
	for x in range(0, int(14 * s)):   ## the box is 17 px wide: never as far as its name, whose letters would pass for the frame
		best = maxf(best, DccTheme.contrast(img.get_pixelv(Vector2i(r.position + Vector2(x, r.size.y / 2))), ground))
	return best

func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = OS.get_environment("RQ_OUT")
	var src := OS.get_environment("RQ_SAVE")
	DirAccess.make_dir_recursive_absolute(_out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	_form = "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	await ctx.wait(1.5)
	var dark := OS.get_environment("RQ_THEME") != "light"
	app.menus._apply_theme_mode("dark" if dark else "light")
	await ctx.wait(1.0)

	## 1 and 2: one old rule, made by taking every other new one through the shell's own path
	await _open(ctx, src, func() -> void: pass)
	_check(ctx, "the rest of the rules are taken", app.take_rules(PackedStringArray(["borders"])))
	app._rules_after_run(true)
	var boxes := await _ask(ctx)
	_check(ctx, "one box is asked, unticked as answered", boxes.keys() == ["borders"] and not boxes["borders"].button_pressed, str(boxes.keys()))
	if boxes.is_empty():
		ctx.log("RESULT FAIL")
		return
	await _shot(ctx, "one_box")
	var c1 := _frame_contrast(boxes["borders"])
	_check(ctx, "the unticked box is seen", c1 >= 3.0, "%.2f : 1" % c1)
	app.menus._apply_theme_mode("light" if dark else "dark")
	await ctx.wait(1.0)
	var c2 := _frame_contrast(boxes["borders"])
	_check(ctx, "and after a flip of the colours", c2 >= 3.0, "%.2f : 1" % c2)
	await _shot(ctx, "one_box_flipped")
	app.menus._apply_theme_mode("dark" if dark else "light")
	await ctx.wait(0.8)
	var scroll := boxes["borders"].get_parent().get_parent().get_parent() as ScrollContainer
	if _form != "phone":
		var bar := scroll.get_v_scroll_bar()   ## its page is what shows, the frame's margins taken off
		_check(ctx, "the card shows its text whole", not bar.visible and bar.page >= bar.max_value - 0.5, "%.0f of %.0f" % [bar.page, bar.max_value])
	await _cancel(ctx)

	## 2: doubt, on the engine's own answer for a project that only has a switch with a control off
	var note: AcceptDialog = preload("res://shell/regenerate_cards.gd").ask(app, {"ok": true, "kept": [], "lost": []}, [
		{"id": "rivers", "keys": PackedStringArray(["lake_balance"]), "ticked": false, "unsure": PackedStringArray(["lake_balance"])},
		{"id": "land", "keys": PackedStringArray(["hypsometry_earth"]), "ticked": true, "unsure": PackedStringArray(["passes.glacial"])}], func(_l): pass)
	await ctx.wait(1.0)
	var notes := note.find_children("Unsure*", "Label", true, false).map(func(l): return l.text)
	_check(ctx, "the card says what it is not sure of", notes.size() == 2 and notes[0].begins_with("Not ticked") and notes[1].contains("Glacial erosion"), str(notes))
	await _shot(ctx, "unsure")
	await _cancel(ctx)

	## 3
	await _open(ctx, src, func() -> void: pass)
	if _form == "desktop":
		for h in [500, 420]:
			DisplayServer.window_set_size(Vector2i(1280, h))
			await ctx.wait(1.0)
			await _ask(ctx)
			var view: Rect2 = Rect2(Vector2.ZERO, app.get_viewport().get_visible_rect().size)
			_check(ctx, "the answers are in a window %d high" % h, view.encloses(DriveCtx.rect_of(_button(["safe", "destructive_filled"]))) and view.encloses(DriveCtx.rect_of(_button(["quiet"]))), str(DriveCtx.rect_of(_button(["safe", "destructive_filled"]))))
			await _shot(ctx, "low_%d" % h)
			if h == 420:   ## and it grows back with the window, while it is open
				DisplayServer.window_set_size(Vector2i(1600, 900))
				await ctx.wait(1.0)
				var s2 := _boxes()["borders"].get_parent().get_parent().get_parent() as ScrollContainer
				_check(ctx, "the list grows back with the window", s2.size.y >= 379.0, "%.0f" % s2.size.y)
			await _cancel(ctx)

	## 4
	bridge.world_gen.set_params({"use_gpu": true})   ## the budget is asked only then; without it the run goes on the processor and works
	var before: Dictionary = bridge.param_snapshot()
	var asked := str(bridge.rules_question())
	var dirty: bool = bridge.world_dirty
	var steps: int = app.undo_groups.groups.size()
	bridge.world_gen.gpu_set_vram_fallback("fail_with_error")
	bridge.world_gen.gpu_set_vram_budget_gb(0.001)
	boxes = await _ask(ctx)
	boxes["roads"].button_pressed = false
	await _click(ctx, _button(["safe", "destructive_filled"]))
	await ctx.wait(1.0)
	_check(ctx, "a refused run ran nothing", not bridge.generating and bridge.last_summary.begins_with("Refused"), bridge.last_summary.left(40))
	_check(ctx, "it leaves the settings, the question and the unsaved mark as they were", bridge.param_snapshot() == before and str(bridge.rules_question()) == asked and bridge.world_dirty == dirty)
	_check(ctx, "and no undo step", app.undo_groups.groups.size() == steps and not app.undo_groups.wants_redo())
	bridge.world_gen.gpu_set_vram_budget_gb(0.0)
	bridge.world_gen.gpu_set_vram_fallback("cpu_tile_pass")
	bridge.world_gen.set_params({"use_gpu": false})
	before = bridge.param_snapshot()
	OS.set_environment("CARTALITH_FAIL_AT", "replay")   ## the seam of `_regenflow_probe.gd`'s leg `fail`
	await _ask(ctx)
	await _click(ctx, _button(["safe", "destructive_filled"]))
	await _ran(ctx)
	OS.set_environment("CARTALITH_FAIL_AT", "")
	_check(ctx, "a failed run holds the work, with the settings as they were", bridge.regenerate_held() and bridge.param_snapshot() == before and str(bridge.rules_question()) == asked)
	await _click(ctx, _button(["safe"]))   ## "Generate again" on the card after a failure
	await ctx.wait(1.0)
	boxes = _boxes()
	_check(ctx, "generating again asks again", boxes.size() == 8, str(boxes.keys()))

	## 5
	var peak: float = bridge.param_get("peak_m")
	await _click(ctx, _button(["safe", "destructive_filled"]))
	await _ran(ctx)
	var made: float = bridge.param_get("peak_m")
	_check(ctx, "the world came back, and the land has another peak", bridge.has_world and made != peak, "%.1f, was %.1f" % [made, peak])
	app.undo_last()
	await ctx.wait(0.8)
	_check(ctx, "one undo brings every setting back, the peak too", bridge.param_snapshot() == before, "peak %.1f" % bridge.param_get("peak_m"))
	app.redo_last()
	await ctx.wait(0.8)
	_check(ctx, "redo takes them again", bridge.param_get("peak_m") == made and bridge.param_get("peak_auto") == true and is_equal_approx(bridge.param_get("civ.border_friction"), 0.6), "peak %.1f" % bridge.param_get("peak_m"))
	ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
