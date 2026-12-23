extends Node
## **Search offers a generation setting only while it has a control** (Ruling LC item 43), and picking it leads to that control.
## Headless is enough: nothing is read off pixels. One form per run, scratch APPDATA:
##   Godot_v4.8-stable_win64_console.exe --headless --path . res://_searchsettings_probe.tscn -- --vp 1600x900
##   tablet: --vp 1280x800 --force-touch     phone: --vp 1080x2340 --density 2.8125 --force-touch
## Two questions, asked of the running app. Forwards: is every setting in Search one with a control, and does its press show it?
## Backwards: is any control that sets a parameter missing from Search? That one is asked without the marks: the WORLD dock's rows by
## the dock's own register, the New world form's by moving each control and reading which setting of the engine moved with it. `WITHOUT_CONTROL` is the tripwire for a NEW setting that
## nobody gave a control. Exit 0 held, 1 a check failed, 3 the watchdog.

## The settings no control sets on any form today (the owner: "None for now", 2026-12-23). They work at their defaults and in
## saves. A name more here means a new setting without a control: give it one, or add it here because the owner said so.
const WITHOUT_CONTROL := ["basin_routing", "civ.bank_sites", "civ.border_friction", "civ.city_states", "civ.founding_year",
	"civ.harbour_box", "civ.junction_settlements", "civ.loose_garrisons", "civ.map_crossings", "civ.map_rivers", "civ.merge_ways",
	"civ.planner_dominant_biome", "civ.port_reach", "civ.port_shore", "civ.river_front", "civ.sea_lanes", "civ.site_map_terms",
	"geology_model", "geology_processes", "name_unnamed_kinds", "relief_model", "rough_routing", "urban_coastal_setback",
	"urban_floodplain_setback", "urban_growth_water_widen", "urban_harbour_front", "urban_market_road_bank", "urban_market_scale",
	"urban_river_kind_map", "urban_river_smooth", "urban_river_stretch", "urban_riverbank", "urban_street_village",
	"urban_town_bridge_search", "urban_wall_hug", "ws_tect_editable"]
## Its control is a menu row, which Search lists as one.
const IN_A_MENU := {"use_gpu": "GPU acceleration"}
## Hidden together with its row until the landform processes are on (`WorldWorkspace._refresh_geo_age_row`).
const HIDDEN_NOW := ["geo.age"]

var app: Node
var _vp: SubViewport
var _checks := 0
var _fails := 0


func _ok(what: String, cond: bool, detail := "") -> bool:
	_checks += 1
	if not cond: _fails += 1
	print("SEARCHSET %s  %s%s" % ["ok  " if cond else "FAIL", what, "" if detail == "" else "  -- " + detail])
	return cond


func _frames(n: int) -> void:
	for _i in n: await get_tree().process_frame


## What Search lists now: the settings by key, and every menu row's title.
func _listed() -> Array:
	var idx := CommandIndex.new()
	idx.build(app, app.bridge, true)
	var params := {}
	var menus := {}
	for r in idx.all():
		if r["kind"] == "param": params[String(r["key"])] = r
		elif r["kind"] == "menu": menus[String(r["title"])] = r
	return [params, menus, idx]


func _ready() -> void:
	get_tree().create_timer(600.0).timeout.connect(func():
		print("SEARCHSET FAIL  WATCHDOG")
		get_tree().quit(3))
	var a := OS.get_cmdline_user_args()
	var wh := a[a.find("--vp") + 1].split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(wh[0]), int(wh[1]))
	_vp.gui_embed_subwindows = true
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	await _frames(20)
	for w in _vp.get_embedded_subwindows(): w.hide()
	print("SEARCHSET form: touch=%s phone=%s" % [DccTheme.is_touch(), DccTheme.is_phone()])
	## Its dial is built when CIVIL > Military is first looked at, which nobody has done yet.
	_ok("the garrison dial is listed before its section was ever opened", _listed()[0].has("civ.garrison_exposure_scale"))
	app.bridge.generate({"seed": 1200, "width_km": 1200.0, "grid_w": 256, "grid_h": 192, "archetype": "", "villages": true, "sea_level": 0.42})
	while app.bridge.generating or app.busy_overlay.is_blocking(): await get_tree().process_frame
	await _frames(30)
	await _backwards()
	await _forwards()
	print("RESULT %s  checks=%d fails=%d" % ["PASS" if _fails == 0 else "FAIL", _checks, _fails])
	get_tree().quit(1 if _fails > 0 else 0)


