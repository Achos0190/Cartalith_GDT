extends Node
## Independent check of `r1.5-shell-finds` (`refactor-r1.5-shell-finds-verify-2026-12-23`). Runs in the branch's copy and in the
## copy of the tree before it. Legs: `dump` (which way the engine calls nearest, at 400 points, to compare the two trees), `ways`,
## `prov`, `drag`, `stops`. Truth is never read from the rule under test: a drawn way is judged by pixels or by the map's own
## row, a line or a frame by a full redraw. usage: -- --out <dir> --legs a,b [--vp WxH] [--force-touch]
## Prints `SF ok|FAIL`, `NOTE`, `SF RESULT`; exit 0, 1, 3 (watchdog). Never writes outside --out.

var app: Node
var ov: Control
var ws: Node
var b: EngineBridge
var _vp: SubViewport
var _out := ""
var _n := 0
var _bad := 0

func _ok(what: String, cond: bool, got: Variant = "") -> void:
	_n += 1
	_bad += int(not cond)
	print("SF %s %s%s" % ["ok  " if cond else "FAIL", what, "" if cond else "  -- " + str(got).left(600)])

func _note(t: Variant) -> void:
	print("NOTE ", str(t).left(1500))

func _frames(k := 4) -> void:
	for _i in k:
		await get_tree().process_frame

func _arg(n: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(n) + 1] if a.has(n) else d

func _ready() -> void:
	get_tree().create_timer(500.0).timeout.connect(func():
		print("SF FAIL watchdog")
		get_tree().quit(3))
	_out = _arg("--out")
	DirAccess.make_dir_recursive_absolute(_out)
	var s := _arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new()
	_vp.size = Vector2i(int(s[0]), int(s[1]))
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	app.open_project_dialog.hide()
	b = app.bridge
	ov = app.viewport.overlay
	for w in app._workspaces:
		if w.has_method("_tl_push_marks"):
			ws = w
	for l in _arg("--legs").split(","):
		print("=== ", l)
		await call(l)
	print("SF RESULT %s checks=%d fails=%d" % ["PASS" if _bad == 0 else "FAIL", _n, _bad])
	get_tree().quit(int(_bad > 0))

func _world(params := {}, sd := 1200, gw := 384, gh := 288) -> void:
	b.world_gen.reset_params()
	b.world_gen.set_params(params)
	b.generate({"seed": sd, "width_km": 800.0, "grid_w": gw, "grid_h": gh, "archetype": "", "villages": true, "sea_level": b.param_get("sea_level")}, true)
	while b.generating:
		await get_tree().create_timer(0.2).timeout
	await get_tree().create_timer(1.2).timeout
	app.new_world_dialog.adopt_opened_world(sd, b.grid_size(), b.last_width_km)
	app.select_domain("civilization")
	await _frames(6)

func _pick(p: Vector2, tol: float) -> Array:
	if b.has_method("way_pick_all"):
		return b.way_pick_all(p.x, p.y, tol)
	var one: Dictionary = b.way_pick(p.x, p.y, tol)
	return [] if one.is_empty() else [one]

# ------------------------------------------------------------------------------------------------ FX-16c

## The engine's nearest way at fixed points, as text: must be the same in both trees.
func dump() -> void:
	await _world()
	var f := FileAccess.open(_out.path_join("dump.txt"), FileAccess.WRITE)
	var r := RandomNumberGenerator.new()
	r.seed = 5
	var hit := 0
	for i in 400:
		var p := Vector2(r.randf_range(0, 384), r.randf_range(0, 288))
		if i % 2 == 0:
			var w: Dictionary = ov._roads[r.randi() % ov._roads.size()]
			p = w["points"][r.randi() % w["points"].size()] + Vector2(r.randf_range(-1, 1), r.randf_range(-1, 1))
		var q := _pick(p, 1.5)
		hit += int(not q.is_empty())
		f.store_line("%s %s" % [p, "-" if q.is_empty() else "%s %d %.6f %s" % [q[0]["store"], q[0]["index"], q[0]["dist"], q[0]["way_type"]]])
	f.close()
	_ok("control: some points have a way", hit > 150, hit)

