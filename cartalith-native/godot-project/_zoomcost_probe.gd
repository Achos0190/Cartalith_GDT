extends Node
## **Main-thread cost on the zoom, sharpen and pan paths** (owner ruling
## 2026-09-28, relayed with the repaint row `OUTSTANDING_WORK.md` "The
## colour-texture repaint blocks the main thread ...": *a freeze during
## generation or simulation is acceptable; what must be fast is zooming and
## sharpening*). Measurement only; it changes nothing but its own world and
## the window's vsync.
##
## MUST run windowed (frame_post_draw never fires under headless):
##   Godot_v4.7.1-stable_win64_console.exe --path . _zoomcost_probe.tscn -- --out DIR
##     [--grid 2048x1311] [--seed 24601] [--vsync off|on] [--overlays shown|hidden]
##     [--notches N] [--layer-costs] [--shots] [--bank on|off] [--vp WxH] [--force-touch] [--tag NAME]
##
## Every flag above is read in `_ready`; an unknown one aborts. `--force-touch`
## is not read here: `dcc_shell.gd` reads it from the same argument list and
## builds the phone shell. `--vp WxH` hosts the app in a `SubViewport` of that
## size (the phone is 1080x2340, taller than most desktop screens, so a window
## of that size would be clamped); without it the app fills a 1600x1000
## window. `--tag` names the output files.
##
## **What "sharp" means (2026-09-28, overlay layer cache).** Since the overlay
## caches its costly layers and rebuilds them over several frames after a zoom
## (`map_overlay.gd`'s "Layer cache" block), a notch is not finished when the
## deep-zoom tiles have landed: the overlay may still be rebuilding. A notch
## and the pan now wait for both (`lod_pending() == 0` and the overlay's
## `pending_builds() == 0`), so the worst frame recorded includes every frame
## of that rebuild -- the cost is not allowed to hide after the measurement.
## `overlay_frames` is how many frames the overlay took to catch up.
##
## `--shots`: instead of the timing legs, every layer is switched on and the
## map is captured at fit and at zoom 1, 4, 16, 32 and 64 (absolute camera zoom, the
## navpad's `zoom_step` at the view centre), each once everything is sharp and
## 10 more frames have drawn, plus once more at zoom 16 after the pan leg's own
## 120-frame pan (`pan16`) -- the view a cached layer must still draw right.
## Then the mid-zoom frames (`MID_CAPTURE`): `shot_<tag>_notch7_fNN.png` and `shot_<tag>_x4to16_fNN.png`, frames NN after
## one move from a settled view, and `mid <move> ... tiles filled in <f> frames / <ms> ms`.
## PNGs go to `--out` as `shot_<tag>_<name>.png`; compare two runs' PNGs with
## any image diff (the overlay change that added this measured its own with
## `_zoomcost_diff.py`, kept in that lane's scratch, not in the tree).
##
## Vsync is OFF by default, so a frame's wall time is the work in it, not the
## wait for the display: a frame over 16.7 ms here is a frame that could not
## have made 60 Hz. `--overlays shown` (the default) keeps the layers a fresh
## app shows, because that is what the user zooms; `hidden` is the control that
## separates the overlay's redraw from the map's own work.
##
## Legs:
## - `idle`: 60 frames with nothing moving -- the floor every other number sits on.
## - `redraw`: 10 frames, each asking the overlay to redraw at a fixed camera --
##   the cost a camera move pays for the overlay alone (`_update_lod()` queues
##   it on every move).
## - `notch`: from fit, `--notches` wheel notches (`ZOOM_WHEEL_STEP`, 1.15, at
##   the viewport centre -- the navpad's `zoom_step`), each followed by frames
##   until every requested deep-zoom tile has landed ("sharpened") or `SHARP_FRAMES`
##   frames. Per notch: the synchronous `zoom_step` call, the first frame after
##   it, the worst frame while sharpening, frames and wall time to sharp.
## - `pan`: 120 frames of a 6 px/frame pan at zoom 16 (the pyramid is up),
##   `_lodsweep_probe.gd`'s own pan.
## - `--layer-costs` (instead of the legs above): the overlay redraw with ONE
##   layer shown at a time, at fit and at zoom 16, 10 redraws each -- which
##   layer the overlay's per-move cost belongs to. `none` is every layer hidden.
##
## A frame's time is the wall time between two `frame_post_draw`s; its
## `process_ms` is Godot's own `Performance.TIME_PROCESS` for it.
## Result: a measurement; windowed only ("MUST run windowed"). Command per the header: `_zoomcost_probe.tscn -- --out DIR
## [--grid 2048x1311] [--seed 24601] [--vsync off|on] [--overlays shown|hidden] [--notches N] [--layer-costs] [--shots]
## [--vp WxH] [--force-touch] [--tag NAME]`; an unknown flag prints `unknown arg <a>` and exits 2. Prints `  idle frame
## ms: ...`, `  overlay redraw at fit, ms/frame: ...`, per-notch `call / first / worst / sharp in <n> frames` rows, `
## pan at x16 frame ms: ...`, `  frames over <ms> ms: <n>` (or per-layer redraw medians with `--layer-costs`, or `shot
## ... -> <path>` lines with `--shots`) and `PROBE-RESULT: DONE`; it writes JSON and PNG output into `--out`. Exit 0
## after `PROBE-RESULT: DONE` whatever it measured, except the one check below (exit 1); 2 for headless, an unknown flag,
## or `PROBE-RESULT: ABORT no world`.
## **One check** (2026-12-08): `river_stretches <where>: rows <n> stretches <m> max dpx <d> ...`, at the fit and after the
## last notch, then `FAIL: ...` and exit 1 if `MapOverlay._river_stretches` (one native transform and slices) differs
## from the per-point `_point_to_screen` walk it replaced (`_stretches_ref` below, that walk verbatim): a different cut,
## a point more than 0.01 px off, or a length more than 0.01 px off. Positive control: some rows and stretches compared
## (0 of either fails). Mutant: the transform's origin dropped (`rect.position` -> `Vector2.ZERO`) turns it red.
## **Second check** (2026-12-08): `content redraws during notches: <n> (bank landings <m>)`, then `FAIL: ...` and exit 1
## when a landed bank answer cost a content redraw. It protects `MapOverlay.bank_stale`: a landed answer (one per new zoom
## step) must re-key the marker layers for a background rebuild, never bump `_content_gen` (a synchronous rebuild of every
## cached layer: one 38-117 ms frame per notch before). `m > 0` is the positive control; with `--bank off` there are no
## landings and the check is skipped. Mutant: `bank_stale` back to `queue_redraw()` turns it red.
## **Third check** (2026-12-08): `warm listing: jobs <n> cull key kept <bool>`, then `FAIL: ...` and exit 1 when listing
## the glyph pre-warm (`MapOverlay._list_warm_queue`, at the fit) moved the live label cull's key: the listing must take
## the cull once at the zoom on screen, not re-run it for each neighbouring zoom (8.5-14.6 ms a notch at 2 048 cells
## before). `n > 0` is the positive control. Mutant: `_ensure_live_label_cull()` back in `_list_label_glyphs` turns it red.
## **Tile fill time** (2026-12-12, Ruling JY item 1): each notch row also prints `tiles in <f> frames / <ms> ms`, the last
## frame on which `lod_pending()` was non-zero -- the deep-zoom tile fill alone (the `sharp` time also waits for the overlay).
## Measurement only, no check: a time to full detail is judged against another arm, never against a fixed figure.
## **Fourth check: no wait may time out** (2026-12-15, MISTAKES.md "a timed-out wait must print or fail"). Every wait
## for `_sharp()` (each notch, the pan's start and settle, every `--shots` view and mid move, `--layer-costs`' zoom) is
## at most `SHARP_FRAMES`; one that runs out prints `WAIT-TIMEOUT <where>: <limit> frames, tiles pending <n>, overlay
## pending <m>`, and the run ends `FAIL: <k> wait(s) timed out ...`, exit 1, after `PROBE-RESULT: DONE`. Before, the
## phone's (`--vp 1080x2340`) fit and x16 shots, its pan16 start and the x4-to-x16 mid move ran out at 300 frames and
## were captured or timed with 30-62 tiles missing, silently; the limit is now 900 (`SHARP_FRAMES`).
## `--shots` also prints each view's `settled in <f> frames` (0 for `pan16` when the pan ended sharp).

