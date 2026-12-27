extends SceneTree

## **FX-08a: the ways a keeping regenerate lost or misplaced the user's data**, one case per fault its verifier found
## (`docs/evidence/refactor-r1.5-fx08a-verify-2026-12-22/README.md`), and the cases that check only read. Each case makes
## its own world, does what a user would do, and checks the result by value: `OK` or `FAIL:` a line, exit code 1 on any
## `FAIL:`. `_regenkeep_probe.gd` holds the whole keep set on one world; this one holds the corners.
##
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _regenkeep_cases_probe.gd -- \
##       --out <scratch dir> --pack <reference_pack.zip> [--cases a,b,c]
## Headless is right: no pixel is read. It must never write outside `--out`, and never read the owner's settings (run it
## under a scratch APPDATA). `die` needs a debug library: it asks for a forced failure (`regen_bridge.rs::fail_point`).

## The world of every case unless it says otherwise: `_regenkeep_probe.gd`'s seed and size, 13 settlements.
const SEED := 24601
const KM := 800.0
## Every case, in the order they run.
const CASES := ["die", "together", "turnnotes", "turnstyles", "turndrawn", "movednote", "centre", "bare", "turnremoved", "turnfaction", "turnundo", "lost", "populate", "coincide", "removals", "onebyone", "provinces", "faction", "cleared", "dangling", "listed", "years", "put", "journey", "flags", "regions", "seats"]

## Failed checks so far.
var _fails := 0
## The scratch directory.
var _out := ""
## An asset pack, for the icons.
var _pack := ""

## One checked fact.
func _step(what: String, ok: bool, got: Variant = null) -> bool:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got).left(400))
	_fails += 0 if ok else 1
	return ok

## Reads the arguments, runs the cases and quits with 0 or 1.
func _init() -> void:
	var args := OS.get_cmdline_user_args()
	_out = args[args.find("--out") + 1]
	_pack = args[args.find("--pack") + 1]
	DirAccess.make_dir_recursive_absolute(_out.path_join("vault"))
	var i := args.find("--cases")
	for c in (Array(args[i + 1].split(",")) if i >= 0 else CASES):
		print("=== ", c)
		call(c)
	print("regenkeep cases: ", "PASS" if _fails == 0 else "%d FAILURE(S)" % _fails)
	quit(1 if _fails > 0 else 0)

# ---------------------------------------------------------------------------------------------------------- helpers ---

## Faction `id`'s row. `get_factions` leaves "Unclaimed" (0) out, so its position is not the id.
func _faction(g: WorldGen, id: int) -> Dictionary:
	for f in g.get_factions():
		if int(f["id"]) == id:
			return f
	return {}

## A new world with `params` over the defaults.
func _world(params := {}, gw := 256, gh := 164) -> WorldGen:
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	g.set_params(params)
	if not g.generate_sized(SEED, KM, gw, gh) or g.get_settlements().is_empty():
		_step("a world with settlements", false)
	return g

## A keeping regenerate at the world's own seed and size, with `params` moved first. Returns the call's own answer.
func _again(g: WorldGen, params := {}) -> bool:
	g.set_params(params)
	# On a worker thread, as the shell runs it: a failure has to be caught there too.
	var worker := Thread.new()
	worker.start(g.regenerate_sized.bind(SEED, KM, g.get_width() if g.get_width() > 0 else 256, g.get_height() if g.get_height() > 0 else 164))
	return worker.wait_to_finish() == true

## The settlements by id. Two with one id is a failure wherever it is met.
func _towns(g: WorldGen) -> Dictionary:
	var d := {}
	for t in g.get_settlements():
		if d.has(int(t["tid"])):
			_step("every settlement has its own id", false, "%s: %s and %s" % [t["tid"], d[int(t["tid"])]["name"], t["name"]])
		d[int(t["tid"])] = t
	return d

## Whether settlement `id` is absent from `now` or stands where it stood in `was`: an id never moves to another town.
func _same_or_gone(id: int, was: Dictionary, now: Dictionary) -> bool:
	return not now.has(id) or (now[id]["x"] == was[id]["x"] and now[id]["y"] == was[id]["y"])

## The report's rows of `kind`, by id (`""` for a row that stands for several).
func _rows(g: WorldGen, kind: String) -> Dictionary:
	var d := {}
	for r in g.regenerate_unfitted():
		if r["kind"] == kind:
			d[String(r.get("id", ""))] = r
	return d

## Connects the scratch vault with one note holding one timeline block.
func _vault(g: WorldGen) -> void:
	var v := _out.path_join("vault")
	var f := FileAccess.open(v.path_join("Note.md"), FileAccess.WRITE)
	f.store_string("# Note\n\n```chronos\n* [120] A thing\n```\n")
	f.close()
	g.vault_connect(v, "cases")

## A note on `kind` `id`.
func _note(g: WorldGen, kind: String, id: int) -> bool:
	return bool(g.vault_attach(kind, id, "%s %d" % [kind, id], "Note.md", "").get("ok", false))

## Saves `g` and opens it in a new engine.
func _reopen(g: WorldGen, name: String) -> WorldGen:
	var p := _out.path_join(name + ".ctl")
	_step("save " + name, bool(g.project_save_with_documents(p, g.project_engine_built_documents()).get("ok", false)))
	var h := WorldGen.new()
	_step("reopen " + name, bool(h.project_open(p).get("ok", false)))
	return h

# ------------------------------------------------------------------------------------------------------------ cases ---

## Fault 1. A failure while the data is put back must not lose it: the call says `false`, no half-made world is left to
## be saved over the user's file, and generating again brings every kind back.
func die() -> void:
	for at in ["replay", "second_pass", "settle"]:
		var g := _world()
		g.civ_edit_settlement(1, {"name": "Edited", "history": "h", "faction": 3})
		var t: Array = g.get_settlements()
		g.poi_add(60.0, 60.0, "ruin", "P")
		g.label_create(50.0, 50.0, "L")
		g.sculpt_set_feature("hills")
		g.sculpt_begin_stroke()
		g.sculpt_add_point(60.0, 60.0)
		g.sculpt_end_stroke()
		g.sculpt_commit("x")
		g.paint_set_layer("biome")
		g.paint_set_brush(3, 4.0, 1.0, 0.0, false, true)
		g.paint_stroke_at(t[0]["x"], t[0]["y"])
		g.paint_commit()
		_vault(g)
		_note(g, "settlement", int(t[1]["tid"]))
		g.conflict_add({"name": "War", "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(50, 50)]),
			"anchor_kind": "settlement", "anchor_tid": int(t[1]["tid"])})
		g.recompute_civilisation()
		g.civ_add_year(100)
		g.civ_territory_paint_at(t[0]["x"], t[0]["y"], 1, 5.0, false)
		g.civ_territory_commit()
		var had := str(g.regenerate_kept())
		var towns := str(g.get_settlements())
		_step(at + ": every kind is there to lose", g.regenerate_kept().size() >= 9, had)
		OS.set_environment("CARTALITH_FAIL_AT", at)
		_step(at + ": the call answers false", not _again(g))
		OS.set_environment("CARTALITH_FAIL_AT", "")
		var saved: Dictionary = g.project_save_with_documents(_out.path_join("die.ctl"), g.project_engine_built_documents())
		_step(at + ": nothing half-made can be saved", not bool(saved.get("ok", false)))
		_step(at + ": the plan says data is waiting", bool(g.regenerate_plan(SEED, KM, 256, 164).get("held", false)))
		_step(at + ": generating again runs", _again(g))
		_step(at + ": and everything is back", str(g.regenerate_kept()) == had, "%s was %s" % [g.regenerate_kept(), had])
		_step(at + ": the places too", str(g.get_settlements()) == towns)

## The height of every eighth cell, to compare two grounds.
func _ground(g: WorldGen) -> Array:
	var a := []
	for y in range(0, g.get_height(), 8):
		for x in range(0, g.get_width(), 8):
			a.append(g.sample_cell(x, y).get("elevation_m"))
	return a

