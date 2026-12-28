"""The lava flows of v11s.rs (F lines), by arm or by rule: how they climb on the drawn path, how long they are, how they end, how they meet lakes.
flows_read.py <dir or file> [list the climbers of these arms, comma separated]"""
import collections as C, glob, os, sys
P = sys.argv[1]; L = [l.rstrip('\n').split('|') for f in (sorted(glob.glob(P + '/*.txt')) if os.path.isdir(P) else [P]) for l in open(f, encoding='utf-8', errors='replace')]
F = [l for l in L if l[0] == 'F' and l[11] != 'Fissure']
# F|tag|seed|gw|world|km|kind|setting|vyears|lyears|basaltic|source|len|len_km|net|area|up|endh|end|endc|lake|sharp|line|pts|out
def q(v, p): v = sorted(v); return v[round((len(v) - 1) * p)] if v else float('nan')
print('worlds', len({f[2] for f in F}))
for arm in dict.fromkeys(f[1] for f in F):
    for age, r in (('all  ', [f for f in F if f[1] == arm]), ('young', [f for f in F if f[1] == arm and float(f[8]) < 10000])):
        up = [float(f[16]) for f in r]; g = C.defaultdict(list)
        for f in r: g[f[6][:6] + ' ' + f[11][:4]].append(float(f[13]))
        print(f"{arm:6}{age} flows {len(r):4}; climb over 10 m {sum(u > 10 for u in up):4}, 50 m {sum(u > 50 for u in up):4}, 100 m {sum(u > 100 for u in up):4}, worst {max(up, default=0):5.0f}; in a lake {sum(float(f[20]) > 0 for f in r):3}, out of it again {sum(float(f[24]) > 0 for f in r):3}; length p50 "
              + ', '.join(f'{k} {q(v, .5):.1f} of {len(v)}' for k, v in sorted(g.items())) + '; ends', dict(C.Counter(f[18] for f in r)))
for arm in (sys.argv[2].split(',') if len(sys.argv) > 2 else []):
    for f in F:
        if f[1] == arm and float(f[16]) > 50: print('  climbs', arm, f[2], f'cell {float(f[5]) / int(f[3]):.2f} km', f[6], f[11], 'len', f[13], 'up', f[16], 'end', f[18], 'points', f[23], 'in a lake', f[20])
