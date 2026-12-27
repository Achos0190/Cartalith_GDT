extends "res://_window_margin_verify_probe.gd"
## How New world looks and behaves (owner, 2026-12-24: numbers near-white on a pale field, the seed below the fold at a UI scale of
## 125 or 150 %, Tab from Width jumping to Factions, texts cut off). Windowed, scratch APPDATA, window lock:
##   --path . --resolution WxH res://_nwlook_probe.tscn -- --wleg fit|fold|tab|texts|ink|restack|shrink|shrinkall [--ui 1.5] [--light 1] [--shots <dir>] [--force-touch]
##   (restack: a window that changes size after opening, from `--resolution` to `--to`; run at 1180x720 --ui 1.5 --force-touch.)
## `RESULT` line = the result; no `RESULT` line = no result. The legs are asserted by literal values and by what the window shows.

var _shots_dir := _arg("--shots")


func _ready() -> void:
	super._ready()


func _shot(n: String) -> void:
	if _shots_dir == "": return
	await _frames(8)
	DirAccess.make_dir_recursive_absolute(_shots_dir)
	get_viewport().get_texture().get_image().save_png("%s/%s_%s.png" % [_shots_dir, _arg("--tag", "nw"), n])


func _dlg() -> Window:
	return app.new_world_dialog


func _open() -> Window:
	if _arg("--light") != "" and DccTheme.is_dark():
		app.toggle_theme()
		await _frames(10)
	app.open_new_world()
	await _frames(40)
	## `--whole`: the Whole world chip; `--arch N`: that archetype.
	if _arg("--whole") != "":
		_dlg()._on_extent_chip(1)
		await _frames(8)
	if _arg("--arch") != "":
		_dlg().archetype_input.select(int(_arg("--arch")))
		_dlg()._on_archetype_selected(int(_arg("--arch")))
		await _frames(8)
	return _dlg()


## The seed row and the history lie in sight, or the preview is already at its least height and only then scrolls.
func _w_fold() -> void:
	var d := await _open()
	## The scroller the seed stands in: the preview column's own, or the settings' where the two columns are one.
	var scroll: ScrollContainer = d._left_scroll if d._left_col.get_parent() == d._left_scroll else d._outer_scroll
	var bar := scroll.get_v_scroll_bar()
	var stage: Control = d._preview_stage
	var clip := scroll.get_global_rect()
	var seed_r: Rect2 = d.seed_input.get_global_rect()
	var scrolls := bar.max_value > bar.page + 1.0
	print("MEAS fold dialog %s left scroller %s stage %s seed %s page %.0f of %.0f" % [d.size, scroll.size, stage.size, seed_r, bar.page, bar.max_value])
	_ok("the seed row lies in sight on opening", clip.grow(1).encloses(seed_r) or (scrolls and stage.custom_minimum_size.y <= 150.5 and false), "seed %s in %s" % [seed_r, clip])
	_ok("the seed's column scrolls only when the preview is at its least", not scrolls or stage.custom_minimum_size.y <= 150.5, "stage min %.0f" % stage.custom_minimum_size.y)
	_ok("CONTROL: the preview is drawn", stage.size.y >= 150.0, "%s" % stage.size)
	await _shot("fold")


func _who(c: Control) -> String:
	if c == null: return "none"
	var t := c.get_class()
	var p := c.get_parent()
	if p is SpinBox: return "SpinBox %s" % [p.get_parent().get_child(0).text if p.get_parent().get_child(0) is Label else p.name]
	if c is Button: t += " '%s'" % c.text
	if c is OptionButton: t += " '%s'" % c.text
	return t + " " + str(c.name)


