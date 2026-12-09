extends RefCounted
## Ruling IW CL-5 (`CULTURAL_LANDMARKS_DESIGN.md` section 7): the four raised cultural kinds (Temple with its Abbey and
## Monastery labels, Tomb, Monument, Pilgrimage site) in the REAL shell over an app world, on each form.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/raised_landmarks_drive.gd --dll DLL --out DIR`
## Env: `RAISED_SEED=<n>` (default 234476) picks the world; `RAISED_SHOTS=<dir>` saves the frames (open them).
## Steps, each a printed `ok`/`FAIL`:
##   R1 the engine lists all four kinds buildable (the app's hidden switch `landmark_cultural_kinds` is on);
##   R2 after a recorded year 0, a battle drawn 10-20 and the cursor moved to year 30, the landmark pass places at least
##      one Temple, Tomb and Monument (Pilgrimage site is reported: it needs three towns of one faith near a sacred place);
##   R3 for one of each placed kind: a real tap/click on its glyph (at x4, else x16, else x64, where the overlay picks it) puts the
##      landmark card up with the kind's shown label and the causal chain's first line, which names the cause.
##   R4 (2026-12-06) a Monument and a Pilgrimage site, each on the cell of the landmark it reads, are drawn (not thinned by
##      the declutter) and picked at their own drawn head: the Monument at x4 AND x16, the Pilgrimage site at x16 (at x4 the
##      towns around it may thin it by the ordinary rule; logged) (`map_overlay.gd::_declutter_set`, rule 3);
##   R5 the card heads the landmark by its link name (`<name> · landmark`; on the phone the hold sheet's title), never
##      `(unnamed) · landmark` (`ContextBroker.name_landmark_hits`);
##   R6 phone only: the hold sheet's "Why it is here" chip (44 dp on both axes) opens the right sheet's Landmark section, and
##      it shows the kind, the class and every line of the causal chain (`GlobalTools._landmark_rows`, `el.landmark_why`).
##   R7 (2026-12-06, Ruling IW Q9) the pilgrimage site at x16 is drawn as its own picture (the owner's pick A, `icons/pins/*/
##      pilgrimage_site.png`) under the Icons and Painted marker styles: pixels differ from the Pins style, frames `..._icons`/`_painted`.
## Forms: desktop 1600x900 (click), tablet (touch; the chain is the dock's, not checked there), phone 393x852 and 1080x2340
## (density 2.8125) as well as fennara_drive's 450x975. Frames: the whole map (x1), x4 on the first temple and tomb, x16 on
## the monument and the pilgrimage site, each card, and each phone sheet. Mutants that must turn it red: the switch off in
## `params::defaults` (R1, R2); rule 3's `continue` removed (R4); `name_landmark_hits` returning its input (R5); the phone
## row's `DccTheme.is_phone()` gate made false (R6); `pilgrimage_site.png` deleted from the project (R7).

var _fails := 0
var _ctx
var _app
var _ov
var _vp: Viewport
var _bridge
var _touch := false
var _form := ""
var _shots := ""
var _sel: Array = []


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _shot(name: String) -> void:
	await _frames(3)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])


## One press and release at `p`: a finger (ScreenTouch plus its emulated mouse) on a touch form, a mouse elsewhere.
func _tap(p: Vector2) -> void:
	if not _touch:
		# A mouse arrives before it presses: the hover the overlay tracks is part of a real click.
		var hv := InputEventMouseMotion.new()
		hv.position = p
		hv.global_position = p
		_vp.push_input(hv)
		await _frames(3)
	for down in [true, false]:
		if _touch:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = p
			Input.parse_input_event(t)
		# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
		# a hand-made mouse event pushed as well is a second click.
		if not _touch:
			var m := InputEventMouseButton.new()
			m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
			m.button_index = MOUSE_BUTTON_LEFT
			m.pressed = down
			m.position = p
			m.global_position = p
			m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
			_vp.push_input(m)
		await _frames(2)
	await _frames(6)


