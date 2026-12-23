"""Windowed walks through (a copy of) run_probe.py with the catcher's log per run. runs.py <copy> <probe> <form> <first> <n> [extra probe args]"""
import sys, os, importlib.util, pathlib, shutil, re, time
S = pathlib.Path("C:/cw/exitc_run"); spec = importlib.util.spec_from_file_location("rp", S / "tools/run_probe.py"); rp = importlib.util.module_from_spec(spec); spec.loader.exec_module(rp)
copy, probe, form, a, n = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]); extra = sys.argv[6:]
rp.NATIVE = pathlib.Path("C:/cw/exitc/cartalith-native"); rp.PROJ = str(S / copy / "godot-project"); rp.BASE = S / f"out_{copy}"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"
rp.PROBES.setdefault(probe, dict(scene=f"_{probe}_probe.tscn", kind="vp", out="--out", extra=[], forms=[form]))
rp.PROBES[probe] = dict(rp.PROBES[probe], extra=rp.PROBES[probe]["extra"] + extra); (S / "catch").mkdir(exist_ok=True)
for i in range(a, a + n):
    tag = f"{i}"; os.environ["EXITC_LOG"] = str(S / "catch" / f"{copy}_{probe}_{form}_{i}.log"); r = rp.run(probe, form, tag, 900)
    c = open(os.environ["EXITC_LOG"], encoding="utf-8", errors="replace").read()
    print("RUN", copy, probe, form, i, hex(r["exit"] & 0xffffffff), f"{r['wall_s']}s", "crash" if "CRASH" in c else "clean", re.findall(r"THREADS.*", c), re.findall(r"LIVE thread \d+ '.*?'", c), flush=True); shutil.rmtree(S / "scr", ignore_errors=True); time.sleep(8)
