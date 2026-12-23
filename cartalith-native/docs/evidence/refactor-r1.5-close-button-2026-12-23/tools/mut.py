"""Named mutants of the fix in the run copy `mut`: each must turn the probe red (exit 1 with the named line)."""
import subprocess, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clb_run"); D = S / "mut/godot-project/shell"; src = pathlib.Path("C:/cw/docs/cartalith-native/godot-project/shell")
M = [("every_save", "app.gd", "	var preview := _capture_preview_png()\n	await busy_run", "	_commit_typed_text()\n	var preview := _capture_preview_png()\n	await busy_run", "typing", "Ctrl+S, town: cursor"),
     ("when_followed", "app.gd", "	var preview := _capture_preview_png()\n	await busy_run", "	if then.is_valid(): _commit_typed_text()\n	var preview := _capture_preview_png()\n	await busy_run", "typing", "Share project, town: cursor"),
     ("no_commit", "app.gd", "			_commit_typed_text()\n			if current", "			if current", "save", "typed but not entered was saved"),
     ("sentence_stays", "app.gd", "l.text.replace(EXPORT_STOPS, \"\")", "l.text", "export", "the export ends under the open question"),
     ("no_reopen", "engine_bridge.gd", "		as_store_open(_library_dir, \"\")\n", "		pass\n", "library", "5 pictures added after the close"),
     ("no_flush", "engine_bridge.gd", "		var r := as_store_sync(0)\n", "		var r := {\"ok\": true}\n", "library", "in the moment of Close project")]
F = ("modal_gate.gd", "busy_overlay.gd", "app.gd", "dcc_shell.gd", "engine_bridge.gd", "dcc_widgets.gd", "viewport_host.gd", "export_dialog.gd")
for name, f, a, b, legs, line in M:
    if len(sys.argv) > 1 and name not in sys.argv[1:]: continue
    for g in F: shutil.copy(src / g, D / g)
    s = (D / f).read_text("utf-8"); assert s.count(a) == 1, (name, s.count(a)); (D / f).write_text(s.replace(a, b), "utf-8")
    for leg in legs.split(","):
        subprocess.run([sys.executable, "-I", "-X", "utf8", str(S / "run.py"), "mut", "desktop", leg], capture_output=True)
        t = (S / f"out_mut/logs/closebutton_desktop_{leg}.log").read_text("utf-8", "replace").splitlines(); hit = [x for x in t if "FAIL " in x and line in x]
        print(name, leg, "KILLED" if hit else "SURVIVED", "| parse error" if any("Parse Error" in x for x in t) else "", (hit or t[-1:])[0][:170], flush=True)
