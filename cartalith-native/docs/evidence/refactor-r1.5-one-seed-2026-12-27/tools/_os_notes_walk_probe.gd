extends SceneTree
## Random walks with notes (owner's rule, 2026-12-27: a note never silently attaches to a different place).
## -- --out DIR [--cases 48] [--only N] [--seeds 99,654]
## Each case: a world, notes on towns, provinces and landmasses, then five steps (two or three dial changes away, sometimes
## back in between, and home), each a regenerate, sometimes with a recompute or Auto-populate after it. In every world notes
## are written on whatever is there now, some are edited, some deleted, and a town is renamed or deleted; between any two
## steps the project is saved and opened again in a new engine. After every step and every reopen, for every note:
##   WRONG    it opens on a place that is not the one it was written on (nor, when edited since, the one it was edited on);
##   unlisted it opens on nothing and the waiting list does not say so;
##   ghost    it was deleted and is back.
## The same place: the same cell, or the same name within the planner's stop radius, by the seat for a province; for a
## landmass the same shape. A town's own renames only add to the generated name, so the comparison is of the first part.
## At home every note written there must be on its place again, except one whose town was deleted on the way.
## A note is known by its file, so the check does not read what the engine stored about the place.

const RADIUS := 3.0   # `jp_stop_radius_cells(256)`
var out := ""
var sum := {"checked": 0, "on": 0, "off": 0, "WRONG": 0, "unlisted": 0, "ghost": 0, "home off": 0, "FAIL": 0}
var notes := {}       # file name -> {key, places: [ident], home, gone}
var rng := RandomNumberGenerator.new()
var made := 0
var tag := ""
## The towns as they were listed before one was deleted: until the layer is computed again a province still counts its seat in
## that list (`regen_keep::PlaceRecord::seat_order`; `get_provinces` hands the old index on).
var listed_before := []
## At home: {province's key: the town id of its seat}.
var home_seat := {}

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

## key -> what is there now: "name|x,y" of the town or the seat, or the landmass' shape.
func _now(g: WorldGen) -> Dictionary:
	var d := {}
	var t: Array = g.get_settlements()
	for s in t:
		d["settlement:%d" % int(s["tid"])] = "%s|%d,%d" % [s["name"], int(s["x"]), int(s["y"])]
	for p in g.get_provinces():
		var s: Dictionary = (listed_before if not listed_before.is_empty() else t)[p["capital_settlement_index"]]
		d["province:%d" % int(p["id"])] = "%s|%d,%d" % [s["name"], int(s["x"]), int(s["y"])]
	for c in g.get_continents():
		d["continent:%d" % int(c["id"])] = "%d,%d,%d,%d,%d" % [c["cells"], c["min_x"], c["min_y"], c["max_x"], c["max_y"]]
	return d

func _same(a: String, b: String) -> bool:
	if a == b or not "|" in a:
		return a == b
	var p := a.get_slice("|", 1).split_floats(",")
	var q := b.get_slice("|", 1).split_floats(",")
	var d := Vector2(p[0] - q[0], p[1] - q[1]).length()
	return d == 0.0 or (a.get_slice("|", 0).get_slice(" the ", 0) == b.get_slice("|", 0).get_slice(" the ", 0) and d < RADIUS)

func _write(g: WorldGen, key: String, ident: String, home: bool) -> void:
	made += 1
	var rel := "n%d.md" % made
	_file(rel, "# Note\n")
	var p := key.split(":")
	if not bool(g.vault_attach(p[0], int(p[1]), ident, rel, "").get("ok", false)):
		_fail("attach %s" % key)
		return
	notes[rel] = {"key": key, "places": [ident], "home": home, "gone": false}

func _file(rel: String, text: String) -> void:
	var f := FileAccess.open(out.path_join("vault").path_join(rel), FileAccess.WRITE)
	f.store_string(text)
	f.close()

func _fail(what: String) -> void:
	sum["FAIL"] += 1
	print("  FAIL %s %s" % [tag, what])

