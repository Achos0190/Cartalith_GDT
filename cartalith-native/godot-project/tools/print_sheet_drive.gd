extends RefCounted
## Ruling JV's print sheet through the REAL shell (`fennara_drive.py --shell <form>`), with real input: the
## `File ▸ Export ▸ Print sheet (PDF)…` row is reached by clicks and keys (desktop/tablet bar, phone MENU tab), the
## dialog must open on its PDF format with PAGE shown and SIZE hidden and fit the screen, and the Export button is
## clicked. The destination is set through `set_destination` (the native save picker is outside the window).
## Env: PS_OUT (folder for the PDFs, required), PS_PAGES (comma list of `paper:orient` to export, e.g.
## `a4:landscape,a2:landscape`; empty = open and capture only), PS_GRID (grid width, default 2048).
## Checks per export: ok, the file exists, starts with `%PDF-`, its size equals the reported `bytes`, and the temporary
## `.map-tmp.jpg` is gone. Logs `SHEET page=… bytes=… image=… dpi=… wall_s=…` for the report.
const PAPERS := ["a4", "a3", "a2", "letter"]


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	## Boot: the desktop/tablet welcome card or the phone worlds list -> no world.
	for _i in 80:
		var hit := false
		for label in ["Continue without a world", "CANCEL"]:
			for e in DriveCtx.dump_ui(ctx, label):
				var r: Array = e["rect"]
				await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
				hit = true
				break
			if hit:
				break
		if hit:
			break
		await ctx.wait(0.25)
	await ctx.wait(0.5)
	var gw := int(OS.get_environment("PS_GRID")) if OS.get_environment("PS_GRID") != "" else 2048
	bridge.generate({"seed": 20260906, "width_km": 4000.0, "grid_w": gw, "grid_h": int(gw * 0.64), "archetype": "", "villages": true}, true)
	await ctx.wait(0.2)
	while bool(bridge.generating):
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	ctx.log("world %s grid %d km %.0f" % [bridge.world_gen.get_world_name(), gw, 4000.0])
	await ctx.capture("screen_before")   ## the map as the screen draws it, to set beside the sheet
	await _pin_art(ctx, app)

	## Open the row with real input.
	var opened := false
	var phone: bool = DriveCtx._menu_button(ctx, "File") == null
	if not phone and await DriveCtx.menu_open(ctx, "File", "Export"):
		await ctx.wait(0.3)
		opened = await DriveCtx.menu_open(ctx, "FileExport", "Print sheet (PDF)")
	if phone:
		if not await DriveCtx.menu_open(ctx, "File"):
			return
		## The phone: MENU ▸ File lists Export below the fold, so scroll the open list to it as a thumb would, tap it,
		## then do the same for Print sheet (PDF)… in the Export list it opens.
		for label in ["Export", "Print sheet (PDF)"]:
			var row: Dictionary = await _phone_row(ctx, label)
			if row.is_empty():
				ctx.error("FAIL (phone) no '%s' row in the open menu list" % label)
				return
			await DriveCtx._click_text(ctx, row)
			await ctx.wait(0.6)
		opened = true
	await ctx.wait(1.0)
	var dlg = app.export_dialog
	if dlg == null or not dlg.visible:
		ctx.error("FAIL the Print sheet row did not open the export dialog")
		return
	ctx.log("CHECK format=%s page_visible=%s size_visible=%s title=%s" % [dlg.format_name(), dlg._page_box.visible,
		dlg._size_box.visible, dlg.title])
	if dlg.format_name() != "pdf" or not dlg._page_box.visible or dlg._size_box.visible:
		ctx.error("FAIL the dialog is not on the print sheet form")
	var screen: Rect2 = app.get_viewport().get_visible_rect()
	var wr := Rect2(Vector2(dlg.position), Vector2(dlg.size))
	ctx.log("CHECK dialog rect %s screen %s" % [str(wr), str(screen)])
	await ctx.capture("print_sheet_dialog")
	## Owner, 2026-12-08: the layer checklist is touch-sized on a tablet or a phone (44 px rows, `export_dialog.gd`).
	if DccTheme.is_touch():
		var short := []
		for k in dlg._layer_boxes:
			if (dlg._layer_boxes[k] as Control).size.y < 44.0:
				short.append("%s %.0f" % [k, (dlg._layer_boxes[k] as Control).size.y])
		ctx.log("ROWS touch layer rows under 44 px: %s" % str(short))
		if not short.is_empty():
			ctx.error("FAIL layer rows under 44 px on touch: %s" % str(short))

	var out := OS.get_environment("PS_OUT")
	var pages := OS.get_environment("PS_PAGES")
	if pages == "":
		return
	for spec in pages.split(","):
		var parts := spec.split(":")
		dlg._paper.select(PAPERS.find(parts[0]))
		dlg._paper.item_selected.emit(dlg._paper.selected)
		dlg._orient.select(0 if parts[1] == "landscape" else 1)
		dlg._orient.item_selected.emit(dlg._orient.selected)
		var path := out.path_join("sheet_%s_%s.pdf" % [parts[0], parts[1]])
		if FileAccess.file_exists(path):
			DirAccess.remove_absolute(path)
		dlg.set_destination(path)
		await ctx.wait(0.3)
		if dlg._go.disabled:
			ctx.error("FAIL Export is disabled: %s" % dlg._go.tooltip_text)
			return
		var got := []
		dlg.export_finished.connect(func(r): got.append(r), CONNECT_ONE_SHOT)
		var t0 := Time.get_ticks_msec()
		## Export sits at the foot of the scrolling form: scroll it into view as a hand would, then click it.
		var sc: Node = dlg._go.get_parent()
		while sc != null and not (sc is ScrollContainer):
			sc = sc.get_parent()
		if sc != null:
			(sc as ScrollContainer).ensure_control_visible(dlg._go)
			await ctx.wait(0.3)
		var pressed := [0]
		dlg._go.pressed.connect(func(): pressed[0] += 1, CONNECT_ONE_SHOT)
		await DriveCtx.click(ctx, DriveCtx.rect_of(dlg._go).get_center())
		await ctx.wait(0.3)
		if pressed[0] == 0:
			ctx.error("FAIL the click did not press Export (rect %s)" % str(DriveCtx.rect_of(dlg._go)))
			return
		while got.is_empty() and Time.get_ticks_msec() - t0 < 300000:
			await ctx.wait(0.25)
		var wall := (Time.get_ticks_msec() - t0) / 1000.0
		if got.is_empty():
			ctx.error("FAIL no export_finished for %s" % spec)
			return
		var r: Dictionary = got[0]
		if not bool(r.get("ok", false)):
			ctx.error("FAIL %s: %s" % [spec, str(r.get("error"))])
			continue
		var f := FileAccess.open(path, FileAccess.READ)
		var head := f.get_buffer(5).get_string_from_ascii() if f != null else ""
		var flen := f.get_length() if f != null else -1
		var tmp_gone := not FileAccess.file_exists(path.get_basename() + ".map-tmp.jpg")
		ctx.log("SHEET page=%s bytes=%d file=%d head=%s image=%s dpi=%.0f scale=1:%.0f bar_km=%s tmp_gone=%s wall_s=%.1f" % [
			spec, int(r["bytes"]), flen, head, str(r["image_px"]), float(r["dpi"]), float(r["scale_denominator"]),
			str(r["bar_km"]), tmp_gone, wall])
		## The marks' rule (print_sheet.rs::symbol_gain): the gain the overlay copy used must be the sheet's own effective
		## dpi over 96, read back from what the sheet drew, so the plan's layout and the PDF's agree.
		var want_gain := float((r["image_px"] as Array)[0]) / (float((r["map_mm"] as Array)[0]) / 25.4) / 96.0
		ctx.log("GAIN used=%.4f want=%.4f" % [dlg.last_symbol_gain, want_gain])
		if absf(dlg.last_symbol_gain - want_gain) > 1e-3:
			ctx.error("FAIL %s: overlay gain %.4f, the sheet wants %.4f" % [str(r["image_px"]), dlg.last_symbol_gain, want_gain])
		if head != "%PDF-" or flen != int(r["bytes"]) or not tmp_gone:
			ctx.error("FAIL %s: header %s, file %d vs %d bytes, temporary removed %s" % [spec, head, flen, int(r["bytes"]), tmp_gone])
		ctx.log("STATUS " + dlg._status.text)
	if OS.get_environment("PS_TOGGLES") != "":
		await _toggles(ctx, app, dlg, out)
	await ctx.capture("print_sheet_done")