## The tablet's long press opens the cartwheel beside the card, and Escape closes only the card: the ring (no key
## handling in `radial_ring.gd`) stayed open over the map, so the next kind's R7 frames were the ring's centre in every
## style and read "0 px differ" (found 2026-12-09, `tablet_234476_x16_pilgrimage_site_icons_head.png`). Close it the way a
## user does, a tap on its centre ("ring · centre cancels"). Must never call the ring's `close()` itself: that would skip
## the real input path the drive exists to exercise.
func _close_ring() -> void:
	for n in _app.find_children("*", "Control", true, false):
		if n.get_script() != null and String(n.get_script().resource_path).ends_with("radial_ring.gd") and n.is_open():
			await _tap(n.get_global_transform_with_canvas() * Vector2(n._centre))
			await _ctx.wait(0.6)


func _entry_centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _find_entry(t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		return e
	return {}


func _wait_entry(t: String) -> Dictionary:
	for _i in 80:
		var e := _find_entry(t)
		if not e.is_empty():
			return e
		await _ctx.wait(0.25)
	return {}


func _screen(cell: Vector2) -> Vector2:
	return _ov.get_global_transform_with_canvas() * _ov._cell_to_screen(cell + Vector2(0.5, 0.5), _ov._displayed_rect())


func _zoom_to(z: float, gx: float, gy: float) -> void:
	var host = _app.viewport
	host.reset_view()
	await _frames(2)
	host.zoom_step(z / maxf(host.zoom(), 0.0001))
	await _frames(2)
	host.move_view_to(gx, gy)
	await _ctx.wait(1.5)


func _boot(seed: int) -> void:
	if DccTheme.is_phone():   ## the phone's worlds list, whatever the window width (1280 x 800 at density 1 is a phone, Ruling EG)
		await DriveCtx.click(_ctx, _entry_centre(await _wait_entry("+ NEW WORLD")))
		await DriveCtx.click(_ctx, _entry_centre(await _wait_entry("CANCEL")))
	else:
		await DriveCtx.click(_ctx, _entry_centre(await _wait_entry("Continue without a world")))
	await _ctx.wait(1.0)
	_bridge.generate({"seed": seed, "width_km": 800.0, "grid_w": 512, "grid_h": 328,
		"archetype": "", "villages": true, "sea_level": 0.45}, true)
	while _bridge.generating:
		await _app.get_tree().create_timer(0.25).timeout
	await _ctx.wait(2.0)
	for _i in 60:
		if _app.busy_overlay == null or not _app.busy_overlay.visible:
			break
		await _ctx.wait(0.5)
	await _frames(20)


## A finger held at `p` for 0.9 s (the phone's "hold opens the card").
func _hold(p: Vector2) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = true
	t.position = p
	Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = true
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _ctx.wait(0.9)
	var t2 := InputEventScreenTouch.new()
	t2.index = 0
	t2.pressed = false
	t2.position = p
	Input.parse_input_event(t2)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m2 := InputEventMouseButton.new()
		m2.device = InputEvent.DEVICE_ID_EMULATION
		m2.button_index = MOUSE_BUTTON_LEFT
		m2.pressed = false
		m2.position = p
		m2.global_position = p
		_vp.push_input(m2)
	await _frames(8)


## Every visible text in the shell that contains `t`.
func _texts_with(t: String) -> Array:
	return DriveCtx.dump_ui(_ctx, t).map(func(e): return str(e["text"]))


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("RAISED_SHOTS")
	var seed := int(OS.get_environment("RAISED_SEED")) if OS.get_environment("RAISED_SEED") != "" else 234476
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_form += "_%d" % seed
	_touch = DccTheme.is_touch()
	ctx.log("form %s canvas %s touch=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch)])
	_bridge = _app.bridge
	await _boot(seed)
	_ov = _app.viewport.overlay
	_app.viewport.landmark_selected.connect(func(_d, idx): _sel.append(idx))
	_check("setup: a world generated", _bridge.has_world)

	var listed := {}
	for k: Dictionary in _bridge.landmark_kinds():
		listed[String(k["key"])] = bool(k.get("buildable", false))
	for key in ["temple", "tomb", "monument", "pilgrimage_site"]:
		_check("R1 %s is listed buildable" % key, listed.get(key, false))

	# A recorded past: year 0 as generated, a battle drawn 10-20 near the first settlement, the cursor at year 30.
	_bridge.civ_add_year(0)
	_bridge.civ_add_year(30)
	# The field (chosen below, after a first pass has placed the landmarks it must keep clear of) is fought between every
	# faction the world has, so whoever owned that cell in year 0 is a side and holds it.
	await _bridge.landmark_run()
	await _frames(6)
	# 2026-12-06 (R4): the field is the claimed land cell farthest from every settlement and every placed landmark (a
	# 6-cell lattice), so its Monument tests the shared CELL (the Monument on its Historic battlefield) and not a town's
	# pin beside it. CL-5 fought it on the first Tomb's cell, 3 km from a capital, and every Tomb lies 2-8 km from its city:
	# that city's pin (ranked above every landmark class) thins every pin on the cell at x4 by the declutter's ordinary
	# rule, heads overlapping, and they part from x16 (measured 2026-12-06, logged by `_log_neighbours`).
	var bx := 0.0
	var by := 0.0
	var best := -1.0
	var marks: Array = []
	for st0: Dictionary in _bridge.settlements():
		marks.append(Vector2(float(st0["x"]), float(st0["y"])))
	for l0: Dictionary in _bridge.landmarks():
		marks.append(Vector2(float(l0["x"]), float(l0["y"])))
	var gw: int = _bridge.world_gen.get_width() if _bridge.world_gen.has_method("get_width") else 512
	var gh: int = _bridge.world_gen.get_height() if _bridge.world_gen.has_method("get_height") else 328
	for cy in range(6, gh - 6, 6):
		for cx in range(6, gw - 6, 6):
			var smp: Dictionary = _bridge.sample_cell(cx, cy)
			if not smp.has("controlling_faction") or String(smp.get("water", "land")) != "land":
				continue
			var near := INF
			for m: Vector2 in marks:
				near = minf(near, m.distance_to(Vector2(cx, cy)))
			if near > best:
				best = near
				bx = float(cx)
				by = float(cy)
	ctx.log("   field cell %d,%d, %.0f cells from the nearest settlement or landmark" % [bx, by, best])
	var sides := []
	for st: Dictionary in _bridge.settlements():
		var f := int(st.get("faction", 0))
		if f > 0 and not f in sides:
			sides.append(f)
	var added: Dictionary = _bridge.conflict_add({"name": "Field of Drive", "kind": "battle", "start_year": 10, "end_year": 20,
		"sides": sides, "outcome": "", "points": PackedVector2Array([Vector2(bx, by)])})
	_check("setup: the battle was drawn", bool(added.get("ok", false)), str(added))

	ctx.log("   timeline years %s, cursor %d; battle at %.0f,%.0f sides %s" % [str(_bridge.world_gen.get_civ_timeline_years()),
		_bridge.world_gen.get_civ_year(), bx, by, str(sides)])
	var run_reply: Dictionary = await _bridge.landmark_run()
	await _frames(10)
	var lms: Array = _bridge.landmarks()
	var by_kind := {}
	for j in lms.size():
		var k := String(lms[j]["kind"])
		if not by_kind.has(k):
			by_kind[k] = []
		by_kind[k].append(j)
	for f: Dictionary in run_reply.get("funnels", []):
		if String(f["kind"]) in ["temple", "tomb", "monument", "pilgrimage_site"]:
			ctx.log("   funnel %s: candidates %d placed %d limit %s" % [f["kind"], f["candidates"], f["placed"], f["limit"]])
	for key in ["temple", "tomb", "monument"]:
		_check("R2 %s placed at least once" % key, by_kind.has(key), "placed %d" % by_kind.get(key, []).size())
	ctx.log("   pilgrimage sites placed: %d" % by_kind.get("pilgrimage_site", []).size())
	for j in lms.size():
		var k := String(lms[j]["kind"])
		if k in ["temple", "tomb", "monument", "pilgrimage_site"]:
			ctx.log("   %s @%d,%d label=%s figure=%s :: %s" % [k, lms[j]["x"], lms[j]["y"], lms[j].get("label", "-"),
				lms[j].get("figure", "-"), " | ".join(PackedStringArray(lms[j]["causal"]))])

	if DccTheme.is_phone():
		_app.set_phone_detent("peek")
	_app.viewport.reset_view()
	await _ctx.wait(1.0)
	await _shot("x1")
	for key in ["temple", "tomb"]:
		if by_kind.has(key):
			var l: Dictionary = lms[by_kind[key][0]]
			await _zoom_to(4.0, float(l["x"]), float(l["y"]))
			await _shot("x4_%s" % key)

	for key in ["temple", "tomb", "monument", "pilgrimage_site"]:
		if not by_kind.has(key):
			continue
		# R4 (2026-12-06): a Monument and a Pilgrimage site share a cell with the landmark they read (the Historic battlefield,
		# the Temple or Shrine), and the declutter used to hide one of the two at every zoom. Now the SAME landmark must be
		# drawn (not hidden) and picked at its own drawn head at the zooms in `must`, and the real tap is made at x16. The
		# Monument (on the remote field, nothing else near) must hold at x4 AND x16. A Pilgrimage site always stands among
		# the towns that travel to it, whose pins outrank a cultural landmark (Ruling FF) and thin it at x4 by the ordinary
		# rule (measured 2026-12-06 on both worlds, `_log_neighbours` names the town), so it must hold at x16 and x4 is
		# logged. The other kinds keep CL-5's rule: the first one the overlay picks at x4, else x16, else x64.
		var overlay_kind: bool = key == "monument" or key == "pilgrimage_site"
		var zooms: Array = [4.0, 16.0] if overlay_kind else [4.0, 16.0, 64.0]
		var must: Array = [4.0, 16.0] if key == "monument" else ([16.0] if key == "pilgrimage_site" else [])
		var l: Dictionary = {}
		var at := Vector2(-1, -1)
		var target := -1
		var tried := 0
		for j in by_kind[key]:
			var held := 0
			for z in zooms:
				if DccTheme.is_phone():
					_app.set_phone_detent("peek")
				await _zoom_to(z, float(lms[j]["x"]), float(lms[j]["y"]))
				var head := _drawn_head(j)
				var hidden: bool = _ov._lm_hidden(j, _ov._displayed_rect())
				var pick: int = -2 if head.x < 0.0 else int(_ov._pick_mark(head, _ov._interior_rect(_ov._displayed_rect()), _ov._displayed_rect())["l"])
				if overlay_kind:
					ctx.log("   %s #%d at x%d: hidden %s, pick at its drawn head %d, tilt %.2f" % [key, j, int(z), str(hidden), pick,
						float(_ov._tilt_lm(j, _ov._displayed_rect()))])
					if hidden:
						_log_neighbours(j)
				# Rule 3 is about the PAIR: every landmark on this cell (the Historic battlefield, the Temple) is drawn too. With
				# the rule gone the walk keeps one of them, which can be this one (the mutant showed it), so this is the check.
				var mates := 0
				var mates_hidden := 0
				for o in _ov._landmarks.size():
					var od: Dictionary = _ov._landmarks[o]
					if o != j and int(od["x"]) == int(lms[j]["x"]) and int(od["y"]) == int(lms[j]["y"]) and _ov._landmark_shown(od):
						mates += 1
						if _ov._lm_hidden(o, _ov._displayed_rect()):
							mates_hidden += 1
				if overlay_kind:
					ctx.log("     its cell holds %d other landmark(s), %d hidden" % [mates, mates_hidden])
				if overlay_kind and (mates == 0 or mates_hidden > 0):
					hidden = true   ## the pair is the point; a lone or half-shown cell does not count
				if not hidden and pick == j:
					if z in must:
						held += 1
					if not overlay_kind or held == must.size():
						at = _ov.get_global_transform_with_canvas() * head
						break
			tried += 1
			if at.x >= 0.0:
				target = j
				l = lms[j]
				break
		if overlay_kind:
			_check("R4 %s: drawn and picked at its own head at %s" % [key, " and ".join(must.map(func(z): return "x%d" % int(z)))],
				target >= 0, "%d tried" % tried)
			if target >= 0:
				await _shot("x16_%s" % key)
				if key == "pilgrimage_site":
					await _icon_styles(target, at)
		else:
			_check("R3 %s: an uncontested one to tap" % key, target >= 0)
		if target < 0:
			continue
		# Up to three presses until this landmark is the one selected (a user clicks again): seen on desktop
		# 2026-12-06, a synthetic click after a zoom sometimes reaches no handler (no `landmark_selected` at all).
		# On a touch form a tap selects and a HOLD opens the card ("Tap selects · hold opens the card").
		for attempt in 3:
			_sel.clear()
			# Aimed at the pin as drawn NOW: a press that selected another pin forces it kept (the declutter's always-keep set),
			# which can re-lay a fan of pins on one cell (seen on the tablet, 483920: a Spring, its Shrine and the Pilgrimage
			# site), so the head a user aims at moves.
			var h_now := _drawn_head(target)
			if h_now.x >= 0.0:
				at = _ov.get_global_transform_with_canvas() * h_now
			await _tap(at)
			await _ctx.wait(0.8)
			ctx.log("   %s: press %d selected %s (want %d)" % [key, attempt + 1, str(_sel), target])
			if not _sel.is_empty() and int(_sel.back()) == target:
				break
		_check("R3 %s: a press selected it" % key, not _sel.is_empty() and int(_sel.back()) == target, str(_sel))
		var key_s := "%s@%d,%d" % [key, int(l["x"]), int(l["y"])]
		var link_name := ""
		for n: Dictionary in _bridge.landmark_names():
			if String(n["key"]) == key_s:
				link_name = String(n["name"])
		var first := String(l["causal"][0])
		if _touch:
			# The long press opens the card: the tablet's ContextCard, the phone's peek sheet.
			await _hold(at)
			await _ctx.wait(0.8)
		var texts: Array = DriveCtx.dump_ui(_ctx, "").map(func(e): return str(e["text"]))
		# R5: the card heads the landmark by its link name (the Rename row's name), never "(unnamed) · landmark".
		if DccTheme.is_phone():
			var title: String = _app._phone_menu.peek_title_text()
			_check("R5 %s: the hold card's title is its link name '%s'" % [key, link_name], link_name != "" and title == link_name, title)
		else:
			_check("R5 %s: the card heads it '%s · landmark'" % [key, link_name],
				link_name != "" and texts.any(func(t): return String(t).contains("%s · landmark" % link_name)),
				str(texts.filter(func(t): return String(t).contains("· landmark"))))
		_check("R5 %s: no '(unnamed) · landmark' on screen" % key, not texts.any(func(t): return String(t).contains("(unnamed) · landmark")))
		await _shot("card_%s" % key)
		if DccTheme.is_phone():
			# R6: the hold card's first chip opens the right sheet's Landmark section: kind, class, the whole chain.
			var why := _find_entry("Why it is here")
			_check("R6 %s: the hold card offers 'Why it is here'" % key, not why.is_empty() and String(why["class"]) == "Button",
				str(_app._phone_menu.peek_chip_labels()))
			if why.is_empty():
				await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
				await _ctx.wait(0.6)
				continue
			var wr: Array = why["rect"]
			_check("R6 %s: the chip meets the 44 dp floor on both axes (%.0f x %.0f px, unit %.3f)" % [key, wr[2], wr[3], _unit()],
				wr[2] >= 44.0 * _unit() - 0.5 and wr[3] >= 44.0 * _unit() - 0.5)
			await _tap(_entry_centre(why))
			await _ctx.wait(1.0)
			var shown := String(l.get("label", _app.right_dock_ctrl._landmark_label(key)))
			var chain: Array = Array(l["causal"])
			# Every line is in the open sheet (a tall chain scrolls: lines below the fold are in the sheet's scroller, drawn
			# when scrolled to), and the first, the cause, is on screen as the sheet opens.
			var dock_texts := _texts_under(_app.right_dock)
			var lines_ok := 0
			for n in chain.size():
				var want := "%d. %s" % [n + 1, String(chain[n])]
				if dock_texts.any(func(t): return String(t).contains(want.substr(0, 40))):
					lines_ok += 1
			_check("R6 %s: the open sheet holds every line of the chain (%d of %d)" % [key, lines_ok, chain.size()],
				bool(_app._right_sheet_open) and chain.size() > 0 and lines_ok == chain.size())
			_check("R6 %s: the cause is on screen, '1. %s'" % [key, first.substr(0, 50)],
				not DriveCtx.dump_ui(_ctx, ("1. " + first).substr(0, 40)).is_empty())
			_check("R6 %s: the sheet shows its kind '%s' and its class '%s'" % [key, shown, String(l["class"]).capitalize()],
				not _texts_with(shown).is_empty() and not _texts_with(String(l["class"]).capitalize()).is_empty()
				and not _texts_with("Why it is here").is_empty())
			await _shot("sheet_%s" % key)
			_app.phone_hide_right_sheet()
			await _ctx.wait(0.4)
			continue
		if _touch:
			await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
			await _ctx.wait(0.6)
			await _close_ring()
			continue
		var shown2 := String(l.get("label", _app.right_dock_ctrl._landmark_label(key)))
		var chain_line := "1. " + first
		var hits := _texts_with(first.substr(0, 40))
		_check("R3 %s: the card shows the chain's first line" % key, hits.any(func(t): return String(t).contains(chain_line.substr(0, 40))),
			"want '%s' got %s; card lines %s" % [chain_line.substr(0, 60), str(hits.slice(0, 3)), str(_texts_with("1. ").slice(0, 3))])
		_check("R3 %s: the card shows its label '%s'" % [key, shown2], not _texts_with(shown2).is_empty())
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.4)
	ctx.log("raised landmarks drive (%s): %d failure(s)" % [_form, _fails])


## The drawn head of landmark pin `j` on the canvas the overlay draws in (its local space): the tip at its cell, lifted and
## tilted as Ruling FA lays it out (`PinMarker.geometry`, the shape `hit_styled` tests), or (-1, -1) off the interior.
## R7 (Ruling IW Q9, owner pick A, 2026-12-06): the pilgrimage site at x16 shows its own picture (a path up a hill to a shrine,
## `icons/pins/{glyph,painted}/pilgrimage_site.png`) under the Icons and Painted marker styles, not the drawn pin. Measured as
## the pixels of a box round the drawn head that differ from the same box under the Pins style: the picture is a bigger, other
## head, so many differ, where a drawn pin (the file missing) changes nothing. A positive control first: two frames of the Pins
## style differ in almost no pixel, so a nonzero diff is the style and not a moving frame. Frames are saved (`icons`, `painted`)
## to open and look at. Restores the user's marker style when done; it must never leave the style changed.
func _icon_styles(j: int, head: Vector2) -> void:
	var prior: String = DccSettings.marker_style()
	var r: float = float(_ov._landmark_footprint(_ov._landmarks[j], false)[0])
	var half: float = maxf(r * 1.6, 24.0)
	var base: Image = await _style_frame("pins")
	var again: Image = await _style_frame("pins")
	var k: float = float(base.get_width()) / _app.get_viewport().get_visible_rect().size.x
	var box := Rect2i(Vector2i(((head - Vector2(half, half * 1.6)) * k).round()), Vector2i((Vector2(half * 2.0, half * 2.6) * k).round()))
	box = box.intersection(Rect2i(Vector2i.ZERO, base.get_size()))
	var ctrl := _diff(base, again, box)
	_check("R7 pilgrimage_site: control, two frames of the Pins style differ in almost no pixel (%d px)" % ctrl,
		box.size.x > 8 and box.size.y > 8 and ctrl < 40)
	for style in ["icons", "painted"]:
		var img: Image = await _style_frame(style)
		var n := _diff(base, img, box)
		_check("R7 pilgrimage_site: under '%s' the head is its own picture, not the drawn pin (%d px differ)" % [style, n], n >= 300)
		if _shots != "":
			img.save_png("%s/%s_x16_pilgrimage_site_%s.png" % [_shots, _form, style])
			var crop: Image = img.get_region(box)   ## the drawn head alone, 4x, so the picture can be judged
			crop.resize(crop.get_width() * 4, crop.get_height() * 4, Image.INTERPOLATE_NEAREST)
			crop.save_png("%s/%s_x16_pilgrimage_site_%s_head.png" % [_shots, _form, style])
	DccSettings.set_marker_style(prior)
	_app.viewport.refresh_annotations()
	await _ctx.wait(0.6)


func _style_frame(style: String) -> Image:
	DccSettings.set_marker_style(style)
	_app.viewport.refresh_annotations()
	await _ctx.wait(1.0)
	return await _ctx.frame(4096)


## Pixels in `box` whose colour differs by more than 40 (of 255) in any channel between two frames of one size.
func _diff(a: Image, b: Image, box: Rect2i) -> int:
	var n := 0
	for y in range(box.position.y, box.end.y):
		for x in range(box.position.x, box.end.x):
			var ca := a.get_pixel(x, y)
			var cb := b.get_pixel(x, y)
			if absf(ca.r - cb.r) > 0.157 or absf(ca.g - cb.g) > 0.157 or absf(ca.b - cb.b) > 0.157:
				n += 1
	return n


func _drawn_head(j: int) -> Vector2:
	var rect: Rect2 = _ov._displayed_rect()
	var lm: Dictionary = _ov._landmarks[j]
	var tip: Vector2 = _ov._cell_to_screen(Vector2(float(lm["x"]), float(lm["y"])), rect)
	if not _ov._interior_rect(rect).has_point(tip):
		return Vector2(-1, -1)
	var ang: float = _ov._tilt_lm(j, rect)
	var r: float = float(_ov._landmark_footprint(lm, false)[0])
	var g: Dictionary = _ov.PinMarker.geometry(_ov.PinMarker.lifted_tip(tip, ang, _ov._lift_lm(j, rect)), r, ang)
	return g["head"]


## The phone's UI unit, canvas px per reference px: the scale the peek sheet sizes its chips by (`PhoneMenu._scale`, the
## shell's phone scale), so "44 dp" is 44 x this. Called on the phone only.
func _unit() -> float:
	return float(_app._phone_menu._scale)


## Diagnosis for a hidden pin: every drawn landmark and settlement pin whose head is within 4 of its radii, with its rank
## inputs, so a log says what thinned it (a pin on its own cell, a town, a higher class).
func _log_neighbours(j: int) -> void:
	var rect: Rect2 = _ov._displayed_rect()
	var canon := Rect2(Vector2.ZERO, rect.size)
	var lm: Dictionary = _ov._landmarks[j]
	var r: float = _ov._landmark_pin_r(lm)
	var tip: Vector2 = _ov._cell_to_screen(Vector2(float(lm["x"]), float(lm["y"])), canon)
	_ctx.log("     #%d %s class %s importance %.2f cell %d,%d r %.1f" % [j, lm["kind"], lm.get("class", "?"), float(lm.get("importance", 0.0)), lm["x"], lm["y"], r])
	for i in _ov._landmarks.size():
		var o: Dictionary = _ov._landmarks[i]
		var ot: Vector2 = _ov._cell_to_screen(Vector2(float(o["x"]), float(o["y"])), canon)
		if i != j and ot.distance_to(tip) < 4.0 * r:
			_ctx.log("     near lm #%d %s class %s cell %d,%d dist %.1f hidden %s" % [i, o["kind"], o.get("class", "?"), o["x"], o["y"],
				ot.distance_to(tip), str(_ov._lm_hidden(i, rect))])
	for i in _ov._settlements.size():
		var s: Dictionary = _ov._settlements[i]
		var st: Vector2 = _ov._settle_pos(s, canon)
		if st.distance_to(tip) < 4.0 * r:
			_ctx.log("     near settlement #%d %s %s dist %.1f thinned %s" % [i, s.get("name", "?"), _ov._settle_display_kind(s),
				st.distance_to(tip), str(_ov._settlement_declutter_hidden(i, rect))])


## The text of every Label and RichTextLabel visible in the tree under `root` (on screen or scrolled away inside it).
func _texts_under(root: Node) -> Array:
	var out: Array = []
	var stack: Array = [root]
	while not stack.is_empty():
		var n: Node = stack.pop_back()
		if n is CanvasItem and not (n as CanvasItem).is_visible_in_tree():
			continue
		if n is Label:
			out.append((n as Label).text)
		elif n is RichTextLabel:
			out.append((n as RichTextLabel).get_parsed_text())
		stack.append_array(n.get_children(true))
	return out
