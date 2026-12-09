"""Ruling JX mutants on the scratch shell copy (never the worktree). Exact literal replace, occurs once, restored in a finally.
usage: python -I mut.py NAME FORM"""
import pathlib, shutil, subprocess, sys, os

ROOT = pathlib.Path("C:/cw/jx/root_new")
MO = ROOT / "godot-project" / "map_overlay.gd"
SRC = pathlib.Path("C:/cw/wt_jx/cartalith-native/godot-project/map_overlay.gd")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
MUTANTS = {
    # the candidate search back to JW's: one side, LINE_OTHER_PLACES' 12
    "M1_old_search": [("const RIVER_LABEL_SIDES := [1.0, -1.0]", "const RIVER_LABEL_SIDES := [1.0]"),
                      ("const RIVER_LABEL_VIEW_PLACES := 64", "const RIVER_LABEL_VIEW_PLACES := 12")],
    # the phone unit removed from generated names' size
    "M2_no_form_unit": [('return _pin_unit() if bool(lb.get("generated", false)) and not _export_mode else 1.0', "return 1.0")],
}
name, form = sys.argv[1], sys.argv[2]
shutil.copy(SRC, MO)
orig = MO.read_text(encoding="utf-8")
t = orig
for a, b in MUTANTS[name]:
    assert t.count(a) == 1, (a, t.count(a))
    t = t.replace(a, b)
try:
    MO.write_text(t, encoding="utf-8")
    env = dict(os.environ, JW_TAG=f"{form}_{name}", JW_SHOTS=f"C:/cw/jx/shots_{name}")
    r = subprocess.run(["python", "-I", "C:/cw/wt_jx/cartalith-native/tools/fennara_drive.py", G, "--shell", form,
                        "res://tools/river_names_jw_drive.gd", "--dll", "C:/cw/target_jx/release/cartalith_godot.dll",
                        "--out", f"C:/cw/jx/out_{name}", "--root", str(ROOT), "--timeout", "900", "--fresh"],
                       capture_output=True, text=True, env=env)
    out = r.stdout + r.stderr
    pathlib.Path(f"C:/cw/jx/mut_{name}_{form}.txt").write_text(out, encoding="utf-8")
    fails = [l for l in out.splitlines() if "FAIL" in l or "SCRIPT ERROR" in l]
    print(name, form, "BUILD_ERROR" if "SCRIPT ERROR" in out else ("KILLED" if fails else "SURVIVED"))
    print(*fails, sep="\n")
finally:
    MO.write_text(orig, encoding="utf-8")
