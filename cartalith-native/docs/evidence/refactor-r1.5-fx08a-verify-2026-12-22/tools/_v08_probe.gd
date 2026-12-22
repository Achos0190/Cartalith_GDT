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
	print("  tech of faction 2: ", c.get_factions()[2].get("ag_tech"), " base dial ", c.get_params().get("civ.base_ag_tech"))
	c.set_params({"civ.base_ag_tech": 2})
	regen(c)
	var made = c.get_factions()[2].get("ag_tech")
	var d := fresh()
	print("  the dial at 2 seeds ", made, "; the user sets it: ", d.civ_set_faction_field(2, "ag_tech", str(made)))
	d.set_params({"civ.base_ag_tech": 2})
	regen(d)
	d.set_params({"civ.base_ag_tech": 1})
	regen(d)
	print("  after dial away and back: ", d.get_factions()[2].get("ag_tech"), " unfitted ", unfitted(d))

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
