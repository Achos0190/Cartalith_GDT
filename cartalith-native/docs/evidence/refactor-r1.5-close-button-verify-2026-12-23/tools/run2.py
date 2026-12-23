"""run2.py <copy path> <tag> <forms> <vleg> [extra...]: one leg of _closebutton_recheck_probe (the legs of its parents too)."""
import importlib.util, os, pathlib, shutil, sys, time
S = pathlib.Path("C:/cw/clbv_run")
sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
copy, tag, forms, leg, extra = sys.argv[1], sys.argv[2], sys.argv[3].split(","), sys.argv[4], sys.argv[5:]
rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); P = pathlib.Path(copy) / "godot-project"; rp.PROJ = str(P)
rp.BASE = S / "out2"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr2" / tag; os.environ["RAYON_NUM_THREADS"] = "3"
for n in ("recheck", "verify"):
    for e in ("gd", "tscn"): shutil.copy(rp.NATIVE / "godot-project" / f"_closebutton_{n}_probe.{e}", P)
shutil.copy(rp.NATIVE / "godot-project" / "_closebutton_probe.gd", P)
k = f"cbr-{leg}"
rp.PROBES[k] = dict(scene="_closebutton_recheck_probe.tscn", kind="res", out=None, extra=["--vleg", leg] + extra, forms=forms)
for f in forms:
    rp.run(k, f, tag, 400); end = time.time()
    t = (rp.BASE / "logs" / f"{k}_{f}_{tag}.log").read_text("utf-8", "replace").splitlines()
    keep = [x for x in t if x.startswith(("MEAS", "RESULT", "   from", "   to")) or "FAIL " in x or "SCRIPT ERROR" in x or "Parse Error" in x]
    n = len([1 for q in (rp.SCRATCH / f"{k}_{f}_{tag}").rglob("asset_library/img/*.png")])
    print("\n".join("  " + x[:400] for x in keep), "\n   ended", round(end, 1), "library pictures on disk", n, flush=True)
