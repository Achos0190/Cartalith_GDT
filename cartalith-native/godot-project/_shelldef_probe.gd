extends Node
## Proof for three small shell defects found 2026-12-01 (`OUTSTANDING_WORK.md`, the phone-bake pass `3d275425`), on all
## four forms, with real pointer input (a mouse press on the desktop; a `ScreenTouch` plus the emulated mouse on the
## tablet and phone, as the device delivers them; a drag or a wheel to scroll):
##
## 1. `world_workspace.gd::_on_bake_all`. After a FAILED bake the Finalize pill was rewritten with a hand-typed
##    mixed-case literal, so the phone lost the upper case `DccWidgets.phone_pill()` gave it once at fit time. The
##    probe makes a bake fail for a real reason (the atlas cache folder cannot be created: its parent is a FILE),
##    presses the pill, waits for the `Bake failed:` status (the positive control that the failure branch ran) and
##    asserts the caption literal of the form: `BAKE ALL LEVELS & FINALIZE` on the phone, `Bake ALL levels & finalize`
##    on the desktop and tablet. A caption seen DURING the bake (`Baking N tile(s)...`) is sampled every frame and
##    held to the same case rule when it is seen at all.
## 3. Same press as 1: the Finalize STATUS line after the failed bake reads `Bake failed: no atlas cache directory`
##    (`_on_bake_all` wrote it and `_refresh_finalize`, called after, replaced it with the atlas estimate).
## 2. `vault_window.gd::_build_snapshots`. The `Map snapshot` group closed on every `_rebuild`, so it folded away right
##    after Generate local was pressed and hid the result. The probe unfolds MORE and MAP SNAPSHOT with taps, presses
##    Generate local, asserts the PNG exists (the press did its work) and that the Regenerate local pill is STILL
##    on screen without another tap; then that a tap on the group's header still closes it (the toggle was not
##    broken), a second opens it, and a plain `_rebuild()` leaves it open.
## Every expected caption is a literal written by hand; nothing is read back from the constant it came from.
##
## Windowed, scratch APPDATA and `CARTALITH_CONFIG_PATH` (it writes an atlas root setting and a vault under `user://`):
##   godot --path . --resolution 1600x900 _shelldef_probe.tscn -- --form desktop --vp 1600x900
##   godot --path . --resolution 1280x800 _shelldef_probe.tscn -- --form tablet --vp 1280x800 --force-touch
##   godot --path . --resolution 393x852 _shelldef_probe.tscn -- --form phone --vp 393x852 --density 1.0 --force-touch
##   godot --path . --resolution 393x852 _shelldef_probe.tscn -- --form phone --vp 1080x2340 --density 2.8125 --force-touch
## Arguments read by this file: `--form`, `--vp WxH`, `--shots <dir>`. The shell reads `--density D` and `--force-touch`.
## Anything else aborts with exit 2. Result: `RESULT: PASS|FAIL (<n> failed, <m> checks)`; exit 0 pass, 1 fail, 2 bad
## argument or the shell booted as a different form than `--form` named.
## Mutants (python, exact literal, by hand): the failed-bake caption back to the mixed-case literal; `_snap_open`
## never set (`group(..., false)`); the snapshot header's `pressed` connection removed.

var _fails := 0
var _checks := 0
var _vp: SubViewport
var _app: Node
var _shots := ""
var _form_name := ""
var _touch := false
var _seen_captions: Array = []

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
	_vp.get_texture().get_image().save_png("%s/%s_%s.png" % [_shots, _form_name, tag])

## The drawn caption of a `DccWidgets.action()` button: upper case on the phone (`DccWidgets.phone_pill()`).
func _cap(t: String) -> String:
	return t.to_upper() if _form_name == "phone" else t

