extends "res://_closebutton_recheck_probe.gd"

## The close button's last commits, and both lanes together, in the real main window (2026-12-23). `-- --vleg <leg>`:
##   xlist     the x with the waiting list open: the question, Cancel, Back, Esc; the list, its scroll, row and ring stay
##   busylist  the list open, a run, x, "Keep waiting", the run ends: what the list shows then; then x and the ordinary question
##   leave     the list open, "Discard and exit" ends the app
##   pending   Close project while the store has written only a part of the library, and while a new name waits
##   flow      Close project, pictures, a new project, pictures, a restart (a second process reads)
##   typedtown a town's name in the right dock and in the place editor, Ctrl+S and Share project, then Delete and Enter
##   saveclose a name typed, Close project, "Save and close": the name is in the file

const Cards := preload("res://shell/regenerate_cards.gd")

func _rd() -> Node: return app.right_dock_ctrl
func _ring() -> Vector2: return app.viewport.tool_overlay.place_ring
func _listing() -> bool: return _rd().waiting_list_open() and _rd()._waiting_frame.is_visible_in_tree()
func _rows() -> int: return Cards.shown_rows(app.bridge.regenerate_unfitted()).size()
func _drawn() -> int: return _rd()._waiting_col.find_children("WaitingPlace*", "", true, false).size()
func _hits() -> Array: return _rd()._waiting_col.find_children("ShowPlace*", "", true, false)
func _catalog() -> int: return app.bridge.as_pin_catalog().size()
func _uids() -> String: return str(app.bridge.as_pin_catalog().map(func(q): return q["uid"]))

## What the shell's own Generate would run now.
func _regen() -> void:
	app.bridge.generate(app.new_world_dialog.generate_request())

func _waiting_world(cells := 256) -> void:
	await _shut_all()
	_run(1300, cells)
	await _until_idle()
	app.new_world_dialog.adopt_opened_world(1300, app.bridge.grid_size(), app.bridge.last_width_km)
	for i in app.bridge.settlements().size(): app.bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
	app.bridge.param_set("climate.lat_n", 67.0)
	_regen()
	await _until_idle()
	await _frames(30)
	if not _rd().waiting_list_open(): app.open_waiting_list()
	await _frames(20)
	_ok("CONTROL: the list is open with rows", _listing() and _rows() > 5, "%d" % _rows())

## A press on row `i`, scrolled to.
func _row(i: int) -> void:
	var b: Button = _hits()[i]
	_rd()._waiting_scroll.ensure_control_visible(b)
	await _frames(20)
	await _click(get_window().get_final_transform() * (b.get_global_transform_with_canvas() * (b.size * Vector2(0.12, 0.2))))
	await _frames(20)
	_ok("CONTROL: the row's press rings its place", _ring() != Vector2.INF and _rd()._waiting_chosen != "")

func _now() -> String:
	return str([_rd().waiting_list_open(), _listing(), _rd()._waiting_chosen, _rd()._waiting_scroll.scroll_vertical, _ring(), app.right_dock.visible])

func _v_xlist() -> void:
	await _waiting_world()
	await _row(6)
	var was := _now()
	for how in ["Cancel", "Back", "Esc"]:
		_post()
		if not _ok("x with the list open: the question comes", await _question()): return _finish()
		await _frames(10)
		var q: AcceptDialog = app._quit_prompt
		_ok("... on the screen, on top, with the keyboard", Rect2(Vector2.ZERO, get_window().size).grow(2).encloses(Rect2(q.position, q.size)) and q.has_focus() and get_window().get_embedded_subwindows()[-1] == q, "%s %s" % [q.position, q.size])
		_ok("... and the list is as it was under it", _now() == was, "%s, was %s" % [_now(), was])
		var at := _mid(_hits()[7])
		if not Rect2(q.position, q.size).grow(12).has_point(at):
			await _click(at)
			_ok("... a click on a row beside the question does nothing", _now() == was, _now())
		match how:
			"Cancel": await _click(_mid(_button(q, "Cancel")))
			"Back": _back()
			"Esc": await _tap(KEY_ESCAPE)
		await _frames(15)
		_ok("%s closes the question alone, the list is as it was" % how, not (is_instance_valid(app._quit_prompt) and app._quit_prompt.visible) and _now() == was, "%s, was %s" % [_now(), was])
	await _row(8)
	_ok("the list hears again", _now() != was)
	_back()
	await _frames(20)
	print("MEAS xlist Back with the list alone: ", _now(), " windows ", _names())
	if DccTheme.is_phone(): _ok("on the phone Back closes the list, not the app", not _rd().waiting_list_open() and _ring() == Vector2.INF)
	_finish()

