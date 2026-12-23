extends "res://_regenflow_probe.gd"

## Independent check of R1.5 FX-08c (the waiting list beside the map): what its own probe does not walk. Copy it beside `_regenflow_probe.gd` in the
## project copy; run `_waitverify_probe.tscn ... --legs <legs>`. A FAIL here is a fault of the shell or a wrong premise; the README says which.
##
##   swap     the class of the shell changes (tablet to phone and back) with the list open and a place ringed
##   turn     the phone turned with the list scrolled and a place ringed: what is kept
##   three    the list in the 3D view, and back in 2D
##   edge     places in the map's corners and at its edge, at far and near zoom; a whole world turned over the date line
##   again    a second run, a save and an open: does each row point where its settlement stood
##   icons    rows of icons and points of interest after one of them was deleted or moved
##   putback  "Put it on the map" while the list is open: rows, counts, undo, until it is empty
##   users    selection, measure, EVENTS tab, planner, menu and Back with the list open
##   narrow   very small and very narrow windows
##   popout   a module window beside the open list
##   pinned   a narrow tablet, both docks over the map, the left one pinned
##   small    the list opened fresh on small phones
##   rest     the pin let go, old refusals forgotten, a failed run
##   dump     the saved project member by member, for a comparison of two engines
##   head     the phone's sheet header, with and without the list

var rd:
	get: return app.right_dock_ctrl

func _note(s: Variant) -> void:
	print("FLOW note ", s)

func _ring() -> Vector2:
	return app.viewport.tool_overlay.place_ring

func _rows(kind := "place") -> Array:
	return Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return kind == "" or r["kind"] == kind)

func _hits() -> Array:
	return rd._waiting_col.find_children("ShowPlace*", "", true, false)

func _run() -> void:
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()

## A world whose edited settlements lose their place under a colder north; the list opens by itself. `extra` runs before that.
func _made(params := {}, gh := 164, extra := Callable()) -> void:
	app.arm_tool("inspect")
	rd.close_waiting_list()
	await _new_world(params, gh)
	var g = bridge.world_gen
	if extra.is_valid():
		extra.call()
	for i in g.get_settlements().size():
		g.civ_edit_settlement(i, {"name": "Town %d" % i})
	if params.is_empty():
		bridge.param_set("climate.lat_n", 67.0)
	else:   # a whole world has its own latitudes
		bridge.param_set("sea_level", 0.6)
	await _run()
	_check("premise: the list is open with rows", rd.waiting_list_open() and _rows().size() > 2, _rows().size())
	if DccTheme.is_phone():
		await get_tree().create_timer(0.6).timeout

## Presses row `i` and says whether its own cell is ringed and on the free map.
func _row_ok(i: int, what: String) -> void:
	var r: Dictionary = _rows()[i]
	await _press(_hits()[i], what)
	await _frames(10)
	var at := _at(r["x"], r["y"])
	_check("%s: ringed, and on the free map" % what, _ring() == Vector2(r["x"] + 0.5, r["y"] + 0.5) and _free_map().has_point(at), [r, _ring(), at, _free_map(), app.viewport.zoom()])

## The tab button `n` of the strip that shows (the hidden frames keep copies of theirs).
func _tab_button(n: String) -> Button:
	for b in app.right_dock.find_children(n, "Button", true, false):
		if b.is_visible_in_tree():
			return b
	return null

func _resize(to: Vector2i) -> void:
	_vp.size = to
	get_tree().root.size_changed.emit()
	await get_tree().create_timer(2.5).timeout
	await _frames(20)

