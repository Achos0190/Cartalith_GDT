extends Node
## Rename world (owner, 2026-12-27), on the real shell with real input events: the menu bar's pencil and name,
## the phone's app-bar pill, and `File > Rename world…` (on a phone through MENU).
##
##   desktop: godot --path . _rename_world_probe.tscn -- --vp 1600x900
##   tablet : godot --path . _rename_world_probe.tscn -- --force-touch --vp 1280x800        (with --resolution 1280x800; a density makes it a phone)
##   phone  : godot --path . _rename_world_probe.tscn -- --force-touch --vp 1080x2340 --density 2.8125
##   `--shots DIR` saves the frame with the pencil and the one with the field open.
##   `--bar` (desktop and tablet, `--ui-scale F` optional) runs the menu bar leg instead: every button of the bar
##   inside the window for a short, five generated and a 48-character name, and after a live resize and a live
##   UI scale change. Skipped on a phone, which has no menu bar.
##
## Windowed, from a project copy with its own `config/name` and an empty APPDATA.
##
## What it protects: each route opens one field holding the current name; Enter and Rename save it; Esc and
## Cancel leave it; an empty or too long name is refused with a reason and changes nothing; the pill, the phone
## menu's head and the Recent worlds row show the new name; the bar still fits with the longest name; a rename
## marks the world unsaved and nothing else does.
var _fails := 0
var _checks := 0
var _shots := ""
var _app: Node
var _bridge
var _view: SubViewport
var _mode := ""


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print(("  ok    " if cond else "  FAIL  ") + what)
	if not cond:
		_fails += 1


func _settle(n: int = 4) -> void:
	for _i in n:
		await get_tree().process_frame


func _shot(tag: String) -> void:
	if _shots == "":
		return
	await _settle(6)
	await RenderingServer.frame_post_draw
	var p := _shots.path_join("%s_%s.png" % [_mode, tag])
	_view.get_texture().get_image().save_png(p)
	print("SHOT %s" % p)


## A control's rect in the viewport's coordinates, through its embedded window when it is in one.
func _rect(c: Control) -> Rect2:
	var xf := c.get_global_transform_with_canvas()
	var r := Rect2(xf * Vector2.ZERO, c.size * xf.get_scale())
	var win := c.get_window()
	if win != _view and win != get_tree().root and win.is_embedded():
		var f := win.get_final_transform()
		r = Rect2(Vector2(win.position) + f * r.position, r.size * f.get_scale())
	return r


func _click_at(at: Vector2) -> void:
	var mm := InputEventMouseMotion.new()
	mm.position = at
	mm.global_position = at
	mm.relative = Vector2(0, 2)
	_view.push_input(mm, true)
	await _settle(2)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		_view.push_input(ev, true)
		await _settle(2)
	await _settle(6)


func _click(c: Control, what: String) -> void:
	var r := _rect(c)
	var shown := c.is_visible_in_tree() and Rect2(Vector2.ZERO, _view.get_visible_rect().size).has_point(r.get_center())
	_ok(shown, "%s is on screen at %s" % [what, str(r)])
	if shown:
		await _click_at(r.get_center())


func _key(code: Key, ctrl: bool = false, uni: int = 0) -> void:
	for down in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.unicode = uni
		ev.ctrl_pressed = ctrl
		ev.pressed = down
		_view.push_input(ev, true)
	await _settle(1)


## Replaces the focused field's text by typing: select all, then one key event per character.
func _type(text: String) -> void:
	await _key(KEY_A, true)
	await _key(KEY_DELETE)
	for ch in text:
		await _key(KEY_NONE, false, ch.unicode_at(0))
	await _settle(4)


## The open Rename world dialog, `{dlg, field}`, or `{}`.
func _dialog() -> Dictionary:
	for d in get_tree().root.find_children("*", "ConfirmationDialog", true, false):
		var dlg := d as ConfirmationDialog
		if dlg.visible and not dlg.is_queued_for_deletion():
			var f := dlg.find_children("*", "LineEdit", true, false)
			if f.size() == 1:
				return {"dlg": dlg, "field": f[0]}
	return {}


func _labels_in(root: Node) -> String:
	var out := PackedStringArray()
	for l in root.find_children("*", "Label", true, false):
		if (l as Label).is_visible_in_tree():
			out.append((l as Label).text)
	return " | ".join(out)


func _button_in(root: Node, text: String) -> Button:
	for b in root.find_children("*", "Button", true, false):
		if (b as Button).text.nocasecmp_to(text) == 0 and (b as Button).is_visible_in_tree():
			return b
	return null


