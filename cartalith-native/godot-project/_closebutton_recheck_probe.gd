extends "res://_closebutton_verify_probe.gd"
## The verifier's second look (2026-12-23), at what changed after the first: a save takes the focus from a text field, the
## project's picture is drawn from the shell's canvas, the export sentence, the closing card. Same rules as its parents.
##   -- --vleg <leg>   typing | typedel | labels | faction | values | pics | min | words | closing | closelib | roster
## Runs on the tree before those changes too; compare the `MEAS` lines.

func _path(n := "verify.ctl") -> String:
	return OS.get_environment("APPDATA").replace("\\", "/").path_join(n)


## Real keys, each with its letter.
func _type(s: String) -> void:
	for ch in s:
		for down in [true, false]:
			var k := InputEventKey.new()
			k.keycode = OS.find_keycode_from_string(ch.to_upper()) if ch != " " else KEY_SPACE
			k.physical_keycode = k.keycode
			k.unicode = ch.unicode_at(0) if down else 0
			k.pressed = down
			_send(k)
			await _frames(1)


func _idle() -> void:
	await _frames(3)
	while app.busy_overlay.is_blocking() or app.bridge.generating: await get_tree().process_frame
	await _frames(12)


func _focus() -> String:
	var f := get_window().gui_get_focus_owner()
	return "nothing" if f == null else "%s '%s'" % [f.get_class(), f.text if f is LineEdit or f is TextEdit else ""]


func _town(i: int) -> String:
	return String((app.bridge.settlements()[i] as Dictionary).get("name", "?"))


## Puts the cursor at the end of `le` with a real click, or says that it could not.
func _enter(le: LineEdit) -> bool:
	if le == null: return false
	var n: Node = le.get_parent()
	while n != null and not n is ScrollContainer: n = n.get_parent()
	if n != null: (n as ScrollContainer).ensure_control_visible(le)
	await _frames(4)
	await _click(_mid(le))
	await _frames(4)
	if not le.has_focus():
		le.grab_focus()
		le.edit()
	le.caret_column = le.text.length()
	await _frames(2)
	return le.has_focus()


## The rename field of town `i` in the right dock.
func _town_field_of(i: int) -> LineEdit:
	app.select_domain("civilization")
	app.select("settlement", i)
	await _frames(12)
	var body: Control = app.right_dock_body
	if body.find_child("InspectEditName", true, false) == null:
		var tg := body.find_child("InspectEditToggle", true, false) as Button
		if tg != null: tg.pressed.emit()
		await _frames(12)
	return app.right_dock_body.find_child("InspectEditName", true, false) as LineEdit


func _label_field() -> LineEdit:
	for l in app.find_children("*", "LineEdit", true, false):
		if l.is_visible_in_tree() and l.editable and l.text.begins_with("Mylabel"): return l
	return null


## The user types, presses Ctrl+S and goes on typing. Where do the next letters, Backspace, Delete and the cursor go?
func _v_typing() -> void:
	app._write_project(_path())
	await _idle()
	for what in ["town", "label", "conflict"]:
		var le: LineEdit = null
		if what == "town": le = await _town_field_of(0)
		elif what == "label":
			app.select_domain("cartography")
			var id: int = app.bridge.label_create(60.0, 60.0, "Mylabel")
			await _frames(6)
			app.select("label", id)
			await _frames(20)
			le = _label_field()
		else:
			app.select_domain("civilization")
			var r: Dictionary = app.bridge.conflict_add({"kind": "battle", "points": PackedVector2Array([Vector2(60, 60)]), "name": "Mylabel war"})
			app.right_dock_ctrl.show_conflict(int(r.get("id", 0)))
			await _frames(12)
			le = _label_field()
		if not await _enter(le):
			print("MEAS typing %s: no field here" % what)
			continue
		await _type("Zyx")
		print("MEAS typing %s: typed, focus on %s" % [what, _focus()])
		var towns: int = app.bridge.settlements().size()
		var s0 := _state()
		var when := FileAccess.get_modified_time(_path())
		await get_tree().create_timer(1.2).timeout
		await _tap(KEY_S, true)
		await _idle()
		print("MEAS typing %s: after Ctrl+S saved=%s focus on %s" % [what, FileAccess.get_modified_time(_path()) != when, _focus()])
		var was_caret: int = le.caret_column if is_instance_valid(le) else -1
		_reach.clear()
		_rec = true
		await _type("abq")
		await _tap(KEY_BACKSPACE)
		await _type(" m")
		await _tap(KEY_DELETE)
		await _tap(KEY_HOME)
		_rec = false
		await _frames(10)
		print("MEAS typing %s: went on typing: focus on %s, caret was %d, towns %d -> %d" % [what, _focus(), was_caret, towns, app.bridge.settlements().size()])
		_flush("typing %s: keys that reached the shell" % what)
		var s1 := _state()
		print("MEAS typing %s: shell %s" % [what, "unchanged" if s0 == s1 else "CHANGED\n   from %s\n   to   %s" % [s0, s1]])
		if what == "town": print("MEAS typing town: engine has '%s'" % _town(0))
		if app.context_broker != null and app.context_broker.ring_is_open(): app.context_broker.ring_close()
		await _shut_all()
		await _tap(KEY_ESCAPE)
		await _frames(5)
	_finish()


