"""mutw.py <file in projm godot-project> <old> <new> <run.py args...>: exact-literal GDScript mutant in the PROJECT COPY projm, one windowed run, restore in finally."""
import os, pathlib, subprocess, sys
f = pathlib.Path("C:/cw/lk2v/projm/godot-project") / sys.argv[1]; old, new = sys.argv[2], sys.argv[3]
src = f.read_text(encoding="utf-8"); assert src.count(old) == 1, f"literal occurs {src.count(old)} times"
f.write_text(src.replace(old, new), encoding="utf-8")
try:
    env = dict(os.environ, LK_PROJ="C:/cw/lk2v/projm/godot-project", PYTHONIOENCODING="utf-8")
    subprocess.run(["python", "-I", "C:/cw/lk2v/tools/run.py"] + sys.argv[4:], env=env)
finally:
    f.write_text(src, encoding="utf-8"); assert f.read_text(encoding="utf-8") == src
