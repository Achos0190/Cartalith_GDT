extends SceneTree
## FX-08a verifier probe: attacks on `regenerate_sized` (own cases, not the lane's). Headless; no pixel is read.
## Usage: --headless --path <copy> --script _v08_probe.gd -- <out dir> <case,case,...>
## Must never write outside <out dir>. Prints facts; `BAD` lines are findings, not harness errors.
const SEED := 24601
const KM := 800.0
var out := ""

func towns(g) -> Dictionary:
	var d := {}
	for t in g.get_settlements():
		if d.has(int(t["tid"])):
			print("  BAD duplicate tid ", t["tid"], ": ", d[int(t["tid"])]["name"], " and ", t["name"])
		d[int(t["tid"])] = t
	return d

func regen(g, tag := "") -> bool:
	var ok: bool = g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height())
	if not ok:
		print("  ", tag, " REFUSED ", g.regenerate_plan(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()).get("reason"))
	return ok

func fresh(gw := 256, gh := 164, params := {}) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.set_params(params)
	print("  generate ", g.generate_sized(SEED, KM, gw, gh), " towns ", g.get_settlements().size())
	return g

func save(g, name: String) -> void:
	var r: Dictionary = g.project_save_with_documents(out.path_join(name), g.project_engine_built_documents())
	if not r.get("ok", false):
		print("  BAD save ", name, " ", r)

func attach(g, kind: String, id: int, label: String) -> void:
	var v := out.path_join("vault")
	DirAccess.make_dir_recursive_absolute(v)
	var f := FileAccess.open(v.path_join("Note.md"), FileAccess.WRITE)
	f.store_string("# Note\n\n```chronos\n* [120] A thing\n```\n")
	f.close()
	g.vault_connect(v, "v08")
	print("  attach ", kind, ":", id, " (", label, ") ", g.vault_attach(kind, id, label, "Note.md", "").get("ok"))

func unfitted(g) -> Array:
	var a := []
	for r in g.regenerate_unfitted():
		a.append("%s#%s %s stored=%s: %s" % [r["kind"], r.get("id", ""), r.get("name", ""), r["stored"], r["reason"]])
	return a

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	out = a[0]
	for c in a[1].split(","):
		print("=== ", c)
		call(c)
	quit(0)

# --- roads, lanes and claims the user removed
func roads() -> void:
	var g := fresh()
	var n: int = g.get_roads().size()
	var l: int = g.get_sea_routes().size()
	print("  delete generated way 0: ", g.way_delete("generated", 0), "  sea lane 0: ", g.way_delete("sea_lane", 0) if l > 0 else "none")
	print("  ways ", n, " -> ", g.get_roads().size(), " lanes ", l, " -> ", g.get_sea_routes().size())
	var plan: Dictionary = g.regenerate_plan(SEED, KM, 256, 164)
	print("  plan kept=", plan["kept"], " lost=", plan["lost"])
	regen(g)
	print("  after regenerate ways ", g.get_roads().size(), " lanes ", g.get_sea_routes().size(), " unfitted ", unfitted(g))
	print("  clear ways: ", g.civ_clear_ways())
	regen(g)
	print("  after clear+regenerate ways ", g.get_roads().size(), " unfitted ", unfitted(g))
	var t: Dictionary = g.civ_clear_territory()
	regen(g)
	print("  after clear territory (", t, ")+regenerate, cells cleared by a second clear ", g.civ_clear_territory(), " unfitted ", unfitted(g))
	print("  clear places: ", g.civ_clear_places())
	regen(g)
	print("  after clear places+regenerate towns ", g.get_settlements().size(), " unfitted ", unfitted(g))
	# last faction removed
	var h := fresh()
	var f0: int = h.get_factions().size()
	h.civ_remove_faction()
	var f1: int = h.get_factions().size()
	regen(h)
	print("  factions ", f0, " removed-> ", f1, " regenerate-> ", h.get_factions().size(), " unfitted ", unfitted(h))
	var held := 0
	for x in h.get_settlements():
		held += 1 if int(x["faction"]) >= f1 else 0
	print("  towns held by the removed faction's number after: ", held)

# --- a map re-centred: the civilisation is gone, the links are not
func centre() -> void:
	var g := fresh(256, 128, {"world": true})
	print("  world mode ", g.get_params()["world"])
	var before := towns(g)
	var ids := before.keys()
	var pick: int = ids[ids.size() - 1]
	var first: int = ids[4]
	for id in ids:
		g.vault_attach("settlement", id, before[id]["name"], "Note.md", "") if id != first else attach(g, "settlement", id, before[id]["name"])
	var img_label: int = g.label_create(50.0, 60.0, "Before the turn")
	if not OS.has_environment("V08_NOBORDER"):
		border(g)
	var r: Dictionary = g.center_landmasses()
	print("  centre ", r, " towns now ", g.get_settlements().size(), " label ", img_label)
	g.label_create(80.0, 60.0, "After the turn")
	g.poi_add(80.0, 60.0, "ruin", "After pin")
	var lat := float(g.get_params()["climate.lat_n"])
	print("  plan ", g.regenerate_plan(SEED, KM, 256, 128))
	g.set_params({"climate.lat_n": lat - 12.0, "sea_level": float(g.get_params()["sea_level"]) + 0.03})
	regen(g)
	var after := towns(g)
	for id in ids:
		var n = after.get(id)
		print("  link settlement:", id, " was ", before[id]["name"], " @", before[id]["x"], ",", before[id]["y"], " now ", "nothing" if n == null else "%s @%d,%d" % [n["name"], n["x"], n["y"]])
		if n != null and (n["x"] != before[id]["x"] or n["y"] != before[id]["y"]):
			print("  BAD the note opens on another town")
	print("  unfitted ", unfitted(g))

# --- the plain Auto-populate while edits wait
func populate() -> void:
	var g := fresh()
	var b := towns(g)
	for i in range(b.size()):
		g.civ_edit_settlement(i, {"history": "note %d" % i})
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 12.0})
	regen(g)
	var w := unfitted(g).size()
	print("  away: towns ", g.get_settlements().size(), " waiting ", w)
	print("  civ_populate (today's Auto-populate) ", g.civ_populate().get("ok"))
	var t := towns(g)
	print("  after it: towns ", t.size(), " ids ", t.keys().min(), "..", t.keys().max())
	g.set_params({"climate.lat_n": lat})
	regen(g)
	var back := towns(g)
	print("  back: towns ", g.get_settlements().size(), " distinct ids ", back.size())
	var wrong := 0
	var right := 0
	for i in range(g.get_settlements().size()):
		var s: Dictionary = g.get_settlements()[i]
		var e: Dictionary = g.get_settlement_extras(i) if g.has_method("get_settlement_extras") else {}
		var id: int = s["tid"]
		if b.has(id) and (b[id]["x"] != s["x"] or b[id]["y"] != s["y"]):
			wrong += 1
	print("  towns carrying an original id at another cell: ", wrong)
	save(g, "populate_back.ctl")

# --- the user's value happens to equal what the other dial generates
func coincide() -> void:
	var a := fresh()
	var b := fresh()
	b.set_params({"civ.factions": 7})
	regen(b)
	var ta := towns(a)
	var tb := towns(b)
	var done := 0
	for id in ta:
		if not tb.has(id) or tb[id]["faction"] == ta[id]["faction"] or done >= 1:
			continue
		var want: int = tb[id]["faction"]
		if want < 1 or want >= a.get_factions().size():
			continue
		done += 1
		var idx := ta.keys().find(id)
		print("  town ", ta[id]["name"], " generated faction ", ta[id]["faction"], "; the user gives it to ", want, ": ", a.civ_edit_settlement(idx, {"faction": want}))
		regen(a)
		print("  regenerate, nothing changed: faction ", towns(a)[id]["faction"])
		a.set_params({"civ.factions": 7})
		regen(a)
		print("  dial 7: faction ", towns(a)[id]["faction"])
		a.set_params({"civ.factions": 6})
		regen(a)
		var now: int = towns(a)[id]["faction"]
		print("  dial back to 6: faction ", now, "  unfitted ", unfitted(a))
		if now != want:
			print("  BAD the user's faction is lost and nothing says so")
	print("  cases ", done)
	# the same with a faction's technology and the base technology dial
	var c := fresh()
	print("  tech of faction 2: ", _fac(c, 2).get("ag_tech"), " base dial ", c.get_params().get("civ.base_ag_tech"))
	c.set_params({"civ.base_ag_tech": 2})
	regen(c)
	var made = _fac(c, 2).get("ag_tech")
	var d := fresh()
	print("  the dial at 2 seeds ", made, "; the user sets it: ", d.civ_set_faction_field(2, "ag_tech", str(made)))
	d.set_params({"civ.base_ag_tech": 2})
	regen(d)
	d.set_params({"civ.base_ag_tech": 1})
	regen(d)
	print("  after dial away and back: ", _fac(d, 2).get("ag_tech"), " unfitted ", unfitted(d))

# --- notes and timeline decisions on things that are gone
func dangling() -> void:
	var g := fresh()
	g.landmark_run()
	var marks: Array = g.landmark_names()
	print("  landmarks ", marks.size(), " first ", marks[0] if marks.size() > 0 else {})
	var t := towns(g)
	for id in t:
		attach(g, "settlement", id, t[id]["name"]) if id <= 1 else null
	var kinds: PackedStringArray = g.vault_entity_kinds()
	print("  kinds ", kinds)
	for m in marks:
		if m.has("id"):
			g.vault_attach("landmark", int(m["id"]), "LM " + str(m.get("name", "")), "Note.md", "")
	for id in t:
		g.vault_attach("settlement", id, t[id]["name"], "Note.md", "")
	var last: int = t.keys()[t.size() - 1]
	for id in t:
		var r: Dictionary = g.timeline_decide("Note.md", "chronos", 0, "link", "settlement", id, 0)
		if id == t.keys()[0]:
			print("  timeline_decide ", r)
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 25.0, "sea_level": 0.55})
	regen(g)
	g.landmark_run()
	var now := towns(g)
	var gone := 0
	for id in t:
		gone += 0 if now.has(id) else 1
	print("  towns gone ", gone, " of ", t.size())
	var by := {}
	for r in g.regenerate_unfitted():
		by[r["kind"]] = int(by.get(r["kind"], 0)) + 1
	print("  unfitted by kind ", by)
	var lm := 0
	var there := {}
	for m in g.landmark_names():
		there[m.get("id")] = true
	for l in g.vault_all_links():
		if l["entity_kind"] == "landmark" and not there.has(l["entity_id"]):
			lm += 1
	print("  landmark notes whose landmark is gone: ", lm)
	save(g, "dangling.ctl")

