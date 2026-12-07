extends "res://tools/follow_labels_drive.gd"
## Ruling JK item 2 (owner, 2026-12-07: "make sure every selected label always gets a glow"): every label the Label tool
## selects glows on the map, whatever its kind, and the glow goes with the selection and never reaches an export. Real input
## only, on the owner's route (New World with its defaults, the landmark and labelling passes, CARTO, the Label tool): a
## settlement name, a generated region (else water or continent) name, a hand-placed label and a river name, each tapped.
##   S1 the tap selects the label and the overlay holds its key (`MapOverlay._sel_label_keys`);
##   S2 the glow is on screen: in the label's box (grown by GROW px), at least GLOW_PX_PER_GLYPH changed pixels per glyph
##      between the frame with it selected and the same frame with the overlay's selection emptied (only the glow differs: the
##      dock, the phone's sheet and a hand label's handles stay); S2b the control: two frames without it do not change;
##   S3 Escape (the Label tool disarms) takes it away: the overlay holds no key;
##   S4 nothing glows before the first tap; S5 with nothing selected the "top" and "settlements" layers' build keys carry
##      nothing of it (the label digests are what they were); E1/E2 (desktop) an export copy built while a label is selected
##      holds no selection, and the same tile drawn with the selection forced back does differ (the positive control).
## Mutants are Python exact-literal edits of the scratch copy (the evidence folder's mutants.txt), not a flag here.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/label_glow_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env GLOW_SHOTS: the frames and crops)

const EXPORT_OVERLAY := preload("res://shell/export_overlay.gd")
## Changed frame pixels per glyph the glow must make (a labelled judgement: a box share failed on a diagonal river name whose
## box is mostly bare ground, 6 %, with the glow plain in the frame; every mutant in mutants.txt measures 0).
const GLOW_PX_PER_GLYPH := 6
const GROW := 8.0        ## px the label's box is grown by for the measurement: the glow reaches past the glyphs (DccTheme.LABEL_GLOW_*)
const HAND_TEXT := "Glowmere Reach"
const DIFF_MIN := 0.30   ## summed RGB difference that counts as a changed pixel (a labelled judgement, line_select_drive.gd's, which this replaces)


func _frame_now() -> Image:
	await _frames(6)
	return await _ctx.frame(4096)


## The screen box around a river name's laid glyphs.
func _band(d: Dictionary) -> Rect2:
	var r: Rect2 = (d["boxes"] as Array)[0]
	for b: Rect2 in d["boxes"]:
		r = r.merge(b)
	return r


## The number of frame pixels in `box` (screen px) that differ clearly between two frames, or -1. Not clipped to the reachable
## map: the two frames differ by the glow alone (the sheet and chrome are the same in both), and a name just above the phone's
## tool chip was all but cut away by that clip (3 rows of 12 measured, 2026-12-07).
func _box_diff(a: Image, b: Image, box: Rect2) -> int:
	if a.get_size() != b.get_size():
		return -1
	var sc := Vector2(a.get_size()) / _vp.get_visible_rect().size
	var r := box
	var total := 0
	var hit := 0
	for y in range(int(r.position.y * sc.y), int(r.end.y * sc.y)):
		for x in range(int(r.position.x * sc.x), int(r.end.x * sc.x)):
			if x < 0 or y < 0 or x >= a.get_width() or y >= a.get_height():
				continue
			total += 1
			var p := a.get_pixel(x, y)
			var q := b.get_pixel(x, y)
			if absf(p.r - q.r) + absf(p.g - q.g) + absf(p.b - q.b) > DIFF_MIN:
				hit += 1
	return hit if total > 0 else -1


## Saves the crop of `img` around `box` (grown 30 px), enlarged x3 nearest, as `<form>_<name>.png`: the frame a person opens.
func _crop(img: Image, box: Rect2, name: String) -> void:
	if _shots == "":
		return
	var sc := Vector2(img.get_size()) / _vp.get_visible_rect().size
	var r := Rect2i(Rect2(box.grow(30.0).position * sc, box.grow(30.0).size * sc)).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	if r.size.x <= 0 or r.size.y <= 0:
		return
	var c := img.get_region(r)
	c.resize(r.size.x * 3, r.size.y * 3, Image.INTERPOLATE_NEAREST)
	c.save_png("%s/%s_%s.png" % [_shots, _form, name])


