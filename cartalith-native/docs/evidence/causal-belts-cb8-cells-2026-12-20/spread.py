"""The spread of a flank's transverse outlets along its front, on the nine real windows, by the reader our worlds use
(`../causal-belts-cb6-folded-2026-12-19/hk.py`'s `real_both`, unchanged), set beside our flanks' spreads
(`../causal-belts-cb8-pre-2026-12-20/pre.py outlets`: passing flanks median 0.80, failing 0.07-0.18).

    python spread.py real <real dir>      # one JSON line per real flank and reading
    python spread.py tab <jsonl>          # the README's table

`spread` is `pre.py`'s: the kept outlets' span along the divide (arc length of each outlet's foot on the hand-placed
divide line) over the flank's own length there (the span of the same arc length over the flank's cells on its outer
half, `hk.AT_FRONT`, which is where an outlet may be counted). A real window is cropped, so its flank is only as long as
the window holds. Each line carries `real_both`'s ratio and count, asserted equal to the one recomputed here.

Must never: move CB-R2's reader, `REACH`, `GAP_KM`, `AT_FRONT` or the limit; be read as engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-folded-2026-12-19"))
import hk  # noqa: E402  (puts the earlier folders on the path)

hov, flank = hk.hov, hk.flank


def one(name, h, front, divide):
    """`hk.real_both` for one window, with each reading's kept outlets placed along the divide and the spread."""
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
    ref = hk.real_both(name, h, front, divide)
    st_all = hk.station_half(dd * hov.CELL_KM, s_div * hov.CELL_KM, b) / hov.CELL_KM
    st = st_all[out_cell]
    d_out, s_out, _ = flank.line_at(divide, oc)
    inside = (oc[:, 0] > 1) & (oc[:, 0] < gw - 2) & (oc[:, 1] > 1) & (oc[:, 1] < gh - 2)
    outer_half = b & (dd >= hk.AT_FRONT * np.nan_to_num(st_all, nan=np.inf))
    lo, hi = (float(s_div[outer_half].min()), float(s_div[outer_half].max())) if outer_half.any() else (None, None)
    for tag, wl, front_ok in (("own", d_out, by_front), ("station", st, by_front), ("station_front", st, inside & (d_out >= hk.AT_FRONT * st))):
        reach = ((dmin <= hov.REACH * wl) & front_ok)[order]
        o = oc[order] * hov.CELL_KM
        keep = []
        for i in np.flatnonzero(reach):
            if not keep or np.hypot(*(o[keep] - o[i]).T).min() > flank.GAP_KM:
                keep.append(i)
        hv, n = hov.hovius(o, wl[order] * hov.CELL_KM, f_s[order], reach)
        assert [hv, n] == [ref[tag], ref[tag + "_n"]], (name, tag, hv, n, ref)
        along = sorted(float(s_out[order][i]) * hov.CELL_KM for i in keep)
        span = (along[-1] - along[0]) if len(along) > 1 else None
        L = (hi - lo) * hov.CELL_KM if lo is not None else None
        print(json.dumps(dict(name=name, reading=tag, ratio=hv, n=n, along_km=[round(v) for v in along],
                              front_km=round(L) if L is not None else None,
                              spread=round(span / L, 2) if span is not None and L else None)), flush=True)


def real(d):
    """The nine real flanks (`hk.real`'s list and lines), every reading."""
    bl = json.load(open(f"{d}/bare_lines.json"))
    todo = dict(flank.REAL, **{k: tuple(v) for k, v in bl.items()})
    for name, (front, divide) in todo.items():
        h = hov.coarse(np.nan_to_num(np.load(f"{d}/real_{name.replace('alps_south', 'alps_jura')}.npy").astype(float)), 4, True)
        one(name, h, front, divide)


def tab(f):
    """The real flanks' spreads, one row a flank, the three readings side by side."""
    rows = [json.loads(l) for l in open(f) if l.startswith("{")]
    by = {}
    for r in rows:
        by.setdefault(r["name"], {})[r["reading"]] = r
    cell = lambda r: f"{r['ratio']} ({r['n']}); {r['spread']}; {r['along_km']} of {r['front_km']}"  # noqa: E731
    print("| real flank | own: ratio (outlets); spread; outlets along the divide km of the flank's length | station | station_front (our worlds' reader) |")
    print("|---|---|---|---|")
    for name, v in by.items():
        print(f"| {name} | {cell(v['own'])} | {cell(v['station'])} | {cell(v['station_front'])} |")


if __name__ == "__main__":
    {"real": real, "tab": tab}[sys.argv[1]](*sys.argv[2:])
