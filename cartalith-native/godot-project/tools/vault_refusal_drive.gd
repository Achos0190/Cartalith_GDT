extends RefCounted
## OUTSTANDING_WORK.md "Vault and save format", row 1 (2026-11-28): a refused vault connect was reported only on the
## status line, which the phone does not show and the Pad cuts off. Proves, in the REAL shell on the form given
## (`fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/vault_refusal_drive.gd`), that a refused connect
## draws its reason INSIDE the vault window (`VaultRefusal`), whole and on screen, naming the failed step
## (`vault_saf_android.gd::diagnose`) plus the engine's text, and that no folder address appears anywhere in the UI.
## The Android driver is the REAL one running over the mocked Java of `tools/saf_fakes.gd` (`FakeJava`, moved out of `_vaultpadsaf_probe.gd`), as the Pad probe
## does; only `prepare()` is replaced (it asks for the `AndroidRuntime` singleton, which a desktop has not).
## Controls: the engine's own refusal text really DOES contain the address (so the stripping is exercised), and a good
## mocked folder shows no note and binds. Mutants: `vault_refusal_mutants.py`.
const Pad := preload("res://tools/saf_fakes.gd")
const URI := "content://com.android.externalstorage.documents/tree/primary%3AScratch"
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


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var vp: Rect2 = ctx.get_scene_root().get_viewport().get_visible_rect()
	var phone: bool = vp.size.x < 700.0
	ctx.log("form: canvas %s (%s)" % [str(vp.size), "phone" if phone else "desktop/tablet"])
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
	app.bridge.vault_disconnect()
	app.open_vault_browse()
	await ctx.wait(1.0)

	# CONTROL: the engine's own refusal quotes the folder address, so stripping it is a real act.
	var raw_java := Pad.RefusingJava.new()
	var raw_drv := Pad.MockDriver.new(URI, raw_java)
	raw_drv.prepare()
	var raw: Dictionary = preload("res://shell/vault_saf_connect.gd").connect_with_driver(app.bridge, URI, "", raw_drv)
	_check(ctx, "CONTROL: the engine refuses a revoked folder", not bool(raw.get("ok", true)), str(raw))
	_check(ctx, "CONTROL: the engine's own text quotes the folder address", String(raw.get("error", "")).contains("content://") or String(raw.get("error", "")).contains("primary"), String(raw.get("error", "")))

	# 1. A refused connect through the window's own picker callback.
	vw._saf_driver_override = Pad.MockDriver.new(URI, Pad.RefusingJava.new())
	vw.connect_saf_uri(URI)
	await ctx.wait(1.0)
	var note: Label = vw.find_child("VaultRefusal", true, false) as Label
	_check(ctx, "a refused connect draws VaultRefusal inside the vault window", note != null and note.is_visible_in_tree())
	if note != null:
		var t := note.text
		ctx.log("refusal text: %s" % t)
		_check(ctx, "it names the failed step (diagnose)", t.contains("stat(root) failed"), t)
		_check(ctx, "it carries the engine's own words", t.contains("The vault said:"), t)
		_check(ctx, "it never shows the folder address (content://, primary, Scratch)", not t.contains("content://") and not t.contains("primary") and not t.contains("Scratch") and not t.contains("%3A"), t)
		var r := DriveCtx.rect_of(note)
		var wr := DriveCtx.rect_of(vw.get_child(0) as Control) if vw.get_child(0) is Control else Rect2()
		_check(ctx, "whole on screen: inside the canvas (rect %s, canvas %s)" % [str(r), str(vp)], r.position.x >= -1.0 and r.end.x <= vp.end.x + 1.0 and r.end.y <= vp.end.y + 1.0 and r.size.y > 10.0)
		_check(ctx, "wrapped, not one cut-off line: the label's minimum width is within its own width", note.get_combined_minimum_size().x <= r.size.x + 1.0, "min %s rect %s" % [str(note.get_combined_minimum_size()), str(r)])
		_check(ctx, "readable: its first line starts at the window's left side (no horizontal cut)", r.position.x >= vp.position.x)
	var leaks := DriveCtx.dump_ui(ctx, "content://")
	for e in leaks:
		ctx.log("LEAK %s %s: %s" % [e["class"], e["path"], str(e["text"]).left(160)])
	_check(ctx, "no control anywhere in the shell shows a content:// address", leaks.is_empty())
	_check(ctx, "nothing was bound by the refusal", not bool(app.bridge.vault_info().get("bound", false)))
	await ctx.capture("vault_refusal")

	# 2. POSITIVE CONTROL: a working mocked folder connects, binds, and the note is gone.
	var good_java := Pad.FakeJava.new()
	good_java.add("Places/Nareth.md", "# Nareth\n")
	vw._saf_driver_override = Pad.MockDriver.new(URI, good_java)
	vw.connect_saf_uri(URI)
	await ctx.wait(1.0)
	_check(ctx, "a good mocked folder binds the vault", bool(app.bridge.vault_info().get("bound", false)))
	_check(ctx, "and the refusal note is gone", vw.find_child("VaultRefusal", true, false) == null)
	# 3. A vault an earlier build named after its address (display name = the content:// uri) is shown by its folder name,
	#    both while connected and while only known to the project; the address is never drawn.
	app.bridge.vault_disconnect()
	vw._connect_refusal = ""
	var old_java := Pad.FakeJava.new()
	old_java.add("Places/Nareth.md", "# Nareth\n")
	var old: Dictionary = preload("res://shell/vault_saf_connect.gd").connect_with_driver(app.bridge, URI, URI, Pad.MockDriver.new(URI, old_java))
	_check(ctx, "CONTROL: a vault whose stored name IS the address connects", bool(old.get("ok", false)))
	_check(ctx, "CONTROL: the engine really holds the address as its name", String(app.bridge.vault_info().get("display_name", "")).begins_with("content://"), str(app.bridge.vault_info().get("display_name", "")))
	vw._rebuild()
	await ctx.wait(0.8)
	var leaks2 := DriveCtx.dump_ui(ctx, "content://")
	for e in leaks2:
		ctx.log("LEAK2 %s: %s" % [e["class"], str(e["text"]).left(160)])
	_check(ctx, "connected under an address-named vault: no control shows the address", leaks2.is_empty())
	_check(ctx, "...and the vault is shown by its folder name", not DriveCtx.dump_ui(ctx, "Scratch").is_empty())
	app.bridge.vault_disconnect()
	vw._rebuild()
	await ctx.wait(0.5)
	vw._saf_driver_override = null
	ctx.log("VAULT REFUSAL %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
