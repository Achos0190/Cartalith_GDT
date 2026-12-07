extends RefCounted
## Ruling JF (owner, 2026-12-06): an old world is offered today's generation rules, once, as one undo step, then
## generated again. The owner's report: a save from before Ruling GO loads `civ.border_friction` 0, so a regenerate
## drew straight province borders.
## Driven through the REAL shell on one form; run once per form (desktop 1600x900, tablet 1280x800, phone 393x852):
##   python -I <launcher> FORM res://tools/rules_offer_drive.gd   (any `fennara_drive.drive_shell` launcher)
## Inputs are environment variables, since the shell reads its own user arguments:
##   JF_OUT   the directory the frames and the scratch saves go to (required);
##   JF_SAVE  a REAL save written before `civ.border_friction` existed, with its substrate (required; the repository's
##            `crates/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip`). It is copied to JF_OUT
##            and the copy is opened, so the fixture is never written.
## Steps and checks (each prints `ok` or `FAIL`; the launcher exits 1 on any FAIL):
##   1. THE OFFER: opening the save shows one card asking the ruling's question word for word, with its Update button
##      named "Update to the new rules" and a note naming "Borders follow terrain"; inside the window; on a touch form
##      both buttons 44 dp or taller. Border friction loaded 0 and the world draws no terrain-following province line.
##   2. NO: a real click on "Keep as it is" closes the card and changes nothing (friction 0, the world unchanged);
##      reopening the same save shows no card (the answer is kept, `DccSettings`).
##   3. YES: with the record cleared the card returns; a real click on its Update button turns friction to 0.6 (and
##      every other offered rule to its default), regenerates, and the world now draws terrain-following province
##      lines; the Edit menu's undo names the update.
##   4. UNDO: a real Ctrl+Z (the phone: a tap on its undo chip) puts every offered rule back to the value it loaded with (friction 0) in one step.
## Step 2 also regenerates the declined world by its old rules (the owner's report: no terrain-following province line).
## Frames `<form>_before.png` (the old world, card up), `<form>_old_rules_regenerated.png` (straight borders) and
## `<form>_after.png` (after the Update's regenerate), provinces shown, are for looking at.

const SENTENCE := "This world was made by older generation rules — update to the new rules?"
const YES_TEXT := "Update to the new rules"
const TOUCH_MIN_DP := 44.0