## Tab walks the fields, and each one it reaches is brought into sight. **Which controls Tab reaches is a decision, not a fault**:
## every `Button`, `OptionButton` and switch of this shell is `FOCUS_NONE` (since the first shell, 2026-08-18: `DccTheme.field_box`'s
## "fields are the only focusable controls in it"; a focused button would take Enter and Space from the dialog's own commands), so
## Tab visits the number fields and Generate and passes the dropdowns, the Plates steppers and the switches. This leg pins that
## order (a new stop or a lost one is a change of that decision) and that `follow_focus` keeps each stop in sight.
func _w_tab() -> void:
	var d := await _open()
	## On the touch forms a number field takes focus only once it is tapped (`DccWidgets.touch_focus_field`, so a swipe
	## scrolls instead), so there is no Tab order to walk. What is held there is that parking.
	if DccTheme.is_touch():
		_ok("a number field takes no focus until it is tapped", d.seed_input.get_line_edit().focus_mode == Control.FOCUS_NONE
			and d.width_input.get_line_edit().focus_mode == Control.FOCUS_NONE)
		return
	var order := []
	d.seed_input.get_line_edit().grab_focus()
	await _frames(3)
	var out_of_sight := 0
	for i in 9:
		var f: Control = d.gui_get_focus_owner() if d.has_method("gui_get_focus_owner") else get_viewport().gui_get_focus_owner()
		order.append(_who(f))
		var sc := f.get_parent()
		while sc != null and not sc is ScrollContainer: sc = sc.get_parent()
		if sc != null and not (sc as Control).get_global_rect().grow(1).encloses(f.get_global_rect()):
			out_of_sight += 1
			print("MEAS tab stop %d %s lies outside %s: %s" % [i, order[-1], sc.get_global_rect(), f.get_global_rect()])
		await _key(KEY_TAB)
		await _frames(2)
	print("TAB ", " | ".join(order))
	_ok("Tab visits the fields in the order they stand, then Generate", order.slice(0, 8) == ["SpinBox Seed", "SpinBox Width (km)", "SpinBox Factions", "SpinBox Capitals", "SpinBox Cities", "SpinBox Towns", "SpinBox Villages", "SpinBox Hamlets"] and order[8].begins_with("Button 'Generate"), str(order))
	_ok("every Tab stop is in sight of its scroller", out_of_sight == 0, str(out_of_sight))


## Width of `text` as `c` draws it, in the control's own units.
func _tw(c: Control, text: String, font_name := "font") -> float:
	return c.get_theme_font(font_name).get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, c.get_theme_font_size(font_name + "_size")).x


## Every text of the dialog that is wider than the room its control gives it: a label or button that ellipsises or clips,
## and the selected entry of each dropdown (a dropdown face shows only the chosen one; the rest are notes).
func _cuts(d: Window) -> PackedStringArray:
	var out := PackedStringArray()
	for c in d.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree(): continue
		if c is OptionButton:
			var ob: OptionButton = c
			var was := ob.selected
			var arrow := ob.get_theme_icon("arrow").get_width() if ob.has_theme_icon("arrow") else 12
			var sb := ob.get_theme_stylebox("normal")
			var room := ob.size.x - sb.get_margin(SIDE_LEFT) - sb.get_margin(SIDE_RIGHT) - arrow - ob.get_theme_constant("h_separation") - ob.get_theme_constant("arrow_margin")
			## The face shows the selected entry only; the popup lists every entry in full. A selected entry cut even in a stacked
			## row (the whole row to itself) must carry its full text as the tooltip; beside the label it is a fault. Other entries that would not fit are listed as notes.
			for i in ob.item_count:
				if _tw(ob, ob.get_item_text(i)) > room + 0.5:
					if i != ob.selected:
						print("NOTE entry '%s' of '%s' needs %.0f of %.0f (popup shows it in full)" % [ob.get_item_text(i), ob.name, _tw(ob, ob.get_item_text(i)), room])
						continue
					var par := ob.get_parent()
					if par is GridContainer and (par as GridContainer).columns == 1 and ob.tooltip_text.contains(ob.get_item_text(i)): continue
					out.append("dropdown '%s' item '%s' needs %.0f of %.0f" % [ob.name, ob.get_item_text(i), _tw(ob, ob.get_item_text(i)), room])
		elif (c is Label and (c as Label).autowrap_mode == TextServer.AUTOWRAP_OFF) or c is Button and not c is OptionButton:
			var t: String = c.text
			if t == "": continue
			var sb2: StyleBox = c.get_theme_stylebox("normal") if c is Button else null
			var room2: float = c.size.x - (sb2.get_margin(SIDE_LEFT) + sb2.get_margin(SIDE_RIGHT) if sb2 != null else 0.0)
			var ico: Texture2D = (c as Button).icon if c is Button else null
			if ico != null: room2 -= ico.get_width() + 4
			## A label that ellipsises by the shell's own decision (the phone's slider rows: `DccWidgets.slider` lets the label
			## shrink and ellipsise so the row fits the side sheet) is listed, not failed.
			if c is Label and (c as Label).text_overrun_behavior != TextServer.OVERRUN_NO_TRIMMING and _tw(c, t) > room2 + 0.5:
				print("NOTE ellipsised by design: Label '%s' needs %.0f of %.0f" % [t.substr(0, 40), _tw(c, t), room2])
				continue
			if _tw(c, t) > room2 + 0.5: out.append("%s '%s' needs %.0f of %.0f" % [c.get_class(), t.substr(0, 40), _tw(c, t), room2])
	return out


