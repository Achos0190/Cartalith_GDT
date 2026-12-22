extends Node
## Ruling LC item 28, bug 1: with the Timeline's *Exist only* on and a year of a collapse picked, a press on a town must
## act on THAT town. The map used to be handed a shortened settlement list and its positions were then used on the full one.
##
##   godot --path <project copy> res://_existonly_probe.tscn -- --vp 1600x900                                  desktop
##   godot --path <project copy> res://_existonly_probe.tscn -- --vp 1280x800 --force-touch                    tablet
##   godot --path <project copy> res://_existonly_probe.tscn -- --vp 1080x2340 --density 2.8125 --force-touch  phone
##   (`--shots <dir>` saves the filtered map)
##
## Windowed: the shell must be laid out and the town layer drawn. Input is pushed through the SubViewport that hosts the
## shell, a mouse press on the desktop and an emulated-touch press on the touch forms, so it takes the user's own path.
## The truth each leg is judged against is the `tid` of the row the overlay DREW under the pointer; ids handed on are
## looked up in `bridge.settlements()`, the engine's list. Prints `EXO ok|FAIL <what>` and `EXO RESULT`; exit 0 held,
## 1 a check failed, 2 could not run, 3 watchdog. The world is deleted from and edited, never saved.

const SEED := 1200       ## the block C verifier's world: 237 places, of which year 50 of the collapse below keeps under half
const ZOOM := 5.0        ## camera zoom of the presses, over the fit view: hamlets are full pins there (`VILLAGE_ADDON_LOD`, 2.4)
const PINS := 25         ## presses per form, the verifier's count

var app: Node
var ov: Control
var ws: Node
var _vp: SubViewport
var _touch := false
var _shots := ""
var _slipped := {}   ## tids whose place in a shortened list would not be their place in the engine's
var _n := 0
var _bad := 0


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_n += 1
	_bad += int(not cond)
	print("EXO %s %s%s" % ["ok  " if cond else "FAIL", what, "  -- " + detail if detail != "" else ""])


func _frames(k: int) -> void:
	for _i in k:
		await get_tree().process_frame


func _abort(why: String) -> void:
	print("EXO ABORT %s" % why)
	get_tree().quit(2)


## A press and release at `p` (the SubViewport's space).
func _press(p: Vector2, button := MOUSE_BUTTON_LEFT, finger := false) -> void:
	var mv := InputEventMouseMotion.new()
	mv.position = p
	mv.global_position = p
	if finger:
		mv.device = InputEvent.DEVICE_ID_EMULATION
	_vp.push_input(mv, true)
	await _frames(1)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = button
		ev.pressed = down
		ev.position = p
		ev.global_position = p
		if finger:
			ev.device = InputEvent.DEVICE_ID_EMULATION
		_vp.push_input(ev, true)
		await _frames(1)
	await _frames(3)


func _key(code: int) -> void:
	for down in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = code
		ev.physical_keycode = code
		ev.pressed = down
		_vp.push_input(ev, true)
		await _frames(1)
	await _frames(3)


## The SubViewport point of control `c`'s centre, wherever its (embedded, scaled) window is.
func _centre(c: Control) -> Vector2:
	var p := c.get_global_transform_with_canvas() * (c.size * 0.5)
	var w := c.get_window()
	if w != null and w != get_tree().root and w.get_parent() != null and w.is_embedded():
		p = w.get_final_transform() * c.get_global_rect().get_center() + Vector2(w.position)
	return p


func _dialog() -> ConfirmationDialog:
	for d in _vp.find_children("*", "ConfirmationDialog", true, false):
		if (d as Window).visible and (d as Window).title == "Delete place?":
			return d
	return null


