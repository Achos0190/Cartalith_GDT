extends RefCounted
## Ruling JR (owner, 2026-12-07): a sculpted world locks Generate until the user ticks "I understand my sculpting is
## lost". **Since FX-08b (Ruling LC item 12, NQ-1) only while Generate would make another world**: the open world made again
## keeps its sculpting, so every lock check here first asks for another seed (`_other_seed`). Real shell, real input, one form per launch (desktop, tablet, phone; text size and UI scale
## come from the launcher's settings file and `--ui-scale`).
##
## Checks, in order (each prints ok / FAIL; the launcher exits 1 on any FAIL):
##   C0  positive control: on a fresh, unsculpted world the dock's Generate is enabled, carries no padlock, hides the
##       unlock box, and a real click on it starts a generation.
##   C1  one sculpt stamp locks: `generate_locked()`, the button disabled with the padlock and the lock tooltip, the
##       unlock box shown unticked and at least 44 px tall.
##   C2  every route refuses (no `generation_started`, no "Regenerate this world?" question): a real click/tap on the
##       dock button (which also shows the explanation note), File > Generate world (row disabled with the padlock;
##       on the phone the MENU row tapped), Ctrl+R (not on the phone: no menu bar), the command index row (unavailable, and run_row as a quick-bar pin
##       does), the tool-options `_run_pipeline`, a live dial regenerate, and the assistant's regenerate-after-apply
##       (its hint says the settings were applied, its card no longer offers "Apply and regenerate").
##   C3  a real click on the box unlocks; a real click on Generate then asks the discard question (no generation).
##   C3b each C2 route reaches the discard question once unlocked (the tool-options route, which never asked, generates).
##   C4  a new stamp locks again and unticks the box (checked BEFORE the C3b generate, which clears the state anyway).
##   C5  a committed sculpt (empty draft) stays locked.
##   C6  a world saved with a draft and reopened (after a fresh generate) is locked; the fresh world was not.
##   C7  (2026-12-08) the discard question is usable on this form: its title drawn, every line inside the screen, both
##       answers on screen and tappable; a real tap on Cancel leaves the world and its stamp, a real tap on
##       "Generate without my work" regenerates. Red on the phone while it was a stock `ConfirmationDialog`.
##   C10 (Ruling JT item 2, 2026-12-08) the save's committed-sculpt marker: commit the reopened draft, save (the
##       archive's `drafts/sculpt.json` carries `"committed":true`), reopen -> locked with an empty draft; an unsculpted
##       world's save carries no `committed` key and reopens unlocked; the committed world reopened, unlocked by a real
##       tap on the box and regenerated, saves without the key and reopens unlocked.
##   C8  (2026-12-08, desktop and tablet) the start screen's "Continue without a world" is listed by `DriveCtx.dump_ui`
##       and one real tap at its `rect_of` centre dismisses it. Red on the tablet at UI scale 1.5 while `dump_ui`'s
##       on-screen test was in canvas units.
## Env JR_SHOTS: where frames and the log go; JR_TAG: a suffix for the form name. Launched through
## `tools/fennara_drive.py`'s `drive_shell` with the form's window args (desktop 1600x900, tablet 1700x1000 --density=1.0,
## phone 393x852 --force-touch; `--ui-scale 1.5` and a settings file with `[text_size] scale=1.5` for the scaled runs).

var _fails := 0
var _checks := 0
var _ctx
var _app
var _vp: Viewport
var _bridge
var _ww
var _touch := false
var _form := ""
var _shots := ""
var _gen_starts := 0


func _check(what: String, cond: bool, detail: String = "") -> void:
	_checks += 1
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


# ---- real input: a finger is a ScreenTouch plus Godot's emulated mouse (stale_cue_drive.gd's) -------------------------

func _dn(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = true
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = true
		m.position = p
		m.global_position = p
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _mv(p: Vector2, from: Vector2) -> void:
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		Input.parse_input_event(d)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseMotion.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.position = p
		m.global_position = p
		m.relative = p - from
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
		_vp.push_input(m)
	await _frames(2)


func _up(p: Vector2) -> void:
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = false
		t.position = p
		Input.parse_input_event(t)
	# One finger: the touch goes through Input.parse_input_event and the engine emulates the mouse itself (as asl_cards_drive.gd::_tap, 2026-12-08);
	# a hand-made mouse event pushed as well is a second click.
	if not _touch:
		var m := InputEventMouseButton.new()
		m.device = InputEvent.DEVICE_ID_EMULATION if _touch else 0
		m.button_index = MOUSE_BUTTON_LEFT
		m.pressed = false
		m.position = p
		m.global_position = p
		_vp.push_input(m)
	await _frames(4)


func _tap(p: Vector2) -> void:
	if not _touch:
		var hv := InputEventMouseMotion.new()
		hv.position = p
		hv.global_position = p
		_vp.push_input(hv)
		await _frames(2)
	await _dn(p)
	await _up(p)
	await _frames(4)


func _drag(a: Vector2, b: Vector2, steps: int = 8) -> void:
	await _dn(a)
	var cur := a
	for s in steps:
		var nxt := a.lerp(b, float(s + 1) / float(steps))
		await _mv(nxt, cur)
		cur = nxt
	await _up(b)


func _key(code: Key, ctrl := false) -> void:
	for down in [true, false]:
		var k := InputEventKey.new()
		k.pressed = down
		k.keycode = code
		k.physical_keycode = code
		k.ctrl_pressed = ctrl
		_vp.push_input(k)
	await _frames(3)


func _entries(pred: Callable) -> Array:
	return DriveCtx.dump_ui(_ctx).filter(pred)


func _wait_entry(pred: Callable, secs := 30.0) -> Dictionary:
	var end := Time.get_ticks_msec() + int(secs * 1000)
	while Time.get_ticks_msec() < end:
		var es := _entries(pred)
		if not es.is_empty():
			return es[0]
		await _ctx.wait(0.25)
	return {}


func _centre(e: Dictionary) -> Vector2:
	var r: Array = e["rect"]
	return Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)


