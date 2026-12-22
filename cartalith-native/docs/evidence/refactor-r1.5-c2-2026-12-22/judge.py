"""The frame pairs judged by numbers, since a mean says little about a picture: the share of pixels that changed by more than 12 of 255, the
fine detail (mean absolute Laplacian of the grey picture) and its ratio after to before, and the darkest and lightest 1 %.
  judge.py <frames dir>"""
import glob, os, re, sys
import numpy as np
from PIL import Image
from scipy import ndimage as nd
R = {}
for f in sorted(glob.glob(sys.argv[1] + '/*_before.png')):
    a, b = (np.asarray(Image.open(p).convert('RGB')).astype(float) for p in (f, f.replace('_before', '_after')))
    ga, gb = a.mean(2), b.mean(2); d = np.abs(a - b).max(2) > 12; la, lb = np.abs(nd.laplace(ga)).mean(), np.abs(nd.laplace(gb)).mean()
    n = os.path.basename(f)[:-11]; z = re.search(r'_x(\d+)$', n)[1]; R.setdefault(z, []).append((lb / max(la, 1e-9), d.mean()))
    print(f'{n:34} changed {100 * d.mean():6.2f} %  detail {la:6.2f} -> {lb:6.2f} ({lb / max(la, 1e-9):.3f})  p1/p99 {np.percentile(ga, 1):.0f}/{np.percentile(ga, 99):.0f} -> {np.percentile(gb, 1):.0f}/{np.percentile(gb, 99):.0f}')
for z in sorted(R, key=int): v = np.array(R[z]); print(f'x{z}: {len(v)} pairs, detail after/before median {np.median(v[:, 0]):.3f} [{v[:, 0].min():.3f}..{v[:, 0].max():.3f}], pixels changed median {100 * np.median(v[:, 1]):.2f} %')
