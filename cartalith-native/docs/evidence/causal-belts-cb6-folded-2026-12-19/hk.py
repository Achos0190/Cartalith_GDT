"""CB-R2 by Hovius (Ruling KX (b)) on our surfaces, with each flank's half-width taken on the flank's own ground.

    import hk; g = hk.geometry(w, S3); hov.world_flanks(w, g, S)

Why. `flank.geometry` (run 1's rules) gives each belt cell its nearest margin piece, its signed distance `rel` from that
piece's divide, and its flank's half-width `wfd`: the 98th percentile of |rel| among the piece's cells on that side in
the same 50 km station. Every belt cell nearest the piece counts, connected to the divide or not. On 31337 at
3 200 km two separate envelope ridges on the mainland, 300-400 km behind the island arc, lie nearest margin piece 2, so
flank `2+` (the arc's inner side, 30-60 km from divide to coast) took their 368 km as its half-width. Its ratio read
10-12 on every arm, the bare one too, and the inflated half-width also made every one-cell coastal outlet within 55 km
of the divide count as "reaching" it (731 of 3 628 outlets, median 2.4 km2). The fix: a flank is the ground of its piece
that is connected (8-neighbour, through the piece's own belt cells) to that piece's divide; ground that is not keeps
no half-width and is not read. Everything else is `flank.geometry`'s, unchanged, so a flank without such ground
reads exactly as before.

Must never: move CB-R2's limit (1.86, Ruling KX); read a river; change `rel`, `s` or a margin piece.
"""
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-flanks-2026-12-19"))
import hov  # noqa: E402  (puts the earlier folders on the path)

flank = hov.flank


def own_ground(w, g):
    """Per belt cell: True where it is connected through its own piece's belt cells to that piece's divide (|rel| under one
    cell). A wrapping map joins its east and west edges."""
    gh, gw = w.E.shape
    keep = np.zeros(len(g["cy"]), bool)
    for k in np.unique(g["m"]):
        i = np.flatnonzero(g["m"] == k)
        on = np.zeros((gh, gw), bool)
        on[g["cy"][i], g["cx"][i]] = True
        lab, n = ndi.label(np.tile(on, 3) if w.wrap else on, structure=np.ones((3, 3)))
        if w.wrap:
            lab = lab[:, gw:2 * gw]
        dv = i[np.abs(g["rel"][i]) < w.c]
        good = np.unique(lab[g["cy"][dv], g["cx"][dv]])
        keep[i] = np.isin(lab[g["cy"][i], g["cx"][i]], good[good > 0])
    return keep


