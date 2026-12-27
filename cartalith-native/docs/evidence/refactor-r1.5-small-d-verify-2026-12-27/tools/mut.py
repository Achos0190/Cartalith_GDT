"""mut.py name... : each fix of e971410d4 reverted alone by literal edit(s) in the C:/cw/vsd_m copy, probe run, files restored."""
import os, pathlib, subprocess, sys
V = pathlib.Path("C:/cw/vsd_v"); R = pathlib.Path("C:/cw/vsd_m/godot-project")
ND = "shell/new_world_dialog.gd"
look = lambda res, *a: ["res://_nwlook_probe.tscn", res, "--", *a, "--shots", "C:/cw/vsd_v/logs/shots", "--tag", "m"]
M = {
 "resize_hook": ([("shell/app.gd", "get_tree().root.size_changed.connect(_fit_open_dialogs, CONNECT_DEFERRED)", "pass")], look("1600x900", "--wleg", "shrink", "--to", "1000x700")),
 "resize_hook_all": ([("shell/app.gd", "get_tree().root.size_changed.connect(_fit_open_dialogs, CONNECT_DEFERRED)", "pass")], look("1600x900", "--wleg", "shrinkall")),
 "sync_when_visible": ([(ND, "\t\tif not visible:\n\t\t\t_sync_from_engine())", "\t\tif true:\n\t\t\t_sync_from_engine())")], look("393x852", "--wleg", "shrink", "--to", "340x780", "--force-touch")),
 "bag_villages": ([(ND, '"villages": _villages, ', "")], look("1280x800", "--wleg", "shrink", "--to", "900x700", "--force-touch")),
 "narrow_dp": ([(ND, "const PHONE_NARROW_DP := 380", "const PHONE_NARROW_DP := 0")], look("340x780", "--wleg", "fit", "--force-touch")),
 "thumb68": ([(ND, "const THUMB_SIZE_PHONE := Vector2(DccTheme.PHONE_TAP_MIN, 64)", "const THUMB_SIZE_PHONE := Vector2(68, 64)")], look("340x780", "--wleg", "fit", "--force-touch")),
 "derived_wrap": ([(ND, "v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART\n\t\t\tv.size_flags_horizontal", "v.size_flags_horizontal")], look("320x720", "--wleg", "fit", "--force-touch")),
 "land_dp_a": ([(ND, "const PHONE_LAND_MIN_DP := 724", "const PHONE_LAND_MIN_DP := 700")], look("1230x720", "--wleg", "fit", "--ui", "1.5", "--force-touch")),
 "land_dp_b": ([(ND, "const PHONE_LAND_MIN_DP := 724", "const PHONE_LAND_MIN_DP := 700")], look("1260x720", "--wleg", "fit", "--ui", "1.5", "--force-touch")),
 "layers_close": ([("shell/layers_popover.gd", "outer.add_child(close)", "foot.add_child(close)")], ["res://_phoneclose_probe.tscn", "1600x1000", "--", "--vp", "1080x2340", "--density", "2.8125", "--force-touch"]),
 "toggle_gap": ([("shell/phone_menu.gd", "gap.mouse_filter = Control.MOUSE_FILTER_IGNORE", "pass")], ["res://_phonescroll_probe.tscn", "393x852", "--", "--force-touch", "--only", "MENU Window"]),
 "hint_note": ([(ND, 'msg += " · " + app.rules_restored_note()', "pass")], ["res://_newworld_rules_probe.tscn", "1600x900", "--", "--vp", "1280x900", "--tag", "desk"]),
}
for name in sys.argv[1:]:
    edits, run = M[name]; saved = {}; bad = False
    try:
        for f, old, new in edits:
            p = R / f; raw = p.read_bytes(); saved.setdefault(p, raw); s = p.read_bytes().decode("utf-8")
            if "\r\n" in s: old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
            if s.count(old) != 1: print(name, "BAD MUTANT count", s.count(old)); bad = True; break
            p.write_bytes(s.replace(old, new).encode("utf-8"))
        if bad: continue
        print("MUTANT", name, "::", end=" ", flush=True)
        subprocess.run([sys.executable, "-I", "run.py", "C:/cw/vsd_m", "mut_" + name, *run], cwd=V, env=dict(os.environ, RUN_TIMEOUT="600", SHOW="4"))
    finally:
        for p, raw in saved.items(): p.write_bytes(raw)
