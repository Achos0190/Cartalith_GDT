extends Node
## The phone's scale unit (owner, 2026-11-29: "rethink how the scale bar is laid out. And put it on the opposite side of
## the side menu on phone"; it was the 2026-11-17 vertical rule with a detached label). `viewport_host.gd` now draws ONE
## scrim pill at the top of the map band, the round distance (1, 2 or 5 x 10^n) over a segmented bar of exactly that
## length, on the edge OPPOSITE the quick (side) drawer's grip, which follows the dominant-hand setting and rotation; it
## falls back to a label-only corner (km per cell) when the band has no room.
##
##   godot --path . _phonescale_probe.tscn -- --vp 1080x2340 --force-touch --density 2.8125 [--shot DIR]
##   godot --path . _phonescale_probe.tscn -- --vp 393x852 --force-touch --density 2.8125
##   godot --path . _phonescale_probe.tscn -- --vp 2340x1080 --force-touch --density 2.8125   (phone landscape)
##   godot --path . _phonescale_probe.tscn -- --vp 1700x1000 --force-touch --density=1.0      (tablet: unchanged)
##   godot --path . _phonescale_probe.tscn -- --vp 1600x900                                   (desktop: unchanged)
##
## Windowed, not headless (global rects and `--shot` frames need a real renderer). The form is read from
## `DccTheme` and the checks branch on it: the phone asserts the unit's side (against LITERAL hand -> edge pairs and,
## when a drawer is mounted, against its real grip), its round label, its bar length (recomputed independently of
## `_bar_km()`), its painted segments and its clearances across zoom x detent x hand, plus real zoom steps and a units
## switch; tablet and desktop assert the horizontal bar is unchanged.
##
## Result: an assertion. Prints `PASS|FAIL  <what>  got= want=`, `FORM ...`, `MEASURE ...` rows (every clearance in
## px), with `--shot DIR` a PNG per case into DIR, then `[RESULT] pass=<n> fail=<n>`. Exit 0 when none failed.
## Clearances are measured against the nodes that draw where the owner named: the Layers button and context chip, the
## readout and coordinate labels, the navpad (zoom row), the tool sheet, the timeline strip, the bottom bar, the tool
## strip, the side drawer's grip and a live coach-tip toast.

var app: Node
var _vp: SubViewport
var _pass := 0
var _fail := 0
var _shot_dir := ""
var _tag := ""


func _frames(n: int) -> void:
	for _i in n:
		await get_tree().process_frame


func _ok(what: String, got: Variant, want: Variant) -> void:
	var good: bool = str(got) == str(want)
	_pass += 1 if good else 0
	_fail += 0 if good else 1
	print("%s  %s  got=%s want=%s" % ["PASS" if good else "FAIL", what, str(got), str(want)])


func _check(what: String, cond: bool) -> void:
	_ok(what, cond, true)


func _grect(c: Control) -> Rect2:
	return c.get_global_rect()


## Gap in px between two rects (negative = overlap depth along the shallower axis, so the test is `>= 0`).
func _clear(a: Rect2, b: Rect2) -> float:
	var dx := maxf(b.position.x - (a.position.x + a.size.x), a.position.x - (b.position.x + b.size.x))
	var dy := maxf(b.position.y - (a.position.y + a.size.y), a.position.y - (b.position.y + b.size.y))
	return maxf(dx, dy)


