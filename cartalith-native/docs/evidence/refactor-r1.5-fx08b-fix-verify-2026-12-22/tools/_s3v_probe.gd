extends "res://_regenflow_probe.gd"
## Independent check of `r1.5-fx08b` on the merged tree (`refactor-r1.5-shell3-verify-2026-12-22`). The builder's harness (its
## presses, card reader and save reader) with legs of the checker's own: one of every kind of user data, then every route that
## starts a run, every way to go away from a failed one, and the two other branches on the lists FX-08b changes.
## usage: as `_regenflow_probe.gd`, `--legs routes,failmany,heldsave,assist,existwait,colours,framing,older,dials,leave`.
## Prints `FLOW ok|FAIL`, and `NOTE` lines that are facts, not checks. Must never write outside `--out`.

const Build := preload("res://_s3v_build.gd")

func _note(t: Variant) -> void:
	print("NOTE ", str(t).left(9000))

func _full(params := {}) -> void:
	params["world"] = true
	await _new_world(params, 128)
	var g = bridge.world_gen
	DirAccess.make_dir_recursive_absolute(_out.path_join("vault"))
	Build.new().build_all(g, _out.path_join("vault"), _arg("--fixtures").path_join("cartalith-assets/tests/fixtures/reference_pack.zip"))
	for q in [["label", int(g.vault_label_entity_id(0).get("entity_id", 0))], ["icon", int(g.vault_icon_entity_id(0).get("entity_id", 0))], ["poi", int(g.poi_list()[0]["id"])]]:
		_check("premise: a note on a " + q[0], bool(g.vault_attach(q[0], q[1], q[0] + " note", "History.md", "").get("ok", false)))
	var csv: String = String(g.ns_builtin_csv("desert")).replace("desert", "Mine").replace("Desert", "Mine")
	var r: Dictionary = g.ns_parse(csv, true)
	_check("premise: a name style of its own", bool(r.get("ok", false)) and g.ns_assign_faction(2, String(r.get("key"))) != null)
	var t: Array = g.get_settlements()
	var a := Vector2(float(t[0]["x"]), float(t[0]["y"]))
	app.toggle_bookmark({"kind": "settlement", "id": 3})
	GlobalTools.recall_measurement(app, "distance", PackedVector2Array([a, a + Vector2(10, 0)]))
	app.right_dock_ctrl._measure_mode = "distance"
	app.right_dock_ctrl._on_measure_save()
	app.arm_tool("inspect")
	app.journey_planner_view._restore_from_engine()
	bridge.world_loaded.emit()
	await _frames(20)
	_note(["kinds held", bridge.regenerate_plan()["kept"].size(), bridge.regenerate_plan()["kept"].map(func(q): return q["kind"]), "lost", bridge.regenerate_plan()["lost"]])

func _names(rows: Array) -> Array:
	return rows.map(func(r): return "%s#%s %s: %s" % [r["kind"], r.get("id", ""), r.get("name", ""), r["reason"]])

func _open_cards() -> Array:
	return _vp.find_children("*", "AcceptDialog", true, false).filter(func(d): return d.visible and not d.is_queued_for_deletion()).map(func(d): return d.title)

## Every route that makes the open world again, over the fullest world: nothing asked, the project the same byte for byte.
func routes() -> void:
	await _full()
	# Once first: the build leaves names a labelling run settles.
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var base := _save("routes_0")
	var town := _bookmarked()
	var go := {
		"File menu": func(): app.menus._on_world(DccMenus.ID_WORLD_RUN_PIPELINE),
		"run pipeline": func(): app._run_pipeline(),
		"Ctrl+R": func():
			for down in [true, false]:
				var e := InputEventKey.new()
				e.keycode = KEY_R
				e.physical_keycode = KEY_R
				e.ctrl_pressed = true
				e.pressed = down
				_vp.push_input(e, true),
		"a dial let go": func(): ww._on_float_row_released("climate.ocean", false, 5),
		"a switch": func():
			var v = bridge.param_get("civ.city_states")
			ww._on_bool_row_changed(v, "civ.city_states", 8),
	}
	for n in go:
		var epoch := bridge.world_epoch
		go[n].call()
		await _frames(3)
		if n == "Ctrl+R" and bridge.world_epoch == epoch and not bridge.generating:
			_note("Ctrl+R did not start a run on " + _form)
			continue
		_check(n + ": nothing is asked", _open_cards().is_empty(), _open_cards())
		await _idle()
		_check(n + ": one run, that kept", bridge.world_epoch == epoch + 1 and bridge.last_run_kept, [bridge.world_epoch - epoch, bridge.last_run_kept])
		var d := _differ(base, _save("routes_1"))
		_check(n + ": the project is the same", d.is_empty(), d)
		_check(n + ": the bookmark too", _bookmarked() == town and town != "", [_bookmarked(), town])
		_check(n + ": nothing waits", Cards.shown_rows(bridge.regenerate_unfitted()).is_empty(), _names(bridge.regenerate_unfitted()))

