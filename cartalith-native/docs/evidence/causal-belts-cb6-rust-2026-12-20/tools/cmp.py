"""The README's tables: round 4's Python (as committed, `T` fixed) against the engine, from `cb8.py run`'s JSON lines.

    python cmp.py <read_*.jsonl>...

A flank is folded when at least half its own ground lies in the zones that carry folds or thrust sheets (round 4's
rule, `tab.py`); CB-R2 is Hovius's ratio at most 1.86 (Ruling KX). Every surface is read drained (`cb8.drain`, the
epsilon fill MISTAKES names), on the same world's geometry. Nothing here is engine code.
"""
import json
import sys

import numpy as np

HOV_TOP, FOLDED = 1.86, 0.5
HELD = ("71077345", "483920")
NAMES = {"none": "bare (Python stage 3)", "rustnone": "bare (engine, folds off)", "r4": "round 4 (Python, as committed)",
         "r4fix": "round 4 (Python, T fixed)", "rust": "CB-6 (engine)"}


def q(v, p):
    """A percentile, rounded; None for no values (never a plausible 0)."""
    return round(float(np.percentile(v, p)), 2) if len(v) else None


def pool(rows, label):
    """One table: per surface, pooled over the worlds given."""
    print(f"**{label}** ({len({r['world'] for r in rows})} worlds)\n")
    print("| Surface | Folded flanks over 1.86 / read | Hovius p50 / max (folded) | Bare flanks over / read | Coherence p50 (min-max) "
          "| Width p50 km | Spacing p50 km | Length p50 / p90 km | Height p50 m | CB-R4 max | Stuck p50 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for s in NAMES:
        rs = [r for r in rows if r["surface"] == s]
        if not rs:
            continue
        fo = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and r["folded"].get(k, 0) >= FOLDED]
        ba = [v[1] for r in rs for k, v in r["hk"].items() if v[1] is not None and r["folded"].get(k, 0) < FOLDED]
        coh = [r["coh"] for r in rs]
        med = lambda key, i: q([r[key][i] for r in rs if r.get(key)], 50)  # noqa: E731
        print(f"| {NAMES[s]} | {sum(x > HOV_TOP for x in fo)} / {len(fo)} | {q(fo, 50)} / {max(fo) if fo else None} | "
              f"{sum(x > HOV_TOP for x in ba)} / {len(ba)} | {q(coh, 50)} ({min(coh)}-{max(coh)}) | {med('wid', 1)} | "
              f"{med('spacing', 1)} | {med('len', 1)} / {med('len', 2)} | {med('hgt', 1)} | {max(r['R4'] for r in rs)} | "
              f"{q([r['stuck'] for r in rs], 50)} |")
    print()


def per_world(rows):
    """Every world: each surface's folded flanks (Hovius, outlets; `b` bare, `*` over) and coherence."""
    print("| World | Surface | Coherence | Flanks: Hovius (outlets); b = bare, * = over 1.86 |")
    print("|---|---|---|---|")
    for w in sorted({r["world"] for r in rows}):
        for s in NAMES:
            for r in (r for r in rows if r["world"] == w and r["surface"] == s):
                fl = " ".join(f"{k}{'b' if r['folded'].get(k, 0) < FOLDED else ''} {v[1]}{'*' if v[1] > HOV_TOP else ''} ({v[0]})"
                              for k, v in sorted(r["hk"].items()) if v[1] is not None)
                print(f"| {w} | {NAMES[s]} | {r['coh']} | {fl} |")
    print()


def main(files):
    rows = [json.loads(l) for f in files for l in open(f) if l.startswith("{")]
    held = [r for r in rows if r["world"].split("_s")[1] in HELD]
    tune = [r for r in rows if r["world"].split("_s")[1] not in HELD]
    pool(tune, "Tuning worlds")
    pool(held, "Held-out worlds")
    per_world(rows)


if __name__ == "__main__":
    main(sys.argv[1:])
