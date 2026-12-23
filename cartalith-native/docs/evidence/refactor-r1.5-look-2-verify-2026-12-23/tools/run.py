import sys as _s; _s.stdout.reconfigure(encoding="utf-8", errors="replace")
"""run.py <mode res|vp> <scene.tscn> <label> <timeout s> <form args joined by space> [-- probe args...]
res: form args = '<WxH> [touch]'  (godot --resolution WxH; touch adds --force-touch to the user args)
vp : form args = the user args as they are (e.g. '--vp 1600x900')
One windowed run of the project copy C:/cw/lk2v/proj under the shared lock (take, run, release), scratch APPDATA, output C:/cw/lk2v/out/<label>."""
import importlib.util, os, pathlib, sys, time
sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
mode, scene, label, to = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
rest = sys.argv[5:]
form = rest[:rest.index("--")] if "--" in rest else rest
extra = rest[rest.index("--") + 1:] if "--" in rest else []
def take(owner):
    while True:
        try:
            rp.LOCK.mkdir(); (rp.LOCK / "owner").write_text(owner); return
        except (FileExistsError, PermissionError):
            time.sleep(0.5)
rp.take_lock = take
rp.NATIVE = pathlib.Path("C:/cw/exitc/cartalith-native")
rp.PROJ = os.environ.get("LK_PROJ", "C:/cw/lk2v/proj/godot-project"); rp.BASE = pathlib.Path("C:/cw/lk2v/out"); rp.BASE.mkdir(exist_ok=True)
rp.SCRATCH = pathlib.Path("C:/cw/lk2v/scr"); os.environ["RAYON_NUM_THREADS"] = "3"
spec = dict(scene=scene, extra=extra, forms=["x"], out="--out" if mode == "vp" else None)
if mode == "res":
    rp.RES_FORMS["x"] = (["--resolution", form[0]], ["--force-touch"] if "touch" in form[1:] else [])
    spec["kind"] = "res"
else:
    rp.VP_FORMS["x"] = form; spec["kind"] = "vp"
rp.PROBES[label] = spec
r = rp.run(label, "x", "", to)
t = (rp.BASE / "logs" / f"{label}_x.log").read_text("utf-8", "replace").splitlines()
keep = ("MEAS", "RESULT", "SIZE", "DV ", "CLOSEBTN FAIL", "FAIL")
print("\n".join("  " + x[:600] for x in t if x.startswith(keep) or "FAIL" in x or "SCRIPT ERROR" in x or "Parse Error" in x), flush=True)
