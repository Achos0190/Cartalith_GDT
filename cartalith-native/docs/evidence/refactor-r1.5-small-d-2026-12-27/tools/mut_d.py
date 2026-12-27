"""mut_d.py: each app fix of batch D undone by one literal edit in the scratch copy, its probe run, the file restored.
A mutant is KILLED when the run reports a FAIL line."""
import os, pathlib, subprocess, sys
R = pathlib.Path("C:/cw/fx08c_s/godot-project"); V = "C:/cw/fx08c_v"
look = lambda res, *a: ["res://_nwlook_probe.tscn", res, "--", *a, "--shots", V + "/logs/mshots", "--tag"]
M = [
 ("resize_hook", "shell/app.gd", "get_tree().root.size_changed.connect(_fit_open_dialogs, CONNECT_DEFERRED)", "pass", look("1600x900", "--wleg", "shrinkall")),
 ("sync_when_visible", "shell/new_world_dialog.gd", "if not visible:", "if true:", look("393x852", "--wleg", "shrink", "--to", "340x780", "--force-touch")),
 ("bag_villages", "shell/new_world_dialog.gd", '"villages": _villages, ', "", look("1280x800", "--wleg", "shrink", "--to", "900x700", "--force-touch")),
 ("narrow_dp", "shell/new_world_dialog.gd", "const PHONE_NARROW_DP := 380", "const PHONE_NARROW_DP := 0", look("340x780", "--wleg", "fit", "--force-touch")),
 ("land_dp", "shell/new_world_dialog.gd", "const PHONE_LAND_MIN_DP := 724", "const PHONE_LAND_MIN_DP := 700", look("1230x720", "--wleg", "fit", "--ui", "1.5", "--force-touch")),
 ("layers_close", "shell/layers_popover.gd", "outer.add_child(close)", "foot.add_child(close)", ["res://_phoneclose_probe.tscn", "1600x1000", "--", "--vp", "1080x2340", "--density", "2.8125", "--force-touch"]),
 ("hint_note", "shell/new_world_dialog.gd", 'msg += " · " + app.rules_restored_note()', "pass", ["res://_newworld_rules_probe.tscn", "1600x900", "--", "--vp", "1280x900", "--tag", "desk"]),
]
for name, f, old, new, run in M:
    if len(sys.argv) > 1 and name not in sys.argv[1:]: continue
    p = R / f; raw = p.read_bytes(); s = raw.decode("utf-8")
    if s.count(old) != 1: print(name, "BAD MUTANT count", s.count(old)); continue
    p.write_bytes(s.replace(old, new).encode("utf-8"))
    try:
        cmd = list(run)
        if cmd[-1] == "--tag": cmd.append("mut_" + name)
        print(name, "::", end=" ", flush=True)
        subprocess.run([sys.executable, "-I", "run_d.py", "C:/cw/fx08c_s", "mut_" + name, *cmd], cwd=V, env=dict(os.environ, RUN_TIMEOUT="250", SHOW="3"))
    finally:
        p.write_bytes(raw)