func _ready() -> void:
	var vp_size := Vector2i(1080, 2340)
	var a := OS.get_cmdline_user_args()
	var i := 0
	while i < a.size():
		if a[i] == "--vp" and i + 1 < a.size():
			var wh := String(a[i + 1]).split("x")
			vp_size = Vector2i(int(wh[0]), int(wh[1]))
			i += 2
		elif a[i] == "--shot" and i + 1 < a.size():
			_shot_dir = String(a[i + 1])
			i += 2
		elif a[i] == "--tag" and i + 1 < a.size():
			_tag = String(a[i + 1])
			i += 2
		elif a[i] == "--density" and i + 1 < a.size():
			i += 2   ## read by the shell itself
		elif a[i] == "--force-touch" or String(a[i]).begins_with("--density="):
			i += 1   ## the shell's own
		else:
			print("unknown argument: %s" % a[i])
			get_tree().quit(2)
			return
	if _has("--force-touch"):
		Input.set_emulate_touch_from_mouse(true)
	_vp = SubViewport.new()
	_vp.size = vp_size
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(app)
	await get_tree().create_timer(1.4).timeout
	if app.open_project_dialog != null:
		app.open_project_dialog.hide()
	if "phone_project_picker" in app and app.phone_project_picker != null:
		app.phone_project_picker.hide()
	await _frames(4)
	var bridge = app.bridge
	bridge.generate({"seed": 483920, "width_km": 2000.0, "grid_w": 256, "grid_h": 192,
		"archetype": "", "villages": true, "sea_level": 0.45})
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	await _frames(8)
	var form := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	print("FORM %s vp=%s touch=%s" % [form, str(vp_size), str(DccTheme.is_touch())])
	if form == "phone":
		await _phone()
	else:
		await _flat(form)
	print("[RESULT] pass=%d fail=%d" % [_pass, _fail])
	get_tree().quit(1 if _fail > 0 else 0)


## Two tool pins, so the phone's side drawer mounts (it exists only while the quick bar has a pin): the unit's side is then
## checked against the real grip and the open panel, not only against the literal hand pairs.
func _store_pins() -> void:
	for k in DccSettings.quick_bar_pins_for("bar", "").duplicate():
		DccSettings.quick_bar_remove("bar", String(k["k"]))
	var idx := CommandIndex.new()
	idx.build(app, app.bridge)
	for k in ["tool:measure", "tool:region"]:
		var row := idx.find_pin(String(k))
		DccSettings.quick_bar_add("bar", String(k), String(row.get("title", "")) if not row.is_empty() else String(k))
	app.phone_quick.refresh()
	await _frames(6)


## A real touch tap on the viewport (a screen touch plus the emulated left click a handset sends), as `_ms11_probe.gd`.
func _tap(p: Vector2) -> void:
	for pressed in [true, false]:
		## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = pressed
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
		_vp.push_input(m)
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = pressed
		t.position = p
		_vp.push_input(t)
		await _frames(3)


func _has(n: String) -> bool:
	return OS.get_cmdline_user_args().has(n)


func _snap(tag: String) -> void:
	if _shot_dir == "":
		return
	await _frames(3)
	DirAccess.make_dir_recursive_absolute(_shot_dir)
	var img := _vp.get_texture().get_image()
	if img != null:
		img.save_png(_shot_dir.path_join("scalebar%s_%s.png" % [("_" + _tag) if _tag != "" else "", tag]))


## Desktop and tablet keep today's horizontal bar: wide, tick-high, the label above it, bottom-left.
func _flat(form: String) -> void:
	var vh = app.viewport
	var rule: Control = vh._scale_rule
	var lab: Label = vh._scale_label
	_check("%s: rule visible" % form, rule.visible)
	var fsb: StyleBox = lab.get_theme_stylebox("normal")
	_check("%s: the label keeps no scrim (section 5.4: ink on the map)" % form,
		not (fsb is StyleBoxFlat and (fsb as StyleBoxFlat).bg_color == DccTheme.c("hud_scrim")))
	_check("%s: not the phone's top unit" % form, not vh._scale_top)
	_ok("%s: rule width is w_scale_bar" % form, int(rule.size.x), DccTheme.role_px("w_scale_bar"))
	_ok("%s: rule height is h_scale_tick" % form, int(rule.size.y), DccTheme.role_px("h_scale_tick"))
	_ok("%s: label sits 3 above the rule" % form,
		int(round(rule.position.y - (lab.position.y + lab.size.y))), 3)
	_ok("%s: label left == rule left" % form, int(lab.position.x), int(rule.position.x))
	_check("%s: rule is in the bottom half" % form, rule.position.y > vh.size.y * 0.5)
	_check("%s: the label still carries the per-cell segment" % form, lab.text.contains("/ cell"))
	await _snap(form)


