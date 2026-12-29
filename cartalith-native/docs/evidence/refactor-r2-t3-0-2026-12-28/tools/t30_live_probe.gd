extends Node
## T3-0: the live export methods that `_exportoptions_probe.gd` does not reach, on two small worlds (a region, a planet), each file and
## each answer written under `user://t30_live`, so that the folders of two builds can be compared byte for byte (live.sh). Not a probe of the project.

func _say(f: FileAccess, name: String, r: Dictionary) -> void:
	for k in ["ms", "path", "dir", "paths", "files"]:
		r.erase(k)
	f.store_line("%s %s" % [name, var_to_str(r).replace("\n", " ")])

func _ready() -> void:
	get_tree().create_timer(900.0).timeout.connect(func() -> void: get_tree().quit(2))
	var bridge: Node = load("res://shell/engine_bridge.gd").new()
	add_child(bridge)
	await get_tree().process_frame
	var wg = bridge.world_gen
	var root := ProjectSettings.globalize_path("user://t30_live")
	for world in [["region", 20260906, 1200.0, 1024, 656, false], ["planet", 12345, 40000.0, 1024, 512, true]]:
		var dir := root.path_join(world[0])
		DirAccess.make_dir_recursive_absolute(dir)
		var f := FileAccess.open(dir.path_join("answers.txt"), FileAccess.WRITE)
		if world[5]:
			_say(f, "params", {"set": wg.set_params({"world": true})})
		wg.generate_sized(world[1], world[2], world[3], world[4])
		bridge.has_world = true
		var p := func(n: String) -> String: return dir.path_join(n)
		_say(f, "raster", wg.export_raster_png(p.call("raster.png"), 2048, false))
		var fans: Variant = wg.river_delta_stats().get("fans", 0)  # the raster above paints them; a world with none says nothing about deltas
		_say(f, "delta", {"fans": fans})
		if world[0] == "region" and int(fans) < 1:
			push_error("t30_live_probe: the region world draws no delta fan")
			get_tree().quit(1)
			return
		_say(f, "raster_p3", wg.export_raster_png(p.call("raster_p3.png"), 2048, false, "Display P3"))
		_say(f, "tiled", wg.export_raster_png(p.call("tiles"), 2048, true))
		_say(f, "image_4k", wg.export_image(p.call("image_4k.png"), {"width": 4096}))
		_say(f, "stroked", wg.export_image(p.call("stroked.png"), {"width": 2048, "style": {"look": "Antique Parchment"}}))
		_say(f, "jpeg", wg.export_image(p.call("image.jpg"), {"width": 2048, "format": "jpeg"}))
		_say(f, "sheet_plan", wg.print_sheet_plan("A4", true))
		_say(f, "sheet", wg.export_print_sheet(p.call("image.jpg"), p.call("sheet.pdf"), {"page": "A4", "landscape": true, "date": "2026-12-28"}))
		_say(f, "height", wg.export_heightmap_png(p.call("height.png"), 2048))
		_say(f, "previews", wg.export_layer_previews(p.call("previews")))
		_say(f, "atlas", wg.export_channel_atlas(p.call("atlas")))
		_say(f, "snapshot", wg.export_snapshot_png(p.call("snapshot.png"), world[3] / 3, world[4] / 2, 40, 512))
		_say(f, "estimate", {"jpeg": wg.export_image_estimate({"width": 4096, "format": "jpeg"}).get("file_bytes"), "png": wg.export_image_estimate({"width": 4096}).get("file_bytes")})
		_say(f, "refused", wg.export_image(p.call("no.png"), {"width": 3000}))
		_say(f, "atlas_status", {"bytes_text": wg.atlas_status().get("bytes_text")})
		var rb: Dictionary = wg.export_session_begin(p.call("session.png"), {"width": 2048, "content": {"settlements": true, "labels": true}})
		_say(f, "session", rb.duplicate())
		for b in int(rb.get("bands", 0)):
			var y0 := b * int(rb["band_rows"])
			var rows := mini(int(rb["band_rows"]), int(rb["height"]) - y0)
			var px := PackedByteArray()
			px.resize(int(rb["width"]) * rows * 4)
			_say(f, "tile", wg.export_session_submit_tile(b, 0, y0, int(rb["width"]), rows, px))
		_say(f, "finish", wg.export_session_finish())
		f.close()
	print("DONE")
	get_tree().quit(0)
