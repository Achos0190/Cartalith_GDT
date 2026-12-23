"""Named mutants of the fix in the run copy `mut`: each must turn the probe red (exit 1 with the named line)."""
import subprocess, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clb_run"); D = S / "mut/godot-project/shell"; src = pathlib.Path("C:/cw/docs/cartalith-native/godot-project/shell")
M = [("look_once", "modal_gate.gd", "w.transient and _over_shell(w):\n			w.transient = false\n", "w.transient and _over_shell(w) and not w.has_meta(&\"m\"):\n			w.set_meta(&\"m\", true)\n			w.transient = false\n", "world", "question before a regenerate"),
     ("hidden_counts", "modal_gate.gd", "(n is Window and (n as Window).visible)", "(n is Window)", "world", "do not reach the shell"),
     ("keep_it", "modal_gate.gd", "			_taken[i].transient = true\n", "", "world", "gets its `transient` back")]
for name, f, a, b, leg, line in M:
    for g in ("modal_gate.gd", "busy_overlay.gd", "app.gd", "dcc_shell.gd"): shutil.copy(src / g, D / g)
    s = (D / f).read_text("utf-8"); assert s.count(a) == 1, (name, s.count(a)); (D / f).write_text(s.replace(a, b), "utf-8")
    subprocess.run([sys.executable, "-I", "-X", "utf8", str(S / "run.py"), "mut", "desktop", leg], capture_output=True)
    t = (S / f"out_mut/logs/closebutton_desktop_{leg}.log").read_text("utf-8", "replace").splitlines(); hit = [x for x in t if "FAIL " in x and line in x]
    print(name, "KILLED" if hit else "SURVIVED", "| parse error" if any("Parse Error" in x for x in t) else "", (hit or t[-1:])[0][:170], flush=True)
