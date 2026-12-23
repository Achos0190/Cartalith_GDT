extends "res://_popout_windows_probe.gd"
## **The Pop out / Dock button is an icon in the shell's own inks, and Close stays centred** (the owner, 2026-12-23;
## `PopoutHost.add_toggle_button`). Windowed, from a wiped user dir, under the window lock, like its parent:
##   Godot_v4.8-stable_win64_console.exe --path . --resolution 1400x900 res://_popicon_probe.tscn -- --form desktop --only state [--shots <dir>]
## The tablet and the phone have no such button; the parent's own legs for those forms check that.
## Protects, in every window that can pop out, docked and native: the picture without words, the words as tooltip and as the screen
## reader's name; the ends of the button row equally wide and nothing in it cut off or on top of something else; and, read off the
## pixels, the ink at rest, hovered, pressed and disabled, in the dark and in the light palette. `--shots` keeps the frames for the
## picture made for the owner; the old tree can run it too (its checks are then red).

func _state_all() -> void:
	DccSettings.set_popout_enabled(false)
	_specs.append({"name": "roster", "win": _app.faction_roster_window, "open": _roster_open})
	var planner: Window = _app.find_child("PlannerWindow", true, false)
	_ok(planner != null, "CONTROL: the planner's window exists")
	_specs.append({"name": "planner", "win": planner, "open": func() -> void: planner.open()})
	for s in _specs:
		var w: Window = s["win"]
		await _hide_all()
		(s["open"] as Callable).call()
		await _settle(12)
		_ok(w.visible and w.is_embedded(), "%s: open, docked" % s["name"])
		_look(w, s["name"], "Pop out", "pop_out")
		if s["name"] == "roster": await _frame(w, "docked")
		await PopoutHost.toggle(w)
		await _settle(12)
		_ok(not w.is_embedded(), "%s: popped out" % s["name"])
		_look(w, s["name"], "Dock", "dock")
		if s["name"] == "roster": await _frame(w, "native")
		await PopoutHost.toggle(w)
		await _settle(12)
		_look(w, s["name"] + " (docked again)", "Pop out", "pop_out")
		w.hide()
	var r: Window = _app.faction_roster_window
	for dark in [true, false]:
		if not dark:
			DccTheme.apply_theme(false)
			_app.rebuild_theme(true)
		_roster_open()
		await _settle(12)
		await _inks(r, "dark" if dark else "light")
		if not dark: await _frame(r, "light")
		r.hide()
		await _settle(4)


## What the button says and where the row's parts lie.
func _look(w: Window, nm: String, word: String, glyph: String) -> void:
	var b := _btn(w)
	_ok(b.text == "" and b.icon != null and DccIcons.PATHS.has(glyph) and b.icon == DccIcons.get_icon(glyph, 16, w.content_scale_factor), "%s: the button is the %s icon, no words" % [nm, glyph])
	_ok(b.accessibility_name == word and b.tooltip_text.get_slice("\n", 0) == word, "%s: its name and tooltip say \"%s\"" % [nm, word])
	var inside := Rect2(Vector2.ZERO, w.get_visible_rect().size)
	_ok(inside.encloses(b.get_global_rect()), "%s: it lies inside the window" % nm)
	var close: Button = w.get_ok_button()
	if not close.is_visible_in_tree(): return
	var row: Control = close.get_parent()
	_ok(row.get_combined_minimum_size().x <= row.size.x + 0.5, "%s: the button row fits (%.0f of %.0f)" % [nm, row.get_combined_minimum_size().x, row.size.x])
	var at := close.get_index()
	_ok(absf((row.get_child(at - 1) as Control).size.x - (row.get_child(at + 1) as Control).size.x) <= 1.0 and row.get_child(at - 2).size.x == row.get_child(at + 2).size.x,
		"%s: Close stands in the middle (gaps %.0f and %.0f, ends %.0f and %.0f)" % [nm, row.get_child(at - 1).size.x, row.get_child(at + 1).size.x, row.get_child(at - 2).size.x, row.get_child(at + 2).size.x])
	var parts: Array = row.find_children("*", "Button", true, false).filter(func(c): return c.is_visible_in_tree())
	var bad: Array = []
	for i in parts.size():
		var p: Button = parts[i]
		if not inside.encloses(p.get_global_rect()) or p.size.x + 0.5 < p.get_minimum_size().x: bad.append(p.text + " cut off")
		for j in i:
			if p.get_global_rect().intersects(parts[j].get_global_rect()): bad.append("%s on %s" % [p.name, parts[j].name])
	_ok(bad.is_empty(), "%s: no button of the row is cut off or covered %s" % [nm, bad])


