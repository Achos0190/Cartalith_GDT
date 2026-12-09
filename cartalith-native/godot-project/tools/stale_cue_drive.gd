extends RefCounted
## Reopen shows no "The terrain has changed since labels were last generated" cue, a real sculpt does (OUTSTANDING_WORK, seen
## on the tablet in generated_labels_drive.gd's reopen phase, 2026-11-28). Real input only, a default New World, from launch.
## phase "edit" (STALE_PHASE unset): New World, File > Save project through its dialog, state to user://stale_state.json.
## phase "reopen": the saved world opened from the welcome card / worlds list; the CARTO Labels panel's cue is read (S1: not
## shown; S1b: the world has a Sculpt draft, the case that emits), then a real sculpt (WORLD, the Sculpt tool, a drag on the
## map, "Commit to map" clicked) and the cue is read again (S2: shown, with the terrain sentence).
## Env STALE_SHOTS. Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone
##   res://tools/stale_cue_drive.gd --dll DLL --out DIR --root C:/cw/<root>
##   Add --fresh on the first phase (a clean scratch worlds list; a phone list of earlier saves hides "+ NEW WORLD").

const NEW_NAME := "Zorkmere"
const STATE_FILE := "user://stale_state.json"   ## what phase "edit" did, for phase "reopen" (user:// is the scratch APPDATA)

var _fails := 0
var _checks := 0
var _ctx
var _app
var _ov
var _vp: Viewport
var _bridge
var _carto
var _touch := false
var _form := ""
var _shots := ""


func _check(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	_log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


## `ctx.log`, and the same line appended to `$HAND_SHOTS/<form>_log.txt` at once: a run the launcher kills at its timeout
## loses the log lines Godot had not flushed, and the file says how far it got.
func _log(s: String) -> void:
	_ctx.log(s)
	if _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		var path := "%s/%s_log.txt" % [_shots, _form]
		var f := FileAccess.open(path, FileAccess.READ_WRITE if FileAccess.file_exists(path) else FileAccess.WRITE)
		f.seek_end()
		f.store_line("%d %s" % [Time.get_ticks_msec(), s])
		f.close()


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _shot(name: String) -> void:
	await _frames(4)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])


# ---- real input (labels_touch_drive.gd's: a finger is a ScreenTouch/ScreenDrag plus Godot's emulated mouse) -------------