## Which edge the unit must be on, as LITERAL pairs (not read back from `DccSettings.drawer_side()`, which is the code
## under test): portrait puts the side drawer on the edge away from the dominant hand, so the unit goes toward the hand
## (right-handed: right); landscape puts the drawer at the hand, so the unit goes away from it (right-handed: left).
func _want_right(hand: String, landscape: bool) -> bool:
	if landscape:
		return hand == "left"
	return hand == "right"


## The phone: for each zoom x detent x hand, the unit is on the right edge, sized and labelled by the same `_bar_km()`,
## and clear of everything else; at `full` it falls back to the label-only corner.
func _phone() -> void:
	var vh = app.viewport
	var shell = app
	var land := _vp.size.x > _vp.size.y
	await _store_pins()
	if land:
		## Landscape swaps the bottom sheet for a right-hand dock and the bottom bar for a left rail, so the bottom
		## clearances (above the sheet, `full` falling back, the toast near the bottom bar) mean something else there.
		## Here: the side per hand (the drawer is AT the hand, the unit away from it), no overlap with the top
		## chrome, the drawer grip and the rail; frames written with --shot.
		for hand in ["right", "left"]:
			DccSettings.set_dominant_hand(hand)
			await get_tree().create_timer(0.5).timeout
			await _frames(4)
			vh.reset_view()
			await _frames(3)
			var tag := "landscape_%s" % hand
			_check("%s: the top unit is laid out" % tag, vh._scale_top and vh._scale_rule.visible)
			await _side_and_clear(vh, shell, hand, tag, true)
			await _snap(tag)
		DccSettings.set_dominant_hand("right")
		return
	for hand in ["right", "left"]:
		DccSettings.set_dominant_hand(hand)
		for det in ["peek", "half", "full"]:
			shell.set_phone_detent(det)
			await get_tree().create_timer(0.5).timeout
			await _frames(4)
			var labels := {}
			for zf in [1.0, 4.0, 16.0]:
				vh.reset_view()
				await _frames(2)
				vh.zoom_step(zf)
				await _frames(3)
				var tag := "%s_%s_x%d" % [hand, det, int(zf)]
				await _phone_case(vh, shell, hand, det, tag)
				labels[zf] = vh._scale_label.text
			if det != "full":
				_check("%s_%s: the label follows the zoom (x1 %s, x4 %s, x16 %s)" % [hand, det,
					labels[1.0], labels[4.0], labels[16.0]],
					labels[1.0] != labels[4.0] and labels[4.0] != labels[16.0])
		await _toast_case(vh, shell, hand)
		await _drawer_open_case(vh, shell, hand)
	await _units_case(vh)
	await _rotation_case(vh)
	DccSettings.set_dominant_hand("right")


