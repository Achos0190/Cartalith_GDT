extends RefCounted
## The owner's case on the joined tree (`refactor-r1.5-merge13-2026-12-24/README.md`), through the real shell and real input:
## seed 51203, 12 000 km, Whole world, Classic, 2 048 x 1 024, made by File > New world; made an OLD project (the borders'
## rule 0, a label and a pin of the user's own); saved, opened, Ctrl+R; the question asks; with the borders' box ticked
## (the first run) the province borders are curved lines and the user's marks are still there. The second run is an attack:
## the same old project again, every box unticked but the borders' own, and nothing else moves (the parameter list differs
## from before only in the borders' rule).
##   python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/owner_case13.gd --dll DLL --out DIR \
##       --root ROOT --timeout 1500 --fresh      (OC_OUT = a scratch folder)

var _fails := 0
var app: Node
var bridge
var _out := ""


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _click(ctx, c: Control) -> void:
	await DriveCtx.click(ctx, DriveCtx.rect_of(c).get_center())
	await ctx.wait(0.5)


func _boxes() -> Dictionary:
	var out := {}
	for c in app.get_tree().root.find_children("Rule_*", "CheckBox", true, false):
		if c.is_visible_in_tree() and not c.get_window().is_queued_for_deletion():
			out[String(c.name).trim_prefix("Rule_")] = c
	return out


func _answer() -> Button:
	for b in app.get_tree().root.find_children("*", "Button", true, false):
		if String(b.get_meta(DccWidgets.MODAL_KIND_META, "")) in ["safe", "destructive_filled"] and b.is_visible_in_tree() and not String(b.name).begins_with("Rules"):
			return b
	return null


func _named(n: String) -> Button:
	for b in app.get_tree().root.find_children(n, "Button", true, false):
		if b.is_visible_in_tree():
			return b
	return null


func _ran(ctx) -> bool:
	var t0 := Time.get_ticks_msec()
	while not bridge.generating and Time.get_ticks_msec() - t0 < 8000:
		await ctx.wait(0.05)
	if not bridge.generating:
		return false
	while bridge.generating:
		await ctx.wait(0.3)
	await ctx.wait(3.0)
	return true


func _ctrl_r(ctx) -> Dictionary:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = KEY_R
		ev.physical_keycode = KEY_R
		ev.ctrl_pressed = true
		ev.pressed = pressed
		Input.parse_input_event(ev)
		await ctx.wait(0.1)
	await ctx.wait(1.2)
	return _boxes()


func _open(ctx, path: String) -> bool:
	var ok: bool = await app.open_project_busy(path)
	await ctx.wait(2.0)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	var card := app.get_node_or_null("BankSitesOffer") as Control
	if card != null:
		ctx.log("  (the card at opening is shown: 'Keep as it is')")
		await _click(ctx, card.find_child("BankSitesOfferNo", true, false))
		await ctx.wait(1.0)
	return ok


func _marks() -> String:
	var rows = bridge.label_manager_rows()
	return "pins %d, label %s" % [bridge.poi_list().size(), str(str(rows).contains("OwnLabel13"))]