func _w_texts() -> void:
	var d := await _open()
	d.set_more_open(true)
	await _frames(10)
	var cuts := _cuts(d)
	for c in cuts: print("CUT ", c)
	print("MEAS texts: %d cut" % cuts.size())
	_ok("no text of the New world window is cut", cuts.is_empty(), "%d" % cuts.size())
	await _shot("texts")


## --- Ink against ground (the light colours, the bar 4.5 to 1) ---------------------------------------------------------

func _lum(c: Color) -> float:
	var f := func(v: float) -> float: return v / 12.92 if v <= 0.03928 else pow((v + 0.055) / 1.055, 2.4)
	return 0.2126 * f.call(c.r) + 0.7152 * f.call(c.g) + 0.0722 * f.call(c.b)


func _ratio(a: Color, b: Color) -> float:
	var la := _lum(a)
	var lb := _lum(b)
	return (maxf(la, lb) + 0.05) / (minf(la, lb) + 0.05)


func _over(top: Color, below: Color) -> Color:
	return Color(top.r * top.a + below.r * (1.0 - top.a), top.g * top.a + below.g * (1.0 - top.a), top.b * top.a + below.b * (1.0 - top.a), 1.0)


## The colour a control's own box paints in `state`, null where it paints none.
func _box_bg(c: Control, state: String) -> Variant:
	if c.has_theme_stylebox(state):
		var sb := c.get_theme_stylebox(state)
		if sb is StyleBoxFlat and (sb as StyleBoxFlat).bg_color.a > 0.0: return (sb as StyleBoxFlat).bg_color
	return null


## What lies behind `c`'s own box: the nearest ancestors' boxes, composited from the window down.
func _ground(c: Node) -> Color:
	var layers: Array[Color] = []
	var n := c.get_parent()
	var win: Window = null
	while n != null:
		if n is Window:
			win = n
			break
		if n is Control:
			var b: Variant = null
			if n is ColorRect: b = (n as ColorRect).color
			elif n is TabContainer or n is PanelContainer or n is Panel: b = _box_bg(n, "panel")
			elif n is Button: b = _box_bg(n, "normal")
			if b != null:
				layers.append(b)
				if (b as Color).a >= 0.99: break
		n = n.get_parent()
	var g: Color = DccTheme.c("bg")
	if win != null and layers.is_empty() or (win != null and layers[-1].a < 0.99):
		var wp := win.get_theme_stylebox("panel") if win.has_theme_stylebox("panel") else null
		if wp is StyleBoxFlat and (wp as StyleBoxFlat).bg_color.a > 0.0: g = (wp as StyleBoxFlat).bg_color
	for i in range(layers.size() - 1, -1, -1): g = _over(layers[i], g)
	return g


