extends RefCounted
## Ruling IN item 4 (owner, 2026-11-30; the Ruling IF leftover): a town plan's title ("THE TOWN OF ...") on the map is
## selected, moved, resized, hidden and kept with the Label tool like the settlement's name it is, through the same name row
## (`settlement_name_rows`). Real input only, the owner's route (New World with its defaults, CARTO, the Label tool); the
## zoom to the town is setup (the map's own zoom steps), not what is measured. One phase per launch:
##   phase "edit"   (TT_PHASE unset): a click on the title's text selects the NAME and not the pin (T1), a drag moves it where
##                   it is dropped without panning the map (T2), the size slider resizes it (T3), Hide removes it and Show brings
##                   it back (T4); File > Save project (T5).
##   phase "reopen" (same --root): the saved world opens again; zoomed to the same town the title is where it was dropped, at
##                   its size (R1), and a click on it selects it again (R2).
## Every check is an ok/FAIL line against a literal; the launcher exits 1 on a FAIL. A positive control backs each pixel test
## (the title's cream ink, `UrbanLayoutLook.TITLE_FILL`, counted in the frame under the box). Frames: `$TT_SHOTS/<form>_<step>.png`.
## Mutants: `cartalith-native/tools/town_title_mutants.py`.
## Run: python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/town_title_drive.gd
##        --dll DLL --out DIR --root C:/cw/<root> --timeout 900   (env TT_SHOTS, TT_PHASE)
##        Add --fresh on the first phase (a clean scratch worlds list; a phone list of earlier saves hides "+ NEW WORLD").

const STATE_FILE := "user://tt_drive_state.json"   ## what one phase did, for the next (user:// is the scratch APPDATA)
const LOOK := "res://shell/urban_layout_look.gd"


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


## `ctx.log`, and the same line appended to `$TT_SHOTS/<form>_log.txt` at once: a run the launcher kills at its timeout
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
			await _drag(c, c + Vector2(-90.0 * DccTheme.phone_scale(), 0.0), 6)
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


## Ruling JY item 3 (2026-12-12; the tablet's T0b, `OUTSTANDING_WORK.md` item (e)): the title sits at the top-left of the town's
## box, which a town centred on the screen can put a few pixels above the reachable map, under the app bar. The tablet and the
## desktop draw it where they always did (their frames are unchanged), so what moves is the map, as a person would: a drag on
## empty map (the Label tool pans) brings the title's text into the reachable map and clear of the controls. Does nothing
## when it is already there (the phone, whose title is now fitted to the screen), and at most two drags.
func _bring_title_into_reach(i: int) -> void:
	for _n in 2:
		var box := _title_box(i)
		var at := _on_text(box)
		var area := _map_area()
		if box.size.x <= 0.0 or (area.has_point(at) and _free_at(at, _chrome_rects())):
			return
		var want := Vector2(clampf(at.x, area.position.x + 40.0, area.end.x - 40.0), area.position.y + area.size.y * 0.3)
		var from := area.get_center() + Vector2(0.0, area.size.y * 0.3)
		await _drag(from, from + (want - at), 12)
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



## One press of the map's Zoom in button (`ViewportHost`'s nav pad), then the redraw.
func _zoom_in_button() -> void:
	var zb := await _wait_entry(func(e): return e["class"].contains("Button") and str(e["tooltip"]).begins_with("Zoom in"), 5.0)
	if not zb.is_empty():
		await _tap(_centre(zb))
		await _ctx.wait(0.8)


# ---- the town title ----------------------------------------------------------------------------------------------------

## The settlements the drive tries, the most populous first, only those with a name row. A town's title is drawn once the
## town's box is `TITLE_MIN_BOX_PX` wide on screen, which a small town never reaches before the map's zoom ceiling (measured: a
## 400 px plan at x160), so the drive asks the biggest and goes on to the next when one draws none.
func _town_candidates() -> Array:
	var ss: Array = _bridge.settlements()
	var idx: Array = []
	for i in ss.size():
		if not _ov._pin_name_row(_ov._settlements[i]).is_empty():
			idx.append(i)
	idx.sort_custom(func(a, b): return int((ss[a] as Dictionary).get("population", 0)) > int((ss[b] as Dictionary).get("population", 0)))
	return idx.slice(0, 6)


