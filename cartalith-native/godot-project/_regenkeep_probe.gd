extends SceneTree

## **FX-08a: does a same-seed regenerate keep the user's own data?** (`REFACTOR_PLAN.md` §4.5, Ruling LC items 3, 10, 12.)
##
## Builds a world, puts one of every kind of user-made data into it through the `#[func]`s the shell's own tools call,
## saves it, regenerates it, and saves again. The archives are compared member by member, by value, by
## `crates/cartalith-godot/tests/regen_keep_gate.rs` (`REGEN_KEEP_OUT=<out>`), the one place that can read a Zstd raster.
## Files written to `--out`:
##   before.ctl     the edited world
##   again.ctl      after `regenerate_sized` with nothing changed
##   twice.ctl      after a second one (this and every later one runs on a worker thread, as the shell runs it)
##   reopened.ctl   `again.ctl`, given one entry no build knows, opened in a fresh `WorldGen`, regenerated, saved
##                  (save, reopen, regenerate, save)
##   away.ctl       regenerated with another climate (settlements move; edits are parked)
##   back.ctl       regenerated with the climate put back
##   back_reopened.ctl   the same, but `away.ctl` opened in a fresh `WorldGen` first: what waits must come through the save
##   populated.ctl  after `civ_populate_keep` (Auto-populate keeping the edits)
##   old_before.ctl / old_again.ctl   the committed populated fixture (a save from before the placement record), opened
##                  and re-saved, and the same after a regenerate
##   plain_before.ctl / plain_again.ctl   the same pair with the R1.5 fixes off, so on the ground the fixture was saved on
##   presub_*.ctl, legacy_*.ctl   the same pair for the two older fixtures, which open without their hydrology (`--presub`,
##                  `--legacy`): a regenerate is the only way they get it, so it must not cost their data
## and `rows.json`: `regenerate_unfitted()` after each run, for the gate.
##
## It also checks what an archive cannot show: the undo stacks are empty, `regenerate_plan` answers before the run, and
## a regenerate at another seed is refused with the world untouched.
##
## It must never write outside `--out` and `--vault`, or read the owner's settings (scratch APPDATA). Headless is right:
## no pixel is read.
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _regenkeep_probe.gd -- \
##       --out <dir> --vault <empty dir> --pack <reference_pack.zip> --old <populated_2026-12-21.ctl> \
##       --presub <project_pre_substrate_2026-09-24.zip> --legacy <legacy_records_seed24601.zip>
## Exit: 0 every step held, 1 a step was refused, 2 bad arguments.

## `params::R15_FIXES`: the fixes that are on in every world, saved ones too, and so move an old project's ground at its next
## regenerate. One missing here turns the gate's `plain_again` leg red.
const R15_FIXES := ["gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover",
	"gen.rebound_lifts_beds", "gen.collapse_below_sea", "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice"]

## The world: seed, width in km, grid. Small enough to generate in a second or two, large enough for some forty towns.
const SEED := 24601
const KM := 800.0
const GW := 256
const GH := 164

## Refused steps so far; the exit code is 1 when it is not zero.
var _fails := 0
## `regenerate_unfitted()` rows by run name.
var _rows := {}

## One checked step: prints `OK` or `FAIL:` and counts the failure.
func _step(what: String, ok: bool, got: Variant = null) -> bool:
	print("  OK " if ok else "  FAIL: ", what, "" if ok or got == null else " (%s)" % str(got))
	if not ok:
		_fails += 1
	return ok

## The value after `flag` in the user arguments, or `""` when absent.
func _arg(args: PackedStringArray, flag: String) -> String:
	var i := args.find(flag)
	return args[i + 1] if i >= 0 and i + 1 < args.size() else ""

