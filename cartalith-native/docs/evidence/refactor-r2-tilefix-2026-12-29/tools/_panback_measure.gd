extends Node
## Measures how many zoom tiles are drawn anew when the view pans away and back (the worker's `built` counter), and takes a
## digest of the settled frame at each place, so that two builds can be compared: fewer tiles, the same picture.
## Windowed: `--resolution 1600x900 _panback_measure.tscn`. Prints one `TRIP` line per round trip and one `SUM` line per mode.
## Exit 0 when every trip was measured, 2 when the world or the deep zoom could not be reached. It asserts nothing.
var _vp: SubViewport
var _vh: Node
var _br: Object

func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame

## Waits until no tile is owed and the picture has had time to be drawn.
func _settle() -> bool:
	for i in 1200:
		await get_tree().process_frame
		if _vh.lod_pending() == 0 and not _vh._ef9_wait:
			await _frames(6)
			if _vh.lod_pending() == 0:
				return true
	return false

func _built() -> int:
	return int((_br.lod_worker_stats() as Dictionary).get("built", 0))

## The digest of the map's own rectangle, once two frames 20 apart are equal (`moving` when they never are); the window around
## it holds times that differ from run to run. With `--out DIR` the whole frame is kept as well, `name`.png.
func _digest(name := "") -> String:
	var img: Image
	var last := PackedByteArray()
	for i in 40:
		await RenderingServer.frame_post_draw
		img = _vp.get_texture().get_image()
		var now := img.get_region(Rect2i(_vh.get_global_rect())).get_data()
		if now == last:
			break
		if i == 39:
			return "moving"
		last = now
		await _frames(20)
	var args := OS.get_cmdline_user_args()
	if name != "" and args.size() == 2 and args[0] == "--out":
		img.save_png(args[1].path_join(name + ".png"))
	var c := HashingContext.new()
	c.start(HashingContext.HASH_SHA256)
	c.update(img.get_region(Rect2i(_vh.get_global_rect())).get_data())
	return c.finish().hex_encode().left(12)

## Moves the camera to `to` in `steps` parts, one frame each, as a drag does (1: a jump).
func _pan(to: Vector2, steps: int) -> void:
	var from: Vector2 = _vh._camera.position
	for i in steps:
		_vh._camera.position = from.lerp(to, float(i + 1) / steps)
		_vh._update_lod()
		if steps > 1:
			await get_tree().process_frame

func _ready() -> void:
	_vp = SubViewport.new()
	_vp.size = Vector2i(1600, 900)
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	var app: Node = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await _frames(30)
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	_br = app.bridge
	_vh = app.viewport
	_br.generate({"seed": 483920, "width_km": 800.0, "grid_w": 512, "grid_h": 384, "sea_level": 0.42, "villages": true})
	while _br.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	_vh.refresh()
	await _frames(20)
	for mode: int in [0, -1]:
		_vh.set_ef9_refine(mode)
		_vh.reset_view()
		await _frames(4)
		var again := 0
		var away_n := 0
		var trips := 0
		for zoom: float in [6.0, 9.0, 20.0, 45.0]:
			var guard := 0
			while _vh.zoom() < zoom and guard < 60:
				_vh.zoom_step(1.25)
				guard += 1
				await get_tree().process_frame
			if not await _settle() or not _vh._lod_active:
				print("RESULT could not run: zoom %.1f never settled" % _vh.zoom())
				get_tree().quit(2)
				return
			for steps: int in [1, 8]:
				_vh._drop_lod_cache()
				await _settle()
				await get_tree().create_timer(6.0).timeout  # the zoom's own notice is gone
				var n := 0
				for d: Vector2 in [Vector2(-900, -700), Vector2(900, 0), Vector2(0, 700), Vector2(-1300, 300)]:
					var here: Vector2 = _vh._camera.position
					var live: int = (_vh._lod_tiles as Dictionary).size()
					var tag := "ef%d_z%d_s%d_%d" % [mode, int(zoom), steps, n]
					n += 1
					var f0: String = await _digest(tag + "_before")
					var b0 := _built()
					await _pan(here + d, steps)
					await _settle()
					var b1 := _built()
					var f1: String = await _digest(tag + "_away")
					var held: int = (_vh._lod_cache as Dictionary).size()
					await _pan(here, steps)
					await _settle()
					var b2 := _built()
					var f2: String = await _digest(tag + "_back")
					trips += 1
					away_n += b1 - b0
					again += b2 - b1
					print("TRIP ef9=%d zoom=%.1f steps=%d by=%s live=%d parked=%d away=%d anew=%d there=%s away_frame=%s back=%s same=%s" % [
						mode, _vh.zoom(), steps, d, live, held, b1 - b0, b2 - b1, f0, f1, f2, f0 == f2])
		print("SUM ef9=%d trips=%d drawn_going=%d drawn_anew_coming_back=%d" % [mode, trips, away_n, again])
	print("RESULT measured")
	get_tree().quit(0)
