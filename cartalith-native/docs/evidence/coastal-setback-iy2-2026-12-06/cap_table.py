"""cap_table.py: Ruling IY item 2, the 600 m cap's interaction. Reads the cs0_probe dumps of the arms (off, A, C, B)
and the IZTRACE lines of the off arm's log (one per box that holds sea under the badge's 2 %), and prints, per sliver
town, what each arm does with it. Usage: python cap_table.py RUNS_DIR SEED GW ARM [ARM ...]"""
import json, math, re, sys
runs, seed, gw = sys.argv[1], sys.argv[2], sys.argv[3]
arms = sys.argv[4:]
def load(arm):
    rows = {}
    with open(f"{runs}/{arm}/w{seed}_{gw}.jsonl", encoding="utf-8") as f:
        head = json.loads(f.readline())
        for l in f:
            r = json.loads(l)
            rows[r["i"]] = r
    return head, rows
def trace(arm):
    out = []
    pat = re.compile(r"IZTRACE bx ([\d.]+) by ([\d.]+) box (\d+)x(\d+) raster_sea_cells (\d+) true_sea_cells (\d+) centre_sea_m (\S+) centre_true_m (\S+) sliver (\w+)")
    for l in open(f"{runs}/{arm}/probe_{seed}_{gw}.log", encoding="utf-8", errors="replace"):
        m = pat.search(l)
        if m:
            num = lambda s: float(s[5:-1]) if s.startswith("Some(") else None
            out.append(dict(bx=float(m[1]), by=float(m[2]), wm=int(m[3]), hm=int(m[4]), raster=int(m[5]), true=int(m[6]), d_raster=num(m[7]), d_true=num(m[8]), sliver=m[9] == "true"))
    return out
head, off = load("off")
tr = trace("off")
data = {a: load(a)[1] for a in arms}
# A sliver town: a laid town whose layout box (wm x hm) has a trace line within 1.5 cells of its cell.
slivers = {}
for i, r in off.items():
    d = r.get("d")
    if not d:
        continue
    for t in tr:
        # The layout box is the reference's or a bank town's grown one; a town laid round a bank origin has its box
        # centre up to a cell and a half from its cell. The box of the layout's own size wins.
        if abs(t["bx"] - r["x"]) <= 1.5 and abs(t["by"] - r["y"]) <= 1.5 and (i not in slivers or (t["wm"], t["hm"]) == (int(d["wm"]), int(d["hm"]))):
            slivers[i] = t
print(f"seed {seed} at {gw}: {len(off)} settlements, {sum(1 for r in off.values() if r.get('d'))} laid; boxes holding sea under 2 %: {len(slivers)}")
cap = 600.0
within = [i for i, t in slivers.items() if t["d_raster"] is not None and t["d_raster"] <= cap]
within_true = [i for i, t in slivers.items() if t["d_true"] is not None and t["d_true"] <= cap]
print(f"  nearest raster sea within {cap:.0f} m of the box centre: {len(within)} {sorted(within)}; past it: {len(slivers) - len(within)}")
print(f"  nearest below-sea-level raster sea within {cap:.0f} m: {len(within_true)} {sorted(within_true)}; past it or none: {len(slivers) - len(within_true)}")
def sb(d):
    s = d.get("setback")
    return s["text"] if s else "-"
for i in sorted(slivers):
    t, r = slivers[i], off[i]
    d0 = r["d"]
    print(f"#{i} {r['kind']} pop {r['pop']} site {d0['site_kind']} box {t['wm']}x{t['hm']} sea cells {t['true']} (raster {t['raster']}) centre->sea {t['d_raster']} (below sea level {t['d_true']})")
    print(f"    off: housed {d0['pop']:.0f}/{d0['pop_target']:.0f} setback [{sb(d0)}] landing {bool(d0.get('landing'))}")
    for a in arms:
        d = data[a][i].get("d")
        if not d:
            print(f"    {a}: NOT LAID"); continue
        mv = math.dist(d["market"], d0["market"])
        ld = d.get("landing")
        print(f"    {a}: housed {d['pop']:.0f} ({100 * d['pop'] / max(d0['pop'], 1):.0f} %) market moved {mv:.0f} m setback [{sb(d)}] refused {d.get('setback_refused')} landing {('hard' if ld.get('hard') else 'yes') + f' {ld[chr(119)+chr(97)+chr(108)+chr(107)+chr(95)+chr(109)]:.0f} m' if ld else 'no'} buildings {len(d['buildings'])} (off {len(d0['buildings'])})")
for a in arms:
    moved = [i for i in off if off[i].get("d") and data[a][i].get("d") and (math.dist(data[a][i]["d"]["market"], off[i]["d"]["market"]) > 1e-6 or len(data[a][i]["d"]["buildings"]) != len(off[i]["d"]["buildings"]))]
    other = [i for i in moved if i not in slivers]
    refused = [i for i in slivers if data[a][i].get("d") and data[a][i]["d"].get("setback_refused") and not off[i]["d"].get("setback_refused")]
    hards = [i for i in off if data[a][i].get("d") and (data[a][i]["d"].get("landing") or {}).get("hard")]
    print(f"arm {a}: layouts that differ from off {len(moved)} {sorted(moved)}; of them not a sliver town {other}; sliver towns the guard refused {sorted(refused)}; hards {sorted(hards)}")
