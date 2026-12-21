extends SceneTree

## **The G0-d populated-project fixture builder and the app-level re-save arm** (refactor R2-0, `REFACTOR_PLAN.md`
## §3.1 G0-d; GT-save in §2).
##
## Two modes. **Gate mode** (no `--build`, how GT-save runs it): only step 4, for each `--resave <archive> <name>`
## given -- the committed fixtures. **Build mode** (`--build`, how the committed populated fixture was made, once):
## steps 1-4. Through the engine's own `#[func]`s only (no shell, no dialog, no `EngineBridge`):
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
##      route a `tests/` binary cannot run itself (the save code is `#[func]`s on `WorldGen`, in a cdylib).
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
##       [--build --vault <empty scratch dir> --pack <abs path to cartalith-assets/tests/fixtures/reference_pack.zip>]
## Exit: 0 every step held, 1 a step was refused, 2 bad arguments.

## Refused steps so far (each printed as `FAIL:`); the exit code is 1 when it is not zero.
var _fails := 0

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
	var build := args.has("--build")
	if out == "" or (build and (vault == "" or pack == "")):
		print("usage: -- --out <dir> [--resave <archive> <name>]... [--build --vault <dir> --pack <reference_pack.zip>]")
		quit(2)
		return
	DirAccess.make_dir_recursive_absolute(out)
	if build:
		DirAccess.make_dir_recursive_absolute(vault)
		_build(out, vault, pack)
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
func _build(out: String, vault: String, pack: String) -> void:
	var g: WorldGen = WorldGen.new()
	g.set_params({"tect.plates": 9})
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
	var path := out.path_join("populated.ctl")
	var saved: Dictionary = g.project_save_with_documents(path, docs)
	_step("project_save_with_documents -> " + path, bool(saved.get("ok", false)), saved)

	_app_resave(path, out.path_join("populated_resaved.ctl"))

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
