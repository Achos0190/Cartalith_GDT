"""ja_table.py DUMP [TOWNS]: Ruling JA. Per laid town of a cs0_probe dump: site kind, tier, badged; the market's
distance to the river port's works and to the sea quay's works (quay line and piers); the market's and each works'
distance to the map's drawn sea (lattice char '1'). Summaries: river ports over 600 m from the market (by tier),
river-through towns with sea in reach of the market, sea quays laid, and the badged harbours whose nearest works
stand over 54 m from the drawn sea (B-FK1 restated, read from the dump; the census is `cs0_hazard_census`)."""
import json, math, sys
def seg_d(p, a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]; l2 = dx * dx + dy * dy
    t = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2))
    return math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy)
def segs(h):
    if not h: return []
    q = h["quay"]
    return [(q[k], q[k + 1]) for k in range(len(q) - 1)] + [((p[0], p[1]), (p[2], p[3])) for p in h["piers"]]
def samples(ss):
    for a, b in ss:
        n = max(1, int(math.dist(a, b) / 4))
        for k in range(n + 1):
            yield (a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n)
def sea_cells(d):
    lw, st = int(d["gw"]), d["step"]; lh = int(d["gh"])
    ox = (lw * st - d["wm"]) / 2; oy = (lh * st - d["hm"]) / 2
    return [((k % lw + 0.5) * st - ox, (k // lw + 0.5) * st - oy) for k, ch in enumerate(d["grid"]) if ch == "1"], st
def near(p, cells):
    return min((math.dist(p, c) for c in cells), default=float("inf"))
want = set(int(t) for t in sys.argv[2].split(",")) if len(sys.argv) > 2 else None
rows = []
with open(sys.argv[1], encoding="utf-8") as f:
    head = json.loads(f.readline())
    for l in f:
        r = json.loads(l); d = r.get("d")
        if not d: continue
        rows.append(r)
print(f"{sys.argv[1]}: seed {head['seed']} {head['gw']}x{head['gh']}: laid {len(rows)}")
far = []; sq = []; fk1 = []; rt = []
for r in rows:
    d = r["d"]; m = d["market"]; sk = d["site_kind"]
    hw, sw = segs(d.get("harbour")), segs(d.get("sea_harbour"))
    mh = min((seg_d(m, a, b) for a, b in hw), default=None)
    ms = min((seg_d(m, a, b) for a, b in sw), default=None)
    detail = want is not None and r["i"] in want
    if sk in ("river", "riverthrough") and mh is not None and mh > 600: far.append((r["i"], r["kind"], mh, d["pop_target"]))
    if sw: sq.append(r["i"])
    need_sea = sk == "riverthrough" or r.get("coastal") or detail
    if need_sea:
        cells, st = sea_cells(d)
        if sk == "riverthrough": rt.append((r["i"], near(m, cells)))
        if r.get("coastal"):
            g = min((near(q, cells) for q in samples(hw + sw)), default=float("inf"))
            if g > 54: fk1.append((r["i"], sk, round(g)))
        if detail:
            gh = min((near(q, cells) for q in samples(hw)), default=float("inf"))
            gs = min((near(q, cells) for q in samples(sw)), default=float("inf"))
            print(f"  #{r['i']} {r['kind']} pop_target {d['pop_target']:.0f} site {sk} badged {r.get('coastal')}: market->river works {mh if mh is None else round(mh)} m, market->sea works {ms if ms is None else round(ms)} m; market->drawn sea {near(m, cells):.0f} m; river works->sea {gh:.0f} m, sea works->sea {gs:.0f} m; quay streets {sum(1 for e in d['edges'] if e[4] == 'quay')}; buildings {len(d['buildings'])}; housed {d['pop']:.0f}/{d['pop_target']:.0f}")
far.sort(key=lambda x: -x[2])
print(f"  river ports over 600 m from the market: {len(far)} (pop_target < 600: {sum(1 for x in far if x[3] < 600)}): " + ", ".join(f"#{i} {k} {v:.0f}" for i, k, v, _ in far))
print(f"  riverthrough towns: {len(rt)}; market within 600 m of the drawn sea: {sum(1 for _, v in rt if v <= 600)}; sea quays laid: {len(sq)} {sq}")
print(f"  badged harbours with no works within 54 m of the drawn sea (B-FK1 from the dump): {len(fk1)} {fk1}")
