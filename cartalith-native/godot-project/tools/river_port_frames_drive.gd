## Owner Ruling JZ (2026-12-12) and the owner's "make sure image quality isn't any worse": real-shell frames of one
## world with `civ.river_ports` off and on. The world is made by `EngineBridge.generate` (the app's rules), then each
## arm sets the switch and runs CIVIL's own "Recompute civilisation" and the viewport's refresh, and is shot at three
## views: x1 (whole map), x4 and x16 centred on a river mouth a lane ends at. The on arm is shot twice (`_on`, then
## `_on2` with nothing changed: the control, which must equal `_on`). `views.json` holds, per view, the window-pixel
## polylines of every lane in one arm and not the other (the only strokes allowed to differ);
## `docs/evidence/river-ports-2026-12-12/diff_frames.py` does the pixel diff.
## Inputs (environment): RP_OUT (required), RP_SEED (one or a comma list: the first world with a river-port lane is
## used), RP_GW, RP_GH (the world: 800 km, villages on). Checks print `ok`
## or `FAIL`. Mutant: set `civ.river_ports` to `false` in both arms; "the switch changes this world's lanes" goes red.

var _fails := 0
var app: Node
var bridge


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _env(k: String, d: String) -> String:
	var v := OS.get_environment(k)
	return v if v != "" else d


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(ctx, t):
			return e
		await ctx.wait(0.25)
	return {}


func _past_welcome(ctx) -> void:
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(0.6)


## A grid point (way units) in window pixels, as the overlay draws it now.
func _px(p: Vector2) -> Vector2:
	var ov = app.viewport.overlay
	return ov.get_global_transform_with_canvas() * ov._point_to_screen(p, ov.displayed_rect())


func _key(pts: PackedVector2Array) -> String:
	var s := ""
	for p in pts:
		s += "%.4f,%.4f;" % [p.x, p.y]
	return s


func _shot(ctx, path: String) -> void:
	await ctx.wait(3.0)
	app.get_viewport().get_texture().get_image().save_png(path)


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	var out := _env("RP_OUT", "")
	if out == "":
		ctx.error("RP_OUT is required")
		return
	DirAccess.make_dir_recursive_absolute(out)
	await _past_welcome(ctx)
	## RP_SEED may list several seeds: the first whose world has a lane ending at a river mouth is used. A river
	## port's lane ends at its mouth cell's centre (`compute_civilisation`, Ruling JZ), a settlement's at its cell
	## corner, so an end at a half cell is a mouth: the x4 and x16 views are centred on it.
	var mouth := Vector2(-1, -1)
	for seed_s in _env("RP_SEED", "912345").split(",", false):
		bridge.generate({"seed": int(seed_s), "width_km": 800.0, "grid_w": int(_env("RP_GW", "384")),
			"grid_h": int(_env("RP_GH", "288")), "archetype": "", "villages": true})
		await ctx.wait(0.2)
		var t0 := Time.get_ticks_msec()
		while bool(bridge.generating) and Time.get_ticks_msec() - t0 < 900000:
			await ctx.wait(0.25)
		await ctx.wait(2.0)
		if app.get("open_project_dialog") != null and app.open_project_dialog:
			app.open_project_dialog.hide()
		for r in bridge.sea_routes():
			var pts: PackedVector2Array = r["points"]
			if pts.size() < 2:
				continue
			for p in [pts[0], pts[pts.size() - 1]]:
				if mouth.x < 0.0 and is_equal_approx(p.x - floor(p.x), 0.5) and is_equal_approx(p.y - floor(p.y), 0.5):
					mouth = p
		ctx.log("seed %s: %d lanes, mouth %s" % [seed_s, bridge.sea_routes().size(), str(mouth)])
		if mouth.x >= 0.0:
			break
	_check(ctx, "a world exists", bool(bridge.has_world))
	_check(ctx, "civ.river_ports is on in the app", bool(bridge.param_get("civ.river_ports")))
	_check(ctx, "a lane ends at a river mouth", mouth.x >= 0.0)
	var host = app.viewport
	var view_list := [["x1", 1.0, Vector2.ZERO], ["x4", 4.0, mouth], ["x16", 16.0, mouth]]
	## The A/B on that world: the switch set, then CIVIL's own "Recompute civilisation" (settlements held, everything
	## downstream rebuilt) and the viewport's refresh, once off and once on, each arm shot at every view after its own
	## refresh; then the on arm shot again with nothing changed (the control). Both arms take the same path, so they
	## differ only in what the switch changes.
	var lanes := {}
	for arm in [[false, "off"], [true, "on"], [true, "on2"]]:
		if arm[1] != "on2":
			bridge.param_set("civ.river_ports", arm[0])
			_check(ctx, "civ.river_ports is %s" % str(arm[0]), bool(bridge.param_get("civ.river_ports")) == arm[0])
			var r: Dictionary = bridge.civ_recompute()
			_check(ctx, "recompute (%s)" % arm[1], bool(r.get("ok", false)), String(r.get("reason", "")))
			host.refresh()
			lanes[arm[0]] = bridge.sea_routes()
		for v in view_list:
			host.reset_view()
			if float(v[1]) > 1.0:
				host._zoom_at(host.size * 0.5, float(v[1]))
				host.move_view_to(v[2].x, v[2].y)
			await _shot(ctx, out.path_join("%s_%s.png" % [v[0], arm[1]]))
	var keys_on := {}
	for r in lanes[true]:
		keys_on[_key(r["points"])] = true
	var keys_off := {}
	for r in lanes[false]:
		keys_off[_key(r["points"])] = true
	var changed := []
	for r in lanes[true]:
		if not keys_off.has(_key(r["points"])):
			changed.append(r["points"])
	for r in lanes[false]:
		if not keys_on.has(_key(r["points"])):
			changed.append(r["points"])
	ctx.log("lanes on %d, off %d, changed %d" % [lanes[true].size(), lanes[false].size(), changed.size()])
	_check(ctx, "the switch changes this world's lanes (the positive control)", changed.size() > 0)
	## The changed lanes in window pixels at each view (the camera is set the same way it was for the shots).
	var views := {}
	for v in view_list:
		host.reset_view()
		if float(v[1]) > 1.0:
			host._zoom_at(host.size * 0.5, float(v[1]))
			host.move_view_to(v[2].x, v[2].y)
		await ctx.wait(0.5)
		var polys := []
		for pts in changed:
			var pl := []
			for p in pts:
				var q := _px(p)
				pl.append([q.x, q.y])
			polys.append(pl)
		views[v[0]] = {"changed": polys, "scale": float(app.get_viewport().get_texture().get_image().get_width()) / app.get_viewport().get_visible_rect().size.x}
	var f := FileAccess.open(out.path_join("views.json"), FileAccess.WRITE)
	f.store_string(JSON.stringify(views))
	f.close()
	ctx.log("done, %d failed" % _fails)
