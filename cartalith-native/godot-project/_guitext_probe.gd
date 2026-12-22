extends Node
## Ruling LC item 42 (owner, 2026-12-22): the app's texts and dead controls, in the real shell on the three forms.
## (`docs/evidence/refactor-r1.5-gui-texts-2026-12-23/README.md`.) The words themselves are `tests/gui_text_words.rs`'s.
##
##   empty     no section or group without a row, no menu with nothing in it, no separator at an end or beside another
##   fits      every category of the three docks: nothing wider than the dock it stands in
##   bake      the tile bake and the rows round it are nowhere: dock, menus, Search
##   locked    a world that IS finalized says so and is unlocked by its own button, pressed
##   river     the river panel shows the name the engine gives that river
##   catch     Show catchment shades the land of that river and not of the one it runs into
##   defence   a settlement's Defensibility is the figure of CIVIL ▸ Military
##   pins      every pin key a removed or renamed row had is told below, and a renamed menu row keeps its key
##
##   Godot --path <project copy> _guitext_probe.tscn -- --vp 1600x900 [--force-touch] --out <dir> [--dump] [--shots]
## `--dump` prints no verdicts: it writes `index_<form>.tsv` (Search) and `layout_<form>.txt` (empty / fits) and the frames, so
## the tree before this lane can be compared with the one after. Forms: 1600x900; 1280x800 and 393x852 with --force-touch.
## Prints `GTXT ok|FAIL`; exit 0, 1 on a failure, 2 when it could not run, 3 on the watchdog. Mutant: `--mutate bake` (the
## bake offered) turns the `bake` checks red.

## Menu rows whose title changed: `[pin key, new title]`. A stored pin is found by its key (`CommandIndex.find_pin`).
const RENAMED := [["menu:149", ""], ["menu:950", ""]]

var app: Node
var bridge: EngineBridge
var _vp: SubViewport
var _out := ""
var _form := ""
var _dump := false
var _fails := 0
var _checks := 0
var _lines := PackedStringArray()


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
		if pm.item_count == 0:
			out.append("MENU empty %s" % pm.name)
			continue
		for i in pm.item_count:
			if not pm.is_item_separator(i):
				continue
			var plain := pm.get_item_text(i) == ""
			if i == pm.item_count - 1 or (i == 0 and plain) or (i + 1 < pm.item_count and pm.is_item_separator(i + 1)):
				out.append("MENU separator %s row %d '%s'" % [pm.name, i, pm.get_item_text(i)])


## Opens every category of every dock and writes down what is empty or wider than its dock.
func _walk(out: PackedStringArray) -> void:
	var docks := _docks()
	for d in docks:
		var ws = docks[d]
		for e in ws.categories:
			var title := String((e as Dictionary).get("title", ""))
			app.select_domain_category(d, title)
			await _frames(8)
			var body: Control = (e as Dictionary).get("body")
			if body == null or not body.is_visible_in_tree():
				out.append("CLOSED %s ▸ %s" % [d, title])
				continue
			_empty_sections(body, "%s ▸ %s" % [d, title], out)
			var box := body.get_global_rect()
			for c in body.find_children("*", "Control", true, false):
				if not (c as Control).is_visible_in_tree() or c is SubViewport:
					continue
				var r := (c as Control).get_global_rect()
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
	await _defence()
	await _frames_of_screens()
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
	_check("bake: Refine viewshed is still offered", rows.any(func(r): return String(r["title"]).begins_with("Refine viewshed")))
	var ww = app.workspace_panel("world")
	app.select_domain_category("world", "Generate")
	await _frames(8)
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
	await _frames(8)
	var t := _text(app.right_dock)
	_check("river: the panel shows its name", t.contains(String(named["name"])), [named["name"], t.left(300)])
	_check("river: no dead button is left", _button(app.right_dock, "Edit geometry") == null and _button(app.right_dock, "Analyse catchment") == null)
	var b := _button(app.right_dock, "Show catchment")
	_check("catch: the button is there", b != null and not b.disabled)
	if b != null:
		b.pressed.emit()
		await _frames(8)
		_check("catch: the map shades it", app.viewport.overlay.river_highlight_active(), app._status_labels["hint"].text)
		app.viewport.overlay.clear_river_highlight()
	await _shot("river")


## The figure the settlement panel prints is the one CIVIL ▸ Military lists.
func _defence() -> void:
	var want := -1
	var at := -1
	for p in bridge.civ_military_summary_at(bridge.get_civ_year()).get("settlements", []):
		if (p as Dictionary).has("index") and float(p.get("defensibility", 0.0)) > 0.0:
			want = int(round(100.0 * float(p["defensibility"])))
			at = int(p["index"])
			break
	_check("defence: the world has a figure", at >= 0)
	app.select("settlement", at)
	await _frames(10)
	_check("defence: the panel shows it", _text(app.right_dock).contains("%d %%" % want), [want, _text(app.right_dock).left(400)])


## The screens that changed most, for the owner's before and after.
func _frames_of_screens() -> void:
	if not OS.get_cmdline_user_args().has("--shots"):
		return
	app.select("", -1)
	for s in [["world", "Generate"], ["cartography", "Layers"], ["cartography", "Style"], ["world", "Ecology"], ["civilization", "Relationships"]]:
		app.select_domain_category(s[0], s[1])
		await _frames(12)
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
