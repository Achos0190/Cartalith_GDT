"""Second round's tables from v14.rs' lines.  read2.py <worlds.txt>"""
import re, sys, statistics as S
from collections import defaultdict as D
R = [l.rstrip('\n').split('|') for l in open(sys.argv[1], encoding='utf-8', errors='replace')]
K = {'Cinder': 735, 'Strato': 4900, 'Shield': 10200}; arms = ['-', 'h', 'hf', 'lhcf']; num = lambda s: float(re.search(r'-?[\d.]+|NaN', s)[0])
W = {(r[1], r[2]): r for r in R if r[0] == 'W'}; seeds = [s for a, s in W if a == 'lhcf']; M = {(r[1], r[2]): r for r in R if r[0] == 'M'}
kind = lambda s: 'ordinary' if W['-', s][4] == 'classic' else 'WS'; q = lambda v, p: sorted(v)[round((len(v) - 1) * p)] if v else float('nan')
print(len(seeds), 'worlds complete')
print('# sea floor: seed, archetype, sea level; deepest / middle / 95 % / share over 11 km, off > limit > limit and floor')
for s in seeds: print(s, W['-', s][4], ' > '.join(W[a, s][6][4:] for a in arms), '|', ' > '.join(re.sub(r'floor deepest (\S+) p50 (\S+) p95 (\S+) over 11 km (\S+)', r'\1 \2 \3 \4', W[a, s][13]) for a in ('-', 'h', 'hf')), '| land', ' > '.join(W[a, s][9][5:] for a in arms), '| islands', ' > '.join(W[a, s][12][8:] for a in arms), '| towns', ' > '.join(re.search(r'towns (\d+)', W[a, s][15])[1] for a in arms))
G = D(list)
for r in R:
    if r[0] == 'G' and r[2] in seeds: G[r[1]].append(dict(s=r[2], k=r[5], own=num(r[6]), top=num(r[7]), under=num(r[9]), pile=num(r[10]), pc=num(r[11]), over=int(num(r[12])), ring=num(r[13]), clean=float(r[14].split()[-1]), n=int(r[14].split()[3])))
print('# cones per arm and kind: all; own height over the limit; summit over the middle of the foot ring by more than the limit; the same over the ring without other cones; pile of all cones at the summit over the limit; highest summit over ring; highest pile; above the sea')
for a in ('-', 'h', 'hf', 'lhcf'):
    for k in K:
        v = [g for g in G[a] if g['k'] == k]; L = K[k] * 1.005
        print(f"{a:5}{k:7} all {len(v)} own over {sum(g['own'] > L for g in v)} | stands over {sum(g['top'] - g['ring'] > L for g in v)}, of these alone on their summit {sum(g['top'] - g['ring'] > L and g['over'] <= 1 for g in v)} of {sum(g['over'] <= 1 for g in v)} | clean ring {sum(g['n'] > 5 and g['top'] - g['clean'] > L for g in v)} of {sum(g['n'] > 5 for g in v)} | pile {sum(g['pile'] > L for g in v)} | highest {max(g['top'] - g['ring'] for g in v):.0f} pile {max(max(g['pile'], g['pc']) for g in v):.0f} summit over the sea {max(g['top'] for g in v):.0f} | above the sea {sum(g['top'] > 0 for g in v)}")
V = [s for s in seeds if W['-', s][4] == 'volcanic' and s[0] in '79' and s != '7205' or s == '7205']
print('above the sea, his 15 volcanic', len(V), ' > '.join(str(sum(g['top'] > 0 for g in G[a] if g['s'] in V)) for a in arms), '; all', ' > '.join(str(sum(g['top'] > 0 for g in G[a])) for a in arms))
I = [r for r in R if r[0] == 'I' and r[1] == 'hf' and r[2] in seeds]; c = [(int(num(r[3])), num(r[4][3:]), num(r[5]), num(r[6]), float(re.search(r'at ([\d.]+)', r[7])[1])) for r in I]
print('# islands new against the limit alone (4 cells and more):', len(c), 'on', len({r[2] for r in I}), 'worlds; cells p10 p50 p90', *(q([x[0] for x in c], p) for p in (.1, .5, .9)), '; top m p10 p50 p90', *(q([x[2] for x in c], p) for p in (.1, .5, .9)), '; mean height p50', q([x[3] for x in c], .5), '; with the top on a cone', sum(x[4] < 1 for x in c), '; top under 30 m', sum(x[2] < 30 for x in c), '; not on a cone:', [(r[2], x[0], x[2]) for r, x in zip(I, c) if x[4] >= 1][:20])
print('# first differs off the cones, against off')
for a in ('h', 'hf'):
    for r in R:
        if r[0] == 'D1' and r[1] == a and r[2] in seeds and (a == 'h' or kind(r[2]) != 'ordinary'): print(a, r[2], kind(r[2]), '|'.join(r[3:]))
print('# towns moved against off')
for a in ('h', 'hf', 'lhcf'):
    for kd in ('ordinary', 'WS'):
        t = [[int(x) for x in re.findall(r'\d+', M[a, s][11])] for s in seeds if kind(s) == kd]; print(a, kd, 'worlds', len(t), 'towns', sum(x[0] for x in t), 'moved', sum(x[2] for x in t), 'over 10 km', sum(x[4] for x in t), 'per world', [(s, int(re.findall(r'\d+', M[a, s][11])[2])) for s in seeds if kind(s) == kd])
print('# land off cones, born and gone, hf')
for s in seeds:
    if kind(s) == 'WS': print(s, M['hf', s][8][8:], '|', M['hf', s][9], '| land cells', round(float(W['-', s][9][5:]) * 1024 * 655))
F = D(list)
for r in R:
    if r[0] == 'F' and r[2] in seeds and r[11] != 'Fissure' and float(r[8]) < 1e4: F[r[1]].append((float(r[16]), r[2], r[18], float(r[20])))
print('# lava'); [print(a, 'young flows', len(F[a]), 'climb over 50 m', sum(x[0] > 50 for x in F[a]), 'over 100', sum(x[0] > 100 for x in F[a]), 'worst', max((x[:2] for x in F[a]), default=0), 'part over a lake', sum(x[3] > 0 for x in F[a])) for a in arms]
print('# craters'); [print(a, 'by or in a living crater', sum(1 for r in R if r[0] == 'T' and r[1] == a and r[2] in seeds and r[5] in ('zone 0', 'zone 1')), 'in a dead one', sum(1 for r in R if r[0] == 'T' and r[1] == a and r[2] in seeds and r[5] == 'zone 2')) for a in arms]
print('# rivers climbing over 50 m; worst; land steps'); Sx = {(r[1], r[2]): r for r in R if r[0] == 'S'}
for s in seeds: print(s, ' > '.join(re.search(r'over 50 m (\d+), most (\S+) m', '|'.join(Sx[a, s])).expand(r'\1 (\2 m)') for a in arms), '| step max', ' > '.join(re.search(r'max (\d+), over 500 m (\d+) 1000 m (\d+)', '|'.join(Sx[a, s])).expand(r'\1 (\3)') for a in arms), '|', Sx['-', s][6][:40], '>', Sx['lhcf', s][6][:40])
