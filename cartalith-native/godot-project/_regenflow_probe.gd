extends Node
const Kit := preload("res://_probe_kit.gd")

## **FX-08b: "a regenerate keeps the user's data", walked in the real shell** with real input, on desktop, tablet and phone
## (`docs/evidence/refactor-r1.5-fx08b-2026-12-22/README.md`). The engine side has its own gates (`_regenkeep_probe.gd`,
## `_regenkeep_cases_probe.gd`); this one holds what the user reads and presses, and what the shell itself keeps.
##
##   same      one of everything, Generate pressed: nothing is asked, and the saved project is the one before it
##   ask       an erosion pass: the question names it with its count; Cancel runs nothing; the answer runs it
##   waiting   a dial moved: the waiting list opens by itself, "Put it on the map" puts one back, a drowned one says why;
##             the dock's button opens it again, also after a save and an open
##   beside    FX-08c: with the list open the map is zoomed, panned, picked from and built on; a row shows its place; another
##             reading, another tab, a collapsed dock and a closed list lose nothing
##   marks     the rows of icons and points of interest follow their own mark, or show nothing
##   turned    a turned map has nothing new waiting, so the list stays shut
##   form      the shell changes its form with the list open: tablet to phone and back, a desktop mounted again
##   small     little map left: small phones, a tablet with both docks over the map
##   threed    in the 3D view a row rings its place there, and in 2D afterwards
##   planner   the tablet's planner in the map's place: no row is pressable that could show nothing
##   rest      the list's end: another world, a failed run, old refusals, the tablet's pin, the phone's header
##   picture   the ring is not in the project's picture (windowed only)
##   making    the window turned while a world is being made (touch only)
##   fail      a run that fails: the card, the empty map, the question before opening and before closing, and generating
##             again brings the project back
##   center    "Center landmasses" twice: the question, the offer to regenerate, the shell's own points turned
##   other     another seed on a sculpted world: the lock, then the question with what would be lost
##   unsaid    one thing of the user's at a time, another seed: the question comes and names it, Cancel keeps it
##   shape     a project of another extent and shape than the one before it: Generate makes that project again
##   begun     a road, a conflict and a journey that are begun and not finished: kept by Generate, turned with the map
##   words     what the assistant says about a rebuild
##   old       an older project says what it cannot know; a save without a usable height shows the engine's reason
##   told      three FX-08b rules no other leg held: a picked stop takes its town's new row, a begun conflict stays on the
##             world it was clicked on, and the Generate lock is told after a project opens
##
##   Godot --path <project copy> _regenflow_probe.tscn -- --vp 1600x900 --out <dir> --fixtures <crates dir> [--legs a,b]
##         [--damaged <file>] [--force-touch] [--density D] [--shots-only]
## Windowed (it takes frames). Forms: 1600x900; 1280x800 --force-touch; 393x852 --force-touch. `--shots-only` presses through
## `pressed` instead of the pointer, for frames of a phone at its own density, where a pushed tap cannot reach an embedded
## window (`MISTAKES.md`). Needs a DEBUG library (`fail`). Must never write outside `--out`; run it under a scratch APPDATA.
## Prints `FLOW ok|FAIL`; exit 0, 1 on a failure, 2 when it could not run, 3 on the watchdog.

const Finger := preload("res://_finger_helper.gd")
const Cards := preload("res://shell/regenerate_cards.gd")
const SEED := 24601
const KM := 800.0
const LEGS := ["same", "ask", "waiting", "beside", "marks", "turned", "form", "small", "threed", "planner", "rest", "picture", "making", "fail", "center", "other", "unsaid", "shape", "begun", "words", "old", "told"]

var app: Node
var bridge: EngineBridge
var ww: Node
var _vp: SubViewport
var _fails := 0
var _checks := 0
var _out := ""
var _form := "desktop"
var _touch := false
var _emit := false
## The frames taken so far, with the texts of their card.
var _shots := {}

func _arg(n: String, dflt := "") -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	if i >= 0 and i + 1 < a.size():
		return a[i + 1]
	# `run_probe.py` has no way to pass more, so REGENFLOW_LEGS and REGENFLOW_DAMAGED do.
	var e := OS.get_environment("REGENFLOW_" + n.trim_prefix("--").to_upper())
	return e if e != "" else dflt

func _check(what: String, ok: bool, got: Variant = "") -> bool:
	_checks += 1
	_fails += 0 if ok else 1
	print("FLOW %s %s%s" % ["ok  " if ok else "FAIL", what, "" if ok else "  -- " + str(got).left(500)])
	return ok

func _frames(n := 6) -> void:
	for i in n:
		await get_tree().process_frame

