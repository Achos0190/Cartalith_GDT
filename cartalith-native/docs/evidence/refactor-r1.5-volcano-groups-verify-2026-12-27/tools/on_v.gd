## The checker's own driver of the app's library, headless. The scratch library (`dll.py`) reads the four switches from V_ON when a WorldGen is made (l h c) or a look is read (s).
## -- styles <out> <spec> <x,y,zoom;...> | recover <out> <spec> ... | hand <out> <spec> | old <out> <archive> ...     spec = seed:km:planet:archetype:cells
extends SceneTree
const KNOBS := {"earth": [0.30, 0.50, 0.60, 0.60, 0.20], "volcanic": [0.05, 1.00, 0.90, 0.80, 1.00], "archipelago": [0.15, 0.90, 0.80, 0.30, 0.50], "rift": [0.40, 0.35, 0.75, 0.55, 0.30]}
var out := ""
var KNOBS_NOW := -1.0

func _world(f: PackedStringArray, on: String):
	OS.set_environment("V_ON", on)
	var g = ClassDB.instantiate("WorldGen")
	var p := {"use_gpu": false, "world_structure.enabled": f[3] != "classic"}
	if f[3] != "classic":
		var k: Array = KNOBS[f[3]]
		p.merge({"world_structure.continentality": k[0], "world_structure.fragmentation": k[1], "world_structure.tectonic_energy": k[2], "world_structure.ocean_depth": k[3] if KNOBS_NOW < 0.0 else KNOBS_NOW, "world_structure.hotspot_density": k[4]})
	if f[2] == "1":
		p["world"] = true
	var said: Dictionary = g.set_params(p)
	if not said["rejected"].is_empty() or not said["clamped"].is_empty():
		print("BAD params ", said)
	g.set_quality_tier("Quality")
	print("made ", ":".join(f), " V_ON ", on, " ", g.generate_sized(int(f[0]), float(f[1]), int(f[4]), g.reference_grid_height(int(f[4]), f[2] == "1")))
	return g

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	out = a[1]
	match a[0]:
		"styles": _styles(a[2].split(":"), a[3])
		"agree": _agree(a[2].split(":"), a.slice(3))
		"recover":
			for s in a.slice(2): _recover(s.split(":"))
		"specks": _specks(a[2].split(":"), a.slice(3))
		"slider": _slider(a[2].split(":"), a.slice(3))
		"sea": _sea(a[2].split(":"), a.slice(3))
		"readers": _readers(a[2], a.slice(3))
		"record": _record(a[2].split(":"), a[3], a[4], a[5])
		"boxes":
			for f in a.slice(2): _boxes(f)
		"preview":
			for f in a.slice(2): _preview(f.split(":"))
		"hand": _hand(a[2].split(":"))
		"old":
			for s in a.slice(2): _old(s)
	print("driver done")
	quit()

func _mosaic(g, z: int, three: bool) -> Image:
	var n: int = g.lod_tiles_per_axis(z)
	var im: Image = null
	for row in n:
		for col in n:
			var t: Image
			if three:
				t = g.view3d_tile(z, col, row)["rgba"]
			else:
				t = g.lod_synthesize_tile(z, col, row).get_image()
			t.convert(Image.FORMAT_RGBA8)
			if im == null:
				im = Image.create(t.get_width() * n, t.get_height() * n, false, Image.FORMAT_RGBA8)
			im.blit_rect(t, Rect2i(Vector2i.ZERO, t.get_size()), Vector2i(col, row) * t.get_size())
	return im

