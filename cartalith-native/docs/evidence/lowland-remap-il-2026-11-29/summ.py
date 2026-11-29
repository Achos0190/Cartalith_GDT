"""Summarise IL sweep rows: seed means per width per arm. python -I summ.py <log>"""
import re, sys, collections
rows = collections.defaultdict(dict)
pat = re.compile(r"IL seed (\d+) km (\d+) arm (\S+): peak (\d+) share_off ([\d.]+) Lmean_m (-?\d+) shift ([\d.]+) \| L_T (-?[\d.]+) L_frozen ([\d.]+) \| F3000 ([\d.]+) \(n (\d+)\) frozen_land ([\d.]+) \| sea_T (-?[\d.]+) \| median_m (\d+) \| plat ([\d.]+) still ([\d.]+) \(n (\d+)\) \| lake_cells (\d+) \| (.*)")
for line in open(sys.argv[1], encoding='utf-8', errors='replace'):
    i = line.find("IL seed")
    if i < 0: continue
    m = pat.search(line[i:])
    if not m: print("UNPARSED", line[:120]); continue
    g = m.groups()
    d = dict(share=float(g[4]), lm=float(g[5]), shift=float(g[6]), LT=float(g[7]), Lf=float(g[8]), F3=float(g[9]), fl=float(g[11]), sea=float(g[12]), med=float(g[13]), plat=float(g[14]), still=float(g[15]), lake=float(g[17]))
    for kv in g[18].split(", "):
        k, v = kv.rsplit(" ", 1); d[k] = float(v)
    d['trop'] = d['tropDry'] + d['tropWet']
    rows[(int(g[1]), g[2])][int(g[0])] = d
widths = sorted({k[0] for k in rows}); arms = []
for k in rows:
    if k[1] not in arms: arms.append(k[1])
def mean(xs): return sum(xs) / len(xs)
for w in widths:
    off = rows[(w, 'off')]; ii = rows.get((w, 'ii')); ij = rows.get((w, 'ij'))
    seeds = sorted(off)
    print(f"\n== {w} km, seeds {seeds}")
    print(f"{'arm':14} {'dLT':>6} {'dLT rng':>13} {'dLfz':>6} {'F3000':>6} {'frzL':>6} {'dSea':>6} {'med':>5} {'Lm':>5} {'shift':>5} {'plat':>6} {'still':>6} {'lake':>5} | {'desert':>6} {'sav':>5} {'trop':>5} {'boreal':>6} {'tundra':>6} {'ice':>5} | {'des%':>5} {'sav%':>5}")
    for a in arms:
        r = rows.get((w, a))
        if not r or sorted(r) != seeds: continue
        dl = [r[s]['LT'] - off[s]['LT'] for s in seeds]
        f = lambda k: mean([r[s][k] for s in seeds])
        lake = mean([r[s]['lake'] / max(off[s]['lake'], 1) for s in seeds])
        pct = lambda k: 100 * (f(k) - mean([ij[s][k] for s in seeds])) / max(mean([ii[s][k] for s in seeds]) - mean([ij[s][k] for s in seeds]), 1e-9) if ii and ij else float('nan')
        print(f"{a:14} {mean(dl):6.2f} {min(dl):6.2f}..{max(dl):5.2f} {f('Lf') - mean([off[s]['Lf'] for s in seeds]):6.2f} {f('F3'):6.1f} {f('fl'):6.2f} {f('sea') - mean([off[s]['sea'] for s in seeds]):6.2f} {f('med'):5.0f} {f('lm'):5.0f} {f('shift'):5.2f} {f('plat'):6.3f} {f('still'):6.1f} {lake:5.2f} | {f('desert'):6.2f} {f('savanna'):5.2f} {f('trop'):5.2f} {f('boreal'):6.2f} {f('tundra'):6.2f} {f('ice'):5.2f} | {pct('desert'):5.0f} {pct('savanna'):5.0f}")
