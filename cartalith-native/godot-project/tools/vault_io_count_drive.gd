extends RefCounted
## The desktop stand-in for the large-vault freeze on the Pad 3 (2026-12-12 third pass, finding 1;
## `cartalith-native/docs/evidence/device-pad-2026-12-12/README.md`): runs the vault actions the Pad froze on, in the
## REAL shell (`fennara_drive.py GODOT --shell desktop res://tools/vault_io_count_drive.gd`), with the vault connected
## through the real SAF handler over `tools/saf_fs_driver.gd`, a driver answered from a 210-note scratch folder that
## counts every call. Each action logs `ACTION <name>: children=<listings> stat=<n> read=<n> write=<n> ms=<n>`.
## The bar (the brief, 2026-12-13): an action asks O(1) folder listings, not O(notes). Run once on the tree and once
## with the handler of the commit before the fix for the before/after table; the drive itself asserts the bar
## (each action at most `BAR` listings and `READ_BAR` note reads after the first walk) so the before run goes red.
## The window is never hidden between actions: on a desktop the vault window is a native window, and closing it gives
## the main window focus (`NOTIFICATION_WM_WINDOW_FOCUS_IN`), which an Android build never sees for an embedded one.
##
## The scratch vault is `VSAF_VAULT` (environment), made by `_vsafcache_probe.gd` (it fills the folder). It never opens
## a world and never saves one; the vault is a scratch folder, never the owner's.
const FsDriver := preload("res://tools/saf_fs_driver.gd")
const Connect := preload("res://shell/vault_saf_connect.gd")
const URI := "content://com.android.externalstorage.documents/tree/primary%3AScratchVault"
## Listings one action may ask once the tree has been walked: the path of the note it touches (root, Places, a region)
## plus the folders its own write re-lists. A labelled judgement; the before run asked hundreds per action.
const BAR := 8
## Notes one action may read once the tree has been walked: the note it opens, read for the editor and the preview,
## its data, headings, the privacy check of that one note, and a guarded save's read-back. A labelled judgement; the
## before run read every note (211 on this vault) on each open.
const READ_BAR := 12
var _fails := 0
var _drv
## The calls the last `_action` caused, for a check that needs more than the bars.
var _last := {}


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		return e
	return {}


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(ctx, t)
		if not e.is_empty():
			return e
		await ctx.wait(0.25)
	return {}


