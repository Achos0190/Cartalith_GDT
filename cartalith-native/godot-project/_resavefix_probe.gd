extends SceneTree

## **The G0-d populated-project fixture builder and the app-level re-save arm** (refactor R2-0, `REFACTOR_PLAN.md`
## §3.1 G0-d; GT-save in §2).
##
## Three modes. **Other-device mode** (`--elsewhere <archive>`, on a save of build mode; `rr_gates.py populated` runs it
## after the build): `_elsewhere` and `_library_edits`. **Gate mode** (no `--build`, how GT-save runs it): only step 4, for each
## `--resave <archive> <name>` given -- the committed fixtures. **Build mode** (`--build`): steps 1-6. The committed populated fixture was made by
## it once, before `_more_kinds` and steps 5-6 existed, and is not made again; `rr_gates.py populated` runs build mode
## on two libraries and compares what they write. Through the engine's own `#[func]`s only (no shell, no dialog, no
## `EngineBridge`):
##   1. generates seed 24601 at 96x64 cells / 640 km (the `_savereopen_probe.gd` world: small, so the committed
##      fixture stays small) and its civilisation;
##   2. puts every kind of user-made data `REFACTOR_PLAN.md` §4.5 lists into it, each through the call the shell's own
##      tool makes: a committed Lake sculpt stamp forced into the water (`apply_force_lake`), a frozen town, a placed
##      icon (from the committed reference asset pack), a label, a pin of a legacy kind, a custom pin with its own
##      picture, a planned route saved as a journey, a colour paint mark, a vault link to a settlement, a vault
##      timeline imported onto the map (its events), a user timeline start/end, and one uncommitted sculpt stamp;
##   3. saves it the way the shell's Save does (`project_save_with_documents` with `project_engine_built_documents()`
##      plus one shell-owned slot) to `<out>/populated.ctl` -- an EXPLICIT path under the scratch root, never the save
##      dialog (`MISTAKES.md` "Let a drive or probe press Save": scratch APPDATA does not make the dialog scratch);
##   4. opens that file (build mode), and each `--resave <path> <name>` archive, in a FRESH `WorldGen` with `project_open` and saves
##      it again (`_app_resave`) to `<out>/populated_resaved.ctl` / `<out>/<name>_resaved.ctl`. Those files are the
##      app-level re-saves `tests/resave_gate.rs`'s ignored arm compares member by member (`RESAVE_APP_OUT`), the one
##      route a `tests/` binary cannot run itself (the save code is `#[func]`s on `WorldGen`, in a cdylib);
##   5. opens the populated save again and runs a Generate that keeps the user's data (`regenerate_sized`, the same
##      seed and size), saves to `<out>/populated_regen.ctl` and re-saves that;
##   6. the older-land question's answer, in a world of its own: a town rule left off, saved, opened, answered with
##      that box left unticked, saved (`<out>/rules.ctl`) and re-saved.
## Step 2 also makes (`_more_kinds`): a hand-placed, a renamed and a deleted settlement, a faction's name and colour, a
## custom religion a faction holds, a belief run, a conflict, a drawn road, a naming style, a landmark's name, a locked
## hidden colour paint layer, a hidden label, a label style, committed biome and territory paint and a draft stroke, a
## recorded year, a map snapshot in the vault, a selected region, a custom travel animal, a library slot with a picture,
## a member of another build's (step 3), and stand-ins for the
## shell's own documents (bookmarks, settlement types, map style, overlay adjustment, assistant conversation). A
## stand-in shows the engine carries the text; it says nothing about the shell's reading of it.
##
## Why a builder and not hand-written JSON: an archive whose documents were typed by hand would carry this test's
## idea of each schema, not the app's; this one carries exactly what the app writes (`MISTAKES.md`: an empty or
## invented fixture proves nothing about the installed base).
##
## It must never: press Save in the shell, write outside `--out`/`--vault`, read the owner's settings (run it under a
## scratch APPDATA), or count a step as done that the engine refused -- every refusal prints `FAIL:` and the exit
## code is 1.
##
## Run (headless is right: no pixel is read):
##   Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _resavefix_probe.gd -- \
##       --out <scratch dir> [--resave <archive> <name>]... \
##       [--build --vault <empty scratch dir> --pack <abs path to cartalith-assets/tests/fixtures/reference_pack.zip>
##        --old <abs path to cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip>]
##       [--elsewhere <populated.ctl of build mode>]
## Exit: 0 every step held, 1 a step was refused, 2 bad arguments.

## Refused steps so far (each printed as `FAIL:`); the exit code is 1 when it is not zero.
var _fails := 0
## The scratch directory standing for the device's asset library store (under `--vault`'s parent, never `user://`).
var _store := ""

## One checked step: prints `OK <what>` or `FAIL: <what> (<got>)` and counts the failure.
func _step(what: String, ok: bool, got: Variant = null) -> bool:
	if ok:
		print("  OK ", what)
	else:
		print("  FAIL: ", what, "" if got == null else " (%s)" % str(got))
		_fails += 1
	return ok

## The value after `flag` in the user arguments, or `""` when absent.
func _arg(args: PackedStringArray, flag: String) -> String:
	var i := args.find(flag)
	return args[i + 1] if i >= 0 and i + 1 < args.size() else ""

