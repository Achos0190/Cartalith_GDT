extends RefCounted
## Pad defect of 2026-12-12 (`cartalith-native/docs/evidence/device-pad-2026-12-12/README.md`, "Second pass", CQ-5):
## after a touch hold, a slide onto a ring dock chip (the Assistant chip) and a lift, the chip's action ran but the screen
## stopped repainting -- the ring and the card stayed drawn while later taps were handled unseen.
##
## What it does: in the REAL shell (it owns its window, so `OS.low_processor_usage_mode` is on, as on the device -- a probe
## hosted in a SubViewport never turns it on, `app.gd::_enable_idle_mode`), it generates a small world, enables the
## Assistant chip with a dead local URL (nothing is ever sent), then sends a finger through `Input.parse_input_event`
## (`InputEventScreenTouch`/`ScreenDrag`, so Godot itself emulates the mouse, as Android does): hold 0.8 s, slide onto
## the dock's Assistant chip, lift. It then counts frames DRAWN (`Engine.get_frames_drawn`) over the next second, and
## again after a later change (a camera zoom), and checks the ring closed and the panel opened.
## A healthy shell draws at least one frame after each change; the defect draws none.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop|tablet|phone
##   res://tools/ringdock_repaint_drive.gd --dll DLL --out DIR --fresh`.
## Never saves a world; the scratch APPDATA the launcher sets holds the LLM settings it writes. It must never point at
## the owner's APPDATA (the launcher's scratch root sets it) and never send a request (the URL is a dead local port).
## Desktop uses the right button's hold-aim-release; the phone has no cartwheel and only checks that.
## First run 2026-12-13 (`docs/evidence/ringdock-repaint-2026-12-13/`): the tablet passes (the Pad fault needs an
## Android-only factor), the desktop fails "the slide hovers the dock chip" (the card swallows the right-button drag,
## an `OUTSTANDING_WORK.md` row), and the evidence folder's `mutant_render_stop.py` turns the tablet red.
## Desktop fixed 2026-12-13 (`context_card.gd::_on_card_window_input` hands the right button's drag and release back while
## `MapOverlay.rmb_ring_active`): the desktop's "slide hovers the dock chip", "ring closed" and "Ask tab" checks are the
## fix's checks. The right button goes through `Input.parse_input_event` with the default device (0, a real mouse's id),
## so Godot routes it through the window and its embedded card exactly as a physical mouse's event would be routed.
## Mutants: `docs/evidence/rmb-card-handback-2026-12-13/mutants.py`.
var _fails := 0


func _check(ctx, what: String, cond: bool, detail: String = "") -> void:
	if not cond:
		_fails += 1
	ctx.log("%s  %s%s" % ["ok  " if cond else "FAIL", what, ("  -- " + detail) if detail != "" else ""])


func _find(ctx, t: String) -> Dictionary:
	var all := DriveCtx.dump_ui(ctx, t)
	return all[0] if all.size() > 0 else {}


## A finger event through the Input singleton, so the emulated mouse events are Godot's own (device -1), as on Android.
func _touch(at: Vector2, down: bool) -> void:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = at
	Input.parse_input_event(t)


func _drag(at: Vector2, prev: Vector2) -> void:
	var d := InputEventScreenDrag.new()
	d.index = 0
	d.position = at
	d.relative = at - prev
	Input.parse_input_event(d)


## The desktop form's gesture is the right button's hold-aim-release (CM-3), a real mouse (device 0), not a finger.
func _rmb(at: Vector2, down: bool) -> void:
	var e := InputEventMouseButton.new()
	e.button_index = MOUSE_BUTTON_RIGHT
	e.pressed = down
	e.position = at
	e.global_position = at
	e.button_mask = MOUSE_BUTTON_MASK_RIGHT if down else 0
	Input.parse_input_event(e)


func _rmb_move(at: Vector2, prev: Vector2) -> void:
	var m := InputEventMouseMotion.new()
	m.position = at
	m.global_position = at
	m.relative = at - prev
	m.button_mask = MOUSE_BUTTON_MASK_RIGHT
	Input.parse_input_event(m)


## Frames drawn during `secs` of wall time (the main loop keeps iterating in low-processor mode; only drawing stops).
func _drawn_over(ctx, secs: float) -> int:
	var f0 := Engine.get_frames_drawn()
	await ctx.wait(secs)
	return Engine.get_frames_drawn() - f0


