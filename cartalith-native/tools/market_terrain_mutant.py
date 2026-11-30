"""Mutant for `tools/market_terrain_drive.gd` (queue item 2a (a), 2026-11-29): the shell never lands the markers' jobs.

  python -I cartalith-native/tools/market_terrain_mutant.py <godot 4.7.2 console exe> <scratch root> <dll> <out dir> [desktop|tablet|phone]

`<scratch root>` is a root `fennara_drive.scratch_shell` made (its `godot-project` copy is mutated, never the repository's).
The one exact literal of `EngineBridge._market_poll` that ends the wait only when neither job runs
(`if m == 2 and b == 2 and not _roads_pending:` since queue item 2a's roads wait, 2026-11-30) is replaced by one that ends it at once, so `market_points_poll` / `bank_points_poll` are asked
once, find the job still running and are never asked again: a table never lands. The drive must then FAIL ("a table
landed from the job" and "the settled markers are the exact ones"). The literal must occur exactly once (BUILD_ERROR is
reported apart from SURVIVED); the file is restored in a `finally`, and its hash is checked against the one taken before.
Exit 0 when the mutant is killed (the drive failed), 1 when it SURVIVED, 2 on BUILD_ERROR or no run."""
import hashlib, importlib.util, pathlib, sys

godot, root, dll, out = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
form = sys.argv[5] if len(sys.argv) > 5 else "desktop"
spec = importlib.util.spec_from_file_location("fd", str(pathlib.Path(__file__).resolve().parent / "fennara_drive.py"))
fd = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fd)
target = root / "godot-project" / "shell" / "engine_bridge.gd"
OLD = "\t\tif m == 2 and b == 2 and not _roads_pending:\n\t\t\tbreak\n"
NEW = "\t\tif true:\n\t\t\tbreak\n"
orig = target.read_text(encoding="utf-8")
h = hashlib.sha256(orig.encode()).hexdigest()
if orig.count(OLD) != 1:
    print("BUILD_ERROR: the literal occurs %d times in %s" % (orig.count(OLD), target))
    sys.exit(2)
try:
    target.write_text(orig.replace(OLD, NEW), encoding="utf-8")
    st, lines = fd.drive_shell(godot, form, "res://tools/market_terrain_drive.gd", dll, str(root), out, 900)
finally:
    target.write_text(orig, encoding="utf-8")
    assert hashlib.sha256(target.read_text(encoding="utf-8").encode()).hexdigest() == h, "the file was not restored"
print(st["status"])
print(*lines, sep="\n")
if st["status"] != "completed":
    print("BUILD_ERROR: the drive did not run to the end")
    sys.exit(2)
failed = any(l.startswith("FAIL") for l in lines)
print("KILLED" if failed else "SURVIVED")
sys.exit(0 if failed else 1)
