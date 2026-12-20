"""The prototype's fold numbering, shown on one straight fold (README section 2).

    python tfault.py

One 60 km whaleback traced along x from its middle at x = 100 km on a 200 x 40 km grid of 1 km cells, drawn by the
committed `folds._place` and `folds._draw` (`../causal-belts-cb6-shapes-2026-12-15/folds.py`): its `T` against x, and its
crest profile every 4 km. Then the same with the forward half numbered from the middle outward (the line `drv.py`'s
`fix` changes in `k6._place2`, here in `folds._place`). Reads no world, so it needs neither `CB5_FIELDS` nor `CB5_OUT`
(they are set to this folder if unset only because `folds` imports them). Nothing here is engine code.
"""
import inspect
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
os.environ.setdefault("CB5_FIELDS", HERE)
os.environ.setdefault("CB5_OUT", HERE)
sys.path.insert(0, os.path.join(HERE, "..", "..", "causal-belts-cb6-shapes-2026-12-15"))
import folds  # noqa: E402

BUGGY = "            T[n] = ((total - 1 - t) + 0.5) / total if e >= left else (t + (total - left) + 0.5) / total\n"
FIXED = "            T[n] = ((total - 1 - e) + 0.5) / total if e >= left else ((total - left) + e + 0.5) / total\n"


def fixed_place():
    """`folds._place` with the forward half numbered from the middle outward."""
    src = inspect.getsource(folds._place.py_func)
    assert src.count(BUGGY) == 1, "folds._place's T line moved"
    ns = dict(folds.__dict__)
    exec(compile(src.replace(BUGGY, FIXED).replace("@njit(cache=True)", "@njit"), "folds_place_fixed", "exec"), ns)  # noqa: S102
    return ns["_place"]


def show(place, label):
    gh, gw, c = 40, 200, 1.0
    tx, ty = np.ones((gh, gw)), np.zeros((gh, gw))
    ok, cross = np.ones((gh, gw), bool), np.zeros((gh, gw), bool)
    X, Y, T, F = place(np.array([100.0]), np.array([20.0]), np.array([60.0]), np.array([12.0]), np.zeros(1), np.zeros(1, bool),
                       tx, ty, ok, cross, c, gw, gh, False, 6.0, 1.5, 0.85, 0.45, 0.5, 13.0)
    o = np.argsort(X)
    print(f"{label}: T at x =", ", ".join(f"{X[k]:.0f}: {T[k]:.2f}" for k in o[::15]))
    share = folds._draw(X, Y, T, F, np.array([4.0]), np.array([1.0]), np.array([len(X) * 0.5]), np.array([1]), np.zeros((1, 1)),
                        np.zeros((1, 1)), c, gw, gh, False)
    print(f"{label}: crest every 4 km from x = 60 to 140:", np.round(share[20, 60:141:4], 2).tolist())


if __name__ == "__main__":
    show(folds._place, "as committed")
    show(fixed_place(), "T fixed")
