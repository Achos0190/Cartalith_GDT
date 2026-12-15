extends RefCounted
## The launcher's own control: a drive that raises a GDScript runtime error and then reports a clean check count.
## A runtime error ends only the function it happens in; the caller carries on, so a drive whose helper died still prints
## "checks 1, fails 0" and looks green (seen in `pad_fix_drive.gd`, 2026-12-14, OUTSTANDING's "Probe health" item 3).
## `fennara_drive.py` must exit 1 on this drive on every form, and it is the check that the launcher's script-error rule
## (in `drive`) is live: with that rule removed this drive must read green, which is what made the rule.
## Run: `python -I cartalith-native/tools/fennara_drive.py GODOT --shell desktop res://tools/script_error_drive.gd --dll DLL --out DIR`.
## It never touches the world or the settings: it only waits for the shell and calls one broken helper.

var _checks := 0
var _fails := 0


## The deliberate error: a method call on a null value, the commonest runtime error a drive meets. It returns before its
## last line, so the caller gets null back and goes on.
func _broken_helper() -> int:
	var nothing: Node = null
	return nothing.get_child_count()


func run(ctx) -> void:
	await ctx.wait(1.0)
	_broken_helper()
	_checks += 1
	ctx.log("ok    the drive went on after the error (the case the launcher must catch)")
	ctx.log("checks %d, fails %d" % [_checks, _fails])
