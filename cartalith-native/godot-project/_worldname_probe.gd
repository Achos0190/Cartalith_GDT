extends SceneTree
## Run:    Godot_v4.7.1-stable_win64_console.exe --headless --path . --script _worldname_probe.gd
##         (a SceneTree script, no .tscn; the body reads no pixels)
## Result: `OK: ...` / `FAIL: ...` / `WARN: ...` lines per leg (a WARN is informational), info
##         lines (`generated name:`, `tree save ok:`, `flat load ok:`), and a final
##         `PROBE_RESULT: PASS|FAIL`; exit 0 / 1.

func _init() -> void:
	var ok := true

	var wg := WorldGen.new()
	wg.generate(24601, 400.0, 8)
	var name1: String = wg.get_world_name()
	print("generated name: '", name1, "' seed: ", wg.get_seed())
	if name1 == "":
		print("FAIL: freshly generated world has no name")
		ok = false

	# Regenerating with the SAME seed must produce the SAME name
	# (determinism -- world_name is a pure function of the seed).
	var wg2 := WorldGen.new()
	wg2.generate(24601, 400.0, 8)
	var name2: String = wg2.get_world_name()
	if name2 != name1:
		print("FAIL: same seed produced a different name: '", name1, "' vs '", name2, "'")
		ok = false
	else:
		print("OK: determinism holds ('", name1, "' == '", name2, "')")

	# A different seed should (almost certainly) produce a different name.
	var wg3 := WorldGen.new()
	wg3.generate(483920, 400.0, 8)
	var name3: String = wg3.get_world_name()
	print("second world name: '", name3, "' seed: ", wg3.get_seed())
	if name3 == name1:
		print("WARN: different seeds produced the same name (statistically rare, not necessarily a bug)")

	# --- Tree-format (.ctl) round trip ---------------------------------
	# The Rust side opens paths with `std::fs`/`ZIPReader::open` directly, so
	# it needs a real OS path -- `user://` is a Godot-only URI the engine
	# resolves, not something the extension's own file I/O understands.
	var tmp_dir := ProjectSettings.globalize_path("user://")
	var tree_path := tmp_dir + "worldname_probe_tree.ctl"
	var save_ok: bool = wg.project_save(tree_path).get("ok", false)
	print("tree save ok: ", save_ok)
	if not save_ok:
		print("FAIL: tree save reported not ok")
		ok = false

	var wg_loaded := WorldGen.new()
	var load_ok: bool = wg_loaded.load_save(tree_path)
	print("tree load ok: ", load_ok, " loaded name: '", wg_loaded.get_world_name(),
		"' loaded seed: ", wg_loaded.get_seed())
	if not load_ok:
		print("FAIL: tree load reported not ok")
		ok = false
	elif wg_loaded.get_world_name() != name1:
		print("FAIL: tree round trip did not carry the name: expected '", name1,
			"' got '", wg_loaded.get_world_name(), "'")
		ok = false
	elif wg_loaded.get_seed() != 24601:
		print("FAIL: tree round trip did not carry the seed")
		ok = false
	else:
		print("OK: tree round trip carried the name and seed")

	# --- Flat legacy save_project() round trip --------------------------
	var flat_path := tmp_dir + "worldname_probe_flat.zip"
	var flat_save_ok: bool = wg.save_project(flat_path)
	print("flat save ok: ", flat_save_ok)
	var wg_flat := WorldGen.new()
	var flat_load_ok: bool = wg_flat.load_save(flat_path)
	print("flat load ok: ", flat_load_ok, " name: '", wg_flat.get_world_name(), "'")
	if not flat_load_ok or wg_flat.get_world_name() != name1:
		print("FAIL: flat round trip did not carry the name")
		ok = false
	else:
		print("OK: flat round trip carried the name")

	# --- Strip the flat archive's "name" to simulate an archive saved BEFORE this
	# --- field existed, and confirm it still opens with no name (never invented)
	# --- rather than refusing. From the flat layout: its entries are deflated,
	# --- and Godot's ZIPReader cannot read the tree's Zstandard rasters. ---
	var stripped_path := tmp_dir + "worldname_probe_stripped.zip"
	var strip_ok := _strip_world_name(flat_path, stripped_path)
	if not strip_ok:
		print("FAIL: could not build the pre-name fixture archive")
		ok = false
	else:
		var wg_old := WorldGen.new()
		var old_load_ok: bool = wg_old.load_save(stripped_path)
		print("pre-name archive load ok: ", old_load_ok, " name: '", wg_old.get_world_name(),
			"' seed: ", wg_old.get_seed())
		if not old_load_ok:
			print("FAIL: an archive with no world.name must still open")
			ok = false
		elif wg_old.get_world_name() != "":
			print("FAIL: a pre-name archive must not have an invented name, got '",
				wg_old.get_world_name(), "'")
			ok = false
		elif wg_old.get_seed() != 24601:
			print("FAIL: pre-name archive lost its seed")
			ok = false
		else:
			print("OK: pre-name archive opened with no name and its real seed")

	ok = _typed_name_legs(tmp_dir) and ok

	print("PROBE_RESULT: ", "PASS" if ok else "FAIL")
	quit(0 if ok else 1)

## The typed world name (owner, 2026-12-27): `set_world_name`'s refusals, and that a typed name survives a save
## in both layouts, a same-seed regenerate, a region of the world and Rename all, while a generated one is still
## restyled. Returns whether every check held.
var _typed_ok := true

func _expect(cond: bool, what: String) -> void:
	print("OK: " if cond else "FAIL: ", what)
	_typed_ok = _typed_ok and cond

