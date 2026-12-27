extends SceneTree
## Verifier: edits, locks, styles and hidden state on either half of a date-line river or range and on a moved landmass,
## through open, regenerate, save and reopen. `--make` runs on the base library, `--check` on the branch's.
## args: <mode> <dir> <seed>...
const GW := 512
const GH := 256
var fails := 0

func say(what: String, ok: bool, got: Variant = null) -> void:
	print("  OK   " if ok else "  FAIL ", what, "" if got == null else "  " + str(got))
	if not ok:
		fails += 1

func planet(seed: int) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"world": true})
	g.generate_sized(seed, 40075.0, GW, GH)
	return g

func run(g: WorldGen) -> Dictionary:
	var res: Dictionary = g.labels_generate({"cull": {"on": false}})
	var lines: Array = g.river_label_lines()
	var rows := {}
	var render := {}
	for r in g.labels_render_list():
		render[String(r.get("key", ""))] = r
	for r in g.auto_label_list():
		var k := String(r["key"])
		rows[k] = {"text": r["text"], "hidden": r["hidden"], "size": r.get("size", 0), "color": str(r.get("color", "")),
			"class": r["class"], "x": r["x"], "y": r["y"], "locked": bool(render.get(k, {}).get("locked", false))}
	for r in g.river_name_rows():
		var k := String(r["key"])
		if rows.has(k):
			rows[k]["drawn"] = [r["text"], r["hidden"], r["size"]]
	return {"rows": rows, "lines": lines, "follow": g.follow_label_lines(), "dropped": res.get("locks_dropped", -1)}

## A row by the class and place of an older key.
func at(q: Dictionary, key: String) -> Dictionary:
	var p := key.split("|")
	for k in q["rows"]:
		var s := String(k).split("|")
		if s[0] == p[0] and s[2] == p[2] and s[3] == p[3]:
			var d: Dictionary = (q["rows"][k] as Dictionary).duplicate()
			d["key"] = k
			return d
	return {}

func key_of(q: Dictionary, key: String) -> String:
	return at(q, key).get("key", "")

## [east key, west key] of the line labels of two pieces of ONE river cut at the line: consecutive `get_rivers(1)` runs
## whose traced ends are adjacent across it.
func river_pairs(g: WorldGen, q: Dictionary) -> Array:
	var by_mouth := {}
	for l in q["lines"]:
		var p := String(l["key"]).split("|")
		by_mouth[p[1] + "|" + p[2] + "|" + p[3]] = l["key"]
	var rv: Array = g.get_rivers(1)
	var out := []
	var key := func(r: Dictionary) -> String:
		return by_mouth.get("%s|%.2f|%.2f" % [r.get("name", ""), r["mouth_x"] + 0.5, r["mouth_y"] + 0.5], "")
	for i in range(1, rv.size()):
		var a: Dictionary = rv[i - 1]
		var b: Dictionary = rv[i]
		var ax: int = a["mouth_x"]
		var bx: int = b["head_x"]
		if not ((ax == 0 and bx == GW - 1) or (ax == GW - 1 and bx == 0)) or absi(int(a["mouth_y"]) - int(b["head_y"])) > 1:
			continue
		var ka: String = key.call(a)
		var kb: String = key.call(b)
		if ka != "" and kb != "":
			out.append([ka, kb] if ax == GW - 1 else [kb, ka])
	return out

func high(g: WorldGen, c: Vector2i) -> bool:
	return float(g.sample_cell(c.x, c.y).get("elevation_m", 0.0)) >= 1500.0

func body(g: WorldGen, start: Vector2i, wrap: bool) -> Dictionary:
	var out := {}
	var stack := [start]
	while not stack.is_empty():
		var c: Vector2i = stack.pop_back()
		if out.has(c):
			continue
		out[c] = true
		for dy in [-1, 0, 1]:
			for dx in [-1, 0, 1]:
				var x: int = posmod(c.x + dx, GW) if wrap else c.x + dx
				var n := Vector2i(x, c.y + dy)
				if x >= 0 and x < GW and n.y >= 0 and n.y < GH and not out.has(n) and high(g, n):
					stack.append(n)
	return out

