extends SceneTree

## **The undo kinds no other probe in the gate reaches** (PT-4, `REFACTOR_PLAN.md` §3.5; T5-c moves the undo state).
##
## For each kind: the project is saved (s0), edited (s1, which must differ from s0, or the leg proves nothing), undone
## (must equal s0), and redone where the app has a redo (must equal s1). "Equal" is every member of the save: a JSON
## document by its content, anything else (the rasters) by size and CRC32 from the archive's own directory. Set aside in
## a document, because an undo does not put them back and no user data is in them: the id counter `next_id` and the
## name generator's `name_stream`; and a document that holds nothing but empty lists equals a missing one.
## Ledger kinds, through `undo_last` / `redo_last`: a point of interest added, moved and deleted, a landmark's chosen
## kind, a frozen town, a drawn road deleted, a city-state made a faction. Kinds with their own undo: a sculpt draft
## stamp, the seeded villages, Rename all, a vault timeline import and its re-sync, the older-land question's answer.
## A drawn road's deletion has no redo in the app, so its leg ends at the undo.
## Then, after a Generate that keeps the user's data: nothing is left on the ledger, an undo changes nothing, and the
## village undo refuses.
## Covered elsewhere and not repeated: labels, icons, landmark names, way drags and height steps (`_announdo_probe`,
## `_undogroup_probe`), the paint draft (`_paintundo_probe`), colour paint (`_colourpaint_probe`).
##
## Engine only (`WorldGen`), no shell: which undo Ctrl+Z picks is `_announdo_probe`'s. It must never write outside
## `--out`, or pass a leg whose edit changed nothing.
## Run: `--headless --script _undokinds_probe.gd -- --out <scratch dir> --old <project saved by an older build>`
## (`cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip`). Prints `OK`/`FAIL` lines, `RESULT ...`;
## exit 0 all held, 1 a check failed, 2 bad arguments.

var _fails := 0
var _checks := 0
var _out := ""

func _check(what: String, ok: bool, got: Variant = "") -> bool:
	_checks += 1
	print("OK   " if ok else "FAIL ", what, "" if ok or str(got) == "" else "  (%s)" % str(got))
	if not ok:
		_fails += 1
	return ok

func _arg(flag: String) -> String:
	var args := OS.get_cmdline_user_args()
	var i := args.find(flag)
	return args[i + 1] if i >= 0 and i + 1 < args.size() else ""

## The counters an undo leaves advanced (the module doc).
const COUNTERS := ["next_id", "name_stream"]

## The saved project as `{member: content}`, over every member of the zip's central directory (the Zstd rasters that
## `ZIPReader` cannot open included, by size and CRC32). Empty when the save was refused, which the premise of each leg
## then catches.
func _state(g: WorldGen) -> Dictionary:
	var path := _out.path_join("state.ctl")
	DirAccess.remove_absolute(path)
	g.project_save_with_documents(path, g.project_engine_built_documents())
	var b := FileAccess.get_file_as_bytes(path)
	var end := b.size() - 22
	while end >= 0 and b.decode_u32(end) != 0x06054b50:
		end -= 1
	var out := {}
	var zip := ZIPReader.new()
	if end < 0 or zip.open(path) != OK:
		return out
	var at := int(b.decode_u32(end + 16))
	for i in b.decode_u16(end + 10):
		var name := b.slice(at + 46, at + 46 + b.decode_u16(at + 28)).get_string_from_utf8()
		if name.ends_with(".json"):
			var doc: Variant = JSON.parse_string(zip.read_file(name).get_string_from_utf8())
			if doc is Dictionary:
				for k in COUNTERS:
					doc.erase(k)
				if not doc.values().all(func(v): return v is Array and v.is_empty()):
					out[name] = doc
			else:
				out[name] = doc
		else:
			out[name] = "%d/%08x" % [b.decode_u32(at + 24), b.decode_u32(at + 16)]
		at += 46 + b.decode_u16(at + 28) + b.decode_u16(at + 30) + b.decode_u16(at + 32)
	zip.close()
	return out

