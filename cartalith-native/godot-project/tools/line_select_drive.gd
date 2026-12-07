extends "res://tools/follow_labels_drive.gd"
## The Label tool's selection outline on a name laid along a line (OUTSTANDING "Line labels, what is left": a river, lake or
## ridge name drew no cue when selected). Real input only, on the owner's route (New World with its defaults, the landmark and
## labelling passes, CARTO, the Label tool, x16): a river name, then a lake (else ridge) name, each tapped on its glyphs.
##   S1 the tap selects the name (`_auto_sel`) and the overlay holds its key;
##   S2 the frame shows the outline: along the outline's own polyline (read from the overlay), at least RING_MIN of the pixels
##      change between the frame with the name selected and the frame after Escape; S2b two frames without it do not change;
##   S3 Escape (the Label tool disarms) takes it away: the overlay's key is empty;
##   S4 nothing is selected before the tap; S5 with nothing selected the top layer's build key is unchanged; S6 switch off: no
##      name is laid along a line and none is outlined.
## Mutants are Python exact-literal edits of the scratch copy (see the evidence folder's mutants.txt), not a flag here.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|phone res://tools/line_select_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env SN_SHOTS)

const RING_MIN := 0.4        ## share of the outline's own pixels that must change when it goes (a labelled judgement: the stroke and its halo change most of them, measured 60-100 % on desktop and phone; a mutant that draws nothing gave 0)
const DIFF_MIN := 0.30       ## summed RGB difference that counts as changed (a labelled judgement; a stroke over terrain is far above it)


## The outline the overlay lays for the name `key` (local px, as drawn), in screen px; empty when it is not drawn.
func _outline_screen(key: String) -> PackedVector2Array:
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var out := PackedVector2Array()
	var e: Dictionary = {}
	for r: Dictionary in _ov._river_glyphs:
		if String((r["row"] as Dictionary).get("key", "")) == key:
			e = r
	for lb: Dictionary in _ov._labels:
		if String(lb.get("key", "")) == key and lb.has("live_line"):
			e = lb["live_line"]
	if e.is_empty():
		return out
	for p: Vector2 in _ov._line_label_outline(e):
		out.append(xf * p)
	return out


## The share of pixels along the polyline `pts` (screen px, sampled every pixel, each with its 3 x 3 neighbours) that differ
## clearly between two frames of the same view, or -1.0 when the frames differ in size or there is no line. A diff over the
## whole band also counts whatever else moved in it (measured 2026-12-07: 379 changed band pixels around a river with the
## outline switched off by a mutant), so the outline is tested where it is drawn.
func _ring_frac(a: Image, b: Image, pts: PackedVector2Array) -> float:
	if a.get_size() != b.get_size() or pts.size() < 2:
		return -1.0
	var sc := Vector2(a.get_size()) / _vp.get_visible_rect().size
	var area := _map_area()   ## the reachable map: the phone's sheet covers part of a long name (41 % unfiltered, 2026-12-07)
	var total := 0
	var hit := 0
	for i in pts.size() - 1:
		var steps := maxi(int(pts[i].distance_to(pts[i + 1])), 1)
		for k in steps:
			var q := (pts[i].lerp(pts[i + 1], float(k) / float(steps))) * sc
			if not area.has_point(pts[i].lerp(pts[i + 1], float(k) / float(steps))):
				continue
			var x := int(q.x)
			var y := int(q.y)
			if x < 1 or y < 1 or x >= a.get_width() - 1 or y >= a.get_height() - 1:
				continue
			total += 1
			var changed := false
			for dy in range(-1, 2):
				for dx in range(-1, 2):
					var p := a.get_pixel(x + dx, y + dy)
					var r := b.get_pixel(x + dx, y + dy)
					if absf(p.r - r.r) + absf(p.g - r.g) + absf(p.b - r.b) > DIFF_MIN:
						changed = true
			if changed:
				hit += 1
	return float(hit) / float(total) if total > 0 else -1.0


func _band(d: Dictionary) -> Rect2:
	var r: Rect2 = (d["boxes"] as Array)[0]
	for b: Rect2 in d["boxes"]:
		r = r.merge(b)
	return r.grow(10.0)


func _frame_now() -> Image:
	await _frames(6)
	return await _ctx.frame(4096)


