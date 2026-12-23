"""World-look study: how much of the land carries fine relief, on the eight fantasy maps and on our own whole-map pictures.
  relief_share.py <fantasy upload dir> <our picture dir> <arm> <tag> ...
Every picture at 480 px wide, unfiltered. Land = not sea-coloured (CIELAB b* > 0, or pale and nearly grey: snow), a labelled rough mask,
eroded 2 px. Per 24 px land block: fine = RMS of L* minus its 2 px Gaussian mean. Printed: the median block, the 90th percentile block,
their ratio (how much stronger the roughest land is than the usual land) and the share of land blocks under a third of the 90th
percentile (calm land). Labels, icons and ink on the fantasy maps count as contrast here, so their calm share is a lower bound."""
import sys, glob, os, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
def row(name, rgb):
    q = W.lab(rgb); L = q[..., 0]; land = ndi.binary_erosion((q[..., 2] > 0) | ((np.hypot(q[..., 1], q[..., 2]) < 6) & (L > 65)), iterations=2)
    f = L - W.smooth(L, land, 2.0); b = W.blocks(f, 24, land, lambda a: np.sqrt(np.mean(a ** 2))); b = b[np.isfinite(b)]
    p50, p90 = np.median(b), np.percentile(b, 90)
    print(f'{name:22s} {p50:6.2f} {p90:6.2f} {p90 / p50:6.1f} {np.mean(b < p90 / 3):6.2f}   ({len(b)} blocks)'); return p50, p90, p90 / p50, np.mean(b < p90 / 3)
print(f'{"picture":22s} {"median":>6s} {"p90":>6s} {"ratio":>6s} {"calm":>6s}')
r = [row('fantasy ' + os.path.basename(p)[:8], W.load(p, 480)) for p in sorted(glob.glob(sys.argv[1] + '/*-image.jpg'))]
print('middle of the eight:   ' + ' '.join(f'{v:6.2f}' for v in np.median(np.array(r), 0)))
for t in sys.argv[4:]: row(f'ours {t} {sys.argv[3]}', W.load(f'{sys.argv[2]}/{t}_whole_{sys.argv[3]}.png', 480))
