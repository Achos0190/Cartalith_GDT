"""win.py <copy> <probe[:leg]>[,..] <forms> [extra user args]: a windowed probe through (a copy of) run_probe.py, scratch APPDATA, window lock per run."""
import importlib.util, os, pathlib, sys
S = pathlib.Path("C:/cw/ssm_run"); sp = importlib.util.spec_from_file_location("rp", S / "run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
c, probes, forms, extra = sys.argv[1], sys.argv[2].split(","), sys.argv[3].split(","), sys.argv[4:]; rp.NATIVE = pathlib.Path("C:/cw/docs/cartalith-native"); rp.PROJ = str(S / c / "godot-project"); rp.BASE = S / ("out_" + c); rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"; os.environ["RAYON_NUM_THREADS"] = "3"
K = {"ms9": ("vpf", []), "closebutton": ("res", ["--leg"]), "closebutton_verify": ("res", ["--vleg"]), "closebutton_recheck": ("res", ["--vleg"]), "popx": ("res", ["--leg"])}
for q in probes:
    p, _, leg = q.partition(":"); kind, flag = K.get(p, ("res", [])); tag = leg.replace(":", "-")
    for f in forms:
        ex = flag + [leg] if leg else []; k2 = kind
        if kind == "vpf": k2 = "plain"; ex = {"desktop": ["--vp", "1600x1000", "--form", "desktop"], "tablet": ["--vp", "1600x1000", "--form", "tablet", "--force-touch", "--density", "1"], "phone": ["--vp", "1080x2340", "--form", "phone", "--force-touch", "--density", "2.625"]}[f]
        if p not in rp.PROBES or p in K: rp.PROBES[p] = dict(scene=f"_{p}_probe.tscn", kind=k2, out=None, extra=ex + extra, forms=forms)
        r = rp.run(p, f, tag, 900); t = (rp.BASE / "logs" / f"{p}_{f}{'_' + tag if tag else ''}.log").read_text("utf-8", "replace").splitlines()
        print("\n".join("   " + x[:300] for x in t if x.startswith(("RESULT", "MEAS")) or ("FAIL" in x and " 0 FAIL" not in x) or "SCRIPT ERROR" in x or "ABORT" in x)[:5000], flush=True)
