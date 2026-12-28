extends Node
## Probe for `shell/export_dialog.gd` (`EXPORT_SCOPE.md` §7 E5, first slice)
## and its menu row `File ▸ Export ▸ Export map image…` (`menus.gd`,
## `ID_EXPORT_MAP_IMAGE`), inside the real shell.
##
##   desktop: Godot_v4.7.1-stable_win64_console.exe --path . --resolution 1600x1000 _exportdialog_probe.tscn
##   phone:   Godot_v4.7.1-stable_win64_console.exe --path . --resolution 393x852 _exportdialog_probe.tscn -- --force-touch
##
## `--force-touch` is `dcc_shell.gd`'s own override and the only user argument
## read; anything else aborts with exit 2. **Windowed, never `--headless`**: the
## export's overlay tiles are `SubViewport` readbacks and the screenshot is the
## framebuffer, and the dummy display driver draws neither (`MISTAKES.md`).
##
## What it protects:
##   1. the menu row is disabled with the no-world reason before a world, and
##      with the busy reason while a generation runs; enabled after;
##   2. the row's id opens the dialog (the real `id_pressed` dispatch), and the
##      dialog fits the viewport;
##   3. sizes: every ladder width listed, 2048 enabled on this world, a refused
##      size carries its reason (`size_refusal` over a forced unaffordable
##      estimate; nothing refused when the platform reports no memory);
##   4. defaults: settlements on, the tier taken from the screen (`match_screen`,
##      2026-12-08: every class shown is "hamlet", a filtered screen gives its
##      smallest shown class; Ruling AZ's "town" is only the dialog's own start), sRGB; Export disabled
##      until a destination is chosen, and with the busy reason while
##      `bridge.generating`;
##   5. a SMALL real export (2048 px) end to end through `ExportOverlay.run`,
##      producing a PNG that decodes at the 2048 px map plus the plate frame round
##      it (`_check_size`, Ruling LC item 14); and a cancel that reports
##      `cancelled` and leaves no file. **Never 32K.**
##   6. an existing destination asks before replacing: declined leaves the file
##      byte-identical and starts nothing; confirmed replaces it;
##   7. the STYLE picker: Current look (default) sends no `style` key; a named
##      engine look sends `style.look`, changes the exported pixels, and leaves
##      the live map's look unchanged;
##   8. JPEG (E5 remainder, 2026-10-18): PNG is the default and sends no
##      `quality`; choosing JPEG shows the QUALITY row, sends `format: jpeg` and
##      `quality: 90`, re-prices the sizes with an "(estimate)" file size, and
##      turns the chosen `.png` destination into `.jpg`; a 2048 px JPEG export
##      end to end is a baseline JFIF (SOI, SOF0) of the same framed size
##      and carries no ICC profile in sRGB; in Display P3 it carries an APP2
##      `ICC_PROFILE` whose profile is a real ICC (`acsp` at byte 36); and the
##      file grows with quality (40 < 90 < 95). **Never 32K.**
## Writes a screenshot `user://_exportdialog_<mode>.png` and prints its path.
## Result: an assertion with screenshots, windowed only (CRLF file). Commands per the header: `--path . --resolution
## 1600x1000 _exportdialog_probe.tscn` (desktop) and `--resolution 393x852 _exportdialog_probe.tscn -- --force-touch`
## (phone); `--force-touch` is the only argument read and anything else prints `ABORT: unrecognised argument <a> -- this
## probe reads --force-touch only` and exits 2. Prints `  ok    |  FAIL  <what>` rows, `== mode <mode>, viewport <size>
## ==`, `== 1. menu row ==` to `== 8. jpeg ==` banners, `  size  <item>` rows, `SHOT <path>` per saved
## screenshot and `RESULT: PASS|FAIL (<n> failed)`. It writes a real 2048 export to disk (section 5). Exit 0 when no
## check failed, 1 otherwise or when the menu row or the dialog is missing, 2 from the watchdog (`WATCHDOG: the probe did
## not finish`).
const Kit := preload("res://_probe_kit.gd")

var _fails := 0

## The size in pixels of every "2048" image this probe writes, pinned as a literal: the fixture's 2048 x 1536 map (384 x 288 cells) with
## the plate frame's 53 px margin on each side. Ruling LC item 14 (owner, 2026-12-21) states it: "The export's 2154x1642 is correct".
const FRAMED_2048 := Vector2i(2154, 1642)