## Brings the town `tid` to the middle of the free map and answers its drawn pin as `[overlay row, tid, name, viewport
## point]`, or `[]` when the overlay's own pick there is not that pin (thinned, or under another mark) or the point is under a
## control of the shell.
func _aim(tid: int) -> Array:
	var i: int = ov._settlements.find_custom(func(s): return int(s["tid"]) == tid)
	if i < 0:
		return []
	var s: Dictionary = ov._settlements[i]
	app.viewport.move_view_to(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
	await _frames(3)
	var local: Vector2 = ov._settle_pos(s, ov._displayed_rect()) - Vector2(0.0, 6.0 / ov._camera_zoom)
	var m: Dictionary = ov.marker_at(local)
	if String(m.get("kind", "")) != "settlement" or int(m["id"]) != i:
		return []
	var p: Vector2 = ov.get_global_transform_with_canvas() * local
	var mv := InputEventMouseMotion.new()
	mv.position = p
	mv.global_position = p
	if _touch:
		mv.device = InputEvent.DEVICE_ID_EMULATION
	_vp.push_input(mv, true)
	await _frames(2)
	if _vp.gui_get_hovered_control() != ov:
		return []   ## a town at the world's edge stops short of the middle, under a bar or a card
	return [i, tid, String(s["name"]), p]


## Up to `limit` towns that can slip and have a drawn pin to press, as tids. Zooms in first: most are hamlets, which the
## fit view draws as dots or not at all.
func _pins(limit: int) -> Array:
	var z: float = ZOOM * ov._lod_zoom_base()   ## the phone's fit view is itself zoomed in, and the tiers count from there
	if app.viewport.zoom() < z * 0.9:
		app.viewport.zoom_step(z / app.viewport.zoom())
		await _frames(4)
	var out: Array = []
	for t in _slipped:
		if _tid_row(t) >= 0 and not (await _aim(t)).is_empty():
			out.append(t)
			if out.size() >= limit:
				break
	return out


## The engine's row of town `tid`, -1 for none.
func _tid_row(tid: int) -> int:
	return app.bridge.settlements().find_custom(func(s): return int(s["tid"]) == tid)


## The engine tid behind settlement id `id`, -1 for none.
func _tid(id: int) -> int:
	var all: Array = app.bridge.settlements()
	return int(all[id]["tid"]) if id >= 0 and id < all.size() else -1


func _clear_ui() -> void:
	if app.element_chips.visible:
		app.element_chips.hide()
	if app.context_broker.card != null and app.context_broker.card.visible:
		app.context_broker.card.hide()
	if DccTheme.is_phone():
		app.phone_hide_right_sheet()
	await _frames(2)


func _ready() -> void:
	get_tree().create_timer(400.0).timeout.connect(func() -> void:
		print("EXO FAIL watchdog")
		get_tree().quit(3))
	var size := Vector2i(1600, 900)
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		match a[i]:
			"--vp": size = Vector2i(int(a[i + 1].get_slice("x", 0)), int(a[i + 1].get_slice("x", 1)))
			"--shots": _shots = a[i + 1]
			"--force-touch": _touch = true
	_vp = SubViewport.new()
	_vp.size = size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.5).timeout
	app.open_project_dialog.hide()
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	app.bridge.generate({"seed": SEED, "width_km": 800.0, "grid_w": 384, "grid_h": 288, "villages": true})
	while app.bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	ov = app.viewport.overlay
	for w in app._workspaces:
		if w.has_method("_tl_push_marks"):
			ws = w
	if ws == null or not app.bridge.has_world:
		_abort("no CIVIL workspace or no world")
		return
	app.select_domain("civilization")
	await _frames(6)
	await _clear_ui()
	print("EXO form phone=%s tablet=%s places=%d" % [DccTheme.is_phone(), DccTheme.is_tablet(), app.bridge.settlements().size()])
	await _run()
	print("EXO RESULT %s checks=%d fails=%d" % ["PASS" if _bad == 0 else "FAIL", _n, _bad])
	get_tree().quit(0 if _bad == 0 else 1)


