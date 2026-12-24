extends RefCounted
## The question before Generate for a project made with older rules (owner, 2026-12-24: "Ask what new rules to apply with
## tick boxes"), in the real shell:
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/rules_question_drive.gd \
##       --dll DLL --out DIR --root ROOT --timeout 600 --fresh
## with RQ_SAVE = a project from before most rules (the repository's
## `crates/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip`) and RQ_OUT = a scratch folder. The save is
## copied; the fixture is never written. RQ_THEME = dark | light.
## Steps (each prints `ok` or `FAIL`):
##   1. opening it shows the card; its button opens the question, not a run; the card is not shown again;
##   2. the question: eight boxes at most, all ticked, inside the window, 44 dp on touch; None and All; Cancel changes nothing;
##   3. File > Generate world asks again; with the land's box unticked by a real click the run starts; the borders' rule is
##      on, the land's is off;
##   4. one undo puts every rule back as loaded;
##   5. saved and opened again: the question holds what is still old, unticked, and nothing else;
##   6. the engine's list of rules with a control (`rules_question.rs`, WITNESSES) is what the screen has;
##   7. Generate at another seed asks nothing (it makes another world, by today's rules).

var _fails := 0
var app: Node
var bridge
var _form := "desktop"
var _out := ""

## The rules of the boxes with a control in the WORLD dock. A literal copy of WITNESSES' first column.
const WITH_CONTROL := ["integrate_drainage", "tect.narrow_plate_base_blur", "passes.glacial", "volc.fill_edifice_pits",
	"climate.rain_bspline", "tect.orogen_relief", "volc.morphometry", "volc.kind_maar", "volc.kind_caldera",
	"volc.kind_supervolcano", "volc.kind_flood_basalt", "volc.kind_dome", "volc.lava_bench", "tect.high_ceiling",
	"volc.dry_active_craters", "volc.cinder_grid_law", "lake_balance", "peak_auto"]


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


func _named(n: String) -> Button:
	for b in app.get_tree().root.find_children(n, "Button", true, false):
		if b.is_visible_in_tree():
			return b
	return null


func _shot(ctx, name: String) -> void:
	await ctx.wait(0.6)
	app.get_viewport().get_texture().get_image().save_png(_out.path_join("%s_%s.png" % [_form, name]))


func _open(ctx, path: String) -> bool:
	var ok: bool = await app.open_project_busy(path)
	await ctx.wait(1.5)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	return ok


func _ran(ctx) -> bool:
	var t0 := Time.get_ticks_msec()
	while not bridge.generating and Time.get_ticks_msec() - t0 < 5000:
		await ctx.wait(0.05)
	if not bridge.generating:
		return false
	while bridge.generating:
		await ctx.wait(0.3)
	await ctx.wait(2.0)
	return true