## Reads the arguments, runs build mode when `--build` is given, then re-saves every `--resave` archive the shell's way,
## and quits with 0 (every step held), 1 (a step was refused) or 2 (bad arguments). Writes only under `--out`/`--vault`.
func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var out := _arg(args, "--out")
	var vault := _arg(args, "--vault")
	var pack := _arg(args, "--pack")
	var old := _arg(args, "--old")
	var build := args.has("--build")
	if out == "" or (build and (vault == "" or pack == "" or old == "")):
		print("usage: -- --out <dir> [--resave <archive> <name>]... [--build --vault <dir> --pack <reference_pack.zip> --old <older project.zip>]")
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	_store = vault.path_join("asset_library_store")
	if build:
		DirAccess.make_dir_recursive_absolute(vault)
		_build(out, vault, pack, old)
	if args.has("--elsewhere"):
		_elsewhere(_arg(args, "--elsewhere"), out)
		_library_edits(_arg(args, "--elsewhere"), out)
	# --- The app-level re-saves: each archive opened in a fresh engine and saved again the way the shell would.
	var i := 0
	while i < args.size():
		if args[i] == "--resave" and i + 2 < args.size():
			_app_resave(args[i + 1], out.path_join(args[i + 2] + "_resaved.ctl"))
			i += 2
		i += 1
	print("resavefix probe: ", "PASS" if _fails == 0 else "%d FAILURE(S)" % _fails)
	quit(1 if _fails > 0 else 0)

## Build mode, steps 1-3 and step 4 for the new file: the populated world, saved to `<out>/populated.ctl` and re-saved
## to `<out>/populated_resaved.ctl`. Every refused step is a `FAIL:` line; stops early only when there is no world.
func _build(out: String, vault: String, pack: String, old: String) -> void:
	var g: WorldGen = WorldGen.new()
	g.set_params({"tect.plates": 9})
	# The world's naming default stands before the world is made: set afterwards, the next Generate names every faction
	# not edited by hand by it (`regen_bridge.rs` `seeded_roster`), and step 5 would differ by that alone.
	var cultures: PackedStringArray = g.civ_culture_vocabulary()
	_step("ns_set_world_default", not cultures.is_empty() and g.ns_set_world_default(cultures[cultures.size() - 1]), cultures.size())
	_step("generate_sized(24601, 640 km, 96x64)", g.generate_sized(24601, 640.0, 96, 64))
	g.recompute_civilisation()
	var towns: Array = g.get_settlements()
	if not _step("the world has at least two settlements", towns.size() >= 2, towns.size()):
		return

	# --- Sculpt: a committed Lake stamp, then forced into the drawn water (Ruling BO). Done first, because a commit
	# re-runs hydrology; the civ layer is recomputed after it so every later mark binds to the final settlements.
	var land := Vector2(float(towns[0]["x"]) + 3.0, float(towns[0]["y"]) + 3.0)
	_step("sculpt_set_feature(lake)", g.sculpt_set_feature("lake"))
	_step("sculpt_begin_stroke", g.sculpt_begin_stroke())
	g.sculpt_add_point(land.x, land.y)
	_step("sculpt_end_stroke laid a stamp", g.sculpt_end_stroke() >= 0)
	var com: Dictionary = g.sculpt_commit("G0-d fixture lake")
	_step("sculpt_commit", bool(com.get("ok", true)), com)
	var fl: Dictionary = g.apply_force_lake()
	_step("apply_force_lake", bool(fl.get("ok", false)), fl)
	g.recompute_civilisation()
	towns = g.get_settlements()

	# --- Frozen town (Ruling GZ): the first settlement the engine can lay out.
	var frozen := false
	for i in range(towns.size()):
		if g.town_freeze(i):
			frozen = true
			break
	_step("town_freeze froze one town", frozen and g.town_frozen_count() >= 1, g.town_frozen_count())

	# --- Icon: needs a loaded pack (`icon_arm`'s own gate); the committed reference pack.
	_step("load_asset_pack(reference_pack.zip)", g.load_asset_pack(pack))
	_step("icon_arm(feature, 0)", g.icon_arm("feature", 0, 1.0, 0.0, 0.0))
	_step("icon_place", g.icon_place(float(towns[1]["x"]) + 2.0, float(towns[1]["y"]) - 2.0) >= 0)

	# --- Label.
	_step("label_create", g.label_create(float(towns[0]["x"]), float(towns[0]["y"]) - 4.0, "Fixture Reach") >= 0)

	# --- POI (a legacy kind) and a custom pin with its own picture (Ruling FP).
	_step("poi_add(ruin)", g.poi_add(float(towns[1]["x"]) - 2.0, float(towns[1]["y"]) + 1.0, "ruin", "Old Watch") >= 0)
	var img := Image.create(8, 8, false, Image.FORMAT_RGBA8)
	img.fill(Color(0.8, 0.2, 0.1, 1.0))
	var pin_id := "custom-g0d_pin-0a1b2c3d"
	_step("poi_register_custom_pin", g.poi_register_custom_pin(pin_id, "G0-d pin", "#cc3311", img.save_png_to_buffer()))
	_step("poi_add(custom pin)", g.poi_add(float(towns[0]["x"]) - 3.0, float(towns[0]["y"]) + 2.0, pin_id, "Shrine") >= 0)

	# --- Journey: a planned land route between the first two settlements, saved as a journey (SP-1).
	_step("route_begin(land)", g.route_begin("land"))
	g.route_append_stop(float(towns[0]["x"]), float(towns[0]["y"]))
	g.route_append_stop(float(towns[1]["x"]), float(towns[1]["y"]))
	g.route_commit()
	var routes: int = g.route_count()
	_step("route_commit made a route", routes >= 1, routes)
	_step("journey_save", routes >= 1 and g.journey_save("Fixture road", "", routes - 1, 100) >= 0)

	# --- Colour paint (Ruling CN): one flat stroke in map kilometres.
	var mark := {"shape": {"kind": "line", "points_km": [[100.0, 100.0], [180.0, 140.0]], "radius_km": 6.0},
		"rgb": [200, 120, 40], "opacity": 0.8, "hardness": 0.5, "blend": "colour", "land_only": true}
	var cp: Dictionary = g.colour_paint_add_mark(JSON.stringify(mark))
	_step("colour_paint_add_mark", bool(cp.get("ok", false)), cp)

	# --- Vault: a link to a settlement, and a timeline imported onto the map (its events and its decision row).
	var note := FileAccess.open(vault.path_join("Fixture history.md"), FileAccess.WRITE)
	note.store_string("# Fixture history\n\n```chronos\n* [120] The road is opened\n- [130~140] The long winter\n```\n")
	note.close()
	var con: Dictionary = g.vault_connect(vault, "G0-d scratch vault")
	_step("vault_connect", bool(con.get("ok", false)), con)
	var att: Dictionary = g.vault_attach("settlement", int(towns[0]["tid"]), "Place", "Fixture history.md", "")
	_step("vault_attach", bool(att.get("ok", false)), att)
	var imp: Dictionary = g.timeline_decide("Fixture history.md", "chronos", 0, "import", "world", 0, 0)
	_step("timeline_decide(import)", bool(imp.get("ok", false)), imp)
	g.tl_override_set(true, 90, true, 200)

	_more_kinds(g, towns)

	# --- One more sculpt stamp left as a draft, so `drafts/sculpt.json` carries an uncommitted stamp too.
	_step("sculpt_set_feature(lake) again", g.sculpt_set_feature("lake"))
	g.sculpt_begin_stroke()
	g.sculpt_add_point(float(towns[1]["x"]) + 4.0, float(towns[1]["y"]) + 4.0)
	_step("a draft stamp", g.sculpt_end_stroke() >= 0)

	# The shell's Save (`DccApp._project_documents`): the engine-built caller slots (paint, sculpt draft, asset and
	# travel libraries) plus the shell's own; `annotations/measurements.json` stands in for the shell's, as in
	# `_savereopen_probe.gd`.
	var docs: Dictionary = g.project_engine_built_documents()
	docs["annotations/measurements.json"] = JSON.stringify({"measurements": [{"mode": "distance", "unit": "km",
		"value": 120.25, "points": [[10.5, 4.0], [88.0, 12.25]]}]})
	for slot in SHELL_DOCUMENTS:
		docs[slot] = JSON.stringify(SHELL_DOCUMENTS[slot])
	var path := out.path_join("populated.ctl")
	var saved: Dictionary = g.project_save_with_documents(path, docs)
	_step("project_save_with_documents -> " + path, bool(saved.get("ok", false)), saved)
	_add_foreign(path, out.path_join("with_foreign.ctl"))

	_app_resave(path, out.path_join("populated_resaved.ctl"))
	# Every kind is in the file: a kind the engine took and did not write would make the comparisons above say nothing.
	var zip := ZIPReader.new()
	_step("the saved archive opens", zip.open(path) == OK)
	var members := zip.get_files()
	zip.close()
	var missing: Array = WANTED_MEMBERS.filter(func(m): return not members.has(m))
	_step("every kind of user data has its member", missing.is_empty(), missing)
	var zip2 := ZIPReader.new()
	zip2.open(path)
	_step("the foreign member is carried", zip2.read_file("extensions/fixture.txt").get_string_from_utf8() == "Fixture foreign")
	# The painted borders have no member of their own: they are a list inside the settlements document.
	_step("the painted borders are in the save", zip2.read_file("entities/settlements.json").get_string_from_utf8().contains("claim_paint"))
	zip2.close()
	var unseen := _unseen(path)
	_step("every mark the user's data carries is in a document", unseen.is_empty(), unseen)
	_regenerate(path, out)
	_old_rules(old, out)