func range_pairs(g: WorldGen, q: Dictionary) -> Array:
	var rs: Array = (q["follow"] as Array).filter(func(f): return f["kind"] == "range")
	var cell := func(f: Dictionary) -> Vector2i:
		for p in f["points"]:
			if high(g, Vector2i(int(p.x), int(p.y))):
				return Vector2i(int(p.x), int(p.y))
		return Vector2i(-1, -1)
	var out := []
	for a in rs:
		var ca: Vector2i = cell.call(a)
		if ca.x < GW / 2:
			continue
		var over := body(g, ca, true)
		var land := body(g, ca, false)
		for b in rs:
			var cb: Vector2i = cell.call(b)
			if a != b and over.has(cb) and not land.has(cb):
				out.append([a["key"], b["key"]])
	return out

func land_label(g: WorldGen, q: Dictionary) -> String:
	var names: Array = g.get_continents().filter(func(c): return c["min_x"] == 0 and c["max_x"] == GW - 1).map(func(c): return c["name"])
	for k in q["rows"]:
		if q["rows"][k]["class"] == "continental" and names.has(String(k).get_slice("|", 1)):
			return k
	return ""

func save(g: WorldGen, path: String) -> void:
	say("save " + path.get_file(), bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)))

func open(path: String) -> WorldGen:
	var g := WorldGen.new()
	say("open " + path.get_file(), bool(g.project_open(path).get("ok", false)))
	return g

func strip(q: Dictionary) -> Dictionary:
	var out := {}
	for k in q["rows"]:
		var d: Dictionary = q["rows"][k]
		out[k] = [d["text"], d["hidden"], d["size"], d["color"], d["locked"], d.get("drawn", [])]
	return out

func diff(a: Dictionary, b: Dictionary) -> Array:
	var out := []
	for k in a:
		if not b.has(k):
			out.append(["gone", k, a[k]])
		elif str(a[k]) != str(b[k]):
			out.append(["changed", k, a[k], b[k]])
	for k in b:
		if not a.has(k):
			out.append(["new", k, b[k]])
	return out

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	if a[0] == "--make":
		make(a[1], Array(a).slice(2))
	else:
		check(a[1])
	print("edits %s: %s" % [a[0], "PASS" if fails == 0 else "%d FAILURE(S)" % fails])
	quit(0)

func make(dir: String, seeds: Array) -> void:
	for s in seeds:
		var g := planet(int(s))
		var q := run(g)
		var rv := river_pairs(g, q)
		var rg := range_pairs(g, q)
		var land := land_label(g, q)
		print("  seed %s: river pairs %d, range pairs %d, landmass '%s'" % [s, rv.size(), rg.size(), land])
		if rv.size() < 3 or rg.is_empty() or land == "":
			continue
		var want := {"seed": int(s), "rv": rv.slice(0, 3), "rg": rg[0], "land": land}
		save(g, dir.path_join("clean.zip"))
		want["clean"] = strip(q)
		# river 0: the halves renamed differently. river 1: one half renamed, the other sized. river 2: one half hidden.
		g.auto_label_set(rv[0][0], {"text": "East Water"})
		g.auto_label_set(rv[0][1], {"text": "West Water"})
		g.auto_label_set(rv[1][0], {"text": "Only East"})
		g.auto_label_set(rv[1][1], {"size": 33.0})
		g.auto_label_set(rv[2][1], {"hidden": true})
		g.auto_label_set(rg[0][0], {"color": "#ff0000"})
		g.auto_label_set(rg[0][1], {"text": "West Range"})
		g.auto_label_set(land, {"text": "My Land"})
		q = run(g)
		for kind in ["range", "continental"]:
			var pts := {}
			for k in q["rows"]:
				var d: Dictionary = q["rows"][k]
				if (kind == "continental" and d["class"] == "continental") or (kind == "range" and (k == rg[0][0] or k == rg[0][1] or k.begins_with("landmark|West Range"))):
					pts[k] = Vector2(d["x"] + 1.0, d["y"])
			print("  lock %s: %d asked, %d locked" % [kind, pts.size(), g.label_lock_set(kind, true, pts)])
		g.label_style_set("river", "color", "#00ff00")
		q = run(g)
		want["edited"] = strip(q)
		save(g, dir.path_join("edited.zip"))
		FileAccess.open(dir.path_join("want.json"), FileAccess.WRITE).store_string(JSON.stringify(want, "", true, true))
		return
	say("a planet with three river pairs, a range pair and a landmass over the line", false)

