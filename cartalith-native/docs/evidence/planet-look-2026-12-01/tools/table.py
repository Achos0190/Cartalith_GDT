"""Before/after richness table and pixel deltas for the planet look (2026-12-01). Usage: python -I table.py"""
import sys, glob, os
import numpy as np
from PIL import Image
sys.path.insert(0, "C:/cw/pl_tools2")
import richness
SEEDS = [810621, 912345, 483920, 51203]
def path(tag, seed, km, view):
    return f"C:/cw/pl_frames2/{tag}/{seed}_{km}_base_{view}.png"
def before_tag(seed):
    return "before" if seed == 810621 else "before2"
def after_tag(seed):
    return "after3"
ROWS = [("800 km, fit", 800, "fit"), ("2 400 km, fit", 2400, "fit"), ("40 075 km, fit", 40075, "fit"),
        ("40 075 km lowland at 2.1 km/px (a 2 400 km fit's)", 40075, "w_eq2400_low"), ("40 075 km lowland at 0.70 km/px (an 800 km fit's)", 40075, "w_eq800_low"),
        ("40 075 km, x7.4 about the peak", 40075, "k7p4"), ("40 075 km, x16.7 about the peak", 40075, "k16p7"),
        ("800 km, x7.4 lowland", 800, "low_k7p4"), ("2 400 km, x7.4 lowland", 2400, "low_k7p4")]
cols = ["land%", "colours/10k", "tex", "locsd", "flat%", "hue_sd", "jump%"]
def mean_rows(tagf, km, view):
    ms = []
    for s in SEEDS:
        p = path(tagf(s), s, km, view)
        if os.path.exists(p):
            m = richness.measure(p)
            if m: ms.append(m)
    return (np.mean(ms, axis=0), len(ms)) if ms else (None, 0)
print("| View | n | " + " | ".join(cols[1:]) + " |")
print("|---|---|" + "---|" * (len(cols) - 1))
for label, km, view in ROWS:
    for nm, tf in (("before", before_tag), ("after", after_tag)):
        m, n = mean_rows(tf, km, view)
        if m is None: continue
        print(f"| {label} ({nm}) | {n} | " + " | ".join(f"{v:.2f}" for v in m[1:]) + " |")
print()
print("Pixel deltas (share of the map area where any channel moves by more than 8, before -> after, per seed):")
X0, X1, Y0, Y1 = richness.X0, richness.X1, richness.Y0, richness.Y1
for km in (800, 2400, 40075):
    for view in ("fit", "k3p3", "k7p4", "k16p7", "low_k7p4"):
        vals = []
        for s in SEEDS:
            a, b = path(before_tag(s), s, km, view), path(after_tag(s), s, km, view)
            if os.path.exists(a) and os.path.exists(b):
                A = np.asarray(Image.open(a).convert("RGB"), dtype=np.int32)[Y0:Y1, X0:X1]
                B = np.asarray(Image.open(b).convert("RGB"), dtype=np.int32)[Y0:Y1, X0:X1]
                vals.append((np.abs(A - B).max(axis=2) > 8).mean() * 100)
        if vals: print(f"  {km} km {view}: " + ", ".join(f"{v:.1f}%" for v in vals))