func ways() -> void:
	await _world()
	# Hand-drawn ways of every type between two towns, beside the generated ones.
	var t: Array = b.settlements()
	for ty in ["highway", "road", "track", "trail", "path", "sea_lane", "sealane", "ancient", "regional", "local"]:
		if b.way_begin(ty):
			b.way_append_point(float(t[0]["x"]), float(t[0]["y"]))
			b.way_append_point(float(t[3]["x"]), float(t[3]["y"]))
			_note(["drawn by hand", ty, b.way_commit()])
	ws._refresh_civ_data()
	await _frames()
	# The rows of a pick against the rows the map draws from: the same way must get the same answer from `way_drawn`.
	var by := {}
	var manual := 0
	for w in ov._roads + ov._sea_routes:
		if w.has("tid"):
			by[int(w["tid"])] = w
		manual += int(bool(w.get("manual", false)))
	_note(["rows", ov._roads.size(), "lanes", ov._sea_routes.size(), "by hand", manual, "types", _types(ov._roads), _types(ov._sea_routes)])
	var apart := {}
	var seen := {}
	var order := 0
	for w in ov._roads + ov._sea_routes:
		var q := _pick(w["points"][w["points"].size() / 2], 3.0)
		for k in q.size():
			order += int(k > 0 and float(q[k]["dist"]) < float(q[k - 1]["dist"]))
			var row: Dictionary = by.get(int(q[k].get("tid", -1)), {})
			seen["%s/%s" % [q[k]["store"], q[k]["way_type"]]] = true
			if row.is_empty():
				continue
			if bool(row.get("village_addon", false)) != bool(q[k]["village_addon"]) or String(row.get("way_type", "sea_lane")) != String(q[k]["way_type"]):
				apart[int(q[k]["tid"])] = [row.get("way_type"), row.get("village_addon"), q[k]["way_type"], q[k]["village_addon"]]
	_ok("a pick's row says of the way what the map's own row says", apart.is_empty(), apart)
	_ok("nearest first", order == 0, order)
	_note(["stores and types picked", seen.keys()])
	# Judged by pixels: a way is drawn when hiding the whole layer changes the frame along it. For each switch, the ways offered.
	for c in [["all on", func(): return, func(): return], ["Way detail follows the zoom", func(): ov.set_way_lod(true), func(): ov.set_way_lod(false)],
			["sea lanes off", func(): app.viewport.set_layer_visible("sea_routes", false), func(): app.viewport.set_layer_visible("sea_routes", true)],
			["track and sea_lane types off", func(): app.viewport.set_way_type_visible("track", false); app.viewport.set_way_type_visible("sea_lane", false), func(): app.viewport.set_way_type_visible("track", true); app.viewport.set_way_type_visible("sea_lane", true)]]:
		c[1].call()
		await _pixels(c[0])
		c[2].call()
	# Close in, with town plans on the map: a path that ends in a plan.
	app.viewport.set_layer_visible("urban_layouts", true)
	app.viewport.zoom_step(40.0)
	app.viewport.move_view_to(float(t[0]["x"]) + 0.5, float(t[0]["y"]) + 0.5)
	await get_tree().create_timer(3.0).timeout
	await _pixels("close in, over town plans")

func _types(rows: Array) -> Dictionary:
	var d := {}
	for w in rows:
		var ty: String = w.get("way_type", "lane")
		d[ty] = int(d.get(ty, 0)) + 1
	return d

func _grab() -> Image:
	await _frames(3)
	await get_tree().create_timer(0.35).timeout
	await RenderingServer.frame_post_draw
	return _vp.get_texture().get_image()