## A text control's ink against its ground: [class, ratio, text, ink, ground] for each pair under the bar.
func _ink_faults(w: Window) -> Array:
	var out := []
	for c in w.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree() or c.size.x < 6.0 or c.size.y < 6.0: continue
		if c is LineEdit:
			var le: LineEdit = c
			var parent_ground := _ground(le)
			var bg: Variant = _box_bg(le, "read_only" if not le.editable else "normal")
			var g: Color = _over(bg, parent_ground) if bg != null else parent_ground
			var spin := le.get_parent() is SpinBox
			var kind := "number" if spin else "field"
			if le.text != "":
				out.append(_pair(kind, le.get_theme_color("font_color" if le.editable else "font_uneditable_color"), g, le.text, le))
			else:
				out.append(_pair("placeholder", le.get_theme_color("font_placeholder_color"), g, le.placeholder_text, le))
			var sel: Color = le.get_theme_color("selection_color")
			out.append(_pair("selected", le.get_theme_color("font_selected_color"), _over(sel, g), "selection", le))
		elif c is SpinBox:
			var sbx: SpinBox = c
			var lg := _ground(sbx.get_line_edit())
			var lb: Variant = _box_bg(sbx.get_line_edit(), "normal")
			var gg: Color = _over(lb, lg) if lb != null else lg
			## The arrows are drawn in the colour of the icon: the engine (4.8) ignores the `*_icon_modulate` colours (leg arrows2).
			for side in ["up", "down"]:
				var img: Image = sbx.get_theme_icon(side).get_image()
				var ink := Color(0, 0, 0, 0)
				if img != null and not img.is_empty():
					var best := 0.0
					for y in img.get_height():
						for x in img.get_width():
							var px := img.get_pixel(x, y)
							if px.a > best:
								best = px.a
								ink = Color(px.r, px.g, px.b, 1.0)
				out.append(_pair("arrow", ink, gg, side, sbx) if ink.a > 0.0 else ["arrow", 0.0, "no icon", "none", _hex(gg), sbx.name])
		elif c is TextEdit:
			var te: TextEdit = c
			var tb: Variant = _box_bg(te, "normal")
			var tg: Color = _over(tb, _ground(te)) if tb != null else _ground(te)
			out.append(_pair("field", te.get_theme_color("font_color"), tg, "text", te))
	return out.filter(func(p): return p != null)


func _pair(kind: String, ink: Color, ground: Color, what: String, c: Control) -> Variant:
	var r := _ratio(_over(ink, ground), ground)
	return [kind, r, what.substr(0, 24), _hex(ink), _hex(ground), String(c.get_path()).get_slice("/", 3) + "/" + c.name]


## One window of the census after the other, in the palette the run was started with: every field's text, number, arrow,
## placeholder and selection against what lies behind it.
func _w_ink() -> void:
	if _arg("--light") != "" and DccTheme.is_dark():
		app.toggle_theme()
		await _frames(10)
	print("MEAS ink palette dark=%s" % DccTheme.is_dark())
	var c := _census()
	var seen := {}
	var n := 0
	var worst := {}
	for name_ in c:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(12)
		var w := _new_one(before)
		if w == null or not w.visible:
			continue
		n += 1
		for p in _ink_faults(w):
			if p[1] >= 4.5: continue
			var sig := "%s %s on %s" % [p[0], p[3], p[4]]
			if not worst.has(sig): worst[sig] = [0, p[1], "%s: '%s' (%s)" % [name_, p[2], p[5]]]
			worst[sig][0] += 1
		await _put_away(w)
	for sig in worst: print("INK x%d %s  %.2f:1  e.g. %s" % [worst[sig][0], sig, worst[sig][1], worst[sig][2]])
	_ok("CONTROL: windows were looked at", n >= 20, str(n))
	_ok("every field's text, number, arrow, placeholder and selection is 4.5:1 or better", worst.is_empty(), "%d kinds" % worst.size())


func _hex(c: Color) -> String:
	return "#" + c.to_html(false)


## Every extent and every archetype, More options open: what is cut, cramped, outside its scroller or under 4.5 : 1, and whether
## the window jumps (its size, the preview's size) as the choices change.
func _w_survey() -> void:
	var d := await _open()
	d.set_more_open(true)
	await _frames(10)
	var size0: Vector2 = d.size
	var bad := 0
	var sizes := {}
	for ext in [0, 1]:
		d._on_extent_chip(ext)
		await _frames(8)
		for a in d.archetype_input.item_count:
			d.archetype_input.select(a)
			d._on_archetype_selected(a)
			await _frames(8)
			var tag := "extent %d archetype %s" % [ext, d.archetype_input.get_item_text(a)]
			var found := PackedStringArray()
			found.append_array(_faults(d))
			for c in _cuts(d): found.append("cut: " + c)
			for p in _ink_faults(d):
				if p[1] < 4.5: found.append("ink %s %.2f:1 %s" % [p[0], p[1], p[5]])
			for sc in d.find_children("*", "ScrollContainer", true, false):
				if not sc.is_visible_in_tree(): continue
				var r: Rect2 = sc.get_global_rect().grow(1.0)
				for c in sc.find_children("*", "Control", true, false):
					if c.is_visible_in_tree() and c.size.x > 4.0 and c.get_global_rect().end.x > r.end.x + 1.0 and not c is ScrollBar:
						found.append("%s %s runs %.0f past its scroller's right edge" % [c.get_class(), c.name, c.get_global_rect().end.x - r.end.x])
						break
			sizes[str(d.size)] = true
			if not found.is_empty():
				bad += 1
				print("SURVEY %s: %s" % [tag, " ; ".join(found).substr(0, 600)])
	print("MEAS survey dialog sizes seen: %s (opened at %s)" % [sizes.keys(), size0])
	_ok("the window keeps its size as the extent and archetype change", sizes.size() == 1, str(sizes.keys()))
	_ok("nothing cut, outside its scroller or under 4.5 : 1 in any extent and archetype", bad == 0, "%d combinations" % bad)



