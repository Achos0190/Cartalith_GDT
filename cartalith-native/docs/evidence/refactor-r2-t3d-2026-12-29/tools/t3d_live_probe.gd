extends Node
## R2 T3-d: what T3-0's live probe does not reach. Drawn overlay tiles over more than one band (PNG, BigTIFF and JPEG), a print sheet of such a
## picture, a Cancel at three moments, and a destination that cannot be written, for every way out. Each answer and the list of files left behind go to
## `user://t3d_live/<world>/answers.txt`, so that the folders of two builds can be compared byte for byte (live2.py). Not a probe of the project.

var wg: Object
var f: FileAccess
var dir := ""

func _p(n: String) -> String:
	return dir.path_join(n)

## An answer without its time; the destination folder is the same text on both sides once the host has cut the scratch root out.
func _say(name: String, r: Dictionary) -> void:
	r.erase("ms")
	f.store_line("%s %s" % [name, var_to_str(r).replace("\n", " ")])

## Every file and folder under `at`, with its size: what an abandoned or refused export has left.
func _left(what: String, at: String) -> void:
	var out := PackedStringArray()
	var todo := [at]
	while not todo.is_empty():
		var d: String = todo.pop_back()
		for s in DirAccess.get_directories_at(d):
			out.append(s + "/")
			todo.append(d.path_join(s))
		for n in DirAccess.get_files_at(d):
			out.append("%s:%d" % [n, FileAccess.get_file_as_bytes(d.path_join(n)).size()])
	out.sort()
	f.store_line("  left after %s: %s" % [what, ", ".join(out)])

## One overlay tile of premultiplied colour, transparent in stripes: a pattern of its place, so that a shifted or lost tile changes the file.
func _tile(x0: int, y0: int, w: int, h: int) -> PackedByteArray:
	var row := PackedByteArray()
	row.resize(w * 4)
	for x in w:
		var a: int = 0 if (x + x0) / 64 % 3 == 0 else ((x + x0) * 7) % 256
		row.encode_u32(x * 4, (a * ((x + x0) % 97) / 97) | ((a / 2) << 8) | ((a * (y0 % 13) / 13) << 16) | (a << 24))
	var px := PackedByteArray()
	for y in h:
		px.append_array(row)
	return px

## A whole session: `upto` bands submitted (all when negative), each in two tiles, then closed as the shell closes it.
func _session(name: String, path: String, opts: Dictionary, upto := -1) -> Dictionary:
	var rb: Dictionary = wg.export_session_begin(path, opts)
	while String(rb.get("error", "")).contains("still stopping"):  # the cancelled one before it; how long that takes is a time, not an answer
		OS.delay_msec(20)
		rb = wg.export_session_begin(path, opts)
	_say(name + " begin", rb.duplicate())
	if not rb.get("ok", false):
		return rb
	var bands: int = rb["bands"]
	for b in (bands if upto < 0 else mini(upto, bands)):
		var ready := false
		while not ready:
			var poll: Dictionary = wg.export_session_poll()
			if not poll.get("ok", false):
				_say(name + " poll", poll)
				return poll
			ready = poll["band_ready"]
			OS.delay_msec(2)
		var y0: int = b * int(rb["band_rows"])
		var rows := mini(int(rb["band_rows"]), int(rb["height"]) - y0)
		var half: int = int(rb["width"]) / 2 + 5
		for t in [[0, half], [half, int(rb["width"]) - half]]:
			_say(name + " tile", wg.export_session_submit_tile(b, t[0], y0, t[1], rows, _tile(t[0], y0, t[1], rows)))
	if upto >= 0:
		return rb
	var done: Dictionary = wg.export_session_close()
	while done.get("pending", false):
		OS.delay_msec(5)
		done = wg.export_session_close()
	_say(name + " close", done.duplicate())
	return done

