extends "res://_closebutton_probe.gd"
## **The x of a pop-out whose own question is open is that question's Cancel; the window stays and a second x closes it**
## (`shell/popout_close.gd`, `popout_close.rs`, Ruling LC item 43). Rules, helpers and forms as in `_closebutton_probe.gd`: Windows
## only, windowed, real window messages, scratch APPDATA. `RESULT` line, exit 0 held.
##   Godot_v4.8-stable_win64_console.exe --path . --resolution 1600x900 res://_popx_probe.tscn
## The tablet and the phone have no pop-outs; there the probe says so and checks only that.

## What the questions were answered with, in order.
var _said: Array = []


## The leg of the parent's dispatcher that this probe replaces.
func _leg_busy() -> void:
	if not PopoutHost.supported():
		_ok("this form has no pop-outs", DccTheme.is_touch())
		return _finish()
	var r: Window = app.faction_roster_window
	r.set_meta(PopoutHost.META_CHOICE, true)
	for how in ["close", "sys", "alt"]:
		await _open(r)
		var q := _ask(r, "Own question")
		await _x(r, how)
		_ok("x by %s: the question is cancelled, once" % how, _said == ["cancel"] and not _live(q), str(_said))
		_ok("... and the window stays", r.visible)
		await _x(r, how)
		_ok("... and a second x closes it", not r.visible)
	## A real one, with a town at stake.
	var p: Window = app.place_editor_window
	p.set_meta(PopoutHost.META_CHOICE, true)
	app.open_place_editor(0)
	await _frames(30)
	if _ok("CONTROL: the place editor is a pop-out", p.visible and not p.is_embedded()):
		var towns: int = app.bridge.settlements().size()
		p.confirm_delete(0)
		await _frames(10)
		_ok("CONTROL: it asks", p.get_embedded_subwindows().any(func(w): return w.visible) or PopoutHost.native_windows(get_tree()).size() > 1)
		await _x(p)
		_ok("Delete place?, then x: no town is gone and the editor stays", app.bridge.settlements().size() == towns and p.visible and _questions(p) == 0, "%d of %d" % [app.bridge.settlements().size(), towns])
		await _x(p)
		_ok("... a second x closes it", not p.visible)
	await _open(r)
	## A card whose Cancel says something else.
	var card := DccWidgets.modal_card(r, "Card", DccWidgets.MODAL_CONFIRM)
	DccWidgets.modal_choices(card, {"cancel": "Not now", "on_cancel": func(): _said.append("not now"), "destructive": {"text": "Lose it", "on": func(): _said.append("lose")}, "safe": {"text": "Keep", "on": func(): _said.append("keep")}})
	DccWidgets.modal_present(card, r)
	_said.clear()
	await _x(r)
	_ok("a card's \"Not now\" is its Cancel", _said == ["not now"] and r.visible, str(_said))
	## One without a Cancel.
	card = DccWidgets.modal_card(r, "No way back", DccWidgets.MODAL_CONFIRM)
	DccWidgets.modal_choices(card, {"destructive": {"text": "Lose it", "on": func(): _said.append("lose")}, "safe": {"text": "Keep", "on": func(): _said.append("keep")}})
	DccWidgets.modal_present(card, r)
	_said.clear()
	await _x(r)
	_ok("a question without a Cancel stays open, unanswered, and so does the window", _said.is_empty() and _live(card["dialog"]) and r.visible, str(_said))
	if is_instance_valid(card["dialog"]): card["dialog"].hide()
	await _frames(6)
	## A message with only OK.
	var info := AcceptDialog.new()
	info.dialog_text = "Only OK."
	info.confirmed.connect(func(): _said.append("ok"))
	r.add_child(info)
	info.popup_centered()
	await _x(r)
	_ok("a message with only OK stays open", _said.is_empty() and info.visible and r.visible, str(_said))
	info.queue_free()
	await _frames(6)
	## Two questions.
	var a := _ask(r, "First")
	var b := DccWidgets.confirm(r, "Second", "Over the first.", "Yes", func(): _said.append("yes 2"), func(): _said.append("cancel 2"))
	await _frames(6)
	await _x(r)
	_ok("two questions: the x cancels the upper one only", _said == ["cancel 2"] and _live(a) and not _live(b), str(_said))
	await _x(r)
	_ok("... the next the lower one", _said == ["cancel 2", "cancel"] and r.visible, str(_said))
	## The shell's folder browser.
	DccBrowseDialog.choose_folder(r, "Folder", OS.get_environment("APPDATA"), "", func(_d): _said.append("chosen"))
	await _frames(15)
	_said.clear()
	_ok("CONTROL: the folder browser is open", _questions(r) == 1)
	await _x(r)
	_ok("the folder browser is cancelled", _questions(r) == 0 and _said.is_empty() and r.visible, str(_said))
	## A question too large for the pop-out gets a window of its own.
	card = DccWidgets.modal_card(r, "Large", DccWidgets.MODAL_CONFIRM, 1400)
	DccWidgets.modal_choices(card, {"cancel": "Cancel", "on_cancel": func(): _said.append("cancel L"), "safe": {"text": "Keep", "on": func(): _said.append("keep")}})
	DccWidgets.modal_present(card, r)
	await _frames(10)
	_ok("CONTROL: the large question is a window of its own", not card["dialog"].is_embedded())
	await _x(r)
	_ok("the pop-out's x cancels it too", _said == ["cancel L"] and r.visible and not _live(card["dialog"]), str(_said))
	## A run: the question takes no input, so the x does not answer it either.
	a = _ask(r, "During a run")
	_run(1201, 768)
	while not app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(6)
	await _x(r)
	_ok("during a run the x answers nothing", _said.is_empty() and _live(a) and r.visible and app.bridge.generating, str(_said))
	await _until_idle()
	await _x(r)
	_ok("... after it the x is Cancel again", _said == ["cancel"] and r.visible, str(_said))
	## The main window's x is its own: its question comes there and the pop-out's stays.
	a = _ask(r, "Stays")
	_post()
	_ok("the main window's x asks in the main window", await _question() and get_window().get_embedded_subwindows().has(app._quit_prompt))
	_ok("... and leaves the pop-out's question alone", _said.is_empty() and _live(a) and r.visible, str(_said))
	app._quit_prompt.hide()
	await _frames(6)
	await _x(r)
	await _x(r)
	_ok("at the end the pop-out closes", not r.visible)
	## Docked again, its x is the drawn one of an embedded window; nothing of ours is left in the way.
	r.set_meta(PopoutHost.META_CHOICE, false)
	app.open_faction_roster()
	await _frames(20)
	a = _ask(app, "Docked")
	_ok("CONTROL: docked again", r.visible and r.is_embedded() and _live(a))
	_finish()


