extends Node
## Ruling LC item 42 (owner, 2026-12-22): the app's texts and dead controls, in the real shell on the three forms.
## (`docs/evidence/refactor-r1.5-gui-texts-2026-12-23/README.md`.) The words themselves are `tests/gui_text_words.rs`'s.
##
##   empty     no section or group without a row, no menu with nothing in it, no separator at an end or beside another
##   fits      every category of the three docks: nothing wider than the dock it stands in
##   bake      the tile bake and the rows round it are nowhere: dock, menus, Search
##   locked    a world that IS finalized says so and is unlocked by its own button, pressed
##   river     the river panel shows the name the engine gives that river
##   catch     Show catchment shades the land of that river and not of the one it runs into (three tributaries)
##   defence   the Defensibility of forty places is each one's own figure of CIVIL ▸ Military
##   route     a row of CIVIL ▸ Travel opens the planner on ITS route, for the first and the last of three
##   say       every text, tip, menu row and Search row that the app holds, the engine's own sentences too: none has a word of
##             `tools/gui_banned_words.txt` (the list of `tests/gui_text_words.rs`) or a name from the code
##   packaging the tile export says that it writes a .zip, which is the ending of the file it asks for
##   pins      a stored pin of the renamed "Clear this world's baked tiles" row still finds it (a pin is `menu:<id>`)
##
##   Godot --path <project copy> _guitext_probe.tscn -- --vp 1600x900 [--force-touch] --out <dir> [--dump] [--shots]
## `--dump` prints no verdicts: it writes `index_<form>.tsv` (Search) and `layout_<form>.txt` (empty / fits) and the frames, so
## the tree before this lane can be compared with the one after. Forms: 1600x900; 1280x800 and 393x852 with --force-touch.
## Prints `GTXT ok|FAIL`; exit 0, 1 on a failure, 2 when it could not run, 3 on the watchdog. Mutant: `--mutate bake` (the
## bake offered) turns the `bake` checks red, `--mutate empty` (a section with nothing in it) the `empty` one, `--mutate wide` (a row of 2 000 px and a clipped button) the two `fits` ones.

## Rows that were too wide before this lane and are as wide after it (2 to 41 px; OUTSTANDING, small finds). A new one, or a
## wider one, is red.
const KNOWN_WIDE := ["Layers: the dock grew from 323 to 326", "Labels: the dock grew from 323 to 325",
	"Icons: the dock grew from 323 to 331", "Religion: the dock grew from 313 to 354", "Colours: the dock grew from 313 to 327",
	"HBoxContainer '' 324 of 313", "Label '0' 324 of 313"]

var app: Node
var bridge: EngineBridge
var _vp: SubViewport
var _out := ""
var _form := ""
var _dump := false
var _fails := 0
var _checks := 0
## The dock categories the walk had on screen; a walk that saw none proves nothing.
var _seen := 0


func _arg(n: String, dflt := "") -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else dflt


func _check(what: String, ok: bool, got: Variant = "") -> void:
	if _dump:
		return
	_checks += 1
	_fails += 0 if ok else 1
	print("GTXT %s %s%s" % ["ok  " if ok else "FAIL", what, "" if ok else "  -- " + str(got).left(700)])


func _frames(n := 4) -> void:
	for i in n:
		await get_tree().process_frame


func _shot(n: String) -> void:
	if not OS.get_cmdline_user_args().has("--shots"):
		return
	await _frames(6)
	await RenderingServer.frame_post_draw
	_vp.get_texture().get_image().save_png("%s/%s_%s.png" % [_out, n, _form])


## The three docks, by domain.
func _docks() -> Dictionary:
	return {"world": app.workspace_panel("world"), "civilization": app.workspace_panel("civilization"),
		"cartography": app.workspace_panel("cartography")}