## One name's leg: tap it, count the outline, Escape, count again. `getter` re-reads the name as drawn (it can move when the
## selection raises the phone's sheet).
func _leg(tag: String, d: Dictionary, redraw: Callable) -> void:
	var key := String(d["key"])
	await _select(d)
	_check("%s S1 a tap on the name selects it" % tag, _carto._auto_sel == key and _ov._selected_line_key == key,
		"auto_sel '%s' overlay '%s' wanted '%s'" % [_carto._auto_sel, _ov._selected_line_key, key])
	var d2: Dictionary = await redraw.call(key)
	_check("%s: the name is still drawn after the tap" % tag, not d2.is_empty())
	if d2.is_empty():
		return
	await _shot("%s_selected" % tag)
	var ring := _outline_screen(key)
	var sel: Image = await _frame_now()
	await _key(KEY_ESCAPE)
	await _ctx.wait(0.6)
	var off: Image = await _frame_now()
	var off2: Image = await _frame_now()
	await _shot("%s_deselected" % tag)
	var frac := _ring_frac(sel, off, ring)
	var steady := _ring_frac(off, off2, ring)
	_log("OUTLINE %s %s: %.0f %% of the %d outline vertices' pixels change when the outline goes, %.0f %% between two frames without it" % [_form, tag, 100.0 * frac, ring.size(), 100.0 * steady])
	_check("%s S2 the outline is on screen while selected (>= %.0f %% of its pixels change when it goes)" % [tag, 100.0 * RING_MIN], frac >= RING_MIN, "%.2f" % frac)
	_check("%s S2b ... and the ring is steady without it (the control: two frames, no change)" % tag, steady == 0.0, "%.2f" % steady)
	_check("%s S3 Escape takes it away" % tag, _ov._selected_line_key == "" and _app.armed_tool != "label",
		"overlay '%s' tool %s" % [_ov._selected_line_key, _app.armed_tool])
	await _reach_label_tool()


func _drawn_any_line(key: String) -> Dictionary:
	var d := await _drawn_line(key)
	return d if not d.is_empty() else await _drawn_river(key)


func _line_select_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	var lr: Dictionary = await _bridge.landmark_run()
	_log("landmark run ok %s placed %s" % [str(lr.get("ok", false)), str(lr.get("placed", 0))])
	_app.viewport.refresh()
	await _ctx.wait(1.0)
	_carto._regenerate_labels()
	await _ctx.wait(1.0)
	# the river names are pushed with the switch (river_names_drive.gd sets it the same way)
	_bridge.param_set("labels_follow_lines", true)
	_app.viewport.refresh()
	await _ctx.wait(1.5)
	_carto._regenerate_labels()
	await _ctx.wait(1.0)
	_check("setup: labels_follow_lines is on with %d river rows and %d lines" % [_ov._river_label_rows.size(), _ov._follow_lines.size()],
		_ov._line_labels_on and not _ov._river_label_rows.is_empty())
	await _reach_label_tool()
	var fit: float = _app.viewport.zoom()
	var gs: Vector2i = _bridge.grid_size()
	var pivot := Vector2(gs) * 0.5
	# a river name
	var pick := {}
	for target in [16.0, 4.0]:
		var cell := await _placed_name_cell(fit, target, pivot)
		if cell == Vector2.INF:
			continue
		await _zoom_to(target, fit, cell)
		pick = _pick_river()
		if not pick.is_empty():
			pivot = cell
			_log("river name '%s' picked at x%d" % [pick["text"], int(target)])
			break
	_check("setup: a river name is drawn in the reachable map", not pick.is_empty())
	if not pick.is_empty():
		_check("S4 no name is outlined before a selection", _ov._selected_line_key == "")
		await _leg("river", pick, _drawn_river)
	# a lake (else ridge) name
	var lpick := {}
	for kind in ["lake", "ridge"]:
		for target in [16.0, 4.0]:
			var cell := await _laid_cell(fit, target, pivot, kind)
			if cell == Vector2.INF:
				continue
			await _zoom_to(target, fit, cell)
			lpick = _pick_line(kind)
			if not lpick.is_empty():
				_log("%s name '%s' picked at x%d" % [kind, lpick["text"], int(target)])
				break
		if not lpick.is_empty():
			break
	_check("setup: a lake or ridge name laid along its line is drawn in the reachable map", not lpick.is_empty())
	if not lpick.is_empty():
		await _leg("lake", lpick, _drawn_line)
	# `_leg` re-armed the Label tool for the next name, and a re-armed tool still holds its selection (its form shows it), so
	# the outline is back: Escape again, then nothing is selected on the map.
	await _key(KEY_ESCAPE)
	await _ctx.wait(0.6)
	# Nothing selected: the top layer's build key is what it was before this change (an empty extra), and with the switch off
	# no name is laid along a line, so there is nothing to outline.
	_check("S5 with nothing selected the top layer's build key carries nothing extra", _ov._desired_key("top")["extra"] == "", str(_ov._desired_key("top")["extra"]))
	_bridge.param_set("labels_follow_lines", false)
	_app.viewport.refresh()
	await _ctx.wait(1.5)
	_check("S6 switch off: the line names are off (`_draw_river_labels` draws none, lakes and ridges are at their points) and none is outlined",
		not _ov._line_labels_on and _ov._follow_lines.is_empty() and _ov._selected_line_key == "",
		"on %s, %d lines, key '%s'" % [str(_ov._line_labels_on), _ov._follow_lines.size(), _ov._selected_line_key])


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("SN_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	_log("form %s canvas %s touch=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch)])
	await _line_select_leg()
	_log("line select drive (%s): %d checks, %d failure(s)" % [_form, _checks, _fails])
