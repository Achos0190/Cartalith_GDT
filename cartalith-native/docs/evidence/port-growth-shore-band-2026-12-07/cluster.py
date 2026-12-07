"""cluster.py RUNDIR FILE [MIN_DM]: for river towns whose river port's quay stands over MIN_DM (default 300) m from the
market: buildings, the share whose centroid is nearer the quay than the market and over 250 m from the market (a
second cluster at the port), and the median building-to-market distance."""
import json, math, sys
def segd(p, a, b):
    dx, dy = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dy*dy
    t = 0 if l2 == 0 else max(0, min(1, ((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l2))
    return math.hypot(p[0]-a[0]-t*dx, p[1]-a[1]-t*dy)
mind = float(sys.argv[3]) if len(sys.argv) > 3 else 300.0
rows = {}
with open(sys.argv[1] + "/" + sys.argv[2], encoding="utf-8") as fh:
    fh.readline()
    for l in fh:
        r = json.loads(l); rows[r["i"]] = r
tot = [0, 0]
for i, r in sorted(rows.items()):
    d = r.get("d")
    if not d or d.get("site_kind") not in ("river", "riverthrough") or not d.get("harbour"): continue
    q = d["harbour"]["quay"]
    if len(q) < 2: continue
    mk = d["market"]
    qd = lambda p: min(segd(p, q[j], q[j+1]) for j in range(len(q)-1))
    dm = qd(mk)
    if dm < mind: continue
    cs = [(sum(x for x, _ in b) / len(b), sum(y for _, y in b) / len(b)) for b in d["buildings"] if b]
    port = [c for c in cs if qd(c) < math.dist(c, mk) and math.dist(c, mk) > 250]
    md = sorted(math.dist(c, mk) for c in cs)
    tot[0] += len(cs); tot[1] += len(port)
    print(f"  #{i:3} {r['kind']:8} pop_t {d['pop_target']:6.0f} market->quay {dm:5.0f} m: buildings {len(cs):5}, at the port {len(port):4} ({100*len(port)/max(1,len(cs)):4.1f} %), median to market {md[len(md)//2] if md else 0:5.0f} m")
print(f"total: {tot[1]} of {tot[0]} buildings at a far port ({100*tot[1]/max(1,tot[0]):.1f} %)")
