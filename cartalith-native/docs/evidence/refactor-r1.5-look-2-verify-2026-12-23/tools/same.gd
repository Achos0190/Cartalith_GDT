extends SceneTree
func _init() -> void:
	var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false}); g.set_quality_tier("Quality")
	g.generate_sized(5150, 800.0, 256, g.reference_grid_height(256, false)); g.warm_render_caches()
	var p: Dictionary = g.get_params()
	var k0: String = g.drawing_key()
	for k in ["peak_m", "civ.border_friction", "climate.lapse_rate", "planet.g", "tect.plates", "stream.k"]:
		g.set_params({k: p[k]})
		var k1: String = g.drawing_key()
		print("SAME|", k, "|written with its own value|key moved ", k1 != k0)
		k0 = k1
	g.set_params(p)
	var k2: String = g.drawing_key(); print("SAME|all params written back unchanged|key moved ", k2 != k0); k0 = k2
	g.reset_params()
	var k3: String = g.drawing_key(); print("SAME|reset_params (first, may change values)|key moved ", k3 != k0); k0 = k3
	g.reset_params()
	var k4: String = g.drawing_key(); print("SAME|reset_params again (nothing changes)|key moved ", k4 != k0)
	quit()
