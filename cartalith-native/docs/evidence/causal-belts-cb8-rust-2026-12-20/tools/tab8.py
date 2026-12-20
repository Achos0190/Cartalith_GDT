"""The README's tables from `cmp8.py run`'s JSON lines.

    py -3.11 -I tab8.py <jsonl>...

Table 1, Python against Rust on the same surface: the cell difference over CB-8's ground, and each reading of the two
drained surfaces side by side (CB-R2 per flank, coherence, the cut). Table 2, the bars on the Rust's surface: CB-R2 under
Ruling LA (f) (over 1.86 on 6 or more transverse outlets fails; on 3-5, by eye; 3 200 km 12345 `2+` and 1 600 km
71077345 `1+` by eye, Ruling LA (h), (n)), each flank folded where half its ground lies in fold zones (`cb8.shares`, on
the folds arm only); coherence against 0.18-0.60. Nothing here is engine code.
"""
import json
import sys

LIMIT, BINDING, SPAN = 1.86, 6, (0.18, 0.60)
BY_EYE = {("region3200_s12345", "2+"), ("region1600_s71077345", "1+")}


def flanks(hk):
    """{flank: (outlets, ratio)} for the flanks Hovius reads (a ratio, so 3 or more outlets)."""
    return {k: (v[0], v[1]) for k, v in hk.items() if v[1] is not None}


def half(hk, k):
    """The flank's median half-width, km (`hk.world_flanks`' fourth value)."""
    return hk[k][3]


def verdict(world, k, n, r):
    if r <= LIMIT:
        return "pass"
    if (world, k) in BY_EYE or n < BINDING:
        return "eye"
    return "FAIL"


def main():
    lines = [json.loads(ln) for f in sys.argv[1:] for ln in open(f) if ln.strip()]
    rows = [o for o in lines if "arm" in o]
    for o in lines:   # `cmp8.py shares` lines: the folded shares of lines written before `run` carried them
        if "arm" not in o:
            for r in rows:
                if r["world"] == o["world"] and "folded" not in r:
                    r["folded"] = o["folded"]
    print("| World | Arm | Cells | Cell difference p50 / p99 / max, m | Same CB-R2 on every flank | Coherence, Python / Rust | Cut p50, m, Python / Rust |")
    print("|---|---|---|---|---|---|---|")
    for o in rows:
        p, r = flanks(o["py7"]["hk"]), flanks(o["rs7"]["hk"])
        same = "yes" if p == r else "no: " + "; ".join(f"`{k}` {p.get(k)} / {r.get(k)}" for k in sorted(set(p) | set(r)) if p.get(k) != r.get(k))
        d = o["diff_m"]
        print(f"| {o['world']} | `{o['arm']}` | {o['cells']} | {d[0]} / {d[1]} / {d[2]} | {same} | {o['py7']['coh']} / {o['rs7']['coh']} | "
              f"{o['py7']['cut'][1]} / {o['rs7']['cut'][1]} |")
    print()
    print("| World | Arm | CB-R2 per flank, Rust (ratio (outlets, half-width); folded flanks marked f) | Fail / by eye / pass | Coherence (stage 5 / CB-8) | Cut p10 / p50 / p90, m |")
    print("|---|---|---|---|---|---|")
    for o in rows:
        fold = o.get("folded", {}) if o["arm"] == "c0" else {}
        cells, tally = [], {"FAIL": 0, "eye": 0, "pass": 0}
        for k, (n, r) in sorted(flanks(o["rs7"]["hk"]).items()):
            v = verdict(o["world"], k, n, r)
            tally[v] += 1
            f = " f" if fold.get(k, 0) >= 0.5 else ""
            mark = {"FAIL": " **fail**", "eye": " eye", "pass": ""}[v]
            cells.append(f"`{k}`{f} {r} ({n}, {half(o['rs7']['hk'], k)} km){mark}")
        coh = o["rs7"]["coh"]
        inspan = "" if SPAN[0] <= coh <= SPAN[1] else " (out of span)"
        c = o["rs7"]["cut"]
        print(f"| {o['world']} | `{o['arm']}` | {'; '.join(cells) or '-'} | {tally['FAIL']} / {tally['eye']} / {tally['pass']} | "
              f"{o['rs5']['coh']} / {coh}{inspan} | {c[0]} / {c[1]} / {c[2]} |")


if __name__ == "__main__":
    main()