## An export at "2048" is a map 2048 px wide INSIDE the plate frame, so the decoded image is wider (Ruling LA (a), Ruling LC item 14;
## until 2026-12-21 this file expected the image itself to be 2048). Two checks: the image against the finished export's own report
## (`r`: `width`, `height`, `margin_px`, `export_raster.rs`), and against the literal, so that a frame lost from the image AND the
## report still fails. A report without a margin counts as -1, never as "no frame".
func _check_size(what: String, img: Image, r: Dictionary) -> void:
	var got := img.get_size() if img != null else Vector2i.ZERO
	var m := int(r.get("margin_px", -1))
	_ok(int(r.get("width", -1)) == 2048 and got == Vector2i(int(r["width"]) + 2 * m, int(r.get("height", -1)) + 2 * m),
		"%s decodes as the 2048 px map with its %d px margin on each side (%s)" % [what, m, got])
	_ok(got == FRAMED_2048, "%s is %s px, frame included (%s)" % [what, FRAMED_2048, got])

func _ok(cond: bool, what: String) -> void:
	print(("  ok    " if cond else "  FAIL  ") + what)
	if not cond:
		_fails += 1

static func _lum(c: Color) -> float:
	var l := c.srgb_to_linear()
	return 0.2126 * l.r + 0.7152 * l.g + 0.0722 * l.b

## The WCAG contrast of an unticked box as drawn: the most contrasting pixel where its icon is, against the ground at the
## row's far end. 0 when the box is not wholly inside the dialog. Leaves the box as it was.
func _unticked_contrast(d: Window, cb: CheckBox) -> float:
	var was := cb.button_pressed
	cb.set_pressed_no_signal(false)
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var img := get_viewport().get_texture().get_image()
	var xf := d.get_final_transform()
	var r: Rect2 = xf * cb.get_global_rect()
	r.position += Vector2(d.position)
	cb.set_pressed_no_signal(was)
	if not cb.is_visible_in_tree() or not Rect2(Vector2(d.position), Vector2(d.size)).encloses(r) or not Rect2(Vector2.ZERO, Vector2(img.get_size())).encloses(r):
		return 0.0
	var ground := _lum(img.get_pixel(int(r.end.x) - 2, int(r.position.y) + 1))
	var best := 1.0
	var wide := int((float(cb.get_theme_icon("unchecked").get_width()) + 8.0) * xf.get_scale().x)
	for x in range(int(r.position.x), int(r.position.x) + mini(wide, int(r.size.x))):
		for y in range(int(r.position.y), int(r.end.y)):
			var l := _lum(img.get_pixel(x, y))
			best = maxf(best, (maxf(l, ground) + 0.05) / (minf(l, ground) + 0.05))
	return best

func _find_row(n: Node, text: String) -> Array:
	if n is PopupMenu:
		var p := n as PopupMenu
		for i in p.item_count:
			if p.get_item_text(i) == text:
				return [p, i]
	for c in n.get_children(true):
		var r := _find_row(c, text)
		if not r.is_empty():
			return r
	return []

## The JPEG header facts section 8 asserts, read by walking the segments from SOI
## to SOS (ITU-T T.81 B.1: `FF xx`, a big-endian length counting itself):
## `{soi, sof0, sof2, icc_segments, icc_acsp}`. `icc_acsp` is whether the first
## `ICC_PROFILE` chunk's profile has the ICC signature `acsp` at its byte 36.
func _jpeg_facts(b: PackedByteArray) -> Dictionary:
	var out := {"soi": b.size() > 2 and b[0] == 0xFF and b[1] == 0xD8, "sof0": false, "sof2": false,
		"icc_segments": 0, "icc_acsp": false}
	var p := 2
	while p + 4 <= b.size() and b[p] == 0xFF:
		var m: int = b[p + 1]
		var n: int = (b[p + 2] << 8) | b[p + 3]
		if m == 0xC0:
			out["sof0"] = true
		elif m == 0xC2:
			out["sof2"] = true
		elif m == 0xE2 and n >= 16 and b.slice(p + 4, p + 16).get_string_from_ascii() == "ICC_PROFILE":
			if int(out["icc_segments"]) == 0:
				var prof := p + 4 + 14
				out["icc_acsp"] = b.slice(prof + 36, prof + 40).get_string_from_ascii() == "acsp"
			out["icc_segments"] = int(out["icc_segments"]) + 1
		if m == 0xDA:
			break
		p += 2 + n
	return out