# --- refusals change nothing, whole archive
func refuse() -> void:
	var g := fresh()
	g.civ_edit_settlement(1, {"name": "Edited", "history": "h"})
	g.poi_add(60.0, 60.0, "ruin", "P")
	g.label_create(50.0, 50.0, "L")
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(60.0, 60.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("x")
	save(g, "ref_0.ctl")
	var u: bool = g.can_undo()
	var n := 0
	for c in [[SEED + 1, KM, 256, 164], [SEED, KM, 257, 164], [SEED, KM, 256, 165], [SEED, KM + 0.5, 256, 164], [-SEED, KM, 256, 164], [SEED, 0.0 if KM != 800.0 else -5.0, 256, 164]]:
		var ok: bool = g.regenerate_sized(c[0], c[1], c[2], c[3])
		n += 1
		print("  ", c, " ran=", ok, " undo kept=", g.can_undo() == u)
		if not ok:
			save(g, "ref_%d.ctl" % n)
		else:
			break
	g.set_params({"world": true})
	print("  world type: ran=", regen(g, "world type"))
	g.set_params({"world": false})
	save(g, "ref_world.ctl")
	var im := Image.create(128, 82, false, Image.FORMAT_L8)
	for y in range(82):
		for x in range(128):
			im.set_pixel(x, y, Color.from_hsv(0, 0, clampf(0.9 - Vector2(x - 64, y - 41).length() / 60.0, 0.05, 1.0)))
	im.save_png(out.path_join("hm.png"))
	var i := WorldGen.new()
	print("  import ", i.import_heightmap(out.path_join("hm.png"), SEED, KM, 256), " ", i.get_width(), "x", i.get_height())
	i.poi_add(100.0, 60.0, "ruin", "P")
	save(i, "imp_0.ctl")
	print("  imported: ran=", regen(i, "imported"))
	save(i, "imp_1.ctl")

# --- undo and redo afterwards
func undo() -> void:
	var g := fresh()
	g.sculpt_set_feature("hills")
	for k in range(3):
		g.sculpt_begin_stroke()
		g.sculpt_add_point(60.0 + 5 * k, 60.0)
		g.sculpt_end_stroke()
		g.sculpt_commit("x")
	g.poi_add(60.0, 60.0, "ruin", "P")
	g.way_delete("generated", 0)
	g.label_create(50.0, 50.0, "L")
	g.undo_last()
	print("  before: can_undo ", g.can_undo(), " redo ", g.redo_available())
	regen(g)
	print("  after: can_undo ", g.can_undo(), " redo ", g.redo_available())
	save(g, "undo_0.ctl")
	print("  undo -> '", g.undo_last(), "' redo -> '", g.redo_last(), "' revert ", g.undo_revert_to(0), " rename undo ", g.ns_can_undo_rename())
	save(g, "undo_1.ctl")
	g.poi_add(70.0, 60.0, "ruin", "Q")
	print("  a new edit undoes: '", g.undo_last(), "' pois ", g.poi_list().size(), " redo '", g.redo_last(), "' pois ", g.poi_list().size(), " then undo twice '", g.undo_last(), "' '", g.undo_last(), "' pois ", g.poi_list().size())

# --- dial away and back, three times, through a save and a reopen; and what an older build does to the file
func parked() -> void:
	var g := fresh()
	for i in range(g.get_settlements().size()):
		g.civ_edit_settlement(i, {"history": "note %d" % i})
	g.civ_edit_settlement(0, {"name": "Kingsport", "kind": "city", "population": 5555})
	g.civ_delete_settlement(3)
	var c = _dry(g)
	print("  hand-placed at ", c, " ", g.civ_drop_settlement(c.x, c.y, "town", 1, "Handmade", false))
	g.recompute_civilisation()
	var lat := float(g.get_params()["climate.lat_n"])
	regen(g)
	save(g, "park_0.ctl")
	for k in [12.0, 25.0, -9.0]:
		g.set_params({"climate.lat_n": lat + k})
		regen(g)
		print("  lat ", lat + k, " towns ", towns(g).size(), " waiting ", unfitted(g).size())
	save(g, "park_away.ctl")
	var h := WorldGen.new()
	print("  reopen ", h.project_open(out.path_join("park_away.ctl")).get("ok"))
	h.set_params({"climate.lat_n": lat})
	regen(h)
	print("  back: towns ", towns(h).size(), " unfitted ", unfitted(h))
	save(h, "park_back.ctl")
	g.set_params({"climate.lat_n": lat})
	regen(g)
	save(g, "park_back_live.ctl")

func _dry(g) -> Vector2i:
	for t in g.get_settlements():
		for d in [Vector2i(3, 0), Vector2i(-3, 0), Vector2i(0, 3), Vector2i(0, -3), Vector2i(4, 4)]:
			var q: Vector2i = Vector2i(int(t["x"]), int(t["y"])) + d
			var s: Dictionary = g.sample_cell(q.x, q.y)
			if float(s.get("elevation_m", -1.0)) > 20.0 and String(s.get("water", "land")) == "land":
				return q
	return Vector2i(-1, -1)

# --- a bent journey, away and back
func journey() -> void:
	var g := fresh()
	var t: Array = g.get_settlements()
	g.route_begin("land")
	for i in [0, 2, 1]:
		g.route_append_stop(float(t[i]["x"]), float(t[i]["y"]))
	print("  commit ", g.route_commit(), " save ", g.journey_save("Bent", "", g.route_count() - 1, 100))
	save(g, "jr_0.ctl")
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 3.0})
	regen(g)
	print("  away: ", unfitted(g))
	g.set_params({"climate.lat_n": lat})
	regen(g)
	print("  back: ", unfitted(g))
	save(g, "jr_back.ctl")

# --- the shell reads and edits while the worker regenerates
func threads() -> void:
	var g := fresh()
	g.poi_add(60.0, 60.0, "ruin", "P")
	var w := Thread.new()
	w.start(g.regenerate_sized.bind(SEED, KM, 256, 164))
	OS.delay_msec(150)
	var t := Time.get_ticks_msec()
	var r = g.poi_add(70.0, 60.0, "ruin", "During")
	print("  poi_add during the run -> ", r, " after ", Time.get_ticks_msec() - t, " ms, still running ", w.is_alive())
	var k = g.get_settlements()
	print("  get_settlements during -> ", typeof(k))
	print("  regenerate ", w.wait_to_finish(), " pois ", g.poi_list().size())

# --- near matches over a sweep: is an attached town ever nearer to another old town than to its own?
func sweep() -> void:
	var cases := []
	for v in [0.5, 1.0, 2.0, 4.0, -1.0, -3.0]:
		cases.append(["climate.lat_n", v])
	for v in [0.002, 0.005, 0.01, -0.003, -0.01]:
		cases.append(["sea_level", v])
	for v in [1, 2, 4]:
		cases.append(["stream.iters", v])
	for v in [0.05, 0.1, 0.3, -0.1]:
		cases.append(["river_density", v])
	for v in [0.02, 0.05, -0.05]:
		cases.append(["climate.rain_k", v])
	var near := 0
	var exact := 0
	var bad := 0
	for c in cases:
		var g := WorldGen.new()
		g.set_params({"tect.plates": 9})
		g.generate_sized(SEED, KM, 384, 246)
		var was := towns(g)
		for i in range(was.size()):
			g.civ_edit_settlement(i, {"history": "n"})
		var v = g.get_params()[c[0]]
		g.set_params({c[0]: v + c[1]})
		if not regen(g):
			continue
		var now := towns(g)
		for id in was:
			if not now.has(id):
				continue
			var p := Vector2(was[id]["x"], was[id]["y"])
			var q := Vector2(now[id]["x"], now[id]["y"])
			if p == q:
				exact += 1
				continue
			near += 1
			for o in was:
				if o != id and Vector2(was[o]["x"], was[o]["y"]).distance_to(q) < p.distance_to(q):
					bad += 1
					print("  ", c, ": ", was[id]["name"], " ", p, " -> ", q, " but ", was[o]["name"], " ", Vector2(was[o]["x"], was[o]["y"]), " was nearer")
	print("  cases ", cases.size(), " same cell ", exact, " moved ", near, " nearer to another ", bad)

# --- a recorded year: does it still know the towns when the dial comes back? (nothing edited)
func years() -> void:
	var g := fresh()
	g.civ_add_year(100)
	g.civ_add_year(200)
	var t := towns(g)
	print("  before: ", _yd(g))
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 3.0})
	regen(g)
	g.set_params({"climate.lat_n": lat})
	regen(g)
	var n := towns(g)
	var lost := 0
	for id in t:
		if not n.has(id) or n[id]["x"] != t[id]["x"]:
			lost += 1
	print("  towns whose recorded id no longer names them: ", lost, " of ", t.size(), "; now: ", _yd(g), " unfitted ", unfitted(g))
	regen(g)
	print("  after one more: ", unfitted(g))

func _yd(g) -> String:
	return "removed since year 100: %d, diff %s" % [g.civ_year_diff_removed(100).size(), str(g.civ_year_diff(100)).left(160)]