func _phone_case(vh, shell, hand: String, det: String, tag: String) -> void:
	var rule: Control = vh._scale_rule
	var lab: Label = vh._scale_label
	if det == "full":
		## At `full` the shell CLAMPS the bottom inset to one tap target (`phone_content_insets()`), so "it fits above
		## `b`" cannot be believed whatever the phone's size: hand the host a `b` that would let it fit and the unit must
		## still stay out (`_sheet_covers_map()`), because the shell reports a portrait `full` sheet.
		var real: Dictionary = vh.safe_insets()
		var fake := real.duplicate()
		fake["bottom"] = 10.0
		vh.set_safe_insets(fake)   ## No frame in between: the shell re-pushes its own insets on the next layout pass.
		_check("%s: a believable-looking b does not bring the unit back under the full sheet" % tag, not vh._scale_top)
		vh.set_safe_insets(real)
		await _frames(2)
	if det == "full" and not vh._scale_top:
		## No room under the corner chrome at `full` (a 393 x 852 phone): label-only corner saying km per cell, rule
		## hidden. A taller phone still has room above the sheet at `full`; it then takes the laid-out path below,
		## whose clearance against the tool sheet is the check that it really fits.
		_check("%s: falls back (rule hidden)" % tag, not rule.visible and not vh._scale_top)
		_check("%s: the label is the per-cell figure only" % tag,
			lab.text.ends_with("/ cell") and not lab.text.contains("·"))
		await _snap(tag)
		return
	_check("%s: the top unit is laid out" % tag, vh._scale_top and rule.visible)
	await _side_and_clear(vh, shell, hand, tag, false)
	await _snap(tag)


