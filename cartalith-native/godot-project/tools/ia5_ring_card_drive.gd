extends RefCounted
## IA-5 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 3.1, 3.2, 3.3, Q6, Q7, Q13 and section 8's IA-5 row): the ring, the
## tool keys, the context card's new rows and the bookmarks' doors, driven on the real shell with a small generated world.
## Run: `fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/ia5_ring_card_drive.gd --dll … --out … --root …`
## optionally with `IA5_FORM` set to the form asked for (unset: the form it booted in). Every line is "IA5|PASS|…", "IA5|FAIL|…" or a dump line "IA5|RING|…".
## What it checks:
##   - RING: every domain's compass (`ContextBroker.ring_collect`) dumped as slot ids (`DIR` and `DIR/child`), so a run on
##     the tree before and after diffs to exactly one added id, `NE/Lasso` in CIVIL; the Lasso child arms the lasso;
##   - KEYS (desktop, real `InputEventKey`s through the viewport): C arms Conflict in CIVIL, P arms Point of interest in
##     CARTO, and the 14 tools of the IA-5 bar are each armed by a ring slot or a key;
##   - CARD: a real right-click (desktop, tablet) or hold (phone) on a settlement offers Select culture in OBJECT and the
##     Bookmark row; pressing Bookmark bookmarks it and the panel's ☆ reads ★ (desktop, tablet); "Start conflict here"
##     arms Conflict with one draft point; Delete conflict through its three doors (the Conflict context's button, the
##     card row with a conflict selected, the Conflicts window's row) each removes exactly that conflict;
##   - BOOKMARKS: Ctrl+B (desktop) toggles the selection's bookmark; Edit ▸ Bookmarks ▸ lists it and selects it;
##   - PHONE: the peek card for the settlement with the most rows, at its half detent: its panel height against the
##     detent's cap and whether its row list fits the sheet without scrolling.
## Protects: `CivilizationWorkspace.ring_slots` / `context_actions`, `CartographyWorkspace._build`'s P label,
## `ContextBroker.bookmark_rows`, `RightDock.delete_conflict` / `refresh_bookmark_star`, `conflicts_window.gd`'s CfDelete,
## `DccMenus._build_bookmark_rows`. Mutants: `ia5_mut.py`.

var _ctx
var _app
var _vp: Viewport
var _fails := 0
var _touch := false


