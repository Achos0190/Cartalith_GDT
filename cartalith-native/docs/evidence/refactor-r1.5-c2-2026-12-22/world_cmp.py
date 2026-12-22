"""GT-world compared by line name (from C-2 on, `params.<field>` is one line per parameter, so a new switch adds a line and moves none):
every recorded line must be present and equal, and every extra line must be one of the keys named.
  world_cmp.py <record> <run log or lines> [allowed extra, such as params.causal_tail]...
A record of the old form (one `params` line a route) is compared without those lines, and they are counted."""
import re, sys
def read(f):
    d = {}
    for l in re.findall(r'WDIG\|.*', open(f, encoding='utf-8', errors='replace').read()):
        _, route, name, dig = l.strip().split('|'); assert (route, name) not in d, l; d[route, name] = dig
    return d
a, b, extra = read(sys.argv[1]), read(sys.argv[2]), set(sys.argv[3:])
old = [k for k in a if k[1] == 'params']; a = {k: v for k, v in a.items() if k not in old}
if old: b = {k: v for k, v in b.items() if not k[1].startswith('params.')}
bad = [(k, a[k], b.get(k)) for k in a if b.get(k) != a[k]]; new = sorted({k[1] for k in b if k not in a} - extra)
print(f'{len(a)} recorded lines, {len(a) - len(bad)} equal; {len(b) - len(a)} extra lines, not allowed: {new[:9]}; {len(old)} whole-table params lines not compared')
for x in bad[:9]: print('  MOVED', x)
sys.exit(bool(bad or new or not a))