## Half-typed, empty and invalid values under a Ctrl+S: what the engine holds after, whether a run starts, whether the save is made.
func _v_values() -> void:
	app._write_project(_path())
	await _idle()
	app.select_domain("civilization")
	for t in ["", "   ", "Q"]:
		var le: LineEdit = await _town_field_of(0)
		var was := _town(0)
		if not await _enter(le):
			print("MEAS values town: no field")
			break
		le.select_all()
		await _tap(KEY_BACKSPACE)
		if t != "": await _type(t)
		await _save_and_say("town '%s' over '%s'" % [t, was], func(): return "'%s'" % _town(0))
	for t in ["", "-", "abc", "7", "999999999", "3 / 0"]:
		var r: Dictionary = app.bridge.conflict_add({"kind": "battle", "points": PackedVector2Array([Vector2(60, 60)]), "name": "Mylabel war", "start_year": 1200})
		var id := int(r.get("id", 0))
		app.right_dock_ctrl.show_conflict(id)
		await _frames(12)
		var sb: SpinBox = null
		for s in app.right_dock_body.find_children("*", "SpinBox", true, false):
			if sb == null and s.is_visible_in_tree(): sb = s
		if sb == null or not await _enter(sb.get_line_edit()):
			print("MEAS values year: no field")
			break
		sb.get_line_edit().select_all()
		await _tap(KEY_BACKSPACE)
		if t != "": await _type(t)
		await _save_and_say("conflict start year '%s' over 1200" % t, func(): return str(app.bridge.conflict_get(id).get("start_year", "none")))
	for t in ["", "Q"]:
		app.select_domain("cartography")
		var id2: int = app.bridge.label_create(60.0, 60.0, "Mylabel")
		await _frames(6)
		app.select("label", id2)
		await _frames(20)
		var lf := _label_field()
		if not await _enter(lf):
			print("MEAS values label: no field")
			break
		lf.select_all()
		await _tap(KEY_BACKSPACE)
		if t != "": await _type(t)
		var n: int = app.bridge.label_list().size()
		await _save_and_say("label '%s' over 'Mylabel'" % t, func(): return "'%s', labels %d -> %d" % [app.bridge.label_get(id2).get("text", "?"), n, app.bridge.label_list().size()])
	## The New world form over a world: its number fields are plain values until Create. The save comes from the exit question.
	app.open_new_world()
	await _frames(25)
	var w = app.new_world_dialog
	for pair in [["width", w.width_input], ["columns", w.grid_w_input], ["seed", w.seed_input]]:
		var sb2: SpinBox = pair[1]
		if sb2 == null or not sb2.is_visible_in_tree():
			print("MEAS values new world %s: not on screen" % pair[0])
			continue
		var v0 := sb2.value
		var km: float = app.bridge.last_width_km
		var e := sb2.get_line_edit()
		await _enter(e)
		e.select_all()
		await _type("5")
		app._write_project_busy(_path())
		await _idle()
		print("MEAS values new world %s: field %s -> %s, generating=%s, world %s km -> %s km, form open=%s" % [pair[0], v0, sb2.value, app.bridge.generating, km, app.bridge.last_width_km, w.visible])
	_finish()


func _save_and_say(what: String, now: Callable) -> void:
	var runs := [0]
	var saved := [0]
	var c1 := func(): runs[0] += 1
	var c2 := func(_p): saved[0] += 1
	app.bridge.generation_started.connect(c1)
	app.bridge.project_saved.connect(c2)
	var before: String = now.call()
	await _tap(KEY_S, true)
	await _idle()
	print("MEAS values %s: engine %s -> %s, saved=%d, runs started=%d, dirty after=%s, windows %s" % [what, before, now.call(), saved[0], runs[0], app.bridge.world_dirty, _names()])
	app.bridge.generation_started.disconnect(c1)
	app.bridge.project_saved.disconnect(c2)
	await _shut_all()


