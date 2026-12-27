extends SceneTree
## Independent check of `PlaceRecord::homes`: can a note end on another town, province or landmass than the one it was
## written on? Each step is its own process (a save, a restart, a reopen between every two worlds).
## -- --step make|walk|home --out DIR --seeds a,b [--k 1|2] [--dlat 25] [--dsea 0.0] [--add] [--del] [--seats] [--names] [--turn]
## Every note's label is what it was written on, so after any number of worlds the link itself says where it belongs.
## settlement: "generated name|x,y"; province: the seat's; continent: "cells,minx,miny,maxx,maxy".

const KM := 800.0
var out := ""
var tally := {}

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _has(n: String) -> bool:
	return n in OS.get_cmdline_user_args()

func _init() -> void:
	out = _arg("--out", "")
	var step := _arg("--step", "make")
	for s in _arg("--seeds", "99").split(","):
		var d := out.path_join(s)
		DirAccess.make_dir_recursive_absolute(d.path_join("vault"))
		call("step_" + step, int(s), d)
	print("RESULT vhomes %s %s" % [step, str(tally)])
	quit(0)

func _count(k: String) -> void:
	tally[k] = int(tally.get(k, 0)) + 1

## {"settlement:12": ident, "province:3": ident, "continent:1": ident} of the open world.
func _now(g: WorldGen) -> Dictionary:
	var d := {}
	var t: Array = g.get_settlements()
	for s in t:
		d["settlement:%d" % int(s["tid"])] = "%s|%d,%d" % [s["name"], int(s["x"]), int(s["y"])]
	for p in g.get_provinces():
		var s: Dictionary = t[p["capital_settlement_index"]]
		d["province:%d" % int(p["id"])] = "%s|%d,%d" % [s["name"], int(s["x"]), int(s["y"])]
	for c in g.get_continents():
		d["continent:%d" % int(c["id"])] = "%d,%d,%d,%d,%d" % [c["cells"], c["min_x"], c["min_y"], c["max_x"], c["max_y"]]
	return d

func _attach(g: WorldGen, o: Dictionary, key: String, ident: String, when: String) -> void:
	var p := key.split(":")
	## A file of its own for every note: the same file attached again is the same link, relabelled.
	var rel := "%s_%s_%s.md" % [when, p[0], p[1]]
	var f := FileAccess.open(o["vault"].path_join(rel), FileAccess.WRITE)
	f.store_string("# Note\n")
	f.close()
	var r: Dictionary = g.vault_attach(p[0], int(p[1]), "%s#%s" % [when, ident], rel, "")
	if not bool(r.get("ok", false)):
		_count("FAIL attach")
		return
	o["keys"][key] = true

func _connect(g: WorldGen, d: String) -> void:
	var f := FileAccess.open(d.path_join("vault/Note.md"), FileAccess.WRITE)
	f.store_string("# Note\n")
	f.close()
	g.vault_connect(d.path_join("vault"), "v")

func _save(g: WorldGen, d: String, name: String, o: Dictionary) -> void:
	if not bool(g.project_save_with_documents(d.path_join(name), g.project_engine_built_documents()).get("ok", false)):
		_count("FAIL save")
	var f := FileAccess.open(d.path_join("oracle.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(o))
	f.close()

func _oracle(d: String) -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(d.path_join("oracle.json")))

func _open(d: String, name: String) -> WorldGen:
	var g := WorldGen.new()
	if not bool(g.project_open(d.path_join(name)).get("ok", false)):
		_count("FAIL open")
	_connect(g, d)
	return g

func _regen(g: WorldGen, lat: float, sea: float) -> void:
	g.set_params({"climate.lat_n": lat, "sea_level": sea})
	if g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()) != true:
		_count("FAIL regenerate")

func step_make(seed_value: int, d: String) -> void:
	var g := WorldGen.new()
	var params := {"tect.plates": 9}
	if _has("--turn"):
		params["world"] = true
	g.set_params(params)
	g.generate_sized(seed_value, KM, 256, 164)
	_connect(g, d)
	if _has("--names"):
		var r: Dictionary = g.ns_rename_all(g.civ_culture_vocabulary()[0] if g.has_method("civ_culture_vocabulary") else "imperial", true)
		if not bool(r.get("ok", false)):
			print("  rename all refused: ", r.get("reason", ""))
	var o := {"lat": g.get_params()["climate.lat_n"], "sea": g.get_params()["sea_level"], "keys": {}, "deleted": [], "vault": d.path_join("vault")}
	var now := _now(g)
	for k in now:
		_attach(g, o, k, now[k], "home")
	_save(g, d, "w0.ctl", o)

