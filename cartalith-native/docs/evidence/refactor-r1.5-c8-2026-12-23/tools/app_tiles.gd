## C-8's pictures by the app's own route: generates a world and saves the deep-zoom tiles the map is drawn from, rivers painted in by the
## app, the towns drawn on them, and the app's own Lithology layer. After LC-31's `app_tiles.gd`.
## godot --headless --path <project> --script res://app_tiles.gd -- <out dir> <arm> <tag:seed:km:belts:planet:x,y> ...
## The arm is only a name here; the wired library reads V_ROCK. Prints `V|` lines: the towns.
extends SceneTree

const GW := 2048
const VIEW := Vector2(950, 610)
## Radius in pixels of a place's dot, by its kind (a picture's own choice).
const DOT := {"metropolis": 9, "capital": 9, "city": 7, "town": 5, "village": 3, "hamlet": 3}

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out: String = a[0]
	var arm: String = a[1]
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		var g = ClassDB.instantiate("WorldGen")
		var p := {"use_gpu": false}
		if f[3] == "1":
			p.merge({"world_structure.continentality": 0.30, "world_structure.fragmentation": 0.50, "world_structure.tectonic_energy": 0.60,
				"world_structure.ocean_depth": 0.60, "world_structure.hotspot_density": 0.20, "world_structure.enabled": true})
		if f[4] == "1":
			p["world"] = true
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		g.set_look("Satellite relief")
		g.generate_sized(int(f[1]), float(f[2]), GW, g.reference_grid_height(GW, f[4] == "1"))
		g.warm_render_caches()
		var towns: Array = g.get_settlements()
		for s in towns:
			print("V|%s|%s|%d,%d|%s|%d|%s" % [f[0], arm, s["x"], s["y"], s["kind"], s["population"], s["name"]])
		var whole := Vector2(GW / 2.0, g.get_height() / 2.0)
		var fit := minf(VIEW.x / GW, VIEW.y / g.get_height())
		_view(g, towns, "%s/%s_whole_%s.png" % [out, f[0], arm], whole, fit)
		var c: PackedStringArray = f[5].split(",")
		for z in [4, 16]:
			_view(g, towns, "%s/%s_x%d_%s.png" % [out, f[0], z, arm], Vector2(float(c[0]), float(c[1])), VIEW.x / GW * z)
		var rock: Image = g.build_debug_texture("lith").get_image()
		rock.save_png("%s/%s_rock_%s.png" % [out, f[0], arm])
	quit()

## The frame of `VIEW` pixels around `mid` (cells) at `ppc` pixels a cell, stitched from the tiles of the level the map would use, with
## the towns on it.
func _view(g, towns: Array, path: String, mid: Vector2, ppc: float) -> void:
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
	for s in towns:
		_dot(img, (Vector2(s["x"] + 0.5, s["y"] + 0.5) - mid + half) * ppc, DOT.get(s["kind"], 3), Color.WHITE if not s["capital"] else Color.GOLD)
	img.save_png(path)
	print("saved ", path, " level ", z)

## A filled dot with a dark rim, clipped to the picture.
func _dot(img: Image, at: Vector2, r: int, fill: Color) -> void:
	for y in range(-r - 2, r + 3):
		for x in range(-r - 2, r + 3):
			var q := Vector2i(at.round()) + Vector2i(x, y)
			var d := Vector2(x, y).length()
			if d <= r + 1.6 and Rect2i(Vector2i.ZERO, img.get_size()).has_point(q):
				img.set_pixelv(q, fill if d <= r else Color(0.08, 0.05, 0.05))