## Mean brightness (0 to 255) and the number of different colours, so that an empty or black picture shows.
func _content(i: Image) -> String:
	if i == null or i.is_empty(): return "EMPTY"
	var j: Image = i.duplicate()
	j.convert(Image.FORMAT_RGB8)
	var d := j.get_data()
	var t := 0
	var seen := {}
	for p in range(0, d.size(), 3):
		t += d[p]
		seen[d[p] << 16 | d[p + 1] << 8 | d[p + 2]] = true
	return "%dx%d mean %.0f colours %d" % [i.get_width(), i.get_height(), float(t) / (d.size() / 3), seen.size()]


func _in_file(p: String) -> Image:
	var z := ZIPReader.new()
	var got := Image.new()
	if z.open(p) != OK or not z.file_exists("preview.png"): return null
	got.load_png_from_buffer(z.read_file("preview.png"))
	z.close()
	return got


## Every road to a project picture against the bare screen, 2D and 3D.
func _v_pics() -> void:
	for mode in ["2D", "2D zoomed", "3D"]:
		if mode == "2D zoomed":
			app.viewport._zoom_at(app.viewport.size * 0.5, 6.0)
		if mode == "3D":
			app.viewport.set_3d(true)
		await get_tree().create_timer(5.0 if mode == "3D" else 2.5).timeout
		await _motion(Vector2(3, 3))
		await _frames(20)
		var ref: Image = await _on_screen()
		print("MEAS pics %s: is_3d=%s screen %s" % [mode, app.viewport.is_3d(), _content(ref)])
		var jobs := ["save", "save as", "save over", "dialog open", "menu open", "busy card up", "direct"]
		for how in jobs:
			var p := _path("p_%s.ctl" % how.replace(" ", "_"))
			var t0 := Time.get_ticks_usec()
			match how:
				"save":
					app._write_project(p)
					DirAccess.remove_absolute(p)
					await _tap(KEY_S, true)
				"save as", "save over":
					if how == "save over": DirAccess.copy_absolute(_path("p_save.ctl"), p)
					app.save_project_as()
					await _frames(12)
					var b = _top()
					b.hide()
					app._write_project_busy(p)
				"dialog open":
					app.open_data_manager()
					await _frames(15)
					app._write_project_busy(p)
				"menu open":
					var m: PopupMenu = PopupMenu.new()
					for i in 12: m.add_item("A row of a menu %d" % i)
					app.add_child(m)
					m.popup(Rect2i(300, 200, 300, 300))
					await _frames(5)
					app._write_project_busy(p)
				"busy card up":
					app.busy_overlay.show_busy("saving project…")
					await _frames(12)
					app._write_project(p)
					app.busy_overlay.hide_busy()
				"direct": app._write_project(p)
			await _idle()
			var got := _in_file(p)
			print("MEAS pics %s, %s: differs %.2f from the screen, %s" % [mode, how, _differ(got, ref) if got != null else -1.0, _content(got)])
			await _shut_all()
			for c in app.get_children():
				if c is PopupMenu and c.visible: c.hide()
			await _frames(5)
		var t1 := Time.get_ticks_usec()
		app._capture_preview_png()
		print("MEAS pics %s: one picture took %.1f ms" % [mode, (Time.get_ticks_usec() - t1) / 1000.0])
		await _frames(3)
		var after: Image = await _on_screen()
		print("MEAS pics %s: the screen after all of it differs %.2f" % [mode, _differ(after, ref)])
	_finish()


## The main window minimised when a save runs (the taskbar's Close brings the question, or a timer): is the picture empty?
func _v_min() -> void:
	await get_tree().create_timer(2.0).timeout
	var ref: Image = await _on_screen()
	get_window().mode = Window.MODE_MINIMIZED
	await _frames(30)
	app._write_project(_path())
	print("MEAS min: window %s, picture %s, differs %.2f" % [get_window().mode, _content(_in_file(_path())), _differ(_in_file(_path()), ref)])
	get_window().mode = Window.MODE_WINDOWED
	await _frames(10)
	_finish()