func swap() -> void:
	await _made()
	var home := _vp.size
	var was := DccTheme.is_phone()
	await _row_ok(0, "before the change of form")
	_note("form phone=%s tab=%s ring=%s" % [was, rd._tab, _ring()])
	if not _touch:
		await app._remount_composition()   # a desktop never changes its form; the same class, mounted again
	else:
		await _resize(Vector2i(1280, 800) if was else Vector2i(393, 852))
		_check("premise: the form changed", DccTheme.is_phone() != was, _vp.size)
	await _frames(30)
	_check("changed: the list is still open", rd.waiting_list_open() and _list() != null, [rd.waiting_list_open(), rd._tab])
	if _ring() != Vector2.INF and not rd.waiting_list_open() and DisplayServer.get_name() != "headless":
		for i in 6:
			app.viewport.zoom_step(1.5)
		app.viewport.move_view_to(_ring().x, _ring().y, _free_map().get_center() - _rect(app.viewport).position)
		await _frames(5)
		await RenderingServer.frame_post_draw
		var p: Vector2 = _rect(app.viewport).position + app.viewport.grid_to_view(_ring().x, _ring().y)
		var c := _vp.get_texture().get_image().get_pixelv(Vector2i(p + Vector2(14.0 * (app.phone_scale() if DccTheme.is_phone() else 1.0), 0.0)))
		_note("changed: the pixel on the left-over ring at %s is %s (the ring's colour is 0.878, 0.639, 0.290)" % [p, c])
	_check("changed: a ring on the map has its row", _ring() == Vector2.INF or rd._waiting_chosen != "", [_ring(), rd._waiting_chosen, rd.waiting_list_open()])
	if rd.waiting_list_open():
		await _row_ok(0, "after the change of form")
		await _close_list()
		_check("closed: no ring", _ring() == Vector2.INF, _ring())
	else:
		app.open_waiting_list()
		await _frames(20)
		_check("the list opens in the new form", _list() != null)
		_check("and the old ring is gone", _ring() == Vector2.INF, _ring())
		await _row_ok(0, "after the change of form")
	if _touch:
		if not rd.waiting_list_open():
			app.open_waiting_list()
			await _frames(20)
		await _row_ok(1, "before the way back")
		await _resize(home)
		_check("premise: the form is as at first", DccTheme.is_phone() == was)
		_check("back: the list is still open", _list() != null, [rd.waiting_list_open(), rd._tab])
		_check("back: a ring on the map has its row", _ring() == Vector2.INF or rd._waiting_chosen != "", [_ring(), rd._waiting_chosen])
	# Open behind another tab, then the form is mounted again.
	if not DccTheme.is_phone():
		app.open_waiting_list()
		await _frames(10)
		rd.show_tab("inspect")
		await _frames(10)
		_check("premise: open behind", rd.waiting_list_open() and _list() == null)
		await app._remount_composition()
		await _frames(20)
		_check("a list open behind another tab is there after a remount", rd.waiting_list_open())
	rd.close_waiting_list()

## The phone turned with the list scrolled and a place ringed: what is kept.
func turn() -> void:
	await _made()
	await _row_ok(20, "a row far down")
	var scrolled: int = rd._waiting_scroll.scroll_vertical
	var key: String = rd._waiting_chosen
	for i in 2:
		await _resize(Vector2i(_vp.size.y, _vp.size.x))
		_check("turn %d: the list is open" % i, _list() != null)
		_note("turn %d: scroll %d -> %d, chosen '%s' -> '%s', ring %s, sheet %s" % [i, scrolled, rd._waiting_scroll.scroll_vertical, key, rd._waiting_chosen, _ring(), _rect(app.right_dock)])
		if i == 0:
			_check("turned: the scroll is kept", rd._waiting_scroll.scroll_vertical > 0 and scrolled > 0, rd._waiting_scroll.scroll_vertical)
			_check("turned: the chosen row and its ring are kept", rd._waiting_chosen == key and _ring() != Vector2.INF, rd._waiting_chosen)
			await _row_ok(3, "on its side")
	rd.close_waiting_list()

## The 3D view under a gate that lets it through, whatever this machine measures. Only the view's own card is passed by.
func three() -> void:
	await _made()
	app.viewport.set_3d(true)
	await get_tree().create_timer(3.0).timeout
	_check("premise: 3D shows", app.viewport.is_3d())
	_check("the list stays in 3D", _list() != null)
	var v3 = app.viewport.view3d()
	_note("3D tier/card: %s" % [v3.get("_state") if "_state" in v3 else ""])
	var before := _vp.get_texture().get_image() if DisplayServer.get_name() != "headless" else null
	await _press(_hits()[0], "a row in 3D")
	await get_tree().create_timer(1.0).timeout
	_check("the row is marked in 3D", rd._waiting_chosen != "" and _list() != null)
	if before != null:
		await RenderingServer.frame_post_draw
		var after := _vp.get_texture().get_image()
		var free := _free_map()
		var n := 0
		for y in range(int(free.position.y), int(free.end.y), 2):
			for x in range(int(free.position.x), int(free.end.x), 2):
				var a := before.get_pixel(x, y)
				var b := after.get_pixel(x, y)
				n += int(absf(a.r - b.r) + absf(a.g - b.g) + absf(a.b - b.b) > 0.12)
		_note("3D: %d of the free map's sampled pixels changed at the press" % n)
		_check("pressing a row in 3D shows something on the map", n > 20, n)
	await _shot("v_3d")
	app.viewport.set_3d(false)
	await get_tree().create_timer(1.0).timeout
	var r: Dictionary = _rows()[0]
	_check("back in 2D the ring is at its place", _ring() == Vector2(r["x"] + 0.5, r["y"] + 0.5), _ring())
	_note("back in 2D: the place is at %s, free map %s" % [_at(r["x"], r["y"]), _free_map()])
	await _row_ok(1, "2D again")
	rd.close_waiting_list()

