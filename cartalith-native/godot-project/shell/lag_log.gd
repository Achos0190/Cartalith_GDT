extends Node
## **A device-log witness for "the screen answered late"** (Pad 3, 2026-12-14: the vault window's note select, new-note form and
## Create showed their result about 3.0 s after the tap, with `OplusHecate ... didn't commit buffer within 3000ms` beside each).
## Every stand-in run off the device (`tools/pad_lag_prof_drive.gd`, 200 and 1000 notes) finds the main thread free: the
## longest frame gap is 24-64 ms and the provider is asked the same 12 times per select at either size. So the 3 s is not
## measurable on a PC, and the next pass on the glass needs to say WHERE the time went. This says it, one line per stall:
##
##   `[cartalith-lag] frame gap 3010 ms, last input 3012 ms ago, storage 0 calls / 0 ms since the last frame`
##
## - a long GAP with storage ~0 ms means the main thread was blocked outside our code (the soft keyboard / the OS);
## - a long GAP with storage ms of the same size means the provider is the cost (then `available()`'s 12 probes are the fix);
## - NO line while the screen was still late means the frames were drawn on time and the OS composited them late.
##
## **A line can also name the steps** (2026-12-15, after the 6T's bottom-nav switches stalled about 2 s each with storage 0):
## `..., steps: tab story/sheet_body/mount_dock 1850 ms, ...` lists the named steps (`step_begin` / `step_end`, below) that ran
## since the last frame and took `STEP_MIN_MS` or more, longest first, so a phone run says which call the time went in. No
## step on a line with a long gap means the time was outside the named calls (layout, drawing or the OS). A second stall that
## starts where a printed one ended is printed too (`INPUT_WINDOW_MS`).
##
## Added by `app.gd` on Android, or where `CARTALITH_LAGLOG` is set (a probe). It draws nothing, never touches
## `OS.low_processor_usage_mode`, and prints only for a gap over `MIN_GAP_MS`, so an idle app logs nothing (low-processor
## mode draws no frames while nothing changes: those long gaps are skipped by requiring a recent input).
## Held without a `class_name` (like the vault helpers) so no import pass is needed; `app.gd` preloads it.
const Handler = preload("res://shell/vault_saf_handler.gd")

## A frame later than this after the previous one is a stall (a labelled judgement: well past two 60 Hz frames, well under
## the 3 000 ms the Pad showed).
const MIN_GAP_MS := 250
## An input this recent is what a gap is blamed on; an older one is just the app idling.
const INPUT_WINDOW_MS := 6000
## **A second stall after one input is still that input's** (6T 2026-12-15: the planner's busy card drew 2.1 s after the tap
## and then no frame for 8.7 s, and only the first gap printed). A gap that STARTS where a printed stall ended, and starts
## inside `INPUT_WINDOW_MS` of the input, is blamed on the input too. That cannot flood the log: a gap the plain rule does not
## already print must end past the window while beginning inside it, so it straddles the window's edge, and only one gap can.

## A named step (`step_begin` / `step_end`) shorter than this is not listed on the line (a labelled judgement: a 60 Hz frame
## is 16.7 ms, so a step under two of them is not what a 250 ms gap is made of).
const STEP_MIN_MS := 30
## The most steps one frame records, and the most one line names (a bound, so a loop that opens a step per item cannot grow it).
const MAX_STEPS := 96
const LINE_STEPS := 6

## **Named steps** (`step_begin` and `step_end` around a handler's sub-calls). A stall line says WHEN the main thread was busy;
## these say WHAT it was doing, so one phone run can settle a cause a PC cannot reproduce (the 2 s every bottom-nav switch took
## on the 6T, storage 0). Each is a pair around one call; they nest, and a step is listed as its path (`tab/select_domain`) with
## its own duration (children included). Off (one static bool read) until this node is in the tree, so the shell pays nothing
## where no log is kept. Must never change what the shell does, and never hold a step open across a frame.
static var enabled := false
static var _stack: PackedStringArray = PackedStringArray()
static var _t0: PackedInt64Array = PackedInt64Array()
static var _done_path: PackedStringArray = PackedStringArray()
static var _done_usec: PackedInt64Array = PackedInt64Array()

## Opens a step named `what`; pair it with `step_end()`.
static func step_begin(what: String) -> void:
	if not enabled or _done_path.size() >= MAX_STEPS:
		return
	_stack.append(what)
	_t0.append(Time.get_ticks_usec())


## Closes the innermost open step and records it. A call with no open step (a begin skipped while the log was off) is ignored.
static func step_end() -> void:
	if _stack.is_empty():
		return
	var dur := Time.get_ticks_usec() - _t0[_t0.size() - 1]
	_done_path.append("/".join(_stack))
	_done_usec.append(dur)
	_stack.remove_at(_stack.size() - 1)
	_t0.remove_at(_t0.size() - 1)


## The steps that took `STEP_MIN_MS` or more since the last frame, longest first, as `path N ms, ...`; "" when none.
static func _steps_text() -> String:
	var order: Array = []
	for i in _done_path.size():
		if _done_usec[i] >= STEP_MIN_MS * 1000:
			order.append(i)
	order.sort_custom(func(a: int, b: int) -> bool: return _done_usec[a] > _done_usec[b])
	var parts := PackedStringArray()
	for k in mini(order.size(), LINE_STEPS):
		parts.append("%s %d ms" % [_done_path[order[k]], _done_usec[order[k]] / 1000])
	return ", ".join(parts)


var _last_frame_ms := 0
var _last_input_ms := 0
var _calls0 := 0
var _usec0 := 0
## Whether the previous frame ended a printed stall (the chain, see above).
var _prev_printed := false
## Every line printed, for a probe to read (`PackedStringArray`), capped.
var lines: PackedStringArray = PackedStringArray()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_last_frame_ms = Time.get_ticks_msec()
	enabled = true


func _exit_tree() -> void:
	enabled = false


## `_input` sees every event before the GUI does, so the stamp is the arrival, not the handling.
func _input(event: InputEvent) -> void:
	if event is InputEventScreenTouch or event is InputEventMouseButton or event is InputEventKey:
		_last_input_ms = Time.get_ticks_msec()


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec()
	var prev_frame := _last_frame_ms
	var gap := now - prev_frame
	_last_frame_ms = now
	var calls: int = Handler.stat_calls
	var usec: int = Handler.stat_usec
	var printed := false
	if gap >= MIN_GAP_MS and _last_input_ms > 0:
		var blamed := now - _last_input_ms <= maxi(INPUT_WINDOW_MS, gap)
		## A second stall that starts where a printed one ended, inside the input's window (see `INPUT_WINDOW_MS`'s note above).
		if not blamed and _prev_printed and prev_frame - _last_input_ms <= INPUT_WINDOW_MS:
			blamed = true
		if blamed:
			var line := "[cartalith-lag] frame gap %d ms, last input %d ms ago, storage %d calls / %d ms since the last frame" % [
				gap, now - _last_input_ms, calls - _calls0, (usec - _usec0) / 1000]
			var steps := _steps_text()
			if steps != "":
				line += ", steps: " + steps
			print(line)
			if lines.size() < 200:
				lines.append(line)
			printed = true
	_prev_printed = printed
	_done_path.clear()
	_done_usec.clear()
	## A step still open here was begun without an end (an early `return`); never carry it into the next frame.
	_stack.clear()
	_t0.clear()
	_calls0 = calls
	_usec0 = usec
