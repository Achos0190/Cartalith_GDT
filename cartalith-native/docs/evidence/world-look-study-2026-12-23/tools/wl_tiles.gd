## World-look study (2026-12-23): pictures by the app's own tile route, headless, after SW-1's `app_tiles.gd`.
## godot --headless --path <project> --script res://wl_tiles.gd -- <out dir> <order: new|today> <tag:seed:km:knobs or -> ...
## Needs the study library (`tools/study_overrides.patch`): `wl_set` (render overrides) and `wl_field` (raw grids).
## Env WL_ARMS: `name|i=v,i=v|key=v,key=v|look|palette.json` joined by `;` (overrides by index, appearance fields by name; look and
## palette file optional: the file maps a ramp name of `TerrainAppearance` to its three RGB stops).
## Env WL_DUMP=1 writes the raw grids (height, temp, rain, flow, water, bclass) as float32 once per world.
## Env WL_VIEWS: a comma list out of whole,x4,x16p,x16r (default all).
## Views: `whole` (the level-3 tile mosaic, one tile pixel per cell, then reduced), `x4`, `x16p` (a plain), `x16r` (relief).
extends SceneTree

const GW := 2048
const VW := 768
const KNOBS := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out: String = a[0]
	var on := a[1] == "new"
	var arms: PackedStringArray = OS.get_environment("WL_ARMS").split(";", false)
	if arms.is_empty():
		arms = PackedStringArray(["base|||"])
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		var wrap := float(f[2]) >= 40075.0
		var g = ClassDB.instantiate("WorldGen")
		var p := {"use_gpu": false, "gen.causal_tail": on, "crater.own_age": on, "volc.age_weathering": on, "world": wrap}
		if f[3] != "-":
			var k: PackedStringArray = f[3].split(",")
			for i in 5:
				p["world_structure." + KNOBS[i]] = float(k[i])
			p["world_structure.enabled"] = true
			p["tect.plates"] = clampi(roundi(4.0 + float(k[1]) * 24.0), 4, 40)
			p["tect.vel"] = float(k[2]) * 2.0
			p["volc.count"] = roundi(float(k[4]) * 60.0)
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty():
			printerr("FATAL params rejected: ", said)
			quit(1)
			return
		g.set_quality_tier("Quality")
		g.set_look("Natural Vibrant")
		var t0 := Time.get_ticks_msec()
		var gh: int = g.reference_grid_height(GW, wrap)
		g.generate_sized(int(f[1]), float(f[2]), GW, gh)
		g.warm_render_caches()
		var got: Dictionary = g.get_params()
		print("W|", f[0], "|", a[1], "|", GW, "x", gh, "|km ", f[2], "|causal ", got.get("gen.causal_tail"), " crater ", got.get("crater.own_age"), " volcano ", got.get("volc.age_weathering"), "|gen s ", (Time.get_ticks_msec() - t0) / 1000.0)
		var hgt: PackedFloat32Array = g.wl_field("height")
		var wat: PackedFloat32Array = g.wl_field("water")
		if OS.get_environment("WL_DUMP") == "1":
			for n in ["height", "temp", "rain", "flow", "water", "bclass"]:
				var fa := FileAccess.open("%s/%s_%s.f32" % [out, f[0], n], FileAccess.WRITE)
				fa.store_buffer(g.wl_field(n).to_byte_array())
				fa.close()
		# Mock-up of "the sea darkens to its own depth": the stretch that puts the 90th percentile of this world's sea depth at 0.75 of
		# the colour ramp (override 8 = auto). Depth as `sea_color_core` takes it: (sea level - height) / sea level.
		var deps := []
		var sl := 0.0
		for i in range(0, hgt.size(), 97):
			if wat[i] == 1.0:
				sl = maxf(sl, hgt[i])
		for i in range(0, hgt.size(), 97):
			if wat[i] == 1.0:
				deps.append((sl - hgt[i]) / maxf(sl, 1e-6))
		deps.sort()
		var sea_k: float = 1.0 if deps.is_empty() else maxf(1.0, 0.75 / maxf(deps[int(deps.size() * 0.9)], 1e-3))
		print("S|", f[0], "|sea stretch ", sea_k)
		# The sea floor in metres, as the engine reads heights: metres per unit = peak / (1 - sea level) (`world_summary::to_metres`).
		var ws: Dictionary = g.world_summary()
		var pk := float(g.get_params().get("peak_m", 0.0))
		var mpu := pk / maxf(1.0 - sl, 1e-6)
		print("M|", f[0], "|peak m ", pk, "|sea level ", sl, "|sea depth m p10 p50 p90 p99 max ", int(deps[int(deps.size() * 0.1)] * sl * mpu), " ", int(deps[int(deps.size() * 0.5)] * sl * mpu), " ", int(deps[int(deps.size() * 0.9)] * sl * mpu), " ", int(deps[int(deps.size() * 0.99)] * sl * mpu), " ", int(deps[deps.size() - 1] * sl * mpu), "|floor at height 0 would be m ", int(sl * mpu), "|summary ", ws.get("elevation_m", ws.keys()))
		var vh := int(round(VW * float(gh) / GW))
		var c4 := _pick(hgt, wat, gh, 512, int(512.0 * vh / VW), Rect2i(0, 0, GW, gh), 0)
		var r4 := Rect2i(int(c4.x) - 256, int(c4.y) - int(256.0 * vh / VW), 512, int(512.0 * vh / VW))
		var cp := _pick(hgt, wat, gh, 128, int(128.0 * vh / VW), r4, -1)
		var cr := _pick(hgt, wat, gh, 128, int(128.0 * vh / VW), r4, 1)
		print("C|", f[0], "|x4 ", c4, "|x16p ", cp, "|x16r ", cr)
		for arm in arms:
			var q: PackedStringArray = arm.split("|")
			g.reset_appearance()
			g.set_look(q[3] if q.size() > 3 and q[3] != "" else "Natural Vibrant")
			for i in 16:
				g.wl_set(i, NAN)
			g.wl_ramp("", PackedFloat32Array())
			if q.size() > 4 and q[4] != "":
				var pal: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(q[4]))
				for name in pal:
					var flat := PackedFloat32Array()
					for stop in pal[name]:
						for c in stop:
							flat.append(float(c))
					g.wl_ramp(name, flat)
			if q.size() > 1:
				for kv in q[1].split(",", false):
					if kv.get_slice("=", 1) == "metres":
						# the sea rule in metres: override 9 = metres at height 0, 10 = compress only where the 90th percentile is under 6 000 m
						g.wl_set(9, sl * mpu)
						g.wl_set(10, minf(1.0, 6000.0 / maxf(deps[int(deps.size() * 0.9)] * sl * mpu, 1.0)))
					else:
						g.wl_set(int(kv.get_slice("=", 0)), sea_k if kv.get_slice("=", 1) == "auto" else float(kv.get_slice("=", 1)))
			if q.size() > 2 and q[2] != "":
				var d := {}
				for kv in q[2].split(",", false):
					d[kv.get_slice("=", 0)] = float(kv.get_slice("=", 1))
				var n: int = g.set_appearance(d)
				if n != d.size():
					printerr("FATAL appearance: ", d, " applied ", n)
					quit(1)
					return
			var views: PackedStringArray = OS.get_environment("WL_VIEWS").split(",", false)
			for v in [["whole", Vector2(GW / 2.0, gh / 2.0), float(VW) / GW], ["x4", c4, 1.5], ["x16p", cp, 6.0], ["x16r", cr, 6.0]]:
				if views.is_empty() or v[0] in views:
					_view(g, "%s/%s_%s_%s.png" % [out, f[0], v[0], q[0]], v[1], v[2], Vector2(VW, vh), gh)
		g = null
	quit()

