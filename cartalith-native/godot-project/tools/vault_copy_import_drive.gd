extends "res://tools/world_timeline_drive.gd"
## The vault import flow re-checked end to end on a scratch COPY of a vault with dated notes (2026-12-12 timeline pass),
## through the REAL shell on each form, by real clicks on the prompt. It is `world_timeline_drive.gd`'s sibling (its
## helpers are inherited, never copied): that drive imports onto "the world"; this one imports onto a PLACE, the common
## case, and adds what no drive checked together: the events on the strip, "N duplicates" on a second import, Undo, and
## a save and reopen, for a Chronos block AND a year-led list (form F3, `CHRONOS_TIMELINE_DESIGN.md` s.4.1).
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone_393 res://tools/vault_copy_import_drive.gd
##   --dll DLL --out DIR --root C:/cw/<own scratch> --timeout 900 --fresh
## The vault: synthetic notes are written to `SRC`, `SRC` is copied to `COPY`, and only `COPY` is connected. It must
## never be pointed at the owner's vault, and the app must never write a note in either folder (checked at the end).
## Mutant (`cartalith-native/tools/timeline_visual_mutants.py`): `ChronosPrompt._apply` taking the token of an import that
## added nothing turns "one Undo takes every imported row back" red.

const SRC := "C:/cw/vci_vault_src"
const COPY := "C:/cw/vci_vault_copy"
const LIST := "History of Kessrin.md"


## A hand-written history: a year-led bullet list under a "Timeline" heading (F3), four items.
func _list() -> String:
	return "# History of Kessrin\n\nSome prose first.\n\n## Timeline\n\n- 3140: Kessrin harbour dug\n- 3390: The salt fleet sails\n- 3800-3812: The grey winters\n- 4490: Kessrin charter\n"


func _write_src(rel: String, text: String) -> void:
	var path := SRC.path_join(rel)
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


## Imported rows from `rel` that are bound to a settlement (the place chosen in the prompt).
func _on_place(rel: String) -> Array:
	return _rows(rel, "Imported").filter(func(i): return String((i as Dictionary).get("entity_kind", "")) == "settlement")