func _diff(a: Dictionary, b: Dictionary) -> Array:
	var d := []
	for k in a:
		if str(a[k]) != str(b.get(k)):
			d.append("%s: %s -> %s" % [k, str(a[k]), str(b.get(k))])
	for k in b:
		if not a.has(k):
			d.append("%s: (absent) -> %s" % [k, str(b[k])])
	return d


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = OS.get_environment("OC_OUT")
	DirAccess.make_dir_recursive_absolute(_out)
	var cont: Array = DriveCtx.dump_ui(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont[0]["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(0.8)
	var phase := OS.get_environment("OC_PHASE")
	var old := _out.path_join("old_stripped.zip")
	if phase != "ask":
		await _make(ctx)
		return
	var snap_old: Dictionary = {}
	# Run 1: the owner's own: opened, Ctrl+R, everything ticked.
	_check(ctx, "it opens", await _open(ctx, old))
	snap_old = bridge.param_snapshot()
	var m0 := _marks()
	var boxes := await _ctrl_r(ctx)
	_check(ctx, "Ctrl+R asks (it is not a silent run by the old rules)", boxes.size() > 0 and not bridge.generating, str(boxes.keys()))
	_check(ctx, "the borders' box is among them, ticked", boxes.has("borders") and boxes["borders"].button_pressed, str(boxes.keys()))
	await ctx.capture("oc_question")
	_check(ctx, "the answer runs it", await _click_answer_and_run(ctx))
	_check(ctx, "run 1: borders follow the land (friction 0.6)", absf(float(bridge.param_get("civ.border_friction")) - 0.6) < 1e-6)
	_check(ctx, "run 1: province borders are curved lines (%d), no straight raster line" % bridge.province_lines().size(), bridge.province_lines().size() > 0 and bridge.province_boundary_texture() == null)
	_check(ctx, "run 1: his marks are kept (%s, was %s)" % [_marks(), m0], _marks() == m0 and m0.contains("true"))
	app.viewport.set_layer_visible("provinces", true)
	app.viewport.set_layer_visible("territory", true)
	app.viewport.reset_view()
	await ctx.wait(1.5)
	await ctx.capture("oc_run1")
	# Run 2: an attack, on the same old project again: only the borders' box ticked.
	_check(ctx, "the old project opens again", await _open(ctx, old))
	var before: Dictionary = bridge.param_snapshot()
	_check(ctx, "opened again, the rules are what the first opening held", _diff(snap_old, before).is_empty(), str(_diff(snap_old, before)))
	boxes = await _ctrl_r(ctx)
	await _click(ctx, _named("RulesNone"))
	await _click(ctx, boxes["borders"])
	var ticked := []
	for k in boxes:
		if boxes[k].button_pressed:
			ticked.append(k)
	_check(ctx, "only the borders' box is ticked", ticked == ["borders"], str(ticked))
	_check(ctx, "the answer runs it", await _click_answer_and_run(ctx))
	var after: Dictionary = bridge.param_snapshot()
	var dif := _diff(before, after)
	ctx.log("  parameters that moved: %s" % str(dif))
	var only_borders := true
	for line in dif:
		if not String(line).begins_with("civ.border_friction"):
			only_borders = false
	_check(ctx, "run 2: nothing but the borders' rule moved", dif.size() >= 1 and only_borders, str(dif))
	_check(ctx, "run 2: curved borders, and his marks kept", bridge.province_lines().size() > 0 and bridge.province_boundary_texture() == null and _marks() == m0, "%d lines, %s" % [bridge.province_lines().size(), _marks()])
	var boxes2 := await _ctrl_r(ctx)
	_check(ctx, "the question comes again for what was left unticked (the land, the towns...)", boxes2.size() > 0 and not boxes2.has("borders"), str(boxes2.keys()))
	ctx.log("done owner case, %d failed" % _fails)


func _click_answer_and_run(ctx) -> bool:
	var b := _answer()
	if b == null:
		return false
	DriveCtx.click(ctx, DriveCtx.rect_of(b).get_center())
	return await _ran(ctx)


## Phase `make`: the owner's world by File > New world, made an old-project candidate, saved as `old.zip`. A python step then drops the rules
## the app wrote (`strip.py ... civ.border_friction rules_set_by_hand`), which is what a file from before 2026-11-22 lacks.
func _make(ctx) -> void:
	# File > New world, as a person does: the form's own controls, then Create.
	var d = app.new_world_dialog
	app.menus._on_file(10)
	await ctx.wait(1.0)
	d.seed_input.value = 51203.0
	d.extent_input.select(1)
	d._on_extent_selected(1)
	d.width_input.value = 12000.0
	d.resolution_input.select(2)
	d._on_resolution_selected(2)
	await ctx.wait(0.3)
	var req: Dictionary = d.request()
	ctx.log("  form: seed %s km %s grid %sx%s archetype '%s' world %s" % [str(req["seed"]), str(req["width_km"]), str(req["grid_w"]), str(req["grid_h"]), str(req["archetype"]), str(bridge.param_get("world"))])
	var done := [false]
	d.auto_populate_finished.connect(func(_r): done[0] = true, CONNECT_ONE_SHOT)
	d.get_ok_button().pressed.emit()
	await _ran(ctx)
	var t0 := Time.get_ticks_msec()
	while not done[0] and Time.get_ticks_msec() - t0 < 400000:
		await ctx.wait(0.3)
	d.hide()
	await ctx.wait(1.0)
	_check(ctx, "the owner's world: 2048 x 1024, whole world, 12 000 km, friction 0.6 as New world makes it", bridge.grid_size() == Vector2i(2048, 1024) and bridge.param_get("world") == true and absf(bridge.last_width_km - 12000.0) < 1.0 and absf(float(bridge.param_get("civ.border_friction")) - 0.6) < 1e-6, str(bridge.grid_size()))
	# Make it an old project: the rule at 0, recomputed (what a file from before 2026-11-22 holds), the user's own marks.
	bridge.param_set("civ.border_friction", 0.0)
	bridge.civ_recompute()
	await ctx.wait(3.0)
	_check(ctx, "old: friction 0 draws the straight raster line, no curved lines", bridge.province_lines().is_empty() and bridge.province_boundary_texture() != null)
	bridge.label_create(1024.0, 512.0, "OwnLabel13")
	bridge.poi_add_free(1000.0, 500.0, "other", "OwnPin13", "OwnPin13")
	ctx.log("  marks made: %s" % _marks())
	var old := _out.path_join("old.zip")
	_check(ctx, "the old project is saved", bridge.save_project(old))
	ctx.log("done make, %d failed" % _fails)
