"""The world mutants' bars: `world_mutants.py`'s runs read by `bars.py` against the unmutated run.

    py -3.11 -I mutant_bars.py <scratch dir> <unmutated dump dir>    # one JSON line per mutant and world

Per mutant (`world_mutants.MUTANTS`) and world: `bars.world` on `<scratch>/mut/<slug>/` with `BARS_OFF_DIR` at the
unmutated dumps (so B13, CB-R4 and CB-C3 compare the mutant's sheets-on arm with the unmutated sheets-off arm). The switch
mutant writes the `c0` arm, so its line is the count of cells whose stage 5 (`.s5u.f32`, bit for bit) differs from the
unmutated `c0`. `w0_90` adds `flanks.py`'s per-flank sheet ground. Must never: write into an evidence folder or assert.
"""
import contextlib
import io
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bars  # noqa: E402
import world_mutants as wm  # noqa: E402


def main(scratch, base):
    os.environ["BARS_OFF_DIR"] = base
    for slug, bar, _, arm, worlds in wm.MUTANTS:
        d = os.path.join(scratch, "mut", slug)
        for wd in worlds:
            world, seed = wd.split(":")
            w = f"{world}_s{seed}"
            if arm == "c0":
                a = np.fromfile(f"{base}/{w}_c0.s5u.f32", "<u4")
                b = np.fromfile(f"{d}/{w}_c0.s5u.f32", "<u4")
                print(json.dumps(dict(mutant=slug, bar=bar, world=w, s5u_cells_changed=int((a != b).sum()))), flush=True)
                continue
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                bars.world(d, "-", w)
            r = json.loads(buf.getvalue())
            if slug == "w0_90":
                import flanks
                fb = io.StringIO()
                with contextlib.redirect_stdout(fb):
                    flanks.main(d, f"{w}_c0+sh")
                r["flanks"] = json.loads(fb.getvalue())["flanks"]
            print(json.dumps(dict(mutant=slug, bar=bar, **r)), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
