"""Sums my counts over worlds: sums.py <flats.txt> ... (V| lines of `hollows_over_20m`, `carve_depth`, `flats`)"""
import re, sys
S = {}
seen = set()
for f in sys.argv[1:]:
    for l in open(f, encoding='utf-8', errors='replace'):
        t = l.rstrip().split('|')
        if t[0] != 'V' or len(t) < 5 or t[3] not in ('hollows_over_20m', 'carve_depth', 'flats', 'rivers', 'straight'): continue
        k = (t[1], t[2], t[3])
        if k in seen: continue
        seen.add(k)
        for x in t[4:]:
            m = re.fullmatch(r'([A-Za-z0-9_]+)=(-?\d+)', x)
            if m: S.setdefault((t[3], m[1]), {}).setdefault(t[2], {})[t[1]] = int(m[2])
for (a, b), v in S.items():
    o, n = v.get('before', {}), v.get('after', {}); w = sorted(set(o) & set(n))
    if w: print(f'{a:18}{b:44}{len(w):3} worlds {sum(o[x] for x in w):>10} -> {sum(n[x] for x in w):>10}   ' + ' '.join(f'{x}:{o[x]}>{n[x]}' for x in w if o[x] != n[x])[:330])
