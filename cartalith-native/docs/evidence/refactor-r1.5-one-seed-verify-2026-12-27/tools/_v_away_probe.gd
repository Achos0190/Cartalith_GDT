extends SceneTree
## Independent check: notes on provinces and landmasses that go away and come back, over restarts. Scratch only.
## -- --phase 1|2|3 --out DIR [--seeds a,b]. A "WRONG" line: a note's id now names another province / landmass.

var fails := 0
var out := ""
const KM := 800.0

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _init() -> void:
	out = _arg("--out", "")
	var phase := int(_arg("--phase", "1"))
	for s in _arg("--seeds", "24601,7,4242,99,11,31415").split(","):
		var d := out.path_join(s)
		DirAccess.make_dir_recursive_absolute(d.path_join("vault"))
		call("phase%d" % phase, int(s), d)
	print("RESULT vaway phase%d fail=%d" % [phase, fails])
	quit(1 if fails > 0 else 0)

## {"province:3": "x,y"} and {"continent:1": "cells,minx,miny,maxx,maxy"} of the world as it is.
func _regions(g: WorldGen) -> Dictionary:
	var d := {}
	var t: Array = g.get_settlements()
	for p in g.get_provinces():
		var seat: Dictionary = t[p["capital_settlement_index"]]
		d["province:%d" % int(p["id"])] = "%d|%s|%d,%d" % [int(seat["tid"]), seat["name"], int(seat["x"]), int(seat["y"])]
	for c in g.get_continents():
		d["continent:%d" % int(c["id"])] = "%d,%d,%d,%d,%d" % [c["cells"], c["min_x"], c["min_y"], c["max_x"], c["max_y"]]
	return d

func _notes(g: WorldGen, keys: Array) -> void:
	for k in keys:
		var p: PackedStringArray = String(k).split(":")
		if not bool(g.vault_attach(p[0], int(p[1]), "note on %s" % k, "Note.md", "").get("ok", false)):
			fails += 1
			print("  FAIL attach ", k)

func _connect(g: WorldGen, d: String) -> void:
	var f := FileAccess.open(d.path_join("vault/Note.md"), FileAccess.WRITE)
	f.store_string("# Note\n")
	f.close()
	g.vault_connect(d.path_join("vault"), "v")

## A province is the same one when its seat is the same settlement (tid); a landmass when its shape is.
func _same(k: String, a: String, b: String) -> bool:
	return a.get_slice("|", 0) == b.get_slice("|", 0) if k.begins_with("province") else a == b

## Every note against what it was written on.
func _check(g: WorldGen, d: String, at: String) -> void:
	var oracle: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(d.path_join("oracle.json")))
	var now := _regions(g)
	var n := {"province": [0, 0, 0, 0], "continent": [0, 0, 0, 0]}  # attached, detached, WRONG, detached though present
	var wrong := []
	for k in oracle["notes"]:
		var p: PackedStringArray = String(k).split(":")
		var row: Array = n[p[0]]
		if g.vault_links_for(p[0], int(p[1])).is_empty():
			fails += 1
			print("  FAIL link gone ", k)
		if now.has(k):
			if _same(k, now[k], oracle["notes"][k]):
				row[0] += 1
			else:
				row[2] += 1
				wrong.append("%s was %s now %s" % [k, oracle["notes"][k], now[k]])
		else:
			row[1] += 1
			if "--detail" in OS.get_cmdline_user_args() and at.begins_with("BACK"):
				wrong.append("detached %s was %s; now %s" % [k, oracle["notes"][k], str(now)])
				wrong.append("unfitted %s" % str(g.regenerate_unfitted()))
				wrong.append("seats %s" % str(g.get_settlements().map(func(s): return "%d|%s|%d,%d" % [int(s["tid"]), s["name"], int(s["x"]), int(s["y"])])))
			for other in now:
				if String(other).begins_with(p[0]) and _same(k, now[other], oracle["notes"][k]):
					row[3] += 1
					wrong.append("%s present as %s but not given back" % [k, other])
	var listed := 0
	for r in g.regenerate_unfitted():
		if r["kind"] == "link":
			listed += 1
	print("  %s %-10s prov att/det/WRONG/missed=%s cont=%s listed=%d name=%s" % [d.get_file(), at, str(n["province"]), str(n["continent"]), listed, g.get_world_name()])
	for w in wrong:
		print("    ", w)
	if g.get_world_name() != oracle["name"]:
		fails += 1
		print("  FAIL name")

func _save(g: WorldGen, p: String) -> void:
	if not bool(g.project_save_with_documents(p, g.project_engine_built_documents()).get("ok", false)):
		fails += 1
		print("  FAIL save ", p)

func _open(p: String) -> WorldGen:
	var g := WorldGen.new()
	var r: Dictionary = g.project_open(p)
	if not bool(r.get("ok", false)):
		fails += 1
		print("  FAIL open ", p, " ", r.get("error", ""))
	return g

func _regen(g: WorldGen, params: Dictionary) -> void:
	g.set_params(params)
	if g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()) != true:
		fails += 1
		print("  FAIL regenerate")