## One label's leg: `tap_at` is where a person taps it, `key` the overlay key it must select as, `box_of` re-reads its drawn
## screen box (it can move when the selection raises the phone's sheet).
func _glow_leg(tag: String, tap_at: Vector2, key: String, box_of: Callable, glyphs: int) -> void:
	await _tap(tap_at)
	await _ctx.wait(1.0)
	if _form == "phone":
		await _sheet_to("peek")   # the selecting tap raised the sheet over the lower map (`_reveal_label_form`); a finger pulls it down
	await _ctx.wait(2.0)   # the label layers rebuild in the background at a zoom (`_refresh_layer`): the glow lands with that build
	var keys: PackedStringArray = _ov._sel_label_keys
	_check("%s S1 a tap selects it and the map holds its key" % tag, keys.has(key), "keys %s wanted '%s'" % [str(keys), key])
	var box: Rect2 = await box_of.call()
	_check("%s: it is still drawn after the tap" % tag, box.size.x > 0.0, str(box))
	if box.size.x <= 0.0:
		return
	var sel: Image = await _frame_now()
	await _shot("%s_selected" % tag)
	# the same view with only the glow taken away (the overlay's selection emptied; the dock, sheet and handles stay)
	_ov.set_selected_labels(PackedStringArray())
	await _ctx.wait(1.5)   # the label layers rebuild in the background at a zoom (`_refresh_layer`); the front holds till then
	var bare: Image = await _frame_now()
	var bare2: Image = await _frame_now()
	_ov.set_selected_labels(keys)
	await _ctx.wait(1.5)
	var diff := _box_diff(sel, bare, box.grow(GROW))
	var steady := _box_diff(bare, bare2, box.grow(GROW))
	var want := GLOW_PX_PER_GLYPH * glyphs
	_crop(sel, box, "%s_glow" % tag)
	_crop(bare, box, "%s_noglow" % tag)
	_log("GLOW %s %s: %d frame px change when the glow goes (%d glyphs), %d between two frames without it (box %s)" % [_form, tag, diff, glyphs, steady, str(box)])
	_check("%s S2 the glow is on screen while selected (>= %d px change without it)" % [tag, want], diff >= want, "%d" % diff)
	_check("%s S2b ... and the box is steady without it (the control)" % tag, steady == 0, "%d" % steady)
	await _key(KEY_ESCAPE)
	await _ctx.wait(0.6)
	await _shot("%s_deselected" % tag)
	_check("%s S3 Escape takes it away" % tag, (_ov._sel_label_keys as PackedStringArray).is_empty() and _app.armed_tool != "label",
		"keys %s tool %s" % [str(_ov._sel_label_keys), _app.armed_tool])
	await _rearm()


## Arms the Label tool again by what is on screen; on the phone the sheet is raised to half first (its tool row is hidden at peek).
func _rearm() -> void:
	if _form == "phone":
		await _sheet_to("half")
	await _reach_label_tool()
	await _ctx.wait(1.0)


## A settlement name the pins draw (`_pick_drawn`'s rule) with no landmark or settlement pin over it, so the glow under the
## pins' layer can be seen; else `_pick_drawn`'s own pick.
func _pick_clear_name() -> Dictionary:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var pins: Array = []
	for lm: Dictionary in _ov._landmarks:
		if lm.has("x") and lm.has("y"):
			pins.append(xf * _ov._point_to_screen(Vector2(float(lm["x"]), float(lm["y"])), rect))
	for st: Dictionary in _ov._settlements:
		pins.append(xf * _ov._point_to_screen(Vector2(float(st["x"]), float(st["y"])), rect))
	for lb: Dictionary in _ov._labels:   # and no name of the label pass over it (a province is often named after its town)
		if String(lb["text"]) != "" and not _ov._label_hidden(lb) and not lb.has("live_line") and lb.has("x"):
			var lbox: Rect2 = xf * _ov._label_local_box(lb, rect)
			pins.append(lbox)
	var area := _map_area()
	var chrome := _chrome_rects()
	for d in _pin_names():
		var bx: Rect2 = d["box"]
		if d["key"] == "" or not area.encloses(bx.grow(16.0)) or not _free_at(_on_text(bx), chrome) or bx.size.x < 20.0:
			continue
		var clear := true
		for p in pins:
			# a pin's teardrop stands up to ~40 px above its point and ~16 px either side (a labelled allowance)
			var cover: Rect2 = p if p is Rect2 else Rect2(p - Vector2(18.0, 44.0), Vector2(36.0, 48.0))
			if cover.intersects(bx.grow(6.0)):
				clear = false
				break
		if clear:
			return d
	return _pick_drawn()


