"""edge.py RUNDIR FILE: per river town with a river port, market->quay distance, share of buildings within 80 m of the
box edge, housed share; then the same pooled for far ports (quay over 500 m from market) against the rest, and the
towns under 95 % housed with a far port."""
import json, math, sys
def segd(p, a, b):
    dx, dy = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dy*dy
    t = 0 if l2 == 0 else max(0, min(1, ((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l2))
    return math.hypot(p[0]-a[0]-t*dx, p[1]-a[1]-t*dy)
rows = {}
with open(sys.argv[1] + "/" + sys.argv[2], encoding="utf-8") as fh:
    fh.readline()
    for l in fh:
        r = json.loads(l); rows[r["i"]] = r
grp = {"far": [0, 0, []], "near": [0, 0, []]}
for i, r in sorted(rows.items()):
    d = r.get("d")
    if not d or d.get("site_kind") not in ("river", "riverthrough") or not d.get("harbour"): continue
    q = d["harbour"]["quay"]
    if len(q) < 2: continue
    mk, wm, hm = d["market"], d["wm"], d["hm"]
    dm = min(segd(mk, q[j], q[j+1]) for j in range(len(q)-1))
    cs = [(sum(x for x, _ in b) / len(b), sum(y for _, y in b) / len(b)) for b in d["buildings"] if b]
    e = sum(1 for c in cs if min(c[0], c[1], wm-c[0], hm-c[1]) < 80)
    g = grp["far" if dm > 500 else "near"]
    g[0] += len(cs); g[1] += e; g[2].append((100*d["pop"]/d["pop_target"], i, dm))
for k, g in grp.items():
    h = sorted(x[0] for x in g[2])
    print(f"{k}: towns {len(g[2])}, buildings {g[0]}, within 80 m of the box edge {g[1]} ({100*g[1]/max(1,g[0]):.1f} %), housed p10 {h[len(h)//10] if h else 0:.1f} %, under 95 %: {[ (x[1], round(x[0],1), round(x[2])) for x in g[2] if x[0] < 95]}")