func report(tag: String, q: Dictionary, w: Dictionary) -> void:
	var rv: Array = w["rv"]
	var rg: Array = w["rg"]
	var t := func(k: String) -> Array:
		var d := at(q, k)
		return [] if d.is_empty() else [d["text"], d["hidden"], d["size"], d["color"], d["locked"]]
	print("  [%s] r0 %s | %s" % [tag, t.call(rv[0][0]), t.call(rv[0][1])])
	print("  [%s] r1 %s | %s" % [tag, t.call(rv[1][0]), t.call(rv[1][1])])
	print("  [%s] r2 %s | %s" % [tag, t.call(rv[2][0]), t.call(rv[2][1])])
	print("  [%s] range %s | %s" % [tag, t.call(rg[0]), t.call(rg[1])])
	say(tag + ": both river halves keep their own names", t.call(rv[0][0])[0] == "East Water" and t.call(rv[0][1])[0] == "West Water")
	say(tag + ": one-side rename shows on both, size kept", t.call(rv[1][0])[0] == "Only East" and t.call(rv[1][1])[0] == "Only East" and t.call(rv[1][1])[2] == 33.0)
	say(tag + ": hidden half stays hidden, other shown", t.call(rv[2][1])[1] == true and t.call(rv[2][0])[1] == false)
	say(tag + ": range name on both, colour kept", t.call(rg[0])[0] == "West Range" and t.call(rg[1])[0] == "West Range" and String(t.call(rg[0])[3]).begins_with("#ff0000"))
	say(tag + ": range halves locked", t.call(rg[0])[4] and t.call(rg[1])[4], [t.call(rg[0])[4], t.call(rg[1])[4]])
	var lk := ""
	for k in q["rows"]:
		if q["rows"][k]["class"] == "continental" and q["rows"][k]["text"] == "My Land":
			lk = k
	say(tag + ": landmass keeps its name and lock", lk != "" and q["rows"][lk]["locked"], [lk, q["rows"].get(lk, {}).get("locked")])
	say(tag + ": no lock dropped", q["dropped"] == 0, q["dropped"])

