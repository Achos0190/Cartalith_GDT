"""batch.py <root> <tag> <outroot> <probe:form> ... : runs run_probe.run for each cell; adds three probes the committed table does not carry."""
import sys, pathlib
sys.path.insert(0, "C:/cw/fx12b/cartalith-native/tools"); sys.dont_write_bytecode = True
import run_probe as r
def _take(owner):   # same lock, same rule (wait while held); polls every 0.02 s instead of 5 so a neighbour's back-to-back runs do not starve this lane
    import time
    while True:
        try:
            r.LOCK.mkdir(); (r.LOCK / "owner").write_text(owner); return
        except OSError: time.sleep(0.02)   # exists, or (Windows) is being removed this instant
r.take_lock = _take
root, tag, out = sys.argv[1:4]
r.PROJ = root + "/godot-project"; r.BASE = pathlib.Path(out); r.BASE.mkdir(parents=True, exist_ok=True); r.SCRATCH = pathlib.Path("C:/cw/fx12b_scr")
r.PROBES["claimsabsent"] = dict(scene="_claimsabsent_probe.tscn", kind="res", out=None, extra=[])
r.PROBES["polity"] = dict(scene="_polity_probe.tscn", kind="res", out="--shots", extra=[])
r.PROBES["terrmissing"] = dict(script="_terrmissing_probe.gd", kind="headless", out=None, extra=[])
for c in sys.argv[4:]:
    p, f = c.split(":")
    x = r.run(p, f, tag, 1800)
    import time; time.sleep(6)   # let a neighbour that polls every 5 s take the lock between two of ours
    for l in x["fail_lines"][:12]: print("     ", l[:260], flush=True)
print("BATCH DONE", flush=True)
