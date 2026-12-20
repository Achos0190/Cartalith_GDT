"""The nearest free block (D8) two ways on one world (README section 2): scipy's exact feature transform, which the
Python reads, against a Dijkstra that carries each block's source (the first Rust build's `nearest_free`, kept in
`nocrop.py` as `dijkstra_nearest`). Counts the off-ground blocks that take another source, a farther one, and of those
beside the ground (which feed the interpolation) the same two.

    py -3.11 -I edtcmp.py <world>_s<seed> <arm>      # CB5_FIELDS, CB5_OUT as cmp8

Nothing here is engine code.
"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from scipy import ndimage as ndi
import cmp8, nocrop
world, arm = sys.argv[1], sys.argv[2]
w, S5, S7r, rise_f, r, b = cmp8.arm_surfaces(world, arm)
rel = lambda m: ((m / b["mpu"] + b["sea"]) - r["sea0"]) * r["mpu0"]
W = cmp8.Same(w, rel(S5), rise_f * r["mpu0"])
free = cmp8.cb8.free_mask(W)
gh, gw = free.shape
k = int(round(1.5625 / w.c))
bh, bw = -(-gh // k), -(-gw // k)
cnt = np.zeros((bh, bw))
np.add.at(cnt, (np.arange(gh)[:, None] // k, np.arange(gw)[None, :] // k), free)
fb = 2 * cnt > k * k
_, (iy, ix) = ndi.distance_transform_edt(~fb, return_indices=True)
sci = (iy * bw + ix).ravel()
dij = nocrop.dijkstra_nearest(fb)
off = ~fb.ravel()
by, bx = np.divmod(np.arange(fb.size), bw)
d = lambda n: (np.divmod(n, bw)[0] - by) ** 2 + (np.divmod(n, bw)[1] - bx) ** 2
diff = off & (sci != dij)
longer = off & (d(dij) > d(sci))
# blocks that feed the interpolation of a ground cell: off-ground blocks within one block of a free block
near = ndi.binary_dilation(fb, np.ones((3, 3), bool)).ravel() & off
print(world, "k", k, "off-ground blocks", int(off.sum()), "| other source:", int(diff.sum()), "| farther than the true nearest:", int(longer.sum()),
      "| of those beside the ground (feed the interpolation): other source", int((diff & near).sum()), "farther", int((longer & near).sum()))
