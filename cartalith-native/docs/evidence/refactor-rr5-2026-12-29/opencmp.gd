extends SceneTree
## Scratch probe: opens each project and dumps what it shows, for two libraries to be compared.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out := a[0]
	for i in range(1, a.size()):
		var g := WorldGen.new()
		var o: Dictionary = g.project_open(a[i])
		var d := {"open": o, "sea": g.get_sea_level() if g.has_method("get_sea_level") else null, "world": g.get_world_name()}
		var t: Array = g.get_settlements()
		d["settlements"] = t
		d["details"] = range(t.size()).map(func(k: int) -> Variant: return g.civ_settlement_details(k))
		d["garrison"] = t.map(func(s: Dictionary) -> Variant: return g.civ_settlement_garrison(int(s.get("tid", s.get("id", 0))), 0))
		d["rivers"] = g.get_rivers(1)
		d["roads"] = g.get_roads()
		d["labels"] = g.label_list()
		d["labels_drawn"] = g.labels_render_list()
		d["jp"] = g.jp_options()
		d["params"] = g.get_params()
		var cells := []
		for y in range(0, g.get_height(), 2):
			for x in range(0, g.get_width(), 2):
				cells.append(g.sample_cell(x, y))
		d["cells"] = cells
		var img := []
		var tex: Variant = g.build_color_texture()
		img.append("none" if tex == null or tex.get_image() == null else tex.get_image().get_data().hex_encode().sha256_text())
		d["tiles"] = img
		for k in d:
			var s := var_to_str(d[k])
			var f := FileAccess.open(out.path_join("%s.%s.txt" % [a[i].get_file(), k]), FileAccess.WRITE)
			f.store_string(s)
			print(a[i].get_file(), " ", k, " ", s.length(), " ", s.sha256_text().left(16))
	quit(0)
