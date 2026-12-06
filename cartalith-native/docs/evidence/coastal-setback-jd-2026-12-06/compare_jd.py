"""compare_jd.py BEFORE_DIR AFTER_DIR PNMOFF_DIR FILE: Ruling JD item 2. The cs0_probe dumps of one world: `before`
(Ruling JA's build, `ron`), `after` (this build, the app's defaults) and `pnmoff` (this build with
`urban_port_near_market` forced off). Prints which towns differ after against before (only moved ports may), whether
pnmoff equals before with the switch off (attribution), housed p10, and per differing town its quay: the share of quay
samples (every 4 m) on the drawn river (lattice '3') or the town's raster water ('4'), quay streets laid, buildings and
housing."""
import json, math, sys
bdir, adir, odir, f = sys.argv[1:5]
def load(d):
    rows = {}
    with open(f"{d}/{f}", encoding="utf-8") as fh:
        head = json.loads(fh.readline())
        for l in fh:
            r = json.loads(l); rows[r["i"]] = r
    return head, rows
def key(r):
    return json.dumps({"c": r.get("c"), "d": r.get("d")}, sort_keys=True)
head, before = load(bdir); _, after = load(adir); _, pnm = load(odir)
assert len(before) == len(after) == len(pnm) > 0, "an empty or short dump"
print(f"{f}: seed {head['seed']} {head['gw']}x{head['gh']}: settlements {len(after)}, laid {sum(1 for r in after.values() if r.get('d'))}")
diff = [i for i in after if key(after[i]) != key(before[i])]
def p10(rows):
    v = sorted(100.0 * r["d"]["pop"] / r["d"]["pop_target"] for r in rows.values() if r.get("d") and r["d"].get("pop_target"))
    return v[int(len(v) * 0.1)] if v else float("nan")
moved_pnm = [i for i in after if key(after[i]) != key(pnm[i])]
print(f"  after against before: {len(diff)} towns differ {diff}; all of them moved by urban_port_near_market (differ from pnmoff): {all(i in moved_pnm for i in diff)}")
print(f"  housed p10 %: before {p10(before):.1f} after {p10(after):.1f} pnmoff {p10(pnm):.1f}")
def on_water(d):
    h = d.get("harbour")
    if not h or len(h["quay"]) < 2: return None
    st, lw, lh, g = d["step"], int(d["gw"]), int(d["gh"]), d["grid"]
    n = w = 0
    for a, b in zip(h["quay"], h["quay"][1:]):
        k = max(1, math.ceil(math.dist(a, b) / 4))
        for t in range(k + 1):
            x, y = a[0] + (b[0] - a[0]) * t / k, a[1] + (b[1] - a[1]) * t / k
            i, j = int(x // st), int(y // st)
            n += 1; w += 0 <= i < lw and 0 <= j < lh and g[j * lw + i] in "1234"
    return f"{w} of {n}"
for i in diff:
    a, b = before[i]["d"], after[i]["d"]
    q = lambda d: sum(1 for e in d["edges"] if e[4] == "quay")
    md = lambda d: min((math.dist(d["market"], p) for p in d["harbour"]["quay"]), default=float("nan")) if d.get("harbour") else float("nan")
    print(f"  #{i} {after[i]['kind']} pop_target {b['pop_target']:.0f} site {b['site_kind']}: quay samples on water {on_water(a)} -> {on_water(b)}; quay streets {q(a)} -> {q(b)}; market->quay {md(a):.0f} -> {md(b):.0f} m; buildings {len(a['buildings'])} -> {len(b['buildings'])}; housed {a['pop']:.0f} -> {b['pop']:.0f} of {b['pop_target']:.0f}; market moved {math.dist(a['market'], b['market']):.1f} m")