## Failures one after another at every point, attempts to leave between them, then the run that works.
func failmany() -> void:
	await _full()
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var base := _save("fail_0")
	var path := _out.path_join("fail_0.ctl")
	app.current_project_path = path
	var on_disk := FileAccess.get_sha256(path)
	for at in ["settle", "replay", "second_pass", "settle"]:
		OS.set_environment("CARTALITH_FAIL_AT", at)
		if bridge.regenerate_held():
			await _press(_button(_card("The world could not be made"), "Generate again"), "Generate again")
		else:
			await _press(await _generate_button(), "Generate world")
		await _idle()
		_check("failed at %s: told, held" % at, _card("The world could not be made") != null and bridge.regenerate_held() and not bridge.has_world, _open_cards())
	OS.set_environment("CARTALITH_FAIL_AT", "")
	_texts(_card("The world could not be made"))
	await _press(_button(_card("The world could not be made"), "Not now"), "Not now")
	# Saving, autosaving, closing and reverting while it waits.
	bridge.world_dirty = true
	app._autosave_tick()
	_check("no autosave of nothing", not FileAccess.file_exists(_out.path_join("fail_0.autosave.ctl")))
	app.save_project()
	await _frames(10)
	_check("Save writes nothing over the project", FileAccess.get_sha256(path) == on_disk, _hint())
	_note(["Save while it waits says", _hint(), _open_cards()])
	for t in _open_cards():
		_card(t).hide()
	app.close_project()
	await _frames(5)
	_check("Close project drops nothing", bridge.regenerate_held(), _open_cards())
	app.revert_to_saved()
	await _frames(5)
	_note(["Revert asks", _open_cards(), _texts(_card("Revert to last save?")) if "Revert to last save?" in _open_cards() else ""])
	if "Revert to last save?" in _open_cards():
		await _press(_button(_card("Revert to last save?"), "Revert"), "Revert")
		await _frames(20)
		_check("Revert asks for the waiting work", _open_cards().has("Open project"), _open_cards())
		if _open_cards().has("Open project"):
			await _press(_button(_card("Open project"), "Cancel"), "Cancel")
		await _idle()
	_check("still held", bridge.regenerate_held())
	app._back_exhausted()
	await _frames(5)
	_check("Back asks", _open_cards().has("Exit Cartalith"), _open_cards())
	if _open_cards().has("Exit Cartalith"):
		await _press(_button(_card("Exit Cartalith"), "Cancel"), "Cancel")
	# Another seed while it waits.
	app.new_world_dialog.seed_input.value = SEED + 1
	await _frames()
	await _press(await _generate_button(), "Generate world")
	var said := _texts(_card("Regenerate this world?"))
	_check("another seed asks, and says that the work is lost", said.contains("seed is different") and said.contains("lost if you go on"), said)
	await _press(_button(_card("Regenerate this world?"), "Cancel"), "Cancel")
	app.new_world_dialog.seed_input.value = SEED
	await _frames()
	_check("still held after Cancel", bridge.regenerate_held())
	await _press(await _generate_button(), "Generate world")
	await _idle()
	_check("it is back", bridge.has_world and not bridge.regenerate_held(), _open_cards())
	var d := _differ(base, _save("fail_1"))
	_check("after four failures the project is the same", d.is_empty(), d)
	_check("it can be saved and counts as unsaved before", app.current_project_path == path)

## After a failure the user goes on to another project; nothing of the lost work may turn up in it. Then the same with a new world.
func leave() -> void:
	await _new_world({}, 164)
	bridge.world_gen.label_create(20.5, 20.0, "Clean label")
	var clean := _save("clean")
	await _full()
	OS.set_environment("CARTALITH_FAIL_AT", "settle")
	await _press(await _generate_button(), "Generate world")
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	await _press(_button(_card("The world could not be made"), "Not now"), "Not now")
	var done := [null]
	var open := func(): done[0] = await app.open_recent_project(_out.path_join("clean.ctl"))
	open.call()
	await _frames(20)
	_check("a recent project asks first", _open_cards().has("Open project"), _open_cards())
	await _press(_button(_card("Open project"), "Lose it and open"), "Lose it and open")
	await _idle()
	await _frames(30)
	_check("it is open, nothing waits any more", done[0] == true and bridge.has_world and not bridge.regenerate_held(), [done, _hint()])
	# `vault.json`: the vault stays connected for the session, so a save names it; no link of the other's may be in it.
	var co := _save("clean_open")
	_check("and is the clean one", _differ(clean, co).filter(func(k): return k != "vault.json").is_empty() and bridge.world_gen.vault_all_links().is_empty(), _differ(clean, co))
	_check("the plan is not held", not bridge.regenerate_plan().has("held") and bool(bridge.regenerate_plan()["ok"]), bridge.regenerate_plan())
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var d := _differ(clean, _save("clean_again")).filter(func(k): return k != "vault.json")
	_check("made again it has nothing of the other's", d.is_empty(), d)
	_check("no bookmark or measurement of the other's", app.context_bookmarks.is_empty() and app.right_dock_ctrl._saved_measurements.is_empty(), [app.context_bookmarks, app.right_dock_ctrl._saved_measurements.size()])

## "Center landmasses", "Later", saved twice, reopened, made again; against the same made again at once.
func heldsave() -> void:
	await _full()
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var before := _save("held_0")
	var town := _bookmarked()
	var notes := func() -> Array:
		var g = bridge.world_gen
		return [g.vault_links_for("label", int(g.vault_label_entity_id(0).get("entity_id", 0))).size(), g.vault_links_for("icon", int(g.vault_icon_entity_id(0).get("entity_id", 0))).size(), g.vault_links_for("poi", int(g.poi_list()[0]["id"])).size()]
	_check("premise: the notes open", notes.call() == [1, 1, 1], notes.call())
	var turned := [0]
	bridge.world_turned.connect(func(o): turned[0] += o)
	app._center_landmasses()
	await _frames(5)
	await _press(_button(_card("Center landmasses"), "Center the map"), "Center the map")
	await _idle()
	_check("it turned", turned[0] != 0, turned)
	_texts(_card("The map is centered"))
	await _press(_button(_card("The map is centered"), "Later"), "Later")
	_check("the notes open after the turn", notes.call() == [1, 1, 1], notes.call())
	var a := _save("held_a")
	var b := _save("held_b")
	_check("two saves while held are the same", _differ(a, b).is_empty(), _differ(a, b))
	# Pressed again while the layer is held.
	app._center_landmasses()
	await _frames(5)
	await _press(_button(_card("Center landmasses"), "Center the map"), "Center the map")
	await _idle()
	_note(["pressed again while held", turned, _open_cards(), _hint()])
	_check("pressed again: the same", _differ(a, _save("held_c")).is_empty(), _differ(a, _save("held_c")))
	for t in _open_cards():
		_card(t).hide()
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var live := _save("held_live")
	_check("the settlements are back", bridge.settlements().size() == before_towns(before), [bridge.settlements().size(), before_towns(before)])
	_check("the bookmark names its town", _bookmarked() == town, [_bookmarked(), town])
	_check("reopen the second save", await app.open_project_busy(_out.path_join("held_b.ctl")))
	await _idle()
	_check("held after the open", bridge.settlements().is_empty())
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var again := _save("held_again")
	_check("reopened and made again it is the live one", _differ(live, again).is_empty(), _differ(live, again))
	_check("the bookmark after the open names its town", _bookmarked() == town, [_bookmarked(), town])
	_check("the notes open", notes.call() == [1, 1, 1], notes.call())
	_check("name styles kept", live.get("entities/name_styles.json") == before.get("entities/name_styles.json"), [live.has("entities/name_styles.json"), before.has("entities/name_styles.json")])

func before_towns(d: Dictionary) -> int:
	return (JSON.parse_string((d["entities/settlements.json"] as PackedByteArray).get_string_from_utf8())["settlements"] as Array).size()

