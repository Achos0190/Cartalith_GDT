"""compare_jh.py FILE...: Ruling JH item 1. The cs0_probe dumps of each world in two arms: `base` (main before JH,
Ruling JE's build) and `on` (this build, the app's defaults). Per world: the towns that differ, housed p10 in both
arms, whether any market moved; per differing town its quay streets (every quay-class edge of the dump, Ruling JE's
quay lane included, as the JE table counted them), housed and buildings."""
import json, math, sys
def load(p):
    rows = {}
    with open(p, encoding="utf-8") as fh:
        head = json.loads(fh.readline())
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return head, rows
def key(r): return json.dumps({"c": r.get("c"), "d": r.get("d")}, sort_keys=True)
def p10(rows):
    v = sorted(100.0 * r["d"]["pop"] / r["d"]["pop_target"] for r in rows.values() if r.get("d") and r["d"].get("pop_target"))
    return v[int(len(v) * 0.1)] if v else float("nan")
q = lambda d: sum(1 for e in d["edges"] if e[4] == "quay")
for f in sys.argv[1:]:
    head, b = load(f"C:/cw/jh/runs/base/{f}"); _, a = load(f"C:/cw/jh/runs/on/{f}")
    assert len(a) == len(b) > 0, "an empty or short dump"
    diff = [i for i in a if key(a[i]) != key(b[i])]
    moved = [i for i in a if a[i].get("d") and b[i].get("d") and math.dist(a[i]["d"]["market"], b[i]["d"]["market"]) > 0.01]
    print(f"{f}: seed {head['seed']} {head['gw']}x{head['gh']}: {len(a)} settlements; {len(diff)} differ {diff}; markets moved {moved}")
    print(f"  housed p10 %: base {p10(b):.1f} on {p10(a):.1f}")
    for i in diff:
        db, da = b[i].get("d"), a[i].get("d")
        if not (db and da):
            print(f"  #{i}: laid base {bool(db)} on {bool(da)}"); continue
        print(f"  #{i} {a[i]['kind']} pop {da['pop_target']:.0f} {da['site_kind']}: quay streets {q(db)} -> {q(da)}; housed {db['pop']:.0f} -> {da['pop']:.0f}; buildings {len(db['buildings'])} -> {len(da['buildings'])}")
