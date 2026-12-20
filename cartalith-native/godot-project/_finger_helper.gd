extends RefCounted
## One finger for a probe's `_mouse`-style helper, as the engine delivers it (`MISTAKES.md`, "Send a finger from a probe
## through `push_input` (a touch and its mouse twin)"). Godot 4.8's buttons and scrollers skip a mouse event stamped
## `device = InputEvent.DEVICE_ID_EMULATION` and act on the `InputEventScreenTouch` that goes with it, so a stamped twin
## pushed ALONE does nothing to a plain `Button` (measured 2026-12-20: 0 `button_down` for the twin alone, 1 for twin then
## touch) and a probe's leg silently stops early.
##
## Never push a bare device-0 mouse through this on a touch form to imitate a finger, and never push the touch first:
## the engine's order is the stamped twin, THEN the touch. A right or middle button has no touch, and an unstamped
## event is a real mouse, so both pass through unchanged.

## Pushes `ev` into `vp`; when `ev` is a stamped left-button twin, follows it with the touch it stands for (same
## position, same pressed state, finger 0).
static func push_twin(vp: Viewport, ev: InputEventMouseButton) -> void:
	vp.push_input(ev)
	if ev.device != InputEvent.DEVICE_ID_EMULATION or ev.button_index != MOUSE_BUTTON_LEFT:
		return
	var st := InputEventScreenTouch.new()
	st.index = 0
	st.pressed = ev.pressed
	st.position = ev.position
	vp.push_input(st)
