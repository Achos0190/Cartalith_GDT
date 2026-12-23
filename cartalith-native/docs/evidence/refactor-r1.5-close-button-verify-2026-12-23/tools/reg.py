"""reg.py <copy path> <tag> <probe:form>...: neighbouring probes on one tree, output kept apart from the builder's."""
import importlib.util, os, pathlib, sys
S = pathlib.Path("C:/cw/clbv_run"); sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
c, tag, only = sys.argv[1], sys.argv[2], sys.argv[3:]
rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = c + "/godot-project"; rp.BASE = S / ("reg_" + tag); rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr_reg"; os.environ["RAYON_NUM_THREADS"] = "3"
def add(k, kind, forms, extra=()): rp.PROBES[k] = dict(scene=f"_{k}_probe.tscn", kind=kind, out=None, extra=list(extra), forms=forms)
add("backnav", "res", ["desktop", "phone"]); add("busysync", "vp", ["desktop"]); add("menuwire", "res", ["desktop"]); add("exitbuttons", "res", ["desktop"]); add("asstfix", "vp", ["tablet", "phone"]); add("popdlg", "res", ["desktop"], ["--form", "desktop"]); add("popout_roster", "res", ["desktop"]); add("ms1swap", "res", ["desktop"])
for pf in only:
    p, f = pf.split(":"); rp.run(p, f, "", 900); t = (rp.BASE / "logs" / f"{p}_{f}.log").read_text("utf-8", "replace").splitlines()
    print("\n".join("   " + x[:220] for x in t if ("FAIL" in x and " 0 FAIL" not in x) or "SCRIPT ERROR" in x or "ABORT" in x)[:2500], flush=True)
