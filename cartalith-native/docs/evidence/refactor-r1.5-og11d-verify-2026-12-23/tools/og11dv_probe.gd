extends SceneTree
## The check of OG-11d: attacks on the user's edits of lake labels, in the real library, headless. One leg a run
## (`-- <leg> <dir> <tag>`); each leg prints figures or writes a dump that `run.sh` compares between the older and this build.
const OPT := {"cull": {"on": false}, "lake_min_cells": 8}

func planet(seed: int, world := true, gw := 512, gh := 256, km := 40075.0) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"world": world, "civ.bank_sites": false})
	g.generate_sized(seed, km, gw, gh)
	return g

func rows(g: WorldGen) -> Array:
	g.labels_generate(OPT)
	return g.auto_label_list()

func lake_rows(g: WorldGen) -> Array:
	var out := []
	for r in rows(g):
		var p := String(r["key"]).split("|")
		if r["class"] == "water" and g.sample_cell(int(float(p[2])), int(float(p[3]))).get("water", "") == "lake" and not String(r["text"]).contains("River"):
			out.append(r)
	return out

## Every lake: 1 in 4 renamed, moved, hidden, or renamed and sized. The edits carry their number.
func edit(g: WorldGen) -> int:
	var l := lake_rows(g)
	var points := {}
	for i in l.size():
		var k: String = l[i]["key"]
		points[k] = Vector2(l[i]["x"], l[i]["y"])
		match i % 4:
			0: g.auto_label_set(k, {"text": "E%d" % i})
			1: g.auto_label_set(k, {"x": float(l[i]["x"]) + 3.25})
			2: g.auto_label_set(k, {"hidden": true})
			3: g.auto_label_set(k, {"text": "E%d" % i, "size": 31.0})
	return l.size()

func dump(g: WorldGen) -> String:
	return "\n".join(rows(g).map(func(r): return JSON.stringify(r))) + "\nDRAWN\n" + "\n".join(g.labels_render_list().map(func(r): return JSON.stringify(r))) + "\n"

func put(path: String, s: String) -> void:
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(s)

func save(g: WorldGen, path: String) -> void:
	if not bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)):
		print("SAVE FAILED ", path)

func open(path: String) -> WorldGen:
	var g := WorldGen.new()
	if not bool(g.project_open(path).get("ok", false)):
		print("OPEN FAILED ", path)
	return g

## Text, hidden, x, size by the key of the unedited label's spot.
func state(g: WorldGen) -> Dictionary:
	var out := {}
	for r in lake_rows(g):
		out[String(r["key"]).split("|", true, 2)[2]] = [r["text"], r["hidden"], snappedf(r["x"], 0.01), r["size"], r["edited"]]
	return out

func locks_of(g: WorldGen) -> Dictionary:
	var out := {}
	for r in lake_rows(g):
		out[r["key"]] = Vector2(r["x"], r["y"])
	return out

## [method state] with the lock.
func full(g: WorldGen) -> Dictionary:
	var out := state(g)
	for r in g.labels_render_list():
		if r["class"] == "water" and r.has("key"):
			var k := String(r["key"]).split("|", true, 2)[2]
			if out.has(k):
				out[k] += [snappedf(r["x"], 0.01), snappedf(r["y"], 0.01), r.get("locked", false)]
	return out

func brief(g: WorldGen) -> Array:
	return lake_rows(g).filter(func(r): return r["edited"]).map(func(r): return "%s@%d%s" % [r["text"], int(r["x"]), " hidden" if r["hidden"] else ""])

