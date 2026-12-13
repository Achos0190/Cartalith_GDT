extends RefCounted
## The desktop stand-in for the Pad 3 findings of 2026-12-13 (build v.26.12.13-001,
## `cartalith-native/docs/evidence/device-pad-2026-12-13/README.md`, finding A and "New defects" 1, 2 and 4):
##
##   1. a uniform ~3.0 s between a tap and its frame on the vault's note select, the new-note form, Create and the
##      Assistant chip, but not on a tab switch, Open to edit or the Factions chip;
##   2. a note with a Markdown table logged 46 `rich_text_label.cpp` errors (`push_cell`, `set_cell_border_color`,
##      `set_cell_padding`) on every open;
##   3. `get_local_mouse_position: get_viewport() is null` on each note select;
##   4. the Create button kept the suggested file name after the Path was edited; Open to edit / Centre on map wider
##      than the window; the popup list rows 20 dp.
##
## It runs the Pad's actions in the REAL shell (`fennara_drive.py GODOT --shell tablet|desktop|phone
## res://tools/pad_lag_drive.gd --root C:/cw/<own> --fresh`) through real input, with the vault connected through the
## real SAF handler over `tools/saf_fs_driver.gd` (a desktop vault never reaches the handler, `MISTAKES.md`), and logs
## per action: the provider calls, the main-thread time, and **every text field that took or lost the keyboard focus**
## (a `LineEdit` / `TextEdit` `focus_entered` / `focus_exited`). On Android each of those is a soft-keyboard request
## (Godot's `LineEdit`/`TextEdit` call `DisplayServer.virtual_keyboard_show` on focus-in and `_hide` on focus-out), which
## is the factor the slow set shares and the fast set lacks (the table in `docs/evidence/pad-lag-2026-12-13/`).
## Each action also prints `PADLAG BEGIN/END <name>` to stdout, so the Godot errors in the same log can be attributed.
##
## The vault is a scratch folder (`PADLAG_VAULT`, written here); it never opens the owner's vault, never saves a world.
const FsDriver := preload("res://tools/saf_fs_driver.gd")
const Connect := preload("res://shell/vault_saf_connect.gd")
const URI := "content://com.android.externalstorage.documents/tree/primary%3APadLagVault"
var _fails := 0
var _drv
## Every text-field focus change since the last `_action` began: "+Name(Class)" for in, "-Name(Class)" for out.
var _focus_log: Array = []
## Godot's own error lines (`push_error`, `ERR_FAIL_*` in the engine) since the last `_action` began, as
## "file:line message"; caught through `OS.add_logger` (Godot 4.5+), so a drive can attribute them to an action.
var _errors: Array = []
var _last_errors: Array = []


## Collects every engine error into the drive's `_errors` (thread-safe enough for a drive: appended under a mutex).
class ErrCatch extends Logger:
	var sink: Array
	var lock := Mutex.new()
	func _log_error(function: String, file: String, line: int, code: String, rationale: String, _editor_notify: bool, _error_type: int, _script_backtrace: Array[ScriptBacktrace]) -> void:
		lock.lock()
		sink.append("%s:%d %s %s" % [file.get_file(), line, function, rationale if rationale != "" else code])
		lock.unlock()


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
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


## Watches one text field's focus. Idempotent (meta mark), so the walk and `node_added` may both reach a field.
func _watch(n: Node) -> void:
	if not (n is LineEdit or n is TextEdit) or n.has_meta("_padlag_w"):
		return
	n.set_meta("_padlag_w", true)
	var tag := "%s(%s)" % [n.name, n.get_class()]
	(n as Control).focus_entered.connect(func(): _focus_log.append("+" + tag))
	(n as Control).focus_exited.connect(func(): _focus_log.append("-" + tag))


func _walk(n: Node) -> void:
	_watch(n)
	for c in n.get_children(true):
		_walk(c)


