extends Node
## Refactor R1.5 FX-12p (Ruling LC item 17): the three GUI defects FX-12 found, driven with real input events.
##
##   python -I cartalith-native/tools/run_probe.py is not needed: evidence/refactor-r1.5-fx12p-2026-12-22/tools/run_fx12p.py runs this
##   scene per form. By hand: Godot --path . _fx12p_probe.tscn -- --vp 1600x900 --out <dir> [--force-touch] [--only e1|e2|g1]
##
## e1  Stylus tester (desktop, tablet): the window stays 560 x 600; wheel, finger drag, Page keys and Tab reach every
##     readout and Reset; a pen stroke is read whole and never scrolls the list; a finger is read while it scrolls; a pan
##     gesture still counts. Phone: the tester has no scroller there and its rows are where they were (geometry dump).
## e2  Generation rules (desktop, tablet): the footer is inside the window at the size it opens with, at its minimum size
##     and after growing back; both panes scroll to their last control; the header does not move.
## g1  Status bar: the same height and top edge with the stale slot hidden and shown, the slot coming from a real
##     settlement edit and the app's own one-second poll; and at each text size. Run again with `--ui-scale S` per UI scale.
##
## `--out` also gets `geom_<leg>.tsv` (every visible control's rect, by child-index path) for the before/after comparison, and
## frames. Exit 0 held, 1 a check failed, 2 could not run, 3 watchdog. Uses the scratch APPDATA only: it stores a text size and
## puts 1.0 back. Never run it on an owner profile.

