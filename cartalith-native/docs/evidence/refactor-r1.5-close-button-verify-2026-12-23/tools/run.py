"""run.py <copy path> <tag> <forms> <vleg> [extra...]: one leg of _closebutton_verify_probe per form, through the builder's run_probe.py."""
import importlib.util, os, pathlib, shutil, sys, time
S = pathlib.Path("C:/cw/clbv_run")
sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
copy, tag, forms, leg, extra = sys.argv[1], sys.argv[2], sys.argv[3].split(","), sys.argv[4], sys.argv[5:]
rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); P = pathlib.Path(copy) / "godot-project"; rp.PROJ = str(P)
rp.BASE = S / "out"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr" / tag; os.environ["RAYON_NUM_THREADS"] = "3"
for f in ("_closebutton_verify_probe.gd", "_closebutton_verify_probe.tscn", "_closebutton_probe.gd"):
    shutil.copy(rp.NATIVE / "godot-project" / f, P / f)
k = f"cbv-{leg}"
rp.PROBES[k] = dict(scene="_closebutton_verify_probe.tscn", kind="res", out=None, extra=["--vleg", leg] + extra, forms=forms)
for f in forms:
    rp.run(k, f, tag, 700)
    end = time.time()
    t = (rp.BASE / "logs" / f"{k}_{f}_{tag}.log").read_text("utf-8", "replace").splitlines()
    keep = [x for x in t if x.startswith(("MEAS", "RESULT", "   from", "   to", "CLOSEBTN pressing")) or "FAIL " in x or "SCRIPT ERROR" in x
            or "Parse Error" in x or "exclusive child" in x or "Attempting" in x]
    print("\n".join("  " + x[:420] for x in keep), "\n   ended", round(end, 1), flush=True)
