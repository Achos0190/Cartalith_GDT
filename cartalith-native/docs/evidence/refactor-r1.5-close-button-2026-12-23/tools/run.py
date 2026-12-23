"""run.py <copy> <forms> <legs>: _closebutton_probe through (a copy of) run_probe.py, in turn."""
import importlib.util, os, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clb_run"); sp = importlib.util.spec_from_file_location("rp", S / "run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
c, forms, legs = sys.argv[1], sys.argv[2].split(","), sys.argv[3].split(","); rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = str(S / c / "godot-project"); rp.BASE = S / ("out_" + c); rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"; os.environ["RAYON_NUM_THREADS"] = "3"
for f in ("_closebutton_probe.gd", "_closebutton_probe.tscn"): shutil.copy(rp.NATIVE / "godot-project" / f, S / c / "godot-project" / f)
for l in legs:
    rp.PROBES["closebutton"] = dict(scene="_closebutton_probe.tscn", kind="res", out=None, extra=["--leg", l], forms=forms)
    for f in forms:
        r = rp.run("closebutton", f, l, 1000); t = (rp.BASE / "logs" / f"closebutton_{f}_{l}.log").read_text("utf-8", "replace").splitlines()
        print("  ", [x for x in t if x.startswith("RESULT")]); print("\n".join("   " + x for x in t if "FAIL " in x or "SCRIPT ERROR" in x or "exclusive child" in x or "ABORT" in x)[:2500], flush=True)
