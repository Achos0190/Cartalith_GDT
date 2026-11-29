extends RefCounted
## Audit X-19 (`MENU_FUNCTION_AUDIT.md`, 2026-11-29): on a touch bar in a window under about 1 000 dp tall the File
## popup (951 tall at density 1.0) was shifted up over its own button, and the release of the mouse click that opened
## it ran row 0, `New world…`. This presses and releases the mouse on File (real `InputEventMouse*` through
## `Viewport.push_input`), then a finger (`ScreenTouch` through `Input.parse_input_event`), and checks each time: the
## popup is open, it starts below the press point, no row ran, the New world dialog is closed; then Down and
## Enter reach the last row (`Change locations…` until IA-3 removed it; `Export` since) and it opens. IA-3 runs the mouse
## leg ten times (its bar: 0 misfires in 10 at 1600 x 900 `--density=1.0`) and prints the popup's natural height.
## Run on a touch-class window: 1600 x 900 `--force-touch --density=1.0` (a tablet) and 1280 x 800 `--force-touch`
## (the legacy aspect rule). Lines start "X19|"; a failed check prints "FAIL".
## Protects: `dcc_shell.gd::add_menu` -> `_fit_popup_below`.
## Mutant: drop the `about_to_popup.connect(_fit_popup_below…)` line; the release runs New world and goes red.

var _ctx
var _app
var _vp: Viewport
var _fails := 0
var _ids: PackedStringArray = []
var _down_enter := true  ## IA-3: the Down-and-Enter half runs on the first mouse leg and the finger leg only


func _l(s: String) -> void:
	_ctx.log("X19|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _mouse(p: Vector2, down: bool) -> void:
	var m := InputEventMouseButton.new()
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = down
	m.position = p
	m.global_position = p
	m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	_vp.push_input(m)


func _finger(p: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = p * (Vector2(DisplayServer.window_get_size()) / _vp.get_visible_rect().size)
	Input.parse_input_event(t)


func _nwd() -> bool:
	return _app.new_world_dialog != null and _app.new_world_dialog.visible


func _storage_open() -> bool:
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and String((w as Window).title) == "Storage locations":
			return true
	return false


func _close_all() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.15)
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and (w as Window).title == "Storage locations":
			(w as Window).hide()   ## teardown only: the leg has been checked
	if _nwd():
		_app.new_world_dialog.hide()
	await _ctx.wait(0.3)


func _leg(tag: String, finger: bool) -> void:
	await _close_all()
	var mb := DriveCtx._menu_button(_ctx, "File")
	var pop := mb.get_popup()
	var btn := DriveCtx.rect_of(mb)
	var c := btn.get_center()
	_ids.clear()
	if finger:
		_finger(c, true)
	else:
		var mm := InputEventMouseMotion.new()
		mm.position = c
		mm.global_position = c
		_vp.push_input(mm)
		await _frames(2)
		_mouse(c, true)
	await _frames(3)
	if finger:
		_finger(c, false)
	else:
		_mouse(c, false)
	await _frames(6)
	var pr := Rect2(pop.position, pop.size)
	_l("%s|btn=%s popup=%s visible=%s ids=%s nwd=%s" % [tag, str(btn), str(pr), str(pop.visible), str(_ids), str(_nwd())])
	await _ctx.capture("x19_%s_open" % tag)
	_check(pop.visible, "%s: File popup open after the release" % tag)
	_check(_ids.is_empty() and not _nwd(), "%s: the release ran no row (ids=%s, New world open=%s)" % [tag, str(_ids), str(_nwd())])
	## The popup window carries its panel's shadow margin above the panel (measured: window y 31 for a button foot
	## of 51 when it fits), so the claim is about the press point: the window starts below it.
	_check(pr.position.y > c.y, "%s: popup top %.0f below the press point %.0f" % [tag, pr.position.y, c.y])
	_check(pr.end.y <= _vp.get_visible_rect().size.y + 1.0, "%s: popup bottom %.0f inside the window" % [tag, pr.end.y])
	## IA-3: the popup's natural height (what it would be uncapped), the bar's "against today's 951" figure.
	_l("%s|HEIGHT|natural=%.0f shown=%.0f rows=%d" % [tag, pop.get_contents_minimum_size().y, pr.size.y, pop.item_count])
	if not _down_enter:
		return
	## The last row (the old fold was Change locations…, gone since IA-3): Down to Export ▸, then Enter opens it.
	var want := -1
	for i in pop.item_count:
		if pop.get_item_text(i) == "Export":
			want = i
	var steps := 0
	while pop.get_focused_item() != want and steps < 60:
		await DriveCtx.tap_key(_ctx, KEY_DOWN)
		steps += 1
	await DriveCtx.tap_key(_ctx, KEY_ENTER)
	await _ctx.wait(0.8)
	await _ctx.capture("x19_%s_export" % tag)
	var sub := pop.get_node_or_null(NodePath("FileExport")) as PopupMenu
	_check(sub != null and sub.visible, "%s: Down and Enter reached Export (row %d, the last) and opened it" % [tag, want])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_l("FORM|is_phone=%s is_tablet=%s is_touch=%s canvas=%s" % [str(DccTheme.is_phone()), str(DccTheme.is_tablet()),
		str(DccTheme.is_touch()), str(_vp.get_visible_rect().size)])
	_check(DccTheme.is_tablet() and _vp.get_visible_rect().size.y < 1000.0, "a touch tablet under 1 000 tall")
	var first := {}
	for _i in 80:
		for x in DriveCtx.dump_ui(ctx, "Continue without a world"):
			if str(x["text"]) == "Continue without a world":
				first = x
		if not first.is_empty():
			break
		await ctx.wait(0.25)
	var r: Array = first["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(1.0)
	var mb := DriveCtx._menu_button(ctx, "File")
	mb.get_popup().id_pressed.connect(func(id: int): _ids.append(str(id)))
	## IA-3's bar: 0 misfires in 10 mouse clicks on File, then one finger, each followed by Down and Enter once.
	for n in 10:
		_down_enter = n == 0
		await _leg("mouse%d" % n, false)
	_down_enter = true
	await _leg("finger", true)
	await _close_all()
	_l("DONE fails=%d" % _fails)
