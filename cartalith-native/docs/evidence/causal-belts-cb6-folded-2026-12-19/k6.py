"""CB-6's folded flanks under Ruling KX: round 3's design (`new+wide`) and this round's changes to the fold axes, each
built, eroded by `erode.py`'s stand-in, and read by every bar this lane judges, with CB-R2 read both the old way and by
the fixed reader (`hk.py`).

    python k6.py <stem> <arm> [<arm>...]

An arm is `cb6f.py`'s (`none`, `new+wide`, `_<k>` for another draw) plus this round's ideas, each `+name=value`:
- `stiff=<km>`: a fold's axis turns toward the local strike only over this distance, instead of following it at every
  0.5 km step, so a fold is a gently curved whaleback that does not bend in step with its neighbours;
- `rot=<deg>`: a fold's trace stops where its axis has turned this far from its direction at its middle, so a fold ends
  (plunges out) at a bend instead of wrapping round it;
- `turn=<deg>`: each fold's own turn off the strike, standard deviation (`folds.TURN_DEG`, 6 in round 3);
- `wob=<deg>`: the strike itself turned by a smooth random angle, this standard deviation, from noise on a `WOB_KM`
  lattice in planet km, so folds in one part of a belt run off its outline one way and in the next part another way;
- `trend=<km>`: the strike's direction averaged over this distance instead of `folds.STRIKE_KM` (40).
One JSON line per surface: `read.world` on `hk.geometry`, plus `hov` (round 3's reader) and `hk` (the fixed one) per flank,
and `folded`: each flank's share of its own ground in the zones that carry folds or thrust sheets (`read.BUILT`).
Needs CB5_FIELDS and CB5_OUT as `folds.py`. Nothing here is engine code.

Must never: read a river; move a fold off the ground `folds.py` allows; change the sea.
"""
import json
import math
import os
import sys

import numpy as np
from numba import njit

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk  # noqa: E402  (puts the earlier folders on the path)
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-flanks-2026-12-19"))
import cb6f  # noqa: E402
import erode  # noqa: E402
import folds  # noqa: E402
import read  # noqa: E402
from fast import sd  # noqa: E402

hov = hk.hov
_ORIG_PLACE = folds._place
_ORIG_TURN = folds.TURN_DEG
_ORIG_STRIKE = folds.strike
_ORIG_STRIKE_KM = folds.STRIKE_KM
WOB_KM = 30.0   # lattice of `wob`'s noise: about two and a half fold spacings, so a few neighbouring folds turn together
                # and the next few another way (judgement)
WOB_SALT = 93   # `cb6f.value_noise`'s salt for `wob`, apart from `lic`'s 91


@njit(cache=True)
def _place2(px, py, want, sp, turn, stops, tx, ty, ok, cross, c, gw, gh, wrap, shortest, aspect, pack, tip, step, big, relax, max_turn):
    """`folds._place` with two changes: the axis turns toward the local (turned) strike by `step / relax` of the way at
    each step (`relax` 0: all the way, as before), and a trace stops where the axis has turned more than `max_turn`
    radians from its first direction (0: never). Everything else, the packing test included, is `folds._place`'s."""
    nb_x, nb_y = int(gw * c / big) + 3, int(gh * c / big) + 3
    head = np.full(nb_x * nb_y, -1)
    cap = 4_000_000
    nxt, X, Y, TX, TY = np.empty(cap, np.int64), np.empty(cap), np.empty(cap), np.empty(cap), np.empty(cap)
    T, F, SP = np.empty(cap), np.empty(cap, np.int64), np.empty(cap)
    n = 0
    bx, by = np.empty(20000), np.empty(20000)
    btx, bty = np.empty(20000), np.empty(20000)
    cos_max = math.cos(max_turn) if max_turn > 0 else -2.0
    k_relax = min(1.0, step / relax) if relax > 0 else 1.0
    for k in range(len(px)):
        ct, st = math.cos(turn[k]), math.sin(turn[k])
        left = 0
        total = 0
        for way in (1.0, -1.0):
            x, y = px[k], py[k]
            ux, uy = 0.0, 0.0
            sx, sy = 0.0, 0.0
            for it in range(int(0.5 * want[k] / step) + 1):
                if wrap:
                    x = x % (gw * c)
                i, j = int(x / c), int(y / c)
                if i < 0 or i >= gw or j < 0 or j >= gh or x < 0 or y < 0 or not ok[j, i] or (stops[k] and cross[j, i]):
                    break
                ax, ay = tx[j, i] * ct - ty[j, i] * st, tx[j, i] * st + ty[j, i] * ct
                if it == 0:
                    ax, ay = ax * way, ay * way
                    sx, sy = ax, ay
                else:
                    if ax * ux + ay * uy < 0:
                        ax, ay = -ax, -ay
                    ax, ay = ux + k_relax * (ax - ux), uy + k_relax * (ay - uy)
                    nn = math.hypot(ax, ay)
                    ax, ay = ax / nn, ay / nn
                    if ax * sx + ay * sy < cos_max:
                        break
                free = True
                qx, qy = int(x / big) + 1, int(y / big) + 1
                for b in range(max(qy - 1, 0), min(qy + 2, nb_y)):
                    for a in range(max(qx - 1, 0), min(qx + 2, nb_x)):
                        e = head[b * nb_x + a]
                        while e >= 0 and free:
                            dx, dy = x - X[e], y - Y[e]
                            half = 0.5 * (sp[k] + SP[e])
                            al, ac = (dx * TX[e] + dy * TY[e]) / (tip * half), (dx * TY[e] - dy * TX[e]) / (pack * half)
                            if al * al + ac * ac < 1.0:
                                free = False
                            e = nxt[e]
                        if not free:
                            break
                    if not free:
                        break
                if not free:
                    break
                if not (way < 0 and it == 0):
                    bx[total], by[total], btx[total], bty[total] = x, y, ax, ay
                    total += 1
                    left += way > 0
                ux, uy = ax, ay
                x, y = x + ax * step, y + ay * step
            if total == 0:
                break
        if total * step < max(shortest, aspect * sp[k]) or n + total > cap:
            continue
        for e in range(total):
            t = left + (e - left) if e >= left else left - 1 - e
            X[n], Y[n], TX[n], TY[n], SP[n], F[n] = bx[e], by[e], btx[e], bty[e], sp[k], k
            T[n] = ((total - 1 - t) + 0.5) / total if e >= left else (t + (total - left) + 0.5) / total
            q = (int(by[e] / big) + 1) * nb_x + int(bx[e] / big) + 1
            nxt[n], head[q] = head[q], n
            n += 1
    return X[:n], Y[:n], T[:n], F[:n]


