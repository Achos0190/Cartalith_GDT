"""The bars out of c4.rs's lines: bars.py <file with the off arm> <file with the on arm>. One row a world, then the means."""
import re, sys
def read(f):
    d = {}
    for l in open(f, encoding='utf-8', errors='replace'):
        p = l.rstrip('\n').split('|', 4)
        if p[0] == 'T': d.setdefault(p[2], {}).setdefault(p[1], {})[p[3]] = p[4]
    return d
a, b = read(sys.argv[1])['off'], read(sys.argv[2])['on']
def c(q, k): m = re.search(k, q); return float(m[1])
V = r'(-?[\d.]+|NaN)'
S = {}
def pair(x, y, key, pat): return c(x[key], pat), c(y[key], pat)
for w in b:
    if w not in a: continue
    x, y = a[w], b[w]
    P = lambda key, pat: pair(x, y, key, pat)
    q = {'crystalline/siliciclastic': P('slope_ratio', 'siliciclastic ' + V), 'crystalline/shale': P('slope_ratio', 'shale ' + V), 'rock explains %': P('explained', V), 'relief follows hardness': P('follows', V), 'crystalline higher %': P('contacts', 'higher ' + V), 'by m': P('contacts', 'p50 ' + V),
         'shield slope': P('shield', 'slope ' + V), 'shield relief': P('shield', 'relief ' + V), 'limestone slope': P('slope_all', 'lime ' + V), 'plains slope': P('plains', 'slope ' + V), 'plains slope p90': P('plains', r'slope \S+ ' + V), 'plains relief': P('plains', 'relief ' + V),
         'sea m': P('curve', 'sea ' + V), 'h10': P('curve', 'p10 ' + V), 'h50': P('curve', 'p50 ' + V), 'h90': P('curve', 'p90 ' + V), 'land': P('water', 'land ' + V), 'lakes': P('water', 'lakes ' + V), 'lake cells': P('water', ' cells ' + V), 'lakes outside belts': P('water', 'belts ' + V), 'hollows': P('water', 'hollows ' + V),
         'in the sea': P('water', 'insea ' + V), 'dry': P('water', 'dry ' + V), 'lone %': P('grid', 'cells ' + V), 'x/y': P('grid', 'over y ' + V), 'facing %': P('grid', 'grid ' + V), 'secs': P('who', 'secs ' + V)}
    print(f"{w:4} sea {'same' if x['water'].split()[3] == y['water'].split()[3] else 'MOVED'}; " + '; '.join(f'{k} {u:g}>{v:g}' for k, (u, v) in q.items()))
    z = [f"{k[5:]} {c(y[k], 'p50 ' + V) / max(c(x[k], 'p50 ' + V), 1):.3f} {c(y[k], 'p90 ' + V) / max(c(x[k], 'p90 ' + V), 1):.3f}" for k in y if k.startswith('zone_') and k in x]
    print('     zones, new over today, middle and 90th: ' + ', '.join(z) + (('; date line ' + x['seam'] + ' > ' + y['seam']) if 'seam' in y else ''))
    for k, v in q.items():
        if v[0] == v[0] and v[1] == v[1]: S.setdefault(k, []).append(v)
print('MEANS ' + '; '.join(f"{k} {sum(t[0] for t in v) / len(v):.4g}>{sum(t[1] for t in v) / len(v):.4g} (x{sum(t[1] for t in v) / max(sum(t[0] for t in v), 1e-12):.3f}, new {min(t[1] for t in v):g} to {max(t[1] for t in v):g})" for k, v in S.items()))
