## This lane's pictures for the owner, drawn by the app's own library: a world is generated as New world does it, and the picture is stitched from the deep-zoom
## tiles the map itself is drawn from. The same library makes both sides; only the switches named in the environment variable C11_ON differ, which
## the picture build reads (`pic_build.py`: they have no row in the table of settings yet). After C-7's `on_tiles.gd`; the towns and the look's settings are written beside the frames.
## godot --headless --path <project> --script res://on_tiles.gd -- <out dir> <off|on> <tag:seed:km:planet:archetype:cells across:north,south:x,y,zoom;...[:ice]> ...
extends SceneTree

const VIEW := Vector2(950, 610)
## `ARCHETYPES` in `cartalith-godot/src/lib.rs`: continentality, fragmentation, tectonic energy, ocean depth, hotspot density.
const KNOBS := {"earth": [0.30, 0.50, 0.60, 0.60, 0.20], "volcanic": [0.05, 1.00, 0.90, 0.80, 1.00], "archipelago": [0.15, 0.90, 0.80, 0.30, 0.50], "rift": [0.40, 0.35, 0.75, 0.55, 0.30]}
const LOOKS := {"sat": "Satellite relief", "nat": "Natural Vibrant"}
var _gw := 0

func _init() -> void:
	var a := OS.get_cmdline_user_args()
	for spec in a.slice(2):
		var f: PackedStringArray = spec.split(":")
		_gw = int(f[5])
		var g = ClassDB.instantiate("WorldGen")
		var k: Array = KNOBS.get(f[4], [0.0, 0.0, 0.0, 0.0, 0.0])
		var p := {"use_gpu": false, "world_structure.continentality": k[0], "world_structure.fragmentation": k[1],
			"world_structure.tectonic_energy": k[2], "world_structure.ocean_depth": k[3], "world_structure.hotspot_density": k[4], "world_structure.enabled": true}
		if f[4] == "classic":
			p = {"use_gpu": false, "world_structure.enabled": false}
		if f[3] == "1":
			p["world"] = true
		if f[6] != "":
			p["climate.lat_n"] = float(f[6].split(",")[0])
			p["climate.lat_s"] = float(f[6].split(",")[1])
		if f.size() > 8 and f[8] == "ice":  # the strongest ice the two sliders allow
			p["passes.glacial_kg"] = 1.0
			p["passes.glacial_passes"] = 30
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("params: ", said)
		g.set_quality_tier("Quality")
		print("generated ", f[0], " ", a[1], " ", g.generate_sized(int(f[1]), float(f[2]), _gw, g.reference_grid_height(_gw, f[3] == "1")), " C11_ON ", OS.get_environment("C11_ON"))
		var towns := FileAccess.open("%s/%s_%s_towns.txt" % [a[0], f[0], a[1]], FileAccess.WRITE)
		for t in g.get_settlements():
			towns.store_line("%d %d %s %d %s" % [t["x"], t["y"], t["kind"], t["population"], t["name"]])
		towns.close()
		for look in LOOKS:
			if not g.set_look(LOOKS[look]):
				printerr("no look ", LOOKS[look])
			g.warm_render_caches()
			print("look ", look, " ", JSON.stringify(g.get_appearance()), " npr ", JSON.stringify(g.get_npr()))
			_view(g, "%s/%s_%s_0_%s.png" % [a[0], f[0], look, a[1]], Vector2(_gw, g.get_height()) * 0.5, minf(VIEW.x / _gw, VIEW.y / g.get_height()))
			var n := 0
			for place in f[7].split(";"):
				var c: PackedStringArray = place.split(",")
				n += 1
				_view(g, "%s/%s_%s_%d_%s.png" % [a[0], f[0], look, n, a[1]], Vector2(float(c[0]), float(c[1])), VIEW.x / _gw * float(c[2]))
	quit()

## The frame of `VIEW` pixels around `mid` (cells) at `ppc` pixels a cell, from the tiles of the level the map would use there.
func _view(g, path: String, mid: Vector2, ppc: float) -> void:
	var size := Vector2(_gw, g.get_height())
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
	print("saved ", path, " level ", z, " pixels a cell ", ppc)
