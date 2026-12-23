extends "res://_regenflow_probe.gd"
## The checker's walk of the switched-on order: `walk` (New world through its form, look round, save, open, Generate, waiting list),
## `make` (writes an old library's project and its heights), `oldp` (that project opened here, then Generate).
func hts() -> PackedFloat32Array:
	var o := PackedFloat32Array(); var g: Vector2i = bridge.grid_size()
	for y in range(0, g.y, 2):
		for x in range(0, g.x, 2): o.append(float(bridge.world_gen.sample_cell(x, y).get("elevation_m", -9999.0)))
	return o
func dif(a: PackedFloat32Array, b: PackedFloat32Array) -> Array:
	if a.size() != b.size(): return [-1, a.size(), b.size()]
	var n := 0; var m := 0.0
	for i in a.size(): n += int(a[i] != b[i]); m = maxf(m, absf(a[i] - b[i]))
	return [n, a.size(), snappedf(m, 0.1)]
func towns() -> Array: return bridge.settlements().map(func(s): return [s["name"], s["x"], s["y"]])
func sw() -> Array: return ["gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open"].map(func(k): return [k, bridge.param_get(k)])
func shown_cards() -> Array:
	var o := []
	for w in _vp.find_children("*", "Window", true, false):
		if w.visible and not (w is PopupMenu):
			var t := ""
			for l in w.find_children("*", "Label", true, false):
				if l.is_visible_in_tree(): t += l.text + " / "
			o.append(t.left(600))
	return o
func walk() -> void:
	app.open_new_world(); await _frames(20)
	var d = app.new_world_dialog
	var go: Button = null
	for b in d.find_children("*", "Button", true, false):
		if b.is_visible_in_tree() and b.text.strip_edges().to_lower() in ["generate world", "create", "create world", "generate"]: go = b
	if not _check("the New world form is open with its button", go != null, d.find_children("*", "Button", true, false).filter(func(b): return b.is_visible_in_tree()).map(func(b): return b.text)): return
	await _press(go, "the form's button"); await _idle()
	_check("a world by the form", bridge.has_world, shown_cards()); print("FLOW note switches ", sw())
	_check("the five fixes are on", sw().map(func(x): return x[1]) == [true, true, true, true, true], sw())
	print("FLOW note grid ", bridge.grid_size(), " towns ", bridge.settlements().size(), " rivers ", bridge.rivers(1).size())
	app.arm_tool("inspect")
	for i in 6:
		var e := InputEventMouseButton.new(); e.button_index = MOUSE_BUTTON_WHEEL_UP; e.pressed = true; e.position = _free_map().get_center(); e.global_position = e.position; _vp.push_input(e, true); await _frames(4)
	await get_tree().create_timer(2.0).timeout
	_check("zoomed by the wheel", app.viewport.overlay._camera_zoom > 1.2, app.viewport.overlay._camera_zoom)
	await _on_map(_free_map().get_center(), _free_map().get_center() + Vector2(60, 30)); await _frames(10)
	app.viewport.reset_view(); await _frames(10)
	var h := hts(); var t := towns()
	var p := _out.path_join("walk.ctl"); app._write_project(p); await _frames(30)
	_check("saved", FileAccess.file_exists(p))
	app.open_project_busy(p); await get_tree().create_timer(3.0).timeout; await _idle()
	print("FLOW note after opening ", shown_cards())
	_check("opened: the same land and towns", dif(h, hts())[0] == 0 and t == towns(), [dif(h, hts()), t.size(), towns().size()])
	await _press(await _generate_button(), "Generate"); await _frames(20); print("FLOW note cards ", shown_cards()); await _idle()
	_check("Generate again: the same land and towns", dif(h, hts())[0] == 0 and t == towns(), [dif(h, hts()), t.size(), towns().size()])
	_check("nothing waits", not app.right_dock_ctrl.waiting_list_open(), "")
	bridge.param_set("sea_level", float(bridge.param_get("sea_level")) + 0.12)
	await _press(await _generate_button(), "Generate with a higher sea"); await _frames(20); print("FLOW note cards ", shown_cards()); await _idle()
	print("FLOW note waiting ", bridge.regenerate_unfitted().size(), " list open ", app.right_dock_ctrl.waiting_list_open())
