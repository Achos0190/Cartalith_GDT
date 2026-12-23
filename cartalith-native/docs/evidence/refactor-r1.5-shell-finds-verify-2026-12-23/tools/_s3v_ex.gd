extends "res://_libexit_probe.gd"
## FX-17b, the checker's cases, each two processes on one scratch APPDATA: `--case X --phase write|read`.
##   world    a world is open and has unsaved work, a kept generation runs, the close asks, "Discard and exit" is pressed during it
##   cancel   the same, but the question is cancelled; the app is closed by itself 6 s later
##   fail     the generation under the close fails (CARTALITH_FAIL_AT)
##   save     a picture is imported while a save is on its way, then the close; the project file must be whole too
##   fresh    a first generation (no world yet) fails to matter: the builder's own case with a bigger world, closed at once
func _card(title: String) -> AcceptDialog:
	for d in get_tree().root.find_children("*", "AcceptDialog", true, false):
		if d.visible and d.title == title:
			return d
	return null

func _press(d: AcceptDialog, text: String) -> bool:
	for b in d.find_children("*", "Button", true, false) if d != null else []:
		if b.is_visible_in_tree() and b.text == text:
			b.pressed.emit()
			return true
	return false

func _req() -> Dictionary:
	return {"seed": 1200, "width_km": 800.0, "grid_w": 512, "grid_h": 384, "villages": true, "archetype": "", "sea_level": app.bridge.param_get("sea_level")}

func _ready() -> void:
	var a := OS.get_cmdline_user_args()
	var c := a[a.find("--case") + 1]
	get_tree().create_timer(200.0).timeout.connect(func() -> void:
		print("LEX FAIL watchdog")
		get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.0).timeout
	var file := OS.get_user_data_dir().path_join("lex_save.ctl")
	if a.has("read"):
		_ok("%s: the control picture is back" % c, _held().has("alpha"), str(_held()))
		_ok("%s: the late picture is back" % c, _held().has("beta"), str(_held()))
		if c == "save":
			_ok("save: the project opens whole", app.bridge.load_save(file) and app.bridge.label_list().size() == 1, app.bridge.last_open_error)
		print("LEX RESULT %s" % ("PASS" if _bad == 0 else "FAIL"))
		get_tree().quit(int(_bad > 0))
		return
	var b = app.bridge
	if c != "fresh":
		b.generate(_req(), true)
		while b.generating:
			await get_tree().create_timer(0.1).timeout
		await get_tree().create_timer(1.0).timeout
		b.label_create(100.0, 100.0, "Mine")
	_import("alpha", Color.RED)
	await get_tree().create_timer(3.0).timeout
	if c == "save":
		app.current_project_path = file
		app.save_project()
		await get_tree().process_frame
		_import("beta", Color.BLUE)
		print("LEX info at the close: busy overlay %s, file there %s" % [app.busy_overlay != null and app.busy_overlay.visible, FileAccess.file_exists(file)])
	else:
		_import("beta", Color.BLUE)
		if c == "fail":
			OS.set_environment("CARTALITH_FAIL_AT", "settle")
		b.generate(_req())
		if c != "fresh":
			_ok("control: a kept run", b.last_run_kept)
		await get_tree().create_timer(0.0 if c == "fresh" else 0.3).timeout
		_ok("control: the generation runs at the close", b.generating)
	print("LEX RESULT %s" % ("PASS" if _bad == 0 else "FAIL"))
	if c == "fresh":
		get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST)
		return
	app._close_requested()   ## the title bar's own handler; a propagated notification would reach the question too and shut it
	await get_tree().process_frame
	await get_tree().process_frame
	var d := _card("Exit Cartalith")
	print("LEX info the question is up: %s, still generating %s" % [d != null, b.generating])
	if c == "cancel":
		print("LEX %s Cancel pressed, the app stays" % ("ok  " if _press(d, "Cancel") else "FAIL"))
		await get_tree().create_timer(6.0).timeout
		print("LEX %s the generation ended by itself and the flag is down, a world is there" % ("ok  " if not b.generating and b.has_world and b.last_run_kept else "FAIL"))
		_ok("both pictures are held in the running app", _held().has("alpha") and _held().has("beta"), str(_held()))
		OS.kill(OS.get_process_id())   ## no exit code runs: what is on disk now is what the timer stored
	elif d != null:
		print("LEX %s Discard and exit pressed" % ("ok  " if _press(d, "Discard and exit") else "FAIL"))
