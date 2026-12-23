extends SceneTree
func _init() -> void:
	for s in [24601, 51203, 912345, 1200, 7, 99, 31415, 4242, 810621, 5, 11, 2718]:
		var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false, "world": true}); g.set_quality_tier("Quality"); g.set_look("Natural Vibrant"); g.generate_sized(s, 40075.0, 1024, 512)
		var land := []; var rows := 0; var near := 0; var wet := 0
		for y in 512:
			var w := []; var e := []
			for k in 6: w.append(float(g.sample_cell(k, y).get("elevation_m", 0.0)) < 0.0); e.append(float(g.sample_cell(1023 - k, y).get("elevation_m", 0.0)) < 0.0)
			if w[0] != e[0]: rows += 1
			# a sea cell at one edge whose nearest land within 4 cells is only across the line
			for side in [[w, e], [e, w]]:
				for k in 4:
					if side[0][k]:
						wet += 1
						if not side[0].slice(0, 6).has(false) and side[1].slice(0, 4 - k).has(false): near += 1
		print("DL|", s, "|rows land|sea over the line ", rows, "|sea cells within 4 of the line ", wet, "|with their coast only across it ", near)
	quit()