## Everything about a laid-out unit: side, round label, bar length, stacking, scrim, mouse, clearances, paint.
func _side_and_clear(vh, shell, hand: String, tag: String, land: bool) -> void:
	var rule: Control = vh._scale_rule
	var lab: Label = vh._scale_label
	var rr := _grect(rule)
	var lr := _grect(lab)
	var vr := _grect(vh)
	var on_right := _want_right(hand, land)
	## The map band the chrome lives in (the host less its safe insets: in landscape the rail and the docked sheet bound
	## it), so "the right edge" means the band's, within a tenth of its width.
	var band_l: float = vr.position.x + float(vh._safe_insets["left"])
	var band_r: float = vr.end.x - float(vh._safe_insets["right"])
	var band_w := band_r - band_l
	if on_right:
		_check("%s: unit on the right edge of the band" % tag, rr.end.x > band_r - band_w * 0.1 and lr.end.x > band_r - band_w * 0.1)
	else:
		_check("%s: unit on the left edge of the band" % tag, rr.position.x < band_l + band_w * 0.1 and lr.position.x < band_l + band_w * 0.1)
	## The real drawer's grip, when pins mount one: it must be on the other half and clear of the unit.
	var grip = shell.find_child("Grip", true, false)
	if grip != null and (grip as Control).is_visible_in_tree():
		var gr := _grect(grip)
		var grip_right := gr.get_center().x > vr.position.x + vr.size.x * 0.5
		_check("%s: the unit is opposite the drawer grip" % tag, grip_right != on_right)
		var gap := _clear(rr.merge(lr), gr)
		print("MEASURE %s unit-grip gap=%.1f" % [tag, gap])
		_check("%s: unit clear of the drawer grip" % tag, gap >= 0.0)
	else:
		print("NOTE %s: no side drawer mounted (no pins), side checked against the literal hand pairs only" % tag)
	_check("%s: mouse ignored (map keeps every gesture)" % tag,
		rule.mouse_filter == Control.MOUSE_FILTER_IGNORE and lab.mouse_filter == Control.MOUSE_FILTER_IGNORE)
	## The label is a round number of the displayed unit, one line, with no per-cell segment.
	var re := RegEx.create_from_string("^(0\\.0*[125]|[125]0*) (km|mi|nm)$")
	var m := re.search(lab.text)
	_check("%s: label '%s' is a round 1/2/5 length" % [tag, lab.text], m != null)
	if m == null:
		return
	## Bar length recomputed independently of `_bar_km()`: the label's km over the km one pixel spans.
	var gs: Vector2i = shell.bridge.grid_size()
	var drawn_w: float = minf(vh.size.x, vh.size.y * float(gs.x) / float(gs.y))
	var km_per_px: float = (2000.0 / float(gs.x)) / (drawn_w * maxf(0.01, vh.zoom()) / float(gs.x))
	var shown := float(lab.text.split(" ")[0])
	var to_km := 1.0
	if lab.text.ends_with("mi"):
		to_km = 1.609344
	elif lab.text.ends_with("nm"):
		to_km = 1.852
	var want_px := shown * to_km / km_per_px
	print("MEASURE %s label=%s bar_px=%.2f want_px=%.2f w_scale_bar=%d" % [tag, lab.text, vh._scale_bar_px, want_px, DccTheme.role_px("w_scale_bar")])
	_check("%s: the drawn bar is the label's length (within 0.5 px)" % tag, absf(vh._scale_bar_px - want_px) <= 0.5)
	## 84 dp (the touch bar of the tablet canvas, `TAB:451`) times the device scale, as a LITERAL, shrunk to a round number
	## that is never under 0.4 of it (1, 2, 5 steps are at most 2.5 x apart).
	var ks := maxf(1.0, float(vh._touch_scale))
	_check("%s: the bar is 0.4 to 1 x 84 dp x scale %.2f wide (%.1f px)" % [tag, ks, vh._scale_bar_px],
		vh._scale_bar_px <= 84.0 * ks + 0.5 and vh._scale_bar_px >= 0.4 * 84.0 * ks - 0.5)
	## Orientation per mode (owner, 2026-11-29: vertical in phone portrait, horizontal in phone landscape), as a LITERAL
	## from the screen's shape, not read back from the code: the flag, the rule's long axis, and (in `_pixels`) the
	## painted segments along that axis.
	_ok("%s: the bar is %s" % [tag, "horizontal" if land else "vertical"], vh._scale_vert, not land)
	if land:
		_check("%s: the rule is at least the bar long across" % tag, rr.size.x >= vh._scale_bar_px)
	else:
		_check("%s: the rule is at least the bar long down" % tag, rr.size.y >= vh._scale_bar_px)
	## One unit: the label sits directly on the bar's pad, same width, same left edge.
	_check("%s: label sits on the bar (stacked, no gap)" % tag, absf(lr.end.y - rr.position.y) <= 1.0)
	_check("%s: label and rule are the same width and column" % tag,
		absf(lr.size.x - rr.size.x) <= 1.0 and absf(lr.position.x - rr.position.x) <= 1.0)
	_check("%s: unit inside the map rect" % tag, vr.encloses(rr) and vr.encloses(lr))
	var sb: StyleBox = lab.get_theme_stylebox("normal")
	_check("%s: the label sits on the HUD scrim (it floats over any terrain)" % tag,
		sb is StyleBoxFlat and (sb as StyleBoxFlat).bg_color == DccTheme.c("hud_scrim"))
	_ok("%s: ... and takes the scrimmed siblings' ink, text_dim" % tag,
		lab.get_theme_color("font_color").to_html(), DccTheme.c("text_dim").to_html())
	## Clearances (px; >= 0 means no overlap), unit against every other piece of chrome.
	var others := {
		"layers_btn": vh._layers_btn, "context_chip": vh._vp_context, "readout": vh._readout_label,
		"coords": vh._coords_label, "navpad": vh._navpad,
		"tool_sheet": shell._phone_tool_sheet, "bottom_bar": shell._phone_menu_bar, "tool_strip": shell._tool_strip,
		"timeline": shell._phone_sim_strip, "undo_chip": shell._phone_undo_chip,
	}
	var unit := rr.merge(lr)
	for k in others:
		var c: Control = others[k]
		if c == null or not is_instance_valid(c) or not c.is_visible_in_tree():
			continue
		var gap := _clear(unit, _grect(c))
		print("MEASURE %s unit-%s gap=%.1f" % [tag, k, gap])
		_check("%s: unit clear of %s" % [tag, k], gap >= 0.0)
	await _pixels(vh, on_right, not land, tag)