func _dn(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = true
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _mv(p: Vector2, from: Vector2) -> void:
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		Input.parse_input_event(d)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseMotion.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.position = p
		m.global_position = p
		m.relative = p - from
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _up(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = false
		m.position = p
		m.global_position = p
		_vp.push_input(m)
	await _frames(4)


func _tap(p: Vector2) -> void:
	if not _touch:
		var hv := InputEventMouseMotion.new()
		hv.position = p
		hv.global_position = p
		_vp.push_input(hv)
		await _frames(2)
	await _dn(p)
	await _up(p)
	await _frames(4)


func _drag(a: Vector2, b: Vector2, steps: int = 8) -> void:
	await _dn(a)
	var cur := a
	for s in steps:
		var nxt := a.lerp(b, float(s + 1) / float(steps))
		await _mv(nxt, cur)
		cur = nxt
	await _up(b)
	await _frames(4)


func _key(code: Key, ctrl := false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.ctrl_pressed = ctrl
		_vp.push_input(k)
	await _frames(2)


func _type(s: String) -> void:
	for ch in s:
		for down in [true, false]:
			var k := InputEventKey.new()
			k.pressed = down
			k.unicode = ch.unicode_at(0)
			k.keycode = OS.find_keycode_from_string(ch.to_upper()) if ch.to_upper() != ch.to_lower() else ch.unicode_at(0)
			k.physical_keycode = k.keycode
			_vp.push_input(k)
		await _frames(1)
	await _frames(3)


# ---- finding what is on screen -----------------------------------------------------------------------------------------

## True when `c` can be seen and pressed: visible, wholly on screen, and inside every ScrollContainer above it.
func _shown(c: Control) -> bool:
	if c == null or not is_instance_valid(c) or not c.is_visible_in_tree():
		return false
	var r := DriveCtx.rect_of(c)
	if r.size.x <= 0.0 or not Rect2(Vector2.ZERO, _vp.get_visible_rect().size).encloses(r):
		return false
	var n: Node = c.get_parent()
	while n != null:
		if n is ScrollContainer and not DriveCtx.rect_of(n as Control).grow(1.0).encloses(r):
			return false
		n = n.get_parent()
	return true


func _on_screen(nm: String) -> Control:
	for n in _app.find_children(nm, "Control", true, false):
		if _shown(n as Control):
			return n as Control
	return null


## Scroll every ScrollContainer above `c` so it shows (a user scrolls the dock to it).
func _reveal(c: Control) -> void:
	var n: Node = c.get_parent()
	while n != null:
		if n is ScrollContainer:
			(n as ScrollContainer).ensure_control_visible(c)
		n = n.get_parent()
	await _frames(6)


func _entries(pred: Callable) -> Array:
	return DriveCtx.dump_ui(_ctx).filter(pred)


func _wait_entry(pred: Callable, secs := 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var es := _entries(pred)
		if not es.is_empty():
			return es[0]
		await _ctx.wait(0.25)
	return {}


func _text_is(t: String) -> Callable:
	return func(e): return str(e["text"]).strip_edges() == t


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _wait_world() -> void:
	await _ctx.wait(2.0)
	var end := Time.get_ticks_msec() + 420000
	while Time.get_ticks_msec() < end and (_bridge.generating or not _bridge.has_world \
			or (_app.busy_overlay != null and _app.busy_overlay.visible)):
		await _ctx.wait(1.0)
	await _ctx.wait(3.0)
	await _frames(20)


# ---- the owner's route -------------------------------------------------------------------------------------------------

## Past the welcome card (desktop, tablet) or the worlds list (phone). `open_recent`: open the saved world from it instead.
func _boot(open_recent: String) -> void:
	if _form == "phone":
		var nw := await _wait_entry(_text_is("+ NEW WORLD"))
		_check("boot: the worlds list shows + NEW WORLD", not nw.is_empty())
		if open_recent != "":
			# a world card's caption line reads "<seed> · <edited>"; the save is `world_<seed>.ctl`
			var seed := open_recent.trim_prefix("world_")
			var row := await _wait_entry(func(e): return str(e["text"]).begins_with(seed + " "), 10.0)
			_check("R1a the worlds list shows the saved world", not row.is_empty(), open_recent)
			if not row.is_empty():
				await _tap(_centre(row))
				await _ctx.wait(1.0)
				var op := await _wait_entry(func(e): return str(e["text"]).strip_edges().to_upper() == "OPEN" and e["class"].contains("Button"), 5.0)
				if not op.is_empty():
					await _tap(_centre(op))
			return
		for _i in 3:   # a tap while the list is still settling can be lost; a person taps again
			await _tap(_centre(nw))
			await _ctx.wait(1.5)
			if _entries(_text_is("+ NEW WORLD")).is_empty():
				break
		return
	var cont := await _wait_entry(_text_is("Continue without a world"))
	_check("boot: the welcome card shows Continue without a world", not cont.is_empty())
	if open_recent != "":
		var row := await _wait_entry(func(e): return str(e["path"]).ends_with("/Title"), 10.0)   # the only world in this APPDATA
		_check("R1a the welcome card lists the saved world", not row.is_empty(), open_recent)
		if not row.is_empty():
			await _tap(_centre(row))
		return
	await _tap(_centre(cont))
	await _ctx.wait(0.5)
	var ok: bool = await DriveCtx.menu_open(_ctx, "File", "New world")
	_check("File > New world opens", ok)
	await _ctx.wait(1.5)


## New World with its defaults: its own button (desktop, tablet "Generate world"; phone "CREATE WORLD").
func _new_world() -> void:
	await _shot("00_new_world")
	# the dialog's own button, not the WORLD dock's "Generate world" behind it (a click there lands on the modal's shade)
	var gen := await _wait_entry(func(e): return e["class"].contains("Button") and e["enabled"] \
		and str(e["text"]).strip_edges().to_lower() in ["generate world", "create", "create world"] \
		and (_form == "phone" or (_app.get_node(NodePath(e["path"])) as Node).get_window() != _app.get_window()), 15.0)
	_check("New World offers its generate button", not gen.is_empty())
	if gen.is_empty():
		return
	await _tap(_centre(gen))
	await _wait_world()
	_check("a world from New World's defaults exists", _bridge.has_world and _bridge.grid_size().x >= 1024, str(_bridge.grid_size()))


## CARTO and the Label tool, by what is on screen.
func _reach_label_tool() -> void:
	if _form == "phone":
		var tab := {}
		for _i in 4:
			var cands := _entries(func(e): return str(e["text"]) in ["GENERATE", "CIVIL", "CARTO"] and e["rect"][1] > 700.0)
			if cands.is_empty():
				break
			cands.sort_custom(func(x, y): return x["rect"][1] > y["rect"][1])   # the bottom bar's tab, not the sheet's title
			tab = cands[0]
			if str(tab["text"]) == "CARTO":
				break
			var c := _centre(tab)
			await _drag(c, c + Vector2(-90.0, 0.0), 6)
			await _ctx.wait(0.8)
		_check("phone: the domain tab reaches CARTO", not tab.is_empty() and str(tab["text"]) == "CARTO", str(tab.get("text", "")))
		var row := await _wait_entry(func(e): return e["class"] == "Button" and str(e["text"]).strip_edges() == "Label" and e["rect"][1] > 400.0, 5.0)
		_check("phone: CARTO's sheet offers the Label tool", not row.is_empty())
		if not row.is_empty():
			await _tap(_centre(row))
			await _ctx.wait(0.8)
		# the sheet stays at half over the map; a finger drags its header down to see the map
		await _sheet_to("peek")
		_check("phone: the sheet is dragged down to peek", _app.phone_detent() == "peek", _app.phone_detent())
	else:
		# the rail's domain cells are Buttons with a rotated label child; the button carries "Cartography -- ..." as its tooltip
		var rail := await _wait_entry(func(e): return e["class"] == "Button" and str(e["tooltip"]).begins_with("Cartography --"), 5.0)
		_check("the rail offers CARTO", not rail.is_empty())
		if not rail.is_empty():
			await _tap(_centre(rail))
			await _ctx.wait(0.8)
		await _shot("01_carto")
		# the tool strip's Label button ("Label (L)", which the dock's own empty-list note points to: "arm Label (L) in TOOLS")
		var tool := await _wait_entry(func(e): return e["class"].contains("Button") and str(e["tooltip"]).begins_with("Label (L)"), 5.0)
		_check("CARTO's tool strip shows Label (L)", not tool.is_empty())
		if not tool.is_empty():
			await _tap(_centre(tool))
			await _ctx.wait(0.8)
	_check("the Label tool is armed", _app.armed_tool == "label", _app.armed_tool)


## Phone: drags the sheet's header (a finger on it, `_on_phone_sheet_grab_input`) until the sheet is `det` tall; it snaps
## to the nearest detent on release. The target height is read from the shell only to know where the finger goes.
func _sheet_to(det: String) -> void:
	if _form != "phone" or _app.phone_detent() == det:
		return
	var grab: Control = _app.get("_phone_sheet_grab")
	var sheet: Control = _app.get("_phone_tool_sheet")
	if grab == null or sheet == null or not grab.is_visible_in_tree():
		return
	var g0 := DriveCtx.rect_of(grab).get_center()
	var dy: float = DriveCtx.rect_of(sheet).size.y - float(_app._phone_detent_height(det))
	await _drag(g0, g0 + Vector2(0.0, dy), 10)
	await _ctx.wait(0.8)


## The map area a finger can reach: the viewport, above the phone's sheet.
func _map_area() -> Rect2:
	var r: Rect2 = DriveCtx.rect_of(_app.viewport as Control)
	if _form == "phone" and _app.get("_phone_sheet_col") != null:
		var top: float = DriveCtx.rect_of(_app._phone_sheet_col).position.y
		# and above the tool strip's chip ("LABEL", its hint beside it), which floats over the map's foot
		for e in _entries(func(e): return str(e["text"]).begins_with("Tap ") and e["rect"][1] > r.position.y + r.size.y * 0.5):
			top = minf(top, float(e["rect"][1]) - 30.0)
		r.size.y = minf(r.size.y, top - r.position.y)
	return r.grow(-24.0)


## A drawn generated name, as `{key, box}` (`box` in screen px): the overlay's own drawn rows, the same skips its draw makes,
## and its drawn box; a water name first, else a region, else a continent (a settlement's name sits on its pin). The one wholly inside the reachable map
## with the most room around it.
func _pick_drawn() -> Dictionary:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area()
	var boxes: Array = []
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", false)) or String(lb["text"]).is_empty() or _ov._label_hidden(lb):
			continue
		if not interior.has_point(_ov._point_to_screen(Vector2(lb["x"], lb["y"]), rect)):
			continue
		var b: Rect2 = xf * _ov._label_local_box(lb, rect)
		boxes.append({"key": _key_of(lb), "box": b, "class": String(lb.get("class", ""))})
	var chrome := _chrome_rects()
	var best := {}
	for klass in ["water", "region", "continental"]:   # water first: it is drawn `zoom`, the size mode the size slider used to leave at the floor
		var best_d := -1.0
		for d in boxes:
			# its left half in reach (on the phone's 338 % opening view a continent's name can run off the right edge)
			var bx: Rect2 = d["box"]
			if d["class"] != klass or not area.encloses(Rect2(bx.position, Vector2(bx.size.x * 0.5, bx.size.y)).grow(8.0)):
				continue
			if not _free_at(_on_text(bx), chrome):
				continue
			var room := 1e9
			for o in boxes:
				if o != d:
					room = minf(room, (d["box"] as Rect2).get_center().distance_to((o["box"] as Rect2).get_center()))
			if room > best_d:
				best_d = room
				best = d
		if not best.is_empty():
			break
	_log("   drawn generated names %d, picked %s" % [boxes.size(), str(best)])
	return best


## The title of an open "New ... label" prompt (`_prompt_label_name`, the Label tool's answer to a click on empty ground), or "".
## A Window's title is not a Control, so `dump_ui` cannot see it.
func _label_prompt() -> String:
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		var t := (w as Window).title
		if (w as Window).visible and t.begins_with("New ") and t.ends_with(" label"):
			return t
	return ""


## A generated row's key. Builds before `580900b5` (the owner's v.26.11.24-003 among them) sent no `key` on a render row, so it
## is rebuilt the way the engine builds it (`label_bridge::auto_key`: class, name, x and y to two places) for an unedited row.
func _key_of(lb: Dictionary) -> String:
	if lb.has("key"):
		return String(lb["key"])
	return "%s|%s|%.2f|%.2f" % [String(lb.get("class", "")), String(lb["text"]), float(lb["x"]), float(lb["y"])]


## Drags the map (a finger on empty map pans while the Label tool is armed) so the drawn region, water or continent name
## nearest the reachable map's centre lands in its middle.
func _pan_to_nearest_name() -> void:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area()
	var best := Vector2.INF
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", false)) or String(lb["text"]).is_empty() or _ov._label_hidden(lb) 				or not (String(lb.get("class", "")) in ["region", "water", "continental"]):
			continue
		var c: Vector2 = (xf * _ov._label_local_box(lb, rect)).get_center()
		if c.distance_to(area.get_center()) < best.distance_to(area.get_center()):
			best = c
	if best == Vector2.INF:
		return
	var from := area.get_center() + Vector2(0.0, area.size.y * 0.2)
	_log("   panning the map by %s to bring a name into reach" % str(area.get_center() - best))
	await _drag(from, from + (area.get_center() - best), 12)
	await _ctx.wait(0.8)


## The rects of the buttons and panels drawn over the map (zoom buttons, the layers button, the phone's header and tool
## chip): a tap there is theirs, not the map's.
func _chrome_rects() -> Array:
	var vp_path := str((_app.viewport as Node).get_path())
	var out: Array = []
	for e in DriveCtx.dump_ui(_ctx):
		var path := str(e["path"])
		# the map's own subtree, and the containers that hold the map, are not over it
		if (str(e["class"]).contains("Button") or str(e["class"]).contains("Panel")) and not path.begins_with(vp_path) 				and not vp_path.begins_with(path + "/"):
			var r: Array = e["rect"]
			out.append(Rect2(r[0], r[1], r[2], r[3]))
	return out


func _free_at(p: Vector2, chrome: Array) -> bool:
	for r: Rect2 in chrome:
		# a backdrop as big as a quarter of the map is a frame behind it, not a control over it
		if r.grow(6.0).has_point(p) and r.get_area() < DriveCtx.rect_of(_app.viewport as Control).get_area() * 0.25:
			return false
	return true


## A point on the drawn name a person clicks: on the text, a quarter of the way in from its left end.
func _on_text(box: Rect2) -> Vector2:
	return Vector2(box.position.x + box.size.x * 0.25, box.get_center().y)


func _drawn_box(key: String) -> Rect2:
	var rect: Rect2 = _ov._displayed_rect()
	for lb: Dictionary in _ov._labels:
		if bool(lb.get("generated", false)) and _key_of(lb) == key:
			return _ov.get_global_transform_with_canvas() * _ov._label_local_box(lb, rect)
	return Rect2()



## True when a finger at screen point `p` would also press a pin (settlement, landmark, placed point of interest) or a
## placed icon: the overlay's own touch hit list (`MapOverlay.request_at`, the press it withholds). Such a press selects
## the mark as well as clicking the tool (`MapOverlay._release_touch_press`), and on the phone a landmark's card then
## covers the map (2026-12-09, a free point on a Peak's pin: H1-H3 red). Not bare ground, so `_free_point` skips it.
func _on_mark(p: Vector2) -> bool:
	var req: Dictionary = _ov.request_at(_ov.get_global_transform_with_canvas().affine_inverse() * p, "touch")
	for h: Dictionary in req.get("hits", []):
		if String(h.get("kind", "")) in ["settlement", "landmark", "poi", "icon"]:
			return true
	return false


## A screen point on bare map: inside the map interior and the reachable area, away from every drawn generated name and every
## control drawn over the map (so the click is the Label tool's "empty ground" and not a pick).
func _free_point() -> Vector2:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var interior: Rect2 = xf * _ov._interior_rect(rect)
	var area := _map_area().intersection(interior)
	var chrome := _chrome_rects()
	var boxes: Array = []
	for lb: Dictionary in _ov._labels:
		if String(lb["text"]) != "" and not _ov._label_hidden(lb):
			boxes.append((xf * _ov._label_local_box(lb, rect)).grow(40.0))
	var best := Vector2.ZERO
	var best_room := -1.0
	for fx in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:
		for fy in [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:   # not the top: the phone's header and the view chip float there
			var p := area.position + area.size * Vector2(fx, fy)
			if not _free_at(p, chrome) or _on_mark(p):
				continue
			var room := 1e9
			for b: Rect2 in boxes:
				room = minf(room, b.get_center().distance_to(p) if not b.has_point(p) else -1.0)
			if room > best_room:
				best_room = room
				best = p
	_log("   free point %s (room %.0f)" % [str(best), best_room])
	return best if best_room > 0.0 else Vector2.INF


## The CARTO Labels panel's cue, as the owner sees it: (visible, sentence). Opens the Labels category first (as a person does).
func _cue() -> Array:
	_carto.open_category("Labels")
	await _frames(6)
	var c: Control = _carto._label_gen_cue
	if _form == "phone" and c != null and c.is_visible_in_tree():
		await _sheet_to("half")   # the cue is in the sheet; a finger pulls it up and scrolls to it
		await _reveal(c)
	return [c != null and c.visible, String(_carto._label_gen_cue_note.text) if _carto._label_gen_cue_note != null else ""]


func _edit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	await _reach_label_tool()
	var cue: Array = await _cue()
	_log("   after New World: cue %s" % str(cue))
	# a hand-placed name (a click on bare ground, the name typed): the save then carries a labels document, which a reopened
	# world needs for the labelling pass to run at all (see the OUTSTANDING row this drive found)
	var at0 := _free_point()
	_check("setup: bare map to place a name on", at0 != Vector2.INF)
	await _tap(at0)
	await _ctx.wait(0.6)
	await _type("Hobbiton")
	await _key(KEY_ENTER)
	await _ctx.wait(1.0)
	_check("setup: one hand-placed label made", _bridge.label_list().size() == 1, str(_bridge.label_list().size()))
	await _shot("00_after_new_world")
	var opened: bool = await DriveCtx.menu_open(_ctx, "File", "Save project")
	_check("a File > Save project opens", opened)
	if not opened:
		await _shot("01_no_save_menu")   # what the MENU tab opened instead, for the failure
	await _ctx.wait(1.0)
	## set-up: the dialog lands in USERPROFILE, so point it at the scratch app storage first (DriveCtx.scratch_save_dir)
	var scratch: bool = (await DriveCtx.scratch_save_dir(_ctx)) > 0
	_check("setup: the save dialog points at the scratch app storage", scratch)
	var sv := await _wait_entry(func(e): return e["class"].contains("Button") and e["enabled"] \
		and str(e["text"]).strip_edges().to_lower() in ["save", "replace"], 10.0)
	_check("b the save dialog offers Save", not sv.is_empty())
	if scratch and not sv.is_empty():   # never press Save while the dialog points outside the scratch APPDATA
		await _tap(_centre(sv))
	var end := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < end and String(_app.current_project_path) == "":
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	var path := String(_app.current_project_path)
	_check("c the world is saved", path != "" and FileAccess.file_exists(path), path)
	var f := FileAccess.open(STATE_FILE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"path": path}))
	f.close()


func _reopen_leg() -> void:
	var f := FileAccess.open(STATE_FILE, FileAccess.READ)
	_check("setup: phase edit left its state", f != null)
	if f == null:
		return
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	await _boot(String(st["path"]).get_file().get_basename())
	await _wait_world()
	_ov = _app.viewport.overlay
	_check("R1 the saved world is open again", String(_app.current_project_path) == String(st["path"]), String(_app.current_project_path))
	await _reach_label_tool()
	await _ctx.wait(1.0)
	_log("   sculpt draft restored on open: %s; stamps %d" % [str(_bridge.last_open_restored), _bridge.sculpt_stamp_count()])
	var cue: Array = await _cue()
	await _shot("01_reopened_labels")
	_check("S0 positive control: the labelling pass ran on the reopened world", bool(_carto._label_gen_ran))
	_check("S1 after reopening, the Labels panel shows no cue at all (nothing was sculpted)", not bool(cue[0]), str(cue))
	_check("S1b ... and the stale flag is off", not bool(_carto._label_terrain_stale))
	await _sculpt_real()
	await _reach_label_tool()   # back to CARTO, where the cue is shown
	cue = await _cue()
	await _shot("02_after_sculpt")
	_check("S2 a real sculpt commit shows the terrain-changed cue", bool(cue[0]) and String(cue[1]).begins_with("The terrain has changed"), str(cue))


## Where a person would start a drag of `delta` on the open map: the first point, from the centre of `area` outward on a
## 24 px grid, where both ends of the drag land on the map itself and not on map chrome, by the shell's own test
## (`ViewportHost._on_map`, which excludes the navpad row and every control drawn over the map). Why: on the 393 x 852
## phone at the "half" detent, arming a drawing tool shows the navpad's Pan-mode latch (`_sync_pan_btn`) and the row
## floats at (184, 179)-(228, 223), exactly on the band's centre (196.5, 200); a drag started there pressed the latch,
## never reached `MapOverlay`, and T1 read 0 stamps (2026-12-09 triage, `DIAG top ... tip='Pan mode'`). A person does
## not start a stroke on a button. Falls back to the centre, logged, so a map with no open point still fails T1 visibly.
## Must never pick a point by a hard-coded coordinate: the row moves with the detent and the dominant hand.
func _open_map_point(area: Rect2, delta: Vector2) -> Vector2:
	var host: Control = _app.viewport
	var c := area.get_center()
	for ring in 8:
		for dy in range(-ring, ring + 1):
			for dx in range(-ring, ring + 1):
				if maxi(absi(dx), absi(dy)) != ring:
					continue
				var p := c + Vector2(dx, dy) * 24.0
				if area.has_point(p) and area.has_point(p + delta) and host._on_map(p) and host._on_map(p + delta):
					if p != c:
						_log("   the band's centre %s is not open map (the control there: %s); the drag starts at %s" % [str(c), str(host._topmost_pick(_vp, c)), str(p)])
					return p
	_log("   no open map point in %s; dragging at its centre" % str(area))
	return c


## WORLD, the Sculpt tool, a drag on the map, "Commit to map" -- real clicks. Logs what it found when a step is missing.
func _sculpt_real() -> void:
	# WORLD: the first cell of the rail (desktop, tablet) or the domain tab swiped back (phone)
	if _form == "phone":
		for _i in 4:
			var tabs := _entries(func(e): return str(e["text"]) in ["GENERATE", "CIVIL", "CARTO"] and e["rect"][1] > 700.0)
			tabs.sort_custom(func(x, y): return x["rect"][1] > y["rect"][1])   # the bottom bar's tab, not the sheet's title
			if tabs.is_empty() or str(tabs[0]["text"]) == "GENERATE":
				break
			var c := _centre(tabs[0])
			# the tab cycles on a swipe; try the reverse direction first, then the way CARTO was reached
			await _drag(c, c + Vector2(90.0, 0.0), 6)
			await _ctx.wait(0.8)
		await _shot("03_phone_world")
	else:
		var rail := _entries(func(e): return e["class"] == "Button" and str(e["tooltip"]).contains(" -- ") and e["rect"][0] < 70.0)
		rail.sort_custom(func(x, y): return x["rect"][1] < y["rect"][1])
		for e in rail:
			_log("   rail: '%s' %s" % [str(e["tooltip"]).left(40), str(e["rect"])])
		if not rail.is_empty():
			await _tap(_centre(rail[0]))
			await _ctx.wait(0.8)
	# the Sculpt category header, then a geological-feature chip (the first of the picker's 5-column grid): a chip arms the tool
	var hdr := await _wait_entry(func(e): return e["class"] == "Button" and str(e["text"]).strip_edges() == "SCULPT", 5.0)
	if hdr.is_empty():
		await _shot("03_no_sculpt")
		for e in _entries(func(e): return e["class"].contains("Button") and e["rect"][1] > 300.0):
			_log("   button: '%s' tip '%s' %s" % [str(e["text"]).left(30), str(e["tooltip"]).left(30), str(e["rect"])])
	_check("T0a the World dock offers the Sculpt category", not hdr.is_empty())
	if hdr.is_empty():
		return
	await _tap(_centre(hdr))
	await _ctx.wait(1.0)
	var chip: Control = null
	for g in _app.find_children("*", "GridContainer", true, false):
		if (g as GridContainer).columns == 5 and (g as Control).is_visible_in_tree() and g.get_child_count() > 0 and g.get_child(0) is Button:
			chip = g.get_child(0) as Control
			break
	_check("T0 the Sculpt category shows its feature chips", chip != null)
	if chip == null:
		return
	await _reveal(chip)
	await _shot("03_sculpt_chips")
	await _tap(DriveCtx.rect_of(chip).get_center())
	await _ctx.wait(0.8)
	_check("T0b the Sculpt tool is armed", _app.armed_tool == "sculpt", _app.armed_tool)
	var a := _map_area()
	var c := _open_map_point(a, Vector2(40.0, 10.0))
	## T1's failure detail: what the finger lands on (the control the pointer hovers after the press point is reached),
	## the map's touch class for the armed tool and the phone sheet's detent.
	await _ctx.wait(0.1)
	var strokes := [0]
	var on_stroke := func(_a = null, _b = null, _c = null, _d = null, _e = null, _f = null): strokes[0] += 1
	_app.viewport.overlay.map_stroke_sample.connect(on_stroke)
	await _drag(c, c + Vector2(40.0, 10.0), 6)
	await _ctx.wait(0.8)
	_app.viewport.overlay.map_stroke_sample.disconnect(on_stroke)
	var hov: Control = _vp.gui_get_hovered_control()
	_check("T1 the drag put a stamp on the draft", _bridge.sculpt_stamp_count() > 0, "%d; drag at %s, hovered %s, tool kind %d, stroke samples %d, detent %s, map overlay %s, map area %s" % [
		_bridge.sculpt_stamp_count(), str(c), str(hov.get_path()) if hov != null else "none", int(_app.viewport._tool_kind), strokes[0],
		_app.phone_detent() if _form == "phone" else "-", str(_app.viewport.overlay.get_path()), str(a)])
	var cm: Button = null
	for n in _app.find_children("*", "Button", true, false):
		if (n as Button).text.to_lower().contains("commit to map") and (n as Button).is_visible_in_tree():
			cm = n as Button
	if cm != null:
		await _sheet_to("half")   # phone: the sheet is at peek over the map; a finger pulls it up
		await _reveal(cm)   # a user scrolls the dock to it
	_log("   commit button: %s detent %s" % [("none" if cm == null else "%s disabled=%s" % [str(DriveCtx.rect_of(cm)), str(cm.disabled)]), _app.phone_detent() if _form == "phone" else "-"])
	if cm == null or not _shown(cm):
		await _shot("04_no_commit")
		for n in _app.find_children("*", "Button", true, false):
			if (n as Button).text.to_lower().contains("commit"):
				_log("   a commit button: '%s' visible=%s %s" % [(n as Button).text, str((n as Control).is_visible_in_tree()), str(DriveCtx.rect_of(n as Control))])
	_check("T2 Commit to map is on screen and enabled", cm != null and _shown(cm) and not cm.disabled)
	if cm == null:
		return
	await _tap(DriveCtx.rect_of(cm).get_center())
	await _ctx.wait(2.0)
	_check("T3 the draft was committed", _bridge.sculpt_stamp_count() == 0, str(_bridge.sculpt_stamp_count()))


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("STALE_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	var phase := OS.get_environment("STALE_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	if phase == "reopen":
		await _reopen_leg()
	else:
		await _edit_leg()
	_log("stale cue drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
