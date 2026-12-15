extends "res://tools/sixt_fix_drive.gd"
## **`lag_log.gd` names a second long gap after one input, and the steps inside a stall** (6T 2026-12-15, `OUTSTANDING_WORK.md`
## "Found on the 6T 2026-12-15" item 3: the planner's busy card drew 2.1 s after the tap and then no frame for 8.7 s, and only the
## first gap printed, because the input was then older than `max(INPUT_WINDOW_MS, gap)`).
## Real stalls in the real shell: a real tap through `Input.parse_input_event` (the sequence Android sends), then the main thread
## blocked with `OS.delay_msec` between frames, which is exactly what a long handler looks like to the log. Reads the log's own
## `lines`, an independent read of what it printed. Legs (each prints `ok` or `FAIL`):
##   A  one input then one 400 ms stall prints one line                                   (the positive control for B-E)
##   B  then a second 6.5 s stall, begun where the first ended, prints a second line      (the fix; old code skipped it)
##   C  thirty 300 ms stalls in a row after one input print at most 21 lines (the plain rule's 19 or 20 inside the 6 s window,
##      plus the one gap that straddles its edge): the chain rule cannot flood the log
##   D  a 400 ms gap with no recent input prints nothing                                  (idling is still not blamed)
##   E  a step over STEP_MIN_MS is named on the line and one under it is not, and the step list is empty again the next frame
## And the cost: `_process` run 2 000 times, reported as a METRIC (never a pass: a PC's microseconds are not a phone's).
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell phone_393 res://tools/lag_chain_drive.gd --dll DLL --out DIR
## --root C:/cw/<own scratch> --fresh`. Mutants that must turn it red: `lag_log_mutants.py`.

const LagLogT := preload("res://shell/lag_log.gd")


func _stall(ms: int) -> void:
	await app.get_tree().process_frame
	OS.delay_msec(ms)


func run(ctx) -> void:
	_ctx_ref = ctx
	app = ctx.get_scene_root()
	if not app.has_method("select_domain"):
		app = ctx.get_scene_root().find_child("App", true, false)
	await _past_welcome(ctx)
	var lag := LagLogT.new()
	lag.name = "LagLogProbe"
	app.add_child(lag)
	await ctx.wait(0.5)
	var spot := Vector2(ctx_root_size().x * 0.5, ctx_root_size().y * 0.3)   # the map, nothing a tap changes
	# --- A and B: one input, then a 400 ms stall, then a 6.5 s one ---
	lag.lines.clear()
	_send(_touch_event(spot, true))
	_send(_touch_event(spot, false))
	await _stall(400)
	## The next frame's `process_frame`, before any node's `_process`: lag_log has printed stall 1 (in the frame just ended) and the
	## coroutine blocks again at once, so stall 2 begins where stall 1 ended, as the planner's did on the 6T (the card frame, then 8.7 s).
	await app.get_tree().process_frame
	_check(ctx, "A: one input then one 400 ms stall prints one line", lag.lines.size() == 1, str(lag.lines))
	OS.delay_msec(6500)
	await app.get_tree().process_frame
	_check(ctx, "B: a second stall (6.5 s), begun where the first ended, prints a second line", lag.lines.size() == 2, str(lag.lines))
	# --- C: a flood ---
	await ctx.wait(0.5)
	lag.lines.clear()
	_send(_touch_event(spot, true))
	_send(_touch_event(spot, false))
	for i in 30:
		await _stall(300)
	await app.get_tree().process_frame
	_check(ctx, "C: thirty 300 ms stalls in a row after one input print at most 21 lines", lag.lines.size() >= 10 and lag.lines.size() <= 21, str(lag.lines.size()))
	# --- D: idling ---
	await ctx.wait(0.5)
	lag.lines.clear()
	lag._last_input_ms = Time.get_ticks_msec() - 20000   # the last input was long ago: the app is idling
	lag._prev_printed = false
	await _stall(400)
	await app.get_tree().process_frame
	_check(ctx, "D: a 400 ms gap with no recent input prints nothing", lag.lines.is_empty(), str(lag.lines))
	# --- E: steps ---
	await ctx.wait(0.5)
	lag.lines.clear()
	_send(_touch_event(spot, true))
	_send(_touch_event(spot, false))
	await app.get_tree().process_frame
	LagLogT.step_begin("outer")
	LagLogT.step_begin("slow_inner")
	OS.delay_msec(90)
	LagLogT.step_end()
	LagLogT.step_begin("quick_inner")
	OS.delay_msec(5)
	LagLogT.step_end()
	LagLogT.step_end()
	OS.delay_msec(300)
	await app.get_tree().process_frame
	var line := String(lag.lines[0]) if lag.lines.size() > 0 else ""
	_check(ctx, "E: a 90 ms step is named with its path", line.contains("outer/slow_inner 9") or line.contains("outer/slow_inner 1"), line)
	_check(ctx, "E: the outer step carries its children's time", line.contains("outer 9") or line.contains("outer 1"), line)
	_check(ctx, "E: a 5 ms step is not listed", not line.contains("quick_inner"), line)
	await ctx.wait(0.3)
	_check(ctx, "E: the step list is empty again after the frame", LagLogT._done_path.is_empty(), str(LagLogT._done_path))
	# --- cost, as a METRIC only ---
	var t0 := Time.get_ticks_usec()
	for i in 2000:
		lag._process(0.016)
	ctx.log("METRIC lag_log._process x2000: %d us in total on this PC (a measurement of this machine only, not a pass)" % (Time.get_ticks_usec() - t0))
	LagLogT.step_end()   # a step_end with nothing open is ignored
	lag.queue_free()
	ctx.log("checks %d, fails %d" % [_checks, _fails])
	if _fails > 0:
		ctx.error("FAIL %d of %d checks" % [_fails, _checks])


func _touch_event(at: Vector2, down: bool) -> InputEventScreenTouch:
	var t := InputEventScreenTouch.new()
	t.index = 0
	t.pressed = down
	t.position = at
	return t

## Delivers one event the way a real input reaches the shell: through the window (`Input.parse_input_event`, what Android's
## touch pipeline ends in) when the shell is in it, and `push_input` into the host `SubViewport` when `vp_drive.py` runs the
## shell in one (the window's events do not reach a node inside a viewport nothing forwards to, which is also why a first draft
## of this drive printed no lines at 1080 x 2340).
func _send(e: InputEvent) -> void:
	var vp := app.get_viewport()
	if vp == app.get_tree().root:
		Input.parse_input_event(e)
	else:
		vp.push_input(e)