## `--bank off` (ablation, 2026-11-23): the overlay gets no bank resolver, so `_bank_sync` never calls the engine and every marker
## stands on its cell (Ruling HG's cost removed, to measure it).
var _bank := true

const WHEEL := 1.15
const PAN_ZOOM := 16.0
const PAN_PX := 6.0
const PAN_FRAMES := 120
## The most frames any wait for `_sharp()` runs (the fourth check in the header). 900 since 2026-12-15, 300 before: the
## phone form (`--vp 1080x2340`, the desktop shell in a 1080x2340 view) needs 360-470 frames to fill its fit (172
## tiles, zoom 7.9) and its x16 view (179 tiles), measured on this PC with vsync off at 3-4 ms a frame, debug and
## release DLL alike; the tile worker is busy the whole time (cap full, synthesis-bound). 900 is about twice the worst
## of those, a labelled margin, and costs nothing on a view that settles sooner (every wait ends at `_sharp()`).
const SHARP_FRAMES := 900
const BAR_MS := 1000.0 / 60.0
## Every wait that ran out of frames before the view was sharp, as `<where>: <state>` (see `_timed_out`). A
## non-empty list prints `FAIL: ... wait(s) timed out` and exits 1 at the end of every mode (MISTAKES.md, "a
## timed-out wait must print or fail": until 2026-12-15 a 300-frame wait here ran out silently and the run passed).
var _timeouts: Array[String] = []
## `--shots`' mid-zoom capture frames, counted from the move (`_run_shots`).
const MID_CAPTURE := [1, 2, 4, 8, 16, 32]
const HIDE := ["territory", "provinces", "settlements", "roads", "sea_routes",
	"landmarks", "landmark_rejects", "urban_layouts", "rivers", "conflict"]

