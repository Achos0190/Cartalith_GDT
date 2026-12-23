"""run.py <copy> <forms> <legs>: _closebutton_probe through (a copy of) run_probe.py, in turn."""
import importlib.util, os, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clb_run"); sp = importlib.util.spec_from_file_location("rp", S / "run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
c, forms, legs = sys.argv[1], sys.argv[2].split(","), sys.argv[3].split(","); rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = str(S / c / "godot-project"); rp.BASE = S / ("out_" + c); rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"; os.environ["RAYON_NUM_THREADS"] = "3"
for f in ("_closebutton_probe.gd", "_closebutton_probe.tscn", "_closebutton_verify_probe.gd", "_closebutton_verify_probe.tscn", "_closebutton_recheck_probe.gd", "_closebutton_recheck_probe.tscn"): shutil.copy(rp.NATIVE / "godot-project" / f, S / c / "godot-project" / f)
for l in legs:
    v = l[:2] in ("v:", "r:"); L = l.replace(":", "-")   # v:<leg>, r:<leg> = a leg of the checker's first and second probe
    rp.PROBES["closebutton"] = dict(scene={"v:": "_closebutton_verify_probe.tscn", "r:": "_closebutton_recheck_probe.tscn"}[l[:2]] if v else "_closebutton_probe.tscn", kind="res", out=None, extra=["--vleg" if v else "--leg", l[2:] if v else l], forms=forms)
    for f in forms:
        r = rp.run("closebutton", f, L, 1000); t = (rp.BASE / "logs" / f"closebutton_{f}_{L}.log").read_text("utf-8", "replace").splitlines()
        print("  ", [x for x in t if x.startswith("RESULT")]); print("\n".join("   " + x for x in t if x.startswith("MEAS") or "FAIL " in x or "SCRIPT ERROR" in x or "exclusive child" in x or "ABORT" in x)[:6000], flush=True)
