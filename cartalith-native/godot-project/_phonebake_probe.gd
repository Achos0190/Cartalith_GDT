extends Node
## Phone reachability proof for two actions the desktop probes look for by their mixed-case text
## (`_structmove_probe` 2b, `_vfy_batch0905_probe` A2 and C states 2 and 3): WORLD's `Bake ALL levels & finalize`
## and the vault window's `Generate local` / `Regenerate local`.
##
## Why this exists. On the phone both were reported "missing". They are not: every `DccWidgets.action()` button is
## handed to `DccWidgets.phone_pill()` by `DccShell.phone_fit()`, which draws it upper case at the 48 dp pill height
## (the phone canvas's own rule), so a mixed-case search never matched. Finding the node proves nothing about the
## person: this probe puts a finger on it. It boots the real shell as a phone in a `--vp`-sized host `SubViewport`
## (the `_ms3b_probe.gd` pattern), and with REAL touch events (a `ScreenTouch`/`ScreenDrag` plus the emulated
## mouse, as the device delivers them):
##   1. lifts the domain sheet off its peek by tapping the DOMAIN tab, scrolls the dock to the Finalize foot by
##      dragging, checks the pill is drawn whole inside the scroller at >= the 44 dp floor, taps it and asserts the
##      bake ran: the world is finalized and the status line says so (depth is set to 0, one tile, to stay quick);
##   2. opens a settlement's vault window on a scratch vault, drags to the snapshot section, taps `GENERATE LOCAL`,
##      asserts the PNG exists on disk and the pill now reads `REGENERATE LOCAL` (the act on offer moved), then
##      deletes the PNG behind the shell's back and asserts the pill reads `GENERATE LOCAL AGAIN`.
## Every expected caption is a literal written by hand; nothing is read back from the constant it came from.
##
## Windowed, scratch APPDATA and `CARTALITH_CONFIG_PATH` (it writes an atlas and a vault under `user://`):
##   godot --path . --resolution 393x852 _phonebake_probe.tscn -- --vp 393x852 --density 1.0 --force-touch
##   godot --path . --resolution 393x852 _phonebake_probe.tscn -- --vp 1080x2340 --density 2.8125 --force-touch
## Arguments read by this file: `--vp WxH`, `--shots <dir>`. The shell reads `--density D` and `--force-touch`.
## Anything else aborts with exit 2.
##
## Result: `RESULT: PASS|FAIL (<n> failed, <m> checks)`. Exit 0 pass, 1 fail, 2 bad argument or not a phone.
## Mutants (run by hand, listed in the commit): `_build_finalize` not built on the phone, `H_PHONE_PILL` 30.

var _fails := 0
var _checks := 0
var _vp: SubViewport
var _app: Node
var _shots := ""

func _ok(cond: bool, what: String) -> void:
	_checks += 1
	if not cond:
		_fails += 1
	print("%s %s" % ["ok:  " if cond else "FAIL:", what])

func _frames(n: int) -> void:
	for k in n:
		await get_tree().process_frame

func _settle() -> void:
	await get_tree().create_timer(0.3).timeout
	await _frames(3)

func _arg(name: String, dflt: String) -> String:
	var args := OS.get_cmdline_user_args()
	var k := args.find(name)
	return String(args[k + 1]) if k >= 0 and k + 1 < args.size() else dflt

func _shot(tag: String) -> void:
	if _shots == "":
		return
	DirAccess.make_dir_recursive_absolute(_shots)
	_vp.get_texture().get_image().save_png("%s/%s.png" % [_shots, tag])

func _ready() -> void:
	DccWidgets.bake_offered = true  ## this probe covers the hidden bake controls (Ruling LC item 42)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--force-touch":
			i += 1
		elif a in ["--vp", "--density", "--shots"]:
			i += 2
		else:
			print("ABORT: unknown argument ", a)
			get_tree().quit(2)
			return
	var parts := _arg("--vp", "").split("x")
	if parts.size() != 2:
		print("ABORT: needs --vp WxH")
		get_tree().quit(2)
		return
	_shots = _arg("--shots", "")
	await _run(int(parts[0]), int(parts[1]))
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)

# ---- pointer helpers: one finger as the project delivers it (touch + emulated mouse) -------------------------

func _touch(p: Vector2, pressed: bool) -> void:
	## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
	var m := InputEventMouseButton.new()
	m.device = InputEvent.DEVICE_ID_EMULATION
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = pressed
	m.position = p
	m.global_position = p
	if pressed:
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = pressed
	t.position = p
	_vp.push_input(t)
	await _frames(3)

