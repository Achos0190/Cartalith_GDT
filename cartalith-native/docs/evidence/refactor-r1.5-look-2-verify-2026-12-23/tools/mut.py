"""mut.py <file> <old> <new> <log>: exact-literal mutant. Occurs once or abort; the file is restored in `finally`; prints BUILD_ERROR or the dll path."""
import subprocess, sys, pathlib, shutil
f, old, new, log = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
src = f.read_text(encoding="utf-8")
assert src.count(old) == 1, f"literal occurs {src.count(old)} times"
f.write_text(src.replace(old, new), encoding="utf-8")
try:
    r = subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/lk2v/ct.sh", "build", "-p", "cartalith-godot"], stdout=open(log, "w"), stderr=subprocess.STDOUT)
    if r.returncode != 0: print("BUILD_ERROR"); sys.exit(2)
    shutil.copy("C:/cw/exitc-target/quick/cartalith_godot.dll", "C:/cw/lk2v/projm/target/debug/cartalith_godot.dll"); print("BUILT")
finally:
    f.write_text(src, encoding="utf-8")
    assert f.read_text(encoding="utf-8") == src