func edge() -> void:
	for world in [false, true]:
		var gh := 128 if world else 164
		await _made({"world": true} if world else {}, gh)
		var all := _rows()
		var pick := {}
		for i in all.size():
			for k in {"left": all[i]["x"], "right": -all[i]["x"], "top": all[i]["y"], "bottom": -all[i]["y"]}.keys():
				var v: float = {"left": all[i]["x"], "right": -all[i]["x"], "top": all[i]["y"], "bottom": -all[i]["y"]}[k]
				if not pick.has(k) or v < pick[k][0]:
					pick[k] = [v, i]
		for k in pick:
			var i: int = pick[k][1]
			for z in ["far", "near"]:
				app.viewport.reset_view()
				await _frames(4)
				if z == "near":
					for j in 14:
						app.viewport.zoom_step(1.5)
					await _frames(4)
				var z0: float = app.viewport.zoom()
				await _row_ok(i, "%s, the %smost row, %s (x%.1f)" % ["world" if world else "region", k, z, z0])
				_note("cell %s zoom %.2f -> %.2f" % [[all[i]["x"], all[i]["y"]], z0, app.viewport.zoom()])
				_check("the zoom is kept unless it must be nearer", app.viewport.zoom() >= z0 - 0.001 and (z == "far" or is_equal_approx(app.viewport.zoom(), z0)), [z0, app.viewport.zoom()])
		# The four corners themselves, through the row's own path.
		for c in [Vector2i(0, 0), Vector2i(255, 0), Vector2i(0, gh - 1), Vector2i(255, gh - 1)]:
			app.viewport.reset_view()
			await _frames(4)
			rd._show_waiting_place({"kind": "place", "id": "x", "x": c.x, "y": c.y})
			var p := _at(c.x, c.y)
			_check("corner %s comes free" % c, _free_map().has_point(p), [p, _free_map(), app.viewport.zoom()])
		await _frames(4)
		if world:
			await _turned()
		rd.close_waiting_list()

## Center landmasses with places waiting, then the regenerate: each row's cell moved with the land, and nothing is new.
func _turned() -> void:
	var was := {}
	for r in _rows():
		was[r["id"]] = r
	await _close_list()
	var seen := [0]
	bridge.world_turned.connect(func(o): seen[0] = o, CONNECT_ONE_SHOT)
	app._do_center_landmasses()
	await _idle()
	_check("premise: the map turned", seen[0] != 0, seen)
	_note("turned, before the run: %d rows" % Cards.shown_rows(bridge.regenerate_unfitted()).size())
	for d in _vp.find_children("*", "AcceptDialog", true, false):
		d.hide()
	app.open_waiting_list()
	await _frames(10)
	_note("list over a turned map: %d pressable, text: %s" % [_hits().size(), _list_texts().left(200)])
	rd.close_waiting_list()
	await _run()
	var now := _rows()
	var wrong := now.filter(func(r): return was.has(r["id"]) and int(r["x"]) != posmod(int(was[r["id"]]["x"]) - seen[0], 256))
	_check("each row's cell moved with the land", wrong.is_empty() and now.size() > 0, wrong)
	var fresh := now.filter(func(r): return not was.has(r["id"]) or was[r["id"]]["reason"] != r["reason"])
	_note("rows %d before, %d after, really new %d" % [was.size(), now.size(), fresh.size()])
	_check("nothing new waits, so the list does not open by itself", not fresh.is_empty() or not rd.waiting_list_open(), [fresh.size(), rd.waiting_list_open()])
	if not rd.waiting_list_open():
		app.open_waiting_list()
		await _frames(10)
	await _row_ok(0, "after the turn, the first row")
	await _row_ok(now.size() - 1, "after the turn, the last row")

