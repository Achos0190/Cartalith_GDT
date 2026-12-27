extends "res://_llmundoregen_probe.gd"
## Verifier's own walk of the offer and the waiting list, real clicks only. RESULT line as the parent's.


func _tabs() -> Dictionary:
	var out := {}
	for b in _app.find_children("CtxTab*", "Button", true, false):
		if (b as Button).is_visible_in_tree():
			out[String(b.name)] = b
	return out


func _state(tag: String) -> void:
	var d = _app.right_dock_ctrl
	var col: Control = d.get("_waiting_col")
	var frame: Control = d.get("_waiting_frame")
	print("STATE %s tab=%s open=%s frame_drawn=%s rows_drawn=%s tabs=%s assistant_visible=%s offer=%s" % [tag, d.current_tab(), d.waiting_list_open(), frame != null and frame.is_visible_in_tree(), col != null and col.is_visible_in_tree() and col.get_child_count() > 0, _tabs().keys(), _win.visible, _win.offer_standing()])


func _row_buttons() -> Array:
	var col: Control = _app.right_dock_ctrl.get("_waiting_col")
	if col == null or not col.is_visible_in_tree():
		return []
	return col.find_children("*", "Button", true, false).filter(func(b): return (b as Button).is_visible_in_tree())


func _on_screen(c: Control) -> bool:
	var w: Window = c.get_window()
	return Rect2(Vector2.ZERO, w.get_visible_rect().size).grow(1).encloses(c.get_global_rect())


func _apply_card(c: Dictionary) -> void:
	await _click(c["apply"])
	await _wait_idle()


func _rebuild_again() -> void:
	## A rebuild whose waiting rows count as new, as one that loses something new would.
	_app._waiting_seen.clear()
	_app.new_world_dialog.generate_checked()
	await _settle(2)
	await _wait_idle()