func _label_control(text: String) -> Label:
	for l in _app.find_children("*", "Label", true, false):
		if (l as Label).text.nocasecmp_to(text) == 0 and (l as Label).is_visible_in_tree():
			return l
	return null


func _name() -> String:
	return _bridge.world_gen.get_world_name()


func _pill() -> String:
	return _app.status_slot_text("top_world")


func _edit() -> Control:
	return _app.get("_world_edit") as Control


func _file_popup() -> PopupMenu:
	for n in _app.find_children("*", "MenuButton", true, false):
		if (n as MenuButton).text == "File":
			return (n as MenuButton).get_popup()
	return null


func _item(p: PopupMenu, text: String) -> int:
	for i in p.item_count:
		if p.get_item_text(i) == text:
			return i
	return -1


# -- the routes ----------------------------------------------------------------

## The pencil (desktop, tablet) or the app bar's pill (phone).
func _open_pencil() -> void:
	var c: Control = _edit().get_parent().get_parent() if _mode == "phone" else _edit()
	await _click(c, "the pill" if _mode == "phone" else "the pencil")


## The name itself in the menu bar.
func _open_name() -> void:
	await _click(_app._status_labels["top_world"], "the name")


## `File > Rename world…`: the bar menu, or MENU > File on a phone.
func _open_menu() -> void:
	if _mode == "phone":
		var tab := _label_control("MENU")
		if tab == null:
			_ok(false, "the phone has a MENU tab")
			return
		await _click(tab, "the MENU tab")
		await _settle(20)
		var file := _label_control("File")
		if file == null:
			_ok(false, "MENU lists File")
			return
		await _click(file, "the File row")
		await _settle(20)
		var row := _label_control("Rename world…")
		if row == null:
			_ok(false, "MENU > File lists Rename world…")
			return
		var at := row.get_parent()
		while at != null:
			if at is ScrollContainer:
				(at as ScrollContainer).ensure_control_visible(row)
			at = at.get_parent()
		await _settle(10)
		_head = _app._phone_menu._root_meta()
		await _click(row, "the Rename world row")
		await _settle(10)
		return
	var mb: MenuButton
	for n in _app.find_children("*", "MenuButton", true, false):
		if (n as MenuButton).text == "File":
			mb = n
	await _click(mb, "the File menu")
	var p := mb.get_popup()
	var idx := _item(p, "Rename world…")
	_ok(p.visible and idx >= 0 and not p.is_item_disabled(idx), "File lists Rename world…, enabled")
	if idx < 0:
		return
	for _i in p.item_count + 2:
		if p.get_focused_item() == idx:
			break
		await _key(KEY_DOWN)
	await _key(KEY_ENTER)
	await _settle(8)

var _head := ""


## The phone's prompt leaves the keyboard on its OK button (`DccWidgets.prompt`, every phone prompt), so there
## the field is tapped, as a person would.
func _take_keyboard(f: LineEdit) -> void:
	if not f.has_focus() and DccTheme.is_phone():
		await _click(f, "the name field")
		await _settle(3)


func _expect_dialog(route: String, holds: String) -> Dictionary:
	await _settle(6)
	var d := _dialog()
	_ok(not d.is_empty(), "%s opens the rename field" % route)
	if not d.is_empty():
		var f: LineEdit = d.field
		_ok(f.text == holds, "%s: the field holds '%s' (got '%s')" % [route, holds, f.text])
		await _take_keyboard(f)
		_ok(f.has_focus(), "%s: the field has the keyboard" % route)
	return d


func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("REFUSED: headless")
		get_tree().quit(2)
		return
	var args := OS.get_cmdline_user_args()
	var vp := "1600x900"
	var k := 0
	while k < args.size():
		var a := args[k]
		if a == "--shots":
			k += 1
			_shots = args[k]
		elif a == "--vp":
			k += 1
			vp = args[k]
		elif a == "--density":
			k += 1
		elif a == "--ui-scale":
			k += 1   # the shell reads it
		elif a != "--force-touch" and a != "--bar":
			print("ABORT: unrecognised argument %s" % a)
			get_tree().quit(2)
			return
		k += 1
	get_tree().create_timer(300.0).timeout.connect(func() -> void:
		print("WATCHDOG: the probe did not finish")
		get_tree().quit(2))
	if _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
	var parts := vp.split("x")
	_view = SubViewport.new()
	_view.size = Vector2i(int(parts[0]), int(parts[1]))
	_view.gui_embed_subwindows = true
	_view.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_view)
	if args.has("--force-touch"):
		Input.set_emulate_touch_from_mouse(true)
	_app = load("res://shell/app.tscn").instantiate()
	_view.add_child(_app)
	await get_tree().create_timer(1.5).timeout
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	await _settle(10)
	_mode = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_bridge = _app.bridge
	print("== %s, viewport %s ==" % [_mode, str(_view.get_visible_rect().size)])
	if args.has("--bar") and _mode == "phone":
		print("RESULT: SKIPPED (--bar measures the menu bar, and the phone has none; its app bar is checked by the run without --bar)")
		get_tree().quit(0)
		return
	if args.has("--bar"):
		await _bar()
	else:
		await _run()
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)


