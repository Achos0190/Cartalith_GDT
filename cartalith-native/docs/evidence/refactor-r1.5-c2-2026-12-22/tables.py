"""The README's tables from the CTM lines of `causal_measure`.
  tables.py <log>... [--subject=<subject>] [--keys=<a,b,..>]      one row a world, `before -> after`"""
import re, sys
logs = [a for a in sys.argv[1:] if not a.startswith('--')]; opt = dict(a[2:].split('=', 1) for a in sys.argv[1:] if a.startswith('--'))
D = {}
for f in logs:
    for l in re.findall(r'CTM\|.*', open(f, encoding='utf-8', errors='replace').read()):
        _, tag, arm, sub, *kv = l.strip().split('|'); D.setdefault((tag, sub), {})[arm] = dict(x.split('=', 1) for x in kv)
for sub in opt.get('subject', 'land,lakes,rivers,comb,volcanoes,ice,drawn_ice,moved').split(','):
    rows = [(t, v) for (t, s), v in D.items() if s == sub]
    if not rows: continue
    keys = opt['keys'].split(',') if 'keys' in opt else list(next(iter(rows[0][1].values())))
    print(f'\n{sub}\n| World | ' + ' | '.join(keys) + ' |\n|' + '---|' * (len(keys) + 1)); tot = {}
    for t, v in rows:
        a, b = v.get('before', {}), v.get('after', {}); c = []
        for k in keys:
            x, y = a.get(k, '-'), b.get(k, '-'); c.append(y if x == '-' else x if x == y else f'{x} -> {y}')
            for n, z in (('b', x), ('a', y)):
                try: tot[k, n] = tot.get((k, n), 0) + float(z)
                except ValueError: pass
        print(f'| {t} | ' + ' | '.join(c) + ' |')
    print('| **sum** | ' + ' | '.join(f"{tot.get((k, 'b'), 0):.10g} -> {tot.get((k, 'a'), 0):.10g}" for k in keys) + ' |')
