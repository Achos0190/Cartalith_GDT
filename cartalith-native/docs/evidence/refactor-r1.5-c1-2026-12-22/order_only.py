"""GT-trace for a moved stage: two trace logs or reference records, world by world. Each world's rows must be equal once
sorted, and the unsorted difference must be only `S7 resistance` moved to directly before `S6 orogen relief`.
  order_only.py <old> <new>"""
import re, sys
def read(f):
    w, cur = {}, None
    for l in open(f, encoding='utf-8', errors='replace').read().splitlines():
        m = re.search(r'STAGE_TRACE\|.*|WORLD\|.*|COAST \w+ s\d+ \w+: land [\d.]+, height digest 0x\w+', l)
        if l.startswith('== '): cur = w.setdefault(l, [])
        elif m:
            if not m[0].startswith('WORLD') and '|S1 init|' in m[0] and cur is not None and not any(k.startswith('== ') for k in w): cur = None
            if cur is None: cur = w.setdefault(f'world {len(w)}', [])
            cur.append(m[0])
    return w
a, b = read(sys.argv[1]), read(sys.argv[2])
assert list(a) == list(b) and a, 'the worlds differ'
def moved(rows):
    i = next(k for k, r in enumerate(rows) if '|S7 resistance|' in r); j = next(k for k, r in enumerate(rows) if '|S6 orogen relief|' in r)
    assert i == j + 1, (i, j)
    return rows[:j] + [rows[i], rows[j]] + rows[i + 1:]
bad = 0
for w in a:
    s, m, same = sorted(a[w]) == sorted(b[w]), moved(a[w]) == b[w], a[w] == b[w]
    if not (s and m) or same: bad += 1; print('BAD', w, 'sorted equal', s, 'only the one row moved', m)
print(f'{len(a)} worlds, {sum(map(len, a.values()))} rows: sorted equal and only S7 moved ahead of S6 in {len(a) - bad}')
sys.exit(bad > 0)