func _shot(n: String) -> void:
	if DisplayServer.get_name() == "headless":   ## while writing the probe only: nothing is drawn there
		return
	await _frames(3)
	await Kit.steady(app)
	_vp.get_texture().get_image().save_png(_out.path_join("%s_%s.png" % [_form, n]))
	# Where each text of the open card lies, for `judge.py`.
	var labels := []
	for d in _vp.find_children("*", "AcceptDialog", true, false) + ([_list()] if _list() != null else []):
		if d == _list() or (d.visible and d.has_meta(DccWidgets.TRANSIENT_CARD_META)):
			for l in d.find_children("*", "Label", true, false):
				var r := _rect(l)
				var seen := Rect2(d.position, d.size) if d is Window else _rect(d)
				var up: Node = l.get_parent()
				while up != d:   # what a list has scrolled away is not on the frame
					if up is ScrollContainer:
						seen = seen.intersection(_rect(up))
					up = up.get_parent()
				if l.is_visible_in_tree() and l.text != "" and seen.encloses(r):
					labels.append([l.text, r.position.x, r.position.y, r.size.x, r.size.y])
	_shots["%s_%s" % [_form, n]] = labels
	var f := FileAccess.open(_out.path_join("cards.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(_shots))
	f.close()

## Where a control lies in the shell's viewport: its own window's place and scale included.
func _rect(c: Control) -> Rect2:
	return c.get_screen_transform() * Rect2(Vector2.ZERO, c.size)

## Presses `b` near its corner, as a finger or a mouse does. A button off the screen or covered does not get it, and fails.
func _press(b: Button, what: String) -> bool:
	if not _check("there is a button: " + what, b != null and b.is_visible_in_tree() and not b.disabled, b):
		return false
	var up := b.get_parent()
	while up != null and not (up is Window):
		if up is ScrollContainer:
			(up as ScrollContainer).ensure_control_visible(b)
		up = up.get_parent()
	# Until it lies still: the phone's sheet glides to where it was scrolled.
	var was := Rect2()
	for i in 60:
		await _frames(3)
		if _rect(b) == was:
			break
		was = _rect(b)
	if _emit:
		b.pressed.emit()
		await _frames()
		return true
	var hit := [0]
	var count := func(): hit[0] += 1
	b.pressed.connect(count)
	var r := _rect(b)
	_check("it is on the screen: " + what, Rect2(Vector2.ZERO, _vp.size).encloses(r.grow(-1.0)), r)
	if _touch:
		_check("a finger can hit it: " + what, r.size.y >= 43.5, r)
	var at := r.position + r.size * Vector2(0.12, 0.2)
	var move := InputEventMouseMotion.new()
	move.position = at
	move.global_position = at
	_vp.push_input(move)
	await _frames(2)
	var over := _vp.gui_get_hovered_control()
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = at
		e.global_position = at
		if _touch:
			e.device = InputEvent.DEVICE_ID_EMULATION
		Finger.push_twin(_vp, e)
		await _frames(2)
	if is_instance_valid(b) and b.pressed.is_connected(count):
		b.pressed.disconnect(count)
	return _check("the press arrives: " + what, hit[0] == 1, [hit[0], at, over.get_path() if is_instance_valid(over) else null])

## The open card called `title`, or null.
func _card(title: String) -> AcceptDialog:
	var up := _vp.find_children("*", "AcceptDialog", true, false).filter(func(d): return d.visible and not d.is_queued_for_deletion() and d.title == title)
	# On a phone one press used to raise two (`world_workspace.gd::_discard_card`): Cancel then closed only the upper.
	if up.size() > 1:
		_check("one '%s', not a stack" % title, false, up.size())
	return up[0] if not up.is_empty() else null

func _button(d: Node, text: String) -> Button:
	if d != null:
		for b in d.find_children("*", "Button", true, false):
			if b.is_visible_in_tree() and b.text == text:
				return b
	return null

## Every line a card shows, and whether each lies inside the screen and its own card.
func _texts(d: AcceptDialog) -> String:
	var out := PackedStringArray()
	if d == null:
		return ""
	var card := Rect2(d.position, d.size)
	var outside := PackedStringArray()
	for l in d.find_children("*", "Label", true, false):
		if l.is_visible_in_tree() and l.text != "":
			out.append(l.text)
			var r := _rect(l)
			if r.position.x < card.position.x - 0.5 or r.end.x > card.end.x + 0.5:
				outside.append("%s %s" % [l.text.left(20), r])
	_check("'%s' fits its card, and the card the screen" % d.title, outside.is_empty() and Rect2(Vector2.ZERO, _vp.size).grow(1).encloses(card), [outside, card])
	return "\n".join(out)

## The waiting list when it is open and in front, or null.
func _list() -> Control:
	var rd = app.right_dock_ctrl
	return rd._waiting_frame if rd.waiting_list_open() and rd._waiting_frame.is_visible_in_tree() else null

## Every line of the open list, and whether each lies inside the dock and the dock on the screen.
func _list_texts() -> String:
	var out := PackedStringArray()
	if _list() == null:
		return ""
	var dock := _rect(app.right_dock)
	var outside := PackedStringArray()
	for l in app.right_dock_ctrl._waiting_col.find_children("*", "Label", true, false):
		out.append(l.text)
		if _rect(l).position.x < dock.position.x - 0.5 or _rect(l).end.x > dock.end.x + 0.5:
			outside.append("%s %s" % [l.text.left(20), _rect(l)])
	_check("the list fits the dock, and the dock the screen", outside.is_empty() and Rect2(Vector2.ZERO, _vp.size).grow(1).encloses(dock), [outside, dock])
	return "\n".join(out)

## The status line's sentence, read where it is written: a narrow window leaves some of its cells out.
func _hint() -> String:
	return app._status_labels["hint"].text

func _idle() -> void:
	await _frames()
	while bridge.generating:
		await _frames(2)
	await _frames(20)
	while app.busy_overlay != null and app.busy_overlay.visible:
		await _frames(2)

## WORLD ▸ Generate brought up, the way each form shows it; its Generate button.
func _generate_button() -> Button:
	ww = app._world_workspace()   # another one after a change of form
	app.select_domain_mode("world", "a")
	await _frames()
	if DccTheme.is_phone():
		app.phone_hide_right_sheet()   ## what is selected has a sheet of its own there, over the dock
		app.set_phone_detent("full")
		await get_tree().create_timer(0.8).timeout
	return ww._gen_btn

func _dock_button(n: String) -> Button:
	await _generate_button()
	for b in app.find_children(n + "*", "Button", true, false):
		if b.is_visible_in_tree():
			return b
	return null

func _new_world(params := {}, gh := 164, km := KM) -> void:
	bridge.world_gen.reset_params()
	bridge.world_gen.set_params({"tect.plates": 9})
	bridge.world_gen.set_params(params)
	bridge.generate({"seed": SEED, "width_km": km, "grid_w": 256, "grid_h": gh, "archetype": "", "villages": true, "sea_level": bridge.param_get("sea_level")}, true)
	await _idle()
	app.new_world_dialog.adopt_opened_world(SEED, bridge.grid_size(), bridge.last_width_km)
	_check("a world with settlements", bridge.has_world and bridge.settlements().size() > 5, bridge.settlements().size())

func _save(n: String) -> Dictionary:
	var p := _out.path_join(n + ".ctl")
	_check("save " + n, bridge.save_project(p, app._project_documents()), bridge.last_error if "last_error" in bridge else "")
	var z := ZIPReader.new()
	z.open(p)
	var d := {}
	for f in z.get_files():
		d[f] = z.read_file(f)
	z.close()
	return d

## The members of two saves that differ, but for what a run writes anew (`_regenkeep_probe.gd`'s gate has the reasons).
func _differ(a: Dictionary, b: Dictionary) -> Array:
	var out := []
	for k in a.keys() + b.keys():
		if a.get(k) != b.get(k) and k not in out and k != "entities/landmarks.json" and k != "manifest.json" and k != "preview.png":
			out.append(k)
	return out

# -------------------------------------------------------------------------------------------------- the user's things ---

## One of everything the engine holds, and of what only the shell does: a saved measurement, a bookmark, a drawn line that
## is not finished.
func _everything() -> void:
	var g = bridge.world_gen
	var t: Array = g.get_settlements()
	var a := Vector2(float(t[0]["x"]), float(t[0]["y"]))
	g.label_create(50.5, 40.0, "My label")
	g.poi_add(51.0, 60.0, "ruin", "My ruin")
	g.load_asset_pack(_arg("--fixtures").path_join("cartalith-assets/tests/fixtures/reference_pack.zip"))
	g.icon_arm("feature", 0, 1.0, 0.0, 0.0)
	g.icon_place(a.x + 4.0, a.y)
	g.route_begin("land")
	for i in [0, 2]:
		g.route_append_stop(float(t[i]["x"]), float(t[i]["y"]))
	g.route_commit()
	g.journey_save("My journey", "", g.route_count() - 1, 100)
	g.way_begin("track")
	g.way_append_point(a.x, a.y)
	g.way_append_point(a.x + 9.0, a.y + 2.0)
	g.way_commit()
	g.conflict_add({"name": "My war", "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([a])})
	g.region_set(20.0, 20.0, 30.0, 10.0)
	g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.0, 100.0], [140.0, 140.0]], "radius_km": 6.0}, "rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(int(a.x), int(a.y))
	g.paint_commit()
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(60.0, 60.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("My hill")
	g.civ_territory_paint_at(a.x, a.y, 2, 4.0, false)
	g.civ_territory_commit()
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	# After the renames: roads are called after their towns when they are laid.
	g.recompute_civilisation()
	g.town_freeze(0)
	g.civ_add_year(100)
	app.toggle_bookmark({"kind": "settlement", "id": 3})
	GlobalTools.recall_measurement(app, "distance", PackedVector2Array([a, a + Vector2(10, 0)]))
	app.right_dock_ctrl._measure_mode = "distance"
	app.right_dock_ctrl._on_measure_save()
	app.arm_tool("inspect")
	app.journey_planner_view._restore_from_engine()
	bridge.world_loaded.emit()
	await _frames(20)
	_check("premise: a saved measurement and a bookmark", app.right_dock_ctrl._saved_measurements.size() == 1 and app.context_bookmarks.size() == 1)

func _bookmarked() -> String:
	return app.right_dock_ctrl.subject_name(app.context_bookmarks[0]) if app.context_bookmarks.size() == 1 else "(none)"

# --------------------------------------------------------------------------------------------------------------- legs ---

func same() -> void:
	await _new_world()
	await _everything()
	var town := _bookmarked()
	var journeys: int = app.journey_planner_view._journeys.size()
	var before := _save("same_before")
	_check("a sculpted world is not locked at its own seed", not bridge.generate_locked())
	_check("every kind the world holds has words", not "\n".join(Cards.counted(bridge.regenerate_plan()["kept"])).contains("_") and bridge.regenerate_plan()["kept"].all(func(r): return Cards.KINDS.has(r["kind"])), bridge.regenerate_plan())
	var epoch := bridge.world_epoch
	await _press(await _generate_button(), "Generate world")
	_check("nothing is asked, nothing is lost", _card("Regenerate this world?") == null and bridge.last_run_kept)
	await _idle()
	_check("the world was made again", bridge.world_epoch == epoch + 1 and bridge.has_world)
	_check("nothing waits", bridge.regenerate_unfitted().is_empty() and _list() == null, bridge.regenerate_unfitted())
	var after := _save("same_after")
	_check("the saved project is the same", _differ(before, after).is_empty() and before.size() > 20, _differ(before, after))
	_check("the bookmark still names its town", _bookmarked() == town and town != "", [_bookmarked(), town])
	_check("the planner still lists the journey", app.journey_planner_view._journeys.size() == journeys and journeys > 0, [app.journey_planner_view._journeys.size(), journeys])

func ask() -> void:
	await _new_world()
	bridge.world_gen.label_create(50.5, 40.0, "My label")
	bridge.world_gen.erode_op({"droplets": 200})
	bridge.world_gen.erode_op({"droplets": 200})
	bridge.world_gen.carve_fjords()
	var epoch := bridge.world_epoch
	await _press(await _generate_button(), "Generate world")
	var d := _card("Regenerate this world?")
	var said := _texts(d)
	_check("the question names each with its count", said.contains("Erode (droplet), 2 times") and said.contains("Carve fjords, once"), said)
	_check("and says that the rest is kept", said.contains("Your own work is kept"), said)
	await _shot("1_before_a_regenerate")
	await _press(_button(d, "Cancel"), "Cancel")
	await _idle()
	_check("Cancel runs nothing", bridge.world_epoch == epoch and _card("Regenerate this world?") == null)
	await _press(await _generate_button(), "Generate world")
	await _press(_button(_card("Regenerate this world?"), "Regenerate"), "Regenerate")
	await _idle()
	_check("the answer runs it, and the label is there", bridge.world_epoch == epoch + 1 and bridge.label_list().size() > 0)
	_check("nothing is asked twice", _list() == null and bridge.regenerate_plan()["lost"].is_empty())

func waiting() -> void:
	await _new_world()
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	g.route_begin("land")
	for i in [0, 2]:
		g.route_append_stop(float(g.get_settlements()[i]["x"]), float(g.get_settlements()[i]["y"]))
	g.route_commit()
	g.journey_save("My journey", "", g.route_count() - 1, 100)
	var n: int = g.get_settlements().size()
	bridge.param_set("climate.lat_n", 67.0)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	_check("the list opens by itself, and is no card", _list() != null and _card("Waiting list") == null, bridge.regenerate_unfitted())
	var rows := Cards.shown_rows(bridge.regenerate_unfitted())
	var places := rows.filter(func(r): return r["kind"] == "place")
	var said := _list_texts()
	_check("each settlement with its name and why", places.size() > 1 and places.all(func(r): return said.contains(r["name"]) and said.contains(Cards.sentence(r["reason"]))), [places, said])
	_check("the status line says it", _hint().contains("wait") and _hint().contains("Waiting list"), _hint())
	await _shot("2_waiting_list")
	if _list() == null:
		return
	var gone := String(places[0]["name"])
	await _press(_button(_list(), "Put it on the map"), "Put it on the map")
	await _frames(10)
	_check("it is on the map, as edited", bridge.settlements().any(func(s): return s["name"] == gone and int(s["tid"]) == int(places[0]["id"])), gone)
	_check("and off the list", Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place").size() == places.size() - 1)
	_check("the map draws it", app.viewport.overlay._settlements.any(func(s): return s["name"] == gone))
	await _close_list()
	var b := await _dock_button("WaitingListButton")
	_check("the dock says how many wait", b != null and b.text.contains(str(rows.size() - 1)), b.text if b != null else "no button")
	await _press(b, "Waiting list…")
	_check("the button opens the list", _list() != null)
	await _close_list()
	await _press(await _generate_button(), "Generate world")
	await _idle()
	_check("made again with nothing new waiting, the list stays shut", _list() == null and Cards.shown_rows(bridge.regenerate_unfitted()).size() > 0)
	# The sea over what is left: the press is refused, and says why.
	bridge.param_set("sea_level", 0.6)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var wet := []
	for r in bridge.regenerate_unfitted():
		if r["kind"] == "place" and _list() != null:
			wet.append(r)
	_check("premise: something waits under water", not wet.is_empty())
	var refused := false
	for i in wet.size():
		var drawn: Array = app.right_dock_ctrl._waiting_col.find_children("WaitingPlace*", "", true, false) if _list() != null else []
		if i >= drawn.size():
			break
		var row: Node = drawn[i]
		await _press(_button(row, "Put it on the map"), "Put it on the map, %d" % i)
		await _frames(10)
		if _list_texts().contains("is water in this world"):
			refused = true
			break
	_check("a drowned place is refused with the reason, and still waits", refused, _list_texts())
	await _shot("2_waiting_list_refused")
	await _close_list()
	var left := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place").size()
	_save("waiting")
	_check("open it again", await app.open_project_busy(_out.path_join("waiting.ctl")))
	_check("the open says what waits", _hint().contains("%d settlement" % left), _hint())
	await _idle()
	b = await _dock_button("WaitingListButton")
	_check("after an open the button is there", b != null and b.text.contains(str(left)), [b.text if b != null else "no button", left])
	await _press(b, "Waiting list…")
	_check("and the list", _button(_list(), "Put it on the map") != null)
	_check("a place that waited in the file can be shown", app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false).size() >= left)
	await _close_list()
	_check("n settlements kept in all", bridge.settlements().size() + left >= n, [bridge.settlements().size(), left, n])

## The ✕ of the list, on the form's own surface.
func _close_list() -> void:
	var x: Button = null
	for b in app.right_dock.find_children("*", "Button", true, false):
		if b.is_visible_in_tree() and (b.accessibility_name == "Close" if DccTheme.is_phone() else String(b.name).begins_with("CtxTabWaitingClose")):
			x = b
	await _press(x, "the list's ✕")
	await _frames(20)   # the phone's domain sheet comes back up
	_check("the ✕ closes the list", _list() == null and not app.right_dock_ctrl.waiting_list_open())

## The part of the map that no dock, sheet or bar covers, on the screen.
func _free_map() -> Rect2:
	var ins: Dictionary = app.phone_content_insets()
	var r := _rect(app.viewport).grow_individual(-ins["left"], -ins["top"], -ins["right"], 0.0)
	var dock := _rect(app.right_dock)
	if DccTheme.is_phone() and not app.phone_is_landscape():
		r.end.y = minf(r.end.y, dock.position.y)
	else:
		r.end.x = minf(r.end.x, dock.position.x)
		if app.left_dock.is_visible_in_tree():   # the tablet's, when it floats over the map
			r = r.grow_side(SIDE_LEFT, -maxf(0.0, _rect(app.left_dock).end.x - r.position.x))
	return r

## One pointer or finger on the map from `a` to `b` (the same point is a click), as the form sends it.
func _on_map(a: Vector2, b: Vector2, button := MOUSE_BUTTON_LEFT) -> void:
	await get_tree().create_timer(0.5).timeout   # two quick taps would be one double tap
	var dev := InputEvent.DEVICE_ID_EMULATION if _touch else 0
	var last := a
	for i in 10:
		var at := a.lerp(b, clampf((i - 1) / 7.0, 0.0, 1.0))
		if i == 0 or i == 9:
			if i == 0:
				var over := InputEventMouseMotion.new()
				over.position = a
				over.global_position = a
				over.device = dev
				_vp.push_input(over)
				await _frames(2)
			var e := InputEventMouseButton.new()
			e.button_index = button
			e.pressed = i == 0
			e.position = at
			e.global_position = at
			e.device = dev
			Finger.push_twin(_vp, e)
		elif a != b:
			var m := InputEventMouseMotion.new()
			m.position = at
			m.global_position = at
			m.relative = at - last
			m.device = dev
			m.button_mask = MOUSE_BUTTON_MASK_LEFT if button == MOUSE_BUTTON_LEFT else MOUSE_BUTTON_MASK_MIDDLE
			_vp.push_input(m)
			if _touch:
				var d := InputEventScreenDrag.new()
				d.position = at
				d.relative = at - last
				_vp.push_input(d)
		last = at
		await _frames(2)
	await _frames(8)

func _at(x: float, y: float) -> Vector2:
	return _rect(app.viewport).position + app.viewport.grid_to_view(x + 0.5, y + 0.5)

## FX-08c: the list lies beside the map, and the map is in use while it is open.
func beside() -> void:
	await _new_world()
	var g = bridge.world_gen
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	var lat = bridge.param_get("climate.lat_n")
	var sea = bridge.param_get("sea_level")
	bridge.param_set("climate.lat_n", 67.0)
	await _press(await _generate_button(), "Generate world")
	await _idle()
	var rd = app.right_dock_ctrl
	if not _check("the list is open", _list() != null):
		return
	var free := _free_map()
	print("FLOW note %d rows" % Cards.shown_rows(bridge.regenerate_unfitted()).size())
	print("FLOW note map %s, free of it %s, dock %s" % [_rect(app.viewport), free, _rect(app.right_dock)])
	_check("no window lies over the map", _vp.find_children("*", "Window", true, false).filter(func(w): return w.visible).is_empty())
	_check("the list does not lie over the free map, and that is most of the screen's middle", not _rect(_list()).intersects(free.grow(-1)) and free.size.x >= 300.0 and free.size.y >= 0.3 * _vp.size.y, [free, _rect(_list())])

	# Zoom, pan, pick.
	var mid := free.get_center()
	var z: float = app.viewport.zoom()
	if _touch:
		var mg := InputEventMagnifyGesture.new()
		mg.position = mid
		mg.factor = 1.6
		_vp.push_input(mg)
	else:
		for i in 4:
			var wh := InputEventMouseButton.new()
			wh.button_index = MOUSE_BUTTON_WHEEL_UP
			wh.pressed = true
			wh.position = mid
			wh.global_position = mid
			_vp.push_input(wh)
	await _frames(10)
	_check("the map zooms", app.viewport.zoom() > z * 1.2 and _list() != null, [z, app.viewport.zoom()])
	var was := _at(100, 80)
	await _on_map(mid, mid + Vector2(-60, 30) * (1.0 if not DccTheme.is_phone() else app.phone_scale()), MOUSE_BUTTON_LEFT if _touch else MOUSE_BUTTON_MIDDLE)
	_check("and pans", was.distance_to(_at(100, 80)) > 30.0 and _list() != null, [was, _at(100, 80)])
	var pick := -1
	var towns := bridge.settlements()
	for i in towns.size():   # one whose own mark the map draws there, not a hidden village
		app.viewport.move_view_to(towns[i]["x"], towns[i]["y"], mid - _rect(app.viewport).position)
		var p := _at(towns[i]["x"], towns[i]["y"])
		var under: Dictionary = app.viewport.overlay.marker_at(app.viewport.overlay.get_global_transform_with_canvas().affine_inverse() * p)
		if free.grow(-30).has_point(p) and under == {"kind": "settlement", "id": i}:
			pick = i
			break
	if _check("premise: a town on the free map", pick >= 0):
		var p := _at(towns[pick]["x"], towns[pick]["y"])
		await _on_map(p, p)
		_check("a town is picked, and the list stays", app.selection.get("kind", "") == "settlement" and _list() != null, [app.selection, pick, p])

	# A row shows its place: the first, and the last of the list after scrolling there.
	if DccTheme.is_phone() and not app.phone_is_landscape():
		_put_card_away()
		var head := _rect(app.right_dock_title).get_center()
		await _on_map(head, head)
		_check("a tap on its header raises the list to read it", _rect(app.right_dock).size.y > 0.7 * _vp.size.y and _list() != null, _rect(app.right_dock))
	var before: Dictionary = app.selection.duplicate()
	var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
	for i in [0, rows.size() - 1]:
		_put_card_away()
		var hit: Button = rd._waiting_col.find_children("ShowPlace*", "", true, false)[i]
		await _press(hit, "the row of " + rows[i]["name"])
		await _frames(10)
		var scrolled: int = rd._waiting_scroll.scroll_vertical
		var at := _at(rows[i]["x"], rows[i]["y"])
		_check("its place is on the free map and ringed", _free_map().has_point(at) and app.viewport.tool_overlay.place_ring == Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5), [at, _free_map(), app.viewport.tool_overlay.place_ring])
		if DisplayServer.get_name() != "headless":
			await RenderingServer.frame_post_draw
			var ink := _vp.get_texture().get_image().get_pixelv(Vector2i(at + Vector2(14.0 * (app.phone_scale() if DccTheme.is_phone() else 1.0), 0.0)))
			_check("the ring is drawn", absf(ink.r - 0.878) + absf(ink.g - 0.639) + absf(ink.b - 0.290) < 0.25, ink)
		_check("the map has its room", _free_map().size.y >= 0.3 * _vp.size.y, _free_map())
		_check("the row is marked, the list where it was, the selection too", rd._waiting_chosen == "place %s" % rows[i]["id"] and app.selection == before and rd._waiting_scroll.scroll_vertical == scrolled and (i == 0 or scrolled > 0), [rd._waiting_chosen, app.selection, scrolled])
	await _shot("7_a_place_shown")

	# A town put down by a click while the list is open.
	app.arm_tool("settlement")
	await _frames()
	var n := bridge.settlements().size()
	free = _free_map()
	## Not on a button the shell floats over the map: the press would be the button's, and the popup it opens takes every
	## later tap (the phone at density 2.8125 opened LAYERS so, RR-2 dry run 2026-12-28).
	var held := _vp.find_children("*", "BaseButton", true, false).filter(func(b): return b.is_visible_in_tree()).map(_rect)
	for t in bridge.settlements():
		for d in range(5, 40, 3):
			var q := _at(t["x"] + d, t["y"])
			if bridge.settlements().size() == n and free.grow(-20).has_point(q) and not held.any(func(r): return r.has_point(q)) and bridge.settlements().all(func(o): return Vector2(o["x"], o["y"]).distance_to(Vector2(t["x"] + d, t["y"])) > 4.0):
				await _on_map(q, q)
	_check("a click puts a town down, and the list stays", bridge.settlements().size() == n + 1 and _list() != null, [n, bridge.settlements().size()])
	await _shot("8_a_town_placed")
	app.arm_tool("inspect")
	await _frames()

	# The phone turned with the list open, and turned back.
	if DccTheme.is_phone():
		await _press(rd._waiting_col.find_children("ShowPlace*", "", true, false)[20], "a row far down")
		rd._waiting_refused[-1] = "a reason that stays"
		var top: Vector2 = rd._waiting_top() if rd.has_method("_waiting_top") else Vector2(-1, 0)
		var chosen: String = rd._waiting_chosen
		for i in 2:
			_vp.size = Vector2i(_vp.size.y, _vp.size.x)
			get_tree().root.size_changed.emit()   # what the shell listens to: here it lives in a viewport of the probe's
			await get_tree().create_timer(1.5).timeout
			var side := _rect(app.right_dock)
			_check("turned: the list is there, on the screen, and not over the free map", _list() != null and Rect2(Vector2.ZERO, _vp.size).grow(1).encloses(side) and not side.intersects(_free_map().grow(-1)) and _free_map().get_area() > 0.25 * _vp.size.x * _vp.size.y, [i, side, _free_map()])
			var now: Vector2 = rd._waiting_top() if rd.has_method("_waiting_top") else Vector2(rd._waiting_scroll.scroll_vertical, 0)
			_check("turned: at the same entry, the row marked and ringed on the free map, the reasons kept", absf(now.x + now.y - top.x - top.y) < 0.6 and top.x > 10 and rd._waiting_chosen == chosen
				and _free_map().has_point(_rect(app.viewport).position + app.viewport.grid_to_view(app.viewport.tool_overlay.place_ring.x, app.viewport.tool_overlay.place_ring.y)) and rd._waiting_refused.has(-1),
				[i, top, now, chosen, rd._waiting_chosen, app.viewport.tool_overlay.place_ring, rd._waiting_refused])
		mid = _free_map().get_center()

	# Something else wants the dock: a measurement.
	rd._waiting_scroll.scroll_vertical = 900
	await _frames()
	var scroll_was: int = rd._waiting_scroll.scroll_vertical
	app.arm_tool("measure")
	await _on_map(mid, mid)
	await _on_map(mid + Vector2(40, 0), mid + Vector2(40, 0))
	_check("a measurement is shown", rd._context == "measure" and _list() == null, [rd._context, rd._tab])
	app.arm_tool("inspect")
	await _frames()
	if DccTheme.is_phone():
		app.phone_hide_right_sheet()
		await _press(await _dock_button("WaitingListButton"), "Waiting list…")
		_check("the button brings the list back", _list() != null)
	else:
		await _press(app.right_dock.find_child("CtxTabWaiting", true, false), "the WAITING tab")
		_check("the tab brings the list back where it was", _list() != null and scroll_was == 900 and rd._waiting_scroll.scroll_vertical == scroll_was, [scroll_was, rd._waiting_scroll.scroll_vertical])
		# The dock put away and taken out again.
		for i in 2:
			app._toggle_dock(false)
			await _frames()
			_check("collapsed or open, one thing in the dock", not app._right_dock_scroll.is_visible_in_tree() and (_list() != null) == (i == 1), [i, app._right_dock_scroll.visible])
	await _close_list()
	_check("the ring goes with it", app.viewport.tool_overlay.place_ring == Vector2.INF)
	_check("and what was there before is back", app._right_dock_scroll.visible)

	# The world as it was: nothing waits, so a list that is open has nothing to say.
	await _press(await _dock_button("WaitingListButton"), "Waiting list…")
	_check("premise: it is open again", _list() != null)
	# More waits under a higher sea; with the old sea fewer again, and none that was not there before: nothing opens it afresh.
	for level in [0.6, sea]:
		bridge.param_set("sea_level", level)
		bridge.generate(app.new_world_dialog.generate_request())   # the phone's button lies under the list
		await _idle()
		var now := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place").size()
		var drawn: int = rd._waiting_col.find_children("WaitingPlace*", "", true, false).size()
		_check("a run while it is open: it lists the world that is there now, sea %.2f" % level, _list() != null and drawn == now and now > 0, [now, drawn])
	bridge.param_set("climate.lat_n", lat)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	_check("a run after which nothing waits closes it", Cards.shown_rows(bridge.regenerate_unfitted()).is_empty() and not rd.waiting_list_open(), bridge.regenerate_unfitted())

## The information card that a click on a town opens, as before (Ruling EW).
func _put_card_away() -> void:
	if app.context_broker.card != null:
		app.context_broker.card.hide()

## Checker's faults 1 and 9: the report names an icon by its place in the list, and deleting one deals the places anew.
func marks() -> void:
	await _new_world()
	var g = bridge.world_gen
	g.load_asset_pack(_arg("--fixtures").path_join("cartalith-assets/tests/fixtures/reference_pack.zip"))
	for i in 4:   # on towns: dry now
		var t: Dictionary = g.get_settlements()[i * 3 + 1]
		g.icon_arm("feature", 0, 1.0, 0.0, 0.0)
		g.icon_place(t["x"], t["y"])
		g.poi_add(float(t["x"]), float(t["y"]), "ruin", "Ruin %d" % i)
	var sea = bridge.param_get("sea_level")
	bridge.param_set("sea_level", 0.85)   # above all four towns; at 0.62 only one drowns since the new generation order (SW-1)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	if app.right_dock_ctrl.waiting_list_open() == false:
		app.open_waiting_list()
		await _frames(10)
	# Each row's place, asked as a press asks it; the four icons as they were, by the row that names them.
	var place := func(kind: String) -> Array:
		return bridge.regenerate_unfitted().filter(func(r): return r["kind"] == kind).map(func(r): return Cards.place_of(bridge, r))
	var own: Array = bridge.icon_list().map(func(q): return Vector2(q["x"], q["y"]))
	if not _check("premise: four icons and four ruins under water", own.size() == 4 and place.call("icon") == own and place.call("poi").size() == 4, [own, place.call("icon"), place.call("poi")]):
		return
	var hits := func() -> int: return app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false).size()
	var n: int = hits.call()
	var third: Button = app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false).filter(func(b): return b.accessibility_name.contains("Map icon"))[2]
	await _press(third, "the third icon's row")
	_check("it rings the third icon, on its point", app.viewport.tool_overlay.place_ring == own[2], [app.viewport.tool_overlay.place_ring, own])
	bridge.icon_delete(0)
	await _frames(10)
	_check("the first icon deleted: its row shows nothing, the others their own", place.call("icon") == [Vector2.INF, own[1], own[2], own[3]], [place.call("icon"), own])
	_check("and its row is not pressable, the ring stays", hits.call() == n - 1 and app.viewport.tool_overlay.place_ring == own[2], [n, hits.call()])
	bridge.icon_move(1, own[2].x + 3.0, own[2].y)
	await _frames(10)
	_check("the third icon moved: row and ring go with it", place.call("icon")[2] == own[2] + Vector2(3, 0) and app.viewport.tool_overlay.place_ring == own[2] + Vector2(3, 0), [place.call("icon"), app.viewport.tool_overlay.place_ring])
	app.undo_last()
	await _frames(10)
	_check("the move taken back: row and ring too", place.call("icon")[2] == own[2] and app.viewport.tool_overlay.place_ring == own[2], [place.call("icon"), app.viewport.tool_overlay.place_ring])
	app.redo_last()
	await _frames(10)
	_check("and made again", place.call("icon")[2] == own[2] + Vector2(3, 0) and app.viewport.tool_overlay.place_ring == own[2] + Vector2(3, 0), [place.call("icon"), app.viewport.tool_overlay.place_ring])
	bridge.icon_delete(1)
	await _frames(10)
	_check("and deleted: no ring without its row", app.viewport.tool_overlay.place_ring == Vector2.INF and app.right_dock_ctrl._waiting_chosen == "", app.viewport.tool_overlay.place_ring)
	app.undo_last()
	await _frames(10)
	_check("brought back by Undo: its row shows it again", place.call("icon")[2] == own[2] + Vector2(3, 0) and hits.call() == n - 1, [place.call("icon"), n, hits.call()])
	bridge.poi_delete(1)
	await _frames(10)
	_check("a ruin deleted: its row shows nothing and is not pressable", place.call("poi")[1] == Vector2.INF and place.call("poi").count(Vector2.INF) == 1 and hits.call() == n - 2, [place.call("poi"), n, hits.call()])
	app.right_dock_ctrl.close_waiting_list()
	bridge.param_set("sea_level", sea)

