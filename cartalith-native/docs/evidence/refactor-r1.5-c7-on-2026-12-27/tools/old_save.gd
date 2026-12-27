## C-7 on: what an old save does. Two libraries run this, one a run: the one from before the switch-on makes the save, the one with it opens the save, saves it
## again as the shell's Save does, and generates it again (`regenerate_sized`, the shell's own Generate that keeps the user's data), with the switch on and then off.
## `old_save.py` compares the archives. Writes only under <out>.
## godot --headless --path <project> --script res://old_save.gd -- make <out>             (the library before the switch-on)
## godot --headless --path <project> --script res://old_save.gd -- again <out> <archive> ... (the library with it)
extends SceneTree

var _bad := 0

func _step(what: String, ok: bool, got: Variant = "") -> void:
	print("  OK " if ok else "  FAIL: ", what, "" if ok else " (%s)" % str(got))
	_bad += 0 if ok else 1

## Saves `g` as the shell does; `carried` are the documents an open handed back (`_resavefix_probe.gd`'s `_app_resave`).
func _save(g, path: String, carried: Dictionary = {}) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	var said: Dictionary = g.project_save_with_documents(path, docs)
	_step("saved " + path.get_file(), bool(said.get("ok", false)), said)

func _again(g, what: String, on: bool, path: String, carried: Dictionary) -> void:
	var said: Dictionary = g.set_params({"volc.young_after_ice": on})
	_step("%s: the switch is %s" % [what, on], said["rejected"].is_empty() and g.get_params()["volc.young_after_ice"] == on, said)
	_step("%s: generated again" % what, g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()))
	print("  what no longer fits: ", g.regenerate_unfitted())
	g.recompute_civilisation()
	_save(g, path, carried)

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out := a[1]
	if a[0] == "make":  # seed 9601 of the evidence before: 350 km, volcanic, cold; 16 volcanoes under 10 000 years
		var g = ClassDB.instantiate("WorldGen")
		var said: Dictionary = g.set_params({"use_gpu": false, "world_structure.enabled": true, "world_structure.continentality": 0.05, "world_structure.fragmentation": 1.0,
			"world_structure.tectonic_energy": 0.9, "world_structure.ocean_depth": 0.8, "world_structure.hotspot_density": 1.0, "climate.lat_n": 74.0, "climate.lat_s": 61.0})
		_step("the settings", said["rejected"].is_empty() and said["clamped"].is_empty(), said)
		_step("the library does not know the switch", not g.get_params().has("volc.young_after_ice"))
		_step("generated", g.generate_sized(9601, 350.0, 1024, g.reference_grid_height(1024, false)))
		g.recompute_civilisation()
		_save(g, out.path_join("old9601.ctl"))
	else:
		for src in a.slice(2):
			var tag := src.get_file().get_basename()
			var g = ClassDB.instantiate("WorldGen")
			var o: Dictionary = g.project_open(src)
			_step("opened " + tag, bool(o.get("ok", false)), o.get("error", ""))
			_step("the fix is on after opening", g.get_params()["volc.young_after_ice"] == true)
			var carried: Dictionary = o.get("documents", {})
			_save(g, out.path_join(tag + ".opened.ctl"), carried)
			_again(g, tag, true, out.path_join(tag + ".on.ctl"), carried)
			_again(g, tag, false, out.path_join(tag + ".off.ctl"), carried)
	print("old save: ", "PASS" if _bad == 0 else "%d FAILURES" % _bad)
	quit(1 if _bad else 0)
