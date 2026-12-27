extends SceneTree
## How often two towns of one world share a name, and how often inside the "same name nearby" radius max(3, gw/90).
## -- --gw N --km N --seeds a,b
func _arg(n: String, d: String) -> String:
	var a := OS.get_cmdline_user_args()
	var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func _init() -> void:
	var gw := int(_arg("--gw", "256"))
	var radius := maxf(3.0, gw / 90.0)
	var towns := 0
	var any := 0
	var near := 0
	var closest := 1e9
	for s in _arg("--seeds", "99").split(","):
		var g := WorldGen.new()
		g.set_params({"tect.plates": 9})
		g.generate_sized(int(s), float(_arg("--km", "800")), gw, gw * 164 / 256)
		var t: Array = g.get_settlements()
		towns += t.size()
		for i in t.size():
			for j in range(i + 1, t.size()):
				if t[i]["name"] == t[j]["name"]:
					var d := Vector2(t[i]["x"] - t[j]["x"], t[i]["y"] - t[j]["y"]).length()
					any += 1
					closest = minf(closest, d)
					if d < radius:
						near += 1
	print("RESULT dups gw %d: towns %d, same-name pairs %d, inside %.1f cells %d, closest %.1f cells" % [gw, towns, any, radius, near, closest])
	quit(0)
