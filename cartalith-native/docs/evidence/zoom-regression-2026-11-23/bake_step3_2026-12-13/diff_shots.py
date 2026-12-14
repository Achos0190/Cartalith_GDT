# usage: python diff_shots.py ; per form, settled shots base (bkoff) vs bake (bkon) inside the map rect: max channel
# difference and differing pixels. The bar for settled frames is max 0. Moving frames (pan16mid, notch7_fNN,
# x4to16_fNN) are listed too, for information: the bake is expected to differ there.
import json, numpy as np
from PIL import Image
names = ['fit', 'x1', 'x4', 'x16', 'x32', 'x64', 'pan16']
moving = ['pan16mid'] + [f'{m}_f{k:02d}' for m in ('notch7', 'x4to16') for k in (1, 2, 4, 8, 16, 32)]
for f in ('desk', 'tab', 'ph'):
    x, y, w, h = [int(round(v)) for v in json.load(open(f's_bkoff/out/shot_shots_{f}_rect.json'))]
    for n in names + moving:
        try:
            a = np.asarray(Image.open(f's_bkoff/out/shot_shots_{f}_{n}.png').convert('RGB'), dtype=np.int16)[y:y+h, x:x+w]
            b = np.asarray(Image.open(f's_bkon/out/shot_shots_{f}_{n}.png').convert('RGB'), dtype=np.int16)[y:y+h, x:x+w]
        except FileNotFoundError:
            print(f, n, 'missing'); continue
        d = np.abs(a - b)
        print('%-4s %-12s %-7s max %3d  px differing %7d of %d' % (f, n, 'settled' if n in names else 'moving', d.max(), int((d.max(axis=2) > 0).sum()), w * h))
