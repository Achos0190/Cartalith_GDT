extends RefCounted
## The question before Generate for a project made with older rules (owner, 2026-12-24: "Ask what new rules to apply with
## tick boxes"), in the real shell:
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/rules_question_drive.gd \
##       --dll DLL --out DIR --root ROOT --timeout 600 --fresh
## with RQ_OLD = the repository's `crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl` (a project of a
## release before today's land rules, with every rule the boxes ask about), and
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
## Ruling LC item 78, the older project's warning ("older" below; steps 2, 3 and 5 also check it on the question):
##   8. a world made in this session is generated again without a question, and its save is not warned; the same save
##      with its land record taken out (as a release up to v.26.12.24 wrote one) has no box and nothing to lose, so
##      Generate shows a card of its own with the warning; Cancel leaves the map as it is; after its Generate no warning;
##      the same save with a removed rule written in as off is warned too, and not after its Generate;
##   9. RQ_OLD, which has no box: Generate shows a card with the warning and no run; Cancel leaves the map as it is; it is
##      still warned after a save without a Generate; after the Generate it is not, also after saving and opening.
## Ruling LC item 81, a map that no Generate gives again (`_replaced`; alone with RQ_PART = replaced):
##  10. a region cut from a world of today and an imported picture, each made in this session: every way to Generate shows one
##      card that says so, and no run; Cancel, Escape and the close box leave the map as it is; saved and opened again it is
##      still asked, the picture (whose land then counts as older too) by one card that says both; with a label on it the same card
##      lists what is lost; after its Generate the world is an ordinary one, and the next Generate asks nothing.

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


## The button in view whose text begins with `text`.
func _named_text(text: String) -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if b.text.to_lower().begins_with(text.to_lower()) and b.is_visible_in_tree():
			return b
	return null


func _shot(ctx, name: String) -> void:
	await ctx.wait(0.6)
	app.get_viewport().get_texture().get_image().save_png(_out.path_join("%s_%s.png" % [_form, name]))


## The older project's warning, when a card shows it.
func _warning() -> Label:
	for l in app.get_tree().root.find_children("LandWarning", "Label", true, false):
		if l.is_visible_in_tree() and not l.get_window().is_queued_for_deletion():
			return l
	return null


## What a Cancel must leave as it was: the engine's digest of the map and settings, and the world's own count.
func _map() -> String:
	return "%s %d" % [bridge.world_gen.edit_state_digest(), bridge.world_epoch]


## The warning is on the card, every line of it shown, inside the window and above the answers, which are on the screen and
## on touch 44 dp tall or more.
func _check_warning(ctx, what: String) -> void:
	var l := _warning()
	_check(ctx, "%s: the warning is shown" % what, l != null)
	if l == null:
		return
	var view: Rect2 = l.get_window().get_visible_rect()
	var r := l.get_global_rect()
	_check(ctx, "%s: all of it, inside the card's window" % what, view.encloses(r) and l.get_visible_line_count() == l.get_line_count() and l.get_line_count() > 0 and r.size.y >= l.get_combined_minimum_size().y - 0.5,
		"%s in %s, %d of %d lines" % [r, view, l.get_visible_line_count(), l.get_line_count()])
	var ok_button := _button(["safe", "destructive_filled"])
	var cancel := _cancel_button()
	_check(ctx, "%s: both answers are on the screen" % what, ok_button != null and cancel != null and view.encloses(ok_button.get_global_rect()) and view.encloses(cancel.get_global_rect()) and r.end.y <= ok_button.get_global_rect().position.y)
	if _form != "desktop" and ok_button != null and cancel != null:
		_check(ctx, "%s: both answers are 44 dp tall or more" % what, ok_button.size.y >= 43.5 and cancel.size.y >= 43.5, "%.1f %.1f" % [ok_button.size.y, cancel.size.y])


func _cancel_button() -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) == "quiet" and b.text == "Cancel" and b.is_visible_in_tree():
			return b
	return null


func _cancel(ctx) -> void:
	var b := _cancel_button()
	if b != null:
		await _click(ctx, b)
	await ctx.wait(1.0)