## Every way the right click offers at the middle of a way must have ink: the frame without both way layers differs near that point.
func _pixels(what: String) -> void:
	var rows: Array = ov._roads + ov._sea_routes
	var with := await _grab()
	var roads_on: bool = ov._show_roads
	var sea_on: bool = ov._show_sea_routes
	app.viewport.set_layer_visible("roads", false)
	app.viewport.set_layer_visible("sea_routes", false)
	var without := await _grab()
	app.viewport.set_layer_visible("roads", roads_on)
	app.viewport.set_layer_visible("sea_routes", sea_on)
	await _frames(3)
	var x: Transform2D = ov.get_global_transform_with_canvas()
	var area := Rect2(app.viewport.get_global_rect()).grow(-6)
	var offered := 0
	var bare := []
	var covered := {}
	var asked := 0
	var spots := rows.map(func(w): return w["points"][w["points"].size() / 2])
	if what.begins_with("close in"):   ## no way's middle need be in view there: every spot of a grid over the screen
		spots = []
		var back := (x * Transform2D.IDENTITY).affine_inverse()
		var o: Vector2 = ov._point_to_screen(Vector2.ZERO, ov._displayed_rect())
		var e: Vector2 = ov._point_to_screen(Vector2.ONE, ov._displayed_rect()) - o
		for sx in range(int(area.position.x), int(area.end.x), 12):
			for sy in range(int(area.position.y), int(area.end.y), 12):
				spots.append((back * Vector2(sx, sy) - o) / e)
	for g: Vector2 in spots:
		var at: Vector2 = x * ov._point_to_screen(g, ov._displayed_rect())
		if not area.has_point(at):
			continue
		asked += 1
		for h in ov.request_at(ov._point_to_screen(g, ov._displayed_rect()), "mouse").get("hits", []):
			if String(h["kind"]) != "way":
				continue
			offered += 1
			var hit := Vector2(INF, INF)
			for w2 in _pick(g, 60.0 if not what.begins_with("close in") else 4.0):
				if w2["store"] == h["store"] and int(w2["index"]) == int(h["index"]):
					hit = Vector2(w2["x"], w2["y"])
			var q: Vector2 = x * ov._point_to_screen(hit, ov._displayed_rect())
			var ink := false
			for dy in range(-5, 6):
				for dx in range(-5, 6):
					var px := Vector2i(q) + Vector2i(dx, dy)
					if Rect2i(Vector2i.ZERO, with.get_size()).has_point(px) and with.get_pixelv(px) != without.get_pixelv(px):
						ink = true
			if not ink:
				var mv := InputEventMouseMotion.new()
				mv.position = q
				mv.global_position = q
				_vp.push_input(mv, true)
				await _frames(1)
				var over := _vp.gui_get_hovered_control()
				if over != ov:
					covered[str(over.get_class() if over != null else "nothing", " ", over.get_path().get_concatenated_names().right(60) if over != null else "")] = true
					continue
				bare.append([h["store"], h["index"], h.get("label"), b.way_get(h["store"], h["index"])["way_type"], Vector2i(q)])
	_note([what, "asked", asked, "offered", offered, "without ink", bare.size(), bare.slice(0, 4), "covered by", covered.keys()])
	_ok("%s: every way offered has ink on the map" % what, bare.is_empty(), bare.slice(0, 5))

# ------------------------------------------------------------------------------------------------ FX-16d

func _bytes(t: Texture2D) -> String:
	return "none" if t == null else t.get_image().get_data().hex_encode().md5_text()

func _lines() -> Dictionary:
	return {"province lines": str(ov._province_lines).md5_text(), "as lines": ov._provinces_as_lines, "province raster": _bytes(app.viewport.province_view.texture),
		"border lines": str(ov._border_lines).md5_text(), "wash": _bytes(app.viewport.territory_view.texture)}

## After `what`: the map's lines against those after a full refresh.
func _same(what: String) -> void:
	await _frames(4)
	var have := _lines()
	app.viewport.refresh()
	await _frames(4)
	var want := _lines()
	var off := have.keys().filter(func(k): return have[k] != want[k])
	_ok("%s: every line and wash is what a full refresh draws" % what, off.is_empty(), off)

func prov() -> void:
	for f in [0.6, 0.0]:
		var tag := "borders that follow the terrain" if f > 0.0 else "straight borders"
		await _world({})
		if f == 0.0:   ## a new world puts the rule back to today's default; the same world made again keeps it
			b.param_set("civ.border_friction", 0.0)
			b.generate(app.new_world_dialog.generate_request())
			await _idle()
			await _cards_away()
		var raster: bool = app.viewport.province_view.texture != null
		_note([tag, "lines", ov._province_lines.size(), "raster", raster])
		_ok("premise, %s: the province line is %s" % [tag, "a raster" if f == 0.0 else "polylines"], raster == (f == 0.0))
		var last := _lines()
		var moved := []
		var t: Array = b.settlements()
		var steps := {
			"a border stroke": func():
				b.civ_territory_paint_at(float(t[2]["x"]), float(t[2]["y"]), 1 if int(t[2]["faction"]) != 1 else 2, 14.0, false)
				ws._commit_territory(),
			"Recompute": func(): ws._recompute_civ(),
			"a place moves with its land": func():
				var i: int = b.settlements().find_custom(func(s): return bool(s["capital"]) == false and int(s["faction"]) == 2 and s["kind"] != "hamlet")
				_note(["polity", i, b.civ_polity_reassign(maxi(i, 0), 1) if b.has_method("civ_polity_reassign") else "no call"])
				app.place_editor_window.polity_moved.emit(),
			"a recorded year": func():
				b.civ_add_year(50)
				app.tl_set_year(50, true),
			"back to another year": func(): app.tl_set_year(200, true),
			"the last faction removed": func():
				b.civ_remove_faction()
				app.faction_roster_window.roster_changed.emit(),
			"Coastline off, then a stroke": func():
				app.viewport.set_layer_visible("coast", false)
				b.civ_territory_paint_at(float(t[5]["x"]), float(t[5]["y"]), 1, 9.0, false)
				ws._commit_territory(),
			"Coastline on again": func(): app.viewport.set_layer_visible("coast", true),
			"Clear territory": func(): ws._clear_territory_now(),
			"Recompute after it": func(): ws._recompute_civ(),
			"Auto-populate": func(): ws._after_civ_layer_replaced() if not b.civ_populate().is_empty() else null,
		}
		for s in steps:
			steps[s].call()
			await _frames(6)
			while b.generating:
				await _frames(2)
			var now := _lines()
			if now["province lines"] != last["province lines"] or now["province raster"] != last["province raster"]:
				moved.append(s)
			await _same("%s: %s" % [tag, s])
			last = _lines()
		_note([tag, "steps that moved the province line", moved])

