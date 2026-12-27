extends SceneTree
## Independent walk at `cbf47b3ea`: does anything filed by an id ever turn up on another place, and is every detached one
## listed? Its own identity rule, none of the builder's: a place is the same when its cell is the same, or its name (or one the
## user gave it) is and it is nearer than max(3, grid width / 90) cells. A landmass: the same cells and bounds.
## -- --step make|walk|home --out DIR --seeds a,b [--k N] [--turn] [--trace]. Every step is its own process.

const KM := 800.0
var out := ""
var sum := {}
var seed_now := 0
var rng := RandomNumberGenerator.new()

func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _has(n: String) -> bool:
	return n in OS.get_cmdline_user_args()

func _count(k: String, n: int = 1) -> void:
	sum[k] = int(sum.get(k, 0)) + n

func _bad(k: String, what: String) -> void:
	_count(k)
	if int(sum[k]) <= 12:
		print("  %s seed %d: %s" % [k, seed_now, what])

func _init() -> void:
	out = _arg("--out", "")
	var step := _arg("--step", "make")
	for s in _arg("--seeds", "99").split(","):
		seed_now = int(s)
		rng.seed = hash([seed_now, step, _arg("--k", "0")])
		var d := out.path_join(s)
		DirAccess.make_dir_recursive_absolute(d.path_join("vault"))
		call("step_" + step, d)
	print("RESULT walk2 %s %s" % [step, JSON.stringify(sum)])
	quit(0)

# -- what is on the map -------------------------------------------------------
func _town(s: Dictionary) -> Dictionary:
	return {"x": int(s["x"]), "y": int(s["y"]), "name": String(s["name"])}

## {"settlement:12": {x,y,name}, "province:3": the seat's, "continent:1": {shape}}
func _now(g: WorldGen) -> Dictionary:
	var d := {}
	var t: Array = g.get_settlements()
	for s in t:
		d["settlement:%d" % int(s["tid"])] = _town(s)
	for p in g.get_provinces():
		var i := int(p["capital_settlement_index"])
		if i >= 0 and i < t.size():
			d["province:%d" % int(p["id"])] = _town(t[i])
	for c in g.get_continents():
		d["continent:%d" % int(c["id"])] = {"shape": [int(c["cells"]), int(c["min_x"]), int(c["min_y"]), int(c["max_x"]), int(c["max_y"])]}
	return d

func _near(a: Dictionary, b: Dictionary, gw: int) -> float:
	return Vector2(int(a["x"]) - int(b["x"]), int(a["y"]) - int(b["y"])).length()

## Whether `cur` is the place `was`. 2: cell and name; 1: cell only (another name) or name nearby; 0: another place.
func _same(cur: Dictionary, was: Dictionary, o: Dictionary) -> int:
	if was.has("shape"):
		var a: Array = cur["shape"]
		var b: Array = was["shape"]
		if not bool(o.get("turned", false)):
			return 2 if a.map(func(v): return int(v)) == b.map(func(v): return int(v)) else 0
		## A turned map: the rows and the cell count stay (the ground is made again, within 1 %).
		return 2 if absf(float(a[0]) - float(b[0])) <= 0.01 * float(b[0]) and int(a[2]) == int(b[2]) and int(a[4]) == int(b[4]) else 0
	var names: Array = [was["name"]] + was.get("also", [])
	var named: bool = cur["name"] in names
	var x := posmod(int(was["x"]) + int(o["off"]), int(o["gw"]))
	var here := {"x": x, "y": was["y"]}
	var cell: bool = int(cur["x"]) == x and int(cur["y"]) == int(was["y"])
	if cell:
		return 2 if named else 1
	return 1 if named and _near(cur, here, int(o["gw"])) < maxf(3.0, float(o["gw"]) / 90.0) else 0

## The current place as a written identity: its cell is kept in the columns of the unturned map.
func _ident(cur: Dictionary, o: Dictionary) -> Dictionary:
	var c := cur.duplicate(true)
	if not c.has("shape"):
		c["x"] = posmod(int(c["x"]) - int(o["off"]), int(o["gw"]))
	return c

# -- the files ----------------------------------------------------------------
func _connect(g: WorldGen, d: String) -> void:
	g.vault_connect(d.path_join("vault"), "v")

func _file(d: String, rel: String, text: String) -> void:
	var f := FileAccess.open(d.path_join("vault").path_join(rel), FileAccess.WRITE)
	f.store_string(text)
	f.close()

