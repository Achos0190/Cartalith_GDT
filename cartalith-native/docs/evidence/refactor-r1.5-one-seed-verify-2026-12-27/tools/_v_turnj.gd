extends SceneTree
## Journeys on a turned map through dial changes. Five journeys between towns, Center landmasses, a regenerate, then the
## dial away, a save and a new engine, and home. A journey whose two ends stand on one spot has lost a town.
## -- --out DIR --seeds a,b
func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _name_at(g: WorldGen, p: Vector2) -> String:
	for s in g.get_settlements():
		if Vector2i(int(s["x"]), int(s["y"])) == Vector2i(p):
			return String(s["name"])
	return "-"

func _ends(g: WorldGen) -> Dictionary:
	var d := {}
	for j in g.journey_list():
		var p: Array = g.journey_get(j["id"])["points"]
		d[String(j["name"])] = [_name_at(g, p[0]), _name_at(g, p[p.size() - 1]), p[0], p[p.size() - 1], p.size()]
	return d

func _init() -> void:
	var out := _arg("--out", "")
	DirAccess.make_dir_recursive_absolute(out)
	var tally := {"journeys": 0, "stub": 0, "wrong end": 0}
	for s in _arg("--seeds", "99").split(","):
		var seed := int(s)
		var g := WorldGen.new()
		g.set_params({"tect.plates": 6 + seed % 7, "world": true})
		g.generate_sized(seed, 800.0, 256, 164)
		var lat := float(g.get_params()["climate.lat_n"])
		var rng := RandomNumberGenerator.new()
		rng.seed = seed
		var t: Array = g.get_settlements()
		var made := 0
		for i in 60:
			if made >= 5:
				break
			var a: Dictionary = t[rng.randi() % t.size()]
			var b: Dictionary = t[rng.randi() % t.size()]
			g.route_begin("land")
			g.route_append_stop(float(a["x"]), float(a["y"]))
			g.route_append_stop(float(b["x"]), float(b["y"]))
			if a["name"] != b["name"] and g.route_commit() >= 0 and g.journey_save("j%d" % i, "", g.route_count() - 1, 100) >= 0:
				var e: Array = _ends(g)["j%d" % i]
				if e[0] == a["name"] and e[1] == b["name"]:
					made += 1
		var home := _ends(g)
		for k in home.keys():
			if home[k][0] == "-" or home[k][1] == "-" or home[k][0] == home[k][1]:
				home.erase(k)
		var steps := {}
		var off: int = int(g.center_landmasses().get("offset", 0))
		g.regenerate_sized(seed, 800.0, 256, 164)
		steps["turned"] = _ends(g)
		g.set_params({"climate.lat_n": lat + 25.0})
		g.regenerate_sized(seed, 800.0, 256, 164)
		steps["away"] = _ends(g)
		var path := out.path_join("%d.ctl" % seed)
		g.project_save_with_documents(path, g.project_engine_built_documents())
		g = WorldGen.new()
		g.project_open(path)
		g.set_params({"climate.lat_n": lat})
		g.regenerate_sized(seed, 800.0, 256, 164)
		steps["home"] = _ends(g)
		for k in home:
			tally["journeys"] += 1
			for step in steps:
				var e: Array = steps[step].get(k, [])
				if e.is_empty():
					continue
				if Vector2i(e[2]) == Vector2i(e[3]):
					tally["stub"] += 1
					print("  seed %d off %d %s %s: stub %s..%s (%d points); it ran %s..%s" % [seed, off, k, step, str(e[2]), str(e[3]), e[4], home[k][0], home[k][1]])
					break
				if (e[0] != "-" and e[0] != home[k][0]) or (e[1] != "-" and e[1] != home[k][1]):
					tally["wrong end"] += 1
					print("  seed %d off %d %s %s: now %s..%s, was %s..%s" % [seed, off, k, step, e[0], e[1], home[k][0], home[k][1]])
					break
	print("RESULT turnj %s" % str(tally))
	quit(0)