# ------------------------------------------------------------------------------------------------ FX-16e

var _k := 0
func _colour(fid: int) -> void:
	_k += 1
	b.civ_set_faction_color(fid, Color8(40 + (_k * 37) % 200, 40 + (_k * 91) % 200, 40 + (_k * 53) % 200))

func _data() -> PackedByteArray:
	return (await _grab()).get_data()

## The frame after `act`, against the frame after the whole map is drawn again on top of it.
func _whole(what: String, act: Callable, must_change := true) -> void:
	var was := await _data()
	act.call()
	var after := await _data()
	ov.queue_redraw()
	app.viewport.territory_view.texture = b.territory_texture()
	var full := await _data()
	var d := 0
	if after != full:
		for i in range(0, after.size(), 4):
			d += int(after[i] != full[i] or after[i + 1] != full[i + 1] or after[i + 2] != full[i + 2])
	_ok("%s: the frame is the fully redrawn one" % what, after == full, "%d pixels" % d)
	if must_change:
		_ok("%s: control, the colour is on the map" % what, after != was)

func drag() -> void:
	await _world({"civ.city_states": true})
	var hub = app.faction_roster_window
	var tick := func():
		for f in [1, 2, 3]:
			_colour(f)
		hub.faction_colour_dragged.emit()
	b.world_gen.conflict_add({"name": "War", "kind": "front", "start_year": 0, "sides": [1, 2], "points": PackedVector2Array([Vector2(100, 100), Vector2(160, 120)])})
	b.label_create(120.0, 90.0, "A label")
	ws._refresh_civ_data()
	await _whole("fit view", tick)
	for l in ["urban_layouts", "provinces", "spheres", "religion", "journeys", "borders", "coast"]:
		if app.viewport.has_method("set_layer_visible"):
			app.viewport.set_layer_visible(l, true)
	await _whole("with every civil layer on", tick)
	app.viewport.set_debug_layer("control")
	await _whole("Political control shown", tick)
	app.viewport.set_debug_layer("")
	# Release, Cancel, Reset, through the hub's own calls.
	await _whole("release", func(): hub.roster_changed.emit(), false)
	await _whole("Cancel", func(): hub._revert_faction_colour(1, Color8(200, 40, 40), false))
	b.civ_clear_faction_color(2)
	await _whole("Reset", func(): hub.roster_changed.emit())
	# Exist only, ghosts, marks.
	b.civ_add_year(0)
	b.civ_goto_year(50)
	for i in 6:
		b.civ_delete_settlement(b.settlements().size() - 1)
	b.civ_add_year(100)
	ws._refresh_civ_data()
	for f in ["ghost", "highlight"]:
		ws.tl_set_filter(f, true)
	app.tl_set_year(100, true)
	await _whole("ghosts and new places marked", tick)
	ws.tl_set_filter("ghost", false)
	ws.tl_set_filter("highlight", false)
	# Close in over a town, then a tick in the very frame of a zoom step.
	var t: Dictionary = b.settlements()[0]
	for z in [6.0, 4.0]:
		app.viewport.zoom_step(z)
		app.viewport.move_view_to(float(t["x"]) + 0.5, float(t["y"]) + 0.5)
		await get_tree().create_timer(3.0).timeout
		await _whole("closer in, x%s" % z, tick)
	await _whole("in the frame of a zoom step", func(): app.viewport.zoom_step(0.5); tick.call())
	await _whole("in the frame of a pan", func(): app.viewport.move_view_to(float(t["x"]) + 9.0, float(t["y"]) + 4.0); tick.call())
	app.viewport.reset_view()
	await get_tree().create_timer(1.0).timeout
	# The settlements layer off during the drag, on after it.
	app.viewport.set_layer_visible("settlements", false)
	tick.call()
	await _frames(4)
	await _whole("settlements off during the drag, then on", func(): app.viewport.set_layer_visible("settlements", true))
	# Another look, which restyles the pins; then the adjustments over the overlay.
	var looks: Array = b.world_gen.style_presets() if b.world_gen.has_method("style_presets") else []
	_note(["looks", looks.size()])
	for name in ["parchment", "ink"]:
		ov.set_style_treatment({"pin_mode": "lightness", "ground": "#e8d8b0"})
	await _whole("a pin treatment set", tick, false)
	ov.set_style_treatment({})
	# The 3D view: what does it show of a faction's colour?
	if app.viewport.has_method("set_3d"):
		app.viewport.set_3d(true)
		await get_tree().create_timer(4.0).timeout
		var a := await _data()
		tick.call()
		var c := await _data()
		app.viewport.set_3d(false)
		await _frames(6)
		app.viewport.set_3d(true)
		await get_tree().create_timer(4.0).timeout
		var d := await _data()
		_note(["3D view", app.viewport.is_3d(), "a tick changes it", a != c, "opened again it is the same", c == d])
		app.viewport.set_3d(false)
	await _whole("back from 3D", tick)

