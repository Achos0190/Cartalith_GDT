"""Attribute frame differences to items: pixels outside the GT-frame mask between runs of successive trees.

usage: python shellc_attribute.py <mask png or -> <name=frames dir> <name=frames dir> ...
Prints per frame the pixels that differ between each run and the next one named. Trees in commit order make each column one step.
"""
import pathlib, sys
import numpy as np
from PIL import Image

mask = None if sys.argv[1] == "-" else np.asarray(Image.open(sys.argv[1]).convert("L")) > 0
runs = [a.split("=", 1) for a in sys.argv[2:]]
load = lambda p: np.asarray(Image.open(p).convert("RGB")).astype(int)
print("%-46s" % "frame" + "".join("%18s" % (a[0] + ">" + b[0]) for a, b in zip(runs, runs[1:])))
for f in sorted(p.name for p in pathlib.Path(runs[0][1]).glob("*.png")):
    out = []
    for (_, a), (_, b) in zip(runs, runs[1:]):
        pa, pb = pathlib.Path(a) / f, pathlib.Path(b) / f
        if not pb.exists():
            out.append("missing"); continue
        x, y = load(pa), load(pb)
        if x.shape != y.shape:
            out.append("size"); continue
        d = (x != y).any(axis=2)
        out.append(str(int((d & ~mask).sum() if mask is not None and mask.shape == d.shape else d.sum())))
    print("%-46s" % f[:46] + "".join("%18s" % o for o in out))
