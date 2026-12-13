"""Measure the port's dumped region worlds with measure.py; the axis is every collision margin of 24+ points."""
import sys, os, json, glob, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, measure
out = sys.argv[1]; pat = sys.argv[2] if len(sys.argv) > 2 else "region800_*"
rows = []
for js in sorted(glob.glob(os.path.join(dem.FIELDS, pat + ".json"))):
    stem = os.path.basename(js)[:-5]
    h, meta = dem.port(stem)
    res = meta["km"] / meta["gw"]
    axes = [pl for pl in meta["collision"] if len(pl) >= 24]
    m, _ = measure.measure(h, res, axes, stem)
    rows.append(m); print(json.dumps(m), flush=True)
json.dump(rows, open(os.path.join(out, f"port_metrics_{pat.strip('*_')}.json"), "w"), indent=1)
