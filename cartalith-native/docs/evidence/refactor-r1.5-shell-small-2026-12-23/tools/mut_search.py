"""Mutants of the rule "Search offers a setting only while it has a control": each must turn `_searchsettings_probe` (desktop, headless) red."""
import pathlib, shutil, subprocess
S = pathlib.Path("C:/cw/ssm_run"); D = S / "mut/godot-project/shell"; src = pathlib.Path("C:/cw/docs/cartalith-native/godot-project/shell")
M = [("no_rule", "command_index.gd", "if _app is Node and _app.is_inside_tree() and DccWidgets.param_control", "if false and DccWidgets.param_control", "known ones are not in Search"),
     ("dock_unmarked", "workspaces/world_workspace.gd", "	DccWidgets.as_param(s, key)\n", "", "no row of the WORLD dock is missing"),
     ("form_unmarked", "new_world_dialog.gd", '	DccWidgets.as_param(tech_input, "civ.base_ag_tech")\n', "", "no setting of the New world form is missing"),
     ("switch_unmarked", "new_world_dialog.gd", '	DccWidgets.as_param(villages_check, "civ.villages")\n', "", "no setting without a control is unknown"),
     ("lazy_unmarked", "workspaces/civilization_workspace.gd", '	DccWidgets.as_param(_military_body, "civ.garrison_exposure_scale")\n', "", "listed before its section"),
     ("stays_folded", "new_world_dialog.gd", "	if _more_toggle != null and _more_body.is_ancestor_of(c):\n		set_more_open(true)\n", "	pass\n", "shows its control"),
     ("not_led_there", "dcc_shell.gd", "		return _reveal_param_elsewhere(key, panel)\n", '		return "This setting has no control."\n', "shows its control")]
for name, f, a, b, line in M:
    shutil.copytree(src, D, dirs_exist_ok=True); raw = (D / f).read_bytes().decode("utf-8").replace("\r\n", "\n"); assert raw.count(a) == 1, (name, raw.count(a)); (D / f).write_bytes(raw.replace(a, b).encode("utf-8"))
    o = subprocess.run([r"C:\Program Files\Git\usr\bin\bash.exe", "C:/cw/ssm_run/head1.sh", "mut", "_searchsettings_probe"], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout.splitlines()
    hit = [x for x in o if "FAIL" in x and line in x]; print(name, "KILLED" if hit else "SURVIVED", (hit or o[-1:] or ["no output"])[0][:200], flush=True)
shutil.copytree(src, D, dirs_exist_ok=True)
