extends SceneTree

## **FX-08a: the ways a keeping regenerate lost or misplaced the user's data**, one case per fault its verifier found
## (`docs/evidence/refactor-r1.5-fx08a-verify-2026-12-22/README.md`), and the cases that check only read. Each case makes
## its own world, does what a user would do, and checks the result by value: `OK` or `FAIL:` a line, exit code 1 on any
## `FAIL:`. `_regenkeep_probe.gd` holds the whole keep set on one world; this one holds the corners.
##
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _regenkeep_cases_probe.gd -- \
##       --out <scratch dir> [--cases a,b,c]
## Headless is right: no pixel is read. It must never write outside `--out`, and never read the owner's settings (run it
## under a scratch APPDATA). `die` needs a debug library: it asks for a forced failure (`regen_bridge.rs::fail_point`).

## The world of every case unless it says otherwise: `_regenkeep_probe.gd`'s seed and size, 13 settlements.
const SEED := 24601
const KM := 800.0
## Every case, in the order they run.
const CASES := ["die", "centre", "populate", "coincide", "removals", "faction", "cleared", "dangling", "listed", "years", "put", "journey", "flags", "regions"]

## Failed checks so far.
var _fails := 0
## The scratch directory.
var _out := ""

## One checked fact.
func _step(what: String, ok: bool, got: Variant = null) -> bool:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got).left(400))
	_fails += 0 if ok else 1
	return ok

## Reads the arguments, runs the cases and quits with 0 or 1.
func _init() -> void:
	var args := OS.get_cmdline_user_args()
	_out = args[args.find("--out") + 1]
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
	for at in ["replay", "second_pass"]:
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

## Fault 2. Re-centring drops the settlements but not what is filed by their ids; no such reference may open on another
## town. Marks made after the turn stand on the unturned ground and are listed one by one; those from before are right.
func centre() -> void:
	var g := _world({"world": true}, 256, 128)
	_vault(g)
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
	g.label_create(50.0, 60.0, "Before")
	g.poi_add(51.0, 60.0, "ruin", "Before")
	_step("the map turns", int(g.center_landmasses().get("offset", 0)) != 0)
	g.label_create(80.0, 60.0, "After")
	g.poi_add(81.0, 60.0, "ruin", "After")
	var h := _reopen(g, "turned")
	for w in [g, h]:
		var tag := "live: " if w == g else "reopened: "
		_step(tag + "regenerate", _again(w, {"climate.lat_n": 43.0, "sea_level": 0.45}))
		var now := _towns(w)
		var wrong := was.keys().filter(func(id): return not _same_or_gone(id, was, now))
		_step(tag + "no note opens on another town", wrong.is_empty(), wrong)
		_step(tag + "each note without a town is listed", was.keys().all(func(id): return now.has(id)) or _rows(w, "link").size() >= was.keys().filter(func(id): return not now.has(id)).size())
		_step(tag + "the map picture is listed", now.has(was.keys()[2]) or _rows(w, "snapshot").size() == 1, _rows(w, "snapshot"))
		_step(tag + "the frozen town is listed", frozen < 0 or now.has(frozen) or _rows(w, "town").has(str(frozen)), _rows(w, "town"))
		var turned := []
		for r in w.regenerate_unfitted():
			if r["stored"] and String(r["reason"]).contains("re-centred"):
				turned.append("%s %s" % [r["kind"], r.get("name", "")])
		_step(tag + "exactly the marks made after the turn are listed", turned == ["label After", "poi After"], turned)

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
