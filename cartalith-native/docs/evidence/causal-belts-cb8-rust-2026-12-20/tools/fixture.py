"""The Python reference numbers `belt::dissect`'s test `the_erosion_matches_the_python_on_a_small_flank` pins: the
cell-size round's erosion (`cb8.run_erosion`, `grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1`) on a small flank built from
one formula that the Rust test builds too. Integer metres everywhere, so the rise `S - L` is exact in both languages.

    py -3.11 fixture.py        # needs CB5_FIELDS and CB5_OUT set (cb8.py imports them); reads nothing from them

The flank: 48 x 32 cells, the last row the sea at -50 m; land `(30 - y) 24 + |x - 24| 6 + ((7x + 13y) mod 11) 2 + 12`;
the rise `(30 - y) 10`; `E` 1 000 m everywhere. At 1.5625 km (the network grid is the identity), 0.78125 km (blocks of
2), 0.390625 km (blocks of 4) and 0.1 km (blocks of 16, every block free, so no block drains anywhere; three
creep sub-steps a step, the only size here where `CREEP_MAX` binds). Prints, per cell size, the eroded surface's sum and the height at the probe cells.
Then the same flank with a flat bench and a pit that do not rise (`flank(bench=True)`) at 1.5625 and 0.78125 km, where
the flood's first-in-first-out ties decide how the flat and the filled pit drain.
Nothing here is engine code.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402

GW, GH = 48, 32
PROBES = [(1, 1), (5, 24), (10, 7), (15, 30), (20, 40), (25, 12), (29, 24), (30, 46)]
BENCH = [(10, 10), (12, 20), (14, 29), (12, 15), (20, 40), (19, 40), (15, 20), (9, 20)]
SPEC = "grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1"


def flank(bench=False):
    """`bench`: rows 10-14, columns 10-29 a flat at 400 m and cell (20, 40) a pit at 100 m, neither rising, so the
    flood's ties route the flat and the filled pit."""
    y, x = np.mgrid[0:GH, 0:GW]
    S = (30 - y) * 24 + np.abs(x - 24) * 6 + ((7 * x + 13 * y) % 11) * 2 + 12
    S = np.where(y == GH - 1, -50, S).astype(float)
    rise = np.where(y == GH - 1, 0, (30 - y) * 10).astype(float)
    if bench:
        flat = (y >= 10) & (y <= 14) & (x >= 10) & (x <= 29)
        pit = (y == 20) & (x == 40)
        S = np.where(flat, 400.0, np.where(pit, 100.0, S))
        rise = np.where(flat | pit, 0.0, rise)
    return S, rise


class W:
    """`cellsize.Flank`'s shape: all land old land, the belt-free ground `L` given, the join giving it back."""

    def __init__(self, S, rise, c):
        self.E = np.full(S.shape, 1000.0)
        self.S3, self.c, self.wrap = S, c, False
        self.land0, self.L = np.ones(S.shape, bool), S - rise

    def join(self, L, E):
        return L


def main():
    S, rise = flank()
    for c in (1.5625, 0.78125, 0.390625, 0.1):
        h = cb8.run_erosion(W(S, rise, c), S, SPEC, bare=S)
        print(f"cell {c}: sum {h.sum():.10f}; probes " + ", ".join(f"({y},{x}) {h[y, x]:.10f}" for y, x in PROBES))
    S, rise = flank(bench=True)
    for c in (1.5625, 0.78125):
        h = cb8.run_erosion(W(S, rise, c), S, SPEC, bare=S)
        print(f"bench, cell {c}: sum {h.sum():.10f}; probes " + ", ".join(f"({y},{x}) {h[y, x]:.10f}" for y, x in BENCH))


if __name__ == "__main__":
    main()
