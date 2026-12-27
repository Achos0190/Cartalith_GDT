extends Node
## Verifier's own probe of the New World window (not the builder's). Windowed, scratch APPDATA, window lock.
##   -- [--force-touch] --ui F --shots DIR --tag T [--resize "WxH,WxH,..."] [--sweep from,to,step,h] [--contrast 1]
## Every number is measured from the live controls or the framebuffer. RESULT fails=N.

var app: Node
var fails := 0


func _arg(k: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(k) + 1] if a.has(k) else d


func _ok(cond: bool, what: String, detail := "") -> void:
	if not cond: fails += 1
	print("%s %s %s" % ["PASS" if cond else "FAIL", what, detail])


func _fr(n: int) -> void:
	for i in n: await get_tree().process_frame


func _d() -> Window:
	return app.new_world_dialog


func _to_screen(c: Control, local: Vector2) -> Vector2:
	var w := c.get_viewport() as Window
	var p: Vector2 = local * w.content_scale_factor + Vector2(w.position) if w != get_window() else local
	return get_window().get_final_transform() * p


func _reveal(c: Control) -> void:
	var up := c.get_parent()
	while up != null and up != _d():
		if up is ScrollContainer and (up as Control).is_visible_in_tree():
			(up as ScrollContainer).ensure_control_visible(c)
			await _fr(2)
		up = up.get_parent()
	await _fr(2)


## The part of the dialog's own surface a control can be seen in: the window, cut by every scroller above it.
func _clip(c: Control) -> Rect2:
	var d := _d()
	var clip := Rect2(Vector2.ZERO, Vector2(d.size) / d.content_scale_factor)
	var up := c.get_parent()
	while up != null and up != d:
		if up is ScrollContainer: clip = clip.intersection((up as Control).get_global_rect())
		up = up.get_parent()
	return clip


func _click(c: Control, frac := Vector2(0.5, 0.5)) -> void:
	var at := _to_screen(c, c.get_global_rect().position + c.get_global_rect().size * frac)
	var mm := InputEventMouseMotion.new()
	mm.position = at
	mm.global_position = at
	Input.parse_input_event(mm)
	await _fr(2)
	for down in [true, false]:
		var e := InputEventMouseButton.new()
		e.button_index = MOUSE_BUTTON_LEFT
		e.pressed = down
		e.position = at
		e.global_position = at
		Input.parse_input_event(e)
		await _fr(2)
	await _fr(3)


func _key(code: int, uni := 0, ctrl := false) -> void:
	for down in [true, false]:
		var e := InputEventKey.new()
		e.keycode = code
		e.physical_keycode = code
		e.unicode = uni if down else 0
		e.ctrl_pressed = ctrl
		e.pressed = down
		Input.parse_input_event(e)
		await _fr(1)


func _type(le: LineEdit, text: String) -> bool:
	await _reveal(le)
	await _click(le, Vector2(0.3, 0.5))
	var focused := _d().gui_get_focus_owner() == le
	if not focused: return false
	await _key(KEY_A, 0, true)
	for ch in text:
		await _key(KEY_0 + int(ch), ch.unicode_at(0))
	await _fr(3)
	return true


func _room(le: LineEdit) -> float:
	var box := le.get_theme_stylebox("normal")
	var room := le.size.x - box.get_margin(SIDE_LEFT) - box.get_margin(SIDE_RIGHT)
	if le.right_icon != null: room -= le.right_icon.get_width()
	return room


func _need(le: LineEdit) -> float:
	return le.get_theme_font("font").get_string_size(le.text, HORIZONTAL_ALIGNMENT_LEFT, -1, le.get_theme_font_size("font_size")).x


func _fields() -> Array:
	var d := _d()
	return [["seed", d.seed_input, "1987654321"], ["width", d.width_input, "31234"], ["gridw", d.grid_w_input, "1536"], ["gridh", d.grid_h_input, "777"]]


