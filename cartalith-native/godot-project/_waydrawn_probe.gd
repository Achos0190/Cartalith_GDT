extends Node
## FX-16c: a right click (a held finger on the touch forms) offers no way that is not drawn: a way type switched off in
## CARTO > Layers, the whole Ways & routes layer off, a way *Exist only* leaves out, one *Ghost removed* draws as a ghost,
## and one its zoom does not show yet. A drawn way beside a hidden one must still be offered.
##
##   godot --path <project copy> res://_waydrawn_probe.tscn -- --vp 1600x900                                  desktop
##   godot --path <project copy> res://_waydrawn_probe.tscn -- --vp 1280x800 --force-touch                    tablet
##   godot --path <project copy> res://_waydrawn_probe.tscn -- --vp 1080x2340 --density 2.8125 --force-touch  phone
##
## Windowed. The sweeps ask the overlay's own pick (`request_at`, what the press hands the card) at points of the drawn
## curves; whether a way is drawn is judged here from the engine's `way_get` and the switches this probe set, never from the
## overlay's own rule. One leg per form opens the card with real input and reads its rows. Prints `WDR ok|FAIL <what>`
## and `WDR RESULT`; exit 0 held, 1 a check failed, 2 could not run, 3 watchdog. Never saves.

const SEED := 1200   ## `_existonly_probe`'s world
const MAX_POINTS := 50

var app: Node
var ov: Control
var ws: Node
var _vp: SubViewport
var _touch := false
var _n := 0
var _bad := 0


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_n += 1
	_bad += int(not cond)
	print("WDR %s %s%s" % ["ok  " if cond else "FAIL", what, "  -- " + detail if detail != "" else ""])


func _frames(k: int) -> void:
	for _i in k:
		await get_tree().process_frame


func _ready() -> void:
	get_tree().create_timer(300.0).timeout.connect(func() -> void:
		print("WDR FAIL watchdog")
		get_tree().quit(3))
	var size := Vector2i(1600, 900)
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		match a[i]:
			"--vp": size = Vector2i(int(a[i + 1].get_slice("x", 0)), int(a[i + 1].get_slice("x", 1)))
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
	if ws == null or app.bridge.roads().is_empty():
		print("WDR ABORT no CIVIL workspace or no roads")
		get_tree().quit(2)
		return
	app.select_domain("civilization")
	await _frames(6)
	await _run()
	print("WDR RESULT %s checks=%d fails=%d" % ["PASS" if _bad == 0 else "FAIL", _n, _bad])
	get_tree().quit(0 if _bad == 0 else 1)


## Presses the map at every way `pick` keeps (both ends and the middle of its curve, up to `MAX_POINTS` presses) and answers
## `[presses, presses that offered a way `hidden` calls undrawn, presses that offered a way at all, an example]`.
func _sweep(pick: Callable, hidden: Callable) -> Array:
	var rect: Rect2 = ov._displayed_rect()
	var out := [0, 0, 0, ""]
	for r: Dictionary in ov._roads:
		if not pick.call(r):
			continue
		var pts: PackedVector2Array = r["points"]
		for q in [pts[0], pts[pts.size() / 2], pts[-1]]:
			if out[0] >= MAX_POINTS:
				return out
			var req: Dictionary = ov.request_at(ov._point_to_screen(q, rect), "touch" if _touch else "mouse")
			if req.is_empty():
				continue   ## on the plate's frame
			out[0] += 1
			for h in req["hits"]:
				if String(h["kind"]) != "way":
					continue
				out[2] += 1
				var w: Dictionary = app.bridge.way_get(h["store"], h["index"])
				if hidden.call(w):
					out[1] += 1
					out[3] = "%s (%s, tid %s)" % [h.get("label"), w["way_type"], w.get("tid", "none")]
	return out


## The two halves of every case: presses on ways that are not drawn offer none of them, and presses on ways that are drawn
## still offer one, also where a hidden way runs through the same spot.
func _case(what: String, hidden: Callable) -> void:
	var off := _sweep(hidden, hidden)
	_ok("%s: no way is offered that is not drawn" % what, off[0] > 0 and off[1] == 0, "%d of %d presses  %s" % [off[1], off[0], off[3]])
	var on := _sweep(func(r): return not hidden.call(r), hidden)
	if on[0] > 0:
		_ok("%s: a way that is drawn is offered" % what, on[1] == 0 and on[2] == on[0], "%d of %d presses" % [on[2] - on[1], on[0]])


## The card's rows for a press at grid point `q`, opened with real input: the right button, or a finger held down.
func _card_rows(q: Vector2) -> Array:
	app.viewport.move_view_to(q.x, q.y)
	await _frames(4)
	var p: Vector2 = ov.get_global_transform_with_canvas() * ov._point_to_screen(q, ov._displayed_rect())
	var mv := InputEventMouseMotion.new()
	mv.position = p
	mv.global_position = p
	if _touch:
		mv.device = InputEvent.DEVICE_ID_EMULATION
	_vp.push_input(mv, true)
	await _frames(2)
	for down in [true, false]:
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT if _touch else MOUSE_BUTTON_RIGHT
		ev.pressed = down
		ev.position = p
		ev.global_position = p
		if _touch:
			ev.device = InputEvent.DEVICE_ID_EMULATION
		_vp.push_input(ev, true)
		if down and _touch:
			await get_tree().create_timer(0.9).timeout   ## over the hold (`touch_hold_ms`, 480 or 500)
		await _frames(2)
	await _frames(4)
	var card = app.context_broker.card
	var out := []
	if DccTheme.is_phone():   ## the phone's answer is its peek sheet, not the card
		var m = app._phone_menu
		if m.peek_card_is_open():
			out = [m.peek_title_text()] + Array(m.peek_full_row_labels()) + Array(m.peek_chip_labels())
			m.close()
		await _frames(4)
		return out
	if app.context_broker.ring != null:
		app.context_broker.ring.close()   ## the tablet's hold opens the ring beside the card, and it stays
	if card != null and card.visible:
		out = card.drawn_rows().map(func(r): return String(r["text"]))
		card.hide()
	await _frames(2)
	return out