## Runs `body` (real input), then logs provider calls, the ms, and the text-focus changes it caused.
## Returns the focus changes so a check can test them.
func _action(ctx, name: String, body: Callable) -> Array:
	_focus_log.clear()
	_errors.clear()
	if _drv != null:
		_drv.calls.clear()
	print("PADLAG BEGIN %s" % name)
	var t0 := Time.get_ticks_msec()
	await body.call()
	var ms := Time.get_ticks_msec() - t0
	await ctx.wait(0.6)   ## deferred focus grabs (`grab_focus.call_deferred`) land inside the action they belong to
	print("PADLAG END %s" % name)
	var c: Dictionary = _drv.calls if _drv != null else {}
	ctx.log("ACTION %s: text_focus=%s children=%d read=%d ms=%d errors=%d" % [name, str(_focus_log), int(c.get("children", 0)),
		int(c.get("read", 0)), ms, _errors.size()])
	for e in _errors.slice(0, 6):
		ctx.log("   error: %s" % e)
	_last_errors = _errors.duplicate()
	return _focus_log.duplicate()


## The centre of a Tree row in click space (the root canvas, as `DriveCtx.rect_of`).
func _row_point(tree: Tree, item: TreeItem) -> Vector2:
	var k := tree.get_tree().root.content_scale_factor
	var r := tree.get_item_area_rect(item)
	return Transform2D(0.0, Vector2(k, k), 0.0, Vector2.ZERO) * (tree.get_screen_transform() * r.get_center())


func _has(errs: Array, word: String) -> bool:
	return errs.any(func(e): return String(e).contains(word))


func _all_in(text: String, words: Array) -> bool:
	return words.all(func(w): return text.contains(String(w)))


func _click_ctl(ctx, c: Control) -> void:
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())


func _tree_item(tree: Tree, rel: String) -> TreeItem:
	var stack: Array = [tree.get_root()]
	while not stack.is_empty():
		var it: TreeItem = stack.pop_back()
		if it == null:
			continue
		if str(it.get_metadata(0)) == rel:
			return it
		for ch in it.get_children():
			stack.append(ch)
	return null


func _browse_tree(vw) -> Tree:
	for t in vw.find_children("*", "Tree", true, false):
		if (t as Tree).is_visible_in_tree():
			return t
	return null