# ---- the four kinds ------------------------------------------------------------------------------------------------------

## The pin name's drawn box; the settlements layer's plan is rebuilt in the background after a selection, and between builds
## the front plan can hold no entry for it (seen once, 2026-12-07), so it is read again for up to 4 s.
func _pin_box(key: String) -> Rect2:
	for _i in 8:
		await _frames(6)
		var b := _drawn_box(key)
		if b.size.x > 0.0:
			return b
		await _ctx.wait(0.5)
	return Rect2()


## A generated region, water or continent name drawn in the reachable map, clear of chrome: `{key, box}`, or {}.
func _pick_generated() -> Dictionary:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area()
	var chrome := _chrome_rects()
	for klass in ["region", "water", "continental"]:
		for lb: Dictionary in _ov._labels:
			if not bool(lb.get("generated", false)) or String(lb.get("class", "")) != klass or String(lb["text"]).is_empty() \
					or _ov._label_hidden(lb) or lb.has("live_line") or not lb.has("key"):
				continue
			if not interior.has_point(_ov._point_to_screen(Vector2(lb["x"], lb["y"]), rect)):
				continue
			var b: Rect2 = xf * _ov._label_local_box(lb, rect)
			if area.encloses(b.grow(8.0)) and _free_at(_on_text(b), chrome):
				return {"key": String(lb["key"]), "box": b, "text": String(lb["text"])}
	return {}


## Drags the map (a finger on empty map pans while the Label tool is armed) so the region, water or continent name nearest
## the reachable map's centre lands in its middle (hand_labels_drive.gd's pan).
func _pan_to_generated() -> void:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area()
	var best := Vector2.INF
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", false)) or String(lb["text"]).is_empty() or _ov._label_hidden(lb) or lb.has("live_line") 				or not (String(lb.get("class", "")) in ["region", "water", "continental"]):
			continue
		var c: Vector2 = (xf * _ov._label_local_box(lb, rect)).get_center()
		if c.distance_to(area.get_center()) < best.distance_to(area.get_center()):
			best = c
	if best == Vector2.INF:
		return
	var from := area.get_center() + Vector2(0.0, area.size.y * 0.2)
	await _drag(from, from + (area.get_center() - best), 12)
	await _ctx.wait(1.0)


func _gen_box(key: String) -> Rect2:
	await _frames(6)
	var rect: Rect2 = _ov._displayed_rect()
	for lb: Dictionary in _ov._labels:
		if String(lb.get("key", "")) == key:
			return _ov.get_global_transform_with_canvas() * _ov._label_local_box(lb, rect)
	return Rect2()


func _hand_box() -> Rect2:
	await _frames(6)
	var rect: Rect2 = _ov._displayed_rect()
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", true)) and String(lb["text"]) == HAND_TEXT:
			return _ov.get_global_transform_with_canvas() * _ov._label_local_box(lb, rect)
	return Rect2()


## A screen point on bare map, away from every drawn name and every control over the map, or `Vector2.INF`.
func _bare_point() -> Vector2:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area().intersection(xf * _ov._interior_rect(rect))
	var chrome := _chrome_rects()
	var boxes: Array = []
	for lb: Dictionary in _ov._labels:
		if String(lb["text"]) != "" and not _ov._label_hidden(lb) and not lb.has("live_line"):
			boxes.append((xf * _ov._label_local_box(lb, rect)).grow(40.0))
	for d in _pin_names():
		boxes.append((d["box"] as Rect2).grow(40.0))
	var best := Vector2.INF
	var best_room := 0.0
	for fx in [0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]:
		for fy in [0.3, 0.4, 0.5, 0.6, 0.7, 0.8]:
			var p := area.position + area.size * Vector2(fx, fy)
			if not _free_at(p, chrome):
				continue
			var room := 1e9
			for b: Rect2 in boxes:
				room = minf(room, -1.0 if b.has_point(p) else b.get_center().distance_to(p))
			if room > best_room:
				best_room = room
				best = p
	return best