## Rect of every named field (scrolled to as a user would) against what can be seen of it.
func _measure(tag: String, fields: Array) -> void:
	var d := _d()
	for f in fields:
		var s: SpinBox = f[1]
		if not s.is_visible_in_tree():
			print("MEAS %s %s hidden" % [tag, f[0]])
			continue
		await _reveal(s)
		var r := s.get_global_rect()
		var cl := _clip(s)
		var le := s.get_line_edit()
		var inside := cl.grow(1.0).encloses(r)
		var readable := _need(le) <= _room(le) + 0.5
		print("MEAS %s %s rect %s in %s text '%s' needs %.0f of %.0f" % [tag, f[0], r, cl, le.text, _need(le), _room(le)])
		_ok(inside, "%s %s inside the window" % [tag, f[0]], "" if inside else "%s clip %s" % [r, cl])
		_ok(readable, "%s %s text reads in full" % [tag, f[0]], "'%s' %.0f>%.0f" % [le.text, _need(le), _room(le)] if not readable else "")
	## Nothing of the window laid past its sides; no sideways scroll.
	var win := Vector2(d.size) / d.content_scale_factor
	var past: Array = []
	for c in d.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree() or c.size.x < 4 or c is ScrollBar: continue
		var rr: Rect2 = c.get_global_rect()
		if rr.position.x < -1 or rr.end.x > win.x + 1: past.append("%s %.0f..%.0f" % [c.get_class(), rr.position.x, rr.end.x])
	for sc in d.find_children("*", "ScrollContainer", true, false):
		var hb: ScrollBar = (sc as ScrollContainer).get_h_scroll_bar()
		if sc.is_visible_in_tree() and hb.max_value > hb.page + 1: past.append("sideways %s %.0f/%.0f" % [sc.name, hb.max_value, hb.page])
	_ok(past.is_empty(), "%s nothing past the sides (window %.0f)" % [tag, win.x], str(past.slice(0, 4)))
	var ok_b: Array = []
	for b in d.find_children("*", "Button", true, false):
		if b.is_visible_in_tree() and b.text.to_lower().begins_with("create"): ok_b.append(b)
	ok_b.append(d._phone_create if d._phone else d.get_ok_button())
	var screen := get_viewport().get_visible_rect().size
	var dr := Rect2(d.position, d.size)
	_ok(Rect2(Vector2.ZERO, screen).grow(1).encloses(dr), "%s dialog inside the screen" % tag, "" if Rect2(Vector2.ZERO, screen).grow(1).encloses(dr) else "%s in %s" % [dr, screen])
	var vis := false
	for b in ok_b:
		if Rect2(Vector2.ZERO, win).grow(1).encloses(b.get_global_rect()): vis = true
	_ok(vis, "%s Create button inside the window" % tag)


func _stacked() -> String:
	var d := _d()
	if d._phone or d._left_col == null: return "phone"
	return "one" if d._left_col.get_parent() == d.get("_body") else "two"


func _shot(n: String) -> void:
	if _arg("--shots") == "": return
	await _fr(4)
	await RenderingServer.frame_post_draw
	DirAccess.make_dir_recursive_absolute(_arg("--shots"))
	get_viewport().get_texture().get_image().save_png("%s/%s_%s.png" % [_arg("--shots"), _arg("--tag", "x"), n])


func _lum(c: Color) -> float:
	var l := c.srgb_to_linear()
	return 0.2126 * l.r + 0.7152 * l.g + 0.0722 * l.b


