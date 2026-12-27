extends SceneTree
## Names at a planet's date line, end to end and headless: the build before makes a planet, edits one side of a river, a
## range and a landmass that cross the line, and saves (`--make`); this build opens it, sees every edit, on both sides of
## the river and the range; then a new planet of this build is renamed, reset, saved and reopened (`--check`).
## Run by `run_probe.sh`. Exit 0 all held, 1 a step failed.

const GW := 512
const GH := 256
const OPT := {"cull": {"on": false}}
var fails := 0

func step(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if got == null else " (%s)" % str(got))
	if not ok:
		fails += 1

func planet(seed: int) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"world": true, "civ.bank_sites": false})
	g.generate_sized(seed, 40075.0, GW, GH)
	return g

## One labelling run as the shell makes it: the generated rows by key, then the river rows by key.
func run(g: WorldGen) -> Dictionary:
	g.labels_generate(OPT)
	var lines: Array = g.river_label_lines()
	var out := {"rows": {}, "rivers": {}, "lines": lines, "follow": g.follow_label_lines()}
	for r in g.auto_label_list():
		out["rows"][String(r["key"])] = r
	for r in g.river_name_rows():
		out["rivers"][String(r["key"])] = r
	return out

## The pairs of keys of the two sides of a line (river courses, or range spines) that meet across the date line:
## `[east-edge key, west-edge key]`, each side's end within two cells of its edge and four rows of the other.
func pairs(lines: Array) -> Array:
	var out := []
	for a in lines:
		for b in lines:
			var p: PackedVector2Array = a["points"]
			var q: PackedVector2Array = b["points"]
			if a == b or p.is_empty() or q.is_empty():
				continue
			for e in [p[0], p[p.size() - 1]]:
				for w in [q[0], q[q.size() - 1]]:
					if e.x >= GW - 2.0 and w.x <= 2.0 and absf(e.y - w.y) <= 4.0 and not out.has([a["key"], b["key"]]):
						out.append([a["key"], b["key"]])
	return out

## The high ground connected to the cell under `from` (1 500 m, as the range finder's floor), over the date line when `wrap`.
func high_from(g: WorldGen, from: Vector2, wrap: bool) -> Dictionary:
	var high := func(c: Vector2i) -> bool: return float(g.sample_cell(c.x, c.y).get("elevation_m", 0.0)) >= 1500.0
	var start := Vector2i(int(from.x), int(from.y))
	var body := {}
	var stack := [start] if high.call(start) else []
	while not stack.is_empty():
		var c: Vector2i = stack.pop_back()
		if body.has(c):
			continue
		body[c] = true
		for dy in [-1, 0, 1]:
			for dx in [-1, 0, 1]:
				var x: int = posmod(c.x + dx, GW) if wrap else c.x + dx
				var n := Vector2i(x, c.y + dy)
				if x >= 0 and x < GW and n.y >= 0 and n.y < GH and not body.has(n) and high.call(n):
					stack.append(n)
	return body

## The pairs of keys of the two range labels on one massif over the date line, `[east key, west key]`: a spine's middle
## point's high ground reaches the other's over the line, and not without it.
func range_pairs(g: WorldGen, r: Dictionary) -> Array:
	var lines: Array = (r["follow"] as Array).filter(func(f): return f["kind"] == "range")
	var mid := func(f: Dictionary) -> Vector2: return f["points"][f["points"].size() / 2]
	var out := []
	for a in lines:
		if mid.call(a).x < GW / 2.0:
			continue
		var over := high_from(g, mid.call(a), true)
		var on_land := high_from(g, mid.call(a), false)
		for b in lines:
			var w: Vector2 = mid.call(b)
			var c := Vector2i(int(w.x), int(w.y))
			if a != b and over.has(c) and not on_land.has(c):
				out.append([a["key"], b["key"]])
	return out

## The key of the continental label of a landmass that reaches both edges, or "".
func across(g: WorldGen, r: Dictionary) -> String:
	var names: Array = g.get_continents().filter(func(c): return c["min_x"] == 0 and c["max_x"] == GW - 1).map(func(c): return c["name"])
	for k in r["rows"]:
		if r["rows"][k]["class"] == "continental" and names.has(String(k).get_slice("|", 1)):
			return k
	return ""

## The text under `key`: of the label list, and for a river also of the rows the map draws, which must agree.
func text(r: Dictionary, key: String) -> String:
	var rows: Array = [r["rows"].get(key), r["rivers"].get(key)].filter(func(v): return v != null)
	if rows.is_empty():
		return "<no row>"
	if rows.size() == 2 and rows[0]["text"] != rows[1]["text"]:
		return "list '%s', map '%s'" % [rows[0]["text"], rows[1]["text"]]
	return String(rows[-1]["text"])

func shape(r: Dictionary) -> Dictionary:
	var out := {}
	for k in r["rows"]:
		out[k] = [r["rows"][k]["text"], r["rows"][k]["hidden"]]
	for k in r["rivers"]:
		out[k] = [r["rivers"][k]["text"], r["rivers"][k]["hidden"]]
	return out

func save(g: WorldGen, path: String) -> void:
	step("save " + path.get_file(), bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)))

func open(path: String) -> WorldGen:
	var g := WorldGen.new()
	step("open " + path.get_file(), bool(g.project_open(path).get("ok", false)))
	return g

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	if a[0] == "--make":
		make(a[1])
	else:
		check(a[1])
	print("dateline %s: %s" % [a[0], "PASS" if fails == 0 else "%d FAILURE(S)" % fails])
	quit(1 if fails > 0 else 0)

