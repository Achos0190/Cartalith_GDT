"""reg.py <copy>: the neighbouring probes on one tree; prints the verdict and every failing line. Compare new against old."""
import importlib.util, os, pathlib, sys
S = pathlib.Path("C:/cw/clb_run"); sp = importlib.util.spec_from_file_location("rp", S / "run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
c = sys.argv[1]; only = sys.argv[2:]; rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = str(S / c / "godot-project"); rp.BASE = S / ("reg_" + c); rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr_reg"; os.environ["RAYON_NUM_THREADS"] = "3"
def add(k, kind, forms, extra=(), **kw): rp.PROBES[k] = dict(scene=f"_{k.split('@')[0]}_probe.tscn", kind=kind, out=None, extra=list(extra), forms=forms, **kw)
add("backnav", "res", ["desktop", "phone"]); add("busysync", "vp", ["desktop"]); add("menuwire", "res", ["desktop"]); add("exitbuttons", "res", ["desktop"]); add("asstfix", "vp", ["tablet", "phone"]); add("popdlg", "res", ["desktop"], ["--form", "desktop"])
for r in ("dirty", "locked", "gone"): pass
C = [("backnav", "desktop"), ("backnav", "phone"), ("busysync", "desktop"), ("menuwire", "desktop"), ("exitbuttons", "desktop"), ("asstfix", "tablet"), ("asstfix", "phone"), ("popdlg", "desktop"), ("exportdialog", "desktop"), ("exportdialog", "tablet"), ("exportdialog", "phone"), ("vault", "desktop"), ("llmpanel", "phone"), ("ctxphone", "phone"), ("factionhub", "desktop"), ("regenflow", "desktop"), ("regenflow", "phone")]
for p, f in C:
    if only and f"{p}:{f}" not in only: continue
    r = rp.run(p, f, "", 900); t = (rp.BASE / "logs" / f"{p}_{f}.log").read_text("utf-8", "replace").splitlines()
    print("\n".join("   " + x[:220] for x in t if ("FAIL" in x and " 0 FAIL" not in x) or "SCRIPT ERROR" in x or "ABORT" in x)[:2500], flush=True)
