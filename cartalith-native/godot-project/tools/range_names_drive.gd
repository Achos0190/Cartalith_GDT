extends "res://tools/follow_labels_drive.gd"
## Ruling JI (2026-12-07): major mountain ranges carry a generated name in their culture's style, laid along their spine
## (`cartalith_civ::labels::range_features`, `WorldGen.follow_label_lines` kind "range", `map_overlay.gd::_lay_follow_line`),
## behind `labels_follow_lines`, and the Label tool renames and hides one like a lake's or a river's name. Real input only,
## on the owner's route (New World with its defaults, CIVIL's landmark pass, CARTO, the Label tool; the helpers of
## settlement_names_drive.gd / river_names_drive.gd / follow_labels_drive.gd, which this extends), one phase per launch:
##   phase "edit"   (FL_PHASE unset): a RANGES line (every range row: name, anchor, line length in cells); then at x1, x4
##                  and x16 of the fit, pinched about a range name laid along its line, a CENSUS line per zoom (the
##                  parent's checks: turn limit, no glyph on a drawn label or on a pin) and a frame; a laid range name is
##                  clicked with the Label tool (F1 selected, no New label), renamed (F2, still laid along its line),
##                  Edit > Undo (F3), renamed again (F4), hidden (F5, not drawn), Edit > Undo (F6), File > Save project.
##   phase "reopen" (same --root): the rename is the row's (G1) and is laid along its line when the view is pinched back (G2).
## FAIL lines (the launcher exits 1): no range row at all; a range name that does not read as one of the `Mountains`
## section's templates; a range row that is not a landmark-class generated row; no range name laid along its line at any
## zoom; the parent's census checks; any F/G check.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/range_names_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env SN_SHOTS, FL_PHASE)

const RANGE_NAME := "Thornspine"
const RJ_STATE := "user://rj_drive_state.json"

var _laid_ranges := 0


## The parent's census, then how many laid names at this zoom are ranges.
func _census_ranges(z: int) -> void:
	_census_lines(z)
	var n := 0
	for d in _line_names():
		if d["kind"] == "range":
			n += 1
			_log("   range '%s' laid, %d glyphs" % [d["text"], d["boxes"].size()])
	_laid_ranges += n
	_log("CENSUS-RANGE %s x%d ranges_laid_in_view=%d" % [_form, z, n])


