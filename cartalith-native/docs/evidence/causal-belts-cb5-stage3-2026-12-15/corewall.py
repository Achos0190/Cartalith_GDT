"""The wall inside the belt's core where `S0`'s coast ran (README section 7): `python corewall.py`, needs CB5_FIELDS.

`belt::join_envelope` adds `E` to the levelled ground on old land, but to the un-levelled field on old sea that the
core lifts out. This prints the step in `S3` between core cells of the two kinds that share an edge."""
import os

os.environ.setdefault("CB5_OUT", ".")
import numpy as np  # noqa: E402

from stage3_drain import World  # noqa: E402

for stem in ("region3200_s12345", "region3200_s31337", "region3200_s4242", "region1600_s12345", "region1600_s31337"):
    w = World(stem + "_c0+nf")
    core = w.zone == 4
    lifted, land = core & ~w.land0 & (w.S3 > 0), core & w.land0
    step = []
    for axis in (0, 1):
        for a, b, sign in ((lifted, land, 1), (land, lifted, -1)):
            m = a & np.roll(b, -1, axis)
            step += list(sign * (w.S3 - np.roll(w.S3, -1, axis))[m])
    print(f"{stem}: {lifted.sum()} lifted old-sea core cells; {len(step)} shared edges; step up from old land, m, "
          f"p10/p50/p90 {np.percentile(step, [10, 50, 90]).round().tolist()}")