## A press of Generate: the dock's own button by a real click where it is on the screen, else as `_ask` does.
func _press(ctx) -> void:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		var at: Rect2 = b.get_global_rect()
		if b.text == "Generate world" and b.is_visible_in_tree() and b.get_window() == app.get_window() and not b.disabled and app.get_viewport().get_visible_rect().encloses(at) and at.size.y > 0:
			ctx.log("     pressed the dock's Generate world button")
			await DriveCtx.click(ctx, at.get_center())
			await ctx.wait(1.0)
			return
	await _ask(ctx)


## `src` with one change to one member of the save: `pattern` (a Python regex) replaced by `repl`, once. Done by
## Python's `zipfile` in append mode, which leaves the other members' bytes alone (they are zstd, which Godot's
## `ZIPReader` cannot read). False unless the pattern was there. `'` in `pattern` and `repl` stands for `"`: Godot on
## Windows loses a double quote inside an argument, and drops an empty argument altogether.
func _rewritten(src: String, dst: String, member: String, pattern: String, repl: String) -> bool:
	var code := "\n".join([
		"import re,shutil,sys,zipfile",
		"src, dst, member = sys.argv[1:4]",
		"pattern, repl = (a.replace(chr(39), chr(34)) for a in (sys.argv[4:6] + [''])[:2])",
		"shutil.copy(src, dst)",
		"z = zipfile.ZipFile(dst, 'a')",
		"new, n = re.subn(pattern, repl, z.read(member).decode(), count=1)",
		"z.filelist = [i for i in z.filelist if i.filename != member]",
		"del z.NameToInfo[member]",
		"z.writestr(member, new, zipfile.ZIP_DEFLATED)",
		"z.close()",
		"sys.exit(0 if n == 1 else 1)"])
	return OS.execute("python", ["-I", "-c", code, ProjectSettings.globalize_path(src), ProjectSettings.globalize_path(dst), member, pattern, repl]) == 0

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


## Every card with a warning or a list of losses that is up: a second one behind the first counts too.
func _cards() -> Array:
	return app.get_tree().root.find_children("*", "AcceptDialog", true, false).filter(func(d):
		return d.visible and not d.is_queued_for_deletion() and d.title in ["Replace this map?", "Regenerate this world?", "New land for this world", "New rules for this world"])


## A real key, as `_ask`'s Ctrl+R.
func _key(ctx, code: Key, ctrl: bool) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.ctrl_pressed = ctrl
		ev.pressed = pressed
		Input.parse_input_event(ev)
		await ctx.wait(0.1)
	await ctx.wait(1.0)


## The one card is up, says `words` first, and nothing runs.
func _check_replace(ctx, what: String, words: String) -> bool:
	var cards := _cards()
	var said := _warning().text if _warning() != null else "none"
	_check(ctx, "%s: one card, and no run" % what, cards.size() == 1 and cards[0].title == "Replace this map?" and not bridge.generating, str(cards.map(func(d): return d.title)))
	_check(ctx, "%s: it says what happens" % what, said == words, said)
	return cards.size() == 1


