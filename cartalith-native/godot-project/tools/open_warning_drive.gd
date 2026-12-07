extends RefCounted
## Ruling JF leftovers (2026-12-07): the phone toast after opening an old save no longer shows a file path.
## Opening the September fixture (`project_384cap_512x328_2026-09-28.zip`, saved without its hydrology and
## tectonic rasters) raises "the saved substrate is incomplete: rasters/... missing or damaged" from `project_open`; `app.gd::_plain_open_warning` says it in
## plain words in the toast and status line. Run on the phone form with the real shell:
##   python -I tools/fennara_drive.py <godot> --shell phone res://tools/open_warning_drive.gd --dll <dll> --out <dir>
## Input: OW_SAVE, the fixture's path (required); it is copied into the output directory and the copy opened.
## Checks (`ok`/`FAIL`): the engine still reports the raw warning in `last_open_warnings` (the report is true and is
## not hidden); a visible toast says "lacks the saved terrain data" and names no `rasters/` path or `.i32`. Frame: `open_warning.png`. Mutant: revert the helper's call (the toast shows `rasters/`).

var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func run(ctx) -> void:
	var app: Node = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	var out := OS.get_environment("OW_OUT")
	var src := OS.get_environment("OW_SAVE")
	if out == "" or src == "":
		ctx.error("OW_OUT and OW_SAVE are required")
		return
	DirAccess.make_dir_recursive_absolute(out)
	## Past the phone's worlds list.
	var end := Time.get_ticks_msec() + 20000
	while Time.get_ticks_msec() < end:
		var nw := DriveCtx.dump_ui(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			var r: Array = nw[0]["rect"]
			await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
			await ctx.wait(0.5)
			var c := DriveCtx.dump_ui(ctx, "CANCEL")
			if not c.is_empty():
				var cr: Array = c[0]["rect"]
				await DriveCtx.click(ctx, Vector2(cr[0] + cr[2] / 2.0, cr[1] + cr[3] / 2.0))
			break
		await ctx.wait(0.25)
	await ctx.wait(1.0)
	var copy := out.path_join("old_ow.zip")
	_check(ctx, "the fixture is copied", DirAccess.copy_absolute(src, copy) == OK, src)
	_check(ctx, "the old save opens", await app.open_project_busy(copy))
	var raw: String = String(app.bridge.last_open_warnings[0]) if not app.bridge.last_open_warnings.is_empty() else ""
	_check(ctx, "the engine still reports the raw warning whole", raw.begins_with("the saved substrate is incomplete") and raw.contains("rasters/"), raw)
	await ctx.wait(0.8)
	var found := DriveCtx.dump_ui(ctx, "opened old_ow.zip")
	_check(ctx, "a toast names the opened file", not found.is_empty())
	var text := String(found[0].get("text", "")) if not found.is_empty() else ""
	ctx.log("toast text: " + text)
	_check(ctx, "it says the terrain data is missing and the Update is the remedy, in plain words", text.contains("lacks the saved terrain data") and text.contains("Update to the new rules"), text)
	_check(ctx, "it shows no file path", not text.contains("rasters/") and not text.contains(".i32"), text)
	await ctx.wait(0.4)
	app.get_viewport().get_texture().get_image().save_png(out.path_join("open_warning.png"))
	ctx.log("RESULT %s" % ("FAIL (%d failed)" % _fails if _fails > 0 else "ok"))
