"""Does the stand-in (`erode.dissect`, the engine's `orogen_dissect` at its defaults) cut half as far in km at 1 600 km
as at 3 200 km, as round 4's README section 3 says? The same flank in km, drawn on a 1.5625 km grid and on a 0.78125 km
grid (the second the first's bilinear upsampling, so both carry the same relief in km), dissected by the stand-in's own
loop, and the cut compared at the same points in km.

    python cells.py [<erosion>...]   # one JSON line per erosion (`sd` always first; others as `cb8.py run` takes them)

Why it matters: with `m` = 0.5 the kernel's coefficient `K A^m / L` with area and length in cells equals the same with
area in km2 and length in km (the cell size cancels), so the rate does not count in cells; what does is the valley's
width, which is one cell. Must never be read as a bar's result.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cb8  # noqa: E402

erode = cb8.erode


def stand_in(h, sea):
    """`erode.dissect`'s loop on a bare raster: the sea row pinned, nothing else."""
    h = h.ravel().copy()
    pinned = sea.ravel()
    for _ in range(erode.STEPS // erode.EVERY):
        F, acc, (order, rec) = erode.fast.flood(h.reshape(sea.shape), sea, False, 1.0)
        down, _ = erode.p2.d8(F, ~sea, False, 1.0)
        rec = np.where(down.ravel() >= 0, down.ravel(), rec)
        h = erode._incise(h, order, rec, erode.p1_area(order, rec), pinned, sea.shape[1], erode.EVERY)
    return h.reshape(sea.shape)


def main():
    """A 200 x 100 km flank falling 40 m/km to a sea row, with 30 m of noise on a lattice of `CELLS_LATTICE` coarse cells
    (default 2, 3.1 km; seed 20261220)."""
    rng = np.random.default_rng(20261220)
    c = 1.5625
    ny, nx = 64, 128
    y = np.arange(ny)[:, None] * c
    lat = int(os.environ.get("CELLS_LATTICE", "2"))   # noise lattice in coarse cells (2: 3.1 km; 4: 6.25 km)
    noise = ndi.zoom(rng.normal(0, 30, (ny // lat + 1, nx // lat + 1)), lat, order=1)[:ny, :nx]
    coarse = 40.0 * (y.max() - y) + noise + 10.0
    coarse = np.broadcast_to(coarse, (ny, nx)).copy()
    fine = ndi.zoom(coarse, 2, order=1)
    base_c = noise + 10.0
    for spec in ["sd"] + sys.argv[1:]:
        out = {}
        for tag, h, base in (("1.5625", coarse, base_c), ("0.78125", fine, ndi.zoom(base_c, 2, order=1))):
            sea = np.zeros(h.shape, bool)
            sea[-1, :] = True
            if spec == "sd":
                after = stand_in(h, sea)
            else:
                after = cb8.run_erosion(Flank(h, sea, base, c if tag == "1.5625" else c / 2), h, spec)
            cut = h - after
            k = 1 if tag == "1.5625" else 2
            at = cut[::k, ::k][1:-1, 1:-1]           # the same points in km, off the pinned edges
            out[tag] = dict(p50=round(float(np.percentile(at, 50)), 1), p90=round(float(np.percentile(at, 90)), 1),
                            p99=round(float(np.percentile(at, 99)), 1), mean=round(float(at.mean()), 2))
        print(json.dumps(dict(erosion=spec, lattice_km=lat * c, **out)), flush=True)


class Flank:
    """The few fields `cb8.run_erosion` reads from a world, for the synthetic flank: all of it belt, the sea row the
    base level, the belt-free ground the noise alone (so `grow` lifts the ramp)."""

    def __init__(self, h, sea, base, c):
        self.E = np.full(h.shape, 1000.0)
        self.S3 = np.where(sea, -50.0, h)
        self.c, self.wrap, self.land0, self.L = c, False, np.ones(h.shape, bool), base

    def join(self, L, E):
        return L


if __name__ == "__main__":
    main()