func _save(g: WorldGen, d: String, name: String, o: Dictionary) -> void:
	if not bool(g.project_save_with_documents(d.path_join(name), g.project_engine_built_documents()).get("ok", false)):
		_bad("FAIL", "save " + name)
	var f := FileAccess.open(d.path_join("oracle.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(o))
	f.close()

func _oracle(d: String) -> Dictionary:
	return JSON.parse_string(FileAccess.get_file_as_string(d.path_join("oracle.json")))

func _open(d: String, name: String) -> WorldGen:
	var g := WorldGen.new()
	if not bool(g.project_open(d.path_join(name)).get("ok", false)):
		_bad("FAIL", "open " + name)
	_connect(g, d)
	return g

# -- writing ------------------------------------------------------------------
func _write(g: WorldGen, d: String, o: Dictionary, key: String, now: Dictionary, when: String) -> void:
	var p := key.split(":")
	o["n"] = int(o["n"]) + 1
	var rel := "n%d.md" % int(o["n"])
	_file(d, rel, "# %s\n%s\n" % [when, JSON.stringify(now[key])])
	var r: Dictionary = g.vault_attach(p[0], int(p[1]), when, rel, "")
	if not bool(r.get("ok", false)):
		_bad("FAIL", "attach " + key)
		return
	var id := ""
	for l in g.vault_links_for(p[0], int(p[1])):
		if String(l["path"]) == rel:
			id = String(l["link_id"])
	if id == "":
		_bad("FAIL", "no link id for " + key)
		return
	o["links"][id] = {"key": key, "rel": rel, "was": [_ident(now[key], o)], "when": when}
	_count("written " + p[0])

## Edits a note that is attached: new text, attached again, so it also stands for the place it is on now.
func _edit_note(g: WorldGen, d: String, o: Dictionary, id: String, now: Dictionary) -> void:
	var l: Dictionary = o["links"][id]
	if not now.has(l["key"]):
		return
	var p: PackedStringArray = String(l["key"]).split(":")
	_file(d, l["rel"], "edited %s\n" % JSON.stringify(now[l["key"]]))
	g.vault_attach(p[0], int(p[1]), "edited", l["rel"], "")
	l["was"].append(_ident(now[l["key"]], o))
	_count("edited")

## A conflict, a frozen town and a journey, each on a town of the open world.
func _bind_more(g: WorldGen, o: Dictionary, now: Dictionary, when: String) -> void:
	var t: Array = g.get_settlements()
	if t.size() < 4:
		return
	var a: Dictionary = t[rng.randi() % t.size()]
	var r: Dictionary = g.conflict_add({"name": "c %s %d" % [when, int(a["tid"])], "kind": "siege", "start_year": 90, "sides": [1],
		"points": PackedVector2Array([Vector2(a["x"], a["y"])]), "anchor_kind": "settlement", "anchor_tid": int(a["tid"])})
	if bool(r.get("ok", false)):
		for c in g.conflict_list():
			if String(c["name"]) == "c %s %d" % [when, int(a["tid"])]:
				o["conflicts"][str(int(c["id"]))] = {"tid": int(a["tid"]), "was": _ident(_town(a), o)}
				_count("conflict made")
	var i := rng.randi() % t.size()
	if not o["frozen"].has(str(int(t[i]["tid"]))) and g.town_freeze(i):
		o["frozen"][str(int(t[i]["tid"]))] = _ident(_town(t[i]), o)
		_count("town frozen")
	var b: Dictionary = t[rng.randi() % t.size()]
	var c: Dictionary = t[rng.randi() % t.size()]
	if Vector2(b["x"] - c["x"], b["y"] - c["y"]).length() > 8.0:
		g.route_begin("land")
		g.route_append_stop(float(b["x"]), float(b["y"]))
		g.route_append_stop(float(c["x"]), float(c["y"]))
		var name := "j %s %d" % [when, int(o["n"])]
		o["n"] = int(o["n"]) + 1
		if g.route_commit() >= 0 and g.journey_save(name, "", g.route_count() - 1, 100) >= 0:
			var j := _journey(g, name)
			## Only a route that runs between the two towns (no land way: the route is shorter and names neither).
			if not j.is_empty() and Vector2i(Vector2(j["points"][0])) == Vector2i(b["x"], b["y"]) \
					and Vector2i(Vector2(j["points"][j["points"].size() - 1])) == Vector2i(c["x"], c["y"]):
				var pts: Array = j["points"]
				o["journeys"][str(int(j["id"]))] = {"ends": [_ident(_town(b), o), _ident(_town(c), o)],
					"drawn": [[fposmod(pts[0].x - int(o["off"]), float(o["gw"])), pts[0].y], [fposmod(pts[pts.size() - 1].x - int(o["off"]), float(o["gw"])), pts[pts.size() - 1].y]]}
				_count("journey made")

func _journey(g: WorldGen, name: String) -> Dictionary:
	for j in g.journey_list():
		if String(j["name"]) == name:
			var full: Dictionary = g.journey_get(j["id"])
			full["id"] = j["id"]
			return full
	return {}

# -- the check ----------------------------------------------------------------
func _check(g: WorldGen, d: String, o: Dictionary, at: String) -> void:
	var now := _now(g)
	var rows: Array = g.regenerate_unfitted()
	var listed := {}
	for r in rows:
		listed["%s:%s" % [r["kind"], str(r.get("id", ""))]] = true
	var live := {}
	for l in o["links"].values():
		var p: PackedStringArray = String(l["key"]).split(":")
		for x in g.vault_links_for(p[0], int(p[1])):
			live[String(x["link_id"])] = true
	for id in o["links"]:
		var l: Dictionary = o["links"][id]
		var kind: String = String(l["key"]).get_slice(":", 0)
		_count("note looks")
		if not live.has(id):
			_bad("LOST", "%s: note link gone from %s" % [at, l["key"]])
			continue
		if now.has(l["key"]):
			var worst := 2
			for was in l["was"]:
				worst = mini(worst, _same(now[l["key"]], was, o))
			_count("attached %s" % kind)
			if worst == 0:
				_bad("WRONG", "%s: %s written %s now %s" % [at, l["key"], str(l["was"]), str(now[l["key"]])])
			elif worst == 1 and kind != "continent":
				var names: Array = []
				for was in l["was"]:
					names += [was["name"]] + was.get("also", [])
				if not (now[l["key"]]["name"] in names):
					_count("other-name, its note in the list" if listed.has("link:" + id) else "other-name, not in the list")
					_bad("other-name", "%s: %s written %s now %s" % [at, l["key"], l["was"][0]["name"], now[l["key"]]["name"]])
				else:
					_count("moved, same name")
		else:
			_count("detached %s" % kind)
			if not listed.has("link:" + id):
				_bad("UNLISTED", "%s: %s detached and not in the list" % [at, l["key"]])
	for id in o["deleted"]:
		var p: PackedStringArray = String(o["deleted"][id]).split(":")
		for x in g.vault_links_for(p[0], int(p[1])):
			if String(x["link_id"]) == id:
				_bad("GHOST", "%s: deleted note back on %s" % [at, o["deleted"][id]])
	## Conflicts.
	for c in g.conflict_list():
		var w: Dictionary = o["conflicts"].get(str(int(c["id"])), {})
		if w.is_empty():
			continue
		_count("conflict looks")
		var key: String = "settlement:%d" % int(c.get("anchor_tid", -1))
		if int(c.get("anchor_tid", -1)) != int(w["tid"]):
			_bad("WRONG conflict", "%s: conflict anchor changed %s -> %s" % [at, str(w["tid"]), str(c.get("anchor_tid"))])
		elif now.has(key):
			if _same(now[key], w["was"], o) == 0:
				_bad("WRONG conflict", "%s: on %s was %s" % [at, str(now[key]), str(w["was"])])
		elif not listed.has("conflict:%d" % int(c["id"])):
			_bad("UNLISTED conflict", "%s: conflict %d" % [at, int(c["id"])])
	## Frozen towns.
	var t: Array = g.get_settlements()
	for tid in o["frozen"]:
		_count("frozen looks")
		var key: String = "settlement:" + String(tid)
		if now.has(key):
			if _same(now[key], o["frozen"][tid], o) == 0:
				_bad("WRONG frozen", "%s: town %s on %s was %s" % [at, tid, str(now[key]), str(o["frozen"][tid])])
			for i in t.size():
				if int(t[i]["tid"]) == int(tid):
					var st: Dictionary = g.town_state(i, false)
					if not bool(st.get("frozen", false)):
						_bad("LOST frozen", "%s: town %s no longer frozen: %s" % [at, tid, str(st.keys())])
		elif not listed.has("town:" + tid):
			_bad("UNLISTED frozen", "%s: town %s" % [at, tid])
	if g.town_frozen_count() < o["frozen"].size():
		_bad("LOST frozen", "%s: %d frozen kept of %d" % [at, g.town_frozen_count(), o["frozen"].size()])
	## Journeys: an end must be on its own town, or where it was drawn.
	for j in g.journey_list():
		var w: Dictionary = o["journeys"].get(str(int(j["id"])), {})
		if w.is_empty():
			continue
		var pts: Array = g.journey_get(j["id"])["points"]
		var ends := [pts[0], pts[pts.size() - 1]]
		for e in 2:
			_count("journey end looks")
			var p: Vector2 = ends[e]
			var on := {}
			for s in t:
				if Vector2i(int(s["x"]), int(s["y"])) == Vector2i(p):
					on = _town(s)
			var drawn := Vector2(fposmod(float(w["drawn"][e][0]) + int(o["off"]), float(o["gw"])), w["drawn"][e][1])
			if not on.is_empty() and _same(on, w["ends"][e], o) > 0:
				_count("journey end on its town")
			elif p == drawn:
				_count("journey end kept as drawn")
				if not listed.has("journey:%d" % int(j["id"])):
					_bad("journey end kept, no row " + ("(after reopen)" if at.begins_with("reopen") or at.ends_with("reopened") else "(in session)"), "%s: journey %d end %d drawn %s; its town %s; there now %s; same place elsewhere %s" % [at, int(j["id"]), e, str(drawn), str(w["ends"][e]), str(on), str(t.filter(func(s): return _same(_town(s), w["ends"][e], o) > 0).map(_town))])
			else:
				var msg := "%s: journey %d end %d at %s on %s, its town %s, drawn %s" % [at, int(j["id"]), e, str(p), str(on), str(w["ends"][e]), str(drawn)]
				## Moved to somewhere that is not its town: silent when the list says nothing.
				_bad("journey moved, listed" if listed.has("journey:%d" % int(j["id"])) else "journey moved, SILENT", msg)

func _regen(g: WorldGen, lat: float, sea: float) -> void:
	g.set_params({"climate.lat_n": lat, "sea_level": sea})
	if g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()) != true:
		_bad("FAIL", "regenerate")

# -- steps --------------------------------------------------------------------
func step_make(d: String) -> void:
	var g := WorldGen.new()
	var params := {"tect.plates": 6 + seed_now % 7}
	if _has("--turn"):
		params["world"] = true
	g.set_params(params)
	g.generate_sized(seed_now, KM, 256, 164)
	_connect(g, d)
	var o := {"lat": g.get_params()["climate.lat_n"], "sea": g.get_params()["sea_level"], "gw": 256, "off": 0, "n": 0,
		"links": {}, "deleted": {}, "conflicts": {}, "frozen": {}, "journeys": {}, "turned": false}
	var now := _now(g)
	for k in now:
		_write(g, d, o, k, now, "home")
	for i in 3:
		_bind_more(g, o, now, "home%d" % i)
	_check(g, d, o, "home")
	_save(g, d, "w0.ctl", o)

## One change of the open world.
func _change(g: WorldGen, d: String, o: Dictionary, k: int) -> String:
	var roll := rng.randi() % 10
	if _has("--turn") and roll < 3:
		var r: Dictionary = g.center_landmasses()
		if int(r.get("offset", 0)) == 0:
			return "centre(nothing)"
		## The engine reads an old column as `new + offset` (regen_turn::col_before).
		o["off"] = posmod(int(o["off"]) - int(r["offset"]), int(o["gw"]))
		o["turned"] = true
		_count("turned")
		return "centre"
	if roll < 6 or k == 1 or _has("--calm") or (roll >= 8 and _has("--nopop")):
		_regen(g, float(o["lat"]) + rng.randf_range(-40.0, 40.0), float(o["sea"]) + (rng.randf_range(-0.06, 0.06) if rng.randf() < 0.5 else 0.0))
		return "dial"
	if roll < 8:
		g.recompute_civilisation()
		return "recompute"
	g.civ_populate()
	_count("conflicts unanchored by Populate", o["conflicts"].size())
	o["conflicts"] = {}
	return "populate"

func step_walk(d: String) -> void:
	var k := int(_arg("--k", "1"))
	var o := _oracle(d)
	var g := _open(d, "w%d.ctl" % (k - 1))
	_check(g, d, o, "reopen%d" % k)
	for change in 2:
		var how := _change(g, d, o, k if change == 0 else 9)
		_count("change " + how)
		if how == "centre":
			if rng.randf() < 0.5:
				_save(g, d, "turned.ctl", o)
				g = _open(d, "turned.ctl")
				_count("turned map saved and reopened before the regenerate")
			if g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()) != true:
				_bad("FAIL", "regenerate after centre")
		var at := "w%d.%d %s" % [k, change, how]
		_check(g, d, o, at)
		var now := _now(g)
		## Notes written while away, on about half of what is there.
		var keys: Array = now.keys()
		for key in keys:
			if rng.randf() < 0.35 and not _has("--quiet"):
				_write(g, d, o, key, now, "w%d.%d" % [k, change])
		## Edited and deleted ones.
		var ids: Array = o["links"].keys()
		for i in (0 if _has("--quiet") else 4):
			if not ids.is_empty():
				_edit_note(g, d, o, ids[rng.randi() % ids.size()], now)
		for i in 2:
			ids = o["links"].keys()
			if ids.is_empty():
				break
			var id: String = ids[rng.randi() % ids.size()]
			var p: PackedStringArray = String(o["links"][id]["key"]).split(":")
			if g.vault_detach(id):
				o["deleted"][id] = o["links"][id]["key"]
				o["links"].erase(id)
				_count("deleted")
		_bind_more(g, o, now, "w%d_%d" % [k, change])
		_check(g, d, o, at + " +notes")
	## A town renamed, another deleted (and the borders computed again, as a user would).
	var t: Array = g.get_settlements()
	if t.size() > 4 and not _has("--calm"):
		var i := rng.randi() % t.size()
		var old := _ident(_town(t[i]), o)
		var tid := int(t[i]["tid"])
		var new_name := "Kingsport %d %d %d" % [seed_now, k, tid]
		if g.civ_edit_settlement(i, {"name": new_name}):
			_count("renamed")
			_rename(o, old, new_name)
		var j := (i + 1 + rng.randi() % (t.size() - 1)) % t.size()
		if j != i and g.civ_delete_settlement(j):
			_count("town deleted")
			g.recompute_civilisation()
			## A deleted town's frozen drawing and notes are meant to wait, listed.
		_check(g, d, o, "w%d town ops" % k)
	_save(g, d, "w%d.ctl" % k, o)