## A member this build does not model, as another build's save would carry (`SAVEFILE_COMPAT.md` §6.2): appended to a
## copy of the save, which is then opened and saved over `path`, so that the populated file itself holds it where the
## app writes such a member. `tmp` is left beside it.
func _add_foreign(path: String, tmp: String) -> void:
	_step("copy the save", DirAccess.copy_absolute(path, tmp) == OK)
	var pack := ZIPPacker.new()
	_step("append a foreign member", pack.open(tmp, ZIPPacker.APPEND_ADDINZIP) == OK and pack.start_file("extensions/fixture.txt") == OK
		and pack.write_file("Fixture foreign".to_utf8_buffer()) == OK)
	pack.close_file()
	pack.close()
	_app_resave(tmp, path)

## The documents the shell writes itself, standing in for it: the engine carries their text unread.
const SHELL_DOCUMENTS := {
	"annotations/bookmarks.json": {"bookmarks": [{"kind": "settlement", "id": 1}]},
	"library/settlement_types.json": {"types": [{"key": "fixture", "label": "Fixture type"}]},
	"appearance_style.json": {"fixture_style": 1},
	"appearance_overlay_adjust.json": {"fixture_overlay": 0.5},
	"assistant/conversation.json": {"messages": [{"role": "user", "text": "Fixture question"}]},
}