## Runs every leg and quits with the count of refused steps as 0 or 1.
func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out := _arg(args, "--out")
	var vault := _arg(args, "--vault")
	var pack := _arg(args, "--pack")
	var old := _arg(args, "--old")
	if out == "" or vault == "" or pack == "" or old == "":
		print("usage: -- --out <dir> --vault <dir> --pack <reference_pack.zip> --old <populated.ctl>")
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	DirAccess.make_dir_recursive_absolute(vault)
	var g := WorldGen.new()
	_build(g, vault, pack)
	_save(g, out.path_join("before.ctl"))
	_regenerate(g, "again", out)
	_regenerate(g, "twice", out)
	_refusals(g)

	var future := out.path_join("again_future.ctl")
	DirAccess.copy_absolute(out.path_join("again.ctl"), future)
	var zip := ZIPPacker.new()
	zip.open(future, ZIPPacker.APPEND_ADDINZIP)
	zip.start_file("future/thing.bin")
	zip.write_file("written by a newer build".to_utf8_buffer())
	zip.close_file()
	zip.close()
	var r := WorldGen.new()
	var re: Dictionary = r.project_open(future)
	_step("reopen again.ctl", bool(re.get("ok", false)))
	_step("a town frozen by today's rules gives no warning on open", not _warns_of_towns(re), re.get("warnings", []))
	_regenerate(r, "reopened", out)

	# Another climate moves the water, the suitability and so the places; then the dial goes back.
	var lat := float(g.get_params()["climate.lat_n"])
	g.set_params({"climate.lat_n": lat + 12.0})
	_regenerate(g, "away", out)
	g.set_params({"climate.lat_n": lat})
	_regenerate(g, "back", out)
	var b := WorldGen.new()
	_step("open away.ctl", bool(b.project_open(out.path_join("away.ctl")).get("ok", false)))
	b.set_params({"climate.lat_n": lat})
	_regenerate(b, "back_reopened", out)
	for w: WorldGen in [g, r, b]:
		_step("the typed world name is kept", w.get_world_name() == "Eldra", w.get_world_name())

	var pop: Dictionary = g.civ_populate_keep()
	_step("civ_populate_keep", bool(pop.get("ok", false)) and int(pop["settlements"]) == g.get_settlements().size(), pop)
	_rows["populated"] = g.regenerate_unfitted()
	_save(g, out.path_join("populated.ctl"))

	var o := WorldGen.new()
	var opened: Dictionary = o.project_open(old)
	_step("open the old fixture", bool(opened.get("ok", false)), opened.get("error", ""))
	# Its town was frozen by rules version 30. From version 31 on the warning is true, so what is asked is that it is there
	# exactly then (until 2026-12-27 this step asked for no warning, and went red with the next rules version).
	var older := _town_rules(old) != _town_rules(future)
	_step("the old fixture's frozen town is called older exactly when it is", _town_rules(old) == 30 and _warns_of_towns(opened) == older, opened.get("warnings", []))
	# A year nobody recorded, so that no year's claims are held and only the cursor itself can carry it across.
	o.civ_goto_year(40)
	_save(o, out.path_join("old_before.ctl"))
	_regenerate(o, "old_again", out)
	# The same without the R1.5 fixes: the ground is then the one the fixture was saved on, so every place must fit.
	var p := WorldGen.new()
	_step("open the old fixture again", bool(p.project_open(old).get("ok", false)))
	var off := {}
	for k in R15_FIXES:
		off[k] = false
	p.set_params(off)
	_step("its ground's fixes are off", R15_FIXES.all(func(k: String) -> bool: return p.get_params()[k] == false))
	p.civ_goto_year(40)
	_save(p, out.path_join("plain_before.ctl"))
	_regenerate(p, "plain_again", out)
	for leg in ["presub", "legacy"]:
		var e := WorldGen.new()
		_step("open the %s fixture" % leg, bool(e.project_open(_arg(args, "--" + leg)).get("ok", false)))
		_save(e, out.path_join(leg + "_before.ctl"))
		_regenerate(e, leg + "_again", out)

	var f := FileAccess.open(out.path_join("rows.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(_rows, "  "))
	f.close()
	print("regenkeep probe: ", "PASS" if _fails == 0 else "%d FAILURE(S)" % _fails)
	quit(1 if _fails > 0 else 0)

## Whether an open's report says that a frozen town was drawn by older rules.
func _warns_of_towns(opened: Dictionary) -> bool:
	return Array(opened.get("warnings", [])).any(func(w: Variant) -> bool: return String(w).contains("frozen town"))

## The rules version the first frozen town of the project at `path` was laid out by; -1 when there is none to read.
func _town_rules(path: String) -> int:
	var z := ZIPReader.new()
	if z.open(path) != OK:
		return -1
	var doc: Variant = JSON.parse_string(z.read_file("entities/town_layouts.json").get_string_from_utf8())
	z.close()
	var towns: Array = doc.get("towns", []) if doc is Dictionary else []
	return int(towns[0]["recipe"]["rules_version"]) if not towns.is_empty() else -1

## Saves the way the shell's Save does: the engine-built caller documents beside the engine's own.
func _save(g: WorldGen, path: String) -> void:
	var s: Dictionary = g.project_save_with_documents(path, g.project_engine_built_documents())
	_step("save " + path.get_file(), bool(s.get("ok", false)), s)

## One keeping regenerate of `g` at its own seed and size, its report, the checks no archive shows, and its save.
func _regenerate(g: WorldGen, name: String, out: String) -> void:
	var size := Vector2i(g.get_width(), g.get_height())
	var plan: Dictionary = g.regenerate_plan(g.get_seed(), g.get_map_width_km(), size.x, size.y)
	_step(name + ": the plan says it keeps", bool(plan["ok"]), plan)
	var t := Time.get_ticks_msec()
	var ok := false
	if name != "again":
		# On a worker thread, as the shell generates: a Godot value built there panics, and only this shows it. The first
		# run stays on the main thread, so the gate also holds the two to one result.
		var worker := Thread.new()
		worker.start(g.regenerate_sized.bind(g.get_seed(), g.get_map_width_km(), size.x, size.y))
		ok = worker.wait_to_finish() == true
	else:
		ok = g.regenerate_sized(g.get_seed(), g.get_map_width_km(), size.x, size.y)
	_step(name + ": regenerate_sized", ok)
	print("    ", name, " took ", Time.get_ticks_msec() - t, " ms; kept ", g.regenerate_kept())
	_step(name + ": nothing to undo", not g.can_undo() and not g.redo_available() and not g.ns_can_undo_rename())
	_rows[name] = g.regenerate_unfitted()
	for row in _rows[name]:
		print("    unfitted: ", row)
	_save(g, out.path_join(name + ".ctl"))

## Another seed, size or width is refused and changes nothing; the plan gives the reason.
func _refusals(g: WorldGen) -> void:
	var before := str(g.get_settlements())
	for a in [[SEED + 1, KM, GW, GH], [SEED, KM, GW + 1, GH], [SEED, KM + 1.0, GW, GH]]:
		var plan: Dictionary = g.regenerate_plan(a[0], a[1], a[2], a[3])
		_step("refused: %s" % str(a), not g.regenerate_sized(a[0], a[1], a[2], a[3]) and not plan["ok"] and String(plan["reason"]) != "", plan)
	_step("a refusal leaves the world alone", before == str(g.get_settlements()) and g.poi_list().size() == 2)

## A land cell near `(x, y)`, away from every settlement, for a hand-placed town.
func _free_land(g: WorldGen, x: int, y: int) -> Vector2i:
	for r in range(6, 60):
		for a in range(0, 360, 15):
			var c := Vector2i(x + int(r * cos(deg_to_rad(a))), y + int(r * sin(deg_to_rad(a))))
			if c.x < 4 or c.y < 4 or c.x >= GW - 4 or c.y >= GH - 4:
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
func _build(g: WorldGen, vault: String, pack: String) -> void:
	g.set_params({"tect.plates": 9})
	if not _step("generate_sized", g.generate_sized(SEED, KM, GW, GH)):
		return
	var towns: Array = g.get_settlements()
	if not _step("the world has at least ten settlements", towns.size() >= 10, towns.size()):
		return
	_step("the world is renamed", bool(g.set_world_name("Eldra").get("ok", false)))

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