func _styles(f: PackedStringArray, places: String) -> void:
	var t = load("res://style_presets.gd")
	var g = _world(f, "lhcf")
	var keys := PackedStringArray()
	for s in t.STYLE_PRESETS:
		if s.size() > 3:
			keys.append_array(PackedStringArray(s[3].keys()))
	for s in t.STYLE_PRESETS:
		var tag := String(s[0]).to_lower().replace(" ", "").replace("/", "")
		for arm in ["off", "on"]:
			OS.set_environment("V_ON", "lhcfs" if arm == "on" else "lhcf")
			var npr: Dictionary = t.STYLE_MANAGED.duplicate()
			npr.merge(s[2], true)
			var ok: bool = g.set_look(s[1])
			g.set_npr(npr)
			g.drop_appearance_overrides(keys)
			if s.size() > 3:
				g.set_appearance(s[3])
			ok = g.load_ramp_preset(s[4] if s.size() > 4 else "Earth") and ok
			g.warm_render_caches()
			g.build_color_texture().get_image().save_png("%s/%s_screen_%s.png" % [out, tag, arm])
			var two := _mosaic(g, 1, false)
			two.save_png("%s/%s_tiles_%s.png" % [out, tag, arm])
			var said: Dictionary = g.export_image("%s/%s_export_%s.png" % [out, tag, arm], {"width": 2048})
			print("STYLE ", tag, " ", arm, " applied ", ok, " export ", said.get("ok"), " ", said.get("error", ""), " margin ", said.get("margin_px"), " 3D tiles equal 2D ", two.get_data() == _mosaic(g, 1, true).get_data())
			var n := 0
			for place in places.split(";"):
				var c := place.split(",")
				var z := int(c[2])
				var m: int = g.lod_tiles_per_axis(z)
				n += 1
				g.lod_synthesize_tile(z, int(float(c[0]) / int(f[4]) * m), int(float(c[1]) / g.get_height() * m)).get_image().save_png("%s/%s_near%d_%s.png" % [out, tag, n, arm])

## Screen, tile and export of the same 32 x 20 cells (tile 14,16 of level 5), for the styles named, lava off and on.
func _agree(f: PackedStringArray, only: PackedStringArray) -> void:
	var t = load("res://style_presets.gd")
	var g = _world(f, "lhcf")
	for s in t.STYLE_PRESETS:
		if not only.has(s[0]):
			continue
		var tag := String(s[0]).to_lower().replace(" ", "").replace("/", "")
		for arm in ["off", "on"]:
			OS.set_environment("V_ON", "lhcfs" if arm == "on" else "lhcf")
			var npr: Dictionary = t.STYLE_MANAGED.duplicate()
			npr.merge(s[2], true)
			g.set_look(s[1])
			g.set_npr(npr)
			g.set_appearance(s[3] if s.size() > 3 else {})
			g.load_ramp_preset(s[4] if s.size() > 4 else "Earth")
			g.warm_render_caches()
			g.build_color_texture().get_image().save_png("%s/agree_%s_screen_%s.png" % [out, tag, arm])
			var d: Dictionary = g.view3d_tile(5, 14, 16)
			d["rgba"].save_png("%s/agree_%s_tile_%s.png" % [out, tag, arm])
			var said: Dictionary = g.export_image("%s/agree_%s_export_%s.png" % [out, tag, arm], {"width": 8192})
			print("AGREE ", tag, " ", arm, " tile covers ", d["tb_x"], " ", d["tb_y"], " ", d["tb_w"], " ", d["tb_h"], " of ", d["w"], " x ", d["h"], " export ", said.get("ok"), " ", said.get("error", ""), " margin ", said.get("margin_px"))

func _near(g, x: float, y: float) -> float:
	var best := 1e9
	for s in g.get_settlements():
		best = minf(best, Vector2(s["x"] - x, s["y"] - y).length())
	return best

func _run(g) -> Array:
	var before := {}
	for s in g.get_settlements():
		before[s["tid"]] = true
	var said: Dictionary = g.civ_run_collapse_simulation({"mode": "recovery", "start_year": 0, "duration": 600, "step_years": 50, "rate": 0.01, "confirm_overwrite": true})
	print("  recovery said ", said)
	return g.get_settlements().filter(func(s): return not before.has(s["tid"]))