def geometry(w, S3):
    """`flank.geometry` with each flank's half-width read on its own ground only (`own_ground`); cells off it get NaN."""
    g = flank.geometry(w, S3)
    if g is None:
        return g
    c = w.c
    keep = own_ground(w, g)
    wfd = np.full(len(g["cy"]), np.nan)
    for k in np.unique(g["m"]):
        here = np.flatnonzero(g["m"] == k)
        b = (g["s"][here] // flank.BIN_KM).astype(int)
        n = b.max() + 1
        for side in (1, -1):
            far = np.full(n, np.nan)
            for i in range(n):
                v = here[(b == i) & (side * g["rel"][here] > 0) & keep[here]]
                if len(v) >= 5:
                    far[i] = np.percentile(side * g["rel"][v], 98)
            ok = np.flatnonzero(far > 2 * c)
            v = here[(side * g["rel"][here] > 0) & keep[here]]
            if len(ok) and len(v):
                wfd[v] = np.interp(g["s"][v] / flank.BIN_KM - 0.5, ok, far[ok])
    return dict(g, wfd=wfd, own=keep)



AT_FRONT = 0.5   # an outlet is at the mountain front when it lies on the outer half of its flank (|rel| at least this share
                 # of the half-width). Judgement, set below the real reader's own rule, which takes outlets within 12 cells
                 # (18.75 km) of a hand-placed front line, 0.8-0.94 of the half-width on the nine real windows; checked on
                 # them by `real_both`'s `station_front` reading


def world_flanks(w, g, S, at_front=AT_FRONT):
    """`hov.world_flanks` on `geometry`'s flanks, counting only outlets at the front (`AT_FRONT`). Without the rule, a
    flank whose divide runs into the coast or the belt's end counts every short catchment there as transverse: on 31337's
    western flank (3 200 km, `new+wide`) 15 of its 19 transverse outlets sat within 60 km of where the divide meets the
    north-east coast. Returns {"<piece><side>": [transverse outlets, ratio, transverse share, median half-width km]}."""
    from fast import p2
    belt = (w.E > flank.p1.E_TOE_M) & (w.S3 >= 0)
    rec, _ = p2.d8(S, S < 0, w.wrap, w.c ** 2)
    gw = S.shape[1]
    out_cell, ex = hov.exits(belt, rec)
    at = np.full(S.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    j = at[on]
    reach_rel = ndi.minimum(np.abs(g["rel"][j]), ex[on], out_cell)
    area = ndi.sum(np.ones(on.sum()), ex[on], out_cell) * w.c ** 2
    jo = at[out_cell]
    ok = jo >= 0
    ok[ok] = ~np.isnan(g["wfd"][jo[ok]])
    ok[ok] &= np.abs(g["rel"][jo[ok]]) >= at_front * g["wfd"][jo[ok]]
    key = np.array([f"{g['m'][q]}{'+' if g['rel'][q] > 0 else '-'}" if q >= 0 else "" for q in jo])
    res = {}
    for k in sorted(set(key[ok])):
        i = np.flatnonzero(ok & (key == k))
        i = i[np.argsort(-area[i])]
        wfd = g["wfd"][jo[i]]
        xy = np.stack([(out_cell[i] % gw) * w.c, (out_cell[i] // gw) * w.c], 1)
        reach = reach_rel[i] <= hov.REACH * wfd
        hv, n = hov.hovius(xy, wfd, g["s"][jo[i]], reach)
        res[k] = [n, hv, round(float(area[i][reach].sum() / max(area[i].sum(), 1)), 2),
                  round(float(np.median(wfd[reach]))) if reach.any() else None]
    return res


def station_half(dd, s, flank_on, bins=flank.BIN_KM, c=hov.CELL_KM):
    """The half-width `flank.geometry` gives a flank, for any flank: per `bins` km station of arc length `s`, the 98th
    percentile of the distance from the divide `dd` over the flank's cells, interpolated between stations. NaN off it."""
    b = (s // bins).astype(int)
    n = b.max() + 1
    far = np.full(n, np.nan)
    for i in range(n):
        v = flank_on & (b == i)
        if v.sum() >= 5:
            far[i] = np.percentile(dd[v], 98)
    ok = np.flatnonzero(far > 2 * c)
    return np.where(flank_on, np.interp(s / bins - 0.5, ok, far[ok]), np.nan) if len(ok) else np.full(len(dd), np.nan)


def real_both(name, h, front, divide):
    """One real window read twice by Hovius: each outlet's own distance to the divide line as its half-width (`hov.real_one`,
    the reading Ruling KX's 1.86 was set on), and the station rule our worlds use (`station_half`, along the divide's arc
    length, over the flank's cells). Same outlets, catchments and `REACH` rule; only the half-width differs."""
    gh, gw = h.shape
    yy, xx = np.indices(h.shape)
    P = np.stack([xx.ravel(), yy.ravel()], 1).astype(float)
    df, _, sf = flank.line_at(front, P)
    dd, s_div, s2 = flank.line_at(divide, P)
    inner = np.sign(np.median(sf[dd < 2]))
    outer = np.sign(np.median(s2[df < 2]))
    belt = ((sf == inner) & (s2 == outer)).reshape(h.shape) & (h > 0)
    if name in hov.BARE:
        belt[:, :int(max(front[0][0], divide[0][0]))] = False
        belt[:, int(min(front[-1][0], divide[-1][0])) + 1:] = False
    S, rec, acc = hov.route(h)
    b = belt.ravel()
    out_cell = np.flatnonzero(b & (rec >= 0))
    out_cell = out_cell[~b[rec[out_cell]]]
    lab = np.full(h.size, -1)
    lab[out_cell] = out_cell
    t = np.arange(h.size)
    for _ in range(4 * (gh + gw)):
        hit = lab[t] >= 0
        nxt = np.where(hit | (rec[t] < 0) | ~b[t], t, rec[t])
        if np.array_equal(nxt, t):
            break
        t = nxt
    on = b & (lab[t] >= 0)
    ex = lab[t][on]
    dmin = ndi.minimum(dd[on], ex, out_cell)
    area = ndi.sum(np.ones(on.sum()), ex, out_cell)
    oc = np.stack([out_cell % gw, out_cell // gw], 1).astype(float)
    f_d, f_s, _ = flank.line_at(front, oc)
    by_front = (f_d < 12) & (oc[:, 0] > 1) & (oc[:, 0] < gw - 2) & (oc[:, 1] > 1) & (oc[:, 1] < gh - 2)
    order = np.argsort(-area)
    res = dict(name=name)
    st = station_half(dd * hov.CELL_KM, s_div * hov.CELL_KM, b)[out_cell] / hov.CELL_KM
    d_out = flank.line_at(divide, oc)[0]
    inside = (oc[:, 0] > 1) & (oc[:, 0] < gw - 2) & (oc[:, 1] > 1) & (oc[:, 1] < gh - 2)
    for tag, wl, front_ok in (("own", d_out, by_front), ("station", st, by_front), ("station_front", st, inside & (d_out >= AT_FRONT * st))):
        reach = (dmin <= hov.REACH * wl) & front_ok
        hv, n = hov.hovius(oc[order] * hov.CELL_KM, wl[order] * hov.CELL_KM, f_s[order], reach[order])
        res[tag] = hv
        res[tag + "_n"] = n
        res[tag + "_half_km"] = round(float(np.median(wl[reach]) * hov.CELL_KM)) if reach.any() else None
    return res


def real(d):
    """The nine real flanks, both half-widths; one JSON line each."""
    import json
    bl = json.load(open(f"{d}/bare_lines.json"))
    todo = dict(flank.REAL, **{k: tuple(v) for k, v in bl.items()})
    for name, (front, divide) in todo.items():
        h = hov.coarse(np.nan_to_num(np.load(f"{d}/real_{name.replace('alps_south', 'alps_jura')}.npy").astype(float)), 4, True)
        print(json.dumps(real_both(name, h, front, divide)), flush=True)


if __name__ == "__main__":
    real(sys.argv[1])
