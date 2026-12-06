"""je_table.py: Ruling JE. Per world, the towns `on` changes against `base` (main before JE): which also equal the
switch-off arm (`pnmoff`: the housing guard took the reference layout), quay streets before -> after, the quay's
gap to the map's drawn water (lattice '1', '2' or '3', the drawn sea, lake or river stroke; nearest sample of the
quay line and piers every 4 m, metres, 0 where a sample stands on it), housed and buildings."""
import json, math, sys
def load(p):
    rows = {}
    with open(p, encoding="utf-8") as fh:
        fh.readline()
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return rows
def key(r): return json.dumps({"c": r.get("c"), "d": r.get("d")}, sort_keys=True)
def gap(d):
    h = d.get("harbour")
    if not h: return None
    st, lw, lh, g = d["step"], int(d["gw"]), int(d["gh"]), d["grid"]
    ox = (lw * st - d["wm"]) / 2; oy = (lh * st - d["hm"]) / 2
    wet = [((k % lw + 0.5) * st - ox, (k // lw + 0.5) * st - oy) for k, c in enumerate(g) if c in "123"]
    segs = list(zip(h["quay"], h["quay"][1:])) + [((p[0], p[1]), (p[2], p[3])) for p in h["piers"]]
    best = math.inf
    for a, b in segs:
        n = max(1, math.ceil(math.dist(a, b) / 4))
        for t in range(n + 1):
            x, y = a[0] + (b[0] - a[0]) * t / n, a[1] + (b[1] - a[1]) * t / n
            i, j = int((x + ox) // st), int((y + oy) // st)
            if 0 <= i < lw and 0 <= j < lh and g[j * lw + i] in "123": return 0.0
            best = min(best, min(math.dist((x, y), w) for w in wet) if wet else math.inf)
    return best
for f in sys.argv[1:]:
    b, a, o = load(f"runs/base/{f}"), load(f"runs/on/{f}"), load(f"runs/pnmoff/{f}")
    diff = [i for i in a if key(a[i]) != key(b[i])]
    print(f"{f}: {len(diff)} of {len(a)} towns change")
    for i in diff:
        db, da = b[i]["d"], a[i]["d"]
        q = lambda d: sum(1 for e in d["edges"] if e[4] == "quay")
        g0, g1 = gap(db), gap(da)
        fmt = lambda v: "-" if v is None else f"{v:.0f}"
        print(f"  #{i} {a[i]['kind']} pop {da['pop_target']:.0f} {da['site_kind']}{' (= switch off: housing guard)' if key(a[i]) == key(o[i]) else ''}: quay streets {q(db)} -> {q(da)}; quay gap to drawn water {fmt(g0)} -> {fmt(g1)} m; housed {db['pop']:.0f} -> {da['pop']:.0f}; buildings {len(db['buildings'])} -> {len(da['buildings'])}")
