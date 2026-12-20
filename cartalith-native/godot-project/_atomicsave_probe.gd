extends Node
## The atomic save and the refused generate, through the real extension (the program outline's two findings,
## `OUTSTANDING_WORK.md` 2026-12-20).
##
##   ATOMIC_PROBE_DIR=<scratch dir> godot --headless --path . _atomicsave_probe.tscn
##
## 5. the settings file (scratch `CONFIG_PATH`): a lone `<path>.tmp` is loaded and promoted, the shell's two flag writers keep
##    every other key, and a failed move keeps the temporary only when it is the sole copy.
##
## 6. a truncated `<path>.tmp` with no target gives defaults, not the values parsed before the cut, and the next save does
##    not persist them (verifier of `5068848d`, item a);
## 7. a project save sweeps its own target's abandoned `<path>.<pid>.<n>.tmp` older than an hour and nothing else: a fresh
##    one, another target's, the fixed `<path>.tmp` and an unrelated `.tmp` stay (item b; Windows: ages a file through
##    PowerShell, Godot cannot set an mtime);
## 8. the vault's three sidecars recover a lone valid `<path>.tmp` and ignore an invalid one (item c; refuses to run over a
##    sidecar that already exists, so it never touches a real one).
##
## Run under a scratch APPDATA / LOCALAPPDATA / CARTALITH_CONFIG_PATH (the bake in section 4 writes the atlas cache).
## 1. a normal `project_save` round-trips through `project_open` and leaves no `.tmp`;
## 2. the injected failure (a DIRECTORY standing at the target, which the final rename cannot replace after the archive was
##    written to the unique `<path>.<pid>.<n>.tmp`) makes `project_save` and the flat `save_project` fail, leave the target
##    as it was and leave no temporary beside it;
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

## The `.tmp` files in `dir` (the Rust writer's temporaries are `<name>.<pid>.<n>.tmp`).
func _tmp_files(dir: String) -> Array:
	var out := []
	for f in DirAccess.get_files_at(dir):
		if f.ends_with(".tmp"):
			out.append(f)
	return out

