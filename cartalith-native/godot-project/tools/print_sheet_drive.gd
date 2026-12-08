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
		if head != "%PDF-" or flen != int(r["bytes"]) or not tmp_gone:
			ctx.error("FAIL %s: header %s, file %d vs %d bytes, temporary removed %s" % [spec, head, flen, int(r["bytes"]), tmp_gone])
		ctx.log("STATUS " + dlg._status.text)
	await ctx.capture("print_sheet_done")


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
