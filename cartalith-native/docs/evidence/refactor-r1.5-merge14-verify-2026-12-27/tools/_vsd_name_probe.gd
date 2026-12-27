extends Node
## Independent check of Rename world (2026-12-27, verifier of 53611711a): what else shows the name, and the bar with a long one.
##   godot --path . --resolution WxH res://_vsd_name_probe.tscn -- --wleg surfaces|bar|odd [--force-touch] [--ui 1.5] [--shots DIR]
## Windowed, empty APPDATA. It must never write outside user:// and the shots dir.
var _app: Node
var _b
var _fails := 0
var _n := 0

func _arg(name: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(name)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else ""

func _ok(c: bool, what: String) -> void:
	_n += 1
	if not c: _fails += 1
	print(("PASS  " if c else "FAIL  ") + what)

func _note(s: String) -> void:
	print("NOTE  " + s)

func _settle(n: int = 6) -> void:
	for _i in n:
		await get_tree().process_frame

func _screen() -> Rect2:
	return get_tree().root.get_visible_rect()

func _rect(c: Control) -> Rect2:
	var r := c.get_global_rect()
	var w := c.get_window()
	if w != get_tree().root and w.is_embedded():
		var f := w.get_final_transform()
		r = Rect2(Vector2(w.position) + f * r.position, r.size * f.get_scale())
	return r

func _click_at(at: Vector2) -> void:
	var mm := InputEventMouseMotion.new()
	mm.position = at
	mm.global_position = at
	get_tree().root.push_input(mm, true)
	await _settle(2)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		get_tree().root.push_input(ev, true)
		await _settle(2)
	await _settle()

func _key(code: Key, uni: int = 0, ctrl: bool = false) -> void:
	for down in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.unicode = uni
		ev.ctrl_pressed = ctrl
		ev.pressed = down
		get_tree().root.push_input(ev, true)
	await _settle(1)

func _dialog() -> Dictionary:
	for d in get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		var dlg := d as ConfirmationDialog
		if dlg.visible and not dlg.is_queued_for_deletion() and dlg.title == "Rename world":
			return {"dlg": dlg, "field": dlg.find_children("*", "LineEdit", true, false)[0]}
	return {}

## Pencil, type `text` over the selection one key at a time, Enter. Real input events.
func _rename_by_hand(text: String) -> bool:
	var edit: Control = _app.get("_world_edit")
	await _click_at(_rect(edit).get_center())
	var d := _dialog()
	if d.is_empty():
		_ok(false, "the pencil at %s opens the field" % str(_rect(edit)))
		return false
	var f: LineEdit = d.field
	if not f.has_focus():
		await _click_at(_rect(f).get_center())
	await _key(KEY_A, 0, true)
	await _key(KEY_DELETE)
	for i in text.length():
		await _key(KEY_NONE, text.unicode_at(i))
	await _settle()
	await _key(KEY_ENTER)
	await _settle(12)
	return true

func _name() -> String:
	return _b.world_gen.get_world_name()

func _pill() -> String:
	return _app.status_slot_text("top_world")

## Code points of `text` that no font in the name label's chain (system fallback included) has a glyph for.
func _missing_glyphs(text: String) -> PackedStringArray:
	var l: Label = _app._status_labels["top_world"]
	var font := l.get_theme_font("font")
	var ts := TextServerManager.get_primary_interface()
	var sh := ts.create_shaped_text()
	ts.shaped_text_add_string(sh, text, font.get_rids(), l.get_theme_font_size("font_size"))
	ts.shaped_text_shape(sh)
	var out := PackedStringArray()
	for g in ts.shaped_text_get_glyphs(sh):
		var rid: RID = g.get("font_rid", RID())
		if not rid.is_valid():
			out.append("U+%04X" % int(g.get("index", 0)))
	ts.free_rid(sh)
	return out

func _texts_with(s: String) -> PackedStringArray:
	var out := PackedStringArray()
	for n in get_tree().root.find_children("*", "Control", true, false):
		var c := n as Control
		if not c.is_visible_in_tree():
			continue
		var t := ""
		if c is Label: t = (c as Label).text
		elif c is Button: t = (c as Button).text
		elif c is RichTextLabel: t = (c as RichTextLabel).get_parsed_text()
		if s in t:
			out.append("%s '%s'" % [c.get_class(), t.left(60)])
	return out

func _gen(seed_no: int, new_world: bool = false) -> void:
	_b.generate({"seed": seed_no, "width_km": 2400.0, "grid_w": 128, "grid_h": 96,
		"archetype": "", "villages": true, "sea_level": 0.45}, new_world)
	var t0 := Time.get_ticks_msec()
	await _settle(2)
	while bool(_b.generating) and Time.get_ticks_msec() - t0 < 240000:
		await _settle(10)
	await _settle(40)

func _close_dialogs() -> void:
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	await _settle(8)

func _shot(tag: String) -> void:
	var dir := _arg("--shots")
	if dir == "":
		return
	DirAccess.make_dir_recursive_absolute(dir)
	await _settle(6)
	await RenderingServer.frame_post_draw
	get_tree().root.get_texture().get_image().save_png(dir.path_join(tag + ".png"))

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("REFUSED: headless")
		get_tree().quit(2)
		return
	if _arg("--ui") != "":
		DccSettings.set_ui_scale(float(_arg("--ui")))
	if OS.get_cmdline_user_args().has("--force-touch"):
		Input.set_emulate_touch_from_mouse(true)
	get_tree().create_timer(380.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await get_tree().create_timer(1.5).timeout
	_b = _app.bridge
	await _close_dialogs()
	var mode := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	print("== %s %s leg %s ==" % [mode, str(_screen().size), _arg("--wleg")])
	await _gen(4242)
	if not bool(_b.has_world):
		_ok(false, "a world was generated")
	else:
		match _arg("--wleg"):
			"surfaces": await _surfaces(mode)
			"bar": await _bar(mode)
			"odd": await _odd()
			"mark": await _mark()
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _n])
	get_tree().quit(0 if _fails == 0 else 1)

