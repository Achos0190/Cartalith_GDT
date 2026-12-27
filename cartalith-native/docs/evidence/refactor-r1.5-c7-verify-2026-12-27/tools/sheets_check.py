"""The builder's sheets by numbers, never by eye.   sheets_check.py <sheets dir> <dump dir> <cones.txt> ...
Every sheet: both halves of every row not empty, and different. The whole-map row: how much of the clearly different picture lies within 1.5 radii of a young volcano, against that area's share of the map.
Swapped or not, where the heights were dumped: the cells that are sea off and land on must be blue on the left and not on the right.
cones.txt: seed gw gh cx cy r, a line a young volcano."""
import sys, os, glob
import numpy as np
from PIL import Image
S, D = sys.argv[1], sys.argv[2]
cones = {}
for l in open(sys.argv[3]): a = l.split(); cones.setdefault(a[0], []).append(tuple(map(float, a[1:])))
W = 860
for f in sorted(glob.glob(S + '/*.jpg')):
    im = np.asarray(Image.open(f).convert('RGB')).astype(int); name = os.path.basename(f)[:-4]; seed = name.split('_')[0].rstrip('i')
    L, R = im[:, :W], im[:, W + 10:2 * W + 10]
    # The rows of pictures: runs of lines that are not a white label band.
    white = (im[:, :2 * W + 10].min(2) > 240).mean(1) > 0.6
    runs, y = [], 76
    while y < len(im):
        while y < len(im) and white[y]: y += 1
        e = y
        while e < len(im) and not white[e]: e += 1
        if e - y > 100: runs.append((y, e))
        y = e + 1
    out = []
    for k, (a, b) in enumerate(runs):
        l, r = L[a:b], R[a:b]; d = np.abs(l - r).max(2) > 30
        t = f'row {k} {b - a} high, differs {100 * d.mean():.2f} %, spread {l.std():.0f}/{r.std():.0f}'
        if k == 0 and seed in cones:
            gw, gh = cones[seed][0][:2]; yy, xx = np.mgrid[0:b - a, 0:W]; cx, cy = (xx + .5) / W * gw, (yy + .5) / (b - a) * gh
            z = np.zeros(d.shape, bool)
            for _, _, x, y0, rr in cones[seed]: z |= np.hypot(cx - x, cy - y0) < 1.5 * rr + 2
            t += f'; {100 * d[z].sum() / max(d.sum(), 1):.0f} % of it on or beside young volcanoes, which are {100 * z.mean():.0f} % of the map'
            p = f'{D}/{seed}.bin'
            if os.path.exists(p):
                n = int(gw * gh); h = np.fromfile(p, '<f4', 2 * n).reshape(2, int(gh), int(gw))
                m = (h[0] < -20) & (h[1] > 0)
                u = m[np.clip(cy.astype(int), 0, int(gh) - 1), np.clip(cx.astype(int), 0, int(gw) - 1)]
                blue = lambda q: (q[u][:, 2] - q[u][:, 0]).mean()
                if u.sum() > 20: t += f'; {int(m.sum())} cells that rose from the sea: blue minus red {blue(l):+.0f} left, {blue(r):+.0f} right'
        out.append(t)
    print(name, len(runs), 'rows |', ' | '.join(out))