def ideas(arm):
    """This round's ideas of an arm, {name: value}, and the arm `cb6f.build` understands."""
    name, _, roll = arm.partition("_")
    parts = name.split("+")
    mine = {p.partition("=")[0]: float(p.partition("=")[2]) for p in parts if "=" in p}
    base = "+".join(p for p in parts if "=" not in p)
    return mine, base + (f"_{roll}" if roll else "")


def build(w, g, arm):
    """One arm's surface, its folds and `cb6f`'s lows (None), with this round's ideas in place."""
    mine, base = ideas(arm)
    relax, rot = mine.get("stiff", 0.0), math.radians(mine.get("rot", 0.0))
    folds.TURN_DEG = mine.get("turn", _ORIG_TURN)
    folds.STRIKE_KM = mine.get("trend", _ORIG_STRIKE_KM)
    if relax or rot:
        folds._place = lambda *a: _place2(*a, relax, rot)
    if mine.get("wob"):
        folds.strike = lambda ww, gg, front: wobble(ww, _ORIG_STRIKE(ww, gg, front), mine["wob"])
    try:
        return cb6f.build(w, g, base)
    finally:
        folds._place, folds.TURN_DEG, folds.STRIKE_KM, folds.strike = _ORIG_PLACE, _ORIG_TURN, _ORIG_STRIKE_KM, _ORIG_STRIKE


def wobble(w, t, deg):
    """The strike `t` = (tx, ty) turned at every cell by `deg` degrees times smooth unit noise (`cb6f.value_noise` on a
    `WOB_KM` lattice, scaled to unit standard deviation over the map, clipped at 2). Seeded by the world, in km."""
    n = cb6f.value_noise(w, WOB_KM, WOB_SALT)
    a = np.radians(deg) * np.clip(n / max(float(n.std()), 1e-9), -2, 2)
    ca, sa = np.cos(a), np.sin(a)
    return t[0] * ca - t[1] * sa, t[0] * sa + t[1] * ca


def main(stem, *arms):
    """Builds, erodes and reads each arm; one JSON line per surface."""
    w = folds.stage3(stem)
    g0 = hov.flank.geometry(w, w.S3)
    g = hk.geometry(w, w.S3)
    built = np.isin(w.zone[g["cy"], g["cx"]], read.BUILT)
    own = ~np.isnan(g["wfd"])
    share = {f"{k}{s}": round(float(built[v].mean()), 2) for k in np.unique(g["m"]) for s in "+-"
             if (v := own & (g["m"] == k) & ((g["rel"] > 0) == (s == "+")) & (g["rel"] != 0)).any()}
    for arm in arms:
        S, fold, _ = build(w, g0, arm)
        for tag, surf in ((arm, S), (arm + "~e", erode.dissect(w, S))):
            np.savez_compressed(f"{sd.OUT}/f6_{stem}_{tag}.npz", S=surf.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
            out = dict(world=stem.replace("_c0+nf", ""), arm=tag, **read.world(w, g, surf), hov=hov.world_flanks(w, g0, surf), hk=hk.world_flanks(w, g, surf), folded=share)
            print(json.dumps(out), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], *sys.argv[2:])