# --- a tier, faction or population the other dial also generates
func coincide2() -> void:
	var dials := [["sea_level", 0.005], ["climate.lat_n", 2.0], ["stream.iters", 1], ["river_density", 0.1], ["civ.factions", 1], ["civ.factions", -2], ["climate.rain_k", 0.05]]
	var shown := {}
	for d in dials:
		var a := WorldGen.new()
		a.set_params({"tect.plates": 9})
		a.generate_sized(SEED, KM, 384, 246)
		var ta := towns(a)
		var v0 = a.get_params()[d[0]]
		var b := WorldGen.new()
		b.set_params({"tect.plates": 9})
		b.generate_sized(SEED, KM, 384, 246)
		b.set_params({d[0]: v0 + d[1]})
		regen(b)
		var tb := towns(b)
		for id in ta:
			if not tb.has(id):
				continue
			for f in ["kind", "faction", "population"]:
				if tb[id][f] == ta[id][f] or shown.get(f, 0) >= 1 or (f == "faction" and (int(tb[id][f]) < 1 or int(tb[id][f]) >= a.get_factions().size())):
					continue
				var u := WorldGen.new()
				u.set_params({"tect.plates": 9})
				u.generate_sized(SEED, KM, 384, 246)
				if not u.civ_edit_settlement(ta.keys().find(id), {f: tb[id][f]}):
					continue
				u.set_params({d[0]: v0 + d[1]})
				regen(u)
				u.set_params({d[0]: v0})
				regen(u)
				var z = towns(u).get(id)
				shown[f] = 1
				print("  ", d, " ", ta[id]["name"], " ", f, ": generated ", ta[id][f], ", the user set ", tb[id][f], ", after the dial went away and back ", z[f] if z != null else "gone", "" if z != null and z[f] == tb[id][f] else "  BAD lost, unfitted %s" % str(unfitted(u)))
	print("  shown ", shown)

# --- the world-type refusal alone, whole archive
func wtype() -> void:
	var g := fresh()
	g.poi_add(60.0, 60.0, "ruin", "P")
	save(g, "wt_0.ctl")
	g.set_params({"world": true})
	regen(g, "world type")
	g.set_params({"world": false})
	save(g, "wt_1.ctl")

# --- factions: the removed one, and who holds its number
func faction() -> void:
	var g := fresh()
	var b := towns(g)
	var last: int = g.get_factions().size() - 1
	g.civ_set_faction_field(last, "name", "Gone Realm")
	g.civ_remove_faction()
	regen(g)
	print("  roster names ", g.get_factions().map(func(f): return f.get("name")))
	for id in towns(g):
		var s = towns(g)[id]
		if int(s["faction"]) == last:
			print("  holds ", last, ": ", s["name"], " was ", b[id]["faction"] if b.has(id) else "new")

# --- a town of the user's on, and one cell from, the spot where another dial generates one
func onspot() -> void:
	var b := fresh()
	var lat := float(b.get_params()["climate.lat_n"])
	b.set_params({"climate.lat_n": lat + 12.0})
	regen(b)
	var a := fresh()
	var ta := towns(a)
	var tb := towns(b)
	var made := []
	for id in tb:
		if ta.has(id) or made.size() >= 4:
			continue
		var off := 0 if made.size() % 2 == 0 else 1
		var i: int = a.civ_drop_settlement(int(tb[id]["x"]) + off, int(tb[id]["y"]), "town", 1, "Mine %d" % made.size(), false)
		if i >= 0:
			var s = a.get_settlements()[i]
			made.append([s["tid"], s["name"], s["x"], s["y"], off])
			a.vault_attach("settlement", s["tid"], s["name"], "Note.md", "")
	a.set_params({"climate.lat_n": lat + 12.0})
	for k in ["away", "back"]:
		regen(a)
		var n := towns(a)
		for m in made:
			var s = n.get(int(m[0]))
			print("  ", k, " ", m, " -> ", "nothing" if s == null else "%s @%d,%d" % [s["name"], s["x"], s["y"]])
		var cells := {}
		for q in a.get_settlements():
			var c := Vector2i(q["x"], q["y"])
			if cells.has(c):
				print("  BAD two towns on one cell ", c, " ", cells[c], " and ", q["name"])
			cells[c] = q["name"]
		print("  ", k, " towns ", n.size(), " unfitted ", unfitted(a))
		a.set_params({"climate.lat_n": lat})

# --- the generate dies half way: is everything still there? `arm_<name>` makes the DLL panic once at that point (mutant DLL only)
func die() -> void:
	for at in ["die_terrain", "die_absorb", "die_replay", "die_second_pass"]:
		var g := fresh()
		g.civ_edit_settlement(1, {"name": "Edited", "history": "h", "faction": 3})
		g.poi_add(60.0, 60.0, "ruin", "P")
		g.label_create(50.0, 50.0, "L")
		g.sculpt_set_feature("hills")
		g.sculpt_begin_stroke()
		g.sculpt_add_point(60.0, 60.0)
		g.sculpt_end_stroke()
		g.sculpt_commit("x")
		g.paint_set_layer("biome")
		g.paint_set_brush(3, 4.0, 1.0, 0.0, false, true)
		g.paint_stroke_at(int(g.get_settlements()[0]["x"]), int(g.get_settlements()[0]["y"]))
		g.paint_commit()
		attach(g, "settlement", 2, "Edited")
		g.conflict_add({"name": "War", "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(50, 50)]), "anchor_kind": "settlement", "anchor_tid": 2})
		g.civ_add_year(100)
		g.recompute_civilisation()
		var had: Array = g.regenerate_kept()
		save(g, "die_0.ctl")
		FileAccess.open("C:/cw/fx08v/arm_" + at, FileAccess.WRITE).close()
		var ok = g.regenerate_sized(SEED, KM, 256, 164)
		print("  ", at, ": fired ", not FileAccess.file_exists("C:/cw/fx08v/arm_" + at), " returned ", ok, " towns ", g.get_settlements().size(), " kept now ", g.regenerate_kept())
		if g.get_width() > 0 and g.get_settlements().size() > 0:
			save(g, at + "_after.ctl")
		print("  ", at, ": again ", regen(g, at), " had ", had.size(), " kinds, has ", g.regenerate_kept().size(), "" if str(had) == str(g.regenerate_kept()) else "  BAD now " + str(g.regenerate_kept()) + " was " + str(had))
		save(g, at + ".ctl")

# --- a real town-switch change still warns on open
func frozen() -> void:
	var g := WorldGen.new()
	g.project_open("C:/cw/fx08v/keep/before.ctl")
	for k in ["urban_wall_hug", "urban_riverbank", "urban.wall_hug", "urban.riverbank", "town.wall_hug"]:
		if g.get_params().has(k):
			g.set_params({k: not g.get_params()[k]})
			print("  flipped ", k)
	save(g, "frozen_flip.ctl")
	var h := WorldGen.new()
	print("  warnings ", h.project_open(out.path_join("frozen_flip.ctl")).get("warnings"))

# --- the diff a new year shows after a dial went away and back, nothing edited
func years2() -> void:
	var g := fresh()
	g.civ_add_year(100)
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 3.0})
	regen(g)
	g.set_params({"climate.lat_n": lat})
	regen(g)
	g.civ_add_year(200)
	print("  removed towns in year 200 against 100: ", g.civ_year_diff_removed(200).size())
	g = fresh()
	g.civ_add_year(100)
	g.civ_add_year(200)
	for v in [lat + 3.0, lat]:
		g.set_params({"climate.lat_n": v})
		regen(g)
	g.civ_add_year(300)
	print("  two recorded years: removed towns in 200 against 100: ", g.civ_year_diff_removed(200).size(), " (nothing was edited; unfitted ", unfitted(g), ")")

# --- a waiting edit after save and reopen: is it still listed?
func listed() -> void:
	var g := WorldGen.new()
	g.project_open(out.path_join("park_away.ctl"))
	print("  reopened with waiting edits: unfitted ", g.regenerate_unfitted().size(), " kept ", g.regenerate_kept())

# --- a bent journey that is laid again: does the drawn route come back with the dial?
func journey2() -> void:
	for d in [["sea_level", 0.004], ["sea_level", 0.01], ["sea_level", 0.02], ["stream.iters", 1], ["river_density", 0.1], ["climate.lat_n", 2.0]]:
		var g := fresh()
		var t: Array = g.get_settlements()
		var n := 0
		for a in range(0, 12):
			for b in range(a + 1, 13):
				g.route_begin("land")
				for i in [a, (b + 3) % 13, b]:
					g.route_append_stop(float(t[i]["x"]), float(t[i]["y"]))
				if g.route_commit() >= 0:
					n += 1
					g.journey_save("J%d-%d" % [a, b], "", g.route_count() - 1, 100)
				if n >= 12:
					break
			if n >= 12:
				break
		var ids := []
		var was := {}
		for j in g.journey_list():
			ids.append(j["id"])
			was[j["id"]] = str(g.journey_get(j["id"]).get("points"))
		var v = g.get_params()[d[0]]
		g.set_params({d[0]: v + d[1]})
		regen(g)
		var laid := []
		for r in g.regenerate_unfitted():
			if r["kind"] == "journey" and String(r["reason"]).contains("laid again"):
				laid.append(int(r["id"]))
		g.set_params({d[0]: v})
		regen(g)
		var changed := 0
		for id in laid:
			changed += 1 if str(g.journey_get(id).get("points")) != was.get(id) else 0
		print("  ", d, " journeys ", ids.size(), " laid again ", laid.size(), "; after the dial is back, drawn route different: ", changed)

