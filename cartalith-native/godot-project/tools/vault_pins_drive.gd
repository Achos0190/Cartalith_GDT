extends RefCounted
## Ruling IN item 4 (owner, 2026-11-30), the vault half: the pins' folder is "Pins", not "Points of interest", and an existing
## vault's folder is renamed on connect; a disabled primary button (Save on a read-only note) is grey on the phone like the
## desktop's, not gold. Run per form: `python -I fennara_drive.py GODOT --shell desktop|tablet|phone res://tools/vault_pins_drive.gd
## --dll DLL --out DIR --root C:/cw/<root>` (env VP_SHOTS for frames).
## Reads and writes only scratch vaults under the scratch APPDATA's user dir (`user://`), never a real vault.
##   P1 a vault holding `Points of interest/` and a note linking to it: connect renames the folder (the file is there under
##      `Pins/`, none under the old name), rewrites the other note's link, reports it in `vault_info().pins_status`, and the
##      vault window says so (`VaultPinsStatus`).
##   P2 a vault holding BOTH folders is left byte for byte, and says both were left.
##   P3 `vault_suggested_path("poi", ...)` is `Pins/<name>.md`.
##   S1 a read-only (generated timeline) note opened in the vault window has Save on screen and disabled; its pixels under the
##      button's left pad are NOT the accent (a positive control: with the button enabled the same pixels ARE the accent).
## Every check is an ok/FAIL line against a literal. Frames `$VP_SHOTS/<form>_<step>.png`.

var _fails := 0
var _ctx
var _form := ""
var _shots := ""


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(t: String, cls: String = "") -> Dictionary:
	for e in DriveCtx.dump_ui(_ctx, t):
		if cls == "" or e["class"] == cls:
			return e
	return {}


func _wait_for(t: String, secs: float = 20.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var e := _find(t)
		if not e.is_empty():
			return e
		await _ctx.wait(0.25)
	return {}


func _click_entry(e: Dictionary) -> void:
	var r: Array = e["rect"]
	await DriveCtx.click(_ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))


func _put(root: String, rel: String, text: String) -> void:
	var p := root.path_join(rel)
	DirAccess.make_dir_recursive_absolute(p.get_base_dir())
	var f := FileAccess.open(p, FileAccess.WRITE)
	f.store_string(text)
	f.close()


func _read(root: String, rel: String) -> String:
	var f := FileAccess.open(root.path_join(rel), FileAccess.READ)
	if f == null:
		return "<missing>"
	var t := f.get_as_text()
	f.close()
	return t


## The frame, saved when `VP_SHOTS` is set.
func _frame(name: String) -> Image:
	await _ctx.wait(0.4)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])
	return img


## The colour under the left pad of `b` (the pill's padding, left of the text), median of three pixels on its centre row.
func _pad_colour(img: Image, b: Control) -> Color:
	var r := DriveCtx.rect_of(b)
	var y := int(r.position.y + r.size.y * 0.5)
	var px := []
	for f in [0.05, 0.07, 0.09]:
		px.append(img.get_pixel(clampi(int(r.position.x + r.size.x * f), 0, img.get_width() - 1), clampi(y, 0, img.get_height() - 1)))
	return px[1]


func _dist(a: Color, b: Color) -> float:
	return absf(a.r - b.r) + absf(a.g - b.g) + absf(a.b - b.b)