## The title's drawn box in screen px for settlement `i` (the draw's own function, `map_title_place`), or `Rect2()` when the
## town draws none (not zoomed in enough, no layout yet, hidden).
func _title_box(i: int) -> Rect2:
	var layout = _ov._urban_layouts.get(i)
	if layout == null or not _ov._urban_draw_list.has(i):
		return Rect2()
	var rect: Rect2 = _ov._displayed_rect()
	var s: Dictionary = _ov._settlements[i]
	var t: Dictionary = _ov._town_title_layout(s, layout)
	if not bool(t["titled"]):
		return Rect2()
	var place: Dictionary = load(LOOK).map_title_place(t["layout"], _ov._urban_to_screen(s, layout, rect))
	if place.is_empty():
		return Rect2()
	return (_ov.get_global_transform_with_canvas() as Transform2D) * (place["rect"] as Rect2)


## Settlement `i`'s name row (`settlement_name_rows`), or {}.
func _row(i: int) -> Dictionary:
	return _ov._pin_name_row(_ov._settlements[i])


## Cream-ink pixels (the title's fill) in the frame under `box`; the stroke is dark, so this counts the lettering.
func _ink(img: Image, box: Rect2) -> int:
	var fill: Color = load(LOOK).TITLE_FILL
	var n := 0
	var r := box.intersection(Rect2(Vector2.ZERO, Vector2(img.get_size())))
	for y in range(int(r.position.y), int(r.end.y)):
		for x in range(int(r.position.x), int(r.end.x)):
			var c := img.get_pixel(x, y)
			if absf(c.r - fill.r) < 0.05 and absf(c.g - fill.g) < 0.05 and absf(c.b - fill.b) < 0.05:
				n += 1
	return n


## A frame of the whole screen, saved as `<form>_<name>.png` and returned.
func _grab(name: String) -> Image:
	await _frames(4)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])
	return img


## Centres settlement `i` and zooms the map in until its plan draws a title (setup: the map's own zoom steps, one press of
## the Zoom in button first), or false. Waits for the town's layout to arrive from the engine.
func _zoom_to_town(i: int) -> bool:
	var s: Dictionary = _ov._settlements[i]
	_app.viewport.reset_view()
	await _frames(6)
	_app.viewport.move_view_to(float(s["x"]), float(s["y"]))
	await _frames(4)
	await _zoom_in_button()
	for _n in 40:
		if _title_box(i).size.x > 0.0:
			break
		var z0: float = _app.viewport.zoom()
		_app.viewport.zoom_step(1.35)
		if is_equal_approx(float(_app.viewport.zoom()), z0):
			break   # the zoom ceiling: this town draws no title
		await _ctx.wait(0.6)
		await _frames(4)
	await _ctx.wait(1.5)
	await _frames(10)
	_app.viewport.move_view_to(float(s["x"]), float(s["y"]))
	await _frames(10)
	var lay = _ov._urban_layouts.get(i)
	var wpx := -1.0
	if lay != null:
		var xs: Callable = _ov._urban_to_screen(s, lay, _ov._displayed_rect())
		var bx: Rect2 = load(LOOK)._town_box(lay)
		wpx = absf((xs.call(bx.end) as Vector2).x - (xs.call(bx.position) as Vector2).x)
	_log("   zoom_to_town %d: layout %s, in draw list %s, alpha %s, town box width ~%.0f px (title needs 480), zoom %s" % [i, str(lay != null),
		str(_ov._urban_draw_list.has(i)), str(_ov._urban_layout_alpha(_ov._displayed_rect())), wpx, str(_app.viewport.zoom())])
	return _title_box(i).size.x > 0.0


## Past the welcome card (desktop, tablet) or the worlds list (phone, whose New World dialog is cancelled) onto the bare map.
func _boot_to_map() -> void:
	if _form == "phone":
		var nw := await _wait_entry(_text_is("+ NEW WORLD"))
		_check("boot: the worlds list shows + NEW WORLD", not nw.is_empty())
		await _tap(_centre(nw))
		var cancel := await _wait_entry(_text_is("CANCEL"), 10.0)
		if not cancel.is_empty():
			await _tap(_centre(cancel))
	else:
		var cont := await _wait_entry(_text_is("Continue without a world"))
		_check("boot: the welcome card shows Continue without a world", not cont.is_empty())
		await _tap(_centre(cont))
	await _ctx.wait(1.0)