# --- are the three report rows no test holds (conflict, frozen town, drowned mark) really there?
func flags() -> void:
	var g := fresh()
	var t: Array = g.get_settlements()
	for i in range(t.size()):
		g.conflict_add({"name": "C%d" % i, "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(50, 50)]), "anchor_kind": "settlement", "anchor_tid": int(t[i]["tid"])})
		g.poi_add(float(t[i]["x"]), float(t[i]["y"]), "ruin", "P%d" % i)
	var fz := 0
	for i in range(t.size() - 1, 6, -1):
		if fz < 2 and g.town_freeze(i):
			fz += 1
	g.set_params({"climate.lat_n": float(g.get_params()["climate.lat_n"]) + 25.0, "sea_level": 0.5})
	regen(g)
	var by := {}
	for r in g.regenerate_unfitted():
		by[r["kind"]] = int(by.get(r["kind"], 0)) + 1
	print("  frozen ", fz, " unfitted by kind ", by, " towns kept ", g.town_frozen_count())

# ===================================================================== second round: the new code of `r1.5-fx08a-fix`

## A border stroke, without which "Center landmasses" panics on this build (case `turnplain`).
func border(g) -> void:
	var t: Dictionary = g.get_settlements()[0]
	g.civ_territory_paint_at(float(t["x"]), float(t["y"]), 2, 2.0, false)
	g.civ_territory_commit()

func world(params := {}) -> WorldGen:
	params["world"] = true
	return fresh(256, 128, params)

func dial(g, d: Dictionary) -> bool:
	g.set_params(d)
	return regen(g)

func sea(g) -> float:
	return float(g.get_params()["sea_level"])

func reopen(g, name: String) -> WorldGen:
	save(g, name)
	var h := WorldGen.new()
	var r: Dictionary = h.project_open(out.path_join(name))
	if not r.get("ok", false):
		print("  BAD reopen ", r)
	return h

# --- the button as an ordinary user presses it: no painted border
func turnplain() -> void:
	var g := world()
	print("  before: towns ", g.get_settlements().size())
	print("  centre -> ", g.center_landmasses(), " towns ", g.get_settlements().size(), " kept ", g.regenerate_kept(), " lost ", g.regenerate_plan(SEED, KM, 256, 128)["lost"])
	print("  regenerate ", regen(g), " towns ", g.get_settlements().size())

# --- what the turn does with everything the user removed or cleared
func turnremoved() -> void:
	var g := world()
	border(g)
	var w: int = g.get_roads().size()
	g.way_delete("generated", 0)
	g.way_delete("generated", 0)
	g.civ_delete_settlement(4)
	var n: int = g.get_settlements().size()
	g.center_landmasses()
	print("  plan ", g.regenerate_plan(SEED, KM, 256, 128)["kept"], " lost ", g.regenerate_plan(SEED, KM, 256, 128)["lost"])
	regen(g)
	print("  roads ", w, ", two deleted; after turn + regenerate ", g.get_roads().size(), "; towns ", n, " -> ", g.get_settlements().size(), " unfitted ", unfitted(g))
	var h := world()
	border(h)
	h.civ_clear_places()
	regen(h)
	print("  cleared world, regenerate: towns ", h.get_settlements().size())
	border2(h)
	print("  centre ", h.center_landmasses().get("offset"))
	regen(h)
	print("  cleared world, turn, regenerate: towns ", h.get_settlements().size(), " unfitted ", unfitted(h))

## A border stroke on a world without settlements.
func border2(g) -> void:
	g.civ_territory_paint_at(100.0, 50.0, 2, 2.0, false)
	g.civ_territory_commit()

# --- a town of an added faction, over a turn (the turn drops the roster)
func turnfaction() -> void:
	var g := world()
	border(g)
	print("  added ", g.civ_add_faction(), " factions ", g.get_factions().size())
	var f: int = int(g.get_factions()[g.get_factions().size() - 1]["id"])
	print("  town 1 to faction ", f, " ", g.civ_edit_settlement(1, {"faction": f, "name": "Seventhton"}))
	g.recompute_civilisation()
	g.center_landmasses()
	regen(g)
	var ids: Array = g.get_factions().map(func(x): return int(x["id"]))
	for s in g.get_settlements():
		if not ids.has(int(s["faction"])) and int(s["faction"]) != 0:
			print("  BAD ", s["name"], " belongs to faction ", s["faction"], ", the roster has ", ids)
	print("  roster ", ids, " unfitted ", unfitted(g))
	print("  recompute ", g.recompute_civilisation().get("ok"), " add faction ", g.civ_add_faction())
	save(g, "turnfaction.ctl")

# --- marks over a turn, once straight and once through a save and reopen: the same places?
func turnmarks() -> void:
	var pos := []
	for way in ["straight", "saved"]:
		var g := world()
		border(g)
		var t: Array = g.get_settlements()
		for i in range(5):
			g.label_create(float(t[i]["x"]) + 0.1 * i + 0.037, float(t[i]["y"]) + 1.0 / 3.0, "L%d" % i)
			g.poi_add(float(t[i]["x"]) + 0.123456789 * i, float(t[i]["y"]) + 0.7, "ruin", "P%d" % i)
		g.way_begin("track")
		g.way_append_point(20.3, 30.7)
		g.way_append_point(140.123, 60.1)
		g.way_commit()
		g.route_begin("land")
		g.route_append_stop(float(t[0]["x"]), float(t[0]["y"]))
		g.route_append_stop(float(t[1]["x"]), float(t[1]["y"]))
		print("  route ", g.route_commit(), " journey ", g.journey_save("J", "", g.route_count() - 1, 100))
		g.region_set(30.0, 20.0, 40.0, 30.0)
		g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.1, 100.0], [180.3, 140.0]], "radius_km": 6.0}, "rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
		g.paint_set_layer("biome")
		g.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
		g.paint_stroke_at(t[0]["x"], t[0]["y"])
		g.paint_commit()
		g.recompute_civilisation()
		print("  turn ", g.center_landmasses())
		if way == "saved":
			g = reopen(g, "turnmarks_open.ctl")
		regen(g)
		save(g, "turnmarks_%s.ctl" % way)
		var now := towns(g)
		var bad := 0
		var labels := []
		for i in range(5):
			labels.append(g.label_get(i))
			var s = now.get(int(t[i]["tid"]))
			var dx: float = fposmod(float(labels[i]["x"]) - float(s["x"]), 256.0) if s != null else -1.0
			if absf(dx - (0.1 * i + 0.037)) > 0.01:
				bad += 1
		print("  ", way, ": labels not beside their town ", bad, " unfitted ", unfitted(g))

# --- two turns, with a dial between them and a second regenerate
func turntwice() -> void:
	var g := world()
	border(g)
	var t := towns(g)
	for id in t:
		g.vault_attach("settlement", id, t[id]["name"], "Note.md", "") if id != t.keys()[0] else attach(g, "settlement", id, t[id]["name"])
	g.label_create(float(t[1]["x"]), float(t[1]["y"]), "At one")
	print("  turn 1 ", g.center_landmasses().get("offset"))
	dial(g, {"sea_level": sea(g) + 0.03})
	print("  towns ", towns(g).size(), " waiting ", unfitted(g).size())
	border(g)
	print("  turn 2 ", g.center_landmasses().get("offset"))
	dial(g, {"sea_level": sea(g) - 0.03})
	var n := towns(g)
	var l: Dictionary = g.label_get(0)
	var off := {}
	var wrong := 0
	for id in t:
		if n.has(id):
			var o := posmod(int(t[id]["x"]) - int(n[id]["x"]), 256)
			off[o] = int(off.get(o, 0)) + 1
			wrong += 1 if n[id]["y"] != t[id]["y"] or n[id]["name"] != t[id]["name"] else 0
	print("  back: towns ", n.size(), " of ", t.size(), " column moves ", off, " other place ", wrong, "; label at ", l["x"], " town one at ", n[1]["x"] if n.has(1) else "-", " unfitted ", unfitted(g))
	regen(g)
	print("  once more: label at ", g.label_get(0)["x"], " towns ", towns(g).size())
	# undo reaches over a turn?
	var u := world()
	border(u)
	u.sculpt_set_feature("hills")
	u.sculpt_begin_stroke()
	u.sculpt_add_point(60.0, 60.0)
	u.sculpt_end_stroke()
	u.sculpt_commit("x")
	u.center_landmasses()
	print("  sculpt, turn, undo -> '", u.undo_last(), "' can_undo ", u.can_undo())

# --- "put it on the map"
func put() -> void:
	var g := fresh()
	var t := towns(g)
	for i in range(t.size()):
		g.civ_edit_settlement(i, {"history": "note %d" % i, "name": "Named %d" % i})
	var lat := float(g.get_params()["climate.lat_n"])
	dial(g, {"climate.lat_n": lat + 25.0})
	var wait := []
	for r in g.regenerate_unfitted():
		if r["kind"] == "place":
			wait.append(int(r["id"]))
	print("  waiting ", wait)
	var a: int = wait[0]
	print("  put ", a, " ", g.civ_put_on_map(a), " again ", g.civ_put_on_map(a))
	for bad in [0, -1, 999999, t.keys()[0]]:
		if towns(g).has(bad) or not wait.has(bad):
			print("  put ", bad, " ", g.civ_put_on_map(bad))
	# another town on the spot of the second
	var b: int = wait[1]
	print("  a town on its spot ", g.civ_drop_settlement(int(t[b]["x"]), int(t[b]["y"]), "town", 1, "Squatter", false), " put ", g.civ_put_on_map(b))
	# rename the first after putting it, delete the third after putting it
	var i := _index(g, a)
	g.civ_edit_settlement(i, {"name": "Renamed after", "faction": 3})
	var c: int = wait[2]
	print("  put ", c, " ", g.civ_put_on_map(c).get("ok"), " delete it ", g.civ_delete_settlement(_index(g, c)))
	# one goes to the map on ground that then drowns
	var d: int = wait[3]
	print("  put ", d, " ", g.civ_put_on_map(d).get("ok"))
	g.recompute_civilisation()
	regen(g)
	var h := reopen(g, "put.ctl")
	for x in [[g, "live"], [h, "reopened"]]:
		var q: WorldGen = x[0]
		dial(q, {"climate.lat_n": lat})
		var n := towns(q)
		print("  ", x[1], " back: towns ", n.size(), "; ", a, " ", n[a]["name"] if n.has(a) else "gone", " faction ", n[a]["faction"] if n.has(a) else "-", " note '", q.civ_settlement_details(_index(q, a)).get("history"), "'; deleted ", c, " there: ", n.has(c), "; ", b, " there: ", n.has(b), "; ", d, " there: ", n.has(d), "; unfitted ", unfitted(q))
		var cells := {}
		for s in q.get_settlements():
			var k := Vector2i(s["x"], s["y"])
			if cells.has(k):
				print("  BAD two towns on ", k, ": ", cells[k], ", ", s["name"])
			cells[k] = s["name"]
	# a waiting town, then plain Auto-populate, then put
	var p := fresh()
	for k in range(13):
		p.civ_edit_settlement(k, {"history": "n%d" % k})
	dial(p, {"climate.lat_n": lat + 25.0})
	p.civ_populate()
	var w2 := []
	for r in p.regenerate_unfitted():
		if r["kind"] == "place":
			w2.append(int(r["id"]))
	print("  after Auto-populate waiting ", w2.size(), " put ", p.civ_put_on_map(w2[0]) if w2.size() > 0 else "-")
	towns(p)