## The export sentence: during, after it ended behind an open question, after a cancelled one, with the dialog hidden.
func _v_words() -> void:
	var d = app.open_export_dialog()
	await _frames(20)
	d.set_destination(_path("w.png"))
	for how in ["ends behind the question", "cancelled"]:
		d._sizes.select(d._widths.size() - 1 if how == "cancelled" and not d._sizes.is_item_disabled(d._widths.size() - 1) else 0)
		if FileAccess.file_exists(_path("w.png")): DirAccess.remove_absolute(_path("w.png"))
		d._begin_export()
		await _frames(2)
		_post()
		await _question()
		print("MEAS words %s: running=%s says it=%s" % [how, d._running, _words().contains("still being exported")])
		if how == "cancelled":
			d.cancel_export()
		while d._running: await get_tree().process_frame
		await _frames(20)
		print("MEAS words %s: the export is over, the open question says it=%s" % [how, _words().contains("still being exported")])
		app._quit_prompt.hide()
		await _frames(8)
		_post()
		await _question()
		print("MEAS words %s: asked again, says it=%s" % [how, _words().contains("still being exported")])
		app._quit_prompt.hide()
		await _frames(8)
	_finish()


func _card() -> String:
	return "%s | %s" % [app.busy_overlay._label, app.busy_overlay._message]


