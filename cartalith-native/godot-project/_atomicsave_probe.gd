extends Node
## The atomic save and the refused generate, through the real extension (the program outline's two findings,
## `OUTSTANDING_WORK.md` 2026-12-20).
##
##   ATOMIC_PROBE_DIR=<scratch dir> godot --headless --path . _atomicsave_probe.tscn
##
## Run under a scratch APPDATA / LOCALAPPDATA / CARTALITH_CONFIG_PATH (the bake in section 4 writes the atlas cache).
## 1. a normal `project_save` round-trips through `project_open` and leaves no `.tmp`;
## 2. the injected failure (a DIRECTORY standing where `<path>.tmp` must go, so the temp cannot be created) makes
##    `project_save` and the flat `save_project` fail with the existing file byte-identical -- a plain `std::fs::write`
##    over the file would succeed here and replace it, which is what turns this check red on the old code;
## 3. a finalized world refuses `generate_sized` (it answers `false`) and the shell's worker reports a failed
##    generation (`generation_finished(false)`, the refusal as the summary) with the open world untouched.
##
## Result: an assertion. `  PASS  |FAIL  <what>` per check, ending `==== ALL PASS (0 failures) ====` or `==== FAILURES (<n> failures) ====`;
## exit 0 / 1, 2 after `==== WATCHDOG ====`.

var bridge: Node
var fails := 0

func _ok(cond: bool, what: String) -> void:
	if cond:
		print("  PASS  %s" % what)
	else:
		fails += 1
		print("  FAIL  %s" % what)

func _ready() -> void:
	get_tree().create_timer(240.0).timeout.connect(func() -> void:
		push_error("atomic save probe watchdog")
		print("\n==== WATCHDOG: the probe did not finish ====\n")
		get_tree().quit(2))
	var dir := OS.get_environment("ATOMIC_PROBE_DIR")
	if dir.is_empty():
		print("FAIL: set ATOMIC_PROBE_DIR to a scratch folder")
		get_tree().quit(1)
		return
	DirAccess.make_dir_recursive_absolute(dir)
	bridge = load("res://shell/engine_bridge.gd").new()
	add_child(bridge)
	await get_tree().process_frame

	print("\n== 1. a world, saved normally ==")
	bridge.generate({"seed": 4242, "width_km": 800.0, "grid_w": 96, "grid_h": 64})
	var gen_ok: bool = await bridge.generation_finished
	_ok(gen_ok, "the world generated")
	var wg: Object = bridge.world_gen
	var path := dir.path_join("atomic_probe.zip")
	var r: Dictionary = wg.project_save(path)
	_ok(bool(r.get("ok", false)), "project_save ok (%s)" % r.get("error", ""))
	var good := FileAccess.get_file_as_bytes(path)
	_ok(good.size() > 1000, "the file is a real archive (%d bytes)" % good.size())
	_ok(not FileAccess.file_exists(path + ".tmp"), "no .tmp left after a normal save")
	var other: Object = ClassDB.instantiate("WorldGen")
	var o: Dictionary = other.project_open(path)
	_ok(bool(o.get("ok", false)) and other.get_width() == 96 and other.get_seed() == 4242, "it reopens as the same world")
	var r2: Dictionary = wg.project_save(path)
	_ok(bool(r2.get("ok", false)) and not FileAccess.file_exists(path + ".tmp"), "a second save over the file is ok and leaves no .tmp")

	print("\n== 2. a failing write leaves the file byte-identical ==")
	good = FileAccess.get_file_as_bytes(path)
	DirAccess.make_dir_recursive_absolute(path + ".tmp")
	var rf: Dictionary = wg.project_save(path)
	_ok(not bool(rf.get("ok", true)) and not String(rf.get("error", "")).is_empty(), "project_save fails and says why (%s)" % rf.get("error", ""))
	_ok(FileAccess.get_file_as_bytes(path) == good, "project_save: the original is byte-identical")
	_ok(not bool(wg.save_project(path)), "the flat save_project fails too")
	_ok(FileAccess.get_file_as_bytes(path) == good, "save_project: the original is byte-identical")
	DirAccess.remove_absolute(path + ".tmp")
	_ok(bool(wg.save_project(path)), "the flat save_project works once the obstacle is gone")
	_ok(not FileAccess.file_exists(path + ".tmp"), "and leaves no .tmp")

	print("\n== 3. a finalized world refuses generate, and the worker says so ==")
	bridge.set_atlas_tile_size(256)
	bridge.atlas_clear()
	var br: Dictionary = bridge.bake_all(1)
	_ok(bool(br.get("ok", false)), "bake ok")
	_ok(bridge.set_finalized(true), "finalized")
	var seed_before: int = wg.get_seed()
	_ok(wg.generate_sized(999, 800.0, 96, 64) == false, "generate_sized answers false while finalized")
	_ok(wg.generate(999, 800.0, 64) == false, "generate answers false while finalized")
	bridge.generate({"seed": 999, "width_km": 800.0, "grid_w": 96, "grid_h": 64})
	var gen2: bool = await bridge.generation_finished
	_ok(not gen2, "the worker reports generation_finished(false), not ok")
	print("  summary: %s" % bridge.last_summary)
	_ok(bridge.last_summary.contains("Un-finalize"), "the summary is the refusal, naming the way out")
	_ok(wg.get_seed() == seed_before, "the open world is untouched (seed %d)" % wg.get_seed())
	_ok(bridge.set_finalized(false), "un-finalized")
	bridge.generate({"seed": 999, "width_km": 800.0, "grid_w": 96, "grid_h": 64})
	var gen3: bool = await bridge.generation_finished
	_ok(gen3 and wg.get_seed() == 999, "after un-finalizing, generate works again")
	bridge.atlas_clear()

	print("\n== 4. the shell's atomic text writer (DccSettings.write_text_atomic: settings, vault link store) ==")
	var tp := dir.path_join("atomic_text.json")
	_ok(DccSettings.write_text_atomic(tp, "one"), "writes a new file")
	_ok(DccSettings.write_text_atomic(tp, "two-longer"), "replaces an existing file")
	_ok(FileAccess.get_file_as_string(tp) == "two-longer" and not FileAccess.file_exists(tp + ".tmp"), "it reads back and leaves no .tmp")
	DirAccess.make_dir_recursive_absolute(tp + ".tmp")
	_ok(not DccSettings.write_text_atomic(tp, "three"), "a write whose temporary cannot be created fails")
	_ok(FileAccess.get_file_as_string(tp) == "two-longer", "and the original is untouched")
	DirAccess.remove_absolute(tp + ".tmp")
	DirAccess.remove_absolute(tp)
	DirAccess.remove_absolute(path)
	print("\n==== %s (%d failures) ====\n" % ["ALL PASS" if fails == 0 else "FAILURES", fails])
	get_tree().quit(1 if fails > 0 else 0)