## Owner, 2026-12-08: every CONTENT switch must change the exported map. Exports the current page once as a baseline,
## then once per switch flipped by a real click (and flipped back), and compares the sheet's bytes: a switch whose
## layer is drawn must change them. `routes` and `colour_paint` have nothing to draw on a fresh world (no journey,
## no paint), so for them an unchanged sheet is logged, not failed. Also checks the switches started from the screen
## (`match_screen`).
func _toggles(ctx, app, dlg, out: String) -> void:
	var vp = app.viewport
	for k in dlg.SCREEN_LAYERS:
		if dlg._layer_boxes[k].button_pressed != bool(vp.layer_visible(dlg.SCREEN_LAYERS[k])):
			ctx.error("FAIL switch %s does not match the screen's %s layer" % [k, dlg.SCREEN_LAYERS[k]])
	var base := await _export_bytes(ctx, dlg, out.path_join("toggle_base.pdf"))
	var empty_ok := ["routes", "colour_paint"]
	## Icons draws landmarks, hand-placed icons and the scattered feature icons (`map_overlay.gd::prepare_export`). It is
	## let off only when the world has none of the three; any one of them makes an unchanged sheet a failure.
	## Feature icons are counted with `feature_icon_count()` (placed sprites). Until 2026-12-09 this line logged
	## `_feature_list.size()`, the engine dictionary's KEY count (`gen, gw, gh, rects, tex, textures, sdf, extent,
	## stroke, max_lod` = always 10, `lib.rs::feature_icon_draw_list`), which read as "10 feature icons" and made the
	## unchanged sheet look unexplained. This drive loads no asset pack, and with no pack the engine places no feature
	## icon (`asset_pack` is `None`, every array empty), so the true count here is 0 (measured 2026-12-09: `features=0
	## pack=false`). Mutant: `features == 0` -> `features != 0` turns the desktop run red (`FAIL switching icons`).
	var ov = app.viewport.overlay
	var features := int(ov.call("feature_icon_count"))
	if (ov.get("_landmarks") as Array).is_empty() and (ov.get("_manual_icons") as Array).is_empty() and features == 0:
		empty_ok.append("icons")
	ctx.log("ICONS landmarks=%d manual=%d features=%d pack=%s" % [(ov.get("_landmarks") as Array).size(), (ov.get("_manual_icons") as Array).size(), features, str(app.bridge.world_gen.has_asset_pack())])
	var boxes: Dictionary = dlg._layer_boxes.duplicate()
	boxes["settlements"] = dlg._settle
	for k in boxes:
		var cb: CheckBox = boxes[k]
		var before: bool = cb.button_pressed
		await _click_box(ctx, dlg, cb)
		if cb.button_pressed == before:
			ctx.error("FAIL the click did not flip %s" % k)
			continue
		var b := await _export_bytes(ctx, dlg, out.path_join("toggle_%s.pdf" % k))
		await _click_box(ctx, dlg, cb)
		var changed := b.size() > 0 and b != base
		ctx.log("TOGGLE %s %s->%s changed=%s bytes=%d" % [k, before, not before, changed, b.size()])
		if not changed and not empty_ok.has(k):
			ctx.error("FAIL switching %s did not change the exported map" % k)