var _out := "user://zoomcost/"
var _grid := Vector2i(2048, 1311)
var _seed := 24601
var _vsync := false
var _overlays := true
var _notches := 24
var _layer_costs := false
var _shots := false
var _tag := "desk"
## `--vp`'s host, or null for the window itself.
var _vp: SubViewport = null
var _app: Node
var _vh: Control
var _br: Node
var _last_us := 0


func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		printerr("PROBE-CANNOT-RUN: headless"); get_tree().quit(2); return
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		match args[i]:
			"--out": _out = args[i + 1]; i += 1
			"--seed": _seed = int(args[i + 1]); i += 1
			"--notches": _notches = int(args[i + 1]); i += 1
			"--vsync": _vsync = args[i + 1] == "on"; i += 1
			"--overlays": _overlays = args[i + 1] != "hidden"; i += 1
			"--layer-costs": _layer_costs = true
			"--shots": _shots = true
			"--bank": _bank = args[i + 1] != "off"; i += 1
			"--force-touch": pass
			"--tag": _tag = args[i + 1]; i += 1
			"--vp":
				var v := args[i + 1].split("x")
				_vp = SubViewport.new()
				_vp.size = Vector2i(int(v[0]), int(v[1]))
				_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
				_vp.gui_embed_subwindows = true
				i += 1
			"--grid":
				var p := args[i + 1].split("x")
				_grid = Vector2i(int(p[0]), int(p[1])); i += 1
			_:
				printerr("unknown arg ", args[i]); get_tree().quit(2); return
		i += 1
	DisplayServer.window_set_size(Vector2i(1600, 1000) if _vp == null else Vector2i(540, 540))
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if _vsync else DisplayServer.VSYNC_DISABLED)
	await get_tree().process_frame
	_app = load("res://shell/app.tscn").instantiate()
	if _vp != null:
		add_child(_vp)
		_vp.add_child(_app)
	else:
		add_child(_app)
	await get_tree().create_timer(1.0).timeout
	_vh = _app.viewport
	_br = _app.bridge
	if _app.open_project_dialog != null:
		_app.open_project_dialog.hide()
	DirAccess.make_dir_recursive_absolute(_out)
	get_tree().quit(await _run())


