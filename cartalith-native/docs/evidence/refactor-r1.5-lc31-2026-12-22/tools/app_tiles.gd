## LC-31's pictures by the app's own route: generates a world and saves the deep-zoom tiles the map is drawn from, rivers painted in.
## godot --headless --path <project> --script res://app_tiles.gd -- <out dir> <arm> <tag:seed:km:belt:x,y;x,y> ...
## The arm is only a name here; the wired library reads V_RULE. Prints V|fit lines (`fit.rs`).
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
		var p := {"use_gpu": false}
		if f[3] == "1":
			p.merge({"world_structure.continentality": 0.30, "world_structure.fragmentation": 0.50, "world_structure.tectonic_energy": 0.60,
				"world_structure.ocean_depth": 0.60, "world_structure.hotspot_density": 0.20, "world_structure.enabled": true})
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		g.set_look("Satellite relief")
		g.generate_sized(int(f[1]), float(f[2]), GW, g.reference_grid_height(GW, false))
		g.warm_render_caches()
		print("V|", f[0], "|", arm, "|fit\n", g.v_fit())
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