func _surfaces(mode: String) -> void:
	var generated := _name()
	var names := {"emoji": "Isle \U01F30B of \U01F451", "hebrew": "\u05D0\u05E8\u05E5 \u05D9\u05E9\u05E8\u05D0\u05DC",
		"arabic": "\u0645\u0645\u0644\u0643\u0629 \u0627\u0644\u0634\u0645\u0627\u0644", "plain": "Saltmarch"}
	var path := ProjectSettings.globalize_path("user://vsd_name.ctl")
	var vault := ProjectSettings.globalize_path("user://vsd_vault")
	DirAccess.make_dir_recursive_absolute(vault)
	_ok(bool(_b.vault_connect(vault, "vsd").get("ok", false)), "a scratch vault is connected")
	for k in names:
		var want: String = names[k]
		_b.world_dirty = false
		var before_autosave: String = _app.status_slot_text("autosave")
		if not await _rename_by_hand(want):
			return
		_ok(_name() == want and _pill() == "%s · 4242" % want, "%s: typed by hand and stored exactly: '%s' pill '%s'" % [k, _name(), _pill()])
		_ok(_b.world_dirty, "%s: the world is unsaved (status '%s' -> '%s')" % [k, before_autosave, _app.status_slot_text("autosave")])
		var miss := _missing_glyphs(want)
		_ok(miss.is_empty(), "%s: every character has a glyph in the bar's font chain %s" % [k, str(miss)])
		var l: Label = _app._status_labels["top_world"]
		_ok(l.get_line_count() == 1 and _screen().encloses(_rect(l)), "%s: one line, on screen %s" % [k, str(_rect(l))])
		await _shot(mode + "_bar_" + k)

		_ok(bool(_b.project_save_with_documents(path, {}).get("ok", false)), "%s: saves" % k)
		DccSettings.remember_project(path)
		## Recent worlds
		var row := ""
		for n in _app.find_children("*", "MenuButton", true, false):
			if (n as MenuButton).text == "File":
				var p := (n as MenuButton).get_popup()
				p.about_to_popup.emit()
				var sub: PopupMenu = p.find_child("RecentWorlds", false, false)
				if sub != null and sub.item_count > 0:
					row = sub.get_item_text(0)
		_ok(row.begins_with(want + " — 4242"), "%s: Recent worlds row '%s'" % [k, row])
		## Open-project dialog / phone picker
		_app.open_project_picker()
		await _settle(30)
		var found := _texts_with(want)
		## The pill behind the dialog holds "name · seed"; a tile holds more than that or the bare name.
		var other := PackedStringArray()
		for t in found:
			if not t.ends_with("'%s · 4242'" % want):
				other.append(t)
		_ok(not other.is_empty(), "%s: the open-project screen shows the name: %s (all: %s)" % [k, str(other), str(found)])
		await _shot(mode + "_open_" + k)
		await _close_dialogs()
		## Export title (the print sheet's)
		var jpg := ProjectSettings.globalize_path("user://vsd_map.jpg")
		var img := Image.create_empty(200, 150, false, Image.FORMAT_RGB8)
		img.fill(Color(0.3, 0.4, 0.5))
		img.save_jpg(jpg)
		var pdf := ProjectSettings.globalize_path("user://vsd_sheet.pdf")
		var r: Dictionary = _b.world_gen.export_print_sheet(jpg, pdf, {"page": "a4", "date": "2026-12-27"})
		var bytes := FileAccess.get_file_as_bytes(pdf)
		var raw := ""
		for byte in bytes:
			raw += char(byte) if byte >= 32 and byte < 127 else "~"
		var at := raw.find(" Tj")
		var title := raw.substr(raw.rfind("(", at) + 1, at - raw.rfind("(", at) - 2) if at > 0 else ""
		_ok(bool(r.get("ok", false)), "%s: the print sheet is written %s" % [k, str(r.get("error", ""))])
		if k == "plain":
			_ok(title == want, "%s: export title '%s'" % [k, title])
		else:
			_note("%s: export title in the PDF page text is '%s'" % [k, title])
		## Chronos document
		var doc: Dictionary = _b.world_gen.timeline_open_document(_name())
		var text := String(doc.get("text", ""))
		_ok(bool(doc.get("ok", false)) and ("\nworld: %s\n" % want) in text, "%s: the Chronos document names the world %s" % [k, str(doc.get("error", ""))])
		## Reopen
		_b.world_gen.set_world_name("Something else")
		_ok(bool(_b.project_open(path).get("ok", false)) if _b.has_method("project_open") else bool(_b.world_gen.project_open(path).get("ok", false)), "%s: reopens" % k)
		await _settle(20)
		_ok(_name() == want, "%s: the reopened file has the name: '%s'" % [k, _name()])
		_app.set_status("top_world", _app._world_pill_text())

	_ok(bool(_b.world_gen.ns_rename_all("desert", true).get("ok", false)) and _name() == "Saltmarch", "Rename all leaves it: '%s'" % _name())
	await _gen(4242)
	_ok(_name() == "Saltmarch" and _pill() == "Saltmarch · 4242", "same-seed regenerate keeps it: '%s' pill '%s'" % [_name(), _pill()])
	await _gen(4242, true)
	_ok(_name() == generated and _pill() == "%s · 4242" % generated, "a NEW world at the same seed gets the generated name: '%s'" % _name())
	await _rename_by_hand("Saltmarch")
	await _gen(777, true)
	_ok(_name() != "" and _name() != "Saltmarch" and _pill() == "%s · 777" % _name(), "a new world gets a generated name: '%s'" % _pill())

