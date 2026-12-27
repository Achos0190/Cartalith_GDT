extends SceneTree
## A journey to a town that goes away stays that town's (2026-12-27). -- --out DIR
## Seed 99, nothing else named: the journey starts at the town on (48,122). At +25 degrees the town is one cell on; at -25 its
## cell belongs to a town of another name; then home. A save and a new engine between every two worlds.
var fails := 0
var checks := 0

func _ok(cond: bool, what: String, got: Variant = null) -> void:
	checks += 1
	fails += 0 if cond else 1
	print(("  ok    " if cond else "  FAIL  ") + what + ("" if cond else " -- got %s" % str(got)))

func _town(g: WorldGen, at: Vector2i) -> String:
	for s in g.get_settlements():
		if Vector2i(int(s["x"]), int(s["y"])) == at:
			return "%d|%s" % [int(s["tid"]), s["name"]]
	return ""

func _rows(g: WorldGen) -> Array:
	return g.regenerate_unfitted().filter(func(r): return r["kind"] == "journey").map(func(r): return String(r["reason"]))

## The first point, which is the town's: of two ends that are missing the report names the first.
func _end(g: WorldGen) -> Vector2i:
	return Vector2i(Vector2(g.journey_get(g.journey_list()[0]["id"])["points"][0]))

func _init() -> void:
	var out := OS.get_cmdline_user_args()[1]
	DirAccess.make_dir_recursive_absolute(out)
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.generate_sized(99, 800.0, 256, 164)
	var home := _town(g, Vector2i(48, 122))
	var lat := float(g.get_params()["climate.lat_n"])
	var far: Dictionary = {}
	for s in g.get_settlements():
		if far.is_empty() and int(s["continent"] if s.has("continent") else 0) == 0 and Vector2(s["x"] - 48, s["y"] - 122).length() > 12.0:
			far = s
	g.route_begin("land")
	g.route_append_stop(48.0, 122.0)
	g.route_append_stop(float(far["x"]), float(far["y"]))
	_ok(home != "" and g.route_commit() >= 0 and g.journey_save("J", "", 0, 100) >= 0, "premise: a journey to %s" % home)
	var drawn := _end(g)
	_ok(drawn == Vector2i(48, 122), "premise: it starts on the town", drawn)
	var at := [Vector2i(49, 122), Vector2i(49, 122), Vector2i(48, 122)]
	for i in 3:
		var path := out.path_join("j%d.ctl" % i)
		_ok(bool(g.project_save_with_documents(path, g.project_engine_built_documents())["ok"]), "saved")
		g = WorldGen.new()
		_ok(bool(g.project_open(path)["ok"]), "opened")
		g.set_params({"climate.lat_n": lat + [25.0, -25.0, 0.0][i]})
		_ok(g.regenerate_sized(99, 800.0, 256, 164), "world %d" % (i + 1))
		var there := _town(g, at[i])
		print("  world %d: %s stands there, the journey starts at %s, rows %s" % [i + 1, there, str(_end(g)), str(_rows(g))])
		if i == 0:
			_ok(there == home, "the town is one cell on, with its id", there)
			_ok(_end(g) == at[0], "and the journey was laid to it", _end(g))
		elif i == 1:
			_ok(there != "" and there.get_slice("|", 0) != home.get_slice("|", 0), "another town stands there, with an id of its own", there)
			_ok(_rows(g).size() == 1 and home.get_slice("|", 1) in String(_rows(g)[0]), "the list says which town the journey is without", _rows(g))
			_ok(_end(g) == at[0], "and it is kept as drawn", _end(g))
		else:
			_ok(there == home, "home: the town and its id", there)
			_ok(_end(g) == at[2], "the journey goes to it again", _end(g))
	print("RESULT journey fails=%d checks=%d" % [fails, checks])
	quit(1 if fails > 0 else 0)