## The assistant's "Apply and regenerate", with its card drawn by the panel itself.
func assist() -> void:
	await _full()
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var base := _save("assist_0")
	_reach("before Apply")
	var win = app.assistant_window
	DccSettings.set_llm_value("regen_on_apply", true)
	win.open()
	await _frames(20)
	var old = bridge.param_get("peak_m")
	var info := {"summary": "Higher peaks", "valid": [{"key": "peak_m", "label": "Peak", "old": old, "new": 5200.0, "unit": "m", "regen": "generate"}], "rejected": [], "cost": PackedStringArray()}
	win._on_proposal(info)
	await _frames(20)
	var card: Dictionary = win.cards.back()
	_note(["the card reads", _all(card["box"]), "blocked:", win._apply_blocked(), "button", (card["apply"] as Button).text, "disabled", (card["apply"] as Button).disabled])
	if win._apply_blocked() != "" or (card["apply"] as Button).disabled:
		_check("the assistant's Apply can be pressed", false, win._apply_blocked())
		return
	var epoch := bridge.world_epoch
	(card["apply"] as Button).pressed.emit()
	await _frames(3)
	_check("Apply and regenerate asks nothing when nothing is lost", not _open_cards().has("Regenerate this world?"), _open_cards())
	await _idle()
	_check("it ran and kept", bridge.world_epoch == epoch + 1 and bridge.last_run_kept, [bridge.world_epoch - epoch, card["reason"].text])
	_note(["after Apply", card["reason"].text, _hint(), _open_cards(), _names(Cards.shown_rows(bridge.regenerate_unfitted()))])
	_reach("after Apply")
	var d := _differ(base, _save("assist_1"))
	_note(["members that moved with the dial", d])
	_check("the user's own members did not move", not d.any(func(k): return k in ["annotations/labels.json", "annotations/icons.json", "annotations/pois.json", "vault.json", "drafts/sculpt.json", "drafts/paint.json", "appearance_paint.json", "entities/name_styles.json", "annotations/bookmarks.json"]), d)
	for t in _open_cards():
		if t == "Waiting list":
			_card(t).hide()
	var ub = card.get("undo_regen")
	_note(["Undo and regenerate", ub != null, ub.disabled if ub != null else null, ub.tooltip_text if ub != null else ""])
	if ub != null and not ub.disabled:
		epoch = bridge.world_epoch
		ub.pressed.emit()
		await _frames(3)
		await _idle()
		_note(["after Undo and regenerate", card["reason"].text])
		_check("Undo and regenerate ran and kept", bridge.world_epoch == epoch + 1 and bridge.last_run_kept, bridge.world_epoch - epoch)
		_reach("after Undo and regenerate")
		_note(["still listed", _names(bridge.regenerate_unfitted())])
		d = _differ(base, _save("assist_2"))
		_check("and the project is the one before Apply", d.is_empty(), d)
	# With something that cannot be made again: the question.
	bridge.world_gen.erode_op({"droplets": 50})
	win._on_proposal(info)
	await _frames(20)
	card = win.cards.back()
	epoch = bridge.world_epoch
	(card["apply"] as Button).pressed.emit()
	await _frames(10)
	_check("with an erosion pass it asks", _open_cards().has("Regenerate this world?"), _open_cards())
	if _open_cards().has("Regenerate this world?"):
		_texts(_card("Regenerate this world?"))
		await _press(_button(_card("Regenerate this world?"), "Cancel"), "Cancel")
	_check("Cancel runs nothing", bridge.world_epoch == epoch and not bridge.generating)
	_note(["after Cancel the card says", card["reason"].text, _hint()])
	win.hide()

func _all(n: Node) -> String:
	var out := PackedStringArray()
	for l in n.find_children("*", "Label", true, false):
		out.append(l.text)
	return " | ".join(out)

## The numbers of the map against the engine's, with *Exist only* on, over the waiting list, a held layer and a turn.
func existwait() -> void:
	await _new_world({}, 164)
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	g.civ_add_year(100)
	bridge.world_loaded.emit()
	await _frames(10)
	var civ = app._civ_workspace()
	var ov = app.viewport.overlay
	var same := func(tag: String) -> void:
		var e := bridge.settlements().map(func(s): return int(s["tid"]))
		var m: Array = ov._settlements.map(func(s): return int(s["tid"]))
		_check(tag + ": every number on the map is the engine's", e == m, [e, m])
		_check(tag + ": one colour per faction", ov._faction_colors.size() == bridge.get_factions().size(), [ov._faction_colors.size(), bridge.get_factions().size()])
		_note([tag, "drawn", ov._settlements.filter(func(s): return not ov._settlement_hidden(s)).size(), "of", m.size(), "present set", ov._tl_present.size()])
	civ.tl_set_filter("exist", true)
	same.call("filter on")
	bridge.param_set("climate.lat_n", 67.0)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	same.call("places wait")
	var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
	_check("premise: places wait", rows.size() > 1, rows.size())
	var tid := int(rows[0]["id"]) if not rows.is_empty() else 0
	await _press(_button(_card("Waiting list"), "Put it on the map"), "Put it on the map")
	await _frames(10)
	same.call("one put back")
	var i: int = ov._settlements.find_custom(func(s): return int(s["tid"]) == tid)
	_check("the one put back is drawn with the filter on", i >= 0 and not ov._settlement_hidden(ov._settlements[i]), [i, tid, ov._tl_present.keys()])
	for t in _open_cards():
		_card(t).hide()
	# Its own click and delete.
	var gone := bridge.settlements().size()
	_check("Delete takes that very town", bridge.civ_delete_settlement(i) and not bridge.settlements().any(func(s): return int(s["tid"]) == tid) and bridge.settlements().size() == gone - 1)
	civ._refresh_civ_data()
	same.call("deleted")
	await _new_world({"world": true}, 128)
	bridge.civ_add_year(100)
	civ._tl_push_marks()
	same.call("whole world")
	app._do_center_landmasses()
	await _idle()
	same.call("held")
	for t in _open_cards():
		_card(t).hide()
	await _press(await _generate_button(), "Generate world")
	await _idle()
	same.call("back after the turn")
	for t in _open_cards():
		_card(t).hide()
	# A new world with the filter still on: none of the old set may hide the new towns.
	await _new_world({}, 164)
	same.call("a new world")
	_check("the filter of the old world hides nothing of the new", ov._settlements.all(func(s): return not ov._tl_absent(s)), ov._tl_present.size())

