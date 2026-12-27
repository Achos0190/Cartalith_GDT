extends Node
## Verifier: Credits opening time (to the first drawn frame), real drag / wheel scroll, last text reachable. RESULT fails=N.
var app: Node
var fails := 0


func _ok(c: bool, what: String, d := "") -> void:
	if not c: fails += 1
	print("%s %s %s" % ["PASS" if c else "FAIL", what, d])


func _fr(n: int) -> void:
	for i in n: await get_tree().process_frame


func _ready() -> void:
	get_tree().create_timer(200.0).timeout.connect(func(): print("RESULT WATCHDOG"); get_tree().quit(3))
	app = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await _fr(90)
	## Baseline frame time.
	var t := Time.get_ticks_usec()
	await _fr(30)
	print("MEAS idle 30 frames %.0f ms" % ((Time.get_ticks_usec() - t) / 1000.0))
	t = Time.get_ticks_usec()
	app.open_credits()
	var call_ms := (Time.get_ticks_usec() - t) / 1000.0
	var worst := 0.0
	var prev := Time.get_ticks_usec()
	var first := -1.0
	for i in 60:
		await RenderingServer.frame_post_draw
		var now := Time.get_ticks_usec()
		if first < 0: first = (now - t) / 1000.0
		worst = maxf(worst, (now - prev) / 1000.0)
		prev = now
	print("MEAS credits call %.0f ms, first frame drawn after %.0f ms, longest frame in the next 60 %.0f ms" % [call_ms, first, worst])
	var dlg: Window = app._credits_dialog
	var text: RichTextLabel = dlg.get_node("%CreditsText")
	var sc := text.get_parent() as ScrollContainer
	await _fr(20)
	var bar := sc.get_v_scroll_bar()
	print("MEAS dialog %s at %s csf %.3f scroll room %.0f of %.0f chars %d phone %s" % [dlg.size, dlg.position, dlg.content_scale_factor, bar.page, bar.max_value, text.get_parsed_text().length(), app.is_phone()])
	_ok(bar.max_value > bar.page * 3, "the text is longer than the room")
	var csf := dlg.content_scale_factor
	var centre: Vector2 = get_window().get_final_transform() * (Vector2(dlg.position) + sc.get_global_rect().get_center() * csf)
	var before := sc.scroll_vertical
	if DccTheme.is_touch():
		for k in 4:
			var down := InputEventScreenTouch.new()
			down.index = 0
			down.pressed = true
			down.position = centre + Vector2(0, 200)
			Input.parse_input_event(down)
			await _fr(2)
			for j in 8:
				var drag := InputEventScreenDrag.new()
				drag.index = 0
				drag.position = centre + Vector2(0, 200 - 50 * (j + 1))
				drag.relative = Vector2(0, -50)
				Input.parse_input_event(drag)
				await _fr(1)
			var up := InputEventScreenTouch.new()
			up.index = 0
			up.pressed = false
			up.position = centre + Vector2(0, -200)
			Input.parse_input_event(up)
			await _fr(20)
		print("MEAS after 4 finger swipes scroll %d" % sc.scroll_vertical)
	else:
		for k in 10:
			for p in [true, false]:
				var w := InputEventMouseButton.new()
				w.button_index = MOUSE_BUTTON_WHEEL_DOWN
				w.pressed = p
				w.position = centre
				w.global_position = centre
				Input.parse_input_event(w)
			await _fr(2)
		print("MEAS after 10 wheel steps scroll %d" % sc.scroll_vertical)
	_ok(sc.scroll_vertical > before + 100, "real input scrolls the text", "%d -> %d" % [before, sc.scroll_vertical])
	## The end: the last licence text is drawn in the room.
	sc.scroll_vertical = int(bar.max_value)
	await _fr(10)
	await RenderingServer.frame_post_draw
	var img := dlg.get_texture().get_image()
	var k := float(img.get_width()) / (float(dlg.size.x) / csf)
	var r := sc.get_global_rect()
	var px := Rect2i(Vector2i((r.position + Vector2(0, r.size.y * 0.5)) * k), Vector2i(Vector2(r.size.x - 16, r.size.y * 0.5 - 4) * k)).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	var hist := {}
	for y in range(px.position.y, px.end.y, 2):
		for x in range(px.position.x, px.end.x, 2):
			var c := img.get_pixel(x, y).to_rgba32()
			hist[c] = hist.get(c, 0) + 1
	var total := 0
	var top := 0
	for c in hist:
		total += hist[c]
		top = maxi(top, hist[c])
	_ok(total - top > total / 100, "text is drawn in the lower half at the bottom of the scroll", "%d inked of %d samples" % [total - top, total])
	var a := OS.get_cmdline_user_args()
	if a.has("--shots"): get_viewport().get_texture().get_image().save_png(a[a.find("--shots") + 1])
	print("RESULT fails=%d" % fails)
	get_tree().quit(1 if fails > 0 else 0)
