extends SceneTree
## Tablet sharpness probe (owner report 2026-12-05: "on tablet or the Pad 3 I find the texts and symbols quickly unsharp").
## Reproduces the tablet's scaling mechanism without the shell: the root window gets `content_scale_factor = F` in mode
## DISABLED, which is what `DccShell._apply_unit` does on a tablet (F = density x UI scale; the Pad 3 reads 356 dpi, so
## F = 2.225, `cartalith-native/docs/evidence/ms1-2026-11-07/MEASUREMENTS.md`), then draws the same 12 px text and the
## same 15 px glyph four ways: a Label in the root, a row in an embedded PopupMenu, a Label in an embedded AcceptDialog,
## and a Button whose icon is `DccIcons.get_icon(name, 15)` beside a reference rasterised at 15 x F and presented at 15.
## For each it prints the viewport's oversampling and the sharpness of its ink: the steepest adjacent-pixel luminance step
## (`max|dLum|`, HD-01's measure in `dcc_widgets.gd`: a bitmap magnified k times cannot step more than about 1/k) and the
## count of hard edges (steps over 0.5). Windowed only (`ImageTexture` and the framebuffer are empty headless).
##   godot --path <project copy> -s res://tools/tabsharp_probe.gd --resolution 1600x1000 -- --factor 2.225 --out DIR
## Writes `tabsharp_<factor>.png` into DIR. Text is measured for the reader (2026-12-05 at 2.225: root 0.68, popup 0.50,
## dialog 0.38 on their own lighter panels; all three viewports report oversampling 2.225, and a 1:1 crop reads sharp).
## Exit 1 at F > 1 when the glyph is not rasterised at the drawn size (the check for `DccIcons.canvas_unit`; its mutant,
## the factor dropped from `get_icon`'s raster, turns it red), 0 otherwise, 2 when it could not run.

var _f := 2.225
var _out := ""
var _pop: PopupMenu
var _dlg: AcceptDialog
var _lab: Label
var _btn1: Button
var _btn2: Button


func _initialize() -> void:
	var a := OS.get_cmdline_user_args()
	for i in a.size():
		if a[i] == "--factor":
			_f = float(a[i + 1])
		elif a[i] == "--out":
			_out = a[i + 1]
	var root := get_root()
	root.content_scale_factor = _f
	DccIcons.canvas_unit = _f   ## what `DccShell._apply_unit` sets beside the root's factor
	var bg := ColorRect.new()
	bg.color = Color(0.1, 0.1, 0.11)
	bg.size = Vector2(4000, 4000)
	root.add_child(bg)
	_lab = Label.new()
	_lab.text = "Generate world  Reset one stage"
	_lab.add_theme_font_size_override("font_size", 12)
	_lab.position = Vector2(20, 20)
	root.add_child(_lab)
	_btn1 = Button.new()
	_btn1.icon = DccIcons.get_icon("mountains", 15)
	_btn1.position = Vector2(20, 60)
	root.add_child(_btn1)
	_btn2 = Button.new()
	## The reference, independent of `DccIcons.get_icon`: the same SVG rasterised here at 15 x F texels and presented at 15.
	var svg := '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" width="16" height="16" %s>%s</svg>' 		% [DccIcons.STROKE, DccIcons.PATHS["mountains"]]
	var ref := Image.new()
	ref.load_svg_from_string(svg, roundf(15.0 * _f) / 16.0)
	var ref_tex := ImageTexture.create_from_image(ref)
	ref_tex.set_size_override(Vector2i(15, 15))
	_btn2.icon = ref_tex
	_btn2.position = Vector2(80, 60)
	root.add_child(_btn2)
	_pop = PopupMenu.new()
	_pop.add_theme_font_size_override("font_size", 12)
	for t in ["Generate world", "Reset one stage", "Storage locations…"]:
		_pop.add_item(t)
	root.add_child(_pop)
	_dlg = AcceptDialog.new()
	_dlg.title = "Dialog"
	_dlg.dialog_text = "Generate world  Reset one stage"
	_dlg.get_label().add_theme_font_size_override("font_size", 12)
	root.add_child(_dlg)
	_run.call_deferred()