## The closing card must not stay where the app goes on.
func _v_closing() -> void:
	_run(1301, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	_post()
	await _question()
	await _frames(6)
	await _click(_mid(_button(app._quit_prompt, "Keep waiting")))
	await _frames(6)
	print("MEAS closing, Keep waiting: %s" % _card())
	_ok("Keep waiting leaves no closing card", not _card().contains("closing"))
	_post()
	await _question()
	await _frames(6)
	await _tap(KEY_ESCAPE)
	await _frames(6)
	_ok("Escape leaves no closing card", not _card().contains("closing"), _card())
	await _until_idle()
	## A save that fails under "Save and exit": the folder is gone.
	app.current_project_path = "Q:/nowhere/verify.ctl"
	app.bridge.mark_world_dirty()
	_post()
	await _question()
	await _frames(6)
	await _click(_mid(_button(app._quit_prompt, "Save and exit")))
	await _idle()
	_ok("a failed save leaves the app running, no card, no question", not app.busy_overlay.is_blocking() and not is_instance_valid(app._quit_prompt), _card())
	print("MEAS closing, failed save: card %s visible=%s hint=%s dirty=%s" % [_card(), app.busy_overlay.visible, _hint(), app.bridge.world_dirty])
	_post()
	_ok("and the x asks again", await _question())
	_finish()


## File > Close project, then pictures added to the asset library: do they reach the disk by themselves? No run, no exit.
func _v_closelib() -> void:
	app._close_world()
	await _frames(20)
	await _shut_all()
	var n := 0
	for i in 5:
		var img := Image.create(64, 64, false, Image.FORMAT_RGBA8)
		img.fill(Color(i / 5.0, 0.5, 0.2))
		n += int(bool(app.bridge.as_pin_add("shut %d" % i, "#aa3322", img.save_png_to_buffer()).get("ok", false)))
	await get_tree().create_timer(6.0).timeout
	print("MEAS closelib: added %d, on disk after 6 s: %d" % [n, DirAccess.get_files_at("user://asset_library/img").size()])
	_finish()


## A middle-button pan over the map with a window open that does not block (Factions on the desktop): it must still pan.
func _v_roster() -> void:
	app.open_faction_roster()
	await _frames(20)
	var r := _top()
	r.position = Vector2i(700, 60)
	r.size = Vector2i(500, 400)
	r.grab_focus()
	await _frames(5)
	var p := Vector2(500, 700)
	print("MEAS roster exclusive=%s has focus=%s" % [r.exclusive, r.has_focus()])
	app.viewport._zoom_at(app.viewport.size * 0.5, 4.0)
	await _frames(5)
	for i in 2:
		var s0 := _state()
		await _btn(p, MOUSE_BUTTON_MIDDLE, true)
		for k in 6: await _motion(p + Vector2(10 * k, 0), 4)
		await _btn(p + Vector2(50, 0), MOUSE_BUTTON_MIDDLE, false)
		await _frames(3)
		print("MEAS roster pan %d: %s\n   from %s\n   to   %s" % [i, "MOVED" if s0 != _state() else "still", s0, _state()])
	_finish()


## Rename a town, Ctrl+S, correct a letter with Delete, Enter to finish: is the town still there?
func _v_typedel() -> void:
	app._write_project(_path())
	await _idle()
	var le := await _town_field_of(0)
	if not _ok("CONTROL: the rename field has the cursor", await _enter(le)): return _finish()
	await _type("Zyx")
	var n: int = app.bridge.settlements().size()
	await _tap(KEY_S, true)
	await _idle()
	await _tap(KEY_DELETE)
	await _frames(20)
	print("MEAS typedel after Delete: windows %s focus on %s" % [_names(), _focus()])
	await _tap(KEY_ENTER)
	await _frames(30)
	print("MEAS typedel after Enter: towns %d -> %d, first town '%s', windows %s" % [n, app.bridge.settlements().size(), _town(0), _names()])
	var u: bool = app.bridge.has_method("undo") or app.has_method("undo_last")
	if u: app.undo_last()
	await _idle()
	print("MEAS typedel after Undo: towns %d" % app.bridge.settlements().size())
	_finish()


## A selected label's text field, wherever it is on this form, and what the same keys do after a Ctrl+S.
func _v_labels() -> void:
	app._write_project(_path())
	await _idle()
	app.select_domain("cartography")
	await _frames(20)
	var id: int = app.bridge.label_create(60.0, 60.0, "Mylabel")
	app.bridge.label_select(id)
	for ws in app._workspaces:
		if ws.has_method("_rebuild_label_panel"): ws._rebuild_label_panel()
	await _frames(20)
	var all := []
	for l in app.find_children("*", "LineEdit", true, false):
		if String(l.text).begins_with("Mylabel"):
			var hid := "shown"
			var c: Node = l
			while c != null and c != app:
				if c is CanvasItem and not c.visible: hid = "hidden by " + String(c.name)
				c = c.get_parent()
			all.append(hid)
	print("MEAS labels: fields %s" % [all])
	for l in app.find_children("*", "LineEdit", true, false):
		if String(l.text).begins_with("Mylabel"):
			var c: Node = l
			while c != null and c != app:
				if c is CanvasItem: c.visible = true
				c = c.get_parent()
	await _frames(20)
	var le := _label_field()
	if not _ok("CONTROL: the label field has the cursor", le != null and await _enter(le)): return _finish()
	await _type("Zyx")
	await _tap(KEY_S, true)
	await _idle()
	await _type("ab")
	print("MEAS labels: focus on %s, label '%s'" % [_focus(), app.bridge.label_get(id).get("text", "?")])
	_finish()


## The Factions window: an emptied name and invalid numbers, taken over by a save.
func _v_faction() -> void:
	app._write_project(_path())
	await _idle()
	for t in ["", "  "]:
		app.open_faction_roster()
		await _frames(25)
		var le: LineEdit = null
		for l in _top().find_children("*", "LineEdit", true, false):
			if le == null and l.is_visible_in_tree() and l.editable and l.text.length() > 3: le = l
		if not _ok("CONTROL: a name field", le != null and await _enter(le)): return _finish()
		var was := le.text
		le.select_all()
		await _tap(KEY_BACKSPACE)
		if t != "": await _type(t)
		app._write_project_busy(_path())
		await _idle()
		var names := PackedStringArray()
		for f in app.bridge.get_factions(): names.append("'%s'" % String(f.get("name", "?")))
		print("MEAS faction '%s' over '%s': engine has %s" % [t, was, ", ".join(names).left(120)])
		await _shut_all()
	app.open_faction_roster()
	await _frames(20)
	var w := _top()
	for t in w.find_children("*", "TabBar", true, false): print("MEAS faction tabs %d" % t.tab_count)
	for id in ["trade", "economy", "currency", "identity", "diplomacy"]:
		app.open_faction_roster(-1, id)
		await _frames(15)
		for l in _top().find_children("*", "LineEdit", true, false):
			if l.is_visible_in_tree() and l.editable and (String(l.name).begins_with("Currency_") or String(l.name).begins_with("Tariff_")):
				var nm := String(l.name)
				if not await _enter(l): continue
				l.select_all()
				await _type("-5x")
				app._write_project_busy(_path())
				await _idle()
				var l2 = _top().find_child(nm, true, false)
				print("MEAS faction %s '-5x': field now '%s' saved=%s" % [nm, l2.text if l2 != null else "?", not app.bridge.world_dirty])
				if nm.begins_with("Tariff_"): break
	await _shut_all()
	_finish()