func _river_box(key: String) -> Rect2:
	var d: Dictionary = await _drawn_river(key)
	return Rect2() if d.is_empty() else _band(d)


# ---- the export ------------------------------------------------------------------------------------------------------------

## E1/E2: an export copy built while `key` (a generated name in `_labels`) glows on the map holds no selection, and the tile
## around it drawn with the selection forced back onto the copy differs (so the glow would show in an export if it leaked).
func _export_check(key: String) -> void:
	var row := {}
	for lb: Dictionary in _ov._labels:
		if String(lb.get("key", "")) == key:
			row = lb
	_check("E0 the export check's label is selected on the map", not row.is_empty() and _ov._sel_label_keys.has(key), str(_ov._sel_label_keys))
	if row.is_empty():
		return
	var W := 4096
	var H := int(round(float(W) * float(_ov.get("_gh")) / float(_ov.get("_gw"))))
	var eu = EXPORT_OVERLAY.new()
	_app.add_child(eu)
	var why: String = eu.setup(_ov, W, H, {"labels": true}, [])
	_check("E0b the export copy builds", why == "", why)
	if why != "":
		eu.queue_free()
		return
	var lay: Dictionary = EXPORT_OVERLAY.layout(W, H, int(_ov.get("_gw")), int(_ov.get("_gh")))
	var c: Vector2 = EXPORT_OVERLAY.texture_to_export(Vector2(float(row["x"]), float(row["y"])) + Vector2(0.5, 0.5), lay)
	var R := 512
	var x0 := clampi(int(c.x) - R / 2, 0, W - R)
	var y0 := clampi(int(c.y) - R / 2, 0, H - R)
	_check("E1 the export copy holds no selection", (eu.overlay._sel_label_keys as PackedStringArray).is_empty() and (eu.overlay._sel_label_rows as Dictionary).is_empty(),
		str(eu.overlay._sel_label_keys))
	# both tiles rebuild the copy's layers first, so they differ by the selection alone
	eu.overlay._refresh_layers(true)
	var clean: PackedByteArray = await eu.render_tile(x0, y0, R, R)
	eu.overlay._sel_label_keys = _ov._sel_label_keys.duplicate()
	eu.overlay._resolve_selected_label_rows()
	eu.overlay._refresh_layers(true)
	var forced: PackedByteArray = await eu.render_tile(x0, y0, R, R)
	var differ := 0
	for i in range(0, mini(clean.size(), forced.size()), 4):
		if absi(int(clean[i]) - int(forced[i])) + absi(int(clean[i + 1]) - int(forced[i + 1])) + absi(int(clean[i + 2]) - int(forced[i + 2])) \
				+ absi(int(clean[i + 3]) - int(forced[i + 3])) > 24:
			differ += 1
	_log("EXPORT tile %d,%d %dpx: %d px differ between the export as built and with the selection forced back" % [x0, y0, R, differ])
	_check("E2 the same export tile with the selection forced back shows the glow (the positive control: the export could show it, and does not)",
		clean.size() == forced.size() and differ > 50, "%d px" % differ)
	if _shots != "":
		Image.create_from_data(R, R, false, Image.FORMAT_RGBA8, clean).save_png("%s/%s_export_tile.png" % [_shots, _form])
		Image.create_from_data(R, R, false, Image.FORMAT_RGBA8, forced).save_png("%s/%s_export_tile_forced.png" % [_shots, _form])
	eu.queue_free()
	await _ctx.wait(0.2)


# ---- the run ---------------------------------------------------------------------------------------------------------------