func _ready() -> void:
	get_tree().create_timer(1200.0).timeout.connect(func() -> void: get_tree().quit(2))
	var bridge: Node = load("res://shell/engine_bridge.gd").new()
	add_child(bridge)
	await get_tree().process_frame
	wg = bridge.world_gen
	var root := ProjectSettings.globalize_path("user://t3d_live")
	for world in [["region", 20260906, 1200.0, 768, 492, false], ["planet", 12345, 40000.0, 768, 384, true]]:
		dir = root.path_join(world[0])
		DirAccess.make_dir_recursive_absolute(dir)
		f = FileAccess.open(_p("answers.txt"), FileAccess.WRITE)
		wg.set_params({"world": world[5]})
		wg.generate_sized(world[1], world[2], world[3], world[4])
		bridge.has_world = true
		var all := {"settlements": true, "ways": true, "labels": true}
		_session("png 16384", _p("s16384.png"), {"width": 16384, "content": all})
		_session("bigtiff 4096", _p("s4096.tif"), {"width": 4096, "format": "bigtiff", "content": all})
		_session("png 4096, Display P3", _p("s4096_p3.png"), {"width": 4096, "color_space": "Display P3", "content": all})
		var jp := _session("jpeg 4096, Antique Parchment", _p("s4096.jpg"), {"width": 4096, "format": "jpeg", "quality": 70, "style": {"look": "Antique Parchment"}, "content": all})
		_say("sheet", wg.export_print_sheet(_p("s4096.jpg"), _p("sheet.pdf"), {"page": "A3", "landscape": true, "date": "2026-12-29", "margin_px": jp.get("margin_px", 0)}))
		# Cancel: before the snapshot is built, after one band, and with every band in but the file not closed.
		for c in [["at once", 0], ["after a band", 1], ["before the close", 99]]:
			var cd := _p("cancel_%d" % c[1])
			DirAccess.make_dir_recursive_absolute(cd)
			for ext in ["png", "tif", "jpg"]:
				_session("cancel %s %s" % [c[0], ext], cd.path_join("c." + ext), {"width": 16384, "format": {"png": "png", "tif": "bigtiff", "jpg": "jpeg"}[ext], "content": all}, c[1])
				f.store_line("  while it runs: %d file(s)" % DirAccess.get_files_at(cd).size())
				_say("cancel %s abort" % c[0], wg.export_session_abort())
				_say("cancel state", {"state": String(wg.export_session_state()), "again": wg.export_session_abort(), "poll": wg.export_session_poll()})
			OS.delay_msec(1500)
			_left("a cancel " + c[0], cd)
		# A session that goes wrong is dropped with its file: a tile too short, a band left open.
		var bd := _p("broken")
		DirAccess.make_dir_recursive_absolute(bd)
		_session("a short tile", bd.path_join("b.png"), {"width": 2048, "content": all}, 0)
		_say("a short tile", wg.export_session_submit_tile(0, 0, 0, 64, 64, PackedByteArray([1, 2, 3])))
		_session("no tiles", bd.path_join("n.png"), {"width": 2048, "content": all}, 0)
		_say("no tiles", wg.export_session_finish())
		_left("a broken session", bd)
		# No way to write: a file where a folder should be, a folder where the file should be, a name Windows refuses, a read-only file.
		var ud := _p("unwritable")
		DirAccess.make_dir_recursive_absolute(ud.path_join("taken.png"))
		var bf := FileAccess.open(ud.path_join("blocker"), FileAccess.WRITE)
		bf.store_string("not a folder")
		bf.close()
		bf = FileAccess.open(ud.path_join("locked.png"), FileAccess.WRITE)
		bf.store_string("older picture")
		bf.close()
		FileAccess.set_read_only_attribute(ud.path_join("locked.png"), true)
		for at in ["blocker/x.png", "taken.png", "a?b.png", "locked.png"]:
			var to := ud.path_join(at)
			_say("unwritable raster " + at, wg.export_raster_png(to, 2048, false))
			_say("unwritable tiles " + at, wg.export_raster_png(to.path_join("t") if at == "taken.png" else to, 2048, true) if at != "taken.png" else {"skipped": true})
			for form in ["png", "bigtiff", "jpeg"]:
				_say("unwritable image %s %s" % [form, at], wg.export_image(to, {"width": 2048, "format": form}))
				_session("unwritable session %s %s" % [form, at], to, {"width": 2048, "format": form, "content": all})
			_say("unwritable height " + at, wg.export_heightmap_png(to, 2048))
			_say("unwritable snapshot " + at, wg.export_snapshot_png(to, world[3] / 3, world[4] / 2, 40, 256))
			_say("unwritable sheet " + at, wg.export_print_sheet(_p("s4096.jpg"), to, {"page": "A4"}))
		for at in ["blocker", "a?b", "locked.png"]:
			_say("unwritable atlas " + at, wg.export_channel_atlas(ud.path_join(at)))
			_say("unwritable previews " + at, wg.export_layer_previews(ud.path_join(at)))
		_left("the refused exports", ud)
		FileAccess.set_read_only_attribute(ud.path_join("locked.png"), false)
		f.store_line("  the older picture reads: %s" % FileAccess.get_file_as_string(ud.path_join("locked.png")).left(20))
		f.close()
	print("DONE")
	get_tree().quit(0)
