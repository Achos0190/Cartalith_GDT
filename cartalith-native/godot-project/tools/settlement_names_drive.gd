extends RefCounted
## Ruling IF (owner, 2026-11-29: *"I want the auto placed ones to follow the same editable logic"*): a settlement's name, drawn
## by its pin, is edited with the Label tool like a generated label; the right-click card picks a hand-placed name by its drawn
## text; a world saved with no labels at all reopens with a label bridge. Real input only, on the owner's route
## (generated_labels_drive.gd's: New World with its defaults, the 2048 class; CARTO; the Label tool), one phase per launch:
##   phase "edit"        (SN_PHASE unset): on a settlement name the pins DRAW (chosen from the pins' own placement plan, a name
##                        the engine's cull left out of the label pass preferred), a click on its text selects the NAME and not
##                        the pin (N1), shows its form (N2), typing renames the drawn name and not the settlement (N3), a drag
##                        moves it where it is dropped without panning (N4), the size slider makes it bigger (N5), Hide hides it
##                        and Show brings it back (N6); File > Save project saves it (N7).
##   phase "reopen"      (same --root): the world opens again (R1), every edit is drawn (R2), a click selects it again, then
##                        collision culling off and on (two labelling passes, a regenerate) and every edit is still drawn (R3).
##   phase "plain"       New World, then File > Save project with no label made or edited (the save carries no labels document).
##   phase "placeedit"   a rename in the place editor and an add with the Settlement tool (see `_placeedit_leg`).
##   phase "plainreopen" that save reopened: the Labels panel does not say "Labels need a generated world" and the pass ran (P1),
##                        the pins' names have keys (P2); then a hand-placed name is made, and a right-click (desktop) or a
##                        hold (touch) on its text a quarter in from its left end opens the card with that label in it (C1).
## Every check is an ok/FAIL line against a literal; the launcher exits 1 on a FAIL. Engine reads only ASSERT. Frames:
## `$SN_SHOTS/<form>_<step>.png`. Mutants: `cartalith-native/tools/settlement_names_mutants.py`.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/settlement_names_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env SN_SHOTS, SN_PHASE)
##        Add --fresh on the first phase (a clean scratch worlds list; a phone list of earlier saves hides "+ NEW WORLD").

const NEW_NAME := "Zorkmere"
const HAND_NAME := "Quillhaven"
const PE_NAME := "Varnholt"   ## the place editor's rename (phase "placeedit")
const STATE_FILE := "user://sn_drive_state.json"   ## what one phase did, for the next (user:// is the scratch APPDATA)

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


## `ctx.log`, and the same line appended to `$SN_SHOTS/<form>_log.txt` at once: a run the launcher kills at its timeout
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



# ---- what the pins draw -------------------------------------------------------------------------------------------------

## The front set's settlement placement plan (the names the pins drew this frame), or [].
func _plan_entries() -> Array:
	var L: Dictionary = _ov._layers.get("settlements", {})
	if L.is_empty():
		return []
	var plan = L["plan"][int(L["front"])]
	return [] if plan == null else plan["entries"]


## Every settlement name the pins draw now: `{key, box (screen px), i, text}`; `key` is "" for a pin with no name row.
func _pin_names() -> Array:
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var out: Array = []
	for en: Dictionary in _plan_entries():
		if bool(en["dot"]) or en.get("box") == null:
			continue
		var row: Dictionary = _ov._pin_name_row(_ov._settlements[int(en["i"])])
		out.append({"key": String(row.get("key", "")), "box": xf * (en["box"] as Rect2), "i": int(en["i"]),
			"text": String(en.get("name", ""))})
	return out


func _drawn(key: String) -> Dictionary:
	for d in _pin_names():
		if d["key"] == key:
			return d
	return {}


func _drawn_box(key: String) -> Rect2:
	var d := _drawn(key)
	return d["box"] if not d.is_empty() else Rect2()


## The rects of the buttons and panels drawn over the map: a tap there is theirs, not the map's.
func _chrome_rects() -> Array:
	var vp_path := str((_app.viewport as Node).get_path())
	var out: Array = []
	for e in DriveCtx.dump_ui(_ctx):
		var path := str(e["path"])
		if (str(e["class"]).contains("Button") or str(e["class"]).contains("Panel")) and not path.begins_with(vp_path) \
				and not vp_path.begins_with(path + "/"):
			var r: Array = e["rect"]
			out.append(Rect2(r[0], r[1], r[2], r[3]))
	return out


func _free_at(p: Vector2, chrome: Array) -> bool:
	for r: Rect2 in chrome:
		if r.grow(6.0).has_point(p) and r.get_area() < DriveCtx.rect_of(_app.viewport as Control).get_area() * 0.25:
			return false
	return true


## A point on the drawn name a person clicks: on the text, a quarter of the way in from its left end.
func _on_text(box: Rect2) -> Vector2:
	return Vector2(box.position.x + box.size.x * 0.25, box.get_center().y)