func _reveal(c: Control) -> void:
	var n: Node = c.get_parent()
	while n != null:
		if n is ScrollContainer:
			(n as ScrollContainer).ensure_control_visible(c)
		n = n.get_parent()
	await _frames(6)


func _wait_idle() -> void:
	await _ctx.wait(1.0)
	var end := Time.get_ticks_msec() + 300000
	while Time.get_ticks_msec() < end and (_bridge.generating or not _bridge.has_world \
			or (_app.busy_overlay != null and _app.busy_overlay.visible)):
		await _ctx.wait(0.5)
	await _ctx.wait(1.5)
	await _frames(10)


# ---- the shell state the checks read ---------------------------------------------------------------------------------

## The discard question `world_workspace.gd::_confirm_discard` raises, if one is showing. Searched as `AcceptDialog`
## from the tree's root: since 2026-12-08 it is `app.gd::_confirm`'s `DccWidgets.modal_card` (an `AcceptDialog` parked
## under `DccWidgets.stack_host`), and before that a stock `ConfirmationDialog` (a subclass, so still found: the C7
## checks, not this lookup, are what tell the two apart).
func _discard_dialog() -> AcceptDialog:
	for n in _app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		var d := n as AcceptDialog
		if d.visible and not d.is_queued_for_deletion() and d.title == "Regenerate this world?":
			return d
	return null


## How many discard questions are showing (C7: one press must raise exactly one).
func _discard_count() -> int:
	var n := 0
	for w in _app.get_tree().root.find_children("*", "AcceptDialog", true, false):
		var d := w as AcceptDialog
		if d.visible and not d.is_queued_for_deletion() and d.title == "Regenerate this world?":
			n += 1
	return n


## A visible button inside `d` whose text is `text` (stripped), or null.
func _button_in(d: Window, text: String) -> Button:
	for b in d.find_children("*", "Button", true, false):
		if (b as Button).is_visible_in_tree() and (b as Button).text.strip_edges() == text:
			return b as Button
	return null


## Closes any discard question (its Cancel), so the next route starts clean. Setup only: the real tap on Cancel is
## C7's check, so here the button's own signal is enough (a stock dialog without one is hidden instead).
func _close_discard() -> void:
	var d := _discard_dialog()
	if d != null:
		var c := _button_in(d, "Cancel")
		if c != null:
			c.pressed.emit()
		else:
			d.hide()
		await _frames(4)


## C7 (`OUTSTANDING_WORK.md` "Found by the Ruling JR probe", 2026-12-08): the discard question is readable and
## answerable on this form. In click space (window px: `DriveCtx.rect_of`), against the window's own size, so it holds
## at a UI scale too: the title is drawn, every label of the question lies inside the screen (wrapped, not running off
## the right edge), both answers are on screen and tappable (44 px tall on a touch form, `DccTheme.PHONE_TAP_MIN`).
## Before the fix the phone drew a stock `ConfirmationDialog`: an empty title bar, prose off the right edge and no
## buttons on screen (`phone_04_discard_question.png`). Returns the two buttons, or {} when the question is unusable.
func _check_discard_layout(d: AcceptDialog) -> Dictionary:
	var screen := Rect2(Vector2.ZERO, Vector2(_app.get_tree().root.size))
	var title_drawn := false
	var prose_seen := false
	var outside: Array[String] = []
	for l in d.find_children("*", "Label", true, false):
		var lab := l as Label
		if not lab.is_visible_in_tree() or lab.text.strip_edges() == "":
			continue
		var r := DriveCtx.rect_of(lab)
		if lab.text.strip_edges().to_upper() == "REGENERATE THIS WORLD?":
			title_drawn = true
		if lab.text.begins_with("The seed is different"):
			prose_seen = true
		if not screen.encloses(r.grow(-0.5)):
			outside.append("%s @ %s" % [lab.text.left(24), str(r)])
	_check("C7 the discard question draws its title (\"Regenerate this world?\") inside the card", title_drawn)
	_check("C7 positive control: the question's prose label was found", prose_seen)
	_check("C7 every line of the question lies inside the screen (%s)" % str(screen.size), outside.is_empty(), ", ".join(outside).left(200))
	_check_card_hugs_content(d)
	var out := {}
	var floor_px := 44.0 if _touch else 1.0
	for t in ["Cancel", "Generate without my work"]:
		var b := _button_in(d, t)
		var r := DriveCtx.rect_of(b) if b != null else Rect2()
		## A touch form's floor is 44 dp, which is 44 window px times the root's content scale.
		var need: float = floor_px * _app.get_tree().root.content_scale_factor
		var ok: bool = b != null and screen.encloses(r) and r.size.y >= need - 0.5 and not b.disabled
		_check("C7 the \"%s\" answer is on screen and tappable" % t, ok, "rect=%s need_h=%.1f" % [str(r), need])
		if ok:
			out[t] = b
	return out