## A 100 km world (40 km on the 450 px phone window; setup, through the engine's own generate, as `vault_toolbar_drive.gd` does): a town's title is drawn once its
## box is 480 px wide, and the map's zoom ceiling is `width_km / 5` (x64 at least), so only a narrow world's towns reach it
## (on the 2048-class default, 800 km, a capital's plan is about 190 px wide at the ceiling: measured, no title ever draws).
func _generate_small() -> void:
	## 40 km on the 450 px phone window: its whole screen is not much wider than the title's 480 px gate, so a town must fill it.
	var wkm := 40.0 if _vp.get_visible_rect().size.x < 700.0 else 100.0
	_bridge.generate({"seed": 483920, "width_km": wkm, "grid_w": 256, "grid_h": 164, "archetype": "", "villages": true, "sea_level": 0.45})
	await _wait_world()
	_check("setup: a %d km world exists" % int(wkm), _bridge.has_world and _bridge.grid_size().x == 256, str(_bridge.grid_size()))


func _edit_leg() -> void:
	await _boot_to_map()
	await _generate_small()
	_ov = _app.viewport.overlay
	var cands := _town_candidates()
	_check("setup: settlements with a name row exist", not cands.is_empty())
	var i := -1
	var up := false
	for c in cands:
		i = int(c)
		up = await _zoom_to_town(i)
		_log("   candidate %d '%s': title drawn %s at zoom %s" % [i, _settlement_name(i), str(up), str(_app.viewport.zoom())])
		if up:
			break
	var orig := _settlement_name(i) if i >= 0 else ""
	_check("setup: zoomed in on %s until its town plan draws a title" % orig, up, "zoom %s" % str(_app.viewport.zoom()))
	if not up:
		await _shot("99_no_title")
		return
	await _reach_label_tool()
	await _frames(10)
	if _form == "phone":
		await _sheet_to("peek")
	var key := String(_row(i).get("key", ""))
	if _form != "phone":   # the phone's title is fitted to the screen (T0c); a pan there would hide a title that is not
		await _bring_title_into_reach(i)
	var box := _title_box(i)
	_log("   town %d '%s', key '%s', title box %s, map area %s" % [i, orig, key, str(box), str(_map_area())])
	var img0: Image = await _grab("01_title")
	var ink0 := _ink(img0, box)
	_check("T0 the title is drawn (cream lettering under its box)", ink0 > 40, "%d px" % ink0)
	_check("T0b ... its text is in the reachable map, clear of the controls", _map_area().has_point(_on_text(box)) and _free_at(_on_text(box), _chrome_rects()),
		"%s in %s" % [str(box), str(_map_area())])
	if _form == "phone":
		# Ruling JY item 3: T0b reads one point a quarter in, which a title 512 px wide on a 393 px screen can still satisfy
		# once the map is panned (the 2026-12-12 mutants survived it), so the whole box must lie inside the screen's width,
		# less `UrbanLayoutLook.TITLE_VIEW_MARGIN_PX` (12) each side less one px of rounding (a title that merely slid into the
		# screen with no wrap measured 3..381 on 393 and passed a bare 0..393 test).
		var vw := _vp.get_visible_rect().size.x
		var m: float = load(LOOK).TITLE_VIEW_MARGIN_PX - 1.0
		_check("T0c ... and the whole title lies inside the phone's screen width, margins kept", box.position.x >= m and box.end.x <= vw - m, "%s on a %d px screen" % [str(box), int(vw)])
	var n_labels0: int = _bridge.label_list().size()
	# T1: a click on the title's text selects the name
	await _tap(_on_text(box))
	await _ctx.wait(0.7)
	# T1c (2026-12-13): on the desktop that click opens the Labels category, the CARTO dock grows 2 px and the map narrows
	# 950 -> 948; at x64 the map then slid 108 px left under the pointer (the camera was not re-solved on a resize), so T2's
	# drag pressed on chrome instead of the title. The title must stay where it was clicked, within 3 px
	# (`ViewportHost._keep_view_centre_on_resize` keeps the map's centre; the dock's 2 px and the 0.2 % re-fit move a point
	# 412 px off centre by about 1.2 px; the fault moved it 108).
	# Not the phone: its selecting tap raises the sheet and may re-centre the map on purpose (`_reveal_label_form`).
	var box_t1 := _title_box(i)
	if _form != "phone":
		_check("T1c ... and the click leaves the title where it was (the map does not slide)", box_t1.size.x > 0.0
			and box_t1.position.distance_to(box.position) <= 3.0, "%s -> %s" % [str(box.position), str(box_t1.position)])
	_check("T1 a click on the title selects the settlement's name", _carto._auto_sel == key, "selected '%s', wanted '%s'" % [_carto._auto_sel, key])
	_check("T1b ... and starts no New label, and does not select the pin", _bridge.label_list().size() == n_labels0 and _label_prompt() == ""
		and (_app.selection as Dictionary).is_empty(), "%s %s" % [_label_prompt(), str(_app.selection)])
	await _shot("02_selected")
	# T2: a drag moves it; it is drawn centred where it was dropped, and the map does not pan
	if _form == "phone":
		await _sheet_to("peek")
	box = _title_box(i)
	var at := _on_text(box)
	var to := at + Vector2(-box.size.x * 0.4, box.size.y * 2.2)
	if not _map_area().grow(-30.0).has_point(to):
		to = at + Vector2(box.size.x * 0.4, box.size.y * 2.2)
	var x0 := float(_bridge.auto_label_get(key).get("x", 0.0))
	var cam0: Vector2 = _app.viewport._camera.position
	await _drag(at, to, 12)
	await _ctx.wait(0.4)
	await _frames(6)
	var g: Dictionary = _bridge.auto_label_get(key)
	_check("T2 a drag on the title moves the name", absf(float(g.get("x", x0)) - x0) > 1e-3, "%f -> %s" % [x0, str(g.get("x"))])
	_check("T2b ... the map did not pan", (_app.viewport._camera.position as Vector2).distance_to(cam0) < 1.0,
		str((_app.viewport._camera.position as Vector2) - cam0))
	var b2 := _title_box(i)
	_check("T2c ... and the title is drawn centred where it was dropped", b2.size.x > 0.0 and b2.get_center().distance_to(to) < 14.0,
		"%s, dropped at %s" % [str(b2), str(to)])
	var img1: Image = await _grab("03_moved")
	_check("T2d ... with its lettering on screen there, and little left at the old place", _ink(img1, b2) > 40 and _ink(img1, box) < _ink(img1, b2) * 0.3,
		"%d at the new box, %d at the old" % [_ink(img1, b2), _ink(img1, box)])
	# T3: the size slider
	var s0 := float(_bridge.auto_label_get(key).get("size", 0.0))
	var h0 := b2.size.y
	var slider: HSlider = null
	for n in (_carto._label_edit_body as Node).find_children("*", "HSlider", true, false):
		slider = n as HSlider
	_check("T3a the form has a size slider", slider != null)
	if slider != null:
		await _sheet_to("half")
		await _reveal(slider)
		var r := DriveCtx.rect_of(slider)
		await _drag(r.position + Vector2(r.size.x * 0.3, r.size.y / 2.0), r.position + Vector2(r.size.x * 0.85, r.size.y / 2.0))
		var s1 := float(_bridge.auto_label_get(key).get("size", 0.0))
		_check("T3 dragging the size slider resizes the name", absf(s1 - s0) > 0.5, "%f -> %f" % [s0, s1])
		await _frames(6)
		var h1 := _title_box(i).size.y
		_check("T3b ... and the title is drawn at that size (its height follows the slider, not the town's width)",
			h1 > 0.0 and ((s1 > s0 and h1 > h0 * 1.15) or (s1 < s0 and h1 < h0 * 0.87)), "%f -> %f px high; slider %f -> %f" % [h0, h1, s0, s1])
	if _form == "phone":
		await _sheet_to("peek")
	await _shot("04_resized")
	var size1 := float(_bridge.auto_label_get(key).get("size", 0.0))
	var x1 := float(_bridge.auto_label_get(key).get("x", 0.0))
	var y1 := float(_bridge.auto_label_get(key).get("y", 0.0))
	# T4: hide, then show
	if _form == "phone":
		await _sheet_to("half")
	var hb := _on_screen("AutoLabelHide") as Button
	if hb == null and _app.find_child("AutoLabelHide", true, false) != null:
		await _reveal(_app.find_child("AutoLabelHide", true, false))
		hb = _on_screen("AutoLabelHide") as Button
	_check("T4a the form's Hide button is on screen", hb != null)
	var lit := _title_box(i)
	if hb != null:
		await _tap(DriveCtx.rect_of(hb).get_center())
		await _ctx.wait(0.4)
		await _frames(6)
		_check("T4 Hide hides the name, and the town draws no title", bool(_bridge.auto_label_get(key).get("hidden", false)) and _title_box(i).size.x == 0.0)
		if _form == "phone":
			await _sheet_to("peek")
		var img2: Image = await _grab("05_hidden")
		_check("T4b ... no lettering where it stood", _ink(img2, lit) < 10, "%d px" % _ink(img2, lit))
		if _form == "phone":
			await _sheet_to("half")
		var sb := _on_screen("AutoLabelHide") as Button
		if sb == null and _app.find_child("AutoLabelHide", true, false) != null:
			await _reveal(_app.find_child("AutoLabelHide", true, false))
			sb = _on_screen("AutoLabelHide") as Button
		_check("T4c the form now offers Show", sb != null and sb.text.to_lower() == "show", "" if sb == null else sb.text)
		if sb != null:
			await _tap(DriveCtx.rect_of(sb).get_center())
			await _ctx.wait(0.4)
			await _frames(6)
		_check("T4d Show brings the title back, where it was", _title_box(i).size.x > 0.0 and _title_box(i).position.distance_to(lit.position) < 2.0,
			"%s vs %s" % [str(_title_box(i)), str(lit)])
	if _form == "phone":
		await _sheet_to("peek")
	await _shot("06_shown")
	var path := await _save_project()
	var f := FileAccess.open(STATE_FILE, FileAccess.WRITE)
	f.store_string(JSON.stringify({"key": key, "path": path, "x": x1, "y": y1, "size": size1, "i": i, "orig": orig}))
	f.close()