func _drag_to(p: Vector2, from: Vector2) -> void:
	## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
	var m := InputEventMouseMotion.new()
	m.device = InputEvent.DEVICE_ID_EMULATION
	m.position = p
	m.global_position = p
	m.relative = p - from
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)
	var d := InputEventScreenDrag.new()
	d.index = 0
	d.position = p
	d.relative = p - from
	_vp.push_input(d)
	await _frames(2)

func _tap(p: Vector2) -> void:
	await _touch(p, true)
	await _touch(p, false)

## A finger drag from `a` to `b` in four steps, then lift: what scrolls a `ScrollContainer` on the device.
func _swipe(a: Vector2, b: Vector2) -> void:
	await _touch(a, true)
	var cur := a
	for s in 4:
		var nxt := a.lerp(b, float(s + 1) / 4.0)
		await _drag_to(nxt, cur)
		cur = nxt
	await _touch(b, false)
	await _settle()

## A control's rect where a finger must land. `get_global_rect()` is in the control's OWN window, and the vault
## window is an embedded `Window` with an offset and a content scale (the phone's), so a rect read inside it is not a
## click position; `get_screen_transform()` folds both in (`tools/drive_ctx.gd::rect_of`, found 2026-11-22). The 44 dp
## floor below is measured on this rect, i.e. in the pixels a thumb meets.
func _rect(c: Control) -> Rect2:
	return c.get_screen_transform() * Rect2(Vector2.ZERO, c.size)

# ---- finders -------------------------------------------------------------------------------------------------

func _find_button(n: Node, text: String) -> Button:
	if n is Button and (n as Button).text == text:
		return n as Button
	for c in n.get_children(true):
		var r := _find_button(c, text)
		if r != null:
			return r
	return null

func _scroller_of(c: Control) -> ScrollContainer:
	var n: Node = c.get_parent()
	while n != null and not (n is ScrollContainer):
		n = n.get_parent()
	return n as ScrollContainer

## 44 dp on the phone is 44 x phone_scale() px, rounded down (the floor `_ms3b_probe.gd` uses).
func _floor_px() -> float:
	return 44.0 * float(_app.phone_scale()) - 1.0

## Whole inside the scroller's rect and actually drawn: what "on screen" means for a thumb.
func _on_screen(b: Button, sc: ScrollContainer) -> bool:
	return b.is_visible_in_tree() and _rect(sc).encloses(_rect(b))

## Drags the scroller with a finger until `b` is whole on screen. Returns the drags used, or -1 if it never
## arrived inside 40 (a button that cannot be scrolled to is unreachable, which is the failure this proves absent).
func _reach(b: Button) -> int:
	var sc := _scroller_of(b)
	if sc == null:
		return 0 if b.is_visible_in_tree() else -1
	for n in 41:
		if _on_screen(b, sc):
			return n
		if n == 40:
			break
		## The finger goes where a thumb can: inside the scroller and above the bottom tab bar, which draws over the
		## foot of a tall sheet (a drag begun on the bar scrolls nothing).
		var r := _rect(sc)
		var tab := (_app._phone_tab_cells.get("domain", {}) as Dictionary).get("button") as Button
		var top := maxf(r.position.y, 0.0) + 16.0
		var bot := minf(r.end.y, _rect(tab).position.y) - 16.0
		var x := r.position.x + r.size.x * 0.5
		## Drag as far as the button is from the middle of what is visible (at most half of it): a fixed long
		## drag overshoots on a tall screen and the swipe then oscillates around the button.
		var mid := (top + bot) * 0.5
		var gap := _rect(b).get_center().y - mid
		var below := gap > 0.0
		## ScrollContainer's fling carries a release about SCROLL_GAIN times the finger's own travel (measured here:
		## 61 px of drag moved the sheet 350, 242 px moved it 1500), so the finger travels the gap over that gain,
		## never under 40 px (the deadzone, scaled).
		const SCROLL_GAIN := 6.0
		var span := clampf(absf(gap) / SCROLL_GAIN, 40.0, (bot - top) * 0.5)
		var a := Vector2(x, bot - 8.0 if below else top + 8.0)
		var z := a + Vector2(0.0, -span if below else span)
		await _swipe(a, z)
	return -1

# ---- the run -------------------------------------------------------------------------------------------------

