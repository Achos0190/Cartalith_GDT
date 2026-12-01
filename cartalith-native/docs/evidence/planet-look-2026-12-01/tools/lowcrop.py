"""Region lowland crops at fit (planet-look 2026-12-01): richness of a 220 x 220 px crop around each region's `low` cell in its fit frame
(the same flat inland lowland pick the planet rows use), before and after. Usage: python -I lowcrop.py"""
import re, sys, os
import numpy as np
sys.path.insert(0, "C:/cw/pl_tools2")
import richness
LOGS = {"before": ["C:/cw/pl_run_before.txt", "C:/cw/pl_run_before2.txt"], "after3": ["C:/cw/pl_run_after3.txt"]}
import numpy as np
def lows(files):
    out, cur = {}, None
    for f in files:
        for l in open(f, encoding="utf-8", errors="replace"):
            m = re.match(r"WORLD (\d+)_(\d+)_base", l)
            if m: cur = (int(m.group(1)), int(m.group(2)))
            m = re.match(r"\s+low\s+cell \((\d+),(\d+)\)", l)
            if m and cur: out[cur] = (int(m.group(1)), int(m.group(2)))
    return out
res = {}
for tag, files in LOGS.items():
    for (seed, km), (gx, gy) in lows(files).items():
        if km == 40075: continue
        gw, gh = 2048, 1311
        sc = min(946 / gw, 730 / gh)
        x = 372 + (946 - gw * sc) / 2 + (gx + 0.5) * sc
        y = 118 + (730 - gh * sc) / 2 + (gy + 0.5) * sc
        ft = ("before" if seed == 810621 else "before2") if tag == "before" else tag
        p = f"C:/cw/pl_frames2/{ft}/{seed}_{km}_base_fit.png"
        if not os.path.exists(p): continue
        richness.X0, richness.X1 = int(x) - 110, int(x) + 110
        richness.Y0, richness.Y1 = int(y) - 110, int(y) + 110
        m = richness.measure(p)
        if m: res.setdefault((tag, km), []).append(m)
print("| Region lowland crop at fit (n seeds) | colours/10k | tex | locsd | flat% | hue_sd | jump% |\n|---|---|---|---|---|---|---|")
for (tag, km), ms in sorted(res.items()):
    a = np.mean(ms, axis=0)
    print(f"| {km} km, {'after' if tag != 'before' else 'before'} ({len(ms)}) | " + " | ".join(f"{v:.2f}" for v in a[1:]) + " |")

print()
print("| Planet lowland, central 220 x 220 crop | colours/10k | tex | locsd | flat% | hue_sd | jump% |")
print("|---|---|---|---|---|---|---|")
richness.X0, richness.X1, richness.Y0, richness.Y1 = 845 - 110, 845 + 110, 483 - 110, 483 + 110
for view, lab in (("w_eq2400_low", "2.1 km/px"), ("w_eq800_low", "0.70 km/px")):
    for tag in ("before", "after3"):
        ms = []
        for seed in (810621, 912345, 483920, 51203):
            ft = ("before" if seed == 810621 else "before2") if tag == "before" else tag
            p = f"C:/cw/pl_frames2/{ft}/{seed}_40075_base_{view}.png"
            if os.path.exists(p):
                m = richness.measure(p)
                if m: ms.append(m)
        if ms:
            a = np.mean(ms, axis=0)
            print(f"| 40 075 km at {lab}, {'before' if tag == 'before' else 'after'} ({len(ms)}) | " + " | ".join(f"{v:.2f}" for v in a[1:]) + " |")
