"""One queue for everything still to run: takes the lock (0.2 s poll), runs a small group, frees it for 8 s, goes on."""
import sys, os, time, pathlib, subprocess, importlib.util; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv, walks2
spec = importlib.util.spec_from_file_location("rp", "C:/cw/shv/tools/run_probe.py"); rp = importlib.util.module_from_spec(spec); spec.loader.exec_module(rp)
rp.NATIVE = pathlib.Path("C:/cw/shellc/cartalith-native"); rp.PROJ = "C:/cw/shv/after/godot-project"; rp.BASE = pathlib.Path("C:/cw/shv/out_after"); rp.SCRATCH = pathlib.Path("C:/cw/shv/scr_after")
rp.PROBES["func_shape"]["extra"] = ["--world", str(rp.NATIVE / "crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl")]
LOCK = pathlib.Path("C:/cw/.win_lock"); ME = f"shv-master-{os.getpid()}"
class Held:
    def __enter__(s):
        while True:
            try: LOCK.mkdir(); (LOCK / "owner").write_text(ME); return
            except FileExistsError: time.sleep(0.2)
    def __exit__(s, *a):
        if (LOCK / "owner").read_text() == ME: (LOCK / "owner").unlink(); LOCK.rmdir()
        time.sleep(8)
# inside a held group the runners must not take the lock themselves
rp.take_lock = lambda o: None; rp.release_lock = lambda o: None
class NoLock:                       # stands in for walks2's lock path
    def mkdir(s): pass
    def rmdir(s): pass
    def __truediv__(s, n): return F()
class F:
    t = ""
    def write_text(s, x): F.t = x
    def read_text(s): return F.t
    def unlink(s): pass
def cell(p, f):
    try: rp.run(p, f, "", 1500)
    except Exception as e: print("RUNNER ERROR", p, f, repr(e), flush=True)
def walk(t, f, i): shv.LOCK = NoLock(); walks2.one(t, f, i)
def f1():
    for t in ("ctl", "mut"): print(subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/shv/tools/f1.sh", t], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout, flush=True)
G = [[(f1, ())]]
done = {("viewerframe", "desktop"), ("declutter", "desktop"), ("declutter", "tablet"), ("declutter", "phone"), ("newproj", "desktop"), ("newworld_sync", "desktop")}
cells = [(p, f) for p, s in rp.PROBES.items() for f in s["forms"] if (p, f) not in done and p != "newworld_sync"]
for i in range(0, len(cells), 3): G.append([(cell, c) for c in cells[i:i + 3]])
for i in range(4, 12): G.append([(walk, ("after", "tablet", i)), (walk, ("after", "desktop", i))]); G.append([(walk, ("before", "tablet", i)), (walk, ("before", "desktop", i))])
G.insert(4, [(cell, ("newworld_sync", "tablet"))]); G.insert(9, [(cell, ("newworld_sync", "phone"))])
for g in G:
    with Held():
        for fn, a in g: fn(*a)
print("MASTER DONE", flush=True)