## The members a populated save must hold: every document slot of `cartalith_io::DOCUMENT_SLOTS` that a session can
## fill, except `annotations/measurements.json` and the other stand-ins above, which are listed with them.
const WANTED_MEMBERS := [
	"entities/settlements.json", "entities/factions.json", "entities/ways.json", "entities/provinces.json",
	"entities/continents.json", "entities/journeys.json", "entities/landmarks.json", "entities/conflicts.json",
	"entities/religions.json", "entities/belief.json", "entities/name_styles.json", "entities/town_layouts.json",
	"history/timeline.json", "history/events.json", "annotations/labels.json", "annotations/icons.json",
	"annotations/pois.json", "annotations/regions.json", "annotations/measurements.json", "annotations/bookmarks.json",
	"library/assets.json", "library/travel.json", "library/settlement_types.json", "drafts/paint.json",
	"drafts/sculpt.json", "appearance.json", "appearance_style.json", "appearance_overlay_adjust.json",
	"appearance_paint.json", "vault.json", "assistant/conversation.json",
]

## A text each kind carries, so a member written without the user's item (a label style, a hidden layer's name) is not
## taken for the item: present in some JSON member of the save.
const MARKS := [
	"Fixture Bay", "Fixture Steading", "Fixture League", "Fixture rite", "Fixture war", "Fixture Stone",
	"Fixture layer", "Fixture beast", "Fixture slot", "Fixture pack", "Fixture Reach", "Old Watch", "Shrine",
	"Fixture road", "#3366aa", "Fixture type", "Fixture question", "G0-d pin", "Fixture history", "Fixture maps",
]

## The `MARKS` that no `.json` member of the archive at `path` holds. Rasters are not read (`ZIPReader` has no Zstd).
func _unseen(path: String) -> Array:
	var zip := ZIPReader.new()
	if zip.open(path) != OK:
		return MARKS
	var text := ""
	for member in zip.get_files():
		if member.ends_with(".json"):
			text += zip.read_file(member).get_string_from_utf8()
	zip.close()
	return MARKS.filter(func(m): return not text.contains(m))

## Step 2's kinds beyond the fixture's first set (the module doc lists them), each through the call the shell's tool
## makes and each counted as a step: a refusal is a `FAIL:` line, never a kind silently absent.
func _more_kinds(g: WorldGen, towns: Array) -> void:
	var at := Vector2(float(towns[0]["x"]), float(towns[0]["y"]))
	# The engine refuses water (and a spot beside a settlement only selects that one), so land cells away from every
	# settlement are tried until one is taken.
	var placed := -1
	var before: int = g.get_settlements().size()
	for y in range(8, 56, 3):
		for x in range(8, 88, 3):
			if placed < 0 and String(g.sample_cell(x, y).get("water", "")) == "land":
				var i: int = g.civ_drop_settlement(x, y, "village", 1, "Fixture Steading", false)
				if i >= 0 and g.get_settlements().size() > before:
					placed = i
	_step("civ_drop_settlement (hand placed)", placed >= 0, placed)
	_step("civ_edit_settlement (renamed)", g.civ_edit_settlement(1, {"name": "Fixture Bay", "population": 4321}))
	_step("civ_delete_settlement", g.civ_delete_settlement(towns.size() - 1))
	_step("civ_set_faction_field(name)", g.civ_set_faction_field(1, "name", "Fixture League"))
	_step("civ_set_faction_color", g.civ_set_faction_color(1, 12, 200, 90))
	var faiths: Array = g.civ_religion_vocabulary()
	var rite: Dictionary = g.civ_add_religion("Fixture rite", String(faiths[0]["key"]), 90, 40, 160, "A note.")
	_step("civ_add_religion", bool(rite.get("ok", false)), rite)
	_step("a faction holds the custom religion", g.civ_set_faction_field(1, "religion", String(rite.get("key", ""))))
	var belief: Dictionary = g.civ_belief_run(50)
	_step("civ_belief_run(50)", int(belief.get("years", 0)) == 50, belief)
	var war: Dictionary = g.conflict_add({"name": "Fixture war", "kind": "siege", "start_year": 1, "sides": [1, 2],
		"points": PackedVector2Array([at])})
	_step("conflict_add", bool(war.get("ok", false)), war)
	_step("way_begin(track)", g.way_begin("track"))
	g.way_append_point(at.x, at.y)
	g.way_append_point(at.x + 9.0, at.y + 2.0)
	_step("way_commit (a drawn road)", g.way_commit() >= 0)
	_step("ns_assign_faction (a faction's own culture)", g.ns_assign_faction(2, g.civ_culture_vocabulary()[0]))
	_step("landmark_run", g.landmark_run())
	var marks: Array = g.landmark_names()
	if _step("the world has a landmark to name", not marks.is_empty()):
		g.landmark_set_user_name(String(marks[0]["key"]), "Fixture Stone")
		_step("landmark_set_user_name", String(g.landmark_names()[0]["name"]) == "Fixture Stone")
	var layer: Dictionary = g.colour_paint_layer_add("Fixture layer")
	_step("colour_paint_layer_add", bool(layer.get("ok", false)), layer)
	var top: int = g.colour_paint_layers().size() - 1
	var mark := {"shape": {"kind": "line", "points_km": [[300.0, 100.0], [340.0, 130.0]], "radius_km": 9.0},
		"rgb": [20, 90, 220], "opacity": 0.4, "hardness": 1.0, "blend": "multiply", "land_only": false}
	var on_layer: Dictionary = g.colour_paint_add_mark_to(top, JSON.stringify(mark))
	_step("colour_paint_add_mark_to (the new layer)", bool(on_layer.get("ok", false)), on_layer)
	_step("the layer is hidden", bool(g.colour_paint_layer_set_visible(top, false).get("ok", false)))
	_step("the layer is locked", bool(g.colour_paint_layer_set_locked(top, true).get("ok", false)))
	var rows: Dictionary = g.label_manager_rows()
	var keys: PackedStringArray = rows.get("keys", PackedStringArray())
	_step("label_manager_hide", not keys.is_empty() and g.label_manager_hide(PackedStringArray([keys[0]]), true) != null, keys.size())
	_step("label_style_set", bool(g.label_style_set("global", "color", "#3366aa").get("ok", false)))
	g.paint_set_layer("biome")
	g.paint_set_brush(3, 3.0, 1.0, 0.0, false, true)
	# Paint takes land only, and the Lake stamp above may have drowned the ground round the first town.
	var dry := Vector2(-1, -1)
	for d in range(5, 30):
		if String(g.sample_cell(int(at.x) - d, int(at.y)).get("water", "")) == "land":
			dry = Vector2(at.x - d, at.y)
			break
	_step("a land cell to paint", dry.x >= 0)
	g.paint_stroke_at(dry.x, dry.y)
	g.paint_commit()  # the save holds committed paint only (`paint_bridge.rs`)
	g.civ_add_year(100)
	# Painted after the year: showing a year drops the hand-painted borders (Ruling AT).
	# For a faction that does not hold the town: its own faction's paint would change no claim.
	_step("civ_territory_paint_at", g.civ_territory_paint_at(at.x, at.y, int(towns[0]["faction"]) % int(g.civ_faction_count()) + 1, 4.0, false))
	_step("civ_territory_commit", g.civ_territory_commit())
	var shot: Dictionary = g.vault_snapshot("settlement", int(towns[0]["tid"]), "immediate", "Fixture maps", 64)
	_step("vault_snapshot", bool(shot.get("ok", false)), shot)
	g.region_set(20.0, 20.0, 30.0, 10.0)
	var beast: Dictionary = g.tl_add_blank("animal", "Fixture beast")
	_step("tl_add_blank(animal)", bool(beast.get("ok", false)), beast)
	# The device's library store, as the shell opens it at start: the save carries a slot's picture only when the world
	# uses it (Ruling GW), so a later session finds this one's picture here and not in the file.
	var store: Dictionary = g.as_store_open(_store, "")
	_step("as_store_open(scratch store)", bool(store.get("ok", false)), store)
	var slot: Dictionary = g.as_add_custom_slot("Fixture slot", "")
	_step("as_add_custom_slot", bool(slot.get("ok", false)), slot)
	_step("as_set_pack_info", g.as_set_pack_info("Fixture pack", "Fixture author", "CC-BY"))
	var pic := Image.create(16, 16, false, Image.FORMAT_RGBA8)
	pic.fill(Color(0.1, 0.6, 0.3, 1.0))
	var item: Dictionary = g.as_import_item(String(slot.get("uid", "")), "fixture.png", pic.save_png_to_buffer())
	_step("as_import_item", bool(item.get("ok", false)), item)
	var synced: Dictionary = g.as_store_sync(10000)
	_step("as_store_sync", bool(synced.get("ok", false)), synced)