func _label_prompt() -> String:
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		var t := (w as Window).title
		if (w as Window).visible and t.begins_with("New ") and t.ends_with(" label"):
			return t
	return ""


## A settlement name the pins draw, wholly in the reachable map and clear of chrome, with the most room around it; one the
## engine's cull left out of the label pass (no render row with its key: the rows Ruling IF added) is preferred.
func _pick_drawn() -> Dictionary:
	var area := _map_area()
	var chrome := _chrome_rects()
	var names := _pin_names()
	var in_pass := {}
	for lb: Dictionary in _ov._labels:
		if lb.has("key"):
			in_pass[String(lb["key"])] = true
	var best := {}
	for culled_only in [true, false]:
		var best_d := -1.0
		for d in names:
			var bx: Rect2 = d["box"]
			if d["key"] == "" or (culled_only and in_pass.has(d["key"])) or not area.encloses(bx.grow(8.0)):
				continue
			if not _free_at(_on_text(bx), chrome) or bx.size.x < 20.0:
				continue
			var room := 1e9
			for o in names:
				if o != d:
					room = minf(room, bx.get_center().distance_to((o["box"] as Rect2).get_center()))
			if room > best_d:
				best_d = room
				best = d
		if not best.is_empty():
			best["culled"] = culled_only
			break
	_log("   pin names drawn %d (%d with a key, %d in the label pass), picked %s" % [names.size(),
		names.filter(func(d): return d["key"] != "").size(), in_pass.size(), str(best)])
	return best


## Drags the map (a finger on empty map pans while the Label tool is armed) so the pin name nearest the reachable map's centre
## lands in its middle.
func _pan_to_nearest_name() -> void:
	var area := _map_area()
	var best := Vector2.INF
	for d in _pin_names():
		var c: Vector2 = (d["box"] as Rect2).get_center()
		if c.distance_to(area.get_center()) < best.distance_to(area.get_center()):
			best = c
	if best == Vector2.INF:
		return
	var from := area.get_center() + Vector2(0.0, area.size.y * 0.2)
	await _drag(from, from + (area.get_center() - best), 12)
	await _ctx.wait(0.8)


## Another drawn settlement name in the reachable map, or {}.
func _other_drawn(key: String) -> Dictionary:
	var area := _map_area()
	for d in _pin_names():
		if d["key"] != key and area.grow(-8.0).has_point((d["box"] as Rect2).get_center()):
			return d
	return {}


func _save_project() -> String:
	var opened: bool = await DriveCtx.menu_open(_ctx, "File", "Save project")
	_check("save: File > Save project opens", opened)
	await _ctx.wait(1.0)
	## set-up: the dialog lands in USERPROFILE, so point it at the scratch app storage first (DriveCtx.scratch_save_dir)
	var scratch: bool = (await DriveCtx.scratch_save_dir(_ctx)) > 0
	_check("setup: the save dialog points at the scratch app storage", scratch)
	await _shot("save_dialog")
	var sv := await _wait_entry(func(e): return e["class"].contains("Button") and e["enabled"] \
		and str(e["text"]).strip_edges().to_lower() in ["save", "replace"], 10.0)
	_check("save: the save dialog offers Save", not sv.is_empty())
	if scratch and not sv.is_empty():   # never press Save while the dialog points outside the scratch APPDATA
		await _tap(_centre(sv))
	var end := Time.get_ticks_msec() + 120000
	while Time.get_ticks_msec() < end and String(_app.current_project_path) == "":
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	var path := String(_app.current_project_path)
	_check("save: the world is saved", path != "" and FileAccess.file_exists(path), path)
	return path


func _settlement_name(i: int) -> String:
	var ss: Array = _bridge.settlements()
	return String((ss[i] as Dictionary).get("name", "")) if i < ss.size() else ""