## The bar is really DRAWN, in the ink the code names: a node can be laid out right and paint nothing (a draw call
## dropped, the wrong colour, segments on the wrong side). Reads the frame (windowed only: headless never presents) at
## the middle of the first segment (filled, `text_secondary`) and of the second (the scrim showing through, NOT that
## ink), with the first segment at the screen-edge-far end for a left-edge unit and mirrored for a right-edge one.
func _pixels(vh, on_right: bool, vertical: bool, tag: String) -> void:
	await RenderingServer.frame_post_draw
	var img := _vp.get_texture().get_image()
	if img == null:
		_check("%s: a frame to read (run windowed)" % tag, false)
		return
	var rr := _grect(vh._scale_rule)
	var ink: Color = DccTheme.c("text_secondary")
	var px: float = vh._scale_bar_px
	var seg := px / 4.0
	var ks := maxf(1.0, float(vh._touch_scale))
	var thick := float(DccTheme.role_px("h_scale_tick")) * 2.0 * ks   ## the bar's thickness: 2 x tick x scale
	var s0: Color
	var s1: Color
	var s2: Color
	if vertical:
		## Down the pill: the bar's column is flush to the screen-edge side at the label's text inset (9 px x scale),
		## its first segment starts at the rule's top.
		var cx := rr.end.x - 9.0 * ks - thick * 0.5 if on_right else rr.position.x + 9.0 * ks + thick * 0.5
		s0 = img.get_pixel(int(cx), int(rr.position.y + seg * 0.5))
		s1 = img.get_pixel(int(cx), int(rr.position.y + seg * 1.5))
		s2 = img.get_pixel(int(cx), int(rr.position.y + seg * 2.5))
	else:
		var x0 := rr.end.x - 9.0 * ks - px if on_right else rr.position.x + 9.0 * ks
		var y := rr.position.y + thick * 0.5
		s0 = img.get_pixel(int(x0 + seg * 0.5), int(y))
		s1 = img.get_pixel(int(x0 + seg * 1.5), int(y))
		s2 = img.get_pixel(int(x0 + seg * 2.5), int(y))
	var d0 := absf(s0.r - ink.r) + absf(s0.g - ink.g) + absf(s0.b - ink.b)
	var d1 := absf(s1.r - ink.r) + absf(s1.g - ink.g) + absf(s1.b - ink.b)
	var d2 := absf(s2.r - ink.r) + absf(s2.g - ink.g) + absf(s2.b - ink.b)
	print("MEASURE %s ink distance seg0=%.3f seg1=%.3f seg2=%.3f" % [tag, d0, d1, d2])
	_check("%s: segment 1 is painted in text_secondary" % tag, d0 < 0.06)
	_check("%s: segment 2 is the scrim, not the ink (negative control)" % tag, d1 > 0.06)
	_check("%s: segment 3 is painted in text_secondary" % tag, d2 < 0.06)


## The side drawer OPENED by a real tap on its grip: its panel slides out on the edge away from the unit, so the unit
## stays visible, on its own edge, and clear of the panel and the grip; the world pause the drawer takes is released
## again on close (the same tap).
func _drawer_open_case(vh, shell, hand: String) -> void:
	shell.set_phone_detent("peek")
	await get_tree().create_timer(0.5).timeout
	vh.reset_view()
	await _frames(3)
	var d = shell.phone_quick.drawer()
	var tag := "drawer_open_%s" % hand
	_check("%s: a side drawer is mounted (two pins)" % tag, d != null and d.visible)
	if d == null:
		return
	await _tap(_grect(d.grip()).get_center())
	await get_tree().create_timer(0.5).timeout
	await _frames(3)
	_check("%s: the real tap opened it" % tag, d.is_open())
	var panel := d.find_child("Panel", true, false) as Control
	var unit := _grect(vh._scale_rule).merge(_grect(vh._scale_label))
	var pr := _grect(panel)
	var gap := _clear(unit, pr)
	print("MEASURE %s unit-panel gap=%.1f panel=%s unit=%s" % [tag, gap, str(pr), str(unit)])
	_check("%s: the unit is still drawn while the drawer is open" % tag, vh._scale_top and vh._scale_rule.visible)
	_check("%s: unit clear of the open drawer panel" % tag, gap >= 0.0)
	_check("%s: unit on the other half from the panel" % tag, (pr.get_center().x < _grect(vh).get_center().x) == (unit.get_center().x > _grect(vh).get_center().x))
	await _snap(tag)
	await _tap(_grect(d.grip()).get_center())
	await get_tree().create_timer(0.5).timeout
	_check("%s: a second tap closed it" % tag, not d.is_open())