func waiting(g: WorldGen) -> Array:
	return g.regenerate_unfitted().filter(func(r): return r["kind"] == "label").map(func(r): return [r["name"], r["reason"]])

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var d: String = a[1]
	var tag: String = a[2]
	match a[0]:
		"make":
			for s in [1, 2, 3]:
				var g := planet(s)
				print("seed %d: %d lakes edited" % [s, edit(g)])
				save(g, "%s/%s_%d.ctl" % [d, tag, s])
		"read": # what each file of `make` shows; saved again and read again
			var from: String = a[3]
			for s in [1, 2, 3]:
				var g := open("%s/%s_%d.ctl" % [d, from, s])
				put("%s/read_%s_%s_%d.txt" % [d, tag, from, s], dump(g))
				save(g, "%s/%s%s_%d.ctl" % [d, from, tag, s])
		"region":
			for s in range(1, 11):
				var g := planet(s, false, 256, 256, 2500.0)
				var plain := dump(g)
				var n := edit(g)
				var path := "%s/region_%s_%d.ctl" % [d, tag, s]
				var ed := dump(g)
				save(g, path)
				g = open(path)
				put("%s/region_%s_%d.txt" % [d, tag, s], plain + ed + dump(g))
				g.regenerate_sized(g.get_seed(), g.get_map_width_km(), 256, 256)
				put("%s/regionre_%s_%d.txt" % [d, tag, s], dump(g))
				print("region %d: %d lakes" % [s, n])
		"there": # a parameter changed, generated again, changed back, generated again: every edit where it was?
			for s in range(1, 9):
				for sea in [-0.02, 0.02]:
					var g := planet(s)
					edit(g)
					var was := state(g)
					var p: float = g.get_params()["sea_level"]
					for v in [p + sea, p]:
						g.set_params({"sea_level": v})
						if not g.regenerate_sized(g.get_seed(), g.get_map_width_km(), 512, 256):
							print("REFUSED")
						lake_rows(g)
					var now := state(g)
					var bad := []
					for k in was:
						if now.get(k) != was[k]:
							bad.append([k, was[k], now.get(k)])
					print("seed %d sea %+.2f: %d lakes, %d edits not as they were; waiting %d; %s" % [s, sea, was.size(), bad.size(), g.regenerate_unfitted().filter(func(r): return r["kind"] == "label").size(), str(bad.slice(0, 4))])
		"wide": # as `there` on 1 024 x 512 cells; every lake renamed "N<i>", so a name on another lake shows
			for s in range(1, 5 if a.size() > 3 else 13):
				for sea in [-0.05, -0.02, 0.02, 0.05]:
					var g := planet(s, true, 1024, 512)
					var l := lake_rows(g)
					for i in l.size():
						if a.size() > 3 and i % 2 == 0: # `half`: only every second lake is named
							continue
						g.auto_label_set(l[i]["key"], {"text": "N%d" % i})
					var was := state(g)
					var p: float = g.get_params()["sea_level"]
					var mid := {}
					for v in [p + sea, p]:
						g.set_params({"sea_level": v})
						g.regenerate_sized(g.get_seed(), g.get_map_width_km(), 1024, 512)
						lake_rows(g)
						if v != p:
							mid = state(g)
					var now := state(g)
					var lost := []
					var wrong := []
					for k in was:
						var t: String = now[k][0] if now.has(k) else "-"
						if t != was[k][0]:
							(wrong if t.begins_with("N") and t.substr(1).is_valid_int() else lost).append("%s %s->%s" % [k, was[k][0], t])
					print("seed %d sea %+.2f: %d lakes (%d on the changed world), lost %s, on another lake %s" % [s, sea, was.size(), mid.size(), lost, wrong])
		"chain": # many changes and turns in a row, a rename, undo and redo on the way; back at the first sea level all must be as before
			for s in (range(1, 9) if a.size() < 4 or not a[3].is_valid_int() else [int(a[3])]):
				var g := planet(s)
				var l := lake_rows(g)
				for i in l.size():
					g.auto_label_set(l[i]["key"], [{"text": "N%d" % i}, {"text": "N%d" % i, "hidden": true}, {"text": "N%d" % i, "x": float(l[i]["x"]) + 2.0, "y": float(l[i]["y"])}][i % 3])
				g.label_lock_set("lake", true, locks_of(g))
				var p: float = g.get_params()["sea_level"]
				var again := func(gg: WorldGen, v: float) -> void:
					gg.set_params({"sea_level": v})
					if not gg.regenerate_sized(gg.get_seed(), gg.get_map_width_km(), 512, 256): print("REFUSED")
					lake_rows(gg)
				again.call(g, p + 0.02)
				g.center_landmasses()
				lake_rows(g)
				again.call(g, p)
				var was := full(g)
				var was0 := waiting(g).map(func(r): return r[0])
				var rng := RandomNumberGenerator.new()
				rng.seed = s
				var undone := 0
				var off := 0
				for i in 8:
					again.call(g, p + rng.randf_range(-0.06, 0.06))
					if i % 3 == 0 and "noturn" not in a:
						off += int(g.center_landmasses().get("offset", 0))
						lake_rows(g)
					var now := lake_rows(g).filter(func(r): return r["edited"])
					if not now.is_empty():
						var k: String = now[rng.randi() % now.size()]["key"]
						var a0 := full(g)
						g.auto_label_set(k, {"text": "Changed"})
						var a1 := full(g)
						g.undo_last()
						var a2 := full(g)
						g.redo_last()
						if a2 != a0 or full(g) != a1 or a1 == a0:
							print("UNDO/REDO WRONG seed %d step %d" % [s, i])
						g.undo_last()
						undone += 1
					if i == 4 and "nosave" not in a:
						save(g, d + "/chain.ctl")
						g = open(d + "/chain.ctl")
						lake_rows(g)
				again.call(g, p)
				var end := full(g)
				var bad := []
				# Where a cell of `was` lies after the turns; a lake the line cuts, or cut, has its label elsewhere and is told by its name.
				var turned := func(x: float) -> float: return snappedf(fposmod(x - off, 512.0), 0.01)
				for k in was:
					var w: Array = was[k].duplicate()
					var at := "%.2f|%s" % [turned.call(float(k.get_slice("|", 0))), k.get_slice("|", 1)]
					for j in [2, 5]:
						if w.size() > j: w[j] = turned.call(w[j])
					var e: Array = end.get(at, [])
					var same := e.size() == w.size()
					for j in e.size():
						same = same and (absf(e[j] - w[j]) < 0.02 if j in [2, 5, 6] else e[j] == w[j])
					if not same:
						bad.append([k, at, w, e, end.keys().filter(func(q): return end[q][0] == w[0])])
				print("keys at the end ", lake_rows(g).map(func(r): return [r["key"], r["text"]]))
				print("turned in all ", off, " waiting ", waiting(g).map(func(r): return r[0]), " before ", was0, "; now %d labels" % end.size())
				print("chain seed %d: %d lakes, %d undone and redone, differ %d %s; waiting %d" % [s, was.size(), undone, bad.size(), bad.slice(0, 3), g.regenerate_unfitted().filter(func(r): return r["kind"] == "label").size()])
		"first": # an older project's first regenerate: every edit on the place it had, and none waiting
			for s in [1, 2, 3]:
				var g := open("%s/A_%d.ctl" % [d, s])
				var was := state(g)
				g.regenerate_sized(g.get_seed(), g.get_map_width_km(), 512, 256)
				var now := state(g)
				var names := 0
				var bad := []
				for k in was:
					var e: Array = now.get(k, [])
					var typed: bool = String(was[k][0]).begins_with("E")
					names += int(not typed and not e.is_empty() and e[0] != was[k][0])
					if e.is_empty() or e.slice(1) != was[k].slice(1) or (typed and e[0] != was[k][0]):
						bad.append([k, was[k], e])
				print("first seed %d: %d labels, generated names that changed %d, edits that changed %s, waiting %s" % [s, was.size(), names, bad, waiting(g)])
		"reopen": # is a world generated again after an opening the world it was?
			var ground := func(gg: WorldGen) -> int: return hash([Array(range(0, 512 * 256, 7)).map(func(i): return str(gg.sample_cell(i % 512, i / 512))), lake_rows(gg).map(func(r): return r["key"].split("|", true, 2)[2])])
			print("reopen a cell says ", planet(1).sample_cell(200, 100))
			for how in ["turned", "sea moved", "turned, sea moved", "sea moved twice after"]:
				var g := planet(1)
				var p: float = g.get_params()["sea_level"]
				var gen := func(gg: WorldGen, v: float) -> void:
					gg.set_params({"sea_level": v})
					gg.regenerate_sized(gg.get_seed(), gg.get_map_width_km(), 512, 256)
				if how.begins_with("turned"):
					g.center_landmasses()
				gen.call(g, p)
				var h0: int = ground.call(g)
				gen.call(g, p + 0.03)
				gen.call(g, p)
				var h1: int = ground.call(g)
				if how.ends_with("sea moved"):
					gen.call(g, p + 0.03)
				save(g, d + "/re%s.ctl" % tag)
				var p0: Dictionary = g.get_params()
				g = open(d + "/re%s.ctl" % tag)
				var p1: Dictionary = g.get_params()
				if how.ends_with("after"):
					gen.call(g, p + 0.03)
				gen.call(g, p)
				print("reopen %s: there and back %s, opened and again %s; parameters that differ %s" % [how, h0 == h1, h0 == ground.call(g), p0.keys().filter(func(k): return p0[k] != p1.get(k)).map(func(k): return [k, p0[k], p1.get(k)])])
		"quiet": # a planet whose two halves are named apart is turned, reset; the build before opens and saves it; read here
			if a[3] == "make":
				var g := WorldGen.new()
				g = open(d + "/og/old.ctl")
				lake_rows(g)
				for r in lake_rows(g):
					if float(r["x"]) < 60.0 or float(r["x"]) > 452.0:
						if not r["edited"]: g.auto_label_set(r["key"], {"text": "Side%d" % int(r["x"])})
				g.center_landmasses()
				print("turned: ", brief(g), " waiting ", waiting(g))
				var w: Array = g.regenerate_unfitted().filter(func(r): return r["kind"] == "label")
				for r in lake_rows(g):
					if r["edited"]: g.auto_label_reset(r["key"])
				print("reset: ", brief(g), " waiting ", waiting(g))
				save(g, d + "/quiet.ctl")
				print("reopened: ", brief(open(d + "/quiet.ctl")))
			else:
				var g := open("%s/%s.ctl" % [d, a[4]])
				print(a[4], ": ", brief(g), " waiting ", waiting(g))
				save(g, "%s/%s_%s.ctl" % [d, a[4], tag])
		"turn": # turned twice, saved between, and undo
			for s in [1, 2, 3]:
				var g := planet(s)
				edit(g)
				var texts := func(gg): 
					var v: Array = lake_rows(gg).map(func(r): return "%s/%s" % [r["text"], r["hidden"]])
					v.sort()
					return v
				var t0: Array = texts.call(g)
				var o1: int = g.center_landmasses().get("offset", 0)
				var t1: Array = texts.call(g)
				var o2: int = g.center_landmasses().get("offset", 0)
				var t2: Array = texts.call(g)
				var gone := t0.filter(func(x): return not t1.has(x))
				print("turn seed %d: offsets %d %d, %d -> %d -> %d labels; missing %s; waiting listed %d; second same %s" % [s, o1, o2, t0.size(), t1.size(), t2.size(), gone, g.regenerate_unfitted().filter(func(r): return r["kind"] == "label").size(), t1 == t2])
	quit(0)