func _run() -> void:
	# -- no world ----------------------------------------------------------------
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	await _settle(6)
	_ok(_edit() != null and not _edit().is_visible_in_tree(), "no world: no pencil")
	var p := _file_popup()
	if p != null:
		p.about_to_popup.emit()
		var i := _item(p, "Rename world…")
		_ok(i >= 0 and p.is_item_disabled(i) and p.get_item_tooltip(i) == "No world to rename yet.",
			"no world: the menu row is disabled with its reason")

	_bridge.generate({"seed": 4242, "width_km": 2400.0, "grid_w": 128, "grid_h": 96,
		"archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _settle(2)
	while bool(_bridge.generating) and Time.get_ticks_msec() - t0 < 240000:
		await _settle(10)
	await _settle(40)
	if not bool(_bridge.has_world):
		_ok(false, "a world was generated")
		return
	var gen := _name()
	_ok(gen != "" and _pill() == "%s · 4242" % gen, "the pill shows '%s'" % _pill())
	_ok(_edit().is_visible_in_tree(), "a world: the pencil shows")
	await _shot("1_pencil")

	# -- Esc and Cancel leave it -------------------------------------------------
	_bridge.world_dirty = false
	await _open_pencil()
	var d := await _expect_dialog("pencil", gen)
	if d.is_empty():
		return
	await _shot("2_field")
	await _type("Not this one")
	await _key(KEY_ESCAPE)
	await _settle(8)
	var presses := 1
	if not _dialog().is_empty():
		await _key(KEY_ESCAPE)
		await _settle(8)
		presses = 2
	_ok(_dialog().is_empty() and _name() == gen, "Esc closes it (%d press) and leaves the name" % presses)
	await _open_pencil()
	d = await _expect_dialog("pencil again", gen)
	if d.is_empty():
		return
	await _type("Nor this")
	var cancel := _button_in(d.dlg, "Cancel")
	_ok(cancel != null, "the dialog has Cancel")
	if cancel != null:
		await _click(cancel, "Cancel")
	_ok(_dialog().is_empty() and _name() == gen and not _bridge.world_dirty, "Cancel leaves the name, nothing unsaved")

	# -- unchanged ---------------------------------------------------------------
	await _open_pencil()
	d = await _expect_dialog("pencil, unchanged", gen)
	await _key(KEY_ENTER)
	await _settle(8)
	_ok(_dialog().is_empty() and _name() == gen and not _bridge.world_dirty, "Enter on the unchanged name changes nothing")

	# -- pencil + Enter ----------------------------------------------------------
	await _open_pencil()
	d = await _expect_dialog("pencil, save", gen)
	await _type("  Eldra  ")
	await _key(KEY_ENTER)
	await _settle(8)
	_ok(_name() == "Eldra" and _pill() == "Eldra · 4242", "Enter saves, trimmed: '%s', pill '%s'" % [_name(), _pill()])
	_ok(_dialog().is_empty() and _bridge.world_dirty, "the dialog closed and the world is unsaved")

	# -- the name in the bar ------------------------------------------------------
	if _mode != "phone":
		await _open_name()
		d = await _expect_dialog("the name", "Eldra")
		await _type("Vale")
		var ok_btn: Button = (d.dlg as ConfirmationDialog).get_ok_button()
		await _click(ok_btn, "Rename")
		_ok(_name() == "Vale" and _pill() == "Vale · 4242", "Rename button saves from the name click: '%s'" % _name())

	# -- the menu route, with the status separator in the name ---------------------
	var before := _name()
	await _open_menu()
	d = await _expect_dialog("the menu row", before)
	if d.is_empty():
		return
	await _type("North · South")
	await _key(KEY_ENTER)
	await _settle(10)
	_ok(_name() == "North · South" and _pill() == "North · South · 4242", "the menu route saves: '%s'" % _pill())
	if _mode == "phone":
		## The phone menu's head splits the pill on " · "; the whole name must come back.
		var meta: String = _app._phone_menu._root_meta()
		_ok(meta.begins_with("North · South · "), "the MENU head shows the whole name: '%s' (before: '%s')" % [meta, _head])
		_app._phone_menu.close() if _app._phone_menu.has_method("close") else _app._phone_menu.hide()
		await _settle(10)

	# -- empty -------------------------------------------------------------------
	for bad in ["", "   "]:
		_bridge.world_dirty = false
		await _open_pencil()
		d = await _expect_dialog("empty leg", "North · South")
		if d.is_empty():
			return
		await _type(bad)
		await _key(KEY_ENTER)
		await _settle(12)
		var again := _dialog()
		_ok(not again.is_empty() and "A world name needs at least one letter or symbol." in _labels_in(again.dlg),
			"an empty name '%s' is refused with its reason" % bad)
		_ok(_name() == "North · South" and not _bridge.world_dirty, "and nothing changes")
		if not again.is_empty():
			_ok((again.field as LineEdit).text == "North · South", "the field offers the old name again")
			await _click(_button_in(again.dlg, "Cancel"), "Cancel")

	# -- too long, then the longest ------------------------------------------------
	var long := "Abcdefgh Ijklmnop Qrstuvwx Yzabcdef Ghijklmn Opqrstuv"
	await _open_pencil()
	d = await _expect_dialog("long leg", "North · South")
	await _type(long)
	await _key(KEY_ENTER)
	await _settle(12)
	d = _dialog()
	_ok(not d.is_empty() and "A world name can be at most 48 characters." in _labels_in(d.dlg), "54 characters are refused with the reason")
	_ok(_name() == "North · South", "and nothing changes")
	if d.is_empty():
		return
	_ok((d.field as LineEdit).text == long, "the field keeps what was typed, to shorten")
	await _take_keyboard(d.field)
	await _type("W".repeat(48))
	await _key(KEY_ENTER)
	await _settle(20)
	_ok(_name() == "W".repeat(48), "48 wide letters are taken")
	var screen := _view.get_visible_rect()
	if _mode == "phone":
		var pill: Control = _edit().get_parent().get_parent()
		var row: Control = pill.get_parent()
		var last: Control = row.get_child(row.get_child_count() - 1)
		_ok(screen.encloses(_rect(last)), "the app bar's last button stays on screen: %s" % str(_rect(last)))
		_ok(screen.encloses(_rect(_edit())) and _edit().is_visible_in_tree(), "and the pencil: %s" % str(_rect(_edit())))
		## The shell's own floor: 44 reference units at its phone scale, which is short side / 412 here (the
		## app bar's other buttons are this size).
		_ok(_rect(pill).size.y >= 44.0 * 1080.0 / 412.0 - 0.5, "the pill is as tall as a tap target: %s px" % str(_rect(pill).size.y))
	else:
		var theme_btn: Control = _edit().get_parent().get_child(_edit().get_parent().get_child_count() - 1)
		_ok(screen.encloses(_rect(theme_btn)), "the menu bar's last button stays on screen: %s" % str(_rect(theme_btn)))
		_ok(screen.encloses(_rect(_edit())), "and the pencil: %s" % str(_rect(_edit())))
	await _shot("3_longest")
	print("  pencil rect %s, name rect %s" % [str(_rect(_edit())), str(_rect(_app._status_labels["top_world"]))])

	# -- what else shows the name --------------------------------------------------
	await _open_pencil()
	d = await _expect_dialog("back to a short name", "W".repeat(48))
	await _type("Saltmarch")
	await _key(KEY_ENTER)
	await _settle(10)
	var path := ProjectSettings.globalize_path("user://rename_probe.ctl")
	_ok(bool(_bridge.project_save_with_documents(path, {}).get("ok", false)), "the project saves")
	DccSettings.remember_project(path)
	var fp := _file_popup()
	if fp != null:
		fp.about_to_popup.emit()
		var recent: PopupMenu = fp.find_child("RecentWorlds", false, false)
		_ok(recent != null and recent.item_count > 0 and recent.get_item_text(0).begins_with("Saltmarch — 4242"),
			"Recent worlds shows the new name: '%s'" % (recent.get_item_text(0) if recent != null and recent.item_count > 0 else ""))
	_ok(FileAccess.file_exists(path), "renaming did not move the project file")

	_app._close_world()
	await _settle(20)
	_ok(not _edit().is_visible_in_tree(), "closed: the pencil is gone")


## Waits for a world, then the frames the name, the readouts and the fit need.
func _generate(world_seed: int) -> void:
	_bridge.generate({"seed": world_seed, "width_km": 2400.0, "grid_w": 128, "grid_h": 96,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	var t0 := Time.get_ticks_msec()
	await _settle(2)
	while bool(_bridge.generating) and Time.get_ticks_msec() - t0 < 240000:
		await _settle(10)
	await _settle(30)


## Renames without the dialog (the routes are `_run()`'s); the shell is told as `rename_world()` tells it.
func _set_name(name_text: String) -> void:
	_ok(bool(_bridge.set_world_name(name_text).get("ok", false)), "the name '%s' is taken" % name_text)
	_app.set_status("top_world", _app._world_pill_text())
	await _settle(12)


## Every button of the menu bar is inside the window; undo, redo, the pencil and the theme square are shown;
## the name has at least a few letters' room, and all of its own when nothing had to give way for it.
func _measure(what: String) -> void:
	var row: Control = _app._menu_undo_btn.get_parent()
	var screen := _view.get_visible_rect().grow(0.5)
	var off := PackedStringArray()
	var buttons := 0
	for n in row.find_children("*", "BaseButton", true, false):
		var c := n as Control
		if not c.is_visible_in_tree():
			continue
		buttons += 1
		if not screen.encloses(_rect(c)):
			off.append("'%s' %s" % [(n as Button).text if (n as Button).text != "" else (n as Button).tooltip_text.left(20), str(_rect(c))])
	var theme_sq := row.get_child(row.get_child_count() - 1) as Control
	var kept: bool = _edit().is_visible_in_tree() == (bool(_bridge.has_world)) and theme_sq.is_visible_in_tree() \
		and _app._menu_undo_btn.is_visible_in_tree() and _app._menu_redo_btn.is_visible_in_tree()
	var l: Label = _app._status_labels["top_world"]
	var font := l.get_theme_font("font")
	var natural: float = font.get_string_size(l.text, HORIZONTAL_ALIGNMENT_LEFT, -1, l.get_theme_font_size("font_size")).x
	var hidden := PackedStringArray()
	for slot in ["cpu", "gpu", "mem", "res"]:
		if not (_app._status_labels["top_" + slot] as Control).visible:
			hidden.append(slot)
	if not (_app._wordmark_parts[0] as Control).visible:
		hidden.append("wordmark")
	print("  MEAS %s: window %s, %d buttons, name %d/%d, hidden %s, theme ends %d" % [what,
		str(_view.get_visible_rect().size), buttons, int(l.size.x), int(ceilf(natural)), str(hidden),
		int(_rect(theme_sq).end.x)])
	_ok(buttons >= 7 and off.is_empty(), "%s: every button on screen %s" % [what, str(off)])
	_ok(kept, "%s: undo, redo, pencil and theme are shown" % what)
	_ok(l.size.x >= minf(natural, 40.0), "%s: the name has room (%d)" % [what, int(l.size.x)])


func _bar() -> void:
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	await _settle(10)
	await _measure("no world")
	for world_seed in [4242, 24601, 7, 99, 123456789]:
		await _generate(world_seed)
		await _measure("generated %d '%s'" % [world_seed, _pill()])
	await _set_name("Al")
	await _measure("short name")
	var shown_short := (_app._status_labels["top_res"] as Control).visible
	await _set_name("W".repeat(48))
	await _measure("48 characters")
	await _shot("bar_long")
	# -- refit: the window, the UI scale and the name ------------------------------
	var start := _view.size
	var units := _view.get_visible_rect().size.x
	## Narrowed only as far as the layout is for: 880 units on the PC, 640 on the tablet.
	if units * 0.75 >= (880.0 if _mode == "desktop" else 640.0):
		await _resize(Vector2i(start.x * 3 / 4, start.y))
		await _measure("window narrowed live")
	await _resize(Vector2i(start.x * 2, start.y * 2))
	await _measure("window widened live")
	if _mode == "desktop":
		_ok((_app._status_labels["top_res"] as Control).visible, "wide again, the readouts are back")
		DccSettings.set_ui_scale(1.5)
		_app.ui_scale_changed()
		await _settle(30)
		await _measure("UI 150 % live")
	await _resize(start)
	await _set_name("Al")
	await _measure("short again")
	_ok((_app._status_labels["top_res"] as Control).visible == shown_short, "the short name's readouts are as before")


## Resizes the hosting viewport and tells the shell, as the root window's `size_changed` would (a SubViewport
## host raises none), then waits out the shell's resize debounce.
func _resize(px: Vector2i) -> void:
	_view.size = px
	_app._on_window_resized()
	await get_tree().create_timer(1.0).timeout
	await _settle(10)
