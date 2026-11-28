extends RefCounted
## VE-4's SAF side, the outside-change check on focus (`OUTSTANDING_WORK.md`, 2026-11-28). In the REAL shell
## (`fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/vault_focus_drive.gd`) a vault is connected
## through the real SAF chain (Rust `SafVaultProvider` -> `vault_saf_handler.gd` -> the real `vault_saf_android.gd`
## over `tools/saf_fakes.gd`'s mocked Java), a note is opened in the editor, the "disk" is changed behind the app's
## back, and the window's `NOTIFICATION_WM_WINDOW_FOCUS_IN` is delivered to `DccApp` (the node `app.gd`'s
## `_notification` hooks). Reads the fake Java tree back for every claim about disk.
## Cases: unchanged (no write, no banner); changed with a clean editor (the text is taken, a status says so); changed
## with unsaved typing (the conflict banner goes up at once, the typing is kept, nothing is written, theirs not overwritten);
## deleted (the missing banner). Mutants: `vault_rows_mutants.py` (`focus_hook`, `focus_dirty`).
const Fakes := preload("res://tools/saf_fakes.gd")
const URI := "content://com.android.externalstorage.documents/tree/primary%3AScratch"
const ROOT := "primary:Scratch"
var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(ctx, t):
		if cls == "" or e["class"] == cls:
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


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## The text of the fake document called `name` (the note's id is its path), or null.
func _disk(java, rel: String) -> Variant:
	var id := "%s/%s" % [ROOT, rel]
	return java.docs[id]["text"] if java.docs.has(id) else null


func _focus_in(app) -> void:
	app.notification(Node.NOTIFICATION_WM_WINDOW_FOCUS_IN)


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var phone: bool = ctx.get_scene_root().get_viewport().get_visible_rect().size.x < 700.0
	if phone:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(ctx, nw)
			var cancel := await _wait_for(ctx, "CANCEL")
			if not cancel.is_empty():
				await _click_entry(ctx, cancel)
	else:
		var cont := await _wait_for(ctx, "Continue without a world")
		if not cont.is_empty():
			await _click_entry(ctx, cont)
	await ctx.wait(1.0)
	var vw = app.vault_window
	var java := Fakes.FakeJava.new()
	java.add("Notes/Port.md", "# Port\n\nThe first text.\n")
	var drv := Fakes.MockDriver.new(URI, java)
	vw._saf_driver_override = drv
	app.open_vault_browse()
	await ctx.wait(0.5)
	vw.connect_saf_uri(URI)
	await ctx.wait(1.0)
	_check(ctx, "CONTROL: the mocked SAF vault is bound and lists its note", bool(app.bridge.vault_info().get("bound", false)) and app.bridge.vault_list_files(0).has("Notes/Port.md"))
	vw.open_note("Notes/Port.md")
	await ctx.wait(1.5)
	_check(ctx, "CONTROL: the editor is open on the note", vw._editor != null and is_instance_valid(vw._editor) and vw._browse_path == "Notes/Port.md")

	# 1. Nothing changed: no banner, no write.
	var w0: int = vw._writes_attempted
	_check(ctx, "unchanged note: the check says so", vw.check_outside_change() == "unchanged")
	_focus_in(app)
	await ctx.wait(0.3)
	_check(ctx, "...and a focus-in wrote nothing and raised nothing", vw._writes_attempted == w0 and vw._save_block.is_empty())

	# 2. Changed behind our back, editor clean: taken at once through the real focus notification.
	java.docs[ROOT + "/Notes/Port.md"]["text"] = "# Port\n\nChanged by a sync client.\n"
	_check(ctx, "CONTROL: the editor still shows the old text before focus returns", String(vw._browse_edit.text).contains("The first text."))
	_focus_in(app)
	await ctx.wait(0.8)
	_check(ctx, "clean editor: focus-in loads the outside change", String(vw._browse_edit.text).contains("Changed by a sync client."), String(vw._browse_edit.text))
	_check(ctx, "...with no write and no banner", vw._writes_attempted == w0 and vw._save_block.is_empty())

	# 3. Changed again while the person has unsaved typing: banner now, typing kept, disk not written.
	vw._browse_edit.text = String(vw._browse_edit.text) + "\nmy unsaved sentence"
	vw._browse_edit.text_changed.emit()
	await ctx.wait(0.2)
	var theirs := "# Port\n\nChanged AGAIN elsewhere.\n"
	java.docs[ROOT + "/Notes/Port.md"]["text"] = theirs
	vw._autosave_timer.stop()   ## the check must act on its own, not through a save that happens to be refused
	_focus_in(app)
	await ctx.wait(0.8)
	_check(ctx, "dirty editor: the conflict banner is up at once", String(vw._save_block.get("kind", "")) == "conflict", str(vw._save_block))
	_check(ctx, "...the person's typing is still in the editor", String(vw._browse_edit.text).contains("my unsaved sentence"))
	_check(ctx, "...and theirs on disk was not overwritten, nothing was written", _disk(java, "Notes/Port.md") == theirs and vw._writes_attempted == w0)
	await ctx.capture("vault_focus_conflict")
	vw._on_banner_choice("take_theirs")
	await ctx.wait(0.5)
	_check(ctx, "Take theirs lands the outside text and clears the banner", String(vw._browse_edit.text).contains("Changed AGAIN elsewhere.") and vw._save_block.is_empty())

	# 4. Deleted outside.
	java.docs.erase(ROOT + "/Notes/Port.md")
	_focus_in(app)
	await ctx.wait(0.8)
	_check(ctx, "deleted note: the missing banner goes up", String(vw._save_block.get("kind", "")) == "missing", str(vw._save_block))

	vw._saf_driver_override = null
	app.bridge.vault_disconnect()
	ctx.log("VAULT FOCUS %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