var _fails := 0
var app: Node
var bridge
var _form := "desktop"
var _out := ""


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _wait_for(ctx, t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		for e in DriveCtx.dump_ui(ctx, t):
			return e
		await ctx.wait(0.25)
	return {}


func _click_entry(ctx, e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


## Past the boot card: the phone's worlds list, or the desktop and tablet welcome (`drive_proof.gd`).
func _past_welcome(ctx) -> void:
	if app.get_viewport().get_visible_rect().size.x < 700.0:
		var nw := await _wait_for(ctx, "+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(ctx, nw)
			var cancel := await _wait_for(ctx, "CANCEL")
			if not cancel.is_empty():
				await _click_entry(ctx, cancel)
		await ctx.wait(1.0)
		return
	var cont := await _wait_for(ctx, "Continue without a world")
	if not cont.is_empty():
		await _click_entry(ctx, cont)
		await ctx.wait(0.6)


func _card() -> Control:
	return app.get_node_or_null("BankSitesOffer") as Control


func _open(ctx, path: String) -> bool:
	var ok: bool = await app.open_project_busy(path)
	await ctx.wait(1.5)
	if app.get("open_project_dialog") != null and app.open_project_dialog:
		app.open_project_dialog.hide()
	return ok


func _shot(ctx, name: String) -> void:
	await ctx.wait(0.6)
	var img: Image = app.get_viewport().get_texture().get_image()
	img.save_png(_out.path_join("%s_%s.png" % [_form, name]))


## Waits until a generate started by the click has finished (or `secs` pass). A "Regenerate this world?" confirm, if
## the world carries authored work, is accepted with a real click on its OK button.
func _await_regenerate(ctx, secs: float = 240.0) -> bool:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	var started := false
	while Time.get_ticks_msec() < end:
		if bridge.generating:
			started = true
		elif started:
			return true
		else:
			for d in app.get_tree().root.find_children("*", "ConfirmationDialog", true, false):
				var cd := d as ConfirmationDialog
				if cd.visible and cd.title == "Regenerate this world?":
					ctx.log("     (the world carries authored work: accepting the regenerate confirm)")
					await DriveCtx.click(ctx, DriveCtx.rect_of(cd.get_ok_button()).get_center())
		await ctx.wait(0.5)
	return false


func _ctrl_z(ctx) -> void:
	for pressed in [true, false]:
		var ev := InputEventKey.new()
		ev.keycode = KEY_Z
		ev.physical_keycode = KEY_Z
		ev.ctrl_pressed = true
		ev.pressed = pressed
		Input.parse_input_event(ev)
		await ctx.wait(0.15)
	await ctx.wait(0.8)


func run(ctx) -> void:
	app = ctx.get_scene_root()
	if not ("bridge" in app):
		app = ctx.get_scene_root().find_child("App", true, false)
	bridge = app.bridge
	_out = OS.get_environment("JF_OUT")
	var src := OS.get_environment("JF_SAVE")
	if _out == "" or src == "":
		ctx.error("JF_OUT and JF_SAVE are required")
		return
	DirAccess.make_dir_recursive_absolute(_out)
	var size: Vector2 = app.get_viewport().get_visible_rect().size
	_form = "phone" if size.x < 700.0 else ("tablet" if bool(DccTheme.is_tablet()) else "desktop")
	ctx.log("form %s, window %s, touch %s" % [_form, str(size), str(DccTheme.is_touch())])
	await _past_welcome(ctx)
	var old := _out.path_join("old_%s.zip" % _form)
	_check(ctx, "the old save is copied for the run", DirAccess.copy_absolute(src, old) == OK, src)

	## 1. the offer. An answer an earlier run left in this scratch APPDATA is cleared first (the record is the world's,
	## so a second run on one scratch root would otherwise be rightly silent), then the save is opened again.
	_check(ctx, "the old save opens", await _open(ctx, old))
	var key := String(bridge.world_gen.bank_sites_offer())
	if DccSettings.bank_offer_answer(key) != "":
		ctx.log("     (clearing an earlier run's answer '%s' and opening again)" % DccSettings.bank_offer_answer(key))
		DccSettings.set_bank_offer_answer(key, "")
		await _open(ctx, old)
	var keys: PackedStringArray = bridge.world_gen.town_rules_offer()
	ctx.log("     offered %d rules: %s" % [keys.size(), ", ".join(keys)])
	_check(ctx, "the engine offers border friction among the rules", keys.has("civ.border_friction"))
	_check(ctx, "the world key carries Ruling JF's suffix", key.length() == 19 and key.ends_with("-jf"), key)
	_check(ctx, "border friction loaded 0 (the save predates it)", bridge.param_get("civ.border_friction") == 0.0, str(bridge.param_get("civ.border_friction")))
	_check(ctx, "the old world draws no terrain-following province line", bridge.province_lines().is_empty(), "%d lines" % bridge.province_lines().size())
	var card := _card()
	_check(ctx, "one offer card is shown", card != null and card.visible)
	if card == null:
		ctx.log("RESULT FAIL (%d failed)" % _fails)
		return
	var text: Label = card.find_child("BankSitesOfferText", true, false)
	_check(ctx, "it asks the ruling's question, word for word", text != null and text.text == SENTENCE, text.text if text != null else "no label")
	var note: Label = card.find_child("BankSitesOfferNote", true, false)
	_check(ctx, "its note names the rule in plain words", note != null and note.text.find("Borders follow terrain") >= 0, note.text if note != null else "no note")
	## The undo place the note names is the form's own: the phone has no Edit menu (JF leftovers), so it points at the map's button.
	_check(ctx, "its note sends undo where this form has it", note != null and ((note.text.find("the undo button on the map puts") >= 0 and note.text.find("Edit ▸") < 0) if _form == "phone" else note.text.find("Edit ▸ Undo puts") >= 0), note.text if note != null else "no note")
	var r := card.get_global_rect()
	_check(ctx, "the card is inside the window", r.position.x >= 0.0 and r.end.x <= size.x and r.position.y >= 0.0 and r.end.y <= size.y, "%s in %s" % [str(r), str(size)])
	var yes: Button = card.find_child("BankSitesOfferYes", true, false)
	var no: Button = card.find_child("BankSitesOfferNo", true, false)
	_check(ctx, "it has its two buttons", yes != null and no != null and yes.text == YES_TEXT and no.text == "Keep as it is")
	if _form != "desktop":
		var floor_px: float = TOUCH_MIN_DP * (float(app._pscale(1000)) / 1000.0 if _form == "phone" else 1.0)
		_check(ctx, "both buttons are 44 dp tall or more", yes.size.y >= floor_px - 0.5 and no.size.y >= floor_px - 0.5, "%.1f and %.1f px against %.1f" % [yes.size.y, no.size.y, floor_px])
	app.viewport.set_layer_visible("provinces", true)
	await _shot(ctx, "before")

	## 2. no
	var dirty0: bool = bridge.world_dirty
	await DriveCtx.click(ctx, DriveCtx.rect_of(no).get_center())
	await ctx.wait(0.6)
	_check(ctx, "Keep closes the card", _card() == null)
	_check(ctx, "Keep leaves border friction 0", bridge.param_get("civ.border_friction") == 0.0)
	_check(ctx, "Keep changes nothing in the world", bridge.world_dirty == dirty0)
	_check(ctx, "the answer is recorded for this world", DccSettings.bank_offer_answer(key) == "no", DccSettings.bank_offer_answer(key))
	_check(ctx, "the same save opens again", await _open(ctx, old))
	_check(ctx, "and is not asked again", _card() == null and String(bridge.world_gen.bank_sites_offer()) == key)
	## The owner's report, reproduced as the control frame: the declined world regenerated by its old rules (Generate
	## world's own path, set-up rather than the feature under test) draws no terrain-following province line.
	app._world_workspace()._regenerate_live()
	_check(ctx, "the declined world regenerates by its old rules", await _await_regenerate(ctx))
	await ctx.wait(1.5)
	_check(ctx, "and its provinces do not follow the terrain (the owner's straight borders)", bridge.province_lines().is_empty() and bridge.param_get("civ.border_friction") == 0.0, "%d lines" % bridge.province_lines().size())
	app.viewport.set_layer_visible("provinces", true)
	await _shot(ctx, "old_rules_regenerated")

	## 3. yes
	DccSettings.set_bank_offer_answer(key, "")
	_check(ctx, "with the record cleared the save opens", await _open(ctx, old))
	card = _card()
	_check(ctx, "and is asked again (the control for step 2)", card != null)
	if card == null:
		ctx.log("RESULT FAIL (%d failed)" % _fails)
		return
	var loaded := {}
	for k in keys:
		loaded[k] = bridge.param_get(k)
	yes = card.find_child("BankSitesOfferYes", true, false)
	await DriveCtx.click(ctx, DriveCtx.rect_of(yes).get_center())
	_check(ctx, "Update regenerates the world", await _await_regenerate(ctx))
	await ctx.wait(1.5)
	_check(ctx, "Update closes the card and records yes", _card() == null and DccSettings.bank_offer_answer(key) == "yes")
	_check(ctx, "border friction is now 0.6", is_equal_approx(float(bridge.param_get("civ.border_friction")), 0.6), str(bridge.param_get("civ.border_friction")))
	var still := PackedStringArray()
	for k in keys:
		if bridge.param_get(k) != bridge.param_info(k).get("default"):
			still.append(k)
	_check(ctx, "every offered rule is at today's default", still.is_empty(), ", ".join(still))
	var lines: Array = bridge.province_lines()
	_check(ctx, "the regenerated world draws terrain-following province lines", lines.size() > 0, "%d lines" % lines.size())
	_check(ctx, "nothing is left to offer", bridge.world_gen.town_rules_offer().is_empty())
	_check(ctx, "Edit ▸ Undo names the update", app.undo_groups.wants_undo() and app.undo_groups.undo_label().find(YES_TEXT) >= 0, app.undo_groups.undo_label())
	app.viewport.set_layer_visible("provinces", true)
	await _shot(ctx, "after")

	## 4. undo: Ctrl+Z where there is a keyboard; on the phone (no accelerators) a tap on the map's undo chip
	## (`PhoneUndoChip`, its undo control). Not `DriveCtx.menu_open(ctx, "Edit", "Undo")`: its row match skips rows
	## above y 100, where the phone's "Undo <label>" row sits, and took "Undo history…" by prefix (2026-12-07).
	if _form == "phone":
		## The helper's own regression (JF leftovers): the phone's Edit list holds an "Undo <label>" row that
		## `DriveCtx._row("Undo")` must return, never the "Undo history…" row the old rule fell to by prefix. Looked
		## at, not clicked: the chip below is the undo under test.
		if await DriveCtx.menu_open(ctx, "Edit", ""):
			var urow := DriveCtx._row(ctx, "Undo")
			var utext := str(urow.get("text", "")).to_lower()
			_check(ctx, "the phone menu's row helper finds the Undo row, not Undo history", utext.begins_with("undo ") and not utext.begins_with("undo history"), utext)
			app._phone_menu.close()
			await ctx.wait(0.5)
		var chip: Button = app.find_child("PhoneUndoChip", true, false)
		_check(ctx, "the phone's undo chip is on screen and enabled", chip != null and chip.is_visible_in_tree() and not chip.disabled)
		if chip != null:
			await DriveCtx.click(ctx, DriveCtx.rect_of(chip).get_center())
		await ctx.wait(0.8)
	else:
		await _ctrl_z(ctx)
	var back := PackedStringArray()
	for k in keys:
		if bridge.param_get(k) != loaded[k]:
			back.append("%s=%s" % [k, str(bridge.param_get(k))])
	_check(ctx, "one Ctrl+Z puts every offered rule back as loaded", back.is_empty(), ", ".join(back))
	_check(ctx, "border friction is 0 again", bridge.param_get("civ.border_friction") == 0.0, str(bridge.param_get("civ.border_friction")))
	ctx.log("RESULT %s (%d failed)" % ["PASS" if _fails == 0 else "FAIL", _fails])
