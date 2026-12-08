extends RefCounted
## Asset-library cards size to their content without `AssetLibraryWindow._settle_card` (2026-12-08, the row
## "`_settle_card` is redundant now that `DccWidgets.modal_present` fits every desktop and tablet card").
## Real shell, one form per launch (desktop 1600x900, tablet 1700x1000, phone 393x852), launched through
## `tools/fennara_drive.py`'s `drive_shell`. Env ASL_SHOTS: where frames and the log go; ASL_TAG: a suffix for the form.
##
## It opens four of the library's eight `modal_card`s (the card is what is under test, so the three that need a
## picker or a pack are raised through the window's own function; the Report card is raised by a real tap on the
## library's Report chip) and, for each, checks what `jr_lock_drive.gd` C9 checks for the discard card:
##   - desktop and tablet: the card is shorter than 75 % of the screen; the lowest label or button lies within
##     `CARD_PAD_MAX` px of the card's bottom edge (the card ends at its content, not at the screen's bottom);
##   - every form: the card lies inside the screen and each answer button is on screen and tappable by a real tap,
##     and the tap dismisses the card.
## The phone's card is a full-screen sheet by design (`DccWidgets.phone_present`), so the 75 % and padding readings do
## not apply there. The positive control per card is that the buttons were found at all. All sizes are window px
## (`DriveCtx.rect_of`) times the root's content scale, as C9 does. Never edit the shell from here: it only reads.

const CARD_PAD_MAX := 40.0
const CARD_H_MAX := 0.75

var _fails := 0
var _ctx
var _app
var _vp: Viewport
var _touch := false
var _form := ""
var _shots := ""