func _recover(f: PackedStringArray) -> void:
	OS.set_environment("V_CONES", "")
	var bare := _run(_world(f, "-"))
	var km := float(f[1]) / int(f[4])
	var cones := []
	for s in bare:
		cones.append("%d,%d,24" % [s["x"], s["y"]])
	print("REC ", f[0], " hamlets founded with no crater ", bare.size())
	if cones.is_empty():
		return
	var reach := 6.0 + minf(4.0 / km, 9.0)
	for on in ["-", "c"]:
		OS.set_environment("V_CONES", "")
		var g = _world(f, on)
		OS.set_environment("V_CONES", ";".join(cones))
		var made := _run(g)
		var inside := made.filter(func(s): return bare.any(func(b): return Vector2(s["x"] - b["x"], s["y"] - b["y"]).length() <= reach)).size()
		print("REC ", f[0], " cones under those places, rule ", on, ": founded ", made.size(), ", in a zone ", inside)
	OS.set_environment("V_CONES", "")

func _hand(f: PackedStringArray) -> void:
	OS.set_environment("V_CONES", "")
	var g = _world(f, "c")
	var towns: Array = g.get_settlements()
	var at: Dictionary = towns[0]
	# Living volcanoes under every third place: what stands is kept by a recompute and by a new generation with a town put down by hand in a crater; Auto-populate avoids them all.
	var cones := []
	for i in range(0, towns.size(), 3):
		cones.append("%d,%d,24" % [towns[i]["x"], towns[i]["y"]])
	OS.set_environment("V_CONES", ";".join(cones))
	var km := float(f[1]) / int(f[4])
	var reach := 6.0 + minf(4.0 / km, 9.0)
	var inside := func(): return g.get_settlements().filter(func(s): return cones.any(func(c): return Vector2(s["x"] - float(c.split(",")[0]), s["y"] - float(c.split(",")[1])).length() <= reach)).size()
	print("HAND places ", towns.size(), " in a zone ", inside.call())
	g.recompute_civilisation()
	print("HAND after a recompute: places ", g.get_settlements().size(), " in a zone ", inside.call())
	var i := -1
	var was: int = g.get_settlements().size()
	for c in 4000:  # a dry cell with nobody near; the volcano is set under the town once it stands
		var p := Vector2((c * 37) % 512, (c * 53) % int(g.get_height()))
		if _near(g, p.x, p.y) < 30.0:
			continue
		i = g.civ_drop_settlement(p.x, p.y, "town", 1, "Handmade", false)
		if g.get_settlements().size() > was:
			cones.append("%d,%d,24" % [p.x, p.y])
			OS.set_environment("V_CONES", ";".join(cones))
			break
	print("HAND put down in the crater: index ", i, " ", g.get_settlements()[i]["name"] if i >= 0 else "refused")
	g.recompute_civilisation()
	var there := func(): return g.get_settlements().filter(func(s): return s["name"] == "Handmade").map(func(s): return [s["x"], s["y"]])
	print("HAND after a recompute it stands at ", there.call())
	print("HAND generated again ", g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()), ", stands at ", there.call(), " places ", g.get_settlements().size(), " in a zone ", inside.call(), " unfitted ", g.regenerate_unfitted())
	g.civ_populate()
	print("HAND after Auto-populate: places ", g.get_settlements().size(), " in a zone ", inside.call(), " Handmade ", there.call())
	g.civ_seed_villages_now()
	print("HAND after Seed villages: places ", g.get_settlements().size(), " in a zone ", inside.call())
	OS.set_environment("V_CONES", "")

func _save(g, path: String, carried: Dictionary) -> void:
	var docs := {}
	var owned: PackedStringArray = g.project_engine_owned_slots()
	for slot in carried:
		if not owned.has(slot):
			docs[slot] = carried[slot]
	docs.merge(g.project_engine_built_documents(), true)
	print("OLD saved ", path.get_file(), " ", g.project_save_with_documents(path, docs).get("ok"))

