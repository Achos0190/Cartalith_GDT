extends RefCounted
## **Jump-entry pyramid level, per product route** (2026-12-08, `OUTSTANDING_WORK.md` "Jump-entry pyramid level";
## `ViewportHost.LOD_JUMP_ENTRY_RATIO`). Drives the REAL desktop shell (fennara_drive, 1600x900, scratch APPDATA) on the
## owner's seed 810621 at 40 075 km (2 048 wide, New World path), and for each route that moves the view logs the LOD
## state after the tile queue drains and saves a frame (`JE_OUT`) for `richness.py` (the planet-look evidence's measure).
##
## What it protects: a view that lands a whole pyramid level or more past the layer's threshold in ONE call must have its
## parent level (z - 1) loaded under it; before the fix it drew the smooth base map (morph near 0 at the level's entry)
## until the next level change. And the converse: a gradual wheel entry must still fade the entry level against the base
## map (`_lod_parents_due` false on the entry call), which is the LOD-D3 entry rule `_d3morph_probe.gd` guards.
##
## Routes (which are real input and which are the route's own call is said per line, never blurred):
## - `wheel`: real `InputEventMouseButton` wheel notches at the map centre from fit to x39.2, then a pan onto the
##   lowland (`move_view_to`, the pan every Locate/search/vault/roster route ends in).
## - `keys`: real Ctrl+= key events (Window > MAP VIEW > Zoom in, 1.35 per press) from fit to x39.2.
## - `assistant`: the assistant's `zoom_to` action as `llm_view.gd` performs it (`zoom_step(target / zoom)` then
##   `move_view_to`): one call from fit to x39.2. The assistant has no click; this is its route's own code path.
## - `invalidate`: after `wheel`, `invalidate_lod_tiles()` at the same deep zoom -- the call every appearance, layer and
##   sculpt control makes (`right_dock.gd`, `tool_bar.gd`, `world_workspace.gd`, `app.gd`); called directly here.
## - `pan`: after `wheel`, `move_view_to` onto the peak (search, go-to, Locate, vault and roster all pan this way).
## - `fit`: `reset_view()` (Ctrl+0, the navpad's fit): the layer goes off, so no wash is possible.
## Prints `ok` / `FAIL` lines; fennara_drive exits 1 on a FAIL.

var app: Node
var bridge
var host
var out_dir := ""
const TARGET_K := 39.2   ## the planet lowland's x39.2 (0.70 km/px), the evidence README's comparison view


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _settle(ctx) -> void:
	var t0 := Time.get_ticks_msec()
	await ctx.wait(1.0)
	while Time.get_ticks_msec() - t0 < 60000:
		if (host._lod_pending as Dictionary).is_empty() and (host._lod_backlog as Dictionary).is_empty():
			break
		await ctx.wait(0.4)
	await ctx.wait(1.2)


func _save(name: String) -> void:
	var img: Image = app.get_viewport().get_texture().get_image()
	img.save_png(out_dir.path_join(name + ".png"))


## The LOD state the shader is fed: drawn level, parent level, parent tiles live, and whether every drawn tile has its
## parent live (`_refresh_lod_blend`'s `parents_ready`, recomputed the same way).
func _state() -> Dictionary:
	var z: int = host._lod_child_level
	var pz: int = host._lod_parent_level
	var nz := 0
	var npz := 0
	var all_under := pz >= 0 and z == pz + 1
	for k in (host._lod_tiles as Dictionary).keys():
		var f := String(k).split(",")
		var lv := int(f[0])
		if lv == z:
			nz += 1
			if not (host._lod_tiles as Dictionary).has("%d,%d,%d" % [pz, int(f[1]) >> 1, int(f[2]) >> 1]):
				all_under = false
		elif lv == pz:
			npz += 1
	return {"active": bool(host._lod_active), "z": z, "pz": pz, "due": bool(host._lod_parents_due), "tiles_z": nz,
		"tiles_pz": npz, "under_parent": all_under and nz > 0, "zoom": float(host._zoom)}


func _check(ctx, route: String, want_parents: bool) -> void:
	var s := _state()
	var ok: bool = (bool(s["active"]) and bool(s["under_parent"])) if want_parents else (not bool(s["active"]))
	ctx.log("%s  route %-10s %s" % ["ok  " if ok else "FAIL", route, str(s)])
	_save("route_" + route)


func _wheel_to(ctx, k: float, entry_log: Array) -> void:
	var centre: Vector2 = host.get_global_rect().get_center()
	var z0: float = host._zoom
	var n := 0
	while host._zoom < z0 * k * 0.999 and n < 60:
		var was: int = host._lod_child_level
		for down in [true, false]:
			var e := InputEventMouseButton.new()
			e.button_index = MOUSE_BUTTON_WHEEL_UP
			e.pressed = down
			e.position = centre
			e.global_position = centre
			app.get_viewport().push_input(e)
		await ctx.wait(0.12)
		if was < 0 and host._lod_child_level >= 0:
			entry_log.append({"notch": n, "z": host._lod_child_level, "due": bool(host._lod_parents_due), "zoom": float(host._zoom)})
		n += 1