func _check(what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	_log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _log(s: String) -> void:
	_ctx.log(s)
	if _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		var path := "%s/%s_log.txt" % [_shots, _form]
		var f := FileAccess.open(path, FileAccess.READ_WRITE if FileAccess.file_exists(path) else FileAccess.WRITE)
		f.seek_end()
		f.store_line("%d %s" % [Time.get_ticks_msec(), s])
		f.close()


func _frames(n: int) -> void:
	for _i in n:
		await _app.get_tree().process_frame


func _shot(name: String) -> void:
	await _frames(4)
	var img: Image = await _ctx.frame(4096)
	if img != null and _shots != "":
		DirAccess.make_dir_recursive_absolute(_shots)
		img.save_png("%s/%s_%s.png" % [_shots, _form, name])


## A real tap. A touch form sends ONE `InputEventScreenTouch` pair through `Input.parse_input_event`, the path an
## Android finger takes, so the engine itself emulates the mouse (`emulate_mouse_from_touch`) and a button fires once.
## **Until 2026-12-08 this pushed the touch AND a hand-made `InputEventMouseButton` straight into the viewport**, which
## is two clicks per tap: the tablet's Report chip raised two identical cards stacked on each other, so the first tap
## on Done closed only the top one ("the first tap is lost", an `OUTSTANDING_WORK.md` row; it was this helper, not the
## shell: a single `parse_input_event` touch raises one card). `ASL_MUTATE=double_tap` restores the old pair, and the
## "exactly one card" and first-tap checks must go red under it. The desktop sends the mouse alone, as before.
func _tap(p: Vector2) -> void:
	var double := OS.get_environment("ASL_MUTATE") == "double_tap"
	if not _touch:
		var hv := InputEventMouseMotion.new()
		hv.position = p
		hv.global_position = p
		_vp.push_input(hv)
		await _frames(2)
	for down in [true, false]:
		if _touch:
			var t := InputEventScreenTouch.new()
			t.index = 0
			t.pressed = down
			t.position = p
			if double:
				_vp.push_input(t)
			else:
				Input.parse_input_event(t)
		if not _touch or double:
			var m := InputEventMouseButton.new()
			m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
			m.button_index = MOUSE_BUTTON_LEFT
			m.pressed = down
			m.position = p
			m.global_position = p
			m.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
			_vp.push_input(m)
		await _frames(3)
	await _frames(4)


func _wait_entry(pred: Callable, secs := 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var es := DriveCtx.dump_ui(_ctx).filter(pred)
		if not es.is_empty():
			return es[0]
		await _ctx.wait(0.25)
	return {}


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


## The visible card whose title starts with `title`, or null.
func _card(title: String) -> AcceptDialog:
	for n in _app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		var d := n as AcceptDialog
		if d.visible and not d.is_queued_for_deletion() and d.title.begins_with(title):
			return d
	return null


## How many visible, not-closing cards have a title starting with `title`.
func _count_cards(title: String) -> int:
	var n := 0
	for c in _app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		var d := c as AcceptDialog
		if d.visible and not d.is_queued_for_deletion() and d.title.begins_with(title):
			n += 1
	return n


## A visible button inside `d` whose text is `text`, or null.
func _button_in(d: Window, text: String) -> Button:
	for b in d.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.strip_edges() == text:
			return b as Button
	return null


## Measures the card `title` and then dismisses it by a real tap on `answer`.
func _measure_and_close(title: String, answer: String, tag: String) -> void:
	await _frames(8)
	await _ctx.wait(0.5)   # `_fit_card_height` waits two frames, then reshapes
	var d := _card(title)
	_check("%s: the card is showing" % tag, d != null)
	## One tap on the chip raises ONE card (two stacked cards were what made the first tap on Done look lost).
	_check("%s: exactly one card is up" % tag, _count_cards(title) == 1, "%d cards titled \"%s\"" % [_count_cards(title), title])
	if d == null:
		return
	var f: float = _app.get_tree().root.content_scale_factor
	var screen := Rect2(Vector2.ZERO, Vector2(_app.get_tree().root.size))
	var low := 0.0
	for c in d.find_children("*", "Control", true, false):
		var ctl := c as Control
		## `AcceptDialog` keeps an empty message Label the size of the whole card: no text, so no content.
		if not ctl.is_visible_in_tree() or not (ctl is Label or ctl is Button) or ctl.get("text").strip_edges() == "":
			continue
		low = maxf(low, DriveCtx.rect_of(ctl).end.y)
	var card_bottom := float(d.position.y + d.size.y) * f
	var card_h := float(d.size.y) * f
	var btn := _button_in(d, answer)
	var br := DriveCtx.rect_of(btn) if btn != null else Rect2()
	_check("%s: positive control: the \"%s\" button and some text were found" % [tag, answer], btn != null and low > 0.0)
	_check("%s: the \"%s\" button is on screen" % [tag, answer], btn != null and screen.encloses(br), str(br))
	if not DccTheme.is_phone():
		_check("%s: card height under 75 %% of the screen" % tag, card_h <= CARD_H_MAX * screen.size.y,
			"card_h=%.1f max=%.1f" % [card_h, CARD_H_MAX * screen.size.y])
		_check("%s: the card ends within its content and padding" % tag,
			card_bottom >= low and card_bottom - low <= CARD_PAD_MAX * f,
			"bottom-gap=%.1f (max %.1f)" % [card_bottom - low, CARD_PAD_MAX * f])
	else:
		_check("%s: the sheet lies inside the screen" % tag, card_h <= screen.size.y + 0.5, "card_h=%.1f screen_h=%.1f" % [card_h, screen.size.y])
	await _shot(tag.replace(" ", "_"))
	if btn != null:
		await _tap(br.get_center())
		await _ctx.wait(0.3)
		## The FIRST tap must dismiss the card, no retry (the old "tap again once" allowance hid the helper's double click).
		_check("%s: a real tap on \"%s\" dismisses it" % [tag, answer], _card(title) == null)
		if _card(title) != null:   # setup only, so the later cards still run
			_card(title).hide()
	await _frames(6)


func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("ASL_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_form += OS.get_environment("ASL_TAG")
	_touch = DccTheme.is_touch()
	_log("form %s canvas %s touch=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch)])

	# past the welcome card / worlds list (as jr_lock_drive.gd does)
	if DccTheme.is_phone():
		var nw := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "+ NEW WORLD")
		if not nw.is_empty():
			await _tap(_centre(nw))
			var cancel := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "CANCEL", 10.0)
			if not cancel.is_empty():
				await _tap(_centre(cancel))
	else:
		for _i in 3:
			var cont := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "Continue without a world", 10.0)
			if cont.is_empty():
				break
			await _tap(_centre(cont))
			await _ctx.wait(1.5)
	await _ctx.wait(1.0)

	_app.open_asset_library()   # setup: the menu route is not under test
	await _ctx.wait(1.5)
	var lib: AssetLibraryWindow = _app.asset_library_window
	_check("setup: the library window is open", lib.visible)

	# 1. the Report card, raised by a real tap on the library's Report chip
	var rep := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "Report", 10.0)
	if not rep.is_empty():
		await _tap(_centre(rep))
		await _measure_and_close("Pack report", "Done", "report card")
	else:   # the phone's chip lives on a pane that is not showing: raise the card through the chip's own handler
		_log("NOTE the Report chip is not on screen on this form: the card is raised through its handler")
		lib._on_report()
		await _measure_and_close("Pack report", "Done", "report card")

	# 2.-4. the other cards through the window's own functions
	lib._confirm_blank_licence_export()
	await _measure_and_close("Export without a licence", "Cancel", "licence card")
	lib.show_folder_empty({"folder": "scratch_art", "layout_label": "a flat folder of images",
		"notes": PackedStringArray(["No .png file was found directly inside this folder, so nothing was read from it.",
			"Subfolders are read only when they follow a known pack layout."])}, "C:/scratch_art")
	await _measure_and_close("Nothing to import", "Done", "empty folder card")
	lib._replace_card("The scratch pack", PackedStringArray(["Ground: grass", "Ground: sand", "Trees: oak"]),
		"Cancel leaves the library as it is; the map is not changed", "cancelled", func(): pass)
	await _measure_and_close("Replace library art", "Cancel", "replace card")

	_log("%s: %d failures" % [_form, _fails])