## Drawn contrast of every text-bearing control: the background is the commonest colour in its rectangle, the ink the
## colour farthest from it in luminance among pixels that make up at least 0.4 % of the rectangle.
func _contrast(tag: String) -> void:
	var d := _d()
	var seen: Array = []
	var worst: Array = []
	for c in d.find_children("*", "Control", true, false):
		if not c.is_visible_in_tree(): continue
		var t := ""
		var dis := false
		if c is Label: t = c.text
		elif c is Button:
			t = c.text
			dis = c.disabled
		elif c is LineEdit: t = c.text
		if t.strip_edges() == "": continue
		await _reveal(c)
		var r: Rect2 = c.get_global_rect().intersection(_clip(c))
		if r.size.x < c.size.x * 0.6 or r.size.y < c.size.y * 0.6 or r.size.x < 6 or r.size.y < 6: continue
		await RenderingServer.frame_post_draw
		var img := d.get_texture().get_image()
		var sc := float(img.get_width()) / (float(d.size.x) / d.content_scale_factor)
		var px := Rect2i(Vector2i(r.position * sc) + Vector2i.ONE, Vector2i(r.size * sc) - Vector2i(2, 2)).grow(0 if c is Label else -3).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
		if px.size.x < 4 or px.size.y < 4: continue
		var hist := {}
		for y in range(px.position.y, px.end.y):
			for x in range(px.position.x, px.end.x):
				var k := img.get_pixel(x, y).to_rgba32()
				hist[k] = hist.get(k, 0) + 1
		var bg_k := 0
		var bg_n := -1
		for k in hist:
			if hist[k] > bg_n:
				bg_n = hist[k]
				bg_k = k
		var lb := _lum(Color.hex(bg_k))
		var best := 1.0
		var ink := bg_k
		var floor_n := 4
		for k in hist:
			if hist[k] < floor_n: continue
			var l := _lum(Color.hex(k))
			var cr := (maxf(l, lb) + 0.05) / (minf(l, lb) + 0.05)
			if cr > best:
				best = cr
				ink = k
		worst.append([best, "%s '%s'%s ink %s on %s" % [c.get_class(), t.left(36).replace("\n", " "), " (disabled)" if dis else "", Color.hex(ink).to_html(false), Color.hex(bg_k).to_html(false)], dis])
	worst.sort_custom(func(x, y): return x[0] < y[0])
	var low: Array = worst.filter(func(w): return w[0] < 3.0 and not w[2])
	print("MEAS %s contrast measured %d texts; enabled below 3.0: %d; below 4.5: %d" % [tag, worst.size(), low.size(), worst.filter(func(w): return w[0] < 4.5 and not w[2]).size()])
	for w in worst.slice(0, 14):
		print("CR %s %.2f %s" % [tag, w[0], w[1]])
	_ok(worst.size() >= 12, "%s contrast CONTROL: texts measured" % tag, str(worst.size()))


func _open() -> void:
	app.open_new_world()
	await _fr(40)


