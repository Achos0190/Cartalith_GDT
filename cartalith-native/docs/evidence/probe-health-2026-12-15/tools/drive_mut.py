"""Mutant for the launcher's SCRIPT ERROR rule. Copies fennara_drive.py beside itself (so it resolves the same project),
applies ONE literal edit (the rule's `if errs:` made never-true), runs the deliberate-error drive and judges it the way
importers judge (`je_run.py`, `form_determinism.py`: a line starting with FAIL, or a non-completed status). The original
must read RED, the mutant must read GREEN (that is the mutant surviving the check = the check would have missed it)."""
import importlib.util, pathlib, shutil, sys, os
T = pathlib.Path("C:/cw/ph/cartalith-native/tools")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
def load(name, mutate):
    dst = T / f"_{name}_scratch.py"
    t = (T / "fennara_drive.py").read_text(encoding="utf-8")
    if mutate:
        old = "    if errs:\n        lines.append("
        assert t.count(old) == 1, t.count(old)
        t = t.replace(old, "    if False:\n        lines.append(")
    dst.write_text(t, encoding="utf-8")
    spec = importlib.util.spec_from_file_location(name, dst); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
    return m, dst
res = {}
for name, mut in (("fd_orig", False), ("fd_mut", True)):
    m, dst = load(name, mut)
    try:
        st, lines = m.drive_shell(G, "desktop", "res://tools/script_error_drive.gd", "C:/cw/ph_scratch/target/debug/cartalith_godot.dll",
                                  "C:/cw/ph_scratch/droot", f"C:/cw/ph_scratch/out/mut_{name}", 90, True)
    finally:
        dst.unlink()
    red = st.get("status") != "completed" or any(l.startswith("FAIL") for l in lines)
    res[name] = red
    print(name, "RED" if red else "GREEN", "| last line:", lines[-1] if lines else "-")
print("mutant KILLED" if res["fd_orig"] and not res["fd_mut"] else "mutant NOT killed")