## Where everything of the user's stands, by column: one entry for each kind of mark that "Center landmasses" turns.
func _marks(g: WorldGen) -> Dictionary:
	var col := func(l: Array, n: String) -> Array: return l.map(func(q): return [q.get(n, ""), snappedf(float(q["x"]), 0.001)])
	var ways := []
	while not g.way_get("manual", ways.size()).is_empty():
		ways.append(Array(g.way_get("manual", ways.size())["points"]).map(func(p): return snappedf(p.x, 0.01)))
	# Three kinds are kept by a key that holds a cell, or have no readout: read from a saved project.
	var z := ZIPReader.new()
	g.project_save_with_documents(_out.path_join("marks.ctl"), g.project_engine_built_documents())
	z.open(_out.path_join("marks.ctl"))
	var doc := func(n: String) -> Dictionary: return JSON.parse_string(z.read_file(n).get_string_from_utf8())
	var towns: Array = doc.call("entities/town_layouts.json").get("towns", [])
	var saved := {
		"label edits": doc.call("annotations/labels.json").get("auto_overrides", []).map(func(o): return [snappedf(o["label"]["x"] - float(String(o["key"]).split("|")[-2]), 0.1), snappedf(o["label"]["x"], 0.001)]),
		"landmark names": doc.call("entities/landmarks.json").get("user_names", {}).keys().map(func(k): return ["", float(String(k).split("@")[1])]),
		"frozen towns": towns.map(func(t): return ["", float(t["recipe"]["cell"][0])]),
		"routes": doc.call("entities/ways.json").get("routes", []).map(func(r): return r["points"].map(func(p): return snappedf(p[0], 0.01)))}
	z.close()
	saved.merge({"labels": col.call(g.label_list(), "text"), "pins": col.call(g.poi_list(), "name"), "icons": col.call(g.icon_list(), "slot"), "ways": ways,
		"journeys": g.journey_list().map(func(j): return Array(g.journey_get(j["id"])["points"]).map(func(p): return snappedf(p.x, 0.01))),
		"conflicts": g.conflict_list().map(func(c): return Array(c["points"]).map(func(p): return snappedf(p.x, 0.01))),
		"lakes": _lakes(g), "paint": _painted(g), "region": [["", float(g.region_get().get("x", -1))]], "colour marks": _colour(g)})
	return saved

## Each colour mark's points, in columns, west to east by its first point.
func _colour(g: WorldGen) -> Array:
	var a := []
	var doc: Dictionary = JSON.parse_string(g.colour_paint_document()) if g.colour_paint_document() != "" else {"marks": []}
	# One default layer is written without the layers around it.
	for l in doc.get("layers", [doc]):
		for m in l["marks"]:
			a.append(m["shape"]["points_km"].map(func(p): return snappedf(p[0] * g.get_width() / KM, 0.01)))
	a.sort_custom(func(p, q): return p[0] < q[0])
	return a

## The columns of the forced lakes' cells in row 100, where the case puts one.
func _lakes(g: WorldGen) -> Array:
	return range(0, g.get_width()).filter(func(x): return g.sample_cell(x, 100).get("water") == "lake")

## The columns of the painted biome cells in row 64.
func _painted(g: WorldGen) -> Array:
	var pairs: Array = JSON.parse_string(g.paint_document_json()).get("biome", []) if g.paint_document_json() != "" else []
	var a := []
	for i in range(0, pairs.size(), 2):
		if int(pairs[i]) / g.get_width() == 64:
			a.append(int(pairs[i]) % g.get_width())
	return a

