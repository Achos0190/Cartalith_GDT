"""The tables of quiet.py's record, every run counted. The bar is in quiet.py."""
import json, statistics as st, sys
rows = [json.loads(l) for l in open(sys.argv[1], encoding="utf-8")]
for r in rows:
    if "waiting" in r and r["waiting"]: print(r["at"], "waiting for", " ".join(r["waiting"]))
    if any(k in r for k in ("flag", "quiet", "skipped")): print(r)
runs = [r for r in rows if "stages" in r]
print("\nrun by run: terrain and TOTAL, median of 5; processor time; what other programs used of the whole processor; which were seen")
for r in runs:
    print(r["at"], r["part"], r["round"], f"{r['side']:6}", f"{st.median(r['stages']['terrain total']):8.1f} {st.median(r['stages']['TOTAL']):8.1f} ms  {r['cpu_s']:6.1f} s  others {r['others_share']:5.1f} %", sorted(set(r["before"] + r["after"])))
for d in sorted({(r["side"], r["digest"]) for r in runs}): print(*d)
for c in {r["config"] for r in runs}: print(c)
f = lambda v: f"{st.median(v):8.1f} [{min(v):.1f}..{max(v):.1f}] n={len(v)}"
for part, sides in (("t2f", ("parent", "step", "copy")), ("g0k", ("g0k", "parent"))):
    d = {s: [r for r in runs if r["part"] == part and r["side"] == s] for s in sides}
    if not all(d.values()): continue
    print(f"\n{part}: every timed generation, ms; difference of medians against {sides[0]}")
    names = []
    for s in sides:
        for r in d[s]: names += [n for n in r["stages"] if n not in names]
    for n in names:
        v = {s: [x for r in d[s] for x in r["stages"].get(n, [])] for s in sides}
        for s in sides:
            if v[s]: print(f"  {n:22} {s:6} {f(v[s])}" + (f"  {100 * (st.median(v[s]) / st.median(v[sides[0]]) - 1):+.2f} % {st.median(v[s]) - st.median(v[sides[0]]):+.1f} ms" if v[sides[0]] else ""))
    v = {s: [r["cpu_s"] for r in d[s]] for s in sides}
    for s in sides: print(f"  {'processor time, s':22} {s:6} {f(v[s])}  {100 * (st.median(v[s]) / st.median(v[sides[0]]) - 1):+.2f} %")
    if part == "t2f":
        for n in ("terrain total", "TOTAL"):
            m = {s: st.median([x for r in d[s] for x in r["stages"][n]]) for s in sides}
            a, c = (100 * (m[s] / m["parent"] - 1) for s in ("step", "copy"))
            print(f"  BAR {n}: step {a:+.2f} %, copy {c:+.2f} %: {'STOP' if a > 3 and a > abs(c) else 'passed'}")