func _make_vault(dir: String) -> void:
	DirAccess.make_dir_recursive_absolute(dir + "/Places")
	var notes := {
		"Places/Harrowmere.md": "# Harrowmere\n\nA market town on the Tarn.\n",
		"Places/Ostrel.md": "# Ostrel\n\nThe library city.\n",
		## The Pad's table note (The Seven Wardens): a pipe table with a wikilink and its alias in a cell, emphasis,
		## a code span, a short row, and the row that broke it on the Pad: a wikilink whose name holds an apostrophe
		## ("Lumen's Character Sheet"), with rows after it (the cells that logged the errors).
		"The Seven Wardens.md": "# The Seven Wardens\n\n| Warden | Seat | Note |\n|---|:-:|--:|\n| **Aldric** | [[Harrowmere]] | first |\n| *Maren* | [[Ostrel\\|the library]] | `sworn` |\n| Aereth | Present at [[Ostrel]]. See: [[Lumen's Character Sheet]] | |\n| Corvan | Tarn |\n| Rhoen | Ren | last |\n\nAfter the table.\n",
		## A field line that is a sentence, as the Pad's note had (`f03_filter2.jpg`): its chip ran wider than the window.
		"Plain.md": "# Plain\n\n**Type:** Ruin\n**The note itself is an empty template.**: \"Druanvi's Ruin's\" has only placeholder fields (type, location, population, history, governance, and so on) with nothing filled in, so it gives me no details to work from.\n\nNo table here.\n",
	}
	for rel in notes:
		var f := FileAccess.open(dir + "/" + rel, FileAccess.WRITE)
		f.store_string(notes[rel])
		f.close()


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var form := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	ctx.log("form: %s  touch=%s  low_processor=%s" % [form, str(DccTheme.is_touch()), str(OS.low_processor_usage_mode)])
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(1.0)
	var vault := OS.get_environment("PADLAG_VAULT")
	_check(ctx, "a scratch vault folder under C:/cw was given", vault.begins_with("C:/cw/"), vault)
	if _fails > 0:
		return
	_make_vault(vault)
	var catcher := ErrCatch.new()
	catcher.sink = _errors
	OS.add_logger(catcher)
	_walk(app.get_tree().root)
	app.get_tree().node_added.connect(_watch)
	var vw = app.vault_window
	app.bridge.vault_disconnect()
	_drv = FsDriver.new(vault)
	var c: Dictionary = Connect.connect_with_driver(app.bridge, URI, "PadLagVault", _drv)
	_check(ctx, "connected through the SAF handler", bool(c.get("ok", false)), str(c))

	await _action(ctx, "browse open", func():
		app.open_vault_browse()
		await ctx.wait(0.8))
	var tree := _browse_tree(vw)
	_check(ctx, "the browse tree is on screen", tree != null)
	if tree == null:
		return
	## The Pad's session filtered the tree before selecting (`f03_filter2.jpg`): a tap into the search field and a word.
	var sf: LineEdit = vw._search_field
	await _action(ctx, "type in the tree's search field", func():
		if sf != null and is_instance_valid(sf) and sf.is_visible_in_tree():
			await _click_ctl(ctx, sf)
			await DriveCtx.type_text(ctx, sf, "a")
		else:
			ctx.log("no search field on screen")
		await ctx.wait(0.3))
	tree = _browse_tree(vw)
	## (1) note select: a real tap on the tree row, as on the Pad
	var sel1 := await _action(ctx, "note select (table note)", func():
		await DriveCtx.click(ctx, _row_point(tree, _tree_item(tree, "The Seven Wardens.md")))
		await ctx.wait(0.5))
	_check(ctx, "the tap opened the table note", String(vw._pick_file) == "The Seven Wardens.md", String(vw._pick_file))
	_check(ctx, "(2) the table note renders with no RichTextLabel error", not _has(_last_errors, "rich_text_label"), str(_last_errors.slice(0, 2)))
	_check(ctx, "(3) a note select logs no get_viewport() error", not _has(_last_errors, "get_viewport"), str(_last_errors.slice(0, 2)))
	var rendered: RichTextLabel = vw.find_child("VaultNoteRendered", true, false)
	_check(ctx, "(2) the table's cells are all there (Aldric .. Tarn, the alias)", rendered != null and _all_in(rendered.get_parsed_text(), ["Warden", "Aldric", "Harrowmere", "Maren", "the library", "sworn", "Lumen's Character Sheet", "Corvan", "Tarn", "Rhoen", "last", "After the table."]), rendered.get_parsed_text().replace("\n", " | ") if rendered != null else "no body")
	await ctx.capture("%s_01_table_note" % form)
	if DccTheme.is_phone():
		## The phone's browser is one pane: the select switched it to NOTE; FILES brings the tree back (a real tap).
		for b in vw.find_children("*", "Button", true, false):
			if (b as Button).text == "FILES" and (b as Button).is_visible_in_tree():
				await _click_ctl(ctx, b)
				await ctx.wait(0.4)
				break
	tree = _browse_tree(vw)
	var sel2 := await _action(ctx, "note select (plain note)", func():
		await DriveCtx.click(ctx, _row_point(tree, _tree_item(tree, "Plain.md")))
		await ctx.wait(0.5))
	_check(ctx, "the tap opened the plain note", String(vw._pick_file) == "Plain.md", String(vw._pick_file))
	await ctx.capture("%s_01b_plain_note" % form)
	_check(ctx, "(3) a second note select logs no get_viewport() error", not _has(_last_errors, "get_viewport"), str(_last_errors.slice(0, 2)))
	## (4) Open to edit and Centre on map stay inside the window
	var win_r := DriveCtx.rect_of(vw.get_child(0) as Control) if vw.get_child_count() > 0 and vw.get_child(0) is Control else Rect2()
	for label in ["Open to edit", "Centre on map"]:
		for b in vw.find_children("*", "Button", true, false):
			if (b as Button).text == label and (b as Button).is_visible_in_tree():
				var br := DriveCtx.rect_of(b)
				var wr := Rect2(Vector2(vw.position), Vector2(vw.size)) if vw is Window else win_r
				var k := (b as Control).get_tree().root.content_scale_factor
				## the window's right edge, or the screen's when the window grew past it (a dialog grows to its content)
				var right := minf((wr.position.x + wr.size.x) * k, float(vw.get_tree().root.size.x))
				ctx.log("BUTTON %s right=%.0f window right=%.0f min_w=%.0f" % [label, br.end.x, right, (b as Control).get_combined_minimum_size().x])
				_check(ctx, "'%s' ends inside the window's right edge" % label, br.end.x <= right + 0.5, "%.0f > %.0f" % [br.end.x, right])
	var ope := await _action(ctx, "Open to edit", func():
		for b in vw.find_children("*", "Button", true, false):
			if (b as Button).text == "Open to edit" and (b as Button).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
		await ctx.wait(0.5))
	## the new-note form: a place's "New from template…" (`open_for`, what the chip calls)
	var form_f := await _action(ctx, "new-note form", func():
		vw.open_for("settlement", 4242, "Vesorenmere")
		await ctx.wait(0.5))
	var path_edit: LineEdit = null
	var create: Button = null
	for b in vw.find_children("*", "Button", true, false):
		if (b as Button).text.begins_with("Create ") and (b as Button).is_visible_in_tree():
			create = b
	for le in vw.find_children("*", "LineEdit", true, false):
		if (le as LineEdit).is_visible_in_tree() and (le as LineEdit).text.ends_with(".md"):
			path_edit = le
	if DccTheme.is_phone() and (path_edit == null or create == null):
		## The phone's page puts the form below the fold of a one-pane page; the drive does not scroll it. The Create
		## label and the Path focus are covered on the tablet and desktop runs; the phone's IME frames are checked on
		## the Assistant chip below.
		ctx.log("phone: the new-note form is not on screen in this pane; form checks skipped")
	else:
		_check(ctx, "the form shows a Path field and a Create button", path_edit != null and create != null)
	var cre: Array = []
	if path_edit != null and create != null:
		cre = await _form_checks(ctx, vw, vault, form, path_edit, create)
	## the window's own Close (the Pad logged the viewport error on a window close too)
	await _action(ctx, "window close", func():
		var closed := false
		for b in vw.find_children("*", "Button", true, false):
			if (b as Button).text.strip_edges().to_lower() == "close" and (b as Button).is_visible_in_tree():
				await _click_ctl(ctx, b)
				closed = true
				break
		if not closed:
			ctx.log("no Close button found; hiding")
			vw.hide()
		await ctx.wait(0.5))
	_check(ctx, "(3) the window close logs no get_viewport() error", not _has(_last_errors, "get_viewport"), str(_last_errors.slice(0, 2)))
	vw.hide()
	await ctx.wait(0.5)
	## the dock chips' two actions (what the ring dock's Assistant chip and a Factions pin run)
	DccSettings.set_llm_value("enabled", true)
	DccSettings.set_llm_value("local_allowed", true)
	DccSettings.set_llm_value("preset_id", "ollama")
	DccSettings.set_llm_value("base_url", "http://127.0.0.1:9/v1")
	DccSettings.set_llm_value("model", "mock-model")
	DccSettings.llm_add_consent("http://127.0.0.1:9")
	var asst_frames := [0]
	var asst := await _action(ctx, "Assistant chip", func():
		app.open_assistant_panel()
		await ctx.wait(0.15)   ## the Ask field's focus is deferred (`llm_assistant_window.gd::present_in`)
		var fa := Engine.get_frames_drawn()
		await ctx.wait(0.5)
		asst_frames[0] = Engine.get_frames_drawn() - fa)
	ctx.log("frames drawn in the 0.5 s after the Ask field took focus: %d" % asst_frames[0])
	## Only where the chip moved the focus into a text field (the phone's Ask opens without focusing it): no focus move,
	## no keyboard request, and the idle shell rightly draws nothing more.
	if DccTheme.is_touch() and not asst.is_empty():
		_check(ctx, "(1) touch: frames keep coming after the Assistant chip focuses the Ask field", asst_frames[0] >= 10, "%d" % asst_frames[0])
	var fac := await _action(ctx, "Factions chip", func():
		app.open_faction_roster()
		await ctx.wait(0.5))
	## (4) every dropdown on screen (the vault form's, the Ask panel's, the docks') opens its list at the tablet's 44 px
	## row (`DccTheme.MENU.pitch_t`); the Pad measured the timeline prompt's Import list at 20.0 dp. Pitch = the popup's
	## font height plus its `v_separation`, which is how `PopupMenu` lays a row out.
	var short_rows: Array = []
	var seen := 0
	for ob in app.get_tree().root.find_children("*", "OptionButton", true, false):
		if not (ob as OptionButton).is_visible_in_tree():
			continue
		seen += 1
		var pm := (ob as OptionButton).get_popup()
		var fs := pm.get_theme_font_size("font_size")
		var pitch := pm.get_theme_font("font").get_height(fs) + float(pm.get_theme_constant("v_separation"))
		ctx.log("dropdown %s '%s' popup row pitch %.1f px" % [ob.name, (ob as OptionButton).text, pitch])
		if pitch < 44.0:
			short_rows.append("%s %.1f" % [ob.name, pitch])
	if DccTheme.is_tablet():
		_check(ctx, "(4) tablet: every dropdown's popup rows are at least 44 px", seen > 0 and short_rows.is_empty(), "%d seen, short: %s" % [seen, str(short_rows)])
	## The table: the shape the Pad separated (slow = a text field took or lost focus; fast = none)
	ctx.log("SUMMARY select1=%s select2=%s open_to_edit=%s form=%s create=%s assistant=%s factions=%s" % [
		str(sel1), str(sel2), str(ope), str(form_f), str(cre), str(asst), str(fac)])
	app.bridge.vault_disconnect()
	OS.remove_logger(catcher)
	ctx.log("DRIVE %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])


## The new-note form's checks (item 4's Create label, item 1's frames after a text field takes focus) and Create.
func _form_checks(ctx, vw, vault: String, form: String, path_edit: LineEdit, create: Button) -> Array:
	ctx.log("Create before edit: '%s'  path '%s'" % [create.text, path_edit.text])
	## (4) edit the Path by real keys, then the button must name the file that will be created
	## (1) a tap into the Path field (focus into a text field, the slow set's common factor): on a touch form the shell
	## must keep drawing for a moment after it (the IME relayout's frame, `app.gd::_draw_through_ime`); the desktop draws
	## only what changed. Frames counted over the 0.5 s after the frame the tap's own change drew.
	await _click_ctl(ctx, path_edit)
	await ctx.wait(0.1)
	var f0 := Engine.get_frames_drawn()
	await ctx.wait(0.5)
	var drawn := Engine.get_frames_drawn() - f0
	ctx.log("frames drawn in the 0.5 s after the Path field took focus: %d (focus %s)" % [drawn, str(path_edit.has_focus())])
	if DccTheme.is_touch():
		_check(ctx, "(1) touch: frames keep coming after a text field takes focus", drawn >= 10, "%d" % drawn)
	await DriveCtx.type_text(ctx, path_edit, "_padlag_test/Pad_test_note.md")
	await ctx.wait(0.3)
	_check(ctx, "the Create button follows the edited Path", create.text == "Create Pad_test_note.md", "'%s'" % create.text)
	await ctx.capture("%s_02_form_edited" % form)
	var cre := await _action(ctx, "Create", func():
		await _click_ctl(ctx, create)
		await ctx.wait(0.5))
	_check(ctx, "Create wrote the edited path", FileAccess.file_exists(vault + "/_padlag_test/Pad_test_note.md"))
	await ctx.capture("%s_03_created" % form)
	return cre
