extends SceneTree
func _init() -> void:
	var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false}); g.set_quality_tier("Quality")
	g.generate_sized(5150, 800.0, 1024, g.reference_grid_height(1024, false)); g.warm_render_caches()
	var t := Time.get_ticks_usec()
	for i in 300: g.drawing_key()
	var a := (Time.get_ticks_usec() - t) / 300.0
	t = Time.get_ticks_usec()
	for i in 300: g.set_params({"civ.border_friction": 0.3 + 0.0001 * i})
	var b := (Time.get_ticks_usec() - t) / 300.0
	t = Time.get_ticks_usec()
	for i in 300: g.get_params()
	var c := (Time.get_ticks_usec() - t) / 300.0
	print("COST|drawing_key %.1f us|set_params %.1f us|get_params %.1f us (per call, 1024 cells)" % [a, b, c])
	quit()