## Bodies `DccWidgets.section` made that hold nothing a user can see, with the heading above them. A section is a heading
## in a MarginContainer followed by a MarginContainer that holds one VBoxContainer.
func _empty_sections(root: Node, where: String, out: PackedStringArray) -> void:
	for m in root.find_children("*", "MarginContainer", true, false):
		if m.get_child_count() != 1 or not (m.get_child(0) is VBoxContainer) or not m.is_visible_in_tree():
			continue
		if m.get_theme_constant("margin_left") != 14 or m.get_theme_constant("margin_right") != 12 or m.get_theme_constant("margin_bottom") != 6:
			continue
		var shown := m.get_child(0).get_children().any(func(c): return c is Control and c.visible and not c.is_queued_for_deletion())
		if shown:
			continue
		var head := m.get_parent().get_child(m.get_index() - 1) if m.get_index() > 0 else null
		var title := ""
		if head != null:
			for l in head.find_children("*", "Label", true, false):
				title += (l as Label).text + " "
		out.append("EMPTY %s: %s" % [where, title.strip_edges()])


## Every menu under the app: its empty bodies and stray separators.
func _menus(out: PackedStringArray) -> void:
	for p in app.find_children("*", "PopupMenu", true, false):
		var pm := p as PopupMenu
		if pm.get_parent() is OptionButton:
			continue
		if pm.item_count == 0 and (String(pm.name).begins_with("@") or not pm.about_to_popup.get_connections().is_empty()):
			continue  ## a text field's own menu, or one that is filled as it opens (Recent worlds, Open windows)
		if pm.item_count == 0:
			out.append("MENU empty %s" % pm.name)
			continue
		for i in pm.item_count:
			if not pm.is_item_separator(i):
				continue
			var plain := pm.get_item_text(i) == ""
			if i == pm.item_count - 1 or (i == 0 and plain) or (i + 1 < pm.item_count and pm.is_item_separator(i + 1)):
				out.append("MENU separator %s row %d '%s'" % [pm.name, i, pm.get_item_text(i)])


## One category on screen: on the phone the dock is a sheet, brought up whole.
func _open(domain: String, category: String) -> void:
	app.select_domain_category(domain, category)
	if _form == "phone":
		app.phone_hide_right_sheet()
		app.set_phone_detent("full")
		await get_tree().create_timer(0.4).timeout
	await _frames(8)


## The right dock on screen: on the phone it is a sheet of its own.
func _open_right() -> void:
	if _form == "phone":
		app.phone_show_right_sheet()
		await get_tree().create_timer(0.6).timeout
	await _frames(10)


## Opens every category of every dock and writes down what is empty or wider than its dock.
func _walk(out: PackedStringArray) -> void:
	var docks := _docks()
	var width := {}
	for d in docks:
		var ws = docks[d]
		for e in ws.categories:
			var title := String((e as Dictionary).get("title", ""))
			await _open(d, title)
			var body: Control = (e as Dictionary).get("body")
			if body == null or not body.is_visible_in_tree():
				out.append("CLOSED %s ▸ %s" % [d, title])
				continue
			_seen += 1
			_grab(body, "%s ▸ %s" % [d, title])
			if _arg("--mutate") == "empty" and _seen == 1:
				DccWidgets.section(body, "Mutant")
				await _frames(2)
			_empty_sections(body, "%s ▸ %s" % [d, title], out)
			## Measured against what scrolls it: the body itself grows with a row that is too wide. The dock may grow with it
			## too, so its width is held against the one it had with its first category.
			var frame: Node = body
			while frame != null and not (frame is ScrollContainer):
				frame = frame.get_parent()
			var dock := (frame as Control if frame != null else body)
			if not width.has(d):
				width[d] = dock.size.x
			if _arg("--mutate") == "wide" and _seen == 1:
				DccWidgets.note(body, "Mutant").custom_minimum_size.x = 2000
				var cut := DccWidgets.action(body, "A mutant with a text that is much too long for the button it stands on here", func(): pass)
				cut.autowrap_mode = TextServer.AUTOWRAP_OFF
				cut.clip_text = true
				cut.custom_minimum_size.x = 40
				cut.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN
				await _frames(4)
			if dock.size.x > float(width[d]) + 1.0:
				out.append("WIDE %s ▸ %s: the dock grew from %d to %d" % [d, title, int(width[d]), int(dock.size.x)])
			var box := dock.get_global_rect()
			for c in body.find_children("*", "Control", true, false):
				if not (c as Control).is_visible_in_tree() or c is SubViewport:
					continue
				var r := (c as Control).get_global_rect()
				if c is Button and c.get_class() == "Button" and (c as Button).text != "":
					var b := c as Button
					var need := b.get_theme_font("font").get_string_size(b.text, HORIZONTAL_ALIGNMENT_LEFT, -1, b.get_theme_font_size("font_size")).x
					if need > b.size.x + 0.5 and b.autowrap_mode == TextServer.AUTOWRAP_OFF:
						out.append("CUT %s ▸ %s: '%s' %d of %d" % [d, title, b.text.left(80), int(b.size.x), int(need)])
				if r.size.x > 0.0 and (r.position.x < box.position.x - 1.0 or r.end.x > box.end.x + 1.0):
					out.append("WIDE %s ▸ %s: %s '%s' %d of %d" % [d, title, c.get_class(), String(c.get("text")).left(40) if "text" in c else "", int(r.end.x - box.position.x), int(box.size.x)])