func _ask(ctx) -> Dictionary:
	if _form == "desktop":
		for pressed in [true, false]:
			var ev := InputEventKey.new()
			ev.keycode = KEY_R
			ev.physical_keycode = KEY_R
			ev.ctrl_pressed = true
			ev.pressed = pressed
			Input.parse_input_event(ev)
			await ctx.wait(0.1)
	else:
		app._world_workspace()._regenerate_live()   ## what the MENU row, the dock and the dials call
	await ctx.wait(1.0)
	return _boxes()


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = OS.get_environment("RQ_OUT")
	var src := OS.get_environment("RQ_SAVE")
	if _out == "" or src == "":
		ctx.error("RQ_OUT and RQ_SAVE are required")
		return
	DirAccess.make_dir_recursive_absolute(_out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	_form = "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	var theme := OS.get_environment("RQ_THEME")
	if theme != "" and DccTheme.is_dark() != (theme == "dark"):
		app.menus._apply_theme_mode(theme)
		await ctx.wait(1.0)
	await ctx.wait(1.5)
	var old := _out.path_join("old_%s.zip" % _form)
	_check(ctx, "the old project is copied for the run", DirAccess.copy_absolute(src, old) == OK)
	_check(ctx, "it opens", await _open(ctx, old))

	## 1
	var card := app.get_node_or_null("BankSitesOffer") as Control
	_check(ctx, "the card is shown at opening", card != null)
	if card == null:
		ctx.log("RESULT FAIL")
		return
	await _shot(ctx, "card")
	var before: Dictionary = bridge.param_snapshot()
	var engine: Array = bridge.rules_question()
	await _click(ctx, card.find_child("BankSitesOfferYes", true, false))
	await ctx.wait(1.0)
	var boxes := _boxes()
	_check(ctx, "its button opens the question, and no run", boxes.size() > 0 and not bridge.generating)
	_check(ctx, "the card is gone", app.get_node_or_null("BankSitesOffer") == null)

	## 2
	_check(ctx, "the boxes are the engine's, eight at most", boxes.size() == engine.size() and boxes.size() <= 8 and boxes.has("borders") and boxes.has("land"), ", ".join(boxes.keys()))
	_check(ctx, "all are ticked", boxes.values().all(func(c): return c.button_pressed))
	var win: Window = boxes["borders"].get_window()
	var fits: Rect2 = Rect2(win.position, win.size)
	_check(ctx, "the question is inside the window", _form == "phone" or (fits.position.x >= 0 and fits.position.y >= 0 and fits.end.x <= size.x and fits.end.y <= size.y), str(fits))
	var ok_button := _button(["safe", "destructive_filled"])
	_check(ctx, "its answer is on the screen", ok_button != null and win.get_visible_rect().encloses(ok_button.get_global_rect()), str(ok_button.get_global_rect()) if ok_button != null else "")
	if _form != "desktop":
		_check(ctx, "a box is 44 dp tall or more", boxes["borders"].size.y >= 43.5, "%.1f" % boxes["borders"].size.y)
	var wide := 0
	for c in boxes.values():
		wide += int(c.get_global_rect().end.x > win.get_visible_rect().size.x + 0.5)
	_check(ctx, "no box runs past the card", wide == 0)
	await _shot(ctx, "question")
	var scroll := boxes["borders"].get_parent().get_parent().get_parent() as ScrollContainer
	if scroll != null:
		scroll.scroll_vertical = 100000
		await _shot(ctx, "question_end")
		scroll.scroll_vertical = 0
		await ctx.wait(0.3)
	await _click(ctx, _named("RulesNone"))
	_check(ctx, "None unticks all", boxes.values().all(func(c): return not c.button_pressed))
	await _click(ctx, _named("RulesAll"))
	_check(ctx, "All ticks all", boxes.values().all(func(c): return c.button_pressed))
	await _click(ctx, boxes["borders"])
	_check(ctx, "a click unticks one", not boxes["borders"].button_pressed and boxes["towns"].button_pressed)
	var dirty: bool = bridge.world_dirty
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) == "quiet" and b.text == "Cancel" and b.is_visible_in_tree():
			await _click(ctx, b)
			break
	await ctx.wait(1.0)
	ctx.log("     after Cancel: params %s dirty %s run %s boxes %d" % [bridge.param_snapshot() == before, bridge.world_dirty == dirty, bridge.generating, _boxes().size()])
	_check(ctx, "Cancel changes nothing", bridge.param_snapshot() == before and bridge.world_dirty == dirty and not bridge.generating and _boxes().is_empty() and str(bridge.rules_question()) == str(engine))

	## 3
	boxes = await _ask(ctx)
	_check(ctx, "Generate world asks, with every box ticked again", boxes.size() == engine.size() and boxes.values().all(func(c): return c.button_pressed))
	(boxes["land"].get_parent().get_parent().get_parent() as ScrollContainer).ensure_control_visible(boxes["land"])
	await ctx.wait(0.4)
	await _click(ctx, boxes["land"])
	_check(ctx, "the land's box is unticked", not boxes["land"].button_pressed)
	DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
	_check(ctx, "the answer runs it", await _ran(ctx))
	_check(ctx, "the borders follow the land", is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.6) and not bridge.province_lines().is_empty(), "%d lines" % bridge.province_lines().size())
	_check(ctx, "the land kept its rules", bridge.param_get("tect.belt_causal") == false and bridge.param_get("volc.morphometry") == before["volc.morphometry"])

	## 4
	var set_now: Dictionary = bridge.param_snapshot()
	_check(ctx, "Undo names it", app.undo_groups.undo_label().contains("New rules"), app.undo_groups.undo_label())
	app.undo_last()
	await ctx.wait(1.0)
	_check(ctx, "one undo puts every rule back", bridge.param_get("civ.border_friction") == 0.0 and bridge.param_get("civ.merge_ways") == false)
	app.redo_last()
	await ctx.wait(1.0)
	_check(ctx, "and redo takes them again", bridge.param_snapshot() == set_now)

	## 5
	var saved := _out.path_join("answered_%s.zip" % _form)
	_check(ctx, "the project saves", bridge.save_project(saved))
	_check(ctx, "it opens again", await _open(ctx, saved))
	_check(ctx, "no card at opening: every key is in the file", app.get_node_or_null("BankSitesOffer") == null)
	boxes = await _ask(ctx)
	_check(ctx, "Generate asks only for the land, unticked as it was left", boxes.keys() == ["land"] and not boxes["land"].button_pressed, str(boxes.keys()))
	await _shot(ctx, "question_again")
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) == "quiet" and b.text == "Cancel" and b.is_visible_in_tree():
			await _click(ctx, b)
			break

	## 6
	var shown := []
	for r in engine:
		for k in r["keys"]:
			if DccWidgets.param_control(app.get_tree(), k) != null:
				shown.append(k)
	var strangers := shown.filter(func(k): return not WITH_CONTROL.has(k))
	_check(ctx, "every rule with a control on the screen is in the engine's list", strangers.is_empty() and (shown.size() > 0 or _form == "phone"), "%d shown, strangers %s" % [shown.size(), strangers])

	## 7
	app.new_world_dialog.seed_input.value = int(bridge.world_gen.get_seed()) + 1
	_check(ctx, "another seed is another world: it takes today's rules unasked", bridge.rules_question().is_empty())
	app.new_world_dialog.seed_input.value = int(bridge.world_gen.get_seed())
	_check(ctx, "and the project's own seed is asked", bridge.rules_question().size() == 1)
	ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
