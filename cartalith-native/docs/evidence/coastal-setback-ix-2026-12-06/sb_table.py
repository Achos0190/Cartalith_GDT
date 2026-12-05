"""sb_table.py DUMP...: per town, the setback record of each cs0_probe dump (text, or '-' for none), for towns where any dump differs
or all record a coast setback. Prints i, kind, pop, then one column per dump."""
import json, sys
dumps = []
for p in sys.argv[1:]:
    rows = {}
    with open(p, encoding='utf-8') as f:
        next(f)
        for line in f:
            r = json.loads(line)
            d = r.get('d') or {}
            sb = d.get('setback')
            m = d.get('market')
            rows[r['i']] = (r['kind'], r['pop'], (sb or {}).get('text', '-') if sb and sb.get('water') == 'coast' else ('river' if sb else '-'), d.get('setback_refused', False), m, d.get('pop'), d.get('pop_target'))
    dumps.append(rows)
n_diff = 0
for i in sorted(dumps[0]):
    cols = [d.get(i, ('', 0, '?', False, None, None, None)) for d in dumps]
    texts = [c[2] + (' REFUSED' if c[3] else '') for c in cols]
    moved = any(c[4] != cols[0][4] for c in cols)
    if len(set(texts)) > 1 or moved:
        n_diff += 1
        print(i, cols[0][0], cols[0][1], '|', ' | '.join(texts), '| housed', ' '.join('%s/%s' % (c[5] and round(c[5]), c[6] and round(c[6])) for c in cols))
print('towns that differ:', n_diff, 'of', len(dumps[0]))
for k, d in enumerate(dumps):
    print(sys.argv[1 + k], 'coast records', sum(1 for v in d.values() if v[2] not in ('-', 'river')), 'refused', sum(1 for v in d.values() if v[3]))
