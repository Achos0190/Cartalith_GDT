extends "res://_fx08cv_nw.gd"
## Ink of the typed fields and dialog labels, one capture each, by pixel. No scrolling first.

func _hist(img: Image, px: Rect2i) -> String:
	var h := {}
	for y in range(px.position.y, px.end.y):
		for x in range(px.position.x, px.end.x):
			var k := img.get_pixel(x, y).to_rgba32()
			h[k] = h.get(k, 0) + 1
	var bg := 0
	var n := -1
	for k in h:
		if h[k] > n:
			n = h[k]
			bg = k
	var lb := _lum(Color.hex(bg))
	var best := 1.0
	var ink := bg
	for k in h:
		if h[k] < 3: continue
		var l := _lum(Color.hex(k))
		var cr := (maxf(l, lb) + 0.05) / (minf(l, lb) + 0.05)
		if cr > best:
			best = cr
			ink = k
	return "%.2f ink %s bg %s colours %d" % [best, Color.hex(ink).to_html(), Color.hex(bg).to_html(), h.size()]


func _one(tag: String, c: Control, shrink: int) -> void:
	await _reveal(c)
	await _fr(6)
	await RenderingServer.frame_post_draw
	var d := _d()
	var img := d.get_texture().get_image()
	var k := float(img.get_width()) / (float(d.size.x) / d.content_scale_factor)
	var r := c.get_global_rect()
	var px := Rect2i(Vector2i(r.position * k), Vector2i(r.size * k)).grow(-shrink).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	var col: Color = c.get_theme_color("font_color")
	print("INK %s %s rect %s -> %s | theme font %s | img %s" % [DccTheme.is_dark(), tag, r, _hist(img, px), col.to_html(), img.get_size()])


func _ready() -> void:
	get_tree().create_timer(200.0).timeout.connect(func(): print("RESULT WATCHDOG"); get_tree().quit(3))
	if _arg("--ui") != "": DccSettings.set_ui_scale(float(_arg("--ui")))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _fr(60)
	for i in 2:
		if i == 1:
			app.toggle_theme()
			await _fr(20)
		await _open()
		await _fr(60)
		var d := _d()
		if not d._phone:
			d.set_more_open(true)
			await _fr(20)
		d.seed_input.get_line_edit().text = "1987654321"
		await _fr(4)
		for f in _fields():
			if (f[1] as SpinBox).is_visible_in_tree():
				await _one(f[0], (f[1] as SpinBox).get_line_edit(), 3)
		for l in d.find_children("*", "Label", true, false):
			if l.is_visible_in_tree() and l.text in ["Seed", "Plates", "Width (km)", "§ SEED", "Cell size", "Aspect"]:
				await _one(l.text, l, 0)
		d.hide()
		await _fr(10)
	print("RESULT fails=0")
	get_tree().quit(0)