func _index(g, tid: int) -> int:
	var a: Array = g.get_settlements()
	for i in range(a.size()):
		if int(a[i]["tid"]) == tid:
			return i
	return -1

# --- removals: another id, a dial, a new town between, recorded again
func removed() -> void:
	var g := fresh()
	var net := func(q): return q.get_roads().map(func(r): return String(r["name"]))
	var full: Array = net.call(g)
	var lat := float(g.get_params()["climate.lat_n"])
	for k in [2, 5]:
		g.way_delete("generated", k)
	g.way_delete("sea_lane", 1)
	var had: Array = net.call(g)
	var lanes: int = g.get_sea_routes().size()
	for v in [lat + 12.0, lat + 25.0, lat - 9.0]:
		dial(g, {"climate.lat_n": v})
	g = reopen(g, "removed.ctl")
	dial(g, {"climate.lat_n": lat})
	var now: Array = net.call(g)
	print("  roads ", full.size(), " had ", had.size(), " after three dials, reopen, back ", now.size(), " same names ", _sorted(had) == _sorted(now), " lanes ", lanes, " -> ", g.get_sea_routes().size())
	if _sorted(had) != _sorted(now):
		print("   had ", _sorted(had), "\n   now ", _sorted(now))
	# undo a deletion, then regenerate
	var u := fresh()
	u.way_delete("generated", 0)
	u.undo_last()
	regen(u)
	print("  deleted and undone: ", u.get_roads().size(), " of ", full.size())
	# a road whose town is deleted too, then the town is not wanted back
	var d := fresh()
	d.civ_delete_settlement(0)
	var after: int = d.get_roads().size()
	d.recompute_civilisation()
	var rec: Array = net.call(d)
	regen(d)
	print("  a town deleted: roads ", after, " recompute ", rec.size(), " regenerate ", d.get_roads().size(), " same ", _sorted(rec) == _sorted(net.call(d)))
	# delete a town, do NOT recompute, delete a road, regenerate
	var e := fresh()
	e.civ_delete_settlement(0)
	var gone := String(e.get_roads()[6]["name"])
	e.way_delete("generated", 6)
	regen(e)
	print("  town 0 and then road '", gone, "' deleted without a recompute: that road there after a regenerate: ", net.call(e).has(gone), " roads ", e.get_roads().size())
	# the only lane
	var f := fresh()
	while f.get_sea_routes().size() > 0:
		f.way_delete("sea_lane", 0)
	dial(f, {"climate.lat_n": lat + 25.0})
	var ref := fresh()
	dial(ref, {"climate.lat_n": lat + 25.0})
	print("  every lane deleted one by one; another world's lanes: ", f.get_sea_routes().size(), " of ", ref.get_sea_routes().size(), " unfitted ", unfitted(f), " kept ", f.regenerate_kept())

func _sorted(a: Array) -> Array:
	var b := a.duplicate()
	b.sort()
	return b

# --- a cleared world
func clearedworld() -> void:
	var g := fresh()
	g.civ_edit_settlement(1, {"name": "Edited"})
	g.civ_clear_places()
	var s: Vector2i = Vector2i(60, 60)
	regen(g)
	print("  clear, regenerate: ", g.get_settlements().size())
	g = reopen(g, "cleared.ctl")
	regen(g)
	print("  reopened, regenerate: ", g.get_settlements().size(), " plan ", g.regenerate_plan(SEED, KM, 256, 164)["kept"])
	print("  Auto-populate ", g.civ_populate().get("settlements"))
	regen(g)
	print("  regenerate ", g.get_settlements().size())
	var h := fresh()
	h.civ_clear_places()
	var t := fresh().get_settlements()
	print("  one by hand ", h.civ_drop_settlement(int(t[2]["x"]), int(t[2]["y"]), "town", 1, "Alone", false))
	regen(h)
	print("  regenerate ", h.get_settlements().map(func(x): return x["name"]))
	print("  villages now ", h.civ_seed_villages_now(), " towns ", h.get_settlements().size())
	regen(h)
	print("  regenerate ", h.get_settlements().size())
	print("  Auto-populate keeping ", h.civ_populate_keep().get("settlements"), " has Alone ", h.get_settlements().any(func(x): return x["name"] == "Alone"))
	regen(h)
	print("  regenerate ", h.get_settlements().size())
	# deleting every town one by one is not the button
	var k := fresh()
	while k.get_settlements().size() > 0:
		k.civ_delete_settlement(0)
	regen(k)
	print("  every town deleted by hand, regenerate ", k.get_settlements().size(), "; another dial ", dial(k, {"climate.lat_n": 80.0}), " ", k.get_settlements().size())

# --- user fields: set, and set back by hand
func setback() -> void:
	var g := fresh()
	var lat := float(g.get_params()["climate.lat_n"])
	var was: Dictionary = g.get_settlements()[0]
	g.civ_edit_settlement(0, {"faction": 3, "name": "Mine", "population": 999})
	regen(g)
	g.civ_edit_settlement(0, {"faction": was["faction"], "name": was["name"], "population": was["population"]})
	regen(g)
	var s: Dictionary = g.get_settlements()[_index(g, int(was["tid"]))]
	print("  set back by hand: ", s["name"] == was["name"], " ", s["faction"] == was["faction"], " ", s["population"] == was["population"], " counted as edits ", g.regenerate_kept())
	for sl in [0.42, 0.425, 0.43, 0.42]:
		dial(g, {"sea_level": sl})
		var i := _index(g, int(was["tid"]))
		print("   sea ", sl, " ", g.get_settlements()[i]["name"] if i >= 0 else "waiting", " pop ", g.get_settlements()[i]["population"] if i >= 0 else "-")
	# faction removed, added again, edited
	var h := fresh()
	var last: int = int(h.get_factions()[h.get_factions().size() - 1]["id"])
	h.civ_set_faction_field(last, "name", "Old last")
	h.civ_remove_faction()
	h.civ_add_faction()
	h.civ_set_faction_field(last, "name", "New last")
	h.recompute_civilisation()
	var held := func(q): return q.get_settlements().filter(func(x): return int(x["faction"]) == last).size()
	var n0: int = held.call(h)
	regen(h)
	print("  last faction removed and another added: name ", h.get_factions()[-1]["name"], " towns ", n0, " -> ", held.call(h))
	h.civ_remove_faction()
	h.set_params({"civ.factions": 8})
	regen(h)
	print("  removed again, dial 6 -> 8: ", h.get_factions().map(func(x): return x["name"]))

# --- provinces and ids in today's Auto-populate
func numbering() -> void:
	var g := fresh()
	print("  province ids ", g.get_provinces().map(func(p): return p["id"]))
	for k in range(3):
		g.civ_populate()
	print("  after three Auto-populates: towns ", towns(g).keys(), " provinces ", g.get_provinces().map(func(p): return p["id"]))
	var h := reopen(g, "numbering.ctl")
	print("  reopened: towns ", towns(h).keys(), " provinces ", h.get_provinces().map(func(p): return p["id"]), " cells ", h.get_province_cells() if h.has_method("get_province_cells") else "")

# --- failures at other points (`V08_AT`, mutant DLL): the whole archive after the second try against an undisturbed run
func die2() -> void:
	for at in ["turn_marks", "turn_ground", "turn_places", "absorb", "derived", "regions", "journeys", "settle"]:
		var made := []
		for fail in [false, true]:
			var g := world()
			border(g)
			g.civ_edit_settlement(1, {"name": "Edited", "history": "h", "faction": 3})
			attach(g, "settlement", 2, "Two")
			g.label_create(50.5, 50.0, "L")
			g.poi_add(60.0, 60.0, "ruin", "P")
			g.way_begin("track")
			g.way_append_point(20.3, 30.7)
			g.way_append_point(40.0, 60.1)
			g.way_commit()
			g.sculpt_set_feature("hills")
			g.sculpt_begin_stroke()
			g.sculpt_add_point(60.0, 60.0)
			g.sculpt_end_stroke()
			g.sculpt_commit("x")
			g.paint_set_layer("biome")
			g.paint_set_brush(3, 4.0, 1.0, 0.0, false, true)
			g.paint_stroke_at(int(g.get_settlements()[0]["x"]), int(g.get_settlements()[0]["y"]))
			g.paint_commit()
			g.recompute_civilisation()
			g.center_landmasses()
			g.label_create(80.0, 60.0, "After")
			if fail:
				FileAccess.open("C:/cw/fx08v/arm_" + at, FileAccess.WRITE).close()
				var w := Thread.new()
				w.start(g.regenerate_sized.bind(SEED, KM, 256, 128))
				var r = w.wait_to_finish()
				var left := FileAccess.file_exists("C:/cw/fx08v/arm_" + at)
				var pl: Dictionary = g.regenerate_plan(SEED, KM, 256, 128)
				print("  ", at, ": fired ", not left, " answer ", r, " held ", pl.get("held"), " ok ", pl["ok"], " size ", g.get_width(), " towns ", g.get_settlements().size())
				print("   open a file that is not there: ", g.project_open("C:/cw/fx08v/none.ctl").get("ok"), " still held ", g.regenerate_plan(SEED, KM, 256, 128).get("held"))
				if left:
					DirAccess.remove_absolute("C:/cw/fx08v/arm_" + at)
			print("   regenerate ", g.regenerate_sized(SEED, KM, 256, 128), " ", g.regenerate_kept().size(), " kinds, towns ", g.get_settlements().size())
			save(g, "die2_%s_%s.ctl" % [at, "failed" if fail else "clean"])

