"""Reads crater.rs's logs: per set of worlds and arm the sums, the worlds with a wet living crater, and the worlds whose hash differs between two logs. crater_read.py <log> [<log before>]"""
import re, sys
from collections import Counter, defaultdict
K = ('living', 'raised', 'plugs', 'walls', 'steep', 'own', 'near'); N = {'plugs': 'cells raised over 100 m', 'walls': 'steps over 100 m the drying makes', 'steep': 'steps over 100 m in and round living craters', 'own': 'lake cells in living craters, by owner', 'near': 'the same, by distance to the rim', 'living': 'living volcanoes', 'raised': 'cells raised'}
def read(p):
    s, w, h, most = defaultdict(Counter), defaultdict(set), {}, defaultdict(float)
    for l in open(p, encoding='utf-8', errors='replace'):
        if l.startswith('H|'): _, k, d = l.strip().split('|'); h[k] = d
        if not l.startswith('M|'): continue
        c = l.strip().split('|'); st, seed = c[1].split()[:2]
        for a in c[2:]:
            arm, r = a.split(':', 1); g = re.search(r'living (\d+) raised (\d+) most (\d+) m plugs (\d+) walls (\d+) steep (\d+) wet (\d+)/(\d+)', r).groups(); key = (st, arm)
            for k, v in zip(K, (g[0], g[1], g[3], g[4], g[5], g[6], g[7])): s[key][k] += int(v)
            s[key]['worlds'] += 1; most[key] = max(most[key], float(g[2]))
            if int(g[6]) + int(g[7]): w[key].add(seed)
    return s, w, h, most
A = read(sys.argv[1])
for key in sorted(A[0]):
    c = A[0][key]; print(f"{key[0]} {key[1]}: {c['worlds']} worlds; " + ', '.join(f'{N[k]} {c[k]}' for k in K) + f'; highest raise {A[3][key]:.0f} m; wet on {sorted(A[1][key])}')
if len(sys.argv) > 2:
    B = read(sys.argv[2])
    for arm in ('today', 'on'):
        both = [k for k in A[2] if k in B[2] and k.endswith(' ' + arm)]; d = [k.split()[0] for k in both if A[2][k] != B[2][k]]
        print(f'{arm}: {len(d)} of {len(both)} worlds differ between the two logs' + (f': {d}' if d else ''))
