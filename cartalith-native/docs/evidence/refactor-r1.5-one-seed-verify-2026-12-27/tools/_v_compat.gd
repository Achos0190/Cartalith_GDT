extends SceneTree
## Saves and the size of the new record (third check, `cbf47b3ea`).
## -- --step old    --out DIR --seeds a,b     run with the `704d5ef5b` library: note every town and province, go away, save
##    --step again  --out DIR --seeds a,b     head library: open that save, generate (away, then home), save, reopen
##    --step fixture --out DIR --files a,b    head library: open each older project, generate, save, reopen
##    --step grow   --out DIR --seeds a --n 40   head library: one note on every town, n dial changes, size each time

var out := ""

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _init() -> void:
	out = _arg("--out", "")
	DirAccess.make_dir_recursive_absolute(out)
	call("step_" + _arg("--step", "old"))
	quit(0)

func _doc(path: String, member: String) -> Variant:
	var z := ZIPReader.new()
	if z.open(path) != OK or not z.file_exists(member):
		return null
	return JSON.parse_string(z.read_file(member).get_string_from_utf8())

func _size(path: String, member: String) -> int:
	var z := ZIPReader.new()
	return z.read_file(member).size() if z.open(path) == OK and z.file_exists(member) else 0

func _record(path: String) -> String:
	var d: Variant = _doc(path, "entities/settlements.json")
	if d == null:
		return "no settlements.json"
	var v := FileAccess.open(path, FileAccess.READ)
	return "file %d B, settlements.json %d B; towns %d, parked %d, earlier %d, homes %d, journeys_wait %d" % [v.get_length(),
		_size(path, "entities/settlements.json"), d.get("settlements", []).size(), d.get("parked", []).size(),
		d.get("earlier", []).size(), d.get("homes", []).size(), d.get("journeys_wait", []).size()]

func _make(seed: int) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.generate_sized(seed, 800.0, 256, 164)
	return g

## One note, its own file, on every town and province; returns {link id: [kind, cell and name it was written on]}.
func _note_all(g: WorldGen, dir: String) -> Dictionary:
	DirAccess.make_dir_recursive_absolute(dir.path_join("vault"))
	g.vault_connect(dir.path_join("vault"), "v")
	var made := {}
	var t: Array = g.get_settlements()
	var list: Array = []
	for s in t:
		list.append(["settlement", int(s["tid"]), [int(s["x"]), int(s["y"]), s["name"]]])
	for p in g.get_provinces():
		var s: Dictionary = t[int(p["capital_settlement_index"])]
		list.append(["province", int(p["id"]), [int(s["x"]), int(s["y"]), s["name"]]])
	for e in list:
		var rel := "%s_%d.md" % [e[0], e[1]]
		var f := FileAccess.open(dir.path_join("vault").path_join(rel), FileAccess.WRITE)
		f.store_string(str(e[2]))
		f.close()
		g.vault_attach(e[0], e[1], "n", rel, "")
		for l in g.vault_links_for(e[0], e[1]):
			if String(l["path"]) == rel:
				made[String(l["link_id"])] = [e[0], e[2]]
	return made

## {right, other_name, wrong, detached, unlisted} of `made` in the open world. Right: cell and name. Other name: the cell.
func _judge(g: WorldGen, made: Dictionary) -> Dictionary:
	var t: Array = g.get_settlements()
	var at := {}
	for s in t:
		at["settlement:%d" % int(s["tid"])] = [int(s["x"]), int(s["y"]), s["name"]]
	for p in g.get_provinces():
		var s: Dictionary = t[int(p["capital_settlement_index"])]
		at["province:%d" % int(p["id"])] = [int(s["x"]), int(s["y"]), s["name"]]
	var listed := {}
	for r in g.regenerate_unfitted():
		if r["kind"] == "link":
			listed[String(r["id"])] = true
	var on := {}
	for k in at:
		var p: PackedStringArray = String(k).split(":")
		for l in g.vault_links_for(p[0], int(p[1])):
			on[String(l["link_id"])] = at[k]
	var c := {"right": 0, "other_name": 0, "wrong": 0, "detached": 0, "unlisted": 0}
	for id in made:
		var was: Array = made[id][1]
		if on.has(id):
			var now: Array = on[id]
			var cell: bool = now[0] == int(was[0]) and now[1] == int(was[1])
			var near: bool = now[2] == was[2] and Vector2(now[0] - int(was[0]), now[1] - int(was[1])).length() < 3.0
			c["right" if cell and now[2] == was[2] else ("other_name" if cell else ("right" if near else "wrong"))] += 1
		else:
			c["detached"] += 1
			if not listed.has(id):
				c["unlisted"] += 1
	return c

