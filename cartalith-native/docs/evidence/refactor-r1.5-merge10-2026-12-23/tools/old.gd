extends SceneTree
## SW-2: an old project opened, saved as it is, generated again and saved.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	for f in [["pop", a[0]], ["presub", a[1]]]:
		var g := WorldGen.new()
		var r: Dictionary = g.project_open(f[1])
		var p: Dictionary = g.get_params()
		print("OLD|", f[0], "|open ", r.get("ok"), "|cover ", p["gen.geology_cover"], " calderas ", p["gen.collapse_below_sea"], " rock ", p["civ.rock_column"], "|", g.get_width(), "x", g.get_height(), "|seed ", r.get("seed"), "|places ", g.get_settlements().size())
		g.project_save_with_documents(a[2] + "/" + f[0] + "_opened.zip", g.project_engine_built_documents())
		g.generate_sized(int(a[3]), 640.0 if f[0] == "pop" else 800.0, g.get_width(), g.get_height())
		print("OLD|", f[0], "|again|places ", g.get_settlements().size())
		g.project_save_with_documents(a[2] + "/" + f[0] + "_again.zip", g.project_engine_built_documents())
	quit()
