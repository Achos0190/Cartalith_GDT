## Soft-relief study (2026-12-27): frames of the app's own tile route, headless, after `lk.gd` (look lane) and `on_tiles.gd` (C-7's sheets).
## godot --headless --path <project> --script res://em.gd -- <cfg.json>
## cfg: {"dump": dir or "", "draw": dir or "", "size": [w, h], "ext": "png", "worlds": [{"tag","seed","km","planet","knobs":[5] or [],"gw","ice","lat":[n,s] or [],"set":{param: v}}],
##       "looks": [names], "views": {tag: [[name, mid x, mid y, zoom], ...]}, "arms": [{"name","set":{appearance key: value}, "looks": [..] optional}], "time": bool}
## Zoom 1 is the whole map in the frame. A tile drawn at another size than its own is scaled bilinearly, which is what the
## screen does (`lod_tile.gdshader`: TEXTURE_FILTER_LINEAR); "lanczos": true repeats the C-7 sheets' way. View "raster" saves the
## grid raster the app shows below the tiles' entry zoom.
extends SceneTree
const K := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]
var c: Dictionary
var gw := 0

func _init() -> void:
	c = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	for w in c["worlds"]:
		gw = int(w["gw"])
		var g = ClassDB.instantiate("WorldGen")
		var p: Dictionary = {"use_gpu": false}
		if w["planet"]:
			p["world"] = true
		for i in w["knobs"].size():
			p["world_structure." + K[i]] = float(w["knobs"][i])
			p["world_structure.enabled"] = true
		if w["lat"].size() == 2:
			p["climate.lat_n"] = float(w["lat"][0])
			p["climate.lat_s"] = float(w["lat"][1])
		if w["ice"]:
			p["passes.glacial_kg"] = 1.0
			p["passes.glacial_passes"] = 30
		for k in w.get("set", {}):
			p[k] = w["set"][k]
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("FATAL params ", said)
		g.set_quality_tier("Quality")
		var gh: int = g.reference_grid_height(gw, w["planet"])
		print("W|", w["tag"], "|", g.generate_sized(int(w["seed"]), float(w["km"]), gw, gh), "|", gw, "x", gh)
		if c["dump"] != "":
			for n in ["height", "water"]:
				var fa := FileAccess.open("%s/%s_%s.f32" % [c["dump"], w["tag"], n], FileAccess.WRITE)
				fa.store_buffer(g.wl_field(n).to_byte_array())
				fa.close()
			var pts := []
			for q in [[gw / 2, gh / 2], [gw / 4, gh / 4], [3 * gw / 4, gh / 2], [gw / 3, 2 * gh / 3]]:
				var s: Dictionary = g.sample_cell(q[0], q[1])
				pts.append([s["elevation"], s["elevation_m"]])
			var fj := FileAccess.open("%s/%s.json" % [c["dump"], w["tag"]], FileAccess.WRITE)
			fj.store_string(JSON.stringify({"gw": gw, "gh": gh, "km": w["km"], "pts": pts}))
			fj.close()
		if c["draw"] == "":
			continue
		for look in c["looks"]:
			for arm in c["arms"]:
				if arm.has("looks") and not look in arm["looks"]:
					continue
				g.reset_appearance()
				if not g.set_look(look):
					printerr("FATAL look ", look)
				var s: Dictionary = arm["set"]
				if g.set_appearance(s) != s.size():
					printerr("FATAL appearance ", arm)
				g.warm_render_caches()
				g.build_color_texture()  # the app draws the map first; the tiles read what it left behind
				for v in c["views"][w["tag"]]:
					_view(g, "%s/%s_%s_%s_%s.%s" % [c["draw"], w["tag"], "sat" if look.begins_with("Sat") else "nat", v[0], arm["name"], c["ext"]], v, gh)
		g = null
	quit()

func _view(g, path: String, v: Array, gh: int) -> void:
	var img: Image
	if v[0] == "raster":
		img = g.build_color_texture().get_image()
		img.convert(Image.FORMAT_RGB8)
	else:
		var view := Vector2(c["size"][0], c["size"][1])
		var size := Vector2(gw, gh)
		var ppc := minf(view.x / gw, view.y / gh) * float(v[3])
		view = view.min(size * ppc).floor()
		var z: int = maxi(g.lod_level_for_zoom(ppc), 0)
		var n: int = g.lod_tiles_per_axis(z)
		var half := view / ppc * 0.5
		var mid := Vector2(v[1], v[2]).clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
		img = Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8)
		var us := 0
		var cnt := 0
		for row in n:
			for col in n:
				var r := Rect2(Vector2(col, row) * size / n, size / n)
				var at := (r.position - mid + half) * ppc
				if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)):
					continue
				var t0 := Time.get_ticks_usec()
				var t = g.lod_synthesize_tile(z, col, row)
				us += Time.get_ticks_usec() - t0
				cnt += 1
				if t == null:
					printerr("FATAL no tile")
					continue
				var im: Image = t.get_image()
				var to := (at + r.size * ppc).round() - at.round()
				im.resize(int(to.x), int(to.y), Image.INTERPOLATE_LANCZOS if c.get("lanczos", false) else Image.INTERPOLATE_BILINEAR)
				img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
		img.convert(Image.FORMAT_RGB8)
		print("P|", path.get_file(), "|level ", z, "|mid ", mid.x, "|", mid.y, "|ppc ", ppc, "|tiles ", cnt, "|ms/tile ", snappedf(us / 1000.0 / maxi(cnt, 1), 0.1))
	if path.ends_with("png"):
		img.save_png(path)
	else:
		img.save_jpg(path, 0.95)
