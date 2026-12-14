extends "res://tools/pad_lag_drive.gd"
## Profiles the vault window's actions on a REALISTIC vault (the Pad's was 199-205 notes in a dozen folders, many wikilinks, some to
## notes that do not exist), through the REAL shell by real taps, with the vault read through the real SAF handler over
## `tools/saf_fs_driver.gd`. `pad_lag_drive.gd` used a three-note vault, so a cost that grows with the note count could not show
## (`cartalith-native/docs/evidence/pad-lag-2026-12-13/`). Per action it logs every storage-provider call by op, the wall time, the
## longest gap between two process frames (the main thread's block) and the frames drawn; the Pad's slow set was "note select,
## new-note form, Create, ASK tab, Assistant chip" at 2.7 to 3.7 s and its fast set "tab switch, Open to edit, close, Factions".
##
## Env: PADPROF_N (notes, default 200), PADPROF_VAULT (scratch folder under C:/cw), PADPROF_LAT_MS (a simulated cost per provider
## call, to read the Pad's slope; default 0). Never the owner's vault.

var _gaps: Array = []
var _last_us := 0


func _on_frame() -> void:
	var now := Time.get_ticks_usec()
	if _last_us != 0:
		_gaps.append(now - _last_us)
	_last_us = now


## A vault of `n` notes in 12 folders: each note links two others and one missing note, and mentions two names unlinked.
func _make_big_vault(dir: String, n: int) -> void:
	DirAccess.make_dir_recursive_absolute(dir)
	for i in n:
		var folder := "F%02d" % (i % 12)
		DirAccess.make_dir_recursive_absolute("%s/%s" % [dir, folder])
		var text := "---\ntype: note\nindex: %d\n---\n# Note %d\n\nSee [[Note %d]] and [[Note %d]]; also [[Missing %d]]. This text mentions Note %d and Note %d without a link.\n\n| a | b |\n|---|---|\n| [[Note %d]] | x |\n" % [
			i, i, (i + 1) % n, (i * 7 + 3) % n, i, (i * 3 + 5) % n, (i * 5 + 1) % n, (i + 2) % n]
		var f := FileAccess.open("%s/%s/Note %d.md" % [dir, folder, i], FileAccess.WRITE)
		f.store_string(text)
		f.close()


func _rel(i: int) -> String:
	return "F%02d/Note %d.md" % [i % 12, i]


func _prof(ctx, name: String, body: Callable) -> Dictionary:
	_gaps.clear()
	_last_us = 0
	var app_tree: SceneTree = ctx.get_scene_root().get_tree()
	app_tree.process_frame.connect(_on_frame)
	if _drv != null:
		_drv.calls.clear()
	var f0 := Engine.get_frames_drawn()
	var t0 := Time.get_ticks_usec()
	await body.call()
	await ctx.wait(1.0)
	var wall := (Time.get_ticks_usec() - t0) / 1000.0
	app_tree.process_frame.disconnect(_on_frame)
	var worst := 0
	for g in _gaps:
		worst = maxi(worst, int(g))
	var calls: Dictionary = _drv.calls.duplicate() if _drv != null else {}
	ctx.log("PROF %s: wall %.0f ms, longest frame gap %.0f ms, frames drawn %d, provider calls %s" % [name, wall, worst / 1000.0, Engine.get_frames_drawn() - f0, str(calls)])
	return {"gap_ms": worst / 1000.0, "calls": calls}


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var form := "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(1.0)
	var n := int(OS.get_environment("PADPROF_N")) if OS.get_environment("PADPROF_N") != "" else 200
	var vault := OS.get_environment("PADPROF_VAULT")
	_check(ctx, "a scratch vault folder under C:/cw was given", vault.begins_with("C:/cw/"), vault)
	if _fails > 0:
		return
	_make_big_vault(vault, n)
	ctx.log("form %s, %d notes in %s" % [form, n, vault])
	var vw = app.vault_window
	app.bridge.vault_disconnect()
	_drv = FsDriver.new(vault)
	var c: Dictionary = Connect.connect_with_driver(app.bridge, URI, "PadLagVault", _drv)
	_check(ctx, "connected through the SAF handler", bool(c.get("ok", false)), str(c))
	await _prof(ctx, "browse open", func():
		app.open_vault_browse()
		await ctx.wait(0.8))
	var tree := _browse_tree(vw)
	_check(ctx, "the browse tree is on screen", tree != null)
	if tree == null:
		return
	for i in [5, 41, 77, 120, 33]:
		tree = _browse_tree(vw)
		var it := _tree_item(tree, _rel(i))
		var p := it.get_parent()
		while p != null:
			p.collapsed = false
			p = p.get_parent()
		await ctx.wait(0.2)
		tree.scroll_to_item(it)
		await ctx.wait(0.2)
		await _prof(ctx, "note select %d" % i, func():
			await DriveCtx.click(ctx, _row_point(tree, it))
			await ctx.wait(0.5))
		_check(ctx, "the tap opened note %d" % i, String(vw._pick_file) == _rel(i), String(vw._pick_file))
	await _prof(ctx, "new-note form", func():
		vw.open_for("settlement", 4242, "Vesorenmere")
		await ctx.wait(0.5))
	var path_edit: LineEdit = null
	var create: Button = null
	for b in vw.find_children("*", "Button", true, false):
		if (b as Button).text.begins_with("Create ") and (b as Button).is_visible_in_tree():
			create = b
	if create != null:
		await _prof(ctx, "Create", func():
			await _click_ctl(ctx, create)
			await ctx.wait(0.5))
	ctx.log("DRIVE %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