## C9 (2026-12-08, desktop and tablet; the phone's card is a full-screen sheet by design): the card is as tall as its
## content. Three readings, because one alone can be fooled: the card window is shorter than `CARD_H_MAX` of the screen;
## the gap from the lowest text line down to the top of the answer buttons is at most `CARD_GAP_MAX` px; and the card's
## bottom edge lies within `CARD_PAD_MAX` px of the lowest button's bottom (the body's own 14 px pad, the border and the
## dialog's hidden button bar, with slack for font rounding). All in window px by `DriveCtx.rect_of`, times the root's content scale. Red while
## `modal_present` left the window at the 5 787 px `AcceptDialog` took when its prose had no width yet: the box then
## stretches the buttons to the bottom, so the third reading alone passed (measured by the `_fit_card_height` mutant).
## The positive control is that the lowest item found is below the title, so the scan reached the buttons.
const CARD_PAD_MAX := 40.0
const CARD_GAP_MAX := 40.0
const CARD_H_MAX := 0.75

func _check_card_hugs_content(d: AcceptDialog) -> void:
	if DccTheme.is_phone():
		return
	var f: float = _app.get_tree().root.content_scale_factor
	var low := 0.0
	var text_low := 0.0
	var btn_top := INF
	var title_bottom := 0.0
	for c in d.find_children("*", "Control", true, false):
		var ctl := c as Control
		## `AcceptDialog` keeps an empty message `Label` the size of the whole card: it holds no text, so it is no content.
		if not ctl.is_visible_in_tree() or not (ctl is Label or ctl is Button) or ctl.get("text").strip_edges() == "":
			continue
		var r := DriveCtx.rect_of(ctl)
		low = maxf(low, r.end.y)
		if ctl is Label:
			## A button's own caption is a Label child: it is the button, not the text above it.
			var in_button := false
			var up := ctl.get_parent()
			while up != null and up != d:
				in_button = in_button or up is BaseButton
				up = up.get_parent()
			if not in_button:
				text_low = maxf(text_low, r.end.y)
			if (ctl as Label).text.strip_edges().to_upper() == "REGENERATE THIS WORLD?":
				title_bottom = r.end.y
		elif (ctl as Button).text.strip_edges() in ["Cancel", "Generate without my work"]:
			btn_top = minf(btn_top, r.position.y)
	var card_bottom := float(d.position.y + d.size.y) * f
	var screen_h: float = _app.get_tree().root.size.y
	_check("C9 positive control: the lowest label or button found lies below the card's title, and the buttons were found", title_bottom > 0.0 and low > title_bottom + 20.0 and btn_top < INF, "low=%.1f title=%.1f btn_top=%.1f" % [low, title_bottom, btn_top])
	_check("C9 the discard card ends within its content and padding, not at the screen's bottom",
		card_bottom - low <= CARD_PAD_MAX * f and card_bottom >= low and float(d.size.y) * f <= CARD_H_MAX * screen_h and btn_top - text_low <= CARD_GAP_MAX * f,
		"card_h=%.1f (max %.1f) bottom-gap=%.1f (max %.1f) text-to-buttons=%.1f (max %.1f)" % [float(d.size.y) * f, CARD_H_MAX * screen_h, card_bottom - low, CARD_PAD_MAX * f, btn_top - text_low, CARD_GAP_MAX * f])


## Makes one stamp on the draft through the bridge's own stroke calls (setup; the sculpt tool is not under test).
func _stamp(fx: float) -> void:
	var gs: Vector2i = _bridge.grid_size()
	_bridge.sculpt_begin_stroke()
	_bridge.sculpt_add_point(gs.x * fx, gs.y * 0.50)
	_bridge.sculpt_add_point(gs.x * (fx + 0.04), gs.y * 0.52)
	_bridge.sculpt_end_stroke()
	_other_seed()
	await _frames(6)