## Every visible label of `root` as one text.
func _text(root: Node) -> String:
	var out := PackedStringArray()
	for l in root.find_children("*", "Label", true, false):
		if (l as Label).is_visible_in_tree():
			out.append((l as Label).text)
	return "\n".join(out)


func _button(root: Node, starts: String) -> Button:
	for b in root.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.to_lower().begins_with(starts.to_lower()):
			return b
	return null


func _index() -> Array:
	app._command_index = null
	return app._ensure_command_index().all()


func _ready() -> void:
	get_tree().create_timer(600.0).timeout.connect(func():
		print("GTXT WATCHDOG")
		get_tree().quit(3))
	_out = _arg("--out")
	_dump = OS.get_cmdline_user_args().has("--dump")
	if _out == "" or not ClassDB.class_exists("WorldGen"):
		print("GTXT could not run")
		get_tree().quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	if _arg("--mutate") == "bake":
		DccWidgets.bake_offered = true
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
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	bridge.atlas_ready()
	bridge.generate({"seed": 24601, "width_km": 900.0, "grid_w": 384, "grid_h": 246})
	await _frames()
	while bridge.generating:
		await _frames(2)
	await _frames(40)

	var layout := PackedStringArray()
	await _walk(layout)
	_menus(layout)
	var f := FileAccess.open("%s/layout_%s.txt" % [_out, _form], FileAccess.WRITE)
	f.store_string("\n".join(layout) + "\n")
	f.close()
	_check("empty: every category was on screen", _seen > 25 and Array(layout).filter(func(l): return l.begins_with("CLOSED")).is_empty(), [_seen, layout])
	_check("fits: nothing is wider than its dock", Array(layout).filter(func(l): return l.begins_with("WIDE") and not KNOWN_WIDE.any(func(k): return l.ends_with(k))).is_empty(), layout)
	_check("fits: no button's text is cut", Array(layout).filter(func(l): return l.begins_with("CUT")).is_empty(), layout)
	_check("empty: no section without a row", Array(layout).filter(func(l): return l.begins_with("EMPTY")).is_empty(), layout)
	_check("empty: no empty menu and no stray separator", Array(layout).filter(func(l): return l.begins_with("MENU")).is_empty(), layout)

	var rows := _index()
	f = FileAccess.open("%s/index_%s.tsv" % [_out, _form], FileAccess.WRITE)
	for r in rows:
		f.store_line("%s\t%s\t%s\t%s" % [r.get("pin_key", ""), r.get("kind", ""), r.get("group", ""), String(r.get("title", "")).replace("\t", " ")])
	f.close()
	if _dump:
		await _frames_of_screens()
		print("GTXT dumped ", rows.size(), " ", layout.size())
		get_tree().quit(0)
		return
	await _bake(rows)
	await _river()
	await _catch_tributaries()
	await _defence()
	await _packaging()
	await _frames_of_screens()
	await _routes()  ## It leaves the planner open.
	await _say()
	print("GTXT RESULT %d checks, %d failed (%s)" % [_checks, _fails, _form])
	get_tree().quit(1 if _fails > 0 else 0)