func _edit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	await _reach_label_tool()
	if _form == "phone":
		await _ctx.wait(0.6)
	await _shot("02_label_tool")
	var pick := _pick_drawn()
	for _i in 2:
		if not pick.is_empty() or not _touch:
			break
		await _pan_to_nearest_name()
		pick = _pick_drawn()
	_check("setup: a settlement name is drawn by its pin in the reachable map", not pick.is_empty())
	if pick.is_empty():
		return
	var key := String(pick["key"])
	var si := int(pick["i"])
	var orig := _settlement_name(si)
	var n_labels0: int = _bridge.label_list().size()
	# N1 select: a click on the name's text
	await _tap(_on_text(pick["box"]))
	await _ctx.wait(0.7)
	_check("N1 a click on a settlement name's text selects the name", _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	_check("N1b ... and does not start a New label (no hand-placed label made, no name prompt)",
		_bridge.label_list().size() == n_labels0 and _label_prompt() == "", _label_prompt())
	_check("N1c ... and does not select the pin", (_app.selection as Dictionary).is_empty(), str(_app.selection))
	await _shot("03_selected")
	# N2 form
	var le := _on_screen("AutoLabelText") as LineEdit
	if le == null:
		var any := _app.find_child("AutoLabelText", true, false) as LineEdit
		if any != null:
			await _reveal(any)
			le = _on_screen("AutoLabelText") as LineEdit
	_check("N2 its form (the text field) is on screen", le != null)
	# N3 rename
	if le != null:
		await _tap(DriveCtx.rect_of(le).get_center())
		if _vp.gui_get_focus_owner() == le:
			await _key(KEY_A, true)
			await _type(NEW_NAME)
			await _key(KEY_ENTER)
		_check("N3 typing renames the label", String(_bridge.auto_label_get(key).get("text", "")) == NEW_NAME,
			String(_bridge.auto_label_get(key).get("text", "")))
	await _ctx.wait(0.5)
	await _frames(6)
	_check("N3b ... the pin draws the new name", String(_drawn(key).get("text", "")) == NEW_NAME, str(_drawn(key)))
	_check("N3c ... and the settlement keeps its own name", _settlement_name(si) == orig and orig != "", "%s -> %s" % [orig, _settlement_name(si)])
	await _shot("04_renamed")
	# N4 move: on the phone a finger first pulls the sheet down to see the map (the rename left it at half, and the name can
	# sit under the tool chip there); the press on the selected name must then not raise it again mid-drag
	if _form == "phone":
		await _sheet_to("peek")
	var cam0: Vector2 = _app.viewport._camera.position
	var x0 := float(_bridge.auto_label_get(key).get("x", 0.0))
	var b := _drawn_box(key)
	_check("N4a the renamed name is drawn, clear of the controls over the map", b.size.x > 0.0 and _map_area().has_point(_on_text(b))
		and _free_at(_on_text(b), _chrome_rects()), "%s in %s" % [str(b), str(_map_area())])
	var at := _on_text(b)
	var onto := _other_drawn(key)
	var to: Vector2 = (onto["box"] as Rect2).get_center() if not onto.is_empty() else at + Vector2(70.0, 30.0)
	if not _map_area().grow(-20.0).has_point(to):
		to = at + Vector2(70.0, 30.0)
	_log("   dragging from %s onto %s (%s)" % [str(at), str(to), str(onto.get("text", "-"))])
	if _form == "phone":
		_log("   sheet before the drag: %s" % _app.phone_detent())
	# the drag, step by step, logging where the camera is after the press and each move (a pan names the step that made it)
	await _dn(at)
	var cams := [(_app.viewport._camera.position as Vector2) - cam0]
	var cur := at
	for st in 12:
		var nxt := at.lerp(to, float(st + 1) / 12.0)
		await _mv(nxt, cur)
		cur = nxt
		cams.append((_app.viewport._camera.position as Vector2) - cam0)
	await _up(to)
	await _frames(4)
	cams.append((_app.viewport._camera.position as Vector2) - cam0)
	await _frames(6)
	cams.append((_app.viewport._camera.position as Vector2) - cam0)
	_log("   camera offset after press, each move, release, settle: %s (sheet %s)" % [str(cams), _app.phone_detent() if _form == "phone" else "-"])
	var g: Dictionary = _bridge.auto_label_get(key)
	_check("N4 a drag on it moves it", absf(float(g.get("x", x0)) - x0) > 1.0, "%f -> %s" % [x0, str(g.get("x"))])
	_check("N4b ... and the map did not pan", (_app.viewport._camera.position as Vector2).distance_to(cam0) < 1.0,
		str((_app.viewport._camera.position as Vector2) - cam0))
	var b2 := _drawn_box(key)
	_check("N4c ... and the pin draws it where it was dropped, even on another name", b2.size.x > 0.0 and b2.get_center().distance_to(to) < 12.0,
		"%s, dropped at %s" % [str(b2), str(to)])
	await _shot("05_moved")
	# N5 size
	var s0 := float(_bridge.auto_label_get(key).get("size", 0.0))
	var h0 := _drawn_box(key).size.y
	var slider: HSlider = null
	for n in (_carto._label_edit_body as Node).find_children("*", "HSlider", true, false):
		slider = n as HSlider
	_check("N5a the form has a size slider", slider != null)
	if slider != null:
		await _sheet_to("half")
		await _reveal(slider)
		var r := DriveCtx.rect_of(slider)
		await _drag(r.position + Vector2(r.size.x * 0.3, r.size.y / 2.0), r.position + Vector2(r.size.x * 0.85, r.size.y / 2.0))
		_check("N5 dragging the size slider resizes it", absf(float(_bridge.auto_label_get(key).get("size", 0.0)) - s0) > 0.5,
			"%f -> %s" % [s0, str(_bridge.auto_label_get(key).get("size"))])
		await _frames(6)
		_check("N5b ... and the pin draws it bigger", _drawn_box(key).size.y > h0 * 1.5, "%.1f -> %.1f px" % [h0, _drawn_box(key).size.y])
	if _form == "phone":
		await _sheet_to("peek")
	await _shot("06_resized")
	var size1 := float(_bridge.auto_label_get(key).get("size", 0.0))
	var x1 := float(_bridge.auto_label_get(key).get("x", 0.0))
	# N6 hide, then show
	if _form == "phone":
		await _sheet_to("half")
	var hb := _on_screen("AutoLabelHide") as Button
	if hb == null and _app.find_child("AutoLabelHide", true, false) != null:
		await _reveal(_app.find_child("AutoLabelHide", true, false))
		hb = _on_screen("AutoLabelHide") as Button
	_check("N6a the form's Hide button is on screen", hb != null)
	if hb != null:
		await _tap(DriveCtx.rect_of(hb).get_center())
		await _ctx.wait(0.4)
		await _frames(6)
		_check("N6 Hide hides it", bool(_bridge.auto_label_get(key).get("hidden", false)))
		_check("N6b ... and the pin no longer draws it", _drawn_box(key).size.x == 0.0, str(_drawn(key)))
		await _shot("07_hidden")
		var sb := _on_screen("AutoLabelHide") as Button
		if sb == null and _app.find_child("AutoLabelHide", true, false) != null:
			await _reveal(_app.find_child("AutoLabelHide", true, false))
			sb = _on_screen("AutoLabelHide") as Button
		_check("N6c the form now offers Show", sb != null and sb.text.to_lower() == "show", "" if sb == null else sb.text)
		if sb != null:
			await _tap(DriveCtx.rect_of(sb).get_center())
			await _ctx.wait(0.4)
			await _frames(6)
		_check("N6d Show brings it back, drawn", not bool(_bridge.auto_label_get(key).get("hidden", true)) and _drawn_box(key).size.x > 0.0)
	if _form == "phone":
		await _sheet_to("peek")
	await _shot("08_shown")
	var path := await _save_project()
	var f := FileAccess.open(STATE_FILE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"key": key, "path": path, "x": x1, "size": size1, "i": si, "orig": orig}))
	f.close()


