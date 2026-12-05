extends RefCounted
## Ruling IU item 6: `EXPORT_URBAN_MIN_BOX_PX` is 32 (was 75). Measured on a generated 1 200 km world through the real
## `ExportOverlay` copy (`export_urban_needs`, the gate an export asks the engine for town plans by) at five export widths.
## Run: `python -I fennara_drive.py GODOT --shell desktop res://tools/iu3_export_urban_drive.gd --dll DLL --out DIR`.
## The 1.7 km site box is 1.7 * W / 1200 export px wide, so the gate opens at W >= 32 * 1200 / 1.7 = 22 588 px: nothing at 4096,
## 8192 and 16384 (small exports stay clean: pins and names only, no plan), plans at 24576 and 32768. At 32768 (the largest
## export) the box is ~46 px, which 75 refused. Frames `plan_32768`, `pin_16384` (the same town, the same ground) are saved under
## the scratch `user://iu3_export/`. Mutants: the constant back to 75.0 (32768 gets no plan) or to 16.0 (16384 gets plans).
## It writes nothing but those PNGs and generates one scratch world in memory.

const EXPORT_OVERLAY := preload("res://shell/export_overlay.gd")
var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find_script(n: Node, file: String) -> Node:
	for c in n.get_children():
		if c.get_script() != null and String(c.get_script().resource_path).ends_with(file):
			return c
		var r := _find_script(c, file)
		if r != null:
			return r
	return null


func _ink(rgba: PackedByteArray) -> int:
	var c := 0
	for i in range(3, rgba.size(), 4):
		if rgba[i] > 0:
			c += 1
	return c


func _save(rgba: PackedByteArray, n: int, path: String) -> void:
	Image.create_from_data(n, n, false, Image.FORMAT_RGBA8, rgba).save_png(path)


## The centre `crop` px of an `n` px RGBA tile, flattened on a light grey (the overlay is transparent, so a viewer shows it on
## nothing) and enlarged to 800 px with nearest neighbour, so a person can read what the export drew.
func _view(rgba: PackedByteArray, n: int, crop: int, path: String) -> void:
	var img := Image.create_from_data(n, n, false, Image.FORMAT_RGBA8, rgba)
	var c := img.get_region(Rect2i((n - crop) / 2, (n - crop) / 2, crop, crop))
	var bg := Image.create(crop, crop, false, Image.FORMAT_RGBA8)
	bg.fill(Color(0.82, 0.82, 0.8, 1.0))
	bg.blend_rect(c, Rect2i(0, 0, crop, crop), Vector2i.ZERO)
	bg.resize(800, 800, Image.INTERPOLATE_NEAREST)
	bg.save_png(path)


