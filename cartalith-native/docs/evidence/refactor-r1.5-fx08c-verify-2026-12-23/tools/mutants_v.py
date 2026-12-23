"""The verifier's own mutants of FX-08c, against the builder's probe (`_regenflow_probe`, legs waiting,beside), headless: does ITS net hold them?
Each replaces one literal in the project copy C:/cw/f8c_mut and puts it back. usage: python -I mutants_v.py <out file> [name ...]"""
import os, re, subprocess, sys
R = "C:/cw/f8c_mut/cartalith-native/godot-project/"; D, A, S, C = "shell/right_dock.gd", "shell/app.gd", "shell/dcc_shell.gd", "shell/regenerate_cards.gd"
M = {   # name: file, literal, replacement, form
    "x_and_y_swapped": (C, 'return Vector2(float(d["x"]), float(d["y"])) if', 'return Vector2(float(d["y"]), float(d["x"])) if', "desktop"),
    "key_without_id": (C, 'return "%s %s" % [r["kind"], r.get("id", "")]', 'return String(r["kind"])', "desktop"),
    "never_nearer": (D, "	for i in 12:   # a guard", "	for i in 1:   # a guard", "desktop"),
    "no_pan": (D, "		vp.move_view_to(at.x, at.y, free.get_center())\n", "", "desktop"),
    "pin_not_taken": (D, "			app._right_pin.button_pressed = true\n", "			pass\n", "tab1000"),
    "pin_not_let_go": (D, "		app._right_pin.button_pressed = false\n", "		pass\n", "tab1000"),
    "refusals_of_the_old_world": (D, "	_waiting_refused.clear()\n", "	pass\n", "desktop"),
    "list_stays_in_another_world": (A, "			_waiting_seen.clear()\n			right_dock_ctrl.close_waiting_list()\n", "			_waiting_seen.clear()\n", "desktop"),
    "list_stays_after_a_failed_run": (A, "	if bridge.regenerate_held():\n		right_dock_ctrl.close_waiting_list()\n", "	if bridge.regenerate_held():\n", "desktop"),
    "phone_header_not_given_back": (D, "		_size_sheet_head(false)\n", "		pass\n", "phone"),
    "never_nearer_phone": (D, "	for i in 12:   # a guard", "	for i in 1:   # a guard", "phone393"),
    "row_selects_another": (D, "	_choose_waiting(RegenerateCards.key(r), at + Vector2(0.5, 0.5))\n", "	_choose_waiting(RegenerateCards.key(r), at + Vector2(0.5, 0.5))\n	app.select(\"settlement\", 3)\n", "desktop"),
    "row_selects": (D, "	_choose_waiting(RegenerateCards.key(r), at + Vector2(0.5, 0.5))\n", "	_choose_waiting(RegenerateCards.key(r), at + Vector2(0.5, 0.5))\n	app.select(\"settlement\", 0)\n", "desktop"),
}
names = [None if n == "control" else n for n in sys.argv[2:]] or [None, *M]
env = dict(os.environ, F8C_PROJ=R[:-1])
for n in names:
    f, a, b, form = M.get(n, (A, "", "", "desktop")); src = open(R + f, "rb").read()
    if n:
        s = src.decode().replace("\r\n", "\n"); assert s.count(a) == 1, (n, s.count(a)); open(R + f, "wb").write(s.replace(a, b).encode())
    try:
        o = subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/f8c_scr/flow.sh", "none:" + form, "vmut", "waiting,beside"], capture_output=True, text=True, encoding="utf-8", errors="replace", env=env).stdout
    finally:
        open(R + f, "wb").write(src)
    red = [l[:200] for l in o.splitlines() if re.search("FLOW FAIL|SCRIPT ERROR", l)]
    word = "BUILD_ERROR" if "Parse Error" in o or "FLOW form" not in o else ("KILLED" if red or "FLOW RESULT" not in o else "SURVIVED")
    line = f"{n or 'CONTROL'} ({form}): {('GREEN' if word == 'SURVIVED' else 'RED') if not n else word}  {len(red)} red; {red[0] if red else ''}"
    print(line, flush=True); open(sys.argv[1], "a", encoding="utf-8").write(line + "\n")