func _regen(g: WorldGen, lat: float) -> void:
	g.set_params({"climate.lat_n": lat})
	if g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()) != true:
		print("  FAIL regenerate")

func _save(g: WorldGen, path: String) -> void:
	if not bool(g.project_save_with_documents(path, g.project_engine_built_documents()).get("ok", false)):
		print("  FAIL save " + path)

func _open(path: String, vault: String) -> WorldGen:
	var g := WorldGen.new()
	var r: Dictionary = g.project_open(path)
	if not bool(r.get("ok", false)):
		print("  FAIL open %s %s" % [path, str(r)])
	g.vault_connect(vault, "v")
	return g

func step_old() -> void:
	for s in _arg("--seeds", "99").split(","):
		var d := out.path_join(s)
		var g := _make(int(s))
		var lat := float(g.get_params()["climate.lat_n"])
		var made := _note_all(g, d)
		for dl in [25.0, -25.0]:
			_regen(g, lat + dl)
		_save(g, d.path_join("old.ctl"))
		var f := FileAccess.open(d.path_join("made.json"), FileAccess.WRITE)
		f.store_string(JSON.stringify({"lat": lat, "made": made}))
		f.close()
		print("  seed %s old away: %s | %s" % [s, str(_judge(g, made)), _record(d.path_join("old.ctl"))])

func step_again() -> void:
	for s in _arg("--seeds", "99").split(","):
		var d := out.path_join(s)
		var o: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(d.path_join("made.json")))
		var g := _open(d.path_join("old.ctl"), d.path_join("vault"))
		print("  seed %s opened away: %s" % [s, str(_judge(g, o["made"]))])
		g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height())
		print("  seed %s same dial again: %s" % [s, str(_judge(g, o["made"]))])
		_save(g, d.path_join("new_away.ctl"))
		_regen(g, float(o["lat"]))
		print("  seed %s home: %s" % [s, str(_judge(g, o["made"]))])
		_save(g, d.path_join("new_home.ctl"))
		var h := _open(d.path_join("new_home.ctl"), d.path_join("vault"))
		print("  seed %s home reopened: %s | %s" % [s, str(_judge(h, o["made"])), _record(d.path_join("new_home.ctl"))])

func step_fixture() -> void:
	for p in _arg("--files", "").split(","):
		var name := p.get_file().get_basename()
		var g := WorldGen.new()
		var r: Dictionary = g.project_open(p)
		var n := g.get_settlements().size()
		var lat: Variant = g.get_params().get("climate.lat_n")
		var ran: Variant = g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height())
		var path := out.path_join(name + ".ctl")
		_save(g, path)
		var h := WorldGen.new()
		var r2: Dictionary = h.project_open(path)
		h.regenerate_sized(h.get_seed(), h.get_map_width_km(), h.get_width(), h.get_height())
		_save(h, out.path_join(name + "_2.ctl"))
		print("  %s: open %s, towns %d -> generate %s -> %d, reopen %s -> %d | %s" % [name, str(r.get("ok")), n, str(ran),
			g.get_settlements().size(), str(r2.get("ok")), h.get_settlements().size(), _record(out.path_join(name + "_2.ctl"))])

func step_grow() -> void:
	var seed := int(_arg("--seeds", "99"))
	var d := out.path_join(str(seed))
	var g := _make(seed)
	var lat := float(g.get_params()["climate.lat_n"])
	var made := _note_all(g, d)
	var rng := RandomNumberGenerator.new()
	rng.seed = seed + 5
	var path := d.path_join("g.ctl")
	_save(g, path)
	print("  seed %d start: %s" % [seed, _record(path)])
	var total := {}
	var n := int(_arg("--n", "40"))
	for i in n:
		## Alternating: small moves (the same towns a cell on, the case that adds rows) and large ones.
		_regen(g, lat + rng.randf_range(-3.0, 3.0) if i % 2 == 0 else lat + rng.randf_range(-40.0, 40.0))
		var c := _judge(g, made)
		for k in c:
			total[k] = int(total.get(k, 0)) + c[k]
		_save(g, path)
		g = _open(path, d.path_join("vault"))
		if i % 10 == 9:
			print("  seed %d after %d changes: %s" % [seed, i + 1, _record(path)])
	_regen(g, lat)
	_save(g, path)
	print("  seed %d looks %s" % [seed, str(total)])
	print("  seed %d home: %s | %s" % [seed, str(_judge(g, made)), _record(path)])
	var rows: Array = _doc(path, "entities/settlements.json").get("earlier", [])
	var per := {}
	for r in rows:
		per[int(r["id"])] = int(per.get(int(r["id"]), 0)) + 1
	var most := 0
	for k in per:
		most = maxi(most, per[k])
	print("  seed %d rows per town: most %d, towns with rows %d" % [seed, most, per.size()])

