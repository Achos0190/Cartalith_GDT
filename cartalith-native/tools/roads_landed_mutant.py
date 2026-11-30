"""Mutant for `godot-project/tools/marker_async_drive.gd`'s OPEN ROADS checks (queue item 2a, 2026-11-30): the shell
never reads the live roads again when the markers' table lands.

  python -I cartalith-native/tools/roads_landed_mutant.py <project copy> <run_drive.py> <out dir> [KEY=VALUE ...]

`<project copy>` is a scratch copy of `godot-project` (it is mutated, never the repository's); `<run_drive.py>` is a copy of
`docs/evidence/town-on-bank-hu-2026-11-23/run_drive.py` pointed at that copy (it holds `C:/cw/.win_lock`). The one exact
literal in `EngineBridge._market_poll` that emits `roads_landed` is replaced by `pass`, so the roads an open drew while the
table was built stay pending. The drive must then FAIL ("no road on the map still waits on the table" and "the map's roads
are a separate in-place build's"). The literal must occur exactly once (BUILD_ERROR apart from SURVIVED); the file is
restored in a `finally` and its hash checked against the one taken before.
Exit 0 when the mutant is killed (the drive failed), 1 when it SURVIVED, 2 on BUILD_ERROR or no run."""
import hashlib, pathlib, subprocess, sys

proj, run_drive, out = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3]
target = proj / "shell" / "engine_bridge.gd"
OLD = "\t\t\troads_landed.emit()\n"
NEW = "\t\t\tpass\n"
raw = target.read_bytes()
orig = raw.decode("utf-8").replace("\r\n", "\n")
h = hashlib.sha256(raw).hexdigest()
if orig.count(OLD) != 1:
    print("BUILD_ERROR: the literal occurs %d times in %s" % (orig.count(OLD), target))
    sys.exit(2)
try:
    target.write_bytes(orig.replace(OLD, NEW).encode("utf-8"))
    r = subprocess.run([sys.executable, "-I", run_drive, "desktop", out, "900", "res://tools/marker_async_drive.gd", *sys.argv[4:]], capture_output=True, text=True)
finally:
    target.write_bytes(raw)
    assert hashlib.sha256(target.read_bytes()).hexdigest() == h, "the file was not restored"
lines = r.stdout.splitlines()
print(*lines, sep="\n")
if not any(l.startswith("RESULT") or "RESULT " in l for l in lines):
    print("BUILD_ERROR: the drive did not run to the end")
    sys.exit(2)
killed = any("FAIL" in l and "OPEN ROADS" in l for l in lines)
print("KILLED" if killed else "SURVIVED")
sys.exit(0 if killed else 1)
