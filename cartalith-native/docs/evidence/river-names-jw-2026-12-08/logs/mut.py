"""Literal mutants of map_overlay.gd in the scratch root only (C:/cw/jw/root_new), each restored in a finally."""
import subprocess, sys, pathlib
F = pathlib.Path("C:/cw/jw/root_new/godot-project/map_overlay.gd")
MUTS = {
  "M1_no_threshold": ("desktop", "	if _export_mode or _camera_zoom < RIVER_LABEL_VIEW_ZOOM - 0.005:\n", "	if true:\n"),
  "M2_no_generalise": ("desktop", "		for gen_em: float in (RIVER_LABEL_GENERALISE_EM if deep else [0.0]):\n", "		for gen_em: float in [0.0]:\n"),
  "M3_no_form_unit": ("phone", "	var form := 1.0 if _export_mode else _pin_unit()\n", "	var form := 1.0\n"),
}
orig = F.read_bytes()
for name in sys.argv[1:]:
    form, old, new = MUTS[name]
    t = orig.decode("utf-8")
    assert t.count(old) == 1, name
    try:
        F.write_bytes(t.replace(old, new).encode("utf-8"))
        r = subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/jw/drive_all.sh", f"{form}:new"], capture_output=True, text=True)
        log = pathlib.Path(f"C:/cw/jw/log_{form}_new.txt").read_text(errors="replace")
        pathlib.Path(f"C:/cw/jw/mut_{name}.txt").write_text(log)
        fails = [l for l in log.splitlines() if l.startswith("FAIL") or "SCRIPT ERROR" in l]
        print(name, "KILLED" if fails else "SURVIVED", *fails[:4], sep="\n  ")
    finally:
        F.write_bytes(orig)
assert F.read_bytes() == orig
print("restored")
