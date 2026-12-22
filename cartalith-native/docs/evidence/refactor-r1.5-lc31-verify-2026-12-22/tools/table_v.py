"""Reads `LV|` lines (several files) and prints one table per world: the counters of today / C-2 / new side by side. Analysis only."""
import re, sys, collections
rows = collections.OrderedDict()
for f in sys.argv[1:]:
    for l in open(f, encoding='utf8'):
        if not l.startswith('LV|'): continue
        p = l.rstrip('\n').split('|')
        if len(p) < 5 or p[1].startswith('towns_new') or p[2] not in ('today', 'c2', 'new'): continue
        w, a, kind = p[1], p[2], p[3]
        d = rows.setdefault(w, {}).setdefault(a, {})
        for kv in p[4:]:
            m = re.match(r'([^=]+?)=(.*)$', kv)
            if m: d[f'{kind}.{m[1]}'] = m[2]
            else: d[f'{kind}.{kv[:30]}'] = kv
keys = None
for w, arms in rows.items():
    print(f'## {w}')
    ks = []
    for a in arms.values():
        for k in a:
            if k not in ks: ks.append(k)
    for k in ks:
        print(f'{k:44}', ' | '.join(f'{arms.get(a, {}).get(k, "-")[:60]:>26}' for a in ('today', 'c2', 'new')))