## A world whose edited settlements lose their place under a colder north; the list opens by itself.
func _waiting_world() -> void:
	app.arm_tool("inspect")
	await _new_world()
	for i in bridge.settlements().size():
		bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
	bridge.param_set("climate.lat_n", 67.0)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	_check("premise: the list is open with many rows", app.right_dock_ctrl.waiting_list_open() and Cards.shown_rows(bridge.regenerate_unfitted()).size() > 30)

## The window at another size, as the shell hears of it; another form when it is one.
func _resize(to: Vector2i) -> void:
	_vp.size = to
	get_tree().root.size_changed.emit()
	await get_tree().create_timer(2.5).timeout
	await _frames(20)

## Whether the place the list has ringed lies on the free map.
func _ring_free() -> bool:
	var at: Vector2 = app.viewport.tool_overlay.place_ring
	return at != Vector2.INF and _free_map().has_point(_rect(app.viewport).position + app.viewport.grid_to_view(at.x, at.y))

## The entry at the waiting list's top as the screen shows it: its index, plus the part of it above the top.
func _top_row() -> float:
	var top: float = _rect(app.right_dock_ctrl._waiting_scroll).position.y
	for c in app.right_dock_ctrl._waiting_col.get_children():
		var r := _rect(c)
		if r.end.y > top:
			return float(c.get_index()) + clampf((top - r.position.y) / maxf(r.size.y, 1.0), 0.0, 1.0)
	return -1.0