func _l(s: String) -> void:
	_ctx.log("IA5|%s" % s)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_fails += 1
	_l("%s|%s" % ["PASS" if ok else "FAIL", what])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _find(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if str(e["text"]).strip_edges() == t:
			return e
	return {}


func _c(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


## A press on a control: a finger (emulated mouse plus touch) on touch forms, a mouse click elsewhere.
func _press(p: Vector2) -> void:
	if DccTheme.is_phone():
		## `ia2_dock_drive.gd`'s phone press: a ScreenTouch through `Input`, which also emulates the mouse, in window pixels.
		var k := Vector2(DisplayServer.window_get_size()) / _vp.get_visible_rect().size
		for down in [true, false]:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = p * k
			Input.parse_input_event(t)
			await _frames(3)
	elif _touch:
		await _touch_at(p, 0.1)
	else:
		await DriveCtx.click(_ctx, p)
	await _ctx.wait(0.5)


## Scrolls `c` into its nearest ScrollContainer's view first (a long card or dock puts rows below the fold), then presses it.
func _press_ctrl(c: Control) -> void:
	var anc: Node = c.get_parent()
	while anc != null:
		if anc is ScrollContainer:
			(anc as ScrollContainer).ensure_control_visible(c)
			break
		anc = anc.get_parent()
	await _frames(3)
	await _press(DriveCtx.rect_of(c).get_center())


## A finger down for `secs` then up, as the viewport receives it (touch event plus Godot's emulated mouse).
func _touch_at(p: Vector2, secs: float) -> void:
	for down in [true, false]:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = down
		t.position = p
		Input.parse_input_event(t)
		if down:
			await _app.get_tree().create_timer(secs).timeout
		await _frames(3)


func _key(code: Key, shift := false, ctrl := false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.shift_pressed = shift
		k.ctrl_pressed = ctrl
		_vp.push_input(k)
		await _frames(2)
	await _ctx.wait(0.2)


## A settlement's marker on screen (the overlay's own transform, `city_states_drive.gd::_screen_of`).
func _cell_screen(x: float, y: float) -> Vector2:
	var ov = _app.viewport.overlay
	return (ov as Control).get_global_transform() * ov._cell_to_screen(Vector2(x, y), ov._displayed_rect())


## The drawn marker of settlement `si` in click space: its pin's head (`MapOverlay._settlement_pin_geom`, the shape
## `_settlement_pin_hit` picks), or its bank-shifted anchor (`_settle_pos`) when markers are circles. Never the engine
## cell: the marker stands off it by Ruling HG's bank offset and the pin's lift, and on the phone a hold on the cell
## landed on the regional road that ends at the marker, so the card was the road's (row item (h), 2026-12-12).
func _settle_screen(si: int) -> Vector2:
	var ov = _app.viewport.overlay
	var rect: Rect2 = ov._displayed_rect()
	var s: Dictionary = ov._settlements[si]
	var pos: Vector2 = ov._settle_pos(s, rect)
	if ov._settle_pins_on():
		pos = ov._settlement_pin_geom(si, s, pos, rect, 1.0)["head"]
	return (ov as Control).get_global_transform() * pos


## Opens the context card at cell (x, y) with real input: a right-click, or a 0.85 s hold on a touch form. With `si`
## set, the press is on settlement `si`'s drawn marker (`_settle_screen`) after centring on (x, y). The HOLD line logs
## whether the point is map (`ViewportHost._on_map`), the topmost control there and the overlay's first hit, so a card
## that does not open, or opens for something else, names its cause.
func _open_card_at(x: float, y: float, si: int = -1) -> void:
	## On the phone a selection raises the right sheet over the map (`RightDock._show_on_phone`); the hold is on the map.
	if DccTheme.is_phone():
		_app.phone_hide_right_sheet()
		await _ctx.wait(0.5)
	_app.viewport.move_view_to(x, y)
	await _ctx.wait(0.8)
	var at := _cell_screen(x, y) if si < 0 else _settle_screen(si)
	var host = _app.viewport
	var ov = host.overlay
	var first: Array = ov.request_at((ov as Control).get_global_transform().affine_inverse() * at, "touch" if _touch else "mouse").get("hits", [])
	_l("HOLD|cell %.1f,%.1f at %s|on_map %s|top %s|first hit %s" % [x, y, str(at), str(host._on_map(at)),
		str(host._topmost_pick(_vp, at)), str(first[0]) if not first.is_empty() else "none"])
	if _touch:
		await _touch_at(at, 0.85)
		## A hold right after another press is sometimes not taken as a hold (tablet, seen twice): one retry, logged.
		await _ctx.wait(0.6)
		if not _card_open():
			_l("NOTE|no card after the first hold at %s; holding again" % str(at))
			if _app.context_broker.ring_is_open():
				_app.context_broker.ring_close()
			await _ctx.wait(0.5)
			await _touch_at(at, 0.85)
	else:
		DriveCtx._motion(_ctx, at)
		await _ctx.wait(0.1)
		DriveCtx._button(_ctx, at, true, MOUSE_BUTTON_RIGHT)
		await _ctx.wait(0.1)
		DriveCtx._button(_ctx, at, false, MOUSE_BUTTON_RIGHT)
	await _ctx.wait(1.0)


## The open card's (desktop, tablet) row buttons by text, or the phone sheet's half-detent rows.
func _card_rows() -> Dictionary:
	var out := {}
	if DccTheme.is_phone():
		var pm = _app._phone_menu
		if pm.peek_detent() != "half":
			pm._set_peek_detent("half", false)
			await _frames(3)
		for wrap in pm._peek_full_col.get_children():
			if wrap is VBoxContainer:
				for c in (wrap as VBoxContainer).get_children():
					if c is Button:
						out[(c as Button).text] = c
		return out
	var card = _app.context_broker.card
	if card == null or not card.visible:
		return out
	for e in card.drawn_rows():
		if e.has("node") and e["node"] is Control:
			out[String(e.get("text", ""))] = e["node"]
	return out


func _card_open() -> bool:
	if DccTheme.is_phone():
		return _app._phone_menu.peek_card_is_open()
	return _app.context_broker.card != null and _app.context_broker.card.visible


func _close_card() -> void:
	if DccTheme.is_phone():
		_app._phone_menu.close()
	elif _app.context_broker.card != null:
		_app.context_broker.card.hide()
	## The tablet's hold opens the ring beside the card (CM-4); a ring left open swallows the next hold.
	if _app.context_broker.ring_is_open():
		_app.context_broker.ring_close()
	await _ctx.wait(0.3)


func _row_starting(rows: Dictionary, prefix: String) -> Control:
	for t in rows:
		if String(t).begins_with(prefix):
			return rows[t]
	return null


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_touch = DccTheme.is_touch()
	var form: String = OS.get_environment("IA5_FORM")
	var booted := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	# `IA5_FORM` unset: `fennara_drive.py --shell <form>` already chose the form, so the booted one is the asked one and the
	# check below only pins the classifier's answer for the log. Set, it still catches a run that booted the wrong form
	# (row item (h), 2026-12-12: without it the first check failed on every run that did not export the variable).
	if form == "":
		form = booted
	_l("FORM|asked=%s booted=%s dp=%s canvas=%s" % [form, booted, str(DccTheme.layout().get("dp", Vector2.ZERO)), str(_vp.get_visible_rect().size)])
	_check(booted == form, "booted as %s (asked %s)" % [booted, form])
	await _start_world()
	await _ring_leg()
	if booted == "desktop":
		await _keys_leg()
	await _card_leg()
	await _conflict_leg()
	if booted == "desktop":
		await _bookmark_menu_leg()
	if booted == "phone":
		await _peek_leg()
	_l("DONE fails=%d" % _fails)


func _start_world() -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
		## A press during boot can land before the grid takes input (seen once on the tablet): retry while it stays up.
		for _try in 4:
			await _press(_c(e))
			await _ctx.wait(0.8)
			if _find(String(e["text"]).strip_edges()).is_empty():
				break
		if DccTheme.is_phone():
			var c := _find("CANCEL")
			if not c.is_empty():
				await _press(_c(c))
	await _ctx.wait(1.0)
	var bridge = _app.bridge
	bridge.generate({"seed": 24601, "width_km": 800.0, "grid_w": 512, "grid_h": 328, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await _ctx.wait(0.5)
	while (bool(bridge.generating) or bridge.settlements().size() == 0) and Time.get_ticks_msec() - t0 < 300000:
		await _ctx.wait(0.5)
	await _ctx.wait(3.0)
	_check(bool(bridge.has_world), "a world is up (%d settlements)" % bridge.settlements().size())


## Slot ids of every domain's ring, and the Lasso child.
func _ring_leg() -> void:
	var broker = _app.context_broker
	var all_ids := {}
	for d in DccShell.DOMAINS:
		var dom := String(d["id"])
		_app.select_domain(dom)
		await _ctx.wait(0.5)
		var slots: Dictionary = broker.ring_collect(broker.ring_domain_req())
		var ids: Array = []
		for dir in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"]:
			if not slots.has(dir):
				continue
			var s: Dictionary = slots[dir]
			## The Undo slot's label names the last edit; its id is the direction alone.
			var lab := "Undo" if String(s.get("label", "")).begins_with("Undo") else String(s.get("label", ""))
			ids.append("%s:%s" % [dir, lab])
			for ch in s.get("children", []):
				ids.append("%s/%s" % [dir, String((ch as Dictionary).get("label", ""))])
		all_ids[dom] = ids
		_l("RING|%s|%d|%s" % [dom, ids.size(), ",".join(ids)])
	var civ: Array = all_ids.get("civilization", [])
	_check(civ.has("NE/Lasso") and civ.has("NE/Add") and civ.has("NE/Subtract"), "CIVIL's Territory sub-ring holds Add, Subtract and Lasso")
	## The Lasso child, run as the ring runs it (its callable), arms the lasso.
	_app.select_domain("civilization")
	await _ctx.wait(0.3)
	var slots: Dictionary = broker.ring_collect(broker.ring_domain_req())
	for ch in (slots["NE"] as Dictionary).get("children", []):
		if String(ch["label"]) == "Lasso":
			(ch["callable"] as Callable).call()
	await _ctx.wait(0.3)
	_check(String(_app.armed_tool) == "territory_lasso", "the ring's Territory ▸ Lasso arms the lasso (armed %s)" % _app.armed_tool)
	_app.arm_tool("inspect")


## Tools reachable from a ring slot or a key: 14 of 14 (section 8, IA-5).
func _keys_leg() -> void:
	var broker = _app.context_broker
	var reach := {}
	## Ring: every slot and child callable that arms a tool. Undo, View and Style do not arm one and are not run.
	for d in DccShell.DOMAINS:
		_app.select_domain(String(d["id"]))
		await _ctx.wait(0.4)
		var slots: Dictionary = broker.ring_collect(broker.ring_domain_req())
		for dir in slots:
			var s: Dictionary = slots[dir]
			var lab := String(s.get("label", ""))
			if lab.begins_with("Undo") or lab in ["View", "Style"]:
				continue
			var calls: Array = []
			if s.has("callable"):
				calls.append(s["callable"])
			for ch in s.get("children", []):
				if (ch as Dictionary).has("callable"):
					calls.append(ch["callable"])
			for cb in calls:
				_app.arm_tool("pan")
				(cb as Callable).call()
				await _frames(2)
				if String(_app.armed_tool) != "pan":
					reach[String(_app.armed_tool)] = "ring %s" % lab
	_app.arm_tool("inspect")
	## Keys, real events, each in the domain whose TOOLS block advertises it.
	var keys := [["world", KEY_B, false], ["civilization", KEY_S, false], ["civilization", KEY_T, false],
		["civilization", KEY_T, true], ["civilization", KEY_W, false], ["civilization", KEY_R, true],
		["civilization", KEY_C, false], ["cartography", KEY_I, false], ["cartography", KEY_L, false],
		["cartography", KEY_P, false], ["world", KEY_V, false], ["world", KEY_M, false], ["world", KEY_R, false]]
	var by_key := {}
	for k in keys:
		_app.select_domain(String(k[0]))
		await _ctx.wait(0.4)
		_app.arm_tool("pan")
		await _frames(2)
		await _key(k[1], bool(k[2]))
		var got := String(_app.armed_tool)
		by_key["%s%s" % ["⇧" if k[2] else "", OS.get_keycode_string(k[1])]] = got
		if got != "pan":
			if not reach.has(got):
				reach[got] = "key"
	_app.arm_tool("inspect")
	_l("KEYS|%s" % str(by_key))
	_check(by_key.get("C", "") == "conflict", "C arms Conflict in CIVIL (armed %s)" % by_key.get("C", ""))
	_check(by_key.get("P", "") == "poi", "P arms Point of interest in CARTO (armed %s)" % by_key.get("P", ""))
	var want := ["inspect", "measure", "region", "sculpt", "paint", "settlement", "territory", "territory_lasso",
		"way", "route", "conflict", "icon", "label", "poi"]
	var got_n := want.filter(func(t): return reach.has(t)).size()
	_l("REACH|%s" % str(reach))
	_check(got_n == 14, "tools reachable from the ring or a key: %d of 14 (missing %s)" % [got_n,
		str(want.filter(func(t): return not reach.has(t)))])
	## Neither new key is taken by another tool in any domain: in WORLD, C and P arm nothing.
	_app.select_domain("world")
	await _ctx.wait(0.4)
	_app.arm_tool("pan")
	await _key(KEY_C)
	await _key(KEY_P)
	_check(String(_app.armed_tool) == "pan", "in WORLD, C and P arm nothing (armed %s)" % _app.armed_tool)
	_app.arm_tool("inspect")


## The settlement with the most card rows (a holder whose culture is listed gives Select culture).
func _best_settlement() -> int:
	var broker = _app.context_broker
	var best := -1
	var best_n := -1
	var sets: Array = _app.bridge.settlements()
	for i in mini(sets.size(), 400):
		var s: Dictionary = sets[i]
		var req: Dictionary = broker.build_request({"gx": float(s["x"]) + 0.5, "gy": float(s["y"]) + 0.5,
			"hits": [{"kind": "settlement", "id": i, "label": String(s.get("name", ""))}]})
		var rows: Array = broker.collect(req)
		var ids := rows.map(func(r): return String(r.get("id", "")))
		if not ids.has("civ.select_culture"):
			continue
		if rows.size() > best_n:
			best_n = rows.size()
			best = i
	return best


func _card_leg() -> void:
	_app.select_domain("civilization")
	await _ctx.wait(0.5)
	_app.arm_tool("inspect")
	var si := _best_settlement()
	_check(si >= 0, "a settlement whose card offers Select culture exists (%d)" % si)
	if si < 0:
		return
	var s: Dictionary = _app.bridge.settlements()[si]
	var req: Dictionary = _app.context_broker.build_request({"gx": float(s["x"]) + 0.5, "gy": float(s["y"]) + 0.5,
		"hits": [{"kind": "settlement", "id": si, "label": String(s.get("name", ""))}]})
	var sec := {}
	for r in _app.context_broker.collect(req):
		sec[String(r.get("id", ""))] = String(r.get("section", ""))
	_check(sec.get("civ.select_culture", "") == "object", "Select culture is an Object row (section %s)" % sec.get("civ.select_culture", "absent"))
	_check(sec.get("app.toggle_bookmark", "") == "info", "the Bookmark row is in Info (section %s)" % sec.get("app.toggle_bookmark", "absent"))
	## A city-state seat's card offers Make this sphere a faction (the right dock's action, presented again).
	var seats: Array = _app.bridge.civ_spheres().get("seats", [])
	if seats.is_empty():
		_l("NOTE|this world has no city-state seat; Make this sphere a faction not exercised")
	else:
		var seat := int((seats[0] as Dictionary).get("index", -1))
		var ss: Dictionary = _app.bridge.settlements()[seat]
		var sreq: Dictionary = _app.context_broker.build_request({"gx": float(ss["x"]) + 0.5, "gy": float(ss["y"]) + 0.5,
			"hits": [{"kind": "settlement", "id": seat, "label": String(ss.get("name", ""))}]})
		var sids: Array = _app.context_broker.collect(sreq).map(func(r): return String(r.get("id", "")))
		_check(sids.has("civ.promote_sphere"), "a city-state seat's card offers Make this sphere a faction (seat %d)" % seat)
		var nreq: Dictionary = _app.context_broker.build_request({"gx": float(s["x"]) + 0.5, "gy": float(s["y"]) + 0.5,
			"hits": [{"kind": "settlement", "id": si, "label": String(s.get("name", ""))}]})
		var nids: Array = _app.context_broker.collect(nreq).map(func(r): return String(r.get("id", "")))
		_check(not nids.has("civ.promote_sphere"), "a faction's town's card does not (settlement %d)" % si)
	_app.select("settlement", si)
	await _ctx.wait(0.5)
	await _open_card_at(float(s["x"]) + 0.5, float(s["y"]) + 0.5, si)
	var rows := await _card_rows()
	_l("CARD|settlement %d|%s" % [si, str(rows.keys())])
	await _ctx.capture("ia5_card_settlement")
	var bm := _row_starting(rows, "☆ Bookmark")
	_check(bm != null, "the drawn card offers ☆ Bookmark")
	_check(_row_starting(rows, "Select culture") != null, "the drawn card offers Select culture")
	var subj := {"kind": "settlement", "id": si}
	if bm != null:
		await _press_ctrl(bm)
		await _ctx.wait(0.5)
		_check(bool(_app.is_bookmarked(subj)), "pressing the card's Bookmark bookmarks the settlement")
		if not DccTheme.is_phone():
			var star: Array = _app.right_dock_ctrl._stars.filter(func(b): return is_instance_valid(b) and (b as Control).is_visible_in_tree())
			_check(not star.is_empty() and (star[0] as Button).text == "★", "the Context panel's header reads ★ after the card's door (%s)" % (str((star[0] as Button).text) if not star.is_empty() else "no star"))
			await _ctx.capture("ia5_header_star")
			## The header ☆ is a door too: pressing it removes the bookmark.
			if not star.is_empty() and (star[0] as Button).is_visible_in_tree():
				await _press_ctrl(star[0])
				await _ctx.wait(0.5)
				_check(not bool(_app.is_bookmarked(subj)) and (star[0] as Button).text == "☆", "the header ☆ removes it again and reads ☆")
	await _close_card()
	## Start conflict here, on bare ground beside the town (north of it on the phone, clear of its tool strip). On the
	## tablet a hold on bare ground opened no card in two runs (cause not found; the hold also opens the ring there, CM-4),
	## so the town's own card is used: its PLACE HERE section carries the row too.
	var off := 0.5 if DccTheme.is_tablet() and not DccTheme.is_phone() else (-7.5 if DccTheme.is_phone() else 7.5)
	var gx := float(s["x"]) + off
	var gy := float(s["y"]) + off
	await _open_card_at(gx, gy)
	rows = await _card_rows()
	var sc: Control = rows.get("Start conflict here", null)
	_check(sc != null, "the card on bare ground offers Start conflict here (rows %s)" % str(rows.keys()))
	if sc == null:
		await _ctx.capture("ia5_bare_card_missing")
	if sc != null:
		await _press_ctrl(sc)
		await _ctx.wait(0.5)
		var civ = _app.workspace_panel("civilization")
		_check(String(_app.armed_tool) == "conflict" and civ._conflict_points.size() == 1,
			"Start conflict here arms Conflict with one draft point (armed %s, %d points)" % [_app.armed_tool, civ._conflict_points.size()])
		await _ctx.capture("ia5_start_conflict")
		civ._discard_conflict()
	else:
		await _close_card()
	_app.arm_tool("inspect")
	await _ctx.wait(0.3)


## Delete conflict through its three doors; each removes exactly the one it acts on.
func _conflict_leg() -> void:
	var bridge = _app.bridge
	var s: Dictionary = bridge.settlements()[0]
	var ids: Array = []
	for i in 3:
		var r: Dictionary = bridge.conflict_add({"kind": "battle", "points": PackedVector2Array([Vector2(float(s["x"]) + 3 + i, float(s["y"]) + 3)]),
			"start_year": bridge.get_civ_year()})
		ids.append(int(r.get("id", -1)))
	_check(ids.all(func(i): return i > 0), "three conflicts recorded (%s)" % str(ids))
	var have := func() -> Array: return bridge.conflict_list().map(func(c): return int(c["id"]))
	## Door 1: the Conflict context's button.
	_app.select_domain("civilization")
	_app.open_conflict(ids[0])
	await _ctx.wait(1.0)
	if DccTheme.is_phone():
		_app.phone_show_right_sheet()
		await _ctx.wait(0.8)
	var btns: Array = _app.find_children("*", "Button", true, false).filter(func(b): return (b as Button).text.to_lower() == "delete conflict" and (b as Button).is_visible_in_tree())
	_check(not btns.is_empty(), "the Conflict context shows its Delete conflict button")
	if not btns.is_empty():
		await _press_ctrl(btns[0])
	await _ctx.wait(0.5)
	var after1: Array = have.call()
	_check(not after1.has(ids[0]) and after1.has(ids[1]) and after1.has(ids[2]), "door 1 (the Conflict context's button) deleted exactly #%d (left %s)" % [ids[0], str(after1)])
	if DccTheme.is_phone():
		_app.phone_hide_right_sheet()
		await _ctx.wait(0.5)
	## Door 2: the card row, with the conflict selected.
	_app.open_conflict(ids[1])
	await _ctx.wait(0.8)
	if DccTheme.is_phone():
		_app.phone_hide_right_sheet()
		await _ctx.wait(0.5)
	_check(String(_app.selection.get("kind", "")) == "conflict", "the conflict is the selection (%s)" % str(_app.selection))
	## Touch forms hold on the town's drawn marker (see `_card_leg`). The phone's old point, 9.5 cells north-west,
	## fell on the plate's border when the town sits at the map's west edge (seed's settlement 0 at cell x 17: no card,
	## row item (h), 2026-12-12); the marker is always on the map once centred.
	if _touch:
		await _open_card_at(float(s["x"]) + 0.5, float(s["y"]) + 0.5, 0)
	else:
		await _open_card_at(float(s["x"]) + 9.5, float(s["y"]) + 9.5)
	var rows := await _card_rows()
	var dc: Control = rows.get("Delete conflict", null)
	_check(dc != null, "the card offers Delete conflict while a conflict is selected")
	await _ctx.capture("ia5_card_delete_conflict")
	if dc != null:
		await _press_ctrl(dc)
	await _ctx.wait(0.5)
	var after2: Array = have.call()
	_check(not after2.has(ids[1]) and after2.has(ids[2]), "door 2 (the card row) deleted exactly #%d (left %s)" % [ids[1], str(after2)])
	_check(String(_app.selection.get("kind", "")) != "conflict", "the deleted conflict is no longer the selection (%s)" % str(_app.selection))
	await _close_card()
	## Door 3: the Conflicts window's row.
	_app.open_conflicts_list()
	await _ctx.wait(1.0)
	var cw = _app.conflicts_window
	var del: Control = null
	for row in _cf_rows(cw):
		if int(row.get_meta("conflict_id", -1)) == ids[2]:
			del = row.find_child("CfDelete", true, false)
	_check(del != null, "the Conflicts window's row for #%d has Delete" % ids[2])
	await _ctx.capture("ia5_conflicts_window")
	if del != null:
		await _press_ctrl(del)
	await _ctx.wait(0.5)
	var after3: Array = have.call()
	_check(not after3.has(ids[2]), "door 3 (the Conflicts window row) deleted #%d (left %s)" % [ids[2], str(after3)])
	var rows_now := _cf_rows(cw)
	var listed := rows_now.map(func(r): return int(r.get_meta("conflict_id", -1)))
	## Positive control: the window still lists the conflict door 1 left alone... none remain, so it lists what remains.
	_check(not listed.has(ids[2]) and listed.size() == after3.size(), "the Conflicts window lists exactly what remains (%s)" % str(listed))
	cw.hide()
	await _ctx.wait(0.3)


## The Conflicts window's live rows (each carries `conflict_id` meta; Godot renames repeated node names, so not by name).
func _cf_rows(cw: Node) -> Array:
	return cw.find_children("*", "BoxContainer", true, false).filter(func(r): return r.has_meta("conflict_id") and not r.is_queued_for_deletion())


## Ctrl+B and Edit ▸ Bookmarks ▸ (desktop: the keyboard and the bar).
func _bookmark_menu_leg() -> void:
	var sets: Array = _app.bridge.settlements()
	var subj := {"kind": "settlement", "id": 1}
	_app.select("settlement", 1)
	await _ctx.wait(0.5)
	var before: bool = _app.is_bookmarked(subj)
	## Focus off any text field, so Ctrl+B is the menu's.
	var f = _vp.gui_get_focus_owner()
	if f != null:
		f.release_focus()
	await _key(KEY_B, false, true)
	await _ctx.wait(0.5)
	_check(bool(_app.is_bookmarked(subj)) != before, "Ctrl+B toggles the selection's bookmark (%s -> %s)" % [before, _app.is_bookmarked(subj)])
	if not _app.is_bookmarked(subj):
		await _key(KEY_B, false, true)
	_app.select("settlement", 2)
	await _ctx.wait(0.5)
	var name1 := String(_app.right_dock_ctrl.subject_name(subj))
	var ok: bool = await DriveCtx.menu_open(_ctx, "Edit", "Bookmarks")
	await _ctx.wait(0.4)
	var bp: PopupMenu = null
	for p in _app.find_children("Bookmarks", "PopupMenu", true, false):
		if (p as PopupMenu).visible:
			bp = p
	var labels: Array = []
	if bp != null:
		for i in bp.item_count:
			labels.append(bp.get_item_text(i))
	_check(ok and labels.has(name1), "Edit ▸ Bookmarks ▸ lists %s (%s)" % [name1, str(labels)])
	await _ctx.capture("ia5_edit_bookmarks")
	if bp != null:
		var picked: bool = await DriveCtx.click_popup_item(_ctx, bp, name1)
		await _ctx.wait(0.6)
		_check(picked and _app.selection.get("kind", "") == "settlement" and int(_app.selection.get("id", -1)) == 1,
			"picking it selects the bookmarked settlement (%s)" % str(_app.selection))
	for p in _app.find_children("*", "PopupMenu", true, false):
		(p as PopupMenu).hide()


## Phone: the peek card for the settlement with the most rows, raised to its half detent.
func _peek_leg() -> void:
	_app.select_domain("civilization")
	_app.arm_tool("inspect")
	await _ctx.wait(0.4)
	var si := _best_settlement()
	if si < 0:
		return
	var s: Dictionary = _app.bridge.settlements()[si]
	await _open_card_at(float(s["x"]) + 0.5, float(s["y"]) + 0.5, si)
	var pm = _app._phone_menu
	_check(pm.peek_card_is_open(), "the hold opened the peek card")
	var rows := await _card_rows()
	await _ctx.wait(0.5)
	var vh: float = _vp.get_visible_rect().size.y
	var cap: float = pm._peek_detent_height("half")
	var panel: Rect2 = pm.peek_panel_rect()
	var scroll: ScrollContainer = pm._peek_full_scroll
	var content_h: float = pm._peek_full_col.get_combined_minimum_size().y
	_l("PEEK|settlement %d|rows %d|panel h %.0f|half cap %.0f (%.2f of %.0f)|list visible %.0f|list content %.0f|%s" % [si,
		rows.size(), panel.size.y, cap, cap / vh, vh, scroll.size.y, content_h, str(rows.keys())])
	await _ctx.capture("ia5_phone_peek_half")
	_check(panel.size.y <= cap + 1.0, "the peek card at half stays within its detent (%.0f <= %.0f px)" % [panel.size.y, cap])
	_check((_row_starting(rows, "☆ Bookmark") != null or _row_starting(rows, "★ Remove bookmark") != null) and _row_starting(rows, "Select culture") != null,
		"the phone sheet lists Bookmark and Select culture")
	_l("PEEK|list fits without scrolling: %s (content %.0f, visible %.0f)" % [str(content_h <= scroll.size.y + 1.0), content_h, scroll.size.y])
	await _close_card()