## A small world of seed `s` through the engine call, then the New World form adopts it so the dock's Generate
## rebuilds this size (as `DccApp._load_project` does after an open).
func _small_world(s: int) -> void:
	_bridge.generate({"seed": s, "width_km": 400.0, "grid_w": 256, "grid_h": 160, "archetype": "", "villages": true, "sea_level": 0.45}, true)
	await _wait_idle()
	_app.new_world_dialog.adopt_opened_world(s, _bridge.grid_size(), _bridge.last_width_km)


## Asks for a world other than the open one: the only Generate that still loses the sculpting.
func _other_seed() -> void:
	_app.new_world_dialog.seed_input.value = int(_bridge.world_gen.get_seed()) + 1


## The dock's Generate button brought on screen (the phone's sheet pulled up first).
func _gen_btn() -> Button:
	## `DccTheme.is_phone()`, not `_form == "phone"`: `_form` carries the run's tag ("phone_t1.5"), so a tagged phone
	## run skipped this and never opened the sheet (every C0 check red at text size 150 %, 2026-12-08).
	if DccTheme.is_phone() and _app.has_method("phone_detent") and _app.phone_detent() != "full":
		var grab: Control = _app.get("_phone_sheet_grab")
		var sheet: Control = _app.get("_phone_tool_sheet")
		if grab != null and sheet != null and grab.is_visible_in_tree():
			var g0 := DriveCtx.rect_of(grab).get_center()
			var dy: float = DriveCtx.rect_of(sheet).size.y - float(_app._phone_detent_height("full"))
			await _drag(g0, g0 + Vector2(0.0, dy), 10)
			await _ctx.wait(0.8)
		## Setup, not under test: at text size 150 % the drag above left the sheet at its peek (2026-12-08, frame
		## `phone_t1.5_00_fresh_unlocked.png`: the first-run "Drag this handle" hint sits over the grab), so the sheet
		## is opened the way its own detent setter does rather than skipping every check below.
		if _app.phone_detent() != "full":
			_log("   setup: the sheet drag left it at '%s'; opening it with set_phone_detent" % _app.phone_detent())
			_app.set_phone_detent("full")
			await _ctx.wait(0.8)
	var b: Button = _ww._gen_btn
	if b != null:
		await _reveal(b)
	return b


## One route: `act` runs; the route refused when no generation started and no discard question rose.
func _refused(what: String, act: Callable) -> void:
	var before := _gen_starts
	await act.call()
	await _ctx.wait(0.6)
	var asked := _discard_dialog() != null
	_check("C2 %s refuses (no generation, no discard question)" % what, _gen_starts == before and not _bridge.generating and not asked,
		"starts %d->%d asked=%s" % [before, _gen_starts, str(asked)])
	await _close_discard()
	await _wait_idle()


## The bar menu holding Generate world (710): File on the PC and the wide tablet, World on the short tablet bar.
func _generate_menu() -> MenuButton:
	for nm in ["File", "World"]:
		var mb: MenuButton = DriveCtx._menu_button(_ctx, nm)
		if mb != null and mb.get_popup().get_item_index(710) >= 0:
			return mb
	return null


## Phone: MENU > File opened by real taps, and the Generate world row's entry (its exact label), or {}.
func _phone_file_row() -> Dictionary:
	await DriveCtx.menu_open(_ctx, "File")
	await _ctx.wait(0.5)
	return await _wait_entry(func(e): return str(e["text"]).strip_edges() == "Generate world" and float(e["rect"][1]) > 80.0, 5.0)


## Phone: leaves the MENU screen by a tap on the bottom bar's GENERATE tab (the dock's sheet), as a person does.
func _phone_back_to_dock() -> void:
	var h: float = _vp.get_visible_rect().size.y
	var tabs := _entries(func(e): return str(e["text"]).strip_edges() == "GENERATE" and float(e["rect"][1]) > h * 0.8)
	_check("phone: the bottom bar's GENERATE tab is on screen", not tabs.is_empty())
	if not tabs.is_empty():
		await _tap(_centre(tabs[0]))
		await _ctx.wait(1.0)
	await _gen_btn()


## One route once unlocked: `act` runs and the discard question rises (no generation yet); it is then cancelled.
func _asks(what: String, act: Callable) -> void:
	var before := _gen_starts
	await act.call()
	await _ctx.wait(0.6)
	var asked := _discard_dialog() != null
	_check("C3b positive control: %s reaches the discard question once unlocked" % what, asked and _gen_starts == before,
		"asked=%s starts %d->%d" % [str(asked), before, _gen_starts])
	await _close_discard()
	await _wait_idle()


func _cmd_rows(idx: CommandIndex) -> Array:
	var out: Array = []
	for r in idx.all():
		var row: Dictionary = r
		if (String(row.get("kind", "")) == "menu" and int(row.get("_id", -1)) == 710):
			out.append(row)
	return out