func _range_edit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	var lr: Dictionary = await _bridge.landmark_run()
	_log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await _ctx.wait(1.0)
	var t0 := Time.get_ticks_msec()
	_carto._regenerate_labels()
	_log("labelling pass from CARTO took %d ms" % (Time.get_ticks_msec() - t0))
	await _ctx.wait(1.0)
	var ranges := 0
	var bad_name := 0
	var not_landmark := 0
	var ridges := 0
	for k in _ov._follow_lines:
		var fl: Dictionary = _ov._follow_lines[k]
		if String(fl["kind"]) == "ridge":
			ridges += 1
		if String(fl["kind"]) != "range":
			continue
		ranges += 1
		var row: Dictionary = _bridge.auto_label_get(k)
		var t := String(row.get("text", ""))
		## The `Mountains` section's templates: "The {name} Range", "The {name} Mountains", "{name} Heights".
		var ok := (t.begins_with("The ") and (t.ends_with(" Range") or t.ends_with(" Mountains"))) or t.ends_with(" Heights")
		if not ok:
			bad_name += 1
		if String(row.get("class", "")) != "landmark":
			not_landmark += 1
		_log("RANGE '%s' at (%.1f, %.1f), %d line points" % [t, float(fl["ax"]), float(fl["ay"]), (fl["points"] as PackedVector2Array).size()])
	_log("RANGES %s: %d range rows, %d ridge rows with a crest line" % [_form, ranges, ridges])
	_check("setup: the world has at least one major range with a line", ranges > 0, "%d" % ranges)
	_check("every range name reads as a Mountains template", bad_name == 0, "%d" % bad_name)
	_check("every range row is a generated landmark-class row (Label tool reachable)", not_landmark == 0, "%d" % not_landmark)
	await _reach_label_tool()
	var fit: float = _app.viewport.zoom()
	var gs: Vector2i = _bridge.grid_size()
	var pivot := await _laid_cell(fit, 4.0, Vector2(gs) * 0.5, "range")
	if pivot == Vector2.INF:
		pivot = await _laid_cell(fit, 1.0, Vector2(gs) * 0.5, "range")
	if pivot == Vector2.INF:
		pivot = Vector2(gs) * 0.5
	for z in [1, 4, 16]:
		## About a range name this zoom lays, where there is one (the name is long: x16 about the x4 pivot can miss it).
		var at := await _laid_cell(fit, float(z), pivot, "range")
		await _zoom_to(float(z), fit, at if at != Vector2.INF else pivot)
		_census_ranges(z)
		await _shot("3%d_x%d_range" % [z, z])
	_check("a range name is laid along its line at some zoom", _laid_ranges > 0, "%d" % _laid_ranges)
	# The Label tool over a laid range name.
	var pick := {}
	var z := 0.0
	for target in [4.0, 1.0, 16.0]:
		var cell := await _laid_cell(fit, target, pivot, "range")
		if cell == Vector2.INF:
			continue
		await _zoom_to(target, fit, cell)
		pick = _pick_line("range")
		if not pick.is_empty():
			z = target
			pivot = cell
			break
	_check("setup: a range name laid along its line is drawn in the reachable map", not pick.is_empty())
	if pick.is_empty():
		return
	await _shot("50_x%d_range_name" % int(z))
	var key := String(pick["key"])
	var orig := String(pick["text"])
	var n_labels0: int = _bridge.label_list().size()
	await _select(pick)
	_check("F1 a click on a laid range name's glyph selects it", _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	_check("F1b ... and no New label was started", _bridge.label_list().size() == n_labels0 and _label_prompt() == "", _label_prompt())
	await _rename_to(key, RANGE_NAME)
	_check("F2 typing renames it", String(_bridge.auto_label_get(key).get("text", "")) == RANGE_NAME, String(_bridge.auto_label_get(key).get("text", "")))
	_check("F2b ... still laid along its line with the new name", String((await _drawn_line(key)).get("text", "")) == RANGE_NAME, str((await _drawn_line(key)).get("text", "-")))
	await _shot("51_renamed")
	await _undo("F3")
	await _frames(6)
	await _shot("51b_rename_undone")
	_check("F3 undo puts the generated name back, laid along its line", String((await _drawn_line(key)).get("text", "")) == orig, str((await _drawn_line(key)).get("text", "-")))
	var again := await _drawn_line(key)
	if not again.is_empty():
		await _select(again)
	await _rename_to(key, RANGE_NAME)
	_check("F4 renamed again", String((await _drawn_line(key)).get("text", "")) == RANGE_NAME)
	var hb := await _hide_button()
	_check("F5a the form's Hide button is on screen", hb != null)
	if hb != null:
		await _tap(DriveCtx.rect_of(hb).get_center())
		await _ctx.wait(0.5)
		if _form == "phone":
			await _sheet_to("peek")
		_check("F5 Hide hides it", bool(_bridge.auto_label_get(key).get("hidden", false)))
		_check("F5b ... and it is not drawn", (await _drawn_line(key)).is_empty())
		await _shot("52_hidden")
		await _undo("F6")
		_check("F6 undo shows it again, laid along its line, renamed", String((await _drawn_line(key)).get("text", "")) == RANGE_NAME, str((await _drawn_line(key)).get("text", "-")))
	await _shot("53_hide_undone")
	var path := await _save_project()
	var f := FileAccess.open(RJ_STATE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"key": key, "path": path, "cx": pivot.x, "cy": pivot.y, "z": z}))
	f.close()


func _range_reopen_leg() -> void:
	var f := FileAccess.open(RJ_STATE, FileAccess.READ)
	_check("setup: the edit phase left its state", f != null)
	if f == null:
		return
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	await _reopen(st)
	var key := String(st["key"])
	## What the reopened world holds, for a reader of a G1 failure: the switch, the labelling run, the range rows.
	var t_end := Time.get_ticks_msec() + 60000
	while Time.get_ticks_msec() < t_end and _bridge.follow_label_lines().is_empty():
		await _ctx.wait(1.0)
	_log("follow lines after %d ms" % (60000 - (t_end - Time.get_ticks_msec())))
	var kinds := {}
	for r: Dictionary in _bridge.follow_label_lines():
		kinds[String(r["kind"])] = int(kinds.get(String(r["kind"]), 0)) + 1
	var rows: Array = _bridge.auto_label_list()
	var ranges: Array = []
	for r: Dictionary in rows:
		if String(r.get("key", "")).contains(" Range|") or String(r.get("key", "")).contains(" Mountains|") or String(r.get("key", "")).contains(" Heights|"):
			ranges.append(String(r["key"]))
	_log("REOPENED switch %s, %d generated rows, lines %s, range keys %s, wanted %s" % [str(_bridge.param_get("labels_follow_lines")),
		rows.size(), str(kinds), str(ranges), key])
	_check("G1 the renamed range's row has the new name", String(_bridge.auto_label_get(key).get("text", "")) == RANGE_NAME, str(_bridge.auto_label_get(key)))
	var fit: float = _app.viewport.zoom()
	await _zoom_to(float(st["z"]), fit, Vector2(float(st["cx"]), float(st["cy"])))
	var d := await _drawn_line(key)
	_check("G2 ... and it is laid along its line with it", String(d.get("text", "")) == RANGE_NAME, str(_line_names().map(func(x): return x["text"])))
	await _shot("60_reopened_x%d" % int(st["z"]))


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("SN_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	var phase := OS.get_environment("FL_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	match phase:
		"reopen": await _range_reopen_leg()
		_: await _range_edit_leg()
	_log("range names drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