## Opens `name_part`'s line in the open prompt, presses Import... and returns the prompt (the picker rests on the first
## place, the unchanged default, so no row is chosen by hand).
func _press_import(ctx, name_part: String, open_line: bool) -> Node:
	var p := _prompt()
	if open_line:
		await _click_ctl(ctx, _line(p, name_part))
		p = _prompt()
	await _click_ctl(ctx, _vis(p, "Choice_import"))
	return p


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var phone: bool = app.is_phone()
	form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	tag = "vci"
	ctx.log("form: %s, canvas %s" % [form, str(ctx.get_scene_root().get_viewport().get_visible_rect().size)])

	# (1) past the welcome card, by real clicks
	if phone:
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
		await ctx.wait(1.0)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
		await ctx.wait(0.5)

	# (2) setup through the engine: a world, the source vault, and its COPY (the only folder the app is given)
	bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	_check(ctx, "a world exists", bool(bridge.has_world))
	for d in [SRC, COPY]:
		_rm_tree(d)
		DirAccess.make_dir_recursive_absolute(d)
	var notes := {ANNALS: _annals(), TABLE: _table(), LIST: _list()}
	for rel in notes:
		_write_src(rel, notes[rel])
		DirAccess.copy_absolute(SRC.path_join(rel), COPY.path_join(rel))
	_check(ctx, "the copy holds the source's three notes, byte for byte", notes.keys().all(func(r): return FileAccess.get_file_as_string(COPY.path_join(r)) == notes[r] and notes[r] != ""))
	var con: Dictionary = bridge.vault_connect(COPY, "vci scratch copy")
	_check(ctx, "the scratch copy connects", bool(con.get("ok", false)), str(con))
	ChronosItemsO.invalidate_scan()
	app.select_domain("civilization")
	await ctx.wait(1.0)
	if phone:
		await _click_ctl(ctx, app._tl_phone_button)
	else:
		for b in app.timeline_row.find_children("*", "Button", true, false):
			if (b as Button).tooltip_text.begins_with("Expand the timeline") and (b as Control).is_visible_in_tree():
				await _click_ctl(ctx, b)
				break
	await ctx.wait(2.5)
	if _ladder() == null:
		ctx.error("no ladder on the strip")
		return
	_check(ctx, "control: before any import the strip holds none of the notes' events", not _strip_titles().has("Hollowfen Plague") and not _strip_titles().has("The salt fleet sails"), str(_strip_titles().size()))
	_check(ctx, "the scan recognises the year-led list (F3) as a timeline of 4", int(_cand(LIST).get("count", -1)) == 4 and String(_cand(LIST).get("form", "")) != "chronos", "%s %s" % [str(_cand(LIST).get("form", "absent")), str(_cand(LIST).get("count", "absent"))])

	# (3) the import prompt: the Chronos note onto the first place
	var p := await _open_prompt(ctx)
	_check(ctx, "pressing the badge opens the prompt", p != null)
	if p == null:
		ctx.error("no prompt")
		return
	p = await _press_import(ctx, "Annals of Varrowmere", true)
	_check(ctx, "control: before the first import the sentence counts no duplicate", not (_vis(p, "Verdict") as Label).text.contains("21 duplicates"), (_vis(p, "Verdict") as Label).text)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "Import: the note's 21 lines are Imported rows on a place", _on_place(ANNALS).size() == 21, str(_on_place(ANNALS).size()))
	# the second import of the same note onto the same place: all duplicates, and applying it adds nothing
	p = await _press_import(ctx, "", false)
	_check(ctx, "a second Import says 21 duplicates", (_vis(p, "Verdict") as Label).text.contains("21 duplicates"), (_vis(p, "Verdict") as Label).text)
	await _cap(ctx, "second_import", _prompt().get_child(0) if _prompt() != null else null)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "applying the duplicate import adds no row (still 21)", _rows(ANNALS, "Imported").size() == 21, str(_rows(ANNALS, "Imported").size()))
	# Undo takes the import back; the sentence then counts no duplicate again
	await _click_ctl(ctx, _vis(p, "Undo"))
	await ctx.wait(1.0)
	# ONE Undo, although the duplicate import was pressed after the real one: an import that adds nothing must not cost
	# the Undo of the one that did (found by this drive, 2026-12-12: "undone" was shown and the 21 events stayed)
	_check(ctx, "one Undo takes every imported row back, even after a duplicate import", _rows(ANNALS, "Imported").size() == 0, str(_rows(ANNALS, "Imported").size()))
	_check(ctx, "and the decision", String(_decision(ANNALS).get("standing", "")) == "undecided", str(_decision(ANNALS).get("standing", "")))
	p = await _press_import(ctx, "", false)
	_check(ctx, "after Undo the sentence counts no duplicate", not (_vis(p, "Verdict") as Label).text.contains("duplicates"), (_vis(p, "Verdict") as Label).text)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "imported again (21)", _on_place(ANNALS).size() == 21, str(_on_place(ANNALS).size()))

	# (4) the year-led list, through the same prompt
	p = await _press_import(ctx, "History of Kessrin", true)
	await _click_ctl(ctx, _vis(p, "Apply"))
	await ctx.wait(1.0)
	_check(ctx, "the list's 4 dated items are Imported rows", _on_place(LIST).size() == 4, str(_on_place(LIST).size()))
	p = await _press_import(ctx, "", false)
	_check(ctx, "a second Import of the list says 4 duplicates", (_vis(p, "Verdict") as Label).text.contains("4 duplicates"), (_vis(p, "Verdict") as Label).text)
	await _close_prompt(ctx)

	# (5) the events are on the strip (the phone rests at L0: its own "tap to expand" climbs to the marks)
	await ctx.wait(3.0)
	if _level() == 0:
		var up := await _wait_for(ctx, "tap to expand")
		if not up.is_empty():
			await _click_entry(ctx, up)
			await ctx.wait(1.5)
	var titles := _strip_titles()
	_check(ctx, "the strip carries the Chronos note's events (Hollowfen Plague, Envoy to Kessrin)", titles.has("Hollowfen Plague") and titles.has("Envoy to Kessrin"), str(titles.size()))
	_check(ctx, "and the list's (The salt fleet sails)", titles.has("The salt fleet sails"), str(titles))
	_check(ctx, "each event is one mark (no title twice)", titles.count("Hollowfen Plague") == 1, str(titles.count("Hollowfen Plague")))
	await _cap(ctx, "strip", _ladder())

	# (6) save, reopen: rows, decisions and the duplicate count all come back
	var path: String = ProjectSettings.globalize_path("user://vci_save.zip")
	_check(ctx, "the save path is inside the scratch app storage", path.begins_with(OS.get_user_data_dir()) and not path.contains("/Users/Vincent/AppData"), path)
	_check(ctx, "the world saved", bool(bridge.save_project(path)), path)
	var zr := ZIPReader.new()
	if zr.open(path) == OK:
		var ev := zr.read_file("history/events.json").get_string_from_utf8()
		_check(ctx, "history/events.json holds the place-bound rows", ev.contains("\"entity_kind\": \"settlement\"") and ev.contains("Hollowfen Plague") and ev.contains("The salt fleet sails"), ev.substr(0, 160))
		zr.close()
	else:
		_check(ctx, "the save opens as a zip", false)
	# setup: a different world in between, so the reopen cannot pass on what was still in memory
	bridge.generate({"seed": 7, "width_km": 800.0, "grid_w": 128, "grid_h": 96, "archetype": "", "villages": true, "sea_level": 0.45})
	t0 = Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	_check(ctx, "control: the other world holds no imported row", _rows(ANNALS, "Imported").size() == 0, str(_rows(ANNALS, "Imported").size()))
	var ok_open: bool = bridge.load_save(path)
	await ctx.wait(3.0)
	_check(ctx, "the save reopens", ok_open)
	ChronosItemsO.invalidate_scan()
	_check(ctx, "after reopening: 21 and 4 rows, on a place", _on_place(ANNALS).size() == 21 and _on_place(LIST).size() == 4, "%d, %d" % [_on_place(ANNALS).size(), _on_place(LIST).size()])
	_check(ctx, "after reopening: both decisions are import", String(_decision(ANNALS).get("previous", "")) == "import" and String(_decision(LIST).get("previous", "")) == "import", "%s, %s" % [str(_decision(ANNALS).get("previous", "")), str(_decision(LIST).get("previous", ""))])
	await ctx.wait(3.0)
	if _ladder() != null:
		titles = _strip_titles()
		_check(ctx, "after reopening: the strip still carries them", titles.has("Hollowfen Plague") and titles.has("The salt fleet sails"), str(titles.size()))
		await _cap(ctx, "strip_reopened", _ladder())
	else:
		_check(ctx, "after reopening: the ladder is on the strip", false)
	for rel in notes:
		_check(ctx, "never written by the app: %s (copy and source)" % rel, FileAccess.get_file_as_string(COPY.path_join(rel)) == notes[rel] and FileAccess.get_file_as_string(SRC.path_join(rel)) == notes[rel])
	ctx.log("RESULT %s vci: %d checks, %d failed" % [form, _checks, _fails])
	if _fails > 0:
		ctx.error("%d checks failed" % _fails)
