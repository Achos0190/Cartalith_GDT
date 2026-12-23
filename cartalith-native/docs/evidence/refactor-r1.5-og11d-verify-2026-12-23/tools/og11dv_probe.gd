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
			for s in range(1, 5):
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
