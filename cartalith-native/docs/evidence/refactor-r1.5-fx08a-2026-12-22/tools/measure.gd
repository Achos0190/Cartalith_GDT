extends SceneTree
## FX-08a measurements (not a gate). `-- match`: on a 1024 x 655 world whose every settlement carries an edit, how many
## of the edits find their place after one generation dial is moved by about one step of its slider.
## `-- mem clear|keep|recompute <gw> <gh>`: one generate, one of each heavy per-cell layer, then one more generate that
## drops (`generate_sized`) or keeps (`regenerate_sized`) them, or only a recompute of the civilisation; the runner reads the process's peak working set.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	if a[0] == "match":
		_match()
	else:
		_mem(a[1], int(a[2]), int(a[3]))
	quit(0)

## Prints one line per dial: moved from, to, places edited, still attached, waiting.
func _match() -> void:
	for d in [["climate.lat_n", 1.0], ["climate.rain_k", 0.01], ["tect.plates", 1.0], ["stream.iters", 1.0], ["sea_level", 0.005], ["civ.seed_thresh", 0.01], ["civ.factions", 1.0], ["river_density", 0.1]]:
		var g := WorldGen.new()
		g.generate_sized(12345, 800.0, 1024, 655)
		var n := g.get_settlements().size()
		var was := {}
		for i in range(n):
			was[str(g.get_settlements()[i]["tid"])] = Vector2(g.get_settlements()[i]["x"], g.get_settlements()[i]["y"])
			g.civ_edit_settlement(i, {"history": "note"})
		var p := g.get_params()
		if not p.has(d[0]):
			print("MATCH ", d[0], " is not a parameter")
			continue
		g.set_params({d[0]: float(p[d[0]]) + d[1]})
		g.regenerate_sized(12345, 800.0, 1024, 655)
		var waiting := 0
		var near := 0
		for r in g.regenerate_unfitted():
			if r["kind"] != "place":
				continue
			waiting += 1
			for s in g.get_settlements():
				if was[r["id"]].distance_to(Vector2(s["x"], s["y"])) < 1024.0 / 90.0:
					near += 1
					break
		print("MATCH ", d[0], " ", p[d[0]], " -> ", g.get_params()[d[0]], ": ", n, " edited, ", n - waiting, " attached, ", waiting, " waiting, of which ", near, " have some other settlement within the stop radius")

## See the header.
func _mem(arm: String, gw: int, gh: int) -> void:
	var g := WorldGen.new()
	g.generate_sized(12345, 800.0, gw, gh)
	var t: Dictionary = g.get_settlements()[5]
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 200.0, 1.0, 0.0, false, false)
	g.paint_stroke_at(t["x"], t["y"])
	g.paint_commit()
	g.civ_territory_paint_at(t["x"], t["y"], 2, 200.0, false)
	g.civ_territory_commit()
	g.sculpt_set_feature("lake")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(t["x"], t["y"])
	g.sculpt_end_stroke()
	g.sculpt_commit("m")
	g.apply_force_lake()
	g.clear_undo()
	var ms := Time.get_ticks_msec()
	if arm == "recompute":
		# What the ordinary "Recompute civilisation" costs on its own: the keeping arm runs that pass too.
		g.recompute_civilisation()
	elif arm == "keep":
		g.regenerate_sized(12345, 800.0, gw, gh)
	else:
		g.generate_sized(12345, 800.0, gw, gh)
	print("MEM ", arm, " ", gw, "x", gh, " second pass ", Time.get_ticks_msec() - ms, " ms")
	OS.execute("powershell", ["-NoProfile", "-Command", "(Get-Process -Id %d).PeakWorkingSet64" % OS.get_process_id()], _o)
	print("PEAK ", String(_o[0]).strip_edges())

## The output of the peak read.
var _o := []