var app: Node
var _vp: SubViewport
var _bridge
var _touch := false
var _out := ""
var _only := ""
var _checks := 0
var _fails := 0


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("FX12P %s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _ready() -> void:
	var size := Vector2i(1600, 900)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match String(args[i]):
			"--vp":
				var wh := String(args[i + 1]).split("x")
				size = Vector2i(int(wh[0]), int(wh[1]))
				i += 1
			"--out":
				_out = String(args[i + 1])
				i += 1
			"--only":
				_only = String(args[i + 1])
				i += 1
			"--density", "--ui-scale":   ## read by the shell itself
				i += 1
			"--force-touch":
				_touch = true
			_:
				print("FX12P ABORT unknown argument ", args[i])
				get_tree().quit(2)
				return
		i += 1
	if DisplayServer.get_name() == "headless":
		print("FX12P ABORT run windowed")
		get_tree().quit(2)
		return
	get_tree().create_timer(240.0).timeout.connect(func() -> void:
		print("FX12P FAIL watchdog: the probe did not finish")
		get_tree().quit(3))
	## `ScrollContainer` listens to touch only where a touch screen exists; this is what makes this PC say it has one. Set on every
	## form: a PC with a touch screen is a real desktop, and the one where a pen stroke could drag the list.
	Input.set_emulate_touch_from_mouse(true)
	_vp = SubViewport.new()
	_vp.size = size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	app.open_project_dialog.hide()
	_bridge = app.bridge
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	_bridge.generate({"seed": 1200, "width_km": 1200.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while _bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.5).timeout
	print("FX12P form tablet=%s phone=%s touchscreen=%s canvas=%s" % [DccTheme.is_tablet(), DccTheme.is_phone(),
		DisplayServer.is_touchscreen_available(), _vp.get_visible_rect().size])
	## The default text size and the largest. `_fgui2_walk_probe.gd` presses every menu row, Text size 150 % among them, before it
	## opens these windows: that is the size at which FX-12 found both of them overflowing.
	for ts in [1.0, 1.5]:
		if ts != 1.0:
			await _text_size(ts)
		if _only in ["", "e1"]:
			await _leg_e1(ts)
		if _only in ["", "e2"]:
			await _leg_e2(ts)
	await _text_size(1.0)
	if _only in ["", "g1"]:   ## last: it cycles the text size, and a tablet rebuilds its bars for that
		await _leg_g1()
	print("FX12P RESULT %s checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	get_tree().quit(1 if _fails > 0 else 0)


# -- geometry and frames ---------------------------------------------------------------------------------------------

## Every visible control under `root` as `index path, class, rect`; index paths because generated names carry a counter.
func _dump(root: Node, name: String) -> void:
	if _out == "":
		return
	var lines := PackedStringArray()
	_dump_into(root, "", lines)
	var f := FileAccess.open(_out.path_join("geom_%s.tsv" % name), FileAccess.WRITE)
	f.store_string("\n".join(lines) + "\n")
	f.close()


func _dump_into(n: Node, path: String, lines: PackedStringArray) -> void:
	for ch in n.get_children():
		var p := "%s/%d" % [path, ch.get_index()]
		if ch is Window:
			continue
		if ch is Control:
			if not (ch as Control).is_visible_in_tree():
				continue
			lines.append("%s\t%s\t%s" % [p, ch.get_class(), (ch as Control).get_global_rect()])
		_dump_into(ch, p, lines)


func _shot(name: String) -> void:
	if _out == "":
		return
	await _frames(3)
	await RenderingServer.frame_post_draw
	_vp.get_texture().get_image().save_png(_out.path_join(name + ".png"))


# -- input: pushed into the host viewport in its own coordinates; an embedded window sits at its `position` there -------

func _push_button(at: Vector2, button: int, down: bool, device: int) -> void:
	var e := InputEventMouseButton.new()
	e.device = device
	e.button_index = button
	e.pressed = down
	e.position = at
	e.global_position = at
	e.factor = 1.0
	e.button_mask = MOUSE_BUTTON_MASK_LEFT if down and button == MOUSE_BUTTON_LEFT else 0
	_vp.push_input(e)


func _push_motion(at: Vector2, from: Vector2, device: int, down: bool, pressure: float, tilt: Vector2) -> void:
	var m := InputEventMouseMotion.new()
	m.device = device
	m.position = at
	m.global_position = at
	m.relative = at - from
	m.pressure = pressure
	m.tilt = tilt
	m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	_vp.push_input(m)


func _wheel(at: Vector2, up: bool, n: int) -> void:
	_push_motion(at, at, 0, false, 0.0, Vector2.ZERO)
	for _i in n:
		_push_button(at, MOUSE_BUTTON_WHEEL_UP if up else MOUSE_BUTTON_WHEEL_DOWN, true, 0)
		_push_button(at, MOUSE_BUTTON_WHEEL_UP if up else MOUSE_BUTTON_WHEEL_DOWN, false, 0)
		await _frames(1)
	await _frames(3)


## A finger as the engine delivers it: the stamped mouse twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe").
func _finger(a: Vector2, b: Vector2, steps: int, mid: Callable = Callable()) -> void:
	_push_button(a, MOUSE_BUTTON_LEFT, true, InputEvent.DEVICE_ID_EMULATION)
	_push_touch(a, true)
	await _frames(2)
	var prev := a
	for k in steps:
		var p := a.lerp(b, float(k + 1) / float(steps))
		_push_motion(p, prev, InputEvent.DEVICE_ID_EMULATION, true, 1.0, Vector2.ZERO)
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - prev
		_vp.push_input(d)
		prev = p
		await _frames(1)
	if mid.is_valid():
		mid.call()
	_push_button(b, MOUSE_BUTTON_LEFT, false, InputEvent.DEVICE_ID_EMULATION)
	_push_touch(b, false)
	await get_tree().create_timer(0.6).timeout


func _push_touch(at: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = at
	_vp.push_input(t)


func _key(code: int, shift: bool = false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.keycode = code
		k.physical_keycode = code
		k.shift_pressed = shift
		k.pressed = down
		_vp.push_input(k)
		await _frames(2)


func _click(at: Vector2) -> void:
	_push_motion(at, at, 0, false, 0.0, Vector2.ZERO)
	await _frames(1)
	_push_button(at, MOUSE_BUTTON_LEFT, true, 0)
	await _frames(2)
	_push_button(at, MOUSE_BUTTON_LEFT, false, 0)
	await _frames(4)


## Stores and applies a text size as Preferences does, and waits out the settle walk and a tablet's rebuild of its bars.
func _text_size(ts: float) -> void:
	DccSettings.set_text_size(ts)
	app.apply_text_size()
	await get_tree().create_timer(1.5).timeout


# -- g1 --------------------------------------------------------------------------------------------------------------

func _bar() -> Control:
	return app.status_row.get_parent().get_parent()


func _leg_g1() -> void:
	if DccTheme.is_phone():
		_dump(app, "g1")
		await _shot("g1_phone")
		return   ## the phone draws no status bar
	var btn: Button = app._stale_recompute
	_ok("g1 control: a fresh world has no stale slot", _bridge.stale_stages().is_empty() and not btn.visible)
	var clean: Rect2 = _bar().get_global_rect()
	_dump(app, "g1")
	await _shot("g1_clean")
	## A real edit makes civilisation stale; the app's own poll then writes the slot.
	var s: Dictionary = _bridge.settlements()[0]
	var idx: int = _bridge.civ_drop_settlement(float(s.x) + 3.0, float(s.y) + 3.0, "hamlet", int(s.get("faction", 0)), "", false)
	_ok("g1 fixture: the settlement edit was accepted", idx >= 0)
	for _k in 40:
		if btn.visible:
			break
		await get_tree().create_timer(0.1).timeout
	await _frames(3)
	_ok("g1 control: the poll shows the stale slot and its button", btn.is_visible_in_tree() and app.status_slot_text("stale") != "")
	var stale: Rect2 = _bar().get_global_rect()
	_ok("g1 the bar does not move when the stale slot appears", clean == stale, "clean %s stale %s button %s" % [clean, stale, btn.size])
	_ok("g1 the button is inside the bar", stale.encloses(btn.get_global_rect()), "%s in %s" % [btn.get_global_rect(), stale])
	_in_window("g1 as it opened")
	_ok("g1 the bar is no taller than its tallest content and border", is_equal_approx(stale.size.y,
		maxf(btn.size.y + 1.0, 36.0 if _touch else 26.0)), "%s" % stale.size.y)
	await _shot("g1_stale")
	for ts in [0.9, 1.15, 1.3, 1.5, 1.0]:
		await _text_size(ts)
		btn = app._stale_recompute   ## the tablet may rebuild its bars for a text size, and the button with them
		app.refresh_staleness()
		await _frames(3)
		var shown: Rect2 = _bar().get_global_rect()
		var shown_ok := btn.visible
		_in_window("g1 text size %.2f" % ts)
		## The slot's empty state through the shell's own writer; the poll would put it back, so it is read inside a second.
		app.set_status("stale", "", "text_faint")
		btn.visible = false
		await _frames(3)
		var hid: Rect2 = _bar().get_global_rect()
		_ok("g1 text size %.2f: same bar with and without the slot" % ts, shown_ok
			and shown.position.y == hid.position.y and shown.size.y == hid.size.y, "shown %s hidden %s" % [shown, hid])
	app.refresh_staleness()


## The stale sentence does not widen the shell (a tablet at UI scale 125 and 150 % grew to 1 124 of 1 024 units and past
## it), and a sentence the bar had to cut says the whole of itself in its tooltip. Run with `--ui-scale 1.25` or 1.5 on a
## tablet to reach the cut.
func _in_window(at: String) -> void:
	var vp: float = _vp.get_visible_rect().size.x
	var cut: PackedStringArray = []
	var told := true
	for slot in ["stale", "autosave"]:
		var l: Label = app._status_labels.get(slot)
		if l != null and l.is_visible_in_tree() and l.clip_text:
			cut.append(slot)
			told = told and l.tooltip_text == l.text
	_ok("%s: the shell and its status bar are inside the window" % at, app.size.x <= vp + 0.5 and _bar().get_global_rect().end.x <= vp + 0.5,
		"shell %s bar %s window %.0f wide" % [app.size, _bar().get_global_rect(), vp])
	_ok("%s: a cut readout has its whole text in the tooltip" % at, told, "cut %s" % [cut])


# -- e1 --------------------------------------------------------------------------------------------------------------

func _tester_window() -> Window:
	for w in _vp.find_children("*", "Window", true, false):
		if (w as Window).title == "Stylus tester":
			return w
	return null


func _inside(c: Control, w: Window) -> bool:
	return Rect2(Vector2.ZERO, Vector2(w.size)).encloses(c.get_global_rect())


## No readout and no button lies under the tilt dial (at 130 % and 150 % text the pen rows and Reset did). Only what
## the scroller shows counts. A shell without `dial_rect()` draws the dial 168 units in from the tester's corner.
func _dial_clear(w: Window, t: StylusTester, at: String) -> void:
	var dial: Rect2 = t.dial_rect() if t.has_method("dial_rect") else Rect2(t.size - Vector2(168, 168), Vector2(96, 96))
	var scroll := w.find_children("*", "ScrollContainer", true, false)
	var under: PackedStringArray = []
	for c in w.find_children("*", "Control", true, false):
		if (c is Label or c is Button) and (c as Control).is_visible_in_tree():
			var r: Rect2 = (c as Control).get_global_rect()
			if not scroll.is_empty():
				r = r.intersection((scroll[0] as Control).get_global_rect())
			if r.intersects(dial):
				under.append("'%s' %s" % [String(c.text).left(24), r])
	_ok("e1 no readout or button lies under the tilt dial%s" % at, under.is_empty() and dial.size.x >= 60.0
		and Rect2(Vector2.ZERO, Vector2(w.get_visible_rect().size)).encloses(dial), "dial %s under %s" % [dial, under])


## No readout's ink lies under the pressure bar (the phone's bar was drawn 56 to 32 units in from the right, over the
## column). Ink, not the label's box: a label fills its column whatever it says, so each row is measured by its letters.
## A shell without `bar_rect()` draws the phone's bar there.
func _bar_clear(w: Window, t: StylusTester, at: String) -> void:
	var bar: Rect2 = t.bar_rect() if t.has_method("bar_rect") else Rect2(t.size.x - 56.0, 80.0, 24.0, t.size.y - 160.0)
	bar = t.get_global_transform() * bar
	var scroll := w.find_children("*", "ScrollContainer", true, false)
	var under: PackedStringArray = []
	var right := 0.0
	for c in w.find_children("*", "Label", true, false):
		var l := c as Label
		if not l.is_visible_in_tree():
			continue
		var ink := Rect2()
		for i in l.text.length():
			var b := l.get_character_bounds(i)
			if b.size.x > 0.0:
				ink = b if ink.size.x == 0.0 else ink.merge(b)
		ink = l.get_global_transform() * ink
		if not scroll.is_empty():
			ink = ink.intersection((scroll[0] as Control).get_global_rect())
		right = maxf(right, ink.end.x)
		if ink.intersects(bar):
			under.append("'%s' to %d" % [l.text.left(24), roundi(ink.end.x)])
	_ok("e1 no readout lies under the pressure bar%s" % at, under.is_empty() and right > 0.0 and bar.size.y > 40.0
		and Rect2(Vector2.ZERO, Vector2(w.get_visible_rect().size)).encloses(bar),
		"bar %s, ink to %d, under %s" % [bar, roundi(right), under])


func _leg_e1(ts: float) -> void:
	print("FX12P -- e1 at text size %.2f" % ts)
	app.menus._on_stylus_choice(app.menus.ID_PREF_TESTER)
	await _frames(10)
	var w := _tester_window()
	var t: StylusTester = w.find_children("*", "StylusTester", true, false)[0]
	_dump(w, "e1_%d" % roundi(ts * 100.0))
	_ok("e1 the tester fills its window (it draws, and hears a stroke anywhere)", t.size.x >= w.get_visible_rect().size.x - 1.0
		and t.size.y >= w.get_visible_rect().size.y - 1.0, "%s in %s" % [t.size, w.get_visible_rect().size])
	await _shot("e1_open_%d" % roundi(ts * 100.0))
	_dial_clear(w, t, "")
	_bar_clear(w, t, "")
	if DccTheme.is_phone():
		_ok("e1 phone: no scroller, as before", w.find_children("*", "ScrollContainer", true, false).is_empty())
		w.close_requested.emit()
		await _frames(4)
		return
	_ok("e1 the window keeps its size", w.size == Vector2i(560, 600), str(w.size))
	var found := w.find_children("*", "ScrollContainer", true, false)
	var reset: Button = null
	for b in w.find_children("*", "Button", true, false):
		if (b as Button).text == "Reset observed span":
			reset = b
	if found.is_empty():
		_ok("e1 the content scrolls", false, "no ScrollContainer; Reset at %s in %s" % [reset.get_global_rect(), w.size])
		w.close_requested.emit()
		return
	var sc: ScrollContainer = found[0]
	var o := Vector2(w.position)
	var left := o + Vector2(60, 300)      ## over the readout rows
	var canvas := o + Vector2(400, 560)   ## the drawing area low on the right
	## Every readout fully visible at one wheel position or another.
	var seen := {}
	var big := ts > 1.0   ## at the default size the whole column fits, and nothing may scroll or need to
	var note := func() -> void:
		for f in t._rows:
			if _inside(t._rows[f], w):
				seen[f] = true
	note.call()
	_ok("e1 control: Reset is in the window at the default text size, below its edge at 150 %", _inside(reset, w) != big, str(reset.get_global_rect()))
	for _k in 12:
		await _wheel(left, false, 1)
		note.call()
	_ok("e1 wheel: every readout was fully in the window", seen.size() == StylusTester.FIELDS.size(), "%d of %d" % [seen.size(), StylusTester.FIELDS.size()])
	_ok("e1 wheel: Reset is in the window", _inside(reset, w), str(reset.get_global_rect()))
	var bottom := sc.scroll_vertical
	await _shot("e1_scrolled_%d" % roundi(ts * 100.0))
	_dial_clear(w, t, ", scrolled to the end")
	_bar_clear(w, t, ", scrolled to the end")
	await _wheel(left, true, 20)
	_ok("e1 wheel up returns to the top", sc.scroll_vertical == 0 and (bottom > 0) == big, "bottom was %d" % bottom)

	## A pen (device 0, pressure and tilt) across the rows, up the window: the direction that would drag a list.
	for run in [["over the rows", left + Vector2(0, 200)], ["over the canvas", canvas]]:
		t.reset_observed()
		var a: Vector2 = run[1]
		_push_motion(a, a, 0, false, 0.0, Vector2(0.5, 0.0))
		_push_button(a, MOUSE_BUTTON_LEFT, true, 0)
		await _frames(1)
		var prev := a
		for k in 13:
			var p := a + Vector2(3.0 * k, -25.0 * k)
			_push_motion(p, prev, 0, true, 0.2 + 0.05 * k, Vector2(0.5, 0.0))
			prev = p
			await _frames(1)
		var snap := t.snapshot()
		_ok("e1 pen %s: first and last samples both read" % run[0], snap["pressure span"] == "0.2000 .. 0.8000", snap["pressure span"])
		_ok("e1 pen %s: read as a pen, tilt 30 degrees" % run[0], String(snap["source"]).begins_with("pen") and String(snap["tilt angle"]).begins_with("30.0"))
		_push_button(prev, MOUSE_BUTTON_LEFT, false, 0)
		await _frames(6)
		_ok("e1 pen %s: the release is read" % run[0], t.snapshot()["contact"] == "up")
		_ok("e1 pen %s: the list did not move" % run[0], sc.scroll_vertical == 0, str(sc.scroll_vertical))
	## Starts above Reset, which at the default size stands at the foot of the column and would take the press itself.
	var during := {}
	await _finger(left + Vector2(0, 200), left + Vector2(0, -250), 12, func() -> void: during.merge(t.snapshot()))
	_ok("e1 finger drag scrolls to Reset", _inside(reset, w) and (sc.scroll_vertical > 0) == big, "scroll %d" % sc.scroll_vertical)
	_ok("e1 finger drag is still read as a finger", String(during["source"]).begins_with("finger") or String(during["event"]).begins_with("Screen"),
		"%s | %s" % [during["event"], during["source"]])
	await _finger(left + Vector2(0, -200), left + Vector2(0, 260), 12)
	_ok("e1 finger drag back to the top", sc.scroll_vertical == 0, str(sc.scroll_vertical))

	## A pan gesture is something this window measures: it must count, not scroll away.
	var pan := InputEventPanGesture.new()
	pan.position = left
	pan.delta = Vector2(0, 4)
	_vp.push_input(pan)
	await _frames(3)
	_ok("e1 one pan gesture counts once", t.snapshot()["gestures"] == "pan 1, magnify 0", t.snapshot()["gestures"])

	## Keyboard, starting from the focus the window opens with.
	t.grab_focus()
	await _key(KEY_PAGEDOWN)
	_ok("e1 Page Down reaches the end", _inside(reset, w), str(reset.get_global_rect()))
	_ok("e1 the key is still reported", t.snapshot()["last key"].begins_with("keycode %d," % KEY_PAGEDOWN), t.snapshot()["last key"])
	await _key(KEY_PAGEUP)
	_ok("e1 Page Up returns", sc.scroll_vertical == 0, str(sc.scroll_vertical))
	await _key(KEY_TAB)
	_ok("e1 Tab focuses Reset and brings it into view", reset.has_focus() and _inside(reset, w), "focus %s rect %s" % [reset.has_focus(), reset.get_global_rect()])
	await _key(KEY_TAB, true)
	await _key(KEY_HOME)
	_ok("e1 Shift+Tab gives the tester its focus back and Home goes to the top", t.has_focus() and sc.scroll_vertical == 0, str(sc.scroll_vertical))
	await _key(KEY_END)
	t.feed("MouseMotion", 0, Vector2(50, 50), 0.4, Vector2.ZERO, false, true, true)
	_ok("e1 control: a span to clear", t.snapshot()["pressure span"] != "—")
	await _click(o + reset.get_global_rect().end - Vector2(3, 3))
	_ok("e1 a click on Reset's corner clears the span", t.snapshot()["pressure span"] == "—", t.snapshot()["pressure span"])
	w.close_requested.emit()
	await _frames(4)


# -- e2 --------------------------------------------------------------------------------------------------------------

func _leg_e2(ts: float) -> void:
	print("FX12P -- e2 at text size %.2f" % ts)
	var w: GenerationRulesWindow = app.generation_rules_window
	w.open()
	await _frames(20)
	_dump(w, "e2_%d" % roundi(ts * 100.0))
	await _shot("e2_open_%d" % roundi(ts * 100.0))
	if DccTheme.is_phone():
		w.hide()
		return
	_ok("e2 the window keeps its size", w.size.x == 980 and (w.size.y == 660 or ts > 1.0), str(w.size))
	await _e2_state(w, "as opened")
	w.size = w.min_size
	await _frames(10)
	await _e2_state(w, "at its minimum size")
	w.size = Vector2i(980, 660)
	await _frames(10)
	await _e2_state(w, "grown back")
	w.hide()
	await _frames(4)
	## The label's line count depends on the width the column had at its first layout, so a second open is its own case.
	w.open()
	await _frames(20)
	await _e2_state(w, "opened again")
	w.hide()
	await _frames(4)


## The footer whole and drawn last, and the last control of each pane reachable by wheel (and by finger on touch).
func _e2_state(w: GenerationRulesWindow, state: String) -> void:
	var foot: Label = w._status_label
	var outer: Control = foot.get_parent().get_parent()
	## Height here, width below. 60 wheel ticks: with the column no wider than the window its text wraps, and at its
	## minimum size 25 no longer reached the end.
	_ok("e2 %s: the footer is inside the window" % state, foot.get_global_rect().end.y <= w.size.y and foot.size.y > 1.0 and foot.text.begins_with("Active rules match"),
		"%s in %s, column %s min %s" % [foot.get_global_rect(), w.size, outer.size, outer.get_combined_minimum_size()])
	var main: Control = outer.get_child(foot.get_parent().get_index() - 2)
	_ok("e2 %s: the panes end above the footer" % state, main.get_global_rect().end.y <= foot.get_global_rect().position.y)
	var o := Vector2(w.position)
	## The column was wider than the window at its minimum size (767 and, at 150 % text, 1 047 of 760 and 980), which cut
	## Close off the right edge.
	var closes := w.find_children("*", "Button", true, false).filter(func(b): return b.text == "Close" and b.is_visible_in_tree())
	_ok("e2 %s: the column is no wider than the window, Close inside it" % state, outer.get_combined_minimum_size().x <= w.size.x
		and closes.size() == 1 and (closes[0] as Button).get_global_rect().end.x <= w.size.x + 0.5,
		"column needs %.0f of %d, Close %s" % [outer.get_combined_minimum_size().x, w.size.x, closes.map(func(b): return b.get_global_rect())])
	var view := Rect2(-4000.0, main.get_global_rect().position.y, 8000.0, minf(main.get_global_rect().end.y, w.size.y) - main.get_global_rect().position.y)
	for side in ["left", "right"]:
		var pane: Control = main.get_child(0 if side == "left" else main.get_child_count() - 1)
		var labels := pane.find_children("*", "Label", true, false).filter(func(l): return l.is_visible_in_tree() and l.text != "")
		var first: Label = labels[0]
		var last: Label = labels[labels.size() - 1]
		var at := o + Vector2(pane.get_global_rect().position.x + 150.0, view.position.y + view.size.y * 0.8)
		await _wheel(at, false, 60)
		var r := last.get_global_rect()
		_ok("e2 %s: the wheel reaches the %s pane's last line" % [state, side], view.grow(0.5).encloses(r), "%s in %s" % [r, view])
		await _wheel(at, true, 60)
		_ok("e2 %s: and its first" % state, view.grow(0.5).encloses(first.get_global_rect()), "%s in %s" % [first.get_global_rect(), view])
		if _touch and r != last.get_global_rect():
			await _finger(at, at - Vector2(0, view.size.y * 0.7), 10)
			await _finger(at, at - Vector2(0, view.size.y * 0.7), 10)
			_ok("e2 %s: a finger reaches the %s pane's last line" % [state, side], view.grow(0.5).encloses(last.get_global_rect()), str(last.get_global_rect()))
			await _wheel(at, true, 60)
