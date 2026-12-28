"""Where the lava of a style lies: the 24-pixel box with the most pixels that change when the lava is not drawn, as parts of the map.  lava_at.py <dir of old_open.gd's pictures> <name> <picture number>"""
import sys, numpy as np
R, n, k = sys.argv[1:4]; w, h = map(int, open(f'{R}/{n}.on.pics.txt').read().split('\n')[int(k)].split('|')[2].split('x'))
a, b = (np.fromfile(f'{R}/{n}.{x}.{k}.raw', np.uint8).reshape(h, w, 4).astype(int) for x in ('on', 'nolava'))
d = np.abs(a - b).max(2) > 8; assert d.any(), 'no lava in this style'; s = np.add.reduceat(np.add.reduceat(d, np.arange(0, h, 24), 0), np.arange(0, w, 24), 1); y, x = np.unravel_index(s.argmax(), s.shape)
yy, xx = np.nonzero(d[y * 24:y * 24 + 24, x * 24:x * 24 + 24]); i = np.argmin((yy - yy.mean()) ** 2 + (xx - xx.mean()) ** 2)
print(f'{(x * 24 + xx[i] + .5) / w:.5f},{(y * 24 + yy[i] + .5) / h:.5f}', d.sum(), 'px of lava in all,', s.max(), 'in that box')