func _bar_buttons() -> Array:
	var row: Control = (_app.get("_world_edit") as Control).get_parent()
	var out := []
	for n in row.find_children("*", "BaseButton", true, false):
		if (n as Control).is_visible_in_tree():
			out.append(n)
	return out

func _bar_report(tag: String) -> Array:
	var row: Control = (_app.get("_world_edit") as Control).get_parent()
	var off := PackedStringArray()
	var buttons := _bar_buttons()
	for b: BaseButton in buttons:
		if not _screen().grow(0.5).encloses(_rect(b)):
			off.append("%s '%s' %s" % [b.get_class(), (b as Button).text if b is Button else "", str(_rect(b))])
	_note("%s: %d bar buttons, row min %.0f, row %.0f, screen %.0f; off screen: %s" %
		[tag, buttons.size(), row.get_combined_minimum_size().x, row.size.x, _screen().size.x, str(off)])
	await _shot(tag)
	return off

func _bar(mode: String) -> void:
	var off0: Array = await _bar_report(mode + "_generated")
	for long in ["W".repeat(48), "The Long Northern Reaches of the Saltmarsh Isles"]:
		var edit: Control = _app.get("_world_edit")
		if _screen().encloses(_rect(edit)):
			if not await _rename_by_hand(long):
				return
		else:
			_ok(false, "the pencil is on screen %s" % str(_rect(edit)))
			_b.set_world_name(long)
			_app.set_status("top_world", _app._world_pill_text())
			await _settle(10)
		_ok(_name() == long, "%d characters taken" % long.length())
		var off: Array = await _bar_report("%s_long_%s" % [mode, long.left(1)])
		_ok(off.is_empty(), "%s: every bar button (undo, theme, menus) is on screen" % long.left(3))
		_ok((_app._menu_undo_btn as Control).is_visible_in_tree() and _screen().encloses(_rect(_app._menu_undo_btn)), "undo on screen %s" % str(_rect(_app._menu_undo_btn)))
	_note("with the generated name, off screen before: %s" % str(off0))
	## New World opened after a rename.
	var kept := _name()
	_app.open_new_world()
	await _settle(20)
	var dlg: Window = _app.new_world_dialog
	_ok(dlg.visible, "New World opens after a rename")
	_note("New World %s at %s in %s" % [str(dlg.size), str(dlg.position), str(_screen().size)])
	_ok(_screen().grow(0.5).encloses(Rect2(Vector2(dlg.position), Vector2(dlg.size))), "New World is inside the screen")
	var stale := PackedStringArray()
	for le in dlg.find_children("*", "LineEdit", true, false):
		if kept in (le as LineEdit).text:
			stale.append((le as LineEdit).text)
	_ok(stale.is_empty(), "no field in New World holds the old name %s" % str(stale))
	await _shot(mode + "_newworld")
	dlg.hide()
	await _settle(10)
	_ok(_name() == kept, "closing New World leaves the name")

