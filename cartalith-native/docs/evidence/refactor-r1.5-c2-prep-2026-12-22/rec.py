"""The recorded traces before and after a commit that only adds, drops or renames trace rows. For every world: once the `--new`
rows a world did not print before are dropped, and the old rows renamed (`--rename Old=New`), every trace row and every WORLD
line is equal, in the same order.
  rec.py <old record> <new record> [--rename Old=New]... [--new row]..."""
import sys
def read(f):
    w, cur = {}, None
    for l in open(f, encoding='utf-8').read().splitlines():
        if l.startswith('== '): cur = w.setdefault(l, [])
        else: cur.append(l)
    return w
a, b = read(sys.argv[1]), read(sys.argv[2]); ren, new = {}, set()
for k, v in zip(sys.argv[3::2], sys.argv[4::2]):
    if k == '--rename': o, n = v.split('='); ren[o] = n
    else: assert k == '--new'; new.add(v)
name = lambda l: l.split('|')[2] if l.startswith('STAGE_TRACE') else ''
def old(l):
    c = l.split('|')
    if name(l) in ren: c[2] = ren[name(l)]
    return '|'.join(c)
extra = [w for w in b if w not in a]; assert [w for w in b if w in a] == list(a) and len(a) >= 17
bad = dropped = 0
for w in a:
    x = [old(l) for l in a[w]]; had = {name(l) for l in x}
    y = [l for l in b[w] if name(l) not in new - had]; dropped += len(b[w]) - len(y)
    if x != y:
        bad += 1; print('BAD', w, *next(((p, q) for p, q in zip(x, y) if p != q), (len(x), len(y))), sep='\n  ')
print(f'{len(a)} worlds, {sum(map(len, a.values()))} old lines: equal in {len(a) - bad} worlds; {dropped} new rows dropped; worlds added: {extra}')
sys.exit(bad > 0)