func again() -> void:
	await _made()
	# What the engine says against where the towns stood in the world before.
	var said := {}
	for r in _rows():
		said[int(r["id"])] = Vector2i(r["x"], r["y"])
	var out := _save("again")
	var doc: Dictionary = JSON.parse_string(out["entities/settlements.json"].get_string_from_utf8())
	_note("saved parked rows %d, first %s" % [doc.get("parked", []).size(), str(doc.get("parked", [{}])[0]).left(300)])
	await _new_world({"world": true}, 128)
	_check("another world closes the list", not rd.waiting_list_open())
	_check("and takes the ring", _ring() == Vector2.INF)
	_check("open it again", await app.open_project_busy(_out.path_join("again.ctl")))
	await _idle()
	var back := {}
	for r in _rows():
		back[int(r["id"])] = Vector2i(r["x"], r["y"])
	_check("after an open each row has the same cell", back == said and back.size() > 0, [back.size(), said.size()])
	app.open_waiting_list()
	await _frames(10)
	await _row_ok(0, "after an open")
	# The project opened over itself while its list is open.
	_check("open it over itself", await app.open_project_busy(_out.path_join("again.ctl")))
	await _idle()
	_note("the same project opened with its list open: list open %s, ring %s, chosen '%s', drawn %d of %d" % [rd.waiting_list_open(), _ring(), rd._waiting_chosen, rd._waiting_col.find_children("WaitingPlace*", "", true, false).size(), _rows().size()])
	_check("no ring without its row", _ring() == Vector2.INF or rd._waiting_chosen != "")
	# A second run at another resolution or width is another world.
	for q in [{"grid_w": 512, "grid_h": 328}, {"width_km": KM * 2}]:
		_check("open it", await app.open_project_busy(_out.path_join("again.ctl")))
		await _idle()
		app.open_waiting_list()
		await _frames(10)
		var i := 0
		await _row_ok(i, "before another size")
		var req: Dictionary = app.new_world_dialog.generate_request()
		req.merge(q, true)
		bridge.generate(req, true)
		await _idle()
		_note("%s: kept %s, rows %d, list open %s, ring %s" % [q, bridge.last_run_kept, _rows().size(), rd.waiting_list_open(), _ring()])
		_check("another size: no list, no ring, no row of the old world", not rd.waiting_list_open() and _ring() == Vector2.INF)

func icons() -> void:
	var put := func():
		var g = bridge.world_gen
		g.load_asset_pack(_arg("--fixtures").path_join("cartalith-assets/tests/fixtures/reference_pack.zip"))
		var f: Array = []
		var towns: Array = g.get_settlements()
		for i in 4:   # on towns: dry now
			g.icon_arm("feature", 0, 1.0, 0.0, 0.0)
			g.icon_place(towns[i * 3 + 1]["x"], towns[i * 3 + 1]["y"])
			g.poi_add(float(towns[i * 3 + 1]["x"]), float(towns[i * 3 + 1]["y"]), "ruin", "Ruin %d" % i)
	await _made({}, 164, put)
	bridge.param_set("sea_level", 0.62)
	await _run()
	var ic := _rows("icon")
	var po := _rows("poi")
	_note("icons under water %s, points %s of %d and %d" % [ic.map(func(r): return r["id"]), po.map(func(r): return r["id"]), bridge.world_gen.icon_count() if bridge.world_gen.has_method("icon_count") else -1, bridge.poi_list().size()])
	if not _check("premise: two icons or more under water", ic.size() >= 2 and int(ic[0]["id"]) == 0, ic):
		return
	if not rd.waiting_list_open():
		app.open_waiting_list()
	await _frames(10)
	var second: Dictionary = bridge.icon_get(int(ic[1]["id"]))
	var key := Cards.key(ic[1])
	var btn := func(name_part: String, idx: int) -> Button:
		var out := []
		for b in _hits():
			if String(b.accessibility_name).contains(name_part):
				out.append(b)
		return out[idx] if idx < out.size() else null
	_note("names: %s" % [_hits().map(func(b): return b.accessibility_name).slice(-10)])
	var at := Cards.place_of(bridge, ic[1])
	_check("an icon's row knows its icon", at == Vector2(second["x"], second["y"]), [at, second])
	var n_before := _rows("icon").size()
	bridge.icon_delete(0)
	await _frames(20)
	_note("after deleting icon 0: %d icon rows before, %d now, drawn %d" % [n_before, _rows("icon").size(), rd._waiting_col.find_children("WaitingOther*", "", true, false).size()])
	at = Cards.place_of(bridge, ic[1])
	_check("after icon 0 is deleted the row still points at its icon or at nothing", at == Vector2.INF or at == Vector2(second["x"], second["y"]), [at, Vector2(second["x"], second["y"])])
	at = Cards.place_of(bridge, ic[0])
	_check("the deleted icon's own row points at nothing", at == Vector2.INF, at)
	# The point of interest: by its own id.
	if not po.is_empty():
		var q := Cards.place_of(bridge, po[0])
		_check("a point's row knows its point", q != Vector2.INF, q)
		var idx := -1
		for i in bridge.poi_list().size():
			if str(bridge.poi_list()[i]["id"]) == po[0]["id"]:
				idx = i
		bridge.poi_delete(idx)
		await _frames(20)
		_check("a deleted point's row points at nothing", Cards.place_of(bridge, po[0]) == Vector2.INF)
		var still := _hits().filter(func(b): return String(b.accessibility_name).contains(String(po[0]["name"])))
		_check("and is not pressable", still.is_empty(), still.size())
	rd.close_waiting_list()

