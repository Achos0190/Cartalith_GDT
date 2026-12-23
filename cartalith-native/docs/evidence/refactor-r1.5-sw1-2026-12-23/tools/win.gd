extends SceneTree
# SW-1: what stands in a picture's 16-times window, per arm: heights, temperature, water, and the highest change.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var E := {"continentality": 0.0}
	for spec in a:
		var f: PackedStringArray = spec.split(":")
		var base := {}
		for arm in ["today", "order", "craters", "volcanoes", "new"]:
			var g = ClassDB.instantiate("WorldGen")
			var p := {"use_gpu": false, "gen.causal_tail": arm in ["order", "new"], "crater.own_age": arm in ["craters", "new"], "volc.age_weathering": arm in ["volcanoes", "new"]}
			if f[3] != "-":
				var k: PackedStringArray = f[3].split(",")
				var n := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]
				for i in 5: p["world_structure." + n[i]] = float(k[i])
				p["world_structure.enabled"] = true
				p["tect.plates"] = clampi(roundi(4.0 + float(k[1]) * 24.0), 4, 40)
				p["tect.vel"] = float(k[2]) * 2.0
				p["volc.count"] = roundi(float(k[4]) * 60.0)
			g.set_params(p)
			g.generate_sized(int(f[1]), float(f[2]), 2048, g.reference_grid_height(2048, false))
			var c: PackedStringArray = f[4].split(",")
			var hs := []; var t := 0.0; var wet := 0; var diff := 0.0; var worst := 0.0; var at := Vector2i(); var up := 0.0; var warm := 0
			for y in range(int(c[1]) - 48, int(c[1]) + 49):
				for x in range(int(c[0]) - 63, int(c[0]) + 64):
					var s: Dictionary = g.sample_cell(x, y)
					if s.is_empty(): continue
					var h: float = s.get("elevation_m", s.get("height_m", NAN))
					hs.append(h); t += float(s.get("temperature_c", s.get("temperature", NAN)))
					if arm == "today" and hs.size() == 1: print("keys ", s.keys())
					if str(s.get("water", "")) != "" and str(s.get("water", "")) != "land": wet += 1
					var key := Vector2i(x, y)
					if arm == "today": base[key] = h
					else:
						var d: float = h - base.get(key, h); diff += absf(d); up += d
						if absf(d) > absf(worst): worst = d; at = key
			var sum := 0.0
			for h in hs: sum += h
			print("WIN|%s|%s|mean height %.0f m, highest %.0f, lowest %.0f|mean temperature %.2f|water cells %d|moved %.0f m on average (net %+.0f), most %+.0f at %s" % [f[0], arm, sum / hs.size(), hs.max(), hs.min(), t / hs.size(), wet, diff / hs.size(), up / hs.size(), worst, at])
	quit()