## Checker's fault 2: a change of form closed the list and could leave its ring on the map.
func form() -> void:
	await _waiting_world()
	var home := _vp.size
	var other := Vector2i(1280, 800) if DccTheme.is_phone() else Vector2i(393, 852)
	await _press(app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false)[20], "a row far down")
	var chosen: String = app.right_dock_ctrl._waiting_chosen
	app.right_dock_ctrl._waiting_refused[-1] = "a reason that stays"
	var first := _top_row()
	for to in [other, home]:
		var was := DccTheme.is_phone()
		if _touch:
			await _resize(to)
			_check("premise: another form", DccTheme.is_phone() != was, _vp.size)
		else:
			await app._remount_composition()   # a desktop keeps its form; mounted again it goes the same way
			await _frames(20)
		var rd = app.right_dock_ctrl
		_check("the list is open, far down, its row marked, its ring on the free map, the reasons kept", _list() != null and rd._waiting_chosen == chosen and rd._waiting_scroll.scroll_vertical > 1000 and _ring_free() and rd._waiting_refused.has(-1),
			[_vp.size, rd.waiting_list_open(), rd._waiting_chosen, rd._waiting_scroll.scroll_vertical if _list() != null else "no list", app.viewport.tool_overlay.place_ring, _free_map(), rd._waiting_refused])
		# It drifted by two entries at the tablet's first change: the old form was measured already laid out in the new size.
		_check("the same entry is at the list's top after the change", absf(_top_row() - first) <= 1.0, [first, _top_row()])
	# Many changes one after another, faster than the shell lays itself out as well: at the same entry in the end.
	if _touch:
		var top: Vector2 = app.right_dock_ctrl._waiting_top()
		for gap in [0.45, 0.12, 0.0]:
			for s in [Vector2i(393, 852), Vector2i(852, 393), Vector2i(1280, 800), Vector2i(852, 393), Vector2i(393, 852), Vector2i(1280, 800), home]:
				_vp.size = s
				get_tree().root.size_changed.emit()
				await get_tree().create_timer(maxf(gap, 0.001)).timeout
			await get_tree().create_timer(4.0).timeout
		var there: Vector2 = Vector2.ZERO
		for c in app.right_dock_ctrl._waiting_col.get_children():   # measured on the screen, not asked of the dock
			if there == Vector2.ZERO and _rect(c).end.y > _rect(app.right_dock_ctrl._waiting_scroll).position.y:
				there = Vector2(c.get_index(), 0)
		_check("and the map is fitted to its view", app.viewport.overlay.size == app.viewport.size, [app.viewport.overlay.size, app.viewport.size])
		_check("after 21 changes of form the list is where it was", absf(there.x - top.x) <= 1.0 and top.x > 5, [top, there])
	if not DccTheme.is_phone():
		# Behind another tab, and closed from behind one.
		app.right_dock_ctrl.show_tab("inspect")
		await app._remount_composition()
		await _frames(20)
		_check("a list behind another tab is still there, behind it", app.right_dock_ctrl.waiting_list_open() and _list() == null and app._right_dock_scroll.is_visible_in_tree())
		await _press(app.right_dock.find_child("CtxTabWaiting", true, false), "the WAITING tab")
		_check("and comes to the front", _list() != null)
		var ladder := Node.new()
		add_child(ladder)
		app.right_dock_ctrl.host_events(ladder)
		app.right_dock_ctrl.close_waiting_list()
		app.right_dock_ctrl.release_events(ladder)
		ladder.queue_free()
		await app._remount_composition()
		await _frames(20)
		_check("closed from behind EVENTS it stays closed", not app.right_dock_ctrl.waiting_list_open() and app._right_dock_scroll.is_visible_in_tree())
		app.right_dock_ctrl.show_tab("ask")
		app.open_waiting_list()
		await app._remount_composition()
		await _frames(20)
		app.right_dock_ctrl.close_waiting_list()
		_check("the tab from before the list comes back, also after a change", app.right_dock_ctrl.current_tab() == "ask", app.right_dock_ctrl.current_tab())
		app.right_dock_ctrl.show_tab("inspect")
	else:
		app.right_dock_ctrl.close_waiting_list()
	_check("no list, no ring", app.viewport.tool_overlay.place_ring == Vector2.INF)

