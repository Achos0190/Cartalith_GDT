"""Planet Earth-band table: seed means of land-below-500 m annual mean T per 10-degree band, vs Earth (recalled zonal means)."""
import re, sys, collections
# Earth's zonal-mean annual surface air temperature, land and ocean, per 10-degree band (RECALLED from reanalysis
# climatologies such as NCEP/NCAR and ERA5 zonal-mean plots, e.g. Hartmann 2016 "Global Physical Climatology" ch. 1;
# to be confirmed against a tabulated source). Band key = lower edge.
EARTH = {'N0': 26.5, 'N10': 26.0, 'N20': 23.0, 'N30': 17.5, 'N40': 10.0, 'N50': 3.0, 'N60': -4.0, 'N70': -12.0, 'N80': -18.0,
         'S0': 26.0, 'S10': 24.5, 'S20': 21.0, 'S30': 16.0, 'S40': 10.0, 'S50': 3.0, 'S60': -6.0, 'S70': -25.0, 'S80': -45.0}
rows = collections.defaultdict(dict); glob = collections.defaultdict(dict)
for line in open(sys.argv[1], encoding='utf-8', errors='replace'):
    m = re.search(r"BAND seed (\d+) arm (\S+): global (-?[\d.]+) land (-?[\d.]+) sea (-?[\d.]+) \| (.*)", line)
    if not m: continue
    s, a = int(m[1]), m[2]
    glob[a][s] = tuple(float(x) for x in m.groups()[2:5])
    for b in m[6].split(", "):
        p = b.split(" ")
        rows[a].setdefault(p[0], {})[s] = (float(p[1]), int(p[2].strip("()"))) if p[1] != '-' else None
arms = list(rows)
print(f"{'band':5} {'Earth':>6} " + " ".join(f"{a:>14}" for a in arms))
for k in [f"{h}{l}" for h in "NS" for l in range(0, 90, 10)]:
    out = []
    for a in arms:
        v = [x for x in rows[a].get(k, {}).values() if x]
        if not v: out.append(f"{'-':>14}"); continue
        t = sum(x[0] for x in v) / len(v); n = sum(x[1] for x in v) // len(v)
        d = t - EARTH[k]
        out.append(f"{t:6.1f}({d:+5.1f}){'*' if abs(d) > 3 else ' '}")
    print(f"{k:5} {EARTH[k]:6.1f} " + " ".join(out))
print("seeds with no lowland in a band are left out of that band's mean; * = beyond +-3 C of Earth")
for a in arms:
    g = list(glob[a].values()); n = len(g)
    print(f"{a:10} global {sum(x[0] for x in g)/n:6.2f}  land {sum(x[1] for x in g)/n:6.2f}  sea {sum(x[2] for x in g)/n:6.2f}  (Earth about 14-15 global, land about 8-9, sea about 17; recalled)")
