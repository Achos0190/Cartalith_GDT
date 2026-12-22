"""Pools c5_age_census' per-volcano lines (C5E) over all worlds, by kind and age, ageing off against on.

Medians over volcanoes at least 2.5 cells in radius. A dash is a group with no reading, never a zero.
Run: python -I pool.py <census.txt>
"""
import sys
from collections import defaultdict
from statistics import median

BANDS = [("<10 000", 0, 1e4), ("10-100 000", 1e4, 1e5), ("100-500 000", 1e5, 5e5), (">500 000", 5e5, 1e12)]
rows = defaultdict(lambda: defaultdict(list))
for line in open(sys.argv[1], encoding="utf-8"):
    f = line.split()
    if "C5E" not in f:
        continue
    world, arm, _, kind, dep, years, r, stamped, h, hw, open_, ring = f[f.index("C5E") + 1:]
    if world.endswith("_planet") or float(r) < 2.5:
        continue
    num = lambda s: None if s == "-" else float(s)
    name = "caldera" if (kind, dep) == ("strato", "wide") else kind
    band = next(b for b, lo, hi in BANDS if lo <= float(years) < hi)
    rows[(name, band)][arm].append((num(stamped), num(h), num(hw), num(open_), num(ring)))
cols = ["stamped m", "final m", "H/W", "open m", "ring m"]
print(f"{'kind':<13}{'years':<13}{'n':>4}  " + "  ".join(f"{c + ' off>on':>20}" for c in cols))
for name in ["cinder", "strato", "caldera", "shield", "dome", "maar", "supervolcano"]:
    for band, _, _ in BANDS:
        g = rows.get((name, band))
        if not g:
            continue
        out = []
        for c in range(5):
            m = []
            for arm in ("off", "on"):
                v = [t[c] for t in g[arm] if t[c] is not None]
                m.append("-" if not v else f"{median(v):.3f}" if c == 2 else f"{median(v):.0f}")
            out.append(f"{m[0] + ' > ' + m[1]:>20}")
        print(f"{name:<13}{band:<13}{len(g['on']):>4}  " + "  ".join(out))
