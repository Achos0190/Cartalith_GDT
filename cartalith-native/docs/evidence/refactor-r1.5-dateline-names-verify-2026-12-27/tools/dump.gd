extends SceneTree
## Verifier dump: generates worlds and writes every label list, river, range line, settlement and landmass to JSON,
## plus the drawn-segment check of the map overlay. Run with the base library and the branch's; python compares.
## args: <out dir> <spec>...   spec = r|p:seed:gw:gh:km
var overlay_script

## The overlay's river source is a Node; this forwards the four calls it makes to the engine object.
class Src extends Node:
	var g
	func follow_label_lines() -> Array:
		return g.follow_label_lines()
	func river_label_visible_share(ppc: float) -> float:
		return g.river_label_visible_share(ppc)
	func line_label_layout(p: PackedVector2Array, a: PackedFloat64Array, off: float) -> PackedFloat64Array:
		return g.line_label_layout(p, a, off)
	func line_label_layouts(p: PackedVector2Array, a: PackedFloat64Array, off: float, n: int) -> Array:
		return g.line_label_layouts(p, a, off, n)

func rows_of(g: WorldGen) -> Dictionary:
	var out := {}
	var res: Dictionary = g.labels_generate({"cull": {"on": false}})
	out["counts"] = str(res.get("classes", []))
	out["locks_dropped"] = res.get("locks_dropped", -1)
	out["lines"] = []
	var lines: Array = g.river_label_lines()
	for l in lines:
		out["lines"].append({"key": l["key"], "name": l["name"], "points": pts(l["points"]), "pieces": Array(l["pieces"]), "discharge": l["discharge"]})
	out["rows"] = []
	for r in g.auto_label_list():
		out["rows"].append([r["key"], r["text"], r["class"], r["x"], r["y"], r["hidden"], r.get("size", 0)])
	out["render"] = []
	for r in g.labels_render_list():
		out["render"].append([r.get("key", ""), r.get("text", r.get("name", "")), r.get("x", 0), r.get("y", 0), r.get("locked", false)])
	out["river_rows"] = []
	for r in g.river_name_rows():
		out["river_rows"].append([r["key"], r["text"], r["hidden"]])
	out["follow"] = []
	for f in g.follow_label_lines():
		out["follow"].append({"key": f["key"], "kind": f["kind"], "points": pts(f["points"]), "ax": f["ax"], "ay": f["ay"]})
	out["settle_rows"] = []
	for r in g.settlement_name_rows():
		out["settle_rows"].append([r["key"], r.get("text", ""), r["tid"]])
	out["manager"] = str(g.label_manager_rows()).hash()
	return out

func pts(a) -> Array:
	var out := []
	for p in a:
		out.append([snappedf(p.x, 0.001), snappedf(p.y, 0.001)])
	return out

## A default run (the culler on): which keys are drawn.
func culled(g: WorldGen) -> Array:
	g.labels_generate({})
	var out := []
	for r in g.labels_render_list():
		out.append(r.get("key", ""))
	return out