func _ready() -> void:
	DccWidgets.bake_offered = true  ## this probe covers the hidden bake controls (Ruling LC item 42)
	var args := OS.get_cmdline_user_args()
	var i := 0
	while i < args.size():
		var a := String(args[i])
		if a == "--force-touch":
			i += 1
		elif a in ["--vp", "--density", "--shots", "--form"]:
			i += 2
		else:
			print("ABORT: unknown argument ", a)
			get_tree().quit(2)
			return
	var parts := _arg("--vp", "").split("x")
	_form_name = _arg("--form", "")
	if parts.size() != 2 or not (_form_name in ["desktop", "tablet", "phone"]):
		print("ABORT: needs --vp WxH and --form desktop|tablet|phone")
		get_tree().quit(2)
		return
	_shots = _arg("--shots", "")
	_touch = _form_name != "desktop"
	var code := await _run(int(parts[0]), int(parts[1]))
	if code == 2:
		get_tree().quit(2)
		return
	print("RESULT: %s (%d failed, %d checks)" % ["PASS" if _fails == 0 else "FAIL", _fails, _checks])
	get_tree().quit(0 if _fails == 0 else 1)

# ---- pointer helpers ------------------------------------------------------------------------------------------

func _mouse(p: Vector2, pressed: bool) -> void:
	var m := InputEventMouseButton.new()
	if _touch:
		m.device = InputEvent.DEVICE_ID_EMULATION  ## the twin of a finger (4.8 controls skip it by this stamp)
	m.button_index = MOUSE_BUTTON_LEFT
	m.pressed = pressed
	m.position = p
	m.global_position = p
	if pressed:
		m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)

func _touch_ev(p: Vector2, pressed: bool) -> void:
	## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
	_mouse(p, pressed)
	if _touch:
		var t := InputEventScreenTouch.new()
		t.index = 0
		t.pressed = pressed
		t.position = p
		_vp.push_input(t)
	await _frames(3)

func _drag_to(p: Vector2, from: Vector2) -> void:
	## A finger, as the engine delivers it: the stamped twin first, then the touch (`MISTAKES.md`, "Send a finger from a probe through `push_input`").
	var m := InputEventMouseMotion.new()
	if _touch:
		m.device = InputEvent.DEVICE_ID_EMULATION
	m.position = p
	m.global_position = p
	m.relative = p - from
	m.button_mask = MOUSE_BUTTON_MASK_LEFT
	_vp.push_input(m)
	if _touch:
		var d := InputEventScreenDrag.new()
		d.index = 0
		d.position = p
		d.relative = p - from
		_vp.push_input(d)
	await _frames(2)

func _tap(p: Vector2) -> void:
	## Hover first: a desktop button only takes a press it has seen the pointer arrive over.
	var mv := InputEventMouseMotion.new()
	mv.position = p
	mv.global_position = p
	_vp.push_input(mv)
	await _frames(2)
	await _touch_ev(p, true)
	await _touch_ev(p, false)

## A finger drag from `a` to `b` in four steps, then lift: what scrolls a `ScrollContainer` on the touch forms.
func _swipe(a: Vector2, b: Vector2) -> void:
	await _touch_ev(a, true)
	var cur := a
	for s in 4:
		var nxt := a.lerp(b, float(s + 1) / 4.0)
		await _drag_to(nxt, cur)
		cur = nxt
	await _touch_ev(b, false)
	await _settle()

## One wheel notch at `p` (`down` scrolls the content up): what scrolls a `ScrollContainer` on the desktop.
func _wheel(p: Vector2, down: bool) -> void:
	var w := InputEventMouseButton.new()
	w.button_index = MOUSE_BUTTON_WHEEL_DOWN if down else MOUSE_BUTTON_WHEEL_UP
	w.position = p
	w.global_position = p
	w.pressed = true
	_vp.push_input(w)
	var u := w.duplicate() as InputEventMouseButton
	u.pressed = false
	_vp.push_input(u)
	await _frames(2)

## A control's rect in click space. `get_global_rect()` is in the control's OWN window; the vault window is an embedded
## `Window` with an offset and a content scale, so `get_screen_transform()` folds both in.
func _rect(c: Control) -> Rect2:
	return c.get_screen_transform() * Rect2(Vector2.ZERO, c.size)

# ---- finders --------------------------------------------------------------------------------------------------