func _keys_to(ctx, k: float) -> void:
	var z0: float = host._zoom
	var n := 0
	while host._zoom < z0 * k * 0.999 and n < 30:
		for down in [true, false]:
			var e := InputEventKey.new()
			e.pressed = down
			e.keycode = KEY_EQUAL
			e.physical_keycode = KEY_EQUAL
			e.ctrl_pressed = true
			app.get_viewport().push_input(e)
			await ctx.wait(0.05)
		await ctx.wait(0.25)
		n += 1
	ctx.log("     keys: %d presses, zoom %.3f -> %.3f" % [n, z0, float(host._zoom)])


func _fit(ctx) -> void:
	host.reset_view()
	await ctx.wait(0.8)


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	host = app.viewport
	out_dir = OS.get_environment("JE_OUT")
	DirAccess.make_dir_recursive_absolute(out_dir)
	var cont := _find(ctx, "Continue without a world")
	var t_end := Time.get_ticks_msec() + 30000
	while cont.is_empty() and Time.get_ticks_msec() < t_end:
		await ctx.wait(0.25)
		cont = _find(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
		await ctx.wait(0.5)
	## The planet-look driver's world: New World's Classic plate count, GPU on, 2 048 wide.
	var g := 2048
	bridge.param_set("world", true)
	bridge.param_set("tect.plates", clampi(int(round(6.0 + 30.0 * log(40075.0 / 200.0) / log(40075.0 / 200.0))), 4, 40))
	bridge.param_set("use_gpu", true)
	var gh := int(bridge.world_gen.reference_grid_height(g, true))
	var req := {"seed": 810621, "width_km": 40075.0, "grid_w": g, "grid_h": gh, "archetype": "", "villages": false,
		"sea_level": bridge.param_get("sea_level"), "dynamic_lithology": bridge.param_get("tect.dynamic_lithology"),
		"volcanic_provinces": bridge.param_get("volc.provinces"),
		"wind_deflection": bridge.param_get("climate.terrain_wind_deflection"),
		"ocean_currents": bridge.param_get("climate.currents")}
	bridge.generate(req, true)
	await ctx.wait(0.5)
	while bool(bridge.generating):
		await ctx.wait(0.5)
	await ctx.wait(3.0)
	## The evidence README's lowland cell for this seed (tundra, 920 m), re-found: flattest inland 100-1 500 m cell.
	var low := Vector2i(-1, -1)
	var low_s := 1e9
	var peak := Vector2i(g / 2, gh / 2)
	var best_h := -1e9
	for y in range(8, gh - 8, 16):
		for x in range(8, g - 8, 16):
			var d: Dictionary = bridge.world_gen.sample_cell(x, y)
			if String(d.get("water", "")) != "land":
				continue
			var h := float(d.get("elevation_m", -1e9))
			if h > best_h:
				best_h = h
				peak = Vector2i(x, y)
			var sl := float(d.get("slope_deg", 1e9))
			if h > 100.0 and h < 1500.0 and sl < low_s and x >= 48 and y >= 48 and x < g - 48 and y < gh - 48:
				var inland := true
				for o in [Vector2i(48, 0), Vector2i(-48, 0), Vector2i(0, 48), Vector2i(0, -48)]:
					if String(bridge.world_gen.sample_cell(x + o.x, y + o.y).get("water", "")) != "land":
						inland = false
						break
				if inland:
					low_s = sl
					low = Vector2i(x, y)
	ctx.log("     world %dx%d peak %s low %s" % [g, gh, str(peak), str(low)])

	## wheel (real input), then the gradual-entry rule: the call that brought the layer up kept its parents NOT due.
	await _fit(ctx)
	var entry_log := []
	await _wheel_to(ctx, TARGET_K, entry_log)
	host.move_view_to(float(low.x), float(low.y))
	await _settle(ctx)
	_check(ctx, "wheel", true)
	var entry_ok := entry_log.size() == 1 and not bool(entry_log[0]["due"])
	ctx.log("%s  wheel entry keeps the fade (parents not due on the entry call): %s" % ["ok  " if entry_ok else "FAIL", str(entry_log)])

	## invalidate at the same deep zoom (every appearance/layer/sculpt control's call).
	host.invalidate_lod_tiles()
	await _settle(ctx)
	_check(ctx, "invalidate", true)

	## pan onto the peak at that zoom (search / go-to / Locate / vault / roster).
	host.move_view_to(float(peak.x), float(peak.y))
	await _settle(ctx)
	_check(ctx, "pan", true)

	## keys (real Ctrl+= events), from fit.
	await _fit(ctx)
	await _keys_to(ctx, TARGET_K)
	host.move_view_to(float(low.x), float(low.y))
	await _settle(ctx)
	_check(ctx, "keys", true)

	## the assistant's zoom_to, as `llm_view.gd` does it: one zoom_step to the target, then the pan.
	await _fit(ctx)
	var target: float = host._zoom * TARGET_K
	host.zoom_step(target / float(host._zoom))
	host.move_view_to(float(low.x), float(low.y))
	await _settle(ctx)
	_check(ctx, "assistant", true)

	## fit: the layer goes off.
	await _fit(ctx)
	await _settle(ctx)
	_check(ctx, "fit", false)
	ctx.log("ok  done")