## The bake is offered nowhere, and a finalized world still has its way out.
func _bake(rows: Array) -> void:
	var words := ["bake", "atlas cache", "export atlas", "import atlas", "tile size", "refine detail"]
	var found := []
	for r in rows:
		var t := String(r["title"])
		if words.any(func(w): return t.to_lower().contains(w)) and not t.begins_with("Clear this world's baked tiles"):
			found.append(t)
	_check("bake: Search offers none of it", found.is_empty(), found)
	var pin: Dictionary = app._ensure_command_index().find_pin("menu:%d" % DccMenus.ID_PREF_CLEAR_CACHES)
	_check("pins: the renamed row is found by its old key", String(pin.get("title", "")).begins_with("Clear this world's baked tiles"), pin)
	_check("bake: Refine viewshed is still offered", rows.any(func(r): return String(r["title"]).begins_with("Refine viewshed")))
	var ww = app.workspace_panel("world")
	await _open("world", "Generate")
	var box: Control = ww.find_child("FinalizeBox", true, false)
	_check("bake: no Finalize section on a world that is not finalized", box != null and not box.visible, box)
	var res: Dictionary = bridge.bake_all(0)
	bridge.set_finalized(true)
	_check("locked: the world is finalized (one tile baked)", bridge.is_finalized(), res)
	ww.on_world_changed()
	await _frames(8)
	_check("locked: the section says so", box.is_visible_in_tree() and _text(box).contains("This world is finalized"), _text(box))
	await _shot("finalized")
	var b := _button(box, "Un-finalize")
	_check("locked: its button is there", b != null and not b.disabled)
	if b != null:
		b.pressed.emit()
		await _frames(8)
	_check("locked: one press unlocks it, and the section goes", not bridge.is_finalized() and not box.visible, bridge.is_finalized())
	bridge.atlas_clear()


## A river with a name, shown in the right dock.
func _river() -> void:
	var named: Dictionary = {}
	for r in bridge.rivers(1):
		var m: Vector2 = r["points"][r["points"].size() / 2]
		var at: Dictionary = bridge.world_gen.river_at(m.x, m.y, 0.5, 1)
		if String(at.get("name", "")) != "" and int(at.get("cells", 0)) > 6:
			named = at
			break
	_check("river: the world has a named river", not named.is_empty())
	if named.is_empty():
		return
	app.right_dock_ctrl.show_river(named)
	await _open_right()
	var t := _text(app.right_dock)
	_check("river: the panel shows its name", t.contains(String(named["name"])), [named["name"], t.left(300)])
	## The tablet's row cuts a long name, so its tip has to carry the whole one.
	_check("river: the row's tip has the whole name", app.right_dock.find_children("*", "HBoxContainer", true, false).any(func(h): return h.tooltip_text == String(named["name"])))
	_check("river: no dead button is left", _button(app.right_dock, "Edit geometry") == null and _button(app.right_dock, "Analyse catchment") == null)
	var b := _button(app.right_dock, "Show catchment")
	_check("catch: the button is there", b != null and not b.disabled)
	if b != null:
		b.pressed.emit()
		await _frames(8)
		_check("catch: the map shades it", app.viewport.overlay.river_highlight_active(), app._status_labels["hint"].text)
		app.viewport.overlay.clear_river_highlight()
	await _shot("river")