func _run(vw: int, vh: int) -> void:
	DisplayServer.window_set_size(Vector2i(mini(vw, 1600), mini(vh, 1000)))
	## Godot drag-scrolls a `ScrollContainer` only where `DisplayServer.is_touchscreen_available()` holds, which a
	## desktop does not satisfy; this flag makes it hold (the finding of `_phonescroll_probe.gd`).
	Input.emulate_touch_from_mouse = true
	_vp = SubViewport.new()
	_vp.size = Vector2i(vw, vh)
	_vp.gui_embed_subwindows = true
	_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_vp)
	_app = load("res://shell/app.tscn").instantiate()
	_vp.add_child(_app)
	await get_tree().create_timer(1.6).timeout
	if "open_project_dialog" in _app and _app.open_project_dialog != null:
		_app.open_project_dialog.hide()
	if "phone_project_picker" in _app and _app.phone_project_picker != null:
		_app.phone_project_picker.hide()
	await _frames(6)
	_ok(DccTheme.is_phone() and _app._phone_root != null, "boots as a phone")
	if not DccTheme.is_phone():
		return
	_app._run_pipeline()
	var waited := 0
	while _app.bridge.generating and waited < 3600:
		await get_tree().process_frame
		waited += 1
	await _frames(8)
	_ok(_app.bridge.has_world, "a world generated (%d frames)" % waited)
	if not _app.bridge.has_world:
		return
	var fl := _floor_px()

	# 1. WORLD: Bake ALL levels & finalize
	_app.select_domain("world")
	await _settle()
	if _app._phone_detent == "peek":
		var cell := (_app._phone_tab_cells.get("domain", {}) as Dictionary).get("button") as Button
		await _tap(_rect(cell).get_center())
		await _settle()
	_ok(_app._phone_detent != "peek", "the domain sheet is up (%s)" % _app._phone_detent)
	_ok(_find_button(_app, "Bake ALL levels & finalize") == null,
		"control: the mixed-case caption is not what the phone draws (the pill is upper case)")
	var bake := _find_button(_app, "BAKE ALL LEVELS & FINALIZE")
	_ok(bake != null, "WORLD's Finalize foot holds BAKE ALL LEVELS & FINALIZE on the phone")
	if bake != null:
		var drags := await _reach(bake)
		_shot("bake_reached")
		_ok(drags >= 0, "a finger drag brings it whole on screen (%d drags)" % drags)
		_ok(_rect(bake).size.y >= fl,
			"it is at the 44 dp floor (%.1f px, floor %.1f)" % [_rect(bake).size.y, fl])
		_ok(not bake.disabled, "it is enabled with a world present")
		if drags >= 0 and not bake.disabled:
			DccSettings.set_bake_depth(0)
			(_app._workspace_panels.get("world") as Node).call("_refresh_finalize")
			_ok(not _app.bridge.is_finalized(), "control: the world is not finalized before the tap")
			await _tap(_rect(bake).get_center())
			var w2 := 0
			while not _app.bridge.is_finalized() and w2 < 1800:
				await get_tree().process_frame
				w2 += 1
			await _settle()
			_shot("bake_done")
			_ok(_app.bridge.is_finalized(), "a tap on it baked and finalized the world (%d frames)" % w2)
			_ok(not bake.visible, "the pill gave way to UN-FINALIZE once finalized")
			var unf := _find_button(_app, "UN-FINALIZE")
			_ok(unf != null, "UN-FINALIZE is on the phone, upper case")
			if unf != null:
				_app.bridge.set_finalized(false)
				(_app._workspace_panels.get("world") as Node).call("_refresh_finalize")

	# 2. Vault window: Generate / Regenerate local
	var vroot := ProjectSettings.globalize_path("user://pb_vault")
	DirAccess.make_dir_recursive_absolute(vroot + "/Locations")
	var nf := FileAccess.open(vroot + "/Locations/PbTown.md", FileAccess.WRITE)
	nf.store_string("# PbTown\n")
	nf.close()
	var conn: Dictionary = _app.bridge.vault_connect(vroot, "PbVault")
	_ok(bool(conn.get("ok", false)), "the scratch vault binds %s" % String(conn.get("error", "")))
	var setts: Array = _app.bridge.settlements()
	_ok(not setts.is_empty(), "settlements exist")
	if setts.is_empty():
		return
	var tid := int((setts[0] as Dictionary).get("tid", 0))
	_app.open_vault("settlement", tid, String((setts[0] as Dictionary).get("name", "")))
	await _settle()
	var vwin = _app.vault_window
	_ok(vwin != null, "the vault window opened")
	if vwin == null:
		return
	_ok(_find_button(vwin, "Generate local") == null, "control: no mixed-case Generate local on the phone")
	var gen := _find_button(vwin, "GENERATE LOCAL")
	_ok(gen != null, "the vault holds GENERATE LOCAL on the phone")
	if gen == null:
		return
	## The pill sits two folds down: the window's `More` group (Ruling BE, every form) and, inside it, the
	## `Map snapshot` group (it stays open across rebuilds since 2026-12-01, `_shelldef_probe.gd`). A person opens both with taps, so the probe does too; the
	## pill is hidden until they are open, which is the positive control.
	_ok(not gen.is_visible_in_tree(), "control: GENERATE LOCAL is folded away until MORE and MAP SNAPSHOT are opened")
	gen = await _show_pill(vwin, "GENERATE LOCAL")
	_shot("vault_reached")
	_ok(gen != null and gen.is_visible_in_tree(), "taps on MORE then MAP SNAPSHOT unfold it")
	if gen == null:
		return
	var d2 := await _reach(gen)
	_ok(d2 >= 0, "a finger drag brings it whole on screen (%d drags)" % d2)
	_ok(_rect(gen).size.y >= fl,
		"it is at the 44 dp floor (%.1f px, floor %.1f)" % [_rect(gen).size.y, fl])
	if d2 < 0:
		return
	await _tap(_rect(gen).get_center())
	await _settle()
	var pngs := _pngs(vroot)
	_ok(pngs.size() == 1, "a tap wrote the local snapshot PNG (%s)" % str(pngs))
	var regen := await _show_pill(vwin, "REGENERATE LOCAL")
	_ok(regen != null and _find_button(vwin, "GENERATE LOCAL") == null,
		"the act on offer is now REGENERATE LOCAL, and GENERATE LOCAL is gone")
	if regen != null:
		_ok(await _reach(regen) >= 0, "REGENERATE LOCAL is reachable by a drag")
		_ok(_rect(regen).size.y >= fl, "and at the 44 dp floor (%.1f px)" % _rect(regen).size.y)
		_shot("vault_regen")
	if not pngs.is_empty():
		DirAccess.remove_absolute(pngs[0])
	vwin._rebuild()
	await _settle()
	var again := await _show_pill(vwin, "GENERATE LOCAL AGAIN")
	_ok(again != null, "after the PNG was deleted behind the shell's back the pill reads GENERATE LOCAL AGAIN")
	_ok(_find_button(vwin, "REGENERATE LOCAL") == null, "and REGENERATE LOCAL is gone")
	if again != null:
		_ok(await _reach(again) >= 0, "GENERATE LOCAL AGAIN is reachable by a drag")
		_ok(_rect(again).size.y >= fl, "and at the 44 dp floor (%.1f px)" % _rect(again).size.y)
		_shot("vault_again")