func _assert_edits(st: Dictionary, tag: String) -> void:
	var key := String(st["key"])
	var g: Dictionary = _bridge.auto_label_get(key)
	_check("%s the settlement's name row is there" % tag, not g.is_empty(), key)
	_check("%s ... still renamed" % tag, String(g.get("text", "")) == NEW_NAME, String(g.get("text", "")))
	_check("%s ... still where it was dragged" % tag, absf(float(g.get("x", -1.0)) - float(st["x"])) < 0.01, "%s vs %s" % [str(g.get("x")), str(st["x"])])
	_check("%s ... still its new size" % tag, absf(float(g.get("size", -1.0)) - float(st["size"])) < 0.01, "%s vs %s" % [str(g.get("size")), str(st["size"])])
	_check("%s ... and shown" % tag, not bool(g.get("hidden", true)))
	_check("%s ... and the pin draws it with the new name" % tag, String(_drawn(key).get("text", "")) == NEW_NAME, str(_drawn(key)))
	_check("%s ... and the settlement keeps its own name" % tag, _settlement_name(int(st["i"])) == String(st["orig"]),
		"%s vs %s" % [_settlement_name(int(st["i"])), String(st["orig"])])


func _read_state() -> Dictionary:
	var f := FileAccess.open(STATE_FILE, FileAccess.READ)
	_check("setup: the earlier phase left its state", f != null)
	if f == null:
		return {}
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	return st


func _reopen(st: Dictionary) -> void:
	await _boot(String(st["path"]).get_file().get_basename())
	await _wait_world()
	_ov = _app.viewport.overlay
	_check("R1 the saved world is open again", String(_app.current_project_path) == String(st["path"]), String(_app.current_project_path))
	await _reach_label_tool()
	await _ctx.wait(1.0)
	await _frames(10)



## Set-up, not under test (2026-12-09, phone 393 x 852): a reopened world opens at its own view, which can leave the edited
## name off the screen (seed 921267: its box began at x = -135) or under the sheet, so the tap that R2b makes would land on
## nothing. Pans the camera (`ViewportHost.move_view_to`, as a person would pan) so the name's drawn box centre sits in the
## middle of the reachable map. Never selects or edits; a box already in reach is left alone.
func _bring_into_reach(key: String) -> void:
	var bx := _drawn_box(key)
	var area := _map_area()
	if bx.size.x <= 0.0 or area.has_point(_on_text(bx)):
		return
	var rect: Rect2 = _ov._displayed_rect()
	var g: Dictionary = _ov._grid_point(_ov.get_global_transform_with_canvas().affine_inverse() * bx.get_center(), rect, rect)
	_log("   the edited name is out of reach at %s: moving the view to it" % str(bx))
	_app.viewport.move_view_to(float(g["gx"]), float(g["gy"]), (_app.viewport as Control).get_global_transform_with_canvas().affine_inverse() * area.get_center())
	await _ctx.wait(0.8)

