extends "res://_newworld_rules_probe.gd"
## Batch D round 2 (2026-12-27): the Lake water balance box over an older project, beyond what the parent probe asks.
## Protects: unticked, the rules notice does not promise the balance on, the choice survives the form being rebuilt
## (MS-1's capture and restore), Create makes the world without it and the status hint does not name it as changed.
##   --path . --resolution 1600x900 _d2_newworld_probe.tscn -- --vp 1280x900


func _ready() -> void:
	_tag = "d2nw"
	_grid = 160
	var parts: PackedStringArray = _arg("--vp", "1280x900").split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(parts[0]), int(parts[1]))
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.6).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(6)
	bridge = app.bridge
	dlg = app.new_world_dialog
	_check(await _open_fixture(ProjectSettings.globalize_path(FIXTURE)), "the older archive opens")
	_check(await _open_new_world(), "New World opens")
	_check(_notice().contains("Lake water balance on"), "before: the notice says Create turns the balance on")
	dlg.lake_balance_check.button_pressed = false
	await _frames(4)
	_check(not _notice().contains("Lake water balance"), "unticked: the notice no longer promises it: '%s'" % _notice())
	var bag: Dictionary = dlg.represent_capture()
	dlg.hide()
	await _frames(6)
	_check(await _open_new_world(), "New World opens again")
	_check(dlg.lake_balance_check.button_pressed, "a cancelled choice is forgotten: the box shows what Create will use (on)")
	dlg.represent_restore(bag)
	await _frames(10)
	_check(not dlg.lake_balance_check.button_pressed, "a rebuilt form keeps the unticked box")
	await _create()
	_expect(["lake_balance"], false, "created with the box unticked")
	_expect(["rough_routing"], true, "created with the box unticked")
	_check(not ("lake_balance" in bridge.last_new_world_restored), "the bridge does not report it put back (%s)" % str(bridge.last_new_world_restored))
	_check(_hint().contains("made with the current generation rules") and not _hint().contains("Lake water balance"), "the hint: '%s'" % _hint())
	_log("RESULT %s fail=%d checks=%d" % [_tag, _fail, _checks])
	get_tree().quit(1 if _fail else 0)
