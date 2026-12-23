extends "res://_closebutton_probe.gd"
## The verifier's own attacks on `shell/modal_gate.gd` and the exit question (2026-12-23). Same rules as `_closebutton_probe.gd`,
## whose helpers it uses: Windows only, windowed, scratch APPDATA, the shell in the REAL main window. Runs on the tree before the
## fix too, so every `MEAS` line can be compared line by line. Events go in through `Input.parse_input_event`, which is where
## the operating system's events enter, not through `Window.push_input`.
##   -- --vleg <leg>   block | nested | touchnext | text | textsave | card | swap | export | drag | inside | reopen | back | popout | twice | big | lib | libidle | saveexit
## `MEAS` lines are measurements, `CLOSEBTN` lines are checks. Must never be read as a pass when no `RESULT` line is printed.

var _vleg := ""
var _reach := {}
var _rec := false


## Counts one thing that reached the shell, by name.
func _hit(what: String) -> void:
	## Hover alone is told apart only in the leg `block`: Godot itself lets it through behind a dialog, before the fix as well.
	if _rec and (what != "mouse_entered" or _vleg == "block"): _reach[what] = int(_reach.get(what, 0)) + 1


## Hears what gets through to the shell on every road an event can take.
class Deep extends Node:
	var host
	func _shortcut_input(e: InputEvent) -> void: host._hit("shortcut:" + e.get_class())
	func _unhandled_input(e: InputEvent) -> void: host._hit("unhandled:" + e.get_class())
	func _unhandled_key_input(_e: InputEvent) -> void: host._hit("unhandled_key")
	func _input(e: InputEvent) -> void: host._hit("input:" + e.get_class())


## Listens on every control of the shell that is not inside a window of its own.
func _wire(n: Node) -> void:
	for c in n.get_children():
		if c is Window or c is SubViewport: continue
		if c is Control:
			var id := String(c.name)
			c.gui_input.connect(func(e: InputEvent): _hit("gui:" + e.get_class()))
			c.mouse_entered.connect(func(): _hit("mouse_entered"))
			c.focus_entered.connect(func(): _hit("focus:" + id))
			if c is BaseButton: c.pressed.connect(func(): _hit("pressed:" + id))
		_wire(c)


func _send(e: InputEvent) -> void:
	if e is InputEventFromWindow: e.window_id = 0
	Input.parse_input_event(e)
	Input.flush_buffered_events()


func _motion(at: Vector2, mask := 0, pen := false) -> void:
	var m := InputEventMouseMotion.new()
	m.position = at; m.global_position = at; m.button_mask = mask; m.relative = Vector2(7, 5)
	if pen: m.pressure = 0.6; m.tilt = Vector2(0.3, 0.2)
	_send(m)
	await _frames(1)


func _btn(at: Vector2, b: int, down: bool, dbl := false) -> void:
	var e := InputEventMouseButton.new()
	e.button_index = b; e.pressed = down; e.position = at; e.global_position = at; e.double_click = dbl
	e.button_mask = (1 << (b - 1)) if down else 0
	_send(e)
	await _frames(1)


func _press(at: Vector2) -> void:
	await _motion(at)
	await _btn(at, MOUSE_BUTTON_LEFT, true)
	await _btn(at, MOUSE_BUTTON_LEFT, false)


func _touch(at: Vector2, down: bool, idx := 0) -> void:
	var t := InputEventScreenTouch.new()
	t.index = idx; t.pressed = down; t.position = at
	_send(t)
	await _frames(1)


func _drag(at: Vector2, idx := 0) -> void:
	var t := InputEventScreenDrag.new()
	t.index = idx; t.position = at; t.relative = Vector2(9, 6)
	_send(t)
	await _frames(1)