func _v_busylist() -> void:
	await _waiting_world(768)
	await _row(3)
	for level in [0.6, 0.42]:
		app.bridge.param_set("sea_level", level)
		_regen()
		while not app.busy_overlay.is_blocking(): await get_tree().process_frame
		await _frames(6)
		_post()
		if not _ok("x during the run: the question comes", await _question()): return _finish()
		await _frames(6)
		var wait := _button(app._quit_prompt, "Keep waiting")
		if not _ok("CONTROL: it offers to wait, the run is on", wait != null and app.bridge.generating): return _finish()
		print("MEAS busylist during the run: ", _now())
		await _click(_mid(wait))
		await _frames(6)
		_ok("Keep waiting answers it, the run goes on", not is_instance_valid(app._quit_prompt) and app.bridge.generating)
		await _until_idle()
		await _frames(40)
		var places := Cards.shown_rows(app.bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place").size()
		_ok("the run over: no question, the list lists the world that is there", not (is_instance_valid(app._quit_prompt) and app._quit_prompt.visible) and _listing() and _drawn() == places and places > 0, "%s drawn %d, places %d" % [_now(), _drawn(), places])
		await _row(2)
	# The question left open until the run is over: the ordinary one comes over the list.
	_regen()
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(6)
	_post()
	await _question()
	await _until_idle()
	await _frames(30)
	_ok("left open: the ordinary question stands over the list", await _question() and _button(app._quit_prompt, "Save and exit") != null and _listing(), _now())
	_ok("... with the keyboard", app._quit_prompt.has_focus())
	await _click(_mid(_button(app._quit_prompt, "Cancel")))
	await _frames(20)
	_ok("... Cancel: the list is there, with its rows", _listing() and _drawn() > 0, _now())
	await _row(1)
	_back()
	await _frames(20)
	print("MEAS busylist Back: ", _now())
	_finish()

func _v_leave() -> void:
	await _waiting_world()
	await _row(3)
	_post()
	if not _ok("the question comes", await _question()): return _finish()
	await _frames(6)
	_ending = true
	await _click(_mid(_button(app._quit_prompt, "Discard and exit")))
	await get_tree().create_timer(20.0).timeout
	_ending = false
	_ok("Discard and exit ends the app", false)
	_finish()

func _v_pending() -> void:
	app._library_store_timer.stop()
	var n := _make_pictures("a", 80)
	var r: Dictionary = app.bridge.as_store_sync(1)
	print("MEAS pending: one short write: ", r, " on disk ", _on_disk())
	_ok("CONTROL: a part is written, more is pending", bool(r.get("pending", false)) and _on_disk() < n, "%d of %d" % [_on_disk(), n])
	app._close_world()
	_ok("closed with a write pending: all on disk and in the library", _on_disk() == n and _catalog() == n, "%d on disk, %d in the library, of %d" % [_on_disk(), _catalog(), n])
	# A new name that waits when the project closes.
	_run(1201)
	await _until_idle()
	app._library_store_timer.stop()
	var cat: Array = app.bridge.as_pin_catalog()
	var renamed: Dictionary = app.bridge.world_gen.as_pin_update(String(cat[1]["uid"]), "Another name", "#22aa33")
	_ok("CONTROL: renamed", bool(renamed.get("ok", false)), str(renamed))
	var before := _uids()
	app._close_world()
	_ok("a new name just before the close is kept", _uids() == before and before.contains(String(renamed.get("uid", "?"))))
	app._close_world()
	app._close_world()
	_ok("closed twice more: the library is the same", _uids() == before)
	_ok("the shell's writer is still there", app._library_store_open and is_instance_valid(app._library_store_timer))
	app._library_store_timer.start(0.25)
	n = _catalog() + _make_pictures("late", 3)
	await get_tree().create_timer(4.0).timeout
	_ok("and writes what comes later", _on_disk() == n and _catalog() == n, "%d on disk, %d in the library, want %d" % [_on_disk(), _catalog(), n])
	_finish()

func _v_flow() -> void:
	app._write_project(_path("one.ctl"))
	await _idle()
	var t0 := Time.get_ticks_msec()
	app._close_world()
	print("MEAS flow: Close project takes %d ms" % (Time.get_ticks_msec() - t0))
	await _shut_all()
	var n := _make_pictures("closed", 10)
	_run(1400)
	await _until_idle()
	_ok("a new project: the library still has them", _catalog() == n, "%d of %d" % [_catalog(), n])
	n += _make_pictures("new", 10)
	app._write_project(_path("two.ctl"))
	await _idle()
	await app.open_project_busy(_path("one.ctl"))
	_ok("the first project opened: the library is the device's, not the project's", _catalog() == n, "%d of %d" % [_catalog(), n])
	await get_tree().create_timer(4.0).timeout
	_ok("all on disk", _on_disk() == n and n == 20, "%d of %d" % [_on_disk(), n])
	t0 = Time.get_ticks_msec()
	app._close_world()
	print("MEAS flow: Close project with %d pictures takes %d ms" % [n, Time.get_ticks_msec() - t0])
	var said: Array = []
	OS.execute(OS.get_executable_path(), ["--headless", "--path", ProjectSettings.globalize_path("res://"), "res://_closebutton_probe.tscn", "--", "--leg", "library_read"], said)
	_ok("a restart has all of them", String(said[0]).contains("LIBRARY %d" % n), String(said[0]).get_slice("LIBRARY ", 1).left(12).strip_edges())
	_finish()

func _v_typedtown() -> void:
	app._write_project(_path())
	await _idle()
	var shared := [0]
	app._share_spy = func(_p): shared[0] += 1
	for where in ["dock", "editor"]:
		for how in ["Ctrl+S", "Share project"]:
			var le: LineEdit = null
			if where == "dock":
				le = await _town_field_of(0)
			else:
				app.place_editor_window.open_for_tab(1, "overview")
				await _frames(30)
				for l in app.place_editor_window.find_children("*", "LineEdit", true, false):
					if le == null and l.is_visible_in_tree() and l.editable and l.text == _town(1): le = l
			if not _ok("CONTROL %s, %s: the cursor is in the name" % [where, how], le != null and await _enter(le)): continue
			await _type("Zyx")
			var n: int = app.bridge.settlements().size()
			var text := le.text
			if how == "Ctrl+S": await _tap(KEY_S, true)
			else: await app.share_project()
			await _idle()
			_ok("%s, %s: the cursor stays in the text" % [where, how], is_instance_valid(le) and le.has_focus() and le.text == text, _focus())
			await _tap(KEY_DELETE)
			await _frames(10)
			await _tap(KEY_ENTER)
			await _frames(30)
			_ok("%s, %s, then Delete and Enter: no town is gone, no question is open" % [where, how], app.bridge.settlements().size() == n and _shown().all(func(w): return w == app.place_editor_window), "%d of %d, windows %s" % [app.bridge.settlements().size(), n, _names()])
			print("MEAS typedtown %s, %s: names now '%s', '%s'" % [where, how, _town(0), _town(1)])
			await _shut_all()
	_ok("CONTROL: shared twice", shared[0] == 2, str(shared[0]))
	_finish()

func _v_saveclose() -> void:
	app._write_project(_path())
	app.current_project_path = _path()
	await _idle()
	var le := await _town_field_of(0)
	if not _ok("CONTROL: the cursor is in the name", le != null and await _enter(le)): return _finish()
	await _type("Zyx")
	app.bridge.mark_world_dirty()
	app.confirm_unsaved_world("Close project", "Close it?", "Discard and close", "Save and close", app._close_world)
	await _frames(20)
	var b := _button(_top(), "Save and close")
	if not _ok("CONTROL: the question is open", b != null): return _finish()
	await _click(_mid(b))
	await _idle()
	await _frames(30)
	_ok("Save and close: the project is closed", not app.bridge.has_world)
	await app.open_project_busy(_path())
	await _idle()
	_ok("and the typed name is in the file", _town(0).contains("Zyx"), _town(0))
	_finish()

## A click beside a question, then the keyboard: does the question still hear it? Runs on the shell before both lanes as well.
func _v_escafter() -> void:
	for clicks in [0, 1]:
		for key in [KEY_ESCAPE, KEY_TAB]:
			var said := [""]
			var card: AcceptDialog = app._confirm("Card", "A question.", "Yes", func(): said[0] = "yes")
			await _frames(15)
			if clicks > 0:
				await _click(_outside())
				await _frames(5)
			var focus := card.has_focus()
			var before := card.gui_get_focus_owner()
			await _tap(key)
			await _frames(10)
			var up := is_instance_valid(card) and card.visible
			print("MEAS escafter: %d click(s) beside, then %s: had the keyboard %s, still open %s, the cursor moved %s" % [clicks, OS.get_keycode_string(key), focus, up, up and card.gui_get_focus_owner() != before])
			if up: await _put_away(card)
	_finish()

## The project's picture, saved with the list open and a place ringed: is the ring in it?
func _v_ringpic() -> void:
	await _waiting_world()
	await _row(3)
	var has := func(png: PackedByteArray) -> int:
		var im := Image.new()
		if png.is_empty() or im.load_png_from_buffer(png) != OK: return -1
		im.convert(Image.FORMAT_RGB8)
		var n := 0
		for y in im.get_height():
			for x in im.get_width():
				var c := im.get_pixel(x, y)
				n += int(absf(c.r - 0.878) + absf(c.g - 0.639) + absf(c.b - 0.290) < 0.3)
		return n
	var with_ring := PackedByteArray(app._capture_preview_png())
	app.viewport.tool_overlay.set_place_ring(Vector2.INF)
	await _frames(5)
	var without := PackedByteArray(app._capture_preview_png())
	var a := Image.new()
	var b := Image.new()
	a.load_png_from_buffer(with_ring)
	b.load_png_from_buffer(without)
	var n := 0
	for y in a.get_height():
		for x in a.get_width():
			n += int(absf(a.get_pixel(x, y).get_luminance() - b.get_pixel(x, y).get_luminance()) > 0.05)
	print("MEAS ringpic: picture %s, ring-coloured pixels %d with the ring, %d without; %d pixels differ" % [a.get_size(), has.call(with_ring), has.call(without), n])
	_finish()

## Close project, and another project opened, with the list open and a place ringed.
func _v_closelist() -> void:
	await _waiting_world()
	app._write_project(_path())
	await _idle()
	await _row(4)
	app._close_world()
	await _frames(30)
	_ok("Close project ends the list and its ring", not _rd().waiting_list_open() and _ring() == Vector2.INF, _now())
	await _shut_all()
	await app.open_project_busy(_path())
	await _idle()
	_ok("opened again: its settlements wait, the list is shut", _rows() > 5 and not _rd().waiting_list_open(), "%d, %s" % [_rows(), _now()])
	app.open_waiting_list()
	await _frames(20)
	await _row(4)
	_post()
	_ok("x over it: the question", await _question())
	_finish()
