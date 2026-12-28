## The switch-on: about 20 projects saved by the library with the five switches off, opened by a library with them on. Headless; writes only under <out>.
## make <out> <spec> ...            spec = seed:km:planet:archetype:cells; makes the world and saves <seed>.ctl
## open <out> <arm> <archive> ...   opens each, draws the 18 styles, two views and a tile a style, writes the digests to <out>/<name>.<arm>.pics.txt and the pictures' bytes
##                                  to <name>.<arm>.<n>.raw, and saves the project again as <name>.<arm>.ctl
## again <out> <arm> <archive> ...  opens, generates it again and saves it as <name>.<arm>.again.ctl
extends SceneTree
const KNOBS := {"earth": [0.30, 0.50, 0.60, 0.60, 0.20], "volcanic": [0.05, 1.00, 0.90, 0.80, 1.00], "archipelago": [0.15, 0.90, 0.80, 0.30, 0.50], "rift": [0.40, 0.35, 0.75, 0.55, 0.30]}

func _save(g, path: String, carried: Dictionary) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	print("SAVED ", path.get_file(), " ", g.project_save_with_documents(path, docs).get("ok"))

func _open(path: String) -> Array:
	var g = ClassDB.instantiate("WorldGen")
	g.set_quality_tier("Quality")
	var o: Dictionary = g.project_open(path)
	print("OPENED ", path.get_file(), " ", o.get("ok"), " ", o.get("error", ""))
	return [g, o.get("documents", {})]

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out := a[1]
	var t = load("res://style_presets.gd")
	if a[0] == "make":
		for s in a.slice(2):
			var f := s.split(":")
			var g = ClassDB.instantiate("WorldGen")
			var p := {"use_gpu": false, "world_structure.enabled": f[3] != "classic"}
			if f[3] != "classic":
				var k: Array = KNOBS[f[3]]
				p.merge({"world_structure.continentality": k[0], "world_structure.fragmentation": k[1], "world_structure.tectonic_energy": k[2], "world_structure.ocean_depth": k[3], "world_structure.hotspot_density": k[4]})
			if f[2] == "1":
				p["world"] = true
			var said: Dictionary = g.set_params(p)
			g.set_quality_tier("Quality")
			print("MADE ", s, " ", g.generate_sized(int(f[0]), float(f[1]), int(f[4]), g.reference_grid_height(int(f[4]), f[2] == "1")), " ", said["rejected"], said["clamped"], " knows the switch: ", g.get_params().has("volc.height_limit"))
			g.recompute_civilisation()
			_save(g, out.path_join("w%s.ctl" % f[0]), {})
	for path in (a.slice(3) if a[0] != "make" else PackedStringArray()):
		var r := _open(path)
		var g = r[0]
		var tag := "%s/%s.%s" % [out, path.get_file().get_basename(), a[2]]
		if a[0] == "again":
			print("AGAIN ", g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()), " unfitted ", g.regenerate_unfitted())
			g.recompute_civilisation()
			_save(g, tag + ".again.ctl", r[1])
			continue
		_save(g, tag + ".ctl", r[1])
		var said := FileAccess.open(tag + ".pics.txt", FileAccess.WRITE)
		var n := 0
		for s in t.STYLE_PRESETS:
			var npr: Dictionary = t.STYLE_MANAGED.duplicate()
			npr.merge(s[2], true)
			g.set_look(s[1])
			g.set_npr(npr)
			g.set_appearance(s[3] if s.size() > 3 else {})
			g.load_ramp_preset(s[4] if s.size() > 4 else "Earth")
			g.warm_render_caches()
			n = _pic(g.build_color_texture().get_image(), s[0], n, tag, said)
			n = _pic(g.lod_synthesize_tile(2, 1, 1).get_image(), s[0] + " tile", n, tag, said)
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
	f.store_buffer(b)
	f.close()
	return n + 1
