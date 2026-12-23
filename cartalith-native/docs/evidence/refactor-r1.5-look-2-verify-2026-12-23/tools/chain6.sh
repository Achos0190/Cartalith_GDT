#!/bin/bash
cd C:/cw/lk2v; export PYTHONIOENCODING=utf-8
until [ -f out/chain5.done ]; do sleep 20; done
cp tools/draw_v.gd tools/draw_v.tscn projm/godot-project/
# L-M3: the redraw no longer waits for a held mouse button (viewport_host._on_drawing_params_changed)
python -I tools/mutw.py shell/viewport_host.gd "	while mine == _drawing_change and Input.is_mouse_button_pressed(MOUSE_BUTTON_LEFT):" "	while false:" vp draw_v.tscn lm3_drag 1500 --vp 1600x900 -- --expect desktop > out/lm3_drag.txt 2>&1
# L-M4: reset_params forgets to compare (engine_bridge.reset_params) -> never announces
python -I tools/mutw.py shell/engine_bridge.gd "	if _drawing_key() != drawn:
		drawing_params_changed.emit()

## Forwards to" "	if false:
		drawing_params_changed.emit()

## Forwards to" vp draw_v.tscn lm4_reset 1500 --vp 1600x900 -- --expect desktop > out/lm4_reset.txt 2>&1
echo chain6 done > out/chain6.done