## Waits for the next drawn frame; returns its wall time and process time, ms.
func _frame() -> Dictionary:
	await RenderingServer.frame_post_draw
	var now := Time.get_ticks_usec()
	var ms := (now - _last_us) / 1000.0
	_last_us = now
	return {"ms": ms, "process_ms": Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0}


## Overlay layers still rebuilding after a camera move; 0 for an overlay that
## predates the layer cache, which rebuilt everything inside the move's frame.
func _ov_pending() -> int:
	return int(_vh.overlay.pending_builds()) if _vh.overlay.has_method("pending_builds") else 0


## Tiles landed AND the overlay caught up -- see the header's "What sharp means".
func _sharp() -> bool:
	return _vh.lod_pending() == 0 and _ov_pending() == 0


## Records and prints one wait that reached its frame limit with the view not sharp: the place, the limit and what
## was still outstanding, so a reader sees a timeout instead of a number that is secretly the limit. Must be called
## only when the wait really ran out (never for a wait that ended sharp).
func _timed_out(where: String, limit: int) -> void:
	var what := "%s: %d frames, tiles pending %d, overlay pending %d" % [where, limit, _vh.lod_pending(), _ov_pending()]
	_timeouts.append(what)
	print("  WAIT-TIMEOUT ", what)


## Waits up to `limit` frames for `_sharp()`. Returns the frames waited; a wait that runs out is recorded by
## `_timed_out(where, ...)`. The single wait every leg but the notch loop (which times its own frames) uses.
func _wait_sharp(where: String, limit: int = SHARP_FRAMES) -> int:
	for k in range(1, limit + 1):
		await _frame()
		if _sharp():
			return k
	_timed_out(where, limit)
	return limit


## The exit code every mode ends with: 1 when any wait timed out (printed as one `FAIL:` line), else `code`.
func _verdict(code: int) -> int:
	if not _timeouts.is_empty():
		print("FAIL: %d wait(s) timed out before the view was sharp: %s" % [_timeouts.size(), "; ".join(_timeouts)])
		return 1
	return code


func _stats(v: PackedFloat64Array) -> Dictionary:
	if v.is_empty():
		return {}
	var s := v.duplicate()
	s.sort()
	return {"median": s[s.size() / 2], "min": s[0], "max": s[s.size() - 1], "n": s.size()}


