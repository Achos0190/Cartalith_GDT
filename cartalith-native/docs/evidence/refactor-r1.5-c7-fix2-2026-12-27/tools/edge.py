"""How sharp the picture is where the refused build had its cliffs: the mean step of brightness between neighbouring pixels, in a square of 13 cells round the place.
edge.py <frames of this build> <frames of the refused build>   Frames as `on_tiles.gd` names them (<tag>_<look>_<place>_<off|on>.png), 950 by 610 round the place, zoom times 950 / 1024 pixels a cell."""
import os, sys
import numpy as np
from PIL import Image
NEW, OLD = sys.argv[1:3]
def edge(f, dx, dy, zoom):
    q = np.asarray(Image.open(f).convert('L')).astype(float); ppc = 950 / 1024 * zoom; h = 6.5 * ppc
    x, y = q.shape[1] / 2 + dx * ppc, q.shape[0] / 2 + dy * ppc
    q = q[max(0, round(y - h)):round(y + h), max(0, round(x - h)):round(x + h)]
    return (np.abs(np.diff(q, axis=0)).mean() + np.abs(np.diff(q, axis=1)).mean()) / 2
for tag, k, at, dx, dy, zoom in (('7106', 2, '(502,356)', 0, -10, 10), ('7106', 3, '(502,356), closer', 0, 0, 24), ('9601', 2, '(465,246)', 0, 0, 20),
                                  ('9701', 1, '(560,633)', 0, 10.9, 10), ('9701', 2, '(8,133)', -17.6, 0, 20)):  # the frame stops at the map's edge, so the place is off its middle
    for look in ('sat', 'nat'):
        v = [f'{n} {edge(p, dx, dy, zoom):.2f}' for n, p in (('off', f'{NEW}/{tag}_{look}_{k}_off.png'), ('on', f'{NEW}/{tag}_{look}_{k}_on.png'), ('on with the valley fill (refused)', f'{OLD}/{tag}_{look}_{k}_on.png')) if os.path.exists(p)]
        print(tag, at, look, ', '.join(v))
