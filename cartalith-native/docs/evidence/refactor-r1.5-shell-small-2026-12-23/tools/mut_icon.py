"""Mutants of the Pop out icon: each must turn a named line of `_popicon_probe` red. Runs in the copy `mic` (made here from `icn`)."""
import pathlib, shutil, subprocess, sys
S = pathlib.Path("C:/cw/ssm_run"); src = S / "icn/godot-project/shell"; D = S / "mic/godot-project/shell"
if not (S / "mic").exists(): shutil.copytree(S / "icn", S / "mic")
M = [("one_glyph", "popout_host.gd", '"dock" if native else "pop_out", BUTTON', '"pop_out", BUTTON', "is the dock icon"), ("no_name", "popout_host.gd", '		b.accessibility_name = "Dock" if native else "Pop out"\n', "", "name and tooltip"),
     ("left_free", "popout_host.gd", "	left.custom_minimum_size.x = w\n", "", "stands in the middle"), ("fit_forgotten", "popout_host.gd", "			if c is Control and c.visible:\n				sum +=", "			if c is Control and c.visible and sum == 0.0:\n				sum +=", "stands in the middle"),
     ("no_hover", "popout_host.gd", '"icon_hover_color", DccTheme.c("accent")', '"icon_hover_color", DccTheme.c("text_secondary")', "dark palette, hover"), ("disabled_dark", "dcc_shell.gd", '"icon_disabled_color", "icon_hover_color"', '"icon_hover_color"', "light palette, disabled"),
     ("row_dark", "dcc_shell.gd", "	for child in node.get_children(true):\n		_recolor_subtree", "	for child in node.get_children():\n		_recolor_subtree", "light palette, normal")]
for name, f, a, b, line in M:
    shutil.copytree(src, D, dirs_exist_ok=True); s = (D / f).read_bytes().decode("utf-8").replace("\r\n", "\n"); assert s.count(a) == 1, (name, s.count(a)); (D / f).write_bytes(s.replace(a, b).encode("utf-8"))
    subprocess.run([sys.executable, "-I", "-X", "utf8", str(S / "lanes.py"), "mic", "popicon"], capture_output=True)
    t = (S / "lane_mic_popicon.log").read_text("utf-8", "replace").splitlines(); hit = [x for x in t if "FAIL " in x and line in x]; print(name, "KILLED" if hit else "SURVIVED", (hit or t[-1:])[0][:170], flush=True)
