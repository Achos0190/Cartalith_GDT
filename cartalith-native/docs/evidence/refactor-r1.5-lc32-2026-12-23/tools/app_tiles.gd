## LC-32's pictures by the app's own route: generates a planet, turns it half way round so that the date line stands in the middle, and saves
## the tiles the map is drawn from, rivers painted in.
## godot --headless --path <project> --script res://app_tiles.gd -- <out dir> <arm> <tag:seed:plates:archetype[:row x4:row x16]> ...
## The arm is only a name here; the wired library reads V_FIT. Without rows it prints the worst ones (`v_worst_row`), to be given to the other arm.
extends SceneTree

const GW := 2048
const VIEW := Vector2(950, 730)

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	var out: String = a[0]
	var arm: String = a[1]
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		var g = ClassDB.instantiate("WorldGen")
		if f[3] != "classic":
			g.apply_archetype(f[3])
		var said: Dictionary = g.set_params({"use_gpu": false, "world": true, "tect.plates": int(f[2])})
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		g.set_look("Satellite relief")
		g.generate_sized(int(f[1]), 40075.0, GW, GW / 2)
		var rows := [int(f[4]), int(f[5])] if f.size() > 5 else [g.v_worst_row(393), g.v_worst_row(98)]
		print("V|", f[0], "|", arm, "|rows ", rows[0], ":", rows[1])
		print("V|", f[0], "|", arm, "|turned ", g.center_landmasses())
		g.warm_render_caches()
		_view(g, "%s/%s_whole_%s.png" % [out, f[0], arm], Vector2(GW, GW / 2) * 0.5, VIEW.x / GW)
		for i in 2:
			_view(g, "%s/%s_x%d_%s.png" % [out, f[0], [4, 16][i], arm], Vector2(GW * 0.5, rows[i]), VIEW.x / GW * [4, 16][i])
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
