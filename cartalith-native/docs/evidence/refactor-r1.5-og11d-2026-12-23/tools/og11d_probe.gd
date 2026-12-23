extends SceneTree
## OG-11d end to end, headless: a planet made, edited and saved by the build before (`--make`), then opened, saved, generated
## again and turned by this one (`--check`), and a new planet of this build saved and reopened. Every edit of a lake label
## must stand on its own lake. Run by `run_og11d.sh`. Exit 0 all held, 1 a step failed.

const GW := 512
const GH := 256
## Small lakes are named too, so a map of this size has enough of them. Not under 8: a turn itself dries five cells of a lake at the
## old date line of this planet and cuts a seven-cell pool off it (README, "Found on the way"), which would take a name.
const OPT := {"enabled": {"water": true}, "cull": {"on": false}, "lake_min_cells": 8}
var fails := 0

func step(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if got == null else " (%s)" % str(got))
	if not ok:
		fails += 1

## The generated lake labels as the map draws them: `x|y` of the unedited label -> row, the river names left out.
func lakes(g: WorldGen) -> Dictionary:
	g.labels_generate(OPT)
	var out := {}
	for r in g.auto_label_list():
		if r["class"] == "water" and String(g.sample_cell(int(float(String(r["key"]).get_slice("|", 2))), int(float(String(r["key"]).get_slice("|", 3)))).get("water", "")) == "lake":
			out[String(r["key"]).split("|", true, 2)[2]] = r
	return out

func texts(l: Dictionary) -> Dictionary:
	var out := {}
	for k in l:
		out[k] = [l[k]["text"], l[k]["hidden"], snappedf(l[k]["x"], 0.01), l[k]["key"]]
	return out

func save(g: WorldGen, path: String) -> void:
	step("save " + path.get_file(), bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)))

func open(path: String) -> WorldGen:
	var g := WorldGen.new()
	step("open " + path.get_file(), bool(g.project_open(path).get("ok", false)))
	return g

func planet(seed: int) -> WorldGen:
	var g := WorldGen.new()
	# Without the town markers' table, which a debug build takes minutes for; it names no lake.
	g.set_params({"world": true, "civ.bank_sites": false})
	g.generate_sized(seed, 40075.0, GW, GH)
	return g

## The two labels of a lake that crosses the date line, `[west key, east key]`; empty when no such lake has just two.
func pair(g: WorldGen, l: Dictionary) -> Array:
	var wet := func(c: Vector2i) -> bool: return g.sample_cell(c.x, c.y).get("water", "") == "lake"
	for y in GH:
		if not (wet.call(Vector2i(0, y)) and wet.call(Vector2i(GW - 1, y))):
			continue
		var body := {Vector2i(0, y): true}
		var stack := [Vector2i(0, y)]
		while not stack.is_empty():
			var c: Vector2i = stack.pop_back()
			for d in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
				var n := Vector2i(posmod(c.x + d.x, GW), c.y + d.y)
				if n.y >= 0 and n.y < GH and not body.has(n) and wet.call(n):
					body[n] = true
					stack.append(n)
		var on: Array = l.keys().filter(func(k): return body.has(Vector2i(int(float(String(k).get_slice("|", 0))), int(float(String(k).get_slice("|", 1))))))
		if on.size() == 2:
			on.sort_custom(func(m, n): return float(String(m).get_slice("|", 0)) < float(String(n).get_slice("|", 0)))
			return on
	return []

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var dir := a[1]
	if a[0] == "--make":
		make(dir)
	else:
		check(dir)
	print("og11d %s: %s" % [a[0], "PASS" if fails == 0 else "%d FAILURE(S)" % fails])
	quit(1 if fails > 0 else 0)

func make(dir: String) -> void:
	for seed in range(1, 200):
		var g := planet(seed)
		var both := range(GH).any(func(y): return g.sample_cell(0, y).get("water", "") == "lake" and g.sample_cell(GW - 1, y).get("water", "") == "lake")
		if not both:
			continue
		var l := lakes(g)
		var p := pair(g, l)
		if p.is_empty() or l.size() < 8:
			continue
		var by_size := l.keys()
		by_size.erase(p[0])
		by_size.erase(p[1])
		var small: Array = by_size.slice(-4)
		step("rename the east half", bool(g.auto_label_set(l[p[1]]["key"], {"text": "Sea of Glass"})["ok"]))
		step("size the west half's label", bool(g.auto_label_set(l[p[0]]["key"], {"size": 40.0})["ok"]))
		step("rename a lake", bool(g.auto_label_set(l[small[0]]["key"], {"text": "Mine"})["ok"]))
		step("hide a lake", bool(g.auto_label_set(l[small[1]]["key"], {"hidden": true})["ok"]))
		step("move a lake's label", bool(g.auto_label_set(l[small[2]]["key"], {"x": 100.25, "y": 100.75})["ok"]))
		save(g, dir.path_join("old.ctl"))
		var f := FileAccess.open(dir.path_join("old.json"), FileAccess.WRITE)
		f.store_string(JSON.stringify({"seed": seed, "pair": p, "small": small, "lakes": texts(lakes(g))}))
		f.close()
		print("  seed %d, %d lake labels, over the line: %s" % [seed, l.size(), p])
		return
	step("a planet with a lake over the date line", false)

