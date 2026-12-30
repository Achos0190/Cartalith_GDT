extends Node
## Provokes the relief queue's fault in the app: the 3D view asks for tiles, they finish while no frame runs, and the look
## changes before the next frame takes them. Every tile the 3D view then holds must be the new look's, byte for byte against
## `view3d_tile`, which draws from the present look. Windowed: `--resolution 1600x900 _relieflook_probe.tscn`.
## Prints `PASS`/`FAIL` lines and `RESULT checks=N fail=M`. Exit 0 all held, 1 a check failed, 2 could not run.
const View3DGate := preload("res://shell/view3d_gate.gd")
var app: Node
var vp: Node
var v: Node
var wg: Object
var _checks := 0
var _fail := 0

func _ok(name: String, cond: bool, detail := "") -> void:
	_checks += 1
	_fail += 0 if cond else 1
	print("%s %s  [%s]" % ["PASS" if cond else "FAIL", name, detail])

func _quit(code: int, why := "") -> void:
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(-1)
	print("RESULT could not run: " + why if code == 2 else "RESULT checks=%d fail=%d" % [_checks, _fail])
	get_tree().quit(code)

## Waits until the 3D view has drawn and asks for nothing more.
func _settle() -> bool:
	var still := 0
	for i in 3600:
		await get_tree().process_frame
		var q = v.quadtree()
		still = still + 1 if q != null and q.world_known() and q.drawn_count > 0 and q._asked.is_empty() else 0
		if still >= 10:
			return true
	return false

## `[tiles held, of them not the present look's]`: the colour layer of each resident tile against a fresh one.
func _stale() -> Array:
	var q = v.quadtree()
	var bad: Array = []
	for key: Vector3i in q._tiles:
		var want: Image = wg.view3d_tile(key.x, key.y, key.z)["rgba"]
		var got: Image = q._col_arr.get_layer_data(q._tiles[key]["layer"])
		got.clear_mipmaps()
		if got.get_data() != want.get_data():
			bad.append(key)
	return [q._tiles.size(), bad]

func _ready() -> void:
	DccSettings.set_view3d_result({})
	DccSettings.set_view3d_forced_tier(View3DGate.TIER_STANDARD)
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(0.8).timeout
	vp = app.viewport
	app.bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 512, "grid_h": 384, "sea_level": 0.42, "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	app.open_project_dialog.hide()
	wg = app.bridge.world_gen
	vp.set_3d(true)
	for i in 1200:
		await get_tree().process_frame
		if vp._view3d != null and vp._view3d.quadtree() != null:
			break
	v = vp._view3d
	if v == null or not await _settle():
		_quit(2, "the 3D view never settled")
		return
	var before := _stale()
	_ok("control: before the change every tile is the present look's", before[0] > 0 and before[1].is_empty(), "%d tiles, stale %s" % before)
	for turn in 3:
		var c = v.camera_state()
		c.dist = maxf(c.dist * 0.45, c.min_dist())
		## Frames until the view has asked, then none while the worker draws: a slow frame, as a busy app has them.
		var waiting := 0
		for i in 240:
			await get_tree().process_frame
			if v.quadtree()._asked.is_empty():
				continue
			OS.delay_msec(700)
			waiting = int(wg.view3d_stats()["waiting"])
			if waiting > 0:
				break
		_ok("turn %d: finished tiles wait when the look changes" % turn, waiting > 0, "%d waiting" % waiting)
		var stats0: Dictionary = wg.view3d_stats()
		app.bridge.set_appearance({"exag": 6.0 + turn, "sun_az_deg": 60.0 + 70.0 * turn})
		vp.refresh()
		if not await _settle():
			_quit(2, "the 3D view did not settle after the look changed")
			return
		var after := _stale()
		_ok("turn %d: every tile the 3D view holds is the new look's" % turn, after[0] > 0 and after[1].is_empty(), "%d tiles, stale %s; %s -> %s" % [after[0], after[1], stats0, wg.view3d_stats()])
	_quit(1 if _fail > 0 else 0)
