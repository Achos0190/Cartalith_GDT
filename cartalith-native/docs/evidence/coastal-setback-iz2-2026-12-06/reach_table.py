"""reach_table.py: Ruling IZ item 2. Per laid town with harbour works in a cs0_probe dump: the distance from its market
to the nearest point of its works (quay and piers), and the works' gap to the map's drawn sea where the dump's lattice
holds any. Usage: python reach_table.py DUMP.jsonl [REACH_M]"""
import json, math, sys
reach = float(sys.argv[2]) if len(sys.argv) > 2 else 600.0
def seg_d(p, a, b):
    ax, ay, bx, by = a[0], a[1], b[0], b[1]
    dx, dy = bx - ax, by - ay
    l2 = dx * dx + dy * dy
    t = 0.0 if l2 == 0 else max(0.0, min(1.0, ((p[0] - ax) * dx + (p[1] - ay) * dy) / l2))
    return math.hypot(p[0] - ax - t * dx, p[1] - ay - t * dy)
rows = []
with open(sys.argv[1], encoding="utf-8") as f:
    head = json.loads(f.readline())
    for l in f:
        r = json.loads(l)
        d = r.get("d")
        if not d:
            continue
        h = d.get("harbour")
        if not h:
            rows.append((r["i"], r["kind"], d["site_kind"], r.get("coastal"), None, d)); continue
        q = h["quay"]
        segs = [(q[k], q[k + 1]) for k in range(len(q) - 1)] + [((p[0], p[1]), (p[2], p[3])) for p in h["piers"]]
        dm = min(seg_d(d["market"], a, b) for a, b in segs) if segs else float("nan")
        rows.append((r["i"], r["kind"], d["site_kind"], r.get("coastal"), dm, d))
laid = len(rows); works = [x for x in rows if x[4] is not None]
print(f"{sys.argv[1]}: seed {head['seed']} {head['gw']}x{head['gh']}: laid {laid}, with harbour works {len(works)}")
for kinds in (("river", "riverthrough"), ("coast", "bay"), ("landlocked",)):
    ds = sorted(x[4] for x in works if x[2] in kinds)
    if ds:
        print(f"  site {'/'.join(kinds)}: {len(ds)} works; market to works m: min {ds[0]:.0f} median {ds[len(ds)//2]:.0f} p90 {ds[int(len(ds)*0.9)]:.0f} max {ds[-1]:.0f}; over {reach:.0f} m: {sum(1 for v in ds if v > reach)}")
for i, kind, sk, coastal, dm, d in sorted(works, key=lambda x: -x[4])[:25]:
    sb = d.get("setback"); ld = d.get("landing")
    print(f"  #{i} {kind} site {sk} badged {coastal} market->works {dm:.0f} m housed {d['pop']:.0f}/{d['pop_target']:.0f} buildings {len(d['buildings'])} setback [{sb['text'] if sb else '-'}] landing {('hard' if ld.get('hard') else 'yes') if ld else 'no'}")
print("  badged coastal towns without works:", [x[0] for x in rows if x[3] and x[4] is None])
