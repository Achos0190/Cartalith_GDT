extends SceneTree
## TEMPORARY TL-5 experiment (not committed): make = generate, freeze all, save; check = open, check frozen towns.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out: String = a[1]
	var wg: WorldGen = WorldGen.new()
	if a[2] == "make":
		if a.size() > 3 and a[3] == "nosnap":
			print("TL5 set_params ", str(wg.set_params({"urban_snap_inputs": false})).left(80))
		wg.generate_sized(int(a[0]), 800.0, 384, 288)
		var n := wg.get_settlements().size()
		var frozen := 0
		for i in n:
			if wg.town_freeze(i): frozen += 1
		print("TL5 settlements %d frozen %d" % [n, frozen])
		var r: Dictionary = wg.project_save(out)
		print("TL5 save ", r.get("ok"), " ", r.get("error"))
		wg = WorldGen.new()
	var o: Dictionary = wg.project_open(out)
	print("TL5 open ok=", o.get("ok"))
	var c2: Dictionary = wg.towns_check_all()
	print("TL5 check: count %s unchanged %s rounding %s changed %s damaged %s" % [c2.count, c2.unchanged, c2.rounding, c2.changed, c2.damaged])
	for row in c2.rows:
		if row.verdict != "unchanged": print("TL5 row ", row.index, " ", row.name, " ", row.verdict, " ", row.reasons, " ", str(row.detail).left(300))
	quit(0)
