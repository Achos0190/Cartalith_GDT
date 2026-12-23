## dl2.gd (2026-12-23, verifier): whole-map raster and whole map from level-3 tiles, per world and look, by whatever library the project copy holds.
## godot --headless --path <copy>/godot-project --script res://dl2.gd -- <spec.json>
## spec: {"out": dir, "worlds":[{"tag","seed","km","gw"}], "arms":[{"name","look","set":{}}], "z": 3}
## Prints `H|kind|world_arm|WxH|md5` and saves PNGs; `D|tag|rows|...` for the date-line positive control (sea cells whose nearest land within 4 cells is only across the line).
extends SceneTree
func h(b: PackedByteArray) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(b); return c.finish().hex_encode().left(16)
func _init() -> void:
	var c: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	var out: String = c["out"]; DirAccess.make_dir_recursive_absolute(out)
	for w in c["worlds"]:
		var wrap: bool = float(w["km"]) >= 40075.0; var gw: int = int(w["gw"])
		var g = ClassDB.instantiate("WorldGen")
		g.set_params({"use_gpu": false, "world": wrap}); g.set_quality_tier("Quality")
		var gh: int = g.reference_grid_height(gw, wrap)
		g.generate_sized(int(w["seed"]), float(w["km"]), gw, gh)
		g.warm_render_caches()
		print("W|", w["tag"], "|", gw, "x", gh, "|km ", w["km"])
		if wrap:
			var rows := 0; var near := 0
			for y in gh:
				var wl := []; var el := []
				for k in 6:
					wl.append(float(g.sample_cell(k, y).get("elevation_m", 0.0)) < 0.0); el.append(float(g.sample_cell(gw - 1 - k, y).get("elevation_m", 0.0)) < 0.0)
				if wl[0] != el[0]: rows += 1
				for side in [[wl, el], [el, wl]]:
					for k in 4:
						if side[0][k] and not side[0].slice(0, 6).has(false) and side[1].slice(0, 4 - k).has(false): near += 1
			print("D|", w["tag"], "|rows land vs sea over the line ", rows, "|sea cells with their coast only across it ", near)
		for a in c["arms"]:
			g.reset_appearance(); g.set_quality_tier("Quality")
			if not g.set_look(a["look"]): printerr("FATAL look ", a["look"]); quit(1); return
			var sets: Dictionary = a.get("set", {})
			var n: int = g.set_appearance(sets)
			if n != sets.size(): print("SETBAD ", a["name"], " applied ", n, " of ", sets.size())
			var nm := "%s_%s" % [w["tag"], a["name"]]
			var im: Image = g.build_color_texture().get_image()
			im.save_png("%s/%s_raster.png" % [out, nm]); print("H|raster|", nm, "|", im.get_width(), "x", im.get_height(), "|", h(im.get_data()))
			var z: int = int(c.get("z", 3)); var tn: int = g.lod_tiles_per_axis(z); var img: Image = null
			for r in tn:
				for q in tn:
					var t = g.lod_synthesize_tile(z, q, r)
					if t == null: continue
					var ti: Image = t.get_image()
					if img == null: img = Image.create(ti.get_width() * tn, ti.get_height() * tn, false, Image.FORMAT_RGBA8)
					img.blit_rect(ti, Rect2i(Vector2i.ZERO, ti.get_size()), Vector2i(q * ti.get_width(), r * ti.get_height()))
			img.save_png("%s/%s_tiles.png" % [out, nm]); print("H|tiles|", nm, "|", img.get_width(), "x", img.get_height(), "|", h(img.get_data()))
		g = null
	quit()