func _run() -> void:
	var bridge = app.bridge
	# -- the owner's steps: a collapse, Exist only, a year in it --------------
	ws._tl_sim_mode = "collapse"
	ws._tl_sim_severity = 0.9
	ws._tl_run_simulation(false)
	await _frames(4)
	var all: Array = bridge.settlements()
	var year := -1
	var gone: Array = []   ## tids the picked year does not hold
	## The year with the most places that stand AFTER a lost one in the list: only those slip when the list is shortened. A
	## year that loses the tail alone (year 10 here: the last-founded hamlets) shows nothing.
	for y in bridge.get_civ_timeline_years():
		var present := bridge.civ_year_diff(int(y)).get("present", PackedInt64Array()) as PackedInt64Array
		var g: Array = []
		var slip := {}
		for s in all:
			if not present.has(int(s["tid"])):
				g.append(int(s["tid"]))
			elif not g.is_empty():
				slip[int(s["tid"])] = true
		if slip.size() > _slipped.size():
			year = int(y)
			gone = g
			_slipped = slip
	if _slipped.size() < 20:
		_abort("no recorded year loses a place ahead of 20 others")
		return
	print("EXO year %d: %d of %d places are gone, %d of the rest stand after one of them" % [year, gone.size(), all.size(), _slipped.size()])
	ws.tl_set_filter("exist", true)
	app.tl_set_year(year, true)
	await get_tree().create_timer(1.0).timeout
	await _clear_ui()

	if _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		await RenderingServer.frame_post_draw
		_vp.get_texture().get_image().save_png(_shots.path_join("exist_only.png"))

	# -- the hover card's row and the press's selection, pin by pin -----------
	var pins: Array = await _pins(PINS)
	_ok("there are pins to press", pins.size() >= 8, str(pins.size()))

	## Drawn at the presses' zoom, where a hamlet is a full pin. The control is the same count with the filter off: this
	## world's lost places are hamlets, so at the fit view neither count would hold one.
	var drawn := _drawn(gone)
	ws.tl_set_filter("exist", false)
	var unfiltered := _drawn(gone)
	ws.tl_set_filter("exist", true)
	_ok("the filter hides every place the year lost", unfiltered[1] > 0 and drawn[0] > 0 and drawn[1] == 0,
		"%d pins drawn, %d of them lost; with the filter off %d are" % [drawn[0], drawn[1], unfiltered[1]])
	var heard: Array = []
	app.viewport.settlement_hovered.connect(func(d, i): heard.append([d, i]))
	var wrong_sel := 0
	var wrong_dock := 0
	var wrong_hover := 0
	var hovers := 0
	var example := ""
	for t in pins:
		heard.clear()
		var p: Array = await _aim(t)
		if OS.get_environment("S3V_WAIT") != "":
			await get_tree().create_timer(0.45).timeout   ## past `DOUBLE_TAP_MS` (300): two taps in one spot are a double tap
		var z0: float = ov._camera_zoom
		await _press(p[3], MOUSE_BUTTON_LEFT, _touch)
		for h in heard:
			if h[0] != null:
				hovers += 1
				wrong_hover += int(_tid(int(h[1])) != int(h[0]["tid"]))
		var got: int = _tid(int(app.selection.get("id", -1))) if String(app.selection.get("kind", "")) == "settlement" else -1
		if got != p[1]:
			wrong_sel += 1
			if example == "":
				example = "%s opened %s" % [p[2], str(all.filter(func(s): return int(s["tid"]) == got).map(func(s): return s["name"]))]
			print("EXO S3V zoom before the press ", z0, " wrong at pin ", pins.find(t), " wanted ", p, " got tid ", got, " selection ", app.selection, " previous pin ", pins[pins.find(t) - 1], " marker now ", ov.marker_at(ov.get_global_transform_with_canvas().affine_inverse() * p[3]), " wanted row ", ov._settlements[p[0]], " got row ", ov._settlements.filter(func(s): return int(s["tid"]) == got), " zoom ", ov._camera_zoom)
		wrong_dock += int(_tid(app.right_dock_ctrl._settlement_index) != p[1])
		await _clear_ui()
	_ok("a press selects the town under it", wrong_sel == 0, "%d of %d wrong  %s" % [wrong_sel, pins.size(), example])
	_ok("the right dock's place is the town pressed", wrong_dock == 0, "%d of %d wrong" % [wrong_dock, pins.size()])
	_ok("the hover signal's row and id are one town", hovers > 0 and wrong_hover == 0, "%d of %d wrong" % [wrong_hover, hovers])

	# -- a place the year lost cannot be pressed ------------------------------
	var ghost_hits := 0
	var tried := 0
	for s: Dictionary in all:
		if not gone.has(int(s["tid"])) or tried >= 40:
			continue
		tried += 1
		for h in ov.hits_at(ov._cell_to_screen(Vector2(s["x"], s["y"]), ov._displayed_rect()) - Vector2(0, 6)):
			if String(h["kind"]) == "settlement" and gone.has(_tid(int(h["id"]))):
				ghost_hits += 1
	_ok("no pick answers a place the year lost", tried > 0 and ghost_hits == 0, "%d hits over %d places" % [ghost_hits, tried])

	# -- the markers' bank offsets and the roads keep the engine's numbering ---
	_ok("the overlay's rows are the engine's, place for place",
		ov._settlements.map(func(s): return s["tid"]) == all.map(func(s): return s["tid"]),
		"%d rows against %d" % [ov._settlements.size(), all.size()])
	_ok("the ways too (the trade load is keyed by position)", ov._roads.size() == bridge.roads().size(),
		"%d against %d" % [ov._roads.size(), bridge.roads().size()])

	# -- the town layout drawn under a pin is that town's ----------------------
	var zoomed: Array = await _aim(pins[pins.size() / 2])
	var zs: Dictionary = ov._settlements[int(zoomed[0])]
	var zoom0: float = app.viewport.zoom()
	app.viewport.set_layer_visible("urban_layouts", true)
	app.viewport.zoom_step(4000.0)
	app.viewport.move_view_to(float(zs["x"]) + 0.5, float(zs["y"]) + 0.5)
	for _i in 60:
		await get_tree().create_timer(0.25).timeout
		if ov._urban_layouts.get(int(zoomed[0])) != null:
			break
	var lay = ov._urban_layouts.get(int(zoomed[0]))
	var want: Array = bridge.urban_layouts(PackedInt32Array([all.find_custom(func(s): return int(s["tid"]) == int(zoomed[1]))]))
	_ok("the town plan drawn there is that town's own", lay is Dictionary and not want.is_empty()
		and lay.get("place_name") == want[0].get("place_name") and lay.get("streets") == want[0].get("streets"),
		"%s: %s" % [zoomed[2], str((lay as Dictionary).get("place_name", "no name key")) if lay is Dictionary else "no layout arrived"])
	app.viewport.set_layer_visible("urban_layouts", false)
	app.viewport.zoom_step(zoom0 / app.viewport.zoom())
	app.viewport.reset_view()
	await get_tree().create_timer(1.0).timeout

	# -- the context rows: edit, city viewer ------------------------------------
	pins = await _pins(PINS)
	var t: Array = await _aim(pins[pins.size() / 3])
	var rows: Array = _rows_at(t)
	(_row(rows, "civ.edit")["callable"] as Callable).call()
	await _frames(6)
	_ok("Edit opens the town pressed", _tid(app.place_editor_window._index) == t[1], t[2])
	# -- a transfer to another faction moves that town and no other -------------
	var before := {}
	for s in bridge.settlements():
		before[int(s["tid"])] = int(s["faction"])
	var to: int = 1 if before[t[1]] != 1 else 2
	app.place_editor_window._label_only_faction(app.place_editor_window._index, to)
	await _frames(4)
	var moved: Array = bridge.settlements().filter(func(s): return int(s["faction"]) != before[int(s["tid"])]).map(func(s): return int(s["tid"]))
	_ok("moving it to another faction moves it and no other", moved == [t[1]], "%s wanted, moved %s" % [t[1], str(moved)])
	app.place_editor_window.hide()
	await _frames(2)
	(_row(rows, "civ.open_city_layout")["callable"] as Callable).call()
	await _frames(6)
	_ok("Open in city viewer opens the town pressed", _tid(app.city_viewer_window._index) == t[1], t[2])
	app.city_viewer_window.hide()
	await _clear_ui()

	# -- Delete, with real presses, by the key and by the menu ------------------
	for how in ["key", "menu"]:
		pins = await _pins(PINS)
		var d: Array = await _aim(pins[pins.size() / 2 if how == "key" else 1])
		var held: Array = bridge.settlements().map(func(s): return int(s["tid"]))
		if how == "key":
			await _press(d[3], MOUSE_BUTTON_LEFT, _touch)
			await _clear_ui()
			await _key(KEY_DELETE)
		elif _touch:
			await _press(d[3], MOUSE_BUTTON_LEFT, true)
			var chip: Button = null
			for b in app.element_chips.find_children("*", "Button", true, false):
				if (b as Button).text.contains("Delete") and (b as Button).is_visible_in_tree():
					chip = b
			if chip != null:
				await _press(_centre(chip))
		else:
			await _press(d[3], MOUSE_BUTTON_RIGHT)
			var card = app.context_broker.card
			for r in (card.drawn_rows() if card != null and card.visible else []):
				if String(r["text"]).begins_with("Delete ") and String(r["kind"]) == "action":
					await _press((r["node"] as Control).get_global_rect().get_center() + Vector2(card.position))
					break
		await _frames(6)
		var dlg := _dialog()
		_ok("delete by %s asks about the town pressed" % how, dlg != null and _text(dlg).contains(d[2]),
			"%s; asked: %s" % [d[2], _text(dlg).left(60) if dlg != null else "nothing"])
		if dlg == null:
			continue
		await _press(_centre(dlg.get_ok_button()))
		await _frames(6)
		var left: Array = bridge.settlements().map(func(s): return int(s["tid"]))
		var lost := held.filter(func(x): return not left.has(x))
		_ok("delete by %s deletes it and no other" % how, lost == [d[1]], "wanted %d, lost %s" % [d[1], str(lost)])
		await _clear_ui()

	# -- off again: every place is back ----------------------------------------
	ws.tl_set_filter("exist", false)
	await _frames(3)
	var hid := 0
	for s in ov._settlements:
		hid += int(ov._tl_absent(s)) if ov.has_method("_tl_absent") else 0
	_ok("with the filter off no place is left out", hid == 0 and ov._settlements.size() == bridge.settlements().size(), str(hid))