## Faction `id`'s row: `get_factions` leaves "Unclaimed" (0) out, so a position is not an id.
func _fac(g, id: int) -> Dictionary:
	for f in g.get_factions():
		if int(f["id"]) == id:
			return f
	return {}

# --- a second turn that really turns: new land raised on the seam moves the emptiest column
func turnagain() -> void:
	var g := world()
	border(g)
	var t := towns(g)
	for id in t:
		g.vault_attach("settlement", id, t[id]["name"], "Note.md", "") if id != t.keys()[0] else attach(g, "settlement", id, t[id]["name"])
	g.label_create(float(t[1]["x"]), float(t[1]["y"]), "At one")
	var o1: int = g.center_landmasses().get("offset")
	regen(g)
	g.label_create(30.0, 30.0, "Between")
	g.sculpt_set_feature("mountains")
	for y in range(8, 120, 8):
		g.sculpt_begin_stroke()
		for x in [2.0, 6.0, 10.0, 14.0]:
			g.sculpt_add_point(x, float(y))
		g.sculpt_end_stroke()
	g.sculpt_commit("wall")
	g.recompute_civilisation()
	border(g)
	var mid := towns(g)
	var o2: int = g.center_landmasses().get("offset")
	print("  turns ", o1, " ", o2, " total ", (o1 + o2) % 256)
	g.label_create(200.0, 40.0, "After")
	for way in ["regenerate", "again", "reopened"]:
		if way == "reopened":
			g = reopen(g, "turnagain.ctl")
		regen(g)
		var n := towns(g)
		var off := {}
		for id in t:
			if n.has(id):
				var o := posmod(int(t[id]["x"]) - int(n[id]["x"]), 256)
				off[o] = int(off.get(o, 0)) + 1
		print("  ", way, ": towns ", n.size(), " of ", mid.size(), " moved by ", off, "; labels ", g.label_get(0)["x"], " (town one ", n[1]["x"] if n.has(1) else "-", ") ", g.label_get(1)["x"], " (want ", posmod(30 - o2, 256), ") ", g.label_get(2)["x"], " (want 200) unfitted ", unfitted(g))

# --- what today's Auto-populate and "seed villages" look like now that ids go on
func shellids() -> void:
	var g := fresh(256, 164, {"civ.city_states": true})
	var col := func(q):
		var d := {}
		for s in q.civ_spheres().get("seats", []):
			d[String(s.get("name", s.get("tid")))] = s.get("color", s.get("rgb"))
		return d
	var a: Dictionary = col.call(g)
	g.civ_populate()
	var b: Dictionary = col.call(g)
	var same := 0
	for k in a:
		same += 1 if str(a[k]) == str(b.get(k)) else 0
	print("  city-states ", a.size(), ", same colour after Auto-populate ", same, " keys ", g.civ_spheres().keys(), " e.g. ", a, " -> ", b)


# ===================================================================== third round: the button turns everything

func _step(what: String, ok: bool, got: Variant = null) -> bool:
	if not ok:
		print("  build step failed: ", what, " ", str(got).left(160))
	return ok

## A land cell near `(x, y)`, away from every settlement, for a hand-placed town.
func _free_land(g: WorldGen, x: int, y: int) -> Vector2i:
	for r in range(6, 60):
		for a in range(0, 360, 15):
			var c := Vector2i(x + int(r * cos(deg_to_rad(a))), y + int(r * sin(deg_to_rad(a))))
			if c.x < 4 or c.y < 4 or c.x >= 252 or c.y >= 124:
				continue
			var s: Dictionary = g.sample_cell(c.x, c.y)
			if float(s.get("elevation_m", -1.0)) < 20.0 or String(s.get("water", "land")) != "land":
				continue
			var near := false
			for t in g.get_settlements():
				near = near or Vector2(t["x"], t["y"]).distance_to(Vector2(c)) < 5.0
			if not near:
				return c
	return Vector2i(-1, -1)

## The world and one of every kind of user data. A refused step is a `FAIL:` line.
func build_all(g: WorldGen, vault: String, pack: String) -> void:
	g.set_params({"tect.plates": 9, "world": true})
	if not _step("generate_sized", g.generate_sized(SEED, KM, 256, 128)):
		return
	var towns: Array = g.get_settlements()
	if not _step("the world has at least ten settlements", towns.size() >= 10, towns.size()):
		return

	# --- The ground: a mountain stroke, a river and a lake, three commits; the lake forced into the water.
	var a := Vector2(float(towns[0]["x"]), float(towns[0]["y"]))
	g.sculpt_set_feature("mountains")
	g.sculpt_begin_stroke()
	for k in range(12):
		g.sculpt_add_point(a.x + 6.0 + k, a.y + 5.0)
	_step("a mountain stroke", g.sculpt_end_stroke() >= 0)
	g.sculpt_commit("probe")
	var r0 := Vector2(float(towns[3]["x"]), float(towns[3]["y"]))
	g.sculpt_set_feature("river")
	g.sculpt_begin_stroke()
	for k in range(12):
		g.sculpt_add_point(r0.x + 4.0 + k, r0.y + 4.0)
	_step("a river stroke", g.sculpt_end_stroke() >= 0)
	_step("the river commit locks its channel", int(g.sculpt_commit("probe").get("cells_locked", 0)) > 0)
	g.sculpt_set_feature("lake")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(a.x - 5.0, a.y - 5.0)
	_step("a lake stamp", g.sculpt_end_stroke() >= 0)
	_step("the lake commit", int(g.sculpt_commit("probe").get("lakes_deposited", 0)) == 1)
	_step("apply_force_lake", bool(g.apply_force_lake().get("ok", false)))
	# A commit that is undone must not come back.
	g.sculpt_begin_stroke()
	g.sculpt_add_point(a.x + 30.0, a.y + 12.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("undone")
	_step("the last commit is undone", String(g.undo_last()) == "Sculpt commit")

	# --- Places: one of every edit the place editor makes, a deletion and a hand-placed town.
	var spot := _free_land(g, int(towns[2]["x"]), int(towns[2]["y"]))
	_step("there is room for a hand-placed town", spot.x >= 0)
	_step("civ_drop_settlement", g.civ_drop_settlement(spot.x, spot.y, "town", 2, "Handmade", false) >= 0)
	_step("rename", g.civ_edit_settlement(0, {"name": "Kingsport", "history": "Founded by exiles", "walls": 1}))
	_step("tier, faction, population", g.civ_edit_settlement(3, {"kind": "city", "faction": 2, "population": 7654}))
	_step("a trait", g.civ_settlement_toggle_trait(4, "fortified"))
	_step("a founding year", g.civ_edit_settlement(5, {"founded": 312}))
	_step("delete a place", g.civ_delete_settlement(6))

	# --- The roster, a custom religion, borders by hand.
	_step("a faction's name", g.civ_set_faction_field(1, "name", "The Concord"))
	_step("a faction's technology", g.civ_set_faction_field(2, "ag_tech", "industrial") or g.civ_set_faction_field(2, "government", "republic"))
	_step("a faction's colour", g.civ_set_faction_color(3, 12, 200, 90))
	_step("a faction added", g.civ_add_faction() > 0)
	var rel: Dictionary = g.civ_add_religion("Way of the Reed", "old_gods", 10, 90, 60, "Marsh folk")
	_step("a custom religion", bool(rel.get("ok", false)), rel)
	_step("a faction holds it", g.civ_set_faction_field(1, "religion", String(rel.get("key", ""))))
	_step("a tariff", g.civ_set_trade_tariff(1, 2, 0.2))
	# The world's own name, and every name nobody typed. Before the recompute, because roads are named after their ends:
	# renaming afterwards would leave the edited world with road names a derivation no longer gives.
	_step("rename all", bool(g.ns_rename_all("desert", false).get("ok", false)))
	_step("recompute", bool(g.recompute_civilisation().get("ok", false)))
	# Once more, then only the roads: the province and landmass names are now the ones Rename all gave, which nothing derives.
	_step("rename all again", bool(g.ns_rename_all("desert", false).get("ok", false)) and bool(g.civ_auto_routes().get("ok", false)))
	_step("a border stroke", g.civ_territory_paint_at(a.x + 10.0, a.y, 3, 6.0, false) and g.civ_territory_commit())

	# --- Time: a recorded year, a conflict on a town.
	g.civ_add_year(100)
	g.civ_add_year(250)
	towns = g.get_settlements()
	var con: Dictionary = g.conflict_add({"name": "Siege of Kingsport", "kind": "siege", "start_year": 90, "sides": [1, 2],
		"points": PackedVector2Array([a]), "anchor_kind": "settlement", "anchor_tid": int(towns[0]["tid"])})
	_step("conflict_add", bool(con.get("ok", false)), con)

	# --- Marks.
	_step("load_asset_pack", g.load_asset_pack(pack))
	_step("an icon", g.icon_arm("feature", 0, 1.0, 0.0, 0.0) and g.icon_place(a.x + 2.0, a.y - 2.0) >= 0)
	_step("a label", g.label_create(a.x, a.y - 4.0, "Fixture Reach") >= 0)
	g.labels_generate({})
	var autos: Array = g.auto_label_list()
	_step("a generated label renamed", autos.size() > 0 and bool(g.auto_label_set(String(autos[0]["key"]), {"text": "My Words"}).get("ok", false)))
	_step("a pin", g.poi_add(a.x + 2.0, a.y + 1.0, "ruin", "Old Watch") >= 0)
	var img := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	img.fill(Color(0.8, 0.2, 0.1, 1.0))
	_step("a custom pin", g.poi_register_custom_pin("custom-fx08_pin-0a1b2c3d", "FX-08 pin", "#cc3311", img.save_png_to_buffer())
		and g.poi_add(a.x + 3.0, a.y + 2.0, "custom-fx08_pin-0a1b2c3d", "Shrine") >= 0)
	for i in range(g.get_settlements().size()):
		if g.town_frozen_count() >= 1 or g.town_freeze(i):
			break
	_step("a frozen town", g.town_frozen_count() >= 1)
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 4.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(spot.x, spot.y)
	g.paint_commit()
	# After the last year jump, which starts the claims from that year's snapshot and drops earlier strokes (Ruling AT).
	_step("a border stroke on the shown year", g.civ_territory_paint_at(spot.x, spot.y, 1, 5.0, false) and g.civ_territory_commit())
	var held := {}
	for row in g.regenerate_kept():
		held[row["kind"]] = row["count"]
	_step("painted biome and border are held", held.has("painted_cells") and held.has("claimed_cells"), held)
	var cp: Dictionary = g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[100.0, 100.0], [180.0, 140.0]], "radius_km": 6.0},
		"rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
	_step("colour paint", bool(cp.get("ok", false)), cp)

	# --- Ways, a bent journey, the marquee.
	var b := Vector2(float(towns[1]["x"]), float(towns[1]["y"]))
	var c := Vector2(float(towns[2]["x"]), float(towns[2]["y"]))
	_step("a drawn way", g.way_begin("track") and g.way_append_point(a.x, a.y) and g.way_append_point(a.x + 9.0, a.y + 2.0) and g.way_commit() >= 0)
	g.route_begin("land")
	for q in [a, c, b]:
		g.route_append_stop(q.x, q.y)
	_step("a journey through a middle stop", g.route_commit() >= 0 and g.journey_save("The long way", "", g.route_count() - 1, 100) >= 0)
	g.region_set(20.0, 20.0, 60.0, 40.0)

	# --- The vault: links to four kinds, a map snapshot, an imported timeline, the user's own range.
	var note := FileAccess.open(vault.path_join("History.md"), FileAccess.WRITE)
	note.store_string("# History\n\n```chronos\n* [120] The road is opened\n- [130~140] The long winter\n```\n")
	note.close()
	_step("vault_connect", bool(g.vault_connect(vault, "FX-08 scratch vault").get("ok", false)))
	for e in [["settlement", int(towns[0]["tid"])], ["province", int(g.get_provinces()[0]["id"])], ["continent", int(g.get_continents()[0]["id"])], ["faction", 1]]:
		var att: Dictionary = g.vault_attach(e[0], e[1], "Linked " + String(e[0]), "History.md", "")
		_step("vault_attach " + String(e[0]), bool(att.get("ok", false)), att)
	var snap: Dictionary = g.vault_snapshot("settlement", int(towns[0]["tid"]), "local", "maps", 64)
	_step("vault_snapshot", bool(snap.get("ok", false)), snap)
	_step("timeline_decide(import)", bool(g.timeline_decide("History.md", "chronos", 0, "import", "world", 0, 0).get("ok", false)))
	g.tl_override_set(true, 90, true, 200)
	g.landmark_run()
	var marks: Array = g.landmark_names()
	_step("a landmark's own name", marks.size() > 0 and g.landmark_set_user_name(String(marks[0]["key"]), "Old Smoky"))

	_step("a faith simulation", bool(g.civ_belief_run(60).get("ok", true)))

	# --- A sculpt stamp left uncommitted.
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(b.x + 4.0, b.y + 4.0)
	_step("a draft stamp", g.sculpt_end_stroke() >= 0)


