"""CB-R2 read as Hovius (1996) defined it, beside `flank.py`'s readings, on real windows and on our surfaces.

    python hov.py lines <dir>        # place the front and the divide of the bare windows (bare.py) and draw them
    python hov.py real <dir>         # every real window: flank.py's numbers and the Hovius reading, one JSON line each

Why a second reading. Hovius's ratio is the half-width (mountain front to main drainage divide) over the AVERAGE spacing
of the outlets of the major transverse catchments, those that run from the main divide to the front, per belt
(search summaries of Hovius 1996 and Talling et al. 1997; the full text was not read). `flank.py`'s `R2` divides by the
distance to the NEAREST other outlet of rivers of 1 000 km2 or more, whether or not they reach the divide. For outlets
spaced by chance the nearest neighbour stands about half a mean spacing away, so that alone can double the ratio, and
counting short front catchments raises it again. `hovius` here counts every outlet whose catchment reaches the divide
(within `REACH` of the half-width), of any area, and divides by their mean spacing.

Must never: move CB-R2's limit (that is the owner's, study section 11.9 O9); read a real window's front from our code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-shapes-2026-12-15"))
import fast  # noqa: E402  puts the earlier prototypes' folders on the path and their compiled loops in place
import flank  # noqa: E402
from fast import p2  # noqa: E402
from pattern import CELL_KM, coarse  # noqa: E402

REACH = 0.15       # a catchment "reaches the divide" when it holds a cell within this share of the half-width of it
                   # (judgement: a 100 km flank's transverse rivers head within 15 km of the divide)
PLAIN_M_KM = 8.0   # the bare windows' front: the first ground seaward of the divide this flat ...
PLAIN_KM = 9.0     # ... for this far, or the sea (judgement; Central Valley and Peru's coastal plain both read under it)
BARE = ("peru_pacific", "sierra_west", "chile_central")
# The Sierra's automatic divide follows the White and Inyo Mountains east of Owens Valley, whose filled basin spills west,
# and its south-east end (x < 136) is the Tehachapi and the Mojave, not the Sierra. So the flank starts at x 136 and the
# divide is placed by hand along the crest up to x 250, then automatic (coarse cells, the `lines_sierra_west.png` sheet).
HAND = {"sierra_west": (136, 136, [(136, 158), (160, 165), (192, 170), (224, 172), (250, 170)])}


def terminal(rec):
    """Each cell's last cell down its D8 path (pointer jumping)."""
    t = np.arange(len(rec))
    while True:
        r = rec[t]
        nxt = np.where(r >= 0, r, t)
        if np.array_equal(nxt, t):
            return t
        t = nxt


def route(h):
    """`flank.real`'s routing: the graded fill, D8 on it, sea at -50 m."""
    F = fast.graded_fill(h, h < 0, False, CELL_KM, np.full(h.shape, 0.02), np.zeros(h.shape))
    S = np.where(h < 0, -50.0, F)
    rec, acc = p2.d8(S, S < 0, False, CELL_KM ** 2)
    return S, rec, acc


def bare_lines(h):
    """Front and divide of a bare window whose rows run from the sea side (row 0) inland, as polylines of (x, y)
    coarse cells. Divide: per column, the depth of the ground whose water reaches the sea, the top edge, or a side edge
    above the crest. Front: from the divide seaward, the first `PLAIN_KM` of ground flatter than `PLAIN_M_KM`, or the sea."""
    gh, gw = h.shape
    S, rec, acc = route(h)
    t = terminal(rec)
    ty, tx = t // gw, t % gw
    crest = int(np.median(np.argmax(ndi.gaussian_filter(np.maximum(h, 0), 3), axis=0)))
    sea_side = (h.ravel()[t] < 0) | (ty == 0) | (((tx == 0) | (tx == gw - 1)) & (ty < crest))
    depth = ndi.median_filter(sea_side.reshape(gh, gw).sum(0).astype(float), 9, mode="nearest")
    hs = ndi.gaussian_filter(np.maximum(h, 0), 3)
    gy, gx = np.gradient(hs, CELL_KM * 1000)
    flat = np.hypot(gx, gy) * 1000 < PLAIN_M_KM
    run = int(round(PLAIN_KM / CELL_KM))
    front = np.zeros(gw)
    for x in range(gw):
        r = int(depth[x]) - 1
        while r > 0 and h[r, x] > 0 and not flat[max(r - run + 1, 0):r + 1, x].all():
            r -= 1
        front[x] = r
    front = ndi.median_filter(front, 9, mode="nearest")
    xs = list(range(4, gw - 4, 16)) + [gw - 5]
    return [(x, float(front[x])) for x in xs], [(x, float(depth[x])) for x in xs]