## The link of each file: {rel: link}.
func _links(g: WorldGen) -> Dictionary:
	var d := {}
	var keys := {}
	for n in notes.values():
		keys[n["key"]] = true
	for key in keys:
		var p: PackedStringArray = String(key).split(":")
		for l in g.vault_links_for(p[0], int(p[1])):
			d[String(l["path"])] = l
	return d

func _check(g: WorldGen, when: String, at_home: bool) -> void:
	var now := _now(g)
	var links := _links(g)
	var listed := {}
	for r in g.regenerate_unfitted():
		if r["kind"] == "link":
			listed[String(r["id"])] = true
	for rel in notes:
		var n: Dictionary = notes[rel]
		if n["gone"]:
			if links.has(rel):
				sum["ghost"] += 1
				print("  %s %s ghost %s" % [tag, when, rel])
			continue
		sum["checked"] += 1
		if not links.has(rel):
			_fail("%s: %s lost" % [when, rel])
		elif not now.has(n["key"]):
			sum["off"] += 1
			if not listed.has(String(links[rel]["link_id"])):
				sum["unlisted"] += 1
				print("  %s %s unlisted %s %s" % [tag, when, n["key"], str(n["places"])])
			if at_home and n["home"]:
				sum["home off"] += 1
				print("  %s %s home note off %s %s" % [tag, when, n["key"], str(n["places"])])
		else:
			sum["on"] += 1
			for place in n["places"]:
				if not _same(place, now[n["key"]]):
					sum["WRONG"] += 1
					print("  %s %s WRONG %s written on %s, opens on %s" % [tag, when, n["key"], place, now[n["key"]]])

func _pick(a: Array, n: int) -> Array:
	var b := a.duplicate()
	var r := []
	while r.size() < n and not b.is_empty():
		r.append(b.pop_at(rng.randi_range(0, b.size() - 1)))
	return r

## What a user does in one world: writes, edits, deletes, renames, removes.
func _live(g: WorldGen, home: bool) -> void:
	var now := _now(g)
	for kind in [["settlement", 6], ["province", 3], ["continent", 2]]:
		var keys := now.keys().filter(func(k): return k.begins_with(kind[0]))
		for k in keys if home else _pick(keys, kind[1]):
			_write(g, k, now[k], home)
	if home:
		return
	var links := _links(g)
	var here := notes.keys().filter(func(r): return not notes[r]["gone"] and now.has(notes[r]["key"]))
	for rel in _pick(here, 3):
		## Edited: other text, and attached again from the panel of what it opens on now.
		var n: Dictionary = notes[rel]
		_file(rel, "# Note\nedited %d\n" % rng.randi())
		var p: PackedStringArray = String(n["key"]).split(":")
		g.vault_attach(p[0], int(p[1]), now[n["key"]], rel, "")
		n["places"].append(now[n["key"]])
	for rel in _pick(notes.keys().filter(func(r): return not notes[r]["gone"] and links.has(r)), 3):
		if not g.vault_detach(String(links[rel]["link_id"])):
			_fail("detach %s" % rel)
		notes[rel]["gone"] = true
	var t: Array = g.get_settlements()
	if t.size() > 4 and rng.randf() < 0.5:
		var i := rng.randi_range(0, t.size() - 1)
		if not " the " in String(t[i]["name"]):
			g.civ_edit_settlement(i, {"name": "%s the %d" % [t[i]["name"], rng.randi_range(1, 99)]})
	if t.size() > 8 and rng.randf() < 0.25:
		_delete(g, rng.randi_range(0, t.size() - 1))

func _delete(g: WorldGen, i: int) -> void:
	var t: Array = g.get_settlements()
	var tid := int(t[i]["tid"])
	var seat_of := g.get_provinces().filter(func(p): return int(p["capital_settlement_index"]) == i).map(func(p): return "province:%d" % int(p["id"]))
	listed_before = t.duplicate(true)
	g.civ_delete_settlement(i)
	## Its notes, and its province's (here, and the one it is the seat of at home), may stay off for good.
	for n in notes.values():
		if n["key"] == "settlement:%d" % tid or n["key"] in seat_of or home_seat.get(n["key"], -1) == tid:
			n["home"] = false

