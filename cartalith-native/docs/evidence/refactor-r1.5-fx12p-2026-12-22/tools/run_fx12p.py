"""Run `_fx12p_probe.tscn` on one form through `cartalith-native/tools/run_probe.py`, unmodified (window lock, scratch APPDATA, bound).

  python -I run_fx12p.py <desktop|tablet|phone | probe:form of run_probe.py's table> --proj DIR --out-root DIR --scratch DIR [--tag T] [--scene S.tscn] [-- extra probe args]

It only registers the probe in that module's table, so the shared runner file stays another lane's. Never writes outside --out-root/--scratch.
"""
import importlib.util, pathlib, sys, time

a = sys.argv[1:]
extra = a[a.index("--") + 1:] if "--" in a else []
a = a[:a.index("--")] if "--" in a else a
arg = lambda k, d=None: a[a.index(k) + 1] if k in a else d
spec = importlib.util.spec_from_file_location("run_probe", pathlib.Path(__file__).resolve().parents[4] / "tools" / "run_probe.py")
rp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rp)
rp.PROJ, rp.BASE, rp.SCRATCH = arg("--proj"), pathlib.Path(arg("--out-root")), pathlib.Path(arg("--scratch"))
rp.BASE.mkdir(parents=True, exist_ok=True)


def take_lock(owner):
    """The runner's own take_lock (mkdir plus owner file, wait while held), polled every 0.2 s: at its 5 s a single run never got a turn
    between another lane's back-to-back batch. Never removes a lock."""
    while True:
        try:
            rp.LOCK.mkdir()
            (rp.LOCK / "owner").write_text(owner)
            return
        except FileExistsError:
            time.sleep(0.2)


rp.take_lock = take_lock
rp.PROBES["fx12p"] = dict(scene=arg("--scene", "_fx12p_probe.tscn"), kind="vp", out="--out", extra=extra, forms=["desktop", "tablet", "phone"])
probe, form = a[0].split(":") if ":" in a[0] else ("fx12p", a[0])
r = rp.run(probe, form, arg("--tag", ""), 280 if probe == "fx12p" else 600)
time.sleep(6)   # a waiting lane polls every 5 s: leave it a turn between two runs of a batch
if probe != "fx12p":
    sys.exit(0 if r["verdict"] == "PASS" else 1)
print("\n".join(l for l in (rp.BASE / "logs" / f"fx12p_{a[0]}{'_' + arg('--tag') if arg('--tag') else ''}.log").read_text(errors="replace").splitlines()
                if "FX12P FAIL" in l or "FX12P form" in l or "RESULT" in l or "SCRIPT ERROR" in l or "DIAG" in l))
sys.exit(0 if r["verdict"] == "PASS" else 1)