def lines(d):
    """The bare windows' lines, saved beside the windows and drawn on their grid sheets."""
    from PIL import Image, ImageDraw
    out = {}
    for name in BARE:
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name}.npy").astype(float)), 4, True)
        f, v = bare_lines(h)
        if name in HAND:      # where the automatic lines fail (sheet `lines_<name>.png`), the hand-placed ones
            lo, f_lo, v_lo = HAND[name]
            f = [p for p in f if p[0] >= f_lo]
            v = [p for p in v_lo] + [p for p in v if p[0] > v_lo[-1][0]]
        out[name] = (f, v)
        img = Image.open(f"{d}/grid_{name}.png")
        dr = ImageDraw.Draw(img)
        dr.line([(2 * x, 2 * y) for x, y in f], fill=(255, 0, 255), width=3)
        dr.line([(2 * x, 2 * y) for x, y in v], fill=(0, 255, 255), width=3)
        img.save(f"{d}/lines_{name}.png")
    json.dump(out, open(f"{d}/bare_lines.json", "w"))
    return out


def hovius(o, wfd, along, cat_reach, gap=flank.GAP_KM):
    """Hovius's ratio from outlets `o` (km), each one's half-width `wfd`, its place along the front and whether its
    catchment reaches the divide: the median half-width over the mean spacing of the transverse outlets, merged within
    `gap` (the larger first; here by order given). None under three."""
    keep = []
    for i in np.flatnonzero(cat_reach):
        if not keep or np.hypot(*(o[keep] - o[i]).T).min() > gap:
            keep.append(i)
    if len(keep) < 3:
        return None, len(keep)
    k = np.array(keep)[np.argsort(along[keep])]
    run = np.hypot(*np.diff(o[k], axis=0).T)
    return round(float(np.median(wfd[k]) / run.mean()), 2), len(k)