# ------------------------------------------------------------------------------------------------ G1

func _picks() -> Array:
	return app.journey_planner_view._stops_draft.map(func(d): return [d["name"], int(d["x"]), int(d["y"]), d["index"]])

func _cards_away() -> void:
	for d in _vp.find_children("*", "AcceptDialog", true, false):
		d.hide()
	await _frames(3)

func _idle() -> void:
	await _frames(6)
	while b.generating:
		await _frames(2)
	await _frames(20)

func stops() -> void:
	await _world({"world": true}, 24601, 256, 128)
	var jp = app.journey_planner_view
	var t: Array = b.settlements()
	var west := 0
	var east := 0
	for i in t.size():
		if int(t[i]["x"]) < int(t[west]["x"]):
			west = i
		if int(t[i]["x"]) > int(t[east]["x"]):
			east = i
	for i in [west, east]:
		app.select("settlement", i)
		await _frames(3)
		if i == west:
			jp._stop_start()
		else:
			jp._stop_add()
	# And one in the last column and one in the first, as a press on open country would put them.
	for x in [255, 0]:
		var d: Dictionary = jp._stops_draft[0].duplicate()
		d.merge({"x": x, "y": 40, "name": "edge %d" % x, "index": -1}, true)
		jp._stops_draft.append(d)
	var was := _picks()
	_note(["picked", was])
	OS.set_environment("CARTALITH_FAIL_AT", "replay")
	b.generate(app.new_world_dialog.generate_request())
	await _idle()
	await _cards_away()
	_ok("a failed run keeps the stops", _picks().map(func(q): return q.slice(0, 3)) == was.map(func(q): return q.slice(0, 3)), _picks())
	b.regenerate_again()
	await _idle()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	await _cards_away()
	b.regenerate_again()
	await _idle()
	await _cards_away()
	_ok("two failures and a good run: each names its town again", _picks() == was, [was, _picks()])
	var off := [0]
	b.world_turned.connect(func(o): off[0] = o, CONNECT_ONE_SHOT)
	app._do_center_landmasses()
	await _idle()
	await _cards_away()
	var want := was.map(func(q): return [q[0], posmod(int(q[1]) - off[0], 256), q[2]])
	_ok("a turn moves every stop with the map, the ones at the edge too", off[0] != 0 and _picks().map(func(q): return q.slice(0, 3)) == want, [off, want, _picks()])
	_ok("and each is on the map", _picks().all(func(q): return q[1] >= 0 and q[1] < 256))
	_ok("nothing to undo of the picks after it", not jp.stops_can_undo())
	app.undo_last()
	await _frames(6)
	_ok("Undo after the turn leaves the stops", _picks().size() == was.size(), _picks())
	var p := _out.path_join("stops.ctl")
	_ok("saved while the settlements are held", b.save_project(p, app._project_documents()))
	b.generate(app.new_world_dialog.generate_request())
	await _idle()
	await _cards_away()
	_ok("after Generate the stops name their towns", _picks().slice(0, 2).all(func(q): return q[3] >= 0 and b.settlements()[q[3]]["name"] == q[0]), _picks())
	jp._stop_end() if jp.has_method("_stop_end") else null
	await _frames(6)
	_note(["End here with four stops", b.route_count(), app._status_labels["hint"].text])
	app.select("settlement", 1)
	await _frames(3)
	jp._stop_start()
	_ok("opening the project clears the stops of the other session", await app.open_project_busy(p) and _picks().is_empty(), _picks())
	await _idle()
	app._do_center_landmasses()
	await _idle()
	await _cards_away()
	_note(["pressed on a centred map", _picks()])
	# A turn's mark must not outlive it: another world clears the picks made after a turn.
	await _world({"world": true}, 24601, 256, 128)
	app.select("settlement", 1)
	await _frames(3)
	jp._stop_start()
	app._do_center_landmasses()
	await _idle()
	await _cards_away()
	_ok("premise: one stop kept over the turn", _picks().size() == 1, _picks())
	_ok("then another project clears it", await app.open_project_busy(p) and _picks().is_empty(), _picks())