## Checker's faults 6 and 7: with little map left a press zoomed far in and still showed nothing, and a pinned left dock hid the place.
func small() -> void:
	await _waiting_world()
	var home := _vp.size
	var rd = app.right_dock_ctrl
	rd.close_waiting_list()
	if DccTheme.is_phone():
		app.select_domain_mode("civilization", "settlements")
	for s in [Vector2i(320, 568), Vector2i(568, 320), Vector2i(360, 640)] if DccTheme.is_phone() else ([Vector2i(1000, 700), Vector2i(920, 640)] if _touch else [Vector2i(1024, 600), home]):
		await _resize(s)
		rd = app.right_dock_ctrl   # another bar at this width is another dock
		app.open_waiting_list()
		await get_tree().create_timer(0.8).timeout
		if _touch and not DccTheme.is_phone():
			if app.is_dock_collapsed("left"):
				app._toggle_dock(true)
			app._left_pin.button_pressed = true
			await _frames(10)
		var free := _free_map()
		var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
		for zoomed in [false, true]:
			app.viewport.reset_view()
			if zoomed:
				app.viewport.zoom_step(12.0)
			await _frames(4)
			var z: float = app.viewport.zoom()
			var off := []
			for r in rows:
				rd._show_waiting_place(r)
				if not free.has_point(_at(r["x"], r["y"])):
					off.append([r["name"], _at(r["x"], r["y"])])
			_check("%s, zoom %.1f: every place on the free map, at the zoom the user has" % [s, z], off.is_empty() and is_equal_approx(app.viewport.zoom(), z), [off.size(), rows.size(), off.slice(0, 2), free, app.viewport.zoom()])
		if _touch and not DccTheme.is_phone():
			app._left_pin.button_pressed = false
		rd.close_waiting_list()
	await _resize(home)

## Checker's fault 5: in the 3D view a row's press showed nothing. Windowed only: without a renderer there is no 3D view.
func threed() -> void:
	if DisplayServer.get_name() == "headless":
		print("FLOW note threed needs a window")
		return
	await _waiting_world()
	app.viewport.reset_view()   # from far above, where the camera has least room
	await _frames()
	app.viewport.set_3d(true)
	await get_tree().create_timer(3.0).timeout
	var v = app.viewport.view3d()
	if not _check("premise: 3D shows", app.viewport.is_3d() and v.draws_terrain()):
		app.viewport.set_3d(false)
		return
	var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
	var hits: Array = app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false)
	print("FLOW note 3D card %s, free map %s, %d rows pressable" % [v.card_rect(), _free_map(), hits.size()])
	if hits.is_empty():
		_check("no row is pressable: the 3D view's card leaves no map beside the list", DccTheme.is_phone() and _free_map().size.y - v.card_rect().end.y + _free_map().position.y < 48.0, [v.card_rect(), _free_map()])
		app.viewport.set_3d(false)
		await _frames(10)
		_check("and in 2D they are again", app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false).size() == rows.size())
		app.right_dock_ctrl.close_waiting_list()
		return
	for i in [0, 40]:
		await _press(app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false)[i], "a row in 3D")
		await get_tree().create_timer(1.5).timeout
		await RenderingServer.frame_post_draw
		var im := _vp.get_texture().get_image()
		var at: Vector2 = _rect(v).position + v.project_cell(Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5))
		var ink := 0
		for a in 32:   # round the ring, as drawn
			var p: Vector2 = at + Vector2.from_angle(a * TAU / 32.0) * 14.0 * v._unit
			if Rect2(Vector2.ZERO, _vp.size).has_point(p):
				var c := im.get_pixelv(Vector2i(p))
				ink += int(absf(c.r - 0.878) + absf(c.g - 0.639) + absf(c.b - 0.290) < 0.25)
		_check("row %d: ringed in 3D, on the free map, and still in 3D" % i, app.viewport.is_3d() and _free_map().has_point(at) and not v.card_rect().has_point(at) and ink >= 28, [at, _free_map(), ink])
	## The 3D card is rewritten when the test ends and again whenever tiles land: a frame taken before both are over shows
	## the times the app measured where `Kit.steady` had just replaced them.
	while app.viewport.view3d().busy():
		await get_tree().process_frame
	await app.viewport.view3d()._await_terrain_settled(20.0)
	await _shot("9_in_3d")
	# At the map's edges, from far above and from low down: at one press.
	for low in [false, true]:
		app.viewport.view3d().frame_world()
		if low:
			v._vcam.pitch = deg_to_rad(18.0)
			for i in 6:
				app.viewport.zoom_step(1.5)
		await _frames(20)
		var dist: float = v._vcam.dist
		for k in [["x", 1], ["x", -1], ["y", 1], ["y", -1]]:
			var e := 0
			for i in rows.size():
				if rows[i][k[0]] * k[1] < rows[e][k[0]] * k[1]:
					e = i
			app.right_dock_ctrl._show_waiting_place(rows[e])
			await get_tree().create_timer(1.0).timeout
			var at: Vector2 = _rect(v).position + v.project_cell(Vector2(rows[e]["x"] + 0.5, rows[e]["y"] + 0.5))
			_check("%s, the row at the edge %s: in sight, the camera no nearer" % ["low" if low else "high", k], _free_map().has_point(at) and not v.card_rect().has_point(at) and v._vcam.dist > dist * 0.95, [at, _free_map(), v.card_rect(), dist, v._vcam.dist])
	app.right_dock_ctrl._show_waiting_place(rows[40])
	app.viewport.set_3d(false)
	await get_tree().create_timer(1.0).timeout
	_check("back in 2D the place is on the free map, ringed", _ring_free() and app.viewport.tool_overlay.place_ring == Vector2(rows[40]["x"] + 0.5, rows[40]["y"] + 0.5), app.viewport.tool_overlay.place_ring)
	app.right_dock_ctrl.close_waiting_list()

