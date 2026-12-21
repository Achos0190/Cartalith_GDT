extends Node
## Pin rings, the Ruling FA follow-up (2026-11-16): a fan of more than four pins on ONE place stands on outer rings (a pin on a stalk, `PinMarker.fan_layout`),
## a knot up to `FAN_PIN_MAX` fans instead of staying upright, and two fans that would reach each other merge into one layout.
## Windowed (refuses --headless), under a wiped user directory (`APPDATA=<empty dir>`), a throw-away vault in TEMP.
##
##   Godot_v4.7.2-stable_win64_console.exe --path . _fanring_probe.tscn -- --vp 1600x1000 --out <dir> [--tag after]
##   ... -- --vp 1080x2340 --density 2.8125 --force-touch --out <dir>      (the phone)
##
## Legs. U: `fan_layout` as a pure function (literal ring lifts and degrees; 2, 3, 4 unchanged from Ruling FA; a knot of
## `FAN_PIN_MAX` fans and one more stays upright; two stacks 4 head radii apart merge and clear). M: on the map, N = 2, 3, 5, 8,
## 12 and 20 POIs on ONE place, then two fans of 12 side by side: the heads of one fan clear one another, each head picks its own
## POI through the four pick paths, every tip is its true place, the stalk is drawn (M2: the overlay's leader pass on a probe
## canvas; M3: the real map draw's stalks in the framebuffer, where two fans 7 radii apart tilt one across open map). V: the
## same in the City Viewer. T: a press on a POI head drawn over a settlement pin picks the POI (Ruling EW item 4 amended,
## owner 2026-12-21: the mark drawn on top wins). T2: the rest of that rule (landmark, icon, settlement pad, a town drawn as a
## layout, the hovered pin's size; mutants in `_leg_t2`'s doc).
## Heads clear = centre distance over the radii sum at least `CLEAR` (1.0 = heads touch, none overlap); between two fans `NEAR`
## (0.75 = overlap under a quarter, `FAN_OVERLAP_KEEP`). Exit 0 = held, 1 = a check failed, 2 = could not run.
## Run it against the commit before pin rings (FA follow-up) (`--tag before`): it only prints the geometry and takes the frames then.

const CLEAR := 1.0
## Leg M3: host px a pin's footprint is grown by before a stalk pixel counts as clear of it (outline 1-2 px plus antialiasing;
## a labelled judgement), and how much darker than the bare map a clear stalk pixel's 3 x 3 must read (the stalk's core is
## near-black on a light map; terrain noise between two grabs of one view is 0). Labelled judgements.
const M3_PAD := 4.0
const M3_DARKER := 0.25
const NEAR := 0.75
const Pin := preload("res://shell/pin_marker.gd")

