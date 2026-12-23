extends SceneTree
func hh(i: Image) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(i.get_data()); return c.finish().hex_encode().left(16)
func _init() -> void:
	var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false}); g.set_quality_tier("Quality"); g.generate_sized(24601, 150.0, 512, g.reference_grid_height(512, false)); g.warm_render_caches()
	for f in ["r15_NaturalVibrant", "r15_Satelliterelief"]:
		print("SV ", f, " loads ", g.load_appearance_preset("C:/cw/lkv/o0/%s_look.json" % f), " ", hh(g.build_color_texture().get_image()))
	quit()
