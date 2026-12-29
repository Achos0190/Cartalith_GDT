extends Node
## WINDOWED, IN THE REAL SHELL: an asset pack's scattered feature symbols are cut at the map's edge, so none draws
## on the plate frame (owner, 2026-12-28); on a Whole-world map the part past the date line comes in on the other side.
## (`docs/evidence/refactor-r1.5-gui-small4-2026-12-28/README.md`.)
##
##   Godot --path <project copy> _packclip_probe.tscn -- --vp 1600x900 --out <dir>
##   ... -- --vp 1280x800 --force-touch --out <dir>                        (tablet)
##   ... -- --vp 1080x2340 --density 2.8125 --force-touch --out <dir>      (phone)
##
## What it protects (ink = a pixel that is the pack's magenta with the symbol layer shown and not with it hidden, so
## labels, pins, the frame and the shell's chrome cannot count; "outside" = more than 1.5 px beyond the map's rect):
##   real    the engine's own placements on a Region world: some cross an edge (control); no ink outside the map.
##   edges   eight symbols placed by the probe on the four edges and two corners, drawn by the overlay's own builder
##           with the pack's own texture: at the fit view, at contain zoom, and at x4 and x16 on each edge, no ink
##           outside the map. Control at contain, x4 and x16: with the layer's clip switched off the same view DOES
##           have ink outside (so the frame band is on screen and the measure sees it), and ink reaches the edge.
##   planet  Whole world: a symbol centred on the west edge also shows just inside the east edge, and one on the east
##           edge just inside the west; on the Region world the same two show on their own edge only.
##   export  a 2048 px export of both worlds: no magenta on the frame margin; ink at the map's edges (control); the
##           Whole-world file carries the other side's part too.
## Must never pass by drawing nothing: every "none outside" has an inside count or a clip-off count beside it.
## Mutants in `map_overlay.gd::_rebuild_feature_icons`, each of which must turn it red:
##   the line `RenderingServer.canvas_item_set_clip(_feature_item, true)` removed (ink over the frame);
##   `if wraps and (r.position.x` changed to `if false and (r.position.x` (nothing over the date line).
## Changing it to `if (r.position.x` (a Region map wraps too) is caught by the planet leg's Region half.
## Prints `PCLIP ok|FAIL`; exit 0 / 1 (a check failed) / 2 (cannot run).
const Kit := preload("res://_probe_kit.gd")

const SEED := 483920
const GW := 384
const GH := 256
## The placed symbols' side, in cells: large enough that half of it covers the whole frame band (judgement).
const SIDE := 40.0
var app: Node
var bridge: Node
var _vp: SubViewport
var _out := ""
var _fails := 0
var _checks := 0


func _ok(cond: bool, what: String) -> void:
	_checks += 1
	print("PCLIP %s  %s" % ["ok  " if cond else "FAIL", what])
	if not cond:
		_fails += 1


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _settle() -> void:
	await _frames(6)
	var ov: Control = app.viewport.overlay
	var guard := 0
	while int(ov.call("pending_builds")) > 0 and guard < 200:
		await _frames(2)
		guard += 1
	await _frames(3)
	await RenderingServer.frame_post_draw


func _grab() -> Image:
	await _settle()
	await Kit.steady(app)
	var img := _vp.get_texture().get_image()
	img.convert(Image.FORMAT_RGBA8)
	return img


static func _t(data: PackedByteArray, o: int) -> float:
	return clampf(float(mini(int(data[o]), int(data[o + 2])) - int(data[o + 1])) / 255.0, 0.0, 1.0)


## The map's rect in the SubViewport's pixels.
func _map_px() -> Rect2:
	var ov: Control = app.viewport.overlay
	var xf := ov.get_global_transform_with_canvas()
	var r: Rect2 = ov.call("_displayed_rect")
	return Rect2(xf * r.position, xf * r.end - xf * r.position)