func _reopen_leg() -> void:
	var st := _read_state()
	if st.is_empty():
		return
	await _reopen(st)
	await _shot("10_reopened")
	_assert_edits(st, "R2")
	var key := String(st["key"])
	await _bring_into_reach(key)
	var bx := _drawn_box(key)
	if bx.size.x > 0.0:
		await _tap(_on_text(bx))
		await _ctx.wait(0.7)
	_check("R2b a click on the edited name selects it again", _carto._auto_sel == key, "selected '%s'" % _carto._auto_sel)
	var tog: Control = null
	for n in (_carto as Node).find_children("*", "Label", true, false):
		if (n as Label).text == "collision culling" and (n as Label).is_visible_in_tree():
			for c in n.get_parent().get_children():
				if c is CheckBox:
					tog = c
	_check("R3a the Labels panel shows collision culling", tog != null)
	if tog != null:
		for i in 2:
			await _reveal(tog)
			await _tap(DriveCtx.rect_of(tog).get_center())
			await _ctx.wait(1.0)
			_check("R3b tap %d switches collision culling (a labelling pass runs)" % i, bool(_carto._label_cull) == (i == 1))
	if _form == "phone":
		await _sheet_to("peek")
	await _frames(10)
	await _shot("11_regenerated")
	_assert_edits(st, "R3")


func _plain_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	_check("setup: no hand-placed label and no edit before the save", _bridge.label_list().is_empty()
		and _bridge.auto_label_list().filter(func(e): return bool(e.get("edited", false))).is_empty())
	var path := await _save_project()
	var f := FileAccess.open(STATE_FILE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"path": path}))
	f.close()


## Controls on screen whose text holds `t` (the map's own names are drawn, not Controls; the Labels list and the card are).
func _controls_saying(t: String) -> int:
	return _entries(func(e): return str(e["text"]).contains(t)).size()


func _plainreopen_leg() -> void:
	var st := _read_state()
	if st.is_empty():
		return
	await _reopen(st)
	await _shot("20_plain_reopened")
	var need := _entries(func(e): return str(e["text"]).contains("need a generated world"))
	_check("P1 the reopened world's Labels panel does not say Labels need a generated world", need.is_empty(), str(need.slice(0, 1)))
	_check("P1b ... and the labelling pass ran on it", not _bridge.labels_generated_counts().is_empty())
	_check("P2 ... and the pins' names have label keys", _pin_names().filter(func(d): return d["key"] != "").size() > 0,
		"%d names" % _pin_names().size())
	# C: a hand-placed name, then the card on its text
	var at0 := _free_point()
	_check("C0a bare map to place a name on", at0 != Vector2.INF)
	if at0 == Vector2.INF:
		return
	await _tap(at0)
	await _ctx.wait(0.6)
	_check("C0b a click on bare ground asks for a New label name", _label_prompt() != "", _label_prompt())
	await _type(HAND_NAME)
	await _key(KEY_ENTER)
	await _ctx.wait(1.0)
	_bridge.label_select(-1)   # setup, as hand_labels_drive: the card is asked with nothing selected
	await _frames(8)
	var row := {}
	for lb: Dictionary in _ov._labels:
		if not bool(lb.get("generated", true)) and String(lb["text"]) == HAND_NAME:
			row = lb
	_check("C0 the hand-placed name is drawn", not row.is_empty() and not _ov._label_hidden(row))
	if row.is_empty():
		return
	if _form == "phone":
		await _sheet_to("peek")
	var box: Rect2 = _ov.get_global_transform_with_canvas() * _ov._label_local_box(row, _ov._displayed_rect())
	var at := _on_text(box)
	var g: Dictionary = _ov._grid_point(_ov.get_global_transform_with_canvas().affine_inverse() * at, _ov._displayed_rect(), _ov._interior_rect(_ov._displayed_rect()))
	_log("   hand name box %s, the engine's square answers %s there" % [str(box),
		str(_bridge.label_pick_all(float(g["gx"]), float(g["gy"]), _app.viewport.label_px_per_cell(), _app.viewport.zoom()))])
	var verb := "Rename “%s”" % HAND_NAME   # the card's label verb: on the desktop and tablet card and the phone's sheet alike
	var n0 := _controls_saying(verb)
	if _touch:
		await _dn(at)
		await _ctx.wait(1.0)
		await _up(at)
	else:
		for down in [true, false]:
			var m := InputEventMouseButton.new()
			m.button_index = MOUSE_BUTTON_RIGHT
			m.pressed = down
			m.position = at
			m.global_position = at
			m.button_mask = MOUSE_BUTTON_MASK_RIGHT if down else 0
			_vp.push_input(m)
			await _frames(3)
	await _ctx.wait(0.8)
	await _shot("21_card")
	var n1 := _controls_saying(verb)
	_check("C1 the card opened on the hand-placed name's text lists it", n1 > n0, "controls saying '%s': %d before, %d after" % [verb, n0, n1])
	await _key(KEY_ESCAPE)
	await _ctx.wait(0.4)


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


