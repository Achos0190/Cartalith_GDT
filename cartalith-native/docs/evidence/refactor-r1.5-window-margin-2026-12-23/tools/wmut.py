"""Mutants of the window margin, each in its own copy `wm_mut`: `_window_frame_probe` on the desktop must turn red on a named line."""
import pathlib, subprocess, shutil, sys, os
N = pathlib.Path("C:/cw/wm_new/cartalith-native/godot-project/shell"); D = pathlib.Path("C:/cw/wm_mut/cartalith-native/godot-project/shell")
M = [("no_margin", "dcc_shell.gd", 'dlg.set_content_margin_all(DccTheme.role_px("grid_gap_y"))', "pass", "covers its frame"),
     ("frame_not_mixed", "dcc_shell.gd", "	DccTheme.solid_frame(dlg)\n", "", "covers its frame"),
     ("travel_full", "travel_library_window.gd", ', Control.PRESET_MODE_MINSIZE, int(get_theme_stylebox("panel").get_margin(SIDE_LEFT)))', ")", "TRAVEL LIBRARY]: nothing covers"),
     ("prompt_as_it_was", "dcc_widgets.gd", "		dlg.wrap_controls = true   # as `confirm()`", "		pass   # as `confirm()`", "[Name]: its content fits"),
     ("not_grown", "dcc_widgets.gd", "		dlg.size = want\n", "		pass\n", "its content fits"),
     ("slicer_other_palette", "asset_library_window.gd", '	card.border_color = DccTheme.c("line")\n', "", "SLICER]: nothing covers")]
for n, f, a, b, line in M:
    if len(sys.argv) > 1 and n not in sys.argv[1:]: continue
    shutil.copytree(N, D, dirs_exist_ok=True); s = (D / f).read_bytes().decode().replace("\r\n", "\n"); assert s.count(a) == 1, (n, s.count(a)); (D / f).write_bytes(s.replace(a, b).encode())
    subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/f8c_scr/wm.sh", "mut", "desktop", "m_" + n]); t = open(f"C:/cw/vm_scr/out/logs/cb-fframe_desktop_m_{n}.log", encoding="utf-8", errors="replace").read().splitlines()
    hit = [x for x in t if "FAIL " in x and line in x]; print(n, "KILLED" if hit else "SURVIVED", len(hit), (hit or t[:1])[0].strip()[:190], flush=True)
