"""How much fine relief the closer views draw: the mean step of brightness from pixel to pixel, before and after, over the pixels that changed at all and over the frame.  fine.py <frames dir> <tag> ..."""
import sys
import numpy as np
from PIL import Image
for t in sys.argv[2:]:
    for k in ('whole', 'x4', 'x16'):
        a, b = (np.asarray(Image.open(f'{sys.argv[1]}/{t}_{k}_{q}.png').convert('L')).astype(float) for q in ('before', 'after'))
        g = lambda v: np.abs(np.diff(v, axis=0))[:, 1:] + np.abs(np.diff(v, axis=1))[1:]
        m = (np.abs(a - b) > 2)[1:, 1:]
        print(f'{t:7} {k:6} changed at all {100 * m.mean():5.1f} % of the pixels; fine contrast there {g(a)[m].mean() if m.any() else 0:.2f} > {g(b)[m].mean() if m.any() else 0:.2f}, whole frame {g(a).mean():.2f} > {g(b).mean():.2f}')
