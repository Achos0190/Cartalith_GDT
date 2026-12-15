"""CB-3b's bar table: f1 (the switch off), CB-2, CB-3 and CB-3b (this tree), read from the bar scripts' JSON outputs.
f1, CB-2 and CB-3 are CB-3's own files (`causal-belts-cb3-2026-12-14/bars/`: `base_*` holds CB-2's c0, `new_*` CB-3's
c0 and f1; the f1 dumps are byte-equal at every one of these trees); CB-3b's are this lane's `bars/new_*` (c0 only: the
switch off is unchanged, README section 3). CB-3's `cb3_bars.py` with a fourth column. Prints one markdown row per
bar, each world in the order 12345, 31337, 4242, 71077345, 810621, with the count inside the band. Reads:
cb2_measure (CB-S1, CB-S2, B10, B11), br2_measure (B6, B7, pooled collision), br3_measure (B1-B5), br4_measure
(closed basins), coast_metrics (coast D). Usage: python -I cb3b_bars.py <CB-3 bars dir> <CB-3b bars dir>."""
import json, math, os, sys

DIRS = {"cb3": sys.argv[1], "cb3b": sys.argv[2]}
SEEDS = [12345, 31337, 4242, 71077345, 810621]


def load(d, name):
    p = os.path.join(DIRS[d], name)
    if not os.path.exists(p):
        return {}
    d = json.load(open(p))
    return {r["stem"]: r for r in d} if isinstance(d, list) else d


def fmt(v, nd=0):
    if v is None or (isinstance(v, float) and math.isnan(v)):
        return "-"
    return f"{v:.{nd}f}"


def row(title, get, lo, hi, nd=0, worlds=("region3200",), extra=("region800", "world40k")):
    """One row: per arm, the five 3 200 km values with the count in [lo, hi], then 800 km and the planet."""
    out = [title]
    for arm, src in (("f1", "cb3/new"), ("c0", "cb3/base"), ("c0", "cb3/new"), ("c0", "cb3b/new")):
        vals = [get(src, f"region3200_s{s}_{arm}") for s in SEEDS]
        ok = sum(1 for v in vals if v is not None and not math.isnan(v) and lo <= v <= hi)
        n = sum(1 for v in vals if v is not None and not math.isnan(v))
        cell = " ".join(fmt(v, nd) for v in vals) + f" ({ok}/{n})"
        v8 = get(src, f"region800_s123456_{arm}")
        pl = [get(src, f"world40k_s{s}_{arm}") for s in SEEDS]
        pn = [v for v in pl if v is not None and not math.isnan(v)]
        if v8 is not None:
            cell += f"; 800: {fmt(v8, nd)}"
        if pn:
            pok = sum(1 for v in pn if lo <= v <= hi)
            cell += f"; planet " + " ".join(fmt(v, nd) for v in pl) + f" ({pok}/{len(pn)})"
        out.append(cell)
    print("| " + " | ".join(out) + " |")


SRCS = ("cb3/base", "cb3/new", "cb3b/new")
J = {(src, k): load(src.split("/")[0], f"{src.split('/')[1]}_{k}.json") for src in SRCS for k in ("cb2", "br2", "br3", "br4", "coast")}


def g(kind, *path):
    def f(src, stem):
        r = J[(src, kind)].get(stem)
        for k in path:
            if r is None:
                return None
            r = r.get(k) if isinstance(r, dict) else None
        return r
    return f


print("| Bar (band) | f1 | CB-2 | CB-3 | CB-3b |")
print("|---|---|---|---|---|")
row("**CB-S1** section, toe to back foot (150-300 km, 4 of 5)", g("cb2", "cbs1_width_km"), 150, 300)
row("**CB-S2** crest over summits, finished (0.5-0.7)", g("cb2", "cbs2"), 0.5, 0.7, 2)
row("CB-S2 on `E` alone", g("cb2", "env_cbs2"), 0.5, 0.7, 2)
row("**B10** land within 60 deg above 2 km (0.04-0.08; planet)", g("cb2", "b10_above_2km"), 0.04, 0.08, 3)
row("**B10** above 4 km (at most 0.03; planet)", g("cb2", "b10_above_4km"), 0, 0.03, 3)
row("**B11** largest body above 2 km, M km^2 (at most 6; planet)", g("cb2", "b11_largest_Mkm2"), 0, 6, 1)
row("B11 its length, km (at most 8 000; planet)", g("cb2", "b11_largest_length_km"), 0, 8000)
row("B11 bodies of 0.25 M km^2 or more (at least 3; planet)", g("cb2", "b11_bodies_025"), 3, 1e9)
row("land median, m", g("cb2", "land_median_m"), -1e9, 1e9)
row("belt land less `E` where `E` > 1 km, median m", g("cb2", "under_env_m"), -1e9, 1e9)
row("land share", g("cb2", "land_share"), -1, 2, 4)
row("B6 collision width at half relief, per world (90-220 km)", g("br2", "collision", "width"), 90, 220)
row("B7 collision slope, per world (at most 55 m/km)", g("br2", "collision", "slope"), 0, 55)
row("B1 fold coherence (0.10-0.45)", g("br3", "fold", "coherence_med"), 0.10, 0.45, 2)
row("B2 crests per 50 km (3-6)", g("br3", "fold", "crests_per_50km_med"), 3, 6)
row("B3 ridge p90, km (35-70)", g("br3", "fold", "ridge_len_p90_km"), 35, 70)
row("B4 ridge ends per 100 km (6-12)", g("br3", "fold", "ridge_ends_per_100km"), 6, 12, 1)
row("B5 crest spacing, km (5-12)", g("br3", "fold", "spacing_med_km"), 5, 12, 1)
row("closed basins over 25 km^2 in the belt", g("br4", "closed_basins_belt_over_25km2"), -1, 1e9)
row("coast D (1.01-1.27)", g("coast", "D"), 1.01, 1.27, 3)
for src in SRCS:
    d = J[(src, "br2")]
    for k in sorted(d):
        if k.startswith("pooled_") and k.endswith("_collision"):
            r = d[k]
            print(f"pooled {src} {k[7:]}: stations {r.get('stations')} width {fmt(r.get('width'))} km slope {fmt(r.get('slope'))} m/km")
