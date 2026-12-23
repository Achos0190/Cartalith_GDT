## SW-1's pictures by the app's own route (LC-31's `app_tiles.gd`, with the arms as parameters): generates a world and saves the deep-zoom tiles the
## map is drawn from, rivers painted in by the app.
## godot --headless --path <project> --script res://app_tiles.gd -- <out dir> <today|new> <tag:seed:km:a,b,c,d,e or -:x,y;x,y> ...
## The five numbers are World Structure's knobs (continentality, fragmentation, tectonic energy, ocean depth, hotspots); `-` is a Classic world.
extends SceneTree

const GW := 2048
const VIEW := Vector2(950, 730)
const KNOBS := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out: String = a[0]
	var arm: String = a[1]
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		var wrap := float(f[2]) >= 40075.0
		var g = ClassDB.instantiate("WorldGen")
		var on := arm == "new"
		var p := {"use_gpu": false, "gen.causal_tail": on, "crater.own_age": on, "volc.age_weathering": on, "world": wrap}
		if f[3] != "-":
			var k: PackedStringArray = f[3].split(",")
			for i in 5:
				p["world_structure." + KNOBS[i]] = float(k[i])
			p["world_structure.enabled"] = true
			# What the app copies out of the knobs (`apply_world_structure_derivation`).
			p["tect.plates"] = clampi(roundi(4.0 + float(k[1]) * 24.0), 4, 40)
			p["tect.vel"] = float(k[2]) * 2.0
			p["volc.count"] = roundi(float(k[4]) * 60.0)
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		g.set_look("Satellite relief")
		g.generate_sized(int(f[1]), float(f[2]), GW, g.reference_grid_height(GW, wrap))
		g.warm_render_caches()
		var got: Dictionary = g.get_params()
		print("world ", f[0], " ", arm, " ", GW, "x", g.get_height(), " causal ", got.get("gen.causal_tail"), " crater ", got.get("crater.own_age"), " volcano ", got.get("volc.age_weathering"))
		_view(g, "%s/%s_whole_%s.png" % [out, f[0], arm], Vector2(GW / 2.0, g.get_height() / 2.0), VIEW.x / GW)
		for s in f[4].split(";"):
			var c: PackedStringArray = s.split(",")
			for z in [4, 16]:
				_view(g, "%s/%s_%s_%s_x%d_%s.png" % [out, f[0], c[0], c[1], z, arm], Vector2(float(c[0]), float(c[1])), VIEW.x / GW * z)
	quit()

## The frame of `VIEW` pixels around `mid` (cells) at `ppc` pixels a cell, stitched from the tiles of the level the map would use.
func _view(g, path: String, mid: Vector2, ppc: float) -> void:
	var size := Vector2(GW, g.get_height())
	var z: int = maxi(g.lod_level_for_zoom(ppc), 0)
	var n: int = g.lod_tiles_per_axis(z)
	var half := VIEW / ppc * 0.5
	mid = mid.clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
	var img := Image.create(int(VIEW.x), int(VIEW.y), false, Image.FORMAT_RGBA8)
	for row in n:
		for col in n:
			var r := Rect2(Vector2(col, row) * size / n, size / n)
			var at := (r.position - mid + half) * ppc
			if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, VIEW)):
				continue
			var t = g.lod_synthesize_tile(z, col, row)
			if t == null:
				continue
			var im: Image = t.get_image()
			var to := (at + r.size * ppc).round() - at.round()
			im.resize(int(to.x), int(to.y), Image.INTERPOLATE_LANCZOS)
			img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
	img.save_png(path)
	print("saved ", path, " level ", z)