## The members that differ between two states.
func _diff(a: Dictionary, b: Dictionary) -> Array:
	var keys := a.keys()
	keys.append_array(b.keys().filter(func(k): return not a.has(k)))
	return keys.filter(func(k): return a.get(k) != b.get(k))

## One kind: `edit` and `undo` return whether the engine did it; `redo` is null where the app has no redo. `loose`
## is applied to each state before it is compared, for a known difference named where it is passed.
func _round(g: WorldGen, what: String, edit: Callable, undo: Callable, redo: Variant, loose := Callable()) -> void:
	var s0 := _state(g)
	if not _check("%s: the edit is taken" % what, edit.call()):
		return
	var s1 := _state(g)
	if not _check("%s: premise, the edit changes the save" % what, not s0.is_empty() and not _diff(s0, s1).is_empty()):
		return
	_check("%s: undo is taken" % what, undo.call())
	var was := _state(g)
	if loose.is_valid():
		loose.call(s0)
		loose.call(was)
	var u := _diff(s0, was)
	_check("%s: undo gives back the project as it was" % what, u.is_empty(), u)
	if redo != null:
		_check("%s: redo is taken" % what, redo.call())
		var r := _diff(s1, _state(g))
		_check("%s: redo gives the edit again" % what, r.is_empty(), r)

