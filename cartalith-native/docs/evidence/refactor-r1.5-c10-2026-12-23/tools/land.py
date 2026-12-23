"""Bar 6 out of `c10.rs`'s `land` and `moved` lines: the land with the cover against today's, per world and summed.  land.py <file> ..."""
import sys
d = {}
for f in sys.argv[1:]:
    for l in open(f, encoding='utf-8', errors='replace'):
        i = l.find('T|')
        if i >= 0:
            _, w, a, k, v = l[i:].rstrip('\n').split('|', 4)
            if k in ('land', 'moved'): d.setdefault(w, {})[a, k] = v
N = ['land', 'sea', 'h50', 'h90', 'slope50', 'slope95', 'lakes', 'lake cells', 'lakes 1-3', 'hollows', 'river cells', 'in the sea', 'dry ends']
S = {n: [0.0, 0.0] for n in N}; same = 0; ws = [w for w in d if ('cover', 'land') in d[w]]
print(f"{'':5}" + ''.join(f'{n:>19}' for n in N if n != 'sea') + '   sea level')
for w in ws:
    a, b = d[w]['today', 'land'].split(), d[w]['cover', 'land'].split(); row = ''
    for n, x, y in zip(N, a, b):
        if n == 'sea': same += x == y; continue
        x, y = float(x), float(y); S[n][0] += x; S[n][1] += y
        q = '{:.4f}' if 'slope' in n else '{:.0f}'
        row += f"{q.format(x) + ' > ' + q.format(y):>19}"
    print(f'{w:5}{row}   {"same" if a[1] == b[1] else "OTHER"}')
print('\nsummed over the worlds, cover against today: ' + ', '.join(f"{n} {y / x:.3f}" if x else f"{n} {x:.0f} > {y:.0f}" for n, (x, y) in S.items() if n != 'sea') + f'; sea level the same on {same} of {len(ws)}')
print()
for w in ws: print(f"{w:5}{d[w]['cover', 'moved']}")
