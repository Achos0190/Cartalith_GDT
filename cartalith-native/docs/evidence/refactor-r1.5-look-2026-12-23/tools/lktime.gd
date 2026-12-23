## Drawing time (2026-12-23): the whole map (`build_color_texture`) and 12 tiles of x4 and x16, each `N` times, on an 800 km map and a planet.
extends SceneTree
func _init() -> void:
	for w in [[810621, 800.0, false], [810621, 40075.0, true]]:
		var g = ClassDB.instantiate("WorldGen")
		g.set_params({"use_gpu": false, "world": w[2]})
		g.set_quality_tier("Quality")
		g.set_look("Natural Vibrant")
		g.generate_sized(w[0], w[1], 2048, g.reference_grid_height(2048, w[2]))
		g.warm_render_caches()
		var a := []
		for i in 6:  # the first is a warm-up; a changed value makes each a real draw, never a cached one
			g.set_appearance({"sun_alt_deg": 45.0 + i * 0.01})
			var t0 := Time.get_ticks_usec()
			g.build_color_texture()
			if i > 0:
				a.append((Time.get_ticks_usec() - t0) / 1000.0)
		a.sort()
		var b := []
		for z in [4, 6]:
			var n: int = g.lod_tiles_per_axis(z)
			g.lod_synthesize_tile(z, 0, 0)
			for k in 36:
				var t0 := Time.get_ticks_usec()
				g.lod_synthesize_tile(z, n / 4 + k % 6, n / 3 + k / 6)
				b.append((Time.get_ticks_usec() - t0) / 1000.0)
		b.sort()
		print("T|", w[1], "|whole ms median ", a[2], " (", a[0], "..", a[4], ")|tile ms median ", b[36], " (", b[0], "..", b[71], ")")
		g = null
	quit()
