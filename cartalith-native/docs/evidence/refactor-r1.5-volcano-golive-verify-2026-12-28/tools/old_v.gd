## The checker's old projects. Headless; writes only under <out>.   old_v.gd <mode> <out> <arm> <spec or archive> ...
## make       spec = seed:km:planet:archetype:cells   makes the world and saves <seed>.<arm>.ctl
## open       opens each, draws the 18 styles, two views and three zoomed tiles a style, saves it again as <name>.<arm>.ctl
## openoff    the same with volc.lava_course put off after opening
## recompute  opens, runs the civilisation again (Recompute) and saves <name>.<arm>.recompute.ctl
## again      opens, generates again (the same seed and size) and the civilisation, saves <name>.<arm>.again.ctl
extends SceneTree
const KNOBS := {"earth": [0.30, 0.50, 0.60, 0.60, 0.20], "volcanic": [0.05, 1.00, 0.90, 0.80, 1.00], "archipelago": [0.15, 0.90, 0.80, 0.30, 0.50], "rift": [0.40, 0.35, 0.75, 0.55, 0.30]}
const FIVE := ["volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"]
var out := ""

func _said(g) -> String:
	var p: Dictionary = g.get_params()
	return str(FIVE.map(func(k): return p.get(k, "-")))

func _save(g, path: String, carried: Dictionary) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	print("SAVED ", path.get_file(), " ", g.project_save_with_documents(path, docs).get("ok"))

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	out = a[1]
	var arm := a[2]
	var t = load("res://style_presets.gd")
	for s in a.slice(3):
		var g = ClassDB.instantiate("WorldGen")
		g.set_quality_tier("Quality")
		if a[0] == "make":
			var f := s.split(":")
			var p := {"use_gpu": false, "world_structure.enabled": f[3] != "classic"}
			if f[3] != "classic":
				var k: Array = KNOBS[f[3]]
				p.merge({"world_structure.continentality": k[0], "world_structure.fragmentation": k[1], "world_structure.tectonic_energy": k[2], "world_structure.ocean_depth": k[3], "world_structure.hotspot_density": k[4]})
			if f[2] == "1":
				p["world"] = true
			var r: Dictionary = g.set_params(p)
			print("MADE ", s, " ", g.generate_sized(int(f[0]), float(f[1]), int(f[4]), g.reference_grid_height(int(f[4]), f[2] == "1")), " refused ", r["rejected"], " switches ", _said(g))
			g.recompute_civilisation()
			_save(g, out.path_join("%s.%s.ctl" % [f[0], arm]), {})
			continue
		var o: Dictionary = g.project_open(s)
		var name := s.get_file().get_slice(".", 0)
		var tag := "%s/%s.%s" % [out, name, arm]
		print("OPENED ", name, " ", o.get("ok"), " ", o.get("error", ""), " switches ", _said(g))
		if a[0] == "recompute":
			g.recompute_civilisation()
			_save(g, tag + ".recompute.ctl", o.get("documents", {}))
			continue
		if a[0] == "again":
			print("AGAIN ", g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()), " unfitted ", g.regenerate_unfitted(), " switches ", _said(g))
			g.recompute_civilisation()
			_save(g, tag + ".again.ctl", o.get("documents", {}))
			continue
		_save(g, tag + ".ctl", o.get("documents", {}))
		if a[0] == "openoff":
			print("OFF ", g.set_params({"volc.lava_course": false}), _said(g))
		var said := FileAccess.open(tag + ".pics.txt", FileAccess.WRITE)
		var n := 0
		for st in t.STYLE_PRESETS:
			var npr: Dictionary = t.STYLE_MANAGED.duplicate()
			npr.merge(st[2], true)
			g.set_look(st[1])
			g.set_npr(npr)
			g.set_appearance(st[3] if st.size() > 3 else {})
			g.load_ramp_preset(st[4] if st.size() > 4 else "Earth")
			g.warm_render_caches()
			n = _pic(g.build_color_texture().get_image(), st[0], n, tag, said)
			for at in [[2, 1, 1], [3, 2, 3], [4, 9, 6]]:
				var x = g.lod_synthesize_tile(at[0], at[1], at[2])
				n = _pic(x.get_image() if x != null else null, "%s tile %d" % [st[0], at[0]], n, tag, said)
		for k in ["elevation", "flow"]:
			var d = g.build_debug_texture(k)
			n = _pic(d.get_image() if d != null else null, "view " + k, n, tag, said)
		said.close()
	print("driver done")
	quit()

func _pic(im: Image, name: String, n: int, tag: String, said: FileAccess) -> int:
	if im == null:
		said.store_line("%d|%s|none" % [n, name])
		return n + 1
	im.convert(Image.FORMAT_RGBA8)
	var b := im.get_data()
	var h := HashingContext.new()
	h.start(HashingContext.HASH_SHA256)
	h.update(b)
	said.store_line("%d|%s|%dx%d|%s" % [n, name, im.get_width(), im.get_height(), h.finish().hex_encode()])
	var f := FileAccess.open("%s.%d.raw" % [tag, n], FileAccess.WRITE)
	f.store_buffer(b.compress(FileAccess.COMPRESSION_ZSTD))
	f.close()
	return n + 1