# ---- the run -----------------------------------------------------------------------------------------------------------

func run(ctx) -> void:
	_ctx = ctx
	_app = ctx.get_scene_root()
	_vp = _app.get_viewport()
	_shots = OS.get_environment("JR_SHOTS")
	_form = "phone" if DccTheme.is_phone() else ("tablet" if DccTheme.is_tablet() else "desktop")
	_form += OS.get_environment("JR_TAG")
	_touch = DccTheme.is_touch()
	_bridge = _app.bridge
	_ww = _app._world_workspace()
	_bridge.generation_started.connect(func(): _gen_starts += 1)
	_log("form %s canvas %s touch=%s" % [_form, str(_vp.get_visible_rect().size), str(_touch)])

	# past the welcome card / worlds list
	if DccTheme.is_phone():
		var nw := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "+ NEW WORLD")
		if not nw.is_empty():
			await _tap(_centre(nw))
			var cancel := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "CANCEL", 10.0)
			if not cancel.is_empty():
				await _tap(_centre(cancel))
	else:
		## C8 (2026-12-08): the start screen's "Continue without a world" is listed by `DriveCtx.dump_ui` and a real tap
		## at its `rect_of` centre dismisses it, on every form and at a UI scale (no emitted signal any more). Red at the
		## tablet's UI scale 1.5 while `dump_ui` judged "on screen" in canvas units against `rect_of`'s window px.
		var listed := false
		for _i in 3:   # a tap while the welcome screen is still settling can be lost; a person taps again
			var cont := await _wait_entry(func(e): return str(e["text"]).strip_edges() == "Continue without a world", 10.0)
			if cont.is_empty():
				break
			listed = true
			await _tap(_centre(cont))
			await _ctx.wait(1.5)
		var still := false
		for b in _app.get_tree().root.find_children("*", "BaseButton", true, false):
			if (b as BaseButton).is_visible_in_tree() and str(b.get("text")).strip_edges() == "Continue without a world":
				still = true
		_check("C8 the start screen's Continue without a world is listed on screen by dump_ui", listed)
		_check("C8 a real tap on it dismisses the start screen", listed and not still, "listed=%s still_up=%s" % [str(listed), str(still)])
		if still:   # setup only, so the later checks still run: close it as its own button would
			for b in _app.get_tree().root.find_children("*", "BaseButton", true, false):
				if (b as BaseButton).is_visible_in_tree() and str(b.get("text")).strip_edges() == "Continue without a world":
					(b as BaseButton).pressed.emit()
					break
	await _ctx.wait(1.0)
	await _small_world(4242)
	_check("setup: a world exists", _bridge.has_world and _bridge.grid_size().x == 256, str(_bridge.grid_size()))

	# C0 positive control
	var gb := await _gen_btn()
	_check("C0 the dock's Generate button is on screen", gb != null and gb.is_visible_in_tree())
	if gb == null:
		return
	_check("C0 fresh world: not locked", not _bridge.generate_locked())
	_check("C0 fresh world: Generate enabled, no padlock, box hidden", not gb.disabled and gb.icon == null and not _ww._gen_lock_cb.visible,
		"disabled=%s icon=%s box=%s" % [str(gb.disabled), str(gb.icon), str(_ww._gen_lock_cb.visible)])
	await _shot("00_fresh_unlocked")
	var s0 := _gen_starts
	await _tap(DriveCtx.rect_of(gb).get_center())
	await _ctx.wait(0.5)
	_check("C0 positive control: a real click on the unlocked Generate starts a generation", _gen_starts == s0 + 1, "starts %d->%d" % [s0, _gen_starts])
	await _wait_idle()

	# C1 one stamp locks
	await _stamp(0.40)
	_app.new_world_dialog.seed_input.value = int(_bridge.world_gen.get_seed())
	await _frames(6)
	_check("C1 at the world's own seed the sculpting is kept, so nothing is locked", not _bridge.generate_locked() and not _ww._gen_btn.disabled)
	_other_seed()
	await _frames(6)
	_check("setup: a stamp is on the draft", _bridge.sculpt_stamp_count() == 1, str(_bridge.sculpt_stamp_count()))
	gb = await _gen_btn()
	var cb: CheckBox = _ww._gen_lock_cb
	_check("C1 one stamp: generate_locked()", _bridge.generate_locked())
	_check("C1 the button is disabled with the padlock and the lock tooltip",
		gb.disabled and gb.icon != null and gb.tooltip_text == EngineBridge.GENERATE_LOCK_TIP and gb.tooltip_text.begins_with("Generate is locked"),
		"disabled=%s icon=%s tip=%s" % [str(gb.disabled), str(gb.icon), gb.tooltip_text.left(40)])
	_check("C1 the unlock box is shown, unticked, >= 44 px tall", cb.visible and not cb.button_pressed and cb.size.y >= 44.0,
		"visible=%s pressed=%s h=%.1f" % [str(cb.visible), str(cb.button_pressed), cb.size.y])

	# C2 every route
	_check("C2 setup: the explanation note is hidden before a press", not _ww._gen_lock_note.visible)
	await _refused("a real %s on the dock's Generate" % ("tap" if _touch else "click"), func():
		await _tap(DriveCtx.rect_of(gb).get_center()))
	_check("C2 the press on the locked button shows the explanation", _ww._gen_lock_note.visible and _ww._gen_lock_note.is_visible_in_tree(),
		"note visible=%s" % str(_ww._gen_lock_note.visible))
	await _reveal(cb)
	await _shot("01_locked_explained")
	if DccTheme.is_phone():
		var row := await _phone_file_row()
		_check("C2 MENU > File lists Generate world with the lock's explanation under it", not row.is_empty() and not _entries(func(e): return str(e["text"]).begins_with("Generate is locked")).is_empty())
		if not row.is_empty():
			await _refused("MENU > File > Generate world tapped", func(): await _tap(_centre(row)))
		await _shot("02_menu_after")
		await _phone_back_to_dock()
	else:
		var mb := _generate_menu()
		_check("C2 setup: the bar menu holding Generate world exists", mb != null)
		if mb != null:
			await DriveCtx.click(_ctx, DriveCtx.rect_of(mb).get_center())
			await _frames(6)
			var p := mb.get_popup()
			var i := p.get_item_index(710)
			_check("C2 File > Generate world is disabled with the padlock and the lock tooltip while the menu is open",
				i >= 0 and p.is_item_disabled(i) and p.get_item_icon(i) != null and p.get_item_tooltip(i) == EngineBridge.GENERATE_LOCK_TIP,
				"i=%d" % i)
			await _shot("02_menu_locked")
			await _key(KEY_ESCAPE)
			p.hide()
			await _frames(4)
	if not DccTheme.is_phone():   # the phone has no menu bar and so no accelerator to press
		await _refused("Ctrl+R", func(): await _key(KEY_R, true))
	var idx := CommandIndex.new()
	idx.build(_app, _bridge, true)
	var rows := _cmd_rows(idx)
	_check("C2 the command index holds the Generate world row", not rows.is_empty(), str(rows.size()))
	_check("C2 ... and reports it unavailable", rows.all(func(r): return not bool(r.get("available", true))))
	for r in rows:
		await _refused("the command row run as a quick-bar pin (%s)" % String(r.get("group", "")), func(): idx.run_row(r))
	await _refused("the tool-options _run_pipeline", func(): _app._run_pipeline())
	await _refused("a live dial regenerate (_regenerate_live)", func(): _ww._regenerate_live())
	var llm = _app.assistant_window
	_check("C2 setup: the assistant window exists", llm != null)
	if llm != null:
		var info := {"valid": [{"key": "tect.plates", "regen": "generate"}]}
		_check("C2 the assistant card does not offer Apply and regenerate", llm._apply_button_text(info) != "Apply and regenerate", llm._apply_button_text(info))
		await _refused("the assistant's regenerate after Apply", func(): llm._regenerate_after_apply("generate"))
		## The status slot's own text: at a narrow window the shell omits status cells (`_apply_status_omission`), so the
		## words are read where they were written, not from what fits on screen.
		var hl: Label = _app._status_labels.get("hint")
		var hint: String = hl.text if hl != null else ""
		_check("C2 the assistant says the settings were applied and Generate is locked", hint.begins_with("Settings applied. Generate is locked"), hint.left(60))

	# C3 unlock by a real click on the box
	await _reveal(cb)
	await _tap(DriveCtx.rect_of(cb).get_center())
	await _frames(6)
	_check("C3 a real click on the box unlocks", not _bridge.generate_locked() and cb.button_pressed and not gb.disabled and gb.icon == null,
		"locked=%s box=%s disabled=%s" % [str(_bridge.generate_locked()), str(cb.button_pressed), str(gb.disabled)])
	await _shot("03_unlocked")
	var s3 := _gen_starts
	await _reveal(gb)
	await _tap(DriveCtx.rect_of(gb).get_center())
	await _ctx.wait(0.8)
	var dq := _discard_dialog()
	_check("C3 unlocked Generate asks the discard question first and does not generate yet", dq != null and _gen_starts == s3, "asked=%s starts %d->%d" % [str(dq != null), s3, _gen_starts])
	await _shot("04_discard_question")
	_check("C7 one press asks the question once (one card, not a stack)", _discard_count() == 1, "cards=%d" % _discard_count())
	if dq != null:
		var answers := _check_discard_layout(dq)
		if answers.has("Cancel"):
			var stamps_before: int = _bridge.sculpt_stamp_count()
			var s7 := _gen_starts
			await _tap(DriveCtx.rect_of(answers["Cancel"]).get_center())
			await _ctx.wait(0.6)
			_check("C7 a real tap on Cancel closes the question and leaves the world (no generation, the stamp kept)",
				_discard_dialog() == null and _gen_starts == s7 and not _bridge.generating and _bridge.sculpt_stamp_count() == stamps_before,
				"open=%s starts %d->%d stamps %d->%d" % [str(_discard_dialog() != null), s7, _gen_starts, stamps_before, _bridge.sculpt_stamp_count()])
	await _close_discard()
	# C3b positive controls: each route that refused above reaches the discard question (or, for the tool-options
	# route, which never asked, a generation) once unlocked, so none of the C2 refusals was vacuous.
	if DccTheme.is_phone():
		var row2 := await _phone_file_row()
		if not row2.is_empty():
			await _asks("MENU > File > Generate world", func(): await _tap(_centre(row2)))
		await _phone_back_to_dock()
	else:
		var mb2 := _generate_menu()
		var p2 := mb2.get_popup()
		_check("C3b File > Generate world is enabled again, no padlock", not p2.is_item_disabled(p2.get_item_index(710)) and p2.get_item_icon(p2.get_item_index(710)) == null)
	if not DccTheme.is_phone():
		await _asks("Ctrl+R", func(): await _key(KEY_R, true))
	var idx2 := CommandIndex.new()
	idx2.build(_app, _bridge, true)
	var rows2 := _cmd_rows(idx2)
	_check("C3b the command row is available again", not rows2.is_empty() and rows2.all(func(r): return bool(r.get("available", false))))
	if not rows2.is_empty():
		await _asks("the command row as a pin", func(): idx2.run_row(rows2[0]))
	await _asks("a live dial regenerate", func(): _ww._regenerate_live())
	if llm != null:
		await _asks("the assistant's regenerate after Apply", func(): llm._regenerate_after_apply("generate"))
	# C4 a new stamp locks again
	await _stamp(0.55)
	_check("C4 a new stamp locks again and unticks the box", _bridge.generate_locked() and gb.disabled and not cb.button_pressed and gb.icon != null)

	# re-unlock by a real tap for the last positive control (a generate clears the state, so it runs after C4)
	await _reveal(cb)
	await _tap(DriveCtx.rect_of(cb).get_center())
	await _frames(6)
	_check("C4b the box unlocks again", not _bridge.generate_locked())
	var s3b := _gen_starts
	await _run_and_answer()
	_check("C3b positive control: the tool-options _run_pipeline asks and generates once unlocked", _gen_starts == s3b + 1, "starts %d->%d" % [s3b, _gen_starts])
	await _wait_idle()
	_check("C3b a generate clears the lock state (the world holds no sculpting now)", not _bridge.generate_locked() and not _ww._gen_lock_cb.visible)

	# C7 the discard question's destructive answer, by a real tap: stamp, unlock by the box, Generate, then
	# "Generate without my work" regenerates (one generation, the stamp gone).
	await _stamp(0.35)
	gb = await _gen_btn()
	await _reveal(cb)
	await _tap(DriveCtx.rect_of(cb).get_center())
	await _frames(6)
	await _reveal(gb)
	var s7b := _gen_starts
	await _tap(DriveCtx.rect_of(gb).get_center())
	await _ctx.wait(0.8)
	var dq2 := _discard_dialog()
	_check("C7 setup: the unlocked Generate asks the discard question again", dq2 != null and _gen_starts == s7b)
	var ok_btn: Button = _button_in(dq2, "Generate without my work") if dq2 != null else null
	if ok_btn != null:
		await _tap(DriveCtx.rect_of(ok_btn).get_center())
		await _ctx.wait(0.5)
		_check("C7 a real tap on \"Generate without my work\" closes the question and regenerates",
			_discard_dialog() == null and _gen_starts == s7b + 1, "open=%s starts %d->%d" % [str(_discard_dialog() != null), s7b, _gen_starts])
		await _wait_idle()
		_check("C7 ... and the regenerated world holds no stamp", _bridge.sculpt_stamp_count() == 0, str(_bridge.sculpt_stamp_count()))
	else:
		_check("C7 the \"Generate without my work\" answer exists", false)
	await _close_discard()

	# C5 commit keeps it locked
	await _stamp(0.45)
	_bridge.sculpt_commit("jr_probe")
	await _frames(6)
	_check("C5 a committed sculpt (empty draft) stays locked", _bridge.sculpt_stamp_count() == 0 and _bridge.generate_locked() and gb.disabled,
		"stamps=%d" % _bridge.sculpt_stamp_count())

	# C6 save with a draft, fresh world, reopen
	await _stamp(0.30)
	var path := OS.get_user_data_dir().path_join("jr_sculpted.ctl")
	var done := [false]
	_app._write_project(path, func(): done[0] = true)
	var end := Time.get_ticks_msec() + 60000
	while not done[0] and Time.get_ticks_msec() < end:
		await _ctx.wait(0.3)
	await _wait_idle()
	_check("setup: the sculpted world is saved", FileAccess.file_exists(path), path)
	await _small_world(777)
	_check("C6 a different, fresh world is not locked", not _bridge.generate_locked())
	var opened: bool = await _app._load_project(path)
	await _wait_idle()
	_other_seed()
	gb = await _gen_btn()
	_check("C6 the saved world reopened with its draft", opened and _bridge.sculpt_stamp_count() > 0, "opened=%s stamps=%d" % [str(opened), _bridge.sculpt_stamp_count()])
	_check("C6 ... and Generate is locked again", _bridge.generate_locked() and gb.disabled and gb.icon != null and not _ww._gen_lock_cb.button_pressed)
	await _shot("05_reopened_locked")

	# C10 (Ruling JT item 2, 2026-12-08) the save's committed-sculpt marker. Red before it: a committed sculpt reopened
	# with an empty draft and nothing the shell could read, so the world came back unlocked.
	_bridge.sculpt_commit("jt_probe")
	await _frames(6)
	var p_commit := OS.get_user_data_dir().path_join("jt_committed.ctl")
	await _save(p_commit)
	_check("C10 setup: the committed world is saved with the marker and no draft stamp",
		_bridge.sculpt_stamp_count() == 0 and _sculpt_doc(p_commit).contains("\"committed\":true"), _sculpt_doc(p_commit).right(60))
	await _small_world(778)
	var p_plain := OS.get_user_data_dir().path_join("jt_plain.ctl")
	await _save(p_plain)
	_check("C10 setup: an unsculpted world's save has a sculpt document without the key (the pre-ruling format)",
		_sculpt_doc(p_plain) != "" and not _sculpt_doc(p_plain).contains("committed"), _sculpt_doc(p_plain).right(60))
	gb = await _reopen(p_commit)
	_check("C10a a committed sculpt reopens locked (empty draft, marker read)", _bridge.sculpt_stamp_count() == 0 and _bridge.sculpt_committed()
		and _bridge.generate_locked() and gb.disabled and gb.icon != null, "stamps=%d committed=%s" % [_bridge.sculpt_stamp_count(), str(_bridge.sculpt_committed())])
	await _shot("06_committed_reopened_locked")
	gb = await _reopen(p_plain)
	_check("C10b a save without the key reopens unlocked", not _bridge.sculpt_committed() and not _bridge.generate_locked() and not gb.disabled)
	gb = await _reopen(p_commit)
	cb = _ww._gen_lock_cb
	await _reveal(cb)
	await _tap(DriveCtx.rect_of(cb).get_center())
	await _frames(6)
	_check("C10c setup: the reopened committed world unlocks by a real tap on the box", not _bridge.generate_locked())
	var s9 := _gen_starts
	await _run_and_answer()
	await _wait_idle()
	_check("C10c setup: Generate ran", _gen_starts == s9 + 1, "starts %d->%d" % [s9, _gen_starts])
	var p_regen := OS.get_user_data_dir().path_join("jt_regen.ctl")
	await _save(p_regen)
	_check("C10c the regenerated world's save carries no marker", _sculpt_doc(p_regen) != "" and not _sculpt_doc(p_regen).contains("committed"))
	await _small_world(779)
	gb = await _reopen(p_regen)
	_check("C10c ... and reopens unlocked", not _bridge.sculpt_committed() and not _bridge.generate_locked() and not gb.disabled)
	await _shot("07_regenerated_reopened_unlocked")
	_log("jr lock drive (%s): %d checks, %d failure(s)" % [_form, _checks, _fails])