## Ink of the symbol layer in the view now: `out` (and per side `w e n s`), `in`, and `at_w at_e at_n at_s`, the ink
## within 4 px inside each edge. `rows` keeps the y of the ink at the west and east edges.
func _ink() -> Dictionary:
	var ov: Control = app.viewport.overlay
	var shown := await _grab()
	RenderingServer.canvas_item_set_visible(ov.get("_feature_item"), false)
	var hidden := await _grab()
	RenderingServer.canvas_item_set_visible(ov.get("_feature_item"), true)
	var a := shown.get_data()
	var b := hidden.get_data()
	var m := _map_px()
	var k := {"out": 0, "w": 0, "e": 0, "n": 0, "s": 0, "in": 0, "at_w": 0, "at_e": 0, "at_n": 0, "at_s": 0,
		"rows_w": [], "rows_e": [], "img": shown}
	var w := shown.get_width()
	for y in shown.get_height():
		for x in w:
			var o := (y * w + x) * 4
			if _t(a, o) - _t(b, o) <= 0.25:
				continue
			var p := Vector2(x + 0.5, y + 0.5)
			var left := p.x < m.position.x - 1.5
			var right := p.x > m.end.x + 1.5
			var top := p.y < m.position.y - 1.5
			var bottom := p.y > m.end.y + 1.5
			if left or right or top or bottom:
				k["out"] += 1
				if left: k["w"] += 1
				if right: k["e"] += 1
				if top: k["n"] += 1
				if bottom: k["s"] += 1
				continue
			k["in"] += 1
			if p.x < m.position.x + 4.0:
				k["at_w"] += 1
				k["rows_w"].append((p.y - m.position.y) / m.size.y)
			if p.x > m.end.x - 4.0:
				k["at_e"] += 1
				k["rows_e"].append((p.y - m.position.y) / m.size.y)
			if p.y < m.position.y + 4.0: k["at_n"] += 1
			if p.y > m.end.y - 4.0: k["at_s"] += 1
	return k


static func _say(k: Dictionary) -> String:
	return "outside %d (w %d e %d n %d s %d), inside %d" % [k["out"], k["w"], k["e"], k["n"], k["s"], k["in"]]


## The overlay builds the layer again from the list it holds (its own code, so its own clip).
func _rebuild() -> void:
	var ov: Control = app.viewport.overlay
	ov.set("_feature_drawn_key", [])
	ov.call("_feature_refresh")


## Replaces the list the overlay holds by symbols of side `SIDE` centred on `centres` (grid cells), keeping the
## engine's textures. The engine's counter does not move, so the overlay keeps this list.
func _place(centres: Array) -> void:
	var ov: Control = app.viewport.overlay
	var list: Dictionary = (ov.get("_feature_list") as Dictionary).duplicate()
	var rects := PackedFloat32Array()
	var tex := PackedInt32Array()
	for c: Vector2 in centres:
		rects.append_array(PackedFloat32Array([c.x - SIDE * 0.5, c.y - SIDE * 0.5, SIDE, SIDE]))
		tex.append(0)
	list["rects"] = rects
	list["tex"] = tex
	ov.set("_feature_list", list)
	_rebuild()


## The view: `zoom` times the fit, with the grid point `g` at the view's centre (`zoom` 0: the whole map, contained).
func _look(zoom: float, g := Vector2(GW, GH) * 0.5) -> void:
	var host = app.viewport
	host.reset_view()
	await _frames(2)
	var ov: Control = host.overlay
	var rect: Rect2 = ov.call("_displayed_rect")
	if zoom <= 0.0:
		host._zoom_at(host.size * 0.5, 0.75 * minf(host.size.x / rect.size.x, host.size.y / rect.size.y) / host._zoom)
	elif zoom != 1.0:
		host._zoom_at(host.size * 0.5, zoom)
	if zoom != 1.0:
		var at: Vector2 = rect.position + g / Vector2(GW, GH) * rect.size
		host._camera.position += host.size * 0.5 - (host._camera.position + at * host._zoom)


func _generate(world: bool) -> void:
	bridge.param_set("world", world)
	bridge.generate({"seed": SEED, "width_km": 2400.0, "grid_w": GW, "grid_h": GH, "archetype": "", "villages": true, "sea_level": 0.42})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await _frames(30)
	app.viewport.set_lod_auto(false)
	app.viewport.refresh()
	await _settle()


func _magenta_png() -> PackedByteArray:
	var img := Image.create(64, 64, false, Image.FORMAT_RGBA8)
	img.fill(Color(1, 0, 1, 1))
	for y in range(16, 48):
		for x in range(16, 48):
			img.set_pixel(x, y, Color(0.5, 0, 0.5, 1))
	return img.save_png_to_buffer()


func _load_pack() -> bool:
	var path := "user://pclip_pack.zip"
	var z := ZIPPacker.new()
	if z.open(path, ZIPPacker.APPEND_CREATE) != OK:
		return false
	z.start_file("pack.json")
	z.write_file(JSON.stringify({"schema": 2, "name": "pclip", "license": "CC0",
		"icons": {"mountain": ["icons/mountain_01.png"]}}).to_utf8_buffer())
	z.close_file()
	z.start_file("icons/mountain_01.png")
	z.write_file(_magenta_png())
	z.close_file()
	z.close()
	return bridge.load_asset_pack(ProjectSettings.globalize_path(path))


func _edge_centres() -> Array:
	return [Vector2(0, GH * 0.5), Vector2(GW, GH * 0.5), Vector2(GW * 0.5, 0), Vector2(GW * 0.5, GH),
		Vector2(0, 0), Vector2(GW, GH), Vector2(0, GH * 0.2), Vector2(GW, GH * 0.8)]


