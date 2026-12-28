# Verifier 2: snow frames. args: cfg.json. Arms: before (the relief before D), D (snow_form 0), mend (as built).
extends SceneTree
const K := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]
var gw := 0
var gh := 0
var out := "C:/cw/e2v/fr0"

func _init() -> void:
	var c: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	for w in c["worlds"]:
		gw = int(w["gw"])
		var g = ClassDB.instantiate("WorldGen")
		var p: Dictionary = {"use_gpu": false}
		var kn: Array = w.get("knobs", [])
		for i in kn.size():
			p["world_structure." + K[i]] = float(kn[i])
			p["world_structure.enabled"] = true
		if w.has("lat"):
			p["climate.lat_n"] = float(w["lat"][0])
			p["climate.lat_s"] = float(w["lat"][1])
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("FATAL params ", said)
		g.set_quality_tier("Quality")
		gh = g.reference_grid_height(gw, false)
		print("W|", w["tag"], "|", g.generate_sized(int(w["seed"]), float(w["km"]), gw, gh), "|", gw, "x", gh)
		for look in c["looks"]:
			var short := "sat" if look.begins_with("Sat") else "nat"
			var rast := {}
			for arm in ["D", "mend"]:
				g.reset_appearance()
				if not g.set_look(look):
					printerr("FATAL look")
				var s := {}
				if arm == "before":
					s = {"exag": 3.4, "tile_meso_match": 0.0, "zoom_detail_hold": 0.0, "snow_form": 0.0}
					if short == "sat":
						s["land_tone_contrast"] = 0.5
				elif arm == "D":
					s = {"snow_form": 0.0}
				s["local_contrast"] = 0.0
				if not s.is_empty() and g.set_appearance(s) != s.size():
					printerr("FATAL appearance")
				g.warm_render_caches()
				var img: Image = g.build_color_texture().get_image()
				img.convert(Image.FORMAT_RGB8)
				img.save_png("%s/%s_%s_%s_raster.png" % [out, w["tag"], short, arm])
				rast[arm] = img
				if arm != "before":
					print("E|", g.export_raster_png("%s/%s_%s_%s_export.png" % [out, w["tag"], short, arm], int(c.get("export", 4096)), false))
			# where the steep snow is: the 32-cell window of the map with most pixels the mend moves
			if not w.has("at"):
				var a: PackedByteArray = rast["D"].get_data()
				var b: PackedByteArray = rast["mend"].get_data()
				var W: int = rast["D"].get_width()
				var bins := {}
				for i in range(0, a.size(), 3):
					if absi(a[i] - b[i]) + absi(a[i + 1] - b[i + 1]) + absi(a[i + 2] - b[i + 2]) > 6:
						var px := i / 3
						var key := Vector2i((px % W) / 16, (px / W) / 16)
						bins[key] = bins.get(key, 0) + 1
				var best := Vector2i(-1, -1)
				var bn := 0
				for key in bins:
					if bins[key] > bn:
						bn = bins[key]
						best = key
				if best.x < 0:
					print("NOSNOW|", w["tag"], "|", short)
					continue
				w["at"] = [(best.x * 16 + 8) * float(gw) / W, (best.y * 16 + 8) * float(gh) / rast["D"].get_height()]
				print("PLACE|", w["tag"], "|", w["at"], "|", bn, " of 256 px moved")
			for arm in ["D", "mend"]:
				g.reset_appearance()
				g.set_look(look)
				var s := {}
				if arm == "before":
					s = {"exag": 3.4, "tile_meso_match": 0.0, "zoom_detail_hold": 0.0, "snow_form": 0.0}
					if short == "sat":
						s["land_tone_contrast"] = 0.5
				elif arm == "D":
					s = {"snow_form": 0.0}
				s["local_contrast"] = 0.0
				g.set_appearance(s)
				g.warm_render_caches()
				g.build_color_texture()
				for zm in c["zooms"]:
					_view(g, "%s/%s_%s_%s_z%d.png" % [out, w["tag"], short, arm, int(zm)], w["at"], float(zm))
		g = null
	quit()

func _view(g, path: String, m: Array, zoom: float) -> void:
	var view := Vector2(640, 416)
	var size := Vector2(gw, gh)
	var ppc := minf(view.x / gw, view.y / gh) * zoom
	view = view.min(size * ppc).floor()
	var z: int = maxi(g.lod_level_for_zoom(ppc), 0)
	var n: int = g.lod_tiles_per_axis(z)
	var half := view / ppc * 0.5
	var mid := Vector2(m[0], m[1]).clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
	var img := Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8)
	var xs := []
	var ys := []
	for row in n:
		for col in n:
			var r := Rect2(Vector2(col, row) * size / n, size / n)
			var at := (r.position - mid + half) * ppc
			if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)):
				continue
			var t = g.lod_synthesize_tile(z, col, row)
			if t == null:
				printerr("FATAL no tile")
				continue
			var im: Image = t.get_image()
			var to := (at + r.size * ppc).round() - at.round()
			im.resize(int(to.x), int(to.y), Image.INTERPOLATE_BILINEAR)
			img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
			if not int(round(at.x)) in xs:
				xs.append(int(round(at.x)))
			if not int(round(at.y)) in ys:
				ys.append(int(round(at.y)))
	img.convert(Image.FORMAT_RGB8)
	img.save_png(path)
	print("P|", path.get_file(), "|level ", z, "|ppc ", ppc, "|mid ", mid.x, " ", mid.y, "|xs ", xs, "|ys ", ys)