func _old(src: String) -> void:
	var tag := src.get_file().get_basename()
	for on in ["-", "lhcf"]:
		OS.set_environment("V_ON", on)
		var g = ClassDB.instantiate("WorldGen")
		var o: Dictionary = g.project_open(src)
		print("OLD opened ", tag, " V_ON ", on, " ", o.get("ok"), " ", o.get("error", ""))
		var carried: Dictionary = o.get("documents", {})
		if on != "-":
			_save(g, out.path_join(tag + ".opened.ctl"), carried)
		print("OLD generated again ", g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height()), " unfitted ", g.regenerate_unfitted())
		g.recompute_civilisation()
		_save(g, out.path_join(tag + (".off.ctl" if on == "-" else ".on.ctl")), carried)

func _look(g, t, s) -> void:
	var npr: Dictionary = t.STYLE_MANAGED.duplicate()
	npr.merge(s[2], true)
	g.set_look(s[1])
	g.set_npr(npr)
	g.set_appearance(s[3] if s.size() > 3 else {})
	g.load_ramp_preset(s[4] if s.size() > 4 else "Earth")
	g.warm_render_caches()

## The sea in every style and view: the finished map on screen, as tiles, exported and in 3D, the views and the tile of a view; and the depth under every fourth cell, as the Sample card says it.
func _sea(f: PackedStringArray, arms: PackedStringArray) -> void:
	var t = load("res://style_presets.gd")
	for on in arms:
		var g = _world(f, on)
		var tag0 := "%s/sea_%s_%s" % [out, f[0], on.replace("-", "off")]
		for s in t.STYLE_PRESETS:
			var tag := String(s[0]).to_lower().replace(" ", "").replace("/", "")
			_look(g, t, s)
			g.build_color_texture().get_image().save_png("%s_%s_screen.png" % [tag0, tag])
			var two := _mosaic(g, 1, false)
			two.save_png("%s_%s_tiles.png" % [tag0, tag])
			var said: Dictionary = g.export_image("%s_%s_export.png" % [tag0, tag], {"width": 2048})
			print("SEA ", f[0], " ", on, " ", tag, " export ", said.get("ok"), " margin ", said.get("margin_px"), " 3D equal ", two.get_data() == _mosaic(g, 1, true).get_data())
		for v in ["elevation", "flow"]:
			var d = g.build_debug_texture(v)
			if d != null:
				d.get_image().save_png("%s_view_%s.png" % [tag0, v])
			print("SEA view ", v, " ", d != null)
		var w: int = g.get_width()
		var fa := FileAccess.open("%s_cells.txt" % tag0, FileAccess.WRITE)
		var first := true
		for y in range(0, g.get_height(), 4):
			for x in range(0, w, 4):
				var c: Dictionary = g.sample_cell(x, y)
				if first:
					print("SEA sample ", c)
					first = false
				fa.store_line("%d %d %s" % [x, y, str(c.get("elevation_m", c.get("elev_m", "?")))])
		fa.close()

## An old project opened with the switches as given and drawn, before anything is generated: what colours the sea must not take its floor for a settled one.
func _readers(src: String, arms: PackedStringArray) -> void:
	var t = load("res://style_presets.gd")
	for on in arms:
		OS.set_environment("V_ON", on)
		var g = ClassDB.instantiate("WorldGen")
		var o: Dictionary = g.project_open(src)
		var tag0 := "%s/old_%s_%s" % [out, src.get_file().get_basename(), on.replace("-", "off")]
		print("READ opened ", src.get_file(), " ", on, " ", o.get("ok"))
		for s in t.STYLE_PRESETS:
			_look(g, t, s)
			g.build_color_texture().get_image().save_png("%s_%s.png" % [tag0, String(s[0]).to_lower().replace(" ", "").replace("/", "")])
		for v in ["elevation", "flow"]:
			var d = g.build_debug_texture(v)
			if d != null:
				d.get_image().save_png("%s_view_%s.png" % [tag0, v])