func _typed_name_legs(tmp_dir: String) -> bool:
	const SEED := 24601
	_expect(not bool(WorldGen.new().set_world_name("x").get("ok", true)), "no world: refused")

	var wg := WorldGen.new()
	wg.generate_sized(SEED, 400.0, 256, 192)
	var generated: String = wg.get_world_name()
	var r: Dictionary = wg.set_world_name("  Eldra\t\n ")
	_expect(bool(r.ok) and wg.get_world_name() == "Eldra", "trimmed and cleaned: '%s'" % wg.get_world_name())
	for bad in ["", "   ", "\n\t", "x".repeat(49)]:
		r = wg.set_world_name(bad)
		_expect(not bool(r.ok) and String(r.get("reason", "")) != "" and wg.get_world_name() == "Eldra",
			"refused with a reason, name unchanged: '%s' (%s)" % [bad.c_escape(), r.get("reason", "")])
	_expect(bool(wg.set_world_name("x".repeat(48)).ok), "48 characters taken")

	## Positive control for every "survives Rename all" below: a generated name is restyled.
	var plain := WorldGen.new()
	plain.generate_sized(SEED, 400.0, 256, 192)
	var rr: Dictionary = plain.ns_rename_all("desert", true)
	_expect(bool(rr.get("ok", false)) and plain.get_world_name() != generated,
		"Rename all restyles a generated world name ('%s' -> '%s', %s)" % [generated, plain.get_world_name(), rr])

	## A rename after a Rename all survives the undo of that Rename all.
	_expect(bool(plain.set_world_name("North · South").ok), "a name with the status separator is taken")
	_expect(plain.ns_rename_undo() and plain.get_world_name() == "North · South",
		"undoing Rename all leaves the typed world name: '%s'" % plain.get_world_name())

	wg.set_world_name("North · South")
	for layout in ["ctl", "zip"]:
		var path: String = tmp_dir + "worldname_typed." + layout
		var saved: bool = wg.project_save(path).get("ok", false) if layout == "ctl" else wg.save_project(path)
		var back := WorldGen.new()
		var loaded: bool = back.load_save(path)
		_expect(saved and loaded and back.get_world_name() == "North · South", "%s: the typed name is read back" % layout)
		## The flat archive holds no places, so Rename all refuses there; that its typed record is read back is
		## `name_style_bridge.rs`'s test.
		if layout == "zip":
			continue
		var opened := WorldGen.new()
		var po: bool = bool(opened.project_open(path).get("ok", false))
		var ra: Dictionary = opened.ns_rename_all("desert", true)
		_expect(po and bool(ra.get("ok", false)) and opened.get_world_name() == "North · South",
			"%s: a typed name survives Rename all after reopening: '%s'" % [layout, opened.get_world_name()])

	## Same-seed regenerate keeps it, and it is still typed afterwards.
	_expect(wg.regenerate_sized(SEED, 400.0, 256, 192) and wg.get_world_name() == "North · South",
		"same-seed regenerate keeps the typed name: '%s'" % wg.get_world_name())
	var again: Dictionary = wg.ns_rename_all("desert", true)
	_expect(bool(again.get("ok", false)) and wg.get_world_name() == "North · South", "and Rename all still leaves it")

	## A region of this world takes the parent's name.
	wg.region_set(40.0, 30.0, 128.0, 96.0)
	var made: bool = wg.region_new_world(256, false, 1.0, 0.14)
	_expect(made and wg.get_world_name() == "North · South",
		"a region keeps the parent's typed name: %s '%s' %s" % [made, wg.get_world_name(), wg.region_new_world_error()])

	## A new seed gets a fresh generated name, which is restylable again. A keeping regenerate refuses another
	## seed (the shell then asks and calls `generate_sized`).
	_expect(not wg.regenerate_sized(SEED + 1, 400.0, 256, 192) and wg.get_world_name() == "North · South",
		"a keeping regenerate refuses another seed and changes nothing")
	wg.generate_sized(SEED + 1, 400.0, 256, 192)
	var fresh := WorldGen.new()
	fresh.generate_sized(SEED + 1, 400.0, 256, 192)
	_expect(wg.get_world_name() == fresh.get_world_name() and wg.get_world_name() != "North · South",
		"a new seed gets its own generated name: '%s'" % wg.get_world_name())
	wg.ns_rename_all("desert", true)
	_expect(wg.get_world_name() != fresh.get_world_name(), "which Rename all restyles: '%s'" % wg.get_world_name())

	## `generate` (a new world) clears the record even at the same seed.
	wg.set_world_name("Typed")
	wg.generate_sized(SEED, 400.0, 256, 192)
	_expect(wg.get_world_name() == generated, "a new world takes the generated name: '%s'" % wg.get_world_name())
	wg.ns_rename_all("desert", true)
	_expect(wg.get_world_name() != generated, "and it is restylable")
	return _typed_ok

## Rewrites a real flat archive with the "name" member of its params.json removed, everything else the writer's
## own output -- the shape a save written before world names existed has.
func _strip_world_name(src_path: String, dst_path: String) -> bool:
	var reader := ZIPReader.new()
	if reader.open(src_path) != OK:
		return false
	var packer := ZIPPacker.new()
	if packer.open(dst_path) != OK:
		return false
	for entry in reader.get_files():
		var data: PackedByteArray = reader.read_file(entry)
		if entry == "params.json":
			var parsed = JSON.parse_string(data.get_string_from_utf8())
			if parsed is Dictionary and (parsed as Dictionary).has("name"):
				(parsed as Dictionary).erase("name")
				print("stripped name from the fixture params.json")
			data = JSON.stringify(parsed).to_utf8_buffer()
		packer.start_file(entry)
		packer.write_file(data)
		packer.close_file()
	packer.close()
	reader.close()
	return true
