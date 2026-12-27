extends SceneTree
## Notes on every province and landmass of a world, taken through three other worlds and back, on many seeds.
## -- --out DIR [--cases 48] [--edit]. Back at home each note must be on the very region it was written on (the seat's
## id, name and cell; the landmass' shape), and the ground must be the one it was. "WRONG": a note on another region.
## --edit: the seat of every second province is renamed at home first, so its own edit travels as well.

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _regions(g: WorldGen) -> Dictionary:
	var d := {}
	var t: Array = g.get_settlements()
	for p in g.get_provinces():
		var s: Dictionary = t[p["capital_settlement_index"]]
		d["province:%d" % int(p["id"])] = "%d|%s|%d,%d" % [int(s["tid"]), s["name"], int(s["x"]), int(s["y"])]
	for c in g.get_continents():
		d["continent:%d" % int(c["id"])] = "%d,%d,%d,%d,%d" % [c["cells"], c["min_x"], c["min_y"], c["max_x"], c["max_y"]]
	return d

## The hash of the heights as they are (the zip reader cannot open a raster of a save).
func _ground(g: WorldGen) -> String:
	return str(g.edit_state_digest().get("field", ""))

func _init() -> void:
	var out := _arg("--out", "")
	DirAccess.make_dir_recursive_absolute(out.path_join("vault"))
	var f := FileAccess.open(out.path_join("vault/Note.md"), FileAccess.WRITE)
	f.store_string("# Note\n")
	f.close()
	var rng := RandomNumberGenerator.new()
	rng.seed = 20261227
	var sum := {"right": 0, "waits": 0, "WRONG": 0, "ground": 0}
	for c in int(_arg("--cases", "48")):
		var g := WorldGen.new()
		var world_seed := rng.randi_range(1, 99999) if c > 0 else 99
		var plates := rng.randi_range(6, 12)
		var walk := []
		for i in 3:
			walk.append([rng.randf_range(-40.0, 40.0), rng.randf_range(-0.06, 0.06) if rng.randf() < 0.4 else 0.0])
		walk.append([0.0, 0.0])
		if _arg("--only", str(c)) != str(c):
			continue
		g.set_params({"tect.plates": plates})
		g.generate_sized(world_seed, 800.0, 256, 164)
		g.vault_connect(out.path_join("vault"), "v")
		if "--edit" in OS.get_cmdline_user_args():
			for p in g.get_provinces():
				if int(p["id"]) % 2 == 0:
					g.civ_edit_settlement(int(p["capital_settlement_index"]), {"name": "Kingsport %d" % int(p["id"])})
		var home := _regions(g)
		for k in home:
			var p: PackedStringArray = k.split(":")
			g.vault_attach(p[0], int(p[1]), k, "Note.md", "")
		var lat := float(g.get_params()["climate.lat_n"])
		var sea := float(g.get_params()["sea_level"])
		var ground := _ground(g)
		if ground == "":
			print("  FAIL no ground hash")
		var moved := false
		var step := 0
		for w in walk:
			g.set_params({"climate.lat_n": lat + w[0], "sea_level": sea + w[1]})
			if g.regenerate_sized(world_seed, 800.0, 256, 164) != true:
				print("  FAIL regenerate")
			moved = moved or _ground(g) != ground
			if "--only" in OS.get_cmdline_user_args():
				step += 1
				g.project_save_with_documents(out.path_join("step%d.ctl" % step), g.project_engine_built_documents())
		if not moved:
			print("  FAIL case %d: the ground never moved" % c)
		var now := _regions(g)
		if _ground(g) != ground:
			sum["ground"] += 1
		for k in home:
			var what: String = "waits" if not now.has(k) else ("right" if now[k] == home[k] else "WRONG")
			sum[what] += 1
			if what != "right":
				print("  case %d seed %d %s %s: was %s now %s, that place is now %s" % [c, world_seed, what, k, home[k], now.get(k, "-"), str(now.values().filter(func(v): return v.get_slice("|", 1) + v.get_slice("|", 2) == home[k].get_slice("|", 1) + home[k].get_slice("|", 2)))])
	print("RESULT walk %s fail=%d" % [str(sum), sum["WRONG"] + sum["ground"]])
	quit(1 if sum["WRONG"] + sum["ground"] > 0 else 0)