func _click_box(ctx, dlg, cb: Control) -> void:
	var sc: Node = cb.get_parent()
	while sc != null and not (sc is ScrollContainer):
		sc = sc.get_parent()
	if sc != null:
		(sc as ScrollContainer).ensure_control_visible(cb)
		await ctx.wait(0.3)
	await DriveCtx.click(ctx, DriveCtx.rect_of(cb).get_center())
	await ctx.wait(0.3)


## One export of the dialog as it stands to `path`, by a real click on Export; the PDF's bytes, empty on a failure.
func _export_bytes(ctx, dlg, path: String) -> PackedByteArray:
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(path)   ## an existing file asks before it is replaced, and a hand would answer it
	dlg.set_destination(path)
	await ctx.wait(0.3)
	var got := []
	dlg.export_finished.connect(func(r): got.append(r), CONNECT_ONE_SHOT)
	await _click_box(ctx, dlg, dlg._go)
	var t0 := Time.get_ticks_msec()
	while got.is_empty() and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	if got.is_empty() or not bool(got[0].get("ok", false)):
		ctx.error("FAIL toggle export to %s: %s" % [path, str(got)])
		return PackedByteArray()
	return FileAccess.get_file_as_bytes(path)


## The row `label` of the phone's open menu list, scrolled into view first (a row below the fold is not on screen, so
## `DriveCtx._row` cannot see it): the first control under the open list whose text starts with `label`, its
## `ScrollContainer` asked to show it. `{}` when no such row exists.
func _phone_row(ctx, label: String) -> Dictionary:
	for body_path in DriveCtx._phone_menu_bodies(ctx):
		var body: Node = ctx.get_scene_root().get_tree().root.get_node_or_null(NodePath(body_path))
		if body == null:
			continue
		for c in body.find_children("*", "Control", true, false):
			if not (c as Control).is_visible_in_tree() or not DriveCtx._text_of(c).begins_with(label):
				continue
			var sc: Node = c.get_parent()
			while sc != null and not (sc is ScrollContainer):
				sc = sc.get_parent()
			if sc != null:
				(sc as ScrollContainer).ensure_control_visible(c)
				await ctx.wait(0.4)
			return DriveCtx._row(ctx, label)
	return {}


