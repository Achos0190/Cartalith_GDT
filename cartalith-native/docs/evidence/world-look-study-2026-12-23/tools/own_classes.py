"""World-look study: the fantasy table's classes measured on our own whole-map pictures, by the world's own data.
  own_classes.py <out dir of wl_tiles.gd> <arm> <json out> <tag> ...
The picture is reduced to 480 px and median-filtered (7 px) exactly as the eight fantasy maps were. A class is a set of pixels chosen by
the world's grids, never by the picture's colour (labelled judgements, after `render::material_weights`' own ramps):
  snow t < -6 C | desert rain < 0.10 and t > 22 | dry_grass rain 0.12..0.22, t > 5 | grass rain 0.27..0.45, t > 5 | forest rain > 0.58, t > 5
  rock: the highest 4 % of land that is not snow | shallow / middle / deep: sea cells by depth, the shallowest 20 %, the middle, the deepest 30 %."""
import sys, json, os, numpy as np
from PIL import Image, ImageFilter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
out, arm, dst = sys.argv[1:4]; res = {}
names = ['grass', 'dry_grass', 'forest', 'desert', 'rock', 'snow', 'shallow', 'middle', 'deep']
for tag in sys.argv[4:]:
    im = Image.open(f'{out}/{tag}_whole_{arm}.png').convert('RGB'); im = im.resize((480, round(im.size[1] * 480 / im.size[0])), Image.LANCZOS).filter(ImageFilter.MedianFilter(7))
    q = W.lab(np.asarray(im, float) / 255); h, w = q.shape[:2]
    src = os.environ.get('WL_GRIDS', out)
    g = {n: np.asarray(Image.fromarray(W.grid(f'{src}/{tag}_{n}.f32')).resize((w, h), Image.NEAREST if n == 'water' else Image.BILINEAR)) for n in ['height', 'temp', 'rain', 'water']}
    land, sea = g['water'] == 0, g['water'] == 1; t, r, z = g['temp'], g['rain'], g['height']
    sl = z[sea].max() if sea.any() else 0; dep = sl - z
    c = {'snow': land & (t < -6), 'desert': land & (r < 0.10) & (t > 22), 'dry_grass': land & (r > 0.12) & (r < 0.22) & (t > 5), 'grass': land & (r > 0.27) & (r < 0.45) & (t > 5), 'forest': land & (r > 0.58) & (t > 5)}
    c['rock'] = land & (t >= -6) & (z > np.quantile(z[land], 0.96))
    if sea.sum() > 500:
        a, b = np.quantile(dep[sea], [0.2, 0.7]); c['shallow'], c['middle'], c['deep'] = sea & (dep < a), sea & (dep >= a) & (dep < b), sea & (dep >= b)
    res[tag] = {}
    for n in names:
        if n in c and c[n].sum() >= 150:
            m = np.median(q[c[n]], 0); res[tag][n] = [round(float(v), 1) for v in m] + [round(float(c[n].mean()), 3)]
print('class      ' + ' '.join(f'{t:>11s}' for t in sys.argv[4:]) + '  | middle L/C/h')
mid = {}
for n in names:
    labs = np.array([res[t][n][:3] for t in sys.argv[4:] if n in res[t]])
    row = ' '.join((lambda v: f'{v[0]:3.0f}/{np.hypot(v[1], v[2]):2.0f}/{np.degrees(np.arctan2(v[2], v[1])) % 360:3.0f}')(res[t][n]) if n in res[t] else '     -     ' for t in sys.argv[4:])
    if len(labs):
        m = np.median(labs, 0); mid[n] = dict(L=round(float(m[0]), 1), C=round(float(np.hypot(m[1], m[2])), 1), h=round(float(np.degrees(np.arctan2(m[2], m[1])) % 360)), rgb=[int(round(v * 255)) for v in W.unlab(m)])
        print(f'{n:10s} {row}  | {mid[n]["L"]:3.0f}/{mid[n]["C"]:2.0f}/{mid[n]["h"]:3.0f} {mid[n]["rgb"]}')
json.dump(dict(per_map=res, middle=mid), open(dst, 'w'), indent=1)
