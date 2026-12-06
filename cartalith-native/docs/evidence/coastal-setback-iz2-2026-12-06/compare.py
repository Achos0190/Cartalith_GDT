"""compare.py RUNS FILE: Ruling IZ item 2. The cs0_probe dumps of one world in three arms: `base` (origin/main before the
change), `off` (this build, `urban_harbour_reach` forced off) and `on` (this build, the app's defaults). Prints whether
off is base town for town, which towns differ on against off and how, and housed p10 in each arm."""
import json, math, sys
runs, f = sys.argv[1], sys.argv[2]
def load(arm):
    rows = {}
    with open(f"{runs}/{arm}/{f}", encoding="utf-8") as fh:
        head = json.loads(fh.readline())
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return head, rows
def key(r):  # everything the layout produced; the census row `c` and `d` hold no timings
    return json.dumps({"c": r.get("c"), "d": r.get("d")}, sort_keys=True)
(hb, base), (ho, off), (hn, on) = load("base"), load("off"), load("on")
print(f"{f}: seed {hn['seed']} {hn['gw']}x{hn['gh']}: settlements {len(on)}, laid {sum(1 for r in on.values() if r.get('d'))}")
assert len(base) == len(off) == len(on) and len(on) > 0, "an empty or short dump"
diff_bo = [i for i in base if key(base[i]) != key(off[i])]
print(f"  off against base (the switch forced off is the tree before the change): {len(diff_bo)} towns differ {diff_bo[:10]}")
diff = [i for i in off if key(off[i]) != key(on[i])]
print(f"  on against off: {len(diff)} towns differ {diff}")
def p10(rows):
    v = sorted(100.0 * r["d"]["pop"] / r["d"]["pop_target"] for r in rows.values() if r.get("d") and r["d"].get("pop_target"))
    return v[int(len(v) * 0.1)] if v else float("nan")
def works(rows): return sum(1 for r in rows.values() if r.get("d") and r["d"].get("harbour"))
print(f"  housed p10 %: base {p10(base):.1f} off {p10(off):.1f} on {p10(on):.1f}; towns with harbour works: base {works(base)} off {works(off)} on {works(on)}")
print(f"  badged harbours (the map's badge, `coastal`): off {sum(1 for r in off.values() if r.get('coastal'))} on {sum(1 for r in on.values() if r.get('coastal'))}; badged with works: off {sum(1 for r in off.values() if r.get('coastal') and r.get('d') and r['d'].get('harbour'))} on {sum(1 for r in on.values() if r.get('coastal') and r.get('d') and r['d'].get('harbour'))}")
for i in diff:
    a, b = off[i]["d"], on[i]["d"]
    q = lambda d: sum(1 for e in d["edges"] if e[4] == "quay")
    L = lambda d: sum(math.dist(e[0:2], e[2:4]) for e in d["edges"])
    print(f"  #{i} {on[i]['kind']} cell ({on[i]['x']}, {on[i]['y']}) site {b['site_kind']} badged {on[i].get('coastal')}: works {bool(a.get('harbour'))} -> {bool(b.get('harbour'))}; quay streets {q(a)} -> {q(b)}; buildings {len(a['buildings'])} -> {len(b['buildings'])}; housed {a['pop']:.0f} -> {b['pop']:.0f} of {b['pop_target']:.0f}; street m {L(a):.0f} -> {L(b):.0f}; market moved {math.dist(a['market'], b['market']):.1f} m; landing {bool(a.get('landing'))} -> {bool(b.get('landing'))}")
