extends RefCounted
## Menu visual check (owner request 2026-12-05: "do another check of the menus that there were no visual bugs
## introduced", after IA-0..IA-7, `9a897f03`, Ruling IN item 4, Queue 5a's leftovers, the copy pass `3a41256a`, `e81da68d`
## and `818e158f`). Drives the REAL shell with real input on one form per launch and captures a frame of every menu
## surface for a reader to open: each bar menu (the eight desktop menus, or the short tablet bar's five), every submenu one
## level down, the quick bar (seeded with sixteen pins so its chips and its "…" overflow show) and its "…" menu, the
## right-click / hold context card on a settlement and on bare land, and the cartwheel ring in each domain. The phone's
## MENU sheet and its rows are walked by `phscale_audit_drive.gd` (`PHS_PASS=menus`); this script adds the phone's card,
## ring and quick bar.
## Run: `fennara_drive.py GODOT --shell <form> res://tools/menu_visual_drive.gd --dll … --out …` (a private copy of the
## launcher may add forms), or hosted at a handset's pixels through `vp_drive.py … res://tools/menu_visual_drive.gd OUT edit
## VPxVP DENSITY`.
## Measured on every captured surface, one "MV|BAD|<tag>|<kind>|…" line per finding (a reader still opens every frame):
##   TRUNC     a Label or Button that clips or ellipsises (`clip_text` / `text_overrun_behavior`) and whose text is wider
##             than the room it has: the copy pass's longer strings show here;
##   OFFSCREEN a visible popup's drawn panel, or an embedded window, reaching past the screen;
##   POPCLIP   a PopupMenu narrower than its own contents' minimum (a row cut at the right);
##   SEP       a popup that starts or ends with a separator, or holds two unlabelled separators in a row;
##   EMPTYROW  a non-separator popup row with no text;
##   TAP       on a touch form, a popup row under 44 units tall (font height + the theme's v_separation, in canvas units,
##             which are dp on the tablet).
## Also printed (for the tablet sharpness question, owner 2026-12-05): "MV|OVS|…" with each viewport's oversampling and
## content scale while a popup is open, and "MV|ICON|…" with each glyph's raster against its drawn size. Never asserts a
## constant against itself. One check fails the run (`_hud_overlap`, a "FAIL" line): the map's corner chrome overlapping.
## Protects `ViewportHost._apply_safe_insets`'s phone readout drop; the rest is the walk the 2026-12-05 check ran, kept
## so the next check is one command.
## The eight minor findings of that check each leave a literal check here ("FIX|..." lines, failures through `ctx.error`):
## `_content_check` (no "(▦)" glyph label, no "DccSettings" jargon, no band heading repeating the row under it, "SESSION AND
## LAYOUT" present), `_keyname_check` (accelerators print "Ctrl+[" through `DccTheme.key_name`), `_phone_checks` (a coach tip does
## not stay over the MENU sheet; an empty Recent worlds reads "No recent projects", not "1 item"), `_water_card_check` (the
## card's Drop settlement row is disabled with a reason on open water and live on land) and `_arrow_check` (a tablet's
## submenu arrow is rasterised at the canvas unit).

const TAP_UNITS := 44.0   ## the 44 dp touch floor (canvas TARGETS card), written as a literal

var _ctx
var _app: Node
var _vp: Viewport
var _form := ""
var _touch := false
var _n := 0
var _bad := 0
var _scr := Vector2.ZERO


func _l(s: String) -> void:
	_ctx.log("MV|%s" % s)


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


## A finger down for `secs` then up (touch event plus Godot's emulated mouse), pushed into the shell's viewport.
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


func _press(p: Vector2) -> void:
	if _touch:
		await _touch_at(p, 0.08)
	else:
		await DriveCtx.click(_ctx, p)
	await _ctx.wait(0.4)


func _bad_line(tag: String, kind: String, what: String) -> void:
	_bad += 1
	_l("BAD|%s|%s|%s" % [tag, kind, what])