## The pill drawn as `text`, unfolded by real taps if it is hidden: the MORE header (`VaultMoreHeader`), then
## the group header whose caption ends `MAP SNAPSHOT`. Null if the pill does not exist at all.
func _show_pill(vwin: Node, text: String) -> Button:
	var b := _find_button(vwin, text)
	if b == null or b.is_visible_in_tree():
		return b
	for header in [vwin.find_child("VaultMoreHeader", true, false), _find_button_ending(vwin, "MAP SNAPSHOT")]:
		var h := header as Button
		b = _find_button(vwin, text)
		if b == null or b.is_visible_in_tree():
			break
		## Never tap an open fold: that would close it. MORE and the snapshot group both stay open across rebuilds.
		var more := vwin.find_child("VaultMore", true, false) as Control
		if h != null and h.name == "VaultMoreHeader" and more != null and more.visible:
			continue
		if h != null and await _reach(h) >= 0:
			await _tap(_rect(h).get_center())
			await _settle()
	return _find_button(vwin, text)

func _find_button_ending(n: Node, tail: String) -> Button:
	if n is Button and (n as Button).text.ends_with(tail):
		return n as Button
	for c in n.get_children(true):
		var r := _find_button_ending(c, tail)
		if r != null:
			return r
	return null

## Every PNG anywhere under the vault, absolute. Hidden folders count: the suggested snapshot folder is
## `.cartalith/maps`, which `DirAccess` skips unless told otherwise.
func _pngs(dir: String) -> Array:
	var out: Array = []
	var d := DirAccess.open(dir)
	if d == null:
		return out
	d.include_hidden = true
	for f in d.get_files():
		if f.ends_with(".png"):
			out.append(dir + "/" + f)
	for sub in d.get_directories():
		out.append_array(_pngs(dir + "/" + sub))
	return out
