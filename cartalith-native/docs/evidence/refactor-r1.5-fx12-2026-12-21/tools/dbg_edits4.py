"""Scratch-only (C:/cw/fx12dbg): every tilted mark in the P3 fan, landmarks and POIs included."""
import pathlib
f = pathlib.Path("C:/cw/fx12dbg/godot-project/_townpins_probe.gd")
t = f.read_text(encoding="utf-8")
old = """		_p("DBG P3 %s cap=%d twin=%d fan s_a=[%s] keys_with_cap_twin_absent=%s" % [style, cap, ni, ", ".join(fan_dbg), str(not fsa.has(cap) or not fsa.has(ni))])"""
new = old + """
		var ffan: Dictionary = ov._fan(nrect)
		for key in ["lm_a", "poi_a"]:
			var parts := PackedStringArray()
			for kk in (ffan[key] as Dictionary):
				var ang := float(ffan[key][kk])
				if absf(ang) > 0.001:
					var src: Array = ov._landmarks if key == "lm_a" else ov._pois
					var it: Dictionary = src[int(kk)]
					parts.append("%d:%s@(%s,%s)=%.1f" % [int(kk), str(it.get("kind", "?")), str(it.get("x", "?")), str(it.get("y", "?")), rad_to_deg(ang)])
			_p("DBG P3 %s %s nonzero=[%s]" % [style, key, ", ".join(parts)])"""
assert t.count(old) == 1
f.write_text(t.replace(old, new), encoding="utf-8")
print("ok")
