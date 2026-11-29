"""Ruling IC item 5 mutants: each exact-literal edit of `dcc_widgets.gd` (in the scratch copy only) must turn
`slider_step_drive.gd` RED on the phone form. Baseline first (must be green). Usage:
  python -I slider_step_mutant.py GODOT DLL ROOT   (ROOT = a scratch root made by fennara_drive.py --root, already imported)
BUILD_ERROR (literal not found once) is reported apart from SURVIVED; the scratch file is restored in `finally`."""
import pathlib, subprocess, sys
HERE = pathlib.Path(__file__).resolve().parent
godot, dll, root = sys.argv[1:4]
TARGET = pathlib.Path(root) / "godot-project" / "shell" / "dcc_widgets.gd"
MUTANTS = {
    "double step": ("s.value = before + dir * s.step", "s.value = before + dir * s.step * 2.0"),
    "sign flipped": ("s.value = before + dir * s.step", "s.value = before - dir * s.step"),
    "no release call": ("if s.value != before and on_release.is_valid():", "if false and on_release.is_valid():"),
    "half-size target": ("float(DccTheme.PHONE_TAP_MIN) * DccTheme.phone_scale()", "float(DccTheme.PHONE_TAP_MIN) * 0.5"),
    "buttons on every form": ("var phone := DccTheme.is_phone()", "var phone := true"),
    "buttons never": ("var phone := DccTheme.is_phone()", "var phone := false"),
}
def run(form):
    r = subprocess.run([sys.executable, "-I", str(HERE / "fennara_drive.py"), godot, "--shell", form, "res://tools/slider_step_drive.gd",
                        "--dll", dll, "--root", root, "--out", str(pathlib.Path(root) / "out")], capture_output=True, text=True)
    return r.returncode, r.stdout
orig = TARGET.read_text(encoding="utf-8")
bad = 0
try:
    for form in ("phone", "desktop"):
        rc, out = run(form); print(form, "baseline", "GREEN" if rc == 0 and "FAIL" not in out else "RED (bad)"); bad += rc != 0
    for name, (a, b) in MUTANTS.items():
        form = "desktop" if name == "buttons on every form" else "phone"
        if orig.count(a) != 1:
            print(f"{name}: BUILD_ERROR (literal x{orig.count(a)})"); bad += 1; continue
        TARGET.write_text(orig.replace(a, b), encoding="utf-8")
        rc, out = run(form)
        killed = rc != 0 or "FAIL" in out
        print(f"{name} [{form}]: {'KILLED' if killed else 'SURVIVED'}"); bad += not killed
finally:
    TARGET.write_text(orig, encoding="utf-8")
sys.exit(1 if bad else 0)
