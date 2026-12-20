extends Node
## Committed measurement harness for the export file-size estimate on SMALL grids
## (OUTSTANDING "Export estimate file_bytes ~2x low on 384-cell grids"): for each
## grid, seed, width and format it prices the export (`export_image_estimate`) and
## then writes it (`export_image`), and prints the written file's size beside the
## estimate. Every file is deleted after it is measured.
##
##   godot --headless --path . _exportestimate_probe.tscn -- --grids 384,1024,2048 --widths 2048,4096 --seeds 20260906,7,991733
##
## Flags (all optional): `--grids` (comma list of grid widths; the height is
## 288 for 384 -- the app's small grid -- else `gw * 1311 / 2048`), `--widths`,
## `--seeds`, `--opts-json` (extra export options, a JSON object merged into
## every export, e.g. to turn the plate frame off), `--q` (JPEG quality, default 90), `--fmts` (comma list, default png,jpeg).
## Anything else aborts with exit 2. Prints `  ROW <grid> <seed> <fmt> <width> est <n> file <n> err <pct>`
## per export, then `RESULT: PASS` (every export wrote a file) or `RESULT: FAIL`.

var bridge: Node

func _ints(csv: String) -> Array[int]:
	var out: Array[int] = []
	for p in csv.split(",", false):
		out.append(int(p))
	return out

func _size(path: String) -> int:
	var f := FileAccess.open(path, FileAccess.READ)
	if f == null:
		return -1
	var n := f.get_length()
	f.close()
	return n

func _ready() -> void:
	var grids: Array[int] = [384, 1024, 2048]
	var widths: Array[int] = [2048, 4096]
	var seeds: Array[int] = [20260906, 7, 991733]
	var extra := {}
	var q := 90
	var fmts: PackedStringArray = PackedStringArray(["png", "jpeg"])
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var v: String = args[i + 1] if i + 1 < args.size() else ""
		match args[i]:
			"--grids": grids = _ints(v)
			"--widths": widths = _ints(v)
			"--seeds": seeds = _ints(v)
			"--q": q = int(v)
			"--fmts": fmts = v.split(",", false)
			"--opts-json": extra = JSON.parse_string(v)
			_:
				print("ABORT: unrecognised argument %s" % args[i])
				get_tree().quit(2)
				return
		i += 2
	get_tree().create_timer(3000.0).timeout.connect(func() -> void:
		print("WATCHDOG")
		get_tree().quit(2))
	bridge = load("res://shell/engine_bridge.gd").new()
	add_child(bridge)
	await get_tree().process_frame
	var dir := ProjectSettings.globalize_path("user://_exportestimate_probe")
	DirAccess.make_dir_recursive_absolute(dir)
	var failed := 0
	for g in grids:
		var gh := 288 if g == 384 else int(round(g * 1311.0 / 2048.0))
		for s in seeds:
			bridge.world_gen.generate_sized(s, 1200.0, g, gh)
			bridge.has_world = true
			for w in widths:
				for fmt in fmts:
					var opts: Dictionary = extra.duplicate()
					opts["format"] = fmt
					opts["width"] = w
					if fmt == "jpeg":
						opts["quality"] = q
					var est: Dictionary = bridge.world_gen.export_image_estimate(opts)
					var p := dir.path_join("e.%s" % ("png" if fmt == "png" else "jpg"))
					var r: Dictionary = bridge.world_gen.export_image(p, opts)
					if not bool(r.get("ok", false)):
						print("  FAILED %s: %s" % [opts, String(r.get("error", "?"))])
						failed += 1
						continue
					var bytes := _size(p)
					var e := int(est.get("file_bytes", -1))
					print("  ROW grid %d seed %d %s %d margin %d est %d file %d err %+.1f%%" % [g, s, fmt, w,
						int(est.get("margin_px", -1)), e, bytes, 100.0 * (float(e) - bytes) / bytes])
					DirAccess.remove_absolute(p)
	print("RESULT: %s" % ("PASS" if failed == 0 else "FAIL"))
	get_tree().quit(0 if failed == 0 else 1)