## Answers the card with a real click on its Generate, and waits for the world.
func _go_on(ctx, what: String) -> void:
	var b := _button(["safe", "destructive_filled"])
	if b != null:
		DriveCtx.click(ctx, DriveCtx.rect_of(b).get_center())
	_check(ctx, "%s: its Generate runs" % what, await _ran(ctx))
	_check(ctx, "%s: an ordinary world now, so nothing is owed" % what, not bridge.regenerate_plan().has("replaces") and not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	var epoch: int = bridge.world_epoch
	app._world_workspace()._regenerate_live()
	var asked := not _cards().is_empty()
	await _ran(ctx)   ## a small world can be done before this looks, so the count of worlds is what tells
	_check(ctx, "%s: and the next Generate asks nothing" % what, not asked and _cards().is_empty() and bridge.world_epoch == epoch + 1, "asked %s, worlds %d" % [asked, bridge.world_epoch - epoch])


## A small world of today, then a piece cut out of it, both made in this session.
func _cut(ctx) -> void:
	bridge.generate({"seed": 24601, "width_km": 640.0, "grid_w": 128, "grid_h": 96, "sea_level": 0.5}, true)
	await _ran(ctx)
	bridge.region_set(30.0, 20.0, 60.0, 45.0)
	bridge.region_new_world(128)
	_check(ctx, "a piece is cut out of a world of today", await _ran(ctx) and bridge.regenerate_plan().get("replaces") == "region", str(bridge.regenerate_plan()))


func _replaced(ctx) -> void:
	const CUT := "This map was cut out of another one. Generate replaces it with a different map. Cancel keeps the open map as it is."
	const PICTURE := "This map was made from an imported picture. Generate replaces it with a different map. Cancel keeps the open map as it is."
	const BOTH := "This map was made from an imported picture. Generate replaces it with a different map, made by today's rules. Cancel keeps the open map as it is."
	await _cut(ctx)
	_check(ctx, "New World's Create asks for itself: the piece is unsaved", bridge.unsaved_work())
	await _press(ctx)
	if await _check_replace(ctx, "the cut piece", CUT):
		await _check_warning(ctx, "the cut piece")
		var says := " ".join(_cards()[0].find_children("*", "Label", true, false).map(func(l): return l.text))
		_check(ctx, "the cut piece: the advice is to save, not that the work is kept", says.contains("Save the project first") and not says.contains("is kept"), says)
		await _shot(ctx, "replace_cut")
	var map := _map()
	await _cancel(ctx)
	_check(ctx, "Cancel leaves the map as it is", _cards().is_empty() and not bridge.generating and _map() == map, map)

	## Every other way to a Generate, each closed another way.
	var ws = app._world_workspace()
	var ways := {
		"Ctrl+R twice": func():
			await _key(ctx, KEY_R, true)
			await _key(ctx, KEY_R, true),
		"the menu row": func(): await DriveCtx.menu_open(ctx, "File", "Generate world"),
		"the menu row's command (palette, quick bar)": func(): app.menus._on_world(DccMenus.ID_WORLD_RUN_PIPELINE),
		"a switch of the dock": func(): ws._on_bool_row_changed(bool(bridge.param_get("integrate_drainage")), "integrate_drainage", 0),
		"the tool bar": func(): app._run_pipeline(),
		"the assistant's Apply": func(): app.assistant_window._regenerate_after_apply("generate"),
	}
	for way in ways:
		if way == "Ctrl+R twice" and _form != "desktop":
			continue
		map = _map()
		await ways[way].call()
		await ctx.wait(1.0)
		if await _check_replace(ctx, way, CUT):
			if way == "the tool bar":
				await _click(ctx, _cards()[0].find_children("*", "Button", true, false).filter(func(b): return b.text == "✕")[0])
			else:
				await _key(ctx, KEY_ESCAPE, false)
		_check(ctx, "%s: closed, and the map as it was" % way, _cards().is_empty() and not bridge.generating and _map() == map, "%s %s" % [_map(), map])

	var cut := _out.path_join("cut_%s.zip" % _form)
	_check(ctx, "the piece is saved", bridge.save_project(cut))
	_check(ctx, "and opened", await _open(ctx, cut))
	await _press(ctx)
	await _check_replace(ctx, "the piece saved and opened", CUT)
	await _go_on(ctx, "the piece saved and opened")

	## With the user's work on it: the card that lists what is lost, with the same words on top and not twice.
	await _cut(ctx)
	_check(ctx, "a label is placed", bridge.label_create(20.0, 20.0, "Mine") >= 0)
	await _press(ctx)
	if await _check_replace(ctx, "with a label on it", CUT):
		await _check_warning(ctx, "with a label on it")
		var texts := " ".join(_cards()[0].find_children("*", "Label", true, false).map(func(l): return l.text))
		_check(ctx, "it lists the label as lost, and says once where the map came from", texts.contains("This is lost if you go on:") and texts.contains("1 label") and texts.count("cut out of another one") == 1, texts)
		await _shot(ctx, "replace_cut_with_work")
	await _go_on(ctx, "with a label on it")

	var heights := Image.create(96, 64, false, Image.FORMAT_RGB8)
	for y in 64:
		for x in 96:
			heights.set_pixel(x, y, Color.from_hsv(0.0, 0.0, 0.9 - Vector2(x - 48, y - 32).length() / 60.0))
	var png := _out.path_join("heights_%s.png" % _form)
	heights.save_png(png)
	bridge.import_heightmap(png, {"seed": 5, "width_km": 640.0, "grid_w": 128})
	_check(ctx, "a picture is imported", await _ran(ctx) and bridge.regenerate_plan().get("replaces") == "import", str(bridge.regenerate_plan()))
	await _press(ctx)
	if await _check_replace(ctx, "the picture", PICTURE):
		await _shot(ctx, "replace_picture")
	map = _map()
	await _cancel(ctx)
	_check(ctx, "Cancel leaves the picture's map as it is", _cards().is_empty() and not bridge.generating and _map() == map, map)
	var picture := _out.path_join("picture_%s.zip" % _form)
	_check(ctx, "it is saved", bridge.save_project(picture))
	_check(ctx, "and opened", await _open(ctx, picture))
	_check(ctx, "its land counts as older too", bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	await _press(ctx)
	if await _check_replace(ctx, "the picture saved and opened", BOTH):
		await _check_warning(ctx, "the picture saved and opened")
		await _shot(ctx, "replace_picture_older")
	await _go_on(ctx, "the picture saved and opened")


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
	if OS.get_environment("RQ_PART") == "replaced":
		if _named_text("Continue without a world") != null:   ## the desktop's and the tablet's first screen lies over the shell
			await _click(ctx, _named_text("Continue without a world"))
		await _replaced(ctx)
		ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
		return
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
	await _check_warning(ctx, "the question")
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
	var map := _map()
	await _cancel(ctx)
	_check(ctx, "Cancel leaves the map as it is", _map() == map, map)
	ctx.log("     after Cancel: params %s dirty %s run %s boxes %d" % [bridge.param_snapshot() == before, bridge.world_dirty == dirty, bridge.generating, _boxes().size()])
	_check(ctx, "Cancel changes nothing", bridge.param_snapshot() == before and bridge.world_dirty == dirty and not bridge.generating and _boxes().is_empty() and str(bridge.rules_question()) == str(engine))

	## 3
	boxes = await _ask(ctx)
	_check(ctx, "Generate world asks, with every box ticked again", boxes.size() == engine.size() and boxes.values().all(func(c): return c.button_pressed))
	(boxes["land"].get_parent().get_parent().get_parent() as ScrollContainer).ensure_control_visible(boxes["land"])
	await ctx.wait(0.4)
	await _check_warning(ctx, "the question at the land box")
	await _shot(ctx, "warning")
	await _click(ctx, boxes["land"])
	_check(ctx, "the land's box is unticked", not boxes["land"].button_pressed)
	DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
	_check(ctx, "the answer runs it", await _ran(ctx))
	_check(ctx, "the borders follow the land", is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.6) and not bridge.province_lines().is_empty(), "%d lines" % bridge.province_lines().size())
	_check(ctx, "the land kept its rules", bridge.param_get("volc.morphometry") == before["volc.morphometry"])
	_check(ctx, "the land is today's now: no warning is owed", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))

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
	_check(ctx, "and without the warning, saved and opened after the Generate", _warning() == null)
	await _shot(ctx, "question_again")
	await _cancel(ctx)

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
	## 8
	app.new_world_dialog.seed_input.value = int(bridge.world_gen.get_seed()) + 7
	app._world_workspace()._regenerate_live()
	await ctx.wait(0.5)
	if _cancel_button() != null:   ## the old project's work goes with another world, if it has any
		DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
	_check(ctx, "another world is made", await _ran(ctx))
	app._world_workspace()._regenerate_live()
	await ctx.wait(0.3)
	_check(ctx, "made in this session: generated again with no question", _warning() == null and _boxes().is_empty() and await _ran(ctx))
	var fresh := _out.path_join("fresh_%s.zip" % _form)
	_check(ctx, "it saves", bridge.save_project(fresh))
	_check(ctx, "today's own save opens", await _open(ctx, fresh))
	_check(ctx, "and is not warned", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	## The same save without the land record, as a release wrote it: no box to tick and nothing to lose, so a card of its own.
	var plain := _out.path_join("plain_%s.zip" % _form)
	## (The pattern takes the record and the comma on one side of it, so the member stays JSON.)
	_check(ctx, "its land record is taken out", _rewritten(fresh, plain, "project.json", ",\\s*'sea_floor_settled': *true|'sea_floor_settled': *true,?", ""))
	_check(ctx, "the one without the record opens", await _open(ctx, plain))
	_check(ctx, "it has no box", bridge.rules_question().is_empty(), str(bridge.rules_question()))
	await _press(ctx)
	_check(ctx, "Generate shows a card, and no run", _warning() != null and _boxes().is_empty() and not bridge.generating)
	await _check_warning(ctx, "the card of its own")
	_check(ctx, "its title says what it is", _warning() != null and _warning().get_window().title == "New land for this world", "none" if _warning() == null else _warning().get_window().title)
	await _shot(ctx, "card_only")
	var still := _map()
	await _cancel(ctx)
	_check(ctx, "Cancel leaves the map as it is", _warning() == null and not bridge.generating and _map() == still, still)
	await _press(ctx)
	if _warning() != null:
		DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
	_check(ctx, "its Generate runs", await _ran(ctx))
	_check(ctx, "and no warning is owed after it", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	## The other sign: the record is there, and a rule RR-5 took out is held off. The confirmed Generate has to clear it,
	## with no box for the answer to hang on.
	var off := _out.path_join("off_%s.zip" % _form)
	_check(ctx, "a removed rule is written in as off", _rewritten(fresh, off, "params.json", "('volc\\.count': *[0-9]+,)", "\\1 'volc.height_limit': false,"))
	_check(ctx, "it opens with the record", await _open(ctx, off))
	_check(ctx, "and has no box either", bridge.rules_question().is_empty(), str(bridge.rules_question()))
	await _press(ctx)
	_check(ctx, "it is warned", _warning() != null and not bridge.generating)
	if _warning() != null:
		DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
	_check(ctx, "it runs", await _ran(ctx))
	_check(ctx, "and the sign is gone", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))

	## 9
	var real := _out.path_join("real_%s.zip" % _form)
	_check(ctx, "the release's project is copied", DirAccess.copy_absolute(OS.get_environment("RQ_OLD"), real) == OK)
	_check(ctx, "it opens", await _open(ctx, real))
	_check(ctx, "no box to tick", bridge.rules_question().is_empty(), str(bridge.rules_question()))
	await _press(ctx)
	_check(ctx, "Generate shows a card, and no run", _warning() != null and _boxes().is_empty() and not bridge.generating)
	await _check_warning(ctx, "the release's project")
	ctx.log("     its card: %s; the plan: %s" % [_warning().get_window().title if _warning() != null else "none", bridge.regenerate_plan()])
	await _shot(ctx, "real")
	map = _map()
	await _cancel(ctx)
	_check(ctx, "Cancel leaves its map as it is", _warning() == null and not bridge.generating and _map() == map, map)
	var kept := _out.path_join("real_saved_%s.zip" % _form)
	_check(ctx, "saved without a Generate", bridge.save_project(kept))
	_check(ctx, "and opened", await _open(ctx, kept))
	await _press(ctx)
	_check(ctx, "it is still warned", _warning() != null and not bridge.generating)
	if _warning() != null:
		DriveCtx.click(ctx, DriveCtx.rect_of(_button(["safe", "destructive_filled"])).get_center())
		_check(ctx, "its Generate runs", await _ran(ctx))
	_check(ctx, "after it: no warning is owed", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	await _press(ctx)
	_check(ctx, "and the next Generate shows none", _warning() == null)
	await _cancel(ctx)
	await _ran(ctx)
	var done := _out.path_join("real_done_%s.zip" % _form)
	_check(ctx, "it saves again", bridge.save_project(done))
	_check(ctx, "and opens again", await _open(ctx, done))
	_check(ctx, "not warned after saving and opening", not bridge.regenerate_plan().has("older_land"), str(bridge.regenerate_plan()))
	await _replaced(ctx)
	ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
