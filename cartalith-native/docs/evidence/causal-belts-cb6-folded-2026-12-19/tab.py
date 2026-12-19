"""The tables of this folder's README, from `k6.py`'s JSON lines.

    python tab.py flanks <jsonl>...           # every flank: folded share, round 3's Hovius against the fixed one, per arm
    python tab.py folded <arm> <jsonl>...     # the folded flanks of one arm (and its other draws), before and after erosion
    python tab.py pool <jsonl>...             # per arm: Hovius over 1.86 on folded flanks, coherence, ridge width, spacing, length
    python tab.py worlds <jsonl>...           # per world: round 3's design -> this round's candidate, first draws

A flank is folded when at least half its own ground lies in the zones that carry folds or thrust sheets (round 3's rule,
read on `hk.geometry`'s ground); the others are bare and are CB-8's (Ruling KX (c)). CB-R2 is Hovius's ratio at most 1.86 (Ruling KX (b)).
"""
import json
import sys
from collections import defaultdict

import numpy as np

HOV_TOP, FOLDED = 1.86, 0.5


def load(files):
    """Every JSON line of the files."""
    return [json.loads(l) for f in files for l in open(f) if l.startswith("{")]


def q(v, p):
    """A percentile, rounded; None for no values (never a plausible 0)."""
    return round(float(np.percentile(v, p)), 2) if len(v) else None


def folded_share(r, k):
    """The flank's folded share of its own ground (`k6.py`); None where the flank has none."""
    return r["folded"].get(k)


def flanks(rows):
    """Every flank of every world: folded share; Hovius by round 3's reader -> the fixed one, per arm."""
    arms = sorted({r["arm"] for r in rows})
    print("| world | flank | folded share | " + " | ".join(arms) + " |")
    print("|---|---|---|" + "---|" * len(arms))
    for w in sorted({r["world"] for r in rows}):
        here = {r["arm"]: r for r in rows if r["world"] == w}
        for k in sorted({k for r in here.values() for k in list(r["hov"]) + list(r["hk"])}):
            fs = next((folded_share(r, k) for r in here.values() if folded_share(r, k) is not None), None)
            cells = []
            for a in arms:
                o, n = here.get(a, {}).get("hov", {}).get(k), here.get(a, {}).get("hk", {}).get(k)
                f = lambda v: "-" if not v or v[1] is None else f"{v[1]} ({v[0]})"  # noqa: E731
                cells.append(f"{f(o)} -> {f(n)}")
            print(f"| {w} | {k} | {fs if fs is not None else '-'} | " + " | ".join(cells) + " |")


def folded(rows, arm):
    """The folded flanks of `arm` and its draws: the fixed Hovius reading and transverse outlets, before -> after erosion."""
    print("| world | flank | folded share | draw | Hovius (outlets) | after the stand-in | over 1.86 |")
    print("|---|---|---|---|---|---|---|")
    get = {(r["world"], r["arm"]): r for r in rows}
    for (w, a), r in sorted(get.items()):
        base, _, roll = a.partition("_")
        if base != arm or a.endswith("~e"):
            continue
        e = get.get((w, a + "~e"), {})
        for k, v in sorted(r["hk"].items()):
            fs = folded_share(r, k)
            if fs is None or fs < FOLDED:
                continue
            ve = e.get("hk", {}).get(k)
            f = lambda v: "-" if not v or v[1] is None else f"{v[1]} ({v[0]})"  # noqa: E731
            over = [x for x in (v[1], ve[1] if ve else None) if x is not None and x > HOV_TOP]
            print(f"| {w} | {k} | {fs} | {roll or 0} | {f(v)} | {f(ve)} | {'yes' if over else 'no'} |")


def pool(rows):
    """Per arm, every world and draw pooled: folded flanks over 1.86 by the fixed reader, and the fold numbers."""
    by = defaultdict(list)
    for r in rows:
        name, _, rest = r["arm"].partition("_")
        by[name.replace("~e", "") + ("~e" if r["arm"].endswith("~e") else "")].append(r)
    print("| arm | surfaces | folded flanks: Hovius over 1.86 / read | Hovius p50 / max (folded) | bare: over / read | coherence p50 (min-max) | ridge width p50 km | spacing p50 km | ridge length p50 / p90 km | R4 max |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for arm, rs in sorted(by.items()):
        fo = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and (folded_share(r, k) or 0) >= FOLDED]
        ba = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and folded_share(r, k) is not None and folded_share(r, k) < FOLDED]
        coh = [r["coh"] for r in rs if r.get("coh") is not None]
        wid = [r["wid"][1] for r in rs if r.get("wid")]
        sp = [r["spacing"][1] for r in rs if r.get("spacing")]
        ln = [r["len"] for r in rs if r.get("len")]
        print(f"| {arm} | {len(rs)} | {sum(h > HOV_TOP for h in fo)} / {len(fo)} | {q(fo, 50)} / {max(fo) if fo else None} | {sum(h > HOV_TOP for h in ba)} / {len(ba)} | "
              f"{q(coh, 50)} ({min(coh) if coh else None}-{max(coh) if coh else None}) | {q(wid, 50)} | {q(sp, 50)} | "
              f"{q([l[1] for l in ln], 50)} / {q([l[2] for l in ln], 50)} | {max(r['R4'] for r in rs)} |")


def worlds(rows, a="new+wide", b="new+wide+wob=15+stiff=40"):
    """One row per number, one column per world: arm `a` -> arm `b`, first draws, before erosion and after the stand-in."""
    ws = sorted({r["world"] for r in rows})
    get = {(r["world"], r["arm"]): r for r in rows}

    def cell(w, f, sa="", sb=""):
        x, y = get.get((w, a + sa)), get.get((w, b + sb))
        return f"{f(x) if x else '-'} -> {f(y) if y else '-'}"
    items = [("Coherence", lambda r: r.get("coh")), ("Coherence, after the stand-in", None),
             ("Ridge width p50 / p90 km", lambda r: r["wid"] and f"{r['wid'][1]}/{r['wid'][2]:.0f}"),
             ("Ridge spacing p50 km", lambda r: r.get("spacing") and r["spacing"][1]),
             ("Ridge length p50 / p90 km", lambda r: r["len"] and f"{r['len'][1]:.0f}/{r['len'][2]:.0f}"),
             ("Ridge height p50 m", lambda r: r["hgt"] and r["hgt"][1]), ("Closed basins, CB-R4", lambda r: r["R4"]),
             ("RMS outside the belts m", lambda r: r["rms_out"])]
    print("| | " + " | ".join(ws) + " |")
    print("|---|" + "---|" * len(ws))
    for name, f in items:
        if f is None:
            print(f"| {name} | " + " | ".join(cell(w, lambda r: r.get("coh"), "~e", "~e") for w in ws) + " |")
        else:
            print(f"| {name} | " + " | ".join(cell(w, f) for w in ws) + " |")


if __name__ == "__main__":
    if sys.argv[1] == "folded":
        folded(load(sys.argv[3:]), sys.argv[2])
    else:
        {"flanks": flanks, "pool": pool, "worlds": worlds}[sys.argv[1]](load(sys.argv[2:]))
