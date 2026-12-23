"""C-8's tables out of `compare.rs`'s `C8|world|arm|name|value` lines.  table.py <compare.txt>"""
import sys
from collections import defaultdict
d = defaultdict(dict); worlds = []
for l in open(sys.argv[1], encoding='utf-8'):
    i = l.find('C8|')
    if i < 0: continue
    _, w, arm, k, v = l[i:].rstrip('\n').split('|', 4)
    if w not in worlds: worlds.append(w)
    d[w, arm][k] = v
NAMES = ['granite', 'basalt', 'andesite', 'limestone', 'sandstone', 'shale', 'metam.']
print('Rock classes, % of the land: label > column. "same": cells whose class does not change')
print(f"{'world':9}{'same':>6}  " + ''.join(f'{n:>13}' for n in NAMES))
tot = {a: [0.0] * 7 for a in ('label', 'column')}
for w in worlds:
    a, b = ([100 * float(x) for x in d[w, s]['classes'].split()] for s in ('label', 'column'))
    for s, v in (('label', a), ('column', b)): tot[s] = [x + y / len(worlds) for x, y in zip(tot[s], v)]
    print(f"{w:9}{100 * float(d[w, 'both']['same_class']):6.0f}  " + ''.join(f'{x:6.0f} >{y:4.0f} ' for x, y in zip(a, b)))
print(f"{'mean':9}{'':6}  " + ''.join(f'{x:6.0f} >{y:4.0f} ' for x, y in zip(tot['label'], tot['column'])))
print('\nSoil, people, towns: label > column')
for w in worlds:
    a, b = d[w, 'label'], d[w, 'column']
    q = lambda k, f='{:.3f}': f.format(float(a[k])) + ' > ' + f.format(float(b[k]))
    print(f"{w:9} soil mean {q('soil_mean')}, best tenth {q('soil_p90')} | people on the land {float(b['people_on_land']) / max(float(a['people_on_land']), 1):.2f} x, in towns {float(b['people_in_towns']) / max(float(a['people_in_towns']), 1):.2f} x | places {a['towns']} > {b['towns']}, ways {a['ways']} > {b['ways']} | {b['stay']}; of the ten largest {b['largest_stay']} stand")
    print(f"{'':9} {a['kinds']}  >  {b['kinds']}")
KEYS = [k[4:] for k in d[worlds[0], 'label'] if k.startswith('res_')]
print('\nWhere a resource is found, % of the land: label > column (mean of the worlds, then each)')
for k in KEYS:
    p = [(100 * float(d[w, 'label']['res_' + k].split()[0]), 100 * float(d[w, 'column']['res_' + k].split()[0])) for w in worlds]
    m = [(float(d[w, 'label']['res_' + k].split()[1]), float(d[w, 'column']['res_' + k].split()[1])) for w in worlds]
    n = len(p)
    print(f"{k:11}{sum(x for x, _ in p) / n:5.0f} >{sum(y for _, y in p) / n:4.0f}   mean richness {sum(x for x, _ in m) / n:.3f} > {sum(y for _, y in m) / n:.3f}   " + ' '.join(f'{x:.0f}>{y:.0f}' for x, y in p))
print('\nPlaces that sell and buy, all worlds: label > column')
for what in ('sells', 'buys'):
    c = {s: defaultdict(int) for s in ('label', 'column')}
    for w in worlds:
        for s in c:
            for t in filter(None, d[w, s][what].split(', ')):
                k, n = t.split(); c[s][k] += int(n)
    print(what, ', '.join(f"{k} {c['label'][k]} > {c['column'][k]}" for k in sorted(set(c['label']) | set(c['column']))))
beds = [w for w in worlds if (w, 'column+beds') in d]
if beds: print('\nWith the beds lifted as well (rebound_lifts_beds), against the column alone')
for w in beds:
    b, e = d[w, 'column'], d[w, 'column+beds']
    print(f"{w:9} classes {b['classes']} > {e['classes']}; places {b['towns']} > {e['towns']}; {e['stay']} (against the label)")
