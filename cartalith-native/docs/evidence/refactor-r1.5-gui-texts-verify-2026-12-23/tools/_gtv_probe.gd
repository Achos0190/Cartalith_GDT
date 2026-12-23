extends Node
## The checker's probe for `r1.5-gui-texts`. Legs: empty, regolith, displays, route, reopen, texts. Prints `GV ok|FAIL|NOTE`.
var app; var b; var _vp: SubViewport; var _f := 0; var _n := 0
func arg(n: String, d := "") -> String:
	var a := OS.get_cmdline_user_args(); var i := a.find(n); return a[i + 1] if i >= 0 and i + 1 < a.size() else d
func ok(w: String, c: bool, g: Variant = "") -> void:
	_n += 1; _f += 0 if c else 1; print("GV %s %s%s" % ["ok  " if c else "FAIL", w, "" if c else "  -- " + str(g).left(600)])
func note(g: Variant) -> void: print("GV NOTE ", str(g).left(1500))
func fr(n := 6) -> void:
	for i in n: await get_tree().process_frame
func text(root: Node) -> String:
	var o := PackedStringArray()
	for l in root.find_children("*", "Label", true, false):
		if l.is_visible_in_tree(): o.append(l.text)
	return "\n".join(o)
func row(root: Node, name_: String) -> Array:   ## the value and the tip of the field row labelled `name_`
	for l in root.find_children("*", "Label", true, false):
		if l.text.to_lower() == name_.to_lower() and l.is_visible_in_tree():
			var p: Node = l.get_parent()
			var vals := []; var tips := [l.tooltip_text]
			for c in p.get_children() + [p]:
				if c is Control and c.tooltip_text != "": tips.append(c.tooltip_text)
				if c is Label and c != l: vals.append(c.text)
			return [vals, tips]
	return []
func btn(root: Node, t: String) -> Button:
	for x in root.find_children("*", "Button", true, false):
		if x.is_visible_in_tree() and x.text.to_lower().begins_with(t.to_lower()): return x
	return null
func world(seed := 24601) -> void:
	b.generate({"seed": seed, "width_km": 900.0, "grid_w": 384, "grid_h": 246}); await idle()
func idle() -> void:
	await fr()
	while b.generating: await fr(2)
	await fr(40)
func cards() -> void:
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null: app.get(n).hide()
	if app._bank_offer != null: app._close_bank_offer()
func _ready() -> void:
	get_tree().create_timer(800.0).timeout.connect(func(): print("GV WATCHDOG"); get_tree().quit(3))
	var s := arg("--vp", "1600x900").split("x"); _vp = SubViewport.new(); _vp.size = Vector2i(int(s[0]), int(s[1])); _vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS; add_child(_vp)
	app = load("res://shell/app.tscn").instantiate(); _vp.add_child(app)
	await get_tree().create_timer(2.0).timeout
	b = app.bridge; cards()
	if arg("--open") != "":
		await leg_reopened(); fin(); return
	for l in arg("--legs", "empty,regolith,displays,route,reopen,texts").split(","):
		print("=== ", l); await call("leg_" + l)
	fin()
func fin() -> void:
	print("GV RESULT %d checks, %d failed" % [_n, _f]); get_tree().quit(1 if _f > 0 else 0)

func right() -> void:
	if DccTheme.is_phone(): app.phone_show_right_sheet(); await get_tree().create_timer(0.6).timeout
	await fr(10)

func leg_empty() -> void:
	ok("premise: no world", not b.has_world)
	app.right_dock_ctrl.show_river({}); await right()
	ok("empty: river panel says none is selected", text(app.right_dock).contains("No river selected"), text(app.right_dock))
	app.select("settlement", 0); await right()
	note(["empty world, settlement 0 selected", text(app.right_dock).left(200)])
	ok("empty: defence reads a dash, not a figure", app.right_dock_ctrl._defence_of(0, 0) == "", app.right_dock_ctrl._defence_of(0, 0))
	app.right_dock_ctrl._show_river_catchment()
	app.open_journey_planner_with_route(0); await fr(10)
	note(["empty: planner on route 0 of none", app.journey_planner_view != null])
	app.select_domain_category("civilization", "Travel"); await fr(10)
	app.open_data_manager_route("export_maps"); await fr(20)
	var t := all_text(app.data_manager_window)
	note(["export maps without a world, has .zip", t.contains(".zip"), "has .ctl", t.contains(".ctl")])
	ok("empty: packaging reads .zip", t.contains(".zip") and not t.contains(".ctl"), t.left(500))
	app.data_manager_window.hide(); await fr(4)
	var box: Node = app.workspace_panel("world").find_child("FinalizeBox", true, false)
	ok("empty: no Finalize section", box != null and not box.visible)

