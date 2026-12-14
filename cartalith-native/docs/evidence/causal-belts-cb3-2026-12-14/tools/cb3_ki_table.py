"""Section 11.6's table (CB-3, first pass) from `peak_refit_harness::measure_frozen_ki`'s log with
KI_ARMS="off/earth;ii/earth;ki/earth;off/earth/causal;ii/earth/causal;ki/earth/causal": per width and arm, the median
over seeds (min..max) of the quantities Rulings IE-KI accepted: the peak (the unit anchor), land share, median land
metres, frozen land share, the desert and savanna shares (Ruling IL's guides), lake cells and lakes (Ruling II), and from
the SPLIT rows the highest land (Ruling IE's summit), the median of land with no belt and of belt land, and the belt's
share of land. Several logs may be given: a later log's row replaces an earlier one's for the same seed, width and arm
(CB-3 re-ran 800-2 400 km after the gate fix). Usage: python -I cb3_ki_table.py <log> [<log> ...]"""
import re, sys, statistics as st
lines = {}
for path in sys.argv[1:]:
    for line in open(path, encoding="utf-8", errors="replace"):
        # The runner's header can share a line with the first row.
        m = re.search(r"(KI|SPLIT|GAIN) seed (\d+) km (\d+) arm (\S+): (.*)", line.strip())
        if m:
            lines[m.groups()[:4]] = m.group(5)
rows = {}
for (kind, seed, km, arm), rest in lines.items():
    if kind == "GAIN":
        continue
    r = rows.setdefault((int(km), arm), {})
    def put(k, v):
        r.setdefault(k, []).append(float(v))
    if kind == "KI":
        for k, pat in (("peak", r"peak (\d+)"), ("land%", r"land ([\d.]+)%"), ("median_m", r"median_m (-?\d+)"),
                       ("frozen", r"frozen_land ([\d.]+)"), ("desert", r"desert ([\d.]+)"), ("savanna", r"savanna ([\d.]+)"),
                       ("lake_cells", r"lake_cells (\d+)"), ("lakes", r"lakes (\d+)")):
            v = re.search(pat, rest)
            if v:
                put(k, v.group(1))
    else:
        for k, pat in (("top", r"top (-?\d+)"), ("nobelt_p50", r"no-belt median_m (-?\d+)"), ("belt_p50", r"\| belt median_m (-?\d+)"),
                       ("belt_share", r"belt share of land ([\d.]+)")):
            v = re.search(pat, rest)
            if v:
                put(k, v.group(1))
keys = ["peak", "land%", "median_m", "frozen", "desert", "savanna", "lake_cells", "lakes", "top", "nobelt_p50", "belt_p50", "belt_share"]
DIGITS = {"land%": 2, "frozen": 1, "desert": 1, "savanna": 1, "belt_share": 3}  # percent of land, except the share
def fmt(k, v):
    if not v:
        return "-"
    d = DIGITS.get(k, 0)
    f = lambda x: f"{x:.{d}f}"
    return f"{f(st.median(v))} ({f(min(v))}..{f(max(v))})"
print("| km | arm | n | " + " | ".join(keys) + " |")
print("|" + "---|" * (len(keys) + 3))
for (km, arm) in sorted(rows):
    r = rows[(km, arm)]
    print(f"| {km} | {arm} | {len(r.get('peak', []))} | " + " | ".join(fmt(k, r.get(k)) for k in keys) + " |")

# The paired moves, switch off -> on, seed by seed (median over seeds and range): what CB-3 moves on each base arm,
# and Ruling KI's own guide within each switch state (frozen land of `ki` over `ii`, minus 1: "about 15 % above").
seeds = {}
for (kind, seed, km, arm), rest in lines.items():
    if kind == "KI":
        g = {k: float(re.search(p, rest).group(1)) for k, p in (("peak", r"peak (\d+)"), ("median_m", r"median_m (-?\d+)"),
             ("frozen", r"frozen_land ([\d.]+)"), ("desert", r"desert ([\d.]+)"), ("savanna", r"savanna ([\d.]+)"),
             ("lake_cells", r"lake_cells (\d+)"), ("lakes", r"lakes (\d+)"), ("land", r"land ([\d.]+)%"))}
        seeds.setdefault((int(km), int(seed)), {})[arm] = g
def rng(v, d=0):
    return "-" if not v else f"{st.median(v):+.{d}f} ({min(v):+.{d}f}..{max(v):+.{d}f})"
print()
print("| km | base | n | peak m | land pts | median m | frozen pts | desert pts | savanna pts | lake cells | lakes | KI guide off | KI guide on |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for km in sorted({k for k, _ in seeds}):
    for base in ("off", "ii", "ki"):
        pairs = [(a[f"{base}/earth"], a[f"{base}/earth/causal"], a) for (w, s), a in seeds.items()
                 if w == km and f"{base}/earth" in a and f"{base}/earth/causal" in a]
        d = lambda k: [b[k] - a[k] for a, b, _ in pairs]
        guide = lambda suf: [x[f"ki/earth{suf}"]["frozen"] / x[f"ii/earth{suf}"]["frozen"] * 100 - 100 for _, _, x in pairs
                             if f"ki/earth{suf}" in x and f"ii/earth{suf}" in x and x[f"ii/earth{suf}"]["frozen"] > 0]
        g_off, g_on = (guide(""), guide("/causal")) if base == "ki" else ([], [])
        print(f"| {km} | {base} | {len(pairs)} | {rng(d('peak'))} | {rng(d('land'), 2)} | {rng(d('median_m'))} | {rng(d('frozen'), 1)} | "
              f"{rng(d('desert'), 1)} | {rng(d('savanna'), 1)} | {rng(d('lake_cells'))} | {rng(d('lakes'))} | {rng(g_off)} % | {rng(g_on)} % |")