func putback() -> void:
	await _made()
	var n := _rows().size()
	var towns := bridge.settlements().size()
	# Leave few: put them back one after another through the button.
	var guard := 0
	var stuck := 0
	while _rows().size() > 0 and guard < 200 and stuck < 3:
		guard += 1
		var had := _rows().size()
		var drawn: Array = rd._waiting_col.find_children("WaitingPlace*", "", true, false)
		if drawn.size() != had:
			_check("as many rows drawn as wait", false, [drawn.size(), had])
			break
		var b := _button(drawn[0], "Put it on the map")
		if guard <= 3:
			await _press(_hits()[0], "the row first, ring on")
			drawn = rd._waiting_col.find_children("WaitingPlace*", "", true, false)
			b = _button(drawn[0], "Put it on the map")
			await _press(b, "Put it on the map")
		else:
			b.pressed.emit()
		await _frames(6)
		if guard <= 3:
			_check("one row fewer, one town more, and no ring for a row that is gone", _rows().size() == had - 1 and bridge.settlements().size() == towns + guard and _ring() == Vector2.INF, [had, _rows().size(), bridge.settlements().size(), _ring()])
		if guard == 1:
			_note("undo offers: any %s, label '%s'" % [app.can_undo_any(), app.undo_target_label()])
			var s0 := bridge.settlements().size()
			app.undo_last()
			await _frames(10)
			_note("after Undo: towns %d -> %d, rows %d, drawn %d, hint: %s" % [s0, bridge.settlements().size(), _rows().size(), rd._waiting_col.find_children("WaitingPlace*", "", true, false).size(), _hint()])
			_check("Undo leaves list and map in step", rd._waiting_col.find_children("WaitingPlace*", "", true, false).size() == _rows().size())
		stuck = stuck + 1 if _rows().size() == had else 0
	_note("%d waited, %d presses, %d left" % [n, guard, _rows().size()])
	_check("all are back", _rows().is_empty() and bridge.settlements().size() == towns + n, [bridge.settlements().size(), towns, n])
	_note("empty list: open %s, text '%s', any row '%s'" % [rd.waiting_list_open(), _list_texts(), Cards.shown_rows(bridge.regenerate_unfitted())])
	_check("the empty list says so and is still closable", rd.waiting_list_open() and (_list_texts().contains("Nothing is waiting") or not Cards.shown_rows(bridge.regenerate_unfitted()).is_empty()))
	await _close_list()
	var b2 := await _dock_button("WaitingListButton")
	_note("button after all are back: %s" % [b2.text if b2 != null else "none"])

