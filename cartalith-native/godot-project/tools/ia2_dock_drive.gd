extends RefCounted
## IA-2 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 8 row IA-2, 6.4; audit G-7 of `MENU_FUNCTION_AUDIT.md`):
## the dock's commands in the command index, driven on the real shell with a small generated world.
## Run: `fennara_drive.py GODOT --shell phone|tablet|desktop res://tools/ia2_dock_drive.gd --dll … --out … --root …`, with
## `IA2_FORM` set to the form asked for (asserted first). Fresh settings (the launcher's empty APPDATA): nothing pinned.
## What it checks, each line "IA2|PASS|…" or "IA2|FAIL|…":
##   - every action 6.4 lists (59 as written, 58 since IA-3 gave Generation rules a menu row; `LISTED` below, the 18 style presets as one entry) has a `kind: "dock"` row
##     whose title is that title, found through the `.` scope (`DccShell._search_result_set(". " + title)`, the call the
##     palette renders from); the 18 presets are 18 rows; New seed, Generate roads and Settlement types are typed into
##     the real search field with key events (Ctrl+F on desktop and tablet, the Search button on the phone) and their
##     result row is drawn;
##   - one implementation: for every dock row holding a control, the row runs THAT control (a counter connected to its
##     `pressed`/`toggled` moves by one when the row is fired through `CommandIndex.run_search`, i.e. one call each);
##     for three commands with a visible side effect (Show fauna's analysis layer, Settlement types…'s window, the
##     WORLD pill's SCULPT and PIPELINE modes) the side effect of the dock control and of the index row are the same;
##   - Q11: plain actions are pinnable (New seed, Generate roads, Show fauna, Settlement types, the PIPELINE half),
##     argument, selection, draft and generated rows are not (Bake depth, Marker style, a style preset, Place this
##     family, Apply base, Save look, Load look, Commit to map (Sculpt), an Arm all row), and `quick_bar_add` refuses one;
##   - real pin: the star beside ". Show fauna" in the search list is clicked (finger on the phone), the pin is stored as
##     `dock:world.show_fauna`, and the chip (desktop, tablet) or the MENU ▸ Quick row (phone) is pressed and runs it.
## Protects: `Workspace.command_rows`, `DccWidgets.as_command`, `CommandIndex._add_dock_commands` / `_fire_dock`,
## `WorldWorkspace.command_rows`, `CivilizationWorkspace.command_rows`, `DccShell.reveal_dock_control`.
## Mutants (`ia2_mut.py`): the Generate roads `as_command` line deleted (row not registered: its search and its counter
## go red); the WORLD pill row bound to mode "a" for both halves (row calling a different callable: SCULPT's side
## effect goes red).

var _ctx
var _app
var _scale := Vector2.ONE
var _fails := 0

## The 6.4 list as the index titles them (ellipses dropped, as menu rows are). A title ending in ":" is a prefix (one
## row per landmark family). Changing a title here without the dock changing is the regression this list catches.
const LISTED := {
	"world": ["New seed", "Center landmasses", "Load heightmap", "Infer tectonics from heightmap", "Bake depth",
		"Bake ALL levels & finalize", "Un-finalize", "Clear this world's atlas", "Erode (droplet)", "Reset dials",
		"Carve fjords", "Show productivity on the map", "Show fauna on the map", "Commit to map (Sculpt)",
		"Discard draft (Sculpt)", "World data tables", "Export GeoJSON", "PIPELINE", "SCULPT"],
	"civilization": ["Auto-populate world", "Seed villages", "Undo village seeding", "Clear places & routes",
		"Recompute civilisation", "Compute regional population (persons/km²)", "Run landmark pass", "Arm all:",
		"Arm none:", "Generate roads", "Clear ways & journeys", "Open Journey Planner", "Travel library",
		"Open factions", "Settlement types", "Recalculate territories", "Generate provinces", "Clear territory",
		"Analyse contested borders", "Run diffusion", "Match trade flows", "Add year",
		"Simulate (collapse / recovery)"],  ## "Generation rules" left: IA-3 gave it Records ▸ RULES (a menu row)
	"cartography": ["Save look", "Load look", "Reset to quality tier", "Marker style", "Add stop", "Reverse ramp",
		"Reset all biome colours", "Paint on the map", "Fill an area", "New colour layer", "Clear colour paint",
		"Hide colour paint", "Data overlays", "Generate labels", "Apply base to this role's labels",
		"Clear all labels", "Place this family", "Clear all icons"],
}
const PLAIN := ["dock:world.new_seed", "dock:civilization.generate_roads", "dock:world.show_fauna",
	"dock:civilization.settlement_types", "dock:world.mode_a"]
