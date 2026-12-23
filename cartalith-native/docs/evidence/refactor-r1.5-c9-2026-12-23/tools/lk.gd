## C-9: pictures by the app own tile route, headless; the look lane script (refactor-r1.5-look-2026-12-23/tools/lk.gd), cfg `views.json`
## godot --headless --path <project> --script res://lk.gd -- <cfg.json>
## cfg: {"worlds": [{"tag","seed","km","knobs":[5 numbers] or []}], "dump": dir or "", "draw": dir or "",
##       "views": {tag: [[name, mid x, mid y, zoom], ...]}, "arms": [{"name","look","set":{appearance key: value}}]}
## A zoom of 1 shows the whole map 768 px wide. `dump` needs the measuring library (`tools/measure_only.patch`: `wl_field`); `draw` uses
## shipped functions only, so the same views are drawn by the library of before and after.
extends SceneTree
const GW := 2048
const VW := 768
const KNOBS := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]

func _init() -> void:
	if not FileAccess.file_exists(OS.get_cmdline_user_args()[0]):
		printerr("FATAL no cfg")
		quit(1)
		return
	var c: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	for w in c["worlds"]:
		var wrap: bool = float(w["km"]) >= 40075.0
		var g = ClassDB.instantiate("WorldGen")
		var p := {"use_gpu": false, "world": wrap}
		var k: Array = w["knobs"]
		if not k.is_empty():
			for i in 5:
				p["world_structure." + KNOBS[i]] = float(k[i])
			p["world_structure.enabled"] = true
			p["tect.plates"] = clampi(roundi(4.0 + float(k[1]) * 24.0), 4, 40)
			p["tect.vel"] = float(k[2]) * 2.0
			p["volc.count"] = roundi(float(k[4]) * 60.0)
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty():
			printerr("FATAL params rejected: ", said)
			quit(1)
			return
		g.set_quality_tier("Quality")
		var gh: int = g.reference_grid_height(GW, wrap)
		g.generate_sized(int(w["seed"]), float(w["km"]), GW, gh)
		g.warm_render_caches()
		print("W|", w["tag"], "|", GW, "x", gh, "|km ", w["km"], "|causal ", g.get_params().get("gen.causal_tail"), "|peak ", g.get_params().get("peak_m"), "|levels ", g.lod_max_level())
		if c["dump"] != "":
			for n in ["height", "temp", "rain", "water", "lake"]:
				var fa := FileAccess.open("%s/%s_%s.f32" % [c["dump"], w["tag"], n], FileAccess.WRITE)
				fa.store_buffer(g.wl_field(n).to_byte_array())
				fa.close()
			var fj := FileAccess.open("%s/%s.json" % [c["dump"], w["tag"]], FileAccess.WRITE)
			fj.store_string(JSON.stringify({"gh": gh, "peak": g.get_params().get("peak_m"), "km": w["km"]}))
			fj.close()
		if c["draw"] == "":
			continue
		for arm in c["arms"]:
			g.reset_appearance()
			if not g.set_look(arm["look"]):
				printerr("FATAL look ", arm["look"])
				quit(1)
				return
			var n: int = g.set_appearance(arm.get("set", {}))
			if n != arm.get("set", {}).size():
				printerr("FATAL appearance ", arm, " applied ", n)
				quit(1)
				return
			if arm.has("ramps"):  # colour ramps by name, through a saved look: a proposal drawn without a build
				var path := "C:/cw/look_run/appdata/arm.json"
				g.save_appearance_preset(path, "arm")
				var txt := FileAccess.get_file_as_string(path)  # as text: a JSON round trip would turn the whole numbers into floats
				for rn in arm["ramps"]:
					var re := RegEx.create_from_string("\"" + rn + "\"\\s*:\\s*\\[\\s*\\[[^\\]]*\\]\\s*,\\s*\\[[^\\]]*\\]\\s*,\\s*\\[[^\\]]*\\]\\s*\\]")
					if re.search_all(txt).size() != 1:
						printerr("FATAL no ramp ", rn)
						quit(1)
						return
					txt = re.sub(txt, "\"" + rn + "\": " + JSON.stringify(arm["ramps"][rn]))
				var fw := FileAccess.open(path, FileAccess.WRITE)
				fw.store_string(txt)
				fw.close()
				if not g.load_appearance_preset(path):
					printerr("FATAL preset")
					quit(1)
					return
			for v in c["views"][w["tag"]]:
				_view(g, "%s/%s_%s_%s.png" % [c["draw"], w["tag"], v[0], arm["name"]], Vector2(v[1], v[2]), float(v[3]) * VW / GW, Vector2(VW, int(round(VW * float(gh) / GW))), gh)
		g = null
	quit()

## The frame of `view` pixels around `mid` (cells) at `ppc` pixels a cell, stitched from the tiles of the level the map would use, never
## below level 3, where one tile pixel is one cell (the app draws its grid raster below that).
func _view(g, path: String, mid: Vector2, ppc: float, view: Vector2, gh: int) -> void:
	var size := Vector2(GW, gh)
	var z: int = maxi(g.lod_level_for_zoom(ppc), 3)
	var n: int = g.lod_tiles_per_axis(z)
	var half := view / ppc * 0.5
	mid = mid.clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
	var img := Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8)
	var a := ((mid - half) / size * n).floor()
	var b := ((mid + half) / size * n).floor()
	var us := 0
	var cnt := 0
	for row in range(maxi(int(a.y), 0), mini(int(b.y), n - 1) + 1):
		for col in range(maxi(int(a.x), 0), mini(int(b.x), n - 1) + 1):
			var r := Rect2(Vector2(col, row) * size / n, size / n)
			var at := (r.position - mid + half) * ppc
			if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)):
				continue
			var t0 := Time.get_ticks_usec()
			var t = g.lod_synthesize_tile(z, col, row)
			us += Time.get_ticks_usec() - t0
			cnt += 1
			if t == null:
				continue
			var im: Image = t.get_image()
			var to := (at + r.size * ppc).round() - at.round()
			im.resize(int(to.x), int(to.y), Image.INTERPOLATE_LANCZOS)
			img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
	img.save_png(path)
	print("P|", path.get_file(), "|level ", z, "|mid ", mid.x, " ", mid.y, "|ppc ", ppc, "|ms/tile ", snappedf(us / 1000.0 / maxi(cnt, 1), 0.1), "|tiles ", cnt)