## Owner, Ruling LC items 26 and 27: every mark turns with the land when the button is pressed, once: not again at a
## regenerate, after a save and reopen, or for the marks made since. A second turn turns everything by its own columns.
func together() -> void:
	var g := _whole()
	var plain := _whole()
	_vault(g)
	g.label_create(50.5, 40.0, "L")
	g.poi_add(51.25, 60.0, "ruin", "P")
	_step("an icon", g.load_asset_pack(_pack) and g.icon_arm("feature", 0, 1.0, 0.0, 0.0) and g.icon_place(120.0, 30.0) >= 0)
	var t: Array = g.get_settlements()
	g.route_begin("land")
	for i in [0, 2]:
		g.route_append_stop(float(t[i]["x"]), float(t[i]["y"]))
	g.route_commit()
	g.journey_save("J", "", g.route_count() - 1, 100)
	g.way_begin("track")
	g.way_append_point(100.0, 60.0)
	g.way_append_point(125.0, 62.0)
	g.way_commit()
	g.conflict_add({"name": "War", "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(130, 50), Vector2(140, 52)])})
	g.region_set(20.0, 20.0, 30.0, 10.0)
	g.labels_generate({})
	_step("a generated label edited", bool(g.auto_label_set(String(g.auto_label_list()[0]["key"]), {"text": "Mine"}).get("ok", false)))
	g.landmark_run()
	_step("a landmark named", g.landmark_set_user_name(String(g.landmark_names()[0]["key"]), "Old Smoky"))
	for i in range(t.size()):
		if g.town_frozen_count() == 0:
			g.town_freeze(i)
	for x in [100.0, 480.0]:
		g.colour_paint_add_mark(JSON.stringify({"shape": {"kind": "line", "points_km": [[x, 100.0], [x + 40.0, 140.0]], "radius_km": 6.0}, "rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}))
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 3.0, 1.0, 0.0, false, false)
	g.paint_stroke_at(108, 64)
	g.paint_commit()
	g.sculpt_set_feature("lake")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(104.0, 100.0)
	g.sculpt_add_point(116.0, 100.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("a lake")
	plain.sculpt_set_feature("lake")
	plain.sculpt_begin_stroke()
	plain.sculpt_add_point(104.0, 100.0)
	plain.sculpt_add_point(116.0, 100.0)
	plain.sculpt_end_stroke()
	plain.sculpt_commit("a lake")
	_step("premise: a forced lake", bool(g.apply_force_lake().get("ok", false)))
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(105.0, 20.0)
	g.sculpt_add_point(118.0, 20.0)
	g.sculpt_end_stroke()
	var was := _marks(g)
	for k in was:
		_step("premise: there are %s" % k, not was[k].is_empty(), was[k])
	var r: Dictionary = g.center_landmasses()
	var off := int(r["offset"])
	_turn(plain)
	_step("the ground is the same with and without marks", _ground(g) == _ground(plain))
	_step("nothing is left standing", not r.has("not_turned"), r.get("not_turned"))
	var moved := func(before: Dictionary, by: int) -> Dictionary:
		var one := func(x: float) -> float: return snappedf(fposmod(x - by, 256.0), 0.01)
		var row := func(l: Array) -> Array: return l.map(func(q): return [q[0], snappedf(fposmod(q[1] - by, 256.0), 0.001)])
		var grid := func(l: Array) -> Array:
			var a := l.map(func(x): return posmod(x - by, 256))
			a.sort()
			return a
		var line := func(l: Array) -> Array: return l.map(func(p): return p.map(one))
		var colour := func(l: Array) -> Array:
			l.sort_custom(func(p, q): return p[0] < q[0])
			return l
		return {"label edits": row.call(before["label edits"]), "landmark names": row.call(before["landmark names"]), "frozen towns": row.call(before["frozen towns"]),
			"routes": line.call(before["routes"]), "labels": row.call(before["labels"]), "pins": row.call(before["pins"]), "icons": row.call(before["icons"]), "ways": line.call(before["ways"]),
			"journeys": line.call(before["journeys"]), "conflicts": line.call(before["conflicts"]), "lakes": grid.call(before["lakes"]), "paint": grid.call(before["paint"]), "region": row.call(before["region"]), "colour marks": colour.call(line.call(before["colour marks"]))}
	var want: Dictionary = moved.call(was, off)
	var now := _marks(g)
	for k in want:
		_step("%s turned at once" % k, now[k] == want[k], [now[k], want[k]])
	var cells: int = _rows_count(g, "painted_cells")
	g.paint_set_brush(3, 0.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(now["lakes"][now["lakes"].size() / 2], 100)
	g.paint_commit()
	_step("land paint stays off the lake where it lies now", _rows_count(g, "painted_cells") == cells, [_rows_count(g, "painted_cells"), cells])
	_step("the sculpt draft turned, on both sides of the edge", g.sculpt_list_stamps().size() == 2, g.sculpt_list_stamps())
	g.poi_add(10.0, 10.0, "ruin", "After")
	want["pins"].append(["After", 10.0])
	var h := _reopen(g, "together")
	for w in [g, h]:
		var tag := "live: " if w == g else "reopened: "
		for round in [1, 2]:
			_again(w)
			now = _marks(w)
			for k in want:
				_step("%s%s not turned again" % [tag, k], now[k] == want[k], [now[k], want[k]])
	# Land raised on the edge moves the emptiest column, so a second press turns again; saved in between.
	h.sculpt_discard()
	h.sculpt_set_feature("mountains")
	h.sculpt_begin_stroke()
	for y in range(6, 124, 6):
		h.sculpt_add_point(2.0, float(y))
	h.sculpt_end_stroke()
	h.sculpt_commit("a wall on the edge")
	var again := _reopen(h, "together2")
	was = _marks(again)
	off = _turn(again)
	_step("a second press turns again", off != 0, off)
	want = moved.call(was, off)
	_step("everything turned by it", _marks(again) == want, [_marks(again), want])
	var ground := _ground(again)
	_again(again)
	_step("and stays there over a regenerate, on the same ground", _marks(again) == want and _ground(again) == ground, [_marks(again), want])

## FX-08b, fault 1: a note on a label or an icon is filed by a number made from the mark's place, so the turn has to file it
## again. The marks stand one turn apart, so one lands where another stood: moved one after the other, a note would travel
## twice. With it the three things no other case holds: a conflict's anchor, a border stroke that is not committed, and a
## measurement that is running.
func turnnotes() -> void:
	var probe := _whole()
	var off := _turn(probe)
	var g := _whole()
	_vault(g)
	_step("an icon", g.load_asset_pack(_pack) and g.icon_arm("feature", 0, 1.0, 0.0, 0.0) and g.icon_place(120.0, 30.0) >= 0)
	_step("a second", g.icon_place(fposmod(120.0 - off, 256.0), 30.0) >= 0)
	for i in range(3):
		g.label_create(fposmod(50.5 - i * off, 256.0), 40.0, "L%d" % i)
	var id := func(w: WorldGen, kind: String, i: int) -> int:
		return int((w.vault_label_entity_id(i) if kind == "label" else w.vault_icon_entity_id(i)).get("entity_id", 0))
	for i in range(3):
		_step("a note on label %d" % i, bool(g.vault_attach("label", id.call(g, "label", i), "label %d" % i, "Note.md", "").get("ok", false)))
	_step("a note on the icon", _note(g, "icon", id.call(g, "icon", 0)))
	var picked: Dictionary = g.timeline_decide("Note.md", "chronos", 0, "import", "label", id.call(g, "label", 1), 0)
	_step("premise: an event imported on label 1", bool(picked.get("ok", false)), picked)
	var t: Dictionary = g.get_settlements()[0]
	var mine: int = 1 if int(t["faction"]) != 1 else 2
	var war: Dictionary = g.conflict_add({"name": "War", "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(130, 50)]), "anchor_kind": "settlement", "anchor_tid": int(t["tid"])})
	_step("a conflict at a settlement", bool(war.get("ok", false)), war)
	g.civ_territory_paint_at(float(t["x"]), float(t["y"]), mine, 3.0, false)
	g.measure_begin()
	g.measure_add_point(120.0, 60.0)
	_step("the map turns", _turn(g) == off, off)
	g.measure_add_point(fposmod(121.0 - off, 256.0), 60.0)
	_step("the measurement goes on from where its point is now", absf(float(g.measure_result().get("total_km", -1.0)) - KM / 256.0) < 0.2, g.measure_result())
	var at := Vector2(posmod(int(t["x"]) - off, 256), int(t["y"]))
	var h := _reopen(g, "turnnotes")
	for w in [g, h]:
		var tag := "live: " if w == g else "reopened: "
		for round in ["", "regenerated: "]:
			for i in range(3):
				var l: Array = w.vault_links_for("label", id.call(w, "label", i))
				_step("%s%slabel %d has its own note" % [tag, round, i], l.size() == 1 and l[0]["entity_label"] == "label %d" % i, l)
			_step("%s%sthe icon has its note" % [tag, round], w.vault_links_for("icon", id.call(w, "icon", 0)).size() == 1 and w.vault_links_for("icon", id.call(w, "icon", 1)).is_empty())
			# Drawn as far from its settlement as when it was attached: its anchor's own place turned too.
			var front: Vector2 = w.conflict_list()[0]["points"][0]
			_step("%s%sthe conflict lies where it lay" % [tag, round], front.distance_to(Vector2(fposmod(130.0 - off, 256.0), 50.0)) < 0.01, front)
			var ev: Array = w.timeline_items({})["items"].filter(func(e): return e.get("entity_kind") == "label" and e["source"] != "Note")
			_step("%s%sthe event is still label 1's" % [tag, round], ev.size() == 1 and int(ev[0]["entity_id"]) == id.call(w, "label", 1), ev)
			if round == "":
				_again(w)
	_step("the border stroke is committed", bool(g.civ_territory_commit()), null)
	_step("on the settlement it was drawn over", int(g.sample_cell(int(at.x), int(at.y)).get("controlling_faction", -1)) == mine, g.sample_cell(int(at.x), int(at.y)))

## FX-08b, fault 2: the world's own name styles over a turn, also when it is saved while the settlement layer is held.
func turnstyles() -> void:
	for saved in [false, true]:
		var g := _whole()
		var r: Dictionary = g.ns_parse(String(g.ns_builtin_csv("desert")).replace("desert", "Mine").replace("Desert", "Mine"), true)
		var key := String(r.get("key", ""))
		g.ns_set_world_default(key)
		g.ns_assign_faction(2, key)
		# A second one that only a faction uses: the world default's copy does not speak for it.
		var own: Dictionary = g.ns_parse(String(g.ns_builtin_csv("common")).replace("common", "Theirs").replace("Common", "Theirs"), true)
		_step("premise: a style that one faction alone speaks", bool(own.get("ok", false)) and bool(g.ns_assign_faction(3, String(own["key"]))), own)
		var was: Dictionary = g.ns_world_state()
		_step("premise: a style of the world's own", bool(r.get("ok", false)) and String(was.get("world_default", "")) == key and bool(was["tracked"]), [r, was])
		_turn(g)
		if saved:
			g = _reopen(g, "turnstyles")
		_again(g)
		var now: Dictionary = g.ns_world_state()
		var tag := "saved between: " if saved else "live: "
		for k in ["world_default", "tracked", "copies"]:
			_step(tag + k + " is kept", str(now.get(k)) == str(was.get(k)), [now.get(k), was.get(k)])
		_step(tag + "Rename all still knows its own names", int(g.ns_rename_all("desert", false).get("renamed", 0)) > 0)
		_step(tag + "the style that faction 3 alone speaks", _faction(g, 3).get("culture") == own["key"] and str(now["copies"]).contains(String(own["key"])), [_faction(g, 3), now])
		_step(tag + "and the faction's", _faction(g, 2).get("culture") == key, _faction(g, 2))

## FX-08b, fault 3: after the button the map is read and drawn from the turned world, not from water and shading kept from
## before; tiles baked before are gone. The control is the same world reopened, which keeps nothing.
func turndrawn() -> void:
	var g := _whole()
	g.atlas_set_root(_out.path_join("atlas"))
	g.bake_all(0)
	_step("premise: tiles are baked", int(g.atlas_status().get("chunks", 0)) > 0, g.atlas_status())
	g.build_color_texture()
	g.sample_cell(1, 1)
	# A tile that is ready when the map turns shows the map as it lay, so it must not be handed out afterwards.
	for i in 400:
		if g.lod_prepare() == 1:
			break
		OS.delay_msec(20)
	g.lod_request_tile(1, 0, 0)
	for i in 400:
		if int(g.lod_worker_stats().get("ready", 0)) > 0:
			break
		OS.delay_msec(20)
	_step("premise: a live tile is ready", int(g.lod_worker_stats().get("ready", 0)) > 0, g.lod_worker_stats())
	_turn(g)
	_step("no tile of the map as it lay is handed out", g.lod_take_ready_tiles(8).is_empty())
	_step("the tiles baked before are gone", int(g.atlas_status().get("chunks", -1)) == 0, g.atlas_status())
	var drawn: Image = g.build_color_texture().get_image()
	var h := _reopen(g, "turndrawn")
	var control: Image = h.build_color_texture().get_image()
	var read := 0
	var seen := 0
	for y in range(128):
		for x in range(256):
			read += 1 if str(g.sample_cell(x, y).get("water")) != str(h.sample_cell(x, y).get("water")) else 0
			seen += 1 if drawn.get_pixel(x, y).to_rgba32() != control.get_pixel(x, y).to_rgba32() else 0
	_step("every cell's water is the turned world's", read == 0, read)
	_step("every pixel too", seen == 0 and drawn.get_size() == control.get_size(), seen)
	# A finished map is read only until it is opened for editing again; turning it would throw its tiles away.
	g.bake_all(0)
	g.set_finalized(true)
	var told: Dictionary = g.center_landmasses()
	_step("a finalized world is not turned", not bool(told["ok"]) and String(told.get("reason", "")) != "" and int(g.atlas_status().get("chunks", 0)) > 0, told)

## Checker's fault F5: a landmass that changes by one cell, or a province with another seat, gets a new number, so what is
## filed under the old one opens nothing. The report must not say that the thing is not in this world. It stays in the list,
## also when the dial goes back (`refactor-r1.5-fx08b-2026-12-22/README.md`, "What a full fix of F5 needs"). With the
## refactor's fixes to the ground (`params::R15_FIXES`) a lower peak no longer changes the region's landmass; a higher sea does, and
## moves towns as well.
func movednote() -> void:
	for whole in [false, true]:
		var g := _whole() if whole else _world()
		_vault(g)
		for l in g.get_continents():
			_note(g, "continent", int(l["id"]))
		for p in g.get_provinces():
			_note(g, "province", int(p["id"]))
		_step("premise: every note opens", _rows(g, "link").is_empty())
		var peak := float(g.get_params()["peak_m"])
		_again(g, {"peak_m": peak * 0.98} if whole else {"sea_level": 0.44})
		var kind := "province" if whole else "landmass"
		var rows := _rows(g, "link").values()
		_step("a %s changed, and its note is listed" % kind, rows.any(func(r): return String(r["reason"]).contains(" its %s changed" % kind)), rows)
		_step("each note is said to have lost what it was on", rows.all(func(r): return r["reason"] == "the note is kept, but its %s changed or is gone; attach it again" % ("landmass" if String(r["name"]).begins_with("continent") else "province")), rows)
		_step("none says that this world has no such thing", rows.all(func(r): return not String(r["reason"]).contains("no such")), rows)
	var t := _world()
	_vault(t)
	_note(t, "settlement", int(t.get_settlements()[0]["tid"]))
	t.civ_delete_settlement(0)
	_again(t)
	var gone := _rows(t, "link").values()
	_step("a settlement that is gone is said to be gone, as before", gone.size() == 1 and gone[0]["reason"] == "the note is kept, but this world has no such settlement", gone)

## Fault 2 and the owner's answer to it (Ruling LC item 22). "Center landmasses" is applied again: the ground is the
## turned one, the marks stand on their land, every id is kept, the settlements the button dropped are back with their
## edits, and no note opens on another town.
func centre() -> void:
	var g := _world({"world": true}, 256, 128)
	_vault(g)
	g.civ_edit_settlement(3, {"name": "Edited", "history": "note"})
	var was := _towns(g)
	for id in was:
		_note(g, "settlement", id)
	_step("a province note", _note(g, "province", int(g.get_provinces()[0]["id"])))
	var pic: Dictionary = g.vault_snapshot("settlement", was.keys()[2], "local", "maps", 64)
	_step("a map picture", bool(pic.get("ok", false)), pic)
	var frozen := -1
	for i in range(g.get_settlements().size()):
		if frozen < 0 and g.town_freeze(i):
			frozen = int(g.get_settlements()[i]["tid"])
	_step("premise: a frozen town", frozen > 0)
	g.label_create(50.0, 60.0, "Before")
	g.poi_add(51.0, 60.0, "ruin", "Before")
	var pin := int(g.poi_list()[0]["id"])
	var town: Dictionary = g.get_settlements()[0]
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 2.0, 1.0, 0.0, false, true)
	g.paint_stroke_at(town["x"], town["y"])
	g.paint_commit()
	g.civ_territory_paint_at(town["x"], town["y"], 2, 2.0, false)
	g.civ_territory_commit()
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(float(town["x"]) + 6.0, float(town["y"]))
	g.sculpt_end_stroke()
	g.sculpt_commit("before the turn")
	g.recompute_civilisation()
	was = _towns(g)
	var owned: int = int(g.sample_cell(town["x"], town["y"]).get("controlling_faction", -1))
	_step("premise: a painted border", owned == 2, owned)
	var painted: int = _rows_count(g, "painted_cells")
	var claimed: int = _rows_count(g, "claimed_cells")
	var off := int(g.center_landmasses().get("offset", 0))
	_step("the map turns", off != 0, off)
	var ground := _ground(g)
	g.label_create(80.0, 60.0, "After")
	g.poi_add(81.0, 60.0, "ruin", "After")
	_step("the turn is not among what will be lost", g.regenerate_plan(SEED, KM, 256, 128)["lost"].is_empty(), g.regenerate_plan(SEED, KM, 256, 128)["lost"])
	var h := _reopen(g, "turned")
	var there := func(x: float) -> float: return fposmod(x - off, 256.0)
	for w in [g, h]:
		var tag := "live: " if w == g else "reopened: "
		for round in [1, 2]:
			_step(tag + "regenerate", _again(w))
			_step(tag + "the ground is the turned one", _ground(w) == ground)
			_step(tag + "the labels", w.label_list().map(func(l): return [l["text"], l["x"]]) == [["Before", there.call(50.0)], ["After", 80.0]], w.label_list())
			_step(tag + "the pins, by id", w.poi_list().map(func(p): return [p["name"], p["x"]]) == [["Before", there.call(51.0)], ["After", 81.0]] and int(w.poi_list()[0]["id"]) == pin, w.poi_list())
			var now := _towns(w)
			var at := func(id): return now.has(id) and int(now[id]["x"]) == int(there.call(was[id]["x"])) and now[id]["y"] == was[id]["y"] and now[id]["name"] == was[id]["name"]
			var back := was.keys().filter(at)
			_step(tag + "every settlement is back on its land, under its id", back.size() == was.size(), "%d of %d" % [back.size(), was.size()])
			_step(tag + "the painted border is where the town is", int(w.sample_cell(int(there.call(float(town["x"]))), town["y"]).get("controlling_faction", -1)) == owned)
			_step(tag + "the paint too", _rows_count(w, "painted_cells") == painted and _rows_count(w, "claimed_cells") == claimed)
			_step(tag + "nothing to report", w.regenerate_unfitted().is_empty(), w.regenerate_unfitted())
			w.sculpt_commit("nothing")
	# The dial moves: what has no town is listed, and nothing names another one.
	_step("regenerate elsewhere", _again(g, {"climate.lat_n": 43.0, "sea_level": 0.45}))
	var now := _towns(g)
	var wrong := was.keys().filter(func(id): return now.has(id) and (absf(float(now[id]["x"]) - there.call(was[id]["x"])) > 3.0 or absf(float(now[id]["y"]) - float(was[id]["y"])) > 3.0))
	_step("no note opens on another town", wrong.is_empty(), wrong)
	var gone := was.keys().filter(func(id): return not now.has(id))
	_step("premise: some towns are gone", gone.size() > 0)
	_step("each note without a town is listed", _rows(g, "link").size() >= gone.size(), [_rows(g, "link").size(), gone.size()])
	_step("the map picture is listed", now.has(was.keys()[2]) or _rows(g, "snapshot").size() == 1)
	_step("the frozen town is listed", now.has(frozen) or _rows(g, "town").has(str(frozen)))

## A whole world, 256 x 128, for the cases about the turn.
func _whole() -> WorldGen:
	return _world({"world": true}, 256, 128)

## Presses "Center landmasses" and answers by how many columns the map turned.
func _turn(g: WorldGen) -> int:
	return int(g.center_landmasses().get("offset", 0))

## The turn with nothing to turn: no border painted, no mark made, nothing recorded. Also a world that was reopened, whose
## layers are the file's, and one whose settlements were cleared.
func bare() -> void:
	var g := _whole()
	var was := _towns(g)
	var h := _reopen(g, "bare")
	var c := _whole()
	c.civ_clear_places()
	for w in [g, h, c]:
		var tag := "new: " if w == g else ("reopened: " if w == h else "cleared: ")
		var off := _turn(w)
		_step(tag + "the map turns", off != 0, off)
		_step(tag + "it regenerates", _again(w))
		var now := _towns(w)
		var home := was.keys().filter(func(id): return now.has(id) and int(now[id]["x"]) == posmod(int(was[id]["x"]) - off, 256))
		_step(tag + "with the right settlements", home.size() == (0 if w == c else was.size()) and now.size() == home.size(), [home.size(), now.size()])

## A turn ends what could be undone: every step would put back a piece of the map as it lay before.
func turnundo() -> void:
	var g := _whole()
	g.sculpt_set_feature("hills")
	g.sculpt_begin_stroke()
	g.sculpt_add_point(60.0, 60.0)
	g.sculpt_end_stroke()
	g.sculpt_commit("x")
	g.poi_add(60.0, 60.0, "ruin", "P")
	g.way_delete("generated", 0)
	_step("premise: there is something to undo", g.can_undo())
	_turn(g)
	var ground := _ground(g)
	_step("nothing can be undone", not g.can_undo() and String(g.undo_last()) == "" and not g.redo_available())
	_step("and the ground stays", _ground(g) == ground and g.poi_list().size() == 1)

## Every lane or road deleted one by one: those are gone, another world's own are not.
func onebyone() -> void:
	var g := _world()
	var other := _world()
	_again(other, {"climate.lat_n": 80.0})
	while g.get_sea_routes().size() > 0:
		g.way_delete("sea_lane", 0)
	_again(g)
	_step("the deleted lanes stay deleted", g.get_sea_routes().is_empty())
	_again(g, {"climate.lat_n": 80.0})
	_step("another climate's lanes are there", g.get_sea_routes().size() == other.get_sea_routes().size() and other.get_sea_routes().size() > 0, [g.get_sea_routes().size(), other.get_sea_routes().size()])

## Everything the user removed, cleared or named stays so over a turn.
func turnremoved() -> void:
	var g := _whole()
	g.ns_rename_all("desert", false)
	var names: Array = g.get_continents().map(func(c): return c["name"])
	var provs: Array = g.get_provinces().map(func(p): return p["name"])
	g.way_delete("generated", 0)
	g.way_delete("generated", 0)
	var lane: bool = g.get_sea_routes().size() > 1
	if lane:
		g.way_delete("sea_lane", 0)
	g.civ_clear_territory()
	var left := [g.get_roads().size(), g.get_sea_routes().size()]
	_turn(g)
	var h := _reopen(g, "turnremoved")
	for w in [g, h]:
		_again(w)
		_step("deleted roads and lanes stay deleted", [w.get_roads().size(), w.get_sea_routes().size()] == left, [w.get_roads().size(), w.get_sea_routes().size(), left])
		_step("cleared borders stay cleared", int(w.civ_clear_territory()["cleared_cells"]) == 0)
		_step("the landmasses keep their given names", w.get_continents().map(func(c): return c["name"]) == names, [w.get_continents().map(func(c): return c["name"]), names])
	var p := _whole()
	p.ns_rename_all("desert", false)
	provs = p.get_provinces().map(func(x): return x["name"])
	_turn(p)
	_again(p)
	_step("so do the provinces", p.get_provinces().map(func(x): return x["name"]) == provs, [p.get_provinces().map(func(x): return x["name"]), provs])

## The factions, religions and recorded years come over a turn with the settlements.
func turnfaction() -> void:
	var g := _whole()
	var mine: int = g.civ_add_faction()
	g.civ_set_faction_field(mine, "name", "Mine")
	g.civ_edit_settlement(1, {"faction": mine, "name": "Seventhton"})
	var gone := _whole()
	gone.civ_remove_faction()
	var left: int = gone.get_factions().size()
	g.recompute_civilisation()
	g.civ_add_year(100)
	g.civ_add_year(200)
	g.civ_delete_settlement(2)
	g.recompute_civilisation()
	# Adding the next year records the one the cursor stands on.
	g.civ_add_year(300)
	_step("premise: a settlement went between two years", g.civ_year_diff_removed(200).size() == 1)
	var removed: Array = g.civ_year_diff_removed(200)
	var owner := func(w: WorldGen, x: int, y: int) -> int: return int(w.sample_cell(x, y).get("controlling_faction", -1))
	var t: Dictionary = g.get_settlements()[1]
	g.civ_goto_year(100)
	var claimed := []
	for x in range(0, 256, 5):
		claimed.append(owner.call(g, x, int(t["y"])))
	var off := _turn(g)
	var h := _reopen(g, "turnfaction")
	for w in [g, h]:
		var tag := "live: " if w == g else "reopened: "
		_again(w)
		_step(tag + "the added faction is back with its town", _faction(w, mine).get("name") == "Mine" and int(w.get_settlements()[1]["faction"]) == mine, _faction(w, mine))
		_step(tag + "the years are", Array(w.get_civ_timeline_years()) == [100, 200, 300], w.get_civ_timeline_years())
		_step(tag + "with the same difference", w.civ_year_diff_removed(200).size() == removed.size() and removed.size() == 1, w.civ_year_diff_removed(200))
		var r: Dictionary = w.civ_year_diff_removed(200)[0] if w.civ_year_diff_removed(200).size() > 0 else {}
		_step(tag + "on the turned map", int(r.get("x", -1)) == posmod(int(removed[0]["x"]) - off, 256), [r, removed[0]])
		w.civ_goto_year(100)
		var now := []
		for x in range(0, 256, 5):
			now.append(owner.call(w, posmod(x - off, 256), int(t["y"])))
		_step(tag + "a year's borders turned too", now == claimed, [now, claimed])
	_turn(gone)
	_again(gone)
	_step("a removed faction stays removed", gone.get_factions().size() == left, gone.get_factions().size())

## The count of `kind` in what the world holds.
func _rows_count(g: WorldGen, kind: String) -> int:
	for r in g.regenerate_kept():
		if r["kind"] == kind:
			return int(r["count"])
	return 0

## Owner, Ruling LC item 22: the edits of the ground that are not made again are named, with how often, before the run.
func lost() -> void:
	var g := _world()
	_step("nothing done, nothing lost", g.regenerate_plan(SEED, KM, 256, 164)["lost"].is_empty())
	g.erode_op({"droplets": 200})
	g.erode_op({"droplets": 200})
	g.carve_fjords()
	var names := {}
	for r in g.regenerate_plan(SEED, KM, 256, 164)["lost"]:
		names[r["name"]] = int(r.get("count", 0))
		_step("%s is said to be gone" % r["name"], not bool(r["stored"]))
	_step("each with its count", names == {"Carve fjords": 1, "Erode (droplet)": 2}, names)
	_again(g)
	_step("the report says it once more", _rows(g, "terrain").size() == 1)
	_step("and then it is over", g.regenerate_plan(SEED, KM, 256, 164)["lost"].is_empty())

## Fault 3. Auto-populate deals new ids; none may be one that waits or that something names.
func populate() -> void:
	var g := _world()
	_vault(g)
	var was := _towns(g)
	for i in range(was.size()):
		g.civ_edit_settlement(i, {"history": "note %d" % i})
	for id in was:
		_note(g, "settlement", id)
	_again(g, {"climate.lat_n": 67.0})
	_step("premise: some edits wait", _rows(g, "place").size() > 0)
	_step("Auto-populate", bool(g.civ_populate().get("ok", false)))
	var fresh := _towns(g)
	_step("its towns have ids nobody had", fresh.keys().all(func(id): return not was.has(id)), fresh.keys())
	_again(g, {"climate.lat_n": 55.0})
	var now := _towns(g)
	_step("as many ids as settlements", now.size() == g.get_settlements().size())
	_step("no id moved to another town", was.keys().all(func(id): return _same_or_gone(id, was, now)))

## Fault 4. A value the user set stays the user's when another dial happens to generate the same one.
func coincide() -> void:
	# A settlement's polity, tier and population: found by asking what the other dial makes, then setting exactly that.
	var a := _world()
	var ta := _towns(a)
	for dial in [{"civ.factions": 7}, {"sea_level": 0.425}, {"river_density": 1.1}]:
		var back := {dial.keys()[0]: a.get_params()[dial.keys()[0]]}
		var b := _world()
		_again(b, dial)
		var tb := _towns(b)
		for f in ["faction", "kind", "population"]:
			var ids := ta.keys().filter(func(id): return tb.has(id) and tb[id][f] != ta[id][f] and (f != "faction" or int(tb[id][f]) in range(1, 7)))
			if ids.is_empty():
				continue
			var id: int = ids[0]
			var u := _world()
			u.civ_edit_settlement(ta.keys().find(id), {f: tb[id][f]})
			_again(u, dial)
			u = _reopen(u, "between")
			_again(u, back)
			var z: Dictionary = _towns(u).get(id, {})
			_step("%s of %s, set to what %s makes, survives" % [f, ta[id]["name"], dial], z.get(f) == tb[id][f], "%s, generated %s" % [z.get(f), ta[id][f]])
	# A faction's technology against the base technology dial.
	var c := _world({"civ.base_ag_tech": 2})
	var made := str(_faction(c, 2)["ag_tech"])
	var d := _world({"civ.base_ag_tech": 1})
	d.civ_set_faction_field(2, "ag_tech", made)
	_again(d, {"civ.base_ag_tech": 2})
	_step("an untouched faction follows the dial", str(_faction(d, 3)["ag_tech"]) == made)
	var e := _reopen(d, "tech")
	for w in [d, e]:
		_again(w, {"civ.base_ag_tech": 1})
		_step("a technology the user set survives the dial", str(_faction(w, 2)["ag_tech"]) == made, _faction(w, 2)["ag_tech"])
		_step("and the untouched one goes back", str(_faction(w, 3)["ag_tech"]) != made)

## The roads, lanes and claims `g` shows, as text to compare.
func _network(g: WorldGen) -> Array:
	return [g.get_roads().map(func(r): return r["name"]), g.get_sea_routes().map(func(r): return r["name"])]

## Fault 5. What the user removed stays removed: one road, one lane, all of them, the claims.
func removals() -> void:
	var g := _world()
	var full := _network(g)
	_step("premise: roads and lanes", full[0].size() > 3 and full[1].size() > 1, full)
	g.way_delete("generated", 1)
	g.way_delete("sea_lane", 0)
	var left := _network(g)
	_again(g)
	_step("a deleted road and lane stay deleted", _network(g) == left, _network(g))
	_again(g)
	_step("a second regenerate changes nothing", _network(g) == left, _network(g))
	var h := _reopen(g, "removed")
	_again(h)
	_step("after save and reopen too", _network(h) == left, _network(h))
	_again(g, {"climate.lat_n": 67.0})
	_again(g, {"climate.lat_n": 55.0})
	_step("and after a dial went away and back", _network(g) == left, _network(g))
	# Taking a deletion back is an edit too.
	var u := _world()
	u.way_delete("generated", 1)
	u.undo_last()
	_again(u)
	_step("an undone deletion is no deletion", _network(u) == full)
	# Recompute is the button that lays the network again, so it still brings a road back.
	g.recompute_civilisation()
	_again(g)
	_step("a recomputed network is whole again", _network(g)[0].size() == full[0].size())
	var c := _world()
	c.civ_clear_ways()
	_again(c)
	_step("cleared ways stay cleared", _network(c) == [[], []], _network(c))
	_again(c, {"climate.lat_n": 67.0})
	_step("also where other towns stand", _network(c) == [[], []], _network(c))
	var t := _world()
	t.civ_clear_territory()
	_again(t)
	_step("cleared territory stays cleared", int(t.civ_clear_territory()["cleared_cells"]) == 0 and t.get_provinces().is_empty())
	var s: Dictionary = t.get_settlements()[0]
	t.civ_territory_paint_at(s["x"], s["y"], 1, 5.0, false)
	t.civ_territory_commit()
	var r := _reopen(t, "claims")
	for w in [t, r]:
		_again(w)
		var n := int(w.civ_clear_territory()["cleared_cells"])
		_step("and only the borders painted since are claimed", n > 0 and n < 200, n)

# ------------------------------------------------------------------------------------- seats after a deletion ---

## Every province reads its own seat, or none: what `get_provinces`, a province note's figures, its map snapshot and the
## region labels answer, against `seat` (province id to the seat's settlement id, taken before anything was deleted).
func _seats_read(g: WorldGen, seat: Dictionary, when: String) -> void:
	var towns := _towns(g)
	var rows: Array = g.get_settlements()
	# Every candidate drawn: the overlap cull would hide most province names.
	g.labels_generate({"cull": {"on": false}})
	var labels: Array = g.labels_render_list().filter(func(l): return l["class"] == "region")
	var wrong := {"provinces": [], "figures": [], "snapshot": [], "labels": []}
	for p in g.get_provinces():
		var id := int(p["id"])
		var town: Dictionary = towns.get(seat[id], {})
		var i := int(p.get("capital_settlement_index", -1))
		if (i >= 0) != (not town.is_empty()) or (i >= 0 and int(rows[i]["tid"]) != seat[id]):
			wrong["provinces"].append([p["name"], i])
		var at: String = "" if town.is_empty() else "%d, %d" % [town["x"], town["y"]]
		var told := String(g.vault_entity_values("province", id).get("coordinates", ""))
		if told != at:
			wrong["figures"].append([p["name"], told, at])
		var shot: Dictionary = g.vault_snapshot("province", id, "local", "", 64)
		if bool(shot.get("ok", false)) == town.is_empty():
			wrong["snapshot"].append([p["name"], shot.get("error", "rendered")])
		## A label stands within a few cells of its seat (Ruling HM puts it on the bank the town stands on).
		var mine := labels.filter(func(l): return l["text"] == p["name"])
		if mine.size() != (0 if town.is_empty() else 1) or mine.any(func(l): return Vector2(l["x"], l["y"]).distance_to(Vector2(town["x"], town["y"])) > 3.0):
			wrong["labels"].append([p["name"], mine.map(func(l): return [l["x"], l["y"]]), at])
	_step(when + ": every province names its own seat, or none", wrong["provinces"].is_empty(), wrong["provinces"])
	_step(when + ": its note's place is the seat's", wrong["figures"].is_empty(), wrong["figures"])
	_step(when + ": a map of it is centred only when it has a seat", wrong["snapshot"].is_empty(), wrong["snapshot"])
	_step(when + ": its name stands at its seat", wrong["labels"].is_empty(), wrong["labels"])

## Between a deletion and the next recompute the stored seats count in the list from before it. No reader may name the
## town one place further on; a deleted seat is no seat.
func seats() -> void:
	var g := _world()
	_vault(g)
	var seat := _seats(g)
	var first: int = g.get_provinces()[0]["capital_settlement_index"]
	var taken: Array = g.get_provinces().map(func(p): return int(p["capital_settlement_index"]))
	var other := 0
	while taken.has(other):
		other += 1
	_step("premise: a town that is no seat stands before a seat", other < taken.max(), [other, taken])
	_seats_read(g, seat, "as made")
	g.civ_delete_settlement(other)
	_seats_read(g, seat, "another town deleted")
	g.civ_delete_settlement(first - 1 if other < first else first)
	_step("premise: a seat is gone", not _towns(g).has(seat[int(g.get_provinces()[0]["id"])]))
	_seats_read(g, seat, "a seat deleted too")

## Each province's id and the settlement that is its seat.
func _seats(g: WorldGen) -> Dictionary:
	var t: Array = g.get_settlements()
	var d := {}
	for p in g.get_provinces():
		d[int(p["id"])] = int(t[p["capital_settlement_index"]]["tid"])
	return d

## The fault class of fault 3, on provinces: they were numbered by their seat's position, so one city less moved the ids of
## all after it. Each way to that: a recompute, a painted border, and a regenerate straight after the deletion.
func provinces() -> void:
	for how in ["recompute", "border", "regenerate"]:
		var g := _world()
		_vault(g)
		var was := _seats(g)
		for id in was:
			_note(g, "province", id)
		_step("premise: several provinces", was.size() > 3, was)
		var t: Array = g.get_settlements()
		var first: int = g.get_provinces()[0]["capital_settlement_index"]
		g.civ_delete_settlement(first)
		if how == "recompute":
			g.recompute_civilisation()
		elif how == "border":
			g.civ_territory_paint_at(t[first + 1]["x"], t[first + 1]["y"], 2, 2.0, false)
			g.civ_territory_commit()
		else:
			_again(g)
		## Another town of the nation may take the seat (it does here with the refactor's fixes to the ground, `params::R15_FIXES`;
		## without them the province was gone). That is a new province: it gets a number that no note names.
		var now := _seats(g)
		var gone: int = was.keys()[0]
		_step(how + ": the seat is gone", not now.values().has(was[gone]) and not now.has(gone), [now, was])
		_step(how + ": every other province keeps its id", was.keys().all(func(id): return id == gone or now.get(id) == was[id]), [now, was])
		_step(how + ": a new province has a new id", now.keys().all(func(id): return was.has(id) or id > was.keys().max()), [now, was])

## Fault 5, a removed faction: it stays removed, and what it would have held is unclaimed.
func faction() -> void:
	var g := _world()
	var left: int = g.get_factions().size() - 1
	_step("remove the last faction", g.civ_remove_faction())
	var h := _reopen(g, "faction")
	for w in [g, h]:
		_again(w)
		_step("a removed faction stays removed", w.get_factions().size() == left, w.get_factions().size())
		_step("no settlement is under it", w.get_settlements().all(func(s): return int(s["faction"]) <= left))
	_again(g, {"civ.factions": 8})
	_step("raising the number of factions still adds some", g.get_factions().size() == left + 2, g.get_factions().size())
	g = _world()
	var mine: int = g.civ_add_faction()
	g.civ_set_faction_field(mine, "name", "Mine")
	_again(g)
	_step("an added faction stays", _faction(g, mine).get("name") == "Mine")

## Owner, Ruling LC item 22: a world whose settlements were cleared on purpose stays empty; Auto-populate, either one,
## brings them back. (A world that is empty because its ground bears nothing is not one of those: `regen_keep_tests.rs`.)
func cleared() -> void:
	var g := _world()
	var full := g.get_settlements().size()
	var pops: PackedInt64Array = [0, 0]
	pops[0] = g.get_roads().size()
	g.civ_clear_places()
	_step("nothing is lost by it", g.regenerate_plan(SEED, KM, 256, 164)["lost"].is_empty())
	var h := _reopen(g, "cleared")
	for w in [g, h]:
		_again(w)
		_step("no settlement, road or border", w.get_settlements().is_empty() and _network(w) == [[], []] and int(w.civ_clear_territory()["cleared_cells"]) == 0)
		_again(w, {"climate.lat_n": 67.0})
		_step("nor under another climate", w.get_settlements().is_empty())
		w.set_params({"climate.lat_n": 55.0})
		_again(w)
	_step("Auto-populate brings them back", bool(g.civ_populate().get("ok", false)) and g.get_settlements().size() == full, g.get_settlements().size())
	_step("so does the keeping one", bool(h.civ_populate_keep().get("ok", false)) and h.get_settlements().size() == full, h.get_settlements().size())
	for w in [g, h]:
		_again(w)
		_step("and then they stay, with their roads", w.get_settlements().size() == full and w.get_roads().size() == pops[0], [w.get_settlements().size(), w.get_roads().size()])

## Fault 6. Timeline decisions, imported events and landmark notes that name nothing are listed.
func dangling() -> void:
	var g := _world()
	_vault(g)
	var was := _towns(g)
	g.landmark_run()
	var marks: Array = g.landmark_names()
	# On screen a number never breaks over two lines; in a note it is plain text (Ruling LC item 7, Q-4).
	var thin := 0
	for l in g.landmarks():
		var shown := " → ".join(PackedStringArray(l["causal"]))
		if shown.contains("\u202f"):
			thin += 1
			var id := int(g.vault_landmark_entity_id("%s@%d,%d" % [l["kind"], l["x"], l["y"]]).get("entity_id", -1))
			if thin <= 3:
				_step("a note's numbers are plain", String(g.vault_entity_values("landmark", id).get("causal", "")) == shown.replace("\u202f", " "), [shown, g.vault_entity_values("landmark", id)])
	_step("premise: landmarks with large numbers", thin > 0)
	var noted := {}
	for m in marks.slice(0, 40):
		if _note(g, "landmark", int(m["id"])):
			noted[int(m["id"])] = true
	for id in was:
		g.timeline_decide("Note.md", "chronos", 0, "import", "settlement", id, 0)
	_step("premise: events and decisions on towns", g.timeline_imported_counts().size() > 0)
	_again(g, {"climate.lat_n": 80.0, "sea_level": 0.55})
	var now := _towns(g)
	var gone := was.keys().filter(func(id): return not now.has(id))
	_step("premise: towns are gone", gone.size() > 2, gone.size())
	_step("their timeline decisions are listed", _rows(g, "timeline_decision").size() > 0)
	_step("their imported events are listed", _rows(g, "event").size() > 0)
	_step("landmark notes wait for the landmark pass", _rows(g, "link").is_empty(), _rows(g, "link").size())
	g.landmark_run()
	var there := {}
	for m in g.landmark_names():
		there[int(m["id"])] = true
	var lost := noted.keys().filter(func(id): return not there.has(id))
	_step("premise: landmarks are gone", lost.size() > 0)
	_step("each landmark note without a landmark is listed", _rows(g, "link").size() == lost.size(), "%d of %d" % [_rows(g, "link").size(), lost.size()])

## Fault 6, the waiting edits after save and reopen.
func listed() -> void:
	var g := _world()
	for i in range(g.get_settlements().size()):
		g.civ_edit_settlement(i, {"history": "note %d" % i})
	_again(g, {"climate.lat_n": 67.0})
	var waiting := _rows(g, "place").keys()
	_step("premise: some edits wait", waiting.size() > 0)
	var h := _reopen(g, "waiting")
	_step("the same ones are listed after a reopen", _rows(h, "place").keys() == waiting, _rows(h, "place").keys())

## Owner, Ruling LC item 22: a waiting edit is put on the map by a button, at its old spot with its edits and id. When its
## place is generated again there is one of it.
func put() -> void:
	var g := _world()
	var was := _towns(g)
	for i in range(was.size()):
		g.civ_edit_settlement(i, {"name": "Edited %d" % i, "history": "note"})
	_vault(g)
	for id in was:
		_note(g, "settlement", id)
	_again(g, {"climate.lat_n": 67.0})
	var waiting := _rows(g, "place").keys()
	var dead := _rows(g, "link").size()
	_step("premise: several edits wait", waiting.size() > 1, waiting)
	_step("an unknown id is refused", not bool(g.civ_put_on_map(999999)["ok"]))
	var id := int(waiting[0])
	var r: Dictionary = g.civ_put_on_map(id)
	_step("one is put on the map", bool(r["ok"]) and int(g.get_settlements()[r["index"]]["tid"]) == id, r)
	_step("where it stood, as edited", _same_or_gone(id, was, _towns(g)) and String(_towns(g)[id]["name"]).begins_with("Edited"))
	_step("not a second time", not bool(g.civ_put_on_map(id)["ok"]))
	_step("it is off the list, and so is its note", _rows(g, "place").size() == waiting.size() - 1 and _rows(g, "link").size() == dead - 1)
	_step("the borders are asked for again", g.is_civ_dirty() if g.has_method("is_civ_dirty") else true)
	var h := _reopen(g, "put")
	for w in [g, h]:
		_again(w)
		_step("it stays while its place is not generated", _towns(w).has(id) and _rows(w, "place").size() == waiting.size() - 1)
		_again(w, {"climate.lat_n": 55.0})
		var now := _towns(w)
		_step("its place is back: one of it, and everyone else", now.keys().size() == was.size() and was.keys().all(func(t): return now.has(t) and _same_or_gone(t, was, now)), now.keys())
		_step("with the edits", String(now.get(id, {}).get("name", "")).begins_with("Edited") and _rows(w, "place").is_empty())
	# The ground is water in the next world: refused with a reason, and it still waits.
	_again(g, {"sea_level": 0.55})
	var wet := 0
	for t in _rows(g, "place"):
		if float(g.sample_cell(int(was[int(t)]["x"]), int(was[int(t)]["y"])).get("elevation_m", 1.0)) < 0.0:
			wet += 1
			var no: Dictionary = g.civ_put_on_map(int(t))
			_step("a drowned spot is refused, with the reason", not bool(no["ok"]) and String(no["reason"]).contains("water") and _rows(g, "place").has(t), no)
	_step("premise: a spot drowned", wet > 0)

## Fault 7. Recorded years keep naming the towns they recorded, edited or not.
func years() -> void:
	var g := _world()
	g.civ_add_year(100)
	g.civ_add_year(200)
	var was := _towns(g)
	_again(g, {"climate.lat_n": 58.0})
	var now := _towns(g)
	var gone := was.keys().filter(func(id): return not now.has(id))
	_step("premise: some recorded towns are not on this world", gone.size() > 0)
	_step("one row says how many", _rows(g, "years").size() == 1 and String(_rows(g, "years")[""]["reason"]).contains(str(gone.size())), _rows(g, "years"))
	_step("and no unedited town is called an edit", _rows(g, "place").is_empty(), _rows(g, "place"))
	_again(g, {"climate.lat_n": 55.0})
	_step("every town has its id again", _towns(g).keys() == was.keys())
	g.civ_add_year(300)
	_step("the next year shows none removed", g.civ_year_diff_removed(300).is_empty() and g.civ_year_diff_removed_ways(300).is_empty(),
		[g.civ_year_diff_removed(300).size(), g.civ_year_diff_removed_ways(300).size()])

## The verifier's smaller find: a journey to an unedited town is whole again when the town is back.
func journey() -> void:
	var g := _world()
	var t: Array = g.get_settlements()
	g.route_begin("land")
	for i in [0, 2, 1]:
		g.route_append_stop(float(t[i]["x"]), float(t[i]["y"]))
	_step("a bent journey", g.route_commit() >= 0 and g.journey_save("Bent", "", g.route_count() - 1, 100) >= 0)
	var drawn := str(g.journey_list())
	_again(g, {"climate.lat_n": 58.0})
	_step("premise: its end is gone", _rows(g, "journey").size() == 1, _rows(g, "journey"))
	_again(g, {"climate.lat_n": 55.0})
	_step("back: nothing to report", _rows(g, "journey").is_empty(), _rows(g, "journey"))
	_step("back: the route as drawn", str(g.journey_list()) == drawn)

## The three report rows no test held: a conflict without its place, a frozen town without its settlement, a mark whose
## ground is water now.
func flags() -> void:
	var g := _world()
	var t: Array = g.get_settlements()
	for i in range(t.size()):
		g.conflict_add({"name": "C%d" % i, "kind": "siege", "start_year": 1, "sides": [1, 2], "points": PackedVector2Array([Vector2(50, 50)]),
			"anchor_kind": "settlement", "anchor_tid": int(t[i]["tid"])})
		g.poi_add(float(t[i]["x"]), float(t[i]["y"]), "ruin", "P%d" % i)
	var frozen := []
	for i in range(t.size()):
		if g.town_freeze(i) or g.town_state(i, false).get("frozen", false):
			frozen.append(int(t[i]["tid"]))
	_step("premise: frozen towns", frozen.size() > 2, frozen)
	_again(g, {"climate.lat_n": 80.0, "sea_level": 0.5})
	var now := _towns(g)
	var gone := t.filter(func(s): return not now.has(int(s["tid"]))).map(func(s): return int(s["tid"]))
	_step("premise: towns are gone", gone.size() > 2)
	_step("each conflict without its place is listed", _rows(g, "conflict").size() == gone.size(), [_rows(g, "conflict").size(), gone.size()])
	_step("each frozen town without its settlement is listed", frozen.filter(func(id): return id in gone).all(func(id): return _rows(g, "town").has(str(id))), _rows(g, "town").keys())
	var wet := []
	for p in g.poi_list():
		if float(g.sample_cell(int(p["x"]), int(p["y"])).get("elevation_m", 1.0)) < 0.0:
			wet.append(str(p["id"]))
	_step("premise: some pins stand in water now", wet.size() > 0)
	_step("each of them is listed", wet.all(func(id): return _rows(g, "poi").has(id)), [wet, _rows(g, "poi").keys()])

## Names Rename all gave to provinces and landmasses: kept with the same province or landmass, listed when it changed.
func regions() -> void:
	var g := _world()
	g.ns_rename_all("desert", false)
	var given: Array = g.get_continents().map(func(c): return c["name"])
	_again(g)
	_step("nothing changed: the same names", g.get_continents().map(func(c): return c["name"]) == given)
	_step("and nothing to report", _rows(g, "continent").is_empty() and _rows(g, "province").is_empty(), g.regenerate_unfitted())
	var level = g.get_params()["sea_level"]
	_again(g, {"sea_level": 0.45})
	var now: Array = g.get_continents().map(func(c): return c["name"])
	var lost := given.filter(func(n): return not now.has(n))
	_step("premise: a coast moved", lost.size() > 0)
	var told: Array = _rows(g, "continent").values().map(func(r): return r["name"])
	_step("each given name that is gone is listed", lost.all(func(n): return told.has(n)), [lost, told])
	var h := _reopen(g, "regions")
	_again(h, {"sea_level": level})
	_step("and is back with its landmass, also after a reopen", h.get_continents().map(func(c): return c["name"]) == given, h.get_continents().map(func(c): return c["name"]))
	_step("with nothing left to report", _rows(h, "continent").is_empty() and _rows(h, "province").is_empty())
	# A rename taken back is not given any more.
	g = _world()
	var made: Array = g.get_continents().map(func(c): return c["name"])
	g.ns_rename_all("desert", false)
	g.ns_rename_undo()
	_again(g)
	_step("an undone rename is gone", g.get_continents().map(func(c): return c["name"]) == made)
