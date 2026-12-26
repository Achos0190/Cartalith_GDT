extends Node
## Build-trial driver (2026-12-24): an autoload added by a scratch `override.cfg` beside a scratch COPY of the exported app.
## `-- --leg make|open --out <dir>`. make: About text, an 800 km world (seed 4242, 512 x 328) and a planet (seed 777, 1024 x 512)
## generated and saved; open: both opened through `open_project_busy`, picture md5 / settlements / landmarks printed, then a real close
## message posted to the window and "Discard and exit" pressed. Lines `DRV ...`; no `DRV DONE` line = no result.
var app: Node
var b: Node

func _arg(k: String, d := "") -> String:
	var a := OS.get_cmdline_user_args()
	return a[a.find(k) + 1] if a.has(k) else d

func _frames(n: int) -> void:
	for i in n: await get_tree().process_frame

func _sig() -> String:
	var img: Image = b.color_texture().get_image()
	var hc := HashingContext.new(); hc.start(HashingContext.HASH_MD5); hc.update(img.get_data())
	return "pic %s %s settlements %d landmarks %d" % [hc.finish().hex_encode(), img.get_size(), b.settlements().size(), b.landmarks().size()]

func _gen(req: Dictionary, planet: bool) -> void:
	b.param_write("world", planet)
	if planet: b.param_write("tect.plates", 36)
	var t0 := Time.get_ticks_msec()
	b.generate(req, true)
	await _frames(6)
	while b.generating: await get_tree().process_frame
	await _frames(30)
	print("DRV generated %s in %.1f s" % [req, (Time.get_ticks_msec() - t0) / 1000.0])


func _lum(c: Color) -> float:
	var f := func(v: float) -> float: return v / 12.92 if v <= 0.03928 else pow((v + 0.055) / 1.055, 2.4)
	return 0.2126 * f.call(c.r) + 0.7152 * f.call(c.g) + 0.0722 * f.call(c.b)

func _ratio(a: Color, c: Color) -> float:
	return (maxf(_lum(a), _lum(c)) + 0.05) / (minf(_lum(a), _lum(c)) + 0.05)

## Ink (the pixel furthest in luminance from the commonest one) against the field, read off the drawn window.
func _px(d: Window, le: Control) -> String:
	var img: Image = d.get_texture().get_image()
	var sc := float(img.get_size().x) / maxf(1.0, d.get_visible_rect().size.x)
	var rf := le.get_global_rect().grow(-2.0)
	var r := Rect2i(Rect2(rf.position * sc, rf.size * sc)).intersection(Rect2i(Vector2i.ZERO, img.get_size()))
	var counts := {}
	for y in range(r.position.y, r.end.y):
		for x in range(r.position.x, r.end.x):
			var k := img.get_pixel(x, y).to_html(false)
			counts[k] = counts.get(k, 0) + 1
	var bgk := ""; var best := 0
	for k in counts:
		if counts[k] > best: best = counts[k]; bgk = k
	var bg := Color.html(bgk); var ink := bg; var far := -1.0
	for k in counts:
		var dl := absf(_lum(Color.html(k)) - _lum(bg))
		if dl > far: far = dl; ink = Color.html(k)
	return "ink #%s on #%s = %.2f:1" % [ink.to_html(false), bg.to_html(false), _ratio(ink, bg)]

func _ready() -> void:
	get_tree().create_timer(600.0).timeout.connect(func(): print("DRV WATCHDOG"); get_tree().quit(3))
	await _frames(120)
	app = get_tree().current_scene
	b = app.bridge
	var out := _arg("--out")
	DirAccess.make_dir_recursive_absolute(out)
	print("DRV app %s version '%s' build '%s'" % [app.name, app.app_version(), DccShell.build_id()])
	var leg := _arg("--leg")
	if leg == "make":
		app.open_about()
		await _frames(10)
		for d in app.find_children("*", "AcceptDialog", true, false):
			if (d as AcceptDialog).title == "About Cartalith":
				print("DRV about text: %s" % String((d as AcceptDialog).dialog_text).replace("\n", " | "))
				d.hide()
		await _gen({"seed": 4242, "width_km": 800.0, "grid_w": 512, "grid_h": 328}, false)
		print("DRV A %s" % _sig())
		print("DRV A saved %s" % b.save_project(out.path_join("a.ctl")))
		await _gen({"seed": 777, "width_km": 40075.0, "grid_w": 1024, "grid_h": 512}, true)
		print("DRV B %s" % _sig())
		print("DRV B saved %s" % b.save_project(out.path_join("b.ctl")))
		print("DRV DONE make")
		get_tree().quit(0)
	elif leg == "nwlight":
		if DccTheme.is_dark():
			app.toggle_theme()
			await _frames(20)
		print("DRV palette dark=%s" % DccTheme.is_dark())
		app.open_new_world()
		await _frames(60)
		var d: Window = app.new_world_dialog
		for nm in ["seed_input", "width_input"]:
			var f: SpinBox = d.get(nm)
			f.get_line_edit().text = f.get_line_edit().text
			print("DRV %s '%s' %s font %s" % [nm, f.get_line_edit().text, _px(d, f.get_line_edit()), f.get_line_edit().get_theme_color("font_color").to_html(false)])
		get_viewport().get_texture().get_image().save_png(out.path_join("nw_light.png"))
		print("DRV DONE nwlight")
		get_tree().quit(0)
	elif leg == "open":
		for nm in ["a", "b"]:
			var ok: bool = await app.open_project_busy(out.path_join(nm + ".ctl"))
			await _frames(60)
			print("DRV %s opened=%s %s" % [nm.to_upper(), ok, _sig()])
		## The real close: a window message, then the question's destructive answer.
		var hwnd := DisplayServer.window_get_native_handle(DisplayServer.WINDOW_HANDLE)
		var rc := OS.execute("python", ["-I", "-c", "import ctypes,ctypes.wintypes as w; u=ctypes.windll.user32; u.PostMessageW.argtypes=[w.HWND,w.UINT,ctypes.c_size_t,ctypes.c_size_t]; raise SystemExit(0 if u.PostMessageW(%d,0x10,0,0) else 1)" % hwnd])
		print("DRV close posted rc=%d" % rc)
		await _frames(40)
		var pressed := false
		for bt in get_tree().root.find_children("*", "Button", true, false):
			if (bt as Button).text == "Discard and exit" and bt.is_visible_in_tree():
				print("DRV question: pressing '%s'" % (bt as Button).text)
				(bt as Button).pressed.emit()
				pressed = true
				break
		print("DRV DONE open pressed=%s" % pressed)