## The width `s` takes in `c`'s own font at its own size.
func _text_w(c: Control, s: String) -> float:
	var f: Font = c.get_theme_font("font")
	var fs: int = c.get_theme_font_size("font_size")
	var w := 0.0
	for line in s.split("\n"):
		w = maxf(w, f.get_string_size(line, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x)
	return w


## TRUNC scan over every visible Label and Button in the tree (embedded windows included).
func _trunc_scan(tag: String) -> void:
	for n in _app.get_tree().root.find_children("*", "", true, false):
		if not (n is Label or n is Button) or not (n as Control).is_visible_in_tree():
			continue
		var c := n as Control
		var w := c.get_window()
		if w == null or not w.visible:
			continue
		var s: String = c.text
		if s.strip_edges() == "":
			continue
		var clips := false
		var room := c.size.x
		if c is Label:
			var lb := c as Label
			if lb.autowrap_mode != TextServer.AUTOWRAP_OFF:
				continue   ## a wrapping label grows down; its last line is what a clip would cut, read from the frame
			clips = lb.clip_text or lb.text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING
			var sb: StyleBox = lb.get_theme_stylebox("normal")
			if sb != null:
				room -= sb.get_minimum_size().x
		else:
			var b := c as Button
			clips = b.clip_text or b.text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING
			var sb: StyleBox = b.get_theme_stylebox("normal")
			if sb != null:
				room -= sb.get_minimum_size().x
			if b.icon != null and not b.expand_icon and b.icon_alignment != HORIZONTAL_ALIGNMENT_CENTER:
				room -= float(b.icon.get_width()) + float(b.get_theme_constant("h_separation"))
		if not clips:
			continue
		var r := DriveCtx.rect_of(c)
		if not Rect2(Vector2.ZERO, _scr).intersects(r):
			continue   ## scrolled away or parked: not on this frame
		var need := _text_w(c, s)
		if need > room + 1.0:
			_bad_line(tag, "TRUNC", "%s '%s' needs %.0f has %.0f at %s (%s)" % [c.get_class(), s.replace("\n", "/").substr(0, 60), need, room, str(r), str(c.get_path()).substr(0, 140)])


## Checks every visible PopupMenu: on screen, not narrower than its contents, separators, empty rows, touch height.
func _popup_scan(tag: String) -> void:
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		var p := n as PopupMenu
		if not p.visible:
			continue
		var r := Rect2(Vector2(p.position), Vector2(p.size))
		var rows: Array = []
		for i in p.item_count:
			var t := p.get_item_text(i)
			var acc := p.get_item_accelerator(i)
			var sub := p.get_item_submenu_node(i)
			rows.append("%s%s%s%s" % ["---" if p.is_item_separator(i) else "", t,
				(" [%s]" % OS.get_keycode_string(acc)) if acc != 0 else "", " >" if sub != null else ""])
		_accel_check(tag, p)
		var fs := p.get_theme_font_size("font_size")
		var f: Font = p.get_theme_font("font")
		var row_h := f.get_height(fs) + float(p.get_theme_constant("v_separation"))
		_l("POPUP|%s|%s rect=%s csf=%.3f fs=%d row_h=%.1f min=%s rows=%s" % [tag, p.name, str(r), p.content_scale_factor, fs, row_h,
			str(p.get_contents_minimum_size()), " | ".join(rows)])
		## The drawn panel, not the Window: a popup's Window rect carries its shadow margin (measured 2026-12-05: Theme's
		## Window ended 43 px past a 900 px screen while its panel and last row sat on screen, `bottom_crop.png`).
		var inner := r
		for ch in p.get_children(true):
			if ch is Control:
				inner = DriveCtx.rect_of(ch as Control)
				break
		if inner.position.x < -1.0 or inner.position.y < -1.0 or inner.end.x > _scr.x + 1.0 or inner.end.y > _scr.y + 1.0:
			_bad_line(tag, "OFFSCREEN", "popup %s panel %s screen %s" % [p.name, str(inner), str(_scr)])
		if float(p.size.x) + 1.0 < p.get_contents_minimum_size().x:
			_bad_line(tag, "POPCLIP", "popup %s width %d < contents %.0f" % [p.name, p.size.x, p.get_contents_minimum_size().x])
		var last_sep := true
		for i in p.item_count:
			var sep := p.is_item_separator(i)
			var labelled := sep and p.get_item_text(i).strip_edges() != ""
			if sep and not labelled and last_sep:
				_bad_line(tag, "SEP", "popup %s row %d: separator at the top or after another" % [p.name, i])
			if not sep and p.get_item_text(i).strip_edges() == "":
				_bad_line(tag, "EMPTYROW", "popup %s row %d has no text" % [p.name, i])
			last_sep = sep and not labelled
		if p.item_count > 0 and p.is_item_separator(p.item_count - 1) and p.get_item_text(p.item_count - 1).strip_edges() == "":
			_bad_line(tag, "SEP", "popup %s ends with a separator" % p.name)
		if _touch and row_h + 0.5 < TAP_UNITS:
			_bad_line(tag, "TAP", "popup %s row %.1f units tall" % [p.name, row_h])


## Ruling IY item 6, read from the FRAMEBUFFER: every accelerator row of the visible popup `p` shows ink in the accelerator
## column, its right edge sits at the engine's own edge (the items control's right less `item_end_padding`), its width is
## the width of `DccTheme.key_name`'s text ("Ctrl+[" is far narrower than the engine's "Ctrl+BracketLeft"), and its vertical
## centre is the row's label's. A positive control is inside it: the label ink must be found too, or the row is a failure,
## never a pass. A popup with accelerators whose draw never ran fails (a draw hook that is gone leaves the engine text
## hidden and nothing in its place).
func _accel_check(tag: String, p: PopupMenu) -> void:
	var want := 0
	for i in p.item_count:
		if p.get_item_accelerator(i) != 0 and not p.is_item_separator(i):
			want += 1
	if want == 0:
		return
	var items := DccWidgets._popup_items_control(p)
	var rows: Array = items.get_meta("_accel_rows", []) if items != null else []
	if rows.size() != want:
		_accel_fail(tag, "popup %s has %d accelerator rows, %d were drawn" % [p.name, want, rows.size()])
		return
	for i in p.item_count:
		var sn := p.get_item_submenu_node(i)
		if sn != null and sn.visible:
			return   ## an open submenu covers part of this popup's column; the popup is measured on its own frame
	var img := _vp.get_texture().get_image()
	var k := float(img.get_width()) / _scr.x
	var box := DriveCtx.rect_of(items)
	var view := DriveCtx.rect_of(items.get_parent() as Control)   ## the scroll container: a tall popup (the tablet's Edit) clips its rows
	var measured := 0
	var right := (box.end.x) * k
	var end_pad := float(p.get_theme_constant("item_end_padding"))
	var f: Font = p.get_theme_font("font")
	var fs := p.get_theme_font_size("font_size")
	for r in rows:
		var rr: Rect2 = r["rect"]
		if box.position.y + rr.position.y < view.position.y - 0.5 or box.position.y + rr.end.y > view.end.y + 0.5:
			continue   ## scrolled or clipped out of view: not drawn, so not measurable
		measured += 1
		var y0 := int(round((box.position.y + rr.position.y) * k))
		var y1 := int(round((box.position.y + rr.end.y) * k))
		var bg := img.get_pixel(int(right) - 2, (y0 + y1) / 2)
		var w := float(r["w"])
		for engine_name in ["Bracket", "Equal", "Minus"]:   ## Godot's key names: the literal bad outputs, not a read-back of the table
			if String(r["text"]).contains(engine_name):
				_accel_fail(tag, "row %d %s prints the engine's key name" % [int(r["i"]), String(r["text"])])
		var acc := _ink_box(img, int(right - (end_pad + w + 14.0) * k), int(right - 3.0 * k), y0, y1, bg)
		var row := "%s '%s'" % [tag, String(r["text"])]
		if acc.size == Vector2.ZERO:
			_accel_fail(tag, "row %d %s: no ink in the accelerator column" % [int(r["i"]), row])
			continue
		var lab_w := f.get_string_size(p.get_item_text(int(r["i"])), HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		var lab := _ink_box(img, int(round(box.position.x * k)), int(round((box.position.x + minf(lab_w * 0.6, 40.0)) * k)) + int(10.0 * k), y0, y1, bg)
		if lab.size == Vector2.ZERO:
			_accel_fail(tag, "row %d %s: no label ink found (control missing)" % [int(r["i"]), row])
			continue
		var edge := right - end_pad * k
		var d_right := absf(acc.end.x - edge)
		var d_w := acc.size.x - w * k
		var d_y := absf((acc.position.y + acc.size.y / 2.0) - (lab.position.y + lab.size.y / 2.0))
		_l("ACCEL|%s|row %d '%s' ink x %.0f..%.0f (edge %.0f) w %.1f vs %.1f px, centre dy %.1f px (k %.3f)" % [tag, int(r["i"]), String(r["text"]), acc.position.x, acc.end.x, edge, acc.size.x, w * k, d_y, k])
		if d_right > 3.0 * k or d_w > 2.0 * k or d_w < -6.0 * k or d_y > 4.0 * k:
			_accel_fail(tag, "row %d %s: right edge off by %.1f px, width off by %.1f px, centre off by %.1f px" % [int(r["i"]), row, d_right, d_w, d_y])
	if measured == 0:
		_accel_fail(tag, "popup %s: no accelerator row was in view to measure" % p.name)


## Ruling IY item 6: the focus on the first enabled accelerator row. The engine draws a hovered row's accelerator in its hover
## colour, not the accelerator colour, so a leak of its own key name ("Ctrl+BracketLeft") would show only here: the
## frame is measured again with the same bars.
func _accel_hover(tag: String, p: PopupMenu) -> void:
	var items := DccWidgets._popup_items_control(p)
	var rows: Array = items.get_meta("_accel_rows", []) if items != null else []
	var want := -1
	for r in rows:
		if not p.is_item_disabled(int(r["i"])):
			want = int(r["i"])   ## a disabled row cannot take the focus: the first ENABLED accelerator row
			break
	if want < 0:
		return
	var guard := p.item_count + 2
	while p.get_focused_item() != want and guard > 0:
		await DriveCtx.tap_key(_ctx, KEY_DOWN)   ## the menu's own keyboard path, as `_row_by_index` takes it
		guard -= 1
	await _frames(3)
	if p.get_focused_item() != want:
		_accel_fail(tag + "_hover", "Down never focused row %d (focused %d)" % [want, p.get_focused_item()])
		return
	_accel_check(tag + "_hover", p)


## Ruling IY item 6: the shortcuts still fire. Real key events with the modifier (a pushed `InputEventKey`) for the three
## chords whose text the overlay renames; each must emit `id_pressed` for the row that carries that accelerator, so the
## row's own accelerator was never cleared or rebound by the redraw.
func _accel_fire_check() -> void:
	if DccTheme.is_phone():
		## By design (`app.gd`'s Shift+J branch: "the phone's menu bar is a hidden model node where no accelerator
		## fires"; `DccShell._build_phone_shell` parks the bar in `PhoneMenuModel`, `visible = false`). A phone's
		## accelerators are therefore not live, and a touch phone has no Ctrl key; the rows are reached through MENU.
		## So pin the cause instead of a key that cannot fire: every MenuButton is hidden in the tree. Triage of the
		## OUTSTANDING_WORK row (g), 2026-12-09.
		var shown := 0
		var seen := 0
		for n in _app.find_children("*", "MenuButton", true, false):
			seen += 1
			if (n as MenuButton).is_visible_in_tree():
				shown += 1
		_l("FIX|phone menu bar buttons=%d visible=%d (accelerators fire only from a visible bar)" % [seen, shown])
		if seen == 0 or shown != 0:
			_fix_fail("the phone's menu bar is not the hidden model host (buttons %d, visible %d)" % [seen, shown])
		return
	var cases := [["Zoom in", KEY_EQUAL], ["Zoom out", KEY_MINUS], ["Previous context window", KEY_BRACKETLEFT]]
	var found := 0
	for n in _app.find_children("*", "MenuButton", true, false):
		var p: PopupMenu = (n as MenuButton).get_popup()
		for c in cases:
			for i in p.item_count:
				if p.get_item_text(i) != String(c[0]):
					continue
				found += 1
				if p.get_item_accelerator(i) & KEY_CODE_MASK != int(c[1]):
					_fix_fail("%s's accelerator is not the expected key" % String(c[0]))
				var hit: Array = []
				var id := p.get_item_id(i)
				var cb := func(pressed: int) -> void: hit.append(pressed)
				p.id_pressed.connect(cb)
				for down in [true, false]:
					var k := InputEventKey.new()
					k.pressed = down
					k.keycode = c[1]
					k.physical_keycode = c[1]
					k.ctrl_pressed = true
					_vp.push_input(k)
					await _frames(1)
				await _frames(2)
				p.id_pressed.disconnect(cb)
				_l("FIX|accelerator fires %s -> ids %s (row id %d)" % [String(c[0]), str(hit), id])
				if not hit.has(id):
					_fix_fail("Ctrl+%s did not fire '%s'" % [OS.get_keycode_string(c[1]), String(c[0])])
				await _close_all()
	if found == 0:
		_fix_fail("no Zoom in / Zoom out / Previous context window row found to fire")


## The ink's bounding box in `img` over x `x0..x1`, y `y0..y1`: pixels whose colour differs from `bg` by a visible margin.
func _ink_box(img: Image, x0: int, x1: int, y0: int, y1: int, bg: Color) -> Rect2:
	var lo := Vector2(1e9, 1e9)
	var hi := Vector2(-1e9, -1e9)
	for y in range(maxi(y0, 0), mini(y1, img.get_height())):
		for x in range(maxi(x0, 0), mini(x1, img.get_width())):
			var c := img.get_pixel(x, y)
			if absf(c.r - bg.r) + absf(c.g - bg.g) + absf(c.b - bg.b) > 0.30:
				lo = Vector2(minf(lo.x, x), minf(lo.y, y))
				hi = Vector2(maxf(hi.x, x + 1), maxf(hi.y, y + 1))
	return Rect2() if hi.x < 0.0 else Rect2(lo, hi - lo)


func _accel_fail(tag: String, what: String) -> void:
	_l("BAD|%s|ACCEL|%s" % [tag, what])
	_fix_fail("accelerator column: " + what)


## Windows (other than popups) that are open: on screen?
func _window_scan(tag: String) -> void:
	for n in _app.get_tree().root.find_children("*", "Window", true, false):
		var w := n as Window
		if w == _app.get_window() or not w.visible or w is PopupMenu:
			continue
		var r := Rect2(Vector2(w.position), Vector2(w.size))
		_l("WIN|%s|%s %s rect=%s" % [tag, w.get_class(), w.name, str(r)])
		if r.position.x < -1.0 or r.position.y < -1.0 or r.end.x > _scr.x + 1.0 or r.end.y > _scr.y + 1.0:
			_bad_line(tag, "OFFSCREEN", "window %s rect %s screen %s" % [w.name, str(r), str(_scr)])


## One surface: settle, frame, scans.
func _shot(tag: String) -> void:
	await _frames(4)
	await _ctx.wait(0.25)
	_n += 1
	var name := "mv_%s_%02d_%s" % [_form, _n, tag.replace("/", "_").replace(" ", "_").replace("…", "").replace(">", "-").replace(":", "").replace("☰", "burger")]
	await _ctx.capture(name, 4000)   ## full resolution: Fennara downscales to 1280 px by default
	_popup_scan(tag)
	_window_scan(tag)
	_trunc_scan(tag)


func _close_all() -> void:
	for _i in 3:
		await DriveCtx.tap_key(_ctx, KEY_ESCAPE)
		await _ctx.wait(0.12)
	for n in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		if (n as PopupMenu).visible:
			(n as PopupMenu).hide()   ## teardown between surfaces only; each was captured first
	var pm = _app.get("_phone_menu")
	if pm != null and pm.is_open():
		pm.close()
	if _app.context_broker != null:
		if _app.context_broker.card != null and _app.context_broker.card.visible:
			_app.context_broker.card.hide()
		if _app.context_broker.ring_is_open():
			_app.context_broker.ring_close()
	await _ctx.wait(0.3)


func _hide_windows() -> void:
	for w in _app.get_tree().root.find_children("*", "Window", true, false):
		if (w as Window).visible and not (w is PopupMenu) and w != _app.get_window():
			(w as Window).hide()   ## teardown only
	await _ctx.wait(0.3)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_scr = _vp.get_visible_rect().size
	_touch = DccTheme.is_touch()
	var booted := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_form = OS.get_environment("MV_FORM")
	if _form == "":
		_form = booted
	_l("FORM|tag=%s booted=%s touch=%s canvas=%s dp=%s unit=%.4f" % [_form, booted, str(_touch), str(_scr),
		str(DccTheme.layout().get("dp", Vector2.ZERO)), DccTheme.phone_scale()])
	await _start_world()
	await _close_all()
	if booted == "phone":
		await _phone_checks()   ## before the pins are seeded: sixteen QUICK rows push File and Window below the MENU root's fold
	await _seed_pins()
	_content_check()
	_keyname_check()
	await _accel_fire_check()
	_arrow_check()
	await _shot("base")
	_icon_dump("base")
	_hud_overlap("base")
	var fix_only := OS.get_environment("MV_ONLY") == "fix"   ## a mutant run: only the "FIX|" checks, not the whole walk
	if booted != "phone" and (not fix_only or OS.get_environment("MV_MENU") != ""):
		await _bar_menus()
	await _water_card_check()
	if not fix_only:
		await _quick_bar()
		await _card()
		await _ring()
	_l("DONE bad=%d frames=%d" % [_bad, _n])


## Set-up only: past the boot screen, then a small world through the bridge (seed 24601).
func _start_world() -> void:
	for _i in 80:
		if not _find("Continue without a world").is_empty() or not _find("+ NEW WORLD").is_empty():
			break
		await _ctx.wait(0.25)
	var e := _find("Continue without a world")
	if e.is_empty():
		e = _find("+ NEW WORLD")
	if not e.is_empty():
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
	_l("WORLD|up=%s settlements=%d" % [str(bridge.has_world), bridge.settlements().size()])


## Set-up only: sixteen command pins on the quick bar (scratch config), so chips and the "…" overflow are drawn.
func _seed_pins() -> void:
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var added := 0
	for r in idx.all():
		if added >= 16:
			break
		var k := String(r.get("pin_key", ""))
		if k == "" or String(r.get("alias_of", "")) != "":
			continue
		if DccSettings.quick_bar_add("bar", k, String(r.get("title", ""))) == "":
			added += 1
	if _app.get("_quick_bar") != null:
		_app._quick_bar.refresh()
	if _app.get("phone_quick") != null:
		_app.phone_quick.refresh()
	await _ctx.wait(0.5)
	_l("PINS|%d" % added)


## The check this drive carries (the one regression it found that a frame shows and a measurement can name): the map's
## corner chrome must not overlap. `ViewportHost`'s context chip ("WORLD · RESOLVED"), zoom readout, Layers button and
## scale pill, each rect read where it is drawn. On a 384-393 dp phone the chip ran into the readout after a879e3cc
## scaled both (2026-12-05). Reports each overlapping pair through `ctx.error` (a "FAIL" line), so the launcher exits 1.
func _hud_overlap(tag: String) -> void:
	var vh = _app.viewport
	var parts := {}
	for k in ["_vp_context", "_readout_label", "_layers_btn", "_scale_label"]:
		var c = vh.get(k)
		if c is Control and (c as Control).is_visible_in_tree():
			parts[k] = DriveCtx.rect_of(c)
	var keys := parts.keys()
	_l("HUD|%s|%s" % [tag, ", ".join(keys.map(func(k): return "%s=%s" % [k, str(parts[k])]))])
	for i in keys.size():
		for j in range(i + 1, keys.size()):
			var a: Rect2 = parts[keys[i]]
			var b: Rect2 = parts[keys[j]]
			if a.grow(-0.5).intersects(b.grow(-0.5)):
				_bad += 1
				_ctx.error("MV %s: HUD %s %s overlaps %s %s" % [tag, keys[i], str(a), keys[j], str(b)])


## The menu text itself, read from every popup the shell built (visible or not, submenus included): a failure is a
## `ctx.error` line. Vacuous when fewer than ten popups are found, which is itself a failure.
func _content_check() -> void:
	var n := 0
	var window_band := false
	for node in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		var p := node as PopupMenu
		n += 1
		for i in p.item_count:
			var t := p.get_item_text(i)
			var tip := p.get_item_tooltip(i)
			if t.contains("(▦)"):
				_fix_fail("popup %s row '%s' carries a glyph in its label" % [p.name, t])
			if t.contains("DccSettings") or tip.contains("DccSettings"):
				_fix_fail("popup %s row '%s' names DccSettings in user copy" % [p.name, t])
			if p.is_item_separator(i):
				if t == "SESSION AND LAYOUT":
					window_band = true
				if t != "" and i + 1 < p.item_count and p.get_item_text(i + 1).to_lower() == t.to_lower():
					_fix_fail("popup %s band '%s' is repeated by the row under it" % [p.name, t])
	_l("FIX|content popups=%d window_band=%s" % [n, str(window_band)])
	if n < 10:
		_fix_fail("content check saw %d popups: vacuous" % n)
	elif not window_band:
		_fix_fail("Window's 'SESSION AND LAYOUT' band is missing")


func _fix_fail(what: String) -> void:
	_bad += 1
	_ctx.error("MV FIX: " + what)


## Accelerators as a keyboard prints them. The literals are the expected output, not a read-back of the helper's table;
## the quick bar's hint is read through a real command row (desktop only: `DccTheme.key_hint` blanks it on touch).
func _keyname_check() -> void:
	var want := {KEY_MASK_CTRL | KEY_BRACKETLEFT: "Ctrl+[", KEY_MASK_CTRL | KEY_BRACKETRIGHT: "Ctrl+]",
		KEY_MASK_CTRL | KEY_EQUAL: "Ctrl+=", KEY_MASK_CTRL | KEY_MINUS: "Ctrl+-", KEY_MASK_CTRL | KEY_Z: "Ctrl+Z",
		KEY_MASK_SHIFT | KEY_F10: "Shift+F10"}
	for k in want:
		if DccTheme.key_name(int(k)) != String(want[k]):
			_fix_fail("key_name(%d) is '%s', want '%s'" % [int(k), DccTheme.key_name(int(k)), String(want[k])])
	if _touch:
		return
	var idx := CommandIndex.new()
	idx.build(_app, _app.bridge)
	var seen := ""
	for r in idx.all():
		if String(r.get("title", "")) == "Previous context window" and String(r.get("alias_of", "")) == "":
			seen = DccQuickBar.accelerator_text(r)
			break
	_l("FIX|quickbar accel for Previous context window = '%s'" % seen)
	if seen != "Ctrl+[":
		_fix_fail("the quick bar's hint for Previous context window is '%s', want 'Ctrl+['" % seen)


## Tablet only: the popup's submenu arrow is a stroke raster at the canvas unit, presented at its 10 px layout size.
func _arrow_check() -> void:
	var unit := DccIcons.canvas_unit
	var pop: PopupMenu = null
	for node in _app.get_tree().root.find_children("*", "PopupMenu", true, false):
		pop = node as PopupMenu
		break
	if pop == null:
		return
	var ic := pop.get_theme_icon("submenu", "PopupMenu")
	var texels := ic.get_image().get_width() if ic is ImageTexture else -1
	_l("FIX|arrow unit=%.3f texels=%d drawn=%d tablet=%s" % [unit, texels, ic.get_width(), str(DccTheme.is_tablet() and not DccTheme.is_phone())])
	if DccTheme.is_tablet() and not DccTheme.is_phone() and unit > 1.0:
		if ic.get_width() != 10 or absi(texels - int(round(10.0 * unit))) > 1:
			_fix_fail("tablet submenu arrow is %d texels drawn at %d, want 10 x %.3f" % [texels, ic.get_width(), unit])


## Phone only. A coach tip on screen is dismissed when the MENU sheet opens and never starts under it; an empty
## Recent worlds submenu reads "No recent projects" and not "1 item"; Window's band reads SESSION AND LAYOUT.
func _phone_checks() -> void:
	await _close_all()
	var live0 := int(_app._coach_live_count())
	var tip = _app._show_phone_toast("menu visual check tip", null, 30.0)
	_app._coach_live.append(tip)
	await _ctx.wait(0.4)
	_l("FIX|coach live before MENU=%d (was %d before the staged tip)" % [int(_app._coach_live_count()), live0])
	## A fresh profile (`fennara_drive.py --fresh`) shows its first-run coach mark, so `live0` is 1 and the staged toast
	## REPLACES it (one tip at a time): the count stays 1. What must hold is that OUR tip is a live node and at least one
	## tip is on screen; "exactly live0 + 1" was true only on a profile that had already seen its marks (2026-12-09).
	if not is_instance_valid(tip) or int(_app._coach_live_count()) < 1:
		_fix_fail("could not stage a coach tip")
	await DriveCtx.menu_open(_ctx, "File")
	await _ctx.wait(0.5)
	var after := int(_app._coach_live_count())
	var blocked: bool = bool(_app._coach_blocked())
	_l("FIX|coach live with MENU open=%d blocked=%s" % [after, str(blocked)])
	if after != 0:
		_fix_fail("a coach tip stayed over the MENU sheet")
	if not blocked:
		_fix_fail("_coach_blocked() is false while the MENU sheet is open")
	var texts: Array = DriveCtx.dump_ui(_ctx).map(func(e): return str(e["text"]).strip_edges())
	if texts.has("1 item"):
		_fix_fail("a phone row still reads '1 item' (Recent worlds holds only its placeholder)")
	if not texts.has("No recent projects"):
		_fix_fail("File's Recent worlds row does not read 'No recent projects'")
	await _shot("phone_file_menu")
	await _close_all()
	await DriveCtx.menu_open(_ctx, "Window")
	await _ctx.wait(0.5)
	texts = DriveCtx.dump_ui(_ctx).map(func(e): return str(e["text"]).strip_edges())
	if texts.has("WORKSPACE"):
		_fix_fail("Window still has a band named WORKSPACE")
	await _shot("phone_window_menu")
	await _close_all()


## The context card over open water and over land: Drop settlement here is disabled, with a reason, on water (unless
## Snap to water is on) and live on land. Cells are chosen by `sample_cell`'s `water` word, never by position.
func _water_card_check() -> void:
	_app.select_domain("civilization")
	await _ctx.wait(0.5)
	var broker = _app.context_broker
	var g: Vector2 = Vector2(_app.bridge.grid_size()) if _app.bridge.has_method("grid_size") else Vector2(512, 328)
	var water := Vector2(-1, -1)
	var land := Vector2(-1, -1)
	var step := 6
	for y in range(step, int(g.y) - step, step):
		for x in range(step, int(g.x) - step, step):
			var w := String(_app.bridge.sample_cell(x, y).get("water", ""))
			if w == "ocean" and _app.bridge.sample_cell(x + 2, y).get("water", "") == "ocean" 					and (water.x < 0 or Vector2(x, y).distance_to(g * 0.5) < water.distance_to(g * 0.5)):
				water = Vector2(x, y)   ## the ocean cell nearest the centre: on screen, clear of the corner chrome
			elif w == "land" and land.x < 0:
				land = Vector2(x, y)
	_l("FIX|water cell %s land cell %s" % [str(water), str(land)])
	if water.x < 0 or land.x < 0:
		_fix_fail("no ocean or no land cell found for the water-card check")
		return
	for pair in [["water", water, false], ["land", land, true]]:
		var c: Vector2 = pair[1]
		var req: Dictionary = broker.build_request({"gx": c.x + 0.5, "gy": c.y + 0.5, "hits": []})
		var found := false
		for r in broker.collect(req):
			if String((r as Dictionary).get("id", "")) == "civ.drop_settlement":
				found = true
				var en := bool(r.get("enabled", true))
				_l("FIX|drop_settlement on %s enabled=%s reason='%s'" % [pair[0], str(en), String(r.get("reason", ""))])
				if en != bool(pair[2]):
					_fix_fail("Drop settlement here on %s is enabled=%s, want %s" % [pair[0], str(en), str(pair[2])])
				if not en and String(r.get("reason", "")) == "":
					_fix_fail("disabled Drop settlement here carries no reason")
		if not found:
			_fix_fail("no Drop settlement here row on %s" % pair[0])
	await _open_card_at(water.x + 0.5, water.y + 0.5)
	await _shot("card_water")
	await _close_all()


## Every bar menu, then every submenu one level down (Down + Enter on its row opens it).
func _bar_menus() -> void:
	var bar: Array = []
	for n in _app.find_children("*", "MenuButton", true, false):
		var mb := n as MenuButton
		if mb.is_visible_in_tree() and DriveCtx.rect_of(mb).position.y < 80.0:
			bar.append(mb)
	bar.sort_custom(func(a, b): return DriveCtx.rect_of(a).position.x < DriveCtx.rect_of(b).position.x)
	_l("BAR|%s" % ", ".join(bar.map(func(m): return "%s@%s" % [m.text, str(DriveCtx.rect_of(m))])))
	for mb in bar:
		var name := String(mb.text)
		if OS.get_environment("MV_MENU") != "" and OS.get_environment("MV_MENU") != name:
			continue   ## one menu only (a frame for the reader without the whole walk)
		await _close_all()
		if not await DriveCtx.menu_open(_ctx, name):
			if not (_vp is SubViewport):
				_bad_line(name, "NAV", "bar menu did not open")
				continue
			## The `--vp` host stretches the shell's canvas (`size_2d_override`), so a click in canvas units misses; the
			## frame is what this run is for (tablet sharpness), so the popup is shown directly and said so.
			(mb as MenuButton).show_popup()
			await _frames(3)
			_l("NOTE|%s opened by show_popup (hosted)" % name)
		await _ctx.wait(0.3)
		var p: PopupMenu = (mb as MenuButton).get_popup()
		_ovs_dump(name, p)
		await _shot("menu_" + name)
		await _accel_hover(name, p)
		var subs: Array = []
		for i in p.item_count:
			if p.get_item_submenu_node(i) != null and not p.is_item_disabled(i):
				subs.append(i)
		for si in subs:
			var s := p.get_item_text(si)
			await _close_all()
			if not await DriveCtx.menu_open(_ctx, name):
				if not (_vp is SubViewport):
					continue
				(mb as MenuButton).show_popup()   ## hosted: see above
				await _frames(3)
			## Pointer onto the popup's first row, as `ia3_menu_drive.gd::_mouse_row` does (Down needs it there).
			if not _touch:
				DriveCtx._motion(_ctx, Vector2(p.position) + Vector2(float(p.size.x) * 0.5, 22.0))
				await _frames(2)
			if not await _row_by_index(p, si):
				_bad_line(name, "NAV", "submenu row '%s' not reached" % s)
				continue
			await _ctx.wait(0.4)
			await _shot("menu_%s_%s" % [name, String(s)])
	await _close_all()


## Row `i` of open popup `p` taken with Down until it is focused, then Enter (`DriveCtx.click_popup_item` by label
## stops on a band heading of the same name; Window's band was named after its first row until 2026-12-05).
func _row_by_index(p: PopupMenu, i: int) -> bool:
	var guard := p.item_count + 2
	while p.get_focused_item() != i and guard > 0:
		await DriveCtx.tap_key(_ctx, KEY_DOWN)
		guard -= 1
	if p.get_focused_item() != i:
		return false
	await DriveCtx.tap_key(_ctx, KEY_ENTER)
	await _frames(3)
	return true


## Viewport oversampling and content scale of the shell, the open popup and each open window (tablet sharpness).
func _ovs_dump(tag: String, p: Window) -> void:
	var root: Viewport = _app.get_viewport()
	var rs := root.get_final_transform().get_scale().x if root is Window else 1.0
	_l("OVS|%s|shell %s ovs=%.3f override=%.3f final_scale=%.3f csf=%.3f | popup %s ovs=%.3f override=%.3f csf=%.3f screen_scale=%.3f" % [
		tag, root.get_class(), root.get_oversampling(), root.oversampling_override, rs,
		(root as Window).content_scale_factor if root is Window else 0.0,
		p.name, p.get_oversampling(), p.oversampling_override, p.content_scale_factor,
		_popup_screen_scale(p)])


## The drawn glyphs' raster against their drawn size (tablet sharpness): each `DccIcons` TextureRect's applied
## magnification (`DccIcons.ICON_META`) and screen scale, and each Button icon's texels against its layout width.
func _icon_dump(tag: String) -> void:
	var seen := 0
	for n in _app.get_tree().root.find_children("*", "", true, false):
		if seen >= 12:
			break
		if n is TextureRect and (n as Control).is_visible_in_tree() and n.has_meta(DccIcons.ICON_META):
			var t := n as TextureRect
			_l("ICON|%s|rect %s meta_mag=%.3f screen_scale=%.3f texels=%d drawn=%d" % [tag, t.name, float(t.get_meta(DccIcons.ICON_META)),
				t.get_screen_transform().get_scale().x, t.texture.get_image().get_width() if t.texture != null else -1,
				t.texture.get_width() if t.texture != null else -1])
			seen += 1
		elif n is Button and (n as Control).is_visible_in_tree() and (n as Button).icon != null and (n as Button).icon is ImageTexture:
			var b := n as Button
			_l("ICON|%s|button %s texels=%d drawn=%d screen_scale=%.3f" % [tag, str(b.get_path()).get_file(), b.icon.get_image().get_width(),
				b.icon.get_width(), b.get_screen_transform().get_scale().x])
			seen += 1


func _popup_screen_scale(p: Window) -> float:
	for ch in p.get_children(true):
		if ch is Control:
			return (ch as Control).get_screen_transform().get_scale().x
	return 0.0


## The quick bar: its chips in the base frame, its "…" overflow menu and a chip's right-click menu.
func _quick_bar() -> void:
	var qb = _app.get("_quick_bar")
	if qb == null or not (qb as Control).is_visible_in_tree():
		_l("NOTE|no desktop/tablet quick bar on this form")
		return
	var chips: Array = []
	for b in (qb as Node).find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree():
			var r := DriveCtx.rect_of(b)
			chips.append("'%s' %dx%d" % [(b as Button).text, int(r.size.x), int(r.size.y)])
			if _touch and (r.size.x + 0.5 < TAP_UNITS or r.size.y + 0.5 < TAP_UNITS):
				_bad_line("quickbar", "TAP", "chip '%s' %s" % [(b as Button).text, str(r.size)])
	_l("QUICK|%s" % ", ".join(chips))
	var more: Button = qb.get("_more")
	if more != null and more.is_visible_in_tree():
		await _press(DriveCtx.rect_of(more).get_center())
		await _shot("quick_more")
		await _close_all()
	else:
		_l("NOTE|no … chip shown (all pins fit)")
	## A chip's own menu, by a right-click (desktop) or a hold (tablet), as a hand opens it.
	var chip: Button = null
	for b in (qb as Node).get("_chips"):
		if (b as Button).is_visible_in_tree():
			chip = b
			break
	if chip != null:
		var at := DriveCtx.rect_of(chip).get_center()
		if _touch:
			await _touch_at(at, 0.9)
		else:
			DriveCtx._motion(_ctx, at)
			DriveCtx._button(_ctx, at, true, MOUSE_BUTTON_RIGHT)
			await _frames(2)
			DriveCtx._button(_ctx, at, false, MOUSE_BUTTON_RIGHT)
		await _ctx.wait(0.5)
		await _shot("quick_chip_menu")
		await _close_all()


func _cell_screen(x: float, y: float) -> Vector2:
	var ov = _app.viewport.overlay
	return (ov as Control).get_global_transform() * ov._cell_to_screen(Vector2(x, y), ov._displayed_rect())


## The card on the settlement with the most rows (`ia5_ring_card_drive.gd::_best_settlement`), then on bare land.
func _card() -> void:
	var broker = _app.context_broker
	_app.select_domain("civilization")
	await _ctx.wait(0.5)
	var best := -1
	var best_n := -1
	var sets: Array = _app.bridge.settlements()
	for i in mini(sets.size(), 300):
		var s: Dictionary = sets[i]
		var req: Dictionary = broker.build_request({"gx": float(s["x"]) + 0.5, "gy": float(s["y"]) + 0.5,
			"hits": [{"kind": "settlement", "id": i, "label": String(s.get("name", ""))}]})
		var n: int = broker.collect(req).size()
		if n > best_n:
			best_n = n
			best = i
	if best >= 0:
		var s: Dictionary = sets[best]
		await _open_card_at(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
		await _shot("card_settlement")
		if DccTheme.is_phone():
			var pm = _app._phone_menu
			if pm.has_method("_set_peek_detent"):
				pm._set_peek_detent("half", false)   ## the detent named, then re-captured (MISTAKES: capture at the detent)
				await _ctx.wait(0.6)
				await _shot("card_settlement_half")
		await _close_all()
	## bare land: the world's centre (a land cell nearest it).
	var g: Vector2 = Vector2(_app.bridge.grid_size()) if _app.bridge.has_method("grid_size") else Vector2(512, 328)
	await _open_card_at(g.x * 0.5, g.y * 0.5)
	await _shot("card_land")
	await _close_all()


func _open_card_at(x: float, y: float) -> void:
	if DccTheme.is_phone():
		_app.phone_hide_right_sheet()
		await _ctx.wait(0.5)
	_app.viewport.move_view_to(x, y)
	await _ctx.wait(0.8)
	var at := _cell_screen(x, y)
	if _touch:
		await _touch_at(at, 0.85)
	else:
		DriveCtx._motion(_ctx, at)
		await _ctx.wait(0.1)
		DriveCtx._button(_ctx, at, true, MOUSE_BUTTON_RIGHT)
		await _ctx.wait(0.1)
		DriveCtx._button(_ctx, at, false, MOUSE_BUTTON_RIGHT)
	await _ctx.wait(1.0)


## The ring, opened as a hand does (Q over the map on a keyboard form; the tablet's hold opens it beside the card and is
## already in the card frame), in each domain.
func _ring() -> void:
	if DriveCtx._find_ring(_ctx) == null:
		_l("NOTE|no ring on this form (the phone's tools are its tool sheet)")
		return
	for d in DccShell.DOMAINS:
		var dom := String(d["id"])
		_app.select_domain(dom)
		await _ctx.wait(0.5)
		await _close_all()
		var ok: bool = await DriveCtx.menu_open(_ctx, "ring")
		await _ctx.wait(0.4)
		if not ok:
			_l("NOTE|ring did not open by Q in %s" % dom)
			continue
		await _shot("ring_" + dom)
		## the first slot with children: its sub-ring
		var ring := DriveCtx._find_ring(_ctx)
		if ring != null:
			for dir in ring.DIRS:
				var slot: Variant = ring._slots.get(dir)
				if slot is Dictionary and not (slot.get("children", []) as Array).is_empty():
					var st: Dictionary = ring.debug_state()
					await DriveCtx.click(_ctx, Vector2(st["centre"]) + Vector2.from_angle(deg_to_rad(float(ring.ANGLES[dir]))) * float(st["radius"]))
					await _ctx.wait(0.4)
					await _shot("ring_%s_%s" % [dom, String(slot.get("label", dir))])
					break
		await _close_all()
