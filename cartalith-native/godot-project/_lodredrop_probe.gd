extends Node
## **Planet look, item 5 (2026-12-01): a dropped LOD tile is re-requested.**
##
## The owner's blocky patch at 866 % (a 19.6 km-per-cell world, where the base raster's NEAREST cells are
## ~5 px) has one mechanism in code: `_reconcile_lod_pending()` cleared a chunk the engine dropped and
## relied on "the next `_update_lod()`", which runs only on camera motion. So a dropped chunk stayed coarse
## until the user panned.
##
##   Godot_v4.7.2-stable_win64_console.exe --path . --resolution 1600x900 --rendering-driver opengl3 _lodredrop_probe.tscn
##
## The forced drop is the shell's own view of an engine drop: the chunk's live sprite is freed, and the chunk
## is put in `_lod_pending` with no request behind it, exactly what `_reconcile_lod_pending()` reads as
## "asked, then dropped" (engine `in_flight` 0, `waiting` 0). With the camera held still the chunk must come
## back. Section 2 bounds the retry (a chunk the engine never answers is re-asked `LOD_REDROP_MAX` times and
## then left, not for ever). MUST run windowed (it reads a live `Sprite2D` texture); refuses headless.
## Exit 0 pass, 1 an assertion failed, 2 the premise could not be set up.
## Result: `  ok   <name>  [detail]` rows, `FAIL <name>` on stderr, `RESULT <n> checks, <n> failed`.

var _fail := 0
var _checks := 0
var _vh: Node
var _br: Object
const WAIT_FRAMES := 600
const DEEP_ZOOM := 9.0


func _frames(n: int) -> void:
	for i in n:
		await get_tree().process_frame


func _ok(name: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if cond:
		print("  ok   %s%s" % [name, ("  [%s]" % detail) if detail != "" else ""])
	else:
		_fail += 1
		printerr("  FAIL %s%s" % [name, ("  [%s]" % detail) if detail != "" else ""])


func _await_settled(max_frames: int) -> bool:
	for i in max_frames:
		if _vh.lod_pending() == 0:
			return true
		await get_tree().process_frame
	return false


func _await_context(max_frames: int) -> bool:
	for i in max_frames:
		var st: Dictionary = _br.lod_worker_stats()
		if bool(st.get("ready", false)) and not bool(st.get("building", false)):
			return true
		await get_tree().process_frame
	return false


## Removes one live tile the way an engine drop leaves the shell: no sprite, nothing in the backlog, the key
## in `_lod_pending` with no request behind it. Returns the key, or "" when there is no tile of the drawn level.
func _force_drop() -> String:
	var tiles: Dictionary = _vh._lod_tiles
	for key in tiles.keys():
		var idx := _parse(key)
		if idx.x != _vh._lod_child_level:
			continue
		var s: Sprite2D = tiles[key]
		tiles.erase(key)
		s.queue_free()
		(_vh._lod_backlog as Dictionary).erase(key)
		(_vh._lod_pending as Dictionary)[key] = idx
		_vh.set_process(true)
		return key
	return ""


func _parse(key: String) -> Vector3i:
	var f := key.split(",")
	return Vector3i(int(f[0]), int(f[1]), int(f[2]))


func _ready() -> void:
	if DisplayServer.get_name() == "headless":
		printerr("PROBE-CANNOT-RUN: headless (a live tile's texture is read).")
		get_tree().quit(2)
		return
	if not ClassDB.class_exists("WorldGen"):
		printerr("PROBE-CANNOT-RUN: the .gdextension did not load.")
		get_tree().quit(2)
		return
	var vp := SubViewport.new()
	vp.size = Vector2i(1600, 900)
	vp.gui_embed_subwindows = true
	vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(vp)
	var app: Node = load("res://shell/app.tscn").instantiate()
	vp.add_child(app)
	await _frames(30)
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	await _frames(15)
	_br = app.bridge
	_vh = app.viewport
	if _br == null or _vh == null or not _br.lod_async_available() or not "_lod_redrops" in _vh:
		printerr("PROBE-CANNOT-RUN: no bridge/viewport, no LOD-D6 bindings, or a shell without `_lod_redrops`.")
		get_tree().quit(2)
		return
	_br.generate({"seed": 483920, "width_km": 800.0, "grid_w": 512, "grid_h": 384, "sea_level": 0.42, "villages": false})
	var spins := 0
	while _br.generating and spins < 2400:
		await get_tree().create_timer(0.25).timeout
		spins += 1
	if _br.generating:
		printerr("PROBE-CANNOT-RUN: generation never finished.")
		get_tree().quit(2)
		return
	await get_tree().create_timer(1.0).timeout
	_vh.refresh()
	await _frames(20)
	var guard := 0
	while _vh.zoom() < DEEP_ZOOM and _vh.zoom() < _vh._zoom_max and guard < 60:
		_vh.zoom_step(1.45)
		guard += 1
		await get_tree().process_frame
	if not _vh.lod_active():
		_vh.request_lod_entry()
		await _frames(4)
	if not _vh.lod_active():
		printerr("PROBE-CANNOT-RUN: never reached deep zoom.")
		get_tree().quit(2)
		return
	await _await_context(WAIT_FRAMES)
	_ok("the pyramid settled", await _await_settled(WAIT_FRAMES), "pending=%d" % _vh.lod_pending())
	_ok("with real tiles on screen", (_vh._lod_tiles as Dictionary).size() > 0, "%d tiles" % (_vh._lod_tiles as Dictionary).size())

	print("\n=== 1: a dropped chunk comes back with the camera held still ===")
	var cam_before: Vector2 = _vh._camera.position
	var zoom_before: float = _vh.zoom()
	var key := _force_drop()
	_ok("a live tile of the drawn level was dropped", key != "", key)
	_ok("it is gone from the live set", not (_vh._lod_tiles as Dictionary).has(key))
	var back := false
	for i in WAIT_FRAMES:
		await get_tree().process_frame
		if (_vh._lod_tiles as Dictionary).has(key):
			back = true
			break
	_ok("it is live again without any camera move", back)
	_ok("the camera did not move", _vh._camera.position == cam_before and is_equal_approx(_vh.zoom(), zoom_before))
	_ok("the queue drains (nothing left pending or in the backlog)", await _await_settled(WAIT_FRAMES), "pending=%d" % _vh.lod_pending())

	print("\n=== 2: the retry is bounded ===")
	## A chunk the engine will never answer: a key one level past the deepest, which the coloriser refuses.
	## It is put in `_lod_pending` over and over; the counter must stop at LOD_REDROP_MAX and the loop must end.
	var bogus := Vector3i(_vh._lod_child_level + 40, 0, 0)
	var bkey := "%d,%d,%d" % [bogus.x, bogus.y, bogus.z]
	var asked := 0
	for i in 8:
		(_vh._lod_pending as Dictionary)[bkey] = bogus
		_vh.set_process(true)
		var before: int = int((_vh._lod_redrops as Dictionary).get(bkey, 0))
		await _frames(6)
		if int((_vh._lod_redrops as Dictionary).get(bkey, 0)) > before:
			asked += 1
	_ok("an unanswerable chunk is re-asked exactly LOD_REDROP_MAX times", asked == int(_vh.LOD_REDROP_MAX), "asked=%d max=%d" % [asked, _vh.LOD_REDROP_MAX])
	_ok("and the queue is quiet afterwards", await _await_settled(WAIT_FRAMES), "pending=%d" % _vh.lod_pending())

	print("\nRESULT %d checks, %d failed" % [_checks, _fail])
	get_tree().quit(1 if _fail > 0 else 0)