## Checker's fault 8.
func planner() -> void:
	await _waiting_world()
	var hits := func() -> int: return app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false).size() if app.right_dock_ctrl.waiting_list_open() else 0
	await _press(app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false)[0], "a row")
	var n: int = hits.call()
	app.open_journey_planner()
	await _frames(40)
	_check("rows are pressable only while the map shows", hits.call() == (n if app.viewport.visible and _list() != null else 0), [n, hits.call(), app.viewport.visible, _list() != null])
	app.select_domain_mode("world", "a")
	app.arm_tool("inspect")
	await _frames(40)
	if app.right_dock_ctrl.waiting_list_open():
		_check("the map back: pressable again, the same row marked", app.viewport.visible and hits.call() == n and app.right_dock_ctrl._waiting_chosen != "", [app.viewport.visible, n, hits.call()])
	app.right_dock_ctrl.close_waiting_list()
	_check("no list, no ring", app.viewport.tool_overlay.place_ring == Vector2.INF)

## What the checker's surviving mutants showed that nothing held.
func rest() -> void:
	await _waiting_world()
	var rd = app.right_dock_ctrl
	# The phone's sheet header: one tap high on a selection and with the list. It was 115 dp at density 2.8, scaled twice.
	if DccTheme.is_phone():
		var head: Control = app.right_dock_title.get_parent()
		for listed in [false, true]:
			if listed:
				app.open_waiting_list()
			else:
				rd.close_waiting_list()
			await _frames(10)
			_check("the sheet's header is one tap high%s" % (" with the list" if listed else ""), head.size.y == app.phone_tap(44),
				[head.size.y, head.get_combined_minimum_size().y, app.phone_tap(44)])
	# Old refusals.
	var sea = bridge.param_get("sea_level")
	bridge.param_set("sea_level", 0.6)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	for r in Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(q): return q["kind"] == "place"):
		rd._put_waiting(int(r["id"]))
	await _frames(10)
	_check("premise: something was refused", not rd._waiting_refused.is_empty() and _list_texts().contains("Not possible"))
	bridge.param_set("sea_level", sea)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	_check("another run: the old refusals are gone", rd.waiting_list_open() and rd._waiting_refused.is_empty() and not _list_texts().contains("Not possible"), rd._waiting_refused.size())
	# A failed run, and another world.
	rd._show_waiting_place(Cards.shown_rows(bridge.regenerate_unfitted())[0])
	OS.set_environment("CARTALITH_FAIL_AT", "replay")
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	_check("a failed run ends the list and its ring", bridge.regenerate_held() and not rd.waiting_list_open() and app.viewport.tool_overlay.place_ring == Vector2.INF, [bridge.regenerate_held(), rd.waiting_list_open()])
	_card("The world could not be made").hide()
	bridge.regenerate_again()
	await _idle()
	app.open_waiting_list()
	await _frames(10)
	_check("premise: open again", rd.waiting_list_open())
	await _new_world()
	_check("another world ends the list", not rd.waiting_list_open())
	# The narrow tablet's floating dock: pinned by the list, let go with it; a pin of the user's stays.
	if _touch and not DccTheme.is_phone():
		var home := _vp.size
		await _resize(Vector2i(920, 640))
		rd = app.right_dock_ctrl
		_check("premise: the right dock floats", app._right_floating)
		app.open_waiting_list()
		await _frames(10)
		_check("the list pins the dock", app._right_pinned)
		rd.close_waiting_list()
		await _frames(5)
		_check("and lets go of it at its end", not app._right_pinned and not app._right_pin.button_pressed)
		app._right_pin.button_pressed = true
		app.open_waiting_list()
		rd.close_waiting_list()
		_check("a pin of the user's own stays", app._right_pinned)
		app._right_pin.button_pressed = false
		await _resize(home)

## The project's picture with a place ringed is the one without: the same but for a pixel's rounding.
func picture() -> void:
	if DisplayServer.get_name() == "headless":
		print("FLOW note picture needs a window")
		return
	await _waiting_world()
	await _press(app.right_dock_ctrl._waiting_col.find_children("ShowPlace*", "", true, false)[3], "a row")
	app.viewport.zoom_step(1.3)
	app.right_dock_ctrl._show_waiting_place(Cards.shown_rows(bridge.regenerate_unfitted())[3])
	await get_tree().create_timer(4.0).timeout   # the map's sharper tiles
	var pics := []
	for i in 2:
		var im := Image.new()
		_check("premise: a picture", im.load_png_from_buffer(app._capture_preview_png()) == OK)
		pics.append(im)
		if i == 0:
			await _frames(5)
			await RenderingServer.frame_post_draw
			var at: Vector2 = _rect(app.viewport).position + app.viewport.grid_to_view(app.viewport.tool_overlay.place_ring.x, app.viewport.tool_overlay.place_ring.y)
			var ink := _vp.get_texture().get_image().get_pixelv(Vector2i(at + Vector2(14.0 * (app.phone_scale() if DccTheme.is_phone() else 1.0), 0.0)))
			_check("the ring is on the map, also after the picture was taken", absf(ink.r - 0.878) + absf(ink.g - 0.639) + absf(ink.b - 0.290) < 0.25, ink)
			app.viewport.tool_overlay.set_place_ring(Vector2.INF)   # the list stays: on a phone its sheet lies in the picture
			await _frames(5)
	var other := 0
	var ringed := 0
	for y in pics[0].get_height():
		for x in pics[0].get_width():
			var c: Color = pics[0].get_pixel(x, y)
			if absf(c.get_luminance() - pics[1].get_pixel(x, y).get_luminance()) > 0.05:
				other += 1
				ringed += int(absf(c.r - 0.878) + absf(c.g - 0.639) + absf(c.b - 0.290) < 0.5)
	_check("no ring in the project's picture", ringed == 0, [ringed, other, pics[0].get_size()])
	app.right_dock_ctrl.close_waiting_list()

func making() -> void:
	await _new_world()
	if _touch:   # a script error here is a failure too: `flow.sh` prints it, and `mutants.py` counts it
		var home := _vp.size
		bridge.generate(app.new_world_dialog.generate_request())
		await _frames(2)
		_check("premise: a world is being made", bridge.generating)
		_vp.size = Vector2i(home.y, home.x)
		get_tree().root.size_changed.emit()
		await _idle()
		await get_tree().create_timer(1.5).timeout
		_check("turned during it: the age of the ground reads as the engine has it", app._world_workspace()._geo_age_note.text != "", app._world_workspace()._geo_age_note.text)
		await _resize(home)

## Checker's fault 3: the cells in the rows turn with the map, and made every row look new.
func turned() -> void:
	await _new_world({"world": true}, 128)
	for i in bridge.settlements().size():
		bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
	var sea = bridge.param_get("sea_level")
	bridge.param_set("sea_level", 0.6)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	var rd = app.right_dock_ctrl
	var was := bridge.regenerate_unfitted().map(func(r): return [r["kind"], r.get("id"), r["reason"]])
	_check("premise: the list opened by itself", rd.waiting_list_open() and was.size() > 2, was.size())
	rd.close_waiting_list()
	var off := [0]
	bridge.world_turned.connect(func(o): off[0] = o, CONNECT_ONE_SHOT)
	app._do_center_landmasses()
	await _idle()
	await _press(_button(_card("The map is centered"), "Regenerate now"), "Regenerate now")
	await _idle()
	var now := bridge.regenerate_unfitted().map(func(r): return [r["kind"], r.get("id"), r["reason"]])
	_check("premise: it turned, and nothing waits that did not before", off[0] != 0 and now.size() > 2 and now.all(func(r): return r in was), [off, was.size(), now.size()])
	_check("nothing new: the list stays shut", not rd.waiting_list_open())
	rd.close_waiting_list()
	bridge.param_set("sea_level", sea)

func fail() -> void:
	await _new_world()
	await _everything()
	var town := _bookmarked()
	await _pick_stop(3)
	var stop := _stop()
	var before := _save("fail_before")
	app.current_project_path = _out.path_join("fail_before.ctl")
	OS.set_environment("CARTALITH_FAIL_AT", "replay")
	await _press(await _generate_button(), "Generate world")
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	var d := _card("The world could not be made")
	_check("the user is told", _texts(d).contains("Your work is safe, but only while Cartalith stays open"), _texts(d))
	_check("there is no world on the map, and it cannot be saved", not bridge.has_world and bridge.regenerate_held() and not bridge.save_project(_out.path_join("never.ctl")))
	await _shot("3_after_a_failed_run")
	await _press(_button(d, "Not now"), "Not now")
	var opened := [null]
	var open := func(): opened[0] = await app.open_project_busy(_out.path_join("same_before.ctl"))
	open.call()
	await _frames(20)
	d = _card("Open project")
	_check("opening another asks first", _texts(d).contains("It is lost if you go on"), _texts(d))
	await _shot("3_before_opening_another")
	await _press(_button(d, "Cancel"), "Cancel")
	await _idle()
	_check("Cancel opens nothing and keeps the work", opened[0] == false and bridge.regenerate_held(), opened)
	# Asked first, because a shell that would quit takes this probe along, with exit code 0.
	if not _check("closing the app does not simply close it", not app._would_quit_immediately()):
		return
	open = func(): opened[0] = await app.open_recent_project(_out.path_join("same_before.ctl"))
	open.call()
	await _frames(20)
	d = _card("Open project")
	_check("so does the other way to open one", _texts(d).contains("It is lost if you go on"), _texts(d))
	await _press(_button(d, "Cancel"), "Cancel")
	_check("and Cancel opens nothing there either", opened[0] == false and bridge.regenerate_held(), opened)
	app._close_requested()
	await _frames(10)
	d = _card("Exit Cartalith")
	_check("closing the app asks first", _texts(d).contains("It is lost if you go on") and _button(d, "Discard and exit") != null, _texts(d))
	await _press(_button(d, "Cancel"), "Cancel")
	app._import_heightmap_at(_out.path_join("a_picture.png"))
	await _frames(10)
	_check("an import asks first", _texts(_card("Import heightmap")).contains("It is lost if you go on"))
	await _press(_button(_card("Import heightmap"), "Cancel"), "Cancel")
	app.new_world_dialog._on_create()
	await _frames(10)
	d = _card("New world")
	_check("a new world asks first", _texts(d).contains("It is lost if you go on"), _texts(d))
	await _press(_button(d, "Generate again"), "Generate again")
	await _idle()
	_check("generating again brings the world back", bridge.has_world and not bridge.regenerate_held())
	var after := _save("fail_after")
	_check("with everything in it", _differ(before, after).is_empty(), _differ(before, after))
	_check("and the stop picked for a journey", _stop() == stop and stop.size() == 4, [_stop(), stop])
	_check("the bookmark, the measurement and the file too", _bookmarked() == town and app.right_dock_ctrl._saved_measurements.size() == 1 and app.current_project_path.ends_with("fail_before.ctl"), [_bookmarked(), town])