func _init() -> void:
	_out = _arg("--out")
	var old := _arg("--old")
	if _out == "" or old == "":
		print("usage: -- --out <dir> --old <older project.zip>")
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(_out)
	var g := WorldGen.new()
	g.set_params({"tect.plates": 9})
	if not _check("a world with towns", g.generate_sized(24601, 640.0, 96, 64) and g.get_settlements().size() > 3):
		_done()
		return
	var at := Vector2(float(g.get_settlements()[0]["x"]), float(g.get_settlements()[0]["y"]))
	var undo := func() -> bool: return String(g.undo_last()) != ""
	var redo := func() -> bool: return g.redo_last()

	_round(g, "a point of interest added", func(): return g.poi_add(at.x + 2.0, at.y, "ruin", "Kept Stones") >= 0, undo, redo)
	_round(g, "a point of interest moved", func(): return g.poi_move(0, at.x + 5.0, at.y + 3.0), undo, redo)
	_round(g, "a point of interest deleted", func(): return g.poi_delete(0), undo, redo)

	g.landmark_run()
	var marks: Array = g.landmark_names()
	if _check("a landmark to re-kind", not marks.is_empty()):
		var key := String(marks[0]["key"])
		var other := ""
		for k in g.landmark_kinds():
			if not key.begins_with(String(k["key"]) + "@"):
				other = String(k["key"])
				break
		_round(g, "a landmark's chosen kind", func(): return g.landmark_set_kind_override(key, other), undo, redo)

	_round(g, "a frozen town", func(): return g.town_freeze(0), undo, redo)

	g.way_begin("track")
	g.way_append_point(at.x, at.y)
	g.way_append_point(at.x + 9.0, at.y + 2.0)
	if _check("a road is drawn", g.way_commit() >= 0):
		_round(g, "a drawn road deleted", func(): return g.way_delete("manual", 0), undo, null)

	# A city-state is a large place of no faction: the world and the steps of `tools/city_states_drive.gd` (every faction
	# removed), at half its grid. The 96x64 world above has no seat.
	var c := WorldGen.new()
	c.generate_sized(483920, 800.0, 256, 164)
	while c.civ_remove_faction():  # each call takes the last faction, until it refuses
		pass
	c.recompute_civilisation()  # removing a faction leaves its provinces until a rebuild; an undo rebuilds
	var seats: Array = c.civ_spheres().get("seats", [])
	if _check("a city-state whose sphere can be made a faction", not seats.is_empty(), c.civ_spheres()):
		var seat := int(seats[0]["index"])
		_round(c, "a sphere made a faction", func(): return bool(c.civ_promote_sphere(seat).get("ok", false)),
			func(): return String(c.undo_last()) != "", func(): return c.redo_last())

	# The shell's Ctrl+Z takes a draft stamp first (`app.gd` `_undo_last_impl` asks the tool), so these have their own.
	g.sculpt_set_feature("hills")
	_round(g, "a sculpt draft stamp", func():
		g.sculpt_begin_stroke()
		g.sculpt_add_point(at.x + 6.0, at.y + 6.0)
		return g.sculpt_end_stroke() >= 0, func(): return g.sculpt_undo(), func(): return g.sculpt_redo())
	# Known (`OUTSTANDING_WORK.md`): the undo gives a generated road a new id, so the generated roads' ids are set
	# aside here, and nothing else of them.
	_round(g, "the seeded villages", func(): return int(g.civ_seed_villages_now().get("added", 0)) > 0,
		func(): return bool(g.civ_seed_villages_undo().get("ok", false)), null, func(state: Dictionary):
			for road in state["entities/ways.json"]["roads"]:
				road.erase("id")
			state["entities/settlements.json"].erase("road_order")
			state["entities/settlements.json"].erase("network"))
	var cultures: PackedStringArray = g.civ_culture_vocabulary()
	_round(g, "Rename all", func(): return int(g.ns_rename_all(cultures[cultures.size() - 1], true).get("renamed", 0)) > 0,
		func(): return g.ns_rename_undo(), null)

	var vault := _out.path_join("vault")
	DirAccess.make_dir_recursive_absolute(vault)
	var note := vault.path_join("History.md")
	FileAccess.open(note, FileAccess.WRITE).store_string("# History\n\n```chronos\n- [120] The road is opened\n```\n")
	_check("the scratch vault connects", bool(g.vault_connect(vault, "scratch").get("ok", false)))
	var token := [""]
	_round(g, "a vault timeline imported", func():
		var r: Dictionary = g.timeline_decide("History.md", "chronos", 0, "import", "world", 0, 0)
		token[0] = String(r.get("undo", ""))
		return bool(r.get("ok", false)), func(): return bool(g.timeline_decide_undo(token[0]).get("ok", false)), null)
	g.timeline_decide("History.md", "chronos", 0, "import", "world", 0, 0)
	FileAccess.open(note, FileAccess.WRITE).store_string("# History\n\n```chronos\n- [120] The road is opened\n- [140] The bridge falls\n```\n")
	_round(g, "a vault timeline re-synced", func():
		var r: Dictionary = g.timeline_resync_apply("History.md", "chronos", 0, "world", 0, true, true, true)
		token[0] = String(r.get("undo", ""))
		return bool(r.get("ok", false)), func(): return bool(g.timeline_resync_undo(token[0]).get("ok", false)), null)

	# The older-land answer: only a project from before a rule is asked.
	var o := WorldGen.new()
	_check("the older project opens", bool(o.project_open(old).get("ok", false)))
	var boxes: Array = o.rules_question()
	if _check("it is asked about its rules", not boxes.is_empty()):
		_round(o, "the older-land answer", func():
			o.rules_answer(PackedStringArray([String(boxes[0]["id"])]))
			return true, func():
			o.rules_answer_undo()
			return true, null)

	# Across a Generate that keeps the user's data: the ledger starts again, so an undo cannot take back half of it.
	_check("premise: there is something to undo before the Generate", g.can_undo() and g.sculpt_stamp_count() > 0)
	_check("premise: the villages can be taken back before the Generate",
		int(g.civ_seed_villages_now().get("added", 0)) > 0 and g.civ_seed_villages_can_undo())
	_check("the Generate keeps the data", g.regenerate_sized(24601, 640.0, 96, 64))
	var after := _state(g)
	_check("after a Generate nothing is on the ledger", not g.can_undo() and not g.redo_available(), g.undo_label())
	_check("an undo then takes nothing", String(g.undo_last()) == "")
	_check("the village undo refuses", not g.civ_seed_villages_can_undo() and not bool(g.civ_seed_villages_undo().get("ok", false)))
	var d := _diff(after, _state(g))
	_check("and the project is as the Generate left it", not after.is_empty() and d.is_empty(), d)
	_done()

func _done() -> void:
	print("RESULT undokinds checks=%d fail=%d" % [_checks, _fails])
	quit(1 if _fails > 0 else 0)