func phase1(seed_value: int, d: String) -> void:
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.generate_sized(seed_value, KM, 256, 164)
	_connect(g, d)
	g.set_world_name("Eldra%d" % seed_value)
	var notes := _regions(g)
	_notes(g, notes.keys())
	var f := FileAccess.open(d.path_join("oracle.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify({"notes": notes, "name": g.get_world_name(), "lat": g.get_params()["climate.lat_n"], "sea": g.get_params()["sea_level"]}))
	f.close()
	_save(g, d.path_join("home.ctl"))
	_regen(g, {})
	_check(g, d, "same")
	_regen(g, {"climate.lat_n": float(g.get_params()["climate.lat_n"]) + 25.0})
	_check(g, d, "away1")
	_save(g, d.path_join("away.ctl"))

func phase2(seed_value: int, d: String) -> void:
	var g := _open(d.path_join("away.ctl"))
	_connect(g, d)
	_check(g, d, "reopened")
	_regen(g, {"sea_level": 0.45})
	_check(g, d, "away2-sea")
	g.recompute_civilisation()
	_check(g, d, "recompute")
	g.civ_populate_keep()
	_check(g, d, "populate")
	_save(g, d.path_join("away2.ctl"))

func phase3(seed_value: int, d: String) -> void:
	var g := _open(d.path_join("away2.ctl"))
	_connect(g, d)
	var o: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(d.path_join("oracle.json")))
	_check(g, d, "reopened2")
	_regen(g, {"climate.lat_n": o["lat"], "sea_level": o["sea"]})
	_check(g, d, "BACK")
	g.recompute_civilisation()
	_check(g, d, "back+rec")

func _home(g: WorldGen, d: String) -> Dictionary:
	var o: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(d.path_join("oracle.json")))
	return {"climate.lat_n": o["lat"], "sea_level": o["sea"]}

## From the save made while away, in a new process: the dial straight back; a second change first (sea, climate), with a
## save and reopen in the middle of it; a recompute or an Auto-populate while away.
func phase4(_seed_value: int, d: String) -> void:
	for how in ["plain", "sea", "lat2", "recompute", "populate"]:
		var g := _open(d.path_join("away.ctl"))
		_connect(g, d)
		if how == "sea":
			_regen(g, {"sea_level": 0.45})
		if how == "lat2":
			_regen(g, {"climate.lat_n": float(g.get_params()["climate.lat_n"]) - 50.0})
		if how == "recompute":
			g.recompute_civilisation()
		if how == "populate":
			g.civ_populate_keep()
		if how != "plain":
			_check(g, d, how)
			_save(g, d.path_join(how + ".ctl"))
			g = _open(d.path_join(how + ".ctl"))
			_connect(g, d)
		_regen(g, _home(g, d))
		_check(g, d, "BACK-" + how)

## A save from before this change (no away entry), opened and taken away and back.
func phase5(_seed_value: int, d: String) -> void:
	var src := _arg("--old", "")
	var g := _open(src)
	_connect(g, d)
	g.set_world_name("Old")
	if "--settled" in OS.get_cmdline_user_args():
		_regen(g, {})
	var notes := _regions(g)
	_notes(g, notes.keys())
	var f := FileAccess.open(d.path_join("oracle.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify({"notes": notes, "name": "Old", "lat": g.get_params()["climate.lat_n"], "sea": g.get_params()["sea_level"]}))
	f.close()
	_regen(g, {})
	_check(g, d, "old-regen")
	var home := _home(g, d)
	_regen(g, {"climate.lat_n": float(g.get_params()["climate.lat_n"]) + 25.0})
	_check(g, d, "old-away")
	_save(g, d.path_join("away.ctl"))
	g = _open(d.path_join("away.ctl"))
	_connect(g, d)
	_regen(g, home)
	_check(g, d, "old-BACK")

## Which step of the second change loses the ids for good.
func phase6(_seed_value: int, d: String) -> void:
	for how in _arg("--hows", "sea+recompute,sea+populate,recompute+populate,populate+sea").split(","):
		var g := _open(d.path_join("away.ctl"))
		_connect(g, d)
		for step in how.split("+"):
			if step == "sea":
				_regen(g, {"sea_level": 0.45})
			if step == "recompute":
				g.recompute_civilisation()
			if step == "populate":
				g.civ_populate_keep()
			_check(g, d, how + ":" + step)
		var doc := _doc(g, d.path_join(how + ".ctl"))
		print("    away_provinces=", doc.get("away_provinces"), " away_landmasses=", doc.get("away_landmasses"))
		g = _open(d.path_join(how + ".ctl"))
		_connect(g, d)
		_regen(g, _home(g, d))
		_check(g, d, "BACK-" + how)

func _doc(g: WorldGen, p: String) -> Dictionary:
	_save(g, p)
	var z := ZIPReader.new()
	z.open(p)
	var doc: Dictionary = JSON.parse_string(z.read_file("entities/settlements.json").get_string_from_utf8())
	z.close()
	return doc