func _strip_stats(sbx: SpinBox) -> String:
	await _frames(6)
	var im := get_viewport().get_texture().get_image()
	var r := sbx.get_global_rect()
	var x0 := int(r.end.x) - 18
	var dark := 1.0
	var redmost := 0.0
	var n_non_bg := 0
	var bg := im.get_pixel(x0 + 1, int(r.position.y) + 1)
	for y in range(int(r.position.y), int(r.end.y)):
		for x in range(x0, int(r.end.x)):
			var p := im.get_pixel(x, y)
			dark = minf(dark, p.get_luminance())
			redmost = maxf(redmost, p.r - p.g)
			if p.is_equal_approx(bg) == false and absf(p.get_luminance() - bg.get_luminance()) > 0.01: n_non_bg += 1
	return "bg %s darkest lum %.2f redmost %.2f non-bg px %d" % [_hex(bg), dark, redmost, n_non_bg]


func _w_arrows2() -> void:
	var d := await _open()
	var sbx: SpinBox = d.width_input
	print("ARROW default: ", await _strip_stats(sbx))
	sbx.add_theme_color_override("up_icon_modulate", Color(1, 0, 0))
	sbx.add_theme_color_override("down_icon_modulate", Color(1, 0, 0))
	print("ARROW red: ", await _strip_stats(sbx))
	sbx.add_theme_color_override("up_icon_modulate", Color(0, 0, 0))
	sbx.add_theme_color_override("down_icon_modulate", Color(0, 0, 0))
	print("ARROW black: ", await _strip_stats(sbx))


## Whatever the screen gives (a tablet at UI 125 and 150 %, 853 units wide at 150), the window's content fits it: no control of the
## window lies beyond its width, the right column's fields are reachable, nothing scrolls sideways. One archetype, both extents.
## **Every field is inside the window and reads in full** (2026-12-27: on a tablet at a UI scale of 200 %, 1180 x 720, the content needed 748
## units in a 590 window and the Width row lay outside; on a 393 wide phone the content was laid 400 wide). Region and World, More
## options shut and open, the longest seed and width in the boxes. Each field is scrolled to the way a user would, then has to lie
## inside the window and inside every scroller that clips it. Nothing is excused on a phone.
func _w_fit() -> void:
	var d := await _open()
	var bad := 0
	var states := [[0, false], [1, false], [1, true], [0, true]]
	for st in states:
		d._on_extent_chip(st[0])
		if not d._phone: d.set_more_open(st[1])
		await _frames(10)
		d.seed_input.value = 2000000000
		d.width_input.value = 40075
		await _frames(10)
		var found := await _within(d)
		print("MEAS fit extent %d more %s: scale %.3f screen %s window %s at %s, left %s, content needs %s" % [st[0], st[1], d.content_scale_factor, get_viewport().get_visible_rect().size, d.size, d.position, d._left_col.custom_minimum_size.x if d._left_col != null else -1.0, d.get_contents_minimum_size() * d.content_scale_factor])
		if not found.is_empty():
			bad += 1
			print("FIT extent %d more %s: %s" % [st[0], st[1], " ; ".join(found).substr(0, 700)])
		await _shot("fit_%d_%d" % [st[0], int(st[1])])
	_ok("every field of New world is inside the window and reads in full", bad == 0, "%d of %d states" % [bad, states.size()])