## Show catchment on rivers that run into a larger one: the status line's number of cells is that of the river's own last
## cell, not of the cell it shares with its trunk. Only a river whose two numbers differ by half can tell them apart.
func _catch_tributaries() -> void:
	var gw := bridge.grid_size().x
	var seen := 0
	var bad := []
	for r in bridge.rivers(1):
		var p: PackedVector2Array = r["points"]
		if p.size() < 8 or seen == 3:
			continue
		var own: int = bridge.river_catchment(int(p[-2].y) * gw + int(p[-2].x)).count(1)
		if bridge.river_catchment(int(p[-1].y) * gw + int(p[-1].x)).count(1) < own * 3 / 2:
			continue
		seen += 1
		app.right_dock_ctrl.show_river(r)
		await _open_right()
		_button(app.right_dock, "Show catchment").pressed.emit()
		await _frames(3)
		if not app._status_labels["hint"].text.contains("%d cells" % own):
			bad.append([own, app._status_labels["hint"].text])
	app.viewport.overlay.clear_river_highlight()
	_check("catch: three tributaries, each shades its own land", seen == 3 and bad.is_empty(), [seen, bad])


## The value of the row `label` in `root`, or "" without that row.
func _row_value(root: Node, label: String) -> String:
	for l in root.find_children("*", "Label", true, false):
		if (l as Label).text == label and l.get_parent() is HBoxContainer and l.get_index() + 1 < l.get_parent().get_child_count():
			return String(l.get_parent().get_child(l.get_index() + 1).get("text"))
	return ""


## The figure the settlement panel prints is the one CIVIL ▸ Military lists for that place, for up to forty places. The
## figures must differ among them, or a neighbour's would pass.
func _defence() -> void:
	var want := {}
	for p in bridge.civ_military_summary_at(bridge.get_civ_year()).get("settlements", []):
		if (p as Dictionary).has("index") and p.has("defensibility") and want.size() < 40:
			want[int(p["index"])] = "%d %%" % int(round(100.0 * float(p["defensibility"])))
	var kinds := {}
	var bad := []
	for at in want:
		kinds[want[at]] = true
		app.select("settlement", at)
		await _open_right()
		if _row_value(app.right_dock, "Defensibility") != want[at]:
			bad.append([at, want[at], _row_value(app.right_dock, "Defensibility")])
	_check("defence: the world has different figures", kinds.size() > 3, kinds.keys())
	_check("defence: the panel shows each place its own", bad.is_empty() and not want.is_empty(), bad.slice(0, 5))
	app.select("", -1)


## Three routes between large places; the row of the first and of the last each opens the planner on its own route. Writes
## the three routes into the probe's own world.
func _routes() -> void:
	var s: Array = bridge.settlements()
	s.sort_custom(func(x, y): return int(x.get("population", 0)) > int(y.get("population", 0)))
	for k in 3:
		bridge.route_begin("mixed")
		for q in [s[k], s[k + 4]]:
			bridge.route_append_stop(float(q["x"]), float(q["y"]))
		bridge.route_commit()
	await _open("civilization", "Travel")
	app.workspace_panel("civilization").find_children("*", "InfrastructureWorkspace", true, false)[0]._refresh_routes_teaser()
	await _frames(6)
	var rows := _vp.find_children("*", "Button", true, false).filter(func(x): return x.tooltip_text == "Opens the Journey planner on this route.")
	_check("route: a row for each route", rows.size() == 3, rows.size())
	for i in ([0, 2] if rows.size() == 3 else []):
		rows[i].pressed.emit()
		await _frames(20)
		_check("route: row %d opens the planner on its route" % i, app.journey_planner_view._route_index == i, app.journey_planner_view._route_index)


## The packaging line of the tile export against the ending that its save dialog asks for.
func _packaging() -> void:
	app.open_data_manager_route("export_maps")
	await _frames(20)
	## The line's own row: the rail's route "Assets" shows a ".zip" of its own.
	var got := ""
	for l in app.data_manager_window.find_children("*", "Label", true, false):
		if (l as Label).text.to_lower() == "packaging" and l.is_visible_in_tree():
			got = _text(l.get_parent())
	## The line that says how to mark an area was cut on the phone (it is 11 px too long there with a longer sentence).
	var line: Label = app.data_manager_window._status_mid
	var need := line.get_theme_font("font").get_string_size(line.text, HORIZONTAL_ALIGNMENT_LEFT, -1, line.get_theme_font_size("font_size")).x
	_check("fits: the line about the marked area", line.text.contains("area") and need <= line.size.x + 0.5, [line.text, need, line.size.x])
	_check("packaging: the tile export says .zip", got.ends_with("\n.zip"), got)
	app.data_manager_window.hide()
	await _frames(4)


