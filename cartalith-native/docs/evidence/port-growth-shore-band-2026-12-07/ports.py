"""ports.py RUNDIR_ON RUNDIR_OFF FILE: river towns' river port (harbour quay) against market and box edge, buildings on/off."""
import json, math, sys
def load(p):
    rows = {}
    with open(p, encoding="utf-8") as fh:
        fh.readline()
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return rows
on, off = load(sys.argv[1] + "/" + sys.argv[3]), load(sys.argv[2] + "/" + sys.argv[3])
def segd(p, a, b):
    dx, dy = b[0]-a[0], b[1]-a[1]; l2 = dx*dx+dy*dy
    t = 0 if l2 == 0 else max(0, min(1, ((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l2))
    return math.hypot(p[0]-a[0]-t*dx, p[1]-a[1]-t*dy)
out = []
for i, r in on.items():
    d = r.get("d")
    if not d or d.get("site_kind") not in ("river", "riverthrough") or not d.get("harbour"): continue
    q = d["harbour"]["quay"]
    if len(q) < 2: continue
    mk = d["market"]; wm, hm = d["wm"], d["hm"]
    dm = min(segd(mk, q[j], q[j+1]) for j in range(len(q)-1))
    edge = min(min(p[0], p[1], wm-p[0], hm-p[1]) for p in q)
    do = (off.get(i) or {}).get("d") or {}
    out.append((dm, i, edge, len(d["buildings"]), len(do.get("buildings", [])), d["pop"], d["pop_target"], r["kind"]))
out.sort(reverse=True)
print(f"{len(out)} river towns with a river port; by market->quay distance:")
for dm, i, edge, bon, boff, pop, pt, kind in out[:25]:
    print(f"  #{i:3} {kind:8} market->quay {dm:6.0f} m, quay to box edge {edge:6.0f} m, buildings on {bon:5} off {boff:5}, housed {pop:7.0f}/{pt:6.0f} ({100*pop/pt:5.1f} %)")
