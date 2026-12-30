"""One window run at a time of a probe on the base or step copy, through tools/run_probe.py (lock, scratch APPDATA, limit).
usage: python -I win.py <base|step|other copy> <out root> <probe>[:form[:tag[:extra,extra]]]..."""
import importlib.util, pathlib, sys, time, hashlib, os
T = pathlib.Path("C:/cw/t8/cartalith-native/tools")
sys.path.insert(0, str(T))
import run_probe as rp
P = rp.PROBES
def plain(scene, **k): return dict(scene=scene, kind="plain", out=None, extra=[], forms=["desktop"], **k)
P["d6async"] = plain("_d6async_probe.tscn")
P["glaciallodkey"] = plain("_glaciallodkey_probe.tscn")
P["sculptlodcache"] = plain("_sculptlodcache_probe.tscn")
P["lodredrop"] = plain("_lodredrop_probe.tscn")
P["tracepref"] = plain("_tracepref_probe.tscn")
P["infotiles"] = plain("_infotiles_probe.tscn")
P["relieflook"] = plain("_relieflook_probe.tscn")
P["panback"] = dict(scene="_panback_measure.tscn", kind="plain", out="--out", extra=[], forms=["desktop"])
P["infopan"] = plain("_infopan_measure.tscn")
which, out = sys.argv[1], pathlib.Path(sys.argv[2])
copy = pathlib.Path("C:/cw/t8_f") / which
rp.PROJ = str(copy / "godot-project"); rp.BASE = out; rp.SCRATCH = pathlib.Path("C:/cw/t8_f/runs") / which
out.mkdir(parents=True, exist_ok=True)
rp.SRC = pathlib.Path("C:/cw/t8/cartalith-native")
if which == "step":
    rp.TARGET = pathlib.Path("C:/cw/t8-target")
else:  # the kept library of another build: named by its hash, not checked against the present source
    rp.library = lambda proj, src: rp.loaded_dll(proj)
bad = 0
for cell in sys.argv[3:]:
    f = cell.split(":")
    probe, form, tag = f[0], (f[1] if len(f) > 1 and f[1] else "desktop"), (f[2] if len(f) > 2 else "")
    keep = list(P[probe]["extra"])
    if len(f) > 3: P[probe]["extra"] = keep + f[3].split(",")
    if probe == "infotiles":
        d = out / "frames" / probe / (form + ("_" + tag if tag else "")) / "shots"
        P[probe]["extra"] = P[probe]["extra"] + ["--out=" + str(d).replace("\\", "/")]
    while pathlib.Path("C:/cw/.quiet_wanted").exists(): time.sleep(5)
    r = rp.run(probe, form, tag, 900)
    P[probe]["extra"] = keep
    bad += r["verdict"] != "PASS"
    for l in r["fail_lines"][:12]: print("     ", l[:230], flush=True)
    for l in r["result_lines"][-2:]: print("     ", l[:200], flush=True)
sys.exit(1 if bad else 0)