## A rename by the user: everything written on the place that bore the old name there knows the new one too.
func _rename(o: Dictionary, old: Dictionary, name: String) -> void:
	var all: Array = o["frozen"].values()
	for l in o["links"].values():
		all += l["was"]
	for c in o["conflicts"].values():
		all.append(c["was"])
	for j in o["journeys"].values():
		all += j["ends"]
	for was in all:
		if not was.has("shape") and int(was["x"]) == int(old["x"]) and int(was["y"]) == int(old["y"]) \
				and (was["name"] == old["name"] or old["name"] in was.get("also", [])):
			was["also"] = was.get("also", []) + [name]

func step_home(d: String) -> void:
	var k := int(_arg("--k", "5"))
	var o := _oracle(d)
	var g := _open(d, "w%d.ctl" % (k - 1))
	_check(g, d, o, "reopen-home")
	_regen(g, float(o["lat"]), float(o["sea"]))
	_check(g, d, o, "HOME")
	var now := _now(g)
	for l in o["links"].values():
		if l["when"] == "home":
			_count("home notes " + ("on" if now.has(l["key"]) else "off"))
	for l in o["links"].values():
		if l["when"] != "home" or now.has(l["key"]) or l["was"][0].has("shape"):
			continue
		var kind: String = String(l["key"]).get_slice(":", 0)
		var there: Array = now.keys().filter(func(k): return String(k).begins_with(kind + ":") and _same(now[k], l["was"][0], o) == 2)
		_count("home note off, place " + ("there" if not there.is_empty() else "gone"))
		if not there.is_empty():
			print("  off-but-there seed %d: %s (%s) now %s; written %s" % [seed_now, l["key"], l["was"][0]["name"], str(there), str(l["was"])])
	_save(g, d, "home.ctl", o)
	var h := _open(d, "home.ctl")
	_check(h, d, o, "HOME reopened")
