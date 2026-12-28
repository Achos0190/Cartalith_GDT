## The pictures for the before/after sheet and for the colours of the two finds, headless: what the map's own renderer draws (without labels, icons and roads).
## sheet.gd <out> <arm> <spec|x,y,zoom> ...    spec = seed:km:planet:archetype:cells; x,y the cell in the middle of the close-up, zoom the tile level
extends SceneTree
const KNOBS := {"earth": [0.30, 0.50, 0.60, 0.60, 0.20], "volcanic": [0.05, 1.00, 0.90, 0.80, 1.00], "archipelago": [0.15, 0.90, 0.80, 0.30, 0.50], "rift": [0.40, 0.35, 0.75, 0.55, 0.30]}
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var t = load("res://style_presets.gd")
	for spec in a.slice(2):
		var s := spec.split("|")
		var f := s[0].split(":")
		var g = ClassDB.instantiate("WorldGen")
		g.set_quality_tier("Quality")
		var p := {"use_gpu": false, "world_structure.enabled": f[3] != "classic"}
		if f[3] != "classic":
			var k: Array = KNOBS[f[3]]
			p.merge({"world_structure.continentality": k[0], "world_structure.fragmentation": k[1], "world_structure.tectonic_energy": k[2], "world_structure.ocean_depth": k[3], "world_structure.hotspot_density": k[4]})
		g.set_params(p)
		print("MADE ", spec, " ", g.generate_sized(int(f[0]), float(f[1]), int(f[4]), g.reference_grid_height(int(f[4]), false)))
		g.recompute_civilisation()
		for st in t.STYLE_PRESETS:
			if st[0] != "Natural Vibrant" and st[0] != "Satellite relief" and st[0] != "Satellite":
				continue
			var npr: Dictionary = t.STYLE_MANAGED.duplicate()
			npr.merge(st[2], true)
			g.set_look(st[1])
			g.set_npr(npr)
			g.set_appearance(st[3] if st.size() > 3 else {})
			g.load_ramp_preset(st[4] if st.size() > 4 else "Earth")
			g.warm_render_caches()
			var tag := "%s/%s.%s.%s" % [a[0], f[0], String(st[0]).get_slice(" ", 0), a[1]]
			g.build_color_texture().get_image().save_png(tag + ".map.png")
			for at in s.slice(1):
				var c := at.split(",")
				var z := int(c[2])
				var n: int = g.lod_tiles_per_axis(z)
				# Two tiles by two round the middle.
				var u: float = float(c[0]) / g.get_width() * n
				var v: float = float(c[1]) / g.get_height() * n
				var x0 := clampi(roundi(u) - 1, 0, n - 2)
				var y0 := clampi(roundi(v) - 1, 0, n - 2)
				var im: Image = null
				for dy in 2:
					for dx in 2:
						var q: Image = g.lod_synthesize_tile(z, x0 + dx, y0 + dy).get_image()
						q.convert(Image.FORMAT_RGBA8)
						if im == null:
							im = Image.create(q.get_width() * 2, q.get_height() * 2, false, Image.FORMAT_RGBA8)
						im.blit_rect(q, Rect2i(Vector2i.ZERO, q.get_size()), Vector2i(dx, dy) * q.get_size())
				im.save_png("%s.close%s.png" % [tag, c[0]])
				print("CLOSE ", tag.get_file(), " tiles ", x0, ",", y0, " of ", n, " covers cells ", x0 * g.get_width() / float(n), "..", (x0 + 2) * g.get_width() / float(n), " x ", y0 * g.get_height() / float(n), "..", (y0 + 2) * g.get_height() / float(n), " picture ", im.get_size())
	print("driver done")
	quit()