## Faction colours over the runs of FX-08b: picked, added, removed, a year, a turn, a failure, an open.
func colours() -> void:
	await _new_world({"world": true}, 128)
	var ov = app.viewport.overlay
	var same := func(tag: String) -> void:
		var want: Array = bridge.get_factions().map(func(f): return Color8(int(f["color_r"]), int(f["color_g"]), int(f["color_b"])).to_html(false))
		var got: Array = ov._faction_colors.map(func(c): return c.to_html(false))
		_check(tag + ": the pins have the engine's colours", want == got, [want, got])
	same.call("fresh")
	bridge.civ_set_faction_color(2, Color(0.9, 0.1, 0.7))
	bridge.civ_add_faction()
	app.faction_roster_window.roster_changed.emit()
	await _frames(5)
	same.call("picked and added")
	await _press(await _generate_button(), "Generate world")
	await _idle()
	same.call("made again")
	app._do_center_landmasses()
	await _idle()
	for t in _open_cards():
		_card(t).hide()
	_note(["held: engine", bridge.get_factions().size(), "map", ov._faction_colors.size()])
	await _press(await _generate_button(), "Generate world")
	await _idle()
	same.call("turned and made again")
	OS.set_environment("CARTALITH_FAIL_AT", "settle")
	await _press(await _generate_button(), "Generate world")
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	await _press(_button(_card("The world could not be made"), "Generate again"), "Generate again")
	await _idle()
	same.call("after a failure")
	bridge.civ_remove_faction() if bridge.has_method("civ_remove_faction") else null
	app.faction_roster_window.roster_changed.emit()
	await _frames(5)
	same.call("last removed")
	_save("colours")
	await _new_world({}, 164)
	same.call("a new world")
	_check("open", await app.open_project_busy(_out.path_join("colours.ctl")))
	await _idle()
	same.call("opened")
	_check("the picked colour is there", ov._faction_colors[1].to_html(false) == "e51ab2", ov._faction_colors)

func ov_color(f: Dictionary) -> String:
	var c = f.get("color", f.get("rgb"))
	return (c as Color).to_html(false) if c is Color else str(c)

## A town put back from the waiting list: its frame and its thumbnail follow the rule, and it opens.
func framing() -> void:
	await _new_world({}, 164)
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	bridge.param_set("climate.lat_n", 67.0)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var shore = load("res://shell/urban_shore.gd")
	var seen := 0
	for r in Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(q): return q["kind"] == "place"):
		var p: Dictionary = bridge.civ_put_on_map(int(r["id"]))
		if not bool(p.get("ok", false)):
			continue
		var k := int(p["index"])
		var got: Array = bridge.urban_layouts(PackedInt32Array([k]))
		if got.is_empty():
			_note(["no plan for", r["name"]])
			continue
		var lay: Dictionary = got[0]
		var f := CityViewerWindow.fit_box(lay)
		var bare := lay.duplicate()
		bare.erase("drawn_river")
		var was := CityViewerWindow.fit_box(bare)
		var mapped: bool = shore.draws_map_river(lay)
		var shows: bool = mapped and CityViewerWindow._water_shows(was, lay)
		_check("%s: a frame with a town in it" % r["name"], f.size.x > 5.0 and f.size.y > 5.0 and f.is_finite(), f)
		_check("%s: it keeps the frame of before unless the river hardly shows" % r["name"], f == was or (mapped and not shows), [f, was, mapped, shows])
		_note([r["name"], "row", k, "of", bridge.settlements().size(), "mapped", mapped, "shown before", shows, "moved", f != was])
		seen += 1
	_check("some towns put back have a plan", seen > 0, seen)

## Older saves with the user's own things in them: what they held, they hold after.
func older() -> void:
	var fx := _arg("--fixtures").path_join("cartalith-godot/tests/fixtures")
	for f in [fx.path_join("resave_gate/populated_2026-12-21.ctl"), fx.path_join("project_pre_substrate_2026-09-24.zip"), _arg("--fixtures").path_join("cartalith-io/tests/fixtures/legacy_records_seed24601.zip")]:
		var n: String = f.get_file()
		_check(n + " opens", await app.open_project_busy(f), app.last_open_refusal)
		await _idle()
		_note([n, "status", _hint()])
		for t in _open_cards():
			_note([n, "card on open", t, _all(_card(t))])
			_card(t).hide()
		var was := _held_things()
		var plan := bridge.regenerate_plan()
		_note([n, "plan", plan])
		await _press(await _generate_button(), "Generate world")
		if _open_cards().has("Regenerate this world?"):
			_note([n, "asks", _texts(_card("Regenerate this world?"))])
			await _press(_button(_card("Regenerate this world?"), "Regenerate"), "Regenerate")
		await _idle()
		_check(n + " kept", bridge.last_run_kept and bridge.has_world, bridge.last_summary)
		_note([n, "waits", _names(bridge.regenerate_unfitted())])
		for t in _open_cards():
			_card(t).hide()
		var now := _held_things()
		for k in was:
			if was[k] != now[k]:
				_note([n, "DIFFERS", k, was[k], "->", now[k]])
		_check(n + ": labels, icons, pins, links stay", ["labels", "icons", "pois", "links", "journeys", "manual"].all(func(k): return was[k] == now[k]))

func _held_things() -> Dictionary:
	var g = bridge.world_gen
	return {"labels": bridge.label_list().map(func(l): return l.get("name", l.get("text"))), "icons": bridge.icon_list().size(), "pois": g.poi_list().size(), "links": g.vault_all_links().size(),
		"towns": bridge.settlements().map(func(s): return s["name"]), "journeys": g.journey_list().size() if g.has_method("journey_list") else -1, "manual": bridge.roads().filter(func(w): return w.get("manual", false)).size(),
		"factions": bridge.get_factions().map(func(q): return q["name"])}

