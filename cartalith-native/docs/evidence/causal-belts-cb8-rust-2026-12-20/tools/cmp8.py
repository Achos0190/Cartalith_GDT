"""CB-8's Rust (`cartalith_terrain::belt::dissect`) against the Python it was built from (`cb8.run_erosion`,
`grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1`), on the same surface: the engine's stage 5, its rise and its envelope, as
`mrb_belts`' `measure_multi_ridge_belts` dumps them with `MRB_FIELDS` and `MRB_STAGES` (`<stem>.s5.f32`, `.rise.f32`,
`.s7.f32`, `.cb8.json`).

    py -3.11 cmp8.py run <world>_s<seed> [<arm>...]      # one JSON line per arm (`c0` folds on, `c0+nf` folds off)
    py -3.11 cmp8.py shares <world>_s<seed>...          # each flank's folded share (`cb8.shares`)
    py -3.11 cmp8.py sheet <name> <world>_s<seed> <y,x> <surface>...  # frames/<name>.jpg, x1 and x4 (`drv.py sheet`)

For each arm: the Python erodes the engine's stage 5 in the relief stage's own metres (its sea `sea0` at 0, so its free
mask `S >= 0` is the Rust's `S5 >= sea0` and its floor of 10 m is the Rust's `OrogenTuning::floor_m`), with the Rust's
rise as `S - L` (`keep=1` lifts exactly that), and the Rust's eroded surface is read beside it. Both are drained
(`cb8.drain`) and read by the same readers as every CB-8 round (`read.world`, `hk.world_flanks`, Hovius's 1.86) on the
folds-off arm's world (`<world>_s<seed>_c0+nf`: its `S3`, `E`, zones). The line carries both readings and the cell
difference over CB-8's ground. The drained surfaces are saved in CB5_OUT as `f6_<stem>_<tag>.npz` (tags `rs5`, `rs7`,
`py7`, with `nf` after them for the folds-off arm) for `sheet`.

Needs CB5_FIELDS (the dumps) and CB5_OUT. Nothing here is engine code; of the evidence folders it writes only this one's
`frames/` (`sheet`).
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(EV, "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402

SPEC = "grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1"


class Same:
    """`cb8.run_erosion`'s world for one surface in relief metres: the engine's envelope, the surface itself as `S3` (the
    free mask), and the ground `L` the rise stands on, which the join gives back unchanged."""

    def __init__(self, w, S, rise):
        self.E, self.S3, self.c, self.wrap = w.E, S, w.c, w.wrap
        self.land0, self.L = np.ones(S.shape, bool), S - rise

    def join(self, L, E):
        return L


def arm_surfaces(world, arm):
    """(stage 5, the Rust's CB-8, the rise) in the folds-off world's metres, and (sea0, mpu0, its pair) to convert."""
    d = os.environ["CB5_FIELDS"]
    stem, arm_stem = f"{world}_c0+nf", f"{world}_{arm}"
    a, b = (json.load(open(f"{d}/{s}.json")) for s in (arm_stem, stem))
    r = json.load(open(f"{d}/{arm_stem}.cb8.json"))
    w = cb8.folds.stage3(stem)
    rd = lambda n: np.fromfile(f"{d}/{arm_stem}.{n}.f32", "<f4").reshape(w.E.shape).astype(float)  # noqa: E731
    to_b = lambda m: ((m / a["mpu"] + a["sea"]) - b["sea"]) * b["mpu"]  # noqa: E731
    S5, S7, rise_f = to_b(rd("s5")), to_b(rd("s7")), rd("rise") / a["mpu"]
    return w, S5, S7, rise_f, r, b


def run(world, *arms):
    for arm in arms or ("c0", "c0+nf"):
        w, S5, S7r, rise_f, r, b = arm_surfaces(world, arm)
        rel = lambda m: ((m / b["mpu"] + b["sea"]) - r["sea0"]) * r["mpu0"]  # noqa: E731
        back = lambda h: ((h / r["mpu0"] + r["sea0"]) - b["sea"]) * b["mpu"]  # noqa: E731
        Srel = rel(S5)
        h = back(cb8.run_erosion(Same(w, Srel, rise_f * r["mpu0"]), Srel, SPEC, bare=Srel))
        ground = (w.E > cb8.E_TOE_M) & (Srel >= 0)
        ground[0, :] = ground[-1, :] = ground[:, 0] = ground[:, -1] = False
        d = np.abs(h - S7r)[ground]
        g = cb8.hk.geometry(w, w.S3)
        free = cb8.free_mask(w)
        sfx = "" if arm == "c0" else "nf"
        out = dict(world=world, arm=arm, rust_ms=round(r["ms"]), cells=int(ground.sum()),
                   diff_m=[round(float(v), 3) for v in np.percentile(d, (50, 99, 100))], folded=cb8.shares(w, g))
        for tag, S in ((f"rs5{sfx}", S5), (f"py7{sfx}", h), (f"rs7{sfx}", S7r)):
            hd, stuck = cb8.drain(w, S)
            np.savez_compressed(f"{cb8.sd.OUT}/f6_{world}_c0+nf_{tag}.npz", S=hd.astype(np.float32), fold=np.zeros(hd.shape, np.float32), S3=w.S3.astype(np.float32))
            cut = (S5 - hd)[free]
            out[tag[:3]] = dict(**cb8.read.world(w, g, hd), hk=cb8.hk.world_flanks(w, g, hd),
                                cut=[round(float(v)) for v in np.percentile(cut, (10, 50, 90))], stuck=stuck)
        print(json.dumps(out), flush=True)


def shares(*worlds):
    """Each flank's folded share of its own ground (`cb8.shares`), one JSON line a world, for lines written without it."""
    for world in worlds:
        w = cb8.folds.stage3(f"{world}_c0+nf")
        print(json.dumps(dict(world=world, folded=cb8.shares(w, cb8.hk.geometry(w, w.S3)))), flush=True)


def sheet(name, world, at, *surfaces):
    """`cb8.sheet` (x1 and an x4 window at `<y,x>`, with and without rivers, one column a surface) to `../frames/`."""
    here = cb8.HERE
    cb8.HERE = os.path.join(HERE, "..")
    try:
        cb8.sheet(name, f"{world}_c0+nf", at, *surfaces)
    finally:
        cb8.HERE = here


if __name__ == "__main__":
    {"run": run, "shares": shares, "sheet": sheet}[sys.argv[1]](*sys.argv[2:])