## One view of the placed symbols: none outside; with the clip off (`control`) some outside and some at the edge.
func _view_leg(name: String, side: String, control: bool) -> void:
	var k := await _ink()
	(k["img"] as Image).save_png(_out.path_join(name.replace(" ", "_") + ".png"))
	_ok(k["out"] == 0 and (k["in"] > 0 or not control), "%s: no symbol ink outside the map (%s)" % [name, _say(k)])
	if not control:
		return
	RenderingServer.canvas_item_set_clip(app.viewport.overlay.get("_feature_item"), false)
	var open := await _ink()
	_rebuild()
	var reach := 0
	var over := 0
	for s in side:
		reach += mini(1, int(k["at_" + s]))
		over += mini(1, int(open[s]))
	_ok(over == side.length() and reach == side.length(),
		"%s: control, unclipped the same view draws past %s (%s) and clipped the symbol reaches %s (at %s)" % [name, side,
		_say(open), side, [k["at_w"], k["at_e"], k["at_n"], k["at_s"]]])


static func _share(rows: Array, at: float) -> int:
	var n := 0
	for r: float in rows:
		if absf(r - at) < 0.12:
			n += 1
	return n


## A symbol on each side edge (west at 0.3 of the height, east at 0.7): where it shows.
func _seam_leg(world: bool) -> void:
	var name := "planet" if world else "region"
	_place([Vector2(0, GH * 0.3), Vector2(GW, GH * 0.7)])
	await _look(0.0)
	var k := await _ink()
	(k["img"] as Image).save_png(_out.path_join(name + "_seam.png"))
	var own := mini(_share(k["rows_w"], 0.3), _share(k["rows_e"], 0.7))
	var other_e := _share(k["rows_e"], 0.3)
	var other_w := _share(k["rows_w"], 0.7)
	_ok(own > 0 and k["out"] == 0, "%s: each shows on its own edge and nothing outside (%d px on the rows, %s)" % [name, own, _say(k)])
	if world:
		_ok(other_e > 0 and other_w > 0, "planet: the west symbol comes in at the east edge (%d px) and the east one at the west (%d px)" % [other_e, other_w])
		for z in [[4.0, GW, 0.3, "e"], [4.0, 0, 0.7, "w"]]:
			await _look(z[0], Vector2(z[1], GH * float(z[2])))
			var kz := await _ink()
			(kz["img"] as Image).save_png(_out.path_join("planet_seam_%s.png" % z[3]))
			_ok(_share(kz["rows_" + z[3]], z[2]) > 0 and kz["out"] == 0,
				"planet x4: the other side's part shows at the %s edge and nothing outside (%d px, %s)" % [z[3], _share(kz["rows_" + z[3]], z[2]), _say(kz)])
	else:
		_ok(other_e == 0 and other_w == 0, "region: nothing comes in on the opposite edge (%d, %d px)" % [other_e, other_w])


func _export_leg(world: bool) -> void:
	var name := "planet" if world else "region"
	_place([Vector2(0, GH * 0.3), Vector2(GW, GH * 0.7), Vector2(GW * 0.5, 0), Vector2(GW * 0.5, GH)])
	var runner: Node = (load("res://shell/export_overlay.gd") as GDScript).new()
	add_child(runner)
	var path := _out.path_join("export_%s.png" % name)
	var r: Dictionary = await runner.run(bridge, ProjectSettings.globalize_path(path) if path.begins_with("user://") else path,
		{"width": 2048, "content": {"icons": true}}, app.viewport.overlay)
	runner.queue_free()
	if not bool(r.get("ok", false)):
		_ok(false, "export %s ran (%s)" % [name, r.get("error", "?")])
		return
	var img := Image.load_from_file(path)
	img.convert(Image.FORMAT_RGBA8)
	var d := img.get_data()
	var m := int(r.get("margin_px", 0))
	var w := int(r.get("width", 0))
	var h := int(r.get("height", 0))
	var on_frame := 0
	var at := {"w": [], "e": [], "n": 0, "s": 0}
	for y in img.get_height():
		for x in img.get_width():
			if _t(d, (y * img.get_width() + x) * 4) < 0.3:
				continue
			var mx := x - m
			var my := y - m
			if mx < 0 or my < 0 or mx >= w or my >= h:
				on_frame += 1
				continue
			if mx < 6: at["w"].append(float(my) / float(h))
			if mx >= w - 6: at["e"].append(float(my) / float(h))
			if my < 6: at["n"] += 1
			if my >= h - 6: at["s"] += 1
	_ok(m > 0 and img.get_width() == w + 2 * m and on_frame == 0,
		"export %s: no symbol on the frame margin (%d px of magenta on a %d px margin)" % [name, on_frame, m])
	_ok(_share(at["w"], 0.3) > 0 and _share(at["e"], 0.7) > 0 and at["n"] > 0 and at["s"] > 0,
		"export %s: control, the symbols reach all four edges of the map (%d, %d, %d, %d px)" % [name, _share(at["w"], 0.3), _share(at["e"], 0.7), at["n"], at["s"]])
	var other := mini(_share(at["e"], 0.3), _share(at["w"], 0.7))
	if world:
		_ok(other > 0, "export planet: the other side's part is in the file at both edges (%d, %d px)" % [_share(at["e"], 0.3), _share(at["w"], 0.7)])
	else:
		_ok(_share(at["e"], 0.3) == 0 and _share(at["w"], 0.7) == 0, "export region: nothing on the opposite edge")