## Chronos items and frozen town layouts keyed by a town id: one imported event on every town, then away and back with a
## save and a new engine between. -- --step chronos --out DIR --seeds a,b
func step_chronos() -> void:
	var total := {"looks": 0, "right": 0, "other_name": 0, "wrong": 0, "detached": 0, "unlisted": 0}
	for s in _arg("--seeds", "99").split(","):
		var d := out.path_join(s)
		DirAccess.make_dir_recursive_absolute(d.path_join("vault"))
		var g := _make(int(s))
		var lat := float(g.get_params()["climate.lat_n"])
		g.vault_connect(d.path_join("vault"), "v")
		var made := {}
		var year := 100
		for t in g.get_settlements():
			var rel := "c%d.md" % int(t["tid"])
			var f := FileAccess.open(d.path_join("vault").path_join(rel), FileAccess.WRITE)
			f.store_string("```chronos\n- [%d] Fire %d\n```\n" % [year, year])
			f.close()
			var r: Dictionary = g.timeline_decide(rel, "chronos", 0, "import", "settlement", int(t["tid"]), 0)
			if bool(r.get("ok", false)):
				made["Fire %d" % year] = [int(t["x"]), int(t["y"]), t["name"]]
			year += 1
		var path := d.path_join("c.ctl")
		_save(g, path)
		for dl in [25.0, -25.0, 3.0, 0.0]:
			g = _open(path, d.path_join("vault"))
			_regen(g, lat + dl)
			var at := {}
			for t in g.get_settlements():
				at[int(t["tid"])] = [int(t["x"]), int(t["y"]), t["name"]]
			var listed := {}
			for r in g.regenerate_unfitted():
				if r["kind"] == "event":
					listed[String(r.get("name", ""))] = true
			var seen := {}
			for i in g.timeline_items({}).get("items", []):
				if made.has(i["title"]) and i.has("entity_id"):
					seen[i["title"]] = int(i["entity_id"])
			for title in made:
				total["looks"] += 1
				var was: Array = made[title]
				if seen.has(title) and at.has(seen[title]):
					var now: Array = at[seen[title]]
					var cell: bool = now[0] == was[0] and now[1] == was[1]
					var near: bool = now[2] == was[2] and Vector2(now[0] - was[0], now[1] - was[1]).length() < 3.0
					total["right" if (cell and now[2] == was[2]) or near else ("other_name" if cell else "wrong")] += 1
				else:
					total["detached"] += 1
					if not listed.has(title):
						total["unlisted"] += 1
			_save(g, path)
		print("  chronos seed %s: %d events imported" % [s, made.size()])
	print("  chronos %s" % str(total))

## Ids for a user who never moves a dial: the same-settings regenerate, recompute and Auto-populate, a save and a new
## engine between. -- --step stable --out DIR --seeds a,b
func _ids(g: WorldGen) -> Array:
	return g.get_settlements().map(func(s): return "%d@%d,%d %s" % [int(s["tid"]), s["x"], s["y"], s["name"]])

func _provinces(g: WorldGen) -> Array:
	return g.get_provinces().map(func(p): return "%d/%d" % [int(p["id"]), int(p["capital_settlement_index"])]) + g.get_continents().map(func(c): return "L%d:%d" % [int(c["id"]), int(c["cells"])])

func step_stable() -> void:
	for s in _arg("--seeds", "99").split(","):
		var d := out.path_join(s)
		var g := _make(int(s))
		var made := _note_all(g, d)
		var first := _ids(g)
		var prov := _provinces(g)
		var path := d.path_join("s.ctl")
		var changed: Array = []
		for op in ["save", "regen", "save", "recompute", "regen", "save", "populate", "regen", "save", "regen"]:
			match op:
				"save":
					_save(g, path)
					g = _open(path, d.path_join("vault"))
				"regen":
					g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height())
				"recompute":
					g.recompute_civilisation()
				"populate":
					g.civ_populate()
			if _ids(g) != first:
				changed.append(op + " towns")
			if _provinces(g) != prov:
				changed.append(op + " provinces/landmasses")
		_save(g, path)
		print("  stable seed %s: %d towns, changes %s, notes %s | %s" % [s, first.size(), str(changed), str(_judge(g, made)), _record(path)])