func all_text(root: Node) -> String:
	var o := PackedStringArray()
	for l in root.find_children("*", "Control", true, false):
		if "text" in l and l.is_visible_in_tree(): o.append(str(l.text))
	return "\n".join(o)

func leg_regolith() -> void:
	for w in [[24601, 900.0], [77, 300.0], [5, 3200.0]]:
		b.generate({"seed": w[0], "width_km": w[1], "grid_w": 384, "grid_h": 246}); await idle()
		await rego(str(w))
func rego(which: String) -> void:
	var g: Vector2i = b.grid_size(); var n := 0; var pos := 0; var top := 0.0; var land := 0; var shown := ""
	for y in range(0, g.y, 2):
		for x in range(0, g.x, 2):
			var c: Dictionary = b.sample_cell(x, y) if b.has_method("sample_cell") else b.world_gen.sample_cell(x, y)
			n += 1
			if not c.has("regolith_m"): continue
			land += 1
			var r := float(c["regolith_m"])
			if r > 0.0: pos += 1; top = maxf(top, r)
			if r > 0.05 and shown == "": shown = app.right_dock_ctrl._sample_text("regolith_m", c) if app.right_dock_ctrl.has_method("_sample_text") else str(r)
	note([which, "cells asked", n, "with a value", land, "above 0", pos, "most m", top, "reads", shown])
	ok("regolith: some cell reads above 0, world %s" % which, pos > 0)

func leg_displays() -> void:
	if not b.has_world: await world()
	var named := 0; var un := 0; var bad := []; var catch_bad := []; var seen := 0
	for r in b.rivers(1):
		var pts: PackedVector2Array = r["points"]; var m := pts[pts.size() / 2]
		var at: Dictionary = b.world_gen.river_at(m.x, m.y, 0.5, 1)
		if at.is_empty(): continue
		seen += 1
		if seen > 60: break
		app.right_dock_ctrl.show_river(at); await fr(3)
		if seen == 1: await right()
		var rw := row(app.right_dock, "Name"); var nm := String(at.get("name", ""))
		if nm != "": named += 1
		else: un += 1
		if rw.is_empty() or not str(rw[0]).contains(nm if nm != "" else "—") or (nm == "" and not str(rw[1]).contains("no name")): bad.append([nm, rw])
		if seen <= 12:
			app.viewport.overlay.clear_river_highlight(); app.right_dock_ctrl._show_river_catchment(); await fr(3)
			if not app.viewport.overlay.river_highlight_active(): catch_bad.append([nm, pts.size()])
	note(["rivers", "named", named, "without", un])
	ok("river: every panel shows the engine's own name or a dash with its reason", bad.is_empty() and named > 0, bad)
	ok("river: Show catchment shades something for each", catch_bad.is_empty(), catch_bad)
	app.viewport.overlay.clear_river_highlight()
	var want := {}
	for p in b.civ_military_summary_at(b.get_civ_year()).get("settlements", []):
		if p.has("index") and p.has("defensibility"): want[int(p["index"])] = "%d %%" % int(round(100.0 * float(p["defensibility"])))
	bad = []; var dash := 0; var S: Array = b.settlements()
	for i in S.size():
		if i % maxi(1, S.size() / 40) != 0: continue
		app.select("settlement", i); await fr(4)
		var rw := row(app.right_dock, "Defensibility")
		if not want.has(i): dash += 1
		if rw.is_empty() or not str(rw[0]).contains(want.get(i, "—")): bad.append([i, want.get(i, "—"), rw])
	note(["defence", "places", S.size(), "with a figure", want.size(), "asked without", dash, want.values().slice(0, 8)])
	ok("defence: the panel's figure is the engine's for each", bad.is_empty(), bad.slice(0, 5))
	var vals := {}
	for v in want.values(): vals[v] = true
	ok("defence: the figures differ from place to place", vals.size() > 3, vals.keys())

