"""C-7's measurements, pooled: reads c7w's lines and prints the numbers of the README's tables.   pool.py <output> ..."""
import re, sys
from collections import defaultdict
W = defaultdict(dict); L = defaultdict(list)
for f in sys.argv[1:]:
    for l in open(f, encoding='utf-8', errors='replace'):
        if 'W|' not in l: continue
        c = l[l.index('W|'):].rstrip().split('|'); w = (c[1], c[2], c[3], c[4], f.replace('\\', '/').split('/')[-1]); W[w].setdefault(c[5], []).append('|'.join(c[6:]))
num = lambda s: [float(x) for x in re.findall(r'-?\d+\.?\d*', s)]
def grab(k, rx, pick=0): return [(w, re.search(rx, v[k][pick])) for w, v in W.items() if k in v and re.search(rx, v[k][pick])]
print(len(W), 'pairs of worlds')
t = defaultdict(int)
for w, m in grab('count', r'planned (\d+); young (\d+); after the ice (\d+) \(scoria (\d+), strato (\d+), shield (\d+)\); young, too small to be on the map (\d+); young, taken by the collapse (\d+); supervolcano (\d+); domes (\d+) > (\d+), maars (\d+) > (\d+)'):
    for k, v in zip('planned young late scoria strato shield small collapse super dome_off dome_on maar_off maar_on'.split(), m.groups()): t[k] += int(v)
    print(w[0], w[2], w[1], 'km', w[3], 'late', m[3], 'of', m[1], '| domes', m[10], '>', m[11], 'maars', m[12], '>', m[13])
print(dict(t))
m = [(num(v['cones'][0]), w) for w, v in W.items() if 'cones' in v]
print('alone', sum(x[0][0] for x in m), 'lost', [(w[0], x[1]) for x, w in m if x[1]], 'doubled', [(w[0], x[2]) for x, w in m if x[2]], 'lowered', sum(re.search(r'K8 (\d+)', W[w]['cones'][0]) and int(re.search(r'K8 (\d+)', W[w]['cones'][0])[1]) for _, w in m))
for w, v in W.items():
    if 'cones' in v:
        g = re.search(r'grew (-?\d+) m, steps grown by over 50 m (\d+) \(as planned: (-?\d+) m, (\d+)\)', v['cones'][0]); t['wall_on'] += int(g[2]); t['wall_plan'] += int(g[4])
        if int(g[2]) > int(g[4]) or int(g[1]) > int(g[3]) + 1: print('  foot', w[0], w[3], g[0])
print('foot steps over 50 m, now', t['wall_on'], 'as planned', t['wall_plan'])
sh = [(float(re.search(r'share kept (\S+);', c)[1]), w[0], c[:60]) for w, v in W.items() for c in v.get('cone', [])]
print('shares outside 0.8..1.25:', sorted(x for x in sh if not 0.8 <= x[0] <= 1.25)); print('cones', len(sh))
for k in ('finished up', 'finished down', 'K7 down', 'K8 up'):
    r = sorted(((abs(num(v2.split(': ')[1])[0]), w[0], w[3], v2) for w, v in W.items() for v2 in v.get('largest', []) if v2.startswith(k)), reverse=True)
    print(k, *[f'{x[1]} {x[2]} {x[3]}' for x in r[:4]], sep='\n   ')
e = [(num(c.split('least')[1]), w[0], w[3]) for w, v in W.items() for c in v.get('change', []) if c.startswith('elsewhere')]
print('elsewhere least', min((x[0][0], *x[1:]) for x in e), 'most', max((x[0][1], *x[1:]) for x in e))
for k in ('off', 'on'):
    g = [(re.search(r'rivers (\d+) dry (\d+).*lake cells (\d+), on the cones (\d+); land (\d+); towns (\d+) wet (\d+), on a young cone (\d+); people (\d+)', v[k][0]).groups(), w) for w, v in W.items() if k in v]
    s = [sum(int(x[0][i]) for x in g) for i in range(9)]; print(k, dict(zip('rivers dry lakes lakes_on_cones land towns wet towns_on_cone people'.split(), s)))
for k in ('newtown', 'dome', 'moved', 'oldcones', 'rivers', 'ice', 'icy', 'scoria', 'kept', 'rock', 'seam', 'time', 'under'):
    print('--', k)
    for w, v in W.items():
        for c in v.get(k, []): print('  ', w[0], w[3], w[4], c)