## Step 5: the saved project opened in a fresh engine, a Generate that keeps the user's data, and the save after it.
func _regenerate(src: String, out: String) -> void:
	var g: WorldGen = WorldGen.new()
	var opened: Dictionary = g.project_open(src)
	if not _step("project_open before the Generate", bool(opened.get("ok", false))):
		return
	# The two libraries are the shell's to restore (`app.gd` `_restore_project_documents`), so it is done here as there.
	var carried: Dictionary = opened.get("documents", {})
	_step("the travel library restores", bool(g.travel_library_restore_document(String(carried.get("library/travel.json", ""))).get("ok", false)))
	_step("the device store opens", bool(g.as_store_open(_store, "").get("ok", false)))
	var lib: Dictionary = g.asset_library_restore_document(String(carried.get("library/assets.json", "")))
	_step("the asset library restores", bool(lib.get("ok", false)), lib)
	var plan: Dictionary = g.regenerate_plan(24601, 640.0, 96, 64)
	_step("a Generate would keep the data", bool(plan.get("ok", false)) and not (plan.get("kept", []) as Array).is_empty(), plan)
	_step("regenerate_sized (same seed and size)", g.regenerate_sized(24601, 640.0, 96, 64))
	print("    unfitted after the Generate: ", g.regenerate_unfitted())
	var docs: Dictionary = g.project_engine_built_documents()
	# The shell hands its own documents back after a Generate; the engine holds none of them.
	docs["annotations/measurements.json"] = JSON.stringify({"measurements": [{"mode": "distance", "unit": "km",
		"value": 120.25, "points": [[10.5, 4.0], [88.0, 12.25]]}]})
	for slot in SHELL_DOCUMENTS:
		docs[slot] = JSON.stringify(SHELL_DOCUMENTS[slot])
	var path := out.path_join("populated_regen.ctl")
	var saved: Dictionary = g.project_save_with_documents(path, docs)
	_step("save after the Generate", bool(saved.get("ok", false)), saved)
	_app_resave(path, out.path_join("populated_regen_resaved.ctl"))

