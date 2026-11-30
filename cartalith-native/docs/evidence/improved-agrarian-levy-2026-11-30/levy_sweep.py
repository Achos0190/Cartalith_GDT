"""Re-price the improvedAgrarian levy on the 20 FH-R2 harness worlds (Ruling DL's note on Q8).

Reads the `IA row tech improvedAgrarian` lines of `ia_dump_industrial_rows` (g1_baseline.rs) and
re-prices chain 2 analytically: reach = clamp(0.04 + 0.30 s + 0.22 L (+0.1886 khanate), 0, 0.60),
levy = 0.25 pop reach, field = levy * (field / levy as printed). Control: the reconstructed levy must
equal the printed one on every line. Pins nothing. Usage: python -I levy_sweep.py ia_dump.log <b3>
"""
import re, sys

MOB = {"Early_gunpowder": (0.10, 0.20), "Military-fiscal_state": (0.10, 0.25)}
pat = re.compile(r"IA row tech improvedAgrarian (\d+) (\d+) (\d+) f(\d+) gov (\S+) pop (\S+) E (\S+) s (\S+) L (\S+) a (\S+) cf (\S+) fee (\S+) u (\S+) standing (\S+) field (\S+) levy (\S+) band \S+ \S+ era (\S+) order (\S+)")
rows = []
for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    m = pat.search(line)
    if m:
        rows.append(m.groups())
b3 = float(sys.argv[2])
print(f"lines {len(rows)}")
assert len(rows) >= 290, "silently empty input"
def clamp(x): return max(0.0, min(0.60, x))
data = []
for g in rows:
    gov = g[4]; pop, E, s, L, a, cf = map(float, g[5:11]); standing, field, levy = map(float, g[13:16]); era = g[16]
    if pop <= 0:
        continue
    raw = 0.04 + 0.30 * s + 0.22 * L + (0.1886 if gov == "nomad_khanate" else 0.0)
    own = 0.25 * pop * clamp(raw)
    assert abs(own - levy) <= 1e-5 * max(levy, 1.0) + 1e-3, (own, levy, g)
    data.append((gov, pop, E, s, L, cf, standing, field / levy, raw, era, f"{g[0]}/{g[1]}/{g[2]} f{g[3]}"))
print(f"non-empty {len(data)}; control held on all")
eras = {}
for d in data: eras[d[9]] = eras.get(d[9], 0) + 1
print("eras", eras)
cands = [
    ("baseline", lambda d: clamp(d[8])),
    ("D  derived bonus", lambda d: clamp(d[8] + b3)),
    ("D2 half the bonus", lambda d: clamp(d[8] + 0.5 * b3)),
    ("S  0.10 x D", lambda d: clamp(d[8] + 0.1 * b3)),
    ("F  floor at the band's lower edge", lambda d: max(clamp(d[8]), MOB[d[9]][0] * d[5] / 0.25)),
]
for name, rp in cands:
    w = a = b = un = 0
    shares = []
    for d in data:
        reach = rp(d); levy = 0.25 * d[1] * reach; field = levy * d[7]
        if not (d[6] < field < levy): un += 1
        sh = levy / (d[1] * d[5]); shares.append(sh)
        lo, hi = MOB[d[9]]
        if sh > hi: a += 1
        elif sh < lo: b += 1
        else: w += 1
    shares.sort()
    print(f"SWEEP {name}: mobilization within / above / below {w} / {a} / {b}; unordered {un}; median levy {100*shares[len(shares)//2]:.2f} % of citizens")
# Attribution: share of total population vs of citizens at baseline.
base_pop = sorted(0.25 * clamp(d[8]) for d in data)
cfs = sorted(d[5] for d in data)
print(f"baseline median levy {100*base_pop[len(base_pop)//2]:.2f} % of total population; median citizen fraction {cfs[len(cfs)//2]:.3f}")
below_if_pop = sum(1 for d in data if 0.25 * clamp(d[8]) < MOB[d[9]][0])
print(f"below the band's lower edge if read as a share of total population: {below_if_pop} of {len(data)}")
