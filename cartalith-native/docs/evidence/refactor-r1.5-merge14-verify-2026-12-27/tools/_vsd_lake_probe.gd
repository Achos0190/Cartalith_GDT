extends Node
## Independent check of finding (c), 2026-12-27: over an older project, Lake water balance can be unticked with a real
## click, Create leaves it off, and it is still off after save and reopen.
##   godot --path . --resolution 1600x900 res://_vsd_lake_probe.tscn            (desktop; add -- --force-touch at 1280x800)
const FIXTURE := "res://../crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip"
var _app: Node
var _b
var _fails := 0
var _n := 0

func _ok(c: bool, what: String) -> void:
	_n += 1
	if not c: _fails += 1
	print(("PASS  " if c else "FAIL  ") + what)

func _settle(n: int = 6) -> void:
	for _i in n:
		await get_tree().process_frame

func _click(c: Control) -> void:
	var at := c.get_global_rect().get_center()
	var w := c.get_window()
	if w != get_tree().root and w.is_embedded():
		at = Vector2(w.position) + w.get_final_transform() * at
	var mm := InputEventMouseMotion.new()
	mm.position = at
	mm.global_position = at
	get_tree().root.push_input(mm, true)
	await _settle(2)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		get_tree().root.push_input(ev, true)
		await _settle(2)
	await _settle(8)

func _new_world() -> Window:
	_app.open_new_world()
	await _settle(30)
	return _app.new_world_dialog

## Presses the dialog's own button, answers the unsaved card with a click if it comes, waits for the run.
func _create(d: AcceptDialog) -> void:
	await _click(d.get_ok_button())
	for w in get_tree().root.find_children("*", "Window", true, false):
		if w == d or not (w as Window).visible:
			continue
		for btn in w.find_children("*", "Button", true, false):
			if (btn as Button).text.to_lower() == "discard and create" and (btn as Button).is_visible_in_tree():
				await _click(btn)
	var t0 := Time.get_ticks_msec()
	await _settle(4)
	while bool(_b.generating) and Time.get_ticks_msec() - t0 < 300000:
		await _settle(10)
	await _settle(120)

## Opens More options when the box is folded away, scrolls to the box and clicks it, all with real clicks.
func _toggle(d: Window) -> void:
	var box: Control = d.lake_balance_check
	if not box.is_visible_in_tree():
		for n in d.find_children("*", "Button", true, false):
			if (n as Button).text.containsn("More options") and (n as Button).is_visible_in_tree():
				await _show(n)
				await _click(n)
				break
	_ok(box.is_visible_in_tree(), "the box is shown (More options)")
	await _show(box)
	await _click(box)

func _show(c: Control) -> void:
	var at := c.get_parent()
	while at != null:
		if at is ScrollContainer:
			(at as ScrollContainer).ensure_control_visible(c)
		at = at.get_parent()
	await _settle(15)

func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		print("REFUSED: headless")
		get_tree().quit(2)
		return
	if OS.get_cmdline_user_args().has("--force-touch"):
		Input.set_emulate_touch_from_mouse(true)
	get_tree().create_timer(900.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	_app = load("res://shell/app.tscn").instantiate()
	add_child(_app)
	await get_tree().create_timer(1.5).timeout
	_b = _app.bridge
	for c in _app.find_children("*", "AcceptDialog", true, false):
		(c as Window).hide()
	await _settle(8)
	var fixture := ProjectSettings.globalize_path(FIXTURE)
	## The untick is last: it is a session choice and the box rightly shows it from then on.
	var legs := ["left ticked", "off then on again", "unticked"]
	for leg in legs:
		print("-- %s" % leg)
		_ok(_app._load_project(fixture), "the older project opens")
		await _settle(20)
		_ok(_b.param_get("lake_balance") == false, "it holds the balance off")
		var d: Window = await _new_world()
		## A small world, so the run is short.
		d.width_input.value = 800.0
		d.grid_w_input.value = 256
		d.grid_h_input.value = 192
		await _settle(10)
		_ok(d.lake_balance_check.button_pressed, "the box shows on")
		var want := true
		if leg != "left ticked":
			await _toggle(d)
			_ok(not d.lake_balance_check.button_pressed, "a real click unticks it")
			want = false
		if leg == "off then on again":
			await _toggle(d)
			want = true
		var note := String(d.rules_notice_label.text) if d.rules_notice_label.visible else ""
		## Ticked back by hand it is the user's own choice, which the notice need not list; not graded.
		if leg == "off then on again":
			print("NOTE  notice names the balance: %s" % str(note.contains("Lake water balance")))
		else:
			_ok(note.contains("Lake water balance") == want, "the notice names the balance only when Create turns it on: %s" % str(note.contains("Lake water balance")))
		var seed_before := int(_b.world_gen.get_seed())
		await _create(d)
		_ok(_b.has_world and not bool(_b.generating), "Create made a world (seed %d -> %d)" % [seed_before, int(_b.world_gen.get_seed())])
		_ok(_b.param_get("lake_balance") == want, "after Create the engine holds %s: %s" % [want, str(_b.param_get("lake_balance"))])
		var hint := String((_app._status_labels["hint"] as Label).text)
		print("NOTE  hint: '%s'" % hint)
		if not want:
			_ok(not hint.contains("Lake water balance"), "the hint does not claim the balance")
		var path := ProjectSettings.globalize_path("user://vsd_lake_%d.ctl" % legs.find(leg))
		_ok(bool(_b.project_save_with_documents(path, {}).get("ok", false)), "saves")
		_ok(_app._load_project(path), "reopens")
		await _settle(20)
		_ok(_b.param_get("lake_balance") == want, "after save and reopen it is %s: %s" % [want, str(_b.param_get("lake_balance"))])
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _n])
	get_tree().quit(0 if _fails == 0 else 1)
