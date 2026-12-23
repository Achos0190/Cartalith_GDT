"""The builder's own probe in the merged tree: runm.py <forms> <legs>."""
import importlib.util, os, pathlib, shutil, sys
S = pathlib.Path("C:/cw/clbv_run"); sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = str(S / "merged/godot-project"); rp.BASE = S / "out_merged"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"; os.environ["RAYON_NUM_THREADS"] = "3"
for l in sys.argv[2].split(","):
    rp.PROBES["closebutton"] = dict(scene="_closebutton_probe.tscn", kind="res", out=None, extra=["--leg", l], forms=[])
    for f in sys.argv[1].split(","):
        rp.run("closebutton", f, l, 1000); t = (rp.BASE / "logs" / f"closebutton_{f}_{l}.log").read_text("utf-8", "replace").splitlines()
        print("  ", [x for x in t if x.startswith("RESULT")]); print("\n".join("   " + x for x in t if "FAIL " in x or "SCRIPT ERROR" in x or "exclusive child" in x or "ABORT" in x)[:2500], flush=True)