func _find_button(n: Node, text: String) -> Button:
	if n is Button and (n as Button).text == text:
		return n as Button
	for c in n.get_children(true):
		var r := _find_button(c, text)
		if r != null:
			return r
	return null

func _find_button_ending(n: Node, tail: String) -> Button:
	if n is Button and (n as Button).text.ends_with(tail):
		return n as Button
	for c in n.get_children(true):
		var r := _find_button_ending(c, tail)
		if r != null:
			return r
	return null

func _scroller_of(c: Control) -> ScrollContainer:
	var n: Node = c.get_parent()
	while n != null and not (n is ScrollContainer):
		n = n.get_parent()
	return n as ScrollContainer

func _on_screen(b: Button, sc: ScrollContainer) -> bool:
	return b.is_visible_in_tree() and _rect(sc).encloses(_rect(b))

## Scrolls the button's scroller (a finger on the touch forms, the wheel on the desktop) until `b` is whole on screen.
## Returns the gestures used, or -1 if it never arrived inside 40 (unreachable).
func _reach(b: Button) -> int:
	var sc := _scroller_of(b)
	if sc == null:
		return 0 if b.is_visible_in_tree() else -1
	for n in 41:
		if _on_screen(b, sc):
			return n
		if n == 40:
			break
		var r := _rect(sc)
		var top := maxf(r.position.y, 0.0) + 16.0
		var bot := r.end.y - 16.0
		if _form_name == "phone":
			## The bottom tab bar draws over the foot of a tall sheet; a drag begun on it scrolls nothing.
			var tab := (_app._phone_tab_cells.get("domain", {}) as Dictionary).get("button") as Button
			bot = minf(bot, _rect(tab).position.y - 16.0)
		var x := r.position.x + r.size.x * 0.5
		var gap := _rect(b).get_center().y - (top + bot) * 0.5
		var below := gap > 0.0
		if _touch:
			## The fling carries a release about 6 times the finger's travel (measured in `_phonebake_probe.gd`).
			var span := clampf(absf(gap) / 6.0, 40.0, (bot - top) * 0.5)
			var a := Vector2(x, bot - 8.0 if below else top + 8.0)
			await _swipe(a, a + Vector2(0.0, -span if below else span))
		else:
			await _wheel(Vector2(x, (top + bot) * 0.5), below)
	return -1

# ---- the run --------------------------------------------------------------------------------------------------

func _run(vw: int, vh: int) -> int:
	DisplayServer.window_set_size(Vector2i(mini(vw, 1600), mini(vh, 1000)))
	## Godot drag-scrolls a `ScrollContainer` only where `DisplayServer.is_touchscreen_available()` holds; this flag
	## makes it hold (the finding of `_phonescroll_probe.gd`).
	Input.emulate_touch_from_mouse = _touch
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
	var is_phone := DccTheme.is_phone()
	var is_tablet := DccTheme.is_tablet()
	var form_ok := (_form_name == "phone" and is_phone) or (_form_name == "tablet" and is_tablet and not is_phone) \
		or (_form_name == "desktop" and not is_phone and not is_tablet)
	_ok(form_ok, "boots as the %s form (phone=%s tablet=%s)" % [_form_name, is_phone, is_tablet])
	if not form_ok:
		return 2
	_app._run_pipeline()
	var waited := 0
	while _app.bridge.generating and waited < 3600:
		await get_tree().process_frame
		waited += 1
	await _frames(8)
	_ok(_app.bridge.has_world, "a world generated (%d frames)" % waited)
	if not _app.bridge.has_world:
		return 1
	await _bake_defect()
	await _vault_defect()
	return 0

## Samples the Finalize pill's caption once a frame while a bake runs, so a caption shown only DURING the bake is seen.
func _sample_caption(b: Button, stop: Array) -> void:
	while not stop[0]:
		if not _seen_captions.has(b.text):
			_seen_captions.append(b.text)
		await get_tree().process_frame