## A province loses its seat, the layer is computed again, and then the province that came instead loses its own. The second
## pass numbers the provinces once more: the first one's number, with a note on it, must go to nobody.
func _two_seats_gone(g: WorldGen, when: String) -> void:
	g.recompute_civilisation()
	listed_before = []
	for k in 2:
		var last: Dictionary = {}
		for p in g.get_provinces():
			if last.is_empty() or int(p["id"]) > int(last["id"]):
				last = p
		if last.is_empty() or g.get_settlements().size() < 8:
			return
		var key := "province:%d" % int(last["id"])
		_write(g, key, _now(g)[key], false)
		_delete(g, int(last["capital_settlement_index"]))
		g.recompute_civilisation()
		listed_before = []
		_check(g, "%s, seat %d gone" % [when, k + 1], false)

func _reopen(g: WorldGen) -> WorldGen:
	var path := out.path_join("walk.ctl")
	if not bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)):
		_fail("save")
	var n := WorldGen.new()
	if not bool(n.project_open(path).get("ok", false)):
		_fail("open")
	n.vault_connect(out.path_join("vault"), "v")
	return n

func _init() -> void:
	out = _arg("--out", "")
	DirAccess.make_dir_recursive_absolute(out.path_join("vault"))
	var fixed := _arg("--seeds", "99,654").split(",")
	for c in int(_arg("--cases", "48")):
		rng.seed = 20261227 + c
		if _arg("--only", str(c)) != str(c):
			continue
		notes.clear()
		listed_before = []
		var world_seed := int(fixed[c]) if c < fixed.size() else rng.randi_range(1, 99999)
		tag = "case %d seed %d" % [c, world_seed]
		var g := WorldGen.new()
		g.set_params({"tect.plates": 9 if c < fixed.size() else rng.randi_range(6, 12)})
		g.generate_sized(world_seed, 800.0, 256, 164)
		g.vault_connect(out.path_join("vault"), "v")
		var lat := float(g.get_params()["climate.lat_n"])
		var sea := float(g.get_params()["sea_level"])
		var walk := []
		for i in 4:
			walk.append([rng.randf_range(-40.0, 40.0), rng.randf_range(-0.06, 0.06) if rng.randf() < 0.4 else 0.0])
			if rng.randf() < 0.25:
				walk[-1] = [0.0, 0.0]
		if c < fixed.size():
			walk = [[25.0, 0.0], [-25.0, 0.0]]   ## The checker's own two steps.
		walk.append([0.0, 0.0])
		home_seat = {}
		for p in g.get_provinces():
			home_seat["province:%d" % int(p["id"])] = int(g.get_settlements()[p["capital_settlement_index"]]["tid"])
		_live(g, true)
		for i in walk.size():
			g = _reopen(g)
			_check(g, "world %d reopened" % i, false)
			g.set_params({"climate.lat_n": lat + walk[i][0], "sea_level": sea + walk[i][1]})
			if g.regenerate_sized(world_seed, 800.0, 256, 164) != true:
				_fail("regenerate")
			listed_before = []
			var last := i == walk.size() - 1
			_check(g, "world %d" % (i + 1), last)
			if last:
				break
			var also := rng.randi_range(0, 3) if c >= fixed.size() else 0
			if also == 1:
				g.recompute_civilisation()
				_check(g, "world %d recomputed" % (i + 1), false)
			elif also == 2:
				g.civ_populate_keep()
				_check(g, "world %d populated" % (i + 1), false)
			_live(g, false)
			_check(g, "world %d lived in" % (i + 1), false)
			if rng.randf() < 0.3:
				_two_seats_gone(g, "world %d" % (i + 1))
		_check(_reopen(g), "home reopened", true)
	var bad: int = sum["WRONG"] + sum["unlisted"] + sum["ghost"] + sum["home off"] + sum["FAIL"]
	print("RESULT notes walk %s bad=%d" % [str(sum), bad])
	quit(1 if bad > 0 else 0)
