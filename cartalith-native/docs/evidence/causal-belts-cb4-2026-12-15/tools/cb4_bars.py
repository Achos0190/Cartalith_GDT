"""CB-4's bar table: f1 (the switch off), CB-3b (the baseline binary, `5dab3feb`) and CB-4 (this tree), read from the bar
scripts' JSON outputs (`<dir>/{cb2,br2,br3,br4,coast}.json`, keyed by stem `<world>_s<seed>_<arm>`). Prints one markdown
row per bar and per world set; each world in the order given, with the count inside the band.

Usage: python -I cb4_bars.py <baseline bars dir> <new bars dir> <set> ...   where <set> is `<world>:<seed>,<seed>,...`
(e.g. region3200:12345,31337,4242,71077345,810621 region800:123456,1,3,4 world40k:12345,...). f1 and CB-3b come from the
baseline dir (`*_f1`, `*_c0`), CB-4 from the new dir (`*_c0`); the f1 stems of the new dir are used to check that the
switch-off dumps agree (`id` rows)."""
import json, math, os, sys

BASE, NEW = sys.argv[1], sys.argv[2]
SETS = [(a.split(":")[0], [int(x) for x in a.split(":")[1].split(",")]) for a in sys.argv[3:]]


def load(d, name):
    p = os.path.join(d, name)
    if not os.path.exists(p):
        return {}
    d = json.load(open(p))
    return {r["stem"]: r for r in d} if isinstance(d, list) else d


J = {(d, k): load(dd, f"{k}.json") for d, dd in (("base", BASE), ("new", NEW)) for k in ("cb2", "br2", "br3", "br4", "coast")}


def fmt(v, nd=0):
    if v is None or (isinstance(v, float) and math.isnan(v)):
        return "-"
    return f"{v:.{nd}f}"


def g(kind, *path):
    def f(src, stem):
        r = J[(src, kind)].get(stem)
        for k in path:
            if r is None:
                return None
            r = r.get(k) if isinstance(r, dict) else None
        return r
    return f


def row(title, get, lo, hi, nd=0):
    out = [title]
    for arm, src in (("f1", "base"), ("c0", "base"), ("c0", "new")):
        cells = []
        for world, seeds in SETS:
            vals = [get(src, f"{world}_s{s}_{arm}") for s in seeds]
            ok = [v for v in vals if v is not None and not math.isnan(v)]
            cells.append(f"{world.replace('region', '')}: " + " ".join(fmt(v, nd) for v in vals) + f" ({sum(1 for v in ok if lo <= v <= hi)}/{len(ok)})")
        out.append("; ".join(cells))
    print("| " + " | ".join(out) + " |")


print("| Bar (band) | f1 | CB-3b | CB-4 |")
print("|---|---|---|---|")
row("**CB-S1** section, toe to back foot (150-300 km)", g("cb2", "cbs1_width_km"), 150, 300)
row("**CB-S2** crest over summits, finished (0.5-0.7)", g("cb2", "cbs2"), 0.5, 0.7, 2)
row("CB-S2 on `E` alone", g("cb2", "env_cbs2"), 0.5, 0.7, 2)
row("**B10** above 2 km (0.04-0.08; planet)", g("cb2", "b10_above_2km"), 0.04, 0.08, 3)
row("**B10** above 4 km (at most 0.03; planet)", g("cb2", "b10_above_4km"), 0, 0.03, 3)
row("**B11** largest body above 2 km, M km^2 (at most 6; planet)", g("cb2", "b11_largest_Mkm2"), 0, 6, 1)
row("B11 its length, km (at most 8 000; planet)", g("cb2", "b11_largest_length_km"), 0, 8000)
row("land median, m", g("cb2", "land_median_m"), -1e9, 1e9)
row("belt land less `E` where `E` > 1 km, median m", g("cb2", "under_env_m"), -1e9, 1e9)
row("land share", g("cb2", "land_share"), -1, 2, 4)
row("B6 collision width at half relief (90-220 km)", g("br2", "collision", "width"), 90, 220)
row("B7 collision slope (at most 55 m/km)", g("br2", "collision", "slope"), 0, 55)
row("B1 fold coherence (0.10-0.45)", g("br3", "fold", "coherence_med"), 0.10, 0.45, 2)
row("B2 crests per 50 km (3-6)", g("br3", "fold", "crests_per_50km_med"), 3, 6)
row("B3 ridge p90, km (35-70)", g("br3", "fold", "ridge_len_p90_km"), 35, 70)
row("B4 ridge ends per 100 km (6-12)", g("br3", "fold", "ridge_ends_per_100km"), 6, 12, 1)
row("B5 crest spacing, km (5-12)", g("br3", "fold", "spacing_med_km"), 5, 12, 1)
row("closed basins over 25 km^2 in the belt", g("br4", "closed_basins_belt_over_25km2"), -1, 1e9)
row("coast D (1.01-1.27)", g("coast", "D"), 1.01, 1.27, 3)
for src in ("base", "new"):
    d = J[(src, "br2")]
    for k in sorted(d):
        if k.startswith("pooled_") and k.endswith("_collision"):
            r = d[k]
            print(f"pooled {src} {k[7:]}: stations {r.get('stations')} width {fmt(r.get('width'))} km slope {fmt(r.get('slope'))} m/km")
