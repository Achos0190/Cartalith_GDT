"""What CB-8 changes outside the belts: the finished height of the switch-on arm (`c0`) built with CB-8 against the same
arm built without it (the base commit `b68d6f6a`), per world, in metres over each arm's own sea (`<stem>.json`'s `sea`
and `mpu`, as every belt round reads the dumps).

    py -3.11 -I outside.py <with_dir> <without_dir> <world>_s<seed>...

Cells are split by distance from the drawn zones (`<stem>.zone.u8`, CB-8's run's own): in a zone, within 20 km of one
(the relief's 10 km zone ramp and a margin), and farther. Per class: cells, the share that moved by more than 1 m, the
median and 99th percentile of the change, and the land share before and after. One JSON line a world.
Nothing here is engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

SIZES = {"region800": (2048, 1311, 800 / 2048), "region1600": (2048, 1311, 1600 / 2048), "region3200": (2048, 1311, 3200 / 2048),
         "world40k": (2048, 1024, 40075 / 2048)}


def metres(d, stem):
    m = json.load(open(os.path.join(d, f"{stem}.json")))
    h = np.fromfile(os.path.join(d, f"{stem}.height.f32"), "<f4").astype(float)
    return (h - m["sea"]) * m["mpu"]


def main():
    on_dir, off_dir, worlds = sys.argv[1], sys.argv[2], sys.argv[3:]
    for w in worlds:
        gw, gh, c = SIZES[w.split("_s")[0]]
        stem = f"{w}_c0"
        a, b = metres(on_dir, stem).reshape(gh, gw), metres(off_dir, stem).reshape(gh, gw)
        z = np.fromfile(os.path.join(on_dir, f"{stem}.zone.u8"), np.uint8).reshape(gh, gw)
        dist = ndi.distance_transform_edt(z == 0) * c
        out = dict(world=w)
        for name, sel in (("zones", z != 0), ("within 20 km", (z == 0) & (dist <= 20)), ("farther", dist > 20)):
            d = np.abs(a - b)[sel]
            out[name] = dict(cells=int(sel.sum()), moved=round(float((d > 1.0).mean()), 4),
                             p50=round(float(np.median(d)), 2), p99=round(float(np.percentile(d, 99)), 1),
                             land=[round(float((b[sel] > 0).mean()), 4), round(float((a[sel] > 0).mean()), 4)])
        print(json.dumps(out), flush=True)


if __name__ == "__main__":
    main()
