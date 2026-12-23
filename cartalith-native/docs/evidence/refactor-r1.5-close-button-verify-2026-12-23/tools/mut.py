"""Mutants of the verifier, in the builder's run copy `mut`. `b`: the builder's probe and leg; `v`: the verifier's leg."""
import subprocess, pathlib, shutil, sys
D = pathlib.Path("C:/cw/clb_run/mut/godot-project/shell"); src = pathlib.Path("C:/cw/docs/cartalith-native/godot-project/shell")
G, A, B = "modal_gate.gd", "app.gd", "busy_overlay.gd"
M = [("not_first", G, "				get_parent().move_child(self, -1)\n", "", "b:world,v:block"),
     ("nested_too", G, "	return n == get_tree().root\n", "	return true\n", "b:world,v:nested"),
     ("clicks_only", G, "	for w in _taken:\n", "	if _event is InputEventKey: return\n	for w in _taken:\n", "b:welcome,v:block"),
     ("no_wheel", G, "	for w in _taken:\n", "	if _event is InputEventMouseButton and _event.button_index in [4, 5]: return\n	for w in _taken:\n", "b:welcome,v:block"),
     ("all_open", B, " and not w.has_meta(ABOVE_BUSY)", " and not get_tree().root.has_meta(ABOVE_BUSY) and not w.has_meta(ABOVE_BUSY) and w.title != \"Exit Cartalith\" and w.title != \"\\u29c9 DATA MANAGER\"", "b:busy"),
     ("wait_quits", A, "\"on\": func(): pass}", "\"on\": func(): get_tree().quit()}", "b:busy"),
     ("second_x_quits", A, "		_quit_prompt.grab_focus()\n		return\n", "		get_tree().quit()\n		return\n", "b:world,v:twice"),
     ("plain_child", G, "			w.transient = false\n", "			w.transient = false\n			w.exclusive = false\n", "b:world,v:block")]
for name, f, a, b, legs in M:
    if len(sys.argv) > 1 and name not in sys.argv[1:]: continue
    for g in (G, B, A, "dcc_shell.gd"): shutil.copy(src / g, D / g)
    raw = (D / f).read_bytes().decode("utf-8").replace("\r\n", "\n"); assert raw.count(a) == 1, (name, raw.count(a)); (D / f).write_bytes(raw.replace(a, b).encode("utf-8"))
    for l in legs.split(","):
        who, leg = l.split(":")
        if who == "b":
            subprocess.run([sys.executable, "-I", "-X", "utf8", "C:/cw/clb_run/run.py", "mut", "desktop", leg], capture_output=True); log = f"C:/cw/clb_run/out_mut/logs/closebutton_desktop_{leg}.log"
        else:
            subprocess.run([sys.executable, "-I", "-X", "utf8", "C:/cw/clbv_run/run.py", "C:/cw/clb_run/mut", "mut", "desktop", leg], capture_output=True); log = f"C:/cw/clbv_run/out/logs/cbv-{leg}_desktop_mut.log"
        t = pathlib.Path(log).read_text("utf-8", "replace").splitlines()
        shutil.copy(log, f"C:/cw/clbv_run/out/logs/mut-{name}-{who}-{leg}.log")
        fails = [x for x in t if "FAIL " in x or "CHANGED" in x or "Parse Error" in x]
        res = [x for x in t if x.startswith("RESULT")]
        print(f"{name:15s} {who}:{leg:8s} {'RED' if fails or not res else 'green'}  {len(fails)} lines | {(fails or res or ['no RESULT line'])[0][:170]}", flush=True)
for g in (G, B, A, "dcc_shell.gd"): shutil.copy(src / g, D / g)
