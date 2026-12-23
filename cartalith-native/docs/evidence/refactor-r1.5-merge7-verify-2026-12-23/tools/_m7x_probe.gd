extends "res://_popx_probe.gd"
## The checker's attacks on `PopoutClose.hold` (r1.5-merge7): two pop-outs at once, a question that closes itself, a window that goes while
## held, a freed window, a storm of closes, and a quit while held (`--end hide|quit|xmain|free`). Real window messages.
func _hw(w: Window) -> int: return DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE, w.get_window_id())
func _send(list: Array, wait := true) -> void:   ## all messages before the main thread pumps again: OS.execute blocks it
	var c := "import ctypes,ctypes.wintypes as w; u=ctypes.windll.user32; u.PostMessageW.argtypes=[w.HWND,w.UINT,ctypes.c_size_t,ctypes.c_size_t]\n"
	for h in list: c += "u.PostMessageW(%d,0x10,0,0)\n" % h
	OS.execute("python", ["-I", "-c", c])
	if wait: await _frames(14)
func _leg_busy() -> void:
	var r: Window = app.faction_roster_window; var s: Window = app.settlement_types_window
	r.set_meta(PopoutHost.META_CHOICE, true); s.set_meta(PopoutHost.META_CHOICE, true)
	await _open(r); app.open_settlement_types(); await _frames(30)
	_ok("CONTROL: a second pop-out", s.visible and not s.is_embedded())
	var end := OS.get_environment("M7_END")
	if end == "":
		## 1. two pop-outs, each with its own question, x on both between two frames
		var said := []
		var qa := DccWidgets.confirm(r, "A", "a", "Yes", func(): said.append("yes a"), func(): said.append("cancel a"))
		var qb := DccWidgets.confirm(s, "B", "b", "Yes", func(): said.append("yes b"), func(): said.append("cancel b"))
		await _frames(8)
		await _send([_hw(r)]); _ok("two pop-outs: x on one answers its own question only", said == ["cancel a"] and _live(qb), str(said))
		await _send([_hw(s)]); _ok("... then the other", said == ["cancel a", "cancel b"] and r.visible and s.visible, str(said))
		said.clear()
		qa = DccWidgets.confirm(r, "A", "a", "Yes", func(): said.append("yes a"), func(): said.append("cancel a")); qb = DccWidgets.confirm(s, "B", "b", "Yes", func(): said.append("yes b"), func(): said.append("cancel b"))
		await _frames(8); await _send([_hw(r), _hw(s)])
		print("MEAS both x between two frames -> ", said, " a open ", _live(qa), " b open ", _live(qb))
		_ok("both x at once: no yes, both windows stay", not said.has("yes a") and not said.has("yes b") and r.visible and s.visible, str(said))
		for i in 2: await _send([_hw(r), _hw(s)]) if (_live(qa) or _live(qb)) else null
		if not r.visible: await _open(r)
		if not s.visible: app.open_settlement_types(); await _frames(30)
		## 2. the question closes itself in the very frame of the x
		var q := _ask(r, "Closes itself"); await _frames(8); await _send([_hw(r)], false); q.hide(); await _frames(14)
		_ok("the question closes itself with the x: nothing answered, the window stays", _said.is_empty() and r.visible, str(_said))
		await _send([_hw(r)]); _ok("... the next x closes the window (let go)", not r.visible)
		await _open(r); q = _ask(r, "Freed"); await _frames(8); q.queue_free(); await _frames(8)
		await _send([_hw(r)]); _ok("a question that is freed: the window is let go", not r.visible)
		## 3. a new question right after, in the same frame
		await _open(r); q = _ask(r, "One"); await _frames(8); await _send([_hw(r)], false); q.hide(); var q2 := _ask(r, "Two"); await _frames(14)
		print("MEAS x for a question that made way for another in the same frame -> ", _said, " second open ", _live(q2))
		_ok("... never a yes", not _said.has("yes"), str(_said))
		if _live(q2): q2.hide()
		await _frames(6)
		## 4. a storm
		q = _ask(r, "Storm"); await _frames(8); var many := []; for i in 40: many.append(_hw(r))
		await _send(many); _ok("40 closes at once: one Cancel, the window stays", _said == ["cancel"] and r.visible, str(_said))
		## 5. the window goes while it is held
		q = _ask(r, "Goes"); await _frames(8); r.hide(); await _frames(10); await _open(r)
		_ok("hidden while held, opened again: its question is %s" % ("open" if _questions(r) > 0 else "gone"), true)
		for i in 3:
			if r.visible: await _send([_hw(r)])
		_ok("... and its x leads out", not r.visible)
		## 6. docked while held, popped out again
		await _open(r); q = _ask(r, "Docks"); await _frames(8); r.set_meta(PopoutHost.META_CHOICE, false); r.hide(); app.open_faction_roster(); await _frames(20)
		_ok("CONTROL: docked", r.is_embedded()); r.hide(); await _frames(6); r.set_meta(PopoutHost.META_CHOICE, true); await _open(r)
		for i in 3:
			if r.visible: await _send([_hw(r)])
		_ok("docked while held, out again: its x closes it", not r.visible)
		## 7. eighty times held and let go
		await _open(r)
		for i in 80:
			q = _ask(r, "n"); await _frames(2); q.hide(); await _frames(2)
		await _send([_hw(r)]); _ok("held and let go 80 times: the x closes it", not r.visible)
		return _finish()
	_ask(r, "At the end"); DccWidgets.confirm(s, "B", "b", "Yes", func(): pass, func(): pass); await _frames(10)
	if end.contains("trace") and app.has_method("toggle_trace"): app.toggle_trace()
	print("MEAS held at the end: ", end, " questions ", _questions(r) + _questions(s)); print("CLOSED BY ", end)
	match end:
		"quit": get_tree().quit(0)
		"free": r.queue_free(); s.queue_free(); await _frames(3); get_tree().quit(0)
		"storm": await _send([_hw(r), _hw(s), _hw(r)], false); get_tree().quit(0)
		"xmain":
			app.bridge.close_world() if app.bridge.has_method("close_world") else null
			_post(); if await _question(): (app._quit_prompt as Window).find_children("*", "Button", true, false).filter(func(b): return b.text.to_lower().contains("discard"))[0].pressed.emit()