func leg_route() -> void:
	if not b.has_world: await world()
	var S: Array = b.settlements(); var made := 0
	S.sort_custom(func(x, y): return int(x.get("pop", 0)) > int(y.get("pop", 0)))
	for k in 5:
		var p: Dictionary = S[k]; var q: Dictionary = S[k + 5]
		b.route_begin("mixed"); b.route_append_stop(float(p["x"]), float(p["y"])); b.route_append_stop(float(q["x"]), float(q["y"]))
		note(["route_commit", b.route_commit()])
	var n: int = b.route_count() if b.has_method("route_count") else (b.world_gen.route_count() if b.world_gen.has_method("route_count") else -1)
	note(["routes", n])
	if n < 2: ok("premise: two routes", false, n); return
	note(app.workspace_panel("civilization").categories.map(func(e): return e["title"]))
	var iw = app.workspace_panel("civilization").find_children("*", "InfrastructureWorkspace", true, false)
	note(["infra", iw.size()])
	for want in [n - 2, 0, n - 1]:
		await open("civilization", "Travel")
		var hits := []
		iw[0]._refresh_routes_teaser()
		await fr(6)
		for x in _vp.find_children("*", "Button", true, false):
			if x.tooltip_text == "Opens the Journey planner on this route.": hits.append(x)
		if want == n - 2: ok("route: a row for each", hits.size() == n, [hits.size(), n])
		if want == n - 2: note(["rows shown", hits.filter(func(x): return x.is_visible_in_tree()).size()])
		if hits.size() <= want: ok("route: row", false, [want, hits.size()]); continue
		hits[want].pressed.emit(); await fr(20)
		var pv = app.journey_planner_view
		var cur = pv.get("_route_index") if "_route_index" in pv else (pv.get("_sel") if "_sel" in pv else null)
		note(["row", want, "planner is on", cur])
		ok("route: row %d opens the planner on it" % want, cur != null and int(cur) == want, cur)

func open(d: String, c: String) -> void:
	app.select_domain_category(d, c)
	if DccTheme.is_phone(): app.phone_hide_right_sheet(); app.set_phone_detent("full"); await get_tree().create_timer(0.4).timeout
	await fr(10)

## A finalized world saved, opened again in a new process, still says so and is unlocked; and Water access before and after Recompute.
func leg_reopen() -> void:
	if not b.has_world: await world()
	var r: Dictionary = b.bake_all(0); b.set_finalized(true); note(["finalized", b.is_finalized(), r.get("ok")])
	var p := arg("--save")
	app._write_project(p); await fr(30)
	ok("reopen: saved", FileAccess.file_exists(p), p)
func leg_reopened() -> void:
	app.open_project_busy(arg("--open")); await get_tree().create_timer(3.0).timeout; await idle(); cards()
	ok("reopened: a world", b.has_world); note(["finalized", b.is_finalized()])
	ok("reopened: still finalized", b.is_finalized())
	await open("world", "Generate")
	var box: Control = app.workspace_panel("world").find_child("FinalizeBox", true, false)
	ok("reopened: the section stands there without any help", box.is_visible_in_tree() and text(box).contains("finalized"), text(box))
	note(["a setting while locked", b.param_set("sea_level", 0.5), b.param_get("sea_level")])
	scan("finalized")
	app.select("settlement", 0); await right()
	note(["Water access, opened", row(app.right_dock, "Water access")])
	var uf := btn(box, "Un-finalize"); ok("reopened: Un-finalize is there", uf != null)
	await open("world", "Generate")
	uf = btn(box, "Un-finalize")
	if uf != null: uf.pressed.emit(); await fr(10)
	ok("reopened: unlocked", not b.is_finalized() and not box.visible)
	var res = b.recompute_civilisation() if b.has_method("recompute_civilisation") else b.world_gen.recompute_civilisation()
	await fr(30); note(["recompute", str(res).left(200)])
	app.select("", -1); await fr(4); app.select("settlement", 0); await right()
	note(["Water access, after Recompute", row(app.right_dock, "Water access")])
	b.atlas_clear()

