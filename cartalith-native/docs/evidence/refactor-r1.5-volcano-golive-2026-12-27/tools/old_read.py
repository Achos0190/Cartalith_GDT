"""Old projects opened with the switches off and on, judged: every member of the re-saved archives, and every picture byte by byte.
old_read.py <dir> <arm a> <arm b> [again]   reads what old_open.gd wrote"""
import glob, json, os, struct, sys, zipfile, zstandard
class Archive:  # `zipfile` cannot unpack Zstandard, so those members are cut out by hand (refactor-r1.5-c7-on-2026-12-27/tools/old_save.py)
    def __init__(self, path): self.raw = open(path, 'rb').read(); self.z = zipfile.ZipFile(path); self.namelist = self.z.namelist
    def read(self, n):
        i = self.z.getinfo(n)
        if i.compress_type != 93: return self.z.read(n)
        a, b = struct.unpack('<HH', self.raw[i.header_offset + 26:i.header_offset + 30]); at = i.header_offset + 30 + a + b
        return zstandard.ZstdDecompressor().decompress(self.raw[at:at + i.compress_size], max_output_size=i.file_size)
R, A, B = sys.argv[1:4]; again = sys.argv[4:] == ['again']
flat = lambda j, k='': {x: y for n, v in j.items() for x, y in flat(v, k + n + '.').items()} if isinstance(j, dict) else {k[:-1]: j}
same_archives = same_pics = pics = 0; moved = {}
names = sorted({os.path.basename(p).split(f'.{A}.')[0] for p in glob.glob(f'{R}/*.{A}.ctl')}) if not again else sorted({os.path.basename(p).split(f'.{A}.')[0] for p in glob.glob(f'{R}/*.{A}.again.ctl')})
for n in names:
    e = '.again.ctl' if again else '.ctl'
    a, b = (Archive(f'{R}/{n}.{x}{e}') for x in (A, B))
    assert set(a.namelist()) == set(b.namelist()), n
    differ = [m for m in a.namelist() if a.read(m) != b.read(m)]
    pa, pb = (flat(json.loads(z.read('params.json'))) for z in (a, b))
    keys = sorted({k.replace('cartalith.', '', 1) for k in set(pa) | set(pb) if pa.get(k) != pb.get(k)})
    line = f'{n}: {len(a.namelist())} members, {len(differ)} differ {differ if len(differ) < 6 else ""}; settings that differ {keys}'
    same_archives += set(differ) <= {'params.json'}
    if not again:
        la, lb = (open(f'{R}/{n}.{x}.pics.txt').read().split('\n')[:-1] for x in (A, B)); assert len(la) == len(lb) and la
        off = []
        for x, y in zip(la, lb):
            pics += 1
            if x == y: same_pics += 1; continue
            i, what = x.split('|')[:2]
            p, q = (open(f'{R}/{n}.{s}.{i}.raw', 'rb').read() for s in (A, B)); assert len(p) == len(q)
            d = [k for k in range(0, len(p), 4) if p[k:k + 4] != q[k:k + 4]]
            off.append(f'{what} {len(d)} px of {len(p) // 4}'); moved[what] = moved.get(what, 0) + 1
        line += f'; pictures {len(la) - len(off)} of {len(la)} the same' + (': ' + ', '.join(off) if off else '')
    print(line)
print(f'== {A} against {B}{" generated again" if again else ""}: {len(names)} projects; archives equal but for params.json {same_archives}; pictures equal {same_pics} of {pics}; by picture {moved}')
