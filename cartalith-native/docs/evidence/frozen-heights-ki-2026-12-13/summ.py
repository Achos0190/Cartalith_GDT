"""Seed-mean tables from `peak_refit_harness::measure_frozen_ki`'s KI and GAIN rows (Ruling KI).

Usage: python -I summ.py <rows.txt> [<rows.txt> ...]
Per width and arm: frozen land % (seed mean) and its excess over the `ii` arm (ratio of seed means, and the per-seed
range); frozen at and above 3 km; lowland mean temperature; desert and savanna % of land and the share of the way from
the `ij` arm to the `ii` arm (ratio of seed means, as Ruling IL's table); median land; lake cells against `off`
(ratio of sums) and per seed; the plateau bar; the skirt slope p50/p95; land share. Then the GAIN rows' means.
"""
import re
import sys
from collections import defaultdict

KI = re.compile(r"^.*?KI seed (\d+) km ([\d.]+) arm (\S+): (.*)$")
GAIN = re.compile(r"^GAIN seed (\d+) km ([\d.]+) arm (\S+) vs ii: (.*)$")
NUM = lambda key, s: float(re.search(rf"{key} (-?[\d.]+|NaN)", s).group(1))

rows = defaultdict(dict)  # (width, arm) -> seed -> dict
gains = defaultdict(dict)
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8", errors="replace"):
        line = line.strip()
        m = KI.match(line)
        if m:
            seed, km, arm, rest = m.groups()
            d = {k: NUM(k, rest) for k in ["frozen_land", "F3000", "L_T", "L_frozen", "sea_T", "desert", "savanna", "trop",
                                            "boreal", "tundra", "ice", "lake_cells", "lakes", "plat", "still", "median_m",
                                            "mean_m", "land", "peak"]}
            sk = re.search(r"skirt p50 (\S+) p95 (\S+)", rest)
            d["sk50"], d["sk95"] = float(sk.group(1)), float(sk.group(2))
            d["bands"] = re.search(r"bands land%/frozen% (.*)$", rest).group(1)
            rows[(float(km), arm)][int(seed)] = d
            continue
        m = GAIN.match(line)
        if m:
            seed, km, arm, rest = m.groups()
            gains[(float(km), arm)][int(seed)] = rest

widths = sorted({w for w, _ in rows})
arms = []
for _, a in rows:
    if a not in arms:
        arms.append(a)
mean = lambda v: sum(v) / len(v) if v else float("nan")
for w in widths:
    print(f"== {w:.0f} km ==")
    base = lambda name: next((a for a in arms if a.split("/")[0] == name and (w, a) in rows), None)
    ii, ij, off = base("ii"), base("ij"), base("off")
    for a in arms:
        r = rows.get((w, a))
        if not r:
            continue
        seeds = sorted(r)
        f = mean([r[s]["frozen_land"] for s in seeds])
        line = f"{a:28s} frozen {f:6.2f}"
        if ii and (w, ii) in rows:
            fi = mean([rows[(w, ii)][s]["frozen_land"] for s in seeds])
            per = [100 * (r[s]["frozen_land"] / rows[(w, ii)][s]["frozen_land"] - 1) for s in seeds]
            line += f" ({100 * (f / fi - 1):+5.1f}% of ii; per seed {min(per):+.0f}..{max(per):+.0f})"
        line += f" F3000 {mean([r[s]['F3000'] for s in seeds]):5.1f} L_T {mean([r[s]['L_T'] for s in seeds]):5.2f} ({min(r[s]['L_T'] for s in seeds):.1f}..{max(r[s]['L_T'] for s in seeds):.1f})"
        de, sa = mean([r[s]["desert"] for s in seeds]), mean([r[s]["savanna"] for s in seeds])
        line += f" desert {de:5.2f} savanna {sa:4.2f}"
        if ii and ij and (w, ii) in rows and (w, ij) in rows:
            way = lambda k, v: 100 * (v - mean([rows[(w, ij)][s][k] for s in seeds])) / (mean([rows[(w, ii)][s][k] for s in seeds]) - mean([rows[(w, ij)][s][k] for s in seeds]))
            line += f" way d/s {way('desert', de):3.0f}/{way('savanna', sa):3.0f}%"
        line += f" trop {mean([r[s]['trop'] for s in seeds]):5.2f} median {mean([r[s]['median_m'] for s in seeds]):5.0f} sea_T {mean([r[s]['sea_T'] for s in seeds]):5.2f}"
        if off and (w, off) in rows:
            lo = sum(rows[(w, off)][s]["lake_cells"] for s in seeds)
            la = sum(r[s]["lake_cells"] for s in seeds)
            line += f" lakes {la / max(lo, 1):.2f} of off"
        line += f" plat {min(r[s]['plat'] for s in seeds):.3f} still {min(r[s]['still'] for s in seeds):.1f}"
        line += f" skirt {mean([r[s]['sk50'] for s in seeds]):.0f}/{mean([r[s]['sk95'] for s in seeds]):.0f} land {mean([r[s]['land'] for s in seeds]):.2f}"
        print(line)
    print("  lake cells per seed: " + "; ".join(
        f"{s}: " + " ".join(f"{a}={rows[(w, a)][s]['lake_cells']:.0f}" for a in arms if (w, a) in rows and s in rows[(w, a)])
        for s in sorted(next(iter(v for (ww, _), v in rows.items() if ww == w)))))
    print("  frozen per seed: " + "; ".join(
        f"{s}: " + " ".join(f"{a}={rows[(w, a)][s]['frozen_land']:.2f}" for a in arms if (w, a) in rows and s in rows[(w, a)])
        for s in sorted(next(iter(v for (ww, _), v in rows.items() if ww == w)))))
    for a in arms:
        g = gains.get((w, a))
        if g:
            for s in sorted(g):
                print(f"  GAIN {a} {s}: {g[s]}")