## A live coach-tip toast (the shell's own `_show_phone_toast()` pointed at the bottom bar, as the first-run tip is)
## must not meet the unit: a real measurement, not an assumption.
func _toast_case(vh, shell, hand: String) -> void:
	shell.set_phone_detent("peek")
	await get_tree().create_timer(0.5).timeout
	vh.reset_view()
	await _frames(3)
	var w = shell._show_phone_toast("Swipe the tab sideways to change domain, hold it to open the fan.", shell._phone_menu_bar, 30.0)
	await _frames(4)
	_check("coach toast exists", w != null)
	if w != null:
		var tr := _grect(w)
		var gap := _clear(_grect(vh._scale_rule).merge(_grect(vh._scale_label)), tr)
		print("MEASURE toast_%s unit-toast gap=%.1f" % [hand, gap])
		_check("toast_%s: unit clear of the coach tip" % hand, gap >= 0.0)
		await _snap("toast_%s" % hand)
		w.queue_free()


## A live rotation (the viewport's size swapped, as a handset turning does): the vertical portrait bar becomes the
## horizontal landscape one on the other edge (right-handed: the drawer moves from the left edge to the right, so the
## unit goes from the right edge to the left), and back, with no restart.
func _rotation_case(vh) -> void:
	DccSettings.set_dominant_hand("right")
	var portrait := _vp.size
	var landscape := Vector2i(portrait.y, portrait.x)
	for step in [["rot_to_landscape", landscape, false, false], ["rot_back_to_portrait", portrait, true, true]]:
		_vp.size = step[1]
		await get_tree().create_timer(1.0).timeout
		await _frames(4)
		vh.reset_view()
		await _frames(3)
		var tag: String = step[0]
		_check("%s: still the phone form" % tag, DccTheme.is_phone())
		_check("%s: the unit is laid out" % tag, vh._scale_top and vh._scale_rule.visible)
		_ok("%s: the bar is %s" % [tag, "vertical" if step[2] else "horizontal"], vh._scale_vert, step[2])
		var rr := _grect(vh._scale_rule)
		var band_mid: float = (_grect(vh).position.x + float(vh._safe_insets["left"]) + _grect(vh).end.x - float(vh._safe_insets["right"])) * 0.5
		_ok("%s: the unit is on the %s of the band" % [tag, "right" if step[3] else "left"], rr.get_center().x > band_mid, step[3])
		await _snap(tag)


## Preferences > Units: the label and the bar length follow the setting through `refresh_scale_bar()` (what the menu's
## radio calls), on the same edge, and the setting is restored.
func _units_case(vh) -> void:
	var before := DccSettings.units_mode()
	vh.reset_view()
	await _frames(3)
	var km_text: String = vh._scale_label.text
	DccSettings.set_units_mode("mi")
	vh.refresh_scale_bar()
	await _frames(3)
	var mi_text: String = vh._scale_label.text
	await _snap("units_mi")
	DccSettings.set_units_mode(before)
	vh.refresh_scale_bar()
	await _frames(2)
	_check("units: km label '%s' ends in km" % km_text, km_text.ends_with(" km"))
	_check("units: mi label '%s' ends in mi and is still round" % mi_text,
		RegEx.create_from_string("^(0\\.0*[125]|[125]0*) mi$").search(mi_text) != null)
	_ok("units: restored", vh._scale_label.text, km_text)
