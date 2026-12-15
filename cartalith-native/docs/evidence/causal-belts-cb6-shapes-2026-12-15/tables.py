"""The README's tables, from the JSON lines of `read.py`. Reads only; it measures nothing itself.

    python tables.py pool <file>...            # one row per arm, pooled over worlds and random draws
    python tables.py comb <file>...            # the comb alone, on flanks with ridges and on bare ones apart
    python tables.py worlds <file>...          # one row per world and arm
    python tables.py flanks <file>...          # one row per flank and arm, before and after
    python tables.py flank <world> <flank> <file>...     # one flank under every arm (31337's west is region3200_s31337 0-)

A flank's record is `[outlets, R2, mean, worst8, built]`: R2 is CB-R2 as section 11.5 writes it (each outlet's nearest
neighbour), `mean` the same distance over the mean gap between neighbours, `worst8` `mean` over the eight outlets that
stand closest together, `built` the share of the flank where ridges may stand.
"""
import json
import re
import sys
from collections import defaultdict

import numpy as np

LIMIT = 2.23      # CB-R2's upper end, section 11.5
JUDGED = 8        # outlets a flank needs to be judged, section 11.5
BUILT = 0.5       # `pool` reads the comb where ridges may stand on half the flank or more; `comb` reads the rest too, because
                  # a design that takes ridges off a flank must not lose that flank from its own score (judgement)
SHOWN = ("none", "before", "new", "before~e", "new~e")


def load(files):
    """Every reading in `files`, in order. A file also holds `folds.py`'s and `erode.py`'s lines; those are skipped."""
    out = [json.loads(line) for f in files for line in open(f, encoding="utf-8") if '"R2"' in line]
    assert out, "no reading in these files"
    return out


def family(arm):
    """The arm without its random draw: `new_2~e` is `new~e`."""
    return re.sub(r"_\d+", "", arm)


def pool(rows):
    """One row per arm: how many flanks were judged and how many pass, then medians over worlds and draws."""
    arms = defaultdict(list)
    for r in rows:
        arms[family(r["arm"])].append(r)
    print("| arm | readings | flanks judged | over 2.23 | R2 | mean, median / p90 | worst8, median / p90 | outlets a world | CB-R1 at the front"
          " | CB-R4, most | RMS outside, most | along | across | angle | gathered | coherence | length p50 / p90, km | height p50, m | spacing p50, km |")
    print("|" + "---|" * 19)
    for a, R in arms.items():
        F = [v for r in R for v in r["R2"].values() if v[4] >= BUILT and v[0] >= JUDGED]
        med = lambda k, i=None: np.median([r[k] if i is None else r[k][i] for r in R if r.get(k) is not None])  # noqa: E731
        n = sum(v[0] for r in R for v in r["R2"].values() if v[4] >= BUILT) / len(R)
        if F:
            r2, mean, w8 = np.array([v[1:4] for v in F]).T
            comb = f"{np.sum(r2 > LIMIT)} | {np.median(r2):.2f} | {np.median(mean):.2f} / {np.percentile(mean, 90):.2f} | {np.median(w8):.2f} / {np.percentile(w8, 90):.2f}"
        else:
            comb = "- | - | - | -"           # no flank has eight outlets: nothing is judged, and nothing passes
        print(f"| {a} | {len(R)} | {len(F)} | {comb} | {n:.1f} | {med('R1_front'):.2f} | {max(r['R4'] for r in R)} | {max(r['rms_out'] for r in R)}"
              f" | {med('along'):.2f} | {med('across'):.2f} | {med('angle'):.0f} | {med('gathered'):.2f} | {med('coh'):.2f}"
              f" | {med('len', 1):.1f} / {med('len', 2):.0f} | {med('hgt', 1):.0f} | {med('spacing', 1):.1f} |")


def comb(rows):
    """The comb per arm: every judged flank, then those with ridges on half their ground or more, then the bare ones.
    `outlets` counts all rivers of 1 000 km2 or more that leave such flanks, per world, judged or not."""
    arms = defaultdict(list)
    for r in rows:
        arms[family(r["arm"])].append(r)
    print("| arm | flanks | judged | over 2.23 | R2 | mean, median / p90 | worst8, median / p90 | outlets a world |")
    print("|" + "---|" * 8)
    for what, lo, hi in (("all", -1.0, 2.0), ("ridges", BUILT, 2.0), ("bare", -1.0, BUILT)):
        for a, R in arms.items():
            V = [v for r in R for v in r["R2"].values() if lo <= v[4] < hi]
            F = np.array([v[:4] for v in V if v[0] >= JUDGED])
            if len(F):
                print(f"| {a} | {what} | {len(F)} | {np.sum(F[:, 1] > LIMIT)} | {np.median(F[:, 1]):.2f} | {np.median(F[:, 2]):.2f} / {np.percentile(F[:, 2], 90):.2f}"
                      f" | {np.median(F[:, 3]):.2f} / {np.percentile(F[:, 3], 90):.2f} | {sum(v[0] for v in V) / len(R):.1f} |")


def flanks(rows):
    """Outlets, R2, mean and worst8 of each flank of eight outlets or more under any shown arm, side by side.
    `flank.ratios` reads nothing off fewer than three outlets more than 10 km apart; such a cell says "under 3"."""
    by = {(r["world"], r["arm"]): r for r in rows}
    arms = [a for a in SHOWN if any(k[1] == a for k in by)]
    print("| world | flank | built | " + " | ".join(arms) + " |")
    print("|" + "---|" * (3 + len(arms)))
    for w in dict.fromkeys(r["world"] for r in rows):
        have = {a: by[(w, a)]["R2"] for a in arms if (w, a) in by}
        for f in sorted({f for v in have.values() for f in v}):
            if max(v[f][0] for v in have.values() if f in v) >= JUDGED:
                cell = [f"{v[f][0]}: {v[f][1]} / {v[f][2]} / {v[f][3]}" if f in v else "under 3" for v in have.values()]
                print(f"| {w} | {f} | {next(v[f][4] for v in have.values() if f in v)} | " + " | ".join(cell) + " |")


def worlds(rows):
    """Every world bar and pattern number, a row per world and arm."""
    keys = ("R4", "R1_front", "R1", "rms_out", "along", "across", "angle", "gathered", "coh", "ends", "spacing", "len", "wid", "hgt")
    print("| world | arm | " + " | ".join(keys) + " |")
    print("|" + "---|" * (2 + len(keys)))
    for r in rows:
        if r["arm"] in SHOWN:
            txt = [" / ".join(str(x) for x in v) if isinstance(v, list) else str(v) for v in (r.get(k) for k in keys)]
            print(f"| {r['world']} | {r['arm']} | " + " | ".join(txt) + " |")


def flank(rows, world, name):
    """One flank under every arm, each random draw apart."""
    arms = defaultdict(list)
    for r in rows:
        if r["world"] == world and name in r["R2"]:
            arms[family(r["arm"])].append(r["R2"][name])
    print("| arm | outlets | R2 | mean | worst8 |")
    print("|---|---|---|---|---|")
    for a, v in arms.items():
        print(f"| {a} | " + " | ".join(" / ".join(str(x[i]) for x in v) for i in range(4)) + " |")


if __name__ == "__main__":
    what, args = sys.argv[1], sys.argv[2:]
    if what == "flank":
        flank(load(args[2:]), *args[:2])
    else:
        dict(pool=pool, comb=comb, worlds=worlds, flanks=flanks)[what](load(args))
