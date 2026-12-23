## The checker's drawings of the new map look, headless, by any library. usage: -- <spec.json>
## spec: {"out": dir, "worlds":[{"tag","seed","km","gw","knobs","set","sea","peak","import"}], "jobs":[{"kind","look","set","z","views","name","width"}]}
extends SceneTree
const KN := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]
var out := ""
func h(b: PackedByteArray) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(b); return c.finish().hex_encode().left(16)
func world(w: Dictionary):
	var g = ClassDB.instantiate("WorldGen"); var wrap: bool = float(w["km"]) >= 40075.0; var gw: int = int(w.get("gw", 2048))
	var p := {"use_gpu": false, "world": wrap}
	var k: Array = w.get("knobs", [])
	if not k.is_empty():
		for i in 5: p["world_structure." + KN[i]] = float(k[i])
		p["world_structure.enabled"] = true; p["tect.plates"] = clampi(roundi(4.0 + float(k[1]) * 24.0), 4, 40); p["tect.vel"] = float(k[2]) * 2.0; p["volc.count"] = roundi(float(k[4]) * 60.0)
	for q in w.get("set", {}): p[q] = w["set"][q]
	var said: Dictionary = g.set_params(p)
	if not said["rejected"].is_empty(): printerr("FATAL params ", said); quit(1)
	g.set_quality_tier("Quality")
	if w.has("import"): print("IMPORT ", g.import_heightmap(w["import"], int(w["seed"]), float(w["km"]), gw))
	else: g.generate_sized(int(w["seed"]), float(w["km"]), gw, g.reference_grid_height(gw, wrap))
	if w.has("sea"): print("SEA ", str(g.set_sea_level_live(float(w["sea"]))).left(200))
	if w.has("peak"): print("PEAK ", g.set_params({"peak_m": float(w["peak"])}))
	g.warm_render_caches()
	print("W|", w["tag"], "|peak ", g.get_params().get("peak_m"), "|sea ", g.get_params().get("sea_level"))
	return g
func _init() -> void:
	var c: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0])); out = c["out"]; DirAccess.make_dir_recursive_absolute(out)
	for w in c["worlds"]:
		var g = world(w); var gw: int = int(w.get("gw", 2048))
		if c.get("dump", false): _dump(g, w["tag"], gw)
		for j in c["jobs"]:
			if j.has("worlds") and not j["worlds"].has(w["tag"]): continue
			g.reset_appearance(); g.set_quality_tier("Quality")
			if not g.set_look(j["look"]): printerr("FATAL look ", j["look"])
			var n: int = g.set_appearance(j.get("set", {}))
			if n != j.get("set", {}).size(): print("SETBAD ", j.get("name", j["look"]), " applied ", n, " of ", j["set"].size())
			var nm := "%s_%s" % [w["tag"], j.get("name", j["look"]).replace(" ", "")]
			for kd in j["kind"]: call("k_" + kd, g, nm, j, gw)
		g = null
	quit()
func k_raster(g, nm: String, j: Dictionary, _gw: int) -> void:
	var im: Image = g.build_color_texture().get_image(); print("H|raster|", nm, "|", im.get_width(), "x", im.get_height(), "|", h(im.get_data()))
	if j.get("save", false): im.save_png("%s/%s_raster.png" % [out, nm])
func k_tiles(g, nm: String, j: Dictionary, _gw: int) -> void:   ## hashes of a spread of tiles at several levels
	for z in j.get("z", [3, 5]):
		var n: int = g.lod_tiles_per_axis(int(z)); var b := PackedByteArray()
		for q in 6:
			var t = g.lod_synthesize_tile(int(z), (q * 7 + 1) % n, (q * 5 + 2) % n)
			if t != null: b.append_array(t.get_image().get_data())
		print("H|tiles z", int(z), "|", nm, "|", b.size(), "|", h(b))
func k_whole(g, nm: String, j: Dictionary, _gw: int) -> void:   ## the whole map from the tiles of one level
	for z in j.get("wz", [3]):
		var n: int = g.lod_tiles_per_axis(int(z)); var img: Image = null
		for r in n:
			for q in n:
				var im: Image = g.lod_synthesize_tile(int(z), q, r).get_image()
				if img == null: img = Image.create(im.get_width() * n, im.get_height() * n, false, Image.FORMAT_RGBA8)
				img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(q * im.get_width(), r * im.get_height()))
		img.save_png("%s/%s_whole%d.png" % [out, nm, int(z)]); print("S|", nm, "|whole ", int(z), "|", img.get_size())
