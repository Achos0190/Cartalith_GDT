extends "res://_nwlook_probe.gd"
## Merge-12 window check (2026-12-24): the New world window as one process per form, palette and UI scale, on top of
## `_nwlook_probe.gd`'s legs. Windowed, scratch APPDATA, window lock; run by `run.py` beside this file.
##   --path . --resolution WxH res://_wcheck_probe.tscn -- --wleg all [--ui 1.25] [--light] [--shots <dir>] [--tag T] [--force-touch]
## `all` = fold, tab (not on touch: no keyboard), texts (the nwlook legs), `typed` (values typed with key events arrive), `pixels` (the seed, width and every
## number field read off the drawn picture: ink against field, 4.5:1) and `ink` (the nwlook census of windows). `RESULT` line = result.

func _px_pair(d: Window, le: Control) -> Array:
	var img: Image = d.get_texture().get_image()
	var rf := le.get_global_rect().grow(-2.0)
	## Only what the user can see: clipped by every scroller above it (a row scrolled out reads the neighbour's colours).
	var up: Node = le.get_parent()
	while up != null and up != d:
		if up is ScrollContainer: rf = rf.intersection((up as ScrollContainer).get_global_rect())
		up = up.get_parent()
	if rf.size.x < 4 or rf.size.y < 4: return []
	## The rect is in the window's own units; its picture is in pixels (the UI scale lies between them).
	var sc := float(img.get_size().x) / maxf(1.0, d.get_visible_rect().size.x)
	var r := Rect2i(Rect2(rf.position * sc, rf.size * sc))
	r = r.intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	if r.size.x < 4 or r.size.y < 4: return []
	## The field colour = the most common pixel; the ink = the pixel furthest in luminance from it.
	var counts := {}
	for y in range(r.position.y, r.end.y):
		for x in range(r.position.x, r.end.x):
			var c := img.get_pixel(x, y)
			counts[c.to_html(false)] = counts.get(c.to_html(false), 0) + 1
	var bg_key := ""
	var best := 0
	for k in counts:
		if counts[k] > best:
			best = counts[k]
			bg_key = k
	var bg := Color.html(bg_key)
	var ink := bg
	var far := -1.0
	for k in counts:
		var c := Color.html(k)
		var dl := absf(_lum(c) - _lum(bg))
		if dl > far:
			far = dl
			ink = c
	return [_ratio(ink, bg), ink.to_html(false), bg.to_html(false), sc]


func _w_pixels() -> void:
	var d := await _open()
	await _frames(10)
	var worst := 99.0
	var n := 0
	for sb in d.find_children("*", "SpinBox", true, false):
		if not sb.is_visible_in_tree(): continue
		var le: LineEdit = (sb as SpinBox).get_line_edit()
		## Scroll the row into the scroller first, so the number is read where the user sees it.
		var up: Node = sb.get_parent()
		while up != null and not (up is ScrollContainer): up = up.get_parent()
		if up != null:
			(up as ScrollContainer).ensure_control_visible(sb)
			await _frames(3)
		var p := _px_pair(d, le)
		if p.is_empty():
			print("MEAS pixels %s '%s' not in sight" % [sb.name, le.text])
			continue
		n += 1
		## An editable number is read as drawn (ink pixel against field pixel). A read-only one ("0" of a derived count) is a thin glyph
		## that never covers a whole pixel, so its ink is the theme's, against the field colour as drawn.
		var ratio: float = p[0]
		if not (sb as SpinBox).editable:
			ratio = _ratio(le.get_theme_color("font_uneditable_color"), Color.html(p[2]))
			_ok("%s '%s' is drawn (a glyph pixel 2:1 or more off the field)" % [sb.name, le.text], _ratio(Color.html(p[1]), Color.html(p[2])) >= 2.0, "%s" % [p])
		worst = minf(worst, ratio)
		var nm_ := "seed" if sb == d.seed_input else ("width" if sb == d.width_input else "")
		if nm_ != "": _ok("%s drawn with ink 4.5:1 or better against its field" % nm_, ratio >= 4.5, "%.2f %s" % [ratio, p])
		var alpha := 1.0
		var anc: Node = sb
		while anc != null and not (anc is Window):
			if anc is CanvasItem: alpha *= (anc as CanvasItem).modulate.a * (anc as CanvasItem).self_modulate.a
			anc = anc.get_parent()
		print("MEAS where %s %s rect %s picture %s window %s alpha %.2f font %s" % [sb.name, "/".join(PackedStringArray(String(sb.get_path()).split("/").slice(-5))), le.get_global_rect(), d.get_texture().get_size(), d.get_visible_rect().size, alpha, le.get_theme_color("font_color").to_html(false)])
		print("MEAS pixels %s '%s' [editable=%s] ink #%s on #%s = %.2f:1" % [sb.name, le.text, (sb as SpinBox).editable, p[1], p[2], ratio])
	_ok("every number field drawn at 4.5:1 or better (%d read)" % n, n >= 6 and worst >= 4.5, "worst %.2f" % worst)
	await _shot("pixels")


