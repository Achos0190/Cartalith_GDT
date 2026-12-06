"""compare_ja.py RUNS FILE: Ruling JA. The cs0_probe dumps of one world in five arms: `base` (origin/main before the
change), `off` (this build, `urban_sea_quay` and `urban_port_near_market` forced off), `on` (this build, the app's
defaults), `nosq` (only `urban_sea_quay` forced off) and `nopm` (only `urban_port_near_market` forced off). Prints
whether off is base town for town, which towns differ on against off, which of them each switch moves (on against
the arm with only that switch off), housed p10, and per moved town the river port's and the sea quay's distance
from the market, housing, buildings and streets."""
import json, math, sys
runs, f = sys.argv[1], sys.argv[2]
def load(arm):
    rows = {}
    with open(f"{runs}/{arm}/{f}", encoding="utf-8") as fh:
        head = json.loads(fh.readline())
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return head, rows
def key(r):  # the census row and the layout; a `sea_harbour` of null (a key the build before the change did not write) is no difference
    d = dict(r["d"]) if r.get("d") else r.get("d")
    if d and d.get("sea_harbour") is None: d.pop("sea_harbour", None)
    return json.dumps({"c": r.get("c"), "d": d}, sort_keys=True)
arms = {a: load(a)[1] for a in ("base", "off", "on", "nosq", "nopm")}
base, off, on = arms["base"], arms["off"], arms["on"]
head = load("on")[0]
print(f"{f}: seed {head['seed']} {head['gw']}x{head['gh']}: settlements {len(on)}, laid {sum(1 for r in on.values() if r.get('d'))}")
assert all(len(a) == len(on) for a in arms.values()) and len(on) > 0, "an empty or short dump"
d_bo = [i for i in base if key(base[i]) != key(off[i])]
print(f"  off against base (both switches forced off is the tree before the change): {len(d_bo)} towns differ {d_bo[:10]}")
diff = [i for i in off if key(off[i]) != key(on[i])]
sq = [i for i in on if key(on[i]) != key(arms['nosq'][i])]
pm = [i for i in on if key(on[i]) != key(arms['nopm'][i])]
print(f"  on against off: {len(diff)} towns differ; urban_sea_quay alone moves {len(sq)} {sq}; urban_port_near_market alone moves {len(pm)} {pm}")
def p10(rows):
    v = sorted(100.0 * r["d"]["pop"] / r["d"]["pop_target"] for r in rows.values() if r.get("d") and r["d"].get("pop_target"))
    return v[int(len(v) * 0.1)] if v else float("nan")
print(f"  housed p10 %: base {p10(base):.1f} off {p10(off):.1f} on {p10(on):.1f}; towns with a sea quay: off {sum(1 for r in off.values() if r.get('d') and r['d'].get('sea_harbour'))} on {sum(1 for r in on.values() if r.get('d') and r['d'].get('sea_harbour'))}")
def seg_d(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]; l2 = dx * dx + dy * dy
    t = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2))
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
def works_d(d, k):
    h = d.get(k)
    if not h: return None
    q = h["quay"]; ss = [(q[j], q[j + 1]) for j in range(len(q) - 1)] + [((p[0], p[1]), (p[2], p[3])) for p in h["piers"]]
    return min((seg_d(d["market"], a, b) for a, b in ss), default=None)
fmt = lambda v: "-" if v is None else f"{v:.0f}"
for i in diff:
    a, b = off[i]["d"], on[i]["d"]
    q = lambda d: sum(1 for e in d["edges"] if e[4] == "quay")
    L = lambda d: sum(math.dist(e[0:2], e[2:4]) for e in d["edges"])
    why = "+".join(w for w, s in (("sea quay", sq), ("port moved", pm)) if i in s)
    print(f"  #{i} {on[i]['kind']} pop_target {b['pop_target']:.0f} site {b['site_kind']} badged {on[i].get('coastal')} [{why}]: market->river port {fmt(works_d(a, 'harbour'))} -> {fmt(works_d(b, 'harbour'))} m; market->sea quay {fmt(works_d(a, 'sea_harbour'))} -> {fmt(works_d(b, 'sea_harbour'))} m; quay streets {q(a)} -> {q(b)}; buildings {len(a['buildings'])} -> {len(b['buildings'])}; housed {a['pop']:.0f} -> {b['pop']:.0f} of {b['pop_target']:.0f}; street m {L(a):.0f} -> {L(b):.0f}; market moved {math.dist(a['market'], b['market']):.1f} m")
