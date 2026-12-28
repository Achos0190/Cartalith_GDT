extends SceneTree
func _init() -> void:
	var out := "C:/cw/e2v/out"
	var g = ClassDB.instantiate("WorldGen")
	g.set_params({"use_gpu": false})
	g.set_quality_tier("Quality")
	g.generate_sized(90017, 300.0, 256, 164)
	g.set_look("Natural Vibrant")
	print("load old look ", g.load_appearance_preset(out + "/nv_old.json"), " snow_form ", g.get_appearance().get("snow_form"), " exag ", g.get_appearance().get("exag"))
	g.reset_appearance(); g.set_look("Natural Vibrant")
	print("after reset + set_look: snow_form ", g.get_appearance().get("snow_form"))
	print("tunables ", JSON.stringify(g.list_appearance_tunables()).substr(0, 200))
	quit()
