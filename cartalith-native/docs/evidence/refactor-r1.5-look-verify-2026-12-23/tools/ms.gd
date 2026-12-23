extends SceneTree
func _init() -> void:
	for w in [[810621, 800.0], [810621, 40075.0]]:
		var g = ClassDB.instantiate("WorldGen"); var wr: bool = w[1] >= 40075.0; g.set_params({"use_gpu": false, "world": wr}); g.set_quality_tier("Quality"); g.set_look("Natural Vibrant"); g.generate_sized(w[0], w[1], 1024, g.reference_grid_height(1024, wr)); g.warm_render_caches()
		for z in 3: g.lod_synthesize_tile(4 + z, 3, 3)
		var s := ""
		for k in 12: s += str(g.measure_section(40.0 + k * 60, 60.0 + k * 20, 700.0 - k * 30, 400.0 + k * 5, 121))
		print("MS|", w[1], "|section ", s.md5_text(), " len ", s.length())
		g.measure_begin(); for p in [[100, 100], [300, 180], [420, 400], [100, 380]]: g.measure_add_point(float(p[0]), float(p[1]))
		var P := PackedVector2Array([Vector2(100, 100), Vector2(300, 180), Vector2(420, 400), Vector2(100, 380)])
		print("MS|", w[1], "|chain ", str(g.measure_result()).md5_text(), "|area ", str(g.measure_area(P)).md5_text(), "|radius ", str(g.measure_radius(100, 100, 300, 180)).md5_text(), "|vertical ", str(g.measure_vertical(100, 100, 300, 180)).md5_text())
		for v in ["elevation", "slope", "flow", "biomes", "temp"]:
			var t = g.build_debug_texture(v); print("MS|", w[1], "|layer ", v, " ", t.get_image().get_data().hex_encode().md5_text() if t != null else "none")
		g.export_heightmap_png("C:/cw/lkv/hm.png", 2048); print("MS|", w[1], "|heightmap file ", FileAccess.get_md5("C:/cw/lkv/hm.png"))
	quit()