## Every different text the app holds, and where it was met first. Filled by `_grab`.
var _said := {}


## Takes every text, tip and placeholder under `root` into `_said`, hidden ones too: a tip or a closed fold is one press away.
func _grab(root: Node, where: String) -> void:
	for c in root.find_children("*", "Control", true, false):
		for t in [c.tooltip_text, str(c.text) if "text" in c else "", str(c.placeholder_text) if "placeholder_text" in c else ""]:
			if t.strip_edges().length() > 2 and not _said.has(t):
				_said[t] = where


## The words of the shared list in `t`, and names from the code: `like_this` and `likeThis`. A path, an address, a file's
## name and a model's name are no texts of ours, so a word with a `/`, `\\`, `.` or `:` in it is not looked at.
func _dev_words(t: String, words: PackedStringArray) -> PackedStringArray:
	var out := PackedStringArray()
	for w in words:
		if w.begins_with("="):
			if RegEx.create_from_string("(?<![A-Za-z0-9])%s(?![A-Za-z0-9])" % w.substr(1)).search(t):
				out.append(w)
		elif (t.strip_edges() == w.substr(1)) if w.begins_with("!") else t.contains(w):
			out.append(w)
	for part in t.replace("\n", " ").replace("\t", " ").split(" ", false):
		if not RegEx.create_from_string("[/\\\\.:]\\w").search(part) and _code_name.search(part) and not SAID_OK.any(func(k): return part.contains(k)):
			out.append(part)
	return out


var _code_name := RegEx.create_from_string("\\b[a-z]+_[a-z_]+\\b|\\b[a-z]{2,}[A-Z][a-z]+")
## Names that are written like code and are not: products and the files the exports write.
const SAID_OK := ["macOS", "iOS", "OpenGL", "tribal"]
const SAID_WINDOWS := ["open_faction_roster", "open_place_editor", "open_world_data", "open_city_viewer", "open_settlement_types", "open_vault_overview",
	"open_new_world", "open_project_picker", "open_shortcuts", "open_assistant_settings", "open_assistant_panel", "open_label_manager",
	"open_name_styles", "open_storage_locations", "open_travel_library", "open_asset_library", "open_quick_bar_window", "open_saved_journeys",
	"open_conflicts_list", "open_gen_info", "open_undo_history", "open_export_dialog", "layers_popover", "generation_rules_window"]