func _run() -> int:
	_br.generate({"seed": _seed, "width_km": 1200.0, "grid_w": _grid.x, "grid_h": _grid.y,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while _br.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.5).timeout
	if not _br.has_world:
		print("PROBE-RESULT: ABORT no world"); return 2
	if not _bank:
		_vh.overlay.set_bank_resolver(Callable())
	if not _overlays:
		for l in HIDE:
			_vh.set_layer_visible(l, false)
	_vh.reset_view()
	for k in 10:
		await _frame()
	var out := {"grid": [_grid.x, _grid.y], "seed": _seed, "vsync": _vsync, "overlays": _overlays,
		"tag": _tag, "vp": [_vh.size.x, _vh.size.y]}
	if _layer_costs:
		return await _run_layer_costs(out)
	if _shots:
		return await _run_shots()

	var stretch_bad := _check_stretches("fit")
	var warm_bad := _check_warm_listing()
	## idle
	var idle := PackedFloat64Array()
	for k in 60:
		idle.append((await _frame())["ms"])
	out["idle"] = _stats(idle)

	## redraw: the overlay alone, at fit, at a fixed camera
	var redraw := PackedFloat64Array()
	for k in 10:
		_vh.overlay.queue_redraw()
		redraw.append((await _frame())["ms"])
	out["redraw_fit"] = _stats(redraw)

	## notch: from fit toward the deepest zoom
	_vh.reset_view()
	for k in 5:
		await _frame()
	var notches := []
	var breaches := []
	var gen0: int = _vh.overlay._content_gen
	var bank0: int = _vh.overlay._bank_rev
	for n in _notches:
		var t0 := Time.get_ticks_usec()
		_vh.zoom_step(WHEEL)
		var call_ms := (Time.get_ticks_usec() - t0) / 1000.0
		var frames := PackedFloat64Array()
		var procs := PackedFloat64Array()
		var t_start := Time.get_ticks_usec()
		var f := 0
		var ov_frames := 0
		var lod_frames := 0
		var lod_ms := 0.0
		while f < SHARP_FRAMES:
			var fr := await _frame()
			frames.append(fr["ms"]); procs.append(fr["process_ms"])
			f += 1
			if _ov_pending() > 0:
				ov_frames = f
			if _vh.lod_pending() > 0:
				lod_frames = f
				lod_ms = (Time.get_ticks_usec() - t_start) / 1000.0
			if _sharp():
				break
		if not _sharp():
			_timed_out("notch %d" % (n + 1), SHARP_FRAMES)
		var row := {"notch": n + 1, "zoom": _vh.zoom(), "lod": _vh.lod_active(), "call_ms": call_ms,
			"first_frame_ms": frames[0], "worst_frame_ms": _stats(frames)["max"],
			"worst_process_ms": _stats(procs)["max"], "frames_to_sharp": f, "overlay_frames": ov_frames,
			"ms_to_sharp": (Time.get_ticks_usec() - t_start) / 1000.0, "sharp": _sharp(),
			"lod_frames": lod_frames, "lod_ms": lod_ms}
		notches.append(row)
		for j in frames.size():
			if frames[j] > BAR_MS:
				breaches.append({"leg": "notch", "notch": n + 1, "frame": j, "ms": frames[j], "process_ms": procs[j], "zoom": row["zoom"]})
		print("  notch %2d  zoom %6.2f lod %-5s  call %6.2f ms  first %6.2f  worst %6.2f (process %6.2f)  sharp in %3d frames (overlay %2d) / %7.1f ms  tiles in %3d frames / %7.1f ms" % [
			n + 1, row["zoom"], str(row["lod"]), call_ms, row["first_frame_ms"], row["worst_frame_ms"], row["worst_process_ms"], f, ov_frames, row["ms_to_sharp"], lod_frames, lod_ms])
	out["notches"] = notches
	out["content_redraws"] = int(_vh.overlay._content_gen) - gen0
	out["bank_landings"] = int(_vh.overlay._bank_rev) - bank0
	print("  content redraws during notches: %d (bank landings %d)" % [out["content_redraws"], out["bank_landings"]])
	var redraw_bad: bool = _bank and (out["bank_landings"] == 0 or out["content_redraws"] > 0)
	if redraw_bad:
		print("FAIL: a landed bank answer must re-key the marker layers, never redraw the content (or no bank job landed)")
	stretch_bad = _check_stretches("deep") or stretch_bad

	## pan at zoom 16, pyramid up
	_vh.reset_view()
	for k in 3:
		await _frame()
	_vh.zoom_step(PAN_ZOOM / _vh.zoom())
	await _wait_sharp("pan start x16")
	var pan := PackedFloat64Array()
	var pan_proc := PackedFloat64Array()
	for k in PAN_FRAMES:
		_pan_one()
		var fr := await _frame()
		pan.append(fr["ms"]); pan_proc.append(fr["process_ms"])
		if fr["ms"] > BAR_MS:
			breaches.append({"leg": "pan", "frame": k, "ms": fr["ms"], "process_ms": fr["process_ms"]})
	## The frames after the last pan step until everything is sharp: a rebuild
	## the pan started must be paid for somewhere, and it is counted here.
	var settle := PackedFloat64Array()
	for k in SHARP_FRAMES:
		if _sharp():
			break
		var fr := await _frame()
		settle.append(fr["ms"])
		if fr["ms"] > BAR_MS:
			breaches.append({"leg": "pan_settle", "frame": k, "ms": fr["ms"], "process_ms": fr["process_ms"]})
	if not _sharp():
		_timed_out("pan settle", SHARP_FRAMES)
	out["pan"] = _stats(pan)
	out["pan_process"] = _stats(pan_proc)
	out["pan_settle"] = _stats(settle)
	## The raw frame times too, so a reader can take any percentile.
	out["pan_frames"] = pan
	out["pan_settle_frames"] = settle
	out["breaches"] = breaches

	var worst := PackedFloat64Array()
	var firsts := PackedFloat64Array()
	var calls := PackedFloat64Array()
	for r: Dictionary in notches:
		worst.append(r["worst_frame_ms"]); firsts.append(r["first_frame_ms"]); calls.append(r["call_ms"])
	out["notch_worst"] = _stats(worst)
	out["notch_first"] = _stats(firsts)
	out["notch_call"] = _stats(calls)
	print("  idle frame ms: ", out["idle"])
	print("  overlay redraw at fit, ms/frame: ", out["redraw_fit"])
	print("  notch: zoom_step call ms ", out["notch_call"], "  first frame ms ", out["notch_first"], "  worst frame while sharpening ms ", out["notch_worst"])
	print("  pan at x16 frame ms: ", out["pan"], "  process ms: ", out["pan_process"], "  settle after pan ms: ", out["pan_settle"])
	print("  frames over %.1f ms: %d" % [BAR_MS, breaches.size()])
	var f := FileAccess.open(_out.path_join("zoomcost_%s_%dx%d_%s.json" % [_tag, _grid.x, _grid.y, "ov" if _overlays else "noov"]), FileAccess.WRITE)
	f.store_string(JSON.stringify(out, "  "))
	print("PROBE-RESULT: DONE")
	return _verdict(1 if stretch_bad or redraw_bad or warm_bad else 0)


## `--layer-costs`: which overlay layer the per-move redraw belongs to.
func _run_layer_costs(out: Dictionary) -> int:
	var rows := {}
	for z in [1.0, PAN_ZOOM]:
		_vh.reset_view()
		for k in 3:
			await _frame()
		if z > 1.0:
			_vh.zoom_step(z / _vh.zoom())
			await _wait_sharp("layer costs x%d" % int(z))
		for layer in ["none"] + HIDE:
			for l in HIDE:
				_vh.set_layer_visible(l, l == layer)
			for k in 3:
				await _frame()
			var v := PackedFloat64Array()
			for k in 10:
				_vh.overlay.queue_redraw()
				v.append((await _frame())["ms"])
			var st := _stats(v)
			rows["%s@x%d" % [layer, int(z)]] = st
			print("  redraw with only %-16s at x%-3d  median %6.2f ms (%.2f..%.2f)" % [layer, int(z), st["median"], st["min"], st["max"]])
	out["layer_costs"] = rows
	var f := FileAccess.open(_out.path_join("zoomcost_layers_%s_%dx%d.json" % [_tag, _grid.x, _grid.y]), FileAccess.WRITE)
	f.store_string(JSON.stringify(out, "  "))
	print("PROBE-RESULT: DONE")
	return _verdict(0)


## One step of the pan leg: `_lodsweep_probe.gd`'s own 6 px/frame diagonal,
## through the same `_update_lod()` every real camera move reaches.
func _pan_one() -> void:
	_vh._camera.position += Vector2(-PAN_PX, -PAN_PX * 0.5)
	_vh._update_lod()


## `--shots`: see the header. Every layer on, then fit / x1 / x4 / x16 / x32 / x64, then
## the pan leg's pan at x16. Waits for `_sharp()` and 10 more frames before each
## capture, so a capture never holds a half-built layer or a missing tile.
func _run_shots() -> int:
	for l in HIDE:
		_vh.set_layer_visible(l, true)
	## The map's own rectangle in the capture, so a comparison can leave out
	## the shell around it (the status bar and the pipeline panel print
	## timings, which differ run to run).
	var r: Rect2 = _vh.get_global_rect()
	var rf := FileAccess.open(_out.path_join("shot_%s_rect.json" % _tag), FileAccess.WRITE)
	rf.store_string(JSON.stringify([r.position.x, r.position.y, r.size.x, r.size.y]))
	rf.close()
	var shots :=[["fit", 0.0], ["x1", 1.0], ["x4", 4.0], ["x16", 16.0], ["x32", 32.0], ["x64", 64.0], ["pan16", 16.0]]
	for sh in shots:
		_vh.reset_view()
		for k in 3:
			await _frame()
		if float(sh[1]) > 0.0:
			_vh.zoom_step(float(sh[1]) / _vh.zoom())
		var waited := await _wait_sharp("shot %s" % sh[0])
		if sh[0] == "pan16":
			for k in PAN_FRAMES:
				_pan_one()
				await _frame()
			waited = 0 if _sharp() else await _wait_sharp("shot pan16 after the pan")
		for k in 10:
			await _frame()
		var img: Image = (_vp.get_texture() if _vp != null else get_viewport().get_texture()).get_image()
		var path := _out.path_join("shot_%s_%s.png" % [_tag, sh[0]])
		img.save_png(path)
		print("  shot %-6s zoom %6.2f sharp %s (tiles pending %d) settled in %d frames -> %s" % [sh[0], _vh.zoom(), str(_sharp()), _vh.lod_pending(), waited, path])
	## **Mid-zoom frames** (Ruling JY item 1, 2026-12-12, the owner's "image quality isn't any worse"): from a
	## settled view, one move, then frames captured while the tiles install (`MID_CAPTURE` frame numbers), and the
	## frames and ms until `lod_pending()` reaches 0 -- how long the view shows a coarser level after the move.
	## `notch7`: one wheel notch from zoom 3.17, where the 2026-12-08 attribution saw 4 tiles a frame cost most.
	## `x4to16`: one jump from a settled x4 to x16, the largest install burst a navpad zoom makes.
	for mv in [["notch7", 3.17, WHEEL], ["x4to16", 4.0, 4.0]]:
		_vh.reset_view()
		for k in 3:
			await _frame()
		_vh.zoom_step(float(mv[1]) / _vh.zoom())
		await _wait_sharp("mid %s start" % mv[0])
		for k in 10:
			await _frame()
		var t0 := Time.get_ticks_usec()
		_vh.zoom_step(float(mv[2]))
		var fill_f := -1
		var fill_ms := -1.0
		for k in range(1, SHARP_FRAMES + 1):
			await _frame()
			if fill_f < 0 and _vh.lod_pending() == 0:
				fill_f = k
				fill_ms = (Time.get_ticks_usec() - t0) / 1000.0
			if k in MID_CAPTURE:
				var mi: Image = (_vp.get_texture() if _vp != null else get_viewport().get_texture()).get_image()
				mi.save_png(_out.path_join("shot_%s_%s_f%02d.png" % [_tag, mv[0], k]))
			if fill_f >= 0 and k >= MID_CAPTURE[MID_CAPTURE.size() - 1]:
				break
		if fill_f < 0:
			_timed_out("mid %s fill" % mv[0], SHARP_FRAMES)
		print("  mid %-7s zoom %6.2f tiles filled in %d frames / %.1f ms" % [mv[0], _vh.zoom(), fill_f, fill_ms])
	print("PROBE-RESULT: DONE")
	return _verdict(0)


## The check in the header: `MapOverlay._river_stretches` against the per-point walk, every river-name row, at the
## overlay's own share for this zoom and at share 1 (every point). True when it failed.
func _check_stretches(where: String) -> bool:
	var ov = _vh.overlay
	var rect: Rect2 = ov._displayed_rect()
	var rows: Array = ov._river_label_rows
	var share := 1.0
	if ov._river_source != null and ov._river_source.has_method("river_label_visible_share"):
		share = float(ov._river_source.river_label_visible_share(rect.size.x / float(ov._gw) * ov._camera_zoom))
	var n_rows := 0
	var n_st := 0
	var worst := 0.0
	var bad := ""
	for sh in [share, 1.0]:
		for row: Dictionary in rows:
			var got: Array = ov._river_stretches(row, sh, rect)
			var want: Array = _stretches_ref(ov, row, sh, rect)
			n_rows += 1
			if got.size() != want.size():
				bad = "row %s: %d stretches, the walk %d" % [row.get("key", "?"), got.size(), want.size()]
				continue
			for k in got.size():
				var g: PackedVector2Array = got[k][0]
				var w: PackedVector2Array = want[k][0]
				n_st += 1
				if g.size() != w.size():
					bad = "row %s stretch %d: %d points, the walk %d" % [row.get("key", "?"), k, g.size(), w.size()]
					continue
				for j in g.size():
					worst = maxf(worst, g[j].distance_to(w[j]))
				worst = maxf(worst, absf(float(got[k][1]) - float(want[k][1])))
	if bad == "" and worst > 0.01:
		bad = "max difference %.5f px" % worst
	if bad == "" and (n_rows == 0 or n_st == 0):
		bad = "nothing compared (rows %d, stretches %d)" % [n_rows, n_st]
	print("  river_stretches %s: rows %d stretches %d max dpx %.6f share %.3f" % [where, n_rows, n_st, worst, share])
	if bad != "":
		print("FAIL: river_stretches %s: %s" % [where, bad])
	return bad != ""


## `MapOverlay._river_stretches` as it was before 2026-12-08, verbatim but for `ov.`: the reference the check holds the
## faster one to. Never call the overlay's own helpers here except `_point_to_screen`, the per-point definition.
func _stretches_ref(ov, row: Dictionary, share: float, rect: Rect2) -> Array:
	var pts: PackedVector2Array = row["points"]
	var ranks: PackedFloat32Array = row.get("ranks", PackedFloat32Array())
	var pc: PackedInt32Array = row.get("pieces", PackedInt32Array())
	var pieces: Array = []
	if pc.is_empty():
		pieces.append(Vector2i(0, pts.size()))
	for j in range(0, pc.size() - 1, 2):
		pieces.append(Vector2i(pc[j], mini(pc[j + 1], pts.size())))
	var out: Array = []
	for pr: Vector2i in pieces:
		var cur := PackedVector2Array()
		var length := 0.0
		for i in range(pr.x, pr.y):
			var shown := ranks.is_empty() or (i < ranks.size() and ranks[i] <= share)
			var jump: bool = i > pr.x and absf(pts[i].x - pts[i - 1].x) > float(ov._gw) * 0.5
			if not shown or jump:
				if cur.size() >= 2:
					out.append([cur, length])
				cur = PackedVector2Array()
				length = 0.0
				if not shown:
					continue
			var p: Vector2 = ov._point_to_screen(pts[i], rect)
			if not cur.is_empty():
				length += cur[cur.size() - 1].distance_to(p)
			cur.append(p)
		if cur.size() >= 2:
			out.append([cur, length])
	return out


## The third check in the header: the pre-warm listing leaves the live label cull keyed to the zoom on screen. True
## when it failed.
func _check_warm_listing() -> bool:
	var ov = _vh.overlay
	ov._ensure_live_label_cull()
	var before = ov._live_cull_key.duplicate()
	var q: Array = ov._list_warm_queue()
	var kept: bool = ov._live_cull_key == before
	print("  warm listing: jobs %d cull key kept %s" % [q.size(), str(kept)])
	if q.is_empty() or not kept:
		print("FAIL: warm listing: %s" % ("no glyph jobs listed" if q.is_empty() else "the live label cull was re-run for a neighbouring zoom"))
		return true
	return false
