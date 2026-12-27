"""The cliff places on the sheets, by numbers: in a square round each place the share of strong edges (brightness step over 40) and the mean step, for today, the bare rule and the refused rule's sheet of the same view.
cliff_px.py <new sheets> <refused sheets>"""
import os, sys
import numpy as np
from PIL import Image
W, VW, VH = 860, 950, 610; H = round(VH * W / VW)
def box(path, row, mid, zoom, place, half=6.5):
    im = np.asarray(Image.open(path).convert('L')).astype(float); h0 = round(round(655 * VW / 1024) * W / VW)
    y = 106 if row == 0 else 106 + h0 + 32 + (row - 1) * (H + 32); c = VW / 1024 * zoom * W / VW; out = []
    for x0 in (0, W + 10):
        q = im[y:y + H, x0:x0 + W]; X, Y = W / 2 + (place[0] - mid[0]) * c, H / 2 + (place[1] - mid[1]) * c
        b = q[max(0, int(Y - half * c)):int(Y + half * c), max(0, int(X - half * c)):int(X + half * c)]
        g = np.maximum(np.abs(np.diff(b, axis=0))[:, :-1], np.abs(np.diff(b, axis=1))[:-1]); out.append((g.mean(), 100 * (g > 40).mean()))
    return out
for tag, row, mid, zoom, place in (('7106', 2, (502, 366), 10, (505, 351)), ('7106', 3, (502, 356), 24, (505, 351)), ('9601', 1, (455, 237), 6, (461, 250)), ('9601', 2, (465, 246), 20, (461, 250)), ('9109', 1, (518, 387), 14, (521, 392))):
    for look in ('sat', 'nat'):
        r = [f'{n} mean {v[0]:.2f}, strong {v[1]:.2f} %' for n, v in zip(('today', 'bare'), box(f'{sys.argv[1]}/{tag}_{look}.jpg', row, mid, zoom, place))]
        old = f'{sys.argv[2]}/{tag}_{look}.jpg'
        if os.path.exists(old) and not (tag, row) == ('7106', 3): r.append('refused mean {:.2f}, strong {:.2f} %'.format(*box(old, row, mid, zoom, place)[1]))
        print(tag, look, 'view', row, place, '|', ' | '.join(r))
