import sys, pathlib; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv
shv.FORMS["desktop"] = []
def go(c, tag):
    out = shv.T / f"mine/{c}_fx15_desktop_{tag}"
    rc, t = shv.go(c, "desktop", "fx15", head=True, tag=tag, script="_fx15_probe.gd", user=["--out", "C:/cw/shv/chk", "--legs", "C"], quiet=True, timeout=1500)
    print("FX15", tag, rc, "\n".join(l[:260] for l in t.splitlines() if "FX15" in l or "SCRIPT ERROR" in l), flush=True)
p = pathlib.Path("C:/cw/shv/fxm/godot-project/shell/overlay_adjust.gd")
go("fxm", "ctl")
raw = p.read_bytes(); a = b"if a <= 0.04045 else"; assert raw.count(a) == 1
try:
    p.write_bytes(raw.replace(a, b"if a <= 0.03928 else")); go("fxm", "m5")
finally: p.write_bytes(raw)
print("FX15 DONE")
