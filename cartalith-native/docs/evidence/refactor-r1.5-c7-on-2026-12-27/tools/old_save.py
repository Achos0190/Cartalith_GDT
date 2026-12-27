"""C-7 on: what opening and generating an old save again did, member by member of the archives `old_save.gd` wrote.  old_save.py <out dir> <old archive> ...
For each archive X: X as it was, X.opened (opened and saved by the library with the switch on), X.on (generated again) and X.off (generated again with the switch off)."""
import json, os, struct, sys, zipfile
import numpy as np
import zstandard
class Archive:  # `zipfile` before Python 3.14 cannot unpack method 93 (Zstandard), so those members are cut out of the file by hand
    def __init__(self, path): self.raw = open(path, 'rb').read(); self.z = zipfile.ZipFile(path)
    def namelist(self): return self.z.namelist()
    def read(self, n):
        i = self.z.getinfo(n)
        if i.compress_type != 93: return self.z.read(n)
        a, b = struct.unpack('<HH', self.raw[i.header_offset + 26:i.header_offset + 30]); at = i.header_offset + 30 + a + b
        return zstandard.ZstdDecompressor().decompress(self.raw[at:at + i.compress_size], max_output_size=i.file_size)
def height(z, gw):
    n = next(i for i in z.namelist() if i.startswith('rasters/heightmap')); b = np.frombuffer(z.read(n), np.uint8); assert '.delta-shuffled.f32' in n
    u = np.stack(np.split(b, 4)).T.copy().view('<u4').ravel().reshape(-1, gw)  # the four byte planes together again, then the running sum along each row
    return np.cumsum(u, axis=1, dtype='<u4').view('<f4')
def params(z): return json.loads(z.read('params.json'))
def flat(d, p=''): return {k2: v2 for k, v in d.items() for k2, v2 in (flat(v, p + k + '.') if isinstance(v, dict) else {p + k: v}).items()}
def compare(a, b, what):
    na, nb = set(a.namelist()), set(b.namelist()); same = [n for n in na & nb if a.read(n) == b.read(n)]; diff = sorted((na & nb) - set(same))
    print(f'  {what}: {len(same)} of {len(na)} members equal to the byte; other: {diff or "none"}; gone: {sorted(na - nb) or "none"}; new: {sorted(nb - na) or "none"}')
    pa, pb = flat(params(a)), flat(params(b)); d = {k: (pa.get(k), pb.get(k)) for k in sorted(set(pa) | set(pb)) if pa.get(k) != pb.get(k)}
    if d: print('    params.json:', '; '.join(f'{k} {v[0]} > {v[1]}' for k, v in list(d.items())[:16]), f'({len(d)} in all)')
    return diff
out = sys.argv[1]
for src in sys.argv[2:]:
    # `m`: metres in one unit of height, as the app reads them
    tag = os.path.splitext(os.path.basename(src))[0]; z = {k: Archive(f) for k, f in [('old', src)] + [(k, f'{out}/{tag}.{k}.ctl') for k in ('opened', 'on', 'off')]}
    w = {k: json.loads(v.read('project.json'))['world'] for k, v in z.items()}; h = {k: height(v, w['old']['grid_width']) for k, v in z.items()}; m = params(z['old'])['cartalith']['peak_m'] / (1 - w['old']['sea_level']); print(tag, h['old'].size, 'cells; sea level', *(v['sea_level'] for v in w.values()))
    compare(z['old'], z['opened'], 'opened and saved, against the old file')
    for x, y, what in (('old', 'off', 'generated again, switch off, against the old land'), ('old', 'on', 'generated again, switch on, against the old land'), ('off', 'on', 'switch on against off')):
        d = np.abs(h[x].astype(float) - h[y]) * m; n = np.count_nonzero(d); t = [len(json.loads(z[k].read('entities/settlements.json')).get('settlements', [])) for k in (x, y)]
        print(f'  {what}: {n} of {d.size} cells have another height ({100 * n / d.size:.2f} %; over 1 m {100 * np.mean(d > 1):.2f} %, over 10 m {100 * np.mean(d > 10):.2f} %, over 100 m {100 * np.mean(d > 100):.2f} %), largest {d.max():.0f} m; towns {t[0]} > {t[1]}')
