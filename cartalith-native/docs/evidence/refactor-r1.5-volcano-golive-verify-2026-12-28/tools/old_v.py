"""The checker's old projects judged.  old_v.py <dir>   made/opened by old_v.gd: arms base (the working branch, cf8fb59b9), head (fd91b2c98), nolava (head with the two drawn lava changes off)."""
import glob, json, os, struct, sys, zipfile, zstandard, numpy as np
R = sys.argv[1]
class Archive:
    def __init__(s, p): s.raw = open(p, 'rb').read(); s.z = zipfile.ZipFile(p); s.names = s.z.namelist()
    def read(s, n):
        i = s.z.getinfo(n)
        if i.compress_type != 93: return s.z.read(n)
        a, b = struct.unpack('<HH', s.raw[i.header_offset + 26:i.header_offset + 30]); at = i.header_offset + 30 + a + b
        return zstandard.ZstdDecompressor().decompress(s.raw[at:at + i.compress_size], max_output_size=i.file_size)
def flat(j, k=''): return {x: y for n, v in j.items() for x, y in flat(v, k + n + '.').items()} if isinstance(j, dict) else {k[:-1]: j}
def cmp(a, b):
    A, B = Archive(a), Archive(b); d = sorted(set(A.names) ^ set(B.names)) + [n for n in A.names if n in B.names and A.read(n) != B.read(n)]
    p, q = (flat(json.loads(x.read('params.json'))) for x in (A, B)); return d, sorted(k.replace('cartalith.', '', 1) for k in set(p) | set(q) if p.get(k) != q.get(k))
def grid(z, n):  # delta-shuffled f32: a byte shuffle over the deltas of the values' bits (SAVEFILE_COMPAT.md); not needed to compare, only equality is
    return z.read(n)
def beside(p):
    """Settlements in a living or dormant crater or within 4 km of its rim (at most the upper half of the flank), and in an extinct crater. Rim: the table's own crater, else 0.05, 0.06 and 0.3 of the radius are guesses, so rows without one are counted apart."""
    z = Archive(p); pr = json.loads(z.read('project.json')); w = pr['world']; km = w['map_width_km'] / w['grid_width']; s = json.loads(z.read('entities/settlements.json'))['settlements']; hit = []
    for v in pr.get('geology', {}).get('volcanoes', []):
        if v['kind'] not in ('strato', 'shield') or v.get('years') is None or v['years'] >= 500_000 or not v.get('crater'): continue
        rim = v['crater'][1] * v['r']; reach = rim + min(4 / km, (v['r'] - rim) * .5)
        for t in s:
            d = abs(t['x'] - v['cx']); d = min(d, w['grid_width'] - d) if w['wrap_x'] else d
            if (d * d + (t['y'] - v['cy']) ** 2) ** .5 <= reach: hit.append(t['name'])
    return len(s), len(set(hit))
tot = {}
for f in sorted(glob.glob(R + '/*.base.ctl')):
    n = os.path.basename(f).split('.')[0]; line = [n]
    for arm in ('head', 'nolava'):
        if not os.path.exists(f'{R}/{n}.{arm}.pics.txt'): continue
        d, k = cmp(f, f'{R}/{n}.{arm}.ctl'); a, b = (open(f'{R}/{n}.{x}.pics.txt').read().split('\n')[:-1] for x in ('base', arm)); assert len(a) == len(b) > 60
        same = 0; most = 0; big = 0; where = ''; styles = set()
        for x, y in zip(a, b):
            if x == y: same += 1; continue
            i, what = x.split('|')[:2]; P, Q = (np.frombuffer(zstandard.ZstdDecompressor().decompressobj().decompress(open(f'{R}/{n}.{s}.{i}.raw', 'rb').read()), np.uint8).reshape(-1, 4)[:, :3].astype(int) for s in ('base', arm))
            c = (P != Q).any(1).mean() * 100; most = max(most, c if 'tile' not in what else 0); big = max(big, c); styles.add(what.split(' tile')[0]); where = what if c == big else where
        line.append(f'{arm}: members that differ {d}, settings {k}; pictures {same} of {len(a)} the same, most of a whole map {most:.2f} %, of any picture {big:.2f} % ({where}), {len(styles)} styles')
        t = tot.setdefault(arm, [0, 0, 0, 0]); t[0] += set(d) <= {'params.json'}; t[1] += same; t[2] += len(a); t[3] += same < len(a)
    for m in ('recompute', 'again'):
        g = f'{R}/{n}.head.{m}.ctl'
        if os.path.exists(g):
            d, _ = cmp(f'{R}/{n}.head.ctl', g); land = [x for x in d if 'heightmap' in x]; rec = json.loads(Archive(g).read('project.json')).get('substrate', {}).get('sea_floor_settled')
            line.append(f'{m}: {len(d)} members differ, the land {"MOVED" if land else "the same"}, sea floor recorded {rec}, settlements (and beside a living crater) {beside(f"{R}/{n}.head.ctl")} then {beside(g)}')
    g, h = f'{R}/{n}.head.again.ctl', f'{R}/{n}.new.ctl'
    if os.path.exists(g) and os.path.exists(h): line.append(f'generated again against a new world of the same settings: members that differ {cmp(g, h)}')
    print('\n   '.join(line))
print({k: dict(archives_equal_but_params=v[0], pictures_equal=v[1], pictures=v[2], projects_with_a_changed_picture=v[3]) for k, v in tot.items()})
