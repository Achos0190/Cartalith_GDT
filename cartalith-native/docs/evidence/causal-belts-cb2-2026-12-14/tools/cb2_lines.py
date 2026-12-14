"""CB-2's margin lines, read from the `mrb_belts` harness's logs (the `margin a-b upper u: v .. cm/yr, L_s .. km,
summit .. m, crest .. m, mean crest .. m, N cells` lines the c0 arm prints).

- **CB-C2 (a)**: per planet world, Spearman rho of each margin's convergence `v` against its mean crest (the crest after
  the culminations, the ends and the coast plunge, averaged over the margin's cells), over the margins with 20 cells or
  more (a margin of a few cells has no mean worth ranking). Bar: at least 0.7 (study section 11.5, a judgement).
- **CB-C4 (b)**: for every pair printed by two worlds of one seed (a 3 200 km window and the planet, or two windows),
  whether `v`, `L_s` and the summit are equal as printed.

Usage: python -I cb2_lines.py <log> [<log> ...]"""
import re, sys
from collections import defaultdict
from scipy.stats import spearmanr

LINE = re.compile(r"MRB (\S+) s(\d+) (\S+): margin (\d+)-(\d+) upper (\d+): v ([\d.]+) cm/yr, L_s ([\d.]+) km, "
                  r"summit ([\d.]+) m, crest ([\d.]+) m, mean crest ([\d.]+) m, (\d+) cells")
MIN_CELLS = 20

by = defaultdict(dict)
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8", errors="replace"):
        m = LINE.search(line)
        if m:
            world, seed, arm, a, b, up, v, ls, summit, crest, mean, cells = m.groups()
            by[(world, int(seed))][(int(a), int(b))] = dict(v=float(v), ls=float(ls), summit=float(summit),
                                                           crest=float(crest), mean=float(mean), cells=int(cells))

print("CB-C2 (a): convergence against mean crest, margins of %d cells or more" % MIN_CELLS)
for (world, seed), ms in sorted(by.items()):
    sel = [m for m in ms.values() if m["cells"] >= MIN_CELLS]
    if len(sel) < 3:
        print(f"  {world} s{seed}: {len(sel)} margins, too few to rank")
        continue
    rho = spearmanr([m["v"] for m in sel], [m["mean"] for m in sel]).statistic
    rho_c = spearmanr([m["v"] for m in sel], [m["crest"] for m in sel]).statistic
    print(f"  {world} s{seed}: {len(sel)} margins, rho(v, mean crest) {rho:.3f}, rho(v, crest target) {rho_c:.3f}")

print("CB-C4 (b): pairs printed by two worlds of one seed")
seeds = defaultdict(list)
for (world, seed) in by:
    seeds[seed].append(world)
for seed, worlds in sorted(seeds.items()):
    for i in range(len(worlds)):
        for j in range(i + 1, len(worlds)):
            a, b = by[(worlds[i], seed)], by[(worlds[j], seed)]
            shared = sorted(set(a) & set(b))
            same = [p for p in shared if all(a[p][k] == b[p][k] for k in ("v", "ls", "summit"))]
            ls_same = [p for p in shared if a[p]["ls"] == b[p]["ls"]]
            print(f"  s{seed} {worlds[i]} / {worlds[j]}: {len(shared)} shared pairs, {len(same)} with v, L_s and summit "
                  f"equal, {len(ls_same)} with L_s equal")
            for p in shared:
                if p not in same:
                    print(f"    {p}: v {a[p]['v']} / {b[p]['v']}, L_s {a[p]['ls']} / {b[p]['ls']}, "
                          f"summit {a[p]['summit']} / {b[p]['summit']}")