func users() -> void:
	await _made()
	var phone := DccTheme.is_phone()
	# A row chosen, then a town picked, then the next row: the selection is not lost, the scroll kept.
	await _row_ok(0, "first")
	if not phone:
		rd._waiting_scroll.scroll_vertical = 700
		await _frames(5)
		app.select("settlement", 1)
		await _frames(20)
		_check("a selection keeps list and scroll", _list() != null and rd._waiting_scroll.scroll_vertical == 700, rd._waiting_scroll.scroll_vertical)
		var btn: Button = _hits()[12]
		btn.focus_mode = btn.focus_mode
		_note("focus mode of a row %d, of its button %d" % [btn.focus_mode, _button(btn.get_parent(), "Put it on the map").focus_mode])
		await _press(btn, "a row in the middle")
		await _frames(10)
		var now: Array = _hits()
		_note("focus after a press: %s" % [_vp.gui_get_focus_owner()])
		# The EVENTS tab, held by an owner as the timeline does.
		var owner := Node.new()
		add_child(owner)
		var body = rd.host_events(owner)
		_check("premise: the EVENTS tab is up", body != null and rd.current_tab() == "events", rd.current_tab())
		_check("the list is behind it, alone in the dock", _list() == null and rd.waiting_list_open() and not app._right_dock_scroll.is_visible_in_tree())
		await _press(_tab_button("CtxTabWaiting"), "WAITING beside EVENTS")
		_check("both tabs live", _list() != null)
		await _press(_tab_button("CtxTabEvents"), "EVENTS again")
		await _press(_tab_button("CtxTabWaitingClose"), "the ✕ from behind EVENTS")
		await _frames(10)
		_check("closed from behind: EVENTS stays, no WAITING tab, no ring", rd.current_tab() == "events" and _tab_button("CtxTabWaiting") == null and _ring() == Vector2.INF, [rd.current_tab(), _ring()])
		rd.release_events(owner)
		await _frames(10)
		_note("after both are let go: _tab %s, current %s, scroll visible %s, title '%s'" % [rd._tab, rd.current_tab(), app._right_dock_scroll.is_visible_in_tree(), app.right_dock_title.text])
		_check("the panel shows its body again", app._right_dock_scroll.is_visible_in_tree() and app.right_dock_title.text != "Waiting list")
		_check("the panel's kept state does not name a closed list", rd.export_state()["tab"] != "waiting", rd.export_state())
		await app._remount_composition()
		await _frames(20)
		_check("a remount does not open a closed list", not rd.waiting_list_open())
		owner.queue_free()
		# A module tab, Ask, Note behind and before the list.
		for t in ["ask", "inspect"]:
			rd.show_tab(t)
			await _frames(5)
			app.open_waiting_list()
			await _frames(10)
			_check("from %s: the list alone" % t, _list() != null and not app._right_dock_scroll.is_visible_in_tree())
			await _close_list()
			_check("and %s is back" % t, rd.current_tab() == t, rd.current_tab())
	app.open_waiting_list()
	await _frames(20)
	# The planner.
	app.open_journey_planner()
	await _frames(40)
	_note("planner open: list open %s shown %s, map visible %s, dock %s" % [rd.waiting_list_open(), _list() != null, app.viewport.is_visible_in_tree(), _rect(app.right_dock)])
	if _list() != null:
		var h: Button = _hits()[0]
		if h.is_visible_in_tree():
			h.pressed.emit()
			await _frames(10)
			_note("a row pressed with the planner open: ring %s, map visible %s" % [_ring(), app.viewport.is_visible_in_tree()])
	if app.journey_planner_view.has_method("close"):
		app.journey_planner_view.close()
	app.select_domain_mode("world", "a")
	await _frames(20)
	_check("after the planner no ring without a list", rd.waiting_list_open() or _ring() == Vector2.INF, [rd.waiting_list_open(), _ring()])
	if phone:
		if not rd.waiting_list_open():
			app.open_waiting_list()
			await _frames(20)
		await _row_ok(0, "before Back")
		_put_card_away()
		app.notification(NOTIFICATION_WM_GO_BACK_REQUEST)
		await _frames(30)
		_check("Back closes the list, its ring too", not rd.waiting_list_open() and _ring() == Vector2.INF and _list() == null and not app.right_dock.visible, [rd.waiting_list_open(), _ring()])
		var tall: float = app.right_dock_title.get_parent().custom_minimum_size.y / app.phone_scale()
		_note("header after Back %.1f dp" % tall)
		app.select("settlement", 1)
		await _frames(30)
		_note("a selection after it: sheet visible %s, rect %s, title '%s', list frame visible %s" % [app.right_dock.visible, _rect(app.right_dock), app.right_dock_title.text, rd._waiting_frame.visible])
		_check("the sheet is a selection's again", not rd._waiting_frame.visible and app._right_dock_scroll.visible and app.right_dock_title.text != "Waiting list")
		app.phone_hide_right_sheet()
		app.open_waiting_list()
		await _frames(20)
		await _row_ok(1, "before the menu")
		app._on_bottom_nav_menu() if app.has_method("_on_bottom_nav_menu") else app._close_all_phone_overlays()
		await _frames(30)
		_check("the menu closes the list, its ring too", not rd.waiting_list_open() and _ring() == Vector2.INF, [rd.waiting_list_open(), _ring()])
		app._close_all_phone_overlays()
		# A measurement while the list is open, then away: the detent of the domain sheet comes back.
		app.set_phone_detent("half")
		await get_tree().create_timer(0.8).timeout
		var d0: String = app._phone_detent if "_phone_detent" in app else "?"
		app.open_waiting_list()
		await get_tree().create_timer(0.8).timeout
		await _close_list()
		await get_tree().create_timer(0.8).timeout
		_note("domain sheet detent %s -> %s" % [d0, app._phone_detent if "_phone_detent" in app else "?"])
	else:
		if not rd.waiting_list_open():
			app.open_waiting_list()
			await _frames(10)
		await _row_ok(0, "before Esc")
		for down in [true, false]:
			var e := InputEventKey.new()
			e.keycode = KEY_ESCAPE
			e.physical_keycode = KEY_ESCAPE
			e.pressed = down
			_vp.push_input(e)
			await _frames(3)
		_note("after Esc: list %s" % [_list() != null])
		# Collapsed dock, then the button.
		app._toggle_dock(false)
		await _frames(5)
		app.open_waiting_list()
		await _frames(20)
		_check("the button opens a collapsed dock", _list() != null and not app.is_dock_collapsed("right"))
	rd.close_waiting_list()
	_check("nothing left: no ring", _ring() == Vector2.INF)

