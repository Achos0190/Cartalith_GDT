"""compare_q.py A B FILE: river towns with a river port, housed and buildings in arm A against arm B, and the market->quay
distance; first whether A and B are identical town for town."""
import json, math, sys
def load(p):
    rows = {}
    with open(p, encoding="utf-8") as fh:
        fh.readline()
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return rows
def segd(p, a, b):
    dx, dy = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dy*dy
    t = 0 if l2 == 0 else max(0, min(1, ((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l2))
    return math.hypot(p[0]-a[0]-t*dx, p[1]-a[1]-t*dy)
a, b = load(sys.argv[1] + "/" + sys.argv[3]), load(sys.argv[2] + "/" + sys.argv[3])
diff = [i for i in a if json.dumps(a[i].get("d"), sort_keys=True) != json.dumps(b[i].get("d"), sort_keys=True)]
print(f"{sys.argv[3]}: {len(diff)} of {len(a)} layouts differ between {sys.argv[1]} and {sys.argv[2]}")
for i in diff:
    da, db = a[i].get("d") or {}, b[i].get("d") or {}
    q = (db.get("harbour") or {}).get("quay") or []
    dm = min((segd(db["market"], q[j], q[j+1]) for j in range(len(q)-1)), default=float("nan"))
    print(f"  #{i:3} {a[i]['kind']:8} market->quay {dm:6.0f} m: housed {db.get('pop',0):7.0f} -> {da.get('pop',0):7.0f} of {db.get('pop_target',0):6.0f}; buildings {len(db.get('buildings',[])):5} -> {len(da.get('buildings',[])):5}")