## A dial moved, the question cancelled, the dial put back: the project as before; then the width typed and put back.
func dials() -> void:
	await _full()
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	bridge.world_gen.erode_op({"droplets": 50})
	bridge.world_loaded.emit()
	await _frames(10)
	var base := _save("dial_0")
	var peak = bridge.param_get("peak_m")
	bridge.param_set("peak_m", 5000.0)
	ww._on_float_row_released("peak_m", false, 1)
	await _frames(5)
	_check("a dial let go over an eroded world asks", _open_cards().has("Regenerate this world?"), _open_cards())
	# A second release while the question is up.
	ww._on_float_row_released("peak_m", false, 1)
	await _frames(5)
	_check("one question", _open_cards().count("Regenerate this world?") == 1, _open_cards())
	await _press(_button(_card("Regenerate this world?"), "Cancel"), "Cancel")
	bridge.param_set("peak_m", peak)
	# `peak_auto` in `params.json` is off after a peak was typed, also when it is typed back: this probe's doing.
	var d := _differ(base, _save("dial_1")).filter(func(k): return k != "params.json")
	_check("cancelled and put back: the same project", d.is_empty(), d)
	for sb in [app.new_world_dialog.width_input, app.new_world_dialog.grid_w_input]:
		var v: float = sb.value
		sb.value = v * 2.0
		await _frames(3)
		var p := bridge.regenerate_plan()
		_check("another size is another world, and says so", not bool(p["ok"]) and String(p["reason"]).contains("different"), p)
		_check("and locks a sculpted one", bridge.generate_locked())
		sb.value = v
		await _frames(3)
		_check("put back: its own again", bool(bridge.regenerate_plan()["ok"]) and not bridge.generate_locked(), bridge.regenerate_plan())

## What names a settlement by its place in the list, over a run that leaves some of them waiting: the selection, the Place
## editor and the City Viewer. Each must name the same town after, or none.
func selection() -> void:
	await _new_world({}, 164)
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	bridge.world_loaded.emit()
	await _frames(10)
	var i := bridge.settlements().size() / 2
	var tid := int(bridge.settlements()[i]["tid"])
	app.viewport.overlay.settlement_selected.emit(bridge.settlements()[i], i)
	await _frames(5)
	_note(["selected", app.selection, "dock", app.right_dock_ctrl._settlement_index])
	app.place_editor_window.open_for(i)
	await _frames(5)
	_note(["editor alone", app.place_editor_window._index, app.place_editor_window.visible, app.place_editor_window.is_visible_in_tree() if app.place_editor_window is CanvasItem else app.place_editor_window.get_class()])
	app.city_viewer_window.open(i)
	await _frames(5)
	_note(["editor index", app.place_editor_window._index, app.place_editor_window.visible, "viewer", app.city_viewer_window._index, app.city_viewer_window.visible])
	bridge.param_set("climate.lat_n", 67.0)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	for t in _open_cards():
		if t == "Waiting list":
			_card(t).hide()
	var at := func(k: int) -> int: return int(bridge.settlements()[k]["tid"]) if k >= 0 and k < bridge.settlements().size() else -1
	_note(["towns", bridge.settlements().size(), "was", i + 1, "order", bridge.settlements().map(func(s): return int(s["tid"]))])
	_note(["Place editor now", app.place_editor_window.visible, app.place_editor_window._index, at.call(app.place_editor_window._index), app.place_editor_window._name_edit.text if is_instance_valid(app.place_editor_window._name_edit) else "", "viewer title", app.city_viewer_window._title_label.text, "was Town", i])
	var sel: Dictionary = app.selection if app.selection is Dictionary else {}
	_check("the selection names the same town or none", sel.is_empty() or String(sel.get("kind", "")) != "settlement" or at.call(int(sel["id"])) == tid, [sel, tid, at.call(int(sel.get("id", -1)))])
	_check("the Place editor holds the same town or is shut", not app.place_editor_window.visible or at.call(app.place_editor_window._index) == tid, [app.place_editor_window._index, tid, at.call(app.place_editor_window._index)])
	_check("the City Viewer holds the same town or is shut", not app.city_viewer_window.visible or at.call(app.city_viewer_window._index) == tid, [app.city_viewer_window._index, tid, at.call(app.city_viewer_window._index)])
	app.place_editor_window.hide()
	app.city_viewer_window.hide()

## Which note opens on what now: every link, and whether something on the map has its number.
func _reach(tag: String) -> void:
	var g = bridge.world_gen
	var prov: Array = g.get_provinces().map(func(p): return int(p["id"]))
	var lands: Array = g.get_continents().map(func(p): return int(p["id"]))
	var towns: Array = g.get_settlements().map(func(p): return int(p["tid"]))
	for l in g.vault_all_links():
		var id := int(l["entity_id"])
		var there: Variant = {"province": prov, "continent": lands, "settlement": towns}.get(l["entity_kind"])
		_note([tag, l["entity_kind"], id, l["entity_label"], "on the map" if there != null and there.has(id) else ("NOT on the map" if there != null else "")])
	_note([tag, "provinces", g.get_provinces().map(func(p): return [p["id"], p["name"]]), "lands", g.get_continents().map(func(p): return [p["id"], p["name"]])])

## A list far longer than the screen: its last button is reached, pressed and answers; Close stays on the screen.
func longlist() -> void:
	await _new_world({}, 164)
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "A town with a rather long name of its own %d" % i, "history": "x"})
	bridge.param_set("climate.lat_n", 67.0)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var d := _card("Waiting list")
	var boxes := d.find_children("WaitingPlace*", "", true, false)
	_check("premise: more than a screen of rows", boxes.size() > 30, boxes.size())
	_texts(d)
	var n := bridge.settlements().size()
	await _press(_button(boxes.back(), "Put it on the map"), "Put it on the map, the last")
	await _frames(20)
	var left := d.find_children("WaitingPlace*", "", true, false).size()
	_check("the last was answered", bridge.settlements().size() == n + 1 or left == boxes.size(), [n, bridge.settlements().size(), left])
	_note(["rows", boxes.size(), "->", left, "scroll after", d.find_children("*", "ScrollContainer", true, false).map(func(c): return c.scroll_vertical)])
	await _press(_button(d, "Close"), "Close")