func step_walk(seed_value: int, d: String) -> void:
	var k := int(_arg("--k", "1"))
	var o := _oracle(d)
	var g := _open(d, "w%d.ctl" % (k - 1))
	_regen(g, float(o["lat"]) + float(_arg("--dlat", "25")), float(o["sea"]) + float(_arg("--dsea", "0")))
	if _has("--turn"):
		var t: Dictionary = g.center_landmasses()
		print("  %d turned by %s %s" % [seed_value, str(t.get("offset")), str(t.get("reason", ""))])
		if int(t.get("offset", 0)) != 0:
			_count("turned")
	var now := _now(g)
	## Every region or town that is not what a note of this key was written on: a new note, on what is there now.
	if _has("--add"):
		for key in now:
			if not o["keys"].has(key):
				continue
			var p: PackedStringArray = String(key).split(":")
			var labels: Array = g.vault_links_for(p[0], int(p[1])).map(func(l): return String(l["entity_label"]).get_slice("#", 1))
			if not labels.any(func(x): return _same(p[0], x, now[key])):
				print("  %d add on %s now %s (had %s)" % [seed_value, key, now[key], str(labels)])
				_attach(g, o, key, now[key], "away%d" % k)
				_count("added " + p[0])
	if _has("--del"):
		var seen := 0
		for key in o["keys"]:
			var p: PackedStringArray = String(key).split(":")
			seen += 1
			if seen % 5 != 0:
				continue
			for l in g.vault_links_for(p[0], int(p[1])):
				g.vault_detach(String(l["link_id"]))
				o["deleted"].append(String(l["link_id"]))
				_count("deleted")
	## A seat town that carries a province note is deleted, or moved (deleted and dropped two cells on, same name).
	if _has("--seats"):
		var t: Array = g.get_settlements()
		var provinces: Array = g.get_provinces()
		if not provinces.is_empty():
			var p: Dictionary = provinces[(seed_value + k) % provinces.size()]
			var i := int(p["capital_settlement_index"])
			var s: Dictionary = t[i]
			var how := "moved" if (seed_value % 2) == 0 else "deleted"
			if g.civ_delete_settlement(i) and how == "moved":
				g.civ_drop_settlement(float(s["x"]) + 2.0, float(s["y"]), "city", int(s["faction"]), String(s["name"]), false)
			print("  %d seat of province %d (%s) %s" % [seed_value, int(p["id"]), s["name"], how])
			_count("seat " + how)
	_save(g, d, "w%d.ctl" % k, o)

func _same(kind: String, a: String, b: String) -> bool:
	return a == b if kind == "continent" else a.get_slice("|", 0) == b.get_slice("|", 0)

func _cells(a: String, b: String) -> String:
	var p := a.get_slice("|", 1).split(",")
	var q := b.get_slice("|", 1).split(",")
	return "%.0f cells apart" % Vector2(int(p[0]) - int(q[0]), int(p[1]) - int(q[1])).length()

func step_home(seed_value: int, d: String) -> void:
	var k := int(_arg("--k", "3"))
	var o := _oracle(d)
	var g := _open(d, "w%d.ctl" % (k - 1))
	_regen(g, float(o["lat"]), float(o["sea"]))
	var now := _now(g)
	for key in o["keys"]:
		var p: PackedStringArray = String(key).split(":")
		for l in g.vault_links_for(p[0], int(p[1])):
			if String(l["link_id"]) in o["deleted"]:
				_count("FAIL deleted note is back")
			var lab := String(l["entity_label"])
			var when := "home" if lab.begins_with("home") else "away"
			var written := lab.get_slice("#", 1)
			if not now.has(key):
				_count("%s-%s off" % [when, p[0]])
				print("  %d off %s written %s on %s" % [seed_value, key, when, written])
			elif _same(p[0], written, now[key]):
				_count("%s-%s right" % [when, p[0]])
				if p[0] != "continent" and written != now[key]:
					print("  %d moved %s written %s on %s, now %s" % [seed_value, key, when, written, now[key]])
			else:
				_count("%s-%s WRONG" % [when, p[0]])
				print("  %d WRONG %s written %s on %s, now %s %s" % [seed_value, key, when, written, now[key], "" if p[0] == "continent" else _cells(written, now[key])])
	_save(g, d, "home.ctl", o)