## Opens every window with every tab, the right dock for each kind of subject, every menu and Search, takes all their texts,
## and holds them against the list. A place is edited first, so that the "out of date" lines have a reason to show. Writes
## `texts_<form>.tsv` into the output folder. The credits and About are left out: they name the project's sources.
func _say() -> void:
	# Untrue until 2026-12-23: which choice of processor threads is the default, and three reasons without a sentence.
	var pop: PopupMenu = app.menus._cpu_threads_popup
	var rungs := range(pop.item_count).map(func(i): return pop.get_item_text(i)).filter(func(t): return t.contains("(default)"))
	_check("one choice of processor threads is the default, Automatic, as the engine is told", rungs == ["Automatic (default)"] and app.bridge.cpu_thread_count() == 0 if app.bridge.has_method("cpu_thread_count") else rungs == ["Automatic (default)"], rungs)
	for why in ["sea_level", "restore_new_world_rules", "revert_new_world_rules"]:
		_check("the reason %s is a sentence" % why, EngineBridge.stale_reason({"reason": why}) != why.replace("_", " "), EngineBridge.stale_reason({"reason": why}))
	bridge.civ_edit_settlement(0, {"pop": 4321})
	app.refresh_staleness()
	for s in [["", -1], ["settlement", 0], ["faction", 1]]:
		app.select(s[0], s[1])
		await _open_right()
		_grab(app.right_dock, "right dock ▸ %s" % (s[0] if s[0] != "" else "sample"))
	app.select("", -1)
	for route in ["import_heightmap", "import_gis", "import_world", "import_assets", "export_maps", "export_gis", "export_world", "export_assets", "val_defs"]:
		app.open_data_manager_route(route)
		await _frames(12)
		_grab(_vp, "Data manager ▸ " + route)
	app.data_manager_window.hide()
	var absent := PackedStringArray()
	for f in SAID_WINDOWS:
		if not app.has_method(f) and not (f in app):
			absent.append(f)
			continue
		if not app.has_method(f):
			app.get(f).open()
		elif f in ["open_faction_roster", "open_place_editor", "open_city_viewer"]:
			app.call(f, 1)
		else:
			app.call(f)
		await _frames(14)
		_grab(_vp, f)
		for tabs in _vp.find_children("*", "TabContainer", true, false):
			if tabs.is_visible_in_tree():
				for i in tabs.get_tab_count():
					tabs.current_tab = i
					await _frames(6)
					_grab(tabs, "%s ▸ %s" % [f, tabs.get_tab_title(i)])
		for w in _vp.find_children("*", "Window", true, false):
			if w.visible:
				w.hide()
		await _frames(3)
	_check("say: every window of the list opens", absent.is_empty(), absent)
	for d in ["world", "civilization", "cartography"]:
		app.select_domain(d)
		await _frames(6)
		_grab(app, "shell ▸ " + d)
	for m in _vp.find_children("*", "PopupMenu", true, false):
		m.about_to_popup.emit()
		for i in m.item_count:
			for t in [m.get_item_text(i), m.get_item_tooltip(i)]:
				if t.length() > 2 and not _said.has(t):
					_said[t] = "menu " + String(m.name)
	for r in _index():
		for k in ["title", "blurb", "why", "group"]:
			if String(r.get(k, "")).length() > 2 and not _said.has(String(r[k])):
				_said[String(r[k])] = "Search ▸ " + String(r.get("title", ""))
	if _arg("--mutate") == "say":
		_said["The engine's reason, shown as it is"] = "mutant"
	var words := PackedStringArray()
	for l in FileAccess.get_file_as_string("res://tools/gui_banned_words.txt").replace("\r", "").split("\n"):
		if l.strip_edges() != "" and not l.begins_with("#"):
			words.append(l)
	_check("say: the word list is there", words.size() > 50, words.size())
	var f := FileAccess.open("%s/texts_%s.tsv" % [_out, _form], FileAccess.WRITE)
	var bad := PackedStringArray()
	for t in _said:
		f.store_line("%s\t%s" % [_said[t], String(t).replace("\n", " / ").replace("\t", " ")])
		## Generation info lists the settings by key, so that a world can be made again from it.
		var found := _dev_words(t, words) if not String(t).begins_with("Cartalith native port") else PackedStringArray()
		if not found.is_empty():
			bad.append("%s | %s | %s" % [found, _said[t], String(t).left(160).replace("\n", " ")])
	f.close()
	for l in bad:
		print("GTXT SAID ", l)
	_check("say: enough texts were met", _said.size() > 2000, _said.size())
	_check("say: none of %d texts holds a developer word" % _said.size(), bad.is_empty(), bad.size())


## The screens that changed most, for the owner's before and after.
func _frames_of_screens() -> void:
	if not OS.get_cmdline_user_args().has("--shots"):
		return
	app.select("", -1)
	for s in [["world", "Generate"], ["cartography", "Layers"], ["cartography", "Style"], ["world", "Ecology"], ["civilization", "Relationships"]]:
		await _open(s[0], s[1])
		var ws = app.workspace_panel(s[0])
		var up: Node = ws
		while up != null and not (up is ScrollContainer):
			up = up.get_parent()
		if up != null:
			(up as ScrollContainer).scroll_vertical = 1 << 20
		await _shot("%s_%s" % s)
	app.open_data_manager_route("export_maps")
	await _frames(20)
	await _shot("export_maps")
	app.data_manager_window.hide()
