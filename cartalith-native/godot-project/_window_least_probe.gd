extends "res://_window_margin_verify_probe.gd"
## **What a window shrinks to, comes back as, and shows on a low main window** (2026-12-23, the faults of
## `refactor-r1.5-window-margin-verify-2026-12-23`). Windowed, scratch APPDATA, window lock, like its parents:
##   --path . --resolution 1600x900 res://_window_least_probe.tscn -- --wleg least|dock|tab|low [--ui 1.25]
## least  every window with a grip pulled as small as it goes: nothing is cut or covered, it is a usable size, and shut and opened
##        again it is that size
## dock   at UI scale 125 %: popped out and docked, a window has the size and the scale it had
## tab    New world on a low window: Tab never leaves the focus out of sight
## low    main window 600 units high (`--ui 1.5`): no body lies over its Close row in the two windows that had no scroller

## A window smaller than this shows nothing of use; the least one here, Generation info, comes to 280 x 240.
const USABLE := Vector2i(200, 150)
## The four that could be pulled to 1 x 1: Export map image, Keyboard shortcuts, Credits, Generation info.
const HAD_NONE := ["Player map", "Keyboard shortcuts", "Credits & academic principles", "Generation info"]


func _w_least() -> void:
	var c := _census()
	var done := {}
	var named := 0
	var again := 0
	for name_ in c:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(25)
		var w := _new_one(before)
		var g := _grip(w) if w != null else null
		if g != null and g.is_visible_in_tree() and not done.has(DccWidgets.window_key(w)):
			done[DccWidgets.window_key(w)] = true
			await _pull(w, Vector2(-60, -60), 30)
			await _frames(5)
			var least := w.size
			var id := w.get_instance_id()
			var f := _faults(w)
			_ok("%s pulled to its smallest: whole" % name_, f.is_empty(), "%s %s" % [least, "; ".join(f)])
			if name_ in HAD_NONE:
				named += 1
				_ok("%s: still a usable size" % name_, least.x >= USABLE.x and least.y >= USABLE.y, str(least))
			await _put_away(w)
			before = _shown()
			(c[name_] as Callable).call()
			await _frames(25)
			w = _new_one(before)
			## Not a question or file browser, which is another window each time, nor one that fills the main window.
			if w != null and w.get_instance_id() == id and not w.borderless:
				again += 1
				_ok("%s opened again: the size it was left at" % name_, w.size == least, "%s, was %s" % [w.size, least])
		for x in _shown():
			if not before.has(x): await _put_away(x)
	_ok("CONTROL: windows were pulled, the four without a least size too", done.size() >= 10 and named == HAD_NONE.size() and again >= 10, "%d, %d, %d" % [done.size(), named, again])


func _w_dock() -> void:
	_ok("CONTROL: UI scale 125 %", is_equal_approx(get_window().content_scale_factor, 1.25), str(get_window().content_scale_factor))
	var n := 0
	for w in app.find_children("*", "AcceptDialog", true, false):
		var key := PopoutHost.key_for(w)
		if not PopoutHost.LIVE_KEYS.has(key) or key in ["context_module_window", "llm_assistant_window"]: continue
		w.popup_centered()
		await _frames(12)
		var was: Vector2i = w.size
		await PopoutHost.toggle(w)
		await _frames(14)
		_ok("CONTROL: %s popped out, as large on the screen" % key, not w.is_embedded() and (Vector2(w.size) / 1.25 - Vector2(was)).abs().length() < 3.0, "%s from %s" % [w.size, was])
		await PopoutHost.toggle(w)
		await _frames(14)
		_ok("%s docked again: the size and scale it had" % key, w.is_embedded() and w.size == was and is_equal_approx(w.content_scale_factor, 1.0), "%s at %s, was %s" % [w.size, w.content_scale_factor, was])
		## Shut while out, with the setting off next time: the remembered size is in the main window's units too.
		await PopoutHost.toggle(w)
		await _frames(14)
		await _put_away(w)
		var kept := DccSettings.window_size(DccWidgets.window_key(w))
		_ok("%s shut while out: remembered as it was" % key, (kept - was).length() < 3.0, "%s, was %s" % [kept, was])
		n += 1
	_ok("CONTROL: windows were popped out", n >= 5, str(n))


func _w_tab() -> void:
	app.open_new_world()
	await _frames(40)
	var w: Window = app.new_world_dialog
	for k in w.find_children("*", "Control", true, false):
		if k.is_visible_in_tree() and k.focus_mode == Control.FOCUS_ALL:
			k.grab_focus()
			break
	var seen := {}
	var hidden := PackedStringArray()
	for i in 200:
		var k := w.gui_get_focus_owner()
		if k == null or seen.has(k):
			print("MEAS tab ended at %d on %s" % [i, k])
			break
		seen[k] = true
		var sc := _scroller(k)
		if sc != null and not sc.get_global_rect().grow(2).encloses(k.get_global_rect()) and k.size.y < sc.size.y: hidden.append("%s '%s'" % [k.get_class(), _label(k)])
		for down in [true, false]:
			var e := InputEventKey.new()
			e.keycode = KEY_TAB
			e.physical_keycode = KEY_TAB
			e.pressed = down
			get_window().push_input(e)
			await _frames(2)
	_ok("CONTROL: Tab went through the form", seen.size() >= 9, str(seen.size()))
	_ok("every field Tab reaches is in view", hidden.is_empty(), "%d: %s" % [hidden.size(), ", ".join(hidden).left(300)])


func _w_low() -> void:
	_ok("CONTROL: a low main window", get_window().get_visible_rect().size.y <= 640.0, str(get_window().get_visible_rect().size))
	var c := _census()
	for name_ in ["Credits & academic principles", "Quick bar"]:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(30)
		var w := _new_one(before)
		var f := _faults(w)
		_ok("%s: nothing cut or covered" % name_, f.is_empty(), "; ".join(f))
		await _put_away(w)
	## No window of the shell needs more height than this any more, so one made for it: it fills the room and keeps its title bar.
	var tall := AcceptDialog.new()
	tall.size = Vector2i(400, 300)
	DccWidgets.phone_window(tall, app)
	var body := Control.new()
	body.custom_minimum_size = Vector2(300, 2000)
	tall.add_child(body)
	app.add_child(tall)
	tall.popup_centered()
	await _frames(12)
	var room := get_window().get_visible_rect()
	_ok("a dialog too tall for the main window grows to its room, title bar in sight", tall.size.y + _title_h(tall) == int(room.size.y) and tall.position.y == _title_h(tall), "%s at %s in %s" % [tall.size, tall.position, room.size])
	tall.queue_free()