## The map's own cutting of river rows into drawn stretches, and its own placement: the longest drawn segment and the
## longest step between two glyphs of one name, as shares of the map's width.
func draw_check(g: WorldGen, gw: int, gh: int) -> Dictionary:
	var o = overlay_script.new()
	o._gw = gw
	o._gh = gh
	var rect := Rect2(0, 0, gw * 16.0, gh * 16.0)
	var lines: Array = g.river_label_lines()
	var worst := 0.0
	var raw_jumps := 0
	var stretches := 0
	for row in lines:
		var p: PackedVector2Array = row["points"]
		for i in range(1, p.size()):
			if absf(p[i].x - p[i - 1].x) > gw * 0.5:
				raw_jumps += 1
		for st in o._river_stretches(row, 2.0, rect):
			stretches += 1
			var s: PackedVector2Array = st[0]
			for i in range(1, s.size()):
				worst = maxf(worst, s[i].distance_to(s[i - 1]) / rect.size.x)
	var follow_jumps := 0
	for f in g.follow_label_lines():
		var p: PackedVector2Array = f["points"]
		for i in range(1, p.size()):
			if absf(p[i].x - p[i - 1].x) > gw * 0.5:
				follow_jumps += 1
	var src := Src.new()
	src.g = g
	o._river_source = src
	o._visible_local = rect
	o.size = rect.size
	o.set_line_labels(true, lines)
	o.set_river_names(g.river_name_rows())
	o._river_plan = o._river_plan_begin([] as Array[Rect2], rect)
	var placed := 0
	var glyph_worst := 0.0
	var seam_names := 0
	var span_worst := 0.0
	if not o._river_plan.is_empty():
		for ci in (o._river_plan["cands"] as PackedInt32Array).size():
			o._place_river_label(ci, rect)
		for gl in o._river_glyphs:
			placed += 1
			var a: PackedFloat64Array = gl["glyphs"]
			var minx := INF
			var maxx := -INF
			for k in range(0, a.size(), 3):
				minx = minf(minx, a[k])
				maxx = maxf(maxx, a[k])
				if k >= 3:
					glyph_worst = maxf(glyph_worst, Vector2(a[k], a[k + 1]).distance_to(Vector2(a[k - 3], a[k - 2])) / rect.size.x)
			var bb: Rect2 = gl["row"]["bbox"]
			if bb.position.x <= 3.0 or bb.end.x >= gw - 3.0:
				seam_names += 1
			var span := (maxx - minx) / rect.size.x
			span_worst = maxf(span_worst, span)
	o.free()
	src.free()
	return {"raw_jumps": raw_jumps, "follow_jumps": follow_jumps, "stretches": stretches, "worst_seg": worst, "placed": placed, "glyph_worst": glyph_worst, "placed_at_line": seam_names, "name_span_worst": span_worst}

func world(spec: String) -> Dictionary:
	var f := spec.split(":")
	var g := WorldGen.new()
	g.set_params({"world": f[0] == "p"})
	var gw := int(f[2])
	var gh := int(f[3])
	if not g.generate_sized(int(f[1]), float(f[4]), gw, gh):
		return {"error": "generate"}
	var out := {"spec": spec}
	var h := PackedFloat32Array()
	h.resize(gw * gh)
	for y in gh:
		for x in gw:
			var c: Dictionary = g.sample_cell(x, y)
			h[y * gw + x] = c["elevation_m"]
	out["field"] = h.to_byte_array().hex_encode().md5_text()
	var fb := FileAccess.open(OS.get_cmdline_user_args()[0].path_join(spec.replace(":", "_") + ".f32"), FileAccess.WRITE)
	fb.store_buffer(h.to_byte_array())
	fb.close()
	out["towns"] = []
	for s in g.get_settlements():
		var keys := (s as Dictionary).keys()
		keys.sort()
		var row := []
		for k in keys:
			row.append([k, str(s[k])])
		out["towns"].append(row)
	out["continents"] = []
	for c in g.get_continents():
		var d: Dictionary = c.duplicate()
		out["continents"].append(d)
	out["rivers"] = []
	for r in g.get_rivers(1):
		var p: PackedVector2Array = r["points"]
		out["rivers"].append([r.get("name", ""), r["head_x"], r["head_y"], r["mouth_x"], r["mouth_y"], p.size(), str(p).hash(), str(r["render_points"]).hash(), r["discharge"], p[0].x, p[0].y, p[p.size() - 1].x, p[p.size() - 1].y])
	out["labels"] = rows_of(g)
	out["culled"] = culled(g)
	out["draw"] = draw_check(g, gw, gh)
	return out

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	overlay_script = load("res://map_overlay.gd")
	for i in range(1, a.size()):
		var t := Time.get_ticks_msec()
		var d := world(a[i])
		var file := FileAccess.open(a[0].path_join(a[i].replace(":", "_") + ".json"), FileAccess.WRITE)
		file.store_string(JSON.stringify(d, "", true, true))
		file.close()
		print("dumped %s in %d s; rivers %d lines %d draw %s" % [a[i], (Time.get_ticks_msec() - t) / 1000, d.get("rivers", []).size(), d.get("labels", {}).get("lines", []).size(), str(d.get("draw", {}))])
	quit(0)