func make() -> void:
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 384, "grid_h": 246}); await _idle()
	await _everything() if has_method("_everything") else null
	var p := _arg("--old"); app._write_project(p); await _frames(40)
	var f := FileAccess.open(p + ".hts", FileAccess.WRITE); f.store_var({"h": hts(), "t": towns(), "r": bridge.rivers(1).size()}); f.close(); print("FLOW note made ", bridge.settlements().size(), " towns")
	_check("made", FileAccess.file_exists(p))
func oldp() -> void:
	var p := _arg("--old"); var was: Dictionary = FileAccess.open(p + ".hts", FileAccess.READ).get_var()
	app.open_project_busy(p); await get_tree().create_timer(3.0).timeout; await _idle()
	print("FLOW note after opening ", shown_cards(), " offer ", app._bank_offer != null, " switches ", sw())
	_check("the old project opens as it was made", dif(was["h"], hts())[0] == 0 and was["t"] == towns() and was["r"] == bridge.rivers(1).size(), [dif(was["h"], hts()), was["t"].size(), towns().size(), was["r"], bridge.rivers(1).size()])
	if app._bank_offer != null: app._close_bank_offer()
	var gb: Button = await _generate_button(); print("FLOW note Generate: ", gb.text, " | ", gb.tooltip_text, " | off ", gb.disabled)
	await _press(gb, "Generate"); await _frames(20); print("FLOW note cards after Generate ", shown_cards()); await _idle()
	print("FLOW note after the run: land changed ", dif(was["h"], hts()), " towns ", was["t"].size(), " -> ", towns().size(), ", the same ", was["t"].filter(func(x): return towns().has(x)).size(), " waiting ", bridge.regenerate_unfitted().size(), " list ", app.right_dock_ctrl.waiting_list_open(), " cards ", shown_cards())
	var h := hts()
	var q := _out.path_join("again.ctl"); app._write_project(q); await _frames(30); app.open_project_busy(q); await get_tree().create_timer(3.0).timeout; await _idle()
	_check("saved and opened again: the new land", dif(h, hts())[0] == 0, dif(h, hts()))

## The checker's planet for `r1.5-merge8`: a whole world, its date line, saved, opened and generated again.
func planet() -> void:
	bridge.param_set("world", true)
	bridge.generate({"seed": 24601, "width_km": 40075.0, "grid_w": 512, "grid_h": 256}); await _idle(); await _frames(30)
	_check("a planet", bridge.has_world and bool(bridge.param_get("world")) and bridge.grid_size() == Vector2i(512, 256), [bridge.grid_size(), bridge.param_get("world")])
	var g: Vector2i = bridge.grid_size(); var line := 0.0; var most := 0.0; var all := 0.0
	for x in range(0, g.x, 8):
		var s := 0.0
		for y in range(0, g.y, 2): s += absf(float(bridge.world_gen.sample_cell((x + g.x - 1) % g.x, y).get("elevation_m", 0.0)) - float(bridge.world_gen.sample_cell(x, y).get("elevation_m", 0.0)))
		if x == 0: line = s
		else: most = maxf(most, s); all += s / float(g.x / 8 - 1)
	_check("the land steps no more at the date line than at the steepest column", line <= most, [line, all, most]); print("FLOW note step at the line over the others ", snappedf(line / all, 0.01))
	var h := hts(); var t := towns(); var p := _out.path_join("planet.ctl"); app._write_project(p); await _frames(30)
	app.open_project_busy(p); await get_tree().create_timer(3.0).timeout; await _idle()
	_check("opened: the same land and towns", dif(h, hts())[0] == 0 and t == towns(), [dif(h, hts()), t.size(), towns().size()])
	await _press(await _generate_button(), "Generate"); await _frames(20); await _idle()
	_check("Generate again: the same land", dif(h, hts())[0] == 0, dif(h, hts()))
	print("FLOW note towns ", t.size(), " cards ", shown_cards())
