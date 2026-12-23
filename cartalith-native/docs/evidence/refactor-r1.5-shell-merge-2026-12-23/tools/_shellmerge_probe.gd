extends "res://_regenflow_probe.gd"

## Check of FX-08c's fixes on the merged shell (2026-12-23): what the builder's own legs do not walk. Copy beside `_regenflow_probe.gd` in the project copy.
##   twins    two equal icons close together; one moved onto the other's old place; Undo of a deletion and of a move; a move while both lie on one spot
##   quick    tablet, phone, turned, tablet in quick succession, with and without waiting for the shell between; a run in between
##   ring3d   the 3D ring: a place behind a mountain, at the edge of a planet, at a low camera; which rows are lost to the view
##   drag     what a dragged icon costs while the list is open

var rd:
	get: return app.right_dock_ctrl

func _note(s: Variant) -> void:
	print("FLOW note ", s)

func _ring() -> Vector2:
	return app.viewport.tool_overlay.place_ring

func _hits() -> Array:
	return rd._waiting_col.find_children("ShowPlace*", "", true, false)

func _icon_places() -> Array:
	return bridge.regenerate_unfitted().filter(func(r): return r["kind"] == "icon").map(func(r): return Cards.place_of(bridge, r))

## `points` get equal icons on dry ground, then the sea comes over all of them; the list is open afterwards.
func _icons_under_water(points: Array) -> bool:
	app.arm_tool("inspect")
	rd.close_waiting_list()
	await _new_world()
	var g = bridge.world_gen
	g.load_asset_pack(_arg("--fixtures").path_join("cartalith-assets/tests/fixtures/reference_pack.zip"))
	for p in points:
		g.icon_arm("feature", 0, 1.0, 0.0, 0.0)
		g.icon_place(p.x, p.y)
	bridge.param_set("sea_level", 0.62)
	bridge.generate(app.new_world_dialog.generate_request())
	await _idle()
	app.open_waiting_list()
	await _frames(10)
	return _check("premise: %d icon rows, each at its icon" % points.size(), _icon_places() == bridge.icon_list().map(func(q): return Vector2(q["x"], q["y"])) and _icon_places().size() == points.size(), [_icon_places(), bridge.icon_list().size()])

func twins() -> void:
	await _new_world()
	var t: Array = bridge.settlements()
	var a := Vector2(t[1]["x"], t[1]["y"])
	var b := a + Vector2(1, 0)
	var c := Vector2(t[4]["x"], t[4]["y"])
	if not await _icons_under_water([a, b, c]):
		return
	# One cell apart: the first goes, the second must not take its row.
	bridge.icon_delete(0)
	await _frames(10)
	_check("two equal icons a cell apart, the first deleted: its row is flat", _icon_places() == [Vector2.INF, b, c], _icon_places())
	app.undo_last()
	await _frames(10)
	_note("after Undo of the deletion: %s, icons %s" % [_icon_places(), bridge.icon_list().map(func(q): return Vector2(q["x"], q["y"]))])
	_check("Undo of a deletion: every row at its own icon", _icon_places() == [a, b, c], _icon_places())
	# Deleted, and the equal one moved onto its old place.
	var ia := -1
	for i in bridge.icon_list().size():
		if Vector2(bridge.icon_list()[i]["x"], bridge.icon_list()[i]["y"]) == a:
			ia = i
	bridge.icon_delete(ia)
	await _frames(5)
	var ib := -1
	for i in bridge.icon_list().size():
		if Vector2(bridge.icon_list()[i]["x"], bridge.icon_list()[i]["y"]) == b:
			ib = i
	bridge.icon_move(ib, a.x, a.y)
	await _frames(10)
	_check("the equal one moved onto the deleted one's place: the deleted one's row stays flat", _icon_places()[0] == Vector2.INF and _icon_places()[1] == a, _icon_places())
	bridge.icon_move(ib, a.x + 5.0, a.y)
	await _frames(10)
	_check("and moved on: the deleted one's row does not come along", _icon_places()[0] == Vector2.INF and _icon_places()[1] == a + Vector2(5, 0), _icon_places())
	# A move taken back.
	if not await _icons_under_water([a, b, c]):
		return
	await _press(_hits().filter(func(x): return x.accessibility_name.contains("Map icon"))[2], "the third icon's row")
	bridge.icon_move(2, c.x + 6.0, c.y)
	await _frames(10)
	_check("premise: row and ring went with the move", _icon_places()[2] == c + Vector2(6, 0) and _ring() == c + Vector2(6, 0), [_icon_places(), _ring()])
	app.undo_last()
	await _frames(10)
	_check("Undo of a move: the row is at the icon again", _icon_places()[2] == c, [_icon_places(), bridge.icon_list().map(func(q): return Vector2(q["x"], q["y"]))])
	_note("ring after it %s, chosen '%s'" % [_ring(), rd._waiting_chosen])
	app.redo_last()
	await _frames(10)
	_check("Redo of the move: the row is at the icon", _icon_places()[2] == c + Vector2(6, 0) or _icon_places()[2] == Vector2(bridge.icon_get(2)["x"], bridge.icon_get(2)["y"]), _icon_places())
	# Both on one spot, then one leaves.
	if not await _icons_under_water([a, b, c]):
		return
	bridge.icon_move(0, b.x, b.y)
	await _frames(5)
	bridge.icon_move(0, a.x, a.y - 4.0)
	await _frames(10)
	_check("moved over the equal one and away: each row at its own icon", _icon_places() == [a + Vector2(0, -4), b, c], _icon_places())
	# Several gone at once, and all back.
	if not await _icons_under_water([a, b, c]):
		return
	bridge.icon_clear_all()
	await _frames(10)
	_check("all icons cleared: every row is flat and none is pressable", _icon_places().all(func(p): return p == Vector2.INF) and _hits().all(func(x): return not x.accessibility_name.contains("Map icon")), _icon_places())
	app.undo_last()
	await _frames(10)
	_note("Undo of Clear all: %s" % [_icon_places()])
	rd.close_waiting_list()