## Work waits after a failed run; the user goes on to a file that cannot be opened, then to a picture that cannot be read.
func failopen() -> void:
	await _full()
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var base := _save("fo_0")
	OS.set_environment("CARTALITH_FAIL_AT", "replay")
	await _press(await _generate_button(), "Generate world")
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	await _press(_button(_card("The world could not be made"), "Not now"), "Not now")
	for p in [_arg("--damaged"), _out.path_join("not_there.ctl")]:
		var done := [null]
		var open := func(): done[0] = await app.open_project_busy(p)
		open.call()
		await _frames(20)
		await _press(_button(_card("Open project"), "Lose it and open"), "Lose it and open")
		await _idle()
		await _frames(30)
		_check("%s is refused" % p.get_file(), done[0] == false, done)
		_note([p.get_file(), "says", _hint(), "held", bridge.regenerate_held(), "plan", bridge.regenerate_plan().get("held"), _open_cards()])
		for t in _open_cards():
			_card(t).hide()
	var bad := _out.path_join("bad.png")
	var f := FileAccess.open(bad, FileAccess.WRITE)
	f.store_string("no picture")
	f.close()
	app._import_heightmap_at(bad)
	await _frames(10)
	if _open_cards().has("Import heightmap"):
		await _press(_button(_card("Import heightmap"), "Lose it and import"), "Lose it and import")
	await _idle()
	await _frames(20)
	_note(["bad picture says", _hint(), "held", bridge.regenerate_held(), "plan", bridge.regenerate_plan().get("held"), _open_cards()])
	_check("the engine and the shell agree on what waits", bridge.regenerate_held() == bool(bridge.world_gen.regenerate_plan(SEED, KM, 256, 128).get("held", false)), [bridge.regenerate_held(), bridge.world_gen.regenerate_plan(SEED, KM, 256, 128).get("held")])
	for t in _open_cards():
		_card(t).hide()
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var d := _differ(base, _save("fo_1"))
	_note(["what is back after a refused open and a refused picture", d.size(), d])

## A project opened over a world of the other type: Generate must still mean that project.
func shape() -> void:
	for c in [[{}, 100, 800.0, {"world": true}, 128], [{"world": true}, 128, 800.0, {}, 164], [{}, 256, 500.0, {"world": true}, 128], [{}, 100, 800.0, {}, 164]]:
		await _new_world(c[0].duplicate(), c[1], c[2])
		bridge.world_gen.label_create(50.5, 40.0, "My label")
		_save("shape")
		var size := bridge.grid_size()
		await _new_world(c[3].duplicate(), c[4])
		_check("open", await app.open_project_busy(_out.path_join("shape.ctl")))
		await _idle()
		var p := bridge.regenerate_plan()
		var r: Dictionary = app.new_world_dialog.generate_request()
		_check("a %s project of %s opened over a %s: Generate means it" % ["whole-world" if c[0].has("world") else "region", size, "whole world" if c[3].has("world") else "region"], bool(p.get("ok", false)), [p.get("reason"), "asks for", r["grid_w"], r["grid_h"], r["width_km"]])
		if not bool(p.get("ok", false)):
			await _press(await _generate_button(), "Generate world")
			_note(["the user reads", _texts(_card("Regenerate this world?"))])
			for t in _open_cards():
				_card(t).hide()

## The New world window opened over an opened project and cancelled: Generate must still mean the project.
func dialogopen() -> void:
	for c in [[{}, 100, 800.0], [{}, 164, 612.5], [{"world": true}, 128, 800.0]]:
		await _new_world(c[0].duplicate(), c[1], c[2])
		_save("dlg")
		await _new_world(c[0].duplicate(), c[1], 800.0)
		_check("open", await app.open_project_busy(_out.path_join("dlg.ctl")))
		await _idle()
		_check("%s: before the window" % str(c), bool(bridge.regenerate_plan()["ok"]), bridge.regenerate_plan().get("reason"))
		app.open_new_world()
		await _frames(20)
		_note([c, "window up", app.new_world_dialog.visible])
		app.new_world_dialog.hide()
		await _frames(10)
		_check("%s: after the window was opened and shut" % str(c), bool(bridge.regenerate_plan()["ok"]), [bridge.regenerate_plan().get("reason"), app.new_world_dialog.generate_request()])