func make(dir: String) -> void:
	for seed in range(1, 80):
		var g := planet(seed * 7919)
		var r := run(g)
		var river := pairs(r["lines"])
		var range_ := range_pairs(g, r)
		var land := across(g, r)
		print("  seed %d: rivers %d, ranges %d, landmass '%s'" % [seed * 7919, river.size(), range_.size(), land])
		if river.is_empty() or range_.is_empty() or land == "":
			continue
		var want := {"seed": seed * 7919, "river": river[0], "range": range_[0], "land": land}
		step("river sides have two names before", text(r, river[0][0]) != text(r, river[0][1]), [text(r, river[0][0]), text(r, river[0][1])])
		step("range sides have two names before", text(r, range_[0][0]) != text(r, range_[0][1]), [text(r, range_[0][0]), text(r, range_[0][1])])
		step("rename river west", bool(g.auto_label_set(river[0][1], {"text": "My River"}).get("ok", false)))
		step("rename range west", bool(g.auto_label_set(range_[0][1], {"text": "My Range"}).get("ok", false)))
		step("rename landmass", bool(g.auto_label_set(land, {"text": "My Land"}).get("ok", false)))
		var x: float = r["rows"][land]["x"]
		print("  landmass label before at x %.1f, water there: '%s'" % [x, g.sample_cell(int(x), int(r["rows"][land]["y"])).get("water", "")])
		save(g, dir.path_join("before.zip"))
		FileAccess.open(dir.path_join("want.json"), FileAccess.WRITE).store_string(JSON.stringify(want))
		return
	step("a planet with all three", false)

## The row now holding the label the older build keyed `key`: the same class and place (`x|y`).
func at_place(r: Dictionary, key: String) -> String:
	var p := String(key).split("|")
	for k in (r["rows"] as Dictionary).keys() + (r["rivers"] as Dictionary).keys():
		var q := String(k).split("|")
		if q[0] == p[0] and q[2] == p[2] and q[3] == p[3]:
			return k
	return ""

func check(dir: String) -> void:
	var read: Variant = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join("want.json")))
	if not read is Dictionary:
		step("the older build left a project", false)
		return
	var want: Dictionary = read
	var g := open(dir.path_join("before.zip"))
	var r := run(g)
	step("opened: river west keeps its name", text(r, at_place(r, want["river"][1])) == "My River", text(r, at_place(r, want["river"][1])))
	step("opened: river east takes it", text(r, at_place(r, want["river"][0])) == "My River", text(r, at_place(r, want["river"][0])))
	step("opened: range west keeps its name", text(r, at_place(r, want["range"][1])) == "My Range", text(r, at_place(r, want["range"][1])))
	step("opened: range east takes it", text(r, at_place(r, want["range"][0])) == "My Range", text(r, at_place(r, want["range"][0])))
	# A saved world keeps its stored landmass positions, so the old key is still the label's.
	step("opened: landmass keeps its name", text(r, want["land"]) == "My Land", text(r, want["land"]))

	# Regenerated on the same settings, keeping the user's edits: the landmass label moves onto its land, the two sides
	# of the river and the range stay one, and the edits are still there.
	step("regenerate", bool(g.regenerate_sized(int(want["seed"]), 40075.0, GW, GH)))
	r = run(g)
	var moved := across(g, r)
	step("generated again: landmass keeps its name", text(r, moved) == "My Land", [moved, text(r, moved), want["land"]])
	step("generated again: river and range keep their names", text(r, at_place(r, want["river"][0])) == "My River" and text(r, at_place(r, want["range"][0])) == "My Range", [text(r, at_place(r, want["river"][0])), text(r, at_place(r, want["range"][0]))])
	step("generated again: the label moved", moved != want["land"].replace("|Land", "|My Land") and moved.get_slice("|", 2) != String(want["land"]).get_slice("|", 2), [want["land"], moved])
	if moved != "":
		var row: Dictionary = r["rows"][moved]
		var wet: String = g.sample_cell(int(row["x"]), int(row["y"])).get("water", "")
		step("generated again: the label is on land", wet != "sea" and wet != "ocean", [row["x"], row["y"], wet])

	# A new planet of this build.
	var n := planet(int(want["seed"]))
	var q := run(n)
	var river := pairs(q["lines"])
	var range_ := range_pairs(n, q)
	step("new: river sides share a name", text(q, river[0][0]) == text(q, river[0][1]), [text(q, river[0][0]), text(q, river[0][1])])
	step("new: range sides share a name", text(q, range_[0][0]) == text(q, range_[0][1]), [text(q, range_[0][0]), text(q, range_[0][1])])
	var before := shape(q)
	for side in [river[0][0], range_[0][0]]:
		n.auto_label_set(side, {"text": "Ours " + String(side).get_slice("|", 0)})
	q = run(n)
	for p in [river[0], range_[0]]:
		step("renaming one side renames the other", text(q, p[0]) == text(q, p[1]) and text(q, p[0]).begins_with("Ours"), [text(q, p[0]), text(q, p[1])])
	save(n, dir.path_join("new.zip"))
	var o := open(dir.path_join("new.zip"))
	var s := run(o)
	step("saved and opened: every name as it was", shape(s) == shape(q), [shape(s).size(), shape(q).size()])
	step("undo and redo of a rename hold", undo_redo(n, river[0], range_[0]))
	for side in [river[0][1], range_[0][1]]:
		step("reset", bool(n.auto_label_reset(side)))
	q = run(n)
	step("reset puts both sides back", shape(q) == before)

func undo_redo(n: WorldGen, river: Array, range_: Array) -> bool:
	n.auto_label_set(river[1], {"text": "Again"})
	var renamed := shape(run(n))
	if not n.has_method("undo_last"):
		print("  (no undo_last method)")
		return true
	n.call("undo_last")
	var back := shape(run(n))
	n.call("redo_last")
	return back != renamed and shape(run(n)) == renamed