func k_relief(g, nm: String, j: Dictionary, _gw: int) -> void:
	for z in j.get("z", [4]):
		var n: int = g.lod_tiles_per_axis(int(z)); var worst := 0; var mean := 0.0; var cnt := 0
		for q in 6:
			var c := (q * 7 + 1) % n; var r := (q * 5 + 2) % n
			var a: PackedByteArray = g.lod_synthesize_tile(int(z), c, r).get_image().get_data(); var d: Dictionary = g.view3d_tile(int(z), c, r)
			if d.is_empty(): continue
			var b: PackedByteArray = d["rgba"].get_data()
			for i in range(0, mini(a.size(), b.size()), 4):
				var e := absi(a[i] - b[i]); worst = maxi(worst, e); mean += e; cnt += 1
		print("3D|", nm, "|z ", int(z), "|worst ", worst, "|mean ", snappedf(mean / maxi(cnt, 1), 0.001))
func k_export(g, nm: String, j: Dictionary, _gw: int) -> void:
	var p := "%s/%s_export.png" % [out, nm]; var r: Dictionary = g.export_raster_png(p, int(j.get("width", 2048)), false)
	print("H|export|", nm, "|", r.get("ok"), " ", r.get("width"), "x", r.get("height"), " margin ", r.get("margin_px"), "|", h(Image.load_from_file(p).get_data()) if r.get("ok") else r)
	if not j.get("save", false): DirAccess.remove_absolute(p)
func k_look(g, nm: String, _j: Dictionary, _gw: int) -> void:
	var p := "%s/%s_look.json" % [out, nm]; g.save_appearance_preset(p, "x"); print("PAL|", nm, "|", g.look_palette())
func _dump(g, tag: String, gw: int) -> void:   ## heights, temperature and water class as the Sample panel reads them, every 4th cell
	var gh: int = g.reference_grid_height(gw, false) if not g.has_method("grid_size") else g.grid_size().y; var o := PackedFloat32Array(); var s0: Dictionary = {}
	for y in range(0, gh, 4):
		for x in range(0, gw, 4):
			var s: Dictionary = g.sample_cell(x, y); if s.is_empty(): continue
			if s0.is_empty(): s0 = s
			o.append(float(s.get("elevation_m", NAN))); o.append(float(s.get("temperature_c", NAN)))
	var f := FileAccess.open("%s/%s_cells.f32" % [out, tag], FileAccess.WRITE); f.store_buffer(o.to_byte_array()); f.close(); print("D|", tag, "|", o.size(), "|", s0.keys())
func k_view(g, nm: String, j: Dictionary, gw: int) -> void:   ## views at the same ground whatever the grid: [name, u, v, zoom of the whole map 768 px wide]
	var gh: int = j.get("gh", 0) if j.has("gh") else g.reference_grid_height(gw, bool(j.get("wrap", false)))
	for v in j["views"]:
		if v.size() > 4 and not nm.begins_with(String(v[4])): continue
		var ppc: float = float(v[3]) * 768.0 / gw; var size := Vector2(gw, gh); var view := Vector2(768, int(round(768.0 * gh / gw)))
		var z: int = maxi(g.lod_level_for_zoom(ppc), int(round(log(gw / 256.0) / log(2.0)))); if v.size() > 5: z += int(v[5])
		var n: int = g.lod_tiles_per_axis(z); var half := view / ppc * 0.5; var mid := (Vector2(v[1], v[2]) * size).clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
		var img := Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8); var a := ((mid - half) / size * n).floor(); var b := ((mid + half) / size * n).floor()
		for row in range(maxi(int(a.y), 0), mini(int(b.y), n - 1) + 1):
			for col in range(maxi(int(a.x), 0), mini(int(b.x), n - 1) + 1):
				var r := Rect2(Vector2(col, row) * size / n, size / n); var at := (r.position - mid + half) * ppc
				if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)): continue
				var im: Image = g.lod_synthesize_tile(z, col, row).get_image(); var to := (at + r.size * ppc).round() - at.round(); im.resize(int(to.x), int(to.y), Image.INTERPOLATE_LANCZOS); img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
		img.save_png("%s/%s_%s_x%s.png" % [out, nm, v[0], str(v[3])]); print("V|", nm, "|", v[0], "|x", v[3], "|z ", z)