func _bake_defect() -> void:
	_app.select_domain("world")
	await _settle()
	if _form_name == "phone" and _app._phone_detent == "peek":
		var cell := (_app._phone_tab_cells.get("domain", {}) as Dictionary).get("button") as Button
		await _tap(_rect(cell).get_center())
		await _settle()
	var bake := _find_button(_app, _cap("Bake ALL levels & finalize"))
	_ok(bake != null, "1. the Finalize pill is drawn as '%s'" % _cap("Bake ALL levels & finalize"))
	if bake == null:
		return
	## A failure for a real reason: the atlas cache folder's parent is a FILE, so `atlas_set_root` cannot create it
	## and `EngineBridge.bake_all` answers {ok: false, error: "no atlas cache directory"}. Restored at the end.
	var old_root := DccSettings.storage_root("atlas_cache")
	var blocker := ProjectSettings.globalize_path("user://sd_blocker.txt")
	var bf := FileAccess.open(blocker, FileAccess.WRITE)
	bf.store_string("a file where a folder is needed")
	bf.close()
	DccSettings.set_storage_root("atlas_cache", blocker + "/atlas")
	_app.bridge._atlas_root_set = false
	(_app._workspace_panels.get("world") as Node).call("_refresh_finalize")
	_ok(not _app.bridge.is_finalized(), "1. control: the world is not finalized before the press")
	var drags := await _reach(bake)
	_ok(drags >= 0, "1. the pill is scrolled whole onto the screen (%d gestures)" % drags)
	if drags >= 0 and not bake.disabled:
		var stop := [false]
		_seen_captions.clear()
		_sample_caption(bake, stop)
		await _tap(_rect(bake).get_center())
		var ws = _app._workspace_panels.get("world")
		## The end of the bake is read from the pill: it was seen reading "Baking N tiles" and has stopped doing so.
		var w := 0
		while w < 900 and not (_seen_captions.size() >= 2 and String(bake.text).findn("baking") != 0):
			await get_tree().process_frame
			w += 1
		stop[0] = true
		await _settle()
		_shot("bake_failed")
		_ok(_seen_captions.size() >= 2 and String(_seen_captions[1]).findn("baking") == 0,
			"1. control: the bake started (the pill showed '%s') and ended (%d frames)" % [_seen_captions[1] if _seen_captions.size() > 1 else "", w])
		_ok(not _app.bridge.atlas_ready(),
			"1. control: it failed for the real reason, the atlas folder cannot be created")
		_ok(not String(ws._bake_status.text).begins_with("Baked "), "1. control: no success line ('%s')" % ws._bake_status.text)
		_ok(not _app.bridge.is_finalized(), "1. and the world is still not finalized")
		## 3. The status line keeps the reason (`_refresh_finalize` used to overwrite it with the atlas estimate). The
		## literal is the error `EngineBridge.bake_all` answers for the unwritable cache folder this probe forces.
		_ok(String(ws._bake_status.text) == "Bake failed: no atlas cache directory",
			"3. after the failed bake the status line still says why: 'Bake failed: no atlas cache directory' (it reads '%s')" % ws._bake_status.text)
		_ok(bake.visible and not bake.disabled and String(ws._bake_status.text).findn("Baking LOD") < 0,
			"3. control: the estimate line is not what the status shows")
		_ok(bake.text == _cap("Bake ALL levels & finalize"),
			"1. after the failed bake the pill reads '%s' (it reads '%s')" % [_cap("Bake ALL levels & finalize"), bake.text])
		_ok(not bake.disabled, "1. and it is enabled again")
		print("     captions seen on the pill: ", _seen_captions)
		for cap in _seen_captions:
			if String(cap).findn("baking") == 0:
				_ok(String(cap) == (String(cap).to_upper() if _form_name == "phone" else String(cap)),
					"1. the in-progress caption '%s' keeps the form's case" % cap)
	DccSettings.set_storage_root("atlas_cache", old_root)
	_app.bridge._atlas_root_set = false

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

