"""mut_r2.py: each round-two fix of batch D undone by one literal edit in the scratch copy, its probe run, the file restored.
A mutant is KILLED when the run reports a FAIL line. `python -I mut_r2.py [name...]`, one run at a time."""
import os, pathlib, subprocess, sys
R = pathlib.Path("C:/cw/fx08c_s/godot-project"); V = "C:/cw/fx08c_v"
def rs(res, *a): return ["res://_vsd_resize_probe.tscn", res, "--", *a]
M = [
 ("restack_keeps_nothing", "shell/new_world_dialog.gd", "_moved_keeping_focus(_left_col, _move_left_col.bind(on))", "_move_left_col(on)", rs("1600x900", "--wleg", "seed", "--to", "700x600")),
 ("retype_at_once", "shell/new_world_dialog.gd", "_retype.call_deferred(field, text, caret, from, to)", "_retype(field, text, caret, from, to)", rs("1600x900", "--wleg", "focus", "--to", "700x600")),
 ("focus_mode", "shell/new_world_dialog.gd", "held.focus_mode = mode\r\n", "\r\n", ["res://_d2_saved_probe.tscn", "1280x800", "--", "--wleg", "seed", "--ui", "1.5", "--force-touch", "--to", "900x700"]),
 ("saved_on_close", "shell/dcc_widgets.gd", "dlg.size = user_size(dlg)", "pass", ["res://_d2_saved_probe.tscn", "1600x900", "--", "--wleg", "saved"]),
 ("saved_fit_note", "shell/app.gd", "DccWidgets.note_fit(w, had)", "pass", ["res://_d2_saved_probe.tscn", "1600x900", "--", "--wleg", "saved"]),
 ("lake_not_sent", "shell/new_world_dialog.gd", 'r["lake_balance"] = _lake_choice', "pass", ["res://_newworld_rules_probe.tscn", "1600x900", "--", "--vp", "1280x900", "--tag", "desk"]),
 ("lake_notice", "shell/new_world_dialog.gd", 'keys.remove_at(keys.find("lake_balance"))', "pass", ["res://_d2_newworld_probe.tscn", "1600x900", "--", "--vp", "1280x900"]),
 ("lake_hint", "shell/engine_bridge.gd", 'last_new_world_restored.remove_at(last_new_world_restored.find("lake_balance"))', "pass", ["res://_d2_newworld_probe.tscn", "1600x900", "--", "--vp", "1280x900"]),
 ("lake_bag", "shell/new_world_dialog.gd", '"lake": _lake_choice,', "", ["res://_d2_newworld_probe.tscn", "1600x900", "--", "--vp", "1280x900"]),
 ("finger", "shell/ramp_bar.gd", "if _finger(event):", "if false:", ["res://_d2_ramp_probe.tscn", "393x852", "--", "--force-touch"]),
 ("finger_axis", "shell/ramp_bar.gd", "_verdict = -1 if absf(travel.y) > absf(travel.x) else 1", "_verdict = 1", ["res://_d2_ramp_probe.tscn", "1280x800", "--", "--force-touch"]),
]
for name, f, old, new, run in M:
    if len(sys.argv) > 1 and name not in sys.argv[1:]: continue
    p = R / f; raw = p.read_bytes(); s = raw.decode("utf-8")
    o = old if "\r\n" in s else old.replace("\r\n", "\n")
    n = new if "\r\n" in s else new.replace("\r\n", "\n")
    if s.count(o) != 1: print(name, "BAD MUTANT count", s.count(o)); continue
    p.write_bytes(s.replace(o, n).encode("utf-8"))
    try:
        print(name, "::", end=" ", flush=True)
        subprocess.run([sys.executable, "-I", "run_d.py", "C:/cw/fx08c_s", "mut_" + name, *run], cwd=V, env=dict(os.environ, RUN_TIMEOUT="300", SHOW="3"))
        log = (pathlib.Path(V) / "logs" / ("mut_" + name + ".log")).read_text("utf-8", "replace")
        red = [x for x in log.splitlines() if "FAIL" in x and not x.startswith("PASS")]
        print("   ", name, "KILLED" if red else "SURVIVED", flush=True)
    finally:
        p.write_bytes(raw)