func _glow_run() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	await _reach_label_tool()
	if _form == "phone":
		await _ctx.wait(0.6)
	_check("S4 nothing glows before a selection", (_ov._sel_label_keys as PackedStringArray).is_empty())
	_check("S5a with nothing selected the label layers' build keys carry nothing of it",
		_ov._desired_key("top")["extra"] == null and not str(_ov._desired_key("settlements")["extra"]).contains("|"),
		"%s / %s" % [str(_ov._desired_key("top")["extra"]), str(_ov._desired_key("settlements")["extra"])])
	await _shot("00_nothing_selected")
	# 1. a settlement name, drawn by its pin, with no pin over it
	await _ctx.wait(1.5)   # the view settles after the tool arms (a tablet pick 1.5 s early tapped where the map had been)
	var pick := _pick_clear_name()
	if pick.is_empty() and _touch:
		await _pan_to_nearest_name()
		pick = _pick_clear_name()
	_check("setup: a settlement name is drawn by its pin in the reachable map", not pick.is_empty())
	if not pick.is_empty():
		_log("settlement name '%s'" % pick["text"])
		await _glow_leg("settlement", _on_text(pick["box"]), String(pick["key"]), _pin_box.bind(String(pick["key"])), String(pick["text"]).length())
	var lr: Dictionary = await _bridge.landmark_run()
	_log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await _ctx.wait(1.0)
	_bridge.param_set("labels_follow_lines", true)   # the river names are laid with the switch (river_names_drive.gd sets it the same way)
	_app.viewport.refresh()
	await _ctx.wait(1.5)
	_carto._regenerate_labels()
	await _ctx.wait(1.5)
	# 2. a generated region (else water or continent) name, from the label pass
	var gen := _pick_generated()
	if gen.is_empty() and _touch:
		await _pan_to_generated()
		gen = _pick_generated()
	_check("setup: a generated region, water or continent name is drawn in the reachable map", not gen.is_empty())
	if not gen.is_empty():
		_log("generated name '%s'" % gen["text"])
		await _glow_leg("region", _on_text(gen["box"]), String(gen["key"]), _gen_box.bind(String(gen["key"])), String(gen["text"]).length())
		if _form == "desktop":
			# the export copy is built while the name glows; the same tap selects it again
			await _tap(_on_text(await _gen_box(String(gen["key"]))))
			await _ctx.wait(0.8)
			await _export_check(String(gen["key"]))
			await _key(KEY_ESCAPE)
			await _ctx.wait(0.6)
			await _rearm()
	# 3. a hand-placed label: placed on bare ground (the New label prompt), then Escape, re-armed and tapped
	var at := _bare_point()
	_check("setup: bare map to place a hand label on", at != Vector2.INF)
	if at != Vector2.INF:
		var n0: int = _bridge.label_list().size()
		await _tap(at)
		await _ctx.wait(0.7)
		_check("setup: a click on bare ground asks for a New label", _label_prompt() != "", _label_prompt())
		await _type(HAND_TEXT)
		await _key(KEY_ENTER)
		await _ctx.wait(1.0)
		var made: int = _bridge.label_list().size()
		_check("setup: the hand label is placed", made == n0 + 1, "%d -> %d" % [n0, made])
		await _key(KEY_ESCAPE)
		await _ctx.wait(0.6)
		await _rearm()
		if _form == "phone":
			await _sheet_to("peek")
		var hb: Rect2 = await _hand_box()
		if made == n0 + 1 and hb.size.x > 0.0:
			await _glow_leg("hand", _on_text(hb), "hand:%d" % (made - 1), _hand_box, HAND_TEXT.length())
	# 4. a river name, laid along its river, at x16 (else x4)
	var fit: float = _app.viewport.zoom()
	var gs: Vector2i = _bridge.grid_size()
	var pivot := Vector2(gs) * 0.5
	var rpick := {}
	for target in [16.0, 4.0]:
		var cell := await _placed_name_cell(fit, target, pivot)
		if cell == Vector2.INF:
			continue
		await _zoom_to(target, fit, cell)
		rpick = _pick_river()
		if not rpick.is_empty():
			_log("river name '%s' picked at x%d" % [rpick["text"], int(target)])
			break
	_check("setup: a river name is drawn in the reachable map", not rpick.is_empty())
	if not rpick.is_empty():
		await _glow_leg("river", rpick["mid"], String(rpick["key"]), _river_box.bind(String(rpick["key"])), String(rpick["text"]).length())
	await _key(KEY_ESCAPE)
	await _ctx.wait(0.6)
	_check("S5 after the last Escape nothing glows and the layers' build keys carry nothing of it",
		(_ov._sel_label_keys as PackedStringArray).is_empty() and _ov._desired_key("top")["extra"] == null,
		"%s / %s" % [str(_ov._sel_label_keys), str(_ov._desired_key("top")["extra"])])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("GLOW_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	_log("form %s canvas %s touch=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch)])
	await _glow_run()
	_log("label glow drive (%s): %d checks, %d failure(s)" % [_form, _checks, _fails])