## One single thing of the user's at a time, pressed to the end: what the question names on another seed; whether the same world
## made again keeps it; and, after the answer (or without one), whether it is really gone.
func quiet() -> void:
	var civ = app._civ_workspace()
	var land := func() -> Vector2:
		var t: Dictionary = bridge.settlements()[4]
		return Vector2(t["x"], t["y"])
	var things := {
		"nothing at all": func(_g): return,
		"a bookmark": func(_g): app.toggle_bookmark({"kind": "settlement", "id": 3}),
		"a saved measurement": func(_g):
			GlobalTools.recall_measurement(app, "distance", PackedVector2Array([Vector2(50, 50), Vector2(60, 50)]))
			app.right_dock_ctrl._measure_mode = "distance"
			app.right_dock_ctrl._on_measure_save()
			app.arm_tool("inspect"),
		"a road begun": func(_g):
			app.arm_tool("way")
			civ._infra._way_click(land.call().x, land.call().y),
		"a route begun": func(_g):
			app.arm_tool("route")
			civ._infra._route_click(land.call().x, land.call().y) if civ._infra.has_method("_route_click") else bridge.route_append_stop(land.call().x, land.call().y),
		"a conflict begun": func(_g):
			app.arm_tool("conflict")
			civ._conflict_click(60.0, 60.0),
		"a stop picked": func(_g):
			app.select("settlement", 3)
			await _frames(3)
			app.journey_planner_view._stop_start(),
		"a border stroke": func(g): g.civ_territory_paint_at(60.0, 60.0, 2, 4.0, false),
		"a biome stroke": func(g):
			g.paint_set_layer("biome")
			g.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
			g.paint_stroke_at(60, 60),
		"a terrain stroke while biome is shown": func(g):
			g.paint_set_layer("terrain")
			g.paint_set_brush(2, 3.0, 1.0, 0.0, false, true)
			g.paint_stroke_at(60, 60)
			g.paint_set_layer("biome"),
		"a sculpt stroke not committed": func(g):
			g.sculpt_set_feature("hills")
			g.sculpt_begin_stroke()
			g.sculpt_add_point(60.0, 60.0)
			g.sculpt_end_stroke(),
		"a label style": func(_g): _note(bridge.label_style_set("region", "color", "#aa3322")),
		"a label style for all": func(_g): _note(bridge.label_style_set("global", "color", "#aa3322")),
		"a locked label": func(g):
			for q in bridge.auto_label_list():
				for kind in ["continent", "region", "capital", "city", "town"]:
					if g.label_lock_set(kind, true, {q["key"]: Vector2(50, 50)}) > 0:
						return
					g.label_lock_set(kind, false, {}),
		"a tariff": func(g): g.civ_set_trade_tariff(1, 2, 0.2),
		"a faction style": func(g):
			var r: Dictionary = g.ns_parse(String(g.ns_builtin_csv("desert")).replace("desert", "Mine").replace("Desert", "Mine"), true)
			g.ns_assign_faction(2, String(r.get("key"))),
		"the world's own style": func(g):
			var r: Dictionary = g.ns_parse(String(g.ns_builtin_csv("desert")).replace("desert", "Mine").replace("Desert", "Mine"), true)
			g.ns_set_world_default(String(r.get("key"))),
		"rename all": func(g): g.ns_rename_all("desert", true),
		"a landmark kind": func(g):
			g.landmark_run()
			var m: Array = g.landmark_names()
			if not m.is_empty() and g.has_method("landmark_set_kind"):
				_note(["kind", m[0], g.landmark_set_kind(String(m[0]["key"]), "volcano")]),
		"two colour marks": func(g):
			for k in 2:
				g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.0 + k, 100.0], [140.0, 140.0]], "radius_km": 6.0}, "rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true})),
	}
	var state := func() -> String:
		var g = bridge.world_gen
		return str([app.context_bookmarks.size(), app.right_dock_ctrl._saved_measurements.size(), civ._infra._way_points.size(), civ._infra._route_points.size(), civ._conflict_points.size(), app.journey_planner_view._stops_draft.size(),
			bridge.paint_draft_count(), bridge.sculpt_stamp_count(), g.label_style_state().hash(), g.ns_world_state(), g.colour_paint_document().hash()])
	var only := OS.get_environment("S3V_ONLY")
	for n in things:
		if only != "" and not only.split("|").has(n):
			continue
		app.arm_tool("inspect")
		await _new_world({}, 164)
		await things[n].call(bridge.world_gen)
		await _frames(3)
		var before := _save("quiet_0")
		var was: String = state.call()
		bridge.generate(app.new_world_dialog.generate_request())
		await _idle()
		var opened := _open_cards()
		for t in opened:
			_card(t).hide()
		var d := _differ(before, _save("quiet_1"))
		var kept: String = state.call()
		app.new_world_dialog.seed_input.value = SEED + 1
		await _frames(2)
		if bridge.generate_locked():
			bridge.set_generate_unlocked(true)
			await _frames(2)
		await _press(await _generate_button(), "Generate world")
		var asks := _open_cards()
		var said := _texts(_card("Regenerate this world?")).replace("\n", " / ") if asks.has("Regenerate this world?") else ""
		if said != "":
			await _press(_button(_card("Regenerate this world?"), "Generate without my work"), "Generate without my work")
		await _idle()
		print("QUIET ", n, " | same world: members ", d, ", shell state ", "same" if kept == was else "CHANGED %s -> %s" % [was, kept], " | another seed asks: ", said.get_slice("This is lost if you go on:", 1) if said != "" else "NOTHING", " | after it: ", state.call(), " path preview ", app.viewport.tool_overlay.path_preview.size())
		app.new_world_dialog.seed_input.value = SEED
	app.arm_tool("inspect")

## What no check of the builder's holds: a road begun but not committed over a kept run and over a turn, and that the waiting
## list opens by itself only when something new waits.
func unheld() -> void:
	for turned in [false, true]:
		await _new_world({"world": true}, 128)
		var infra = app._civ_workspace()._infra
		_note(["workspaces the turn is told to", app._workspaces.filter(func(w): return w.has_method("turn_drafts")).size()])
		app.arm_tool("way")
		await _frames(3)
		bridge.way_begin("track")
		for p in [Vector2(100, 60), Vector2(110, 62)]:
			bridge.way_append_point(p.x, p.y)
		infra._way_points = PackedVector2Array([Vector2(100, 60), Vector2(110, 62)])
		infra._active_infra_tool = "way"
		var off := [0]
		if turned:
			bridge.world_turned.connect(func(o): off[0] = o, CONNECT_ONE_SHOT)
			app._do_center_landmasses()
			await _idle()
			for t in _open_cards():
				_card(t).hide()
			_check("premise: it turned", off[0] != 0)
		bridge.generate(app.new_world_dialog.generate_request())
		await _idle()
		var want := fposmod(100.0 - off[0], 256.0)
		_check("a road begun is still drawn at its land (turned %s)" % turned, infra._way_points.size() == 2 and is_equal_approx(infra._way_points[0].x, want), [infra._way_points, want])
		bridge.way_commit()
		var hand := bridge.roads().filter(func(w): return w.get("manual", false))
		_check("and the engine's own is at the same place (turned %s)" % turned, hand.size() == 1 and is_equal_approx(hand[0]["points"][0].x, want), hand)
		app.arm_tool("inspect")
	await _new_world({}, 164)
	for i in bridge.settlements().size():
		bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
	bridge.param_set("climate.lat_n", 67.0)
	for k in 2:
		bridge.generate(app.new_world_dialog.generate_request())
		await _idle()
		_check("run %d: the list %s by itself" % [k, "opens" if k == 0 else "stays shut, nothing new waits"], _open_cards().has("Waiting list") == (k == 0), _open_cards())
		for t in _open_cards():
			_card(t).hide()

## Faults F2 and F3 walked to their end with real presses: what is there after Generate that asked nothing.
func gone() -> void:
	await _new_world({}, 100)
	_save("plain")
	await _new_world({"world": true}, 128)
	_check("open", await app.open_project_busy(_out.path_join("plain.ctl")))
	await _idle()
	var was := bridge.grid_size()
	await _press(await _generate_button(), "Generate world")
	_note(["a plain project opened over a whole world, Generate: cards", _open_cards()])
	await _idle()
	_check("it is still that world", bridge.grid_size() == was, [was, bridge.grid_size()])
	await _new_world({}, 164)
	app.toggle_bookmark({"kind": "settlement", "id": 3})
	GlobalTools.recall_measurement(app, "distance", PackedVector2Array([Vector2(50, 50), Vector2(60, 50)]))
	app.right_dock_ctrl._measure_mode = "distance"
	app.right_dock_ctrl._on_measure_save()
	app.arm_tool("inspect")
	bridge.world_gen.paint_set_layer("biome")
	bridge.world_gen.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
	bridge.world_gen.paint_stroke_at(60, 60)
	bridge.world_gen.civ_territory_paint_at(60.0, 60.0, 2, 4.0, false)
	bridge.world_gen.way_begin("track")
	bridge.world_gen.way_append_point(60.0, 60.0)
	bridge.world_gen.way_append_point(70.0, 60.0)
	var had := [bridge.paint_draft_count(), app.right_dock_ctrl._saved_measurements.size(), app.context_bookmarks.size()]
	app.new_world_dialog.seed_input.value = SEED + 1
	await _frames(3)
	await _press(await _generate_button(), "Generate world")
	_note(["drafts, a measurement and a bookmark, another seed, Generate: cards", _open_cards()])
	var asked := not _open_cards().is_empty()
	await _idle()
	var has := [bridge.paint_draft_count(), app.right_dock_ctrl._saved_measurements.size(), app.context_bookmarks.size()]
	_check("asked, or still there", asked or has == had, [had, has, "border stroke commits", bridge.world_gen.civ_territory_commit(), "road commits", bridge.world_gen.way_commit()])