## Step 6: the answer to the older-land question, which only a project saved before a rule existed has: `old` is such a
## committed archive (`cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip`). This session cannot make
## one, since a rule it switches off itself counts as the user's own choice and is never asked.
func _old_rules(old: String, out: String) -> void:
	var g2: WorldGen = WorldGen.new()
	_step("project_open(the older project)", bool(g2.project_open(old).get("ok", false)))
	var path := out.path_join("rules.ctl")
	var boxes: Array = g2.rules_question()
	if not _step("the open project is asked about its rule", not boxes.is_empty(), boxes):
		return
	g2.rules_answer(PackedStringArray([String(boxes[0]["id"])]))
	var docs: Dictionary = g2.project_engine_built_documents()
	_step("save with the answer", bool(g2.project_save_with_documents(path, docs).get("ok", false)))
	var zip := ZIPReader.new()
	zip.open(path)
	var params: Dictionary = JSON.parse_string(zip.read_file("params.json").get_string_from_utf8())
	zip.close()
	var own: Dictionary = params.get("cartalith", {})
	_step("the answer is in the save", own.has("rules_left_old") or own.has("rules_set_by_hand"), own.keys())
	_app_resave(path, out.path_join("rules_resaved.ctl"))

## Opens `src` in `g` as the shell does (`app.gd` `_restore_project_documents`), the asset library's record included.
## Returns that restore's answer.
func _shell_open(g: WorldGen, src: String) -> Dictionary:
	var opened: Dictionary = g.project_open(src)
	_step("project_open(%s) on the other device" % src.get_file(), bool(opened.get("ok", false)), opened.get("error", ""))
	return g.asset_library_restore_document(String((opened.get("documents", {}) as Dictionary).get("library/assets.json", "")))

## Saves `g` to `dst` with the engine-built documents under `extra`, and returns the bytes of the members of the new file
## that are asked for, empty for one it does not hold.
func _save_and_read(g: WorldGen, dst: String, members: Array, extra: Dictionary = {}) -> Array:
	var docs: Dictionary = g.project_engine_built_documents()
	docs.merge(extra, true)
	var saved: Dictionary = g.project_save_with_documents(dst, docs)
	_step("save " + dst.get_file(), bool(saved.get("ok", false)), saved)
	var zip := ZIPReader.new()
	zip.open(dst)
	var out: Array = members.map(func(m): return zip.read_file(m) if zip.file_exists(m) else PackedByteArray())
	zip.close()
	return out

## The populated project `src` on a device whose library holds none of its pictures (no store is opened here): what the
## project says of its library, and the pictures it carries, are in every save after the open, a Generate that keeps the
## user's data included, and in no save of another world. Until 2026-12-30 the first save dropped the record.
func _elsewhere(src: String, out: String) -> void:
	const RECORD := "library/assets.json"
	const ART := "library/art/0123456789abcdef-1x1.png"
	const FOREIGN := "extensions/fixture.txt"
	var zip := ZIPReader.new()
	_step("the populated save opens", zip.open(src) == OK)
	var record: PackedByteArray = zip.read_file(RECORD)
	zip.close()
	_step("it holds the slot, its picture's record and the pack", ["Fixture slot", "fixture.png", "Fixture pack"].all(
		func(t): return record.get_string_from_utf8().contains(t)))

	var g: WorldGen = WorldGen.new()
	var restored := _shell_open(g, src)
	_step("the record makes its slot and brings no picture", [restored.get("created"), restored.get("items")] == [1, 0], restored)
	for name in ["elsewhere_first.ctl", "elsewhere_second.ctl"]:
		_step("the record is unchanged", _save_and_read(g, out.path_join(name), [RECORD]) == [record])
	_step("regenerate_sized keeps the data", g.regenerate_sized(24601, 640.0, 96, 64))
	_step("the record is unchanged after the Generate", _save_and_read(g, out.path_join("elsewhere_regen.ctl"), [RECORD, FOREIGN])[0] == record)

	# A record of a later version this build cannot read, and a picture filed under a key it does not hash to: neither goes
	# into the library, both stay in the project.
	var picture := "not a picture".to_utf8_buffer()
	var with_art := out.path_join("elsewhere_later.ctl")
	for text in ['{"slots":[{"fam":"custom","id":"later","set":"Default","items":[{"h":"0123456789abcdef-1x1","img":0,"name":"later.png"}]}]}', '{"version":9,"slots":{"later":[]}}']:
		_save_and_read(g, with_art, [], {RECORD: text})
		var pack := ZIPPacker.new()
		_step("append a picture", pack.open(with_art, ZIPPacker.APPEND_ADDINZIP) == OK and pack.start_file(ART) == OK and pack.write_file(picture) == OK)
		pack.close_file()
		pack.close()
		var g2: WorldGen = WorldGen.new()
		print("    the restore said: ", _shell_open(g2, with_art))
		var again := _save_and_read(g2, out.path_join("elsewhere_later_again.ctl"), [RECORD, ART])
		_step("the later record and its picture are kept", again[1] == picture and (again[0] as PackedByteArray).get_string_from_utf8().contains("later"),
			(again[0] as PackedByteArray).get_string_from_utf8())
		_step("load_save", g2.load_save(src))
		_step("its slot went with it (Ruling LC item 80)", not str(g2.as_family_slots("custom")).contains("later"), g2.as_family_slots("custom"))
		_step("a plain load holds nothing of it", _save_and_read(g2, out.path_join("elsewhere_loaded.ctl"), [RECORD, ART]) == [PackedByteArray(), PackedByteArray()])

	# Another world in the same session.
	_shell_open(g, src)
	_step("its empty slot is there to be filled", str(g.as_family_slots("custom")).contains("Fixture slot"))
	_step("New World", g.generate_sized(24602, 640.0, 96, 64))
	_step("and the library does not keep it (Ruling LC item 80)", not str(g.as_family_slots("custom")).contains("Fixture slot"), g.as_family_slots("custom"))
	_step("a new world holds nothing of the project", _save_and_read(g, out.path_join("elsewhere_new.ctl"), [RECORD, FOREIGN]) == [PackedByteArray(), PackedByteArray()])
	_shell_open(g, with_art)
	var heights := Image.create(96, 64, false, Image.FORMAT_L8)
	for y in 64:
		for x in 96:
			heights.set_pixel(x, y, Color.from_hsv(0.0, 0.0, 0.9 - Vector2(x - 48, y - 32).length() / 60.0))
	var png := out.path_join("elsewhere_heights.png")
	heights.save_png(png)
	_step("import a heightmap", g.import_heightmap(png, 5, 640.0, 96))
	_step("an imported world holds nothing of the project", _save_and_read(g, out.path_join("elsewhere_import.ctl"), [RECORD, FOREIGN, ART]) == [PackedByteArray(), PackedByteArray(), PackedByteArray()])

