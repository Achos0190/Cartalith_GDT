"""One more e1 mutant, judged by the lane's own input probe: the scroller swallows the strokes."""
import sys; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv, pathlib
p = pathlib.Path("C:/cw/shv/mut/godot-project/shell/stylus_tester.gd"); raw = p.read_bytes(); a = b"	_scroll.follow_focus = true"; assert raw.count(a) == 1
def go(tag):
    rc, t = shv.go("mut", "desktop", "fx12p", tag=tag, user=["--only", "e1"], scene="_fx12p_probe.tscn", quiet=True, timeout=300)
    print(tag, rc, [l[:200] for l in t.splitlines() if "FX12P FAIL" in l or "RESULT" in l][:4], flush=True)
go("ctl")
try: p.write_bytes(raw.replace(a, a + b"\r\n	_scroll.mouse_filter = Control.MOUSE_FILTER_STOP" if b"\r\n" in raw else a + b"\n	_scroll.mouse_filter = Control.MOUSE_FILTER_STOP")); go("swallow")
finally: p.write_bytes(raw)