func run(ctx) -> void:
	_ctx = ctx
	var app = ctx.get_scene_root()
	if not app.has_method("open_vault_browse"):
		app = ctx.get_scene_root().find_child("App", true, false)
	var phone: bool = DccTheme.is_phone()
	_form = "phone" if phone else ("tablet" if DccTheme.is_tablet() else "desktop")
	_shots = OS.get_environment("VP_SHOTS")
	if phone:
		var nw := await _wait_for("+ NEW WORLD")
		if not nw.is_empty():
			await _click_entry(nw)
			var cancel := await _wait_for("CANCEL")
			if not cancel.is_empty():
				await _click_entry(cancel)
	else:
		var cont := await _wait_for("Continue without a world")
		if not cont.is_empty():
			await _click_entry(cont)
	await ctx.wait(1.0)

	# P1: the old folder, a note linking to it
	var base := ProjectSettings.globalize_path("user://pins_vaults_%d" % Time.get_ticks_msec())
	var v1 := base.path_join("old")
	_put(v1, "Points of interest/Gilded Mug.md", "A tavern.\n")
	_put(v1, "Journal/J.md", "See [[Points of interest/Gilded Mug]].\n")
	_put(v1, "Gen.md", "---\ncartalith: generated-timeline\n---\n# Timeline\n\n- 412 AD something\n")
	var r: Dictionary = app.bridge.vault_connect(v1, "pins scratch")
	_check("P1a the connect worked", bool(r.get("ok", false)), str(r))
	_check("P1b the folder is `Pins` now, with its note", _read(v1, "Pins/Gilded Mug.md") == "A tavern.\n", _read(v1, "Pins/Gilded Mug.md"))
	_check("P1c ... and nothing is left under `Points of interest`", not DirAccess.dir_exists_absolute(v1.path_join("Points of interest")))
	_check("P1d ... the note that linked to it follows (shortest link that resolves)", _read(v1, "Journal/J.md") == "See [[Gilded Mug]].\n", _read(v1, "Journal/J.md"))
	var info: Dictionary = app.bridge.vault_info()
	_check("P1e the vault's status says so", String(info.get("pins_status", "")) == "The folder \"Points of interest\" was renamed to \"Pins\" (1 note(s), 0 link(s) followed).", String(info.get("pins_status", "<absent>")))
	_check("P3 a new pin's note goes to Pins/", String(app.bridge.vault_suggested_path("poi", "Gilded Mug")) == "Pins/Gilded Mug.md", String(app.bridge.vault_suggested_path("poi", "Gilded Mug")))
	app.vault_window.open_browse()
	await ctx.wait(1.5)
	var lab := app.vault_window.find_child("VaultPinsStatus", true, false) as Label
	_check("P1f the vault window shows that status", lab != null and lab.is_visible_in_tree() and lab.text.begins_with("The folder"), "" if lab == null else lab.text)
	await _frame("01_vault_status")

	# S1: the read-only note's Save
	app.vault_window.open_note("Gen.md")
	await ctx.wait(2.0)
	var save: Button = null
	for b in app.vault_window.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.to_upper() == "SAVE":
			save = b
	_check("S1a the read-only note's Save is on screen", save != null)
	if save != null:
		_check("S1b ... and disabled", save.disabled)
		var grey := await _frame("02_save_disabled")
		var acc: Color = DccTheme.c("accent")
		var c_off := _pad_colour(grey, save)
		save.disabled = false   # positive control only: the same pixels must read as the accent when the button is live
		await ctx.wait(0.3)
		var gold := await _frame("03_save_enabled_control")
		var c_on := _pad_colour(gold, save)
		save.disabled = true
		_check("S1c control: the enabled Save's pad is the accent (measure sees gold)", _dist(c_on, acc) < 0.15, "%s vs accent %s" % [str(c_on), str(acc)])
		_check("S1d the disabled Save's pad is not the accent", _dist(c_off, acc) > 0.4, "%s vs accent %s" % [str(c_off), str(acc)])
		_check("S1e ... and is the desktop's grey (the sunken ground, a few percent off its own)", _dist(c_off, DccTheme.c("sunken")) < 0.12, "%s vs sunken %s" % [str(c_off), str(DccTheme.c("sunken"))])
	app.vault_window.hide()
	await ctx.wait(0.5)

	# P2: both folders
	var v2 := base.path_join("both")
	_put(v2, "Points of interest/Old.md", "old\n")
	_put(v2, "Pins/New.md", "new\n")
	app.bridge.vault_disconnect()
	var r2: Dictionary = app.bridge.vault_connect(v2, "both scratch")
	_check("P2a the connect worked", bool(r2.get("ok", false)), str(r2))
	_check("P2b both folders are untouched", _read(v2, "Points of interest/Old.md") == "old\n" and _read(v2, "Pins/New.md") == "new\n" and _read(v2, "Pins/Old.md") == "<missing>")
	var info2: Dictionary = app.bridge.vault_info()
	_check("P2c the status says both were left", String(info2.get("pins_status", "")).contains("both \"Points of interest\" and \"Pins\" folders"), String(info2.get("pins_status", "<absent>")))
	ctx.log("VAULT PINS %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