func run(ctx) -> void:
	var app: Node = ctx.get_scene_root()
	for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
		var r: Array = e["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(0.5)
	var bridge: Node = app.bridge
	bridge.generate({"seed": 9137, "width_km": 1200.0, "grid_w": 384, "grid_h": 288, "archetype": "", "villages": true, "sea_level": 0.45})
	while bridge.generating:
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	var ov: Control = _find_script(app, "map_overlay.gd")
	_check(ctx, "the live overlay holds a 1 200 km world", ov != null and int(ov.get("_gw")) > 1 and is_equal_approx(float(ov.get("_map_width_km")), 1200.0), str(ov.get("_map_width_km")) if ov != null else "no overlay")
	if ov == null:
		return
	var gw := int(ov.get("_gw"))
	var gh := int(ov.get("_gh"))
	var dir := ProjectSettings.globalize_path("user://iu3_export")
	DirAccess.make_dir_recursive_absolute(dir)
	var content := {"settlements": true, "settlement_tier": "town"}
	var needs := {}
	var plans32 := {}
	for W in [32768, 24576, 16384, 8192, 4096]:   ## widest first: the 16384 frame is the SAME ground as the 32768 one
		var H := int(round(float(W) * gh / gw))
		var eu := EXPORT_OVERLAY.new()
		app.add_child(eu)
		var why: String = eu.setup(ov, W, H, content, [])
		var n: int = (eu.overlay.export_urban_needs() as PackedInt32Array).size() if why == "" else -1
		needs[W] = n
		ctx.log("export %d px wide: site box %.1f px, %d towns need a plan%s" % [W, 1.7 * W / 1200.0, n, "" if why == "" else " (setup: %s)" % why])
		if W == 32768 and n > 0:
			var fetched: String = await eu._fetch_urban(bridge)
			var layouts: Dictionary = eu.overlay.get("_urban_layouts")
			var setts: Array = eu.overlay.get("_settlements")
			var pick := -1
			var lay: Dictionary = EXPORT_OVERLAY.layout(W, H, gw, gh)
			var R := 1024
			for i in layouts.keys():
				if layouts[i] == null:
					continue
				var tp: Vector2 = EXPORT_OVERLAY.texture_to_export(Vector2(int(setts[i]["x"]), int(setts[i]["y"])) + Vector2(0.5, 0.5), lay)
				if tp.x > R and tp.y > R and tp.x < W - R and tp.y < H - R:
					pick = i
					break
			_check(ctx, "town plans were laid out for the export (%s)" % ("ok" if fetched == "" else fetched), fetched == "" and pick >= 0, "pick %d of %d" % [pick, layouts.size()])
			if pick >= 0:
				var tpx: Vector2 = EXPORT_OVERLAY.texture_to_export(Vector2(int(setts[pick]["x"]), int(setts[pick]["y"])) + Vector2(0.5, 0.5), lay)
				var tile: PackedByteArray = await eu.render_tile(int(tpx.x) - R / 2, int(tpx.y) - R / 2, R, R)
				var revealed: Dictionary = eu.overlay.get("_urban_revealed")
				plans32 = {"pick": pick, "name": setts[pick].get("name", "?"), "x": tpx.x / W, "y": tpx.y / H, "ink": _ink(tile), "revealed": revealed.has(pick)}
				## 500 ink px only rules out an empty draw: 1 066 were measured on seed 9137 (a 46 px site box is a small plan).
				_check(ctx, "32768: the picked town (%s) is drawn as its plan" % plans32["name"], revealed.has(pick) and _ink(tile) > 500, "revealed %d towns, %d ink px" % [revealed.size(), _ink(tile)])
				_save(tile, R, dir.path_join("plan_32768.png"))
				_view(tile, R, 200, dir.path_join("plan_32768_view.png"))
		if W == 16384 and not plans32.is_empty():
			var H2 := H
			var tpx2 := Vector2(float(plans32["x"]) * W, float(plans32["y"]) * H2)
			var R2 := 512   ## the same ground as the 1024 px tile at 32768
			var tile2: PackedByteArray = await eu.render_tile(int(tpx2.x) - R2 / 2, int(tpx2.y) - R2 / 2, R2, R2)
			var revealed2: Dictionary = eu.overlay.get("_urban_revealed")
			_check(ctx, "16384: the same town stays a pin (no plan revealed) and the tile is not empty", revealed2.is_empty() and _ink(tile2) > 100, "revealed %d, %d ink px" % [revealed2.size(), _ink(tile2)])
			_save(tile2, R2, dir.path_join("pin_16384.png"))
			_view(tile2, R2, 100, dir.path_join("pin_16384_view.png"))
		eu.queue_free()
		await ctx.wait(0.2)
	# 4096 never reaches the gate; the order of the five widths is the sweep, asserted as literals.
	_check(ctx, "no plan is asked for at 4096, 8192 or 16384 px (small exports stay clean)", int(needs[4096]) == 0 and int(needs[8192]) == 0 and int(needs[16384]) == 0, str(needs))
	_check(ctx, "plans are asked for at 24576 px (box 34.8 px, above 32)", int(needs[24576]) > 0, str(needs))
	_check(ctx, "plans are asked for at 32768 px (box 46.4 px; 75 refused them)", int(needs[32768]) > 0, str(needs))
	ctx.log("frames: %s" % dir)
	ctx.log("DRIVE %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
