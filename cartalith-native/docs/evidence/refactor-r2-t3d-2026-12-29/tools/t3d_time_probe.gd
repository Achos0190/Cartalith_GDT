extends Node
## R2 T3-d: how long the exports take, and what the biggest holds. Prints one `TIME <what> <ms>` line an export, from the answer's own `ms` (the overlay
## session: from `begin` to the end of `close`, by the wall). Run by timing.py. Arguments: `time` (all of them at 8192 px), or `mem16` / `band16`: one
## export of 16384 px in one piece, or band by band, for the host to read the process's peak memory. Anything else stops it. Not a probe of the project.

func _ready() -> void:
	get_tree().create_timer(600.0).timeout.connect(func() -> void: get_tree().quit(2))
	var mode := " ".join(OS.get_cmdline_user_args())
	if not mode in ["time", "mem16", "band16"]:
		print("ABORT: ", mode)
		get_tree().quit(2)
		return
	var bridge: Node = load("res://shell/engine_bridge.gd").new()
	add_child(bridge)
	await get_tree().process_frame
	var wg = bridge.world_gen
	var dir := ProjectSettings.globalize_path("user://t3d_time")
	DirAccess.make_dir_recursive_absolute(dir)
	wg.generate_sized(20260906, 1200.0, 1024, 656)
	bridge.has_world = true
	if mode != "time":
		var r: Dictionary = wg.export_raster_png(dir.path_join("m.png"), 16384, false) if mode == "mem16" else wg.export_image(dir.path_join("m.png"), {"width": 16384})
		print("TIME %s %.1f %s" % [mode, r.get("ms", -1.0), r.get("ok", false)])
		get_tree().quit(0 if r.get("ok", false) else 1)
		return
	wg.export_raster_png(dir.path_join("warm.png"), 2048, false)
	for e in [["raster", func() -> Dictionary: return wg.export_raster_png(dir.path_join("a.png"), 8192, false)],
			["png", func() -> Dictionary: return wg.export_image(dir.path_join("b.png"), {"width": 8192})],
			["bigtiff", func() -> Dictionary: return wg.export_image(dir.path_join("c.tif"), {"width": 8192, "format": "bigtiff"})],
			["jpeg", func() -> Dictionary: return wg.export_image(dir.path_join("d.jpg"), {"width": 8192, "format": "jpeg"})],
			["atlas", func() -> Dictionary: return wg.export_channel_atlas(dir.path_join("atlas"))]]:
		var r: Dictionary = e[1].call()
		if not r.get("ok", false):
			print("ABORT: ", e[0], " ", r)
			get_tree().quit(1)
			return
		print("TIME %s %.2f" % [e[0], r["ms"]])
	var t0 := Time.get_ticks_usec()
	var rb: Dictionary = wg.export_session_begin(dir.path_join("s.png"), {"width": 8192, "content": {"labels": true}})
	for b in int(rb["bands"]):
		while not wg.export_session_poll()["band_ready"]:
			OS.delay_msec(1)
		var y0: int = b * int(rb["band_rows"])
		var rows := mini(int(rb["band_rows"]), int(rb["height"]) - y0)
		var px := PackedByteArray()
		px.resize(int(rb["width"]) * rows * 4)
		px.fill(96)
		wg.export_session_submit_tile(b, 0, y0, int(rb["width"]), rows, px)
	var done: Dictionary = wg.export_session_close()
	while done.get("pending", false):
		OS.delay_msec(1)
		done = wg.export_session_close()
	print("TIME session %.2f" % ((Time.get_ticks_usec() - t0) / 1000.0))
	print("DONE" if done.get("ok", false) else "ABORT: session")
	get_tree().quit(0)