## Runs `body` and logs the driver calls it caused. `first` marks an action allowed to walk the whole vault (the first
## open, a return to the front, a person's Refresh index). `list_bar` overrides `BAR` for a write: the guarded atomic
## write walks the note's path five times with the cache off (`vault_saf_handler.gd::_op_write`, `_mutate`), which is
## O(path depth), the same before and after, and not O(notes).
func _action(ctx, name: String, body: Callable, first: bool = false, list_bar: int = BAR) -> void:
	_drv.calls.clear()
	var t0 := Time.get_ticks_msec()
	await body.call()
	await ctx.wait(0.6)   ## deferred work (`_after_save`, panel rebuilds) lands inside the action it belongs to
	var c: Dictionary = _drv.calls
	_last = c.duplicate()
	var kids := int(c.get("children", 0))
	ctx.log("ACTION %s: children=%d stat=%d read=%d write=%d create=%d ms=%d" % [name, kids, int(c.get("stat", 0)),
		int(c.get("read", 0)), int(c.get("write", 0)), int(c.get("create", 0)), Time.get_ticks_msec() - t0])
	if not first:
		_check(ctx, "%s asks at most %d folder listings" % [name, list_bar], kids <= list_bar, "%d" % kids)
		_check(ctx, "%s reads at most %d notes" % [name, READ_BAR], int(c.get("read", 0)) <= READ_BAR, "%d" % int(c.get("read", 0)))


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(1.0)
	var vault := OS.get_environment("VSAF_VAULT")
	_check(ctx, "the scratch vault exists", vault != "" and DirAccess.dir_exists_absolute(vault), vault)
	if _fails > 0:
		return
	var vw = app.vault_window
	app.bridge.vault_disconnect()
	_drv = FsDriver.new(vault)
	var c: Dictionary = Connect.connect_with_driver(app.bridge, URI, "ScratchVault", _drv)
	_check(ctx, "connected through the SAF handler", bool(c.get("ok", false)), str(c))
	var note := "Places/Region 3/Town 3-7.md"

	await _action(ctx, "browse (first open, walks the tree once)", func():
		app.open_vault_browse()
		await ctx.wait(0.5), true)
	await _action(ctx, "browse again", func():
		app.open_vault_browse()
		await ctx.wait(0.5))
	await _action(ctx, "open a note", func():
		vw.open_note(note)
		await ctx.wait(0.5))
	_check(ctx, "the note is open", String(vw._browse_path) == note, String(vw._browse_path))
	await _action(ctx, "type and Save now", func():
		vw._browse_edit.text += "\nA line from the drive.\n"
		vw._save_note()
		await ctx.wait(0.5), false, 20)
	_check(ctx, "the save reached the disk", FileAccess.get_file_as_string(vault + "/" + note).contains("A line from the drive."))
	await _action(ctx, "open another note", func():
		vw.open_note("Top 4.md")
		await ctx.wait(0.5))
	await _action(ctx, "new-note form (a place's view)", func():
		vw.open_for("settlement", 4242, "Drivetown")
		await ctx.wait(0.5))
	var made := ""
	await _action(ctx, "Create", func():
		for b in vw.find_children("*", "Button", true, false):
			if (b as Button).text.begins_with("Create ") and (b as Button).is_visible_in_tree():
				made = (b as Button).text.trim_prefix("Create ")
				(b as Button).pressed.emit()
				break
		await ctx.wait(0.5))
	ctx.log("Create pressed for: %s" % made)
	await _action(ctx, "Refresh index", func():
		vw._refresh_index()
		await ctx.wait(0.5), true)
	await _action(ctx, "back to the front (forget) then open a note", func():
		app._notification(Node.NOTIFICATION_APPLICATION_RESUMED)
		vw.open_note("Top 2.md")
		await ctx.wait(0.5), true)
	## The first open of a note once the backlink index is built confirms its unlinked mentions by reading each
	## candidate note once (`cartalith_vault::Vault::file_mentions`; on this vault every note is a candidate, because
	## every note holds the words "Town" and "Top"). That is O(candidates), memoised per note after it
	## (`engine_bridge.gd::vault_file_mentions`), so it is exempt here and the open after it is held to the bar.
	_check(ctx, "coming back to the front re-lists the vault (the listing cache was dropped)", int(_last.get("children", 0)) >= 12, "%d" % int(_last.get("children", 0)))
	await _action(ctx, "open a new note (index built: its mentions are confirmed once)", func():
		vw.open_note("Places/Region 9/Town 9-9.md")
		await ctx.wait(0.5), true)
	await _action(ctx, "open another note already seen", func():
		vw.open_note("Top 2.md")
		await ctx.wait(0.5))
	await _action(ctx, "that note again", func():
		vw.open_note("Places/Region 9/Town 9-9.md")
		await ctx.wait(0.5))
	## Finding 2 of the 2026-12-12 third pass: the Save press that found the note deleted left "Save refused: not
	## found: ..." on the status line, and nothing replaced it after Recreate with mine.
	DirAccess.remove_absolute(vault + "/Places/Region 9/Town 9-9.md")
	vw._browse_edit.text += "\nTyped after the delete.\n"
	vw._save_note()
	var hint: Label = app._status_labels["hint"]
	_check(ctx, "a save over a deleted note is refused as missing", String(vw._save_block.get("kind", "")) == "missing", str(vw._save_block))
	vw._on_banner_choice("recreate")
	await ctx.wait(0.3)
	_check(ctx, "Recreate wrote the note back", FileAccess.get_file_as_string(vault + "/Places/Region 9/Town 9-9.md").contains("Typed after the delete."))
	_check(ctx, "after Recreate the status line no longer says Save refused", not hint.text.begins_with("Save refused") and hint.text.contains("recreated"), hint.text)
	vw.hide()
	app.bridge.vault_disconnect()
	ctx.log("DRIVE %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
