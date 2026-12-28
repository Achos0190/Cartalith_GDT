## The checker's paths to a world, headless: which of the switches stands on each.   paths.gd <out> <old archive>
extends SceneTree
const FIVE := ["volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"]
func _four(g) -> String:
	var p: Dictionary = g.get_params()
	return str(FIVE.map(func(k): return p.get(k, "-")))
func _save(g, path: String, carried: Dictionary = {}) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for s in carried:
		if not owned.has(s):
			docs[s] = carried[s]
	docs.merge(g.project_engine_built_documents(), true)
	print("SAVED ", path.get_file(), " ", g.project_save_with_documents(path, docs).get("ok"))
func _new():
	var g = ClassDB.instantiate("WorldGen")
	g.set_params({"use_gpu": false})
	return g
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var off := {}
	for k in FIVE:
		off[k] = false
	var g = _new()
	print("PATH a new WorldGen ", _four(g))
	g.set_params(off)
	print("PATH put off by hand ", _four(g))
	g.reset_params()
	print("PATH after Reset ", _four(g))
	for r in g.lava_style_probe() if g.has_method("lava_style_probe") else []:
		print(r)
	# A project that stored "off".
	g = _new()
	g.set_params(off)
	print("PATH made with the four off ", g.generate_sized(61037, 500.0, 512, g.reference_grid_height(512, false)))
	g.recompute_civilisation()
	_save(g, a[0].path_join("stored_off.ctl"))
	var h = ClassDB.instantiate("WorldGen")
	print("PATH that project opened ", h.project_open(a[0].path_join("stored_off.ctl")).get("ok"), " ", _four(h))
	h.recompute_civilisation()
	print("PATH and its civilisation again ", _four(h))
	_save(h, a[0].path_join("stored_off_recomputed.ctl"))
	h.regenerate_sized(h.get_seed(), h.get_map_width_km(), h.get_width(), h.get_height())
	h.recompute_civilisation()
	print("PATH and generated again ", _four(h))
	_save(h, a[0].path_join("stored_off_again.ctl"))
	# A cut-out of a new world, one of an old project, and an old project box by box.
	g = _new()
	g.generate_sized(61037, 500.0, 512, g.reference_grid_height(512, false))
	_save(g, a[0].path_join("fresh.ctl"))
	g.region_set(100.0, 100.0, 200.0, 128.0)
	print("PATH cut-out of a new world ", g.region_new_world(256, true, 6.0, 0.05), " ", g.region_new_world_error(), " ", _four(g))
	g.recompute_civilisation()
	_save(g, a[0].path_join("cut_new.ctl"))
	h = ClassDB.instantiate("WorldGen")
	h.project_open(a[1])
	h.region_set(300.0, 200.0, 300.0, 200.0)
	print("PATH cut-out of an old project ", h.region_new_world(256, true, 6.0, 0.05), " ", h.region_new_world_error(), " ", _four(h))
	h.recompute_civilisation()
	_save(h, a[0].path_join("cut_old.ctl"))
	h.regenerate_sized(h.get_seed(), h.get_map_width_km(), h.get_width(), h.get_height())
	_save(h, a[0].path_join("cut_old_again.ctl"))
	for tick in [false, true]:
		h = ClassDB.instantiate("WorldGen")
		h.project_open(a[1])
		var left := PackedStringArray()
		var want := {}
		for b in h.rules_question():
			if tick:
				for k in b["keys"]:
					want[k] = h.get_param_defaults()[k]
			else:
				left.append(b["id"])
		h.rules_answer(left)
		h.set_params(want)
		print("PATH old project, every box ", "ticked" if tick else "left", " (", h.rules_question().size(), ") ", h.regenerate_sized(h.get_seed(), h.get_map_width_km(), h.get_width(), h.get_height()), " ", _four(h))
		_save(h, a[0].path_join("boxes_%s.ctl" % tick))
	print("driver done")
	quit()