var app: Node
var _vp: SubViewport
var _bridge
var _ov: Control
var _touch := false
var _checks := 0
var _fails := 0
var _root := ""
var _out := ""
var _ids := {}
var _tag := "after"
var _legs := "umvt"   ## which legs run: u (pure), m (map), v (viewer), t (drawn on top: leg T, then T2); the mutant runs pick the cheapest that sees the mutant
var _quick := false   ## mutant runs: fewer cases (5 and 12 pins, one pair of fans)
var _before := false   ## the code under test has no `fan_layout` (the commit before pin rings (FA follow-up)): geometry only


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _ok(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("FANR %s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _p(s: String) -> void:
	print("FANR %s" % s)


func _write(path: String, text: String) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var f := FileAccess.open(path, FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _finish() -> void:
	DccSettings.set_marker_style("pins")
	_p("---- %d checks, %s ----" % [_checks, "PASS" if _fails == 0 else "%d FAILED" % _fails])
	get_tree().quit(1 if _fails > 0 else 0)


# ---- events ------------------------------------------------------------------------------------------------------

func _host(local: Vector2) -> Vector2:
	return _ov.get_global_transform_with_canvas() * local


func _press_at(at: Vector2, down: bool) -> void:
	if _touch:
		## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
		var em := InputEventMouseButton.new()
		em.button_index = MOUSE_BUTTON_LEFT
		em.pressed = down
		em.position = at
		em.global_position = at
		em.device = InputEvent.DEVICE_ID_EMULATION
		em.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
		_vp.push_input(em)
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = down
		t.position = at
		_vp.push_input(t)
	else:
		var mm := InputEventMouseMotion.new()
		mm.position = at
		mm.global_position = at
		_vp.push_input(mm)
		var ev := InputEventMouseButton.new()
		ev.button_index = MOUSE_BUTTON_LEFT
		ev.pressed = down
		ev.position = at
		ev.global_position = at
		ev.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
		_vp.push_input(ev)


func _click_host(at: Vector2) -> void:
	_press_at(at, true)
	await _frames(2)
	_press_at(at, false)
	await _frames(6)


func _click(local: Vector2) -> void:
	await _click_host(_host(local))


func _hold(local: Vector2) -> void:
	var at := _host(local)
	_press_at(at, true)
	await get_tree().create_timer(0.8).timeout
	await _frames(3)
	_press_at(at, false)
	await _frames(8)


func _tap_it(local: Vector2) -> void:
	var at := _host(local)
	_press_at(at, true)
	await _frames(3)
	_press_at(at, false)
	await _frames(10)


# ---- readouts ----------------------------------------------------------------------------------------------------

func _card():
	var b = app.get("context_broker")
	return b.card if b != null else null


func _card_open() -> bool:
	var c = _card()
	return c != null and c.visible


func _close_card() -> void:
	var c = _card()
	if c != null and c.visible:
		c.hide()
	var br = app.get("context_broker")
	if br != null and br.ring_is_open():
		br.ring_close()
	var pm = app.get("_phone_menu")
	if pm != null and pm.peek_card_is_open():
		pm._dismiss_peek_card()
	if app.get("element_chips") != null:
		app.element_chips.hide_chips()
	if DccTheme.is_phone():
		app.phone_hide_right_sheet()
		app._close_all_phone_overlays()
	_ov._touch_ring_active = false
	_ov._touch_swallow_up = false
	_ov._sample_pin = {}
	await _frames(3)


func _card_texts() -> Array:
	var out: Array = []
	var c = _card()
	if c != null:
		for r in c.drawn_rows():
			out.append("%s|%s" % [String(r.get("kind", "")), String(r.get("text", ""))])
	return out


func _find_row(kind: String, prefix: String) -> Variant:
	var c = _card()
	if c == null:
		return null
	for r in c.drawn_rows():
		if String(r.get("kind", "")) == kind and String(r.get("text", "")).begins_with(prefix):
			return r
	return null


func _action_ids() -> Array:
	var out: Array = []
	for r in app.context_broker.last_actions:
		out.append(String((r as Dictionary).get("id", "")))
	return out


func _action(id: String) -> Variant:
	for r in app.context_broker.last_actions:
		if String((r as Dictionary).get("id", "")) == id:
			return r
	return null


func _vault_rows() -> Array:
	var out: Array = []
	for r in app.context_broker.last_actions:
		if String((r as Dictionary).get("section", "")) == "note":
			out.append(r)
	return out


func _pixel(local: Vector2) -> Color:
	await _frames(4)
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	var at := _host(local)
	return img.get_pixelv(Vector2i(clampi(int(at.x), 0, img.get_width() - 1), clampi(int(at.y), 0, img.get_height() - 1)))


func _shot(name: String) -> void:
	if _out == "":
		return
	await _frames(3)
	await RenderingServer.frame_post_draw
	_vp.get_texture().get_image().save_png(_out.path_join(name))
	_p("shot %s" % name)


## A close-up of the framebuffer around overlay-local `centre` (a square of `half` px each way), enlarged 4x with nearest
## filtering, so the heart and the fan can be looked at. Writes nothing when `--out` was not given.
func _crop_shot(name: String, centre: Vector2, half: float, is_host: bool = false) -> void:
	if _out == "":
		return
	await _frames(3)
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	var at := centre if is_host else _host(centre)
	var rect := Rect2i(int(at.x - half), int(at.y - half), int(half * 2.0), int(half * 2.0)).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	var crop := img.get_region(rect)
	crop.resize(crop.get_width() * 4, crop.get_height() * 4, Image.INTERPOLATE_NEAREST)
	crop.save_png(_out.path_join(name))
	_p("shot %s" % name)


func _is_white(c: Color) -> bool:
	return c.r > 0.92 and c.g > 0.9 and c.b > 0.86


func _is_orange(c: Color) -> bool:
	return c.r > 0.85 and c.g > 0.42 and c.g < 0.7 and c.b < 0.35


## The pin of POI `index` in the overlay's CURRENT layout: `{tip, head, r}` in overlay-local px.
func _pin(index: int) -> Dictionary:
	var pd: Dictionary = _bridge.poi_get(index)
	var tip: Vector2 = _ov._point_to_screen(Vector2(float(pd["x"]), float(pd["y"])), _ov._displayed_rect())
	var r: float = _ov._poi_pin_r()
	return {"tip": tip, "head": tip + Vector2(0.0, -Pin.STEM_RATIO * r), "r": r}


func _undo_n() -> int:
	return (_bridge.undo_ledger() as Array).size()


# ---- run ---------------------------------------------------------------------------------------------------------

func _ready() -> void:
	var vp_size := Vector2i(1600, 1000)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--vp":
			var wh := String(args[i + 1]).split("x")
			vp_size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a == "--density":
			i += 2
		elif a == "--out":
			_out = String(args[i + 1])
			i += 2
		elif a == "--legs":
			_legs = String(args[i + 1])
			i += 2
		elif a == "--quick":
			_quick = true
			i += 1
		elif a == "--tag":
			_tag = String(args[i + 1])
			i += 2
		elif a == "--force-touch":
			_touch = true
			i += 1
		else:
			_p("ABORT unknown argument %s" % a)
			get_tree().quit(2)
			return
	if DisplayServer.get_name() == "headless":
		_p("ABORT run windowed")
		get_tree().quit(2)
		return
	var wd := get_tree().create_timer(900.0)
	wd.timeout.connect(func():
		_p("WATCHDOG")
		get_tree().quit(3))
	if FileAccess.file_exists(VaultStore.PATH):
		DirAccess.remove_absolute(ProjectSettings.globalize_path(VaultStore.PATH))
	_vp = SubViewport.new()
	_vp.size = vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	if app.get("open_project_dialog") != null:
		app.open_project_dialog.hide()
	await _frames(4)
	_vp.notification(Node.NOTIFICATION_VP_MOUSE_ENTER)
	_bridge = app.bridge
	_bridge.generate({"seed": 1200, "width_km": 1200.0, "grid_w": 512, "grid_h": 384,
		"archetype": "", "villages": true, "sea_level": 0.42})
	while _bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(0.8).timeout
	if not _bridge.has_world:
		_ok("a world generated", false)
		_finish()
		return
	_ov = app.viewport.overlay
	await _bridge.landmark_run()
	await _frames(6)
	var t0 := Time.get_ticks_msec()
	while app.busy_overlay != null and app.busy_overlay.visible and Time.get_ticks_msec() - t0 < 30000:
		await _frames(10)
	await _frames(20)
	if DccTheme.is_phone():
		app.element_chips.hide_chips()
		app._close_all_phone_overlays()
		await _frames(10)
	DccSettings.set_marker_style("pins")
	await _run()
	_finish()


## Screen-space candidate spots (overlay-local) clear of every settlement and landmark, whose tip AND head are on the plate
## and inside the visible band. `n` of them, spread out. `offsets` (overlay px): every tip the caller will stand at, relative to
## the spot; each must pass the same clearance, so a second fan placed beside the first (the two-fan case) is clear too.
## Must never test only the spot itself for a case that places pins elsewhere: a settlement pin under a fan placed off the spot
## takes `_pick_mark` by the app's nearest-anchor rule (Ruling EW item 4), and that is not what leg M pins (tablet red,
## 2026-12-21: settlement 20 under the right fan of "two fans of 12", which was placed 4 and 7 radii right of an unchecked spot).
func _free_spots(n: int, clear_r: float = 5.0, offsets: Array = [Vector2.ZERO]) -> Array:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var band: Rect2 = (app.viewport as Control).get_global_rect().grow(-90)
	if DccTheme.is_phone():
		band = Rect2(80.0, 330.0, float(_vp.size.x) - 160.0, 700.0)
	var r: float = _ov._poi_pin_r()
	var clear_px := r * clear_r   ## the fan probe asks for 12: a fan of 20 reaches 8 radii, and a landmark's own pin under it is a different overlap (see _leg_m)
	var others: Array = []
	for s in _bridge.settlements():
		others.append(_ov._cell_to_screen(Vector2(float((s as Dictionary)["x"]), float((s as Dictionary)["y"])), rect))
	for lm in (_bridge.landmarks() if _ov._landmarks_visible else []):   ## a hidden layer takes no room (leg M hides it)
		others.append(_ov._cell_to_screen(Vector2(float((lm as Dictionary)["x"]), float((lm as Dictionary)["y"])), rect))
	var out: Array = []
	var step := r * 9.0
	var y := interior.position.y + step
	while y < interior.end.y - step and out.size() < n * 12:
		var x := interior.position.x + step
		while x < interior.end.x - step:
			var near := false
			for off in offsets:
				var tip: Vector2 = Vector2(x, y) + (off as Vector2)
				var head := tip + Vector2(0.0, -Pin.STEM_RATIO * r)
				if not (interior.has_point(tip) and interior.has_point(head) and band.has_point(_host(tip)) and band.has_point(_host(head))):
					near = true
				for o in others:
					if (o as Vector2).distance_to(tip) < clear_px or (o as Vector2).distance_to(head) < clear_px:
						near = true
						break
				if near:
					break
			if not near:
				out.append(Vector2(x, y))
			x += step
		y += step
	var picked: Array = []
	if out.is_empty():
		return picked
	var stride := maxi(1, out.size() / n)
	for k in n:
		picked.append(out[mini(k * stride, out.size() - 1)])
	return picked

func _picks_poi(p: Vector2, idx: int) -> Array:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var a: bool = int(_ov._hit_test_poi(p, interior, rect)[0]) == idx
	var b := false
	for h in _ov.hits_at(p):
		if String((h as Dictionary)["kind"]) == "poi" and int((h as Dictionary)["id"]) == idx:
			b = true
	var c: bool = int(_ov._pick_mark(p, interior, rect)["p"]) == idx
	var d: bool = String(_ov.marker_at(p).get("kind", "")) == "poi" and int(_ov.marker_at(p).get("id", -1)) == idx
	return [a, b, c, d]




## Host pixels per overlay-local px: 1 on the desktop, the phone's UI multiplier there (a crop sized in local px is too tight otherwise).
func _hs() -> float:
	return maxf(0.01, (_host(Vector2(1.0, 0.0)) - _host(Vector2.ZERO)).x)


func _form() -> String:
	return ("phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")) + ("_touch" if _touch else "_desk")


## The drawn head centre and head radius of a pin whose true tip is `tip`, tilted `ang` and lifted `lift`: the same arithmetic
## `PinMarker.draw` and `hit_styled` use (`lifted_tip`, `shape`), written out so a wrong lift in either cannot hide.
func _head(tip: Vector2, ang: float, lift: float, r: float, kind: String) -> Array:
	var sh := Pin.shape(r, kind, DccSettings.marker_icon_set())
	var rh := float(sh["r"])
	var base := tip + Vector2(sin(ang), -cos(ang)) * lift
	return [base + Vector2(0.0, -float(sh["stem"]) * rh).rotated(ang), rh]


## The smallest centre distance over radii sum among `hs` (`[head, r]` pairs), and over pairs from different groups `grp`.
func _ratios(hs: Array, grp: Array) -> Array:
	var all := INF
	var cross := INF
	for a in hs.size():
		for b in range(a + 1, hs.size()):
			var q: float = ((hs[a][0] as Vector2).distance_to(hs[b][0] as Vector2)) / (float(hs[a][1]) + float(hs[b][1]))
			all = minf(all, q)
			if grp[a] != grp[b]:
				cross = minf(cross, q)
	return [all, cross]


## A probe-owned canvas that draws ONE `PinMarker.draw_stalk` and nothing else (leg S).
class StalkCanvas extends Control:
	var lift := 0.0
	func _draw() -> void:
		draw_rect(Rect2(Vector2.ZERO, size), Color.WHITE)
		(load("res://shell/pin_marker.gd") as GDScript).draw_stalk(self, Vector2(100.5, 150.5), 0.0, lift, 10.0, 1.0)


## A probe-owned canvas that runs the OVERLAY's own leader pass (`_draw_fan_leaders`: the circles' leaders and every outer-ring pin's
## stalk) onto white and nothing else, by lending the overlay this canvas as its `_cv` for the duration of one draw. No head is
## drawn, so no pin covers a stalk (leg M2).
class LeaderCanvas extends Control:
	var ov
	var rect := Rect2()
	var interior := Rect2()
	func _draw() -> void:
		draw_rect(Rect2(Vector2.ZERO, size), Color.WHITE)
		var was = ov._cv
		ov._cv = self
		ov._draw_fan_leaders(rect, interior)
		ov._cv = was


## Leg M2 (2026-12-20): the MAP's stalk call. Leg S pins the `draw_stalk` primitive and leg M's in-situ check cannot see a stalk in a
## dense fan (a stalk is drawn BEFORE every pin, so the pins' fills cover it: with the call off, M still passed), so neither pinned
## `map_overlay.gd`'s `PinMarker.draw_stalk(... poi_a ...)` call. This runs the overlay's own leader pass in isolation (a
## `LeaderCanvas` in a SubViewport the size of the overlay) and returns that image: with the heads gone, the ink at the middle of
## every lifted POI's stalk is the call's own. Mutant: comment out the `poi_a` `PinMarker.draw_stalk` line in `_draw_fan_leaders`
## (reds M2, not M or S).
func _leaders_only(rect: Rect2) -> Image:
	var sv := SubViewport.new()
	sv.size = Vector2i(int(_ov.size.x), int(_ov.size.y))
	sv.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(sv)
	var cv := LeaderCanvas.new()
	cv.size = _ov.size
	cv.ov = _ov
	cv.rect = rect
	cv.interior = _ov._interior_rect(rect)
	sv.add_child(cv)
	await _frames(3)
	await RenderingServer.frame_post_draw
	var img := sv.get_texture().get_image()
	sv.queue_free()
	return img


## The settled framebuffer, as `_crop_shot` grabs it.
func _grab() -> Image:
	await _frames(3)
	await RenderingServer.frame_post_draw
	return _vp.get_texture().get_image()


## Leg M3's measure (2026-12-21, OUTSTANDING "No pixel check pins the overlay's stalk call"): the stalks as the REAL map draw puts
## them in the framebuffer. Leg M2 runs `_draw_fan_leaders` on a probe canvas, so it cannot see the overlay's own draw dropping
## the pass; leg M's in-situ walk finds no stalk pixel clear of the heads in a single-place fan (every head covers every stalk
## by design). Two fans 7 radii apart are tilted toward each other and an outer pin's stalk crosses open map (frame
## `fanr_after_map_*_two_7.png`), so this reads there. Where each stalk runs comes from the LAYOUT (the place's tip to
## `lifted_tip`, `_tilt_poi` / `_lift_poi`), never from a drawing, so a pass that draws nothing cannot also move the samples.
## `img` is the framebuffer with the POIs `ids` drawn, `bg` the same view with no POI. A sample (every half px along each
## lifted stalk, from 0.05 to 0.95 of its length) counts when it is clear of every pin (each POI's drawn footprint grown by
## `M3_PAD` host px, so an outline or its antialiasing is not read as stalk) and the map under it is light in `bg` (else ink
## cannot show); it is ink when the 3 x 3 round it in `img` is darker than `bg` there by `M3_DARKER`. Returns `[clear, ink]`.
## With the stalk call off, the clear samples show `bg`'s map, so ink falls to 0. Reads only; draws nothing.
func _stalk_in_frame(ids: Array, rect: Rect2, img: Image, bg: Image) -> Array:
	var r: float = _ov._poi_pin_r()
	var iset := DccSettings.marker_icon_set()
	var hs := _hs()
	var pins: Array = []
	for jdx in ids:
		var pj: Dictionary = _bridge.poi_get(jdx)
		pins.append([_ov._point_to_screen(Vector2(float(pj["x"]), float(pj["y"])), rect), _ov._tilt_poi(jdx, rect), _ov._lift_poi(jdx, rect), String(pj.get("kind", ""))])
	var clear := 0
	var ink := 0
	for pin in pins:
		var lift: float = pin[2]
		if lift <= 0.0:
			continue
		var tip: Vector2 = pin[0]
		var end: Vector2 = Pin.lifted_tip(tip, pin[1], lift)
		var steps := int(ceilf(lift * 2.0))
		for s in range(int(steps * 0.05), int(steps * 0.95) + 1):
			var lp := tip.lerp(end, float(s) / float(steps))
			var covered := false
			for other in pins:
				if Pin.hit_styled(other[0], r, lp, M3_PAD / hs, false, other[1], other[3], iset, other[2]):
					covered = true
					break
			if covered:
				continue
			var h := _host(lp)
			var q := Vector2i(int(h.x), int(h.y))
			if q.x < 1 or q.y < 1 or q.x >= img.get_width() - 1 or q.y >= img.get_height() - 1:
				continue
			var bl := bg.get_pixelv(q).get_luminance()
			if bl < 0.55:
				continue
			clear += 1
			var darkest := 1.0
			for dx in [-1, 0, 1]:
				for dy in [-1, 0, 1]:
					darkest = minf(darkest, img.get_pixelv(q + Vector2i(dx, dy)).get_luminance())
			if darkest < bl - M3_DARKER:
				ink += 1
	return [clear, ink]


## Leg S (2026-12-20): the stalk PRIMITIVE draws ink along its line. This is what pins "the stalk is drawn" now: the map's own
## stalk check (leg M) was found to pass with `draw_stalk` switched off, because a 20-pin fan leaves no point on a stalk clear of
## every head's dark outline, so it could never see the stalk (mutant: `if lift > 0.0:` -> `if false:` in `draw_stalk`, green on
## M 5..20 and red here). A lift of 40 px straight up from (100.5,150.5): the mid-point pixel (100,130) is ink; lift 0 draws nothing there.
func _leg_s() -> void:
	var sv := SubViewport.new()
	sv.size = Vector2i(200, 200)
	sv.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(sv)
	var cv := StalkCanvas.new()
	cv.size = Vector2(200.0, 200.0)
	sv.add_child(cv)
	var lums := []
	for lf in [40.0, 0.0]:
		cv.lift = lf
		cv.queue_redraw()
		await _frames(3)
		await RenderingServer.frame_post_draw
		var img := sv.get_texture().get_image()
		lums.append(img.get_pixel(100, 130).get_luminance())
	sv.queue_free()
	_ok("S the stalk primitive inks its line (lift 40: luminance %.2f at mid-stalk)" % lums[0], lums[0] < 0.3)
	_ok("S no lift, no stalk (lift 0: luminance %.2f at the same point)" % lums[1], lums[1] > 0.9)


func _run() -> void:
	_before = not _ov.has_method("_lift_poi")
	_p("FORM %s at %s touch=%s tag=%s before=%s" % [_form(), _vp.size, _touch, _tag, str(_before)])
	app.arm_tool("inspect")
	await _frames(4)
	if not _before and "u" in _legs:
		_leg_u()
		await _leg_s()
	if "m" in _legs:
		await _leg_m()
	if not _before and "t" in _legs:
		await _leg_t()
		await _leg_t2()   ## before V: the City Viewer leg leaves the map's input in its own state (T4's control read no press after it)
	if "v" in _legs:
		await _leg_v()


## Leg T, Ruling EW item 4 as amended by the owner 2026-12-21 ("Pick what's drawn on top"): a press on a POI head drawn over
## a settlement pin picks the POI. The case is built so the OLD rule (nearest anchor, a tie to the older kind) would give it
## to the settlement: the press point is inside both drawn shapes (`_drawn_under`, no pad) AND the settlement's anchor is no
## farther from it than the POI's; both are asserted as controls, so the check cannot pass on a layout where the two rules
## agree. Then `_pick_mark`, `marker_at` and a real press (mouse or finger, `_press_at`) must all go to the POI: the press's
## `settlement_selected` must not name the settlement, and a press on the bare settlement first must (the listener's
## control). Mutant: `map_overlay.gd`'s `if _drawn_under("p", int(ph[0]), mouse, rect):` -> `if false:` (the old rule) reds T2-T4; `_drawn_under`'s POI test with its pad counted (`0.0` -> `1000.0`) reds T5's control (no point is then outside the head).
func _leg_t() -> void:
	print("== T. drawn on top ==")
	DccSettings.set_marker_style("pins")
	await _close_card()
	app.arm_tool("inspect")
	_clear_pois()
	var lm_was: bool = _ov._landmarks_visible
	_ov.set_landmarks_visible(false)   ## settlement and POI only: a landmark pin over either is a different pair
	app.viewport.refresh_annotations()
	await _frames(6)
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var band: Rect2 = (app.viewport as Control).get_global_rect().grow(-90)
	if DccTheme.is_phone():
		band = Rect2(80.0, 330.0, float(_vp.size.x) - 160.0, 700.0)
	var centre := band.get_center()
	var cands: Array = []
	var rows: Array = _bridge.settlements()
	for si in rows.size():
		var a: Vector2 = _ov._settle_pos(rows[si], rect)
		if interior.has_point(a) and band.has_point(_host(a)) and band.has_point(_host(a + Vector2(0.0, -40.0))):
			cands.append([_host(a).distance_to(centre), si])
	cands.sort()
	var found := {}
	var r: float = _ov._poi_pin_r()
	for c in cands.slice(0, 8):
		var si: int = int(c[1])
		var st: Dictionary = rows[si]
		var a: Vector2 = _ov._settle_pos(st, rect)
		_clear_pois()
		app.viewport.refresh_annotations()
		await _frames(4)
		## The settlement alone: a point inside its drawn pin that picks it (the listener's control below presses here).
		var own := Vector2(-1, -1)
		var stip: Vector2 = _settle_tip(st, si, rect)
		for k in range(1, 12):
			var q: Vector2 = stip + Vector2(sin(_ov._tilt_s(si, rect)), -cos(_ov._tilt_s(si, rect))) * float(k) * 2.0
			if _ov._drawn_under("s", si, q, rect) and int(_ov._pick_mark(q, interior, rect)["s"]) == si:
				own = q
		if own.x < 0.0:
			continue
		## Placements tried, in head radii from the town's tip: one POI just below it (its head on the town's stem), then a fan
		## of 12 beside it, whose outer-ring heads stand over the town's pin (the tablet case that found this, `_fanring` M).
		## A POI whose tip is inside the town's box is not drawn at this zoom (Ruling FC, `_poi_town_hidden`); the hit-test
		## clause below refuses such a case.
		var tries: Array = []
		for dy in [1.0, 1.5, 2.0, 2.5]:
			for dx in [-1.5, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5]:
				tries.append([1, Vector2(dx, dy)])
		for dx in [4.0, -4.0, 5.0, -5.0, 6.0, -6.0, 7.0, -7.0]:
			tries.append([12, Vector2(dx, 0.0)])
		for tr in tries:
			_clear_pois()
			var ids := _place(a + (tr[1] as Vector2) * r, int(tr[0]), "Over")
			app.viewport.refresh_annotations()
			await _frames(4)
			var stip2: Vector2 = _settle_tip(st, si, rect)
			for pid in ids:
				var pd: Dictionary = _bridge.poi_get(pid)
				var t: Vector2 = _ov._point_to_screen(Vector2(float(pd["x"]), float(pd["y"])), rect)
				var ang: float = _ov._tilt_poi(pid, rect)
				var lft: float = _ov._lift_poi(pid, rect)
				var h := _head(t, ang, lft, r, String(pd.get("kind", "")))
				var ptip: Vector2 = Pin.lifted_tip(t, ang, lft)
				for ox in [0.0, 0.4, -0.4, 0.7, -0.7]:
					for oy in [0.0, 0.4, -0.4, 0.7, -0.7]:
						var q: Vector2 = (h[0] as Vector2) + Vector2(ox, oy) * float(h[1])
						if int(_ov._hit_test_poi(q, interior, rect)[0]) == pid and _ov._drawn_under("p", pid, q, rect) \
								and _ov._drawn_under("s", si, q, rect) and q.distance_to(stip2) <= q.distance_to(ptip):
							found = {"si": si, "pid": pid, "q": q, "own": own, "name": String(st.get("name", "")), "pname": String(pd.get("name", "")), "n": int(tr[0])}
							break
					if not found.is_empty():
						break
				if not found.is_empty():
					break
			if not found.is_empty():
				break
		if not found.is_empty():
			break
	_ok("T0: a press point inside a POI head drawn over a settlement pin, which the old nearest-anchor rule gives the settlement", not found.is_empty())
	if found.is_empty():
		_clear_pois()
		_ov.set_landmarks_visible(lm_was)
		return
	var q: Vector2 = found["q"]
	var si2: int = found["si"]
	var pid2: int = found["pid"]
	_p("   settlement %d (%s) under POI %d of %d at %s" % [si2, found["name"], pid2, found["n"], str(q)])
	await _crop_shot("fanr_%s_top_%s.png" % [_tag, _form()], q, r * 6.0 * _hs())
	var pk: Dictionary = _ov._pick_mark(q, interior, rect)
	_ok("T1 control: the POI is drawn (not town-hidden) and the press point is inside both drawn shapes",
		not _ov._poi_town_hidden(pid2, rect) and int(_ov._hit_test_poi(q, interior, rect)[0]) == pid2
		and _ov._drawn_under("p", pid2, q, rect) and _ov._drawn_under("s", si2, q, rect))
	_ok("T2: _pick_mark gives the POI drawn on top, not the settlement under it (%s)" % str(pk), int(pk["p"]) == pid2 and int(pk["s"]) == -1)
	var m: Dictionary = _ov.marker_at(q)
	_ok("T3: marker_at (the click card's pick) is the POI (%s)" % str(m), String(m.get("kind", "")) == "poi" and int(m.get("id", -1)) == pid2)
	## T5: the other half of the rule: a press in the POI's hit PAD but outside its drawn head, on the settlement's drawn pin,
	## is not "drawn on top" for the POI, so the settlement keeps it (a pad is reach, not ink). Searched on rings just outside
	## the POI's head; where the forms' pads leave no such point the check says so and does not pass by default.
	var hq := _head(_ov._point_to_screen(Vector2(float(_bridge.poi_get(pid2)["x"]), float(_bridge.poi_get(pid2)["y"])), rect),
		_ov._tilt_poi(pid2, rect), _ov._lift_poi(pid2, rect), r, String(_bridge.poi_get(pid2).get("kind", "")))
	var padq := Vector2(-1, -1)
	for rad in [1.05, 1.15, 1.3, 1.5, 1.8]:
		for deg in range(0, 360, 10):
			var c2: Vector2 = (hq[0] as Vector2) + Vector2.from_angle(deg_to_rad(float(deg))) * float(hq[1]) * float(rad)
			if int(_ov._hit_test_poi(c2, interior, rect)[0]) == pid2 and not _ov._drawn_under("p", pid2, c2, rect) \
					and _ov._drawn_under("s", si2, c2, rect) and _ov._hit_test_settlement(c2, interior, rect) == si2:
				padq = c2
				break
		if padq.x >= 0.0:
			break
	_ok("T5 control: a point in the POI's pad only, on the settlement's drawn pin (%s)" % str(padq), padq.x >= 0.0)
	if padq.x >= 0.0:
		var pk5: Dictionary = _ov._pick_mark(padq, interior, rect)
		_ok("T5: a press in the POI's pad only does not take the pick by draw order: the settlement drawn there keeps it (%s)" % str(pk5), int(pk5["s"]) == si2)
	## A real press: the listener first sees a press on the settlement's own uncovered pin (control), then the press on the head.
	var sel_log: Array = []
	var cb := func(_d, i: int): sel_log.append(i)
	_ov.settlement_selected.connect(cb)
	var own_q: Vector2 = found["own"]
	await _close_card()
	if not _ov._drawn_under("p", pid2, own_q, rect):
		await _tap_it(own_q)
		await _close_card()
		_ok("T4 control: a real press on the settlement's uncovered pin selects it (%s)" % str(sel_log), sel_log.has(si2))
	else:
		_p("   T4 control skipped: the settlement's probe point is under the POI too")
	sel_log.clear()
	await _tap_it(q)
	_ok("T4: a real %s on the POI head does not select the settlement under it (%s)" % ["tap" if _touch else "click", str(sel_log)], not sel_log.has(si2))
	_ov.settlement_selected.disconnect(cb)
	await _close_card()
	_clear_pois()
	_ov.set_landmarks_visible(lm_was)
	app.viewport.refresh_annotations()
	await _frames(4)


## Leg T2, the rest of "pick what's drawn on top" (`d6bcc1c4`), added for the verifier's notes on it (2026-12-21): leg T
## above covers only a POI head over a settlement pin in the Pins style, so five mutants of `_pick_mark`/`_drawn_under`
## survived every pick probe. Each check below builds its case from the functions the app itself uses and asserts the
## controls (the old nearest-anchor rule would give the other answer; the point is where the check says it is), so none passes
## on a layout where the rules agree. T6: a POI head over a LANDMARK pin picks the POI (POIs are drawn after landmarks).
## T7: a press in a settlement's PAD but outside its drawn pin, with an icon's pad nearer, picks the icon (a pad is reach,
## not ink). T8: a town whose layout is drawn (`_urban_revealed`) gives up its pin, so its pin does not beat a nearer pad-only
## icon, while the same point un-revealed still picks the drawn pin (the control). T9: an icon drawn over a settlement's tip
## picks the icon. T10: the hovered settlement's shape is the larger one it is drawn as (`_settlement_pin_geom`, 1.5 `sc`).
## Mutants (`map_overlay.gd`, each a literal, run with `--legs t --quick`): the landmark clause moved ahead of the POI clause
## reds T6; the settlement shape with a 1000 px pad (`mouse, 0.0, false, _tilt_s(idx, rect)` -> `mouse, 1000.0, ...`) reds T7;
## the icon radius scaled to 0 (`<= _icon_radius(ic)` -> `<= 0.0`) reds T9; the revealed guard deleted reds T8; the hover
## growth deleted (`1.5 * sc if hover` -> `0.0`) reds T10.
func _leg_t2() -> void:
	print("== T2. drawn on top: landmark, icon, settlement pad, revealed town, hovered pin ==")
	DccSettings.set_marker_style("pins")
	await _close_card()
	app.arm_tool("inspect")
	_clear_pois()
	var lm_was: bool = _ov._landmarks_visible
	var icons_was: Array = (_ov._manual_icons as Array).duplicate()
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var band: Rect2 = (app.viewport as Control).get_global_rect().grow(-90)
	if DccTheme.is_phone():
		band = Rect2(80.0, 330.0, float(_vp.size.x) - 160.0, 700.0)
	await _t6(rect, interior, band)
	## T7-T10: settlements only (landmarks off, POIs cleared), the icon layer replaced by the one icon each case places.
	_ov.set_landmarks_visible(false)
	_clear_pois()
	app.viewport.refresh_annotations()
	await _frames(6)
	rect = _ov._displayed_rect()
	interior = _ov._interior_rect(rect)
	var cands: Array = []
	for si in _ov._settlements.size():
		var a: Vector2 = _ov._settle_pos(_ov._settlements[si], rect)
		if interior.has_point(a) and band.has_point(_host(a)) and band.has_point(_host(a + Vector2(0.0, -40.0))):
			cands.append([_host(a).distance_to(band.get_center()), si])
	cands.sort_custom(func(x, y): return float(x[0]) < float(y[0]))
	var done := {"7": false, "8": false, "9": false, "10": false}
	for c in cands.slice(0, 10):
		var si: int = int(c[1])
		if not done["7"]:
			done["7"] = _t7(si, rect, interior)
		if not done["8"]:
			done["8"] = _t8(si, rect, interior)
		if not done["9"]:
			done["9"] = await _t9(si, rect, interior)
		if not done["10"]:
			done["10"] = _t10(si, rect)
		if done["7"] and done["8"] and done["9"] and done["10"]:
			break
	for k in done:
		_ok("T%s setup: a settlement case that meets its controls was found and its check ran" % k, bool(done[k]))
	_ov._hover_index = -1
	_ov.set_manual_icons(icons_was)
	_ov.set_landmarks_visible(lm_was)
	app.viewport.refresh_annotations()
	await _frames(4)


## A manual-icon row whose centre is overlay-local `at`, the keys `_draw_icon_glyph` and `_hit_test_icon` read.
func _icon_row(at: Vector2, scale: float) -> Dictionary:
	var rect: Rect2 = _ov._displayed_rect()
	var g: Dictionary = _ov._grid_point(at, rect, _ov._interior_rect(rect))
	return {"x": float(g["gx"]), "y": float(g["gy"]), "family": "feature", "slot": "", "set": "", "scale": scale, "origin": "manual"}


## The drawn head centre, head radius and the tilt's "up" direction of settlement `si`'s pin (unhovered), as `_head` writes it.
func _settle_head(si: int, rect: Rect2) -> Array:
	var st: Dictionary = _ov._settlements[si]
	var ang: float = _ov._tilt_s(si, rect)
	var h := _head(_ov._settle_pos(st, rect), ang, _ov._lift_s(si, rect), _ov._settlement_head_r(String(st["kind"]), rect), String(_ov._settle_display_kind(st)))
	return [h[0], h[1], Vector2(sin(ang), -cos(ang))]


## T6: a POI head over a landmark pin picks the POI (POIs are drawn after landmarks). Pins that would overlap tilt apart (`_fan`:
## landmarks, POIs and settlements share one layout), so a head standing on another pin is found the way leg T finds one over a
## settlement: one POI just below the landmark's tip, then a fan of 12 beside it whose outer heads reach it; each POI head's
## points are tried for one inside BOTH drawn shapes (`_drawn_under`) with both hit tests choosing their own mark. Whether the
## old nearest-anchor rule would have given the landmark is printed, not required (a smaller landmark pin has the farther anchor,
## and the old rule then gave the POI); the order mutant (landmark clause first) reds either way.
func _t6(rect: Rect2, interior: Rect2, band: Rect2) -> void:
	_ov.set_landmarks_visible(true)
	app.viewport.refresh_annotations()
	await _frames(6)
	rect = _ov._displayed_rect()
	interior = _ov._interior_rect(rect)
	var r: float = _ov._poi_pin_r()
	var cands: Array = []
	for li in _ov._landmarks.size():
		var lm: Dictionary = _ov._landmarks[li]
		if not _ov._landmark_shown(lm) or _ov._lm_hidden(li, rect):
			continue
		var tip: Vector2 = _ov._nudged_lm(li, _ov._cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect), rect)
		if interior.has_point(tip) and band.has_point(_host(tip)) and band.has_point(_host(tip + Vector2(0.0, -40.0))):
			cands.append([_host(tip).distance_to(band.get_center()), li, tip])
	cands.sort_custom(func(x, y): return float(x[0]) < float(y[0]))
	var tries: Array = []
	for dy in [1.0, 1.5, 2.0, 2.5, 0.5]:
		for dx in [-1.0, -0.5, 0.0, 0.5, 1.0]:
			tries.append([1, Vector2(dx, dy)])
	for dx in [4.0, -4.0, 5.0, -5.0, 6.0, -6.0, 7.0, -7.0]:
		tries.append([12, Vector2(dx, 0.0)])
	var found := {}
	for c in cands.slice(0, 6):
		var li: int = int(c[1])
		for tr in tries:
			_clear_pois()
			var ids := _place((c[2] as Vector2) + (tr[1] as Vector2) * r, int(tr[0]), "OverLm")
			app.viewport.refresh_annotations()
			await _frames(4)
			for pid in ids:
				var pd: Dictionary = _bridge.poi_get(pid)
				var t: Vector2 = _ov._point_to_screen(Vector2(float(pd["x"]), float(pd["y"])), rect)
				var h := _head(t, _ov._tilt_poi(pid, rect), _ov._lift_poi(pid, rect), r, String(pd.get("kind", "")))
				for ox in [0.0, 0.4, -0.4, 0.7, -0.7]:
					for oy in [0.0, 0.4, -0.4, 0.7, -0.7]:
						var q: Vector2 = (h[0] as Vector2) + Vector2(ox, oy) * float(h[1])
						var ph: Array = _ov._hit_test_poi(q, interior, rect)
						var lh: Array = _ov._hit_test_landmark(q, interior, rect)
						if int(ph[0]) == pid and int(lh[0]) == li and int(_ov._hit_test_icon(q, interior, rect)[0]) == -1 \
								and _ov._drawn_under("p", pid, q, rect) and _ov._drawn_under("l", li, q, rect):
							found = {"li": li, "pid": pid, "q": q, "old": float(lh[1]) <= float(ph[1]), "n": int(tr[0])}
							break
					if not found.is_empty():
						break
				if not found.is_empty():
					break
			if not found.is_empty():
				break
		if not found.is_empty():
			break
	_ok("T6 control: a press point inside a POI head drawn over a landmark pin, both hit tests choosing their own mark", not found.is_empty())
	if not found.is_empty():
		_p("   T6: landmark %d under POI %d of %d; the old nearest-anchor rule would give the %s" % [found["li"], found["pid"], found["n"], "landmark" if found["old"] else "POI (this layout does not tell the rules apart; the order mutant does)"])
		var pk: Dictionary = _ov._pick_mark(found["q"], interior, rect)
		_ok("T6: _pick_mark gives the POI drawn after the landmark (%s)" % str(pk), int(pk["p"]) == int(found["pid"]) and int(pk["l"]) == -1)
		var m: Dictionary = _ov.marker_at(found["q"])
		_ok("T6: marker_at is the POI (%s)" % str(m), String(m.get("kind", "")) == "poi" and int(m.get("id", -1)) == int(found["pid"]))
	_clear_pois()


## T7: a press in `si`'s pad, outside its drawn pin, picks a pad-only icon whose anchor is nearer than the pin's.
func _t7(si: int, rect: Rect2, interior: Rect2) -> bool:
	var h := _settle_head(si, rect)
	var dir: Vector2 = h[2]
	var stip := _settle_tip(_ov._settlements[si], si, rect)
	var q := Vector2(-1, -1)
	for dd in range(1, 25):
		var p: Vector2 = (h[0] as Vector2) + dir * (float(h[1]) + float(dd))
		if interior.has_point(p) and int(_ov._hit_test_settlement(p, interior, rect)) == si and not _ov._drawn_under("s", si, p, rect):
			q = p
			break
	if q.x < 0.0:
		return false
	var iscale := 0.25
	var rad: float = _ov._icon_radius({"scale": iscale})
	var ic := _icon_row(q + dir * (rad + 2.0), iscale)
	_ov.set_manual_icons([ic])
	var ih: Array = _ov._hit_test_icon(q, interior, rect)
	if int(ih[0]) != 0 or _ov._drawn_under("i", 0, q, rect) or not (float(ih[1]) < q.distance_to(stip)) \
			or int(_ov._hit_test_landmark(q, interior, rect)[0]) != -1 or int(_ov._hit_test_poi(q, interior, rect)[0]) != -1:
		return false
	var pk: Dictionary = _ov._pick_mark(q, interior, rect)
	_ok("T7: a press in the pin's pad but outside its drawn shape picks the nearer pad-only icon (%s; pin %s, icon %s px away)" % [str(pk), si, ih[1]],
		int(pk["i"]) == 0 and int(pk["s"]) == -1)
	return true


## T8: the same shape of case inside the pin's drawn shape: the drawn pin wins, until the town's layout is drawn.
func _t8(si: int, rect: Rect2, interior: Rect2) -> bool:
	var h := _settle_head(si, rect)
	var dir: Vector2 = h[2]
	var q: Vector2 = h[0]
	var stip := _settle_tip(_ov._settlements[si], si, rect)
	if not (interior.has_point(q) and int(_ov._hit_test_settlement(q, interior, rect)) == si and _ov._drawn_under("s", si, q, rect)):
		return false
	var iscale := 0.25
	var rad: float = _ov._icon_radius({"scale": iscale})
	_ov.set_manual_icons([_icon_row(q + dir * (rad + 2.0), iscale)])
	var ih: Array = _ov._hit_test_icon(q, interior, rect)
	if int(ih[0]) != 0 or _ov._drawn_under("i", 0, q, rect) or not (float(ih[1]) < q.distance_to(stip)) \
			or int(_ov._hit_test_landmark(q, interior, rect)[0]) != -1 or int(_ov._hit_test_poi(q, interior, rect)[0]) != -1:
		return false
	var before: Dictionary = _ov._pick_mark(q, interior, rect)
	_ov._urban_revealed[si] = true
	var after: Dictionary = _ov._pick_mark(q, interior, rect)
	var drawn: bool = _ov._drawn_under("s", si, q, rect)
	_ov._urban_revealed.erase(si)
	_ok("T8 control: with the pin drawn, the press inside it picks the settlement though the icon's anchor is nearer (%s)" % str(before), int(before["s"]) == si)
	_ok("T8: a town whose layout is drawn has no drawn pin, so the nearer pad-only icon wins (%s; drawn_under %s)" % [str(after), str(drawn)],
		int(after["i"]) == 0 and int(after["s"]) == -1 and not drawn)
	return true


## T9: an icon drawn over a settlement's tip picks the icon, though the town's anchor is nearer (the old rule's answer).
func _t9(si: int, rect: Rect2, interior: Rect2) -> bool:
	var q := _settle_tip(_ov._settlements[si], si, rect)
	if not (interior.has_point(q) and int(_ov._hit_test_settlement(q, interior, rect)) == si and _ov._drawn_under("s", si, q, rect)):
		return false
	var rad: float = _ov._icon_radius({"scale": 1.0})
	_ov.set_manual_icons([_icon_row(q + Vector2(0.5 * rad, 0.0), 1.0)])
	var ih: Array = _ov._hit_test_icon(q, interior, rect)
	if int(ih[0]) != 0 or not _ov._drawn_under("i", 0, q, rect) or not (q.distance_to(q) <= float(ih[1])) \
			or int(_ov._hit_test_landmark(q, interior, rect)[0]) != -1 or int(_ov._hit_test_poi(q, interior, rect)[0]) != -1:
		return false
	var pk: Dictionary = _ov._pick_mark(q, interior, rect)
	_ok("T9: an icon drawn over a settlement's tip is picked, not the town whose anchor is under the press (%s)" % str(pk), int(pk["i"]) == 0 and int(pk["s"]) == -1)
	var m: Dictionary = _ov.marker_at(q)
	_ok("T9: marker_at is the icon (%s)" % str(m), String(m.get("kind", "")) == "icon" and int(m.get("id", -1)) == 0)
	await _frames(4)
	await _crop_shot("fanr_%s_icon_over_town_%s.png" % [_tag, _form()], q, 40.0 * _hs())
	return true


## T10: a point just outside the unhovered head and inside the head as drawn while hovered (1.5 `sc` larger).
func _t10(si: int, rect: Rect2) -> bool:
	var sc: float = (_ov._sym_w(rect) / _ov.PIN_SCALE_REF_PX) * _ov._civ_zoom_k()   ## written out here, the draw's own `sc`
	var h := _settle_head(si, rect)
	var q: Vector2 = (h[0] as Vector2) + (h[2] as Vector2) * (float(h[1]) + 0.75 * sc)
	_ov._hover_index = -1
	var plain: bool = _ov._drawn_under("s", si, q, rect)
	_ov._hover_index = si
	var hov: bool = _ov._drawn_under("s", si, q, rect)
	_ov._hover_index = -1
	_ok("T10: a point 0.75 sc outside the head is not on the unhovered pin and is on the hovered one (plain %s, hovered %s)" % [str(plain), str(hov)],
		(not plain) and hov)
	return true


## A settlement's drawn (lifted) tip, as `_pick_mark` measures its anchor distance.
func _settle_tip(st: Dictionary, si: int, rect: Rect2) -> Vector2:
	return Pin.lifted_tip(_ov._settle_pos(st, rect), _ov._tilt_s(si, rect), _ov._lift_s(si, rect))


func _stack(n: int, at: Vector2, r: float, base: int) -> Array:
	var o: Array = []
	for k in n:
		o.append({"id": base + k, "pos": at + Vector2(0.01 * k, 0.0), "r": r})
	return o


## The heads of `items` under layout `lay` (`fan_layout`'s `{id: Vector2(angle, lift)}`), as `[head, r]` pairs.
func _lay_heads(items: Array, lay: Dictionary) -> Array:
	var out: Array = []
	for it in items:
		var l: Vector2 = lay.get(it["id"], Vector2.ZERO)
		out.append(_head(it["pos"] as Vector2, l.x, l.y, float(it["r"]), ""))
	return out


func _leg_u() -> void:
	print("== U. the pure layout ==")
	var r := 9.0
	for n in [2, 3, 4, 5, 8, 12, 20, 36]:
		var it := _stack(n, Vector2(300, 300), r, 0)
		var lay := Pin.fan_layout(it)
		var rr := _ratios(_lay_heads(it, lay), it.map(func(_x): return 0))
		_ok("U1: %d pins on one tip all lay out and no two heads overlap (min %.3f >= %.2f)" % [n, rr[0], CLEAR], lay.size() == n and rr[0] >= CLEAR)
	# Ruling FA's looks are kept: literal degrees for 2, 3, 4.
	for spec in [[2, [-45.0, 45.0]], [3, [-60.0, 0.0, 60.0]], [4, [-90.0, -30.0, 30.0, 90.0]]]:
		var lay := Pin.fan_layout(_stack(int(spec[0]), Vector2(300, 300), r, 0))
		var degs: Array = []
		var any_lift := false
		for k in lay:
			degs.append(snappedf(rad_to_deg((lay[k] as Vector2).x), 0.01))
			any_lift = any_lift or (lay[k] as Vector2).y > 0.0
		degs.sort()
		_ok("U2: %d pins fan %s with no lift (Ruling FA's heart and fan are unchanged)" % [spec[0], str(spec[1])], degs == spec[1] and not any_lift, str(degs))
	# From five: ring 0 keeps the four of a half circle, ring 1 stands 2.3 radii further out.
	var l5 := Pin.fan_layout(_stack(5, Vector2(300, 300), r, 0))
	var up5 := 0
	var out5: Array = []
	for k in l5:
		if (l5[k] as Vector2).y == 0.0:
			up5 += 1
		else:
			out5.append([snappedf(rad_to_deg((l5[k] as Vector2).x), 0.01), snappedf((l5[k] as Vector2).y / r, 0.001)])
	_ok("U3: five pins are four on ring 0 and one on ring 1 at 0 degrees, lifted 2.3 radii (%s)" % str(out5), up5 == 4 and out5.size() == 1 and absf(float(out5[0][0])) < 0.01 and absf(float(out5[0][1]) - 2.3) < 0.001)
	var l20 := Pin.fan_layout(_stack(20, Vector2(300, 300), r, 0))
	var rings := [0, 0, 0, 0]
	for k in l20:
		rings[int(round((l20[k] as Vector2).y / (2.3 * r)))] += 1
	_ok("U3: twenty pins are 4 + 7 + 9 on rings 0, 1, 2 (%s)" % str(rings), rings == [4, 7, 9, 0])
	# The old stay-upright knot: 19 pins used to be left alone, 36 fan, 37 stay.
	_ok("U4: a knot of 19 (over the old limit of 18) now fans", Pin.fan_layout(_stack(19, Vector2(300, 300), r, 0)).size() == 19)
	_ok("U4: a knot of 37 (over FAN_PIN_MAX = %d) stays upright" % Pin.FAN_PIN_MAX, Pin.FAN_PIN_MAX == 36 and Pin.fan_layout(_stack(37, Vector2(300, 300), r, 0)).is_empty())
	# Neighbouring fans: the second stack is far enough that the upright pins never touched, yet its fan reaches the first.
	for d in [3.0, 5.0, 8.0, 12.0]:
		var it := _stack(12, Vector2(300, 300), r, 0) + _stack(12, Vector2(300.0 + d * r, 300), r, 100)
		var grp: Array = []
		for x in it:
			grp.append(0 if int(x["id"]) < 100 else 1)
		var lay := Pin.fan_layout(it)
		var rr := _ratios(_lay_heads(it, lay), grp)
		_ok("U5: two fans of 12, tips %.0f radii apart: all 24 lay out, heads of the two fans stay apart (cross min %.3f >= %.2f)" % [d, rr[1], NEAR], lay.size() == 24 and rr[1] >= NEAR)
	# Translation and the tie order.
	var a := Pin.fan_layout(_stack(12, Vector2(300, 300), r, 0))
	var b := Pin.fan_layout(_stack(12, Vector2(-77.5, 912.25), r, 0))
	var same := true
	for k in a:
		if not b.has(k) or ((a[k] as Vector2) - (b[k] as Vector2)).length() > 1e-6:
			same = false
	_ok("U6: a translation of every pin changes no angle or lift", same and a.size() == 12)


## Places `n` POIs on the grid point under overlay-local `at`, returns their indices.
func _place(at: Vector2, n: int, tag: String) -> Array:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var g: Dictionary = _ov._grid_point(at, rect, interior)
	var kinds := ["tavern", "shop", "smithy", "gate"]
	var ids: Array = []
	for k in n:
		ids.append(_bridge.poi_add(float(g["gx"]), float(g["gy"]), kinds[k % kinds.size()], "%s %d" % [tag, k]))
	return ids


func _clear_pois() -> void:
	while _bridge.poi_list().size() > 0:
		_bridge.poi_delete(_bridge.poi_list().size() - 1)


## Measures the POIs `ids` as drawn now and asserts the four properties; `groups` gives each id's fan number.
func _measure_m(label: String, ids: Array, groups: Array, cross_bar: float) -> void:
	var rect: Rect2 = _ov._displayed_rect()
	var interior: Rect2 = _ov._interior_rect(rect)
	var r: float = _ov._poi_pin_r()
	var hs: Array = []
	var heads: Array = []
	var tips_ok := true
	var lifted := 0
	var max_lift := 0.0
	for idx in ids:
		var pd: Dictionary = _bridge.poi_get(idx)
		var t: Vector2 = _ov._point_to_screen(Vector2(float(pd["x"]), float(pd["y"])), rect)
		if _ov._nudged_poi(idx, t, rect) != t:
			tips_ok = false
		var ang: float = _ov._tilt_poi(idx, rect)
		var lft: float = _ov._lift_poi(idx, rect) if _ov.has_method("_lift_poi") else 0.0
		if lft > 0.0:
			lifted += 1
			max_lift = maxf(max_lift, lft)
		var h := _head(t, ang, lft, r, String(pd.get("kind", "")))
		hs.append(h)
		heads.append(h[0])
	var rr := _ratios(hs, groups)
	_p("   %s: %d pins, %d on outer rings (longest stalk %.1f px = %.1f r), min head ratio %.3f, across fans %s" % [label, ids.size(), lifted, max_lift, max_lift / r, rr[0], "n/a" if rr[1] == INF else "%.3f" % rr[1]])
	if _before:
		return
	_ok("M %s: heads of one fan clear one another (min ratio %.3f >= %.2f, radius %.1f px)" % [label, rr[0] if rr[1] == INF else _within(hs, groups), CLEAR, r],
		(rr[0] if rr[1] == INF else _within(hs, groups)) >= CLEAR)
	if rr[1] != INF:
		_ok("M %s: heads of different fans overlap by under a quarter (cross min %.3f >= %.2f)" % [label, rr[1], cross_bar], rr[1] >= cross_bar)
	_ok("M %s: every tip is exactly its true place (no slide)" % label, tips_ok)
	var all_pick := true
	for k in ids.size():
		var res: Array = _picks_poi(heads[k], int(ids[k]))
		if res != [true, true, true, true]:
			all_pick = false
			_p("   pick %d at %s -> %s (_pick_mark %s, poi hit %s)" % [k, str(heads[k]), str(res), str(_ov._pick_mark(heads[k], interior, rect)), str(_ov._hit_test_poi(heads[k], interior, rect))])
	_ok("M %s: each drawn head picks its own POI through _hit_test_poi, hits_at, _pick_mark and marker_at" % label, all_pick)


## The smallest ratio among pairs of the SAME group.
func _within(hs: Array, grp: Array) -> float:
	var best := INF
	for a in hs.size():
		for b in range(a + 1, hs.size()):
			if grp[a] == grp[b]:
				best = minf(best, ((hs[a][0] as Vector2).distance_to(hs[b][0] as Vector2)) / (float(hs[a][1]) + float(hs[b][1])))
	return best


func _leg_m() -> void:
	print("== M. the map ==")
	DccSettings.set_marker_style("pins")
	await _close_card()
	app.arm_tool("inspect")
	await _frames(3)
	_clear_pois()
	## The generated landmarks are off for this leg (restored at its end). The world now carries 547 of them (the cultural and raised
	## kinds), so the cleanest spots left only 6 radii of room and a fan's outer pins stood on landmark pins: `_pick_mark` ranks by the
	## nearest anchor, so a press on a fan head picked the landmark under it (landmarks 144 and 92, "two fans of 12, 4 radii apart",
	## red on main until 2026-12-06). What this leg pins is a fan's own picks, not the landmark-over-POI ranking.
	var lm_was: bool = _ov._landmarks_visible
	_ov.set_landmarks_visible(false)
	app.viewport.refresh_annotations()
	await _frames(6)
	var spots: Array = []
	for clear in [12.0, 10.0, 8.0, 6.0, 5.0]:   ## as much room as the world has: a fan of 20 reaches 8 radii (a landmark under it is a different overlap)
		spots = _free_spots(12, clear)
		if spots.size() >= 8:
			_p("   spot clearance %.0f radii" % clear)
			break
	_ok("M0: free places for the cases", spots.size() >= 8, str(spots.size()))
	if spots.size() < 8:
		_ov.set_landmarks_visible(lm_was)
		return
	var r: float = _ov._poi_pin_r()
	## The two-fan cases stand fan B 4 and 7 radii right of fan A: their spot is chosen with every one of those tips clear, at the
	## most room the world has, the same descending clearance as the single fans (this is spot choice only; no check is relaxed).
	var pair: Array = []
	for clear in [12.0, 10.0, 8.0, 6.0, 5.0]:
		pair = _free_spots(1, clear, [Vector2.ZERO, Vector2(4.0 * r, 0.0), Vector2(7.0 * r, 0.0)])
		if not pair.is_empty():
			_p("   two-fan spot clearance %.0f radii" % clear)
			break
	_ok("M0: a free place for the two-fan cases (both fans' tips clear)", not pair.is_empty())
	if pair.is_empty():
		_ov.set_landmarks_visible(lm_was)
		return
	var cases := [5, 12] if _quick else [2, 3, 5, 8, 12, 20]
	for ci in cases.size():
		var n: int = cases[ci]
		_clear_pois()
		var ids := _place(spots[ci], n, "Fan")
		app.viewport.refresh_annotations()
		await _frames(8)
		_ok("M %d: the overlay holds %d POIs" % [n, n], _ov._pois.size() == n and not ids.has(-1), str(_ov._pois.size()))
		var grp: Array = ids.map(func(_x): return 0)
		_measure_m("%d on one tip" % n, ids, grp, NEAR)
		var rect: Rect2 = _ov._displayed_rect()
		var tip: Vector2 = _ov._point_to_screen(Vector2(float(_bridge.poi_get(ids[0])["x"]), float(_bridge.poi_get(ids[0])["y"])), rect)
		await _crop_shot("fanr_%s_map_%s_%02d.png" % [_tag, _form(), n], tip + Vector2(0.0, -r * 4.0), r * 11.0 * _hs())
		if not _before and n >= 5:
			# The stalk is drawn: a dark pixel on the stalk of a lifted pin, half way along it.
			await _frames(3)
			await RenderingServer.frame_post_draw
			var img := _vp.get_texture().get_image()
			var iset := DccSettings.marker_icon_set()
			# (1) Every drawn head is drawn WHERE it is picked: a pin-coloured (white or orange) pixel in a plus of seven points
			# round its head centre. A draw that ignored the lift would leave the head's place bare background.
			var seen := 0
			for idx in ids:
				var pdx: Dictionary = _bridge.poi_get(idx)
				var hh := _head(tip, _ov._tilt_poi(idx, rect), _ov._lift_poi(idx, rect), r, String(pdx.get("kind", "")))
				var found_px := false
				for off in [Vector2.ZERO, Vector2(1, 0), Vector2(-1, 0), Vector2(0, 1), Vector2(0, -1), Vector2(0.6, 0.6), Vector2(-0.6, 0.6)]:
					var at: Vector2 = _host((hh[0] as Vector2) + (off as Vector2) * float(hh[1]) * 0.55)
					var q := Vector2i(clampi(int(at.x), 0, img.get_width() - 1), clampi(int(at.y), 0, img.get_height() - 1))
					if _is_white(img.get_pixelv(q)) or _is_orange(img.get_pixelv(q)):
						found_px = true
				if found_px:
					seen += 1
			_ok("M %d: every one of the %d heads is drawn where it is picked (%d show pin colour)" % [n, ids.size(), seen], seen == ids.size())
			# (2) The stalks: sample each lifted pin's stalk where NO pin covers it (every pin's footprint, pad 2): there the pixel
			# must be ink (the stalk's line, within a pixel). Bar: at least one such point exists and every one is ink.
			var free_pts := 0
			var ink_pts := 0
			for idx in ids:
				var lft: float = _ov._lift_poi(idx, rect)
				if lft <= 0.0:
					continue
				var ang: float = _ov._tilt_poi(idx, rect)
				for fi in range(8, 39):   ## 0.20 .. 0.95 in steps of 0.025: a dense walk: with 20 pins only a few points lie clear of every footprint
					var f := float(fi) * 0.025
					var sp: Vector2 = tip + Vector2(sin(ang), -cos(ang)) * lft * float(f)
					var covered := false
					for jdx in ids:
						var pj: Dictionary = _bridge.poi_get(jdx)
						if Pin.hit_styled(tip, r, sp, 1.0, false, _ov._tilt_poi(jdx, rect), String(pj.get("kind", "")), iset, _ov._lift_poi(jdx, rect)):
							covered = true
							break
					if covered:
						continue
					free_pts += 1
					var dark := false
					for dx in [-1, 0, 1]:
						for dy in [-1, 0, 1]:
							var at2: Vector2 = _host(sp + Vector2(dx, dy))
							var q2 := Vector2i(clampi(int(at2.x), 0, img.get_width() - 1), clampi(int(at2.y), 0, img.get_height() - 1))
							if img.get_pixelv(q2).get_luminance() < 0.3:
								dark = true
					if dark:
						ink_pts += 1
			var found := ink_pts
			var lifted_n := 0
			for idx in ids:
				if _ov._lift_poi(idx, rect) > 0.0:
					lifted_n += 1
			## An inner-ring stalk (one ring out, 2.3 radii) lies wholly under the ring-0 pins' stems, which tile the half circle, so only
			## the longer stalks (ring 2 on) show between the heads, and with 12 pins the one ring-2 pin's can sit behind a head: so the
			## bar applies from 20 pins, where eight ring-2 stalks fan out.
			## Bar (2026-12-20): at least three in four uncovered points are ink, and from 20 pins at least 8 points are uncovered.
			## It was every point of a walk of 8 fractions per stalk, which left only 4 uncovered points at 20 pins, and a verifier's
			## tree drew 2 of those 4 as pin fringe (antialiasing on that renderer), a verdict that turned on two pixels. 0.2..0.95 in
			## 0.025 steps leaves 14-16 points; a stalk not drawn at all gives 0 ink, far below three in four. 3/4 is a judgement.
			_ok("M %d: the stalks of the %d lifted pins are inked where no pin covers them (%d of %d uncovered points)" % [n, lifted_n, ink_pts, free_pts],
				ink_pts * 4 >= free_pts * 3 and (free_pts >= 8 or n < 20))
			# (3) M2: the map's own stalk call, in isolation (see `_leaders_only`): the pixel half way along each lifted POI's stalk is ink,
			# and a pixel well away from the fan is not (so the canvas is a white page the stalks were drawn on, not a black one).
			var lo := await _leaders_only(rect)
			var m2_ink := 0
			for idx in ids:
				var lft2: float = _ov._lift_poi(idx, rect)
				if lft2 <= 0.0:
					continue
				var ang2: float = _ov._tilt_poi(idx, rect)
				var mid: Vector2 = tip + Vector2(sin(ang2), -cos(ang2)) * lft2 * 0.5
				var hit_dark := false
				for dx in [-1, 0, 1]:
					for dy in [-1, 0, 1]:
						var q3 := Vector2i(clampi(int(mid.x) + dx, 0, lo.get_width() - 1), clampi(int(mid.y) + dy, 0, lo.get_height() - 1))
						if lo.get_pixelv(q3).get_luminance() < 0.8:   ## the page is white and the stalk's halo white, so any pixel under 0.8 is ink; an antialiased 1.5 px line half a pixel off-centre reads about 0.55
							hit_dark = true
				if hit_dark:
					m2_ink += 1
			var far := Vector2i(clampi(int(tip.x) + 400, 0, lo.get_width() - 1), clampi(int(tip.y) - 300, 0, lo.get_height() - 1))
			_ok("M2 %d: the map's leader pass inks the middle of every lifted POI's stalk with the heads gone (%d of %d)" % [n, m2_ink, lifted_n], lifted_n >= 1 and m2_ink == lifted_n)
			_ok("M2 %d: the isolated leader page is white away from the fan (luminance %.2f)" % [n, lo.get_pixelv(far).get_luminance()], lo.get_pixelv(far).get_luminance() > 0.9)
	# Two fans near each other.
	for sep in [4.0, 7.0]:   ## 7 also under --quick: leg M3 reads there
		_clear_pois()
		app.viewport.refresh_annotations()
		await _frames(8)
		var bg2 := await _grab()
		var rect: Rect2 = _ov._displayed_rect()
		var ids_a := _place(pair[0], 12, "A")
		var ids_b := _place((pair[0] as Vector2) + Vector2(sep * r, 0.0), 12, "B")
		app.viewport.refresh_annotations()
		await _frames(8)
		var ids: Array = ids_a + ids_b
		var grp: Array = []
		for k in ids.size():
			grp.append(0 if k < 12 else 1)
		_measure_m("two fans of 12, %.0f radii apart" % sep, ids, grp, NEAR)
		rect = _ov._displayed_rect()
		var tip: Vector2 = _ov._point_to_screen(Vector2(float(_bridge.poi_get(ids_a[0])["x"]), float(_bridge.poi_get(ids_a[0])["y"])), rect)
		await _crop_shot("fanr_%s_map_%s_two_%d.png" % [_tag, _form(), int(sep)], tip + Vector2(sep * r * 0.5, -r * 4.0), r * 16.0 * _hs())
		if not _before and sep == 7.0:
			## M3 (see `_stalk_in_frame`): bar, at least 10 clear samples (desktop 2026-12-21 read 49) and three in four of them
			## ink. With `map_overlay.gd`'s `poi_a` `PinMarker.draw_stalk` line, or its `_draw_fan_leaders(rect, interior)` call,
			## disabled, ink reads 0. 10 and 3/4 are judgements.
			var m3 := _stalk_in_frame(ids, rect, await _grab(), bg2)
			_ok("M3: in the framebuffer, the map draws the stalks two fans 7 radii apart tilt across open map (%d of %d clear samples ink)" % [m3[1], m3[0]],
				m3[0] >= 10 and m3[1] * 4 >= m3[0] * 3)
	_clear_pois()
	_ov.set_landmarks_visible(lm_was)
	app.viewport.refresh_annotations()
	await _frames(4)


func _cv_press(cv, local: Vector2, down: bool) -> void:
	var ev := InputEventMouseButton.new()
	ev.button_index = MOUSE_BUTTON_LEFT
	ev.pressed = down
	ev.position = local
	ev.global_position = local
	ev.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	cv._on_canvas_input(ev)


func _town() -> int:
	var places: Array = _bridge.settlements()
	for k in places.size():
		var kind := String((places[k] as Dictionary).get("kind", ""))
		if kind in ["city", "capital", "town", "metropolis"]:
			var lay: Array = _bridge.urban_layouts(PackedInt32Array([k]))
			if lay.size() > 0 and (lay[0] as Dictionary).has("market"):
				return k
	return -1


func _leg_v() -> void:
	print("== V. the City Viewer ==")
	await _close_card()
	var si := _town()
	_ok("V0: a town with a layout exists", si >= 0)
	if si < 0:
		return
	var s: Dictionary = _bridge.settlements()[si]
	var cv: CityViewerWindow = app.city_viewer_window
	var kinds := ["tavern", "shop", "smithy", "gate"]
	for n in ([5, 12] if _quick else [2, 3, 5, 8, 12, 20]):
		_clear_pois()
		var ids: Array = []
		for k in n:
			ids.append(_bridge.poi_add(float(s["x"]) + 0.5 + 0.12, float(s["y"]) + 0.5 + 0.05, kinds[k % kinds.size()], "V%d %d" % [n, k]))
		app.viewport.refresh_annotations()
		app.open_city_viewer(si)
		await _frames(14)
		var pins: Array = cv._pins()
		var poi_idx: Array = []
		for k in pins.size():
			if (pins[k] as Dictionary).has("poi"):
				poi_idx.append(k)
		_ok("V %d: the viewer shows the %d POIs as pins" % [n, n], poi_idx.size() == n, str(poi_idx.size()))
		var pr: float = cv.PIN_HEAD_R * cv._pin_unit()
		var hs: Array = []
		var grp: Array = []
		var tips_ok := true
		var vt: Dictionary = cv._view_transform()
		for k in poi_idx:
			var true_k: Vector2 = (vt["origin"] as Vector2) + ((pins[k] as Dictionary)["at"] as Vector2) * float(vt["scale"])
			if cv.pin_tip(k) != true_k:
				tips_ok = false
			hs.append(_head(cv.pin_tip(k), cv.pin_tilt(k), cv.pin_lift(k) if cv.has_method("pin_lift") else 0.0, pr, String((pins[k] as Dictionary)["kind"])))
			grp.append(0)
		var rr := _ratios(hs, grp)
		var lifted := 0
		for k in poi_idx:
			if cv.has_method("pin_lift") and cv.pin_lift(k) > 0.0:
				lifted += 1
		_p("   V %d: %d pins on outer rings, min head ratio among the POIs %.3f" % [n, lifted, rr[0]])
		if not _before:
			_ok("V %d: the POIs' heads clear one another (min %.3f >= %.2f)" % [n, rr[0], CLEAR], rr[0] >= CLEAR)
			_ok("V %d: every tip is its true model place" % n, tips_ok)
			var all_pick := true
			for k in poi_idx.size():
				if cv.pin_at(hs[k][0] as Vector2) != poi_idx[k]:
					all_pick = false
					_p("   head %d at %s picks %d" % [poi_idx[k], str(hs[k][0]), cv.pin_at(hs[k][0] as Vector2)])
			_ok("V %d: each drawn head picks its own pin" % n, all_pick)
		var c := Vector2.ZERO
		for k in poi_idx:
			c += cv.pin_tip(k) / float(poi_idx.size())
		await _crop_shot("fanr_%s_viewer_%s_%02d.png" % [_tag, _form(), n], cv._canvas.get_global_transform_with_canvas() * (c + Vector2(0.0, -pr * 3.0)), pr * 12.0 * cv._canvas.get_global_transform_with_canvas().get_scale().x, true)
		await _shot("fanr_%s_viewerfull_%s_%02d.png" % [_tag, _form(), n])   ## the whole frame: the phone's viewer is a full-screen sheet, a crop of it needs the sheet's own offset
	_clear_pois()
