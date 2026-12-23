"""Named mutants of the fix in the run copy `mut`: each must turn the probe red (exit 1 with the named line)."""
import subprocess, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clb_run"); D = S / "mut/godot-project/shell"; src = pathlib.Path("C:/cw/docs/cartalith-native/godot-project/shell")
M = [("no_flag", "engine_bridge.gd", "		_thread.wait_to_finish()\n	generating = false\n", "		_thread.wait_to_finish()\n", "busy_exit,first_run", "all pictures added just before the run"),
     ("not_first", "modal_gate.gd", "				get_parent().move_child(self, -1)\n", "", "world", "beside a card the wheel"),
     ("nested_too", "modal_gate.gd", "	return n == get_tree().root\n", "	return true\n", "world", "the dialog under it hears no click"),
     ("no_commit", "app.gd", "	_commit_typed_text()\n	var preview", "	var preview", "save", "typed but not entered was saved"),
     ("no_card", "app.gd", "		busy_overlay.show_closing()\n", "		pass\n", "busy_exit", "the card said that the app is closing"),
     ("no_words", "app.gd", "export_dialog != null and export_dialog.is_exporting()", "false", "export", "says that the export stops")]
F = ("modal_gate.gd", "busy_overlay.gd", "app.gd", "dcc_shell.gd", "engine_bridge.gd", "dcc_widgets.gd", "viewport_host.gd", "export_dialog.gd")
for name, f, a, b, legs, line in M:
    if len(sys.argv) > 1 and name not in sys.argv[1:]: continue
    for g in F: shutil.copy(src / g, D / g)
    s = (D / f).read_text("utf-8"); assert s.count(a) == 1, (name, s.count(a)); (D / f).write_text(s.replace(a, b), "utf-8")
    for leg in legs.split(","):
        subprocess.run([sys.executable, "-I", "-X", "utf8", str(S / "run.py"), "mut", "desktop", leg], capture_output=True)
        t = (S / f"out_mut/logs/closebutton_desktop_{leg}.log").read_text("utf-8", "replace").splitlines(); hit = [x for x in t if "FAIL " in x and line in x]
        print(name, leg, "KILLED" if hit else "SURVIVED", "| parse error" if any("Parse Error" in x for x in t) else "", (hit or t[-1:])[0][:170], flush=True)
