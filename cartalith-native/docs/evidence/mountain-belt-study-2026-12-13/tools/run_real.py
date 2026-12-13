"""Measure the six real belt windows with measure.py along their hand-placed belt lines (belts.AXES) and write
real_metrics.json; the same code measures the port (run_port.py). Usage: python -I run_real.py <out_dir>"""
import sys, os, json, time, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import belts, measure
out = sys.argv[1]
res = 800 / 2048
rows = []
for name in belts.REAL:
    t = time.time()
    h = np.load(os.path.join(out, f"real_{name}.npy"))
    m, _ = measure.measure(h, res, belts.AXES[name], name)
    m["secs"] = round(time.time() - t, 1)
    rows.append(m); print(json.dumps(m))
json.dump(rows, open(os.path.join(out, "real_metrics.json"), "w"), indent=1)