## Names a pasted string could hold. Reported, not graded, except that the bar stays one line.
func _odd() -> void:
	var vault := ProjectSettings.globalize_path("user://vsd_vault")
	DirAccess.make_dir_recursive_absolute(vault)
	_b.vault_connect(vault, "vsd")
	var cases := {
		"zero-width only": "\u200B\u200B", "bidi override": "Abc\u202Edef", "line separator": "Ab\u2028cd",
		"yaml colon": "Realm: The #2", "yaml bracket": "[[Realm]]", "quote": "\"Quoted\" 'name'",
		"slashes": "a/b\\c:d*e?f", "bbcode": "[b]Bold[/b]", "percent": "100% %s %d",
		"family emoji": "\U01F468\u200D\U01F469\u200D\U01F467",
	}
	for k in cases:
		var r: Dictionary = _b.set_world_name(cases[k])
		_app.set_status("top_world", _app._world_pill_text())
		await _settle(8)
		var l: Label = _app._status_labels["top_world"]
		_note("%s: ok=%s stored='%s' lines=%d label=%s reason=%s" % [k, str(r.get("ok")), String(r.get("name", "")).c_escape(), l.get_line_count(), str(_rect(l)), r.get("reason", "")])
		if bool(r.get("ok", false)):
			var doc: Dictionary = _b.world_gen.timeline_open_document(_name())
			var lines := String(doc.get("text", "")).split("\n")
			_note("%s: Chronos frontmatter '%s'" % [k, lines[2].c_escape() if lines.size() > 2 else str(doc)])
			var path := ProjectSettings.globalize_path("user://vsd_odd.ctl")
			var want := _name()
			_ok(bool(_b.project_save_with_documents(path, {}).get("ok", false)), "%s: saves" % k)
			_b.world_gen.set_world_name("zz")
			_b.world_gen.project_open(path)
			_ok(_name() == want, "%s: survives save and reopen" % k)

## The drawn unsaved mark: with autosave off the status cell reads "unsaved changes".
func _mark() -> void:
	DccSettings.set_autosave_enabled(false)
	_app.apply_autosave_setting()
	var path := ProjectSettings.globalize_path("user://vsd_mark.ctl")
	_app.current_project_path = path
	_app.save_project()
	await _settle(60)
	_ok(FileAccess.file_exists(path), "saves")
	_note("dirty after save %s" % str(_b.world_dirty))
	var before: String = _app.status_slot_text("autosave")
	_ok(before != "unsaved changes" and not _b.world_dirty, "after a save: '%s'" % before)
	await _rename_by_hand("Saltmarch")
	var after: String = _app.status_slot_text("autosave")
	var l: Label = _app._status_labels["autosave"]
	_ok(after == "unsaved changes" and l.is_visible_in_tree(), "after a rename the mark shows: '%s'" % after)