## Every visible text and every tooltip and menu row that speaks of the bake.
func scan(when: String) -> void:
	var out := {}
	for c in _vp.find_children("*", "Control", true, false):
		for t in [c.tooltip_text, str(c.text) if "text" in c else ""]:
			if RegEx.create_from_string("(?i)\\bbak(e|ed|ing)\\b|atlas|finaliz").search(t): out[("%s | " % ("shown" if c.is_visible_in_tree() else "hidden")) + t.left(170)] = true
	for m in _vp.find_children("*", "PopupMenu", true, false):
		for i in m.item_count:
			for t in [m.get_item_text(i), m.get_item_tooltip(i)]:
				if RegEx.create_from_string("(?i)\\bbak(e|ed|ing)\\b|atlas|finaliz").search(t): out["menu %s | %s" % [m.name, t.left(170)]] = true
	for k in out: note([when, k])
func leg_texts() -> void:
	if not b.has_world: await world()
	for d in ["world", "civilization", "cartography"]:
		for e in app.workspace_panel(d).categories: await open(d, String(e["title"]))
	scan("plain world")

## Icons placed by the rules: does Edit ▸ Undo take them back, as the note says?
func leg_icons() -> void:
	await world()
	await open("cartography", "Icons")
	var fams = b.icon_placement_families(); note(["families", str(fams).left(300)])
	var before: int = b.icon_list().size()
	var hits := []
	for x in app.workspace_panel("cartography").find_children("*", "Button", true, false):
		if x.is_visible_in_tree() and (x.text.to_lower().begins_with("place") or x.text.to_lower().begins_with("generate")): hits.append(x)
	note(["buttons", hits.map(func(x): return x.text)])
	for h in hits:
		if h.disabled: continue
		var n0: int = b.icon_list().size(); h.pressed.emit(); await fr(20)
		var n1: int = b.icon_list().size()
		if n1 > n0:
			var u = b.world_gen.undo_history() if b.world_gen.has_method("undo_history") else null
			note(["placed by", h.text, n1 - n0, "newest history", str(u).left(300)])
			app.undo() if app.has_method("undo") else app.menus._on_edit(app.menus.ID_UNDO)
			await fr(20)
			ok("icons: one Undo takes them back", b.icon_list().size() == n0, [n0, n1, b.icon_list().size()])
			return
	ok("premise: icons were placed", false, b.icon_list().size())

## Every window and tab, measured: cut texts, controls outside their window, texts over each other, headings with nothing under them.
var _aud := {}
func shut() -> void:
	for w in _vp.find_children("*", "Window", true, false):
		if w.visible and not (w is PopupMenu and false): w.hide()
	await fr(4)
func say(k: String, where: String, t: String) -> void:
	_aud["%s | %s | %s" % [k, where, t.replace("\n", " ").left(150)]] = true
var _txt := {}
func grab(root: Node, where: String) -> void:
	for c in root.find_children("*", "Control", true, false):
		for t in [c.tooltip_text, str(c.text) if "text" in c else "", str(c.placeholder_text) if "placeholder_text" in c else ""]:
			if t.strip_edges().length() > 2 and not _txt.has(t): _txt[t] = where + (" [tip]" if t == c.tooltip_text else "")
