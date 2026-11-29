"""R8 literal mutant: makes the drive's own short-route bar bite (`r8_sea_route_drive.gd`).
  python -I cartalith-native/tools/r8_sea_route_mutant.py short|restore
`short` raises the bar from 0.5 to 50 days so any real route is "short": the drive must go red (a bar that cannot fail is decoration)."""
import pathlib, sys
P = pathlib.Path(__file__).resolve().parents[1] / "godot-project/tools/r8_sea_route_drive.gd"
A, B = "days < 0.5)", "days < 50.0)"
t = P.read_text(encoding="utf-8")
if sys.argv[1] == "restore":
    P.write_text(t.replace(B, A), encoding="utf-8")
else:
    assert t.count(A) == 1
    P.write_text(t.replace(A, B), encoding="utf-8")
print("ok", sys.argv[1])
