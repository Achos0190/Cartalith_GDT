"""Tables from worlds.txt (v11.rs `worlds`).  read.py <worlds.txt>"""
import sys, re, collections as C, statistics as S
L = [l.rstrip('\n').split('|') for l in open(sys.argv[1], encoding='utf-8', errors='replace')]
OWN = lambda s: 5501 <= int(s) <= 5525
VOLC = {9601, 9604, 9606, 9607, 9610, 9611, 9103, 7106, 9414, 9419, 9104, 9108, 9201, 9203, 7205}
def q(v, p): v = sorted(v); return v[round((len(v) - 1) * p)] if v else float('nan')
sea = {(l[1], l[2]): float(l[6].split()[1]) for l in L if l[0] == 'W'}
print('worlds', len({l[2] for l in L if l[0] == 'W'}), 'own', len({l[2] for l in L if l[0] == 'W' and OWN(l[2])}))
print('\n# A flows: kind of world, arm')
F = [l for l in L if l[0] == 'F']
# F|tag|seed|gw|world|km|kind|setting|vyears|lyears|basaltic|source|len|len_km|net|area|up|endh|end|endc|lake|sharp|line|pts
def rows(own, arm, young=True): return [f for f in F if own(f[2]) and f[1] == arm and f[11] != 'Fissure' and (not young or float(f[8]) < 10000)]
for name, own in (('own 25', OWN), ('regions', lambda s: OWN(s) and int(s) < 5520), ('planets', lambda s: OWN(s) and int(s) >= 5520), ('his 17', lambda s: not OWN(s))):
    for arm in ('-', 'l', 'h', 'lhc'):
        r = rows(own, arm); up = [float(f[16]) for f in r]
        print(f'{name:8} {arm:4} young flows {len(r):4}, all {len(rows(own, arm, False)):4}; climb over 10 m {sum(u > 10 for u in up)}, 50 m {sum(u > 50 for u in up)}, 100 m {sum(u > 100 for u in up)}, 500 m {sum(u > 500 for u in up)}, worst {max(up, default=0):.0f} m; ends', dict(C.Counter(f[18] for f in r)))
        if arm in ('l', 'lhc'):
            for f in r:
                if float(f[16]) > 50: print('     climbs', f[2], f[6], f[11], 'len', f[13], 'up', f[16], 'end', f[18])
print('\n# A lengths km: kind (source Vent / FissureFed)  n, p50, p90, max, width p50 max (area/length), area max; regions then planets')
for nm, own in (('regions', lambda s: int(s) not in (5520,5521,5522,5523,5524,5525,9610,9611,9414,9419,9201,9203,7205)), ('planets', lambda s: int(s) in (5520,5521,5522,5523,5524,5525,9610,9611,9414,9419,9201,9203,7205))):
    for arm in ('-', 'lhc'):
        g = C.defaultdict(list)
        for f in rows(own, arm): g[f[6], f[11]].append((float(f[13]), float(f[15]) / max(float(f[13]), 1e-9), float(f[15])))
        for k, v in sorted(g.items()): print(f'{nm} {arm:4} {k[0]:14} {k[1]:10} n {len(v):4} len {q([x[0] for x in v], .5):6.2f} {q([x[0] for x in v], .9):6.2f} {max(x[0] for x in v):6.2f}  width {q([x[1] for x in v], .5):5.2f} {max(x[1] for x in v):5.2f}  area {q([x[2] for x in v], .5):7.2f} {max(x[2] for x in v):7.1f}')
print('\n# A ends: at the sea, how high the ground at the end; flows over lakes; sharp turns; line')
for arm in ('-', 'lhc'):
    r = [f for f in F if f[1] == arm and f[11] != 'Fissure']; s = [f for f in r if f[18] == 'Sea']
    print(arm, 'reach sea', len(s), 'classes at the end', dict(C.Counter(f[19] for f in s)), 'depth there p50 max', q([-float(f[17]) for f in s], .5), max([-float(f[17]) for f in s], default=0),
          '| flows with a part over a lake', sum(float(f[20]) > 0 for f in r), 'over half', sum(float(f[20]) > .5 for f in r), 'on', len({f[2] for f in r if float(f[20]) > 0}), 'worlds | ends in a lake', sum(f[19] == '2' for f in r), '| flows with turns over 90 degrees', sum(int(f[21]) > 0 for f in r), 'most', max(int(f[21]) for f in r), '| ends at the date line', sum(f[22] == 'true' for f in r), '| net/length p50', round(q([float(f[14]) / max(float(f[13]), 1e-9) for f in r], .5), 2), 'p10', round(q([float(f[14]) / max(float(f[13]), 1e-9) for f in r], .1), 2))