func _waiting() -> void:
	rd.close_waiting_list()
	await _waiting_world()

func _state() -> Array:
	return [_vp.size, "phone" if DccTheme.is_phone() else "wide", rd.waiting_list_open(), rd._waiting_chosen, rd._waiting_top() if rd._waiting_col != null and rd.waiting_list_open() else null, _ring()]

func quick() -> void:
	await _waiting()
	var home := _vp.size
	await _press(_hits()[20], "a row far down")
	var chosen: String = rd._waiting_chosen
	var top: Vector2 = rd._waiting_top()
	var ring := _ring()
	var tablet := Vector2i(1280, 800)
	var up := Vector2i(393, 852)
	var side := Vector2i(852, 393)
	for gap in [2.5, 0.45, 0.12, 0.0]:
		for s in [up, side, tablet, side, up, tablet, up, home]:
			_vp.size = s
			get_tree().root.size_changed.emit()
			if gap > 0.0:
				await get_tree().create_timer(gap).timeout
			else:
				await get_tree().process_frame
		await get_tree().create_timer(4.0).timeout
		await _frames(30)
		_check("steps of %.2f s: the list open, the same row marked, its ring, no second frame" % gap, _list() != null and rd._waiting_chosen == chosen and _ring() == ring and app.find_children("ContextWaitingFrame*", "", true, false).size() == 1, _state())
		if rd.waiting_list_open():
			var now: Vector2 = rd._waiting_top()
			_check("steps of %.2f s: at the same entry, the ring on the free map" % gap, absf(now.x + now.y - top.x - top.y) < 1.1 and _ring_free(), [top, now, _ring(), _free_map()])
		else:
			app.open_waiting_list()
			await _frames(20)
			await _press(_hits()[20], "the row again")
	# Closed in the middle of a change of form: it must not come back.
	if _touch:
		_vp.size = up if home != up else tablet
		get_tree().root.size_changed.emit()
		await get_tree().create_timer(0.1).timeout
		rd.close_waiting_list()
		await get_tree().create_timer(4.0).timeout
		_check("closed while the form was changing: it stays closed, no ring", not rd.waiting_list_open() and _ring() == Vector2.INF, _state())
		_vp.size = home
		get_tree().root.size_changed.emit()
		await get_tree().create_timer(4.0).timeout
		_check("and in the first form as well", not rd.waiting_list_open() and _ring() == Vector2.INF, _state())
		# A run that ends in the other form.
		app.open_waiting_list()
		await _frames(20)
		var sea = bridge.param_get("sea_level")
		bridge.param_set("sea_level", 0.6)
		bridge.generate(app.new_world_dialog.generate_request())
		_vp.size = up if home != up else tablet
		get_tree().root.size_changed.emit()
		await _idle()
		await get_tree().create_timer(4.0).timeout
		var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place").size()
		_check("the form changed during a run: the list shows the world that is there", rd.waiting_list_open() and rd._waiting_col.find_children("WaitingPlace*", "", true, false).size() == rows, [_state(), rows])
		bridge.param_set("sea_level", sea)
		_vp.size = home
		get_tree().root.size_changed.emit()
		await get_tree().create_timer(4.0).timeout
	rd.close_waiting_list()

## The pixels round `at` that have the ring's colour, of 32.
func _ink(at: Vector2, r: float) -> int:
	await RenderingServer.frame_post_draw
	var im := _vp.get_texture().get_image()
	var ink := 0
	for a in 32:
		var p: Vector2 = at + Vector2.from_angle(a * TAU / 32.0) * r
		if Rect2(Vector2.ZERO, _vp.size).has_point(p):
			var c := im.get_pixelv(Vector2i(p))
			ink += int(absf(c.r - 0.878) + absf(c.g - 0.639) + absf(c.b - 0.290) < 0.25)
	return ink