func links(g) -> Array:
	return g.vault_all_links().map(func(l): return [l["entity_kind"], l["entity_id"], l["entity_label"]])

## One of everything, more than the lane's own build: notes on a label, an icon, a pin and a landmark, a lock, a measurement, drafts.
func everything() -> WorldGen:
	var g := WorldGen.new()
	build_all(g, out.path_join("vault"), "C:/cw/fx08/cartalith-native/crates/cartalith-assets/tests/fixtures/reference_pack.zip")
	var t: Array = g.get_settlements()
	var a := Vector2(float(t[0]["x"]), float(t[0]["y"]))
	print("  note on a label ", g.vault_attach("label", int(g.vault_label_entity_id(0).get("entity_id", 0)), "L note", "History.md", "").get("ok"),
		" icon ", g.vault_attach("icon", int(g.vault_icon_entity_id(0).get("entity_id", 0)), "I note", "History.md", "").get("ok"),
		" pin ", g.vault_attach("poi", int(g.poi_list()[0]["id"]), "P note", "History.md", "").get("ok"),
		" landmark ", g.vault_attach("landmark", int(g.landmark_names()[0]["id"]), "M note", "History.md", "").get("ok"))
	g.measure_begin()
	g.measure_add_point(a.x, a.y)
	g.measure_add_point(a.x + 12.0, a.y + 3.0)
	g.civ_territory_paint_at(a.x + 3.0, a.y, 2, 3.0, false)
	g.paint_set_layer("terrain")
	g.paint_set_brush(2, 3.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(int(a.x) + 4, int(a.y) + 4)
	return g

func reach(g, tag: String) -> void:
	var l = g.vault_label_entity_id(0).get("entity_id", 0)
	var i = g.vault_icon_entity_id(0).get("entity_id", 0)
	var p = int(g.poi_list()[0]["id"])
	print("  ", tag, ": notes found on the label ", g.vault_links_for("label", l).size(), ", the icon ", g.vault_links_for("icon", i).size(), ", the pin ", g.vault_links_for("poi", p).size())

func all() -> void:
	var g := everything()
	reach(g, "before")
	save(g, "all_0.ctl")
	var r: Dictionary = g.center_landmasses()
	print("  press ", r)
	reach(g, "after the press")
	save(g, "all_1.ctl")
	print("  press again ", g.center_landmasses(), " undo ", g.can_undo(), " redo ", g.redo_available())
	save(g, "all_2.ctl")
	var h := reopen(g, "all_open.ctl")
	save(h, "all_3.ctl")
	print("  plan ", h.regenerate_plan(SEED, KM, 256, 128)["kept"].size(), " kinds, lost ", h.regenerate_plan(SEED, KM, 256, 128)["lost"])
	regen(h)
	save(h, "all_4.ctl")
	print("  after reopen + regenerate: ", unfitted(h))
	reach(h, "after reopen + regenerate")
	regen(h)
	save(h, "all_5.ctl")
	regen(g)
	save(g, "all_6.ctl")

# --- a world that needs no turn: already centred, and a region
func noturn() -> void:
	var g := world()
	g.center_landmasses()
	regen(g)
	g.label_create(50.0, 50.0, "L")
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(60.0, 60.0)
	g.sculpt_end_stroke()
	save(g, "no_0.ctl")
	print("  already centred: ", g.center_landmasses(), " towns ", g.get_settlements().size(), " can undo ", g.can_undo())
	save(g, "no_1.ctl")
	var q := fresh()
	q.label_create(50.0, 50.0, "L")
	save(q, "no_2.ctl")
	print("  region: ", q.center_landmasses())
	save(q, "no_3.ctl")

# --- the layer held off the map: edit, populate, clear, save, open, generate, fail
func heldlayer() -> void:
	var g := everything()
	var n: int = g.get_settlements().size()
	g.center_landmasses()
	print("  towns ", n, " -> ", g.get_settlements().size())
	print("  populate ", g.civ_populate().get("reason"), " | keep ", g.civ_populate_keep().get("reason"), " | recompute ", g.recompute_civilisation().get("reason"), " | roads ", g.civ_auto_routes().get("reason"))
	print("  drop ", g.civ_drop_settlement(60, 60, "town", 1, "X", false), " edit ", g.civ_edit_settlement(0, {"name": "Y"}), " delete ", g.civ_delete_settlement(0), " faction ", g.civ_add_faction(), " remove ", g.civ_remove_faction())
	g.civ_add_year(300)
	print("  border stroke ", g.civ_territory_paint_at(100.0, 60.0, 1, 4.0, false), " commit ", g.civ_territory_commit(), " religion ", g.civ_add_religion("New", "old_gods", 1, 1, 1, "x").get("ok"), " rename all ", g.ns_rename_all("desert", false).get("ok"))
	print("  put ", g.civ_put_on_map(1), " clear ways ", g.civ_clear_ways(), " clear territory ", g.civ_clear_territory())
	g.civ_goto_year(100)
	print("  layer still counted: ", g.regenerate_kept().map(func(k): return [k["kind"], k["count"]]))
	print("  unfitted while held ", unfitted(g).size(), " years ", g.get_civ_timeline_years())
	var h := reopen(g, "held.ctl")
	h = reopen(h, "held2.ctl")
	print("  a file that is not there ", h.project_open("C:/cw/fx08v/none.ctl").get("ok"), " import of nothing ", h.import_heightmap("C:/cw/fx08v/none.png", SEED, KM, 256))
	print("  refused regenerate ", h.regenerate_sized(SEED + 1, KM, 256, 128))
	regen(h)
	print("  back: towns ", h.get_settlements().size(), " years ", h.get_civ_timeline_years(), " factions ", h.get_factions().size(), " unfitted ", unfitted(h))
	save(h, "held_back.ctl")
	regen(g)
	save(g, "held_live.ctl")
	# clear places pressed while the layer is held
	var c := world()
	c.center_landmasses()
	print("  Clear places while held ", c.civ_clear_places())
	regen(c)
	print("  towns after a regenerate ", c.get_settlements().size())
	# held, then a new world: nothing of it may leak
	var w := world()
	w.civ_edit_settlement(0, {"name": "Leak"})
	w.center_landmasses()
	w.generate_sized(SEED + 5, KM, 256, 128)
	regen(w)
	print("  after a new world: leak ", w.get_settlements().any(func(x): return x["name"] == "Leak"))
	w = world()
	w.civ_edit_settlement(0, {"name": "Leak"})
	w.center_landmasses()
	w.project_open(out.path_join("wt_x.ctl") if FileAccess.file_exists(out.path_join("wt_x.ctl")) else out.path_join("no_2.ctl"))
	w.regenerate_sized(w.get_seed(), w.get_map_width_km(), w.get_width(), w.get_height())
	print("  after another project: leak ", w.get_settlements().any(func(x): return x["name"] == "Leak"), " towns ", w.get_settlements().size())
	# marks, forced lake and sculpting made while held
	var m := world()
	m.center_landmasses()
	m.sculpt_set_feature("mountains")
	m.sculpt_begin_stroke()
	m.sculpt_add_point(70.0, 60.0)
	m.sculpt_end_stroke()
	m.sculpt_commit("held")
	print("  undo while held '", m.undo_last(), "' redo ", m.redo_last())
	var e0 = m.sample_cell(70, 60).get("elevation_m")
	regen(m)
	print("  stroke made while held stands: ", e0, " -> ", m.sample_cell(70, 60).get("elevation_m"), " towns ", m.get_settlements().size())

# --- uncommitted strokes: commit then press, against press then commit
func drafts() -> void:
	for way in ["commit_press", "press_commit"]:
		var g := world()
		var t: Array = g.get_settlements()
		for l in ["biome", "terrain", "splat"]:
			g.paint_set_layer(l)
			g.paint_set_brush(2, 5.0, 1.0, 0.0, false, false)
			g.paint_stroke_at(108, 60)
			g.paint_stroke_at(int(t[1]["x"]), int(t[1]["y"]))
		g.civ_territory_paint_at(109.0, 60.0, 2, 4.0, false)
		if way == "commit_press":
			g.paint_commit()
			g.civ_territory_commit()
		g.center_landmasses()
		if way == "press_commit":
			g.paint_commit()
		regen(g)
		if way == "press_commit":
			print("  border draft after the regenerate commits ", g.civ_territory_commit())
		var held := {}
		for k in g.regenerate_kept():
			held[k["kind"]] = k["count"]
		print("  ", way, " ", held)
		save(g, "drafts_%s.ctl" % way)

# --- OG-11a afresh: over the WHOLE map, not only the forced cells
func lakes() -> void:
	for f in ["world.ctl", "world_nociv.ctl"]:
		var g := WorldGen.new()
		print("  ", f, " ", g.project_open("C:/cw/fx08v/shots/desktop_after/" + f).get("ok"), " towns ", g.get_settlements().size())
		_wholemap(g, f + " opened")
		var spot := Vector2i(144, 232)
		g.sculpt_set_feature("lake")
		g.sculpt_set_globals({"brush_size": 9.0})
		g.sculpt_begin_stroke()
		g.sculpt_add_point(spot.x + 0.5, spot.y + 0.5)
		g.sculpt_end_stroke()
		g.sculpt_commit("x")
		print("  force ", g.apply_force_lake().get("ok"))
		_wholemap(g, f + " after forcing another")
		var s: float = g.get_sea_level() if g.has_method("get_sea_level") else sea(g)
		g.set_sea_level_live(s + 0.02)
		_wholemap(g, f + " after moving the sea live")
	var plain := world()
	_wholemap(plain, "whole world, nothing forced")
	plain.center_landmasses()
	_wholemap(plain, "the same, turned")
	var w := world()
	w.sculpt_set_feature("lake")
	w.sculpt_begin_stroke()
	w.sculpt_add_point(110.0, 60.0)
	w.sculpt_end_stroke()
	w.sculpt_commit("x")
	w.apply_force_lake()
	_wholemap(w, "whole world, forced")
	w.center_landmasses()
	_wholemap(w, "the same, turned, layer held")
	w = reopen(w, "lakes_turned.ctl")
	_wholemap(w, "reopened")
	regen(w)
	_wholemap(w, "regenerated")

func _wholemap(g, what: String) -> void:
	var gw: int = g.get_width()
	var gh: int = g.get_height()
	g.paint_set_layer("splat")
	g.paint_set_brush(2, 40.0, 1.0, 0.0, false, true)
	for y in range(0, gh + 40, 40):
		for x in range(0, gw + 40, 40):
			g.paint_stroke_at(mini(x, gw - 1), mini(y, gh - 1))
	g.paint_commit()
	var doc: Dictionary = JSON.parse_string(g.paint_document_json())
	var got := {}
	var l: Array = doc.get("splat", [])
	for i in range(0, l.size(), 2):
		got[int(l[i])] = true
	var dir := out.path_join("atlas_x")
	g.export_channel_atlas(dir)
	var classes := Image.load_from_file(dir + "/atlas/classes.png")
	var bad_paint := 0
	var bad_atlas := 0
	var water := 0
	var stale := 0
	for y in range(gh):
		for x in range(gw):
			var cell: Dictionary = g.sample_cell(x, y)
			var w := String(cell.get("water", ""))
			stale += 1 if w == "land" and float(cell.get("elevation_m", 0.0)) < 0.0 else 0
			water += 1 if w != "land" else 0
			bad_paint += 1 if got.has(y * gw + x) != (w == "land") else 0
			if classes != null:
				bad_atlas += 1 if (classes.get_pixel(x, y).r8 == 13) != (w == "lake") else 0
	print("  ", what, ": water cells ", water, ", below the sea but called land ", stale, ", paint gate wrong on ", bad_paint, ", atlas lake wrong on ", bad_atlas if classes != null else "no atlas")
	g.paint_set_brush(0, 200.0, 1.0, 0.0, true, false)
	for y in range(0, gh + 40, 40):
		for x in range(0, gw + 40, 40):
			g.paint_stroke_at(mini(x, gw - 1), mini(y, gh - 1))
	g.paint_commit()

# --- a world's own name styles while the layer is held
func styles() -> void:
	for save_between in [false, true]:
		var g := world()
		var csv: String = String(g.ns_builtin_csv("desert")).replace("desert", "Mine").replace("Desert", "Mine")
		var r: Dictionary = g.ns_parse(csv, true)
		print("  style ", r.get("ok"), " ", r.get("key"), " default ", g.ns_set_world_default(String(r.get("key"))), " faction ", g.ns_assign_faction(2, String(r.get("key"))))
		var a: Dictionary = g.ns_world_state()
		g.center_landmasses()
		if save_between:
			g = reopen(g, "styles.ctl")
		regen(g)
		var b: Dictionary = g.ns_world_state()
		print("  saved between ", save_between, ": tracked ", a["tracked"], " -> ", b["tracked"], ", default ", a.get("world_default"), " -> ", b.get("world_default"), ", copies ", a["copies"], " -> ", b["copies"], ", faction 2 ", _fac(g, 2).get("culture"))
		print("  rename all would change ", g.ns_rename_all("desert", false))

# --- after the button: is what is read and drawn the turned world? against the same world reopened from its save (windowed)
func stale() -> void:
	for nudge in [false, true]:
		var g := world()
		g.build_color_texture()
		g.sample_cell(1, 1)
		if nudge:
			g.sculpt_set_feature("lake")
			g.sculpt_begin_stroke()
			g.sculpt_add_point(110.0, 60.0)
			g.sculpt_end_stroke()
			g.sculpt_commit("x")
			g.apply_force_lake()
			g.build_color_texture()
		g.center_landmasses()
		var a: Image = g.build_color_texture().get_image()
		var s := 0
		for y in range(128):
			for x in range(256):
				var c: Dictionary = g.sample_cell(x, y)
				s += 1 if String(c.get("water", "")) == "land" and float(c.get("elevation_m", 0.0)) < 0.0 else 0
		var r: Dictionary = g.project_save_with_documents(out.path_join("stale.ctl"), g.project_engine_built_documents())
		var h := WorldGen.new()
		h.project_open(out.path_join("stale.ctl"))
		var b: Image = h.build_color_texture().get_image()
		var d := 0
		var s2 := 0
		for y in range(a.get_height()):
			for x in range(a.get_width()):
				d += 1 if a.get_pixel(x, y).to_rgba32() != b.get_pixel(x, y).to_rgba32() else 0
		for y in range(128):
			for x in range(256):
				var c: Dictionary = h.sample_cell(x, y)
				s2 += 1 if String(c.get("water", "")) == "land" and float(c.get("elevation_m", 0.0)) < 0.0 else 0
		print("  forced lake ", nudge, ": sea cells read as land ", s, " (reopened ", s2, "); map pixels unlike the reopened world's ", d, " of ", a.get_width() * a.get_height())
		a.save_png(out.path_join("stale_%s_live.png" % nudge))
		b.save_png(out.path_join("stale_%s_reopened.png" % nudge))

# --- baked tiles and the button
func baked() -> void:
	var g := world()
	g.atlas_set_root(out.path_join("atlas_baked"))
	g.bake_all(0)
	var k := String(g.atlas_world_key())
	print("  baked ", g.atlas_status().get("chunks"))
	g.center_landmasses()
	print("  after the button: same key ", String(g.atlas_world_key()) == k, " chunks ", g.atlas_status().get("chunks"))

# --- NQ-5, the user's side: the file on disk, and what each damaged file says
func damaged() -> void:
	for n in ["sound", "maps", "no_height", "flow"]:
		var p := "C:/cw/fx08v/dam/%s.ctl" % n
		var h0 := FileAccess.get_sha256(p)
		var m0 := FileAccess.get_modified_time(p)
		var g := WorldGen.new()
		var r: Dictionary = g.project_open(p)
		g.sample_cell(10, 10)
		var ok := bool(r.get("ok", false))
		if ok:
			g.poi_add(10.0, 10.0, "ruin", "x")
			g.build_debug_texture("fjord")
			g.recompute_civilisation()
			regen(g)
		print("  ", n, ": ok ", ok, " size ", g.get_width(), " error '", r.get("error", ""), "' warnings ", r.get("warnings"), " file untouched ", FileAccess.get_sha256(p) == h0 and FileAccess.get_modified_time(p) == m0, " others beside it ", DirAccess.get_files_at("C:/cw/fx08v/dam").size())

# --- what is being measured or drawn when the button is pressed
func measuring() -> void:
	var g := world()
	g.measure_begin()
	g.measure_add_point(120.0, 60.0)
	g.measure_add_point(150.0, 62.0)
	print("  ", g.measure_result())
	g.center_landmasses()
	print("  ", g.measure_result())