## Forgets `DccSettings`' cached config so the next call re-reads `CONFIG_PATH` from disk.
func _cfg_reset() -> void:
	DccSettings._loaded = false
	DccSettings._cfg = null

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

	print("\n== 2. a failing write leaves the file byte-identical, and no temporary ==")
	## The Rust temporary's name is unique per write (pid + counter), so the failure is injected another way: the target is a
	## DIRECTORY, which the final rename cannot replace after the whole archive was written to the temporary. A plain
	## `std::fs::write` onto it fails too, so what reds an unsafe writer here is the leftover-temporary listing.
	good = FileAccess.get_file_as_bytes(path)
	var blocked := dir.path_join("atomic_blocked.zip")
	DirAccess.make_dir_recursive_absolute(blocked)
	var rf: Dictionary = wg.project_save(blocked)
	_ok(not bool(rf.get("ok", true)) and not String(rf.get("error", "")).is_empty(), "project_save fails and says why (%s)" % rf.get("error", ""))
	_ok(not bool(wg.save_project(blocked)), "the flat save_project fails too")
	_ok(DirAccess.dir_exists_absolute(blocked), "the target is untouched")
	_ok(_tmp_files(dir).is_empty(), "no temporary is left beside it (%s)" % str(_tmp_files(dir)))
	DirAccess.remove_absolute(blocked)
	_ok(FileAccess.get_file_as_bytes(path) == good, "the other save is byte-identical")
	_ok(bool(wg.save_project(path)), "the flat save_project works on a normal path")
	_ok(_tmp_files(dir).is_empty(), "and leaves no temporary")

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
	## Verifier 2026-12-20 (2): a failed move keeps the temporary only when it is the sole copy (target gone).
	FileAccess.open(tp + ".tmp", FileAccess.WRITE).store_string("new")
	DccSettings._drop_tmp_unless_sole_copy(tp + ".tmp", tp)
	_ok(not FileAccess.file_exists(tp + ".tmp"), "a failed move with the target present removes the temporary")
	DirAccess.remove_absolute(tp)
	FileAccess.open(tp + ".tmp", FileAccess.WRITE).store_string("new")
	DccSettings._drop_tmp_unless_sole_copy(tp + ".tmp", tp)
	_ok(FileAccess.file_exists(tp + ".tmp"), "a failed move with the target GONE keeps the temporary, the only copy of the new text")
	DirAccess.remove_absolute(tp + ".tmp")

	print("\n== 5. the settings file: a crash between delete and move, and the shell's two flag writers ==")
	var real_cfg: String = DccSettings.CONFIG_PATH
	var cp := dir.path_join("probe_settings.cfg")
	DccSettings.CONFIG_PATH = cp   ## a scratch file: never the owner's settings
	_cfg_reset()
	## (a) only `<path>.tmp` stands: it is loaded and promoted.
	FileAccess.open(cp + ".tmp", FileAccess.WRITE).store_string("[timeline_items]\nlevel=1\n")
	_ok(DccSettings.timeline_level(0) == 1, "a planted settings.cfg.tmp with no target is loaded (level 1, not the default 0)")
	_ok(FileAccess.file_exists(cp) and not FileAccess.file_exists(cp + ".tmp"), "and it is promoted to the target")
	## (b) both stand: the target wins, the stale temporary is ignored.
	FileAccess.open(cp + ".tmp", FileAccess.WRITE).store_string("[timeline_items]\nlevel=0\n")
	_cfg_reset()
	_ok(DccSettings.timeline_level(0) == 1, "with the target present a leftover temporary is ignored")
	DirAccess.remove_absolute(cp + ".tmp")
	## (c) an unparseable temporary and no target: defaults, the temporary kept for the owner.
	DirAccess.remove_absolute(cp)
	FileAccess.open(cp + ".tmp", FileAccess.WRITE).store_string("[timeline_items\nlevel==\n")
	_cfg_reset()
	_ok(DccSettings.timeline_level(0) == 0 and FileAccess.file_exists(cp + ".tmp"), "an unparseable temporary is not loaded and not deleted")
	DirAccess.remove_absolute(cp + ".tmp")
	## (d) the shell's two writers go through the cached store and keep every other key.
	_cfg_reset()
	DccSettings.set_timeline_level(1)
	DccSettings.remember_project("C:/scratch/probe_world.zip")
	var shell: Object = load("res://shell/dcc_shell.gd").new()
	shell.tl_layers = {"rivers": false, "towns": true}
	shell._tl_save_layers()
	shell._set_coach_mark_seen("probe_mark")
	shell.free()
	DccSettings.set_timeline_level(1)   ## a later save of the cached config must not lose the shell's keys
	_cfg_reset()   ## re-read from disk
	_ok(DccSettings.timeline_level(0) == 1, "the key set before the shell's writes survives them")
	_ok(DccSettings.recent_projects().size() == 1, "the recent list survives them")
	_ok(DccSettings.shell_flag("timeline", "rivers", true) == false and DccSettings.shell_flag("timeline", "towns", false) == true, "the timeline layers were saved")
	_ok(DccSettings.shell_flag("coach_marks", "probe_mark", false) == true, "the coach mark was saved, and survives a later DccSettings save")
	_ok(not FileAccess.file_exists(cp + ".tmp"), "no temporary left")
	_ok(not DccSettings.set_shell_flag("not_listed", "k", 1) and DccSettings.shell_flag("not_listed", "k", 7) == 7, "a section outside the allow-list is refused")
	DirAccess.remove_absolute(cp)
	DccSettings.CONFIG_PATH = real_cfg
	_cfg_reset()

	print("\n== 6. a truncated settings temporary is not half-loaded ==")
	cp = dir.path_join("probe_trunc.cfg")
	DccSettings.CONFIG_PATH = cp
	DirAccess.remove_absolute(cp)
	FileAccess.open(cp + ".tmp", FileAccess.WRITE).store_string("[timeline_items]\nlevel=1\n[broken\n")
	_cfg_reset()
	_ok(DccSettings.timeline_level(0) == 0, "values parsed before the cut are not used (level is the default 0)")
	_ok(FileAccess.file_exists(cp + ".tmp") and not FileAccess.file_exists(cp), "the temporary is kept and not promoted")
	DccSettings.remember_project("C:/scratch/probe_world2.zip")   ## any setter saves the cached config
	_ok(not FileAccess.get_file_as_string(cp).contains("level"), "the next save does not persist the partial values")
	DirAccess.remove_absolute(cp)
	DirAccess.remove_absolute(cp + ".tmp")
	DccSettings.CONFIG_PATH = real_cfg
	_cfg_reset()

	print("\n== 7. the stale-temporary sweep ==")
	var sd := dir.path_join("sweep")
	DirAccess.make_dir_recursive_absolute(sd)
	var target := sd.path_join("sw.zip")
	var stale := ["sw.zip.1111.0.tmp", "sw.zip.1111.7.tmp"]
	var keep_old := ["other.zip.1111.0.tmp", "sw.zip.tmp", "sw.zip.abc.0.tmp", "notes.tmp"]
	for n in stale + keep_old + ["sw.zip.2222.1.tmp"]:
		FileAccess.open(sd.path_join(n), FileAccess.WRITE).store_string("x")
	var ps_list := ""
	for n in stale + keep_old:
		ps_list += "'%s'," % ProjectSettings.globalize_path(sd.path_join(n))
	var ps_out := []
	var ps_code := OS.execute("powershell", ["-NoProfile", "-Command",
		"foreach ($p in @(%s)) { (Get-Item -LiteralPath $p).LastWriteTime = (Get-Date).AddHours(-3) }" % ps_list.trim_suffix(",")], ps_out)
	_ok(ps_code == 0, "aged the files three hours back (powershell exit %d)" % ps_code)
	_ok(bool(wg.project_save(target).get("ok", false)), "the project saved beside them")
	for n in stale:
		_ok(not FileAccess.file_exists(sd.path_join(n)), "the stale %s is swept" % n)
	for n in keep_old + ["sw.zip.2222.1.tmp"]:
		_ok(FileAccess.file_exists(sd.path_join(n)), "%s is kept" % n)

	print("\n== 8. the vault's sidecars recover a lone temporary ==")
	for sidecar in [VaultStore.INDEX_PATH, VaultStore.PREFS_PATH, VaultStore.PATH]:
		var sg := String(sidecar)
		if FileAccess.file_exists(sg) or FileAccess.file_exists(sg + ".tmp"):
			_ok(false, "refusing to run: %s or its temporary already exists (is APPDATA a scratch folder?)" % sg)
			continue
		FileAccess.open(sg + ".tmp", FileAccess.WRITE).store_string("{\"truncated\": [1, 2")
		_ok(not DccSettings.recover_json_tmp(sg) and FileAccess.file_exists(sg + ".tmp") and not FileAccess.file_exists(sg), "%s: an invalid temporary is kept, not promoted" % sg.get_file())
		FileAccess.open(sg + ".tmp", FileAccess.WRITE).store_string("{}")
		if sg == VaultStore.INDEX_PATH:
			VaultStore.load_index_into(bridge)
		elif sg == VaultStore.PREFS_PATH:
			VaultStore.load_prefs_into(bridge)
		else:
			VaultStore.load_into(bridge)
		_ok(FileAccess.file_exists(sg) and not FileAccess.file_exists(sg + ".tmp"), "%s: the loader promotes a valid lone temporary" % sg.get_file())
		FileAccess.open(sg + ".tmp", FileAccess.WRITE).store_string("{\"stale\": 1}")
		_ok(not DccSettings.recover_json_tmp(sg) and FileAccess.file_exists(sg + ".tmp"), "%s: with the target present the temporary is ignored" % sg.get_file())
		DirAccess.remove_absolute(ProjectSettings.globalize_path(sg))
		DirAccess.remove_absolute(ProjectSettings.globalize_path(sg + ".tmp"))
	for n in stale + keep_old + ["sw.zip.2222.1.tmp", "sw.zip"]:
		DirAccess.remove_absolute(sd.path_join(n))
	DirAccess.remove_absolute(sd)
	DirAccess.remove_absolute(tp)
	DirAccess.remove_absolute(path)
	print("\n==== %s (%d failures) ====\n" % ["ALL PASS" if fails == 0 else "FAILURES", fails])
	get_tree().quit(1 if fails > 0 else 0)
