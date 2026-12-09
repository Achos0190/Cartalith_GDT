# Adds DIAG prints to the SCRATCH copy only (C:/cw/sculpt_root/godot-project), never the worktree.
import pathlib
p = pathlib.Path("C:/cw/sculpt_root/godot-project")
vh = p / "shell/viewport_host.gd"; t = vh.read_text(encoding="utf-8")
a = "func _touch_press(mb: InputEventMouseButton) -> bool:\n"
assert t.count(a) == 1
t = t.replace(a, a + "\tprint(\"DIAG press on_map=%s top=%s tk=%d tp=%d multi=%s pen=%s\" % [_on_map(mb.position), str(_topmost_pick(get_viewport(), mb.position)), _tool_kind, _tp, _multi_touch, _finger_navigates()])\n")
a = "func _touch_motion(mm: InputEventMouseMotion) -> bool:\n"
assert t.count(a) == 1
t = t.replace(a, a + "\tprint(\"DIAG hmotion tp=%d mask=%d pos=%s\" % [_tp, mm.button_mask, str(mm.position)])\n")
vh.write_text(t, encoding="utf-8")
mo = p / "map_overlay.gd"; t = mo.read_text(encoding="utf-8")
a = "func _gui_input(event: InputEvent) -> void:\n"
assert t.count(a) == 1
t = t.replace(a, a + "\tif event is InputEventMouse:\n\t\tprint(\"DIAG ov %s mask=%d dev=%d pin=%s ring=%s armed=%s rect=%s pos=%s\" % [event.get_class(), (event as InputEventMouse).button_mask, event.device, _pin_drag_active, _touch_ring_active, _touch_armed, str(_displayed_rect()), str((event as InputEventMouse).position)])\n")
mo.write_text(t, encoding="utf-8")
print("diag applied")