## A screen point on bare map, away from every drawn name and every control over the map (hand_labels_drive.gd's).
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
	for d in _pin_names():
		boxes.append((d["box"] as Rect2).grow(40.0))
	var best := Vector2.ZERO
	var best_room := -1.0
	for fx in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:
		for fy in [0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]:
			var p := area.position + area.size * Vector2(fx, fy)
			if not _free_at(p, chrome) or _ov.hits_at(xf.affine_inverse() * p).size() > 0:
				continue
			var room := 1e9
			for b: Rect2 in boxes:
				room = minf(room, b.get_center().distance_to(p) if not b.has_point(p) else -1.0)
			if room > best_room:
				best_room = room
				best = p
	return best if best_room > 0.0 else Vector2.INF


## Ruling IF leftover (`OUTSTANDING_WORK.md`, "Ruling IF leftovers", second half): a settlement renamed in the place editor,
## or added with the Settlement tool, has a pickable, editable name at once and keeps a Label-tool edit made before the
## rename. Phase "placeedit": a drawn name is moved with the Label tool (E0); the place editor (opened by
## `app.open_place_editor`, the call every opener makes) gets a new name typed into its name field with real keys and Enter
## (E1); the pin then draws the new name under a key that carries it (E2), still where the Label tool left it (E3); a click
## on it selects it (E4) and a drag moves it without panning (E5). Then the Settlement tool (armed by `app.arm_tool`, the
## tool strip's own call) drops a city on bare map with a real click (A1); its name is drawn with a key (A2), a click
## selects it (A3) and a drag moves it (A4). Mutant: `settlement_names_mutants.py` `civ_names_not_reread`.
func _placeedit_leg() -> void:
	await _boot("")
	await _new_world()
	_ov = _app.viewport.overlay
	await _reach_label_tool()
	if _form == "phone":
		await _ctx.wait(0.6)
	# a crowded map (the phone's most of all: region names overlap most pin names) is zoomed in with the map's own Zoom in
	# button, a real press, until a name has room to be pressed and dropped clear of the label pass's names
	if _form == "phone":
		await _zoom_in_button()
		await _zoom_in_button()
	var pick := _pick_clear()
	for _i in 4:
		if not pick.is_empty():
			break
		if _touch:
			await _pan_to_nearest_name()
			pick = _pick_clear()
		if pick.is_empty():
			await _zoom_in_button()
			pick = _pick_clear()
	_check("setup: a settlement name is drawn by its pin, clear of the label pass's names", not pick.is_empty())
	if pick.is_empty():
		return
	var key := String(pick["key"])
	var si := int(pick["i"])
	# E0 a Label-tool edit first: select the name, drag it
	await _tap(_on_text(pick["box"]))
	await _ctx.wait(0.7)
	if _form == "phone":
		await _sheet_to("peek")
	var at := _on_text(_drawn_box(key))
	await _drag(at, at + _clear_offset(key), 12)
	await _ctx.wait(0.4)
	var moved_x := float(_bridge.auto_label_get(key).get("x", 0.0))
	_check("E0 the Label tool moved the name before the rename", _bridge.auto_label_get(key).get("edited", false) == true, str(_bridge.auto_label_get(key)))
	await _shot("30_moved_before_rename")
	# E1 rename in the place editor: real keys into its name field
	_app.open_place_editor(si)
	await _ctx.wait(1.0)
	await _frames(6)
	var pe = _app.place_editor_window
	var le: LineEdit = pe._name_edit
	_check("E1a the place editor shows its name field", le != null and le.is_visible_in_tree())
	if le != null:
		await _reveal(le)
		await _tap(DriveCtx.rect_of(le).get_center())
		if _vp.gui_get_focus_owner() != le:
			le.grab_focus()   # the editor window has its own viewport on some forms; the keys then go there
		var tvp: Viewport = le.get_viewport()
		for down in [true, false]:
			var k := InputEventKey.new()
			k.pressed = down
			k.keycode = KEY_A
			k.physical_keycode = KEY_A
			k.ctrl_pressed = true
			tvp.push_input(k)
		await _frames(2)
		for ch in PE_NAME:
			for down in [true, false]:
				var k := InputEventKey.new()
				k.pressed = down
				k.unicode = ch.unicode_at(0)
				k.keycode = OS.find_keycode_from_string(ch.to_upper())
				k.physical_keycode = k.keycode
				tvp.push_input(k)
			await _frames(1)
		for down in [true, false]:
			var k := InputEventKey.new()
			k.pressed = down
			k.keycode = KEY_ENTER
			k.physical_keycode = KEY_ENTER
			tvp.push_input(k)
		await _frames(6)
	await _shot("31_place_editor_renamed")
	_check("E1 the place editor renamed the settlement", _settlement_name(si) == PE_NAME, _settlement_name(si))
	pe.hide()
	await _ctx.wait(0.6)
	await _frames(10)
	if _app.armed_tool != "label":
		await _reach_label_tool()
	if _form == "phone":
		await _sheet_to("peek")
	var row := {}
	for d in _pin_names():
		if int(d["i"]) == si:
			row = d
	_check("E2 the pin draws the new name, with a name row (pickable)", String(row.get("text", "")) == PE_NAME and String(row.get("key", "")).contains("|" + PE_NAME + "|"), str(row))
	var nkey := String(row.get("key", ""))
	_check("E2b ... and CARTO's form holds no key the rename retired (it would edit nothing)", _carto._auto_sel != key, _carto._auto_sel)
	_check("E3 ... and the Label tool's move survived the rename", nkey != "" and absf(float(_bridge.auto_label_get(nkey).get("x", -1.0)) - moved_x) < 0.01,
		"%s vs %f" % [str(_bridge.auto_label_get(nkey).get("x")), moved_x])
	await _shot("32_renamed_on_map")
	if nkey != "":
		await _pick_move(nkey, "E4", "E5", "33")
	# A: add a settlement with the Settlement tool, then pick and move its name
	var n0: int = _bridge.settlements().size()
	var civ = null
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CivilizationWorkspace":
			civ = w
	civ._settlement_kind = "city"   # a city's name is drawn at the opening zoom; a hamlet is a dot there
	_app.arm_tool("settlement")
	await _ctx.wait(0.4)
	var fp := _free_land_point()
	for _z in 2:
		if fp != Vector2.INF:
			break
		await _zoom_in_button()
		fp = _free_land_point()
	_check("A0 a bare land point to drop on", fp != Vector2.INF)
	if fp == Vector2.INF:
		return
	await _tap(fp)
	await _ctx.wait(1.5)
	await _frames(10)
	_check("A1 a click with the Settlement tool added a settlement", _bridge.settlements().size() == n0 + 1, "%d -> %d" % [n0, _bridge.settlements().size()])
	var ni: int = _bridge.settlements().size() - 1
	var nname := _settlement_name(ni)
	await _shot("34a_dropped")
	if _form == "phone":
		# the phone opens the new place's inspector over the whole map; a finger closes it with its own Close button
		var cl := await _wait_entry(func(e): return e["class"].contains("Button") and str(e["tooltip"]) == "Close" and e["rect"][1] < 120.0, 5.0)
		_check("A1c phone: the new place's sheet offers Close", not cl.is_empty())
		if not cl.is_empty():
			await _tap(_centre(cl))
			await _ctx.wait(0.8)
	_app.arm_tool("label")   # the strip's own call; the strip itself was driven by `_reach_label_tool` above
	await _ctx.wait(0.4)
	_check("A1b the Label tool is armed again", _app.armed_tool == "label", _app.armed_tool)
	if _form == "phone":
		await _sheet_to("peek")
	await _frames(10)
	var arow := {}
	for d in _pin_names():
		if int(d["i"]) == ni:
			arow = d
	_check("A2 the new settlement's name is drawn with a name row (pickable)", nname != "" and String(arow.get("text", "")) == nname
		and String(arow.get("key", "")).contains("|" + nname + "|"), "%s: %s" % [nname, str(arow)])
	await _shot("34_added")
	if String(arow.get("key", "")) != "":
		await _pick_move(String(arow["key"]), "A3", "A4", "35")