func check(dir: String) -> void:
	var w: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(dir.path_join("want.json")))
	var seed := int(w["seed"])
	# 1. an unedited save of the base build, opened: what differs before any regeneration.
	var g := open(dir.path_join("clean.zip"))
	var q := run(g)
	var d := diff(w["clean"], strip(q))
	print("  clean base save opened here: %d rows differ from what the base build showed" % d.size())
	for x in d.slice(0, 30):
		print("    ", x)
	# 2. the same with the joined flag taken out (a project from before it).
	if FileAccess.file_exists(dir.path_join("oldflag.zip")):
		var o := open(dir.path_join("oldflag.zip"))
		var s := run(o)
		var od := diff(w["clean"], strip(s))
		say("a project without joined_lakes shows rivers and ranges as the base did", od.filter(func(x): return String(x[1]).begins_with("landmark|") or (s["lines"] as Array).any(func(l): return l["key"] == x[1])).is_empty(), od.slice(0, 6))
	# 3. the edited base save.
	g = open(dir.path_join("edited.zip"))
	q = run(g)
	d = diff(w["edited"], strip(q))
	print("  edited base save opened here: %d rows differ" % d.size())
	for x in d.slice(0, 30):
		print("    ", x)
	report("opened", q, w)
	save(g, dir.path_join("resaved.zip"))
	var h := open(dir.path_join("resaved.zip"))
	var s2 := run(h)
	say("saved and reopened by this build: identical", diff(strip(q), strip(s2)).is_empty(), diff(strip(q), strip(s2)).slice(0, 5))
	say("regenerate", bool(g.regenerate_sized(seed, 40075.0, GW, GH)))
	q = run(g)
	report("regenerated", q, w)
	save(g, dir.path_join("regen.zip"))
	h = open(dir.path_join("regen.zip"))
	s2 = run(h)
	say("regenerated, saved, reopened: identical", diff(strip(q), strip(s2)).is_empty(), diff(strip(q), strip(s2)).slice(0, 5))
	report("reopened", s2, w)
	# unlock: no lock of the category left
	h.label_lock_set("range", false, {})
	h.label_lock_set("continental", false, {})
	s2 = run(h)
	say("unlock removes every lock", not (s2["rows"] as Dictionary).values().any(func(r): return r["locked"]))
	save(h, dir.path_join("unlocked.zip"))
	# 4. a new planet of this build: both halves hidden/renamed states and reset.
	var n := planet(seed)
	q = run(n)
	var rv := river_pairs(n, q)
	var rg := range_pairs(n, q)
	var p: Array = rv[0]
	say("new: river halves share a name", q["rows"][p[0]]["text"] == q["rows"][p[1]]["text"])
	var given: String = q["rows"][p[0]]["text"]
	n.auto_label_set(p[0], {"hidden": true})
	n.auto_label_set(p[1], {"text": "Named West"})
	q = run(n)
	say("new: hidden half stays hidden and takes the other's name", at(q, p[0]).get("hidden") == true and at(q, p[0]).get("text") == "Named West", [at(q, p[0]).get("text"), at(q, p[0]).get("hidden")])
	n.auto_label_set(key_of(q, p[0]), {"hidden": false})
	q = run(n)
	say("new: shown again", at(q, p[0]).get("hidden") == false and at(q, p[0]).get("text") == "Named West")
	n.auto_label_set(key_of(q, p[0]), {"text": "Named Again"})
	q = run(n)
	say("new: renaming the other half renames both", at(q, p[0])["text"] == "Named Again" and at(q, p[1])["text"] == "Named Again", [at(q, p[0])["text"], at(q, p[1])["text"]])
	n.auto_label_reset(key_of(q, p[1]))
	q = run(n)
	say("new: reset of one half puts both back", at(q, p[0])["text"] == given and at(q, p[1])["text"] == given, [at(q, p[0])["text"], at(q, p[1])["text"], given])
	if not rg.is_empty():
		var m: Array = rg[0]
		n.auto_label_set(m[1], {"text": "Ridge Name"})
		n.undo_last()
		var u := run(n)
		n.redo_last()
		var rr := run(n)
		say("new: undo and redo of a range rename, both halves", at(u, m[0])["text"] != "Ridge Name" and at(u, m[1])["text"] != "Ridge Name" and at(rr, m[0])["text"] == "Ridge Name" and at(rr, m[1])["text"] == "Ridge Name")
	# 6. the edited save with the joined flag taken out: as the base showed it, then made again by this build.
	if FileAccess.file_exists(dir.path_join("oldedited.zip")):
		var o2 := open(dir.path_join("oldedited.zip"))
		var s3 := run(o2)
		var od2 := diff(w["edited"], strip(s3))
		print("  old-flag edited save opened here: %d rows differ from the base" % od2.size())
		for x in od2.slice(0, 6):
			print("    ", x)
		say("old-flag: regenerate", bool(o2.regenerate_sized(seed, 40075.0, GW, GH)))
		s3 = run(o2)
		report("old-flag regenerated", s3, w)
	# 5. the base's edited save regenerated straight away, with no labelling run or river pass before it.
	var e := open(dir.path_join("edited.zip"))
	say("regenerate before any labelling", bool(e.regenerate_sized(seed, 40075.0, GW, GH)))
	q = run(e)
	report("regen-first", q, w)