func _ready() -> void:
	get_tree().create_timer(380.0).timeout.connect(func(): print("RESULT WATCHDOG"); get_tree().quit(3))
	if _arg("--ui") != "": DccSettings.set_ui_scale(float(_arg("--ui")))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _fr(60)
	await _open()
	var d := _d()
	print("MEAS form touch=%s phone=%s tablet=%s main %s units %s dialog %s at %s csf %.3f cols %s dark %s" % [DccTheme.is_touch(), DccTheme.is_phone(), DccTheme.is_tablet(), get_window().size, get_viewport().get_visible_rect().size, d.size, d.position, d.content_scale_factor, _stacked(), DccTheme.is_dark()])
	## The seed, before anything is scrolled.
	var sr: Rect2 = d.seed_input.get_global_rect()
	print("MEAS seed on open %s clip %s in-sight %s" % [sr, _clip(d.seed_input), _clip(d.seed_input).grow(1).encloses(sr)])
	await _shot("open")
	if _arg("--sweep") == "":
		if not d._phone:
			d.set_more_open(true)
			await _fr(12)
		## Real typing into each field that is on screen, then Enter.
		for f in _fields():
			var s: SpinBox = f[1]
			if not s.is_visible_in_tree():
				print("MEAS type %s hidden on this form" % f[0])
				continue
			var got := await _type(s.get_line_edit(), f[2])
			var shown := s.get_line_edit().text
			_ok(got and shown == f[2], "type %s shows the typed value" % f[0], "focus=%s shows '%s'" % [got, shown])
			await _key(KEY_ENTER)
			await _fr(6)
			_ok(int(s.value) == int(f[2]), "type %s value after Enter" % f[0], "%s -> %d" % [f[2], int(s.value)])
		await _fr(20)
		await _measure("typed", _fields())
		await _shot("typed")

	if _arg("--resize") != "":
		## Text typed and NOT committed (no Enter), then the main window changes size with the dialog open.
		var sizes := _arg("--resize").split(",")
		var i := 0
		var expect := 1000000001
		for sz in sizes:
			var p := sz.split("x")
			d = _d()
			expect += 1
			var target: SpinBox = d.seed_input
			var ok_t := await _type(target.get_line_edit(), str(expect))
			_ok(ok_t and target.get_line_edit().text == str(expect), "resize %d pre-type" % i, target.get_line_edit().text)
			var before := _stacked()
			get_window().size = Vector2i(int(p[0]), int(p[1]))
			await _fr(30)
			d = _d()
			if not d.visible:
				_ok(false, "resize %d dialog still open" % i)
				break
			var shown: String = d.seed_input.get_line_edit().text
			var req: Dictionary = d.request()
			print("MEAS resize %d -> %s units %s dialog %s at %s cols %s->%s seed text '%s' value %d request %s same-node %s" % [i, get_window().size, get_viewport().get_visible_rect().size, d.size, d.position, before, _stacked(), shown, int(d.seed_input.value), req.get("seed"), target == d.seed_input])
			_ok(shown == str(expect) and int(req.get("seed")) == expect, "resize %d keeps the typed seed" % i, "'%s' req %s want %d" % [shown, req.get("seed"), expect])
			await _measure("resize%d_%s" % [i, sz], _fields())
			await _shot("resize%d" % i)
			i += 1

	if _arg("--sweep") != "":
		## Main width walked in small steps, down then up, the dialog open throughout: every field inside at every width.
		var q := _arg("--sweep").split(",")
		var lo := int(q[0])
		var hi := int(q[1])
		var st := int(q[2])
		var h := int(q[3])
		var widths: Array = []
		var w := hi
		while w >= lo:
			widths.append(w)
			w -= st
		w = lo + st
		while w <= hi:
			widths.append(w)
			w += st
		var bad := 0
		var log := ""
		if not d._phone:
			d.set_more_open(_arg("--more") != "0")
		for wd in widths:
			get_window().size = Vector2i(wd, h)
			await _fr(14)
			d = _d()
			if _arg("--reopen") != "" or not d.visible:
				d.hide()
				await _fr(6)
				await _open()
				d = _d()
				if not d._phone: d.set_more_open(_arg("--more") != "0")
				await _fr(10)
			var before_fails := fails
			var faults: Array = []
			var win := Vector2(d.size) / d.content_scale_factor
			for f in _fields():
				var s: SpinBox = f[1]
				if not s.is_visible_in_tree(): continue
				await _reveal(s)
				if not _clip(s).grow(1).encloses(s.get_global_rect()): faults.append("%s %s clip %s" % [f[0], s.get_global_rect(), _clip(s)])
			for c in d.find_children("*", "Control", true, false):
				if c.is_visible_in_tree() and c.size.x >= 4 and not c is ScrollBar:
					var rr: Rect2 = c.get_global_rect()
					if rr.position.x < -1 or rr.end.x > win.x + 1:
						faults.append("past %s %.0f..%.0f of %.0f" % [c.get_class(), rr.position.x, rr.end.x, win.x])
						break
			var screen := get_viewport().get_visible_rect().size
			if not Rect2(Vector2.ZERO, screen).grow(1).encloses(Rect2(d.position, d.size)): faults.append("dialog %s at %s in screen %s" % [d.size, d.position, screen])
			var cb: Control = d._phone_create if d._phone else d.get_ok_button()
			if not Rect2(Vector2.ZERO, win).grow(1).encloses(cb.get_global_rect()): faults.append("create %s" % cb.get_global_rect())
			log += "%d:%s%s " % [wd, _stacked(), "" if faults.is_empty() else "!"]
			if not faults.is_empty():
				bad += 1
				print("SWEEP %d %s %s" % [wd, _stacked(), str(faults.slice(0, 3))])
		print("MEAS sweep " + log)
		_ok(bad == 0, "sweep: every width holds its fields", "%d of %d bad" % [bad, widths.size()])

	if _arg("--contrast") != "":
		d = _d()
		d.hide()
		await _fr(10)
		for pass_i in 2:
			if pass_i == 1 or not DccTheme.is_dark():
				app.toggle_theme()
				await _fr(20)
			await _open()
			if not _d()._phone:
				_d().set_more_open(true)
				await _fr(12)
			await _contrast("dark" if DccTheme.is_dark() else "light")
			await _shot("ink_%s" % ("dark" if DccTheme.is_dark() else "light"))
			_d().hide()
			await _fr(10)
	print("RESULT fails=%d" % fails)
	get_tree().quit(1 if fails > 0 else 0)