## Does "ocean depth" still say something over a settled floor?  slider <out> <spec> <arm> ...
func _slider(f: PackedStringArray, arms: PackedStringArray) -> void:
	for on in arms:
		for deep in [0.0, 0.3, 0.6, 1.0]:
			KNOBS_NOW = deep
			var g = _world(f, on)
			var n := 0
			var sum := 0.0
			var most := 0.0
			var shelf := 0
			for y in range(0, g.get_height(), 2):
				for x in range(0, g.get_width(), 2):
					var m: float = g.sample_cell(x, y)["elevation_m"]
					if m < 0.0:
						n += 1
						sum -= m
						most = maxf(most, -m)
						shelf += int(m > -200.0)
			print("SLIDER ", f[0], " ", on, " ocean depth ", deep, ": sea ", n, " mean ", snappedf(sum / n, 1), " m deepest ", snappedf(most, 1), " m, shallower than 200 m ", snappedf(100.0 * shelf / n, 0.1), " %")
	KNOBS_NOW = -1.0

## Close-up tiles over the sea: the heights a tile has beside the cells it is made from, for tiles spread over the map.  specks <out> <spec> <arm> ...
func _specks(f: PackedStringArray, arms: PackedStringArray) -> void:
	for on in arms:
		var g = _world(f, on)
		g.set_look("Satellite relief")
		g.warm_render_caches()
		var z := 4
		var n: int = g.lod_tiles_per_axis(z)
		for row in range(1, n, 3):
			for col in range(1, n, 3):
				var t: Dictionary = g.view3d_tile(z, col, row)
				var tag := "%s/specks_%s_%s_%d_%d" % [out, f[0], on.replace("-", "off"), col, row]
				t["rgba"].save_png(tag + ".png")
				var x0 := int(float(col) / n * g.get_width()) - 2
				var y0 := int(float(row) / n * g.get_height()) - 2
				var fa := FileAccess.open(tag + ".txt", FileAccess.WRITE)
				fa.store_line("%d %d %f %f %d %d %d %d" % [t["w"], t["h"], t["sea_level"], t["peak_m"], x0, y0, g.get_width(), g.get_height()])
				fa.store_line("%s %s %s %s" % [t["tb_x"], t["tb_y"], t["tb_w"], t["tb_h"]])
				for y in range(y0, y0 + int(g.get_height() / n) + 6):
					var line := PackedStringArray()
					for x in range(x0, x0 + int(g.get_width() / n) + 6):
						line.append("%.7f" % g.sample_cell(clampi(x, 0, g.get_width() - 1), clampi(y, 0, g.get_height() - 1))["elevation"])
					fa.store_line(" ".join(line))
				fa.close()
				var h: Image = t["height"]
				var fb := FileAccess.open(tag + ".bin", FileAccess.WRITE)
				h.convert(Image.FORMAT_RF)
				fb.store_buffer(h.get_data())
				fb.close()
				print("SPECK ", tag.get_file(), " ", h.get_size())

func _pics(g, t) -> Array:
	var v := []
	for s in t.STYLE_PRESETS:
		_look(g, t, s)
		v.append(g.build_color_texture().get_image().get_data())
	for k in ["elevation", "flow"]:
		var d = g.build_debug_texture(k)
		v.append(d.get_image().get_data() if d != null else PackedByteArray())
	return v

func _same(a: Array, b: Array) -> String:
	var n := 0
	var none := 0
	var say := PackedStringArray()
	for i in a.size():
		if a[i].is_empty() and b[i].is_empty():
			none += 1
		elif a[i] == b[i]:
			n += 1
		elif a[i].size() != b[i].size():
			say.append("%d size %d %d" % [i, a[i].size(), b[i].size()])
		else:
			var x := 0
			var most := 0
			for k in range(0, a[i].size() - 3, 4):
				var d := maxi(maxi(absi(a[i][k] - b[i][k]), absi(a[i][k + 1] - b[i][k + 1])), absi(a[i][k + 2] - b[i][k + 2]))
				x += int(d > 0)
				most = maxi(most, d)
			say.append("%d: %.2f %% by at most %d" % [i, 400.0 * x / a[i].size(), most])
	return "%d of %d pictures the same, %d not drawn in either [%s]" % [n, a.size(), none, "; ".join(say)]

