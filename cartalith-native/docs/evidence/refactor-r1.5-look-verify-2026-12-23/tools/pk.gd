extends SceneTree
func hh(i: Image) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(i.get_data()); return c.finish().hex_encode().left(10)
func _init() -> void:
	var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false}); g.set_quality_tier("Quality"); g.set_look("Natural Vibrant"); g.generate_sized(810621, 800.0, 1024, 656); g.warm_render_caches()
	var z := 4; var n: int = g.lod_tiles_per_axis(z); var at := []
	for r in n:
		for c in n:
			if at.size() < 4:
				var im: Image = g.lod_synthesize_tile(z, c, r).get_image(); var p := im.get_pixel(im.get_width() / 2, im.get_height() / 2)
				if p.b > p.r * 1.8: at.append([c, r])
	print("sea tiles ", at)
	for pk in [null, 3000.0, 12000.0]:
		if pk != null: g.set_params({"peak_m": pk})
		var im: Image = g.lod_synthesize_tile(z, at[1][0], at[1][1]).get_image(); var m: Image = g.build_color_texture().get_image(); var p := im.get_pixel(im.get_width() / 2, im.get_height() / 2)
		print("PK ", pk, " tile ", hh(im), " middle ", p.to_html(false), " raster ", hh(m))
	quit()