## The tool-options route, and the answer that runs it.
func _run_and_answer() -> void:
	_app._run_pipeline()
	await _ctx.wait(0.8)
	var d := _discard_dialog()
	var b: Button = _button_in(d, "Generate without my work") if d != null else null
	if b != null:
		b.pressed.emit()
	await _ctx.wait(0.5)


## Saves the open world to `path` through the shell's own writer (`DccApp._write_project`) and waits for it.
func _save(path: String) -> void:
	var done := [false]
	_app._write_project(path, func(): done[0] = true)
	var end := Time.get_ticks_msec() + 60000
	while not done[0] and Time.get_ticks_msec() < end:
		await _ctx.wait(0.3)
	await _wait_idle()


## Opens `path` through `DccApp._load_project` and returns the dock's Generate button, brought on screen.
func _reopen(path: String) -> Button:
	await _app._load_project(path)
	await _wait_idle()
	_other_seed()
	var b := await _gen_btn()
	await _frames(6)
	return b


## The archive's `drafts/sculpt.json` text, read back from the file on disk with Godot's own `ZIPReader`; `""` when
## the archive or the entry cannot be read (which the C10 checks treat as a failure, never as "no marker").
func _sculpt_doc(path: String) -> String:
	var z := ZIPReader.new()
	if z.open(path) != OK:
		return ""
	var b := z.read_file("drafts/sculpt.json")
	z.close()
	return b.get_string_from_utf8()