func _tap(code: Key, ctrl := false, shift := false, alt := false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.keycode = code; k.physical_keycode = code; k.pressed = down
		k.ctrl_pressed = ctrl; k.shift_pressed = shift; k.alt_pressed = alt
		_send(k)
		await _frames(1)


## Points of the main window beside every open dialog; empty when dialogs cover it (the phone).
func _beside() -> Array:
	var out: Array = []
	var size := Vector2(get_window().size)
	var f := get_window().get_final_transform()
	for ix in 9:
		for iy in 7:
			var at := Vector2(size.x * (ix + 0.5) / 9.0, size.y * (iy + 0.5) / 7.0)
			var free := true
			for w in get_window().get_embedded_subwindows():
				if w.visible and (f * Rect2(Vector2(w.position) - Vector2(12, 48), Vector2(w.size) + Vector2(24, 60))).has_point(at): free = false
			if free: out.append(at)
	return out


## What the shell's state is, as text: the camera, the tool, the docks, the open windows.
func _state() -> String:
	var v = app.viewport
	var names := PackedStringArray()
	for w in get_window().get_embedded_subwindows():
		if w.visible: names.append(w.title if w.title != "" else w.get_class())
	return "zoom=%.4f cam=%s pan=%s tool=%s L=%s R=%s ring=%s win=%s" % [v._zoom, v._camera.position.round(), v._panning, app.armed_tool,
		app.is_dock_collapsed("left"), app.is_dock_collapsed("right"), app.context_broker != null and app.context_broker.ring_is_open(), ", ".join(names)]


func _flush(what: String) -> void:
	var keys := _reach.keys()
	keys.sort()
	var s := PackedStringArray()
	for k in keys: s.append("%s=%d" % [k, _reach[k]])
	print("MEAS %s | %s" % [what, "nothing" if s.is_empty() else " ".join(s)])
	_reach.clear()


## Every kind of input at the shell while a dialog is open, and whether the shell's state moved.
func _family(tag: String, keys_too: bool) -> void:
	var pts := _beside()
	var before := _state()
	_reach.clear()
	_rec = true
	if pts.size() > 0:
		for q in pts: await _motion(q)
		_flush(tag + " hover")
		var p: Vector2 = pts[pts.size() / 2]
		for b in [MOUSE_BUTTON_WHEEL_UP, MOUSE_BUTTON_WHEEL_DOWN, MOUSE_BUTTON_WHEEL_LEFT, MOUSE_BUTTON_RIGHT, MOUSE_BUTTON_MIDDLE, MOUSE_BUTTON_XBUTTON1]:
			for at in [p, pts[0], pts[-1]]:
				await _btn(at, b, true)
				await _btn(at, b, false)
		_flush(tag + " wheel, right, middle, x")
		for at in pts:
			await _btn(at, MOUSE_BUTTON_LEFT, true)
			await _motion(at + Vector2(20, 10), 1)
			await _btn(at + Vector2(20, 10), MOUSE_BUTTON_LEFT, false)
		_flush(tag + " left press-drag-release")
		await _btn(p, MOUSE_BUTTON_LEFT, true, true)
		await _btn(p, MOUSE_BUTTON_LEFT, false)
		await _motion(p, 0, true)
		await _btn(p, MOUSE_BUTTON_LEFT, true)
		await _motion(p + Vector2(30, 5), 1, true)
		await _btn(p, MOUSE_BUTTON_LEFT, false)
		_flush(tag + " double click, pen")
		for at in [p, pts[0]]:
			await _touch(at, true)
			await _drag(at + Vector2(25, 0))
			await _touch(at + Vector2(80, 0), true, 1)
			await _drag(at + Vector2(120, 0), 1)
			await _touch(at + Vector2(120, 0), false, 1)
			await _touch(at, false)
		_flush(tag + " touch, two fingers")
		var g := InputEventMagnifyGesture.new()
		g.position = p; g.factor = 1.3
		_send(g)
		await _frames(1)
		var g2 := InputEventPanGesture.new()
		g2.position = p; g2.delta = Vector2(3, 3)
		_send(g2)
		await _frames(1)
		_flush(tag + " gestures")
	if keys_too:
		for k in [KEY_F9, KEY_Q, KEY_MENU, KEY_F10, KEY_M, KEY_DELETE, KEY_BACKSPACE, KEY_F1, KEY_B]: await _tap(k)
		await _tap(KEY_ALT, false, false, true)
		await _tap(KEY_F10, false, true)
		for k in [KEY_Z, KEY_Y, KEY_S, KEY_F, KEY_N, KEY_O]: await _tap(k, true)
		await _tap(KEY_S, true, true)
		await _tap(KEY_J, false, true)
		for k in [KEY_TAB, KEY_TAB, KEY_LEFT, KEY_DOWN, KEY_SPACE, KEY_ENTER, KEY_ESCAPE]: await _tap(k)
		await _tap(KEY_TAB, false, true)
		_flush(tag + " keys")
		for a in ["ui_focus_next", "ui_accept", "ui_cancel", "ui_menu"]:
			for down in [true, false]:
				var ia := InputEventAction.new()
				ia.action = a; ia.pressed = down
				_send(ia)
				await _frames(1)
		var j := InputEventJoypadButton.new()
		j.button_index = JOY_BUTTON_A; j.pressed = true
		_send(j)
		await _frames(1)
		_flush(tag + " actions, joypad")
	_rec = false
	var after := _state()
	print("MEAS %s state %s" % [tag, "unchanged" if before == after else "CHANGED\n   from %s\n   to   %s" % [before, after]])


func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	_vleg = a[a.find("--vleg") + 1]
	get_tree().create_timer(600.0).timeout.connect(func():
		print("CLOSEBTN FAIL  WATCHDOG")
		_ending = false
		get_tree().quit(3))
	get_window().close_requested.connect(func(): _close_seen += 1)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	_spy = Spy.new()
	app.add_child(_spy)
	app.move_child(_spy, 0)
	while _shown().is_empty(): await get_tree().process_frame
	await _frames(30)
	print("MEAS form touch=%s phone=%s window=%s" % [DccTheme.is_touch(), DccTheme.is_phone(), get_window().size])
	await _put_away(_shown()[0])
	_run(1200)
	await _until_idle()
	if not _ok("CONTROL: there is a world", app.bridge.has_world): return _finish()
	var d := Deep.new()
	d.host = self
	app.add_child(d)
	app.move_child(d, 0)
	_wire(app)
	await call("_v_" + _vleg)


func _shut_all() -> void:
	for i in 4:
		for w in _shown(): await _put_away(w)


func _v_block() -> void:
	print("MEAS idle state " + _state())
	## Control: with nothing open the same events do reach the shell.
	_rec = true
	for p in _beside(): await _motion(p)
	_flush("CONTROL nothing open: hover")
	var mid: Vector2 = _beside()[30]
	await _btn(mid, MOUSE_BUTTON_WHEEL_UP, true)
	await _btn(mid, MOUSE_BUTTON_WHEEL_UP, false)
	await _touch(mid, true)
	await _touch(mid, false)
	await _tap(KEY_F9)
	_rec = false
	_ok("CONTROL: wheel, touch and key reach the shell with nothing open", _reach.size() >= 3)
	_flush("CONTROL nothing open: wheel, touch, F9")
	await _frames(20)
	await _shut_all()
	## A card, first with the keyboard in it, then without (a click beside it takes the focus away).
	var dlg: AcceptDialog = app._confirm("Card", "A question of the verifier.", "Yes", func(): print("MEAS card ANSWERED"))
	await _frames(10)
	print("MEAS card focus=%s exclusive=%s" % [dlg.has_focus(), dlg.exclusive])
	await _family("card", false)
	print("MEAS card after clicks beside it: focus=%s visible=%s" % [is_instance_valid(dlg) and dlg.has_focus(), is_instance_valid(dlg) and dlg.visible])
	await _family("card, no focus", true)
	print("MEAS card after keys: visible=%s" % (is_instance_valid(dlg) and dlg.visible))
	await _shut_all()
	## The file browser and a big window with a nested question.
	app.save_project_as()
	await _frames(10)
	await _family("browser", false)
	await _shut_all()
	app.open_data_manager()
	await _frames(10)
	var dm := _top()
	if dm != null:
		await _family("data manager", false)
		var c2 := DccWidgets.confirm(dm, "Nested", "Over the data manager.", "Yes", func(): print("MEAS nested ANSWERED"), func(): print("MEAS nested CANCELLED"))
		await _frames(10)
		await _family("nested", false)
		## A click into the dialog below the question must do nothing either.
		await _press(Vector2(dm.position) + Vector2(60, 60))
		print("MEAS nested still open=%s, below still open=%s" % [is_instance_valid(c2) and c2.visible, dm.visible])
		if is_instance_valid(c2): await _put_away(c2)
		await _family("data manager again", true)
	await _shut_all()
	## All shut: the shell takes input again.
	_reach.clear()
	_rec = true
	await _motion(mid)
	await _btn(mid, MOUSE_BUTTON_WHEEL_UP, true)
	await _btn(mid, MOUSE_BUTTON_WHEEL_UP, false)
	await _tap(KEY_F9)
	_rec = false
	_ok("after all dialogs shut the shell hears again", _reach.size() >= 3, str(_reach.size()))
	_finish()


## A drag that began before the dialog, by the middle button, the left button or a finger; the camera and the pan flag at each step.
func _v_drag() -> void:
	var p: Vector2 = get_window().get_final_transform() * app.viewport.get_global_rect().get_center()
	app.viewport._zoom_at(app.viewport.size * 0.5, 4.0)
	await _frames(5)
	for how in ["middle", "left", "touch"]:
		var b := MOUSE_BUTTON_MIDDLE if how == "middle" else MOUSE_BUTTON_LEFT
		var mask := 4 if how == "middle" else 1
		print("MEAS drag %s start %s" % [how, _state()])
		if how == "touch": await _touch(p, true)
		else: await _btn(p, b, true)
		for i in 6:
			if how == "touch": await _drag(p + Vector2(8 * i, 0))
			else: await _motion(p + Vector2(8 * i, 0), mask)
		print("MEAS drag %s moved %s" % [how, _state()])
		var dlg: AcceptDialog = app._confirm("Card", "Opened during a drag.", "Yes", func(): print("MEAS drag ANSWERED"))
		for i in 6:
			if how == "touch": await _drag(p + Vector2(48, 9 * i))
			else: await _motion(p + Vector2(48, 9 * i), mask)
		await _frames(3)
		print("MEAS drag %s under the dialog %s" % [how, _state()])
		if how == "touch": await _touch(p, false)
		else: await _btn(p + Vector2(300, 0), b, false)
		if is_instance_valid(dlg): await _put_away(dlg)
		await _frames(5)
		var s1 := _state()
		if how != "touch":
			for i in 6: await _motion(p + Vector2(-9 * i, -9 * i))
		print("MEAS drag %s after it closed, no button held: camera %s  %s" % [how, "still" if s1 == _state() else "MOVES", _state()])
		## Put right whatever stuck, so the next round starts clean.
		if how != "touch":
			await _btn(p, b, true)
			await _btn(p, b, false)
		await _frames(5)
	_finish()


## Lists and tooltips inside a dialog.
func _v_inside() -> void:
	var dlg: AcceptDialog = DccWidgets.confirm(app, "List", "With a list.", "Yes", func(): print("MEAS list ANSWERED"))
	var ob := OptionButton.new()
	for i in 6: ob.add_item("Row %d" % i)
	dlg.add_child(ob)
	await _frames(20)
	print("MEAS inside items=%d selected=%d" % [ob.item_count, ob.selected])
	var pop := ob.get_popup()
	for mode in ["keys", "mouse", "beside", "escape"]:
		var was := ob.selected
		await _press(_mid(ob))
		await _frames(10)
		_ok("inside %s: the list opens" % mode, pop.visible)
		_reach.clear()
		_rec = true
		if mode == "keys":
			for k in [KEY_DOWN, KEY_DOWN, KEY_DOWN, KEY_ENTER]: await _tap(k)
		elif mode == "mouse":
			await _press(get_window().get_final_transform() * (Vector2(pop.position) + Vector2(pop.size) * Vector2(0.5, 0.6)))
		elif mode == "beside":
			await _press(_beside()[0] if not _beside().is_empty() else Vector2(4, 4))
		else: await _tap(KEY_ESCAPE)
		await _frames(10)
		_rec = false
		if mode in ["keys", "mouse"]: _ok("inside %s: a row was chosen" % mode, ob.selected != was, "%d -> %d" % [was, ob.selected])
		print("MEAS inside %s: list open=%s dialog open=%s" % [mode, pop.visible, dlg.visible])
		if pop.visible: pop.hide()
		_flush("inside %s" % mode)
		await _frames(5)
	## Tooltips: one inside the dialog, none from the shell behind it.
	ob.tooltip_text = "Tip of the verifier"
	await _motion(_mid(ob) + Vector2(3, 0))
	await _motion(_mid(ob))
	await get_tree().create_timer(1.6).timeout
	print("MEAS tooltip inside the dialog: %s" % _tip())
	for q in _beside().slice(0, 14):
		await _motion(q + Vector2(2, 0))
		await _motion(q)
		await get_tree().create_timer(0.8).timeout
		if _tip() != "none": print("MEAS tooltip from the shell: %s at %s" % [_tip(), q])
	print("MEAS tooltips of the shell done")
	## The x with a list open.
	await _press(_mid(ob))
	await _frames(10)
	print("MEAS inside x: list open=%s" % pop.visible)
	_post()
	var asked := await _question()
	await _frames(10)
	var subs := get_window().get_embedded_subwindows()
	print("MEAS inside x with a list open: question=%s on top=%s focus=%s list open=%s" % [asked, asked and subs[-1] == app._quit_prompt, asked and app._quit_prompt.has_focus(), pop.visible])
	if asked:
		await _press(_mid(_button(app._quit_prompt, "Cancel")))
		await _frames(6)
		print("MEAS inside x: Cancel by mouse shuts the question=%s, the dialog is open=%s" % [not is_instance_valid(app._quit_prompt), is_instance_valid(dlg) and dlg.visible])
	await _shut_all()
	_finish()


func _tip() -> String:
	for w in get_window().get_embedded_subwindows():
		if w.visible and w is Popup and not w is PopupMenu:
			for l in w.find_children("*", "Label", true, false): return String(l.text).left(40)
	return "none"


## A long-lived dialog that opens over another, closes, and opens again on its own; and every order of closing.
func _v_reopen() -> void:
	var w := AcceptDialog.new()
	w.title = "Long-lived"
	app.add_child(w)
	for r in 3:
		var a := AcceptDialog.new()
		a.title = "A%d" % r
		app.add_child(a)
		a.popup_centered(Vector2i(360, 260))
		await _frames(5)
		DccWidgets.reparent_over(w, app)
		w.popup_centered(Vector2i(260, 120))
		await _frames(5)
		print("MEAS reopen %d w lies in %s" % [r, w.get_parent().get("title")])
		await _probe_x("round %d: over A" % r, w, a)
		if r == 0:
			await _put_away(w)
			await _probe_x("round 0: A again" , a, null)
			await _put_away(a)
		elif r == 1:
			a.hide()
			await _frames(5)
			print("MEAS reopen below gone first: w visible=%s" % w.visible)
			if w.visible: await _probe_x("round 1: the one below is gone", w, null)
			await _put_away(w)
		else:
			w.hide()
			a.hide()
			await _frames(1)
		DccWidgets.reparent_over(w, app)
		w.popup_centered(Vector2i(260, 120))
		await _probe_x("round %d: alone" % r, w, null)
		## Again while open: the engine makes it transient again.
		w.popup_centered(Vector2i(300, 140))
		await _probe_x("round %d: popped again while open" % r, w, null)
		w.hide()
		w.popup_centered(Vector2i(260, 120))
		await _probe_x("round %d: shut and open in one frame" % r, w, null)
		await _put_away(w)
		_reach.clear()
		_rec = true
		await _tap(KEY_F9)
		await _frames(3)
		_rec = false
		_ok("round %d: with all shut the shell hears" % r, not _reach.is_empty())
		_flush("reopen round %d all shut" % r)
		await _shut_all()
		a.queue_free()
	## Two dialogs side by side, neither over the other.
	var p := AcceptDialog.new()
	p.title = "P"
	app.add_child(p)
	p.popup(Rect2i(60, 120, 200, 100))
	await _frames(3)
	var q := AcceptDialog.new()
	q.title = "Q"
	app.add_child(q)
	q.popup(Rect2i(60, 420, 200, 100))
	await _probe_x("side by side", q, p)
	q.hide()
	await _probe_x("side by side, one shut", p, null)
	p.hide()
	_finish()


## A click beside, a key, the x and its Cancel, with `w` open (over `below`, or null).
func _probe_x(what: String, w: Window, below) -> void:
	await _frames(5)
	_reach.clear()
	_rec = true
	var pts := _beside()
	if pts.size() > 0: await _press(pts[0])
	await _tap(KEY_F9)
	_rec = false
	var got := _reach.size()
	_flush("reopen %s" % what)
	_ok("%s: click and key stay out" % what, got == 0)
	_post()
	if _ok("%s: the x is answered" % what, await _question(1.0)):
		await _frames(5)
		await _press(_mid(_button(app._quit_prompt, "Cancel")))
		await _frames(5)
		_ok("%s: Cancel leads back" % what, not is_instance_valid(app._quit_prompt) and w.visible and (below == null or below.visible))


func _back() -> void:
	## To the shell alone: the engine's own walk (`Window::_propagate_window_notification`) stops at nested windows, `propagate_notification` does not.
	app.notification(NOTIFICATION_WM_GO_BACK_REQUEST)


## Android's back with dialogs open: the notification the system sends, one press at a time.
func _v_back() -> void:
	app.open_data_manager()
	await _frames(20)
	DccWidgets.confirm(_top(), "Nested", "Over it.", "Yes", func(): print("MEAS back nested ANSWERED"))
	await _frames(10)
	_post()
	await _question(1.0)
	await _frames(5)
	for i in 5:
		var n := _names()
		_back()
		await _frames(12)
		print("MEAS back %d: %s -> %s" % [i, n, _names()])
	await _shut_all()
	_reach.clear()
	_rec = true
	await _tap(KEY_F9)
	_rec = false
	_ok("after Back the shell hears", not _reach.is_empty())
	await _frames(10)
	await _shut_all()
	## A picker, a form and the browser, each left by one Back.
	for f in ["open_new_world", "save_project_as", "open_welcome", "open_travel_library", "open_faction_roster"]:
		app.call(f)
		await _frames(20)
		var n := _names()
		_back()
		await _frames(12)
		print("MEAS back from %s: %s -> %s" % [f, n, _names()])
		await _shut_all()
	## Back during a run with the exit question open.
	_run(1300, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(4)
	_post()
	await _question(1.0)
	await _frames(4)
	var before := _names()
	_back()
	await _frames(6)
	print("MEAS back in a run: %s -> %s generating=%s" % [before, _names(), app.bridge.generating])
	await _until_idle()
	await _frames(20)
	print("MEAS back in a run: idle %s" % _names())
	_finish()


func _names() -> String:
	var out := PackedStringArray()
	for w in _shown(): out.append(w.title)
	return "[%s]" % ", ".join(out)


func _post_to(w: Window) -> void:
	var hwnd := DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE, w.get_window_id())
	OS.execute("python", ["-I", "-c", "import ctypes,ctypes.wintypes as w; u=ctypes.windll.user32; u.PostMessageW.argtypes=[w.HWND,w.UINT,ctypes.c_size_t,ctypes.c_size_t]; u.PostMessageW(%d,0x10,0,0)" % hwnd])


## A native pop-out with a question of its own.
func _v_popout() -> void:
	var r = app.faction_roster_window
	r.set_meta(PopoutHost.META_CHOICE, true)
	app.open_faction_roster()
	await _frames(30)
	print("MEAS popout visible=%s native=%s" % [r.visible, not r.is_embedded()])
	if not _ok("CONTROL: it is a native window", r.visible and not r.is_embedded()): return _finish()
	var seen := [0]
	r.close_requested.connect(func(): seen[0] += 1)
	_post_to(r)
	await _frames(20)
	print("MEAS popout x, no question: heard=%d visible=%s" % [seen[0], r.visible])
	app.open_faction_roster()
	await _frames(30)
	var c := DccWidgets.confirm(PopoutHost.dialog_host(app, r), "Own question", "Over the pop-out.", "Yes", func(): print("MEAS popout ANSWERED"), func(): print("MEAS popout CANCELLED"))
	await _frames(10)
	seen[0] = 0
	print("MEAS popout question embedded=%s its parent is the pop-out=%s" % [c.is_embedded(), c.get_parent() == r])
	_post_to(r)
	await _frames(30)
	print("MEAS popout x with its question open: heard=%d pop-out visible=%s question open=%s" % [seen[0], r.visible, is_instance_valid(c) and c.visible])
	_post()
	var asked := await _question(1.5)
	await _frames(10)
	if asked:
		var q: AcceptDialog = app._quit_prompt
		print("MEAS main x with the pop-out's question open: asked, drawn in the main window=%s in the pop-out=%s" % [get_window().get_embedded_subwindows().has(q), r.get_embedded_subwindows().has(q)])
		q.hide()
		await _frames(6)
	else: print("MEAS main x with the pop-out's question open: NOT asked")
	if is_instance_valid(c): c.hide()
	await _frames(6)
	## A dialog of the main window beside a pop-out.
	var d: AcceptDialog = app._confirm("Card", "Main.", "Yes", func(): pass)
	await _frames(10)
	seen[0] = 0
	_post_to(r)
	await _frames(20)
	print("MEAS popout x beside a main dialog: heard=%d visible=%s, dialog still open=%s" % [seen[0], r.visible, is_instance_valid(d) and d.visible])
	await _shut_all()
	## A run with the pop-out open: the main x, and the pop-out stays muted.
	app.open_faction_roster()
	await _frames(20)
	_run(1306, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(4)
	_post()
	asked = await _question(1.5)
	await _frames(4)
	print("MEAS main x in a run beside a pop-out: asked=%s pop-out muted=%s question muted=%s in the main window=%s" % [asked, r.gui_disable_input, asked and app._quit_prompt.gui_disable_input, asked and get_window().get_embedded_subwindows().has(app._quit_prompt)])
	await _until_idle()
	_finish()


## The x twice: two in a row, over a dialog, during a run.
func _v_twice() -> void:
	_post()
	_post()
	await _question()
	await _frames(20)
	_ok("two x in a row: one question, app alive", _shown().size() == 1, _names())
	_post()
	await _frames(20)
	_ok("a third: still one", _shown().size() == 1, _names())
	app._quit_prompt.hide()
	await _frames(10)
	app.open_data_manager()
	await _frames(20)
	_post()
	await _question()
	_post()
	await _frames(20)
	_ok("twice over a dialog: one question", _shown().size() == 2, _names())
	if is_instance_valid(app._quit_prompt): app._quit_prompt.hide()
	await _frames(10)
	await _shut_all()
	_run(1301, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	_post()
	_post()
	await _question()
	await _frames(20)
	_ok("twice in a run: one question", _shown().size() == 1, _names())
	print("MEAS twice in a run: generating=%s" % app.bridge.generating)
	await _until_idle()
	await _frames(20)
	print("MEAS twice after the run %s" % _names())
	_finish()


## A larger world, "Discard and exit" during its run (`--cells N --after SECONDS`). `ended` in the wrapper is the end of the process.
func _v_big() -> void:
	var a := OS.get_cmdline_user_args()
	var cells := int(a[a.find("--cells") + 1])
	_run(1303, cells)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await get_tree().create_timer(float(a[a.find("--after") + 1])).timeout
	if not _ok("CONTROL: still generating", app.bridge.generating): return _finish()
	_post()
	if not _ok("the question comes", await _question()): return _finish()
	await _frames(6)
	var out := _button(app._quit_prompt, "Discard and exit")
	_ending = true
	print("MEAS big cells=%d stage=%s pressed at unix %.1f" % [cells, app.busy_overlay.stage_name(), Time.get_unix_time_from_system()])
	await _click(_mid(out))
	await get_tree().create_timer(400.0).timeout


## Pictures added to the asset library (kept per device, not per world), then the exit: during a run, or idle. `--time`: only how long the store takes.
func _v_lib() -> void: await _library(true)
func _v_libidle() -> void: await _library(false)
func _library(in_run: bool) -> void:
	var n := 0
	for i in 60:
		var img := Image.create(256, 256, false, Image.FORMAT_RGBA8)
		var rng := RandomNumberGenerator.new()
		rng.seed = i
		for k in 3000: img.set_pixel(rng.randi() % 256, rng.randi() % 256, Color(rng.randf(), rng.randf(), rng.randf()))
		if bool(app.bridge.as_pin_add("verify %d" % i, "#aa3322", img.save_png_to_buffer()).get("ok", false)): n += 1
	print("MEAS lib added=%d" % n)
	if OS.get_cmdline_user_args().has("--time"):
		## How long the store needs by itself, i.e. how long the loss is possible.
		var t0 := Time.get_ticks_msec()
		while DirAccess.get_files_at("user://asset_library/img").size() < n and Time.get_ticks_msec() - t0 < 60000: await _frames(1)
		print("MEAS lib: the store caught up after %d ms, %d pictures" % [Time.get_ticks_msec() - t0, DirAccess.get_files_at("user://asset_library/img").size()])
		return _finish()
	if in_run:
		_run(1304, 768)
		while not app.busy_overlay.is_blocking(): await get_tree().process_frame
		await _frames(3)
	_post()
	await _question()
	await _frames(6)
	print("MEAS lib at the question: generating=%s" % app.bridge.generating)
	if app._quit_prompt.gui_disable_input:
		## The tree before the fix: the question cannot be answered until the run is over.
		await _until_idle()
		print("MEAS lib answered after the run")
	_ending = true
	await _click(_mid(_button(app._quit_prompt, "Discard and exit")))
	await get_tree().create_timer(60.0).timeout


## "Save and exit" with a project path (`--when idle|dialog|run`). The wrapper's scratch folder holds `verify.ctl` afterwards.
func _v_saveexit() -> void:
	var a := OS.get_cmdline_user_args()
	var when := a[a.find("--when") + 1]
	var path := OS.get_environment("APPDATA").replace("\\", "/").path_join("verify.ctl")
	app._write_project(path)
	await _frames(20)
	var before := FileAccess.get_modified_time(path)
	print("MEAS saveexit first save exists=%s bound=%s at %d" % [FileAccess.file_exists(path), app.current_project_path == path, before])
	await get_tree().create_timer(2.5).timeout
	app.bridge.mark_world_dirty()
	if when == "dialog":
		app.open_data_manager()
		await _frames(20)
	if when == "run":
		_run(1305, 768)
		while not app.busy_overlay.is_blocking(): await get_tree().process_frame
		await _frames(6)
	_post()
	await _question()
	await _frames(6)
	var b := _button(app._quit_prompt, "Save and exit")
	print("MEAS saveexit %s: generating=%s offers save=%s muted=%s" % [when, app.bridge.generating, b != null, app._quit_prompt.gui_disable_input])
	if when == "run" and b != null:
		## Before the fix: the question is muted, so a person cannot press it. Its Save is pressed by signal to see what it does.
		b.pressed.emit()
		await _frames(30)
		print("MEAS saveexit run, Save pressed: %s generating=%s hint=%s saved=%s" % [_names(), app.bridge.generating, _hint(), FileAccess.get_modified_time(path) != before])
		await _until_idle()
		await _frames(30)
		print("MEAS saveexit run, idle: %s saved=%s dirty=%s" % [_names(), FileAccess.get_modified_time(path) != before, app.bridge.world_dirty])
		return _finish()
	if when == "run":
		await _until_idle()
		await _question()
		await _frames(6)
		b = _button(app._quit_prompt, "Save and exit")
		print("MEAS saveexit run over: offers save=%s" % (b != null))
	_ending = true
	await _click(_mid(b))
	await get_tree().create_timer(60.0).timeout


func _hint() -> String:
	for l in app.find_children("*", "Label", true, false):
		if String(l.text).begins_with("Could not save"): return String(l.text).left(60)
	return "-"


## A question over a dialog: does the dialog BELOW take anything? Counted on every control of that dialog, wheel and clicks and a
## finger, with the same events once the question is shut as the control.
func _v_nested() -> void:
	var low := AcceptDialog.new()
	low.title = "Low"
	var box := VBoxContainer.new()
	for i in 6:
		var b := Button.new()
		b.text = "Row %d" % i
		b.custom_minimum_size = Vector2(300, 50)
		box.add_child(b)
	low.add_child(box)
	app.add_child(low)
	low.popup(Rect2i(20, 60, 340, 380))
	await _frames(6)
	_wire_window(low)
	var c := DccWidgets.confirm(low, "Nested", "Over it.", "Yes", func(): print("MEAS nested ANSWERED"))
	await _frames(10)
	if not DccTheme.is_phone(): c.position = Vector2i(500, 500)
	await _frames(3)
	for open in [true, false]:
		if not open: await _put_away(c)
		_reach.clear()
		_rec = true
		for y in [30, 130, 240]:
			var at: Vector2 = get_window().get_final_transform() * (Vector2(low.position) + Vector2(100, y))
			await _press(at)
			await _btn(at, MOUSE_BUTTON_WHEEL_DOWN, true)
			await _btn(at, MOUSE_BUTTON_WHEEL_DOWN, false)
			await _touch(at, true)
			await _touch(at, false)
		_rec = false
		var n := _reach.size()
		_flush("nested, question %s: the dialog below hears" % ("open" if open else "shut"))
		if not DccTheme.is_phone(): _ok("nested: the dialog below is %s" % ("deaf while the question is open" if open else "CONTROL: awake once it is shut"), (n == 0) == open, str(n))
	low.hide()
	_finish()


## Buttons of a window count under their own names.
func _wire_window(w: Window) -> void:
	for b in w.find_children("*", "BaseButton", true, false):
		b.pressed.connect(func(): _hit("pressed:" + String(b.text)))
		b.gui_input.connect(func(e: InputEvent): _hit("gui:" + e.get_class()))


## A finger lifted while a dialog was open: is the next touch on the map still ONE finger (a pan) and not half a pinch?
func _v_touchnext() -> void:
	var p: Vector2 = get_window().get_final_transform() * app.viewport.get_global_rect().get_center()
	app.viewport._zoom_at(app.viewport.size * 0.5, 4.0)
	await _frames(5)
	for r in 2:
		await _touch(p, true)
		for i in 4: await _drag(p + Vector2(8 * i, 0))
		if r == 1:
			var dlg: AcceptDialog = app._confirm("Card", "Opened under a finger.", "Yes", func(): pass)
			await _frames(4)
			await _touch(p + Vector2(24, 0), false)
			await _put_away(dlg)
			await _frames(4)
		else: await _touch(p + Vector2(24, 0), false)
		var s0 := _state()
		await _touch(p, true)
		for i in 5: await _drag(p + Vector2(0, 14 * i))
		await _touch(p + Vector2(0, 56), false)
		print("MEAS touchnext %s: %s -> %s" % ["after a dialog" if r == 1 else "control", s0, _state()])
	_finish()


## Text typed but not committed in the windows that hold a field, then the x and "Save and exit" / Cancel. What the x may lose.
func _v_text() -> void:
	for f in ["open_settlement_types", "open_travel_library", "open_faction_roster", "open_name_styles", "open_quick_bar_window", "open_assistant_settings"]:
		app.call(f)
		await _frames(25)
		var w := _top()
		if w == null:
			print("MEAS text %s: no window" % f)
			continue
		var le: LineEdit = null
		for l in w.find_children("*", "LineEdit", true, false):
			if l.is_visible_in_tree() and l.editable and not String(l.placeholder_text).to_lower().contains("search") and not String(l.placeholder_text).to_lower().contains("filter"):
				le = l
				break
		if le == null:
			print("MEAS text %s: no field" % f)
			await _shut_all()
			continue
		le.grab_focus()
		await _frames(2)
		var ended := [false]
		le.focus_exited.connect(func(): ended[0] = true)
		var k := InputEventKey.new()
		k.keycode = KEY_X
		k.unicode = 120
		k.pressed = true
		_send(k)
		await _frames(3)
		_post()
		var asked := await _question(1.0)
		await _frames(6)
		print("MEAS text %s: x asked=%s field=%s text=%s committed by the question=%s" % [f, asked, le.placeholder_text if is_instance_valid(le) else "-", le.text if is_instance_valid(le) else "-", ended[0]])
		if is_instance_valid(app._quit_prompt): app._quit_prompt.hide()
		await _frames(6)
		await _shut_all()
	_finish()


## The map's context card (`context_card.gd` closes itself on `window_input` of the main window) with a dialog over it: what
## arrives there, and does a press inside the dialog shut the card or the dialog.
func _v_card() -> void:
	var n := [0]
	get_window().window_input.connect(func(e: InputEvent): if not e is InputEventMouseMotion: n[0] += 1)
	await _motion(get_window().get_final_transform() * app.viewport.get_global_rect().get_center())
	app.open_context_card()
	await _frames(15)
	print("MEAS card open: %s" % _state())
	var dlg: AcceptDialog = app._confirm("Card", "Over a context card.", "Yes", func(): pass)
	await _frames(10)
	print("MEAS card, dialog over it: %s" % _state())
	n[0] = 0
	await _press(get_window().get_final_transform() * (Vector2(dlg.position) + Vector2(20, 20)))
	print("MEAS card, press inside the dialog: main window_input=%d  %s" % [n[0], _state()])
	n[0] = 0
	await _press(_beside()[0] if not _beside().is_empty() else Vector2(3, 3))
	await _tap(KEY_Z, true)
	print("MEAS card, press beside and Ctrl+Z: main window_input=%d  %s" % [n[0], _state()])
	await _shut_all()
	_finish()


## The shell is built again while a window is open (`DccApp._remount_composition`, what a resize across a class does): its nodes
## now stand after the gate. Do the wheel and a press beside the window still stay out, and is the x answered?
func _v_swap() -> void:
	for f in ["open_shortcuts", "open_gen_info"]:
		app.call(f)
		await _frames(20)
		var w := _top()
		if w == null:
			print("MEAS swap %s: no window" % f)
			continue
		for round_ in ["before", "after"]:
			if round_ == "after":
				await app._remount_composition()
				await _frames(20)
				_wire(app)
			w = _top()
			var s0 := _state()
			_reach.clear()
			_rec = true
			for at in _beside():
				await _btn(at, MOUSE_BUTTON_WHEEL_UP, true)
				await _btn(at, MOUSE_BUTTON_WHEEL_UP, false)
			_rec = false
			print("MEAS swap %s %s: exclusive=%s points=%d gate at %d of %d, state %s" % [f, round_, w != null and w.exclusive, _beside().size(),
				app.get_node("ModalGate").get_index() if app.has_node("ModalGate") else -1, app.get_child_count(), "unchanged" if s0 == _state() else "CHANGED %s -> %s" % [s0, _state()]])
			_flush("swap %s %s" % [f, round_])
			_post()
			var asked := await _question(1.0)
			print("MEAS swap %s %s: x asked=%s" % [f, round_, asked])
			if asked: app._quit_prompt.hide()
			await _frames(6)
		await _shut_all()
	_finish()


## The x while a picture is exported (`export_dialog.gd` works across frames and is not "busy" for the overlay): the question, what
## it says, and what is left of a file the export was replacing. `--file replace|fresh`; `--early` presses at once, in a 16384 px picture.
func _v_export() -> void:
	var a := OS.get_cmdline_user_args()
	var how := a[a.find("--file") + 1]
	var path := OS.get_environment("APPDATA").replace("\\", "/").path_join("verify_map.png")
	if how == "replace":
		var f := FileAccess.open(path, FileAccess.WRITE)
		f.store_string("AN OLDER PICTURE OF THE USER")
		f.close()
	var d = app.open_export_dialog()
	await _frames(20)
	var big := 0
	for i in d._widths.size():
		if not d._sizes.is_item_disabled(i) and d._widths[i] > d._widths[big] and d._widths[i] <= (16384 if a.has("--early") else 8192): big = i
	d._sizes.select(big)
	for i in d.get("_format").item_count:
		if String(d.get("_format").get_item_text(i)).to_lower().contains("png"): d.get("_format").select(i)
	d.set_destination(path)
	print("MEAS export %s: width=%d format=%s refusal=%s" % [how, d._selected_width(), d.format_name(), d.export_refusal()])
	d._begin_export()
	await _frames(12)
	while not a.has("--early") and d._running and d._bar.value < d._bar.max_value * 0.15: await get_tree().process_frame
	print("MEAS export running=%s bar=%.2f busy overlay=%s file exists=%s" % [d._running, d._bar.value, app.busy_overlay.is_blocking(), FileAccess.file_exists(path)])
	_post()
	var asked := await _question(3.0)
	await _frames(4)
	if not asked:
		print("MEAS export: x NOT asked, running=%s" % d._running)
		return _finish()
	var words := PackedStringArray()
	for l in app._quit_prompt.find_children("*", "Label", true, false): words.append(String(l.text))
	print("MEAS export: x asked, still running=%s, words: %s" % [d._running, " | ".join(words).left(330)])
	_ending = true
	await _click(_mid(_button(app._quit_prompt, "Discard and exit")))
	await get_tree().create_timer(60.0).timeout


## A faction's name typed but not entered, the x over the window, "Save and exit": is the name in the file? (`verify.ctl`, read by the wrapper.)
func _v_textsave() -> void:
	var path := OS.get_environment("APPDATA").replace("\\", "/").path_join("verify.ctl")
	app._write_project(path)
	await _frames(20)
	app.open_faction_roster()
	await _frames(25)
	var w := _top()
	var le: LineEdit = null
	for l in w.find_children("*", "LineEdit", true, false):
		if l.is_visible_in_tree() and l.editable and l.text.length() > 3:
			le = l
			break
	le.grab_focus()
	le.edit()
	await _frames(2)
	for ch in "Zyx":
		var k := InputEventKey.new()
		k.keycode = OS.find_keycode_from_string(ch.to_upper())
		k.unicode = ch.unicode_at(0)
		k.pressed = true
		_send(k)
		await _frames(1)
	print("MEAS textsave window=%s exclusive=%s typed=%s" % [w.title, w.exclusive, le.text])
	_post()
	var asked := await _question()
	await _frames(6)
	print("MEAS textsave asked=%s" % asked)
	if not asked: return _finish()
	_ending = true
	await _click(_mid(_button(app._quit_prompt, "Save and exit")))
	await get_tree().create_timer(60.0).timeout