## Owner, 2026-12-08: exported pins came out black with only the pictogram showing (the stroke weight carried the export
## gain twice, `map_overlay.gd::_pin_w`). Renders the export overlay alone (`ExportOverlay.render_tile`, no terrain) at a
## print sheet's magnification over the first few town and city pins and counts the opaque pixels within reach of the
## pin's faction colour, which is the pin's fill as the screen draws it (`_draw_settlement_pin` -> `_faction_color`).
## A capital's head shows about 10 300 such pixels at gain 4.36; with the doubled stroke the outline ate nearly half.
## Logs `PINART`; fails below `PIN_FILL_MIN` on every pin tried.
const PIN_FILL_MIN := 8000   ## measured 2026-12-08 (pins floored as on screen): fixed capitals 10 257-10 354 px, the double-gain mutant 5 668-5 790
func _pin_art(ctx, app) -> void:
	var live: Control = app.viewport.overlay
	var gw := int(live.get("_gw"))
	var gh := int(live.get("_gh"))
	var W := 4096
	var H := int(round(W * float(gh) / float(gw)))
	var eo = load("res://shell/export_overlay.gd").new()
	app.add_child(eo)
	eo.symbol_gain_override = 4.36   ## an A4 landscape sheet's gain at 4 096 px (`GAIN` above)
	var why: String = eo.setup(live, W, H, {"settlements": true, "settlement_tier": "city", "icons": true, "labels": false})
	if why != "":
		ctx.error("FAIL pin art setup: %s" % why)
		return
	## One pin law (owner, 2026-12-08): a landmark pin prints at the size the screen gives it beside a town, not the old ring
	## radius (two to three times a town's). The copy's own radii, for the largest landmark (continental, importance 1) and a town.
	var ov2: Control = eo.overlay
	var lm_r: float = ov2._landmark_pin_r({"class": "continental", "importance": 1.0})
	var town_r: float = ov2._settlement_head_r("town", ov2.displayed_rect())
	ctx.log("PINSIZE landmark=%.1f town=%.1f ratio=%.2f" % [lm_r, town_r, lm_r / town_r])
	if lm_r / town_r > 1.6 or lm_r / town_r < 0.5:
		ctx.error("FAIL an exported landmark pin is %.2f x a town pin" % (lm_r / town_r))
	var best := 0
	var tried := 0
	for s in live.get("_settlements"):
		if tried >= 6 or not ["city", "capital"].has(String(s["kind"])):
			continue
		tried += 1
		var col: Color = live._faction_color(int(s["faction"]))
		var tip := Vector2(float(s["x"]) * (W - 1) / (gw - 1), float(s["y"]) * (H - 1) / (gh - 1))
		var x0 := clampi(int(tip.x) - 128, 0, W - 256)
		var y0 := clampi(int(tip.y) - 192, 0, H - 256)
		var px: PackedByteArray = await eo.render_tile(x0, y0, 256, 256)
		var n := 0
		for i in range(0, px.size(), 4):
			var a := px[i + 3] / 255.0
			if a < 0.9:
				continue
			var c := Color(px[i] / 255.0 / a, px[i + 1] / 255.0 / a, px[i + 2] / 255.0 / a)
			if absf(c.r - col.r) + absf(c.g - col.g) + absf(c.b - col.b) < 0.25:
				n += 1
		ctx.log("PINART %s kind=%s faction=%d col=%s fill_px=%d" % [s.get("name", "?"), s["kind"], int(s["faction"]), col.to_html(false), n])
		best = maxi(best, n)
	eo.queue_free()
	if tried == 0 or best < PIN_FILL_MIN:
		ctx.error("FAIL exported pins are not filled in their faction colour (best %d px of %d tried, want >= %d)" % [best, tried, PIN_FILL_MIN])
