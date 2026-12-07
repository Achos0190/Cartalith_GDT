"""compare.py BASE_DIR NEAR_DIR: per world, the towns whose layout moved between the two arms (buildings or streets
differ), the housed share (sum of min(pop, target) / sum of target, and p10 of min(pop/target, 1)), and every
town housed less with the switch on."""
import json, sys, glob, os

def load(path):
    rows = [json.loads(l) for l in open(path)]
    return {r["i"]: r for r in rows[1:]}

def housed(r):
    c = r.get("c") or {}
    return c.get("pop", 0.0), c.get("pop_target", 0.0)

def p10(v):
    v = sorted(v)
    return v[int(0.1 * (len(v) - 1))] if v else float("nan")

for bp in sorted(glob.glob(os.path.join(sys.argv[1], "w*.jsonl"))):
    name = os.path.basename(bp)
    npth = os.path.join(sys.argv[2], name)
    if not os.path.exists(npth):
        continue
    b, n = load(bp), load(npth)
    moved, worse, better = [], [], []
    tot = {"b": [0.0, 0.0], "n": [0.0, 0.0]}
    shares = {"b": [], "n": []}
    for i in sorted(b):
        rb, rn = b[i], n.get(i)
        if rn is None or not (rb.get("c") or {}).get("laid"):
            continue
        for k, r in (("b", rb), ("n", rn)):
            p, t = housed(r)
            if t > 0:
                tot[k][0] += min(p, t); tot[k][1] += t; shares[k].append(min(p / t, 1.0))
        db, dn = rb.get("d") or {}, rn.get("d") or {}
        if json.dumps(db.get("buildings")) != json.dumps(dn.get("buildings")) or json.dumps(db.get("edges")) != json.dumps(dn.get("edges")):
            (pb, t), (pn, _) = housed(rb), housed(rn)
            kind = (rb.get("c") or {}).get("kind")
            moved.append((i, kind, pb, pn, t, db.get("river_w"), dn.get("river_w")))
            if min(pn, t) < min(pb, t):
                worse.append(i)
            elif min(pn, t) > min(pb, t):
                better.append(i)
    print(f"{name}: towns {len(b)}, moved {len(moved)}, better {len(better)}, worse {len(worse)}")
    for k in ("b", "n"):
        print(f"  {'off' if k == 'b' else 'on '}: housed {tot[k][0]:.0f} / {tot[k][1]:.0f} = {100 * tot[k][0] / max(tot[k][1], 1):.1f} %, p10 {100 * p10(shares[k]):.1f} %")
    for m in moved:
        print(f"  #{m[0]} {m[1]}: housed {m[2]:.0f} -> {m[3]:.0f} of {m[4]:.0f}; river_w {m[5]} -> {m[6]}")
