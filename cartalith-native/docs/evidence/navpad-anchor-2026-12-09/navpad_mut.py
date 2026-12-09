import pathlib, subprocess, sys
p = pathlib.Path("C:/cw/navpad_root/godot-project/shell/viewport_host.gd")
old = "var floor_y := maxf(coords_size.y, _pill_reserve())"
new = "var floor_y := maxf(coords_size.y, _pill_reserve()) + 100.0"
t = p.read_text(encoding="utf-8")
assert t.count(old) == 1
try:
    p.write_text(t.replace(old, new), encoding="utf-8")
    subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/navpad_run.sh", "--fresh", "phone_393", "navpad_anchor_drive.gd", "m393b"])
finally:
    p.write_text(t, encoding="utf-8")
print("restored", p.read_text(encoding="utf-8").count(old))