## The four edits, each on its own lake, where the labels are at `at` (a function from old place to new).
func edits(what: String, l: Dictionary, was: Dictionary, at: Callable) -> void:
	var s: Array = was["small"]
	step(what + ": the renamed lake", l.has(at.call(s[0])) and l[at.call(s[0])]["text"] == "Mine")
	step(what + ": the hidden lake", l.has(at.call(s[1])) and l[at.call(s[1])]["hidden"])
	step(what + ": the moved label", l.has(at.call(s[2])) and bool(l[at.call(s[2])]["edited"]) and absf(l[at.call(s[2])]["y"] - 100.75) < 0.001)
	step(what + ": the other lakes have no edit", l.values().filter(func(r): return r["edited"]).size() <= 5, l.values().filter(func(r): return r["edited"]).size())

func check(dir: String) -> void:
	var was: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join("old.json")))
	var here := func(k: String) -> String: return k
	var g := open(dir.path_join("old.ctl"))
	var l := lakes(g)
	step("an old project opens with every lake name, place and edit as it was", JSON.stringify(texts(l)) == JSON.stringify(was["lakes"]) or JSON.parse_string(JSON.stringify(texts(l))) == was["lakes"])
	save(g, dir.path_join("old_resaved.ctl"))
	step("and again after a save by this build", JSON.parse_string(JSON.stringify(texts(lakes(open(dir.path_join("old_resaved.ctl")))))) == was["lakes"])

	g.regenerate_sized(g.get_seed(), g.get_map_width_km(), GW, GH)
	l = lakes(g)
	edits("generated again", l, was, here)
	step("generated again: one name on both sides, the user's", l[was["pair"][0]]["text"] == "Sea of Glass" and l[was["pair"][1]]["text"] == "Sea of Glass", [l[was["pair"][0]]["text"], l[was["pair"][1]]["text"]])
	var shifted := 0
	for k in was["lakes"]:
		if l.has(k) and l[k]["key"] != was["lakes"][k][3]:
			shifted += 1
	step("premise: names shifted", shifted > 0, "%d of %d labels" % [shifted, was["lakes"].size()])
	var lost: Array = g.regenerate_unfitted().filter(func(r): return r["kind"] == "label")
	step("no label edit is without a place", lost.is_empty(), lost)
	save(g, dir.path_join("new.ctl"))
	step("saved and reopened: the same", texts(lakes(open(dir.path_join("new.ctl")))) == texts(l))

	# The old project turned, then generated again.
	g = open(dir.path_join("old.ctl"))
	lakes(g)
	var off := int(g.center_landmasses().get("offset", 0))
	var turned := func(k: String) -> String: return "%.2f|%s" % [fposmod(float(k.get_slice("|", 0)) - off, GW), k.get_slice("|", 1)]
	var after := lakes(g)
	edits("turned by %d" % off, after, was, turned)
	var waits := func() -> int: return g.regenerate_unfitted().filter(func(r): return r["kind"] == "label").size()
	step("turned: the other half's edit is in the waiting list", waits.call() == 1, g.regenerate_unfitted())
	step("turned: the lake is whole and has the user's name", after.values().filter(func(r): return r["text"] == "Sea of Glass").size() == 1)
	g.regenerate_sized(g.get_seed(), g.get_map_width_km(), GW, GH)
	l = lakes(g)
	edits("turned and generated again", l, was, turned)
	step("turned and generated again: the same labels as after the turn", texts(l) == texts(after))
	step("turned and generated again: the same edit waits", waits.call() == 1)

	# A new planet of this build: one name, a rename on both sides, one undo, turning renames nothing.
	g = planet(int(was["seed"]))
	l = lakes(g)
	var w: String = was["pair"][0]
	var e: String = was["pair"][1]
	step("new planet: one name on both sides", l[w]["text"] == l[e]["text"], l[w]["text"])
	var before := texts(l)
	save(g, dir.path_join("plain.ctl"))
	step("a new planet nobody edited reopens with the same names", texts(lakes(open(dir.path_join("plain.ctl")))) == before)
	g.auto_label_set(l[w]["key"], {"text": "Mirror"})
	step("a rename reaches both sides", lakes(g)[e]["text"] == "Mirror")
	g.undo_last()
	step("the undo is on the labels at once", g.auto_label_get(l[e]["key"])["text"] == l[e]["text"], g.auto_label_get(l[e]["key"])["text"])
	step("one undo takes it off both", texts(lakes(g)) == before)
	off = int(g.center_landmasses().get("offset", 0))
	after = lakes(g)
	# A lake whose label stands elsewhere now is one the date line cut before or cuts now: it is asked for by name alone.
	var other := []
	for k in l:
		var t: String = turned.call(k)
		if after[t]["text"] != l[k]["text"] if after.has(t) else after.values().filter(func(r): return r["text"] == l[k]["text"]).is_empty():
			other.append([k, l[k]["text"], t, after[t]["text"] if after.has(t) else "-"])
	step("turned by %d: every lake keeps its name" % off, other.is_empty(), other)
	step("turned: and so does the lake over the line", after.values().filter(func(r): return r["text"] == l[w]["text"]).size() == 1)
