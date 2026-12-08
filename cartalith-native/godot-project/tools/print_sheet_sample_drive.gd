extends RefCounted
## The owner's sample print sheet (2026-12-08): seed 51203 (the owner corrected 51303 the same day; PS_SEED overrides), 8K grid (8192 wide), World structure Continents, planet
## scale (40 075 km), made through the REAL New World dialog (opened from File ▸ New world… with real input; its pickers
## set through their own `item_selected` signals, the seed typed with real keys, Generate pressed with a real click), then
## File ▸ Export ▸ Print sheet (PDF)… on A3 landscape (PS_PAGE overrides, e.g. `a2:landscape`). Env: PS_OUT (the PDF's
## full path, required), PS_RES (the grid's picker row, default `8K`; `2K` is 2048 wide). Logs generation wall time and the sheet's figures.


func _pick(ob: OptionButton, contains: String) -> bool:
	for i in ob.item_count:
		if ob.get_item_text(i).findn(contains) >= 0:
			ob.select(i)
			ob.item_selected.emit(i)
			return true
	return false


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var bridge = app.bridge
	for _i in 80:
		var hit := false
		for e in DriveCtx.dump_ui(ctx, "Continue without a world"):
			var r: Array = e["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			hit = true
			break
		if hit:
			break
		await ctx.wait(0.25)
	await ctx.wait(0.5)
	if not await DriveCtx.menu_open(ctx, "File", "New world"):
		ctx.error("FAIL File ▸ New world did not open")
		return
	await ctx.wait(1.0)
	var nw = app.new_world_dialog
	if nw == null or not nw.visible:
		ctx.error("FAIL the New World dialog is not open")
		return
	## "Continents": the World structure picker has no row of that name (Classic, Earth-like, Supercontinent,
	## Archipelago, Volcanic, Rift: `new_world_dialog.gd::ARCHETYPE_LABELS`); Earth-like, the several-continents
	## preset, is the nearest (labelled judgement, reported).
	var seed := OS.get_environment("PS_SEED") if OS.get_environment("PS_SEED") != "" else "51203"
	var res := OS.get_environment("PS_RES") if OS.get_environment("PS_RES") != "" else "8K"
	var picks := {"extent": _pick(nw.extent_input, "World"), "size": _pick(nw.size_preset_input, "Planet"),
		"res": _pick(nw.resolution_input, res), "arch": _pick(nw.archetype_input, "Earth-like")}
	var ok := picks.values().all(func(v): return bool(v))
	await ctx.wait(0.3)
	var typed: String = await DriveCtx.type_text(ctx, nw.seed_input.get_line_edit(), seed)
	await DriveCtx.tap_key(ctx, KEY_ENTER)
	await ctx.wait(0.3)
	var req: Dictionary = nw.request()
	ctx.log("REQUEST %s typed=%s picks=%s archetype=%s extent=%s" % [str(req), typed, str(picks), nw._archetype,
		nw.extent_input.get_item_text(nw.extent_input.selected)])
	if not ok or int(req["seed"]) != int(seed) or int(req["grid_w"]) != int(res.trim_suffix("K")) * 1024 or absf(float(req["width_km"]) - 40075.0) > 0.5 \
			or nw._archetype != "earth":
		ctx.error("FAIL the form does not hold the requested world: %s" % str(req))
		return
	await ctx.capture("sample_new_world")
	var t0 := Time.get_ticks_msec()
	await DriveCtx.click(ctx, DriveCtx.rect_of(nw.get_ok_button()).get_center())
	await ctx.wait(1.0)
	## The memory confirmation, if the shell asks one.
	for label in ["Generate anyway", "Continue", "Proceed"]:
		for e in DriveCtx.dump_ui(ctx, label):
			var r: Array = e["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	while bool(bridge.generating):
		await ctx.wait(1.0)
	var gen_s := (Time.get_ticks_msec() - t0) / 1000.0
	ctx.log("GENERATED name=%s seed=%d grid=%dx%d wall_s=%.1f peak_mem_mb=%.0f" % [bridge.world_gen.get_world_name(),
		bridge.world_gen.get_seed(), bridge.world_gen.get_width(), bridge.world_gen.get_height(), gen_s,
		OS.get_static_memory_peak_usage() / 1e6])
	await ctx.wait(3.0)
	await ctx.capture("sample_world")

	if not await DriveCtx.menu_open(ctx, "File", "Export"):
		ctx.error("FAIL File ▸ Export did not open")
		return
	await ctx.wait(0.3)
	if not await DriveCtx.menu_open(ctx, "FileExport", "Print sheet (PDF)"):
		ctx.error("FAIL the Print sheet row did not open")
		return
	await ctx.wait(1.0)
	var dlg = app.export_dialog
	var spec := (OS.get_environment("PS_PAGE") if OS.get_environment("PS_PAGE") != "" else "a3:landscape").split(":")
	dlg._paper.select(["a4", "a3", "a2", "letter"].find(spec[0]))
	dlg._paper.item_selected.emit(dlg._paper.selected)
	dlg._orient.select(0 if spec[1] == "landscape" else 1)
	dlg._orient.item_selected.emit(dlg._orient.selected)
	var path := OS.get_environment("PS_OUT")
	if FileAccess.file_exists(path):
		DirAccess.remove_absolute(path)
	dlg.set_destination(path)
	await ctx.wait(0.3)
	if dlg._go.disabled:
		ctx.error("FAIL Export is disabled: %s" % dlg._go.tooltip_text)
		return
	var got := []
	dlg.export_finished.connect(func(r): got.append(r), CONNECT_ONE_SHOT)
	var t1 := Time.get_ticks_msec()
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
	while got.is_empty() and Time.get_ticks_msec() - t1 < 900000:
		await ctx.wait(0.5)
	if got.is_empty() or not bool(got[0].get("ok", false)):
		ctx.error("FAIL sample sheet: %s" % (str(got[0].get("error")) if not got.is_empty() else "no result"))
		return
	var r: Dictionary = got[0]
	ctx.log("SHEET bytes=%d image=%s dpi=%.0f scale=1:%.0f bar_km=%s wall_s=%.1f" % [int(r["bytes"]), str(r["image_px"]),
		float(r["dpi"]), float(r["scale_denominator"]), str(r["bar_km"]), (Time.get_ticks_msec() - t1) / 1000.0])
	## The marks' rule (print_sheet.rs::symbol_gain): the gain the overlay copy used must be the sheet's own effective
	## dpi over 96, read back from what the sheet drew, so the plan's layout and the PDF's agree.
	var want_gain := float((r["image_px"] as Array)[0]) / (float((r["map_mm"] as Array)[0]) / 25.4) / 96.0
	ctx.log("GAIN used=%.4f want=%.4f" % [dlg.last_symbol_gain, want_gain])
	if absf(dlg.last_symbol_gain - want_gain) > 1e-3:
		ctx.error("FAIL %s: overlay gain %.4f, the sheet wants %.4f" % [str(r["image_px"]), dlg.last_symbol_gain, want_gain])
	ctx.log("STATUS " + dlg._status.text)
	await ctx.capture("sample_done")
