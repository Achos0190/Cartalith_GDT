## draw_key_probe.gd (small-a, 2026-12-24; the look-2 verifier's keys.gd, unchanged but for this header): for EVERY parameter, write a different value to a finished world without a Generate and read three things:
## (a) did `drawing_key` move (the shell then draws the map again), (b) did the whole-map picture move, (c) did a few tiles move.
## A key that moves with no picture change is a redundant redraw (2 s each); a picture that moves with the key still is an old map left standing.
## godot --headless --path <copy>/godot-project --script res://draw_key_probe.gd -- <out.txt> [gw] [km] [seed]
## Exit: COUNTS must read `pic only (STALE)` 0 (a picture moved with the key standing: an old map left on screen) and `key only`
## no more than the one parameter the three sampled tiles cannot see (`passes.glacial_snowline`, ice terms are gated on the look).
extends SceneTree
func h(b: PackedByteArray) -> String:
	var c := HashingContext.new(); c.start(HashingContext.HASH_MD5); c.update(b); return c.finish().hex_encode().left(12)
func pic(g) -> String:
	var s: String = h(g.build_color_texture().get_image().get_data())
	var z := 4; var n: int = g.lod_tiles_per_axis(z); var b := PackedByteArray()
	for q in 3:
		var t = g.lod_synthesize_tile(z, (q * 5 + 1) % n, (q * 3 + 4) % n)
		if t != null: b.append_array(t.get_image().get_data())
	return s + "/" + h(b)
func _init() -> void:
	var a := OS.get_cmdline_user_args(); var out := FileAccess.open(a[0], FileAccess.WRITE)
	var gw := int(a[1]) if a.size() > 1 else 512; var km := float(a[2]) if a.size() > 2 else 800.0; var sd := int(a[3]) if a.size() > 3 else 5150
	var g = ClassDB.instantiate("WorldGen"); g.set_params({"use_gpu": false}); g.set_quality_tier("Quality")
	g.generate_sized(sd, km, gw, g.reference_grid_height(gw, false)); g.warm_render_caches()
	var info: Dictionary = g.get_param_info(); var orig: Dictionary = g.get_params()
	var k0: String = g.drawing_key(); var p0 := pic(g)
	out.store_line("BASE key %s pic %s params %d" % [k0.length(), p0, info.size()])
	var keys := info.keys(); keys.sort()
	var counts := {"key+pic": 0, "key only": 0, "pic only (STALE)": 0, "neither": 0, "refused": 0}
	for k in keys:
		var inf: Dictionary = info[k]; var v0 = orig.get(k)
		if v0 == null: continue
		var nv = v0
		match String(inf.get("type", "")):
			"bool": nv = not bool(v0)
			"int": nv = int(v0) + maxi(1, int(float(inf.get("step", 1)))); if nv > int(inf["max"]): nv = int(v0) - maxi(1, int(float(inf.get("step", 1))))
			_:
				var span: float = float(inf["max"]) - float(inf["min"]); nv = float(v0) + span * 0.2
				if nv > float(inf["max"]): nv = float(v0) - span * 0.2
		var r: Dictionary = g.set_params({k: nv})
		var refused: bool = (r.get("rejected", []) as Array).has(k)
		var k1: String = g.drawing_key(); var p1 := pic(g)
		var km_ := k1 != k0; var pm := p1 != p0
		var cls := "refused" if refused else ("key+pic" if km_ and pm else ("key only" if km_ else ("pic only (STALE)" if pm else "neither")))
		counts[cls] += 1
		out.store_line("%s|%s|%s -> %s|%s" % [cls, k, str(v0), str(nv), "key moved" if km_ else ""])
		g.set_params(orig)
		var k2: String = g.drawing_key()
		if k2 != k0: out.store_line("  NOTE restore: key differs after writing every original back (%s)" % k); k0 = k2; p0 = pic(g)
	out.store_line("COUNTS %s" % JSON.stringify(counts))
	out.close(); quit()
