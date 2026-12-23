## The pictures of OG-11b and OG-11c by the app's own route: generates a world, turns a planet half way round so that the date line stands in the
## middle, and saves the tiles the map is drawn from, rivers painted in, whole and 8 and 32 times closer at one place.
## godot --headless --path <project> --script res://app_tiles.gd -- <out dir> <arm> <tag:planet or region:seed:km:grid:plates (0 keeps them):archetype:land share (0 keeps it):x,y> ...
## The arm is only a name here; the wired library reads V_FIT, V_OPEN and OG_OLD.
extends SceneTree

const VIEW := Vector2(950, 730)

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		var planet := f[1] == "planet"
		var g = ClassDB.instantiate("WorldGen")
		if f[6] != "classic":
			g.apply_archetype(f[6])
		var p := {"use_gpu": false, "world": planet}
		if int(f[5]) > 0:
			p["tect.plates"] = int(f[5])
		if float(f[7]) > 0.0:
			p["world_structure.enabled"] = true
			p["world_structure.continentality"] = float(f[7])
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		g.set_look("Satellite relief")
		var gw := int(f[4])
		g.generate_sized(int(f[2]), float(f[3]), gw, g.reference_grid_height(gw, planet))
		var c := f[8].split(",")
		var at := Vector2(float(c[0]), float(c[1]))
		if planet:
			print("V|", f[0], "|", a[1], "|turned ", g.center_landmasses())
			at.x = fposmod(at.x + gw / 2.0, gw)
		g.warm_render_caches()
		for z in [1, 8, 32]:
			_view(g, gw, "%s/%s_x%d_%s.png" % [a[0], f[0], z, a[1]], at, VIEW.x / gw * z)
	quit()

## The frame of `VIEW` pixels around `mid` (cells) at `ppc` pixels a cell, stitched from the tiles of the level the map would use.
func _view(g, gw: int, path: String, mid: Vector2, ppc: float) -> void:
	var size := Vector2(gw, g.get_height())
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
