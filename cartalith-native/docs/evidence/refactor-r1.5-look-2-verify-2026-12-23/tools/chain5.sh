#!/bin/bash
cd C:/cw/lk2v; export PYTHONIOENCODING=utf-8
V=_window_margin_verify_probe.tscn
# W-M1: a window's least size forgets what its content needs (dcc_widgets._least_size)
python -I tools/mutw.py shell/dcc_widgets.gd "	return dlg.min_size.max(Vector2i((dlg.get_contents_minimum_size() * dlg.content_scale_factor).ceil()).min(room))" "	return dlg.min_size" res $V wm1_grip 1500 1600x900 -- --wleg grip > out/wm1_grip.txt 2>&1
# W-M2: back in the main window a popped-out window keeps its own scale (popout_host.prepare)
python -I tools/mutw.py shell/popout_host.gd "		if not is_equal_approx(dlg.content_scale_factor, 1.0):" "		if false:" res $V wm2_pops 1500 1600x900 -- --wleg pops --ui 1.25 > out/wm2_pops.txt 2>&1
echo chain5 done > out/chain5.done