## A small picture that depends on `n`, so two numbers are two pictures.
func _picture(n: int) -> PackedByteArray:
	var im := Image.create(16, 16, false, Image.FORMAT_RGBA8)
	for y in 16:
		for x in 16:
			im.set_pixel(x, y, Color8((n * 37 + x * 9) % 256, (n * 91 + y * 5) % 256, n % 256, 255))
	return im.save_png_to_buffer()

## What the library record of a save of `g` says: the names of the items, by the slot's name; empty when it has no record.
func _items(g: WorldGen, dst: String) -> Dictionary:
	var out := {}
	var text: String = (_save_and_read(g, dst, ["library/assets.json"])[0] as PackedByteArray).get_string_from_utf8()
	for slot in (JSON.parse_string(text).slots if text != "" else []):
		out[slot.name] = slot.items.map(func(i): return i.name)
	return out

## What the user does to the library with a project open, and with another world open: the faults of the first independent
## check (`docs/evidence/refactor-r2-assetrec-2026-12-30/check_faults.gd` A, B and C, and its three unguarded calls). A
## picture the user brings back is the user's from then on; one that got another name or slot meanwhile stays one record.
## `src` is the populated project.
func _library_edits(src: String, out: String) -> void:
	const RECORD := "library/assets.json"
	const HILL := "icons:hill"
	const FAIL_AT := "CARTALITH_FAIL_AT" # `regen_bridge.rs` `fail_point`, debug builds
	var file := out.path_join("edits.ctl")
	var saved := out.path_join("edits_saved.ctl")
	var maker: WorldGen = WorldGen.new()
	maker.generate_sized(11, 640.0, 96, 64)
	_step("a world without a picture has no record", _items(maker, saved) == {})
	for n in [1, 2]:
		maker.as_import_item(HILL, "hill%d.png" % n, _picture(n))
	_step("the project", _items(maker, file) == {"Hill": ["hill1.png", "hill2.png"]})

	# Brought back, then changed; the same again after an open, and after a Generate that keeps the user's data.
	for case in [["delete", {"Hill": ["hill2.png"]}], ["replace", {"Hill": ["better.png", "hill2.png"]}],
			["rename", {"Hill": ["Village_01", "hill2.png"]}], ["move", {"Hill": ["hill2.png"], "Mountain": ["hill1.png"]}]]:
		var g: WorldGen = WorldGen.new()
		_shell_open(g, file)
		g.as_import_item(HILL, "hill1.png", _picture(1))
		match case[0]:
			"delete": g.as_remove_item(HILL, 0)
			"replace":
				g.as_import_item(HILL, "better.png", _picture(3))
				g.as_remove_item(HILL, 0)
			"rename": g.as_batch_rename([HILL], "Village")
			"move": g.as_move_item(HILL, 0, "icons:mountain")
		for again in ["", ", opened again"]:
			var got := _items(g, saved)
			_step("brought back, then %s%s" % [case[0], again], got == case[1], got)
			_shell_open(g, saved)
		if case[0] == "delete":
			_step("a Generate with the keep", g.regenerate_sized(11, 640.0, 96, 64) and _items(g, saved) == case[1])

	# After a Generate that failed there is no world, but there is the library, and the record hears of what is done to it.
	var h: WorldGen = WorldGen.new()
	_shell_open(h, file)
	OS.set_environment(FAIL_AT, "settle")
	var failed: bool = not h.regenerate_sized(11, 640.0, 96, 64)
	OS.unset_environment(FAIL_AT)
	h.as_import_item(HILL, "hill1.png", _picture(1))
	h.as_remove_item(HILL, 0)
	_step("a Generate that failed, a picture back and away, the next Generate", failed and h.regenerate_sized(11, 640.0, 96, 64))
	var after := _items(h, saved)
	_step("what was done between them counts", after == {"Hill": ["hill2.png"]}, after)

	# One device with every picture; renamed and moved while another world is open.
	var record: PackedByteArray = _save_and_read(maker, file, [RECORD])[0]
	for i in 3:
		maker.generate_sized(20 + i, 640.0, 96, 64)
		maker.as_batch_rename([HILL], "Name%d" % i)
		_shell_open(maker, file)
		_step("renamed meanwhile, round %d: the same record" % (i + 1), _save_and_read(maker, file, [RECORD]) == [record])
	maker.generate_sized(23, 640.0, 96, 64)
	maker.as_move_item(HILL, 0, "icons:mountain")
	for again in ["", ", opened again"]:
		_shell_open(maker, file)
		after = _items(maker, file)
		_step("moved meanwhile%s: each picture once, in the project's slot" % again, after == {"Hill": ["hill2.png", "hill1.png"]}, after)

	# A slot renamed while another world is open, then changed with the project open: from then on its picture stands in it.
	var e: WorldGen = WorldGen.new()
	e.generate_sized(14, 640.0, 96, 64)
	var slot := String(e.as_add_custom_slot("Oak", "Trees").uid)
	e.as_import_item(slot, "oak1", _picture(1))
	_step("the project with a slot of the user's", _items(e, file) == {"Oak": ["oak1"]})
	e.generate_sized(24, 640.0, 96, 64)
	slot = String(e.as_batch_rename([slot], "Beech").remap[slot])
	_shell_open(e, file)
	after = _items(e, saved)
	_step("left alone, it is as the project has it", after == {"Oak": ["oak1"]}, after)
	e.as_batch_tag([slot], "tall")
	after = _items(e, saved)
	_step("tagged, it has its picture", after == {"Beech_01": ["oak1"], "Oak": []}, after)
	slot = String(e.as_batch_rename([slot], "Elm").remap[slot])
	after = _items(e, saved)
	_step("renamed, too", after == {"Elm_01": ["oak1"], "Oak": []}, after)

	# A project without a record, and a new world on a device that has a picture and has seen the populated project.
	var plain := out.path_join("edits_plain.ctl")
	var p: WorldGen = WorldGen.new()
	p.generate_sized(12, 640.0, 96, 64)
	_step("a project without a record", _items(p, plain) == {})
	p = WorldGen.new()
	_shell_open(p, plain)
	p.as_import_item(HILL, "mine.png", _picture(5))
	_step("what the user adds to it is saved", _items(p, saved) == {"Hill": ["mine.png"]})
	_step("and the save says that nothing is left out", p.project_save_with_documents(saved, {}).get("library_left_out") == false)
	_shell_open(p, src)
	p.generate_sized(13, 640.0, 96, 64)
	after = _items(p, saved)
	_step("a new world has the device's picture, not the project's slots", after == {"Hill": ["mine.png"]}, after)

	# A pin the world places: its picture and its key are in the file, it comes along, and it can be deleted.
	var pinned := out.path_join("edits_pin.ctl")
	p = WorldGen.new()
	p.generate_sized(14, 640.0, 96, 64)
	var pin: Dictionary = p.as_pin_add("Beacon", "#ff0000", _picture(6))
	var kind := String(p.as_pin_catalog()[0].kind)
	var land := Vector2(-1, -1)
	for i in 96 * 64:
		if land.x < 0 and String(p.sample_cell(i % 96, i / 96).get("water", "")) == "land":
			land = Vector2(i % 96, i / 96)
	_step("a placed pin", bool(pin.get("ok", false)) and p.poi_add(land.x, land.y, kind, "Light") >= 0, pin)
	var item: Dictionary = JSON.parse_string((_save_and_read(p, pinned, [RECORD])[0] as PackedByteArray).get_string_from_utf8()).slots[0].items[0]
	var art := "library/art/%s.png" % item.get("h", "")
	_step("its record names its picture in the file", not (_save_and_read(p, pinned, [art])[0] as PackedByteArray).is_empty(), item)
	p = WorldGen.new()
	_step("it comes along", _shell_open(p, pinned).get("items") == 1)
	p.as_batch_delete([String(pin.uid)])
	_step("deleted, it is gone from the project", _items(p, saved) == {})

	# A record of another shape: kept, and the save says that the user's picture is not in it.
	var odd := '{"version":9,"slots":{"later":[]}}'
	_save_and_read(p, plain, [], {RECORD: odd})
	p = WorldGen.new()
	_shell_open(p, plain)
	var said := []
	for picture in [false, true]:
		if picture:
			p.as_import_item(HILL, "mine.png", _picture(5))
		said.append(p.project_save_with_documents(saved, p.project_engine_built_documents()).get("library_left_out"))
	_step("a record of another shape: the save says what it leaves out", said == [false, true], said)

	# A variant the app made and the user undoes is no deletion. Last, and by name: an older library has no such argument, which
	# ends the function there, and `rr_gates.py` runs this script on the parent's too.
	_save_and_read(p, file, [], {RECORD: record.get_string_from_utf8()})
	p = WorldGen.new()
	_shell_open(p, file)
	p.as_import_item(HILL, "hill1.png", _picture(1))
	p.call("as_remove_item", HILL, 0, true)
	after = _items(p, saved)
	_step("brought back by a verb and undone: missing as before", after == {"Hill": ["hill1.png", "hill2.png"]}, after)

## Opens `src` in a fresh `WorldGen` with `project_open` and saves it to `dst` the way the shell's Save does: the
## caller-owned documents the open handed back (the shell restores and re-emits them verbatim) merged under the
## engine-built ones, through `project_save_with_documents`. Engine-owned slots are never passed (the engine refuses
## them). Returns whether both calls held; prints the open's warnings so a reader of the log sees what the open said.
func _app_resave(src: String, dst: String) -> bool:
	var g2: WorldGen = WorldGen.new()
	var opened: Dictionary = g2.project_open(src)
	if not _step("project_open(%s)" % src.get_file(), bool(opened.get("ok", false)), opened.get("error", "")):
		return false
	print("    open warnings: ", opened.get("warnings", []))
	var owned := g2.project_engine_owned_slots()
	var docs: Dictionary = {}
	var carried: Dictionary = opened.get("documents", {})
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g2.project_engine_built_documents(), true)
	var saved: Dictionary = g2.project_save_with_documents(dst, docs)
	return _step("project_save_with_documents -> " + dst, bool(saved.get("ok", false)), saved)