## The pixels of the docked button in its four states: every pixel is a mix of the button's ground and the one ink.
func _inks(w: Window, palette: String) -> void:
	var b := _btn(w)
	for state in ["normal", "hover", "pressed", "disabled"]:
		var at := b.get_global_rect().get_center()
		var m := InputEventMouseMotion.new()
		m.relative = Vector2(1, 1)
		m.position = Vector2(w.position) + (at if state in ["hover", "pressed"] else Vector2(5, 60))
		get_viewport().push_input(m, true)
		if state == "pressed": get_viewport().push_input(_mouse(m.position, true), true)
		b.disabled = state == "disabled"
		await _settle(4)
		var r := Rect2i(b.get_global_rect())
		r.position += w.position
		## The icon's own square, and the button's ground just left of it.
		var img := get_viewport().get_texture().get_image().get_region(Rect2i(r.get_center() - Vector2i(9, 9), Vector2i(18, 18)))
		var ground := get_viewport().get_texture().get_image().get_pixel(r.position.x + 8, r.get_center().y)
		if _shots != "": get_viewport().get_texture().get_image().get_region(r.grow(6)).save_png(_shots.path_join("ink_%s_%s.png" % [palette, state]))
		var ink := DccTheme.c({"normal": "text_secondary", "hover": "accent", "pressed": "accent", "disabled": "text_ghost"}[state])
		var d := Vector3(ink.r - ground.r, ink.g - ground.g, ink.b - ground.b)
		var most := 0.0
		var off := 0.0
		for y in img.get_height():
			for x in img.get_width():
				var c := img.get_pixel(x, y)
				var v := Vector3(c.r - ground.r, c.g - ground.g, c.b - ground.b)
				var t := v.dot(d) / d.dot(d)
				most = maxf(most, t)
				off = maxf(off, (v - d * t).length())
		## A 1.2 px line covers one pixel; 0.6 of its ink is a line, a missing icon is 0.
		_ok(most > 0.6 and most < 1.05 and off < 0.04, "%s palette, %s: drawn in %s on %s (strongest %.2f, other colours %.3f)" % [palette, state, ink.to_html(false), ground.to_html(false), most, off])
		if state == "pressed":
			m = InputEventMouseMotion.new()
			m.position = Vector2(w.position) + Vector2(5, 60)
			m.button_mask = MOUSE_BUTTON_MASK_LEFT
			get_viewport().push_input(m, true)
			get_viewport().push_input(_mouse(m.position, false), true)   # let go beside the button: nothing is run
	b.disabled = false


func _mouse(at: Vector2, down: bool) -> InputEventMouseButton:
	var e := InputEventMouseButton.new()
	e.position = at
	e.global_position = at
	e.button_index = MOUSE_BUTTON_LEFT
	e.pressed = down
	return e


## Keeps the window's own pixels and where its button stands, for the owner's picture.
func _frame(w: Window, tag: String) -> void:
	if _shots == "": return
	await RenderingServer.frame_post_draw
	var img: Image = get_viewport().get_texture().get_image().get_region(Rect2i(w.position, w.size)) if w.is_embedded() else w.get_texture().get_image()
	img.save_png(_shots.path_join(tag + ".png"))
	print("SHOT %s button %s window %s" % [tag, _btn(w).get_global_rect(), w.size])
