"""Measure ablation A and the prototype with measure.py (same code as the real belts and the port)."""
import sys, os, json, math, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import measure
out = sys.argv[1]; res = 800 / 2048
def arc(Rkm, cxk, cyk, dkm):
    pts = []
    for th in np.linspace(-0.4, 0.4, 400):
        x = cxk + (Rkm - dkm) * math.sin(th); y = cyk + (Rkm - dkm) * math.cos(th)
        if 0 <= x <= 800 and 0 <= y <= 512:
            pts.append((x / res, y / res))
    return [pts]
rows = []
for name, axis in (("abl_A1_port800", arc(1700, 400, -1700 + 300, 0)), ("abl_A2_hb125km", arc(1700, 400, -1700 + 300, 0)),
                   ("proto_zagros_type", arc(1700, 400, -1700 + 360, 70)), ("proto_himalaya_type", arc(1700, 400, -1700 + 360, 90))):
    h = np.load(os.path.join(out, name + ".npy"))
    m, _ = measure.measure(h, res, axis, name); rows.append(m); print(json.dumps(m))
json.dump(rows, open(os.path.join(out, "synth_metrics.json"), "w"), indent=1)