func run(ctx) -> void:
	var app = ctx.get_scene_root()
	if not app.has_method("open_context_tab"):
		app = ctx.get_scene_root().find_child("App", true, false)
	ctx.log("form: phone=%s tablet=%s low_processor=%s" % [str(DccTheme.is_phone()), str(DccTheme.is_tablet()), str(OS.low_processor_usage_mode)])
	_check(ctx, "low-processor (idle) mode is on, as on the device", OS.low_processor_usage_mode)
	var cont := _find(ctx, "Continue without a world")
	var t_end := Time.get_ticks_msec() + 20000
	while cont.is_empty() and Time.get_ticks_msec() < t_end:
		await ctx.wait(0.25)
		cont = _find(ctx, "Continue without a world")
	if not cont.is_empty():
		var r: Array = cont["rect"]
		await DriveCtx.click(ctx, Vector2(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0))
	await ctx.wait(1.0)
	app.bridge.generate({"seed": 483920, "width_km": 800.0, "grid_w": 256, "grid_h": 164, "archetype": "", "villages": true, "sea_level": 0.45})
	var t0 := Time.get_ticks_msec()
	await ctx.wait(0.2)
	while bool(app.bridge.generating) and Time.get_ticks_msec() - t0 < 300000:
		await ctx.wait(0.25)
	await ctx.wait(2.0)
	DccSettings.set_llm_value("enabled", true)
	DccSettings.set_llm_value("local_allowed", true)
	DccSettings.set_llm_value("prose", true)
	DccSettings.set_llm_value("preset_id", "ollama")
	DccSettings.set_llm_value("base_url", "http://127.0.0.1:9/v1")
	DccSettings.set_llm_value("model", "mock-model")
	## The chip is LIVE only once the origin is consented (as on the Pad); otherwise the lift runs nothing.
	DccSettings.llm_add_consent("http://127.0.0.1:9")
	app.arm_tool("inspect")
	await ctx.wait(0.5)
	var ov: Control = app.viewport.overlay
	var mid: Vector2 = app.viewport.get_global_rect().get_center()
	var ring = DriveCtx._find_ring(ctx)
	## hold: a finger on the tablet and the phone, the right button on the desktop
	var mouse := not DccTheme.is_touch()
	if mouse:
		_rmb_move(mid, mid)
		await ctx.wait(0.1)
		_rmb(mid, true)
	else:
		_touch(mid, true)
	await ctx.wait(0.9)
	ring = DriveCtx._find_ring(ctx)
	if DccTheme.is_phone():
		## The phone's hold drops the sample pin and opens its own sheet (CM-5); it has no cartwheel and so no dock.
		_check(ctx, "the phone's hold opens no cartwheel (there is no dock gesture to test here)", ring == null or not ring.is_open())
		_touch(mid, false)
		ctx.log("RINGDOCK REPAINT %s (phone: not applicable)" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
		return
	_check(ctx, "the hold opened the ring", ring != null and ring.is_open())
	if ring == null or not ring.is_open():
		ctx.log("RINGDOCK REPAINT FAIL: no ring")
		return
	var st: Dictionary = ring.debug_state()
	var rs: Array = st.get("dock_rects", [])
	_check(ctx, "the dock holds the Assistant chip", rs.size() >= 1, "dock %s" % str(rs))
	if rs.is_empty():
		return
	var target: Vector2 = (rs[0] as Rect2).get_center()
	var prev := mid
	for k in range(1, 13):
		var p := mid.lerp(target, float(k) / 12.0)
		if mouse:
			_rmb_move(p, prev)
		else:
			_drag(p, prev)
		prev = p
		await ctx.wait(0.03)
	await ctx.wait(0.2)
	_check(ctx, "the slide hovers the dock chip", int(ring.debug_state().get("dock_hover", -1)) == 0, "caption '%s'" % String(ring.debug_state().get("caption", "")))
	await ctx.capture("01_before_lift")
	if mouse:
		_rmb(target, false)
	else:
		_touch(target, false)
	var after_lift := await _drawn_over(ctx, 1.0)
	_check(ctx, "the ring closed", not ring.is_open() and not ring.visible)
	var card = app.context_broker.card
	_check(ctx, "the lift ran the chip: the Ask tab is showing", String(app.right_dock_ctrl.current_tab()) == "ask", String(app.right_dock_ctrl.current_tab()))
	ctx.log("card visible=%s  focus=%s" % [str(card != null and card.visible), str(app.get_viewport().gui_get_focus_owner())])
	_check(ctx, "frames were drawn after the lift (the ring's hide reached the screen)", after_lift >= 1, "%d frame(s) in 1.0 s" % after_lift)
	await ctx.capture("02_after_lift")
	## a later change the user makes: the map zooms (what the Pad's unseen taps did)
	var z0: float = app.viewport.zoom()
	app.viewport.zoom_step(1.5)
	ctx.log("zoom %.2f -> %.2f" % [z0, float(app.viewport.zoom())])
	var after_zoom := await _drawn_over(ctx, 1.0)
	_check(ctx, "frames were drawn after a later change", after_zoom >= 1, "%d frame(s) in 1.0 s" % after_zoom)
	## positive control: a key event, which repainted the Pad
	var k := InputEventKey.new()
	k.keycode = KEY_SHIFT
	k.pressed = true
	Input.parse_input_event(k)
	var kk := k.duplicate() as InputEventKey
	kk.pressed = false
	Input.parse_input_event(kk)
	var after_key := await _drawn_over(ctx, 0.5)
	ctx.log("frames: after lift %d, after zoom %d, after a key %d" % [after_lift, after_zoom, after_key])
	await ctx.capture("03_after_key")
	ctx.log("RINGDOCK REPAINT %s" % ("FAIL: %d check(s)" % _fails if _fails > 0 else "PASS"))