func _open(r: Window) -> void:
	app.open_faction_roster()
	await _frames(30)
	_ok("CONTROL: the roster is a pop-out", r.visible and not r.is_embedded())


func _ask(host: Node, title: String) -> Window:
	_said.clear()
	return DccWidgets.confirm(host, title, "Over the pop-out.", "Yes", func(): _said.append("yes"), func(): _said.append("cancel"))


func _live(q) -> bool:
	return is_instance_valid(q) and q.visible


## How many questions are open over `w`.
func _questions(w: Window) -> int:
	return w.get_embedded_subwindows().filter(func(x): return x.visible and x.exclusive).size() + PopoutHost.native_windows(get_tree()).filter(func(x): return x.exclusive and w.is_ancestor_of(x)).size()


## A real close to the window `w`, and time to answer it.
func _x(w: Window, how := "close") -> void:
	await _frames(6)
	var m: String = {"close": "0x10,0,0", "sys": "0x112,0xF060,0", "alt": "0x104,0x73,0x203E0001"}[how]
	var hwnd := DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE, w.get_window_id())
	OS.execute("python", ["-I", "-c", "import ctypes,ctypes.wintypes as w; u=ctypes.windll.user32; u.PostMessageW.argtypes=[w.HWND,w.UINT,ctypes.c_size_t,ctypes.c_size_t]; u.PostMessageW(%d,%s)" % [hwnd, m]])
	await _frames(12)
