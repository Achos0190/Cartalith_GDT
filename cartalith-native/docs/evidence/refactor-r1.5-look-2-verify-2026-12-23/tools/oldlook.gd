## oldlook.gd <save|load> <path>: save the planet's look as the library writes it, or load such a file and draw.
extends SceneTree
func h(b: PackedByteArray) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(b); return c.finish().hex_encode().left(16)
func _init() -> void:
	var a := OS.get_cmdline_user_args(); var g = ClassDB.instantiate("WorldGen")
	g.set_params({"use_gpu": false, "world": true}); g.set_quality_tier("Quality")
	g.generate_sized(20261, 40075.0, 1024, g.reference_grid_height(1024, true)); g.warm_render_caches()
	g.set_look("Natural Vibrant"); g.set_appearance({"svf_strength": 0.7, "shadow_strength": 0.7})
	if a[0] == "save":
		g.save_appearance_preset(a[1], "x"); print("OLDLOOK|saved|", FileAccess.get_file_as_string(a[1]).contains("across_date_line"))
	else:
		print("OLDLOOK|file has the key|", FileAccess.get_file_as_string(a[1]).contains("across_date_line"))
		g.reset_appearance()
		print("OLDLOOK|loaded ", g.load_appearance_preset(a[1]))
	print("OLDLOOK|picture|", h(g.build_color_texture().get_image().get_data()))
	quit()
