"""CB-6's Rust against round 4's Python: builds the surfaces each reads and saves them where `cb8.py run` reads them.

    python drv.py make <stem> <tag> <arm> [fix]     # round 4's Python surface `f6_<stem>_<tag>.npz` (`fix`: T fixed)
    python drv.py rust <stem> <rust_stem> <tag>     # the engine's stage 5 (`MRB_STAGES` dump) as `f6_<stem>_<tag>.npz`
    python drv.py sheet <name> <stem> <y,x> <surface>...   # frames/<name>.jpg: x1 and x4, with and without rivers

`<stem>` is the folds-off arm's dump (`<world>_s<seed>_c0+nf`), whose inputs (`S3`, `E`, zones, column) are the ones
round 4 read; `<rust_stem>` is the folds-on arm's (`..._c0`), whose `.s5.f32` and `.fold.f32` are the engine's stage 5 and
whalebacks (metres). Both are written by `mrb_belts`' `measure_multi_ridge_belts` with `MRB_FIELDS` and `MRB_STAGES`.

`fix`: round 4's `k6._place2` numbers each fold's axis points `T = (total - 0.5 - e) / total` in storage order (middle,
forward half, backward half), so the forward half runs backwards (README section 2). `fix` runs the same function with
the forward half numbered from the middle outward, as `belt::structure::place` does; nothing else changes.

Needs `CB5_FIELDS` and `CB5_OUT` as `cb8.py`. Nothing here is engine code; it reads, never writes, the evidence folders.
"""
import inspect
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(EV, "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402  (puts k6, folds and the rest on the path)

k6, folds, sd = cb8.k6, cb8.folds, cb8.sd

BUGGY = "            T[n] = ((total - 1 - t) + 0.5) / total if e >= left else (t + (total - left) + 0.5) / total\n"
FIXED = "            T[n] = ((total - 1 - e) + 0.5) / total if e >= left else ((total - left) + e + 0.5) / total\n"


def fixed_place2():
    """`k6._place2` with the forward half's `T` numbered from the middle outward, compiled as the original."""
    src = inspect.getsource(k6._place2.py_func)
    assert src.count(BUGGY) == 1, "k6._place2's T line moved: re-read it before fixing it"
    src = src.replace(BUGGY, FIXED).replace("@njit(cache=True)", "@njit")   # numba caches only functions in files
    ns = dict(k6.__dict__)
    exec(compile(src, "k6_place2_fixed", "exec"), ns)  # noqa: S102  (our own evidence code, one known line changed)
    return ns["_place2"]


def make(stem, tag, arm, fix=""):
    """Round 4's surface for one arm (`cb8.make`'s steps), `T` fixed with `fix`."""
    w = folds.stage3(stem)
    g0 = k6.hk.hov.flank.geometry(w, w.S3)
    orig = k6._place2
    if fix == "fix":
        k6._place2 = fixed_place2()
    try:
        S, fold, _ = k6.build(w, g0, arm)
    finally:
        k6._place2 = orig
    np.savez_compressed(f"{sd.OUT}/f6_{stem}_{tag}.npz", S=S.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
    print(f"made {stem} {tag} ({arm}{', T fixed' if fix == 'fix' else ''})", flush=True)


def rust(stem, rust_stem, tag):
    """The engine's stage 5 and whalebacks for `stem`'s world, in metres, as a surface `cb8.py run` reads. The dumps
    write metres over each arm's own finished sea level (`<stem>.json`'s `sea` and `mpu`), which the folds move by a
    few millionths of the field, so the folds-on arm's stage 5 is put back into field units by its own pair and read in
    metres by `stem`'s, the pair `stem`'s `S3` was written with: a cell stage 5 did not raise then reads `S3` itself."""
    w = folds.stage3(stem)
    d = os.environ["CB5_FIELDS"]
    a, b = (json.load(open(f"{d}/{s}.json")) for s in (rust_stem, stem))
    S = np.fromfile(f"{d}/{rust_stem}.s5.f32", "<f4").reshape(w.E.shape).astype(float)
    S = ((S / a["mpu"] + a["sea"]) - b["sea"]) * b["mpu"]
    f = f"{d}/{rust_stem}.fold.f32"
    fold = np.fromfile(f, "<f4").reshape(w.E.shape) if os.path.exists(f) else np.zeros(w.E.shape, np.float32)
    np.savez_compressed(f"{sd.OUT}/f6_{stem}_{tag}.npz", S=S.astype(np.float32), fold=fold, S3=w.S3.astype(np.float32))
    print(f"saved {stem} {tag} from {rust_stem}", flush=True)


def sheet(name, stem, at, *arms):
    """`cb8.py sheet` (the committed renderer, `frames.py`: x1 and an x4 window at `<y,x>`, with and without rivers, one
    column a surface) written to this folder's `frames/<name>.jpg`."""
    here = cb8.HERE
    cb8.HERE = os.path.join(HERE, "..")
    try:
        cb8.sheet(name, stem, at, *arms)
    finally:
        cb8.HERE = here
    print(f"frames/{name}.jpg", flush=True)


if __name__ == "__main__":
    {"make": make, "rust": rust, "sheet": sheet}[sys.argv[1]](*sys.argv[2:])