func ring3d() -> void:
	for world in [false, true]:
		rd.close_waiting_list()
		app.viewport.set_3d(false)
		app.arm_tool("inspect")
		await _new_world({"world": true} if world else {}, 128 if world else 164)
		for i in bridge.settlements().size():
			bridge.world_gen.civ_edit_settlement(i, {"name": "Town %d" % i})
		if world:
			bridge.param_set("sea_level", 0.6)
		else:
			bridge.param_set("climate.lat_n", 67.0)
		bridge.generate(app.new_world_dialog.generate_request())
		await _idle()
		app.open_waiting_list()
		app.viewport.reset_view()
		app.viewport.set_3d(true)
		await get_tree().create_timer(3.0).timeout
		var v = app.viewport.view3d()
		var what := "planet" if world else "region"
		if not _check("%s, premise: 3D shows" % what, app.viewport.is_3d() and v.draws_terrain()):
			continue
		var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
		if _hits().is_empty():
			_note("%s: no row is pressable beside the 3D card" % what)
			continue
		var idx := {}
		for k in ["left", "right", "top", "bottom"]:
			var best := 0
			for i in rows.size():
				var s := func(r): return {"left": r["x"], "right": -r["x"], "top": r["y"], "bottom": -r["y"]}[k]
				if s.call(rows[i]) < s.call(rows[best]):
					best = i
			idx[k] = best
		for low in [false, true]:
			if low:   # near the ground, looking along it: mountains stand before places
				v._vcam.pitch = deg_to_rad(18.0)
				for i in 6:
					app.viewport.zoom_step(1.5)
				await _frames(20)
			for k in idx:
				var r: Dictionary = rows[idx[k]]
				await _press(_hits()[idx[k]], "%s, %s, the %smost row" % [what, "low" if low else "high", k])
				await get_tree().create_timer(2.0).timeout
				var at: Vector2 = _rect(v).position + v.project_cell(Vector2(r["x"] + 0.5, r["y"] + 0.5))
				var ink: int = await _ink(at, 14.0 * v._unit)
				if ink < 24:
					_note("no ring: shown ring %s, chosen %s, draws %s, tier %s, marks %s %s, hovered %s, windows %s" % [_ring(), rd._waiting_chosen, v.draws_terrain(), v.get("_tier"), v._marks.is_visible_in_tree(), v._marks_drawn, _vp.gui_get_hovered_control(), _vp.find_children("*", "Window", true, false).filter(func(w): return w.visible).map(func(w): return w.title)])
					await _shot("noring_%s_%s_%s" % [what, "low" if low else "high", k])
				_check("%s, %s camera, %smost: ringed on the free map" % [what, "low" if low else "high", k], app.viewport.is_3d() and _free_map().has_point(at) and not v.card_rect().has_point(at) and ink >= 24, [at, _free_map(), ink, [r["x"], r["y"]], rad_to_deg(v._vcam.pitch)])
			if low:
				# Which places does the terrain hide, and does the ring say so? A pick at the ring's centre gives the cell that is seen there.
				var hidden := 0
				var asked := 0
				for i in range(0, rows.size(), maxi(1, rows.size() / 12)):
					rd._show_waiting_place(rows[i])
					await get_tree().create_timer(1.2).timeout
					var q: Vector2 = v.project_cell(Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5))
					var hit: Dictionary = v.pick(q)
					var cell := Vector2(hit.get("gx", INF), hit.get("gy", INF))
					if cell.is_finite():
						asked += 1
						hidden += int(cell.distance_to(Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5)) > 4.0)
				_note("%s: of %d ringed places %d lie behind other ground" % [what, asked, hidden])
		await _shot("m_3d_%s" % what)
		app.viewport.set_3d(false)
		await get_tree().create_timer(1.0).timeout
		_check("%s: back in 2D the last place is on the free map" % what, _ring_free(), [_ring(), _free_map()])
	app.viewport.set_3d(false)
	rd.close_waiting_list()

func drag() -> void:
	var t: Array = []
	await _new_world()
	for s in bridge.settlements().slice(0, 60):
		t.append(Vector2(s["x"], s["y"]))
	await _icons_under_water(t)
	var time := func() -> String:
		var ms := []
		for i in 40:
			var t0 := Time.get_ticks_usec()
			bridge.icon_move(5, t[5].x + i * 0.1, t[5].y)
			await get_tree().process_frame
			ms.append((Time.get_ticks_usec() - t0) / 1000.0)
		ms.sort()
		return "median %.1f ms, most %.1f" % [ms[20], ms[39]]
	_note("a step of a dragged icon, frame included: list open %s" % await time.call())
	rd.close_waiting_list()
	_note("list closed %s" % await time.call())
	bridge._unfitted_icons.clear()
	_note("nothing waiting under water %s" % await time.call())