def real_one(name, h, front, divide, shift=0.0):
    """Both readings on one window. `shift` moves the front that share of the way toward the divide."""
    gh, gw = h.shape
    yy, xx = np.indices(h.shape)
    P = np.stack([xx.ravel(), yy.ravel()], 1).astype(float)
    if shift:
        dv = np.array(divide, float)
        front = [(x, y + shift * (np.interp(x, dv[:, 0], dv[:, 1]) - y)) for x, y in front] if name in BARE else front
    df, _, sf = flank.line_at(front, P)
    dd, _, s2 = flank.line_at(divide, P)
    inner = np.sign(np.median(sf[dd < 2]))
    outer = np.sign(np.median(s2[df < 2]))
    belt = ((sf == inner) & (s2 == outer)).reshape(h.shape) & (h > 0)
    if name in BARE:          # a bare window's flank is only as long as its lines
        belt[:, :int(max(front[0][0], divide[0][0]))] = False
        belt[:, int(min(front[-1][0], divide[-1][0])) + 1:] = False
    S, rec, acc = route(h)
    w = type("W", (), dict(wrap=False, c=CELL_KM))
    paths, _, _ = flank.outlets(w, S, belt)
    o = np.array([(p[-1] % gw, p[-1] // gw) for p in paths], float)
    keep = flank.line_at(front, o)[0] < 12
    o = o[keep & (o[:, 0] > 1) & (o[:, 0] < gw - 2) & (o[:, 1] > 1) & (o[:, 1] < gh - 2)]
    r = flank.ratios(o * CELL_KM, flank.line_at(front, o)[1], flank.line_at(divide, o)[0] * CELL_KM) or {}
    # Hovius: every exit of the flank, its catchment, and whether that reaches the divide
    b = belt.ravel()
    out_cell = np.flatnonzero(b & (rec >= 0))
    out_cell = out_cell[~b[rec[out_cell]]]                     # the last flank cell of a path that leaves it
    lab = np.full(h.size, -1)
    lab[out_cell] = out_cell
    t = np.arange(h.size)
    for _ in range(4 * (gh + gw)):                             # walk down until an exit cell is met
        hit = lab[t] >= 0
        nxt = np.where(hit | (rec[t] < 0) | ~b[t], t, rec[t])
        if np.array_equal(nxt, t):
            break
        t = nxt
    on = b & (lab[t] >= 0)
    ex = lab[t][on]
    dmin = ndi.minimum(dd[on], ex, out_cell)
    area = ndi.sum(np.ones(on.sum()), ex, out_cell) * CELL_KM ** 2
    oc = np.stack([out_cell % gw, out_cell // gw], 1).astype(float)
    f_d, f_s, _ = flank.line_at(front, oc)
    wl = flank.line_at(divide, oc)[0]
    by_front = (f_d < 12) & (oc[:, 0] > 1) & (oc[:, 0] < gw - 2) & (oc[:, 1] > 1) & (oc[:, 1] < gh - 2)
    order = np.argsort(-area)
    reach = (dmin <= REACH * wl) & by_front
    hv, n_t = hovius(oc[order] * CELL_KM, wl[order] * CELL_KM, f_s[order], reach[order])
    share = float(area[reach].sum() / max(area[by_front].sum(), 1))
    return dict(name=name, shift=shift, **{k: r.get(k) for k in ("n", "R2", "mean", "worst8", "worst8_mean", "wfd", "front")}, hovius=hv, n_transverse=n_t,
                transverse_share=round(share, 2), transverse_km2_p50=round(float(np.median(area[reach]))) if reach.any() else None)


def real(d):
    """Every real window: the six of the study with their hand-placed lines (`flank.REAL`), then the bare ones."""
    bl = json.load(open(f"{d}/bare_lines.json")) if os.path.exists(f"{d}/bare_lines.json") else lines(d)
    todo = dict(flank.REAL, **{k: tuple(v) for k, v in bl.items()})
    for name, (front, divide) in todo.items():
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name.replace('alps_south', 'alps_jura')}.npy").astype(float)), 4, True)
        for shift in (0.0, 0.1):
            if shift and name not in BARE:
                continue
            print(json.dumps(real_one(name, h, front, divide, shift)), flush=True)


if __name__ == "__main__":
    {"lines": lines, "real": real}[sys.argv[1]](sys.argv[2])


def exits(belt, rec):
    """Every cell where a D8 path leaves `belt` (its last cell inside), and for each belt cell the exit its water
    reaches (-1 where it reaches none: a pit inside)."""
    b = belt.ravel()
    out_cell = np.flatnonzero(b & (rec >= 0))
    out_cell = out_cell[~b[rec[out_cell]]]
    lab = np.full(b.size, -1)
    lab[out_cell] = out_cell
    t = np.arange(b.size)
    while True:
        nxt = np.where((lab[t] >= 0) | (rec[t] < 0) | ~b[t], t, rec[t])
        if np.array_equal(nxt, t):
            break
        t = nxt
    return out_cell, np.where(b, lab[t], -1)


def world_flanks(w, g, S):
    """The Hovius reading on every flank of one of our surfaces: {"<piece><side>": [transverse outlets, ratio, share of
    the flank's exit water in transverse catchments]}. A flank, its divide and its half-width are `flank.geometry`'s;
    a catchment is transverse when it holds a cell within `REACH` of the half-width of the divide."""
    belt = (w.E > flank.p1.E_TOE_M) & (w.S3 >= 0)
    rec, _ = p2.d8(S, S < 0, w.wrap, w.c ** 2)
    gw = S.shape[1]
    out_cell, ex = exits(belt, rec)
    at = np.full(S.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    j = at[on]
    reach_rel = ndi.minimum(np.abs(g["rel"][j]), ex[on], out_cell)
    area = ndi.sum(np.ones(on.sum()), ex[on], out_cell) * w.c ** 2
    jo = at[out_cell]
    res = {}
    ok = jo >= 0
    ok[ok] = ~np.isnan(g["wfd"][jo[ok]])
    key = np.array([f"{g['m'][q]}{'+' if g['rel'][q] > 0 else '-'}" if q >= 0 else "" for q in jo])
    for k in sorted(set(key[ok])):
        i = np.flatnonzero(ok & (key == k))
        i = i[np.argsort(-area[i])]
        wfd = g["wfd"][jo[i]]
        xy = np.stack([(out_cell[i] % gw) * w.c, (out_cell[i] // gw) * w.c], 1)
        reach = reach_rel[i] <= REACH * wfd
        hv, n = hovius(xy, wfd, g["s"][jo[i]], reach)
        res[k] = [n, hv, round(float(area[i][reach].sum() / max(area[i].sum(), 1)), 2)]
    return res
