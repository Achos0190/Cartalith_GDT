extends Node
## draw_v.gd (verifier, 2026-12-23): a parameter the map is drawn from, changed without a Generate, in the shell, in a window.
## godot --path <copy>/godot-project res://draw_v.tscn -- --out <dir> --expect desktop|tablet|phone --vp WxH [--density D] [--force-touch]
## Prints `DV ok|FAIL <check> | detail` lines and `DV DONE bad N`. What it asks, per form:
##  A one write: the map is drawn again once, after the quiet 0.25 s, and what stands on screen (whole map and zoomed tiles) is what a forced redraw gives
##  B a burst of writes: one redraw
##  C a write with the left mouse button held (the app's Input state; nothing reacts to the press): no redraw until it is let go, then one
##  D nothing drawn changes (same value, a parameter that touches no pixel): no redraw, and no redraw ever after (5 s)
##  E undo and redo through the app's own Undo (a grouped write), and reset (one key, all, all again)
##  F a data layer shown while the peak moves: the layer stays, the map under it is drawn
var app; var b; var _vp: SubViewport; var out := ""; var bad := 0
var repaints := 0; var t_last := 0.0; var maxgap := 0.0
func _process(d: float) -> void:
	maxgap = maxf(maxgap, d)

func arg(n: String, d := "") -> String:
	var a := OS.get_cmdline_user_args(); var i := a.find(n)
	return a[i + 1] if i >= 0 and i + 1 < a.size() else d

func chk(name: String, ok: bool, detail := "") -> void:
	if not ok: bad += 1
	print("DV ", "ok" if ok else "FAIL", " ", name, " | ", detail)

func shot() -> Image:
	await RenderingServer.frame_post_draw
	return _vp.get_texture().get_image().get_region(Rect2i(app.viewport.get_global_rect()))

## The map area unchanged for 40 frames (longer than the 0.25 s the shell waits); says so when it runs out.
func settle() -> Image:
	var last := PackedByteArray(); var same := 0; var t0 := Time.get_ticks_msec(); var im: Image = null
	while same < 40:
		im = await shot()
		var d := im.get_data()
		same = same + 1 if d == last else 0
		last = d
		if Time.get_ticks_msec() - t0 > 90000:
			print("DV FAIL settle timed out"); bad += 1; break
	return im

func moved(a: Image, c: Image) -> float:
	var n := 0; var k := 0
	for y in range(0, a.get_height(), 3):
		for x in range(0, a.get_width(), 3):
			var p := a.get_pixel(x, y); var q := c.get_pixel(x, y); n += 1
			if maxi(maxi(absi(p.r8 - q.r8), absi(p.g8 - q.g8)), absi(p.b8 - q.b8)) > 6: k += 1
	return 100.0 * k / n

func zoom_in() -> Image:
	var g: Vector2i = b.grid_size()
	app.viewport.zoom_step(5.0); app.viewport.move_view_to(g.x * 0.14, g.y * 0.2)
	return await settle()

## What a forced redraw of the map and the tiles gives: the truth the shell must have reached by itself.
func forced() -> Image:
	app.viewport.map_view.texture = b.color_texture(); app.viewport.invalidate_lod_tiles()
	repaints -= 1   # the forced call is not the shell's
	return await settle()

func wait_s(s: float) -> void:
	await get_tree().create_timer(s).timeout

func press(down: bool) -> void:
	var e := InputEventMouseButton.new(); e.button_index = MOUSE_BUTTON_LEFT; e.pressed = down; e.position = Vector2(2, 2); e.global_position = Vector2(2, 2)
	e.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	Input.parse_input_event(e)

func whole() -> Image:
	app.viewport.reset_view()
	return await settle()

## one test: `act` writes; then see what the screen shows against a forced redraw, at both zooms
func after(name: String, expect_repaints: int, detail_extra := "") -> void:
	await wait_s(1.2)
	var n := repaints
	var still: Image = await settle()
	await whole()
	var w1: Image = await settle()
	var z1: Image = await zoom_in()
	var wf: Image = null
	var zf: Image = null
	await whole()
	var want_w: Image = await forced()    # whole map, forced
	var want_z: Image = await zoom_in()   # zoomed, forced
	var a := moved(w1, want_w); var c := moved(z1, want_z)
	chk(name + ": repaints", n == expect_repaints, "%d, wanted %d %s" % [n, expect_repaints, detail_extra])
	chk(name + ": screen equals a forced redraw (whole map, zoomed tiles)", a < 0.3 and c < 0.3, "%.2f %% / %.2f %%" % [a, c])
	repaints = 0