## The missing ring of `ring3d`, closer: the topmost row alone and after the left and right one, the camera and the marks over the next seconds.
func ringlook() -> void:
	await _waiting()
	app.viewport.reset_view()
	app.viewport.set_3d(true)
	await get_tree().create_timer(3.0).timeout
	var v = app.viewport.view3d()
	var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
	var order := range(rows.size())
	order.sort_custom(func(a, b): return rows[a]["y"] < rows[b]["y"])
	for n in 2:
		var i: int = order[n if n < 4 else n * 8]
		var c := Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5)
		await _press(_hits()[i], "row at %s" % c)
		var line := []
		for k in 5:
			await get_tree().create_timer(0.5).timeout
			var at: Vector2 = _rect(v).position + v.project_cell(c)
			line.append("%s ink %d" % [at.round(), await _ink(at, 14.0 * v._unit) if at.is_finite() else -1])
		var cm: float = v._vcam.cell_m
		_note("%s: quad %s, picker %s same %s, height %s; pivot cell (%.1f, %.1f) dist %.0f pitch %.0f yaw %.2f; ring %s, card %s, free %s; %s" % [c, v.uses_quadtree(), v._picker != null, v._picker_q == v._quad, v.picker_height((c.x - 0.5) * cm, (c.y - 0.5) * cm), v._vcam.pivot_x / cm, v._vcam.pivot_z / cm, v._vcam.dist, rad_to_deg(v._vcam.pitch), v._vcam.yaw, _ring(), v.card_rect(), _free_map(), line])
	await _shot("ringlook")
	app.viewport.set_3d(false)
	rd.close_waiting_list()

## Places behind a mountain: heights as tall as the view allows, the camera near the ground. The camera is put there again after each press, since
## `clamp_to_ground` lifts it. Is a hidden place ringed, and what is at the ring's middle?
func behind() -> void:
	await _waiting()
	app.viewport.reset_view()
	app.viewport.set_3d(true)
	await get_tree().create_timer(3.0).timeout
	var v = app.viewport.view3d()
	for m in ["set_exaggeration", "set_vertical_exaggeration", "set_relief"]:
		if v.has_method(m):
			v.call(m, 10.0)
			_note("heights through %s" % m)
	for i in 5:
		app.viewport.zoom_step(1.5)
	var rows := Cards.shown_rows(bridge.regenerate_unfitted()).filter(func(r): return r["kind"] == "place")
	var hidden := []
	var seen := 0
	var none := 0
	for i in rows.size():
		var c := Vector2(rows[i]["x"] + 0.5, rows[i]["y"] + 0.5)
		rd._show_waiting_place(rows[i])
		await get_tree().create_timer(0.5).timeout
		v._vcam.pitch = deg_to_rad(8.0)
		await get_tree().create_timer(0.4).timeout
		var q: Vector2 = v.project_cell(c)
		var hit: Dictionary = v.pick(q) if q.is_finite() else {}
		if hit.is_empty():
			none += 1
		elif Vector2(hit["gx"], hit["gy"]).distance_to(c) > 3.0:
			hidden.append("%s seen there %s ink %d pitch %.0f" % [c, Vector2(hit["gx"], hit["gy"]).round(), await _ink(_rect(v).position + q, 14.0 * v._unit), rad_to_deg(v._vcam.pitch)])
		else:
			seen += 1
	_note("behind other ground %d, in sight %d, not on the view %d; %s" % [hidden.size(), seen, none, hidden.slice(0, 5)])
	app.viewport.set_3d(false)
	rd.close_waiting_list()

## `_waitverify_probe`'s press after the planner that did not arrive on the desktop, windowed: what lies over the dock then?
func afterplanner() -> void:
	await _waiting()
	app.open_journey_planner()
	await _frames(40)
	var wins := func() -> Array: return _vp.find_children("*", "Window", true, false).filter(func(w): return w.visible).map(func(w): return "%s '%s' %s %s exclusive %s" % [w.name, w.title, w.position, w.size, w.exclusive])
	_note("planner open: %s; dock %s" % [wins.call(), _rect(app.right_dock)])
	if app.journey_planner_view.has_method("close"):
		app.journey_planner_view.close()
	app.select_domain_mode("world", "a")
	await _frames(20)
	_note("after close(): %s" % [wins.call()])
	await _press(_hits()[0], "a row, the planner's window as it is now")
	for w in _vp.find_children("*", "Window", true, false):
		if w.visible:
			w.hide()
	await _frames(10)
	await _press(_hits()[1], "a row with no window open")
	rd.close_waiting_list()
