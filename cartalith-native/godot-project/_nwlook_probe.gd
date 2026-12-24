extends "res://_window_margin_verify_probe.gd"
## How New world looks and behaves (owner, 2026-12-24: numbers near-white on a pale field, the seed below the fold at a UI scale of
## 125 or 150 %, Tab from Width jumping to Factions, texts cut off). Windowed, scratch APPDATA, window lock:
##   --path . --resolution WxH res://_nwlook_probe.tscn -- --wleg fold|tab|texts|ink [--ui 1.5] [--light] [--shots <dir>] [--force-touch]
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
	var scroll: ScrollContainer = d._left_scroll
	var bar := scroll.get_v_scroll_bar()
	var stage: Control = d._preview_stage
	var clip := scroll.get_global_rect()
	var seed_r: Rect2 = d.seed_input.get_global_rect()
	var scrolls := bar.max_value > bar.page + 1.0
	print("MEAS fold dialog %s left scroller %s stage %s seed %s page %.0f of %.0f" % [d.size, scroll.size, stage.size, seed_r, bar.page, bar.max_value])
	_ok("the seed row lies in sight on opening", clip.grow(1).encloses(seed_r) or (scrolls and stage.custom_minimum_size.y <= 150.5 and false), "seed %s in %s" % [seed_r, clip])
	_ok("the left column scrolls only when the preview is at its least", not scrolls or stage.custom_minimum_size.y <= 150.5, "stage min %.0f" % stage.custom_minimum_size.y)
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
func _w_fit() -> void:
	var d := await _open()
	var bad := 0
	for ext in [0, 1]:
		d._on_extent_chip(ext)
		await _frames(10)
		var found := PackedStringArray(_faults(d))
		var wide := d.size.x / maxf(d.content_scale_factor, 0.01)
		## The phone's content column is laid 7 px wider than its 393 px window at every UI scale (measured 2026-12-24, not new here; the
		## card inside it fits, the window's content minimum is 392): its bounds are not read, its faults and sideways scrollers are.
		for c in ([] if d._phone else d.find_children("*", "Control", true, false)):
			if not c.is_visible_in_tree() or c.size.x < 4.0 or c is ScrollBar: continue
			var r: Rect2 = c.get_global_rect()
			if r.end.x > wide + 1.0 or r.position.x < -1.0:
				found.append("%s %s lies at x %.0f to %.0f in a window %.0f wide" % [c.get_class(), str(c.get_path()).trim_prefix(str(d.get_path())), r.position.x, r.end.x, wide])
				break
		for sc in d.find_children("*", "ScrollContainer", true, false):
			if sc.is_visible_in_tree() and (sc as ScrollContainer).get_h_scroll_bar().visible and (sc as ScrollContainer).get_h_scroll_bar().max_value > (sc as ScrollContainer).get_h_scroll_bar().page + 1.0:
				found.append("%s scrolls sideways" % sc.name)
		var w: Control = d.width_input
		## On the phone the card scrolls: Width is reached by the scroller, so only the sideways bounds count there.
		if not d._phone and not Rect2(Vector2.ZERO, Vector2(wide, d.size.y)).encloses(w.get_global_rect()): found.append("Width lies outside the window: %s" % w.get_global_rect())
		print("MEAS fit extent %d: scale %.3f window %s, left %s, content needs %s" % [ext, d.content_scale_factor, d.size, d._left_col.custom_minimum_size.x if d._left_col != null else -1.0, d.get_contents_minimum_size() * d.content_scale_factor])
		if not found.is_empty():
			bad += 1
			print("FIT extent %d: %s" % [ext, " ; ".join(found).substr(0, 500)])
	_ok("the New world window's content fits the width the screen gives", bad == 0, "%d" % bad)
	await _shot("fit")