func _ready() -> void:
	var vp_size := Vector2i(1600, 900)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a: String = args[i]
		if a == "--vp" and i + 1 < args.size():
			var wh := args[i + 1].split("x")
			vp_size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a == "--out" and i + 1 < args.size():
			_out = args[i + 1]
			i += 2
		elif a == "--density" and i + 1 < args.size():
			i += 2
		elif a == "--force-touch":
			i += 1
		else:
			print("PCLIP ABORT: unknown argument '%s'" % a)
			get_tree().quit(2)
			return
	if DisplayServer.get_name() == "headless" or _out == "":
		print("PCLIP ABORT: windowed only, and --out is needed")
		get_tree().quit(2)
		return
	var wd := Timer.new()
	wd.wait_time = 600.0
	wd.one_shot = true
	add_child(wd)
	wd.timeout.connect(func():
		print("PCLIP WATCHDOG")
		get_tree().quit(2))
	wd.start()
	DirAccess.make_dir_recursive_absolute(_out)
	DisplayServer.window_set_size(Vector2i(mini(vp_size.x, 1600), mini(vp_size.y, 1000)))
	_vp = SubViewport.new()
	_vp.size = vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	bridge = app.bridge
	if app.get("open_project_dialog") != null:
		app.open_project_dialog.hide()
	if app.get("phone_project_picker") != null:
		app.phone_project_picker.hide()
	await _generate(false)
	if DccTheme.is_phone():
		app.set_phone_detent("peek")
	if not _load_pack():
		print("PCLIP ABORT: the pack did not load")
		get_tree().quit(2)
		return
	app.viewport.refresh()
	await _settle()
	var ov: Control = app.viewport.overlay
	print("PCLIP form=%s view=%s map=%s margin_cells=%d" % ["phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop"),
		_vp.size, app.viewport.size, int(ov.get("_plate_cells"))])

	print("-- real placements, Region")
	var rects: PackedFloat32Array = (ov.get("_feature_list") as Dictionary).get("rects", PackedFloat32Array())
	var cross := {"w": 0, "e": 0, "n": 0, "s": 0}
	for j in range(0, rects.size(), 4):
		if rects[j] < 0.0: cross["w"] += 1
		if rects[j] + rects[j + 2] > GW: cross["e"] += 1
		if rects[j + 1] < 0.0: cross["n"] += 1
		if rects[j + 1] + rects[j + 3] > GH: cross["s"] += 1
	await _look(0.0)
	var k := await _ink()
	(k["img"] as Image).save_png(_out.path_join("real_contain.png"))
	_ok(cross["w"] + cross["e"] + cross["n"] + cross["s"] > 0,
		"control: of %d placed symbols %d cross the west edge, %d east, %d north, %d south" % [rects.size() / 4, cross["w"], cross["e"], cross["n"], cross["s"]])
	_ok(k["out"] == 0 and k["in"] > 100, "real, contain: no symbol ink outside the map (%s)" % _say(k))

	print("-- symbols on the edges")
	_place(_edge_centres())
	await _look(1.0)
	await _view_leg("fit", "", false)
	await _look(0.0)
	await _view_leg("contain", "wens", true)
	for z in [4.0, 16.0]:
		await _look(z, Vector2(0, GH * 0.5))
		await _view_leg("x%d west" % int(z), "w", true)
		await _look(z, Vector2(GW, GH * 0.5))
		await _view_leg("x%d east" % int(z), "e", true)
		await _look(z, Vector2(GW * 0.5, 0))
		await _view_leg("x%d north" % int(z), "n", true)
		await _look(z, Vector2(GW * 0.5, GH))
		await _view_leg("x%d south" % int(z), "s", true)

	print("-- the side edges, Region")
	await _seam_leg(false)
	await _export_leg(false)

	print("-- Whole world")
	await _generate(true)
	await _seam_leg(true)
	await _export_leg(true)

	print("PCLIP RESULT checks=%d failures=%d" % [_checks, _fails])
	get_tree().quit(1 if _fails > 0 else 0)
