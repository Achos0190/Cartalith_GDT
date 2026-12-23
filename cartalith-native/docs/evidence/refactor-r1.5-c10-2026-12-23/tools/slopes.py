"""Which land loses its slope: the median slope of each part of the land, with the cover over today, out of `c10.rs`'s `slope_` lines.  slopes.py <file> ..."""
import sys
d = {}; P = []
for f in sys.argv[1:]:
    for l in open(f, encoding='utf-8', errors='replace'):
        i = l.find('T|')
        if i >= 0 and '|slope_' in l:
            _, w, _, k, v = l[i:].rstrip('\n').split('|', 4); k = k[6:]
            if k not in P: P.append(k)
            d.setdefault(w, {})[k] = [float(x) for x in v.split()]
KM = dict(R1=150, R2=150, S10=150, R3=400, S5=400, R4=800, R5=800, R6=800, S1=800, S2=800, S6=800, R7=1600, R8=1600, S3=1600, R9=3200, R10=3200, S4=3200, S7=6400)
G = [('all worlds', lambda w: True), ('150 to 400 km', lambda w: KM.get(w, 1e9) <= 400), ('800 to 6 400 km', lambda w: 800 <= KM.get(w, 1e9) <= 6400), ('planets', lambda w: w not in KM)]
print(f"{'part of the land':34}{'share':>7}" + ''.join(f'{n:>17}' for n, _ in G))
loss = {}
for k in P:
    v = {w: q[k] for w, q in d.items() if k in q}
    share = sum(q[k][0] / q['all land'][0] for q in d.values() if k in q) / len(d)
    row = f'{k:34}{100 * share:6.0f}%'
    for _, on in G:
        s = [x for w, x in v.items() if on(w)]; a, b = sum(x[1] for x in s), sum(x[2] for x in s); row += f"{(f'{b / a:.3f} ({len(s)})' if a else '-'):>17}"
    # The mean slope moved, each part weighted by its share of its own world.
    loss[k] = sum((x[2] - x[1]) * x[0] / d[w]['all land'][0] for w, x in v.items())
    print(row)
t = sum(v for k, v in loss.items() if k.startswith(('  ', 'inside', 'a margin')))
print('\nshare of the loss, each part weighted by its area in its world: ' + ', '.join(f"{k.strip()} {100 * v / t:.0f} %" for k, v in loss.items() if k.startswith(('  ', 'inside', 'a margin'))))
worst = sorted(((q['all land'][2] - q['all land'][1], w) for w, q in d.items()))[:5]
print('the worlds that lose most: ' + ', '.join(f"{w} ({KM.get(w, 'planet')} km) {d[w]['all land'][1]:.4f} > {d[w]['all land'][2]:.4f}" for _, w in worst))