func _run() -> void:
	var bridge = app.bridge
	var z0: float = ov._lod_zoom_base()
	print("WDR form phone=%s tablet=%s ways=%d" % [DccTheme.is_phone(), DccTheme.is_tablet(), ov._roads.size()])
	# -- the zoom ladder: at the fit view a village's connector is not drawn (`VILLAGE_ADDON_LOD`) ---------
	_case("fit view", func(w): return String(w["way_type"]) == "ancient" and not bool(w["manual"]))
	app.viewport.zoom_step(5.0 * z0 / app.viewport.zoom())   ## every way is drawn there
	await _frames(4)
	var all := _sweep(func(_r): return true, func(_w): return false)
	_ok("control: with everything on every press offers a way", all[0] > 20 and all[2] == all[0], "%d of %d" % [all[2], all[0]])

	# -- the way types, each switched off alone, through the row's own route ----------------------------
	var types := {}
	for r in ov._roads:
		types[String(r["way_type"])] = r
	for t in types:
		app.viewport.set_way_type_visible(t, false)
		_case("%s off" % t, func(w): return String(w["way_type"]) == t)
		app.viewport.set_way_type_visible(t, true)

	# -- the card itself -------------------------------------------------------------------------------
	var one: Dictionary = types.values()[0]
	for r in ov._roads:   ## a way whose middle has nothing but itself, so the card is about it
		var hits: Array = ov.request_at(ov._point_to_screen(r["points"][r["points"].size() / 2], ov._displayed_rect()), "touch" if _touch else "mouse").get("hits", [])
		if hits.size() == 1 and String(hits[0]["kind"]) == "way":
			one = r
			break
	var mid: Vector2 = one["points"][one["points"].size() / 2]
	var with := await _card_rows(mid)
	_ok("control: the card of a drawn way offers its Delete", with.any(func(x): return x.begins_with("Delete")), str(with))
	app.viewport.set_way_type_visible(String(one["way_type"]), false)
	var without := await _card_rows(mid)
	## Not "no Delete at all": a finger's reach may hold another way, which is drawn and is offered instead.
	var its := with.filter(func(x): return x.begins_with("Delete ") or x.begins_with("Inspect "))
	_ok("the card there offers nothing about it once its type is off", its.size() >= 2 and not without.is_empty()
		and not without.any(func(x): return its.has(x)), "%s, then %s" % [its, without])
	app.viewport.set_way_type_visible(String(one["way_type"]), true)

	# -- the whole layer ----------------------------------------------------------------------------------
	app.viewport.set_layer_visible("roads", false)
	_case("Ways & routes off", func(w): return String(w["way_type"]) != "sea_lane")
	app.viewport.set_layer_visible("roads", true)
	if not ov._sea_routes.is_empty():
		var lane := func() -> bool:
			var pts: PackedVector2Array = ov._sea_routes[0]["points"]
			return ov.request_at(ov._point_to_screen(pts[pts.size() / 2], ov._displayed_rect()), "mouse").get("hits", []).any(
				func(h): return h.get("store") == "sea_lane")
		_ok("control: a sea lane is offered", lane.call())
		app.viewport.set_layer_visible("sea_routes", false)
		_ok("Sea lanes off: none is offered", not lane.call())
		app.viewport.set_layer_visible("sea_routes", true)

	# -- Exist only and Ghost removed: a recorded year without some of the ways ------------------------------
	## Year 0 holds every way; ten generated ones are deleted at year 50, which adding year 100 records as it stands, and undo
	## puts them back in the live world. So year 50 has lost them (a simulated collapse records no lost way on this world).
	bridge.civ_add_year(0)
	bridge.civ_goto_year(50)   ## off year 0's record, or the deletes would reach it (Ruling AT)
	var lost := {}
	for i in 10:
		var w: Dictionary = bridge.way_get("generated", i * 3)
		if bridge.way_delete("generated", i * 3):
			lost[int(w["tid"])] = true
	bridge.civ_add_year(100)
	bridge.civ_goto_year(110)   ## off year 100's record too, before the undo
	for _i in lost.size():
		bridge.undo_last()
	ws._refresh_civ_data()
	_ok("control: the ways are back in the world", ov._roads.filter(func(r): return lost.has(int(r.get("tid", 0)))).size() >= 5, str(lost.size()))
	ws.tl_set_filter("exist", true)
	app.tl_set_year(50, true)
	await get_tree().create_timer(1.0).timeout
	_case("Exist only", func(w): return lost.has(int(w.get("tid", 0))))
	ws.tl_set_filter("exist", false)
	ws.tl_set_filter("ghost", true)
	await _frames(4)
	_ok("control: the lost ways are drawn as ghosts", ov.timeline_mark_counts()["ghost_ways"] >= 5, str(ov.timeline_mark_counts()))
	_case("Ghost removed", func(w): return lost.has(int(w.get("tid", 0))))
	ws.tl_set_filter("ghost", false)
	_ok("control: with the filters off they are offered again", _sweep(func(r): return lost.has(int(r.get("tid", 0))), func(w): return lost.has(int(w.get("tid", 0))))[1] > 0)