func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		if a != "--force-touch":
			print("ABORT: unrecognised argument %s -- this probe reads --force-touch only" % a)
			get_tree().quit(2)
			return
	get_tree().create_timer(600.0).timeout.connect(func() -> void:
		print("WATCHDOG: the probe did not finish")
		get_tree().quit(2))
	var app: Node = load("res://shell/app.tscn").instantiate()
	add_child(app)
	await get_tree().create_timer(1.0).timeout
	var mode := "phone" if app.is_phone() else "desktop"
	print("== mode %s, viewport %s ==" % [mode, get_viewport().get_visible_rect().size])
	var bridge: Node = app.bridge

	print("== 1. menu row ==")
	var row := _find_row(app, "Export map image…")
	_ok(not row.is_empty(), "File ▸ Export carries 'Export map image…' (SM-3)")
	if row.is_empty():
		get_tree().quit(1)
		return
	var pm: PopupMenu = row[0]
	var idx: int = row[1]
	pm.about_to_popup.emit()
	_ok(pm.is_item_disabled(idx) and pm.get_item_tooltip(idx).begins_with("No world"),
		"before a world: disabled, reason '%s'" % pm.get_item_tooltip(idx))
	bridge.generate({"seed": 9137, "width_km": 1200.0, "grid_w": 384, "grid_h": 288,
		"archetype": "", "villages": true})
	if bridge.generating:
		pm.about_to_popup.emit()
		_ok(pm.is_item_disabled(idx) and pm.get_item_tooltip(idx).contains("generation"),
			"while generating: disabled, reason '%s'" % pm.get_item_tooltip(idx))
	else:
		print("  note  generation finished synchronously; busy reason not observed")
	while bridge.generating:
		await get_tree().create_timer(0.25).timeout
	await get_tree().create_timer(1.0).timeout
	if app.open_project_dialog:
		app.open_project_dialog.hide()
	for _f in 6:
		await get_tree().process_frame
	pm.about_to_popup.emit()
	_ok(not pm.is_item_disabled(idx), "with a world: enabled")

	print("== 2. opens and fits ==")
	pm.id_pressed.emit(pm.get_item_id(idx))
	for _f in 4:
		await get_tree().process_frame
	var d: AcceptDialog = app.export_dialog
	_ok(d != null and d.visible, "the row's id opens the dialog")
	if d == null:
		get_tree().quit(1)
		return
	var vp := get_viewport().get_visible_rect().size
	var rect := Rect2(Vector2(d.position), Vector2(d.size))
	_ok(rect.position.x >= 0 and rect.position.y >= 0 and rect.end.x <= vp.x + 0.5 and rect.end.y <= vp.y + 0.5,
		"dialog %s inside the viewport %s" % [rect, vp])

	print("== 3. sizes ==")
	var sizes: OptionButton = d.get("_sizes")
	var widths: Array = d.get("_widths")
	_ok(sizes.item_count == widths.size() and widths.size() >= 5, "%d sizes listed: %s" % [sizes.item_count, widths])
	var i2048 := widths.find(2048)
	_ok(i2048 >= 0 and not sizes.is_item_disabled(i2048), "2048 is offered and enabled")
	for i in sizes.item_count:
		if sizes.is_item_disabled(i):
			_ok(sizes.get_item_tooltip(i) != "", "disabled %d carries a reason: %s" % [widths[i], sizes.get_item_tooltip(i)])
		print("  size  %s%s" % [sizes.get_item_text(i), "  [disabled]" if sizes.is_item_disabled(i) else ""])
	var DLG = d.get_script()
	_ok(DLG.size_refusal({"ok": true, "band_affordable": false, "band_peak_bytes": 2.0e9, "memory_available": 1.0e9}).contains("2.00 GB"),
		"an unaffordable band is refused with its figures")
	_ok(DLG.size_refusal({"ok": true, "bands": 5, "band_peak_bytes": 2.0e9}) == "",
		"no reported memory refuses nothing")

	print("== 4. defaults and refusals ==")
	var o: Dictionary = d.options()
	## `match_screen` (EXPORT_SCOPE §7, 2026-12-08) starts a plain open from what the screen shows: this fresh world shows
	## every settlement class, so the tier is the smallest, "hamlet". This read "town" (Ruling AZ's own start, the
	## dialog's `DEFAULT_TIER`) until 2026-12-19, when the probe, not the dialog, was found stale.
	_ok(o["content"].get("settlements") == true and o["content"].get("settlement_tier") == "hamlet",
		"settlements on, tier from the screen (every class shown -> hamlet): %s" % o["content"])
	## The positive control: a screen that hides villages and hamlets gives "town", so the tier really follows it.
	var ovl: Node = app.viewport.overlay
	ovl.set_settlement_kind_visible("village", false)
	ovl.set_settlement_kind_visible("hamlet", false)
	d.match_screen()
	_ok(d.options()["content"].get("settlement_tier") == "town",
		"villages and hamlets hidden on the screen -> tier town: %s" % d.options()["content"])
	ovl.set_settlement_kind_visible("village", true)
	ovl.set_settlement_kind_visible("hamlet", true)
	d.match_screen()
	_ok(o["color_space"] == "sRGB", "colour space defaults to sRGB")
	## Ruling KW (a): there is no Rivers switch; an export always draws them (the engine default), so the dialog sends no `rivers` key.
	_ok(not o["content"].has("rivers") and not d._layer_boxes.has("rivers"), "no Rivers switch, no rivers key sent: %s" % o["content"])
	_ok(d.export_refusal() == "Choose where to save the image.", "no destination: '%s'" % d.export_refusal())
	bridge.generating = true
	_ok(d.export_refusal().contains("generation"), "while generating: '%s'" % d.export_refusal())
	bridge.generating = false

	var dir := ProjectSettings.globalize_path("user://_exportdialog_probe")
	DirAccess.make_dir_recursive_absolute(dir)
	var path := dir.path_join("dlg_%s.png" % mode)
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(path)
	sizes.select(i2048)
	d.set_destination(path)
	_ok(d.export_refusal() == "", "2048 with a destination: Export enabled")
	await get_tree().create_timer(0.5).timeout
	var shot := "user://_exportdialog_%s.png" % mode
	await Kit.steady(app)
	get_viewport().get_texture().get_image().save_png(shot)
	print("SHOT %s" % ProjectSettings.globalize_path(shot))

	## Godot's own unticked box is 1.8 to 1 on this ground; 3 to 1 is WCAG's floor for a control's edge.
	var measured: Array = []
	var faint: PackedStringArray = []
	for cb in d.find_children("*", "CheckBox", true, false):
		var c: float = await _unticked_contrast(d, cb)
		if c > 0.0:
			measured.append(snappedf(c, 0.01))
			if c < 3.0:
				faint.append("'%s' %.2f" % [cb.text, c])
	_ok(measured.size() >= 4 and faint.is_empty(), "every unticked box in view stands 3:1 off its ground: %s, faint %s" % [measured, faint])

	print("== 5. a real 2048 export, then a cancel ==")
	var seen := [0.0]
	d.get("_bar").value_changed.connect(func(v: float): seen[0] = maxf(seen[0], v))
	d.start_export()
	var res: Dictionary = await d.export_finished
	_ok(bool(res.get("ok", false)), "export ok: %s" % res)
	var f := FileAccess.open(path, FileAccess.READ)
	var sig := f.get_buffer(8) if f != null else PackedByteArray()
	## Closed here, not at the end of `_run`: Windows will not replace a file another handle holds, and section 6 exports over it.
	if f != null:
		f.close()
	_ok(sig == PackedByteArray([137, 80, 78, 71, 13, 10, 26, 10]), "the file is a PNG")
	var img := Image.load_from_file(path)
	_check_size("the PNG", img, res)
	_ok(seen[0] >= 0.99, "the progress bar reached the end (%.2f)" % seen[0])
	_ok(d.get("_status").text.begins_with("Wrote"), "status: '%s'" % d.get("_status").text)

	var cpath := dir.path_join("dlg_%s_cancel.png" % mode)
	d.set_destination(cpath)
	d.start_export()
	for _f in 3:
		await get_tree().process_frame
	d.cancel_export()
	var cr: Dictionary = await d.export_finished
	_ok(bool(cr.get("cancelled", false)), "cancel reports cancelled: %s" % cr)
	_ok(not FileAccess.file_exists(cpath), "a cancelled export leaves no file")

	## The engine refuses a new raster export while a cancelled one is still
	## stopping its terrain render (`export_session.rs::STOPPING`); give it time.
	await get_tree().create_timer(2.5).timeout

	print("== 6. overwrite confirmation ==")
	var sentinel := PackedByteArray([1, 2, 3, 4, 5])
	var wf := FileAccess.open(path, FileAccess.WRITE)
	wf.store_buffer(sentinel)
	wf.close()
	d.set_destination(path)
	d.start_export()
	for _f in 3:
		await get_tree().process_frame
	var ow: ConfirmationDialog = d.get("_overwrite_dlg")
	_ok(ow != null and is_instance_valid(ow) and ow.visible, "an existing destination opens the replace prompt")
	_ok(not bool(d.get("_running")), "nothing runs while the prompt is open")
	var oshot := "user://_exportdialog_overwrite_%s.png" % mode
	await Kit.steady(app)
	get_viewport().get_texture().get_image().save_png(oshot)
	print("SHOT %s" % ProjectSettings.globalize_path(oshot))
	if ow != null and is_instance_valid(ow):
		ow.canceled.emit()
	for _f in 3:
		await get_tree().process_frame
	_ok(FileAccess.get_file_as_bytes(path) == sentinel, "declined: the existing file is untouched")
	_ok(not bool(d.get("_running")) and d.get("_overwrite_dlg") == null, "declined: no export started")
	d.start_export()
	for _f in 3:
		await get_tree().process_frame
	ow = d.get("_overwrite_dlg")
	_ok(ow != null and is_instance_valid(ow), "asked again on a second Export")
	if ow != null and is_instance_valid(ow):
		ow.confirmed.emit()
	var rw: Dictionary = await d.export_finished
	_ok(bool(rw.get("ok", false)) and FileAccess.get_file_as_bytes(path) != sentinel, "confirmed: the file is replaced by the export")

	print("== 7. look override ==")
	var lk: OptionButton = d.get("_look")
	var names: Array = bridge.looks()
	_ok(lk.item_count == names.size() + 1 and lk.get_item_text(0) == "Current look" and lk.selected == 0,
		"picker: Current look + the engine's %d looks, default Current look" % names.size())
	_ok(not d.options().has("style"), "Current look sends no style key")
	var look_before: String = bridge.world_gen.get_look()
	var pick := 1
	for i in names.size():
		if String(names[i]) != look_before:
			pick = i + 1
			break
	lk.select(pick)
	_ok(d.options().get("style", {}).get("look") == String(names[pick - 1]), "a named look sends style.look: %s" % d.options().get("style"))
	var spath := dir.path_join("dlg_%s_look.png" % mode)
	if FileAccess.file_exists(spath):
		DirAccess.remove_absolute(spath)
	d.set_destination(spath)
	d.start_export()
	var rs: Dictionary = await d.export_finished
	_ok(bool(rs.get("ok", false)), "export with a named look ok: %s" % rs)
	var simg := Image.load_from_file(spath)
	var cimg := Image.load_from_file(path)
	_ok(simg != null and cimg != null and simg.get_data() != cimg.get_data(), "the named look changed the exported pixels")
	_ok(bridge.world_gen.get_look() == look_before, "the live map's look is unchanged (%s)" % look_before)
	await get_tree().create_timer(0.4).timeout
	var lshot := "user://_exportdialog_look_%s.png" % mode
	await Kit.steady(app)
	get_viewport().get_texture().get_image().save_png(lshot)
	print("SHOT %s" % ProjectSettings.globalize_path(lshot))

	print("== 8. jpeg ==")
	lk.select(0)
	var fmt: OptionButton = d.get("_format")
	var qrow: Control = d.get("_quality_row")
	var qs: HSlider = d.get("_quality")
	## Ruling JV (2026-12-08) added a third row, the print sheet; this read `item_count == 2` until 2026-12-19. The PDF
	## row's own legs are `tools/print_sheet_drive.gd`'s.
	_ok(fmt != null and fmt.item_count == 3 and fmt.get_item_text(0) == "PNG" and fmt.get_item_text(1) == "JPEG"
		and fmt.get_item_text(2) == "Print sheet (PDF)" and fmt.selected == 0,
		"FORMAT: PNG (default), JPEG and Print sheet (PDF)")
	_ok(not qrow.visible and d.options().get("format") == "png" and not d.options().has("quality"),
		"PNG: quality hidden, sends format png and no quality: %s" % d.options())
	var jpath := dir.path_join("dlg_%s_j.png" % mode)
	d.set_destination(jpath)
	fmt.select(1)
	fmt.item_selected.emit(1)
	for _f in 3:
		await get_tree().process_frame
	var o8: Dictionary = d.options()
	_ok(qrow.visible and o8.get("format") == "jpeg" and int(o8.get("quality", -1)) == 90,
		"JPEG: quality row shown, sends format jpeg quality 90: %s / %s" % [o8.get("format"), o8.get("quality")])
	jpath = String(d.get("_path"))
	_ok(jpath.ends_with("dlg_%s_j.jpg" % mode), "the destination became .jpg: %s" % jpath)
	_ok(sizes.get_item_text(i2048).contains("(estimate)"), "2048 is priced as a JPEG: '%s'" % sizes.get_item_text(i2048))
	sizes.select(i2048)
	await get_tree().create_timer(0.4).timeout
	var jshot := "user://_exportdialog_jpeg_%s.png" % mode
	await Kit.steady(app)
	get_viewport().get_texture().get_image().save_png(jshot)
	print("SHOT %s" % ProjectSettings.globalize_path(jshot))
	var jsizes := {}
	for q in [90, 40, 95]:
		qs.value = q
		var qpath := dir.path_join("dlg_%s_q%d.jpg" % [mode, q])
		if FileAccess.file_exists(qpath):
			DirAccess.remove_absolute(qpath)
		d.set_destination(qpath)
		d.start_export()
		var rj: Dictionary = await d.export_finished
		var jb := FileAccess.get_file_as_bytes(qpath)
		jsizes[q] = jb.size()
		_ok(bool(rj.get("ok", false)) and rj.get("format") == "jpeg" and int(rj.get("quality", -1)) == q,
			"q%d export ok, reports jpeg q%d: %s" % [q, q, rj])
		if q == 90:
			var facts := _jpeg_facts(jb)
			_ok(bool(facts["soi"]) and bool(facts["sof0"]) and not bool(facts["sof2"]), "baseline JFIF: %s" % facts)
			_ok(int(facts["icc_segments"]) == 0, "sRGB JPEG carries no ICC profile")
			var jimg := Image.new()
			var err := jimg.load_jpg_from_buffer(jb)
			_ok(err == OK, "the JPEG decodes (%s)" % err)
			_check_size("the JPEG", jimg, rj)
			if err == OK:
				var crop := jimg.get_region(Rect2i(jimg.get_width() / 2 - 256, jimg.get_height() / 2 - 160, 512, 320))
				var cshot := "user://_exportdialog_jpegcrop_%s.png" % mode
				crop.save_png(cshot)
				print("SHOT %s" % ProjectSettings.globalize_path(cshot))
		DirAccess.remove_absolute(qpath)
	print("  jpeg sizes at 2048: %s" % jsizes)
	_ok(int(jsizes[40]) < int(jsizes[90]) and int(jsizes[90]) < int(jsizes[95]), "file grows with quality: %s" % jsizes)
	qs.value = 90
	var p3 := -1
	var sp: OptionButton = d.get("_space")
	for k in sp.item_count:
		if sp.get_item_text(k) == "Display P3":
			p3 = k
	_ok(p3 >= 0, "Display P3 is offered")
	if p3 >= 0:
		sp.select(p3)
		var ppath := dir.path_join("dlg_%s_p3.jpg" % mode)
		if FileAccess.file_exists(ppath):
			DirAccess.remove_absolute(ppath)
		d.set_destination(ppath)
		d.start_export()
		var rp: Dictionary = await d.export_finished
		var pb := FileAccess.get_file_as_bytes(ppath)
		var pf := _jpeg_facts(pb)
		_ok(bool(rp.get("ok", false)) and rp.get("color_space") == "Display P3", "P3 JPEG export ok: %s" % rp)
		_ok(int(pf["icc_segments"]) >= 1 and bool(pf["icc_acsp"]), "P3 JPEG embeds an ICC profile (APP2): %s" % pf)
		var pimg := Image.new()
		_ok(pimg.load_jpg_from_buffer(pb) == OK, "P3 JPEG decodes")
		_check_size("the P3 JPEG", pimg, rp)
		DirAccess.remove_absolute(ppath)
		sp.select(0)
	fmt.select(0)
	fmt.item_selected.emit(0)
	_ok(not qrow.visible and not d.options().has("quality"), "back to PNG: quality hidden and not sent")

	for p2 in [path, cpath, spath]:
		if FileAccess.file_exists(p2):
			DirAccess.remove_absolute(p2)

	print("RESULT: %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
	get_tree().quit(0 if _fails == 0 else 1)
