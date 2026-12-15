"""Replicates _view3d_light_probe.gd::_b7 on saved frames and lists the largest seam samples with their positions."""
import sys
from PIL import Image
import numpy as np
g = np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(int)
m = np.asarray(Image.open(sys.argv[2]).convert('RGB')).astype(int)
h, w = m.shape[:2]
mag = lambda x, y: m[y, x, 0] > 240 and m[y, x, 1] < 20 and m[y, x, 2] > 240
def walk(p0, p1, d):
    top = 0; s = p0; steps=[]
    while s != p1:
        a = g[s[1], s[0], 0]; b = g[s[1] + d[1], s[0] + d[0], 0]
        top = max(top, abs(a - b)); steps.append((s, a, b))
        s = (s[0] + d[0], s[1] + d[1])
    return top, steps
seam = []; inner = []
for y in range(2, h - 2, 3):
    for x in range(2, w - 2, 3):
        if not mag(x, y): continue
        for d in [(1, 0), (0, 1)]:
            a = (x, y)
            while a[0] > 0 and a[1] > 0 and mag(a[0] - d[0], a[1] - d[1]): a = (a[0] - d[0], a[1] - d[1])
            b = (x, y)
            while b[0] < w - 1 and b[1] < h - 1 and mag(b[0] + d[0], b[1] + d[1]): b = (b[0] + d[0], b[1] + d[1])
            run = (b[0] - a[0]) + (b[1] - a[1]) + 1
            if run > 8: continue
            p0 = (a[0] - d[0], a[1] - d[1]); p1 = (b[0] + d[0], b[1] + d[1])
            if p0[0] < 0 or p0[1] < 0 or p1[0] >= w or p1[1] >= h: continue
            gb = g[p0[1], p0[0]]; ge = g[p1[1], p1[0]]
            if (gb[2] > 240 and gb[0] < 20) or (ge[2] > 240 and ge[0] < 20): continue
            t, st = walk(p0, p1, d)
            seam.append((t, p0, p1, d, run, st))
            al = (d[1] * 6, d[0] * 6)
            q0 = (p0[0] + al[0] + d[0] * (-run - 3), p0[1] + al[1] + d[1] * (-run - 3))
            q1 = (q0[0] + p1[0] - p0[0], q0[1] + p1[1] - p0[1])
            if q0[0] >= 0 and q0[1] >= 0 and q1[0] < w and q1[1] < h:
                s = q0; clear = True
                while s != (q1[0] + d[0], q1[1] + d[1]):
                    if mag(*s): clear = False; break
                    s = (s[0] + d[0], s[1] + d[1])
                if clear: inner.append(walk(q0, q1, d)[0])
ss = sorted(t[0] for t in seam); ii = sorted(inner)
print('seam n', len(ss), 'median', ss[len(ss)//2], 'p95', ss[int(len(ss)*.95)], '| inner n', len(ii), 'median', ii[len(ii)//2], 'p95', ii[int(len(ii)*.95)])
big = sorted(seam, key=lambda s: -s[0])[:int(sys.argv[3]) if len(sys.argv) > 3 else 15]
for t, p0, p1, d, run, st in big:
    print(t, p0, p1, d, 'run', run, [(int(a), int(b)) for _, a, b in st])
