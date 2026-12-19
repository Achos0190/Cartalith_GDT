"""The tables of this folder's README from the JSON lines of `cb6f.py` and `hov.py real`.

    python table.py pool <jsonl>...     # per arm, pooled over worlds and draws: the comb by every reading, folds, basins
    python table.py flanks <jsonl>...   # every flank of every world: outlets, R2, mean, worst8, Hovius; before and after

Comb thresholds: CB-R2 as written (n >= 8 outlets, over 2.23); `mean` over 2.50, the top of the nine real flanks read
by the same code (results/real_flanks.jsonl); Hovius over 1.86, the top of the five real flanks it can read.
"""
import json
import sys
from collections import defaultdict

import numpy as np

MEAN_TOP, HOV_TOP, R2_TOP = 2.50, 1.86, 2.23


def load(files):
    """Every JSON line of the files."""
    rows = []
    for f in files:
        for line in open(f):
            if line.startswith("{"):
                rows.append(json.loads(line))
    return rows


def q(v, p):
    """A percentile, rounded; None for no values (never a plausible 0)."""
    return round(float(np.percentile(v, p)), 2) if len(v) else None


def pool(rows):
    """Per arm, every flank of every world and draw pooled: the comb by each reading, the folds, basins and RMS."""
    by = defaultdict(list)
    for r in rows:
        name, _, rest = r["arm"].partition("_")
        eroded = r["arm"].endswith("~e")
        by[name.replace("~e", "") + ("~e" if eroded else "")].append(r)
    print("| arm | surfaces | R2 bar: over / judged | mean over 2.50 / read | mean p50 / p90 | worst8 p90 | Hovius over 1.86 / read | Hovius p50 / p90 | bare flanks: mean over / read | coherence | ridge width p50 | spacing p50 | R4 max | RMS outside |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for arm, rs in sorted(by.items()):
        fl = [v for r in rs for v in r["R2"].values()]
        judged = [v for v in fl if v[0] >= 8]
        means = [v[2] for v in fl]
        w8 = [v[3] for v in fl]
        bare = [v for v in fl if v[4] < 0.5]
        hv = [v[1] for r in rs for v in r["hov"].values() if v[1] is not None]
        coh = [r["coh"] for r in rs if r.get("coh") is not None]
        wid = [r["wid"][1] for r in rs if r.get("wid")]
        sp = [r["spacing"][1] for r in rs if r.get("spacing")]
        print(f"| {arm} | {len(rs)} | {sum(v[1] > R2_TOP for v in judged)} / {len(judged)} | {sum(m > MEAN_TOP for m in means)} / {len(means)} | {q(means, 50)} / {q(means, 90)} | {q(w8, 90)} | "
              f"{sum(h > HOV_TOP for h in hv)} / {len(hv)} | {q(hv, 50)} / {q(hv, 90)} | {sum(v[2] > MEAN_TOP for v in bare)} / {len(bare)} | {q(coh, 50)} | {q(wid, 50)} | {q(sp, 50)} | "
              f"{max(r['R4'] for r in rs)} | {q([r['rms_out'] for r in rs], 50)} |")


def flanks(rows):
    """Every flank of every world, one column an arm: big outlets, R2 / mean / worst8, and Hovius."""
    arms = sorted({r["arm"] for r in rows})
    print("| world | flank | folded | " + " | ".join(arms) + " |")
    print("|---|---|---|" + "---|" * len(arms))
    worlds = sorted({r["world"] for r in rows})
    for w in worlds:
        here = {r["arm"]: r for r in rows if r["world"] == w}
        keys = sorted({k for r in here.values() for k in list(r["R2"]) + list(r["hov"])})
        for k in keys:
            folded = next((r["R2"][k][4] for r in here.values() if k in r["R2"]), None)
            cells = []
            for a in arms:
                r2 = here.get(a, {}).get("R2", {}).get(k)
                hv = here.get(a, {}).get("hov", {}).get(k)
                cells.append((f"{r2[0]}: {r2[1]} / {r2[2]} / {r2[3]}" if r2 else "under 3") + (f"; H {hv[1]}" if hv and hv[1] is not None else ""))
            print(f"| {w} | {k} | {folded} | " + " | ".join(cells) + " |")


def worlds(rows, a="new", b="new+wide+lic"):
    """One row per number, one column per world: arm `a` -> arm `b` (first draws), before erosion and after."""
    ws = sorted({r["world"] for r in rows})
    get = {(r["world"], r["arm"]): r for r in rows}
    def cell(w, key, f):
        x, y = get.get((w, a)), get.get((w, b))
        return f"{f(x) if x else '-'} -> {f(y) if y else '-'}"
    items = [("Closed basins, CB-R4", "", lambda r: r["R4"]), ("Big rivers at the front per 100 km", "", lambda r: r["R1_front"]),
             ("Streams along strike, share", "", lambda r: r.get("along")), ("Junction angle", "", lambda r: r.get("angle")),
             ("Water reaching a big river inside the belt", "", lambda r: r.get("gathered")), ("Coherence", "", lambda r: r.get("coh")),
             ("Ridge length p50/p90", "", lambda r: r["len"] and f"{r['len'][1]:.0f}/{r['len'][2]:.0f}"),
             ("Ridge width p50/p90", "", lambda r: r["wid"] and f"{r['wid'][1]}/{r['wid'][2]:.0f}"),
             ("Ridge height p50", "", lambda r: r["hgt"] and r["hgt"][1]), ("Ridge spacing p50", "", lambda r: r.get("spacing") and r["spacing"][1]),
             ("RMS outside the belts", "", lambda r: r["rms_out"])]
    print("| | " + " | ".join(ws) + " |")
    print("|---|" + "---|" * len(ws))
    for name, _, f in items:
        print(f"| {name} | " + " | ".join(cell(w, name, f) for w in ws) + " |")
    a, b = a + "~e", b + "~e"
    for name, _, f in items:
        if name in ("Water reaching a big river inside the belt", "Coherence"):
            print(f"| {name}, after the stand-in | " + " | ".join(cell(w, name, f) for w in ws) + " |")


if __name__ == "__main__":
    {"pool": pool, "flanks": flanks, "worlds": worlds}[sys.argv[1]](load(sys.argv[2:]))