## **A main window that changes size with the dialog open** (2026-12-27): the dialog is fitted again without being reopened, and
## what the user typed (not committed) and ticked stays. It failed on a shrink: the dialog was fitted only as it opened.
## `--resolution` is the first size, `--to WxH` the second; the window goes there and back.
func _w_shrink() -> void:
	var d := await _open()
	var first := get_window().size
	var p := _arg("--to", "1000x700").split("x")
	var box: LineEdit = d.seed_input.get_line_edit()
	var at: Vector2 = box.get_global_rect().position + box.get_global_rect().size * Vector2(0.3, 0.5)
	await _click(get_window().get_final_transform() * (at * d.content_scale_factor + Vector2(d.position)))
	await _frames(4)
	_ok("CONTROL: the click put the keys in the seed box", d.gui_get_focus_owner() == box)
	var a := InputEventKey.new()
	a.keycode = KEY_A
	a.ctrl_pressed = true
	a.pressed = true
	get_window().push_input(a)
	await _frames(2)
	for ch in "123456789":
		for down in [true, false]:
			var k := InputEventKey.new()
			k.keycode = KEY_0 + int(ch)
			k.unicode = ch.unicode_at(0) if down else 0
			k.pressed = down
			get_window().push_input(k)
			await _frames(1)
	_ok("CONTROL: the seed is typed and not committed", box.text == "123456789" and int(d.seed_input.value) != 123456789, "%s / %d" % [box.text, int(d.seed_input.value)])
	d.villages_check.button_pressed = not d.villages_check.button_pressed
	var ticked: bool = d.villages_check.button_pressed
	var step := 0
	for sz in [Vector2i(int(p[0]), int(p[1])), first]:
		get_window().size = sz
		await _frames(30)
		d = _dlg()
		step += 1
		var found := await _within(d)
		var win := Rect2(Vector2.ZERO, Vector2(d.size) / d.content_scale_factor)
		var create: Control = d._phone_create if d._phone else d.get_ok_button()
		print("MEAS shrink %d main %s window %s at %s create %s" % [step, sz, d.size, d.position, create.get_global_rect()])
		_ok("step %d: the dialog is still open and every control is inside it and the screen" % step, d.visible and found.is_empty(), " ; ".join(found).substr(0, 500))
		_ok("step %d: Create is inside the window" % step, create.is_visible_in_tree() and win.grow(1).encloses(create.get_global_rect()), "%s in %s" % [create.get_global_rect(), win.size])
		_ok("step %d: the typed seed is still there" % step, d.seed_input.get_line_edit().text == "123456789" and int(d.request().get("seed")) == 123456789, "'%s' / %s" % [d.seed_input.get_line_edit().text, d.request().get("seed")])
		_ok("step %d: the ticked box keeps its tick" % step, d.villages_check.button_pressed == ticked)
		await _shot("shrink%d" % step)


## Every dialog of the census, open while the main window shrinks to `--to`, stays on the screen (the one hook is
## `app.gd::_fit_open_dialogs`, not New World's own). Desktop and tablet; a phone window is the screen.
func _w_shrinkall() -> void:
	var first := get_window().size
	var p := _arg("--to", "900x640").split("x")
	var c := _census()
	var n := 0
	var off := PackedStringArray()
	for name_ in c:
		var before := _shown()
		(c[name_] as Callable).call()
		await _frames(12)
		var w := _new_one(before)
		if w == null or not w.visible or not w is AcceptDialog:
			if w != null: await _put_away(w)
			continue
		n += 1
		get_window().size = Vector2i(int(p[0]), int(p[1]))
		await _frames(20)
		if is_instance_valid(w) and w.visible:
			for f in _faults(w):
				if f.begins_with("off the screen"): off.append("%s [%s] %s" % [name_, w.title, f])
		get_window().size = first
		await _frames(12)
		if is_instance_valid(w): await _put_away(w)
	for f in off: print("OFF ", f)
	_ok("CONTROL: dialogs were looked at", n >= 15, str(n))
	_ok("no open dialog is left partly off a shrunk screen", off.is_empty(), "%d of %d" % [off.size(), n])