## Everything begun and not finished, over a failed run and the good one after it; and what is drawn for a tool that began nothing.
func failbegun() -> void:
	var civ = app._civ_workspace()
	var t: Dictionary
	for tool in ["way", "route", "conflict"]:
		await _new_world({}, 164)
		t = bridge.settlements()[4]
		app.arm_tool(tool)
		await _frames(2)
		for k in 2:
			var p := Vector2(float(t["x"]) + 3 * k, float(t["y"]))
			if tool == "conflict":
				civ._conflict_click(p.x, p.y)
			elif tool == "way":
				civ._infra._way_click(p.x, p.y)
			else:
				civ._infra._route_click(p.x, p.y)
			await _frames(2)
		app.select("settlement", 3)
		await _frames(3)
		app.journey_planner_view._stop_start()
		var st := func() -> Array: return [civ._infra._way_points, civ._infra._route_points, civ._conflict_points, app.journey_planner_view._stops_draft.size(), app.viewport.tool_overlay.path_preview]
		var was := str(st.call())
		_note([tool, "begun", was])
		OS.set_environment("CARTALITH_FAIL_AT", "settle")
		await _press(await _generate_button(), "Generate world")
		await _idle()
		OS.set_environment("CARTALITH_FAIL_AT", "")
		var held := str(st.call())
		await _press(_button(_card("The world could not be made"), "Generate again"), "Generate again")
		await _idle()
		_check(tool + ": a failed run and the good one after it keep what is begun", str(st.call()) == was, [was, "while held", held, "after", str(st.call())])
		app.arm_tool("inspect")
	# A conflict begun, then another tool: what does a kept run draw?
	await _new_world({}, 164)
	app.arm_tool("conflict")
	await _frames(2)
	civ._conflict_click(60.0, 60.0)
	civ._conflict_click(70.0, 60.0)
	for tool in ["inspect", "measure", "sculpt", "colour"]:
		app.arm_tool(tool)
		await _frames(3)
		bridge.generate(app.new_world_dialog.generate_request())
		await _idle()
		_note(["conflict begun, then armed", tool, app.armed_tool, "drawn points", app.viewport.tool_overlay.path_preview.size(), "conflict points", civ._conflict_points.size()])
	app.arm_tool("inspect")

## The list's advice followed: a note on a landmass that changed is attached again.
func reattach() -> void:
	await _new_world({}, 164)
	var g = bridge.world_gen
	DirAccess.make_dir_recursive_absolute(_out.path_join("vault"))
	var f := FileAccess.open(_out.path_join("vault").path_join("N.md"), FileAccess.WRITE)
	f.store_string("# N")
	f.close()
	g.vault_connect(_out.path_join("vault"), "s3v")
	for l in g.get_continents():
		g.vault_attach("continent", int(l["id"]), String(l["name"]), "N.md", "")
	bridge.param_set("peak_m", float(bridge.param_get("peak_m")) * 0.98)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	_note(["listed", _names(bridge.regenerate_unfitted()), _open_cards()])
	for l in g.get_continents():
		if g.vault_links_for("continent", int(l["id"])).is_empty():
			_note(["attached again", l["name"], g.vault_attach("continent", int(l["id"]), String(l["name"]), "N.md", "").get("ok")])
	_note(["listed after attaching again", _names(bridge.regenerate_unfitted())])

## What the survivors of the checker's mutants touch: a picked stop's row after places left the list, a conflict begun over an
## edit of the ground in place, and the lock right after an open.
func survivors() -> void:
	var civ = app._civ_workspace()
	await _new_world({}, 164)
	for i in bridge.settlements().size():
		bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
	bridge.world_loaded.emit()
	await _frames(5)
	app.select("settlement", 108)
	await _frames(3)
	app.journey_planner_view._stop_start()
	bridge.param_set("climate.lat_n", 67.0)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	for t in _open_cards():
		_card(t).hide()
	var d: Dictionary = app.journey_planner_view._stops_draft[0] if not app.journey_planner_view._stops_draft.is_empty() else {}
	var row: Dictionary = bridge.settlements()[int(d["index"])] if int(d.get("index", -1)) >= 0 else {}
	_check("the picked stop's row is the town on its spot, or none", not d.is_empty() and (row.is_empty() or (int(row["x"]) == int(d["x"]) and int(row["y"]) == int(d["y"]))), [d, row.get("name")])
	_note(["stop", d])
	await _new_world({}, 164)
	app.arm_tool("conflict")
	await _frames(2)
	civ._conflict_click(60.0, 60.0)
	civ._conflict_click(70.0, 60.0)
	bridge.world_loaded.emit()   # as after an edit of the ground in place
	await _frames(5)
	_check("a conflict begun stays over an edit in place", civ._conflict_points.size() == 2 and app.viewport.tool_overlay.path_preview.size() == 2, [civ._conflict_points, app.viewport.tool_overlay.path_preview])
	civ._conflict_points = PackedVector2Array()
	app.arm_tool("inspect")
	await _new_world({}, 164)
	bridge.world_gen.sculpt_set_feature("hills")
	bridge.world_gen.sculpt_begin_stroke()
	bridge.world_gen.sculpt_add_point(60.0, 60.0)
	bridge.world_gen.sculpt_end_stroke()
	bridge.world_gen.sculpt_commit("h")
	_save("lock")
	await _new_world({"world": true}, 128)
	app.new_world_dialog.seed_input.value = 77
	_check("open", await app.open_project_busy(_out.path_join("lock.ctl")))
	await _idle()
	await _generate_button()
	_check("Generate is pressable right after the open", not ww._gen_btn.disabled and not bridge.generate_locked(), [ww._gen_btn.disabled, bridge.generate_locked()])