## The centre of the w x h window (cells) inside `box` with the most land; among those with at least 97 % of the best land share,
## `mode` -1 picks the flattest (lowest mean step between neighbours), 1 the roughest, 0 the widest height spread.
func _pick(hgt: PackedFloat32Array, wat: PackedFloat32Array, gh: int, w: int, h: int, box: Rect2i, mode: int) -> Vector2:
	var best := []
	var top := 0.0
	var st: int = maxi(w / 8, 1)
	box = box.intersection(Rect2i(0, 0, GW, gh))
	for y0 in range(box.position.y, box.end.y - h + 1, st):
		for x0 in range(box.position.x, box.end.x - w + 1, st):
			var land := 0
			var n := 0
			var s := 0.0
			var s2 := 0.0
			var rough := 0.0
			var sub: int = maxi(w / 32, 1)
			for y in range(y0, y0 + h, sub):
				for x in range(x0, x0 + w, sub):
					var i := y * GW + x
					n += 1
					if wat[i] == 0.0:
						land += 1
						s += hgt[i]
						s2 += hgt[i] * hgt[i]
						if x + 1 < GW:
							rough += absf(hgt[i + 1] - hgt[i])
			if land == 0:
				continue
			var share := float(land) / n
			var sd := sqrt(maxf(s2 / land - (s / land) * (s / land), 0.0))
			best.append([share, [sd, -rough / land, rough / land][0 if mode == 0 else (1 if mode < 0 else 2)], Vector2(x0 + w / 2.0, y0 + h / 2.0)])
			top = maxf(top, share)
	var pick := Vector2(box.get_center())
	var val := -INF
	for b in best:
		if b[0] >= top * 0.97 and b[1] > val:
			val = b[1]
			pick = b[2]
	return pick

## The frame of `view` pixels around `mid` (cells) at `ppc` pixels a cell, stitched from the tiles of the level the map would use
## (never below level 3, where one tile pixel is one cell: below that the app draws its grid raster instead).
func _view(g, path: String, mid: Vector2, ppc: float, view: Vector2, gh: int) -> void:
	var size := Vector2(GW, gh)
	var z: int = maxi(g.lod_level_for_zoom(ppc), 3)
	var n: int = g.lod_tiles_per_axis(z)
	var half := view / ppc * 0.5
	mid = mid.clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
	var img := Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8)
	for row in n:
		for col in n:
			var r := Rect2(Vector2(col, row) * size / n, size / n)
			var at := (r.position - mid + half) * ppc
			if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)):
				continue
			var t = g.lod_synthesize_tile(z, col, row)
			if t == null:
				continue
			var im: Image = t.get_image()
			var to := (at + r.size * ppc).round() - at.round()
			im.resize(int(to.x), int(to.y), Image.INTERPOLATE_LANCZOS)
			img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
	img.save_png(path)
	print("saved ", path, " level ", z, " app level ", g.lod_level_for_zoom(ppc), " mid ", mid)
