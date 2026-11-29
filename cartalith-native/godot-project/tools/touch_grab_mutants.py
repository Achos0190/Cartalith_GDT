"""Mutants for `tools/touch_grab_drive.gd`: each puts back one half of the 2026-11-29 fix in a SCRATCH copy of the shell (never
the tree) and the drive must go red on the named check. Exact-literal replace, occurs-exactly-once asserted, restored in a
`finally`; a run that cannot start is reported apart from a survivor.

  python -I touch_grab_mutants.py GODOT DLL ROOT OUT FORM [names...]

ROOT is a fennara_drive scratch root (its `godot-project` copy is what gets mutated). FORM is a fennara_drive form name.
"""
import pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve()
DRIVE = HERE.parents[2] / "tools" / "fennara_drive.py"

# name: (file under godot-project, exact text, replacement, the check that must go FAIL)
MUTANTS = {
    "icon_grab": ("shell/workspaces/cartography_workspace.gd",
                  '\t\t"icon":\n\t\t\treturn _icon_touch_grab(at)', '\t\t"icon":\n\t\t\treturn false', "I1 "),
    "icon_move": ("shell/workspaces/cartography_workspace.gd",
                  "\t\t\t\t_icon_drag_mode = IconDragMode.MOVE\n", "\t\t\t\tpass\n", "I1 "),
    "poi_grab": ("shell/workspaces/cartography_workspace.gd",
                 '\t\t"poi":\n\t\t\treturn _poi_touch_grab(at)', '\t\t"poi":\n\t\t\treturn false', "P1 "),
    "pan_guard": ("shell/viewport_host.gd", "\t\tif psig == _last_pan_sig:", "\t\tif false:", "G1 "),
    "city_guard": ("shell/city_viewer_window.gd", "\t\tif sig == _last_magnify_sig:", "\t\tif false:", "C1 "),
    "reselect": ("shell/workspaces/cartography_workspace.gd",
                 '\t\t\tapp.select("icon", idx, {"history": false})\n', "\t\t\tpass\n", "I1c "),
    "hide_sheet": ("shell/workspaces/cartography_workspace.gd",
                   "\t\tif moved:\n\t\t\tapp.phone_hide_right_sheet()", "\t\tif moved:\n\t\t\tpass", "I1d "),
    "chip": ("shell/app.gd", "\tmenus.refresh_undo_rows()\n\t_refresh_phone_undo_chip()\n", "\tmenus.refresh_undo_rows()\n", "U2 "),
}


def main(godot, dll, root, out, form, names):
    proj = pathlib.Path(root) / "godot-project"
    assert proj.exists(), "run the drive once first so the scratch copy exists"
    bad = 0
    for name in names or list(MUTANTS):
        rel, old, new, want = MUTANTS[name]
        f = proj / rel
        orig = f.read_bytes()
        txt = orig.decode("utf-8")
        assert txt.count(old) == 1, f"{name}: literal occurs {txt.count(old)} times in {rel}"
        try:
            f.write_bytes(txt.replace(old, new).encode("utf-8"))
            r = subprocess.run([sys.executable, "-I", str(DRIVE), godot, "--shell", form, "res://tools/touch_grab_drive.gd",
                                "--dll", dll, "--out", f"{out}/{name}", "--root", root, "--timeout", "400"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace")
            lines = r.stdout.splitlines()
            red = [l for l in lines if l.startswith("FAIL") and want in l]
            ran = any("touch grab drive" in l for l in lines)
            verdict = "KILLED" if red else ("SURVIVED" if ran else "BUILD_ERROR")
            if verdict != "KILLED":
                bad += 1
            print(f"{name}: {verdict}  {red[0] if red else ''}")
            if verdict == "BUILD_ERROR":
                print("\n".join(lines[-15:]))
        finally:
            f.write_bytes(orig)
        assert f.read_bytes() == orig
    return bad


if __name__ == "__main__":
    a = sys.argv[1:]
    sys.exit(1 if main(a[0], a[1], a[2], a[3], a[4], a[5:]) else 0)
