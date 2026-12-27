"""The sea's colour by depth, per look, on screen, in tiles and in an export, of on_v.gd's `sea` frames.  sea_read.py <pics dir>
OKLab times 100; the middle colour of the sea cells in each band of depth. 'gap' is the colour distance to the ordinary map 24601 in the same band; 'spread' the distance between shallow and deep."""
import sys, os, numpy as np
from PIL import Image
P = sys.argv[1] + '/sea_%s_%s_%s.png'
def lab(c):
    v = c / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    m = np.cbrt(v @ np.array([[.4122214708, .5363325363, .0514459949], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]).T)
    return 100 * (m @ np.array([[.2104542553, .793617785, -.0040720468], [1.9779984951, -2.428592205, .4505937099], [.0259040371, .7827717662, -.808675766]]).T)
B = [20, 200, 1000, 2000, 3500, 5000, 7000, 12000]
def bands(w, arm, look, kind, margin=0):
    p = P % (w, arm, look + '_' + kind if kind else look)
    if not os.path.exists(p): return None
    im = np.asarray(Image.open(p).convert('RGB')).astype(float)
    if margin: im = im[margin:-margin, margin:-margin]
    c = C[w, arm]; H = 655 if w != '5523' else c[:, 1].max() + 1
    y = np.clip(((c[:, 1] + .5) / H * im.shape[0]).astype(int), 0, im.shape[0] - 1); x = np.clip(((c[:, 0] + .5) / 1024 * im.shape[1]).astype(int), 0, im.shape[1] - 1)
    l = lab(im[y, x]); d = -c[:, 2]; return [np.median(l[(d >= a) & (d < b)], 0) if ((d >= a) & (d < b)).sum() > 30 else None for a, b in zip(B, B[1:])]
C = {}
for w, a in (('7106', 'off'), ('7106', 'lhcf'), ('24601', 'lhcf'), ('5523', 'off'), ('5523', 'lhcf')):
    p = f'{sys.argv[1]}/sea_{w}_{a}_cells.txt'
    if os.path.exists(p): C[w, a] = np.loadtxt(p)
looks = 'naturalvibrant default antique ink watercolor print village atlas imhofrelief blueprint inkwash woodcut vintageatlas nautical night celtoon tanakarelief satelliterelief view_elevation view_flow'.split()
f = lambda v: ' '.join('  . ' if q is None else f'{q[0]:4.0f}' for q in v)
print('lightness per band of depth, metres:', B)
for k in looks:
    kinds = [''] if k.startswith('view') else ['screen', 'tiles', 'export']
    for kd in kinds:
        t = {}
        for w, a in C:
            v = bands(w, a, k, kd, 29 if kd == 'export' and k not in ('satelliterelief',) else 0)
            if v: t[w, a] = v
        if ('7106', 'lhcf') not in t: continue
        o = t.get(('24601', 'lhcf')); gap = [np.linalg.norm(x - y) for x, y in zip(t['7106', 'lhcf'], o) if x is not None and y is not None] if o else [0]
        val = lambda v: [q for q in v if q is not None]
        sp = lambda v: np.linalg.norm(val(v)[0] - val(v)[-1])
        print(f"{k:16}{kd:7}" + ' | '.join(f'{w} {a}: {f(v)} spread {sp(v):.0f}' for (w, a), v in t.items()), f'| gap to 24601 at most {max(gap):.1f}')
