"""Close-up tiles over the sea (on_v.gd `specks`): metres the tile stands from its cells, by the cells' depth, and pixels that change sides.  specks_read.py <pics> <seed>"""
import sys, glob, numpy as np
from scipy.ndimage import map_coordinates
for arm in ('off', 'lhcf'):
    D, R, S, n = [], [], [0, 0], 0
    for p in sorted(glob.glob(f'{sys.argv[1]}/specks_{sys.argv[2]}_{arm}_*.txt')):
        L = open(p).read().split('\n'); w, h, sea, peak, x0, y0, gw, gh = map(float, L[0].split()); bx, by, bw, bh = map(float, L[1].split()); c = np.array([[float(v) for v in l.split()] for l in L[2:] if l])
        w, h = int(w), int(h); t = np.fromfile(p[:-4] + '.bin', 'f4').reshape(h, w); u = peak / (1 - sea); best = None
        for o in (0, .5):
            x = bx + (np.arange(w) + o) / (w if o else w - 1) * bw - o; y = by + (np.arange(h) + o) / (h if o else h - 1) * bh - o
            b = map_coordinates(c, np.meshgrid(y - y0, x - x0, indexing='ij'), order=1, mode='nearest'); r = (t - b) * u
            if best is None or np.median(np.abs(r)) < np.median(np.abs(best[1])): best = (b, r)
        b, r = best; D.append(((sea - b) * u).ravel()); R.append(np.abs(r).ravel()); S[0] += int(((b < sea) & (t >= sea)).sum()); S[1] += int(((b >= sea) & (t < sea)).sum()); n += int((b < sea).sum())
    d, r = np.concatenate(D), np.concatenate(R)
    print(arm, 'sea px', n, 'sea to land', S[0], 'land to sea', S[1], '| metres from the cells p50 p95 max by depth:', ' '.join(f'{a}-{z}: {np.median(r[m]):.0f} {np.percentile(r[m], 95):.0f} {r[m].max():.0f} (n {m.sum()});' for a, z in ((-9e4, 0), (0, 200), (200, 1000), (1000, 2000), (2000, 3500), (3500, 5000), (5000, 9e4)) if (m := (d > a) & (d <= z)).sum() > 50))