## A colour tick in the very frame of a zoom or a pan, against the same move without one. After it has settled every layer must
## stand built for this view, and the frame must be the fully redrawn one.
func movetick() -> void:
	await _world({})
	var hub = app.faction_roster_window
	var t: Dictionary = b.settlements()[0]
	var c := Vector2(float(t["x"]) + 0.5, float(t["y"]) + 0.5)
	app.viewport.zoom_step(8.0)
	app.viewport.move_view_to(c.x, c.y)
	await get_tree().create_timer(4.0).timeout
	var moves := {"zoom in": func(): app.viewport.zoom_step(1.6), "zoom out": func(): app.viewport.zoom_step(0.6), "pan": func(): app.viewport.move_view_to(c.x + 14.0, c.y + 6.0), "pan back": func(): app.viewport.move_view_to(c.x, c.y)}
	for with_tick in [false, true]:
		for round_ in 2:
			for m in moves:
				moves[m].call()
				if with_tick:
					_colour(1)
					hub.faction_colour_dragged.emit()
				var late := {}
				for wait in [0.4, 3.0]:
					await get_tree().create_timer(wait).timeout
					var a := await _data()
					var stale := []
					for l in ov.CACHED_LAYERS:
						var front: Dictionary = ov._layers[l]["keys"][ov._layers[l]["front"]]
						if not ov._layer_trivial(l) and not ov._same_build(front, ov._desired_key(l)):
							stale.append(l)
					if wait < 1.0:
						late["early"] = stale
						continue
					ov.queue_redraw()
					await get_tree().create_timer(0.5).timeout
					var f := await _data()
					var d := 0
					for i in range(0, a.size(), 4):
						d += int(a[i] != f[i] or a[i + 1] != f[i + 1] or a[i + 2] != f[i + 2])
					_note([m, "tick" if with_tick else "no tick", "layers not yet built soon after", late["early"], "after 3 s", stale, "pixels off a full redraw", d])
					_ok("%s, %s: settled, every layer stands for this view" % [m, "with a tick" if with_tick else "without"], stale.is_empty(), stale)
					_ok("%s, %s: settled, the frame is the fully redrawn one" % [m, "with a tick" if with_tick else "without"], d == 0, d)

## The spots of `ways` that showed no ink, again with the pins, names and town plans hidden: what lay over the road is gone then.
func inkbare() -> void:
	await _world()
	var t: Array = b.settlements()
	for l in ["settlements", "labels", "landmarks", "icons", "pois"]:
		app.viewport.set_layer_visible(l, false)
	await _frames(4)
	await _pixels("all on, pins and names hidden")
	app.viewport.zoom_step(40.0)
	app.viewport.move_view_to(float(t[0]["x"]) + 0.5, float(t[0]["y"]) + 0.5)
	app.viewport.set_layer_visible("urban_layouts", false)
	await get_tree().create_timer(3.0).timeout
	await _pixels("close in, town plans hidden")
