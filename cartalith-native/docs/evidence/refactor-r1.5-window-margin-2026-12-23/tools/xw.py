"""x.py <tag> <forms> <legs>: the close button's probes on the merged project copy, in the real main window, one process a leg.
A leg is `<name>` (_closebutton_probe), `v:<name>`, `r:<name>` (its checker's two probes) or `m:<name>` (_shellmerge_x_probe)."""
import importlib.util, os, pathlib, shutil, sys, time
S = pathlib.Path("C:/cw/vm_scr"); sp = importlib.util.spec_from_file_location("rp", "C:/cw/clb_run/run_probe.py"); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp)
W = pathlib.Path("C:/cw/fx08c/cartalith-native"); P = pathlib.Path(os.environ.get("VM_PROJ", "C:/cw/vm_run/cartalith-native/godot-project")); rp.NATIVE = W; rp.PROJ = str(P)
rp.BASE = S / "out"; rp.BASE.mkdir(exist_ok=True); rp.SCRATCH = S / "scr"; os.environ["RAYON_NUM_THREADS"] = "3"
def take(owner):   # as in the FX-08c lane's win1.py: a 5 s wait never gets in between another lane's runs
    while True:
        try: rp.LOCK.mkdir(); (rp.LOCK / "owner").write_text(owner); return
        except (FileExistsError, PermissionError): time.sleep(0.3)
rp.take_lock = take
for f in (W / "docs/evidence/refactor-r1.5-shell-merge-2026-12-23/tools").glob("_shellmerge*"): shutil.copy(f, P)
tag, forms, legs = sys.argv[1], sys.argv[2].split(","), sys.argv[3].split(",")
for l in legs:
    pre, name = l.split(":") if ":" in l else ("", l)
    k = f"cb-{pre}{name}"; xt = ["--shots", os.environ["SHOTS"]] if os.environ.get("SHOTS") else []
    rp.PROBES[k] = dict(scene={"": "_closebutton_probe.tscn", "v": "_closebutton_verify_probe.tscn", "r": "_closebutton_recheck_probe.tscn", "m": "_shellmerge_x_probe.tscn", "f": "_window_frame_probe.tscn"}[pre], kind="res", out=None, extra=xt if pre == "f" else ["--vleg" if pre else "--leg", name] + xt, forms=forms)
    for f in forms:
        time.sleep(2)   # so that another lane's run gets in between
        rp.run(k, f, tag, 700); t = (rp.BASE / "logs" / f"{k}_{f}_{tag}.log").read_text("utf-8", "replace").splitlines()
        print(f"## {l} {f}: " + " ".join(x for x in t if x.startswith("RESULT"))); print("\n".join("   " + x[:420] for x in t if x.startswith("MEAS") or "FAIL " in x or "SCRIPT ERROR" in x or "Parse Error" in x or "exclusive child" in x or "ABORT" in x)[:60000], flush=True)