func center() -> void:
	await _new_world({"world": true}, 128)
	await _everything()
	var town := _bookmarked()
	var from: PackedVector2Array = app.right_dock_ctrl._saved_measurements[0]["points"].duplicate()
	# As right after Save measurement: the open chain and the saved one are one array.
	GlobalTools._measure_points = app.right_dock_ctrl._saved_measurements[0]["points"]
	var towns := bridge.settlements().map(func(s): return [s["tid"], s["name"], s["x"]])
	await _press(await _dock_button_text("Center landmasses"), "Center landmasses")
	var d := _card("Center landmasses")
	var said := _texts(d)
	_check("the question says what happens", said.contains("moves with the land") and said.contains("Settlements, roads and borders leave the map") and said.contains("no longer be undone"), said)
	await _shot("4_center_landmasses")
	await _press(_button(d, "Cancel"), "Cancel")
	_check("Cancel turns nothing", bridge.settlements().size() == towns.size())
	await _press(await _dock_button_text("Center landmasses"), "Center landmasses")
	var seen := [0]
	bridge.world_turned.connect(func(o): seen[0] = o, CONNECT_ONE_SHOT)
	await _press(_button(_card("Center landmasses"), "Center the map"), "Center the map")
	await _idle()
	var off: int = seen[0]
	d = _card("The map is centered")
	_check("it turned, and the settlements are away", off != 0 and bridge.settlements().is_empty() and _texts(d).contains("come back when you regenerate"), off)
	await _shot("4_centered")
	var now: PackedVector2Array = app.right_dock_ctrl._saved_measurements[0]["points"]
	_check("the saved measurement turned with the land", is_equal_approx(now[0].x, fposmod(from[0].x - off, 256.0)), [now, from, off])
	await _press(_button(d, "Regenerate now"), "Regenerate now")
	await _idle()
	var back := bridge.settlements().map(func(s): return [s["tid"], s["name"], posmod(int(s["x"]) + off, 256)])
	_check("the settlements are back on their land, as edited", back == towns.map(func(s): return [s[0], s[1], int(s[2])]), [back, towns])
	_check("the bookmark names its town again", _bookmarked() == town, [_bookmarked(), town])
	await _press(await _dock_button_text("Center landmasses"), "Center landmasses")
	await _press(_button(_card("Center landmasses"), "Center the map"), "Center the map")
	await _idle()
	_check("a second time there is nothing to turn, and nothing leaves", bridge.settlements().size() == towns.size() and _card("The map is centered") == null, bridge.settlements().size())
	_check("the bookmark still names its town", _bookmarked() == town, [_bookmarked(), town])

func _dock_button_text(t: String) -> Button:
	await _generate_button()
	for b in app.find_children("*", "Button", true, false):
		if b.is_visible_in_tree() and b.text.to_lower() == t.to_lower():
			return b
	return null

func other() -> void:
	await _new_world()
	await _everything()
	app.new_world_dialog.seed_input.value = SEED + 1
	await _frames()
	var b := await _generate_button()
	_check("another seed locks a sculpted world", b.disabled and bridge.generate_locked() and ww._gen_lock_cb.visible)
	_check("the box says what is lost", ww._gen_lock_cb.text == "I understand my sculpting is lost", ww._gen_lock_cb.text)
	bridge.set_generate_unlocked(true)
	await _frames()
	var epoch := bridge.world_epoch
	await _press(b, "Generate world")
	var d := _card("Regenerate this world?")
	var said := _texts(d)
	_check("colour marks lie at their kilometres over any world, so they are not named", not said.contains("colour mark"), said)
	_check("it says why, and what is lost", said.contains("The seed is different, so this is another world.") and said.contains("1 label") and said.contains("1 saved journey") and said.contains("settlements you changed"), said)
	await _shot("5_another_seed")
	await _press(_button(d, "Cancel"), "Cancel")
	_check("Cancel keeps the world", bridge.world_epoch == epoch and bridge.label_list().size() > 0)
	app.new_world_dialog.seed_input.value = SEED
	await _frames()
	_check("its own seed again: no lock", not bridge.generate_locked() and not ww._gen_btn.disabled)

## One settlement picked for the planner's "Start here", through the app's own selection.
func _pick_stop(i: int) -> void:
	app.select("settlement", i)
	await _frames(3)
	app.journey_planner_view._stop_start()

## The one stop picked, as `[name, x, y, the row it names in the engine's list]`; `[]` for none or several. The row is found
## by the name the engine gives it, so a stop that names another town's row does not compare equal.
func _stop() -> Array:
	var held: Array = app.journey_planner_view._stops_draft
	if held.size() != 1:
		return []
	var i := int(held[0]["index"])
	var towns := bridge.settlements()
	return [held[0]["name"], int(held[0]["x"]), int(held[0]["y"]), towns[i]["name"] if i >= 0 and i < towns.size() else ""]

## Everything here was lost without a word (checker's fault F3), and alone on a world, so nothing else raises the question.
func unsaid() -> void:
	var lone := {
		"1 painted stroke not committed yet": func(g):
			g.paint_set_layer("biome")
			g.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
			g.paint_stroke_at(60, 60),
		"1 border stroke not committed yet": func(g): g.civ_territory_paint_at(60.0, 60.0, 2, 4.0, false),
		"1 road or path you began": func(g):
			g.way_begin("track")
			g.way_append_point(60.0, 60.0),
		"1 route you began": func(g):
			g.route_begin("land")
			g.route_append_stop(60.0, 60.0),
		"1 label style you set": func(_g): bridge.label_style_set("region", "color", "#aa3322"),
		"label places you locked": func(g):
			for q in bridge.auto_label_list():
				for kind in ["continent", "region", "capital", "city", "town"]:
					if g.label_lock_set(kind, true, {q["key"]: Vector2(50, 50)}) > 0:
						return
					g.label_lock_set(kind, false, {}),
		"1 conflict you began": func(_g):
			app.arm_tool("conflict")
			app._civ_workspace()._conflict_click(60.0, 60.0),
		"1 saved measurement": func(_g):
			GlobalTools.recall_measurement(app, "distance", PackedVector2Array([Vector2(50, 50), Vector2(60, 50)]))
			app.right_dock_ctrl._measure_mode = "distance"
			app.right_dock_ctrl._on_measure_save()
			app.arm_tool("inspect"),
		"1 bookmark": func(_g): app.toggle_bookmark({"kind": "settlement", "id": 3}),
		"1 journey stop you picked": func(_g): await _pick_stop(3),
		"1 settlement you changed": func(g):
			# A drop close to a settlement picks that one and places nothing.
			var n: int = g.get_settlements().size()
			for t in g.get_settlements():
				for d in range(6, 40, 4):
					g.civ_drop_settlement(float(t["x"]) + d, float(t["y"]), "town", 1, "Handmade", false)
					if g.get_settlements().size() > n:
						return,
	}
	for words in lone:
		app.arm_tool("inspect")
		await _new_world()
		# But the colour marks an earlier leg drew, which lie over any world.
		_check("premise: a new world has nothing of the user's", bridge.regenerate_plan()["kept"].all(func(r): return r["kind"] == "colour_marks") and app.own_work().is_empty(), [bridge.regenerate_plan(), app.own_work()])
		await lone[words].call(bridge.world_gen)
		await _frames()
		app.new_world_dialog.seed_input.value = SEED + 1
		await _frames()
		var had := str([bridge.regenerate_plan()["kept"], app.own_work()])
		var epoch := bridge.world_epoch
		await _press(await _generate_button(), "Generate world")
		var d := _card("Regenerate this world?")
		var said := _texts(d)
		_check("%s: asked first, and nothing else named" % words, said.contains(words) and said.count("●") == 1, said)
		if d != null:
			await _press(_button(d, "Cancel"), "Cancel")
		await _idle()
		_check("%s: Cancel keeps it" % words, bridge.world_epoch == epoch and str([bridge.regenerate_plan()["kept"], app.own_work()]) == had, had)
	# The one thing of the user's that another world does not take.
	await _new_world()
	bridge.world_gen.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.0, 100.0], [140.0, 140.0]], "radius_km": 6.0}, "rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
	var marks: String = bridge.world_gen.colour_paint_document()
	app.new_world_dialog.seed_input.value = SEED + 1
	await _press(await _generate_button(), "Generate world")
	_check("a colour mark raises no question", _card("Regenerate this world?") == null)
	await _idle()
	_check("because it lies over the new world as it was", int(bridge.world_gen.get_seed()) == SEED + 1 and bridge.world_gen.colour_paint_document() == marks and marks != "", marks)

## Checker's fault F2: Generate made another world of a project whose extent was not the form's.
func shape() -> void:
	for c in [[{}, 100, {"world": true}, 128], [{}, 256, {"world": true}, 128], [{"world": true}, 128, {}, 164], [{}, 100, {}, 164]]:
		await _new_world(c[0].duplicate(), c[1])
		bridge.world_gen.label_create(50.5, 40.0, "My label")
		var before := _save("shape")
		await _new_world(c[2].duplicate(), c[3])
		_check("open a project of 256 x %d" % c[1], await app.open_project_busy(_out.path_join("shape.ctl")))
		await _idle()
		await _press(await _generate_button(), "Generate world")
		_check("256 x %d over 256 x %d: nothing is asked" % [c[1], c[3]], _card("Regenerate this world?") == null, _texts(_card("Regenerate this world?")))
		await _idle()
		_check("and it is that project", bridge.grid_size() == Vector2i(256, c[1]) and _differ(before, _save("shape_after")).is_empty(), [bridge.grid_size(), _differ(before, _save("shape_after"))])