func _depth(g) -> String:
	var n := 0
	var sum := 0.0
	var most := 0.0
	for y in range(0, g.get_height(), 2):
		for x in range(0, g.get_width(), 2):
			var m: float = g.sample_cell(x, y)["elevation_m"]
			if m < 0.0:
				n += 1
				sum -= m
				most = maxf(most, -m)
	return "sea cells %d, mean depth %d m, deepest %d m" % [n, int(sum / maxi(n, 1)), int(most)]

func _open(path: String, on: String) -> Array:
	OS.set_environment("V_ON", on)
	var g = ClassDB.instantiate("WorldGen")
	g.set_quality_tier("Quality")
	var o: Dictionary = g.project_open(path)
	if not o.get("ok", false):
		print("REC BAD open ", path, " ", o)
	return [g, o.get("documents", {})]

## What the record does on every way a world comes about: made, saved, reopened, eroded and undone, cut out, imported from a picture, from an HTML save.
func _record(f: PackedStringArray, old: String, html: String, all: String) -> void:
	var t = load("res://style_presets.gd")
	var g = _world(f, all)
	_pics(g, t)  # a look leaves something behind for the next, so every world is drawn from the same start: after the last style
	var fresh := _pics(g, t)
	print("REC drawn again, the same world: ", _same(fresh, _pics(g, t)))
	_save(g, out + "/A1.ctl", {})
	print("REC made: ", _depth(g))
	var r := _open(out + "/A1.ctl", all)
	print("REC reopened, switches on: ", _same(fresh, _pics(r[0], t)))
	_save(r[0], out + "/A2.ctl", r[1])
	var q := _open(out + "/A2.ctl", "-")
	print("REC reopened, switches off: ", _same(fresh, _pics(q[0], t)))
	_save(q[0], out + "/A3.ctl", q[1])
	var e: Dictionary = r[0].erode_op({"iterations": 1, "drops": 20000})
	print("REC eroded ", e.get("ok"), " ", e.get("cells_changed"), " cells, ", e.get("reason"), ", ", _same(fresh, _pics(r[0], t)))
	_save(r[0], out + "/B1.ctl", r[1])
	print("REC undone: ", r[0].undo_last(), ", ", _same(fresh, _pics(r[0], t)))
	_save(r[0], out + "/B2.ctl", r[1])
	for on in ["lhcf", "-"]:
		var c := _open(out + "/A1.ctl", on)
		c[0].region_set(40.0, 40.0, 160.0, 100.0)
		print("REC cut out of the settled world, V_ON ", on, ": ", c[0].region_new_world(256, false, 0.0, 0.0), " ", c[0].region_new_world_error(), " ", _depth(c[0]))
		_save(c[0], out + "/C_%s.ctl" % on, {})
	var arms := []
	for on in ["-", "hf"]:
		var c := _open(old, on)
		var before := _pics(c[0], t)
		c[0].region_set(40.0, 40.0, 160.0, 100.0)
		print("REC cut out of the old project, V_ON ", on, ": ", c[0].region_new_world(256, false, 0.0, 0.0), " ", _depth(c[0]))
		arms.append([before, _pics(c[0], t)])
		_save(c[0], out + "/D_%s.ctl" % on, {})
	print("REC old project, opened off against on: ", _same(arms[0][0], arms[1][0]), "; its cut-out: ", _same(arms[0][1], arms[1][1]))
	var im := Image.create(256, 160, false, Image.FORMAT_L8)
	for y in 160:
		for x in 256:
			im.set_pixel(x, y, Color.from_hsv(0, 0, clampf(0.5 + 0.45 * sin(x * 0.06) * cos(y * 0.07), 0.0, 1.0)))
	im.save_png(out + "/height.png")
	arms = []
	for on in ["-", "hf"]:
		OS.set_environment("V_ON", on)
		var c = ClassDB.instantiate("WorldGen")
		print("REC picture imported, V_ON ", on, ": ", c.import_heightmap(out + "/height.png", 5, 800.0, 256), " ", _depth(c))
		arms.append(_pics(c, t))
		_save(c, out + "/E_%s.ctl" % on, {})
	print("REC imported picture off against on: ", _same(arms[0], arms[1]))
	arms = []
	for on in ["-", "hf"]:
		OS.set_environment("V_ON", on)
		var c = ClassDB.instantiate("WorldGen")
		print("REC HTML save, V_ON ", on, ": ", c.load_save(html))
		arms.append(_pics(c, t))
	print("REC HTML save off against on: ", _same(arms[0], arms[1]))
	## A picture imported over a settled world, then the settled one opened again in the same run: no state is left behind.
	OS.set_environment("V_ON", all)
	g.load_save(html)
	print("REC an HTML save after a settled world: ", _same(arms[1], _pics(g, t)))
	g.project_open(out + "/A1.ctl")
	print("REC the settled world after it: ", _same(fresh, _pics(g, t)))