print('\n# B heights: E|tag|seed|gw|arch|i|kind|setting|years|r|table h|top|foot|top-foot|xy')
E = [l for l in L if l[0] == 'E']
hi = {'Cinder': 735, 'Strato': 4900, 'Shield': 10200}
for name, own in (('own ordinary (sea 0.42)', lambda e: OWN(e[2]) and e[4] == 'classic'), ('own high sea', lambda e: OWN(e[2]) and sea['-', e[2]] > .6), ('own others', lambda e: OWN(e[2]) and e[4] != 'classic' and sea['-', e[2]] <= .6), ('his 15', lambda e: int(e[2]) in VOLC)):
    for k in hi:
        for arm in ('-', 'h'):
            v = [e for e in E if own(e) and e[6] == k and e[1] == arm]
            if v: t = [float(e[10]) for e in v]; g = [float(e[13]) for e in v]; print(f'{name:24} {k:7} {arm} n {len(v):4} new-built p50 {q(t,.5):7.0f} p90 {q(t,.9):7.0f} max {max(t):7.0f}; over the limit {sum(x > hi[k] * 1.005 for x in t):3}; exactly at it {sum(abs(x - hi[k]) < hi[k] * .005 for x in t):3}; on finished ground, top over the ring at its foot p50 {q(g,.5):7.0f} max {max(g):7.0f}; land tops {sum(float(e[11]) > 0 for e in v)}')
print('\n# islands and land, per world: volcano tops over the sea, islands of 4 / 40 cells, land share, towns, people')
W = {(l[1], l[2]): l for l in L if l[0] == 'W'}
def wl(a, s):
    l = W[a, s]; e = [x for x in E if x[1] == a and x[2] == s]; i = l[12].split(); t = l[15].split()
    return sum(float(x[11]) > 0 for x in e), int(i[1]), int(i[2]), float(l[9].split()[1]), int(t[1]), int(t[5]), l[6], l[13], len(e)
for title, sel in (('his 15 volcanic', lambda s: int(s) in VOLC), ('own, high sea', lambda s: OWN(s) and sea['-', s] > .6), ('own, others', lambda s: OWN(s) and sea['-', s] <= .6)):
    tot = [[0] * 6, [0] * 6]
    for s in sorted({k[1] for k in W if sel(k[1])}):
        if ('h', s) not in W: continue
        a, b = wl('-', s), wl('h', s); print(f'{s} {a[6]} > {b[6]} cones over the sea {a[0]} > {b[0]} of {a[8]}, islands {a[1]}/{a[2]} > {b[1]}/{b[2]}, land {a[3]:.4f} > {b[3]:.4f}, towns {a[4]} > {b[4]}, people {a[5]} > {b[5]}; {a[7]} > {b[7]}')
        for k in range(6): tot[0][k] += a[k]; tot[1][k] += b[k]
    print('  sum', title, 'cones', tot[0][0], '>', tot[1][0], 'islands', tot[0][1], '>', tot[1][1], '/ of 40 cells', tot[0][2], '>', tot[1][2], 'towns', tot[0][4], '>', tot[1][4], 'people', tot[0][5], '>', tot[1][5])
print('\n# towns by craters')
for own in (OWN, lambda s: not OWN(s)):
    for arm in ('-', 'c', 'h', 'lhc'):
        v = [l for l in L if l[0] == 'C' and l[1] == arm and own(l[2])]; n = [[int(x) for x in re.findall(r'(?:crater|rim|slopes) (\d+)', l[5])] for l in v]
        print(arm, 'worlds', len(v), 'settlements', sum(int(l[4].split()[1]) for l in v), 'in living crater / by rim / dead crater / slopes', [sum(c) for c in zip(*n)])
for l in L:
    if l[0] == 'T' and l[1] in ('-', 'c', 'h', 'lhc'): print(' '.join(l))
print('\n# shape'); 
for l in L:
    if l[0] == 'S' and l[1] in ('-', 'lhc'): print(' '.join(l))
print('\n# moved')
for l in L:
    if l[0] == 'M': print(' '.join(l))