## `[pins the settlement layer's own plan draws at this view, how many of them are towns in `gone`]`.
func _drawn(gone: Array) -> Array:
	var rect: Rect2 = ov._displayed_rect()
	var plan: Dictionary = ov._settlement_plan_begin(rect, [])
	for step in ov.SETTLE_PLAN_CHUNKS:
		ov._settlement_plan_step(plan, rect, ov._interior_rect(rect), step, ov.SETTLE_PLAN_CHUNKS)
	var lost := 0
	for e: Dictionary in plan["entries"]:
		lost += int(gone.has(int(ov._settlements[int(e["i"])]["tid"])))
	return [plan["entries"].size(), lost]


## Every label's text under `n`, the phone's dialog body included.
func _text(n: Node) -> String:
	var out := (n as ConfirmationDialog).dialog_text if n is ConfirmationDialog else ""
	for l in n.find_children("*", "", true, false):
		if l is Label or l is RichTextLabel:
			out += " " + String(l.text)
	return out


## The context broker's rows for a gesture on pin `p` (what the card, the ring and the chips are filled from).
func _rows_at(p: Array) -> Array:
	var local: Vector2 = ov.get_global_transform_with_canvas().affine_inverse() * (p[3] as Vector2)
	return app.context_broker.collect(app.context_broker.build_request(ov.request_at(local, "touch" if _touch else "mouse")))


func _row(rows: Array, id: String) -> Dictionary:
	for r in rows:
		if String(r["id"]) == id:
			return r
	return {"callable": func() -> void: print("EXO info no row %s" % id)}