## A main window that changes size between openings: two columns, one where two do not fit, two again (2026-12-27,
## `new_world_dialog.gd::_set_stacked`). Start it wide: `--ui 1.5 --force-touch` at 1180x720; `--to WxH` is the narrow size.
func _w_restack() -> void:
	var to := _arg("--to", "1060x720").split("x")
	var first := get_window().size
	var want := [false, true, false]
	var sizes := [first, Vector2i(int(to[0]), int(to[1])), first]
	for i in 3:
		get_window().size = sizes[i]
		await _frames(12)
		app.open_new_world()
		await _frames(30)
		## Asked for each time: a change of window size may rebuild the dialog (MS-1's live re-classification).
		var d := _dlg()
		var stacked: bool = d._left_col.get_parent() == d._body
		var found := await _within(d)
		print("MEAS restack %d main %s units %s window %s left %s stacked %s" % [i, get_window().size, get_viewport().get_visible_rect().size, d.size, d._left_col.custom_minimum_size.x, stacked])
		_ok("opening %d is %s" % [i, "one column" if want[i] else "two columns"], stacked == want[i] and d._left_scroll.visible == not want[i])
		## In two columns the preview heads its column; in one the seed row stands above it.
		var preview_at: int = d._preview_frame.get_index()
		_ok("opening %d: the preview is where the form has it" % i, preview_at == 0 if not want[i] else preview_at > 0, str(preview_at))
		_ok("opening %d: every field inside and in full" % i, found.is_empty(), " ; ".join(found).substr(0, 500))
		await _shot("restack%d" % i)
		d.hide()
		await _frames(8)


## The faults of the open dialog's layout, as words; empty when nothing is.
func _within(d: Window) -> PackedStringArray:
	var found := PackedStringArray(_faults(d))
	var csf := maxf(d.content_scale_factor, 0.01)
	var win := Rect2(Vector2.ZERO, Vector2(d.size) / csf)
	var screen := get_viewport().get_visible_rect().size
	if d.is_embedded() and (d.position.x < -1 or d.position.y < -1 or d.position.x + d.size.x > screen.x + 1 or d.position.y + d.size.y > screen.y + 1):
		found.append("window %s at %s leaves the screen %s" % [d.size, d.position, screen])
	for sc in d.find_children("*", "ScrollContainer", true, false):
		var hb: ScrollBar = (sc as ScrollContainer).get_h_scroll_bar()
		if sc.is_visible_in_tree() and hb.max_value > hb.page + 1.0: found.append("%s is %.0f wide for %.0f" % [sc.name, hb.max_value, hb.page])
	## Nothing at all is laid past the window's sides, containers included (a container wider than the window draws its frame
	## and its right padding off it). A scroller's own content is judged by the scroller above.
	for c in d.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree() or c.size.x < 4.0 or c is ScrollBar: continue
		var rr: Rect2 = c.get_global_rect()
		if rr.position.x < -1.0 or rr.end.x > win.size.x + 1.0:
			found.append("%s %s lies at x %.0f to %.0f in a window %.0f wide" % [c.get_class(), str(c.get_path()).trim_prefix(str(d.get_path())).right(60), rr.position.x, rr.end.x, win.size.x])
			break
	var fields: Array = []
	for c in d.find_children("*", "Control", true, false):
		if c.is_visible_in_tree() and c.size.x >= 4.0 and (c is SpinBox or c is BaseButton or c is Slider or c is Label): fields.append(c)
	var n := 0
	for c: Control in fields:
		var up := c.get_parent()
		while up != null and up != d:
			if up is ScrollContainer and (up as Control).is_visible_in_tree(): (up as ScrollContainer).ensure_control_visible(c)
			up = up.get_parent()
		await get_tree().process_frame
		var r := c.get_global_rect()
		var clip := win
		up = c.get_parent()
		while up != null and up != d:
			if up is ScrollContainer: clip = clip.intersection((up as Control).get_global_rect())
			up = up.get_parent()
		var who := "%s '%s'" % [c.get_class(), (c.text if "text" in c else _who(c))]
		if not clip.grow(1.0).encloses(r):
			found.append("%s at %s is outside %s" % [who, r, clip])
			continue
		n += 1
		if c is SpinBox:
			var le: LineEdit = (c as SpinBox).get_line_edit()
			var box := le.get_theme_stylebox("normal")
			var room := le.size.x - box.get_margin(SIDE_LEFT) - box.get_margin(SIDE_RIGHT)
			if le.right_icon != null: room -= le.right_icon.get_width()
			if _tw(le, le.text) > room + 0.5: found.append("number '%s' needs %.0f of %.0f" % [le.text, _tw(le, le.text), room])
	if n < 8: found.append("only %d fields looked at" % n)
	for sc in d.find_children("*", "ScrollContainer", true, false):
		(sc as ScrollContainer).scroll_vertical = 0
	return found