func _read_state() -> Dictionary:
	var f := FileAccess.open(STATE_FILE, FileAccess.READ)
	_check("setup: the earlier phase left its state", f != null)
	if f == null:
		return {}
	var st: Dictionary = JSON.parse_string(f.get_as_text())
	f.close()
	return st


func _reopen_leg() -> void:
	var st := _read_state()
	if st.is_empty():
		return
	await _boot(String(st["path"]).get_file().get_basename())
	await _wait_world()
	_ov = _app.viewport.overlay
	_check("R0 the saved world is open again", String(_app.current_project_path) == String(st["path"]), String(_app.current_project_path))
	var i := int(st["i"])
	var key := String(st["key"])
	var g: Dictionary = _bridge.auto_label_get(key)
	_check("R1a the name's row survived the save with its edits", not g.is_empty() and absf(float(g.get("x", -1.0)) - float(st["x"])) < 0.01
		and absf(float(g.get("y", -1.0)) - float(st["y"])) < 0.01 and absf(float(g.get("size", -1.0)) - float(st["size"])) < 0.01, str(g))
	var up := await _zoom_to_town(i)
	_check("R1 zoomed in on the town, its plan draws a title", up)
	if not up:
		return
	await _reach_label_tool()
	await _frames(10)
	if _form == "phone":
		await _sheet_to("peek")
	var box := _title_box(i)
	var want: Vector2 = (_ov.get_global_transform_with_canvas() as Transform2D) * _ov._point_to_screen(Vector2(float(st["x"]), float(st["y"])), _ov._displayed_rect())
	_check("R2 the title is drawn centred where it was dropped, after reopening", box.size.x > 0.0 and box.get_center().distance_to(want) < 3.0,
		"%s, wanted centre %s" % [str(box), str(want)])
	var img: Image = await _grab("10_reopened")
	_check("R2b ... with its lettering on screen", _ink(img, box) > 40, "%d px" % _ink(img, box))
	if _map_area().has_point(_on_text(box)) and _free_at(_on_text(box), _chrome_rects()):
		await _tap(_on_text(box))
		await _ctx.wait(0.7)
		_check("R3 a click on the reopened title selects the name", _carto._auto_sel == key, "selected '%s'" % _carto._auto_sel)
	else:
		_check("R3 the reopened title's text is in the reachable map", false, "%s in %s" % [str(box), str(_map_area())])



func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("TT_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	for w in _app._workspaces:
		if (w as Object).get_script().get_global_name() == "CartographyWorkspace":
			_carto = w
	var phase := OS.get_environment("TT_PHASE")
	_log("form %s canvas %s touch=%s phase=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch), phase])
	match phase:
		"reopen": await _reopen_leg()
		_: await _edit_leg()
	_log("town title drive (%s, %s): %d checks, %d failure(s)" % [_form, phase if phase != "" else "edit", _checks, _fails])