const NOT_PLAIN := ["dock:world.bake_depth", "dock:cartography.marker_style", "dock:cartography.style_0",
	"dock:cartography.place_this_family", "dock:cartography.apply_role_base", "dock:cartography.save_look",
	"dock:cartography.load_look", "dock:world.sculpt_commit"]


func _l(s: String) -> void:
	_ctx.log("IA2|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _find(t: String, exact := true) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		var s := str(e["text"]).strip_edges()
		if s == t if exact else s.begins_with(t):
			return e
	return {}


## A finger on the phone (`ScreenTouch`, as `ia1_menu_drive.gd`), a mouse click elsewhere.
func _press_at(p: Vector2) -> void:
	if DccTheme.is_phone():
		for down in [true, false]:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = p * _scale
			Input.parse_input_event(t)
			await _frames(3)
	else:
		await DriveCtx.click(_ctx, p)
	await _ctx.wait(0.5)


func _key_ctrl(code: Key) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.ctrl_pressed = true
		_app.get_viewport().push_input(k)
		await _frames(2)


func _dock_rows(idx: CommandIndex) -> Array:
	return idx.all().filter(func(r): return String(r.get("kind", "")) == "dock")


func _row(idx: CommandIndex, key: String) -> Dictionary:
	return idx.find_pin(key)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	var cv: Vector2 = _app.get_viewport().get_visible_rect().size
	_scale = Vector2(DisplayServer.window_get_size()) / cv
	var form: String = OS.get_environment("IA2_FORM")
	var booted := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_l("FORM|asked=%s booted=%s dp=%s canvas=%s" % [form, booted, str(DccTheme.layout().get("dp", Vector2.ZERO)), str(cv)])
	_check(booted == form, "booted as %s (asked %s)" % [booted, form])
	_check(DccSettings.quick_bar_value("bar") == [], "fresh settings: nothing pinned at launch")
	await _start_world()

	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var dock := _dock_rows(idx)
	var per := {}
	for r in dock:
		per[String(r["domain_of"])] = int(per.get(String(r["domain_of"]), 0)) + 1
		_l("DOCK|%s|%s|available=%s|pinnable=%s|%s" % [r["pin_key"], r["title"], r["available"], r["pinnable"],
			String(r["why"]) if String(r["why"]) != "" else String(r["why_not"])])
	_l("INDEX|rows=%d dock=%d world=%d civil=%d carto=%d" % [idx.size(), dock.size(), int(per.get("world", 0)),
		int(per.get("civilization", 0)), int(per.get("cartography", 0))])
	_check(dock.size() > 0, "the index holds dock rows (%d)" % dock.size())

	## 1. Every listed action through the `.` scope.
	var missing: Array = []
	for dom in LISTED:
		for t in LISTED[dom]:
			if not _scope_finds(String(dom), String(t)):
				missing.append(t)
	_check(missing.is_empty(), "every 6.4 action is a dock row found by a . search of its title (missing %s)" % str(missing))
	var presets := dock.filter(func(r): return String(r["title"]).ends_with("(style preset)"))
	_check(presets.size() == 18 and presets.size() == RenderWorkspace.STYLE_PRESETS.size(),
		"the style presets are one row each (%d rows, %d presets)" % [presets.size(), RenderWorkspace.STYLE_PRESETS.size()])
	var odd := dock.filter(func(r): return not String(r["pin_key"]).begins_with("dock:" + String(r["domain_of"]) + "."))
	_check(odd.is_empty(), "every dock row is keyed dock:<domain>.<slug> (%d are not)" % odd.size())

	## 2. One implementation, one call each.
	var bad: Array = []
	var fired := 0
	for r in dock:
		var b = r.get("_button")
		if b == null or not bool(r["available"]) or b is OptionButton:
			continue
		if _unsafe_to_fire(String(r["pin_key"])):
			continue
		var n := [0]
		var on_press := func(_a = null): n[0] += 1
		var sig: Signal = (b as BaseButton).toggled if (b as BaseButton).toggle_mode else (b as BaseButton).pressed
		sig.connect(on_press)
		var why := idx.run_search(r)
		await _frames(2)
		if sig.is_connected(on_press):
			sig.disconnect(on_press)
		fired += 1
		if why != "" or n[0] != 1:
			bad.append("%s (%d calls, '%s')" % [r["pin_key"], n[0], why])
		await _settle()
	_check(fired >= 20 and bad.is_empty(), "each index row ran its own dock control once (%d fired; bad %s)" % [fired, str(bad)])
	await _side_effects()

	## 3. Q11.
	idx = CommandIndex.new()
	idx.build(_app, _app.bridge)
	for k in PLAIN:
		var r := _row(idx, k)
		_check(not r.is_empty() and bool(r["pinnable"]), "Q11: %s is pinnable (%s)" % [k, String(r.get("why_not", "no row"))])
	for k in NOT_PLAIN:
		var r := _row(idx, k)
		_check(not r.is_empty() and not bool(r["pinnable"]) and String(r["why_not"]) != "",
			"Q11: %s is not pinnable, with a reason (%s)" % [k, String(r.get("why_not", "no row"))])
	var arm := idx.all().filter(func(r): return String(r["title"]).begins_with("Arm all:"))
	_check(not arm.is_empty() and arm.all(func(r): return not bool(r["pinnable"])), "Q11: the per-family Arm all rows are not pinnable (%d)" % arm.size())
	var refused := QuickBarWindow.add_refusal(_row(idx, "dock:world.bake_depth"))
	_check(refused != "" and not _pinned("dock:world.bake_depth"), "Q11: the store refuses an argument row (%s)" % refused)

	## 4. Real input: search, run, pin.
	await _real_search()
	_l("DONE fails=%d" % _fails)


## Rows whose press would end the probe's world or block it: a new world, an import dialog, a bake or erosion over the
## whole map, the journey takeover. They are still listed and searched; they are fired once each by their own drive.
func _unsafe_to_fire(k: String) -> bool:
	return k in ["dock:world.bake_all", "dock:world.erode", "dock:world.center_landmasses", "dock:world.load_heightmap",
		"dock:world.infer_tectonics", "dock:world.export_geojson", "dock:world.clear_atlas", "dock:world.unfinalize",
		"dock:civilization.open_journey_planner", "dock:civilization.auto_populate", "dock:world.carve_fjords",
		"dock:cartography.load_look", "dock:cartography.save_look"]


## After a press: close any window it opened and let a threaded pass land, so the next press starts from rest.
func _settle() -> void:
	for _i in 120:
		if not bool(_app.bridge.get("generating")):
			break
		await _ctx.wait(0.25)
	for w in _app.find_children("*", "Window", true, false):
		if (w as Window).visible and not (w is PopupMenu) and w != _app.get_window():
			(w as Window).hide()
	if _app.get("_journey_active") == true and _app.has_method("close_journey_planner"):
		_app.close_journey_planner()
	await _frames(2)


func _scope_finds(dom: String, title: String) -> bool:
	var res: Dictionary = _app._search_result_set(". " + title)
	for r in res.get("rows", []):
		var t := String((r as Dictionary).get("title", ""))
		if String(r.get("kind", "")) == "dock" and String(r.get("domain_of", "")) == dom \
				and (t.begins_with(title) if title.ends_with(":") else t.to_lower() == title.to_lower()):
			return true
	return false


## The same side effect from the dock control and from its index row, for three commands that show one.
func _side_effects() -> void:
	var vp = _app.viewport
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	## Show fauna: the analysis layer.
	var fauna := _row(idx, "dock:world.show_fauna")
	var fb: Button = fauna.get("_button")
	vp.set_debug_layer("off")
	fb.pressed.emit()   ## the dock control's own signal, as a click emits it (positive control)
	var by_button := String(vp.debug_view())
	vp.set_debug_layer("off")
	idx.run_search(fauna)
	var by_row := String(vp.debug_view())
	_check(by_button == "wildlife" and by_row == by_button, "Show fauna: button gives '%s', row gives '%s'" % [by_button, by_row])
	vp.set_debug_layer("off")
	## Settlement types…: its window.
	var types := _row(idx, "dock:civilization.settlement_types")
	idx.run_search(types)
	await _frames(3)
	var w = _app.get("settlement_types_window")
	var open_by_row := w != null and is_instance_valid(w) and (w as Window).visible
	await _settle()
	(types["_button"] as Button).pressed.emit()
	await _frames(3)
	w = _app.get("settlement_types_window")
	var open_by_button := w != null and is_instance_valid(w) and (w as Window).visible
	_check(open_by_row and open_by_button, "Settlement types: the row opens its window (%s), as the button does (%s)" % [open_by_row, open_by_button])
	await _settle()
	## The WORLD pill (declared rows): the row and the segment write the same mode.
	_app.select_domain("world")
	await _frames(3)
	idx.run_search(_row(idx, "dock:world.mode_b"))
	await _frames(3)
	var m_row := String(_app.active_mode("world"))
	idx.run_search(_row(idx, "dock:world.mode_a"))
	await _frames(3)
	var m_back := String(_app.active_mode("world"))
	var seg = (_app.get("_mode_switch_buttons") as Dictionary).get("b")
	if seg != null and is_instance_valid(seg):
		(seg as Button).pressed.emit()
		await _frames(3)
	var m_seg := String(_app.active_mode("world"))
	_check(m_row == "b" and m_back == "a" and m_seg == m_row, "the SCULPT row gives mode '%s' (PIPELINE '%s'), the pill's SCULPT gives '%s'" % [m_row, m_back, m_seg])
	_app.select_domain_mode("world", "a")
	await _frames(3)


func _pinned(key: String) -> bool:
	for e in DccSettings.quick_bar_value("bar"):
		if String(e["k"]) == key:
			return true
	return false


## Opens the search surface with real input: Ctrl+F on desktop and tablet, the Search button on the phone.
func _open_search() -> LineEdit:
	if DccTheme.is_phone():
		var e := {}
		for d in DriveCtx.dump_ui(_ctx):
			if str(d.get("tooltip", "")) == "Search" or str(d.get("text", "")) == "Search":
				e = d
		if not e.is_empty():
			await _press_at(_c(e))
		return _app.get("_phone_search_field")
	await _key_ctrl(KEY_F)
	await _ctx.wait(0.5)
	return _app.get("_desktop_search_field")


func _result_button(title: String) -> Button:
	for b in _app.find_children("*", "Button", true, false):
		if b.has_meta("search_row") and (b as Button).is_visible_in_tree():
			var d: Dictionary = b.get_meta("search_row")
			if String(d.get("kind", "")) == "dock" and String(d.get("title", "")) == title:
				return b
	return null


func _real_search() -> void:
	for t in ["New seed", "Generate roads", "Settlement types", "Show fauna on the map"]:
		var field := await _open_search()
		_check(field != null and field.is_visible_in_tree(), "the search field opens with real input (%s)" % t)
		if field == null:
			return
		await DriveCtx.type_text(_ctx, field, ". " + t)
		await _ctx.wait(0.6)
		var b := _result_button(t)
		var drawn: Array = []
		for x in _app.find_children("*", "Button", true, false):
			if x.has_meta("search_row") and (x as Button).is_visible_in_tree():
				drawn.append(String((x.get_meta("search_row") as Dictionary).get("title", "")))
		_l("SEARCH|field='%s'|drawn=%s" % [field.text, str(drawn.slice(0, 5))])
		_check(b != null, "'. %s' draws its dock row" % t)
		if t == "Generate roads" and b != null:
			await _ctx.capture("ia2_%s_search_generate_roads" % OS.get_environment("IA2_FORM"))
		if t != "Show fauna on the map":
			if field.is_visible_in_tree():
				await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
				await _ctx.wait(0.4)
			await _settle()
			continue
		## Pin it by its star, then run the row by a press on it.
		var star: Button = null
		if b != null:
			for s in b.get_parent().get_children():
				if s is Button and s.name == "PinStar":
					star = s
		_check(star != null, "Show fauna's search row has a pin star")
		if star != null:
			await _press_at(DriveCtx.rect_of(star).get_center())
			_check(_pinned("dock:world.show_fauna"), "the star pinned dock:world.show_fauna (bar %s)" % str(DccSettings.quick_bar_value("bar")))
		await _ctx.capture("ia2_%s_pinned" % OS.get_environment("IA2_FORM"))
		_app.viewport.set_debug_layer("off")
		b = _result_button(t)
		if b != null:
			await _press_at(DriveCtx.rect_of(b).get_center())
		_check(String(_app.viewport.debug_view()) == "wildlife", "a press on the search row ran Show fauna (%s)" % String(_app.viewport.debug_view()))
		if field.is_visible_in_tree():
			await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _settle()
	await _run_pin()


## The pinned command run from where the pin lives: the bar chip (desktop, tablet) or MENU ▸ Quick (phone).
func _run_pin() -> void:
	_app.viewport.set_debug_layer("off")
	await _frames(3)
	var target := {}
	if DccTheme.is_phone():
		var cv: Vector2 = _app.get_viewport().get_visible_rect().size
		for e in DriveCtx.dump_ui(_ctx, "MENU"):
			if float(e["rect"][1]) > cv.y * 0.7:
				target = e
		if not target.is_empty():
			await _press_at(_c(target))
			await _ctx.wait(0.8)
		target = _find("Show fauna on the map")
		_check(not _find("WORLD dock").is_empty() and _find("WORLD dock menu").is_empty(),
			"the Quick row's second line names its home, WORLD dock (not 'WORLD dock menu')")
	else:
		for b in _app.find_children("*", "Button", true, false):
			if b.has_meta("pin_key") and String(b.get_meta("pin_key")) == "dock:world.show_fauna" and (b as Button).is_visible_in_tree():
				target = {"rect": [DriveCtx.rect_of(b).position.x, DriveCtx.rect_of(b).position.y, DriveCtx.rect_of(b).size.x, DriveCtx.rect_of(b).size.y]}
	_check(not target.is_empty(), "the pin is drawn where pins live")
	if not target.is_empty():
		await _ctx.capture("ia2_%s_pin_drawn" % OS.get_environment("IA2_FORM"))
		await _press_at(_c(target))
		await _ctx.wait(0.8)
	_check(String(_app.viewport.debug_view()) == "wildlife", "pressing the pin ran Show fauna (%s)" % String(_app.viewport.debug_view()))
	await _ctx.capture("ia2_%s_pin_ran" % OS.get_environment("IA2_FORM"))


## Past the welcome (desktop card, tablet grid, phone list), then a small world through the bridge, as
## `draft_world_change_drive.gd` does, so the dock's world-gated buttons are live.
func _start_world() -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
		await _press_at(_c(e))
		await _ctx.wait(0.8)
		if DccTheme.is_phone():
			var c := _find("CANCEL")
			if not c.is_empty():
				await _press_at(_c(c))
	await _ctx.wait(1.0)
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	_check(bool(bridge.has_world), "a world is up (%d settlements)" % bridge.settlements().size())
