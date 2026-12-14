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

var _last_frame_ms := 0
var _last_input_ms := 0
var _calls0 := 0
var _usec0 := 0
## Every line printed, for a probe to read (`PackedStringArray`), capped.
var lines: PackedStringArray = PackedStringArray()


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	_last_frame_ms = Time.get_ticks_msec()


## `_input` sees every event before the GUI does, so the stamp is the arrival, not the handling.
func _input(event: InputEvent) -> void:
	if event is InputEventScreenTouch or event is InputEventMouseButton or event is InputEventKey:
		_last_input_ms = Time.get_ticks_msec()


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec()
	var gap := now - _last_frame_ms
	_last_frame_ms = now
	var calls: int = Handler.stat_calls
	var usec: int = Handler.stat_usec
	if gap >= MIN_GAP_MS and _last_input_ms > 0 and now - _last_input_ms <= maxi(INPUT_WINDOW_MS, gap):
		var line := "[cartalith-lag] frame gap %d ms, last input %d ms ago, storage %d calls / %d ms since the last frame" % [
			gap, now - _last_input_ms, calls - _calls0, (usec - _usec0) / 1000]
		print(line)
		if lines.size() < 200:
			lines.append(line)
	_calls0 = calls
	_usec0 = usec