## Every offered setting is in Search, or is one of the named exceptions; and every exception is still true.
func _backwards() -> void:
	var l := _listed()
	var params: Dictionary = l[0]
	var missing: Array = []
	for k in app.bridge.param_keys():
		var key := String(k)
		if bool(app.bridge.param_info(key).get("offered", true)) and not params.has(key) and not IN_A_MENU.has(key) and not HIDDEN_NOW.has(key): missing.append(key)
	missing.sort()
	var new_ones := missing.filter(func(k): return not WITHOUT_CONTROL.has(k))
	var gone := WITHOUT_CONTROL.filter(func(k): return not missing.has(k))
	_ok("no setting without a control is unknown to this probe", new_ones.is_empty(), str(new_ones))
	_ok("the %d known ones are not in Search" % WITHOUT_CONTROL.size(), gone.is_empty(), "listed: %s" % [gone])
	for k in IN_A_MENU: _ok("%s is found as its menu row" % k, l[1].has(IN_A_MENU[k]) and not params.has(k))
	var sets: Array = app._workspace_panels["world"]._param_ctrls.keys()
	_ok("CONTROL: the WORLD dock has rows", sets.size() > 80, str(sets.size()))
	var lost := sets.filter(func(k): return not params.has(k) and not HIDDEN_NOW.has(k))
	_ok("no row of the WORLD dock is missing from Search", lost.is_empty(), str(lost))
	var form := await _form_sets()
	_ok("CONTROL: the New world form's controls were found by moving them", form.size() >= 9, str(form.keys()))
	lost = form.keys().filter(func(k): return not params.has(k))
	_ok("no setting of the New world form is missing from Search", lost.is_empty(), str(lost))
	for k in ["civ.villages", "civ.metropolis", "civ.biome_k", "civ.recovery_phase", "civ.garrison_exposure_scale"]:
		_ok("%s, set through a function of its own, is in Search" % k, params.has(k))


## Moves every control of the New world form and reads which parameter moved with it: {key: control}. Puts it back.
func _form_sets() -> Dictionary:
	var out := {}
	for c in app.new_world_dialog.find_children("*", "", true, false):
		var before := {}
		for k in app.bridge.param_keys(): before[k] = app.bridge.param_get(k)
		var undo := Callable()
		if c is CheckBox:
			var was: bool = c.button_pressed
			c.button_pressed = not was
			undo = func(): c.button_pressed = was
		elif c is Range and not c is ScrollBar and not c is ProgressBar:
			var was: float = c.value
			c.value = c.min_value if was != c.min_value else c.max_value
			undo = func(): c.value = was
		elif c is OptionButton and c.name == "nw_base_tech":
			var was: int = c.selected
			c.item_selected.emit(0 if was != 0 else 1)
			undo = func(): c.item_selected.emit(was)
		else: continue
		var moved: Array = before.keys().filter(func(k): return before[k] != app.bridge.param_get(k))
		undo.call()
		for k in moved:
			if moved.size() == 1: out[String(k)] = c
	await _frames(2)
	return out


## A press on every listed setting shows a control that is marked for it.
func _forwards() -> void:
	var l := _listed()
	var bad: Array = []
	var homes := {}
	for key in l[0]:
		var ctl := DccWidgets.param_control(get_tree(), key)
		var home := "New world" if ctl != null and ctl.get_window() == app.new_world_dialog else ("dock" if ctl != null else "nowhere")
		homes[home] = int(homes.get(home, 0)) + 1
		if home == "dock" and String(app._workspace_panels["world"].param_category(key)) != "": continue   # `_ms9_probe` presses these
		var why := String(l[2].run_search(l[0][key]))
		await _frames(12)
		ctl = DccWidgets.param_control(get_tree(), key)
		if why != "" or ctl == null or ctl is VBoxContainer or not ctl.is_visible_in_tree() or not ctl.get_window().visible: bad.append("%s: %s" % [key, why if why != "" else "not visible"])
		app.new_world_dialog.hide()
		await _frames(3)
	_ok("a press on a setting outside the WORLD dock shows its control", bad.is_empty(), str(bad))
	_ok("CONTROL: there were such settings", int(homes.get("New world", 0)) >= 14, str(homes))