func _ready() -> void:
	get_tree().create_timer(500.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await get_tree().create_timer(1.2).timeout
	if _app.open_project_dialog:
		_app.open_project_dialog.hide()
	await _settle(6)
	_mode = "phone" if _app.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	print("== mode %s %s" % [_mode, get_viewport().get_visible_rect().size])
	_bridge = _app.bridge
	_win = _app.assistant_window
	_bridge.generation_started.connect(func(): _gen_started += 1)
	DccSettings.set_llm_value("enabled", true)
	DccSettings.set_llm_value("regen_on_apply", true)
	await _generate()
	_win.open()
	await _settle(10)
	var noted := _note_towns()
	_ok(noted.size() >= 3, "control: notes on %d towns" % noted.size())

	var card := _propose(WANT, "generate", "one")
	await _apply_card(card)
	var ub: Button = card.get("undo_regen")
	_state("after-apply")
	_ok(ub != null and ub.is_visible_in_tree() and not ub.disabled, "A1 the offer is drawn and enabled after Apply")
	_ok(_app.right_dock_ctrl.waiting_list_open(), "A2 control: rows were left waiting, the list is open")

	## The waiting rows are reached the way a person would.
	if _mode == "phone":
		var back := InputEventKey.new()
		back.keycode = KEY_ESCAPE
		back.physical_keycode = KEY_ESCAPE
		back.pressed = true
		Input.parse_input_event(back)
		await _settle(10)
		if _win.visible:
			_app.notification(Node.NOTIFICATION_WM_GO_BACK_REQUEST)
			await _settle(10)
		_state("phone-assistant-closed")
	else:
		var t := _tabs()
		_ok(t.has("CtxTabWaiting"), "A3 the WAITING tab is in the strip while the list is behind (%s)" % str(t.keys()))
		if t.has("CtxTabWaiting"):
			await _click(t["CtxTabWaiting"])
			await _settle(6)
		_state("after-waiting-tab")
	var col: Control = _app.right_dock_ctrl.get("_waiting_col")
	var items: Array = col.find_children("Waiting*", "Control", true, false).filter(func(q): return (q as Control).is_visible_in_tree()) if col != null else []
	var seen: Array = items.filter(func(q): return _on_screen(q))
	_ok(col != null and col.is_visible_in_tree() and seen.size() > 0, "A4 waiting rows are reached: %d rows drawn, %d on screen, %d buttons" % [items.size(), seen.size(), _row_buttons().size()])
	await _shot("A_rows")

	## Back to the offer.
	if _mode == "phone":
		_win.open()
		await _settle(12)
	else:
		var t2 := _tabs()
		var askb: Button = null
		for k in t2:
			if String((t2[k] as Button).text).to_upper().begins_with("ASK"):
				askb = t2[k]
		_ok(askb != null, "A5 the ASK tab is there to go back")
		if askb != null:
			await _click(askb)
			await _settle(8)
	_state("back-at-offer")
	_ok(ub.is_visible_in_tree() and not ub.disabled, "A6 the offer is there again")

	## Closing the list leaves the offer.
	if _mode != "phone":
		var x = _tabs().get("CtxTabWaitingClose")
		_ok(x != null, "B1 the list's close mark is in the strip")
		if x != null:
			await _click(x)
			await _settle(8)
		_state("after-close")
		_ok(not _app.right_dock_ctrl.waiting_list_open() and _app.right_dock_ctrl.current_tab() == "ask" and ub.is_visible_in_tree(), "B2 closed: still on Ask with the offer")
		_ok(not _tabs().has("CtxTabWaiting"), "B3 its tab left the strip")

	## Press it.
	var g0 := _gen_started
	await _reveal(ub)
	print("STATE offer rect %s window %s on-screen %s" % [ub.get_global_rect(), ub.get_window().size, _on_screen(ub)])
	_ok(_on_screen(ub), "C0 offer on screen")
	await _click(ub)
	await _wait_idle()
	_state("after-press")
	_ok(_gen_started == g0 + 1 and card["state"] == "undone", "C1 one real press undid and rebuilt (%d, %s)" % [_gen_started - g0, card["state"]])
	_ok(not _win.offer_standing(), "C2 used: no longer standing")
	_ok(not ub.is_visible_in_tree() or ub.disabled, "C3 used offer disabled or covered")
	await _shot("C_after_press")

	## After the offer is used, an applied change with no rebuild offered, then a rebuild: the list comes to the front.
	if _mode != "phone":
		DccSettings.set_llm_value("regen_on_apply", false)
		var c_off := _propose(WANT, "generate", "switch off")
		_app.right_dock_ctrl.show_tab("ask")
		await _settle(6)
		await _click(c_off["apply"])
		await _settle(6)
		DccSettings.set_llm_value("regen_on_apply", true)
		await _rebuild_again()
		_state("used-then-rebuild")
		_ok(c_off.get("undo_regen") == null and _app.right_dock_ctrl.current_tab() == "waiting", "D1 no offer standing: the list comes to the front")
		_app.right_dock_ctrl.show_tab("ask")
		await _settle(4)
		_app.undo_last()
		await _settle(4)
		await _rebuild_again()

	## Expired by a message.
	var c2 := _propose(WANT, "generate", "two")
	if _mode == "phone":
		_win.open()
	else:
		_app.right_dock_ctrl.show_tab("ask")
	await _settle(8)
	_app._waiting_seen.clear()
	await _apply_card(c2)
	_state("second-apply")
	_ok(_win.offer_standing(), "E0 control: a second offer stands")
	_win._end_reading()
	_ok(not _win.offer_standing(), "E1 a sent message ends it")
	if _mode != "phone":
		_app.right_dock_ctrl.show_tab("ask")
		await _settle(4)
		await _rebuild_again()
		_state("sent-then-rebuild")
		_ok(_app.right_dock_ctrl.current_tab() == "waiting", "E2 expired by a message: the list comes to the front")

	## Expired by a newer change on the undo stack.
	var c3 := _propose(WANT, "generate", "three")
	if _mode != "phone":
		_app.right_dock_ctrl.show_tab("ask")
	await _settle(6)
	_app._waiting_seen.clear()
	await _click(c3["apply"])
	await _wait_idle()
	var c4 := _propose({"peak_m": 3100.0}, "live", "live on top")
	if _mode != "phone":
		_app.right_dock_ctrl.show_tab("ask")
		await _settle(6)
	await _click(c4["apply"])
	await _settle(6)
	_state("newer-on-top")
	_ok(not _win.offer_standing(), "F1 a newer change on top ends it (state %s)" % c4["state"])
	if _mode != "phone":
		await _rebuild_again()
		_state("newer-then-rebuild")
		_ok(_app.right_dock_ctrl.current_tab() == "waiting", "F2 expired by a newer change: the list comes to the front")

	## A form change while the list is behind: it stays behind, and the offer stands.
	if _mode != "phone":
		var c5 := _propose(WANT, "generate", "five")
		_app.right_dock_ctrl.show_tab("ask")
		await _settle(8)
		_app._waiting_seen.clear()
		await _apply_card(c5)
		var was: String = _app.right_dock_ctrl.current_tab()
		var sz := get_window().size
		get_window().size = Vector2i(int(sz.x * 0.8), int(sz.y * 0.9))
		await _settle(30)
		_state("resized")
		get_window().size = sz
		await _settle(30)
		_state("resized-back")
		print("STATE G was %s now %s" % [was, _app.right_dock_ctrl.current_tab()])
		_ok(was == "ask" and _app.right_dock_ctrl.current_tab() == "ask" and _app.right_dock_ctrl.waiting_list_open(), "G1 resize keeps the list behind the offer")
	_finish()
