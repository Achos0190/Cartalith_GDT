"""g2 experiment: is `after_generate`'s second map state the stale slot?  Two variants on the scratch copy, slot forced shown / hidden across the generate, poll stopped."""
import sys, pathlib
sys.path.insert(0, "C:/cw/fx12b/cartalith-native/tools"); sys.dont_write_bytecode = True
import run_probe as r
def _take(owner):   # same lock, same rule (wait while held); polls every 0.3 s instead of 5 so a neighbour's back-to-back runs do not starve this lane
    import time
    while True:
        try:
            r.LOCK.mkdir(); (r.LOCK / "owner").write_text(owner); return
        except FileExistsError: time.sleep(0.3)
r.take_lock = _take
P = pathlib.Path("C:/cw/fx12bm/godot-project"); r.PROJ = str(P); r.BASE = pathlib.Path("C:/cw/fx12b_mout"); r.SCRATCH = pathlib.Path("C:/cw/fx12b_scr")
p = P / "_factionhub_probe.gd"; raw = p.read_bytes()
old = b'\t_bridge.generate({\r\n\t\t"seed": 71123,'
assert raw.count(old) == 1
show = b'\t_app._stale_timer.stop()\r\n\t_app.set_status("stale", "stale: forced", "stale")\r\n\t_app._stale_recompute.visible = true\r\n'
hide = b'\t_app._stale_timer.stop()\r\n\t_app.set_status("stale", "", "text_faint")\r\n\t_app._stale_recompute.visible = false\r\n'
info = b'\tprint("FACTIONHUB info SHOT %s arriving'
assert raw.count(info) == 1
try:
    for name, ins in (("shown", show), ("hidden", hide)):
        for form in ("desktop", "tablet"):
            t = raw.replace(old, ins + b'\tawait _frames(6)\r\n' + old).replace(info, b'\tprint("G2 ", tag, " host=", _app.viewport.size, " slot=", (_app._status_labels["stale"] as Label).text)\r\n' + info)
            p.write_bytes(t)
            r.run("factionhub", form, "g2_" + name, 900)
            for l in (r.BASE / "logs" / f"factionhub_{form}_g2_{name}.log").read_text(errors="replace").splitlines():
                if "after_generate" in l and ("G2" in l or "info SHOT" in l): print(name, form, l, flush=True)
finally:
    p.write_bytes(raw)
print("G2 DONE")