func narrow() -> void:
	await _made()
	var sizes := [Vector2i(320, 568), Vector2i(360, 480)] if DccTheme.is_phone() else ([Vector2i(1000, 700), Vector2i(920, 640)] if _touch else [Vector2i(1024, 600), Vector2i(800, 500), Vector2i(640, 400)])
	for s in sizes:
		await _resize(s)
		if not rd.waiting_list_open():
			_note("%s: the list went away" % s)
			app.open_waiting_list()
			await _frames(20)
		app.viewport.reset_view()
		await _frames(10)
		_note("%s: phone=%s viewport %s dock %s free %s" % [s, DccTheme.is_phone(), _rect(app.viewport), _rect(app.right_dock), _free_map()])
		if _hits().is_empty():
			continue
		var r: Dictionary = _rows()[0]
		var z0: float = app.viewport.zoom()
		_hits()[0].pressed.emit()
		await _frames(20)
		var at := _at(r["x"], r["y"])
		_note("%s: zoom %.2f -> %.2f, place at %s" % [s, z0, app.viewport.zoom(), at])
		_check("%s: the place is on the free map" % s, _free_map().has_point(at), [at, _free_map()])
		_check("%s: not blown up to a blind zoom" % s, app.viewport.zoom() < 40.0, app.viewport.zoom())
	rd.close_waiting_list()

func popout() -> void:
	await _made()
	await _row_ok(0, "before a window")
	var opened := 0
	for id in preload("res://shell/context_modules.gd").SPECS.map(func(q): return String(q["key"])):
		if opened < 1 and app.open_context_tab_window(id):
			opened += 1
	_check("premise: a module window is open", opened == 1)
	await _frames(20)
	_note("windows: %s" % [_vp.find_children("*", "Window", true, false).filter(func(w): return w.visible).map(func(w): return "%s %s %s" % [w.name, w.position, w.size])])
	_check("a window beside it leaves the list", _list() != null)
	app.open_journey_planner()
	await _frames(30)
	_check("the planner's window leaves the list", _list() != null)
	await _row_ok(1, "with windows open")
	rd.close_waiting_list()

func head() -> void:
	await _made()
	rd.close_waiting_list()
	await _frames(20)
	var k: float = app.phone_scale()
	var say := func(what: String):
		for side in ["left", "right"]:
			var t: Control = app.right_dock_title if side == "right" else app.left_dock_title
			var h: Control = t.get_parent()
			_note("%s, %s head: %.0f dp high, min %.0f; %s" % [what, side, h.size.y / k, h.custom_minimum_size.y / k, h.get_children().filter(func(c): return c is Button).map(func(c): return "%s %.0f x %.0f dp" % [c.accessibility_name, c.size.x / k, c.size.y / k])])
	app.select("settlement", 1)
	await _frames(30)
	say.call("a selection")
	app.phone_hide_right_sheet()
	app.arm_tool("measure")
	var mid := _free_map().get_center()
	await _on_map(mid, mid)
	await _on_map(mid + Vector2(40, 0), mid + Vector2(40, 0))
	say.call("a measurement (sheet %.0f dp high)" % (_rect(app.right_dock).size.y / k))
	app.arm_tool("inspect")
	app.phone_hide_right_sheet()
	app.open_waiting_list()
	await _frames(30)
	say.call("the list (sheet %.0f dp high)" % (_rect(app.right_dock).size.y / k))
	rd.close_waiting_list()
	await _frames(10)
	say.call("after the list")
	app._set_sheet_open("left", true)
	await _frames(20)
	say.call("the left sheet")
	app._set_sheet_open("left", false)

