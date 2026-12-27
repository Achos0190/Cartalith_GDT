extends Node
## Independent check: New World follows the user's GPU choice, not the opened project's. Scratch only.
## --mode ctl_off | ctl_on | main. --out DIR. Prints "D <name> ground towns use_gpu row".
const SEED := 4242
var app: Node
var bridge: Node
var dlg: Node
var out := ""
var fails := 0

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

func _check(ok: bool, what: String) -> void:
	print("  OK   " if ok else "  FAIL ", what)
	fails += 0 if ok else 1

## The Preferences > Performance > GPU acceleration row, pressed through its own popup.
func _perf() -> PopupMenu:
	return app.find_child("PerfPrefs", true, false) as PopupMenu

func _row_checked() -> bool:
	var p := _perf()
	p.about_to_popup.emit()
	return p.is_item_checked(p.get_item_index(50))

func _gpu_row(want: bool) -> void:
	_check(_row_checked() != want, "the row is %s before the press" % ("off" if want else "on"))
	_perf().id_pressed.emit(50)
	await _frames(2)
	_check(_row_checked() == want and DccSettings.gpu_enabled() == int(want), "row and stored preference now %s" % want)

func _d(name: String) -> String:
	var d: Dictionary = bridge.edit_state_digest()
	var towns := var_to_str(bridge.settlements().map(func(r: Dictionary) -> Dictionary:
		var c := r.duplicate()
		c.erase("tid")
		return c)).hash()
	var v := "%s|%s|%d" % [d.get("field"), d.get("column"), towns]
	print("D %s %s use_gpu=%s row=%s pref=%d stages=%s" % [name, v, bridge.param_get("use_gpu"), _row_checked(), DccSettings.gpu_enabled(),
		str(bridge.world_gen.get_gpu_stages_used()) if bridge.world_gen.has_method("get_gpu_stages_used") else "?"])
	return v

func _form(s: int) -> void:
	app.open_new_world()
	await _frames(15)
	dlg.seed_input.value = s
	dlg.width_input.value = 800.0
	dlg.grid_w_input.value = 384
	await _frames(2)
	dlg.grid_h_input.value = 246
	await _frames(2)

## Create through the form's OK button. Answers whether a world was made.
func _create(s: int, keep_dirty := false) -> bool:
	await _form(s)
	if not keep_dirty:
		bridge._set_dirty(false)
	var done := {"v": false}
	dlg.auto_populate_finished.connect(func(_r): done["v"] = true, CONNECT_ONE_SHOT)
	dlg.get_ok_button().pressed.emit.call_deferred()
	var ok: bool = await bridge.generation_finished
	if not ok:
		print("  create refused/failed: ", bridge.last_summary)
		dlg.hide()
		return false
	while not done["v"]:
		await get_tree().process_frame
	await _frames(6)
	_check(bridge.world_gen.get_seed() == s and bridge.world_gen.get_width() == 384, "world asked for: seed %d, %d wide" % [bridge.world_gen.get_seed(), bridge.world_gen.get_width()])
	return true

func _save(name: String) -> void:
	var g = bridge.world_gen
	_check(bool(g.project_save_with_documents(out.path_join(name), g.project_engine_built_documents()).get("ok", false)), "saved " + name)

func _open(name: String) -> void:
	bridge._set_dirty(false)
	_check(await app.open_project_busy(out.path_join(name)), "opened " + name)
	await _frames(8)

func _regen(seed_value := SEED) -> bool:
	app.open_new_world()
	await _frames(10)
	dlg.seed_input.value = seed_value
	await _frames(2)
	var r: Dictionary = dlg.generate_request()
	dlg.hide()
	bridge.generate.call_deferred(r, false)
	var ok: bool = await bridge.generation_finished
	await _frames(8)
	return ok

func _bad_import() -> bool:
	var p := out.path_join("bad.png")
	var f := FileAccess.open(p, FileAccess.WRITE)
	f.store_string("this is not a png")
	f.close()
	var r: Dictionary = dlg.generate_request()
	bridge.import_heightmap.call_deferred(p, r)
	var ok: bool = await bridge.generation_finished
	await _frames(4)
	return ok

func _ready() -> void:
	out = _arg("--out", "")
	var mode := _arg("--mode", "")
	DirAccess.make_dir_recursive_absolute(out)
	var vp := SubViewport.new()
	vp.size = Vector2i(1280, 900)
	vp.gui_embed_subwindows = true
	add_child(vp)
	app = load("res://shell/app.tscn").instantiate()
	vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(6)
	bridge = app.bridge
	dlg = app.new_world_dialog
	_check(DccSettings.gpu_enabled() == -1 and bridge.param_get("use_gpu") == false, "fresh settings: nothing stored, processor")
	if mode == "ctl_off":
		await _create(SEED)
		_d("ctl_off")
	elif mode == "ctl_on":
		await _gpu_row(true)
		await _create(SEED)
		_d("ctl_on")
	elif mode == "name":
		await _create(SEED)
		var made: String = bridge.world_gen.get_world_name()
		_check(bool(bridge.set_world_name("Eldra Vale").get("ok", false)), "renamed")
		for i in 2:
			_check(await _regen(), "regenerate")
			_check(bridge.world_gen.get_world_name() == "Eldra Vale", "same seed regenerate keeps the typed name: %s" % bridge.world_gen.get_world_name())
		_save("named.ctl")
		await _create(SEED + 3)
		_check(bridge.world_gen.get_world_name() != "Eldra Vale", "a New World does not take it: %s" % bridge.world_gen.get_world_name())
		await _open("named.ctl")
		_check(await _regen(), "regenerate after reopen")
		_check(bridge.world_gen.get_world_name() == "Eldra Vale", "kept after reopen and regenerate (generated was %s)" % made)
	elif mode == "main":
		await _main()
	print("RESULT vgpu %s fail=%d" % [mode, fails])
	get_tree().quit(1 if fails > 0 else 0)