## The screen boxes of the names the label pass draws now (hidden and live-culled rows left out). A press there is
## theirs before a pin name's (`MapOverlay.generated_label_key_at`), so the placeedit leg keeps its names clear of them.
func _pass_boxes() -> Array:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var out: Array = []
	for lb: Dictionary in _ov._labels:
		if String(lb.get("text", "")) != "" and not _ov._label_hidden(lb) and not bool(lb.get(_ov.LIVE_CULL_KEY, false)):
			out.append(xf * _ov._label_local_box(lb, rect))
	return out


## `_pick_drawn`'s choice among the names whose box, with a fingertip's slack (16 px), meets no name the label pass draws,
## or {}.
func _pick_clear() -> Dictionary:
	var area := _map_area()
	var chrome := _chrome_rects()
	var boxes := _pass_boxes()
	var best := {}
	var best_d := -1.0
	var names := _pin_names()
	for d in names:
		var bx: Rect2 = d["box"]
		if d["key"] == "" or not area.encloses(bx.grow(16.0)) or not _free_at(_on_text(bx), chrome) or bx.size.x < 20.0:
			continue
		var clear := true
		for b: Rect2 in boxes:
			if b.intersects(bx.grow(16.0)):
				clear = false
		if not clear:
			continue
		var room := 1e9
		for o in names:
			if o != d:
				room = minf(room, bx.get_center().distance_to((o["box"] as Rect2).get_center()))
		if room > best_d:
			best_d = room
			best = d
	_log("   placeedit pick: %s (of %d names, %d label-pass boxes)" % [str(best), names.size(), boxes.size()])
	return best


