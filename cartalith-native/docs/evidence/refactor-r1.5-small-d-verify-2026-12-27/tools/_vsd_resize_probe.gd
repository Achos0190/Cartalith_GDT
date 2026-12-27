extends "res://_window_margin_verify_probe.gd"
## Verifier probe (2026-12-27): what the new whole-app refit (`app.gd::_fit_open_dialogs`) does to open dialogs that hold a
## focused field with half-typed text, and to a resizable dialog's remembered size. Run on the final and the base shell.
##   --path . --resolution WxH res://_vsd_resize_probe.tscn -- --wleg focus|saved [--to WxH] [--force-touch] [--ui 1.5]


func _fields(w: Window) -> Array:
	var out: Array = []
	for c in w.find_children("*", "LineEdit", true, false) + w.find_children("*", "TextEdit", true, false):
		if (c as Control).is_visible_in_tree() and c.editable and (c as Control).size.x > 20:
			out.append(c)
	return out


func _keys(vp: Window, s: String) -> void:
	for ch in s:
		for down in [true, false]:
			var k := InputEventKey.new()
			k.keycode = OS.find_keycode_from_string(ch.to_upper())
			k.unicode = ch.unicode_at(0) if down else 0
			k.pressed = down
			vp.push_input(k)
			await _frames(1)


func _w_focus() -> void:
	var first := get_window().size
	var p := _arg("--to", "900x640").split("x")
	var c := _census()
	var looked := 0
	var bad := PackedStringArray()
	for name_ in c:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(12)
		var w := _new_one(before)
		if w == null or not w.visible or not w is AcceptDialog:
			if w != null: await _put_away(w)
			continue
		var fs := _fields(w)
		if fs.is_empty():
			await _put_away(w)
			continue
		var box = fs[0]
		box.grab_focus()
		await _frames(2)
		if box is LineEdit: box.edit()
		await _frames(2)
		await _keys(w, "9z9")
		await _frames(2)
		var had := String(box.text)
		var caret: int = box.caret_column if box is LineEdit else box.get_caret_column()
		var focused: bool = w.gui_get_focus_owner() == box
		looked += 1
		var verdicts := PackedStringArray()
		for sz in [Vector2i(int(p[0]), int(p[1])), first]:
			get_window().size = sz
			await _frames(20)
			if not is_instance_valid(w) or not w.visible:
				verdicts.append("closed")
				break
			if not is_instance_valid(box):
				verdicts.append("field rebuilt")
				break
			if String(box.text) != had: verdicts.append("text '%s' -> '%s'" % [had, box.text])
			var now: int = box.caret_column if box is LineEdit else box.get_caret_column()
			if now != caret: verdicts.append("caret %d -> %d" % [caret, now])
			if focused and w.gui_get_focus_owner() != box: verdicts.append("focus lost to %s" % w.gui_get_focus_owner())
		print("FIELD %s [%s] focused=%s text='%s' %s" % [name_, w.title if is_instance_valid(w) else "", focused, had.substr(0, 30), "; ".join(verdicts)])
		if not verdicts.is_empty(): bad.append("%s: %s" % [name_, "; ".join(verdicts)])
		get_window().size = first
		await _frames(12)
		if is_instance_valid(w): await _put_away(w)
	_ok("CONTROL: dialogs with a field were looked at", looked >= 5, str(looked))
	_ok("a resize keeps focus, caret and half-typed text", bad.is_empty(), "%d of %d: %s" % [bad.size(), looked, " | ".join(bad).substr(0, 700)])


## A resizable desktop dialog open while the app window is shrunk, then closed: what size is remembered, and what size it
## reopens at once the window is large again.
func _w_saved() -> void:
	var first := get_window().size
	var p := _arg("--to", "900x640").split("x")
	var openers := {"new world": func(): app.open_new_world(), "export": func(): app.open_export_dialog(), "data manager": func(): app.open_data_manager(),
		"faction roster": func(): app.open_faction_roster(), "travel library": func(): app.open_travel_library(), "shortcuts": func(): app.open_shortcuts()}
	for name_ in openers:
		var before := _shown()
		(openers[name_] as Callable).call()
		await _frames(20)
		var w := _new_one(before)
		if w == null:
			print("SAVED %s: did not open" % name_)
			continue
		var s0 := w.size
		var key := DccWidgets.window_key(w)
		get_window().size = Vector2i(int(p[0]), int(p[1]))
		await _frames(30)
		var s1 := w.size
		get_window().size = first
		await _frames(30)
		var s2 := w.size
		w.hide()
		await _frames(10)
		var kept := DccSettings.window_size(key)
		before = _shown()
		(openers[name_] as Callable).call()
		await _frames(20)
		var w2 := _new_one(before)
		var s3 := w2.size if w2 != null else Vector2i.ZERO
		print("SAVED %s: opened %s | shrunk %s | window back %s | remembered %s | reopened %s min %s" % [name_, s0, s1, s2, kept, s3, w2.min_size if w2 != null else Vector2i.ZERO])
		if w2 != null: await _put_away(w2)
	_ok("measured", true)


## The seed, typed and not committed, in New World while the app window shrinks: where the keys are, what the box shows and what
## Create would use, before and after, with whether the form restacked. Grades nothing but the text.
func _w_seed() -> void:
	var p := _arg("--to", "900x700").split("x")
	app.open_new_world()
	await _frames(40)
	var d: Window = app.new_world_dialog
	var box: LineEdit = d.seed_input.get_line_edit()
	var at: Vector2 = box.get_global_rect().position + box.get_global_rect().size * Vector2(0.3, 0.5)
	var px: Vector2 = get_window().get_final_transform() * (at * d.content_scale_factor + Vector2(d.position))
	for down in [true, false]:
		var m := InputEventMouseButton.new()
		m.button_index = MOUSE_BUTTON_LEFT
		m.position = px
		m.pressed = down
		get_window().push_input(m)
		await _frames(2)
	await _frames(4)
	var a := InputEventKey.new()
	a.keycode = KEY_A
	a.ctrl_pressed = true
	a.pressed = true
	get_window().push_input(a)
	await _frames(2)
	await _keys(get_window(), "123456789")
	var stacked0: bool = d._left_col.get_parent() == d._body
	print("MEAS seed before: focus_in_box=%s text='%s' value=%d dialog %s stacked=%s" % [d.gui_get_focus_owner() == box, box.text, int(d.seed_input.value), d.size, stacked0])
	get_window().size = Vector2i(int(p[0]), int(p[1]))
	await _frames(30)
	var same: bool = app.new_world_dialog == d and d.visible
	d = app.new_world_dialog
	box = d.seed_input.get_line_edit()
	print("MEAS seed after: same_dialog=%s focus_in_box=%s text='%s' value=%d request=%s dialog %s stacked=%s" % [same, d.gui_get_focus_owner() == box, box.text, int(d.seed_input.value), d.request().get("seed"), d.size, d._left_col.get_parent() == d._body])
	_ok("the typed seed is kept", int(d.request().get("seed")) == 123456789, str(d.request().get("seed")))
