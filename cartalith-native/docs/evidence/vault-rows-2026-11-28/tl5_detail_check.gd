extends SceneTree
## Shows the check report's `detail` on a real "changed": opens the frozen seed-483920 world and flips a rule so some towns lay out differently.
func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var wg: WorldGen = WorldGen.new()
	var o: Dictionary = wg.project_open(a[0])
	print("TL5D open ", o.get("ok"))
	var c0: Dictionary = wg.towns_check_all()
	print("TL5D baseline: unchanged %s rounding %s changed %s" % [c0.unchanged, c0.rounding, c0.changed])
	var rr = wg.set_params({a[1]: a[2] == "true"})
	print("TL5D set_params ", str(rr).left(120))
	var c: Dictionary = wg.towns_check_all()
	print("TL5D after flip: unchanged %s rounding %s changed %s" % [c.unchanged, c.rounding, c.changed])
	var n := 0
	for row in c.rows:
		if row.verdict != "unchanged" and n < 4:
			n += 1
			print("TL5D row ", row.name, " ", row.verdict, " reasons=", row.reasons, " detail=", row.detail)
	quit(0)
