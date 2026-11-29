extends RefCounted
## OUTSTANDING_WORK (Rendering), `580900b5`'s leftover: an export with `content.coast` on while the map's Coastline layer is OFF
## copied the plain raster province line along every coast, because `ExportOverlay` drew the live `province_view`'s texture, which
## follows the live layer. The fix (`ExportOverlay.export_province_texture`) picks the texture by the export's own `content.coast`.
## Real shell, windowed, one form per run. World: seed 483920 at 512x328 with `civ.border_friction` 0 (provinces ignore the terrain,
## so the plain line outlines the sea; `coast_raster_drive.gd`'s world). Each arm exports twice, with the province line as the only
## border (`borders = [null, province_view]`) and with no border; the pixels that differ are the province line's. A pixel is "on the
## coast" when the cell `BORDER_SHADER` fetches for it is inked in the plain texture and not in the inland one (the outline the map
## drops with Coastline on). Bars: (1) the live Coastline layer is off and the live texture is the plain one (the bug's precondition);
## (2) coast ON, layer off: 0 coast pixels, and the province line is still drawn inland (> 0 pixels: positive control); (3) the
## control arm, coast OFF: coast pixels > 0 (the plain line, as the map draws with Coastline off); (4) the reverse, layer ON and
## coast OFF: still > 0 (the export did not take the live layer's inland texture either). A FAIL line fails the run.
## Never writes the owner's data; files go to COAST_OUT (or user://).

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s  %s" % ["ok  " if cond else "FAIL", what, detail])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## One export of `content` (`width` 2048, the smallest offered; PNG) through the real `ExportOverlay.run`, loaded back; null on failure.
func _export(ctx, app: Node, bridge, host, path: String, content: Dictionary, borders: Array) -> Image:
	var runner = load("res://shell/export_overlay.gd").new()
	app.add_child(runner)
	var r: Dictionary = await runner.run(bridge, path, {"width": 2048, "format": "png", "content": content}, host.overlay, borders)
	runner.queue_free()
	_check(ctx, "export wrote %s" % path.get_file(), bool(r.get("ok", false)), str(r.get("error", "")))
	return Image.load_from_file(path) if bool(r.get("ok", false)) else null


## Province-line pixels of `with_line` against `no_line` (any channel moved), split into [all, on a coast cell]. The cell is the
## one `BORDER_SHADER` fetches: c = floor((p + 0.5) / q + 0.5), with `q` from `ExportOverlay.layout`.
func _line_px(with_line: Image, no_line: Image, coast_cell: PackedByteArray, gw: int, gh: int) -> Vector2i:
	var lay: Dictionary = load("res://shell/export_overlay.gd").layout(with_line.get_width(), with_line.get_height(), gw, gh)
	var q: Vector2 = lay["q"]
	var all := 0
	var on_coast := 0
	for y in with_line.get_height():
		for x in with_line.get_width():
			var a := with_line.get_pixel(x, y)
			var b := no_line.get_pixel(x, y)
			if absf(a.r - b.r) + absf(a.g - b.g) + absf(a.b - b.b) < 0.02:
				continue
			all += 1
			var cx := int(floor((x + 0.5) / q.x + 0.5))
			var cy := int(floor((y + 0.5) / q.y + 0.5))
			if cx >= 0 and cy >= 0 and cx < gw and cy < gh and coast_cell[cy * gw + cx] == 1:
				on_coast += 1
	return Vector2i(all, on_coast)


func run(ctx) -> void:
	var app: Node = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	var host = app.viewport
	var out_dir := OS.get_environment("COAST_OUT")
	if out_dir == "":
		out_dir = ProjectSettings.globalize_path("user://coast_export_raster")  # the engine writes an OS path, not user://
	DirAccess.make_dir_recursive_absolute(out_dir)
	if app.is_phone():
		await _click_entry(ctx, await _wait_for(ctx, "+ NEW WORLD"))
		await _click_entry(ctx, await _wait_for(ctx, "CANCEL"))
	else:
		await _click_entry(ctx, await _wait_for(ctx, "Continue without a world"))
	await ctx.wait(1.0)
	var req := {"seed": 483920, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45}
	for pass_i in 2:
		if pass_i == 1:
			bridge.param_set("civ.border_friction", 0.0)
		bridge.generate(req, pass_i == 0)
		await ctx.wait(0.2)
		while bool(bridge.generating):
			await ctx.wait(0.25)
		await ctx.wait(3.0)
	host.set_layer_visible("provinces", true)
	host.set_layer_visible("coast", false)
	await ctx.wait(0.8)
	var plain: Image = bridge.province_boundary_texture(false).get_image()
	var inland: Image = bridge.province_boundary_texture(true).get_image()
	var gw := plain.get_width()
	var gh := plain.get_height()
	var coast_cell := PackedByteArray()
	coast_cell.resize(gw * gh)
	var n_coast := 0
	for y in gh:
		for x in gw:
			if plain.get_pixel(x, y).a > 0.0 and inland.get_pixel(x, y).a <= 0.0:
				coast_cell[y * gw + x] = 1
				n_coast += 1
	_check(ctx, "positive control: the plain line outlines the coast on this world", n_coast > 50, "%d coast-only cells" % n_coast)
	_check(ctx, "precondition: the live Coastline layer is off", not bool(host.overlay.layer_visible("coast")))
	_check(ctx, "precondition: the live province texture is the plain one", host.province_view.texture.get_image().get_data() == plain.get_data())
	var line := [null, host.province_view]
	var on_c := {"territory": true, "coast": true}
	var off_c := {"territory": true, "coast": false}
	var a_line := await _export(ctx, app, bridge, host, out_dir.path_join("coast_on_line.png"), on_c, line)
	var a_none := await _export(ctx, app, bridge, host, out_dir.path_join("coast_on_noline.png"), on_c, [])
	var c_line := await _export(ctx, app, bridge, host, out_dir.path_join("coast_off_line.png"), off_c, line)
	var c_none := await _export(ctx, app, bridge, host, out_dir.path_join("coast_off_noline.png"), off_c, [])
	if a_line == null or a_none == null or c_line == null or c_none == null:
		ctx.log("RESULT fails=%d" % (_fails + 1))
		return
	var a := _line_px(a_line, a_none, coast_cell, gw, gh)
	var c := _line_px(c_line, c_none, coast_cell, gw, gh)
	_check(ctx, "coast ON, layer off: the province line is drawn inland (positive control)", a.x > 500, "%d line px" % a.x)
	_check(ctx, "coast ON, layer off: 0 province-line px on coast cells", a.y == 0, "%d of %d line px on the coast" % [a.y, a.x])
	_check(ctx, "control, coast OFF: the plain line along the coast is exported", c.y > 200, "%d of %d line px on the coast" % [c.y, c.x])
	## The reverse: the live layer on must not hand the inland texture to a coast-off export.
	host.set_layer_visible("coast", true)
	await ctx.wait(0.8)
	_check(ctx, "reverse precondition: the live province texture is now the inland one", host.province_view.texture.get_image().get_data() == inland.get_data())
	var r_line := await _export(ctx, app, bridge, host, out_dir.path_join("layer_on_coast_off_line.png"), off_c, line)
	if r_line != null:
		var rv := _line_px(r_line, c_none, coast_cell, gw, gh)
		_check(ctx, "reverse, layer ON and coast OFF: the plain coast line is still exported", rv.y > 200, "%d of %d line px on the coast" % [rv.y, rv.x])
	host.set_layer_visible("coast", false)
	ctx.log("RESULT fails=%d" % _fails)