func _enter() -> void:
	for pr in [true, false]:
		var k := InputEventKey.new()
		k.keycode = KEY_ENTER
		k.physical_keycode = KEY_ENTER
		k.pressed = pr
		get_window().push_input(k)
		await _frames(2)


func _w_typed() -> void:
	var d := await _open()
	for pair in [["seed_input", "4242"], ["width_input", "1600"]]:
		var le: LineEdit = d.get(pair[0]).get_line_edit()
		if DccTheme.is_touch():
			## On touch a field takes the focus from a tap (the keyboard form's Tab/grab_focus is not how a finger gets there).
			_ok("%s takes the focus from a tap" % pair[0], await _cursor(le))
		else:
			le.grab_focus()
		await _frames(3)
		le.select_all()
		await _type(pair[1])
		await _enter()
		await _frames(4)
		_ok("%s: typed %s arrives" % [pair[0], pair[1]], int(d.get(pair[0]).value) == int(pair[1]), "value %s text '%s'" % [d.get(pair[0]).value, le.text])
	await _shot("typed")


func _w_all() -> void:
	for leg in (["fold", "texts", "typed", "pixels"] if DccTheme.is_touch() else ["fold", "tab", "texts", "typed", "pixels"]):
		print("LEG %s" % leg)
		await call("_w_" + leg)
		var d := _dlg()
		if d != null and is_instance_valid(d) and d.visible: await _put_away(d)
		await _frames(10)
	print("LEG ink")
	await _w_ink()


## The legs of this file only, for a second pass over the matrix after the first one's (`all` runs the census too).
func _w_mine() -> void:
	for leg in (["inview", "typed", "pixels"] if DccTheme.is_touch() else ["inview", "tab", "typed", "pixels"]):
		print("LEG %s" % leg)
		await call("_w_" + leg)
		var d := _dlg()
		if d != null and is_instance_valid(d) and d.visible: await _put_away(d)
		await _frames(10)


## The part of `c` the user can see: its rect inside the window and inside every scroller above it, as a share of the rect.
func _in_view(c: Control, d: Window) -> float:
	var r := c.get_global_rect()
	if r.size.x < 1.0 or r.size.y < 1.0: return 1.0
	var vis := Rect2(Vector2.ZERO, d.get_visible_rect().size)
	var clip := r.intersection(vis)
	var up: Node = c.get_parent()
	while up != null and up != d:
		if up is Control and ((up is ScrollContainer) or (up as Control).clip_contents):
			clip = clip.intersection((up as Control).get_global_rect())
		up = up.get_parent()
	return clip.get_area() / r.get_area()


## Seed and Width (the two the owner named) lie wholly in view when the window opens, and so does every other number field after its
## scroller is moved to it: the window is not narrower than what it holds.
func _w_inview() -> void:
	var d := await _open()
	await _frames(10)
	print("MEAS inview window %s visible %s min_size %s" % [d.size, d.get_visible_rect().size, d.min_size])
	for nm in ["seed_input", "width_input"]:
		var f: Control = d.get(nm)
		var share := _in_view(f, d)
		print("MEAS inview %s rect %s share %.2f" % [nm, f.get_global_rect(), share])
		_ok("%s lies wholly in view when the window opens" % nm, share >= 0.99, "%.2f of it" % share)
	var cut := 0
	for sb in d.find_children("*", "Control", true, false):
		if not (sb is SpinBox or sb is OptionButton or sb is Button): continue
		if not sb.is_visible_in_tree(): continue
		var up: Node = sb.get_parent()
		while up != null and not (up is ScrollContainer): up = up.get_parent()
		if up != null:
			(up as ScrollContainer).ensure_control_visible(sb)
		await _frames(1)
		if _in_view(sb, d) < 0.99:
			cut += 1
			print("MEAS inview cut %s %s share %.2f rect %s" % [sb.get_class(), sb.name, _in_view(sb, d), sb.get_global_rect()])
	_ok("every control of the window can be brought wholly into view by its scroller", cut == 0, "%d cut" % cut)
	await _shot("inview")