func _vault_defect() -> void:
	var vroot := ProjectSettings.globalize_path("user://sd_vault")
	DirAccess.make_dir_recursive_absolute(vroot + "/Locations")
	var nf := FileAccess.open(vroot + "/Locations/SdTown.md", FileAccess.WRITE)
	nf.store_string("# SdTown\n")
	nf.close()
	var conn: Dictionary = _app.bridge.vault_connect(vroot, "SdVault")
	_ok(bool(conn.get("ok", false)), "2. the scratch vault binds %s" % String(conn.get("error", "")))
	var setts: Array = _app.bridge.settlements()
	_ok(not setts.is_empty(), "2. settlements exist")
	if setts.is_empty():
		return
	var tid := int((setts[0] as Dictionary).get("tid", 0))
	_app.open_vault("settlement", tid, String((setts[0] as Dictionary).get("name", "")))
	await _settle()
	var vwin = _app.vault_window
	_ok(vwin != null, "2. the vault window opened")
	if vwin == null:
		return
	var gen_cap := _cap("Generate local")
	var gen := _find_button(vwin, gen_cap)
	_ok(gen != null, "2. the window holds the '%s' pill" % gen_cap)
	if gen == null:
		return
	_ok(not gen.is_visible_in_tree(), "2. control: the pill is folded away until MORE and MAP SNAPSHOT are opened")
	## Unfold with real taps: MORE, then the Map snapshot group's header.
	var more_hdr := vwin.find_child("VaultMoreHeader", true, false) as Button
	_ok(more_hdr != null and await _reach(more_hdr) >= 0, "2. the MORE header is reachable")
	await _tap(_rect(more_hdr).get_center())
	await _settle()
	var snap_hdr := _find_button_ending(vwin, "MAP SNAPSHOT")
	_ok(snap_hdr != null and await _reach(snap_hdr) >= 0, "2. the MAP SNAPSHOT header is reachable")
	await _tap(_rect(snap_hdr).get_center())
	await _settle()
	gen = _find_button(vwin, gen_cap)
	_ok(gen != null and gen.is_visible_in_tree(), "2. two taps unfold the group: the pill is on screen")
	if gen == null or await _reach(gen) < 0:
		return
	await _tap(_rect(gen).get_center())
	await _settle()
	var pngs := _pngs(vroot)
	_ok(pngs.size() == 1, "2. control: the press wrote the local snapshot PNG (%s)" % str(pngs))
	_shot("vault_after_generate")
	## THE DEFECT: the rebuild the press caused must leave the group open, so the new pill is there without a tap.
	var regen_cap := _cap("Regenerate local")
	var regen := _find_button(vwin, regen_cap)
	_ok(regen != null and regen.is_visible_in_tree(),
		"2. right after Generate local the group is still open: '%s' is on screen with no further tap" % regen_cap)
	_ok(_find_button(vwin, gen_cap) == null, "2. and the old '%s' pill is gone (the rebuild ran)" % gen_cap)
	## The toggle still works, both ways, and a plain rebuild keeps the state.
	snap_hdr = _find_button_ending(vwin, "MAP SNAPSHOT")
	if snap_hdr != null and await _reach(snap_hdr) >= 0:
		await _tap(_rect(snap_hdr).get_center())
		await _settle()
		regen = _find_button(vwin, regen_cap)
		_ok(regen != null and not regen.is_visible_in_tree(), "2. a tap on the header closes the group")
		await _tap(_rect(_find_button_ending(vwin, "MAP SNAPSHOT")).get_center())
		await _settle()
		regen = _find_button(vwin, regen_cap)
		_ok(regen != null and regen.is_visible_in_tree(), "2. a second tap opens it again")
	else:
		_ok(false, "2. the MAP SNAPSHOT header is reachable again")
	vwin._rebuild()
	await _settle()
	regen = _find_button(vwin, regen_cap)
	_ok(regen != null and regen.is_visible_in_tree(), "2. a plain _rebuild() leaves it open")
	_shot("vault_after_rebuild")
	if not _pngs(vroot).is_empty():
		DirAccess.remove_absolute(_pngs(vroot)[0])