func _main() -> void:
	await _gpu_row(true)
	await _create(SEED)
	_d("gpu_made")
	_save("gpu.ctl")
	await _gpu_row(false)
	await _create(SEED + 1)

	# 1. preference off, GPU project open, New World
	await _open("gpu.ctl")
	_check(bridge.param_get("use_gpu") == true and _row_checked(), "opened GPU project: live on, row checked, pref %d" % DccSettings.gpu_enabled())
	await _form(SEED)
	print("  notice over a GPU project, pref off: '%s'" % (dlg.rules_notice_label.text if dlg.rules_notice_label.visible else ""))
	dlg.hide()
	await _create(SEED)
	_d("off_after_gpu_open")
	print("  status hint: '%s'" % (app.rules_restored_note() if app.has_method("rules_restored_note") else "?"))

	# 2. regenerate of the opened project keeps its path
	await _open("gpu.ctl")
	_check(await _regen(), "regenerate ran")
	_d("regen_gpu_project")

	# 3. failed run
	await _open("gpu.ctl")
	_check(not await _bad_import(), "the bad import fails")
	_check(bridge.param_get("use_gpu") == true and bridge.last_new_world_restored.is_empty(), "failed run: the project's path is back")
	_d("after_failed_import_gpu")
	await _regen()
	_d("regen_after_failed_import_gpu")

	# 4. another seed from WORLD > Generate
	await _open("gpu.ctl")
	await _regen(SEED + 7)
	_check(bridge.param_get("use_gpu") == false, "another seed is another world: the user's path")

	# 5. toggle off and on over the opened GPU project: the stored preference ends ON
	await _open("gpu.ctl")
	await _gpu_row(false)
	await _gpu_row(true)
	await _create(SEED)
	_d("toggled_twice_pref_on")

	# Reverse: a processor project, preference on
	await _gpu_row(false)
	await _create(SEED)
	_save("cpu.ctl")
	_d("cpu_made")
	await _gpu_row(true)
	await _open("cpu.ctl")
	_check(bridge.param_get("use_gpu") == false, "opened processor project keeps its path")
	await _create(SEED)
	_d("on_after_cpu_open")
	await _open("cpu.ctl")
	await _regen()
	_d("regen_cpu_project")
	await _open("cpu.ctl")
	_check(not await _bad_import(), "the bad import fails")
	_check(bridge.param_get("use_gpu") == false, "failed run over a processor project: stays off")

	# cancel: unsaved work, Create, Cancel on the card
	await _open("cpu.ctl")
	await _form(SEED)
	bridge._set_dirty(true)
	var before: int = bridge.world_epoch
	dlg.get_ok_button().pressed.emit()
	await _frames(20)
	var cancel: Button = null
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.to_lower() == "cancel":
			cancel = b
	_check(cancel != null and bridge.world_epoch == before, "the unsaved card is up, nothing generated")
	if cancel != null:
		cancel.pressed.emit()
	await _frames(20)
	_check(not bridge.generating and bridge.world_epoch == before and bridge.param_get("use_gpu") == false, "cancel: no world, the project's path untouched")
	dlg.hide()
	bridge._set_dirty(false)

	# refusal over the video memory limit: only the path the run would use is asked
	_check(bridge.gpu_set_vram_fallback("fail_with_error"), "limit set to refuse")
	bridge.gpu_set_vram_budget_gb(0.001)
	await _open("cpu.ctl")
	_check(not await _create(SEED), "pref on, processor project open: New World is refused (it would use the GPU)")
	_check(bridge.param_get("use_gpu") == false, "refused run: the project's path untouched")
	_check(await _regen(), "the processor project itself generates under the limit")
	await _gpu_row(true) if not _row_checked() else await _frames(1)
	await _gpu_row(false)
	await _open("gpu.ctl")
	_check(await _create(SEED), "pref off, GPU project open: New World runs (processor)")
	_d("off_under_limit")
	await _open("gpu.ctl")
	_check(not await _regen(), "the GPU project's own regenerate is refused")
	_check(bridge.param_get("use_gpu") == true, "and keeps its path")
	bridge.gpu_set_vram_budget_gb(16.0)
	bridge.gpu_set_vram_fallback("cpu_tile_pass")

	# reset keeps the preference
	await _gpu_row(true) if not _row_checked() else await _frames(1)
	bridge.reset_params()
	_check(bridge.param_get("use_gpu") == false, "reset: pref is off here, stays off")
	await _gpu_row(true)
	bridge.reset_params()
	_check(bridge.param_get("use_gpu") == true, "reset: pref on stays on")