## A drag offset that drops name `key`'s drawn box where no label-pass name and no other pin name is, inside the reachable
## map and clear of chrome (so the dropped name is still drawn and still answers a press), or a fixed one when none is.
func _clear_offset(key: String) -> Vector2:
	var bx := _drawn_box(key)
	var area := _map_area()
	var chrome := _chrome_rects()
	var others: Array = _pass_boxes()
	for d in _pin_names():
		if d["key"] != key:
			others.append(d["box"])
	for off in [Vector2(60, 25), Vector2(-60, 25), Vector2(60, -25), Vector2(-60, -25), Vector2(0, 45), Vector2(0, -45),
			Vector2(90, 0), Vector2(-90, 0), Vector2(40, 60), Vector2(-40, -60)]:
		var nb := Rect2(bx.position + off, bx.size).grow(16.0)
		if not area.encloses(nb) or not _free_at(_on_text(Rect2(bx.position + off, bx.size)), chrome):
			continue
		var clear := true
		for o: Rect2 in others:
			if o.intersects(nb):
				clear = false
		if clear:
			return off
	_log("   no clear drop for %s; using (60, 25)" % key)
	return Vector2(60, 25)


## A screen point on dry land in the reachable map, clear of chrome, at least 50 px from every drawn pin name and 30 px
## from every label-pass name (so the drop
## makes a new place rather than selecting one, and its name has room), or `Vector2.INF`. Land is read from the engine
## (`sample_cell`'s `water` is "land"), only to choose where the click goes.
func _free_land_point() -> Vector2:
	var rect: Rect2 = _ov._displayed_rect()
	var xf: Transform2D = _ov.get_global_transform_with_canvas()
	var area := _map_area().intersection(xf * _ov._interior_rect(rect))
	if _form == "phone":
		# with the Settlement tool armed the phone's sheet is down and the map runs on under the tool strip and the tab
		# bar (measured: a drop at y 950 of 975 put the new name under the tab bar); keep to the open map above them
		area.size.y = minf(area.size.y, _vp.get_visible_rect().size.y * 0.65 - area.position.y)
	var chrome := _chrome_rects()
	var names := _pin_names()
	for fy in [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8]:
		for fx in [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8, 0.1, 0.9]:
			var p := area.position + area.size * Vector2(fx, fy)
			if not _free_at(p, chrome) or _on_mark(p):
				continue
			var far := true
			for d in names:
				if (d["box"] as Rect2).grow(50.0).has_point(p):
					far = false
			var g: Dictionary = _ov._grid_point(xf.affine_inverse() * p, rect, _ov._interior_rect(rect))
			for b: Rect2 in _pass_boxes():
				if b.grow(30.0).has_point(p):
					far = false
			if far and _ov.hits_at(xf.affine_inverse() * p).size() > 0:
				far = false   # a pin or icon there: the drop would land on it, and the new name crowd it
			if far and bool(g["valid"]) and String(_bridge.sample_cell(int(g["gx"]), int(g["gy"])).get("water", "")) == "land":
				return p
	return Vector2.INF


## One press of the map's Zoom in button (`ViewportHost`'s nav pad), then the redraw.
func _zoom_in_button() -> void:
	var zb := await _wait_entry(func(e): return e["class"].contains("Button") and str(e["tooltip"]).begins_with("Zoom in"), 5.0)
	if not zb.is_empty():
		await _tap(_centre(zb))
		await _ctx.wait(0.8)
	await _frames(10)


## Selects drawn name `key` with a click on its text and drags it: `sel` the selection check, `mv` the move check.
func _pick_move(key: String, sel: String, mv: String, shot: String) -> void:
	var b := _drawn_box(key)
	if b.size.x > 0.0 and not (_map_area().encloses(b.grow(16.0)) and _free_at(_on_text(b), _chrome_rects())):
		# under a control over the map (the phone's scale bar, the zoom rail): a finger on bare map pans it to the middle
		var from := _free_point()
		if from != Vector2.INF:
			await _drag(from, from + (_map_area().get_center() - b.get_center()), 12)
			await _ctx.wait(0.8)
			await _frames(6)
		b = _drawn_box(key)
	await _tap(_on_text(b))
	await _ctx.wait(0.7)
	_check("%s a click on the name selects it" % sel, _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	if _form == "phone":
		await _sheet_to("peek")
	b = _drawn_box(key)
	var at := _on_text(b)
	var to := at + _clear_offset(key)
	var x0 := float(_bridge.auto_label_get(key).get("x", 0.0))
	var cam0: Vector2 = _app.viewport._camera.position
	await _drag(at, to, 12)
	await _ctx.wait(0.4)
	await _frames(6)
	_check("%s a drag moves it" % mv, absf(float(_bridge.auto_label_get(key).get("x", x0)) - x0) > 0.5, "%f -> %s" % [x0, str(_bridge.auto_label_get(key).get("x"))])
	_check("%s ... the map did not pan, and the pin draws it where it was dropped" % mv, (_app.viewport._camera.position as Vector2).distance_to(cam0) < 1.0
		and _drawn_box(key).get_center().distance_to(to) < 14.0, "%s dropped at %s" % [str(_drawn_box(key)), str(to)])
	await _shot("%s_picked_moved" % shot)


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
	var phase := OS.get_environment("SN_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	match phase:
		"reopen": await _reopen_leg()
		"plain": await _plain_leg()
		"plainreopen": await _plainreopen_leg()
		"placeedit": await _placeedit_leg()
		_: await _edit_leg()
	_log("settlement names drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