## One line for each member of a project saved with places waiting, and of the same world made again: to compare two engines.
func dump() -> void:
	await _made()
	for n in ["dump_a", "dump_b"]:
		var d := _save(n)
		for f in d:
			var h := HashingContext.new()
			h.start(HashingContext.HASH_SHA256)
			h.update(d[f])
			print("DUMP %s %s %d %s" % [n, f, d[f].size(), h.finish().hex_encode()])
		if n == "dump_a":
			bridge.param_set("sea_level", 0.6)
			await _run()
	for r in bridge.regenerate_unfitted():
		r.erase("x")
		r.erase("y")
		print("DUMP row %s" % str(r))
	rd.close_waiting_list()

## A narrow tablet where both docks float over the map, the left one pinned: is the shown place clear of both?
func pinned() -> void:
	await _made()
	await _resize(Vector2i(920, 640))
	if app.is_dock_collapsed("left"):
		app._toggle_dock(true)
	await _frames(10)
	app._left_pin.button_pressed = true
	app.open_waiting_list()
	await _frames(20)
	var left := _rect(app.left_dock)
	_note("left dock %s floating %s pinned %s, right %s, map %s" % [left, app._left_floating, app._left_pinned, _rect(app.right_dock), _rect(app.viewport)])
	var under := 0
	for i in _rows().size():
		var r: Dictionary = _rows()[i]
		rd._show_waiting_place(r)
		under += int(left.has_point(_at(r["x"], r["y"])))
	await _frames(5)
	_check("no shown place lies under the pinned left dock", under == 0, "%d of %d" % [under, _rows().size()])
	rd.close_waiting_list()
	# And the list opened fresh on small phones is the phone form's own leg below.

## The list opened fresh in a very small phone window, upright and on its side.
func small() -> void:
	await _made()
	rd.close_waiting_list()
	for s in [Vector2i(320, 568), Vector2i(568, 320), Vector2i(360, 640)]:
		await _resize(s)
		app.viewport.reset_view()
		app.open_waiting_list()
		await get_tree().create_timer(0.8).timeout
		var r: Dictionary = _rows()[0]
		var z0: float = app.viewport.zoom()
		_note("%s: phone=%s sheet %s free %s" % [s, DccTheme.is_phone(), _rect(app.right_dock), _free_map()])
		await _press(_hits()[0], "%s: the first row" % s)
		await _frames(10)
		_check("%s: the place is free" % s, _free_map().has_point(_at(r["x"], r["y"])), [_at(r["x"], r["y"]), _free_map(), z0, app.viewport.zoom()])
		_check("%s: a row and its button fit the sheet" % s, rd._waiting_scroll.size.y >= rd._waiting_col.find_children("WaitingPlace*", "", true, false)[0].size.y, [rd._waiting_scroll.size, rd._waiting_col.find_children("WaitingPlace*", "", true, false)[0].size])
		rd.close_waiting_list()
		await _frames(10)

## What no check of the builder's holds (my surviving mutants): the pin let go, the refusals of an older world forgotten, a failed run.
func rest() -> void:
	await _made()
	if app.get("_right_floating"):
		_check("the list pinned the floating dock", app._right_pinned)
		rd.close_waiting_list()
		await _frames(5)
		_check("and lets go of it at its end", not app._right_pinned)
		app.open_waiting_list()
		await _frames(10)
	bridge.param_set("sea_level", 0.6)
	await _run()
	for r in _rows():
		rd._put_waiting(int(r["id"]))
	await _frames(10)
	_check("premise: something was refused", not rd._waiting_refused.is_empty())
	var refused: int = rd._waiting_refused.size()
	await _run()
	_check("a new run forgets the refusals", rd._waiting_refused.is_empty() and not _list_texts().contains("Not possible"), [refused, rd._waiting_refused.size()])
	rd._show_waiting_place(_rows()[0])
	OS.set_environment("CARTALITH_FAIL_AT", "replay")
	await _run()
	OS.set_environment("CARTALITH_FAIL_AT", "")
	_check("a failed run closes the list and takes the ring", bridge.regenerate_held() and not rd.waiting_list_open() and _ring() == Vector2.INF, [bridge.regenerate_held(), rd.waiting_list_open(), _ring()])
	for d in _vp.find_children("*", "AcceptDialog", true, false):
		d.hide()
	bridge.regenerate_again()
	await _idle()
	_check("and the run that brings the work back opens it as told", bridge.has_world and _rows().size() > 0, _rows().size())
	_note("after the run that brought it back: list open %s, %d rows" % [rd.waiting_list_open(), _rows().size()])
	rd.close_waiting_list()