func audit(root: Node, where: String, frame: Rect2) -> void:
	grab(root, where)
	var leaf := []
	for c in root.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree(): continue
		var r: Rect2 = c.get_global_rect()
		var sc := false; var up: Node = c.get_parent()
		while up != null and up != root:
			if up is ScrollContainer:
				sc = true
				if r.size.x > 0 and r.end.x > up.get_global_rect().end.x + 1.0 and up.horizontal_scroll_mode == ScrollContainer.SCROLL_MODE_DISABLED and (c is Label or c is Button):
					say("WIDER THAN ITS PANE", where, str(c.text))
				break
			up = up.get_parent()
		if c is Label or c.get_class() == "Button":
			if c.text.strip_edges() == "": continue
			if not sc and frame.size.x > 0 and r.end.x > frame.end.x + 1.0: say("OUTSIDE", where, c.text)
			var f: Font = c.get_theme_font("font"); var fs: int = c.get_theme_font_size("font_size")
			if c.autowrap_mode == TextServer.AUTOWRAP_OFF:
				var need := 0.0
				for ln in c.text.split("\n"): need = maxf(need, f.get_string_size(ln, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x)
				if need > r.size.x / maxf(0.01, c.get_global_transform().get_scale().x) + 1.5: say("CUT", where, "%s  %d of %d" % [c.text.left(110), int(r.size.x), int(need)])
			elif c is Label and c.max_lines_visible > 0 and c.get_line_count() > c.max_lines_visible: say("CUT LINES", where, c.text)
			leaf.append([r, c])
	for i in leaf.size():
		for j in range(i + 1, leaf.size()):
			var x: Rect2 = leaf[i][0].intersection(leaf[j][0])
			if x.size.x > 3.0 and x.size.y > 5.0 and not leaf[i][1].is_ancestor_of(leaf[j][1]) and not leaf[j][1].is_ancestor_of(leaf[i][1]): say("OVER EACH OTHER", where, "%s  AND  %s" % [leaf[i][1].text.left(60), leaf[j][1].text.left(60)])
	for m in root.find_children("*", "MarginContainer", true, false):
		if m.get_child_count() != 1 or not (m.get_child(0) is VBoxContainer) or not m.is_visible_in_tree(): continue
		if m.get_child(0).get_children().any(func(c): return c is Control and c.visible and not c.is_queued_for_deletion()): continue
		var h := m.get_parent().get_child(m.get_index() - 1) if m.get_index() > 0 else null
		var tt := ""
		if h != null:
			for l in h.find_children("*", "Label", true, false) + ([h] if h is Label else []): tt += l.text + " "
		if tt.strip_edges() != "": say("EMPTY SECTION", where, tt)
	## A heading that is the last thing in its column.
	for l in root.find_children("*", "Label", true, false):
		if l.is_visible_in_tree() and l.text.begins_with("§"):
			var p: Node = l
			while p.get_parent() != null and p.get_parent() != root and not (p.get_parent() is VBoxContainer and p.get_parent().get_child_count() > 1): p = p.get_parent()
			var after := p.get_parent().get_children().slice(p.get_index() + 1).filter(func(c): return c is Control and c.visible and c.size.y > 4 and not c.is_queued_for_deletion())
			if after.is_empty(): say("HEADING ALONE", where, l.text)
func look(name_: String) -> void:
	await fr(14)
	var n := 0
	for w in _vp.find_children("*", "Window", true, false):
		if not w.visible or w is PopupMenu: continue
		n += 1
		var fr_ := Rect2(Vector2.ZERO, w.size)
		var tabs := w.find_children("*", "TabContainer", true, false).filter(func(t): return t.is_visible_in_tree())
		if tabs.is_empty(): audit(w, name_, fr_)
		else:
			for i in tabs[0].get_tab_count():
				tabs[0].current_tab = i; await fr(6); audit(w, "%s ▸ %s" % [name_, tabs[0].get_tab_title(i)], fr_)
	if n == 0: audit(app, name_ + " (in the shell)", Rect2(Vector2.ZERO, _vp.size))
func leg_wins() -> void:
	await world(); cards()
	for d in ["world", "civilization", "cartography"]:
		for e in app.workspace_panel(d).categories:
			await open(d, String(e["title"])); audit(app.workspace_panel(d), "dock %s ▸ %s" % [d, e["title"]], Rect2())
	await open("civilization", "Settlements")
	for s in [["", -1], ["settlement", 0], ["faction", 1]]:
		app.select(s[0], s[1]); await right(); audit(app.right_dock, "right dock ▸ %s" % (s[0] if s[0] != "" else "sample"), Rect2())
	for r in b.rivers(1):
		var m: Vector2 = r["points"][r["points"].size() / 2]; app.right_dock_ctrl.show_river(b.world_gen.river_at(m.x, m.y, 0.5, 1)); break
	await right(); audit(app.right_dock, "right dock ▸ river", Rect2())
	if DccTheme.is_phone(): app.phone_hide_right_sheet()
	for route in ["import_heightmap", "import_gis", "import_world", "import_assets", "export_maps", "export_gis", "export_world", "export_assets", "val_defs"]:
		app.open_data_manager_route(route); await look("data ▸ " + route); await shut()
	var opens := {"factions": func(): app.open_faction_roster(1), "place editor": func(): app.open_place_editor(0), "world data": func(): app.open_world_data(), "city viewer": func(): app.open_city_viewer(0),
		"settlement types": func(): app.open_settlement_types(), "vault": func(): app.open_vault_overview(), "new world": func(): app.open_new_world(), "open project": func(): app.open_project_picker(), "shortcuts": func(): app.open_shortcuts(),
		"assistant settings": func(): app.open_assistant_settings(), "assistant": func(): app.open_assistant_panel(), "label manager": func(): app.open_label_manager(), "name styles": func(): app.open_name_styles(), "storage": func(): app.open_storage_locations(),
		"travel library": func(): app.open_travel_library(), "asset library": func(): app.open_asset_library(), "quick bar": func(): app.open_quick_bar_window(), "saved journeys": func(): app.open_saved_journeys(), "conflicts": func(): app.open_conflicts_list(),
		"generation info": func(): app.open_gen_info(), "undo history": func(): app.open_undo_history(), "credits": func(): app.open_credits(), "about": func(): app.open_about(), "export image": func(): app.open_export_dialog(), "planner": func(): app.open_journey_planner()}
	for k in opens:
		opens[k].call(); await look(k); await shut()
	if app.has_method("open_layers_popover"): app.open_layers_popover(); await look("layers"); await shut()
	for m in _vp.find_children("*", "PopupMenu", true, false):
		m.about_to_popup.emit()
		for i in m.item_count:
			for t in [m.get_item_text(i), m.get_item_tooltip(i)]:
				if t.length() > 2 and not _txt.has(t): _txt[t] = "menu " + String(m.name)
	app._command_index = null
	for r in app._ensure_command_index().all():
		for k in r:
			if r[k] is String and String(r[k]).length() > 2 and not _txt.has(r[k]): _txt[r[k]] = "search " + String(k)
	var tf := FileAccess.open(arg("--texts"), FileAccess.WRITE)
	for t in _txt: tf.store_line("%s\t%s" % [_txt[t], t.replace("\n", " / ").replace("\t", " ")])
	tf.close()
	var K := _aud.keys(); K.sort()
	for k in K: print("AUD ", k)
	ok("walk done", true)

func leg_catch() -> void:
	await world()
	var g: Vector2i = b.grid_size(); var ck := float(b.world_crs().get("cell_km", 0.0)); var n := 0; var off := []; var through := 0; var ratio := []
	var rv: Array = b.rivers(1)
	for r in rv:
		var p: PackedVector2Array = r["points"]
		if p.size() < 8: continue
		n += 1
		if n > 60: break
		app.right_dock_ctrl._river = r; app.right_dock_ctrl._show_river_catchment()
		var at := p[p.size() - 2]; var m: PackedByteArray = b.river_catchment(int(at.y) * g.x + int(at.x))
		var inside := 0
		for q in p.slice(0, p.size() - 1): inside += int(m[int(q.y) * g.x + int(q.x)] != 0)
		if inside < p.size() - 1: off.append([r.get("index"), inside, p.size()])
		var last := p[p.size() - 1]
		if m[int(last.y) * g.x + int(last.x)] != 0: through += 1
		ratio.append(snappedf(m.count(1) * ck * ck / maxf(0.001, float(r.get("catchment_km2", 0.0))), 0.01))
	ratio.sort()
	note(["catchments", n, "of", rv.size(), "not holding their whole river", off.size(), off.slice(0, 6), "holding the junction cell", through, "area against the panel's Catchment row: low, middle, high", ratio[0], ratio[ratio.size() / 2], ratio[-1]])
	ok("catch: the shaded land holds the river itself", off.size() <= n / 10, off.slice(0, 6))

## After each act: what became of the rivers the map draws?
func rset() -> Dictionary:
	var o := {}
	for r in b.rivers(1):
		for p in r["points"]: o[Vector2i(int(p.x), int(p.y))] = true
	return o
func rcmp(what: String, a: Dictionary, na: int, f0) -> void:
	var c := rset(); var both := 0
	for k in a: both += int(c.has(k))
	var f1: PackedFloat32Array = heights(); var moved := 0; var fl := 0
	for i in range(f0.size()): moved += int(f0[i] != f1[i])
	print("GV RIV %s | land cells moved %d | rivers %d -> %d | river cells %d -> %d, kept %d, new %d, gone %d" % [what, moved, na, b.rivers(1).size(), a.size(), c.size(), both, c.size() - both, a.size() - both])
func heights() -> PackedFloat32Array:
	var o := PackedFloat32Array(); var g: Vector2i = b.grid_size()
	for y in range(0, g.y, 3):
		for x in range(0, g.x, 3): o.append(float(b.world_gen.sample_cell(x, y).get("elevation_m", 0.0)))
	return o
func stroke(feature: String, pts: Array) -> void:
	note([feature, b.sculpt_set_feature(feature)])
	b.sculpt_begin_stroke()
	for p in pts: b.sculpt_add_point(p.x, p.y)
	b.sculpt_end_stroke()
	var r: Dictionary = b.sculpt_commit("gtv"); note(["commit", str(r).left(260)]); await fr(20)
func leg_riv() -> void:
	for w in [[24601, 900.0], [5, 3200.0]]:
		b.generate({"seed": w[0], "width_km": w[1], "grid_w": 384, "grid_h": 246, "carve_fjords": false}); await idle(); print("GV RIV world ", w)
		var rv: Array = b.rivers(1); rv.sort_custom(func(x, y): return x["points"].size() > y["points"].size())
		var p: PackedVector2Array = rv[0]["points"]; var m := p[p.size() / 2]
		var a := rset(); var n := rv.size(); var h := heights()
		await stroke("mountain", [m + Vector2(-14, -9), m, m + Vector2(14, 9)]); rcmp("sculpt: a mountain across the longest river", a, n, h)
		a = rset(); n = b.rivers(1).size(); h = heights()
		await stroke("river", [m + Vector2(-30, 12), m + Vector2(-15, 20), m + Vector2(10, 24)]); rcmp("sculpt: a River stamp", a, n, h)
		a = rset(); n = b.rivers(1).size(); h = heights()
		note(["fjords", str(b.carve_fjords()).left(200)]); await fr(20); rcmp("Carve fjords", a, n, h)
		a = rset(); n = b.rivers(1).size(); h = heights()
		var ww = app.workspace_panel("world"); var op: Dictionary = ww._erode_defaults(); note(["erode", str(b.world_gen.erode_op(op)).left(200)]); await fr(20); rcmp("Droplet erosion", a, n, h)
		a = rset(); n = b.rivers(1).size(); h = heights()
		note(["recompute stale", str(b.world_gen.recompute_stale_stages()).left(200) if b.world_gen.has_method("recompute_stale_stages") else "none"]); await fr(20); rcmp("Recompute (stale stages)", a, n, h)
		a = rset(); n = b.rivers(1).size(); h = heights()
		b.civ_recompute(); await fr(20); rcmp("Recompute civilisation", a, n, h)

func leg_place() -> void:
	await world()
	for d in ["world", "civilization", "cartography"]:
		for e in app.workspace_panel(d).categories:
			for c in (e["body"] as Node).find_children("*", "Control", true, false):
				if "text" in c and str(c.text).to_lower().lstrip("§ ") in ["clear places & routes", "clear ways & journeys", "recompute civilisation", "terrain layers", "clear territory", "clear territory…", "droplet erosion", "carve fjords", "colour relief", "city-states", "saved looks"]:
					note([d, e["title"], c.text])
	var pm = _vp.find_children("*", "PopupMenu", true, false)
	for m in pm:
		for i in m.item_count:
			if m.get_item_text(i) in ["Use the app's own light", "Clear this world's baked tiles…", "GPU acceleration"] or m.get_item_text(i).begins_with("Lighting"): note(["menu", m.name, m.get_parent().name, m.get_item_text(i)])
