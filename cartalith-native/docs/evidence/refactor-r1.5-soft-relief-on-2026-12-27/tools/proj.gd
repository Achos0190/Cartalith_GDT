## Ruling LC item 65 on a saved project: the library from before the switch makes three projects (untouched, relief set to the old default 3.4, relief set to 5),
## each in Natural Vibrant and in Satellite relief; the library with it opens them, reads the look, draws, saves and opens again.
## godot --headless --path <project> --script res://proj.gd -- make|open <dir>
extends SceneTree
const KEYS := ["exag", "tile_meso_match", "zoom_detail_hold", "land_tone_contrast"]
const LOOKS := {"nat": "Natural Vibrant", "sat": "Satellite relief"}
const OWN := {"untouched": {}, "relief34": {"exag": 3.4}, "relief5": {"exag": 5.0, "land_tone_contrast": 0.5}}

func _look(g) -> String:
	var a: Dictionary = g.get_appearance()
	var s := PackedStringArray()
	for k in KEYS:
		s.append("%s %s" % [k, a.get(k, "absent")])
	return ", ".join(s)

func _save(g, path: String, carried := {}) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	print("SAVED ", path.get_file(), " ", g.project_save_with_documents(path, docs).get("ok", false))

func _land(g) -> String:
	var h := HashingContext.new()
	h.start(HashingContext.HASH_SHA256)
	for y in range(0, g.get_height(), 7):
		for x in range(0, g.get_width(), 7):
			h.update(var_to_bytes(g.sample_cell(x, y)["elevation"]))
	return h.finish().hex_encode().left(12)

func _init() -> void:
	var a := OS.get_cmdline_user_args()[0].split("|")
	for l in LOOKS:
		for o in OWN:
			var path := a[1].path_join("%s_%s.ctl" % [l, o])
			var g = ClassDB.instantiate("WorldGen")
			if a[0] == "make":
				g.set_params({"use_gpu": false})
				g.generate_sized(810621, 800.0, 256, g.reference_grid_height(256, false))
				g.set_look(LOOKS[l])
				g.set_appearance(OWN[o])
				_save(g, path)
				print("LOOK made ", l, " ", o, ": ", _look(g), " land ", _land(g))
			else:
				var r: Dictionary = g.project_open(path)
				print("LOOK opened ", l, " ", o, " ", r.get("ok", false), ": ", _look(g), " land ", _land(g))
				_save(g, path.get_basename() + ".again.ctl", r.get("documents", {}))
				var g2 = ClassDB.instantiate("WorldGen")
				g2.project_open(path.get_basename() + ".again.ctl")
				print("LOOK again  ", l, " ", o, ": ", _look(g2), " land ", _land(g2))
	quit()