## Generate of an old project with none, each one and all of the question's boxes ticked, the switches on.
func _boxes(src: String) -> void:
	var tag := src.get_file().get_basename()
	var c := _open(src, "lhcf")
	var ids := []
	for b in c[0].rules_question():
		ids.append(b["id"])
	print("BOX ", tag, " asks ", c[0].rules_question(), " was ", _depth(c[0]))
	var sets := [[]]
	for i in ids:
		sets.append([i])
	if ids.size() > 1:
		sets.append(ids)
	for on in ["lhcf", "-"]:
		for ticked in sets:
			var d := _open(src, on)
			var g = d[0]
			var left := PackedStringArray()
			var want := {}
			for b in g.rules_question():
				if ticked.has(b["id"]):
					for k in b["keys"]:
						want[k] = g.get_param_defaults()[k]
				else:
					left.append(b["id"])
			g.rules_answer(left)
			var said = g.set_params(want) if not want.is_empty() else {}
			var ok: bool = g.regenerate_sized(g.get_seed(), g.get_map_width_km(), g.get_width(), g.get_height())
			var name := "%s/BOX_%s_%s_%s.ctl" % [out, tag, on.replace("-", "off"), "+".join(PackedStringArray(ticked)) if ticked.size() < 3 else "all"]
			print("BOX ", tag, " V_ON ", on, " ticked ", ticked, " ", ok, " rejected ", said.get("rejected", []), " ", _depth(g))
			_save(g, name, d[1])

## The New World preview against the world it stands for: the coast, and the shade of the sea.
func _preview(f: PackedStringArray) -> void:
	for on in ["-", "lhcf"]:
		for deep in [0.0, 0.6, 1.0]:
			if f[3] == "classic" and deep != 0.6:
				continue
			KNOBS_NOW = deep
			var g = _world(f, on)
			var p: Dictionary = g.get_params()
			p.merge({"seed": int(f[0]), "width_km": float(f[1]), "grid_h": g.get_height(), "archetype": "", "world": f[2] == "1"}, true)
			var b: PackedByteArray = g.preview_height_field(p, 320, int(f[4]))
			var w := 320
			var h := b.size() / w
			var fa := FileAccess.open("%s/prev_%s_%s_%s.txt" % [out, f[0], on.replace("-", "off"), deep], FileAccess.WRITE)
			for y in h:
				for x in w:
					var c: Dictionary = g.sample_cell(int((x + 0.5) * g.get_width() / w), int((y + 0.5) * g.get_height() / h))
					fa.store_line("%d %s %s" % [b[y * w + x], c["elevation_m"], c["elevation"]])
			fa.close()
			print("PREVIEW ", f[0], " ", on, " ocean depth ", deep, " ", b.size(), " ", _depth(g))
	KNOBS_NOW = -1.0