## Checker's fault F6, and what no check held: things begun and not finished, over Generate and over a turn. Points are put in
## as the tools do it, by the click handlers.
func begun() -> void:
	var civ = app._civ_workspace()
	for tool in ["way", "conflict"]:
		await _new_world({"world": true}, 128)
		app.arm_tool(tool)
		await _frames()
		# Two settlements of one road, so that the way between them runs over land and says where the engine's points lie.
		var road: Array = bridge.world_gen.get_roads().filter(func(r): return r["points"].size() > 6)[0]["points"]
		var ends := [road[0].floor(), road[-1].floor()]
		for p in ends:
			if tool == "way":
				civ._infra._way_click(p.x, p.y)
			else:
				civ._conflict_click(p.x, p.y)
			await _frames(2)
		var held := func() -> PackedVector2Array: return civ._infra._way_points if tool == "way" else civ._conflict_points
		_check("premise: a %s is begun" % tool, held.call().size() == 2, held.call())
		await _pick_stop(3)
		await _press(await _generate_button(), "Generate world")
		await _idle()
		_check("%s: Generate keeps what is begun, and its line on the map" % tool, held.call().size() == 2 and held.call()[0] == ends[0] and app.viewport.tool_overlay.path_preview == held.call(), [held.call(), app.viewport.tool_overlay.path_preview])
		_check("%s: and the stops picked" % tool, app.journey_planner_view.picked_stop_count() == 1)
		var stop := _stop()
		var seen := [0]
		bridge.world_turned.connect(func(o): seen[0] = o, CONNECT_ONE_SHOT)
		app._do_center_landmasses()
		await _idle()
		await _press(_button(_card("The map is centered"), "Later"), "Later")
		var want := fposmod(ends[0].x - seen[0], 256.0)
		_check("%s: it turns with the map" % tool, seen[0] != 0 and is_equal_approx(held.call()[0].x, want), [seen[0], held.call()])
		_check("%s: and is drawn there" % tool, app.viewport.tool_overlay.path_preview == held.call(), app.viewport.tool_overlay.path_preview)
		stop[1] = posmod(stop[1] - seen[0], 256)
		_check("%s: the stop picked turns too" % tool, _stop().slice(0, 3) == stop.slice(0, 3), [_stop(), stop])
		if tool == "way":
			await _press(await _generate_button(), "Generate world")   # a road is laid over the settlement layer's water
			await _idle()
			_check("way: drawn there still after Generate", app.viewport.tool_overlay.path_preview == held.call() and held.call().size() == 2, held.call())
			_check("way: and the stop names its town again", _stop() == stop, [_stop(), stop])
			bridge.way_commit()
			var line: Array = bridge.world_gen.way_get("manual", 0)["points"]
			_check("the engine's own lies there too", absf(line[0].x - want) < 0.5, line)   # routed, so its first point is the cell's
		else:
			await _new_world()
			_check("conflict: another world has nothing of it", not civ.conflict_begun() and app.viewport.tool_overlay.path_preview.is_empty())
			_check("conflict: nor the stop picked", app.journey_planner_view.picked_stop_count() == 0)
		app.arm_tool("inspect")
		## A project opened after a turn: the turn's mark is spent, so the stop is dropped as with any other project
		## (checker's finding of 2026-12-23: a mark left standing kept it, and no leg opened a project after a turn).
		if app.journey_planner_view.picked_stop_count() == 0:   # the conflict leg's new world dropped it
			await _pick_stop(3)
		_save("begun_other")
		_check("%s: premise: a stop is picked before the other project" % tool, app.journey_planner_view.picked_stop_count() == 1)
		_check("%s: a project opens after the turn" % tool, await app.open_project_busy(_out.path_join("begun_other.ctl")))
		await _idle()
		_check("%s: and it keeps none of the stops picked before the turn" % tool, app.journey_planner_view.picked_stop_count() == 0, app.journey_planner_view.picked_stop_count())

## The checker's "Other mutants" (`docs/evidence/refactor-r1.5-fx08b-fix-verify-2026-12-22`): three rules the app keeps
## that every earlier leg passed without.
func told() -> void:
	var civ = app._civ_workspace()
	# A picked stop holds its town's row in the list; a run that keeps the user's work must give it the new one.
	await _new_world({"world": true}, 128)
	await _pick_stop(3)
	var picked := _stop()
	bridge.civ_delete_settlement(0)
	await _press(await _generate_button(), "Generate world")
	if _card("Regenerate this world?") != null:
		await _press(_button(_card("Regenerate this world?"), "Regenerate"), "Regenerate")
	await _idle()
	var row := bridge.settlements().find_custom(func(t): return t["name"] == picked[0])
	_check("premise: the picked town has another row now", row >= 0 and row != 3, [picked, row])
	_check("the stop names its town in the new list", _stop().size() == 4 and _stop()[3] == picked[0], [picked, _stop()])
	app.right_dock_ctrl.close_waiting_list()
	# Points clicked on a world are that world's. A turn of the same world, never regenerated, keeps them.
	await _new_world({"world": true}, 128)
	app.arm_tool("conflict")
	await _frames()
	civ._conflict_click(60.0, 40.0)
	civ._conflict_click(70.0, 44.0)
	await _frames(2)
	_check("premise: a conflict is begun on a new world", civ._conflict_points.size() == 2)
	var seen := [0]
	bridge.world_turned.connect(func(o): seen[0] = o, CONNECT_ONE_SHOT)
	app._do_center_landmasses()
	await _idle()
	await _press(_button(_card("The map is centered"), "Later"), "Later")
	_check("premise: the map turned", seen[0] != 0)
	_check("the conflict begun on it is still there", civ._conflict_points.size() == 2, civ._conflict_points)
	app.arm_tool("inspect")
	# The form takes an opened world's seed and size after `world_loaded`; the lock is read again only if it says so.
	await _new_world()
	await _everything()
	_save("told")
	await _new_world({}, 100)
	await _generate_button()
	_check("a sculpted project opens", await app.open_project_busy(_out.path_join("told.ctl")))
	await _idle()
	_check("it is not locked against itself", not bridge.generate_locked())
	_check("and its Generate button was told", not ww._gen_btn.disabled)

## Checker's fault F4: the assistant said that hand edits are asked about and dropped.
func words() -> void:
	var w = app.assistant_window
	var before: String = w._apply_effect_text({"valid": [{"key": "tect.plates", "regen": "generate"}]})
	var note := ""
	for r in load("res://shell/llm_settings_window.gd").get_script_constant_map().values():
		if r is Array:
			for q in r:
				if q is Dictionary and q.get("key") == "regen_on_apply":
					note = q["note"]
	_check("before Apply: kept, and asked only about what cannot be", before.contains("Your own work is kept; you are asked first if something cannot be"), before)
	_check("the setting says the same", note.contains("asking first if something of yours cannot be kept"), note)
	_check("nothing says that hand edits are asked about or dropped", not FileAccess.get_file_as_string("res://shell/llm_assistant_window.gd").to_lower().contains("hand edits"))

func old() -> void:
	var fx := _arg("--fixtures").path_join("cartalith-godot/tests/fixtures")
	_check("an older project opens", await app.open_project_busy(fx.path_join("project_pre_substrate_2026-09-24.zip")))
	await _idle()
	_check("the plan would keep its work", bool(bridge.regenerate_plan().get("ok", false)), bridge.regenerate_plan())
	await _press(await _generate_button(), "Generate world")
	var said := _texts(_card("Regenerate this world?"))
	_check("the question says what such a project cannot know", said.contains("This project was saved before the app recorded what you remove"), said)
	await _shot("6_older_project")
	await _press(_button(_card("Regenerate this world?"), "Regenerate"), "Regenerate")
	await _idle()
	_check("it regenerates", bridge.has_world and bridge.last_run_kept, bridge.last_summary)
	app.right_dock_ctrl.close_waiting_list()
	# A project of another width than the form shows, and not a whole number of kilometres: it is still its own world.
	await _new_world({}, 164, 612.5)
	bridge.world_gen.label_create(50.5, 40.0, "My label")
	_save("odd")
	await _new_world()
	_check("a project 612.5 km wide opens", await app.open_project_busy(_out.path_join("odd.ctl")))
	await _idle()
	_check("and regenerates as itself", bool(bridge.regenerate_plan().get("ok", false)), bridge.regenerate_plan())
	var damaged := _arg("--damaged")
	if damaged != "":
		_check("a save without a usable height is refused", not await app.open_project_busy(damaged))
		_check("with the engine's reason", app.last_open_refusal.contains("no cell holds a usable height"), app.last_open_refusal)

# ------------------------------------------------------------------------------------------------------------------ run ---

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func():
		print("FLOW WATCHDOG")
		get_tree().quit(3))
	_out = _arg("--out")
	_emit = OS.get_cmdline_user_args().has("--shots-only")
	_touch = OS.get_cmdline_user_args().has("--force-touch")
	if _out == "" or _arg("--fixtures") == "" or not ClassDB.class_exists("WorldGen"):
		print("FLOW could not run")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	var size := _arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(size[0]), int(size[1]))
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(2.0).timeout
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null:
			app.get(n).hide()
	bridge = app.bridge
	ww = app._world_workspace()
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	print("FLOW form ", _form, " ", _vp.size)
	var legs := _arg("--legs", ",".join(LEGS)).split(",")
	for l in legs:
		if not has_method(l):   # a leg that is not there would leave the window open
			print("FLOW could not run: no leg ", l)
			get_tree().quit(2)
			return
	for l in legs:
		print("=== ", l)
		await call(l)
		for d in _vp.find_children("*", "AcceptDialog", true, false):
			if d.visible:
				d.hide()
		await _frames()
	print("FLOW RESULT %d checks, %d failed (%s)" % [_checks, _fails, _form])
	get_tree().quit(1 if _fails > 0 else 0)