func _run() -> void:
	for _i in 5:
		await process_frame
	_pop.popup(Rect2i(Vector2i(20, 120), Vector2i.ZERO))
	_dlg.popup(Rect2i(Vector2i(300, 120), Vector2i(320, 120)))
	for _i in 5:
		await process_frame
	for _i in 10:
		await process_frame
	await RenderingServer.frame_post_draw
	var img := get_root().get_texture().get_image()
	if img == null or img.is_empty():
		print("TABSHARP|could not read the framebuffer")
		quit(2)
		return
	if _out != "":
		DirAccess.make_dir_recursive_absolute(_out)
		img.save_png(_out.path_join("tabsharp_%s.png" % str(_f)))
	print("TABSHARP|factor=%.3f root_ovs=%.3f popup_ovs=%.3f dialog_ovs=%.3f" % [_f,
		get_root().get_oversampling(), _pop.get_oversampling(), _dlg.get_oversampling()])
	_measure(img, "root_label", _phys(_lab))
	_measure(img, "popup_rows", _popup_phys())
	_measure(img, "dialog_label", _phys(_dlg.get_label()))
	var d1 := _measure(img, "icon_1x", _phys(_btn1))
	var d2 := _measure(img, "icon_ref", _phys(_btn2))
	var texels := _btn1.icon.get_image().get_width()
	print("TABSHARP|icon texels=%d drawn=%d" % [texels, _btn1.icon.get_width()])
	## The check (factor > 1 only): the shell's 15 px glyph is rasterised at the drawn size (33 texels at 2.225, not 15)
	## and its ink steps like the reference's (measured unfixed: 0.31 against 0.54).
	if _f > 1.0:
		var ok := texels == roundi(15.0 * _f) and d1 >= d2 - 0.05
		print("TABSHARP|%s|glyph raster follows the canvas unit (texels %d, max_dlum %.3f vs reference %.3f)" % ["PASS" if ok else "FAIL", texels, d1, d2])
		quit(0 if ok else 1)
		return
	quit(0)


## Physical rect of `c`. Measured 2026-12-05 in this `-s` SceneTree run: `get_screen_transform()` reads scale 1 at a root
## content scale of 2.225 while the frame draws at 2.225x, so the root's factor is applied here when the transform lacks it.
func _phys(c: Control) -> Rect2:
	var t := c.get_screen_transform()
	var k := _f if is_equal_approx(t.get_scale().x, 1.0) else 1.0
	return Rect2(t.origin * k, c.size * t.get_scale() * k)


func _popup_phys() -> Rect2:
	for ch in _pop.get_children(true):
		if ch is Control:
			return _phys(ch as Control)
	return Rect2()


## max adjacent-pixel luminance step and the count of steps over 0.5, inside `r` (physical px, clipped to the image).
func _measure(img: Image, tag: String, r: Rect2) -> float:
	var x0 := clampi(int(r.position.x), 0, img.get_width() - 2)
	var y0 := clampi(int(r.position.y), 0, img.get_height() - 2)
	var x1 := clampi(int(r.end.x), 1, img.get_width() - 1)
	var y1 := clampi(int(r.end.y), 1, img.get_height() - 1)
	var mx := 0.0
	var hard := 0
	for y in range(y0, y1):
		for x in range(x0, x1):
			var l := img.get_pixel(x, y).get_luminance()
			var d := maxf(absf(l - img.get_pixel(x + 1, y).get_luminance()), absf(l - img.get_pixel(x, y + 1).get_luminance()))
			mx = maxf(mx, d)
			if d > 0.5:
				hard += 1
	print("TABSHARP|%s rect=%s max_dlum=%.4f hard=%d" % [tag, str(r), mx, hard])
	return mx