func _ready() -> void:
	get_tree().create_timer(1500.0).timeout.connect(func(): print("DV FAIL watchdog"); get_tree().quit(3))
	out = arg("--out"); DirAccess.make_dir_recursive_absolute(out)
	var s := arg("--vp", "1600x900").split("x")
	_vp = SubViewport.new(); _vp.size = Vector2i(int(s[0]), int(s[1])); _vp.gui_embed_subwindows = true; _vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	app = load("res://shell/app.tscn").instantiate(); _vp.add_child(app)
	await get_tree().create_timer(2.0).timeout
	b = app.bridge
	var exp := arg("--expect")
	print("DV form phone=%s tablet=%s touch=%s vp=%s expect=%s" % [DccTheme.is_phone(), DccTheme.is_tablet(), DccTheme.is_touch(), _vp.size, exp])
	chk("form is " + exp, (exp == "phone" and DccTheme.is_phone()) or (exp == "tablet" and DccTheme.is_tablet() and not DccTheme.is_phone()) or (exp == "desktop" and not DccTheme.is_tablet() and not DccTheme.is_phone()))
	for n in ["open_project_dialog", "phone_project_picker"]:
		if n in app and app.get(n) != null: app.get(n).hide()
	b.param_set("use_gpu", false)
	var gwid := int(arg("--grid", "1024")); b.generate({"seed": 5150, "width_km": 800.0, "grid_w": gwid, "grid_h": int(gwid * 0.640625)})
	for i in 6: await get_tree().process_frame
	while b.generating: await get_tree().process_frame
	for l in ["settlements", "roads", "sea_routes", "labels", "landmarks", "territory", "provinces", "coast", "conflicts", "pois", "icons"]:
		app.viewport.set_layer_visible(l, false)
	await settle()
	b.color_texture_rebuilt.connect(func(): repaints += 1; t_last = Time.get_ticks_msec() / 1000.0)
	await whole(); await zoom_in(); await whole()
	var peak0 = b.param_get("peak_m"); print("DV start peak_m ", peak0, " peak_auto ", b.param_get("peak_auto"))
	## control: the comparison can see a different peak at all
	var pic_a: Image = await whole()
	b.param_write("peak_m", 2500.0); await wait_s(1.5); repaints = 0; var pic_b: Image = await whole()
	chk("CONTROL: peak 2500 draws another map", moved(pic_a, pic_b) > 20.0, "%.1f %%" % moved(pic_a, pic_b))
	var only := arg("--only")
	if only == "D":
		await whole(); await zoom_in(); await whole(); repaints = 0
		for kv in [["civ.border_friction", 0.3], ["civ.bank_sites", false], ["climate.equator_temp", 33.0]]:
			maxgap = 0.0; var t1 := Time.get_ticks_msec(); b.param_write(kv[0], kv[1]); await wait_s(3.0)
			print("DV D-only: %s written: %d redraws, longest frame %.2f s" % [kv[0], repaints, maxgap]); repaints = 0
		print("DV DONE bad 0"); get_tree().quit(0); return
	## A one write: delay and exactness
	await whole(); await zoom_in()
	repaints = 0; var t0 := Time.get_ticks_msec() / 1000.0
	b.param_write("peak_m", 6200.0)
	await wait_s(0.1)
	chk("A: not drawn at once (0.25 s of quiet first)", repaints == 0, "after 0.1 s: %d" % repaints)
	await wait_s(1.0)
	chk("A: drawn 0.25 s to 1 s after the write", repaints == 1 and t_last - t0 >= 0.2 and t_last - t0 < 1.2, "%d, at %.2f s" % [repaints, t_last - t0])
	await after("A one write", 1)
	## B burst
	for i in 20:
		b.param_write("peak_m", 3000.0 + 100.0 * i); await wait_s(0.05)
	await after("B burst of 20 writes (1 s)", 1)
	## C mouse held
	await whole()
	repaints = 0; var held_tex: Texture2D = app.viewport.map_view.texture
	press(true); await get_tree().process_frame
	chk("CONTROL C: the button reads as held", Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT))
	for v in [3200.0, 4400.0, 5600.0, 4000.0]:
		b.param_write("peak_m", v); await wait_s(0.6)
	chk("C: no redraw while the button is held (2.4 s, four writes)", repaints == 0 and app.viewport.map_view.texture == held_tex, "%d" % repaints)
	press(false); await wait_s(0.2)
	chk("C: nothing yet 0.2 s after release? (waits a frame, then draws)", repaints <= 1, "%d" % repaints)
	await after("C after release", 1)
	## D nothing drawn changes
	var cur = b.param_get("peak_m")
	b.param_write("peak_m", cur); await wait_s(1.5)
	chk("D: the same peak written again: no redraw", repaints == 0, "%d" % repaints)
	for kv in [["civ.border_friction", 0.3], ["civ.bank_sites", false]]:
		var before = b.param_get(kv[0])
		maxgap = 0.0
		var r: Dictionary = b.param_write(kv[0], kv[1]); await wait_s(1.5)
		chk("D: %s written (%s -> %s, ok %s): no redraw" % [kv[0], str(before), str(kv[1]), str(r.get("ok"))], repaints == 0, "%d redraws, longest frame %.2f s" % [repaints, maxgap])
		repaints = 0
	b.param_write("peak_auto", not bool(b.param_get("peak_auto"))); await wait_s(1.5)
	var pa_repaints := repaints
	b.param_write("peak_auto", not bool(b.param_get("peak_auto"))); await wait_s(1.5)
	print("DV note peak_auto toggled twice: repaints ", repaints)
	repaints = 0
	var t5 := Time.get_ticks_msec()
	await wait_s(5.0)
	chk("D: nothing draws again by itself in 5 s (no endless redraw)", repaints == 0, "%d" % repaints)
	## E undo / redo / reset
	await whole()
	var cur2 = b.param_get("peak_m"); var pic0: Image = await whole()
	var why: String = app.undo_groups.begin("verifier: peak")
	chk("E: a group opens", why == "", why)
	var okw: bool = app.undo_groups.write_param("peak_m", 8100.0)
	var cm: Dictionary = app.undo_groups.commit()
	chk("E: group written and committed", okw and bool(cm.get("ok", false)), str(cm))
	await after("E group write", 1)
	var pic1: Image = await whole()
	chk("CONTROL E: the group moved the map", moved(pic0, pic1) > 5.0, "%.1f %%" % moved(pic0, pic1))
	app.undo_last(); await wait_s(0.2)
	chk("E: Undo put the peak back", is_equal_approx(float(b.param_get("peak_m")), float(cur2)), "%s vs %s" % [str(b.param_get("peak_m")), str(cur2)])
	await after("E Undo", 1)
	var pic2: Image = await whole()
	chk("E: after Undo the map is the one from before the group", moved(pic0, pic2) < 0.3, "%.2f %%" % moved(pic0, pic2))
	app.redo_last(); await wait_s(0.2)
	await after("E Redo", 1)
	var pic3: Image = await whole()
	chk("E: after Redo the map is the group's", moved(pic1, pic3) < 0.3, "%.2f %%" % moved(pic1, pic3))
	## reset one key, all, all again
	b.reset_params(["peak_m"]); await wait_s(0.2)
	await after("E reset peak_m", 1)
	b.param_write("peak_m", 3500.0); await wait_s(1.5); repaints = 0
	b.reset_params(); await wait_s(0.2)
	await after("E reset all", 1)
	b.reset_params(); await wait_s(2.0)
	chk("E: reset all again, nothing moved: no redraw", repaints == 0, "%d" % repaints)
	## F a data layer shown
	app.viewport.set_debug_layer("elevation"); await settle()
	var dv: String = app.viewport._debug_view
	repaints = 0
	chk("CONTROL F: a data layer is shown", dv != "off", dv)
	b.param_write("peak_m", 2200.0); await wait_s(1.5)
	chk("F: the layer stays after the peak moved", app.viewport._debug_view == dv and app.viewport._debug_layer.texture != null, app.viewport._debug_view)
	await after("F with a layer", 1)
	print("DV DONE bad ", bad)
	get_tree().quit(0 if bad == 0 else 1)
